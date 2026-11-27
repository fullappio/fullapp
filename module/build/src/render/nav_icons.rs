//! Named glyphs for the exact Material font shipped by the original and SDK.
//! All three font files have SHA256 d9865b67…aa62453. The named IconData
//! constants come from the matching local Flutter SDK, retaining style suffixes.
//! Provenance and full hashes: evidence/parity-20261111/material-icons.json.
pub fn glyph(name: &str) -> char {
    static NAMES: std::sync::OnceLock<std::collections::HashMap<String, u32>> = std::sync::OnceLock::new();
    let names = NAMES.get_or_init(|| serde_json::from_str(include_str!("../../../../assets/material-icons.json"))
        .expect("valid bundled Material icon map"));
    let name = match name { "calendar" => "calendar_today", "play" => "play_arrow", "camera" => "camera_alt", _ => name };
    // Unknown names retain the previous generic-dot representation instead of
    // accidentally rendering the home icon. No extra picker items are added.
    char::from_u32(names.get(name).copied().unwrap_or(0xe163)).unwrap_or('\u{e163}')
}

/// The Material Icons font (the "navigation-material" family).
pub const FONT_BYTES: &[u8] = include_bytes!("../../../../assets/NavigationMaterialIcons.otf");

pub fn font(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name("navigation-material".into()))
}
