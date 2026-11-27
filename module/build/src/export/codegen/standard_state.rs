use super::standard::{parts, Part};
use super::state_access::{BUILD_MARK_END, BUILD_MARK_START, ORDER_MARK_START, STATE_LOCAL};
use super::*;
use std::collections::{BTreeMap, HashMap, HashSet};

fn ident_char(c: u8) -> bool { c.is_ascii_alphanumeric() || c == b'_' || c == b'$' }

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

fn replace_marks(src: &str, mut with: impl FnMut(&str) -> String) -> String {
    if !src.contains(BUILD_MARK_START) { return src.to_string(); }
    let mut out = String::with_capacity(src.len());
    let mut skip_brace = false;
    for (range, part) in parts(src) {
        let text = &src[range.clone()];
        if skip_brace {
            skip_brace = false;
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

fn bare_identifiers(src: &str) -> HashSet<String> {
    let mut out = HashSet::new();
    for (range, part) in parts(src) {
        if !matches!(part, Part::Code | Part::Interpolation) { continue; }
        let b = src.as_bytes();
        let mut i = range.start;
        while i < range.end {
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

fn build_bodies(src: &str) -> Vec<std::ops::Range<usize>> {
    static HEAD: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"(?m)^  Widget (build|_build\w+)\(BuildContext context\) \{\n").unwrap());
    HEAD.find_iter(src).filter_map(|m| build_body(src, m.end())).collect()
}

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

pub(crate) fn select_in_builds(names: &Names, types: &HashMap<String, String>, src: &str) -> String {
    if !src.contains(BUILD_MARK_START) { return src.to_string(); }
    let mut taken = bare_identifiers(src);
    for ty in types.values() {
        taken.extend(ty.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '$')).filter(|w| !w.is_empty()).map(String::from));
    }
    let mut out = src.to_string();
    for body in build_bodies(src).into_iter().rev() {
        out = select_in_body(names, types, &taken, &out, body);
    }
    replace_marks(&out, |name| format!("{}.instance.{name}", names.app_state))
}

fn select_in_body(names: &Names, types: &HashMap<String, String>, taken: &HashSet<String>, src: &str, body: std::ops::Range<usize>) -> String {
    if !src[body.clone()].contains(BUILD_MARK_START) { return src.to_string(); }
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
            Some(ty) if is_collection(ty) => selects.push_str(&format!("    final {local} = context.select<{s}, ({ty},)>((s) => (s.{name},)).$1;\n", s = names.app_state)),
            Some(ty) => selects.push_str(&format!("    final {local} = context.select<{s}, {ty}>((s) => s.{name});\n", s = names.app_state)),
            None => selects.push_str(&format!("    final {local} = context.select(({s} s) => s.{name});\n", s = names.app_state)),
        }
    }
    if !selects.is_empty() { selects.push('\n'); }
    format!("{}{selects}{inner}{}", &src[..body.start], &src[body.end..])
}

fn is_collection(ty: &str) -> bool {
    let ty = ty.trim_end_matches('?');
    ["List<", "Map<", "Set<", "Iterable<"].iter().any(|p| ty.starts_with(p)) || ty == "dynamic"
}

const DART_RESERVED: &[&str] = &[
    "abstract", "as", "assert", "async", "await", "break", "case", "catch", "class", "const", "continue", "covariant",
    "default", "deferred", "do", "dynamic", "else", "enum", "export", "extends", "extension", "external", "factory",
    "false", "final", "finally", "for", "Function", "get", "hide", "if", "implements", "import", "in", "interface",
    "is", "late", "library", "mixin", "new", "null", "of", "on", "operator", "part", "required", "rethrow", "return",
    "sealed", "set", "show", "static", "super", "switch", "sync", "this", "throw", "true", "try", "type", "typedef",
    "var", "void", "when", "while", "with", "yield", "widget", "mounted", "setState", "safeSetState",
];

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
