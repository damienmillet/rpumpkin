//! Plugin feature configuration.
//!
//! Each feature can be enabled or disabled via
//! `plugins/data/rpumpkin/config.json`. If the file is absent, it is
//! created with default values.

use std::collections::BTreeMap;

/// Configurable feature identifiers.
pub const FEATURE_SHEETS: &str = "sheets";
pub const FEATURE_CHAT_RP: &str = "chat_rp";
pub const FEATURE_RP_COMMANDS: &str = "rp_commands";
pub const FEATURE_JOB: &str = "job";
pub const FEATURE_BOOKS: &str = "books";
pub const FEATURE_SIGHTLINE: &str = "sightline";
pub const FEATURE_ALIASES: &str = "alias";

/// Legacy French feature identifiers, accepted when loading existing configs.
const LEGACY_FEATURE_SHEETS: &str = "fiches";
const LEGACY_FEATURE_RP_COMMANDS: &str = "commandes_rp";
const LEGACY_FEATURE_METIER: &str = "metier";
const LEGACY_FEATURE_BOOKS: &str = "livres";

/// Maps a legacy French feature id to its English equivalent.
fn normalize_feature_id(id: &str) -> &str {
    match id {
        LEGACY_FEATURE_SHEETS => FEATURE_SHEETS,
        LEGACY_FEATURE_RP_COMMANDS => FEATURE_RP_COMMANDS,
        LEGACY_FEATURE_METIER => FEATURE_JOB,
        LEGACY_FEATURE_BOOKS => FEATURE_BOOKS,
        other => other,
    }
}

/// Default values: (id, description, enabled).
pub const FEATURES: &[(&str, &str, bool)] = &[
    (FEATURE_SHEETS, "Persistent character sheets (/sheet)", true),
    (
        FEATURE_CHAT_RP,
        "RP chat formatting ([RP] Name: message)",
        true,
    ),
    (
        FEATURE_RP_COMMANDS,
        "RolePlay commands (/roll, /me, /do, /hrp, /rp)",
        true,
    ),
    (FEATURE_JOB, "Job outfits (/job)", true),
    (
        FEATURE_BOOKS,
        "Server-side configurable books (/book)",
        true,
    ),
    (
        FEATURE_SIGHTLINE,
        "Nametags visible only with line of sight (/sightline)",
        true,
    ),
    (
        FEATURE_ALIASES,
        "Configurable command aliases (/alias, aliases.json)",
        true,
    ),
];

/// Configuration loaded from `config.json`.
#[derive(Default, Clone)]
pub struct Config {
    /// Enable flag keyed by feature identifier.
    pub features: BTreeMap<String, bool>,
}

impl Config {
    /// Loads configuration from `<data_folder>/config.json`.
    /// Creates the file with default values if absent or invalid.
    ///
    /// Accepts both the current `"features"` key and the legacy
    /// `"fonctionnalites"` key, and maps legacy French feature ids
    /// to their English equivalents.
    pub fn load(data_folder: &str) -> Config {
        let mut config = Config::default();
        for (id, _, enabled) in FEATURES {
            config.features.insert((*id).to_string(), *enabled);
        }
        let path = format!("{}/config.json", data_folder);
        if data_folder.is_empty() {
            return config;
        }
        if let Ok(content) = std::fs::read_to_string(&path) {
            if let Ok(serde_json::Value::Object(map)) = serde_json::from_str(&content) {
                if let Some(serde_json::Value::Object(features)) =
                    map.get("features").or_else(|| map.get("fonctionnalites"))
                {
                    for (id, value) in features {
                        if let Some(enabled) = value.as_bool() {
                            config
                                .features
                                .insert(normalize_feature_id(id).to_string(), enabled);
                        }
                    }
                }
            }
        } else {
            let _ = std::fs::write(&path, config.to_json());
        }
        config
    }

    /// Returns whether a feature is enabled.
    pub fn enabled(&self, feature: &str) -> bool {
        self.features.get(feature).copied().unwrap_or(true)
    }

    /// Serializes the current configuration to readable JSON.
    pub fn to_json(&self) -> String {
        let mut features = serde_json::Map::new();
        for (id, _, _) in FEATURES {
            let enabled = self.enabled(id);
            features.insert((*id).to_string(), enabled.into());
        }
        let mut root = serde_json::Map::new();
        root.insert("features".into(), serde_json::Value::Object(features));
        serde_json::Value::Object(root).to_string()
    }
}
