pub use fullapp_build_core::core::diagnostics::*;
use crate::core::model::Project;

pub fn of_project(p: &Project) -> Vec<Diagnostic> {
    let key = crate::export::gen_cache::project_fingerprint(p);
    let mut groups = blocking_groups(p);
    groups.remove(INSPECTOR_GROUP);
    let mut v: Vec<Diagnostic> = groups
        .into_iter()
        .flatten()
        .chain(missing_media(p))
        .map(|message| Diagnostic { severity: Severity::Error, message, at: None, blocks_export: true, file: None })
        .chain(crate::editor::property::inspector::widget_errors(p).into_iter().map(|(owner, node, message)| Diagnostic { severity: Severity::Error, message, at: Some((owner, node)), blocks_export: true, file: None }))
        .collect();
    v.extend(reference_errors_keyed(p, Some(key)));
    let known = crate::editor::code::check::known_errors(p);
    for e in &known {
        use crate::export::codegen::source_map::CodeOrigin;
        let at = match &e.origin {
            Some(CodeOrigin::Widget { owner, node, .. }) => Some((*owner, *node)),
            _ => None,
        };
        // Suppress cascading Dart errors in generated code when a visual diagnostic already explains the same widget or resource.
        if e.source.is_none() {
            let already_explained_visually = match &e.origin {
                Some(CodeOrigin::Widget { owner, node, .. }) if *node != 0 => {
                    v.iter().any(|d| d.file.is_none() && d.severity == Severity::Error && d.at == Some((*owner, *node)))
                }
                Some(CodeOrigin::Widget { owner, node: 0, .. }) => {
                    v.iter().any(|d| d.file.is_none() && d.blocks_export && d.at.is_some_and(|(o, _)| o == *owner))
                }
                Some(CodeOrigin::Theme) => {
                    v.iter().any(|d| d.file.is_none() && d.severity == Severity::Error && d.message.contains("theme"))
                }
                Some(CodeOrigin::AppState { name: Some(name) }) => {
                    v.iter().any(|d| d.file.is_none() && d.severity == Severity::Error && d.message.contains(&format!("« {name} »")))
                }
                _ => false,
            };
            if already_explained_visually {
                continue;
            }
        }
        v.push(Diagnostic { severity: Severity::Error, message: e.describe(), at, blocks_export: false, file: Some((e.path.clone(), e.line)) });
    }
    for d in custom_code_reference_errors(p) {
        let already = d.file.as_ref().is_some_and(|(path, line)| known.iter().any(|e| e.path == *path && e.line == *line));
        if !already {
            v.push(d);
        }
    }
    for (_, path, line, message) in crate::export::codegen::custom_rewrite::project_leftovers(p) {
        v.push(Diagnostic { severity: Severity::Warning, message: format!("{path}:{line}: {message}"), at: None, blocks_export: false, file: Some((path, line)) });
    }
    for (severity, message) in crate::setting::app_setting::issues(p) {
        let severity = if severity >= 2 { Severity::Error } else { Severity::Warning };
        v.push(Diagnostic { severity, message, at: None, blocks_export: false, file: None });
    }
    for (severity, message, at) in crate::studio::FlowApp::project_issues(p) {
        if let Some(d) = v.iter_mut().find(|d| d.blocks_export && (d.at.is_none() || d.at == at) && d.message == message) {
            d.at = at;
            continue;
        }
        if v.iter().any(|d| !d.blocks_export && d.at == at && d.message == message) { continue; }
        let severity = match severity { 2 => Severity::Error, 1 => Severity::Warning, _ => Severity::Suggestion };
        v.push(Diagnostic { severity, message, at, blocks_export: false, file: None });
    }
    for message in crate::setting::project_setup::permission::page::issues(p) {
        v.push(Diagnostic { severity: Severity::Error, message, at: None, blocks_export: false, file: None });
    }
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

    #[test]
    fn a_package_name_pub_refuses_blocks_the_export() {
        for name in ["", "My-App", "123abc", "été", "my app", "class", "flutter", "provider"] {
            let mut p = crate::core::model::Project::blank("Package");
            p.package_name = name.into();
            let groups = export_groups(&p);
            assert!(groups.iter().flatten().any(|e| e.starts_with(&format!("Package name « {name} »"))), "{name}: {groups:?}");
        }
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
        p.pages[0].root.inspector.backend = Some(crate::editor::property::inspector::BackendQuery { kind: crate::editor::property::inspector::QueryKind::Api, source: "gone".into(), ..Default::default() });
        let runtime = crate::editor::property::inspector_export::files(&p).remove(0).text;
        assert!(!runtime.contains("api_calls.dart"), "{runtime}");
    }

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
        let mut q = crate::core::model::Project::blank("Theme");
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
        let p = crate::core::model::project_from_template("Blank", "mytesta");
        assert_eq!(of_project(&p), vec![]);
    }

    #[test]
    fn the_issues_panel_names_the_source_and_the_page_of_each_problem() {
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        let d = |severity, message: &str| Diagnostic { severity, message: message.into(), at: None, blocks_export: false, file: None };
        let e = entry(&p, &d(Severity::Error, "Stripe Config: Missing Test Secret Key for Stripe Payments"));
        assert_eq!((e.title.as_str(), e.message.as_str(), e.place), ("Stripe Config", "Missing Test Secret Key for Stripe Payments", Place::Settings("Stripe")));
        let e = entry(&p, &d(Severity::Error, "Auth Setup — Choose an authentication type to set up sign in."));
        assert_eq!((e.title.as_str(), e.place), ("Auth Setup", Place::Settings("Authentication")));
        let e = entry(&p, &d(Severity::Warning, "Dynamic Links: add the Apple Team ID, or iOS opens links in the browser."));
        assert_eq!(e.place, Place::Settings("DYNAMIC LINKS > Setup"));
        crate::core::project_setting::env::MANAGE.set_rows(&mut p, &[vec!["Staging".into()]]);
        p.env_values.push(crate::editor::data::schema::EnvValue { name: "apiBaseUrl".into(), values: vec!["a".into(), String::new(), String::new()], ..Default::default() });
        crate::core::project_setting::perm::on("Camera").set(&mut p, true);
        let all: Vec<Entry> = of_project(&p).iter().map(|d| entry(&p, d)).collect();
        assert!(all.iter().any(|e| e.title == "Environment Values Config" && e.message == "Value apiBaseUrl has no value set in environment Staging." && e.place == Place::Settings("Dev Environments")), "{all:?}");
        for e in &all { assert!(e.place != Place::Nowhere, "{e:?}"); }
        for (_, section) in SOURCES { if let Some(s) = section { assert!(crate::gate::settings_parity::section_index(s).is_some(), "{s}"); } }
        let page = p.pages[0].id;
        let e = entry(&p, &Diagnostic { at: Some((page, 0)), ..d(Severity::Warning, "Layout: something") });
        assert_eq!((e.title.as_str(), e.message.as_str(), e.place), ("HomePage", "something", Place::Widget(page, 0)));
        let e = entry(&p, &Diagnostic { file: Some(("lib/custom_code/actions/a.dart".into(), 3)), ..d(Severity::Error, "lib/custom_code/actions/a.dart:3:7: Undefined name (undefined_identifier)") });
        assert_eq!((e.title.as_str(), e.message.as_str()), ("custom_code/actions/a.dart:3", "Undefined name (undefined_identifier)"));
    }

    #[test]
    fn fullapp_detects_missing_auth_custom_code_refs_and_maps_generated_files() {
        use crate::core::bindings::{Binding, Source};
        use crate::core::model::{Kind, Node};
        let mut p = crate::core::model::project_from_template("Blank", "robustcheck");
        // 1. Custom Auth variable used when Custom Auth is NOT active
        let mut txt = Node::new(Kind::Text);
        txt.name = "TokenText".into();
        txt.props.bindings.insert("text".into(), Binding::new(Source::Global, "Auth Token"));
        p.pages[0].root.children.push(txt);
        // 2. Deleted ComponentRef and missing CustomWidget
        let mut missing_comp = Node::new(Kind::ComponentRef);
        *missing_comp.props.component_mut() = 999_999;
        p.pages[0].root.children.push(missing_comp);
        let mut missing_cw = Node::new(Kind::CustomWidget);
        *missing_cw.props.custom_name_mut() = "DeletedWidget".into();
        p.pages[0].root.children.push(missing_cw);
        // 3. Custom code with deleted Struct, missing Record, missing local import, uploadData, Wakelock
        let mut f = crate::editor::code::custom::new_file(&p, "Actions");
        f.name = "brokenAction".into();
        f.source = "import 'package:wakelock_plus/wakelock_plus.dart';\nimport '/custom_code/MissingHelper.dart';\nFuture<GhostStruct?> brokenAction() async {\n  PlacesRecord? r;\n  await uploadData('a', []);\n  Wakelock.disable();\n  return null;\n}\n".into();
        p.custom_code.push(f);

        let all = of_project(&p);
        let msgs: Vec<String> = all.iter().map(|d| d.message.clone()).collect();
        assert!(msgs.iter().any(|m| m.contains("Custom Auth variable") && m.contains("Auth Token")), "{msgs:?}");
        assert!(msgs.iter().any(|m| m.contains("Component reference #999999")), "{msgs:?}");
        assert!(msgs.iter().any(|m| m.contains("Custom Widget « DeletedWidget »")), "{msgs:?}");
        assert!(msgs.iter().any(|m| m.contains("Data Type « Ghost »")), "{msgs:?}");
        assert!(msgs.iter().any(|m| m.contains("PlacesRecord")), "{msgs:?}");
        assert!(msgs.iter().any(|m| m.contains("MissingHelper.dart")), "{msgs:?}");
        assert!(msgs.iter().any(|m| m.contains("uploadData")), "{msgs:?}");
        assert!(msgs.iter().any(|m| m.contains("WakelockPlus")), "{msgs:?}");

        // 4. Generated page Dart error maps back to the Page with Place::Widget
        let page_id = p.pages[0].id;
        let page_path = format!("lib/{}", crate::export::codegen::Names::STANDARD.page_path(&p.pages[0].name));
        let e = entry(&p, &Diagnostic {
            severity: Severity::Error,
            message: format!("{page_path}:42:7: Undefined name 'foo'."),
            at: None,
            blocks_export: false,
            file: Some((page_path, 42)),
        });
        assert_eq!(e.place, Place::Widget(page_id, 0));
        assert!(e.title.contains("HomePage") && e.title.contains(":42"), "{e:?}");
    }
}
