//! "autoplant" feature: dropped seed items plant themselves instead of
//! despawning.
//!
//! **Disabled by default.** When enabled, a dropped item entity whose item
//! is listed in the configuration plants itself automatically after lying
//! on a compatible soil for `delay-ticks` (default 6000 ticks = 5 minutes,
//! the vanilla item despawn delay): instead of disappearing, one item is
//! consumed and the corresponding plant block appears. Crop seeds (wheat,
//! carrot...) only plant on farmland, tree saplings on dirt/grass-like
//! blocks, and so on, per the `soils` list of each seed rule.
//!
//! Two gates must be open for the feature to activate:
//! 1. `"autoplant": true` in `config.json` (feature toggle),
//! 2. `"enabled": true` in `autoplant.json`.
//!
//! # Behaviour
//!
//! - Every `check-interval-ticks` (default 20), all loaded worlds are
//!   scanned for dropped item entities (`EntityType::Item`).
//! - An item is eligible when its age (`ticks-lived`) reaches
//!   `delay-ticks - check-interval-ticks`: planting happens in the window
//!   just **before** the vanilla despawn (6000 ticks), so the item never
//!   vanishes before it had its chance to plant. Because scans are periodic
//!   with the same period as the window length, every eligible item is seen
//!   at least once inside its window. A `delay-ticks` above 6000 can never
//!   trigger (the vanilla despawn happens first) and is rejected/clamped.
//! - The item must rest on the ground (`is-on-ground`), on a soil block
//!   listed in the seed rule, with a replaceable block (air...) at the
//!   planting position.
//! - On success the plant block is set (default block state, e.g. crop
//!   age 0) and **one** item is consumed: a stack of several items is
//!   decremented (the remainder keeps its vanilla despawn timer), a single
//!   item entity is removed.
//!
//! # Known limits
//!
//! - Extra vanilla placement rules are **not** checked (sugar cane needs
//!   adjacent water, cocoa grows on the side of a jungle log, kelp is
//!   underwater, mushrooms need low light...): only the soil list is
//!   enforced. Prefer listing seeds whose sole requirement is the soil
//!   block, or accept the deviation.
//! - Planting uses `set_block_by_name` and does not fire `BlockPlaceEvent`:
//!   auto-planted plants are invisible to the `growth_delay` feature
//!   tracking.
//! - Items in unloaded chunks do not age (vanilla behavior) and are only
//!   seen once their chunk is loaded.
//!
//! Settings are persisted in `<data_folder>/autoplant.json`.

use std::collections::{HashMap, HashSet};

use pumpkin_plugin_api::command::{
    Arg, ArgumentType, Command, CommandError, CommandNode, CommandSender, ConsumedArgs, StringType,
};
use pumpkin_plugin_api::commands::CommandHandler;
use pumpkin_plugin_api::common::BlockPos;
use pumpkin_plugin_api::events::{EventHandler, EventRef, ServerTickStartEvent};
use pumpkin_plugin_api::text::TextComponent;
use pumpkin_plugin_api::world::{BlockFlags, Entity};
use pumpkin_plugin_api::{EntityType, ItemStack, Server, World};

use crate::config;
use crate::growth_delay::{format_duration, parse_duration};
use crate::i18n;
use crate::sightline::normalize_block;

/// Vanilla item despawn delay, in ticks (5 minutes).
pub const VANILLA_DESPAWN_TICKS: u32 = 6000;
/// Default delay before planting, in ticks.
const DEFAULT_DELAY_TICKS: u32 = VANILLA_DESPAWN_TICKS;
/// Default interval between scan passes, in ticks.
const DEFAULT_CHECK_INTERVAL_TICKS: u32 = 20;
/// Ticks per second, used to convert durations to ticks.
const TICKS_PER_SECOND: u64 = 20;

/// One autoplant seed rule: which block an item plants, and on which soils.
#[derive(Clone)]
pub struct SeedRule {
    /// Normalized block ID planted when the seed items itself
    /// (e.g. `minecraft:wheat`).
    pub block: String,
    /// Normalized soil block IDs the seed can plant on
    /// (e.g. `minecraft:farmland` for crop seeds).
    pub soils: HashSet<String>,
}

/// Feature settings, loaded from `autoplant.json`.
#[derive(Clone)]
pub struct Settings {
    /// Whether the feature itself is active (second gate after config.json).
    pub enabled: bool,
    /// Age in ticks at which an eligible item plants itself. Must stay
    /// <= `VANILLA_DESPAWN_TICKS` to have any effect.
    pub delay_ticks: u32,
    /// Tick interval between scan passes.
    pub check_interval_ticks: u32,
    /// Seed rules keyed by normalized item ID (e.g. `minecraft:wheat_seeds`).
    pub seeds: HashMap<String, SeedRule>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            enabled: false,
            delay_ticks: DEFAULT_DELAY_TICKS,
            check_interval_ticks: DEFAULT_CHECK_INTERVAL_TICKS,
            seeds: default_seeds(),
        }
    }
}

/// Builds the default seed rules: tree saplings, crop seeds (farmland only),
/// and common ground plants.
fn default_seeds() -> HashMap<String, SeedRule> {
    let mut seeds = HashMap::new();
    let mut add = |item: &str, block: &str, soils: &[&str]| {
        seeds.insert(
            normalize_block(item),
            SeedRule {
                block: normalize_block(block),
                soils: soils.iter().map(|s| normalize_block(s)).collect(),
            },
        );
    };
    let tree_soils = [
        "grass_block",
        "dirt",
        "podzol",
        "coarse_dirt",
        "rooted_dirt",
        "moss_block",
        "farmland",
    ];
    for sapling in [
        "oak_sapling",
        "spruce_sapling",
        "birch_sapling",
        "jungle_sapling",
        "acacia_sapling",
        "dark_oak_sapling",
        "pale_oak_sapling",
        "cherry_sapling",
        "poplar_sapling",
    ] {
        add(sapling, sapling, &tree_soils);
    }
    add(
        "mangrove_propagule",
        "mangrove_propagule",
        &[
            "mud",
            "moss_block",
            "grass_block",
            "dirt",
            "podzol",
            "coarse_dirt",
            "rooted_dirt",
        ],
    );
    for azalea in ["azalea", "flowering_azalea"] {
        add(
            azalea,
            azalea,
            &[
                "grass_block",
                "dirt",
                "podzol",
                "coarse_dirt",
                "rooted_dirt",
                "moss_block",
                "clay",
            ],
        );
    }
    let farmland = ["farmland"];
    add("wheat_seeds", "wheat", &farmland);
    add("carrot", "carrots", &farmland);
    add("potato", "potatoes", &farmland);
    add("beetroot_seeds", "beetroots", &farmland);
    add("torchflower_seeds", "torchflower", &farmland);
    add("melon_seeds", "melon_stem", &farmland);
    add("pumpkin_seeds", "pumpkin_stem", &farmland);
    add("nether_wart", "nether_wart", &["soul_sand"]);
    add("cactus", "cactus", &["sand", "red_sand"]);
    add(
        "bamboo",
        "bamboo",
        &[
            "grass_block",
            "dirt",
            "podzol",
            "coarse_dirt",
            "rooted_dirt",
            "moss_block",
        ],
    );
    add(
        "sugar_cane",
        "sugar_cane",
        &[
            "grass_block",
            "dirt",
            "podzol",
            "coarse_dirt",
            "rooted_dirt",
            "sand",
            "moss_block",
        ],
    );
    add(
        "sweet_berries",
        "sweet_berry_bush",
        &[
            "grass_block",
            "dirt",
            "podzol",
            "coarse_dirt",
            "rooted_dirt",
            "farmland",
        ],
    );
    seeds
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
                    if let Some(v) = map.get("delay-ticks").and_then(|v| v.as_u64()) {
                        settings.delay_ticks = (v as u32).clamp(1, VANILLA_DESPAWN_TICKS);
                    }
                    if let Some(v) = map.get("check-interval-ticks").and_then(|v| v.as_u64()) {
                        settings.check_interval_ticks = (v as u32).clamp(1, 200);
                    }
                    if let Some(serde_json::Value::Object(entries)) = map.get("seeds") {
                        let mut seeds = HashMap::new();
                        for (item, entry) in entries {
                            let Some(obj) = entry.as_object() else {
                                continue;
                            };
                            let block = obj
                                .get("block")
                                .and_then(|v| v.as_str())
                                .map(str::trim)
                                .filter(|s| !s.is_empty())
                                .map(normalize_block)
                                .unwrap_or_default();
                            let soils: HashSet<String> = obj
                                .get("soils")
                                .and_then(|v| v.as_array())
                                .map(|list| {
                                    list.iter()
                                        .filter_map(|e| e.as_str())
                                        .map(str::trim)
                                        .filter(|s| !s.is_empty())
                                        .map(normalize_block)
                                        .collect()
                                })
                                .unwrap_or_default();
                            if block.is_empty() || soils.is_empty() {
                                continue;
                            }
                            seeds.insert(normalize_block(item), SeedRule { block, soils });
                        }
                        settings.seeds = seeds;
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
        let mut seeds = serde_json::Map::new();
        let mut entries: Vec<(&String, &SeedRule)> = self.seeds.iter().collect();
        entries.sort_by(|a, b| a.0.cmp(b.0));
        for (item, rule) in entries {
            let mut soils: Vec<&String> = rule.soils.iter().collect();
            soils.sort();
            let mut obj = serde_json::Map::new();
            obj.insert("block".into(), rule.block.clone().into());
            obj.insert(
                "soils".into(),
                soils
                    .into_iter()
                    .map(|s| serde_json::Value::String(s.clone()))
                    .collect::<Vec<_>>()
                    .into(),
            );
            seeds.insert(item.clone(), serde_json::Value::Object(obj));
        }
        let mut root = serde_json::Map::new();
        root.insert("enabled".into(), self.enabled.into());
        root.insert("delay-ticks".into(), (self.delay_ticks as u64).into());
        root.insert(
            "check-interval-ticks".into(),
            (self.check_interval_ticks as u64).into(),
        );
        root.insert("seeds".into(), serde_json::Value::Object(seeds));
        serde_json::Value::Object(root).to_string()
    }
}

/// Returns the settings path inside the data folder.
fn settings_path() -> String {
    crate::with_state(|s| format!("{}/autoplant.json", s.data_folder))
}

/// Block flags used when planting: notify neighbors and clients.
fn plant_flags() -> BlockFlags {
    BlockFlags::NOTIFY_NEIGHBORS | BlockFlags::NOTIFY_LISTENERS
}

/// Finds the planting position for an item entity resting at `pos` (entity
/// feet position): the block position where the plant should appear, or
/// `None` when the spot is not plantable.
///
/// `probe` returns `(replaceable, block_name)` for a block position. Two
/// layouts are accepted:
/// - the item rests on top of the soil: the block at the feet is
///   replaceable and the block directly below is an accepted soil;
/// - the item slightly overlaps the soil block (float epsilon): the block
///   at the feet is itself an accepted soil and the block above is
///   replaceable.
fn find_planting_spot(
    pos: (f64, f64, f64),
    soils: &HashSet<String>,
    mut probe: impl FnMut(BlockPos) -> (bool, String),
) -> Option<BlockPos> {
    let bx = pos.0.floor() as i32;
    let by = pos.1.floor() as i32;
    let bz = pos.2.floor() as i32;
    let feet = BlockPos {
        x: bx,
        y: by,
        z: bz,
    };
    let (feet_replaceable, feet_name) = probe(feet);
    let below = BlockPos {
        x: bx,
        y: by - 1,
        z: bz,
    };
    let (_, below_name) = probe(below);
    if feet_replaceable && soils.contains(&below_name) {
        return Some(feet);
    }
    let above = BlockPos {
        x: bx,
        y: by + 1,
        z: bz,
    };
    let (above_replaceable, _) = probe(above);
    if soils.contains(&feet_name) && above_replaceable {
        return Some(above);
    }
    None
}

/// Probes a world block: `(replaceable, block_name)`.
fn world_probe(world: &World) -> impl FnMut(BlockPos) -> (bool, String) + '_ {
    move |pos| {
        let state = world.get_block_state(pos);
        (state.is_air || state.replaceable, state.block_name)
    }
}

/// Consumes one item from the dropped stack: removes the entity when it
/// held a single item, decrements the stack otherwise (the remainder keeps
/// its vanilla despawn timer).
async fn consume_one(entity: &Entity, stack: ItemStack) {
    let count = stack.get_count().await;
    if count <= 1 {
        entity.remove();
    } else {
        let remainder = stack.with_count(count - 1).await;
        let _ = entity.set_item_stack(remainder).await;
    }
}

/// Attempts to plant one item from the dropped item entity `entity`.
async fn try_plant(world: &World, entity: &Entity, settings: &Settings) {
    // Age gate: plant in the window just before the vanilla despawn so the
    // item never disappears before it had its chance to plant.
    let threshold = settings
        .delay_ticks
        .saturating_sub(settings.check_interval_ticks);
    if entity.get_ticks_lived() < threshold as i32 {
        return;
    }
    if !entity.is_valid() || !entity.is_on_ground() {
        return;
    }
    let Some(stack) = entity.get_item_stack() else {
        return;
    };
    let item = normalize_block(&stack.get_registry_key().await);
    let Some(rule) = settings.seeds.get(&item) else {
        return;
    };
    let Some(spot) = find_planting_spot(entity.get_position(), &rule.soils, world_probe(world))
    else {
        return;
    };
    let planted = world
        .set_block_by_name(spot, rule.block.clone(), plant_flags())
        .await;
    if !planted {
        return;
    }
    consume_one(entity, stack).await;
}

/// Scans all loaded worlds for eligible dropped seed items and plants them.
async fn scan(server: &Server, settings: &Settings) {
    for world in server.get_all_worlds() {
        for entity in world.get_entities() {
            if !matches!(entity.get_type(), EntityType::Item) {
                continue;
            }
            try_plant(&world, &entity, settings).await;
        }
    }
}

// --- Events ---

/// Periodic scan of dropped item entities.
pub struct TickHandler;

impl EventHandler<ServerTickStartEvent> for TickHandler {
    async fn handle(&self, server: Server, event: EventRef<'_, ServerTickStartEvent>) {
        if !crate::feature_active(config::FEATURE_AUTOPLANT) {
            return;
        }
        let settings = crate::with_state(|s| s.autoplant.clone());
        if !settings.enabled || settings.seeds.is_empty() {
            return;
        }
        let Ok(data) = event.get() else { return };
        let interval = settings.check_interval_ticks.max(1);
        if data.tick % interval as i32 != 0 {
            return;
        }
        scan(&server, &settings).await;
    }
}

// --- Commands ---

/// `/autoplant reload`: reloads `autoplant.json` from disk.
pub struct ReloadHandler;

impl CommandHandler for ReloadHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        _args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        crate::require_feature(config::FEATURE_AUTOPLANT, &sender)?;
        let path = settings_path();
        let loaded = Settings::load(&path);
        let seeds = loaded.seeds.len();
        let enabled = loaded.enabled;
        crate::with_state(|s| s.autoplant = loaded);
        let seeds_str = seeds.to_string();
        let key = if enabled {
            "autoplant.reloaded"
        } else {
            "autoplant.reloaded_disabled"
        };
        sender.send_message(i18n::msg_sender(key, &sender, &[&seeds_str]));
        Ok(seeds as i32)
    }
}

/// `/autoplant get`: displays current settings.
pub struct GetHandler;

impl CommandHandler for GetHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        _args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        crate::require_feature(config::FEATURE_AUTOPLANT, &sender)?;
        let settings = crate::with_state(|s| s.autoplant.clone());
        let locale = i18n::locale_of_sender(&sender);
        let delay_secs = (settings.delay_ticks as u64) / TICKS_PER_SECOND;
        let delay_ticks_str = settings.delay_ticks.to_string();
        let interval_str = settings.check_interval_ticks.to_string();
        let seeds_str = settings.seeds.len().to_string();
        let lines = [
            i18n::tr("autoplant.get_header", locale, &[]),
            i18n::tr(
                "autoplant.get.enabled",
                locale,
                &[&settings.enabled.to_string()],
            ),
            i18n::tr(
                "autoplant.get.delay",
                locale,
                &[&format_duration(delay_secs), &delay_ticks_str],
            ),
            i18n::tr("autoplant.get.interval", locale, &[&interval_str]),
            i18n::tr("autoplant.get.seeds", locale, &[&seeds_str]),
        ];
        sender.send_message(TextComponent::from_legacy_string(&lines.join("\n")));
        Ok(settings.seeds.len() as i32)
    }
}

/// `/autoplant set enabled|delay|interval <value>`: updates a scalar setting.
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
        crate::require_feature(config::FEATURE_AUTOPLANT, &sender)?;
        let raw = crate::arg_string(&args, "value");
        let bool_val = match args.get_value("value") {
            Arg::Bool(b) => Some(b),
            _ => None,
        };
        let result = crate::with_state(|s| {
            let settings = &mut s.autoplant;
            let path = format!("{}/autoplant.json", s.data_folder);
            match self.key {
                "enabled" => match bool_val {
                    Some(b) => {
                        settings.enabled = b;
                        let _ = settings.save(&path);
                        Ok(b.to_string())
                    }
                    None => Err(()),
                },
                "delay" => match parse_duration(&raw) {
                    Some(secs) => {
                        let ticks = secs.saturating_mul(TICKS_PER_SECOND);
                        if ticks == 0 || ticks > VANILLA_DESPAWN_TICKS as u64 {
                            return Err(());
                        }
                        settings.delay_ticks = ticks as u32;
                        let _ = settings.save(&path);
                        Ok(format!(
                            "{} ({} ticks)",
                            format_duration(secs),
                            settings.delay_ticks
                        ))
                    }
                    None => Err(()),
                },
                "interval" => match raw.parse::<u32>() {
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
                    "autoplant.set_ok",
                    &sender,
                    &[self.key, &value_str],
                ));
                Ok(1)
            }
            Err(()) => {
                let (key, args): (&str, Vec<&str>) = if self.key == "delay" {
                    ("autoplant.set_delay_invalid", vec![&raw])
                } else {
                    ("autoplant.set_invalid", vec![self.key, &raw])
                };
                Err(CommandError::CommandFailed(i18n::msg_sender(
                    key, &sender, &args,
                )))
            }
        }
    }
}

/// `/autoplant seed list|add <item> <block> <soil>|remove <item>`: manages
/// seed rules.
pub struct SeedHandler {
    action: &'static str,
}

impl CommandHandler for SeedHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        crate::require_feature(config::FEATURE_AUTOPLANT, &sender)?;
        match self.action {
            "list" => {
                let settings = crate::with_state(|s| s.autoplant.clone());
                if settings.seeds.is_empty() {
                    sender.send_message(i18n::msg_sender(
                        "autoplant.seed_list_empty",
                        &sender,
                        &[],
                    ));
                    return Ok(0);
                }
                let locale = i18n::locale_of_sender(&sender);
                let mut lines = vec![i18n::tr("autoplant.seed_list_header", locale, &[])];
                let mut entries: Vec<(&String, &SeedRule)> = settings.seeds.iter().collect();
                entries.sort_by(|a, b| a.0.cmp(b.0));
                for (item, rule) in &entries {
                    let mut soils: Vec<&String> = rule.soils.iter().collect();
                    soils.sort();
                    let soils_str = soils
                        .iter()
                        .map(|s| s.as_str())
                        .collect::<Vec<_>>()
                        .join(", ");
                    lines.push(i18n::tr(
                        "autoplant.seed_entry",
                        locale,
                        &[item, &rule.block, &soils_str],
                    ));
                }
                sender.send_message(TextComponent::from_legacy_string(&lines.join("\n")));
                Ok(entries.len() as i32)
            }
            "add" => {
                let item_raw = crate::arg_string(&args, "item");
                let block_raw = crate::arg_string(&args, "block");
                let soil_raw = crate::arg_string(&args, "soil");
                if item_raw.is_empty() || block_raw.is_empty() || soil_raw.is_empty() {
                    return Err(CommandError::CommandFailed(i18n::msg_sender(
                        "usage.autoplant_seed_add",
                        &sender,
                        &[],
                    )));
                }
                let block = normalize_block(&block_raw);
                let soil = normalize_block(&soil_raw);
                if pumpkin_plugin_api::world::resolve_block_state(&block, &[]).is_none() {
                    return Err(CommandError::CommandFailed(i18n::msg_sender(
                        "error.unknown_block",
                        &sender,
                        &[&block_raw],
                    )));
                }
                if pumpkin_plugin_api::world::resolve_block_state(&soil, &[]).is_none() {
                    return Err(CommandError::CommandFailed(i18n::msg_sender(
                        "error.unknown_block",
                        &sender,
                        &[&soil_raw],
                    )));
                }
                let item = normalize_block(&item_raw);
                let added = crate::with_state(|s| {
                    let settings = &mut s.autoplant;
                    if settings.seeds.contains_key(&item) {
                        return false;
                    }
                    settings.seeds.insert(
                        item.clone(),
                        SeedRule {
                            block: block.clone(),
                            soils: [soil.clone()].into_iter().collect(),
                        },
                    );
                    let _ = settings.save(&format!("{}/autoplant.json", s.data_folder));
                    true
                });
                let key = if added {
                    "autoplant.seed_added"
                } else {
                    "autoplant.seed_already_present"
                };
                let args: Vec<&str> = if added {
                    vec![&item, &block, &soil]
                } else {
                    vec![&item]
                };
                sender.send_message(i18n::msg_sender(key, &sender, &args));
                Ok(if added { 1 } else { 0 })
            }
            "remove" => {
                let item_raw = crate::arg_string(&args, "item");
                if item_raw.is_empty() {
                    return Err(CommandError::CommandFailed(i18n::msg_sender(
                        "usage.autoplant_seed_add",
                        &sender,
                        &[],
                    )));
                }
                let item = normalize_block(&item_raw);
                let removed = crate::with_state(|s| {
                    let settings = &mut s.autoplant;
                    let removed = settings.seeds.remove(&item).is_some();
                    if removed {
                        let _ = settings.save(&format!("{}/autoplant.json", s.data_folder));
                    }
                    removed
                });
                let key = if removed {
                    "autoplant.seed_removed"
                } else {
                    "autoplant.seed_not_present"
                };
                sender.send_message(i18n::msg_sender(key, &sender, &[&item]));
                Ok(if removed { 1 } else { 0 })
            }
            _ => Ok(0),
        }
    }
}

/// `/autoplant seed soil add|remove <item> <soil>`: manages the soil list
/// of a seed rule.
pub struct SoilHandler {
    add: bool,
}

impl CommandHandler for SoilHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        crate::require_feature(config::FEATURE_AUTOPLANT, &sender)?;
        let item_raw = crate::arg_string(&args, "item");
        let soil_raw = crate::arg_string(&args, "soil");
        if item_raw.is_empty() || soil_raw.is_empty() {
            return Err(CommandError::CommandFailed(i18n::msg_sender(
                "usage.autoplant_seed_add",
                &sender,
                &[],
            )));
        }
        let item = normalize_block(&item_raw);
        let soil = normalize_block(&soil_raw);
        if self.add && pumpkin_plugin_api::world::resolve_block_state(&soil, &[]).is_none() {
            return Err(CommandError::CommandFailed(i18n::msg_sender(
                "error.unknown_block",
                &sender,
                &[&soil_raw],
            )));
        }
        let outcome = crate::with_state(|s| {
            let settings = &mut s.autoplant;
            let Some(rule) = settings.seeds.get_mut(&item) else {
                return 0;
            };
            let changed = if self.add {
                rule.soils.insert(soil.clone())
            } else {
                rule.soils.remove(&soil)
            };
            if changed {
                let _ = settings.save(&format!("{}/autoplant.json", s.data_folder));
            }
            if changed {
                1
            } else {
                2
            }
        });
        let key = match (self.add, outcome) {
            (_, 0) => "autoplant.seed_not_present",
            (true, 1) => "autoplant.soil_added",
            (true, _) => "autoplant.soil_already_present",
            (false, 1) => "autoplant.soil_removed",
            (false, _) => "autoplant.soil_not_present",
        };
        let args: Vec<&str> = if key == "autoplant.seed_not_present" {
            vec![&item]
        } else {
            vec![&soil, &item]
        };
        sender.send_message(i18n::msg_sender(key, &sender, &args));
        Ok(if outcome == 1 { 1 } else { 0 })
    }
}

/// Builds the admin `/autoplant` command.
pub fn admin_command() -> Command {
    let str_arg =
        |name: &str| CommandNode::argument(name, &ArgumentType::String(StringType::SingleWord));
    Command::new(
        &["autoplant".to_string()],
        "Manage automatic planting of dropped seeds",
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
                CommandNode::literal("delay")
                    .then(str_arg("value").execute(SetHandler { key: "delay" })),
            )
            .then(
                CommandNode::literal("interval")
                    .then(str_arg("value").execute(SetHandler { key: "interval" })),
            ),
    )
    .then(
        CommandNode::literal("seed")
            .then(CommandNode::literal("list").execute(SeedHandler { action: "list" }))
            .then(CommandNode::literal("add").then(str_arg("item").then(
                str_arg("block").then(str_arg("soil").execute(SeedHandler { action: "add" })),
            )))
            .then(
                CommandNode::literal("remove")
                    .then(str_arg("item").execute(SeedHandler { action: "remove" })),
            )
            .then(
                CommandNode::literal("soil")
                    .then(CommandNode::literal("add").then(
                        str_arg("item").then(str_arg("soil").execute(SoilHandler { add: true })),
                    ))
                    .then(CommandNode::literal("remove").then(
                        str_arg("item").then(str_arg("soil").execute(SoilHandler { add: false })),
                    )),
            ),
    )
    .execute(GetHandler)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path(tag: &str) -> String {
        let dir =
            std::env::temp_dir().join(format!("rpumpkin-ap-test-{}-{}", std::process::id(), tag));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        format!("{}/autoplant.json", dir.to_str().unwrap())
    }

    /// Builds a probe over a flat map of block positions to
    /// `(replaceable, block_name)`.
    fn map_probe(
        blocks: HashMap<(i32, i32, i32), (bool, &'static str)>,
    ) -> impl FnMut(BlockPos) -> (bool, String) {
        move |pos| {
            blocks
                .get(&(pos.x, pos.y, pos.z))
                .map(|(r, n)| (*r, n.to_string()))
                .unwrap_or((true, "minecraft:air".to_string()))
        }
    }

    fn spot_tuple(spot: Option<BlockPos>) -> Option<(i32, i32, i32)> {
        spot.map(|p| (p.x, p.y, p.z))
    }

    #[test]
    fn default_settings_disabled() {
        let s = Settings::default();
        assert!(!s.enabled);
        assert_eq!(s.delay_ticks, VANILLA_DESPAWN_TICKS);
        assert_eq!(s.check_interval_ticks, DEFAULT_CHECK_INTERVAL_TICKS);
        let wheat = s.seeds.get("minecraft:wheat_seeds").unwrap();
        assert_eq!(wheat.block, "minecraft:wheat");
        assert!(wheat.soils.contains("minecraft:farmland"));
        assert_eq!(wheat.soils.len(), 1);
        let oak = s.seeds.get("minecraft:oak_sapling").unwrap();
        assert_eq!(oak.block, "minecraft:oak_sapling");
        assert!(oak.soils.contains("minecraft:grass_block"));
        assert!(oak.soils.contains("minecraft:farmland"));
        assert!(s.seeds.contains_key("minecraft:carrot"));
        assert!(s.seeds.contains_key("minecraft:nether_wart"));
    }

    #[test]
    fn settings_roundtrip() {
        let path = temp_path("roundtrip");
        let mut s = Settings::default();
        s.enabled = true;
        s.delay_ticks = 1200;
        s.check_interval_ticks = 40;
        s.seeds.remove("minecraft:wheat_seeds");
        s.seeds.insert(
            "minecraft:poppy".to_string(),
            SeedRule {
                block: "minecraft:poppy".to_string(),
                soils: ["minecraft:grass_block".to_string()].into_iter().collect(),
            },
        );
        s.save(&path).unwrap();

        let loaded = Settings::load(&path);
        assert!(loaded.enabled);
        assert_eq!(loaded.delay_ticks, 1200);
        assert_eq!(loaded.check_interval_ticks, 40);
        let poppy = loaded.seeds.get("minecraft:poppy").unwrap();
        assert_eq!(poppy.block, "minecraft:poppy");
        assert!(poppy.soils.contains("minecraft:grass_block"));
        // The file content wins over the defaults: the removed default
        // seed stays absent after the roundtrip.
        assert!(!loaded.seeds.contains_key("minecraft:wheat_seeds"));

        let _ = std::fs::remove_dir_all(std::path::Path::new(&path).parent().unwrap());
    }

    #[test]
    fn load_clamps_values() {
        let path = temp_path("clamps");
        std::fs::write(
            &path,
            r#"{"enabled": true, "delay-ticks": 99999, "check-interval-ticks": 0, "seeds": {}}"#,
        )
        .unwrap();
        let loaded = Settings::load(&path);
        assert!(loaded.enabled);
        assert_eq!(loaded.delay_ticks, VANILLA_DESPAWN_TICKS);
        assert_eq!(loaded.check_interval_ticks, 1);
        assert!(loaded.seeds.is_empty());

        let _ = std::fs::remove_dir_all(std::path::Path::new(&path).parent().unwrap());
    }

    #[test]
    fn load_skips_incomplete_seeds() {
        let path = temp_path("incomplete");
        std::fs::write(
            &path,
            r#"{"seeds": {
                "minecraft:wheat_seeds": {"block": "minecraft:wheat", "soils": ["minecraft:farmland"]},
                "minecraft:bad_block": {"block": "", "soils": ["minecraft:farmland"]},
                "minecraft:bad_soils": {"block": "minecraft:wheat", "soils": []}
            }}"#,
        )
        .unwrap();
        let loaded = Settings::load(&path);
        assert_eq!(loaded.seeds.len(), 1);
        assert!(loaded.seeds.contains_key("minecraft:wheat_seeds"));

        let _ = std::fs::remove_dir_all(std::path::Path::new(&path).parent().unwrap());
    }

    #[test]
    fn missing_file_creates_default() {
        let path = temp_path("missing");
        let s = Settings::load(&path);
        assert!(!s.enabled);
        assert!(std::path::Path::new(&path).exists());

        let _ = std::fs::remove_dir_all(std::path::Path::new(&path).parent().unwrap());
    }

    #[test]
    fn spot_on_top_of_soil() {
        // Item resting on farmland: feet in air at y=65, farmland at y=64.
        let soils = ["minecraft:farmland".to_string()].into_iter().collect();
        let blocks = HashMap::from([((0, 64, 0), (false, "minecraft:farmland"))]);
        let spot = find_planting_spot((0.5, 65.0, 0.5), &soils, map_probe(blocks));
        assert_eq!(spot_tuple(spot), Some((0, 65, 0)));
    }

    #[test]
    fn spot_sunk_into_soil() {
        // Float epsilon: feet inside the farmland block itself (y=64.99).
        let soils = ["minecraft:farmland".to_string()].into_iter().collect();
        let blocks = HashMap::from([((0, 64, 0), (false, "minecraft:farmland"))]);
        let spot = find_planting_spot((0.5, 64.99, 0.5), &soils, map_probe(blocks));
        assert_eq!(spot_tuple(spot), Some((0, 65, 0)));
    }

    #[test]
    fn spot_rejects_wrong_soil() {
        let soils = ["minecraft:farmland".to_string()].into_iter().collect();
        let blocks = HashMap::from([((0, 64, 0), (false, "minecraft:stone"))]);
        let spot = find_planting_spot((0.5, 65.0, 0.5), &soils, map_probe(blocks));
        assert_eq!(spot_tuple(spot), None);
    }

    #[test]
    fn spot_rejects_occupied_planting_position() {
        // Feet block is a solid block and the block below is not a soil.
        let soils = ["minecraft:farmland".to_string()].into_iter().collect();
        let blocks = HashMap::from([
            ((0, 65, 0), (false, "minecraft:stone")),
            ((0, 64, 0), (false, "minecraft:stone")),
        ]);
        let spot = find_planting_spot((0.5, 65.0, 0.5), &soils, map_probe(blocks));
        assert_eq!(spot_tuple(spot), None);
    }

    #[test]
    fn spot_rejects_soil_without_room_above() {
        // Feet inside the soil but the block above is solid.
        let soils = ["minecraft:farmland".to_string()].into_iter().collect();
        let blocks = HashMap::from([
            ((0, 64, 0), (false, "minecraft:farmland")),
            ((0, 65, 0), (false, "minecraft:stone")),
        ]);
        let spot = find_planting_spot((0.5, 64.99, 0.5), &soils, map_probe(blocks));
        assert_eq!(spot_tuple(spot), None);
    }

    #[test]
    fn spot_accepts_replaceable_plant_position() {
        // Tall grass at the feet is replaceable: the plant replaces it.
        let soils = ["minecraft:grass_block".to_string()].into_iter().collect();
        let blocks = HashMap::from([
            ((0, 64, 0), (false, "minecraft:grass_block")),
            ((0, 65, 0), (true, "minecraft:short_grass")),
        ]);
        let spot = find_planting_spot((0.5, 65.0, 0.5), &soils, map_probe(blocks));
        assert_eq!(spot_tuple(spot), Some((0, 65, 0)));
    }
}
