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
    pub at: Option<(u64, u64)>,
    pub blocks_export: bool,
    pub file: Option<(String, usize)>,
}

pub fn export_groups(p: &Project) -> Vec<Vec<String>> {
    let mut groups = blocking_groups(p);
    groups.push(reference_errors(p).iter().filter(|d| d.blocks_export).map(|d| describe(p, d)).collect());
    groups
}

pub const INSPECTOR_GROUP: usize = 2;

pub fn blocking_groups(p: &Project) -> Vec<Vec<String>> {
    vec![
        crate::core::document_names::project_errors(p),
        crate::editor::code::file_editor::project_errors(p),
        crate::editor::property::inspector::project_errors(p),
        crate::editor::data::sources::cloud_package_error(p).into_iter().collect(),
        crate::editor::code::custom::project_errors(p),
        p.custom_code.iter().filter_map(|file| crate::editor::data::sources::source_error(file, &p.custom_code).map(|error| format!("{}: {error}", file.name))).collect(),
        p.custom_code.iter().filter(|file| !file.exclude && file.category != "Cloud Functions")
            .filter_map(|file| crate::editor::code::custom::syntax_error(&file.source).map(|error| format!("{}: {error}", file.name))).collect(),
    ]
}

pub fn missing_media(p: &Project) -> Vec<String> {
    crate::render::media::sources(p)
        .into_iter()
        .filter(|source| !crate::render::media::is_remote(source) && !crate::render::media::local_path(source).exists())
        .map(|source| format!("{}: {} unavailable (no file at {source})", crate::render::media::name(&source), if source.to_lowercase().ends_with(".frag") { "Shader" } else { "Image" }))
        .collect()
}

pub fn reference_errors(p: &Project) -> Vec<Diagnostic> {
    reference_errors_keyed(p, None)
}

pub fn reference_errors_keyed(p: &Project, key: Option<u128>) -> Vec<Diagnostic> {
    let mut v = code_expression_errors(p);
    v.extend(missing_variable_errors(p));
    v.extend(binding_type_errors(p));
    v.extend(action_state_errors(p));
    v.extend(template_reference_errors(p));
    v.extend(unknown_icon_errors(p));
    v.extend(match key {
        Some(key) => theme_reference_errors_keyed(p, key),
        None => theme_reference_errors(p),
    });
    v.extend(variable_name_errors(p));
    v.extend(generation_failures(p));
    let error = package_name_error(&p.package_name)
        .or_else(|| {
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
        for slot in pg.slots() {
            slot.walk(&mut |n| for f in &n.flows { check(&f.actions, pg.id, n.id, &n.display_name()) });
        }
    }
    for c in &p.components {
        check(&c.root.inspector.component_on_init, c.id, 0, &c.name);
        check(&c.root.inspector.component_on_dispose, c.id, 0, &c.name);
        c.root.walk(&mut |n| for f in &n.flows { check(&f.actions, c.id, n.id, &n.display_name()) });
    }
    for (owner, root) in p.owned_roots() {
        root.walk(&mut |n| {
            if n.kind == crate::core::model::Kind::ComponentRef && n.props.component() != 0 && p.component(n.props.component()).is_none() {
                v.push(Diagnostic {
                    severity: Severity::Error,
                    message: format!("Component reference #{} points to a component that no longer exists: delete this widget or choose another component.", n.props.component()),
                    at: Some((owner, n.id)),
                    blocks_export: false,
                    file: None,
                });
            }
            if n.kind == crate::core::model::Kind::CustomWidget {
                let name = n.props.custom_name().trim();
                if !name.is_empty() && crate::editor::code::custom::find(p, "Widgets", name).filter(|f| !f.exclude).is_none() {
                    v.push(Diagnostic {
                        severity: Severity::Error,
                        message: format!("Custom Widget « {name} » does not exist or is excluded in Custom Code › Widgets."),
                        at: Some((owner, n.id)),
                        blocks_export: false,
                        file: None,
                    });
                }
            }
        });
    }
    v
}

pub const DART_RESERVED: &[&str] = &["assert", "break", "case", "catch", "class", "const", "continue", "default", "do", "else", "enum",
    "extends", "false", "final", "finally", "for", "if", "in", "is", "new", "null", "rethrow", "return", "super", "switch", "this",
    "throw", "true", "try", "var", "void", "while", "with"];

pub fn variable_name_problem(name: &str) -> Option<String> {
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

pub fn theme_reference_errors(p: &Project) -> Vec<Diagnostic> {
    let camels = |names: &mut dyn Iterator<Item = &String>| names.map(|n| crate::export::codegen::camel(n)).collect::<std::collections::HashSet<_>>();
    let colors = camels(&mut p.theme.colors.iter().map(|c| &c.name));
    let styles = camels(&mut p.theme.styles.iter().map(|s| &s.name));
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
            let code = crate::export::codegen::widget_code(p, n);
            let children: Vec<String> = n.children.iter().map(|c| crate::export::codegen::widget_code(p, c)).collect();
            for (color, name, dart) in missing {
                if writes(&code, &dart) > children.iter().map(|c| writes(c, &dart)).sum::<usize>() {
                    v.push(Diagnostic { severity: Severity::Error, message: message(color, &name), at: Some((owner, n.id)), blocks_export: true, file: None });
                }
            }
        });
    }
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
    let default = crate::core::model::Theme::default();
    let builtin: Vec<(bool, String, String)> = default.colors.iter().map(|c| (true, c.name.clone())).chain(default.styles.iter().map(|s| (false, s.name.clone())))
        .filter(|(color, name)| !if *color { &colors } else { &styles }.contains(&crate::export::codegen::camel(name)))
        .map(|(color, name)| {
            let code = if color { crate::export::codegen::theme_color(&name) } else { crate::export::codegen::style(&name) };
            (color, name, code)
        })
        .collect();
    if builtin.is_empty() { return v; }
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

pub fn locate(p: &Project, n: &crate::core::model::Node, count: usize, dart: &str, out: &mut Vec<u64>) {
    let counts: Vec<usize> = n.children.iter().map(|c| writes(&crate::export::codegen::widget_code(p, c), dart)).collect();
    if count > counts.iter().sum::<usize>() { out.push(n.id); }
    for (child, count) in n.children.iter().zip(counts) {
        if count > 0 { locate(p, child, count, dart, out); }
    }
}

pub fn writes(code: &str, dart: &str) -> usize {
    code.match_indices(dart).filter(|(i, _)| !code[i + dart.len()..].starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_' || c == '$')).count()
}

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
    for (key, value) in &n.props.spec {
        if let Some((base, _)) = key.split_once('@') { row(base, value.clone()); }
    }
    for b in n.props.bindings.values().filter(|b| b.source == crate::core::bindings::Source::DesignToken) {
        if let Some(name) = b.name.strip_prefix("color:") { found.0.push(name.to_string()); }
        if let Some(name) = b.name.strip_prefix("font:") { found.1.push(name.to_string()); }
    }
    found
}

pub struct ThemeNames {
    pub found: (Vec<String>, Vec<String>),
    pub own: Option<&'static crate::widget::OwnFields>,
    pub structs: Vec<&'static str>,
    pub catch: Option<bool>,
}

impl ThemeNames {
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

pub fn missing_variable_errors(p: &Project) -> Vec<Diagnostic> {
    use crate::core::bindings::{Binding, Source};
    let custom_auth = crate::editor::data::variable_sources::custom_auth(p);
    let mut v = vec![];
    let mut check_binding = |key: &str, b: &Binding, at: Option<(u64, u64)>, blocks: bool| {
        let checked = matches!(b.source, Source::AppState | Source::Constant | Source::PageState | Source::PageParameter | Source::ComponentParameter | Source::ComponentState);
        let resolved = if b.page.is_none() && matches!(b.source, Source::PageState | Source::PageParameter | Source::ComponentParameter | Source::ComponentState) {
            let mut copy = b.clone();
            copy.page = at.map(|(owner, _)| owner);
            Some(copy)
        } else {
            None
        };
        let target = resolved.as_ref().unwrap_or(b);
        if checked && crate::core::bindings::declared(p, target).is_none() {
            let message = format!("{key} is set from {} « {} », which doesn't exist: choose its variable again", b.source.label(), b.name);
            if !v.iter().any(|d: &Diagnostic| d.at == at && d.message == message) {
                v.push(Diagnostic { severity: Severity::Error, message, at, blocks_export: blocks, file: None });
            }
        } else if b.source == Source::Global && !custom_auth && matches!(b.name.as_str(), "Auth Token" | "Auth Refresh Token" | "Auth Token Expiration" | "Auth User ID" | "Auth User Data") {
            let message = format!("{key} reads Custom Auth variable « {} », but Custom Authentication is not active (Settings › Authentication): switch this binding to App State or enable Custom Auth.", b.name);
            if !v.iter().any(|d: &Diagnostic| d.at == at && d.message == message) {
                v.push(Diagnostic { severity: Severity::Error, message, at, blocks_export: false, file: None });
            }
        }
    };
    fn walk_binding(key: &str, b: &Binding, f: &mut dyn FnMut(&str, &Binding)) {
        f(key, b);
        for input in b.args.values() {
            if let Some(inner) = input.variable.as_deref() {
                walk_binding(key, inner, f);
            }
        }
    }
    let owners = p.owned_roots().into_iter();
    for (owner, root) in owners {
        root.walk(&mut |n| {
            for (key, b) in &n.props.bindings {
                check_binding(key, b, Some((owner, n.id)), true);
            }
            for (key, input) in &n.inspector.component_arguments {
                if let Some(b) = input.variable.as_deref() {
                    walk_binding(key, b, &mut |k, inner| check_binding(k, inner, Some((owner, n.id)), false));
                }
            }
            for (key, val) in n.props.custom_args() {
                if let Some(b) = crate::core::bindings::bound(val) {
                    walk_binding(key, &b, &mut |k, inner| check_binding(k, inner, Some((owner, n.id)), false));
                }
            }
            if let Some(b) = n.inspector.dynamic.as_ref().and_then(|d| d.value.as_ref()) {
                walk_binding("dynamic children", b, &mut |k, inner| check_binding(k, inner, Some((owner, n.id)), false));
            }
            for flow in &n.flows {
                crate::action::walk(&flow.actions, &mut |a| {
                    if let crate::core::model::Action::Do(c) = a {
                        if c.disabled { return; }
                        for (param, val) in &c.params {
                            if let Some(b) = crate::core::bindings::bound(val) {
                                let label = format!("action {} ({param})", c.kind);
                                walk_binding(&label, &b, &mut |k, inner| check_binding(k, inner, Some((owner, n.id)), false));
                            }
                        }
                    }
                });
            }
        });
    }
    for pg in &p.pages {
        for list in [&pg.on_load, &pg.on_dispose] {
            crate::action::walk(list, &mut |a| {
                if let crate::core::model::Action::Do(c) = a {
                    if c.disabled { return; }
                    for (param, val) in &c.params {
                        if let Some(b) = crate::core::bindings::bound(val) {
                            let label = format!("action {} ({param})", c.kind);
                            walk_binding(&label, &b, &mut |k, inner| check_binding(k, inner, Some((pg.id, 0)), false));
                        }
                    }
                }
            });
        }
    }
    for block in &p.action_blocks {
        crate::action::walk(&block.actions, &mut |a| {
            if let crate::core::model::Action::Do(c) = a {
                if c.disabled { return; }
                for (param, val) in &c.params {
                    if let Some(b) = crate::core::bindings::bound(val) {
                        let label = format!("Action Block « {} » › {} ({param})", block.name, c.kind);
                        walk_binding(&label, &b, &mut |k, inner| check_binding(k, inner, block.page.map(|id| (id, 0)), false));
                    }
                }
            }
        });
    }
    v
}

pub fn binding_type_errors(p: &Project) -> Vec<Diagnostic> {
    use crate::core::bindings::{expected_type, resolved_type, types_compatible, Source};
    let mut v = vec![];
    for (owner, root) in p.owned_roots() {
        root.walk(&mut |n| {
            for (key, b) in &n.props.bindings {
                let Some(expected) = expected_type(key) else { continue };
                if !matches!(b.source, Source::AppState | Source::Constant | Source::PageState | Source::PageParameter | Source::ComponentParameter | Source::ComponentState | Source::Environment) {
                    continue;
                }
                let mut resolved_binding = b.clone();
                if resolved_binding.page.is_none() && matches!(b.source, Source::PageState | Source::PageParameter | Source::ComponentParameter | Source::ComponentState) {
                    resolved_binding.page = Some(owner);
                }
                let Some((actual, is_list)) = resolved_type(p, &resolved_binding) else { continue };
                if !types_compatible(expected, actual, is_list) {
                    let got = if is_list { format!("List<{}>", actual.label()) } else { actual.label().to_string() };
                    let message = format!(
                        "{key} expects {}, but {} « {} » is {}: choose a compatible variable or remove this binding.",
                        expected.label(), b.source.label(), b.name, got
                    );
                    v.push(Diagnostic { severity: Severity::Error, message, at: Some((owner, n.id)), blocks_export: false, file: None });
                }
            }
        });
    }
    v
}

pub fn action_state_errors(p: &Project) -> Vec<Diagnostic> {
    use crate::core::model::{Action, StateOp, VarType};
    let mut v = vec![];
    let mut check = |actions: &[Action], at: Option<(u64, u64)>| {
        crate::action::walk(actions, &mut |a| {
            let Action::UpdateAppState { variable, op, .. } = a else { return };
            let name = variable.trim();
            if name.is_empty() { return; }
            let Some(var) = p.app_state.iter().find(|x| x.name == name) else {
                let message = format!("Update App State targets App State « {name} », which doesn't exist: recreate it in App State or select another field.");
                if !v.iter().any(|d: &Diagnostic| d.at == at && d.message == message) {
                    v.push(Diagnostic { severity: Severity::Error, message, at, blocks_export: false, file: None });
                }
                return;
            };
            let problem = if *op == StateOp::Toggle && (var.ty != VarType::Boolean || var.is_list) {
                Some(format!("Update App State (Toggle) requires a Boolean field, but « {name} » is {}.", var.ty.label()))
            } else if matches!(op, StateOp::Increment | StateOp::Decrement) && (!matches!(var.ty, VarType::Integer | VarType::Double) || var.is_list) {
                Some(format!("Update App State ({}) requires a numeric field, but « {name} » is {}.", op.label(), var.ty.label()))
            } else if op.is_list_op() && !var.is_list {
                Some(format!("Update App State ({}) requires a List field, but « {name} » is not a list.", op.label()))
            } else {
                None
            };
            if let Some(message) = problem {
                if !v.iter().any(|d: &Diagnostic| d.at == at && d.message == message) {
                    v.push(Diagnostic { severity: Severity::Error, message, at, blocks_export: false, file: None });
                }
            }
        });
    };
    for pg in &p.pages {
        check(&pg.on_load, Some((pg.id, 0)));
        check(&pg.on_dispose, Some((pg.id, 0)));
        pg.root.walk(&mut |n| for f in &n.flows { check(&f.actions, Some((pg.id, n.id))); });
        for slot in pg.slots() {
            slot.walk(&mut |n| for f in &n.flows { check(&f.actions, Some((pg.id, n.id))); });
        }
    }
    for c in &p.components {
        check(&c.root.inspector.component_on_init, Some((c.id, 0)));
        check(&c.root.inspector.component_on_dispose, Some((c.id, 0)));
        c.root.walk(&mut |n| for f in &n.flows { check(&f.actions, Some((c.id, n.id))); });
    }
    for block in &p.action_blocks {
        check(&block.actions, block.page.map(|id| (id, 0)));
    }
    v
}

pub fn template_reference_errors(p: &Project) -> Vec<Diagnostic> {
    use std::collections::HashSet;
    let mut v = vec![];
    let mut global_names: HashSet<String> = HashSet::new();
    for var in p.app_state.iter().chain(&p.constants) {
        global_names.insert(var.name.clone());
        global_names.insert(crate::export::codegen::camel(&var.name));
    }
    for builtin in [
        "searchResults", "algoliaResults", "focused", "value", "v", "val", "c", "data",
        "currentUserUid", "currentUserEmail", "currentUserDisplayName", "currentUserPhoto",
        "currentPhoneNumber", "currentUserEmailVerified", "loggedIn", "currentJwtToken",
    ] {
        global_names.insert(builtin.to_string());
    }
    let is_bare_ident = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') && !s.starts_with(|c: char| c.is_ascii_digit());
    let collect_outputs = |actions: &[crate::core::model::Action], set: &mut HashSet<String>| {
        crate::action::walk(actions, &mut |a| {
            if let crate::core::model::Action::Do(c) = a {
                if !c.output.trim().is_empty() {
                    set.insert(c.output.trim().to_string());
                    set.insert(crate::action::ident(&c.output));
                    set.insert(crate::action::ident_public(&c.output));
                }
            }
        });
    };

    let check_owner = |owner: u64, root: &crate::core::model::Node, local: HashSet<String>, out: &mut Vec<Diagnostic>| {
        fn walk_node(
            owner: u64,
            n: &crate::core::model::Node,
            known: &HashSet<String>,
            dynamic_vars: &mut Vec<String>,
            is_bare_ident: &dyn Fn(&str) -> bool,
            out: &mut Vec<Diagnostic>,
        ) {
            let mut pushed = false;
            if let Some(d) = &n.inspector.dynamic {
                let var = d.variable.trim();
                if !var.is_empty() {
                    dynamic_vars.push(var.to_string());
                    dynamic_vars.push(crate::export::codegen::camel(var));
                    dynamic_vars.push(format!("{}Index", crate::export::codegen::camel(var)));
                    pushed = true;
                }
            }
            for (field, text) in [("text", n.props.text().as_str()), ("label", n.props.label().as_str()), ("hint", n.props.hint().as_str())] {
                if !text.contains("{{") { continue; }
                let mut rest = text;
                while let Some((_, after)) = rest.split_once("{{") {
                    let Some((raw_key, tail)) = after.split_once("}}") else { break };
                    rest = tail;
                    let key = raw_key.trim();
                    if !is_bare_ident(key) || key.starts_with("query") || key.starts_with("onGestureDetector") {
                        continue;
                    }
                    let camel_key = crate::export::codegen::camel(key);
                    let found = known.contains(key) || known.contains(&camel_key)
                        || dynamic_vars.iter().any(|d| d == key || d == &camel_key);
                    if !found {
                        let message = format!("{field} references variable « {key} », which doesn't exist: create it in App State or edit the text.");
                        if !out.iter().any(|d| d.at == Some((owner, n.id)) && d.message == message) {
                            out.push(Diagnostic { severity: Severity::Error, message, at: Some((owner, n.id)), blocks_export: false, file: None });
                        }
                    }
                }
            }
            for child in &n.children {
                walk_node(owner, child, known, dynamic_vars, is_bare_ident, out);
            }
            if pushed {
                dynamic_vars.truncate(dynamic_vars.len().saturating_sub(3));
            }
        }
        let mut dynamic_vars = vec![];
        walk_node(owner, root, &local, &mut dynamic_vars, &is_bare_ident, out);
    };

    for pg in &p.pages {
        let mut known = global_names.clone();
        for var in pg.state.iter().chain(&pg.params) {
            known.insert(var.name.clone());
            known.insert(crate::export::codegen::camel(&var.name));
        }
        collect_outputs(&pg.on_load, &mut known);
        collect_outputs(&pg.on_dispose, &mut known);
        pg.root.walk(&mut |n| for f in &n.flows { collect_outputs(&f.actions, &mut known); });
        for slot in pg.slots() {
            slot.walk(&mut |n| for f in &n.flows { collect_outputs(&f.actions, &mut known); });
        }
        for block in p.action_blocks.iter().filter(|b| b.page == Some(pg.id)) {
            collect_outputs(&block.actions, &mut known);
        }
        check_owner(pg.id, &pg.root, known, &mut v);
    }
    for c in &p.components {
        let mut known = global_names.clone();
        for var in c.root.inspector.component_state.iter().chain(&c.root.inspector.component_parameters) {
            known.insert(var.name.clone());
            known.insert(crate::export::codegen::camel(&var.name));
        }
        collect_outputs(&c.root.inspector.component_on_init, &mut known);
        collect_outputs(&c.root.inspector.component_on_dispose, &mut known);
        c.root.walk(&mut |n| for f in &n.flows { collect_outputs(&f.actions, &mut known); });
        for block in p.action_blocks.iter().filter(|b| b.page == Some(c.id)) {
            collect_outputs(&block.actions, &mut known);
        }
        check_owner(c.id, &c.root, known, &mut v);
    }
    v
}

pub fn custom_code_reference_errors(p: &Project) -> Vec<Diagnostic> {
    use crate::editor::data::sources::{exportable, is_server, source_path, UPLOADED_FILE_IMPORT};
    use crate::export::codegen::{custom_rewrite, pascal, standard::{parts, Part}};
    use std::collections::HashSet;

    let mut v = vec![];
    let dart_files: Vec<_> = p.custom_code.iter().filter(|f| !f.exclude && !is_server(f) && exportable(f, &p.custom_code)).collect();
    if dart_files.is_empty() { return v; }

    let known_structs: HashSet<String> = p.data_types.iter().map(|d| format!("{}Struct", pascal(&d.name))).collect();
    let known_records: HashSet<String> = p.collections.iter().map(|c| crate::action::export::record_class(&c.name)).collect();
    let firebase_ready = crate::setting::project_setup::firebase::export::ready(p);
    let uploads_ready = crate::action::export::uploads_exported(p);

    let mut declared_custom: HashSet<String> = HashSet::new();
    let mut exported_paths: HashSet<String> = HashSet::from([
        "/custom_code/actions/index.dart".into(),
        "/custom_code/widgets/index.dart".into(),
        "/custom_code/functions/index.dart".into(),
        UPLOADED_FILE_IMPORT.into(),
    ]);
    for f in &dart_files {
        let sp = source_path(f);
        exported_paths.insert(format!("/{}", sp.trim_start_matches("lib/")));
        declared_custom.insert(f.name.clone());
        declared_custom.insert(pascal(&f.name));
        declared_custom.extend(custom_rewrite::top_level_names(&f.source));
    }

    let line_of = |src: &str, byte_idx: usize| -> usize {
        src[..byte_idx.min(src.len())].bytes().filter(|&b| b == b'\n').count() + 1
    };

    for file in &dart_files {
        let path = source_path(file);
        let src = &file.source;
        let mut seen_msgs: HashSet<String> = HashSet::new();
        let mut push = |line: usize, msg: String| {
            if seen_msgs.insert(msg.clone()) {
                v.push(Diagnostic {
                    severity: Severity::Error,
                    message: format!("{path}:{line}: {msg}"),
                    at: None,
                    blocks_export: false,
                    file: Some((path.clone(), line)),
                });
            }
        };

        // 1. Check local /custom_code/... imports
        for (idx, line_str) in src.lines().enumerate() {
            let trimmed = line_str.trim_start();
            let Some(rest) = trimmed.strip_prefix("import '").or_else(|| trimmed.strip_prefix("import \"")) else { continue };
            let Some((uri, _)) = rest.split_once(['\'', '"']) else { continue };
            let normalized = uri.replace("/custom_code/custom_widget/", "/custom_code/widgets/");
            if normalized.starts_with("/custom_code/") && !exported_paths.contains(&normalized) {
                push(idx + 1, format!("Imported file '{uri}' does not exist in Custom Code: add it under Code Files or remove the import."));
            }
        }

        // 2. Check package:wakelock_plus + legacy Wakelock.
        let imports_wakelock_plus = src.contains("package:wakelock_plus/");

        // 3. Scan Dart code tokens (ignoring strings & comments)
        for (range, part) in parts(src) {
            if part != Part::Code { continue; }
            let chunk = &src[range.clone()];
            let bytes = chunk.as_bytes();
            let mut i = 0;
            while i < bytes.len() {
                if bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' {
                    let start = i;
                    while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') { i += 1; }
                    let word = &chunk[start..i];
                    let abs = range.start + start;
                    let after_dot = start > 0 && bytes[start - 1] == b'.';
                    if !after_dot {
                        if let Some(base) = word.strip_suffix("Struct").filter(|b| !b.is_empty() && b.starts_with(|c: char| c.is_ascii_uppercase())) {
                            if !known_structs.contains(word) && !declared_custom.contains(word) && word != "FFStruct" && word != "BaseStruct" {
                                push(line_of(src, abs), format!("Data Type « {base} » does not exist (referenced as '{word}'): recreate it in Data Types or remove this reference."));
                            }
                        } else if let Some(base) = word.strip_suffix("Record").filter(|b| !b.is_empty() && b.starts_with(|c: char| c.is_ascii_uppercase())) {
                            if !declared_custom.contains(word) && word != "FirestoreRecord" && (!firebase_ready || !known_records.contains(word)) {
                                let why = if !firebase_ready {
                                    "Firebase is not enabled/configured in Settings › Backend › Firebase"
                                } else {
                                    "no matching Firestore collection exists in Firestore"
                                };
                                push(line_of(src, abs), format!("'{word}' cannot be resolved ({why}): configure Firestore collection « {base} » or remove this reference."));
                            }
                        } else if word == "uploadData" && bytes.get(i).copied() == Some(b'(') && !uploads_ready && !declared_custom.contains("uploadData") {
                            push(line_of(src, abs), "Calls 'uploadData(...)', which requires Firebase Storage, Supabase Storage, or Appwrite Storage enabled in Settings › Backend.".into());
                        } else if imports_wakelock_plus && word == "Wakelock" && bytes.get(i).copied() == Some(b'.') && !declared_custom.contains("Wakelock") {
                            push(line_of(src, abs), "Calls 'Wakelock.*' while importing 'wakelock_plus': rename 'Wakelock' to 'WakelockPlus'.".into());
                        }
                    }
                } else {
                    i += 1;
                }
            }
        }

        // 4. Check unrewritten FFButtonWidget (incompatible with FullButton when async loading wasn't rewritten)
        let (rewritten, _) = custom_rewrite::to_standard(p, src);
        let ff_btn = crate::export::codegen::Names::FLUTTERFLOW.button;
        if let Some(pos) = rewritten.find(ff_btn) {
            push(line_of(&rewritten, pos), format!("Uses legacy '{ff_btn}' which could not be auto-converted (async loading indicator): replace with ElevatedButton or pass showLoadingIndicator: false."));
        }
    }
    v
}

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

#[derive(Clone, Debug, PartialEq)]
pub enum Place {
    Widget(u64, u64),
    File(String, usize),
    Settings(&'static str),
    AppState,
    DataTypes,
    ApiCalls,
    Theme,
    Nowhere,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub title: String,
    pub message: String,
    pub place: Place,
}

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
    ("Mobile Deployment App Store", Some("Mobile Deployment")),
    ("App Store Setup", Some("Mobile Deployment")),
    ("Publish as Library", Some("Publish as Library")),
    ("Dynamic Links", Some("DYNAMIC LINKS > Setup")),
    ("Supabase Setup", Some("Supabase")),
    ("Appwrite Setup", Some("Appwrite")),
    ("SQLite Configuration", Some("SQLite")),
    ("Algolia Config", Some("Algolia")),
    ("Gemini Config", Some("Dev Environments")),
    ("GenUI Chat Configuration", Some("Firebase")),
    ("AdMob Config", Some("AdMob")),
    ("One Signal Config", Some("OneSignal")),
    ("Payments", None),
    ("Widget Configuration", None),
    ("GenUI Chat Configuration", None),
];

pub const STARTS: &[(&str, &str)] = &[
    ("Permission message is missing for ", "Permissions"),
    ("Dynamic Links needs ", "Dynamic Links"),
    ("Missing API Key for Gemini", "Gemini Config"),
];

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
        if crate::widget::data_table::ISSUES.contains(&message) {
            return Entry { title: "Data Table Config".into(), message: message.to_string(), place: Place::Widget(owner, node) };
        }
        let owner_info = p
            .page(owner)
            .map(|pg| (pg.name.clone(), pg.root.find(node).or_else(|| pg.slots().into_iter().find_map(|s| s.find(node)))))
            .or_else(|| p.component(owner).map(|c| (c.name.clone(), c.root.find(node))));
        let title = match owner_info {
            Some((name, Some(n))) if node != 0 => {
                if !n.name.trim().is_empty() {
                    format!("{name} › {} « {} »", n.kind.label(), n.name.trim())
                } else {
                    format!("{name} › {} #{node}", n.kind.label())
                }
            }
            Some((name, _)) => name,
            None => "Project".into(),
        };
        let message = message.strip_prefix("Layout: ").unwrap_or(message);
        return Entry { title, message: message.to_string(), place: Place::Widget(owner, node) };
    }
    if let Some((path, line)) = &d.file {
        let short = path.strip_prefix("lib/").unwrap_or(path);
        let raw = message.strip_prefix(path.as_str())
            .map(|rest| rest.trim_start_matches(|c: char| c == ':' || c.is_ascii_digit()).trim_start())
            .filter(|rest| !rest.is_empty()).unwrap_or(message);
        if path == "pubspec.yaml" {
            return Entry {
                title: "Project Dependencies (pubspec.yaml)".into(),
                message: explain_analyzer_message(raw),
                place: Place::Settings("Project Dependencies"),
            };
        }
        let names = &crate::export::codegen::Names::STANDARD;
        if let Some(pg) = p.pages.iter().find(|pg| format!("lib/{}", names.page_path(&pg.name)) == *path) {
            let title = if *line > 0 { format!("{} ({short}:{line})", pg.name) } else { format!("{} ({short})", pg.name) };
            return Entry { title, message: explain_analyzer_message(raw), place: Place::Widget(pg.id, 0) };
        }
        if let Some(c) = p.components.iter().find(|c| format!("lib/{}", names.component_path(&c.name)) == *path) {
            let title = if *line > 0 { format!("{} ({short}:{line})", c.name) } else { format!("{} ({short})", c.name) };
            return Entry { title, message: explain_analyzer_message(raw), place: Place::Widget(c.id, 0) };
        }
        if path == "lib/app_state.dart" {
            return Entry { title: "App State".into(), message: explain_analyzer_message(raw), place: Place::AppState };
        }
        if path.starts_with("lib/backend/schema/structs/") {
            return Entry { title: "Data Types".into(), message: explain_analyzer_message(raw), place: Place::DataTypes };
        }
        if path.starts_with("lib/backend/api_requests/") {
            return Entry { title: "API Calls".into(), message: explain_analyzer_message(raw), place: Place::ApiCalls };
        }
        if path == &format!("lib/{}", names.support(names.theme_file)) {
            return Entry { title: "Theme".into(), message: explain_analyzer_message(raw), place: Place::Theme };
        }
        if path.starts_with("lib/l10n/") || path == &format!("lib/{}", names.support("internationalization.dart")) {
            return Entry { title: "Languages".into(), message: explain_analyzer_message(raw), place: Place::Settings("Languages") };
        }
        if path == "lib/firebase_options.dart" || path.starts_with("lib/backend/firebase") || path.starts_with("lib/auth/firebase_auth/") {
            return Entry { title: "Firebase Setup".into(), message: explain_analyzer_message(raw), place: Place::Settings("Firebase") };
        }
        if path.starts_with("lib/backend/supabase/") || path.starts_with("lib/auth/supabase_auth/") {
            return Entry { title: "Supabase Setup".into(), message: explain_analyzer_message(raw), place: Place::Settings("Supabase") };
        }
        if path.starts_with("lib/backend/appwrite/") || path.starts_with("lib/auth/appwrite_auth/") {
            return Entry { title: "Appwrite Setup".into(), message: explain_analyzer_message(raw), place: Place::Settings("Appwrite") };
        }
        if path.starts_with("lib/backend/sqlite/") {
            return Entry { title: "SQLite Configuration".into(), message: explain_analyzer_message(raw), place: Place::Settings("SQLite") };
        }
        let title = if *line > 0 { format!("{short}:{line}") } else { short.to_string() };
        return Entry { title, message: explain_analyzer_message(raw), place: Place::File(path.clone(), *line) };
    }
    if let Some((name, rest)) = message.split_once(": ").filter(|(name, _)| !name.is_empty() && name.len() <= 48 && !name.contains(['.', '«', '\n'])) {
        return Entry { title: name.to_string(), message: rest.to_string(), place: Place::Nowhere };
    }
    Entry { title: "Project".into(), message: message.to_string(), place: Place::Nowhere }
}

pub fn explain_analyzer_message(message: &str) -> String {
    if let Some(rest) = message.strip_prefix("Target of URI doesn't exist: '") {
        if let Some((uri, _)) = rest.split_once('\'') {
            if let Some(pkg) = uri.strip_prefix("package:").and_then(|u| u.split('/').next()) {
                return format!("{message} — package « {pkg} » is missing or incompatible (check Settings › Project Dependencies).");
            }
            if uri.starts_with("/custom_code/") {
                return format!("{message} — imported file is missing from Custom Code › Code Files.");
            }
        }
    }
    for prefix in ["The name '", "Undefined name '", "Undefined class '"] {
        if let Some(rest) = message.strip_prefix(prefix) {
            if let Some((sym, _)) = rest.split_once('\'') {
                if let Some(base) = sym.strip_suffix("Struct").filter(|b| !b.is_empty()) {
                    return format!("{message} — Data Type « {base} » is missing or was deleted in Data Types.");
                }
                if let Some(base) = sym.strip_suffix("Record").filter(|b| !b.is_empty()) {
                    return format!("{message} — Firestore collection « {base} » is missing or Firebase is not enabled in Settings › Backend.");
                }
            }
        }
    }
    message.to_string()
}

pub fn describe(p: &Project, d: &Diagnostic) -> String {
    let Some((owner, node)) = d.at else { return d.message.clone() };
    let found = p
        .page(owner)
        .map(|pg| (&pg.name, pg.root.find(node).or_else(|| pg.slots().into_iter().find_map(|s| s.find(node)))))
        .or_else(|| p.component(owner).map(|c| (&c.name, c.root.find(node))));
    let Some((name, n)) = found else {
        return d.message.clone();
    };
    match n {
        Some(n) if node != 0 => format!("{name} › {:?} #{node}: {}", n.kind, d.message),
        _ => format!("{name}: {}", d.message),
    }
}
