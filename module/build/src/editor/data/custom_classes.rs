//! Custom classes read from the project's Dart code, and the "Custom Class Actions"
//! (CustomInterfaceMethodCallActionClass, hierarchyItemsInternal 0x244c680): Call Method, Set Field,
//! Call Static Method and Set Static Field. Code from createCustomInterfaceMethodCallCode 0x1143bb8,
//! the argument closure 0x1144c18 and getCustomInterfaceImportPath 0x25ad58; errors from
//! getCustomInterfaceMethodCallErrors 0x11b802c; editor from
//! CustomInterfaceMethodCallPropertyWidgetState.build 0x204f5d8.
use crate::core::model::{Action, ActionCall, Project};
use crate::editor::data::sources::SourceFile;
use eframe::egui::{self, RichText, Ui};

/// The four action ids, in the original's menu order.
pub const KINDS: [&str; 4] = ["class_call_method", "class_set_field", "class_call_static_method", "class_set_static_field"];

pub fn is_class_action(kind: &str) -> bool {
    KINDS.contains(&kind)
}
fn is_static(kind: &str) -> bool {
    kind.contains("static")
}
fn is_method(kind: &str) -> bool {
    kind.contains("call")
}

#[derive(Clone, Debug, PartialEq)]
pub struct Arg {
    pub name: String,
    pub ty: String,
    /// `{name: value}` parameters are passed as `name: value,`.
    pub named: bool,
    /// Positional parameters outside `[...]`, and named ones marked `required`.
    pub required: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Member {
    pub name: String,
    pub is_static: bool,
    pub method: bool,
    /// Fields that are not final or const, and setters.
    pub settable: bool,
    pub returns: String,
    pub args: Vec<Arg>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DartClass {
    pub name: String,
    pub is_enum: bool,
    /// `import '/custom_code/<path>';` (getCustomInterfaceImportPath 0x25ad58).
    pub import: String,
    pub members: Vec<Member>,
}

/// Every public class and enum declared in the project's Dart custom code.
pub fn classes(project: &Project) -> Vec<DartClass> {
    classes_in(&project.custom_code)
}

pub fn classes_in(sources: &[SourceFile]) -> Vec<DartClass> {
    let mut out = vec![];
    for file in sources.iter().filter(|f| !crate::editor::data::sources::is_server(f)) {
        let path = crate::editor::data::sources::source_path(file);
        let import = format!("import '{}';", path.strip_prefix("lib").unwrap_or(&path));
        for mut class in parse(&file.source) {
            class.import = import.clone();
            out.push(class);
        }
    }
    out
}

/// Comments removed and string contents emptied, so braces and quotes inside them don't count.
fn clean(source: &str) -> String {
    let chars: Vec<char> = source.chars().collect();
    let mut out = String::with_capacity(source.len());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        if c == '/' && next == Some('/') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
        } else if c == '/' && next == Some('*') {
            i += 2;
            while i + 1 < chars.len() && !(chars[i] == '*' && chars[i + 1] == '/') {
                i += 1;
            }
            i += 2;
        } else if c == '\'' || c == '"' {
            out.push(c);
            i += 1;
            while i < chars.len() && chars[i] != c {
                if chars[i] == '\\' {
                    i += 1;
                }
                i += 1;
            }
            out.push(c);
            i += 1;
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

fn ident_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '$'
}

/// The index of the bracket closing the one at `open`.
fn closing(chars: &[char], open: usize) -> Option<usize> {
    let mut depth = 0i32;
    for (i, c) in chars.iter().enumerate().skip(open) {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

pub fn parse(source: &str) -> Vec<DartClass> {
    let text = clean(source);
    let chars: Vec<char> = text.chars().collect();
    let mut found = vec![];
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '{' {
            i = closing(&chars, i).unwrap_or(chars.len()) + 1;
            continue;
        }
        if ident_char(chars[i]) && (i == 0 || !ident_char(chars[i - 1])) {
            let start = i;
            while i < chars.len() && ident_char(chars[i]) {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            if word == "class" || word == "enum" {
                let rest: String = chars[i..].iter().collect();
                let name: String = rest.trim_start().chars().take_while(|c| ident_char(*c)).collect();
                let Some(open) = chars[i..].iter().position(|c| *c == '{').map(|p| p + i) else { break };
                let close = closing(&chars, open).unwrap_or(chars.len() - 1);
                let body: String = chars[open + 1..close].iter().collect();
                if !name.is_empty() && !name.starts_with('_') {
                    found.push(DartClass { members: members(&name, &body, word == "enum"), name, is_enum: word == "enum", import: String::new() });
                }
                i = close + 1;
            }
            continue;
        }
        i += 1;
    }
    found
}

/// The class body's declarations: each ends with `;` or with a `{...}` body.
fn declarations(body: &str) -> Vec<String> {
    let chars: Vec<char> = body.chars().collect();
    let mut out: Vec<String> = vec![];
    let mut start = 0;
    let mut i = 0;
    // An `=` outside brackets: a `{` after it is an initializer, not a body.
    let mut assign = false;
    while i < chars.len() {
        match chars[i] {
            '(' | '[' => i = closing(&chars, i).unwrap_or(chars.len() - 1) + 1,
            '=' => {
                if chars.get(i + 1) != Some(&'>') && chars.get(i + 1) != Some(&'=') && i > 0 && !matches!(chars[i - 1], '=' | '!' | '<' | '>') {
                    assign = true;
                }
                i += 1;
            }
            '{' => {
                let end = closing(&chars, i).unwrap_or(chars.len() - 1);
                if assign {
                    i = end + 1;
                } else {
                    out.push(chars[start..=end].iter().collect());
                    i = end + 1;
                    start = i;
                }
            }
            ';' => {
                out.push(chars[start..=i].iter().collect());
                i += 1;
                start = i;
                assign = false;
            }
            _ => i += 1,
        }
    }
    out.into_iter().map(|d| d.trim().to_string()).filter(|d| !d.is_empty()).collect()
}

fn split_top(text: &str, sep: char) -> Vec<String> {
    let mut out = vec![];
    let mut depth = 0i32;
    let mut part = String::new();
    for c in text.chars() {
        match c {
            '(' | '[' | '{' | '<' => depth += 1,
            ')' | ']' | '}' | '>' => depth -= 1,
            _ => {}
        }
        if c == sep && depth == 0 {
            out.push(std::mem::take(&mut part));
        } else {
            part.push(c);
        }
    }
    out.push(part);
    out
}

const MODIFIERS: &[&str] = &["static", "external", "final", "const", "late", "abstract", "covariant", "required", "var"];

/// `(type, name)` of a declaration head such as `static Future<int> load`.
fn type_and_name(head: &str) -> (String, String) {
    let head = head.trim_end();
    let name: String = head.chars().rev().take_while(|c| ident_char(*c)).collect::<Vec<_>>().into_iter().rev().collect();
    let before = head[..head.len() - name.len()].trim();
    let ty = before.split_whitespace().filter(|w| !MODIFIERS.contains(w)).collect::<Vec<_>>().join(" ");
    (if ty.is_empty() { "dynamic".into() } else { ty }, name)
}

fn args(params: &str) -> Vec<Arg> {
    let mut out = vec![];
    let mut push = |text: &str, named: bool, optional: bool| {
        for item in split_top(text, ',') {
            let item = split_top(&item, '=').into_iter().next().unwrap_or_default();
            let item = item.trim();
            if item.is_empty() {
                continue;
            }
            let required = item.split_whitespace().any(|w| w == "required");
            let (ty, name) = type_and_name(item);
            out.push(Arg { name, ty, named, required: if named { required } else { !optional } });
        }
    };
    let positional_end = params.find(['{', '[']).unwrap_or(params.len());
    push(&params[..positional_end], false, false);
    let rest = &params[positional_end..];
    if let Some(inner) = rest.strip_prefix('{') {
        push(inner.trim_end().trim_end_matches(',').trim_end().trim_end_matches('}'), true, true);
    } else if let Some(inner) = rest.strip_prefix('[') {
        push(inner.trim_end().trim_end_matches(',').trim_end().trim_end_matches(']'), false, true);
    }
    out
}

fn members(class: &str, body: &str, is_enum: bool) -> Vec<Member> {
    let mut out: Vec<Member> = vec![];
    let mut decls = declarations(body);
    // An enum's values come first, up to the first `;`.
    if is_enum && body.contains(';') && !decls.is_empty() {
        decls.remove(0);
    } else if is_enum {
        decls.clear();
    }
    for decl in decls {
        // Annotations such as @override are skipped.
        let decl = decl.split_whitespace().filter(|w| !w.starts_with('@')).collect::<Vec<_>>().join(" ");
        let is_static = decl.split_whitespace().next() == Some("static");
        let first = |c: char| decl.find(c).unwrap_or(usize::MAX);
        let eq = decl.find('=').filter(|i| decl[*i..].chars().nth(1) != Some('>')).unwrap_or(usize::MAX);
        let paren = first('(');
        if decl.starts_with("factory ") || decl.starts_with("const ") || decl.contains(" operator ") {
            continue;
        }
        if paren < eq && paren < first('{') {
            let head = &decl[..paren];
            let (ty, name) = type_and_name(head);
            let words: Vec<&str> = head.split_whitespace().collect();
            // Constructors: `Counter(`, `Counter.named(`.
            if name == class || head.trim_end().ends_with(&format!("{class}.{name}")) || name.starts_with('_') || name.is_empty() {
                continue;
            }
            let close = closing(&decl.chars().collect::<Vec<_>>(), decl[..paren].chars().count()).unwrap_or(decl.chars().count());
            let inner: String = decl.chars().skip(decl[..paren].chars().count() + 1).take(close.saturating_sub(decl[..paren].chars().count() + 1)).collect();
            if words.iter().rev().nth(1) == Some(&"set") {
                let ty = args(&inner).first().map(|a| a.ty.clone()).unwrap_or_else(|| "dynamic".into());
                match out.iter_mut().find(|m| m.name == name && !m.method) {
                    Some(m) => m.settable = true,
                    None => out.push(Member { name, is_static, method: false, settable: true, returns: ty, args: vec![] }),
                }
                continue;
            }
            out.push(Member { name, is_static, method: true, settable: false, returns: ty, args: args(&inner) });
        } else {
            let head = &decl[..eq.min(first(';')).min(first('{')).min(decl.find("=>").unwrap_or(usize::MAX)).min(decl.len())];
            let words: Vec<&str> = head.split_whitespace().collect();
            let getter = words.iter().rev().nth(1) == Some(&"get");
            let settable = !getter && !words.iter().any(|w| matches!(*w, "final" | "const"));
            let parts = if getter { vec![head.to_string()] } else { split_top(head, ',') };
            let (ty, _) = type_and_name(&parts[0]);
            let ty = ty.trim_end_matches(" get").to_string();
            for part in parts {
                let (_, name) = type_and_name(&part);
                if name.is_empty() || name.starts_with('_') {
                    continue;
                }
                match out.iter_mut().find(|m| m.name == name && !m.method) {
                    Some(m) => m.settable |= settable,
                    None => out.push(Member { name, is_static, method: false, settable, returns: ty.clone(), args: vec![] }),
                }
            }
        }
    }
    out
}

/// A Dart type as the custom-code parameter value_dart understands.
fn parameter(name: &str, ty: &str) -> crate::editor::code::custom::Parameter {
    let nullable = ty.ends_with('?');
    let ty = ty.trim_end_matches('?');
    let (list, inner) = match ty.strip_prefix("List<").and_then(|t| t.strip_suffix('>')) {
        Some(inner) => (true, inner),
        None => (false, ty),
    };
    crate::editor::code::custom::Parameter { name: name.into(), ty: inner.into(), is_list: list, nullable }
}

const KNOWN: &[&str] = &["String", "int", "double", "bool", "DateTime", "Color"];

/// A value's Dart code: bindings and the known types as for custom actions, other types verbatim.
fn value(value: &str, ty: &str, project: &Project) -> String {
    let p = parameter("value", ty);
    if KNOWN.contains(&p.ty.as_str()) || value.starts_with("{{") || p.is_list || (value.is_empty() && p.nullable) {
        crate::editor::code::custom::value_dart(value, &p, project)
    } else if value.trim().is_empty() {
        "null".into()
    } else {
        value.trim().into()
    }
}

fn is_future(ty: &str) -> bool {
    ty == "Future" || ty.starts_with("Future<") || ty.starts_with("FutureOr")
}

/// The chosen class and member, when both still exist.
pub fn resolve(c: &ActionCall, all: &[DartClass]) -> (Option<DartClass>, Option<Member>) {
    let class = all.iter().find(|k| k.name == c.get("class")).cloned();
    let member = class.as_ref().and_then(|k| {
        k.members
            .iter()
            .find(|m| m.name == c.get("member") && m.is_static == is_static(&c.kind) && (if is_method(&c.kind) { m.method } else { !m.method && m.settable }))
            .cloned()
    });
    (class, member)
}

/// Whether the call returns a value (outputParameter 0x121a080: methods that don't return void).
pub fn returns_value(c: &ActionCall, sources: &[SourceFile]) -> bool {
    is_method(&c.kind) && resolve(c, &classes_in(sources)).1.is_some_and(|m| !matches!(m.returns.as_str(), "void" | "Future<void>"))
}

/// createCustomInterfaceMethodCallCode 0x1143bb8: `[await ]<source>.<method>(<a>, <name>: <b>,);`
/// (each argument `value,` or `name: value,`, joined with spaces) or `<source>.<field> = <value>;`.
pub fn dart_lines(c: &ActionCall, project: &Project) -> Vec<String> {
    let all = classes(project);
    // A class or method the project's code doesn't have (its custom code left out of the template: SmartPickers'
    // MoneyPicker): its output is still declared, null, for the actions after it that read it.
    let missing = || if c.output.trim().is_empty() { vec![] } else { vec![format!("final dynamic {} = null;", crate::action::ident_public(&c.output))] };
    let (Some(class), Some(member)) = resolve(c, &all) else { return missing() };
    let source = if is_static(&c.kind) { class.name.clone() } else {
        let instance = c.get("instance").trim();
        if instance.is_empty() { return missing() }
        value(instance, &class.name, project)
    };
    if !member.method {
        return vec![format!("{source}.{} = {};", member.name, value(c.get("value"), &member.returns, project))];
    }
    let args = member
        .args
        .iter()
        .filter_map(|a| {
            let set = c.get(&format!("arg:{}", a.name));
            if set.trim().is_empty() && !a.required { return None }
            let code = value(set, &a.ty, project);
            Some(if a.named { format!("{}: {code},", a.name) } else { format!("{code},") })
        })
        .collect::<Vec<_>>()
        .join(" ");
    let call = format!("{}{source}.{}({args});", if is_future(&member.returns) { "await " } else { "" }, member.name);
    if !c.output.trim().is_empty() && !matches!(member.returns.as_str(), "void" | "Future<void>") {
        vec![format!("final {} = {call}", crate::action::ident_public(&c.output))]
    } else {
        vec![call]
    }
}

/// getCustomInterfaceMethodCallErrors 0x11b802c, in the original's order and words.
pub fn problems(c: &ActionCall, project: &Project) -> Vec<String> {
    let all = classes(project);
    let (class, member) = resolve(c, &all);
    let Some(class) = class.filter(|_| is_static(&c.kind) || !c.get("instance").trim().is_empty()) else {
        return vec!["Action refers to custom class/enum instance that does not exist.".into()];
    };
    let kind = if class.is_enum { "enum" } else { "class" };
    let Some(member) = member else { return vec![format!("Action refers to unknown custom {kind} method.")] };
    let mut v = vec![];
    for a in &member.args {
        let set = c.get(&format!("arg:{}", a.name));
        if set.trim().is_empty() && a.required {
            v.push(format!("Custom {kind} method argument \"{}\" is not specified.", a.name));
        }
    }
    let positional: Vec<&Arg> = member.args.iter().filter(|a| !a.named).collect();
    for (i, a) in positional.iter().enumerate() {
        let empty = |a: &Arg| c.get(&format!("arg:{}", a.name)).trim().is_empty();
        if !a.required && empty(a) && positional[i + 1..].iter().any(|b| !empty(b)) {
            v.push(format!("Optional positional argument \"{}\" cannot be omitted before a supplied positional argument.", a.name));
        }
    }
    for a in &member.args {
        let set = c.get(&format!("arg:{}", a.name));
        if !set.trim().is_empty() && !crate::editor::code::custom::value_errors(set, project).is_empty() {
            v.push(format!("Custom {kind} method argument \"{}\" is not set properly.", a.name));
        }
    }
    v
}

/// actionSummary 0x23c56a0: `<Class>.<member>`, or "Unknown method".
pub fn summary(c: &ActionCall, project: &Project) -> String {
    match resolve(c, &classes(project)) {
        (Some(class), Some(member)) => format!("{}.{}", class.name, member.name),
        _ => "Unknown method".into(),
    }
}

/// The class files a list of actions needs (requiredImports 0x112d8ec).
pub fn imports(project: &Project, lists: &[&[Action]]) -> Vec<String> {
    let all = classes(project);
    let mut out: Vec<String> = vec![];
    for list in lists {
        crate::action::walk(list, &mut |a| {
            if let Action::Do(c) = a {
                if is_class_action(&c.kind) {
                    if let (Some(class), Some(_)) = resolve(c, &all) {
                        if !out.contains(&class.import) { out.push(class.import); }
                    }
                }
            }
        });
    }
    out
}

/// The action's settings (CustomInterfaceMethodCallPropertyWidgetState.build 0x204f5d8): Call
/// Type, Source, Method Name or Field Name, then Set Arguments or Set Value.
pub fn editor_ui(ui: &mut Ui, c: &mut ActionCall, sources: &[SourceFile], vars: &[String]) {
    let all = classes_in(sources);
    let label = |ui: &mut Ui, text: &str| { ui.label(RichText::new(text).color(crate::studio::MUTED).size(12.5)); };
    label(ui, "Call Type");
    let choices: [(&str, &str); 2] = if is_static(&c.kind) {
        [("class_call_static_method", "Call Static Method"), ("class_set_static_field", "Set Static Field")]
    } else {
        [("class_call_method", "Call Method"), ("class_set_field", "Set Field")]
    };
    let current = choices.iter().find(|(id, _)| *id == c.kind).map(|(_, l)| *l).unwrap_or("Unset");
    egui::ComboBox::from_id_salt("class_call_type").selected_text(current).width(280.0).show_ui(ui, |ui| {
        for (id, text) in choices {
            if ui.selectable_label(c.kind == id, text).clicked() && c.kind != id {
                c.kind = id.into();
                c.params.remove("member");
            }
        }
    });
    label(ui, "Source");
    if !is_static(&c.kind) {
        ui.label(RichText::new("Custom Class/Enum Instance").color(crate::studio::MUTED).size(11.5));
        let instance = c.params.entry("instance".into()).or_default();
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(instance).desired_width(220.0).hint_text("Variable"));
            ui.menu_button("{x}", |ui| {
                for var in vars {
                    if ui.button(var).clicked() { *instance = format!("{{{{{var}}}}}"); ui.close(); }
                }
            });
        });
        ui.label(RichText::new("Custom Class/Enum").color(crate::studio::MUTED).size(11.5));
    }
    let class = c.params.entry("class".into()).or_default();
    let before = class.clone();
    egui::ComboBox::from_id_salt("class_source").selected_text(if class.is_empty() { "Unset" } else { class.as_str() }).width(280.0).show_ui(ui, |ui| {
        for k in &all {
            ui.selectable_value(class, k.name.clone(), &k.name);
        }
    });
    if *class != before { c.params.remove("member"); }
    let Some(chosen) = all.iter().find(|k| k.name == c.get("class")).cloned() else { return };
    // _getCustomInterfaceMethodOptions 0x205061c / _getCustomInterfaceFieldOptions 0x2050448 /
    // _getCustomInterfaceSetterOptions 0x2050278.
    let options: Vec<&Member> = chosen
        .members
        .iter()
        .filter(|m| m.is_static == is_static(&c.kind) && (if is_method(&c.kind) { m.method } else { !m.method && m.settable }))
        .collect();
    label(ui, if is_method(&c.kind) { "Method Name" } else { "Field Name" });
    let member = c.params.entry("member".into()).or_default();
    egui::ComboBox::from_id_salt("class_member").selected_text(if member.is_empty() { "Unset" } else { member.as_str() }).width(280.0).show_ui(ui, |ui| {
        for m in &options {
            ui.selectable_value(member, m.name.clone(), &m.name);
        }
    });
    let Some(m) = options.iter().find(|m| m.name == c.get("member")) else { return };
    let mut file = SourceFile { name: m.name.clone(), ..Default::default() };
    if m.method {
        if m.args.is_empty() { return }
        label(ui, "Set Arguments");
        ui.label(RichText::new("Pass in the value(s), either from a specific value or variable.").color(crate::studio::MUTED).size(11.5));
        file.parameters = m.args.iter().map(|a| parameter(&a.name, &a.ty)).collect();
        crate::editor::code::custom::arguments_ui(ui, &file, &mut c.params, "arg:", vars);
    } else {
        label(ui, "Set Value");
        file.parameters = vec![parameter("value", &m.returns)];
        crate::editor::code::custom::arguments_ui(ui, &file, &mut c.params, "", vars);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub const COUNTER: &str = "import 'package:flutter/material.dart';\n\n/// A counter { with braces in a comment }.\nclass Counter {\n  Counter(this.start);\n  Counter.zero() : start = 0;\n  final int start;\n  int total = 0;\n  static int created = 0;\n  static String label = '{not a brace}';\n  static const int limit = 9;\n  int _hidden = 1;\n  static Future<int> load(String key, {int retries = 1, required bool fresh}) async {\n    return retries;\n  }\n  static void reset([int to = 0, int step = 1]) {\n    created = to + step;\n  }\n  int add(int value) => total += value;\n  int get doubled => total * 2;\n  set doubled(int v) => total = v ~/ 2;\n}\n\nenum Mood { happy, sad;\n  String describe(bool loud) => loud ? name.toUpperCase() : name;\n}\n";

    #[test]
    fn classes_are_read_from_custom_code() {
        let classes = parse(COUNTER);
        assert_eq!(classes.len(), 2);
        let counter = &classes[0];
        assert_eq!(counter.name, "Counter");
        let names: Vec<_> = counter.members.iter().map(|m| (m.name.as_str(), m.is_static, m.method, m.settable)).collect();
        assert_eq!(names, vec![("start", false, false, false), ("total", false, false, true), ("created", true, false, true), ("label", true, false, true), ("limit", true, false, false), ("load", true, true, false), ("reset", true, true, false), ("add", false, true, false), ("doubled", false, false, true)]);
        let load = &counter.members[5];
        assert_eq!(load.returns, "Future<int>");
        assert_eq!(load.args, vec![
            Arg { name: "key".into(), ty: "String".into(), named: false, required: true },
            Arg { name: "retries".into(), ty: "int".into(), named: true, required: false },
            Arg { name: "fresh".into(), ty: "bool".into(), named: true, required: true },
        ]);
        assert!(counter.members[6].args.iter().all(|a| !a.required && !a.named));
        assert!(classes[1].is_enum && classes[1].members[0].name == "describe");
    }

    #[test]
    fn class_actions_export_like_the_original() {
        let mut project = Project::blank("Classes");
        let mut file = crate::editor::code::custom::new_file(&project, "Actions");
        file.name = "counterTools".into();
        crate::editor::code::custom::update_signature(&mut file);
        file.source.push_str(COUNTER);
        project.custom_code.push(file);
        let call = |kind: &str, member: &str, params: &[(&str, &str)]| {
            let mut c = ActionCall { kind: kind.into(), ..Default::default() };
            c.params.insert("class".into(), "Counter".into());
            c.params.insert("member".into(), member.into());
            for (k, v) in params { c.params.insert((*k).into(), (*v).into()); }
            c
        };
        // createCustomInterfaceMethodCallCode 0x1143bb8 and its argument closure 0x1144c18.
        let mut load = call("class_call_static_method", "load", &[("arg:key", "k"), ("arg:retries", "3"), ("arg:fresh", "true")]);
        assert_eq!(dart_lines(&load, &project), vec!["await Counter.load('k', retries: 3, fresh: true,);"]);
        load.output = "loaded".into();
        assert_eq!(dart_lines(&load, &project), vec!["final loaded = await Counter.load('k', retries: 3, fresh: true,);"]);
        assert_eq!(dart_lines(&call("class_set_static_field", "label", &[("value", "hello")]), &project), vec!["Counter.label = 'hello';"]);
        assert_eq!(dart_lines(&call("class_call_method", "add", &[("instance", "Counter(1)"), ("arg:value", "2")]), &project), vec!["Counter(1).add(2,);"]);
        assert_eq!(dart_lines(&call("class_set_field", "total", &[("instance", "Counter(1)"), ("value", "5")]), &project), vec!["Counter(1).total = 5;"]);
        // A final field can't be set; the static/instance split follows the action.
        assert!(dart_lines(&call("class_set_static_field", "limit", &[]), &project).is_empty());
        assert!(dart_lines(&call("class_call_static_method", "add", &[]), &project).is_empty());
        // getCustomInterfaceMethodCallErrors 0x11b802c.
        assert_eq!(problems(&call("class_call_static_method", "load", &[("arg:key", "k")]), &project), vec!["Custom class method argument \"fresh\" is not specified."]);
        assert_eq!(problems(&call("class_call_static_method", "reset", &[("arg:step", "2")]), &project), vec!["Optional positional argument \"to\" cannot be omitted before a supplied positional argument."]);
        assert_eq!(problems(&call("class_call_static_method", "nothing", &[]), &project), vec!["Action refers to unknown custom class method."]);
        let mut missing = call("class_call_method", "add", &[]);
        assert_eq!(problems(&missing, &project), vec!["Action refers to custom class/enum instance that does not exist."]);
        missing.params.insert("class".into(), "Mood".into());
        missing.params.insert("instance".into(), "Mood.happy".into());
        assert_eq!(problems(&missing, &project), vec!["Action refers to unknown custom enum method."]);
        assert!(problems(&call("class_call_static_method", "load", &[("arg:key", "k"), ("arg:fresh", "true")]), &project).is_empty());
        // actionSummary 0x23c56a0 and requiredImports 0x112d8ec.
        assert_eq!(summary(&load, &project), "Counter.load");
        project.pages[0].on_load = vec![Action::Do(load)];
        let source = crate::export::codegen::page_file(&project, &project.pages[0]).text;
        assert!(source.contains("import '/custom_code/actions/counter_tools.dart';"), "{source}");
        assert!(source.contains("final loaded = await Counter.load('k', retries: 3, fresh: true,);"), "{source}");
    }
}
