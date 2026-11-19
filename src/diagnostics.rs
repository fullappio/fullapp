//! One list of a project's problems for every place that shows them (PLAN_MIGRATION.md, phase 2): the editor's
//! status bar, the export, `--check-project` and the agent's get_diagnostics.

use crate::model::Project;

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
    /// The file of the app and the line, for an error Dart's analyzer found in the custom code (crate::code_check):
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
const INSPECTOR_GROUP: usize = 2;

/// `export_groups` but the references (`reference_errors`, which `of_project` lists with their place).
fn blocking_groups(p: &Project) -> Vec<Vec<String>> {
    vec![
        crate::document_names::project_errors(p),
        crate::file_editor::project_errors(p),
        crate::inspector::project_errors(p),
        crate::sources::cloud_package_error(p).into_iter().collect(),
        crate::custom::project_errors(p),
        p.custom_code.iter().filter_map(|file| crate::sources::source_error(file, &p.custom_code).map(|error| format!("{}: {error}", file.name))).collect(),
        // Dart code that isn't (a stray line, an unclosed bracket); an excluded file isn't compiled, a Cloud Function
        // isn't Dart.
        p.custom_code.iter().filter(|file| !file.exclude && file.category != "Cloud Functions")
            .filter_map(|file| crate::custom::syntax_error(&file.source).map(|error| format!("{}: {error}", file.name))).collect(),
    ]
}

/// Images the project uses that aren't on disk (the export can't copy them).
pub fn missing_media(p: &Project) -> Vec<String> {
    crate::media::sources(p)
        .into_iter()
        .filter(|source| !crate::media::is_remote(source) && !crate::media::local_path(source).exists())
        // A custom shader's .frag file (Shader Asset) is a shader, not an image.
        .map(|source| format!("{}: {} unavailable (no file at {source})", crate::media::name(&source), if source.to_lowercase().ends_with(".frag") { "Shader" } else { "Image" }))
        .collect()
}

/// Every problem of the project: what blocks the export, then the editor's own checks (FlowApp::project_issues).
/// A message both give is listed once.
pub fn of_project(p: &Project) -> Vec<Diagnostic> {
    let mut groups = blocking_groups(p);
    // The widgets' own problems are listed at their widget (the export's report says them with their page).
    groups.remove(INSPECTOR_GROUP);
    let mut v: Vec<Diagnostic> = groups
        .into_iter()
        .flatten()
        .chain(missing_media(p))
        .map(|message| Diagnostic { severity: Severity::Error, message, at: None, blocks_export: true, file: None })
        .chain(crate::inspector::widget_errors(p).into_iter().map(|(owner, node, message)| Diagnostic { severity: Severity::Error, message, at: Some((owner, node)), blocks_export: true, file: None }))
        .collect();
    v.extend(reference_errors(p));
    // What Dart's analyzer found in the custom code at its last check (crate::code_check): the app won't compile. The
    // export doesn't refuse it (the code is the person's, as in FlutterFlow); Local Run stops on it.
    for e in crate::code_check::known_errors(p) {
        v.push(Diagnostic { severity: Severity::Error, message: e.describe(), at: None, blocks_export: false, file: Some((e.path.clone(), e.line)) });
    }
    // FlutterFlow's names left in the custom code (codegen::custom_rewrite): what to write instead, at its line.
    for (_, path, line, message) in crate::codegen::custom_rewrite::project_leftovers(p) {
        v.push(Diagnostic { severity: Severity::Warning, message: format!("{path}:{line}: {message}"), at: None, blocks_export: false, file: Some((path, line)) });
    }
    for (severity, message, at) in crate::app::FlowApp::project_issues(p) {
        // The same message on another widget is another problem: only an export check without a place merges.
        if let Some(d) = v.iter_mut().find(|d| d.blocks_export && (d.at.is_none() || d.at == at) && d.message == message) {
            d.at = at;
            continue;
        }
        let severity = match severity { 2 => Severity::Error, 1 => Severity::Warning, _ => Severity::Suggestion };
        v.push(Diagnostic { severity, message, at, blocks_export: false, file: None });
    }
    // Flutter's constraint errors the app would meet laying a page out (an Expanded in a scrollable Column, a Fill
    // width in a Row…), found before the export (docs/phase5/conception_mise_en_page.md § 3.8).
    for (page, node, message) in crate::layout::diagnose(p) {
        v.push(Diagnostic { severity: Severity::Warning, message: format!("Layout: {message}"), at: Some((page, node)), blocks_export: false, file: None });
    }
    v
}

/// What the export would write as Dart that doesn't compile, each with its place (they block the export): the code
/// expressions of the actions that can't be read (`code_expression_errors`), and the props set from a variable that
/// doesn't exist any more (`missing_variable_errors`).
pub fn reference_errors(p: &Project) -> Vec<Diagnostic> {
    let mut v = code_expression_errors(p);
    v.extend(missing_variable_errors(p));
    v.extend(unknown_icon_errors(p));
    v.extend(variable_name_errors(p));
    v.extend(generation_failures(p));
    let error = package_name_error(&p.package_name)
        .or_else(|| {
            // The dependencies the app needs (the generator leaves out one named like the package, whose imports
            // then failed: a package named "provider").
            let mut other = p.clone();
            other.package_name.clear();
            crate::project_settings::detected_dependencies(&other).iter().any(|d| d.name == p.package_name)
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
fn generation_failures(p: &Project) -> Vec<Diagnostic> {
    use crate::model::Action;
    let mut v = vec![];
    let mut check = |actions: &[Action], owner: u64, node: u64, name: &str| {
        crate::actions::walk(actions, &mut |a| {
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
        pg.root.walk(&mut |n| for f in &n.flows { check(&f.actions, pg.id, n.id, &n.display_name()) });
    }
    for c in &p.components {
        c.root.walk(&mut |n| for f in &n.flows { check(&f.actions, c.id, n.id, &n.display_name()) });
    }
    v
}

/// Dart's reserved words: no field, getter or parameter may take one of them.
const DART_RESERVED: &[&str] = &["assert", "break", "case", "catch", "class", "const", "continue", "default", "do", "else", "enum",
    "extends", "false", "final", "finally", "for", "if", "in", "is", "new", "null", "rethrow", "return", "super", "switch", "this",
    "throw", "true", "try", "var", "void", "while", "with"];

/// What is wrong with a variable's name for the generated code, after where it is (" « x »: … ", ": …"); None when it
/// can be used.
pub fn variable_name_problem(name: &str) -> Option<String> {
    // FlutterFlow's messages (variableNameValidator, 7.2.41: shots/chasse-bugs/ff/C8), for the names the generated
    // code can't use; FlutterFlow refuses these as they are typed, they come here from a file or an import.
    let dart = crate::codegen::camel(name);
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
/// word Dart keeps for itself (`FFAppState().class`), or two of one list with the same Dart name (a data type with
/// two fields `a`). The editor's panels refuse such names, but the agent's tools, an import or a file edited
/// elsewhere could still give them, and the export wrote an app that didn't compile.
fn variable_name_errors(p: &Project) -> Vec<Diagnostic> {
    use crate::model::Variable;
    let mut v = vec![];
    let check = |v: &mut Vec<Diagnostic>, what: &str, list: &[Variable], at: Option<(u64, u64)>| {
        let mut seen = std::collections::HashSet::new();
        for var in list {
            let dart = crate::codegen::camel(&var.name);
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
        let dart = crate::codegen::pascal(&d.name);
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
fn unknown_icon_errors(p: &Project) -> Vec<Diagnostic> {
    let mut v = vec![];
    let owners = p.pages.iter().map(|pg| (pg.id, &pg.root)).chain(p.components.iter().map(|c| (c.id, &c.root)));
    for (owner, root) in owners {
        root.walk(&mut |n| {
            if !crate::icon_picker::known(n.props.icon()) {
                let message = format!("the icon « {} » doesn't exist: choose it again", n.props.icon());
                v.push(Diagnostic { severity: Severity::Error, message, at: Some((owner, n.id)), blocks_export: true, file: None });
            }
        });
    }
    v
}

/// A prop set from a variable of the project (app state, a constant, a page's or component's parameter or state) that
/// doesn't exist (deleted, renamed, or a name an import kept): the export wrote `FFAppState().appBoard` or
/// `widget.voiceName`, which don't compile (VocoStar), and nothing said so.
fn missing_variable_errors(p: &Project) -> Vec<Diagnostic> {
    use crate::bindings::Source;
    let mut v = vec![];
    let owners = p.pages.iter().map(|pg| (pg.id, &pg.root)).chain(p.components.iter().map(|c| (c.id, &c.root)));
    for (owner, root) in owners {
        root.walk(&mut |n| {
            for (key, b) in &n.props.bindings {
                let checked = matches!(b.source, Source::AppState | Source::Constant | Source::PageState | Source::PageParameter | Source::ComponentParameter | Source::ComponentState);
                if checked && crate::bindings::declared(p, b).is_none() {
                    let message = format!("{key} is set from {} « {} », which doesn't exist: choose its variable again", b.source.label(), b.name);
                    v.push(Diagnostic { severity: Severity::Error, message, at: Some((owner, n.id)), blocks_export: true, file: None });
                }
            }
        });
    }
    v
}

/// Code expressions (`{{= …}}`, crate::code_expr) of the actions that can't be read: the export would write invalid Dart.
fn code_expression_errors(p: &Project) -> Vec<Diagnostic> {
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
                if let Some(e) = crate::code_expr::of_key(&rest[i + 2..i + j]).and_then(crate::code_expr::error) {
                    found.push(e);
                }
                rest = &rest[i + j + 2..];
            }
        }
        found
    };
    let mut v = vec![];
    let owners = p.pages.iter().map(|pg| (pg.id, &pg.root)).chain(p.components.iter().map(|c| (c.id, &c.root)));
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

#[cfg(test)]
mod tests {
    use super::*;

    /// pubspec.yaml's `name:` is the project's package name: one pub refuses ("My-App", "123abc", "class", "flutter", a
    /// package the app uses) passed the export, and `flutter pub get` failed. A name made from the project's name is
    /// always one pub takes.
    #[test]
    fn a_package_name_pub_refuses_blocks_the_export() {
        for name in ["", "My-App", "123abc", "été", "my app", "class", "flutter", "provider"] {
            let mut p = crate::model::Project::blank("Package");
            p.package_name = name.into();
            let groups = export_groups(&p);
            assert!(groups.iter().flatten().any(|e| e.starts_with(&format!("Package name « {name} »"))), "{name}: {groups:?}");
        }
        // FlutterFlow's messages for the project's name, from which the pubspec's comes (7.2.41: shots/chasse-bugs/ff/C9).
        use crate::model::project_name_error as e;
        assert_eq!(e("class").as_deref(), Some("Project name invalid as it is a reserved keyword in Dart."));
        assert_eq!(e("123abc").as_deref(), Some("Project name has to start with a letter."));
        assert_eq!(e("My-App"), None);
        assert_eq!(e("FlowCraft chasse bugs"), None);
        assert_eq!(e("abc").as_deref(), Some("Project name must be at least 4 characters long."));
        assert_eq!(e("").as_deref(), Some("Project name cannot be empty."));
        assert_eq!(e("Mon été").as_deref(), Some("Name can only have letters, numbers or hyphens."));
        assert_eq!(e("Flutter").as_deref(), Some("Project name cannot be \"Flutter\""));
        let mut p = crate::model::Project::blank("Package");
        p.package_name = "my_shop_2".into();
        assert!(export_groups(&p).iter().all(|g| g.is_empty()));
        for (project, package) in [("123 Shop", "app_123_shop"), ("Class", "class_app"), ("Flutter", "flutter_app"), ("Été 2026", "t_2026"), ("My Shop", "my_shop"), ("FlowCraft chasse bugs", "flow_craft_chasse_bugs"), ("HTMLParser", "html_parser")] {
            assert_eq!(crate::model::package_for(project), package);
            assert!(package_name_error(package).is_none(), "{package}");
        }
    }

    /// An action that runs an action block that doesn't exist was exported as an empty function, without a word; it
    /// is an error now, as an action without its custom code is.
    #[test]
    fn an_action_block_that_doesn_t_exist_is_an_error() {
        use crate::model::{Action, ActionFlow, Kind, Node, Trigger};
        let mut p = crate::model::Project::blank("Blocks");
        let mut call = crate::actions::new_call(crate::actions::def("action_block").unwrap());
        call.params.insert("name".into(), "saveAll".into());
        let mut periodic = crate::actions::new_call(crate::actions::def("start_periodic_action").unwrap());
        periodic.params.insert("block".into(), "tick".into());
        let mut button = Node::new(Kind::Button);
        button.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::Do(call), Action::Do(periodic)] });
        p.pages[0].root.children.push(button);
        let messages = |p: &crate::model::Project| of_project(p).into_iter().filter(|d| d.severity == Severity::Error).map(|d| d.message).collect::<Vec<_>>();
        let found = messages(&p);
        assert!(found.iter().any(|m| m.contains("Action Block has no action block selected")), "{found:?}");
        assert!(found.iter().any(|m| m.contains("Start Periodic Action runs the action block tick that doesn't exist")), "{found:?}");
        for name in ["saveAll", "tick"] {
            p.action_blocks.push(crate::model::ActionBlock { id: crate::model::new_id(), name: name.into(), description: String::new(), params: vec![], actions: vec![], page: None });
        }
        let found = messages(&p);
        assert!(!found.iter().any(|m| m.contains("action block")), "{found:?}");
    }

    /// What made VocoStar's export not compile (55 errors of `flutter analyze`, none listed by the builder): props set
    /// from variables that don't exist, and an icon that names none, are errors that block the export; typed values
    /// given to a component as text, a date shown by a Text, Font Awesome icons kept by their bare names, and a query of
    /// a deleted API call are written so that they compile.
    #[test]
    fn what_wrote_dart_that_doesnt_compile_is_fixed_or_said() {
        use crate::bindings::{Binding, Input, Source};
        use crate::model::{Component, Kind, Node, VarType, Variable};
        let mut p = crate::model::Project::blank("Refs");
        let mut card = Component { id: crate::model::new_id(), name: "Card".into(), root: Node::new(Kind::Container) };
        let mut created = Variable::new("createdAt", VarType::DateTime, "");
        created.required = true;
        card.root.inspector.component_parameters = vec![Variable::new("clean", VarType::Boolean, "false"), Variable::new("amount", VarType::Double, ""), created];
        let mut date = Node::new(Kind::Text);
        let mut by_param = Binding::new(Source::ComponentParameter, "createdAt");
        by_param.page = Some(card.id);
        // As VocoStar's import typed it.
        by_param.ty = Some(VarType::String);
        date.props.bindings.insert("text".into(), by_param);
        let mut gone = Node::new(Kind::Text);
        let mut missing = Binding::new(Source::ComponentParameter, "voiceName");
        missing.page = Some(card.id);
        missing.ty = Some(VarType::String);
        gone.props.bindings.insert("text".into(), missing);
        card.root.children = vec![date, gone];
        let mut instance = Node::new(Kind::ComponentRef);
        *instance.props.component_mut() = card.id;
        instance.inspector.component_arguments.insert("clean".into(), Input::literal(VarType::String, "true"));
        instance.inspector.component_arguments.insert("amount".into(), Input::literal(VarType::String, "500000"));
        let mut board = Node::new(Kind::Text);
        board.props.bindings.insert("text".into(), Binding { ty: Some(VarType::String), ..Binding::new(Source::AppState, "appBoard") });
        let mut icons: Vec<Node> = ["redoAlt", "google", "solidBell", "crownn", "home"].iter().map(|i| Node::new(Kind::Icon).with(|p| *p.icon_mut() = i.to_string())).collect();
        let crownn = icons[3].id;
        let board_id = board.id;
        p.pages[0].root.children = vec![instance, board];
        p.pages[0].root.children.append(&mut icons);
        p.components.push(card);
        let errors: Vec<String> = of_project(&p).into_iter().filter(|d| d.blocks_export && d.at.is_some()).map(|d| describe(&p, &d)).collect();
        assert!(errors.contains(&format!("HomePage › Text #{board_id}: text is set from App State « appBoard », which doesn't exist: choose its variable again")), "{errors:?}");
        assert!(errors.iter().any(|e| e.starts_with("Card › Text #") && e.ends_with("text is set from Component Parameters « voiceName », which doesn't exist: choose its variable again")), "{errors:?}");
        assert!(errors.contains(&format!("HomePage › Icon #{crownn}: the icon « crownn » doesn't exist: choose it again")), "{errors:?}");
        assert_eq!(errors.len(), 3, "{errors:?}");
        let refused = export_groups(&p).into_iter().find(|g| !g.is_empty()).unwrap();
        assert_eq!(refused.len(), 3, "{refused:?}");
        let page = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(page.contains("CardWidget(clean: true, amount: 500000.0, createdAt: "), "{page}");
        for icon in ["FontAwesomeIcons.rotateRight.data", "FontAwesomeIcons.google.data", "FontAwesomeIcons.solidBell.data", "Icons.home"] {
            assert!(page.contains(icon), "{icon}: {page}");
        }
        assert!(crate::codegen::uses_font_awesome(&p));
        let card_file = crate::codegen::all_files(&p).into_iter().find(|f| f.path.contains("card_widget.dart")).unwrap().text;
        assert!(card_file.contains("((widget.createdAt ?? DateTime.now())).toString()"), "{card_file}");
        // A query of an API call the project no longer has: no import of a calls' file that isn't written.
        p.pages[0].root.inspector.backend = Some(crate::inspector::BackendQuery { kind: crate::inspector::QueryKind::Api, source: "gone".into(), ..Default::default() });
        let runtime = crate::inspector_export::files(&p).remove(0).text;
        assert!(!runtime.contains("api_calls.dart"), "{runtime}");
    }

    #[test]
    fn a_missing_image_blocks_the_export_and_shows_in_the_list() {
        let mut p = crate::model::Project::blank("Media");
        p.assets.push("/nowhere/logo.png".into());
        let d = of_project(&p);
        assert!(d.iter().any(|d| d.blocks_export && d.message == "logo.png: Image unavailable (no file at /nowhere/logo.png)"), "{d:?}");
    }

    #[test]
    fn a_message_from_both_lists_is_given_once() {
        for f in std::fs::read_dir("golden/projects").unwrap().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "json")) {
            let p = crate::model::project_from_json(&std::fs::read_to_string(f.path()).unwrap()).unwrap();
            let d = of_project(&p);
            for (i, a) in d.iter().enumerate() {
                assert!(!d[i + 1..].iter().any(|b| b.message == a.message && b.at == a.at), "{}: {} twice", p.name, a.message);
            }
        }
    }
}
