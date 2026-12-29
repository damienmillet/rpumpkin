//! "sightline" feature: nametags are only visible when the line of sight
//! between two players is clear (Pumpkin equivalent of VisTag).
//!
//! Each player gets their own scoreboard with a `rpumpkin_hidden` team
//! (`nametag-visibility = never`): placing a player in it hides their
//! nametag for that observer only. Every `check-interval-ticks`, each pair
//! of players in the same world is re-evaluated (admin toggle, sneak,
//! max distance, FOV cone, line of sight) and team membership is updated.
//!
//! Settings, block lists and toggles are persisted in
//! `<data_folder>/sightline.json`.

use std::collections::HashSet;

use pumpkin_plugin_api::command::{
    Arg, ArgumentType, CommandError, CommandNode, CommandSender, ConsumedArgs, StringType,
};
use pumpkin_plugin_api::commands::CommandHandler;
use pumpkin_plugin_api::common::BlockPos;
use pumpkin_plugin_api::events::{EventHandler, EventRef, PlayerLeaveEvent, ServerTickStartEvent};
use pumpkin_plugin_api::scoreboard::Scoreboard;
use pumpkin_plugin_api::text::TextComponent;
use pumpkin_plugin_api::world::BoundingBox;
use pumpkin_plugin_api::{
    BlockState, NametagVisibility, Player, Server, TeamSettingsBuilder, World,
};

use crate::config;
use crate::i18n;

/// Name of the "hidden nametag" team, per observer (16 chars max).
pub const TEAM_NAME: &str = "rpumpkin_hidden";

/// Ray sampling step, in blocks.
const STEP: f64 = 0.5;

type Vec3 = (f64, f64, f64);

/// Feature settings, loaded from `sightline.json`.
#[derive(Clone)]
pub struct Settings {
    /// Check interval, in ticks (20 = 1 s).
    pub check_interval_ticks: u32,
    /// Max distance (blocks) at which a nametag can be visible.
    pub max_distance: f64,
    /// Hide nametags of sneaking players.
    pub hide_when_sneaking: bool,
    /// Half-angle of the FOV cone in degrees (0 = disabled).
    pub fov_cone_degrees: f64,
    /// true = exact ray against collision shapes, false = block-center test.
    pub exact_raycast: bool,
    /// Blocks that never hide nametags (highest priority).
    pub excluded: HashSet<String>,
    /// Blocks that always hide nametags, even transparent ones.
    pub included: HashSet<String>,
    /// UUIDs of players whose filtering is disabled by an admin.
    pub toggled_off: HashSet<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            check_interval_ticks: 10,
            max_distance: 64.0,
            hide_when_sneaking: true,
            fov_cone_degrees: 0.0,
            exact_raycast: true,
            excluded: HashSet::new(),
            included: HashSet::new(),
            toggled_off: HashSet::new(),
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
                    if let Some(v) = map.get("check-interval-ticks").and_then(|v| v.as_u64()) {
                        settings.check_interval_ticks = (v as u32).clamp(1, 1200);
                    }
                    if let Some(v) = map.get("max-distance").and_then(|v| v.as_f64()) {
                        settings.max_distance = v.max(1.0);
                    }
                    if let Some(v) = map.get("hide-when-sneaking").and_then(|v| v.as_bool()) {
                        settings.hide_when_sneaking = v;
                    }
                    if let Some(v) = map.get("fov-cone-degrees").and_then(|v| v.as_f64()) {
                        settings.fov_cone_degrees = v.max(0.0);
                    }
                    if let Some(v) = map.get("exact-raycast").and_then(|v| v.as_bool()) {
                        settings.exact_raycast = v;
                    }
                    let read_list = |key: &str| -> HashSet<String> {
                        map.get(key)
                            .and_then(|v| v.as_array())
                            .map(|list| {
                                list.iter()
                                    .filter_map(|e| e.as_str().map(normalize_block))
                                    .collect()
                            })
                            .unwrap_or_default()
                    };
                    settings.excluded = read_list("excluded");
                    settings.included = read_list("included");
                    settings.toggled_off = read_list("toggled-off-players");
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
        let list = |set: &HashSet<String>| -> serde_json::Value {
            let mut items: Vec<&String> = set.iter().collect();
            items.sort();
            items
                .into_iter()
                .map(|s| serde_json::Value::String(s.clone()))
                .collect::<Vec<_>>()
                .into()
        };
        let mut map = serde_json::Map::new();
        map.insert(
            "check-interval-ticks".into(),
            (self.check_interval_ticks as u64).into(),
        );
        map.insert("max-distance".into(), self.max_distance.into());
        map.insert("hide-when-sneaking".into(), self.hide_when_sneaking.into());
        map.insert("fov-cone-degrees".into(), self.fov_cone_degrees.into());
        map.insert("exact-raycast".into(), self.exact_raycast.into());
        map.insert("excluded".into(), list(&self.excluded));
        map.insert("included".into(), list(&self.included));
        map.insert("toggled-off-players".into(), list(&self.toggled_off));
        serde_json::Value::Object(map).to_string()
    }
}

/// Normalizes a block identifier: lowercase, `minecraft:` prefix if absent.
pub fn normalize_block(raw: &str) -> String {
    let name = raw.trim().to_lowercase();
    if name.contains(':') {
        name
    } else {
        format!("minecraft:{name}")
    }
}

// --- Geometry ---

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    (a.0 - b.0, a.1 - b.1, a.2 - b.2)
}

fn add(a: Vec3, b: Vec3) -> Vec3 {
    (a.0 + b.0, a.1 + b.1, a.2 + b.2)
}

fn mul(a: Vec3, k: f64) -> Vec3 {
    (a.0 * k, a.1 * k, a.2 * k)
}

fn dot(a: Vec3, b: Vec3) -> f64 {
    a.0 * b.0 + a.1 * b.1 + a.2 * b.2
}

fn length(a: Vec3) -> f64 {
    dot(a, a).sqrt()
}

fn normalize(a: Vec3) -> Vec3 {
    let l = length(a);
    if l < 1.0e-9 {
        (0.0, 0.0, 0.0)
    } else {
        mul(a, 1.0 / l)
    }
}

fn distance(a: Vec3, b: Vec3) -> f64 {
    length(sub(a, b))
}

/// Player look direction from yaw/pitch (Minecraft convention).
fn look_direction(yaw: f32, pitch: f32) -> Vec3 {
    let yaw = f64::from(yaw).to_radians();
    let pitch = f64::from(pitch).to_radians();
    (
        -yaw.sin() * pitch.cos(),
        -pitch.sin(),
        yaw.cos() * pitch.cos(),
    )
}

fn block_pos_of(p: Vec3) -> BlockPos {
    BlockPos {
        x: p.0.floor() as i32,
        y: p.1.floor() as i32,
        z: p.2.floor() as i32,
    }
}

// --- Line of sight ---

/// true if the block hides a nametag: `included` > default behavior
/// (full opaque cube); `excluded` never hides (highest priority).
fn hides(settings: &Settings, state: &BlockState) -> bool {
    if state.is_air || state.is_liquid {
        return false;
    }
    if settings.excluded.contains(&state.block_name) {
        return false;
    }
    if settings.included.contains(&state.block_name) {
        return true;
    }
    state.is_full_cube && state.opacity >= 15
}

/// true if no hiding block separates the two eye positions.
fn has_line_of_sight(world: &World, from: Vec3, to: Vec3, settings: &Settings) -> bool {
    let dist = distance(from, to);
    // Margin near both eyes to avoid false positives at short distance.
    let margin = 1.0f64.min(dist * 0.25);
    let direction = normalize(sub(to, from));
    let start = add(from, mul(direction, margin));
    let ray_length = dist - 2.0 * margin;
    if ray_length <= 0.0 {
        return true;
    }
    if settings.exact_raycast {
        exact_ray_free(world, start, direction, ray_length, settings)
    } else {
        coarse_ray_free(world, from, direction, dist, margin, settings)
    }
}

/// Exact ray: for each candidate block along the segment, segment-vs-box
/// intersection with each collision shape of the block (slab method).
fn exact_ray_free(
    world: &World,
    start: Vec3,
    direction: Vec3,
    length: f64,
    settings: &Settings,
) -> bool {
    let end = add(start, mul(direction, length));
    let mut candidates: HashSet<(i32, i32, i32)> = HashSet::new();
    let mut t = 0.0;
    while t <= length {
        let pos = block_pos_of(add(start, mul(direction, t)));
        candidates.insert((pos.x, pos.y, pos.z));
        t += STEP;
    }
    for (bx, by, bz) in candidates {
        let state = world.get_block_state(BlockPos {
            x: bx,
            y: by,
            z: bz,
        });
        if !hides(settings, &state) {
            continue;
        }
        if state.collision_shapes.is_empty() {
            // No collision shape (e.g. torch): unit cube of the block.
            let unit = BoundingBox {
                min: (bx as f64, by as f64, bz as f64),
                max: (bx as f64 + 1.0, by as f64 + 1.0, bz as f64 + 1.0),
            };
            if point_in_box(start, &unit)
                || point_in_box(end, &unit)
                || segment_intersects_box(start, end, &unit)
            {
                return false;
            }
        } else {
            for shape in &state.collision_shapes {
                if point_in_box(start, shape)
                    || point_in_box(end, shape)
                    || segment_intersects_box(start, end, shape)
                {
                    return false;
                }
            }
        }
    }
    true
}

/// Coarse ray: samples the segment and tests the block at each sample.
fn coarse_ray_free(
    world: &World,
    from: Vec3,
    direction: Vec3,
    dist: f64,
    margin: f64,
    settings: &Settings,
) -> bool {
    let mut t = margin;
    while t < dist - margin {
        let state = world.get_block_state(block_pos_of(add(from, mul(direction, t))));
        if hides(settings, &state) {
            return false;
        }
        t += STEP;
    }
    true
}

fn point_in_box(p: Vec3, b: &BoundingBox) -> bool {
    p.0 >= b.min.0
        && p.0 <= b.max.0
        && p.1 >= b.min.1
        && p.1 <= b.max.1
        && p.2 >= b.min.2
        && p.2 <= b.max.2
}

/// Segment-AABB intersection (slab method).
fn segment_intersects_box(start: Vec3, end: Vec3, b: &BoundingBox) -> bool {
    let d = [end.0 - start.0, end.1 - start.1, end.2 - start.2];
    let s = [start.0, start.1, start.2];
    let lo = [b.min.0, b.min.1, b.min.2];
    let hi = [b.max.0, b.max.1, b.max.2];
    let mut t_min = 0.0f64;
    let mut t_max = 1.0f64;
    for i in 0..3 {
        if d[i].abs() < 1.0e-9 {
            if s[i] < lo[i] || s[i] > hi[i] {
                return false;
            }
        } else {
            let mut t1 = (lo[i] - s[i]) / d[i];
            let mut t2 = (hi[i] - s[i]) / d[i];
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            t_min = t_min.max(t1);
            t_max = t_max.min(t2);
            if t_min > t_max {
                return false;
            }
        }
    }
    true
}

// --- Nametag visibility ---

/// true if `target`'s nametag should be visible to `viewer`.
pub fn is_visible_to(viewer: &Player, target: &Player, settings: &Settings) -> bool {
    if settings.toggled_off.contains(&viewer.get_id().to_string()) {
        return true;
    }
    if settings.hide_when_sneaking && target.as_entity().is_sneaking() {
        return false;
    }
    let from = viewer.as_entity().get_eye_position();
    let to = target.as_entity().get_eye_position();
    let dist = distance(from, to);
    if dist > settings.max_distance {
        return false;
    }
    if dist < 1.0 {
        return true;
    }
    if settings.fov_cone_degrees > 0.0 {
        let look = look_direction(viewer.get_yaw(), viewer.get_pitch());
        let to_target = normalize(sub(to, from));
        if dot(look, to_target) < settings.fov_cone_degrees.to_radians().cos() {
            return false;
        }
    }
    has_line_of_sight(&viewer.get_world(), from, to, settings)
}

/// Creates the hidden team on the player's scoreboard if it doesn't exist.
fn ensure_hidden_team(board: &Scoreboard) {
    if board.get_team(TEAM_NAME).is_none() {
        let team_settings = TeamSettingsBuilder::new()
            .nametag_visibility(NametagVisibility::Never)
            .see_friendly_invisibles(false)
            .build();
        board.create_team(TEAM_NAME, team_settings);
    }
}

/// Re-evaluates all viewer/target pairs and updates hidden teams.
pub fn update_all_viewers(server: &Server) {
    let settings = crate::with_state(|s| s.sightline.clone());
    let players = server.get_all_players();
    for viewer in &players {
        let Some(java) = viewer.as_java() else {
            continue;
        };
        let board = java.get_scoreboard();
        ensure_hidden_team(&board);
        let hidden: HashSet<String> = board.get_team_players(TEAM_NAME).into_iter().collect();
        let world_id = viewer.get_world().get_id();
        let viewer_name = viewer.get_name();
        for target in &players {
            let target_name = target.get_name();
            if target_name == viewer_name {
                continue;
            }
            if target.get_world().get_id() != world_id {
                continue;
            }
            let visible = is_visible_to(viewer, target, &settings);
            let is_hidden = hidden.contains(&target_name);
            if visible && is_hidden {
                board.remove_player_from_team(TEAM_NAME, &target_name);
            } else if !visible && !is_hidden {
                board.add_player_to_team(TEAM_NAME, &target_name);
            }
        }
    }
}

// --- Events ---

/// Periodic nametag visibility check.
pub struct TickHandler;

impl EventHandler<ServerTickStartEvent> for TickHandler {
    async fn handle(&self, server: Server, event: EventRef<'_, ServerTickStartEvent>) {
        if !crate::feature_active(config::FEATURE_SIGHTLINE) {
            return;
        }
        let Ok(data) = event.get() else { return };
        let interval = crate::with_state(|s| s.sightline.check_interval_ticks);
        if data.tick % interval.max(1) as i32 == 0 {
            update_all_viewers(&server);
        }
    }
}

/// Removes the leaving player from other players' hidden teams.
pub struct LeaveHandler;

impl EventHandler<PlayerLeaveEvent> for LeaveHandler {
    async fn handle(&self, server: Server, event: EventRef<'_, PlayerLeaveEvent>) {
        if !crate::feature_active(config::FEATURE_SIGHTLINE) {
            return;
        }
        let Ok(data) = event.get() else { return };
        let leaver = data.player.get_name();
        for viewer in server.get_all_players() {
            if viewer.get_name() == leaver {
                continue;
            }
            if let Some(java) = viewer.as_java() {
                let board = java.get_scoreboard();
                if board.get_team(TEAM_NAME).is_some() {
                    board.remove_player_from_team(TEAM_NAME, &leaver);
                }
            }
        }
    }
}

// --- Commands ---

fn settings_path() -> String {
    crate::with_state(|s| format!("{}/sightline.json", s.data_folder))
}

/// `/sightline toggle <players...>`: enables/disables filtering for players.
pub struct ToggleHandler;

impl CommandHandler for ToggleHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        crate::require_feature(config::FEATURE_SIGHTLINE, &sender)?;
        let targets = match args.get_value("players") {
            Arg::Players(players) => players,
            _ => Vec::new(),
        };
        if targets.is_empty() {
            return Err(CommandError::CommandFailed(i18n::msg_sender(
                "error.player_not_found",
                &sender,
                &[],
            )));
        }
        let mut count = 0;
        for target in &targets {
            let uuid = target.get_id().to_string();
            let enabled = crate::with_state(|s| {
                let enabled = if s.sightline.toggled_off.remove(&uuid) {
                    true
                } else {
                    s.sightline.toggled_off.insert(uuid);
                    false
                };
                let _ = s
                    .sightline
                    .save(&format!("{}/sightline.json", s.data_folder));
                enabled
            });
            let key = if enabled {
                "sightline.toggle_enabled"
            } else {
                "sightline.toggle_disabled"
            };
            let name = target.get_name();
            sender.send_message(i18n::msg_sender(key, &sender, &[&name]));
            let self_key = if enabled {
                "sightline.self_enabled"
            } else {
                "sightline.self_disabled"
            };
            target.send_system_message(i18n::msg_player(self_key, target, &[]), false);
            count += 1;
        }
        Ok(count)
    }
}

/// Builds the `<list> add|remove|list` sub-tree for `excluded`/`included`.
pub fn list_command(list: &'static str) -> CommandNode {
    CommandNode::literal(list)
        .then(
            CommandNode::literal("add").then(
                CommandNode::argument("block", &ArgumentType::String(StringType::SingleWord))
                    .execute(ListModifyHandler { list, add: true }),
            ),
        )
        .then(
            CommandNode::literal("remove").then(
                CommandNode::argument("block", &ArgumentType::String(StringType::SingleWord))
                    .execute(ListModifyHandler { list, add: false }),
            ),
        )
        .then(CommandNode::literal("list").execute(ListShowHandler { list }))
}

/// `/sightline <list> add|remove <block>`: modifies a persistent block list.
pub struct ListModifyHandler {
    list: &'static str,
    add: bool,
}

impl CommandHandler for ListModifyHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        crate::require_feature(config::FEATURE_SIGHTLINE, &sender)?;
        let raw = crate::arg_string(&args, "block");
        if raw.is_empty() {
            return Err(CommandError::CommandFailed(i18n::msg_sender(
                "usage.sightline_list",
                &sender,
                &[],
            )));
        }
        let name = normalize_block(&raw);
        if pumpkin_plugin_api::world::resolve_block_state(&name, &[]).is_none() {
            return Err(CommandError::CommandFailed(i18n::msg_sender(
                "error.unknown_block",
                &sender,
                &[&raw],
            )));
        }
        let (changed, name) = crate::with_state(|s| {
            let set = if self.list == "excluded" {
                &mut s.sightline.excluded
            } else {
                &mut s.sightline.included
            };
            let changed = if self.add {
                set.insert(name.clone())
            } else {
                set.remove(&name)
            };
            if changed {
                let _ = s
                    .sightline
                    .save(&format!("{}/sightline.json", s.data_folder));
            }
            (changed, name)
        });
        if changed {
            let key = if self.add {
                "sightline.list_added"
            } else {
                "sightline.list_removed"
            };
            sender.send_message(i18n::msg_sender(key, &sender, &[&name, self.list]));
            Ok(1)
        } else {
            let key = if self.add {
                "sightline.list_already_present"
            } else {
                "sightline.list_not_present"
            };
            sender.send_message(i18n::msg_sender(key, &sender, &[&name, self.list]));
            Ok(0)
        }
    }
}

/// `/sightline <list> list`: displays a block list.
pub struct ListShowHandler {
    list: &'static str,
}

impl CommandHandler for ListShowHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        _args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        crate::require_feature(config::FEATURE_SIGHTLINE, &sender)?;
        let (empty, items) = crate::with_state(|s| {
            let set = if self.list == "excluded" {
                &s.sightline.excluded
            } else {
                &s.sightline.included
            };
            let mut items: Vec<&String> = set.iter().collect();
            items.sort();
            (
                items.is_empty(),
                items
                    .into_iter()
                    .map(|s| s.as_str())
                    .collect::<Vec<_>>()
                    .join(", "),
            )
        });
        if empty {
            sender.send_message(i18n::msg_sender(
                "sightline.list_empty",
                &sender,
                &[self.list],
            ));
        } else {
            sender.send_message(i18n::msg_sender(
                "sightline.list_header",
                &sender,
                &[self.list, &items],
            ));
        }
        Ok(1)
    }
}

/// `/sightline reload`: reloads `sightline.json` from disk.
pub struct ReloadHandler;

impl CommandHandler for ReloadHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        _args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        crate::require_feature(config::FEATURE_SIGHTLINE, &sender)?;
        let path = settings_path();
        crate::with_state(|s| s.sightline = Settings::load(&path));
        sender.send_message(i18n::msg_sender("sightline.reloaded", &sender, &[]));
        Ok(1)
    }
}

/// Builds the `/sightline set <key> <value>` sub-tree for scalar settings.
pub fn set_command() -> CommandNode {
    let str_arg = || CommandNode::argument("value", &ArgumentType::String(StringType::SingleWord));
    let bool_arg = || CommandNode::argument("value", &ArgumentType::Bool);
    CommandNode::literal("set")
        .then(
            CommandNode::literal("check-interval-ticks").then(str_arg().execute(SetHandler {
                key: "check-interval-ticks",
            })),
        )
        .then(
            CommandNode::literal("max-distance").then(str_arg().execute(SetHandler {
                key: "max-distance",
            })),
        )
        .then(
            CommandNode::literal("hide-when-sneaking").then(bool_arg().execute(SetHandler {
                key: "hide-when-sneaking",
            })),
        )
        .then(
            CommandNode::literal("fov-cone-degrees").then(str_arg().execute(SetHandler {
                key: "fov-cone-degrees",
            })),
        )
        .then(
            CommandNode::literal("exact-raycast").then(bool_arg().execute(SetHandler {
                key: "exact-raycast",
            })),
        )
}

/// `/sightline set <key> <value>`: updates a scalar setting, persisted.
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
        crate::require_feature(config::FEATURE_SIGHTLINE, &sender)?;
        let raw = crate::arg_string(&args, "value");
        let bool_val = match args.get_value("value") {
            Arg::Bool(b) => Some(b),
            _ => None,
        };
        let result = crate::with_state(|s| {
            let settings = &mut s.sightline;
            let path = format!("{}/sightline.json", s.data_folder);
            match self.key {
                "check-interval-ticks" => match raw.parse::<u32>() {
                    Ok(n) => {
                        settings.check_interval_ticks = n.clamp(1, 1200);
                        let _ = settings.save(&path);
                        Ok(settings.check_interval_ticks.to_string())
                    }
                    Err(_) => Err(()),
                },
                "max-distance" => match raw.parse::<f64>() {
                    Ok(n) => {
                        settings.max_distance = n.max(1.0);
                        let _ = settings.save(&path);
                        Ok(format!("{:.1}", settings.max_distance))
                    }
                    Err(_) => Err(()),
                },
                "hide-when-sneaking" => match bool_val {
                    Some(b) => {
                        settings.hide_when_sneaking = b;
                        let _ = settings.save(&path);
                        Ok(b.to_string())
                    }
                    None => Err(()),
                },
                "fov-cone-degrees" => match raw.parse::<f64>() {
                    Ok(n) => {
                        settings.fov_cone_degrees = n.clamp(0.0, 180.0);
                        let _ = settings.save(&path);
                        Ok(format!("{:.1}", settings.fov_cone_degrees))
                    }
                    Err(_) => Err(()),
                },
                "exact-raycast" => match bool_val {
                    Some(b) => {
                        settings.exact_raycast = b;
                        let _ = settings.save(&path);
                        Ok(b.to_string())
                    }
                    None => Err(()),
                },
                _ => Err(()),
            }
        });
        match result {
            Ok(value_str) => {
                sender.send_message(i18n::msg_sender(
                    "sightline.set_ok",
                    &sender,
                    &[self.key, &value_str],
                ));
                Ok(1)
            }
            Err(()) => Err(CommandError::CommandFailed(i18n::msg_sender(
                "sightline.set_invalid",
                &sender,
                &[self.key],
            ))),
        }
    }
}

/// `/sightline get`: displays current settings.
pub struct GetHandler;

impl CommandHandler for GetHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        _args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        crate::require_feature(config::FEATURE_SIGHTLINE, &sender)?;
        let settings = crate::with_state(|s| s.sightline.clone());
        let locale = i18n::locale_of_sender(&sender);
        let header = i18n::tr("sightline.get_header", locale, &[]);
        let lines = vec![
            header,
            i18n::tr(
                "sightline.get.check_interval",
                locale,
                &[&settings.check_interval_ticks.to_string()],
            ),
            i18n::tr(
                "sightline.get.max_distance",
                locale,
                &[&format!("{:.1}", settings.max_distance)],
            ),
            i18n::tr(
                "sightline.get.hide_sneaking",
                locale,
                &[&settings.hide_when_sneaking.to_string()],
            ),
            i18n::tr(
                "sightline.get.fov_cone",
                locale,
                &[&format!("{:.1}", settings.fov_cone_degrees)],
            ),
            i18n::tr(
                "sightline.get.exact_raycast",
                locale,
                &[&settings.exact_raycast.to_string()],
            ),
            i18n::tr(
                "sightline.get.excluded_count",
                locale,
                &[&settings.excluded.len().to_string()],
            ),
            i18n::tr(
                "sightline.get.included_count",
                locale,
                &[&settings.included.len().to_string()],
            ),
            i18n::tr(
                "sightline.get.toggled_off_count",
                locale,
                &[&settings.toggled_off.len().to_string()],
            ),
        ];
        sender.send_message(TextComponent::from_legacy_string(&lines.join("\n")));
        Ok(1)
    }
}
