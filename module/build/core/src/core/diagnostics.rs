//! One list of a project's problems for every place that shows them (PLAN_MIGRATION.md, phase 2): the editor's
//! status bar, the export, `--check-project` and the agent's get_diagnostics.

use crate::core::model::Project;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Suggestion,
    Warning,
    Error,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Diagnostic {
    pub severity: Severity,
    pub message: String,
    /// The page or component and the widget it is about (0 for the page itself), when it has one.
    pub at: Option<(u64, u64)>,
    /// The export refuses to run while this is there.
    pub blocks_export: bool,
    /// The file of the app and the line, for an error Dart's analyzer found in the custom code (crate::editor::code::check):
    /// the line is the one of the custom code's source, as its editor shows it.
    pub file: Option<(String, usize)>,
}

/// What stops the export, in groups in the order the export checks them (it reports the first group that has
/// any): names, files, backend queries, cloud packages, custom code, then sources of custom code.
pub fn export_groups(p: &Project) -> Vec<Vec<String>> {
    let mut groups = blocking_groups(p);
    // Last: what would write Dart that doesn't compile, each said with where it is.
    groups.push(reference_errors(p).iter().map(|d| describe(p, d)).collect());
    groups
}

/// The place of `inspector::project_errors` in `blocking_groups`.
pub const INSPECTOR_GROUP: usize = 2;

/// `export_groups` but the references (`reference_errors`, which `of_project` lists with their place).
pub fn blocking_groups(p: &Project) -> Vec<Vec<String>> {
    vec![
        crate::core::document_names::project_errors(p),
        crate::editor::code::file_editor::project_errors(p),
        crate::editor::property::inspector::project_errors(p),
        crate::editor::data::sources::cloud_package_error(p).into_iter().collect(),
        crate::editor::code::custom::project_errors(p),
        p.custom_code.iter().filter_map(|file| crate::editor::data::sources::source_error(file, &p.custom_code).map(|error| format!("{}: {error}", file.name))).collect(),
        // Dart code that isn't (a stray line, an unclosed bracket); an excluded file isn't compiled, a Cloud Function
        // isn't Dart.
        p.custom_code.iter().filter(|file| !file.exclude && file.category != "Cloud Functions")
            .filter_map(|file| crate::editor::code::custom::syntax_error(&file.source).map(|error| format!("{}: {error}", file.name))).collect(),
    ]
}

/// Images the project uses that aren't on disk (the export can't copy them).
pub fn missing_media(p: &Project) -> Vec<String> {
    crate::render::media::sources(p)
        .into_iter()
        .filter(|source| !crate::render::media::is_remote(source) && !crate::render::media::local_path(source).exists())
        // A custom shader's .frag file (Shader Asset) is a shader, not an image.
        .map(|source| format!("{}: {} unavailable (no file at {source})", crate::render::media::name(&source), if source.to_lowercase().ends_with(".frag") { "Shader" } else { "Image" }))
        .collect()
}

/// What the export would write as Dart that doesn't compile, each with its place (they block the export): the code
/// expressions of the actions that can't be read (`code_expression_errors`), and the props set from a variable that
/// doesn't exist any more (`missing_variable_errors`).
pub fn reference_errors(p: &Project) -> Vec<Diagnostic> {
    reference_errors_keyed(p, None)
}

/// `reference_errors`, the theme's names kept by the project's fingerprint when `key` gives it.
pub fn reference_errors_keyed(p: &Project, key: Option<u128>) -> Vec<Diagnostic> {
    let mut v = code_expression_errors(p);
    v.extend(missing_variable_errors(p));
    v.extend(unknown_icon_errors(p));
    v.extend(match key {
        Some(key) => theme_reference_errors_keyed(p, key),
        None => theme_reference_errors(p),
    });
    v.extend(variable_name_errors(p));
    v.extend(generation_failures(p));
    let error = package_name_error(&p.package_name)
        .or_else(|| {
            // The dependencies the app needs (the generator leaves out one named like the package, whose imports
            // then failed: a package named "provider").
            let mut other = p.clone();
            other.package_name.clear();
            crate::setting::project_setup::dependency::model::detected_dependencies(&other).iter().any(|d| d.name == p.package_name)
                .then_some("the app depends on a package of this name: choose another in Settings › General")
        });
    if let Some(error) = error {
        v.push(Diagnostic { severity: Severity::Error, message: format!("Package name « {} »: {error}", p.package_name), at: None, blocks_export: true, file: None });
    }
    v
}

/// Why pub refuses a package name (pubspec.yaml's `name:`), the export of which then didn't build: `flutter pub get`
/// failed on "My-App", "123abc", "class" or "flutter".
pub fn package_name_error(name: &str) -> Option<&'static str> {
    let valid_chars = name.starts_with(|c: char| c.is_ascii_lowercase()) && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    if name.is_empty() {
        Some("the project has no package name: set one in Settings › General (lowercase letters, digits and _, e.g. my_app)")
    } else if !valid_chars {
        Some("a package name is lowercase letters, digits and _, starting with a letter (e.g. my_app): change it in Settings › General")
    } else if DART_RESERVED.contains(&name) || ["flutter", "flutter_test", "flutter_localizations", "flutter_web_plugins", "flutter_driver", "integration_test", "dart"].contains(&name) {
        Some("this name is a Dart word or one of Flutter's own packages: choose another in Settings › General")
    } else {
        None
    }
}

/// The actions FlutterFlow can't generate (7.2.41, seen: shots/chasse-bugs/ff/C3-7, C6-8): with one, « Download
/// Code » fails ("Error generating code for the project… Failing widget: HomePage --> … Button") and Test Mode
/// refuses to run. A Conditional whose check is unset, a Navigate To a page that doesn't exist. They were warnings
/// here: the export went on with a constant for the check, a comment for the navigation.
pub fn generation_failures(p: &Project) -> Vec<Diagnostic> {
    use crate::core::model::Action;
    let mut v = vec![];
    let mut check = |actions: &[Action], owner: u64, node: u64, name: &str| {
        crate::action::walk(actions, &mut |a| {
            let message = match a {
                Action::Conditional { condition, else_ifs, .. } if condition.left.is_empty() || condition.extra.iter().any(|x| x.left.is_empty()) || else_ifs.iter().any(|e| e.condition.left.is_empty()) =>
                    "Conditional execution for action is improperly set.".to_string(),
                Action::NavigateTo { page } if p.page(*page).is_none() => format!("Navigate action for {name} set to page that doesn't exist."),
                Action::Do(c) if c.kind == "navigate_to" && !c.disabled && p.page(c.get("page").parse().unwrap_or(0)).is_none() =>
                    format!("Navigate action for {name} set to page that doesn't exist."),
                _ => return,
            };
            v.push(Diagnostic { severity: Severity::Error, message, at: Some((owner, node)), blocks_export: true, file: None });
        });
    };
    for pg in &p.pages {
        check(&pg.on_load, pg.id, 0, &pg.name);
        check(&pg.on_dispose, pg.id, 0, &pg.name);
        pg.root.walk(&mut |n| for f in &n.flows { check(&f.actions, pg.id, n.id, &n.display_name()) });
    }
    for c in &p.components {
        check(&c.root.inspector.component_on_init, c.id, 0, &c.name);
        check(&c.root.inspector.component_on_dispose, c.id, 0, &c.name);
        c.root.walk(&mut |n| for f in &n.flows { check(&f.actions, c.id, n.id, &n.display_name()) });
    }
    v
}

/// Dart's reserved words: no field, getter or parameter may take one of them.
pub const DART_RESERVED: &[&str] = &["assert", "break", "case", "catch", "class", "const", "continue", "default", "do", "else", "enum",
    "extends", "false", "final", "finally", "for", "if", "in", "is", "new", "null", "rethrow", "return", "super", "switch", "this",
    "throw", "true", "try", "var", "void", "while", "with"];

/// What is wrong with a variable's name for the generated code, after where it is (" « x »: … ", ": …"); None when it
/// can be used.
pub fn variable_name_problem(name: &str) -> Option<String> {
    // FlutterFlow's messages (variableNameValidator, 7.2.41: shots/chasse-bugs/ff/C8), for the names the generated
    // code can't use; FlutterFlow refuses these as they are typed, they come here from a file or an import.
    let dart = crate::export::codegen::camel(name);
    if dart.is_empty() {
        Some(": Name cannot be empty".into())
    } else if dart.starts_with(|c: char| c.is_ascii_digit()) {
        Some(format!(" « {name} »: First character can't be number."))
    } else if DART_RESERVED.contains(&dart.as_str()) {
        Some(format!(" « {name} »: Cannot use \"{name}\" as it is a reserved keyword in Dart or already used by an existing library."))
    } else {
        None
    }
}

/// The variables of the project whose generated names can't compile: no name (app state's `String get  => _;`), a
/// word Dart keeps for itself (`AppState().class`), or two of one list with the same Dart name (a data type with
/// two fields `a`). The editor's panels refuse such names, but the agent's tools, an import or a file edited
/// elsewhere could still give them, and the export wrote an app that didn't compile.
pub fn variable_name_errors(p: &Project) -> Vec<Diagnostic> {
    use crate::core::model::Variable;
    let mut v = vec![];
    let check = |v: &mut Vec<Diagnostic>, what: &str, list: &[Variable], at: Option<(u64, u64)>| {
        let mut seen = std::collections::HashSet::new();
        for var in list {
            let dart = crate::export::codegen::camel(&var.name);
            let message = if let Some(problem) = variable_name_problem(&var.name) {
                format!("{what}{problem}")
            } else if !seen.insert(dart.clone()) {
                format!("{what} « {} »: Name \"{}\" already in use.", var.name, var.name)
            } else {
                continue;
            };
            v.push(Diagnostic { severity: Severity::Error, message, at, blocks_export: true, file: None });
        }
    };
    check(&mut v, "App State", &p.app_state, None);
    check(&mut v, "Constants", &p.constants, None);
    for pg in &p.pages {
        check(&mut v, "Page Parameters", &pg.params, Some((pg.id, 0)));
        check(&mut v, "Page State", &pg.state, Some((pg.id, 0)));
    }
    for c in &p.components {
        check(&mut v, "Component Parameters", &c.root.inspector.component_parameters, Some((c.id, 0)));
        check(&mut v, "Component State", &c.root.inspector.component_state, Some((c.id, 0)));
    }
    let mut types = std::collections::HashSet::new();
    for d in &p.data_types {
        let dart = crate::export::codegen::pascal(&d.name);
        if d.name.trim().is_empty() || !types.insert(dart.clone()) {
            let message = if d.name.trim().is_empty() { "Data Types: Name cannot be empty".to_string() } else { format!("Data Types « {} »: Name \"{}\" already in use.", d.name, d.name) };
            v.push(Diagnostic { severity: Severity::Error, message, at: None, blocks_export: true, file: None });
        }
        check(&mut v, &format!("Data type {} › field", d.name), &d.fields, None);
    }
    v
}

/// A widget's icon that names no icon (a typo an import kept, VocoStar's "crownn"): the export wrote `Icons.crownn`,
/// which doesn't compile, and the canvas drew nothing.
pub fn unknown_icon_errors(p: &Project) -> Vec<Diagnostic> {
    let mut v = vec![];
    let owners = p.owned_roots().into_iter();
    for (owner, root) in owners {
        root.walk(&mut |n| {
            if !crate::editor::property::icon_picker::known(n.props.icon()) {
                let message = format!("the icon « {} » doesn't exist: choose it again", n.props.icon());
                v.push(Diagnostic { severity: Severity::Error, message, at: Some((owner, n.id)), blocks_export: true, file: None });
            }
        });
    }
    v
}

/// `theme_reference_errors` kept until the project changes (`key`: its fingerprint).
pub fn theme_reference_errors_keyed(p: &Project, key: u128) -> Vec<Diagnostic> {
    thread_local! {
        static LAST: std::cell::RefCell<Option<(u128, Vec<Diagnostic>)>> = const { std::cell::RefCell::new(None) };
    }
    if let Some(found) = LAST.with(|l| l.borrow().as_ref().filter(|(k, _)| *k == key).map(|(_, v)| v.clone())) {
        return found;
    }
    let found = theme_reference_errors(p);
    LAST.with(|l| *l.borrow_mut() = Some((key, found.clone())));
    found
}

/// A theme colour or text style a widget uses that the theme doesn't have (a colour deleted or renamed in the theme,
/// a name the agent or an import gave): the export wrote `context.appColors.brand` or `context.appTextStyles.bodyHuge`,
/// which don't compile, and nothing said so. Said at the widget whose own code writes it (more times than its
/// children's do), or at the page for its background and app bar: a colour kept in a setting that's off (a gradient's
/// end without the gradient) isn't written, so isn't said. The names each widget keeps are found first
/// (`node_theme_names`, cheap: the status bar asks on every frame); its code is written only when one is unknown.
pub fn theme_reference_errors(p: &Project) -> Vec<Diagnostic> {
    let camels = |names: &mut dyn Iterator<Item = &String>| names.map(|n| crate::export::codegen::camel(n)).collect::<std::collections::HashSet<_>>();
    let colors = camels(&mut p.theme.colors.iter().map(|c| &c.name));
    let styles = camels(&mut p.theme.styles.iter().map(|s| &s.name));
    // The names `found` keeps that the theme doesn't have, each as the code says it: (colour?, name, code).
    let unknown = |found: (Vec<String>, Vec<String>)| -> Vec<(bool, String, String)> {
        let mut out: Vec<(bool, String, String)> = vec![];
        let (found_colors, found_styles) = found;
        for (color, name) in found_colors.into_iter().map(|n| (true, n)).chain(found_styles.into_iter().map(|n| (false, n))) {
            let dart = crate::export::codegen::camel(&name);
            let known = if color { &colors } else { &styles };
            if name.trim().is_empty() || known.contains(&dart) || out.iter().any(|(c, n, _)| *c == color && *n == name) { continue; }
            let code = if color { crate::export::codegen::theme_color(&name) } else { crate::export::codegen::style(&name) };
            out.push((color, name, code));
        }
        out
    };
    let message = |color: bool, name: &str| format!("the theme {} « {name} » doesn't exist: choose it again", if color { "color" } else { "text style" });
    let mut v = vec![];
    let owners = p.owned_roots().into_iter();
    for (owner, root) in owners {
        root.walk(&mut |n| {
            let missing = unknown(node_theme_names(p, n));
            if missing.is_empty() { return; }
            // The widget's code writes its children's: what it writes itself is what it writes more than they do.
            let code = crate::export::codegen::widget_code(p, n);
            let children: Vec<String> = n.children.iter().map(|c| crate::export::codegen::widget_code(p, c)).collect();
            for (color, name, dart) in missing {
                if writes(&code, &dart) > children.iter().map(|c| writes(c, &dart)).sum::<usize>() {
                    v.push(Diagnostic { severity: Severity::Error, message: message(color, &name), at: Some((owner, n.id)), blocks_export: true, file: None });
                }
            }
        });
    }
    // The page's own: its background, its app bar, its On Page Load actions (what the page's file writes more than its
    // widgets do).
    for page in &p.pages {
        let found = ThemeNames::of(&(&page.background, &page.app_bar, &page.on_load), None);
        let missing = unknown(found);
        if missing.is_empty() { continue; }
        let code = crate::export::codegen::page_file(p, page).text;
        let widgets = crate::export::codegen::widget_code(p, &page.root);
        for (color, name, dart) in missing {
            if writes(&code, &dart) > writes(&widgets, &dart) {
                v.push(Diagnostic { severity: Severity::Error, message: message(color, &name), at: Some((page.id, 0)), blocks_export: true, file: None });
            }
        }
    }
    // The colours and styles of a new theme, which the generator also writes itself where a widget leaves one unset (a
    // button's `primary`, a chip's `secondaryBackground`, a field's `bodyLarge`): the theme lacks one only when a file
    // or the agent took it out (the editor keeps them). Found in the code of each page and component, from its root
    // down to the widgets that write it; written only elsewhere (main.dart, an action block), said for the project.
    let default = crate::core::model::Theme::default();
    let builtin: Vec<(bool, String, String)> = default.colors.iter().map(|c| (true, c.name.clone())).chain(default.styles.iter().map(|s| (false, s.name.clone())))
        .filter(|(color, name)| !if *color { &colors } else { &styles }.contains(&crate::export::codegen::camel(name)))
        .map(|(color, name)| {
            let code = if color { crate::export::codegen::theme_color(&name) } else { crate::export::codegen::style(&name) };
            (color, name, code)
        })
        .collect();
    if builtin.is_empty() { return v; }
    // Said once at a place, with what to do: the widget doesn't name it.
    let said = |v: &[Diagnostic], name: &str, at: Option<Option<(u64, u64)>>| v.iter().any(|d| at.is_none_or(|at| d.at == at) && d.message.contains(&format!("« {name} »")));
    let add = |v: &mut Vec<Diagnostic>, color: bool, name: &str, at: Option<(u64, u64)>| {
        if said(v, name, Some(at)) { return; }
        let message = format!("the theme {} « {name} » doesn't exist and the code uses it: add it to the theme again", if color { "color" } else { "text style" });
        v.push(Diagnostic { severity: Severity::Error, message, at, blocks_export: true, file: None });
    };
    let owners = p.pages.iter().map(|pg| (pg.id, &pg.root, Some(pg))).chain(p.components.iter().map(|c| (c.id, &c.root, None)));
    for (owner, root, page) in owners {
        let widgets = crate::export::codegen::widget_code(p, root);
        let file = page.map(|page| crate::export::codegen::page_file(p, page).text);
        for (color, name, dart) in &builtin {
            let count = writes(&widgets, dart);
            let mut at = vec![];
            if count > 0 { locate(p, root, count, dart, &mut at); }
            for id in at { add(&mut v, *color, name, Some((owner, id))); }
            if file.as_ref().is_some_and(|file| writes(file, dart) > count) { add(&mut v, *color, name, Some((owner, 0))); }
        }
    }
    let unsaid: Vec<&(bool, String, String)> = builtin.iter().filter(|(_, name, _)| !said(&v, name, None)).collect();
    if !unsaid.is_empty() {
        let files = crate::export::codegen::all_files(p);
        for (color, name, dart) in unsaid {
            if files.iter().any(|f| f.path.ends_with(".dart") && writes(&f.text, dart) > 0) { add(&mut v, *color, name, None); }
        }
    }
    v
}

/// The widgets under `n` (itself included) whose own code writes `dart`, which `n`'s code writes `count` times: from
/// `n` down to the children whose code writes it.
pub fn locate(p: &Project, n: &crate::core::model::Node, count: usize, dart: &str, out: &mut Vec<u64>) {
    let counts: Vec<usize> = n.children.iter().map(|c| writes(&crate::export::codegen::widget_code(p, c), dart)).collect();
    if count > counts.iter().sum::<usize>() { out.push(n.id); }
    for (child, count) in n.children.iter().zip(counts) {
        if count > 0 { locate(p, child, count, dart, out); }
    }
}

/// How many times `code` writes the expression `dart` (`context.appColors.brand`, not `….brandDark`).
pub fn writes(code: &str, dart: &str) -> usize {
    code.match_indices(dart).filter(|(i, _)| !code[i + dart.len()..].starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_' || c == '$')).count()
}

/// The theme colours and text styles a widget keeps by name (colours, styles): in its props and actions, its spec rows
/// (their defaults too), its bindings to a design token (`color:Primary`, `font:Body Medium`) and its widget style.
pub fn node_theme_names(p: &Project, n: &crate::core::model::Node) -> (Vec<String>, Vec<String>) {
    use crate::editor::property::widget_specs::{self as ws, F};
    let mut found = ThemeNames::of(&n.props, Some(n.kind));
    let (colors, styles) = ThemeNames::of(&n.flows, None);
    found.0.extend(colors);
    found.1.extend(styles);
    if let Some(t) = (n.props.widget_theme != 0).then(|| p.theme.widgets.iter().find(|t| t.id == n.props.widget_theme)).flatten() {
        let (colors, styles) = ThemeNames::of(&t.props, Some(t.kind));
        found.0.extend(colors);
        found.1.extend(styles);
    }
    let rows = ws::rows(n.kind);
    let mut row = |key: &str, value: String| match rows.iter().find(|r| r.key == key).map(|r| r.f) {
        Some(F::Color(_)) => if let crate::core::model::ColorRef::Theme(name) = ws::decode_color(&value) { found.0.push(name) },
        Some(F::Style(_)) => found.1.push(value),
        _ => {}
    };
    for r in rows { row(r.key, ws::raw(&n.props, n.kind, r.key)); }
    // A chart's other series ("values@1").
    for (key, value) in &n.props.spec {
        if let Some((base, _)) = key.split_once('@') { row(base, value.clone()); }
    }
    for b in n.props.bindings.values().filter(|b| b.source == crate::core::bindings::Source::DesignToken) {
        if let Some(name) = b.name.strip_prefix("color:") { found.0.push(name.to_string()); }
        if let Some(name) = b.name.strip_prefix("font:") { found.1.push(name.to_string()); }
    }
    found
}

/// The theme names a stored value keeps (colours, styles), found by serializing it (a serde serializer that writes
/// nothing, as fast as crate::export::gen_cache's fingerprint). A colour is a `ColorRef::Theme`; a text style the `style` and
/// `subtitle_style` of a widget's props (`Props`), the `style` of a look (`TextLook`), a tab bar's `unselected_style`,
/// an app bar's `title_style`. A widget's props serialize every prop of every kind: only its kind's are read
/// (crate::widget::own_fields), the others are a new widget's, never written. The spec rows and the bindings to a
/// design token are read by `node_theme_names`.
pub struct ThemeNames {
    pub found: (Vec<String>, Vec<String>),
    /// The fields of the widget's kind, for its props.
    pub own: Option<&'static crate::widget::OwnFields>,
    /// The struct each field being serialized is in, innermost last ("" for a struct variant).
    pub structs: Vec<&'static str>,
    /// What the next string is: a colour's name (true), a style's (false).
    pub catch: Option<bool>,
}

impl ThemeNames {
    /// The names `value` keeps; `kind`: the widget's whose props it is or holds.
    pub fn of(value: &impl serde::Serialize, kind: Option<crate::core::model::Kind>) -> (Vec<String>, Vec<String>) {
        let mut names = ThemeNames { found: (vec![], vec![]), own: kind.map(crate::widget::own_fields), structs: vec![], catch: None };
        let _ = value.serialize(&mut names);
        names.found
    }
}

#[derive(Debug)]
pub struct Unused;
impl std::fmt::Display for Unused {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str("unused") }
}
impl std::error::Error for Unused {}
impl serde::ser::Error for Unused {
    fn custom<T: std::fmt::Display>(_: T) -> Self { Unused }
}

macro_rules! theme_names_skip {
    ($($f:ident: $t:ty),*) => { $(fn $f(self, _: $t) -> Result<(), Unused> { self.catch = None; Ok(()) })* };
}

impl serde::Serializer for &mut ThemeNames {
    type Ok = ();
    type Error = Unused;
    type SerializeSeq = Self;
    type SerializeTuple = Self;
    type SerializeTupleStruct = Self;
    type SerializeTupleVariant = Self;
    type SerializeMap = Self;
    type SerializeStruct = Self;
    type SerializeStructVariant = Self;
    theme_names_skip!(serialize_bool: bool, serialize_i8: i8, serialize_i16: i16, serialize_i32: i32, serialize_i64: i64, serialize_u8: u8,
        serialize_u16: u16, serialize_u32: u32, serialize_u64: u64, serialize_f32: f32, serialize_f64: f64, serialize_char: char,
        serialize_bytes: &[u8], serialize_unit_struct: &'static str);
    fn serialize_str(self, v: &str) -> Result<(), Unused> {
        match self.catch.take() {
            Some(true) => self.found.0.push(v.to_string()),
            Some(false) => self.found.1.push(v.to_string()),
            None => {}
        }
        Ok(())
    }
    fn serialize_none(self) -> Result<(), Unused> { self.catch = None; Ok(()) }
    fn serialize_some<T: ?Sized + serde::Serialize>(self, v: &T) -> Result<(), Unused> { v.serialize(self) }
    fn serialize_unit(self) -> Result<(), Unused> { self.catch = None; Ok(()) }
    fn serialize_unit_variant(self, _: &'static str, _: u32, _: &'static str) -> Result<(), Unused> { self.catch = None; Ok(()) }
    fn serialize_newtype_struct<T: ?Sized + serde::Serialize>(self, _: &'static str, v: &T) -> Result<(), Unused> { v.serialize(self) }
    fn serialize_newtype_variant<T: ?Sized + serde::Serialize>(self, name: &'static str, _: u32, variant: &'static str, v: &T) -> Result<(), Unused> {
        self.catch = (name == "ColorRef" && variant == "Theme").then_some(true);
        v.serialize(&mut *self)?;
        self.catch = None;
        Ok(())
    }
    fn serialize_seq(self, _: Option<usize>) -> Result<Self, Unused> { self.catch = None; Ok(self) }
    fn serialize_tuple(self, _: usize) -> Result<Self, Unused> { self.catch = None; Ok(self) }
    fn serialize_tuple_struct(self, _: &'static str, _: usize) -> Result<Self, Unused> { self.catch = None; Ok(self) }
    fn serialize_tuple_variant(self, _: &'static str, _: u32, _: &'static str, _: usize) -> Result<Self, Unused> { self.catch = None; Ok(self) }
    fn serialize_map(self, _: Option<usize>) -> Result<Self, Unused> { self.catch = None; Ok(self) }
    fn serialize_struct(self, name: &'static str, _: usize) -> Result<Self, Unused> {
        self.catch = None;
        self.structs.push(name);
        Ok(self)
    }
    fn serialize_struct_variant(self, _: &'static str, _: u32, _: &'static str, _: usize) -> Result<Self, Unused> {
        self.catch = None;
        self.structs.push("");
        Ok(self)
    }
}

impl serde::ser::SerializeSeq for &mut ThemeNames {
    type Ok = ();
    type Error = Unused;
    fn serialize_element<T: ?Sized + serde::Serialize>(&mut self, v: &T) -> Result<(), Unused> { v.serialize(&mut **self) }
    fn end(self) -> Result<(), Unused> { Ok(()) }
}
impl serde::ser::SerializeTuple for &mut ThemeNames {
    type Ok = ();
    type Error = Unused;
    fn serialize_element<T: ?Sized + serde::Serialize>(&mut self, v: &T) -> Result<(), Unused> { v.serialize(&mut **self) }
    fn end(self) -> Result<(), Unused> { Ok(()) }
}
impl serde::ser::SerializeTupleStruct for &mut ThemeNames {
    type Ok = ();
    type Error = Unused;
    fn serialize_field<T: ?Sized + serde::Serialize>(&mut self, v: &T) -> Result<(), Unused> { v.serialize(&mut **self) }
    fn end(self) -> Result<(), Unused> { Ok(()) }
}
impl serde::ser::SerializeTupleVariant for &mut ThemeNames {
    type Ok = ();
    type Error = Unused;
    fn serialize_field<T: ?Sized + serde::Serialize>(&mut self, v: &T) -> Result<(), Unused> { v.serialize(&mut **self) }
    fn end(self) -> Result<(), Unused> { Ok(()) }
}
impl serde::ser::SerializeMap for &mut ThemeNames {
    type Ok = ();
    type Error = Unused;
    fn serialize_key<T: ?Sized + serde::Serialize>(&mut self, _: &T) -> Result<(), Unused> { Ok(()) }
    fn serialize_value<T: ?Sized + serde::Serialize>(&mut self, v: &T) -> Result<(), Unused> { v.serialize(&mut **self) }
    fn end(self) -> Result<(), Unused> { Ok(()) }
}
impl serde::ser::SerializeStruct for &mut ThemeNames {
    type Ok = ();
    type Error = Unused;
    fn serialize_field<T: ?Sized + serde::Serialize>(&mut self, key: &'static str, v: &T) -> Result<(), Unused> {
        let inside = self.structs.last().copied().unwrap_or("");
        let style = matches!((inside, key),
            ("Props", "style" | "subtitle_style") | ("TextLook", "style") | ("TabBarSettings", "unselected_style") | ("AppBar", "title_style"));
        // The spec rows and the bindings are read by `node_theme_names`; another kind's props aren't the widget's.
        if matches!(key, "spec" | "bindings") || inside == "Props" && self.own.is_some_and(|own| !own.has(key)) { return Ok(()); }
        self.catch = style.then_some(false);
        v.serialize(&mut **self)?;
        self.catch = None;
        Ok(())
    }
    fn end(self) -> Result<(), Unused> {
        self.structs.pop();
        Ok(())
    }
}
impl serde::ser::SerializeStructVariant for &mut ThemeNames {
    type Ok = ();
    type Error = Unused;
    fn serialize_field<T: ?Sized + serde::Serialize>(&mut self, _: &'static str, v: &T) -> Result<(), Unused> { v.serialize(&mut **self) }
    fn end(self) -> Result<(), Unused> {
        self.structs.pop();
        Ok(())
    }
}

/// A prop set from a variable of the project (app state, a constant, a page's or component's parameter or state) that
/// doesn't exist (deleted, renamed, or a name an import kept): the export wrote `AppState().appBoard` or
/// `widget.voiceName`, which don't compile (VocoStar), and nothing said so.
pub fn missing_variable_errors(p: &Project) -> Vec<Diagnostic> {
    use crate::core::bindings::Source;
    let mut v = vec![];
    let owners = p.owned_roots().into_iter();
    for (owner, root) in owners {
        root.walk(&mut |n| {
            for (key, b) in &n.props.bindings {
                let checked = matches!(b.source, Source::AppState | Source::Constant | Source::PageState | Source::PageParameter | Source::ComponentParameter | Source::ComponentState);
                if checked && crate::core::bindings::declared(p, b).is_none() {
                    let message = format!("{key} is set from {} « {} », which doesn't exist: choose its variable again", b.source.label(), b.name);
                    v.push(Diagnostic { severity: Severity::Error, message, at: Some((owner, n.id)), blocks_export: true, file: None });
                }
            }
        });
    }
    v
}

/// Code expressions (`{{= …}}`, crate::action::code_expr) of the actions that can't be read: the export would write invalid Dart.
pub fn code_expression_errors(p: &Project) -> Vec<Diagnostic> {
    fn strings(v: &serde_json::Value, out: &mut Vec<String>) {
        match v {
            serde_json::Value::String(s) => out.push(s.clone()),
            serde_json::Value::Array(a) => a.iter().for_each(|x| strings(x, out)),
            serde_json::Value::Object(o) => o.values().for_each(|x| strings(x, out)),
            _ => {}
        }
    }
    let errors = |actions: serde_json::Value| -> Vec<String> {
        let mut texts = vec![];
        strings(&actions, &mut texts);
        let mut found = vec![];
        for text in texts {
            let mut rest = text.as_str();
            while let Some(i) = rest.find("{{") {
                let Some(j) = rest[i..].find("}}") else { break };
                if let Some(e) = crate::action::code_expr::of_key(&rest[i + 2..i + j]).and_then(crate::action::code_expr::error) {
                    found.push(e);
                }
                rest = &rest[i + j + 2..];
            }
        }
        found
    };
    let mut v = vec![];
    let owners = p.owned_roots().into_iter();
    for (owner, root) in owners {
        root.walk(&mut |n| {
            for message in errors(serde_json::to_value(&n.flows).unwrap_or_default()) {
                v.push(Diagnostic { severity: Severity::Error, message, at: Some((owner, n.id)), blocks_export: true, file: None });
            }
        });
    }
    for pg in &p.pages {
        for message in errors(serde_json::to_value(&pg.on_load).unwrap_or_default()) {
            v.push(Diagnostic { severity: Severity::Error, message, at: Some((pg.id, 0)), blocks_export: true, file: None });
        }
    }
    v
}

/// Where an entry of the Issues panel leads when it is clicked.
#[derive(Clone, Debug, PartialEq)]
pub enum Place {
    /// A page's or component's widget (0: the page itself).
    Widget(u64, u64),
    /// The custom code's file, at a line.
    File(String, usize),
    /// A settings page, named as `settings_parity::section_index` reads it ("Stripe", "DYNAMIC LINKS > Setup").
    Settings(&'static str),
    Nowhere,
}

/// An entry of the bottom bar's Issues panel: the source in bold, the message under it.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub title: String,
    pub message: String,
    pub place: Place,
}

/// The sources the original's Issues panel names (FlutterFlow Studio 7.2.44: evidence/settings-parite-20261121, the
/// panels of every settings page) and the settings page that makes each. A settings check writes its message
/// "<source>: <message>" or "<source> — <message>" with one of these sources; the panel shows the source in bold
/// and opens its page on a click.
pub const SOURCES: &[(&str, Option<&str>)] = &[
    ("Stripe Config", Some("Stripe")),
    ("Braintree Config", Some("Braintree")),
    ("RevenueCat Config", Some("RevenueCat")),
    ("Razorpay Config", Some("Razorpay")),
    ("Firebase Setup", Some("Firebase")),
    ("Firestore Setup", None),
    ("Firestore Rules Setup", None),
    ("Permissions", Some("Permissions")),
    ("Environment Values Config", Some("Dev Environments")),
    ("CanvasKit CORS Proxy", Some("Platforms")),
    ("Auth Setup", Some("Authentication")),
    ("Auth Page Setup", Some("Authentication")),
    ("Push Notifications Config", Some("Push Notifications")),
    ("Live Activities Config", Some("Live Activities")),
    ("Mobile Deployment", Some("Mobile Deployment")),
    ("Web Deployment", Some("Web Deployment")),
    ("Publish as Library", Some("Publish as Library")),
    ("Dynamic Links", Some("DYNAMIC LINKS > Setup")),
    ("Supabase Setup", Some("Supabase")),
    ("SQLite Configuration", Some("SQLite")),
    ("Algolia Config", Some("Algolia")),
    ("Mux Broadcast Config", Some("Mux Livestream")),
    // A GenUI Chat without Firebase (crate::widget::genui_chat, 64-genui-chat/14).
    ("GenUI Chat Configuration", Some("Firebase")),
    ("AdMob Config", Some("AdMob")),
    ("One Signal Config", Some("OneSignal")),
    ("Payments", None),
    // A widget's own problems (58-tooltip/11, 64-genui-chat/14).
    ("Widget Configuration", None),
    ("GenUI Chat Configuration", None),
];

/// Messages of a settings check that don't start with their source: (start of the message, source).
pub const STARTS: &[(&str, &str)] = &[
    ("Permission message is missing for ", "Permissions"),
    ("Dynamic Links needs ", "Dynamic Links"),
];

/// The Issues panel's entry of a diagnostic: its source and its place, its message without the source.
pub fn entry(p: &Project, d: &Diagnostic) -> Entry {
    let message = d.message.trim();
    for (source, section) in SOURCES {
        for sep in [" — ", ": "] {
            if let Some(rest) = message.strip_prefix(source).and_then(|r| r.strip_prefix(sep)) {
                return Entry { title: source.to_string(), message: rest.trim().to_string(), place: section.map_or(Place::Nowhere, Place::Settings) };
            }
        }
    }
    for (start, source) in STARTS {
        if message.starts_with(start) {
            let section = SOURCES.iter().find(|s| s.0 == *source).and_then(|s| s.1);
            return Entry { title: source.to_string(), message: message.to_string(), place: section.map_or(Place::Nowhere, Place::Settings) };
        }
    }
    if let Some((owner, node)) = d.at {
        // A table's problems are « Data Table Config » (widgets/flutterflow/21-datatable/15-erreurs-ouvertes).
        if crate::widget::data_table::ISSUES.contains(&message) {
            return Entry { title: "Data Table Config".into(), message: message.to_string(), place: Place::Widget(owner, node) };
        }
        // A widget's problem: its page or component, as the original names it.
        let name = p.page(owner).map(|pg| pg.name.clone()).or_else(|| p.component(owner).map(|c| c.name.clone())).unwrap_or_else(|| "Project".into());
        let message = message.strip_prefix("Layout: ").unwrap_or(message);
        return Entry { title: name, message: message.to_string(), place: Place::Widget(owner, node) };
    }
    if let Some((path, line)) = &d.file {
        let name = std::path::Path::new(path).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| path.clone());
        // "path:line:column: message": the file is the title, the place is shown by the editor.
        let message = message.strip_prefix(path.as_str())
            .map(|rest| rest.trim_start_matches(|c: char| c == ':' || c.is_ascii_digit()).trim_start())
            .filter(|rest| !rest.is_empty()).unwrap_or(message);
        return Entry { title: name, message: message.to_string(), place: Place::File(path.clone(), *line) };
    }
    // "<name>: <message>" of the custom code and the data checks: the name is the source.
    if let Some((name, rest)) = message.split_once(": ").filter(|(name, _)| !name.is_empty() && name.len() <= 48 && !name.contains(['.', '«', '\n'])) {
        return Entry { title: name.to_string(), message: rest.to_string(), place: Place::Nowhere };
    }
    Entry { title: "Project".into(), message: message.to_string(), place: Place::Nowhere }
}

/// A diagnostic said with where it is: "HomePage › Text #12: …".
pub fn describe(p: &Project, d: &Diagnostic) -> String {
    let Some((owner, node)) = d.at else { return d.message.clone() };
    let Some((name, root)) = p.page(owner).map(|pg| (&pg.name, &pg.root)).or_else(|| p.component(owner).map(|c| (&c.name, &c.root))) else {
        return d.message.clone();
    };
    match root.find(node) {
        Some(n) if node != 0 => format!("{name} › {:?} #{node}: {}", n.kind, d.message),
        _ => format!("{name}: {}", d.message),
    }
}

