//! Internationalization module using the native Pumpkin `i18n` host API.
//!
//! Translations are embedded as JSON files (`lang/en.json`, `lang/fr.json`)
//! and registered on the host at plugin startup via `i18n::load_translations`.
//! Messages are retrieved per-locale with `i18n::translate` and formatted
//! with `%s` placeholder substitution, preserving legacy color codes.

use pumpkin_plugin_api::command::CommandSender;
use pumpkin_plugin_api::common::Locale;
use pumpkin_plugin_api::i18n;
use pumpkin_plugin_api::player::Player;
use pumpkin_plugin_api::text::TextComponent;

/// Translation namespace used for all plugin keys.
pub const NAMESPACE: &str = "rpumpkin";

/// Embedded English translations.
const EN_JSON: &str = include_str!("../lang/en.json");
/// Embedded French translations.
const FR_JSON: &str = include_str!("../lang/fr.json");

/// Registers all embedded translations on the host.
///
/// Call once during `on_load`, before any message is sent.
pub fn load() {
    i18n::load_translations(NAMESPACE, EN_JSON, Locale::EnUs);
    i18n::load_translations(NAMESPACE, FR_JSON, Locale::FrFr);
    i18n::load_translations(NAMESPACE, FR_JSON, Locale::FrCa);
}

/// Maps a Minecraft locale string (e.g. `"en_us"`, `"fr_fr"`) to a `Locale`.
///
/// Falls back to `Locale::EnUs` for unknown locales.
pub fn locale_from_str(raw: &str) -> Locale {
    let normalized = raw.to_lowercase().replace('_', "-");
    match normalized.as_str() {
        "fr-fr" => Locale::FrFr,
        "fr-ca" => Locale::FrCa,
        "en-gb" => Locale::EnGb,
        "en-au" => Locale::EnAu,
        "en-ca" => Locale::EnCa,
        "en-nz" => Locale::EnNz,
        _ => Locale::EnUs,
    }
}

/// Returns the locale for a command sender (player locale, or English for console).
pub fn locale_of_sender(sender: &CommandSender) -> Locale {
    match sender.as_player() {
        Some(player) => locale_from_str(&player.get_locale()),
        None => Locale::EnUs,
    }
}

/// Substitutes `%s` placeholders in `template` with `args`, in order.
pub fn substitute(template: &str, args: &[&str]) -> String {
    if args.is_empty() {
        return template.to_string();
    }
    let mut result = template.to_string();
    for arg in args {
        result = result.replacen("%s", arg, 1);
    }
    result
}

/// Returns the translated, formatted string for `key` in `locale`.
///
/// The `rpumpkin:` namespace prefix is added automatically.
pub fn tr(key: &str, locale: Locale, args: &[&str]) -> String {
    let full_key = format!("{NAMESPACE}:{key}");
    let template = i18n::translate(&full_key, locale);
    substitute(&template, args)
}

/// Returns the translated, formatted string for a command sender.
pub fn tr_sender(key: &str, sender: &CommandSender, args: &[&str]) -> String {
    tr(key, locale_of_sender(sender), args)
}

/// Returns the translated, formatted string for a player.
pub fn tr_player(key: &str, player: &Player, args: &[&str]) -> String {
    tr(key, locale_from_str(&player.get_locale()), args)
}

/// Builds a legacy-formatted `TextComponent` from a translated string.
pub fn msg(key: &str, locale: Locale, args: &[&str]) -> TextComponent {
    TextComponent::from_legacy_string(&tr(key, locale, args))
}

/// Builds a `TextComponent` for a command sender.
pub fn msg_sender(key: &str, sender: &CommandSender, args: &[&str]) -> TextComponent {
    msg(key, locale_of_sender(sender), args)
}

/// Builds a `TextComponent` for a player.
pub fn msg_player(key: &str, player: &Player, args: &[&str]) -> TextComponent {
    msg(key, locale_from_str(&player.get_locale()), args)
}
