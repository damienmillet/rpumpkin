//! "wakeup" feature: wake-up effect on a player's first join of the day.
//!
//! **Disabled by default.** Port of the Skript "wakeup.sk" script: on the
//! first join of each day, the player wakes up groggy — walk speed lowered,
//! Slowness applied, sprint blocked, title/subtitle and sounds played — for
//! a configurable real-time duration (3 minutes by default).
//!
//! Two gates must be open for the feature to activate:
//! 1. `"wakeup": true` in `config.json` (feature toggle),
//! 2. `"enabled": true` in `wakeup.json`.
//!
//! # Behaviour
//!
//! - `PlayerJoinEvent`: if the player's last wake-up day (persisted in
//!   `wakeup_data.json`, reloaded on startup — survives restarts, unlike
//!   Skript's volatile memory) is not the current UTC day, the effect
//!   starts: walk speed set to `walk-speed`, Slowness applied without
//!   particles, title/subtitle shown, bell sound played, chat message sent.
//! - `PlayerToggleSprintEvent`: while the effect is active, starting to
//!   sprint is cancelled (the event itself is cancelled, so the player never
//!   starts sprinting) and a reminder message is sent.
//! - A delayed task scheduled for `duration-seconds` ends the effect:
//!   walk speed restored, Slowness removed, chat message and level-up sound.
//! - `PlayerLeaveEvent`: if the effect was active, the end task is cancelled
//!   and walk speed / Slowness are restored immediately (the original script
//!   only restored walk speed; removing the residual Slowness is cleaner).
//!   Rejoining the same day does not reapply the effect.
//!
//! Settings are persisted in `<data_folder>/wakeup.json`, last wake-up days
//! in `<data_folder>/wakeup_data.json`.
//!
//! Like every feature since the runtime-configuration rework, handlers are
//! registered unconditionally at startup and check the `config.json` toggle
//! at runtime (`crate::feature_active`), so configuration changes take effect
//! without a restart. The leave handler and the scheduled end task are
//! intentionally **not** gated: they are cleanups and must always restore
//! walk speed / Slowness, even if the feature was toggled off mid-effect.

use std::collections::HashMap;

use pumpkin_plugin_api::command::{
    Command, CommandError, CommandNode, CommandSender, ConsumedArgs,
};
use pumpkin_plugin_api::commands::CommandHandler;
use pumpkin_plugin_api::common::Locale;
use pumpkin_plugin_api::events::{
    EventHandler, EventRef, PlayerJoinEvent, PlayerLeaveEvent, PlayerToggleSprintEvent,
};
use pumpkin_plugin_api::host::sounds::{Sound, SoundCategory};
use pumpkin_plugin_api::host::status_effect::{StatusEffectInstance, StatusEffectType};
use pumpkin_plugin_api::host::uuid;
use pumpkin_plugin_api::scheduler::{cancel_task, schedule_delayed_task};
use pumpkin_plugin_api::{Player, Server};

use crate::config;
use crate::i18n;

/// Ticks per second (Minecraft runs at 20 ticks/s).
const TICKS_PER_SECOND: u64 = 20;
/// Seconds per day, used to compute the current UTC day number.
const SECONDS_PER_DAY: u64 = 86400;
/// Title timings, in ticks: fade-in, stay (3 s), fade-out.
const TITLE_FADE_IN_TICKS: i32 = 10;
const TITLE_STAY_TICKS: i32 = 60;
const TITLE_FADE_OUT_TICKS: i32 = 20;

/// Feature settings, loaded from `wakeup.json`.
#[derive(Clone)]
pub struct Settings {
    /// Whether the feature itself is active (second gate after config.json).
    pub enabled: bool,
    /// Effect duration, in seconds (default 180 = 3 minutes).
    pub duration_seconds: u64,
    /// Walk speed while the effect is active (default 0.14 = 0.2 x 0.7).
    pub walk_speed: f32,
    /// Walk speed restored when the effect ends (default 0.2, vanilla).
    pub normal_walk_speed: f32,
    /// Slowness amplifier (0 = Slowness I, as in the original script).
    pub slowness_amplifier: u8,
    /// Whether starting to sprint is cancelled while the effect is active.
    pub block_sprint: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            enabled: false,
            duration_seconds: 180,
            walk_speed: 0.14,
            normal_walk_speed: 0.2,
            slowness_amplifier: 0,
            block_sprint: true,
        }
    }
}

impl Settings {
    /// Loads settings from `path`; creates the file with default values
    /// if absent.
    pub fn load(path: &str) -> Settings {
        let mut settings = Settings::default();
        match std::fs::read_to_string(path) {
            Ok(content) => {
                if let Ok(serde_json::Value::Object(map)) = serde_json::from_str(&content) {
                    if let Some(v) = map.get("enabled").and_then(|v| v.as_bool()) {
                        settings.enabled = v;
                    }
                    if let Some(v) = map.get("duration-seconds").and_then(|v| v.as_u64()) {
                        settings.duration_seconds = v.clamp(1, SECONDS_PER_DAY);
                    }
                    if let Some(v) = map.get("walk-speed").and_then(|v| v.as_f64()) {
                        settings.walk_speed = (v as f32).clamp(0.0, 1.0);
                    }
                    if let Some(v) = map.get("normal-walk-speed").and_then(|v| v.as_f64()) {
                        settings.normal_walk_speed = (v as f32).clamp(0.0, 1.0);
                    }
                    if let Some(v) = map.get("slowness-amplifier").and_then(|v| v.as_u64()) {
                        settings.slowness_amplifier = v.min(u8::MAX as u64) as u8;
                    }
                    if let Some(v) = map.get("block-sprint").and_then(|v| v.as_bool()) {
                        settings.block_sprint = v;
                    }
                }
            }
            Err(_) => {
                let _ = std::fs::write(path, settings.to_json());
            }
        }
        settings
    }

    /// Serializes the settings to readable JSON.
    pub fn to_json(&self) -> String {
        let mut root = serde_json::Map::new();
        root.insert("enabled".into(), self.enabled.into());
        root.insert("duration-seconds".into(), self.duration_seconds.into());
        root.insert("walk-speed".into(), self.walk_speed.into());
        root.insert("normal-walk-speed".into(), self.normal_walk_speed.into());
        root.insert("slowness-amplifier".into(), self.slowness_amplifier.into());
        root.insert("block-sprint".into(), self.block_sprint.into());
        serde_json::Value::Object(root).to_string()
    }
}

/// Returns the current UTC day number (unix epoch days).
fn current_day() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() / SECONDS_PER_DAY)
        .unwrap_or(0)
}

/// Loads last wake-up days (player UUID -> UTC day number) from `path`.
pub fn load_last_day(path: &str) -> HashMap<String, u64> {
    let mut map = HashMap::new();
    let Ok(content) = std::fs::read_to_string(path) else {
        return map;
    };
    let Ok(serde_json::Value::Object(root)) = serde_json::from_str(&content) else {
        return map;
    };
    let Some(serde_json::Value::Object(days)) = root.get("last-day") else {
        return map;
    };
    for (id, value) in days {
        if let Some(day) = value.as_u64() {
            map.insert(id.clone(), day);
        }
    }
    map
}

/// Persists the current last wake-up days to `wakeup_data.json`.
pub fn save_last_day() -> Result<(), String> {
    let (folder, json) = crate::with_state(|s| {
        let mut days = serde_json::Map::new();
        for (id, day) in &s.wakeup_last_day {
            days.insert(id.clone(), (*day).into());
        }
        let mut root = serde_json::Map::new();
        root.insert("last-day".into(), serde_json::Value::Object(days));
        (
            s.data_folder.clone(),
            serde_json::Value::Object(root).to_string(),
        )
    });
    if folder.is_empty() {
        return Ok(());
    }
    let path = format!("{folder}/wakeup_data.json");
    std::fs::write(&path, json).map_err(|e| e.to_string())
}

/// Returns the settings file path inside the data folder.
fn settings_path() -> String {
    crate::with_state(|s| format!("{}/wakeup.json", s.data_folder))
}

/// Returns a clone of the current feature settings.
fn current_settings() -> Settings {
    crate::with_state(|s| s.wakeup.clone())
}

/// Formats a duration for chat messages: whole minutes read the same in
/// English and French ("3 minutes"), other values go through i18n.
fn format_duration(secs: u64, locale: Locale) -> String {
    if secs % 60 == 0 {
        let minutes = secs / 60;
        if minutes == 1 {
            "1 minute".to_string()
        } else {
            format!("{minutes} minutes")
        }
    } else {
        i18n::tr("wakeup.duration_seconds", locale, &[&secs.to_string()])
    }
}

/// Starts the wake-up effect on `player` if this is their first join of
/// the current UTC day.
async fn apply_wakeup(player: &Player) {
    let settings = current_settings();
    if !settings.enabled {
        return;
    }
    let uuid_key = player.get_id().to_string();
    let day = current_day();
    let already_done = crate::with_state(|s| s.wakeup_last_day.get(&uuid_key) == Some(&day));
    if already_done {
        return;
    }
    crate::with_state(|s| {
        s.wakeup_last_day.insert(uuid_key.clone(), day);
    });
    let _ = save_last_day();

    let duration_ticks = settings.duration_seconds.saturating_mul(TICKS_PER_SECOND);

    player.set_walk_speed(settings.walk_speed);
    player
        .add_effect(StatusEffectInstance {
            effect_type: StatusEffectType::Slowness,
            duration: duration_ticks.min(u32::MAX as u64) as u32,
            amplifier: settings.slowness_amplifier,
            ambient: false,
            show_particles: false,
            show_icon: true,
        })
        .await;

    player.send_title_animation(TITLE_FADE_IN_TICKS, TITLE_STAY_TICKS, TITLE_FADE_OUT_TICKS);
    player.show_title(i18n::msg_player("wakeup.start_title", player, &[]));
    player.show_subtitle(i18n::msg_player("wakeup.start_subtitle", player, &[]));
    player.play_sound(Sound::BlockBellResonate, SoundCategory::Master, 0.5, 1.0);

    let locale = i18n::locale_from_str(&player.get_locale());
    let duration_text = format_duration(settings.duration_seconds, locale);
    player.send_system_message(
        i18n::msg_player("wakeup.start_message", player, &[&duration_text]),
        false,
    );

    let end_settings = settings.clone();
    let end_key = uuid_key.clone();
    let task_id = schedule_delayed_task(duration_ticks, move |server: Server| async move {
        finish_wakeup(&server, &end_key, &end_settings).await;
    });
    crate::with_state(|s| {
        s.wakeup_active.insert(uuid_key, task_id);
    });
}

/// Ends the wake-up effect: restores walk speed, removes Slowness and
/// notifies the player if still online. Always clears the tracked state.
async fn finish_wakeup(server: &Server, uuid_key: &str, settings: &Settings) {
    crate::with_state(|s| {
        s.wakeup_active.remove(uuid_key);
    });
    let Some(id) = uuid::parse(uuid_key) else {
        return;
    };
    let Some(player) = server.get_player_by_uuid(id) else {
        return;
    };
    player.set_walk_speed(settings.normal_walk_speed);
    player.remove_effect(StatusEffectType::Slowness);
    player.send_system_message(i18n::msg_player("wakeup.end_message", &player, &[]), false);
    player.play_sound(Sound::EntityPlayerLevelup, SoundCategory::Master, 0.3, 1.0);
}

/// Cancels every active wake-up effect (plugin unload): restores walk
/// speed and removes Slowness on online players.
pub fn cleanup_all(server: &Server) {
    let actives: Vec<(String, u32)> =
        crate::with_state(|s| s.wakeup_active.drain().collect::<Vec<_>>());
    let settings = current_settings();
    for (key, task_id) in actives {
        cancel_task(task_id);
        let Some(id) = uuid::parse(&key) else {
            continue;
        };
        let Some(player) = server.get_player_by_uuid(id) else {
            continue;
        };
        player.set_walk_speed(settings.normal_walk_speed);
        player.remove_effect(StatusEffectType::Slowness);
    }
}

// --- Events ---

/// Applies the wake-up effect on first join of the day.
pub struct JoinHandler;

impl EventHandler<PlayerJoinEvent> for JoinHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerJoinEvent>) {
        if !crate::feature_active(config::FEATURE_WAKEUP) {
            return;
        }
        let Ok(data) = event.get() else { return };
        apply_wakeup(&data.player).await;
    }
}

/// Cancels sprint starts while the wake-up effect is active.
pub struct SprintHandler;

impl EventHandler<PlayerToggleSprintEvent> for SprintHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerToggleSprintEvent>) {
        if !crate::feature_active(config::FEATURE_WAKEUP) {
            return;
        }
        let Ok(mut data) = event.get() else { return };
        if !data.is_sprinting {
            return;
        }
        let settings = current_settings();
        if !settings.enabled || !settings.block_sprint {
            return;
        }
        let uuid_key = data.player.get_id().to_string();
        let active = crate::with_state(|s| s.wakeup_active.contains_key(&uuid_key));
        if !active {
            return;
        }
        data.cancelled = true;
        data.player.send_system_message(
            i18n::msg_player("wakeup.sprint_blocked", &data.player, &[]),
            false,
        );
        let _ = event.set(data);
    }
}

/// Restores walk speed and removes Slowness when a player leaves with the
/// effect active, and cancels the scheduled end task.
pub struct LeaveHandler;

impl EventHandler<PlayerLeaveEvent> for LeaveHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerLeaveEvent>) {
        let Ok(data) = event.get() else { return };
        let uuid_key = data.player.get_id().to_string();
        let task_id = crate::with_state(|s| s.wakeup_active.remove(&uuid_key));
        let Some(task_id) = task_id else { return };
        cancel_task(task_id);
        let settings = current_settings();
        data.player.set_walk_speed(settings.normal_walk_speed);
        data.player.remove_effect(StatusEffectType::Slowness);
    }
}

// --- Commands ---

/// `/wakeup reload`: reloads `wakeup.json` from disk.
pub struct ReloadHandler;

impl CommandHandler for ReloadHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        _args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        crate::require_feature(config::FEATURE_WAKEUP, &sender)?;
        let path = settings_path();
        let loaded = Settings::load(&path);
        let enabled = loaded.enabled;
        crate::with_state(|s| s.wakeup = loaded);
        let key = if enabled {
            "wakeup.reloaded"
        } else {
            "wakeup.reloaded_disabled"
        };
        sender.send_message(i18n::msg_sender(key, &sender, &[]));
        Ok(0)
    }
}

/// Builds the `/wakeup` admin command.
pub fn admin_command() -> Command {
    Command::new(&["wakeup".to_string()], "Manage the wake-up effect")
        .then(CommandNode::literal("reload").execute(ReloadHandler))
        .execute(ReloadHandler)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path(tag: &str, name: &str) -> String {
        let dir = std::env::temp_dir().join(format!(
            "rpumpkin-wakeup-test-{}-{}",
            std::process::id(),
            tag
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        format!("{}/{name}", dir.to_str().unwrap())
    }

    #[test]
    fn settings_defaults_match_script() {
        let settings = Settings::default();
        assert!(!settings.enabled);
        assert_eq!(settings.duration_seconds, 180);
        assert!((settings.walk_speed - 0.14).abs() < f32::EPSILON);
        assert!((settings.normal_walk_speed - 0.2).abs() < f32::EPSILON);
        assert_eq!(settings.slowness_amplifier, 0);
        assert!(settings.block_sprint);
    }

    #[test]
    fn settings_round_trip() {
        let path = temp_path("roundtrip", "wakeup.json");
        let settings = Settings {
            enabled: true,
            duration_seconds: 42,
            walk_speed: 0.1,
            normal_walk_speed: 0.3,
            slowness_amplifier: 2,
            block_sprint: false,
        };
        std::fs::write(&path, settings.to_json()).unwrap();
        let loaded = Settings::load(&path);
        assert!(loaded.enabled);
        assert_eq!(loaded.duration_seconds, 42);
        assert!((loaded.walk_speed - 0.1).abs() < f32::EPSILON);
        assert!((loaded.normal_walk_speed - 0.3).abs() < f32::EPSILON);
        assert_eq!(loaded.slowness_amplifier, 2);
        assert!(!loaded.block_sprint);
    }

    #[test]
    fn settings_load_creates_default_file() {
        let path = temp_path("create", "wakeup.json");
        let loaded = Settings::load(&path);
        assert!(!loaded.enabled);
        assert!(std::fs::read_to_string(&path).is_ok());
    }

    #[test]
    fn settings_load_clamps_values() {
        let path = temp_path("clamp", "wakeup.json");
        std::fs::write(
            &path,
            r#"{"enabled": true, "duration-seconds": 0, "walk-speed": 5.0, "slowness-amplifier": 300}"#,
        )
        .unwrap();
        let loaded = Settings::load(&path);
        assert_eq!(loaded.duration_seconds, 1);
        assert!((loaded.walk_speed - 1.0).abs() < f32::EPSILON);
        assert_eq!(loaded.slowness_amplifier, u8::MAX);
    }

    #[test]
    fn load_last_day_missing_file() {
        let path = temp_path("missing", "wakeup_data.json");
        assert!(load_last_day(&path).is_empty());
    }

    #[test]
    fn load_last_day_reads_entries() {
        let path = temp_path("read", "wakeup_data.json");
        std::fs::write(
            &path,
            r#"{"last-day": {"uuid-1": 20000, "uuid-2": "invalid", "uuid-3": 20001}}"#,
        )
        .unwrap();
        let map = load_last_day(&path);
        assert_eq!(map.len(), 2);
        assert_eq!(map.get("uuid-1"), Some(&20000));
        assert_eq!(map.get("uuid-3"), Some(&20001));
    }

    #[test]
    fn format_duration_whole_minutes() {
        assert_eq!(format_duration(180, Locale::EnUs), "3 minutes");
        assert_eq!(format_duration(60, Locale::FrFr), "1 minute");
    }
}
