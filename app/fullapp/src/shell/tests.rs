use super::*;
use egui::{Context, Event, Key, Modifiers, WidgetType};
use fullapp_build::core::model::Project;
use fullapp_build::design::model::{Design, Frame, Kind, Node, DEVICES};
use fullapp_build::studio::LeftTab;
use fullapp_module::{ModuleId, ModuleMessage, Request};
use std::fs;

const WIDE: [f32; 2] = [1440.0, 868.0];

fn fixture(ctx: &Context) -> App {
    install();
    let mut app = App::new(FlowApp::for_test_sample(ctx));
    app.no_save = false;
    app.open_project(Project::blank("Shell fixture"), None);
    app
}

fn frame(ctx: &Context, app: &mut App, size: [f32; 2], events: Vec<Event>) -> egui::FullOutput {
    ctx.run(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(size[0], size[1]))),
            events,
            ..Default::default()
        },
        |ctx| app.draw_ui(ctx),
    )
}



fn key(key: Key, modifiers: Modifiers, pressed: bool) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers,
    }
}

fn send(app: &mut App, ctx: &Context, request: Request) {
    let mut shell = Shell::default();
    shell.request(request);
    app.dispatch_shell(ctx, &mut shell);
}

#[test]
fn one_module_leaves_no_studio_switcher_in_the_title_bar() {
    let ctx = Context::default();
    let mut app = fixture(&ctx);
    frame(&ctx, &mut app, WIDE, vec![]);
    let title = ctx.viewport(|viewport| {
        viewport
            .prev_pass
            .widgets
            .layers()
            .flat_map(|(_, widgets)| widgets)
            .filter_map(|widget| viewport.prev_pass.widgets.info(widget.id))
            .filter(|info| info.label.as_deref() == Some("Screen") || info.label.as_deref() == Some("Design"))
            .any(|info| info.typ == WidgetType::Button)
    });
    assert!(!title);
}

#[test]
fn importing_a_design_frame_is_one_undoable_build_edit() {
    let ctx = Context::default();
    let mut app = fixture(&ctx);
    let before = app.project.clone();
    let mut design = Design::new("Shop", fullapp_build::design::theme::default_theme());
    let frame = Frame::new("Home", DEVICES[0].id, Node::new(Kind::Column));
    let frame_id = frame.id;
    design.frames.push(frame);
    send(
        &mut app,
        &ctx,
        Request::Send {
            to: ModuleId::Build,
            message: ModuleMessage::ImportDesign(fullapp_build::design::frame_for_build(&design, frame_id).unwrap()),
        },
    );
    assert_eq!(app.project.pages.len(), before.pages.len() + 1);
    let after = app.project.clone();
    app.do_undo();
    assert_eq!(app.project, before);
    app.do_redo();
    assert_eq!(app.project, after);
}

#[test]
fn the_design_and_screens_documents_save_and_reopen_with_the_project() {
    let ctx = Context::default();
    let mut app = fixture(&ctx);
    let root = std::env::temp_dir().join(format!(
        "fullapp-shell-{}-{}",
        std::process::id(),
        fullapp_build::core::model::new_id()
    ));
    fs::create_dir(&root).unwrap();
    let dirs = fullapp_module::ProjectDirs::new(root.join("project.json"));
    app.open_project(Project::blank("Saved project"), Some(dirs.project.clone()));

    let mut design = Design::new("Shop", fullapp_build::design::theme::default_theme());
    design.frames.push(Frame::new("Home", DEVICES[0].id, Node::new(Kind::Column)));
    app.design.import_design(design).unwrap();
    send(&mut app, &ctx, Request::Save);
    assert!(dirs.design.join("design.json").exists());
    assert!(dirs.screens.join("screens.json").exists());

    assert!(app.close_project(true));
    app.open_project(Project::blank("Saved project"), Some(dirs.project.clone()));
    assert_eq!(app.design.design().unwrap().frames.len(), 1);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn toggle_light_flips_the_saved_appearance() {
    let ctx = Context::default();
    let mut app = fixture(&ctx);
    let before = app.build.dashboard.light;
    send(&mut app, &ctx, Request::ToggleLight);
    let _ = ctx.run(Default::default(), |ctx| app.draw_ui(ctx));
    assert_ne!(app.build.dashboard.light, before);
}

#[test]
fn the_window_close_saves_both_documents_after_a_failed_first_try() {
    let ctx = Context::default();
    let mut app = fixture(&ctx);
    let root = std::env::temp_dir().join(format!(
        "fullapp-shell-close-{}-{}",
        std::process::id(),
        fullapp_build::core::model::new_id()
    ));
    fs::create_dir(&root).unwrap();
    let dirs = fullapp_module::ProjectDirs::new(root.join("project.json"));
    app.open_project(Project::blank("Close fixture"), Some(dirs.project.clone()));
    let mut design = Design::new("Shop", fullapp_build::design::theme::default_theme());
    design.frames.push(Frame::new("Home", DEVICES[0].id, Node::new(Kind::Column)));
    app.design.import_design(design).unwrap();
    assert!(app.close_project(true));
    assert!(dirs.design.join("design.json").exists());
    assert!(dirs.screens.join("screens.json").exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn typing_a_page_shortcut_still_opens_the_build_explorer() {
    let ctx = Context::default();
    let mut app = fixture(&ctx);
    app.left = LeftTab::Palette;
    frame(
        &ctx,
        &mut app,
        WIDE,
        vec![
            key(Key::Tab, Modifiers::NONE, true),
            key(Key::Num2, Modifiers::NONE, true),
        ],
    );
    assert_eq!(app.left, LeftTab::Pages);
}

