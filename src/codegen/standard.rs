//! The standard style's passes over the whole export (PLAN_CODE_PROPRE.md phase 4), run by `all_files` after every
//! file is written, in the standard style only (`finish`): the State classes' private fields lose their `_ff`
//! (`_ffValues` → `_values`), and each Dart file keeps only the imports it uses (lot 4a). The custom code written for
//! FlutterFlow's names says the standard ones (`custom_code`, called by crate::sources when it exports the code).
//!
//! The passes read the Dart word by word (`parts`): a string's text and a comment are never changed (an
//! interpolation, `${…}` or `$name`, is code).

use super::*;
use std::collections::{BTreeSet, HashMap, HashSet};

/// The standard style's passes over every file of the export (see the top of this file).
pub fn finish(project: &Project, files: &mut [CodeFile]) {
    let names = Names::of(project);
    if !names.is_standard() { return; }
    super::standard_state::finish(names, files);
    super::standard_theme::finish(project, files);
    super::standard_l10n::finish(project, files);
    for file in files.iter_mut().filter(|f| f.path.ends_with(".dart") && !f.path.starts_with("lib/custom_code/")) {
        file.text = rename_private_fields(names, &file.text);
    }
    prune_imports(files);
}

// ---------------------------------------------------------------- reading Dart word by word

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Part {
    /// Code outside strings.
    Code,
    /// Code inside a string: an interpolation (`${…}`, `$name`).
    Interpolation,
    /// A string's text, with its quotes.
    Text,
    Comment,
}

/// The parts of a Dart text, in order and covering it whole: code, strings' text, comments, interpolations.
pub(crate) fn parts(src: &str) -> Vec<(std::ops::Range<usize>, Part)> {
    let mut out = vec![];
    lex_code(src.as_bytes(), 0, false, Part::Code, &mut out);
    out.retain(|(r, _)| !r.is_empty());
    out
}

fn ident_start(c: u8) -> bool { c.is_ascii_alphabetic() || c == b'_' }
fn ident_char(c: u8) -> bool { c.is_ascii_alphanumeric() || c == b'_' || c == b'$' }

/// Code from `i` to the end, or (`in_braces`) to the `}` that closes an interpolation, whose position it returns.
fn lex_code(b: &[u8], mut i: usize, in_braces: bool, part: Part, out: &mut Vec<(std::ops::Range<usize>, Part)>) -> usize {
    let mut start = i;
    let mut depth = 0usize;
    while i < b.len() {
        let c = b[i];
        if in_braces && c == b'{' { depth += 1; }
        if in_braces && c == b'}' {
            if depth == 0 { out.push((start..i, part)); return i; }
            depth -= 1;
        }
        if c == b'/' && b.get(i + 1) == Some(&b'/') {
            out.push((start..i, part));
            let end = b[i..].iter().position(|&c| c == b'\n').map_or(b.len(), |p| i + p);
            out.push((i..end, Part::Comment));
            i = end;
            start = i;
            continue;
        }
        if c == b'/' && b.get(i + 1) == Some(&b'*') {
            out.push((start..i, part));
            let mut j = i + 2;
            let mut nested = 1;
            while j < b.len() && nested > 0 {
                if b[j] == b'/' && b.get(j + 1) == Some(&b'*') { nested += 1; j += 2; } else if b[j] == b'*' && b.get(j + 1) == Some(&b'/') { nested -= 1; j += 2; } else { j += 1; }
            }
            out.push((i..j, Part::Comment));
            i = j;
            start = i;
            continue;
        }
        let raw = c == b'r' && matches!(b.get(i + 1), Some(b'\'' | b'"')) && (i == 0 || !ident_char(b[i - 1]));
        if c == b'\'' || c == b'"' || raw {
            if i > 0 && ident_char(b[i - 1]) && !raw { i += 1; continue; }
            out.push((start..i, part));
            i = lex_string(b, i, raw, out);
            start = i;
            continue;
        }
        i += 1;
    }
    out.push((start..b.len(), part));
    b.len()
}

/// A string literal starting at `i` (its `r` if raw): its text and interpolations; returns its end.
fn lex_string(b: &[u8], i: usize, raw: bool, out: &mut Vec<(std::ops::Range<usize>, Part)>) -> usize {
    let q0 = if raw { i + 1 } else { i };
    let q = b[q0];
    let triple = b.get(q0 + 1) == Some(&q) && b.get(q0 + 2) == Some(&q);
    let mut j = q0 + if triple { 3 } else { 1 };
    let mut text = i;
    while j < b.len() {
        let c = b[j];
        if !raw && c == b'\\' { j += 2; continue; }
        if c == q && (!triple || (b.get(j + 1) == Some(&q) && b.get(j + 2) == Some(&q))) {
            let end = j + if triple { 3 } else { 1 };
            out.push((text..end, Part::Text));
            return end;
        }
        if !triple && c == b'\n' { out.push((text..j, Part::Text)); return j; }
        if !raw && c == b'$' && b.get(j + 1) == Some(&b'{') {
            out.push((text..j + 2, Part::Text));
            let close = lex_code(b, j + 2, true, Part::Interpolation, out);
            text = close;
            j = close + 1;
            continue;
        }
        if !raw && c == b'$' && b.get(j + 1).is_some_and(|&c| ident_start(c)) {
            out.push((text..j + 1, Part::Text));
            let mut k = j + 1;
            while k < b.len() && (b[k].is_ascii_alphanumeric() || b[k] == b'_') { k += 1; }
            out.push((j + 1..k, Part::Interpolation));
            text = k;
            j = k;
            continue;
        }
        j += 1;
    }
    out.push((text..b.len(), Part::Text));
    b.len()
}

/// `src` with each identifier of its code that `rename` names again replaced (strings' text and comments kept).
pub(crate) fn rename_identifiers(src: &str, rename: impl Fn(&str) -> Option<String>) -> String {
    let mut out = String::with_capacity(src.len());
    for (range, part) in parts(src) {
        let text = &src[range];
        if !matches!(part, Part::Code | Part::Interpolation) { out.push_str(text); continue; }
        let b = text.as_bytes();
        let mut i = 0;
        while i < b.len() {
            if ident_start(b[i]) && (i == 0 || !ident_char(b[i - 1])) {
                let mut j = i;
                while j < b.len() && ident_char(b[j]) { j += 1; }
                let word = &text[i..j];
                match rename(word) { Some(new) => out.push_str(&new), None => out.push_str(word) }
                i = j;
            } else {
                let c = text[i..].chars().next().unwrap();
                out.push(c);
                i += c.len_utf8();
            }
        }
    }
    out
}

// ---------------------------------------------------------------- private fields

/// `_ffValues` → `_values` (the table's `private_prefix`): the State classes' private fields and helpers.
fn rename_private_fields(names: &Names, src: &str) -> String {
    let old = Names::FLUTTERFLOW.private_prefix;
    if !src.contains(old) { return src.to_string(); }
    rename_identifiers(src, |word| {
        let rest = word.strip_prefix(old)?;
        let first = rest.chars().next().filter(|c| c.is_ascii_uppercase())?;
        Some(format!("{}{}{}", names.private_prefix, first.to_ascii_lowercase(), &rest[1..]))
    })
}

// ---------------------------------------------------------------- the custom code

/// The custom code of a project in the standard style, written with FlutterFlow's names (every project made before,
/// and FlutterFlow's imports): its code says the standard ones (classes and helpers of the table, the pages' and
/// components' classes) and its imports the standard files; the automatic imports' comment names the product.
/// Strings' text and the person's comments are kept. Phase 5 does the same when a project is opened.
pub fn custom_code(project: &Project, source: &str) -> String {
    let (old, new) = (&Names::FLUTTERFLOW, Names::of(project));
    if !new.is_standard() { return source.to_string(); }
    let mut words: HashMap<String, String> = HashMap::new();
    // The names of classes and helpers (not the files, suffixes and words of the table's end).
    for field in Names::FIELDS.iter().filter(|f| !f.ends_with("_file") && !f.ends_with("_suffix") && !NOT_IDENTIFIERS.contains(f)) {
        let (from, to) = (old.get(field).unwrap(), new.get(field).unwrap());
        if from != to && !to.is_empty() { words.insert(from.into(), to.into()); }
    }
    let mut paths: Vec<(String, String)> = vec![];
    for page in &project.pages {
        words.insert(old.page_class(&page.name), new.page_class(&page.name));
        paths.push((format!("/{}", old.page_path(&page.name)), format!("/{}", new.page_path(&page.name))));
    }
    for c in &project.components {
        words.insert(old.component_class(&c.name), new.component_class(&c.name));
        paths.push((format!("/{}", old.component_path(&c.name)), format!("/{}", new.component_path(&c.name))));
    }
    for field in Names::FIELDS.iter().filter(|f| f.ends_with("_file")) {
        paths.push((old.support_import(old.get(field).unwrap()), new.support_import(new.get(field).unwrap())));
    }
    paths.push((format!("/{}/", old.support_dir), format!("/{}/", new.support_dir)));
    let text = rename_identifiers(source, |word| words.get(word).cloned());
    // `FFAppState()`: the one way to the state without a BuildContext (lot 4b).
    let text = super::standard_state::custom_code_instance(new, &text);
    // The paths of the import and export directives (`import '/flutter_flow/flutter_flow_util.dart';`).
    let mut out = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        let directive = line.starts_with("import ") || line.starts_with("export ");
        if line.trim_end() == format!("// Automatic {} imports", old.product) {
            out.push_str(&line.replace(old.product, new.product));
        } else if directive {
            let mut line = line.to_string();
            if let Some((from, to)) = paths.iter().find(|(from, _)| line.contains(&format!("'{from}")) || line.contains(&format!("/{}", from.trim_start_matches('/')))) {
                line = line.replacen(from.as_str(), to, 1);
            }
            out.push_str(&line);
        } else {
            out.push_str(line);
        }
    }
    out
}

/// The fields of the table that aren't names of the code.
const NOT_IDENTIFIERS: [&str; 5] = ["support_dir", "private_prefix", "persist_prefix", "brightness_define", "product"];

// ---------------------------------------------------------------- imports (lot 4a)

/// An import or export directive of a Dart file.
#[derive(Debug, Clone)]
struct Directive {
    /// Its text, from `import`/`export` to its `;` and the end of its line.
    range: std::ops::Range<usize>,
    export: bool,
    uri: String,
    prefix: Option<String>,
    show: Option<Vec<String>>,
    hide: Vec<String>,
    /// A conditional import (`if (dart.library.io) '…'`): kept as it is.
    conditional: bool,
}

fn directives(src: &str) -> Vec<Directive> {
    let mut out = vec![];
    let mut at = 0;
    for line in src.split_inclusive('\n') {
        let start = at;
        at += line.len();
        let export = line.starts_with("export ");
        if !(line.starts_with("import ") || export) { continue; }
        let Some(end) = src[start..].find(';').map(|e| start + e) else { continue };
        let end = src[end..].find('\n').map_or(src.len(), |n| end + n + 1);
        let text = &src[start..end];
        let mut quoted = text.split('\'').skip(1).step_by(2);
        let Some(uri) = quoted.next() else { continue };
        let code = text[..text.find(';').unwrap()].replace(&format!("'{uri}'"), " ");
        let words: Vec<&str> = code.split(|c: char| c.is_whitespace() || c == ',').filter(|w| !w.is_empty()).collect();
        let after = |key: &str| words.iter().position(|w| *w == key);
        let list = |key: &str| after(key).map(|p| words[p + 1..].iter().take_while(|w| !["show", "hide", "as", "deferred"].contains(w)).map(|w| w.to_string()).collect::<Vec<_>>());
        out.push(Directive {
            range: start..end,
            export,
            uri: uri.to_string(),
            prefix: after("as").and_then(|p| words.get(p + 1)).map(|w| w.to_string()),
            show: list("show"),
            hide: list("hide").unwrap_or_default(),
            conditional: words.contains(&"if") || words.contains(&"deferred"),
        });
    }
    out
}

/// The identifiers a file's code uses: all of them (a member after a dot too: an extension's), and those not after a
/// dot (a top-level name, a prefix, a class).
struct Usage {
    all: HashSet<String>,
    free: HashSet<String>,
}

fn usage(src: &str, skip: &[std::ops::Range<usize>]) -> Usage {
    let mut usage = Usage { all: HashSet::new(), free: HashSet::new() };
    for (range, part) in parts(src) {
        if !matches!(part, Part::Code | Part::Interpolation) { continue; }
        let b = src.as_bytes();
        let mut i = range.start;
        while i < range.end {
            if ident_start(b[i]) && (i == range.start || !ident_char(b[i - 1])) {
                let mut j = i;
                while j < range.end && ident_char(b[j]) { j += 1; }
                // A directive's words, a named argument's name (`actions: []`) and an annotation (`@override`) use
                // nothing.
                if skip.iter().any(|s| s.contains(&i)) || (b.get(j) == Some(&b':') && b.get(j + 1) != Some(&b':')) || (i > 0 && b[i - 1] == b'@') { i = j; continue; }
                let word = src[i..j].to_string();
                let before = src[..i].trim_end().as_bytes().last().copied();
                if before != Some(b'.') { usage.free.insert(word.clone()); }
                usage.all.insert(word);
                i = j;
            } else { i += 1; }
        }
    }
    usage
}

/// The names a Dart file declares at its top: classes, enums, mixins, typedefs, functions, variables (`names`), and
/// its extensions' members (`members`, used after a dot).
#[derive(Default, Debug)]
struct Declared {
    names: HashSet<String>,
    members: HashSet<String>,
    /// Every class-like name declared anywhere in the file (for `material_needed`).
    types: HashSet<String>,
}

fn declared(src: &str) -> Declared {
    let mut d = Declared::default();
    // The code at the file's top, as tokens: identifiers and punctuation; a string is one token "'".
    let mut tokens: Vec<(String, usize)> = vec![];
    let mut depth = 0usize;
    for (range, part) in parts(src) {
        match part {
            Part::Text => { if depth == 0 || tokens.last().is_some_and(|t| t.0 != "'") { tokens.push(("'".into(), depth)); } continue }
            Part::Comment | Part::Interpolation => continue,
            Part::Code => {}
        }
        let b = src.as_bytes();
        let mut i = range.start;
        while i < range.end {
            let c = b[i];
            if ident_start(c) && (i == range.start || !ident_char(b[i - 1])) {
                let mut j = i;
                while j < range.end && ident_char(b[j]) { j += 1; }
                tokens.push((src[i..j].to_string(), depth));
                i = j;
                continue;
            }
            match c {
                b'{' | b'(' | b'[' => { tokens.push(((c as char).to_string(), depth)); depth += 1; }
                b'}' | b')' | b']' => { depth = depth.saturating_sub(1); tokens.push(((c as char).to_string(), depth)); }
                b';' | b'=' | b'<' | b'>' | b'@' => tokens.push(((c as char).to_string(), depth)),
                _ => {}
            }
            i += 1;
        }
    }
    const TYPE_WORDS: [&str; 5] = ["class", "enum", "mixin", "typedef", "extension"];
    for w in tokens.windows(2) {
        if TYPE_WORDS.contains(&w[0].0.as_str()) && w[1].0 != "on" && w[1].0.bytes().next().is_some_and(ident_start) { d.types.insert(w[1].0.clone()); }
    }
    // Top-level declarations: from a token at depth 0 to its `;` at depth 0, or to the `}` that ends its body.
    let mut i = 0;
    while i < tokens.len() {
        let start = i;
        let mut end = i;
        while end < tokens.len() {
            let (t, dep) = (&tokens[end].0, tokens[end].1);
            if dep == 0 && (t == ";" || t == "}") { break; }
            end += 1;
        }
        let stmt = &tokens[start..end.min(tokens.len())];
        i = end + 1;
        // Annotations (`@pragma(…)`) skipped.
        let mut k = 0;
        while k < stmt.len() && stmt[k].0 == "@" {
            k += 2;
            if stmt.get(k).is_some_and(|t| t.0 == "(") { let dep = stmt[k].1; k += 1; while k < stmt.len() && !(stmt[k].0 == ")" && stmt[k].1 == dep) { k += 1; } k += 1; }
        }
        let stmt = &stmt[k.min(stmt.len())..];
        let Some(first) = stmt.first() else { continue };
        if ["import", "export", "library", "part"].contains(&first.0.as_str()) { continue; }
        if let Some(p) = stmt.iter().position(|t| TYPE_WORDS.contains(&t.0.as_str())) {
            let word = stmt[p].0.as_str();
            if let Some(name) = stmt.get(p + 1).filter(|t| t.0 != "on" && t.0.bytes().next().is_some_and(ident_start)) { d.names.insert(name.0.clone()); }
            if word == "extension" {
                // Its members (not the static ones): each declaration of its body, at depth 1, names one after get /
                // set, or before its `(` or `=`.
                let body: Vec<&(String, usize)> = stmt.iter().skip_while(|t| t.0 != "{").skip(1).filter(|t| t.1 == 1).collect();
                for member in body.split(|t| t.0 == ";" || t.0 == "}") {
                    if member.first().is_some_and(|t| t.0 == "static") { continue; }
                    let name = match member.iter().position(|t| t.0 == "get" || t.0 == "set") {
                        Some(p) => member.get(p + 1).map(|t| t.0.clone()),
                        None => member.iter().take_while(|t| t.0 != "(" && t.0 != "=").filter(|t| t.0.bytes().next().is_some_and(ident_start)).last().map(|t| t.0.clone()),
                    };
                    if let Some(name) = name.filter(|n| !DART_WORDS.contains(&n.as_str())) { d.members.insert(name); }
                }
            }
            continue;
        }
        // A function or a variable: the last identifier before the first `(`, `=` or the end, outside `<…>`.
        let mut angle = 0i32;
        let mut name = None;
        for t in stmt {
            match t.0.as_str() {
                "<" => angle += 1,
                ">" => angle -= 1,
                "(" | "=" | "{" if angle <= 0 => break,
                w if angle <= 0 && w.bytes().next().is_some_and(ident_start) => name = Some(w.to_string()),
                _ => {}
            }
        }
        if let Some(name) = name { d.names.insert(name); }
    }
    d
}

/// Dart's reserved words, which name nothing.
const DART_WORDS: &[&str] = &["assert", "async", "await", "break", "case", "catch", "class", "const", "continue", "default", "do", "else", "enum", "extends", "false", "final", "finally", "for", "if", "in", "is", "new", "null", "on", "return", "super", "switch", "this", "throw", "true", "try", "var", "void", "while", "with", "yield"];

/// What an imported library gives the file that imports it.
#[derive(Default, Clone)]
struct Provides {
    names: HashSet<String>,
    members: HashSet<String>,
    /// Packages it exports whole, whose names are only known from `PACKAGE_NAMES`.
    packages: BTreeSet<String>,
    /// It exports something whose names aren't known.
    unknown: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Use { Used, Unused, Unknown }

/// The file a project URI names (`/pages/x.dart`, `package:app/x.dart`, `x.dart` from `from`): its path in the export.
fn resolve(from: &str, uri: &str, package: &str) -> Option<String> {
    if let Some(rest) = uri.strip_prefix(&format!("package:{package}/")) { return Some(format!("lib/{rest}")); }
    if uri.starts_with("package:") || uri.starts_with("dart:") { return None; }
    if let Some(rest) = uri.strip_prefix('/') { return Some(format!("lib/{rest}")); }
    let mut path: Vec<&str> = from.split('/').collect();
    path.pop();
    for seg in uri.split('/') {
        match seg { "." => {}, ".." => { path.pop(); } s => path.push(s) }
    }
    Some(path.join("/"))
}

struct Library<'a> {
    files: HashMap<&'a str, &'a str>,
    package: String,
    cache: std::cell::RefCell<HashMap<String, Provides>>,
}

impl Library<'_> {
    /// What the file at `path` gives an importer: its declarations and what it exports.
    fn provides(&self, path: &str, seen: &mut HashSet<String>) -> Provides {
        if let Some(p) = self.cache.borrow().get(path) { return p.clone(); }
        let Some(src) = self.files.get(path) else { return Provides { unknown: true, ..Default::default() } };
        if !seen.insert(path.to_string()) { return Provides::default(); }
        let d = declared(src);
        let public = |names: HashSet<String>| names.into_iter().filter(|n| !n.starts_with('_')).collect::<HashSet<_>>();
        let mut p = Provides { names: public(d.names), members: public(d.members), ..Default::default() };
        for e in directives(src).into_iter().filter(|e| e.export) {
            if let Some(show) = &e.show { p.names.extend(show.iter().cloned()); continue; }
            match resolve(path, &e.uri, &self.package) {
                Some(target) => {
                    let mut sub = self.provides(&target, seen);
                    for h in &e.hide { sub.names.remove(h); }
                    p.names.extend(sub.names);
                    p.members.extend(sub.members);
                    p.packages.extend(sub.packages);
                    p.unknown |= sub.unknown;
                }
                None => match sdk_names(&e.uri) {
                    Some(names) => p.names.extend(names.iter().map(|n| n.to_string())),
                    None => { p.packages.insert(e.uri.clone()); }
                },
            }
        }
        self.cache.borrow_mut().insert(path.to_string(), p.clone());
        p
    }

    /// Whether the file at `path` uses what `import` gives it.
    fn import_use(&self, path: &str, import: &Directive, usage: &Usage) -> Use {
        if import.conditional { return Use::Unknown; }
        if let Some(prefix) = &import.prefix { return if usage.free.contains(prefix) { Use::Used } else { Use::Unused }; }
        if let Some(show) = &import.show { return if show.iter().any(|n| usage.all.contains(n)) { Use::Used } else { Use::Unused }; }
        let Some(target) = resolve(path, &import.uri, &self.package) else {
            return match sdk_names(&import.uri) {
                // A lower-case name may be an extension's member (`context.watch`).
                Some(names) if names.iter().any(|n| usage.free.contains(*n) || (n.starts_with(|c: char| c.is_ascii_lowercase()) && usage.all.contains(*n))) => Use::Used,
                Some(_) => Use::Unused,
                None => Use::Unknown,
            };
        };
        let p = self.provides(&target, &mut HashSet::new());
        let hidden = |n: &String| import.hide.contains(n);
        if p.names.iter().any(|n| usage.free.contains(n) && !hidden(n)) || p.members.iter().any(|n| usage.all.contains(n)) { return Use::Used; }
        let mut unknown = p.unknown;
        for package in &p.packages {
            match package_names(package) {
                Some(names) if names.iter().any(|n| usage.free.contains(*n)) => return Use::Used,
                Some(_) => {}
                None => unknown = true,
            }
        }
        if unknown { Use::Unknown } else { Use::Unused }
    }
}

/// Every Dart file of the export keeps only the imports it uses: those of the project's files whose names it uses (and
/// of the packages they export), Flutter's and Dart's libraries whose names it uses. An import whose use can't be known
/// (another package, a conditional import) is kept; so is a library imported for the names another import gives too
/// unless that one is a file of the project.
fn prune_imports(files: &mut [CodeFile]) {
    let package = files.iter().find(|f| f.path == "pubspec.yaml").and_then(|f| f.text.lines().next()?.strip_prefix("name: ").map(|n| n.trim().to_string())).unwrap_or_default();
    let mut removals: Vec<(usize, Vec<std::ops::Range<usize>>)> = vec![];
    {
        let library = Library { files: files.iter().filter(|f| f.path.ends_with(".dart")).map(|f| (f.path.as_str(), f.text.as_str())).collect(), package, cache: Default::default() };
        for (index, file) in files.iter().enumerate() {
            if !file.path.starts_with("lib/") || !file.path.ends_with(".dart") { continue; }
            let all = directives(&file.text);
            let imports: Vec<&Directive> = all.iter().filter(|d| !d.export).collect();
            if imports.is_empty() { continue; }
            let skip: Vec<_> = all.iter().map(|d| d.range.clone()).collect();
            let mut usage = usage(&file.text, &skip);
            // The file's own names come from no import (a custom action imports the index that exports it).
            let own = declared(&file.text);
            for name in own.names.iter().chain(&own.types) { usage.free.remove(name); usage.all.remove(name); }
            let uses: Vec<Use> = imports.iter().map(|i| library.import_use(&file.path, i, &usage)).collect();
            let mut keep: Vec<bool> = uses.iter().map(|u| *u != Use::Unused).collect();
            // Material: needed for a name no other import gives.
            let mut given: HashSet<String> = HashSet::new();
            for (import, kept) in imports.iter().zip(&keep) {
                if !kept || import.uri == MATERIAL { continue; }
                if let Some(show) = &import.show { given.extend(show.iter().cloned()); continue; }
                if import.prefix.is_some() { continue; }
                match resolve(&file.path, &import.uri, &library.package) {
                    Some(target) => { let p = library.provides(&target, &mut HashSet::new()); given.extend(p.names); for pkg in &p.packages { if let Some(n) = package_names(pkg) { given.extend(n.iter().map(|s| s.to_string())) } } }
                    None => if let Some(n) = sdk_names(&import.uri) { given.extend(n.iter().map(|s| s.to_string())) },
                }
            }
            let material = imports.iter().position(|i| i.uri == MATERIAL && i.prefix.is_none() && i.show.is_none());
            if let Some(m) = material {
                keep[m] = material_needed(&usage, &given, &imports[m].hide);
            }
            // Flutter's other libraries, kept for their own names only (Material gives the others): without Material,
            // for any of Material's names too.
            let material_kept = material.is_some_and(|m| keep[m]);
            let flutter_names = !material_kept && material_needed(&usage, &HashSet::new(), &[]);
            for (k, import) in imports.iter().enumerate() {
                if import.uri.starts_with("package:flutter/") && import.uri != MATERIAL && uses[k] == Use::Unused && flutter_names { keep[k] = true; }
            }
            // A project file imported for names another kept project import gives too (`internationalization.dart`
            // next to the util file that exports it).
            for k in 0..imports.len() {
                if !keep[k] || imports[k].prefix.is_some() || imports[k].show.is_some() { continue; }
                let Some(target) = resolve(&file.path, &imports[k].uri, &library.package) else { continue };
                let p = library.provides(&target, &mut HashSet::new());
                if p.unknown || !p.packages.is_empty() { continue; }
                let used: Vec<&String> = p.names.iter().filter(|n| usage.free.contains(*n)).chain(p.members.iter().filter(|n| usage.all.contains(*n))).collect();
                let covered = (0..imports.len()).any(|o| o != k && keep[o] && imports[o].prefix.is_none() && imports[o].show.is_none() && match resolve(&file.path, &imports[o].uri, &library.package) {
                    Some(t) => { let q = library.provides(&t, &mut HashSet::new()); used.iter().all(|n| q.names.contains(*n) || q.members.contains(*n)) }
                    None => sdk_names(&imports[o].uri).is_some_and(|q| used.iter().all(|n| q.contains(&n.as_str()))),
                });
                if covered { keep[k] = false; }
            }
            let gone: Vec<_> = imports.iter().zip(&keep).filter(|(_, k)| !**k).map(|(i, _)| i.range.clone()).collect();
            if !gone.is_empty() { removals.push((index, gone)); }
        }
    }
    for (index, gone) in removals {
        let file = &mut files[index];
        for range in gone.into_iter().rev() { file.text.replace_range(range, ""); }
    }
}

const MATERIAL: &str = "package:flutter/material.dart";

/// Whether a file needs `package:flutter/material.dart`: it uses one of its names (but those it hides) that no
/// other import gives.
fn material_needed(usage: &Usage, given: &HashSet<String>, hidden: &[String]) -> bool {
    static NAMES: std::sync::OnceLock<HashSet<&'static str>> = std::sync::OnceLock::new();
    let names = NAMES.get_or_init(|| super::material_names::MATERIAL_NAMES.split_whitespace().collect());
    usage.free.iter().any(|word| names.contains(word.as_str()) && !given.contains(word) && !hidden.contains(word))
}

/// The names of Dart's and Flutter's libraries the generator uses (for Flutter's: the ones Material doesn't give
/// too), measured from the SDK of Flutter 3.38.9.
fn sdk_names(uri: &str) -> Option<&'static [&'static str]> {
    SDK_NAMES.iter().find(|(u, _)| *u == uri).map(|(_, n)| *n)
}

const SDK_NAMES: &[(&str, &[&str])] = &[
    ("dart:async", &["AsyncError", "Completer", "EventSink", "FutureOr", "MultiStreamController", "StreamConsumer", "StreamController", "StreamIterator", "StreamSink", "StreamSubscription", "StreamTransformer", "StreamTransformerBase", "StreamView", "TimeoutException", "Timer", "Zone", "runZoned", "runZonedGuarded", "scheduleMicrotask", "unawaited"]),
    ("dart:convert", &["AsciiCodec", "Base64Codec", "Base64Decoder", "Base64Encoder", "Codec", "Converter", "Encoding", "HtmlEscape", "JsonCodec", "JsonDecoder", "JsonEncoder", "LineSplitter", "Utf8Codec", "Utf8Decoder", "Utf8Encoder", "ascii", "base64", "base64Decode", "base64Encode", "base64Url", "base64UrlEncode", "htmlEscape", "json", "jsonDecode", "jsonEncode", "latin1", "utf8"]),
    ("dart:math", &["MutableRectangle", "Point", "Random", "Rectangle", "acos", "asin", "atan", "atan2", "cos", "e", "exp", "ln10", "ln2", "log", "max", "min", "pi", "pow", "sin", "sqrt", "tan"]),
    ("dart:collection", &["DoubleLinkedQueue", "HashMap", "HashSet", "IterableBase", "IterableMixin", "LinkedHashMap", "LinkedHashSet", "LinkedList", "LinkedListEntry", "ListBase", "ListMixin", "ListQueue", "MapBase", "MapMixin", "MapView", "Queue", "SetBase", "SetMixin", "SplayTreeMap", "SplayTreeSet", "UnmodifiableListView", "UnmodifiableMapBase", "UnmodifiableMapView", "UnmodifiableSetView"]),
    ("package:flutter_localizations/flutter_localizations.dart", &["GlobalCupertinoLocalizations", "GlobalMaterialLocalizations", "GlobalWidgetsLocalizations", "kMaterialSupportedLanguages", "kCupertinoSupportedLanguages", "kWidgetsSupportedLanguages"]),
    ("dart:typed_data", &["ByteBuffer", "ByteData", "Endian", "Float32List", "Float64List", "Int16List", "Int32List", "Int64List", "Int8List", "TypedData", "Uint16List", "Uint32List", "Uint64List", "Uint8ClampedList", "Uint8List"]),
    ("package:flutter/services.dart", &["Clipboard", "ClipboardData", "FilteringTextInputFormatter", "FontLoader", "HapticFeedback", "MaxLengthEnforcement", "PlatformAssetBundle", "PlatformException", "SystemUiOverlayStyle", "Uint8List", "rootBundle", "SystemChrome", "SystemNavigator", "SystemSound", "SystemSoundType", "MethodChannel", "EventChannel", "LogicalKeyboardKey", "PhysicalKeyboardKey", "KeyDownEvent", "KeyUpEvent", "KeyRepeatEvent", "HardwareKeyboard", "LengthLimitingTextInputFormatter", "DeviceOrientation", "SystemUiMode", "SystemUiOverlay"]),
    ("package:flutter/semantics.dart", &["SemanticsService", "AnnounceSemanticsEvent", "TooltipSemanticsEvent", "Assertiveness"]),
    ("package:flutter/scheduler.dart", &["SchedulerBinding", "timeDilation", "SchedulerPhase"]),
    ("package:flutter/gestures.dart", &["Drag", "EagerGestureRecognizer", "HorizontalDragGestureRecognizer", "OneSequenceGestureRecognizer", "TapGestureRecognizer", "VerticalDragGestureRecognizer", "LongPressGestureRecognizer", "PanGestureRecognizer", "ScaleGestureRecognizer", "PointerDeviceKind"]),
    ("package:flutter/foundation.dart", &["Factory", "Float32List", "SynchronousFuture", "Uint8List", "clampDouble", "compute", "debugDefaultTargetPlatformOverride", "defaultTargetPlatform", "kDebugMode", "kIsWeb", "kReleaseMode", "kProfileMode", "precisionErrorTolerance", "listEquals", "mapEquals", "setEquals", "describeEnum"]),
    ("package:flutter/rendering.dart", &["ScrollDirection", "RenderBox", "RenderRepaintBoundary", "RenderProxyBox", "RenderObject", "Constraints", "BoxParentData", "ParentData", "Layer", "SliverConstraints", "RenderSliver", "RenderParagraph", "RenderEditable"]),
    ("package:flutter/cupertino.dart", &["CupertinoLocalizations", "DefaultCupertinoLocalizations", "CupertinoPageRoute", "CupertinoSwitch", "CupertinoButton", "CupertinoIcons", "CupertinoActivityIndicator", "CupertinoAlertDialog", "CupertinoDialogAction", "CupertinoDatePicker", "CupertinoDatePickerMode", "CupertinoPicker", "CupertinoColors", "CupertinoTheme", "CupertinoThemeData", "CupertinoSlider", "CupertinoTextField", "CupertinoNavigationBar", "CupertinoPageScaffold", "CupertinoSliverRefreshControl", "CupertinoTimerPicker", "CupertinoScrollbar", "CupertinoSegmentedControl", "CupertinoSlidingSegmentedControl", "showCupertinoDialog", "showCupertinoModalPopup", "CupertinoActionSheet", "CupertinoActionSheetAction", "CupertinoContextMenu", "CupertinoTabBar"]),
    ("package:provider/provider.dart", &["Provider", "ChangeNotifierProvider", "MultiProvider", "Consumer", "Selector", "ProxyProvider", "FutureProvider", "StreamProvider", "ListenableProvider", "ValueListenableProvider", "watch", "read", "select"]),
];

/// The names of the packages the util and widgets files export whole that the generated code uses (one is enough
/// to keep the import that gives them).
fn package_names(uri: &str) -> Option<&'static [&'static str]> {
    let package = uri.strip_prefix("package:")?.split('/').next()?;
    PACKAGE_NAMES.iter().find(|(p, _)| *p == package).map(|(_, n)| *n)
}

const PACKAGE_NAMES: &[(&str, &[&str])] = &[
    ("fl_chart", &["AxisTitles", "BarAreaData", "BarChart", "BarChartData", "BarChartGroupData", "BarChartRodData", "BarTouchData", "FlBorderData", "FlDotData", "FlGridData", "FlSpot", "FlTitlesData", "LineChart", "LineChartBarData", "LineChartData", "LineTouchData", "PieChart", "PieChartData", "PieChartSectionData", "PieTouchData", "SideTitles", "SideTitleWidget", "RadarChart", "ScatterChart"]),
    ("carousel_slider", &["CarouselOptions", "CarouselSlider", "CarouselSliderController", "CenterPageEnlargeStrategy"]),
    ("flutter_rating_bar", &["RatingBar", "RatingBarIndicator", "RatingWidget"]),
    ("percent_indicator", &["CircularPercentIndicator", "LinearPercentIndicator", "CircularStrokeCap"]),
    ("pin_code_fields", &["AnimationType", "PinCodeFieldShape", "PinCodeTextField", "PinTheme"]),
    ("flutter_staggered_grid_view", &["MasonryGridView", "SliverMasonryGrid", "SliverSimpleGridDelegateWithFixedCrossAxisCount", "StaggeredGrid", "StaggeredGridTile"]),
    ("flip_card", &["FlipCard", "FlipCardController", "FlipDirection", "CardSide", "Fill"]),
    ("expandable", &["Expandable", "ExpandableController", "ExpandableIcon", "ExpandableNotifier", "ExpandablePanel", "ExpandablePanelHeaderAlignment", "ExpandableThemeData", "ExpandableButton", "ScrollOnExpand"]),
    ("sticky_headers", &["StickyHeader", "StickyHeaderBuilder"]),
    ("flutter_markdown", &["Markdown", "MarkdownBody", "MarkdownStyleSheet"]),
    ("barcode_widget", &["BarcodeWidget", "Barcode"]),
    ("scrollable_positioned_list", &["ItemPositionsListener", "ItemScrollController", "ScrollablePositionedList", "ItemPosition", "ScrollOffsetController"]),
    ("flutter_slidable", &["ActionPane", "ScrollMotion", "Slidable", "SlidableAction", "DrawerMotion", "BehindMotion", "StretchMotion"]),
    ("signature", &["Signature", "SignatureController"]),
    ("flutter_barcode_scanner", &["FlutterBarcodeScanner", "ScanMode"]),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiers_are_renamed_in_code_only() {
        let src = "final _ffValues = {}; // _ffValues\nText('_ffValues ${_ffValues[1]} $_ffFocus', r'$_ffValues');\n";
        let out = rename_private_fields(&Names::STANDARD, src);
        assert_eq!(out, "final _values = {}; // _ffValues\nText('_ffValues ${_values[1]} $_focus', r'$_ffValues');\n");
        assert_eq!(rename_private_fields(&Names::STANDARD, "'''a ${b('}')} c''' _ffX"), "'''a ${b('}')} c''' _x");
    }

    /// Custom code written with FlutterFlow's names says the standard ones; strings and comments are kept.
    #[test]
    fn custom_code_says_the_standard_names() {
        let mut project = Project::blank("Custom");
        project.pages[0].name = "HomePage".into();
        let source = "// Automatic FlutterFlow imports\nimport '/flutter_flow/flutter_flow_theme.dart';\nimport '/flutter_flow/flutter_flow_util.dart';\nimport '/pages/home_page/home_page_widget.dart';\nimport 'package:flutter/material.dart' hide RepeatMode;\n// Begin custom action code\n// DO NOT REMOVE OR MODIFY THE CODE ABOVE!\n\nFuture f(BuildContext context) async {\n  // Reads FFAppState\n  final t = FlutterFlowTheme.of(context).primary;\n  FFAppState().update(() {});\n  print('FFAppState ${FFAppConstants.url}');\n  context.pushNamed(HomePageWidget.routeName);\n  return <Widget>[];\n}\n";
        assert_eq!(custom_code(&project, source), source, "FlutterFlow's style: unchanged");
        CodeStyle::Standard.set(&mut project);
        assert_eq!(custom_code(&project, source), "// Automatic FullApp imports\nimport '/core/app_theme.dart';\nimport '/core/util.dart';\nimport '/pages/home_page/home_page.dart';\nimport 'package:flutter/material.dart' hide RepeatMode;\n// Begin custom action code\n// DO NOT REMOVE OR MODIFY THE CODE ABOVE!\n\nFuture f(BuildContext context) async {\n  // Reads FFAppState\n  final t = AppTheme.of(context).primary;\n  AppState.instance.update(() {});\n  print('FFAppState ${AppConstants.url}');\n  context.pushNamed(HomePage.routeName);\n  return <Widget>[];\n}\n");
    }

    /// The persisted values' keys lose `ff_`, and the old key is read when the new one is absent.
    #[test]
    fn persisted_keys_read_the_old_key() {
        let mut project = Project::blank("Persisted");
        let mut counts = crate::model::Variable::new("counts", crate::model::VarType::Integer, "[1,2,3]");
        counts.is_list = true;
        counts.persisted = true;
        project.app_state.push(counts);
        CodeStyle::Standard.set(&mut project);
        let shared = app_state_file(&project).text;
        assert!(shared.contains("final stored = prefs.get('counts') ?? prefs.get('ff_counts');"), "{shared}");
        assert!(shared.contains("prefs.setString('counts', jsonEncode("));
        project.settings.insert("state.secure_persisted".into(), "true".into());
        let secure = app_state_file(&project).text;
        assert!(secure.contains("await _secureStorage.read(key: 'counts') ?? await _secureStorage.read(key: 'ff_counts')"));
        assert!(secure.contains("_persistSecure('counts', jsonEncode("));
    }

    /// The standard export of the built-in projects names no file, folder, class or helper after FlutterFlow, and its
    /// comments don't say FlutterFlow (but a licence's).
    #[test]
    fn the_standard_export_has_no_flutterflow_name() {
        for mut project in [crate::model::project_from_template("Travel App", "My App"), crate::custom::sample_project(), kitchen_sink()] {
            CodeStyle::Standard.set(&mut project);
            let files = all_files(&project);
            let old = Names::FLUTTERFLOW;
            let old_names: Vec<&str> = Names::FIELDS.iter().filter(|f| !f.ends_with("_file") && !f.ends_with("_suffix") && !NOT_IDENTIFIERS.contains(f)).map(|f| old.get(f).unwrap()).collect();
            for file in &files {
                assert!(!file.path.contains("flutter_flow") && !file.path.contains("/ff_"), "{}", file.path);
                if !file.path.ends_with(".dart") || file.path.starts_with("lib/custom_code/") { continue; }
                for (range, part) in parts(&file.text) {
                    let text = &file.text[range];
                    match part {
                        Part::Comment => assert!(!text.contains("FlutterFlow") || text.contains("FlutterFlow, Inc."), "{}: {text}", file.path),
                        Part::Code | Part::Interpolation => {
                            let words: HashSet<&str> = text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).collect();
                            for name in &old_names { assert!(!words.contains(name), "{}: {name}", file.path); }
                            assert!(!words.iter().any(|w| w.starts_with("_ff") && w[3..].starts_with(|c: char| c.is_ascii_uppercase())), "{}: a private _ff field", file.path);
                        }
                        Part::Text => {}
                    }
                }
            }
        }
    }

    #[test]
    fn top_level_declarations() {
        let d = declared("import 'a.dart';\n@pragma('x')\nvoid main() {}\nfinal Map<String, int> counts = {'a': 1};\nclass A<T> { void f() {} }\nenum E { a, b }\nextension X on BuildContext {\n  void safePop() {}\n  bool get isDark => true;\n}\nDateTime get now => DateTime.now();\nconst k = 1;\ntypedef F = void Function();\n");
        let mut names: Vec<_> = d.names.into_iter().collect();
        names.sort();
        assert_eq!(names, ["A", "E", "F", "X", "counts", "k", "main", "now"]);
        assert!(d.members.contains("safePop") && d.members.contains("isDark"));
    }

    #[test]
    fn unused_imports_are_removed() {
        let mut files = vec![
            CodeFile { path: "pubspec.yaml".into(), text: "name: app\n".into() },
            CodeFile { path: "lib/a.dart".into(), text: "class A {}\nextension E on int { int get twice => this * 2; }\n".into() },
            CodeFile { path: "lib/b.dart".into(), text: "export 'a.dart';\nclass B {}\n".into() },
            CodeFile { path: "lib/c.dart".into(), text: "import '/a.dart';\nimport '/b.dart';\nimport 'package:flutter/material.dart';\nimport 'package:flutter/services.dart';\nimport 'dart:convert';\nimport 'package:other/other.dart';\nimport '/x.dart' as x;\n\nvoid f() { print(1.twice); }\n".into() },
            CodeFile { path: "lib/d.dart".into(), text: "import 'package:flutter/material.dart';\nimport '/b.dart';\n\nWidget g() => const SizedBox(); B? b;\n".into() },
        ];
        prune_imports(&mut files);
        // a.dart's names come with b.dart too; an unknown package is kept.
        assert_eq!(files[3].text, "import '/b.dart';\nimport 'package:other/other.dart';\n\nvoid f() { print(1.twice); }\n");
        assert_eq!(files[4].text, "import 'package:flutter/material.dart';\nimport '/b.dart';\n\nWidget g() => const SizedBox(); B? b;\n");
    }
}
