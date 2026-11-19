//! Project text inventory and Flutter localization. Keys depend on source text, never page order.
use crate::{codegen::CodeFile, model::*};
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
        if text.trim().is_empty() || crate::custom::decode(text).is_some() {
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
    for permission in crate::project_settings::permissions(p) {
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
        found |= n.props.bindings.iter().any(|(key, b)| key.contains("icon") && b.source == crate::bindings::Source::ComponentParameter && b.name == parameter);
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
            crate::actions::walk(actions, &mut |a| {
                if let Action::Do(call) = a {
                    if !call.disabled && !call.output.is_empty() { known.insert(call.output.clone()); }
                }
            });
        };
        let root = if let Some(page) = p.pages.iter().find(|pg| location.starts_with(&format!("{} /", pg.name))) {
            add_outputs(&page.on_load);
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
    crate::actions::walk(actions, &mut |action| match action {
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
    let mut codes: Vec<_> = crate::settings::selected_languages(p)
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
    crate::settings::rows(p, "lang.translations")
        .iter()
        .rev()
        .find(|r| r.len() >= 3 && (r[0] == source.key || r[0] == source.text) && r[1].replace('-', "_") == locale.replace('-', "_"))
        .map(|r| r[2].clone())
        .unwrap_or_default()
}

pub fn set_translation(p: &mut Project, key: &str, locale: &str, value: String) {
    let mut rows = crate::settings::rows(p, "lang.translations");
    rows.retain(|r| !(r.len() >= 2 && r[0] == key && r[1].replace('-', "_") == locale.replace('-', "_")));
    if !value.trim().is_empty() {
        rows.push(vec![key.into(), locale.into(), value]);
    }
    crate::settings::set_rows(p, "lang.translations", &rows);
}

thread_local! {
    static RUNNING: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// The language the running preview switched to (Set App Language, a Language Selector), None outside it: the
/// canvas shows its texts in it rather than in the Display Language.
pub fn set_running_language(code: Option<String>) { RUNNING.with(|r| *r.borrow_mut() = code); }

/// The language the canvas shows: the running preview's, else the Display Language, else the primary one.
pub fn shown_language(p: &Project) -> String {
    RUNNING.with(|r| r.borrow().clone()).unwrap_or_else(|| {
        let default = crate::settings::get(p, "lang.default", "en");
        crate::settings::get(p, "lang.preview", &default)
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

pub fn expression(p: &Project, text: &str) -> String {
    let n = crate::codegen::Names::of(p);
    let fallback = crate::custom::string_dart(text, p);
    if codes(p).len() == 1 && crate::settings::rows(p, "lang.translations").is_empty() {
        return fallback;
    }
    if text.is_empty() || crate::custom::decode(text).is_some() {
        return fallback;
    }
    if !sources(p).iter().any(|s| s.text == text) {
        return fallback;
    }
    let mut vars = vec![];
    for name in variables(text) {
        let expression =
            crate::custom::value_dart(&format!("{{{{{name}}}}}"), &Default::default(), p);
        vars.push(format!("{}: ({expression}).toString()", dart_string(&name)));
    }
    format!(
        "{localizations}.of(context).getText({}, fallback: {fallback}, variables: {{{}}})",
        dart_string(&key(text)),
        vars.join(", "),
        localizations = n.localizations,
    )
}

pub fn export_files(p: &Project) -> Vec<CodeFile> {
    let names = crate::codegen::Names::of(p);
    let codes = codes(p);
    let mut default = crate::settings::get(p, "lang.default", &codes[0]).replace('-', "_");
    if !codes.contains(&default) {
        default = codes[0].clone();
    }
    let texts = sources(p);
    let mut catalog = BTreeMap::<String, BTreeMap<String, String>>::new();
    let mut files = vec![];
    for locale in &codes {
        let mut entries = BTreeMap::new();
        for source in &texts {
            entries.insert(source.key.clone(), usable_translation(p, source, locale));
        }
        if names.is_standard() {
            files.push(CodeFile { path: format!("lib/l10n/app_{locale}.arb"), text: standard_arb(p, locale, &entries, *locale == default) });
            // gen-l10n wants the language of a regional one (pt for pt_BR): the first regional one's texts.
            let base = locale.split('_').next().unwrap_or_default();
            if locale.contains('_') && !codes.iter().any(|c| c == base) && !files.iter().any(|f| f.path == format!("lib/l10n/app_{base}.arb")) {
                files.push(CodeFile { path: format!("lib/l10n/app_{base}.arb"), text: standard_arb(p, base, &entries, false) });
            }
        } else {
        let mut arb = serde_json::to_value(&entries).unwrap();
        arb.as_object_mut()
            .unwrap()
            .insert("@@locale".into(), locale.clone().into());
        files.push(CodeFile {
            path: format!("lib/l10n/app_{locale}.arb"),
            text: serde_json::to_string_pretty(&arb).unwrap(),
        });
        }
        catalog.insert(locale.clone(), entries);
        let permissions = crate::project_settings::permissions(p);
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
    if names.is_standard() {
        files.extend(standard_files(p, &codes, &default));
        return files;
    }
    let data = serde_json::to_string(&catalog).unwrap();
    let mut code = names.apply(LOCALIZATION)
        .replace("CATALOG_JSON", &dart_string(&data))
        .replace("DEFAULT_LOCALE", &dart_string(&default))
        .replace("LANGUAGE_CODES", &serde_json::to_string(&codes).unwrap());
    // Original generator fragments at App ARM64 0x4147950 and 0x3f7a4a0:
    // named nullable texts, indexed in project language order, then ?? ''.
    let parameters: Vec<_> = codes.iter().map(|code| {
        let id = code.replace('-', "_");
        if id.starts_with(|c: char| c.is_ascii_digit()) { format!("lang_{id}Text") }
        else { format!("{id}Text") }
    }).collect();
    let mut unique = std::collections::BTreeSet::new();
    let declaration = parameters.iter().filter(|name| unique.insert((*name).clone()))
        .map(|name| format!("String? {name} = ''")).collect::<Vec<_>>().join(", ");
    code = code.replace("VARIABLE_TEXT_PARAMETERS", &declaration)
        .replace("VARIABLE_TEXT_VALUES", &parameters.join(", "));
    // The language kept between launches, and the one at start: only the code the settings use (a constant condition
    // would be dead code in the app).
    let persist = crate::settings::get(p, "lang.persist", "false") == "true";
    if !persist {
        code = code.replace("    // Migration preserves projects exported by this rebuild before the native trace.\n    if (PERSIST_LANGUAGE && getStoredLocale() == null) {\n      final legacy = _prefs.getString('ff_language');\n      if (legacy != null && legacy.isNotEmpty) { await storeLocale(legacy); }\n    }\n", "")
            .replace("    final saved = PERSIST_LANGUAGE ? getStoredLocale() : null;\n    localeNotifier.value = saved != null ? parseLocale(resolveCode(saved)) : (DETECT_LANGUAGE ? null : parseLocale(defaultCode));", "    localeNotifier.value = DETECT_LANGUAGE ? null : parseLocale(defaultCode);")
            .replace(&names.apply("  if (PERSIST_LANGUAGE) { await «localizations».storeLocale(code); }\n"), "");
    } else {
        code = code.replace("if (PERSIST_LANGUAGE && getStoredLocale() == null) {", "if (getStoredLocale() == null) {")
            .replace("final saved = PERSIST_LANGUAGE ? getStoredLocale() : null;", "final saved = getStoredLocale();")
            .replace(&names.apply("  if (PERSIST_LANGUAGE) { await «localizations».storeLocale(code); }"), &names.apply("  await «localizations».storeLocale(code);"));
    }
    // The device's language (null: Flutter picks it), else the project's default.
    let start = if crate::settings::get(p, "lang.detect_device", "true") == "true" { "null" } else { "parseLocale(defaultCode)" };
    code = code.replace("(DETECT_LANGUAGE ? null : parseLocale(defaultCode))", start).replace("DETECT_LANGUAGE ? null : parseLocale(defaultCode)", start);
    code = code.replace(
        "PERSIST_LANGUAGE",
        if crate::settings::get(p, "lang.persist", "false") == "true" {
            "true"
        } else {
            "false"
        },
    );
    code = code.replace(
        "DETECT_LANGUAGE",
        if crate::settings::get(p, "lang.detect_device", "true") == "true" {
            "true"
        } else {
            "false"
        },
    );
    files.push(CodeFile {
        path: names.apply("lib/«support_dir»/internationalization.dart"),
        text: code,
    });
    files
}

// ---------------------------------------------------------------- the standard style (lot 4d)

/// The name of each text in the standard style (lot 4d, PLAN_CODE_PROPRE.md), by its key (`txt_…`): its first words
/// in lowerCamelCase (`selectLocation` for « Select Location »), unique in the project. It names the text in the .arb
/// files and in `AppLocalizations` (`AppLocalizations.of(context)!.selectLocation`).
pub fn standard_names(p: &Project) -> BTreeMap<String, String> {
    let mut taken = BTreeSet::new();
    let mut out = BTreeMap::new();
    for source in sources(p) {
        let base = text_name(&source.text);
        let mut name = base.clone();
        let mut n = 2;
        while !taken.insert(name.clone()) {
            name = format!("{base}{n}");
            n += 1;
        }
        out.insert(source.key, name);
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
    let names = crate::codegen::Names::of(p);
    let escape = if needs_escaping(p) { "use-escaping: true\n" } else { "" };
    let yaml = format!("# The app's texts: `flutter gen-l10n` (run by `flutter pub get` and each build) makes AppLocalizations\n# (lib/l10n/app_localizations.dart) from the .arb files of lib/l10n/.\narb-dir: lib/l10n\ntemplate-arb-file: app_{default}.arb\noutput-localization-file: app_localizations.dart\noutput-class: {}\n{escape}", names.localizations);
    let persist = crate::settings::get(p, "lang.persist", "false") == "true";
    let detect = crate::settings::get(p, "lang.detect_device", "true") == "true";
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

const LOCALIZATION: &str = r#"import 'dart:convert';
import 'package:flutter/material.dart';
import 'package:flutter/cupertino.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:shared_preferences/shared_preferences.dart';

// Original generator template, App ARM64 0x45bbde0 (key at 0x45bbeb5).
const _kLocaleStorageKey = '__locale_key__';

class «localizations» {
  «localizations»(this.locale);
  final Locale locale;
  static const defaultCode = DEFAULT_LOCALE;
  static final Map<String, dynamic> _catalog = jsonDecode(CATALOG_JSON);
  static const List<String> _languageCodes = LANGUAGE_CODES;
  static final localeNotifier = ValueNotifier<Locale?>(null);
  static late SharedPreferences _prefs;
  static List<String> languages() => List.of(_languageCodes);
  String get languageCode => locale.toString();
  String? get languageShortCode => _languagesWithShortCode.contains(languageCode) ? '${languageCode}_short' : null;
  int get languageIndex => languages().contains(languageCode) ? languages().indexOf(languageCode) : 0;
  String getVariableText({VARIABLE_TEXT_PARAMETERS}) => [VARIABLE_TEXT_VALUES][languageIndex] ?? '';
  // Preserve the exact set found at App ARM64 0x3f7a4a0, including 'gr'.
  static const Set<String> _languagesWithShortCode = {
    'ar', 'az', 'ca', 'cs', 'da', 'de', 'dv', 'en', 'es', 'et',
    'fi', 'fr', 'gr', 'he', 'hi', 'hu', 'it', 'km', 'ku', 'mn',
    'ms', 'no', 'pt', 'ro', 'ru', 'rw', 'sv', 'th', 'uk', 'vi',
  };
  static Future<bool> storeLocale(String locale) => _prefs.setString(_kLocaleStorageKey, locale);
  static Locale? getStoredLocale() {
    final locale = _prefs.getString(_kLocaleStorageKey);
    return locale != null && locale.isNotEmpty ? createLocale(locale) : null;
  }
  static Locale parseLocale(String code) {
    final parts = code.replaceAll('-', '_').split('_');
    return Locale.fromSubtags(languageCode: parts[0], scriptCode: parts.length > 1 && parts[1].length == 4 ? parts[1] : null, countryCode: parts.length > 1 && parts.last.length != 4 ? parts.last : null);
  }
  static List<Locale> get supportedLocales => languages().map(parseLocale).toList();
  static String resolveCode(Locale? locale) {
    final code = locale?.toString() ?? defaultCode;
    if (_catalog.containsKey(code)) return code;
    return languages().firstWhere((key) => key.split('_').first == locale?.languageCode, orElse: () => defaultCode);
  }
  static Future<void> initialize() async {
    _prefs = await SharedPreferences.getInstance();
    // Migration preserves projects exported by this rebuild before the native trace.
    if (PERSIST_LANGUAGE && getStoredLocale() == null) {
      final legacy = _prefs.getString('ff_language');
      if (legacy != null && legacy.isNotEmpty) { await storeLocale(legacy); }
    }
    final saved = PERSIST_LANGUAGE ? getStoredLocale() : null;
    localeNotifier.value = saved != null ? parseLocale(resolveCode(saved)) : (DETECT_LANGUAGE ? null : parseLocale(defaultCode));
  }
  static «localizations» of(BuildContext context) => Localizations.of<«localizations»>(context, «localizations») ?? «localizations»(parseLocale(defaultCode));
  static const delegate = «localizations_delegate»();
  String getText(String key, {String fallback = '', Map<String, String> variables = const {}}) {
    String text = (_catalog[locale.toString()]?[key] ?? fallback).toString();
    for (final entry in variables.entries) { text = text.replaceAll(RegExp(r'\{\{\s*' + RegExp.escape(entry.key) + r'\s*\}\}'), entry.value); }
    return text;
  }
}

Future<void> setAppLanguage(BuildContext context, String language) async {
  final code = «localizations».resolveCode(«localizations».parseLocale(language));
  «localizations».localeNotifier.value = «localizations».parseLocale(code);
  if (PERSIST_LANGUAGE) { await «localizations».storeLocale(code); }
}

// Original public helper at App ARM64 0x3f7a4a0. The rebuild's parseLocale
// above additionally supports region tags for its language selector.
Locale createLocale(String language) => language.contains('_')
    ? Locale.fromSubtags(languageCode: language.split('_').first, scriptCode: language.split('_').last)
    : Locale(language);

// Framework controls fall back to English when a selected app language has no SDK translation.
class «material_delegate» extends LocalizationsDelegate<MaterialLocalizations> {
  const «material_delegate»();
  @override bool isSupported(Locale locale) => true;
  @override Future<MaterialLocalizations> load(Locale locale) => GlobalMaterialLocalizations.delegate.load(GlobalMaterialLocalizations.delegate.isSupported(locale) ? locale : const Locale('en'));
  @override bool shouldReload(«material_delegate» old) => false;
}
class «cupertino_delegate» extends LocalizationsDelegate<CupertinoLocalizations> {
  const «cupertino_delegate»();
  @override bool isSupported(Locale locale) => true;
  @override Future<CupertinoLocalizations> load(Locale locale) => GlobalCupertinoLocalizations.delegate.load(GlobalCupertinoLocalizations.delegate.isSupported(locale) ? locale : const Locale('en'));
  @override bool shouldReload(«cupertino_delegate» old) => false;
}
class «widgets_delegate» extends LocalizationsDelegate<WidgetsLocalizations> {
  const «widgets_delegate»();
  @override bool isSupported(Locale locale) => true;
  @override Future<WidgetsLocalizations> load(Locale locale) => GlobalWidgetsLocalizations.delegate.load(GlobalWidgetsLocalizations.delegate.isSupported(locale) ? locale : const Locale('en'));
  @override bool shouldReload(«widgets_delegate» old) => false;
}
// Original public delegate APIs and support check, App ARM64 0x3f7a4a0.
bool _isSupportedLocale(Locale locale) {
  final language = locale.toString();
  return «localizations».languages().contains(language.endsWith('_') ? language.substring(0, language.length - 1) : language);
}
class FallbackMaterialLocalizationDelegate extends LocalizationsDelegate<MaterialLocalizations> {
  const FallbackMaterialLocalizationDelegate();
  @override bool isSupported(Locale locale) => _isSupportedLocale(locale);
  @override Future<MaterialLocalizations> load(Locale locale) => SynchronousFuture<MaterialLocalizations>(const DefaultMaterialLocalizations());
  @override bool shouldReload(FallbackMaterialLocalizationDelegate old) => false;
}
class FallbackCupertinoLocalizationDelegate extends LocalizationsDelegate<CupertinoLocalizations> {
  const FallbackCupertinoLocalizationDelegate();
  @override bool isSupported(Locale locale) => _isSupportedLocale(locale);
  @override Future<CupertinoLocalizations> load(Locale locale) => SynchronousFuture<CupertinoLocalizations>(const DefaultCupertinoLocalizations());
  @override bool shouldReload(FallbackCupertinoLocalizationDelegate old) => false;
}
class «localizations_delegate» extends LocalizationsDelegate<«localizations»> {
  const «localizations_delegate»();
  @override bool isSupported(Locale locale) => _isSupportedLocale(locale);
  @override Future<«localizations»> load(Locale locale) => SynchronousFuture<«localizations»>(«localizations»(locale));
  @override bool shouldReload(«localizations_delegate» old) => false;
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
        crate::codegen::CodeStyle::Standard.set(&mut p);
        crate::settings::set_rows(&mut p, "lang.list", &[vec!["en".into()], vec!["pt_BR".into()]]);
        p.settings.insert("lang.persist".into(), "true".into());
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
        let mut p = crate::translation_editor::review_project();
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
        assert_eq!(code.matches("'name':").count(),1);
        let unknown = sources.iter().find(|s|s.text.contains("bookingCode")).unwrap();
        assert_eq!(undefined_variables(&p,unknown),["bookingCode"]);
        p.pages[0].state.push(Variable::new("bookingCode",VarType::String,"AB12"));
        assert!(undefined_variables(&p,unknown).is_empty());
        p.pages.push(Page::new("OtherPage"));
        p.pages[1].root = Node::new(Kind::Text).with(|props|*props.text_mut()=unknown.text.clone());
        let both = super::sources(&p).into_iter().find(|s|s.text==unknown.text).unwrap();
        assert_eq!(undefined_variables(&p,&both),["bookingCode"]);
        let files = export_files(&p);
        assert!(files.iter().find(|f|f.path.ends_with("app_fr.arb")).unwrap().text.contains("Bonjour {{ name }}"));
        // Reproducible Flutter fixture: broken saved translation, valid variable text and language switching.
        let mut runtime = crate::translation_editor::review_project();
        runtime.package_name = "translation_review".into();
        runtime.app_state.push(Variable::new("bookingCode",VarType::String,"AB12"));
        runtime.pages[0].root.children.push(Node::new(Kind::LanguageSelector));
        runtime.settings.insert("lang.default".into(),"fr".into());
        runtime.settings.insert("lang.detect_device".into(),"false".into());
        runtime.settings.insert("perm.Camera".into(),"true".into());
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/translations-runtime-project.json");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path,serde_json::to_string_pretty(&runtime).unwrap()).unwrap();
    }

    #[test]
    fn enabled_permission_messages_join_inventory_and_localized_platform_export() {
        let mut p = Project::blank("Permissions");
        crate::settings::set_rows(&mut p,"lang.list",&[vec!["en".into()],vec!["fr".into()]]);
        p.settings.insert("perm.Camera".into(),"true".into());
        p.settings.insert("perm.Camera.message".into(),"Allow camera access".into());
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
        let mut p = crate::model::Project::blank("Locale aliases");
        crate::settings::set_rows(&mut p, "lang.list", &[
            vec!["fr-CA".into()], vec!["en".into()], vec!["fr_CA".into()],
        ]);
        p.settings.insert("lang.default".into(), "fr-CA".into());
        let source = super::sources(&p).into_iter().next().unwrap();
        crate::settings::set_rows(&mut p, "lang.translations", &[
            vec![source.key.clone(), "fr-CA".into(), "Texte enregistré".into()],
        ]);
        assert_eq!(super::codes(&p), ["fr_CA", "en"]);
        assert_eq!(super::translation(&p, &source, "fr_CA"), "Texte enregistré");
        let exported = super::export_files(&p);
        let arb = exported.iter().find(|f| f.path.ends_with("app_fr_CA.arb")).unwrap();
        let values: serde_json::Value = serde_json::from_str(&arb.text).unwrap();
        assert_eq!(values[&source.key], "Texte enregistré");
        assert_eq!(values["@@locale"], "fr_CA");
        // Updating through either spelling replaces the same saved translation.
        super::set_translation(&mut p, &source.key, "fr_CA", "Nouveau texte".into());
        assert_eq!(crate::settings::rows(&p, "lang.translations").len(), 1);
        assert_eq!(super::translation(&p, &source, "fr-CA"), "Nouveau texte");
    }
}
