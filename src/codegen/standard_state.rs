//! The app state in the standard style (lot 4b, PLAN_CODE_PROPRE.md phase 4).
//!
//! The generator writes the app state as FlutterFlow's code does, `AppState().count` (the table's name, then `()`),
//! wherever it is read or written: the widgets' code (which the canvas also reads), the action flows, the bindings.
//! In the standard style it becomes Provider's usual code:
//!
//! - an action flow of a page, a component or an action block reads its `BuildContext` once, at its start, before any
//!   `await`: `final appState = context.read<AppState>();`, then `appState.count = appState.count + 1;`
//!   (`flow_reads_state_once`, called by `Gen::actions`);
//! - a page's or component's `build` selects each value it shows: `final count = context.select<AppState, int>((s) =>
//!   s.count);` at its top, `Text('$count')` below; it is rebuilt when one of them changes, not on the whole state
//!   (`select_in_builds`, a step of `standard::finish`). A write there (a widget's own callback) is
//!   `context.read<AppState>().count = …`;
//! - everywhere else (main.dart, field initialisers, the app's services, the custom code): `AppState.instance`, the one
//!   way to the state without a `BuildContext` (`instance_elsewhere`).

use super::standard::{parts, Part};
use super::*;
use std::collections::{BTreeMap, HashMap, HashSet};

/// The local an action flow keeps the state in.
const STATE_LOCAL: &str = "appState";

fn ident_char(c: u8) -> bool { c.is_ascii_alphanumeric() || c == b'_' || c == b'$' }

/// Each `AppState()` of `src`'s code (not in a string's text or a comment), with the text that replaces it.
fn replace_calls(names: &Names, src: &str, mut with: impl FnMut(&str, usize) -> String) -> String {
    let call = format!("{}()", names.app_state);
    if !src.contains(&call) { return src.to_string(); }
    let mut out = String::with_capacity(src.len());
    for (range, part) in parts(src) {
        let text = &src[range.clone()];
        if !matches!(part, Part::Code | Part::Interpolation) { out.push_str(text); continue; }
        let mut at = 0;
        while let Some(found) = text[at..].find(&call) {
            let i = at + found;
            let b = src.as_bytes();
            let start = range.start + i;
            out.push_str(&text[at..i]);
            if start > 0 && (ident_char(b[start - 1]) || b[start - 1] == b'.') {
                out.push_str(&call);
            } else {
                out.push_str(&with(src, start + call.len()));
            }
            at = i + call.len();
        }
        out.push_str(&text[at..]);
    }
    out
}

/// An action flow of a page, a component or an action block (`Gen::actions`, standard style): its `AppState()` read
/// once at its start, `final appState = context.read<AppState>();`, before any `await`.
pub(crate) fn flow_reads_state_once(names: &Names, flow: &str, ind: usize) -> String {
    let replaced = replace_calls(names, flow, |_, _| STATE_LOCAL.to_string());
    if replaced == flow { return replaced; }
    format!("{}final {STATE_LOCAL} = context.read<{}>();\n{replaced}", "  ".repeat(ind), names.app_state)
}

/// Every other `AppState()` of the export (outside the builds and the flows): `AppState.instance`.
fn instance_elsewhere(names: &Names, src: &str) -> String {
    replace_calls(names, src, |_, _| format!("{}.instance", names.app_state))
}

/// The custom code's `AppState()` (FlutterFlow's `FFAppState()`, already renamed): `AppState.instance`.
pub(crate) fn custom_code_instance(names: &Names, src: &str) -> String {
    instance_elsewhere(names, src)
}

/// The type of each getter of lib/app_state.dart (variables and constants): `count` → `int`.
fn getter_types(app_state: &str) -> HashMap<String, String> {
    let mut types = HashMap::new();
    for line in app_state.lines() {
        let Some(rest) = line.strip_prefix("  ") else { continue };
        if rest.starts_with(' ') || rest.starts_with("static") { continue; }
        if let Some((ty, after)) = rest.split_once(" get ") {
            if let Some((name, _)) = after.split_once(" => ") {
                if name.bytes().all(ident_char) { types.insert(name.to_string(), ty.to_string()); }
            }
        }
    }
    types
}

/// The identifiers `src`'s code says on their own (not after a `.`): the names a build's locals mustn't take.
fn bare_identifiers(src: &str) -> HashSet<String> {
    let mut out = HashSet::new();
    for (range, part) in parts(src) {
        if !matches!(part, Part::Code | Part::Interpolation) { continue; }
        let b = src.as_bytes();
        let mut i = range.start;
        while i < range.end {
            if (b[i].is_ascii_alphabetic() || b[i] == b'_') && (i == 0 || !(ident_char(b[i - 1]) || b[i - 1] == b'.')) {
                let mut j = i;
                while j < range.end && ident_char(b[j]) { j += 1; }
                out.insert(src[i..j].to_string());
                i = j;
            } else {
                i += 1;
            }
        }
    }
    out
}

/// Where the build methods of `src` are (`build`, and the `_buildX(context)` of a build cut in parts, lot 4i): from
/// the start of each body (after `{\n`) to its closing `}`.
fn build_bodies(src: &str) -> Vec<std::ops::Range<usize>> {
    let head = regex::Regex::new(r"(?m)^  Widget (build|_build\w+)\(BuildContext context\) \{\n").unwrap();
    head.find_iter(src).filter_map(|m| build_body(src, m.end())).collect()
}

/// The body of the build method whose body starts at `start`, to its closing `}`.
fn build_body(src: &str, start: usize) -> Option<std::ops::Range<usize>> {
    let mut depth = 1usize;
    for (range, part) in parts(src) {
        if part != Part::Code || range.end <= start { continue; }
        for (i, c) in src[range.clone()].char_indices() {
            let at = range.start + i;
            if at < start { continue; }
            match c {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 { return Some(start..at); }
                }
                _ => {}
            }
        }
    }
    None
}

/// Whether the code at `at` (after `AppState().name`) writes it: `=`, `+=`, `++`… (not `==` nor `=>`).
fn is_write(src: &str, at: usize) -> bool {
    let rest = src[at..].trim_start_matches([' ', '\t']);
    if rest.starts_with("++") || rest.starts_with("--") { return true; }
    for op in ["+=", "-=", "*=", "/=", "~/=", "%=", "??=", "|=", "&="] {
        if rest.starts_with(op) { return true; }
    }
    rest.starts_with('=') && !rest.starts_with("==") && !rest.starts_with("=>")
}

/// A page's or component's build in the standard style: each app state value it reads selected once at its top
/// (`final count = context.select<AppState, int>((s) => s.count);`, read as `count` below), each write through
/// `context.read<AppState>()`.
fn select_in_build(names: &Names, types: &HashMap<String, String>, src: &str) -> String {
    let taken = bare_identifiers(src);
    let mut out = src.to_string();
    // From the last build to the first: the ranges before stay where they are.
    for body in build_bodies(src).into_iter().rev() {
        out = select_in_body(names, types, &taken, &out, body);
    }
    out
}

/// `select_in_build` for the build whose body is `body`.
fn select_in_body(names: &Names, types: &HashMap<String, String>, taken: &HashSet<String>, src: &str, body: std::ops::Range<usize>) -> String {
    let call = format!("{}()", names.app_state);
    if !src[body.clone()].contains(&call) { return src.to_string(); }
    let read = format!("context.read<{}>()", names.app_state);
    // The value each read names, in the order of their first read, and the local that holds it.
    let mut locals: BTreeMap<String, String> = BTreeMap::new();
    let mut order: Vec<String> = vec![];
    let inner = replace_calls(names, &src[body.clone()], |text, after| {
        let rest = &text[after..];
        let Some(member) = rest.strip_prefix('.') else { return read.clone() };
        let len = member.bytes().take_while(|&c| ident_char(c)).count();
        let name = &member[..len];
        let called = member[len..].trim_start().starts_with('(');
        if name.is_empty() || called || is_write(text, after + 1 + len) { return read.clone(); }
        let local = locals.entry(name.to_string()).or_insert_with(|| {
            order.push(name.to_string());
            let mut local = name.to_string();
            if taken.contains(&local) || DART_RESERVED.contains(&local.as_str()) || local == "context" || local == STATE_LOCAL {
                local = format!("app{}", pascal(name));
            }
            local
        });
        // The `.name` that follows is dropped with it: the local is the value.
        format!("\u{0}{local}\u{0}{}", len + 1)
    });
    // Drop the `.name` after each local (marked `\0local\0<length>`).
    let mut cleaned = String::with_capacity(inner.len());
    let mut rest = inner.as_str();
    while let Some(i) = rest.find('\u{0}') {
        cleaned.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        let end = after.find('\u{0}').unwrap();
        let local = &after[..end];
        let digits = after[end + 1..].bytes().take_while(u8::is_ascii_digit).count();
        let skip: usize = after[end + 1..end + 1 + digits].parse().unwrap();
        rest = &after[end + 1 + digits + skip..];
        // `${count}` → `$count` (unnecessary_brace_in_string_interps), when no letter follows.
        if cleaned.ends_with("${") && rest.starts_with('}') && !rest[1..].bytes().next().is_some_and(ident_char) {
            cleaned.truncate(cleaned.len() - 2);
            cleaned.push('$');
            cleaned.push_str(local);
            rest = &rest[1..];
        } else {
            cleaned.push_str(local);
        }
    }
    cleaned.push_str(rest);
    let mut selects = String::new();
    for name in &order {
        let local = &locals[name];
        match types.get(name) {
            Some(ty) => selects.push_str(&format!("    final {local} = context.select<{s}, {ty}>((s) => s.{name});\n", s = names.app_state)),
            None => selects.push_str(&format!("    final {local} = context.select(({s} s) => s.{name});\n", s = names.app_state)),
        }
    }
    if !selects.is_empty() { selects.push('\n'); }
    format!("{}{selects}{cleaned}{}", &src[..body.start], &src[body.end..])
}

/// Dart's reserved words and the names a build's local mustn't hide.
const DART_RESERVED: &[&str] = &[
    "abstract", "as", "assert", "async", "await", "break", "case", "catch", "class", "const", "continue", "covariant",
    "default", "deferred", "do", "dynamic", "else", "enum", "export", "extends", "extension", "external", "factory",
    "false", "final", "finally", "for", "Function", "get", "hide", "if", "implements", "import", "in", "interface",
    "is", "late", "library", "mixin", "new", "null", "of", "on", "operator", "part", "required", "rethrow", "return",
    "sealed", "set", "show", "static", "super", "switch", "sync", "this", "throw", "true", "try", "type", "typedef",
    "var", "void", "when", "while", "with", "yield", "widget", "mounted", "setState", "safeSetState",
];

/// The standard style's app state over the export (a step of `standard::finish`): the pages' and components' builds
/// select what they read, every other `AppState()` is `AppState.instance`; a file that now reads the state through
/// its `BuildContext` imports Provider.
pub(crate) fn finish(names: &Names, files: &mut [CodeFile]) {
    let types = files.iter().find(|f| f.path == "lib/app_state.dart").map(|f| getter_types(&f.text)).unwrap_or_default();
    for file in files.iter_mut().filter(|f| f.path.ends_with(".dart")) {
        if file.path.starts_with("lib/pages/") || file.path.starts_with("lib/components/") {
            file.text = select_in_build(names, &types, &file.text);
        }
        file.text = instance_elsewhere(names, &file.text);
        let provider = "import 'package:provider/provider.dart';\n";
        let reads = [format!("context.read<{}>()", names.app_state), format!("context.select<{}", names.app_state), format!("context.select(({}", names.app_state)];
        if !file.text.contains(provider) && reads.iter().any(|r| file.text.contains(r.as_str())) {
            file.text = match file.text.find("import 'package:flutter/material.dart';\n") {
                Some(i) => format!("{}{provider}{}", &file.text[..i], &file.text[i..]),
                None => format!("{provider}{}", file.text),
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flow_reads_its_context_once_before_any_await() {
        let n = &Names::STANDARD;
        let flow = "    AppState().count = AppState().count + 1;\n    await Future.delayed(Duration.zero);\n    print('AppState() ${AppState().name}');\n";
        assert_eq!(flow_reads_state_once(n, flow, 2), "    final appState = context.read<AppState>();\n    appState.count = appState.count + 1;\n    await Future.delayed(Duration.zero);\n    print('AppState() ${appState.name}');\n");
        assert_eq!(flow_reads_state_once(n, "    print(1);\n", 2), "    print(1);\n");
    }

    #[test]
    fn a_build_selects_each_value_it_reads() {
        let n = &Names::STANDARD;
        let types = getter_types("class AppState extends ChangeNotifier {\n  int _count = 0;\n  int get count => _count;\n  set count(int value) {\n  }\n  List<String> get tags => _tags;\n  String get value => 'x';\n}\n");
        let src = "class _S extends State<S> {\n  int other = AppState().count;\n  @override\n  Widget build(BuildContext context) {\n    return Column(children: [\n      Text('${AppState().count} items'),\n      Text('${AppState().count}x'),\n      if (AppState().tags.isEmpty) Text(AppState().value),\n      TextField(onChanged: (value) { AppState().count = 2; AppState().update(() {}); }),\n    ]);\n  }\n}\n";
        let out = select_in_build(n, &types, src);
        assert_eq!(out, "class _S extends State<S> {\n  int other = AppState().count;\n  @override\n  Widget build(BuildContext context) {\n    final count = context.select<AppState, int>((s) => s.count);\n    final tags = context.select<AppState, List<String>>((s) => s.tags);\n    final appValue = context.select<AppState, String>((s) => s.value);\n\n    return Column(children: [\n      Text('$count items'),\n      Text('${count}x'),\n      if (tags.isEmpty) Text(appValue),\n      TextField(onChanged: (value) { context.read<AppState>().count = 2; context.read<AppState>().update(() {}); }),\n    ]);\n  }\n}\n");
        assert_eq!(instance_elsewhere(n, &out).lines().nth(1), Some("  int other = AppState.instance.count;"));
    }
}
