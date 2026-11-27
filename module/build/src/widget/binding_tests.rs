use crate::core::model::*;

#[test]
fn the_code_of_each_kind_reads_only_its_binding_keys() {
    let mut all: std::collections::BTreeSet<String> = super::ALL.iter().flat_map(|s| super::binding_keys(s.kind).iter().cloned()).collect();
    all.extend(super::ALL.iter().flat_map(|s| s.rows.iter().map(|r| r.key.to_string())).filter(|k| !k.is_empty()));
    all.extend(super::ALL.iter().flat_map(|s| s.props.iter().flat_map(|p| p.fields.iter())).filter_map(|f| f.strip_prefix("spec.")).map(|k| k.trim_end_matches("@*").to_string()));
    all.extend(["text", "label", "hint", "image_path", "chat_time", "icon", "visible", "checked", "flex_horizontal", "color", "fill",
        "border_color", "gradient_to", "width", "height", "font_size", "icon_size", "radius", "elevation", "border_width", "spacing", "min",
        "max", "value", "aspect", "columns", "flex", "num_columns", "option_0"].map(String::from));
    let mut base = Project::blank("Keys");
    base.app_state.push(Variable::new("boundValue", VarType::Double, "1"));
    let mut missing = vec![];
    for spec in super::ALL.iter() {
        for key in &all {
            let mut p = base.clone();
            let mut n = super::template(spec.kind);
            n.props.bindings.insert(key.clone(), crate::core::bindings::Binding::new(crate::core::bindings::Source::AppState, "boundValue"));
            p.pages[0].root.children.push(n);
            if crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("boundValue") && !super::has_binding(spec.kind, key) {
                missing.push(format!("{:?}: {key}", spec.kind));
            }
        }
    }
    assert!(missing.is_empty(), "read by the code, missing from binding_keys:\n{}", missing.join("\n"));
}

#[test]
fn the_panel_of_each_kind_shows_only_its_binding_keys() {
    use crate::studio::{FlowApp, LeftTab};
    use crate::gate::audit::ui_test::frame;
    let mut missing = vec![];
    for spec in super::ALL.iter() {
        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        let mut project = Project::blank("Keys");
        let n = super::template(spec.kind);
        let id = n.id;
        project.pages[0].root.children.push(n);
        app.open_project(project, None);
        app.left = LeftTab::Pages;
        app.selected = Some(id);
        crate::core::bindings::SHOWN_KEYS.with(|s| s.borrow_mut().clear());
        for _ in 0..3 {
            frame(&ctx, &mut app, [1600.0, 4000.0], vec![]);
        }
        let shown = crate::core::bindings::SHOWN_KEYS.with(|s| s.borrow().clone());
        missing.extend(shown.iter().filter(|k| !super::has_binding(spec.kind, k)).map(|k| format!("{:?}: {k}", spec.kind)));
    }
    missing.sort();
    missing.dedup();
    assert!(missing.is_empty(), "shown by the panel, missing from binding_keys:\n{}", missing.join("\n"));
}

#[test]
fn the_panel_test_sees_the_variable_buttons() {
    use crate::studio::{FlowApp, LeftTab};
    use crate::gate::audit::ui_test::frame;
    let ctx = egui::Context::default();
    let mut app = FlowApp::for_test_sample(&ctx);
    let mut project = Project::blank("Keys");
    let n = super::template(Kind::Text);
    let id = n.id;
    project.pages[0].root.children.push(n);
    app.open_project(project, None);
    app.left = LeftTab::Pages;
    app.selected = Some(id);
    crate::core::bindings::SHOWN_KEYS.with(|s| s.borrow_mut().clear());
    frame(&ctx, &mut app, [1600.0, 4000.0], vec![]);
    let shown = crate::core::bindings::SHOWN_KEYS.with(|s| s.borrow().clone());
    assert!(["text", "color", "font_size"].iter().all(|k| shown.iter().any(|s| s == k)), "{shown:?}");
}

#[test]
fn a_binding_problem_names_the_key_meant() {
    assert_eq!(super::binding_problem(Kind::ListTile, "title").unwrap(), "bindings: a ListTile has no binding 'title', it would do nothing; did you mean 'text'? (title is bound under 'text')");
    assert!(super::binding_problem(Kind::ListTile, "subtitle").unwrap().ends_with("did you mean 'label'? (subtitle is bound under 'label')"));
    assert!(super::binding_problem(Kind::Button, "fontSize").unwrap().ends_with("did you mean 'font_size'?"));
    assert!(super::binding_problem(Kind::Stack, "zzz").unwrap().ends_with("a Stack binds clipBehavior, fit, and what every widget does: visible, width, height, flex, semantic_label, focus_order, exclude_focus, sem_… (semantics)"));
    for (kind, key) in [(Kind::ListTile, "text"), (Kind::ListTile, "radius_tl"), (Kind::Text, "visible"), (Kind::DropDown, "option_12"), (Kind::Image, "sem_is_image")] {
        assert_eq!(super::binding_problem(kind, key), None, "{kind:?}: {key}");
    }
    assert!(super::binding_problem(Kind::DropDown, "option_x").is_some());
}
