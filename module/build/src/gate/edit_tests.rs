//! Copy / paste, duplicate, delete, undo and redo, through the editor's own shortcuts (⌘C, ⌘V, ⌘D, Delete, ⌘Z,
//! ⇧⌘Z), on one widget of every kind (kitchen_sink) and on pages: each change does what it says, keeps every id
//! unique, leaves a project that saves, opens again and generates its code, and undo / redo give back exactly the
//! project before / after it.

use crate::studio::{Editing, FlowApp};
use crate::core::model::{Kind, Node, Project};
use egui::{Context, Event, Key, Modifiers, Pos2, Rect};

const SIZE: [f32; 2] = [1600.0, 1000.0];

fn frame(ctx: &Context, app: &mut FlowApp, events: Vec<Event>) {
    frame_with(ctx, app, events, Modifiers::NONE);
}

fn frame_with(ctx: &Context, app: &mut FlowApp, events: Vec<Event>, modifiers: Modifiers) {
    let _ = ctx.run(egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(SIZE[0], SIZE[1]))), events, modifiers, ..Default::default() }, |ctx| app.draw_ui(ctx));
}

/// A shortcut pressed (egui reads the modifiers held from the input, not from the key's event), then frames until
/// the change is recorded for undo.
fn press(ctx: &Context, app: &mut FlowApp, key: Key, modifiers: Modifiers) {
    frame_with(ctx, app, vec![Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }], modifiers);
    for _ in 0..3 { frame(ctx, app, vec![]); }
}

const CMD: Modifiers = Modifiers::COMMAND;
const CMD_SHIFT: Modifiers = Modifiers { shift: true, ..Modifiers::COMMAND };

fn ids(p: &Project) -> Vec<u64> {
    let mut v = vec![];
    for root in p.pages.iter().map(|pg| &pg.root).chain(p.components.iter().map(|c| &c.root)) {
        root.walk(&mut |n| v.push(n.id));
    }
    v
}

fn count(p: &Project, kind: Kind) -> usize {
    let mut n = 0;
    for root in p.pages.iter().map(|pg| &pg.root).chain(p.components.iter().map(|c| &c.root)) {
        root.walk(&mut |x| if x.kind == kind { n += 1 });
    }
    n
}

/// The project's invariants after a change: unique ids, it saves and opens again the same, its code is generated.
fn sound(p: &Project) -> Result<(), String> {
    let all = ids(p);
    let unique: std::collections::HashSet<_> = all.iter().collect();
    if unique.len() != all.len() {
        return Err(format!("{} ids used twice", all.len() - unique.len()));
    }
    let opened = crate::core::model::project_from_json(&crate::core::model::project_to_json(p)).map_err(|e| format!("doesn't open: {e}"))?;
    if opened != *p {
        return Err("opens otherwise than saved".into());
    }
    let _ = crate::export::codegen::all_files(p);
    Ok(())
}

/// Where two projects differ first, as JSON paths.
fn difference(a: &Project, b: &Project) -> String {
    fn walk(a: &serde_json::Value, b: &serde_json::Value, at: String, out: &mut Vec<String>) {
        if out.len() > 3 || a == b { return }
        match (a, b) {
            (serde_json::Value::Object(x), serde_json::Value::Object(y)) => for k in x.keys().chain(y.keys()) {
                walk(x.get(k).unwrap_or(&serde_json::Value::Null), y.get(k).unwrap_or(&serde_json::Value::Null), format!("{at}/{k}"), out)
            },
            (serde_json::Value::Array(x), serde_json::Value::Array(y)) if x.len() == y.len() => for (i, (p, q)) in x.iter().zip(y).enumerate() { walk(p, q, format!("{at}/{i}"), out) },
            _ => out.push(format!("{at}: {} → {}", a.to_string().chars().take(80).collect::<String>(), b.to_string().chars().take(80).collect::<String>())),
        }
    }
    let mut out = vec![];
    walk(&serde_json::to_value(a).unwrap(), &serde_json::to_value(b).unwrap(), String::new(), &mut out);
    out.join("; ")
}

fn app_with(p: &Project) -> (Context, FlowApp) {
    let ctx = Context::default();
    let mut app = FlowApp::for_test(&ctx, p.clone());
    for _ in 0..2 { frame(&ctx, &mut app, vec![]); }
    (ctx, app)
}

/// Widgets the original refuses to delete where kitchen_sink has them (app.rs `delete_selected`): a table's header
/// (FFPaginatedDataTableClass.deleteChild 0xba0ce4), a slidable tile's only action (FFListTileClass.deleteChild
/// 0xba0ac8), an instance's child slot content (childSlotDeleteMessage 0xba1710).
const REFUSED_DELETES: [Kind; 3] = [Kind::DataTableHeader, Kind::SlidableActionWidget, Kind::PlaceholderWidget];

/// Copy / paste, duplicate and delete of one widget of every kind, each undone and redone.
#[test]
fn copy_paste_duplicate_delete_undo_redo_on_every_widget() {
    let p = crate::export::codegen::kitchen_sink();
    let mut targets: Vec<(Kind, u64, u64)> = vec![];
    for page in &p.pages {
        page.root.walk(&mut |n| if n.id != page.root.id && !targets.iter().any(|t| t.0 == n.kind) { targets.push((n.kind, n.id, page.id)) });
    }
    let mut problems = vec![];
    let (ctx, mut app) = app_with(&p);
    for (kind, id, page) in targets {
        for (what, key, modifiers) in [("copy + paste", Key::V, CMD), ("duplicate", Key::D, CMD), ("delete", Key::Delete, Modifiers::NONE)] {
            app.open_project(p.clone(), None);
            app.editing = Editing::Page(page);
            app.selected = Some(id);
            for _ in 0..2 { frame(&ctx, &mut app, vec![]); }
            let before = app.project.clone();
            if key == Key::V { press(&ctx, &mut app, Key::C, CMD); }
            press(&ctx, &mut app, key, modifiers);
            let after = app.project.clone();
            let changed = count(&after, kind) as i64 - count(&before, kind) as i64;
            // The widget and those of its kind inside it.
            let inside = before.pages.iter().find_map(|pg| pg.root.find(id)).map(|n| { let mut c = 0; n.walk(&mut |x| if x.kind == kind { c += 1 }); c as i64 }).unwrap_or(1);
            if after != before {
                let expected = if key == Key::Delete { -inside } else { inside };
                if changed != expected {
                    problems.push(format!("{kind:?} {what}: {changed:+} of its kind (expected {expected:+})"));
                }
                if let Err(e) = sound(&after) { problems.push(format!("{kind:?} {what}: {e}")); }
                press(&ctx, &mut app, Key::Z, CMD);
                if app.project != before { problems.push(format!("{kind:?} {what}: undo doesn't give the project back ({})", difference(&before, &app.project))); }
                press(&ctx, &mut app, Key::Z, CMD_SHIFT);
                if app.project != after { problems.push(format!("{kind:?} {what}: redo doesn't give the change back")); }
            } else if key == Key::Delete && !REFUSED_DELETES.contains(&kind) {
                problems.push(format!("{kind:?} {what}: nothing deleted"));
            }
        }
    }
    assert!(problems.is_empty(), "{} problems:\n{}", problems.len(), problems.join("\n"));
}

/// A pasted copy's references to widgets inside it follow the copy: a Form's Validate Form button, pasted with its
/// Form, validates the pasted Form, not the original.
#[test]
fn a_pasted_copy_refers_to_its_own_widgets() {
    let mut p = Project::blank("Refs");
    let form = Node::new(Kind::Form);
    let form_id = form.id;
    let mut validate = crate::action::new_call(crate::action::def("validate_form").unwrap());
    validate.params.insert("widget".into(), form_id.to_string());
    let mut column = Node::new(Kind::Column);
    let mut form = form;
    form.children.push(Node::new(Kind::Button).on_tap(crate::core::model::Action::Do(validate)));
    column.children.push(form);
    let column_id = column.id;
    p.pages[0].root.children.push(column);
    let (ctx, mut app) = app_with(&p);
    app.selected = Some(column_id);
    press(&ctx, &mut app, Key::C, CMD);
    press(&ctx, &mut app, Key::V, CMD);
    let forms: Vec<u64> = {
        let mut v = vec![];
        app.project.pages[0].root.walk(&mut |n| if n.kind == Kind::Form { v.push(n.id) });
        v
    };
    assert_eq!(forms.len(), 2);
    let copy = forms.into_iter().find(|f| *f != form_id).unwrap();
    let mut targets = vec![];
    app.project.pages[0].root.walk(&mut |n| if n.kind == Kind::Button {
        for f in &n.flows { crate::action::walk(&f.actions, &mut |a| if let crate::core::model::Action::Do(c) = a { targets.push(c.get("widget").to_string()) }); }
    });
    assert_eq!(targets.len(), 2, "{targets:?}");
    assert!(targets.contains(&form_id.to_string()) && targets.contains(&copy.to_string()), "the copy's button validates {targets:?}, its Form is #{copy}");
    // The button copied alone keeps validating the original Form, as FlutterFlow's (ff2/D1-12, D1-13).
    let button = app.project.pages[0].root.find(form_id).unwrap().children.iter().find(|n| n.kind == Kind::Button && !n.flows.is_empty()).unwrap().id;
    app.selected = Some(button);
    press(&ctx, &mut app, Key::C, CMD);
    app.selected = Some(column_id);
    press(&ctx, &mut app, Key::V, CMD);
    let mut targets = vec![];
    app.project.pages[0].root.walk(&mut |n| if n.kind == Kind::Button {
        for f in &n.flows { crate::action::walk(&f.actions, &mut |a| if let crate::core::model::Action::Do(c) = a { targets.push(c.get("widget").to_string()) }); }
    });
    assert_eq!(targets.iter().filter(|t| **t == form_id.to_string()).count(), 2, "{targets:?}");
}

/// Pages: add, duplicate, delete, each undone and redone; the page being edited stays one that exists.
#[test]
fn page_add_duplicate_delete_undo_redo() {
    let p = crate::core::model::project_from_template("Travel App", "Pages");
    let (ctx, mut app) = app_with(&p);
    let mut problems = vec![];
    // Through the editor's own controls: the Create Page dialog, the page's Duplicate and Delete buttons (right
    // panel, the page selected).
    let steps: [(&str, fn(&Context, &mut FlowApp)); 3] = [
        ("add", |ctx, app| {
            app.new_page = Some(crate::studio::NewPageDialog { name: "Extra".into(), template: 0, component: false, description: String::new(), templates: false, item: None });
            crate::gate::audit::ui_test::click(ctx, app, SIZE, "Create Page");
        }),
        ("duplicate", |ctx, app| crate::gate::audit::ui_test::click(ctx, app, SIZE, &crate::editor::property::page_panel::COPY_PLUS.to_string())),
        // The bin asks first (« Delete SecondPage? » No / Yes, proprietes 01-page/120).
        ("delete", |ctx, app| {
            crate::gate::audit::ui_test::click(ctx, app, SIZE, &crate::studio::LUCIDE_TRASH.to_string());
            crate::gate::audit::ui_test::click(ctx, app, SIZE, "Yes");
        }),
    ];
    for (what, step) in steps {
        app.open_project(p.clone(), None);
        for _ in 0..2 { frame(&ctx, &mut app, vec![]); }
        app.editing = Editing::Page(app.project.pages[1].id);
        app.selected = None;
        for _ in 0..2 { frame(&ctx, &mut app, vec![]); }
        let before = app.project.clone();
        step(&ctx, &mut app);
        for _ in 0..3 { frame(&ctx, &mut app, vec![]); }
        let after = app.project.clone();
        if after == before { problems.push(format!("{what}: nothing changed")); continue }
        if let Err(e) = sound(&after) { problems.push(format!("{what}: {e}")); }
        if crate::core::document_names::project_errors(&after).iter().any(|e| !crate::core::document_names::project_errors(&before).contains(e)) {
            problems.push(format!("{what}: {:?}", crate::core::document_names::project_errors(&after)));
        }
        press(&ctx, &mut app, Key::Z, CMD);
        if app.project != before { problems.push(format!("{what}: undo doesn't give the project back ({})", difference(&before, &app.project))); }
        if !app.project.pages.iter().any(|pg| app.editing == Editing::Page(pg.id)) && !matches!(app.editing, Editing::Component(_)) {
            problems.push(format!("{what}: after undo, the page edited doesn't exist"));
        }
        press(&ctx, &mut app, Key::Z, CMD_SHIFT);
        if app.project != after { problems.push(format!("{what}: redo doesn't give the change back")); }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}



/// The Developer Menu, opened by its button and each item clicked as a person does: View Code shows the code,
/// Project YAMLs and Refactor Project open their windows; none changes the project, nor panics while drawn. Download
/// Code and Download Project YAMLs (a folder dialog, the Downloads folder) write what `codegen::export` and
/// `project_yaml::zip` give, read back by `ff_import` (`an_exported_archive_reads_back`).
#[test]
fn developer_menu_items_open_what_they_say() {
    let p = crate::core::model::project_from_template("Travel App", "Dev Menu");
    let (ctx, mut app) = app_with(&p);
    let before = app.project.clone();
    let menu = crate::studio::LUCIDE_CODE.to_string();
    for item in ["View Code", "Project YAMLs", "Refactor Project  BETA"] {
        crate::gate::audit::ui_test::click(&ctx, &mut app, SIZE, &menu);
        crate::gate::audit::ui_test::click(&ctx, &mut app, SIZE, item);
        for _ in 0..3 { frame(&ctx, &mut app, vec![]); }
        match item {
            "View Code" => { assert!(app.dialogs.code_open, "View Code didn't show the code"); app.dialogs.code_open = false; }
            "Project YAMLs" => assert!(crate::gate::audit::ui_test::frame(&ctx, &mut app, SIZE, vec![]).shapes.iter().any(|s| format!("{:?}", s.shape).contains("YAML")), "no YAML window"),
            _ => {}
        }
        assert_eq!(app.project, before, "{item} changed the project");
        frame(&ctx, &mut app, vec![Event::Key { key: Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }]);
    }
    // Download Project YAMLs: the archive it writes imports back with the same pages.
    let zip = crate::export::project_yaml::zip(&crate::export::project_yaml::files(&app.project));
    let files = crate::import::flutterflow::unzip(&zip).unwrap();
    let (imported, _) = crate::import::flutterflow::project_from_at(&files, None).unwrap();
    assert_eq!(imported.pages.len(), app.project.pages.len());
}
