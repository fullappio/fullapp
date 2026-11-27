//! APP SETTINGS › Publish as Library as FlutterFlow Studio 7.2.44 draws it, measured on its captures
//! (evidence/settings-parite-20261121/flutterflow/03-app-settings/06-publish-as-library, 1600×1000): the New Version
//! card (Version x.y.z, its proposal and Refresh, Description, Commit Changes and Publish), the Library Values card
//! (the values each project using the library sets: name, type, default value, nullable) and its « Add Library Value »
//! dialog (src/library_page_dialog.rs).
//!
//! The settings are the project's (`project.settings`): `lib.version`, `lib.description`, `lib.values` (rows: name,
//! type, default, nullable, data type or enum, the Action's parameters as JSON). The versions published are
//! crate::dependencies_model's (`lib.published` and each version's content), which the projects depending on the
//! library read (Project Dependencies). In the exported code the values are the class `LibraryValues`
//! (lib/library_values.dart) and the version is the pubspec's.
use crate::app::FlowApp;
use crate::setup_kit::app::{self as kit, body, bold, lucide, icon, MUTED, TEXT, PANEL, FIELD_BORDER, ERROR, MENU_HIGHLIGHT, BODY, NOTE, ACCENT};
use egui::{pos2, vec2, Align2, Color32, Id, Key, Rect, Sense, Stroke, StrokeKind, Ui};

#[path = "library_page_dialog.rs"]
mod dialog;

pub const VERSION: &str = "lib.version";
pub const DESCRIPTION: &str = "lib.description";
pub const VALUES: &str = "lib.values";

pub const DOCS: &str = "https://docs.flutterflow.io/resources/projects/libraries/";
pub const SUBTITLE: &str = "Publish this project as a library for your other FullApp projects.";
pub const TIP_VERSION: &str = "The version of the package you want to publish.";
pub const TIP_COMMIT: &str = "This will commit your changes on this branch and publish a new version of the library.";
pub const TIP_REFRESH: &str = "Refresh latest version";
pub const TIP_DELETE: &str = "Delete library value";
pub const VERSION_HINT: &str = "Enter version (e.g. 1.0.0)...";
pub const DESCRIPTION_HINT: &str = "Enter description of changes...";

/// The value types of the original's « Data Type » list, in its order.
pub const TYPES: [&str; 13] = ["Integer", "Double", "String", "Color", "ImagePath", "VideoPath", "AudioPath", "Boolean", "DateTime", "JSON", "Data Type", "Enum", "Action"];
/// An Action parameter's types (its « Type » list).
pub const PARAM_TYPES: [&str; 22] = ["Icon", "Integer", "Double", "String", "ImagePath", "VideoPath", "AudioPath", "Boolean", "Color", "DocumentReference",
    "Document", "DateTime", "JSON", "TimestampRange", "LatLng", "GooglePlace", "Enum", "Data Type", "Uploaded File (Bytes)", "Custom Class", "Custom Enum", "Built-in Enum"];

// Colours sampled on the captures.
const ACCENT_PRESSED: Color32 = Color32::from_rgb(0x3B, 0x2C, 0xA9);
const TABLE_RULE: Color32 = Color32::from_rgb(0x1B, 0x1D, 0x21);
const NAME_HOVER: Color32 = Color32::from_rgb(0x1C, 0x1F, 0x22);
const TRASH_HOVER: Color32 = Color32::from_rgb(0x23, 0x28, 0x2E);
const DANGER: Color32 = Color32::from_rgb(0xE0, 0x52, 0x4A);

/// The Lucide glyph of a value or parameter type, as the original's lists show it.
pub fn type_glyph(ty: &str) -> char {
    match ty {
        "Icon" => '\u{e154}', "Integer" => '\u{e0ef}', "Double" => '\u{e132}', "String" => '\u{e198}', "Color" => '\u{e1dd}',
        "ImagePath" => '\u{e0f6}', "VideoPath" => '\u{e1a5}', "AudioPath" => '\u{e55a}', "Boolean" => '\u{e18b}', "DateTime" => '\u{e087}',
        "DocumentReference" | "Document" => '\u{e0ad}', "TimestampRange" => '\u{e2bd}', "LatLng" => '\u{e111}', "GooglePlace" => '\u{e53d}',
        "Uploaded File (Bytes)" => '\u{e32a}', "Custom Class" | "Custom Enum" => '\u{e093}', "Action" => crate::app::LUCIDE_ZAP,
        _ => '\u{e36a}',
    }
}
pub fn type_font(size: f32) -> egui::FontId { egui::FontId::new(size, egui::FontFamily::Name("lucide-light".into())) }

// ------------------------------------------------------------------------------------------------ the settings

/// An Action value's parameter (« Action Parameter N »).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Param { pub name: String, pub description: String, pub ty: String, pub is_list: bool, pub nullable: bool }

/// A library value: what each project using the library sets for itself.
#[derive(Clone, Debug, PartialEq)]
pub struct LibValue { pub name: String, pub ty: String, pub default: String, pub nullable: bool, pub data_type: String, pub params: Vec<Param> }

impl Default for LibValue {
    fn default() -> Self { LibValue { name: String::new(), ty: "String".into(), default: String::new(), nullable: true, data_type: String::new(), params: vec![] } }
}

fn params_json(params: &[Param]) -> String {
    serde_json::Value::Array(params.iter().map(|p| serde_json::json!({"name": p.name, "description": p.description, "type": p.ty, "isList": p.is_list, "nullable": p.nullable})).collect()).to_string()
}
fn params_of(text: &str) -> Vec<Param> {
    let v: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
    v.as_array().into_iter().flatten().map(|p| {
        let s = |k: &str| p.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
        let b = |k: &str| p.get(k).and_then(|v| v.as_bool()).unwrap_or(false);
        Param { name: s("name"), description: s("description"), ty: s("type"), is_list: b("isList"), nullable: b("nullable") }
    }).collect()
}

/// The values, read from `lib.values` (older rows: name, type, default and maybe nullable).
pub fn values(p: &crate::model::Project) -> Vec<LibValue> {
    crate::settings::rows(p, VALUES).into_iter().filter(|r| r.first().is_some_and(|n| !n.is_empty())).map(|r| {
        let cell = |i: usize| r.get(i).cloned().unwrap_or_default();
        let ty = cell(1);
        LibValue {
            name: cell(0),
            ty: if TYPES.contains(&ty.as_str()) { ty } else { "String".into() },
            default: cell(2),
            nullable: r.get(3).map(|v| v != "false").unwrap_or(true),
            data_type: cell(4),
            params: params_of(&cell(5)),
        }
    }).collect()
}
pub fn store(p: &mut crate::model::Project, list: &[LibValue]) {
    if list.is_empty() { p.settings.remove(VALUES); return; }
    let rows: Vec<Vec<String>> = list.iter().map(|v| {
        let mut row = vec![v.name.clone(), v.ty.clone(), v.default.clone(), v.nullable.to_string()];
        if !v.data_type.is_empty() || !v.params.is_empty() { row.push(v.data_type.clone()); }
        if !v.params.is_empty() { row.push(params_json(&v.params)); }
        row
    }).collect();
    crate::settings::set_rows(p, VALUES, &rows);
}

/// A version as the original takes it: three numbers, `x.y.z`.
pub fn version_valid(s: &str) -> bool {
    let parts: Vec<&str> = s.split('.').collect();
    parts.len() == 3 && parts.iter().all(|n| !n.is_empty() && n.len() <= 9 && n.chars().all(|c| c.is_ascii_digit()))
}
/// A version's three numbers (a pre-release or build suffix left out).
fn numbers(s: &str) -> [u64; 3] {
    let core = s.split(['-', '+']).next().unwrap_or("");
    let mut out = [0; 3];
    for (i, n) in core.split('.').take(3).enumerate() { out[i] = n.parse().unwrap_or(0); }
    out
}
/// The versions published from this project (crate::dependencies_model, `lib.published`): (version, description,
/// time in s), newest first.
pub fn history(p: &crate::model::Project) -> Vec<(String, String, u64)> {
    let rows = crate::settings::rows(p, crate::dependencies_model::LIB_PUBLISHED);
    crate::dependencies_model::published_versions(p).into_iter().map(|v| {
        let row = rows.iter().rev().find(|r| r.first() == Some(&v));
        let time = row.and_then(|r| r.get(1)).and_then(|t| t.parse().ok()).unwrap_or(0);
        let description = row.and_then(|r| r.get(2)).cloned().unwrap_or_default();
        (v, description, time)
    }).collect()
}
/// The latest version published, if any.
pub fn latest(p: &crate::model::Project) -> Option<String> {
    crate::dependencies_model::published_versions(p).into_iter().max_by_key(|v| numbers(v))
}
/// The version proposed: the patch after the latest published, 0.0.1 for the first.
pub fn proposal(p: &crate::model::Project) -> String {
    match latest(p) { Some(v) => { let n = numbers(&v); format!("{}.{}.{}", n[0], n[1], n[2] + 1) } None => "0.0.1".into() }
}
/// The version of the library: the one typed (kept while valid), else the proposal.
pub fn version(p: &crate::model::Project) -> String {
    let typed = crate::settings::get(p, VERSION, "");
    if version_valid(&typed) { typed } else { proposal(p) }
}
/// A project is a library once it has values, a version typed or a version published.
pub fn is_library(p: &crate::model::Project) -> bool {
    !values(p).is_empty() || !history(p).is_empty() || version_valid(&crate::settings::get(p, VERSION, ""))
}

/// The name check of the « Add Library Value » dialog (its messages, captures 19 and 28), then FullApp's own rules of a
/// Dart name (a reserved word, a name another value has).
pub fn name_error(name: &str, others: &[&str]) -> Option<String> {
    if name.is_empty() { return Some("Name cannot be empty".into()); }
    if name.starts_with(|c: char| c.is_ascii_digit()) { return Some("First character can't be number.".into()); }
    crate::inspector::variable_name_error(name, others)
}
/// What the name fields keep of what is typed: letters, digits and `_` (« -1 é » → « 1 »).
pub fn name_char(c: char) -> bool { c.is_ascii_alphanumeric() || c == '_' }

/// Publishes the version shown locally: a commit of the project (its saved versions), then the version published by
/// crate::dependencies_model (its content kept, so that a project depending on the library can choose it), the field
/// back to the next proposal. Sending it to FlutterFlow's library service is outside FullApp.
pub fn publish(app: &mut FlowApp) -> Result<String, String> {
    let v = version(&app.project);
    if let Some(last) = latest(&app.project) {
        if numbers(&v) <= numbers(&last) { return Err(format!("Version {v} must be greater than the latest published version {last}.")); }
    }
    let description = crate::settings::get(&app.project, DESCRIPTION, "").trim().to_string();
    if let Some(path) = app.path.clone() {
        let label = if description.is_empty() { format!("Library version {v}") } else { format!("Library version {v}: {description}") };
        crate::versions::capture(&path, &app.project, &label, false).map_err(|e| format!("Couldn't commit: {e}"))?;
    }
    crate::dependencies_model::publish(app.project.scope(), &v, &description)?;
    app.project.scope().settings.remove(VERSION);
    app.project.scope().settings.remove(DESCRIPTION);
    Ok(v)
}

// ------------------------------------------------------------------------------------------------ the export

fn dart_str(s: &str) -> String { crate::localization::dart_string(s) }

/// A parameter's Dart type (`List<int>?`); the types FullApp has no class for in a library's code are `dynamic`.
pub fn param_dart(p: &Param) -> String {
    let base = match p.ty.as_str() {
        "Icon" => "Widget", "Integer" => "int", "Double" => "double", "String" | "ImagePath" | "VideoPath" | "AudioPath" => "String",
        "Boolean" => "bool", "Color" => "Color", "DateTime" => "DateTime", "TimestampRange" => "DateTimeRange", "LatLng" => "LatLng",
        _ => "dynamic",
    };
    let ty = if p.is_list { format!("List<{base}>") } else { base.to_string() };
    if ty == "dynamic" || !p.nullable { ty } else { format!("{ty}?") }
}

/// The value's Dart type without `?` and its initial value (None: null).
fn value_dart(p: &crate::model::Project, v: &LibValue) -> (String, Option<String>) {
    let d = v.default.trim();
    let or = |s: Option<String>, fallback: &str| if v.nullable { s } else { Some(s.unwrap_or_else(|| fallback.to_string())) };
    match v.ty.as_str() {
        "Integer" => ("int".into(), or(d.parse::<i64>().ok().map(|n| n.to_string()), "0")),
        "Double" => ("double".into(), or(d.parse::<f64>().ok().filter(|n| n.is_finite()).map(|n| format!("{n:?}")), "0.0")),
        "Boolean" => ("bool".into(), or(match d.to_ascii_lowercase().as_str() { "true" => Some("true".into()), "false" => Some("false".into()), _ => None }, "false")),
        "Color" => ("Color".into(), or(color_dart(d), "const Color(0x00000000)")),
        "DateTime" => ("DateTime".into(), or((!d.is_empty()).then(|| format!("DateTime.tryParse({})", dart_str(d))).map(|e| if v.nullable { e } else { format!("{e} ?? DateTime.fromMillisecondsSinceEpoch(0)") }), "DateTime.fromMillisecondsSinceEpoch(0)")),
        "JSON" => ("dynamic".into(), serde_json::from_str::<serde_json::Value>(d).ok().map(|_| format!("jsonDecode({})", dart_str(d)))),
        "Data Type" => match p.data_types.iter().find(|t| t.name == v.data_type) {
            Some(t) => (format!("{}Struct", crate::codegen::pascal(&t.name)), or(None, &format!("{}Struct()", crate::codegen::pascal(&t.name)))),
            None => ("dynamic".into(), None),
        },
        "Enum" => match p.enums.iter().find(|e| e.name == v.data_type && !e.values.is_empty()) {
            Some(e) => {
                let n = crate::codegen::pascal(&e.name);
                let chosen = e.values.iter().find(|x| x.as_str() == d).map(|x| format!("{n}.{x}"));
                (n.clone(), or(chosen, &format!("{n}.{}", e.values[0])))
            }
            None => ("dynamic".into(), None),
        },
        "Action" => {
            let args: Vec<String> = v.params.iter().map(|a| format!("{} {}", param_dart(a), crate::codegen::camel(&a.name))).collect();
            let names: Vec<String> = v.params.iter().map(|a| crate::codegen::camel(&a.name)).collect();
            (format!("Future Function({})", args.join(", ")), or(None, &format!("({}) async {{}}", names.join(", "))))
        }
        _ => ("String".into(), or((!d.is_empty() || !v.nullable).then(|| dart_str(d)), "''")),
    }
}
fn color_dart(s: &str) -> Option<String> {
    let h = s.trim().trim_start_matches('#');
    let h = match h.len() { 6 => format!("FF{h}"), 8 => h.to_string(), _ => return None };
    h.chars().all(|c| c.is_ascii_hexdigit()).then(|| format!("const Color(0x{})", h.to_uppercase()))
}

/// `lib/library_values.dart`: the class each project using the library fills (`LibraryValues().apiKey = …`) and the
/// library's code reads.
pub fn values_file(p: &crate::model::Project) -> Option<crate::codegen::CodeFile> {
    let list = values(p);
    // The values the custom code reads (`FFLibraryValues().appName`) that the project doesn't declare (a template's
    // archive leaves its library's settings out): unset, of any type.
    static READ: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"\b(?:FF)?LibraryValues\(\)\s*\.\s*([A-Za-z_]\w*)").unwrap());
    let declared: std::collections::BTreeSet<String> = list.iter().map(|v| crate::codegen::camel(&v.name)).collect();
    let read: std::collections::BTreeSet<String> = p.custom_code.iter().filter(|f| !f.exclude).flat_map(|f| READ.captures_iter(&f.source).map(|c| c[1].to_string()).collect::<Vec<_>>())
        .filter(|n| !declared.contains(n) && n != "reset").collect();
    if list.is_empty() && read.is_empty() { return None; }
    let typed: Vec<(String, String, Option<String>)> = list.iter().map(|v| { let (t, init) = value_dart(p, v); (crate::codegen::camel(&v.name), t, init) }).collect();
    let mut imports = vec![];
    if list.iter().any(|v| v.ty == "JSON") && typed.iter().any(|(_, _, i)| i.as_deref().is_some_and(|i| i.starts_with("jsonDecode"))) { imports.push("import 'dart:convert';".to_string()); }
    let material = list.iter().any(|v| v.ty == "Color" || v.params.iter().any(|a| matches!(a.ty.as_str(), "Color" | "Icon" | "TimestampRange")));
    if material { imports.push("import 'package:flutter/material.dart';".into()); }
    if list.iter().any(|v| v.params.iter().any(|a| a.ty == "LatLng")) {
        imports.push(format!("import '{}';", crate::codegen::Names::STANDARD.support_import("lat_lng.dart")));
    }
    for v in &list {
        if v.ty == "Data Type" { if let Some(t) = p.data_types.iter().find(|t| t.name == v.data_type) {
            let i = format!("import '/backend/schema/structs/{}_struct.dart';", crate::codegen::snake(&t.name));
            if !imports.contains(&i) { imports.push(i); }
        } }
        if v.ty == "Enum" && p.enums.iter().any(|e| e.name == v.data_type && !e.values.is_empty()) {
            let i = "import '/backend/schema/enums/enums.dart';".to_string();
            if !imports.contains(&i) { imports.push(i); }
        }
    }
    let mut t = if imports.is_empty() { String::new() } else { format!("{}\n\n", imports.join("\n")) };
    t.push_str("/// The values each project using this library sets for itself (Publish as Library › Library Values).\n");
    t.push_str("class LibraryValues {\n  static LibraryValues _instance = LibraryValues._internal();\n  factory LibraryValues() => _instance;\n  LibraryValues._internal();\n\n  static void reset() => _instance = LibraryValues._internal();\n");
    for ((name, ty, init), v) in typed.iter().zip(&list) {
        let ty = if v.nullable && ty != "dynamic" { format!("{ty}?") } else { ty.clone() };
        match init {
            Some(init) => t.push_str(&format!("\n  {ty} {name} = {init};\n")),
            None => t.push_str(&format!("\n  {ty} {name};\n")),
        }
    }
    for name in &read { t.push_str(&format!("\n  dynamic {name};\n")); }
    t.push_str("}\n");
    Some(crate::codegen::CodeFile { path: "lib/library_values.dart".into(), text: t })
}

/// The library's part of the export (codegen::files): its values' class, exported by the util file, and its version
/// in the pubspec.
pub fn export(p: &crate::model::Project, files: &mut Vec<crate::codegen::CodeFile>) {
    let Some(file) = values_file(p) else {
        if is_library(p) { set_pubspec_version(p, files); }
        return;
    };
    let names = &crate::codegen::Names::STANDARD;
    let util = format!("lib/{}", names.support(names.util_file));
    if let Some(u) = files.iter_mut().find(|f| f.path == util) { u.text.insert_str(0, "export '/library_values.dart';\n"); }
    files.retain(|f| f.path != file.path);
    files.push(file);
    set_pubspec_version(p, files);
}
fn set_pubspec_version(p: &crate::model::Project, files: &mut [crate::codegen::CodeFile]) {
    let Some(pubspec) = files.iter_mut().find(|f| f.path == "pubspec.yaml") else { return };
    // The library's x.y.z, the build number Mobile Deployment gives (crate::mobile_deployment::pubspec_version).
    pubspec.text = pubspec.text.lines().map(|l| match l.strip_prefix("version: ") {
        Some(old) => format!("version: {}{}", version(p), old.split_once('+').map(|(_, b)| format!("+{b}")).unwrap_or_default()),
        None => l.to_string(),
    })
        .collect::<Vec<_>>().join("\n") + "\n";
}

/// The problems the values make: a Data Type or Enum value whose type is gone (the export reads it as `dynamic`).
pub fn issues(p: &crate::model::Project) -> Vec<(u8, String)> {
    let mut out = vec![];
    for v in values(p) {
        let missing = match v.ty.as_str() {
            "Data Type" => !v.data_type.is_empty() && !p.data_types.iter().any(|t| t.name == v.data_type),
            "Enum" => !v.data_type.is_empty() && !p.enums.iter().any(|e| e.name == v.data_type),
            _ => false,
        };
        if missing { out.push((1, format!("Library value \"{}\": its {} \"{}\" no longer exists.", v.name, if v.ty == "Enum" { "enum" } else { "data type" }, v.data_type))); }
    }
    out
}

// ------------------------------------------------------------------------------------------------ the page

/// A label row (16 high), then a field 5.5 under it.
const LABEL_ROW: f32 = 16.0;
const LABEL_GAP: f32 = 5.5;
const FIELD: f32 = 32.0;

/// The page. The version is worked out on the spot (the original waits for its library service's latest version and
/// shows a spinner meanwhile; FullApp has nothing to wait for).
pub fn page(app: &mut FlowApp, ui: &mut Ui) -> bool {
    kit::page(ui, "library-page-scroll", |ui, card, x| content(app, ui, card, x));
    dialog::show(app, ui);
    true
}

fn content(app: &mut FlowApp, ui: &mut Ui, card: Rect, x: f32) {
    kit::header(ui, x, "Publish as Library", &[(icon::BOOK_OPEN, "Docs", DOCS)], SUBTITLE);
    let width = card.right() - kit::INSET - x;
    kit::space(ui, 17.5);
    fold_card(ui, x, width, Id::new("library-new-version"), "New Version", "Publish the latest commit as a new version of this library.", true, 23.5,
        |ui, ix| new_version(app, ui, ix));
    kit::space(ui, 16.0);
    fold_card(ui, x, width, Id::new("library-values"), "Library Values", "Values that each project using this library sets for itself.", true, 23.5,
        |ui, ix| library_values(app, ui, ix, width - 48.0));
    if !history(&app.project).is_empty() {
        kit::space(ui, 16.0);
        fold_card(ui, x, width, Id::new("library-history"), "Publish History", "The versions published from this project.", false, 23.5,
            |ui, ix| publish_history(app, ui, ix, width - 48.0));
    }
    kit::space(ui, 28.0);
}

/// A bordered card (radius 10) whose content starts 24 inside: « Title ⌄ » (bold 14.9; a click folds it) and, open,
/// `help` under it and `content`; folded, the title alone.
#[allow(clippy::too_many_arguments)]
fn fold_card(ui: &mut Ui, x: f32, width: f32, id: Id, title: &str, help: &str, open_default: bool, pad: f32, content: impl FnOnce(&mut Ui, f32)) -> Rect {
    let top = ui.cursor().top();
    let fold_id = id.with("open");
    let mut open = ui.ctx().data(|d| d.get_temp::<bool>(fold_id).unwrap_or(open_default));
    let edge = ui.painter().add(egui::Shape::Noop);
    kit::space(ui, 16.0);
    let r = kit::row(ui, 20.0);
    let ix = x + 24.0;
    let t = kit::text(ui, pos2(ix, r.center().y + 1.5), Align2::LEFT_CENTER, title, kit::semibold(14.0), TEXT);
    let c = kit::text(ui, pos2(t.right() + 13.0, r.center().y + 1.5), Align2::CENTER_CENTER,
        &(if open { icon::CHEVRON_DOWN } else { icon::CHEVRON_RIGHT }).to_string(), lucide(13.0), MUTED);
    let resp = ui.interact(t.union(c).expand(3.0), id.with("fold"), Sense::click());
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if resp.clicked() { open = !open; ui.ctx().data_mut(|d| d.insert_temp(fold_id, open)); }
    if open {
        kit::space(ui, 6.0);
        let r = kit::row(ui, 17.0);
        kit::text(ui, pos2(ix, r.center().y), Align2::LEFT_CENTER, help, body(BODY), MUTED);
        content(ui, ix);
    }
    kit::space(ui, if open { pad } else { 16.0 });
    let rect = Rect::from_min_max(pos2(x, top), pos2(x + width, ui.cursor().top()));
    ui.painter().set(edge, egui::Shape::rect_stroke(rect, 10, Stroke::new(1.0, kit::CARD_EDGE), StrokeKind::Inside));
    rect
}

/// The tooltip of a hovered element, as kit::tip but `wrap` wide at most and above or under it.
pub(crate) fn tip_at(ui: &Ui, id: Id, target: Rect, text: &str, wrap: f32, below: bool, gap: f32) {
    let hovered = ui.rect_contains_pointer(target) && ui.ctx().dragged_id().is_none();
    let since_id = id.with("tip-since");
    let now = ui.input(|i| i.time);
    if !hovered { ui.ctx().data_mut(|d| d.remove::<f64>(since_id)); return; }
    let since = ui.ctx().data_mut(|d| *d.get_temp_mut_or_insert_with(since_id, || now));
    if now - since < 0.5 { ui.ctx().request_repaint(); return; }
    let mut job = egui::text::LayoutJob::simple(text.to_string(), body(kit::TIP), TEXT, wrap);
    for s in &mut job.sections { s.format.line_height = Some(16.0); }
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let size = vec2(galley.size().x + 14.0, galley.size().y + 10.0);
    let screen = ui.ctx().content_rect();
    let x = (target.center().x - size.x / 2.0).clamp(screen.left() + 4.0, screen.right() - size.x - 4.0);
    let y = if below { target.bottom() + gap } else { target.top() - gap - size.y };
    let rect = Rect::from_min_size(pos2(x.round(), y.round()), size);
    let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, id.with("tip")));
    painter.add(egui::epaint::Shadow { offset: [0, 2], blur: 8, spread: 0, color: Color32::from_black_alpha(90) }.as_shape(rect, 4));
    painter.rect(rect, 4, PANEL, Stroke::new(1.0, kit::TIP_BORDER), StrokeKind::Inside);
    painter.galley(rect.min + vec2(7.0, 5.0), galley, TEXT);
}

/// The filled accent button (#4135E6, #3B2CA9 hovered). Its response.
fn commit_button(ui: &mut Ui, rect: Rect, label: &str, id: Id) -> egui::Response {
    let resp = ui.interact(rect, id, Sense::click());
    ui.painter().rect_filled(rect, 6, if resp.hovered() { ACCENT_PRESSED } else { ACCENT });
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, body(BODY), Color32::WHITE);
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp
}

fn new_version(app: &mut FlowApp, ui: &mut Ui, ix: f32) {
    kit::space(ui, 21.5);
    let r = kit::row(ui, LABEL_ROW);
    let l = kit::label(ui, ix, r.center().y, "Version", true);
    tip_at(ui, Id::new("library-tip-version"), l, TIP_VERSION, 279.0, false, 7.0);
    kit::space(ui, LABEL_GAP);
    let r = kit::row(ui, FIELD);
    let field = Rect::from_min_size(pos2(ix, r.top()), vec2(480.0, FIELD));
    let id = Id::new("library-version-field");
    let saved = version(&app.project);
    let shown = kit::draft(ui, id, &saved);
    let invalid = ui.memory(|m| m.has_focus(id)) && !version_valid(&shown);
    let e = kit::edit(ui, field, id, &saved, VERSION_HINT, kit::any, if invalid { kit::Border::Error } else { kit::Border::Normal });
    // Kept while valid; an invalid one is dropped when left (the field shows the version before it).
    if e.changed && version_valid(&e.text) { kit::set(app.project.scope(), VERSION, e.text.clone()); }
    let refresh = pos2(ix + 504.0, field.center().y);
    {
        let hit = Rect::from_center_size(refresh, vec2(28.0, 28.0));
        let resp = ui.interact(hit, Id::new("library-refresh"), Sense::click());
        if resp.hovered() { ui.painter().rect_filled(hit.shrink(-4.0), 8, MENU_HIGHLIGHT); }
        ui.painter().text(refresh, Align2::CENTER_CENTER, crate::app::LUCIDE_ROTATE_CW.to_string(), lucide(13.0), if resp.hovered() { TEXT } else { MUTED });
        tip_at(ui, Id::new("library-tip-refresh"), hit, TIP_REFRESH, 279.0, true, 14.0);
        if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        // Refresh: the version proposed after the latest published, at once.
        if resp.clicked() {
            app.project.scope().settings.remove(VERSION);
            ui.memory_mut(|m| m.surrender_focus(id));
            ui.ctx().data_mut(|d| d.remove::<String>(id.with("draft")));
        }
    }
    kit::space(ui, 17.5);
    let r = kit::row(ui, LABEL_ROW);
    kit::label(ui, ix, r.center().y, "Description", false);
    kit::space(ui, LABEL_GAP);
    let r = kit::row(ui, 76.0);
    let area = Rect::from_min_size(pos2(ix, r.top()), vec2(480.0, 76.0));
    let saved = crate::settings::get(&app.project, DESCRIPTION, "");
    if let Some(text) = multiline(ui, area, Id::new("library-description"), &saved, DESCRIPTION_HINT) {
        if text.is_empty() { app.project.scope().settings.remove(DESCRIPTION); } else { kit::set(app.project.scope(), DESCRIPTION, text); }
    }
    kit::space(ui, 24.0);
    let r = kit::row(ui, FIELD);
    let button = Rect::from_min_size(pos2(ix, r.top()), vec2(212.0, FIELD));
    let resp = commit_button(ui, button, "Commit Changes and Publish", Id::new("library-commit"));
    tip_at(ui, Id::new("library-tip-commit"), button, TIP_COMMIT, 346.0, true, 6.0);
    if resp.clicked() {
        match publish(app) {
            Ok(v) => app.toast(format!("Version {v} committed and published: the projects depending on this library can choose it.")),
            Err(e) => app.toast(e),
        }
    }
}

/// A multi-line field (the description); the new text when typed.
fn multiline(ui: &mut Ui, rect: Rect, id: Id, saved: &str, hint: &str) -> Option<String> {
    let mut text = saved.to_string();
    let focused = ui.memory(|m| m.has_focus(id));
    kit::field_frame(ui, rect, focused, kit::Border::Normal);
    let te = egui::TextEdit::multiline(&mut text).id(id).frame(false)
        .margin(egui::Margin { left: 10, right: 10, top: 7, bottom: 7 })
        .font(body(BODY)).text_color(TEXT).desired_rows(3)
        .hint_text(egui::RichText::new(hint).color(MUTED).font(body(BODY)));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::top_down(egui::Align::Min)));
    child.set_clip_rect(rect);
    let resp = child.add_sized(rect.size(), te);
    resp.changed().then_some(text)
}

// ------------------------------------------------------------------------------------------------ Library Values

/// The table's columns from the card's inside edge: Name, Data Type, Default Value, Nullable, Actions (captures 29-36).
struct Columns { name: f32, ty: f32, default: f32, default_end: f32, nullable: f32, actions_end: f32 }
fn columns(ix: f32, w: f32) -> Columns {
    let ty = ix + (w * 0.2346).round();
    let default = ty + (w * 0.1793).round();
    let actions_end = ix + w;
    let nullable = actions_end - 140.0;
    Columns { name: ix, ty, default, default_end: nullable - 13.0, nullable, actions_end }
}

fn library_values(app: &mut FlowApp, ui: &mut Ui, ix: f32, w: f32) {
    let list = values(&app.project);
    if list.is_empty() {
        // The empty state, centred in the card.
        let cx = ix + w / 2.0;
        kit::space(ui, 22.0);
        let r = kit::row(ui, 26.0);
        kit::text(ui, pos2(cx, r.center().y), Align2::CENTER_CENTER, &'\u{e473}'.to_string(), lucide(24.0), MUTED);
        kit::space(ui, 15.5);
        let r = kit::row(ui, 22.0);
        kit::text(ui, pos2(cx, r.center().y), Align2::CENTER_CENTER, "No library values yet", bold(16.0), TEXT);
        kit::space(ui, 7.0);
        let r = kit::row(ui, 17.0);
        kit::text(ui, pos2(cx, r.center().y), Align2::CENTER_CENTER, "Add a value that projects using this library can configure.", body(14.0), MUTED);
        kit::space(ui, 11.5);
        let r = kit::row(ui, 31.0);
        if add_button(ui, Rect::from_center_size(pos2(cx, r.center().y), vec2(116.0, 31.0)), Id::new("library-add-empty")).clicked() { dialog::open(ui.ctx()); }
        return;
    }
    let c = columns(ix, w);
    kit::space(ui, 21.0);
    let r = kit::row(ui, 17.0);
    let head = |s: &str, x: f32, align: Align2| { kit::text(ui, pos2(x, r.center().y), align, s, kit::semibold(12.0), MUTED); };
    head("Name", c.name, Align2::LEFT_CENTER);
    head("Data Type", c.ty, Align2::LEFT_CENTER);
    head("Default Value", c.default, Align2::LEFT_CENTER);
    head("Nullable", c.nullable, Align2::LEFT_CENTER);
    head("Actions", c.actions_end, Align2::RIGHT_CENTER);
    kit::space(ui, 11.0);
    let r = kit::row(ui, 1.0);
    ui.painter().hline(c.name..=c.actions_end, r.center().y, Stroke::new(1.0, TABLE_RULE));
    let mut list = list;
    let before = list.clone();
    let names: Vec<String> = list.iter().map(|v| v.name.clone()).collect();
    for (i, v) in list.iter_mut().enumerate() {
        kit::space(ui, 6.0);
        let r = kit::row(ui, FIELD);
        let cy = r.center().y;
        // The name: bold, a field once clicked (a valid new name is kept when left, else the name before).
        let others: Vec<&str> = names.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, n)| n.as_str()).collect();
        if let Some(new) = name_cell(ui, Rect::from_min_max(pos2(c.name - 7.0, r.top()), pos2(c.ty - 20.0, r.bottom())), Id::new(("library-value-name", i)), &v.name) {
            if name_error(&new, &others).is_none() { v.name = new; }
        }
        let shown_ty = if matches!(v.ty.as_str(), "Data Type" | "Enum") && !v.data_type.is_empty() { v.data_type.clone() } else { v.ty.clone() };
        kit::text(ui, pos2(c.ty, cy), Align2::LEFT_CENTER, &shown_ty, body(BODY), MUTED);
        if v.ty != "Action" {
            let field = Rect::from_min_max(pos2(c.default, r.top()), pos2(c.default_end, r.bottom()));
            let id = Id::new(("library-value-default", i));
            // The frame the whole width, the × inside it.
            let e = framed_edit(ui, field, Rect::from_min_max(field.min, pos2(field.right() - 28.0, field.bottom())), id, &v.default);
            if e.changed { v.default = e.text.clone(); }
            let x = pos2(field.right() - 16.5, cy);
            let hit = Rect::from_center_size(x, vec2(18.0, 18.0));
            let xr = ui.interact(hit, Id::new(("library-value-clear", i)), Sense::click());
            ui.painter().text(x, Align2::CENTER_CENTER, icon::X.to_string(), lucide(13.0), if xr.hovered() { TEXT } else { MUTED });
            if xr.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
            if xr.clicked() { v.default.clear(); ui.ctx().data_mut(|d| d.remove::<String>(id.with("draft"))); }
        }
        let track = Rect::from_min_size(pos2(c.nullable, cy - 8.5), vec2(30.0, 17.0));
        kit::switch(ui, track, v.nullable, true);
        let sr = ui.interact(track.expand(3.0), Id::new(("library-value-nullable", i)), Sense::click());
        if sr.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        if sr.clicked() { v.nullable = !v.nullable; }
        let trash = Rect::from_center_size(pos2(c.actions_end - 14.5, cy), vec2(28.0, 28.0));
        let tr = ui.interact(trash, Id::new(("library-value-delete", i)), Sense::click());
        if tr.hovered() { ui.painter().rect_filled(trash, 4, TRASH_HOVER); ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        ui.painter().text(trash.center(), Align2::CENTER_CENTER, icon::TRASH.to_string(), lucide(13.0), if tr.hovered() { DANGER } else { MUTED });
        tip_at(ui, Id::new(("library-tip-delete", i)), trash, TIP_DELETE, 279.0, true, 12.0);
        if tr.clicked() { dialog::confirm_delete(ui.ctx(), i); }
    }
    if list != before { store(app.project.scope(), &list); }
    kit::space(ui, 17.5);
    let r = kit::row(ui, FIELD);
    if add_button(ui, Rect::from_min_size(pos2(ix, r.top()), vec2(116.0, FIELD)), Id::new("library-add")).clicked() { dialog::open(ui.ctx()); }
}

/// A one-line field framed by `frame`, its text in `text_rect` (kit::edit's draft and focus, room for an icon).
fn framed_edit(ui: &mut Ui, frame: Rect, text_rect: Rect, id: Id, saved: &str) -> kit::Edit {
    let draft_id = id.with("draft");
    let mut text = ui.ctx().data(|d| d.get_temp::<String>(draft_id)).unwrap_or_else(|| saved.to_string());
    let focused_before = ui.memory(|m| m.has_focus(id));
    kit::field_frame(ui, frame, focused_before, kit::Border::Normal);
    let te = egui::TextEdit::singleline(&mut text).id(id).frame(false)
        .margin(egui::Margin { left: 10, right: 2, top: 0, bottom: 0 })
        .vertical_align(egui::Align::Center).font(body(BODY)).text_color(TEXT).return_key(None);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(text_rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let resp = child.add_sized(text_rect.size(), te);
    let changed = resp.changed();
    let focused = resp.has_focus();
    let enter = focused && ui.input(|i| i.key_pressed(Key::Enter));
    let had = ui.ctx().data(|d| d.get_temp::<String>(draft_id).is_some());
    let left = resp.lost_focus() || (!focused && had);
    if focused { ui.ctx().data_mut(|d| d.insert_temp(draft_id, text.clone())); } else { ui.ctx().data_mut(|d| d.remove::<String>(draft_id)); }
    kit::Edit { text, changed, left, enter, focused }
}

/// « + Add Value », outlined.
fn add_button(ui: &mut Ui, rect: Rect, id: Id) -> egui::Response {
    let resp = ui.interact(rect, id, Sense::click());
    let p = ui.painter();
    p.rect(rect, 6, if resp.hovered() { MENU_HIGHLIGHT } else { Color32::TRANSPARENT }, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside);
    p.text(pos2(rect.left() + 24.0, rect.center().y), Align2::CENTER_CENTER, icon::PLUS.to_string(), lucide(13.0), TEXT);
    p.text(pos2(rect.left() + 38.0, rect.center().y), Align2::LEFT_CENTER, "Add Value", body(BODY), TEXT);
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp
}

/// A value's name in the table: bold text, lit when hovered, a field once clicked. The name typed, when left or
/// on Enter.
fn name_cell(ui: &mut Ui, rect: Rect, id: Id, saved: &str) -> Option<String> {
    let draft_id = id.with("draft");
    let mut text = ui.ctx().data(|d| d.get_temp::<String>(draft_id)).unwrap_or_else(|| saved.to_string());
    let focused_before = ui.memory(|m| m.has_focus(id));
    if focused_before {
        kit::field_frame(ui, rect, true, kit::Border::Normal);
    } else if ui.rect_contains_pointer(rect) {
        ui.painter().rect_filled(rect, 6, NAME_HOVER);
    }
    let te = egui::TextEdit::singleline(&mut text).id(id).frame(false)
        .margin(egui::Margin { left: 9, right: 9, top: 0, bottom: 0 })
        .vertical_align(egui::Align::Center).font(bold(BODY)).text_color(TEXT).return_key(None);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let resp = child.add_sized(rect.size(), te);
    if resp.changed() { text = text.chars().filter(|c| name_char(*c)).collect(); }
    let focused = resp.has_focus();
    let enter = focused && ui.input(|i| i.key_pressed(Key::Enter));
    let had = ui.ctx().data(|d| d.get_temp::<String>(draft_id).is_some());
    let left = resp.lost_focus() || (!focused && had);
    if enter { ui.memory_mut(|m| m.surrender_focus(id)); }
    if focused && !enter {
        ui.ctx().data_mut(|d| d.insert_temp(draft_id, text.clone()));
    } else {
        ui.ctx().data_mut(|d| d.remove::<String>(draft_id));
    }
    (left || enter).then_some(text).filter(|t| t != saved)
}

fn publish_history(app: &mut FlowApp, ui: &mut Ui, ix: f32, w: f32) {
    let list = history(&app.project);
    kit::space(ui, 14.0);
    for (i, (v, description, time)) in list.iter().enumerate() {
        if i > 0 {
            let r = kit::row(ui, 1.0);
            ui.painter().hline(ix..=ix + w, r.center().y, Stroke::new(1.0, TABLE_RULE));
        }
        let r = kit::row(ui, 36.0);
        let t = kit::text(ui, pos2(ix, r.center().y), Align2::LEFT_CENTER, v, bold(BODY), TEXT);
        if !description.is_empty() {
            ui.painter().with_clip_rect(Rect::from_min_max(pos2(t.right() + 16.0, r.top()), pos2(ix + w - 180.0, r.bottom())))
                .text(pos2(t.right() + 16.0, r.center().y), Align2::LEFT_CENTER, description, body(BODY), MUTED);
        }
        kit::text(ui, pos2(ix + w, r.center().y), Align2::RIGHT_CENTER, &when(*time * 1000), body(NOTE), MUTED);
    }
}
fn when(ms: u64) -> String {
    let secs = (ms / 1000) as i64;
    let days = secs.div_euclid(86_400);
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    let secs_of_day = secs.rem_euclid(86_400);
    format!("{y}-{m:02}-{d:02} {:02}:{:02} UTC", secs_of_day / 3600, secs_of_day % 3600 / 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project() -> crate::model::Project { crate::model::project_from_template("Blank", "mytesta") }

    #[test]
    fn versions_are_three_numbers() {
        for ok in ["0.0.1", "2.0.0", "10.20.30"] { assert!(version_valid(ok), "{ok}"); }
        for bad in ["", "abc", "-1", "1.0", "1.0.0.0", "1..0", "1.0.a", " 1.0.0"] { assert!(!version_valid(bad), "{bad}"); }
    }

    #[test]
    fn the_proposal_follows_the_history_and_a_typed_version_wins() {
        let mut p = project();
        assert_eq!(proposal(&p), "0.0.1");
        assert_eq!(version(&p), "0.0.1");
        assert!(!is_library(&p));
        kit::set(&mut p, VERSION, "2.0.0");
        assert_eq!(version(&p), "2.0.0");
        assert!(is_library(&p));
        kit::set(&mut p, VERSION, "abc");
        assert_eq!(version(&p), "0.0.1", "an invalid version is never used");
        // The versions published (crate::dependencies_model), whatever order they were published in.
        crate::dependencies_model::publish(&mut p, "1.2.3", "first").unwrap();
        crate::dependencies_model::publish(&mut p, "0.9.0", "").unwrap();
        assert_eq!(latest(&p).as_deref(), Some("1.2.3"));
        assert_eq!(proposal(&p), "1.2.4");
        assert_eq!(history(&p)[0], ("1.2.3".to_string(), "first".to_string(), history(&p)[0].2));
    }

    #[test]
    fn names_say_what_is_wrong() {
        assert_eq!(name_error("", &[]).as_deref(), Some("Name cannot be empty"));
        assert_eq!(name_error("1", &[]).as_deref(), Some("First character can't be number."));
        assert_eq!(name_error("1abc", &[]).as_deref(), Some("First character can't be number."));
        assert!(name_error("testValue", &[]).is_none());
        assert!(name_error("testValue", &["testValue"]).is_some());
        assert!(name_error("class", &[]).is_some());
        let typed: String = "-1 é".chars().filter(|c| name_char(*c)).collect();
        assert_eq!(typed, "1");
    }

    #[test]
    fn values_are_saved_and_read_back() {
        let mut p = project();
        let list = vec![
            LibValue { name: "apiKey".into(), ty: "String".into(), default: "abc".into(), nullable: false, ..Default::default() },
            LibValue { name: "onEvent".into(), ty: "Action".into(), nullable: true, params: vec![
                Param { name: "message".into(), description: "What happened".into(), ty: "String".into(), is_list: false, nullable: true },
                Param { name: "codes".into(), description: String::new(), ty: "Integer".into(), is_list: true, nullable: false },
            ], ..Default::default() },
            LibValue { name: "task".into(), ty: "Data Type".into(), data_type: "Task".into(), ..Default::default() },
        ];
        store(&mut p, &list);
        kit::set(&mut p, VERSION, "1.0.0");
        kit::set(&mut p, DESCRIPTION, "First version");
        let back = crate::model::project_from_json(&crate::model::project_to_json(&p)).unwrap();
        assert_eq!(values(&back), list);
        assert_eq!(crate::settings::get(&back, VERSION, ""), "1.0.0");
        assert_eq!(crate::settings::get(&back, DESCRIPTION, ""), "First version");
        // Older rows (name, type, default) read as nullable Strings.
        crate::settings::set_rows(&mut p, VALUES, &[vec!["APIKey".into(), "String".into(), "x".into()]]);
        assert_eq!(values(&p), vec![LibValue { name: "APIKey".into(), default: "x".into(), ..Default::default() }]);
        store(&mut p, &[]);
        assert!(!p.settings.contains_key(VALUES));
    }

    #[test]
    fn publishing_reaches_the_projects_that_depend_on_the_library() {
        use crate::dependencies_model as deps;
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, None, false);
        app.project.open(project());
        kit::set(app.project.setup(), DESCRIPTION, "desc test");
        assert_eq!(publish(&mut app).unwrap(), "0.0.1");
        assert_eq!(deps::published_versions(&app.project), vec!["0.0.1".to_string()]);
        assert!(deps::project_id(&app.project).is_some(), "the first publication names the library");
        assert_eq!(history(&app.project).len(), 1);
        assert_eq!(history(&app.project)[0].1, "desc test");
        assert_eq!(crate::settings::get(&app.project, DESCRIPTION, ""), "");
        assert_eq!(version(&app.project), "0.0.2");
        // A project depending on the library gets its latest version.
        let mut user = project();
        assert_eq!(deps::add_library(&mut user, &app.project), Ok(0));
        assert_eq!(deps::library_deps(&user)[0].version, "0.0.1");
        kit::set(app.project.setup(), VERSION, "0.0.1");
        assert!(publish(&mut app).is_err(), "a version not above the latest is refused");
        kit::set(app.project.setup(), VERSION, "1.0.0");
        assert_eq!(publish(&mut app).unwrap(), "1.0.0");
        assert_eq!(proposal(&app.project), "1.0.1");
        // The new version is there for it to choose.
        assert!(deps::release(&app.project, "1.0.0").is_some());
        assert_eq!(deps::set_library_version(&mut user, 0, &app.project, "1.0.0"), Ok(()));
        assert_eq!(deps::library_deps(&user)[0].version, "1.0.0");
    }

    pub fn sample() -> crate::model::Project {
        let mut p = project();
        p.data_types.push(crate::model::DataType { name: "Task".into(), fields: vec![crate::model::Variable::new("title", crate::model::VarType::String, "")], folder: String::new() });
        p.enums.push(crate::schema::EnumDef { name: "Mode".into(), values: vec!["light".into(), "dark".into()], folder: String::new() });
        store(&mut p, &[
            LibValue { name: "apiKey".into(), ty: "String".into(), default: "abc'\"$x".into(), nullable: false, ..Default::default() },
            LibValue { name: "maxItems".into(), ty: "Integer".into(), default: "12".into(), nullable: false, ..Default::default() },
            LibValue { name: "ratio".into(), ty: "Double".into(), default: "1.5".into(), ..Default::default() },
            LibValue { name: "accent".into(), ty: "Color".into(), default: "#4B39EF".into(), nullable: false, ..Default::default() },
            LibValue { name: "logo".into(), ty: "ImagePath".into(), ..Default::default() },
            LibValue { name: "intro".into(), ty: "VideoPath".into(), ..Default::default() },
            LibValue { name: "chime".into(), ty: "AudioPath".into(), ..Default::default() },
            LibValue { name: "enabled".into(), ty: "Boolean".into(), default: "true".into(), nullable: false, ..Default::default() },
            LibValue { name: "since".into(), ty: "DateTime".into(), default: "2024-01-02".into(), nullable: false, ..Default::default() },
            LibValue { name: "config".into(), ty: "JSON".into(), default: "{\"a\": 1}".into(), ..Default::default() },
            LibValue { name: "task".into(), ty: "Data Type".into(), data_type: "Task".into(), nullable: false, ..Default::default() },
            LibValue { name: "mode".into(), ty: "Enum".into(), data_type: "Mode".into(), default: "dark".into(), nullable: false, ..Default::default() },
            LibValue { name: "onEvent".into(), ty: "Action".into(), params: vec![
                Param { name: "message".into(), ty: "String".into(), nullable: true, ..Default::default() },
                Param { name: "codes".into(), ty: "Integer".into(), is_list: true, ..Default::default() },
                Param { name: "where".into(), ty: "LatLng".into(), nullable: true, ..Default::default() },
                Param { name: "doc".into(), ty: "Document".into(), ..Default::default() },
            ], ..Default::default() },
            LibValue { name: "onReady".into(), ty: "Action".into(), nullable: false, ..Default::default() },
        ]);
        kit::set(&mut p, VERSION, "1.2.0");
        p
    }

    fn file<'a>(files: &'a [crate::codegen::CodeFile], path: &str) -> &'a str {
        files.iter().find(|f| f.path == path).map(|f| f.text.as_str()).unwrap_or_else(|| panic!("no {path}"))
    }

    #[test]
    fn the_values_become_a_class_and_the_version_the_pubspecs() {
        let p = sample();
        let files = crate::codegen::all_files(&p);
        let lib = file(&files, "lib/library_values.dart");
        for line in ["class LibraryValues {", "  String apiKey = 'abc\\'\"\\$x';", "  int maxItems = 12;", "  double? ratio = 1.5;", "  Color accent = const Color(0xFF4B39EF);",
            "  String? logo;", "  bool enabled = true;", "  DateTime since = DateTime.tryParse('2024-01-02') ?? DateTime.fromMillisecondsSinceEpoch(0);",
            "  dynamic config = jsonDecode('{\"a\": 1}');", "  TaskStruct task = TaskStruct();", "  Mode mode = Mode.dark;",
            "  Future Function(String? message, List<int> codes, LatLng? where, dynamic doc)? onEvent;", "  Future Function() onReady = () async {};",
            "import '/backend/schema/structs/task_struct.dart';", "import '/backend/schema/enums/enums.dart';", "import 'dart:convert';"] {
            assert!(lib.contains(line), "{line}\n{lib}");
        }
        assert!(file(&files, "pubspec.yaml").contains("\nversion: 1.2.0+1\n"));
        assert!(files.iter().any(|f| f.text.starts_with("export '/library_values.dart';")), "the util file exports the values");
    }

    #[test]
    fn a_project_that_is_no_library_exports_as_before() {
        let p = project();
        let files = crate::codegen::all_files(&p);
        assert!(!files.iter().any(|f| f.path == "lib/library_values.dart"));
        assert!(file(&files, "pubspec.yaml").contains("\nversion: 1.0.0+1\n"));
        assert!(issues(&p).is_empty());
    }

    #[test]
    fn a_missing_data_type_is_an_issue_and_exports_as_dynamic() {
        let mut p = project();
        store(&mut p, &[LibValue { name: "task".into(), ty: "Data Type".into(), data_type: "Gone".into(), nullable: false, ..Default::default() }]);
        assert_eq!(issues(&p).len(), 1);
        assert!(values_file(&p).unwrap().text.contains("  dynamic task;"));
    }
}

#[cfg(test)]
#[test]
#[ignore = "writes the sample project for the Flutter build check (FULLAPP_SAMPLE_OUT=<file.json>)"]
fn write_library_sample() {
    let out = std::env::var("FULLAPP_SAMPLE_OUT").expect("FULLAPP_SAMPLE_OUT");
    std::fs::write(out, crate::model::project_to_json(&tests::sample())).unwrap();
}

#[cfg(test)]
mod ui_tests {
    use crate::settings_parity::{parse_state, render};

    fn texts(state: serde_json::Value) -> String {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/test-scratch/library-page");
        let state = parse_state(&state).unwrap();
        let file = render(&state, &dir).unwrap();
        std::fs::read_to_string(file.with_extension("txt")).unwrap()
    }
    fn has(t: &str, s: &str) -> bool { t.lines().any(|l| l.ends_with(&format!("\t{s}"))) }

    #[test]
    fn the_version_is_proposed_at_once_and_an_invalid_one_dropped() {
        let t = texts(serde_json::json!({"capture": "opening", "section": "Publish as Library"}));
        assert!(has(&t, "0.0.1") && !has(&t, super::VERSION_HINT), "nothing to wait for: {t}");
        let t = texts(serde_json::json!({"capture": "refresh", "section": "Publish as Library", "settings": {"lib.version": "2.0.0"}, "steps": [{"click_at": [937, 259]}]}));
        assert!(has(&t, "0.0.1") && !has(&t, "2.0.0"), "Refresh proposes at once: {t}");
        let t = texts(serde_json::json!({"capture": "abc", "section": "Publish as Library", "steps": [{"wait": 30}, {"click": "0.0.1", "dx": 100}, {"key": "End"}, {"key": "Backspace", "times": 5}, {"type": "abc"}, {"blur": true}]}));
        assert!(has(&t, "0.0.1") && !has(&t, "abc"), "{t}");
    }

    #[test]
    fn the_dialog_checks_the_name_and_creates_the_value() {
        let t = texts(serde_json::json!({"capture": "empty", "section": "Publish as Library", "steps": [{"click": "Add Value"}, {"click": "Create"}]}));
        assert!(has(&t, "Name cannot be empty"), "{t}");
        let t = texts(serde_json::json!({"capture": "number", "section": "Publish as Library", "steps": [{"click": "Add Value"}, {"type": "-1 é"}, {"click": "Create"}]}));
        assert!(has(&t, "First character can't be number."), "{t}");
        let t = texts(serde_json::json!({"capture": "created", "section": "Publish as Library", "steps": [{"click": "Add Value"}, {"type": "testValue"}, {"click": "Create"}]}));
        assert!(has(&t, "testValue") && has(&t, "Default Value") && !has(&t, "Add Library Value"), "{t}");
    }

    #[test]
    fn deleting_a_value_asks_first() {
        let rows = "[[\"testValue\",\"String\",\"\",\"true\"]]";
        let t = texts(serde_json::json!({"capture": "ask", "section": "Publish as Library", "settings": {"lib.values": rows}, "steps": [{"click_at": [1523, 615]}]}));
        assert!(has(&t, "Delete testValue?") && has(&t, "testValue"), "{t}");
        let t = texts(serde_json::json!({"capture": "cancel", "section": "Publish as Library", "settings": {"lib.values": rows}, "steps": [{"click_at": [1523, 615]}, {"click": "Cancel"}]}));
        assert!(has(&t, "testValue") && !has(&t, "Delete testValue?"), "{t}");
        let t = texts(serde_json::json!({"capture": "deleted", "section": "Publish as Library", "settings": {"lib.values": rows}, "steps": [{"click_at": [1523, 615]}, {"click": "Delete"}]}));
        assert!(has(&t, "No library values yet"), "{t}");
    }
}
