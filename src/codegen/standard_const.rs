//! `const` wherever Dart allows it (lot 4i, PLAN_CODE_PROPRE.md phase 4), a step of `standard::finish`: the code the
//! generator writes (every file but the custom code) gets `const` before each widget, colour, padding… whose
//! constructor is constant and whose arguments are all constants, as `dart fix` would write it for
//! `prefer_const_constructors` and `prefer_const_literals_to_create_immutables`:
//!
//! - the outermost constant expression only (`const Padding(padding: EdgeInsets.all(8.0), child: Text('a'))`), a
//!   `const` already inside it removed (`unnecessary_const`);
//! - a list, set or map literal given as an argument of a constructor (`children: const [Spacer()]`);
//! - a `Container` that only gives a size is a `SizedBox` (`sized_box_for_whitespace`, `sized_boxes`);
//! - what is constant: numbers, strings without interpolation, `true`, `false`, `null`, enum values, static constants
//!   (`FontWeight.w600`, `Icons.home`, `Colors.red`), constant constructors (`const_names.rs`, Flutter's and the
//!   packages', then the project's own classes read from the export), literals of constants. Anything else (a
//!   variable, a call, an operator) is not, and keeps what it holds from being `const`.
//!
//! The step runs last, on the code as the export writes it (after the app state, the theme and the translations
//! become Flutter's): `context.appColors.primary` or `AppLocalizations.of(context)!.title` are not constants.
//! The canvas reads the generator's code before this step, which it doesn't see.

use super::const_names::{ALL_CONSTANT, CONST_CONSTRUCTORS, ENUMS, STATIC_CONSTANTS};
use super::dart_tokens::{tokens, Kind, Tokens};
use super::CodeFile;
use std::collections::HashSet;

/// What is constant: the SDK's and the packages' (const_names.rs), with the project's own classes in place of any
/// class of the same name.
pub(crate) struct Known {
    ctors: HashSet<String>,
    statics: HashSet<String>,
    enums: HashSet<String>,
    all_constant: HashSet<String>,
}

fn words(s: &str) -> HashSet<String> { s.split_whitespace().map(str::to_string).collect() }

impl Known {
    pub(crate) fn sdk() -> Known {
        let mut statics = words(STATIC_CONSTANTS);
        // gen-l10n's class (lot 4d), made at `pub get`, not in the export: `static const delegate`.
        statics.insert("AppLocalizations.delegate".into());
        Known { ctors: words(CONST_CONSTRUCTORS), statics, enums: words(ENUMS), all_constant: words(ALL_CONSTANT) }
    }

    /// The classes and enums the export declares (its pages, components, widgets, the custom code): their constant
    /// constructors, static constants and values, in place of the SDK's classes of the same name.
    pub(crate) fn of(files: &[CodeFile]) -> Known {
        let mut known = Known::sdk();
        let mut ctors = HashSet::new();
        let mut statics = HashSet::new();
        let mut enums = HashSet::new();
        let mut declared = HashSet::new();
        for f in files.iter().filter(|f| f.path.ends_with(".dart")) {
            declarations(&f.text, &mut declared, &mut ctors, &mut statics, &mut enums);
        }
        let class_of = |name: &str| name.split('.').next().unwrap_or("").to_string();
        known.ctors.retain(|c| !declared.contains(&class_of(c)));
        known.statics.retain(|c| !declared.contains(&class_of(c)));
        known.enums.retain(|c| !declared.contains(c));
        known.all_constant.retain(|c| !declared.contains(c));
        known.ctors.extend(ctors);
        known.statics.extend(statics);
        known.enums.extend(enums);
        known
    }

    fn static_constant(&self, class: &str, member: &str) -> bool {
        self.enums.contains(class) || self.all_constant.contains(class) || self.statics.contains(&format!("{class}.{member}"))
    }
}

/// The classes and enums `src` declares, with their constant constructors (`Class`, `Class.name`) and static constants.
fn declarations(src: &str, declared: &mut HashSet<String>, ctors: &mut HashSet<String>, statics: &mut HashSet<String>, enums: &mut HashSet<String>) {
    let t = tokens(src);
    let mut k = 0;
    while k < t.toks.len() {
        let keyword = t.ident(k);
        if !matches!(keyword, Some("class" | "enum")) || (k > 0 && t.is(k - 1, b'.')) { k += 1; continue; }
        let Some(name) = t.ident(k + 1) else { k += 1; continue };
        // The body: the first `{` after the name (past `extends`, `with`, `implements` and type arguments).
        let mut open = k + 2;
        while open < t.toks.len() && !t.is(open, b'{') && !t.is(open, b';') {
            if t.is(open, b'(') { open = t.pair[open].unwrap_or(open); }
            open += 1;
        }
        let Some(close) = t.is(open, b'{').then(|| t.pair[open]).flatten() else { k += 2; continue };
        declared.insert(name.to_string());
        if keyword == Some("enum") { enums.insert(name.to_string()); }
        let mut i = open + 1;
        while i < close {
            if t.is(i, b'(') || t.is(i, b'[') || t.is(i, b'{') { i = t.pair[i].unwrap_or(i) + 1; continue; }
            if t.ident(i) == Some("const") {
                let mut j = i + 1;
                if t.ident(j) == Some("factory") { j += 1; }
                if t.ident(j) == Some(name) {
                    let ctor = if t.is(j + 1, b'.') { t.ident(j + 2).map(|n| format!("{name}.{n}")) } else { Some(name.to_string()) };
                    if let Some(ctor) = ctor { ctors.insert(ctor); }
                }
            }
            if t.ident(i) == Some("static") && t.ident(i + 1) == Some("const") {
                let end = t.expression_end(i);
                // The name is the identifier before the first `=`.
                if let Some(eq) = (i..end).find(|&e| t.is(e, b'=')) {
                    if let Some(member) = t.ident(eq - 1) { statics.insert(format!("{name}.{member}")); }
                }
            }
            i += 1;
        }
        k = close + 1;
    }
}

struct Pass<'a, 'k> {
    t: Tokens<'a>,
    known: &'k Known,
    /// Where `const ` goes (byte offsets).
    inserts: Vec<usize>,
    /// The `const ` already inside an expression made constant (byte ranges).
    removes: Vec<(usize, usize)>,
    /// A `final` that becomes `const`.
    replaces: Vec<(usize, usize, &'static str)>,
}

impl Pass<'_, '_> {
    /// The constructor named at `k` (`Text`, `EdgeInsets.all`, `custom_widgets.DemoField`, with type arguments) and
    /// its `(`: its name as const_names.rs says it (without an import prefix).
    fn creation(&self, k: usize) -> Option<(String, usize)> {
        let t = &self.t;
        if k > 0 && (t.is(k - 1, b'.') || matches!(t.ident(k - 1), Some("new" | "const"))) { return None; }
        self.call(k)
    }

    /// `creation` without looking at what comes before.
    fn call(&self, k: usize) -> Option<(String, usize)> {
        let t = &self.t;
        let first = t.ident(k)?;
        let mut segments = vec![first];
        let mut i = k + 1;
        while t.is(i, b'.') && segments.len() < 3 {
            segments.push(t.ident(i + 1)?);
            i += 2;
        }
        if let Some(end) = t.type_args_end(i) { i = end; }
        if !t.is(i, b'(') { return None; }
        // An import prefix is lower case (`custom_widgets.DemoField`, `ui.Color`).
        let starts_lower = |s: &str| s.starts_with(|c: char| c.is_ascii_lowercase());
        let segments = if segments.len() > 1 && starts_lower(segments[0]) { &segments[1..] } else { &segments[..] };
        if segments.is_empty() || starts_lower(segments[0]) || segments.len() > 2 { return None; }
        Some((segments.join("."), i))
    }

    fn arguments_constant(&self, open: usize) -> bool {
        self.t.items(open).into_iter().all(|(a, b)| {
            if self.t.ident(a).is_some() && self.t.is(a + 1, b':') { self.constant(a + 2, b) } else { self.constant(a, b) }
        })
    }

    /// Where the `const` expression that starts at `k` ends: after its constructor's `)` or its literal's bracket.
    fn const_expression_end(&self, k: usize) -> Option<usize> {
        let t = &self.t;
        let start = k + 1;
        let literal = t.type_args_end(start).unwrap_or(start);
        if let Some((_, open)) = self.call(start) {
            Some(t.pair[open]? + 1)
        } else if t.is(literal, b'[') || t.is(literal, b'{') {
            Some(t.pair[literal]? + 1)
        } else {
            Some(t.expression_end(start).max(start))
        }
    }

    /// Whether the tokens `lo..hi` are a constant expression.
    fn constant(&self, lo: usize, hi: usize) -> bool {
        let t = &self.t;
        if lo >= hi { return false; }
        // A `const` expression counts only when it is the whole range: `const TextStyle(...).merge(x)` is a
        // method invocation, not a constant, and must not turn its `final` into `const` (or its parent with it).
        if t.ident(lo) == Some("const") { return self.const_expression_end(lo) == Some(hi); }
        let all_strings = (lo..hi).all(|k| t.toks[k].kind == Kind::Str { interpolated: false });
        if all_strings { return true; }
        if hi - lo == 1 {
            return t.toks[lo].kind == Kind::Number || matches!(t.ident(lo), Some("true" | "false" | "null"));
        }
        if hi - lo == 2 && t.is(lo, b'-') && t.toks[lo + 1].kind == Kind::Number { return true; }
        if t.is(lo, b'(') && t.pair[lo] == Some(hi - 1) { return self.constant(lo + 1, hi - 1); }
        // A literal: `[…]`, `{…}`, with type arguments.
        let open = t.type_args_end(lo).unwrap_or(lo);
        if (t.is(open, b'[') || t.is(open, b'{')) && t.pair[open] == Some(hi - 1) { return self.literal_constant(open); }
        // `Class.member`: an enum value or a static constant.
        if hi - lo == 3 && t.is(lo + 1, b'.') {
            if let (Some(class), Some(member)) = (t.ident(lo), t.ident(lo + 2)) {
                return self.known.static_constant(class, member);
            }
        }
        if let Some((name, open)) = self.creation(lo) {
            return t.pair[open] == Some(hi - 1) && self.known.ctors.contains(&name) && self.arguments_constant(open);
        }
        false
    }

    /// Whether the list, set or map literal that opens at `open` holds only constants (no `if`, `for` or spread).
    fn literal_constant(&self, open: usize) -> bool {
        let t = &self.t;
        let map = t.is(open, b'{');
        t.items(open).into_iter().all(|(a, b)| {
            if matches!(t.ident(a), Some("if" | "for")) || t.is(a, b'.') { return false; }
            if !map { return self.constant(a, b); }
            // `key: value` (a `?` at this level would be a condition).
            let mut colon = None;
            let mut i = a;
            while i < b {
                if t.is(i, b'(') || t.is(i, b'[') || t.is(i, b'{') { i = t.pair[i].unwrap_or(i); }
                else if t.is(i, b'?') { return false; }
                else if t.is(i, b':') && colon.is_none() { colon = Some(i); }
                i += 1;
            }
            match colon { Some(c) => self.constant(a, c) && self.constant(c + 1, b), None => self.constant(a, b) }
        })
    }

    /// `const ` before the token `k`, and none inside up to `last`.
    fn make_constant(&mut self, k: usize, last: usize) {
        self.inserts.push(self.t.toks[k].start);
        for i in k..=last {
            if self.t.ident(i) == Some("const") {
                self.removes.push((self.t.toks[i].start, self.t.toks[i + 1].start));
            }
        }
    }

    /// Whether `k` starts an argument of the call whose arguments are `lo..`: after its `(`, a `,` or `name:`.
    fn argument_start(&self, lo: usize, k: usize) -> bool {
        let t = &self.t;
        k == lo || t.is(k - 1, b',') || (t.is(k - 1, b':') && k >= 2 && t.ident(k - 2).is_some() && (k - 2 == lo || t.is(k - 3, b',')))
    }

    /// `final name = <constant>;` (a local, a top-level or static variable) that starts at `k`: `const` instead
    /// (`prefer_const_declarations`). Not a list, set or map literal (the code may change it), nor a field of an
    /// instance (`class_body` without `static`). Returns where the declaration ends.
    fn constant_declaration(&mut self, k: usize, class_body: bool) -> Option<usize> {
        let t = &self.t;
        if class_body && !(k > 0 && t.ident(k - 1) == Some("static")) { return None; }
        if k > 0 && t.ident(k - 1) == Some("late") { return None; }
        let end = t.expression_end(k + 1);
        if !t.is(end, b';') { return None; }
        let eq = (k + 1..end).find(|&e| t.is(e, b'='))?;
        if eq < k + 2 || t.ident(eq - 1).is_none() || (k + 1..eq).any(|e| !matches!(t.toks[e].kind, Kind::Ident | Kind::Punct(b'<' | b'>' | b',' | b'?' | b'.'))) { return None; }
        let value = eq + 1;
        if t.is(value, b'[') || t.is(value, b'{') || t.is(value, b'<') || !self.constant(value, end) { return None; }
        self.replaces.push((t.toks[k].start, t.toks[k].end, "const"));
        for i in value..end {
            if self.t.ident(i) == Some("const") { self.removes.push((self.t.toks[i].start, self.t.toks[i + 1].start)); }
        }
        Some(end)
    }

    /// The tokens `lo..hi`; `arguments` when they are a constructor's arguments, `class_body` when they are a class's
    /// members.
    fn visit(&mut self, lo: usize, hi: usize, arguments: bool, class_body: bool) {
        let mut i = lo;
        while i < hi {
            let t = &self.t;
            // Already constant: a `const` expression or declaration (a `const` inside is unnecessary).
            if t.ident(i) == Some("const") {
                // A constant expression ends with its brackets (`c ? const A() : B()`), a declaration at its `;`.
                let literal = t.type_args_end(i + 1).unwrap_or(i + 1);
                let end = if let Some((_, open)) = self.call(i + 1) {
                    t.pair[open].map_or(i + 1, |c| c + 1)
                } else if t.is(literal, b'[') || t.is(literal, b'{') {
                    t.pair[literal].map_or(i + 1, |c| c + 1)
                } else {
                    t.expression_end(i + 1).max(i + 1)
                };
                // A constant constructor's declaration (`const Foo({this.d = const Duration()})`): its default values
                // aren't a constant context, their `const` stays.
                let mut name = i + 1;
                if t.ident(name) == Some("factory") { name += 1; }
                if t.ident(name).is_some() && t.is(name + 1, b'.') { name += 2; }
                let declaration = t.ident(name).is_some() && t.is(name + 1, b'(')
                    && (i == 0 || t.is(i - 1, b';') || t.is(i - 1, b'{') || t.is(i - 1, b'}') || t.is(i - 1, b')'));
                if !declaration {
                    for k in i + 1..end {
                        if self.t.ident(k) == Some("const") { self.removes.push((self.t.toks[k].start, self.t.toks[k + 1].start)); }
                    }
                }
                i = end;
                continue;
            }
            if t.ident(i) == Some("final") {
                if let Some(end) = self.constant_declaration(i, class_body) { i = end; continue; }
                i += 1;
                continue;
            }
            // A class's body: its members.
            if matches!(t.ident(i), Some("class" | "mixin" | "enum" | "extension")) && !(i > 0 && t.is(i - 1, b'.')) {
                let mut open = i + 1;
                while open < hi && !t.is(open, b'{') && !t.is(open, b';') {
                    if t.is(open, b'(') { open = t.pair[open].unwrap_or(open); }
                    open += 1;
                }
                if let Some(close) = t.is(open, b'{').then(|| t.pair[open]).flatten() {
                    self.visit(open + 1, close, false, true);
                    i = close + 1;
                    continue;
                }
            }
            // An annotation, a pattern (`case Foo():`): not expressions.
            if t.is(i, b'@') {
                i += 2;
                while t.is(i, b'.') { i += 2; }
                if t.is(i, b'(') { i = t.pair[i].map_or(i + 1, |c| c + 1); }
                continue;
            }
            if t.ident(i) == Some("case") {
                let mut j = i + 1;
                while j < hi && !t.is(j, b':') {
                    if t.is(j, b'(') || t.is(j, b'[') || t.is(j, b'{') { j = t.pair[j].unwrap_or(j); }
                    j += 1;
                }
                i = j + 1;
                continue;
            }
            // A list, set or map literal given as an argument.
            if arguments && self.argument_start(lo, i) {
                let open = t.type_args_end(i).unwrap_or(i);
                if t.is(open, b'[') || t.is(open, b'{') {
                    if let Some(close) = t.pair[open] {
                        if close + 1 == hi || t.is(close + 1, b',') {
                            if self.literal_constant(open) {
                                self.make_constant(i, close);
                            } else {
                                self.visit(open + 1, close, false, false);
                            }
                            i = close + 1;
                            continue;
                        }
                    }
                }
            }
            if let Some((name, open)) = self.creation(i) {
                let Some(close) = t.pair[open] else { i += 1; continue };
                // A declaration (`Foo(…) {`, `Foo(…) =>`) or a pattern, not an expression.
                if t.is(close + 1, b'{') || t.arrow(close + 1) {
                    i = close + 1;
                    continue;
                }
                if self.known.ctors.contains(&name) && self.arguments_constant(open) {
                    self.make_constant(i, close);
                } else {
                    self.visit(open + 1, close, true, false);
                }
                i = close + 1;
                continue;
            }
            if t.is(i, b'(') || t.is(i, b'[') || t.is(i, b'{') {
                let close = t.pair[i].unwrap_or(hi);
                self.visit(i + 1, close.min(hi), false, false);
                i = close + 1;
                continue;
            }
            i += 1;
        }
    }
}

/// `src` with `const` wherever Dart allows it (see the top of this file).
pub(crate) fn constants(known: &Known, src: &str) -> String {
    let mut pass = Pass { t: tokens(src), known, inserts: vec![], removes: vec![], replaces: vec![] };
    let n = pass.t.toks.len();
    pass.visit(0, n, false, false);
    let mut edits: Vec<(usize, usize, &str)> = pass.inserts.iter().map(|&at| (at, at, "const ")).collect();
    edits.extend(pass.removes.iter().map(|&(a, b)| (a, b, "")));
    edits.extend(pass.replaces.iter().copied());
    edits.sort();
    edits.dedup();
    let mut out = String::with_capacity(src.len() + edits.len() * 6);
    let mut at = 0;
    for (start, end, text) in edits {
        if start < at { continue; }
        out.push_str(&src[at..start]);
        out.push_str(text);
        at = end;
    }
    out.push_str(&src[at..]);
    out
}

/// A `Container` that only gives a size (`width`, `height`, `child`, `key`) is a `SizedBox`
/// (`sized_box_for_whitespace`): the same box, as Flutter lays out both (`BoxConstraints.tightFor`).
pub(crate) fn sized_boxes(src: &str) -> String {
    let t = tokens(src);
    let mut out = String::with_capacity(src.len());
    let mut at = 0;
    for k in 0..t.toks.len() {
        if t.ident(k) != Some("Container") || !t.is(k + 1, b'(') || (k > 0 && t.is(k - 1, b'.')) { continue; }
        let items = t.items(k + 1);
        let labels: Vec<&str> = items.iter().filter_map(|&(a, _)| t.ident(a).filter(|_| t.is(a + 1, b':'))).collect();
        if labels.len() != items.len() || !labels.iter().any(|l| matches!(*l, "width" | "height")) || !labels.iter().all(|l| matches!(*l, "width" | "height" | "child" | "key")) { continue; }
        out.push_str(&src[at..t.toks[k].start]);
        out.push_str("SizedBox");
        at = t.toks[k].end;
    }
    out.push_str(&src[at..]);
    out
}

/// The step of `standard::finish`: every Dart file but the custom code and the translations gen-l10n makes.
pub(crate) fn finish(files: &mut [CodeFile]) {
    let known = Known::of(files);
    for file in files.iter_mut().filter(|f| f.path.ends_with(".dart") && !f.path.starts_with("lib/custom_code/")) {
        file.text = constants(&known, &sized_boxes(&file.text));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(src: &str) -> String { constants(&Known::sdk(), src) }

    #[test]
    fn the_outermost_constant_expression_gets_const() {
        assert_eq!(run("x = Padding(padding: EdgeInsets.all(8.0), child: Text('a'));"), "x = const Padding(padding: EdgeInsets.all(8.0), child: Text('a'));");
        assert_eq!(run("Text(name, style: TextStyle(color: Color(0xFF000000), fontWeight: FontWeight.w600))"), "Text(name, style: const TextStyle(color: Color(0xFF000000), fontWeight: FontWeight.w600))");
        assert_eq!(run("Icon(Icons.home, color: Colors.red, size: -2.0)"), "const Icon(Icons.home, color: Colors.red, size: -2.0)");
        // A `const` inside is dropped; a string with an interpolation isn't constant.
        assert_eq!(run("SizedBox(child: const Text('a'))"), "const SizedBox(child: Text('a'))");
        assert_eq!(run("Text('$a')"), "Text('$a')");
        // A list given as an argument.
        assert_eq!(run("Row(key: k, children: [Spacer(), Text('b')])"), "Row(key: k, children: const [Spacer(), Text('b')])");
        assert_eq!(run("Row(key: k, children: [Text(a)].divide(SizedBox(width: 4.0)))"), "Row(key: k, children: [Text(a)].divide(const SizedBox(width: 4.0)))");
        // A call, a variable, a closure: not constants.
        assert_eq!(run("Container(color: Color(0xFF000000), child: Text(x.y))"), "Container(color: const Color(0xFF000000), child: Text(x.y))");
        assert_eq!(run("InkWell(onTap: () {}, child: Text('a'))"), "InkWell(onTap: () {}, child: const Text('a'))");
        // Already constant; a declaration; a pattern.
        assert_eq!(run("static const light = AppColors(primary: Color(0x1));"), "static const light = AppColors(primary: Color(0x1));");
        assert_eq!(run("class A { const A({super.key}); A.of(Color c) {} }"), "class A { const A({super.key}); A.of(Color c) {} }");
        assert_eq!(run("switch (e) { case Text(): return; }"), "switch (e) { case Text(): return; }");
        assert_eq!(run("const m = <String, A>{'a': const A()};"), "const m = <String, A>{'a': A()};");
        assert_eq!(run("class T { const T({this.d = const Duration(seconds: 1)}); }"), "class T { const T({this.d = const Duration(seconds: 1)}); }");
        assert_eq!(run("f(d: c ? const Duration(minutes: 30) : Duration(seconds: 4))"), "f(d: c ? const Duration(minutes: 30) : const Duration(seconds: 4))");
        assert_eq!(run("W(effects: [<String, dynamic>{'a': 0, 'b': -1.0}], y: z)"), "W(effects: const [<String, dynamic>{'a': 0, 'b': -1.0}], y: z)");
        // A method invoked on a constant object is not a constant (`TextStyle(...).merge(style)`): neither the
        // enclosing constructor nor the `final` that holds it may become `const`.
        assert_eq!(run("Text('a', style: const TextStyle(color: Color(0xFF000000)).merge(w.s))"),
                   "Text('a', style: const TextStyle(color: Color(0xFF000000)).merge(w.s))");
        assert_eq!(run("void f() { final s = const TextStyle(color: Color(0xFF000000)).merge(w.s); }"),
                   "void f() { final s = const TextStyle(color: Color(0xFF000000)).merge(w.s); }");
    }

    #[test]
    fn a_container_that_only_gives_a_size_is_a_sized_box() {
        assert_eq!(sized_boxes("Container(width: 2.0, height: h, child: Container(color: c, child: x))"), "SizedBox(width: 2.0, height: h, child: Container(color: c, child: x))");
        assert_eq!(sized_boxes("Container(child: x)"), "Container(child: x)");
    }

    #[test]
    fn a_final_holding_a_constant_is_const() {
        assert_eq!(run("void f() { final ok = false; final List<int> l = [1]; final d = Duration(seconds: 1); late final x = 2; }"), "void f() { const ok = false; final List<int> l = [1]; const d = Duration(seconds: 1); late final x = 2; }");
        assert_eq!(run("final _isProd = false;\nclass A { final a = 1; static final b = 'b'; }"), "const _isProd = false;\nclass A { final a = 1; static const b = 'b'; }");
    }

    #[test]
    fn the_projects_classes_are_read_from_the_export() {
        let files = vec![CodeFile { path: "lib/a.dart".into(), text: "class PriceTag extends StatelessWidget {\n  const PriceTag({super.key, this.size});\n  static const big = 2;\n}\nenum Mode { a, b }\nclass Color { Color(this.v); }\n".into() }];
        let known = Known::of(&files);
        assert_eq!(constants(&known, "Column(children: [PriceTag(size: PriceTag.big), Text(Mode.a.name)])"), "Column(children: [const PriceTag(size: PriceTag.big), Text(Mode.a.name)])");
        // The project's own Color is not constant.
        assert_eq!(constants(&known, "f(Color(1), Mode.b)"), "f(Color(1), Mode.b)");
    }
}
