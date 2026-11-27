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

use crate::studio::{ACCENT, MUTED, PANEL2, TEXT};
use crate::core::project_setting as setting;
use egui::{vec2, Align2, Color32, FontFamily, FontId, Rect, Sense, Stroke, StrokeKind, Ui};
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

const CELL: f32 = 40.0;
const GAP: f32 = 8.0;
const POPUP: egui::Vec2 = vec2(400.0, 440.0);
const POPUP_FILL: Color32 = Color32::from_rgb(0x16, 0x19, 0x1D);
const EDGE: Color32 = Color32::from_rgb(0x26, 0x2C, 0x32);
const DARK: Color32 = Color32::from_rgb(0x11, 0x12, 0x15);
const TAB_BAR: Color32 = Color32::from_rgb(0x1C, 0x21, 0x26);
const ICON: Color32 = Color32::from_rgb(0x9A, 0xA5, 0xAE);

fn material_map() -> &'static std::collections::HashMap<String, u32> {
    static MAP: OnceLock<std::collections::HashMap<String, u32>> = OnceLock::new();
    MAP.get_or_init(|| serde_json::from_str(include_str!("../../../../../assets/material-icons.json")).expect("valid bundled Material icon map"))
}

/// A Dart icon name's Material name: number words back to digits ("ten_k" → "10k").
fn material_source_name(base: &str) -> String {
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

/// Font Awesome rows: Dart name, solid?, code point (assets/fa-icons.json).
pub fn fa_icons() -> &'static [(String, bool, u32)] {
    static ROWS: OnceLock<Vec<(String, bool, u32)>> = OnceLock::new();
    ROWS.get_or_init(|| {
        let rows: Vec<(String, String, u32)> = serde_json::from_str(include_str!("../../../../../assets/fa-icons.json")).expect("valid bundled Font Awesome list");
        // vectorSquare is the one name font_awesome_flutter 11 (the export's) no longer has.
        rows.into_iter().filter(|(name, _, _)| name != "vectorSquare").map(|(name, style, code)| (name, style == "s", code)).collect()
    })
}

/// Every Font Awesome icon (solid, regular, brands) by name, as the picker lists them.
fn fa_sorted() -> &'static [String] {
    static ROWS: OnceLock<Vec<String>> = OnceLock::new();
    ROWS.get_or_init(|| {
        let mut rows: Vec<(String, String)> = fa_icons().iter().map(|row| (row.0.trim_start_matches("solid").to_lowercase(), format!("fa:{}", row.0)))
            .chain(fa_brands().iter().map(|(name, code)| (name.to_lowercase(), format!("fab:{name}:{code:x}")))).collect();
        rows.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
        rows.into_iter().map(|(_, v)| v).collect()
    })
}

/// Font Awesome's brand icons (Google, Apple…) of the exported package, font_awesome_flutter 11.0.0: Dart name and code
/// point (assets/fa-brands.json), drawn with its brands font.
pub fn fa_brands() -> &'static [(String, u32)] {
    static ROWS: OnceLock<Vec<(String, u32)>> = OnceLock::new();
    ROWS.get_or_init(|| serde_json::from_str(include_str!("../../../../../assets/fa-brands.json")).expect("valid bundled Font Awesome brands"))
}

fn fa_lookup(name: &str) -> Option<&'static (String, bool, u32)> {
    fa_icons().iter().find(|row| row.0 == name)
}

/// Font Awesome 5 names font_awesome_flutter still accepts (`redoAlt` = `rotateRight`) and the brands' code points,
/// from font_awesome_flutter 10.8.0 (assets/fa5-names.json; the names Material doesn't have).
fn fa5_names() -> &'static (std::collections::HashMap<String, String>, std::collections::HashMap<String, String>) {
    static NAMES: OnceLock<(std::collections::HashMap<String, String>, std::collections::HashMap<String, String>)> = OnceLock::new();
    NAMES.get_or_init(|| {
        #[derive(serde::Deserialize)]
        struct Names { aliases: std::collections::HashMap<String, String>, brands: std::collections::HashMap<String, String> }
        let n: Names = serde_json::from_str(include_str!("../../../../../assets/fa5-names.json")).expect("valid bundled Font Awesome 5 names");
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

const FA_SOLID: &[u8] = include_bytes!("../../../../../assets/fa-solid-900.ttf");
const FA_REGULAR: &[u8] = include_bytes!("../../../../../assets/fa-regular-400.ttf");

/// The Solid and Regular Font Awesome fonts of the exported package (SIL OFL 1.1).
pub fn register_fonts(fonts: &mut egui::FontDefinitions) {
    for (name, bytes) in [
        ("fa-solid", FA_SOLID),
        ("fa-regular", FA_REGULAR),
    ] {
        fonts.font_data.insert(name.into(), std::sync::Arc::new(egui::FontData::from_static(bytes)));
        fonts.families.insert(FontFamily::Name(name.into()), vec![name.into()]);
    }
}

thread_local! {
    /// The project fonts egui has applied in the context being drawn (set each pass by
    /// `register_project_fonts`): only these may be named, or egui stops on an unknown family.
    static READY_FONTS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn font_loaded(key: &str) -> bool { READY_FONTS.with(|r| r.borrow().iter().any(|f| f == key)) }

/// The system's Unicode font (macOS Arial Unicode), read once and kept for every text family.
fn unicode_fallback() -> Option<&'static [u8]> {
    static BYTES: std::sync::OnceLock<Option<&'static [u8]>> = std::sync::OnceLock::new();
    *BYTES.get_or_init(|| std::fs::read("/System/Library/Fonts/Supplemental/Arial Unicode.ttf").ok().map(|b| &*Box::leak(b.into_boxed_slice())))
}

/// Load the project's own icon fonts ("theme.icon_fonts": family → file) so their icons draw as
/// the original shows them (the VocoStar crown, U+E801 of MyFlutterApp.ttf).
pub fn register_project_fonts(ctx: &egui::Context, project: &crate::core::model::Project) {
    // Per egui context: fonts added in one pass are applied from the next, so they become
    // "ready" (nameable) a pass later.
    let ready_id = egui::Id::new("project-fonts-ready");
    let asked_id = egui::Id::new("project-fonts-asked");
    let mut ready: Vec<String> = ctx.data(|d| d.get_temp(ready_id)).unwrap_or_default();
    let mut asked: Vec<String> = ctx.data(|d| d.get_temp(asked_id)).unwrap_or_default();
    ready.append(&mut asked);
    let mut load = |ctx: &egui::Context, key: String, faces: Vec<(String, String)>| {
        if ready.contains(&key) || asked.contains(&key) { return; }
        let mut ok = false;
        for (name, file) in faces {
            // Found as any media of the project (`media::local_path`): beside its file, in its `.media` folder.
            let Ok(bytes) = std::fs::read(crate::render::media::local_path(&file)) else { continue };
            if name.starts_with("icons-") { keep_icon_font(&name, &bytes); }
            ctx.add_font(egui::epaint::text::FontInsert::new(&name, egui::FontData::from_owned(bytes),
                vec![egui::epaint::text::InsertFontFamily { family: FontFamily::Name(name.clone().into()), priority: egui::epaint::text::FontPriority::Highest }]));
            // Characters the face lacks (Korean, Japanese…) come from the system's Unicode font, as
            // Flutter falls back to the system's: VocoStar SettingsLanguage's 한국인 and 日本語.
            if name.starts_with("text-") {
                if let Some(symbols) = unicode_fallback() {
                    ctx.add_font(egui::epaint::text::FontInsert::new(&format!("{name}-fallback"), egui::FontData::from_static(symbols),
                        vec![egui::epaint::text::InsertFontFamily { family: FontFamily::Name(name.clone().into()), priority: egui::epaint::text::FontPriority::Lowest }]));
                }
            }
            ok = true;
        }
        if ok { asked.push(key); }
    };
    if let Some(map) = setting::theme::TEXT_FONTS.raw(project) {
        let fonts: std::collections::BTreeMap<String, Vec<String>> = serde_json::from_str(map).unwrap_or_default();
        for (family, files) in fonts {
            let faces = files.iter().zip(["", "-bold"]).map(|(f, suffix)| (format!("text-{family}{suffix}"), f.clone())).collect();
            load(ctx, format!("text:{family}"), faces);
        }
    }
    if let Some(map) = setting::theme::ICON_FONTS.raw(project) {
        let fonts: std::collections::BTreeMap<String, String> = serde_json::from_str(map).unwrap_or_default();
        for (family, path) in fonts { load(ctx, family.clone(), vec![(format!("icons-{family}"), path)]); }
    }
    READY_FONTS.with(|r| *r.borrow_mut() = ready.clone());
    ctx.data_mut(|d| { d.insert_temp(ready_id, ready); d.insert_temp(asked_id, asked); });
}

/// Parsed `fab:<name>:<code>` (a Font Awesome brand icon), or `fas:`/`far:` (solid, regular)
/// kept by code point: FlutterFlow projects carry Font Awesome 5 names ("redoAlt",
/// "solidWindowClose") the 6 font still draws at the same code point.
fn brand_parts(value: &str) -> Option<(&str, u32)> {
    let rest = value.strip_prefix("fab:").or_else(|| value.strip_prefix("fas:")).or_else(|| value.strip_prefix("far:"))?;
    let (name, code) = rest.rsplit_once(':')?;
    Some((name, u32::from_str_radix(code, 16).ok()?))
}

fn coded_family(value: &str) -> &'static str {
    if value.starts_with("fas:") { "fa-solid" } else if value.starts_with("far:") { "fa-regular" } else { "font-awesome-brands" }
}

/// Parsed `custom:<family>:<code>:<name>`.
fn custom_parts(value: &str) -> Option<(&str, u32, &str)> {
    let mut parts = value.strip_prefix("custom:")?.splitn(3, ':');
    let family = parts.next()?;
    let code = u32::from_str_radix(parts.next()?.trim_start_matches("0x"), 16).ok()?;
    Some((family, code, parts.next().unwrap_or("")))
}

/// The glyph drawn for an icon value (in the font from [`font`]).
pub fn glyph(value: &str) -> char {
    let value = &*canonical(value);
    if let Some((_, code)) = brand_parts(value) { return char::from_u32(code).unwrap_or('?'); }
    if let Some((family, code, _)) = custom_parts(value).filter(|(f, _, _)| font_loaded(f)) {
        let _ = family;
        return char::from_u32(code).unwrap_or('?');
    }
    if let Some(name) = value.strip_prefix("fa:") {
        return fa_lookup(name).and_then(|row| char::from_u32(row.2)).unwrap_or('?');
    }
    if let Some((_, _, name)) = custom_parts(value) {
        return name.chars().next().map(|c| c.to_ascii_uppercase()).unwrap_or('?');
    }
    crate::render::nav_icons::glyph(value)
}

/// The bytes of the project's icon fonts egui was given (`icons-<family>` → file), for Skia's layers: each file once
/// for the process (a font changed on disk is kept again).
static ICON_FONT_BYTES: std::sync::Mutex<Vec<(String, &'static [u8])>> = std::sync::Mutex::new(Vec::new());

fn keep_icon_font(name: &str, bytes: &[u8]) {
    let mut kept = ICON_FONT_BYTES.lock().unwrap_or_else(|e| e.into_inner());
    if kept.iter().any(|(n, b)| n == name && *b == bytes) { return; }
    kept.retain(|(n, _)| n != name);
    kept.push((name.to_string(), Box::leak(bytes.to_vec().into_boxed_slice())));
}

/// The font file and the family name of an icon value's glyph, as [`font`] and [`glyph`] draw it (Skia draws the
/// same glyph from it: `layout::paint_skia`); `None` for the initial a `custom:` icon shows while its font isn't
/// loaded (a letter of the text font).
pub fn glyph_font(value: &str) -> Option<(String, &'static [u8])> {
    let value = &*canonical(value);
    let family: String = if brand_parts(value).is_some() { coded_family(value).into() }
        else if let Some((family, _, _)) = custom_parts(value) {
            if !font_loaded(family) { return None; }
            format!("icons-{family}")
        } else if let Some(name) = value.strip_prefix("fa:") {
            if fa_lookup(name).map(|row| row.1).unwrap_or(true) { "fa-solid" } else { "fa-regular" }.into()
        } else { "navigation-material".into() };
    let bytes = match family.as_str() {
        "fa-solid" => FA_SOLID,
        "fa-regular" => FA_REGULAR,
        "font-awesome-brands" => crate::render::widget_icons::BRANDS_FONT,
        "navigation-material" => crate::render::nav_icons::FONT_BYTES,
        name => ICON_FONT_BYTES.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|(n, _)| n == name)?.1,
    };
    Some((family, bytes))
}

/// The font an icon value's glyph is drawn with.
pub fn font(value: &str, size: f32) -> FontId {
    // egui can't lay out a glyph at size 0 (or negative, or NaN) and panics: an Icon whose size was emptied in the
    // panel, or set to 0 by the agent, crashed the editor each time its page was drawn. Drawn tiny instead; the
    // export keeps the stored size.
    let size = if size.is_finite() { size.max(0.1) } else { 0.1 };
    let value = &*canonical(value);
    if brand_parts(value).is_some() { return FontId::new(size, FontFamily::Name(coded_family(value).into())); }
    if let Some((family, _, _)) = custom_parts(value).filter(|(f, _, _)| font_loaded(f)) { return FontId::new(size, FontFamily::Name(format!("icons-{family}").into())); }
    if let Some(name) = value.strip_prefix("fa:") {
        let solid = fa_lookup(name).map(|row| row.1).unwrap_or(true);
        return FontId::new(size, FontFamily::Name(if solid { "fa-solid" } else { "fa-regular" }.into()));
    }
    if value.starts_with("custom:") { return FontId::new(size * 0.8, crate::render::bold_family()); }
    crate::render::nav_icons::font(size)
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
    // name (the old one is a deprecated alias of the same glyph: crate::fa_renamed).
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
enum Tab { #[default] Material, FontAwesome, Custom }

#[derive(Clone, Default)]
struct State { open: bool, tab: Tab, query: String, just_opened: bool }

/// Review aid (`--icon-picker <tab>`): the first picker drawn opens on that tab.
pub const REVIEW_OPEN: &str = "icon-picker-review-open";

/// Flag the editor reads to open the Theme panel's custom icons (the Custom tab's "Add icons").
pub const OPEN_CUSTOM_ICONS: &str = "icon-picker-open-custom-icons";

/// The "Icon" property: the outlined button and its picker. Returns whether the value changed.
/// The picker as the list tiles' icons: "None" while empty, × to clear once set (right/strips/listtile).
pub fn button_clearable(ui: &mut Ui, id: impl std::hash::Hash, value: &mut String, custom: &[String]) -> bool {
    let start = ui.cursor().min;
    let wide = ui.data(|d| d.get_temp::<bool>(egui::Id::new("icon_picker_wide"))).unwrap_or(false);
    let width = if wide { ui.available_width() } else { 132.0_f32.min(ui.available_width()) };
    ui.data_mut(|d| d.insert_temp(egui::Id::new("icon_picker_none"), true));
    let mut changed = button(ui, id, value, custom);
    ui.data_mut(|d| d.remove::<bool>(egui::Id::new("icon_picker_none")));
    if !value.is_empty() {
        let x = Rect::from_center_size(egui::pos2(start.x + width - 14.0, start.y + 15.0), vec2(20.0, 20.0));
        ui.painter().text(x.center(), Align2::CENTER_CENTER, "\u{e1b2}", FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
        if ui.interact(x, ui.make_persistent_id(("icon-clear", start.x as i32, start.y as i32)), Sense::click()).on_hover_text("Remove icon").clicked() { value.clear(); changed = true; }
    }
    changed
}

/// button_clearable as wide as the panel (a ChoiceChips option's icon: right/strips/choicechips).
pub fn button_clearable_wide(ui: &mut Ui, id: impl std::hash::Hash, value: &mut String, custom: &[String]) -> bool {
    ui.data_mut(|d| d.insert_temp(egui::Id::new("icon_picker_wide"), true));
    let changed = button_clearable(ui, id, value, custom);
    ui.data_mut(|d| d.remove::<bool>(egui::Id::new("icon_picker_wide")));
    changed
}

pub fn button(ui: &mut Ui, id: impl std::hash::Hash, value: &mut String, custom: &[String]) -> bool {
    let key = ui.make_persistent_id(("icon-picker", id));
    let mut state: State = ui.data(|d| d.get_temp(key)).unwrap_or_default();
    let wide = ui.data(|d| d.get_temp::<bool>(egui::Id::new("icon_picker_wide"))).unwrap_or(false);
    let (rect, response) = ui.allocate_exact_size(vec2(if wide { ui.available_width() } else { 132.0_f32.min(ui.available_width()) }, 30.0), Sense::click());
    let painter = ui.painter();
    // No hover fill while its picker is open (01-page/52-selecteur-icone).
    painter.rect(rect, 8, if response.hovered() && !state.open { PANEL2 } else { Color32::TRANSPARENT }, Stroke::new(1.0, fullapp_ui::control::EDITOR_FIELD_BORDER), StrokeKind::Inside);
    if value.is_empty() {
        let none = ui.data(|d| d.get_temp::<bool>(egui::Id::new("icon_picker_none"))).unwrap_or(false);
        painter.text(rect.left_center() + vec2(12.0, 0.0), Align2::LEFT_CENTER, if none { "None" } else { "Select icon" }, FontId::proportional(13.0), MUTED);
    } else {
        painter.text(rect.left_center() + vec2(18.0, 0.0), Align2::CENTER_CENTER, glyph(value), font(value, 16.0), TEXT);
        let none = ui.data(|d| d.get_temp::<bool>(egui::Id::new("icon_picker_none"))).unwrap_or(false);
        let clip = Rect::from_min_max(rect.min, rect.max - vec2(if none { 28.0 } else { 8.0 }, 0.0));
        // A name too long for the button ends in « ... » (01-page/45-show-nav-bar-on-bas: « Home Outli... »).
        let mut name = label(value);
        // A clearable chip's name keeps 66.6 (54-muxbroadcast/05: « Play Arro... », « Stop Ro... »).
        let room = clip.right() - rect.left() - 35.0 - if none { 2.4 } else { 0.0 };
        if painter.layout_no_wrap(name.clone(), FontId::proportional(13.0), TEXT).size().x > room {
            while name.chars().count() > 1 && painter.layout_no_wrap(format!("{name}..."), FontId::proportional(13.0), TEXT).size().x > room { name.pop(); }
            name = format!("{}...", name.trim_end());
        }
        let galley = painter.layout_no_wrap(name, FontId::proportional(13.0), TEXT);
        ui.painter().with_clip_rect(clip).galley(egui::pos2(rect.left() + 35.0, rect.center().y - galley.size().y / 2.0), galley, TEXT);
    }
    let response = response.on_hover_text("Choose an icon");
    if let Some(tab) = ui.ctx().data_mut(|d| d.remove_temp::<String>(egui::Id::new(REVIEW_OPEN))) {
        state.open = true;
        state.tab = match tab.as_str() { "Font Awesome" => Tab::FontAwesome, "Custom" => Tab::Custom, _ => Tab::Material };
    }
    if response.clicked() {
        state.open = !state.open;
        state.just_opened = state.open;
        state.query.clear();
    }
    let mut changed = false;
    if state.open {
        let at = egui::pos2(rect.left() - 19.0 - POPUP.x, rect.top() - 12.0);
        let screen = ui.ctx().content_rect();
        let at = egui::pos2(at.x.max(screen.left() + 8.0), at.y.min(screen.bottom() - POPUP.y - 8.0).max(screen.top() + 8.0));
        let area = egui::Area::new(key.with("popup")).order(egui::Order::Foreground).fixed_pos(at).show(ui.ctx(), |ui| {
            egui::Frame::new().fill(POPUP_FILL).stroke(Stroke::new(1.0, EDGE)).corner_radius(12).inner_margin(12).show(ui, |ui| {
                ui.set_width(POPUP.x - 24.0);
                ui.set_height(POPUP.y - 24.0);
                ui.spacing_mut().item_spacing = vec2(0.0, 8.0);
                // "Search icons", focused on opening (accent edge).
                let (search, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(search.shrink2(vec2(34.0, 1.0))));
                let edit = child.add_sized(vec2(search.width() - 44.0, 30.0), egui::TextEdit::singleline(&mut state.query)
                    .hint_text("Search icons").frame(false).vertical_align(egui::Align::Center).id_salt(key.with("search")));
                if state.just_opened { edit.request_focus(); state.just_opened = false; }
                let p = ui.painter();
                p.rect_stroke(search, 8, Stroke::new(if edit.has_focus() { 1.5 } else { 1.0 }, if edit.has_focus() { ACCENT } else { EDGE }), StrokeKind::Inside);
                p.text(search.left_center() + vec2(17.0, 0.0), Align2::CENTER_CENTER, '\u{e151}', FontId::new(15.0, FontFamily::Name("lucide-light".into())), MUTED);
                // Material / Font Awesome / Custom.
                let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
                ui.painter().rect(bar, 8, TAB_BAR, Stroke::new(1.0, EDGE), StrokeKind::Inside);
                let tab_w = (bar.width() - 6.0) / 3.0;
                for (i, (tab, name)) in [(Tab::Material, "Material"), (Tab::FontAwesome, "Font Awesome"), (Tab::Custom, "Custom")].into_iter().enumerate() {
                    let r = Rect::from_min_size(bar.min + vec2(3.0 + i as f32 * tab_w, 3.0), vec2(tab_w, 26.0));
                    let resp = ui.interact(r, key.with(("tab", i)), Sense::click());
                    // The search keeps the focus (01-page/53-…: its accent edge after a tab is chosen).
                    if resp.clicked() { state.tab = tab; state.just_opened = true; }
                    let on = state.tab == tab;
                    if on { ui.painter().rect(r, 6, DARK, Stroke::new(1.0, EDGE), StrokeKind::Inside); }
                    let font = if on { FontId::new(13.0, crate::render::bold_family()) } else { FontId::proportional(13.0) };
                    ui.painter().text(r.center(), Align2::CENTER_CENTER, name, font, if on || resp.hovered() { TEXT } else { MUTED });
                }
                let query = state.query.trim().to_lowercase().replace(' ', "_");
                let cells: Vec<String> = match state.tab {
                    Tab::Material if query.is_empty() => material_names().to_vec(),
                    Tab::Material => {
                        let mut seen = std::collections::HashSet::new();
                        let mut found: Vec<String> = material_names().iter().filter(|n| n.contains(&query) && seen.insert(n.as_str())).cloned().collect();
                        // The name itself first, then the names it starts, then the rest (01-page/55-…-recherche-star).
                        found.sort_by_key(|n| if *n == query { 0 } else if n.starts_with(&query) { 1 } else { 2 });
                        found
                    }
                    // Solid and Regular, then the brands (« google », « apple »…).
                    // One alphabetical list, the brands among the others (01-page/53-selecteur-icone-font-awesome).
                    Tab::FontAwesome => fa_sorted().iter()
                        .filter(|v| query.is_empty() || label(v).to_lowercase().replace(' ', "_").contains(&query)).cloned().collect(),
                    Tab::Custom => custom.iter().filter(|v| query.is_empty() || label(v).to_lowercase().replace(' ', "_").contains(&query)).cloned().collect(),
                };
                if cells.is_empty() {
                    if state.tab == Tab::Custom && query.is_empty() {
                        if empty_custom(ui) { ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(OPEN_CUSTOM_ICONS), true)); }
                    } else {
                        ui.add_space(40.0);
                        ui.vertical_centered(|ui| ui.label(egui::RichText::new("No icons found").size(13.0).color(MUTED)));
                    }
                    return;
                }
                let rows = cells.len().div_ceil(8);
                egui::ScrollArea::vertical().id_salt(key.with(("grid", state.tab as u8))).auto_shrink([false, false])
                    .show_rows(ui, CELL, rows, |ui, range| {
                        ui.spacing_mut().item_spacing = vec2(GAP, GAP);
                        for row in range {
                            ui.horizontal(|ui| {
                                for cell in cells.iter().skip(row * 8).take(8) {
                                    let (r, resp) = ui.allocate_exact_size(vec2(CELL, CELL), Sense::click());
                                    let on = cell == value;
                                    let fill = if resp.hovered() { PANEL2 } else { POPUP_FILL };
                                    let edge = if on { Stroke::new(1.5, Color32::from_rgb(0xE6, 0xE9, 0xEC)) } else { Stroke::new(1.0, EDGE) };
                                    ui.painter().rect(r, 8, fill, edge, StrokeKind::Inside);
                                    ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph(cell), font(cell, 20.0), if on || resp.hovered() { TEXT } else { ICON });
                                    if resp.on_hover_text(label(cell)).clicked() { *value = cell.clone(); changed = true; state.open = false; }
                                }
                            });
                        }
                    });
            });
        });
        let outside = ui.input(|i| i.pointer.any_click()) && !response.clicked()
            && ui.input(|i| i.pointer.interact_pos()).is_some_and(|p| !area.response.rect.contains(p));
        if outside || ui.input(|i| i.key_pressed(egui::Key::Escape)) { state.open = false; }
    }
    ui.data_mut(|d| d.insert_temp(key, state));
    changed
}

/// The Custom tab with no icons: shapes glyph, "No custom icons yet", the hint and "+ Add icons".
fn empty_custom(ui: &mut Ui) -> bool {
    ui.add_space(110.0);
    // Lucide "shapes" (e4b3), as the capture.
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
    ui.painter().text(r.center(), Align2::CENTER_CENTER, '\u{e4b3}', FontId::new(20.0, FontFamily::Name("lucide-light".into())), MUTED);
    ui.add_space(6.0);
    let mut clicked = false;
    ui.vertical_centered(|ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        ui.label(egui::RichText::new("No custom icons yet").font(FontId::new(13.0, crate::render::bold_family())).color(TEXT));
        ui.label(egui::RichText::new("Upload an icon font and its Dart file to use your own icons.").size(12.0).color(MUTED));
        ui.add_space(14.0);
        clicked = fullapp_ui::control::add_animated(ui, "Add icons", true).clicked();
    });
    clicked
}

#[cfg(test)]
mod tests {
    #[test]
    fn no_icon_is_null_in_dart() {
        assert_eq!(super::dart(""), "null");
        assert_eq!(super::dart("home"), "Icons.home");
    }

    use super::*;

    /// The Font Awesome tab has the brands too (it listed Solid and Regular only): the 550 of the exported package,
    /// drawn with its brands font and exported by name; a bare Font Awesome 5 name an old import kept is Font Awesome.
    #[test]
    fn font_awesome_has_its_brands() {
        assert_eq!(fa_brands().len(), 550);
        let google = fa_brands().iter().find(|(n, _)| n == "google").map(|(n, c)| format!("fab:{n}:{c:x}")).unwrap();
        assert_eq!(google, "fab:google:f1a0");
        assert_eq!((dart(&google), glyph(&google), label(&google)), ("FontAwesomeIcons.google.data".to_string(), '\u{f1a0}', "Google".to_string()));
        assert!(known(&google) && is_font_awesome(&google));
        assert_eq!(dart("redoAlt"), "FontAwesomeIcons.rotateRight.data");
        assert_eq!(dart("google"), "FontAwesomeIcons.google.data");
        assert!(!known("crownn") && known("home") && known(""));
    }

    #[test]
    fn brand_and_project_icons_draw_their_own_glyphs() {
        // VocoStar: "Continue with Apple / Google" and the crown of its own MyFlutterApp font.
        assert_eq!(glyph("fab:apple:f179"), '\u{f179}');
        assert_eq!(dart("fab:google:f1a0"), "FontAwesomeIcons.google.data");
        let ctx = egui::Context::default();
        crate::setup_style(&ctx);
        let _ = ctx.run(egui::RawInput::default(), |_| {});
        let has = |value: &str| ctx.fonts_mut(|f| f.has_glyph(&font(value, 20.0), glyph(value)));
        assert!(has("fab:apple:f179"), "Font Awesome Brands draws the Apple logo");
        // A project font beside the archive, loaded while the app runs, keeps the others.
        let file = std::path::Path::new(env!("HOME")).join("Downloads/flutter-icons-0b4b34bb/fonts/MyFlutterApp.ttf");
        if file.exists() {
            let mut project = crate::core::model::Project::blank("Icons");
            setting::theme::ICON_FONTS.set(&mut project, serde_json::json!({"MyFlutterApp": file.to_string_lossy()}).to_string());
            for _ in 0..2 { let _ = ctx.run(egui::RawInput::default(), |ctx| register_project_fonts(ctx, &project)); }
            assert!(has("custom:MyFlutterApp:e801:crownn"), "the crown of the project's own font");
            assert!(has("fab:apple:f179"), "still the brand icons after loading it");
        }
    }

    #[test]
    fn material_tab_starts_with_the_common_icons_then_material_name_order() {
        let names = material_names();
        assert_eq!(&names[..8], ["home", "search", "menu", "close", "add", "arrow_back", "arrow_forward", "arrow_upward"]);
        assert_eq!(names[39], "event");
        // After the 100 common icons: 10k (filled, sharp, rounded, outlined), 10mp, 11mp, 123, 12mp.
        assert_eq!(&names[100..104], ["ten_k", "ten_k_sharp", "ten_k_rounded", "ten_k_outlined"]);
        assert_eq!(names[104], "ten_mp");
        assert_eq!(names[108], "eleven_mp");
        assert_eq!(names[112], "onetwothree");
        assert_eq!(names[116], "twelve_mp");
        assert!(POPULAR.iter().all(|n| material_map().contains_key(*n)));
        assert_eq!(material_source_name("two_wheeler"), "two_wheeler");
        assert_eq!(material_source_name("six_ft_apart"), "6_ft_apart");
        assert_eq!(material_source_name("threed_rotation"), "3d_rotation");
    }

    #[test]
    fn values_draw_and_export_by_source() {
        assert_eq!(label("calendar_today"), "Calendar Today");
        assert_eq!(label("event"), "Event");
        assert_eq!(dart("event"), "Icons.event");
        assert!(fa_lookup("house").is_some_and(|r| r.1));
        assert!(fa_lookup("addressBook").is_some_and(|r| !r.1));
        assert_eq!(dart("fa:house"), "FontAwesomeIcons.house.data");
        assert_eq!(label("fa:solidAddressBook"), "Address Book");
        assert_eq!(glyph("fa:house"), '\u{f015}');
        assert_eq!(dart("custom:MyIcons:e800:rocket"), "const IconData(0xe800, fontFamily: 'MyIcons')");
        assert!(fa_icons().iter().all(|r| !r.0.is_empty()));
    }
}
