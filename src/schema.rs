//! The rest of the left rail, as the original has it: Data Schema (Data Types and Enums), App Values (App State
//! and Environment Values), API Calls, App Events, AI Agents and Test Pilot. Texts, limits and rules come from
//! the original's program (see MECHANICS.md, "Left rail sections").

use crate::app::*;
use crate::model::*;
use egui::{vec2, Color32, RichText, Stroke, Ui};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

// ---------------------------------------------------------------- data

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct KeyValue {
    pub key: String,
    pub value: String,
}

fn kv(k: &str, v: &str) -> KeyValue {
    KeyValue { key: k.into(), value: v.into() }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ApiVariable {
    pub name: String,
    pub ty: VarType,
    pub is_list: bool,
    pub default: String,
    /// Value used by "Test API Call".
    pub test: String,
}

impl Default for ApiVariable {
    fn default() -> Self {
        ApiVariable { name: String::new(), ty: VarType::String, is_list: false, default: String::new(), test: String::new() }
    }
}

pub const API_METHODS: [&str; 6] = ["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD"];
pub const BODY_TYPES: [&str; 5] = ["JSON", "Text", "X-WWW-FORM-URL-ENCODED", "Multipart", "None"];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ApiCall {
    pub name: String,
    /// API group name; empty when the call is on its own.
    pub group: String,
    pub method: String,
    pub url: String,
    pub headers: Vec<KeyValue>,
    pub query: Vec<KeyValue>,
    pub body_type: String,
    pub body: String,
    pub variables: Vec<ApiVariable>,
    /// Named JSON paths of the response ("Selected").
    pub json_paths: Vec<KeyValue>,
    pub private: bool,
    pub cache: bool,
    pub decode_json: bool,
    pub escape: bool,
    /// "Process Streaming Response" (Advanced Settings; strings 0x1f698, help 0x4add): the endpoint answers with a
    /// stream of Server-Sent Events, which the API Call action processes with its Streaming Response Actions.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub streaming: bool,
    /// The Data Type its response is parsed into (Settings › Best practices › Typed data): the export writes
    /// `<Name>Call.dataType(response)`; empty: the response is only read through its JSON paths.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub response_data_type: String,
}

impl Default for ApiCall {
    fn default() -> Self {
        ApiCall {
            name: String::new(),
            group: String::new(),
            method: "GET".into(),
            url: String::new(),
            headers: vec![],
            query: vec![],
            body_type: "JSON".into(),
            body: String::new(),
            variables: vec![],
            json_paths: vec![],
            private: false,
            cache: false,
            decode_json: true,
            escape: true,
            streaming: false,
            response_data_type: String::new(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ApiGroup {
    pub name: String,
    pub base_url: String,
    pub headers: Vec<KeyValue>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppEvent {
    pub name: String,
    /// "LOCAL" (pages and components listen) or "GLOBAL" (one handler for the whole app).
    pub scope: String,
    pub description: String,
    /// Data type sent with the event; empty for none.
    pub data_type: String,
    pub nullable: bool,
    /// GLOBAL: the action block that handles it.
    pub handler: String,
    /// GLOBAL: wait for the handler before the next event.
    pub wait: bool,
}

impl Default for AppEvent {
    fn default() -> Self {
        AppEvent { name: String::new(), scope: "LOCAL".into(), description: String::new(), data_type: String::new(), nullable: true, handler: String::new(), wait: true }
    }
}

pub const PROVIDERS: [&str; 3] = ["OPENAI", "ANTHROPIC", "GOOGLE"];
pub const RESPONSE_TYPES: [&str; 3] = ["TEXT", "MARKDOWN", "JSON"];

pub fn provider_label(p: &str) -> &'static str {
    match p {
        "ANTHROPIC" => "Anthropic",
        "GOOGLE" => "Google",
        _ => "OpenAI",
    }
}

/// Models offered per provider (ids from the original's text where it names them).
pub fn provider_models(p: &str) -> &'static [&'static str] {
    match p {
        "ANTHROPIC" => &["claude-opus-4-20250514", "claude-sonnet-4-20250514", "claude-3-5-haiku-latest"],
        "GOOGLE" => &["gemini-2.5-flash", "gemini-2.5-flash-lite", "gemini-3.1-pro"],
        _ => &["gpt-4.1", "gpt-4.1-mini", "gpt-5.4-nano"],
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AiAgent {
    pub name: String,
    pub description: String,
    pub provider: String,
    pub model: String,
    pub system_message: String,
    /// Preloaded Messages: key is the role (user or assistant).
    pub preloaded: Vec<KeyValue>,
    pub temperature: f32,
    pub top_p: f32,
    pub max_tokens: u32,
    pub response_type: String,
    pub image: bool,
    pub audio: bool,
    pub video: bool,
    pub pdf: bool,
}

impl Default for AiAgent {
    fn default() -> Self {
        AiAgent {
            name: String::new(),
            description: String::new(),
            provider: "OPENAI".into(),
            model: "gpt-4.1".into(),
            system_message: "You are a helpful assistant.".into(),
            preloaded: vec![],
            temperature: 1.0,
            top_p: 1.0,
            max_tokens: 4096,
            response_type: "TEXT".into(),
            image: false,
            audio: false,
            video: false,
            pdf: false,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EnumDef {
    pub name: String,
    pub values: Vec<String>,
    /// Data Schema folder; empty for none.
    pub folder: String,
}

pub const ENVIRONMENTS: [&str; 2] = ["Production", "Development"];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EnvValue {
    pub name: String,
    pub ty: VarType,
    pub private: bool,
    /// One value per environment, in the order of ENVIRONMENTS.
    pub values: Vec<String>,
}

impl Default for EnvValue {
    fn default() -> Self {
        EnvValue { name: String::new(), ty: VarType::String, private: false, values: vec![String::new(); ENVIRONMENTS.len()] }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PilotTest {
    pub name: String,
    /// What to test, in plain words; parameters are used as {{name}}.
    pub description: String,
    pub params: Vec<KeyValue>,
    pub disabled: bool,
    /// Page id, or None for the project's default route.
    pub entry_page: Option<u64>,
    pub expected_outcome: String,
    pub restart_before_test: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TestGroup {
    pub name: String,
    pub description: String,
    pub tests: Vec<PilotTest>,
}

// ---------------------------------------------------------------- rules

/// Original appEventNameValidator 0x1791c74 and validAppEventCharacters 0x1791e50.
pub fn event_name_error(name: &str, others: &[String]) -> Option<String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Some("App event name cannot be empty".into());
    }
    let length = trimmed.encode_utf16().count();
    if length < 2 {
        return Some("App event name must be at least 2 characters long".into());
    }
    if length > 50 {
        return Some("App event name must be at most 50 characters long".into());
    }
    if name != trimmed {
        return Some("App event name cannot start or end with spaces".into());
    }
    if name.contains("  ") {
        return Some("App event name cannot contain consecutive spaces".into());
    }
    if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == ' ') {
        return Some("App event name contains invalid characters. Only letters, numbers, underscores, and single spaces are allowed".into());
    }
    if others.iter().any(|o| o.eq_ignore_ascii_case(name)) {
        return Some(format!("Duplicate app event name: {name}"));
    }
    None
}

/// Names an enum can't take: Dart's built-in types and keywords (the original refuses some with
/// "Enum cannot be named \"…\"", 0x3f974e0; this list is estimated).
const RESERVED: &[&str] = &[
    "String", "int", "double", "bool", "num", "List", "Map", "Set", "Object", "dynamic", "Color", "DateTime", "Enum", "Type", "Function", "Future", "Stream",
    "Widget", "enum", "class", "void", "null", "true", "false", "var", "final", "const", "new", "this", "super", "switch", "case", "default", "if", "else",
    "for", "while", "do", "return", "in", "is", "as",
];

fn is_identifier(s: &str) -> bool {
    let mut c = s.chars();
    matches!(c.next(), Some(f) if f.is_ascii_alphabetic() || f == '_') && c.all(|x| x.is_ascii_alphanumeric() || x == '_')
}

pub fn enum_error(e: &EnumDef, all: &[EnumDef]) -> Option<String> {
    if e.name.trim().is_empty() {
        return Some("Enum name cannot be empty".into());
    }
    if !is_identifier(&e.name) {
        return Some("Enum names use letters, numbers and underscores and start with a letter".into());
    }
    if RESERVED.contains(&e.name.as_str()) {
        return Some(format!("Enum cannot be named \"{}\"", e.name));
    }
    if all.iter().filter(|o| o.name == e.name).count() > 1 {
        return Some(format!("Duplicate enum name: {}", e.name));
    }
    if e.values.is_empty() {
        return Some("Add at least one value".into());
    }
    for (i, v) in e.values.iter().enumerate() {
        if !is_identifier(v) {
            return Some(format!("\"{v}\" isn't a valid value name"));
        }
        if e.values[..i].contains(v) {
            return Some(format!("Duplicate enum value: {v}"));
        }
    }
    None
}

/// `[name]` placeholders in API URLs, headers and bodies are replaced by variable values.
/// `text` with each `{{env.<name>}}` replaced by that environment value in the active environment.
pub fn env_text(p: &Project, text: &str) -> String {
    let mut out = text.to_string();
    let env = env_name(&p.current_env);
    let k = crate::project_settings::environments(p).iter().position(|e| e == env).unwrap_or(0);
    for v in &p.env_values {
        out = out.replace(&format!("{{{{env.{}}}}}", v.name), v.values.get(k).map(String::as_str).unwrap_or(""));
    }
    out
}

pub fn fill_vars(text: &str, vars: &[(String, String)]) -> String {
    let mut out = text.to_string();
    for (k, v) in vars {
        out = out.replace(&format!("[{k}]"), v);
    }
    out
}

fn url_encode(s: &str) -> String {
    let mut o = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~[]".contains(&b) {
            o.push(b as char);
        } else {
            o.push_str(&format!("%{b:02X}"));
        }
    }
    o
}

/// The full address of a call: its group's base URL, the call's URL and its query parameters.
pub fn full_url(call: &ApiCall, group: Option<&ApiGroup>, vars: &[(String, String)]) -> String {
    let mut url = match group {
        Some(g) => format!("{}{}", g.base_url.trim_end_matches('/'), if call.url.starts_with('/') || call.url.is_empty() { call.url.clone() } else { format!("/{}", call.url) }),
        None => call.url.clone(),
    };
    url = fill_vars(&url, vars);
    let q: Vec<String> = call.query.iter().filter(|q| !q.key.is_empty()).map(|q| format!("{}={}", url_encode(&q.key), url_encode(&fill_vars(&q.value, vars)))).collect();
    if !q.is_empty() {
        url.push(if url.contains('?') { '&' } else { '?' });
        url.push_str(&q.join("&"));
    }
    url
}

/// JSON paths worth naming in a response ("Recommended"): `$.key`, `$.list[:].key`, up to 4 levels deep.
pub fn recommend_paths(v: &serde_json::Value) -> Vec<(String, String)> {
    fn short(x: &serde_json::Value) -> String {
        let s = x.to_string();
        if s.chars().count() > 40 {
            format!("{}…", s.chars().take(40).collect::<String>())
        } else {
            s
        }
    }
    fn walk(v: &serde_json::Value, path: String, depth: usize, out: &mut Vec<(String, String)>) {
        if out.len() >= 60 || depth > 4 {
            return;
        }
        match v {
            serde_json::Value::Object(m) => {
                for (k, x) in m {
                    let p = format!("{path}.{k}");
                    let sample = match x {
                        serde_json::Value::Array(a) => format!("list ({})", a.len()),
                        serde_json::Value::Object(_) => "object".into(),
                        other => short(other),
                    };
                    out.push((p.clone(), sample));
                    walk(x, p, depth + 1, out);
                }
            }
            serde_json::Value::Array(a) => {
                if let Some(first) = a.first() {
                    walk(first, format!("{path}[:]"), depth + 1, out);
                }
            }
            _ => {}
        }
    }
    let mut out = vec![];
    walk(v, "$".into(), 0, &mut out);
    out
}

/// Reads a JSON path (`$.a.b`, `$.list[0]`, `$.list[:].name`) from a value.
pub fn eval_path(v: &serde_json::Value, path: &str) -> Option<serde_json::Value> {
    let p = path.trim().strip_prefix('$')?;
    let mut cur = vec![v.clone()];
    let mut list = false;
    let mut rest = p;
    while !rest.is_empty() {
        if let Some(r) = rest.strip_prefix('.') {
            let end = r.find(['.', '[']).unwrap_or(r.len());
            let key = &r[..end];
            cur = cur.into_iter().filter_map(|x| x.get(key).cloned()).collect();
            rest = &r[end..];
        } else if let Some(r) = rest.strip_prefix('[') {
            let end = r.find(']')?;
            let idx = &r[..end];
            if idx == ":" || idx == "*" {
                list = true;
                cur = cur.into_iter().flat_map(|x| x.as_array().cloned().unwrap_or_default()).collect();
            } else {
                let n: usize = idx.parse().ok()?;
                cur = cur.into_iter().filter_map(|x| x.get(n).cloned()).collect();
            }
            rest = &r[end + 1..];
        } else {
            return None;
        }
    }
    if list {
        Some(serde_json::Value::Array(cur))
    } else {
        cur.into_iter().next()
    }
}

// ---------------------------------------------------------------- editor state

#[derive(Clone, Default)]
pub struct ApiResult {
    pub running: bool,
    pub status: Option<u16>,
    pub millis: u64,
    pub body: String,
    pub error: String,
    pub url: String,
}

#[derive(Default)]
pub struct SchemaUi {
    pub api_open: Option<usize>,
    pub api_tab: usize,
    pub api_query: String,
    pub api_result: Arc<Mutex<ApiResult>>,
    pub group_open: Option<usize>,
    pub event_sel: usize,
    pub event_query: String,
    pub event_delete: Option<usize>,
    pub agent_open: Option<usize>,
    pub test_sel: Option<(usize, usize)>,
    /// Groups, project parameters, run history, legacy automated tests.
    pub pilot_page: usize,
    pub pilot_group: usize,
    pub theme_editor: Option<crate::model::WidgetTheme>,
    pub theme_preview_dark: bool,
    pub enum_sel: usize,
    pub schema_tab: usize,
    pub schema_query: String,
    pub values_tab: usize,
    pub values_search: String,
    pub theme_search: String,
    pub theme_dark: bool,
    pub collection_sel: usize,
    pub collection_query: String,
    pub code_sel: usize,
    pub code_search: String,
    pub code_tab: usize,
    pub cloud_package_open: bool,
    pub code_return: Option<crate::actions::FlowEditor>,
    /// "New Folder Name..." being typed in the Data Schema.
    pub new_folder: Option<String>,
    /// Selected section of the App Settings page.
    pub settings_sel: usize,
    pub settings_search: String,
    pub settings_tabs: std::collections::HashMap<String, usize>,
    pub walkthrough_preview: usize,
    pub skills: crate::skills::SkillsUi,
}

// ---------------------------------------------------------------- small widgets

pub(crate) fn tabs(ui: &mut Ui, sel: &mut usize, names: &[&str]) {
    ui.horizontal(|ui| {
        for (i, n) in names.iter().enumerate() {
            let on = *sel == i;
            let b = egui::Button::new(RichText::new(*n).size(12.5).color(if on { Color32::WHITE } else { TEXT })).fill(if on { ACCENT } else { PANEL2 }).corner_radius(6.0);
            if ui.add(b).clicked() {
                *sel = i;
            }
        }
    });
    ui.add_space(6.0);
}

pub(crate) fn boxed(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    egui::Frame::new().fill(PANEL2).stroke(Stroke::new(1.0, BORDER)).corner_radius(8).inner_margin(egui::Margin::same(8)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui);
    });
}

pub(crate) fn error_text(ui: &mut Ui, e: &str) {
    ui.label(RichText::new(format!("⚠ {e}")).color(RED).size(12.0));
}

/// Rows of key / value pairs with delete buttons and an add button.
pub(crate) fn kv_rows(ui: &mut Ui, rows: &mut Vec<KeyValue>, key_hint: &str, value_hint: &str, add: &str) {
    let mut del = None;
    for (i, r) in rows.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut r.key).hint_text(key_hint).desired_width((ui.available_width() * 0.35).clamp(70.0, 140.0)));
            ui.add(egui::TextEdit::singleline(&mut r.value).hint_text(value_hint).desired_width((ui.available_width() - 44.0).max(60.0)));
            if ui.small_button("🗑").clicked() {
                del = Some(i);
            }
        });
    }
    if let Some(i) = del {
        rows.remove(i);
    }
    if ui.small_button(add).clicked() {
        rows.push(KeyValue::default());
    }
}

pub(crate) fn type_combo(ui: &mut Ui, id: impl std::hash::Hash, ty: &mut VarType) {
    egui::ComboBox::from_id_salt(id).width(96.0).selected_text(ty.label()).show_ui(ui, |ui| {
        for t in VarType::ALL {
            ui.selectable_value(ty, t, t.label());
        }
    });
}

// ---------------------------------------------------------------- Data Schema

/// "Data Schema" (0x3ec49b0): Data Types and Enums.
pub fn data_schema(app: &mut FlowApp, ui: &mut Ui) {
    ui.label(RichText::new("Data Schema").strong().size(15.0).color(TEXT));
    ui.add_space(4.0);
    let mut t = app.schema.schema_tab;
    tabs(ui, &mut t, &["Data Types", "Enums"]);
    app.schema.schema_tab = t;
    if t == 0 {
        crate::left::data_types(app, ui);
    } else {
        enums(app, ui);
    }
}

/// The selected enum's name and values (the original's enums_view).
pub fn enum_editor(app: &mut FlowApp, ui: &mut Ui) {
    let FlowApp { project, schema, .. } = app;
    let project = project.scope();
    if project.enums.is_empty() {
        ui.add_space((ui.available_height() / 2.0 - 150.0).max(20.0));
        ui.vertical_centered(|ui| {
            let path = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/empty-enums-reference.png");
            let (rect, _) = ui.allocate_exact_size(vec2(238.0, 200.0), egui::Sense::hover());
            crate::media::paint(ui.painter(), path, rect, ImageFit::Contain, 0.0);
            ui.label(RichText::new("No Enums Created").family(egui::FontFamily::Name("storyboard-bold".into())).size(15.0));
            ui.add_space(18.0);
            if ui.add(egui::Button::new("+ Create New Enum").fill(ACCENT).min_size(vec2(170.0, 32.0))).clicked() {
                project.enums.push(EnumDef { name: "Status1".into(), ..Default::default() });
                schema.enum_sel = 0;
            }
        });
        return;
    }
    let i = schema.enum_sel.min(project.enums.len() - 1);
    enum_body(ui, project, schema, i);
}

fn enums(app: &mut FlowApp, ui: &mut Ui) {
    let FlowApp { project, schema, .. } = app;
    let project = project.scope();
    ui.horizontal(|ui| {
        ui.label(RichText::new("Enums").strong().size(14.0));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("+ Create").clicked() {
                let n = project.enums.len() + 1;
                project.enums.push(EnumDef { name: format!("Status{n}"), values: vec!["active".into(), "inactive".into()], ..Default::default() });
                schema.enum_sel = project.enums.len() - 1;
            }
        });
    });
    ui.label(RichText::new("A fixed set of named values, such as a status. Use them as the type of a field, an app state value or a page state value.").color(MUTED).size(12.0));
    ui.add_space(6.0);
    if project.enums.is_empty() {
        ui.label(RichText::new("No enums yet.").color(MUTED));
        return;
    }
    ui.horizontal_wrapped(|ui| {
        for (i, e) in project.enums.iter().enumerate() {
            let bad = enum_error(e, &project.enums).is_some();
            if ui.selectable_label(schema.enum_sel == i, RichText::new(&e.name).color(if bad { RED } else { TEXT })).clicked() {
                schema.enum_sel = i;
            }
        }
    });
    ui.separator();
    let i = schema.enum_sel.min(project.enums.len() - 1);
    enum_body(ui, project, schema, i);
}

fn enum_body(ui: &mut Ui, project: &mut Project, schema: &mut SchemaUi, i: usize) {
    let err = enum_error(&project.enums[i], &project.enums);
    let mut remove = false;
    {
        let e = &mut project.enums[i];
        ui.horizontal(|ui| {
            ui.label("Enum Name");
            ui.text_edit_singleline(&mut e.name);
            if ui.small_button("🗑").on_hover_text("Delete enum").clicked() {
                remove = true;
            }
        });
        if let Some(err) = &err {
            error_text(ui, err);
        }
        ui.add_space(4.0);
        ui.label(RichText::new("Values").strong().size(13.0));
        let mut del = None;
        let mut up = None;
        let n = e.values.len();
        for (k, v) in e.values.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{}", k + 1)).color(MUTED).size(12.0));
                ui.add(egui::TextEdit::singleline(v).desired_width((ui.available_width() - 90.0).max(60.0)));
                if k > 0 && ui.small_button("↑").on_hover_text("Move up").clicked() {
                    up = Some(k);
                }
                if n > 1 && ui.small_button("🗑").clicked() {
                    del = Some(k);
                }
            });
        }
        if let Some(k) = up {
            e.values.swap(k, k - 1);
        }
        if let Some(k) = del {
            e.values.remove(k);
        }
        if ui.button("+ Add Value").clicked() {
            e.values.push(format!("value{}", e.values.len() + 1));
        }
    }
    if remove {
        project.enums.remove(i);
        schema.enum_sel = 0;
    }
}

// ---------------------------------------------------------------- App Values

/// App State and Environment Values ("Environment Values", 0x4238540).
pub fn app_values(app: &mut FlowApp, ui: &mut Ui) {
    let mut t = app.schema.values_tab;
    tabs(ui, &mut t, &["App State", "Environment Values"]);
    app.schema.values_tab = t;
    if t == 0 {
        crate::left::app_state(app, ui);
    } else {
        env_values(app, ui);
    }
}

pub fn env_name(cur: &str) -> &str {
    if cur.is_empty() {
        ENVIRONMENTS[0]
    } else {
        cur
    }
}

pub(crate) fn env_values(app: &mut FlowApp, ui: &mut Ui) {
    let project = app.project.scope();
    let environments = crate::project_settings::environments(project);
    ui.horizontal(|ui| {
        ui.label(RichText::new("Environment Values").strong().size(14.0));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("+ Add").clicked() {
                let n = project.env_values.len() + 1;
                project.env_values.push(EnvValue { name: format!("value{n}"), ..Default::default() });
            }
        });
    });
    ui.label(RichText::new("Values that change with the environment, such as an API address for Production and one for Development.").color(MUTED).size(12.0));
    ui.horizontal(|ui| {
        ui.label(RichText::new("Current environment").color(MUTED).size(12.0));
        let cur = env_name(&project.current_env).to_string();
        egui::ComboBox::from_id_salt("cur_env").selected_text(cur).show_ui(ui, |ui| {
            for e in &environments {
                ui.selectable_value(&mut project.current_env, e.to_string(), e);
            }
        });
    });
    ui.add_space(6.0);
    if project.env_values.is_empty() {
        ui.label(RichText::new("No environment values yet.").color(MUTED));
        return;
    }
    let mut del = None;
    egui::ScrollArea::vertical().id_salt("env_vals").show(ui, |ui| {
        for (i, v) in project.env_values.iter_mut().enumerate() {
            v.values.resize(environments.len(), String::new());
            boxed(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut v.name).desired_width(120.0));
                    type_combo(ui, ("env_ty", i), &mut v.ty);
                    ui.checkbox(&mut v.private, "Private").on_hover_text(
                        "Private values are excluded from the compiled application code and remain hidden from end users. However, if used in a private API call, the value may appear in the generated cloud function code.",
                    );
                    if ui.small_button("🗑").clicked() {
                        del = Some(i);
                    }
                });
                for (k, e) in environments.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(e).color(MUTED).size(12.0));
                        ui.add(egui::TextEdit::singleline(&mut v.values[k]).password(v.private).desired_width(f32::INFINITY));
                    });
                }
            });
            ui.add_space(4.0);
        }
    });
    if let Some(i) = del {
        project.env_values.remove(i);
    }
}

// ---------------------------------------------------------------- API Calls

const IMPORT_API: &str = "import_api_definitions";

/// "Import API Definitions": a Swagger / OpenAPI file's paths become API calls.
fn import_api_dialog(project: &mut Project, ctx: &egui::Context) {
    let key = egui::Id::new(IMPORT_API);
    let Some(mut message) = ctx.data(|d| d.get_temp::<String>(key)) else { return };
    let mut close = false;
    let mut picked = None;
    let dropped: Vec<std::path::PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect());
    if let Some(path) = dropped.into_iter().next() { picked = Some(path); }
    let frame = egui::Frame::new().fill(crate::app::PANEL).stroke(egui::Stroke::new(1.0, crate::app::BORDER)).corner_radius(12).inner_margin(egui::Margin::same(22));
    egui::Modal::new(egui::Id::new("import_api_modal")).frame(frame).show(ctx, |ui| {
        ui.set_width(556.0);
        ui.label(RichText::new("Import API Definitions").strong().size(15.0));
        ui.add_space(4.0);
        ui.label(RichText::new("Upload a Swagger or OpenAPI file to add your first API calls.").size(13.0).color(MUTED));
        ui.add_space(8.0);
        let (zone, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 276.0), egui::Sense::hover());
        ui.painter().rect(zone, 10, egui::Color32::from_rgb(0x23, 0x28, 0x30),
            egui::Stroke::new(1.0, egui::Color32::from_rgb(0x2E, 0x33, 0x3B)), egui::StrokeKind::Inside);
        let icon_box = egui::Rect::from_center_size(zone.center() - egui::vec2(0.0, 47.0), egui::vec2(34.0, 34.0));
        ui.painter().rect(icon_box, 8, egui::Color32::from_rgb(0x16, 0x18, 0x1B),
            egui::Stroke::new(1.0, egui::Color32::from_rgb(0x2E, 0x33, 0x3B)), egui::StrokeKind::Inside);
        ui.painter().text(icon_box.center(), egui::Align2::CENTER_CENTER, "\u{e26e}",
            egui::FontId::new(20.0, egui::FontFamily::Name("material".into())), crate::app::TEXT);
        ui.painter().text(zone.center() - egui::vec2(0.0, 4.0), egui::Align2::CENTER_CENTER, "Drag and drop your API definition", egui::FontId::new(13.0, crate::render::bold_family()), crate::app::TEXT);
        ui.painter().text(zone.center() + egui::vec2(0.0, 29.0), egui::Align2::CENTER_CENTER, "Swagger or OpenAPI, as .json, .yaml or .yml", egui::FontId::proportional(12.5), MUTED);
        let browse = egui::Rect::from_center_size(zone.center() + egui::vec2(0.0, 59.0), egui::vec2(124.0, 30.0));
        let mut browse_job = egui::text::LayoutJob::default();
        browse_job.append("\u{e2a3}", 0.0, egui::TextFormat::simple(
            egui::FontId::new(14.0, egui::FontFamily::Name("material".into())), crate::app::TEXT));
        browse_job.append("  Browse files", 0.0, egui::TextFormat::simple(
            egui::FontId::new(13.0, egui::FontFamily::Name("storyboard".into())), crate::app::TEXT));
        if ui.put(browse, egui::Button::new(browse_job).corner_radius(6)).clicked() {
            picked = crate::file_dialog::FileDialog::new().add_filter("API definition", &["json", "yaml", "yml"]).pick_file();
        }
        ui.add_space(14.0);
        egui::Frame::new().fill(egui::Color32::from_rgb(0x1A, 0x1D, 0x2E)).stroke(egui::Stroke::new(1.0, crate::app::ACCENT.gamma_multiply(0.7)))
            .corner_radius(8).inner_margin(egui::Margin::symmetric(12, 9)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new("\u{e4d2}").family(egui::FontFamily::Name("material".into())).size(17.0).color(crate::app::ACCENT_HI));
                ui.vertical(|ui| {
                    ui.label(RichText::new("Import your first API calls").strong().size(13.0));
                    ui.label(RichText::new(if message.is_empty() { "Upload a file to add its API calls to this project." } else { message.as_str() }).size(12.5).color(MUTED));
                });
            });
        });
        ui.add_space(22.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(egui::Button::new("Cancel").corner_radius(6).min_size(egui::vec2(86.0, 30.0))).clicked() { close = true; }
        });
    });
    if let Some(path) = picked {
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        // JSON or YAML, as the original reads them ("Swagger or OpenAPI, as .json, .yaml or .yml").
        match crate::yaml_edit::to_json(&text) {
            Ok(spec) => {
                let base = spec.pointer("/servers/0/url").and_then(|v| v.as_str()).map(str::to_string)
                    .or_else(|| spec.get("host").and_then(|h| h.as_str()).map(|h| format!("https://{h}{}", spec.get("basePath").and_then(|b| b.as_str()).unwrap_or(""))))
                    .unwrap_or_default();
                let mut added = 0;
                if let Some(paths) = spec.get("paths").and_then(|p| p.as_object()) {
                    for (route, methods) in paths {
                        for (method, op) in methods.as_object().into_iter().flatten() {
                            if !["get", "post", "put", "patch", "delete"].contains(&method.as_str()) { continue; }
                            let name = op.get("operationId").and_then(|o| o.as_str()).map(str::to_string)
                                .unwrap_or_else(|| format!("{method}{}", route.replace(['/', '{', '}', '-'], "_")));
                            project.api_calls.push(ApiCall { name, method: method.to_uppercase(), url: format!("{base}{route}"), ..Default::default() });
                            added += 1;
                        }
                    }
                }
                if added > 0 { close = true; } else { message = "No API calls were found in this file.".into(); }
            }
            Err(_) => message = "Unable to read this Swagger file. Try a valid JSON or YAML file.".into(),
        }
    }
    if close || ctx.input(|i| i.key_pressed(egui::Key::Escape)) { ctx.data_mut(|d| d.remove::<String>(key)); } else { ctx.data_mut(|d| d.insert_temp(key, message)); }
}

/// "API Calls" (0x3e2aef0): calls and API groups.
pub fn api_calls(app: &mut FlowApp, ui: &mut Ui) {
    let FlowApp { project, schema, .. } = app;
    let project = project.scope();
    // "+" reads "Add API call or group": Create API Group, Create API Call (panels/09-api).
    let add = crate::workspace::nav_header_tip(ui, "API Calls", "Add API call or group");
    egui::Popup::menu(&add).show(|ui| {
                if crate::workspace::menu_item(ui, '\u{e2a3}', "Create API Group", TEXT).clicked() {
                    let n = project.api_groups.len() + 1;
                    project.api_groups.push(ApiGroup { name: format!("NewGroup{n}"), ..Default::default() });
                    schema.group_open = Some(project.api_groups.len() - 1);
                    schema.api_open = None;
                    ui.close();
                }
                if crate::workspace::menu_item(ui, '\u{e050}', "Create API Call", TEXT).clicked() {
                    let n = project.api_calls.len() + 1;
                    project.api_calls.push(ApiCall { name: format!("NewApiCall{n}"), ..Default::default() });
                    schema.api_open = Some(project.api_calls.len() - 1);
                    schema.group_open = None;
                    schema.api_tab = 0;
                    ui.close();
                }
    });
    // "Import OpenAPI" left of "+" (panels/09-api/hover-import, 02-import).
    let import_rect = egui::Rect::from_min_size(add.rect.min - egui::vec2(36.0, 0.0), egui::vec2(28.0, 32.0));
    if ui.put(import_rect, egui::Button::new(RichText::new("\u{e26a}").family(egui::FontFamily::Name("material".into())).size(19.0).color(MUTED)).frame(false)).on_hover_text("Import OpenAPI").clicked() {
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(IMPORT_API), String::new()));
    }
    import_api_dialog(project, ui.ctx());
    crate::left::search_box(ui, &mut schema.api_query, "Search API calls...");
    ui.add_space(6.0);
    if project.api_calls.is_empty() && project.api_groups.is_empty() {
        return;
    }
    let q = schema.api_query.to_lowercase();
    let mut action: Option<(&str, usize)> = None;
    let mut rows: Vec<(Option<usize>, usize)> = project.api_calls.iter().enumerate().filter(|(_, c)| c.group.is_empty()).map(|(i, _)| (None, i)).collect();
    for (g, grp) in project.api_groups.iter().enumerate() {
        rows.push((Some(g), usize::MAX));
        rows.extend(project.api_calls.iter().enumerate().filter(|(_, c)| c.group == grp.name).map(|(i, _)| (Some(g), i)));
    }
    for (g, i) in rows {
        if i == usize::MAX {
            let grp = &project.api_groups[g.unwrap_or(0)];
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("▤ {}", grp.name)).strong());
                ui.label(RichText::new(&grp.base_url).color(MUTED).size(11.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Edit").clicked() {
                        schema.group_open = g;
                        schema.api_open = None;
                    }
                });
            });
            continue;
        }
        let c = &project.api_calls[i];
        if !q.is_empty() && !c.name.to_lowercase().contains(&q) {
            continue;
        }
        let indent = if g.is_some() { "    " } else { "" };
        let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), egui::Sense::click());
        if schema.api_open == Some(i) || r.hovered() { ui.painter().rect_filled(rect, 5, PANEL2); }
        ui.painter().text(rect.left_center() + vec2(8.0, 0.0), egui::Align2::LEFT_CENTER, format!("{indent}{}", c.name), egui::FontId::new(13.0, egui::FontFamily::Name("storyboard".into())), if schema.api_open == Some(i) { TEXT } else { MUTED });
        ui.painter().text(rect.right_center() - vec2(5.0, 0.0), egui::Align2::RIGHT_CENTER, &c.method, egui::FontId::new(11.0, egui::FontFamily::Name("storyboard".into())), if c.method == "GET" { GREEN } else { ACCENT_HI });
        if r.clicked() {
            schema.api_open = Some(i);
            schema.group_open = None;
        }
        r.context_menu(|ui| {
            if ui.button("Duplicate").clicked() {
                action = Some(("dup", i));
            }
            if ui.button("Delete").clicked() {
                action = Some(("del", i));
            }
        });
    }
    match action {
        Some(("dup", i)) => {
            let mut c = project.api_calls[i].clone();
            c.name = format!("{}Copy", c.name);
            project.api_calls.insert(i + 1, c);
        }
        Some(("del", i)) => {
            project.api_calls.remove(i);
            schema.api_open = None;
        }
        _ => {}
    }
}

fn run_test(call: &ApiCall, group: Option<&ApiGroup>, result: &Arc<Mutex<ApiResult>>, ctx: &egui::Context) {
    let vars: Vec<(String, String)> = call.variables.iter().map(|v| (v.name.clone(), if v.test.is_empty() { v.default.clone() } else { v.test.clone() })).collect();
    let url = full_url(call, group, &vars);
    let mut args: Vec<String> = vec!["-sS".into(), "-m".into(), "30".into(), "-X".into(), call.method.clone(), "-w".into(), "\n__FF__%{http_code} %{time_total}".into()];
    let mut headers: Vec<KeyValue> = group.map(|g| g.headers.clone()).unwrap_or_default();
    headers.extend(call.headers.iter().cloned());
    let has_ct = headers.iter().any(|h| h.key.eq_ignore_ascii_case("content-type"));
    for h in headers.iter().filter(|h| !h.key.is_empty()) {
        args.push("-H".into());
        args.push(format!("{}: {}", h.key, fill_vars(&h.value, &vars)));
    }
    if !matches!(call.method.as_str(), "GET" | "HEAD") && call.body_type != "None" {
        let ct = match call.body_type.as_str() {
            "JSON" => "application/json",
            "X-WWW-FORM-URL-ENCODED" => "application/x-www-form-urlencoded",
            "Multipart" => "multipart/form-data",
            _ => "text/plain",
        };
        if !has_ct {
            args.push("-H".into());
            args.push(format!("Content-Type: {ct}"));
        }
        args.push("--data-binary".into());
        args.push(fill_vars(&call.body, &vars));
    }
    if call.method == "HEAD" {
        args.push("-I".into());
    }
    args.push(url.clone());
    *result.lock().unwrap() = ApiResult { running: true, url, ..Default::default() };
    let (result, ctx) = (result.clone(), ctx.clone());
    std::thread::spawn(move || {
        let out = std::process::Command::new("/usr/bin/curl").args(&args).output();
        let mut r = result.lock().unwrap();
        r.running = false;
        match out {
            Err(e) => r.error = format!("Could not send the request: {e}"),
            Ok(o) => {
                let text = String::from_utf8_lossy(&o.stdout).to_string();
                if let Some(pos) = text.rfind("\n__FF__") {
                    let mut it = text[pos + 7..].split_whitespace();
                    r.status = it.next().and_then(|s| s.parse().ok()).filter(|s| *s > 0);
                    r.millis = it.next().and_then(|s| s.parse::<f64>().ok()).map(|s| (s * 1000.0) as u64).unwrap_or(0);
                    r.body = text[..pos].to_string();
                } else {
                    r.body = text;
                }
                if !o.status.success() {
                    r.error = String::from_utf8_lossy(&o.stderr).trim().to_string();
                }
            }
        }
        ctx.request_repaint();
    });
}

fn define_tab(ui: &mut Ui, project: &mut Project, i: usize, tab: &mut usize) {
    let groups = project.api_groups.clone();
    let c = &mut project.api_calls[i];
    ui.label(RichText::new("API Call Name").color(MUTED));
    ui.add(egui::TextEdit::singleline(&mut c.name).desired_width(f32::INFINITY).min_size(vec2(0.0, 32.0)));
    ui.add_space(12.0);
    ui.columns(2, |cols| {
        cols[0].label(RichText::new("Method Type").color(MUTED));
        cols[0].horizontal(|ui| {
            egui::ComboBox::from_id_salt("api_method").selected_text(&c.method).width(120.0).show_ui(ui, |ui| {
                for m in API_METHODS { ui.selectable_value(&mut c.method, m.to_string(), m); }
            });
            if let Some(group) = groups.iter().find(|g| g.name == c.group) { ui.label(RichText::new(&group.base_url).color(MUTED)); }
        });
        cols[1].label(RichText::new("API Endpoint").color(MUTED));
        cols[1].add(egui::TextEdit::singleline(&mut c.url).desired_width(f32::INFINITY).min_size(vec2(0.0, 32.0)).hint_text(if c.group.is_empty() { "https://api.example.com/users/[userId]" } else { "/users/[userId]" }));
    });
    ui.add_space(18.0);
    let body = !matches!(c.method.as_str(), "GET" | "HEAD");
    let mut selected = match *tab { 1 => 2, 3 => 3, 4 => 1, _ => 0 };
    underline_tabs(ui, &mut selected, &["Headers", if body { "Body" } else { "Query Parameters" }, "Variables", "Advanced Settings"]);
    *tab = [0, 4, 1, 3][selected];
    ui.add_space(18.0);
    match selected {
        0 => { ui.label(RichText::new("Additional Headers").family(egui::FontFamily::Name("storyboard-bold".into())).size(15.0)); kv_rows(ui, &mut c.headers, "Header name", "Header value", "+ Add Header"); }
        1 if !body => { ui.label(RichText::new("Query Parameters").strong().size(15.0)); kv_rows(ui, &mut c.query, "page", "[page]", "+ Add Query Parameter"); }
        1 => {
            ui.horizontal(|ui| {
                ui.label("Body Type");
                egui::ComboBox::from_id_salt("api_body_type").selected_text(&c.body_type).show_ui(ui, |ui| {
                    for ty in BODY_TYPES { ui.selectable_value(&mut c.body_type, ty.to_string(), ty); }
                });
            });
            if c.body_type != "None" { ui.add(egui::TextEdit::multiline(&mut c.body).code_editor().desired_rows(10).desired_width(f32::INFINITY).min_size(vec2(0.0, 32.0))); }
            // Existing query parameters remain editable for requests with a body.
            if !c.query.is_empty() { egui::CollapsingHeader::new("Query Parameters").show(ui, |ui| kv_rows(ui, &mut c.query, "page", "[page]", "+ Add Query Parameter")); }
        }
        2 => variables_tab(ui, c),
        _ => advanced_api_tab(ui, c),
    }
}

pub(crate) fn underline_tabs(ui: &mut Ui, selected: &mut usize, names: &[&str]) {
    ui.horizontal(|ui| {
        for (index, name) in names.iter().enumerate() {
            let response = ui.add(egui::Button::new(RichText::new(*name).color(if *selected == index { TEXT } else { MUTED })).frame(false));
            if response.clicked() { *selected = index; }
            if *selected == index { ui.painter().hline(response.rect.x_range(), response.rect.bottom(), Stroke::new(2.0, ACCENT)); }
        }
    });
}

fn advanced_api_tab(ui: &mut Ui, call: &mut ApiCall) {
    ui.heading("Advanced Settings");
    ui.checkbox(&mut call.private, "Make Private");
    if call.private {
        ui.label(RichText::new("Private APIs require a deployed Firebase Cloud Function. This local build exports the configuration.").color(YELLOW));
    }
    ui.checkbox(&mut call.cache, "Cache API Results");
    ui.checkbox(&mut call.decode_json, "Decode Response as JSON");
    ui.checkbox(&mut call.escape, "Escape Special Characters in variables");
    ui.checkbox(&mut call.streaming, "Process Streaming Response").on_hover_text("Set to true if this endpoint is configured to return responses to a stream. This will allow API calls to define callback actions to process the response stream.");
}

fn variables_tab(ui: &mut Ui, c: &mut ApiCall) {
    ui.label(RichText::new("Variables are the values you pass when you call the API. Use them as [name].").color(MUTED).size(12.0));
    let mut del = None;
    for (k, v) in c.variables.iter_mut().enumerate() {
        boxed(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut v.name).hint_text("name").desired_width(130.0));
                type_combo(ui, ("api_var", k), &mut v.ty);
                ui.checkbox(&mut v.is_list, "Is List");
                ui.label(RichText::new("Default Value").color(MUTED).size(12.0));
                ui.add(egui::TextEdit::singleline(&mut v.default).desired_width(120.0));
                if ui.small_button("🗑").clicked() {
                    del = Some(k);
                }
            });
        });
        ui.add_space(4.0);
    }
    if let Some(k) = del {
        c.variables.remove(k);
    }
    if ui.button("+ Add Variable").clicked() {
        c.variables.push(ApiVariable { name: format!("var{}", c.variables.len() + 1), ..Default::default() });
    }
    let all = format!("{}{}{:?}{:?}", c.url, c.body, c.headers, c.query);
    let unused: Vec<String> = c.variables.iter().filter(|v| !all.contains(&format!("[{}]", v.name))).map(|v| v.name.clone()).collect();
    if !unused.is_empty() {
        ui.label(RichText::new(format!("Not used yet: {}", unused.join(", "))).color(YELLOW).size(12.0));
    }
}

fn response_tab(ui: &mut Ui, ctx: &egui::Context, project: &mut Project, i: usize, result: &Arc<Mutex<ApiResult>>) {
    let res = result.lock().unwrap().clone();
    {
        let c = &mut project.api_calls[i];
        ui.label(RichText::new("Add test values for your variables and test your API call").color(MUTED).size(12.0));
        for v in c.variables.iter_mut() {
            ui.horizontal(|ui| {
                ui.label(RichText::new(&v.name).strong());
                let hint = if v.default.is_empty() { "test value".to_string() } else { v.default.clone() };
                ui.add(egui::TextEdit::singleline(&mut v.test).hint_text(hint).desired_width(260.0));
            });
        }
    }
    let mut c = project.api_calls[i].clone();
    let mut g = project.api_groups.iter().find(|g| g.name == c.group).cloned();
    // A URL taken from an environment value ({{env.apiBaseUrl}}) is tested with the active environment's value.
    c.url = env_text(project, &c.url);
    if let Some(g) = &mut g { g.base_url = env_text(project, &g.base_url); }
    ui.horizontal(|ui| {
        if ui.add_enabled(!res.running, egui::Button::new(RichText::new("Test API Call").color(Color32::WHITE)).fill(ACCENT)).clicked() {
            run_test(&c, g.as_ref(), result, ctx);
        }
        if res.running {
            ui.spinner();
        }
        if let Some(s) = res.status {
            let col = if (200..300).contains(&s) { GREEN } else { RED };
            ui.label(RichText::new(format!("Status {s}")).color(col).strong());
            ui.label(RichText::new(format!("{} ms", res.millis)).color(MUTED));
        }
    });
    if !res.url.is_empty() {
        ui.label(RichText::new(&res.url).color(MUTED).size(11.5));
    }
    if !res.error.is_empty() {
        error_text(ui, &res.error);
    }
    let json: Option<serde_json::Value> = serde_json::from_str(res.body.trim()).ok();
    if !res.body.is_empty() {
        ui.label(RichText::new("Response").strong());
        let shown = json.as_ref().and_then(|j| serde_json::to_string_pretty(j).ok()).unwrap_or_else(|| res.body.clone());
        egui::Frame::new().fill(Color32::from_rgb(0x0B, 0x0C, 0x0E)).corner_radius(8).inner_margin(egui::Margin::same(8)).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt("api_resp").max_height(220.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(shown.chars().take(20000).collect::<String>()).monospace().size(11.5));
            });
        });
    }
    let c = &mut project.api_calls[i];
    ui.add_space(8.0);
    ui.label(RichText::new("JSON Paths").strong());
    ui.label(RichText::new("Selected").color(MUTED).size(12.0));
    let mut del = None;
    for (k, p) in c.json_paths.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut p.key).hint_text("name").desired_width(140.0));
            ui.add(egui::TextEdit::singleline(&mut p.value).hint_text("$.data[:].name").desired_width(240.0));
            if let Some(j) = &json {
                let v = eval_path(j, &p.value).map(|v| v.to_string().chars().take(40).collect::<String>()).unwrap_or_else(|| "—".into());
                ui.label(RichText::new(v).color(MUTED).size(11.5));
            }
            if ui.small_button("🗑").clicked() {
                del = Some(k);
            }
        });
    }
    if let Some(k) = del {
        c.json_paths.remove(k);
    }
    if ui.small_button("+ Add JSON Path").clicked() {
        c.json_paths.push(kv("", "$."));
    }
    if let Some(j) = &json {
        ui.add_space(4.0);
        ui.label(RichText::new("Recommended").color(MUTED).size(12.0));
        for (path, sample) in recommend_paths(j) {
            if c.json_paths.iter().any(|p| p.value == path) {
                continue;
            }
            ui.horizontal(|ui| {
                if ui.small_button("+").on_hover_text("Add to Selected").clicked() {
                    let name = path.rsplit('.').next().unwrap_or("value").replace("[:]", "").replace(['[', ']', '$'], "");
                    c.json_paths.push(kv(if name.is_empty() { "value" } else { &name }, &path));
                }
                ui.label(RichText::new(&path).monospace().size(11.5));
                ui.label(RichText::new(sample).color(MUTED).size(11.0));
            });
        }
    }
}

/// The API call editor: Define, Variables, Response & Test.
/// The API call editor, shown in the API Calls page (the original's api_endpoint_editor_widget):
/// Define, Variables, Response & Test.
pub fn api_editor(app: &mut FlowApp, ui: &mut Ui) {
    let Some(i) = app.schema.api_open.filter(|i| *i < app.project.api_calls.len()) else { return };
    ui.horizontal(|ui| {
        ui.label(RichText::new("Define API Call").family(egui::FontFamily::Name("storyboard-bold".into())).size(20.0));
        ui.hyperlink_to("Docs", "https://docs.flutterflow.io/resources/backend-logic/rest-api/");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let menu = ui.button("⋮");
            egui::Popup::menu(&menu).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
                let groups: Vec<String> = app.project.api_groups.iter().map(|g| g.name.clone()).collect();
                let c = &mut app.project.scope().api_calls[i];
                ui.label("API Group");
                ui.selectable_value(&mut c.group, String::new(), "None");
                for group in groups { ui.selectable_value(&mut c.group, group.clone(), group); }

            });
        });
    });
    ui.label(RichText::new("Provide the name and configuration for this API call.").color(MUTED));
    ui.add_space(8.0);
    let mut mode = usize::from(app.schema.api_tab == 2);
    let previous = mode;
    crate::workspace::segmented(ui, &mut mode, &["Call Definition", "Response & Test"]);
    if mode != previous { app.schema.api_tab = if mode == 1 { 2 } else { 0 }; }
    ui.add_space(16.0);
    let ctx = ui.ctx().clone();
    egui::ScrollArea::vertical().id_salt("api_body").auto_shrink([false, false]).show(ui, |ui| {
        if app.schema.api_tab == 2 {
            response_tab(ui, &ctx, app.project.scope(), i, &app.schema.api_result);
        } else {
            define_tab(ui, app.project.scope(), i, &mut app.schema.api_tab);
        }
        ui.add_space(20.0);
        let mut delete = false;
        let mut save = false;
        ui.horizontal(|ui| {
            delete = ui.button(RichText::new("Delete").color(RED)).clicked();
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { save = ui.add_sized([120.0, 32.0], egui::Button::new("Save").fill(ACCENT)).clicked(); });
        });
        if delete { app.project.scope().api_calls.remove(i); app.schema.api_open = None; }
        if save { app.save(); }
    });
}

/// The API group editor (the original's api_group_editor_widget).
pub fn group_editor(app: &mut FlowApp, ui: &mut Ui) {
    let Some(g) = app.schema.group_open.filter(|g| *g < app.project.api_groups.len()) else { return };
    let mut delete = false;
    let old = app.project.api_groups[g].name.clone();
    {
        let grp = &mut app.project.scope().api_groups[g];
        ui.label(RichText::new("Define API Group").family(egui::FontFamily::Name("storyboard-bold".into())).size(20.0));
        ui.label(RichText::new("Provide the name and configuration for this API group.").color(MUTED));
        ui.add_space(8.0);
        ui.label(RichText::new("API Group Name").color(MUTED));
        ui.add(egui::TextEdit::singleline(&mut grp.name).desired_width(f32::INFINITY));
        ui.add_space(12.0);
        ui.label(RichText::new("API Base URL").color(MUTED));
        ui.add(egui::TextEdit::singleline(&mut grp.base_url).desired_width(f32::INFINITY));
        ui.add_space(8.0);
        ui.label(RichText::new("Headers (sent with every call of the group)").strong());
        kv_rows(ui, &mut grp.headers, "Authorization", "Bearer [token]", "+ Add Header");
        ui.separator();
        if ui.button("🗑 Delete group").clicked() {
            delete = true;
        }
    }
    let new = app.project.api_groups[g].name.clone();
    if new != old {
        for c in app.project.scope().api_calls.iter_mut().filter(|c| c.group == old) {
            c.group = new.clone();
        }
    }
    if delete {
        let name = app.project.scope().api_groups.remove(g).name;
        for c in app.project.scope().api_calls.iter_mut().filter(|c| c.group == name) {
            c.group.clear();
        }
        app.schema.group_open = None;
    }
}

// ---------------------------------------------------------------- App Events

/// "App Events": named events the app triggers (Trigger App Event) and handles, LOCAL or GLOBAL.
/// `editor`: false draws the list, true the selected event's settings (the original's app_event_configuration_view).
pub fn app_events(app: &mut FlowApp, ui: &mut Ui, editor: bool) {
    let blocks = crate::actions::custom_code_names(&app.project).1;
    let FlowApp { project, schema, .. } = app;
    let project = project.scope();
    if !editor {
        if crate::workspace::nav_header_docs_tip(ui, "App Events", "https://docs.flutterflow.io/concepts/app-events", "App events docs", "New app event").clicked() {
            let names: Vec<_> = project.app_events.iter().map(|e| e.name.clone()).collect();
            let name = (1..).map(|n| format!("New app event {n}")).find(|name| event_name_error(name, &names).is_none()).unwrap();
            project.app_events.push(AppEvent { name, ..Default::default() });
            schema.event_sel = project.app_events.len() - 1;
        }
        // With no events the panel holds only its header (panels/14-appevents/00-page).
        if project.app_events.is_empty() { return; }
        crate::left::search_box(ui, &mut schema.event_query, "Search app events...");
        ui.add_space(8.0);
    }
    if project.app_events.is_empty() {
        return;
    }
    let names: Vec<String> = project.app_events.iter().map(|e| e.name.clone()).collect();
    let others_of = |i: usize| -> Vec<String> { names.iter().enumerate().filter(|(k, _)| *k != i).map(|(_, n)| n.clone()).collect() };
    if !editor {
    for (i, e) in project.app_events.iter().enumerate().filter(|(_, e)| e.name.to_lowercase().contains(&schema.event_query.to_lowercase())) {
        let bad = event_name_error(&e.name, &others_of(i)).is_some();
        let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), egui::Sense::click());
        if schema.event_sel == i || response.hovered() { ui.painter().rect_filled(rect, 5, PANEL2); }
        ui.painter().text(rect.left_center() + vec2(8.0, 0.0), egui::Align2::LEFT_CENTER, format!("ϟ  {}", e.name), egui::FontId::new(13.0, egui::FontFamily::Name("storyboard".into())), if bad { RED } else if schema.event_sel == i { TEXT } else { MUTED });
        ui.painter().text(rect.right_center() - vec2(5.0, 0.0), egui::Align2::RIGHT_CENTER, if e.scope == "GLOBAL" { "Global" } else { "Local" }, egui::FontId::new(12.0, egui::FontFamily::Name("storyboard".into())), MUTED);
        if response.clicked() { schema.event_sel = i; }
    }
    return;
    }
    let i = schema.event_sel.min(project.app_events.len() - 1);
    let others = others_of(i);
    let types: Vec<String> = project.data_types.iter().map(|d| d.name.clone()).collect();
    let mut action = None;
    {
        let e = &mut project.app_events[i];
        ui.horizontal(|ui| {
            ui.label(RichText::new(&e.name).family(egui::FontFamily::Name("storyboard-bold".into())).size(20.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let menu = ui.button("⋮");
            egui::Popup::menu(&menu).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
                    ui.label("App Event Name");
                    ui.text_edit_singleline(&mut e.name);
                    if ui.button("Duplicate app event").clicked() { action = Some("dup"); ui.close(); }
                    if ui.button("Delete App Event").clicked() { schema.event_delete = Some(i); ui.close(); }
                });
            });
        });
        ui.label(RichText::new(if e.scope == "GLOBAL" { "Global event" } else { "Local event" }).color(MUTED).size(12.0));
        if let Some(err) = event_name_error(&e.name, &others) { error_text(ui, &err); }
        ui.add_space(12.0);
        ui.separator();
        ui.add_space(22.0);
        ui.vertical(|ui| {
            ui.set_max_width(640.0);
            ui.label(RichText::new("Event").family(egui::FontFamily::Name("storyboard-bold".into())).size(15.0));
            ui.label(RichText::new("Describe the event and the data it sends.").color(MUTED));
            ui.add_space(8.0);
            ui.label(RichText::new("Description").color(MUTED));
            ui.add(egui::TextEdit::multiline(&mut e.description).hint_text("What this event signals. Added as a doc comment in the generated code.").desired_rows(3).desired_width(f32::INFINITY));
            ui.add_space(14.0);
            let mut include_data = !e.data_type.is_empty();
            let mut data_changed = false;
            ui.horizontal(|ui| {
                if ui.add(egui::Label::new(RichText::new("Include event data").color(MUTED)).sense(egui::Sense::click())).clicked() {
                    include_data = !include_data;
                    data_changed = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    data_changed |= crate::right::toggle(ui, &mut include_data).changed();
                });
            });
            if data_changed { e.data_type = if include_data { types.first().cloned().unwrap_or_else(|| "Unset".into()) } else { String::new() }; }
            ui.label(RichText::new("Pass a data type value to handlers when the event fires.").color(MUTED).size(12.0));
            if include_data {
                egui::ComboBox::from_id_salt("ev_data").selected_text(&e.data_type).show_ui(ui, |ui| {
                    for ty in &types { ui.selectable_value(&mut e.data_type, ty.clone(), ty); }
                });
                ui.checkbox(&mut e.nullable, "Nullable");
                if !types.contains(&e.data_type) { error_text(ui, "Select a data type from Data Schema."); }
            }
            ui.add_space(22.0);
            ui.separator();
            ui.add_space(22.0);
            ui.label(RichText::new("Handling").family(egui::FontFamily::Name("storyboard-bold".into())).size(15.0));
            ui.label(RichText::new("Choose where this event is handled.").color(MUTED));
            ui.horizontal(|ui| {
                ui.label(RichText::new("Scope").color(MUTED));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let mut scope = usize::from(e.scope == "LOCAL");
                    crate::workspace::segmented(ui, &mut scope, &["Global", "Local"]);
                    e.scope = if scope == 0 { "GLOBAL".into() } else { "LOCAL".into() };
                });
            });
            ui.label(RichText::new(if e.scope == "GLOBAL" { "Handled once at the app level by an action block." } else { "Pages and components listen with a Local App Event Handler." }).color(MUTED).size(12.0));
            if e.scope == "GLOBAL" {
                ui.add_space(8.0);
                ui.label(RichText::new("Action block").color(MUTED));
                egui::ComboBox::from_id_salt("ev_handler").width((ui.available_width() - 40.0).max(120.0)).selected_text(if e.handler.is_empty() { "Select action block" } else { &e.handler }).show_ui(ui, |ui| {
                    ui.selectable_value(&mut e.handler, String::new(), "None");
                    for block in &blocks { ui.selectable_value(&mut e.handler, block.clone(), block); }
                });
                if e.handler.is_empty() { error_text(ui, "Valid App event global handler action block is required"); }
                egui::CollapsingHeader::new("Advanced Settings").show(ui, |ui| { ui.checkbox(&mut e.wait, "Wait for Completion"); });
            }
        });
    }
    if let Some(d) = schema.event_delete {
        let name = project.app_events.get(d).map(|e| e.name.clone()).unwrap_or_default();
        boxed(ui, |ui| {
            ui.label(format!("Are you sure you want to delete the app event \"{name}\"?"));
            ui.horizontal(|ui| {
                if ui.add(egui::Button::new(RichText::new("Delete App Event").color(Color32::WHITE)).fill(RED)).clicked() {
                    action = Some("del");
                }
                if ui.button("Cancel").clicked() {
                    schema.event_delete = None;
                }
            });
        });
    }
    match action {
        Some("dup") => {
            let mut e = project.app_events[i].clone();
            let base = e.name.chars().take(40).collect::<String>();
            e.name = (1..).map(|n| format!("{base} copy {n}"))
                .find(|name| event_name_error(name, &names).is_none()).unwrap();
            project.app_events.insert(i + 1, e);
            schema.event_sel = i + 1;
        }
        Some("del") => {
            if let Some(d) = schema.event_delete.take() {
                if d < project.app_events.len() {
                    project.app_events.remove(d);
                }
            }
            schema.event_sel = 0;
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- AI Agents

/// Original agent validator closure 0x1790e68 supplies maxCharacters=60;
/// 0x179243c supplies [a-zA-Z ]. Shared validator 0x3d058c checks length first.
/// The original snapshot's complete reserved-word table remains unresolved.
pub(crate) fn agent_name_error(name: &str) -> Option<&'static str> {
    let length = name.encode_utf16().count();
    if length == 0 { Some("Name cannot be empty") }
    else if length < 2 { Some("Name must be at least 2 characters long.") }
    else if length > 60 { Some("Name must be at most 60 characters long.") }
    else if name.starts_with(|c: char| c.is_ascii_digit()) { Some("First character can't be number.") }
    else if !name.chars().all(|c| c.is_ascii_alphabetic() || c == ' ') { Some("Name contains invalid character.") }
    else { None }
}

fn unused_agent_name(agents: &[AiAgent]) -> String {
    // Alphabetic suffixes keep locally generated draft names within the
    // original character set. Automatic naming is a local UI adapter.
    (0usize..).map(|mut index| {
        let mut suffix = String::new();
        loop {
            suffix.insert(0, char::from(b'A' + (index % 26) as u8));
            if index < 26 { break; }
            index = index / 26 - 1;
        }
        format!("Agent {suffix}")
    }).find(|name| !agents.iter().any(|agent| &agent.name == name)).unwrap()
}

pub fn ai_agents(app: &mut FlowApp, ui: &mut Ui) {
    let FlowApp { project, schema, .. } = app;
    let project = project.scope();
    if crate::workspace::nav_header_docs_tip(ui, "AI Agents", "https://docs.flutterflow.io/integrations/ai-agents", "AI agents docs", "New agent").clicked() {
        let name = unused_agent_name(&project.ai_agents);
        project.ai_agents.push(AiAgent { name, ..Default::default() });
        schema.agent_open = Some(project.ai_agents.len() - 1);
    }
    if project.ai_agents.is_empty() { return; }
    let mut del = None;
    for (i, a) in project.ai_agents.iter().enumerate() {
        boxed(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("✦").size(16.0).color(ACCENT_HI));
                ui.vertical(|ui| {
                    ui.label(RichText::new(&a.name).strong());
                    ui.label(RichText::new(format!("{} · {} · {}", provider_label(&a.provider), a.model, a.response_type)).color(MUTED).size(11.5));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("🗑").clicked() {
                        del = Some(i);
                    }
                    if ui.small_button("Edit").clicked() {
                        schema.agent_open = Some(i);
                    }
                    if schema.agent_open == Some(i) {
                        ui.label(RichText::new("●").color(ACCENT_HI));
                    }
                });
            });
        });
        ui.add_space(4.0);
    }
    if let Some(i) = del {
        project.ai_agents.remove(i);
        schema.agent_open = None;
    }
}

pub(crate) fn agent_form(ui: &mut Ui, a: &mut AiAgent) {
    egui::Grid::new("agent_main").num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
        ui.label("Agent Name");
        ui.text_edit_singleline(&mut a.name);
        ui.end_row();
        ui.label("Description");
        ui.add(egui::TextEdit::singleline(&mut a.description).desired_width(380.0));
        ui.end_row();
        ui.label("Model");
        let models = provider_models(&a.provider);
        egui::ComboBox::from_id_salt("agent_model").width(260.0).selected_text(a.model.clone()).show_ui(ui, |ui| {
            for m in models {
                ui.selectable_value(&mut a.model, m.to_string(), *m);
            }
        });
        ui.end_row();
    });
    if let Some(error) = agent_name_error(&a.name) { error_text(ui, error); }
    ui.add_space(8.0);
    ui.label(RichText::new("System Message").strong());
    ui.add(egui::TextEdit::multiline(&mut a.system_message).desired_rows(4).desired_width(f32::INFINITY));
    ui.add_space(8.0);
    ui.label(RichText::new("Preloaded Messages").strong());
    ui.label(RichText::new("Example turns the conversation starts with.").color(MUTED).size(12.0));
    let mut del = None;
    for (k, m) in a.preloaded.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt(("role", k)).width(90.0).selected_text(m.key.clone()).show_ui(ui, |ui| {
                ui.selectable_value(&mut m.key, "user".to_string(), "user");
                ui.selectable_value(&mut m.key, "assistant".to_string(), "assistant");
            });
            ui.add(egui::TextEdit::singleline(&mut m.value).desired_width((ui.available_width() - 44.0).max(100.0)));
            if ui.small_button("🗑").clicked() {
                del = Some(k);
            }
        });
    }
    if let Some(k) = del {
        a.preloaded.remove(k);
    }
    if ui.small_button("+ Add Message").clicked() {
        a.preloaded.push(kv("user", ""));
    }
    ui.add_space(8.0);
    ui.label(RichText::new("Model Parameters").strong());
    egui::Grid::new("agent_params").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        ui.label("Temperature");
        ui.add_enabled(!a.model.contains("gpt-5"), egui::Slider::new(&mut a.temperature, 0.0..=1.0).step_by(0.1));
        ui.end_row();
        ui.label("Top P");
        ui.add_enabled(!a.model.contains("gpt-5"), egui::Slider::new(&mut a.top_p, 0.0..=1.0).step_by(0.05));
        ui.end_row();
        ui.label("Max Tokens");
        ui.add(egui::DragValue::new(&mut a.max_tokens).range(1..=128000));
        ui.end_row();
    });
    if a.model.contains("gpt-5") {
        ui.label(RichText::new("GPT-5 models don't take a temperature or Top P: they aren't sent.").color(MUTED).size(12.0));
    }
    ui.add_space(8.0);
    ui.label(RichText::new("Request Options").strong());
    ui.horizontal(|ui| {
        let mut text = true;
        ui.add_enabled(false, egui::Checkbox::new(&mut text, "Text"));
        ui.checkbox(&mut a.image, "Image");
        ui.add_enabled(a.provider == "GOOGLE", egui::Checkbox::new(&mut a.audio, "Audio"))
            .on_disabled_hover_text("Available for Google agents.");
        ui.add_enabled(a.provider == "GOOGLE", egui::Checkbox::new(&mut a.video, "Video"))
            .on_disabled_hover_text("Available for Google agents.");
        ui.add_enabled(a.provider != "OPENAI", egui::Checkbox::new(&mut a.pdf, "PDF"))
            .on_disabled_hover_text("Available for Anthropic and Google agents.");
    });
    ui.add_space(8.0);
    ui.label(RichText::new("Response Options").strong());
    ui.horizontal(|ui| {
        for r in RESPONSE_TYPES {
            let label = match r {
                "MARKDOWN" => "Markdown",
                "JSON" => "JSON",
                _ => "Text",
            };
            ui.radio_value(&mut a.response_type, r.to_string(), label);
        }
    });
    ui.add_space(10.0);
    ui.label(RichText::new(if a.provider == "GOOGLE" {
        "Google agents use Firebase Authentication and Vertex AI."
    } else {
        "OpenAI and Anthropic agents use a Firebase Cloud Function."
    }).color(MUTED).size(12.0));
    ui.label(RichText::new("Agent configuration is saved locally and exported. Provider deployment is not connected.").color(YELLOW).size(12.0));
}

/// The selected agent's settings (the original's agent_configuration_view).
pub fn agent_editor(app: &mut FlowApp, ui: &mut Ui) {
    if app.schema.agent_open.is_none() && !app.project.ai_agents.is_empty() {
        app.schema.agent_open = Some(0);
    }
    let Some(i) = app.schema.agent_open.filter(|i| *i < app.project.ai_agents.len()) else { return };
    ui.label(RichText::new(format!("AI Agent · {}", app.project.ai_agents[i].name)).strong().size(18.0));
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new("Provider").color(MUTED));
        let agent = &mut app.project.scope().ai_agents[i];
        for provider in PROVIDERS {
            if ui.selectable_value(&mut agent.provider, provider.to_string(), provider_label(provider)).changed() {
                agent.model = provider_models(provider)[0].to_string();
                agent.audio &= provider == "GOOGLE";
                agent.video &= provider == "GOOGLE";
                agent.pdf &= provider != "OPENAI";
            }
        }
    });
    ui.add_space(8.0);
    egui::ScrollArea::vertical().id_salt("agent_body").auto_shrink([false, false]).show(ui, |ui| agent_form(ui, &mut app.project.scope().ai_agents[i]));
}

// ---------------------------------------------------------------- Test Pilot

/// Resource navigation and editor for Test Pilot (reference captures 212–216).
pub fn test_pilot(app: &mut FlowApp, ui: &mut Ui, editor: bool) {
    crate::test_pilot::show(app, ui, editor);
}

// ---------------------------------------------------------------- code

fn dart_str(s: &str) -> String {
    format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'").replace('$', "\\$").replace('\n', "\\n").replace('\r', "\\r"))
}

/// `lib/backend/schema/enums/enums.dart`, with the original's enum helpers.
pub fn enums_file(p: &Project) -> Option<crate::codegen::CodeFile> {
    let names = &crate::codegen::Names::STANDARD;
    if p.enums.is_empty() {
        return None;
    }
    let mut t = String::from("import 'package:collection/collection.dart';\n\n");
    for e in &p.enums {
        t.push_str(&format!("enum {} {{\n", crate::codegen::pascal(&e.name)));
        for v in &e.values {
            t.push_str(&format!("  {v},\n"));
        }
        t.push_str("}\n\n");
    }
    t.push_str(&names.apply("extension «enum_extensions»<T extends Enum> on T {\n  String serialize() => name;\n}\n\nextension «enum_list_extensions»<T extends Enum> on Iterable<T> {\n  T? deserialize(String? value) =>\n      firstWhereOrNull((e) => e.serialize() == value);\n}\n\nT? deserializeEnum<T>(String? value) {\n"));
    // `if (T == X)`: a type compared as a value (`case (X):` is a type literal in a pattern, which the lints flag).
    for e in &p.enums {
        let n = crate::codegen::pascal(&e.name);
        t.push_str(&format!("  if (T == {n}) {{\n    return {n}.values.deserialize(value) as T?;\n  }}\n"));
    }
    t.push_str("  return null;\n}\n");
    Some(crate::codegen::CodeFile { path: "lib/backend/schema/enums/enums.dart".into(), text: t })
}

// lib/app_events/app_events.dart is written by codegen::app_events_file, which follows the
// original's generators (MECHANICS.md, "Decompiled app events").

fn dart_value(ty: VarType, v: &str) -> String {
    match ty {
        VarType::Integer => v.trim().parse::<i64>().unwrap_or(0).to_string(),
        VarType::Double => format!("{:?}", v.trim().parse::<f64>().unwrap_or(0.0)),
        VarType::Boolean => (v.trim() == "true").to_string(),
        _ => dart_str(v),
    }
}

fn dart_simple(ty: VarType) -> &'static str {
    match ty {
        VarType::Integer => "int",
        VarType::Double => "double",
        VarType::Boolean => "bool",
        _ => "String",
    }
}

/// `lib/environment_values.dart`: the values of the current environment.
pub fn env_file(p: &Project) -> Option<crate::codegen::CodeFile> {
    let names = &crate::codegen::Names::STANDARD;
    let cur = env_name(&p.current_env);
    let environments = crate::project_settings::environments(p);
    let k = environments.iter().position(|e| e == cur).unwrap_or(0);
    let mut t = format!("class {dev_environment} {{\n  static const String currentEnvironment = {locale};\n\n  static final {dev_environment} _instance = {dev_environment}._internal();\n  factory {dev_environment}() => _instance;\n  {dev_environment}._internal();\n",locale=crate::localization::dart_string(cur), dev_environment = names.dev_environment);
    t.push_str(&format!("  static const bool testMode = {};\n",crate::settings::get(p,"env.test_mode","false")=="true"));
    for v in &p.env_values {
        let val = v.values.get(k).cloned().unwrap_or_default();
        let n = crate::codegen::camel(&v.name);
        if v.private {
            t.push_str(&format!("\n  // Private: kept out of the app; read it from your backend.\n  final {} {n} = {};\n", dart_simple(v.ty), dart_value(v.ty, "")));
        } else {
            t.push_str(&format!("\n  final {} {n} = {};\n", dart_simple(v.ty), dart_value(v.ty, &val)));
        }
    }
    t.push_str("}\n");
    Some(crate::codegen::CodeFile { path: "lib/environment_values.dart".into(), text: t })
}

const API_BASE: &str = r#"import 'dart:convert';

import 'package:http/http.dart' as http;

class ApiCallResponse {
  const ApiCallResponse(this.jsonBody, this.headers, this.statusCode, {this.bodyText = ''});

  final dynamic jsonBody;
  final Map<String, String> headers;
  final int statusCode;
  final String bodyText;

  bool get succeeded => statusCode >= 200 && statusCode < 300;
}

/// Reads a JSON path such as `$.data[:].name`.
dynamic getJsonField(dynamic json, String path) {
  final parts = <String>[];
  final re = RegExp(r'\.([^.\[]+)|\[([^\]]+)\]');
  for (final m in re.allMatches(path)) {
    parts.add(m.group(1) ?? '[${m.group(2)}]');
  }
  dynamic walk(dynamic v, int i) {
    if (i >= parts.length || v == null) return v;
    final p = parts[i];
    if (p == '[:]' || p == '[*]') {
      return v is List ? v.map((e) => walk(e, i + 1)).toList() : null;
    }
    if (p.startsWith('[')) {
      final n = int.tryParse(p.substring(1, p.length - 1));
      return v is List && n != null && n < v.length ? walk(v[n], i + 1) : null;
    }
    return v is Map ? walk(v[p], i + 1) : null;
  }

  return walk(json, 0);
}

class ApiManager {
  static final Map<String, ApiCallResponse> _cache = {};

  static Future<ApiCallResponse> makeApiCall({
    required String method,
    required String url,
    Map<String, String> headers = const {},
    String? body,
    bool decodeJson = true,
    bool cache = false,
  }) async {
    final key = '$method $url $body';
    if (cache && _cache.containsKey(key)) {
      return _cache[key]!;
    }
    final request = http.Request(method, Uri.parse(url));
    request.headers.addAll(headers);
    if (body != null) {
      request.body = body;
    }
    final streamed = await request.send();
    final response = await http.Response.fromStream(streamed);
    dynamic json;
    if (decodeJson) {
      try {
        json = jsonDecode(response.body);
      } catch (_) {}
    }
    final result = ApiCallResponse(json, response.headers, response.statusCode, bodyText: response.body);
    if (cache) {
      _cache[key] = result;
    }
    return result;
  }
}
"#;

/// `lib/backend/api_requests/api_calls.dart`: one class per call, with its JSON paths as getters.
pub fn api_file(p: &Project) -> Option<crate::codegen::CodeFile> {
    if p.api_calls.is_empty() {
        return None;
    }
    let mut t = String::from(API_BASE);
    // A call processing a streaming response (crate::online_actions): the response keeps the stream, which
    // getStreamedResponse opens (fetch_client on the web), and ApiManager keeps the subscriptions by key.
    if crate::online_actions::has_streaming_api(p) {
        t = t.replacen("import 'dart:convert';\n", "import 'dart:async';\nimport 'dart:convert';\n", 1)
            .replacen("import 'package:http/http.dart' as http;\n", "import 'package:http/http.dart' as http;\n\nimport 'api_streaming.dart';\nimport 'get_streamed_response.dart';\n\nexport 'api_streaming.dart' show ResponseStreamMessage;\n", 1)
            .replacen("  const ApiCallResponse(this.jsonBody, this.headers, this.statusCode, {this.bodyText = ''});", "  const ApiCallResponse(this.jsonBody, this.headers, this.statusCode, {this.bodyText = '', this.streamedResponse});", 1)
            .replacen("  final String bodyText;\n", "  final String bodyText;\n  final http.StreamedResponse? streamedResponse;\n", 1)
            .replacen("class ApiManager {\n", &format!("class ApiManager {{\n{}", crate::online_actions::API_MANAGER_STREAMING), 1)
            .replacen("    bool cache = false,\n  }) async {\n", "    bool cache = false,\n    bool isStreamingApi = false,\n  }) async {\n", 1)
            .replacen("    final streamed = await request.send();\n", "    if (isStreamingApi) {\n      final streamed = await getStreamedResponse(request);\n      return ApiCallResponse(null, streamed.headers, streamed.statusCode, streamedResponse: streamed);\n    }\n    final streamed = await request.send();\n", 1);
    }
    for saved in &p.api_calls {
        let mut connected=saved.clone();
        if connected.group=="Supabase" {
            let url=crate::supabase_page::api_url(p);
            if let Some((_,path))=connected.url.split_once("/rest/v1/") {connected.url=format!("{}/rest/v1/{path}",url.trim_end_matches('/'));}
            for header in &mut connected.headers {if header.key.eq_ignore_ascii_case("apikey") {header.value=crate::supabase_page::api_key(p);}}
        }
        let c=&connected;
        let class = format!("{}Call", crate::codegen::pascal(&c.name));
        let group = p.api_groups.iter().find(|g| g.name == c.group);
        let mut params = vec![];
        for v in &c.variables {
            let n = crate::codegen::camel(&v.name);
            if v.is_list {
                params.push(format!("List<{}>? {n}", dart_simple(v.ty)));
            } else if v.default.is_empty() {
                params.push(format!("{}? {n}", dart_simple(v.ty)));
            } else {
                params.push(format!("{} {n} = {}", dart_simple(v.ty), dart_value(v.ty, &v.default)));
            }
        }
        let fill = |s: &str| -> String {
            let mut out = s.replace('\\', "\\\\").replace('\'', "\\'").replace('$', "\\$").replace('\n', "\\n").replace('\r', "\\r");
            for v in &c.variables {
                out = out.replace(&format!("[{}]", v.name), &format!("${{{}}}", crate::codegen::camel(&v.name)));
            }
            // An environment value ({{env.apiBaseUrl}}: Settings › Dev Environments), read from the environment's class.
            for v in &p.env_values {
                out = out.replace(&format!("{{{{env.{}}}}}", v.name), &format!("${{{}().{}}}", crate::codegen::Names::STANDARD.dev_environment, crate::codegen::camel(&v.name)));
            }
            format!("'{out}'")
        };
        let url = full_url(c, group, &[]);
        let sig = if params.is_empty() { String::new() } else { format!("{{\n    {},\n  }}", params.join(",\n    ")) };
        t.push_str(&format!("\nclass {class} {{\n  static Future<ApiCallResponse> call({sig}) async {{\n"));
        let mut headers: Vec<KeyValue> = group.map(|g| g.headers.clone()).unwrap_or_default();
        headers.extend(c.headers.iter().cloned());
        t.push_str(&format!("    return ApiManager.makeApiCall(\n      method: '{}',\n      url: {},\n      headers: {{\n", c.method, fill(&url)));
        for h in headers.iter().filter(|h| !h.key.is_empty()) {
            t.push_str(&format!("        {}: {},\n", dart_str(&h.key), fill(&h.value)));
        }
        let with_body = !matches!(c.method.as_str(), "GET" | "HEAD") && c.body_type != "None";
        if with_body && c.body_type == "JSON" && !headers.iter().any(|h| h.key.eq_ignore_ascii_case("content-type")) {
            t.push_str("        'Content-Type': 'application/json',\n");
        }
        t.push_str("      },\n");
        if with_body && !c.body.is_empty() {
            t.push_str(&format!("      body: {},\n", fill(&c.body)));
        }
        let streaming = if c.streaming { "      isStreamingApi: true,\n" } else { "" };
        t.push_str(&format!("      decodeJson: {},\n      cache: {},\n{streaming}    );\n  }}\n", c.decode_json, c.cache));
        for jp in c.json_paths.iter().filter(|j| !j.key.is_empty()) {
            t.push_str(&format!("\n  static dynamic {}(dynamic response) => getJsonField(response, r'{}');\n", crate::codegen::camel(&jp.key), jp.value.replace('\'', "")));
        }
        // The response parsed into its Data Type (Best practices › Typed data).
        if let Some(dt) = p.data_types.iter().find(|d| !c.response_data_type.is_empty() && d.name == c.response_data_type) {
            let class = format!("{}Struct", crate::codegen::pascal(&dt.name));
            t.push_str(&format!("\n  static {class}? dataType(dynamic response) => response is Map<String, dynamic> ? {class}.fromMap(response) : null;\n"));
        }
        t.push_str("}\n");
    }
    // What the calls use: the environment values in their URLs, the Data Types their responses are parsed into.
    let mut imports = String::new();
    if p.api_calls.iter().any(|c| p.api_groups.iter().filter(|g| g.name == c.group).map(|g| g.base_url.as_str()).chain([c.url.as_str()]).chain(c.headers.iter().map(|h| h.value.as_str())).chain(c.body.lines()).any(|s| s.contains("{{env."))) {
        imports.push_str("import '/environment_values.dart';\n");
    }
    for dt in p.data_types.iter().filter(|d| p.api_calls.iter().any(|c| c.response_data_type == d.name)) {
        imports.push_str(&format!("import '/backend/schema/structs/{}_struct.dart';\n", crate::codegen::snake(&dt.name)));
    }
    if !imports.is_empty() {
        t = t.replacen("import 'package:http/http.dart' as http;\n", &format!("import 'package:http/http.dart' as http;\n\n{imports}"), 1);
    }
    Some(crate::codegen::CodeFile { path: "lib/backend/api_requests/api_calls.dart".into(), text: t })
}

/// `lib/ai_agents/ai_agents.dart`: each agent's settings.
pub fn agents_file(p: &Project) -> Option<crate::codegen::CodeFile> {
    let names = &crate::codegen::Names::STANDARD;
    if p.ai_agents.is_empty() {
        return None;
    }
    let mut t = String::from(&names.apply("/// Saved AI agent configuration. Provider deployment is configured separately.\nclass «ai_agent» {\n  const «ai_agent»({\n    required this.name,\n    required this.provider,\n    required this.model,\n    required this.systemMessage,\n    required this.temperature,\n    required this.topP,\n    required this.maxTokens,\n    required this.responseType,\n    required this.inputTypes,\n    this.preloadedMessages = const [],\n  });\n\n  final String name;\n  final String provider;\n  final String model;\n  final String systemMessage;\n  final double temperature;\n  final double topP;\n  final int maxTokens;\n  final String responseType;\n  final List<String> inputTypes;\n  final List<Map<String, String>> preloadedMessages;\n}\n\nconst «ai_agents» = <String, «ai_agent»>{\n"));
    for a in &p.ai_agents {
        let mut inputs = vec!["'TEXT'".to_string()];
        for (on, n) in [(a.image, "IMAGE"), (a.audio && a.provider == "GOOGLE", "AUDIO"), (a.video && a.provider == "GOOGLE", "VIDEO"), (a.pdf && a.provider != "OPENAI", "PDF")] {
            if on {
                inputs.push(format!("'{n}'"));
            }
        }
        let pre: Vec<String> = a.preloaded.iter().map(|m| format!("{{'role': {}, 'content': {}}}", dart_str(&m.key), dart_str(&m.value))).collect();
        t.push_str(&format!(
            "  {}: {ai_agent}(\n    name: {},\n    provider: '{}',\n    model: {},\n    systemMessage: {},\n    temperature: {:?},\n    topP: {:?},\n    maxTokens: {},\n    responseType: '{}',\n    inputTypes: [{}],\n    preloadedMessages: [{}],\n  ),\n",
            dart_str(&a.name),
            dart_str(&a.name),
            a.provider,
            dart_str(&a.model),
            dart_str(&a.system_message),
            a.temperature as f64,
            a.top_p as f64,
            a.max_tokens,
            a.response_type,
            inputs.join(", "),
            pre.join(", "),
            ai_agent = names.ai_agent,
        ));
    }
    t.push_str("};\n");
    Some(crate::codegen::CodeFile { path: "lib/ai_agents/ai_agents.dart".into(), text: t })
}

/// `integration_test/test_pilot_test.dart`: each Test Pilot test as a Flutter integration test to fill in.
pub fn tests_file(p: &Project) -> Option<crate::codegen::CodeFile> {
    if p.test_groups.iter().all(|g| g.tests.is_empty()) {
        return None;
    }
    let mut t = String::from("import 'package:flutter_test/flutter_test.dart';\nimport 'package:integration_test/integration_test.dart';\n\nvoid main() {\n  IntegrationTestWidgetsFlutterBinding.ensureInitialized();\n");
    for g in &p.test_groups {
        t.push_str(&format!("\n  group({}, () {{\n", dart_str(&g.name)));
        for test in &g.tests {
            let desc = crate::test_pilot::instructions(p, test);
            t.push_str(&format!("    testWidgets({}, (tester) async {{\n", dart_str(&test.name)));
            for l in desc.lines() {
                t.push_str(&format!("      // {l}\n"));
            }
            let entry = test.entry_page.and_then(|id| p.page(id)).map(|page| page.route.as_str()).unwrap_or("App default");
            t.push_str(&format!("      // Entry page {}\n      // Restart before test {}\n", entry, test.restart_before_test));
            for line in test.expected_outcome.lines() {
                t.push_str(&format!("      // Expected outcome {line}\n"));
            }
            if test.disabled { t.push_str("      // Disabled in Test Pilot.\n"); }
            t.push_str("      // TODO: pump the app and follow the steps above.\n    }, skip: true); // Implement the steps before enabling this template.\n");
        }
        t.push_str("  });\n");
    }
    t.push_str("}\n");
    Some(crate::codegen::CodeFile { path: "integration_test/test_pilot_test.dart".into(), text: t })
}

pub fn extra_files(p: &Project) -> Vec<crate::codegen::CodeFile> {
    [enums_file(p), env_file(p), api_file(p), agents_file(p), tests_file(p)].into_iter().flatten().collect()
}

/// Every section filled in, for tests and the export check.
pub fn fill_sample(p: &mut Project) {
    p.enums.push(EnumDef { name: "TaskStatus".into(), values: vec!["todo".into(), "doing".into(), "done".into()], folder: "Tasks".into() });
    p.schema_folders.push("Tasks".into());
    p.env_values.push(EnvValue { name: "apiBase".into(), ty: VarType::String, private: false, values: vec!["https://api.example.com".into(), "https://dev.example.com".into()] });
    p.env_values.push(EnvValue { name: "secretKey".into(), ty: VarType::String, private: true, values: vec!["s3cr3t".into(), "dev".into()] });
    p.api_groups.push(ApiGroup { name: "Todos".into(), base_url: "https://jsonplaceholder.typicode.com".into(), headers: vec![kv("Accept", "application/json")] });
    p.api_calls.push(ApiCall {
        name: "Get Todo".into(),
        group: "Todos".into(),
        url: "/todos/[id]".into(),
        variables: vec![ApiVariable { name: "id".into(), ty: VarType::Integer, default: "1".into(), ..Default::default() }],
        json_paths: vec![kv("title", "$.title"), kv("done", "$.completed")],
        ..Default::default()
    });
    p.api_calls.push(ApiCall {
        name: "Create Post".into(),
        method: "POST".into(),
        url: "https://jsonplaceholder.typicode.com/posts".into(),
        body: "{\"title\": \"[title]\", \"price\": \"$5\"}".into(),
        variables: vec![ApiVariable { name: "title".into(), ..Default::default() }],
        ..Default::default()
    });
    p.app_events.push(AppEvent { name: "Cart Updated".into(), description: "Sent when the cart changes.".into(), ..Default::default() });
    p.app_events.push(AppEvent { name: "user_signed_out".into(), scope: "GLOBAL".into(), handler: "onSignOut".into(), wait: true, ..Default::default() });
    p.ai_agents.push(AiAgent { name: "Support Bot".into(), preloaded: vec![kv("user", "Hi"), kv("assistant", "Hello! How can I help?")], image: true, ..Default::default() });
    p.test_groups.push(TestGroup { name: "Sign in".into(), tests: vec![PilotTest { name: "Signs in".into(), description: "Type {{email}} and tap Sign in.\nThe Home page shows.".into(), params: vec![kv("email", "me@example.com")], ..Default::default() }], ..Default::default() });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_names() {
        assert_eq!(event_name_error("", &[]).as_deref(), Some("App event name cannot be empty"));
        assert!(event_name_error(" x", &[]).unwrap().contains("at least 2"));
        assert!(event_name_error(" xy", &[]).unwrap().contains("start or end"));
        assert!(event_name_error("\txy", &[]).unwrap().contains("start or end"));
        assert!(event_name_error(" \t ", &[]).unwrap().contains("cannot be empty"));
        assert!(event_name_error("x", &[]).unwrap().contains("at least 2"));
        assert!(event_name_error("a-b", &[]).unwrap().contains("invalid characters"));
        assert!(event_name_error("a  b", &[]).unwrap().contains("consecutive spaces"));
        assert!(event_name_error(&"a".repeat(51), &[]).unwrap().contains("at most 50"));
        assert!(event_name_error("Cart Updated", &[]).is_none());
        assert!(event_name_error("Cart", &["cart".into()]).is_some());
    }

    #[test]
    fn event_payloads_and_pilot_definitions_keep_documented_defaults_and_export() {
        let legacy: PilotTest = serde_json::from_str(r#"{"name":"Legacy","description":"Tap Save"}"#).unwrap();
        assert!(!legacy.disabled && !legacy.restart_before_test);
        assert!(legacy.entry_page.is_none() && legacy.expected_outcome.is_empty());
        let mut project = Project::blank("Events");
        project.app_events.push(AppEvent {
            name: "Cart Updated".into(), data_type: "Cart".into(), nullable: false,
            scope: "GLOBAL".into(), ..Default::default()
        });
        assert!(project.app_events[0].wait);
        let code = crate::codegen::all_files(&project).into_iter().find(|f| f.path == "lib/app_events/app_events.dart").unwrap().text;
        assert!(code.contains("class CartUpdated extends AppEvent"));
        assert!(code.contains("required super.timestamp}) : super(scope: AppEventScope.GLOBAL)"));
        assert!(code.find("_localEvents.add(event)").unwrap() < code.find("handleGlobalEvent(event, context)").unwrap());
        let test = PilotTest {
            name: "Save profile".into(), entry_page: Some(project.pages[0].id),
            expected_outcome: "Profile updated".into(), restart_before_test: true,
            ..Default::default()
        };
        project.test_groups.push(TestGroup { name: "Profile".into(), tests: vec![test], ..Default::default() });
        let code = tests_file(&project).unwrap().text;
        assert!(code.contains("// Expected outcome Profile updated"));
        assert!(code.contains("// Restart before test true"));
        let restored: Project = serde_json::from_str(&serde_json::to_string(&project).unwrap()).unwrap();
        assert_eq!(restored, project);
    }

    #[test]
    fn enum_rules() {
        let a = EnumDef { name: "Status".into(), values: vec!["a".into(), "b".into()], ..Default::default() };
        assert!(enum_error(&a, &[a.clone()]).is_none());
        assert!(enum_error(&a, &[a.clone(), a.clone()]).unwrap().starts_with("Duplicate enum name"));
        let s = EnumDef { name: "String".into(), values: vec!["a".into()], ..Default::default() };
        assert_eq!(enum_error(&s, &[s.clone()]).as_deref(), Some("Enum cannot be named \"String\""));
        let d = EnumDef { name: "X".into(), values: vec!["a".into(), "a".into()], ..Default::default() };
        assert!(enum_error(&d, &[d.clone()]).unwrap().contains("Duplicate enum value"));
    }

    #[test]
    fn api_urls_and_paths() {
        let g = ApiGroup { name: "G".into(), base_url: "https://x.io/".into(), headers: vec![] };
        let c = ApiCall { url: "users/[id]".into(), query: vec![kv("q", "a b")], ..Default::default() };
        assert_eq!(full_url(&c, Some(&g), &[("id".into(), "7".into())]), "https://x.io/users/7?q=a%20b");
        let j: serde_json::Value = serde_json::from_str(r#"{"data":[{"name":"A"},{"name":"B"}],"n":2}"#).unwrap();
        assert_eq!(eval_path(&j, "$.data[:].name").unwrap(), serde_json::json!(["A", "B"]));
        assert_eq!(eval_path(&j, "$.data[1].name").unwrap(), serde_json::json!("B"));
        assert!(recommend_paths(&j).iter().any(|p| p.0 == "$.data[:].name"));
    }

    #[test]
    fn generated_files_are_balanced() {
        let mut p = Project::blank("x");
        fill_sample(&mut p);
        // App events moved to codegen::app_events_file; it is checked here with the others.
        let mut files = extra_files(&p);
        assert_eq!(files.len(), 5);
        files.extend(crate::codegen::all_files(&p).into_iter().filter(|f| f.path == "lib/app_events/app_events.dart"));
        assert_eq!(files.len(), 6);
        for f in files {
            let mut depth = 0i32;
            let mut in_str = false;
            for ch in f.text.chars() {
                match ch {
                    '\'' => in_str = !in_str,
                    '{' | '(' | '[' if !in_str => depth += 1,
                    '}' | ')' | ']' if !in_str => depth -= 1,
                    _ => {}
                }
            }
            assert_eq!(depth, 0, "{}", f.path);
        }
    }
}
