use super::*;
fn studio() -> (egui::Context, Studio) {
    let ctx = egui::Context::default();
    let cc = eframe::CreationContext::_new_kittest(ctx.clone());
    let mut app = Studio::new(&cc);
    app.workspace = Workspace::default();
    app.reset_history();
    (ctx, app)
}
#[test]
fn every_inspector_and_dialog_builds_in_a_headless_egui_frame() {
    let (ctx, mut app) = studio();
    app.workspace.project_mut().add_blank();
    let s = app.workspace.project_mut().current_mut().unwrap();
    s.elements.push(Element::default());
    s.popouts.push(Popout::default());
    let element = s.elements[0].id.clone();
    let popout = s.popouts[0].id.clone();
    app.reset_history();
    app.selected_element = Some(element);
    app.selected_popout = Some(popout);
    for tab in ["Background", "Device", "Text", "Elements", "Popouts"] {
        app.workspace.settings.tab = tab.into();
        app.settings_open = true;
        app.languages_open = true;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1440., 920.),
            )),
            ..Default::default()
        };
        let output = ctx.run_ui(input, |ui| {
            let mut commands = vec![];
            app.left(ui, &mut commands);
            app.right(ui, &mut commands);
            app.center(ui, &mut commands);
            app.dialogs(&ctx, &mut commands);
        });
        assert!(!output.shapes.is_empty());
        output.drop_without_applying_deltas();
    }
}
#[test]
fn screenshot_commands_undo_and_redo() {
    let (ctx, mut app) = studio();
    app.run_command(&ctx, Command::Blank);
    assert_eq!(app.workspace.project().screenshots.len(), 1);
    app.run_command(&ctx, Command::Undo);
    assert!(app.workspace.project().screenshots.is_empty());
    app.run_command(&ctx, Command::Redo);
    assert_eq!(app.workspace.project().screenshots.len(), 1);
    let source = app.workspace.project_mut().current_mut().unwrap();
    source.elements.push(Element::default());
    source.popouts.push(Popout::default());
    let original = source.clone();
    app.run_command(&ctx, Command::DuplicateScreenshot(0));
    assert_eq!(app.workspace.project().screenshots.len(), 2);
    let copy = app.workspace.project().current().unwrap();
    assert_ne!(original.elements[0].id, copy.elements[0].id);
    assert_ne!(original.popouts[0].id, copy.popouts[0].id);
    app.run_command(&ctx, Command::MoveScreenshot(1, 0));
    app.run_command(&ctx, Command::DeleteScreenshot(0));
    assert_eq!(app.workspace.project().screenshots.len(), 1);
}
#[test]
fn duplicate_project_rekeys_entities() {
    let (ctx, mut app) = studio();
    app.run_command(&ctx, Command::Blank);
    let screen = app.workspace.project_mut().current_mut().unwrap();
    screen.elements.push(Element::default());
    screen.popouts.push(Popout::default());
    let original = app.workspace.project().clone();
    app.project_duplicate_from = Some(original.id.clone());
    app.project_name = "Copied project".into();
    app.create_project();
    assert_eq!(app.workspace.project().name, "Copied project");
    assert_ne!(original.id, app.workspace.project().id);
    assert_ne!(
        original.screenshots[0].id,
        app.workspace.project().screenshots[0].id
    );
    let copy = app.workspace.project().current().unwrap();
    assert_ne!(original.screenshots[0].elements[0].id, copy.elements[0].id);
    assert_ne!(original.screenshots[0].popouts[0].id, copy.popouts[0].id);
}
#[test]
fn pending_import_returns_to_original_project() {
    let (_, mut app) = studio();
    let first = app.workspace.project().id.clone();
    app.workspace.projects.push(Project::default());
    app.workspace.selected = 1;
    app.import_queue.push_back((
        first.clone(),
        Asset {
            name: "screen_fr.png".into(),
            src: "data:image/png;base64,AA==".into(),
        },
    ));
    app.process_imports();
    assert!(app.workspace.project().screenshots.is_empty());
    assert_eq!(app.workspace.projects[0].screenshots.len(), 1);
    assert_eq!(
        app.workspace.projects[0].project_languages,
        vec!["en", "fr"]
    );
}
#[test]
fn preview_results_ignore_stale_images_and_errors_and_release_deleted_textures() {
    let (ctx, mut app) = studio();
    app.workspace.project_mut().add_blank();
    app.changed(false);
    let project = app.workspace.project();
    let project_id = project.id.clone();
    let screenshot_id = project.current().unwrap().id.clone();
    let language = project.current_language.clone();
    let preview = || Preview {
        images: vec![(
            screenshot_id.clone(),
            image_data(&image::RgbaImage::new(1, 1)),
        )],
        source: None,
        project_id: project_id.clone(),
        screenshot_id: screenshot_id.clone(),
        language: language.clone(),
    };
    let (tx, rx) = mpsc::channel();
    app.preview_rx = rx;
    tx.send(PreviewResult {
        revision: app.revision - 1,
        result: Err(anyhow::anyhow!("Old render failed")),
    })
    .unwrap();
    tx.send(PreviewResult {
        revision: app.revision - 1,
        result: Ok(preview()),
    })
    .unwrap();
    app.events(&ctx);
    assert!(!app.preview_is_ready());
    assert!(!app.error);
    assert!(app.textures.is_empty());
    let orphan = ctx.load_texture(
        "deleted",
        image_data(&image::RgbaImage::new(1, 1)),
        egui::TextureOptions::LINEAR,
    );
    app.textures.insert("deleted".into(), orphan);
    tx.send(PreviewResult {
        revision: app.revision,
        result: Ok(preview()),
    })
    .unwrap();
    app.events(&ctx);
    assert!(app.preview_is_ready());
    assert!(app.textures.contains_key(&screenshot_id));
    assert!(!app.textures.contains_key("deleted"));
}

#[test]
fn light_theme_keeps_the_original_palette_when_switching_and_reopening() {
    let (ctx, mut app) = studio();
    app.workspace.settings.theme = "light".into();
    app.apply_theme(&ctx);
    assert_eq!(ctx.theme(), egui::Theme::Light);
    assert_eq!(ctx.global_style().visuals.panel_fill, egui::Color32::WHITE);
    theme::setup(&ctx);
    assert_eq!(ctx.theme(), egui::Theme::Light);
    assert_eq!(ctx.global_style().visuals.panel_fill, egui::Color32::WHITE);
    app.workspace.settings.theme = "dark".into();
    app.apply_theme(&ctx);
    assert_eq!(ctx.theme(), egui::Theme::Dark);
    assert_eq!(
        ctx.global_style().visuals.panel_fill,
        egui::Color32::from_rgb(20, 20, 22)
    );
}
#[test]
fn icon_stroke_slider_accepts_quarter_steps() {
    let ctx = egui::Context::default();
    let mut value = 2.;
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(300., 100.));
    ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(screen),
            ..Default::default()
        },
        |ui| {
            theme::slider_step(ui, "Stroke Width", &mut value, 0.5, 4., 2., "", 0.25);
        },
    )
    .drop_without_applying_deltas();
    for pressed in [true, false] {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(300., 100.),
            )),
            events: vec![
                egui::Event::PointerMoved(egui::pos2(106.5, 31.)),
                egui::Event::PointerButton {
                    pos: egui::pos2(106.5, 31.),
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
            ..Default::default()
        };
        ctx.run_ui(input, |ui| {
            theme::slider_step(ui, "Stroke Width", &mut value, 0.5, 4., 2., "", 0.25);
        })
        .drop_without_applying_deltas();
    }
    assert_eq!(value, 2.25);
}
