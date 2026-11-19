//! The custom code in the standard names (PLAN_CODE_PROPRE.md phase 5).
//!
//! A project's custom code (actions, functions, widgets) says the names and shapes of the standard style, whatever the
//! export's code style: `AppState.instance`, `context.appColors.primary`, `context.appTextStyles.bodyMedium`,
//! `AppLocalizations.of(context)!.name`, `ElevatedButton`, `latLngOf`, `import '/core/util.dart'`. The code written
//! with FlutterFlow's names (every project made before, a project imported from FlutterFlow) is rewritten once, when
//! the project is opened (the format step 5 → 6, `model::project_from_value`) or imported (crate::ff_import):
//! `to_standard`, `upgrade_project`. What it changed is kept in the project (`Project::code_rewrites`, with the code as
//! it was) until the editor has shown it once and offered Undo.
//!
//! - It reads the Dart word by word (`standard::parts`): a string's text and a comment never change.
//! - A call it can't say with certainty (a theme member that isn't a colour or a style, a text the project doesn't
//!   have, an `FFButtonWidget` whose spinner can show…) is left as it is: `leftovers` names it, with its line and
//!   what to write instead, in the diagnostics (the editor, get_diagnostics).
//! - A name the project's custom code declares itself (a custom function named `formatDate`) is never renamed.
//!
//! In FlutterFlow's style (until phase 6) the export says the code with FlutterFlow's names again (`to_flutterflow`),
//! the exact reverse of `to_standard` for every form `to_standard` writes but the button: an `ElevatedButton` is
//! Flutter's in both styles. In the standard style the export runs `standard::custom_code` over it as before, which
//! leaves the standard names as they are and says the rest (the import comment, a name left over).

use super::standard::{parts, Part};
use super::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};

/// How the custom code reads the app's state, theme and texts, for the AI (get_project, flowcraft/README.md).
pub const NAMES_FOR_AI: &str = "app state `AppState.instance.value` (in a widget's build `context.watch<AppState>().value`), \
theme `context.appColors.primary` and `context.appTextStyles.bodyMedium` (the theme's colour and style names in \
lowerCamelCase), texts `AppLocalizations.of(context)!.name`, buttons `ElevatedButton`, helpers without `ff` \
(`latLngOf`, `formatDate`), imports from '/core/' ('/core/util.dart', '/core/app_theme.dart'); never FFAppState, \
FlutterFlowTheme, FFLocalizations, FFButtonWidget or '/flutter_flow/'.";

/// What the rewrite changed in one custom code file, kept in the project until the editor has shown it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Rewritten {
    pub name: String,
    pub category: String,
    /// The code as it was: Undo puts it back.
    pub before: String,
    /// Each change and how many times: "`FFAppState()` → `AppState.instance` (12)".
    pub changes: Vec<String>,
}

/// The fields of the table whose name has no certain standard counterpart in the custom code: the theme (no
/// `AppTheme.of`: its members are read from the extensions, else `AppThemeNames`), the translations (by their
/// names), their delegate (gen-l10n's `AppLocalizations.delegate`) and the button (`FullButton` is another widget).
const UNCERTAIN: [&str; 5] = ["theme", "localizations", "localizations_delegate", "button", "button_options"];

/// The members of FlutterFlow's localizations class that are `AppLanguage`'s in the standard style (lot 4d).
const LANGUAGE_MEMBERS: &[&str] = &["initialize", "localeNotifier", "supportedLocales", "parseLocale", "resolveCode", "storeLocale", "getStoredLocale", "defaultCode"];

/// The class that reads the theme by names in the standard style (codegen::theme::standard_theme_by_name).
fn theme_names(n: &Names) -> String {
    format!("{}Names", n.theme)
}

/// Whether a custom code file is Dart (not a Cloud Function's JavaScript or an Edge Function's TypeScript).
pub fn is_dart(file: &crate::sources::SourceFile) -> bool {
    !crate::sources::is_server(file)
}

// ---------------------------------------------------------------- the words of the project

/// What the rewrite needs to know of the project, in one direction (FlutterFlow → standard). Made once for all the
/// files of a project (`Rewriter`).
struct Words<'a> {
    project: &'a Project,
    /// Identifier → its standard name: classes and helpers of the table, the pages' and components' classes.
    rename: HashMap<String, String>,
    /// Import paths, FlutterFlow's → standard (`flutter_flow/flutter_flow_util.dart` → `core/util.dart`), the
    /// support folder itself last.
    paths: Vec<(String, String)>,
    colors: HashSet<String>,
    styles: HashSet<String>,
    /// A text's key → its name, for the texts without variables (lot 4d): read from the widgets when a file needs it.
    texts: std::cell::OnceCell<BTreeMap<String, String>>,
    /// The names the project's custom code declares: never renamed.
    declared: HashSet<String>,
}

impl Words<'_> {
    fn texts(&self) -> &BTreeMap<String, String> {
        self.texts.get_or_init(|| {
            let names = crate::localization::standard_names(self.project);
            crate::localization::sources(self.project).into_iter()
                .filter(|s| crate::localization::standard_placeholders(&s.text).is_empty())
                .filter_map(|s| names.get(&s.key).map(|name| (s.key, name.clone())))
                .collect()
        })
    }
}

fn words(project: &Project) -> Words<'_> {
    let (old, new) = (&Names::FLUTTERFLOW, &Names::STANDARD);
    let mut rename = HashMap::new();
    for field in Names::FIELDS.iter().filter(|f| !f.ends_with("_file") && !f.ends_with("_suffix") && !NOT_IDENTIFIERS.contains(f) && !UNCERTAIN.contains(f)) {
        let (from, to) = (old.get(field).unwrap(), new.get(field).unwrap());
        if from != to && !to.is_empty() { rename.insert(from.to_string(), to.to_string()); }
    }
    // `FlutterFlowTheme` kept in a variable or as a type: the theme by names.
    rename.insert(old.theme.to_string(), theme_names(new));
    let mut paths = vec![];
    for page in &project.pages {
        rename.insert(old.page_class(&page.name), new.page_class(&page.name));
        paths.push((old.page_path(&page.name), new.page_path(&page.name)));
    }
    for c in &project.components {
        rename.insert(old.component_class(&c.name), new.component_class(&c.name));
        paths.push((old.component_path(&c.name), new.component_path(&c.name)));
    }
    for field in Names::FIELDS.iter().filter(|f| f.ends_with("_file")) {
        paths.push((old.support(old.get(field).unwrap()), new.support(new.get(field).unwrap())));
    }
    paths.push((format!("{}/", old.support_dir), format!("{}/", new.support_dir)));
    rename.retain(|from, to| from != to);
    paths.retain(|(from, to)| from != to);
    let mut declared: HashSet<String> = HashSet::new();
    for file in project.custom_code.iter().filter(|f| is_dart(f)) {
        declared.insert(file.name.clone());
        declared.insert(pascal(&file.name));
        declared.extend(top_level_names(&file.source));
    }
    Words {
        project,
        rename,
        paths,
        colors: project.theme.colors.iter().map(|c| camel(&c.name)).collect(),
        styles: project.theme.styles.iter().map(|s| camel(&s.name)).collect(),
        texts: std::cell::OnceCell::new(),
        declared,
    }
}

/// The fields of the table that aren't names of the code.
const NOT_IDENTIFIERS: [&str; 5] = ["support_dir", "private_prefix", "persist_prefix", "brightness_define", "product"];

/// The names a Dart file declares at its top level (`class X`, `Future<int> f(`, `final x =`): a line that starts
/// without indent.
fn top_level_names(src: &str) -> Vec<String> {
    let mut out = vec![];
    let mut code = String::with_capacity(src.len());
    for (range, part) in parts(src) {
        // Strings and comments become blanks of the same length (their newlines kept): a line of code stays one.
        if part == Part::Code { code.push_str(&src[range]); } else { code.extend(src[range].chars().map(|c| if c == '\n' { '\n' } else { ' ' })); }
    }
    let mut depth = 0i32;
    for line in code.lines() {
        if depth == 0 && line.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') {
            let words: Vec<&str> = line.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '$')).filter(|w| !w.is_empty()).collect();
            if let Some(i) = words.iter().position(|w| matches!(*w, "class" | "enum" | "mixin" | "typedef" | "extension")) {
                if let Some(name) = words.get(i + 1) { out.push(name.to_string()); }
            } else if !matches!(words.first().copied(), Some("import" | "export" | "part" | "library")) {
                // `Type name(` or `final name =`: the word before the first `(`, `=` or `;`.
                let head = line.split(['(', '=', ';', '{']).next().unwrap_or("");
                if let Some(name) = head.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '$')).filter(|w| !w.is_empty()).last() {
                    if head.len() < line.len() { out.push(name.to_string()); }
                }
            }
        }
        for c in line.chars() {
            match c { '{' | '(' | '[' => depth += 1, '}' | ')' | ']' => depth -= 1, _ => {} }
        }
    }
    out
}

// ---------------------------------------------------------------- reading the code

fn ident_start(c: u8) -> bool { c.is_ascii_alphabetic() || c == b'_' }
fn ident_char(c: u8) -> bool { c.is_ascii_alphanumeric() || c == b'_' || c == b'$' }

/// A Dart text with where its code is (not a string's text or a comment).
struct Scan<'a> {
    src: &'a str,
    b: &'a [u8],
    code: Vec<bool>,
}

impl<'a> Scan<'a> {
    fn new(src: &'a str) -> Self {
        let mut code = vec![false; src.len()];
        for (range, part) in parts(src) {
            if matches!(part, Part::Code | Part::Interpolation) { code[range].iter_mut().for_each(|m| *m = true); }
        }
        Scan { src, b: src.as_bytes(), code }
    }

    /// The identifier starting at `i` (in code, not the end of another word), with its end.
    fn word(&self, i: usize) -> Option<(usize, &'a str)> {
        if i >= self.b.len() || !self.code[i] || !ident_start(self.b[i]) { return None; }
        // `$name` in a string: the `$` is the string's, the name is code.
        if i > 0 && ident_char(self.b[i - 1]) && self.code[i - 1] { return None; }
        let mut j = i;
        while j < self.b.len() && self.code[j] && ident_char(self.b[j]) { j += 1; }
        Some((j, &self.src[i..j]))
    }

    /// Whether the word at `i` is a member (`x.word`, `x?.word`) or a named argument's name is irrelevant: a member.
    fn after_dot(&self, i: usize) -> bool {
        i > 0 && self.b[i - 1] == b'.'
    }

    /// `s` at `i`, in code: the position after it.
    fn eat(&self, i: usize, s: &str) -> Option<usize> {
        let end = i + s.len();
        (end <= self.b.len() && &self.b[i..end] == s.as_bytes() && self.code[i..end].iter().all(|&c| c)).then_some(end)
    }

    /// An identifier at `i` followed by `)`: the identifier and the position after the `)`.
    fn arg_then_close(&self, i: usize) -> Option<(&'a str, usize)> {
        let (end, word) = self.word(i)?;
        Some((word, self.eat(end, ")")?))
    }

    /// The `)` that closes the `(` at `open`, in code.
    fn close(&self, open: usize) -> Option<usize> {
        let mut depth = 0i32;
        for i in open..self.b.len() {
            if !self.code[i] { continue; }
            match self.b[i] {
                b'(' | b'[' | b'{' => depth += 1,
                b')' | b']' | b'}' => {
                    depth -= 1;
                    if depth == 0 { return Some(i); }
                }
                _ => {}
            }
        }
        None
    }

    /// `range` split at its top-level commas, each part without its comments, trimmed; an empty last part (a
    /// trailing comma) dropped.
    fn args(&self, range: std::ops::Range<usize>) -> Vec<String> {
        let mut cuts = vec![];
        let (mut depth, mut start) = (0i32, range.start);
        for i in range.clone() {
            if !self.code[i] { continue; }
            match self.b[i] {
                b'(' | b'[' | b'{' => depth += 1,
                b')' | b']' | b'}' => depth -= 1,
                b',' if depth == 0 => { cuts.push(start..i); start = i + 1; }
                _ => {}
            }
        }
        cuts.push(start..range.end);
        let mut out: Vec<String> = cuts.into_iter().map(|r| without_comments(&self.src[r]).trim().to_string()).collect();
        if out.last().is_some_and(|p| p.is_empty()) { out.pop(); }
        out
    }
}

/// A Dart text without its comments.
fn without_comments(src: &str) -> String {
    parts(src).into_iter().filter(|(_, p)| *p != Part::Comment).map(|(r, _)| &src[r]).collect()
}

/// A simple string literal's text (`'txt_1'`), None for anything else.
fn literal(text: &str) -> Option<&str> {
    let inner = text.strip_prefix('\'').and_then(|t| t.strip_suffix('\'')).or_else(|| text.strip_prefix('"').and_then(|t| t.strip_suffix('"')))?;
    (!inner.contains(['\\', '$', '\'', '"'])).then_some(inner)
}

/// The changes made, in the order first seen, with how many times.
#[derive(Default)]
struct Log(Vec<(String, String, usize)>);

impl Log {
    fn add(&mut self, from: &str, to: &str) {
        match self.0.iter_mut().find(|(f, t, _)| f == from && t == to) {
            Some(entry) => entry.2 += 1,
            None => self.0.push((from.into(), to.into(), 1)),
        }
    }

    fn lines(&self) -> Vec<String> {
        self.0.iter().map(|(from, to, n)| if *n > 1 { format!("`{from}` → `{to}` ({n})") } else { format!("`{from}` → `{to}`") }).collect()
    }
}

// ---------------------------------------------------------------- FlutterFlow's names → the standard ones

/// The rewrite of one project's custom code, in both directions: what it knows of the project is read once.
pub struct Rewriter<'a>(Words<'a>);

impl<'a> Rewriter<'a> {
    pub fn new(project: &'a Project) -> Self {
        Rewriter(words(project))
    }

    /// `source` (a custom action, function or widget) with the standard names and shapes, and what changed.
    pub fn to_standard(&self, source: &str) -> (String, Vec<String>) {
        let mut log = Log::default();
        let text = imports(source, &self.0.paths, &mut log);
        let text = standard_words(&self.0, &text, &mut log);
        let text = buttons(&text, &mut log);
        (text, log.lines())
    }

    /// See `to_flutterflow`.
    pub fn to_flutterflow(&self, source: &str) -> String {
        flutterflow_words(&self.0, source)
    }

    /// See `leftovers`.
    pub fn leftovers(&self, source: &str) -> Vec<(usize, String)> {
        leftovers_of(&self.0, source)
    }
}

/// `Rewriter::to_standard` for one text.
pub fn to_standard(project: &Project, source: &str) -> (String, Vec<String>) {
    Rewriter::new(project).to_standard(source)
}

/// The category of a `Rewritten` that is lib/main.dart's `main()` unlocked in the File Explorer (crate::file_editor),
/// the other Dart the person edits.
pub const MAIN_FILE: &str = "File";

/// lib/main.dart's `main()` as the person edits it (the File Explorer's unlocked section), if it is.
fn main_source(project: &Project) -> Option<String> {
    let settings = crate::file_editor::configuration(project).files.remove(crate::file_editor::MAIN)?;
    settings.source.filter(|s| settings.unlocked && !s.trim().is_empty())
}

fn set_main_source(project: &mut Project, source: String) {
    let mut config = crate::file_editor::configuration(project);
    if let Some(settings) = config.files.get_mut(crate::file_editor::MAIN) { settings.source = Some(source); }
    crate::file_editor::store(project, &config);
}

/// Each custom code file of the project (and lib/main.dart's `main()` when the person edits it) said with the standard
/// names (`to_standard`); what changed, file by file.
pub fn upgrade_project(project: &mut Project) -> Vec<Rewritten> {
    let (done, main): (Vec<(usize, String, Vec<String>)>, Option<(String, Vec<String>)>) = {
        let r = Rewriter::new(project);
        let done = project.custom_code.iter().enumerate().filter(|(_, f)| is_dart(f)).filter_map(|(i, f)| {
            let (text, changes) = r.to_standard(&f.source);
            (text != f.source).then_some((i, text, changes))
        }).collect();
        let main = main_source(project).map(|source| r.to_standard(&source)).filter(|(_, changes)| !changes.is_empty());
        (done, main)
    };
    let mut out: Vec<Rewritten> = done.into_iter().map(|(i, text, changes)| {
        let file = &mut project.custom_code[i];
        let before = std::mem::replace(&mut file.source, text);
        Rewritten { name: file.name.clone(), category: file.category.clone(), before, changes }
    }).collect();
    if let Some((text, changes)) = main {
        let before = main_source(project).unwrap_or_default();
        set_main_source(project, text);
        out.push(Rewritten { name: "main.dart".into(), category: MAIN_FILE.into(), before, changes });
    }
    out
}

/// `project` with the code `r` changed put back as it was (Undo).
pub fn put_back(project: &mut Project, r: &Rewritten) {
    if r.category == MAIN_FILE {
        set_main_source(project, r.before.clone());
    } else if let Some(f) = project.custom_code.iter_mut().find(|f| f.name == r.name && f.category == r.category) {
        f.source = r.before.clone();
    }
}

/// The paths of the import and export directives (`import '/flutter_flow/flutter_flow_util.dart';`), by `paths`.
fn imports(src: &str, paths: &[(String, String)], log: &mut Log) -> String {
    let mut out = String::with_capacity(src.len());
    for line in src.split_inclusive('\n') {
        let directive = line.trim_start().starts_with("import ") || line.trim_start().starts_with("export ");
        let quoted = line.find(['\'', '"']).and_then(|start| {
            let q = line.as_bytes()[start];
            line[start + 1..].find(q as char).map(|len| start + 1..start + 1 + len)
        });
        match quoted.filter(|_| directive) {
            Some(range) if !line[range.clone()].starts_with("package:") && !line[range.clone()].starts_with("dart:") => {
                let uri = &line[range.clone()];
                // From the app's root only: `/flutter_flow/…`, `../../flutter_flow/…` (not `/backend/core/…`).
                let root = |at: usize| { let before = &uri[..at]; before.is_empty() || before == "/" || before.split('/').all(|p| p == ".." || p.is_empty()) && before.ends_with('/') };
                let found = paths.iter().find_map(|(from, to)| {
                    let at = uri.match_indices(from.as_str()).map(|(at, _)| at).find(|&at| root(at))?;
                    Some(format!("{}{to}{}", &uri[..at], &uri[at + from.len()..]))
                });
                match found {
                    Some(new) => {
                        log.add(&format!("'{uri}'"), &format!("'{new}'"));
                        out.push_str(&format!("{}{new}{}", &line[..range.start], &line[range.end..]));
                    }
                    None => out.push_str(line),
                }
            }
            _ => out.push_str(line),
        }
    }
    out
}

/// The words of the code: the state, the theme, the texts and the table's names (see the top of this file).
fn standard_words(w: &Words, src: &str, log: &mut Log) -> String {
    let (old, new) = (&Names::FLUTTERFLOW, &Names::STANDARD);
    let s = Scan::new(src);
    let mut out = String::with_capacity(src.len());
    let mut i = 0;
    while i < src.len() {
        let Some((end, word)) = s.word(i) else {
            let c = src[i..].chars().next().unwrap();
            out.push(c);
            i += c.len_utf8();
            continue;
        };
        let member = s.after_dot(i);
        let start = i;
        let put = |out: &mut String, to: String, from_end: usize, log: &mut Log| {
            log.add(&src[start..from_end].split_whitespace().collect::<Vec<_>>().join(" "), &to);
            out.push_str(&to);
            from_end
        };
        // `FFAppState()`: the one way to the state without a BuildContext (lot 4b).
        if !member && word == old.app_state {
            if let Some(after) = s.eat(end, "()") {
                i = put(&mut out, format!("{}.instance", new.app_state), after, log);
                continue;
            }
        }
        // `FlutterFlowTheme.of(context).primary`: the theme's extensions (lot 4c). Another `.of(…)` stays.
        if !member && word == old.theme && s.eat(end, ".of(").is_some() {
            if let Some((context, after)) = s.eat(end, ".of(").and_then(|at| s.arg_then_close(at)) {
                let member = s.eat(after, ".").and_then(|at| s.word(at));
                match member {
                    Some((m_end, m)) if w.colors.contains(m) => { i = put(&mut out, format!("{context}.appColors.{m}"), m_end, log); continue; }
                    Some((m_end, m)) if w.styles.contains(m) => { i = put(&mut out, format!("{context}.appTextStyles.{m}"), m_end, log); continue; }
                    Some((m_end, m)) if m.strip_suffix("Family").is_some_and(|style| w.styles.contains(style)) => {
                        i = put(&mut out, format!("{}.of({context}).{m}", theme_names(new)), m_end, log);
                        continue;
                    }
                    Some(_) => { out.push_str(word); i = end; continue; }
                    None => { i = put(&mut out, format!("{}.of({context})", theme_names(new)), after, log); continue; }
                }
            }
            out.push_str(word);
            i = end;
            continue;
        }
        // `FFLocalizations.of(context).getText('key')`: the text by its name (lot 4d); the language: `AppLanguage`.
        if !member && word == old.localizations {
            if let Some((context, after)) = s.eat(end, ".of(").and_then(|at| s.arg_then_close(at)) {
                if let Some(open) = s.eat(after, ".getText(").map(|at| at - 1) {
                    let found = s.close(open).and_then(|close| {
                        let args = s.args(open + 1..close);
                        let key = (args.len() == 1).then(|| literal(&args[0])).flatten()?;
                        Some((close, w.texts().get(key)?))
                    });
                    if let Some((close, name)) = found {
                        i = put(&mut out, format!("{}.of({context})!.{name}", new.localizations), close + 1, log);
                        continue;
                    }
                } else if let Some(m_end) = s.eat(after, ".languageCode").filter(|&e| !s.b.get(e).is_some_and(|&c| ident_char(c))) {
                    i = put(&mut out, format!("{}.of({context})!.localeName", new.localizations), m_end, log);
                    continue;
                }
            } else if let Some((_, m)) = s.eat(end, ".").and_then(|at| s.word(at)) {
                if LANGUAGE_MEMBERS.contains(&m) {
                    i = put(&mut out, "AppLanguage".into(), end, log);
                    continue;
                }
            }
        }
        // A name the custom code declares (a custom function `formatDate`) is the person's, and so is the name
        // FlutterFlow's would become.
        match w.rename.get(word).filter(|to| !member && !w.declared.contains(word) && !w.declared.contains(to.as_str())) {
            Some(to) => { i = put(&mut out, to.clone(), end, log); }
            None => { out.push_str(word); i = end; }
        }
    }
    out
}

// ---------------------------------------------------------------- the button (lot 4e)

/// Each `FFButtonWidget(…, options: FFButtonOptions(…))` the standard style can say as Flutter's `ElevatedButton`,
/// as the generator writes it (widgets::button::standard_code): its spinner can't show (Show Loading Indicator off,
/// or an onPressed that doesn't wait for anything) and every argument is known. Another stays as it is (`leftovers`).
fn buttons(src: &str, log: &mut Log) -> String {
    let old = &Names::FLUTTERFLOW;
    if !src.contains(old.button) { return src.to_string(); }
    let s = Scan::new(src);
    let mut out = String::with_capacity(src.len());
    let mut i = 0;
    while i < src.len() {
        if let Some((end, word)) = s.word(i) {
            if word == old.button && !s.after_dot(i) {
                let call = s.eat(end, "(").and_then(|at| s.close(at - 1)).and_then(|close| button(&s, i, end, close).map(|text| (close, text)));
                if let Some((close, text)) = call {
                    log.add(&format!("{}(…)", old.button), if text.contains("ElevatedButton.icon(") { "ElevatedButton.icon(…)" } else { "ElevatedButton(…)" });
                    out.push_str(&text);
                    i = close + 1;
                    continue;
                }
            }
            out.push_str(word);
            i = end;
            continue;
        }
        let c = src[i..].chars().next().unwrap();
        out.push(c);
        i += c.len_utf8();
    }
    out
}

/// The named arguments of a call's text (`a: 1, b: f(x)`): None when one isn't named, or is there twice.
fn named(args: &[String]) -> Option<BTreeMap<String, String>> {
    let mut out = BTreeMap::new();
    for a in args {
        let (name, value) = a.split_once(':')?;
        let name = name.trim();
        if name.is_empty() || !name.bytes().all(ident_char) { return None; }
        if out.insert(name.to_string(), value.trim().to_string()).is_some() { return None; }
    }
    Some(out)
}

/// The text of the call `FFButtonOptions(…)`'s arguments, when `value` is exactly that call.
fn options_args(value: &str) -> Option<BTreeMap<String, String>> {
    let rest = value.strip_prefix(Names::FLUTTERFLOW.button_options)?.trim_start();
    let s = Scan::new(rest);
    let open = s.eat(0, "(")? - 1;
    let close = s.close(open)?;
    if !rest[close + 1..].trim().is_empty() { return None; }
    named(&s.args(open + 1..close))
}

/// The colour a text style's expression gives, when it says one (`….override(color: X, …)`, `TextStyle(color: X)`):
/// the `color:` of its last call; else `style.color`.
fn style_color(style: &str) -> String {
    let s = Scan::new(style);
    let found = style.trim_end().strip_suffix(')').and_then(|_| {
        let close = style.trim_end().len() - 1;
        let open = (0..close).rev().find(|&o| s.code[o] && s.b[o] == b'(' && s.close(o) == Some(close))?;
        named(&s.args(open + 1..close))?.remove("color")
    });
    found.unwrap_or_else(|| {
        let simple = style.bytes().all(|c| ident_char(c) || c == b'.');
        if simple { format!("{style}.color") } else { format!("({style}).color") }
    })
}

/// `FFButtonWidget(…)` from `start` (its name) to `close` (its `)`) as the standard style's button, or None.
fn button(s: &Scan, start: usize, name_end: usize, close: usize) -> Option<String> {
    let args = named(&s.args(name_end + 1..close))?;
    if args.keys().any(|k| !["onPressed", "text", "icon", "options", "showLoadingIndicator", "key"].contains(&k.as_str())) { return None; }
    let on_pressed = args.get("onPressed")?;
    let text = args.get("text")?;
    let options = options_args(args.get("options")?)?;
    const OPTIONS: [&str; 20] = ["width", "height", "padding", "color", "textStyle", "elevation", "borderSide", "borderRadius", "iconColor", "iconPadding", "iconAlignment", "disabledColor", "disabledTextColor", "hoverColor", "hoverTextColor", "hoverBorderSide", "hoverElevation", "maxLines", "textAlign", "textOverflow"];
    if options.keys().any(|k| !OPTIONS.contains(&k.as_str())) { return None; }
    // The spinner shows while onPressed waits for something (Show Loading Indicator, on by default): Flutter's button
    // has none.
    let loading = match args.get("showLoadingIndicator").map(String::as_str) {
        Some("false") => false,
        Some("true") | None => {
            let closure = on_pressed.starts_with('(') && (on_pressed.contains("=>") || on_pressed.ends_with('}'));
            if on_pressed == "null" { false } else if !closure { return None; } else {
                let body = Scan::new(on_pressed);
                (0..on_pressed.len()).any(|i| body.word(i).is_some_and(|(_, w)| w == "await"))
            }
        }
        Some(_) => return None,
    };
    if loading { return None; }
    let o = |k: &str| options.get(k).cloned();
    // The indent of the line the button starts on.
    let line_start = s.src[..start].rfind('\n').map_or(0, |n| n + 1);
    let ind: String = s.src[line_start..start].chars().take_while(|c| c.is_whitespace()).collect();
    let text_color = o("textStyle").map(|t| style_color(&t));
    let mut style = vec![];
    if let Some(v) = o("color") { style.push(format!("backgroundColor: {v}")); }
    if let Some(v) = &text_color { style.push(format!("foregroundColor: {v}")); }
    if let Some(v) = o("disabledColor") { style.push(format!("disabledBackgroundColor: {v}")); }
    if let Some(v) = o("disabledTextColor") { style.push(format!("disabledForegroundColor: {v}")); }
    if let Some(v) = o("elevation") { style.push(format!("elevation: {v}")); }
    if let Some(v) = o("padding") { style.push(format!("padding: {v}")); }
    let radius = o("borderRadius").unwrap_or_else(|| "BorderRadius.circular(8.0)".into());
    style.push(match o("borderSide") {
        Some(side) => format!("shape: RoundedRectangleBorder(borderRadius: {radius}, side: {side})"),
        None => format!("shape: RoundedRectangleBorder(borderRadius: {radius})"),
    });
    let mut style = format!("ElevatedButton.styleFrom({})", style.join(", "));
    let hovered = |on: String, off: String| format!("WidgetStateProperty.resolveWith((states) => states.contains(WidgetState.hovered) ? {on} : {off})");
    let mut hover = vec![];
    if let Some(v) = o("hoverColor") { hover.push(format!("overlayColor: WidgetStatePropertyAll({v})")); }
    if let Some(v) = o("hoverBorderSide") { hover.push(format!("side: {}", hovered(v, o("borderSide").unwrap_or_else(|| "null".into())))); }
    if let Some(v) = o("hoverElevation") { hover.push(format!("elevation: {}", hovered(v, o("elevation").unwrap_or_else(|| "null".into())))); }
    if let Some(v) = o("hoverTextColor") { hover.push(format!("foregroundColor: {}", hovered(v, text_color.clone().unwrap_or_else(|| "null".into())))); }
    if !hover.is_empty() { style = format!("{style}.copyWith({})", hover.join(", ")); }
    let mut label = vec![text.clone()];
    if let Some(v) = o("textStyle") { label.push(format!("style: {v}")); }
    if let Some(v) = o("maxLines") { label.push(format!("maxLines: {v}")); }
    if let Some(v) = o("textAlign") { label.push(format!("textAlign: {v}")); }
    if let Some(v) = o("textOverflow") { label.push(format!("overflow: {v}")); }
    let label = format!("Text({})", label.join(", "));
    let icon = args.get("icon").map(|icon| {
        let mut icon = icon.clone();
        if let Some(color) = o("iconColor") {
            let plain_icon = icon.starts_with("Icon(") && Scan::new(&icon).close(4) == Some(icon.len() - 1) && !named(&Scan::new(&icon).args(5..icon.len() - 1)).is_some_and(|a| a.contains_key("color"));
            icon = if plain_icon { format!("{}, color: {color})", icon[..icon.len() - 1].trim_end().trim_end_matches(',')) } else { format!("IconTheme.merge(data: IconThemeData(color: {color}), child: {icon})") };
        }
        match o("iconPadding") { Some(p) => format!("Padding(padding: {p}, child: {icon})"), None => icon }
    });
    let inner = format!("{ind}    ");
    let mut lines = vec![format!("onPressed: {on_pressed}"), format!("style: {style}")];
    if let Some(key) = args.get("key") { lines.insert(0, format!("key: {key}")); }
    let call = match icon {
        Some(icon) => {
            lines.push(format!("icon: {icon}"));
            if let Some(a) = o("iconAlignment") { lines.push(format!("iconAlignment: {a}")); }
            lines.push(format!("label: {label}"));
            "ElevatedButton.icon"
        }
        None => { lines.push(format!("child: {label}")); "ElevatedButton" }
    };
    let (w, h) = (o("width"), o("height"));
    if w.is_none() && h.is_none() {
        let body: String = lines.iter().map(|l| format!("{ind}  {l},\n")).collect();
        return Some(format!("{call}(\n{body}{ind})"));
    }
    let body: String = lines.iter().map(|l| format!("{inner}{l},\n")).collect();
    let mut size = String::new();
    if let Some(w) = w { size.push_str(&format!("{ind}  width: {w},\n")); }
    if let Some(h) = h { size.push_str(&format!("{ind}  height: {h},\n")); }
    Some(format!("SizedBox(\n{size}{ind}  child: {call}(\n{body}{ind}  ),\n{ind})"))
}

// ---------------------------------------------------------------- the standard names → FlutterFlow's (the export)

/// The custom code as the export in FlutterFlow's style writes it (until phase 6): `to_standard`'s forms said back
/// with FlutterFlow's names. The lines stay the same (an error is shown at its line in the editor).
pub fn to_flutterflow(project: &Project, source: &str) -> String {
    Rewriter::new(project).to_flutterflow(source)
}

fn flutterflow_words(w: &Words, source: &str) -> String {
    let mut log = Log::default();
    let back: Vec<(String, String)> = w.paths.iter().map(|(from, to)| (to.clone(), from.clone())).collect();
    let text = imports(source, &back, &mut log);
    let (old, new) = (&Names::FLUTTERFLOW, &Names::STANDARD);
    let rename: HashMap<&str, &str> = w.rename.iter().map(|(from, to)| (to.as_str(), from.as_str())).collect();
    let by_name: HashMap<&str, &str> = w.texts().iter().map(|(key, name)| (name.as_str(), key.as_str())).collect();
    let s = Scan::new(&text);
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < text.len() {
        let Some((end, word)) = s.word(i) else {
            let c = text[i..].chars().next().unwrap();
            out.push(c);
            i += c.len_utf8();
            continue;
        };
        let member = s.after_dot(i);
        if !member && !w.declared.contains(word) {
            // `AppState.instance` → `FFAppState()`.
            if word == new.app_state {
                if let Some(after) = s.eat(end, ".instance").filter(|&e| !s.b.get(e).is_some_and(|&c| ident_char(c))) {
                    out.push_str(&format!("{}()", old.app_state));
                    i = after;
                    continue;
                }
            }
            // `context.appColors.primary` → `FlutterFlowTheme.of(context).primary`.
            let extension = s.eat(end, ".appColors.").or_else(|| s.eat(end, ".appTextStyles."));
            if let Some((m_end, m)) = extension.and_then(|at| s.word(at)) {
                out.push_str(&format!("{}.of({word}).{m}", old.theme));
                i = m_end;
                continue;
            }
            // `AppLocalizations.of(context)!.name` → `FFLocalizations.of(context).getText('key')`.
            if word == new.localizations {
                if let Some((context, after)) = s.eat(end, ".of(").and_then(|at| s.arg_then_close(at)) {
                    if let Some((m_end, m)) = s.eat(after, "!.").and_then(|at| s.word(at)) {
                        let said = if m == "localeName" { Some("languageCode".to_string()) } else { by_name.get(m).map(|key| format!("getText('{key}')")) };
                        if let Some(said) = said {
                            out.push_str(&format!("{}.of({context}).{said}", old.localizations));
                            i = m_end;
                            continue;
                        }
                    }
                }
            }
            if word == "AppLanguage" {
                out.push_str(old.localizations);
                i = end;
                continue;
            }
            if let Some(to) = rename.get(word) {
                out.push_str(to);
                i = end;
                continue;
            }
        }
        out.push_str(word);
        i = end;
    }
    out
}

// ---------------------------------------------------------------- what is left

/// A FlutterFlow name left in the custom code (`to_standard` couldn't say it with certainty, or it was written since):
/// its line (of `source`) and what to write instead.
pub fn leftovers(project: &Project, source: &str) -> Vec<(usize, String)> {
    Rewriter::new(project).leftovers(source)
}

fn leftovers_of(w: &Words, source: &str) -> Vec<(usize, String)> {
    let old = &Names::FLUTTERFLOW;
    let new = &Names::STANDARD;
    let mut found: Vec<(usize, String)> = vec![];
    let line_of = |at: usize| source[..at].matches('\n').count() + 1;
    // The imports.
    for (n, line) in source.split_inclusive('\n').enumerate() {
        let mut log = Log::default();
        let new_line = imports(line, &w.paths, &mut log);
        if new_line != line {
            if let Some((from, to, _)) = log.0.first() {
                found.push((n + 1, format!("{from} is FlutterFlow's path: write {to}.")));
            }
        }
    }
    let s = Scan::new(source);
    let uncertain: HashMap<&str, String> = [
        (old.app_state, format!("write `{}.instance` (in a widget's build, `context.watch<{0}>()`)", new.app_state)),
        (old.theme, format!("write `context.appColors.<colour>` or `context.appTextStyles.<style>` (colours: {}; `{}.of(context)` keeps the theme in a variable)", { let mut c: Vec<&String> = w.colors.iter().collect(); c.sort(); c.into_iter().take(8).map(|c| c.as_str()).collect::<Vec<_>>().join(", ") }, theme_names(new))),
        (old.localizations, format!("write `{}.of(context)!.<the text's name>` (`AppLanguage` for the language chosen while the app runs)", new.localizations)),
        (old.localizations_delegate, format!("write `{}.delegate`", new.localizations)),
        (old.button, "write `ElevatedButton(onPressed: …, style: ElevatedButton.styleFrom(…), child: Text(…))`; FFButtonWidget showed a spinner while its onPressed waited (Show Loading Indicator), show your own `CircularProgressIndicator` if you need one".to_string()),
        (old.button_options, "write the button's `style: ElevatedButton.styleFrom(backgroundColor: …, padding: …, shape: …)`".to_string()),
    ].into_iter().collect();
    let mut i = 0;
    while i < source.len() {
        let Some((end, word)) = s.word(i) else { i += source[i..].chars().next().map_or(1, char::len_utf8); continue };
        if !s.after_dot(i) && !w.declared.contains(word) {
            let advice = uncertain.get(word).cloned().or_else(|| w.rename.get(word).filter(|to| !w.declared.contains(to.as_str())).map(|to| format!("write `{to}`")));
            if let Some(advice) = advice {
                let line = line_of(i);
                if !found.iter().any(|(l, m)| *l == line && m.starts_with(&format!("`{word}`"))) {
                    found.push((line, format!("`{word}` is FlutterFlow's name: {advice}.")));
                }
            }
        }
        i = end;
    }
    found.sort_by_key(|(line, _)| *line);
    found
}

/// The leftovers of every Dart custom code file: its path in the app, the line and the message.
/// Read again only when the custom code, the pages' and components' names or the theme's change: the status bar asks
/// for the diagnostics on every frame.
pub fn project_leftovers(project: &Project) -> Vec<(String, String, usize, String)> {
    use std::hash::{Hash, Hasher};
    thread_local! {
        static LAST: std::cell::RefCell<Option<(u64, Vec<(String, String, usize, String)>)>> = const { std::cell::RefCell::new(None) };
    }
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for f in &project.custom_code { (&f.name, &f.category, &f.source).hash(&mut h); }
    project.settings.get("file_explorer.configuration").hash(&mut h);
    for p in &project.pages { p.name.hash(&mut h); }
    for c in &project.components { c.name.hash(&mut h); }
    for c in &project.theme.colors { c.name.hash(&mut h); }
    let key = h.finish();
    if let Some(found) = LAST.with(|l| l.borrow().as_ref().filter(|(k, _)| *k == key).map(|(_, v)| v.clone())) {
        return found;
    }
    let r = Rewriter::new(project);
    let mut out = vec![];
    for file in project.custom_code.iter().filter(|f| is_dart(f)) {
        for (line, message) in r.leftovers(&file.source) {
            out.push((file.name.clone(), crate::sources::source_path(file), line, message));
        }
    }
    // lib/main.dart's `main()` unlocked in the File Explorer: its lines are those of the section.
    if let Some(source) = main_source(project) {
        for (line, message) in r.leftovers(&source) {
            out.push(("main.dart".into(), crate::file_editor::MAIN.into(), line, format!("main(), its line {line}: {message}")));
        }
    }
    LAST.with(|l| *l.borrow_mut() = Some((key, out.clone())));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project() -> Project {
        let mut p = Project::blank("Rewrite");
        p.pages[0].name = "HomePage".into();
        p
    }

    #[test]
    fn the_state_the_theme_and_the_imports_say_the_standard_names() {
        let p = project();
        let src = "// Automatic FlutterFlow imports\nimport '/flutter_flow/flutter_flow_theme.dart';\nimport '/flutter_flow/flutter_flow_util.dart';\nimport '/flutter_flow/ff_builtin_enums.dart';\nimport '/pages/home_page/home_page_widget.dart';\nimport 'package:flutter/material.dart';\n\n// FFAppState() keeps the count\nFuture f(BuildContext context) async {\n  FFAppState().count = FFAppState().count + 1;\n  print('FFAppState() ${FFAppState().count}');\n  context.watch<FFAppState>();\n  final c = FlutterFlowTheme.of(context).primary;\n  final s = FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText);\n  final theme = FlutterFlowTheme.of(context);\n  final f = FlutterFlowTheme.of(context).bodyMediumFamily;\n  final x = FlutterFlowTheme.of(context).primaryFont;\n  final l = FFLocalizations.of(context).languageCode;\n  final p = ffLatLngOf(null);\n  final page = HomePageWidget();\n  final k = FFAppConstants.apiUrl;\n}\n";
        let (out, changes) = to_standard(&p, src);
        assert_eq!(out, "// Automatic FlutterFlow imports\nimport '/core/app_theme.dart';\nimport '/core/util.dart';\nimport '/core/list_scroll_direction.dart';\nimport '/pages/home_page/home_page.dart';\nimport 'package:flutter/material.dart';\n\n// FFAppState() keeps the count\nFuture f(BuildContext context) async {\n  AppState.instance.count = AppState.instance.count + 1;\n  print('FFAppState() ${AppState.instance.count}');\n  context.watch<AppState>();\n  final c = context.appColors.primary;\n  final s = context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText);\n  final theme = AppThemeNames.of(context);\n  final f = AppThemeNames.of(context).bodyMediumFamily;\n  final x = FlutterFlowTheme.of(context).primaryFont;\n  final l = AppLocalizations.of(context)!.localeName;\n  final p = latLngOf(null);\n  final page = HomePage();\n  final k = AppConstants.apiUrl;\n}\n");
        assert!(changes.contains(&"`FFAppState()` → `AppState.instance` (3)".to_string()), "{changes:?}");
        assert!(changes.contains(&"`'/flutter_flow/flutter_flow_util.dart'` → `'/core/util.dart'`".to_string()), "{changes:?}");
        // Back to FlutterFlow's names, exactly, but what was left.
        assert_eq!(to_flutterflow(&p, &out), src);
        // What was left is said, with its line.
        let left = leftovers(&p, &out);
        assert_eq!(left.len(), 1, "{left:?}");
        assert_eq!(left[0].0, 17);
        assert!(left[0].1.starts_with("`FlutterFlowTheme` is FlutterFlow's name: write `context.appColors.<colour>`"), "{left:?}");
        assert!(leftovers(&p, src).len() > 5);
    }

    #[test]
    fn a_name_the_custom_code_declares_is_kept() {
        let mut p = project();
        p.custom_code.push(crate::sources::SourceFile { name: "formatDate".into(), category: "Functions".into(), source: "String formatDate(DateTime d) {\n  return '';\n}\n".into(), ..Default::default() });
        let src = "final a = formatDate(DateTime.now());\nfinal b = ffFormatDate(DateTime.now(), 'yMd');\n";
        let (out, _) = to_standard(&p, src);
        assert_eq!(out, "final a = formatDate(DateTime.now());\nfinal b = ffFormatDate(DateTime.now(), 'yMd');\n");
        assert_eq!(to_flutterflow(&p, "final a = formatDate(x);\nfinal b = randomInt(1, 2);\n"), "final a = formatDate(x);\nfinal b = ffRandomInt(1, 2);\n");
    }

    #[test]
    fn a_text_is_said_by_its_name() {
        let mut p = project();
        let text = Node::new(Kind::Text).with(|p| *p.text_mut() = "Select Location".into());
        p.pages[0].root = Node::new(Kind::Column).kids(vec![text]);
        let key = crate::localization::sources(&p).into_iter().find(|s| s.text == "Select Location").unwrap().key;
        let src = format!("final t = FFLocalizations.of(context).getText(\n  '{key}' /* Select Location */,\n);\nfinal u = FFLocalizations.of(context).getText('missing');\nFFLocalizations.localeNotifier.value = null;\n");
        let (out, _) = to_standard(&p, &src);
        assert_eq!(out, "final t = AppLocalizations.of(context)!.selectLocation;\nfinal u = FFLocalizations.of(context).getText('missing');\nAppLanguage.localeNotifier.value = null;\n");
        assert_eq!(to_flutterflow(&p, &out), format!("final t = FFLocalizations.of(context).getText('{key}');\nfinal u = FFLocalizations.of(context).getText('missing');\nFFLocalizations.localeNotifier.value = null;\n"));
        assert_eq!(leftovers(&p, &out).iter().map(|(l, _)| *l).collect::<Vec<_>>(), vec![2]);
    }

    #[test]
    fn a_button_is_flutters_elevated_button() {
        let p = project();
        let src = "Widget b(BuildContext context) {\n  return FFButtonWidget(\n    onPressed: () {\n      print('FFButtonWidget');\n    },\n    text: 'Send',\n    icon: Icon(Icons.send, size: 15.0),\n    options: FFButtonOptions(\n      width: 120.0,\n      height: 40.0,\n      padding: EdgeInsets.all(8.0),\n      iconColor: Colors.white,\n      color: FlutterFlowTheme.of(context).primary,\n      textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Colors.white, fontSize: 14.0),\n      elevation: 3.0,\n      borderRadius: BorderRadius.circular(8.0),\n      hoverColor: Colors.red,\n    ),\n  );\n}\n";
        let (out, changes) = to_standard(&p, src);
        assert_eq!(out, "Widget b(BuildContext context) {\n  return SizedBox(\n    width: 120.0,\n    height: 40.0,\n    child: ElevatedButton.icon(\n      onPressed: () {\n      print('FFButtonWidget');\n    },\n      style: ElevatedButton.styleFrom(backgroundColor: context.appColors.primary, foregroundColor: Colors.white, elevation: 3.0, padding: EdgeInsets.all(8.0), shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0))).copyWith(overlayColor: WidgetStatePropertyAll(Colors.red)),\n      icon: Icon(Icons.send, size: 15.0, color: Colors.white),\n      label: Text('Send', style: context.appTextStyles.titleSmall.override(color: Colors.white, fontSize: 14.0)),\n    ),\n  );\n}\n");
        assert!(changes.contains(&"`FFButtonWidget(…)` → `ElevatedButton.icon(…)`".to_string()), "{changes:?}");
        assert!(leftovers(&p, &out).is_empty());
        // A button whose spinner can show stays, and is said.
        let waits = "final b = FFButtonWidget(onPressed: () async { await save(); }, text: 'Save', options: FFButtonOptions(height: 40.0));\n";
        let (out, _) = to_standard(&p, waits);
        assert_eq!(out, waits);
        let left = leftovers(&p, &out);
        assert_eq!(left.len(), 2, "{left:?}");
        assert!(left[0].1.starts_with("`FFButtonWidget` is FlutterFlow's name: write `ElevatedButton("), "{left:?}");
        // Without its spinner, it is.
        let off = "final b = FFButtonWidget(onPressed: () async { await save(); }, text: 'Save', showLoadingIndicator: false, options: FFButtonOptions(textStyle: style));\n";
        assert_eq!(to_standard(&p, off).0, "final b = ElevatedButton(\n  onPressed: () async { await save(); },\n  style: ElevatedButton.styleFrom(foregroundColor: style.color, shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0))),\n  child: Text('Save', style: style),\n);\n");
    }

    /// The test projects' custom code (VocoStar's 34 files, medica's DemoField…), as an older project file is opened:
    /// said with the standard names, then by the export in FlutterFlow's style exactly as it was (T5 unchanged), and
    /// nothing left over.
    #[test]
    fn the_test_projects_go_there_and_back() {
        let mut checked = 0;
        for f in std::fs::read_dir("golden/projects").unwrap() {
            let path = f.unwrap().path();
            if path.extension().is_none_or(|e| e != "json") { continue; }
            let text = std::fs::read_to_string(&path).unwrap();
            let raw: serde_json::Value = serde_json::from_str(&text).unwrap();
            let project = crate::model::project_from_json(&text).unwrap();
            let r = Rewriter::new(&project);
            for (i, file) in project.custom_code.iter().enumerate().filter(|(_, f)| is_dart(f)) {
                let before = raw["custom_code"][i]["source"].as_str().unwrap();
                assert_eq!(r.to_flutterflow(&file.source), before, "{}: {}", path.display(), file.name);
                checked += 1;
            }
            assert_eq!(project_leftovers(&project), vec![], "{}", path.display());
        }
        assert!(checked > 40, "{checked}");
    }

    /// VocoStar, saved in format 5: opened, its custom code says the standard names; what changed stays in the file until
    /// the editor has shown it, which then saves it without; read again, nothing changes.
    #[test]
    fn an_older_project_opens_with_the_standard_names_once() {
        let text = std::fs::read_to_string("golden/projects/vocostar.json").unwrap();
        let mut opened = crate::model::project_from_json(&text).unwrap();
        assert!(opened.code_rewrites.len() >= 30, "{}", opened.code_rewrites.len());
        // The measure of PLAN_CODE_PROPRE.md (`cargo test an_older_project_opens -- --nocapture`).
        let count = |c: &String| c.rsplit_once(" (").and_then(|(_, n)| n.trim_end_matches(')').parse::<usize>().ok()).unwrap_or(1);
        let mut by_kind: BTreeMap<String, usize> = BTreeMap::new();
        for c in opened.code_rewrites.iter().flat_map(|r| &r.changes) {
            let from = c.split(" → ").next().unwrap_or("").trim_matches('`');
            let kind = if from.starts_with('\'') { "imports".to_string() } else if from.starts_with("FlutterFlowTheme") { "FlutterFlowTheme.of(…)".into() } else { from.to_string() };
            *by_kind.entry(kind).or_default() += count(c);
        }
        eprintln!("VocoStar: {} of {} custom code files rewritten, {} changes: {by_kind:?}", opened.code_rewrites.len(), opened.custom_code.len(), by_kind.values().sum::<usize>());
        let get_me = opened.custom_code.iter().find(|f| f.name == "userGetMe").unwrap();
        assert!(get_me.source.contains("AppState.instance") && get_me.source.contains("AppConstants.") && !get_me.source.contains("FFAppState") && !get_me.source.contains("FFAppConstants"));
        assert!(get_me.source.contains("import '/core/util.dart';") && !get_me.source.contains("/flutter_flow/"));
        let chat = opened.custom_code.iter().find(|f| f.name == "SupportChatWidget").unwrap();
        assert!(chat.source.contains("final theme = AppThemeNames.of(context);"));
        let rewrite = opened.code_rewrites.iter().find(|r| r.name == "userGetMe").unwrap();
        assert!(rewrite.before.contains("FFAppState()") && rewrite.changes.iter().any(|c| c.starts_with("`FFAppState()` → `AppState.instance`")), "{:?}", rewrite.changes);
        let again = crate::model::project_from_json(&crate::model::project_to_json(&opened)).unwrap();
        assert_eq!(again, opened);
        opened.code_rewrites.clear();
        let reread = crate::model::project_from_json(&crate::model::project_to_json(&opened)).unwrap();
        assert!(reread.code_rewrites.is_empty());
        assert_eq!(reread, opened);
    }

    /// Opening it in the editor says so once, and Undo puts the old code back (whose names the diagnostics then list).
    #[test]
    fn the_editor_says_it_once_and_undo_puts_the_old_code_back() {
        let project = crate::model::project_from_json(&std::fs::read_to_string("golden/projects/medica.json").unwrap()).unwrap();
        assert_eq!(project.code_rewrites.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), vec!["DemoField"]);
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        app.open_project(project, None);
        app.no_save = true;
        assert!(app.project.code_rewrites.is_empty());
        assert_eq!(app.code_rewrite_notice.len(), 1);
        assert!(app.project.custom_code.iter().find(|f| f.name == "DemoField").unwrap().source.contains("AppState.instance"));
        // A window is laid out in its first frame and drawn from the second.
        let _ = ctx.run(egui::RawInput::default(), |ctx| crate::dialogs::code_rewrites(&mut app, ctx));
        let shown = ctx.run(egui::RawInput::default(), |ctx| crate::dialogs::code_rewrites(&mut app, ctx));
        let mut texts = vec![];
        fn walk(s: &egui::Shape, out: &mut Vec<String>) {
            match s { egui::Shape::Text(t) => out.push(t.galley.text().to_string()), egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)), _ => {} }
        }
        shown.shapes.iter().for_each(|s| walk(&s.shape, &mut texts));
        assert!(texts.iter().any(|t| t == "Custom code updated to the standard names"), "{texts:?}");
        assert!(texts.iter().any(|t| t.contains("`FFAppState()` → `AppState.instance`")), "{texts:?}");
        app.do_undo();
        app.code_rewrite_notice.clear();
        let demo = app.project.custom_code.iter().find(|f| f.name == "DemoField").unwrap();
        assert!(demo.source.contains("FFAppState()"));
        let d = crate::diagnostics::of_project(&app.project);
        assert!(d.iter().any(|d| d.severity == crate::diagnostics::Severity::Warning && d.file.as_ref().is_some_and(|(p, _)| p == "lib/custom_code/widgets/demo_field.dart") && d.message.contains("`FFAppState` is FlutterFlow's name: write `AppState.instance`")), "{d:?}");
    }

    /// lib/main.dart's `main()` unlocked in the File Explorer is the person's Dart too.
    #[test]
    fn the_unlocked_main_says_the_standard_names_too() {
        let mut p = project();
        let main = "void main() async {\n  WidgetsFlutterBinding.ensureInitialized();\n  await FFLocalizations.initialize();\n  await ffVariableServices.initialize();\n  final appState = FFAppState();\n  await appState.initializePersistedState();\n  runApp(ChangeNotifierProvider(create: (context) => appState, child: MyApp()));\n}\n";
        let mut config = crate::file_editor::configuration(&p);
        config.files.insert(crate::file_editor::MAIN.into(), crate::file_editor::FileSettings { unlocked: true, source: Some(main.into()), ..Default::default() });
        crate::file_editor::store(&mut p, &config);
        let rewritten = upgrade_project(&mut p);
        assert_eq!(rewritten.iter().map(|r| r.category.as_str()).collect::<Vec<_>>(), vec![MAIN_FILE]);
        let now = main_source(&p).unwrap();
        assert!(now.contains("  await AppLanguage.initialize();\n  await variableServices.initialize();\n  final appState = AppState.instance;\n"), "{now}");
        assert!(project_leftovers(&p).is_empty());
        // The export in FlutterFlow's style says it as it was.
        assert!(crate::codegen::main_file(&p).text.contains(main), "{}", crate::codegen::main_file(&p).text);
        let mut back = p.clone();
        put_back(&mut back, &rewritten[0]);
        assert_eq!(main_source(&back).as_deref(), Some(main));
        assert!(project_leftovers(&back).iter().any(|(_, path, _, m)| path == "lib/main.dart" && m.starts_with("main(), its line 5: `FFAppState`")), "{:?}", project_leftovers(&back));
    }

    #[test]
    fn top_level_names_are_found() {
        let src = "import 'a.dart';\n\nclass Foo extends Bar {\n  final int x = 1;\n}\n\nFuture<String> doIt(int a) async {\n  return '';\n}\nfinal counter = 0;\nenum Mode { a, b }\n// final notMe = 1;\n";
        assert_eq!(top_level_names(src), vec!["Foo", "doIt", "counter", "Mode"]);
    }
}
