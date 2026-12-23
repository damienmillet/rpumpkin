//! Job outfits: applies a composite skin (player head preserved,
//! body replaced by the job outfit).
//!
//! Since the Minecraft skin is a single 64x64 texture, the outfit is an
//! embedded PNG whose head area is transparent. The final composite copies
//! the head area (base + overlay) from the player's skin onto the outfit.
//!
//! API constraint: the plugin API does not expose an HTTP client, so
//! mineskin.org upload (signed value + signature) cannot be done from
//! the plugin. Two modes:
//! - `Pre-generated outfit`: composites are pre-generated offline
//!   (see `skins/gen_skins.py`) and the plugin reads the PNG from its
//!   data folder;
//! - TODO future: mineskin upload when the plugin API exposes HTTP.

use image::{GenericImageView, ImageBuffer, Rgba};
use pumpkin_plugin_api::player::PlayerSkin;

/// Texture zones corresponding to the head (base + overlay/hat).
const HEAD_ZONES: [(u32, u32, u32, u32); 2] = [(0, 0, 32, 16), (32, 0, 32, 16)];

/// Available jobs: (id, outfit file in the data folder).
pub const JOBS: &[(&str, &str)] = &[
    ("fermier", "tenues/metier_fermier.png"),
    ("mineur", "tenues/metier_mineur.png"),
];

pub fn job_exists(id: &str) -> bool {
    JOBS.iter().any(|(m, _)| *m == id)
}

/// Returns the outfit file for a job, if known.
pub fn outfit_file(id: &str) -> Option<&'static str> {
    JOBS.iter().find(|(m, _)| *m == id).map(|(_, file)| *file)
}

/// Copies the head zone from the player's PNG onto the outfit PNG.
/// The outfit must have a transparent head area.
pub fn merge_head_onto(player: &[u8], outfit: &[u8]) -> Result<Vec<u8>, String> {
    let p = image::load_from_memory(player).map_err(|e| e.to_string())?;
    let o = image::load_from_memory(outfit).map_err(|e| e.to_string())?;
    if p.dimensions() != (64, 64) || o.dimensions() != (64, 64) {
        return Err("expected 64x64 textures".into());
    }
    let (p, o) = (p.to_rgba8(), o.to_rgba8());
    let mut merged: ImageBuffer<Rgba<u8>, Vec<u8>> = o.clone();
    for (x0, y0, w, h) in HEAD_ZONES {
        for dy in 0..h {
            for dx in 0..w {
                let px = p.get_pixel(x0 + dx, y0 + dy);
                merged.put_pixel(x0 + dx, y0 + dy, *px);
            }
        }
    }
    let mut out = std::io::Cursor::new(Vec::new());
    merged
        .write_to(&mut out, image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    Ok(out.into_inner())
}

/// Extracts the skin URL from the `value` property of a `PlayerSkin`
/// (base64 JSON `{"textures":{"SKIN":{"url":"https://..."}}}`).
pub fn extract_skin_url(skin: &PlayerSkin) -> Result<String, String> {
    use base64::Engine as _;
    let decoded = base64::engine::general_purpose::STANDARD
        .decode(&skin.value)
        .map_err(|e| e.to_string())?;
    let json: serde_json::Value = serde_json::from_slice(&decoded).map_err(|e| e.to_string())?;
    json.pointer("/textures/SKIN/url")
        .and_then(serde_json::Value::as_str)
        .map(String::from)
        .ok_or_else(|| "Skin URL not found".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn head_zones_are_the_expected_layout() {
        assert_eq!(HEAD_ZONES[0], (0, 0, 32, 16));
        assert_eq!(HEAD_ZONES[1], (32, 0, 32, 16));
    }

    #[test]
    fn jobs_are_known() {
        assert!(job_exists("fermier"));
        assert!(job_exists("mineur"));
        assert!(!job_exists("forgeron"));
        assert_eq!(outfit_file("fermier"), Some("tenues/metier_fermier.png"));
    }

    #[test]
    fn extracts_skin_url_from_base64_value() {
        let payload = br#"{"textures":{"SKIN":{"url":"https://textures.minecraft.net/abc"}}}"#;
        use base64::Engine as _;
        let value = base64::engine::general_purpose::STANDARD.encode(payload);
        let skin = PlayerSkin {
            value: value.into(),
            signature: None,
        };
        assert_eq!(
            extract_skin_url(&skin).unwrap(),
            "https://textures.minecraft.net/abc"
        );
    }
}
