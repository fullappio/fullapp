use crate::core::project_setting as setting;
use ecolor::Color32;
use std::sync::OnceLock;

pub const POPULAR: [&str; 100] = [
    "home", "search", "menu", "close", "add", "arrow_back", "arrow_forward", "arrow_upward",
    "arrow_downward", "chevron_left", "chevron_right", "navigate_before", "navigate_next", "keyboard_arrow_up", "keyboard_arrow_down", "expand_more",
    "expand_less", "check", "done", "check_circle", "cancel", "delete", "edit", "save",
    "settings", "person", "account_circle", "people", "group", "person_add", "login", "logout",
    "lock", "lock_open", "visibility", "visibility_off", "email", "phone", "calendar_today", "event",
    "access_time", "schedule", "favorite", "star", "share", "notifications", "shopping_cart", "credit_card",
    "payment", "image", "photo", "camera_alt", "upload_file", "download", "upload", "file_download",
    "attach_file", "link", "info", "help", "warning", "error", "report", "refresh",
    "sync", "more_vert", "more_horiz", "filter_list", "sort", "map", "location_on", "place",
    "navigation", "directions_car", "public", "language", "dashboard", "list", "view_list", "grid_view",
    "apps", "folder", "folder_open", "description", "article", "content_copy", "content_paste", "send",
    "chat", "chat_bubble", "comment", "play_arrow", "pause", "stop", "skip_next", "skip_previous",
    "volume_up", "volume_off", "wifi", "bluetooth",
];

pub const CELL: f32 = 40.0;
pub const GAP: f32 = 8.0;
pub const POPUP_FILL: Color32 = Color32::from_rgb(0x16, 0x19, 0x1D);
pub const EDGE: Color32 = Color32::from_rgb(0x26, 0x2C, 0x32);
pub const DARK: Color32 = Color32::from_rgb(0x11, 0x12, 0x15);
pub const TAB_BAR: Color32 = Color32::from_rgb(0x1C, 0x21, 0x26);
pub const ICON: Color32 = Color32::from_rgb(0x9A, 0xA5, 0xAE);

pub fn material_map() -> &'static std::collections::HashMap<String, u32> {
    static MAP: OnceLock<std::collections::HashMap<String, u32>> = OnceLock::new();
    MAP.get_or_init(|| serde_json::from_str(include_str!("../../../../../../asset/material-icons.json")).expect("valid bundled Material icon map"))
}

pub fn material_source_name(base: &str) -> String {
    const WORDS: [(&str, &str); 29] = [
        ("twenty_four", "24"), ("twenty_three", "23"), ("twenty_two", "22"), ("twenty_one", "21"), ("twenty", "20"),
        ("thirty", "30"), ("sixty", "60"), ("eleven", "11"), ("twelve", "12"), ("thirteen", "13"), ("fourteen", "14"),
        ("fifteen", "15"), ("sixteen", "16"), ("seventeen", "17"), ("eighteen", "18"), ("nineteen", "19"), ("ten", "10"),
        ("threed", "3d"), ("one", "1"), ("two", "2"), ("three", "3"), ("four", "4"), ("five", "5"), ("six", "6"),
        ("seven", "7"), ("eight", "8"), ("nine", "9"), ("onetwothree", "123"), ("threesixty", "360"),
    ];
    for (word, digits) in WORDS {
        if base == word { return digits.into(); }
        let Some(rest) = base.strip_prefix(word).and_then(|r| r.strip_prefix('_')) else { continue };
        if rest == "wheeler" { break; }
        let joined = ["k", "mp", "x_", "g", "fps", "p"].iter().any(|p| rest.starts_with(p)) && !rest.starts_with("ft_");
        return if joined { format!("{digits}{rest}") } else { format!("{digits}_{rest}") };
    }
    base.into()
}

pub fn material_names() -> &'static [String] {
    static NAMES: OnceLock<Vec<String>> = OnceLock::new();
    NAMES.get_or_init(|| {
        let mut all: Vec<(String, u8, &String)> = material_map().keys().map(|name| {
            let (base, rank) = [("_sharp", 1u8), ("_rounded", 2), ("_outlined", 3)].iter()
                .find_map(|(suffix, rank)| name.strip_suffix(suffix).filter(|b| material_map().contains_key(*b)).map(|b| (b, *rank)))
                .unwrap_or((name.as_str(), 0));
            (material_source_name(base), rank, name)
        }).collect();
        all.sort();
        POPULAR.iter().map(|s| s.to_string()).chain(all.into_iter().map(|(_, _, name)| name.clone())).collect()
    })
}

pub fn fa_icons() -> &'static [(String, bool, u32)] {
    static ROWS: OnceLock<Vec<(String, bool, u32)>> = OnceLock::new();
    ROWS.get_or_init(|| {
        let rows: Vec<(String, String, u32)> = serde_json::from_str(include_str!("../../../../../../asset/fa-icons.json")).expect("valid bundled Font Awesome list");
        rows.into_iter().filter(|(name, _, _)| name != "vectorSquare").map(|(name, style, code)| (name, style == "s", code)).collect()
    })
}

pub fn fa_sorted() -> &'static [String] {
    static ROWS: OnceLock<Vec<String>> = OnceLock::new();
    ROWS.get_or_init(|| {
        let mut rows: Vec<(String, String)> = fa_icons().iter().map(|row| (row.0.trim_start_matches("solid").to_lowercase(), format!("fa:{}", row.0)))
            .chain(fa_brands().iter().map(|(name, code)| (name.to_lowercase(), format!("fab:{name}:{code:x}")))).collect();
        rows.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
        rows.into_iter().map(|(_, v)| v).collect()
    })
}

pub fn fa_brands() -> &'static [(String, u32)] {
    static ROWS: OnceLock<Vec<(String, u32)>> = OnceLock::new();
    ROWS.get_or_init(|| serde_json::from_str(include_str!("../../../../../../asset/fa-brands.json")).expect("valid bundled Font Awesome brands"))
}

pub fn fa_lookup(name: &str) -> Option<&'static (String, bool, u32)> {
    fa_icons().iter().find(|row| row.0 == name)
}

pub fn fa5_names() -> &'static (std::collections::HashMap<String, String>, std::collections::HashMap<String, String>) {
    static NAMES: OnceLock<(std::collections::HashMap<String, String>, std::collections::HashMap<String, String>)> = OnceLock::new();
    NAMES.get_or_init(|| {
        #[derive(serde::Deserialize)]
        struct Names { aliases: std::collections::HashMap<String, String>, brands: std::collections::HashMap<String, String> }
        let n: Names = serde_json::from_str(include_str!("../../../../../../asset/fa5-names.json")).expect("valid bundled Font Awesome 5 names");
        (n.aliases, n.brands)
    })
}

pub fn canonical(value: &str) -> std::borrow::Cow<'_, str> {
    use std::borrow::Cow;
    if value.is_empty() || value.contains(':') || material_map().contains_key(value) {
        return Cow::Borrowed(value);
    }
    if fa_lookup(value).is_some() {
        return Cow::Owned(format!("fa:{value}"));
    }
    let (aliases, brands) = fa5_names();
    if let Some(target) = aliases.get(value).filter(|t| fa_lookup(t).is_some()) {
        return Cow::Owned(format!("fa:{target}"));
    }
    match brands.get(value) {
        Some(code) => Cow::Owned(format!("fab:{value}:{code}")),
        None => Cow::Borrowed(value),
    }
}

pub fn known(value: &str) -> bool {
    let value = canonical(value);
    value.is_empty() || material_map().contains_key(&*value) || value.strip_prefix("fa:").is_some_and(|n| fa_lookup(n).is_some())
        || brand_parts(&value).is_some() || custom_parts(&value).is_some()
}

pub const FA_SOLID: &[u8] = include_bytes!("../../../../../../asset/fa-solid-900.ttf");
pub const FA_REGULAR: &[u8] = include_bytes!("../../../../../../asset/fa-regular-400.ttf");

thread_local! {
    pub static READY_FONTS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

pub fn font_loaded(key: &str) -> bool { READY_FONTS.with(|r| r.borrow().iter().any(|f| f == key)) }

pub fn unicode_fallback() -> Option<&'static [u8]> {
    static BYTES: std::sync::OnceLock<Option<&'static [u8]>> = std::sync::OnceLock::new();
    *BYTES.get_or_init(|| std::fs::read("/System/Library/Fonts/Supplemental/Arial Unicode.ttf").ok().map(|b| &*Box::leak(b.into_boxed_slice())))
}

pub fn brand_parts(value: &str) -> Option<(&str, u32)> {
    let rest = value.strip_prefix("fab:").or_else(|| value.strip_prefix("fas:")).or_else(|| value.strip_prefix("far:"))?;
    let (name, code) = rest.rsplit_once(':')?;
    Some((name, u32::from_str_radix(code, 16).ok()?))
}

pub fn coded_family(value: &str) -> &'static str {
    if value.starts_with("fas:") { "fa-solid" } else if value.starts_with("far:") { "fa-regular" } else { "font-awesome-brands" }
}

pub fn custom_parts(value: &str) -> Option<(&str, u32, &str)> {
    let mut parts = value.strip_prefix("custom:")?.splitn(3, ':');
    let family = parts.next()?;
    let code = u32::from_str_radix(parts.next()?.trim_start_matches("0x"), 16).ok()?;
    Some((family, code, parts.next().unwrap_or("")))
}

pub static ICON_FONT_BYTES: std::sync::Mutex<Vec<(String, &'static [u8])>> = std::sync::Mutex::new(Vec::new());

pub fn keep_icon_font(name: &str, bytes: &[u8]) {
    let mut kept = ICON_FONT_BYTES.lock().unwrap_or_else(|e| e.into_inner());
    if kept.iter().any(|(n, b)| n == name && *b == bytes) { return; }
    kept.retain(|(n, _)| n != name);
    kept.push((name.to_string(), Box::leak(bytes.to_vec().into_boxed_slice())));
}

pub fn dart(value: &str) -> String {
    let value = &*canonical(value);
    if value.trim().is_empty() { return "null".into(); }
    if let Some(name) = value.strip_prefix("fa:") { return format!("FontAwesomeIcons.{}.data", crate::render::fa_renamed::current(name)); }
    if let Some((name, _)) = brand_parts(value) { return format!("FontAwesomeIcons.{}.data", crate::render::fa_renamed::current(name)); }
    if let Some((family, code, _)) = custom_parts(value) { return format!("const IconData(0x{code:x}, fontFamily: '{}')", family.replace('\'', "\\'")); }
    format!("Icons.{value}")
}

pub fn is_font_awesome(value: &str) -> bool {
    let value = &*canonical(value);
    value.starts_with("fa:") || brand_parts(value).is_some()
}

pub fn label(value: &str) -> String {
    let value = &*canonical(value);
    let raw = if let Some(name) = value.strip_prefix("fa:") {
        let name = if fa_lookup(name).map(|r| r.1).unwrap_or(true) { name.strip_prefix("solid").filter(|r| r.starts_with(|c: char| c.is_ascii_uppercase())).unwrap_or(name) } else { name };
        let mut out = String::new();
        for c in name.chars() { if c.is_ascii_uppercase() && !out.is_empty() { out.push(' '); } out.push(c.to_ascii_lowercase()); }
        out
    } else if let Some((_, _, name)) = custom_parts(value) {
        name.to_string()
    } else if let Some((name, _)) = brand_parts(value) {
        name.to_string()
    } else {
        value.replace('_', " ")
    };
    raw.split(' ').filter(|w| !w.is_empty()).map(|w| { let mut c = w.chars(); c.next().map(|f| f.to_uppercase().chain(c).collect::<String>()).unwrap_or_default() }).collect::<Vec<_>>().join(" ")
}

pub fn custom_icons(project: &crate::core::model::Project) -> Vec<String> {
    setting::theme::ICONS.rows(project).into_iter().filter_map(|row| {
        let name = row.first()?.trim();
        let family = row.get(1)?.trim();
        let code = u32::from_str_radix(row.get(2)?.trim().trim_start_matches("0x"), 16).ok()?;
        (!name.is_empty() && !family.is_empty()).then(|| format!("custom:{}:{code:x}:{name}", family.replace(':', "")))
    }).collect()
}

#[derive(Clone, Copy, PartialEq, Default)]
pub enum Tab { #[default] Material, FontAwesome, Custom }

#[derive(Clone, Default)]
pub struct State { pub open: bool, pub tab: Tab, pub query: String, pub just_opened: bool }

pub const REVIEW_OPEN: &str = "icon-picker-review-open";

pub const OPEN_CUSTOM_ICONS: &str = "icon-picker-open-custom-icons";
