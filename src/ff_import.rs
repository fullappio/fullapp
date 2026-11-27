//! Reading a FlutterFlow project from the archive its Developer Menu › "Download Project YAMLs"
//! saves (`<project id>_yamls.zip`, or the same files unzipped): the person's own project,
//! exported from their account. Its layout is the one `project_yaml` writes: app-details.yaml,
//! theme/color-scheme.yaml, page/id-Scaffold_<key>.yaml with page-widget-tree-outline.yaml and
//! one node/id-<Type>_<key>.yaml per widget, the same for component/. The tree, names, texts,
//! theme styles, colours, sizes, paddings, radii, layout and the main settings of each widget are
//! read; values bound to page state, generated lists or functions show as "[name]", component
//! parameters stay bound to their parameter, and widget types the rebuild doesn't draw are kept
//! as a labelled box. The actions of every trigger are read once the tree is (`ff_import_actions`). An archive this
//! build wrote (`fullappFormat` in app-details.yaml) is read whole by `project_yaml_read` instead.

#[path = "ff_import_widgets.rs"]
mod widgets;
#[path = "ff_import_props.rs"]
mod props;

use crate::bindings::{Binding, Input, Source};
use crate::model::*;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

/// What an import found, to tell the person.
#[derive(Clone, Debug, Default)]
pub struct Report {
    pub app_name: String,
    pub pages: usize,
    pub components: usize,
    pub widgets: usize,
    /// Widget types kept as a labelled box, with how many.
    pub unknown: BTreeMap<String, usize>,
    /// Values bound to something the rebuild doesn't carry over (shown as "[name]").
    pub placeholders: usize,
    /// Actions read from the widgets' trigger_actions, and those left out (kinds or branches
    /// the rebuild doesn't model faithfully yet).
    pub actions: usize,
    pub actions_skipped: usize,
    /// Values of actions the reader couldn't express (left empty), and what was left out or unread, where
    /// (`ff_import_actions::Outcome`).
    pub action_values_unread: usize,
    pub action_notes: Vec<String>,
    /// The actions read, by trigger and by kind, and those left out with the reason said (`ff_import_actions::Outcome`):
    /// the import's audit, shown after its line (each count's sum is `actions`, the left-out ones' `actions_skipped`).
    pub action_triggers: BTreeMap<String, usize>,
    pub action_kinds: BTreeMap<String, usize>,
    pub action_skips: BTreeMap<String, usize>,
    /// The custom code files rewritten with the standard names (codegen::custom_rewrite), with their changes; the
    /// project keeps them too (`Project::code_rewrites`, shown when it is opened, with Undo).
    pub code_rewrites: Vec<(String, Vec<String>)>,
    /// What the rest of the archive gave (ff_import_data): action blocks, app events, backend queries, folders, media,
    /// and what was left out.
    pub data: Vec<String>,
    /// The archive's widgets that aren't anywhere in the project (its pages' bodies and slots, its components), by
    /// type: a widget the import read but couldn't place (`Page::slots`).
    pub unplaced: BTreeMap<String, usize>,
    /// The project's widgets and pages by their key in the archive (`Container_x1y2z3`, the Scaffold's): the
    /// conformity inventory (crate::conformity) finds there the widget a property of the archive went to.
    pub widget_keys: BTreeMap<String, u64>,
    pub page_keys: BTreeMap<String, u64>,
}

impl Report {
    /// « ; custom code in the standard names: 34 files (FFAppState() → AppState.instance…) » for the import's message.
    pub fn code_summary(&self) -> String {
        if self.code_rewrites.is_empty() { return String::new(); }
        format!("; custom code said with the standard names in {} file{}", self.code_rewrites.len(), if self.code_rewrites.len() == 1 { "" } else { "s" })
    }
}

// ---------------------------------------------------------------- the archive

/// The text files of an archive or of an unzipped folder, by path inside it.
pub fn read_archive(path: &Path) -> Result<BTreeMap<String, String>, String> {
    if path.is_dir() {
        let mut out = BTreeMap::new();
        let mut stack = vec![path.to_path_buf()];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir).map_err(|e| e.to_string())?.flatten() {
                let p = entry.path();
                if p.is_dir() { stack.push(p); continue; }
                if let (Ok(text), Ok(rel)) = (std::fs::read_to_string(&p), p.strip_prefix(path)) {
                    out.insert(rel.to_string_lossy().replace('\\', "/"), text);
                }
            }
        }
        return Ok(out);
    }
    unzip(&std::fs::read(path).map_err(|e| e.to_string())?)
}

fn u16_at(b: &[u8], at: usize) -> Option<usize> { b.get(at..at + 2).map(|s| u16::from_le_bytes([s[0], s[1]]) as usize) }
fn u32_at(b: &[u8], at: usize) -> Option<usize> { b.get(at..at + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]) as usize) }

/// The files of a ZIP archive (stored or deflated), from its central directory.
pub fn unzip(b: &[u8]) -> Result<BTreeMap<String, String>, String> {
    let not_zip = || "This file isn't a ZIP archive.".to_string();
    let end = (0..b.len().saturating_sub(21)).rev().find(|&i| b[i..i + 4] == [0x50, 0x4b, 0x05, 0x06]).ok_or_else(not_zip)?;
    let count = u16_at(b, end + 10).ok_or_else(not_zip)?;
    let mut at = u32_at(b, end + 16).ok_or_else(not_zip)?;
    let mut out = BTreeMap::new();
    for _ in 0..count {
        if b.get(at..at + 4) != Some(&[0x50, 0x4b, 0x01, 0x02]) { return Err(not_zip()); }
        let method = u16_at(b, at + 10).ok_or_else(not_zip)?;
        let size = u32_at(b, at + 20).ok_or_else(not_zip)?;
        let (name_len, extra_len, comment_len) = (u16_at(b, at + 28).ok_or_else(not_zip)?, u16_at(b, at + 30).ok_or_else(not_zip)?, u16_at(b, at + 32).ok_or_else(not_zip)?);
        let local = u32_at(b, at + 42).ok_or_else(not_zip)?;
        let name = String::from_utf8_lossy(b.get(at + 46..at + 46 + name_len).ok_or_else(not_zip)?).to_string();
        at += 46 + name_len + extra_len + comment_len;
        if name.ends_with('/') { continue; }
        let start = local + 30 + u16_at(b, local + 26).ok_or_else(not_zip)? + u16_at(b, local + 28).ok_or_else(not_zip)?;
        let data = b.get(start..start + size).ok_or_else(not_zip)?;
        let bytes = match method {
            0 => data.to_vec(),
            // At most 256 MB a file: a damaged (or hostile) archive could unpack to more than the memory there is.
            8 => miniz_oxide::inflate::decompress_to_vec_with_limit(data, 256 << 20).map_err(|_| format!("Couldn't unpack {name}."))?,
            m => return Err(format!("{name} is packed in a way this app can't read (method {m}).")),
        };
        out.insert(name, String::from_utf8_lossy(&bytes).to_string());
    }
    Ok(out)
}

// ---------------------------------------------------------------- reading values

pub(crate) fn yaml(files: &BTreeMap<String, String>, path: &str) -> Option<Value> {
    files.get(path).and_then(|t| crate::yaml_edit::to_json(t).ok())
}

pub(crate) fn at<'a>(v: &'a Value, path: &str) -> Option<&'a Value> {
    // A number picks an element of a list ("operations.0").
    path.split('.').try_fold(v, |v, k| match (v, k.parse::<usize>()) { (Value::Array(a), Ok(i)) => a.get(i), _ => v.get(k) })
}

pub(crate) fn text_of(v: &Value, path: &str) -> Option<String> {
    at(v, path).and_then(|v| match v { Value::String(s) => Some(s.clone()), Value::Number(n) => Some(n.to_string()), Value::Bool(b) => Some(b.to_string()), _ => None })
}

/// A number, "Infinity" included.
pub(crate) fn num(v: &Value, path: &str) -> Option<f32> {
    at(v, path).and_then(|v| match v {
        Value::Number(n) => n.as_f64().map(|f| f as f32),
        Value::String(s) if s.eq_ignore_ascii_case("infinity") || s == ".inf" => Some(f32::INFINITY),
        Value::String(s) => s.parse().ok(),
        _ => None,
    })
}

pub(crate) fn flag(v: &Value, path: &str) -> Option<bool> { at(v, path).and_then(Value::as_bool) }

/// PRIMARY_TEXT → "Primary Text", ACCENT_1 → "Accent 1", HEADLINE_MEDIUM → "Headline Medium".
/// A widget's text style (`themeStyle`): the theme's style of that name. « CUSTOM » (a style written on the widget
/// itself, or one of the theme's custom styles copied onto it: `customStyleName`) has its size, weight, colour and
/// family on the widget, over FlutterFlow's default text style: Body Medium.
pub(crate) fn theme_style(constant: &str) -> String {
    if constant == "CUSTOM" { "Body Medium".into() } else { words(constant) }
}

pub(crate) fn words(constant: &str) -> String {
    constant.split('_').filter(|w| !w.is_empty()).map(|w| { let mut c = w.chars(); c.next().map(|f| f.to_uppercase().collect::<String>() + &c.as_str().to_lowercase()).unwrap_or_default() }).collect::<Vec<_>>().join(" ")
}

/// primaryText → "Primary Text", accent1 → "Accent 1" (color-scheme.yaml's keys).
fn camel_words(key: &str) -> String {
    let mut out = String::new();
    for (i, c) in key.chars().enumerate() {
        if i == 0 { out.extend(c.to_uppercase()); continue; }
        if c.is_uppercase() || (c.is_ascii_digit() && !out.ends_with(|d: char| d.is_ascii_digit())) { out.push(' '); }
        out.push(c);
    }
    out
}

/// A colour of the theme's palette (`customPaletteColors`' `paletteColorName`, a name a widget's colour gives) by the
/// name the theme keeps: primaryBtnText → « Primary Btn Text », « Icon Color » as it is.
pub(crate) fn palette_name(name: &str) -> String {
    if name.contains(' ') { name.trim().to_string() } else { camel_words(name.trim()) }
}

pub(crate) fn argb(value: &str) -> Option<[u8; 4]> {
    let v: u64 = value.trim().parse().ok()?;
    Some([(v >> 16) as u8, (v >> 8) as u8, v as u8, (v >> 24) as u8])
}

/// A colour value `{inputValue: {themeColor: PRIMARY}}` or `{inputValue: {value: "4294967295"}}`;
/// None when it's bound to something.
thread_local! {
    /// The palette colours the widgets named, with the value they had (`colour`), for the import being read.
    static PALETTE_SEEN: std::cell::RefCell<HashMap<String, Option<[u8; 4]>>> = std::cell::RefCell::new(HashMap::new());
}

/// The palette colours the widgets name that the theme doesn't have (deleted from the palette since): theme colours of
/// their own, at the value the widget kept, rather than names the problems panel says don't exist.
fn palette_leftovers(project: &mut Project) {
    let seen: Vec<(String, Option<[u8; 4]>)> = PALETTE_SEEN.with(|m| m.borrow_mut().drain().collect());
    for (name, c) in seen {
        if !project.theme.colors.iter().any(|t| t.name.eq_ignore_ascii_case(&name) || crate::codegen::camel(&t.name) == crate::codegen::camel(&name)) {
            // Without a value (an old template's own colours, its palette not in the archive): FlutterFlow's former
            // default custom colours by name, else a grey.
            let c = c.unwrap_or(match crate::codegen::camel(&name).as_str() {
                "lineColor" => [0xE0, 0xE3, 0xE7, 0xFF], "primaryBtnText" | "white" => [0xFF, 0xFF, 0xFF, 0xFF],
                "white70" => [0xFF, 0xFF, 0xFF, 0xB3], "black" => [0, 0, 0, 0xFF], "grey" | "gray" => [0x9E, 0x9E, 0x9E, 0xFF],
                _ => [0x9E, 0x9E, 0x9E, 0xFF],
            });
            project.theme.colors.push(ThemeColor { name, light: c, dark: c });
        }
    }
}

pub(crate) fn colour(v: &Value, path: &str) -> Option<ColorRef> {
    let value = at(v, path)?;
    // A colour chosen by conditions: the builder evaluates none and paints the "else" value
    // (VocoStar UserVocals chips: Secondary Background, 2026-11-15).
    let input = match value.get("inputValue") {
        Some(input) => input,
        None => at(value, "variable.functionCall.conditionalValue.elseValue.inputValue")?,
    };
    let input = input.get("color").unwrap_or(input);
    if let Some(name) = text_of(input, "themeColor") { return Some(ColorRef::theme(&words(&name))); }
    // A colour of the theme's palette (ShopApp's « lineColor »); its value kept for one the theme no longer has
    // (`palette_leftovers`).
    if let Some(name) = text_of(input, "paletteColorName") {
        let name = palette_name(&name);
        let c = text_of(input, "value").and_then(|s| argb(&s));
        PALETTE_SEEN.with(|m| { let mut m = m.borrow_mut(); let e = m.entry(name.clone()).or_insert(c); if e.is_none() { *e = c; } });
        return Some(ColorRef::theme(&name));
    }
    text_of(input, "value").and_then(|s| argb(&s)).map(ColorRef::Custom)
}

fn radius(v: &Value, path: &str) -> Option<f32> {
    let r = at(v, path)?;
    // "Only" corners: their own values, not a leftover "all" (VocoStar CardVocalList: 10, not 24).
    if text_of(r, "type").as_deref() == Some("FF_BORDER_RADIUS_ONLY") {
        if let Some(c) = num(r, "topLeftValue.inputValue") { return Some(c); }
    }
    num(r, "allValue.inputValue").or_else(|| num(r, "topLeftValue.inputValue")).or_else(|| num(r, "inputValue"))
}

fn padding_of(v: &Value) -> Option<[f32; 4]> {
    if let Some(all) = num(v, "allValue.inputValue") { if text_of(v, "type").as_deref() != Some("FF_PADDING_ONLY") { return Some([all; 4]); } }
    let side = |k: &str| num(v, &format!("{k}Value.inputValue"));
    let sides = [side("left"), side("top"), side("right"), side("bottom")];
    sides.iter().any(Option::is_some).then(|| sides.map(|s| s.unwrap_or(0.0)))
}

/// Width and height from `dimensions` (pixels, Infinity to fill, or a share of the screen). A
/// size the YAML leaves out is the widget's natural one, never the editor's default for a new widget.
fn dimensions(p: &mut WidgetProps, v: &Value, path: &str) {
    p.width_mode = SizeMode::Auto;
    p.height_mode = SizeMode::Auto;
    p.spec.remove("width_unit");
    p.spec.remove("height_unit");
    let Some(d) = at(v, path) else { return };
    for (axis, wide) in [("width", true), ("height", false)] {
        let (mode, size) = if let Some(px) = num(d, &format!("{axis}.pixelsValue.inputValue")) {
            if px.is_infinite() { (SizeMode::Fill, 0.0) } else { (SizeMode::Fixed, px) }
        } else if let Some(pct) = num(d, &format!("{axis}.percentOfScreenSizeValue.inputValue")) {
            p.spec.insert(format!("{axis}_unit"), "%".into());
            (SizeMode::Fixed, pct)
        } else if let Some(value) = at(d, &format!("{axis}.pixelsValue")).filter(|v| v.get("variable").is_some()) {
            // Set from a variable: bound once the project's variables are known (`ff_import_actions::import`); the
            // constant NULL is FlutterFlow's « no size » given on purpose (a custom widget's `height: null`).
            if text_of(value, "variable.source").as_deref() == Some("CONSTANTS") && text_of(value, "variable.baseVariable.constants.value").as_deref() == Some("NULL") {
                p.spec.insert(format!("{axis}_null"), "1".into());
            } else {
                p.spec.insert(crate::ff_import_actions::raw_bind_key(axis, VarType::Double), value.to_string());
                // The size the builder shows it at (its most recent value, else its UI Builder value).
                let shown = num(value, "mostRecentInputValue").or_else(|| text_of(value, "variable.uiBuilderValue.serializedValue").and_then(|v| v.trim().parse::<f32>().ok()))
                    .or_else(|| text_of(value, "variable.defaultValue.serializedValue").and_then(|v| v.trim().parse::<f32>().ok())).filter(|x| x.is_finite() && *x > 0.0);
                if let Some(x) = shown { if wide { p.width = x; } else { p.height = x; } }
            }
            continue;
        } else { continue };
        if wide { p.width_mode = mode; if mode == SizeMode::Fixed { p.width = size; } } else { p.height_mode = mode; if mode == SizeMode::Fixed { p.height = size; } }
    }
}

fn icon_name(v: &Value, path: &str) -> Option<String> { at(v, &format!("{path}.iconDataValue.inputValue")).and_then(icon_value) }

/// An icon (`iconDataValue.inputValue`) as the rebuild names it: a Material name, "fa:<name>"
/// for Font Awesome, "custom:<font>:<code>:<name>" for the project's own icon font.
fn icon_value(icon: &Value) -> Option<String> {
    let family = text_of(icon, "family").unwrap_or_default();
    let package = text_of(icon, "package").unwrap_or_default();
    // Font Awesome's brand icons (Apple, Google…) keep their code point: "fab:<name>:<code>".
    if family == "FontAwesomeBrands" {
        let code = num(icon, "codePoint")? as u32;
        let name = text_of(icon, "packageIcon.fontAwesome").or_else(|| text_of(icon, "name")).unwrap_or_default();
        return Some(format!("fab:{name}:{code:x}"));
    }
    // Solid and regular ones with their code point too: their names are often Font Awesome 5's.
    if let (Some(prefix), Some(code)) = (match family.as_str() { "FontAwesomeSolid" => Some("fas"), "FontAwesomeRegular" => Some("far"), _ => None }, num(icon, "codePoint")) {
        let name = text_of(icon, "packageIcon.fontAwesome").or_else(|| text_of(icon, "name")).unwrap_or_default();
        return Some(format!("{prefix}:{name}:{:x}", code as u32));
    }
    // Font Awesome Pro's thin style (« thinHeart »): font_awesome_flutter, the export's package, has the free styles only.
    // The same icon in the regular style, else in the solid one, else the nearest free one (`free_font_awesome`).
    if family == "FontAwesomeThin" {
        let name = text_of(icon, "name").unwrap_or_default();
        let base = name.strip_prefix("thin").map(|b| { let mut c = b.chars(); c.next().map(|f| f.to_lowercase().chain(c).collect::<String>()).unwrap_or_default() }).unwrap_or(name);
        return Some(free_font_awesome(&base));
    }
    if let Some(fa) = text_of(icon, "packageIcon.fontAwesome") { return Some(format!("fa:{fa}")); }
    if family.starts_with("FontAwesome") || package == "font_awesome_flutter" { return text_of(icon, "name").map(|n| format!("fa:{n}")); }
    if flag(icon, "isCustom").unwrap_or(false) || (!family.is_empty() && family != "MaterialIcons") {
        let code = num(icon, "codePoint")? as u32;
        return Some(format!("custom:{family}:{code:x}:{}", text_of(icon, "name").unwrap_or_default()));
    }
    text_of(icon, "name")
}

/// The free Font Awesome icon nearest to `name` (a Pro icon's, « houseChimneyBlank »): itself, else its regular or solid
/// one, else the name without its last words (« houseChimney », « house »), else its singular (« messages »), else a
/// circle.
fn free_font_awesome(name: &str) -> String {
    let known = |n: &str| ["", "solid"].iter().map(|p| if p.is_empty() { n.to_string() } else { format!("{p}{}", { let mut c = n.chars(); c.next().map(|f| f.to_uppercase().chain(c).collect::<String>()).unwrap_or_default() }) })
        .map(|n| format!("fa:{n}")).find(|v| crate::icon_picker::known(v));
    let mut current = name.to_string();
    loop {
        if let Some(found) = known(&current).or_else(|| current.strip_suffix('s').and_then(known)) { return found; }
        match current.rfind(|c: char| c.is_ascii_uppercase()) {
            Some(at) if at > 0 => current.truncate(at),
            _ => return "fa:circle".into(),
        }
    }
}

fn main_axis(s: &str) -> MainAxis {
    match s { "main_axis_center" => MainAxis::Center, "main_axis_end" => MainAxis::End, "main_axis_space_between" => MainAxis::SpaceBetween, "main_axis_space_around" => MainAxis::SpaceAround, "main_axis_space_evenly" => MainAxis::SpaceEvenly, _ => MainAxis::Start }
}

fn cross_axis(s: &str) -> CrossAxis {
    match s { "cross_axis_center" => CrossAxis::Center, "cross_axis_end" => CrossAxis::End, "cross_axis_stretch" => CrossAxis::Stretch, _ => CrossAxis::Start }
}

pub(crate) fn var_type(scalar: &str) -> VarType {
    match scalar { "Integer" => VarType::Integer, "Double" => VarType::Double, "Boolean" => VarType::Boolean, "Color" => VarType::Color, "DateTime" => VarType::DateTime, "ImagePath" => VarType::ImagePath, "VideoPath" => VarType::VideoPath, "AudioPath" => VarType::AudioPath, "LatLng" => VarType::LatLng, "JSON" => VarType::Json, "Action" => VarType::Action, "Widget" | "WidgetBuilder" => VarType::ChildWidget,
        "DocumentReference" => VarType::DocumentReference, "Document" => VarType::Document, "Enum" => VarType::Enum,
        // A class of the custom code (a code file's `Message`), an uploaded file's bytes: not texts.
        "CustomClass" => VarType::CustomClass, "UploadedFile" => VarType::UploadedFile, _ => VarType::String }
}

/// A declared type (`dataType`): its scalar type, the data struct it names, and whether it's a list.
pub(crate) fn declared_type(t: &Value) -> (VarType, String, bool) {
    let list = t.get("listType").is_some();
    let scalar = text_of(t, "scalarType").or_else(|| text_of(t, "listType.scalarType")).unwrap_or_default();
    let structure = text_of(t, "subType.dataStructIdentifier.name").or_else(|| text_of(t, "listType.subType.dataStructIdentifier.name")).unwrap_or_default();
    if scalar == "DataStruct" && !structure.is_empty() { return (VarType::DataType, structure, list); }
    // An enum's value: the enum's name with it.
    if scalar == "Enum" {
        if let Some(e) = text_of(t, "subType.enumIdentifier.name").or_else(|| text_of(t, "listType.subType.enumIdentifier.name")) { return (VarType::Enum, e, list); }
    }
    // A widget property passed to a component (« WidgetProperty » of a colour: the « Responsive Dashboard »'s nav
    // colours, written `Color?`); an icon stays its name.
    if scalar == "WidgetProperty" && text_of(t, "subType.widgetPropertyType").is_some_and(|w| w.ends_with("COLOR")) { return (VarType::Color, String::new(), list); }
    // A custom class: its class's name with it (`Message`, a code file's).
    if scalar == "CustomClass" {
        let class = text_of(t, "subType.customInterfaceIdentifier.name").or_else(|| text_of(t, "listType.subType.customInterfaceIdentifier.name")).unwrap_or_default();
        return (VarType::CustomClass, class, list);
    }
    (var_type(&scalar), String::new(), list)
}

/// The API groups (`api-group/id-<key>.yaml`: name, base URL) and their calls (`api-group-endpoint/`), with the
/// calls on their own (`api-endpoint/`): method, URL, headers, query parameters, body, variables and named JSON paths.
/// Before, none was read: the lists filled by a call (VocoStar's clones) had no source. Test values aren't kept (an
/// access token in VocoStar's).
fn api_calls(files: &BTreeMap<String, String>, project: &mut Project) {
    let mut groups: BTreeMap<String, String> = BTreeMap::new();
    for (path, text) in files.iter().filter(|(k, _)| k.starts_with("api-group/") && k.ends_with(".yaml") && k.matches('/').count() == 1) {
        let Ok(v) = crate::yaml_edit::to_json(text) else { continue };
        let Some(name) = text_of(&v, "identifier.name") else { continue };
        let key = text_of(&v, "identifier.key").unwrap_or_else(|| path.trim_start_matches("api-group/id-").trim_end_matches(".yaml").into());
        let headers = v.get("sharedSettings").and_then(|s| s.get("headers")).and_then(Value::as_array).cloned().unwrap_or_default()
            .iter().filter_map(|h| h.as_str().and_then(header)).collect();
        groups.insert(key, name.clone());
        if !project.api_groups.iter().any(|g| g.name == name) {
            project.api_groups.push(crate::schema::ApiGroup { name, base_url: text_of(&v, "baseUrl").unwrap_or_default(), headers });
        }
    }
    for (_, text) in files.iter().filter(|(k, _)| (k.contains("/api-group-endpoint/") || k.starts_with("api-endpoint/")) && k.ends_with(".yaml")) {
        let Ok(v) = crate::yaml_edit::to_json(text) else { continue };
        let Some(name) = text_of(&v, "identifier.name") else { continue };
        if project.api_calls.iter().any(|c| c.name == name) { continue; }
        let list = |key: &str| v.get(key).and_then(Value::as_array).cloned().unwrap_or_default();
        let variables: Vec<crate::schema::ApiVariable> = list("variables").iter().filter_map(|x| Some(crate::schema::ApiVariable {
            name: text_of(x, "identifier.name")?,
            ty: var_type(&text_of(x, "type").unwrap_or_default()),
            is_list: flag(x, "isList").unwrap_or(false),
            default: text_of(x, "value.inputValue.serializedValue").unwrap_or_default(),
            test: String::new(),
        })).collect();
        // The body names its variables « <name> », the rebuild « [name] » (as in the URL and headers).
        let mut body = text_of(&v, "body").unwrap_or_default();
        for x in &variables { body = body.replace(&format!("<{}>", x.name), &format!("[{}]", x.name)); }
        let call = crate::schema::ApiCall {
            name,
            group: text_of(&v, "groupIdentifier.key").and_then(|k| groups.get(&k).cloned()).unwrap_or_default(),
            method: text_of(&v, "callType").unwrap_or_else(|| "GET".into()),
            url: text_of(&v, "url").unwrap_or_default(),
            headers: list("headers").iter().filter_map(|h| h.as_str().and_then(header)).collect(),
            query: list("parameters").iter().filter_map(|x| Some(crate::schema::KeyValue {
                key: text_of(x, "identifier.name")?,
                value: format!("[{}]", text_of(x, "variableIdentifier.name")?),
            })).collect(),
            body_type: match text_of(&v, "bodyType").as_deref() { Some("JSON") => "JSON", Some("TEXT") => "Text", Some("X_WWW_FORM_URL_ENCODED") => "X-WWW-FORM-URL-ENCODED", Some("MULTIPART") => "Multipart", _ => "None" }.into(),
            body,
            variables,
            json_paths: list("jsonPathDefinitions").iter().filter_map(|x| Some(crate::schema::KeyValue { key: text_of(x, "identifier.name")?, value: text_of(x, "jsonPath.jsonPath")? })).collect(),
            private: flag(&v, "endpointSettings.makePrivate").unwrap_or(false),
            cache: flag(&v, "endpointSettings.cacheResults").unwrap_or(false),
            decode_json: !flag(&v, "endpointSettings.doNotDecodeJson").unwrap_or(false),
            escape: flag(&v, "endpointSettings.escapeVariablesInRequestBody").unwrap_or(true),
            streaming: flag(&v, "endpointSettings.isStreamingApi").unwrap_or(false),
            response_data_type: String::new(),
        };
        project.api_calls.push(call);
    }
}

/// The app's languages (`languages.yaml`: the list, the primary one, the one the builder shows) and the texts'
/// translations (`languages/translation/id-<key>.yaml`), keyed by their text in the primary language as the widgets
/// keep it (`localization::key`). Before, none was read: VocoStar (7 languages, 226 translated texts) came in English
/// only, its language page switching nothing.
fn languages(files: &BTreeMap<String, String>, project: &mut Project) {
    let Some(v) = yaml(files, "languages.yaml") else { return };
    let codes: Vec<String> = v.get("languages").and_then(Value::as_array).cloned().unwrap_or_default().iter()
        .filter_map(|l| text_of(l, "language")).collect();
    if codes.is_empty() { return; }
    let primary = text_of(&v, "primaryLanguage.language").filter(|c| codes.contains(c)).unwrap_or_else(|| codes[0].clone());
    let name = |code: &str| crate::languages::CATALOG.iter().find(|(c, _)| *c == code).map(|(_, n)| n.to_string()).unwrap_or_else(|| code.to_string());
    // The primary language first: the exported app falls back to it.
    let ordered: Vec<Vec<String>> = std::iter::once(&primary).chain(codes.iter().filter(|c| **c != primary)).map(|c| vec![c.clone(), name(c)]).collect();
    crate::settings::set_rows(project, "lang.list", &ordered);
    project.settings.insert("lang.default".into(), primary.clone());
    if let Some(display) = text_of(&v, "displayLanguage.language").filter(|c| codes.contains(c)) { project.settings.insert("lang.preview".into(), display); }
    let mut rows = vec![];
    for (_, text) in files.iter().filter(|(k, _)| k.starts_with("languages/translation/") && k.ends_with(".yaml")) {
        let Ok(t) = crate::yaml_edit::to_json(text) else { continue };
        let all: Vec<(String, String)> = t.get("translations").and_then(Value::as_array).cloned().unwrap_or_default().iter()
            .filter_map(|x| Some((text_of(x, "language.language")?, text_of(x, "text")?))).collect();
        let Some((_, source)) = all.iter().find(|(c, _)| *c == primary).filter(|(_, s)| !s.trim().is_empty()) else { continue };
        let key = crate::localization::key(source);
        for (code, translated) in all.iter().filter(|(c, t)| *c != primary && !t.trim().is_empty()) {
            let row = vec![key.clone(), code.clone(), translated.clone()];
            if !rows.contains(&row) { rows.push(row); }
        }
    }
    if !rows.is_empty() { crate::settings::set_rows(project, "lang.translations", &rows); }
}

/// « Authorization: Bearer [token] » as a header's name and value.
fn header(line: &str) -> Option<crate::schema::KeyValue> {
    let (key, value) = line.split_once(':')?;
    Some(crate::schema::KeyValue { key: key.trim().into(), value: value.trim().into() })
}

/// A field of a generated list's item (FlutterFlow's GENERATOR_VARIABLE, its struct fields in `operations`):
/// « item@<the list's key>.<field>.<field> », bound to that list's item once the list is built (`Reader::node`). None
/// for another operation on it.
fn item_binding(var: &Value, ty: VarType) -> Option<Binding> {
    let key = text_of(var, "nodeKeyRef.key")?;
    let mut name = format!("item@{key}");
    for op in var.get("operations").and_then(Value::as_array).cloned().unwrap_or_default() {
        name = format!("{name}.{}", text_of(&op, "accessDataStructField.fieldIdentifier.name")?);
    }
    let mut b = Binding::new(Source::DynamicItem, name);
    b.ty = Some(ty);
    Some(b)
}

/// The values a widget's backend query is given (its reference, search, filters' values, arguments).
fn query_inputs(n: &mut Node) -> Vec<&mut Input> {
    let Some(q) = n.inspector.backend.as_mut() else { return vec![] };
    let mut v: Vec<&mut Input> = vec![&mut q.reference, &mut q.search];
    v.extend(q.filters.iter_mut().map(|f| &mut f.value));
    v.extend(q.arguments.values_mut());
    v
}

/// A binding and the variables of its arguments, deep (a custom function's arguments).
/// A generated list whose items couldn't be read (`ff_import_actions::RAW_GENERATOR`): the fields its template bound
/// to its item go back to their labels, as those of a list this reader can't generate (no item exists in the code).
pub(crate) fn unbind_items(list: &mut Node) {
    let id = list.id;
    let ours = |b: &Binding| b.source == Source::DynamicItem && b.page == Some(id);
    for child in list.children.iter_mut() {
        child.walk_mut(&mut |c| {
            c.props.bindings.retain(|_, b| { let mut uses = false; each_binding(b, &mut |b| uses |= ours(b)); !uses });
            for (name, input) in c.inspector.component_arguments.iter_mut() {
                let mut uses = false;
                if let Some(b) = input.variable.as_deref_mut() { each_binding(b, &mut |b| uses |= ours(b)); }
                if uses {
                    input.variable = None;
                    if input.value.is_empty() && input.ty == VarType::String { input.value = format!("[{name}]"); }
                }
            }
        });
    }
}

fn each_binding(b: &mut Binding, f: &mut dyn FnMut(&mut Binding)) {
    f(b);
    for input in b.args.values_mut() {
        if let Some(inner) = input.variable.as_deref_mut() { each_binding(inner, f); }
    }
}

/// A global property (FlutterFlow's `globalProperties.property`) by the name the variable sources give it (the widgets'
/// values and the actions' read the same list).
pub(crate) fn global_property(property: &str) -> Option<&'static str> {
    Some(match property {
        "CURRENT_TIMESTAMP" | "CURRENT_TIME" => "Current Time",
        "IS_ANDROID" => "Is Android",
        "IS_IOS" => "Is iOS",
        "IS_WEB" => "Is Web",
        "IS_DARK_MODE" | "DARK_MODE" => "Is Dark Mode",
        "IS_LIGHT_MODE" | "LIGHT_MODE" => "Is Light Mode",
        "SCREEN_WIDTH" | "FRACTION_SCREEN_WIDTH" => "Screen Width",
        "SCREEN_HEIGHT" | "FRACTION_SCREEN_HEIGHT" => "Screen Height",
        "IS_KEYBOARD_VISIBLE" => "Is On-Screen Keyboard Visible",
        "CURRENT_DEVICE_LOCATION" => "Current Device Location",
        "IS_USER_LOGGED_IN" => "Is User Logged In",
        "LINK_TO_CURRENT_PAGE" => "Link To Current Page",
        "CURRENT_ROUTE" => "Current Route Path",
        _ => return None,
    })
}

/// A component's or page's parameters (`params:` with identifier, default and data type), in the order the file
/// declares them (`text`, the file's YAML: FlutterFlow lists them so in the instance's panel and its generated class; the
/// parsed map is sorted by key). A parameter is required when its type is non-nullable (the panel's red *).
fn parameters(meta: &Value, text: Option<&str>) -> Vec<Variable> {
    let Some(Value::Object(params)) = meta.get("params") else { return vec![] };
    let order = text.map(|t| crate::yaml_edit::key_order(t, "params")).unwrap_or_default();
    let mut entries: Vec<(&String, &Value)> = params.iter().collect();
    entries.sort_by_key(|(k, _)| order.iter().position(|o| o == *k).unwrap_or(usize::MAX));
    entries.into_iter().map(|(_, v)| v).filter_map(|v| {
        let name = text_of(v, "identifier.name")?;
        // Its type as declared: a list's item type (`listType.scalarType`), a data struct's or an enum's name.
        let (ty, structure, list) = declared_type(v.get("dataType").unwrap_or(&Value::Null));
        let mut var = Variable::new(&name, ty, &text_of(v, "defaultValue.serializedValue").unwrap_or_default());
        var.is_list = list;
        var.data_type = structure;
        var.required = flag(v, "dataType.nonNullable").unwrap_or(false);
        // An Action parameter's arguments (`nestedParams`; an older component's `actionParamsValue`): the callback
        // given to an instance takes them (Fitness Onboarding's onDrag(delta)), its actions read them.
        if ty == VarType::Action {
            let nested = v.pointer("/dataType/nestedParams").or_else(|| v.pointer("/actionParamsValue/inputValue")).and_then(Value::as_array).cloned().unwrap_or_default();
            var.action_args = nested.iter().filter_map(|n| {
                let (ty, structure, list) = declared_type(n.get("dataType").unwrap_or(&Value::Null));
                let mut arg = Variable::new(&text_of(n, "identifier.name")?, ty, "");
                arg.is_list = list;
                arg.data_type = structure;
                arg.required = flag(n, "dataType.nonNullable").unwrap_or(false);
                Some(arg)
            }).collect();
        }
        Some(var)
    }).collect()
}

/// A page's or component's state variables (`classModel.stateFields`: name, type, default). They weren't read: the
/// lists and texts reading them (VocoStar's « selectMenu ») named variables the export didn't declare.
fn state_fields(meta: &Value) -> Vec<Variable> {
    let Some(Value::Array(fields)) = at(meta, "classModel.stateFields") else { return vec![] };
    fields.iter().filter_map(|f| {
        let name = text_of(f, "parameter.identifier.name")?;
        let (ty, structure, list) = declared_type(at(f, "parameter.dataType").unwrap_or(&Value::Null));
        let mut var = Variable::new(&name, ty, &text_of(f, "parameter.defaultValue.serializedValue").unwrap_or_default());
        var.data_type = structure;
        var.is_list = list;
        Some(var)
    }).collect()
}

// ---------------------------------------------------------------- widgets

struct Reader<'a> {
    files: &'a BTreeMap<String, String>,
    /// The original's component key → the imported component's id.
    components: HashMap<String, u64>,
    /// Each imported component's parameters, to type the values an instance passes.
    parameters: HashMap<u64, Vec<Variable>>,
    /// Each component's parameters by key: (name, type).
    parameter_keys: HashMap<u64, HashMap<String, (String, VarType)>>,
    kinds: HashMap<&'static str, Kind>,
    /// The theme's text styles' colours ("Label Medium" → its colour).
    style_colours: HashMap<String, ColorRef>,
    /// The project's image and animation files found on this computer, by file name.
    assets: HashMap<String, String>,
    /// Each page's id, by its Scaffold key (given before the pages are read, for navigations).
    page_ids: HashMap<String, u64>,
    /// App state fields' names by key (localStateUpdate names them by key).
    state_keys: HashMap<String, String>,
    /// The app state fields' names: an old reference names no kind of state (`code_of`).
    app_state_names: std::collections::HashSet<String>,
    /// Every page's and component's state fields' names (`local_name`).
    class_state_names: std::collections::HashSet<String>,
    /// Each page's and component's state fields' names by (its key, the field's key) (`local_name`).
    class_state_keys: HashMap<(String, String), String>,
    /// App, page and component state fields' types by name (a comparison with FlutterFlow's empty value, `{}`, is one
    /// with the type's default: `userPremium == false`).
    state_types: HashMap<String, VarType>,
    /// Each widget's id by its key: its actions are read once the whole project is (`ff_import_actions`).
    widget_keys: HashMap<String, u64>,
    report: Report,
    /// The project's uploaded files downloaded from FlutterFlow's storage, by their path.
    fetched: HashMap<String, String>,
    /// The action blocks', app events', query caches' and data structs' names by key (ff_import_data).
    data_keys: crate::ff_import_data::Keys,
    /// Backend queries read.
    queries: usize,
    /// A marketplace template's files in the local cache, by reference (`cached_assets`).
    cached: HashMap<String, String>,
    /// The cached files the import used, in order: listed in the project's Media.
    used: std::cell::RefCell<Vec<String>>,
}

/// The project's files (images, animations) beside the archive: the archive doesn't carry them,
/// but a FlutterFlow code export or the files themselves often sit next to it. Found by name.
fn asset_index(archive: Option<&Path>) -> HashMap<String, String> {
    let mut found = HashMap::new();
    let Some(base) = archive.and_then(Path::parent) else { return found };
    let mut stack = vec![(base.to_path_buf(), 0)];
    let mut seen = 0;
    while let Some((dir, depth)) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            seen += 1;
            if seen > 40_000 { return found; }
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') || matches!(name.as_str(), "node_modules" | "build" | "Pods" | ".dart_tool" | "ios" | "android" | "macos" | "windows" | "linux") { continue; }
            if path.is_dir() { if depth < 4 { stack.push((path, depth + 1)); } continue; }
            let lower = name.to_lowercase();
            if [".png", ".jpg", ".jpeg", ".gif", ".webp", ".svg", ".json", ".riv", ".ttf", ".otf"].iter().any(|e| lower.ends_with(e)) {
                found.entry(name).or_insert_with(|| path.to_string_lossy().to_string());
            }
        }
    }
    found
}

/// FlutterFlow keeps a project's uploaded files at storage.googleapis.com under this bucket, by
/// their path ("projects/<id>/assets/<key>/<name>"; checked: VocoStar's process.json, logoVocostar.png).
const FF_ASSET_BUCKET: &str = "https://storage.googleapis.com/flutterflow-io-6f20.appspot.com/";

/// Every uploaded file the archive names ("projects/<id>/assets/<key>/<name>").
fn referenced_assets(files: &BTreeMap<String, String>) -> std::collections::BTreeSet<String> {
    let mut out = std::collections::BTreeSet::new();
    for text in files.values() {
        let mut rest = text.as_str();
        while let Some(i) = rest.find("projects/") {
            let tail = &rest[i..];
            // A path ends with its quote or its line (a font's name may hold spaces: « Cera Pro Medium.otf »).
            let end = tail.find(|c: char| c == '"' || c == '\'' || c == '\n' || c == '\r' || c == '\\').unwrap_or(tail.len());
            let path = tail[..end].trim_end();
            let parts: Vec<&str> = path.split('/').collect();
            if parts.len() >= 5 && parts[2] == "assets" && !parts[4].is_empty() && !path.contains("..") { out.insert(path.to_string()); }
            rest = &tail[end.max(1)..];
        }
    }
    out
}

/// The project's uploaded files on this computer: each downloaded once from FlutterFlow's storage
/// into the user's cache (path → file), so the canvas shows the project's own pictures, animations
/// and fonts even when they aren't beside the archive. Files that can't be fetched are left out.
fn fetch_assets(paths: &std::collections::BTreeSet<String>) -> HashMap<String, String> {
    let mut out = HashMap::new();
    if cfg!(test) || std::env::var_os("FULLAPP_NO_ASSET_DOWNLOAD").is_some() { return out; }
    let Some(home) = std::env::var_os("HOME") else { return out };
    let root = Path::new(&home).join("Library/Caches/fullapp/flutterflow-assets");
    for path in paths {
        let file = root.join(path);
        if !file.metadata().is_ok_and(|m| m.len() > 0) {
            let Some(dir) = file.parent() else { continue };
            if std::fs::create_dir_all(dir).is_err() { continue; }
            let url = format!("{FF_ASSET_BUCKET}{}", path.split('/').map(|p| p.replace(' ', "%20")).collect::<Vec<_>>().join("/"));
            let Ok(response) = fullapp_kit::http::get_https_asset(&url, std::time::Duration::from_secs(60)) else { continue };
            let Ok(response) = response.error_for_status() else { continue };
            if fullapp_kit::http::write_limited(response, &file, 256 * 1024 * 1024).is_err() {
                continue;
            }
        }
        out.insert(path.clone(), file.to_string_lossy().to_string());
    }
    out
}

/// A reference to a file as `marketplace_import::assets` keys it: trimmed, the storage bucket's own files as
/// « projects/… » (percent-decoded), web addresses as written.
pub(crate) fn asset_reference(path: &str) -> String {
    if path.starts_with("data:") { return path.to_string(); }
    let path = path.trim().trim_end_matches('\\').trim();
    match path.strip_prefix(FF_ASSET_BUCKET).or_else(|| (path.starts_with("projects/") || path.starts_with("teams/")).then_some(path)) {
        Some(rest) => {
            let b = rest.as_bytes();
            let mut out = Vec::with_capacity(b.len());
            let mut i = 0;
            while i < b.len() {
                let hex = |c: u8| (c as char).to_digit(16).map(|d| d as u8);
                if let (b'%', Some(Some(hi)), Some(Some(lo))) = (b[i], b.get(i + 1).map(|c| hex(*c)), b.get(i + 2).map(|c| hex(*c))) {
                    out.push(hi << 4 | lo);
                    i += 3;
                    continue;
                }
                out.push(b[i]);
                i += 1;
            }
            String::from_utf8_lossy(&out).to_string()
        }
        None => path.to_string(),
    }
}

/// The marketplace's cache of the templates' files (`<cache>/index.json`: reference → file, written by
/// marketplace_import::assets): each reference with its file on this computer, those present only. The cache is
/// `assets`, else `$FULLAPP_TEMPLATE_ASSETS`.
fn cached_assets(assets: Option<&Path>) -> HashMap<String, String> {
    let dir = assets.map(Path::to_path_buf).or_else(|| std::env::var_os("FULLAPP_TEMPLATE_ASSETS").map(std::path::PathBuf::from));
    let Some(dir) = dir else { return HashMap::new() };
    let Some(index) = std::fs::read_to_string(dir.join("index.json")).ok().and_then(|t| serde_json::from_str::<HashMap<String, String>>(&t).ok()) else { return HashMap::new() };
    index.into_iter().filter(|(_, file)| !file.contains("..")).map(|(r, file)| (r, dir.join(file)))
        .filter(|(_, file)| file.is_file()).map(|(r, file)| (r, file.to_string_lossy().to_string())).collect()
}

impl Reader<'_> {
    /// The state variable (app, page or component state) a value reads, by its key: a reference keeps the name the
    /// variable had when it was made (VocoStar's « menu » list reads « appCategory », renamed « appMenu »: the export
    /// didn't compile).
    /// The kind of state a reference reads (`stateVariableType`): an old one names none (FlutterFlow's former « Local
    /// State »): the app state's when it has that field (ShopApp's cart, searchonof).
    fn state_kind(&self, var: &Value) -> Option<String> {
        text_of(var, "baseVariable.localState.stateVariableType").or_else(|| self.local_name(var).filter(|n| self.app_state_names.contains(n)).map(|_| "APP_STATE".to_string()))
    }

    /// A state field's name: by its key (a field renamed since), unless the name the reference keeps is a field's
    /// already (a key is the same in a page and its copy: Converto's Language page reads its « language », whose key
    /// another page's « type » has).
    fn local_name(&self, var: &Value) -> Option<String> {
        // By its key in the page or component it is the state of (`nodeKeyRef`): a field renamed keeps its old name in
        // the references (Huber Eats' RateCourier read « selected », now « selectedLike »), and a copied page shares
        // its keys with the original.
        let field_key = text_of(var, "baseVariable.localState.fieldIdentifier.key");
        if let (Some(class), Some(key)) = (text_of(var, "nodeKeyRef.key"), field_key.as_ref()) {
            if let Some(n) = self.class_state_keys.get(&(class, key.clone())) { return Some(n.clone()); }
        }
        let named = text_of(var, "baseVariable.localState.fieldIdentifier.name");
        if let Some(n) = named.as_ref().filter(|n| self.class_state_names.contains(*n) || self.app_state_names.contains(*n)) { return Some(n.clone()); }
        text_of(var, "baseVariable.localState.fieldIdentifier.key").and_then(|k| self.state_keys.get(&k).cloned()).or(named)
    }

    /// A custom widget's parameters (key, name) in their order, from its definition (`custom-widgets/id-*.yaml`).
    fn custom_widget_parameters(&self, name: &str) -> Vec<(String, String)> {
        self.files.iter().filter(|(path, _)| path.starts_with("custom-widgets/id-") && path.ends_with(".yaml") && !path["custom-widgets/".len()..].contains('/'))
            .filter_map(|(path, _)| yaml(self.files, path)).find(|f| text_of(f, "identifier.name").as_deref() == Some(name))
            .and_then(|f| f.get("parameters").and_then(Value::as_array).cloned())
            .unwrap_or_default().iter()
            .filter_map(|p| Some((text_of(p, "identifier.key").unwrap_or_default(), text_of(p, "identifier.name")?))).collect()
    }

    /// A value as FlutterFlow's panel describes it (03b-…-generate-dynamic-children.png: « Sorted appMenu → List
    /// Contains Item by Item in List → menu_index »): the variable's name (an app state field by its current name, the
    /// item of a list « <list> item », « Item in List » inside a filter or a sort), then its operations: a field « →
    /// name », a filter by its condition's last step, « Sorted … by <key> ».
    fn describe_variable(&self, v: &Value) -> Option<String> {
        let v = v.get("variable").unwrap_or(v);
        if let Some(input) = v.get("inputValue") { return Some(format!("'{}'", text_of(input, "serializedValue").unwrap_or_default())); }
        let mut text = match text_of(v, "source")?.as_str() {
            "LOCAL_STATE" => self.local_name(v)?,
            "WIDGET_CLASS_PARAMETER" => text_of(v, "baseVariable.widgetClass.paramIdentifier.name")?,
            "LIST_MAP" => "Item in List".into(),
            "GENERATOR_VARIABLE" => format!("{} item", text_of(v, "nodeKeyRef.key").and_then(|k| self.generator_name(&k)).unwrap_or_else(|| "List".into())),
            "API_CALL" => "API Response".into(),
            "FUNCTION_CALL" => match text_of(v, "functionCall.customFunction.name") { Some(name) => format!("{name}(a)"), None => "Code Expression".into() },
            other => words(other),
        };
        let mut sorted = None;
        for op in v.get("operations").and_then(Value::as_array).cloned().unwrap_or_default() {
            if let Some(field) = text_of(&op, "accessDataStructField.fieldIdentifier.name") { text = format!("{text} → {field}"); }
            else if op.get("listContains").is_some() { text = format!("{text} → List Contains Item"); }
            else if let Some(condition) = at(&op, "listWhereOperation.conditionVariable") {
                // The filter by what its condition ends with (« List Contains Item »).
                let shown = self.describe_variable(condition).unwrap_or_default();
                text = format!("{text} → {}", shown.rsplit(" → ").next().unwrap_or("Filtered"));
            } else if let Some(key) = at(&op, "listSortOperation.sortKey") {
                sorted = self.describe_variable(key);
            } else if let Some(o) = op.as_object().and_then(|o| o.keys().next().cloned()) {
                text = format!("{text} → {}", words(&o.chars().flat_map(|c| if c.is_uppercase() { vec!['_', c] } else { c.to_uppercase().collect() }).collect::<String>()));
            }
        }
        Some(match sorted { Some(key) => format!("Sorted {text} by {key}"), None => text })
    }

    /// A custom function's arguments' names in their order, from its definition (`custom-functions/id-*.yaml`).
    fn custom_function_arguments(&self, name: &str) -> Vec<String> {
        self.files.iter().filter(|(path, _)| path.starts_with("custom-functions/id-") && path.ends_with(".yaml") && !path["custom-functions/".len()..].contains('/'))
            .filter_map(|(path, _)| yaml(self.files, path)).find(|f| text_of(f, "identifier.name").as_deref() == Some(name))
            .and_then(|f| f.get("arguments").and_then(Value::as_array).cloned())
            .unwrap_or_default().iter().filter_map(|a| text_of(a, "identifier.name")).collect()
    }

    /// The types of a custom function's arguments, in order (`custom-functions/id-<key>.yaml`).
    fn custom_function_types(&self, name: &str) -> Vec<VarType> {
        self.files.iter().filter(|(path, _)| path.starts_with("custom-functions/id-") && path.ends_with(".yaml") && !path["custom-functions/".len()..].contains('/'))
            .filter_map(|(path, _)| yaml(self.files, path)).find(|f| text_of(f, "identifier.name").as_deref() == Some(name))
            .and_then(|f| f.get("arguments").and_then(Value::as_array).cloned())
            .unwrap_or_default().iter().map(|a| { let (ty, _, list) = declared_type(a.get("dataType").unwrap_or(&Value::Null)); if list { VarType::String } else { ty } }).collect()
    }

    /// The name a widget gives its generated children ("generatorVariable.identifier.name").
    fn generator_name(&self, key: &str) -> Option<String> {
        let suffix = format!("/id-{key}.yaml");
        let path = self.files.keys().find(|p| p.ends_with(&suffix))?;
        text_of(&yaml(self.files, path)?, "generatorVariable.identifier.name")
    }

    /// A FlutterFlow value (a variable with its operations, a function call: condition, combination, conditional value,
    /// text joined from parts, a literal) as a `code_expr` expression, the variables it reads put in `args` (name →
    /// variable). `lambda` names the item of the list being filtered or sorted (FlutterFlow's LIST_MAP). None when it
    /// uses something the rebuild can't compute (an API response, a custom function, another operation).
    fn code_of(&self, v: &Value, owner: Option<u64>, lambda: Option<&str>, args: &mut BTreeMap<String, Input>) -> Option<String> {
        let quote = |t: &str| format!("'{}'", t.replace('\\', "\\\\").replace('\'', "\\'"));
        if let Some(input) = v.get("inputValue") {
            return Some(quote(&text_of(input, "serializedValue").or_else(|| input.as_str().map(str::to_string)).unwrap_or_default()));
        }
        let v = v.get("variable").unwrap_or(v);
        let arg = |args: &mut BTreeMap<String, Input>, name: &str, b: Binding| -> String {
            let key: String = format!("v_{}", name.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect::<String>());
            args.entry(key.clone()).or_insert(Input { ty: VarType::Json, value: String::new(), variable: Some(Box::new(b)) });
            key
        };
        let mut code = match text_of(v, "source")?.as_str() {
            // A field of a component's state read from outside it (`child_state`).
            "LOCAL_STATE" if self.child_state(v, owner).is_some() => {
                let name = self.local_name(v).unwrap_or_else(|| "state".into());
                arg(args, &format!("{name}_state"), self.child_state(v, owner)?)
            }
            "LOCAL_STATE" => {
                let name = self.local_name(v)?;
                let b = match self.state_kind(v).as_deref() {
                    Some("APP_STATE") => Binding::new(Source::AppState, &name),
                    Some("WIDGET_CLASS_STATE") => match owner {
                        Some(component) => { let mut b = Binding::new(Source::ComponentState, &name); b.page = Some(component); b }
                        None => Binding::new(Source::PageState, &name),
                    },
                    _ => return None,
                };
                arg(args, &name, b)
            }
            "WIDGET_CLASS_PARAMETER" => {
                let (name, _) = self.parameter_of(v, owner)?;
                let b = match owner {
                    Some(component) => { let mut b = Binding::new(Source::ComponentParameter, &name); b.page = Some(component); b }
                    None => Binding::new(Source::PageParameter, &name),
                };
                arg(args, &name, b)
            }
            // A global property (Is Dark Mode, Is Web…): FinWallet's logos, one for each mode.
            "GLOBAL_PROPERTIES" => {
                let name = global_property(&text_of(v, "baseVariable.globalProperties.property")?)?;
                let mut b = Binding::new(Source::Global, name);
                b.ty = Some(if name.starts_with("Is ") { VarType::Boolean } else { VarType::String });
                arg(args, name, b)
            }
            "LIST_MAP" => lambda?.to_string(),
            // The item of a list around this one: bound once that list is built (`node`).
            "GENERATOR_VARIABLE" => {
                let key = text_of(v, "nodeKeyRef.key")?;
                arg(args, &format!("item_{key}"), Binding::new(Source::DynamicItem, format!("item@{key}")))
            }
            "FUNCTION_CALL" => {
                let call = v.get("functionCall")?;
                if let Some(cv) = call.get("conditionalValue") {
                    // Its values of the type it returns: a typed « false » is a Boolean, not a text (a visibility
                    // read 'false' and didn't compile: Huber Eats' PickHowToPay).
                    // (A code expression of its own language, crate::code_expr: a typed literal unquoted.)
                    let typed = |code: String| {
                        let literal = code.strip_prefix('\'').and_then(|c| c.strip_suffix('\'')).map(str::to_string);
                        match (text_of(cv, "returnParameter.dataType.scalarType").as_deref(), literal) {
                            (Some("Boolean"), Some(l)) if l == "true" || l == "false" => l,
                            (Some("Integer" | "Double"), Some(l)) if l.trim().parse::<f64>().is_ok() => l.trim().to_string(),
                            _ => code,
                        }
                    };
                    let mut out = typed(self.code_of(cv.get("elseValue")?, owner, lambda, args)?);
                    for case in cv.get("ifConditionalValues")?.as_array()?.iter().rev() {
                        let c = self.code_of(case.get("condition")?, owner, lambda, args)?;
                        let value = typed(self.code_of(case.get("value")?, owner, lambda, args)?);
                        out = format!("({c} ? {value} : {out})");
                    }
                    out
                } else if call.get("stringInterpolation").is_some() {
                    let parts: Option<Vec<String>> = call.get("values")?.as_array()?.iter().map(|part| self.code_of(part, owner, lambda, args)).collect();
                    format!("({})", parts?.join(" + "))
                } else if let Some(op) = text_of(call, "combineConditions.operator") {
                    let parts: Option<Vec<String>> = call.get("values")?.as_array()?.iter().map(|part| self.code_of(part, owner, lambda, args)).collect();
                    format!("({})", parts?.join(if op == "OR_OP" { " || " } else { " && " }))
                } else {
                    // FlutterFlow's empty value (`inputValue: {}`) is the default of the other side's type (VocoStar
                    // MenuBottom's « userPremium == false »).
                    let parts = call.get("values")?.as_array()?.clone();
                    let empty = |x: &Value| x.get("inputValue").and_then(Value::as_object).is_some_and(|o| o.is_empty());
                    let default = parts.first().and_then(|first| self.type_of(first, owner)).map(|ty| match ty {
                        VarType::Boolean => "false", VarType::Integer | VarType::Double => "0", _ => "''",
                    });
                    let values: Option<Vec<String>> = parts.iter().map(|part| match default {
                        Some(d) if empty(part) => Some(d.to_string()),
                        _ => self.code_of(part, owner, lambda, args),
                    }).collect();
                    let values = values?;
                    let (a, b) = (values.first()?, values.get(1));
                    match (text_of(call, "condition.relation")?.as_str(), b) {
                        ("EQUAL_TO", Some(b)) => format!("({a} == {b})"),
                        ("NOT_EQUAL_TO", Some(b)) => format!("({a} != {b})"),
                        ("LESS_THAN", Some(b)) => format!("({a} < {b})"),
                        ("LESS_THAN_OR_EQUAL_TO", Some(b)) => format!("({a} <= {b})"),
                        ("GREATER_THAN", Some(b)) => format!("({a} > {b})"),
                        ("GREATER_THAN_OR_EQUAL_TO", Some(b)) => format!("({a} >= {b})"),
                        ("EXISTS_AND_NON_EMPTY", _) => format!("({a} != '' && {a} != 'null' && {a} != '[]')"),
                        ("DOES_NOT_EXIST_OR_IS_EMPTY", _) => format!("({a} == '' || {a} == 'null' || {a} == '[]')"),
                        _ => return None,
                    }
                }
            }
            _ => return None,
        };
        // The items' name in a lambda nested in another: e, e2, e3…
        let inner = match lambda { None => "e".to_string(), Some(l) => format!("{l}2") };
        for op in v.get("operations").and_then(Value::as_array).cloned().unwrap_or_default() {
            if let Some(field) = text_of(&op, "accessDataStructField.fieldIdentifier.name") {
                code = format!("{code}.{field}");
            } else if let Some(path) = text_of(&op, "jsonPathOperation.jsonPath") {
                // A field of a JSON value by a plain path (« $.variation_items », « $.a.b »).
                let fields: Vec<&str> = path.trim_start_matches('$').trim_start_matches('.').split('.').collect();
                if fields.iter().any(|f| f.is_empty() || !f.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') || f.starts_with(|c: char| c.is_ascii_digit())) { return None; }
                for f in fields { code = format!("{code}.{f}"); }
            } else if let Some(cond) = op.get("listWhereOperation").and_then(|w| w.get("conditionVariable")) {
                let c = self.code_of(cond, owner, Some(&inner), args)?;
                code = format!("{code}.where({inner} => {c})");
            } else if let Some(sort) = op.get("listSortOperation") {
                let key = self.code_of(sort.get("sortKey")?, owner, Some(&inner), args)?;
                let desc = sort.get("descending").and_then(Value::as_bool).unwrap_or(false) || text_of(sort, "sortOrder").as_deref() == Some("DESCENDING");
                code = format!("{code}.{}({inner} => {key})", if desc { "sortByDesc" } else { "sortBy" });
            } else if let Some(unique) = op.get("listUniqueOperation") {
                let key = self.code_of(unique.get("uniqueKey")?, owner, Some(&inner), args)?;
                code = format!("{code}.uniqueBy({inner} => {key})");
            } else if let Some(contains) = op.get("listContains") {
                let element = self.code_of(contains.get("element")?, owner, lambda, args)?;
                code = format!("{code}.contains({element})");
            } else if op.get("negate").is_some() {
                code = format!("!({code})");
            } else if let Some(m) = op.get("listMapOperation").and_then(|m| m.get("listMapVariable")) {
                // Each item mapped to itself (FlutterFlow writes it for a list of structs it shows as they are): the list.
                let identity = text_of(m, "source").as_deref() == Some("LIST_MAP") && m.get("operations").is_none_or(|o| o.as_array().is_some_and(|a| a.is_empty()));
                if !identity { return None; }
            } else {
                return None;
            }
        }
        Some(code)
    }

    /// The type of a variable a value reads without operations: a state field's, a component parameter's.
    fn type_of(&self, v: &Value, owner: Option<u64>) -> Option<VarType> {
        let var = v.get("variable").unwrap_or(v);
        if var.get("operations").and_then(Value::as_array).is_some_and(|o| !o.is_empty()) { return None; }
        match text_of(var, "source")?.as_str() {
            "LOCAL_STATE" => self.state_types.get(&self.local_name(var)?).copied(),
            "WIDGET_CLASS_PARAMETER" => self.parameter_of(var, owner).map(|(_, ty)| ty),
            _ => None,
        }
    }

    /// A widget's backend query (« databaseRequest »): calling an API (VocoStar's clones), kept with the values passed to
    /// the call, what reads its response (« query@<key> ») pointed at it; or another backend query (Firestore,
    /// Supabase, SQLite, Algolia, a document: ff_import_data).
    fn read_query(&mut self, n: &mut Node, file: &Value, key: &str, owner: Option<u64>) {
        if let Some(call) = file.get("databaseRequest").and_then(|d| d.get("apiCall")) {
            if let Some(source) = text_of(call, "endpointIdentifier.name") {
                let mut arguments = BTreeMap::new();
                for x in call.get("variables").and_then(Value::as_array).cloned().unwrap_or_default() {
                    let Some(name) = text_of(&x, "variableIdentifier.name") else { continue };
                    let declared = VarType::String;
                    if let Some(input) = x.get("variable").and_then(|var| self.passed_variable(var, owner, declared)) { arguments.insert(name, input); }
                    else if let Some(value) = text_of(&x, "inputValue.serializedValue") { arguments.insert(name, Input::literal(declared, value)); }
                }
                let request = file.get("databaseRequest").cloned().unwrap_or(Value::Null);
                let cache = crate::ff_import_data::query_cache(&request, &self.data_keys.clone(), &mut |v| self.passed_value(v, owner));
                n.inspector.backend = Some(crate::inspector::BackendQuery { kind: crate::inspector::QueryKind::Api, source, arguments, cache, ..Default::default() });
                let (id, placeholder) = (n.id, format!("query@{key}"));
                for child in n.children.iter_mut() {
                    child.walk_mut(&mut |c| {
                        let mut point = |b: &mut Binding| if b.source == Source::BackendQuery && b.name == placeholder { b.name = format!("query{id}"); b.page = Some(id); };
                        c.props.bindings.values_mut().for_each(&mut point);
                        if let Some(b) = c.inspector.dynamic.as_mut().and_then(|d| d.value.as_mut()) { point(b); }
                    });
                }
            }
        }
        // Another backend query (Firestore, Supabase, SQLite, Algolia, a document): ff_import_data.
        if let Some(request) = file.get("databaseRequest").filter(|d| d.get("apiCall").is_none()) {
            let keys = self.data_keys.clone();
            if let Some(query) = crate::ff_import_data::backend_query(request, &keys, &mut |v| self.passed_value(v, owner)) { n.inspector.backend = Some(query); }
        }
    }

    /// What FlutterFlow shows around a widget's backend query and its generated list: the Query Loading Widget
    /// (« queryLoadingWidget.loadingWidget »: an image or a component instead of the progress indicator, its padding,
    /// centred or not) and the Empty List Widget (« emptyListWidget », when « show »): a ListView's or a StaggeredView's
    /// own (`ListViewSettings::show_empty`, its image or component with the values given to the component's parameters
    /// and its size), another list's on its query (`BackendQuery::empty`).
    fn query_widgets(&mut self, n: &mut Node, file: &Value) {
        let props = file.get("props").cloned().unwrap_or(Value::Null);
        if let Some(q) = props.get("queryLoadingWidget") {
            let loading = q.get("loadingWidget").and_then(|l| self.query_widget(l, q));
            if let (Some(w), Some(b)) = (loading, n.inspector.backend.as_mut()) { b.loading = w; }
        }
        let Some(e) = props.get("emptyListWidget").filter(|e| flag(e, "show") == Some(true)) else { return };
        if matches!(n.kind, Kind::ListView | Kind::StaggeredView) {
            let image = e.get("image").and_then(|i| text_of(i, "pathValue.inputValue").filter(|p| !p.trim().is_empty()).map(|p| (self.asset(&p), i.clone())));
            let component = text_of(e, "componentClassNodeKeyRef.key").and_then(|k| self.components.get(&k).copied());
            let args = component.map(|c| self.empty_list_arguments(c, e)).unwrap_or_default();
            let lv = n.props.list_view_mut();
            match (image, component) {
                (Some((path, i)), _) => {
                    lv.empty_kind = "Image".into();
                    lv.empty_image = path;
                    lv.empty_width = num(&i, "dimensions.width.pixelsValue.inputValue").filter(|x| x.is_finite());
                    lv.empty_height = num(&i, "dimensions.height.pixelsValue.inputValue").filter(|x| x.is_finite());
                }
                (None, Some(c)) => {
                    lv.empty_kind = String::new();
                    lv.empty_component = c;
                    lv.empty_args = args;
                    lv.empty_width = num(e, "componentDimensions.width.pixelsValue.inputValue").filter(|x| x.is_finite());
                    lv.empty_height = num(e, "componentDimensions.height.pixelsValue.inputValue").filter(|x| x.is_finite());
                }
                (None, None) => return,
            }
            lv.show_empty = true;
            lv.empty_center = flag(e, "center") == Some(true);
        } else if let Some(w) = self.query_widget(e, e) {
            if let Some(b) = n.inspector.backend.as_mut() { b.show_empty = true; b.empty = w; }
        }
    }

    /// A Query Loading or Empty List Widget (`w`, with `outer` holding its « center »): an image (asset or network,
    /// its width) or a component, with its padding. None for FlutterFlow's progress indicator or nothing usable.
    fn query_widget(&self, w: &Value, outer: &Value) -> Option<crate::inspector::QueryWidget> {
        let mut q = crate::inspector::QueryWidget::default();
        if let Some(img) = w.get("image").filter(|i| i.is_object()) {
            let path = text_of(img, "pathValue.inputValue").filter(|p| !p.trim().is_empty())?;
            q.kind = "Image".into();
            let network = text_of(img, "type").is_some_and(|t| t.contains("NETWORK")) || path.starts_with("http");
            q.image_type = if network { "Network" } else { "Asset" }.into();
            q.image = self.asset(&path);
            if crate::media::is_remote(&q.image) { q.image_type = "Network".into(); }
            if let Some(width) = num(img, "dimensions.width.pixelsValue.inputValue").filter(|x| x.is_finite()) { q.width = width; }
        } else if let Some(c) = text_of(w, "componentClassNodeKeyRef.key").or_else(|| text_of(outer, "componentClassNodeKeyRef.key")).and_then(|k| self.components.get(&k).copied()) {
            q.kind = "Component".into();
            q.component = c;
        } else {
            return None;
        }
        if let Some(pad) = w.get("padding").and_then(padding_of) { q.padding = pad[0]; }
        q.center = flag(outer, "center") == Some(true);
        Some(q)
    }

    /// The values an Empty List Widget's component is given (« componentParameters.parameterPasses »), typed as the
    /// component declares its parameters (a path is the project's asset).
    fn empty_list_arguments(&self, component: u64, e: &Value) -> BTreeMap<String, Input> {
        let mut out = BTreeMap::new();
        let Some(Value::Object(passes)) = at(e, "componentParameters.parameterPasses") else { return out };
        let declared = self.parameters.get(&component).cloned().unwrap_or_default();
        for pass in passes.values() {
            let Some(name) = text_of(pass, "paramIdentifier.name") else { continue };
            let key = text_of(pass, "paramIdentifier.key").unwrap_or_default();
            let name = self.parameter_keys.get(&component).and_then(|d| d.get(&key)).map(|(n, _)| n.clone()).unwrap_or(name);
            let Some(value) = text_of(pass, "inputValue.serializedValue").or_else(|| text_of(pass, "inputValue.textValue.inputValue")) else { continue };
            let ty = declared.iter().find(|v| v.name == name).map(|v| v.ty).unwrap_or(VarType::String);
            let value = if ty == VarType::ImagePath { self.asset(&value) } else { value };
            out.insert(name, Input::literal(ty, value));
        }
        out
    }

    /// The component parameter a variable points at, by its key (else its name), with its type.
    fn parameter_of(&self, var: &Value, owner: Option<u64>) -> Option<(String, VarType)> {
        let name = text_of(var, "baseVariable.widgetClass.paramIdentifier.name")?;
        let key = text_of(var, "baseVariable.widgetClass.paramIdentifier.key").unwrap_or_default();
        let declared = owner.and_then(|o| self.parameter_keys.get(&o));
        Some(declared.and_then(|d| d.get(&key).cloned())
            .or_else(|| declared.and_then(|d| d.values().find(|(n, _)| *n == name).cloned()))
            .or_else(|| self.page_parameter_name(var, &key).map(|n| (n, VarType::String)))
            .unwrap_or((name, VarType::String)))
    }

    /// A field of the state of a component held by the page or component reading it (`componentNodePath`, or a
    /// component's own key): read from that component's State
    /// (crate::variable_sources::component_state_dart), as FlutterFlow reads its child's model (SmartPickers'
    /// phonePicker, Stylla's selectepayment given to ConfirmComponent).
    fn child_state(&self, var: &Value, owner: Option<u64>) -> Option<Binding> {
        if self.state_kind(var).as_deref() != Some("WIDGET_CLASS_STATE") { return None; }
        let key = text_of(var, "baseVariable.localState.fieldIdentifier.key").unwrap_or_default();
        let path = var.pointer("/componentNodePath/keyPath").and_then(Value::as_array).and_then(|a| a.last()).and_then(|k| text_of(k, "key"));
        let _ = key;
        let from_path = path.is_some();
        let component_key = path.or_else(|| text_of(var, "nodeKeyRef.key").filter(|k| self.components.contains_key(k)))?;
        // A component of a library the template doesn't have: its state isn't there, null.
        let code = match self.components.get(&component_key).copied() {
            Some(component) if owner == Some(component) => return None,
            Some(component) => crate::variable_sources::component_state_dart(component, &self.local_name(var)?),
            None if from_path => "null".to_string(),
            None => return None,
        };
        let mut b = Binding::new(Source::CustomExpression, crate::variable_sources::DART);
        b.args.insert("expression".into(), Input::literal(VarType::String, code));
        b.ty = Some(VarType::Json);
        Some(b)
    }

    /// A page's parameter by its key (`page/id-<nodeKeyRef>.yaml`'s params): a reference keeps the name the parameter
    /// had when it was made (GemLuxe's AddReviewPage reads « orderDetail », renamed « productDetail » since;
    /// ElectroStock's Sales « selectedProduct », now « firestoreId »), FlutterFlow follows the key.
    fn page_parameter_name(&self, var: &Value, key: &str) -> Option<String> {
        if key.is_empty() { return None; }
        let scope = text_of(var, "nodeKeyRef.key")?;
        let meta = yaml(self.files, &format!("page/id-{scope}.yaml"))?;
        let params = meta.get("params")?.as_object()?;
        params.iter().find(|(k, p)| text_of(p, "identifier.key").unwrap_or_else(|| (*k).clone()) == key).and_then(|(_, p)| text_of(p, "identifier.name"))
    }

    /// An asset path of the original ("projects/<id>/assets/<key>/logo.png") as a file on this
    /// computer when one of that name was found; web addresses stay as they are.
    fn asset(&self, path: &str) -> String {
        // A marketplace template's file, from the local cache (cloning needs no network).
        if let Some(file) = self.cached.get(&asset_reference(path)) {
            // Listed in the project's Media too: a Container's background is drawn and exported by its asset name.
            let mut used = self.used.borrow_mut();
            if !used.contains(file) { used.push(file.clone()); }
            return file.clone();
        }
        if path.starts_with("http") || crate::media::is_data_uri(path) { return path.to_string(); }
        // The project's own file, downloaded; else one of that name beside the archive; else
        // where FlutterFlow keeps it (a project's or a team's files).
        if let Some(file) = self.fetched.get(path) { return file.clone(); }
        let name = path.rsplit('/').next().unwrap_or(path);
        if let Some(file) = self.assets.get(name) { return file.clone(); }
        if path.starts_with("projects/") || path.starts_with("teams/") { return format!("{FF_ASSET_BUCKET}{path}"); }
        // A network picture's address as an old template kept it: a web address after the words of a search
        // (« 400x400?futuris» then « https://images.unsplash.com/… »), or the search alone of FlutterFlow's former
        // random pictures (« 500x500?paris cafe#4 »: source.unsplash.com/random/500x500?paris cafe#4). FlutterFlow
        // loads it from the network, never from the project's files.
        if let Some(at) = path.find("https://").or_else(|| path.find("http://")) { return self.asset(&path[at..]); }
        let size = path.split_once('?').map(|(size, _)| size).filter(|size| size.split_once('x').is_some_and(|(w, h)| !w.is_empty() && !h.is_empty() && w.chars().chain(h.chars()).all(|c| c.is_ascii_digit())));
        if size.is_some() { return format!("https://source.unsplash.com/random/{path}"); }
        path.to_string()
    }

    /// A value given to a query (a filter's, a cache key): its `variable` or its `inputValue`.
    fn passed_value(&mut self, v: &Value, owner: Option<u64>) -> Option<Input> {
        let v = v.get("value").filter(|x| x.get("variable").is_some() || x.get("inputValue").is_some()).unwrap_or(v);
        if let Some(var) = v.get("variable") { return self.passed_variable(var, owner, VarType::String); }
        text_of(v, "inputValue.serializedValue").or_else(|| text_of(v, "serializedValue")).map(|s| Input::literal(VarType::String, s))
    }

    /// A value bound to one of the component's parameters stays bound to it (`key` is the
    /// property it sets); true when it was.
    fn bind_parameter(&mut self, p: &mut WidgetProps, key: &str, value: Option<&Value>, owner: Option<u64>, ty: VarType) -> bool {
        let Some(var) = value.and_then(|v| v.get("variable")) else { return false };
        // A field of a generated list's item (VocoStar UserLibrary's media images): the item's value in the app.
        if text_of(var, "source").as_deref() == Some("GENERATOR_VARIABLE") {
            let Some(b) = item_binding(var, ty) else { return false };
            p.bindings.insert(key.into(), b);
            return true;
        }
        let (Some(component), Some((name, _))) = (owner, self.parameter_of(var, owner)) else { return false };
        if text_of(var, "source").as_deref() != Some("WIDGET_CLASS_PARAMETER") { return false; }
        let mut b = Binding::new(Source::ComponentParameter, &name);
        b.page = Some(component);
        b.ty = Some(ty);
        p.bindings.insert(key.into(), b);
        true
    }

    /// A variable passed to a component's parameter: bound to it (a page or component parameter,
    /// app state), labelled as the original's builder shows it: its UI Builder value, else
    /// "[vocalName]" (VocoStar UserRecordAudio's header, 2026-11-15).
    /// A Widget Builder given to a custom widget's parameter `param` (`variable.source: WIDGET_BUILDER`): the component it
    /// builds and the values passed to its parameters, as `{{builder:{…}}}` (crate::custom::value_dart writes the
    /// closure). The builder's own parameters (the custom widget's `nestedParams`) are its closure's arguments.
    fn widget_builder(&mut self, var: &Value, instance: &Value, param: &str, owner: Option<u64>) -> Option<String> {
        let b = var.pointer("/baseVariable/widgetBuilder")?;
        let component = *self.components.get(&text_of(b, "widgetBuilderSource.widgetClassNodeKeyRef.key")?)?;
        let def = text_of(instance, "parameterValues.customWidgetIdentifier.key").or_else(|| text_of(instance, "customWidgetIdentifier.key"))
            .and_then(|k| yaml(self.files, &format!("custom-widgets/id-{k}.yaml")));
        let nested: Vec<String> = def.as_ref().and_then(|d| d.get("parameters")?.as_array().cloned()).unwrap_or_default().iter()
            .find(|p| text_of(p, "identifier.name").as_deref() == Some(param))
            .and_then(|p| p.pointer("/dataType/nestedParams").and_then(Value::as_array).cloned()).unwrap_or_default().iter()
            .filter_map(|p| text_of(p, "identifier.name")).collect();
        let mut args = serde_json::Map::new();
        // The values this reader can't bind (an API response of a widget around it, a value with operations): kept as
        // the archive has them for the actions' reader (`ff_import_actions::Reader::builder_values`).
        let mut raw = serde_json::Map::new();
        for pass in b.pointer("/passedParameters/parameterPasses").and_then(Value::as_object).cloned().unwrap_or_default().values() {
            let key = text_of(pass, "paramIdentifier.key").unwrap_or_default();
            let Some((name, ty)) = self.parameter_keys.get(&component).and_then(|d| d.get(&key)).cloned()
                .or_else(|| Some((text_of(pass, "paramIdentifier.name")?, VarType::String))) else { continue };
            let value = match pass.get("variable") {
                Some(v) if text_of(v, "source").as_deref() == Some("WIDGET_BUILDER_PARAMETER") && v.get("operations").is_none_or(|o| o.as_array().is_some_and(|a| a.is_empty())) =>
                    text_of(v, "baseVariable.widgetBuilderParameter.paramIdentifier.name").map(|p| format!("{{{{builderparam:{p}}}}}")),
                Some(v) => match self.passed_variable(v, owner, ty).and_then(|i| i.variable) {
                    Some(b) => Some(crate::bindings::bound_value(&b)),
                    None => { raw.insert(name.clone(), serde_json::json!({ "ty": ty, "var": v })); None }
                },
                None => text_of(pass, "inputValue.serializedValue"),
            };
            if let Some(value) = value { args.insert(name, Value::String(value)); }
        }
        let mut spec = serde_json::json!({"component": component, "params": nested, "args": args});
        if !raw.is_empty() { spec["raw"] = Value::Object(raw); }
        Some(format!("{{{{builder:{spec}}}}}"))
    }

    fn passed_variable(&mut self, var: &Value, owner: Option<u64>, ty: VarType) -> Option<Input> {
        let source = text_of(var, "source").unwrap_or_default();
        // A generated list's item field: passed to the instance (its value in the app); the builder still shows the
        // component's own defaults (VocoStar UserVocals' cards read "voiceName" with their photo).
        if source == "GENERATOR_VARIABLE" {
            let b = item_binding(var, ty)?;
            let shown = text_of(var, "uiBuilderValue.serializedValue").filter(|v| !v.trim().is_empty()).unwrap_or_default();
            return Some(Input { ty, value: shown, variable: Some(Box::new(b)) });
        }
        // A global property (the Switch of VocoStar's MenuBottom starts on « Is Light Mode »).
        if source == "GLOBAL_PROPERTIES" {
            let mut b = Binding::new(Source::Global, global_property(&text_of(var, "baseVariable.globalProperties.property")?)?);
            b.ty = Some(ty);
            return Some(Input { ty, value: String::new(), variable: Some(Box::new(b)) });
        }
        // A custom function called on values (VocoStar UserLibrary's media cards: output parseJson(item → output),
        // createdAt parseDate(item → created_at)), its arguments by the names the function declares.
        if source == "FUNCTION_CALL" {
            let call = var.get("functionCall")?;
            let function = text_of(call, "customFunction.name")?;
            let arguments = self.custom_function_arguments(&function);
            let mut b = Binding::new(Source::CustomFunction, &function);
            b.ty = Some(ty);
            let types = self.custom_function_types(&function);
            for ((argument, value), ty) in arguments.iter().zip(call.get("values").and_then(Value::as_array).cloned().unwrap_or_default()).zip(types.into_iter().chain(std::iter::repeat(VarType::String))) {
                // A typed value of the argument's type (« 23 » to multiply(int, int): Calendar Layout).
                let input = match value.get("variable") {
                    Some(v) => self.passed_variable(v, owner, VarType::String)?,
                    None => Input::literal(ty, text_of(&value, "inputValue.serializedValue").unwrap_or_default()),
                };
                b.args.insert(argument.clone(), input);
            }
            return Some(Input { ty, value: String::new(), variable: Some(Box::new(b)) });
        }
        let bare = var.get("operations").is_none_or(|o| o.as_array().is_some_and(|a| a.is_empty()));
        // An element of one of the project's enums (a component's enum parameter: « ButtonType.outline »): by its name,
        // as a typed one is kept.
        if source == "ENUMS" && bare {
            if let Some(element) = text_of(var, "baseVariable.enumVariable.enumElementIdentifier.name") { return Some(Input::literal(ty, element)); }
        }
        // FlutterFlow's own constants (True, False, Empty String…) as their value, an app constant (by its name, else its
        // key) bound to it.
        if source == "CONSTANTS" && bare {
            if let Some(builtin) = text_of(var, "baseVariable.constants.value") {
                let typed = match builtin.as_str() { "TRUE" => "true", "FALSE" => "false", "EMPTY_STRING" | "NULL" => "", "INFINITY" => "Infinity", _ => return None };
                return Some(Input::literal(ty, typed));
            }
            let name = text_of(var, "baseVariable.constants.identifier.name").or_else(|| {
                let key = text_of(var, "baseVariable.constants.identifier.key")?;
                yaml(self.files, "app-constants.yaml")?.get("fields")?.as_array()?.iter()
                    .find(|f| text_of(f, "parameter.identifier.key").as_deref() == Some(key.as_str())).and_then(|f| text_of(f, "parameter.identifier.name"))
            })?;
            let mut b = Binding::new(Source::Constant, &name);
            b.ty = Some(ty);
            return Some(Input { ty, value: String::new(), variable: Some(Box::new(b)) });
        }
        // A design token of the theme (a spacing, a radius): its value.
        if source == "DESIGN_TOKENS" && bare {
            let kind = text_of(var, "baseVariable.designToken.tokenType")?.to_lowercase();
            let (key, token) = (text_of(var, "baseVariable.designToken.token.key"), text_of(var, "baseVariable.designToken.token.name"));
            let theme = yaml(self.files, "theme.yaml")?;
            let list = theme.get(format!("{}Tokens", crate::codegen::camel(&kind)))?.as_array()?.clone();
            let found = list.iter().find(|x| key.is_some() && text_of(x, "identifier.key") == key).or_else(|| list.iter().find(|x| token.is_some() && text_of(x, "identifier.name") == token))?;
            return Some(Input::literal(ty, text_of(found, "value")?));
        }
        // The signed-in user (Firebase, Supabase authentication): the export's getters (auth_util), as a code
        // expression (a calendar's userRef: Daily Streak's CalendarWithLoggedDays was given '').
        if matches!(source.as_str(), "FIREBASE_AUTH_USER" | "SUPABASE_AUTH_USER") && bare {
            let code = match text_of(var, "baseVariable.auth.property").as_deref() {
                Some("USER_REFERENCE") => "currentUserReference",
                Some("UID" | "USER_ID") => "currentUserUid",
                Some("EMAIL") => "currentUserEmail",
                Some("DISPLAY_NAME") => "currentUserDisplayName",
                Some("PHOTO_URL") => "currentUserPhoto",
                Some("PHONE_NUMBER") => "currentUserPhoneNumber",
                _ => return None,
            };
            let mut b = Binding::new(Source::CustomExpression, crate::variable_sources::DART);
            b.args.insert("expression".into(), Input::literal(VarType::String, code));
            b.ty = Some(ty);
            return Some(Input { ty, value: String::new(), variable: Some(Box::new(b)) });
        }
        let name = text_of(var, "baseVariable.widgetClass.paramIdentifier.name").or_else(|| self.local_name(var))
            .or_else(|| text_of(var, "operations.0.accessDataStructField.fieldIdentifier.name"))?;
        // A document's reference (« mealRef → reference », a Document from Reference's): the document itself, whose
        // reference the query takes (crate::inspector_export's FirestoreDocumentData).
        let reference_only = var.get("operations").and_then(Value::as_array).is_some_and(|a| a.len() == 1 && text_of(&a[0], "accessDocumentField.documentProperty").as_deref() == Some("REFERENCE"));
        let plain = reference_only || var.get("operations").is_none_or(|o| o.as_array().is_some_and(|a| a.is_empty()));
        // A field of a custom class (and of its structs) read on a parameter or a state: the variable read as it is,
        // then its fields in Dart (ai-chat-arena's `chatItem.asMessage` given to MarkdownWidget's `message` was '').
        if !plain && matches!(source.as_str(), "WIDGET_CLASS_PARAMETER" | "LOCAL_STATE") {
            let ops: Vec<Value> = var.get("operations").and_then(Value::as_array).cloned().unwrap_or_default();
            let fields: Option<Vec<String>> = ops.iter()
                .map(|op| text_of(op, "accessCustomInterfaceField.fieldIdentifier.name").or_else(|| text_of(op, "accessDataStructField.fieldIdentifier.name")))
                .collect();
            if let Some(fields) = fields.filter(|f| !f.is_empty() && ops.iter().any(|op| op.get("accessCustomInterfaceField").is_some())) {
                let mut whole = var.clone();
                if let Some(o) = whole.as_object_mut() { o.remove("operations"); }
                if let Some(base) = self.passed_variable(&whole, owner, VarType::Json).and_then(|i| i.variable) {
                    let mut b = Binding::new(Source::CustomExpression, crate::variable_sources::DART);
                    b.args.insert("base".into(), Input { ty: VarType::Json, value: String::new(), variable: Some(base) });
                    b.args.insert("expression".into(), Input::literal(VarType::String, format!("(base as dynamic).{}", fields.join("."))));
                    b.ty = Some(ty);
                    return Some(Input { ty, value: String::new(), variable: Some(Box::new(b)) });
                }
            }
        }
        let binding = match source.as_str() {
            "WIDGET_CLASS_PARAMETER" => match (owner, self.parameter_of(var, owner)) {
                (Some(component), Some((param, _))) => { let mut b = Binding::new(Source::ComponentParameter, &param); b.page = Some(component); Some(b) }
                // A page's parameter by its key (`page_parameter_name`), else the name the reference kept.
                (None, Some((param, _))) => Some(Binding::new(Source::PageParameter, &param)),
                (None, _) => Some(Binding::new(Source::PageParameter, &name)),
                _ => None,
            },
            "LOCAL_STATE" if self.child_state(var, owner).is_some() => self.child_state(var, owner),
            "LOCAL_STATE" if self.state_kind(var).as_deref() == Some("APP_STATE") => Some(Binding::new(Source::AppState, &name)),
            // The page's or the component's own state (VocoStar UserRecordVideo's isRecordingVideo, given to CameraRecord).
            "LOCAL_STATE" if self.state_kind(var).as_deref() == Some("WIDGET_CLASS_STATE") => Some(match owner {
                Some(component) => { let mut b = Binding::new(Source::ComponentState, &name); b.page = Some(component); b }
                None => Binding::new(Source::PageState, &name),
            }),
            _ => None,
        }.filter(|_| plain).map(|mut b| { b.ty = Some(ty); Box::new(b) });
        let shown = text_of(var, "uiBuilderValue.serializedValue").filter(|v| !v.trim().is_empty()).unwrap_or_else(|| format!("[{name}]"));
        Some(Input { ty, value: shown, variable: binding })
    }

    /// A colour chosen by conditions that compare this component's parameters with fixed values:
    /// bound as a Conditional Value, so an instance paints what its arguments pick, as the
    /// original's builder does (VocoStar Header's "Audio" tab, Primary for menu "audio").
    /// Other conditions stay on their "else" colour (`colour`).
    fn bind_conditional_colour(&mut self, p: &mut WidgetProps, key: &str, value: Option<&Value>, owner: Option<u64>) {
        let Some(cv) = value.and_then(|v| at(v, "variable.functionCall.conditionalValue")) else { return };
        let Some(component) = owner else { return };
        let colour_input = |v: &Value| -> Option<Input> {
            let input = v.get("inputValue")?;
            let input = input.get("color").unwrap_or(input);
            if let Some(name) = text_of(input, "themeColor").map(|n| words(&n)).or_else(|| text_of(input, "paletteColorName").map(|n| palette_name(&n))) {
                let mut b = Binding::new(Source::DesignToken, format!("color:{name}"));
                b.ty = Some(VarType::Color);
                return Some(Input { ty: VarType::Color, value: String::new(), variable: Some(Box::new(b)) });
            }
            let c = text_of(input, "value").and_then(|s| argb(&s))?;
            Some(Input::literal(VarType::Color, format!("#{:02X}{:02X}{:02X}{:02X}", c[3], c[0], c[1], c[2])))
        };
        let mut b = Binding::new(Source::Conditional, "Conditional Value");
        b.ty = Some(VarType::Color);
        let Some(Value::Array(cases)) = cv.get("ifConditionalValues") else { return };
        for (i, case) in cases.iter().enumerate() {
            let Some(call) = at(case, "condition.functionCall") else { return };
            let op = match text_of(call, "condition.relation").as_deref() {
                Some("EQUAL_TO") => "==", Some("NOT_EQUAL_TO") => "!=", Some("GREATER_THAN") => ">", Some("GREATER_THAN_OR_EQUAL_TO") => ">=",
                Some("LESS_THAN") => "<", Some("LESS_THAN_OR_EQUAL_TO") => "<=", _ => return,
            };
            let Some(Value::Array(values)) = call.get("values") else { return };
            let (Some(left), Some(right)) = (values.first(), values.get(1)) else { return };
            let Some(var) = left.get("variable") else { return };
            if text_of(var, "source").as_deref() != Some("WIDGET_CLASS_PARAMETER") || var.get("operations").is_some_and(|o| o.as_array().is_some_and(|a| !a.is_empty())) { return; }
            let Some((param, ty)) = self.parameter_of(var, owner) else { return };
            let Some(literal) = text_of(right, "inputValue.serializedValue") else { return };
            let mut parameter = Binding::new(Source::ComponentParameter, &param);
            parameter.page = Some(component);
            parameter.ty = Some(ty);
            let mut comparison = Binding::new(Source::CustomExpression, "__comparison");
            comparison.ty = Some(VarType::Boolean);
            comparison.args.insert("left".into(), Input { ty, value: String::new(), variable: Some(Box::new(parameter)) });
            comparison.args.insert("operator".into(), Input::literal(VarType::String, op));
            comparison.args.insert("right".into(), Input::literal(ty, literal));
            let Some(then) = case.get("value").and_then(colour_input) else { return };
            b.args.insert(format!("if{i}"), Input { ty: VarType::Boolean, value: "false".into(), variable: Some(Box::new(comparison)) });
            b.args.insert(format!("then{i}"), then);
        }
        let Some(otherwise) = cv.get("elseValue").and_then(colour_input) else { return };
        b.args.insert("else".into(), otherwise);
        p.bindings.insert(key.into(), b);
    }
}

impl Reader<'_> {
    /// A text value: typed, translated, or bound (a component parameter stays bound; app state
    /// too; anything else shows as "[name]").
    fn text(&mut self, p: &mut WidgetProps, field: &str, v: Option<&Value>, owner: Option<u64>) -> Option<String> {
        let v = v?;
        if let Some(s) = text_of(v, "textValue.inputValue").or_else(|| text_of(v, "translatableText.textValue.inputValue")).or_else(|| text_of(v, "inputValue")) { return Some(s); }
        let var = at(v, "textValue.variable").or_else(|| v.get("variable"))?;
        let source = text_of(var, "source").unwrap_or_default();
        // What FlutterFlow's builder shows for a bound value: its UI Builder value, else its default.
        // An empty UI Builder value doesn't hide the default (VocoStar CardVocalList: "voiceName").
        let builder_value = |var: &Value| text_of(var, "uiBuilderValue.serializedValue").filter(|d| !d.trim().is_empty())
            .or_else(|| text_of(var, "defaultValue.serializedValue").filter(|d| !d.trim().is_empty()));
        let fallback = builder_value(var);
        // Text joined from parts (string interpolation): each part as the builder shows it.
        if source == "FUNCTION_CALL" && at(var, "functionCall.stringInterpolation").is_some() {
            if let Some(Value::Array(parts)) = at(var, "functionCall.values") {
                let joined: String = parts.iter().map(|part| text_of(part, "inputValue.serializedValue")
                    .or_else(|| part.get("variable").and_then(builder_value))
                    .unwrap_or_else(|| format!("[{}]", part.get("variable").and_then(|v| text_of(v, "operations.0.accessDataStructField.fieldIdentifier.name")).unwrap_or_default()))).collect();
                return Some(joined);
            }
        }
        // A field of the generated list's item: bound to it (the list's id is set once it's built).
        if source == "GENERATOR_VARIABLE" {
            let field_name = text_of(var, "operations.0.accessDataStructField.fieldIdentifier.name");
            // Bound to the item's field on `field` (the property: « text »). It was stored under the struct field's name
            // (« title »), which no widget reads: the text never showed the item's value.
            if let Some(b) = item_binding(var, VarType::String) {
                p.bindings.insert(field.into(), b);
            }
            if let Some(shown) = fallback { return Some(shown); }
            // As the original's builder labels it: "[appOnBoard item -> title]" (the generator's
            // name, then the field; VocoStar onboard00 capture, 2026-11-15).
            let generator = text_of(var, "nodeKeyRef.key").and_then(|k| self.generator_name(&k)).unwrap_or_else(|| "item".into());
            self.report.placeholders += 1;
            return Some(match field_name { Some(f) => format!("[{generator} item -> {f}]"), None => format!("[{generator} item]") });
        }
        let declared = self.parameter_of(var, owner);
        let parameter = declared.as_ref().map(|(n, _)| n.clone());
        let state = self.local_name(var);
        // A value transformed on the way (a list filtered and counted, a field of a struct, code)
        // isn't the variable itself: it shows as "[name]" rather than bound to the wrong thing.
        let plain = var.get("operations").is_none_or(|o| o.as_array().is_some_and(|a| a.is_empty())) && v.get("codeExpression").is_none();
        let source = if plain { source } else { format!("{source}+") };
        match (source.as_str(), parameter, state, owner) {
            ("WIDGET_CLASS_PARAMETER", Some(name), _, Some(component)) => {
                let mut b = Binding::new(Source::ComponentParameter, &name);
                b.page = Some(component);
                b.ty = Some(declared.map(|(_, t)| t).unwrap_or(VarType::String));
                p.bindings.insert(field.into(), b);
                // Its own default wins over a variable the caller passes without a value: VocoStar
                // CardToken's "textRight" where SettingsUser passes userCredits.
                if let Some(shown) = &fallback { p.spec.insert(format!("builder_{field}"), shown.clone()); }
                Some(fallback.unwrap_or(format!("[{name}]")))
            }
            ("LOCAL_STATE", _, Some(name), _) if self.state_kind(var).as_deref() == Some("APP_STATE") => {
                let mut b = Binding::new(Source::AppState, &name);
                b.ty = Some(VarType::String);
                p.bindings.insert(field.into(), b);
                Some(fallback.unwrap_or(format!("[{name}]")))
            }
            (_, parameter, state, _) => {
                // The document of a widget's own or an ancestor's backend query (WTia2voc…'s StatusServico: a
                // CheckboxListTile titled with its own query's `nomePacote`): bound once the widgets' keys are known
                // (`ff_import_actions::import`), as its actions read it; « [nomePacote] » meanwhile, as the builder
                // labels it. It was only that label (`Text('[nomePacote]')`).
                if matches!(source.trim_end_matches('+'), "FIRESTORE_REQUEST" | "POSTGRES_QUERY" | "SUPABASE_REQUEST") && at(var, "nodeKeyRef.key").is_some() {
                    p.spec.insert(crate::ff_import_actions::raw_bind_key(field, VarType::String), serde_json::json!({ "variable": var }).to_string());
                }
                self.report.placeholders += 1;
                // As FlutterFlow's builder labels it: the field read last (« [meal_name] » for mealRef → meal_name),
                // a signed-in user's field or property (« [diet] », « [Display Name] »), else the variable.
                let field = var.get("operations").and_then(Value::as_array).and_then(|ops| ops.iter().rev().find_map(|op|
                    text_of(op, "accessDataStructField.fieldIdentifier.name").or_else(|| text_of(op, "accessDocumentField.fieldIdentifier.name"))));
                let user = (source.trim_end_matches('+') == "FIREBASE_AUTH_USER").then(|| text_of(var, "baseVariable.auth.usersDataField.name")
                    .or_else(|| text_of(var, "baseVariable.auth.property").map(|p| words(&p)))).flatten();
                let name = field.or(user).or(parameter).or(state).unwrap_or_else(|| words(&source).to_lowercase());
                Some(fallback.unwrap_or(format!("[{name}]")))
            }
        }
    }

    /// The widget an outline entry stands for, with its children.
    fn node(&mut self, entry: &Value, dir: &str, owner: Option<u64>) -> Option<Node> {
        let key = text_of(entry, "key")?;
        let file = yaml(self.files, &format!("{dir}/id-{key}.yaml")).unwrap_or(Value::Null);
        let ty = text_of(&file, "type").unwrap_or_else(|| key.rsplit_once('_').map(|(t, _)| t.to_string()).unwrap_or_default());
        // An Expandable reads its slots itself (header text, then its body).
        let slots: &[&str] = if ty == "Expandable" { &[] } else { &["children", "body", "header", "collapsed", "expanded", "front", "back", "content", "title"] };
        let kids: Vec<Node> = slots.iter()
            .filter_map(|slot| entry.get(*slot))
            .flat_map(|v| match v { Value::Array(a) => a.iter().collect::<Vec<_>>(), other => vec![other] })
            .filter_map(|child| self.node(child, dir, owner)).collect();
        self.report.widgets += 1;
        // A custom widget instance: its name and the dimensions passed to it. An old one names its widget only
        // (`customWidgetName`, on a node typed Container: WTia2voc…'s Datepicker2).
        if let Some(name) = text_of(&file, "parameterValues.customWidgetIdentifier.name").or_else(|| text_of(&file, "customWidgetIdentifier.name"))
            .or_else(|| text_of(&file, "parameterValues.customWidgetName")).or_else(|| text_of(&file, "customWidgetName")).filter(|n| !n.is_empty()) {
            let mut n = Node::new(Kind::CustomWidget);
            *n.props.custom_name_mut() = name;
            self.common(&mut n.props, file.get("props").unwrap_or(&Value::Null));
            self.visibility(&mut n.props, file.get("props").unwrap_or(&Value::Null), owner);
            if let Some(Value::Object(passes)) = at(&file, "parameterValues.parameterPasses") {
                // The pass of each parameter the widget declares, by the parameter's key: a widget whose parameters
                // were made again keeps the passes of the old ones under their old keys (VocoStar's CameraRecord:
                // timerFontSize 16 under « pdpnj7 », 24 under its key « 9i7j6f », as FlutterFlow shows it).
                let declared = self.custom_widget_parameters(n.props.custom_name());
                let pass_of = |param: &str| -> Option<&Value> {
                    declared.iter().find(|(_, name)| name == param).and_then(|(key, _)| passes.get(key))
                        .or_else(|| passes.values().filter(|pass| text_of(pass, "paramIdentifier.name").as_deref() == Some(param)).last())
                };
                if let Some(pass) = pass_of("dimensions").filter(|pass| at(pass, "widgetProperty.dimensions").is_some())
                    .or_else(|| passes.values().find(|pass| at(pass, "widgetProperty.dimensions").is_some())) { dimensions(&mut n.props, pass, "widgetProperty.dimensions"); }
                // The values given to its parameters: texts, numbers, switches, colours (#AARRGGBB), variables
                // (`bindings::bound_value`).
                let mut names: Vec<String> = declared.iter().map(|(_, name)| name.clone()).collect();
                for pass in passes.values() {
                    if let Some(name) = text_of(pass, "paramIdentifier.name").filter(|name| !names.contains(name)) { names.push(name); }
                }
                for param in names {
                    let Some(pass) = pass_of(&param) else { continue };
                    let value = text_of(pass, "inputValue.serializedValue").or_else(|| text_of(pass, "inputValue.translatableText.textValue.inputValue"))
                        .or_else(|| text_of(pass, "inputValue.textValue.inputValue"))
                        .or_else(|| text_of(pass, "inputValue.color.value").and_then(|v| v.trim().parse::<u64>().ok()).map(|v| format!("#{:08X}", v as u32)))
                        .or_else(|| at(pass, "widgetProperty.icon.iconDataValue.inputValue").and_then(icon_value));
                    // A Widget Builder parameter: a component built for it, given the builder's own parameters
                    // (`itemViewBuilder: (isSelected, index) => MonthItem(selected: isSelected, …)`).
                    let value = value.or_else(|| {
                        let var = pass.get("variable").filter(|v| text_of(v, "source").as_deref() == Some("WIDGET_BUILDER"))?;
                        self.widget_builder(var, &file, &param, owner)
                    });
                    let value = value.or_else(|| {
                        let var = pass.get("variable")?;
                        let input = self.passed_variable(var, owner, VarType::String)?;
                        input.variable.map(|b| crate::bindings::bound_value(&b))
                    });
                    if let Some(value) = value { n.props.custom_args_mut().insert(param, value); }
                }
            }
            self.widget_keys.insert(key.clone(), n.id);
            return Some(n);
        }
        // A component instance.
        if let Some(component) = text_of(&file, "componentClassKeyRef.key") {
            let mut n = Node::new(Kind::ComponentRef);
            *n.props.component_mut() = self.components.get(&component).copied().unwrap_or(0);
            if let Some(name) = text_of(&file, "name") { n.name = name; }
            if let Some(Value::Object(passes)) = at(&file, "parameterValues.parameterPasses") {
                let declared = self.parameters.get(&n.props.component()).cloned().unwrap_or_default();
                for pass in passes.values() {
                    let Some(name) = text_of(pass, "paramIdentifier.name") else { continue };
                    // The parameter by its key: a pass keeps the name it had when it was made
                    // (VocoStar's HeaderMedia: "parameter1" for vocalName).
                    let key = text_of(pass, "paramIdentifier.key").unwrap_or_default();
                    let name = self.parameter_keys.get(&n.props.component()).and_then(|d| d.get(&key)).map(|(n, _)| n.clone()).unwrap_or(name);
                    let theme_colour = text_of(pass, "inputValue.color.themeColor").or_else(|| text_of(pass, "inputValue.themeColor")).map(|c| words(&c));
                    let custom_colour = text_of(pass, "inputValue.color.value").or_else(|| text_of(pass, "inputValue.value")).and_then(|v| argb(&v)).map(|c| format!("#{:02x}{:02x}{:02x}{:02x}", c[0], c[1], c[2], c[3]));
                    let value = text_of(pass, "inputValue.serializedValue").or_else(|| text_of(pass, "inputValue.translatableText.textValue.inputValue"))
                        .or_else(|| text_of(pass, "inputValue.textValue.inputValue")).or_else(|| at(pass, "widgetProperty.icon.iconDataValue.inputValue").and_then(icon_value))
                        .or(theme_colour).or(custom_colour);
                    let ty = declared.iter().find(|v| v.name == name).map(|v| v.ty).unwrap_or(VarType::String);
                    let value = if ty == VarType::ImagePath { value.map(|v| self.asset(&v)) } else { value };
                    if let Some(value) = value { n.inspector.component_arguments.insert(name, Input::literal(ty, value)); }
                    else if let Some(input) = pass.get("variable").and_then(|var| self.passed_variable(var, owner, ty)) {
                        n.inspector.component_arguments.insert(name, input);
                    }
                }
                self.common(&mut n.props, file.get("props").unwrap_or(&Value::Null));
            }
            self.visibility(&mut n.props, file.get("props").unwrap_or(&Value::Null), owner);
            // Its Unique Key (« dynamicComponentKey »: VocoStar's media cards, the text combination « listall »).
            if let Some(key) = at(&file, "dynamicComponentKey.uniqueKey") {
                let input = match key.get("functionCall").filter(|call| call.get("stringInterpolation").is_some()) {
                    Some(call) => {
                        let mut b = Binding::new(Source::CombineText, "Text Combination");
                        b.ty = Some(VarType::String);
                        for (i, part) in call.get("values").and_then(Value::as_array).cloned().unwrap_or_default().iter().enumerate() {
                            let input = match part.get("variable") {
                                Some(v) => self.passed_variable(v, owner, VarType::String),
                                None => Some(Input::literal(VarType::String, text_of(part, "inputValue.serializedValue").unwrap_or_default())),
                            };
                            if let Some(input) = input { b.args.insert(format!("text{i}"), input); }
                        }
                        Some(Input { ty: VarType::String, value: String::new(), variable: Some(Box::new(b)) })
                    }
                    None => match key.get("variable") {
                        Some(v) => self.passed_variable(v, owner, VarType::String),
                        None => text_of(key, "inputValue.serializedValue").map(|v| Input::literal(VarType::String, v)),
                    },
                };
                if let Some(input) = input { n.inspector.widget_fields.insert(crate::widgets::component_ref::UNIQUE_KEY.into(), input); }
            }
            n.children = kids.into_iter().filter(|c| c.kind == Kind::PlaceholderWidget).collect();
            // Its own actions (VocoStar's language rows: Set App Language, then userUpdateMe): they were left out with
            // every instance's.
            self.widget_keys.insert(key.clone(), n.id);
            return Some(n);
        }
        // A placeholder (a builder's branch) or the app bar (read by the page): what it holds.
        if ty == "PlaceholderWidget" || ty == "AppBar" {
            if ty == "AppBar" { self.report.widgets -= 1; }
            return match kids.len() {
                0 => Some(Node::new(Kind::Column)),
                1 => kids.into_iter().next(),
                _ => Some(Node::new(Kind::Column).kids(kids)),
            };
        }
        let known = self.kinds.get(ty.as_str()).copied();
        // A ListTile with Slidable on (« listTile.slidable »: its SlidableActionWidget children) is the rebuild's
        // SlidableListTile, whose code is the Slidable with its ActionPane (SlidableActionWidgetCodeGen).
        let known = match known {
            Some(Kind::ListTile) if at(&file, "props.listTile.slidable").and_then(Value::as_bool) == Some(true) => Some(Kind::SlidableListTile),
            other => other,
        };
        let mut n = match known {
            Some(kind) => Node::new(kind),
            None => {
                *self.report.unknown.entry(ty.clone()).or_default() += 1;
                let mut boxed = Node::new(Kind::Container).with(|p| { p.width_mode = SizeMode::Fill; p.height_mode = SizeMode::Auto; p.padding = [8.0; 4]; *p.radius_mut() = 8.0; });
                boxed.children = vec![Node::new(Kind::Text).with(|p| { *p.text_mut() = ty.clone(); *p.style_mut() = "Label Medium".into(); *p.color_mut() = ColorRef::theme("Secondary Text"); })];
                boxed.children.extend(kids);
                return Some(boxed);
            }
        };
        if let Some(name) = text_of(&file, "name") { n.name = name; }
        let props = file.get("props").cloned().unwrap_or(Value::Null);
        // The palette's sample media for a new widget isn't the archive's: none unless it says.
        if matches!(n.kind, Kind::MediaDisplay | Kind::VideoPlayer) { n.props.label_mut().clear(); }
        self.apply(&mut n, &props, owner);
        self.apply_more(&mut n, &props, owner);
        self.apply_props(&mut n, &props, owner);
        if n.kind == Kind::Expandable {
            // Its three slots as FlutterFlow has them (`widgets::expandable::slots`): the Header, the Collapsed View and
            // the Expanded View, each a PlaceholderWidget holding its widget with its settings and actions (VocoStar's
            // questions, the templates' FAQ rows). The header's first text is mirrored as the Expandable's own.
            let mut slot = |name: &str, label: &str| {
                let read = entry.get(name).and_then(|v| self.node(v, dir, owner));
                let mut holder = match read {
                    Some(p) if p.kind == Kind::PlaceholderWidget => p,
                    other => { let mut p = Node::new(Kind::PlaceholderWidget); p.children.extend(other); p }
                };
                holder.name = label.into();
                holder
            };
            let header = slot("header", crate::widgets::expandable::HEADER);
            if let Some(t) = first_text_node(&header) { *n.props.text_mut() = t.props.text().clone(); }
            n.children = vec![header, slot("collapsed", crate::widgets::expandable::COLLAPSED), slot("expanded", crate::widgets::expandable::EXPANDED)];
            if let Some(key) = text_of(entry, "key") { self.widget_keys.insert(key, n.id); }
            n.animations = animations(&file);
            animation_options(&file, &mut n.inspector.animation_options);
            return Some(n);
        }
        if !kids.is_empty() || matches!(n.kind, Kind::Column | Kind::Row | Kind::Stack | Kind::ListView | Kind::GridView | Kind::Wrap | Kind::Container) {
            n.children = kids;
        }
        // A TabBar's pages are its PlaceholderWidgets (Tab, page, Tab, page…), which the reader replaced by what they
        // hold: put back, as FlutterFlow's tree has them (FFTabBarClass.createDefaultTabView).
        if n.kind == Kind::TabBar {
            for (i, c) in n.children.iter_mut().enumerate() {
                if i % 2 == 1 && c.kind != Kind::PlaceholderWidget {
                    let content = std::mem::replace(c, Node::new(Kind::PlaceholderWidget));
                    c.children = vec![content];
                }
            }
        }
        if n.kind == Kind::ConditionalBuilder {
            // The branch the canvas shows: the first whose visibility's mostRecentInputValue is
            // true (not its uiBuilderValue nor the ELSE's inputValue). Checked on VocoStar's 17
            // builders against the person's FlutterFlow captures: UserClone "Stop",
            // UserRecordAudio Reset/Generate, UserRecordVideo Stop, the PROCESSING cards and
            // onboard05's 1×1 container.
            let branches: Vec<&Value> = entry.get("children").and_then(Value::as_array).map(|a| a.iter().collect()).unwrap_or_default();
            let shown = branches.iter().position(|b| {
                let file = text_of(b, "key").and_then(|k| yaml(self.files, &format!("{dir}/id-{k}.yaml"))).unwrap_or(Value::Null);
                at(&file, "props.visibility.visibleValue.mostRecentInputValue").and_then(Value::as_bool).unwrap_or(false)
            });
            if let Some(i) = shown.filter(|i| *i > 0) { n.props.spec.insert("cb_show".into(), i.to_string()); }
            // One condition per branch but the last (ELSE), so the panel lists them all. Each branch's condition is its
            // visibility in the archive: the builder's condition (its value, and its description as the shown text).
            let mut shown = vec![];
            let count = n.children.len().saturating_sub(1).max(1);
            for i in 0..count {
                let Some(child) = n.children.get_mut(i) else { break };
                // The branch's own visibility, else its placeholder's in the archive (the placeholder isn't kept).
                let b = child.props.bindings.remove("visible").or_else(|| {
                    let file = branches.get(i).and_then(|b| text_of(b, "key")).and_then(|k| yaml(self.files, &format!("{dir}/id-{k}.yaml")))?;
                    let mut props = WidgetProps::default();
                    self.visibility(&mut props, file.get("props")?, owner);
                    if let Some(raw) = props.spec.remove(crate::ff_import_actions::RAW_VISIBLE) { n.props.spec.insert(format!("{}{i}", crate::ff_import_actions::RAW_CONDITION), raw); }
                    props.bindings.remove("visible")
                });
                let b = b.or_else(|| { child.props.spec.remove(crate::ff_import_actions::RAW_VISIBLE).map(|raw| { n.props.spec.insert(format!("{}{i}", crate::ff_import_actions::RAW_CONDITION), raw); }); None });
                let raw = n.props.spec.contains_key(&format!("{}{i}", crate::ff_import_actions::RAW_CONDITION));
                shown.push(b.as_ref().map(|b| if b.shown.is_empty() { "condition".to_string() } else { b.shown.clone() }).unwrap_or_else(|| if raw { "condition".into() } else { String::new() }));
                if let Some(b) = b { n.props.bindings.insert(crate::widgets::conditional_builder::condition_key(i), b); }
            }
            *n.props.label_mut() = shown.first().cloned().unwrap_or_default();
            if n.children.len() > 2 { n.props.spec.insert("else_if".into(), shown[1..].join("\n")); }
        }
        self.read_query(&mut n, &file, &key, owner);
        self.query_widgets(&mut n, &file);
        if n.inspector.backend.is_some() { self.queries += 1; }
        // A list query (Firestore, Supabase…) on a list generates its children without a « generatorVariable »: the
        // builder shows its template and faded copies (Meal Planner's meals grid), its items named as FlutterFlow does
        // (« gridViewMealsRecord »).
        if n.inspector.backend.is_some() && file.get("generatorVariable").is_none() && n.children.len() == 1
            && matches!(n.kind, Kind::ListView | Kind::GridView | Kind::Column | Kind::Row | Kind::Wrap)
            && at(&file, "databaseRequest.returnParameter.dataType.listType").is_some() {
            let collection = text_of(&file, "databaseRequest.returnParameter.dataType.subType.collectionIdentifier.name")
                .or_else(|| text_of(&file, "databaseRequest.returnParameter.dataType.subType.tableIdentifier.name")).unwrap_or_default();
            let mut item: String = ty.chars().next().map(|c| c.to_ascii_lowercase()).into_iter().chain(ty.chars().skip(1)).collect();
            item.push_str(&crate::codegen::pascal(&collection));
            item.push_str("Record");
            n.props.spec.insert("generator".into(), item);
        }
        // Generated children ("generatorVariable"): from an app state list, kept as the list's
        // source; the fields its template shows point at this list.
        if let Some(generator) = file.get("generatorVariable") {
            let name = text_of(generator, "identifier.name").unwrap_or_else(|| "item".into());
            // Marks the builder's template-and-copies view (render::builder_copies).
            n.props.spec.insert("generator".into(), name.clone());
            let var = generator.get("variable").cloned().unwrap_or(Value::Null);
            // From a backend query or a field of its document (Meal Planner's « Select your diet »: the page's document's
            // diet_options): FlutterFlow's canvas repeats the template without data.
            if matches!(text_of(&var, "source").as_deref(), Some("FIRESTORE_REQUEST" | "SUPABASE_REQUEST" | "POSTGRES_QUERY" | "SQLITE_QUERY" | "API_CALL" | "ALGOLIA_REQUEST")) {
                n.props.spec.insert("generator_query".into(), "true".into());
            }
            let plain = var.get("operations").is_none_or(|o| o.as_array().is_some_and(|a| a.is_empty()));
            let state = self.local_name(&var);
            if let (Some(state), true, Some("APP_STATE")) = (state, plain, self.state_kind(&var).as_deref()) {
                let mut b = Binding::new(Source::AppState, &state);
                b.ty = Some(VarType::String);
                n.inspector.dynamic = Some(crate::inspector::DynamicChildren { variable: name.clone(), value: Some(b), max_items: 0 });
            } else if let (Some("FIRESTORE_REQUEST" | "POSTGRES_QUERY"), Some(true)) = (text_of(&var, "source").as_deref(), text_of(&var, "nodeKeyRef.key").map(|k| k == key)) {
                // Its own query's documents or rows (crate::ff_import_query_lists).
                let mut b = Binding::new(Source::BackendQuery, format!("query{}", n.id));
                b.page = Some(n.id);
                b.ty = Some(VarType::Json);
                n.inspector.dynamic = Some(crate::inspector::DynamicChildren { variable: name.clone(), value: Some(b), max_items: 0 });
            } else if let (Some("API_CALL"), Some(query)) = (text_of(&var, "source").as_deref(), text_of(&var, "nodeKeyRef.key")) {
                // The response of the query of a widget around it (« apiResponseField: DATA_STRUCT », the call's
                // list): pointed at once that widget is built (above).
                let mut b = Binding::new(Source::BackendQuery, format!("query@{query}"));
                b.ty = Some(VarType::Json);
                n.inspector.dynamic = Some(crate::inspector::DynamicChildren { variable: name.clone(), value: Some(b), max_items: 0 });
            } else {
                // Filtered, sorted or chosen by conditions (« getUserMedia », « appOnBoard », « menu »…): computed by a code
                // expression over the variables it reads (`code_of`). Before, these lists showed their template once in the
                // app, with empty values (VocoStar's library, clones, vocals, onboarding).
                let mut args = BTreeMap::new();
                let code = self.code_of(&var, owner, None, &mut args);
                if let Some(code) = code {
                    args.insert("expression".into(), Input { ty: VarType::String, value: code, variable: None });
                    let mut b = Binding::new(Source::CustomExpression, crate::variable_sources::CODE);
                    b.args = args;
                    b.ty = Some(VarType::Json);
                    // What the panel shows: FlutterFlow's description of the list and its operations.
                    b.shown = self.describe_variable(&var).unwrap_or_default();
                    n.inspector.dynamic = Some(crate::inspector::DynamicChildren { variable: name.clone(), value: Some(b), max_items: 0 });
                } else if !var.is_null() {
                    // A list this reader can't say as an expression (a custom function over a query's documents, a
                    // search's results, a widget's value…): kept as the archive has it, for the actions' reader to make
                    // it a value (`ff_import_actions::RAW_GENERATOR`); its template's fields are bound to its item
                    // meanwhile, and go back to their labels if it can't (`unbind_items`).
                    n.props.spec.insert(crate::ff_import_actions::RAW_GENERATOR.into(), var.to_string());
                }
            }
            let id = n.id;
            let generates = n.inspector.dynamic.is_some() || n.props.spec.contains_key(crate::ff_import_actions::RAW_GENERATOR);
            // The fields of the item its template shows (« item@<this list's key>.title », `item_binding`): bound to this
            // list's item, in the widgets' props, the values passed to components and the lists nested in it.
            let prefix = format!("item@{key}");
            let bind = |b: &mut Binding| {
                if b.source != Source::DynamicItem { return; }
                if let Some(rest) = b.name.strip_prefix(&prefix).filter(|r| r.is_empty() || r.starts_with('.')) {
                    b.name = format!("{name}{rest}");
                    b.page = Some(id);
                } else if b.page.is_none() && b.name.starts_with("item.") {
                    b.name = b.name.replacen("item.", &format!("{name}."), 1);
                    b.page = Some(id);
                }
            };
            for child in n.children.iter_mut() {
                child.walk_mut(&mut |c| {
                    if !generates {
                        // A list the rebuild can't generate leaves its fields as their labels: no item variable exists in
                        // the generated code.
                        let ours = |b: &Binding| b.source == Source::DynamicItem && (b.name.strip_prefix(&prefix).is_some_and(|r| r.is_empty() || r.starts_with('.')) || (b.page.is_none() && b.name.starts_with("item.")));
                        c.props.bindings.retain(|_, b| { let mut uses = false; each_binding(b, &mut |b| uses |= ours(b)); !uses });
                        // A component given one shows its parameter's label (« [dietType] »: Meal Planner's diets, as
                        // FlutterFlow's canvas shows them).
                        for (name, input) in c.inspector.component_arguments.iter_mut() {
                            let mut uses = false;
                            if let Some(b) = input.variable.as_deref_mut() { each_binding(b, &mut |b| uses |= ours(b)); }
                            if uses {
                                input.variable = None;
                                if input.value.is_empty() && input.ty == VarType::String { input.value = format!("[{name}]"); }
                            }
                        }
                        // The values of its queries too (a Document from Reference given the item's reference).
                        for input in query_inputs(c) {
                            let mut uses = false;
                            if let Some(b) = input.variable.as_deref_mut() { each_binding(b, &mut |b| uses |= ours(b)); }
                            if uses { input.variable = None; }
                        }
                        // And a custom widget's parameters (left empty: nothing names the item).
                        for value in c.props.custom_args_mut().values_mut() {
                            let Some(mut b) = crate::bindings::bound(value) else { continue };
                            let mut uses = false;
                            each_binding(&mut b, &mut |b| uses |= ours(b));
                            if uses { value.clear(); }
                        }
                        return;
                    }
                    for b in c.props.bindings.values_mut() { each_binding(b, &mut |b| bind(b)); }
                    // The values given to a custom widget's parameters (`bindings::bound_value` texts): Kumquat's
                    // SlidingTile read `itemColumnDmsw4i6l`, not the list's item.
                    for value in c.props.custom_args_mut().values_mut() {
                        let Some(mut b) = crate::bindings::bound(value) else { continue };
                        each_binding(&mut b, &mut |b| bind(b));
                        *value = crate::bindings::bound_value(&b);
                    }
                    // With the values a custom function is given (`passed_variable`).
                    for input in c.inspector.component_arguments.values_mut() {
                        if let Some(b) = input.variable.as_deref_mut() { each_binding(b, &mut |b| bind(b)); }
                    }
                    if let Some(d) = c.inspector.dynamic.as_mut().and_then(|d| d.value.as_mut()) {
                        for input in d.args.values_mut() {
                            if let Some(b) = input.variable.as_deref_mut() { bind(b); }
                        }
                    }
                    for input in query_inputs(c) {
                        if let Some(b) = input.variable.as_deref_mut() { each_binding(b, &mut |b| bind(b)); }
                    }
                });
            }
        }
        if let Some(key) = text_of(entry, "key") { self.widget_keys.insert(key, n.id); }
        n.animations = animations(&file);
        animation_options(&file, &mut n.inspector.animation_options);
        Some(n)
    }

    /// What every widget may have: padding, expansion, its own alignment (an Align around it)
    /// and opacity.
    fn common(&mut self, p: &mut WidgetProps, v: &Value) {
        if let Some(pad) = v.get("padding").and_then(padding_of) { p.padding = pad; }
        // The screen sizes it's hidden on (Treads.io's side rail and desktop header, hidden on phones).
        if let Some(r) = v.get("responsiveVisibility") {
            let shown = |k: &str| flag(r, k) != Some(true);
            p.responsive_visibility = crate::responsive::Visibility { mobile: shown("phoneHidden"), tablet: shown("tabletHidden"), tablet_landscape: shown("tabletLandscapeHidden"), desktop: shown("desktopHidden") };
        }
        // A visibility setting of any kind: the Widget Tree's eye (FlutterFlow 7.2.44, VocoStar captures 05 and 07).
        if at(v, "visibility.visibleValue").is_some() { p.spec.insert("conditional_visibility".into(), "1".into()); }
        // Conditional visibility: the builder hides a widget bound to a condition whose most recent
        // value is false (VocoStar CardCloneList's Lottie, hidden in the person's FlutterFlow; the
        // ones at true show). A fixed value doesn't hide it (UserRecordVideo's Stop row shows
        // with mostRecentInputValue false). Kept as a condition the builder doesn't show.
        if at(v, "visibility.visibleValue.variable").is_some() && at(v, "visibility.visibleValue.mostRecentInputValue").and_then(Value::as_bool) == Some(false) {
            let name = text_of(v, "visibility.visibleValue.variable.functionCall.values.0.variable.baseVariable.widgetClass.paramIdentifier.name")
                .or_else(|| text_of(v, "visibility.visibleValue.variable.baseVariable.localState.fieldIdentifier.name"))
                .unwrap_or_else(|| "condition".into());
            p.visible_if = name;
            p.show_in_builder = false;
        }
        match text_of(v, "expanded.expandedType").as_deref() {
            Some("EXPANDED") => p.flex = 1,
            // Flexible(flex: 1): the flag alone left flex 0, which neither the canvas nor the export applies (VocoStar
            // onboard01's bottom Column: « non-zero flex but incoming height constraints are unbounded » in the app).
            Some("FLEXIBLE") => { p.flex = 1; p.flexible = true; }
            Some("UNEXPANDED") => p.flex = 0,
            _ => {}
        }
        // An alignment with one axis written: the other is 0 (VocoStar ButtonSettings' chevron: x 0.9).
        let (ax, ay) = (num(v, "alignment.xValue.inputValue"), num(v, "alignment.yValue.inputValue"));
        if ax.is_some() || ay.is_some() {
            p.spec.insert("align_self".into(), format!("{},{}", ax.unwrap_or(0.0), ay.unwrap_or(0.0)));
        }
        if let Some(o) = num(v, "opacity.opacityValue.inputValue").filter(|o| *o < 1.0) {
            p.opacity.value = Input::literal(VarType::Double, o.to_string());
        }
    }

    /// Conditional visibility (« visibility.visibleValue.variable »): the condition as FlutterFlow computes it, a code
    /// expression over the variables it reads bound to « visible » (VocoStar MenuBottom's switch: shown when the
    /// component's type is 'home', `if (widget.type == 'home')` in its code), with FlutterFlow's description
    /// (« type == 'home' »). Show in UI Builder is its most recent value: a false one hides it in the builder (VocoStar
    /// CardCloneList's Lottie). A condition the rebuild can't compute keeps `common`'s.
    fn visibility(&mut self, p: &mut WidgetProps, v: &Value, owner: Option<u64>) {
        let Some(value) = at(v, "visibility.visibleValue").filter(|value| value.get("variable").is_some()) else { return };
        let mut args = BTreeMap::new();
        // A condition this reader can't say as an expression: kept as it is, for the actions' reader to make it a value
        // (`ff_import_actions::conditions`).
        let Some(code) = self.code_of(value, owner, None, &mut args) else { p.spec.insert(crate::ff_import_actions::RAW_VISIBLE.into(), value.to_string()); return };
        args.insert("expression".into(), Input { ty: VarType::String, value: code, variable: None });
        let mut b = Binding::new(Source::CustomExpression, crate::variable_sources::CODE);
        b.args = args;
        b.ty = Some(VarType::Boolean);
        b.shown = self.describe_condition(value).unwrap_or_default();
        p.bindings.insert("visible".into(), b);
        p.visible_if.clear();
        p.show_in_builder = value.get("mostRecentInputValue").and_then(Value::as_bool) != Some(false);
        // Shown by the mode alone (Is Dark Mode, or its negation): FlutterFlow's canvas, in light mode, shows the light
        // one only (FinWallet's two logos were drawn side by side).
        let var = value.get("variable").unwrap_or(&Value::Null);
        if value.get("mostRecentInputValue").is_none() && text_of(var, "source").as_deref() == Some("GLOBAL_PROPERTIES") {
            let property = text_of(var, "baseVariable.globalProperties.property").unwrap_or_default();
            let negated = var.get("operations").and_then(Value::as_array).is_some_and(|o| o.len() == 1 && o[0].get("negate").is_some());
            let dark = match property.as_str() { "IS_DARK_MODE" | "DARK_MODE" => Some(true), "IS_LIGHT_MODE" | "LIGHT_MODE" => Some(false), _ => None };
            if let Some(dark) = dark { p.show_in_builder = dark == negated; }
        }
    }

    /// A condition as FlutterFlow's chip writes it: « type == 'home' », « job is true », else the value's description.
    fn describe_condition(&self, value: &Value) -> Option<String> {
        let var = value.get("variable").unwrap_or(value);
        let Some(call) = var.get("functionCall").filter(|_| text_of(var, "source").as_deref() == Some("FUNCTION_CALL")) else { return self.describe_variable(var) };
        let values = call.get("values").and_then(Value::as_array).cloned().unwrap_or_default();
        if let Some(op) = text_of(call, "combineConditions.operator") {
            let parts: Vec<String> = values.iter().filter_map(|x| self.describe_condition(x)).collect();
            return Some(parts.join(if op == "OR_OP" || op == "OR" { " OR " } else { " AND " }));
        }
        let relation = text_of(call, "condition.relation")?;
        let a = values.first().and_then(|x| self.describe_variable(x)).unwrap_or_default();
        let b = values.get(1).and_then(|x| self.describe_variable(x)).unwrap_or_default();
        Some(match relation.as_str() {
            "EQUAL_TO" => format!("{a} == {b}"), "NOT_EQUAL_TO" => format!("{a} != {b}"),
            "LESS_THAN" => format!("{a} < {b}"), "LESS_THAN_OR_EQUAL_TO" => format!("{a} <= {b}"),
            "GREATER_THAN" => format!("{a} > {b}"), "GREATER_THAN_OR_EQUAL_TO" => format!("{a} >= {b}"),
            "EXISTS_AND_NON_EMPTY" => format!("{a} is set and not empty"), "DOES_NOT_EXIST_OR_IS_EMPTY" => format!("{a} is not set or empty"),
            "IS_TRUE" => format!("{a} is true"), "IS_FALSE" => format!("{a} is false"),
            other => format!("{a} {} {b}", words(other).to_lowercase()),
        })
    }

    /// The settings of a widget's `props`.
    fn apply(&mut self, n: &mut Node, v: &Value, owner: Option<u64>) {
        let kind = n.kind;
        let p = &mut n.props;
        self.common(p, v);
        self.visibility(p, v, owner);
        match kind {
            Kind::Text => {
                let t = v.get("text").cloned().unwrap_or(Value::Null);
                // The theme style (Body Medium when none) with the colour the project's theme gives it.
                *p.style_mut() = text_of(&t, "themeStyle").map(|s| theme_style(&s)).unwrap_or_else(|| "Body Medium".into());
                *p.color_mut() = self.style_colours.get(p.style()).cloned().unwrap_or_else(|| ColorRef::theme(Theme::style_default_color(p.style())));
                if let Some(s) = self.text(p, "text", Some(&t), owner) { *p.text_mut() = s; }
                if let Some(c) = colour(&t, "colorValue") { *p.color_mut() = c; } else { self.bind_parameter(p, "color", t.get("colorValue"), owner, VarType::Color); }
                self.bind_conditional_colour(p, "color", t.get("colorValue"), owner);
                if let Some(lines) = num(&t, "maxLinesValue.inputValue") { *p.max_lines_mut() = lines as u32; }
                if let Some(size) = num(&t, "fontSizeValue.inputValue") { *p.font_size_mut() = size; }
                if let Some(w) = text_of(&t, "fontWeightValue.inputValue") {
                    let weight = w.trim_start_matches('w').parse::<u32>().unwrap_or(400);
                    // The weight as written (the panel's Font Weight, FontWeight.w700 in the code), Bold for w600.
                    *p.bold_mut() = weight == 600;
                    p.button_mut().font_weight = weight as u16;
                    // Written lighter than a bold theme style: drawn regular (VocoStar FAQ, w400).
                    if weight < 600 { p.spec.insert("weight_regular".into(), "1".into()); }
                    // Any other weight as it is (a w500, a w700: written as such, as FlutterFlow does; they were
                    // regular or semi-bold).
                    if weight != 600 && weight != 400 { p.button_mut().font_weight = weight as u16; }
                }
                if let Some(italic) = flag(&t, "italicValue.inputValue") { *p.italic_mut() = italic; }
                // A style written on the widget: its own family too.
                if text_of(&t, "themeStyle").as_deref() == Some("CUSTOM") {
                    if let Some(f) = text_of(&t, "fontFamily").filter(|f| !f.is_empty()) { p.button_mut().font_family = f; }
                }
                *p.text_align_mut() = match text_of(&t, "textAlignValue.inputValue").as_deref() { Some("ALIGN_CENTER") => TextAlignment::Center, Some("ALIGN_END") | Some("ALIGN_RIGHT") => TextAlignment::End, Some("ALIGN_JUSTIFY") => TextAlignment::Justify, _ => TextAlignment::Start };
            }
            Kind::Button => {
                let b = v.get("button").cloned().unwrap_or(Value::Null);
                if let Some(s) = self.text(p, "text", b.get("text"), owner) { *p.text_mut() = s; }
                // No style of its own: 14 dp regular in the original's builder (AppointmentDetailPage,
                // "Annuler le rendez-vous"), i.e. Body Medium, not the new-button Title Small.
                match text_of(&b, "text.themeStyle") { Some(style) => *p.style_mut() = theme_style(&style), None => { *p.style_mut() = "Body Medium".into(); *p.bold_mut() = false; } }
                if let Some(c) = colour(&b, "text.colorValue") { *p.color_mut() = c; }
                self.bind_conditional_colour(p, "color", at(&b, "text.colorValue"), owner);
                if let Some(size) = num(&b, "text.fontSizeValue.inputValue") { *p.font_size_mut() = size; }
                if let Some(c) = colour(&b, "fillColorValue") { *p.fill_mut() = c; }
                self.bind_conditional_colour(p, "fill", b.get("fillColorValue"), owner);
                if let Some(c) = colour(&b, "borderColorValue") { *p.border_color_mut() = c; }
                if let Some(w) = num(&b, "borderWidthValue.inputValue") { *p.border_width_mut() = w; }
                if let Some(r) = radius(&b, "borderRadius") { *p.radius_mut() = r; }
                if let Some(e) = num(&b, "elevationValue.inputValue") { *p.elevation_mut() = e; }
                if let Some(icon) = icon_name(&b, "iconValue.inputValue") { *p.icon_mut() = icon; }
                // An icon the component's caller passes: bound to it, its UI Builder icon meanwhile
                // (VocoStar CardToken's "Upgrade plan" crown, passed by SettingsUser).
                else if self.bind_parameter(p, "icon", b.get("iconValue"), owner, VarType::String) {
                    if let Some(name) = at(&b, "iconValue.variable.uiBuilderValue.icon.iconDataValue.inputValue").and_then(icon_value) { *p.icon_mut() = name; }
                }
                if let Some(size) = num(&b, "iconValue.inputValue.sizeValue.inputValue") { *p.icon_size_mut() = size; }
                if let Some(c) = colour(&b, "iconValue.inputValue.colorValue") { p.button_mut().icon_color = c; }
                if let Some(w) = text_of(&b, "text.fontWeightValue.inputValue") { p.button_mut().font_weight = w.trim_start_matches('w').parse().unwrap_or(0); }
                if colour(&b, "fillColorValue").is_none() { self.bind_parameter(p, "fill", b.get("fillColorValue"), owner, VarType::Color); }
                // Its padding around it (the generated Padding) apart from the button's own inner
                // padding, 16 / 0 / 16 / 0 unless written (VocoStar UserSignAccount: 16 below
                // "Continue with Apple" parts it from Google).
                if let Some(o) = v.get("padding").and_then(padding_of).filter(|o| *o != [0.0; 4]) {
                    p.spec.insert("outer_padding".into(), o.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(","));
                }
                p.padding = b.get("innerPadding").and_then(padding_of).unwrap_or([16.0, 0.0, 16.0, 0.0]);
                dimensions(p, &b, "dimensions");
            }
            Kind::Container => {
                let c = v.get("container").cloned().unwrap_or(Value::Null);
                // A container without a colour shows none.
                *p.fill_mut() = colour(&c, "boxDecoration.colorValue").unwrap_or(ColorRef::None);
                if *p.fill() == ColorRef::None { self.bind_parameter(p, "fill", at(&c, "boxDecoration.colorValue"), owner, VarType::Color); }
                self.bind_conditional_colour(p, "fill", at(&c, "boxDecoration.colorValue"), owner);
                if let Some(b) = colour(&c, "boxDecoration.borderColorValue").or_else(|| colour(&c, "boxDecoration.border.colorValue")) { *p.border_color_mut() = b; }
                if let Some(w) = num(&c, "boxDecoration.border.widthValue.inputValue") { *p.border_width_mut() = w; }
                // A shadow (blur and offset) reads as the box's elevation.
                if let Some(blur) = num(&c, "boxDecoration.boxShadow.blurRadiusValue.inputValue").filter(|b| *b > 0.0) {
                    p.container_mut().box_shadow = true;
                    *p.elevation_mut() = p.elevation().max(blur / 3.0);
                    // The Box Shadow's own values: those of the elevation (blur 3 ×, offset 1 ×).
                    let e = p.elevation() as f64;
                    p.spec.insert("shadow_blur".into(), crate::shaders::dart_double(e * 3.0));
                    p.spec.insert("shadow_dy".into(), crate::shaders::dart_double(e));
                }
                if let Some(path) = text_of(&c, "boxDecoration.image.pathValue.inputValue")
                    .or_else(|| text_of(&c, "boxDecoration.image.pathValue.variable.uiBuilderValue.serializedValue"))
                    .or_else(|| text_of(&c, "boxDecoration.image.pathValue.variable.defaultValue.serializedValue"))
                    .or_else(|| text_of(&c, "boxDecoration.image.pathValue.mostRecentInputValue")).filter(|v| !v.trim().is_empty()) {
                    p.container_mut().background_image = self.asset(&path);
                    if let Some(fit) = text_of(&c, "boxDecoration.image.fit").and_then(|f| f.strip_prefix("FF_BOX_FIT_").map(str::to_lowercase)) {
                        let fit = match fit.as_str() { "fit_width" => "fitWidth".to_string(), "fit_height" => "fitHeight".to_string(), "scale_down" => "scaleDown".to_string(), f => f.to_string() };
                        p.spec.insert("bg_fit".into(), fit);
                    }
                }
                if let Some(w) = num(&c, "minDimensions.width.pixelsValue.inputValue").filter(|v| v.is_finite()) { p.container_mut().min_width = w; }
                if let Some(h) = num(&c, "minDimensions.height.pixelsValue.inputValue").filter(|v| v.is_finite()) { p.container_mut().min_height = h; }
                if let Some(w) = num(&c, "maxDimensions.width.pixelsValue.inputValue").filter(|v| v.is_finite()) { p.container_mut().max_width = w; }
                if let Some(h) = num(&c, "maxDimensions.height.pixelsValue.inputValue").filter(|v| v.is_finite()) { p.container_mut().max_height = h; }
                if let Some(w) = num(&c, "boxDecoration.borderWidthValue.inputValue") { *p.border_width_mut() = w; }
                if let Some(r) = radius(&c, "boxDecoration.borderRadius") { *p.radius_mut() = r; }
                if text_of(&c, "boxDecoration.boxShape").as_deref() == Some("FF_BOX_SHAPE_CIRCLE") { *p.radius_mut() = 999.0; }
                if let Some(e) = num(&c, "elevationValue.inputValue") { *p.elevation_mut() = e; }
                // A container takes its content's size until given one.
                p.width_mode = SizeMode::Auto;
                p.height_mode = SizeMode::Auto;
                dimensions(p, &c, "dimensions");
                // One axis written: the other is 0 (FlutterFlow leaves a 0 out); the panel shows it set (spec "child_align").
                let (cx, cy) = (num(&c, "childAlignment.xValue.inputValue"), num(&c, "childAlignment.yValue.inputValue"));
                if cx.is_some() || cy.is_some() || at(&c, "childAlignment").is_some_and(|a| a.as_object().is_some_and(|o| !o.is_empty())) {
                    let (x, y) = (cx.unwrap_or(0.0), cy.unwrap_or(0.0));
                    *p.align_mut() = Align9 { x: x.round().clamp(-1.0, 1.0) as i8, y: y.round().clamp(-1.0, 1.0) as i8 };
                    p.spec.insert("child_align".into(), "set".into());
                }
                else {
                    // No child alignment: Flutter's Container hands its own size to the child (top
                    // left, stretched where the box is sized), as the original shows it (VocoStar
                    // UserVocals capture: the chips row at the top of its box, 2026-11-15).
                    *p.align_mut() = Align9 { x: -1, y: -1 };
                    p.spec.insert("fill_child".into(), "1".into());
                }
            }
            Kind::Column | Kind::Row => {
                let c = v.get(if kind == Kind::Row { "row" } else { "column" }).cloned().unwrap_or(Value::Null);
                if let Some(m) = text_of(&c, "mainAxisAlignmentValue.inputValue").or_else(|| text_of(&c, "mainAxisAlignment")) { *p.main_axis_mut() = main_axis(&m); }
                // Left out, the cross axis is Flutter's default: centred.
                *p.cross_axis_mut() = text_of(&c, "crossAxisAlignmentValue.inputValue").or_else(|| text_of(&c, "crossAxisAlignment")).map(|x| cross_axis(&x)).unwrap_or(CrossAxis::Center);
                if let Some(s) = num(&c, "listSpacing.spacingValue.inputValue") { *p.spacing_mut() = s; }
                // Spacing before the first child and after the last (VocoStar onboard04: 15 under
                // "Enable Notifications").
                if let Some(s) = num(&c, "listSpacing.startSpacingValue.inputValue") { p.list_view_mut().start_spacing = Some(s); }
                if let Some(s) = num(&c, "listSpacing.endSpacingValue.inputValue") { p.list_view_mut().end_spacing = Some(s); }
                if let Some(scroll) = flag(&c, "scrollable") { p.scroll_mut().scrollable = scroll; }
                // Main Axis Size: min (the original's minSizeValue), else Flutter's max.
                if at(&c, "minSizeValue.inputValue").and_then(Value::as_bool) == Some(true) {
                    n.inspector.widget_fields.insert("mainAxisSize".into(), Input::literal(VarType::String, "min"));
                }
            }
            Kind::Stack => {
                let s = v.get("stack").cloned().unwrap_or(Value::Null);
                dimensions(p, &s, "dimensions");
                let (sx, sy) = (num(&s, "childAlignment.xValue.inputValue"), num(&s, "childAlignment.yValue.inputValue"));
                if sx.is_some() || sy.is_some() {
                    let (x, y) = (sx.unwrap_or(0.0), sy.unwrap_or(0.0));
                    *p.align_mut() = Align9 { x: x.round().clamp(-1.0, 1.0) as i8, y: y.round().clamp(-1.0, 1.0) as i8 };
                }
            }
            Kind::Icon => {
                let i = v.get("icon").cloned().unwrap_or(Value::Null);
                if let Some(name) = at(&i, "iconDataValue.inputValue").and_then(icon_value) { *p.icon_mut() = name; }
                if let Some(size) = num(&i, "sizeValue.inputValue") { *p.icon_size_mut() = size; }
                if let Some(c) = colour(&i, "colorValue") { *p.color_mut() = c; } else { self.bind_parameter(p, "color", i.get("colorValue"), owner, VarType::Color); }
                self.bind_conditional_colour(p, "color", i.get("colorValue"), owner);
                // The whole icon passed by the component's caller (a widget property): the caller's
                // icon in Flutter's default colour, else the UI Builder icon (VocoStar SettingsUser
                // rows: black privacy, language, support icons, 2026-11-15).
                if self.bind_parameter(p, "icon", Some(&i), owner, VarType::String) {
                    if let Some(name) = at(&i, "variable.uiBuilderValue.icon.iconDataValue.inputValue").and_then(icon_value) { *p.icon_mut() = name; }
                    *p.color_mut() = colour(&i, "variable.uiBuilderValue.icon.colorValue").unwrap_or_else(|| ColorRef::theme("Primary Text"));
                }
            }
            Kind::IconButton => {
                let i = v.get("iconButton").cloned().unwrap_or(Value::Null);
                if let Some(name) = at(&i, "iconValue.inputValue.iconDataValue.inputValue").and_then(icon_value) { *p.icon_mut() = name; }
                if let Some(size) = num(&i, "iconValue.inputValue.sizeValue.inputValue") { *p.icon_size_mut() = size; }
                if let Some(c) = colour(&i, "iconValue.inputValue.colorValue") { *p.color_mut() = c; }
                *p.fill_mut() = colour(&i, "fillColorValue").unwrap_or(ColorRef::None);
                if let Some(c) = colour(&i, "borderColorValue") { *p.border_color_mut() = c; }
                if let Some(w) = num(&i, "borderWidthValue.inputValue") { *p.border_width_mut() = w; }
                if let Some(r) = num(&i, "borderRadiusValue.inputValue") { *p.radius_mut() = r; }
                if let Some(size) = num(&i, "buttonSize.pixelsValue.inputValue") { p.width = size; }
            }
            Kind::Image | Kind::CircleImage => {
                // Only the archive's own picture: not the palette's sample photo for a new image.
                p.image_path_mut().clear();
                let i = v.get("image").cloned().unwrap_or(Value::Null);
                if let Some(path) = text_of(&i, "pathValue.inputValue") { *p.image_path_mut() = self.asset(&path); }
                else {
                    // Another variable (an App State field, a struct's field read with operations, a document's): bound once
                    // the project's variables are read (`ff_import_actions::import`), as a Text's value is.
                    // A component parameter read with operations (a struct's field: `user → avatar`) is that expression,
                    // not the parameter itself.
                    let parameter_field = text_of(&i, "pathValue.variable.source").as_deref() == Some("WIDGET_CLASS_PARAMETER")
                        && i.pointer("/pathValue/variable/operations").and_then(Value::as_array).is_some_and(|o| !o.is_empty());
                    if parameter_field || !self.bind_parameter(p, "image_path", i.get("pathValue"), owner, VarType::ImagePath) {
                        if let Some(value) = i.get("pathValue").filter(|v| v.get("variable").is_some()) {
                            p.spec.insert(crate::ff_import_actions::raw_bind_key("image_path", VarType::ImagePath), value.to_string());
                        }
                    }
                    // A path from a variable: the original's builder draws nothing until it has one
                    // (VocoStar onboard00 and UserClone captures, 2026-11-15).
                    // Its UI Builder value is what the builder shows meanwhile (VocoStar CardVocalList).
                    // Else the last picture typed before the binding (`mostRecentInputValue`), which FlutterFlow's builder
                    // keeps showing (UpHomes' and Meal Planner's photos of a bound document).
                    match ["pathValue.variable.uiBuilderValue.serializedValue", "pathValue.variable.defaultValue.serializedValue", "pathValue.mostRecentInputValue"].iter()
                        .find_map(|k| text_of(&i, k).filter(|v| !v.trim().is_empty())) {
                        Some(shown) => { p.spec.insert("builder_image".into(), self.asset(&shown)); }
                        // No path at all draws nothing either (VocoStar index: an empty network image).
                        None => { p.spec.insert("image_unset".into(), "1".into()); }
                    }
                }
                dimensions(p, &i, "dimensions");
                if let Some(r) = radius(&i, "borderRadius") { *p.radius_mut() = r; }
                *p.image_fit_mut() = match text_of(&i, "fit").as_deref() {
                    Some("FF_BOX_FIT_CONTAIN") => ImageFit::Contain, Some("FF_BOX_FIT_FILL") => ImageFit::Fill, Some("FF_BOX_FIT_FIT_WIDTH") => ImageFit::FitWidth,
                    Some("FF_BOX_FIT_FIT_HEIGHT") => ImageFit::FitHeight, Some("FF_BOX_FIT_NONE") => ImageFit::None, Some("FF_BOX_FIT_SCALE_DOWN") => ImageFit::ScaleDown,
                    _ => ImageFit::Cover,
                };
            }
            Kind::TextField => {
                let t = v.get("textField").cloned().unwrap_or(Value::Null);
                if let Some(s) = self.text(p, "label", at(&t, "inputDecoration.labelText"), owner) { *p.label_mut() = s; }
                if let Some(s) = self.text(p, "hint", at(&t, "inputDecoration.hintText"), owner) { *p.hint_mut() = s; }
                if let Some(lines) = num(&t, "maxLinesValue.inputValue") {
                    *p.max_lines_mut() = lines as u32;
                    // Its Max Lines field, which the panel shows and the code writes (`maxLines:`): a multi-line field
                    // was exported on one line.
                    n.inspector.widget_fields.insert("maxLines".into(), Input::literal(VarType::Integer, (lines.max(0.0) as i64).to_string()));
                }
                if let Some(lines) = num(&t, "minLinesValue.inputValue") { n.inspector.widget_fields.insert("minLines".into(), Input::literal(VarType::Integer, (lines.max(0.0) as i64).to_string())); }
                if flag(&t, "passwordField").unwrap_or(false) { *p.obscure_mut() = true; }
            }
            Kind::ListView => {
                let l = v.get("listView").cloned().unwrap_or(Value::Null);
                if let Some(s) = num(&l, "listSpacing.spacingValue.inputValue") { *p.spacing_mut() = s; }
                // Spacing before the first child and after the last (VocoStar onboard04: 15 under
                // "Enable Notifications").
                if let Some(s) = num(&l, "listSpacing.startSpacingValue.inputValue") { p.list_view_mut().start_spacing = Some(s); }
                if let Some(s) = num(&l, "listSpacing.endSpacingValue.inputValue") { p.list_view_mut().end_spacing = Some(s); }
                // Reorderable (a ReorderableListView.builder, its On Reorder flow) and how an item is grabbed: Crypto
                // Portfolio's currencies were a plain list, their On Reorder never exported.
                if let Some(r) = flag(&l, "reorderable") { p.list_view_mut().reorderable = r; }
                match text_of(&l, "dragMode").as_deref() {
                    Some(m) if m.contains("ENTIRE") => p.list_view_mut().drag_handle = crate::model::DragHandle::EntireItem,
                    Some(m) if m.contains("CUSTOM") => p.list_view_mut().drag_handle = crate::model::DragHandle::Custom,
                    Some(_) => p.list_view_mut().drag_handle = crate::model::DragHandle::Default,
                    None => {}
                }
                if text_of(&l, "axis").as_deref() == Some("FF_AXIS_HORIZONTAL") {
                    n.inspector.widget_fields.insert("scrollDirection".into(), Input::literal(VarType::String, "horizontal"));
                }
                // Shrink Wrap, Primary, Reverse as FlutterFlow keeps them (VocoStar UserLibrary's menu: Shrink Wrap off,
                // `primary: false` in its code).
                for (key, path) in [("shrinkWrap", "shrinkWrapValue.inputValue"), ("primary", "primary"), ("reverse", "reverseValue.inputValue")] {
                    if let Some(on) = flag(&l, path) { n.inspector.widget_fields.insert(key.into(), Input::literal(VarType::Boolean, on.to_string())); }
                }
            }
            Kind::GridView => {
                let g = v.get("gridView").cloned().unwrap_or(Value::Null);
                // A count chosen by conditions shows its UI Builder value (VocoStar UserVocals: 3).
                if let Some(c) = num(&g, "crossAxisCountValue.inputValue").or_else(|| text_of(&g, "crossAxisCountValue.variable.uiBuilderValue.serializedValue").and_then(|v| v.parse().ok())) { *p.columns_mut() = c as u32; }
                if let Some(s) = num(&g, "crossAxisSpacingValue.inputValue") { *p.spacing_mut() = s; }
                if let Some(a) = num(&g, "childAspectRatioValue.inputValue") { *p.aspect_mut() = a; }
            }
            Kind::Divider => {
                let d = v.get("divider").cloned().unwrap_or(Value::Null);
                if let Some(c) = colour(&d, "colorValue") { *p.color_mut() = c; }
                if let Some(t) = num(&d, "thicknessValue.inputValue") { *p.border_width_mut() = t; p.height = t; }
                // Its height (the space it takes), indents and width (`lineWidth`).
                if let Some(h) = num(&d, "heightValue.inputValue").filter(|h| h.is_finite() && *h >= 0.0) { p.height = h; }
                if let Some(i) = num(&d, "indentValue.inputValue").filter(|i| i.is_finite()) { p.form_mut().indent = Some(i); }
                if let Some(i) = num(&d, "endIndentValue.inputValue").filter(|i| i.is_finite()) { p.form_mut().end_indent = Some(i); }
                if let Some(w) = num(&d, "widthValue.inputValue").filter(|w| w.is_finite() && *w > 0.0) { p.form_mut().line_width = Some(w); }
                // FFDivider.lineStyle (FFDividerLineStyle: SOLID, DASHED, DOTTED, DASHDOTTED).
                match text_of(&d, "lineStyle").as_deref() {
                    Some("DASHED") => { p.spec.insert("line_style".into(), "Dashed".into()); }
                    Some("DOTTED") => { p.spec.insert("line_style".into(), "Dotted".into()); }
                    Some("DASHDOTTED") => { p.spec.insert("line_style".into(), "Dash Dotted".into()); }
                    _ => {}
                }
            }
            Kind::Card => {
                let c = v.get("card").cloned().unwrap_or(Value::Null);
                if let Some(col) = colour(&c, "colorValue") { *p.fill_mut() = col; }
                if let Some(r) = radius(&c, "borderRadius") { *p.radius_mut() = r; }
                if let Some(e) = num(&c, "elevationValue.inputValue") { *p.elevation_mut() = e; }
            }
            Kind::RichTextSpan => {
                let t = at(v, "richTextSpan.textSpan").cloned().unwrap_or(Value::Null);
                if let Some(style) = text_of(&t, "themeStyle") { *p.style_mut() = theme_style(&style); }
                if let Some(s) = self.text(p, "text", Some(&t), owner) { *p.text_mut() = s; }
                if let Some(c) = colour(&t, "colorValue") { *p.color_mut() = c; }
                if let Some(size) = num(&t, "fontSizeValue.inputValue") { *p.font_size_mut() = size; }
                if let Some(w) = text_of(&t, "fontWeightValue.inputValue") {
                    // A span's weight as it is (its « bold » is FlutterFlow's default span's w700).
                    let weight = w.trim_start_matches('w').parse::<u32>().unwrap_or(400);
                    *p.bold_mut() = weight == 700;
                    if weight < 600 { p.spec.insert("weight_regular".into(), "1".into()); }
                    if weight != 700 && weight != 400 { p.button_mut().font_weight = weight as u16; }
                }
                if let Some(i) = flag(&t, "italicValue.inputValue") { *p.italic_mut() = i; }
                if let Some(u) = flag(&t, "underline") { *p.underline_mut() = u; }
            }
            Kind::RichText => { if let Some(style) = text_of(v, "richText.textStyle.themeStyle") { *p.style_mut() = theme_style(&style); } }
            Kind::Spacer => { if let Some(f) = num(v, "spacer.flexValue.inputValue") { p.flex = f as u32; } }
            Kind::Wrap => {
                // FFWrap (ff_protos, evidence/scaffold-deep/snapshot/text/classes.txt and objs.txt): spacingValue,
                // runSpacingValue, childAlignment and runAlignment (FFWrapAlignment), crossAxisAlignment
                // (FFWrapCrossAlignment), direction (FFAxis), verticalDirection, clipBehavior (FFClip).
                let w = v.get("wrap").cloned().unwrap_or(Value::Null);
                if let Some(s) = num(&w, "spacingValue.inputValue") { *p.spacing_mut() = s; }
                if let Some(s) = num(&w, "runSpacingValue.inputValue") { p.form_mut().run_spacing = s; }
                let alignment = |name: &str| match name {
                    "wrap_start" => Some("Start"), "wrap_end" => Some("End"), "wrap_center" => Some("Center"),
                    "wrap_space_between" => Some("Space Between"), "wrap_space_around" => Some("Space Around"), "wrap_space_evenly" => Some("Space Evenly"), _ => None,
                };
                if let Some(a) = text_of(&w, "childAlignment").as_deref().and_then(alignment) { p.form_mut().wrap_alignment = a.into(); }
                if let Some(a) = text_of(&w, "runAlignment").as_deref().and_then(alignment) { p.form_mut().run_alignment = a.into(); }
                match text_of(&w, "crossAxisAlignment").as_deref() {
                    Some("wrap_cross_start") => p.form_mut().wrap_cross = "Start".into(),
                    Some("wrap_cross_end") => p.form_mut().wrap_cross = "End".into(),
                    Some("wrap_cross_center") => p.form_mut().wrap_cross = "Center".into(),
                    _ => {}
                }
                match text_of(&w, "direction").as_deref() { Some("FF_AXIS_HORIZONTAL") => p.form_mut().wrap_vertical = false, Some("FF_AXIS_VERTICAL") => p.form_mut().wrap_vertical = true, _ => {} }
                match text_of(&w, "verticalDirection").as_deref() { Some("FF_VERTICAL_DIRECTION_DOWN") => p.form_mut().vertical_up = false, Some("FF_VERTICAL_DIRECTION_UP") => p.form_mut().vertical_up = true, _ => {} }
                match text_of(&w, "clipBehavior").as_deref() { Some("FF_CLIP_NONE") => p.form_mut().clip = "No clip".into(), Some("FF_CLIP_ANTI_ALIAS") => p.form_mut().clip = "Anti Alias".into(), _ => {} }
            }
            Kind::Switch => {
                let s = v.get("switchWidget").cloned().unwrap_or(Value::Null);
                if let Some(on) = flag(&s, "initialValueValue.inputValue") { *p.checked_mut() = on; }
                // Set from a variable (VocoStar MenuBottom's switch starts on Is Light Mode).
                if let Some(b) = at(&s, "initialValueValue.variable").and_then(|var| self.passed_variable(var, owner, VarType::Boolean)).and_then(|input| input.variable) {
                    p.bindings.insert("checked".into(), *b);
                }
                if let Some(c) = colour(&s, "activeColorValue") { *p.color_mut() = c; }
            }
            Kind::ProgressBar => {
                let b = v.get("progressBar").cloned().unwrap_or(Value::Null);
                // A value from a variable shows its UI Builder value (VocoStar's onboarding bar: 0.1).
                if let Some(pct) = num(&b, "percentValue.inputValue").or_else(|| text_of(&b, "percentValue.variable.uiBuilderValue.serializedValue").and_then(|v| v.parse().ok())) { *p.value_mut() = pct; }
                // Without one, the builder draws it empty (VocoStar CardCloneList's bar, 2026-11-15).
                else if at(&b, "percentValue.variable").is_some() {
                    *p.value_mut() = 0.0;
                    self.bind_parameter(p, "value", b.get("percentValue"), owner, VarType::Double);
                }
                *p.circular_mut() = text_of(&b, "shape").as_deref() != Some("Linear");
                // Size: a ring's diameter and thickness, or a bar's length and thickness.
                // (A bar's length is also its Diameter field's, which its code writes: `width:`.)
                if let Some(width) = num(&b, "size.width.pixelsValue.inputValue").filter(|v| v.is_finite()) {
                    if p.circular() { p.form_mut().diameter = width; } else { p.width_mode = SizeMode::Fixed; p.width = width; p.form_mut().diameter = width; }
                }
                // A bar's length as a share of the screen (VocoStar: 90 %).
                if let Some(share) = num(&b, "size.width.percentOfScreenSizeValue.inputValue").filter(|_| !p.circular()) {
                    p.width_mode = SizeMode::Fixed; p.width = share; p.spec.insert("width_unit".into(), "%".into());
                    p.form_mut().diameter = share; p.spec.insert("diameter_unit".into(), "%".into());
                }
                if let Some(thick) = num(&b, "size.height.pixelsValue.inputValue") { p.height = thick; }
                if let Some(style) = text_of(&b, "text.themeStyle") { *p.style_mut() = theme_style(&style); }
                if let Some(c) = colour(&b, "progressColorValue") { *p.color_mut() = c; }
                if let Some(c) = colour(&b, "backgroundColorValue") { *p.fill_mut() = c; }
                if let Some(s) = self.text(p, "text", b.get("text"), owner) { *p.text_mut() = s; }
            }
            Kind::DropDown => {
                let d = v.get("dropDown").cloned().unwrap_or(Value::Null);
                if let Some(Value::Array(options)) = at(&d, "options") { *p.options_mut() = options.iter().filter_map(|o| text_of(o, "textValue.inputValue").or_else(|| text_of(o, "serializedValue"))).collect(); }
                // Options with values and labels (« optionsHasKeyValues »: VocoStar's language menu, « fr » shown as
                // « French », translated): the values, then the labels shown for them. Both were left out: the menu was
                // empty.
                if let Some(Value::Array(values)) = at(&d, "optionsValues.values") {
                    *p.options_mut() = values.iter().filter_map(|o| text_of(o, "serializedValue").or_else(|| text_of(o, "inputValue"))).collect();
                }
                if let Some(Value::Array(labels)) = at(&d, "optionsLabels.values") {
                    let labels: Vec<String> = labels.iter().map(|o| text_of(o, "translatableText.textValue.inputValue").or_else(|| text_of(o, "textValue.inputValue"))
                        .or_else(|| text_of(o, "serializedValue")).unwrap_or_default().replace('\n', " ")).collect();
                    if !labels.is_empty() {
                        p.spec.insert("option_labels".into(), "true".into());
                        p.spec.insert("option_label_list".into(), labels.join("\n"));
                    }
                }
                if let Some(hint) = text_of(&d, "searchHintText.textValue.inputValue") { p.spec.insert("search_hint".into(), hint); }
                if flag(&d, "isSearchable") == Some(true) { p.spec.insert("search".into(), "true".into()); }
                if let Some(s) = self.text(p, "hint", d.get("hintText"), owner) { *p.hint_mut() = s; }
                // An initial option chosen by conditions: the builder labels it by how many it
                // weighs (VocoStar UserRecordText: "[If/Then/Else (7 Conditions) Label]", six
                // conditions and the else).
                if let Some(Value::Array(cases)) = at(&d, "initialOptionKeyValue.variable.functionCall.conditionalValue.ifConditionalValues") {
                    if flag(&d, "optionsHasKeyValues") == Some(true) {
                        p.spec.insert("initial_label".into(), format!("[If/Then/Else ({} Conditions) Label]", cases.len() + 1));
                    }
                }
                if let Some(c) = colour(&d, "fillColorValue") { *p.fill_mut() = c; }
                if let Some(c) = colour(&d, "borderColorValue") { *p.border_color_mut() = c; }
                if let Some(r) = num(&d, "borderRadiusValue.inputValue") { *p.radius_mut() = r; }
                dimensions(p, &d, "dimensions");
            }
            Kind::ChoiceChips => {
                let c = v.get("choiceChips").cloned().unwrap_or(Value::Null);
                if let Some(Value::Array(options)) = at(&c, "options") { *p.options_mut() = options.iter().filter_map(|o| text_of(o, "textValue.inputValue").or_else(|| text_of(o, "label.textValue.inputValue"))).collect(); }
                if let Some(s) = num(&c, "chipSpacingValue.inputValue") { *p.spacing_mut() = s; }
            }
            Kind::ListTile | Kind::SlidableListTile => {
                let l = v.get("listTile").cloned().unwrap_or(Value::Null);
                if let Some(s) = self.text(p, "text", l.get("title"), owner) { *p.text_mut() = s; }
                if let Some(s) = self.text(p, "label", l.get("subtitle"), owner) { *p.label_mut() = s; }
                if let Some(c) = colour(&l, "colorValue") { *p.fill_mut() = c; }
                if let Some(r) = radius(&l, "borderRadius") { *p.radius_mut() = r; }
                if let Some(icon) = at(&l, "trailingValue.inputValue.iconDataValue.inputValue").and_then(icon_value) { *p.icon_mut() = icon; }
            }
            Kind::Expandable => {
                let e = v.get("expandable").cloned().unwrap_or(Value::Null);
                let initially = flag(&e, "initiallyExpandedValue.inputValue").unwrap_or(false);
                p.spec.insert("initial".into(), initially.to_string());
                // The builder shows it as it starts (collapsed unless Initially Expanded), its header
                // at the start of the row (VocoStar SettingsSupport capture, 2026-11-15).
                p.spec.insert("view".into(), if initially { "Expanded" } else { "Collapsed" }.into());
                p.spec.insert("header_align".into(), "Start".into());
                dimensions(p, &e, "dimensions");
            }
            Kind::PageView => {
                let pv = v.get("pageView").cloned().unwrap_or(Value::Null);
                dimensions(p, &pv, "dimensions");
                // Indicator Properties: shown or not, and its dots (VocoStar's onboarding has none).
                let pv_props = p.page_view_mut();
                // Its margin as written: "margin: {}" is none (a new PageView's 40 below is only
                // the palette default; VocoStar onboard00 measured 40 dp too short without this).
                let side = |k: &str| num(&pv, &format!("margin.{k}Value.inputValue")).unwrap_or(0.0);
                pv_props.margin = [side("left"), side("top"), side("right"), side("bottom")];
                if let Some(on) = flag(&pv, "indicatorOptions.hasIndicator") { pv_props.show_indicator = on; }
                if let Some(x) = num(&pv, "indicatorOptions.alignment.xValue.inputValue") { pv_props.indicator_x = x; }
                if let Some(y) = num(&pv, "indicatorOptions.alignment.yValue.inputValue") { pv_props.indicator_y = y; }
                if let Some(v) = num(&pv, "indicatorOptions.dotWidthValue.inputValue") { pv_props.dot_width = v; }
                if let Some(v) = num(&pv, "indicatorOptions.dotHeightValue.inputValue") { pv_props.dot_height = v; }
                if let Some(v) = num(&pv, "indicatorOptions.spacingValue.inputValue") { pv_props.spacing = v; }
                if let Some(v) = num(&pv, "indicatorOptions.expansionFactor") { pv_props.expansion_factor = v; }
                if let Some(v) = num(&pv, "indicatorOptions.borderRadiusValue.inputValue") { pv_props.radius = v; }
                if let Some(c) = colour(&pv, "indicatorOptions.activeColorValue") { pv_props.active_color = c; }
                if let Some(c) = colour(&pv, "indicatorOptions.inactiveColorValue") { pv_props.inactive_color = c; }
                if let Some(i) = num(&pv, "initialPageIndexValue.inputValue") { pv_props.initial_index = i as u32; }
                // Its axis, swiping, keeping its pages, updating the page on a swipe, the dots' outline and padding.
                if let Some(d) = text_of(&pv, "scrollDirection") { pv_props.vertical = d.contains("VERTICAL"); }
                if let Some(b) = flag(&pv, "allowScrolling") { pv_props.allow_swipe = b; }
                if let Some(b) = flag(&pv, "keepPagesAlive") { pv_props.keep_alive = b; }
                if let Some(b) = flag(&pv, "updatePageOnSwipe") { pv_props.update_on_swipe = b; }
                if let Some(b) = flag(&pv, "indicatorOptions.outline") { pv_props.outline = b; }
                if let Some(pad) = at(&pv, "indicatorOptions.indicatorPadding").and_then(padding_of) { pv_props.indicator_padding = pad; }
            }
            Kind::WebView => {
                // Its settings are rows of the panel (`widgets::web_view::ROWS`), which the canvas and the code read.
                let w = v.get("webView").cloned().unwrap_or(Value::Null);
                if let Some(url) = text_of(&w, "urlValue.inputValue").or_else(|| text_of(&w, "url")) { p.spec.insert("url".into(), url.clone()); *p.label_mut() = url; }
                else if let Some(value) = w.get("urlValue").filter(|x| x.get("variable").is_some()) {
                    p.spec.insert(crate::ff_import_actions::raw_bind_key("url", VarType::String), value.to_string());
                }
                if let Some(html) = text_of(&w, "htmlValue.inputValue").or_else(|| text_of(&w, "htmlContentValue.inputValue")) { p.spec.insert("html".into(), html); }
                for (key, path) in [("html_on", "loadFromHtml"), ("bypass", "bypassUrl"), ("vertical", "forceVerticalScrolling"), ("horizontal", "forceHorizontalScrolling")] {
                    if let Some(b) = flag(&w, path).or_else(|| flag(&w, &format!("{path}Value.inputValue"))) { p.spec.insert(key.into(), b.to_string()); }
                }
            }
            Kind::LottieAnimation => {
                let l = v.get("lottieAnimation").cloned().unwrap_or(Value::Null);
                if let Some(path) = text_of(&l, "pathValue.inputValue").or_else(|| text_of(&l, "networkPathValue.inputValue")) { let path = self.asset(&path); p.spec.insert("path".into(), path); }
                if text_of(&l, "source").as_deref() == Some("FF_SOURCE_TYPE_ASSET") { p.spec.insert("source".into(), "Asset".into()); }
                // Auto Animate is the initial animation status; Animation Type Loop or Once.
                if let Some(auto) = l.get("initialAnimationStatusValue").and_then(|v| v.get("inputValue")).and_then(Value::as_bool) { p.spec.insert("auto".into(), auto.to_string()); }
                // Lottie's choices are Once, Loop and Boomerang (« Continuous » is Rive's).
                if let Some(t) = text_of(&l, "animationType") { p.spec.insert("type".into(), if t.ends_with("ONCE") { "Once" } else if t.ends_with("BOOMERANG") { "Boomerang" } else { "Loop" }.into()); }
                if let Some(fit) = text_of(&l, "fit").and_then(|f| f.strip_prefix("FF_BOX_FIT_").map(str::to_string)) {
                    let name: Vec<String> = fit.split('_').map(|w| { let w = w.to_lowercase(); let mut c = w.chars(); c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default() }).collect();
                    p.spec.insert("fit".into(), name.join(" "));
                }
                dimensions(p, &l, "dimensions");
                // The size is the Width / Height rows the export reads (spec "w" / "h", ∞ and % kept), not only the
                // common size, which a Lottie doesn't export.
                for (axis, key, mode, size) in [("width", "w", p.width_mode, p.width), ("height", "h", p.height_mode, p.height)] {
                    match mode {
                        SizeMode::Fixed => {
                            p.spec.insert(key.into(), size.to_string());
                            if p.spec.get(&format!("{axis}_unit")).is_some_and(|u| u == "%") { p.spec.insert(format!("{key}_unit"), "%".into()); }
                        }
                        SizeMode::Fill => { p.spec.insert(key.into(), "inf".into()); }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
}

/// The widget types the rebuild draws, by the original's type names.
pub(crate) fn kinds() -> HashMap<&'static str, Kind> {
    let mut map = HashMap::new();
    for category in PALETTE { for k in category.kinds { map.insert(k.label(), *k); } }
    for k in [Kind::Tab, Kind::TabBar, Kind::Container, Kind::Text, Kind::RichTextSpan, Kind::DataTableHeader, Kind::SlidableActionWidget] { map.insert(k.label(), k); }
    // The original's type names where the rebuild's label differs.
    for (name, k) in [("Form", Kind::Form), ("RichTextSpan", Kind::RichTextSpan), ("Switch", Kind::Switch), ("ToggleIcon", Kind::ToggleIcon),
        // The archive's own name where the label is the tree's (« GenUIChatWidget »).
        ("GenUIChat", Kind::GenUIChat), ("HtmlView", Kind::HtmlView)] { map.insert(name, k); }
    map
}

/// Builds the project an archive holds and says what it found.
pub fn project_from(files: &BTreeMap<String, String>) -> Result<(Project, Report), String> {
    project_from_at(files, None)
}

/// The same, with the archive's place on this computer: the project's pictures and animations
/// are looked for beside it (`asset_index`).
pub fn project_from_at(files: &BTreeMap<String, String>, archive: Option<&Path>) -> Result<(Project, Report), String> {
    if files.contains_key("fullapp-marketplace.json") {
        return marketplace_project(files);
    }
    read_project(files, archive, false)
}

/// Import a locally archived marketplace item, including a library containing only code.
pub fn marketplace_project(files: &BTreeMap<String, String>) -> Result<(Project, Report), String> {
    marketplace_project_at(files, None)
}

/// The same, its pictures, animations and fonts taken from the marketplace's cache `assets` (else
/// `$FULLAPP_TEMPLATE_ASSETS`; marketplace_import::assets), without network.
pub fn marketplace_project_at(files: &BTreeMap<String, String>, assets: Option<&Path>) -> Result<(Project, Report), String> {
    let (mut project, report) = read_project_cached(files, None, true, cached_assets(assets))?;
    // The author's Firebase and Supabase projects aren't the clone's: what it needs runs on the local backend, its
    // data kept under the template's identifier (crate::local_backend).
    let item = files.iter().find(|(k, _)| k.ends_with("fullapp-marketplace.json"))
        .and_then(|(_, v)| serde_json::from_str::<Value>(v).ok()).and_then(|v| v.get("item").and_then(Value::as_str).map(str::to_lowercase));
    let namespace = item.map(|id| format!("tl-{id}")).unwrap_or_else(|| project.name.clone());
    crate::local_backend::attach(&mut project, &namespace);
    crate::local_backend::seed::keep_references(&mut project, files);
    Ok((project, report))
}

fn read_project(files: &BTreeMap<String, String>, archive: Option<&Path>, local_marketplace: bool) -> Result<(Project, Report), String> {
    read_project_cached(files, archive, local_marketplace, HashMap::new())
}

fn read_project_cached(files: &BTreeMap<String, String>, archive: Option<&Path>, local_marketplace: bool, cached: HashMap<String, String>) -> Result<(Project, Report), String> {
    // The archive may sit in a folder of its own inside the ZIP.
    let prefix = files.keys().find(|k| k.ends_with("app-details.yaml")).map(|k| k.trim_end_matches("app-details.yaml").to_string())
        .ok_or("This archive has no app-details.yaml: it isn't a FlutterFlow \"Download Project YAMLs\" archive.")?;
    let mut files: BTreeMap<String, String> = files.iter().filter_map(|(k, v)| k.strip_prefix(&prefix).map(|k| (k.to_string(), v.clone()))).collect();
    // The lists generated from their own backend query, made explicit generators (crate::ff_import_query_lists).
    crate::ff_import_query_lists::rewrite(&mut files);
    // An archive this build wrote: read back whole, ids and every setting (crate::project_yaml_read).
    if crate::project_yaml_read::is_fullapp(&files) {
        let mut project = crate::project_yaml_read::read(&files)?;
        let mut widgets = 0;
        for root in project.roots().into_iter() { root.walk(&mut |_| widgets += 1); }
        // An archive written before the custom code said the standard names: as an older project file (format 6).
        let rewritten = crate::codegen::custom_rewrite::upgrade_project(&mut project);
        let report = Report { app_name: project.name.clone(), pages: project.pages.len(), components: project.components.len(), widgets,
            code_rewrites: rewritten.iter().map(|r| (r.name.clone(), r.changes.clone())).collect(), ..Default::default() };
        project.code_rewrites.extend(rewritten);
        return Ok((project, report));
    }
    // The widgets' numbers given by a constant or a design token, at their values (crate::ff_import_values).
    crate::ff_import_values::resolve(&mut files);
    PALETTE_SEEN.with(|m| m.borrow_mut().clear());
    let details = yaml(&files, "app-details.yaml").unwrap_or(Value::Null);
    let name = text_of(&details, "name").unwrap_or_else(|| "Imported app".into());
    let mut project = project_from_template("Blank", &name);
    let mut reader = Reader { files: &files, components: HashMap::new(), parameters: HashMap::new(), parameter_keys: HashMap::new(), kinds: kinds(), style_colours: HashMap::new(),
        assets: asset_index(archive), fetched: HashMap::new(), page_ids: HashMap::new(), state_keys: HashMap::new(), app_state_names: Default::default(), class_state_names: Default::default(), class_state_keys: HashMap::new(), state_types: HashMap::new(), widget_keys: HashMap::new(), report: Report { app_name: name.clone(), ..Default::default() },
        data_keys: crate::ff_import_data::keys(&files), queries: 0, cached, used: Default::default() };
    // The project's uploaded files (pictures, animations, fonts): fetched, then known by name too
    // (fonts and icon fonts are looked up by file name), and listed in its Media.
    let referenced = referenced_assets(&files);
    if !local_marketplace { reader.fetched = fetch_assets(&referenced); }
    // A marketplace template's own uploads, from the cache (fonts are found by their file name, below).
    else { reader.fetched = referenced.iter().filter_map(|p| Some((p.clone(), reader.cached.get(&asset_reference(p))?.clone()))).collect(); }
    // In the order of their paths: two files of the same name give the same one on every import.
    let mut fetched: Vec<(&String, &String)> = reader.fetched.iter().collect();
    fetched.sort();
    for (path, file) in fetched {
        if let Some(name) = path.rsplit('/').next() { reader.assets.insert(name.to_string(), file.clone()); }
    }
    // Its Media: this project's uploaded files (another project's, used by reference, and fonts,
    // which the original lists apart, aren't), and the files of its Media Assets downloaded from
    // FlutterFlow into "<project id>_media" beside the archive (the archive doesn't name the ones
    // no widget uses: VocoStar's 001-003.mp4, valid.json, progressbar.json).
    let project_id = archive.and_then(|a| a.file_stem()).map(|s| s.to_string_lossy().split("_yamls").next().unwrap_or("").to_string())
        .filter(|id| referenced.iter().any(|p| p.starts_with(&format!("projects/{id}/"))))
        .or_else(|| {
            let mut counts: HashMap<&str, usize> = HashMap::new();
            for p in &referenced { if let Some(id) = p.split('/').nth(1) { *counts.entry(id).or_default() += 1; } }
            // The project most files come from; of two as many, the first by name (the same one on every import).
            counts.into_iter().max_by_key(|(id, n)| (*n, std::cmp::Reverse(*id))).map(|(id, _)| id.to_string())
        });
    let is_font = |p: &str| { let l = p.to_lowercase(); l.ends_with(".ttf") || l.ends_with(".otf") };
    for path in &referenced {
        if project_id.as_ref().is_some_and(|id| !path.starts_with(&format!("projects/{id}/"))) || is_font(path) { continue; }
        let source = reader.asset(path);
        if !project.assets.contains(&source) { project.assets.push(source); }
    }
    if let (Some(dir), Some(id)) = (archive.and_then(Path::parent), project_id.as_ref()) {
        if let Ok(entries) = std::fs::read_dir(dir.join(format!("{id}_media"))) {
            let mut files: Vec<_> = entries.flatten().map(|e| e.path()).filter(|p| p.is_file() && !p.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.'))).collect();
            files.sort();
            for file in files {
                let source = file.to_string_lossy().to_string();
                if let Some(name) = file.file_name() { reader.assets.entry(name.to_string_lossy().to_string()).or_insert_with(|| source.clone()); }
                let name = file.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                if !project.assets.iter().any(|a| a.rsplit('/').next() == Some(name.as_str())) { project.assets.push(source); }
            }
        }
    }
    // The media of the project's code export beside the archive (assets/images, videos…): the ones no widget names too.
    for file in crate::ff_import_data::code_export_media(archive, project_id.as_deref()) {
        let (source, name) = (file.to_string_lossy().to_string(), file.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default());
        reader.assets.entry(name.clone()).or_insert_with(|| source.clone());
        if !project.assets.iter().any(|a| a.rsplit('/').next() == Some(name.as_str())) { project.assets.push(source); }
    }

    // The theme's colours, light and dark.
    if let Some(Value::Object(scheme)) = yaml(&files, "theme/color-scheme.yaml") {
        // The palette's own colours (`customPaletteColors`: b0vs's primaryBtnText and lineColor, which its custom
        // widgets read by name), after the theme's.
        let palette: Vec<(String, Value)> = scheme.get("customPaletteColors").and_then(Value::as_array).cloned().unwrap_or_default().into_iter()
            .filter_map(|c| Some((text_of(&c, "paletteColorName")?, c))).collect();
        for (key, v) in scheme.into_iter().filter(|(k, _)| k != "customPaletteColors").chain(palette) {
            let (Some(light), dark) = (text_of(&v, "value").and_then(|s| argb(&s)), text_of(&v, "darkModeColor.value").and_then(|s| argb(&s))) else { continue };
            let colour_name = palette_name(&key);
            match project.theme.colors.iter_mut().find(|c| c.name.eq_ignore_ascii_case(&colour_name)) {
                Some(c) => { c.light = light; c.dark = dark.unwrap_or(light); }
                None => project.theme.colors.push(ThemeColor { name: colour_name, light, dark: dark.unwrap_or(light) }),
            }
        }
    }

    // The data structs (Data Types), then the app's state variables.
    for (path, text) in files.iter().filter(|(k, _)| k.starts_with("data-structs/") && k.ends_with(".yaml")) {
        let Some(v) = crate::yaml_edit::to_json(text).ok() else { continue };
        let Some(struct_name) = text_of(&v, "identifier.name") else { continue };
        let fields = v.get("fields").and_then(Value::as_array).cloned().unwrap_or_default().iter().filter_map(|f| {
            let name = text_of(f, "identifier.name")?;
            let (ty, structure, list) = declared_type(f.get("dataType").unwrap_or(&Value::Null));
            // An enum field's default value (FlutterFlow keeps its element's key: Adapty's gender « wu9o0 », none):
            // the element's name, which makes its getter non-null as FlutterFlow's (`params.gender.toAdaptyGender()`).
            let default = if ty == VarType::Enum && !list {
                text_of(f, "defaultValue.serializedValue").and_then(|element| {
                    let enum_key = text_of(f, "dataType.subType.enumIdentifier.key")?;
                    yaml(&files, &format!("enums/id-{enum_key}.yaml"))?.get("elements")?.as_array()?.iter()
                        .find(|e| text_of(e, "identifier.key").as_deref() == Some(element.as_str()) || text_of(e, "identifier.name").as_deref() == Some(element.as_str()))
                        .and_then(|e| text_of(e, "identifier.name"))
                }).unwrap_or_default()
            } else { String::new() };
            let mut field = Variable::new(&name, ty, &default);
            field.is_list = list;
            field.data_type = structure;
            Some(field)
        }).collect();
        let _ = path;
        if !project.data_types.iter().any(|d| d.name == struct_name) { project.data_types.push(DataType { name: struct_name, fields, folder: String::new() }); }
    }
    api_calls(&files, &mut project);
    languages(&files, &mut project);
    if let Some(Value::Array(fields)) = yaml(&files, "app-state.yaml").and_then(|v| v.get("fields").cloned()) {
        for f in &fields {
            let Some(name) = text_of(f, "parameter.identifier.name") else { continue };
            let (ty, structure, list) = declared_type(at(f, "parameter.dataType").unwrap_or(&Value::Null));
            // The default: FlutterFlow keeps it in serializedDefaultValue (a list: a list's items, else the value).
            let defaults: Vec<String> = f.get("serializedDefaultValue").and_then(Value::as_array).map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default();
            let default = if list && !defaults.is_empty() { serde_json::to_string(&defaults).unwrap_or_default() } else { defaults.into_iter().next().or_else(|| text_of(f, "parameter.defaultValue.serializedValue")).unwrap_or_default() };
            let mut var = Variable::new(&name, ty, &default);
            var.data_type = structure;
            var.is_list = list;
            var.persisted = flag(f, "persisted").unwrap_or(false);
            if let Some(key) = text_of(f, "parameter.identifier.key") { reader.state_keys.insert(key, name.clone()); }
            reader.app_state_names.insert(name.clone());
            if !list { reader.state_types.insert(name.clone(), ty); }
            if !project.app_state.iter().any(|v| v.name == name) { project.app_state.push(var); }
        }
    }

    // The pages' and components' state variables by key (references name them by key: `Reader::local_name`).
    for (path, text) in files.iter().filter(|(k, _)| (k.starts_with("page/id-") || k.starts_with("component/id-")) && k.ends_with(".yaml") && k.matches('/').count() == 1) {
        let Ok(meta) = crate::yaml_edit::to_json(text) else { continue };
        // The class's key (« page/id-Scaffold_mo14tzgt.yaml »).
        let class = path.split_once("/id-").map(|(_, rest)| rest.trim_end_matches(".yaml").to_string()).unwrap_or_default();
        for f in at(&meta, "classModel.stateFields").and_then(Value::as_array).cloned().unwrap_or_default() {
            if let (Some(key), Some(name)) = (text_of(&f, "parameter.identifier.key"), text_of(&f, "parameter.identifier.name")) {
                let (ty, _, list) = declared_type(at(&f, "parameter.dataType").unwrap_or(&Value::Null));
                if !list { reader.state_types.entry(name.clone()).or_insert(ty); }
                reader.class_state_keys.insert((class.clone(), key.clone()), name.clone());
                reader.class_state_names.insert(name.clone());
                reader.state_keys.entry(key).or_insert(name);
            }
        }
    }

    // The typography: the two font families, then each text style's size, weight and colour.
    if let Some(typography) = yaml(&files, "theme.yaml").and_then(|t| t.get("defaultTypography").cloned()) {
        if let Some(f) = text_of(&typography, "primaryFontFamily") { project.theme.heading_font = f; }
        if let Some(f) = text_of(&typography, "secondaryFontFamily") { project.theme.body_font = f; }
        if let Value::Object(styles) = &typography {
            for (key, v) in styles {
                if !v.is_object() { continue; }
                let style_name = camel_words(key);
                let Some(style) = project.theme.styles.iter_mut().find(|t| t.name.eq_ignore_ascii_case(&style_name)) else { continue };
                if let Some(size) = num(v, "fontSizeValue.inputValue") { style.size = size; }
                if let Some(w) = text_of(v, "fontWeightValue.inputValue") { style.bold = w.trim_start_matches('w').parse::<u32>().unwrap_or(400) >= 600; }
                if let Some(c) = colour(v, "colorValue") { reader.style_colours.insert(style.name.clone(), c); }
                if let Some(f) = text_of(v, "fontFamily") {
                    // Without the two families named, the styles' own font stands for both.
                    if project.theme.body_font.is_empty() || project.theme.body_font == "Inter" && text_of(&typography, "secondaryFontFamily").is_none() { project.theme.body_font = f.clone(); }
                    if text_of(&typography, "primaryFontFamily").is_none() && (project.theme.heading_font.is_empty() || project.theme.heading_font == "Inter Tight") { project.theme.heading_font = f.clone(); }
                    style.heading_font = f == project.theme.heading_font && f != project.theme.body_font;
                }
            }
        }
    }

    // Components first, so pages can point at them; their keys get ids before any tree is read.
    let component_keys: Vec<String> = files.keys().filter_map(|k| k.strip_prefix("component/id-").and_then(|r| r.strip_suffix(".yaml")).filter(|r| !r.contains('/')).map(str::to_string)).collect();
    for key in &component_keys {
        let id = new_id();
        reader.components.insert(key.clone(), id);
        let meta = yaml(&files, &format!("component/id-{key}.yaml")).unwrap_or(Value::Null);
        reader.parameters.insert(id, parameters(&meta, files.get(&format!("component/id-{key}.yaml")).map(String::as_str)));
        if let Some(Value::Object(params)) = meta.get("params") {
            let by_key = params.iter().filter_map(|(k, v)| {
                let name = text_of(v, "identifier.name")?;
                Some((text_of(v, "identifier.key").unwrap_or_else(|| k.clone()), (name, var_type(&text_of(v, "dataType.scalarType").unwrap_or_default()))))
            }).collect();
            reader.parameter_keys.insert(id, by_key);
        }
    }
    let mut components = vec![];
    for key in &component_keys {
        let id = reader.components[key];
        let meta = yaml(&files, &format!("component/id-{key}.yaml")).unwrap_or(Value::Null);
        let outline = yaml(&files, &format!("component/id-{key}/component-widget-tree-outline.yaml")).unwrap_or(Value::Null);
        let dir = format!("component/id-{key}/component-widget-tree-outline/node");
        let Some(mut root) = outline.get("node").and_then(|n| reader.node(n, &dir, Some(id))) else { continue };
        // FlutterFlow's editor keeps a dummy root around a component's widgets (isDummyRoot); the
        // component is what it holds, as the generated code builds it.
        let root_key = outline.get("node").and_then(|n| text_of(n, "key")).unwrap_or_default();
        let dummy = yaml(&files, &format!("{dir}/id-{root_key}.yaml")).and_then(|f| flag(&f, "isDummyRoot")).unwrap_or(false);
        if dummy && root.children.len() == 1 {
            let name = root.name.clone();
            root = root.children.remove(0);
            if root.name.is_empty() { root.name = name; }
        }
        root.inspector.component_parameters = parameters(&meta, files.get(&format!("component/id-{key}.yaml")).map(String::as_str));
        root.inspector.component_state = state_fields(&meta);
        if let Some(d) = text_of(&meta, "description") { root.inspector.description = d; }
        components.push(Component { id, name: text_of(&meta, "name").unwrap_or_else(|| key.clone()), root });
    }

    // Pages: the Scaffold's app bar and body.
    let page_keys: Vec<String> = files.keys().filter_map(|k| k.strip_prefix("page/id-").and_then(|r| r.strip_suffix(".yaml")).filter(|r| !r.contains('/')).map(str::to_string)).collect();
    let mut pages = vec![];
    let mut page_ids: HashMap<String, u64> = HashMap::new();
    let mut nav_icon_size: Option<f32> = None;
    // Ids first, so a navigation reads its page wherever that page comes in the archive.
    reader.page_ids = page_keys.iter().map(|k| (k.clone(), crate::model::new_id())).collect();
    for key in &page_keys {
        let meta = yaml(&files, &format!("page/id-{key}.yaml")).unwrap_or(Value::Null);
        let outline = yaml(&files, &format!("page/id-{key}/page-widget-tree-outline.yaml")).unwrap_or(Value::Null);
        let dir = format!("page/id-{key}/page-widget-tree-outline/node");
        let page_name = text_of(&meta, "name").unwrap_or_else(|| key.clone());
        let mut page = Page::new(&page_name);
        page.description = text_of(&meta, "description").unwrap_or_default();
        page.params = parameters(&meta, files.get(&format!("page/id-{key}.yaml")).map(String::as_str));
        page.state = state_fields(&meta);
        let scaffold = outline.get("node").cloned().unwrap_or(Value::Null);
        let scaffold_props = yaml(&files, &format!("{dir}/id-{key}.yaml")).and_then(|f| f.get("props").cloned()).unwrap_or(Value::Null);
        if let Some(c) = colour(&scaffold_props, "scaffold.backgroundColorValue") { page.background = c; }
        // On the nav bar: its label and icon (navBarItem, shown when "show" is on).
        if flag(&scaffold_props, "scaffold.navBarItem.show") == Some(true) {
            let item = at(&scaffold_props, "scaffold.navBarItem").cloned().unwrap_or(Value::Null);
            if let Some(size) = num(&item, "navIcon.sizeValue.inputValue") { nav_icon_size = Some(size); }
            page.nav_item = Some(NavItem {
                label: text_of(&item, "label.textValue.inputValue").unwrap_or_else(|| page_name.clone()),
                // By its family too: an icon of the project's own font (Balanced Being's « workout ») isn't Material's.
                icon: at(&item, "navIcon.iconDataValue.inputValue").and_then(icon_value).unwrap_or_else(|| "home".into()),
            });
            page.nav_style = crate::model::NavItemStyle {
                always_show: flag(&item, "alwaysShowNavBar").unwrap_or(false),
                icon_size: num(&item, "navIcon.sizeValue.inputValue"),
                different_active_icon: flag(&item, "differentActiveIcon").unwrap_or(false),
                active_icon: at(&item, "navActiveIcon.iconDataValue.inputValue").and_then(icon_value).unwrap_or_default(),
                active_icon_size: num(&item, "navActiveIcon.sizeValue.inputValue"),
                custom_text_style: flag(&item, "floatingNavBarItem.customTextStyle").unwrap_or(false),
                icon_color: colour(&item, "navIcon.colorValue"),
                active_icon_color: colour(&item, "navActiveIcon.colorValue"),
            };
        }
        // The Scaffold's switches (FlutterFlow writes those that are on): VocoStar's UserLibrary disables the Android
        // back button (PopScope in its code), SettingsLanguage doesn't hide the keyboard on tap, UserRecordVideo has no
        // safe area.
        let scaffold_flag = |key: &str| flag(&scaffold_props, &format!("scaffold.{key}")).unwrap_or(false);
        if at(&scaffold_props, "scaffold").is_some() {
            page.hide_keyboard_on_tap = scaffold_flag("hideKeyboardOnTap");
            page.disable_android_back_button = scaffold_flag("disableAndroidBackButton");
            page.disable_resize_to_avoid_bottom_inset = scaffold_flag("disableResizeToAvoidBottomInset");
            page.exclude_background_dismiss_from_accessibility = scaffold_flag("excludeBackgroundDismissFromAccessibility");
            page.set_safe_area_enabled(scaffold_flag("safeArea"));
        }
        page.app_bar = match scaffold.get("appBar").and_then(|a| text_of(a, "key")) {
            Some(bar_key) => {
                let bar = yaml(&files, &format!("{dir}/id-{bar_key}.yaml")).and_then(|f| f.get("props").cloned()).unwrap_or(Value::Null);
                // No title unless the bar holds one; its height and toolbar height as set (0 hides it).
                let mut app_bar = AppBar { title: String::new(), ..AppBar::default() };
                app_bar.appbar_height = num(&bar, "appBar.height.pixelsValue.inputValue").filter(|h| h.is_finite());
                app_bar.toolbar_height = num(&bar, "appBar.toolbarHeight.pixelsValue.inputValue").filter(|h| h.is_finite());
                if app_bar.appbar_height == Some(0.0) && app_bar.toolbar_height.is_none() { app_bar.toolbar_height = Some(0.0); }
                // No height of its own: the 110 dp bar in calendar-0.png is the Pixel 9's 54 dp
                // safe area over the default 56 dp toolbar, not a "Large Header" height.
                if let Some(c) = colour(&bar, "appBar.backgroundColorValue") { app_bar.fill = c; }
                if let Some(center) = flag(&bar, "appBar.centerTitleValue.inputValue") { app_bar.center_title = center; }
                if let Some(back) = flag(&bar, "appBar.defaultBackButtonValue.inputValue") { app_bar.back_button = back; }
                if let Some(e) = num(&bar, "appBar.elevationValue.inputValue") { app_bar.elevation = e; }
                if let Some(c) = colour(&bar, "appBar.backButtonColorValue") { app_bar.button_color = c; }
                app_bar.template = text_of(&bar, "appBar.templateType").unwrap_or_default();
                // A height in % of the screen (`percentOfScreenSizeValue`): the panel's % unit.
                for (key, path) in [("appbar", "appBar.height"), ("toolbar", "appBar.toolbarHeight"), ("expanded", "appBar.expandedHeight")] {
                    if let Some(pct) = num(&bar, &format!("{path}.percentOfScreenSizeValue.inputValue")).filter(|v| v.is_finite()) {
                        crate::app_bar::set_height(&mut app_bar, key, Some(pct), false, true);
                    }
                }
                // AppBar Behavior: Collapsible (a SliverAppBar), Pinned, Floating, Snap and its Expanded Height.
                if let Some(c) = flag(&bar, "appBar.isSliver") { app_bar.options.collapsible = c; }
                if let Some(pinned) = flag(&bar, "appBar.pinnedValue.inputValue").or_else(|| flag(&bar, "appBar.pinned")) { app_bar.options.pinned = pinned; }
                if let Some(f) = flag(&bar, "appBar.floating").or_else(|| flag(&bar, "appBar.floatingValue.inputValue")) { app_bar.options.floating = f; }
                if let Some(snap) = flag(&bar, "appBar.snapValue.inputValue").or_else(|| flag(&bar, "appBar.snap")) { app_bar.options.snap = snap; }
                if let Some(h) = num(&bar, "appBar.expandedHeight.pixelsValue.inputValue").filter(|h| h.is_finite()) { app_bar.options.expanded_height = Some(h); }
                if let Some(h) = num(&bar, "appBar.collapsedHeight.pixelsValue.inputValue").filter(|h| h.is_finite()) { app_bar.options.collapsed_height = Some(h); }
                // Title Properties › Use Flexible Space (`titleInFlexibleSpaceBar`) and its Title Padding.
                if let Some(f) = flag(&bar, "appBar.titleInFlexibleSpaceBar") { app_bar.options.flexible_space = f; }
                if let Some(pad) = at(&bar, "appBar.titlePadding").and_then(padding_of).filter(|_| app_bar.options.flexible_space) { app_bar.options.title_padding = Some(pad); }
                // The outline's order is the Widget Tree's: a bar written after the body is listed after it.
                let outline_text = files.get(&format!("page/id-{key}/page-widget-tree-outline.yaml")).map(String::as_str).unwrap_or("");
                app_bar.after_body = matches!((outline_text.find("\n  body:"), outline_text.find("\n  appBar:")), (Some(b), Some(a)) if b < a);
                // The bar's widgets by their slot (its file's `childPropertyMap`: title, leading, actions, background,
                // bottom); the outline lists the title under `title` and the others under `children`. Each slot keeps its
                // widget with its settings and actions (`Page::slots`).
                let bar_file = yaml(&files, &format!("{dir}/id-{bar_key}.yaml")).unwrap_or(Value::Null);
                let slot_of = |key: &str| -> Option<String> {
                    bar_file.get("childPropertyMap")?.as_object()?.iter()
                        .find(|(_, v)| v.get("keyRefs").and_then(Value::as_array).is_some_and(|refs| refs.iter().any(|r| text_of(r, "key").as_deref() == Some(key))))
                        .map(|(slot, _)| slot.clone())
                };
                let entry = scaffold.get("appBar").cloned().unwrap_or(Value::Null);
                let mut entries: Vec<(String, Value)> = vec![];
                if let Some(t) = entry.get("title") { entries.push(("title".into(), t.clone())); }
                for c in entry.get("children").map(|v| match v { Value::Array(a) => a.clone(), other => vec![other.clone()] }).unwrap_or_default() {
                    let slot = text_of(&c, "key").and_then(|k| slot_of(&k)).unwrap_or_else(|| "actions".into());
                    entries.push((slot, c));
                }
                for (slot, e) in entries {
                    let Some(node) = reader.node(&e, &dir, None) else { continue };
                    match slot.as_str() {
                        "title" => {
                            // A Text: the title with its style and colour (AppointmentDetailPage in the original: Title
                            // Large in Primary Text), the Text itself with all its settings (crate::app_bar_title). Any
                            // other widget (a Row with a logo, a Column) is the title as it is, its first text mirrored.
                            if let Some(title) = first_text_node(&node) {
                                app_bar.title = title.props.text().clone();
                                app_bar.title_style = title.props.style().clone();
                                if *title.props.color() != ColorRef::None { app_bar.text_color = title.props.color().clone(); }
                            }
                            app_bar.title_widget = Some(Box::new(node));
                        }
                        "leading" => app_bar.leading = Some(Box::new(node)),
                        "background" => {
                            let mut node = node;
                            if node.kind == Kind::PlaceholderWidget && node.name.is_empty() { node.name = crate::app_bar::BACKGROUND_NAME.into(); }
                            app_bar.options.background = Some(Box::new(node));
                        }
                        "bottom" => {
                            if app_bar.options.bottom_height.is_none() { app_bar.options.bottom_height = num(&bar, "appBar.bottomHeight.pixelsValue.inputValue").or(Some(crate::app_bar::BOTTOM_HEIGHT)); }
                            app_bar.bottom = Some(Box::new(node));
                        }
                        _ => app_bar.actions.push(node),
                    }
                }
                reader.report.widgets += 1;
                Some(app_bar)
            }
            None => None,
        };
        let body = scaffold.get("body").and_then(|b| reader.node(b, &dir, None));
        // Its FloatingActionButton and drawers (ff_import_widgets).
        reader.page_elements(&mut page, &scaffold, &dir);
        page.root = match body {
            Some(mut root) => {
                if root.props.width_mode == SizeMode::Auto { root.props.width_mode = SizeMode::Fill; }
                // The Scaffold's body gets the whole screen: a column that doesn't scroll fills it
                // (so an Expanded child takes the rest), as Flutter lays it out.
                if root.props.height_mode == SizeMode::Auto && !root.props.scroll().scrollable && matches!(root.kind, Kind::Column | Kind::Row | Kind::Stack | Kind::Container) {
                    root.props.height_mode = SizeMode::Fill;
                }
                root
            }
            None => Node::new(Kind::Column).with(|p| { p.width_mode = SizeMode::Fill; p.height_mode = SizeMode::Fill; }),
        };
        // A query on the Scaffold (the page's own: FinWallet's profile reads its user): its body's, as the actions'
        // reader takes it (`ff_import_actions`, « A page's own query »).
        if page.root.inspector.backend.is_none() {
            let scaffold_file = yaml(&files, &format!("{dir}/id-{key}.yaml")).unwrap_or(Value::Null);
            if scaffold_file.get("databaseRequest").is_some() {
                reader.read_query(&mut page.root, &scaffold_file, key, None);
                reader.query_widgets(&mut page.root, &scaffold_file);
                if page.root.inspector.backend.is_some() { reader.queries += 1; }
            }
        }
        if let Some(id) = reader.page_ids.get(key) { page.id = *id; }
        page_ids.insert(key.clone(), page.id);
        pages.push(page);
    }
    if !local_marketplace && pages.is_empty() && components.is_empty() { return Err("No pages or components were found in this archive.".into()); }
    reader.report.pages = pages.len();
    reader.report.components = components.len();
    if !pages.is_empty() {
        let home = text_of(&details, "authPageInfo.homePageNodeKeyRef.key").or_else(|| text_of(&details, "initialPageKeyRef.key"));
        project.initial_page = home.and_then(|k| page_ids.get(&k).copied()).unwrap_or(pages[0].id);
        project.pages = pages;
        nav_bar(&mut project, &files, &page_ids);
        if let Some(size) = nav_icon_size.filter(|_| project.show_nav_bar) { project.settings.insert("navbar.icon_size".into(), size.to_string()); }
    }
    project.components = components;
    // The custom code's own Dart files, before the folders that list them.
    custom_code_files(&mut project, &files);
    // The rest of the archive (ff_import_data): enums, environment values, settings of the root files, action blocks,
    // app events, folders, storyboard.
    {
        let keys = reader.data_keys.clone();
        let component_ids = reader.components.clone();
        crate::ff_import_data::enums(&files, &mut project);
        crate::ff_import_data::library_values(&files, &mut project);
        crate::ff_import_data::collections(&files, &mut project);
        crate::ff_import_data::environment(&files, &mut project);
        let asset = |p: &str| reader.asset(p);
        let mut notes = vec![];
        crate::ff_import_data::settings(&files, &mut project, &keys, &page_ids, &asset, &mut notes);
        // The blocks with their parameters; their actions are read with the others (crate::ff_import_actions).
        crate::ff_import_data::action_blocks(&files, &mut project, &keys, &component_ids, &page_ids, &mut |_| (vec![], 0));
        crate::ff_import_data::app_events(&files, &mut project, &keys);
        crate::ff_import_data::rename_structs(&files, &mut project);
        let folders = crate::ff_import_data::folders(&files, &mut project, &page_ids, &component_ids);
        crate::ff_import_data::storyboard(&files, &mut project, &page_ids, &component_ids);
        let functions = crate::ff_import_data::custom_functions(&files, &mut project, &keys);
        let r = &mut reader.report;
        r.data.push(format!("{} action blocks, {} app events, {} backend queries, {folders} folders, {} media files, {functions} custom functions",
            project.action_blocks.len(), project.app_events.len(), reader.queries, project.assets.len()));
        r.data.extend(notes);
    }
    custom_widgets(&mut project, &files);
    // The project's own pub dependencies, with their versions (custom-code-dependencies.yaml):
    // its custom code was written against them (VocoStar: record ^4.4.4).
    if let Some(Value::Array(deps)) = yaml(&files, "custom-code-dependencies.yaml").and_then(|d| d.get("pubspecDependencies").cloned()) {
        let mut rows = crate::settings::rows(&project, "deps.custom");
        for d in &deps {
            let Some(name) = text_of(d, "name") else { continue };
            if rows.iter().any(|r| r.first() == Some(&name)) { continue; }
            rows.push(vec![name, text_of(d, "version").unwrap_or_default()]);
        }
        crate::settings::set_rows(&mut project, "deps.custom", &rows);
    }
    // Custom code using one of the project's FlutterFlow libraries (dependencies.yaml, e.g.
    // "OpenGrow Private" → package:opengrow_flutterflow): that package only exists inside
    // FlutterFlow, so the file is kept but left out of compilation, saying why.
    if let Some(Value::Array(libraries)) = yaml(&files, "dependencies.yaml").and_then(|d| d.get("dependencies").cloned()) {
        // Its package goes by the project id (open-grow-private-4m5us1 → open_grow_private_4m5us1)
        // or a name starting with the library's first word (opengrow_flutterflow).
        let mut words: Vec<(String, String)> = libraries.iter().filter_map(|l| text_of(l, "name"))
            .filter_map(|name| name.split_whitespace().next().map(|w| (w.to_lowercase(), name.clone()))).filter(|(w, _)| w.len() >= 4).collect();
        words.extend(libraries.iter().filter_map(|l| Some((text_of(l, "projectId")?.replace('-', "_"), text_of(l, "name").unwrap_or_default()))));
        for file in project.custom_code.iter_mut() {
            let library = file.source.lines().filter_map(|l| l.trim_start().strip_prefix("import 'package:")).filter_map(|r| r.split('/').next())
                .find_map(|package| words.iter().find(|(w, _)| package.contains(w.as_str())).map(|(_, name)| (package.to_string(), name.clone())));
            if let Some((package, name)) = library {
                file.exclude = true;
                file.description = format!("Uses package:{package}, the FlutterFlow library \"{name}\", which isn't available outside FlutterFlow: excluded from compilation.");
            }
        }
        // Code calling an excluded action can't compile either: left out too, saying which.
        loop {
            let excluded: Vec<String> = project.custom_code.iter().filter(|f| f.exclude && f.category == "Actions").map(|f| f.name.clone()).collect();
            let mut changed = false;
            for file in project.custom_code.iter_mut().filter(|f| !f.exclude) {
                if let Some(called) = excluded.iter().find(|n| file.source.contains(&format!("{n}("))) {
                    file.exclude = true;
                    file.description = format!("Calls {called}, which is excluded from compilation: excluded too.");
                    changed = true;
                }
            }
            if !changed { break; }
        }
    }
    // The app constants (app-constants.yaml).
    if let Some(Value::Array(fields)) = yaml(&files, "app-constants.yaml").and_then(|v| v.get("fields").cloned()) {
        for f in &fields {
            let Some(name) = text_of(f, "parameter.identifier.name") else { continue };
            let (ty, structure, list) = declared_type(at(f, "parameter.dataType").unwrap_or(&Value::Null));
            let value = match f.get("serializedValue") {
                Some(Value::Array(items)) if list => serde_json::to_string(&items.iter().filter_map(|i| i.as_str().map(str::to_string)).collect::<Vec<_>>()).unwrap_or_default(),
                Some(Value::Array(items)) => items.first().and_then(Value::as_str).unwrap_or_default().to_string(),
                Some(v) => v.as_str().map(str::to_string).unwrap_or_default(),
                None => String::new(),
            };
            let mut var = Variable::new(&name, ty, &value);
            var.data_type = structure;
            var.is_list = list;
            if !project.constants.iter().any(|v| v.name == name) { project.constants.push(var); }
        }
    }
    // The actions: every trigger's chain, with its conditions and values, once everything they point at is read
    // (crate::ff_import_actions).
    crate::ff_import_data::walkthroughs(&files, &mut project, &reader.page_ids, &reader.components, &reader.widget_keys);
    let keys = crate::ff_import_actions::Keys { pages: &reader.page_ids, components: &reader.components, widgets: &reader.widget_keys, state: &reader.state_keys };
    let actions = crate::ff_import_actions::import(&mut project, &files, &keys);
    reader.report.actions = actions.actions;
    reader.report.actions_skipped = actions.left_out;
    reader.report.action_values_unread = actions.values_unread;
    reader.report.action_notes = actions.notes;
    reader.report.action_triggers = actions.by_trigger;
    reader.report.action_kinds = actions.by_kind;
    reader.report.action_skips = actions.left_out_by;
    // The widgets of the archive left out of the project: their files (`…/node/id-<Type>_<key>.yaml`) whose key isn't
    // a widget of the project; the Scaffold's own parts (AppBar, drawers, FAB) are the page's.
    // What FlutterFlow itself doesn't show: a widget left among the Scaffold's children outside its slots (no drawer,
    // no button: 3 templates), and the PlaceholderWidgets that only hold a branch's or a slot's widget (counted by
    // their content).
    let mut orphans = std::collections::HashSet::new();
    for (path, text) in files.iter().filter(|(p, _)| p.starts_with("page/") && p.ends_with("/page-widget-tree-outline.yaml")) {
        let _ = path;
        let Ok(outline) = crate::yaml_edit::to_json(text) else { continue };
        for c in outline.pointer("/node/children").and_then(Value::as_array).cloned().unwrap_or_default() {
            let ty = text_of(&c, "key").and_then(|k| k.rsplit_once('_').map(|(t, _)| t.to_string())).unwrap_or_default();
            if matches!(ty.as_str(), "Drawer" | "EndDrawer" | "FloatingActionButton") { continue; }
            fn keys(v: &Value, out: &mut std::collections::HashSet<String>) {
                match v {
                    Value::Object(o) => { if let Some(Value::String(k)) = o.get("key") { out.insert(k.clone()); } o.values().for_each(|x| keys(x, out)) }
                    Value::Array(a) => a.iter().for_each(|x| keys(x, out)),
                    _ => {}
                }
            }
            keys(&c, &mut orphans);
        }
    }
    for path in files.keys().filter(|p| (p.starts_with("page/") || p.starts_with("component/")) && p.contains("/node/id-") && p.ends_with(".yaml") && !p.contains("/trigger_actions/")) {
        let key = path.rsplit("/id-").next().unwrap_or_default().trim_end_matches(".yaml");
        // The type before the key (« Scaffold_container1_50 »: a Scaffold).
        let ty = key.split('_').next().unwrap_or(key);
        if matches!(ty, "Scaffold" | "AppBar" | "Drawer" | "EndDrawer" | "FloatingActionButton" | "PlaceholderWidget") || orphans.contains(key) { continue; }
        // A component's root is the component.
        if path.starts_with("component/") && path.split('/').nth(1).is_some_and(|c| c == format!("id-{key}")) { continue; }
        let placed = reader.widget_keys.get(key).is_some_and(|id| crate::app::find_node(&project, *id).is_some());
        if !placed { *reader.report.unplaced.entry(ty.to_string()).or_default() += 1; }
    }
    palette_leftovers(&mut project);
    reader.report.widget_keys = reader.widget_keys.iter().map(|(k, v)| (k.clone(), *v)).collect();
    reader.report.page_keys = reader.page_ids.iter().map(|(k, v)| (k.clone(), *v)).collect();
    icon_fonts(&mut project, &files, &reader.assets, &|p| reader.asset(p));
    custom_fonts(&mut project, &files, &|p| reader.asset(p));
    for file in reader.used.take() {
        let lower = file.to_lowercase();
        if !project.assets.contains(&file) && !lower.ends_with(".ttf") && !lower.ends_with(".otf") { project.assets.push(file); }
    }
    text_fonts(&mut project, &reader.assets);
    // FlutterFlow's names in the custom code: the standard ones (PLAN_CODE_PROPRE.md phase 5), said in the report and
    // kept in the project to be shown when it is opened (with Undo).
    let rewritten = crate::codegen::custom_rewrite::upgrade_project(&mut project);
    reader.report.code_rewrites = rewritten.iter().map(|r| (r.name.clone(), r.changes.clone())).collect();
    project.code_rewrites = rewritten;
    // A package name the app depends on (the « in_app_review » library uses package:in_app_review): pub refuses a
    // package that depends on itself, so the clone's own name takes « _app » (« in_app_review_app »).
    let mut other = project.clone();
    other.package_name.clear();
    let needed = crate::project_settings::detected_dependencies(&other);
    while needed.iter().any(|d| d.name == project.package_name) { project.package_name.push_str("_app"); }
    Ok((project, reader.report))
}

/// A code file's name (custom-code-files/id-<key>.yaml's `identifier.name`): its path under lib/custom_code, a
/// `.dart` file (`intl_phone_field.dart`, `providers/chat_provider.dart`).
pub(crate) fn code_file_name(def: &Value) -> Option<String> {
    let name = text_of(def, "identifier.name")?.trim().trim_start_matches('/').to_string();
    if name.is_empty() { return None; }
    Some(if name.ends_with(".dart") { name } else { format!("{name}.dart") })
}

/// custom-code-files/id-<key>.yaml (FlutterFlow's `customCode.customCodeFiles`, « Add Code File »): the custom code's
/// own Dart files, which its widgets and actions import (`import '/custom_code/intl_phone_field.dart';`), each with its
/// code as FlutterFlow keeps it; the export writes them at lib/custom_code/<name> (`sources::source_path`).
fn custom_code_files(project: &mut Project, files: &BTreeMap<String, String>) {
    let defs: Vec<&String> = files.keys().filter(|k| k.starts_with("custom-code-files/id-") && k.ends_with(".yaml") && k.matches('/').count() == 1).collect();
    for path in defs {
        let Some(def) = yaml(files, path) else { continue };
        let Some(name) = code_file_name(&def) else { continue };
        if project.custom_code.iter().any(|f| f.category == crate::sources::CODE_FILES && f.name == name) { continue; }
        project.custom_code.push(crate::sources::SourceFile {
            name,
            category: crate::sources::CODE_FILES.into(),
            source: text_of(&def, "code").unwrap_or_default(),
            return_type: "void".into(),
            include_context: false,
            ..Default::default()
        });
    }
}

/// custom-widgets/id-<key>.yaml (name, parameters) with its widget-code.dart: the project's
/// custom widgets, so their instances keep a definition and the export its code.
fn custom_widgets(project: &mut Project, files: &BTreeMap<String, String>) {
    for (folder, category, file) in [("custom-widgets", "Widgets", "widget-code.dart"), ("custom-actions", "Actions", "action-code.dart")] {
    let defs: Vec<String> = files.keys().filter(|k| k.starts_with(&format!("{folder}/id-")) && k.ends_with(".yaml") && k.matches('/').count() == 1).cloned().collect();
    for path in defs {
        let Some(def) = yaml(files, &path) else { continue };
        let Some(name) = text_of(&def, "identifier.name") else { continue };
        if project.custom_code.iter().any(|f| f.category == category && f.name == name) { continue; }
        let code = files.get(&format!("{}/{file}", path.trim_end_matches(".yaml"))).cloned().unwrap_or_default();
        // The archive keeps only the code below FlutterFlow's automatic imports: they go back on top.
        // The app state, constants and data structs it uses, from the files the export writes
        // (the original imports them through FlutterFlow's own index files).
        let mut uses = String::new();
        if code.contains("FFAppState") { uses.push_str("import '/app_state.dart';\n"); }
        if code.contains("FFAppConstants") { uses.push_str("import '/app_constants.dart';\n"); }
        // A widget calling the project's custom actions (VocoStar SupportChatWidget → supportInit).
        let action_names: Vec<String> = files.keys().filter(|k| k.starts_with("custom-actions/id-") && k.ends_with(".yaml") && k.matches('/').count() == 1)
            .filter_map(|k| yaml(files, k)).filter_map(|d| text_of(&d, "identifier.name")).collect();
        if category == "Widgets" && !code.contains("custom_code/actions/index.dart") && action_names.iter().any(|a| code.contains(&format!("{a}("))) {
            uses.push_str("import '/custom_code/actions/index.dart';\n");
        }
        for dt in &project.data_types {
            if code.contains(&format!("{}Struct", crate::codegen::pascal(&dt.name))) {
                uses.push_str(&format!("import '/backend/schema/structs/{}_struct.dart';\n", crate::codegen::snake(&dt.name)));
            }
        }
        let code = if code.contains("package:flutter/material.dart") { format!("{uses}{code}") } else {
            // A FlutterFlow project's custom code keeps FlutterFlow's names.
            let header = crate::custom::original_template(&crate::codegen::Names::FLUTTERFLOW, category);
            let header = header.split("\n\n").next().unwrap_or("").to_string();
            format!("{header}\n{uses}\n{code}")
        };
        let mut parameters = vec![];
        if let Some(Value::Array(params)) = def.get("parameters").or_else(|| def.get("arguments")) {
            for p in params {
                let scalar = text_of(p, "dataType.scalarType").unwrap_or_default();
                // width / height (a widget property) are the widget's own arguments already; an icon is a Widget
                // argument (`final Widget iconOn;`, given `Icon(…)`).
                let icon = scalar == "WidgetProperty" && text_of(p, "dataType.subType.widgetPropertyType").as_deref() == Some("ICON");
                if scalar == "WidgetProperty" && !icon { continue; }
                // A custom action's callback stays a plain value here (the rebuild takes callbacks on
                // widgets only); its code calls it all the same.
                // A data struct by its class (`List<CartItemStruct>`): the value given is made one (crate::custom::value_dart).
                let structure = (scalar == "DataStruct" || text_of(p, "dataType.listType.scalarType").as_deref() == Some("DataStruct"))
                    .then(|| text_of(p, "dataType.subType.dataStructIdentifier.name")).flatten().map(|n| format!("{}Struct", crate::codegen::pascal(&n)));
                let ty = match scalar.as_str() { _ if icon => "Icon", _ if structure.is_some() => structure.as_deref().unwrap_or("dynamic"), "Integer" => "int", "Double" => "double", "Boolean" => "bool", "Color" => "Color", "DateTime" => "DateTime", "String" | "ImagePath" | "VideoPath" | "AudioPath" => "String", "Action" if category == "Widgets" => "Action", _ => "dynamic" };
                parameters.push(crate::custom::Parameter {
                    name: text_of(p, "identifier.name").unwrap_or_default(),
                    ty: ty.into(),
                    // An action callback's own arguments sit in dataType too: it isn't a list.
                    is_list: ty != "Action" && at(p, "dataType.listType").is_some(),
                    nullable: flag(p, "dataType.nonNullable") != Some(true),
                });
            }
        }
        let include_context = flag(&def, "includeContext").unwrap_or(false);
        project.custom_code.push(crate::sources::SourceFile { name, category: category.into(), source: code, parameters, include_context, ..Default::default() });
    }
    }
}

/// A widget's animations ("animations: [{trigger, effects: [...]}]"): the effects the rebuild
/// models (fade, scale, slide, shake, blur, rotate) with their curve, delay, duration and values.
fn animations(file: &Value) -> Vec<Animation> {
    let Some(Value::Array(groups)) = file.get("animations") else { return vec![] };
    let mut out = vec![];
    for g in groups {
        let trigger = match text_of(g, "trigger").as_deref() { Some("ON_PAGE_LOAD") => AnimTrigger::OnPageLoad, _ => AnimTrigger::OnActionTrigger };
        let Some(Value::Array(effects)) = g.get("effects") else { continue };
        for e in effects {
            // Each effect and its values, FlutterFlow's names (`slide.beginDx`) as the panel's and the export's
            // (`animation_fields`: beginX). Before, only Fade's values were read and Slide (« slide », 3 355 effects of
            // the templates) wasn't at all: its On Action Trigger animations exported no code.
            let (effect, key, fields): (Effect, &str, &[(&str, &str)]) = match () {
                _ if e.get("fade").is_some() => (Effect::Fade, "fade", &[("begin", "begin"), ("end", "end")]),
                _ if e.get("slide").is_some() => (Effect::Slide, "slide", &[("beginDx", "beginX"), ("beginDy", "beginY"), ("endDx", "endX"), ("endDy", "endY")]),
                _ if e.get("move").is_some() => (Effect::Slide, "move", &[("beginDx", "beginX"), ("beginDy", "beginY"), ("endDx", "endX"), ("endDy", "endY")]),
                _ if e.get("scale").is_some() => (Effect::Scale, "scale", &[("beginDx", "beginX"), ("beginDy", "beginY"), ("endDx", "endX"), ("endDy", "endY")]),
                _ if e.get("shake").is_some() => (Effect::Shake, "shake", &[("hz", "hz"), ("offsetDx", "offsetX"), ("offsetDy", "offsetY"), ("rotationDegrees", "rotation")]),
                _ if e.get("blur").is_some() => (Effect::Blur, "blur", &[("beginDx", "beginX"), ("beginDy", "beginY"), ("endDx", "endX"), ("endDy", "endY")]),
                _ if e.get("rotate").is_some() => (Effect::Rotate, "rotate", &[("begin", "begin"), ("end", "end")]),
                _ if e.get("saturate").is_some() => (Effect::Saturate, "saturate", &[("begin", "begin"), ("end", "end")]),
                _ if e.get("tint").is_some() => (Effect::Tint, "tint", &[("begin", "begin"), ("end", "end")]),
                _ if e.get("tilt").is_some() => (Effect::Tilt, "tilt", &[("beginHorizontal", "beginX"), ("beginVertical", "beginY"), ("endHorizontal", "endX"), ("endVertical", "endY")]),
                _ if e.get("shimmer").is_some() => (Effect::Shimmer, "shimmer", &[("angleDegrees", "angle")]),
                _ if e.get("flip").is_some() => (Effect::Flip, "flip", &[("begin", "begin"), ("end", "end")]),
                _ => continue,
            };
            let mut a = crate::inspector::new_animation(effect, trigger);
            let ms = |path: &str| text_of(e, path).and_then(|v| v.parse::<f32>().ok());
            if let Some(d) = ms("delay.inputValue.serializedValue") { a.delay_ms = d.max(0.0) as u32; }
            if let Some(d) = ms("duration.inputValue.serializedValue") { a.duration_ms = d.max(0.0) as u32; }
            if let Some(c) = text_of(e, "curve").filter(|c| !c.is_empty() && c != "CURVE_UNDEFINED") { a.settings.curve = words(&c); }
            let effect_values = e.get(key).cloned().unwrap_or(Value::Null);
            for (from, to) in fields {
                // A number as text (`{inputValue: {serializedValue: "20"}}`), or a plain one.
                let v = text_of(&effect_values, &format!("{from}.inputValue.serializedValue")).or_else(|| num(&effect_values, &format!("{from}.inputValue")).map(|x| x.to_string()))
                    .or_else(|| num(&effect_values, from).map(|x| x.to_string()));
                if let Some(v) = v.filter(|v| v.trim().parse::<f64>().is_ok()) { a.settings.values.insert((*to).into(), Input::literal(VarType::Double, v.trim())); }
            }
            // Tint's and Shimmer's colour.
            if matches!(effect, Effect::Tint | Effect::Shimmer) {
                let input = match colour(&effect_values, "color") {
                    Some(ColorRef::Custom(v)) => Some(Input::literal(VarType::Color, format!("#{:02X}{:02X}{:02X}{:02X}", v[3], v[0], v[1], v[2]))),
                    Some(ColorRef::Theme(name)) => {
                        let mut b = Binding::new(Source::DesignToken, format!("color:{name}"));
                        b.ty = Some(VarType::Color);
                        Some(Input { ty: VarType::Color, value: String::new(), variable: Some(Box::new(b)) })
                    }
                    _ => None,
                };
                if let Some(input) = input { a.settings.values.insert("color".into(), input); }
            }
            out.push(a);
        }
    }
    out
}

/// The options of a widget's animations (FlutterFlow's per trigger: On Page Load's loop, reverse, hide before
/// animating and same interval; On Action Trigger's apply initial state), as the Animations panel keeps them.
fn animation_options(file: &Value, options: &mut [crate::inspector::AnimationOptions; 2]) {
    let Some(Value::Array(groups)) = file.get("animations") else { return };
    for g in groups {
        let i = usize::from(text_of(g, "trigger").as_deref() != Some("ON_PAGE_LOAD"));
        let o = &mut options[i];
        if let Some(b) = flag(g, "loop") { o.looping = b; }
        if let Some(b) = flag(g, "reverse") { o.reverse = b; }
        if let Some(b) = flag(g, "hideBeforeAnimating") { o.hide_before = b; }
        if let Some(b) = flag(g, "useSameInterval") { o.apply_same = b; }
        if let Some(b) = flag(g, "applyInitialState") { o.apply_initial = b; }
    }
}

/// The project's own icon fonts ("custom:<family>:…" icons), kept in "theme.icon_fonts" for the canvas, the preview
/// and the export (`fonts:` of the pubspec) to draw them: the theme's (theme.yaml `customIconFamilys`: a family, its
/// file, its icons, as FlutterFlow's Theme › Custom Icons lists them; their file on this computer, the marketplace's
/// media cache), else a <family>.ttf / .otf beside the archive. The theme's icons are the picker's (« theme.icons »).
/// Before, only a font beside the archive was found: ShopApp's « Menu » icon of its AppBar's Leading was its initial.
fn icon_fonts(project: &mut Project, files: &BTreeMap<String, String>, assets: &HashMap<String, String>, asset: &dyn Fn(&str) -> String) {
    let mut fonts: BTreeMap<String, String> = project.settings.get("theme.icon_fonts").and_then(|t| serde_json::from_str(t).ok()).unwrap_or_default();
    let mut rows = crate::settings::rows(project, "theme.icons");
    for family in yaml(files, "theme.yaml").and_then(|t| t.get("customIconFamilys").and_then(Value::as_array).cloned()).unwrap_or_default() {
        let Some(name) = text_of(&family, "familyName").filter(|n| !n.trim().is_empty()) else { continue };
        if let Some(file) = text_of(&family, "iconFilePath").map(|p| asset(&p)).filter(|f| !f.starts_with("http") && Path::new(f).is_file()) {
            fonts.entry(name.clone()).or_insert(file);
        }
        for icon in family.get("icons").and_then(Value::as_array).cloned().unwrap_or_default() {
            let (Some(icon_name), Some(code)) = (text_of(&icon, "iconName"), num(&icon, "codePoint")) else { continue };
            let row = vec![icon_name, name.clone(), format!("{:x}", code as u32)];
            if !rows.contains(&row) { rows.push(row); }
        }
    }
    let mut families = std::collections::BTreeSet::new();
    for root in project.roots() {
        root.walk(&mut |n: &Node| if let Some(rest) = n.props.icon().strip_prefix("custom:") { families.insert(rest.split(':').next().unwrap_or("").to_string()); });
    }
    for f in families {
        if fonts.contains_key(&f) { continue; }
        if let Some(path) = [".ttf", ".otf"].iter().find_map(|ext| assets.get(&format!("{f}{ext}")).cloned()) { fonts.insert(f, path); }
    }
    if !fonts.is_empty() { project.settings.insert("theme.icon_fonts".into(), serde_json::to_string(&fonts).unwrap_or_default()); }
    if !rows.is_empty() { crate::settings::set_rows(project, "theme.icons", &rows); }
}

/// The theme's own fonts (theme.yaml `customFonts`: a family, its files by weight) on this computer, kept in
/// "theme.text_fonts" as [regular, bold] for each family, which the theme's styles and the texts' own families name
/// (Meal Planner: SF Pro, SF-Pro-Text-*.otf).
fn custom_fonts(project: &mut Project, files: &BTreeMap<String, String>, asset: &dyn Fn(&str) -> String) {
    let Some(Value::Array(fonts)) = yaml(files, "theme.yaml").and_then(|t| t.get("customFonts").cloned()) else { return };
    let mut out: BTreeMap<String, Vec<String>> = project.settings.get("theme.text_fonts").and_then(|t| serde_json::from_str(t).ok()).unwrap_or_default();
    for font in &fonts {
        let Some(family) = text_of(font, "fontFamily") else { continue };
        let weighted: Vec<(u32, bool, String)> = font.get("fontFileData").and_then(Value::as_array).cloned().unwrap_or_default().iter().filter_map(|f| {
            let file = asset(&text_of(f, "fontFilePath")?);
            (!file.starts_with("http") && Path::new(&file).is_file()).then(|| (text_of(f, "weight").and_then(|w| w.trim_start_matches('w').parse().ok()).unwrap_or(400), flag(f, "italic").unwrap_or(false), file))
        }).filter(|(_, italic, _)| !italic).collect();
        let nearest = |target: u32| weighted.iter().min_by_key(|(w, _, _)| (*w as i64 - target as i64).abs()).map(|(_, _, f)| f.clone());
        if let (Some(regular), Some(bold)) = (nearest(400), nearest(700)) { out.insert(family, vec![regular, bold]); }
    }
    if !out.is_empty() { project.settings.insert("theme.text_fonts".into(), serde_json::to_string(&out).unwrap_or_default()); }
}

/// The theme's text fonts found beside the archive (<Family>-Regular.ttf, <Family>-Bold.ttf…),
/// kept in "theme.text_fonts" so the canvas writes with them (VocoStar: Rubik).
fn text_fonts(project: &mut Project, assets: &HashMap<String, String>) {
    let mut fonts: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for family in [&project.theme.heading_font, &project.theme.body_font] {
        if family.is_empty() || fonts.contains_key(family) || project.settings.get("theme.text_fonts").is_some_and(|t| t.contains(&format!("\"{family}\""))) { continue; }
        let file = family.replace(' ', "");
        let find = |weights: &[&str]| weights.iter().find_map(|w| [".ttf", ".otf"].iter().find_map(|e| assets.get(&format!("{file}-{w}{e}")).cloned()));
        if let Some(regular) = find(&["Regular", "Medium"]) {
            let bold = find(&["SemiBold", "Bold"]).unwrap_or_else(|| regular.clone());
            fonts.insert(family.clone(), vec![regular, bold]);
        }
    }
    if !fonts.is_empty() {
        let mut all: BTreeMap<String, Vec<String>> = project.settings.get("theme.text_fonts").and_then(|t| serde_json::from_str(t).ok()).unwrap_or_default();
        all.extend(fonts);
        project.settings.insert("theme.text_fonts".into(), serde_json::to_string(&all).unwrap_or_default());
    }
}

/// nav-bar.yaml: shown or not, its style, colours, labels and the pages' order, into the Nav Bar
/// settings the canvas paints from (settings_visual::paint_nav).
fn nav_bar(project: &mut Project, files: &BTreeMap<String, String>, page_ids: &HashMap<String, u64>) {
    let Some(bar) = yaml(files, "nav-bar.yaml") else { return };
    project.show_nav_bar = flag(&bar, "show").unwrap_or(false);
    let hex = |project: &Project, v: Option<&Value>| -> Option<String> {
        let v = v?;
        let c = match text_of(v, "themeColor").map(|n| words(&n)).or_else(|| text_of(v, "paletteColorName").map(|n| palette_name(&n))) {
            Some(name) => project.theme.color(&name, false),
            None => argb(&text_of(v, "value")?)?,
        };
        Some(format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2]))
    };
    let style = match text_of(&bar, "navBarType").as_deref() {
        Some("FLOATING_NAV_BAR") => "Floating Nav Bar",
        Some("GOOGLE_NAV_BAR") => "Google Nav Bar",
        _ => "Flutter Default Nav Bar",
    };
    if style == "Floating Nav Bar" {
        // As the original's canvas draws it (VocoStar UserVocals capture, 2026-11-15): across the
        // whole width, 77 dp tall, corners of 8, the selected item inset by its item padding (10).
        for (k, v) in [("navbar.margin", "0,0"), ("navbar.radius", "8"), ("navbar.button_radius", "8"), ("navbar.height", "77")] { project.settings.insert(k.into(), v.into()); }
        if let Some(pad) = num(&bar, "floatingNavBarSettings.itemPadding.topValue.inputValue") { project.settings.insert("navbar.button_margin".into(), pad.to_string()); }
    }
    let mut set = |k: &str, v: String| { project.settings.insert(k.into(), v); };
    set("navbar.style", style.into());
    let colours = [("navbar.background", bar.get("backgroundColor")), ("navbar.selected", bar.get("selectedIconColor")),
        ("navbar.unselected", bar.get("unselectedIconColor")), ("navbar.indicator", at(&bar, "floatingNavBarSettings.selectedBackgroundColor"))];
    let colours: Vec<(&str, String)> = colours.iter().filter_map(|(k, v)| hex(project, *v).map(|h| (*k, h))).collect();
    for (k, h) in colours { project.settings.insert(k.into(), h); }
    // No selected colour: FlutterFlow paints the selected item in the theme's Primary (Meal Planner's green « Meals »),
    // not the settings' default.
    if !project.settings.contains_key("navbar.selected") {
        let c = project.theme.color("Primary", false);
        project.settings.insert("navbar.selected".into(), format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2]));
    }
    for (key, field) in [("navbar.labels_selected", "showSelectedLabels"), ("navbar.labels_unselected", "showUnselectedLabels")] {
        if let Some(on) = flag(&bar, field) { project.settings.insert(key.into(), on.to_string()); }
    }
    if let Some(Value::Array(order)) = bar.get("pageKeyRefOrder") {
        let ids: Vec<u64> = order.iter().filter_map(|e| text_of(e, "key")).filter_map(|k| page_ids.get(&k).copied()).collect();
        project.settings.insert("navbar.order".into(), serde_json::to_string(&ids).unwrap_or_default());
    }
}

fn first_text(n: &Node) -> Option<String> {
    first_text_node(n).map(|t| t.props.text().clone())
}

fn first_text_node(n: &Node) -> Option<&Node> {
    if n.kind == Kind::Text && !n.props.text().is_empty() { return Some(n); }
    n.children.iter().find_map(first_text_node)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A template's code files (« Add Code File », custom-code-files/) come over in their folder and are exported at
    /// lib/custom_code/<name>, their relative imports said from lib; a library's Library Values come over typed, an
    /// enum's default by its value's name.
    #[test]
    fn code_files_and_library_values_come_over() {
        let mut files = BTreeMap::new();
        let mut put = |path: &str, text: &str| { files.insert(path.to_string(), text.to_string()); };
        put("app-details.yaml", r#"{"name": "Lib"}"#);
        put("fullapp-marketplace.json", r#"{"item": "x", "schema": "FFProject"}"#);
        put("custom-code-files/id-pgk3ty.yaml", r#"{"identifier": {"name": "intl_phone_field.dart", "key": "pgk3ty"}, "folderKey": "fs18usns",
            "code": "import '../library_values.dart';\nclass IntlPhoneField {\n  final String code = FFLibraryValues().appName;\n}\n"}"#);
        put("custom-code-files/id-x2.yaml", r#"{"identifier": {"name": "providers/chat_provider.dart", "key": "x2"}, "code": "import '../models/message.dart';\nclass ChatProvider {}\n"}"#);
        put("folders.yaml", r#"{"rootFolders": [{"key": "__ff_custom_code__", "name": "CustomCode", "children": [{"key": "__ff_custom_code_actions__", "name": "Actions"}, {"key": "fs18usns", "name": "Utility"}]}]}"#);
        put("enums/id-vcqwi.yaml", r#"{"identifier": {"name": "authOption", "key": "vcqwi"}, "elements": [{"identifier": {"name": "Firebase", "key": "995lb"}}, {"identifier": {"name": "None", "key": "mmgsp"}}]}"#);
        put("library-values.yaml", r#"{"libraryParameters": [{"identifier": {"name": "appName", "key": "v1"}, "defaultValue": {}, "dataType": {"scalarType": "String", "nonNullable": true}},
            {"identifier": {"name": "bufferSize", "key": "v2"}, "defaultValue": {"serializedValue": "12"}, "dataType": {"scalarType": "Integer"}},
            {"identifier": {"name": "Authentication", "key": "v3"}, "defaultValue": {"serializedValue": "mmgsp"}, "dataType": {"scalarType": "Enum", "nonNullable": true, "subType": {"enumIdentifier": {"name": "authOption", "key": "vcqwi"}}}}]}"#);
        let (project, _) = marketplace_project(&files).unwrap();
        let code: Vec<&crate::sources::SourceFile> = project.custom_code.iter().filter(|f| f.category == crate::sources::CODE_FILES).collect();
        assert_eq!(code.len(), 2);
        let phone = code.iter().find(|f| f.name == "intl_phone_field.dart").unwrap();
        assert_eq!(crate::sources::source_path(phone), "lib/custom_code/intl_phone_field.dart");
        assert!(crate::sources::source_error(phone, &project.custom_code).is_none());
        // In the « Utility » folder of CustomCode, as FlutterFlow's explorer shows it.
        let config = crate::file_editor::configuration(&project);
        let folder = config.source_folder(phone).map(|i| config.folders[i].name.clone());
        assert_eq!(folder.as_deref(), Some("Utility"));
        let exported = crate::sources::export_files(&project);
        let file = exported.iter().find(|f| f.path == "lib/custom_code/intl_phone_field.dart").expect("the code file is exported");
        assert!(file.text.contains("import '/library_values.dart';"), "{}", file.text);
        let chat = exported.iter().find(|f| f.path == "lib/custom_code/providers/chat_provider.dart").expect("a code file in a folder is exported");
        assert!(chat.text.contains("import '/custom_code/models/message.dart';"), "{}", chat.text);
        let values = crate::library_page::values(&project);
        let by = |n: &str| values.iter().find(|v| v.name == n).cloned().unwrap();
        assert_eq!((by("appName").ty.as_str(), by("appName").nullable), ("String", false));
        assert_eq!((by("bufferSize").ty.as_str(), by("bufferSize").default.as_str()), ("Integer", "12"));
        assert_eq!((by("Authentication").ty.as_str(), by("Authentication").data_type.as_str(), by("Authentication").default.as_str()), ("Enum", "authOption", "None"));
    }

    /// The palette's own colours (`customPaletteColors`) are theme colours, which a widget's colour names
    /// (`paletteColorName`) and custom code reads by name (b0vs's primaryBtnText, ShopApp's lineColor).
    #[test]
    fn a_templates_palette_colours_are_the_themes() {
        let mut files = BTreeMap::new();
        let mut put = |path: &str, text: &str| { files.insert(path.to_string(), text.to_string()); };
        put("app-details.yaml", r#"{"name": "T"}"#);
        put("fullapp-marketplace.json", r#"{"item": "x", "schema": "FFProject"}"#);
        put("theme/color-scheme.yaml", r#"{"primary": {"value": "4283120111"}, "customPaletteColors": [{"value": "4294967295", "paletteColorName": "primaryBtnText", "darkModeColor": {"value": "4278190080"}}, {"value": "4292928487", "paletteColorName": "Icon Color"}]}"#);
        put("page/id-Scaffold_a.yaml", r#"{"name": "Home"}"#);
        put("page/id-Scaffold_a/page-widget-tree-outline.yaml", r#"{"node": {"key": "Scaffold_a", "body": {"key": "Column_b", "children": [{"key": "Icon_i"}]}}}"#);
        let dir = "page/id-Scaffold_a/page-widget-tree-outline/node";
        put(&format!("{dir}/id-Scaffold_a.yaml"), r#"{"key": "Scaffold_a", "type": "Scaffold"}"#);
        put(&format!("{dir}/id-Column_b.yaml"), r#"{"key": "Column_b", "type": "Column"}"#);
        put(&format!("{dir}/id-Icon_i.yaml"), r#"{"key": "Icon_i", "type": "Icon", "props": {"icon": {"iconDataValue": {"inputValue": {"codePoint": 58136, "family": "MaterialIcons", "name": "home"}}, "colorValue": {"inputValue": {"paletteColorName": "Icon Color"}}}}}"#);
        let (project, _) = marketplace_project(&files).unwrap();
        let colour = |name: &str| project.theme.colors.iter().find(|c| c.name == name).map(|c| (c.light, c.dark));
        assert_eq!(colour("Primary Btn Text"), Some(([255, 255, 255, 255], [0, 0, 0, 255])), "{:?}", project.theme.colors.iter().map(|c| &c.name).collect::<Vec<_>>());
        assert!(colour("Icon Color").is_some());
        let mut found = None;
        project.pages[0].root.walk(&mut |n| if n.kind == Kind::Icon { found = Some(format!("{:?}", n.props)); });
        assert!(found.as_deref().is_some_and(|p| p.contains("Icon Color")), "{found:?}");
    }

    /// The theme's own icon fonts (theme.yaml `customIconFamilys`, ShopApp's « Menu »): their file from the cache,
    /// declared for the canvas and the export, their icons the picker's; an icon of the AppBar's Leading draws its
    /// glyph, not its initial.
    #[test]
    fn a_templates_icon_fonts_come_from_its_theme() {
        let cache = std::env::temp_dir().join(format!("fullapp-template-icons-{}", std::process::id()));
        std::fs::create_dir_all(cache.join("cb")).unwrap();
        std::fs::write(cache.join("cb/menu.ttf"), b"ttf").unwrap();
        std::fs::write(cache.join("index.json"), r#"{"projects/p/assets/k/Menu.ttf": "cb/menu.ttf"}"#).unwrap();
        let mut files = BTreeMap::new();
        let mut put = |path: &str, text: &str| { files.insert(path.to_string(), text.to_string()); };
        put("app-details.yaml", r#"{"name": "T"}"#);
        put("fullapp-marketplace.json", r#"{"item": "x", "schema": "FFProject"}"#);
        put("theme.yaml", r#"{"customIconFamilys": [{"familyName": "Menu", "iconFilePath": "projects/p/assets/k/Menu.ttf", "icons": [{"iconName": "menu4", "codePoint": 59404}]}]}"#);
        put("page/id-Scaffold_a.yaml", r#"{"name": "Home"}"#);
        put("page/id-Scaffold_a/page-widget-tree-outline.yaml", r#"{"node": {"key": "Scaffold_a", "appBar": {"key": "AppBar_b", "children": [{"key": "IconButton_l"}]}, "body": {"key": "Column_b"}}}"#);
        let dir = "page/id-Scaffold_a/page-widget-tree-outline/node";
        put(&format!("{dir}/id-Scaffold_a.yaml"), r#"{"key": "Scaffold_a", "type": "Scaffold"}"#);
        put(&format!("{dir}/id-AppBar_b.yaml"), r#"{"key": "AppBar_b", "type": "AppBar", "props": {"appBar": {}}}"#);
        put(&format!("{dir}/id-IconButton_l.yaml"), r#"{"key": "IconButton_l", "type": "IconButton", "props": {"iconButton": {"icon": {"iconDataValue": {"inputValue": {"codePoint": 59404, "family": "Menu", "isCustom": true, "name": "menu4"}}}}}}"#);
        put(&format!("{dir}/id-Column_b.yaml"), r#"{"key": "Column_b", "type": "Column"}"#);
        let (project, _) = marketplace_project_at(&files, Some(&cache)).unwrap();
        let fonts = crate::media::icon_fonts(&project);
        assert_eq!(fonts, vec![("Menu".to_string(), cache.join("cb/menu.ttf").to_string_lossy().to_string())], "{:?}", project.settings);
        assert_eq!(crate::icon_picker::custom_icons(&project), ["custom:Menu:e80c:menu4"]);
        let pubspec = crate::codegen::all_files(&project).into_iter().find(|f| f.path == "pubspec.yaml").unwrap().text;
        assert!(pubspec.contains("family: \"Menu\""), "{pubspec}");
        let _ = std::fs::remove_dir_all(&cache);
    }

    /// A marketplace template in the current format (marketplace_import::migrate): its pictures from the cache
    /// (no network), the widgets ff_import_widgets reads, a text FlutterFlow left out as empty, a button's text in
    /// its style's colour, a gradient, a phone-hidden widget, a FloatingActionButton, and a theme font of its own.
    #[test]
    fn a_marketplace_template_comes_over_with_its_cached_files_and_widgets() {
        let cache = std::env::temp_dir().join(format!("fullapp-template-assets-{}", std::process::id()));
        std::fs::create_dir_all(cache.join("ab")).unwrap();
        std::fs::write(cache.join("ab/photo.png"), b"png").unwrap();
        std::fs::write(cache.join("ab/font.otf"), b"otf").unwrap();
        std::fs::write(cache.join("index.json"), r#"{"projects/p/assets/k/photo.png": "ab/photo.png", "projects/p/assets/f/SF Pro.otf": "ab/font.otf"}"#).unwrap();
        let mut files = BTreeMap::new();
        let mut put = |path: &str, text: &str| { files.insert(path.to_string(), text.to_string()); };
        put("app-details.yaml", r#"{"name": "T"}"#);
        put("fullapp-marketplace.json", r#"{"item": "x", "schema": "FFProject"}"#);
        put("theme.yaml", r#"{"customFonts": [{"fontFamily": "SF Pro", "fontFileData": [{"fontFilePath": "projects/p/assets/f/SF Pro.otf", "weight": "w400"}]}]}"#);
        put("page/id-Scaffold_a.yaml", r#"{"name": "Home"}"#);
        put("page/id-Scaffold_a/page-widget-tree-outline.yaml", r#"{"node": {"key": "Scaffold_a", "body": {"key": "Column_b", "children": [{"key": "Image_i"}, {"key": "Tab_t"}, {"key": "Text_e"}, {"key": "Button_n"}, {"key": "Container_g"}]}, "children": [{"key": "FloatingActionButton_f", "children": [{"key": "Icon_c"}]}]}}"#);
        let dir = "page/id-Scaffold_a/page-widget-tree-outline/node";
        put(&format!("{dir}/id-Scaffold_a.yaml"), r#"{"key": "Scaffold_a", "type": "Scaffold"}"#);
        put(&format!("{dir}/id-Column_b.yaml"), r#"{"key": "Column_b", "type": "Column", "props": {"column": {}}}"#);
        put(&format!("{dir}/id-Image_i.yaml"), r#"{"key": "Image_i", "type": "Image", "props": {"image": {"pathValue": {"inputValue": "https://storage.googleapis.com/flutterflow-io-6f20.appspot.com/projects/p/assets/k/photo.png"}}, "responsiveVisibility": {"phoneHidden": true}}}"#);
        put(&format!("{dir}/id-Tab_t.yaml"), r#"{"key": "Tab_t", "type": "Tab", "props": {"tab": {"text": {"textValue": {"inputValue": "Posts"}}}}}"#);
        put(&format!("{dir}/id-Text_e.yaml"), r#"{"key": "Text_e", "type": "Text", "props": {"text": {"themeStyle": "BODY_MEDIUM", "textValue": {}}}}"#);
        put(&format!("{dir}/id-Button_n.yaml"), r#"{"key": "Button_n", "type": "Button", "props": {"button": {"text": {"themeStyle": "LABEL_MEDIUM", "textValue": {"inputValue": "Go"}}}}}"#);
        put(&format!("{dir}/id-Container_g.yaml"), r#"{"key": "Container_g", "type": "Container", "props": {"container": {"boxDecoration": {"gradient": {"colors": [{"color": {"inputValue": {"color": {"themeColor": "PRIMARY"}}}, "transitionPoint": {"inputValue": {"serializedValue": "0"}}}, {"color": {"inputValue": {"color": {"themeColor": "SECONDARY"}}}, "transitionPoint": {"inputValue": {"serializedValue": "1"}}}], "angleValue": {"inputValue": 45}}, "image": {"pathValue": {"inputValue": "projects/p/assets/k/photo.png"}}}}}}"#);
        put(&format!("{dir}/id-FloatingActionButton_f.yaml"), r#"{"key": "FloatingActionButton_f", "type": "FloatingActionButton", "props": {"floatingActionButton": {"elevationValue": {"inputValue": 4}}}}"#);
        put(&format!("{dir}/id-Icon_c.yaml"), r#"{"key": "Icon_c", "type": "Icon", "props": {"icon": {"iconDataValue": {"inputValue": {"name": "edit"}}}}}"#);
        let (project, _) = marketplace_project_at(&files, Some(&cache)).unwrap();
        let photo = cache.join("ab/photo.png").to_string_lossy().to_string();
        let page = &project.pages[0];
        let kids = &page.root.children;
        assert_eq!((kids[0].props.image_path(), kids[0].props.responsive_visibility.mobile), (&photo, false));
        assert_eq!(kids[1].props.text(), "Posts");
        assert_eq!(kids[2].props.text(), "", "a text FlutterFlow didn't write is empty, not « Hello World »");
        assert_eq!(*kids[3].props.color(), ColorRef::theme(Theme::style_default_color("Label Medium")));
        assert!(kids[4].props.gradient());
        assert_eq!((kids[4].props.spec.get("gradient_angle").map(String::as_str), kids[4].props.container().background_image.as_str()), (Some("45"), photo.as_str()));
        assert!(project.assets.contains(&photo), "a cached picture is in the project's Media");
        assert_eq!((page.fab.as_deref(), page.fab_options.elevation), (Some("edit"), 4.0));
        let fonts: BTreeMap<String, Vec<String>> = serde_json::from_str(&project.settings["theme.text_fonts"]).unwrap();
        assert_eq!(fonts["SF Pro"][0], cache.join("ab/font.otf").to_string_lossy());
        let _ = std::fs::remove_dir_all(&cache);
    }

    /// The AppBar's widgets by their slot (Leading, title, Actions, Bottom), the Drawer's and EndDrawer's content, and
    /// their actions read onto them; a page's On Shortcut Press on its body's root, with its keys; the page exported
    /// with them all (`leading:`, `actions: [...]`, `bottom:`, `Drawer(child:)`, `CallbackShortcuts`).
    #[test]
    fn the_app_bar_drawer_and_shortcuts_of_a_template_come_over() {
        let mut files = BTreeMap::new();
        let mut put = |path: &str, text: &str| { files.insert(path.to_string(), text.to_string()); };
        put("app-details.yaml", r#"{"name": "T"}"#);
        put("fullapp-marketplace.json", r#"{"item": "x", "schema": "FFProject"}"#);
        put("page/id-Scaffold_a.yaml", r#"{"name": "Home"}"#);
        put("page/id-Scaffold_b.yaml", r#"{"name": "Other"}"#);
        put("page/id-Scaffold_b/page-widget-tree-outline.yaml", r#"{"node": {"key": "Scaffold_b", "body": {"key": "Column_o"}}}"#);
        put("page/id-Scaffold_b/page-widget-tree-outline/node/id-Column_o.yaml", r#"{"key": "Column_o", "type": "Column"}"#);
        put("page/id-Scaffold_a/page-widget-tree-outline.yaml", r#"{"node": {"key": "Scaffold_a", "appBar": {"key": "AppBar_r", "title": {"key": "Row_t", "children": [{"key": "Image_l"}, {"key": "Text_t"}]}, "children": [{"key": "IconButton_m"}, {"key": "IconButton_s"}, {"key": "Row_x", "children": [{"key": "Text_x"}]}]}, "body": {"key": "Column_b"}, "children": [{"key": "Drawer_d", "children": [{"key": "Column_d", "children": [{"key": "Text_d"}]}]}, {"key": "EndDrawer_e", "children": [{"key": "Container_e"}]}]}}"#);
        let dir = "page/id-Scaffold_a/page-widget-tree-outline/node";
        put(&format!("{dir}/id-Scaffold_a.yaml"), r#"{"key": "Scaffold_a", "type": "Scaffold"}"#);
        put(&format!("{dir}/id-AppBar_r.yaml"), r#"{"key": "AppBar_r", "type": "AppBar", "props": {"appBar": {"bottomHeight": {"pixelsValue": {"inputValue": 40}}}}, "childPropertyMap": {"title": {"keyRefs": [{"key": "Row_t"}]}, "leading": {"keyRefs": [{"key": "IconButton_m"}]}, "actions": {"keyRefs": [{"key": "IconButton_s"}]}, "bottom": {"keyRefs": [{"key": "Row_x"}]}}}"#);
        put(&format!("{dir}/id-Row_t.yaml"), r#"{"key": "Row_t", "type": "Row"}"#);
        put(&format!("{dir}/id-Image_l.yaml"), r#"{"key": "Image_l", "type": "Image"}"#);
        put(&format!("{dir}/id-Text_t.yaml"), r#"{"key": "Text_t", "type": "Text", "props": {"text": {"textValue": {"inputValue": "Wallet"}}}}"#);
        put(&format!("{dir}/id-IconButton_m.yaml"), r#"{"key": "IconButton_m", "type": "IconButton", "props": {"iconButton": {"iconValue": {"inputValue": {"iconDataValue": {"inputValue": {"name": "menu"}}}}}}}"#);
        put(&format!("{dir}/id-IconButton_s.yaml"), r#"{"key": "IconButton_s", "type": "IconButton", "props": {"iconButton": {"iconValue": {"inputValue": {"iconDataValue": {"inputValue": {"name": "search"}}}}}}}"#);
        put(&format!("{dir}/id-Row_x.yaml"), r#"{"key": "Row_x", "type": "Row"}"#);
        put(&format!("{dir}/id-Text_x.yaml"), r#"{"key": "Text_x", "type": "Text", "props": {"text": {"textValue": {"inputValue": "Tabs"}}}}"#);
        put(&format!("{dir}/id-Column_b.yaml"), r#"{"key": "Column_b", "type": "Column"}"#);
        put(&format!("{dir}/id-Drawer_d.yaml"), r#"{"key": "Drawer_d", "type": "Drawer", "props": {"drawer": {"elevationValue": {"inputValue": 8}}}}"#);
        put(&format!("{dir}/id-Column_d.yaml"), r#"{"key": "Column_d", "type": "Column"}"#);
        put(&format!("{dir}/id-Text_d.yaml"), r#"{"key": "Text_d", "type": "Text", "props": {"text": {"textValue": {"inputValue": "Profile"}}}}"#);
        put(&format!("{dir}/id-EndDrawer_e.yaml"), r#"{"key": "EndDrawer_e", "type": "EndDrawer"}"#);
        put(&format!("{dir}/id-Container_e.yaml"), r#"{"key": "Container_e", "type": "Container"}"#);
        // Actions: the leading button opens… a page, the action button and the drawer's text navigate, the page has a
        // shortcut (Meta + Shift + G) going back.
        let navigate = |trigger: &str, to: &str| format!(r#"{{"rootAction": {{"key": "r1", "action": {{"key": "a1", "navigate": {{"isNavigateBack": false, "pageNodeKeyRef": {{"key": "{to}"}}}}}}}}, "trigger": {trigger}}}"#);
        put(&format!("{dir}/id-IconButton_m/trigger_actions/id-ON_TAP.yaml"), &navigate(r#"{"triggerType": "ON_TAP"}"#, "Scaffold_b"));
        put(&format!("{dir}/id-IconButton_s/trigger_actions/id-ON_TAP.yaml"), &navigate(r#"{"triggerType": "ON_TAP"}"#, "Scaffold_b"));
        put(&format!("{dir}/id-Text_d/trigger_actions/id-ON_TAP.yaml"), &navigate(r#"{"triggerType": "ON_TAP"}"#, "Scaffold_b"));
        put(&format!("{dir}/id-Text_t/trigger_actions/id-ON_TAP.yaml"), &navigate(r#"{"triggerType": "ON_TAP"}"#, "Scaffold_b"));
        put(&format!("{dir}/id-Scaffold_a/trigger_actions/id-0.yaml"), &navigate(r#"{"triggerType": "ON_SHORTCUT_PRESS", "shortcutInfo": {"keyboardKeys": ["8589935094", "8589935090", "103"]}}"#, "Scaffold_b"));
        let (project, report) = marketplace_project(&files).unwrap();
        assert_eq!((report.actions, report.actions_skipped), (5, 0), "{:?}", report.action_notes);
        let page = project.pages.iter().find(|p| p.name == "Home").unwrap();
        let bar = page.app_bar.as_ref().unwrap();
        let tapped = |n: &Node| n.flows.iter().any(|f| f.trigger == Trigger::OnTap && !f.actions.is_empty());
        let title = bar.title_widget.as_deref().unwrap();
        assert_eq!((title.kind, title.children.len(), bar.title.as_str()), (Kind::Row, 2, "Wallet"), "a Row title stays a Row, its text mirrored");
        assert!(tapped(&title.children[1]));
        let leading = bar.leading.as_deref().unwrap();
        assert_eq!((leading.kind, leading.props.icon().as_str()), (Kind::IconButton, "menu"));
        assert!(tapped(leading));
        assert_eq!(bar.actions.len(), 1);
        assert!(tapped(&bar.actions[0]));
        assert_eq!((bar.bottom.as_ref().map(|b| b.kind), bar.options.bottom_height), (Some(Kind::Row), Some(40.0)));
        let drawer = page.drawer_options.child.as_ref().unwrap();
        assert_eq!((page.drawer, drawer.kind, page.drawer_options.elevation), (true, Kind::Column, 8.0));
        assert!(tapped(&drawer.children[0]));
        assert_eq!(page.end_drawer_options.child.as_ref().map(|c| c.kind), Some(Kind::Container));
        // Every slot's widget is found as the body's are.
        for slot in page.slots() { assert!(crate::app::find_node(&project, slot.id).is_some()); }
        // The page's shortcut on its body's root, its keys with it.
        let shortcut = page.root.flows.iter().find(|f| f.trigger == Trigger::OnShortcut(1)).unwrap();
        assert_eq!(shortcut.actions.len(), 1);
        assert_eq!(crate::shortcuts::keys(&page.root, 1), vec![8589935094, 8589935090, 103]);
        // The page's code: its bar's slots, its drawers' content, its shortcut.
        let code = crate::codegen::page_file(&project, page).text;
        for part in ["leading: ", "actions: [", "bottom: PreferredSize(", "preferredSize: Size.fromHeight(40.0)", "drawer: Drawer(elevation: 8.0, child: ", "endDrawer: Drawer(", "CallbackShortcuts(", "LogicalKeySet(LogicalKeyboardKey(0x2000001f6), LogicalKeyboardKey(0x2000001f2), LogicalKeyboardKey(0x67))", "Focus(autofocus: true"] {
            assert!(code.contains(part), "{part} in\n{code}");
        }
        assert!(!code.contains("ListTile(title: Text("), "a drawer with its own content doesn't list the pages: {code}");
        // Saved and read back (the project's file, the YAML archive) with its slots and its shortcut.
        let json = crate::model::project_to_json(&project);
        let back = crate::model::project_from_json(&json).unwrap();
        let again = back.pages.iter().find(|p| p.name == "Home").unwrap();
        assert_eq!(again.app_bar, page.app_bar);
        assert_eq!((&again.drawer_options, &again.end_drawer_options), (&page.drawer_options, &page.end_drawer_options));
        assert_eq!(crate::shortcuts::keys(&again.root, 1), vec![8589935094, 8589935090, 103]);
        let archive = crate::project_yaml::files(&project);
        let read = crate::project_yaml_read::read(&archive.into_iter().collect()).unwrap();
        let read_page = read.pages.iter().find(|p| p.name == "Home").unwrap();
        assert_eq!(read_page.app_bar.as_ref().map(|b| (b.leading.is_some(), b.actions.len(), b.bottom.is_some())), Some((true, 1, true)));
        assert!(read_page.drawer_options.child.is_some());
        assert!(read_page.root.flows.iter().any(|f| f.trigger == Trigger::OnShortcut(1)));
        assert_eq!(crate::shortcuts::keys(&read_page.root, 1), vec![8589935094, 8589935090, 103]);
    }

    /// The storage bucket's files are one reference whatever their form (its address, a stray backslash, %-escapes).
    #[test]
    fn a_bucket_file_is_one_reference_in_any_form() {
        for form in ["https://storage.googleapis.com/flutterflow-io-6f20.appspot.com/projects/p/assets/k/a%402x.png", "projects/p/assets/k/a%402x.png", "projects/p/assets/k/a@2x.png\\"] {
            assert_eq!(asset_reference(form), "projects/p/assets/k/a@2x.png", "{form}");
        }
        assert_eq!(asset_reference("https://picsum.photos/600"), "https://picsum.photos/600");
    }

    /// The rebuild's own "Download Project YAMLs" archive reads back: same pages, components,
    /// texts and the start page.
    #[test]
    fn an_exported_archive_reads_back() {
        let original = crate::model::project_from_template("Travel App", "Round Trip");
        let zip = crate::project_yaml::zip(&crate::project_yaml::files(&original));
        let files = unzip(&zip).unwrap();
        let (project, report) = project_from(&files).unwrap();
        assert_eq!(project.name, "Round Trip");
        assert_eq!(project.pages.len(), original.pages.len());
        assert_eq!(report.pages, original.pages.len());
        assert_eq!(project.components.len(), original.components.len());
        let texts = |p: &Project| { let mut t = vec![]; for page in &p.pages { page.root.walk(&mut |n| if n.kind == Kind::Text { t.push(n.props.text().clone()) }); } t.sort(); t };
        assert_eq!(texts(&project), texts(&original));
        assert!(report.widgets > 10);
    }

    /// The rules FlutterFlow's own YAML needs: a component's dummy root goes, a Column left
    /// unset is centred across, a size left out is natural, a bar of height 0 has no title,
    /// Actions, generated-list labels and the nav bar (VocoStar's shapes, 2026-11-15).
    #[test]
    fn actions_generated_lists_and_the_nav_bar_come_over_as_the_original_shows_them() {
        let mut files = BTreeMap::new();
        let mut put = |path: &str, text: &str| { files.insert(path.to_string(), text.to_string()); };
        put("app-details.yaml", "name: Sample\n");
        put("nav-bar.yaml", "show: true\nnavBarType: FLOATING_NAV_BAR\nfloatingNavBarSettings:\n  itemPadding:\n    topValue:\n      inputValue: 10\npageKeyRefOrder:\n  - key: Scaffold_p2\n  - key: Scaffold_p1\n");
        for (key, name) in [("Scaffold_p1", "Home"), ("Scaffold_p2", "Other")] {
            put(&format!("page/id-{key}.yaml"), &format!("name: {name}\n"));
            put(&format!("page/id-{key}/page-widget-tree-outline/node/id-{key}.yaml"), &format!("key: {key}\ntype: Scaffold\nprops:\n  scaffold:\n    navBarItem:\n      show: true\n      label:\n        textValue:\n          inputValue: {name}\n"));
        }
        put("page/id-Scaffold_p2/page-widget-tree-outline.yaml", "node:\n  key: Scaffold_p2\n");
        put("page/id-Scaffold_p1/page-widget-tree-outline.yaml", "node:\n  key: Scaffold_p1\n  body:\n    key: Column_b1\n    children:\n      - key: Button_n1\n      - key: ListView_l1\n        children:\n          - key: Text_t1\n");
        let dir = "page/id-Scaffold_p1/page-widget-tree-outline/node";
        put(&format!("{dir}/id-Button_n1.yaml"), "key: Button_n1\ntype: Button\nprops:\n  button:\n    text:\n      textValue:\n        inputValue: Go\n");
        put(&format!("{dir}/id-Button_n1/trigger_actions/id-ON_TAP.yaml"), "rootAction:\n  key: r1\n  action:\n    key: a1\n  followUpAction:\n    key: r2\n    action:\n      key: a2\ntrigger:\n  triggerType: ON_TAP\n");
        put(&format!("{dir}/id-Button_n1/trigger_actions/id-ON_TAP/action/id-a1.yaml"), "waitAction:\n  durationMillisValue:\n    inputValue: 500\nkey: a1\n");
        put(&format!("{dir}/id-Button_n1/trigger_actions/id-ON_TAP/action/id-a2.yaml"), "navigate:\n  isNavigateBack: false\n  pageNodeKeyRef:\n    key: Scaffold_p2\nkey: a2\n");
        put(&format!("{dir}/id-ListView_l1.yaml"), "key: ListView_l1\ntype: ListView\nprops:\n  listView: {}\ngeneratorVariable:\n  identifier:\n    name: appOnBoard\n");
        put(&format!("{dir}/id-Text_t1.yaml"), "key: Text_t1\ntype: Text\nprops:\n  text:\n    textValue:\n      variable:\n        source: GENERATOR_VARIABLE\n        operations:\n          - accessDataStructField:\n              fieldIdentifier:\n                name: title\n        nodeKeyRef:\n          key: ListView_l1\n");
        let (project, report) = project_from(&files).unwrap();
        let home = project.pages.iter().find(|p| p.name == "Home").unwrap();
        let other = project.pages.iter().find(|p| p.name == "Other").unwrap();
        let button = &home.root.children[0];
        // Wait, then Navigate To (crate::ff_import_actions).
        let calls: Vec<(String, String)> = button.flows[0].actions.iter().filter_map(|a| if let Action::Do(c) = a { Some((c.kind.clone(), c.get(if c.kind == "wait" { "millis" } else { "page" }).to_string())) } else { None }).collect();
        assert_eq!(calls, vec![("wait".to_string(), "500".to_string()), ("navigate_to".to_string(), other.id.to_string())]);
        assert_eq!(report.actions, 2);
        // "[appOnBoard item -> title]", in a list marked for the builder's template-and-copies view.
        let list = &home.root.children[1];
        assert_eq!(list.props.spec.get("generator").map(String::as_str), Some("appOnBoard"));
        assert_eq!(list.children[0].props.text(), "[appOnBoard item -> title]");
        assert!(project.show_nav_bar && home.nav_item.as_ref().is_some_and(|i| i.label == "Home"));
        assert_eq!(project.settings.get("navbar.style").map(String::as_str), Some("Floating Nav Bar"));
        assert_eq!(project.settings.get("navbar.order").unwrap(), &serde_json::to_string(&[other.id, home.id]).unwrap());
    }

    /// Font Awesome and custom icons keep their font, a parameter is found by its key.
    /// A Wrap keeps what FlutterFlow's YAML says of it: spacing, run spacing, both alignments, cross alignment,
    /// direction, vertical direction and clip (FFWrap's fields and enum names).
    /// What the right panel shows of VocoStar comes over (vocostar-panels-20261120): a component's parameters in their
    /// declaration order, required when non-nullable; an instance's custom function values and Unique Key; a custom
    /// widget's values by its parameters' keys (not the stale passes), a colour and a page state; the Scaffold's
    /// switches; a switch set from a global property and shown under a condition; a computed list's description.
    #[test]
    fn the_right_panel_values_come_over_as_flutterflow_shows_them() {
        let mut files = BTreeMap::new();
        let mut put = |path: &str, text: &str| { files.insert(path.to_string(), text.to_string()); };
        put("app-details.yaml", "name: Sample\n");
        put("app-state.yaml", "fields:\n  - parameter:\n      identifier:\n        name: appMenu\n        key: s1\n      dataType:\n        listType:\n          scalarType: DataStruct\n        subType:\n          dataStructIdentifier:\n            name: menu\n");
        put("custom-functions/id-f1.yaml", "identifier:\n  name: parseJson\n  key: f1\narguments:\n  - identifier:\n      name: textString\n      key: a1\n    dataType:\n      scalarType: String\nreturnParameter:\n  dataType:\n    scalarType: JSON\n");
        put("custom-widgets/id-w1.yaml", "identifier:\n  name: Camera\n  key: w1\nparameters:\n  - identifier:\n      name: dimensions\n      key: d2\n    dataType:\n      scalarType: WidgetProperty\n  - identifier:\n      name: fontSize\n      key: n2\n    dataType:\n      scalarType: Double\n  - identifier:\n      name: colour\n      key: c2\n    dataType:\n      scalarType: Color\n  - identifier:\n      name: recording\n      key: r2\n    dataType:\n      scalarType: Boolean\n");
        put("component/id-Container_c1.yaml", "name: Card\nparams:\n  zz1:\n    identifier:\n      name: mediaID\n      key: zz1\n    dataType:\n      scalarType: String\n      nonNullable: true\n  aa2:\n    identifier:\n      name: output\n      key: aa2\n    dataType:\n      scalarType: JSON\n  mm3:\n    identifier:\n      name: type\n      key: mm3\n    dataType:\n      scalarType: String\n      nonNullable: true\n");
        put("component/id-Container_c1/component-widget-tree-outline.yaml", "node:\n  key: Container_c1\n  children:\n    - key: Switch_s1\n");
        put("component/id-Container_c1/component-widget-tree-outline/node/id-Container_c1.yaml", "key: Container_c1\ntype: Container\nname: Card\nisDummyRoot: true\n");
        put("component/id-Container_c1/component-widget-tree-outline/node/id-Switch_s1.yaml",
            "key: Switch_s1\ntype: Switch\nprops:\n  visibility:\n    visibleValue:\n      variable:\n        source: FUNCTION_CALL\n        functionCall:\n          values:\n            - variable:\n                source: WIDGET_CLASS_PARAMETER\n                baseVariable:\n                  widgetClass:\n                    paramIdentifier:\n                      name: type\n                      key: mm3\n            - inputValue:\n                serializedValue: home\n          condition:\n            relation: EQUAL_TO\n      mostRecentInputValue: true\n  switchWidget:\n    initialValueValue:\n      variable:\n        source: GLOBAL_PROPERTIES\n        baseVariable:\n          globalProperties:\n            property: IS_LIGHT_MODE\n");
        put("page/id-Scaffold_p1.yaml", "name: Library\n");
        put("page/id-Scaffold_p1/page-widget-tree-outline.yaml", "node:\n  key: Scaffold_p1\n  body:\n    key: Column_b1\n    children:\n      - key: ListView_l1\n        children:\n          - key: Container_i1\n      - key: Container_w1\n");
        let dir = "page/id-Scaffold_p1/page-widget-tree-outline/node";
        put(&format!("{dir}/id-Scaffold_p1.yaml"), "key: Scaffold_p1\ntype: Scaffold\nprops:\n  scaffold:\n    safeArea: true\n    disableAndroidBackButton: true\n    navBarItem:\n      show: true\n      alwaysShowNavBar: true\n      navIcon:\n        sizeValue:\n          inputValue: 26\n        iconDataValue:\n          inputValue:\n            name: folder_rounded\n      label:\n        textValue:\n          inputValue: Library\n");
        put(&format!("{dir}/id-ListView_l1.yaml"), "key: ListView_l1\ntype: ListView\ngeneratorVariable:\n  identifier:\n    name: menu\n  variable:\n    source: LOCAL_STATE\n    baseVariable:\n      localState:\n        fieldIdentifier:\n          name: appCategory\n          key: s1\n        stateVariableType: APP_STATE\n    operations:\n      - listWhereOperation:\n          conditionVariable:\n            source: LIST_MAP\n            baseVariable:\n              listMap: {}\n            operations:\n              - accessDataStructField:\n                  fieldIdentifier:\n                    name: app_page\n              - listContains:\n                  element:\n                    inputValue:\n                      serializedValue: library\n      - listSortOperation:\n          sortKey:\n            source: LIST_MAP\n            baseVariable:\n              listMap: {}\n            operations:\n              - accessDataStructField:\n                  fieldIdentifier:\n                    name: menu_index\n");
        put(&format!("{dir}/id-Container_i1.yaml"), "key: Container_i1\ntype: Container\ncomponentClassKeyRef:\n  key: Container_c1\nparameterValues:\n  parameterPasses:\n    zz1:\n      paramIdentifier:\n        name: mediaID\n        key: zz1\n      variable:\n        source: GENERATOR_VARIABLE\n        baseVariable:\n          generatorVariable: {}\n        operations:\n          - accessDataStructField:\n              fieldIdentifier:\n                name: id\n        nodeKeyRef:\n          key: ListView_l1\n    aa2:\n      paramIdentifier:\n        name: output\n        key: aa2\n      variable:\n        source: FUNCTION_CALL\n        functionCall:\n          values:\n            - variable:\n                source: GENERATOR_VARIABLE\n                baseVariable:\n                  generatorVariable: {}\n                operations:\n                  - accessDataStructField:\n                      fieldIdentifier:\n                        name: output\n                nodeKeyRef:\n                  key: ListView_l1\n          customFunction:\n            name: parseJson\n            key: f1\ndynamicComponentKey:\n  uniqueKey:\n    source: FUNCTION_CALL\n    functionCall:\n      stringInterpolation: {}\n      values:\n        - inputValue:\n            serializedValue: listall\n");
        put(&format!("{dir}/id-Container_w1.yaml"), "key: Container_w1\ntype: Container\nparameterValues:\n  parameterPasses:\n    d1:\n      paramIdentifier:\n        name: dimensions\n        key: d1\n      widgetProperty:\n        dimensions:\n          width:\n            percentOfScreenSizeValue:\n              inputValue: 100\n          height:\n            percentOfScreenSizeValue:\n              inputValue: 100\n    d2:\n      paramIdentifier:\n        name: dimensions\n        key: d2\n      widgetProperty:\n        dimensions:\n          width:\n            percentOfScreenSizeValue:\n              inputValue: 100\n          height:\n            percentOfScreenSizeValue:\n              inputValue: 95\n    a1:\n      paramIdentifier:\n        name: fontSize\n        key: a1\n      inputValue:\n        serializedValue: \"16.0\"\n    n2:\n      paramIdentifier:\n        name: fontSize\n        key: n2\n      inputValue:\n        serializedValue: \"24.0\"\n    c2:\n      paramIdentifier:\n        name: colour\n        key: c2\n      inputValue:\n        color:\n          value: \"4294967295\"\n    r2:\n      paramIdentifier:\n        name: recording\n        key: r2\n      variable:\n        source: LOCAL_STATE\n        baseVariable:\n          localState:\n            fieldIdentifier:\n              name: isRecording\n            stateVariableType: WIDGET_CLASS_STATE\n  customWidgetIdentifier:\n    name: Camera\n    key: w1\n");
        let (project, _) = project_from(&files).unwrap();
        let card = project.components.iter().find(|c| c.name == "Card").unwrap();
        let params: Vec<(&str, bool)> = card.root.inspector.component_parameters.iter().map(|v| (v.name.as_str(), v.required)).collect();
        assert_eq!(params, [("mediaID", true), ("output", false), ("type", true)]);
        // The switch: Is Light Mode, shown when type == 'home' (and in the builder).
        let switch = &card.root;
        assert_eq!(switch.kind, Kind::Switch);
        assert_eq!(switch.props.bindings.get("checked").map(|b| (b.source, b.name.as_str())), Some((Source::Global, "Is Light Mode")));
        let visible = switch.props.bindings.get("visible").unwrap();
        assert_eq!((crate::bindings::describe(visible).as_str(), switch.props.show_in_builder), ("type == 'home'", true));
        assert!(crate::codegen::component_file(&project, card).text.contains("'home'"), "the condition is exported");
        let page = project.pages.iter().find(|p| p.name == "Library").unwrap();
        assert!(page.disable_android_back_button && page.safe_area && !page.hide_keyboard_on_tap);
        assert!(page.nav_style.always_show && page.nav_style.icon_size == Some(26.0));
        let list = &page.root.children[0];
        let value = list.inspector.dynamic.as_ref().and_then(|d| d.value.as_ref()).unwrap();
        assert_eq!(crate::bindings::describe(value), "Sorted appMenu → List Contains Item by Item in List → menu_index");
        let instance = &list.children[0];
        let shown = |name: &str| instance.inspector.component_arguments.get(name).and_then(|i| i.variable.as_deref()).map(crate::bindings::describe);
        assert_eq!((shown("mediaID").as_deref(), shown("output").as_deref()), (Some("menu item → id"), Some("parseJson(a)")));
        let output = instance.inspector.component_arguments["output"].variable.as_deref().unwrap();
        assert_eq!(output.args["textString"].variable.as_deref().map(|b| (b.source, b.name.as_str(), b.page)), Some((Source::DynamicItem, "menu.output", Some(list.id))));
        assert_eq!(instance.inspector.widget_fields.get(crate::widgets::component_ref::UNIQUE_KEY).and_then(|i| i.variable.as_deref()).map(crate::bindings::describe).as_deref(), Some("Text Combination"));
        let camera = &page.root.children[1];
        let args = camera.props.custom_args();
        assert_eq!((args["fontSize"].as_str(), args["colour"].as_str(), camera.props.height), ("24.0", "#FFFFFFFF", 95.0));
        assert_eq!(crate::bindings::bound(&args["recording"]).map(|b| (b.source, b.name)), Some((Source::PageState, "isRecording".to_string())));
    }

    #[test]
    fn an_old_custom_widget_instance_is_named_by_its_widget_only() {
        // WTia2voc…'s Datepicker2: a node typed Container whose custom widget is named (`customWidgetName`), not keyed.
        let mut files = BTreeMap::new();
        let mut put = |path: &str, text: &str| { files.insert(path.to_string(), text.to_string()); };
        put("app-details.yaml", "name: Sample\n");
        put("custom-widgets/id-w1.yaml", "identifier:\n  name: Datepicker2\n  key: w1\nparameters:\n  - identifier:\n      name: colortext\n      key: c1\n    dataType:\n      scalarType: Color\n");
        put("page/id-Scaffold_p1.yaml", "name: Agenda\n");
        put("page/id-Scaffold_p1/page-widget-tree-outline.yaml", "node:\n  key: Scaffold_p1\n  body:\n    key: Column_b1\n    children:\n      - key: Container_w1\n");
        let dir = "page/id-Scaffold_p1/page-widget-tree-outline/node";
        put(&format!("{dir}/id-Scaffold_p1.yaml"), "key: Scaffold_p1\ntype: Scaffold\n");
        put(&format!("{dir}/id-Column_b1.yaml"), "key: Column_b1\ntype: Column\n");
        put(&format!("{dir}/id-Container_w1.yaml"), "key: Container_w1\ntype: Container\ncustomWidgetName: Datepicker2\nparameterValues:\n  customWidgetName: Datepicker2\n  parameterPasses:\n    colortext:\n      paramIdentifier:\n        name: colortext\n      inputValue:\n        color:\n          value: \"4278219775\"\n");
        let (project, _) = project_from(&files).unwrap();
        let page = project.pages.iter().find(|p| p.name == "Agenda").unwrap();
        let widget = &page.root.children[0];
        assert_eq!((widget.kind, widget.props.custom_name().as_str()), (Kind::CustomWidget, "Datepicker2"));
        assert_eq!(widget.props.custom_args()["colortext"].as_str(), "#FF0073FF");
    }

    #[test]
    fn a_wrap_reads_all_its_settings() {
        let mut files = BTreeMap::new();
        let mut put = |path: &str, text: &str| { files.insert(path.to_string(), text.to_string()); };
        put("app-details.yaml", "name: Sample\n");
        put("page/id-Scaffold_p1.yaml", "name: Home\n");
        put("page/id-Scaffold_p1/page-widget-tree-outline.yaml", "node:\n  key: Scaffold_p1\n  body:\n    key: Wrap_w1\n");
        put("page/id-Scaffold_p1/page-widget-tree-outline/node/id-Scaffold_p1.yaml", "key: Scaffold_p1\ntype: Scaffold\n");
        put("page/id-Scaffold_p1/page-widget-tree-outline/node/id-Wrap_w1.yaml", "key: Wrap_w1\ntype: Wrap\nprops:\n  wrap:\n    spacingValue:\n      inputValue: 6\n    runSpacingValue:\n      inputValue: 4\n    childAlignment: wrap_space_between\n    runAlignment: wrap_center\n    crossAxisAlignment: wrap_cross_end\n    direction: FF_AXIS_VERTICAL\n    verticalDirection: FF_VERTICAL_DIRECTION_UP\n    clipBehavior: FF_CLIP_ANTI_ALIAS\n");
        let (project, _) = project_from(&files).unwrap();
        let mut found = None;
        project.pages[0].root.walk(&mut |n| if n.kind == Kind::Wrap { found = Some(n.props.clone()) });
        let p = found.expect("the Wrap");
        let f = p.form();
        assert_eq!((p.spacing(), f.run_spacing, f.wrap_alignment.as_str(), f.run_alignment.as_str(), f.wrap_cross.as_str(), f.wrap_vertical, f.vertical_up, f.clip.as_str()),
            (6.0, 4.0, "Space Between", "Center", "End", true, true, "Anti Alias"));
    }

    #[test]
    fn flutterflow_yaml_reads_with_its_own_defaults() {
        let mut files = BTreeMap::new();
        let mut put = |path: &str, text: &str| { files.insert(path.to_string(), text.to_string()); };
        put("app-details.yaml", "name: Sample\n");
        put("component/id-Container_c1.yaml", "name: Card\nparams:\n  k1:\n    identifier:\n      name: title\n      key: k1\n    dataType:\n      scalarType: String\n");
        put("component/id-Container_c1/component-widget-tree-outline.yaml", "node:\n  key: Container_c1\n  children:\n    - key: Text_t1\n");
        put("component/id-Container_c1/component-widget-tree-outline/node/id-Container_c1.yaml", "key: Container_c1\ntype: Container\nname: Card\nisDummyRoot: true\n");
        put("component/id-Container_c1/component-widget-tree-outline/node/id-Text_t1.yaml",
            "key: Text_t1\ntype: Text\nprops:\n  text:\n    textValue:\n      variable:\n        source: WIDGET_CLASS_PARAMETER\n        baseVariable:\n          widgetClass:\n            paramIdentifier:\n              name: oldTitle\n              key: k1\n");
        put("page/id-Scaffold_p1.yaml", "name: Home\n");
        put("page/id-Scaffold_p1/page-widget-tree-outline.yaml", "node:\n  key: Scaffold_p1\n  appBar:\n    key: AppBar_a1\n  body:\n    key: Column_b1\n    children:\n      - key: Image_i1\n      - key: Icon_f1\n      - key: Icon_g1\n");
        put("page/id-Scaffold_p1/page-widget-tree-outline/node/id-AppBar_a1.yaml", "key: AppBar_a1\ntype: AppBar\nprops:\n  appBar:\n    toolbarHeight:\n      pixelsValue:\n        inputValue: 0\n");
        put("page/id-Scaffold_p1/page-widget-tree-outline/node/id-Column_b1.yaml", "key: Column_b1\ntype: Column\nprops:\n  column:\n    mainAxisAlignment: main_axis_start\n");
        put("page/id-Scaffold_p1/page-widget-tree-outline/node/id-Image_i1.yaml", "key: Image_i1\ntype: Image\nprops:\n  image:\n    dimensions:\n      width:\n        pixelsValue:\n          inputValue: 175\n");
        put("page/id-Scaffold_p1/page-widget-tree-outline/node/id-Icon_f1.yaml", "key: Icon_f1\ntype: Icon\nprops:\n  icon:\n    iconDataValue:\n      inputValue:\n        codePoint: 62000\n        family: FontAwesomeSolid\n        package: font_awesome_flutter\n        packageIcon:\n          fontAwesome: redoAlt\n");
        put("page/id-Scaffold_p1/page-widget-tree-outline/node/id-Icon_g1.yaml", "key: Icon_g1\ntype: Icon\nprops:\n  icon:\n    iconDataValue:\n      inputValue:\n        codePoint: 59393\n        family: MyFlutterApp\n        isCustom: true\n        name: crownn\n");
        let mut body_first = files.clone();
        body_first.insert("page/id-Scaffold_p1/page-widget-tree-outline.yaml".into(), "node:\n  key: Scaffold_p1\n  body:\n    key: Column_b1\n  appBar:\n    key: AppBar_a1\n".into());
        let (project, _) = project_from(&files).unwrap();
        // The Widget Tree lists the bar where the outline writes it: first here, after the body in a page made blank.
        assert!(!project.pages[0].app_bar.as_ref().unwrap().after_body);
        assert!(project_from(&body_first).unwrap().0.pages[0].app_bar.as_ref().unwrap().after_body);
        let card = &project.components[0];
        assert_eq!(card.root.kind, Kind::Text, "the dummy root is gone");
        assert_eq!(card.root.props.bindings.get("text").map(|b| b.name.as_str()), Some("title"), "found by key");
        let page = &project.pages[0];
        let bar = page.app_bar.as_ref().unwrap();
        assert!(bar.title.is_empty());
        assert_eq!(bar.toolbar_height, Some(0.0));
        assert_eq!(page.root.props.cross_axis(), CrossAxis::Center);
        let image = &page.root.children[0].props;
        assert_eq!((image.width_mode, image.width, image.height_mode), (SizeMode::Fixed, 175.0, SizeMode::Auto));
        // A Font Awesome 5 name keeps its code point (62000 = f230), which the 6 font draws.
        assert_eq!(page.root.children[1].props.icon(), "fas:redoAlt:f230");
        assert_eq!(page.root.children[2].props.icon(), "custom:MyFlutterApp:e801:crownn");
    }

    /// VocoStar's languages, the actions on component instances, the API calls and the lists computed from app state or
    /// from a call's response: read, shown and exported (none of it came over before 2026-11-19).
    #[test]
    fn languages_instance_actions_api_calls_and_computed_lists_come_over() {
        let mut files = BTreeMap::new();
        let mut put = |path: &str, text: &str| { files.insert(path.to_string(), text.to_string()); };
        put("app-details.yaml", "name: Sample\n");
        put("languages.yaml", "languages:\n  - language: en\n  - language: fr\n  - language: ko\nprimaryLanguage:\n  language: en\ndisplayLanguage:\n  language: en\n");
        put("languages/translation/id-t1.yaml", "translationIdentifier:\n  key: t1\ntranslations:\n  - language:\n      language: en\n    text: Hello\n  - language:\n      language: fr\n    text: Bonjour\n  - language:\n      language: ko\n    text: 안녕하세요\n");
        put("data-structs/id-d1.yaml", "identifier:\n  name: board\n  key: d1\nfields:\n  - identifier:\n      name: title\n    dataType:\n      scalarType: String\n  - identifier:\n      name: space\n    dataType:\n      scalarType: String\n  - identifier:\n      name: index\n    dataType:\n      scalarType: Integer\n");
        put("app-state.yaml", "fields:\n  - parameter:\n      identifier:\n        name: boards\n        key: s1\n      dataType:\n        listType:\n          scalarType: DataStruct\n        subType:\n          dataStructIdentifier:\n            name: board\n");
        put("api-group/id-g1.yaml", "identifier:\n  name: Gateway\n  key: g1\nbaseUrl: https://api.example.com\nsharedSettings: {}\n");
        put("api-group/id-g1/api-group-endpoint/id-e1.yaml", "identifier:\n  name: get Items\n  key: e1\nurl: /items\ncallType: POST\nvariables:\n  - identifier:\n      name: BearerAuth\n    type: String\n    testValue: secret\n  - identifier:\n      name: kind\n    type: String\nheaders:\n  - \"Authorization: Bearer [BearerAuth]\"\nbodyType: JSON\nbody: \"{\\\"kind\\\": \\\"<kind>\\\"}\"\nparameters:\n  - identifier:\n      name: k\n    variableIdentifier:\n      name: kind\ngroupIdentifier:\n  key: g1\njsonPathDefinitions:\n  - identifier:\n      name: results\n    jsonPath:\n      jsonPath: $.results\n");
        put("component/id-Container_c1.yaml", "name: Card\nparams:\n  k1:\n    identifier:\n      name: title\n      key: k1\n    dataType:\n      scalarType: String\n");
        put("component/id-Container_c1/component-widget-tree-outline.yaml", "node:\n  key: Container_c1\n  children:\n    - key: Text_t1\n");
        put("component/id-Container_c1/component-widget-tree-outline/node/id-Container_c1.yaml", "key: Container_c1\ntype: Container\nname: Card\nisDummyRoot: true\n");
        put("component/id-Container_c1/component-widget-tree-outline/node/id-Text_t1.yaml",
            "key: Text_t1\ntype: Text\nprops:\n  text:\n    textValue:\n      variable:\n        source: WIDGET_CLASS_PARAMETER\n        baseVariable:\n          widgetClass:\n            paramIdentifier:\n              name: title\n              key: k1\n");
        put("page/id-Scaffold_p1.yaml", "name: Home\n");
        put("page/id-Scaffold_p1/page-widget-tree-outline.yaml", "node:\n  key: Scaffold_p1\n  body:\n    key: Column_b1\n    children:\n      - key: Container_i1\n      - key: ListView_l1\n        children:\n          - key: Text_t2\n      - key: Container_q1\n        children:\n          - key: ListView_l2\n            children:\n              - key: Text_t3\n");
        let dir = "page/id-Scaffold_p1/page-widget-tree-outline/node";
        put(&format!("{dir}/id-Scaffold_p1.yaml"), "key: Scaffold_p1\ntype: Scaffold\n");
        put(&format!("{dir}/id-Column_b1.yaml"), "key: Column_b1\ntype: Column\n");
        put(&format!("{dir}/id-Container_i1.yaml"), "key: Container_i1\ntype: Container\nname: French\ncomponentClassKeyRef:\n  key: Container_c1\nparameterValues:\n  parameterPasses:\n    k1:\n      paramIdentifier:\n        name: title\n        key: k1\n      inputValue:\n        translatableText:\n          translationIdentifier:\n            key: t1\n          textValue:\n            inputValue: Hello\n");
        put(&format!("{dir}/id-Container_i1/trigger_actions/id-ON_TAP.yaml"), "rootAction:\n  key: r1\n  action:\n    key: a1\ntrigger:\n  triggerType: ON_TAP\n");
        put(&format!("{dir}/id-Container_i1/trigger_actions/id-ON_TAP/action/id-a1.yaml"), "setAppLanguage:\n  language:\n    language: ko\nkey: a1\n");
        let field = |name: &str| format!("            operations:\n              - accessDataStructField:\n                  fieldIdentifier:\n                    name: {name}\n");
        put(&format!("{dir}/id-ListView_l1.yaml"), &format!("key: ListView_l1\ntype: ListView\ngeneratorVariable:\n  identifier:\n    name: boardItem\n  variable:\n    source: LOCAL_STATE\n    baseVariable:\n      localState:\n        fieldIdentifier:\n          name: boards\n          key: s1\n        stateVariableType: APP_STATE\n    operations:\n      - listWhereOperation:\n          conditionVariable:\n            source: FUNCTION_CALL\n            functionCall:\n              values:\n                - variable:\n                    source: LIST_MAP\n                    baseVariable:\n                      listMap: {{}}\n                    operations:\n                      - accessDataStructField:\n                          fieldIdentifier:\n                            name: space\n                - inputValue:\n                    serializedValue: onboarding\n              condition:\n                relation: EQUAL_TO\n      - listSortOperation:\n          sortKey:\n            source: LIST_MAP\n            baseVariable:\n              listMap: {{}}\n{}", field("index")));
        put(&format!("{dir}/id-Text_t2.yaml"), "key: Text_t2\ntype: Text\nprops:\n  text:\n    textValue:\n      variable:\n        source: GENERATOR_VARIABLE\n        nodeKeyRef:\n          key: ListView_l1\n        operations:\n          - accessDataStructField:\n              fieldIdentifier:\n                name: title\n");
        put(&format!("{dir}/id-Container_q1.yaml"), "key: Container_q1\ntype: Container\ndatabaseRequest:\n  apiCall:\n    endpointIdentifier:\n      name: get Items\n      key: e1\n    variables:\n      - variableIdentifier:\n          name: kind\n        inputValue:\n          serializedValue: clone\n");
        put(&format!("{dir}/id-ListView_l2.yaml"), "key: ListView_l2\ntype: ListView\ngeneratorVariable:\n  identifier:\n    name: clone\n  variable:\n    source: API_CALL\n    baseVariable:\n      apiCall: {}\n    operations:\n      - apiResponseField:\n          responseField: DATA_STRUCT\n    nodeKeyRef:\n      key: Container_q1\n");
        put(&format!("{dir}/id-Text_t3.yaml"), "key: Text_t3\ntype: Text\nprops:\n  text:\n    textValue:\n      variable:\n        source: GENERATOR_VARIABLE\n        nodeKeyRef:\n          key: ListView_l2\n        operations:\n          - accessDataStructField:\n              fieldIdentifier:\n                name: name\n");
        let (project, report) = project_from(&files).unwrap();
        // Languages: the list (primary first), the primary one, the translations keyed by the primary text.
        assert_eq!(crate::localization::codes(&project), vec!["en", "fr", "ko"]);
        let hello = crate::localization::sources(&project).into_iter().find(|s| s.text == "Hello").expect("the text passed to the card is translatable");
        assert_eq!(crate::localization::translation(&project, &hello, "fr"), "Bonjour");
        assert_eq!(crate::localization::translation(&project, &hello, "ko"), "안녕하세요");
        // The instance's action.
        let page = &project.pages[0];
        let card = &page.root.children[0];
        assert_eq!(card.kind, Kind::ComponentRef);
        let Some(Action::Do(call)) = card.flows.first().and_then(|f| f.actions.first()) else { panic!("{:?}", card.flows) };
        assert_eq!((call.kind.as_str(), call.get("language")), ("set_app_language", "ko"));
        // The API call, without its test value; the body's « <kind> » as « [kind] ».
        let api = &project.api_calls[0];
        assert_eq!((api.name.as_str(), api.group.as_str(), api.method.as_str(), api.url.as_str()), ("get Items", "Gateway", "POST", "/items"));
        assert_eq!(project.api_groups[0].base_url, "https://api.example.com");
        assert_eq!((api.headers[0].key.as_str(), api.headers[0].value.as_str()), ("Authorization", "Bearer [BearerAuth]"));
        assert_eq!((api.query[0].key.as_str(), api.query[0].value.as_str()), ("k", "[kind]"));
        assert_eq!(api.body, "{\"kind\": \"[kind]\"}");
        assert!(api.variables.iter().all(|v| v.test.is_empty()));
        assert_eq!((api.json_paths[0].key.as_str(), api.json_paths[0].value.as_str()), ("results", "$.results"));
        // The list filtered and sorted from app state: a code expression, its item's field on the text.
        let list = &page.root.children[1];
        let dynamic = list.inspector.dynamic.as_ref().expect("generated");
        let value = dynamic.value.as_ref().unwrap();
        assert_eq!((value.source, value.name.as_str()), (Source::CustomExpression, crate::variable_sources::CODE));
        assert_eq!(value.args["expression"].value, "v_boards.where(e => (e.space == 'onboarding')).sortBy(e => e.index)");
        let title = &list.children[0].props.bindings["text"];
        assert_eq!((title.source, title.name.as_str(), title.page), (Source::DynamicItem, "boardItem.title", Some(list.id)));
        let mut rt = crate::render::Runtime::default();
        rt.app_state.insert("boards".into(), r#"[{"title":"B","space":"onboarding","index":2},{"title":"X","space":"home","index":0},{"title":"A","space":"onboarding","index":1}]"#.into());
        let items = crate::inspector::list_values(dynamic, &project, &rt).unwrap();
        assert_eq!(items.iter().map(|i| i["title"].as_str().unwrap()).collect::<Vec<_>>(), ["A", "B"]);
        // The list of the call's response: the query of the Container around it.
        let query = &page.root.children[2];
        let backend = query.inspector.backend.as_ref().expect("the API query");
        assert_eq!((backend.kind, backend.source.as_str()), (crate::inspector::QueryKind::Api, "get Items"));
        assert_eq!(backend.arguments["kind"].value, "clone");
        let clones = &query.children[0];
        let from = clones.inspector.dynamic.as_ref().and_then(|d| d.value.as_ref()).unwrap();
        assert_eq!((from.source, from.name.clone(), from.page), (Source::BackendQuery, format!("query{}", query.id), Some(query.id)));
        assert_eq!(clones.children[0].props.bindings["text"].name, "clone.name");
        assert_eq!(report.actions, 1);
        // Exported: the list from the expression, the item's field, the translated text passed to the card, the language.
        let code = crate::codegen::page_file(&project, page).text;
        for part in ["List<Widget>.generate(", "boardItem['title']", "AppLocalizations.of(context)!.", "setAppLanguage(context, 'ko')", ".where((e) =>"] {
            assert!(code.contains(part), "{part}\n{code}");
        }
    }

    /// A menu with values and labels (VocoStar UserRecordText's languages: « fr » shown as « French », translated): both
    /// come over, its labels translated with the project; it was empty.
    #[test]
    fn a_drop_down_keeps_its_values_and_translated_labels() {
        let mut files = BTreeMap::new();
        let mut put = |path: &str, text: &str| { files.insert(path.to_string(), text.to_string()); };
        put("app-details.yaml", "name: Sample\n");
        put("languages.yaml", "languages:\n  - language: en\n  - language: fr\nprimaryLanguage:\n  language: en\n");
        put("languages/translation/id-t1.yaml", "translations:\n  - language:\n      language: en\n    text: French\n  - language:\n      language: fr\n    text: Français\n");
        put("page/id-Scaffold_p1.yaml", "name: Home\n");
        put("page/id-Scaffold_p1/page-widget-tree-outline.yaml", "node:\n  key: Scaffold_p1\n  body:\n    key: DropDown_d1\n");
        let dir = "page/id-Scaffold_p1/page-widget-tree-outline/node";
        put(&format!("{dir}/id-Scaffold_p1.yaml"), "key: Scaffold_p1\ntype: Scaffold\n");
        put(&format!("{dir}/id-DropDown_d1.yaml"), "key: DropDown_d1\ntype: DropDown\nprops:\n  dropDown:\n    optionsHasKeyValues: true\n    searchHintText:\n      textValue:\n        inputValue: Find...\n    optionsLabels:\n      values:\n        - translatableText:\n            textValue:\n              inputValue: English\n        - translatableText:\n            textValue:\n              inputValue: French\n    optionsValues:\n      values:\n        - serializedValue: en\n        - serializedValue: fr\n");
        let (project, _) = project_from(&files).unwrap();
        let menu = &project.pages[0].root;
        assert_eq!(menu.kind, Kind::DropDown);
        assert_eq!(menu.props.options(), &vec!["en".to_string(), "fr".into()]);
        assert_eq!((menu.props.spec["option_labels"].as_str(), menu.props.spec["option_label_list"].as_str(), menu.props.spec["search_hint"].as_str()), ("true", "English\nFrench", "Find..."));
        let code = crate::codegen::page_file(&project, &project.pages[0]).text;
        assert!(code.contains("options: ['en', 'fr'],") && code.contains("optionLabels: [AppLocalizations.of(context)!."), "{code}");
        let french = crate::localization::sources(&project).into_iter().find(|s| s.text == "French").unwrap();
        assert_eq!(crate::localization::translation(&project, &french, "fr"), "Français");
    }

    /// « expandedType: FLEXIBLE » is Flexible(flex: 1): the flag alone left flex 0 (VocoStar onboard01's bottom Column).
    #[test]
    fn a_flexible_widget_gets_its_flex() {
        let mut p = WidgetProps::default();
        let v: Value = serde_json::from_str(r#"{"expanded": {"expandedType": "FLEXIBLE"}}"#).unwrap();
        let files = BTreeMap::new();
        let mut reader = Reader { files: &files, components: HashMap::new(), parameters: HashMap::new(), parameter_keys: HashMap::new(), kinds: kinds(), style_colours: HashMap::new(),
            assets: HashMap::new(), fetched: HashMap::new(), page_ids: HashMap::new(), state_keys: HashMap::new(), app_state_names: Default::default(), class_state_names: Default::default(), class_state_keys: HashMap::new(), state_types: HashMap::new(), widget_keys: HashMap::new(), report: Report::default(),
            data_keys: Default::default(), queries: 0, cached: HashMap::new(), used: Default::default() };
        reader.common(&mut p, &v);
        assert_eq!((p.flex, p.flexible), (1, true));
    }

    #[test]
    fn words_and_colours_read_like_the_original() {
        assert_eq!(words("PRIMARY_TEXT"), "Primary Text");
        assert_eq!(words("ACCENT_1"), "Accent 1");
        assert_eq!(camel_words("secondaryBackground"), "Secondary Background");
        assert_eq!(camel_words("accent1"), "Accent 1");
        assert_eq!(argb("4294967295"), Some([255, 255, 255, 255]));
        let v: Value = serde_json::json!({"c": {"inputValue": {"themeColor": "SECONDARY_TEXT"}}, "d": {"inputValue": {"value": "4278190335"}}});
        assert_eq!(colour(&v, "c"), Some(ColorRef::theme("Secondary Text")));
        assert_eq!(colour(&v, "d"), Some(ColorRef::Custom([0, 0, 255, 255])));
    }

    /// A Lottie's size comes over in the Width / Height rows the export reads (∞ and % kept), not only in the common
    /// size, which a Lottie doesn't export.
    #[test]
    fn a_lottie_size_comes_over_in_its_rows() {
        let mut files = BTreeMap::new();
        let mut put = |path: &str, text: &str| { files.insert(path.to_string(), text.to_string()); };
        put("app-details.yaml", "name: Sample\n");
        put("page/id-Scaffold_p1.yaml", "name: Home\n");
        put("page/id-Scaffold_p1/page-widget-tree-outline.yaml", "node:\n  key: Scaffold_p1\n  body:\n    key: Column_b1\n    children:\n      - key: LottieAnimation_a1\n      - key: LottieAnimation_a2\n");
        let dir = "page/id-Scaffold_p1/page-widget-tree-outline/node";
        put(&format!("{dir}/id-Scaffold_p1.yaml"), "key: Scaffold_p1\ntype: Scaffold\n");
        put(&format!("{dir}/id-LottieAnimation_a1.yaml"), "key: LottieAnimation_a1\ntype: LottieAnimation\nprops:\n  lottieAnimation:\n    dimensions:\n      width:\n        pixelsValue:\n          inputValue: 120\n      height:\n        percentOfScreenSizeValue:\n          inputValue: 30\n");
        put(&format!("{dir}/id-LottieAnimation_a2.yaml"), "key: LottieAnimation_a2\ntype: LottieAnimation\nprops:\n  lottieAnimation:\n    dimensions:\n      width:\n        pixelsValue:\n          inputValue: Infinity\n");
        let (project, _) = project_from(&files).unwrap();
        let home = project.pages.iter().find(|p| p.name == "Home").unwrap();
        let code = crate::codegen::page_file(&project, home).text;
        assert!(code.contains("width: 120.0, height: MediaQuery.sizeOf(context).height * 0.30,"), "{code}");
        assert!(code.contains("width: double.infinity, height: 200.0,"), "{code}");
    }
}
