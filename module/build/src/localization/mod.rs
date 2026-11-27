//! Project text inventory and Flutter localization. Keys depend on source text, never page order.
use crate::{export::codegen::CodeFile, core::model::*};
use crate::core::project_setting as setting;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug)]
pub struct SourceText {
    pub key: String,
    pub text: String,
    pub locations: Vec<String>,
}

pub fn key(text: &str) -> String {
    let hash = text.bytes().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ b as u64).wrapping_mul(0x100000001b3)
    });
    format!("txt_{hash:016x}")
}

pub fn sources(p: &Project) -> Vec<SourceText> {
    let mut found = BTreeMap::<String, SourceText>::new();
    let mut add = |text: &str, location: String| {
        if text.trim().is_empty() || crate::editor::code::custom::decode(text).is_some() {
            return;
        }
        let id = key(text);
        found
            .entry(id.clone())
            .or_insert_with(|| SourceText {
                key: id,
                text: text.into(),
                locations: vec![],
            })
            .locations
            .push(location);
    };
    for page in &p.pages {
        if p.pages.iter().any(|p|p.drawer || p.end_drawer) {add(&page.name,format!("{} / Drawer",page.name));}
        if let Some(bar) = &page.app_bar {
            add(&bar.title, format!("{} / App Bar", page.name));
        }
        if let Some(nav) = &page.nav_item {
            add(&nav.label, format!("{} / Nav Bar", page.name));
        }
        for (text, field) in action_texts(&page.on_load) {
            add(&text, format!("{} / On Load / {field}", page.name));
        }
        for (text, field) in action_texts(&page.on_dispose) {
            add(&text, format!("{} / On Dispose / {field}", page.name));
        }
    }
    let mut visit = |root: &Node, name: &str| {
        root.walk(&mut |node| {
            use Kind::*;
            let props = &node.props;
            let location = format!("{name} / {} #{}", node.kind.label(), node.id);
            if matches!(
                node.kind,
                Text | RichTextSpan
                    | HtmlView
                    | Button
                    | Badge
                    | Tooltip
                    | CheckboxListTile
                    | SwitchListTile
                    | ListTile
                    | Expandable
                    | Markdown
                    | PlacePicker
                    | ChatPage
                    | ChatPreview
                    | ProgressBar
            ) {
                add(props.text(), format!("{location} / text"));
            }
            // A text passed to a component (VocoStar's headers and cards: translated in the original).
            // Not an icon's name passed as text (VocoStar's ButtonSettings: « fas:language:f1ab », read by an Icon).
            if node.kind == ComponentRef {
                for (name, input) in &node.inspector.component_arguments {
                    if input.variable.is_none() && input.ty == VarType::String && !names_an_icon(p, node.props.component(), name) {
                        add(&input.value, format!("{location} / {name}"));
                    }
                }
            }
            if matches!(
                node.kind,
                TextField | CheckboxListTile | SwitchListTile | ListTile | ChatPage | ChatPreview
            ) {
                add(props.label(), format!("{location} / label"));
            }
            if matches!(node.kind, TextField | DropDown) {
                add(props.hint(), format!("{location} / hint"));
            }
            if matches!(
                node.kind,
                DropDown | ChoiceChips | RadioButton | CheckboxGroup
            ) {
                // Values shown through their labels are keys, never translated (VocoStar's « fr » for « French »).
                let labelled = node.kind == DropDown && props.spec.get("option_labels").is_some_and(|v| v == "true");
                for option in props.options().iter().filter(|_| !labelled) {
                    add(option, format!("{location} / option"));
                }
            }
            // A DropDown's option labels (shown in place of its values: VocoStar's language menu).
            if node.kind == DropDown && props.spec.get("option_labels").is_some_and(|v| v == "true") {
                for label in props.spec.get("option_label_list").map(|s| s.split('\n').collect::<Vec<_>>()).unwrap_or_default() {
                    add(label, format!("{location} / option label"));
                }
            }
            for flow in &node.flows {
                for (text, field) in action_texts(&flow.actions) {
                    add(
                        &text,
                        format!("{location} / {} / {field}", flow.trigger.label()),
                    );
                }
            }
        })
    };
    for page in &p.pages {
        visit(&page.root, &page.name);
    }
    for component in &p.components {
        visit(&component.root, &format!("Component {}", component.name));
    }
    for permission in crate::setting::project_setup::permission::model::permissions(p) {
        if permission.ios.is_some() {
            add(&permission.message, format!("iOS Permission Messages / {}", permission.name));
        }
    }
    found.into_values().collect()
}

/// Whether a component's parameter gives an icon (a widget of the component binds an icon to it).
fn names_an_icon(p: &Project, component: u64, parameter: &str) -> bool {
    let Some(c) = p.component(component) else { return false };
    let mut found = false;
    c.root.walk(&mut |n| {
        found |= n.props.bindings.iter().any(|(key, b)| key.contains("icon") && b.source == crate::core::bindings::Source::ComponentParameter && b.name == parameter);
    });
    found
}

/// Unique placeholders, with whitespace normalized to match the generated runtime.
pub fn variables(text: &str) -> BTreeSet<String> {
    let mut result = BTreeSet::new();
    let mut rest = text;
    while let Some((_, after)) = rest.split_once("{{") {
        let Some((name, tail)) = after.split_once("}}") else { break };
        if !name.trim().is_empty() && !name.contains('{') {
            result.insert(name.trim().into());
        }
        rest = tail;
    }
    result
}

pub fn malformed_variables(text: &str) -> bool {
    let mut rest = text;
    while let Some((before, after)) = rest.split_once("{{") {
        if before.contains("}}") { return true; }
        let Some((name, tail)) = after.split_once("}}") else { return true };
        if name.trim().is_empty() || name.contains('{') || name.contains('}') { return true; }
        rest = tail;
    }
    rest.contains("}}")
}

#[derive(Clone, Debug, Default)]
pub struct VariableIssues {
    pub missing: Vec<String>,
    pub unexpected: Vec<String>,
    pub malformed: bool,
}
impl VariableIssues {
    pub fn any(&self) -> bool { self.malformed || !self.missing.is_empty() || !self.unexpected.is_empty() }
}
pub fn variable_issues(source: &str, translated: &str) -> VariableIssues {
    let expected = variables(source);
    let actual = variables(translated);
    VariableIssues {
        missing: expected.difference(&actual).cloned().collect(),
        unexpected: actual.difference(&expected).cloned().collect(),
        malformed: malformed_variables(translated),
    }
}

/// Check each usage independently: a variable on a different page does not bind this text.
pub fn undefined_variables(p: &Project, source: &SourceText) -> Vec<String> {
    let mut missing = BTreeSet::new();
    for location in &source.locations {
        let mut known: BTreeSet<_> = p.app_state.iter().chain(&p.constants).map(|v| v.name.clone()).collect();
        known.extend(p.env_values.iter().filter(|v| !v.private).map(|v| format!("env.{}", v.name)));
        let mut add_outputs = |actions: &[Action]| {
            crate::action::walk(actions, &mut |a| {
                if let Action::Do(call) = a {
                    if !call.disabled && !call.output.is_empty() { known.insert(call.output.clone()); }
                }
            });
        };
        let root = if let Some(page) = p.pages.iter().find(|pg| location.starts_with(&format!("{} /", pg.name))) {
            add_outputs(&page.on_load);
            add_outputs(&page.on_dispose);
            Some((&page.root, Some(page)))
        } else {
            p.components.iter().find(|c| location.starts_with(&format!("Component {} /", c.name))).map(|c| (&c.root, None))
        };
        if let Some((root, page)) = root {
            root.walk(&mut |node| { for flow in &node.flows { add_outputs(&flow.actions); } });
            if let Some(page) = page { known.extend(page.state.iter().chain(&page.params).map(|v| v.name.clone())); }
        }
        for name in variables(&source.text) {
            // env values are exact; output properties are rooted in their declared output.
            let root = name.split('.').next().unwrap_or(&name);
            if !known.contains(&name) && (root == "env" || !known.contains(root)) { missing.insert(name); }
        }
    }
    missing.into_iter().collect()
}

pub fn usable_translation(p: &Project, source: &SourceText, locale: &str) -> String {
    let translated = translation(p, source, locale);
    if translated.trim().is_empty() || variable_issues(&source.text, &translated).any() {
        source.text.clone()
    } else { translated }
}

fn action_texts(actions: &[Action]) -> Vec<(String, String)> {
    let mut texts = vec![];
    crate::action::walk(actions, &mut |action| match action {
        Action::ShowSnackBar { message, .. } => texts.push((message.clone(), "Snackbar".into())),
        Action::ShowAlertDialog { title, message } => {
            texts.push((title.clone(), "Dialog title".into()));
            texts.push((message.clone(), "Dialog message".into()));
        }
        Action::Do(call)
            if matches!(
                call.kind.as_str(),
                "confirm_dialog" | "informational_dialog"
            ) =>
        {
            for key in ["title", "message", "cancel", "confirm"] {
                texts.push((call.get(key).into(), key.into()));
            }
        }
        _ => {}
    });
    texts
}

pub fn codes(p: &Project) -> Vec<String> {
    let mut codes: Vec<_> = crate::localization::selected_languages(p)
        .iter()
        .filter_map(|r| r.first().cloned())
        .filter(|s| !s.is_empty())
        .collect();
    codes.retain(|code| {
        code.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    });
    // The original helper uses Locale.toString() keys (underscores). Accept
    // saved BCP-47 aliases from the rebuild while exporting canonical keys.
    for code in &mut codes { *code = code.replace('-', "_"); }
    let mut seen = std::collections::BTreeSet::new();
    codes.retain(|c| seen.insert(c.clone()));
    if codes.is_empty() {
        codes.push("en".into());
    }
    codes
}

pub fn translation(p: &Project, source: &SourceText, locale: &str) -> String {
    let locale = locale.replace('-', "_");
    with_translations(p, |index| {
        // The last row that names the text (by its key or its text itself) in this language, as the table keeps them.
        let by_key = index.get(&(source.key.clone(), locale.clone()));
        let by_text = index.get(&(source.text.clone(), locale.clone()));
        match (by_key, by_text) {
            (Some(a), Some(b)) => if a.0 >= b.0 { a.1.clone() } else { b.1.clone() },
            (Some(a), None) | (None, Some(a)) => a.1.clone(),
            (None, None) => String::new(),
        }
    })
}

/// The translations table (`lang.translations`) by (text or key, language): the row's place and its translation.
type TranslationIndex = std::collections::HashMap<(String, String), (usize, String)>;

thread_local! {
    /// The index of the last table read, with the table's text: an export asks for each text in each language (a
    /// marketplace template's 1 314 texts in 15 languages, 18 398 rows: the table was read again for each, and the
    /// export never finished).
    static TRANSLATIONS: std::cell::RefCell<Option<(String, std::rc::Rc<TranslationIndex>)>> = const { std::cell::RefCell::new(None) };
}

fn with_translations<T>(p: &Project, f: impl FnOnce(&TranslationIndex) -> T) -> T {
    let raw = setting::lang::TRANSLATIONS.str(p);
    let cached = TRANSLATIONS.with(|t| t.borrow().as_ref().filter(|(text, _)| text == raw).map(|(_, index)| index.clone()));
    let index = cached.unwrap_or_else(|| {
        let mut index = TranslationIndex::new();
        for (i, r) in setting::lang::TRANSLATIONS.rows(p).into_iter().enumerate() {
            if r.len() >= 3 { index.insert((r[0].clone(), r[1].replace('-', "_")), (i, r[2].clone())); }
        }
        let index = std::rc::Rc::new(index);
        TRANSLATIONS.with(|t| *t.borrow_mut() = Some((raw.to_string(), index.clone())));
        index
    });
    f(&index)
}

pub fn set_translation(p: &mut Project, key: &str, locale: &str, value: String) {
    let mut rows = setting::lang::TRANSLATIONS.rows(p);
    rows.retain(|r| !(r.len() >= 2 && r[0] == key && r[1].replace('-', "_") == locale.replace('-', "_")));
    if !value.trim().is_empty() {
        rows.push(vec![key.into(), locale.into(), value]);
    }
    setting::lang::TRANSLATIONS.set_rows(p, &rows);
}

thread_local! {
    static RUNNING: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// The language the running preview switched to (Set App Language, a Language Selector), None outside it: the
/// canvas shows its texts in it rather than in the Display Language.
pub fn set_running_language(code: Option<String>) { RUNNING.with(|r| *r.borrow_mut() = code); }

pub(crate) fn with_running_language<T>(code: String, action: impl FnOnce() -> T) -> T {
    struct Restore(Option<String>);
    impl Drop for Restore {
        fn drop(&mut self) { set_running_language(self.0.take()); }
    }

    let _restore = Restore(RUNNING.with(|running| running.replace(Some(code))));
    action()
}

/// The language the canvas shows: the running preview's, else the Display Language, else the primary one.
pub fn shown_language(p: &Project) -> String {
    RUNNING.with(|r| r.borrow().clone()).unwrap_or_else(|| {
        let default = setting::lang::DEFAULT.get(p);
        setting::lang::PREVIEW.or(p, &default)
    })
}

pub fn preview_text(p: &Project, text: &str) -> String {
    let locale = shown_language(p);
    let source = SourceText {
        key: key(text),
        text: text.into(),
        locations: vec![],
    };
    usable_translation(p, &source, &locale)
}

pub fn dart_string(text: &str) -> String {
    format!(
        "'{}'",
        text.replace('\\', "\\\\")
            .replace('\'', "\\'")
            .replace('$', "\\$")
            .replace('\n', "\\n")
            .replace('\r', "\\r")
    )
}

/// A text of the app in Dart: a string literal in a project with one language, else its translation by its name
/// (lot 4d), `AppLocalizations.of(context)!.selectLocation`, or a call with its variables' values in the order of its
/// placeholders, `AppLocalizations.of(context)!.hello(user.name.toString())`.
pub fn expression(p: &Project, text: &str) -> String {
    let n = &crate::export::codegen::Names::STANDARD;
    let literal = || crate::editor::code::custom::string_dart(text, p);
    if codes(p).len() == 1 && setting::lang::TRANSLATIONS.rows(p).is_empty() {
        return literal();
    }
    if text.is_empty() || crate::editor::code::custom::decode(text).is_some() {
        return literal();
    }
    let texts = sources(p);
    if !texts.iter().any(|s| s.text == text) {
        return literal();
    }
    let Some(name) = names_of(&texts).remove(&key(text)) else { return literal() };
    let placeholders = standard_placeholders(text);
    let getter = format!("{}.of(context)!.{name}", n.localizations);
    if placeholders.is_empty() {
        return getter;
    }
    let args: Vec<String> = placeholders.iter().map(|(variable, _)| {
        let value = crate::editor::code::custom::value_dart(&format!("{{{{{variable}}}}}"), &Default::default(), p);
        to_string_dart(&value)
    }).collect();
    // The arguments are in the order of the placeholders (their names'); a build selects the values the text names in
    // the order the text names them (crate::export::codegen::state_access::read_order).
    let order = crate::export::codegen::read_order(&crate::editor::code::custom::string_dart(text, p));
    let call = args.into_iter().fold(crate::core::dart::Call::new(&getter), crate::core::dart::Call::inline);
    order + &call.flat()
}

/// A value as a text argument: `value.toString()`, in parentheses unless it is a name (`user.name.toString()`).
fn to_string_dart(value: &str) -> String {
    // A value a build selects is a name (`count`, crate::export::codegen::state_access).
    let name = crate::export::codegen::is_build_mark(value) || !value.is_empty() && value.split('.').all(|w| !w.is_empty() && w.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'$') && !w.starts_with(|c: char| c.is_ascii_digit()));
    if name { format!("{value}.toString()") } else { format!("({value}).toString()") }
}

pub fn export_files(p: &Project) -> Vec<CodeFile> {
    let codes = codes(p);
    let mut default = setting::lang::DEFAULT.or(p, &codes[0]).replace('-', "_");
    if !codes.contains(&default) {
        default = codes[0].clone();
    }
    let texts = sources(p);
    let mut files = vec![];
    for locale in &codes {
        let mut entries = BTreeMap::new();
        for source in &texts {
            entries.insert(source.key.clone(), usable_translation(p, source, locale));
        }
        files.push(CodeFile { path: format!("lib/l10n/app_{locale}.arb"), text: standard_arb(p, locale, &entries, *locale == default) });
        // gen-l10n wants the language of a regional one (pt for pt_BR): the first regional one's texts.
        let base = locale.split('_').next().unwrap_or_default();
        if locale.contains('_') && !codes.iter().any(|c| c == base) && !files.iter().any(|f| f.path == format!("lib/l10n/app_{base}.arb")) {
            files.push(CodeFile { path: format!("lib/l10n/app_{base}.arb"), text: standard_arb(p, base, &entries, false) });
        }
        let permissions = crate::setting::project_setup::permission::model::permissions(p);
        let mut plist = BTreeMap::new();
        for permission in permissions {
            if let Some(ios_key) = permission.ios {
                let source = SourceText { key: key(&permission.message), text: permission.message, locations: vec![] };
                let quote = |s: &str| serde_json::to_string(s).unwrap();
                plist.insert(ios_key.clone(), format!("{} = {};", quote(&ios_key), quote(&usable_translation(p, &source, locale))));
            }
        }
        if !plist.is_empty() {
            files.push(CodeFile { path: format!("ios/Runner/{}.lproj/InfoPlist.strings", locale.replace('_', "-")), text: plist.into_values().collect::<Vec<_>>().join("\n") + "\n" });
        }
    }
    files.extend(standard_files(p, &codes, &default));
    files
}

// ---------------------------------------------------------------- the standard style (lot 4d)

/// The name of each text in the standard style (lot 4d, PLAN_CODE_PROPRE.md), by its key (`txt_…`): its first words
/// in lowerCamelCase (`selectLocation` for « Select Location »), unique in the project. It names the text in the .arb
/// files and in `AppLocalizations` (`AppLocalizations.of(context)!.selectLocation`).
pub fn standard_names(p: &Project) -> BTreeMap<String, String> {
    names_of(&sources(p))
}

/// The project's text whose name (`standard_names`) is `name`.
pub fn text_named(p: &Project, name: &str) -> Option<String> {
    let texts = sources(p);
    let key = names_of(&texts).into_iter().find_map(|(key, n)| (n == name).then_some(key))?;
    texts.into_iter().find(|s| s.key == key).map(|s| s.text)
}

/// `standard_names` of the project's texts (`sources`).
fn names_of(texts: &[SourceText]) -> BTreeMap<String, String> {
    let mut taken = BTreeSet::new();
    let mut out = BTreeMap::new();
    for source in texts {
        let base = text_name(&source.text);
        let mut name = base.clone();
        let mut n = 2;
        while !taken.insert(name.clone()) {
            name = format!("{base}{n}");
            n += 1;
        }
        out.insert(source.key.clone(), name);
    }
    out
}

/// A lowerCamelCase name from a text's first words (accents dropped); `text` when it has none, and a name Dart or
/// `AppLocalizations` already uses ends with `Text`.
fn text_name(text: &str) -> String {
    // A text that is mostly its variables (« {{date}} à {{time}} ») is named after them too.
    let own = remove_variables(text);
    let source = if own.chars().filter(|c| c.is_alphanumeric()).count() < 3 { text.replace(['{', '}'], " ") } else { own };
    let words: Vec<String> = fold_accents(&source)
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .take(4)
        // A word in capitals is a word (« ANNUAIRE »); another keeps its own capitals (« selectedDate »).
        .map(|w| if w.chars().any(|c| c.is_ascii_lowercase()) { w.to_string() } else { w.to_ascii_lowercase() })
        .collect();
    let mut name = String::new();
    for (i, w) in words.iter().enumerate() {
        let first = if i == 0 { w[..1].to_ascii_lowercase() } else { w[..1].to_ascii_uppercase() };
        name.push_str(&first);
        name.push_str(&w[1..]);
        if name.len() >= 32 { break; }
    }
    if name.is_empty() || name.starts_with(|c: char| c.is_ascii_digit()) { name = format!("text{}", name.get(..1).map(|c| c.to_ascii_uppercase()).unwrap_or_default() + name.get(1..).unwrap_or_default()); }
    const TAKEN: &[&str] = &["of", "delegate", "localeName", "localizationsDelegates", "supportedLocales", "hashCode", "runtimeType", "toString", "noSuchMethod",
        "abstract", "as", "assert", "async", "await", "break", "case", "catch", "class", "const", "continue", "default", "do", "dynamic", "else", "enum",
        "export", "extends", "extension", "external", "factory", "false", "final", "finally", "for", "get", "if", "implements", "import", "in", "is",
        "late", "library", "new", "null", "operator", "part", "required", "rethrow", "return", "set", "static", "super", "switch", "this", "throw",
        "true", "try", "typedef", "var", "void", "while", "with", "yield"];
    if TAKEN.contains(&name.as_str()) { name.push_str("Text"); }
    name
}

/// A text without its variables (`{{name}}`): its name says its words.
fn remove_variables(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once("{{") {
        out.push_str(before);
        out.push(' ');
        match after.split_once("}}") { Some((_, tail)) => rest = tail, None => { rest = ""; } }
    }
    out.push_str(rest);
    if out.trim().is_empty() { text.replace(['{', '}'], " ") } else { out }
}

/// The Latin letters of a text without their accents (« Réservé » → « Reserve »); other letters are dropped.
pub(crate) fn fold_accents(text: &str) -> String {
    text.chars().map(|c| match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => 'a', 'À' | 'Á' | 'Â' | 'Ã' | 'Ä' | 'Å' => 'A', 'ç' => 'c', 'Ç' => 'C',
        'è' | 'é' | 'ê' | 'ë' => 'e', 'È' | 'É' | 'Ê' | 'Ë' => 'E', 'ì' | 'í' | 'î' | 'ï' => 'i', 'Ì' | 'Í' | 'Î' | 'Ï' => 'I',
        'ñ' => 'n', 'Ñ' => 'N', 'ò' | 'ó' | 'ô' | 'õ' | 'ö' => 'o', 'Ò' | 'Ó' | 'Ô' | 'Õ' | 'Ö' => 'O', 'ù' | 'ú' | 'û' | 'ü' => 'u',
        'Ù' | 'Ú' | 'Û' | 'Ü' => 'U', 'ý' | 'ÿ' => 'y', 'Ý' => 'Y', 'œ' => 'o', 'æ' => 'a', 'ß' => 's',
        c => c,
    }).collect()
}

/// The placeholders of a text in the standard style: each variable (`{{user.name}}`) and the name gen-l10n gives its
/// argument (`userName`), in the order of `variables`.
pub fn standard_placeholders(text: &str) -> Vec<(String, String)> {
    let mut taken = BTreeSet::new();
    variables(text).into_iter().map(|variable| {
        let words: Vec<&str> = variable.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).collect();
        let mut name = String::new();
        for (i, w) in words.iter().enumerate() {
            if i == 0 { name.push_str(&w[..1].to_ascii_lowercase()); } else { name.push_str(&w[..1].to_ascii_uppercase()); }
            name.push_str(&w[1..]);
        }
        if name.is_empty() || name.starts_with(|c: char| c.is_ascii_digit()) { name = format!("value{name}"); }
        let base = name.clone();
        let mut n = 2;
        while !taken.insert(name.clone()) { name = format!("{base}{n}"); n += 1; }
        (variable, name)
    }).collect()
}

/// Whether a project's texts need ICU's escaping in the .arb files: one has a brace that isn't a variable's.
fn needs_escaping(p: &Project) -> bool {
    let codes = codes(p);
    sources(p).iter().any(|s| codes.iter().any(|c| remove_variables(&usable_translation(p, s, c)).contains(['{', '}'])) || remove_variables(&s.text).contains(['{', '}']))
}

/// A text as an ICU message of the .arb files: its variables `{name}`, with ICU's escaping when the project needs it
/// (`'` doubled, a brace quoted).
fn icu_message(text: &str, placeholders: &[(String, String)], escape: bool) -> String {
    let mut out = String::new();
    let mut rest = text;
    let quote = |s: &str| if escape { s.replace('\'', "''").replace('{', "'{'").replace('}', "'}'") } else { s.to_string() };
    while let Some((before, after)) = rest.split_once("{{") {
        let Some((name, tail)) = after.split_once("}}") else { break };
        out.push_str(&quote(before));
        match placeholders.iter().find(|(v, _)| v == name.trim()) {
            Some((_, placeholder)) => out.push_str(&format!("{{{placeholder}}}")),
            None => out.push_str(&quote(&format!("{{{{{name}}}}}"))),
        }
        rest = tail;
    }
    out.push_str(&quote(rest));
    out
}

/// A language's .arb file in the standard style: each text under its name; the template (the default language) also
/// says each text's placeholders.
fn standard_arb(p: &Project, locale: &str, entries: &BTreeMap<String, String>, template: bool) -> String {
    let names = standard_names(p);
    let escape = needs_escaping(p);
    let sources: BTreeMap<String, String> = sources(p).into_iter().map(|s| (s.key, s.text)).collect();
    let mut by_name: Vec<(&String, &String, &String)> = entries.iter().filter_map(|(key, text)| Some((names.get(key)?, text, sources.get(key)?))).collect();
    by_name.sort();
    let quote = |s: &str| serde_json::to_string(s).unwrap();
    let mut lines = vec![format!("  \"@@locale\": {}", quote(locale))];
    for (name, text, source) in by_name {
        let placeholders = standard_placeholders(source);
        lines.push(format!("  {}: {}", quote(name), quote(&icu_message(text, &placeholders, escape))));
        if template && !placeholders.is_empty() {
            let declared = placeholders.iter().map(|(_, p)| format!("      {}: {{\"type\": \"String\"}}", quote(p))).collect::<Vec<_>>().join(",\n");
            lines.push(format!("  {}: {{\n    \"placeholders\": {{\n{declared}\n    }}\n  }}", quote(&format!("@{name}"))));
        }
    }
    format!("{{\n{}\n}}\n", lines.join(",\n"))
}

/// The standard style's other files: l10n.yaml (what `flutter gen-l10n` reads) and lib/core/internationalization.dart
/// (`AppLanguage`: the language chosen at run time, and the fallback of Flutter's own texts).
fn standard_files(p: &Project, codes: &[String], default: &str) -> Vec<CodeFile> {
    let names = &crate::export::codegen::Names::STANDARD;
    let escape = if needs_escaping(p) { "use-escaping: true\n" } else { "" };
    let yaml = format!("# The app's texts: `flutter gen-l10n` (run by `flutter pub get` and each build) makes AppLocalizations\n# (lib/l10n/app_localizations.dart) from the .arb files of lib/l10n/.\narb-dir: lib/l10n\ntemplate-arb-file: app_{default}.arb\noutput-localization-file: app_localizations.dart\noutput-class: {}\n{escape}", names.localizations);
    let persist = setting::lang::PERSIST.on(p);
    let detect = setting::lang::DETECT_DEVICE.on(p);
    let mut code = names.apply(STANDARD_LANGUAGE)
        .replace("DEFAULT_LOCALE", &dart_string(default))
        .replace("LANGUAGE_CODES", &codes.iter().map(|c| dart_string(c)).collect::<Vec<_>>().join(", "));
    let start = if detect { "null" } else { "parseLocale(defaultCode)" };
    // Only the code the settings use: a constant condition would be dead code in the app.
    let (stored, read, store) = if persist { (STORED_LANGUAGE, READ_STORED_LANGUAGE, STORE_LANGUAGE) } else { ("", "", "") };
    code = code.replace("READ_STORED_LANGUAGE", read).replace("STORE_LANGUAGE", store).replace("STORED_LANGUAGE", stored);
    if persist {
        code = code.replace("START_LOCALE", &format!("saved != null ? parseLocale(resolveCode(saved)) : {start}"));
    } else {
        code = code.replace("START_LOCALE", start).replace("import 'package:shared_preferences/shared_preferences.dart';\n", "");
    }
    vec![
        CodeFile { path: "l10n.yaml".into(), text: yaml },
        CodeFile { path: names.apply("lib/«support_dir»/internationalization.dart"), text: code },
    ]
}

/// Kept between launches (Settings › Languages › Persist Language): the stored language, FlutterFlow's key read too.
const STORED_LANGUAGE: &str = r#"  static late SharedPreferences _prefs;
  static const _storageKey = '__locale_key__';

  /// Keeps the language chosen for the next launches.
  static Future<bool> storeLocale(String code) => _prefs.setString(_storageKey, code);

  /// The language kept from the last launch (under its older key `ff_language` too).
  static Locale? getStoredLocale() {
    final code = _prefs.getString(_storageKey) ?? _prefs.getString('ff_language');
    return code != null && code.isNotEmpty ? parseLocale(code) : null;
  }

"#;
const READ_STORED_LANGUAGE: &str = "    _prefs = await SharedPreferences.getInstance();\n    final saved = getStoredLocale();\n";
const STORE_LANGUAGE: &str = "  await AppLanguage.storeLocale(code);\n";

const STANDARD_LANGUAGE: &str = r#"import 'package:flutter/cupertino.dart';
import 'package:flutter/material.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:shared_preferences/shared_preferences.dart';

/// The app's language, which the app can change while it runs (Set App Language, a Language Selector).
///
/// The texts themselves are Flutter's localizations: `flutter gen-l10n` makes `«localizations»`
/// (lib/l10n/app_localizations.dart) from the .arb files of lib/l10n/, and a widget reads one with
/// `«localizations».of(context)!.hello`.
abstract final class AppLanguage {
  /// The project's default language.
  static const defaultCode = DEFAULT_LOCALE;

  /// The project's languages, in its order (Settings › Languages).
  static const List<String> codes = [LANGUAGE_CODES];

  /// The language chosen in the app; null: the device's.
  static final localeNotifier = ValueNotifier<Locale?>(null);

  static List<Locale> get supportedLocales => codes.map(parseLocale).toList();

  /// `pt_BR` as a Locale.
  static Locale parseLocale(String code) {
    final parts = code.replaceAll('-', '_').split('_');
    return Locale.fromSubtags(languageCode: parts[0], scriptCode: parts.length > 1 && parts[1].length == 4 ? parts[1] : null, countryCode: parts.length > 1 && parts.last.length != 4 ? parts.last : null);
  }

  /// The project's language for `locale`: the same one, else one of its language, else the default.
  static String resolveCode(Locale? locale) {
    final code = locale?.toString() ?? defaultCode;
    if (codes.contains(code)) return code;
    return codes.firstWhere((key) => key.split('_').first == locale?.languageCode, orElse: () => defaultCode);
  }

STORED_LANGUAGE  /// The language at start (main.dart).
  static Future<void> initialize() async {
READ_STORED_LANGUAGE    localeNotifier.value = START_LOCALE;
  }
}

/// Changes the app's language (Set App Language, a Language Selector).
Future<void> setAppLanguage(BuildContext context, String language) async {
  final code = AppLanguage.resolveCode(AppLanguage.parseLocale(language));
  AppLanguage.localeNotifier.value = AppLanguage.parseLocale(code);
STORE_LANGUAGE}

// Flutter's own texts (a date picker's, a text field's menu) in English when it has none in the app's language.
class «material_delegate» extends LocalizationsDelegate<MaterialLocalizations> {
  const «material_delegate»();
  @override
  bool isSupported(Locale locale) => true;
  @override
  Future<MaterialLocalizations> load(Locale locale) => GlobalMaterialLocalizations.delegate.load(GlobalMaterialLocalizations.delegate.isSupported(locale) ? locale : const Locale('en'));
  @override
  bool shouldReload(«material_delegate» old) => false;
}

class «cupertino_delegate» extends LocalizationsDelegate<CupertinoLocalizations> {
  const «cupertino_delegate»();
  @override
  bool isSupported(Locale locale) => true;
  @override
  Future<CupertinoLocalizations> load(Locale locale) => GlobalCupertinoLocalizations.delegate.load(GlobalCupertinoLocalizations.delegate.isSupported(locale) ? locale : const Locale('en'));
  @override
  bool shouldReload(«cupertino_delegate» old) => false;
}

class «widgets_delegate» extends LocalizationsDelegate<WidgetsLocalizations> {
  const «widgets_delegate»();
  @override
  bool isSupported(Locale locale) => true;
  @override
  Future<WidgetsLocalizations> load(Locale locale) => GlobalWidgetsLocalizations.delegate.load(GlobalWidgetsLocalizations.delegate.isSupported(locale) ? locale : const Locale('en'));
  @override
  bool shouldReload(«widgets_delegate» old) => false;
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_texts_are_named_after_their_words() {
        assert_eq!(text_name("Select Location"), "selectLocation");
        assert_eq!(text_name("ANNUAIRE MÉDICAL"), "annuaireMedical");
        assert_eq!(text_name("{{selectedDate}} à {{selectedTime}}"), "selectedDateASelectedTime");
        assert_eq!(text_name("50%"), "text50");
        assert_eq!(text_name("class"), "classText");
        let placeholders = standard_placeholders("Hi {{user.name}}");
        assert_eq!(placeholders, vec![("user.name".to_string(), "userName".to_string())]);
        assert_eq!(icu_message("Hi {{user.name}} l'{x}", &placeholders, true), "Hi {userName} l'''{'x'}'");
        assert_eq!(icu_message("Hi {{user.name}} l'x", &placeholders, false), "Hi {userName} l'x");
    }

    #[test]
    fn the_standard_style_exports_gen_l10n_files() {
        let mut p = Project::blank("Langues");
        setting::lang::LIST.set_rows(&mut p, &[vec!["en".into()], vec!["pt_BR".into()]]);
        setting::lang::PERSIST.set(&mut p, true);
        let files = export_files(&p);
        let path = |f: &str| files.iter().find(|x| x.path == f).map(|x| x.text.clone()).unwrap_or_default();
        assert!(path("l10n.yaml").contains("template-arb-file: app_en.arb\n"), "{}", path("l10n.yaml"));
        assert!(path("lib/l10n/app_pt.arb").starts_with("{\n  \"@@locale\": \"pt\""), "gen-l10n wants pt for pt_BR");
        let language = path("lib/core/internationalization.dart");
        assert!(language.contains("static const List<String> codes = ['en', 'pt_BR'];") && language.contains("  await AppLanguage.storeLocale(code);\n"), "{language}");
        assert!(!language.contains("STORE") && !language.contains("getText"), "{language}");
    }
    #[test]
    fn variable_diagnostics_preserve_saved_text_and_protect_export() {
        let mut p = crate::localization::translation_editor::review_project();
        let sources = sources(&p);
        let source = sources.iter().find(|s| s.text == "Welcome {{name}}").unwrap();
        assert_eq!(variable_issues(&source.text,"Bienvenue").missing, ["name"]);
        assert_eq!(usable_translation(&p,source,"fr"),source.text);
        assert_eq!(translation(&p,source,"fr"),"Bienvenue");
        let bad = variable_issues(&source.text,"Bonjour {{nom}} {{broken");
        assert_eq!(bad.missing,["name"]);
        assert_eq!(bad.unexpected,["nom"]);
        assert!(bad.malformed);
        assert!(malformed_variables("Hello {{}}"));
        assert!(malformed_variables("Hello }}"));
        assert!(!variable_issues(&source.text,"Bonjour {{ name }} {{name}}").any());
        set_translation(&mut p,&source.key,"fr","Bonjour {{ name }}".into());
        assert_eq!(usable_translation(&p,source,"fr"),"Bonjour {{ name }}");
        // Text must be in the inventory to generate localization; repeated tokens use a single binding.
        p.pages[0].root.children.push(Node::new(Kind::Text).with(|props|*props.text_mut()="Hello {{name}} {{name}}".into()));
        let code = expression(&p,"Hello {{name}} {{name}}");
        assert_eq!(code.matches(".toString()").count(),1,"{code}");
        let unknown = sources.iter().find(|s|s.text.contains("bookingCode")).unwrap();
        assert_eq!(undefined_variables(&p,unknown),["bookingCode"]);
        p.pages[0].state.push(Variable::new("bookingCode",VarType::String,"AB12"));
        assert!(undefined_variables(&p,unknown).is_empty());
        p.pages.push(Page::new("OtherPage"));
        p.pages[1].root = Node::new(Kind::Text).with(|props|*props.text_mut()=unknown.text.clone());
        let both = super::sources(&p).into_iter().find(|s|s.text==unknown.text).unwrap();
        assert_eq!(undefined_variables(&p,&both),["bookingCode"]);
        let files = export_files(&p);
        let fr = &files.iter().find(|f|f.path.ends_with("app_fr.arb")).unwrap().text;
        assert!(fr.contains("Bonjour {name}"), "{fr}");
        // Reproducible Flutter fixture: broken saved translation, valid variable text and language switching.
        let mut runtime = crate::localization::translation_editor::review_project();
        runtime.package_name = "translation_review".into();
        runtime.app_state.push(Variable::new("bookingCode",VarType::String,"AB12"));
        runtime.pages[0].root.children.push(Node::new(Kind::LanguageSelector));
        setting::lang::DEFAULT.set(&mut runtime,"fr");
        setting::lang::DETECT_DEVICE.set(&mut runtime,false);
        setting::perm::on("Camera").set(&mut runtime,true);
        let path = crate::repo::root().join("target/translations-runtime-project.json");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path,serde_json::to_string_pretty(&runtime).unwrap()).unwrap();
    }

    #[test]
    fn enabled_permission_messages_join_inventory_and_localized_platform_export() {
        let mut p = Project::blank("Permissions");
        setting::lang::LIST.set_rows(&mut p,&[vec!["en".into()],vec!["fr".into()]]);
        setting::perm::on("Camera").set(&mut p,true);
        setting::perm::message("Camera").set(&mut p,"Allow camera access");
        let source = sources(&p).into_iter().find(|s|s.text=="Allow camera access").unwrap();
        assert!(source.locations[0].starts_with("iOS Permission Messages /"));
        set_translation(&mut p,&source.key,"fr","Autoriser l’accès à la caméra".into());
        let files = export_files(&p);
        let strings = &files.iter().find(|f|f.path=="ios/Runner/fr.lproj/InfoPlist.strings").unwrap().text;
        assert!(strings.contains("NSCameraUsageDescription"));
        assert!(strings.contains("Autoriser l’accès à la caméra"));
    }

    #[test]
    fn saved_locale_aliases_keep_order_and_translations_when_exported() {
        let mut p = crate::core::model::Project::blank("Locale aliases");
        setting::lang::LIST.set_rows(&mut p, &[
            vec!["fr-CA".into()], vec!["en".into()], vec!["fr_CA".into()],
        ]);
        setting::lang::DEFAULT.set(&mut p, "fr-CA");
        let source = super::sources(&p).into_iter().next().unwrap();
        setting::lang::TRANSLATIONS.set_rows(&mut p, &[
            vec![source.key.clone(), "fr-CA".into(), "Texte enregistré".into()],
        ]);
        assert_eq!(super::codes(&p), ["fr_CA", "en"]);
        assert_eq!(super::translation(&p, &source, "fr_CA"), "Texte enregistré");
        let exported = super::export_files(&p);
        let arb = exported.iter().find(|f| f.path.ends_with("app_fr_CA.arb")).unwrap();
        let values: serde_json::Value = serde_json::from_str(&arb.text).unwrap();
        // Each text under its name (lot 4d).
        assert_eq!(values[&super::standard_names(&p)[&source.key]], "Texte enregistré");
        assert_eq!(values["@@locale"], "fr_CA");
        // Updating through either spelling replaces the same saved translation.
        super::set_translation(&mut p, &source.key, "fr_CA", "Nouveau texte".into());
        assert_eq!(setting::lang::TRANSLATIONS.rows(&p).len(), 1);
        assert_eq!(super::translation(&p, &source, "fr-CA"), "Nouveau texte");
    }
}

pub(crate) fn selected_languages(p: &Project) -> Vec<Vec<String>> {
    use crate::core::project_setting::lang;
    if lang::LIST.is_set(p) {
        lang::LIST.rows(p)
    } else if lang::DEFAULT.is_set(p) {
        let code = lang::DEFAULT.get(p);
        let name = crate::localization::languages::CATALOG.iter().find(|(c, _)| *c == code)
            .map(|(_, n)| n.to_string()).unwrap_or_else(|| code.clone());
        vec![vec![code, name]]
    } else {
        vec![]
    }
}

#[cfg(test)]
mod selected_language_tests {
    use super::*;
    use crate::core::project_setting::lang;

    #[test]
    fn languages_preserve_saved_and_custom_locales() {
        let mut p = Project::blank("Languages");
        assert!(selected_languages(&p).is_empty());
        lang::DEFAULT.set(&mut p, "fr");
        assert_eq!(selected_languages(&p)[0][0], "fr");
        let saved = vec![vec!["fr".into(), "Français".into()], vec!["gsw_CH".into(), "Swiss German".into()]];
        lang::LIST.set_rows(&mut p, &saved);
        assert_eq!(selected_languages(&p), saved);
        let json = serde_json::to_string(&p).unwrap();
        let loaded: Project = serde_json::from_str(&json).unwrap();
        assert_eq!(selected_languages(&loaded), saved);
        let codes: std::collections::HashSet<_> = crate::localization::languages::CATALOG.iter().map(|(c, _)| *c).collect();
        assert_eq!(codes.len(), crate::localization::languages::CATALOG.len());
        assert_eq!(codes.iter().filter(|c| c.len() == 2).count(), 184);
        for code in ["fr", "ar", "hi", "sw", "zu", "zh_Hans", "zh_Hant", "pt_BR", "fil"] {
            assert!(codes.contains(code));
        }
    }
}

pub mod languages;
pub mod page;
pub mod translation_editor;
