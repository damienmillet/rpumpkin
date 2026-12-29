//! RPumpkin — Unified RolePlay for Pumpkin servers.
//!
//! Provides persistent character sheets, RP chat (HRP/RP),
//! RolePlay commands (/roll, /me, /do, /hrp, /sheet), job outfits
//! with player head preservation (/job), nametags visible only
//! with line of sight (/sightline), configurable command
//! aliases (/alias, aliases.json), experimental falling
//! block physics (/fallingblocks, disabled by default),
//! configurable plant growth delays (/growthdelay, disabled by
//! default), automatic planting of dropped seeds
//! (/autoplant, disabled by default), a wake-up slowness
//! effect on first join of the day (/wakeup, disabled by
//! default) and Zeus storm RP sanctions (/storm, disabled by
//! default).

pub mod aliases;
pub mod autoplant;
pub mod books;
pub mod config;
pub mod falling_blocks;
pub mod growth_delay;
pub mod i18n;
pub mod sightline;
pub mod skins;
pub mod storm;
pub mod wakeup;

use std::collections::HashMap;
use std::sync::Mutex;

use pumpkin_plugin_api::command::{
    Arg, ArgumentType, Command, CommandError, CommandNode, CommandSender, ConsumedArgs, StringType,
};
use pumpkin_plugin_api::commands::CommandHandler;
use pumpkin_plugin_api::data_components::DataComponent;
use pumpkin_plugin_api::events::{EventHandler, EventPriority, EventRef, PlayerChatEvent};
use pumpkin_plugin_api::permission::{Permission, PermissionDefault, PermissionLevel};
use pumpkin_plugin_api::permissions::{FS_READ_DATA, FS_WRITE_DATA};
use pumpkin_plugin_api::text::TextComponent;
use pumpkin_plugin_api::ItemStack;
use pumpkin_plugin_api::{register_plugin, Context, Plugin, PluginMetadata, Server};

/// A player's character sheet.
#[derive(Default, Clone)]
struct CharacterSheet {
    /// Character name (RP name). Empty = not set.
    name: String,
    /// Character description / backstory.
    description: String,
    /// Character job.
    job: String,
    /// RP mode active (`true` = RP-formatted messages, `false` = normal chat).
    rp_mode: bool,
}

/// Global plugin state, protected by a mutex.
struct State {
    /// Sheets indexed by Minecraft account name.
    sheets: HashMap<String, CharacterSheet>,
    /// Path to the persistent data folder.
    data_folder: String,
    /// Feature configuration.
    plugin_config: config::Config,
    /// Books loaded from `<data_folder>/books/`.
    books: std::collections::BTreeMap<String, books::Book>,
    /// Settings for the "sightline" feature (`sightline.json`).
    sightline: sightline::Settings,
    /// Command aliases loaded from `<data_folder>/aliases.json`.
    aliases: std::collections::BTreeMap<String, String>,
    /// Settings for the "falling_blocks" feature (`falling_blocks.json`).
    falling_blocks: falling_blocks::Settings,
    /// Settings for the "growth_delay" feature (`growth_delay.json`).
    growth_delay: growth_delay::Settings,
    /// Settings for the "autoplant" feature (`autoplant.json`).
    autoplant: autoplant::Settings,
    /// Settings for the "wakeup" feature (`wakeup.json`).
    wakeup: wakeup::Settings,
    /// Last wake-up day per player UUID (UTC day number), from `wakeup_data.json`.
    wakeup_last_day: HashMap<String, u64>,
    /// Active wake-up effects: player UUID -> scheduled end-task id.
    wakeup_active: HashMap<String, u32>,
    /// Settings for the "storm" feature (`storm.json`).
    storm: storm::Settings,
    /// Storm targets keyed by player name.
    storm_targets: HashMap<String, storm::StormTarget>,
    /// Tracked plantings keyed by (world name, x, y, z).
    plantings: HashMap<growth_delay::PlantingKey, growth_delay::Planting>,
    /// Queue of positions pending falling-block conversion.
    falling_queue: std::collections::VecDeque<falling_blocks::PendingFall>,
    /// Deduplication set for queued positions: (world_name, x, y, z).
    falling_queued: std::collections::HashSet<(String, i32, i32, i32)>,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

fn with_state<R>(f: impl FnOnce(&mut State) -> R) -> R {
    let mut guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
    if guard.is_none() {
        let plugin_config = config::Config::default();
        *guard = Some(State {
            sheets: HashMap::new(),
            data_folder: String::new(),
            plugin_config,
            books: std::collections::BTreeMap::new(),
            sightline: sightline::Settings::default(),
            aliases: std::collections::BTreeMap::new(),
            falling_blocks: falling_blocks::Settings::default(),
            growth_delay: growth_delay::Settings::default(),
            autoplant: autoplant::Settings::default(),
            wakeup: wakeup::Settings::default(),
            wakeup_last_day: HashMap::new(),
            wakeup_active: HashMap::new(),
            storm: storm::Settings::default(),
            storm_targets: HashMap::new(),
            plantings: HashMap::new(),
            falling_queue: std::collections::VecDeque::new(),
            falling_queued: std::collections::HashSet::new(),
        });
    }
    f(guard.as_mut().unwrap())
}

/// Read access to the feature configuration.
pub fn with_config<R>(f: impl FnOnce(&config::Config) -> R) -> R {
    with_state(|s| f(&s.plugin_config))
}

/// Returns whether a feature is active at runtime.
pub fn feature_active(feature: &str) -> bool {
    with_config(|c| c.enabled(feature))
}

/// Returns an error if the feature is disabled, for command handlers.
pub fn require_feature(feature: &str, sender: &CommandSender) -> Result<(), CommandError> {
    if feature_active(feature) {
        Ok(())
    } else {
        Err(CommandError::CommandFailed(i18n::msg_sender(
            "error.feature_disabled",
            sender,
            &[feature],
        )))
    }
}

fn sheet_of(player_name: &str) -> CharacterSheet {
    with_state(|s| s.sheets.get(player_name).cloned().unwrap_or_default())
}

fn set_sheet(player_name: &str, sheet: CharacterSheet) {
    with_state(|s| s.sheets.insert(player_name.to_string(), sheet));
}

fn save_sheets() -> Result<(), String> {
    let (path, json) = with_state(|s| {
        let path = format!("{}/sheets.json", s.data_folder);
        let mut map = serde_json::Map::new();
        for (player, sheet) in &s.sheets {
            let mut entry = serde_json::Map::new();
            entry.insert("name".into(), sheet.name.clone().into());
            entry.insert("description".into(), sheet.description.clone().into());
            entry.insert("job".into(), sheet.job.clone().into());
            entry.insert("rp_mode".into(), sheet.rp_mode.into());
            map.insert(player.clone(), serde_json::Value::Object(entry));
        }
        (path, serde_json::Value::Object(map).to_string())
    });
    if path.is_empty() {
        return Ok(());
    }
    std::fs::write(&path, json).map_err(|e| e.to_string())
}

fn load_sheets() {
    let (path, _) = with_state(|s| (format!("{}/sheets.json", s.data_folder), ()));
    if path.is_empty() {
        return;
    }
    let Ok(content) = std::fs::read_to_string(&path) else {
        return;
    };
    let Ok(serde_json::Value::Object(map)) = serde_json::from_str(&content) else {
        return;
    };
    with_state(|s| {
        for (player, entry) in map {
            let get = |key: &str| {
                entry
                    .get(key)
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or_default()
                    .to_string()
            };
            let rp_mode = entry
                .get("rp_mode")
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(false);
            s.sheets.insert(
                player,
                CharacterSheet {
                    name: get("name"),
                    description: get("description"),
                    job: get("job"),
                    rp_mode,
                },
            );
        }
    });
}

fn rp_display_name(player_name: &str) -> String {
    let sheet = sheet_of(player_name);
    if sheet.name.is_empty() {
        player_name.to_string()
    } else {
        sheet.name
    }
}

pub fn arg_string(args: &ConsumedArgs, key: &str) -> String {
    match args.get_value(key) {
        Arg::Simple(s) | Arg::Msg(s) => s,
        _ => String::new(),
    }
}

// --- Commands ---

struct RollHandler;

impl CommandHandler for RollHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        require_feature(config::FEATURE_RP_COMMANDS, &sender)?;
        let faces = arg_string(&args, "faces").parse::<u32>().unwrap_or(100);
        let faces = faces.clamp(2, 1000);
        let result = pseudo_random(1, faces);
        let name = sender.get_name();
        let faces_str = faces.to_string();
        let result_str = result.to_string();
        broadcast_message(&server, "roll.result", &[&name, &faces_str, &result_str]);
        Ok(0)
    }
}

fn pseudo_random(min: u32, max: u32) -> u32 {
    if max <= min {
        return min;
    }
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    let ticks = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as u32)
        .unwrap_or(0);
    min + t.wrapping_mul(2654435761).wrapping_add(ticks) % (max - min + 1)
}

/// Broadcasts a translated message to all players, each in their own locale.
pub fn broadcast_message(server: &Server, key: &str, args: &[&str]) {
    for player in server.get_all_players() {
        let component = i18n::msg_player(key, &player, args);
        player.send_system_message(component, false);
    }
}

struct MeHandler;

impl CommandHandler for MeHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        require_feature(config::FEATURE_RP_COMMANDS, &sender)?;
        let action = arg_string(&args, "action");
        if action.is_empty() {
            return Err(CommandError::CommandFailed(i18n::msg_sender(
                "usage.me",
                &sender,
                &[],
            )));
        }
        let display = rp_display_name(&sender.get_name());
        broadcast_message(&server, "chat.me_format", &[&display, &action]);
        Ok(0)
    }
}

struct DoHandler;

impl CommandHandler for DoHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        require_feature(config::FEATURE_RP_COMMANDS, &sender)?;
        let action = arg_string(&args, "action");
        if action.is_empty() {
            return Err(CommandError::CommandFailed(i18n::msg_sender(
                "usage.do",
                &sender,
                &[],
            )));
        }
        let display = rp_display_name(&sender.get_name());
        broadcast_message(&server, "chat.do_format", &[&display, &action]);
        Ok(0)
    }
}

struct HrpHandler;

impl CommandHandler for HrpHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        require_feature(config::FEATURE_RP_COMMANDS, &sender)?;
        let message = arg_string(&args, "message");
        if message.is_empty() {
            return Err(CommandError::CommandFailed(i18n::msg_sender(
                "usage.hrp",
                &sender,
                &[],
            )));
        }
        let name = sender.get_name();
        broadcast_message(&server, "chat.hrp_format", &[&name, &message]);
        Ok(0)
    }
}

struct SheetSetHandler;

impl CommandHandler for SheetSetHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        require_feature(config::FEATURE_SHEETS, &sender)?;
        let player = sender.get_name();
        let mut sheet = sheet_of(&player);
        match args.get_value("field") {
            Arg::Simple(field) => {
                let value = arg_string(&args, "value");
                match field.as_str() {
                    "name" => sheet.name = value,
                    "job" => sheet.job = value,
                    "description" => sheet.description = value,
                    _ => {
                        return Err(CommandError::CommandFailed(i18n::msg_sender(
                            "error.unknown_field",
                            &sender,
                            &[],
                        )))
                    }
                }
                set_sheet(&player, sheet);
                let _ = save_sheets();
                sender.send_message(i18n::msg_sender("sheet.updated", &sender, &[]));
                Ok(0)
            }
            _ => Err(CommandError::CommandFailed(i18n::msg_sender(
                "error.invalid_field",
                &sender,
                &[],
            ))),
        }
    }
}

struct SheetShowHandler;

impl CommandHandler for SheetShowHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        require_feature(config::FEATURE_SHEETS, &sender)?;
        let target = match args.get_value("player") {
            Arg::Simple(name) => name,
            _ => sender.get_name(),
        };
        let sheet = sheet_of(&target);
        let locale = i18n::locale_of_sender(&sender);
        let not_set = i18n::tr("sheet.not_set", locale, &[]);
        let name = if sheet.name.is_empty() {
            not_set.clone()
        } else {
            sheet.name.clone()
        };
        let job = if sheet.job.is_empty() {
            not_set.clone()
        } else {
            sheet.job.clone()
        };
        let description = if sheet.description.is_empty() {
            not_set
        } else {
            sheet.description.clone()
        };
        let title = i18n::tr("sheet.title", locale, &[&target]);
        let name_line = i18n::tr("sheet.name", locale, &[&name]);
        let job_line = i18n::tr("sheet.job", locale, &[&job]);
        let desc_line = i18n::tr("sheet.description", locale, &[&description]);
        let text = format!("{title}\n{name_line}\n{job_line}\n{desc_line}");
        sender.send_message(TextComponent::from_legacy_string(&text));
        Ok(0)
    }
}

struct JobHandler;

impl CommandHandler for JobHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        require_feature(config::FEATURE_JOB, &sender)?;
        let Some(player) = sender.as_player() else {
            return Err(CommandError::CommandFailed(i18n::msg_sender(
                "error.player_only",
                &sender,
                &[],
            )));
        };
        let job = arg_string(&args, "id");
        let Some(outfit_file) = skins::outfit_file(&job) else {
            let known = skins::JOBS
                .iter()
                .map(|(m, _)| *m)
                .collect::<Vec<_>>()
                .join(", ");
            return Err(CommandError::CommandFailed(i18n::msg_sender(
                "error.unknown_job",
                &sender,
                &[&known],
            )));
        };

        let (data_folder, outfit_png) = with_state(|s| {
            (
                s.data_folder.clone(),
                std::fs::read(format!("{}/{}", s.data_folder, outfit_file)),
            )
        });
        let _outfit_png: Vec<u8> = outfit_png.map_err(|e| {
            let err = e.to_string();
            CommandError::CommandFailed(i18n::msg_sender(
                "error.outfit_not_found",
                &sender,
                &[&job, &err],
            ))
        })?;

        let Some(skin) = player.get_skin() else {
            return Err(CommandError::CommandFailed(i18n::msg_sender(
                "error.skin_not_found",
                &sender,
                &[],
            )));
        };
        let _ = data_folder;
        let skin_url = skins::extract_skin_url(&skin).map_err(|e| {
            CommandError::CommandFailed(i18n::msg_sender("error.skin_read", &sender, &[&e]))
        })?;
        // Downloading the player's PNG and uploading to mineskin requires
        // an HTTP client, not exposed by the plugin API. The composite must
        // be pre-generated offline: see skins/gen_skins.py.
        let _ = skin_url;
        Err(CommandError::CommandFailed(i18n::msg_sender(
            "error.outfit_requires_composite",
            &sender,
            &[],
        )))
    }
}

struct RpModeHandler;

impl CommandHandler for RpModeHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        require_feature(config::FEATURE_RP_COMMANDS, &sender)?;
        let player = sender.get_name();
        let mut sheet = sheet_of(&player);
        let enable = match args.get_value("state") {
            Arg::Bool(true) => true,
            Arg::Bool(false) => false,
            _ => !sheet.rp_mode,
        };
        sheet.rp_mode = enable;
        set_sheet(&player, sheet);
        let _ = save_sheets();
        let key = if enable {
            "rp_mode.enabled"
        } else {
            "rp_mode.disabled"
        };
        sender.send_message(i18n::msg_sender(key, &sender, &[]));
        Ok(0)
    }
}

// --- Configurable books ---

struct BookHandler;

impl CommandHandler for BookHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        require_feature(config::FEATURE_BOOKS, &sender)?;
        let Some(player) = sender.as_player() else {
            return Err(CommandError::CommandFailed(i18n::msg_sender(
                "error.player_only",
                &sender,
                &[],
            )));
        };
        let id = arg_string(&args, "id");
        let book = with_state(|s| s.books.get(&id).cloned());
        let Some(book) = book else {
            let known = with_state(|s| books::list_ids(&s.books));
            let key = if known.is_empty() {
                "error.no_books"
            } else {
                "error.book_not_found"
            };
            let args: Vec<&str> = if known.is_empty() {
                vec![]
            } else {
                vec![&id, &known]
            };
            return Err(CommandError::CommandFailed(i18n::msg_sender(
                key, &sender, &args,
            )));
        };

        let stack = ItemStack::new("minecraft:written_book", 1);
        stack
            .set_component(
                DataComponent::WrittenBookContent,
                books::written_book_content(&book),
            )
            .await;
        let title = TextComponent::from_legacy_string(&book.title);
        stack.set_custom_name(Some(title)).await;

        let inventory = player.get_inventory().as_inventory();
        let size = inventory.get_size();
        let mut placed = false;
        for slot in 0..size {
            if inventory.get_item(slot).is_none() {
                inventory.set_item(slot, Some(stack)).await;
                placed = true;
                break;
            }
        }
        if !placed {
            return Err(CommandError::CommandFailed(i18n::msg_sender(
                "error.inventory_full",
                &sender,
                &[],
            )));
        }
        sender.send_message(i18n::msg_sender("book.received", &sender, &[&book.title]));
        Ok(0)
    }
}

struct BookListHandler;

impl CommandHandler for BookListHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        _args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        require_feature(config::FEATURE_BOOKS, &sender)?;
        let known = with_state(|s| books::list_ids(&s.books));
        let key = if known.is_empty() {
            "book.list_empty"
        } else {
            "book.list"
        };
        let args: Vec<&str> = if known.is_empty() {
            vec![]
        } else {
            vec![&known]
        };
        sender.send_message(i18n::msg_sender(key, &sender, &args));
        Ok(0)
    }
}

struct BookReloadHandler;

impl CommandHandler for BookReloadHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        _args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        require_feature(config::FEATURE_BOOKS, &sender)?;
        let data_folder = with_state(|s| s.data_folder.clone());
        let loaded = books::load_books(&data_folder);
        let count = loaded.len();
        with_state(|s| s.books = loaded);
        let count_str = count.to_string();
        sender.send_message(i18n::msg_sender("book.reloaded", &sender, &[&count_str]));
        Ok(count as i32)
    }
}

// --- RP chat: formats messages from players in RP mode ---

struct ChatHandler;

impl EventHandler<PlayerChatEvent> for ChatHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerChatEvent>) {
        if !feature_active(config::FEATURE_CHAT_RP) {
            return;
        }
        let Ok(mut data) = event.get() else { return };
        let player_name = data.player.get_name();
        let sheet = sheet_of(&player_name);
        if !sheet.rp_mode {
            return;
        }
        let display = rp_display_name(&player_name);
        for recipient in &data.recipients {
            let component =
                i18n::msg_player("chat.rp_format", recipient, &[&display, &data.message]);
            recipient.send_system_message(component, false);
        }
        data.message = String::new();
        let _ = event.set(data);
    }
}

// --- /rpumpkin root command: runtime feature configuration ---

struct RpumpkinFeatureListHandler;

impl CommandHandler for RpumpkinFeatureListHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        _args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        let locale = i18n::locale_of_sender(&sender);
        let header = i18n::tr("rpumpkin.feature.list_header", locale, &[]);
        let mut lines = vec![header];
        for (id, description, _) in config::FEATURES {
            let enabled = feature_active(id);
            let state_key = if enabled {
                "rpumpkin.feature.enabled"
            } else {
                "rpumpkin.feature.disabled"
            };
            let state = i18n::tr(state_key, locale, &[]);
            lines.push(i18n::tr(
                "rpumpkin.feature.entry",
                locale,
                &[id, &state, description],
            ));
        }
        sender.send_message(TextComponent::from_legacy_string(&lines.join("\n")));
        Ok(config::FEATURES.len() as i32)
    }
}

struct RpumpkinFeatureSetHandler;

impl CommandHandler for RpumpkinFeatureSetHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        let name = arg_string(&args, "feature");
        let enabled = match args.get_value("state") {
            Arg::Bool(b) => b,
            _ => {
                return Err(CommandError::CommandFailed(i18n::msg_sender(
                    "usage.rpumpkin_feature_set",
                    &sender,
                    &[],
                )))
            }
        };
        let data_folder = with_state(|s| s.data_folder.clone());
        let result = with_state(|s| s.plugin_config.set_feature(&data_folder, &name, enabled));
        match result {
            Ok(()) => {
                let key = if enabled {
                    "rpumpkin.feature.set_enabled"
                } else {
                    "rpumpkin.feature.set_disabled"
                };
                sender.send_message(i18n::msg_sender(key, &sender, &[&name]));
                Ok(1)
            }
            Err(e) => Err(CommandError::CommandFailed(i18n::msg_sender(
                "error.feature_set_failed",
                &sender,
                &[&name, &e],
            ))),
        }
    }
}

struct RpumpkinReloadHandler;

impl CommandHandler for RpumpkinReloadHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        _args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        let data_folder = with_state(|s| s.data_folder.clone());
        let new_config = config::Config::load(&data_folder);
        with_state(|s| s.plugin_config = new_config);
        sender.send_message(i18n::msg_sender("rpumpkin.reloaded", &sender, &[]));
        Ok(1)
    }
}

/// Builds the `/rpumpkin` root command.
fn rpumpkin_command() -> Command {
    Command::new(&["rpumpkin".to_string()], "Manage rpumpkin configuration")
        .then(
            CommandNode::literal("feature").then(
                CommandNode::literal("list")
                    .execute(RpumpkinFeatureListHandler)
                    .then(
                        CommandNode::literal("set").then(
                            CommandNode::argument(
                                "feature",
                                &ArgumentType::String(StringType::SingleWord),
                            )
                            .then(
                                CommandNode::argument("state", &ArgumentType::Bool)
                                    .execute(RpumpkinFeatureSetHandler),
                            ),
                        ),
                    ),
            ),
        )
        .then(CommandNode::literal("reload").execute(RpumpkinReloadHandler))
        .execute(RpumpkinFeatureListHandler)
}

// --- Plugin ---

struct RPumpkin;

impl Plugin for RPumpkin {
    fn new() -> Self {
        RPumpkin
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "rpumpkin".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            authors: vec!["damienmillet".into()],
            description: "Unified RolePlay features for Pumpkin servers".into(),
            dependencies: vec![],
            permissions: vec![FS_READ_DATA.into(), FS_WRITE_DATA.into()],
        }
    }

    async fn on_load(&self, context: Context) -> pumpkin_plugin_api::Result<()> {
        i18n::load();

        let data_folder = context.get_data_folder();
        let plugin_config = config::Config::load(&data_folder);
        let loaded_books = books::load_books(&data_folder);
        let loaded_aliases = aliases::load_aliases(&data_folder);
        let sightline_path = format!("{}/sightline.json", data_folder);
        let falling_blocks_path = format!("{}/falling_blocks.json", data_folder);
        let growth_delay_path = format!("{}/growth_delay.json", data_folder);
        let growth_delay_data_path = format!("{}/growth_delay_data.json", data_folder);
        let autoplant_path = format!("{}/autoplant.json", data_folder);
        let wakeup_path = format!("{}/wakeup.json", data_folder);
        let wakeup_data_path = format!("{}/wakeup_data.json", data_folder);
        let storm_path = format!("{}/storm.json", data_folder);
        let storm_data_path = format!("{}/storm_data.json", data_folder);

        let sightline_settings = sightline::Settings::load(&sightline_path);
        let falling_settings = falling_blocks::Settings::load(&falling_blocks_path);
        let growth_settings = growth_delay::Settings::load(&growth_delay_path);
        let plantings = growth_delay::load_plantings(&growth_delay_data_path);
        growth_delay::warn_unknown_blocks(&growth_settings);
        let autoplant_settings = autoplant::Settings::load(&autoplant_path);
        let wakeup_settings = wakeup::Settings::load(&wakeup_path);
        let wakeup_last_day = wakeup::load_last_day(&wakeup_data_path);
        let storm_settings = storm::Settings::load(&storm_path);
        let storm_targets = storm::load_targets(&storm_data_path);

        with_state(|s| {
            s.data_folder = data_folder;
            s.plugin_config = plugin_config;
            s.books = loaded_books;
            s.aliases = loaded_aliases;
            s.sightline = sightline_settings;
            s.falling_blocks = falling_settings;
            s.growth_delay = growth_settings;
            s.plantings = plantings;
            s.autoplant = autoplant_settings;
            s.wakeup = wakeup_settings;
            s.wakeup_last_day = wakeup_last_day;
            s.storm = storm_settings;
            s.storm_targets = storm_targets;
        });
        load_sheets();

        // --- /rpumpkin root command (always registered) ---
        context.register_permission(&Permission {
            node: "rpumpkin:command.rpumpkin".into(),
            description: "Manage rpumpkin configuration (/rpumpkin)".into(),
            default: PermissionDefault::Op(PermissionLevel::Four),
            children: vec![],
        })?;
        context
            .register_command(rpumpkin_command(), "rpumpkin:command.rpumpkin".to_string())
            .await;

        // --- Chat handler (always registered, checks config at runtime) ---
        context.register_event_handler(ChatHandler, EventPriority::Normal, true);

        // --- Sheets ---
        context.register_permission(&Permission {
            node: "rpumpkin:command.sheet".into(),
            description: "Manage your RP character sheet".into(),
            default: PermissionDefault::Allow,
            children: vec![],
        })?;
        let sheet_cmd = Command::new(&["sheet".to_string()], "Manage your RP character sheet")
            .then(
                CommandNode::literal("set").then(
                    CommandNode::argument("field", &ArgumentType::String(StringType::SingleWord))
                        .then(
                            CommandNode::argument(
                                "value",
                                &ArgumentType::String(StringType::Greedy),
                            )
                            .execute(SheetSetHandler),
                        ),
                ),
            )
            .then(
                CommandNode::argument("player", &ArgumentType::String(StringType::SingleWord))
                    .execute(SheetShowHandler),
            )
            .execute(SheetShowHandler);
        context
            .register_command(sheet_cmd, "rpumpkin:command.sheet".to_string())
            .await;

        // --- RP commands ---
        context.register_permission(&Permission {
            node: "rpumpkin:command.rp".into(),
            description: "RolePlay commands (roll, me, do, hrp)".into(),
            default: PermissionDefault::Allow,
            children: vec![],
        })?;
        let roll = Command::new(&["roll".to_string()], "Roll a die").then(
            CommandNode::argument("faces", &ArgumentType::Integer((Some(2), Some(1000))))
                .execute(RollHandler),
        );
        context
            .register_command(roll, "rpumpkin:command.rp".to_string())
            .await;
        let me = Command::new(&["me".to_string()], "Describe an RP action").then(
            CommandNode::argument("action", &ArgumentType::String(StringType::Greedy))
                .execute(MeHandler),
        );
        context
            .register_command(me, "rpumpkin:command.rp".to_string())
            .await;
        let do_cmd = Command::new(&["do".to_string()], "Describe an RP event").then(
            CommandNode::argument("action", &ArgumentType::String(StringType::Greedy))
                .execute(DoHandler),
        );
        context
            .register_command(do_cmd, "rpumpkin:command.rp".to_string())
            .await;
        let hrp = Command::new(&["hrp".to_string()], "Out-of-character message").then(
            CommandNode::argument("message", &ArgumentType::String(StringType::Greedy))
                .execute(HrpHandler),
        );
        context
            .register_command(hrp, "rpumpkin:command.rp".to_string())
            .await;
        let rp = Command::new(&["rp".to_string()], "Toggle RP mode")
            .then(CommandNode::argument("state", &ArgumentType::Bool).execute(RpModeHandler));
        context
            .register_command(rp, "rpumpkin:command.rp".to_string())
            .await;

        // --- Job ---
        context.register_permission(&Permission {
            node: "rpumpkin:command.job".into(),
            description: "Choose your job outfit".into(),
            default: PermissionDefault::Allow,
            children: vec![],
        })?;
        let job_cmd = Command::new(
            &["job".to_string()],
            "Choose your job outfit (head preserved)",
        )
        .then(
            CommandNode::argument("id", &ArgumentType::String(StringType::SingleWord))
                .execute(JobHandler),
        );
        context
            .register_command(job_cmd, "rpumpkin:command.job".to_string())
            .await;

        // --- Books ---
        context.register_permission(&Permission {
            node: "rpumpkin:command.book".into(),
            description: "Receive a server-configurable book".into(),
            default: PermissionDefault::Allow,
            children: vec![],
        })?;
        let book_cmd = Command::new(&["book".to_string()], "Receive a server book")
            .then(
                CommandNode::argument("id", &ArgumentType::String(StringType::SingleWord))
                    .execute(BookHandler),
            )
            .then(CommandNode::literal("reload").execute(BookReloadHandler))
            .execute(BookListHandler);
        context
            .register_command(book_cmd, "rpumpkin:command.book".to_string())
            .await;

        // --- Sightline ---
        context.register_permission(&Permission {
            node: "rpumpkin:command.sightline".into(),
            description: "Manage nametag visibility (/sightline)".into(),
            default: PermissionDefault::Op(PermissionLevel::Four),
            children: vec![],
        })?;
        context.register_event_handler(sightline::TickHandler, EventPriority::Normal, true);
        context.register_event_handler(sightline::LeaveHandler, EventPriority::Normal, true);
        let sightline_cmd = Command::new(
            &["sightline".to_string()],
            "Manage nametag visibility (line of sight)",
        )
        .then(
            CommandNode::literal("toggle").then(
                CommandNode::argument("players", &ArgumentType::Players)
                    .execute(sightline::ToggleHandler),
            ),
        )
        .then(sightline::list_command("exclude"))
        .then(sightline::list_command("include"))
        .then(sightline::set_command())
        .then(CommandNode::literal("get").execute(sightline::GetHandler))
        .then(CommandNode::literal("reload").execute(sightline::ReloadHandler));
        context
            .register_command(sightline_cmd, "rpumpkin:command.sightline".to_string())
            .await;

        // --- Aliases ---
        context.register_permission(&Permission {
            node: "rpumpkin:command.alias".into(),
            description: "Use command aliases".into(),
            default: PermissionDefault::Allow,
            children: vec![],
        })?;
        context.register_permission(&Permission {
            node: "rpumpkin:command.alias.admin".into(),
            description: "Manage command aliases (/alias)".into(),
            default: PermissionDefault::Op(PermissionLevel::Four),
            children: vec![],
        })?;
        let alias_list = with_state(|s| s.aliases.clone());
        for (name, target) in &alias_list {
            context
                .register_command(
                    aliases::alias_command(name, target),
                    "rpumpkin:command.alias".to_string(),
                )
                .await;
        }
        context
            .register_command(
                aliases::admin_command(),
                "rpumpkin:command.alias.admin".to_string(),
            )
            .await;

        // --- Falling blocks ---
        context.register_permission(&Permission {
            node: "rpumpkin:command.fallingblocks".into(),
            description: "Manage experimental falling block physics (/fallingblocks)".into(),
            default: PermissionDefault::Op(PermissionLevel::Four),
            children: vec![],
        })?;
        context.register_event_handler(falling_blocks::PlaceHandler, EventPriority::Normal, true);
        context.register_event_handler(falling_blocks::PhysicsHandler, EventPriority::Normal, true);
        context.register_event_handler(falling_blocks::TickHandler, EventPriority::Normal, true);
        context
            .register_command(
                falling_blocks::admin_command(),
                "rpumpkin:command.fallingblocks".to_string(),
            )
            .await;

        // --- Growth delay ---
        context.register_permission(&Permission {
            node: "rpumpkin:command.growthdelay".into(),
            description: "Manage plant growth delays (/growthdelay)".into(),
            default: PermissionDefault::Op(PermissionLevel::Four),
            children: vec![],
        })?;
        context.register_event_handler(growth_delay::PlaceHandler, EventPriority::Normal, true);
        context.register_event_handler(growth_delay::BreakHandler, EventPriority::Normal, true);
        context.register_event_handler(growth_delay::GrowHandler, EventPriority::Normal, true);
        context.register_event_handler(growth_delay::FertilizeHandler, EventPriority::Normal, true);
        context.register_event_handler(
            growth_delay::StructureGrowHandler,
            EventPriority::Normal,
            true,
        );
        context
            .register_command(
                growth_delay::admin_command(),
                "rpumpkin:command.growthdelay".to_string(),
            )
            .await;

        // --- Autoplant ---
        context.register_permission(&Permission {
            node: "rpumpkin:command.autoplant".into(),
            description: "Manage automatic planting of dropped seeds (/autoplant)".into(),
            default: PermissionDefault::Op(PermissionLevel::Four),
            children: vec![],
        })?;
        context.register_event_handler(autoplant::TickHandler, EventPriority::Normal, true);
        context
            .register_command(
                autoplant::admin_command(),
                "rpumpkin:command.autoplant".to_string(),
            )
            .await;

        // --- Wakeup ---
        context.register_permission(&Permission {
            node: "rpumpkin:command.wakeup".into(),
            description: "Manage the wake-up effect (/wakeup)".into(),
            default: PermissionDefault::Op(PermissionLevel::Four),
            children: vec![],
        })?;
        context.register_event_handler(wakeup::JoinHandler, EventPriority::Normal, false);
        context.register_event_handler(wakeup::SprintHandler, EventPriority::Normal, true);
        context.register_event_handler(wakeup::LeaveHandler, EventPriority::Normal, false);
        context
            .register_command(
                wakeup::admin_command(),
                "rpumpkin:command.wakeup".to_string(),
            )
            .await;

        // --- Storm ---
        context.register_permission(&Permission {
            node: "rpumpkin:command.storm".into(),
            description: "Manage Zeus storm RP sanctions (/storm)".into(),
            default: PermissionDefault::Op(PermissionLevel::Four),
            children: vec![],
        })?;
        context.register_event_handler(storm::TickHandler, EventPriority::Normal, true);
        context.register_event_handler(storm::JoinHandler, EventPriority::Normal, true);
        context.register_event_handler(storm::LeaveHandler, EventPriority::Normal, true);
        context
            .register_command(storm::admin_command(), "rpumpkin:command.storm".to_string())
            .await;

        Ok(())
    }

    async fn on_unload(&self, context: Context) -> pumpkin_plugin_api::Result<()> {
        save_sheets()?;
        growth_delay::save_current_plantings()?;
        storm::save_current_targets()?;
        for player in context.get_server().get_all_players() {
            if let Some(java) = player.as_java() {
                java.reset_scoreboard();
            }
        }
        wakeup::cleanup_all(&context.get_server());
        Ok(())
    }
}

register_plugin!(RPumpkin);
