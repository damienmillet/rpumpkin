//! "alias" feature: Linux-style command aliases, stored in a
//! server-side configuration file.
//!
//! Aliases are defined in `<data_folder>/aliases.json`:
//!
//! ```json
//! {
//!   "aliases": {
//!     "hello": "me waves at everyone",
//!     "home": "tp @s 0 64 0"
//!   }
//! }
//! ```
//!
//! Each key becomes an in-game `/<key>` command: arguments passed after
//! the alias are appended to the target command, which is executed via
//! the server dispatcher with the original sender (the target command's
//! permissions apply normally, no privilege escalation). Management is
//! done in-game via `/alias` (admin): `add`, `remove`, `list`, `reload`.
//!
//! Alias commands are registered at plugin load: an alias added to the
//! file becomes a usable command on next server restart, while the
//! target of an existing alias is re-read on every execution (so it is
//! updated immediately by `reload` or `add`).

use std::cell::Cell;
use std::collections::BTreeMap;

use pumpkin_plugin_api::command::{
    ArgumentType, Command, CommandError, CommandNode, CommandSender, ConsumedArgs, StringType,
};
use pumpkin_plugin_api::commands::CommandHandler;
use pumpkin_plugin_api::server::CommandSender as ExecSender;
use pumpkin_plugin_api::text::TextComponent;
use pumpkin_plugin_api::Server;

use crate::config;
use crate::i18n;

/// Max alias nesting depth (loop protection).
const MAX_DEPTH: u32 = 16;

thread_local! {
    static DEPTH: Cell<u32> = const { Cell::new(0) };
}

/// Reserved names: the plugin's own commands, an alias cannot replace them.
pub const RESERVED: &[&str] = &[
    "sheet",
    "roll",
    "me",
    "do",
    "hrp",
    "rp",
    "job",
    "book",
    "sightline",
    "alias",
    "fallingblocks",
    "growthdelay",
    "autoplant",
    "rpumpkin",
];

/// Returns whether `name` is a valid alias name (command literal: no
/// leading slash, no whitespace, not reserved).
pub fn is_valid_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('/')
        && !name.chars().any(char::is_whitespace)
        && !RESERVED.contains(&name)
}

/// Loads aliases from `<data_folder>/aliases.json`. Creates the file with
/// an empty structure if absent. Accepts a direct root object
/// (`{"name": "command"}`) or wrapped in `"aliases"`. Invalid entries
/// (reserved/invalid name, empty command) are skipped.
pub fn load_aliases(data_folder: &str) -> BTreeMap<String, String> {
    let mut aliases = BTreeMap::new();
    if data_folder.is_empty() {
        return aliases;
    }
    let path = format!("{}/aliases.json", data_folder);
    let Ok(content) = std::fs::read_to_string(&path) else {
        let _ = std::fs::write(&path, to_json(&aliases));
        return aliases;
    };
    if let Ok(serde_json::Value::Object(map)) = serde_json::from_str(&content) {
        let entries = map
            .get("aliases")
            .and_then(serde_json::Value::as_object)
            .unwrap_or(&map);
        for (name, value) in entries {
            if let Some(command) = value.as_str() {
                insert_valid(&mut aliases, name, command);
            }
        }
    }
    aliases
}

/// Inserts a valid entry (name normalized to lowercase) into the map.
fn insert_valid(aliases: &mut BTreeMap<String, String>, name: &str, command: &str) {
    let name = name.to_ascii_lowercase();
    if is_valid_name(&name) && !command.trim().is_empty() {
        aliases.insert(name, command.trim().to_string());
    }
}

/// Serializes aliases to JSON (`{"aliases": {...}}`).
pub fn to_json(aliases: &BTreeMap<String, String>) -> String {
    let mut inner = serde_json::Map::new();
    for (name, command) in aliases {
        inner.insert(name.clone(), serde_json::Value::String(command.clone()));
    }
    let mut root = serde_json::Map::new();
    root.insert("aliases".into(), serde_json::Value::Object(inner));
    serde_json::Value::Object(root).to_string()
}

/// Persists aliases to `<data_folder>/aliases.json`.
pub fn save_aliases(data_folder: &str, aliases: &BTreeMap<String, String>) -> Result<(), String> {
    if data_folder.is_empty() {
        return Err("Data folder unavailable.".to_string());
    }
    let path = format!("{}/aliases.json", data_folder);
    std::fs::write(&path, to_json(aliases)).map_err(|e| e.to_string())
}

/// Executes `command` via the server dispatcher, as if the sender had
/// typed it themselves. Protects against recursive aliases.
pub async fn execute_as(
    sender: &CommandSender,
    server: &Server,
    command: &str,
) -> Result<(), CommandError> {
    let depth_check = DEPTH.with(|depth| {
        let current = depth.get();
        if current >= MAX_DEPTH {
            Err(CommandError::CommandFailed(i18n::msg_sender(
                "error.alias_too_deep",
                sender,
                &[],
            )))
        } else {
            depth.set(current + 1);
            Ok(())
        }
    });
    depth_check?;
    let exec_sender = match sender.as_player() {
        Some(player) => ExecSender::Player(player),
        None => ExecSender::Console,
    };
    server
        .execute_command(command.to_string(), exec_sender)
        .await;
    DEPTH.with(|depth| {
        let current = depth.get();
        depth.set(current - 1);
    });
    Ok(())
}

/// Builds the `/<name>` command for an alias, with a greedy `args`
/// argument appended to the target command.
pub fn alias_command(name: &str, target: &str) -> Command {
    let description = format!("Alias to /{target}");
    Command::new(&[name.to_string()], &description)
        .then(
            CommandNode::argument("args", &ArgumentType::String(StringType::Greedy)).execute(
                AliasHandler {
                    alias: name.to_string(),
                },
            ),
        )
        .execute(AliasHandler {
            alias: name.to_string(),
        })
}

/// Builds the admin `/alias` command (list, add, remove, reload).
pub fn admin_command() -> Command {
    Command::new(&["alias".to_string()], "Manage command aliases")
        .then(CommandNode::literal("list").execute(AliasListHandler))
        .then(
            CommandNode::literal("add").then(
                CommandNode::argument("name", &ArgumentType::String(StringType::SingleWord)).then(
                    CommandNode::argument("command", &ArgumentType::String(StringType::Greedy))
                        .execute(AliasAddHandler),
                ),
            ),
        )
        .then(
            CommandNode::literal("remove").then(
                CommandNode::argument("name", &ArgumentType::String(StringType::SingleWord))
                    .execute(AliasRemoveHandler),
            ),
        )
        .then(CommandNode::literal("reload").execute(AliasReloadHandler))
        .execute(AliasListHandler)
}

/// Handler for an alias command: `/<alias> <args...>`.
pub struct AliasHandler {
    /// Alias name (key in state).
    pub alias: String,
}

impl CommandHandler for AliasHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        crate::require_feature(config::FEATURE_ALIASES, &sender)?;
        let target = crate::with_state(|s| s.aliases.get(&self.alias).cloned());
        let Some(target) = target else {
            return Err(CommandError::CommandFailed(i18n::msg_sender(
                "error.alias_not_found",
                &sender,
                &[&self.alias],
            )));
        };
        let extra = crate::arg_string(&args, "args");
        let command = if extra.is_empty() {
            target
        } else {
            format!("{} {}", target, extra)
        };
        execute_as(&sender, &server, &command).await?;
        Ok(1)
    }
}

/// `/alias` and `/alias list`: lists aliases and their target command.
pub struct AliasListHandler;

impl CommandHandler for AliasListHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        _args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        crate::require_feature(config::FEATURE_ALIASES, &sender)?;
        let aliases = crate::with_state(|s| s.aliases.clone());
        if aliases.is_empty() {
            sender.send_message(i18n::msg_sender("alias.list_empty", &sender, &[]));
            return Ok(0);
        }
        let locale = i18n::locale_of_sender(&sender);
        let header = i18n::tr("alias.list_header", locale, &[]);
        let mut lines = vec![header];
        for (name, command) in &aliases {
            lines.push(i18n::tr("alias.entry", locale, &[name, command]));
        }
        sender.send_message(TextComponent::from_legacy_string(&lines.join("\n")));
        Ok(aliases.len() as i32)
    }
}

/// `/alias add <name> <command...>`: creates or replaces an alias, persisted.
pub struct AliasAddHandler;

impl CommandHandler for AliasAddHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        crate::require_feature(config::FEATURE_ALIASES, &sender)?;
        let raw_name = crate::arg_string(&args, "name");
        let name = raw_name.to_ascii_lowercase();
        if !is_valid_name(&name) {
            let reserved = RESERVED.join(", ");
            return Err(CommandError::CommandFailed(i18n::msg_sender(
                "error.alias_invalid_name",
                &sender,
                &[&raw_name, &reserved],
            )));
        }
        let command = crate::arg_string(&args, "command");
        let command = command.trim().to_string();
        if command.is_empty() {
            return Err(CommandError::CommandFailed(i18n::msg_sender(
                "usage.alias_add",
                &sender,
                &[],
            )));
        }
        let (existed, data_folder, snapshot) = crate::with_state(|s| {
            let existed = s.aliases.insert(name.clone(), command.clone()).is_some();
            (existed, s.data_folder.clone(), s.aliases.clone())
        });
        if let Err(e) = save_aliases(&data_folder, &snapshot) {
            return Err(CommandError::CommandFailed(i18n::msg_sender(
                "error.alias_save_failed",
                &sender,
                &[&e],
            )));
        }
        let key = if existed {
            "alias.updated"
        } else {
            "alias.added"
        };
        sender.send_message(i18n::msg_sender(key, &sender, &[&name, &command]));
        Ok(1)
    }
}

/// `/alias remove <name>`: deletes an alias, persisted.
pub struct AliasRemoveHandler;

impl CommandHandler for AliasRemoveHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        crate::require_feature(config::FEATURE_ALIASES, &sender)?;
        let name = crate::arg_string(&args, "name").to_ascii_lowercase();
        let (removed, data_folder, snapshot) = crate::with_state(|s| {
            let removed = s.aliases.remove(&name).is_some();
            (removed, s.data_folder.clone(), s.aliases.clone())
        });
        if !removed {
            return Err(CommandError::CommandFailed(i18n::msg_sender(
                "error.alias_not_found",
                &sender,
                &[&name],
            )));
        }
        if let Err(e) = save_aliases(&data_folder, &snapshot) {
            return Err(CommandError::CommandFailed(i18n::msg_sender(
                "error.alias_remove_save_failed",
                &sender,
                &[&e],
            )));
        }
        sender.send_message(i18n::msg_sender("alias.removed", &sender, &[&name, &name]));
        Ok(1)
    }
}

/// `/alias reload`: reloads `aliases.json` from disk.
pub struct AliasReloadHandler;

impl CommandHandler for AliasReloadHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        _args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        crate::require_feature(config::FEATURE_ALIASES, &sender)?;
        let data_folder = crate::with_state(|s| s.data_folder.clone());
        let loaded = load_aliases(&data_folder);
        let count = loaded.len();
        crate::with_state(|s| s.aliases = loaded);
        let count_str = count.to_string();
        sender.send_message(i18n::msg_sender("alias.reloaded", &sender, &[&count_str]));
        Ok(count as i32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_wrapped_and_bare() {
        let dir = std::env::temp_dir().join(format!("rpumpkin-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let df = dir.to_str().unwrap().to_string();

        std::fs::write(
            format!("{}/aliases.json", df),
            r#"{"aliases": {"Hello": "me waves", "home": "tp @s 0 64 0"}}"#,
        )
        .unwrap();
        let a = load_aliases(&df);
        assert_eq!(a.get("hello").unwrap(), "me waves");
        assert_eq!(a.get("home").unwrap(), "tp @s 0 64 0");

        std::fs::write(
            format!("{}/aliases.json", df),
            r#"{"roll": "me cheats", "bad name": "x", "/slash": "y", "empty": "  "}"#,
        )
        .unwrap();
        let a = load_aliases(&df);
        assert!(
            a.is_empty(),
            "reserved/invalid entries must be skipped: {a:?}"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_file_is_created() {
        let dir = std::env::temp_dir().join(format!("rpumpkin-test2-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let df = dir.to_str().unwrap().to_string();
        let a = load_aliases(&df);
        assert!(a.is_empty());
        let content = std::fs::read_to_string(format!("{}/aliases.json", df)).unwrap();
        assert_eq!(content, r#"{"aliases":{}}"#);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn roundtrip() {
        let mut a = BTreeMap::new();
        a.insert("hello".to_string(), "me waves".to_string());
        let json = to_json(&a);
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed["aliases"]["hello"], "me waves");
        assert!(is_valid_name("hello"));
        assert!(!is_valid_name("alias"));
        assert!(!is_valid_name("a b"));
        assert!(!is_valid_name("/x"));
    }
}
