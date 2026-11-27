//! One list of a project's problems for every place that shows them (PLAN_MIGRATION.md, phase 2): the editor's
//! status bar, the export, `--check-project` and the agent's get_diagnostics.

pub use fullapp_build_core::core::diagnostics::*;
use crate::core::model::Project;

/// Every problem of the project: what blocks the export, then the editor's own checks (FlowApp::project_issues).
/// A message both give is listed once.
pub fn of_project(p: &Project) -> Vec<Diagnostic> {
    // The status bar asks on every frame: the checks that cost a pass over the project are kept by its fingerprint.
    let key = crate::export::gen_cache::project_fingerprint(p);
    let mut groups = blocking_groups(p);
    // The widgets' own problems are listed at their widget (the export's report says them with their page).
    groups.remove(INSPECTOR_GROUP);
    let mut v: Vec<Diagnostic> = groups
        .into_iter()
        .flatten()
        .chain(missing_media(p))
        .map(|message| Diagnostic { severity: Severity::Error, message, at: None, blocks_export: true, file: None })
        .chain(crate::editor::property::inspector::widget_errors(p).into_iter().map(|(owner, node, message)| Diagnostic { severity: Severity::Error, message, at: Some((owner, node)), blocks_export: true, file: None }))
        .collect();
    v.extend(reference_errors_keyed(p, Some(key)));
    // What Dart's analyzer found in the custom code at its last check (crate::editor::code::check): the app won't compile. The
    // export doesn't refuse it (the code is the person's, as in FlutterFlow); Local Run stops on it.
    for e in crate::editor::code::check::known_errors(p) {
        v.push(Diagnostic { severity: Severity::Error, message: e.describe(), at: None, blocks_export: false, file: Some((e.path.clone(), e.line)) });
    }
    // FlutterFlow's names left in the custom code (codegen::custom_rewrite): what to write instead, at its line.
    for (_, path, line, message) in crate::export::codegen::custom_rewrite::project_leftovers(p) {
        v.push(Diagnostic { severity: Severity::Warning, message: format!("{path}:{line}: {message}"), at: None, blocks_export: false, file: Some((path, line)) });
    }
    // APP SETTINGS (Authentication, Push Notifications, Live Activities, deployment, library): the original's issues.
    for (severity, message) in crate::setting::app_setting::issues(p) {
        let severity = if severity >= 2 { Severity::Error } else { Severity::Warning };
        v.push(Diagnostic { severity, message, at: None, blocks_export: false, file: None });
    }
    for (severity, message, at) in crate::studio::FlowApp::project_issues(p) {
        // The same message on another widget is another problem: only an export check without a place merges.
        if let Some(d) = v.iter_mut().find(|d| d.blocks_export && (d.at.is_none() || d.at == at) && d.message == message) {
            d.at = at;
            continue;
        }
        // Two actions of a flow with the same problem (two Log Firebase Event without Firebase) are one message there.
        if v.iter().any(|d| !d.blocks_export && d.at == at && d.message == message) { continue; }
        let severity = match severity { 2 => Severity::Error, 1 => Severity::Warning, _ => Severity::Suggestion };
        v.push(Diagnostic { severity, message, at, blocks_export: false, file: None });
    }
    // Settings › Permissions: a permission turned on without its message (FlutterFlow's « Permissions » errors). The
    // export still runs: it writes the permission's default message.
    for message in crate::setting::project_setup::permission::page::issues(p) {
        v.push(Diagnostic { severity: Severity::Error, message, at: None, blocks_export: false, file: None });
    }
    // Flutter's constraint errors the app would meet laying a page out (an Expanded in a scrollable Column, a Fill
    // width in a Row…), found before the export (doc/phase5/conception_mise_en_page.md § 3.8).
    for (page, node, message) in crate::render::layout::diagnose_keyed(p, key) {
        v.push(Diagnostic { severity: Severity::Warning, message: format!("Layout: {message}"), at: Some((page, node)), blocks_export: false, file: None });
    }
    v
}

pub trait DocDiagnostics {
    fn diagnostics(&self) -> std::rc::Rc<Vec<Diagnostic>>;
}

impl DocDiagnostics for crate::core::edit::Doc {
    fn diagnostics(&self) -> std::rc::Rc<Vec<Diagnostic>> {
        let key = (self.revision(), crate::editor::code::check::generation());
        if let Some((revision, checked, at, v)) = &*self.state.diagnostics.borrow() {
            if (*revision, *checked) == key && at.elapsed() < crate::core::edit::DISK_CHECK {
                return v.clone();
            }
        }
        let v = std::rc::Rc::new(of_project(self));
        *self.state.diagnostics.borrow_mut() = Some((key.0, key.1, std::time::Instant::now(), v.clone()));
        v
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
            let mut p = crate::core::model::Project::blank("Package");
            p.package_name = name.into();
            let groups = export_groups(&p);
            assert!(groups.iter().flatten().any(|e| e.starts_with(&format!("Package name « {name} »"))), "{name}: {groups:?}");
        }
        // FlutterFlow's messages for the project's name, from which the pubspec's comes (7.2.41: shots/chasse-bugs/ff/C9).
        use crate::core::model::project_name_error as e;
        assert_eq!(e("class").as_deref(), Some("Project name invalid as it is a reserved keyword in Dart."));
        assert_eq!(e("123abc").as_deref(), Some("Project name has to start with a letter."));
        assert_eq!(e("My-App"), None);
        assert_eq!(e("FullApp chasse bugs"), None);
        assert_eq!(e("abc").as_deref(), Some("Project name must be at least 4 characters long."));
        assert_eq!(e("").as_deref(), Some("Project name cannot be empty."));
        assert_eq!(e("Mon été").as_deref(), Some("Name can only have letters, numbers or hyphens."));
        assert_eq!(e("Flutter").as_deref(), Some("Project name cannot be \"Flutter\""));
        let mut p = crate::core::model::Project::blank("Package");
        p.package_name = "my_shop_2".into();
        assert!(export_groups(&p).iter().all(|g| g.is_empty()));
        for (project, package) in [("123 Shop", "app_123_shop"), ("Class", "class_app"), ("Flutter", "flutter_app"), ("Été 2026", "t_2026"), ("My Shop", "my_shop"), ("FullApp chasse bugs", "full_app_chasse_bugs"), ("HTMLParser", "html_parser")] {
            assert_eq!(crate::core::model::package_for(project), package);
            assert!(package_name_error(package).is_none(), "{package}");
        }
    }

    /// An action that runs an action block that doesn't exist was exported as an empty function, without a word; it
    /// is an error now, as an action without its custom code is.
    #[test]
    fn an_action_block_that_doesn_t_exist_is_an_error() {
        use crate::core::model::{Action, ActionFlow, Kind, Node, Trigger};
        let mut p = crate::core::model::Project::blank("Blocks");
        let mut call = crate::action::new_call(crate::action::def("action_block").unwrap());
        call.params.insert("name".into(), "saveAll".into());
        let mut periodic = crate::action::new_call(crate::action::def("start_periodic_action").unwrap());
        periodic.params.insert("block".into(), "tick".into());
        let mut button = Node::new(Kind::Button);
        button.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::Do(call), Action::Do(periodic)] });
        p.pages[0].root.children.push(button);
        let messages = |p: &crate::core::model::Project| of_project(p).into_iter().filter(|d| d.severity == Severity::Error).map(|d| d.message).collect::<Vec<_>>();
        let found = messages(&p);
        assert!(found.iter().any(|m| m.contains("Action Block has no action block selected")), "{found:?}");
        assert!(found.iter().any(|m| m.contains("Start Periodic Action runs the action block tick that doesn't exist")), "{found:?}");
        for name in ["saveAll", "tick"] {
            p.action_blocks.push(crate::core::model::ActionBlock { id: crate::core::model::new_id(), name: name.into(), description: String::new(), params: vec![], actions: vec![], page: None, callback: false });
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
        use crate::core::bindings::{Binding, Input, Source};
        use crate::core::model::{Component, Kind, Node, VarType, Variable};
        let mut p = crate::core::model::Project::blank("Refs");
        let mut card = Component { id: crate::core::model::new_id(), name: "Card".into(), root: Node::new(Kind::Container) };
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
        let page = crate::export::codegen::page_file(&p, &p.pages[0]).text;
        assert!(page.contains("CardWidget(clean: true, amount: 500000.0, createdAt: "), "{page}");
        for icon in ["FontAwesomeIcons.rotateRight.data", "FontAwesomeIcons.google.data", "FontAwesomeIcons.solidBell.data", "Icons.home"] {
            assert!(page.contains(icon), "{icon}: {page}");
        }
        assert!(crate::export::codegen::uses_font_awesome(&p));
        let card_file = crate::export::codegen::all_files(&p).into_iter().find(|f| f.path.contains("card_widget.dart")).unwrap().text;
        assert!(card_file.contains("((createdAt ?? DateTime.now())).toString()"), "{card_file}");
        // A query of an API call the project no longer has: no import of a calls' file that isn't written.
        p.pages[0].root.inspector.backend = Some(crate::editor::property::inspector::BackendQuery { kind: crate::editor::property::inspector::QueryKind::Api, source: "gone".into(), ..Default::default() });
        let runtime = crate::editor::property::inspector_export::files(&p).remove(0).text;
        assert!(!runtime.contains("api_calls.dart"), "{runtime}");
    }

    /// A theme colour deleted from the theme while a widget still uses it was written `context.appColors.brand`, which
    /// doesn't compile, and nothing said so; a text style the theme doesn't have (a project file, the agent) the same.
    /// Each is an error at its widget (the page for its background) that blocks the export; a colour kept by a setting
    /// that's off (a gradient's end without the gradient) isn't written, so isn't one.
    #[test]
    fn a_theme_color_or_style_the_theme_lacks_is_an_error_at_its_widget() {
        use crate::core::model::{ColorRef, Kind, Node, ThemeColor};
        let mut p = crate::core::model::Project::blank("Theme");
        p.theme.colors.push(ThemeColor { name: "Brand".into(), light: [1, 2, 3, 255], dark: [1, 2, 3, 255] });
        let mut filled = Node::new(Kind::Container);
        *filled.props.fill_mut() = ColorRef::theme("Brand");
        let mut unused = Node::new(Kind::Container);
        *unused.props.gradient_to_mut() = ColorRef::theme("Brand");
        let mut title = Node::new(Kind::Text);
        *title.props.style_mut() = "Title Large".into();
        let (filled_id, title_id) = (filled.id, title.id);
        p.pages[0].root.children = vec![filled, unused, title];
        p.pages[0].background = ColorRef::theme("Brand");
        assert!(of_project(&p).iter().all(|d| !d.message.contains("theme")), "{:?}", of_project(&p));
        p.theme.colors.retain(|c| c.name != "Brand");
        p.theme.styles.retain(|s| s.name != "Title Large");
        let page = crate::export::codegen::page_file(&p, &p.pages[0]).text;
        assert!(page.contains("context.appColors.brand") && page.contains("context.appTextStyles.titleLarge"), "{page}");
        let expected = [
            format!("HomePage › Container #{filled_id}: the theme color « Brand » doesn't exist: choose it again"),
            format!("HomePage › Text #{title_id}: the theme text style « Title Large » doesn't exist: choose it again"),
            "HomePage: the theme color « Brand » doesn't exist: choose it again".to_string(),
        ];
        let errors: Vec<String> = of_project(&p).iter().filter(|d| d.blocks_export && d.message.contains("theme")).map(|d| describe(&p, d)).collect();
        assert_eq!(errors, expected);
        assert_eq!(export_groups(&p).into_iter().find(|g| !g.is_empty()).unwrap(), expected);
        // A colour of every new theme, which the generator writes itself where a widget leaves it unset (a text
        // field's focused border), taken out of the theme by a file or the agent: said at the widget that writes it.
        let mut q = crate::core::model::Project::blank("Theme");
        // Every widget of the palette, new, and each colour of the theme taken out in turn: those whose code writes it
        // without naming it are said, at themselves.
        q.pages[0].root.children = crate::core::model::PALETTE.iter().flat_map(|c| c.kinds.iter()).map(|k| Node::new(*k)).collect();
        let mut at_widgets = vec![];
        for color in crate::core::model::Theme::default().colors {
            let mut r = q.clone();
            r.theme.colors.retain(|c| c.name != color.name);
            let errors: Vec<String> = of_project(&r).iter().filter(|d| d.blocks_export && d.message.contains("theme")).map(|d| describe(&r, d)).collect();
            let suffix = format!(": the theme color « {} » doesn't exist and the code uses it: add it to the theme again", color.name);
            at_widgets.extend(errors.into_iter().filter(|e| e.starts_with("HomePage › ") && e.ends_with(&suffix)));
        }
        assert!(!at_widgets.is_empty());
        // Not a parent for what its children write.
        assert!(at_widgets.iter().all(|e| !e.contains("Column")), "{at_widgets:?}");
    }

    #[test]
    fn a_missing_image_blocks_the_export_and_shows_in_the_list() {
        let mut p = crate::core::model::Project::blank("Media");
        p.assets.push("/nowhere/logo.png".into());
        let d = of_project(&p);
        assert!(d.iter().any(|d| d.blocks_export && d.message == "logo.png: Image unavailable (no file at /nowhere/logo.png)"), "{d:?}");
    }

    #[test]
    fn a_message_from_both_lists_is_given_once() {
        for f in std::fs::read_dir(crate::repo::root().join("golden/project")).unwrap().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "json")) {
            let p = crate::core::model::project_from_json(&std::fs::read_to_string(f.path()).unwrap()).unwrap();
            let d = of_project(&p);
            for (i, a) in d.iter().enumerate() {
                assert!(!d[i + 1..].iter().any(|b| b.message == a.message && b.at == a.at), "{}: {} twice", p.name, a.message);
            }
        }
    }

    #[test]
    fn a_new_blank_project_has_no_issues() {
        // FlutterFlow's « Create Blank » project (an empty HomePage) shows « No issues » in the bottom bar.
        let p = crate::core::model::project_from_template("Blank", "mytesta");
        assert_eq!(of_project(&p), vec![]);
    }

    #[test]
    fn the_issues_panel_names_the_source_and_the_page_of_each_problem() {
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        let d = |severity, message: &str| Diagnostic { severity, message: message.into(), at: None, blocks_export: false, file: None };
        // A settings check: "<source>: <message>" or "<source> — <message>".
        let e = entry(&p, &d(Severity::Error, "Stripe Config: Missing Test Secret Key for Stripe Payments"));
        assert_eq!((e.title.as_str(), e.message.as_str(), e.place), ("Stripe Config", "Missing Test Secret Key for Stripe Payments", Place::Settings("Stripe")));
        let e = entry(&p, &d(Severity::Error, "Auth Setup — Choose an authentication type to set up sign in."));
        assert_eq!((e.title.as_str(), e.place), ("Auth Setup", Place::Settings("Authentication")));
        let e = entry(&p, &d(Severity::Warning, "Dynamic Links: add the Apple Team ID, or iOS opens links in the browser."));
        assert_eq!(e.place, Place::Settings("DYNAMIC LINKS > Setup"));
        // The settings checks of this branch.
        crate::core::project_setting::env::MANAGE.set_rows(&mut p, &[vec!["Staging".into()]]);
        p.env_values.push(crate::editor::data::schema::EnvValue { name: "apiBaseUrl".into(), values: vec!["a".into(), String::new(), String::new()], ..Default::default() });
        crate::core::project_setting::perm::on("Camera").set(&mut p, true);
        let all: Vec<Entry> = of_project(&p).iter().map(|d| entry(&p, d)).collect();
        assert!(all.iter().any(|e| e.title == "Environment Values Config" && e.message == "Value apiBaseUrl has no value set in environment Staging." && e.place == Place::Settings("Dev Environments")), "{all:?}");
        for e in &all { assert!(e.place != Place::Nowhere, "{e:?}"); }
        // Every source names a settings page that exists.
        for (_, section) in SOURCES { if let Some(s) = section { assert!(crate::gate::settings_parity::section_index(s).is_some(), "{s}"); } }
        // A widget's problem: its page; a custom code's: its file.
        let page = p.pages[0].id;
        let e = entry(&p, &Diagnostic { at: Some((page, 0)), ..d(Severity::Warning, "Layout: something") });
        assert_eq!((e.title.as_str(), e.message.as_str(), e.place), ("HomePage", "something", Place::Widget(page, 0)));
        let e = entry(&p, &Diagnostic { file: Some(("lib/custom_code/actions/a.dart".into(), 3)), ..d(Severity::Error, "lib/custom_code/actions/a.dart:3:7: Undefined name (undefined_identifier)") });
        assert_eq!((e.title.as_str(), e.message.as_str()), ("a.dart", "Undefined name (undefined_identifier)"));
    }
}
