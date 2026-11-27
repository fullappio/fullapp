//! The app state's values a build reads (lot 4b, PLAN_CODE_PROPRE.md phases 4 and 6c).
//!
//! The generator writes the app state as the export says it (crate::export::codegen::state_access): `appState.count` in an
//! action flow, `AppState.instance.count` where there is no `BuildContext`. In a page's or component's build each value
//! it shows is selected at the top of the build method that shows it: `final count = context.select<AppState,
//! int>((s) => s.count);`, read as `count` below; the widget is rebuilt when one of them changes, not on the whole
//! state. Two things are only known once the page's file is finished: the build methods (lot 4i cuts a big build in
//! private widgets and `_buildX` methods, crate::export::codegen::widget_rules) and the names the file already says (a page
//! state, a parameter, a closure's `value`: the local is then `appValue`). So the generator marks each value a build
//! reads (`/*@state count*/`, a comment, as it marks each widget for the cuts with `/*@node <id>*/`), and the page's
//! assembly declares and names them (`select_in_builds`). A mark outside every build method (a field's initial value)
//! is `AppState.instance.count`.
//!
//! The custom code written with FlutterFlow's `FFAppState()` (`AppState()` once renamed) says `AppState.instance`
//! (`custom_code_instance`, from `standard::custom_code`).

use super::standard::{parts, Part};
use super::state_access::{BUILD_MARK_END, BUILD_MARK_START, ORDER_MARK_START, STATE_LOCAL};
use super::*;
use std::collections::{BTreeMap, HashMap, HashSet};

fn ident_char(c: u8) -> bool { c.is_ascii_alphanumeric() || c == b'_' || c == b'$' }

/// The custom code's `AppState()` (FlutterFlow's `FFAppState()`, already renamed): `AppState.instance`; strings' text
/// and comments are kept.
pub(crate) fn custom_code_instance(names: &Names, src: &str) -> String {
    let call = format!("{}()", names.app_state);
    if !src.contains(&call) { return src.to_string(); }
    let mut out = String::with_capacity(src.len());
    for (range, part) in parts(src) {
        let text = &src[range.clone()];
        if !matches!(part, Part::Code | Part::Interpolation) { out.push_str(text); continue; }
        let mut at = 0;
        while let Some(found) = text[at..].find(&call) {
            let i = at + found;
            let start = range.start + i;
            let b = src.as_bytes();
            out.push_str(&text[at..i]);
            if start > 0 && (ident_char(b[start - 1]) || b[start - 1] == b'.') {
                out.push_str(&call);
            } else {
                out.push_str(&format!("{}.instance", names.app_state));
            }
            at = i + call.len();
        }
        out.push_str(&text[at..]);
    }
    out
}

/// What a comment of the code marks: a value read by a build (`/*@state count*/` → `count`), or the order in which some
/// code names the values it reads (`/*@order a b*/`, crate::export::codegen::state_access::read_order).
enum Mark<'a> {
    Value(&'a str),
    Order(Vec<&'a str>),
}

fn marked(comment: &str) -> Option<Mark<'_>> {
    if let Some(names) = comment.strip_prefix(ORDER_MARK_START) {
        return Some(Mark::Order(names.strip_suffix(BUILD_MARK_END)?.split(' ').collect()));
    }
    Some(Mark::Value(comment.strip_prefix(BUILD_MARK_START)?.strip_suffix(BUILD_MARK_END)?))
}

/// `src` with each mark of a value read (in a comment of its code) replaced by what `with` says of it (`order`
/// first sees the values an order mark names, which goes): the value's name, and whether the mark is alone in an
/// interpolation that may lose its braces (`${count}` → `$count`, when what follows can't continue the name:
/// `unnecessary_brace_in_string_interps`).
fn replace_marks(src: &str, mut with: impl FnMut(&str) -> String) -> String {
    if !src.contains(BUILD_MARK_START) { return src.to_string(); }
    let mut out = String::with_capacity(src.len());
    let mut skip_brace = false;
    for (range, part) in parts(src) {
        let text = &src[range.clone()];
        if skip_brace {
            skip_brace = false;
            // The `}` of the interpolation starts the string's text that follows.
            if let Some(rest) = text.strip_prefix('}') { out.push_str(rest); continue; }
        }
        let name = match (part == Part::Comment).then(|| marked(text)).flatten() {
            Some(Mark::Value(name)) => name,
            Some(Mark::Order(names)) => {
                for name in names { with(name); }
                continue;
            }
            None => { out.push_str(text); continue; }
        };
        let local = with(name);
        let b = src.as_bytes();
        // `${` just before, `}` just after, and no letter after the `}`.
        let braces = out.ends_with("${") && b.get(range.end) == Some(&b'}') && !b.get(range.end + 1).is_some_and(|&c| ident_char(c));
        if braces {
            out.truncate(out.len() - 2);
            out.push('$');
            out.push_str(&local);
            skip_brace = true;
        } else {
            out.push_str(&local);
        }
    }
    out
}

/// The identifiers `src`'s code says on their own (not after a `.`), interpolations included (`'$name'`): the names a
/// build's locals mustn't take.
fn bare_identifiers(src: &str) -> HashSet<String> {
    let mut out = HashSet::new();
    for (range, part) in parts(src) {
        if !matches!(part, Part::Code | Part::Interpolation) { continue; }
        let b = src.as_bytes();
        let mut i = range.start;
        while i < range.end {
            // The name of a `$name` interpolation starts its part, after the `$`.
            let starts = i == 0 || (i == range.start && part == Part::Interpolation) || !(ident_char(b[i - 1]) || b[i - 1] == b'.');
            if (b[i].is_ascii_alphabetic() || b[i] == b'_') && starts {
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
    static HEAD: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"(?m)^  Widget (build|_build\w+)\(BuildContext context\) \{\n").unwrap());
    HEAD.find_iter(src).filter_map(|m| build_body(src, m.end())).collect()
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

/// A page's or component's file with the values its builds read selected (see the top of this file): each build
/// method selects the values it reads at its top, in the order it first reads them (`types`: crate::export::codegen::
/// state_access::state_types), and reads its locals; a value read outside the build methods is
/// `AppState.instance.x`.
pub(crate) fn select_in_builds(names: &Names, types: &HashMap<String, String>, src: &str) -> String {
    if !src.contains(BUILD_MARK_START) { return src.to_string(); }
    let mut taken = bare_identifiers(src);
    // The types the selections write (`context.select<AppState, int>`): a local `int` would hide the type.
    for ty in types.values() {
        taken.extend(ty.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '$')).filter(|w| !w.is_empty()).map(String::from));
    }
    let mut out = src.to_string();
    // From the last build to the first: the ranges before stay where they are.
    for body in build_bodies(src).into_iter().rev() {
        out = select_in_body(names, types, &taken, &out, body);
    }
    replace_marks(&out, |name| format!("{}.instance.{name}", names.app_state))
}

/// `select_in_builds` for the build whose body is `body`.
fn select_in_body(names: &Names, types: &HashMap<String, String>, taken: &HashSet<String>, src: &str, body: std::ops::Range<usize>) -> String {
    if !src[body.clone()].contains(BUILD_MARK_START) { return src.to_string(); }
    // The value each read names, in the order of their first read, and the local that holds it: its name, or when
    // the file says it already `appName`, or `appName2`… while that one is taken too (by the file, or by the local of
    // another value: `node` and `appNode` read by one build).
    let mut locals: BTreeMap<String, String> = BTreeMap::new();
    let mut order: Vec<String> = vec![];
    let mut chosen: HashSet<String> = HashSet::new();
    let inner = replace_marks(&src[body.clone()], |name| {
        locals.entry(name.to_string()).or_insert_with(|| {
            order.push(name.to_string());
            let free = |local: &str| !taken.contains(local) && !chosen.contains(local) && !DART_RESERVED.contains(&local) && local != "context" && local != STATE_LOCAL;
            let mut local = name.to_string();
            if !free(&local) { local = format!("app{}", pascal(name)); }
            let base = local.clone();
            let mut n = 2;
            while !free(&local) {
                local = format!("{base}{n}");
                n += 1;
            }
            chosen.insert(local.clone());
            local
        }).clone()
    });
    let mut selects = String::new();
    for name in &order {
        let local = &locals[name];
        match types.get(name) {
            // A list, a map or JSON is selected in a record: Provider compares what `select` returns item by item
            // (DeepCollectionEquality) on every change of the state, so a long list was walked through at each
            // change; a record compares it as the same object. The actions write a new list (`.toList()..add(…)`).
            Some(ty) if is_collection(ty) => selects.push_str(&format!("    final {local} = context.select<{s}, ({ty},)>((s) => (s.{name},)).$1;\n", s = names.app_state)),
            Some(ty) => selects.push_str(&format!("    final {local} = context.select<{s}, {ty}>((s) => s.{name});\n", s = names.app_state)),
            None => selects.push_str(&format!("    final {local} = context.select(({s} s) => s.{name});\n", s = names.app_state)),
        }
    }
    if !selects.is_empty() { selects.push('\n'); }
    format!("{}{selects}{inner}{}", &src[..body.start], &src[body.end..])
}

/// A Dart type Provider's `select` would compare item by item: a list, a map, a set, or JSON (`dynamic`).
fn is_collection(ty: &str) -> bool {
    let ty = ty.trim_end_matches('?');
    ["List<", "Map<", "Set<", "Iterable<"].iter().any(|p| ty.starts_with(p)) || ty == "dynamic"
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

/// A file that reads the state through its `BuildContext` imports Provider (a step of `standard::finish`, over the
/// export's files: what a file imports).
pub(crate) fn finish(names: &Names, files: &mut [CodeFile]) {
    let provider = "import 'package:provider/provider.dart';\n";
    let reads = [format!("context.read<{}>()", names.app_state), format!("context.select<{}", names.app_state), format!("context.select(({}", names.app_state)];
    for file in files.iter_mut().filter(|f| f.path.ends_with(".dart")) {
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
    fn a_build_selects_each_value_it_reads() {
        let n = &Names::STANDARD;
        let types: HashMap<String, String> = [("count".into(), "int".into()), ("tags".into(), "List<String>".into()), ("value".into(), "String".into())].into();
        let src = "class _S extends State<S> {\n  int other = /*@state count*/;\n  @override\n  Widget build(BuildContext context) {\n    return Column(children: [\n      Text('${/*@state count*/} items'),\n      Text('${/*@state count*/}x'),\n      if (/*@state tags*/.isEmpty) Text(/*@state value*/),\n      TextField(onChanged: (value) { context.read<AppState>().count = 2; }),\n    ]);\n  }\n}\n";
        let out = select_in_builds(n, &types, src);
        assert_eq!(out, "class _S extends State<S> {\n  int other = AppState.instance.count;\n  @override\n  Widget build(BuildContext context) {\n    final count = context.select<AppState, int>((s) => s.count);\n    final tags = context.select<AppState, (List<String>,)>((s) => (s.tags,)).$1;\n    final appValue = context.select<AppState, String>((s) => s.value);\n\n    return Column(children: [\n      Text('$count items'),\n      Text('${count}x'),\n      if (tags.isEmpty) Text(appValue),\n      TextField(onChanged: (value) { context.read<AppState>().count = 2; }),\n    ]);\n  }\n}\n");
    }

    /// A local never takes a name the file says (in an interpolation too), the type of a selection, or the name of
    /// another value's local: state values `node` and `appNode` read by one build gave two `final appNode`, which
    /// didn't compile. Here `appNode` is `node`'s, `appAppNode` the file's: the value `appNode` is `appAppNode2`.
    #[test]
    fn a_build_local_takes_a_free_name() {
        let n = &Names::STANDARD;
        let types: HashMap<String, String> = [("node", "String"), ("appNode", "String"), ("int", "int"), ("label", "String")].map(|(a, b)| (a.to_string(), b.to_string())).into();
        let src = "class _S extends State<S> {\n  String get title => '$label $appAppNode';\n  @override\n  Widget build(BuildContext context) {\n    for (final node in _nodes) {}\n    return Text('${/*@state node*/}-${/*@state appNode*/}-${/*@state int*/}-${/*@state label*/}');\n  }\n}\n";
        let out = select_in_builds(n, &types, src);
        assert!(out.contains("    final appNode = context.select<AppState, String>((s) => s.node);\n    final appAppNode2 = context.select<AppState, String>((s) => s.appNode);\n    final appInt = context.select<AppState, int>((s) => s.int);\n    final appLabel = context.select<AppState, String>((s) => s.label);\n"), "{out}");
        assert!(out.contains("return Text('$appNode-$appAppNode2-$appInt-$appLabel');"), "{out}");
    }

    #[test]
    fn the_custom_code_reads_the_one_instance() {
        let n = &Names::STANDARD;
        assert_eq!(custom_code_instance(n, "final s = AppState(); // AppState()\nprint('AppState() ${AppState().name}');\nFFAppState();\n"),
            "final s = AppState.instance; // AppState()\nprint('AppState() ${AppState.instance.name}');\nFFAppState();\n");
    }
}
