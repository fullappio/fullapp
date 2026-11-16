//! The Dart page format for the agent (PLAN_MIGRATION.md, phase 6): a page or a component written as a Dart
//! expression that reads like Flutter, and read back exactly.
//!
//! ```dart
//! final homePage = Page(
//!   id: 12,
//!   name: 'HomePage',
//!   route: '/homePage',
//!   root: Column(
//!     id: 34,
//!     children: [
//!       Text(id: 56, text: 'Hello', fontSize: 24.0, color: '#FF5722'),
//!     ],
//!   ),
//! );
//! ```
//!
//! A widget is the agent's view of it (`ai_builder::compact_node`) without the JSON around it: `Kind(…)` with its
//! `id`, its props (the registry's under their Flutter names, then the other stored fields), its other non-default
//! fields (`name`, `inspector`, `animations`, `flows`) and `children: […]`. Values are JSON written as Dart literals.
//! Reading builds the same JSON and completes it as the agent's project file is completed (`ai_builder::fix_node`,
//! `ai_builder::complete_page`), so the Dart view and the JSON view are one and the same data.
//!
//! Only pages and components are written in Dart; app state, data types, theme and settings stay JSON (MCP) for now.

// Step 1 of phase 6: the format alone. The agent's commands and MCP tools use it in step 2.
#![allow(dead_code)]

use crate::model::{Component, Kind, Page, Project};
use serde_json::{json, Value};

/// Lines are kept within this many characters where they can be (a long string stays on its line).
const WIDTH: usize = 100;

/// Fields of a widget's JSON that aren't props: written as named arguments of their own.
const NODE_FIELDS: [&str; 4] = ["name", "inspector", "animations", "flows"];

/// The argument a widget field of `NODE_FIELDS` is written as: its own name, or `widget<Name>` when the kind has a
/// prop of that name (RiveAnimation's `animations` is the list of its Rive animations; its effects are
/// `widgetAnimations`).
fn node_arg(kind: Option<Kind>, field: &str) -> String {
    match kind.is_some_and(|k| crate::widgets::agent_names(k).iter().any(|n| n == field)) {
        true => format!("widget{}{}", field[..1].to_uppercase(), &field[1..]),
        false => field.to_string(),
    }
}

/// The widget field an argument stands for, if it isn't a prop.
fn node_field(kind: Option<Kind>, arg: &str) -> Option<&'static str> {
    NODE_FIELDS.iter().copied().find(|f| node_arg(kind, f) == arg)
}

// ---------------------------------------------------------------- writer

/// A page as the agent reads it in Dart.
pub fn page_to_dart(_project: &Project, page: &Page) -> String {
    let mut v = serde_json::to_value(page).expect("a page is always JSON");
    let mut template = serde_json::to_value(Page::new(&page.name)).expect("a page is always JSON");
    for o in [v.as_object_mut(), template.as_object_mut()].into_iter().flatten() {
        o.remove("root");
    }
    // What differs from a new page, as a project file keeps a widget (crate::storage): read back by
    // `ai_builder::complete_page`.
    crate::storage::strip_defaults(&mut v, &template);
    let mut args: Vec<(String, Item)> = vec![
        ("id".into(), Item::Value(json!(page.id))),
        ("name".into(), Item::Value(json!(page.name))),
        ("route".into(), Item::Value(json!(page.route))),
    ];
    for (k, x) in v.as_object().into_iter().flatten() {
        if !["id", "name", "route"].contains(&k.as_str()) {
            args.push((k.clone(), Item::Value(x.clone())));
        }
    }
    args.push(("root".into(), Item::Widget(crate::ai_builder::compact_node(&page.root))));
    file("page", &page.name, "Page", args)
}

/// A component as the agent reads it in Dart.
pub fn component_to_dart(_project: &Project, component: &Component) -> String {
    let args = vec![
        ("id".into(), Item::Value(json!(component.id))),
        ("name".into(), Item::Value(json!(component.name))),
        ("root".into(), Item::Widget(crate::ai_builder::compact_node(&component.root))),
    ];
    file("component", &component.name, "Component", args)
}

enum Item {
    Value(Value),
    /// A widget's JSON as `compact_node` gives it.
    Widget(Value),
}

fn file(what: &str, name: &str, constructor: &str, args: Vec<(String, Item)>) -> String {
    let shown = name.replace(['\n', '\r'], " ");
    let mut out = format!("// FlowCraft {what} \"{shown}\" — edit it, then check it (see dsl/README.md).\n");
    let lead = format!("final {} = ", variable_name(name, what));
    out.push_str(&lead);
    out.push_str(&call_multiline(constructor, &args, 0));
    out.push_str(";\n");
    out
}

/// The Dart variable a page or component is assigned to: its name in lowerCamelCase (`HomePage` → `homePage`).
fn variable_name(name: &str, what: &str) -> String {
    let mut s = String::new();
    for word in name.split(|c: char| !c.is_alphanumeric() && c != '_').filter(|w| !w.is_empty()) {
        match s.is_empty() {
            true => s.extend(word.chars().next().into_iter().flat_map(char::to_lowercase).chain(word.chars().skip(1))),
            false => s.extend(word.chars().next().into_iter().flat_map(char::to_uppercase).chain(word.chars().skip(1))),
        }
    }
    if s.is_empty() || s.starts_with(|c: char| c.is_ascii_digit()) {
        s.insert_str(0, what);
    }
    s
}

fn pad(level: usize) -> String {
    "  ".repeat(level)
}

/// `name(\n  arg: value,\n  …\n)` at `level`.
fn call_multiline(name: &str, args: &[(String, Item)], level: usize) -> String {
    let mut out = format!("{name}(\n");
    for (k, item) in args {
        let lead = (level + 1) * 2 + k.len() + 2;
        let text = match item {
            Item::Value(v) => value(v, level + 1, lead),
            Item::Widget(w) => widget(w, level + 1, lead),
        };
        out.push_str(&format!("{}{k}: {text},\n", pad(level + 1)));
    }
    out.push_str(&pad(level));
    out.push(')');
    out
}

/// The named arguments of a widget, in order: `id`, `name`, the registry's props (in its order), the other stored
/// fields, `inspector`, `animations`, `flows`; then its children, if it has them.
fn widget_args(w: &Value) -> (String, Vec<(String, Value)>, Option<Vec<Value>>) {
    let kind = w.get("kind").and_then(|k| k.as_str()).unwrap_or_default().to_string();
    let k = serde_json::from_value::<Kind>(json!(kind)).ok();
    let mut args = vec![];
    if let Some(id) = w.get("id") {
        args.push(("id".to_string(), id.clone()));
    }
    if let Some(name) = w.get("name") {
        args.push((node_arg(k, "name"), name.clone()));
    }
    if let Some(props) = w.get("props").and_then(|p| p.as_object()) {
        let names = k.map(crate::widgets::agent_names).unwrap_or_default();
        for n in &names {
            if let Some(x) = props.get(n) {
                args.push((n.clone(), x.clone()));
            }
        }
        for (k, x) in props {
            if !names.contains(k) {
                args.push((k.clone(), x.clone()));
            }
        }
    }
    for field in NODE_FIELDS.iter().skip(1) {
        if let Some(x) = w.get(*field) {
            args.push((node_arg(k, field), x.clone()));
        }
    }
    let children = w.get("children").and_then(|c| c.as_array()).cloned();
    (kind, args, children)
}

/// A widget at `level`, its first line starting at column `lead`: on one line when it has no children and fits.
fn widget(w: &Value, level: usize, lead: usize) -> String {
    let (kind, args, children) = widget_args(w);
    if children.as_ref().is_none_or(|c| c.is_empty()) {
        let mut parts: Vec<String> = args.iter().map(|(k, x)| format!("{k}: {}", inline(x))).collect();
        if children.is_some() {
            parts.push("children: []".into());
        }
        let one = format!("{kind}({})", parts.join(", "));
        if lead + one.chars().count() < WIDTH {
            return one;
        }
    }
    let mut out = format!("{kind}(\n");
    for (k, x) in &args {
        out.push_str(&format!("{}{k}: {},\n", pad(level + 1), value(x, level + 1, (level + 1) * 2 + k.len() + 2)));
    }
    match children {
        Some(c) if c.is_empty() => out.push_str(&format!("{}children: [],\n", pad(level + 1))),
        Some(c) => {
            out.push_str(&format!("{}children: [\n", pad(level + 1)));
            for child in &c {
                out.push_str(&format!("{}{},\n", pad(level + 2), widget(child, level + 2, (level + 2) * 2)));
            }
            out.push_str(&format!("{}],\n", pad(level + 1)));
        }
        None => {}
    }
    out.push_str(&pad(level));
    out.push(')');
    out
}

/// A JSON value as a Dart literal at `level`, starting at column `lead`: on one line when it fits, else a list or a
/// map with one item per line.
fn value(v: &Value, level: usize, lead: usize) -> String {
    let one = inline(v);
    if lead + one.chars().count() < WIDTH {
        return one;
    }
    match v {
        Value::Array(items) if !items.is_empty() => {
            let mut out = "[\n".to_string();
            for x in items {
                out.push_str(&format!("{}{},\n", pad(level + 1), value(x, level + 1, (level + 1) * 2)));
            }
            out + &pad(level) + "]"
        }
        Value::Object(o) if !o.is_empty() => {
            let mut out = "{\n".to_string();
            for (k, x) in o {
                let key = string(k);
                out.push_str(&format!("{}{key}: {},\n", pad(level + 1), value(x, level + 1, (level + 1) * 2 + key.chars().count() + 2)));
            }
            out + &pad(level) + "}"
        }
        _ => one,
    }
}

fn inline(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        // The JSON number's own text: an f32 stored as 24.0 stays 24.0 (and an integer stays an integer).
        Value::Number(n) => n.to_string(),
        Value::String(s) => string(s),
        Value::Array(items) => format!("[{}]", items.iter().map(inline).collect::<Vec<_>>().join(", ")),
        Value::Object(o) => format!("{{{}}}", o.iter().map(|(k, x)| format!("{}: {}", string(k), inline(x))).collect::<Vec<_>>().join(", ")),
    }
}

/// A Dart string literal in single quotes: `\`, `'`, `$` and control characters escaped.
fn string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('\'');
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\'' => out.push_str("\\'"),
            '$' => out.push_str("\\$"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 || c == '\u{7f}' => out.push_str(&format!("\\u{{{:X}}}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('\'');
    out
}

#[cfg(test)]
mod tests;
