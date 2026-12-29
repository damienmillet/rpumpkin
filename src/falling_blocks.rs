//! "falling_blocks" feature: experimental falling block physics prototype.
//!
//! **Disabled by default.** When enabled, configured full-cube blocks
//! (initially `minecraft:raw_iron_block`) fall when the block below them
//! is removed, mimicking sand/gravel behavior without modifying Pumpkin.
//!
//! The plugin API has no direct "spawn falling block with arbitrary block
//! state" method (generic falling entities are created as sand), so this
//! prototype converts a block by:
//! 1. setting the block position to air (no drops),
//! 2. summoning a `minecraft:falling_block` entity via `execute_command`
//!    with block state NBT.
//!
//! This conversion is **not atomic**: if the summon fails after the block
//! was removed, the block is lost. Command feedback may reach the console
//! and operators.
//!
//! Detection uses `BlockPlaceEvent` (player places a configured block above
//! air) and `BlockPhysicsEvent` (a neighbor update reaches a configured
//! block whose support was removed). Detected positions are pushed into a
//! bounded, deduplicated queue processed on server ticks. Chain depth is
//! tracked to prevent infinite cascade loops.
//!
//! # Support blocks
//!
//! The fall rule follows gravel behavior: a configured block falls when
//! the block directly below is air/replaceable, and stays when any solid
//! block is below (normal building is unaffected).
//!
//! On top of that, **support blocks** project support to the falling
//! blocks **above them**, within a horizontal range (square area). A
//! support block is:
//! - any block listed in `support-blocks`, which maps each block ID to its
//!   own range (per-material beams: wood short, stone long, ...),
//! - any **upside-down stair** (base towards the sky, `half=top`), whatever
//!   its material — detected automatically via block state properties.
//!
//! The range of a support is its `support-blocks` entry when present, else
//! the default `support-range`. Support blocks never fall themselves, even
//! if listed in `blocks`. This allows overhangs: a beam of upside-down
//! stairs holds the falling blocks above it even when they have air below.
//!
//! Settings are persisted in `<data_folder>/falling_blocks.json`.

use std::collections::{HashMap, HashSet};

use pumpkin_plugin_api::command::{
    Command, CommandError, CommandNode, CommandSender, ConsumedArgs,
};
use pumpkin_plugin_api::commands::CommandHandler;
use pumpkin_plugin_api::common::BlockPos;
use pumpkin_plugin_api::events::{
    BlockPhysicsEvent, BlockPlaceEvent, EventHandler, EventRef, ServerTickStartEvent,
};
use pumpkin_plugin_api::server::CommandSender as ExecSender;
use pumpkin_plugin_api::world::BlockFlags;
use pumpkin_plugin_api::Server;

use crate::config;
use crate::i18n;

/// Default maximum number of positions waiting in the queue.
const DEFAULT_MAX_QUEUE_SIZE: usize = 256;
/// Default maximum chain depth (a falling block landing triggers at most
/// this many successive generations of falls).
const DEFAULT_MAX_CHAIN_DEPTH: u32 = 64;
/// Default interval between queue processing passes, in ticks.
const DEFAULT_CHECK_INTERVAL_TICKS: u32 = 2;
/// Default horizontal range over which a support block projects support.
const DEFAULT_SUPPORT_RANGE: u32 = 2;

/// Block flags used when removing a block for conversion: notify neighbors
/// and clients, but skip drops (the block becomes a falling entity).
fn remove_flags() -> BlockFlags {
    BlockFlags::NOTIFY_NEIGHBORS | BlockFlags::NOTIFY_LISTENERS | BlockFlags::SKIP_DROPS
}

/// A position queued for falling-block conversion.
#[derive(Clone)]
pub struct PendingFall {
    /// Name of the world the block is in.
    pub world_name: String,
    /// Position of the block to convert.
    pub pos: BlockPos,
    /// Chain depth: 0 for a direct trigger, incremented when a landing
    /// causes further falls.
    pub depth: u32,
}

/// Feature settings, loaded from `falling_blocks.json`.
#[derive(Clone)]
pub struct Settings {
    /// Whether the feature itself is active (second gate after config.json).
    pub enabled: bool,
    /// Block IDs eligible for falling (normalized, e.g. `minecraft:raw_iron_block`).
    pub blocks: HashSet<String>,
    /// Support blocks (normalized block ID) mapped to their individual
    /// projection range. Upside-down stairs are always supports, even when
    /// absent from this map.
    pub support_blocks: HashMap<String, u32>,
    /// Default horizontal range (in blocks, square area) for support blocks
    /// not listed in `support_blocks` (including auto-detected upside-down
    /// stairs). 0 = no projection.
    pub support_range: u32,
    /// Maximum number of queued positions (bounded queue).
    pub max_queue_size: usize,
    /// Maximum chain depth for cascade falls.
    pub max_chain_depth: u32,
    /// Tick interval between queue processing passes.
    pub check_interval_ticks: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            enabled: false,
            blocks: ["minecraft:raw_iron_block".to_string()]
                .into_iter()
                .collect(),
            support_blocks: HashMap::new(),
            support_range: DEFAULT_SUPPORT_RANGE,
            max_queue_size: DEFAULT_MAX_QUEUE_SIZE,
            max_chain_depth: DEFAULT_MAX_CHAIN_DEPTH,
            check_interval_ticks: DEFAULT_CHECK_INTERVAL_TICKS,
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
                    if let Some(v) = map.get("blocks").and_then(|v| v.as_array()) {
                        let blocks: HashSet<String> = v
                            .iter()
                            .filter_map(|e| e.as_str().map(crate::sightline::normalize_block))
                            .collect();
                        if !blocks.is_empty() {
                            settings.blocks = blocks;
                        }
                    }
                    if let Some(v) = map.get("support-range").and_then(|v| v.as_u64()) {
                        settings.support_range = (v as u32).clamp(0, 16);
                    }
                    if let Some(v) = map.get("support-blocks") {
                        match v {
                            // Map format: block ID -> individual range.
                            serde_json::Value::Object(entries) => {
                                for (name, range) in entries {
                                    if let Some(r) = range.as_u64() {
                                        settings.support_blocks.insert(
                                            crate::sightline::normalize_block(name),
                                            (r as u32).clamp(0, 16),
                                        );
                                    }
                                }
                            }
                            // List format: each entry gets the default range.
                            serde_json::Value::Array(list) => {
                                for e in list {
                                    if let Some(name) = e.as_str() {
                                        settings.support_blocks.insert(
                                            crate::sightline::normalize_block(name),
                                            settings.support_range,
                                        );
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                    if let Some(v) = map.get("max-queue-size").and_then(|v| v.as_u64()) {
                        settings.max_queue_size = (v as usize).clamp(1, 4096);
                    }
                    if let Some(v) = map.get("max-chain-depth").and_then(|v| v.as_u64()) {
                        settings.max_chain_depth = (v as u32).clamp(1, 256);
                    }
                    if let Some(v) = map.get("check-interval-ticks").and_then(|v| v.as_u64()) {
                        settings.check_interval_ticks = (v as u32).clamp(1, 200);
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
        let to_sorted_json = |set: &HashSet<String>| {
            let mut items: Vec<&String> = set.iter().collect();
            items.sort();
            items
                .into_iter()
                .map(|s| serde_json::Value::String(s.clone()))
                .collect::<Vec<_>>()
        };
        let mut support = serde_json::Map::new();
        let mut entries: Vec<(&String, &u32)> = self.support_blocks.iter().collect();
        entries.sort_by(|a, b| a.0.cmp(b.0));
        for (name, range) in entries {
            support.insert(name.clone(), (*range as u64).into());
        }
        let mut map = serde_json::Map::new();
        map.insert("enabled".into(), self.enabled.into());
        map.insert("blocks".into(), to_sorted_json(&self.blocks).into());
        map.insert("support-blocks".into(), serde_json::Value::Object(support));
        map.insert("support-range".into(), (self.support_range as u64).into());
        map.insert("max-queue-size".into(), (self.max_queue_size as u64).into());
        map.insert(
            "max-chain-depth".into(),
            (self.max_chain_depth as u64).into(),
        );
        map.insert(
            "check-interval-ticks".into(),
            (self.check_interval_ticks as u64).into(),
        );
        serde_json::Value::Object(map).to_string()
    }
}

/// Returns the settings path inside the data folder.
fn settings_path() -> String {
    crate::with_state(|s| format!("{}/falling_blocks.json", s.data_folder))
}

/// Returns whether `block_name` is a configured falling block.
fn is_falling_block(settings: &Settings, block_name: &str) -> bool {
    settings.blocks.contains(block_name)
}

/// Returns whether `block_name` looks like a stair (vanilla naming
/// convention: `oak_stairs`, `stone_brick_stairs`, ...).
fn is_stair_name(block_name: &str) -> bool {
    block_name.ends_with("_stairs")
}

/// Returns whether the property list contains `half=top` (base towards the
/// sky, i.e. an upside-down stair).
fn has_half_top(properties: &[(String, String)]) -> bool {
    properties.iter().any(|(k, v)| k == "half" && v == "top")
}

/// Returns whether the block state is an upside-down stair (base towards
/// the sky). Detected automatically, whatever the material: such a stair
/// acts as a support and is never a falling block itself.
fn is_upside_down_stair(state: &pumpkin_plugin_api::BlockState) -> bool {
    if !is_stair_name(&state.block_name) {
        return false;
    }
    let properties = pumpkin_plugin_api::world::get_block_properties(state.id);
    has_half_top(&properties)
}

/// Returns whether the block state is a support block: either listed in
/// `support-blocks` or an upside-down stair. Support blocks never fall
/// themselves and project support to the falling blocks above them.
fn is_support_block(settings: &Settings, state: &pumpkin_plugin_api::BlockState) -> bool {
    if state.is_air {
        return false;
    }
    if settings.support_blocks.contains_key(&state.block_name) {
        return true;
    }
    is_upside_down_stair(state)
}

/// Returns the projection range of a support block: its individual range
/// when listed in `support-blocks`, else the default `support-range`.
fn support_range_for(settings: &Settings, block_name: &str) -> u32 {
    settings
        .support_blocks
        .get(block_name)
        .copied()
        .unwrap_or(settings.support_range)
}

/// Returns the largest range any support block can project, used to bound
/// projection scans.
fn max_support_range(settings: &Settings) -> u32 {
    settings
        .support_blocks
        .values()
        .copied()
        .max()
        .unwrap_or(0)
        .max(settings.support_range)
}

/// Returns whether the horizontal offset `(dx, dz)` is within `range`
/// blocks (square area, Chebyshev distance).
fn horizontal_distance_within(dx: i32, dz: i32, range: u32) -> bool {
    dx.unsigned_abs().max(dz.unsigned_abs()) <= range
}

/// Returns whether a support block at the level directly below `pos` holds
/// the block at `pos`: the scan covers the largest configured range, and
/// each support found only holds `pos` when it is within *its own* range.
/// This is what allows overhangs: a beam of support blocks holds the
/// falling blocks above it even when they have air below.
fn has_support_projection(
    settings: &Settings,
    world: &pumpkin_plugin_api::World,
    pos: BlockPos,
) -> bool {
    let max_range = max_support_range(settings) as i32;
    if max_range <= 0 {
        return false;
    }
    for dx in -max_range..=max_range {
        for dz in -max_range..=max_range {
            let candidate = world.get_block_state(BlockPos {
                x: pos.x + dx,
                y: pos.y - 1,
                z: pos.z + dz,
            });
            if !is_support_block(settings, &candidate) {
                continue;
            }
            let range = support_range_for(settings, &candidate.block_name);
            if horizontal_distance_within(dx, dz, range) {
                return true;
            }
        }
    }
    false
}

/// Returns whether the block at `pos` may fall (gravel behavior):
/// configured falling block, not a support block itself, nothing solid
/// directly below, and no support projection from the level below.
fn should_fall(settings: &Settings, world: &pumpkin_plugin_api::World, pos: BlockPos) -> bool {
    let state = world.get_block_state(pos);
    if state.is_air || !is_falling_block(settings, &state.block_name) {
        return false;
    }
    if is_support_block(settings, &state) {
        return false;
    }
    let below = world.get_block_state(BlockPos {
        x: pos.x,
        y: pos.y - 1,
        z: pos.z,
    });
    if !below.is_air && !below.replaceable {
        return false;
    }
    !has_support_projection(settings, world, pos)
}

/// Pushes a position into the queue if not already present and the queue
/// is not full. Returns true if the position was added.
fn enqueue(pending: PendingFall) -> bool {
    crate::with_state(|s| {
        let key = (
            pending.world_name.clone(),
            pending.pos.x,
            pending.pos.y,
            pending.pos.z,
        );
        if s.falling_queued.contains(&key) {
            return false;
        }
        let max = s.falling_blocks.max_queue_size;
        if s.falling_queue.len() >= max {
            return false;
        }
        s.falling_queued.insert(key);
        s.falling_queue.push_back(pending);
        true
    })
}

/// Checks whether the block at `pos` in `world` should fall (configured
/// falling block, unsupported below and laterally). If so, the position
/// is enqueued for conversion.
fn try_enqueue_fall(world: &pumpkin_plugin_api::World, pos: BlockPos, depth: u32) {
    let settings = crate::with_state(|s| s.falling_blocks.clone());
    if !settings.enabled {
        return;
    }
    if depth > settings.max_chain_depth {
        return;
    }
    if !should_fall(&settings, world, pos) {
        return;
    }
    let world_name = world.get_name();
    enqueue(PendingFall {
        world_name,
        pos,
        depth,
    });
}

/// Builds the `/summon` command that spawns a falling block entity with
/// the given block state at the block center.
fn summon_command(pos: BlockPos, block_name: &str) -> String {
    format!(
        "summon minecraft:falling_block {} {} {} {{block_state:{{Name:\"{}\"}}}}",
        pos.x as f64 + 0.5,
        pos.y,
        pos.z as f64 + 0.5,
        block_name
    )
}

/// Converts the block at `pos` in `world` into a falling block entity.
/// Removes the block, then summons the entity. The conversion is not
/// atomic: if the summon command fails, the block is lost (documented
/// limitation of this prototype).
async fn convert_to_falling(
    server: &Server,
    world: &pumpkin_plugin_api::World,
    pending: &PendingFall,
) {
    let settings = crate::with_state(|s| s.falling_blocks.clone());
    if !should_fall(&settings, world, pending.pos) {
        return;
    }
    let state = world.get_block_state(pending.pos);
    let block_name = state.block_name.clone();

    world
        .set_block_by_name(
            BlockPos {
                x: pending.pos.x,
                y: pending.pos.y,
                z: pending.pos.z,
            },
            "minecraft:air".to_string(),
            remove_flags(),
        )
        .await;

    let command = summon_command(pending.pos, &block_name);
    server.execute_command(command, ExecSender::Console).await;
}

/// Processes up to `limit` entries from the queue.
async fn process_queue(server: &Server) {
    let settings = crate::with_state(|s| s.falling_blocks.clone());
    if !settings.enabled {
        return;
    }
    loop {
        let pending = crate::with_state(|s| {
            let item = s.falling_queue.pop_front();
            if let Some(ref p) = item {
                s.falling_queued
                    .remove(&(p.world_name.clone(), p.pos.x, p.pos.y, p.pos.z));
            }
            item
        });
        let Some(pending) = pending else { break };
        let Some(world) = server.get_world_by_name(&pending.world_name) else {
            continue;
        };
        convert_to_falling(server, &world, &pending).await;
    }
}

// --- Events ---

/// Detects configured blocks placed above air/replaceable blocks.
pub struct PlaceHandler;

impl EventHandler<BlockPlaceEvent> for PlaceHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, BlockPlaceEvent>) {
        if !crate::feature_active(config::FEATURE_FALLING_BLOCKS) {
            return;
        }
        let Ok(data) = event.get() else { return };
        if data.cancelled {
            return;
        }
        let settings = crate::with_state(|s| s.falling_blocks.clone());
        if !settings.enabled {
            return;
        }
        let placed = crate::sightline::normalize_block(&data.block_placed);
        if !is_falling_block(&settings, &placed) {
            return;
        }
        let world = data.player.get_world();
        try_enqueue_fall(&world, data.block_pos, 0);
    }
}

/// Detects neighbor updates that remove the support of a configured block.
pub struct PhysicsHandler;

impl EventHandler<BlockPhysicsEvent> for PhysicsHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, BlockPhysicsEvent>) {
        if !crate::feature_active(config::FEATURE_FALLING_BLOCKS) {
            return;
        }
        let Ok(data) = event.get() else { return };
        if data.cancelled {
            return;
        }
        let settings = crate::with_state(|s| s.falling_blocks.clone());
        if !settings.enabled {
            return;
        }
        // `block_pos` receives the update because `changed_pos` changed.
        // If the changed block is directly below a configured falling
        // block, that block may now be unsupported.
        let changed = data.changed_pos;
        let above = BlockPos {
            x: changed.x,
            y: changed.y + 1,
            z: changed.z,
        };
        try_enqueue_fall(&data.target_world, above, 0);
        // Also check the block at the update position itself (e.g. the
        // support was removed by a physics update rather than a direct
        // block change).
        try_enqueue_fall(&data.target_world, data.block_pos, 0);
    }
}

/// Periodically processes the falling-block queue.
pub struct TickHandler;

impl EventHandler<ServerTickStartEvent> for TickHandler {
    async fn handle(&self, server: Server, event: EventRef<'_, ServerTickStartEvent>) {
        if !crate::feature_active(config::FEATURE_FALLING_BLOCKS) {
            return;
        }
        let Ok(data) = event.get() else { return };
        let interval = crate::with_state(|s| s.falling_blocks.check_interval_ticks);
        if data.tick % interval.max(1) as i32 == 0 {
            process_queue(&server).await;
        }
    }
}

// --- Commands ---

use pumpkin_plugin_api::command::{Arg, ArgumentType, StringType};
use pumpkin_plugin_api::text::TextComponent;

/// `/fallingblocks reload`: reloads `falling_blocks.json` from disk.
pub struct ReloadHandler;

impl CommandHandler for ReloadHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        _args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        crate::require_feature(config::FEATURE_FALLING_BLOCKS, &sender)?;
        let path = settings_path();
        let loaded = Settings::load(&path);
        let count = loaded.blocks.len();
        let enabled = loaded.enabled;
        crate::with_state(|s| s.falling_blocks = loaded);
        let count_str = count.to_string();
        let key = if enabled {
            "fallingblocks.reloaded"
        } else {
            "fallingblocks.reloaded_disabled"
        };
        sender.send_message(i18n::msg_sender(key, &sender, &[&count_str]));
        Ok(count as i32)
    }
}

/// `/fallingblocks get`: displays current settings.
pub struct GetHandler;

impl CommandHandler for GetHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        _args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        crate::require_feature(config::FEATURE_FALLING_BLOCKS, &sender)?;
        let settings = crate::with_state(|s| s.falling_blocks.clone());
        let locale = i18n::locale_of_sender(&sender);
        let mut blocks: Vec<&String> = settings.blocks.iter().collect();
        blocks.sort();
        let blocks_str = blocks
            .iter()
            .map(|s| s.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        let mut supports: Vec<(&String, &u32)> = settings.support_blocks.iter().collect();
        supports.sort_by(|a, b| a.0.cmp(b.0));
        let supports_str = supports
            .iter()
            .map(|(name, range)| format!("{name}:{range}"))
            .collect::<Vec<_>>()
            .join(", ");
        let lines = [
            i18n::tr("fallingblocks.get_header", locale, &[]),
            i18n::tr(
                "fallingblocks.get.enabled",
                locale,
                &[&settings.enabled.to_string()],
            ),
            i18n::tr("fallingblocks.get.blocks", locale, &[&blocks_str]),
            i18n::tr("fallingblocks.get.support_blocks", locale, &[&supports_str]),
            i18n::tr(
                "fallingblocks.get.support_range",
                locale,
                &[&settings.support_range.to_string()],
            ),
            i18n::tr(
                "fallingblocks.get.max_queue_size",
                locale,
                &[&settings.max_queue_size.to_string()],
            ),
            i18n::tr(
                "fallingblocks.get.max_chain_depth",
                locale,
                &[&settings.max_chain_depth.to_string()],
            ),
            i18n::tr(
                "fallingblocks.get.check_interval",
                locale,
                &[&settings.check_interval_ticks.to_string()],
            ),
        ];
        sender.send_message(TextComponent::from_legacy_string(&lines.join("\n")));
        Ok(1)
    }
}

/// `/fallingblocks set <key> <value>`: updates a scalar setting, persisted.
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
        crate::require_feature(config::FEATURE_FALLING_BLOCKS, &sender)?;
        let raw = crate::arg_string(&args, "value");
        let bool_val = match args.get_value("value") {
            Arg::Bool(b) => Some(b),
            _ => None,
        };
        let result = crate::with_state(|s| {
            let settings = &mut s.falling_blocks;
            let path = format!("{}/falling_blocks.json", s.data_folder);
            match self.key {
                "enabled" => match bool_val {
                    Some(b) => {
                        settings.enabled = b;
                        let _ = settings.save(&path);
                        Ok(b.to_string())
                    }
                    None => Err(()),
                },
                "support-range" => match raw.parse::<u32>() {
                    Ok(n) => {
                        settings.support_range = n.clamp(0, 16);
                        let _ = settings.save(&path);
                        Ok(settings.support_range.to_string())
                    }
                    Err(_) => Err(()),
                },
                "max-queue-size" => match raw.parse::<usize>() {
                    Ok(n) => {
                        settings.max_queue_size = n.clamp(1, 4096);
                        let _ = settings.save(&path);
                        Ok(settings.max_queue_size.to_string())
                    }
                    Err(_) => Err(()),
                },
                "max-chain-depth" => match raw.parse::<u32>() {
                    Ok(n) => {
                        settings.max_chain_depth = n.clamp(1, 256);
                        let _ = settings.save(&path);
                        Ok(settings.max_chain_depth.to_string())
                    }
                    Err(_) => Err(()),
                },
                "check-interval-ticks" => match raw.parse::<u32>() {
                    Ok(n) => {
                        settings.check_interval_ticks = n.clamp(1, 200);
                        let _ = settings.save(&path);
                        Ok(settings.check_interval_ticks.to_string())
                    }
                    Err(_) => Err(()),
                },
                _ => Err(()),
            }
        });
        match result {
            Ok(value_str) => {
                sender.send_message(i18n::msg_sender(
                    "fallingblocks.set_ok",
                    &sender,
                    &[self.key, &value_str],
                ));
                Ok(1)
            }
            Err(()) => Err(CommandError::CommandFailed(i18n::msg_sender(
                "fallingblocks.set_invalid",
                &sender,
                &[self.key],
            ))),
        }
    }
}

/// `/fallingblocks block add|remove|list [block]`: manages falling block list.
pub struct BlockListHandler {
    action: &'static str,
}

impl CommandHandler for BlockListHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        crate::require_feature(config::FEATURE_FALLING_BLOCKS, &sender)?;
        match self.action {
            "list" => {
                let settings = crate::with_state(|s| s.falling_blocks.clone());
                let mut blocks: Vec<&String> = settings.blocks.iter().collect();
                blocks.sort();
                let items = blocks
                    .iter()
                    .map(|s| s.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");
                if items.is_empty() {
                    sender.send_message(i18n::msg_sender(
                        "fallingblocks.block_list_empty",
                        &sender,
                        &[],
                    ));
                } else {
                    sender.send_message(i18n::msg_sender(
                        "fallingblocks.block_list",
                        &sender,
                        &[&items],
                    ));
                }
                Ok(blocks.len() as i32)
            }
            "add" | "remove" => {
                let raw = crate::arg_string(&args, "block");
                if raw.is_empty() {
                    return Err(CommandError::CommandFailed(i18n::msg_sender(
                        "usage.fallingblocks_block",
                        &sender,
                        &[],
                    )));
                }
                let name = crate::sightline::normalize_block(&raw);
                if pumpkin_plugin_api::world::resolve_block_state(&name, &[]).is_none() {
                    return Err(CommandError::CommandFailed(i18n::msg_sender(
                        "error.unknown_block",
                        &sender,
                        &[&raw],
                    )));
                }
                let adding = self.action == "add";
                let changed = crate::with_state(|s| {
                    let settings = &mut s.falling_blocks;
                    let changed = if adding {
                        settings.blocks.insert(name.clone())
                    } else {
                        settings.blocks.remove(&name)
                    };
                    if changed {
                        let _ = settings.save(&format!("{}/falling_blocks.json", s.data_folder));
                    }
                    changed
                });
                let key = match (adding, changed) {
                    (true, true) => "fallingblocks.block_added",
                    (true, false) => "fallingblocks.block_already_present",
                    (false, true) => "fallingblocks.block_removed",
                    (false, false) => "fallingblocks.block_not_present",
                };
                sender.send_message(i18n::msg_sender(key, &sender, &[&name]));
                Ok(if changed { 1 } else { 0 })
            }
            _ => Ok(0),
        }
    }
}

/// `/fallingblocks support add <block> [range]|remove <block>|list`: manages support blocks.
pub struct SupportListHandler {
    action: &'static str,
}

impl CommandHandler for SupportListHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        crate::require_feature(config::FEATURE_FALLING_BLOCKS, &sender)?;
        match self.action {
            "list" => {
                let settings = crate::with_state(|s| s.falling_blocks.clone());
                let mut supports: Vec<(&String, &u32)> = settings.support_blocks.iter().collect();
                supports.sort_by(|a, b| a.0.cmp(b.0));
                if supports.is_empty() {
                    sender.send_message(i18n::msg_sender(
                        "fallingblocks.support_list_empty",
                        &sender,
                        &[],
                    ));
                } else {
                    let items = supports
                        .iter()
                        .map(|(name, range)| format!("{name} (range {range})"))
                        .collect::<Vec<_>>()
                        .join(", ");
                    sender.send_message(i18n::msg_sender(
                        "fallingblocks.support_list",
                        &sender,
                        &[&items],
                    ));
                }
                Ok(supports.len() as i32)
            }
            "add" => {
                let raw = crate::arg_string(&args, "block");
                if raw.is_empty() {
                    return Err(CommandError::CommandFailed(i18n::msg_sender(
                        "usage.fallingblocks_support_add",
                        &sender,
                        &[],
                    )));
                }
                let name = crate::sightline::normalize_block(&raw);
                if pumpkin_plugin_api::world::resolve_block_state(&name, &[]).is_none() {
                    return Err(CommandError::CommandFailed(i18n::msg_sender(
                        "error.unknown_block",
                        &sender,
                        &[&raw],
                    )));
                }
                let range_raw = crate::arg_string(&args, "range");
                let range = if range_raw.is_empty() {
                    crate::with_state(|s| s.falling_blocks.support_range)
                } else {
                    match range_raw.parse::<u32>() {
                        Ok(n) => n.clamp(0, 16),
                        Err(_) => {
                            return Err(CommandError::CommandFailed(i18n::msg_sender(
                                "fallingblocks.support_invalid_range",
                                &sender,
                                &[&range_raw],
                            )))
                        }
                    }
                };
                crate::with_state(|s| {
                    let settings = &mut s.falling_blocks;
                    settings.support_blocks.insert(name.clone(), range);
                    let _ = settings.save(&format!("{}/falling_blocks.json", s.data_folder));
                });
                let range_str = range.to_string();
                sender.send_message(i18n::msg_sender(
                    "fallingblocks.support_added",
                    &sender,
                    &[&name, &range_str],
                ));
                Ok(1)
            }
            "remove" => {
                let raw = crate::arg_string(&args, "block");
                if raw.is_empty() {
                    return Err(CommandError::CommandFailed(i18n::msg_sender(
                        "usage.fallingblocks_support_remove",
                        &sender,
                        &[],
                    )));
                }
                let name = crate::sightline::normalize_block(&raw);
                let removed = crate::with_state(|s| {
                    let settings = &mut s.falling_blocks;
                    let removed = settings.support_blocks.remove(&name).is_some();
                    if removed {
                        let _ = settings.save(&format!("{}/falling_blocks.json", s.data_folder));
                    }
                    removed
                });
                let key = if removed {
                    "fallingblocks.support_removed"
                } else {
                    "fallingblocks.support_not_present"
                };
                sender.send_message(i18n::msg_sender(key, &sender, &[&name]));
                Ok(if removed { 1 } else { 0 })
            }
            _ => Ok(0),
        }
    }
}

/// Builds the admin `/fallingblocks` command.
pub fn admin_command() -> Command {
    let str_arg =
        |name: &str| CommandNode::argument(name, &ArgumentType::String(StringType::SingleWord));
    Command::new(
        &["fallingblocks".to_string()],
        "Manage experimental falling block physics",
    )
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
                CommandNode::literal("support-range").then(str_arg("value").execute(SetHandler {
                    key: "support-range",
                })),
            )
            .then(
                CommandNode::literal("max-queue-size").then(str_arg("value").execute(SetHandler {
                    key: "max-queue-size",
                })),
            )
            .then(
                CommandNode::literal("max-chain-depth").then(str_arg("value").execute(
                    SetHandler {
                        key: "max-chain-depth",
                    },
                )),
            )
            .then(
                CommandNode::literal("check-interval-ticks").then(str_arg("value").execute(
                    SetHandler {
                        key: "check-interval-ticks",
                    },
                )),
            ),
    )
    .then(
        CommandNode::literal("block")
            .then(CommandNode::literal("list").execute(BlockListHandler { action: "list" }))
            .then(
                CommandNode::literal("add")
                    .then(str_arg("block").execute(BlockListHandler { action: "add" })),
            )
            .then(
                CommandNode::literal("remove")
                    .then(str_arg("block").execute(BlockListHandler { action: "remove" })),
            ),
    )
    .then(
        CommandNode::literal("support")
            .then(CommandNode::literal("list").execute(SupportListHandler { action: "list" }))
            .then(
                CommandNode::literal("add").then(
                    str_arg("block").then(
                        str_arg("range")
                            .execute(SupportListHandler { action: "add" })
                            .execute(SupportListHandler { action: "add" }),
                    ),
                ),
            )
            .then(
                CommandNode::literal("remove")
                    .then(str_arg("block").execute(SupportListHandler { action: "remove" })),
            ),
    )
    .execute(GetHandler)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_settings_disabled() {
        let s = Settings::default();
        assert!(!s.enabled);
        assert!(s.blocks.contains("minecraft:raw_iron_block"));
        assert!(s.support_blocks.is_empty());
        assert_eq!(s.support_range, DEFAULT_SUPPORT_RANGE);
        assert_eq!(s.max_queue_size, DEFAULT_MAX_QUEUE_SIZE);
        assert_eq!(s.max_chain_depth, DEFAULT_MAX_CHAIN_DEPTH);
    }

    #[test]
    fn settings_roundtrip() {
        let dir = std::env::temp_dir().join(format!("rpumpkin-fb-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = format!("{}/falling_blocks.json", dir.to_str().unwrap());

        let mut s = Settings::default();
        s.enabled = true;
        s.blocks.insert("minecraft:anvil".to_string());
        s.support_blocks
            .insert("minecraft:stone_brick_wall".to_string(), 5);
        s.support_range = 3;
        s.max_queue_size = 42;
        s.save(&path).unwrap();

        let loaded = Settings::load(&path);
        assert!(loaded.enabled);
        assert!(loaded.blocks.contains("minecraft:anvil"));
        assert!(loaded.blocks.contains("minecraft:raw_iron_block"));
        assert_eq!(
            loaded.support_blocks.get("minecraft:stone_brick_wall"),
            Some(&5)
        );
        assert_eq!(loaded.support_range, 3);
        assert_eq!(loaded.max_queue_size, 42);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn support_blocks_list_format_uses_default_range() {
        let dir = std::env::temp_dir().join(format!("rpumpkin-fb-test3-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = format!("{}/falling_blocks.json", dir.to_str().unwrap());

        std::fs::write(
            &path,
            r#"{"support-range": 4, "support-blocks": ["minecraft:oak_stairs", "stone_brick_wall"]}"#,
        )
        .unwrap();
        let loaded = Settings::load(&path);
        assert_eq!(loaded.support_blocks.get("minecraft:oak_stairs"), Some(&4));
        assert_eq!(
            loaded.support_blocks.get("minecraft:stone_brick_wall"),
            Some(&4)
        );

        std::fs::write(
            &path,
            r#"{"support-range": 2, "support-blocks": {"minecraft:oak_stairs": 6, "minecraft:stone_stairs": 1}}"#,
        )
        .unwrap();
        let loaded = Settings::load(&path);
        assert_eq!(loaded.support_blocks.get("minecraft:oak_stairs"), Some(&6));
        assert_eq!(
            loaded.support_blocks.get("minecraft:stone_stairs"),
            Some(&1)
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn support_range_per_material() {
        let mut s = Settings::default();
        s.support_range = 2;
        s.support_blocks
            .insert("minecraft:stone_stairs".to_string(), 5);

        // Listed support: its own range wins over the default.
        assert_eq!(support_range_for(&s, "minecraft:stone_stairs"), 5);
        // Unlisted support (e.g. auto-detected upside-down oak stairs):
        // falls back to the default range.
        assert_eq!(support_range_for(&s, "minecraft:oak_stairs"), 2);
        // Scan bound: largest of default and individual ranges.
        assert_eq!(max_support_range(&s), 5);
        s.support_blocks.clear();
        assert_eq!(max_support_range(&s), 2);
        s.support_range = 0;
        assert_eq!(max_support_range(&s), 0);
    }

    #[test]
    fn support_range_geometry() {
        // Square area (Chebyshev distance): range 2 covers a 5x5 square.
        assert!(horizontal_distance_within(0, 0, 2));
        assert!(horizontal_distance_within(2, 0, 2));
        assert!(horizontal_distance_within(0, -2, 2));
        assert!(horizontal_distance_within(2, 2, 2));
        assert!(horizontal_distance_within(-2, -2, 2));
        assert!(!horizontal_distance_within(3, 0, 2));
        assert!(!horizontal_distance_within(0, 3, 2));
        assert!(!horizontal_distance_within(3, 3, 2));
        // Range 0: only the directly-below position (handled by base rule).
        assert!(horizontal_distance_within(0, 0, 0));
        assert!(!horizontal_distance_within(1, 0, 0));
    }

    #[test]
    fn stair_name_detection() {
        assert!(is_stair_name("minecraft:oak_stairs"));
        assert!(is_stair_name("minecraft:stone_brick_stairs"));
        assert!(!is_stair_name("minecraft:oak_slab"));
        assert!(!is_stair_name("minecraft:raw_iron_block"));
        assert!(!is_stair_name("minecraft:oak_trapdoor"));
    }

    #[test]
    fn half_top_detection() {
        let props = vec![
            ("facing".to_string(), "north".to_string()),
            ("half".to_string(), "top".to_string()),
            ("shape".to_string(), "straight".to_string()),
        ];
        assert!(has_half_top(&props));

        let props_bottom = vec![
            ("facing".to_string(), "north".to_string()),
            ("half".to_string(), "bottom".to_string()),
        ];
        assert!(!has_half_top(&props_bottom));

        let props_no_half = vec![("facing".to_string(), "north".to_string())];
        assert!(!has_half_top(&props_no_half));

        // "upper" (doors, tall flowers) is not "top" (stairs, trapdoors).
        let props_upper = vec![("half".to_string(), "upper".to_string())];
        assert!(!has_half_top(&props_upper));
    }

    #[test]
    fn missing_file_creates_default() {
        let dir = std::env::temp_dir().join(format!("rpumpkin-fb-test2-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = format!("{}/falling_blocks.json", dir.to_str().unwrap());

        let s = Settings::load(&path);
        assert!(!s.enabled);
        assert!(std::path::Path::new(&path).exists());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn summon_command_format() {
        let cmd = summon_command(
            BlockPos {
                x: 10,
                y: 64,
                z: -3,
            },
            "minecraft:raw_iron_block",
        );
        assert_eq!(
            cmd,
            "summon minecraft:falling_block 10.5 64 -2.5 {block_state:{Name:\"minecraft:raw_iron_block\"}}"
        );
    }
}
