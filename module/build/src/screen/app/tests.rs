use super::*;
fn studio() -> (egui::Context, Studio) {
    let ctx = egui::Context::default();
    let mut fonts = egui::FontDefinitions::default();
    crate::screen::register_fonts(&mut fonts);
    ctx.set_fonts(fonts);
    let mut app = Studio::new();
    app.reset_history();
    (ctx, app)
}
#[test]
fn every_inspector_and_dialog_builds_in_a_headless_egui_frame() {
    let (ctx, mut app) = studio();
    app.document.project.add_blank();
    let s = app.document.project.current_mut().unwrap();
    s.elements.push(Element::default());
    s.popouts.push(Popout::default());
    let element = s.elements[0].id.clone();
    let popout = s.popouts[0].id.clone();
    app.reset_history();
    app.selected_element = Some(element);
    app.selected_popout = Some(popout);
    for tab in ["Background", "Device", "Text", "Elements", "Popouts"] {
        app.document.tab = tab.into();
        app.languages_open = true;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1440., 920.),
            )),
            ..Default::default()
        };
        let output = ctx.run(input, |ctx| {
            let mut shell = Shell::new(false);
            egui::TopBottomPanel::top("test-host-toolbar").show(ctx, |ui| {
                ui.horizontal(|ui| app.toolbar(ui, &mut shell));
            });
            app.ui(ctx, &mut shell);
            egui::Modal::new(egui::Id::new("test-host-preferences")).show(ctx, |ui| {
                ui.set_width(520.);
                app.preferences(ui, &mut shell);
            });
        });
        assert!(!output.shapes.is_empty());
    }
}
#[test]
fn screenshot_commands_undo_and_redo() {
    let (ctx, mut app) = studio();
    app.run_command(&ctx, Command::Blank);
    assert_eq!(app.project().screenshots.len(), 1);
    app.run_command(&ctx, Command::Undo);
    assert!(app.project().screenshots.is_empty());
    app.run_command(&ctx, Command::Redo);
    assert_eq!(app.project().screenshots.len(), 1);
    let source = app.document.project.current_mut().unwrap();
    source.elements.push(Element::default());
    source.popouts.push(Popout::default());
    let original = source.clone();
    app.run_command(&ctx, Command::DuplicateScreenshot(0));
    assert_eq!(app.project().screenshots.len(), 2);
    let copy = app.project().current().unwrap();
    assert_ne!(original.elements[0].id, copy.elements[0].id);
    assert_ne!(original.popouts[0].id, copy.popouts[0].id);
    app.run_command(&ctx, Command::MoveScreenshot(1, 0));
    app.run_command(&ctx, Command::DeleteScreenshot(0));
    assert_eq!(app.project().screenshots.len(), 1);
}
#[test]
fn duplicate_project_rekeys_entities() {
    let (ctx, mut app) = studio();
    app.run_command(&ctx, Command::Blank);
    let screen = app.document.project.current_mut().unwrap();
    screen.elements.push(Element::default());
    screen.popouts.push(Popout::default());
    let original = app.project().clone();
    let copied = original.duplicate("Copied project");
    assert_eq!(copied.name, "Copied project");
    assert_ne!(original.id, copied.id);
    let copy = copied.current().unwrap();
    assert_ne!(original.screenshots[0].id, copy.id);
    assert_ne!(original.screenshots[0].elements[0].id, copy.elements[0].id);
    assert_ne!(original.screenshots[0].popouts[0].id, copy.popouts[0].id);
}
#[test]
fn pending_import_stays_with_its_original_project() {
    let (_, mut app) = studio();
    let original = app.document.project.clone();
    let asset = Asset {
        name: "screen_fr.png".into(),
        src: "data:image/png;base64,AA==".into(),
    };
    app.import_backup(Project::default());
    app.import_queue
        .push_back((original.id.clone(), asset.clone()));
    app.process_imports();
    assert!(app.project().screenshots.is_empty());

    app.undo_edit();
    app.import_queue.push_back((original.id, asset));
    app.process_imports();
    assert_eq!(app.project().screenshots.len(), 1);
    assert_eq!(app.project().project_languages, vec!["en", "fr"]);
}

#[test]
fn preview_results_ignore_stale_images_and_errors_and_release_deleted_textures() {
    let (ctx, mut app) = studio();
    app.document.project.add_blank();
    app.changed(false);
    let project = app.project();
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
fn screen_uses_fullapp_palette_without_changing_the_host_style() {
    let (ctx, _) = studio();
    let host_visuals = ctx.style().visuals.clone();
    for light in [true, true, false] {
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                theme::apply(ui, Shell::new(light).light());
                assert_eq!(ui.visuals().dark_mode, !light);
                assert_eq!(
                    ui.visuals().panel_fill,
                    fullapp_theme::of(!light).get(fullapp_theme::Role::SurfacePanel)
                );
                assert_eq!(ui.visuals().selection.bg_fill, fullapp_theme::dark().get(fullapp_theme::Role::Accent));
            });
        });
        assert_eq!(ctx.style().visuals, host_visuals);
    }
}

#[test]
fn icon_stroke_slider_accepts_quarter_steps() {
    let (ctx, _) = studio();
    let mut value = 2.;
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(300., 100.));
    let _ = ctx.run(
        egui::RawInput {
            screen_rect: Some(screen),
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ctx, |ui| {
                    theme::slider_step(ui, "Stroke Width", &mut value, 0.5, 4., 2., "", 0.25);
                });
        },
    );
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
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ctx, |ui| {
                    theme::slider_step(ui, "Stroke Width", &mut value, 0.5, 4., 2., "", 0.25);
                });
        });
    }
    assert_eq!(value, 2.25);
}

#[test]
fn received_captures_persist_as_distinct_localized_screens_when_not_drawn() {
    let tmp = tempfile::tempdir().unwrap();
    let dirs = ProjectDirs::new(tmp.path().join("project.json"));
    let (ctx, mut app) = studio();
    app.open(&dirs).unwrap();
    let image = image::RgbaImage::from_pixel(8, 12, image::Rgba([40, 80, 120, 255]));
    let png = render::png_bytes(&image).unwrap();
    let mut shell = Shell::new(false);
    for language in ["fr", "de"] {
        app.receive(
            ModuleMessage::Screenshot(fullapp_module::Screenshot {
                name: "Homepage".into(),
                image_png: png.clone(),
                size: [8, 12],
                language: Some(language.into()),
            }),
            &mut shell,
        )
        .unwrap();
        assert!(matches!(
            shell.pop(),
            Some(Request::Activate(ModuleId::Screen))
        ));
    }
    assert!(app.dirty());
    app.last_edit = Instant::now() - Duration::from_secs(1);
    app.tick(&ctx, &mut shell);
    let (revision, result) = app.save_thread.take().unwrap().join().unwrap();
    assert_eq!(revision, app.revision);
    result.unwrap();
    let mut reopened = Studio::new();
    reopened.open(&dirs).unwrap();
    let screens = &reopened.project().screenshots;
    assert_eq!(screens.len(), 2);
    assert_ne!(screens[0].id, screens[1].id);
    assert_eq!(screens[0].name, "Homepage");
    assert_eq!(screens[1].name, "Homepage 2");
    assert_eq!(reopened.project().current_language, "de");
    assert_eq!(reopened.project().current().unwrap().id, screens[1].id);
    for (screen, language) in screens.iter().zip(["fr", "de"]) {
        assert_eq!(screen.localized_images.len(), 1);
        assert_eq!(
            storage::decode_url(&screen.localized_images[language].src).unwrap(),
            png
        );
    }
}

fn texts(shape: &egui::Shape, out: &mut Vec<(std::sync::Arc<egui::Galley>, egui::Pos2)>) {
    match shape {
        egui::Shape::Text(text) => out.push((text.galley.clone(), text.pos)),
        egui::Shape::Vec(shapes) => {
            for shape in shapes {
                texts(shape, out);
            }
        }
        _ => {}
    }
}

#[test]
fn panel_text_is_inter_at_the_kit_sizes() {
    use fullapp_ui as kit;
    let (ctx, mut app) = studio();
    let mut fonts = egui::FontDefinitions::default();
    crate::screen::register_fonts(&mut fonts);
    let inter = ["ui", "ui-bold", "storyboard", "storyboard-bold"];
    let icons = ["lucide-light", "material"];
    let sizes = [
        kit::BODY_SIZE,
        kit::LABEL_SIZE,
        kit::SECTION_SIZE,
        kit::HEADING_SIZE,
        kit::SMALL_SIZE,
    ];
    app.document.project.add_blank();
    let s = app.document.project.current_mut().unwrap();
    s.elements.push(Element::default());
    s.popouts.push(Popout::default());
    let element = s.elements[0].id.clone();
    let popout = s.popouts[0].id.clone();
    app.reset_history();
    app.selected_element = Some(element);
    app.selected_popout = Some(popout);
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1440., 920.));
    let panels = [
        egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(320., 920.)),
        egui::Rect::from_min_max(egui::pos2(1100., 0.), egui::pos2(1440., 920.)),
    ];
    for light in [false, true] {
        for tab in ["Background", "Device", "Text", "Elements", "Popouts"] {
            app.document.tab = tab.into();
            let mut output = None;
            for _ in 0..2 {
                let input = egui::RawInput {
                    screen_rect: Some(screen),
                    ..Default::default()
                };
                output = Some(ctx.run(input, |ctx| app.ui(ctx, &mut Shell::new(light))));
            }
            let mut galleys = vec![];
            for clipped in &output.unwrap().shapes {
                texts(&clipped.shape, &mut galleys);
            }
            let mut words = vec![];
            for (galley, pos) in galleys
                .iter()
                .filter(|(_, pos)| panels.iter().any(|panel| panel.contains(*pos)))
            {
                for section in &galley.job.sections {
                    let font = &section.format.font_id;
                    let first = fonts.families[&font.family][0].as_str();
                    if icons.contains(&first) {
                        continue;
                    }
                    let text = &galley.job.text[section.byte_range.clone()];
                    assert!(
                        inter.contains(&first),
                        "{tab}: {text:?} at {pos:?} in {first}"
                    );
                    assert!(
                        sizes.contains(&font.size),
                        "{tab}: {text:?} at {pos:?} is {}",
                        font.size
                    );
                    words.push(text.to_owned());
                }
            }
            for expected in ["Screenshots", tab, "Add Screenshots", "Export All"] {
                assert!(words.iter().any(|w| w == expected), "{tab}: {words:?}");
            }
        }
    }
}

#[test]
fn every_text_exists_in_both_languages_and_every_used_key_exists() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/screen");
    assert_eq!(fullapp_i18n::check::problems(&crate::screen::LOCALE), Vec::<String>::new());
    assert_eq!(fullapp_i18n::check::unknown_keys(&crate::screen::LOCALE, &src), Vec::<String>::new());
}

#[test]
fn no_hardcoded_label_and_no_interface_colour_literal() {
    let app = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/screen").join("app");
    assert_eq!(fullapp_i18n::check::hardcoded_labels(&app), Vec::<String>::new());
    assert_eq!(fullapp_theme::guard::literal_colours(&app), Vec::<String>::new());
}

#[test]
fn screen_reads_french() {
    let french = |key: &str| fullapp_i18n::tr_in(&crate::screen::LOCALE, fullapp_i18n::Language::French, key, Vec::new());
    assert_eq!(french("screen-tab-background"), "Arrière-plan");
    assert_eq!(french("close"), "Fermer");
}
