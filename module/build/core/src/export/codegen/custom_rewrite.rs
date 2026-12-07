use super::standard::{parts, Part};
use super::*;

pub use crate::core::model::sources::Rewritten;
use std::collections::{BTreeMap, HashMap, HashSet};

pub const NAMES_FOR_AI: &str = "app state `AppState.instance.value` (in a widget's build `context.watch<AppState>().value`), \
theme `context.appColors.primary` and `context.appTextStyles.bodyMedium` (the theme's colour and style names in \
lowerCamelCase), texts `AppLocalizations.of(context)!.name`, buttons `ElevatedButton`, helpers without `ff` \
(`latLngOf`, `formatDate`), imports from '/core/' ('/core/util.dart', '/core/app_theme.dart'); never FFAppState, \
FlutterFlowTheme, FFLocalizations, FFButtonWidget or '/flutter_flow/'.";

pub const UNCERTAIN: [&str; 5] = ["theme", "localizations", "localizations_delegate", "button", "button_options"];

pub const LANGUAGE_MEMBERS: &[&str] = &["initialize", "localeNotifier", "supportedLocales", "parseLocale", "resolveCode", "storeLocale", "getStoredLocale", "defaultCode"];

pub fn theme_names(n: &Names) -> String {
    format!("{}Names", n.theme)
}

pub fn is_dart(file: &crate::editor::data::sources::SourceFile) -> bool {
    !crate::editor::data::sources::is_server(file)
}

pub struct Words<'a> {
    pub project: &'a Project,
    pub rename: HashMap<String, String>,
    pub paths: Vec<(String, String)>,
    pub colors: HashSet<String>,
    pub styles: HashSet<String>,
    pub state_members: HashMap<String, String>,
    pub texts: std::cell::OnceCell<BTreeMap<String, String>>,
    pub declared: HashSet<String>,
}

impl Words<'_> {
    pub fn texts(&self) -> &BTreeMap<String, String> {
        self.texts.get_or_init(|| {
            let names = crate::localization::standard_names(self.project);
            crate::localization::sources(self.project).into_iter()
                .filter(|s| crate::localization::standard_placeholders(&s.text).is_empty())
                .filter_map(|s| names.get(&s.key).map(|name| (s.key, name.clone())))
                .collect()
        })
    }
}

pub fn words(project: &Project) -> Words<'_> {
    let (old, new) = (&Names::FLUTTERFLOW, &Names::STANDARD);
    let mut rename = HashMap::new();
    for field in Names::FIELDS.iter().filter(|f| !Names::is_file_field(f) && !f.ends_with("_suffix") && !NOT_IDENTIFIERS.contains(f) && !UNCERTAIN.contains(f)) {
        let (from, to) = (old.get(field).unwrap(), new.get(field).unwrap());
        if from != to && !to.is_empty() { rename.insert(from.to_string(), to.to_string()); }
    }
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
    for field in Names::FIELDS.iter().filter(|f| Names::is_file_field(f)) {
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
    let mut state_members: HashMap<String, String> = HashMap::new();
    for v in project.app_state.iter().chain(&project.constants) {
        let orig = v.name.trim();
        let dart = camel(orig);
        if !orig.is_empty() && orig != dart && orig.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            state_members.insert(orig.to_string(), dart);
        }
    }
    Words {
        project,
        rename,
        paths,
        colors: project.theme.colors.iter().map(|c| camel(&c.name)).collect(),
        styles: project.theme.styles.iter().map(|s| camel(&s.name)).collect(),
        state_members,
        texts: std::cell::OnceCell::new(),
        declared,
    }
}

pub const NOT_IDENTIFIERS: [&str; 5] = ["support_dir", "private_prefix", "persist_prefix", "brightness_define", "product"];

pub fn top_level_names(src: &str) -> Vec<String> {
    let mut out = vec![];
    let mut code = String::with_capacity(src.len());
    for (range, part) in parts(src) {
        if part == Part::Code { code.push_str(&src[range]); } else { code.extend(src[range].chars().map(|c| if c == '\n' { '\n' } else { ' ' })); }
    }
    let mut depth = 0i32;
    for line in code.lines() {
        if depth == 0 && line.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') {
            let words: Vec<&str> = line.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '$')).filter(|w| !w.is_empty()).collect();
            if let Some(i) = words.iter().position(|w| matches!(*w, "class" | "enum" | "mixin" | "typedef" | "extension")) {
                if let Some(name) = words.get(i + 1) { out.push(name.to_string()); }
            } else if !matches!(words.first().copied(), Some("import" | "export" | "part" | "library")) {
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

pub fn ident_start(c: u8) -> bool { c.is_ascii_alphabetic() || c == b'_' }
pub fn ident_char(c: u8) -> bool { c.is_ascii_alphanumeric() || c == b'_' || c == b'$' }

pub struct Scan<'a> {
    pub src: &'a str,
    pub b: &'a [u8],
    pub code: Vec<bool>,
}

impl<'a> Scan<'a> {
    pub fn new(src: &'a str) -> Self {
        let mut code = vec![false; src.len()];
        for (range, part) in parts(src) {
            if matches!(part, Part::Code | Part::Interpolation) { code[range].iter_mut().for_each(|m| *m = true); }
        }
        Scan { src, b: src.as_bytes(), code }
    }

    pub fn word(&self, i: usize) -> Option<(usize, &'a str)> {
        if i >= self.b.len() || !self.code[i] || !ident_start(self.b[i]) { return None; }
        if i > 0 && ident_char(self.b[i - 1]) && self.code[i - 1] { return None; }
        let mut j = i;
        while j < self.b.len() && self.code[j] && ident_char(self.b[j]) { j += 1; }
        Some((j, &self.src[i..j]))
    }

    pub fn after_dot(&self, i: usize) -> bool {
        i > 0 && self.b[i - 1] == b'.' && !(i >= 3 && &self.b[i - 3..i] == b"...")
    }

    pub fn eat(&self, i: usize, s: &str) -> Option<usize> {
        let end = i + s.len();
        (end <= self.b.len() && &self.b[i..end] == s.as_bytes() && self.code[i..end].iter().all(|&c| c)).then_some(end)
    }

    pub fn arg_then_close(&self, i: usize) -> Option<(&'a str, usize)> {
        let (end, word) = self.word(i)?;
        Some((word, self.eat(end, ")")?))
    }

    pub fn close(&self, open: usize) -> Option<usize> {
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

    pub fn args(&self, range: std::ops::Range<usize>) -> Vec<String> {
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

pub fn without_comments(src: &str) -> String {
    parts(src).into_iter().filter(|(_, p)| *p != Part::Comment).map(|(r, _)| &src[r]).collect()
}

pub fn literal(text: &str) -> Option<&str> {
    let inner = text.strip_prefix('\'').and_then(|t| t.strip_suffix('\'')).or_else(|| text.strip_prefix('"').and_then(|t| t.strip_suffix('"')))?;
    (!inner.contains(['\\', '$', '\'', '"'])).then_some(inner)
}

#[derive(Default)]
pub struct Log(pub Vec<(String, String, usize)>);

impl Log {
    pub fn add(&mut self, from: &str, to: &str) {
        match self.0.iter_mut().find(|(f, t, _)| f == from && t == to) {
            Some(entry) => entry.2 += 1,
            None => self.0.push((from.into(), to.into(), 1)),
        }
    }

    pub fn lines(&self) -> Vec<String> {
        self.0.iter().map(|(from, to, n)| if *n > 1 { format!("`{from}` → `{to}` ({n})") } else { format!("`{from}` → `{to}`") }).collect()
    }
}

pub struct Rewriter<'a>(pub Words<'a>);

impl<'a> Rewriter<'a> {
    pub fn new(project: &'a Project) -> Self {
        Rewriter(words(project))
    }

    pub fn to_standard(&self, source: &str) -> (String, Vec<String>) {
        let mut log = Log::default();
        let text = header(source, &mut log);
        let text = imports(&text, &self.0.paths, &mut log);
        let text = standard_words(&self.0, &text, &mut log);
        let text = buttons(&text, &mut log);
        (text, log.lines())
    }

    pub fn leftovers(&self, source: &str) -> Vec<(usize, String)> {
        leftovers_of(&self.0, source)
    }
}

pub fn to_standard(project: &Project, source: &str) -> (String, Vec<String>) {
    Rewriter::new(project).to_standard(source)
}

pub const MAIN_FILE: &str = "File";

pub fn main_source(project: &Project) -> Option<String> {
    let settings = crate::editor::code::file_editor::configuration(project).files.remove(crate::editor::code::file_editor::MAIN)?;
    settings.source.filter(|s| settings.unlocked && !s.trim().is_empty())
}

pub fn set_main_source(project: &mut Project, source: String) {
    let mut config = crate::editor::code::file_editor::configuration(project);
    if let Some(settings) = config.files.get_mut(crate::editor::code::file_editor::MAIN) { settings.source = Some(source); }
    crate::editor::code::file_editor::store(project, &config);
}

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

pub fn put_back(project: &mut Project, r: &Rewritten) {
    if r.category == MAIN_FILE {
        set_main_source(project, r.before.clone());
    } else if let Some(f) = project.custom_code.iter_mut().find(|f| f.name == r.name && f.category == r.category) {
        f.source = r.before.clone();
    }
}

pub fn header(src: &str, log: &mut Log) -> String {
    let (old, new) = (format!("// Automatic {} imports", Names::FLUTTERFLOW.product), format!("// Automatic {} imports", Names::STANDARD.product));
    let mut out = String::with_capacity(src.len());
    for line in src.split_inclusive('\n') {
        if line.trim_end() == old {
            log.add(&old, &new);
            out.push_str(&line.replacen(&old, &new, 1));
        } else {
            out.push_str(line);
        }
    }
    out
}

pub fn imports(src: &str, paths: &[(String, String)], log: &mut Log) -> String {
    let mut out = String::with_capacity(src.len());
    for line in src.split_inclusive('\n') {
        let directive = line.trim_start().starts_with("import ") || line.trim_start().starts_with("export ");
        let quoted = line.find(['\'', '"']).and_then(|start| {
            let q = line.as_bytes()[start];
            line[start + 1..].find(q as char).map(|len| start + 1..start + 1 + len)
        });
        match quoted.filter(|_| directive) {
            Some(range) if !line[range.clone()].starts_with("dart:") => {
                let raw_uri = &line[range.clone()];
                let owned_uri: String;
                let uri = if let Some(rest) = raw_uri.strip_prefix("package:") {
                    if let Some((_, sub)) = rest.split_once('/') {
                        if ["flutter_flow/", "backend/", "custom_code/", "pages/", "components/", "core/", "app_state.dart", "app_constants.dart"].iter().any(|p| sub.starts_with(p)) {
                            owned_uri = format!("/{sub}");
                            owned_uri.as_str()
                        } else {
                            out.push_str(line);
                            continue;
                        }
                    } else {
                        out.push_str(line);
                        continue;
                    }
                } else {
                    raw_uri
                };
                let root = |at: usize| { let before = &uri[..at]; before.is_empty() || before == "/" || before.split('/').all(|p| p == ".." || p.is_empty()) && before.ends_with('/') };
                let found = paths.iter().find_map(|(from, to)| {
                    let at = uri.match_indices(from.as_str()).map(|(at, _)| at).find(|&at| root(at))?;
                    Some(format!("{}{to}{}", &uri[..at], &uri[at + from.len()..]))
                });
                match found {
                    Some(new) => {
                        log.add(&format!("'{raw_uri}'"), &format!("'{new}'"));
                        out.push_str(&format!("{}{new}{}", &line[..range.start], &line[range.end..]));
                    }
                    None if uri != raw_uri => {
                        log.add(&format!("'{raw_uri}'"), &format!("'{uri}'"));
                        out.push_str(&format!("{}{uri}{}", &line[..range.start], &line[range.end..]));
                    }
                    None => out.push_str(line),
                }
            }
            _ => out.push_str(line),
        }
    }
    out
}

pub fn standard_words(w: &Words, src: &str, log: &mut Log) -> String {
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
        if !member && (word == old.app_state || word == new.app_state) {
            if let Some(after) = s.eat(end, "()") {
                let mut target = format!("{}.instance", new.app_state);
                if let Some((m_end, m)) = s.eat(after, ".").and_then(|at| s.word(at)) {
                    if let Some(fixed) = w.state_members.get(m) {
                        target.push('.');
                        target.push_str(fixed);
                        i = put(&mut out, target, m_end, log);
                        continue;
                    }
                }
                i = put(&mut out, target, after, log);
                continue;
            }
            if let Some((m_end, m)) = s.eat(end, ".instance.").and_then(|at| s.word(at)) {
                if let Some(fixed) = w.state_members.get(m) {
                    i = put(&mut out, format!("{}.instance.{fixed}", new.app_state), m_end, log);
                    continue;
                }
            }
        }
        if !member && (word == old.app_constants || word == new.app_constants) {
            if let Some((m_end, m)) = s.eat(end, ".").and_then(|at| s.word(at)) {
                if let Some(fixed) = w.state_members.get(m) {
                    i = put(&mut out, format!("{}.{fixed}", new.app_constants), m_end, log);
                    continue;
                }
            }
        }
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
        if !member && word == "ParamType" {
            if let Some((m_end, m)) = s.eat(end, ".").and_then(|at| s.word(at)) {
                if m == old.uploaded_file {
                    i = put(&mut out, format!("ParamType.{}", new.uploaded_file), m_end, log);
                    continue;
                }
            }
        }
        match w.rename.get(word).filter(|to| !member && !w.declared.contains(word) && !w.declared.contains(to.as_str())) {
            Some(to) => { i = put(&mut out, to.clone(), end, log); }
            None => { out.push_str(word); i = end; }
        }
    }
    out
}

pub fn buttons(src: &str, log: &mut Log) -> String {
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

pub fn named(args: &[String]) -> Option<BTreeMap<String, String>> {
    let mut out = BTreeMap::new();
    for a in args {
        let (name, value) = a.split_once(':')?;
        let name = name.trim();
        if name.is_empty() || !name.bytes().all(ident_char) { return None; }
        if out.insert(name.to_string(), value.trim().to_string()).is_some() { return None; }
    }
    Some(out)
}

pub fn options_args(value: &str) -> Option<BTreeMap<String, String>> {
    let rest = value.strip_prefix(Names::FLUTTERFLOW.button_options)?.trim_start();
    let s = Scan::new(rest);
    let open = s.eat(0, "(")? - 1;
    let close = s.close(open)?;
    if !rest[close + 1..].trim().is_empty() { return None; }
    named(&s.args(open + 1..close))
}

pub fn style_color(style: &str) -> String {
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

pub fn button(s: &Scan, start: usize, name_end: usize, close: usize) -> Option<String> {
    let args = named(&s.args(name_end + 1..close))?;
    if args.keys().any(|k| !["onPressed", "text", "icon", "options", "showLoadingIndicator", "key"].contains(&k.as_str())) { return None; }
    let on_pressed = args.get("onPressed")?;
    let text = args.get("text")?;
    let options = options_args(args.get("options")?)?;
    const OPTIONS: [&str; 20] = ["width", "height", "padding", "color", "textStyle", "elevation", "borderSide", "borderRadius", "iconColor", "iconPadding", "iconAlignment", "disabledColor", "disabledTextColor", "hoverColor", "hoverTextColor", "hoverBorderSide", "hoverElevation", "maxLines", "textAlign", "textOverflow"];
    if options.keys().any(|k| !OPTIONS.contains(&k.as_str())) { return None; }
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

pub fn leftovers(project: &Project, source: &str) -> Vec<(usize, String)> {
    Rewriter::new(project).leftovers(source)
}

pub fn leftovers_of(w: &Words, source: &str) -> Vec<(usize, String)> {
    let old = &Names::FLUTTERFLOW;
    let new = &Names::STANDARD;
    let mut found: Vec<(usize, String)> = vec![];
    let line_of = |at: usize| source[..at].matches('\n').count() + 1;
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

pub fn project_leftovers(project: &Project) -> Vec<(String, String, usize, String)> {
    use std::hash::{Hash, Hasher};
    thread_local! {
        static LAST: std::cell::RefCell<Option<(u64, Vec<(String, String, usize, String)>)>> = const { std::cell::RefCell::new(None) };
    }
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for f in &project.custom_code { (&f.name, &f.category, &f.source).hash(&mut h); }
    crate::core::project_setting::file_explorer::CONFIGURATION.raw(project).hash(&mut h);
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
            out.push((file.name.clone(), crate::editor::data::sources::source_path(file), line, message));
        }
    }
    if let Some(source) = main_source(project) {
        for (line, message) in r.leftovers(&source) {
            out.push(("main.dart".into(), crate::editor::code::file_editor::MAIN.into(), line, format!("main(), its line {line}: {message}")));
        }
    }
    LAST.with(|l| *l.borrow_mut() = Some((key, out.clone())));
    out
}
