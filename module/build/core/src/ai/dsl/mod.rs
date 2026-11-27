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
//! The agent's files, `--check-dart` / `--apply-dart` and the MCP tools: `workspace`.

pub mod flutter;
pub mod formats;
pub mod parse;
pub mod workspace;

pub use parse::DslError;
pub use flutter::dart_template;
use parse::{Arg, Call, Expr, ExprKind, Parser, Pos};

use crate::core::model::{Component, Kind, Node, Page, Project};
use serde_json::{json, Map, Value};
use std::collections::HashSet;

/// What the agent reads to write these files (dsl/README.md in its folder).
pub const README: &str = include_str!("README.md");

/// Lines are kept within this many characters where they can be (a long string stays on its line).
pub const WIDTH: usize = 100;

/// Fields of a widget's JSON that aren't props: written as named arguments of their own.
pub const NODE_FIELDS: [&str; 4] = ["name", "inspector", "animations", "flows"];

/// The argument a widget field of `NODE_FIELDS` is written as: its own name, or `widget<Name>` when the kind has a
/// prop of that name (RiveAnimation's `animations` is the list of its Rive animations; its effects are
/// `widgetAnimations`).
pub fn node_arg(kind: Option<Kind>, field: &str) -> String {
    match kind.is_some_and(|k| crate::widget::agent_names(k).iter().any(|n| n == field)) {
        true => format!("widget{}{}", field[..1].to_uppercase(), &field[1..]),
        false => field.to_string(),
    }
}

/// The widget field an argument stands for, if it isn't a prop.
pub fn node_field(kind: Option<Kind>, arg: &str) -> Option<&'static str> {
    NODE_FIELDS.iter().copied().find(|f| node_arg(kind, f) == arg)
}

// ---------------------------------------------------------------- writer

/// A page as the agent reads it in Dart.
pub fn page_to_dart(project: &Project, page: &Page) -> String {
    let mut v = serde_json::to_value(page).expect("a page is always JSON");
    let mut template = serde_json::to_value(Page::new(&page.name)).expect("a page is always JSON");
    for o in [v.as_object_mut(), template.as_object_mut()].into_iter().flatten() {
        o.remove("root");
    }
    // What differs from a new page, as a project file keeps a widget (crate::core::storage): read back by
    // `ai_builder::complete_page`.
    crate::core::storage::strip_defaults(&mut v, &template);
    // Its parameters and state variables without what a new variable has (read back by complete_variables).
    for k in ["params", "state"] {
        if let Some(x) = v.get_mut(k) { compact_variables(x); }
    }
    // The settings a Scaffold says are written as one (`root: Scaffold(appBar: AppBar(…), body: …)`), when the page
    // reads back the same from it; else under the names of project.json (`app_bar: {…}`), as before.
    let fields = v.as_object().cloned().unwrap_or_default();
    let mut rest = fields.clone();
    let scaffold = flutter::show_scaffold(&mut rest);
    if !scaffold.is_empty() {
        let text = page_text(project, page, &rest, scaffold);
        if page_from_dart(&text, project, Some(page.id)).is_ok_and(|(back, _)| back == *page) {
            return text;
        }
    }
    page_text(project, page, &fields, vec![])
}

/// A page's file: its fields (those that differ from a new page's), then its root, in a `Scaffold` with `scaffold`'s
/// arguments when there are some.
pub fn page_text(project: &Project, page: &Page, fields: &serde_json::Map<String, Value>, scaffold: Vec<(String, String)>) -> String {
    let mut args: Vec<(String, Item)> = vec![
        ("id".into(), Item::Value(json!(page.id))),
        ("name".into(), Item::Value(json!(page.name))),
        ("route".into(), Item::Value(json!(page.route))),
    ];
    for (k, x) in fields {
        if !["id", "name", "route"].contains(&k.as_str()) {
            args.push((k.clone(), Item::Value(x.clone())));
        }
    }
    // Compared with a new page's root (no Fill / Fill on every page): read back from the same (fix_page_root).
    let root = crate::ai::builder::compact_page_root_dart(&page.root);
    args.push(("root".into(), match scaffold.is_empty() {
        true => Item::Widget(root),
        false => Item::Scaffold(scaffold, root),
    }));
    file(project, "page", &page.name, "Page", args)
}

/// A component as the agent reads it in Dart.
/// Its parameters and state variables are written `params:` and `state:` (as a page's), not in its root's inspector.
pub fn component_to_dart(project: &Project, component: &Component) -> String {
    let mut root = crate::ai::builder::compact_node_dart(&component.root);
    let mut args = vec![
        ("id".into(), Item::Value(json!(component.id))),
        ("name".into(), Item::Value(json!(component.name))),
    ];
    for (field, arg) in COMPONENT_FIELDS {
        if let Some(mut x) = root.get_mut("inspector").and_then(|i| i.as_object_mut()).and_then(|i| i.remove(field)) {
            compact_variables(&mut x);
            args.push((arg.into(), Item::Value(x)));
        }
    }
    if root.get("inspector").and_then(|i| i.as_object()).is_some_and(|i| i.is_empty()) {
        root.as_object_mut().map(|o| o.remove("inspector"));
    }
    args.push(("root".into(), Item::Widget(root)));
    file(project, "component", &component.name, "Component", args)
}

pub enum Item {
    Value(Value),
    /// A widget's JSON as `compact_node` gives it.
    Widget(Value),
    /// A page's `Scaffold(…)`: its arguments as Dart code, then its body (the page's root).
    Scaffold(Vec<(String, String)>, Value),
}

/// A component's own fields kept in its root's inspector, and the argument of `Component(…)` each is written as.
pub const COMPONENT_FIELDS: [(&str, &str); 2] = [("component_parameters", "params"), ("component_state", "state")];

/// Variables as the files write them: without what a new variable has (`complete_variables` gives it back).
pub fn compact_variables(list: &mut Value) {
    let template = serde_json::to_value(crate::core::model::Variable::new("", crate::core::model::VarType::String, "")).expect("a variable is JSON");
    for v in list.as_array_mut().into_iter().flatten().filter_map(|v| v.as_object_mut()) {
        v.retain(|k, x| ["name", "ty"].contains(&k.as_str()) || template.get(k) != Some(x));
    }
}

pub fn file(project: &Project, what: &str, name: &str, constructor: &str, args: Vec<(String, Item)>) -> String {
    let shown = name.replace(['\n', '\r'], " ");
    let mut out = format!("// FullApp {what} \"{shown}\" — edit it, then check it (see dsl/README.md).\n");
    let lead = format!("final {} = ", variable_name(name, what));
    out.push_str(&lead);
    out.push_str(&call_multiline(constructor, &args, 0, project));
    out.push_str(";\n");
    out
}

/// The Dart variable a page or component is assigned to: its name in lowerCamelCase (`HomePage` → `homePage`).
pub fn variable_name(name: &str, what: &str) -> String {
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

pub fn pad(level: usize) -> String {
    "  ".repeat(level)
}

/// `name(\n  arg: value,\n  …\n)` at `level`.
pub fn call_multiline(name: &str, args: &[(String, Item)], level: usize, project: &Project) -> String {
    let mut out = format!("{name}(\n");
    for (k, item) in args {
        let lead = (level + 1) * 2 + k.len() + 2;
        let text = match item {
            Item::Value(v) => value(v, level + 1, lead),
            Item::Widget(w) => widget(w, level + 1, lead, project, k == "root" && name == "Page"),
            Item::Scaffold(settings, body) => {
                let mut out = "Scaffold(\n".to_string();
                for (a, code) in settings {
                    out.push_str(&format!("{}{a}: {},\n", pad(level + 2), code.replace('\n', &format!("\n{}", pad(level + 2)))));
                }
                out.push_str(&format!("{}body: {},\n", pad(level + 2), widget(body, level + 2, (level + 2) * 2 + 6, project, true)));
                out + &pad(level + 1) + ")"
            }
        };
        out.push_str(&format!("{}{k}: {text},\n", pad(level + 1)));
    }
    out.push_str(&pad(level));
    out.push(')');
    out
}

/// The named arguments of a widget, in order: `id`, `name`, the registry's props (in its order), the other stored
/// fields, `inspector`, `animations`, `flows`; then its children, if it has them.
pub fn widget_args(w: &Value, project: &Project, root: bool) -> (String, Vec<(String, Value)>, Option<Vec<Value>>) {
    let mut w = w.clone();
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
        let names = k.map(crate::widget::agent_names).unwrap_or_default();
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
    // A component instance's values for the component's parameters (inspector.component_arguments).
    if k == Some(Kind::ComponentRef) {
        if let Some(arguments) = w.get_mut("inspector").and_then(|i| i.as_object_mut()).and_then(|i| i.remove("component_arguments")) {
            let component = w.pointer("/props/component").and_then(|c| c.as_u64()).unwrap_or(0);
            args.push(("arguments".into(), short_arguments(project, component, arguments)));
        }
        if w.get("inspector").and_then(|i| i.as_object()).is_some_and(|i| i.is_empty()) {
            w.as_object_mut().map(|o| o.remove("inspector"));
        }
    }
    // The animations' options by trigger (inspector.animation_options), next to the animations.
    let options = w.get_mut("inspector").and_then(|i| i.as_object_mut()).and_then(|i| i.remove("animation_options")).map(|o| short_options(&o));
    if w.get("inspector").and_then(|i| i.as_object()).is_some_and(|i| i.is_empty()) {
        w.as_object_mut().map(|o| o.remove("inspector"));
    }
    for field in NODE_FIELDS.iter().skip(1) {
        if let Some(x) = w.get(*field) {
            let mut x = x.clone();
            if *field == "animations" { short_animations(&mut x); }
            args.push((node_arg(k, field), x));
        }
        if *field == "animations" {
            if let Some(o) = options.clone().filter(|o| o.as_object().is_some_and(|m| !m.is_empty())) {
                args.push((OPTIONS_ARG.into(), o));
            }
        }
    }
    let children = w.get("children").and_then(|c| c.as_array()).cloned();
    flutter::show_args(&kind, &mut args, project, root, w.get("id").and_then(|i| i.as_u64()));
    (kind, args, children)
}

/// A parameter of a project's component by name.
pub fn component_parameter<'p>(project: &'p Project, component: u64, name: &str) -> Option<&'p crate::core::model::Variable> {
    project.component(component)?.root.inspector.component_parameters.iter().find(|v| v.name == name)
}

/// An instance's arguments as the files write them: an input of the parameter's type is its value as text, or the
/// binding it reads (when it has no value); any other input is written whole. `long_arguments` reads them back.
pub fn short_arguments(project: &Project, component: u64, arguments: Value) -> Value {
    let Value::Object(map) = arguments else { return arguments };
    Value::Object(map.into_iter().map(|(name, input)| {
        let ty = component_parameter(project, component, &name).map(|p| serde_json::to_value(p.ty).expect("a type is JSON"));
        let short = match (ty, input.get("ty"), input.get("value").and_then(|v| v.as_str()), input.get("variable")) {
            (Some(t), Some(it), Some(value), None | Some(Value::Null)) if t == *it => Some(Value::String(value.to_string())),
            (Some(t), Some(it), Some(""), Some(b)) if t == *it && b.is_object() => Some(b.clone()),
            _ => None,
        };
        (name, short.unwrap_or(input))
    }).collect())
}

/// A widget at `level`, its first line starting at column `lead`: on one line when it has no children and fits.
/// `root`: a page's root (compared with a new page's root).
pub fn widget(w: &Value, level: usize, lead: usize, project: &Project, root: bool) -> String {
    let (kind, args, children) = widget_args(w, project, root);
    let named = |k: &str| if k.is_empty() { String::new() } else { format!("{k}: ") };
    if children.as_ref().is_none_or(|c| c.is_empty()) {
        let mut parts: Vec<String> = args.iter().map(|(k, x)| format!("{}{}", named(k), inline(x))).collect();
        if children.is_some() {
            parts.push("children: []".into());
        }
        let one = format!("{kind}({})", parts.join(", "));
        if lead + one.chars().count() < WIDTH && !one.contains('\n') {
            return one;
        }
    }
    let mut out = format!("{kind}(\n");
    for (k, x) in &args {
        let lead = (level + 1) * 2 + named(k).len();
        out.push_str(&format!("{}{}{},\n", pad(level + 1), named(k), value(x, level + 1, lead)));
    }
    match children {
        Some(c) if c.is_empty() => out.push_str(&format!("{}children: [],\n", pad(level + 1))),
        Some(c) => {
            out.push_str(&format!("{}children: [\n", pad(level + 1)));
            for child in &c {
                out.push_str(&format!("{}{},\n", pad(level + 2), widget(child, level + 2, (level + 2) * 2, project, false)));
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
pub fn value(v: &Value, level: usize, lead: usize) -> String {
    if let Some(code) = flutter::raw_code(v) {
        return code.replace('\n', &format!("\n{}", pad(level)));
    }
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

pub fn inline(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        // The JSON number's own text: an f32 stored as 24.0 stays 24.0 (and an integer stays an integer).
        Value::Number(n) => n.to_string(),
        Value::String(s) => match flutter::raw_code(v) {
            Some(code) => code.to_string(),
            None => string(s),
        },
        Value::Array(items) => format!("[{}]", items.iter().map(inline).collect::<Vec<_>>().join(", ")),
        Value::Object(o) => format!("{{{}}}", o.iter().map(|(k, x)| format!("{}: {}", string(k), inline(x))).collect::<Vec<_>>().join(", ")),
    }
}

/// A Dart string literal in single quotes: `\`, `'`, `$` and control characters escaped.
pub fn string(s: &str) -> String {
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
    let mut call = parse_file(text, "Page")?;
    let mut low = flutter::Lower::new(project);
    low.page(&mut call);
    let mut r = Reader::new(project, current);
    r.take(low);
    let page = r.page(&call);
    let (mut page, mut warnings): (Page, Vec<String>) = r.finish(page, true, |r, item| r.complete_page(item, &call))?;
    link_self_refs(&mut page.root);
    warnings.extend(link_widget_refs(&mut page.root, Some(&mut page.on_load), text)?);
    // Where the Widget Tree lists the bar isn't said in Dart: the page it replaces keeps its order, a new page is
    // listed as one made in the builder (body, then bar).
    let after_body = current.and_then(|id| project.page(id)).map(|p| p.app_bar.as_ref().is_some_and(|b| b.after_body)).unwrap_or(true);
    if let Some(bar) = page.app_bar.as_mut() { bar.after_body = after_body; }
    Ok((page, warnings))
}

/// Read a component written in Dart (as `page_from_dart`, `current` being the component it replaces).
pub fn component_from_dart(text: &str, project: &Project, current: Option<u64>) -> Result<(Component, Vec<String>), Vec<DslError>> {
    let mut call = parse_file(text, "Component")?;
    let mut low = flutter::Lower::new(project);
    low.component(&mut call);
    let mut r = Reader::new(project, current);
    r.take(low);
    let component = r.component(&call);
    let (mut component, mut warnings): (Component, Vec<String>) = r.finish(component, false, |r, item| r.complete_component(item, &call))?;
    link_self_refs(&mut component.root);
    warnings.extend(link_widget_refs(&mut component.root, None, text)?);
    Ok((component, warnings))
}

/// One widget of a page or component, with its children, as its file writes it (`get_page_dart(page, widget)`: a part
/// of a big page, to read and send back without the rest). `owner`: `page "HomePage"`. A page's root is compared with
/// a new page's root, as in the page's file.
pub fn widget_to_dart(project: &Project, owner: &str, node: &Node, page_root: bool) -> String {
    let v = match page_root {
        true => crate::ai::builder::compact_page_root_dart(node),
        false => crate::ai::builder::compact_node_dart(node),
    };
    format!("// FullApp {owner}, widget {:?} #{} and its children — edit it, then send it back for this widget.\n{}\n", node.kind, node.id, widget(&v, 0, 0, project, page_root))
}

/// Read one widget written in Dart (`widget_to_dart`, edited) in place of the widget `id` of `root` (the root of the
/// page or component `owner`; `page`: a page's, whose own root is completed from a new page's root): the root it
/// gives, and warnings. The ids of the rest of the project and of the rest of `root` are taken; generated children's
/// items above the widget are known to it.
pub fn widget_from_dart(text: &str, project: &Project, owner: u64, root: &Node, id: u64, page: bool) -> Result<(Node, Vec<String>), Vec<DslError>> {
    let at = |message: String| vec![DslError::at(Pos { line: 1, column: 1 }, None, message)];
    let Some(old) = root.find(id) else { return Err(at(format!("no widget #{id} there"))) };
    let mut parser = Parser::new(text)?;
    let call = match parser.file(&format!("{:?}", old.kind)) {
        Ok(call) if parser.errors.is_empty() => call,
        Ok(_) => return Err(sorted(parser.errors)),
        Err(e) => {
            let mut errors = parser.errors;
            errors.push(e);
            return Err(sorted(errors));
        }
    };
    if matches!(call.name.as_str(), "Page" | "Component") {
        return Err(vec![DslError::at(call.pos, None, format!("this is a whole {}: send it without a widget, or send only the widget #{id}", call.name.to_lowercase()))]);
    }
    let mut low = flutter::Lower::new(project);
    let Some(call) = low.widget_call(call) else { return Err(sorted(low.errors)) };
    let mut r = Reader::new(project, Some(owner));
    r.take(low);
    // The rest of the page or component keeps its ids.
    let mut kept = HashSet::new();
    root.walk(&mut |n| { kept.insert(n.id); });
    old.walk(&mut |n| { kept.remove(&n.id); });
    r.elsewhere.extend(kept.iter().copied());
    r.seen.extend(kept);
    let read = r.widget(&call);
    let Some(mut v) = read.filter(|_| r.errors.is_empty()) else { return Err(sorted(r.errors)) };
    let mut seen = r.elsewhere.clone();
    let fixed = crate::ai::builder::fix_tree(&mut v, &mut seen, page && id == root.id, true, &r.kept);
    fixed.map_err(at)?;
    // The generated children's items above it (link_dynamic_items, as on the whole page).
    let mut generating = vec![];
    fn above(n: &Node, id: u64, path: &mut Vec<(String, u64)>) -> bool {
        if n.id == id {
            return true;
        }
        let pushed = n.inspector.dynamic.as_ref().filter(|d| !d.variable.is_empty()).map(|d| path.push((d.variable.clone(), n.id))).is_some();
        if n.children.iter().any(|c| above(c, id, path)) {
            return true;
        }
        if pushed { path.pop(); }
        false
    }
    above(root, id, &mut generating);
    link_dynamic_items(&mut v, &mut generating);
    let mut unknown = vec![];
    let node: Node = match serde_ignored::deserialize(v, |path| unknown.push(path.to_string())) {
        Ok(_) if !unknown.is_empty() => return Err(unknown.iter().map(|p| DslError::at(call.pos, None, format!("\"{p}\" doesn't exist in the format"))).collect()),
        Ok(node) => node,
        Err(e) => return Err(at(e.to_string())),
    };
    let mut new_root = root.clone();
    match new_root.id == id {
        true => new_root = node,
        false => {
            if let Some(slot) = new_root.find_mut(id) { *slot = node; }
        }
    }
    let mut warnings = r.warnings;
    link_self_refs(&mut new_root);
    warnings.extend(link_widget_refs(&mut new_root, None, text)?);
    Ok((new_root, warnings))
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

pub fn parse_file(text: &str, expected: &str) -> Result<Call, Vec<DslError>> {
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

pub fn sorted(mut errors: Vec<DslError>) -> Vec<DslError> {
    errors.sort_by_key(|e| (e.line, e.column));
    errors.dedup();
    errors
}

pub struct Reader<'a> {
    pub project: &'a Project,
    pub current: Option<u64>,
    pub errors: Vec<DslError>,
    pub warnings: Vec<String>,
    /// Widget ids taken: by the other pages and components, then by the widgets read so far.
    pub seen: HashSet<u64>,
    /// Widget ids of the other pages and components (fix_node gives a widget repeating one a new id).
    pub elsewhere: HashSet<u64>,
    /// The project's bindings under a key their widget doesn't have, by widget id: kept when the widget keeps its id
    /// (the project's diagnostics say them); a new one is refused.
    pub kept: crate::ai::builder::KeptBindings,
}

impl<'a> Reader<'a> {
    pub fn new(project: &'a Project, current: Option<u64>) -> Reader<'a> {
        let mut elsewhere = HashSet::new();
        let roots = project.owned_roots().into_iter();
        for (_, root) in roots.filter(|(id, _)| Some(*id) != current) {
            root.walk(&mut |n| { elsewhere.insert(n.id); });
        }
        let kept = crate::ai::builder::kept_bindings(project);
        Reader { project, current, errors: vec![], warnings: vec![], seen: elsewhere.clone(), elsewhere, kept }
    }

    /// What reading Flutter's forms found (`flutter::Lower`): its problems and warnings come first.
    pub fn take(&mut self, low: flutter::Lower) {
        self.errors.extend(low.errors);
        self.warnings.extend(low.warnings);
    }

    /// The JSON read, completed (`complete`), as `T`; or the errors. A page's root is completed from a new page's
    /// root, as the writer compared it (`page`).
    pub fn finish<T: serde::de::DeserializeOwned>(mut self, item: Option<Value>, page: bool, complete: impl Fn(&mut Self, &mut Value)) -> Result<(T, Vec<String>), Vec<DslError>> {
        let Some(mut item) = item.filter(|_| self.errors.is_empty()) else { return Err(sorted(self.errors)) };
        complete(&mut self, &mut item);
        let mut seen = self.elsewhere.clone();
        if let Some(root) = item.get_mut("root") {
            let fixed = crate::ai::builder::fix_tree(root, &mut seen, page, true, &self.kept);
            if let Err(e) = fixed {
                return Err(vec![DslError::at(Pos { line: 1, column: 1 }, None, e)]);
            }
            link_dynamic_items(root, &mut vec![]);
        }
        let mut unknown = vec![];
        match serde_ignored::deserialize::<_, _, T>(item, |path| unknown.push(path.to_string())) {
            // Each argument was checked where it is: what is left has no place in the text.
            Ok(_) if !unknown.is_empty() => Err(unknown.iter().map(|p| DslError::at(Pos { line: 1, column: 1 }, None, format!("\"{p}\" doesn't exist in the format"))).collect()),
            Ok(x) => Ok((x, self.warnings)),
            Err(e) => Err(vec![DslError::at(Pos { line: 1, column: 1 }, None, e.to_string())]),
        }
    }

    /// Where a value of the format's own (flows, inspector, bindings, a page's on_load…) goes wrong: its innermost part
    /// that doesn't read, said at its place with its path and how it is written. Whether something was said.
    pub fn explain(&mut self, shape: Shape, e: &Expr, label: &str, path: &str) -> bool {
        let Some(v) = expr_json(e) else { return false };
        let Err(error) = shape.reads(&completed(shape, &v)) else { return false };
        let mut said = false;
        for (s, x, p) in parts(shape, e, path) {
            said |= self.explain(s, x, label, &p);
        }
        if said {
            return true;
        }
        let message = match shape {
            Shape::Action => action_problem(&v, &error),
            Shape::Trigger => {
                let triggers = formats::variant_names::<crate::core::model::Trigger>();
                let hint = v.as_str().and_then(|t| crate::ai::builder::closest(t, &triggers)).map(|t| format!("did you mean '{t}'? ")).unwrap_or_default();
                format!("{} isn't a trigger: {hint}the triggers are {}", short(&inline(&v)), triggers.join(", "))
            }
            Shape::Inspector => {
                let known: Vec<String> = serde_json::to_value(crate::editor::property::inspector::Inspector::default()).ok().and_then(|x| x.as_object().map(|o| o.keys().cloned().collect())).unwrap_or_default();
                format!("{} (inspector's fields: {}; generated children: get_formats('dynamic'))", plain_error(&error), known.join(", "))
            }
            _ => {
                let (example, topic) = shape.written();
                let written = if example.is_empty() { String::new() } else { format!("; it is written {example}") };
                format!("{}{written} (get_formats('{topic}'))", plain_error(&error))
            }
        };
        self.error(e.pos, Some(label), format!("{path}: {message}"));
        true
    }

    /// The catalogue calls of actions that read (`call_problem`), each said at its place. Whether all are fine.
    pub fn check_calls(&mut self, shape: Shape, e: &Expr, label: &str, path: &str) -> bool {
        let mut ok = true;
        if shape == Shape::Action {
            if let Some(problem) = expr_json(e).as_ref().and_then(|v| call_problem(v, self.project)) {
                self.error(e.pos, Some(label), format!("{path}: {problem}"));
                ok = false;
            }
        }
        for (s, x, p) in parts(shape, e, path) {
            if matches!(s, Shape::Flow | Shape::Actions | Shape::Action | Shape::Branches | Shape::ElseIfs) {
                ok &= self.check_calls(s, x, label, &p);
            }
        }
        ok
    }

    /// `explain` for an argument whose value the reader completed (`v`: actions without fields made plain, variables
    /// completed): it is checked as read, and said at the text's places.
    pub fn explain_value(&mut self, shape: Shape, e: &Expr, v: &Value, label: &str, path: &str) -> bool {
        // What the reader completes isn't the agent's mistake.
        if shape.reads(&completed(shape, v)).is_ok() {
            return false;
        }
        self.explain(shape, e, label, path)
    }

    pub fn error(&mut self, pos: Pos, widget: Option<&str>, message: impl Into<String>) {
        self.errors.push(DslError::at(pos, widget, message));
    }

    /// The keys of a widget's `bindings:` (a page's: `kind` None), each said at its place when the widget doesn't have
    /// it (`widgets::binding_problem`): the binding would do nothing. One the project already had on the widget of that
    /// id stays. Whether all are fine.
    pub fn check_bindings(&mut self, kind: Option<Kind>, id: Option<u64>, call: &Call, label: &str) -> bool {
        let Some(ExprKind::Map(entries)) = call.args.iter().find(|a| a.name == "bindings").map(|a| &a.value.kind) else { return true };
        let mut ok = true;
        for (key, at, _) in entries {
            if id.is_some_and(|id| self.kept.contains(&(id, key.clone()))) {
                continue;
            }
            let problem = match kind {
                Some(kind) => crate::widget::binding_problem(kind, key),
                None => (key != crate::ai::builder::PAGE_BINDING).then(|| crate::ai::builder::page_binding_problem(key)),
            };
            if let Some(problem) = problem {
                self.error(*at, Some(label), problem);
                ok = false;
            }
        }
        ok
    }

    /// Named arguments of a page or component: those it knows, each once; the others refused with the nearest name.
    pub fn own_args<'c>(&mut self, call: &'c Call, label: &str, known: &[String]) -> Vec<&'c Arg> {
        for p in &call.positional {
            self.error(p.pos, Some(label), format!("positional argument: every argument is named ({})", known.iter().take(3).map(|k| format!("{k}: …")).collect::<Vec<_>>().join(", ")));
        }
        let mut out: Vec<&Arg> = vec![];
        for a in &call.args {
            if let Some(first) = out.iter().find(|b| b.name == a.name) {
                let at = first.pos;
                self.error(a.pos, Some(label), format!("{} is given twice (first at {at})", a.name));
            } else if !known.contains(&a.name) {
                let hint = crate::ai::builder::closest(&a.name, known).map(|k| format!("; did you mean {k}?")).unwrap_or_else(|| format!(" ({} takes {})", call.name, known.join(", ")));
                self.error(a.pos, Some(label), format!("unknown argument {}{hint}", a.name));
            } else {
                out.push(a);
            }
        }
        out
    }

    pub fn page(&mut self, call: &Call) -> Option<Value> {
        let template = serde_json::to_value(Page::new("")).expect("a page is always JSON");
        let mut known: Vec<String> = template.as_object().into_iter().flatten().map(|(k, _)| k.clone()).collect();
        // Left out of the JSON when empty, like the bindings.
        known.extend(["bindings".into(), "on_dispose".into(), "nav_style".into()]);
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
                    let mut v = v;
                    match a.name.as_str() {
                        "on_load" | "on_dispose" => normalize_actions(&mut v),
                        "params" | "state" => complete_variables(&mut v),
                        _ => {}
                    }
                    if !matches!(a.name.as_str(), "id" | "name") {
                        self.check_page_field(a, &v);
                    }
                    if a.name == "bindings" {
                        let id = call.args.iter().find(|a| a.name == "id").and_then(|a| match &a.value.kind { ExprKind::Num(n) => n.parse::<u64>().ok(), _ => None });
                        self.check_bindings(None, id.filter(|id| *id != 0).or(self.current), call, "Page");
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
    pub fn check_page_field(&mut self, a: &Arg, v: &Value) {
        let mut item = json!({ "name": "Check", "root": serde_json::to_value(crate::widget::template(Kind::Column)).unwrap_or_default() });
        item[a.name.as_str()] = v.clone();
        crate::ai::builder::complete_page(&mut item, "Check", &mut HashSet::new());
        let mut unknown = vec![];
        let result: Result<Page, _> = serde_ignored::deserialize(item, |p| unknown.push(p.to_string()));
        let shape = match a.name.as_str() {
            "on_load" | "on_dispose" => Some(Shape::Actions),
            "params" | "state" => Some(Shape::Variables),
            "bindings" => Some(Shape::Bindings),
            _ => None,
        };
        if (result.is_err() || !unknown.is_empty()) && shape.is_some_and(|s| self.explain_value(s, &a.value, v, "Page", &a.name)) {
            return;
        }
        if result.is_ok() && matches!(a.name.as_str(), "on_load" | "on_dispose") && !self.check_calls(Shape::Actions, &a.value, "Page", &a.name) {
            return;
        }
        if let Err(e) = result {
            self.error(a.value.pos, Some("Page"), format!("{} can't be {}: {e}", a.name, short(&inline(v))));
        }
        for path in unknown {
            self.error(a.value.pos, Some("Page"), format!("{}: {path:?} doesn't exist", a.name));
        }
    }

    pub fn complete_page(&mut self, item: &mut Value, call: &Call) {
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
        crate::ai::builder::complete_page(item, &name, &mut page_ids);
        match root {
            Some(root) => item["root"] = root,
            None => { item.as_object_mut().map(|o| o.remove("root")); }
        }
    }

    pub fn component(&mut self, call: &Call) -> Option<Value> {
        let known: Vec<String> = ["id", "name", "params", "state", "root"].map(String::from).to_vec();
        let args = self.own_args(call, "Component", &known);
        let mut item = Map::new();
        let mut lifted = vec![];
        for a in args {
            if a.name == "root" {
                if let Some(r) = self.root(a, "Component") { item.insert("root".into(), r); }
                continue;
            }
            // Its parameters and state variables, kept in its root's inspector.
            if let Some((field, _)) = COMPONENT_FIELDS.iter().find(|(_, arg)| *arg == a.name) {
                let Some(mut v) = self.json(&a.value, Some("Component")) else { continue };
                complete_variables(&mut v);
                if reads::<Vec<crate::core::model::Variable>>(&v).is_err() {
                    if !self.explain_value(Shape::Variables, &a.value, &v, "Component", &a.name) {
                        self.error(a.value.pos, Some("Component"), format!("{} is a list of variables: [{}]", a.name, formats::variable_example()));
                    }
                    continue;
                }
                lifted.push((*field, a, v));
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
        if let Some(root) = item.get_mut("root").filter(|r| r.is_object()) {
            for (field, a, v) in lifted {
                if root.pointer(&format!("/inspector/{field}")).is_some() {
                    self.error(a.pos, Some("Component"), format!("{} is given twice: here and in its root's inspector ({field}); keep {}", a.name, a.name));
                    continue;
                }
                if !root.get("inspector").is_some_and(|i| i.is_object()) {
                    root["inspector"] = json!({});
                }
                root["inspector"][field] = v;
            }
        }
        Some(Value::Object(item))
    }

    pub fn complete_component(&mut self, item: &mut Value, call: &Call) {
        let taken: HashSet<u64> = self.project.components.iter().map(|c| c.id).filter(|id| Some(*id) != self.current).collect();
        match item.get("id").and_then(|i| i.as_u64()).unwrap_or(0) {
            0 => item["id"] = json!(self.current.unwrap_or_else(crate::core::model::new_id)),
            id if taken.contains(&id) => {
                let other = self.project.components.iter().find(|c| c.id == id).map(|c| c.name.clone()).unwrap_or_default();
                let pos = call.args.iter().find(|a| a.name == "id").map_or(call.pos, |a| a.value.pos);
                self.warnings.push(format!("{pos}: Component: id {id} is the component {other}'s: this component gets a new id"));
                item["id"] = json!(crate::core::model::new_id());
            }
            _ => {}
        }
    }

    pub fn root(&mut self, a: &Arg, owner: &str) -> Option<Value> {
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
    pub fn json(&mut self, e: &Expr, widget: Option<&str>) -> Option<Value> {
        Some(match &e.kind {
            ExprKind::Str(s) => Value::String(s.clone()),
            ExprKind::Num(n) => match serde_json::from_str::<serde_json::Number>(n) {
                // Past an f32 (sizes, colours' parts…) a number is infinite once read, then written `null`: the error
                // was "invalid type: null, expected f32", with no word of the number.
                Ok(x) if x.is_f64() && x.as_f64().is_some_and(|f| (f as f32).is_infinite()) => {
                    self.error(e.pos, widget, format!("{n} is too big: numbers go up to 3.4e38"));
                    return None;
                }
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
                    crate::widget::normalize_hex_colors(&mut v);
                }
                v
            }
            ExprKind::Call(c) => {
                let what = match serde_json::from_value::<Kind>(json!(c.name)) {
                    Ok(_) if c.target.is_none() => format!("a widget ({}) can only be in children: […], child: or root:", c.name),
                    _ => format!("{} isn't a value FullApp keeps here: write the value itself (a text, a number, a colour Colors.x, EdgeInsets.all(8)…); computed values are a custom function's", flutter::expr_text(e).map(|t| short(&t)).unwrap_or_else(|| format!("{}(…)", c.name))),
                };
                self.error(e.pos, widget, what);
                return None;
            }
            ExprKind::Name(n) => {
                let hint = match n.rsplit_once('.') {
                    Some((_, last)) if last.chars().next().is_some_and(char::is_lowercase) => format!(" (maybe '{last}')"),
                    _ => String::new(),
                };
                self.error(e.pos, widget, format!("{n} is a Dart variable or constant FullApp doesn't know here: write the value itself{hint}; a variable of the project is a binding (get_formats('bindings'))"));
                return None;
            }
            ExprKind::Member(..) => {
                let t = flutter::expr_text(e).unwrap_or_default();
                self.error(e.pos, widget, format!("{} isn't a value FullApp knows here: write the value itself; a variable of the project is a binding (get_formats('bindings'))", short(&t)));
                return None;
            }
            ExprKind::Closure(_) => {
                self.error(e.pos, widget, "a function here: the actions of a widget are its callbacks (onTap: () => …, onPressed:, onChanged:) or its flows (get_formats('actions'))");
                return None;
            }
            ExprKind::Computed(what) => {
                self.error(e.pos, widget, format!("{what} isn't kept in a page: write the value itself; a value from a variable is a binding, a condition the binding's Conditional source (get_formats('bindings')), a computation a code expression '{{{{= a + b}}}}' in an action or a custom function"));
                return None;
            }
            ExprKind::Invalid => return None,
        })
    }

    /// A widget of the text as the agent's JSON (`compact_node`'s form), each argument checked where it is.
    pub fn widget(&mut self, call: &Call) -> Option<Value> {
        let kind = serde_json::from_value::<Kind>(json!(call.name)).ok();
        let id_arg = call.args.iter().find(|a| a.name == "id");
        let id = id_arg.and_then(|a| match &a.value.kind { ExprKind::Num(n) => n.parse::<u64>().ok(), _ => None });
        let label = match id {
            Some(id) if id != 0 => format!("{} #{id}", call.name),
            _ => format!("{} (new)", call.name),
        };
        if kind.is_none() {
            let kinds: Vec<String> = crate::widget::ALL.iter().map(|s| format!("{:?}", s.kind)).collect();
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
        let names = kind.map(crate::widget::agent_names).unwrap_or_default();
        for p in call.positional.iter().filter(|_| kind.is_some()) {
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
        let mut arguments: Option<&Arg> = None;
        let mut options: Option<(&Arg, Value)> = None;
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
                // A component instance's arguments: read once its component is known (below).
                "arguments" if kind == Some(Kind::ComponentRef) => arguments = Some(a),
                // A component instance's component by name (one made in the same apply has no id yet to give).
                "component" if kind == Some(Kind::ComponentRef) && matches!(a.value.kind, ExprKind::Str(_)) => {
                    let ExprKind::Str(name) = &a.value.kind else { unreachable!() };
                    match self.project.components.iter().find(|c| c.name.eq_ignore_ascii_case(name.trim())) {
                        Some(c) => { props.insert("component".into(), json!(c.id)); }
                        None => {
                            let names: Vec<String> = self.project.components.iter().map(|c| c.name.clone()).collect();
                            let hint = crate::ai::builder::closest(name, &names).map(|n| format!("; did you mean '{n}'?")).unwrap_or_default();
                            self.error(a.value.pos, Some(&label), format!("component: no component is named '{name}'{hint} (the components: {})", if names.is_empty() { "none".into() } else { names.join(", ") }));
                            ok = false;
                        }
                    }
                }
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
                    Some(v) if name == OPTIONS_ARG => match long_options(&v) {
                        Ok(list) => options = Some((a, list)),
                        Err(e) => {
                            self.error(a.value.pos, Some(&label), e);
                            ok = false;
                        }
                    },
                    Some(mut v) => match node_field(kind, name) {
                        Some(field) => {
                            if field == "flows" { normalize_flows(&mut v); }
                            if field == "animations" { long_animations(&mut v); }
                            own.insert(field.into(), v);
                        }
                        None => { props.insert(name.into(), v); }
                    },
                },
            }
        }
        let kind = kind?;
        if let Some((a, list)) = options {
            let inspector = own.entry("inspector").or_insert_with(|| json!({}));
            match inspector.as_object_mut() {
                Some(i) if i.contains_key("animation_options") => {
                    self.error(a.pos, Some(&label), format!("the animations' options are given twice: here and in inspector's animation_options; keep {OPTIONS_ARG}"));
                    ok = false;
                }
                Some(i) => { i.insert("animation_options".into(), list); }
                None => ok = false,
            }
        }
        if let Some(a) = arguments {
            let component = props.get("component").and_then(|c| c.as_u64()).unwrap_or(0);
            match self.long_arguments(component, &a.value, &label) {
                Some(_) if own.get("inspector").is_some_and(|i| i.get("component_arguments").is_some()) => {
                    self.error(a.pos, Some(&label), "arguments are given twice: here and in inspector's component_arguments; keep arguments");
                    ok = false;
                }
                Some(map) => {
                    let inspector = own.entry("inspector").or_insert_with(|| json!({}));
                    match inspector.as_object_mut() {
                        Some(i) => { i.insert("component_arguments".into(), map); }
                        None => ok = false,
                    }
                }
                None => ok = false,
            }
        }
        ok &= self.check_bindings(Some(kind), id, call, &label);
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

    /// An instance's `arguments:` as stored (`inspector.component_arguments`, inputs by parameter name), from what
    /// `short_arguments` writes and what an agent writes: a value (text, a number, true, a list: its text), a binding
    /// (`{'source': …}`), or a whole input (`{'ty': …, 'value': …}`; ty left out: the parameter's). A parameter the
    /// component doesn't have is refused with the ones it has.
    pub fn long_arguments(&mut self, component: u64, e: &Expr, label: &str) -> Option<Value> {
        let ExprKind::Map(entries) = &e.kind else {
            if !matches!(e.kind, ExprKind::Invalid) {
                self.error(e.pos, Some(label), "arguments is a map of the component's parameters: arguments: {'title': 'Alpine lodge'}");
            }
            return None;
        };
        let project = self.project;
        let params: Option<Vec<String>> = project.component(component).map(|c| c.root.inspector.component_parameters.iter().map(|v| v.name.clone()).collect());
        let mut out = Map::new();
        let mut ok = true;
        for (name, at, x) in entries {
            let Some(v) = self.json(x, Some(label)) else { ok = false; continue };
            if let Some(names) = params.as_ref().filter(|n| !n.contains(name)) {
                let hint = crate::ai::builder::closest(name, names).map(|n| format!("did you mean '{n}'? ")).unwrap_or_default();
                let cname = project.component(component).map(|c| c.name.clone()).unwrap_or_default();
                self.error(*at, Some(label), format!("arguments: {cname} has no parameter '{name}': {hint}its parameters are {}", if names.is_empty() { "none".to_string() } else { names.join(", ") }));
                ok = false;
                continue;
            }
            let ty = component_parameter(project, component, name).map(|p| serde_json::to_value(p.ty).expect("a type is JSON")).unwrap_or(json!("String"));
            let input = match v {
                Value::Null => continue,
                Value::Object(o) if o.contains_key("source") => json!({ "ty": ty.clone(), "value": "", "variable": o }),
                Value::Object(mut o) => {
                    o.entry("ty").or_insert(ty.clone());
                    o.entry("value").or_insert(json!(""));
                    Value::Object(o)
                }
                Value::String(text) => json!({ "ty": ty.clone(), "value": text, "variable": null }),
                other => json!({ "ty": ty.clone(), "value": other.to_string(), "variable": null }),
            };
            if reads::<crate::core::bindings::Input>(&input).is_err() {
                let path = format!("arguments['{name}']");
                let shape = if input.pointer("/variable/source").is_some() && input.get("ty") == Some(&ty) && input.get("value") == Some(&json!("")) { Shape::Binding } else { Shape::Input };
                if !self.explain(shape, x, label, &path) {
                    self.error(x.pos, Some(label), format!("{path}: a value as text, a binding or an input ({})", formats::input_example()));
                }
                ok = false;
                continue;
            }
            out.insert(name.clone(), input);
        }
        ok.then_some(Value::Object(out))
    }

    /// One widget's own arguments (its JSON without children) completed and read as the builder reads them; a
    /// problem is said at the argument it comes from. Whether it is fine.
    pub fn check(&mut self, kind: Kind, own: &Value, call: &Call, label: &str) -> bool {
        match read_widget(own) {
            Ok(unknown) if unknown.is_empty() => match call.args.iter().find(|a| node_field(Some(kind), &a.name) == Some("flows")) {
                Some(a) => self.check_calls(Shape::Flows, &a.value, label, &a.name),
                None => true,
            },
            Ok(unknown) => {
                for path in unknown {
                    self.unknown_field(kind, &path, call, label);
                }
                false
            }
            Err(whole) => {
                let before = self.errors.len();
                for a in call.args.iter().filter(|a| !["id", "children", "child", OPTIONS_ARG].contains(&a.name.as_str())) {
                    let Some(value) = self.json(&a.value, Some(label)) else { continue };
                    let mut single = json!({ "kind": call.name });
                    match node_field(Some(kind), &a.name) {
                        Some(field) => single[field] = value.clone(),
                        None => single["props"] = json!({ a.name.clone(): value.clone() }),
                    }
                    if let Err(e) = read_widget(&single) {
                        if arg_shape(kind, &a.name).is_some_and(|s| self.explain_value(s, &a.value, &value, label, &a.name)) {
                            continue;
                        }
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
    pub fn unknown_field(&mut self, kind: Kind, path: &str, call: &Call, label: &str) {
        let parts: Vec<&str> = path.split('.').collect();
        let (arg, rest) = match parts.as_slice() {
            ["props", arg, rest @ ..] => (arg.to_string(), rest),
            [field, rest @ ..] => (node_arg(Some(kind), field), rest),
            [] => return,
        };
        let arg = arg.as_str();
        if let Some(a) = call.args.iter().find(|a| a.name == arg) {
            if let Some(shape) = arg_shape(kind, arg) {
                if let Some(v) = expr_json(&a.value) {
                    if self.explain_value(shape, &a.value, &v, label, arg) {
                        return;
                    }
                }
            }
        }
        let pos = call.args.iter().find(|a| a.name == arg).map_or(call.pos, |a| a.pos);
        let template = crate::core::storage::template_value(kind);
        if rest.is_empty() {
            let mut known = crate::widget::agent_names(kind);
            known.extend(["id", "children", "child"].map(String::from));
            if kind == Kind::ComponentRef { known.push("arguments".into()); }
            known.extend(NODE_FIELDS.iter().map(|f| node_arg(Some(kind), f)));
            known.extend(template["props"].as_object().into_iter().flatten().map(|(k, _)| k.clone()));
            let hint = crate::ai::builder::closest(arg, &known).map(|k| format!("; did you mean {k}?")).unwrap_or_else(|| format!(" ({} takes {}…; see get_schema)", call.name, known.iter().take(6).cloned().collect::<Vec<_>>().join(", ")));
            self.error(pos, Some(label), format!("unknown argument {arg}{hint}"));
        } else {
            // The object the field was in, in a new widget of the kind: its fields are the ones to suggest.
            let (field, within) = rest.split_last().expect("rest isn't empty");
            let base = if parts.first() == Some(&"props") { &template["props"] } else { &template };
            let first = if parts.first() == Some(&"props") { parts[1] } else { parts[0] };
            let at = std::iter::once(&first).chain(within).try_fold(base, |at, k| at.get(*k));
            let known: Vec<String> = at.and_then(|x| x.as_object()).map(|o| o.keys().cloned().collect()).unwrap_or_default();
            let hint = crate::ai::builder::closest(field, &known).map(|k| format!("; did you mean '{k}'?")).unwrap_or_default();
            self.error(pos, Some(label), format!("{arg}: the field '{}' doesn't exist{hint}", rest.join(".")));
        }
    }
}

/// A value of the text as JSON, without saying anything (the reader has said what is wrong already); None when it
/// holds something that isn't a value.
pub fn expr_json(e: &Expr) -> Option<Value> {
    Some(match &e.kind {
        ExprKind::Str(s) => Value::String(s.clone()),
        ExprKind::Num(n) => Value::Number(serde_json::from_str::<serde_json::Number>(n).ok()?),
        ExprKind::Bool(b) => Value::Bool(*b),
        ExprKind::Null => Value::Null,
        ExprKind::List(items) => Value::Array(items.iter().map(expr_json).collect::<Option<Vec<_>>>()?),
        ExprKind::Map(entries) => {
            let mut v = Value::Object(entries.iter().map(|(k, _, x)| Some((k.clone(), expr_json(x)?))).collect::<Option<Map<_, _>>>()?);
            if v.as_object().is_some_and(|o| o.len() == 1 && o.contains_key("Hex")) {
                crate::widget::normalize_hex_colors(&mut v);
            }
            v
        }
        ExprKind::Call(_) | ExprKind::Invalid | ExprKind::Name(_) | ExprKind::Member(..) | ExprKind::Closure(_) | ExprKind::Computed(_) => return None,
    })
}

// ---------------------------------------------------------------- what an agent writes that reads the same

/// The actions without fields (`'NavigateBack'`), which an agent may write as a map: `{'NavigateBack': {}}`.
pub fn plain_actions() -> Vec<String> {
    formats::action_examples().iter().filter(|(a, _)| matches!(serde_json::to_value(a), Ok(Value::String(_)))).map(|(a, _)| formats::action_variant(a)).collect()
}

/// A list of actions as the agent may write it, in the files' form: `{'ToggleDarkMode': {}}` (or `: null`) is
/// `'ToggleDarkMode'`, in nested lists too (Conditional, Loop, Parallel, TryCatch).
pub fn normalize_actions(list: &mut Value) {
    let plain = plain_actions();
    fn walk(list: &mut Value, plain: &[String]) {
        for a in list.as_array_mut().into_iter().flatten() {
            let Some(o) = a.as_object_mut() else { continue };
            if o.len() == 1 {
                let (k, x) = o.iter().next().map(|(k, x)| (k.clone(), x.clone())).expect("one entry");
                if plain.contains(&k) && (x.is_null() || x.as_object().is_some_and(|m| m.is_empty())) {
                    *a = Value::String(k);
                    continue;
                }
            }
            for inner in o.values_mut().filter_map(|x| x.as_object_mut()) {
                for key in ["then", "otherwise", "body", "catch"] {
                    if let Some(l) = inner.get_mut(key) { walk(l, plain); }
                }
                for e in inner.get_mut("else_ifs").and_then(|x| x.as_array_mut()).into_iter().flatten() {
                    if let Some(l) = e.get_mut("actions") { walk(l, plain); }
                }
                for b in inner.get_mut("branches").and_then(|x| x.as_array_mut()).into_iter().flatten() {
                    walk(b, plain);
                }
            }
        }
    }
    walk(list, &plain);
}

/// A widget's flows as the agent may write them (`normalize_actions` in each).
pub fn normalize_flows(flows: &mut Value) {
    for f in flows.as_array_mut().into_iter().flatten() {
        if let Some(l) = f.get_mut("actions") { normalize_actions(l); }
    }
}

/// Variables as the agent may write them: what a new variable has (`is_list` false, `default` '', `persisted`
/// false…) when left out.
pub fn complete_variables(list: &mut Value) {
    let template = serde_json::to_value(crate::core::model::Variable::new("", crate::core::model::VarType::String, "")).expect("a variable is JSON");
    for v in list.as_array_mut().into_iter().flatten().filter(|v| v.is_object()) {
        for (k, x) in template.as_object().into_iter().flatten().filter(|(k, _)| !["name", "ty"].contains(&k.as_str())) {
            if v.get(k).is_none() { v[k] = x.clone(); }
        }
    }
}

/// A binding to generated children's item left without `page` gets the id of the nearest widget above generating
/// children under that name (`task`, `taskIndex`, `task.title`); bindings that have one keep it.
// ---------------------------------------------------------------- animations

/// The argument holding a widget's animation options (`inspector.animation_options`, one per trigger), written by
/// trigger: `animationOptions: {'OnPageLoad': {'looping': true}}`.
pub const OPTIONS_ARG: &str = "animationOptions";

/// The triggers of animations, in the order of `inspector.animation_options`.
pub fn animation_triggers() -> Vec<String> {
    formats::variant_names::<crate::core::model::AnimTrigger>()
}

/// A new effect of an animation's effect and trigger (`inspector::new_animation`): what the files leave out.
pub fn animation_template(a: &Value) -> Option<Value> {
    let effect = serde_json::from_value(a.get("effect")?.clone()).ok()?;
    let trigger = serde_json::from_value(a.get("trigger")?.clone()).ok()?;
    serde_json::to_value(crate::editor::property::inspector::new_animation(effect, trigger)).ok()
}

/// An effect's value as the files write it, when it is a plain one: a number (a Double's text, when the number reads
/// back as the same text) or the colour's text (`color`).
pub fn short_effect_value(key: &str, input: &Value) -> Option<Value> {
    if !input.get("variable").is_none_or(|v| v.is_null()) {
        return None;
    }
    let text = input.get("value")?.as_str()?;
    match (key, input.get("ty")?.as_str()?) {
        ("color", "Color") => Some(Value::String(text.into())),
        (k, "Double") if k != "color" => {
            let n: serde_json::Number = serde_json::from_str(text).ok()?;
            (n.to_string() == text).then_some(Value::Number(n))
        }
        _ => None,
    }
}

/// A widget's animations as the files write them: each without what a new effect of its kind has, its plain values
/// as numbers or colours (`long_animations` reads them back).
pub fn short_animations(list: &mut Value) {
    for a in list.as_array_mut().into_iter().flatten() {
        let Some(template) = animation_template(a) else { continue };
        let Some(o) = a.as_object_mut() else { continue };
        for k in ["delay_ms", "duration_ms"] {
            if o.get(k) == template.get(k) {
                o.remove(k);
            }
        }
        let mut empty = false;
        if let Some(s) = o.get_mut("settings").and_then(|s| s.as_object_mut()) {
            s.retain(|k, x| template["settings"].get(k) != Some(x));
            for (k, x) in s.get_mut("values").and_then(|v| v.as_object_mut()).into_iter().flatten() {
                if let Some(short) = short_effect_value(k, x) {
                    *x = short;
                }
            }
            empty = s.is_empty();
        }
        if empty {
            o.remove("settings");
        }
    }
}

/// Animations as the files write them (`short_animations`) or as an agent does, completed: a field left out is a new
/// effect's, an effect's value given as a number is a Double, as a string its colour (`color`) or its text. A whole
/// form is left as it is.
pub fn long_animations(list: &mut Value) {
    for a in list.as_array_mut().into_iter().flatten() {
        let Some(template) = animation_template(a) else { continue };
        let Some(o) = a.as_object_mut() else { continue };
        for k in ["delay_ms", "duration_ms"] {
            if !o.contains_key(k) {
                o.insert(k.into(), template[k].clone());
            }
        }
        let Some(s) = o.entry("settings").or_insert_with(|| json!({})).as_object_mut() else { continue };
        for (k, x) in template["settings"].as_object().into_iter().flatten() {
            if !s.contains_key(k) {
                s.insert(k.clone(), x.clone());
            }
        }
        for (k, x) in s.get_mut("values").and_then(|v| v.as_object_mut()).into_iter().flatten() {
            let ty = if k == "color" { "Color" } else { "Double" };
            match x {
                Value::Number(n) => *x = json!({ "ty": "Double", "value": n.to_string(), "variable": null }),
                Value::String(text) => *x = json!({ "ty": ty, "value": text.clone(), "variable": null }),
                _ => {}
            }
        }
    }
}

/// `inspector.animation_options` as the files write it: by trigger, each without what a new widget's has.
pub fn short_options(list: &Value) -> Value {
    let default = serde_json::to_value(crate::editor::property::inspector::AnimationOptions::default()).expect("options are JSON");
    let mut out = Map::new();
    for (trigger, o) in animation_triggers().into_iter().zip(list.as_array().into_iter().flatten()) {
        let Some(m) = o.as_object() else { continue };
        let changed: Map<String, Value> = m.iter().filter(|(k, x)| default.get(k.as_str()) != Some(*x)).map(|(k, x)| (k.clone(), x.clone())).collect();
        if !changed.is_empty() {
            out.insert(trigger, Value::Object(changed));
        }
    }
    Value::Object(out)
}

/// `animationOptions` read back as `inspector.animation_options`; or what is wrong with it.
pub fn long_options(v: &Value) -> Result<Value, String> {
    let default = serde_json::to_value(crate::editor::property::inspector::AnimationOptions::default()).expect("options are JSON");
    let fields: Vec<String> = default.as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
    let triggers = animation_triggers();
    let written = format!("it is written {OPTIONS_ARG}: {{'OnPageLoad': {{'looping': true}}}} (get_formats('animations'))");
    let Some(map) = v.as_object() else { return Err(format!("{OPTIONS_ARG} is a map from a trigger to its options: {written}")) };
    let mut out: Vec<Value> = triggers.iter().map(|_| default.clone()).collect();
    for (trigger, options) in map {
        let Some(i) = triggers.iter().position(|t| t == trigger) else {
            let hint = crate::ai::builder::closest(trigger, &triggers).map(|t| format!("did you mean '{t}'? ")).unwrap_or_default();
            return Err(format!("{OPTIONS_ARG}: '{trigger}' isn't a trigger of animations: {hint}they are {}", quoted(&triggers)));
        };
        let Some(options) = options.as_object() else { return Err(format!("{OPTIONS_ARG}['{trigger}'] is a map of options ({}): {written}", fields.join(", "))) };
        for (k, x) in options {
            if !fields.contains(k) {
                let hint = crate::ai::builder::closest(k, &fields).map(|f| format!("did you mean '{f}'? ")).unwrap_or_default();
                return Err(format!("{OPTIONS_ARG}['{trigger}']: '{k}' isn't an option: {hint}the options are {}", fields.join(", ")));
            }
            if !x.is_boolean() {
                return Err(format!("{OPTIONS_ARG}['{trigger}']['{k}'] can't be {}: expected true or false", short(&inline(x))));
            }
            out[i][k.as_str()] = x.clone();
        }
    }
    Ok(Value::Array(out))
}

pub fn quoted(names: &[String]) -> String {
    names.iter().map(|n| format!("'{n}'")).collect::<Vec<_>>().join(", ")
}

/// A widget's own value in its flows (`flutter::SELF_REF`, from `onChanged: (value) => … = value`): its id.
pub fn link_self_refs(root: &mut Node) {
    root.walk_mut(&mut |n| {
        if n.flows.is_empty() {
            return;
        }
        let Ok(text) = serde_json::to_string(&n.flows) else { return };
        if !text.contains(flutter::SELF_REF) {
            return;
        }
        let own = format!("{{{{{}{}}}}}", crate::editor::data::variable_sources::WIDGET_REF, n.id);
        if let Ok(flows) = serde_json::from_str(&text.replace(flutter::SELF_REF, &own)) {
            n.flows = flows;
        }
    });
}

/// The widgets' values the actions of `root` (and a page's `on_load`) read, `{{widget:…}}` in a value and `widget:…` as
/// a condition's left side: a widget named there (`{{widget:emailField}}`, the agent may not know a new widget's id)
/// becomes its id. A name that isn't a widget of `root` with a value is an error, said where the text has it; an id
/// that isn't one is a warning (it reads an empty value). Ok: the warnings.
pub fn link_widget_refs(root: &mut Node, on_load: Option<&mut Vec<crate::core::model::Action>>, text: &str) -> Result<Vec<String>, Vec<DslError>> {
    use crate::editor::data::variable_sources::{value_type, WIDGET_REF};
    let mut widgets: Vec<(u64, Kind, String)> = vec![];
    root.walk(&mut |n| widgets.push((n.id, n.kind, n.name.clone())));
    let valued: Vec<String> = widgets.iter().filter(|w| value_type(w.1).is_some()).map(|w| if w.2.is_empty() { format!("{:?} #{}", w.1, w.0) } else { format!("{} ({:?} #{})", w.2, w.1, w.0) }).collect();
    let listed = || if valued.is_empty() { "none here has one".to_string() } else { format!("those with one here: {}", valued.join(", ")) };
    let (mut errors, mut warnings) = (vec![], vec![]);
    // Where `widget:<what>` first is in the text.
    let place = |what: &str| -> Pos {
        let needle = format!("{WIDGET_REF}{what}");
        text.lines().enumerate().find_map(|(i, l)| l.find(&needle).map(|c| Pos { line: i + 1, column: l[..c].chars().count() + 1 })).unwrap_or(Pos { line: 1, column: 1 })
    };
    let mut resolve = |what: &str, owner: &str| -> Option<String> {
        if let Ok(id) = what.parse::<u64>() {
            match widgets.iter().find(|w| w.0 == id) {
                None => warnings.push(format!("{}: {owner}: {WIDGET_REF}{id}: no widget #{id} on this page or component: it reads an empty value", place(what))),
                Some(w) if value_type(w.1).is_none() => warnings.push(format!("{}: {owner}: {WIDGET_REF}{id}: a {:?} has no value to read ({})", place(what), w.1, listed())),
                Some(_) => {}
            }
            return None;
        }
        match widgets.iter().find(|w| w.2 == what) {
            Some(w) if value_type(w.1).is_some() => Some(w.0.to_string()),
            Some(w) => {
                errors.push(DslError::at(place(what), Some(owner), format!("{WIDGET_REF}{what}: a {:?} has no value to read ({})", w.1, listed())));
                None
            }
            None => {
                errors.push(DslError::at(place(what), Some(owner), format!("{WIDGET_REF}{what}: no widget named {what} on this page or component (name one with name: '{what}', or write its id; {})", listed())));
                None
            }
        }
    };
    // Every string of the actions: `{{widget:x}}` inside, or a condition's `left: 'widget:x'`.
    fn rewrite(v: &mut Value, key: &str, resolve: &mut dyn FnMut(&str) -> Option<String>) {
        match v {
            Value::String(s) => {
                if key == "left" {
                    if let Some(what) = crate::editor::data::variable_sources::widget_ref(s) {
                        if let Some(id) = resolve(what) { *s = format!("{}{id}", crate::editor::data::variable_sources::WIDGET_REF); }
                    }
                }
                let open = format!("{{{{{}", crate::editor::data::variable_sources::WIDGET_REF);
                let mut out = String::new();
                let mut rest = s.as_str();
                while let Some(i) = rest.find(&open) {
                    let after = &rest[i + open.len()..];
                    let Some(j) = after.find("}}") else { break };
                    let what = after[..j].trim();
                    out.push_str(&rest[..i + open.len()]);
                    out.push_str(&resolve(what).unwrap_or_else(|| after[..j].to_string()));
                    out.push_str("}}");
                    rest = &after[j + 2..];
                }
                out.push_str(rest);
                *s = out;
            }
            Value::Array(a) => a.iter_mut().for_each(|x| rewrite(x, key, resolve)),
            Value::Object(o) => o.iter_mut().for_each(|(k, x)| rewrite(x, k, resolve)),
            _ => {}
        }
    }
    let mut fix = |actions: &mut Vec<crate::core::model::Action>, owner: &str| {
        if !serde_json::to_string(actions).unwrap_or_default().contains(WIDGET_REF) {
            return;
        }
        let Ok(mut v) = serde_json::to_value(&*actions) else { return };
        rewrite(&mut v, "", &mut |what| resolve(what, owner));
        if let Ok(back) = serde_json::from_value(v) { *actions = back; }
    };
    if let Some(list) = on_load {
        fix(list, "Page");
    }
    root.walk_mut(&mut |n| {
        let owner = format!("{:?} #{}", n.kind, n.id);
        for flow in &mut n.flows {
            fix(&mut flow.actions, &owner);
        }
    });
    match errors.is_empty() {
        true => Ok(warnings),
        false => Err(sorted(errors)),
    }
}

pub fn link_dynamic_items(node: &mut Value, generating: &mut Vec<(String, u64)>) {
    let own = node.pointer("/inspector/dynamic/variable").and_then(|v| v.as_str()).filter(|v| !v.is_empty()).map(str::to_string);
    let id = node.get("id").and_then(|i| i.as_u64()).unwrap_or(0);
    let pushed = own.map(|v| generating.push((v, id))).is_some();
    let owner = |name: &str, generating: &[(String, u64)]| {
        let base = name.split('.').next().unwrap_or(name);
        generating.iter().rev().find(|(v, _)| base == v || base == format!("{v}Index")).map(|(_, id)| *id)
    };
    if let Some(bindings) = node.pointer_mut("/props/bindings").and_then(|b| b.as_object_mut()) {
        for b in bindings.values_mut() {
            if b.get("source").and_then(|s| s.as_str()) == Some("DynamicItem") && b.get("page").is_none_or(|p| p.is_null()) {
                if let Some(id) = b.get("name").and_then(|n| n.as_str()).and_then(|n| owner(n, generating)) {
                    b["page"] = json!(id);
                }
            }
        }
    }
    for c in node.get_mut("children").and_then(|c| c.as_array_mut()).into_iter().flatten() {
        link_dynamic_items(c, generating);
    }
    if pushed { generating.pop(); }
}

// ---------------------------------------------------------------- saying where a field of the format goes wrong

/// The parts of the format a value may be: what an argument (flows, inspector, bindings, a page's on_load…) is
/// checked as, part by part, to say where it goes wrong and how it is written (`Reader::explain`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shape { Flows, Flow, Trigger, Actions, Action, ElseIfs, Branches, Condition, Bindings, Binding, Inputs, Input, Inspector, Dynamic, Variables, Variable, Animations, Animation }

/// Whether `v` reads as `T`: serde's message, or the first field that doesn't exist.
pub fn reads<T: serde::de::DeserializeOwned>(v: &Value) -> Result<(), String> {
    let mut unknown = vec![];
    serde_ignored::deserialize::<_, _, T>(v.clone(), |p| unknown.push(p.to_string())).map_err(|e: serde_json::Error| e.to_string())?;
    match unknown.first() {
        Some(u) => Err(format!("unknown field `{}`", u.rsplit('.').next().unwrap_or(u))),
        None => Ok(()),
    }
}

impl Shape {
    pub fn reads(self, v: &Value) -> Result<(), String> {
        use crate::core::bindings::{Binding, Input};
        use crate::core::model::{Action, ActionFlow, Condition, ElseIf, Trigger, Variable};
        use std::collections::BTreeMap;
        match self {
            Shape::Flows => reads::<Vec<ActionFlow>>(v),
            Shape::Flow => reads::<ActionFlow>(v),
            Shape::Trigger => reads::<Trigger>(v),
            Shape::Actions => reads::<Vec<Action>>(v),
            Shape::Action => reads::<Action>(v),
            Shape::ElseIfs => reads::<Vec<ElseIf>>(v),
            Shape::Branches => reads::<Vec<Vec<Action>>>(v),
            Shape::Condition => reads::<Condition>(v),
            Shape::Bindings => reads::<BTreeMap<String, Binding>>(v),
            Shape::Binding => reads::<Binding>(v),
            Shape::Inputs => reads::<BTreeMap<String, Input>>(v),
            Shape::Input => reads::<Input>(v),
            Shape::Inspector => reads::<crate::editor::property::inspector::Inspector>(v),
            Shape::Dynamic => reads::<crate::editor::property::inspector::DynamicChildren>(v),
            Shape::Variables => reads::<Vec<Variable>>(v),
            Shape::Variable => reads::<Variable>(v),
            Shape::Animations => reads::<Vec<crate::core::model::Animation>>(v),
            Shape::Animation => reads::<crate::core::model::Animation>(v),
        }
    }

    /// How a value of the shape is written, and the get_formats topic saying more.
    pub fn written(self) -> (String, &'static str) {
        match self {
            Shape::Flows | Shape::Flow => ("{'trigger': 'OnTap', 'actions': [ … ]}".into(), "actions"),
            Shape::Trigger | Shape::Actions | Shape::Action | Shape::Branches => (String::new(), "actions"),
            Shape::ElseIfs => ("{'condition': …, 'actions': [ … ]}".into(), "actions"),
            Shape::Condition => (formats::dart_of(&crate::core::model::Condition { left: "count".into(), op: crate::core::model::CondOp::Greater, right: "0".into(), ..Default::default() }), "actions"),
            Shape::Bindings | Shape::Binding => (formats::binding_example(), "bindings"),
            Shape::Inputs | Shape::Input => (formats::input_example(), "bindings"),
            Shape::Inspector => (String::new(), "dynamic"),
            Shape::Dynamic => (formats::dynamic_example(), "dynamic"),
            Shape::Variables | Shape::Variable => (formats::variable_example(), "variables"),
            Shape::Animations | Shape::Animation => (formats::animation_example(), "animations"),
        }
    }
}

/// A serde message in the files' words: `missing field `millis`` → `millis is missing`, backquotes as quotes.
pub fn plain_error(e: &str) -> String {
    let e = e.split(" at line ").next().unwrap_or(e);
    if let Some(field) = e.strip_prefix("missing field `").and_then(|f| f.strip_suffix('`')) {
        return format!("{field} is missing");
    }
    if let Some(field) = e.strip_prefix("unknown field `").and_then(|f| f.split('`').next()) {
        return format!("'{field}' isn't one of its fields");
    }
    e.replace("invalid type: map, expected unit", "takes no fields").replace('`', "'")
}

/// The JSON key of an action written `{'Kind': …}` or `'Kind'`.
pub fn action_key(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        Value::Object(o) if o.len() == 1 => o.keys().next().cloned(),
        _ => None,
    }
}

/// Why an action doesn't read, with how it is written.
pub fn action_problem(v: &Value, error: &str) -> String {
    let variants = formats::variant_names::<crate::core::model::Action>();
    let Some(key) = action_key(v) else {
        return format!("an action is a map with one key, its kind ({}), or the name of one without fields ('NavigateBack'); see get_formats('actions')", formats::action_example("NavigateTo").unwrap_or_default());
    };
    if !variants.contains(&key) {
        let hint = crate::ai::builder::closest(&key, &variants).map(|k| format!("did you mean {k}? ")).unwrap_or_default();
        let kinds: Vec<String> = crate::action::CATALOG.iter().map(|d| d.id.to_string()).collect();
        let catalogue = crate::ai::builder::closest(&key, &kinds).map(|k| format!(" (the catalogue's {k} is {{'Do': {{'kind': '{k}', 'params': {{…}}}}}})")).unwrap_or_default();
        return format!("unknown action '{key}': {hint}the actions are {}, or any action of the catalogue as {{'Do': {{'kind': …, 'params': {{…}}}}}}{catalogue}; see get_formats('actions')", variants.join(", "));
    }
    let example = formats::action_example(&key).unwrap_or_default();
    if key == "Do" {
        let kind = v.pointer("/Do/kind").and_then(|k| k.as_str());
        match kind {
            Some(k) if crate::action::def(k).is_none() && !crate::editor::data::custom_classes::is_class_action(k) => {
                let kinds: Vec<String> = crate::action::CATALOG.iter().map(|d| d.id.to_string()).collect();
                let hint = crate::ai::builder::closest(k, &kinds).map(|x| format!("; did you mean '{x}'?")).unwrap_or_default();
                return format!("Do: unknown action kind '{k}'{hint} (every kind and its params: get_formats('actions'))");
            }
            _ => {}
        }
        if let Some((name, x)) = v.pointer("/Do/params").and_then(|p| p.as_object()).and_then(|p| p.iter().find(|(_, x)| !x.is_string())) {
            // A map or a list isn't a value to write as text (T7 bench: a binding map stringified as JSON was taken
            // for the right form): say what a param can read instead.
            if x.is_object() || x.is_array() {
                return format!("Do: params are all text, {name} can't be {}: a param holds a value ('300', 'true', 'Hello') or reads a variable as '{{{{name}}}}' (app or page state, a constant, an earlier action's result, the trigger's inputs); a binding ({{'source': …}}) can't be a param", short(&inline(x)));
            }
            return format!("Do: params are all text: write '{name}': '{}', not {}", x.as_str().map(str::to_string).unwrap_or_else(|| x.to_string()), short(&inline(x)));
        }
    }
    let fields = formats::action_fields(&key);
    let fields = if fields.is_empty() { String::new() } else { format!(" (its fields: {})", fields.join(", ")) };
    let text = if error.contains("expected a string") { " (a value is text: '42', 'Hello', or '{{name}}' for a variable)" } else { "" };
    format!("{key}: {}{text}{fields}; it is written {example}", plain_error(error))
}

/// A value of a shape as the reader completes it before reading it (`normalize_actions`, `complete_variables`).
pub fn completed(shape: Shape, v: &Value) -> Value {
    let mut v = v.clone();
    match shape {
        Shape::Flows => normalize_flows(&mut v),
        Shape::Flow => {
            if let Some(l) = v.get_mut("actions") { normalize_actions(l); }
        }
        Shape::Actions => normalize_actions(&mut v),
        Shape::Branches => v.as_array_mut().into_iter().flatten().for_each(normalize_actions),
        Shape::Action => {
            let mut list = Value::Array(vec![v]);
            normalize_actions(&mut list);
            v = list[0].take();
        }
        Shape::Variables => complete_variables(&mut v),
        Shape::Variable => {
            let mut list = Value::Array(vec![v]);
            complete_variables(&mut list);
            v = list[0].take();
        }
        Shape::Animations => long_animations(&mut v),
        Shape::Animation => {
            let mut list = Value::Array(vec![v]);
            long_animations(&mut list);
            v = list[0].take();
        }
        _ => {}
    }
    v
}

/// What is wrong with a catalogue call that reads (`{'Do': …}`): an unknown kind, a param its kind doesn't have (it
/// would be dropped without a word). Params kept by older projects (`position` of Scroll To) and those named after
/// arguments (`arg:…`) are its own.
pub fn call_problem(v: &Value, project: &Project) -> Option<String> {
    let call = v.get("Do")?;
    let kind = call.get("kind")?.as_str()?;
    if crate::editor::data::custom_classes::is_class_action(kind) {
        return None;
    }
    // A custom action's or function's arguments are its `arg:<parameter>` params; its catalogue param `arguments`
    // isn't read by anything (always empty in saved projects): a value there would be dropped without a word.
    if matches!(kind, "custom_action" | "custom_function") {
        let params = call.get("params").and_then(|p| p.as_object());
        let category = if kind == "custom_action" { "Actions" } else { "Functions" };
        let file = params.and_then(|p| p.get("name")).and_then(|n| n.as_str()).and_then(|n| crate::editor::code::custom::find(project, category, n));
        let names: Vec<String> = file.map(|f| f.parameters.iter().map(|p| p.name.clone()).collect()).unwrap_or_default();
        let example = names.first().map(|n| format!("'arg:{n}': '{{{{name}}}}'")).unwrap_or_else(|| "'arg:<parameter>': '…'".into());
        if params.and_then(|p| p.get("arguments")).and_then(|a| a.as_str()).is_some_and(|a| !a.trim().is_empty()) {
            return Some(format!("Do: {kind}'s arguments are params named after its parameters, one each: {example} (its parameters: {}); 'arguments' isn't read", if names.is_empty() { "none".into() } else { names.join(", ") }));
        }
        if let (Some(file), Some(params)) = (file, params) {
            if let Some(wrong) = params.keys().filter_map(|k| k.strip_prefix("arg:")).find(|k| !names.iter().any(|n| n == k)) {
                let hint = crate::ai::builder::closest(wrong, &names).map(|x| format!("did you mean 'arg:{x}'? ")).unwrap_or_default();
                return Some(format!("Do: {} has no parameter '{wrong}': {hint}its parameters are {}", file.name, if names.is_empty() { "none".into() } else { names.join(", ") }));
            }
        }
    }
    // A cloud function's, edge function's, Postgres function's or API call's arguments are its `arg:<parameter>` params
    // (crate::action::online): one naming no parameter of what it calls would be dropped without a word.
    if let Some(params) = call.get("params").and_then(|p| p.as_object()) {
        let strings: std::collections::BTreeMap<String, String> = params.iter().filter_map(|(k, v)| v.as_str().map(|v| (k.clone(), v.to_string()))).collect();
        if let Some((name, list)) = crate::action::online::arg_parameters(kind, &strings, project) {
            let names: Vec<String> = list.iter().map(|p| p.name.clone()).collect();
            if let Some(wrong) = params.keys().filter_map(|k| k.strip_prefix("arg:")).find(|k| !names.iter().any(|n| n == k)) {
                let hint = crate::ai::builder::closest(wrong, &names).map(|x| format!("did you mean 'arg:{x}'? ")).unwrap_or_default();
                return Some(format!("Do: {name} has no parameter '{wrong}': {hint}its parameters are {}", if names.is_empty() { "none".into() } else { names.join(", ") }));
            }
        }
    }
    let kinds: Vec<String> = crate::action::CATALOG.iter().map(|d| d.id.to_string()).collect();
    let Some(d) = crate::action::def(kind) else {
        let hint = crate::ai::builder::closest(kind, &kinds).map(|x| format!("; did you mean '{x}'?")).unwrap_or_default();
        return Some(format!("Do: unknown action kind '{kind}'{hint} (every kind and its params: get_formats('actions'))"));
    };
    // The settings an action keeps besides its catalogue params: the index of the list operations, an event's parameters
    // (`param:<key>`), the page of a FlutterFlow library an import's Navigate To named (crate::import::flutterflow::action).
    let own = |k: &str| d.params.iter().any(|p| p.key == k) || k.starts_with("arg:") || matches!((kind, k), ("update_app_state" | "update_page_state" | "update_component_state", "index") | ("scroll_to", "position") | ("navigate_to", "library_page")
        | ("update_app_state" | "update_page_state" | "update_component_state", "more"))
        || (kind == "firebase_analytics" && k.starts_with("param:"))
        || (kind == "api_call" && crate::action::online::API_CALL_EXTRA.contains(&k));
    let names: Vec<String> = d.params.iter().map(|p| p.key.to_string()).collect();
    let wrong = call.get("params")?.as_object()?.keys().find(|k| !own(k))?;
    let hint = crate::ai::builder::closest(wrong, &names).map(|x| format!("did you mean '{x}'? ")).unwrap_or_default();
    Some(format!("Do: {kind} has no param '{wrong}': {hint}its params are {}", if names.is_empty() { "none".to_string() } else { names.join(", ") }))
}

/// A list's or a map's parts with the shape each is checked as, and the path said for it.
pub fn parts<'e>(shape: Shape, e: &'e Expr, path: &str) -> Vec<(Shape, &'e Expr, String)> {
    let entry = |key: &str| match &e.kind {
        ExprKind::Map(entries) => entries.iter().find(|(k, _, _)| k == key).map(|(_, _, x)| x),
        _ => None,
    };
    let items = |s: Shape| match &e.kind {
        ExprKind::List(items) => items.iter().enumerate().map(|(i, x)| (s, x, format!("{path}[{i}]"))).collect(),
        _ => vec![],
    };
    let values = |s: Shape| match &e.kind {
        ExprKind::Map(entries) => entries.iter().map(|(k, _, x)| (s, x, format!("{path}['{k}']"))).collect(),
        _ => vec![],
    };
    let fields = |list: &[(&str, Shape)]| list.iter().filter_map(|(k, s)| entry(k).map(|x| (*s, x, format!("{path}.{k}")))).collect::<Vec<_>>();
    match shape {
        Shape::Flows => items(Shape::Flow),
        Shape::Flow => fields(&[("trigger", Shape::Trigger), ("actions", Shape::Actions)]),
        Shape::Actions => items(Shape::Action),
        Shape::Branches => items(Shape::Actions),
        Shape::Action => match &e.kind {
            // An action is {'Kind': {…}}: its nested lists, by the kind's fields.
            ExprKind::Map(entries) if entries.len() == 1 => {
                let (key, _, inner) = &entries[0];
                let nested = [("condition", Shape::Condition), ("then", Shape::Actions), ("otherwise", Shape::Actions), ("body", Shape::Actions),
                    ("catch", Shape::Actions), ("else_ifs", Shape::ElseIfs), ("branches", Shape::Branches)];
                match &inner.kind {
                    ExprKind::Map(m) => nested.into_iter().filter_map(|(k, s)| m.iter().find(|(x, _, _)| x == k).map(|(_, _, x)| (s, x, format!("{path}.{key}.{k}")))).collect(),
                    _ => vec![],
                }
            }
            _ => vec![],
        },
        Shape::ElseIfs => match &e.kind {
            ExprKind::List(items) => items.iter().enumerate().flat_map(|(i, x)| {
                let p = format!("{path}[{i}]");
                match &x.kind {
                    ExprKind::Map(m) => m.iter().filter_map(|(k, _, v)| match k.as_str() {
                        "condition" => Some((Shape::Condition, v, format!("{p}.condition"))),
                        "actions" => Some((Shape::Actions, v, format!("{p}.actions"))),
                        _ => None,
                    }).collect::<Vec<_>>(),
                    _ => vec![],
                }
            }).collect(),
            _ => vec![],
        },
        Shape::Condition => match entry("extra") {
            Some(x) => match &x.kind {
                ExprKind::List(items) => items.iter().enumerate().map(|(i, c)| (Shape::Condition, c, format!("{path}.extra[{i}]"))).collect(),
                _ => vec![],
            },
            None => vec![],
        },
        Shape::Bindings => values(Shape::Binding),
        Shape::Binding => fields(&[("args", Shape::Inputs)]),
        Shape::Inputs => values(Shape::Input),
        Shape::Input => match entry("variable") {
            Some(x) if !matches!(x.kind, ExprKind::Null) => vec![(Shape::Binding, x, format!("{path}.variable"))],
            _ => vec![],
        },
        Shape::Inspector => fields(&[("dynamic", Shape::Dynamic), ("component_arguments", Shape::Inputs),
            ("component_parameters", Shape::Variables), ("component_state", Shape::Variables)]),
        Shape::Dynamic => fields(&[("value", Shape::Binding)]),
        Shape::Variables => items(Shape::Variable),
        Shape::Variable => fields(&[("action_args", Shape::Variables)]),
        Shape::Animations => items(Shape::Animation),
        Shape::Trigger | Shape::Animation => vec![],
    }
}

/// The shape a widget's argument is checked as, when it is one of the format's own.
pub fn arg_shape(kind: Kind, name: &str) -> Option<Shape> {
    match node_field(Some(kind), name) {
        Some("flows") => Some(Shape::Flows),
        Some("inspector") => Some(Shape::Inspector),
        Some("animations") => Some(Shape::Animations),
        Some(_) => None,
        None if name == "bindings" => Some(Shape::Bindings),
        None => None,
    }
}

/// A widget's JSON (no children) completed and read: the fields that don't exist, or why it can't be read.
pub fn read_widget(own: &Value) -> Result<Vec<String>, String> {
    let mut v = own.clone();
    v["children"] = json!([]);
    if let Some(a) = v.get_mut("animations") {
        long_animations(a);
    }
    // The bindings' keys were checked where they are (`Reader::check_bindings`: refused, or an old one kept).
    let kind = v.get("kind").and_then(|k| serde_json::from_value::<Kind>(k.clone()).ok());
    if let (Some(kind), Some(bindings)) = (kind, v.pointer_mut("/props/bindings").and_then(|b| b.as_object_mut())) {
        bindings.retain(|key, _| crate::widget::has_binding(kind, key));
    }
    crate::ai::builder::fix_node(&mut v, &mut HashSet::new())?;
    let mut unknown = vec![];
    let _: Node = serde_ignored::deserialize(v, |p| unknown.push(p.to_string())).map_err(|e: serde_json::Error| e.to_string())?;
    Ok(unknown)
}

/// A long value cut for a message.
pub fn short(s: &str) -> String {
    match s.chars().count() > 60 {
        true => s.chars().take(57).collect::<String>() + "…",
        false => s.to_string(),
    }
}

/// Why a value doesn't fit an argument, with what it takes.
pub fn wrong_value(kind: Kind, name: &str, value: &Value, error: &str) -> String {
    let error = error.strip_prefix(&format!("{kind:?}: ")).unwrap_or(error);
    let shown = short(&inline(value));
    let Some(prop) = crate::widget::spec(kind).and_then(|s| s.props.iter().find(|p| p.name == name)) else {
        return format!("{name} can't be {shown}: {error}");
    };
    if !error.contains("can't be") {
        return error.replace(&format!("\"{name}\""), name);
    }
    use crate::widget::PropType;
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
pub fn unknown_kind(name: &str, kinds: &[String]) -> String {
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
    match (setting, crate::ai::builder::closest(name, kinds)) {
        (Some(s), _) => format!("{name} isn't a widget of the builder: {s}"),
        (None, Some(k)) => format!("unknown widget {name}; did you mean {k}?"),
        (None, None) => format!("unknown widget {name} (the widgets are the kinds get_schema describes: Column, Row, Container, Text, Button…)"),
    }
}
#[cfg(test)]
pub mod corpus_tests;
