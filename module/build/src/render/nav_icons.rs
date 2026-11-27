pub fn glyph(name: &str) -> char {
    static NAMES: std::sync::OnceLock<std::collections::HashMap<String, u32>> = std::sync::OnceLock::new();
    let names = NAMES.get_or_init(|| serde_json::from_str(include_str!("../../../../asset/material-icons.json"))
        .expect("valid bundled Material icon map"));
    let name = match name { "calendar" => "calendar_today", "play" => "play_arrow", "camera" => "camera_alt", _ => name };
    char::from_u32(names.get(name).copied().unwrap_or(0xe163)).unwrap_or('\u{e163}')
}

pub const FONT_BYTES: &[u8] = include_bytes!("../../../../asset/NavigationMaterialIcons.otf");

pub fn font(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name("navigation-material".into()))
}
