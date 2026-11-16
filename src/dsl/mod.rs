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

mod parse;
pub mod workspace;

pub use parse::DslError;
use parse::{Arg, Call, Expr, ExprKind, Parser, Pos};

use crate::model::{Component, Kind, Node, Page, Project};
use serde_json::{json, Map, Value};
use std::collections::HashSet;

/// What the agent reads to write these files (dsl/README.md in its folder).
pub const README: &str = include_str!("README.md");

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
    // Compared with a new page's root (no Fill / Fill on every page): read back from the same (fix_page_root).
    args.push(("root".into(), Item::Widget(crate::ai_builder::compact_page_root(&page.root))));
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
pub(crate) fn string(s: &str) -> String {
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

// ---------------------------------------------------------------- reader

/// Read a page written in Dart. `current` is the id of the page it replaces (None for a new page): its id is kept
/// when the file says none (or 0), and its widgets' ids aren't taken as used elsewhere. On success, the page and
/// warnings (ids given anew…); else every problem found, each with its line and column.
pub fn page_from_dart(text: &str, project: &Project, current: Option<u64>) -> Result<(Page, Vec<String>), Vec<DslError>> {
    let call = parse_file(text, "Page")?;
    let mut r = Reader::new(project, current);
    let page = r.page(&call);
    r.finish(page, true, |r, item| r.complete_page(item, &call))
}

/// Read a component written in Dart (as `page_from_dart`, `current` being the component it replaces).
pub fn component_from_dart(text: &str, project: &Project, current: Option<u64>) -> Result<(Component, Vec<String>), Vec<DslError>> {
    let call = parse_file(text, "Component")?;
    let mut r = Reader::new(project, current);
    let component = r.component(&call);
    r.finish(component, false, |r, item| r.complete_component(item, &call))
}

/// What a Dart file declares, before it is read: its constructor (`Page`, `Component`…) and the `id` and `name` it
/// gives as plain values. None when it doesn't parse (reading it says why, where).
pub fn peek(text: &str) -> Option<(String, Option<u64>, Option<String>)> {
    let call = Parser::new(text).ok()?.file("Page").ok()?;
    let arg = |name: &str| call.args.iter().find(|a| a.name == name).map(|a| &a.value.kind);
    let id = match arg("id") { Some(ExprKind::Num(n)) => n.parse().ok(), _ => None };
    let name = match arg("name") { Some(ExprKind::Str(s)) => Some(s.clone()), _ => None };
    Some((call.name.clone(), id, name))
}

fn parse_file(text: &str, expected: &str) -> Result<Call, Vec<DslError>> {
    let mut parser = Parser::new(text)?;
    match parser.file(expected) {
        Ok(call) if call.name == expected => {
            if parser.errors.is_empty() { Ok(call) } else { Err(sorted(parser.errors)) }
        }
        Ok(call) => {
            let other = if expected == "Page" { "a component: read it with the component tools" } else { "a page: read it with the page tools" };
            let msg = match call.name.as_str() {
                "Page" | "Component" => format!("this file is {other}"),
                _ => format!("expected {expected}(…) at the top of the file, found {}(…)", call.name),
            };
            let mut errors = parser.errors;
            errors.push(DslError::at(call.pos, None, msg));
            Err(sorted(errors))
        }
        Err(e) => {
            let mut errors = parser.errors;
            errors.push(e);
            Err(sorted(errors))
        }
    }
}

fn sorted(mut errors: Vec<DslError>) -> Vec<DslError> {
    errors.sort_by_key(|e| (e.line, e.column));
    errors.dedup();
    errors
}

struct Reader<'a> {
    project: &'a Project,
    current: Option<u64>,
    errors: Vec<DslError>,
    warnings: Vec<String>,
    /// Widget ids taken: by the other pages and components, then by the widgets read so far.
    seen: HashSet<u64>,
    /// Widget ids of the other pages and components (fix_node gives a widget repeating one a new id).
    elsewhere: HashSet<u64>,
}

impl<'a> Reader<'a> {
    fn new(project: &'a Project, current: Option<u64>) -> Reader<'a> {
        let mut elsewhere = HashSet::new();
        let roots = project.pages.iter().map(|p| (p.id, &p.root)).chain(project.components.iter().map(|c| (c.id, &c.root)));
        for (_, root) in roots.filter(|(id, _)| Some(*id) != current) {
            root.walk(&mut |n| { elsewhere.insert(n.id); });
        }
        Reader { project, current, errors: vec![], warnings: vec![], seen: elsewhere.clone(), elsewhere }
    }

    /// The JSON read, completed (`complete`), as `T`; or the errors. A page's root is completed from a new page's
    /// root, as the writer compared it (`page`).
    fn finish<T: serde::de::DeserializeOwned>(mut self, item: Option<Value>, page: bool, complete: impl Fn(&mut Self, &mut Value)) -> Result<(T, Vec<String>), Vec<DslError>> {
        let Some(mut item) = item.filter(|_| self.errors.is_empty()) else { return Err(sorted(self.errors)) };
        complete(&mut self, &mut item);
        let mut seen = self.elsewhere.clone();
        if let Some(root) = item.get_mut("root") {
            let fixed = match page {
                true => crate::ai_builder::fix_page_root(root, &mut seen),
                false => crate::ai_builder::fix_node(root, &mut seen),
            };
            if let Err(e) = fixed {
                return Err(vec![DslError::at(Pos { line: 1, column: 1 }, None, e)]);
            }
        }
        let mut unknown = vec![];
        match serde_ignored::deserialize::<_, _, T>(item, |path| unknown.push(path.to_string())) {
            // Each argument was checked where it is: what is left has no place in the text.
            Ok(_) if !unknown.is_empty() => Err(unknown.iter().map(|p| DslError::at(Pos { line: 1, column: 1 }, None, format!("\"{p}\" doesn't exist in the format"))).collect()),
            Ok(x) => Ok((x, self.warnings)),
            Err(e) => Err(vec![DslError::at(Pos { line: 1, column: 1 }, None, e.to_string())]),
        }
    }

    fn error(&mut self, pos: Pos, widget: Option<&str>, message: impl Into<String>) {
        self.errors.push(DslError::at(pos, widget, message));
    }

    /// Named arguments of a page or component: those it knows, each once; the others refused with the nearest name.
    fn own_args<'c>(&mut self, call: &'c Call, label: &str, known: &[String]) -> Vec<&'c Arg> {
        for p in &call.positional {
            self.error(p.pos, Some(label), format!("positional argument: every argument is named ({})", known.iter().take(3).map(|k| format!("{k}: …")).collect::<Vec<_>>().join(", ")));
        }
        let mut out: Vec<&Arg> = vec![];
        for a in &call.args {
            if let Some(first) = out.iter().find(|b| b.name == a.name) {
                let at = first.pos;
                self.error(a.pos, Some(label), format!("{} is given twice (first at {at})", a.name));
            } else if !known.contains(&a.name) {
                let hint = crate::ai_builder::closest(&a.name, known).map(|k| format!("; did you mean {k}?")).unwrap_or_else(|| format!(" ({} takes {})", call.name, known.join(", ")));
                self.error(a.pos, Some(label), format!("unknown argument {}{hint}", a.name));
            } else {
                out.push(a);
            }
        }
        out
    }

    fn page(&mut self, call: &Call) -> Option<Value> {
        let template = serde_json::to_value(Page::new("")).expect("a page is always JSON");
        let mut known: Vec<String> = template.as_object().into_iter().flatten().map(|(k, _)| k.clone()).collect();
        known.push("bindings".into());
        known.sort_by_key(|k| ["id", "name", "route", "root"].iter().position(|x| x == k).unwrap_or(4));
        let args = self.own_args(call, "Page", &known);
        let mut item = Map::new();
        let mut root = None;
        for a in args {
            match a.name.as_str() {
                "root" => root = self.root(a, "Page"),
                _ => {
                    let Some(v) = self.json(&a.value, Some("Page")) else { continue };
                    if a.name == "id" && v.as_u64().is_none() {
                        self.error(a.value.pos, Some("Page"), format!("id can't be {}: expected a whole number (0 for a new page)", inline(&v)));
                        continue;
                    }
                    if a.name == "name" && !v.as_str().is_some_and(|s| !s.trim().is_empty()) {
                        self.error(a.value.pos, Some("Page"), format!("name can't be {}: expected the page's name ('HomePage')", inline(&v)));
                        continue;
                    }
                    if !matches!(a.name.as_str(), "id" | "name") {
                        self.check_page_field(a, &v);
                    }
                    item.insert(a.name.clone(), v);
                }
            }
        }
        if !item.contains_key("name") {
            self.error(call.pos, Some("Page"), "the page has no name: add name: 'MyPage'");
        }
        match root {
            Some(r) => { item.insert("root".into(), r); }
            None if !call.args.iter().any(|a| a.name == "root") => self.error(call.pos, Some("Page"), "the page has no root: add root: Column(…)"),
            None => {}
        }
        Some(Value::Object(item))
    }

    /// A page field of the text: refused where it is when it isn't of its type.
    fn check_page_field(&mut self, a: &Arg, v: &Value) {
        let mut item = json!({ "name": "Check", "root": serde_json::to_value(crate::widgets::template(Kind::Column)).unwrap_or_default() });
        item[a.name.as_str()] = v.clone();
        crate::ai_builder::complete_page(&mut item, "Check", &mut HashSet::new());
        let mut unknown = vec![];
        let result: Result<Page, _> = serde_ignored::deserialize(item, |p| unknown.push(p.to_string()));
        if let Err(e) = result {
            self.error(a.value.pos, Some("Page"), format!("{} can't be {}: {e}", a.name, short(&inline(v))));
        }
        for path in unknown {
            self.error(a.value.pos, Some("Page"), format!("{}: {path:?} doesn't exist", a.name));
        }
    }

    fn complete_page(&mut self, item: &mut Value, call: &Call) {
        let name = item.get("name").and_then(|n| n.as_str()).unwrap_or("Page").to_string();
        let mut page_ids: HashSet<u64> = self.project.pages.iter().map(|p| p.id).filter(|id| Some(*id) != self.current).collect();
        match item.get("id").and_then(|i| i.as_u64()).unwrap_or(0) {
            0 => {
                if let Some(id) = self.current { item["id"] = json!(id); }
            }
            id if page_ids.contains(&id) => {
                let other = self.project.pages.iter().find(|p| p.id == id).map(|p| p.name.clone()).unwrap_or_default();
                let pos = call.args.iter().find(|a| a.name == "id").map_or(call.pos, |a| a.value.pos);
                self.warnings.push(format!("{pos}: Page: id {id} is the page {other}'s: this page gets a new id"));
            }
            _ => {}
        }
        // The root is completed in `finish`, from a new page's root of its own kind (complete_page would give a new
        // root a new page's Column).
        let root = item.as_object_mut().and_then(|o| o.remove("root"));
        crate::ai_builder::complete_page(item, &name, &mut page_ids);
        match root {
            Some(root) => item["root"] = root,
            None => { item.as_object_mut().map(|o| o.remove("root")); }
        }
    }

    fn component(&mut self, call: &Call) -> Option<Value> {
        let known: Vec<String> = ["id", "name", "root"].map(String::from).to_vec();
        let args = self.own_args(call, "Component", &known);
        let mut item = Map::new();
        for a in args {
            if a.name == "root" {
                if let Some(r) = self.root(a, "Component") { item.insert("root".into(), r); }
                continue;
            }
            let Some(v) = self.json(&a.value, Some("Component")) else { continue };
            match a.name.as_str() {
                "id" if v.as_u64().is_none() => self.error(a.value.pos, Some("Component"), format!("id can't be {}: expected a whole number (0 for a new component)", inline(&v))),
                "name" if !v.as_str().is_some_and(|s| !s.trim().is_empty()) => self.error(a.value.pos, Some("Component"), format!("name can't be {}: expected the component's name", inline(&v))),
                _ => { item.insert(a.name.clone(), v); }
            }
        }
        if !item.contains_key("name") && !call.args.iter().any(|a| a.name == "name") {
            self.error(call.pos, Some("Component"), "the component has no name: add name: 'MyComponent'");
        }
        if !call.args.iter().any(|a| a.name == "root") {
            self.error(call.pos, Some("Component"), "the component has no root: add root: Container(…)");
        }
        Some(Value::Object(item))
    }

    fn complete_component(&mut self, item: &mut Value, call: &Call) {
        let taken: HashSet<u64> = self.project.components.iter().map(|c| c.id).filter(|id| Some(*id) != self.current).collect();
        match item.get("id").and_then(|i| i.as_u64()).unwrap_or(0) {
            0 => item["id"] = json!(self.current.unwrap_or_else(crate::model::new_id)),
            id if taken.contains(&id) => {
                let other = self.project.components.iter().find(|c| c.id == id).map(|c| c.name.clone()).unwrap_or_default();
                let pos = call.args.iter().find(|a| a.name == "id").map_or(call.pos, |a| a.value.pos);
                self.warnings.push(format!("{pos}: Component: id {id} is the component {other}'s: this component gets a new id"));
                item["id"] = json!(crate::model::new_id());
            }
            _ => {}
        }
    }

    fn root(&mut self, a: &Arg, owner: &str) -> Option<Value> {
        match &a.value.kind {
            ExprKind::Call(c) => self.widget(c),
            ExprKind::Invalid => None,
            _ => {
                self.error(a.value.pos, Some(owner), "root is a widget: write root: Column(…)");
                None
            }
        }
    }

    /// A value of the text as JSON; None (with an error) when it holds something that isn't a value.
    fn json(&mut self, e: &Expr, widget: Option<&str>) -> Option<Value> {
        Some(match &e.kind {
            ExprKind::Str(s) => Value::String(s.clone()),
            ExprKind::Num(n) => match serde_json::from_str::<serde_json::Number>(n) {
                Ok(n) => Value::Number(n),
                Err(_) => {
                    self.error(e.pos, widget, format!("{n} isn't a number the format can keep"));
                    return None;
                }
            },
            ExprKind::Bool(b) => Value::Bool(*b),
            ExprKind::Null => Value::Null,
            ExprKind::List(items) => {
                let mut out = vec![];
                let mut ok = true;
                for x in items {
                    match self.json(x, widget) {
                        Some(v) => out.push(v),
                        None => ok = false,
                    }
                }
                if !ok { return None; }
                Value::Array(out)
            }
            ExprKind::Map(entries) => {
                let mut out = Map::new();
                let mut ok = true;
                for (k, at, x) in entries {
                    if out.contains_key(k) {
                        self.error(*at, widget, format!("the key '{k}' is given twice in this map"));
                        ok = false;
                    }
                    match self.json(x, widget) {
                        Some(v) => { out.insert(k.clone(), v); }
                        None => ok = false,
                    }
                }
                if !ok { return None; }
                let mut v = Value::Object(out);
                // {'Hex': '#FF5722'}, a colour as the agent's JSON may give it: stored as {'Custom': [r, g, b, a]}.
                if v.as_object().is_some_and(|o| o.len() == 1 && o.contains_key("Hex")) {
                    crate::widgets::normalize_hex_colors(&mut v);
                }
                v
            }
            ExprKind::Call(c) => {
                let what = match serde_json::from_value::<Kind>(json!(c.name)) {
                    Ok(_) => format!("a widget ({}) can only be in children: […], child: or root:", c.name),
                    Err(_) => format!("{}(…) isn't a value of the format: write the value as a literal (a string, a number, a list, a map)", c.name),
                };
                self.error(e.pos, widget, what);
                return None;
            }
            ExprKind::Invalid => return None,
        })
    }

    /// A widget of the text as the agent's JSON (`compact_node`'s form), each argument checked where it is.
    fn widget(&mut self, call: &Call) -> Option<Value> {
        let kind = serde_json::from_value::<Kind>(json!(call.name)).ok();
        let id_arg = call.args.iter().find(|a| a.name == "id");
        let id = id_arg.and_then(|a| match &a.value.kind { ExprKind::Num(n) => n.parse::<u64>().ok(), _ => None });
        let label = match id {
            Some(id) if id != 0 => format!("{} #{id}", call.name),
            _ => format!("{} (new)", call.name),
        };
        if kind.is_none() {
            let kinds: Vec<String> = crate::widgets::ALL.iter().map(|s| format!("{:?}", s.kind)).collect();
            self.error(call.pos, None, unknown_kind(&call.name, &kinds));
        }
        // Ids are taken in the order fix_node takes them: a widget before its children.
        if let Some(id) = id.filter(|id| *id != 0 && kind.is_some()) {
            if !self.seen.insert(id) {
                let where_ = if self.elsewhere.contains(&id) { "another page or component of the project" } else { "another widget of this file" };
                let pos = id_arg.map_or(call.pos, |a| a.value.pos);
                self.warnings.push(format!("{pos}: {label}: id {id} is already used by {where_}: this widget gets a new id"));
            }
        }
        let names = kind.map(crate::widgets::agent_names).unwrap_or_default();
        for p in &call.positional {
            let hint = match names.first() {
                Some(first) => format!(" ({first}: …)"),
                None => String::new(),
            };
            self.error(p.pos, Some(&label), format!("positional argument: every argument is named{hint}"));
        }
        let mut own = Map::new();
        let mut props = Map::new();
        let mut children: Option<Vec<Value>> = None;
        let mut given: Vec<&Arg> = vec![];
        let mut ok = true;
        for a in &call.args {
            if let Some(first) = given.iter().find(|b| b.name == a.name || (b.name == "child" && a.name == "children") || (b.name == "children" && a.name == "child")) {
                let at = first.pos;
                let what = if first.name == a.name { format!("{} is given twice (first at {at})", a.name) } else { format!("{} and {} are both given (first at {at}): write children: […]", first.name, a.name) };
                self.error(a.pos, Some(&label), what);
                ok = false;
                continue;
            }
            given.push(a);
            match a.name.as_str() {
                "children" => match &a.value.kind {
                    ExprKind::List(items) => {
                        let mut list = vec![];
                        for x in items {
                            match &x.kind {
                                ExprKind::Call(c) => match self.widget(c) { Some(w) => list.push(w), None => ok = false },
                                ExprKind::Invalid => ok = false,
                                _ => {
                                    self.error(x.pos, Some(&label), "children holds widgets: Kind(…)");
                                    ok = false;
                                }
                            }
                        }
                        children = Some(list);
                    }
                    ExprKind::Invalid => ok = false,
                    _ => {
                        self.error(a.value.pos, Some(&label), "children is a list of widgets: children: [Text(…), …]");
                        ok = false;
                    }
                },
                // Flutter's `child:`, read as a list of one.
                "child" => match &a.value.kind {
                    ExprKind::Call(c) => match self.widget(c) { Some(w) => children = Some(vec![w]), None => ok = false },
                    ExprKind::Invalid => ok = false,
                    _ => {
                        self.error(a.value.pos, Some(&label), "child is a widget: child: Text(…)");
                        ok = false;
                    }
                },
                name => match self.json(&a.value, Some(&label)) {
                    None => ok = false,
                    Some(v) if name == "id" => match v.as_u64() {
                        Some(id) => { own.insert("id".into(), json!(id)); }
                        None => {
                            self.error(a.value.pos, Some(&label), format!("id can't be {}: expected a whole number (0 for a new widget)", short(&inline(&v))));
                            ok = false;
                        }
                    },
                    Some(v) => match node_field(kind, name) {
                        Some(field) => { own.insert(field.into(), v); }
                        None => { props.insert(name.into(), v); }
                    },
                },
            }
        }
        let kind = kind?;
        if !ok {
            return None;
        }
        let mut v = Map::new();
        if let Some(id) = own.remove("id") {
            v.insert("id".into(), id);
        }
        v.insert("kind".into(), json!(call.name));
        if !props.is_empty() {
            v.insert("props".into(), Value::Object(props));
        }
        v.extend(own);
        let mut v = Value::Object(v);
        if !self.check(kind, &v, call, &label) {
            return None;
        }
        if let Some(c) = children {
            v["children"] = Value::Array(c);
        }
        Some(v)
    }

    /// One widget's own arguments (its JSON without children) completed and read as the builder reads them; a
    /// problem is said at the argument it comes from. Whether it is fine.
    fn check(&mut self, kind: Kind, own: &Value, call: &Call, label: &str) -> bool {
        match read_widget(own) {
            Ok(unknown) if unknown.is_empty() => true,
            Ok(unknown) => {
                for path in unknown {
                    self.unknown_field(kind, &path, call, label);
                }
                false
            }
            Err(whole) => {
                let before = self.errors.len();
                for a in call.args.iter().filter(|a| !["id", "children", "child"].contains(&a.name.as_str())) {
                    let Some(value) = self.json(&a.value, Some(label)) else { continue };
                    let mut single = json!({ "kind": call.name });
                    match node_field(Some(kind), &a.name) {
                        Some(field) => single[field] = value.clone(),
                        None => single["props"] = json!({ a.name.clone(): value.clone() }),
                    }
                    if let Err(e) = read_widget(&single) {
                        self.error(a.value.pos, Some(label), wrong_value(kind, &a.name, &value, &e));
                    }
                }
                if self.errors.len() == before {
                    self.error(call.pos, Some(label), whole);
                }
                false
            }
        }
    }

    /// A field of a widget that doesn't exist (`props.fontsize`, `props.button.foo`, `inspector.bar`), said at its
    /// argument with the nearest name.
    fn unknown_field(&mut self, kind: Kind, path: &str, call: &Call, label: &str) {
        let parts: Vec<&str> = path.split('.').collect();
        let (arg, rest) = match parts.as_slice() {
            ["props", arg, rest @ ..] => (arg.to_string(), rest),
            [field, rest @ ..] => (node_arg(Some(kind), field), rest),
            [] => return,
        };
        let arg = arg.as_str();
        let pos = call.args.iter().find(|a| a.name == arg).map_or(call.pos, |a| a.pos);
        let template = crate::storage::template_value(kind);
        if rest.is_empty() {
            let mut known = crate::widgets::agent_names(kind);
            known.extend(["id", "children", "child"].map(String::from));
            known.extend(NODE_FIELDS.iter().map(|f| node_arg(Some(kind), f)));
            known.extend(template["props"].as_object().into_iter().flatten().map(|(k, _)| k.clone()));
            let hint = crate::ai_builder::closest(arg, &known).map(|k| format!("; did you mean {k}?")).unwrap_or_else(|| format!(" ({} takes {}…; see get_schema)", call.name, known.iter().take(6).cloned().collect::<Vec<_>>().join(", ")));
            self.error(pos, Some(label), format!("unknown argument {arg}{hint}"));
        } else {
            // The object the field was in, in a new widget of the kind: its fields are the ones to suggest.
            let (field, within) = rest.split_last().expect("rest isn't empty");
            let base = if parts.first() == Some(&"props") { &template["props"] } else { &template };
            let first = if parts.first() == Some(&"props") { parts[1] } else { parts[0] };
            let at = std::iter::once(&first).chain(within).try_fold(base, |at, k| at.get(*k));
            let known: Vec<String> = at.and_then(|x| x.as_object()).map(|o| o.keys().cloned().collect()).unwrap_or_default();
            let hint = crate::ai_builder::closest(field, &known).map(|k| format!("; did you mean '{k}'?")).unwrap_or_default();
            self.error(pos, Some(label), format!("{arg}: the field '{}' doesn't exist{hint}", rest.join(".")));
        }
    }
}

/// A widget's JSON (no children) completed and read: the fields that don't exist, or why it can't be read.
fn read_widget(own: &Value) -> Result<Vec<String>, String> {
    let mut v = own.clone();
    v["children"] = json!([]);
    crate::ai_builder::fix_node(&mut v, &mut HashSet::new())?;
    let mut unknown = vec![];
    let _: Node = serde_ignored::deserialize(v, |p| unknown.push(p.to_string())).map_err(|e: serde_json::Error| e.to_string())?;
    Ok(unknown)
}

/// A long value cut for a message.
fn short(s: &str) -> String {
    match s.chars().count() > 60 {
        true => s.chars().take(57).collect::<String>() + "…",
        false => s.to_string(),
    }
}

/// Why a value doesn't fit an argument, with what it takes.
fn wrong_value(kind: Kind, name: &str, value: &Value, error: &str) -> String {
    let error = error.strip_prefix(&format!("{kind:?}: ")).unwrap_or(error);
    let shown = short(&inline(value));
    let Some(prop) = crate::widgets::spec(kind).and_then(|s| s.props.iter().find(|p| p.name == name)) else {
        return format!("{name} can't be {shown}: {error}");
    };
    if !error.contains("can't be") {
        return error.replace(&format!("\"{name}\""), name);
    }
    use crate::widgets::PropType;
    let expected = match prop.ty {
        PropType::Text => "a string".to_string(),
        PropType::Number => "a number".to_string(),
        PropType::Integer => "a whole number".to_string(),
        PropType::Bool => "true or false".to_string(),
        PropType::Color => "a colour: a theme colour name ('Primary'), '#RRGGBB' or '#AARRGGBB'".to_string(),
        PropType::Choice(c) => format!("one of {}", c.iter().map(|x| format!("'{x}'")).collect::<Vec<_>>().join(", ")),
        PropType::Object => "a map or a list, as get_schema describes it".to_string(),
    };
    format!("{name} can't be {shown}: expected {expected}{}", if prop.optional { " or null" } else { "" })
}

/// An unknown widget kind, with the nearest one, or what to write instead of a Flutter widget that is a setting here.
fn unknown_kind(name: &str, kinds: &[String]) -> String {
    let setting = match name {
        "Padding" => Some("padding is a prop of every widget: padding: [start, top, end, bottom] on the widget itself"),
        "Center" | "Align" => Some("alignment is a prop of every widget (align) on the widget itself"),
        "Expanded" | "Flexible" => Some("expansion is a prop of every widget (flex, flexible) on the widget itself"),
        "SizedBox" => Some("write a Container with width and height, or a Spacer"),
        "Scaffold" => Some("the page is the Scaffold: write its widgets under root:"),
        "SingleChildScrollView" => Some("make the Column or Row scrollable (scrollable: true)"),
        "GestureDetector" | "InkWell" => Some("actions are a prop of every widget (flows) on the widget itself"),
        _ => None,
    };
    match (setting, crate::ai_builder::closest(name, kinds)) {
        (Some(s), _) => format!("{name} isn't a widget of the builder: {s}"),
        (None, Some(k)) => format!("unknown widget {name}; did you mean {k}?"),
        (None, None) => format!("unknown widget {name} (the widgets are the kinds get_schema describes: Column, Row, Container, Text, Button…)"),
    }
}

#[cfg(test)]
mod tests;
