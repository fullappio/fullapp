//! The `fullapp` MCP server the coding agents use to edit the builder's project, as FlutterFlow does: "Chat
//! with a coding agent that edits this FlutterFlow Studio project through the FlutterFlow MCP tools." (0x3f75360),
//! "Runs locally on your computer and uses FlutterFlow MCP to interact with your project." (0x3e8f350). The original
//! names its server `flutterflow_ai` (0x427ef60) and pre-approves it for the workspace with `mcp(flutterflow_ai/*)`
//! (0x3d3ff20, 0x4118ec0); here it is `fullapp` and `mcp(fullapp/*)`. Tool names follow the original's
//! project operations (add_page 0x4112b70, insert_widget 0x3de1480,
//! replace_widget 0x423b8b0, delete_widget 0x40553d0, move_widget 0x3e9da20, delete_page 0x3ee6730,
//! update_app_state 0x3c56b00, create_data_type 0x3ea0640).
//!
//! It runs as `fullapp --mcp-server <folder>` over stdio (JSON-RPC, one message per line) and edits
//! <folder>/fullapp/project.json; FullApp loads that file back into the builder after the agent's turn.

use crate::commands::{self, find_mut, root_mut, Command};
use crate::model::{DataType, Node, Project, VarType, Variable};
use serde_json::{json, Value};
use fullapp_kit::mcp::{McpContext, McpTool, McpTools};
use fullapp_kit::ProjectDirs;
use std::path::{Path, PathBuf};

pub const SERVER: &str = "fullapp";

/// The tools the JSON page editing of before the Dart files had (phase 6, PLAN_MIGRATION.md): kept, but said
/// deprecated so that agents take the Dart tools. They stay because they are the original FlutterFlow MCP's project
/// operations (add_page, insert_widget, replace_widget, delete_widget, move_widget: MECHANICS.md, flutterflow_ai), the
/// builder's AI chat names its calls by them (`ai_builder::flutterflow_tool`), and agents or scripts written for them
/// keep working; get_page and set_props are their reading and small-edit companions.
pub const DEPRECATED: [&str; 7] = ["get_page", "add_page", "insert_widget", "replace_widget", "set_props", "delete_widget", "move_widget"];

fn tools() -> Value {
    let page = json!({ "type": "string", "description": "Page or component name (or id)" });
    let widget_key = json!({ "type": ["integer", "string"], "description": "Only this widget of the page or component, with its children: its id (or its name)" });
    let widget = json!({ "type": "object", "description": "A widget: {\"kind\": \"Column\", \"props\": {...}, \"children\": [...]}. kind is a builder widget name (Column, Row, Container, Card, Stack, ListView, Text, Image, Icon, Button, TextField, Checkbox, Switch, DropDown, Calendar, ListTile...). Props left out get their defaults; copy the props of an existing widget of the same kind (get_page)." });
    let dart = json!({ "type": "string", "description": "The whole Dart text of the page or component (or of the widget, with widget)" });
    let old = |instead: &str, what: &str| format!("Deprecated: {instead}. {what}");
    json!([
        { "name": "get_project", "description": "Summary of the builder project the person is working on: pages, components, app state, data types, theme colours, start page.", "inputSchema": { "type": "object", "properties": {} } },
        { "name": "get_page_dart", "description": "One page or component as Dart, the file fullapp/dsl/ has for it (see fullapp/dsl/README.md): Page(id:, name:, route:, root: Column(...)) with every widget as Kind(id:, props under their Flutter names: fontSize, mainAxisAlignment..., children: [...]), each listing only what differs from a new widget. Edit it and send it back with apply_page_dart. On a big page, read only what you change: outline: true lists its widgets (kind, id, name, text) without their settings; widget: <id> gives that widget and its children as Dart, to send back with apply_page_dart(page, widget, dart).", "inputSchema": { "type": "object", "properties": { "page": page, "widget": widget_key, "outline": { "type": "boolean", "description": "Only the tree of the page's widgets: kind, id, name, text" } }, "required": ["page"] } },
        { "name": "apply_page_dart", "description": "Replace a page or component by its Dart text (as get_page_dart gives it, edited), in one step; with widget, replace only that widget (and its children) by its Dart text (get_page_dart with widget, edited), the rest of the page unchanged. Keep the id of every widget you keep; a new widget has no id. A page that doesn't exist yet is added (page: its name). The same checks as --apply-dart: a mistake in the Dart (said with its line:column, widget and fix) or an error the change leaves in the project (said with its page and widget; the problems that were there before your turn don't count) refuses the whole text and changes nothing, with every problem said. Returns the warnings and the project's diagnostics.", "inputSchema": { "type": "object", "properties": { "page": page, "widget": widget_key, "dart": dart }, "required": ["page", "dart"] } },
        { "name": "check_page_dart", "description": "Check a page's or component's Dart text (or one widget's, with widget) exactly as apply_page_dart would, and write nothing: the same reading, the same checks of the project it would make, the same report. Use it to try a form you aren't sure of (an action, a binding…) instead of adding a test page to the person's project.", "inputSchema": { "type": "object", "properties": { "page": page, "widget": widget_key, "dart": dart }, "required": ["dart"] } },
        { "name": "get_schema", "description": format!("The props a widget kind takes (name, type, default, choices, help), for the kinds described so far ({}). Use these names in the Dart.", crate::widgets::described_kinds()), "inputSchema": { "type": "object", "properties": { "kind": { "type": "string" } }, "required": ["kind"] } },
        { "name": "get_formats", "description": format!("How the parts of a page that aren't widget props are written in the Dart (and JSON): actions (flows, on_load) with every action and its fields, triggers, conditions, a widget's value read by an action; bindings of props to variables; generated (dynamic) children; animations; a page's params and state; components' parameters and an instance's arguments; variables. Read it before writing any of them. topic: {}; without one, all of them (the same as fullapp/dsl/FORMATS.md).", crate::dsl::formats::TOPICS.iter().map(|(t, _)| *t).collect::<Vec<_>>().join(", ")), "inputSchema": { "type": "object", "properties": { "topic": { "type": "string", "enum": crate::dsl::formats::TOPICS.iter().map(|(t, _)| *t).collect::<Vec<_>>() } } } },
        { "name": "get_diagnostics", "description": "Check the project like the builder does: every error to fix with the page and widget it is on, warnings, and the problems that were there before your changes.", "inputSchema": { "type": "object", "properties": {} } },
        { "name": "get_widget_code", "description": "The Flutter code the builder generates for one widget (and its children).", "inputSchema": { "type": "object", "properties": { "page": page, "widget_id": { "type": "integer" } }, "required": ["page", "widget_id"] } },
        { "name": "delete_page", "description": "Delete a page (deleting its Dart file doesn't).", "inputSchema": { "type": "object", "properties": { "page": page }, "required": ["page"] } },
        { "name": "update_app_state", "description": "Add or change an app state variable (app state isn't in the Dart files).", "inputSchema": { "type": "object", "properties": { "name": { "type": "string" }, "type": { "type": "string", "enum": ["String", "Integer", "Double", "Boolean", "Color", "DateTime", "ImagePath", "DataType", "Enum"] }, "is_list": { "type": "boolean" }, "default": { "type": "string" }, "persisted": { "type": "boolean" }, "data_type": { "type": "string" } }, "required": ["name", "type"] } },
        { "name": "create_data_type", "description": "Add or replace a data type (a struct) with its fields (data types aren't in the Dart files).", "inputSchema": { "type": "object", "properties": { "name": { "type": "string" }, "fields": { "type": "array", "items": { "type": "object", "properties": { "name": { "type": "string" }, "type": { "type": "string" }, "is_list": { "type": "boolean" } }, "required": ["name", "type"] } } }, "required": ["name", "fields"] } },
        { "name": "get_page", "description": old("get_page_dart (outline: true for the widget tree)", "One page or component with its whole widget tree as JSON (ids, kinds, props), each widget listing only what differs from a new widget of its kind."), "inputSchema": { "type": "object", "properties": { "page": page }, "required": ["page"] } },
        { "name": "add_page", "description": old("apply_page_dart with a new page's name", "Add a page to the project, optionally with its widget tree as JSON."), "inputSchema": { "type": "object", "properties": { "name": { "type": "string" }, "route": { "type": "string" }, "root": widget, "set_initial": { "type": "boolean", "description": "Make it the page the app opens on" } }, "required": ["name"] } },
        { "name": "insert_widget", "description": old("apply_page_dart with the parent widget", "Insert a widget as JSON (with its children) into a page, under parent_id (default: the page's root) at index (default: last)."), "inputSchema": { "type": "object", "properties": { "page": page, "parent_id": { "type": "integer" }, "index": { "type": "integer" }, "widget": widget }, "required": ["page", "widget"] } },
        { "name": "replace_widget", "description": old("apply_page_dart with widget", "Replace a widget (and its children) by a new one written as JSON."), "inputSchema": { "type": "object", "properties": { "page": page, "widget_id": { "type": "integer" }, "widget": widget }, "required": ["page", "widget_id", "widget"] } },
        { "name": "set_props", "description": old("apply_page_dart with widget", "Change some props of one widget, the others kept: props as get_page shows them, e.g. {\"font_size\": 28}."), "inputSchema": { "type": "object", "properties": { "page": page, "widget_id": { "type": "integer" }, "props": { "type": "object" } }, "required": ["page", "widget_id", "props"] } },
        { "name": "delete_widget", "description": old("apply_page_dart without the widget", "Delete a widget and its children."), "inputSchema": { "type": "object", "properties": { "page": page, "widget_id": { "type": "integer" } }, "required": ["page", "widget_id"] } },
        { "name": "move_widget", "description": old("apply_page_dart with the widget moved", "Move a widget under another parent."), "inputSchema": { "type": "object", "properties": { "page": page, "widget_id": { "type": "integer" }, "parent_id": { "type": "integer" }, "index": { "type": "integer" } }, "required": ["page", "widget_id", "parent_id"] } }
    ])
}

/// The `widget` argument of the Dart tools: an id, or a widget's name.
fn widget_arg(a: &Value) -> Option<String> {
    match a.get("widget")? {
        Value::Number(n) => Some(n.to_string()),
        Value::String(s) if !s.trim().is_empty() => Some(s.trim().to_string()),
        _ => None,
    }
}

fn file(dir: &Path) -> PathBuf {
    dir.join(crate::ai_builder::PROJECT_FILE)
}

fn load(dir: &Path) -> Result<Project, String> {
    let text = std::fs::read_to_string(file(dir)).map_err(|e| format!("can't read the project: {e}"))?;
    let base: Project = crate::model::project_from_json(&text).map_err(|e| format!("the project file is damaged: {e}"))?;
    // This process counts ids from 1: what the tools add gets ids above the project's.
    crate::model::bump_ids(&base);
    Ok(base)
}

/// Write the project the tools changed (from `before`): project.json, and the Dart files of fullapp/dsl/ that
/// follow it (those the agent isn't editing).
fn save(dir: &Path, before: &Project, p: &Project) -> Result<(), String> {
    std::fs::write(file(dir), crate::model::project_to_json(p)).map_err(|e| e.to_string())?;
    if dir.join(crate::dsl::workspace::DIR).is_dir() {
        crate::dsl::workspace::refresh(dir, before, p, &[]).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// A widget the agent described, completed with defaults and given fresh ids. It is completed from a new widget of its
/// own kind (`ai_builder::fix_node`), or from a new page's root of its kind when it is a page's root (`page_root`:
/// `add_page`, `replace_widget` of a page's root; `ai_builder::fix_page_root`), as the agent's views show it and the
/// Dart reader reads it; never from a new page's Column (a Text came with Fill / Fill and a Column's alignments).
fn widget(v: &Value, page_root: bool) -> Result<Node, String> {
    let mut v = v.clone();
    // ids always fresh: the builder gives them
    fn clear(v: &mut Value) {
        if let Some(o) = v.as_object_mut() {
            o.insert("id".into(), json!(0));
            if let Some(c) = o.get_mut("children").and_then(|c| c.as_array_mut()) {
                c.iter_mut().for_each(clear);
            }
        }
    }
    clear(&mut v);
    crate::widgets::normalize_hex_colors(&mut v);
    // Completed here, so the root has its id: the page around it below no longer gives it a new page's root.
    let mut seen = std::collections::HashSet::new();
    match page_root {
        true => crate::ai_builder::fix_page_root(&mut v, &mut seen)?,
        false => crate::ai_builder::fix_node(&mut v, &mut seen)?,
    }
    // Written in this build's format: no format step runs on it (format 3 would turn a SlidableListTile's ListTile
    // props back into a new tile's).
    let mut wrap = json!({ "format_version": crate::model::PROJECT_FORMAT, "pages": [{ "id": 1, "name": "W", "root": v }] });
    let (p, unknown) = crate::ai_builder::load_agent_project_checked(&wrap.take().to_string(), &Project::blank("W"))?;
    // A field that doesn't exist would be dropped without a word: refuse the widget and say which one.
    if !unknown.is_empty() {
        return Err(format!("Nothing was changed:\n{}", unknown.iter().map(|u| format!("- {}", u.trim_start_matches("W › "))).collect::<Vec<_>>().join("\n")));
    }
    Ok(p.pages[0].root.clone())
}

pub(crate) fn outline(n: &Node, depth: usize, out: &mut String) {
    let label = if n.props.text().is_empty() { String::new() } else { format!(" \"{}\"", n.props.text().chars().take(40).collect::<String>()) };
    out.push_str(&format!("{}- {:?} #{}{}{}\n", "  ".repeat(depth), n.kind, n.id, if n.name.is_empty() { String::new() } else { format!(" ({})", n.name) }, label));
    for c in &n.children {
        outline(c, depth + 1, out);
    }
}

fn id(a: &Value, k: &str) -> Result<u64, String> {
    match a.get(k) {
        None | Some(Value::Null) => Err(format!("{k} is missing")),
        Some(x) => x.as_u64().or_else(|| x.as_str().and_then(|t| t.trim().trim_start_matches('#').parse().ok()))
            .ok_or(format!("{k} must be a widget's id, a whole number ≥ 0 (get_page_dart with outline: true lists them), not {x}")),
    }
}

fn s<'a>(a: &'a Value, k: &str) -> &'a str {
    a.get(k).and_then(|x| x.as_str()).unwrap_or("")
}

/// Run one tool against the project in `dir`.
pub fn call(dir: &Path, name: &str, a: &Value) -> Result<String, String> {
    // A page given by its id (`page: 110`) was read as no page at all ("no page or component named ").
    let mut a = a.clone();
    if let Some(page) = a.get_mut("page").filter(|v| v.is_number()) {
        *page = Value::String(page.to_string());
    }
    let a = &a;
    let mut p = load(dir)?;
    let before = p.clone();
    let mut after = String::new();
    let out = match name {
        "get_project" => {
            let mut o = format!("Project \"{}\" (package {})\nStart page: {}\nPages:\n", p.name, p.package_name, p.pages.iter().find(|pg| pg.id == p.initial_page).map(|pg| pg.name.as_str()).unwrap_or("?"));
            for pg in &p.pages {
                o.push_str(&format!("- {} (id {}, route {})\n", pg.name, pg.id, pg.route));
            }
            o.push_str("Components:\n");
            for c in &p.components {
                o.push_str(&format!("- {} (id {})\n", c.name, c.id));
            }
            o.push_str(&format!("App state: {}\n", p.app_state.iter().map(|v| format!("{} ({:?}{})", v.name, v.ty, if v.is_list { " list" } else { "" })).collect::<Vec<_>>().join(", ")));
            o.push_str(&format!("Data types: {}\n", p.data_types.iter().map(|d| d.name.clone()).collect::<Vec<_>>().join(", ")));
            o.push_str(&format!("Theme colours: {}\n", serde_json::to_value(&p.theme).ok().and_then(|t| t.as_object().map(|m| m.keys().cloned().collect::<Vec<_>>().join(", "))).unwrap_or_default()));
            // The names the custom code reads (codegen::custom_rewrite), as the export writes them.
            let names = &crate::codegen::Names::STANDARD;
            o.push_str(&format!("Exported code: standard Flutter (support files in lib/{}/)\n", names.support_dir));
            o.push_str(&format!("Custom code (actions, functions, widgets) is standard Flutter: {}\n", crate::codegen::custom_rewrite::NAMES_FOR_AI));
            return Ok(o);
        }
        "get_page" => {
            let r = root_mut(&mut p, s(a, "page"))?.clone();
            let mut o = String::new();
            outline(&r, 0, &mut o);
            // A page's root is shown against a new page's root (no Fill / Fill on every page); a component's against
            // a new widget of its kind.
            let tree = match crate::dsl::workspace::find(&p, s(a, "page")) {
                Some((true, _)) => crate::ai_builder::compact_page_root(&r),
                _ => crate::ai_builder::compact_node(&r),
            };
            return Ok(format!("{o}\nFull tree:\n{tree}"));
        }
        "get_page_dart" => {
            let missing = || format!("no page or component named {}", s(a, "page"));
            if a.get("outline").and_then(|o| o.as_bool()) == Some(true) {
                return crate::dsl::workspace::outline_of(&p, s(a, "page")).ok_or_else(missing);
            }
            return match widget_arg(a) {
                Some(w) => crate::dsl::workspace::widget_text_of(&p, s(a, "page"), &w),
                None => crate::dsl::workspace::text_of(&p, s(a, "page")).ok_or_else(missing),
            };
        }
        // check_page_dart: everything apply_page_dart does (dsl::workspace::put), then nothing written.
        "apply_page_dart" | "check_page_dart" => {
            let check = name == "check_page_dart";
            let dart = s(a, "dart");
            if dart.trim().is_empty() {
                return Err("dart is missing: the whole Dart text of the page (get_page_dart)".into());
            }
            let target = Some(s(a, "page")).filter(|t| !t.trim().is_empty()).map(str::to_string);
            // The same checks as --apply-dart (dsl::workspace::put): a problem in the Dart, or an error the change
            // adds to the project (known issues apart), refuses it and changes nothing.
            let folder = file(dir).parent().map(Path::to_path_buf).unwrap_or_default();
            let put = crate::dsl::workspace::put(&folder, &[crate::dsl::workspace::Source { shown: String::new(), text: Ok(dart.to_string()), target, widget: widget_arg(a) }])?;
            let unchanged = if check { "Checked only, nothing was changed" } else { "Nothing was changed" };
            if !put.dart_errors.is_empty() {
                let n = put.dart_errors.len();
                return Err(format!("{unchanged}: {n} problem{} in the Dart:\n{}", if n == 1 { "" } else { "s" }, put.dart_errors.join("\n")));
            }
            let item = put.items.first().ok_or("nothing was read from the Dart")?;
            if !put.warnings.is_empty() {
                after.push_str(&format!("\nWarnings:\n{}", put.warnings.iter().map(|w| format!("- {w}")).collect::<Vec<_>>().join("\n")));
            }
            if !item.changed {
                return Ok(format!("Nothing to change: this Dart is the {} as it is.{after}", item.what));
            }
            if !put.ok {
                return Err(format!("{unchanged}: with this Dart the project would have errors. Fix them in the Dart (or first elsewhere, when they are on another page), then send it again.\n{}{after}", put.report));
            }
            if check {
                let verb = if put.start.pages.iter().any(|pg| pg.id == item.id) || put.start.components.iter().any(|c| c.id == item.id) { "change" } else { "add" };
                return Ok(format!("Checked only, nothing was written: applied with apply_page_dart, this Dart would {verb} the {}.{after}\nDiagnostics:\n{}", item.what, put.report));
            }
            after.push_str(&format!("\nDiagnostics:\n{}", put.report));
            let message = item.message.clone();
            p = put.project;
            message
        }
        "get_diagnostics" => return Ok(crate::ai_builder::check_report(&file(dir)).1),
        // A separate tool rather than get_schema(kind: "actions"): get_schema describes a widget kind's props, its
        // `kind` is a widget kind; these formats aren't any widget's (an unknown kind there points here).
        "get_formats" => {
            return match s(a, "topic").trim() {
                "" => Ok(crate::dsl::formats::all()),
                t => crate::dsl::formats::topic(t).ok_or_else(|| format!("unknown topic {t}\n{}", crate::dsl::formats::index())),
            };
        }
        "get_schema" => {
            let kind: crate::model::Kind = serde_json::from_value(json!(s(a, "kind"))).map_err(|_| {
                let topic = crate::dsl::formats::topic(s(a, "kind")).map(|_| format!(": get_formats(topic: \"{}\") describes it", s(a, "kind").trim().to_lowercase())).unwrap_or_default();
                format!("unknown widget kind {}{topic}. Actions, bindings, generated children, page and component fields aren't widgets: see get_formats.", s(a, "kind"))
            })?;
            return crate::widgets::schema(&crate::codegen::Names::STANDARD, kind)
                .map(|schema| serde_json::to_string_pretty(&schema).unwrap_or_default())
                .ok_or(format!("{kind:?} isn't described in the registry yet: its props are the stored fields get_page shows"));
        }
        "get_widget_code" => {
            let wid = id(a, "widget_id")?;
            let n = find_mut(root_mut(&mut p, s(a, "page"))?, wid).ok_or(format!("no widget #{wid} on that page"))?.clone();
            return Ok(crate::codegen::widget_code(&p, &n));
        }
        "add_page" => {
            let root = a.get("root").map(|r| widget(r, true)).transpose()?;
            let route = Some(s(a, "route").to_string());
            let set_initial = a.get("set_initial").and_then(|x| x.as_bool()).unwrap_or(false);
            commands::apply(&mut p, Command::AddPage { name: s(a, "name").to_string(), route, root, set_initial })?
        }
        "delete_page" => commands::apply(&mut p, Command::DeletePage { page: s(a, "page").to_string() })?,
        "insert_widget" => {
            let widget = widget(a.get("widget").ok_or("widget is missing")?, false)?;
            let parent_id = a.get("parent_id").and_then(|x| x.as_u64());
            let index = a.get("index").and_then(|x| x.as_u64()).map(|i| i as usize);
            commands::apply(&mut p, Command::InsertWidget { page: s(a, "page").to_string(), parent_id, index, widget })?
        }
        "replace_widget" => {
            let widget_id = id(a, "widget_id")?;
            // A page's root is read as the page shows it (get_page compares it with a new page's root).
            let page_root = crate::dsl::workspace::find(&p, s(a, "page")).is_some_and(|(page, _)| page) && root_mut(&mut p, s(a, "page"))?.id == widget_id;
            let widget = widget(a.get("widget").ok_or("widget is missing")?, page_root)?;
            commands::apply(&mut p, Command::ReplaceWidget { page: s(a, "page").to_string(), widget_id: id(a, "widget_id")?, widget })?
        }
        "set_props" => {
            let props = a.get("props").cloned().ok_or("props is missing")?;
            commands::apply(&mut p, Command::SetProps { page: s(a, "page").to_string(), widget_id: id(a, "widget_id")?, props })?
        }
        "delete_widget" => commands::apply(&mut p, Command::DeleteWidget { page: s(a, "page").to_string(), widget_id: id(a, "widget_id")? })?,
        "move_widget" => {
            let index = a.get("index").and_then(|x| x.as_u64()).map(|i| i as usize);
            commands::apply(&mut p, Command::MoveWidget { page: s(a, "page").to_string(), widget_id: id(a, "widget_id")?, parent_id: id(a, "parent_id")?, index })?
        }
        "update_app_state" => {
            let ty: VarType = serde_json::from_value(json!(s(a, "type"))).map_err(|_| format!("unknown type {}", s(a, "type")))?;
            let mut v = Variable::new(s(a, "name"), ty, s(a, "default"));
            v.is_list = a.get("is_list").and_then(|x| x.as_bool()).unwrap_or(false);
            v.persisted = a.get("persisted").and_then(|x| x.as_bool()).unwrap_or(false);
            v.data_type = s(a, "data_type").to_string();
            commands::apply(&mut p, Command::SetAppState(v))?
        }
        "create_data_type" => {
            let mut fields = vec![];
            for f in a.get("fields").and_then(|x| x.as_array()).cloned().unwrap_or_default() {
                let ty: VarType = serde_json::from_value(json!(s(&f, "type"))).map_err(|_| format!("unknown type {}", s(&f, "type")))?;
                let mut v = Variable::new(s(&f, "name"), ty, "");
                v.is_list = f.get("is_list").and_then(|x| x.as_bool()).unwrap_or(false);
                fields.push(v);
            }
            commands::apply(&mut p, Command::SetDataType(DataType { name: s(a, "name").to_string(), fields, folder: String::new() }))?
        }
        other => return Err(format!("unknown tool {other}")),
    };
    // the generated code must still build from it
    let _ = crate::codegen::all_files(&p);
    save(dir, &before, &p)?;
    Ok(format!("{out}. The builder shows it after this turn.{after}"))
}

pub const TOOLS: McpTools = McpTools { prefix: "build", list: build_tools, call: build_call };

fn build_tools() -> Vec<McpTool> {
    tools().as_array().into_iter().flatten().map(|t| McpTool {
        name: t["name"].as_str().unwrap_or_default().to_string(),
        description: t["description"].as_str().unwrap_or_default().to_string(),
        input_schema: t["inputSchema"].clone(),
    }).collect()
}

fn build_call(context: &McpContext, name: &str, a: &Value) -> Result<String, String> {
    call(&context.dir, name, a)
}

// A panic is the tool's error and the server stays up; nothing was saved, saving comes last.
fn guarded(run: impl FnOnce() -> Result<String, String>) -> Result<String, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)).unwrap_or_else(|e| {
        let why = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
        Err(format!("FullApp failed on this call ({why}); nothing was changed. Please report it; try another way meanwhile."))
    })
}

pub(crate) struct Studios {
    context: McpContext,
    studios: Vec<McpTools>,
}

impl Studios {
    pub(crate) fn new(dir: &Path) -> Studios {
        let project = std::fs::read_to_string(file(dir).with_file_name(crate::ai_builder::MEDIA_PROJECT_FILE))
            .ok().map(|p| PathBuf::from(p.trim())).filter(|p| p.exists()).map(ProjectDirs::new);
        Studios {
            context: McpContext { dir: dir.to_path_buf(), project },
            studios: crate::shell::registered().filter_map(|info| info.mcp_tools).collect(),
        }
    }

    fn resolve<'a>(&self, name: &'a str) -> Option<(&McpTools, &'a str)> {
        let has = |studio: &McpTools, tool: &str| (studio.list)().iter().any(|t| t.name == tool);
        self.studios.iter().find_map(|studio| name.strip_prefix(studio.prefix).and_then(|rest| rest.strip_prefix('_')).filter(|tool| has(studio, tool)).map(|tool| (studio, tool)))
            .or_else(|| self.studios.iter().find(|studio| has(studio, name)).map(|studio| (studio, name)))
    }
}

impl fullapp_agent::mcp::Tools for Studios {
    fn list(&self) -> Vec<fullapp_agent::mcp::Tool> {
        self.studios.iter().flat_map(|studio| (studio.list)().into_iter().map(move |t| fullapp_agent::mcp::Tool {
            name: format!("{}_{}", studio.prefix, t.name),
            description: t.description,
            input_schema: t.input_schema,
        })).collect()
    }

    fn call(&self, name: &str, arguments: &Value) -> Result<String, String> {
        let (studio, tool) = self.resolve(name).ok_or_else(|| format!("unknown tool {name}"))?;
        guarded(|| (studio.call)(&self.context, tool, arguments))
    }
}

pub fn serve(dir: &Path) {
    let info = fullapp_agent::mcp::ServerInfo { name: SERVER.into(), version: env!("CARGO_PKG_VERSION").into() };
    fullapp_agent::mcp::serve_stdio(&info, &Studios::new(dir));
}

pub fn server_for(exe: &Path, dir: &Path) -> fullapp_agent::turn::McpServer {
    fullapp_agent::turn::McpServer { name: SERVER.into(), command: exe.display().to_string(), args: vec!["--mcp-server".into(), dir.display().to_string()] }
}

/// How each agent is told about the server (the original registers its own per CLI: "registered flutterflow_ai MCP
/// for the agy CLI", 0x41c5ff0).
pub fn claude_config(exe: &Path, dir: &Path) -> String {
    server_for(exe, dir).claude_config()
}

pub fn unprefixed(tool: &str) -> &str {
    tool.strip_prefix("build_").unwrap_or(tool)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tools' odd inputs (chasse aux bugs): each refused with a message that says why, nothing written; or read
    /// as meant (a page by its id).
    #[test]
    fn odd_inputs_are_refused_with_a_reason() {
        let dir = std::env::temp_dir().join(format!("fullapp-mcp-odd-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        crate::ai_builder::write_project_file(&dir, &crate::model::Project::blank("Odd")).unwrap();
        let before = std::fs::read_to_string(file(&dir)).unwrap();
        let refused = |name: &str, a: Value| call(&dir, name, &a).unwrap_err();
        // Names the generated code can't use (`AppState().class`, `String get  => _;`, two fields `a`).
        // FlutterFlow's messages (variableNameValidator; its dialogs refuse these: shots/chasse-bugs/ff/C8).
        assert!(refused("update_app_state", json!({ "name": "class", "type": "String" })).contains("Cannot use \"class\" as it is a reserved keyword in Dart or already used by an existing library."));
        assert!(refused("update_app_state", json!({ "name": "", "type": "String" })).contains("Name cannot be empty"));
        assert!(refused("update_app_state", json!({ "name": "my var", "type": "String" })).contains("Name contains invalid character."));
        assert!(refused("create_data_type", json!({ "name": "", "fields": [] })).contains("Name cannot be empty"));
        assert!(refused("create_data_type", json!({ "name": "Empty", "fields": [] })).contains("Data Type \"Empty\" currently has no fields."));
        assert!(refused("create_data_type", json!({ "name": "Ab", "fields": [{ "name": "a", "type": "String" }] })).contains("Name must be at least 2 characters long."));
        assert!(refused("create_data_type", json!({ "name": "Ab", "fields": [{ "name": "ab", "type": "String" }, { "name": "ab", "type": "Integer" }] })).contains("Name \"ab\" already in use."));
        // A page whose name another page has.
        let home = load(&dir).unwrap().pages[0].clone();
        assert!(refused("add_page", json!({ "name": home.name })).contains("conflicts with"));
        // A widget's id that can't be one.
        assert!(refused("get_widget_code", json!({ "page": home.name, "widget_id": -1 })).contains("whole number ≥ 0"));
        // A child its parent can't hold (a Text under a Text), inserted or moved there.
        let text = load(&dir).unwrap().pages[0].root.id;
        call(&dir, "insert_widget", &json!({ "page": home.name, "widget": { "kind": "Text" } })).unwrap();
        let p = load(&dir).unwrap();
        let first = p.pages[0].root.children[0].id;
        assert!(refused("insert_widget", json!({ "page": home.name, "parent_id": first, "widget": { "kind": "Text" } })).contains("does not accept children"));
        call(&dir, "insert_widget", &json!({ "page": home.name, "widget": { "kind": "Text" } })).unwrap();
        let second = load(&dir).unwrap().pages[0].root.children[1].id;
        assert!(refused("move_widget", json!({ "page": home.name, "widget_id": second, "parent_id": first })).contains("does not accept children"));
        // A page given by its id.
        assert!(call(&dir, "get_page_dart", &json!({ "page": home.id })).unwrap().contains(&home.name));
        assert_ne!(text, 0);
        // What was refused wrote nothing: the file holds only the two Texts inserted.
        let after = load(&dir).unwrap();
        assert_eq!(after.app_state.len(), 0);
        assert_eq!(after.data_types.len(), 0);
        assert_eq!(after.pages.len(), 1);
        assert_ne!(std::fs::read_to_string(file(&dir)).unwrap(), before);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The agent sees a theme colour or text style a widget uses that the theme doesn't have (get_diagnostics): an
    /// error at the widget, which blocks the export.
    #[test]
    fn get_diagnostics_says_a_theme_name_the_theme_lacks() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/test-scratch/mcp-theme-names");
        let _ = std::fs::remove_dir_all(&dir);
        let mut p = Project::blank("Theme");
        p.theme.colors.push(crate::model::ThemeColor { name: "Brand".into(), light: [1, 2, 3, 255], dark: [1, 2, 3, 255] });
        let mut text = Node::new(crate::model::Kind::Text);
        *text.props.color_mut() = crate::model::ColorRef::theme("Brand");
        *text.props.style_mut() = "Title Large".into();
        let id = text.id;
        p.pages[0].root.children.push(text);
        crate::ai_builder::write_project_file(&dir, &p).unwrap();
        assert!(call(&dir, "get_diagnostics", &json!({})).unwrap().starts_with("OK:"));
        // The agent changes the theme in the file: the colour and the style go.
        p.theme.colors.retain(|c| c.name != "Brand");
        p.theme.styles.retain(|s| s.name != "Title Large");
        std::fs::write(file(&dir), crate::model::project_to_json(&p)).unwrap();
        let report = call(&dir, "get_diagnostics", &json!({})).unwrap();
        for said in [format!("HomePage › Text #{id}: the theme color « Brand » doesn't exist: choose it again"), format!("HomePage › Text #{id}: the theme text style « Title Large » doesn't exist: choose it again")] {
            assert!(report.starts_with("ERROR") && report.contains(&said), "{said}\n{report}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The tools that write a widget as JSON refuse a binding under a key the widget doesn't have, with the key meant
    /// (as the Dart reader does): it would do nothing. One the widget already had stays.
    #[test]
    fn tools_refuse_a_binding_the_widget_lacks() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/test-scratch/mcp-bindings");
        std::fs::create_dir_all(dir.join("fullapp")).unwrap();
        let mut p = Project::blank("Keys");
        p.app_state.push(Variable::new("userName", VarType::String, "Ann"));
        let mut old = Node::new(crate::model::Kind::ListTile);
        old.props.bindings.insert("title".into(), crate::bindings::Binding::new(crate::bindings::Source::AppState, "userName"));
        let old_id = old.id;
        p.pages[0].root.children.push(old);
        let page = p.pages[0].name.clone();
        crate::ai_builder::write_project_file(&dir, &p).unwrap();
        let bound = |key: &str| json!({ key: { "source": "AppState", "name": "userName" } });
        let said = "bindings: a ListTile has no binding 'title', it would do nothing; did you mean 'text'? (title is bound under 'text')";
        let e = call(&dir, "insert_widget", &json!({ "page": page, "widget": { "kind": "ListTile", "props": { "bindings": bound("title") } } })).unwrap_err();
        assert_eq!(e, format!("ListTile (new): {said}"));
        let e = call(&dir, "add_page", &json!({ "name": "Other", "root": { "kind": "Column", "children": [{ "kind": "ListTile", "props": { "bindings": bound("title") } }] } })).unwrap_err();
        assert_eq!(e, format!("ListTile (new): {said}"));
        let e = call(&dir, "set_props", &json!({ "page": page, "widget_id": old_id, "props": { "bindings": { "title": bound("title")["title"], "label": bound("x")["x"], "dense": bound("x")["x"], "zz": bound("x")["x"] } } })).unwrap_err();
        assert!(e.starts_with(&format!("Nothing was changed: ListTile #{old_id}: bindings: a ListTile has no binding 'zz'")), "{e}");
        assert!(load(&dir).unwrap() == p, "a refused change changed the project");
        // The keys it has are taken; the old one stays.
        call(&dir, "insert_widget", &json!({ "page": page, "widget": { "kind": "ListTile", "props": { "bindings": bound("text") } } })).unwrap();
        call(&dir, "set_props", &json!({ "page": page, "widget_id": old_id, "props": { "bindings": { "title": bound("title")["title"], "label": bound("x")["x"] } } })).unwrap();
        let q = load(&dir).unwrap();
        assert_eq!(q.pages[0].root.find(old_id).unwrap().props.bindings.keys().collect::<Vec<_>>(), ["label", "title"]);
        assert!(q.pages[0].root.children[1].props.bindings.contains_key("text"));
        // The JSON view's reader (ai_builder::fix_node) refuses it too.
        let mut v = json!({ "kind": "ListTile", "id": 0, "props": { "bindings": bound("title") } });
        assert_eq!(crate::ai_builder::fix_node(&mut v, &mut Default::default()).unwrap_err(), format!("ListTile (new): {said}"));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn tools_edit_the_project() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/test-scratch/mcp");
        std::fs::create_dir_all(dir.join("fullapp")).unwrap();
        let p = crate::codegen::kitchen_sink();
        // The agent's copy is a compact file (format 2 and later): the tools read it and write it the same way.
        crate::ai_builder::write_project_file(&dir, &p).unwrap();
        assert!(std::fs::read_to_string(file(&dir)).unwrap().contains(&format!("\"format_version\": {}", crate::model::PROJECT_FORMAT)));
        assert!(load(&dir).unwrap() == p);
        assert!(call(&dir, "get_project", &json!({})).unwrap().contains("Pages:"));
        call(&dir, "add_page", &json!({ "name": "Booking", "set_initial": true, "root": { "kind": "Column", "children": [{ "kind": "Text", "props": { "text": "Book" } }] } })).unwrap();
        let q = load(&dir).unwrap();
        let pg = q.pages.iter().find(|x| x.name == "Booking").unwrap();
        assert_eq!(q.initial_page, pg.id);
        assert_eq!(pg.root.children[0].props.text(), "Book");
        let t = call(&dir, "insert_widget", &json!({ "page": "Booking", "widget": { "kind": "Button", "props": { "text": "Save" } } })).unwrap();
        assert!(t.starts_with("Inserted widget #"));
        call(&dir, "update_app_state", &json!({ "name": "bookings", "type": "String", "is_list": true })).unwrap();
        assert!(load(&dir).unwrap().app_state.iter().any(|v| v.name == "bookings" && v.is_list));
        assert!(call(&dir, "insert_widget", &json!({ "page": "Booking", "widget": { "kind": "Spaceship" } })).is_err());
        let typo = call(&dir, "insert_widget", &json!({ "page": "Booking", "widget": { "kind": "Text", "props": { "text": "Hi", "fontsize": 28 } } })).unwrap_err();
        assert!(typo.starts_with("Nothing was changed") && typo.contains("did you mean \"font_size\"?"), "{typo}");
        let page = call(&dir, "get_page", &json!({ "page": "Booking" })).unwrap();
        assert!(page.contains("\"text\":\"Book\"") && page.len() < 4000, "{page}");
        let button = load(&dir).unwrap().pages.iter().find(|x| x.name == "Booking").unwrap().root.children[1].id;
        assert!(call(&dir, "get_widget_code", &json!({ "page": "Booking", "widget_id": button })).unwrap().contains("Save"));
        call(&dir, "set_props", &json!({ "page": "Booking", "widget_id": button, "props": { "text": "Book now" } })).unwrap();
        let after = load(&dir).unwrap();
        let b = after.pages.iter().find(|x| x.name == "Booking").unwrap().root.find(button).unwrap().clone();
        assert_eq!(b.props.text(), "Book now");
        assert!(call(&dir, "set_props", &json!({ "page": "Booking", "widget_id": button, "props": { "txt": "x" } })).unwrap_err().contains("did you mean \"text\"?"));
        let schema = call(&dir, "get_schema", &json!({ "kind": "Text" })).unwrap();
        assert!(schema.contains("\"fontSize\"") && schema.contains("\"textAlign\""), "{schema}");
        assert!(call(&dir, "get_schema", &json!({ "kind": "Spaceship" })).is_err());
        // The formats that aren't a widget's: get_formats, by topic or all; get_schema points there.
        assert_eq!(call(&dir, "get_formats", &json!({})).unwrap(), crate::dsl::formats::all());
        assert!(call(&dir, "get_formats", &json!({ "topic": "actions" })).unwrap().contains("{'NavigateTo': {'page': 12}}"));
        assert!(call(&dir, "get_formats", &json!({ "topic": "bogus" })).unwrap_err().contains("- bindings: "));
        let actions = call(&dir, "get_schema", &json!({ "kind": "actions" })).unwrap_err();
        assert!(actions.contains("get_formats(topic: \"actions\") describes it"), "{actions}");
        assert!(tools().as_array().unwrap().iter().any(|t| t["name"] == "get_formats" && t["inputSchema"]["properties"]["topic"]["enum"].as_array().unwrap().len() == crate::dsl::formats::TOPICS.len()));
        assert!(call(&dir, "get_diagnostics", &json!({})).unwrap().starts_with("OK:") || call(&dir, "get_diagnostics", &json!({})).unwrap().starts_with("ERROR:"));
        assert!(call(&dir, "delete_page", &json!({ "page": "Nope" })).is_err());
        // What the tools saved is a compact file that the builder loads back with every change.
        let saved = std::fs::read_to_string(file(&dir)).unwrap();
        assert!(saved.contains(&format!("\"format_version\": {}", crate::model::PROJECT_FORMAT)) && saved.len() < serde_json::to_string_pretty(&after).unwrap().len() / 5);
        let loaded = crate::ai_builder::load_agent_project(&saved, &p).unwrap();
        assert!(loaded == load(&dir).unwrap());
        assert_eq!(loaded.pages.iter().find(|x| x.name == "Booking").unwrap().root.find(button).unwrap().props.text(), "Book now");
    }

    /// A widget inserted or replacing another is completed from a new widget of its own kind, a page's root from a new
    /// page's root of its kind, as the Dart reader does (they once came with a new page's Column: a Text inserted
    /// without a size got Fill / Fill, a Column's alignments…); written in this build's format, no format step runs
    /// on them (a SlidableListTile's ListTile props were turned back into a new tile's).
    #[test]
    fn inserted_widgets_are_completed_from_their_own_kind() {
        use crate::model::Kind;
        let dir = std::env::temp_dir().join(format!("fullapp-mcp-own-kind-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        crate::ai_builder::write_project_file(&dir, &crate::codegen::kitchen_sink()).unwrap();
        call(&dir, "add_page", &json!({ "name": "Own", "root": { "kind": "Column" } })).unwrap();
        call(&dir, "insert_widget", &json!({ "page": "Own", "widget": { "kind": "Text", "props": { "text": "Hi" } } })).unwrap();
        call(&dir, "insert_widget", &json!({ "page": "Own", "widget": { "kind": "Column", "children": [{ "kind": "Container" }] } })).unwrap();
        call(&dir, "insert_widget", &json!({ "page": "Own", "widget": { "kind": "SlidableListTile", "props": { "list_tile": { "dense": true } } } })).unwrap();
        let q = load(&dir).unwrap();
        let page = q.pages.iter().find(|pg| pg.name == "Own").unwrap();
        let own = |k: Kind| crate::widgets::template(k).props;
        // The page's root: a new page's root (Fill / Fill), as get_page shows it.
        assert!(page.root.props == crate::model::Page::new("Own").root.props);
        let text = &page.root.children[0];
        let mut expected = own(Kind::Text);
        *expected.text_mut() = "Hi".into();
        assert!(text.props == expected, "{:?} / {:?}: {:?}", text.props.width_mode, text.props.height_mode, crate::ai_builder::compact_node(text));
        assert!(page.root.children[1].props == own(Kind::Column) && page.root.children[1].children[0].props == own(Kind::Container));
        assert!(page.root.children[2].props.list_tile().dense);
        // Replacing a widget: its own kind too; replacing the page's root: a new page's root.
        let tid = text.id;
        call(&dir, "replace_widget", &json!({ "page": "Own", "widget_id": tid, "widget": { "kind": "Icon" } })).unwrap();
        call(&dir, "replace_widget", &json!({ "page": "Own", "widget_id": page.root.id, "widget": { "kind": "Column", "children": [{ "kind": "Row" }] } })).unwrap();
        let q = load(&dir).unwrap();
        let page = q.pages.iter().find(|pg| pg.name == "Own").unwrap();
        assert!(page.root.props == crate::model::Page::new("Own").root.props);
        assert!(page.root.children[0].props == own(Kind::Row));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// get_page_dart, then apply_page_dart: unchanged, nothing changes; with a mistake, nothing changes and the
    /// problem is said where it is; edited, the page is replaced in one step (one write of project.json, which the
    /// builder takes as one change: one undo).
    #[test]
    fn pages_go_back_and_forth_as_dart() {
        let dir = std::env::temp_dir().join(format!("fullapp-mcp-dart-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let p = crate::model::project_from_json(&std::fs::read_to_string("golden/projects/tasks.json").unwrap()).unwrap();
        crate::ai_builder::write_project_file(&dir, &p).unwrap();
        let before = load(&dir).unwrap();
        let saved = std::fs::read(file(&dir)).unwrap();
        let dsl_file = dir.join(crate::dsl::workspace::DIR).join("pages/tasks_page.dart");
        let dart = call(&dir, "get_page_dart", &json!({ "page": "taskspage" })).unwrap();
        assert_eq!(dart, std::fs::read_to_string(&dsl_file).unwrap());
        let out = call(&dir, "apply_page_dart", &json!({ "page": "TasksPage", "dart": dart })).unwrap();
        assert!(out.starts_with("Nothing to change: this Dart is the page TasksPage (id "), "{out}");
        assert!(load(&dir).unwrap() == before && std::fs::read(file(&dir)).unwrap() == saved);
        let e = call(&dir, "apply_page_dart", &json!({ "page": "TasksPage", "dart": dart.replacen("Text(", "Txt(", 1) })).unwrap_err();
        assert!(e.starts_with("Nothing was changed: 1 problem in the Dart:\n") && e.ends_with(": unknown widget Txt; did you mean Text?"), "{e}");
        assert!(std::fs::read(file(&dir)).unwrap() == saved, "a refused text changed the project");
        let page = before.pages.iter().find(|pg| pg.name == "TasksPage").unwrap();
        let mut text = None;
        page.root.walk(&mut |n| if n.kind == crate::model::Kind::Text && text.is_none() { text = Some((n.id, n.props.text().clone())) });
        let (text_id, old) = text.unwrap();
        let edited = dart.replacen(&format!("Text({}", crate::dsl::string(&old)), "Text('Edited with MCP'", 1);
        let out = call(&dir, "apply_page_dart", &json!({ "page": "TasksPage", "dart": edited })).unwrap();
        assert!(out.starts_with(&format!("Replaced page TasksPage (id {}). ", page.id)) && out.contains("\nDiagnostics:\nOK: 2 pages"), "{out}");
        let after = load(&dir).unwrap();
        let changed = after.pages.iter().find(|pg| pg.id == page.id).unwrap();
        assert_eq!(changed.root.find(text_id).unwrap().props.text(), "Edited with MCP");
        let mut expected = before.clone();
        *expected.pages.iter_mut().find(|pg| pg.id == page.id).unwrap() = changed.clone();
        assert!(after == expected, "more than the page changed");
        // What the builder does with it: one change, so one undo brings `before` back.
        assert!(crate::ai_builder::merge_agent(Some(&before), &before, &after).unwrap().0 == after);
        // The page's Dart file, untouched by the agent, follows.
        assert_eq!(std::fs::read_to_string(&dsl_file).unwrap(), crate::dsl::page_to_dart(&after, changed));
        // A component, and a new page.
        let component = call(&dir, "get_page_dart", &json!({ "page": "Component1" })).unwrap();
        assert!(component.starts_with("// FullApp component \"Component1\""), "{component}");
        assert!(call(&dir, "apply_page_dart", &json!({ "page": "Component1", "dart": component })).unwrap().starts_with("Nothing to change"));
        let out = call(&dir, "apply_page_dart", &json!({ "page": "Login", "dart": "Page(name: 'Login', root: Column(children: [Text(text: 'Hi')]))" })).unwrap();
        assert!(out.starts_with("Added page Login (id "), "{out}");
        assert!(dir.join(crate::dsl::workspace::DIR).join("pages/login.dart").exists());
        assert!(call(&dir, "get_page_dart", &json!({ "page": "Nope" })).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// apply_page_dart checks like --apply-dart (both are dsl::workspace::put): a page that leaves a new error in the
    /// project is refused with the error and where it is (page, widget), and nothing changes, neither project.json
    /// nor the Dart files; an error listed in known-issues.txt (there before the turn) doesn't block.
    #[test]
    fn apply_page_dart_refuses_new_project_errors_like_apply_dart() {
        let dir = std::env::temp_dir().join(format!("fullapp-mcp-strict-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut p = Project::blank("Strict");
        // The person's error, there before the turn: known-issues.txt lists it.
        p.pages[0].on_load = vec![crate::model::Action::NavigateTo { page: 999 }];
        crate::ai_builder::write_project_file(&dir, &p).unwrap();
        let known = std::fs::read_to_string(dir.join("fullapp").join(crate::ai_builder::KNOWN_ISSUES_FILE)).unwrap();
        assert!(known.contains("Navigate action for HomePage set to page that doesn't exist."), "{known}");
        // It doesn't block a page that adds nothing wrong.
        let out = call(&dir, "apply_page_dart", &json!({ "page": "Login", "dart": "Page(name: 'Login', root: Column(children: [Text(text: 'Hi')]))" })).unwrap();
        assert!(out.starts_with("Added page Login (id ") && out.contains("\nDiagnostics:\nOK: 2 pages") && out.contains("Already there before this change"), "{out}");
        let dsl = dir.join(crate::dsl::workspace::DIR);
        let files = |d: &Path| -> Vec<(PathBuf, Vec<u8>)> {
            let mut v: Vec<(PathBuf, Vec<u8>)> = std::fs::read_dir(d.join("pages")).unwrap().flatten().map(|e| (e.path(), std::fs::read(e.path()).unwrap())).collect();
            v.sort();
            v
        };
        let (saved, dart_files) = (std::fs::read(file(&dir)).unwrap(), files(&dsl));
        // The same error made by the agent, on a new page and on a widget of an existing page: refused, every
        // error said with its page and widget, nothing changed.
        let broken = "Page(name: 'Broken', on_load: [{'NavigateTo': {'page': 999}}], root: Column(children: [Text(text: 'Oops')]))";
        let e = call(&dir, "apply_page_dart", &json!({ "page": "Broken", "dart": broken })).unwrap_err();
        assert!(e.starts_with("Nothing was changed: with this Dart the project would have errors.") && e.contains("ERROR: 1 problem to fix:\n- Broken: Navigate action for Broken set to page that doesn't exist."), "{e}");
        assert!(e.contains("Already there before this change"), "known issues are said apart: {e}");
        let login = call(&dir, "get_page_dart", &json!({ "page": "Login" })).unwrap();
        let button = login.replacen("Text(", "Button(text: 'Go', flows: [{'actions': [{'NavigateTo': {'page': 999}}], 'trigger': 'OnTap'}]),\n Text(", 1);
        assert!(button != login);
        let e = call(&dir, "apply_page_dart", &json!({ "page": "Login", "dart": button })).unwrap_err();
        assert!(e.starts_with("Nothing was changed: with this Dart the project would have errors.") && e.contains("- Login › Button #"), "{e}");
        assert!(std::fs::read(file(&dir)).unwrap() == saved && files(&dsl) == dart_files, "a refused page changed something");
        // --apply-dart refuses the same file for the same reason.
        let cli = dsl.join("pages/broken.dart");
        std::fs::write(&cli, broken).unwrap();
        let (ok, report) = crate::dsl::workspace::check(&cli, true);
        assert!(!ok && report.contains("ERROR: 1 problem to fix:\n- Broken: Navigate action for Broken set to page that doesn't exist.") && report.ends_with("Nothing was written: fix the errors above, then apply again."), "{report}");
        assert!(std::fs::read(file(&dir)).unwrap() == saved);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// check_page_dart: everything apply_page_dart does, and nothing written (T7 bench: without it, the agent tried
    /// its forms in pages it added to the person's project). The same refusals; a good text is said and not applied.
    #[test]
    fn check_page_dart_checks_like_apply_and_writes_nothing() {
        let dir = std::env::temp_dir().join(format!("fullapp-mcp-check-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        crate::ai_builder::write_project_file(&dir, &Project::blank("Check")).unwrap();
        let dsl = dir.join(crate::dsl::workspace::DIR);
        let saved = (std::fs::read(file(&dir)).unwrap(), std::fs::read_dir(dsl.join("pages")).unwrap().count());
        let unchanged = || (std::fs::read(file(&dir)).unwrap(), std::fs::read_dir(dsl.join("pages")).unwrap().count()) == saved;
        let probe = "Page(name: 'Probe', root: Column(children: [Button(text: 'Go', flows: [{'trigger': 'OnTap', 'actions': [{'ShowSnackBar': {'message': 'Hi'}}]}])]))";
        let e = call(&dir, "check_page_dart", &json!({ "dart": probe })).unwrap_err();
        assert!(e.starts_with("Checked only, nothing was changed: 1 problem in the Dart:\n1:") && e.contains("ShowSnackBar: millis is missing"), "{e}");
        assert_eq!(e.replacen("Checked only, nothing was changed", "Nothing was changed", 1), call(&dir, "apply_page_dart", &json!({ "dart": probe })).unwrap_err());
        let broken = "Page(name: 'Broken', on_load: [{'NavigateTo': {'page': 999}}], root: Column())";
        let e = call(&dir, "check_page_dart", &json!({ "dart": broken })).unwrap_err();
        assert!(e.starts_with("Checked only, nothing was changed: with this Dart the project would have errors.") && e.contains("- Broken: Navigate action for Broken set to page that doesn't exist."), "{e}");
        let good = probe.replace("'Hi'}", "'Hi', 'millis': 4000}");
        let out = call(&dir, "check_page_dart", &json!({ "dart": good })).unwrap();
        assert!(out.starts_with("Checked only, nothing was written: applied with apply_page_dart, this Dart would add the page Probe (id ") && out.contains("\nDiagnostics:\nOK: 2 pages"), "{out}");
        assert!(unchanged(), "check_page_dart wrote something");
        let home = call(&dir, "get_page_dart", &json!({ "page": "HomePage" })).unwrap();
        let out = call(&dir, "check_page_dart", &json!({ "page": "HomePage", "dart": home.replacen("body: Column(", "body: Column(children: [Text(text: 'New')], ", 1) })).unwrap();
        assert!(out.contains("this Dart would change the page HomePage"), "{out}");
        assert!(unchanged());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A part of a big page (T7 bench, second pass, 15): the outline, one widget as Dart, that widget sent back alone
    /// (checked, then applied: only it changes, in one write); a widget's value read by an action; the old JSON tools
    /// listed last, said deprecated.
    #[test]
    fn one_widget_of_a_page_goes_back_and_forth() {
        let dir = std::env::temp_dir().join(format!("fullapp-mcp-widget-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut p = crate::model::project_from_json(&std::fs::read_to_string("golden/projects/medica.json").unwrap()).unwrap();
        p.app_state.push(Variable::new("lastSearch", VarType::String, ""));
        crate::ai_builder::write_project_file(&dir, &p).unwrap();
        let before = load(&dir).unwrap();
        let page = before.pages.iter().max_by_key(|pg| { let mut n = 0; pg.root.walk(&mut |_| n += 1); n }).unwrap();
        let whole = call(&dir, "get_page_dart", &json!({ "page": page.name })).unwrap();
        let outline = call(&dir, "get_page_dart", &json!({ "page": page.name, "outline": true })).unwrap();
        assert!(outline.starts_with(&format!("Page {} (id {}): its widgets", page.name, page.id)) && outline.len() * 3 < whole.len(), "{outline}");
        let target = page.root.children.iter().find(|c| !c.children.is_empty()).unwrap();
        let part = call(&dir, "get_page_dart", &json!({ "page": page.name, "widget": target.id })).unwrap();
        assert!(part.len() < whole.len() && part.contains(&format!("id: {},", target.id)), "{part}");
        assert!(call(&dir, "get_page_dart", &json!({ "page": page.name, "widget": 999_999 })).unwrap_err().contains("get_page_dart with outline: true"));
        // Unchanged, then edited: a search field whose text a button keeps in the app state.
        let out = call(&dir, "apply_page_dart", &json!({ "page": page.name, "widget": target.id, "dart": part })).unwrap();
        assert!(out.starts_with("Nothing to change"), "{out}");
        let edited = part.replacen("children: [", "children: [\n    TextField(name: 'searchField'),\n    Button(text: 'Search', flows: [{'trigger': 'OnTap', 'actions': [{'UpdateAppState': {'variable': 'lastSearch', 'op': 'Set', 'value': '{{widget:searchField}}'}}]}]),", 1);
        let saved = std::fs::read(file(&dir)).unwrap();
        let out = call(&dir, "check_page_dart", &json!({ "page": page.name, "widget": target.id, "dart": edited })).unwrap();
        assert!(out.contains(&format!("this Dart would change the page {}", page.name)), "{out}");
        assert!(std::fs::read(file(&dir)).unwrap() == saved);
        let out = call(&dir, "apply_page_dart", &json!({ "page": page.name, "widget": target.id, "dart": edited })).unwrap();
        assert!(out.starts_with(&format!("Replaced page {} (id {})", page.name, page.id)), "{out}");
        let after = load(&dir).unwrap();
        let changed = after.pages.iter().find(|pg| pg.id == page.id).unwrap();
        let new = changed.root.find(target.id).unwrap();
        let field = new.children[0].id;
        assert_eq!(new.children[0].name, "searchField");
        let crate::model::Action::UpdateAppState { value, .. } = &new.children[1].flows[0].actions[0] else { panic!("{:?}", new.children[1].flows) };
        assert_eq!(*value, format!("{{{{widget:{field}}}}}"));
        // Only that widget changed.
        let mut expected = before.clone();
        *expected.pages.iter_mut().find(|pg| pg.id == page.id).unwrap().root.find_mut(target.id).unwrap() = new.clone();
        assert!(after == expected, "more than the widget changed");
        // The widget's Dart now gives the id; a mistake in it is said in its own lines.
        let again = call(&dir, "get_page_dart", &json!({ "page": page.name, "widget": target.id })).unwrap();
        assert!(again.contains(&format!("{{{{widget:{field}}}}}")), "{again}");
        let e = call(&dir, "apply_page_dart", &json!({ "page": page.name, "widget": target.id, "dart": again.replacen("TextField(", "TextFeld(", 1) })).unwrap_err();
        assert!(e.starts_with("Nothing was changed: 1 problem in the Dart:\n") && e.contains("unknown widget TextFeld; did you mean TextField?"), "{e}");
        // The JSON tools are last and said deprecated; the Dart ones come first.
        let list = tools();
        let names: Vec<&str> = list.as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
        assert_eq!(&names[names.len() - DEPRECATED.len()..], DEPRECATED);
        assert!(list.as_array().unwrap().iter().filter(|t| DEPRECATED.contains(&t["name"].as_str().unwrap())).all(|t| t["description"].as_str().unwrap().starts_with("Deprecated: ")));
        assert_eq!(names[1], "get_page_dart");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn one_server_lists_every_studios_tools_and_keeps_the_old_names() {
        use fullapp_agent::mcp::Tools;
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/test-scratch/mcp-studios");
        let _ = std::fs::remove_dir_all(&dir);
        crate::ai_builder::write_project_file(&dir, &Project::blank("Studios")).unwrap();
        let studios = Studios::new(&dir);
        let names: Vec<String> = studios.list().into_iter().map(|t| t.name).collect();
        assert_eq!(names.iter().filter(|n| n.starts_with("build_")).count(), tools().as_array().unwrap().len());
        assert!(names.contains(&"build_get_page_dart".to_string()) && names.contains(&"design_list_frames".to_string()), "{names:?}");
        assert!(!names.contains(&"get_page_dart".to_string()));
        let project = studios.call("build_get_project", &json!({})).unwrap();
        assert!(project.starts_with("Project \"Studios\""), "{project}");
        assert_eq!(studios.call("get_project", &json!({})).unwrap(), project);
        assert!(studios.call("build_nope", &json!({})).unwrap_err().contains("unknown tool build_nope"));
        assert!(studios.call("design_list_frames", &json!({})).is_ok() || studios.context.project.is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
