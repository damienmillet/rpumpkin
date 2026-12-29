//! "growth_delay" feature: realistic plant growth delays.
//!
//! **Disabled by default.** Port of the Skript "pousse-arbres" script: a
//! player-placed plant listed in the configuration cannot grow until a
//! real-time delay has elapsed since planting (e.g. no tree grows during a
//! 72 h RP event when the delay is 4 days).
//!
//! Two gates must be open for the feature to activate:
//! 1. `"growth_delay": true` in `config.json` (feature toggle),
//! 2. `"enabled": true` in `growth_delay.json`.
//!
//! # Behaviour
//!
//! - The delay runs **from planting** in real time (wall clock), for all
//!   plants including incremental ones (crops, sugar cane...): growth is
//!   blocked until the delay elapsed, then vanilla growth resumes freely.
//! - `BlockPlaceEvent` on a listed block records `{world, pos, block,
//!   planted_at}` in `growth_delay_data.json` (persisted, reloaded on
//!   startup — survives restarts, unlike Skript's volatile memory).
//! - `BlockBreakEvent` removes the entry; a plant consumed by growth
//!   (sapling -> tree) is untracked too.
//! - `rules[].bone_meal`: `false` (default) = bone meal is subject to the
//!   same delay; `true` = bone meal stays vanilla instant (bypass).
//! - `untracked`: `"allow"` (default) leaves unlisted blocks on vanilla
//!   behavior; `"block"` cancels their growth server-wide.
//!
//! # Enforcement events (Pumpkin `0.3.1+26.4.1-26.70`)
//!
//! - `StructureGrowEvent` — saplings -> trees, mangrove propagule, giant
//!   mushrooms; covers random tick AND bone meal (carries a `bone_meal`
//!   flag). The event carries **no world**: the tracked planting is
//!   resolved by position, checking each candidate world's block state.
//! - `BlockGrowEvent` — crop random-tick growth only (wheat, carrots,
//!   potatoes, beetroots, torchflower via the shared `CropBlockBase`).
//! - `BlockFertilizeEvent` — generic bone meal path for every plant;
//!   cancelling also prevents bone meal consumption.
//!
//! # Known limits
//!
//! - Random-tick growth of sugar cane, cactus, bamboo, kelp, cocoa, vines,
//!   nether wart, sweet berry bushes and melon/pumpkin stems emits **no
//!   event** in this Pumpkin version: only their bone meal growth can be
//!   delayed. Listed blocks without a known random-tick growth event log a
//!   warning at load/reload (`warn_unknown_blocks`). Covering their random
//!   ticks requires an upstream Pumpkin-MC/Pumpkin PR.
//! - The sapling stage 0 -> 1 transition does not fire `StructureGrowEvent`
//!   (cosmetic only).
//!
//! Settings are persisted in `<data_folder>/growth_delay.json`, tracked
//! plantings in `<data_folder>/growth_delay_data.json`.

use std::collections::{HashMap, HashSet};

use pumpkin_plugin_api::command::{
    Command, CommandError, CommandNode, CommandSender, ConsumedArgs,
};
use pumpkin_plugin_api::commands::CommandHandler;
use pumpkin_plugin_api::common::BlockPos;
use pumpkin_plugin_api::events::{
    BlockBreakEvent, BlockFertilizeEvent, BlockGrowEvent, BlockPlaceEvent, EventHandler, EventRef,
    StructureGrowEvent,
};
use pumpkin_plugin_api::logging::{log, LogLevel};
use pumpkin_plugin_api::Server;

use crate::config;
use crate::i18n;
use crate::sightline::normalize_block;

/// Seconds per unit used by duration strings.
const SECOND: u64 = 1;
const MINUTE: u64 = 60;
const HOUR: u64 = 3600;
const DAY: u64 = 86400;

/// A tracked planting key: (world name, x, y, z).
pub type PlantingKey = (String, i32, i32, i32);

/// Behaviour for blocks not listed in any rule.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Untracked {
    /// Vanilla behavior (default).
    Allow,
    /// Cancel growth server-wide for unlisted blocks.
    Block,
}

/// One growth delay rule.
#[derive(Clone)]
pub struct Rule {
    /// Unique rule identifier (used in logs).
    pub id: String,
    /// Tracked block IDs (normalized, e.g. `minecraft:oak_sapling`).
    pub blocks: HashSet<String>,
    /// Delay from planting, in seconds. 0 = inert rule.
    pub delay_seconds: u64,
    /// true = bone meal stays vanilla instant (bypasses the delay);
    /// false = bone meal is subject to the same delay.
    pub bone_meal: bool,
}

/// Feature settings, loaded from `growth_delay.json`.
#[derive(Clone)]
pub struct Settings {
    /// Whether the feature itself is active (second gate after config.json).
    pub enabled: bool,
    /// Behaviour for blocks not listed in any rule.
    pub untracked: Untracked,
    /// Growth delay rules. First matching rule wins for a given block.
    pub rules: Vec<Rule>,
}

/// A tracked planting.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Planting {
    /// Normalized block ID of the planted plant.
    pub block: String,
    /// Planting time, in unix seconds.
    pub planted_at: u64,
}

/// Known random-tick growth event coverage for a block, used for load-time
/// warnings only (enforcement is event-driven and works for any block whose
/// growth emits one of the handled events).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GrowthKind {
    /// Growth emits `StructureGrowEvent` (saplings, propagule, mushrooms).
    Structure,
    /// Growth emits `BlockGrowEvent` (shared crop random tick).
    Crop,
}

impl Default for Settings {
    fn default() -> Self {
        let blocks = |list: &[&str]| -> HashSet<String> {
            list.iter().map(|b| normalize_block(b)).collect()
        };
        Settings {
            enabled: false,
            untracked: Untracked::Allow,
            rules: vec![
                Rule {
                    id: "trees".to_string(),
                    blocks: blocks(&[
                        "minecraft:oak_sapling",
                        "minecraft:spruce_sapling",
                        "minecraft:birch_sapling",
                        "minecraft:jungle_sapling",
                        "minecraft:acacia_sapling",
                        "minecraft:dark_oak_sapling",
                        "minecraft:pale_oak_sapling",
                        "minecraft:cherry_sapling",
                        "minecraft:poplar_sapling",
                        "minecraft:azalea",
                        "minecraft:flowering_azalea",
                        "minecraft:mangrove_propagule",
                        "minecraft:brown_mushroom",
                        "minecraft:red_mushroom",
                    ]),
                    delay_seconds: 4 * DAY,
                    bone_meal: false,
                },
                Rule {
                    id: "crops".to_string(),
                    blocks: blocks(&[
                        "minecraft:wheat",
                        "minecraft:carrots",
                        "minecraft:potatoes",
                        "minecraft:beetroots",
                        "minecraft:torchflower",
                    ]),
                    delay_seconds: DAY,
                    bone_meal: false,
                },
                Rule {
                    id: "other_plants".to_string(),
                    blocks: blocks(&[
                        "minecraft:sugar_cane",
                        "minecraft:cactus",
                        "minecraft:bamboo",
                        "minecraft:kelp",
                        "minecraft:cocoa",
                        "minecraft:twisting_vines",
                        "minecraft:weeping_vines",
                        "minecraft:nether_wart",
                        "minecraft:sweet_berry_bush",
                        "minecraft:pumpkin_stem",
                        "minecraft:melon_stem",
                    ]),
                    delay_seconds: DAY,
                    bone_meal: false,
                },
            ],
        }
    }
}

/// Parses a readable duration into seconds.
///
/// Units: `s`, `min`, `h`, `d`, combinable (`"1d12h"`, `"30min"`).
/// A bare number is read as seconds (`"90"` -> 90). Returns `None` on
/// invalid input.
pub fn parse_duration(raw: &str) -> Option<u64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Ok(v) = trimmed.parse::<u64>() {
        return Some(v);
    }
    let chars: Vec<char> = trimmed.to_lowercase().chars().collect();
    let mut total: u64 = 0;
    let mut i = 0;
    let mut any = false;
    while i < chars.len() {
        if chars[i].is_whitespace() {
            i += 1;
            continue;
        }
        if !chars[i].is_ascii_digit() {
            return None;
        }
        let start = i;
        while i < chars.len() && chars[i].is_ascii_digit() {
            i += 1;
        }
        let num: u64 = chars[start..i].iter().collect::<String>().parse().ok()?;
        while i < chars.len() && chars[i].is_whitespace() {
            i += 1;
        }
        if i >= chars.len() {
            return None;
        }
        let (mult, len): (u64, usize) = if chars[i..].starts_with(&['m', 'i', 'n']) {
            (MINUTE, 3)
        } else if chars[i] == 's' {
            (SECOND, 1)
        } else if chars[i] == 'h' {
            (HOUR, 1)
        } else if chars[i] == 'd' {
            (DAY, 1)
        } else {
            return None;
        };
        total = total.checked_add(num.checked_mul(mult)?)?;
        i += len;
        any = true;
    }
    if any {
        Some(total)
    } else {
        None
    }
}

/// Formats seconds as a canonical readable duration (`"1d12h"`, `"0s"`).
pub fn format_duration(secs: u64) -> String {
    if secs == 0 {
        return "0s".to_string();
    }
    let d = secs / DAY;
    let h = (secs % DAY) / HOUR;
    let m = (secs % HOUR) / MINUTE;
    let s = secs % MINUTE;
    let mut out = String::new();
    if d > 0 {
        out.push_str(&format!("{d}d"));
    }
    if h > 0 {
        out.push_str(&format!("{h}h"));
    }
    if m > 0 {
        out.push_str(&format!("{m}min"));
    }
    if s > 0 {
        out.push_str(&format!("{s}s"));
    }
    out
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
                    if let Some(v) = map.get("untracked").and_then(|v| v.as_str()) {
                        settings.untracked = match v {
                            "block" => Untracked::Block,
                            _ => Untracked::Allow,
                        };
                    }
                    if let Some(serde_json::Value::Array(rules)) = map.get("rules") {
                        let mut parsed = Vec::new();
                        for (index, entry) in rules.iter().enumerate() {
                            let Some(obj) = entry.as_object() else {
                                continue;
                            };
                            let id = obj
                                .get("id")
                                .and_then(|v| v.as_str())
                                .map(str::to_string)
                                .unwrap_or_else(|| format!("rule{index}"));
                            let blocks: HashSet<String> = obj
                                .get("blocks")
                                .and_then(|v| v.as_array())
                                .map(|list| {
                                    list.iter()
                                        .filter_map(|e| e.as_str().map(normalize_block))
                                        .collect()
                                })
                                .unwrap_or_default();
                            if blocks.is_empty() {
                                continue;
                            }
                            let delay_seconds = obj
                                .get("delay")
                                .and_then(|v| v.as_str())
                                .and_then(parse_duration)
                                .unwrap_or(0);
                            let bone_meal = obj
                                .get("bone_meal")
                                .and_then(|v| v.as_bool())
                                .unwrap_or(false);
                            parsed.push(Rule {
                                id,
                                blocks,
                                delay_seconds,
                                bone_meal,
                            });
                        }
                        settings.rules = parsed;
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
        let rules: Vec<serde_json::Value> = self
            .rules
            .iter()
            .map(|r| {
                let mut blocks: Vec<&String> = r.blocks.iter().collect();
                blocks.sort();
                let mut obj = serde_json::Map::new();
                obj.insert("id".into(), r.id.clone().into());
                obj.insert(
                    "blocks".into(),
                    blocks
                        .into_iter()
                        .map(|b| serde_json::Value::String(b.clone()))
                        .collect::<Vec<_>>()
                        .into(),
                );
                obj.insert("delay".into(), format_duration(r.delay_seconds).into());
                obj.insert("bone_meal".into(), r.bone_meal.into());
                serde_json::Value::Object(obj)
            })
            .collect();
        let mut root = serde_json::Map::new();
        root.insert("enabled".into(), self.enabled.into());
        root.insert(
            "untracked".into(),
            match self.untracked {
                Untracked::Allow => "allow",
                Untracked::Block => "block",
            }
            .into(),
        );
        root.insert("rules".into(), serde_json::Value::Array(rules));
        serde_json::Value::Object(root).to_string()
    }
}

/// Returns the known random-tick growth event coverage for `block`, or
/// `None` when this Pumpkin version emits no event for its random ticks
/// (only bone meal growth can then be delayed).
pub fn growth_kind(block: &str) -> Option<GrowthKind> {
    match block {
        "minecraft:oak_sapling"
        | "minecraft:spruce_sapling"
        | "minecraft:birch_sapling"
        | "minecraft:jungle_sapling"
        | "minecraft:acacia_sapling"
        | "minecraft:dark_oak_sapling"
        | "minecraft:pale_oak_sapling"
        | "minecraft:cherry_sapling"
        | "minecraft:poplar_sapling"
        | "minecraft:azalea"
        | "minecraft:flowering_azalea"
        | "minecraft:mangrove_propagule"
        | "minecraft:brown_mushroom"
        | "minecraft:red_mushroom" => Some(GrowthKind::Structure),
        "minecraft:wheat"
        | "minecraft:carrots"
        | "minecraft:potatoes"
        | "minecraft:beetroots"
        | "minecraft:torchflower" => Some(GrowthKind::Crop),
        _ => None,
    }
}

/// Returns the sorted list of configured blocks without a known
/// random-tick growth event (bone meal only can be delayed for them).
pub fn unknown_growth_blocks(settings: &Settings) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for rule in &settings.rules {
        for block in &rule.blocks {
            if growth_kind(block).is_none() && !out.contains(block) {
                out.push(block.clone());
            }
        }
    }
    out.sort();
    out
}

/// Logs a warning for each configured block without a known random-tick
/// growth event.
pub fn warn_unknown_blocks(settings: &Settings) {
    for block in unknown_growth_blocks(settings) {
        log(
            LogLevel::Warn,
            &format!(
                "[growthdelay] block {block} has no known random-tick growth event in this Pumpkin version: only bone meal growth can be delayed (an upstream Pumpkin PR is needed to cover random ticks)"
            ),
        );
    }
}

/// Returns the first rule tracking `block`, if any.
pub fn rule_for<'a>(settings: &'a Settings, block: &str) -> Option<&'a Rule> {
    settings.rules.iter().find(|r| r.blocks.contains(block))
}

/// Returns whether a growth attempt on a tracked planting must be cancelled.
///
/// `is_bone_meal` marks bone meal growth: with `rule.bone_meal == true` it
/// bypasses the delay (vanilla instant), otherwise it is subject to the same
/// delay as natural growth.
pub fn should_cancel(rule: &Rule, planted_at: u64, now: u64, is_bone_meal: bool) -> bool {
    if is_bone_meal && rule.bone_meal {
        return false;
    }
    now.saturating_sub(planted_at) < rule.delay_seconds
}

/// Returns whether growth of untracked blocks must be cancelled.
pub fn untracked_cancels(settings: &Settings) -> bool {
    settings.untracked == Untracked::Block
}

/// Current unix time in seconds (wall clock).
pub fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Serializes tracked plantings to JSON.
fn plantings_to_json(map: &HashMap<PlantingKey, Planting>) -> String {
    let mut entries: Vec<(&PlantingKey, &Planting)> = map.iter().collect();
    entries.sort_by(|a, b| a.0.cmp(b.0));
    let list: Vec<serde_json::Value> = entries
        .into_iter()
        .map(|(k, p)| {
            let mut e = serde_json::Map::new();
            e.insert("world".into(), k.0.clone().into());
            e.insert("x".into(), (k.1 as i64).into());
            e.insert("y".into(), (k.2 as i64).into());
            e.insert("z".into(), (k.3 as i64).into());
            e.insert("block".into(), p.block.clone().into());
            e.insert("planted_at".into(), p.planted_at.into());
            serde_json::Value::Object(e)
        })
        .collect();
    let mut root = serde_json::Map::new();
    root.insert("plantings".into(), serde_json::Value::Array(list));
    serde_json::Value::Object(root).to_string()
}

/// Loads tracked plantings from `path` (empty map if absent or invalid).
pub fn load_plantings(path: &str) -> HashMap<PlantingKey, Planting> {
    let mut map = HashMap::new();
    let Ok(content) = std::fs::read_to_string(path) else {
        return map;
    };
    let Ok(serde_json::Value::Object(root)) = serde_json::from_str(&content) else {
        return map;
    };
    let Some(serde_json::Value::Array(list)) = root.get("plantings") else {
        return map;
    };
    for entry in list {
        let Some(obj) = entry.as_object() else {
            continue;
        };
        let world = obj
            .get("world")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        let raw_block = obj
            .get("block")
            .and_then(|v| v.as_str())
            .unwrap_or_default();
        if world.is_empty() || raw_block.is_empty() {
            continue;
        }
        let x = obj.get("x").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
        let y = obj.get("y").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
        let z = obj.get("z").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
        let planted_at = obj.get("planted_at").and_then(|v| v.as_u64()).unwrap_or(0);
        map.insert(
            (world, x, y, z),
            Planting {
                block: normalize_block(raw_block),
                planted_at,
            },
        );
    }
    map
}

/// Persists the current tracked plantings to `growth_delay_data.json`.
pub fn save_current_plantings() -> Result<(), String> {
    let (folder, json) =
        crate::with_state(|s| (s.data_folder.clone(), plantings_to_json(&s.plantings)));
    if folder.is_empty() {
        return Ok(());
    }
    let path = format!("{folder}/growth_delay_data.json");
    std::fs::write(&path, json).map_err(|e| e.to_string())
}

/// Returns the settings file path inside the data folder.
fn settings_path() -> String {
    crate::with_state(|s| format!("{}/growth_delay.json", s.data_folder))
}

/// Returns a clone of the current feature settings.
fn current_settings() -> Settings {
    crate::with_state(|s| s.growth_delay.clone())
}

/// Records a planting and persists it.
fn track(world_name: &str, pos: BlockPos, block: &str) {
    crate::with_state(|s| {
        s.plantings.insert(
            (world_name.to_string(), pos.x, pos.y, pos.z),
            Planting {
                block: block.to_string(),
                planted_at: now_unix(),
            },
        );
    });
    let _ = save_current_plantings();
}

/// Removes a tracked planting; persists only when an entry was removed.
/// Returns whether an entry was removed.
fn untrack_key(key: &PlantingKey) -> bool {
    let removed = crate::with_state(|s| s.plantings.remove(key).is_some());
    if removed {
        let _ = save_current_plantings();
    }
    removed
}

/// Returns the tracked planting at `key`, if any.
fn planting_at(key: &PlantingKey) -> Option<Planting> {
    crate::with_state(|s| s.plantings.get(key).cloned())
}

/// Builds the planting key for a world name and position.
fn key_of(world_name: &str, pos: BlockPos) -> PlantingKey {
    (world_name.to_string(), pos.x, pos.y, pos.z)
}

/// Resolves the tracked planting for a `StructureGrowEvent`, which carries
/// no world: candidates are the tracked plantings at the same position,
/// and the world is identified by checking which candidate world still has
/// the tracked block at that position.
fn resolve_planting(server: &Server, pos: BlockPos) -> Option<(PlantingKey, Planting)> {
    let candidates = crate::with_state(|s| {
        s.plantings
            .iter()
            .filter(|(k, _)| k.1 == pos.x && k.2 == pos.y && k.3 == pos.z)
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect::<Vec<_>>()
    });
    for (key, planting) in candidates {
        let Some(world) = server.get_world_by_name(&key.0) else {
            continue;
        };
        let current = normalize_block(&world.get_block_state(pos).block_name);
        if current == planting.block {
            return Some((key, planting));
        }
    }
    None
}

// --- Events ---

/// Tracks plantings of configured blocks.
pub struct PlaceHandler;

impl EventHandler<BlockPlaceEvent> for PlaceHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, BlockPlaceEvent>) {
        if !crate::feature_active(config::FEATURE_GROWTH_DELAY) {
            return;
        }
        let Ok(data) = event.get() else { return };
        if data.cancelled {
            return;
        }
        let settings = current_settings();
        if !settings.enabled {
            return;
        }
        let block = normalize_block(&data.block_placed);
        if rule_for(&settings, &block).is_none() {
            return;
        }
        let world = data.player.get_world();
        track(&world.get_name(), data.block_pos, &block);
    }
}

/// Untracks broken plants.
pub struct BreakHandler;

impl EventHandler<BlockBreakEvent> for BreakHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, BlockBreakEvent>) {
        if !crate::feature_active(config::FEATURE_GROWTH_DELAY) {
            return;
        }
        let Ok(data) = event.get() else { return };
        if data.cancelled {
            return;
        }
        if !current_settings().enabled {
            return;
        }
        let key = key_of(&data.target_world.get_name(), data.block_pos);
        untrack_key(&key);
    }
}

/// Delays crop random-tick growth (`BlockGrowEvent`).
pub struct GrowHandler;

impl EventHandler<BlockGrowEvent> for GrowHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, BlockGrowEvent>) {
        if !crate::feature_active(config::FEATURE_GROWTH_DELAY) {
            return;
        }
        let Ok(mut data) = event.get() else { return };
        if data.cancelled {
            return;
        }
        let settings = current_settings();
        if !settings.enabled {
            return;
        }
        let key = key_of(&data.target_world.get_name(), data.block_pos);
        let block = normalize_block(&data.old_block);
        match planting_at(&key) {
            Some(planting) => {
                if planting.block != block {
                    untrack_key(&key);
                    return;
                }
                let Some(rule) = rule_for(&settings, &block) else {
                    return;
                };
                if should_cancel(rule, planting.planted_at, now_unix(), false) {
                    data.cancelled = true;
                    let _ = event.set(data);
                }
            }
            None => {
                if untracked_cancels(&settings) {
                    data.cancelled = true;
                    let _ = event.set(data);
                }
            }
        }
    }
}

/// Delays bone meal growth for every plant (`BlockFertilizeEvent`).
pub struct FertilizeHandler;

impl EventHandler<BlockFertilizeEvent> for FertilizeHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, BlockFertilizeEvent>) {
        if !crate::feature_active(config::FEATURE_GROWTH_DELAY) {
            return;
        }
        let Ok(mut data) = event.get() else { return };
        if data.cancelled {
            return;
        }
        let settings = current_settings();
        if !settings.enabled {
            return;
        }
        let key = key_of(&data.target_world.get_name(), data.block_pos);
        let Some(planting) = planting_at(&key) else {
            if untracked_cancels(&settings) {
                data.cancelled = true;
                let _ = event.set(data);
            }
            return;
        };
        let current =
            normalize_block(&data.target_world.get_block_state(data.block_pos).block_name);
        if current != planting.block {
            untrack_key(&key);
            return;
        }
        let Some(rule) = rule_for(&settings, &planting.block) else {
            return;
        };
        if should_cancel(rule, planting.planted_at, now_unix(), true) {
            data.cancelled = true;
            let _ = event.set(data);
        }
    }
}

/// Delays tree/mushroom growth (`StructureGrowEvent`, random tick and bone
/// meal). The event carries no world: the planting is resolved by position.
pub struct StructureGrowHandler;

impl EventHandler<StructureGrowEvent> for StructureGrowHandler {
    async fn handle(&self, server: Server, event: EventRef<'_, StructureGrowEvent>) {
        if !crate::feature_active(config::FEATURE_GROWTH_DELAY) {
            return;
        }
        let Ok(mut data) = event.get() else { return };
        if data.cancelled {
            return;
        }
        let settings = current_settings();
        if !settings.enabled {
            return;
        }
        let Some((key, planting)) = resolve_planting(&server, data.pos) else {
            if untracked_cancels(&settings) {
                data.cancelled = true;
                let _ = event.set(data);
            }
            return;
        };
        let Some(rule) = rule_for(&settings, &planting.block) else {
            return;
        };
        if should_cancel(rule, planting.planted_at, now_unix(), data.bone_meal) {
            data.cancelled = true;
            let _ = event.set(data);
            return;
        }
        // Growth allowed: the plant is consumed (sapling -> tree).
        untrack_key(&key);
    }
}

// --- Commands ---

use pumpkin_plugin_api::command::{Arg, ArgumentType, StringType};
use pumpkin_plugin_api::text::TextComponent;

/// `/growthdelay reload`: reloads `growth_delay.json` from disk.
pub struct ReloadHandler;

impl CommandHandler for ReloadHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        _args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        crate::require_feature(config::FEATURE_GROWTH_DELAY, &sender)?;
        let path = settings_path();
        let loaded = Settings::load(&path);
        let rules = loaded.rules.len();
        let enabled = loaded.enabled;
        warn_unknown_blocks(&loaded);
        crate::with_state(|s| s.growth_delay = loaded);
        let rules_str = rules.to_string();
        let key = if enabled {
            "growthdelay.reloaded"
        } else {
            "growthdelay.reloaded_disabled"
        };
        sender.send_message(i18n::msg_sender(key, &sender, &[&rules_str]));
        Ok(rules as i32)
    }
}

/// `/growthdelay get`: displays current settings.
pub struct GetHandler;

impl CommandHandler for GetHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        _args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        crate::require_feature(config::FEATURE_GROWTH_DELAY, &sender)?;
        let settings = crate::with_state(|s| s.growth_delay.clone());
        let locale = i18n::locale_of_sender(&sender);
        let untracked_str = match settings.untracked {
            Untracked::Allow => "allow",
            Untracked::Block => "block",
        };
        let mut lines = vec![
            i18n::tr("growthdelay.get_header", locale, &[]),
            i18n::tr(
                "growthdelay.get.enabled",
                locale,
                &[&settings.enabled.to_string()],
            ),
            i18n::tr("growthdelay.get.untracked", locale, &[untracked_str]),
        ];
        for rule in &settings.rules {
            let mut blocks: Vec<&String> = rule.blocks.iter().collect();
            blocks.sort();
            let blocks_str = blocks
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            lines.push(i18n::tr(
                "growthdelay.get.rule",
                locale,
                &[
                    &rule.id,
                    &format_duration(rule.delay_seconds),
                    &rule.bone_meal.to_string(),
                    &blocks_str,
                ],
            ));
        }
        sender.send_message(TextComponent::from_legacy_string(&lines.join("\n")));
        Ok(settings.rules.len() as i32)
    }
}

/// `/growthdelay set enabled|untracked <value>`: updates a scalar setting.
pub struct SetHandler {
    key: &'static str,
}

impl CommandHandler for SetHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        crate::require_feature(config::FEATURE_GROWTH_DELAY, &sender)?;
        let raw = crate::arg_string(&args, "value");
        let bool_val = match args.get_value("value") {
            Arg::Bool(b) => Some(b),
            _ => None,
        };
        let result = crate::with_state(|s| {
            let settings = &mut s.growth_delay;
            let path = format!("{}/growth_delay.json", s.data_folder);
            match self.key {
                "enabled" => match bool_val {
                    Some(b) => {
                        settings.enabled = b;
                        let _ = settings.save(&path);
                        Ok(b.to_string())
                    }
                    None => Err(()),
                },
                "untracked" => match raw.as_str() {
                    "allow" => {
                        settings.untracked = Untracked::Allow;
                        let _ = settings.save(&path);
                        Ok("allow".to_string())
                    }
                    "block" => {
                        settings.untracked = Untracked::Block;
                        let _ = settings.save(&path);
                        Ok("block".to_string())
                    }
                    _ => Err(()),
                },
                _ => Err(()),
            }
        });
        match result {
            Ok(value_str) => {
                sender.send_message(i18n::msg_sender(
                    "growthdelay.set_ok",
                    &sender,
                    &[self.key, &value_str],
                ));
                Ok(1)
            }
            Err(()) => Err(CommandError::CommandFailed(i18n::msg_sender(
                "growthdelay.set_invalid",
                &sender,
                &[self.key],
            ))),
        }
    }
}

/// `/growthdelay rule list`: lists all rules.
pub struct RuleListHandler;

impl CommandHandler for RuleListHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        _args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        crate::require_feature(config::FEATURE_GROWTH_DELAY, &sender)?;
        let settings = crate::with_state(|s| s.growth_delay.clone());
        if settings.rules.is_empty() {
            sender.send_message(i18n::msg_sender(
                "growthdelay.rule_list_empty",
                &sender,
                &[],
            ));
            return Ok(0);
        }
        let locale = i18n::locale_of_sender(&sender);
        let mut lines = vec![i18n::tr("growthdelay.rule_list_header", locale, &[])];
        for rule in &settings.rules {
            lines.push(i18n::tr(
                "growthdelay.rule_entry",
                locale,
                &[
                    &rule.id,
                    &format_duration(rule.delay_seconds),
                    &rule.bone_meal.to_string(),
                    &rule.blocks.len().to_string(),
                ],
            ));
        }
        sender.send_message(TextComponent::from_legacy_string(&lines.join("\n")));
        Ok(settings.rules.len() as i32)
    }
}

/// `/growthdelay rule add <id> <delay> [bone_meal]`: adds a new rule.
pub struct RuleAddHandler;

impl CommandHandler for RuleAddHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        crate::require_feature(config::FEATURE_GROWTH_DELAY, &sender)?;
        let id = crate::arg_string(&args, "id");
        if id.is_empty() {
            return Err(CommandError::CommandFailed(i18n::msg_sender(
                "usage.growthdelay_rule_add",
                &sender,
                &[],
            )));
        }
        let delay_raw = crate::arg_string(&args, "delay");
        let delay_seconds = match parse_duration(&delay_raw) {
            Some(d) => d,
            None => {
                return Err(CommandError::CommandFailed(i18n::msg_sender(
                    "growthdelay.rule_invalid_delay",
                    &sender,
                    &[&delay_raw],
                )))
            }
        };
        let bone_meal = match args.get_value("bone_meal") {
            Arg::Bool(b) => b,
            _ => false,
        };
        let exists = crate::with_state(|s| {
            let settings = &mut s.growth_delay;
            if settings.rules.iter().any(|r| r.id == id) {
                return true;
            }
            settings.rules.push(Rule {
                id: id.clone(),
                blocks: HashSet::new(),
                delay_seconds,
                bone_meal,
            });
            let _ = settings.save(&format!("{}/growth_delay.json", s.data_folder));
            false
        });
        if exists {
            return Err(CommandError::CommandFailed(i18n::msg_sender(
                "growthdelay.rule_already_exists",
                &sender,
                &[&id],
            )));
        }
        let delay_str = format_duration(delay_seconds);
        sender.send_message(i18n::msg_sender(
            "growthdelay.rule_added",
            &sender,
            &[&id, &delay_str],
        ));
        Ok(1)
    }
}

/// `/growthdelay rule remove <id>`: removes a rule.
pub struct RuleRemoveHandler;

impl CommandHandler for RuleRemoveHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        crate::require_feature(config::FEATURE_GROWTH_DELAY, &sender)?;
        let id = crate::arg_string(&args, "id");
        let removed = crate::with_state(|s| {
            let settings = &mut s.growth_delay;
            let len_before = settings.rules.len();
            settings.rules.retain(|r| r.id != id);
            let removed = settings.rules.len() < len_before;
            if removed {
                let _ = settings.save(&format!("{}/growth_delay.json", s.data_folder));
            }
            removed
        });
        if !removed {
            return Err(CommandError::CommandFailed(i18n::msg_sender(
                "growthdelay.rule_not_found",
                &sender,
                &[&id],
            )));
        }
        sender.send_message(i18n::msg_sender(
            "growthdelay.rule_removed",
            &sender,
            &[&id],
        ));
        Ok(1)
    }
}

/// `/growthdelay rule block add|remove <rule_id> <block>`: manages blocks in a rule.
pub struct RuleBlockHandler {
    add: bool,
}

impl CommandHandler for RuleBlockHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        crate::require_feature(config::FEATURE_GROWTH_DELAY, &sender)?;
        let rule_id = crate::arg_string(&args, "rule_id");
        let raw_block = crate::arg_string(&args, "block");
        if rule_id.is_empty() || raw_block.is_empty() {
            return Err(CommandError::CommandFailed(i18n::msg_sender(
                "usage.growthdelay_rule_block",
                &sender,
                &[],
            )));
        }
        let block = normalize_block(&raw_block);
        if pumpkin_plugin_api::world::resolve_block_state(&block, &[]).is_none() {
            return Err(CommandError::CommandFailed(i18n::msg_sender(
                "error.unknown_block",
                &sender,
                &[&raw_block],
            )));
        }
        let result = crate::with_state(|s| {
            let settings = &mut s.growth_delay;
            let Some(rule) = settings.rules.iter_mut().find(|r| r.id == rule_id) else {
                return Err("not_found");
            };
            let changed = if self.add {
                rule.blocks.insert(block.clone())
            } else {
                rule.blocks.remove(&block)
            };
            if changed {
                let _ = settings.save(&format!("{}/growth_delay.json", s.data_folder));
            }
            Ok(changed)
        });
        match result {
            Err(_) => Err(CommandError::CommandFailed(i18n::msg_sender(
                "growthdelay.rule_not_found",
                &sender,
                &[&rule_id],
            ))),
            Ok(changed) => {
                let key = match (self.add, changed) {
                    (true, true) => "growthdelay.rule_block_added",
                    (true, false) => "growthdelay.rule_block_already_present",
                    (false, true) => "growthdelay.rule_block_removed",
                    (false, false) => "growthdelay.rule_block_not_present",
                };
                sender.send_message(i18n::msg_sender(key, &sender, &[&block, &rule_id]));
                Ok(if changed { 1 } else { 0 })
            }
        }
    }
}

/// `/growthdelay rule set delay|bonemeal <rule_id> <value>`: updates a rule property.
pub struct RuleSetHandler {
    field: &'static str,
}

impl CommandHandler for RuleSetHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        crate::require_feature(config::FEATURE_GROWTH_DELAY, &sender)?;
        let rule_id = crate::arg_string(&args, "rule_id");
        let raw_value = crate::arg_string(&args, "value");
        let bool_val = match args.get_value("value") {
            Arg::Bool(b) => Some(b),
            _ => None,
        };
        let result = crate::with_state(|s| {
            let settings = &mut s.growth_delay;
            let Some(rule) = settings.rules.iter_mut().find(|r| r.id == rule_id) else {
                return Err("not_found");
            };
            match self.field {
                "delay" => match parse_duration(&raw_value) {
                    Some(d) => {
                        rule.delay_seconds = d;
                        let _ = settings.save(&format!("{}/growth_delay.json", s.data_folder));
                        Ok(format_duration(d))
                    }
                    None => Err("invalid_delay"),
                },
                "bonemeal" => match bool_val {
                    Some(b) => {
                        rule.bone_meal = b;
                        let _ = settings.save(&format!("{}/growth_delay.json", s.data_folder));
                        Ok(b.to_string())
                    }
                    None => Err("invalid_bool"),
                },
                _ => Err("unknown_field"),
            }
        });
        match result {
            Err("not_found") => Err(CommandError::CommandFailed(i18n::msg_sender(
                "growthdelay.rule_not_found",
                &sender,
                &[&rule_id],
            ))),
            Err(_) => Err(CommandError::CommandFailed(i18n::msg_sender(
                "growthdelay.rule_set_invalid",
                &sender,
                &[self.field, &raw_value],
            ))),
            Ok(value_str) => {
                sender.send_message(i18n::msg_sender(
                    "growthdelay.rule_set_ok",
                    &sender,
                    &[self.field, &rule_id, &value_str],
                ));
                Ok(1)
            }
        }
    }
}

/// Builds the admin `/growthdelay` command.
pub fn admin_command() -> Command {
    let str_arg =
        |name: &str| CommandNode::argument(name, &ArgumentType::String(StringType::SingleWord));
    Command::new(&["growthdelay".to_string()], "Manage plant growth delays")
        .then(CommandNode::literal("reload").execute(ReloadHandler))
        .then(CommandNode::literal("get").execute(GetHandler))
        .then(
            CommandNode::literal("set")
                .then(
                    CommandNode::literal("enabled").then(
                        CommandNode::argument("value", &ArgumentType::Bool)
                            .execute(SetHandler { key: "enabled" }),
                    ),
                )
                .then(
                    CommandNode::literal("untracked")
                        .then(str_arg("value").execute(SetHandler { key: "untracked" })),
                ),
        )
        .then(
            CommandNode::literal("rule")
                .then(CommandNode::literal("list").execute(RuleListHandler))
                .then(
                    CommandNode::literal("add").then(
                        str_arg("id").then(
                            str_arg("delay").then(
                                CommandNode::argument("bone_meal", &ArgumentType::Bool)
                                    .execute(RuleAddHandler)
                                    .execute(RuleAddHandler),
                            ),
                        ),
                    ),
                )
                .then(CommandNode::literal("remove").then(str_arg("id").execute(RuleRemoveHandler)))
                .then(
                    CommandNode::literal("block")
                        .then(
                            CommandNode::literal("add")
                                .then(str_arg("rule_id").then(
                                    str_arg("block").execute(RuleBlockHandler { add: true }),
                                )),
                        )
                        .then(
                            CommandNode::literal("remove").then(
                                str_arg("rule_id").then(
                                    str_arg("block").execute(RuleBlockHandler { add: false }),
                                ),
                            ),
                        ),
                )
                .then(
                    CommandNode::literal("set")
                        .then(
                            CommandNode::literal("delay").then(
                                str_arg("rule_id").then(
                                    str_arg("value").execute(RuleSetHandler { field: "delay" }),
                                ),
                            ),
                        )
                        .then(
                            CommandNode::literal("bonemeal").then(
                                str_arg("rule_id").then(
                                    CommandNode::argument("value", &ArgumentType::Bool)
                                        .execute(RuleSetHandler { field: "bonemeal" }),
                                ),
                            ),
                        ),
                ),
        )
        .execute(GetHandler)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path(tag: &str, name: &str) -> String {
        let dir =
            std::env::temp_dir().join(format!("rpumpkin-gd-test-{}-{}", std::process::id(), tag));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        format!("{}/{name}", dir.to_str().unwrap())
    }

    #[test]
    fn parse_duration_units() {
        assert_eq!(parse_duration("4d"), Some(4 * DAY));
        assert_eq!(parse_duration("72h"), Some(72 * HOUR));
        assert_eq!(parse_duration("30min"), Some(30 * MINUTE));
        assert_eq!(parse_duration("45s"), Some(45));
        assert_eq!(parse_duration("90"), Some(90));
        assert_eq!(parse_duration("0s"), Some(0));
        assert_eq!(parse_duration(" 2h "), Some(2 * HOUR));
    }

    #[test]
    fn parse_duration_combined() {
        assert_eq!(parse_duration("1d12h"), Some(DAY + 12 * HOUR));
        assert_eq!(
            parse_duration("1d12h30min15s"),
            Some(DAY + 12 * HOUR + 30 * MINUTE + 15)
        );
        assert_eq!(parse_duration("1d 12h"), Some(DAY + 12 * HOUR));
    }

    #[test]
    fn parse_duration_invalid() {
        assert_eq!(parse_duration(""), None);
        assert_eq!(parse_duration("abc"), None);
        assert_eq!(parse_duration("4x"), None);
        assert_eq!(parse_duration("1d12"), None);
        assert_eq!(parse_duration("min"), None);
    }

    #[test]
    fn format_duration_roundtrip() {
        for secs in [0u64, 1, 59, 90, 3600, 86400, 345600, 131415] {
            assert_eq!(parse_duration(&format_duration(secs)), Some(secs));
        }
        assert_eq!(format_duration(0), "0s");
        assert_eq!(format_duration(4 * DAY), "4d");
        assert_eq!(format_duration(DAY + 12 * HOUR), "1d12h");
    }

    #[test]
    fn should_cancel_matrix() {
        let mut rule = Rule {
            id: "t".to_string(),
            blocks: HashSet::new(),
            delay_seconds: 100,
            bone_meal: false,
        };
        // Before the delay: cancelled, for random tick and bone meal alike.
        assert!(should_cancel(&rule, 1000, 1050, false));
        assert!(should_cancel(&rule, 1000, 1050, true));
        // Delay elapsed: allowed.
        assert!(!should_cancel(&rule, 1000, 1100, false));
        assert!(!should_cancel(&rule, 1000, 1100, true));
        // bone_meal: true bypasses the delay for bone meal only.
        rule.bone_meal = true;
        assert!(!should_cancel(&rule, 1000, 1050, true));
        assert!(should_cancel(&rule, 1000, 1050, false));
        // Inert rule (delay 0): never cancels.
        rule.delay_seconds = 0;
        rule.bone_meal = false;
        assert!(!should_cancel(&rule, 1000, 1001, false));
        assert!(!should_cancel(&rule, 1000, 1001, true));
    }

    #[test]
    fn default_settings_disabled() {
        let s = Settings::default();
        assert!(!s.enabled);
        assert_eq!(s.untracked, Untracked::Allow);
        assert_eq!(s.rules.len(), 3);
        assert_eq!(s.rules[0].delay_seconds, 4 * DAY);
        assert!(s.rules[0].blocks.contains("minecraft:oak_sapling"));
        assert!(!s.rules[0].bone_meal);
    }

    #[test]
    fn missing_file_creates_default() {
        let path = temp_path("default", "growth_delay.json");
        let s = Settings::load(&path);
        assert!(!s.enabled);
        assert!(std::path::Path::new(&path).exists());
        let _ = std::fs::remove_dir_all(std::path::Path::new(&path).parent().unwrap());
    }

    #[test]
    fn settings_roundtrip() {
        let path = temp_path("roundtrip", "growth_delay.json");
        let mut s = Settings::default();
        s.enabled = true;
        s.untracked = Untracked::Block;
        s.rules[0].delay_seconds = 2 * HOUR;
        s.rules[0].bone_meal = true;
        s.save(&path).unwrap();

        let loaded = Settings::load(&path);
        assert!(loaded.enabled);
        assert_eq!(loaded.untracked, Untracked::Block);
        assert_eq!(loaded.rules.len(), 3);
        assert_eq!(loaded.rules[0].delay_seconds, 2 * HOUR);
        assert!(loaded.rules[0].bone_meal);
        let _ = std::fs::remove_dir_all(std::path::Path::new(&path).parent().unwrap());
    }

    #[test]
    fn settings_load_custom_json() {
        let path = temp_path("custom", "growth_delay.json");
        std::fs::write(
            &path,
            r#"{
                "enabled": true,
                "untracked": "block",
                "rules": [
                    { "id": "custom", "blocks": ["oak_sapling", "minecraft:wheat"], "delay": "2h", "bone_meal": true },
                    { "blocks": [], "delay": "1d" }
                ]
            }"#,
        )
        .unwrap();
        let loaded = Settings::load(&path);
        assert!(loaded.enabled);
        assert_eq!(loaded.untracked, Untracked::Block);
        assert_eq!(loaded.rules.len(), 1);
        let rule = &loaded.rules[0];
        assert_eq!(rule.id, "custom");
        assert!(rule.blocks.contains("minecraft:oak_sapling"));
        assert!(rule.blocks.contains("minecraft:wheat"));
        assert_eq!(rule.delay_seconds, 2 * HOUR);
        assert!(rule.bone_meal);
        let _ = std::fs::remove_dir_all(std::path::Path::new(&path).parent().unwrap());
    }

    #[test]
    fn rule_for_first_match() {
        let mut s = Settings::default();
        s.rules.push(Rule {
            id: "override".to_string(),
            blocks: ["minecraft:oak_sapling".to_string()].into_iter().collect(),
            delay_seconds: 1,
            bone_meal: true,
        });
        // First matching rule wins.
        assert_eq!(rule_for(&s, "minecraft:oak_sapling").unwrap().id, "trees");
        assert!(rule_for(&s, "minecraft:stone").is_none());
    }

    #[test]
    fn growth_kind_coverage() {
        assert_eq!(
            growth_kind("minecraft:oak_sapling"),
            Some(GrowthKind::Structure)
        );
        assert_eq!(
            growth_kind("minecraft:mangrove_propagule"),
            Some(GrowthKind::Structure)
        );
        assert_eq!(growth_kind("minecraft:wheat"), Some(GrowthKind::Crop));
        assert_eq!(growth_kind("minecraft:torchflower"), Some(GrowthKind::Crop));
        assert_eq!(growth_kind("minecraft:sugar_cane"), None);
        assert_eq!(growth_kind("minecraft:nether_wart"), None);
        assert_eq!(growth_kind("minecraft:stone"), None);
    }

    #[test]
    fn unknown_blocks_listed() {
        let s = Settings::default();
        let unknown = unknown_growth_blocks(&s);
        assert!(unknown.contains(&"minecraft:sugar_cane".to_string()));
        assert!(unknown.contains(&"minecraft:nether_wart".to_string()));
        assert!(!unknown.contains(&"minecraft:oak_sapling".to_string()));
        assert!(!unknown.contains(&"minecraft:wheat".to_string()));
    }

    #[test]
    fn plantings_roundtrip() {
        let path = temp_path("data", "growth_delay_data.json");
        let mut map: HashMap<PlantingKey, Planting> = HashMap::new();
        map.insert(
            ("world".to_string(), 10, 64, -3),
            Planting {
                block: "minecraft:oak_sapling".to_string(),
                planted_at: 1_735_689_600,
            },
        );
        map.insert(
            ("world_nether".to_string(), 1, 2, 3),
            Planting {
                block: "minecraft:wheat".to_string(),
                planted_at: 42,
            },
        );
        std::fs::write(&path, plantings_to_json(&map)).unwrap();

        let loaded = load_plantings(&path);
        assert_eq!(loaded.len(), 2);
        assert_eq!(
            loaded.get(&("world".to_string(), 10, 64, -3)),
            Some(&Planting {
                block: "minecraft:oak_sapling".to_string(),
                planted_at: 1_735_689_600,
            })
        );
        assert_eq!(
            loaded
                .get(&("world_nether".to_string(), 1, 2, 3))
                .unwrap()
                .planted_at,
            42
        );
        let _ = std::fs::remove_dir_all(std::path::Path::new(&path).parent().unwrap());
    }

    #[test]
    fn load_plantings_missing_file() {
        let path = temp_path("missing", "growth_delay_data.json");
        let _ = std::fs::remove_file(&path);
        assert!(load_plantings(&path).is_empty());
        let _ = std::fs::remove_dir_all(std::path::Path::new(&path).parent().unwrap());
    }
}
