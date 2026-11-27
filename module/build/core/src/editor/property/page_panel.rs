//! The properties panel of a page (its Scaffold selected in the Widget Tree), as FlutterFlow Studio 7.2.44 draws it
//! (evidence/parite/proprietes/flutterflow/01-page): the Page Parameters / Route Settings / Page Imports cards above
//! the panel, each unfolding in place; the head (« Scaffold » and its ID, the page's name with its checks, Duplicate,
//! Delete and its dialog, the description); and the properties: Visibility (Opacity), Page (Scaffold) Properties,
//! Nav Bar Item Properties and Additional Flutter Properties, with the search that keeps the rows it finds.
use crate::studio::Editing;
use crate::core::model::*;
use ecolor::Color32;

/// The cards' fill above the panel and the dark fill of its buttons and fields (sampled on 102-page-parameters).
pub const HEAD_FILL: Color32 = Color32::from_rgb(0x23, 0x28, 0x2E);
pub const DARK: Color32 = Color32::from_rgb(0x15, 0x18, 0x1B);
pub const CARD_EDGE: Color32 = Color32::from_rgb(0x2D, 0x33, 0x3A);
pub const RULE: Color32 = Color32::from_rgb(0x1A, 0x1D, 0x22);
/// A focused field's edge in the panel.
pub const FOCUS_EDGE: Color32 = Color32::from_rgb(0x5F, 0x54, 0xF0);
pub const RED: Color32 = Color32::from_rgb(0xE0, 0x4F, 0x3F);
pub const ORANGE: Color32 = Color32::from_rgb(0xEC, 0x8E, 0x2C);
/// The text found by the search (96-recherche-color: « Color » in orange).
pub const FOUND: Color32 = Color32::from_rgb(0xEE, 0x8B, 0x60);
pub const VARIABLE: Color32 = Color32::from_rgb(221, 151, 109);
pub const ACCENT: Color32 = Color32::from_rgb(0x4B, 0x39, 0xEF);
/// Row labels (13, muted) and the panel's own text.
pub const LABEL: f32 = 13.0;

pub const PENCIL: char = '\u{e1f9}';
pub const MINUS: char = '\u{e11c}';
pub const PLUS: char = '\u{e13d}';
pub const TRASH: char = '\u{e18e}';
pub const CHEVRON_DOWN: char = '\u{e06d}';
pub const CHEVRON_UP: char = '\u{e070}';
pub const COPY: char = '\u{e09e}';
pub const COPY_PLUS: char = '\u{e3fd}';
pub const X: char = '\u{e1b2}';
pub const MAXIMIZE: char = '\u{e113}';
pub const CHECK: char = '\u{e06c}';

/// Whether a row labelled `label` shows for the search `q`.
pub fn shows(q: &str, label: &str) -> bool { q.is_empty() || label.to_lowercase().contains(&q.to_lowercase()) }

// ---------------------------------------------------------------- the cards above the panel

/// What the cards above the panel hold while they are open: which are, the parameters and imports being edited.
#[derive(Clone, Default)]
pub struct Cards {
    pub open: [bool; 3],
    /// The parameters being edited (None: none changed) and which of their cards are folded.
    pub params: Option<Vec<Variable>>,
    pub folded: Vec<bool>,
    /// The imports being added (None: none).
    pub imports: Option<Vec<String>>,
    pub focus_param: bool,
    pub focus_import: bool,
}

/// The page's imports as the original lists them (114-page-imports): its own, then the packages it uses.
pub fn default_imports() -> Vec<String> {
    let n = &crate::export::codegen::Names::STANDARD;
    [n.theme_file, n.util_file, n.widgets_file].iter().map(|f| format!("import '{}';", n.support_import(f)))
        .chain(["import 'dart:ui';", "import 'package:flutter/material.dart';", "import 'package:google_fonts/google_fonts.dart';",
            "import 'package:provider/provider.dart';"].map(String::from)).collect()
}

/// An import line as the original checks it: « import '…'; » or « import "…"; » with an optional « as x ».
pub fn import_error(line: &str) -> Option<&'static str> {
    let s = line.trim();
    if s.is_empty() { return Some("Import statement cannot be empty"); }
    let Some(rest) = s.strip_prefix("import ") else { return Some("Invalid Dart import syntax") };
    let rest = rest.trim();
    let quote = rest.chars().next().filter(|c| *c == '\'' || *c == '"');
    let Some(q) = quote else { return Some("Invalid Dart import syntax") };
    let Some(end) = rest[1..].find(q) else { return Some("Invalid Dart import syntax") };
    let uri = &rest[1..1 + end];
    let tail = rest[2 + end..].trim();
    let tail_ok = tail == ";" || tail.strip_prefix("as ").and_then(|t| t.strip_suffix(';')).is_some_and(|a| {
        let a = a.trim(); !a.is_empty() && a.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    });
    if uri.is_empty() || !tail_ok { return Some("Invalid Dart import syntax"); }
    None
}

/// A route as the original keeps it: letters, digits, « _ » and « - » only (« second page! » → « secondpage »).
pub fn clean_route(s: &str) -> String {
    s.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-' || *c == '/').collect()
}

/// The page parameters' types in the original's order (105-parametre-type-liste), with their glyphs.
pub fn parameter_types(project: &Project) -> Vec<(String, VarType, &'static str)> {
    use VarType::*;
    let mut out: Vec<(std::string::String, VarType, &'static str)> = [
        ("Integer", Integer, "#"), ("Double", Double, "%"), ("String", String, "T"), ("ImagePath", ImagePath, "\u{e0f6}"),
        ("VideoPath", VideoPath, "\u{e1a5}"), ("AudioPath", AudioPath, "\u{e55a}"), ("Boolean", Boolean, "\u{e18b}"), ("Color", Color, "\u{e1dd}"),
        ("DocumentReference", DocumentReference, "\u{e0ad}"), ("Document", Document, "\u{e0ad}"), ("DateTime", DateTime, "\u{e087}"),
        ("JSON", Json, "{}"), ("TimestampRange", TimestampRange, "\u{e2bd}"), ("LatLng", LatLng, "\u{e111}"), ("GooglePlace", GooglePlace, "\u{e468}"),
        ("Enum", Enum, "{}"), ("Data Type", DataType, "{}"), ("Uploaded File (Bytes)", UploadedFile, "\u{e32a}"),
        ("Custom Class", CustomClass, "<>"), ("Custom Enum", CustomEnum, "<>"),
    ].into_iter().map(|(n, t, g): (&str, VarType, &'static str)| (n.to_string(), t, g)).collect();
    let _ = project;
    out.dedup_by(|a, b| a.0 == b.0);
    out
}

pub fn type_label(v: &Variable, types: &[(String, VarType, &'static str)]) -> Option<String> {
    types.iter().find(|(_, t, _)| *t == v.ty).map(|(n, _, _)| n.clone())
}

/// A new page parameter: no name, its type to choose (`data_type` « __unset »), required.
pub fn new_parameter() -> Variable {
    Variable { name: String::new(), ty: VarType::String, is_list: false, default: String::new(), persisted: false,
        data_type: "__unset".into(), required: true, description: String::new(), action_args: vec![] }
}

/// Whether the parameters can be saved: each named as a Dart identifier, once, with a type.
pub fn parameters_valid(params: &[Variable]) -> bool {
    let mut seen = std::collections::HashSet::new();
    params.iter().all(|v| {
        let n = v.name.trim();
        !n.is_empty() && n.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            && v.data_type != "__unset" && seen.insert(n.to_string())
    })
}

// ---------------------------------------------------------------- the head of the panel

/// The name a page's field keeps of what is typed: letters, digits and « _ » (« 1 page » → « 1page »).
pub fn clean_name(s: &str) -> String { s.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').collect() }

/// The original's check of a page name (122-…124-): empty, a digit first, a name another page or component has.
pub fn name_error(project: &Project, name: &str, page: u64) -> Option<String> {
    if name.is_empty() { return Some("Name cannot be empty".into()); }
    if name.starts_with(|c: char| c.is_ascii_digit()) { return Some("First character can't be number".into()); }
    let taken = project.pages.iter().any(|p| p.id != page && p.name.eq_ignore_ascii_case(name))
        || project.components.iter().any(|c| c.name.eq_ignore_ascii_case(name));
    if taken { return Some(format!("Name \"{name}\" already in use")); }
    crate::core::document_names::rename_error(project, name, Editing::Page(page))
}

// ---------------------------------------------------------------- the properties

/// The rows of the page's properties, for the search (a section shows when its title or one of its rows matches).
pub const VISIBILITY_ROWS: &str = "Opacity\nAdd Animated Opacity";
pub const SCAFFOLD_ROWS: &str = "Background Color\nSafe Area\nHide Keyboard on Tap\nExclude Background Dismiss from Accessibility\nDisable Android Back Button\nDisable Resize To Avoid Bottom Inset";
pub const NAV_ROWS: &str = "Show on Nav Bar\nLabel\nNav Bar Icon\nIcon Size\nDifferent Active Icon\nActive Icon";

/// The tooltips of the page's switches (App strings; 33-…39-hover-*).
pub const TIP_SAFE_AREA: &str = "Whether to add indentation on the page to avoid intrusions on a screen. For example, it will indent by enough to avoid the status bar at the top of the screen, if it exists.";
pub const TIP_HIDE_KEYBOARD: &str = "If checked, tapping anywhere on the page will hide the keyboard.";
pub const TIP_EXCLUDE: &str = "Removes the invisible background tap area used to dismiss the keyboard from the accessibility tree. Enable this if VoiceOver or TalkBack announces a generic container or barrier around the page.";
pub const TIP_ANDROID_BACK: &str = "Disable Android Back Button on this page.";
pub const TIP_RESIZE: &str = "If checked, this helps to avoid the onscreen keyboard from changing the size of the Scaffold when it appears.";
pub const TIP_FLUTTER: &str = "Pass parameters to the underlying Flutter widget that are not available in this panel. Write them as named arguments on the highlighted lines, one per line, as \"name: value,\". The ... line stands for the properties FullApp already sets on the widget.\n\nAdditional Flutter properties are applied in generated code and Test Mode, but are not shown on the canvas.";

/// Whether a section titled `title` with `rows` shows for the search `q`, and the query its rows filter on (none when
/// the title matched).
pub fn section_query(q: &str, title: &str, rows: &str) -> Option<String> {
    if q.is_empty() || shows(q, title) { return Some(String::new()); }
    rows.lines().any(|r| shows(q, r)).then(|| q.to_string())
}

/// The page's extra Scaffold arguments as they go into its code: each non-empty line, ended by a comma.
pub fn extra_arguments(extra: &str) -> Vec<String> {
    extra.lines().map(str::trim).filter(|l| !l.is_empty()).map(|l| if l.ends_with(',') { l.to_string() } else { format!("{l},") }).collect()
}
