//! Developer Menu › "Download Project YAMLs" (round14/download-yamls.png: the original saves
//! `<project id>_yamls.zip` in Downloads and says "YAMLs downloaded!"). The archive follows the
//! original's layout (its 458 files for "My App"): folders.yaml, app-details.yaml, app-state.yaml,
//! app-constants.yaml, data-structs/id-<key>.yaml, the theme and settings files, custom code
//! (custom-actions/id-<key>.yaml with action-code.dart…), page/id-Scaffold_<key>.yaml with page/id-Scaffold_<key>/
//! page-widget-tree-outline.yaml and one node/id-<Type>_<key>.yaml per widget with its trigger_actions, the same for
//! components (whose tree is component-widget-tree-outline.yaml).
//!
//! Since 18/11 it holds the whole project (it held names, keys, the tree, data types, a few props of eight widget
//! types and a few settings): every setting of every widget, page and component, every action, the theme, state,
//! constants, data, enums, custom code, API calls, settings… in the original's shapes where they are known (the fields
//! `ff_import` reads, checked on a real archive) and its conventions elsewhere (see « the complete archive » below).
//! `project_yaml_read` reads it back to the same project; "Project YAMLs" (crate::editor::data::yaml_edit) applies any edited file.

use crate::core::model::{Component, Node, Project, VarType, Variable};
use crate::core::project_setting as setting;
use std::fmt::Write as _;

/// 36⁸: the keys' space (8 characters of 0-9a-z).
const KEY_SPACE: u64 = 2_821_109_907_456;
/// `key`'s permutation of the space: id × MULT + ADD (mod KEY_SPACE), MULT prime to 36, INV its inverse.
const KEY_MULT: u128 = 679_535_556_991;
const KEY_ADD: u128 = 1_540_483_477;
const KEY_INV: u128 = 2_258_851_726_975;
const DIGITS: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";

/// An 8-character key like the original's ("cix4ym67"), stable for an id, and the id back from it (`id_of_key`) for
/// the ids of a project (below 36⁸): a permutation of the keys' space, so the archive reads back with its ids.
pub(crate) fn key(id: u64) -> String {
    let mut v = if id < KEY_SPACE { ((id as u128 * KEY_MULT + KEY_ADD) % KEY_SPACE as u128) as u64 } else { id.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5bd1_e995 };
    (0..8).map(|_| { let c = DIGITS[(v % 36) as usize] as char; v /= 36; c }).collect()
}

/// The id a `key` was made from (None for a key that isn't one of `key`'s: FlutterFlow's own, or a hash).
pub(crate) fn id_of_key(k: &str) -> Option<u64> {
    if k.len() != 8 { return None; }
    let mut v: u128 = 0;
    for c in k.bytes().rev() { v = v * 36 + DIGITS.iter().position(|d| *d == c)? as u128; }
    let id = ((v + KEY_SPACE as u128 - KEY_ADD % KEY_SPACE as u128) % KEY_SPACE as u128 * KEY_INV % KEY_SPACE as u128) as u64;
    (key(id) == k).then_some(id)
}

/// A YAML scalar for a string that reads back as the same string: plain when it can't be read as anything else.
pub(crate) fn yaml_string(s: &str) -> String {
    let plain = !s.is_empty() && s.trim() == s
        && s.chars().next().is_some_and(|c| c.is_alphabetic() || c == '_' || c == '/')
        && s.chars().all(|c| c.is_alphanumeric() || " _./-()".contains(c))
        && !matches!(s.to_lowercase().as_str(), "true" | "false" | "null" | "yes" | "no" | "on" | "off" | "y" | "n" | "nan" | "inf" | "infinity");
    if plain { return s.to_string(); }
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 || c == '\u{7f}' => { let _ = write!(out, "\\x{:02x}", c as u32); }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A JSON value inline in YAML, when it is a scalar or empty.
fn yaml_inline(v: &serde_json::Value) -> Option<String> {
    use serde_json::Value;
    Some(match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => yaml_string(s),
        Value::Array(a) if a.is_empty() => "[]".into(),
        Value::Object(o) if o.is_empty() => "{}".into(),
        _ => return None,
    })
}

/// A JSON map or list as YAML block lines at `indent`.
fn yaml_block(out: &mut String, indent: usize, v: &serde_json::Value) {
    use serde_json::Value;
    let pad = "  ".repeat(indent);
    match v {
        Value::Object(o) => for (k, x) in o {
            match yaml_inline(x) {
                Some(inline) => { let _ = writeln!(out, "{pad}{}: {inline}", yaml_string(k)); }
                None => { let _ = writeln!(out, "{pad}{}:", yaml_string(k)); yaml_block(out, indent + 1, x); }
            }
        },
        Value::Array(a) => for x in a {
            match yaml_inline(x) {
                Some(inline) => { let _ = writeln!(out, "{pad}- {inline}"); }
                None => {
                    let mut inner = String::new();
                    yaml_block(&mut inner, indent + 1, x);
                    // The item's first line starts after "- ".
                    out.push_str(&pad);
                    out.push_str("- ");
                    out.push_str(&inner[pad.len() + 2..]);
                }
            }
        },
        other => { let _ = writeln!(out, "{pad}{}", yaml_inline(other).unwrap_or_default()); }
    }
}

/// A YAML document of a JSON value (a map or a list).
pub(crate) fn yaml_doc(v: &serde_json::Value) -> String {
    let mut out = String::new();
    match yaml_inline(v) {
        Some(inline) => { out.push_str(&inline); out.push('\n'); }
        None => yaml_block(&mut out, 0, v),
    }
    out
}

pub(crate) fn name_key(name: &str) -> String {
    key(name.bytes().fold(1469598103934665603u64, |h, b| (h ^ b as u64).wrapping_mul(1099511628211)))
}

fn quote(s: &str) -> String {
    if s.is_empty() || s.chars().any(|c| ":#{}[],&*?|<>=!%@`'\"\n".contains(c)) || s.trim() != s || s.parse::<f64>().is_ok() || matches!(s, "true" | "false" | "null") {
        format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n"))
    } else { s.to_string() }
}

pub(crate) fn scalar(ty: VarType) -> &'static str {
    match ty {
        VarType::String => "String", VarType::Integer => "Integer", VarType::Double => "Double", VarType::Boolean => "Boolean",
        VarType::Color => "Color", VarType::DateTime => "DateTime", VarType::ImagePath => "ImagePath", VarType::DataType => "DataStruct",
        VarType::Enum => "Enum", VarType::ChildWidget => "Widget", VarType::CustomClass => "CustomClass", VarType::Action => "Action", VarType::LatLng => "LatLng",
        VarType::VideoPath => "VideoPath", VarType::AudioPath => "AudioPath", VarType::DocumentReference => "DocumentReference",
        VarType::Document => "Document", VarType::Json => "JSON", VarType::TimestampRange => "TimestampRange", VarType::GooglePlace => "FFPlace",
        VarType::SqliteRow => "SqliteRow", VarType::UploadedFile => "FFUploadedFile", VarType::CustomEnum => "CustomEnum", VarType::BuiltInEnum => "BuiltInEnum",
    }
}

pub(crate) fn style_name(style: &str) -> String {
    style.trim().to_uppercase().replace(' ', "_")
}

pub(crate) fn type_name(n: &Node) -> String {
    // A component instance is written as its component's root (a Container) pointing at it.
    if n.kind == crate::core::model::Kind::ComponentRef { return "Container".into(); }
    kind_name(n.kind)
}

/// A widget kind's name in the archive: the model's (Text, TextField, PageView…).
pub(crate) fn kind_name(kind: crate::core::model::Kind) -> String {
    serde_json::to_value(kind).ok().and_then(|v| v.as_str().map(str::to_string)).unwrap_or_else(|| kind.label().replace(' ', ""))
}

fn outline(out: &mut String, n: &Node, indent: usize) {
    let pad = "  ".repeat(indent);
    let _ = writeln!(out, "{pad}- key: {}_{}", type_name(n), key(n.id));
    if !n.children.is_empty() {
        let _ = writeln!(out, "{pad}  children:");
        for c in &n.children { outline(out, c, indent + 2); }
    }
}

/// A colour as the YAML writes it: a theme role or an ARGB value.
fn color_yaml(out: &mut String, indent: &str, field: &str, c: &crate::core::model::ColorRef) {
    match c {
        crate::core::model::ColorRef::Theme(name) => { let _ = write!(out, "{indent}{field}:\n{indent}  inputValue:\n{indent}    themeColor: {}\n", style_name(name)); }
        crate::core::model::ColorRef::Custom(v) => { let _ = write!(out, "{indent}{field}:\n{indent}  inputValue:\n{indent}    value: \"{}\"\n", argb(*v)); }
        crate::core::model::ColorRef::None => {}
    }
}

fn number(v: f32) -> String {
    if v.is_infinite() { "Infinity".into() } else if v.fract() == 0.0 { format!("{}", v as i64) } else { format!("{v}") }
}

fn radius_yaml(out: &mut String, indent: &str, r: f32) {
    if r > 0.0 { let _ = write!(out, "{indent}borderRadius:\n{indent}  type: FF_BORDER_RADIUS_ALL\n{indent}  allValue:\n{indent}    inputValue: {}\n", number(r)); }
}

fn dimensions_yaml(out: &mut String, indent: &str, p: &crate::core::model::WidgetProps) {
    use crate::core::model::SizeMode;
    let side = |mode: SizeMode, v: f32| match mode { SizeMode::Fixed => Some(v), SizeMode::Fill => Some(f32::INFINITY), SizeMode::Auto => None };
    let (w, h) = (side(p.width_mode, p.width), side(p.height_mode, p.height));
    if w.is_none() && h.is_none() { return; }
    let _ = writeln!(out, "{indent}dimensions:");
    for (name, v) in [("width", w), ("height", h)] {
        if let Some(v) = v { let _ = write!(out, "{indent}  {name}:\n{indent}    pixelsValue:\n{indent}      inputValue: {}\n", number(v)); }
    }
}

fn padding_yaml(out: &mut String, p: &[f32; 4]) {
    if p.iter().all(|v| *v == p[0]) {
        if p[0] > 0.0 { let _ = write!(out, "  padding:\n    type: FF_PADDING_ALL\n    allValue:\n      inputValue: {}\n", number(p[0])); }
        return;
    }
    // Uneven: FF_PADDING_ONLY with each side (start, top, end, bottom).
    out.push_str("  padding:\n    type: FF_PADDING_ONLY\n");
    for (name, v) in ["leftValue", "topValue", "rightValue", "bottomValue"].iter().zip(p) {
        if *v != 0.0 { let _ = write!(out, "    {name}:\n      inputValue: {}\n", number(*v)); }
    }
}

/// `expanded:` for a widget that fills its Row or Column.
fn expanded_yaml(out: &mut String, p: &crate::core::model::WidgetProps) {
    if p.flex > 0 { let _ = write!(out, "  expanded:\n    expandedType: {}\n", if p.flexible { "FLEXIBLE" } else { "EXPANDED" }); }
}

fn axis_names(p: &crate::core::model::WidgetProps) -> (&'static str, &'static str) {
    use crate::core::model::{CrossAxis, MainAxis};
    let main = match p.main_axis() { MainAxis::Start => "main_axis_start", MainAxis::Center => "main_axis_center", MainAxis::End => "main_axis_end",
        MainAxis::SpaceBetween => "main_axis_space_between", MainAxis::SpaceAround => "main_axis_space_around", MainAxis::SpaceEvenly => "main_axis_space_evenly" };
    let cross = match p.cross_axis() { CrossAxis::Start => "cross_axis_start", CrossAxis::Center => "cross_axis_center", CrossAxis::End => "cross_axis_end", CrossAxis::Stretch => "cross_axis_stretch" };
    (main, cross)
}

/// The original's `props:` block for the widgets it's mapped for.
fn props_yaml(n: &Node) -> String {
    use crate::core::model::Kind;
    let p = &n.props;
    let mut out = String::new();
    match n.kind {
        Kind::Text => {
            let _ = write!(out, "props:\n  text:\n    themeStyle: {}\n    textValue:\n      inputValue: {}\n", style_name(p.style()), quote(p.text()));
            // The Text's own colour, size and weight over its theme style.
            color_yaml(&mut out, "    ", "colorValue", p.color());
            if p.bold() { out.push_str("    fontWeightValue:\n      inputValue: w600\n"); }
        }
        Kind::Container => {
            out.push_str("props:\n  container:\n");
            let mut decoration = String::new();
            radius_yaml(&mut decoration, "      ", p.radius());
            color_yaml(&mut decoration, "      ", "colorValue", p.fill());
            // A colour without a width is written alone (FlutterFlow's 1 px `Border.all(color: …)`).
            if *p.border_color() != crate::core::model::ColorRef::None {
                decoration.push_str("      border:\n");
                color_yaml(&mut decoration, "        ", "colorValue", p.border_color());
                if p.border_width() > 0.0 { let _ = write!(decoration, "        widthValue:\n          inputValue: {}\n", number(p.border_width())); }
            }
            if !decoration.is_empty() { out.push_str("    boxDecoration:\n"); out.push_str(&decoration); }
            dimensions_yaml(&mut out, "    ", p);
            let _ = writeln!(out, "    clipContent: {}", p.container().clip);
            padding_yaml(&mut out, &p.padding);
        }
        Kind::Button => {
            let _ = write!(out, "props:\n  button:\n    text:\n      textValue:\n        inputValue: {}\n", quote(p.text()));
            color_yaml(&mut out, "      ", "colorValue", p.color());
            radius_yaml(&mut out, "    ", p.radius());
            dimensions_yaml(&mut out, "    ", p);
            color_yaml(&mut out, "    ", "fillColorValue", p.fill());
            if !p.icon().is_empty() {
                let _ = write!(out, "    iconValue:\n      inputValue:\n        sizeValue:\n          inputValue: {}\n        iconDataValue:\n          inputValue:\n            family: MaterialIcons\n            name: {}\n", number(p.icon_size()), p.icon());
            }
        }
        Kind::Image => {
            let fit = format!("FF_BOX_FIT_{}", format!("{:?}", p.image_fit()).chars().fold(String::new(), |mut s, c| { if c.is_uppercase() && !s.is_empty() { s.push('_'); } s.extend(c.to_uppercase()); s }));
            let source = if p.image_path().starts_with("http") { "FF_IMAGE_TYPE_NETWORK" } else { "FF_IMAGE_TYPE_ASSET" };
            let _ = write!(out, "props:\n  image:\n    type: {source}\n    fit: {fit}\n");
            dimensions_yaml(&mut out, "    ", p);
            radius_yaml(&mut out, "    ", p.radius());
            if !p.image_path().is_empty() { let _ = write!(out, "    pathValue:\n      inputValue: {}\n", quote(p.image_path())); }
        }
        Kind::Column | Kind::Row => {
            let (main, cross) = axis_names(p);
            let _ = write!(out, "props:\n  {}:\n    scrollable: {}\n", if n.kind == Kind::Row { "row" } else { "column" }, p.scroll().scrollable);
            let _ = write!(out, "    mainAxisAlignmentValue:\n      inputValue: {main}\n    crossAxisAlignmentValue:\n      inputValue: {cross}\n");
            padding_yaml(&mut out, &p.padding);
        }
        Kind::Icon => {
            out.push_str("props:\n  icon:\n");
            color_yaml(&mut out, "    ", "colorValue", p.color());
            let _ = write!(out, "    iconDataValue:\n      inputValue:\n        family: MaterialIcons\n        name: {}\n", p.icon());
        }
        Kind::TextField => {
            let border = match p.text_field().border_type.as_str() { "Underline" => "underline", "None" => "none", _ => "outline" };
            let _ = write!(out, "props:\n  textField:\n    inputDecoration:\n      inputBorderType: {border}\n");
            if !p.label().is_empty() { let _ = write!(out, "      labelText:\n        textValue:\n          inputValue: {}\n", quote(p.label())); }
            if !p.hint().is_empty() { let _ = write!(out, "      hintText:\n        textValue:\n          inputValue: {}\n", quote(p.hint())); }
            let _ = write!(out, "      filledValue:\n        inputValue: {}\n", !p.text_field().not_filled);
        }
        Kind::ListView => {
            let axis = if crate::core::model::lays_out_horizontally(n) { "FF_AXIS_HORIZONTAL" } else { "FF_AXIS_VERTICAL" };
            let _ = write!(out, "props:\n  listView:\n    axis: {axis}\n");
            let shrink = p.height_mode == crate::core::model::SizeMode::Auto && p.flex == 0;
            let _ = write!(out, "    shrinkWrapValue:\n      inputValue: {shrink}\n    scrollPhysics: FF_SCROLL_PHYSICS_DEFAULT\n");
        }
        Kind::ChoiceChips => {
            out.push_str("props:\n  choiceChips:\n    options:\n");
            for option in p.options() { let _ = write!(out, "      - label:\n          textValue:\n            inputValue: {}\n", quote(option)); }
        }
        Kind::Tab => { let _ = write!(out, "props:\n  tab:\n    text:\n      textValue:\n        inputValue: {}\n", quote(p.text())); }
        _ => {}
    }
    if !out.is_empty() || p.flex > 0 {
        if out.is_empty() { out.push_str("props:\n"); }
        expanded_yaml(&mut out, p);
    }
    out
}

fn known_node_file(n: &Node) -> String {
    let mut out = format!("key: {}_{}\ntype: {}\n", type_name(n), key(n.id), type_name(n));
    out.push_str(&props_yaml(n));
    let _ = writeln!(out, "name: {}", quote(&n.display_name()));
    if n.kind == crate::core::model::Kind::ComponentRef {
        let _ = write!(out, "componentClassKeyRef:\n  key: Container_{}\n", key(n.props.component()));
    }
    out
}

/// "Primary Text" → primaryText, "Accent 1" → accent1 (color-scheme.yaml's keys).
fn camel_key(name: &str) -> String {
    let mut out = String::new();
    for (i, word) in name.split_whitespace().enumerate() {
        let mut chars = word.chars();
        if let Some(first) = chars.next() {
            if i == 0 { out.extend(first.to_lowercase()); } else { out.extend(first.to_uppercase()); }
            out.push_str(&chars.as_str().to_lowercase());
        }
    }
    out
}

/// A colour as the YAML's ARGB number ("4283120111").
pub(crate) fn argb(c: [u8; 4]) -> String {
    (((c[3] as u32) << 24) | ((c[0] as u32) << 16) | ((c[1] as u32) << 8) | c[2] as u32).to_string()
}

/// A setting's colour: a theme colour by role (`themeColor: PRIMARY_TEXT`) or a value.
fn color_lines(out: &mut String, indent: &str, field: &str, project: &Project, key: &setting::Key) {
    let value = key.get(project);
    let value = value.trim();
    if value.is_empty() { return; }
    if project.theme.colors.iter().any(|c| c.name == value) {
        let _ = write!(out, "{indent}{field}:\n{indent}  themeColor: {}\n", style_name(value));
    } else if let Some(hex) = value.strip_prefix('#') {
        let digits = u32::from_str_radix(hex, 16).ok();
        let rgba = match (hex.len(), digits) {
            (6, Some(v)) => Some([(v >> 16) as u8, (v >> 8) as u8, v as u8, 255]),
            (8, Some(v)) => Some([(v >> 24) as u8, (v >> 16) as u8, (v >> 8) as u8, v as u8]),
            _ => None,
        };
        if let Some(c) = rgba { let _ = write!(out, "{indent}{field}:\n{indent}  value: \"{}\"\n", argb(c)); }
    }
}

fn theme_files(files: &mut Vec<(String, String)>, project: &Project) {
    let theme = &project.theme;
    let mut scheme = String::new();
    for c in &theme.colors {
        let _ = write!(scheme, "{}:\n  value: \"{}\"\n  darkModeColor:\n    value: \"{}\"\n", camel_key(&c.name), argb(c.light), argb(c.dark));
    }
    let _ = write!(scheme, "darkModeEnabled: {}\ndisplayDarkMode: false\n", theme.dark_mode_supported);
    files.push(("theme/color-scheme.yaml".into(), scheme));
    let mut typography = format!("defaultTypography:\n  primaryFontFamily: {}\n  secondaryFontFamily: {}\n", quote(&theme.heading_font), quote(&theme.body_font));
    for s in &theme.styles {
        let family = if s.heading_font { &theme.heading_font } else { &theme.body_font };
        let _ = write!(typography, "  {}:\n    fontFamily: {}\n    fontSizeValue:\n      inputValue: {}\n", camel_key(&s.name), quote(family), s.size);
        if s.bold { typography.push_str("    fontWeightValue:\n      inputValue: w600\n"); }
    }
    files.push(("theme.yaml".into(), typography));
    let mut nav = String::new();
    color_lines(&mut nav, "", "backgroundColor", project, &setting::navbar::BACKGROUND);
    color_lines(&mut nav, "", "selectedIconColor", project, &setting::navbar::SELECTED);
    color_lines(&mut nav, "", "unselectedIconColor", project, &setting::navbar::UNSELECTED);
    files.push(("nav-bar.yaml".into(), nav));
    let mut bar = String::new();
    color_lines(&mut bar, "", "backgroundColor", project, &setting::appbar::BACKGROUND);
    if let Ok(elevation) = setting::appbar::ELEVATION.str(project).trim().parse::<f32>() { let _ = writeln!(bar, "elevation: {elevation}"); }
    let style = setting::appbar::TEXT_STYLE.get(project);
    let size = setting::appbar::TITLE_SIZE.get(project);
    if !style.trim().is_empty() || !size.trim().is_empty() {
        bar.push_str("textStyle:\n");
        if !style.trim().is_empty() { let _ = writeln!(bar, "  themeStyle: {}", style_name(&style)); }
        if let Ok(size) = size.trim().parse::<f32>() { let _ = write!(bar, "  fontSizeValue:\n    inputValue: {size}\n"); }
        color_lines(&mut bar, "  ", "colorValue", project, &setting::appbar::TITLE_COLOR);
    }
    files.push(("app-bar.yaml".into(), bar));
}

fn settings_files(files: &mut Vec<(String, String)>, project: &Project) {
    let codes = crate::localization::codes(project);
    let mut languages = String::from("languages:\n");
    for code in &codes { let _ = writeln!(languages, "  - language: {code}"); }
    let first = codes.first().cloned().unwrap_or_else(|| "en".into());
    // Translation editor: lang.default (Primary Language) and lang.preview (Display Language).
    let primary = setting::lang::DEFAULT.or(project, &first);
    let display = setting::lang::PREVIEW.or(project, &primary);
    let _ = write!(languages, "primaryLanguage:\n  language: {primary}\ndisplayLanguage:\n  language: {display}\n");
    files.push(("languages.yaml".into(), languages));
    files.push(("material-theme.yaml".into(), "useMaterial2: true\n".into()));
    let mut web = String::from("webSettings:\n  PROD:\n");
    color_lines(&mut web, "    ", "statusBarColor", project, &setting::web::STATUS_BAR_COLOR);
    web.push_str("    orientation: PORTRAIT_PRIMARY\n");
    files.push(("web-publishing.yaml".into(), web));
    let env = crate::editor::data::schema::env_name(&project.current_env).to_string();
    let env_key = if env == "Production" { "PROD".to_string() } else { env.to_uppercase().replace(' ', "_") };
    files.push(("environment-settings.yaml".into(), format!("currentEnvironment:\n  name: {}\n  key: {env_key}\n", quote(&env))));
    files.push(("download-code-settings.yaml".into(), format!("applyFixesToGithub: {}\napplyFixesToDownload: {}\n", setting::github::DART_FIX.on(project), setting::download::DART_FIX.on(project))));
    files.push(("tests.yaml".into(), if project.test_groups.is_empty() { "rootGroup: {}\n".into() } else { format!("rootGroup:\n  groups: {}\n", project.test_groups.len()) }));
    files.push(("authentication.yaml".into(), format!("active: {}\nfirebase: {{}}\n", setting::auth::ENABLED.on(project))));
    files.push(("push-notifications.yaml".into(), format!("autoPromptUsersForNotificationsPermission: {}\n", setting::push::PERMISSION_ON_LAUNCH.on(project))));
    // Settings › Google Analytics: the switch and its four automatic events.
    files.push(("firebase-analytics.yaml".into(), format!("enabled: {}\nautomaticEventSettings:\n  onPageLoad: {}\n  onActionsStart: {}\n  onIndividualActions: {}\n  onAuth: {}\n", setting::ga::ENABLED.on(project), setting::ga::PAGE_VIEW.on(project), setting::ga::ACTION_START.on(project), setting::ga::ACTIONS.on(project), setting::ga::AUTH.on(project))));
    files.push(("ad-mob.yaml".into(), format!("showTestAds: {}\nenabled: {}\n", setting::admob::TEST_ADS.on(project), setting::admob::ENABLED.on(project))));
    files.push(("revenue-cat.yaml".into(), format!("enabled: {}\nloadDataAfterAppLaunch: {}\n", setting::revenuecat::ENABLED.on(project), setting::revenuecat::LOAD_ON_LAUNCH.on(project))));
    files.push(("sqlite.yaml".into(), format!("enabled: {}\n", setting::sqlite::ENABLED.on(project))));
}

/// "On Tap" → ON_TAP.
pub(crate) fn trigger_name(trigger: crate::core::model::Trigger) -> String {
    trigger.label().trim().to_uppercase().replace([' ', '-'], "_")
}

// ---------------------------------------------------------------- the complete archive
//
// Every file is built as JSON and written by `yaml_doc`. What the original's format is known for (the fields
// `ff_import` reads, checked on a real archive: VocoStar's) is written in that shape; everything else of the project
// follows the original's conventions: a widget's setting is `<argument>Value: {inputValue: …}` in its type's section
// (`fontSizeValue`, `maxLinesValue`…, the registry's Flutter names; a stored field camelCased), a setting from a
// variable `<argument>Value: {variable: …}`, colours `{themeColor: PRIMARY}` / `{value: "<ARGB>"}`, font weights
// `w600`, alignments `main_axis_*` / `cross_axis_*` / `ALIGN_*`, variables as `identifier` + `dataType` +
// `defaultValue`, actions in trigger_actions files, one per action. Each widget lists what differs from a new widget of
// its kind, as a project file saves it. `project_yaml_read::read` reads such an archive back to the same project.

use serde_json::{json, Map, Value};

/// The archive's format, in app-details.yaml: an archive this build wrote reads back whole (`project_yaml_read`).
pub const FORMAT_KEY: &str = "fullappFormat";

/// "TextField" → "textField".
pub(crate) fn lower_first(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_lowercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

/// "textField" → "TextField".
pub(crate) fn upper_first(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

/// A stored field's name camelCased as the original's ("width_mode" → "widthMode"); a camelCase name stays.
pub(crate) fn camel_name(name: &str) -> String {
    let mut out = String::new();
    let mut up = false;
    for c in name.chars() {
        if c == '_' { up = true; continue; }
        if up { out.extend(c.to_uppercase()); up = false; } else { out.push(c); }
    }
    out
}

/// Back: "widthMode" → "width_mode".
pub(crate) fn snake_name(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_ascii_uppercase() { out.push('_'); out.push(c.to_ascii_lowercase()); } else { out.push(c); }
    }
    out
}

/// A colour in the original's shape: `{themeColor: PRIMARY_TEXT}` or `{value: "<ARGB>"}`; null for none.
pub(crate) fn ff_color(c: &crate::core::model::ColorRef) -> Value {
    match c {
        crate::core::model::ColorRef::Theme(n) => json!({ "themeColor": style_name(n) }),
        crate::core::model::ColorRef::Custom(v) => json!({ "value": argb(*v) }),
        crate::core::model::ColorRef::None => Value::Null,
    }
}

/// A prop's value in the original's encoding (colours, font weights, alignments), from the agent's (crate::widget).
fn encode_prop(kind: crate::core::model::Kind, name: &str, v: &Value) -> Value {
    let color = crate::widget::spec(kind).and_then(|s| s.props.iter().find(|p| p.name == name)).is_some_and(|p| matches!(p.ty, crate::widget::PropType::Color));
    if color {
        return crate::widget::color_from(name, v.clone()).map(|c| ff_color(&c)).unwrap_or_else(|_| v.clone());
    }
    // A stored colour ({"Theme": …} / {"Custom": […]}).
    if let Some(o) = v.as_object().filter(|o| o.len() == 1 && (o.contains_key("Theme") || o.contains_key("Custom"))) {
        if let Ok(c) = serde_json::from_value::<crate::core::model::ColorRef>(Value::Object(o.clone())) { return ff_color(&c); }
    }
    match (name, v) {
        ("fontWeight", Value::Number(n)) => json!(format!("w{n}")),
        ("mainAxisAlignment", Value::String(s)) => json!(format!("main_axis_{}", snake_name(s))),
        ("crossAxisAlignment", Value::String(s)) => json!(format!("cross_axis_{}", snake_name(s))),
        ("textAlign", Value::String(s)) => json!(format!("ALIGN_{}", s.to_uppercase())),
        _ => v.clone(),
    }
}

/// A variable's declared type: `scalarType`, the data struct, enum or class it names, `listType` around a list.
fn data_type_json(v: &Variable) -> Value {
    let mut inner = Map::new();
    inner.insert("scalarType".into(), json!(scalar(v.ty)));
    if !v.data_type.is_empty() {
        inner.insert("subType".into(), match v.ty {
            VarType::DataType => json!({ "dataStructIdentifier": { "name": v.data_type, "key": name_key(&v.data_type) } }),
            VarType::Enum => json!({ "enumIdentifier": { "name": v.data_type, "key": name_key(&v.data_type) } }),
            _ => json!({ "typeName": v.data_type }),
        });
    }
    match v.is_list {
        true => json!({ "listType": Value::Object(inner) }),
        false => Value::Object(inner),
    }
}

/// A variable (app state, constant, parameter, state, field) as the original declares one: its identifier, type and
/// default, then what else it has.
pub(crate) fn variable_json(v: &Variable) -> Value {
    let mut o = Map::new();
    o.insert("identifier".into(), json!({ "name": v.name, "key": name_key(&v.name) }));
    o.insert("dataType".into(), data_type_json(v));
    if !v.default.is_empty() { o.insert("defaultValue".into(), json!({ "serializedValue": v.default })); }
    if v.persisted { o.insert("persisted".into(), json!(true)); }
    if !v.required { o.insert("required".into(), json!(false)); }
    if !v.description.is_empty() { o.insert("description".into(), json!(v.description)); }
    if !v.action_args.is_empty() { o.insert("actionArgs".into(), Value::Array(v.action_args.iter().map(variable_json).collect())); }
    Value::Object(o)
}

/// A widget's file: the original's fields for what they are known for, then every setting of the widget that differs
/// from a new one (`ai_builder::compact_node`): its props and variables in its type's section, its inspector's
/// settings, its generated children (`generatorVariable`) and its animations.
fn node_json(n: &Node) -> Value {
    let mut file = match crate::editor::data::yaml_edit::to_json(&known_node_file(n)) { Ok(Value::Object(o)) => o, _ => Map::new() };
    let declared = declared_props(n);
    if declared.as_object().is_some_and(|o| !o.is_empty()) {
        merge_absent(file.entry("props").or_insert_with(|| json!({})), declared);
    }
    let section = lower_first(&type_name(n));
    let compact = crate::ai::builder::compact_node(n);
    let registry = crate::widget::agent_names(n.kind);
    let template = crate::core::storage::template_value(n.kind);
    let stored: Vec<String> = template["props"].as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
    let maps = |name: &str| registry.iter().any(|r| r == name) || stored.iter().any(|s| *s == snake_name(name) || s == name) || crate::widget::field::find(n.kind, name).is_some();
    let props = file.entry("props").or_insert_with(|| json!({}));
    if !props.is_object() { *props = json!({}); }
    let props = props.as_object_mut().expect("an object");
    let sec = props.entry(section).or_insert_with(|| json!({}));
    if !sec.is_object() { *sec = json!({}); }
    let sec = sec.as_object_mut().expect("an object");
    // What the original's fields above hold for a setting the generic fields below give (written once, below).
    sec.retain(|k, _| !k.strip_suffix("Value").is_some_and(|name| maps(name)));
    if let Some(own) = compact.get("props").and_then(Value::as_object) {
        for (name, value) in own.iter().filter(|(k, _)| *k != "bindings") {
            // A stored field whose camelCase name is a registry prop's (a DropDown's border_width beside its
            // borderWidth) keeps its own name.
            let field = match registry.iter().any(|r| *r == camel_name(name)) && !registry.iter().any(|r| r == name) { true => name.clone(), false => camel_name(name) };
            sec.insert(format!("{field}Value"), json!({ "inputValue": encode_prop(n.kind, name, value) }));
        }
        for (key, b) in own.get("bindings").and_then(Value::as_object).into_iter().flatten() {
            let name = camel_name(key);
            let mut variable = b.clone();
            // A key the camelCase name doesn't give back is said.
            if snake_name(&name) != *key { variable["bindingKey"] = json!(key); }
            let entry = sec.entry(format!("{name}Value")).or_insert_with(|| json!({}));
            entry["variable"] = variable;
        }
    }
    file.insert("name".into(), json!(n.display_name()));
    if let Some(inspector) = compact.get("inspector").and_then(Value::as_object) {
        for (field, value) in inspector {
            if field == "dynamic" { continue; }
            file.insert(camel_name(field), value.clone());
        }
    }
    // Generated children, as the original names them: the item's name and the list it comes from.
    if let Some(d) = &n.inspector.dynamic {
        file.insert("generatorVariable".into(), json!({ "identifier": { "name": d.variable }, "variable": d.value, "maxItems": d.max_items }));
    }
    if let Some(a) = compact.get("animations") { file.insert("animations".into(), a.clone()); }
    Value::Object(file)
}

fn ff_value(path: &str, ty: crate::widget::PropType, name: &str, v: Value) -> Option<Value> {
    use crate::widget::PropType;
    if path.ends_with("iconDataValue.inputValue") {
        return v.as_str().filter(|s| !s.is_empty()).map(|s| json!({ "family": "MaterialIcons", "name": s }));
    }
    match ty {
        PropType::Color => match crate::widget::color_from(name, v).ok()? {
            crate::core::model::ColorRef::None => None,
            c => Some(ff_color(&c)),
        },
        PropType::Object => None,
        _ if v.is_null() => None,
        _ => Some(v),
    }
}

fn wrapped(path: &str, raw: Value) -> Value {
    let last = path.rsplit('.').next().unwrap_or(path);
    if last != "inputValue" && last.ends_with("Value") { json!({ "inputValue": raw }) } else { raw }
}

fn put_absent(root: &mut Map<String, Value>, path: &str, value: Value) {
    let keys: Vec<&str> = path.split('.').collect();
    let mut at = root;
    for key in &keys[..keys.len() - 1] {
        let next = at.entry(key.to_string()).or_insert_with(|| json!({}));
        if !next.is_object() { return; }
        at = next.as_object_mut().expect("an object");
    }
    at.entry(keys[keys.len() - 1].to_string()).or_insert(value);
}

fn own_name(path: &str, name: &str) -> bool {
    let keys: Vec<&str> = path.split('.').collect();
    keys.len() != 2 || keys[1].strip_suffix("Value").is_none_or(|x| x == name)
}

pub(crate) fn declared_props(n: &Node) -> Value {
    let mut out = Map::new();
    let Some(spec) = crate::widget::spec(n.kind) else { return Value::Object(out) };
    let fresh = crate::widget::template(n.kind);
    for prop in spec.props {
        let Some(path) = prop.ff else { continue };
        let v = (prop.get)(&n.props);
        if v == (prop.get)(&fresh.props) || !own_name(path, prop.name) { continue; }
        if let Some(value) = ff_value(path, prop.ty, prop.name, v) { put_absent(&mut out, path, wrapped(path, value)); }
    }
    for f in spec.advanced {
        let Some(path) = f.ff else { continue };
        let Some(value) = n.props.spec.get(f.key).filter(|v| fresh.props.spec.get(f.key) != Some(*v)) else { continue };
        if !own_name(path, f.key) { continue; }
        let raw = match f.ty {
            VarType::Boolean => json!(value == "true"),
            VarType::Integer | VarType::Double => value.parse::<f64>().ok().filter(|x| x.is_finite()).map(Value::from).unwrap_or_else(|| json!(value)),
            _ => json!(value),
        };
        put_absent(&mut out, path, wrapped(path, raw));
    }
    Value::Object(out)
}

fn merge_absent(into: &mut Value, from: Value) {
    let (Some(o), Value::Object(from)) = (into.as_object_mut(), from) else { return };
    for (k, v) in from {
        match o.get_mut(&k) {
            Some(cur) if cur.is_object() && v.is_object() => merge_absent(cur, v),
            Some(_) => {}
            None => { o.insert(k, v); }
        }
    }
}

/// The original's shape of an action, where known (navigate, snackBar, waitAction, alertDialog, localStateUpdate).
fn known_action(a: &crate::core::model::Action) -> Option<(&'static str, Value)> {
    use crate::core::model::{Action, StateOp};
    Some(match a {
        Action::NavigateTo { page } => ("navigate", json!({ "allowBack": true, "replaceRoute": false, "isNavigateBack": false, "pageNodeKeyRef": { "key": format!("Scaffold_{}", key(*page)) } })),
        Action::NavigateBack => ("navigate", json!({ "isNavigateBack": true })),
        Action::ShowSnackBar { message, millis } => ("snackBar", json!({ "textMessage": { "inputValue": { "serializedValue": message } }, "durationMillis": millis })),
        Action::Wait { millis } => ("waitAction", json!({ "durationMillisValue": { "inputValue": millis } })),
        Action::ShowAlertDialog { title, message } => ("alertDialog", json!({ "informDialog": { "title": { "textValue": { "inputValue": title } }, "message": { "textValue": { "inputValue": message } } } })),
        Action::UpdateAppState { variable, op: StateOp::Set, value, .. } => ("localStateUpdate", json!({ "stateVariableType": "APP_STATE",
            "updates": [{ "fieldIdentifier": { "name": variable, "key": name_key(variable) }, "setValue": { "inputValue": { "serializedValue": value } } }] })),
        _ => return None,
    })
}

/// The keys of `known_action`'s shapes.
pub(crate) const KNOWN_ACTIONS: [&str; 5] = ["navigate", "snackBar", "waitAction", "alertDialog", "localStateUpdate"];

/// One action's file: the original's shape where known, and the action whole under its type's name (a call of the
/// builder's catalogue under its kind's: `launchUrl: {kind: launch_url, params: {…}}`).
pub(crate) fn action_json(a: &crate::core::model::Action, action_key: &str) -> Value {
    let mut o = Map::new();
    if let Some((k, v)) = known_action(a) { o.insert(k.into(), v); }
    let (variant, fields) = match serde_json::to_value(a).unwrap_or_default() {
        Value::String(v) => (v, json!({})),
        Value::Object(m) => m.into_iter().next().unwrap_or_default(),
        _ => (String::new(), json!({})),
    };
    let name = match (&variant[..], fields.get("kind").and_then(Value::as_str)) {
        ("Do", Some(kind)) => camel_name(kind),
        _ => lower_first(&variant),
    };
    let name = if o.contains_key(&name) || name == "key" { format!("{name}Action") } else { name };
    o.insert(name, fields);
    o.insert("key".into(), json!(action_key));
    Value::Object(o)
}

/// The trigger files of a widget (or a page's On Page Load): the chain of its actions and one file per action.
fn chain_files(files: &mut Vec<(String, Value)>, node_dir: &str, seed_id: u64, trigger: &str, actions: &[crate::core::model::Action], index: usize) {
    let seed = |i: usize, salt: u64| key(seed_id.wrapping_mul(31).wrapping_add(i as u64 * 7919 + salt).wrapping_add(trigger.len() as u64 * 104_729) % KEY_SPACE.saturating_sub(1) + KEY_SPACE);
    let mut steps: Vec<(String, String)> = vec![];
    for (i, a) in actions.iter().enumerate() {
        let action_key = seed(i, 1);
        files.push((format!("{node_dir}/trigger_actions/id-{trigger}/action/id-{action_key}.yaml"), action_json(a, &action_key)));
        steps.push((seed(i, 2), action_key));
    }
    // rootAction › followUpAction › followUpAction…
    let mut chain = Value::Null;
    for (step, action) in steps.into_iter().rev() {
        let mut s = json!({ "key": step, "action": { "key": action } });
        if !chain.is_null() { s["followUpAction"] = chain; }
        chain = s;
    }
    // The widget's flows in their order.
    let mut file = json!({ "trigger": { "triggerType": trigger }, "index": index });
    if !chain.is_null() { file["rootAction"] = chain; }
    files.push((format!("{node_dir}/trigger_actions/id-{trigger}.yaml"), file));
}

fn tree_files(files: &mut Vec<(String, Value)>, base: &str, scaffold: &str, root: &Node, scaffold_props: Value, (on_load, on_dispose): (&[crate::core::model::Action], &[crate::core::model::Action]), owner: u64) {
    let mut tree = format!("node:\n  key: {scaffold}\n  body:\n    key: {}_{}\n", type_name(root), key(root.id));
    if !root.children.is_empty() {
        tree.push_str("    children:\n");
        for c in &root.children { outline(&mut tree, c, 3); }
    }
    let outline_name = if base.starts_with("component/") { "component-widget-tree-outline" } else { "page-widget-tree-outline" };
    files.push((format!("{base}/{outline_name}.yaml"), crate::editor::data::yaml_edit::to_json(&tree).unwrap_or_default()));
    let mut scaffold_file = json!({ "key": scaffold, "type": scaffold.split('_').next().unwrap_or("Scaffold") });
    if scaffold_props.as_object().is_some_and(|o| !o.is_empty()) { scaffold_file["props"] = scaffold_props; }
    files.push((format!("{base}/{outline_name}/node/id-{scaffold}.yaml"), scaffold_file));
    if !on_load.is_empty() { chain_files(files, &format!("{base}/{outline_name}/node/id-{scaffold}"), owner, "ON_PAGE_LOAD", on_load, 0); }
    if !on_dispose.is_empty() { chain_files(files, &format!("{base}/{outline_name}/node/id-{scaffold}"), owner, "ON_DISPOSE", on_dispose, 1); }
    let mut stack = vec![root];
    while let Some(n) = stack.pop() {
        let dir = format!("{base}/{outline_name}/node/id-{}_{}", type_name(n), key(n.id));
        files.push((format!("{dir}.yaml"), node_json(n)));
        for (i, flow) in n.flows.iter().enumerate() { chain_files(files, &dir, n.id, &trigger_name(flow.trigger), &flow.actions, i); }
        stack.extend(n.children.iter());
    }
}

/// A page's file: its name and node, then what differs from a new page (its route, app bar, parameters, state…).
fn page_json(page: &crate::core::model::Page) -> Value {
    let scaffold = format!("Scaffold_{}", key(page.id));
    let mut o = json!({ "name": page.name, "node": { "key": scaffold } });
    let fresh = serde_json::to_value(crate::core::model::Page::new(&page.name)).unwrap_or_default();
    let mine = serde_json::to_value(page).unwrap_or_default();
    for (k, v) in mine.as_object().into_iter().flatten() {
        if matches!(k.as_str(), "id" | "name" | "root" | "on_load" | "params" | "state") || fresh.get(k) == Some(v) { continue; }
        o[camel_name(k)] = v.clone();
    }
    if !page.params.is_empty() { o["params"] = Value::Array(page.params.iter().map(variable_json).collect()); }
    if !page.state.is_empty() { o["stateFields"] = Value::Array(page.state.iter().map(variable_json).collect()); }
    o
}

/// A page's Scaffold props as the original writes them: its background and its nav bar item.
fn scaffold_props(page: &crate::core::model::Page) -> Value {
    let mut s = Map::new();
    if page.background != crate::core::model::ColorRef::None { s.insert("backgroundColorValue".into(), json!({ "inputValue": ff_color(&page.background) })); }
    if let Some(item) = &page.nav_item {
        s.insert("navBarItem".into(), json!({ "show": true, "label": { "textValue": { "inputValue": item.label } },
            "navIcon": { "iconDataValue": { "inputValue": { "name": item.icon } } } }));
    }
    if s.is_empty() { json!({}) } else { json!({ "scaffold": Value::Object(s) }) }
}

/// Settings grouped as the original's files hold them; the others in a file named after their group.
fn settings_file(prefix: &str) -> String {
    match prefix {
        "navbar" => "nav-bar.yaml".into(),
        "appbar" => "app-bar.yaml".into(),
        "lang" => "languages.yaml".into(),
        "admob" => "ad-mob.yaml".into(),
        "revenuecat" => "revenue-cat.yaml".into(),
        "sqlite" => "sqlite.yaml".into(),
        "push" => "push-notifications.yaml".into(),
        "analytics" => "firebase-analytics.yaml".into(),
        "auth" => "authentication.yaml".into(),
        "web" => "web-publishing.yaml".into(),
        "download" => "download-code-settings.yaml".into(),
        other => format!("{}-settings.yaml", other.replace(['_', '.'], "-")),
    }
}

/// A list kept in its own file, the items in their order (`index` in the files of a folder).
fn indexed(mut v: Value, i: usize) -> Value {
    if let Some(o) = v.as_object_mut() { o.insert("index".into(), json!(i)); }
    v
}

/// The folder and code file of a custom code category (as the original: custom-actions/id-<key>.yaml with
/// action-code.dart).
pub(crate) fn code_folder(category: &str) -> (String, String) {
    match category {
        "Actions" => ("custom-actions".into(), "action-code.dart".into()),
        "Widgets" => ("custom-widgets".into(), "widget-code.dart".into()),
        "Functions" => ("custom-functions".into(), "function-code.dart".into()),
        "Cloud Functions" => ("cloud-functions".into(), "cloud-function-code.js".into()),
        other => (format!("custom-{}", other.to_lowercase().replace(' ', "-")), "code.dart".into()),
    }
}

/// Every file of the archive, path and text.
pub fn files(project: &Project) -> Vec<(String, String)> {
    // A code file (custom code) is its text.
    json_files(project).into_iter().map(|(path, v)| match v { Value::String(text) => (path, text), v => (path, yaml_doc(&v)) }).collect()
}

/// Every file of the archive as JSON.
pub fn json_files(project: &Project) -> Vec<(String, Value)> {
    let mut files: Vec<(String, Value)> = Vec::new();
    let yaml = |text: &str| crate::editor::data::yaml_edit::to_json(text).unwrap_or_else(|_| json!({}));
    let folder = name_key("pages");
    let mut folders = json!({ "rootFolders": [{ "key": folder, "name": "pages" }], "widgetClassKeyToFolderKey": {} });
    for page in &project.pages { folders["widgetClassKeyToFolderKey"][format!("Scaffold_{}", key(page.id))] = json!(folder); }
    files.push(("folders.yaml".into(), folders));
    let mut details = json!({ "name": project.name, "routingSettings": { "enableRouting": true, "pagesAreSubroutesOfRoot": false },
        "initialPageKeyRef": { "key": format!("Scaffold_{}", key(project.initial_page)) },
        "packageName": project.package_name, "showNavBar": project.show_nav_bar, "currentEnv": project.current_env });
    details[FORMAT_KEY] = json!(crate::core::model::PROJECT_FORMAT);
    if project.updated != 0 { details["updated"] = json!(project.updated); }
    files.push(("app-details.yaml".into(), details));
    files.push(("app-state.yaml".into(), json!({ "fields": project.app_state.iter().map(|v| json!({ "parameter": variable_json(v), "persisted": v.persisted })).collect::<Vec<_>>() })));
    files.push(("app-constants.yaml".into(), json!({ "fields": project.constants.iter().map(|v| json!({ "parameter": variable_json(v), "serializedValue": v.default })).collect::<Vec<_>>() })));
    for (file, list) in [("design-tokens.yaml", &project.design_tokens), ("remote-config.yaml", &project.remote_config)] {
        files.push((file.into(), json!({ "fields": list.iter().map(|v| json!({ "parameter": variable_json(v) })).collect::<Vec<_>>() })));
    }
    // The theme: the original's color-scheme.yaml, theme.yaml (typography), nav-bar.yaml and app-bar.yaml, and in
    // theme.yaml every setting of the theme.
    let mut theme_text = Vec::new();
    theme_files(&mut theme_text, project);
    for (path, text) in theme_text {
        let mut v = yaml(&text);
        if path == "theme.yaml" {
            for (k, x) in serde_json::to_value(&project.theme).unwrap_or_default().as_object().into_iter().flatten() { v[camel_name(k)] = x.clone(); }
        }
        files.push((path, v));
    }
    let mut settings_text = Vec::new();
    settings_files(&mut settings_text, project);
    for (path, text) in settings_text { files.push((path, yaml(&text))); }
    // Every setting, in its group's file (the original's where it has one).
    for (k, v) in &project.settings {
        let prefix = k.split('.').next().unwrap_or(k);
        let path = settings_file(prefix);
        if !files.iter().any(|(p, _)| *p == path) { files.push((path.clone(), json!({}))); }
        if let Some((_, file)) = files.iter_mut().find(|(p, _)| *p == path) {
            if !file.is_object() { *file = json!({}); }
            if !file.get("settings").is_some_and(Value::is_object) { file["settings"] = json!({}); }
            file["settings"][k] = json!(v);
        }
    }
    for (folder, list) in [("data-structs", &project.data_types), ("collections", &project.collections)] {
        for (i, d) in list.iter().enumerate() {
            let mut v = json!({ "identifier": { "name": d.name, "key": name_key(&d.name) }, "fields": d.fields.iter().map(variable_json).collect::<Vec<_>>() });
            if !d.folder.is_empty() { v["folder"] = json!(d.folder); }
            files.push((format!("{folder}/id-{}.yaml", name_key(&d.name)), indexed(v, i)));
        }
    }
    for (i, e) in project.enums.iter().enumerate() {
        let mut v = json!({ "identifier": { "name": e.name, "key": name_key(&e.name) }, "values": e.values });
        if !e.folder.is_empty() { v["folder"] = json!(e.folder); }
        files.push((format!("enums/id-{}.yaml", name_key(&e.name)), indexed(v, i)));
    }
    for (i, f) in project.custom_code.iter().enumerate() {
        let (folder, code) = code_folder(&f.category);
        let k = name_key(&format!("{}/{}", f.category, f.name));
        let mut v = json!({ "identifier": { "name": f.name, "key": k } });
        for (field, x) in serde_json::to_value(f).unwrap_or_default().as_object().into_iter().flatten() {
            if !matches!(field.as_str(), "name" | "source") { v[camel_name(field)] = x.clone(); }
        }
        files.push((format!("{folder}/id-{k}.yaml"), indexed(v, i)));
        files.push((format!("{folder}/id-{k}/{code}"), Value::String(f.source.clone())));
    }
    // The rest of the project, each in its own file.
    let whole = serde_json::to_value(project).unwrap_or_default();
    for (field, file) in [("api_calls", "api-calls.yaml"), ("api_groups", "api-groups.yaml"), ("app_events", "app-events.yaml"), ("ai_agents", "ai-agents.yaml"),
        ("env_values", "environment-values.yaml"), ("test_groups", "test-groups.yaml"), ("test_parameters", "test-parameters.yaml"), ("storyboard", "storyboard.yaml"),
        ("storyboard_components", "storyboard-components.yaml"), ("schema_folders", "schema-folders.yaml"), ("assets", "assets.yaml"), ("action_blocks", "action-blocks.yaml")] {
        if let Some(v) = whole.get(field) { files.push((file.into(), json!({ camel_name(field): v }))); }
    }
    for (i, page) in project.pages.iter().enumerate() {
        let scaffold = format!("Scaffold_{}", key(page.id));
        files.push((format!("page/id-{scaffold}.yaml"), indexed(page_json(page), i)));
        tree_files(&mut files, &format!("page/id-{scaffold}"), &scaffold, &page.root, scaffold_props(page), (&page.on_load, &page.on_dispose), page.id);
    }
    for (i, component) in project.components.iter().enumerate() {
        let Component { name, root, id } = component;
        let container = format!("Container_{}", key(*id));
        let params: Vec<Value> = root.inspector.component_parameters.iter().map(variable_json).collect();
        let mut v = json!({ "name": name, "node": { "key": container } });
        if !params.is_empty() { v["params"] = Value::Array(params); }
        files.push((format!("component/id-{container}.yaml"), indexed(v, i)));
        tree_files(&mut files, &format!("component/id-{container}"), &container, root, json!({}), (&[], &[]), *id);
    }
    files
}

/// The archive's file name: `<project id>_yamls.zip` (the project's package name stands for its id).
pub fn archive_name(project: &Project) -> String {
    format!("{}_yamls.zip", project.package_name.replace('_', "-"))
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for b in data {
        crc ^= *b as u32;
        for _ in 0..8 { crc = if crc & 1 != 0 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 }; }
    }
    !crc
}

/// A ZIP archive of the files, stored without compression.
pub fn zip(files: &[(String, String)]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (path, text) in files {
        let (name, data) = (path.as_bytes(), text.as_bytes());
        let crc = crc32(data);
        let offset = out.len() as u32;
        let header = |sig: u32, central: bool| {
            let mut h = Vec::new();
            h.extend_from_slice(&sig.to_le_bytes());
            if central { h.extend_from_slice(&20u16.to_le_bytes()); }
            h.extend_from_slice(&20u16.to_le_bytes());
            h.extend_from_slice(&0u16.to_le_bytes());
            h.extend_from_slice(&0u16.to_le_bytes());
            h.extend_from_slice(&0u16.to_le_bytes());
            h.extend_from_slice(&0x21u16.to_le_bytes());
            h.extend_from_slice(&crc.to_le_bytes());
            h.extend_from_slice(&(data.len() as u32).to_le_bytes());
            h.extend_from_slice(&(data.len() as u32).to_le_bytes());
            h.extend_from_slice(&(name.len() as u16).to_le_bytes());
            h.extend_from_slice(&0u16.to_le_bytes());
            if central {
                h.extend_from_slice(&0u16.to_le_bytes());
                h.extend_from_slice(&0u16.to_le_bytes());
                h.extend_from_slice(&0u16.to_le_bytes());
                h.extend_from_slice(&0u32.to_le_bytes());
                h.extend_from_slice(&offset.to_le_bytes());
            }
            h.extend_from_slice(name);
            h
        };
        out.extend(header(0x0403_4b50, false));
        out.extend_from_slice(data);
        central.extend(header(0x0201_4b50, true));
    }
    let start = out.len() as u32;
    let size = central.len() as u32;
    out.extend(central);
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&[0, 0, 0, 0]);
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(&start.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_archive_follows_the_original_layout() {
        let project = crate::core::model::project_from_template("Travel App", "My App");
        let files = files(&project);
        let names: Vec<&str> = files.iter().map(|(p, _)| p.as_str()).collect();
        for expected in ["folders.yaml", "app-details.yaml", "app-state.yaml"] { assert!(names.contains(&expected), "{expected}"); }
        let page = &project.pages[0];
        let scaffold = format!("page/id-Scaffold_{}", key(page.id));
        assert!(names.contains(&format!("{scaffold}.yaml").as_str()));
        assert!(names.contains(&format!("{scaffold}/page-widget-tree-outline.yaml").as_str()));
        assert!(names.iter().any(|n| n.starts_with(&format!("{scaffold}/page-widget-tree-outline/node/id-"))));
        let details = &files.iter().find(|(p, _)| p == "app-details.yaml").unwrap().1;
        assert!(details.contains("\nname: My App\n") || details.starts_with("name: My App\n"), "{details}");
        // Theme files as the original's: ARGB numbers with dark mode colours, typography families.
        let scheme = &files.iter().find(|(p, _)| p == "theme/color-scheme.yaml").unwrap().1;
        assert!(scheme.contains("\nprimary:\n  darkModeColor:\n    value: \"4283120111\"\n  value: \"4283120111\"\n"), "{scheme}");
        assert!(scheme.contains("primaryText:\n  darkModeColor:\n    value: \"4294967295\"\n  value: \"4279506971\"\n"), "{scheme}");
        assert_eq!(camel_key("Accent 1"), "accent1");
        let theme = &files.iter().find(|(p, _)| p == "theme.yaml").unwrap().1;
        assert!(theme.contains("defaultTypography:\n  ") && theme.contains("  primaryFontFamily: "), "{theme}");
        assert!(names.contains(&"nav-bar.yaml") && names.contains(&"app-bar.yaml"));
        for expected in ["languages.yaml", "material-theme.yaml", "web-publishing.yaml", "environment-settings.yaml", "tests.yaml", "sqlite.yaml"] { assert!(names.contains(&expected), "{expected}"); }
        let languages = &files.iter().find(|(p, _)| p == "languages.yaml").unwrap().1;
        assert!(languages.contains("languages:\n  - language: ") && languages.contains("primaryLanguage:\n  language: "), "{languages}");
        // Widget properties in the original's shape.
        let mut boxed = crate::core::model::Node::new(crate::core::model::Kind::Container);
        *boxed.props.radius_mut() = 12.0;
        *boxed.props.fill_mut() = crate::core::model::ColorRef::theme("Secondary Background");
        let text = yaml_doc(&node_json(&boxed));
        assert!(text.contains("    boxDecoration:\n      borderRadius:\n        allValue:\n          inputValue: 12\n        type: FF_BORDER_RADIUS_ALL\n      colorValue:\n        inputValue:\n          themeColor: SECONDARY_BACKGROUND\n"), "{text}");
        let mut row = crate::core::model::Node::new(crate::core::model::Kind::Row);
        *row.props.main_axis_mut() = crate::core::model::MainAxis::SpaceAround;
        assert!(yaml_doc(&node_json(&row)).contains("    mainAxisAlignmentValue:\n      inputValue: main_axis_space_around\n"), "{}", yaml_doc(&node_json(&row)));
        let mut field = crate::core::model::Node::new(crate::core::model::Kind::TextField);
        *field.props.label_mut() = "Nom complet".into();
        field.props.flex = 1;
        field.props.padding = [12.0, 8.0, 12.0, 8.0];
        let text = yaml_doc(&node_json(&field));
        assert!(text.contains("    inputDecoration:\n      filledValue:\n        inputValue: true\n      inputBorderType: outline\n      labelText:\n        textValue:\n          inputValue: Nom complet\n"), "{text}");
        assert!(text.contains("  expanded:\n    expandedType: EXPANDED\n"), "{text}");
        // Actions: the chain file and one file per action, in the original's shape and whole.
        let actions = vec![crate::core::model::Action::NavigateTo { page: 42 }, crate::core::model::Action::ShowSnackBar { message: "Rendez-vous confirmé".into(), millis: 4000 }];
        let mut action_out = Vec::new();
        chain_files(&mut action_out, "node/id-Button_x", 7, "ON_TAP", &actions, 0);
        let chain = yaml_doc(&action_out.iter().find(|(p, _)| p.ends_with("trigger_actions/id-ON_TAP.yaml")).unwrap().1);
        assert!(chain.contains("rootAction:\n  action:\n    key: ") && chain.contains("\n  followUpAction:\n") && chain.ends_with("trigger:\n  triggerType: ON_TAP\n"), "{chain}");
        let bodies: Vec<String> = action_out.iter().map(|(_, v)| yaml_doc(v)).collect();
        assert!(bodies.iter().any(|t| t.contains(&format!("navigate:\n  allowBack: true\n  isNavigateBack: false\n  pageNodeKeyRef:\n    key: Scaffold_{}\n", key(42))) && t.contains("navigateTo:\n  page: 42\n")), "{bodies:?}");
        assert!(bodies.iter().any(|t| t.contains("snackBar:\n  durationMillis: 4000\n  textMessage:\n    inputValue:\n      serializedValue: Rendez-vous confirmé\n")), "{bodies:?}");
        let mut chips = crate::core::model::Node::new(crate::core::model::Kind::ChoiceChips);
        *chips.props.options_mut() = vec!["Coupe".into()];
        let text = yaml_doc(&node_json(&chips));
        assert!(text.contains("    options:\n      - label:\n          textValue:\n            inputValue: Coupe\n"), "{text}");
        let mut with_component = project.clone();
        with_component.components.push(crate::core::model::Component { id: 7, name: "Card".into(), root: crate::core::model::Node::new(crate::core::model::Kind::Column) });
        let component_files = super::files(&with_component);
        assert!(component_files.iter().any(|(p, _)| p == &format!("component/id-Container_{}/component-widget-tree-outline.yaml", key(7))));
        // The archive opens: local headers, central directory and its end record.
        let bytes = zip(&files);
        assert_eq!(&bytes[..4], &[0x50, 0x4b, 0x03, 0x04]);
        assert_eq!(&bytes[bytes.len() - 22..bytes.len() - 18], &[0x50, 0x4b, 0x05, 0x06]);
        assert_eq!(key(42).len(), 8);
    }

    /// The keys are the ids, back: an archive reads back with its ids.
    #[test]
    fn keys_give_their_ids_back() {
        for id in [0u64, 1, 7, 42, 1714, 56_009, 999_999_999, KEY_SPACE - 1] {
            assert_eq!(id_of_key(&key(id)), Some(id), "{id}");
        }
        assert_eq!(id_of_key("zzzzzzzz").map(key).as_deref(), Some("zzzzzzzz"));
        assert_eq!(id_of_key("Text"), None);
        // Strings that could read as something else are quoted, the others written plain.
        for s in ["true", "Null", "12", "0x1F", "", " lead", "a: b", "#tag", "- item", "été", "Hello World", "line\nbreak", "tab\there", "quote\"s", "back\\slash", "~"] {
            let doc = yaml_doc(&serde_json::json!({ "v": s }));
            assert_eq!(crate::editor::data::yaml_edit::to_json(&doc).unwrap()["v"], serde_json::json!(s), "{s:?}: {doc}");
        }
    }

    /// The archive holds every setting of every widget that differs from a new widget of its kind (the props, in
    /// the original's `<argument>Value: {inputValue: …}`), and reads back to the very same project: kitchen_sink, the
    /// test projects of golden/project and the samples, ids, pages, components, theme, state, actions and settings
    /// included.
    #[test]
    fn every_setting_goes_in_the_archive_and_reads_back() {
        let mut projects = vec![crate::export::codegen::kitchen_sink(), crate::core::model::project_from_template("Travel App", "My App")];
        for f in std::fs::read_dir(crate::repo::root().join("golden/project")).unwrap().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "json")) {
            let mut project = crate::core::model::project_from_json(&std::fs::read_to_string(f.path()).unwrap()).unwrap();
            // What the opening of an older file rewrote in the custom code is the editor's to show, not an archive's.
            project.code_rewrites.clear();
            projects.push(project);
        }
        let mut checked = 0;
        for project in &projects {
            let files = files(project);
            // Each widget's file has each of its settings.
            for (owner, root) in project.pages.iter().map(|p| (format!("page/id-Scaffold_{}", key(p.id)), &p.root))
                .chain(project.components.iter().map(|c| (format!("component/id-Container_{}", key(c.id)), &c.root))) {
                root.walk(&mut |n| {
                    let path = files.iter().find(|(p, _)| p.starts_with(&owner) && p.ends_with(&format!("/node/id-{}_{}.yaml", type_name(n), key(n.id)))).map(|(_, t)| t.clone())
                        .unwrap_or_else(|| panic!("{}: no file for {:?} #{}", project.name, n.kind, n.id));
                    let v = crate::editor::data::yaml_edit::to_json(&path).unwrap();
                    let section = &v["props"][lower_first(&type_name(n))];
                    for (name, _) in crate::ai::builder::compact_node(n)["props"].as_object().into_iter().flatten().filter(|(k, _)| *k != "bindings") {
                        assert!(section.get(format!("{}Value", camel_name(name))).or_else(|| section.get(format!("{name}Value"))).is_some(), "{}: {:?} #{}: {name} isn't in its file:\n{path}", project.name, n.kind, n.id);
                        checked += 1;
                    }
                });
            }
            let archive = crate::import::flutterflow::unzip(&zip(&files)).unwrap();
            let (back, _) = crate::import::flutterflow::project_from(&archive).unwrap_or_else(|e| panic!("{}: {e}", project.name));
            let (a, b) = (crate::core::model::project_to_value(project), crate::core::model::project_to_value(&back));
            if a != b {
                let (a, b) = (serde_json::to_string_pretty(&a).unwrap(), serde_json::to_string_pretty(&b).unwrap());
                let line = a.lines().zip(b.lines()).position(|(x, y)| x != y).unwrap_or(0);
                panic!("{} doesn't read back the same, from line {line}:\n{}\n---\n{}", project.name,
                    a.lines().skip(line.saturating_sub(14)).take(22).collect::<Vec<_>>().join("\n"), b.lines().skip(line.saturating_sub(14)).take(22).collect::<Vec<_>>().join("\n"));
            }
        }
        assert!(checked > 1000, "{checked} settings");
    }

}
