//! APP SETTINGS › Publish as Library as FlutterFlow Studio 7.2.44 draws it, measured on its captures
//! (evidence/settings-parite-20261121/flutterflow/03-app-settings/06-publish-as-library, 1600×1000): the New Version
//! card (Version x.y.z, its proposal and Refresh, Description, Commit Changes and Publish), the Library Values card
//! (the values each project using the library sets: name, type, default value, nullable) and its « Add Library Value »
//! dialog (src/library_page_dialog.rs).
//!
//! The settings are the project's (`project.settings`): `lib.version`, `lib.description`, `lib.values` (rows: name,
//! type, default, nullable, data type or enum, the Action's parameters as JSON). The versions published are
//! crate::setting::project_setup::dependency::model's (`lib.published` and each version's content), which the projects depending on the
//! library read (Project Dependencies). In the exported code the values are the class `LibraryValues`
//! (lib/library_values.dart) and the version is the pubspec's.
use crate::core::project_setting as setting;
use ecolor::Color32;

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
pub const ACCENT_PRESSED: Color32 = Color32::from_rgb(0x3B, 0x2C, 0xA9);
pub const TABLE_RULE: Color32 = Color32::from_rgb(0x1B, 0x1D, 0x21);
pub const NAME_HOVER: Color32 = Color32::from_rgb(0x1C, 0x1F, 0x22);
pub const TRASH_HOVER: Color32 = Color32::from_rgb(0x23, 0x28, 0x2E);
pub const DANGER: Color32 = Color32::from_rgb(0xE0, 0x52, 0x4A);

/// The Lucide glyph of a value or parameter type, as the original's lists show it.
pub fn type_glyph(ty: &str) -> char {
    match ty {
        "Icon" => '\u{e154}', "Integer" => '\u{e0ef}', "Double" => '\u{e132}', "String" => '\u{e198}', "Color" => '\u{e1dd}',
        "ImagePath" => '\u{e0f6}', "VideoPath" => '\u{e1a5}', "AudioPath" => '\u{e55a}', "Boolean" => '\u{e18b}', "DateTime" => '\u{e087}',
        "DocumentReference" | "Document" => '\u{e0ad}', "TimestampRange" => '\u{e2bd}', "LatLng" => '\u{e111}', "GooglePlace" => '\u{e53d}',
        "Uploaded File (Bytes)" => '\u{e32a}', "Custom Class" | "Custom Enum" => '\u{e093}', "Action" => crate::studio::LUCIDE_ZAP,
        _ => '\u{e36a}',
    }
}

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

pub fn params_json(params: &[Param]) -> String {
    serde_json::Value::Array(params.iter().map(|p| serde_json::json!({"name": p.name, "description": p.description, "type": p.ty, "isList": p.is_list, "nullable": p.nullable})).collect()).to_string()
}
pub fn params_of(text: &str) -> Vec<Param> {
    let v: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
    v.as_array().into_iter().flatten().map(|p| {
        let s = |k: &str| p.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
        let b = |k: &str| p.get(k).and_then(|v| v.as_bool()).unwrap_or(false);
        Param { name: s("name"), description: s("description"), ty: s("type"), is_list: b("isList"), nullable: b("nullable") }
    }).collect()
}

/// The values, read from `lib.values` (older rows: name, type, default and maybe nullable).
pub fn values(p: &crate::core::model::Project) -> Vec<LibValue> {
    setting::lib::VALUES.rows(p).into_iter().filter(|r| r.first().is_some_and(|n| !n.is_empty())).map(|r| {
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
pub fn store(p: &mut crate::core::model::Project, list: &[LibValue]) {
    if list.is_empty() { setting::lib::VALUES.clear(p); return; }
    let rows: Vec<Vec<String>> = list.iter().map(|v| {
        let mut row = vec![v.name.clone(), v.ty.clone(), v.default.clone(), v.nullable.to_string()];
        if !v.data_type.is_empty() || !v.params.is_empty() { row.push(v.data_type.clone()); }
        if !v.params.is_empty() { row.push(params_json(&v.params)); }
        row
    }).collect();
    setting::lib::VALUES.set_rows(p, &rows);
}

/// A version as the original takes it: three numbers, `x.y.z`.
pub fn version_valid(s: &str) -> bool {
    let parts: Vec<&str> = s.split('.').collect();
    parts.len() == 3 && parts.iter().all(|n| !n.is_empty() && n.len() <= 9 && n.chars().all(|c| c.is_ascii_digit()))
}
/// A version's three numbers (a pre-release or build suffix left out).
pub fn numbers(s: &str) -> [u64; 3] {
    let core = s.split(['-', '+']).next().unwrap_or("");
    let mut out = [0; 3];
    for (i, n) in core.split('.').take(3).enumerate() { out[i] = n.parse().unwrap_or(0); }
    out
}
/// The versions published from this project (crate::setting::project_setup::dependency::model, `lib.published`): (version, description,
/// time in s), newest first.
pub fn history(p: &crate::core::model::Project) -> Vec<(String, String, u64)> {
    let rows = setting::lib::PUBLISHED.rows(p);
    crate::setting::project_setup::dependency::model::published_versions(p).into_iter().map(|v| {
        let row = rows.iter().rev().find(|r| r.first() == Some(&v));
        let time = row.and_then(|r| r.get(1)).and_then(|t| t.parse().ok()).unwrap_or(0);
        let description = row.and_then(|r| r.get(2)).cloned().unwrap_or_default();
        (v, description, time)
    }).collect()
}
/// The latest version published, if any.
pub fn latest(p: &crate::core::model::Project) -> Option<String> {
    crate::setting::project_setup::dependency::model::published_versions(p).into_iter().max_by_key(|v| numbers(v))
}
/// The version proposed: the patch after the latest published, 0.0.1 for the first.
pub fn proposal(p: &crate::core::model::Project) -> String {
    match latest(p) { Some(v) => { let n = numbers(&v); format!("{}.{}.{}", n[0], n[1], n[2] + 1) } None => "0.0.1".into() }
}
/// The version of the library: the one typed (kept while valid), else the proposal.
pub fn version(p: &crate::core::model::Project) -> String {
    let typed = setting::lib::VERSION.or(p, "");
    if version_valid(&typed) { typed } else { proposal(p) }
}
/// A project is a library once it has values, a version typed or a version published.
pub fn is_library(p: &crate::core::model::Project) -> bool {
    !values(p).is_empty() || !history(p).is_empty() || version_valid(&setting::lib::VERSION.or(p, ""))
}

/// The name check of the « Add Library Value » dialog (its messages, captures 19 and 28), then FullApp's own rules of a
/// Dart name (a reserved word, a name another value has).
pub fn name_error(name: &str, others: &[&str]) -> Option<String> {
    if name.is_empty() { return Some("Name cannot be empty".into()); }
    if name.starts_with(|c: char| c.is_ascii_digit()) { return Some("First character can't be number.".into()); }
    crate::editor::property::inspector::variable_name_error(name, others)
}
/// What the name fields keep of what is typed: letters, digits and `_` (« -1 é » → « 1 »).
pub fn name_char(c: char) -> bool { c.is_ascii_alphanumeric() || c == '_' }

// ------------------------------------------------------------------------------------------------ the export

pub fn dart_str(s: &str) -> String { crate::localization::dart_string(s) }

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
pub fn value_dart(p: &crate::core::model::Project, v: &LibValue) -> (String, Option<String>) {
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
            Some(t) => (format!("{}Struct", crate::export::codegen::pascal(&t.name)), or(None, &format!("{}Struct()", crate::export::codegen::pascal(&t.name)))),
            None => ("dynamic".into(), None),
        },
        "Enum" => match p.enums.iter().find(|e| e.name == v.data_type && !e.values.is_empty()) {
            Some(e) => {
                let n = crate::export::codegen::pascal(&e.name);
                let chosen = e.values.iter().find(|x| x.as_str() == d).map(|x| format!("{n}.{x}"));
                (n.clone(), or(chosen, &format!("{n}.{}", e.values[0])))
            }
            None => ("dynamic".into(), None),
        },
        "Action" => {
            let args: Vec<String> = v.params.iter().map(|a| format!("{} {}", param_dart(a), crate::export::codegen::camel(&a.name))).collect();
            let names: Vec<String> = v.params.iter().map(|a| crate::export::codegen::camel(&a.name)).collect();
            (format!("Future Function({})", args.join(", ")), or(None, &format!("({}) async {{}}", names.join(", "))))
        }
        _ => ("String".into(), or((!d.is_empty() || !v.nullable).then(|| dart_str(d)), "''")),
    }
}
pub fn color_dart(s: &str) -> Option<String> {
    let h = s.trim().trim_start_matches('#');
    let h = match h.len() { 6 => format!("FF{h}"), 8 => h.to_string(), _ => return None };
    h.chars().all(|c| c.is_ascii_hexdigit()).then(|| format!("const Color(0x{})", h.to_uppercase()))
}

/// `lib/library_values.dart`: the class each project using the library fills (`LibraryValues().apiKey = …`) and the
/// library's code reads.
pub fn values_file(p: &crate::core::model::Project) -> Option<crate::export::codegen::CodeFile> {
    let list = values(p);
    // The values the custom code reads (`FFLibraryValues().appName`) that the project doesn't declare (a template's
    // archive leaves its library's settings out): unset, of any type.
    static READ: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"\b(?:FF)?LibraryValues\(\)\s*\.\s*([A-Za-z_]\w*)").unwrap());
    let declared: std::collections::BTreeSet<String> = list.iter().map(|v| crate::export::codegen::camel(&v.name)).collect();
    let read: std::collections::BTreeSet<String> = p.custom_code.iter().filter(|f| !f.exclude).flat_map(|f| READ.captures_iter(&f.source).map(|c| c[1].to_string()).collect::<Vec<_>>())
        .filter(|n| !declared.contains(n) && n != "reset").collect();
    if list.is_empty() && read.is_empty() { return None; }
    let typed: Vec<(String, String, Option<String>)> = list.iter().map(|v| { let (t, init) = value_dart(p, v); (crate::export::codegen::camel(&v.name), t, init) }).collect();
    let mut imports = vec![];
    if list.iter().any(|v| v.ty == "JSON") && typed.iter().any(|(_, _, i)| i.as_deref().is_some_and(|i| i.starts_with("jsonDecode"))) { imports.push("import 'dart:convert';".to_string()); }
    let material = list.iter().any(|v| v.ty == "Color" || v.params.iter().any(|a| matches!(a.ty.as_str(), "Color" | "Icon" | "TimestampRange")));
    if material { imports.push("import 'package:flutter/material.dart';".into()); }
    if list.iter().any(|v| v.params.iter().any(|a| a.ty == "LatLng")) {
        imports.push(format!("import '{}';", crate::export::codegen::Names::STANDARD.support_import("lat_lng.dart")));
    }
    for v in &list {
        if v.ty == "Data Type" { if let Some(t) = p.data_types.iter().find(|t| t.name == v.data_type) {
            let i = format!("import '/backend/schema/structs/{}_struct.dart';", crate::export::codegen::snake(&t.name));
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
    Some(crate::export::codegen::CodeFile { path: "lib/library_values.dart".into(), text: t })
}

/// The library's part of the export (codegen::files): its values' class, exported by the util file, and its version
/// in the pubspec.
pub fn export(p: &crate::core::model::Project, files: &mut Vec<crate::export::codegen::CodeFile>) {
    let Some(file) = values_file(p) else {
        if is_library(p) { set_pubspec_version(p, files); }
        return;
    };
    let names = &crate::export::codegen::Names::STANDARD;
    let util = format!("lib/{}", names.support(names.util_file));
    if let Some(u) = files.iter_mut().find(|f| f.path == util) { u.text.insert_str(0, "export '/library_values.dart';\n"); }
    files.retain(|f| f.path != file.path);
    files.push(file);
    set_pubspec_version(p, files);
}
pub fn set_pubspec_version(p: &crate::core::model::Project, files: &mut [crate::export::codegen::CodeFile]) {
    let Some(pubspec) = files.iter_mut().find(|f| f.path == "pubspec.yaml") else { return };
    // The library's x.y.z, the build number Mobile Deployment gives (crate::setting::app_setting::mobile_deployment::pubspec_version).
    pubspec.text = pubspec.text.lines().map(|l| match l.strip_prefix("version: ") {
        Some(old) => format!("version: {}{}", version(p), old.split_once('+').map(|(_, b)| format!("+{b}")).unwrap_or_default()),
        None => l.to_string(),
    })
        .collect::<Vec<_>>().join("\n") + "\n";
}

/// The problems the values make: a Data Type or Enum value whose type is gone (the export reads it as `dynamic`).
pub fn issues(p: &crate::core::model::Project) -> Vec<(u8, String)> {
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
pub const LABEL_ROW: f32 = 16.0;
pub const LABEL_GAP: f32 = 5.5;
pub const FIELD: f32 = 32.0;

// ------------------------------------------------------------------------------------------------ Library Values

/// The table's columns from the card's inside edge: Name, Data Type, Default Value, Nullable, Actions (captures 29-36).
pub struct Columns { pub name: f32, pub ty: f32, pub default: f32, pub default_end: f32, pub nullable: f32, pub actions_end: f32 }
pub fn columns(ix: f32, w: f32) -> Columns {
    let ty = ix + (w * 0.2346).round();
    let default = ty + (w * 0.1793).round();
    let actions_end = ix + w;
    let nullable = actions_end - 140.0;
    Columns { name: ix, ty, default, default_end: nullable - 13.0, nullable, actions_end }
}
pub fn when(ms: u64) -> String {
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
