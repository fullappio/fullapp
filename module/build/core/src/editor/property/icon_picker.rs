//! The icon picker of Icon, Button, IconButton and Toggle Icon (live captures, 13 November 2026:
//! evidence/original-screens20261113/right/icon/i-picker*.png). The "Icon" property is an outlined
//! button with the glyph and its name; it opens a 400 × 440 pop-up to its left: "Search icons",
//! the Material / Font Awesome / Custom tabs and an 8-column grid of 40-point cells.
//!
//! Material lists 100 common icons first (read glyph by glyph off the capture), then every icon in
//! the order of their Material names ("10k", "10mp", "11mp", "123"...), each as filled, sharp,
//! rounded and outlined. Font Awesome lists the Solid and Regular icons of font_awesome_flutter
//! 10.7.0 (the export depends on 11.0.0, the original's version, which has the same names but vectorSquare); its Brands style (company logos) is left out.
//! Custom lists the theme's custom icons. Values: a Material name, `fa:<Dart name>`, or
//! `custom:<family>:<code point>:<name>`.

use crate::core::project_setting as setting;
use ecolor::Color32;
use std::sync::OnceLock;

/// The first 100 cells of the Material tab, row by row (i-picker.png and its scrolled frames).
/// Names that draw the same glyph (chevron_left / navigate_before, keyboard_arrow_down /
/// expand_more) can't be told apart on the capture.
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

/// A Dart icon name's Material name: number words back to digits ("ten_k" → "10k").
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

/// The Material tab's cells: the 100 common icons, then every icon in Material-name order.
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

/// Font Awesome rows: Dart name, solid?, code point (asset/fa-icons.json).
pub fn fa_icons() -> &'static [(String, bool, u32)] {
    static ROWS: OnceLock<Vec<(String, bool, u32)>> = OnceLock::new();
    ROWS.get_or_init(|| {
        let rows: Vec<(String, String, u32)> = serde_json::from_str(include_str!("../../../../../../asset/fa-icons.json")).expect("valid bundled Font Awesome list");
        // vectorSquare is the one name font_awesome_flutter 11 (the export's) no longer has.
        rows.into_iter().filter(|(name, _, _)| name != "vectorSquare").map(|(name, style, code)| (name, style == "s", code)).collect()
    })
}

/// Every Font Awesome icon (solid, regular, brands) by name, as the picker lists them.
pub fn fa_sorted() -> &'static [String] {
    static ROWS: OnceLock<Vec<String>> = OnceLock::new();
    ROWS.get_or_init(|| {
        let mut rows: Vec<(String, String)> = fa_icons().iter().map(|row| (row.0.trim_start_matches("solid").to_lowercase(), format!("fa:{}", row.0)))
            .chain(fa_brands().iter().map(|(name, code)| (name.to_lowercase(), format!("fab:{name}:{code:x}")))).collect();
        rows.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
        rows.into_iter().map(|(_, v)| v).collect()
    })
}

/// Font Awesome's brand icons (Google, Apple…) of the exported package, font_awesome_flutter 11.0.0: Dart name and code
/// point (asset/fa-brands.json), drawn with its brands font.
pub fn fa_brands() -> &'static [(String, u32)] {
    static ROWS: OnceLock<Vec<(String, u32)>> = OnceLock::new();
    ROWS.get_or_init(|| serde_json::from_str(include_str!("../../../../../../asset/fa-brands.json")).expect("valid bundled Font Awesome brands"))
}

pub fn fa_lookup(name: &str) -> Option<&'static (String, bool, u32)> {
    fa_icons().iter().find(|row| row.0 == name)
}

/// Font Awesome 5 names font_awesome_flutter still accepts (`redoAlt` = `rotateRight`) and the brands' code points,
/// from font_awesome_flutter 10.8.0 (asset/fa5-names.json; the names Material doesn't have).
pub fn fa5_names() -> &'static (std::collections::HashMap<String, String>, std::collections::HashMap<String, String>) {
    static NAMES: OnceLock<(std::collections::HashMap<String, String>, std::collections::HashMap<String, String>)> = OnceLock::new();
    NAMES.get_or_init(|| {
        #[derive(serde::Deserialize)]
        struct Names { aliases: std::collections::HashMap<String, String>, brands: std::collections::HashMap<String, String> }
        let n: Names = serde_json::from_str(include_str!("../../../../../../asset/fa5-names.json")).expect("valid bundled Font Awesome 5 names");
        (n.aliases, n.brands)
    })
}

/// An icon value as this build writes it. Older imports kept a Font Awesome icon by its bare name (VocoStar:
/// "solidBell", "redoAlt", "google"), which was then drawn as nothing and exported `Icons.redoAlt` (no such Material
/// icon: the app didn't compile): a bare name Material doesn't have is the Font Awesome icon of that name (`fa:`), of
/// the Font Awesome 6 name a Font Awesome 5 one became, or the brand (`fab:<name>:<code>`).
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

/// An icon value names an icon this build knows (a Material, Font Awesome or theme icon); "" is no icon.
pub fn known(value: &str) -> bool {
    let value = canonical(value);
    value.is_empty() || material_map().contains_key(&*value) || value.strip_prefix("fa:").is_some_and(|n| fa_lookup(n).is_some())
        || brand_parts(&value).is_some() || custom_parts(&value).is_some()
}

pub const FA_SOLID: &[u8] = include_bytes!("../../../../../../asset/fa-solid-900.ttf");
pub const FA_REGULAR: &[u8] = include_bytes!("../../../../../../asset/fa-regular-400.ttf");

thread_local! {
    /// The project fonts egui has applied in the context being drawn (set each pass by
    /// `register_project_fonts`): only these may be named, or egui stops on an unknown family.
    pub static READY_FONTS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

pub fn font_loaded(key: &str) -> bool { READY_FONTS.with(|r| r.borrow().iter().any(|f| f == key)) }

/// The system's Unicode font (macOS Arial Unicode), read once and kept for every text family.
pub fn unicode_fallback() -> Option<&'static [u8]> {
    static BYTES: std::sync::OnceLock<Option<&'static [u8]>> = std::sync::OnceLock::new();
    *BYTES.get_or_init(|| std::fs::read("/System/Library/Fonts/Supplemental/Arial Unicode.ttf").ok().map(|b| &*Box::leak(b.into_boxed_slice())))
}

/// Parsed `fab:<name>:<code>` (a Font Awesome brand icon), or `fas:`/`far:` (solid, regular)
/// kept by code point: FlutterFlow projects carry Font Awesome 5 names ("redoAlt",
/// "solidWindowClose") the 6 font still draws at the same code point.
pub fn brand_parts(value: &str) -> Option<(&str, u32)> {
    let rest = value.strip_prefix("fab:").or_else(|| value.strip_prefix("fas:")).or_else(|| value.strip_prefix("far:"))?;
    let (name, code) = rest.rsplit_once(':')?;
    Some((name, u32::from_str_radix(code, 16).ok()?))
}

pub fn coded_family(value: &str) -> &'static str {
    if value.starts_with("fas:") { "fa-solid" } else if value.starts_with("far:") { "fa-regular" } else { "font-awesome-brands" }
}

/// Parsed `custom:<family>:<code>:<name>`.
pub fn custom_parts(value: &str) -> Option<(&str, u32, &str)> {
    let mut parts = value.strip_prefix("custom:")?.splitn(3, ':');
    let family = parts.next()?;
    let code = u32::from_str_radix(parts.next()?.trim_start_matches("0x"), 16).ok()?;
    Some((family, code, parts.next().unwrap_or("")))
}

/// The bytes of the project's icon fonts egui was given (`icons-<family>` → file), for Skia's layers: each file once
/// for the process (a font changed on disk is kept again).
pub static ICON_FONT_BYTES: std::sync::Mutex<Vec<(String, &'static [u8])>> = std::sync::Mutex::new(Vec::new());

pub fn keep_icon_font(name: &str, bytes: &[u8]) {
    let mut kept = ICON_FONT_BYTES.lock().unwrap_or_else(|e| e.into_inner());
    if kept.iter().any(|(n, b)| n == name && *b == bytes) { return; }
    kept.retain(|(n, _)| n != name);
    kept.push((name.to_string(), Box::leak(bytes.to_vec().into_boxed_slice())));
}

/// The Dart expression of an icon value in the exported app. No icon is `null` (`Icon(null)` draws an empty square
/// of its size, as the canvas does); `Icons.` alone didn't compile (an Icon whose icon was cleared, VocoStar's Header
/// once its unknown « crownn » was taken out). A custom font's icon is a `const IconData`: a release build (`flutter
/// build web`, `apk`) shakes the icon fonts and stops on any non-constant `IconData(…)` (VocoStar's Header and
/// ButtonSettingsLarge, seen with golden/build_web.sh).
pub fn dart(value: &str) -> String {
    let value = &*canonical(value);
    if value.trim().is_empty() { return "null".into(); }
    // font_awesome_flutter 11 (the original's, App string "font_awesome_flutter: 11.0.0") wraps
    // its icons in FaIconData: Icon() takes the IconData inside. An icon the package renamed is written by its new
    // name (the old one is a deprecated alias of the same glyph: crate::render::fa_renamed).
    if let Some(name) = value.strip_prefix("fa:") { return format!("FontAwesomeIcons.{}.data", crate::render::fa_renamed::current(name)); }
    if let Some((name, _)) = brand_parts(value) { return format!("FontAwesomeIcons.{}.data", crate::render::fa_renamed::current(name)); }
    if let Some((family, code, _)) = custom_parts(value) { return format!("const IconData(0x{code:x}, fontFamily: '{}')", family.replace('\'', "\\'")); }
    format!("Icons.{value}")
}

pub fn is_font_awesome(value: &str) -> bool {
    let value = &*canonical(value);
    value.starts_with("fa:") || brand_parts(value).is_some()
}

/// The name on the "Icon" button: words capitalised ("event" → "Event"; estimated past one word).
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

/// The theme's custom icons ("theme.icons": Name, Font Family, Code Point) as picker values.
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

/// Review aid (`--icon-picker <tab>`): the first picker drawn opens on that tab.
pub const REVIEW_OPEN: &str = "icon-picker-review-open";

/// Flag the editor reads to open the Theme panel's custom icons (the Custom tab's "Add icons").
pub const OPEN_CUSTOM_ICONS: &str = "icon-picker-open-custom-icons";
