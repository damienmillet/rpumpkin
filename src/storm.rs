//! "storm" feature: Zeus storm RP sanction (port of the Skript "orage" script).
//!
//! **Disabled by default.** An admin marks a player as a storm target with
//! `/storm add <player> [ban|warn] [reason...]`. Every `check-interval-ticks`,
//! online targets standing outdoors (highest solid block below the player's
//! feet) are struck by lightning:
//! - `warn`: reduced damage, warning message, target removed (one-time warning).
//! - `ban`: full damage, then the player is banned and kicked, target removed.
//!
//! Targets are persisted in `<data_folder>/storm_data.json` and survive
//! restarts, unlike Skript's volatile variables. Offline targets are struck
//! when they next join and step outdoors (after a configurable join delay).
//!
//! Weather is forced to thunder while at least one target is online, and
//! cleared otherwise (via the console `weather` command, as the Skript does).
//!
//! Two gates must be open for the feature to activate:
//! 1. `"storm": true` in `config.json` (feature toggle, default `false`),
//! 2. `"enabled": true` in `plugins/data/rpumpkin/storm.json` (default `false`).

use std::collections::HashMap;

use pumpkin_plugin_api::command::{
    Arg, ArgumentType, Command, CommandError, CommandNode, CommandSender, ConsumedArgs, StringType,
};
use pumpkin_plugin_api::commands::CommandHandler;
use pumpkin_plugin_api::events::{
    EventHandler, EventRef, PlayerJoinEvent, PlayerLeaveEvent, ServerTickStartEvent,
};
use pumpkin_plugin_api::host::player::BanPlayerOptions;
use pumpkin_plugin_api::host::sounds::{Sound, SoundCategory};
use pumpkin_plugin_api::server::CommandSender as ExecSender;
use pumpkin_plugin_api::text::TextComponent;
use pumpkin_plugin_api::{DamageType, Player, Server};

use crate::i18n;

/// Default interval between storm checks, in ticks (3 seconds).
const DEFAULT_CHECK_INTERVAL_TICKS: u32 = 60;
/// Default delay after join before a target can be struck, in ticks (3 seconds).
const DEFAULT_JOIN_DELAY_TICKS: u32 = 60;
/// Default damage for a "ban" strike (3 hearts).
const DEFAULT_BAN_DAMAGE: f32 = 6.0;
/// Default damage for a "warn" strike (1.5 hearts, half of ban).
const DEFAULT_WARN_DAMAGE: f32 = 3.0;

/// Sanction type for a storm target.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StormType {
    /// Lightning strike then ban + kick.
    Ban,
    /// Lightning strike with reduced damage (one-time warning).
    Warn,
}

impl StormType {
    /// Parses a storm type from a command argument.
    fn parse(raw: &str) -> Option<StormType> {
        match raw.to_lowercase().as_str() {
            "ban" => Some(StormType::Ban),
            "warn" => Some(StormType::Warn),
            _ => None,
        }
    }

    /// Returns the string representation used in JSON storage.
    fn as_str(&self) -> &'static str {
        match self {
            StormType::Ban => "ban",
            StormType::Warn => "warn",
        }
    }
}

/// A storm target.
#[derive(Clone)]
pub struct StormTarget {
    /// Sanction type.
    pub storm_type: StormType,
    /// Optional reason shown to the player.
    pub reason: Option<String>,
    /// Unix timestamp (seconds) when the target becomes eligible to be struck.
    /// Used to enforce the join delay.
    pub eligible_at: u64,
}

/// Feature settings, loaded from `storm.json`.
#[derive(Clone)]
pub struct Settings {
    /// Whether the feature itself is active (second gate after config.json).
    pub enabled: bool,
    /// Tick interval between storm checks.
    pub check_interval_ticks: u32,
    /// Delay after join before a target can be struck, in ticks.
    pub join_delay_ticks: u32,
    /// Damage dealt by a "ban" strike.
    pub ban_damage: f32,
    /// Damage dealt by a "warn" strike.
    pub warn_damage: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            enabled: false,
            check_interval_ticks: DEFAULT_CHECK_INTERVAL_TICKS,
            join_delay_ticks: DEFAULT_JOIN_DELAY_TICKS,
            ban_damage: DEFAULT_BAN_DAMAGE,
            warn_damage: DEFAULT_WARN_DAMAGE,
        }
    }
}

impl Settings {
    /// Loads settings from `path`; creates the file with default values
    /// (disabled) if absent.
    pub fn load(path: &str) -> Settings {
        let mut settings = Settings::default();
        match std::fs::read_to_string(path) {
            Ok(content) => {
                if let Ok(serde_json::Value::Object(map)) = serde_json::from_str(&content) {
                    if let Some(v) = map.get("enabled").and_then(|v| v.as_bool()) {
                        settings.enabled = v;
                    }
                    if let Some(v) = map.get("check-interval-ticks").and_then(|v| v.as_u64()) {
                        settings.check_interval_ticks = (v as u32).clamp(1, 1200);
                    }
                    if let Some(v) = map.get("join-delay-ticks").and_then(|v| v.as_u64()) {
                        settings.join_delay_ticks = (v as u32).clamp(0, 1200);
                    }
                    if let Some(v) = map.get("ban-damage").and_then(|v| v.as_f64()) {
                        settings.ban_damage = (v as f32).clamp(0.0, 100.0);
                    }
                    if let Some(v) = map.get("warn-damage").and_then(|v| v.as_f64()) {
                        settings.warn_damage = (v as f32).clamp(0.0, 100.0);
                    }
                }
            }
            Err(_) => {
                let _ = std::fs::write(path, settings.to_json());
            }
        }
        settings
    }

    /// Persists settings to `path`.
    pub fn save(&self, path: &str) -> Result<(), String> {
        std::fs::write(path, self.to_json()).map_err(|e| e.to_string())
    }

    /// Serializes settings to readable JSON.
    pub fn to_json(&self) -> String {
        let mut map = serde_json::Map::new();
        map.insert("enabled".into(), self.enabled.into());
        map.insert(
            "check-interval-ticks".into(),
            (self.check_interval_ticks as u64).into(),
        );
        map.insert(
            "join-delay-ticks".into(),
            (self.join_delay_ticks as u64).into(),
        );
        map.insert("ban-damage".into(), (self.ban_damage as f64).into());
        map.insert("warn-damage".into(), (self.warn_damage as f64).into());
        serde_json::Value::Object(map).to_string()
    }
}

// --- Target persistence ---

/// Serializes storm targets to JSON.
fn targets_to_json(map: &HashMap<String, StormTarget>) -> String {
    let mut entries: Vec<(&String, &StormTarget)> = map.iter().collect();
    entries.sort_by(|a, b| a.0.cmp(b.0));
    let list: Vec<serde_json::Value> = entries
        .into_iter()
        .map(|(name, t)| {
            let mut e = serde_json::Map::new();
            e.insert("name".into(), name.clone().into());
            e.insert("type".into(), t.storm_type.as_str().into());
            if let Some(reason) = &t.reason {
                e.insert("reason".into(), reason.clone().into());
            }
            e.insert("eligible_at".into(), t.eligible_at.into());
            serde_json::Value::Object(e)
        })
        .collect();
    let mut root = serde_json::Map::new();
    root.insert("targets".into(), serde_json::Value::Array(list));
    serde_json::Value::Object(root).to_string()
}

/// Loads storm targets from `path` (empty map if absent or invalid).
pub fn load_targets(path: &str) -> HashMap<String, StormTarget> {
    let mut map = HashMap::new();
    let Ok(content) = std::fs::read_to_string(path) else {
        return map;
    };
    let Ok(serde_json::Value::Object(root)) = serde_json::from_str(&content) else {
        return map;
    };
    let Some(serde_json::Value::Array(list)) = root.get("targets") else {
        return map;
    };
    for entry in list {
        let Some(obj) = entry.as_object() else {
            continue;
        };
        let name = obj
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        if name.is_empty() {
            continue;
        }
        let storm_type = match obj.get("type").and_then(|v| v.as_str()) {
            Some("ban") => StormType::Ban,
            _ => StormType::Warn,
        };
        let reason = obj
            .get("reason")
            .and_then(|v| v.as_str())
            .map(str::to_string);
        let eligible_at = obj.get("eligible_at").and_then(|v| v.as_u64()).unwrap_or(0);
        map.insert(
            name,
            StormTarget {
                storm_type,
                reason,
                eligible_at,
            },
        );
    }
    map
}

/// Persists the current storm targets to `storm_data.json`.
pub fn save_current_targets() -> Result<(), String> {
    let (folder, json) =
        crate::with_state(|s| (s.data_folder.clone(), targets_to_json(&s.storm_targets)));
    if folder.is_empty() {
        return Ok(());
    }
    let path = format!("{folder}/storm_data.json");
    std::fs::write(&path, json).map_err(|e| e.to_string())
}

/// Returns the settings file path inside the data folder.
fn settings_path() -> String {
    crate::with_state(|s| format!("{}/storm.json", s.data_folder))
}

/// Current unix time in seconds (wall clock).
fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

// --- Weather ---

/// Counts how many storm targets are currently online.
fn count_online_targets(server: &Server) -> usize {
    let names = crate::with_state(|s| s.storm_targets.keys().cloned().collect::<Vec<_>>());
    names
        .iter()
        .filter(|name| server.get_player_by_name(name).is_some())
        .count()
}

/// Updates the weather based on whether any storm target is online.
/// Forces thunder while targets are online, clears otherwise.
async fn update_weather(server: &Server) {
    let online_count = count_online_targets(server);
    if online_count > 0 {
        server
            .execute_command("weather thunder 1000000".to_string(), ExecSender::Console)
            .await;
        let count_str = online_count.to_string();
        crate::broadcast_message(server, "storm.weather_thunder", &[&count_str]);
    } else {
        server
            .execute_command("weather clear 1000000".to_string(), ExecSender::Console)
            .await;
        let has_pending = crate::with_state(|s| !s.storm_targets.is_empty());
        let key = if has_pending {
            "storm.weather_clear_pending"
        } else {
            "storm.weather_clear"
        };
        crate::broadcast_message(server, key, &[]);
    }
}

// --- Strike logic ---

/// Checks if a player is outdoors (sky visible above them).
/// Uses the same logic as the Skript: highest solid block Y < player Y.
fn is_outdoors(player: &Player) -> bool {
    let world = player.get_world();
    let pos = player.get_position();
    let x = pos.0 as i32;
    let y = pos.1 as i32;
    let z = pos.2 as i32;
    let top_y = world.get_top_block_y(x, z);
    top_y < y
}

/// Strikes a target player with lightning and applies the sanction.
async fn strike_target(server: &Server, player: &Player, target: &StormTarget) {
    let world = player.get_world();
    let pos = player.get_position();
    let name = player.get_name();

    world.strike_lightning(pos, false).await;

    let settings = crate::with_state(|s| s.storm.clone());

    match target.storm_type {
        StormType::Ban => {
            player
                .damage(settings.ban_damage, DamageType::LightningBolt)
                .await;
            player.send_system_message(i18n::msg_player("storm.strike_ban", player, &[]), false);
        }
        StormType::Warn => {
            player
                .damage(settings.warn_damage, DamageType::LightningBolt)
                .await;
            player.send_system_message(i18n::msg_player("storm.strike_warn", player, &[]), false);
        }
    }

    if let Some(reason) = &target.reason {
        player.send_system_message(
            i18n::msg_player("storm.strike_reason", player, &[reason]),
            false,
        );
    }

    if target.storm_type == StormType::Ban {
        let empty = String::new();
        let reason_str = target.reason.as_deref().unwrap_or(&empty);
        let ban_reason = i18n::tr_player("storm.ban_reason", player, &[reason_str]);
        let options = BanPlayerOptions {
            reason: Some(TextComponent::from_legacy_string(&ban_reason)),
            kick_if_online: true,
            log_to_console: true,
            ..Default::default()
        };
        player.ban(options).await;
        crate::broadcast_message(server, "storm.ban_broadcast", &[&name]);
    }
}

// --- Events ---

/// Periodic storm check: strikes online targets standing outdoors.
pub struct TickHandler;

impl EventHandler<ServerTickStartEvent> for TickHandler {
    async fn handle(&self, server: Server, event: EventRef<'_, ServerTickStartEvent>) {
        let Ok(data) = event.get() else { return };
        let settings = crate::with_state(|s| s.storm.clone());
        if !settings.enabled {
            return;
        }
        let interval = settings.check_interval_ticks.max(1);
        if data.tick % interval as i32 != 0 {
            return;
        }

        let now = now_unix();
        let targets = crate::with_state(|s| {
            s.storm_targets
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect::<Vec<_>>()
        });

        let mut struck_any = false;
        for (name, target) in &targets {
            let Some(player) = server.get_player_by_name(name) else {
                continue;
            };
            if now < target.eligible_at {
                continue;
            }
            if !is_outdoors(&player) {
                continue;
            }

            strike_target(&server, &player, target).await;

            crate::with_state(|s| {
                s.storm_targets.remove(name);
            });
            struck_any = true;
        }

        if struck_any {
            let _ = save_current_targets();
        }
        update_weather(&server).await;
    }
}

/// Warns a joining player who has a pending storm target.
pub struct JoinHandler;

impl EventHandler<PlayerJoinEvent> for JoinHandler {
    async fn handle(&self, server: Server, event: EventRef<'_, PlayerJoinEvent>) {
        let Ok(data) = event.get() else { return };
        let settings = crate::with_state(|s| s.storm.clone());
        if !settings.enabled {
            return;
        }
        let player = &data.player;
        let name = player.get_name();

        let target = crate::with_state(|s| s.storm_targets.get(&name).cloned());
        let Some(mut target) = target else {
            return;
        };

        target.eligible_at = now_unix() + u64::from(settings.join_delay_ticks) / 20;
        crate::with_state(|s| {
            s.storm_targets.insert(name.clone(), target.clone());
        });
        let _ = save_current_targets();

        player.play_sound(
            Sound::EntityLightningBoltThunder,
            SoundCategory::Weather,
            1.0,
            1.0,
        );

        player.send_system_message(i18n::msg_player("storm.join_warning", player, &[]), false);
        if let Some(reason) = &target.reason {
            player.send_system_message(
                i18n::msg_player("storm.join_reason", player, &[reason]),
                false,
            );
        }

        update_weather(&server).await;
    }
}

/// Updates weather when a target leaves.
pub struct LeaveHandler;

impl EventHandler<PlayerLeaveEvent> for LeaveHandler {
    async fn handle(&self, server: Server, event: EventRef<'_, PlayerLeaveEvent>) {
        let Ok(data) = event.get() else { return };
        let settings = crate::with_state(|s| s.storm.clone());
        if !settings.enabled {
            return;
        }
        let name = data.player.get_name();
        let is_target = crate::with_state(|s| s.storm_targets.contains_key(&name));
        if is_target {
            update_weather(&server).await;
        }
    }
}

// --- Commands ---

/// `/storm add <player> [ban|warn] [reason...]`: adds a storm target.
pub struct AddHandler;

impl CommandHandler for AddHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        let settings = crate::with_state(|s| s.storm.clone());
        if !settings.enabled {
            return Err(CommandError::CommandFailed(i18n::msg_sender(
                "storm.disabled",
                &sender,
                &[],
            )));
        }

        let player_name = crate::arg_string(&args, "player");
        if player_name.is_empty() {
            return Err(CommandError::CommandFailed(i18n::msg_sender(
                "usage.storm_add",
                &sender,
                &[],
            )));
        }

        let storm_type = match args.get_value("type") {
            Arg::Simple(s) => match StormType::parse(&s) {
                Some(t) => t,
                None => {
                    return Err(CommandError::CommandFailed(i18n::msg_sender(
                        "storm.invalid_type",
                        &sender,
                        &[],
                    )))
                }
            },
            _ => StormType::Warn,
        };

        let reason = match args.get_value("reason") {
            Arg::Simple(s) | Arg::Msg(s) if !s.is_empty() => Some(s.clone()),
            _ => None,
        };

        let target = StormTarget {
            storm_type,
            reason: reason.clone(),
            eligible_at: now_unix(),
        };

        crate::with_state(|s| {
            s.storm_targets.insert(player_name.clone(), target);
        });
        let _ = save_current_targets();

        let type_str = storm_type.as_str().to_string();
        let online_player = server.get_player_by_name(&player_name);

        if let Some(ref player) = online_player {
            sender.send_message(i18n::msg_sender(
                "storm.added_online",
                &sender,
                &[&player_name, &type_str],
            ));
            player
                .send_system_message(i18n::msg_player("storm.target_warning", player, &[]), false);
            if let Some(ref r) = reason {
                player.send_system_message(
                    i18n::msg_player("storm.target_reason", player, &[r]),
                    false,
                );
            }
            player.play_sound(
                Sound::EntityLightningBoltThunder,
                SoundCategory::Weather,
                1.0,
                1.0,
            );
        } else {
            sender.send_message(i18n::msg_sender(
                "storm.added_offline",
                &sender,
                &[&player_name, &type_str],
            ));
        }

        update_weather(&server).await;
        Ok(0)
    }
}

/// `/storm remove <player>`: removes a storm target.
pub struct RemoveHandler;

impl CommandHandler for RemoveHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        let player_name = crate::arg_string(&args, "player");
        if player_name.is_empty() {
            return Err(CommandError::CommandFailed(i18n::msg_sender(
                "usage.storm_remove",
                &sender,
                &[],
            )));
        }

        let removed = crate::with_state(|s| s.storm_targets.remove(&player_name).is_some());
        if removed {
            let _ = save_current_targets();
            sender.send_message(i18n::msg_sender("storm.removed", &sender, &[&player_name]));
            update_weather(&server).await;
        } else {
            sender.send_message(i18n::msg_sender(
                "storm.not_found",
                &sender,
                &[&player_name],
            ));
        }
        Ok(0)
    }
}

/// `/storm list`: lists all storm targets.
pub struct ListHandler;

impl CommandHandler for ListHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        _args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        let targets = crate::with_state(|s| {
            s.storm_targets
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect::<Vec<_>>()
        });

        if targets.is_empty() {
            sender.send_message(i18n::msg_sender("storm.list_empty", &sender, &[]));
            return Ok(0);
        }

        sender.send_message(i18n::msg_sender("storm.list_header", &sender, &[]));

        let mut sorted = targets;
        sorted.sort_by(|a, b| a.0.cmp(&b.0));

        for (name, target) in &sorted {
            let online = server.get_player_by_name(name).is_some();
            let status_key = if online {
                "storm.list_online"
            } else {
                "storm.list_offline"
            };
            let type_str = target.storm_type.as_str();
            let reason = target.reason.as_deref().unwrap_or("");
            sender.send_message(i18n::msg_sender(
                status_key,
                &sender,
                &[name, type_str, reason],
            ));
        }
        Ok(sorted.len() as i32)
    }
}

/// `/storm reload`: reloads `storm.json` from disk.
pub struct ReloadHandler;

impl CommandHandler for ReloadHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        _args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        let path = settings_path();
        let loaded = Settings::load(&path);
        let enabled = loaded.enabled;
        crate::with_state(|s| s.storm = loaded);
        let key = if enabled {
            "storm.reloaded"
        } else {
            "storm.reloaded_disabled"
        };
        sender.send_message(i18n::msg_sender(key, &sender, &[]));
        Ok(0)
    }
}

/// Builds the admin `/storm` command.
pub fn admin_command() -> Command {
    Command::new(&["storm".to_string()], "Manage Zeus storm RP sanctions")
        .then(
            CommandNode::literal("add").then(
                CommandNode::argument("player", &ArgumentType::String(StringType::SingleWord))
                    .then(
                        CommandNode::argument(
                            "type",
                            &ArgumentType::String(StringType::SingleWord),
                        )
                        .then(
                            CommandNode::argument(
                                "reason",
                                &ArgumentType::String(StringType::Greedy),
                            )
                            .execute(AddHandler),
                        )
                        .execute(AddHandler),
                    )
                    .execute(AddHandler),
            ),
        )
        .then(
            CommandNode::literal("remove").then(
                CommandNode::argument("player", &ArgumentType::String(StringType::SingleWord))
                    .execute(RemoveHandler),
            ),
        )
        .then(CommandNode::literal("list").execute(ListHandler))
        .then(CommandNode::literal("reload").execute(ReloadHandler))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path(tag: &str, name: &str) -> String {
        let dir = std::env::temp_dir().join(format!(
            "rpumpkin-storm-test-{}-{}",
            std::process::id(),
            tag
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        format!("{}/{name}", dir.to_str().unwrap())
    }

    #[test]
    fn storm_type_parse() {
        assert_eq!(StormType::parse("ban"), Some(StormType::Ban));
        assert_eq!(StormType::parse("warn"), Some(StormType::Warn));
        assert_eq!(StormType::parse("BAN"), Some(StormType::Ban));
        assert_eq!(StormType::parse("Warn"), Some(StormType::Warn));
        assert_eq!(StormType::parse("invalid"), None);
        assert_eq!(StormType::parse(""), None);
    }

    #[test]
    fn storm_type_as_str() {
        assert_eq!(StormType::Ban.as_str(), "ban");
        assert_eq!(StormType::Warn.as_str(), "warn");
    }

    #[test]
    fn default_settings_disabled() {
        let s = Settings::default();
        assert!(!s.enabled);
        assert_eq!(s.check_interval_ticks, DEFAULT_CHECK_INTERVAL_TICKS);
        assert_eq!(s.join_delay_ticks, DEFAULT_JOIN_DELAY_TICKS);
        assert_eq!(s.ban_damage, DEFAULT_BAN_DAMAGE);
        assert_eq!(s.warn_damage, DEFAULT_WARN_DAMAGE);
    }

    #[test]
    fn missing_file_creates_default() {
        let path = temp_path("default", "storm.json");
        let s = Settings::load(&path);
        assert!(!s.enabled);
        assert!(std::path::Path::new(&path).exists());
        let _ = std::fs::remove_dir_all(std::path::Path::new(&path).parent().unwrap());
    }

    #[test]
    fn settings_roundtrip() {
        let path = temp_path("roundtrip", "storm.json");
        let mut s = Settings::default();
        s.enabled = true;
        s.check_interval_ticks = 100;
        s.join_delay_ticks = 40;
        s.ban_damage = 10.0;
        s.warn_damage = 5.0;
        s.save(&path).unwrap();

        let loaded = Settings::load(&path);
        assert!(loaded.enabled);
        assert_eq!(loaded.check_interval_ticks, 100);
        assert_eq!(loaded.join_delay_ticks, 40);
        assert_eq!(loaded.ban_damage, 10.0);
        assert_eq!(loaded.warn_damage, 5.0);
        let _ = std::fs::remove_dir_all(std::path::Path::new(&path).parent().unwrap());
    }

    #[test]
    fn settings_load_custom_json() {
        let path = temp_path("custom", "storm.json");
        std::fs::write(
            &path,
            r#"{
                "enabled": true,
                "check-interval-ticks": 40,
                "join-delay-ticks": 20,
                "ban-damage": 8.0,
                "warn-damage": 4.0
            }"#,
        )
        .unwrap();
        let loaded = Settings::load(&path);
        assert!(loaded.enabled);
        assert_eq!(loaded.check_interval_ticks, 40);
        assert_eq!(loaded.join_delay_ticks, 20);
        assert_eq!(loaded.ban_damage, 8.0);
        assert_eq!(loaded.warn_damage, 4.0);
        let _ = std::fs::remove_dir_all(std::path::Path::new(&path).parent().unwrap());
    }

    #[test]
    fn targets_roundtrip() {
        let path = temp_path("data", "storm_data.json");
        let mut map: HashMap<String, StormTarget> = HashMap::new();
        map.insert(
            "Player1".to_string(),
            StormTarget {
                storm_type: StormType::Ban,
                reason: Some("Griefing".to_string()),
                eligible_at: 1000,
            },
        );
        map.insert(
            "Player2".to_string(),
            StormTarget {
                storm_type: StormType::Warn,
                reason: None,
                eligible_at: 2000,
            },
        );
        std::fs::write(&path, targets_to_json(&map)).unwrap();

        let loaded = load_targets(&path);
        assert_eq!(loaded.len(), 2);

        let t1 = loaded.get("Player1").unwrap();
        assert_eq!(t1.storm_type, StormType::Ban);
        assert_eq!(t1.reason, Some("Griefing".to_string()));
        assert_eq!(t1.eligible_at, 1000);

        let t2 = loaded.get("Player2").unwrap();
        assert_eq!(t2.storm_type, StormType::Warn);
        assert_eq!(t2.reason, None);
        assert_eq!(t2.eligible_at, 2000);

        let _ = std::fs::remove_dir_all(std::path::Path::new(&path).parent().unwrap());
    }

    #[test]
    fn load_targets_missing_file() {
        let path = temp_path("missing", "storm_data.json");
        let _ = std::fs::remove_file(&path);
        assert!(load_targets(&path).is_empty());
        let _ = std::fs::remove_dir_all(std::path::Path::new(&path).parent().unwrap());
    }

    #[test]
    fn load_targets_invalid_json() {
        let path = temp_path("invalid", "storm_data.json");
        std::fs::write(&path, "not valid json").unwrap();
        assert!(load_targets(&path).is_empty());
        let _ = std::fs::remove_dir_all(std::path::Path::new(&path).parent().unwrap());
    }
}
