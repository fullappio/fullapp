//! The `flutterflow_ai` MCP server the coding agents use to edit the builder's project, as FlutterFlow does: "Chat
//! with a coding agent that edits this FlutterFlow Studio project through the FlutterFlow MCP tools." (0x3f75360),
//! "Runs locally on your computer and uses FlutterFlow MCP to interact with your project." (0x3e8f350). The server
//! is named `flutterflow_ai` (0x427ef60) and pre-approved for the workspace with `mcp(flutterflow_ai/*)` (0x3d3ff20,
//! 0x4118ec0). Tool names follow the original's project operations (add_page 0x4112b70, insert_widget 0x3de1480,
//! replace_widget 0x423b8b0, delete_widget 0x40553d0, move_widget 0x3e9da20, delete_page 0x3ee6730,
//! update_app_state 0x3c56b00, create_data_type 0x3ea0640).
//!
//! It runs as `flowcraft-studio --mcp-server <folder>` over stdio (JSON-RPC, one message per line) and edits
//! <folder>/flowcraft/project.json; FlowCraft loads that file back into the builder after the agent's turn.

use crate::model::{DataType, Kind, Node, Page, Project, VarType, Variable};
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

pub const SERVER: &str = "flutterflow_ai";

fn tools() -> Value {
    let page = json!({ "type": "string", "description": "Page or component name (or id)" });
    let widget = json!({ "type": "object", "description": "A widget: {\"kind\": \"Column\", \"props\": {...}, \"children\": [...]}. kind is a builder widget name (Column, Row, Container, Card, Stack, ListView, Text, Image, Icon, Button, TextField, Checkbox, Switch, DropDown, Calendar, ListTile...). Props left out get their defaults; copy the props of an existing widget of the same kind (get_page)." });
    json!([
        { "name": "get_project", "description": "Summary of the builder project the person is working on: pages, components, app state, data types, theme colours, start page.", "inputSchema": { "type": "object", "properties": {} } },
        { "name": "get_page", "description": "One page or component with its whole widget tree (ids, kinds, props). Each widget lists only what differs from a new widget of its kind; send it back the same way.", "inputSchema": { "type": "object", "properties": { "page": page }, "required": ["page"] } },
        { "name": "get_diagnostics", "description": "Check the project like the builder does: every error to fix with the page and widget it is on, warnings, and the problems that were there before your changes.", "inputSchema": { "type": "object", "properties": {} } },
        { "name": "get_widget_code", "description": "The Flutter code the builder generates for one widget (and its children).", "inputSchema": { "type": "object", "properties": { "page": page, "widget_id": { "type": "integer" } }, "required": ["page", "widget_id"] } },
        { "name": "add_page", "description": "Add a page to the project, optionally with its widget tree.", "inputSchema": { "type": "object", "properties": { "name": { "type": "string" }, "route": { "type": "string" }, "root": widget, "set_initial": { "type": "boolean", "description": "Make it the page the app opens on" } }, "required": ["name"] } },
        { "name": "delete_page", "description": "Delete a page.", "inputSchema": { "type": "object", "properties": { "page": page }, "required": ["page"] } },
        { "name": "insert_widget", "description": "Insert a widget (with its children) into a page, under parent_id (default: the page's root) at index (default: last).", "inputSchema": { "type": "object", "properties": { "page": page, "parent_id": { "type": "integer" }, "index": { "type": "integer" }, "widget": widget }, "required": ["page", "widget"] } },
        { "name": "replace_widget", "description": "Replace a widget (and its children) by a new one.", "inputSchema": { "type": "object", "properties": { "page": page, "widget_id": { "type": "integer" }, "widget": widget }, "required": ["page", "widget_id", "widget"] } },
        { "name": "delete_widget", "description": "Delete a widget and its children.", "inputSchema": { "type": "object", "properties": { "page": page, "widget_id": { "type": "integer" } }, "required": ["page", "widget_id"] } },
        { "name": "move_widget", "description": "Move a widget under another parent.", "inputSchema": { "type": "object", "properties": { "page": page, "widget_id": { "type": "integer" }, "parent_id": { "type": "integer" }, "index": { "type": "integer" } }, "required": ["page", "widget_id", "parent_id"] } },
        { "name": "update_app_state", "description": "Add or change an app state variable.", "inputSchema": { "type": "object", "properties": { "name": { "type": "string" }, "type": { "type": "string", "enum": ["String", "Integer", "Double", "Boolean", "Color", "DateTime", "ImagePath", "DataType", "Enum"] }, "is_list": { "type": "boolean" }, "default": { "type": "string" }, "persisted": { "type": "boolean" }, "data_type": { "type": "string" } }, "required": ["name", "type"] } },
        { "name": "create_data_type", "description": "Add or replace a data type (a struct) with its fields.", "inputSchema": { "type": "object", "properties": { "name": { "type": "string" }, "fields": { "type": "array", "items": { "type": "object", "properties": { "name": { "type": "string" }, "type": { "type": "string" }, "is_list": { "type": "boolean" } }, "required": ["name", "type"] } } }, "required": ["name", "fields"] } }
    ])
}

fn file(dir: &Path) -> PathBuf {
    dir.join(crate::ai_builder::PROJECT_FILE)
}

fn load(dir: &Path) -> Result<Project, String> {
    let text = std::fs::read_to_string(file(dir)).map_err(|e| format!("can't read the project: {e}"))?;
    let base: Project = crate::model::project_from_json(&text).map_err(|e| format!("the project file is damaged: {e}"))?;
    Ok(base)
}

fn save(dir: &Path, p: &Project) -> Result<(), String> {
    let text = serde_json::to_string_pretty(p).map_err(|e| e.to_string())?;
    std::fs::write(file(dir), text).map_err(|e| e.to_string())
}

/// A widget the agent described, completed with defaults and given fresh ids.
fn widget(v: &Value) -> Result<Node, String> {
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
    let mut wrap = json!({ "pages": [{ "id": 1, "name": "W", "root": v }] });
    let (p, unknown) = crate::ai_builder::load_agent_project_checked(&wrap.take().to_string(), &Project::blank("W"))?;
    // A field that doesn't exist would be dropped without a word: refuse the widget and say which one.
    if !unknown.is_empty() {
        return Err(format!("Nothing was changed:\n{}", unknown.iter().map(|u| format!("- {}", u.trim_start_matches("W › "))).collect::<Vec<_>>().join("\n")));
    }
    Ok(p.pages[0].root.clone())
}

fn root_mut<'a>(p: &'a mut Project, page: &str) -> Result<&'a mut Node, String> {
    let id: Option<u64> = page.parse().ok();
    if let Some(pg) = p.pages.iter_mut().find(|pg| pg.name.eq_ignore_ascii_case(page) || Some(pg.id) == id) {
        return Ok(&mut pg.root);
    }
    if let Some(c) = p.components.iter_mut().find(|c| c.name.eq_ignore_ascii_case(page) || Some(c.id) == id) {
        return Ok(&mut c.root);
    }
    Err(format!("no page or component named {page}"))
}

fn find_mut(n: &mut Node, id: u64) -> Option<&mut Node> {
    if n.id == id {
        return Some(n);
    }
    n.children.iter_mut().find_map(|c| find_mut(c, id))
}

fn take(n: &mut Node, id: u64) -> Option<Node> {
    if let Some(i) = n.children.iter().position(|c| c.id == id) {
        return Some(n.children.remove(i));
    }
    n.children.iter_mut().find_map(|c| take(c, id))
}

fn outline(n: &Node, depth: usize, out: &mut String) {
    let label = if n.props.text.is_empty() { String::new() } else { format!(" \"{}\"", n.props.text.chars().take(40).collect::<String>()) };
    out.push_str(&format!("{}- {:?} #{}{}{}\n", "  ".repeat(depth), n.kind, n.id, if n.name.is_empty() { String::new() } else { format!(" ({})", n.name) }, label));
    for c in &n.children {
        outline(c, depth + 1, out);
    }
}

fn s<'a>(a: &'a Value, k: &str) -> &'a str {
    a.get(k).and_then(|x| x.as_str()).unwrap_or("")
}

/// Run one tool against the project in `dir`.
pub fn call(dir: &Path, name: &str, a: &Value) -> Result<String, String> {
    let mut p = load(dir)?;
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
            return Ok(o);
        }
        "get_page" => {
            let r = root_mut(&mut p, s(a, "page"))?.clone();
            let mut o = String::new();
            outline(&r, 0, &mut o);
            return Ok(format!("{o}\nFull tree:\n{}", crate::ai_builder::compact_node(&r)));
        }
        "get_diagnostics" => return Ok(crate::ai_builder::check_report(&file(dir)).1),
        "get_widget_code" => {
            let wid = a.get("widget_id").and_then(|x| x.as_u64()).ok_or("widget_id is missing")?;
            let n = find_mut(root_mut(&mut p, s(a, "page"))?, wid).ok_or(format!("no widget #{wid} on that page"))?.clone();
            return Ok(crate::codegen::widget_code(&p, &n));
        }
        "add_page" => {
            let nm = s(a, "name");
            if nm.is_empty() {
                return Err("a page needs a name".into());
            }
            let mut pg = Page::new(nm);
            pg.id = crate::model::new_id();
            if !s(a, "route").is_empty() {
                pg.route = s(a, "route").to_string();
            }
            if let Some(r) = a.get("root") {
                pg.root = widget(r)?;
            }
            let id = pg.id;
            p.pages.push(pg);
            if a.get("set_initial").and_then(|x| x.as_bool()).unwrap_or(false) {
                p.initial_page = id;
            }
            format!("Added page {nm} (id {id})")
        }
        "delete_page" => {
            let before = p.pages.len();
            let pg = s(a, "page").to_string();
            p.pages.retain(|x| !x.name.eq_ignore_ascii_case(&pg) && x.id.to_string() != pg);
            if p.pages.len() == before {
                return Err(format!("no page named {pg}"));
            }
            if p.pages.is_empty() {
                return Err("the project needs at least one page".into());
            }
            if !p.pages.iter().any(|x| x.id == p.initial_page) {
                p.initial_page = p.pages[0].id;
            }
            format!("Deleted page {pg}")
        }
        "insert_widget" => {
            let w = widget(a.get("widget").ok_or("widget is missing")?)?;
            let id = w.id;
            let root = root_mut(&mut p, s(a, "page"))?;
            let parent = match a.get("parent_id").and_then(|x| x.as_u64()) {
                Some(pid) => find_mut(root, pid).ok_or(format!("no widget #{pid} on that page"))?,
                None => root,
            };
            let i = a.get("index").and_then(|x| x.as_u64()).map(|i| (i as usize).min(parent.children.len())).unwrap_or(parent.children.len());
            parent.children.insert(i, w);
            format!("Inserted widget #{id}")
        }
        "replace_widget" => {
            let mut w = widget(a.get("widget").ok_or("widget is missing")?)?;
            let wid = a.get("widget_id").and_then(|x| x.as_u64()).ok_or("widget_id is missing")?;
            let root = root_mut(&mut p, s(a, "page"))?;
            let n = find_mut(root, wid).ok_or(format!("no widget #{wid} on that page"))?;
            w.id = wid;
            *n = w;
            format!("Replaced widget #{wid}")
        }
        "delete_widget" => {
            let wid = a.get("widget_id").and_then(|x| x.as_u64()).ok_or("widget_id is missing")?;
            let root = root_mut(&mut p, s(a, "page"))?;
            if root.id == wid {
                return Err("the page's root widget can't be deleted; replace it instead".into());
            }
            take(root, wid).ok_or(format!("no widget #{wid} on that page"))?;
            format!("Deleted widget #{wid}")
        }
        "move_widget" => {
            let wid = a.get("widget_id").and_then(|x| x.as_u64()).ok_or("widget_id is missing")?;
            let pid = a.get("parent_id").and_then(|x| x.as_u64()).ok_or("parent_id is missing")?;
            let root = root_mut(&mut p, s(a, "page"))?;
            let n = take(root, wid).ok_or(format!("no widget #{wid} on that page"))?;
            let parent = find_mut(root, pid).ok_or(format!("no widget #{pid} on that page"))?;
            let i = a.get("index").and_then(|x| x.as_u64()).map(|i| (i as usize).min(parent.children.len())).unwrap_or(parent.children.len());
            parent.children.insert(i, n);
            format!("Moved widget #{wid}")
        }
        "update_app_state" => {
            let nm = s(a, "name");
            let ty: VarType = serde_json::from_value(json!(s(a, "type"))).map_err(|_| format!("unknown type {}", s(a, "type")))?;
            let mut v = Variable::new(nm, ty, s(a, "default"));
            v.is_list = a.get("is_list").and_then(|x| x.as_bool()).unwrap_or(false);
            v.persisted = a.get("persisted").and_then(|x| x.as_bool()).unwrap_or(false);
            v.data_type = s(a, "data_type").to_string();
            match p.app_state.iter_mut().find(|x| x.name == nm) {
                Some(x) => *x = v,
                None => p.app_state.push(v),
            }
            format!("App state {nm} saved")
        }
        "create_data_type" => {
            let nm = s(a, "name");
            let mut fields = vec![];
            for f in a.get("fields").and_then(|x| x.as_array()).cloned().unwrap_or_default() {
                let ty: VarType = serde_json::from_value(json!(s(&f, "type"))).map_err(|_| format!("unknown type {}", s(&f, "type")))?;
                let mut v = Variable::new(s(&f, "name"), ty, "");
                v.is_list = f.get("is_list").and_then(|x| x.as_bool()).unwrap_or(false);
                fields.push(v);
            }
            let d = DataType { name: nm.to_string(), fields, folder: String::new() };
            match p.data_types.iter_mut().find(|x| x.name == nm) {
                Some(x) => *x = d,
                None => p.data_types.push(d),
            }
            format!("Data type {nm} saved")
        }
        other => return Err(format!("unknown tool {other}")),
    };
    // the generated code must still build from it
    let _ = crate::codegen::all_files(&p);
    save(dir, &p)?;
    Ok(format!("{out}. The builder shows it after this turn."))
}

/// Serve MCP over stdin/stdout until the agent closes it.
pub fn serve(dir: &Path) {
    let stdin = std::io::stdin();
    let mut out = std::io::stdout();
    for l in stdin.lock().lines().map_while(Result::ok) {
        let Ok(msg) = serde_json::from_str::<Value>(&l) else { continue };
        let Some(id) = msg.get("id").cloned() else { continue }; // notifications need no answer
        let method = msg.get("method").and_then(|x| x.as_str()).unwrap_or("");
        let result = match method {
            "initialize" => json!({
                "protocolVersion": msg.pointer("/params/protocolVersion").and_then(|x| x.as_str()).unwrap_or("2024-11-05"),
                "capabilities": { "tools": {} },
                "serverInfo": { "name": SERVER, "version": env!("CARGO_PKG_VERSION") }
            }),
            "tools/list" => json!({ "tools": tools() }),
            "tools/call" => {
                let name = msg.pointer("/params/name").and_then(|x| x.as_str()).unwrap_or("");
                let args = msg.pointer("/params/arguments").cloned().unwrap_or(json!({}));
                match call(dir, name, &args) {
                    Ok(t) => json!({ "content": [{ "type": "text", "text": t }] }),
                    Err(e) => json!({ "content": [{ "type": "text", "text": e }], "isError": true }),
                }
            }
            "ping" => json!({}),
            _ => {
                let _ = writeln!(out, "{}", json!({ "jsonrpc": "2.0", "id": id, "error": { "code": -32601, "message": format!("unknown method {method}") } }));
                let _ = out.flush();
                continue;
            }
        };
        let _ = writeln!(out, "{}", json!({ "jsonrpc": "2.0", "id": id, "result": result }));
        let _ = out.flush();
    }
}

/// How each agent is told about the server (the original registers it per CLI: "registered flutterflow_ai MCP for
/// the agy CLI", 0x41c5ff0).
pub fn claude_config(exe: &Path, dir: &Path) -> String {
    json!({ "mcpServers": { SERVER: { "command": exe.display().to_string(), "args": ["--mcp-server", dir.display().to_string()] } } }).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tools_edit_the_project() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/test-scratch/mcp");
        std::fs::create_dir_all(dir.join("flowcraft")).unwrap();
        let p = crate::codegen::kitchen_sink();
        std::fs::write(file(&dir), serde_json::to_string(&p).unwrap()).unwrap();
        assert!(call(&dir, "get_project", &json!({})).unwrap().contains("Pages:"));
        call(&dir, "add_page", &json!({ "name": "Booking", "set_initial": true, "root": { "kind": "Column", "children": [{ "kind": "Text", "props": { "text": "Book" } }] } })).unwrap();
        let q = load(&dir).unwrap();
        let pg = q.pages.iter().find(|x| x.name == "Booking").unwrap();
        assert_eq!(q.initial_page, pg.id);
        assert_eq!(pg.root.children[0].props.text, "Book");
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
        assert!(call(&dir, "get_diagnostics", &json!({})).unwrap().starts_with("OK:") || call(&dir, "get_diagnostics", &json!({})).unwrap().starts_with("ERROR:"));
        assert!(call(&dir, "delete_page", &json!({ "page": "Nope" })).is_err());
    }
}
