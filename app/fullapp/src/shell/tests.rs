use super::*;
use egui::{Context, Event, Modifiers, ViewportCommand, ViewportEvent, ViewportId, WidgetType};
use fullapp_build::studio::{LeftTab, ProjectEntry};
use fullapp_build::core::model::Project;
use fullapp_module::Request;
use std::{fs, path::PathBuf};

const WIDE: [f32; 2] = [1440.0, 868.0];
const NARROW: [f32; 2] = [660.0, 680.0];

fn fixture(ctx: &Context) -> App {
    install();
    let mut app = App::new(FlowApp::for_test_sample(ctx));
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

fn click_at(ctx: &Context, app: &mut App, size: [f32; 2], pos: egui::Pos2) {
    let button = |pressed| Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    frame(ctx, app, size, vec![Event::PointerMoved(pos), button(true)]);
    frame(ctx, app, size, vec![button(false)]);
}

fn click(ctx: &Context, app: &mut App, size: [f32; 2], label: &str) {
    for _ in 0..4 {
        frame(ctx, app, size, vec![]);
    }
    let output = frame(ctx, app, size, vec![]);
    fn locate(shape: &egui::Shape, label: &str) -> Option<egui::Pos2> {
        match shape {
            egui::Shape::Text(t) if t.galley.job.text == label => Some(t.pos + t.galley.size() / 2.0),
            egui::Shape::Vec(shapes) => shapes.iter().find_map(|s| locate(s, label)),
            _ => None,
        }
    }
    let pos = output
        .shapes
        .iter()
        .find_map(|s| locate(&s.shape, label))
        .unwrap_or_else(|| panic!("Missing UI control: {label}"));
    click_at(ctx, app, size, pos);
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

fn assert_top_height(ctx: &Context) {
    let panel = egui::containers::panel::PanelState::load(ctx, egui::Id::new("top")).unwrap();
    assert_eq!(panel.rect.bottom(), 45.0);
}

#[test]
fn studio_switches_keep_build_state_and_the_build_tab_shortcut() {
    let ctx = Context::default();
    let mut app = fixture(&ctx);
    let selected = app.project.pages[0].root.id;
    app.selected = Some(selected);
    app.canvas.zoom = Some(0.73);
    app.left = LeftTab::Palette;

    click(&ctx, &mut app, WIDE, "Design");
    assert_eq!(app.studios.borrow_mut().active(), ModuleId::Design);
    assert_top_height(&ctx);
    assert!(app.studios.borrow_mut().slot(ModuleId::Design).instance.is_some());
    assert!(app.studios.borrow_mut().slot(ModuleId::Screen).instance.is_none());

    frame(
        &ctx,
        &mut app,
        WIDE,
        vec![key(Key::Num3, Modifiers::COMMAND, true)],
    );
    assert_eq!(app.studios.borrow_mut().active(), ModuleId::Screen);
    assert!(app.studios.borrow_mut().slot(ModuleId::Screen).instance.is_some());

    frame(
        &ctx,
        &mut app,
        WIDE,
        vec![
            key(Key::Num3, Modifiers::COMMAND, false),
            key(Key::Num1, Modifiers::COMMAND, true),
        ],
    );
    assert_eq!(app.studios.borrow_mut().active(), ModuleId::Build);
    assert_eq!(app.canvas.zoom, Some(0.73));
    assert_eq!(app.selected, Some(selected));
    assert_top_height(&ctx);

    frame(
        &ctx,
        &mut app,
        WIDE,
        vec![
            key(Key::Num1, Modifiers::COMMAND, false),
            key(Key::Tab, Modifiers::NONE, true),
            key(Key::Num2, Modifiers::NONE, true),
        ],
    );
    assert_eq!(app.studios.borrow_mut().active(), ModuleId::Build);
    assert_eq!(app.left, LeftTab::Pages);
}

#[test]
fn active_capsule_slides_to_the_selected_studio() {
    let ctx = Context::default();
    let mut app = fixture(&ctx);
    let capsule = |output: egui::FullOutput| {
        output
            .shapes
            .into_iter()
            .find_map(|shape| match shape.shape {
                egui::Shape::Rect(rect)
                    if rect.rect.top() < 45.0
                        && rect.rect.left() < 250.0
                        && rect.corner_radius
                            == egui::CornerRadius::same(fullapp_ui::chrome::CONTROL_RADIUS)
                        && rect.fill == fullapp_theme::dark().get(Role::Accent) =>
                {
                    Some(rect.rect.center().x)
                }
                _ => None,
            })
            .expect("studio capsule")
    };
    let render = |app: &mut App| capsule(frame(&ctx, app, WIDE, vec![]));
    let start = render(&mut app);
    click(&ctx, &mut app, WIDE, "Design");
    let intermediate: Vec<_> = (0..8).map(|_| render(&mut app)).collect();
    let end = (0..16).map(|_| render(&mut app)).last().unwrap();
    assert!(start < end);
    assert!(intermediate.into_iter().any(|x| start < x && x < end));
}

#[test]
fn studio_order_and_visibility_are_restored_together() {
    #[derive(Default)]
    struct MemoryStorage(std::collections::BTreeMap<String, String>);
    impl eframe::Storage for MemoryStorage {
        fn get_string(&self, key: &str) -> Option<String> {
            self.0.get(key).cloned()
        }
        fn set_string(&mut self, key: &str, value: String) {
            self.0.insert(key.into(), value);
        }
        fn flush(&mut self) {}
    }
    let mut modules = Modules::default();
    modules.slot(ModuleId::Design).visible = false;
    modules.reorder(ModuleId::Screen, 0);
    modules.reorder(ModuleId::Build, 3);
    let mut storage = MemoryStorage::default();
    modules.save_preferences(&mut storage);

    let mut restored = Modules::default();
    restored.load_preferences(&storage);
    assert_eq!(
        restored
            .slots
            .each_ref()
            .map(|slot| slot.registration.info.id),
        [ModuleId::Screen, ModuleId::Design, ModuleId::Build]
    );
    assert!(!restored.slot(ModuleId::Design).visible);
    assert_eq!(restored.active(), ModuleId::Build);
}

#[test]
fn importing_a_design_frame_is_one_undoable_build_edit() {
    let ctx = Context::default();
    let mut app = fixture(&ctx);
    let before = app.project.clone();
    let document = include_str!("../../../../module/design/data/mediconnect_design.json");
    let design: fullapp_design::model::Design = serde_json::from_str(document).unwrap();
    let frame = &design.frames[0];
    send(
        &mut app,
        &ctx,
        Request::Send {
            to: ModuleId::Build,
            message: ModuleMessage::ImportDesign(fullapp_design::frame_for_build(&design, frame.id).unwrap()),
        },
    );
    assert_eq!(app.project.pages.len(), before.pages.len() + 1);
    assert_eq!(app.canvas.custom_device, Some([frame.w, frame.h]));
    let after = app.project.clone();
    app.do_undo();
    assert_eq!(app.project, before);
    app.do_redo();
    assert_eq!(app.project, after);
}

#[test]
fn overflow_can_hide_and_open_modules_and_home_resets_the_project() {
    let ctx = Context::default();
    let mut app = fixture(&ctx);
    click(&ctx, &mut app, NARROW, chrome::OVERFLOW_ICON);
    for _ in 0..2 {
        #[cfg(debug_assertions)]
        ctx.all_styles_mut(|style| style.debug.show_interactive_widgets = true);
        frame(&ctx, &mut app, NARROW, vec![]);
    }

    let switch = ctx
        .viewport(|vp| {
            let widgets = &vp.prev_pass.widgets;
            widgets
                .layers()
                .flat_map(|(_, list)| list)
                .find_map(|widget| {
                    let info = widgets.info(widget.id)?;
                    (info.typ == WidgetType::Checkbox
                        && info.label.as_deref() == Some("Show Design in title bar"))
                    .then_some(widget.interact_rect.center())
                })
        })
        .expect("Design visibility switch");
    click_at(&ctx, &mut app, NARROW, switch);
    assert!(!app.studios.borrow_mut().slot(ModuleId::Design).visible);
    assert!(egui::Popup::is_any_open(&ctx));
    click(&ctx, &mut app, NARROW, "Design");
    assert_eq!(app.studios.borrow_mut().active(), ModuleId::Design);
    assert_top_height(&ctx);

    frame(&ctx, &mut app, NARROW, vec![]);
    let home = ctx
        .viewport(|vp| {
            let widgets = &vp.prev_pass.widgets;
            widgets
                .layers()
                .flat_map(|(_, widgets)| widgets)
                .find_map(|widget| {
                    let info = vp.prev_pass.widgets.info(widget.id)?;
                    (info.typ == WidgetType::Button
                        && info.label.as_deref() == Some("Back to Dashboard"))
                    .then_some(widget.interact_rect.center())
                })
        })
        .expect("Back to Dashboard button");
    click_at(&ctx, &mut app, NARROW, home);
    assert!(app.view == View::Dashboard);
    assert!(app.studios.borrow_mut().slot(ModuleId::Design).instance.is_none());

    app.projects = vec![ProjectEntry {
        path: PathBuf::new(),
        project: Project::blank("Next shell fixture"),
    }];
    click(&ctx, &mut app, WIDE, "Next shell fixture");
    assert!(app.view == View::Editor);
    assert_eq!(app.project.name, "Next shell fixture");
    assert_eq!(app.studios.borrow_mut().active(), ModuleId::Build);
    assert!(app.path.is_none());
    assert!(!app.studios.borrow_mut().slot(ModuleId::Design).visible);
}

#[derive(Default)]
struct Document {
    draft: Option<String>,
}

thread_local! {
    static DOCUMENT_FOCUSES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

impl Module for Document {
    fn open(&mut self, dirs: &ProjectDirs) -> ModuleResult {
        fs::read_to_string(dirs.design.join("design.txt"))
            .map(drop)
            .map_err(|e| e.to_string())
    }

    fn focused(&mut self) {
        DOCUMENT_FOCUSES.with(|c| c.set(c.get() + 1));
    }

    fn ui(&mut self, _ctx: &Context, _shell: &mut Shell) {}

    fn receive(&mut self, message: ModuleMessage, _shell: &mut Shell) -> ModuleResult {
        let ModuleMessage::OpenFile(file) = message else {
            return Err("Expected a document path".into());
        };
        self.draft = Some(fs::read_to_string(file).map_err(|e| e.to_string())?);
        Ok(())
    }

    fn dirty(&self) -> bool {
        self.draft.is_some()
    }

    fn save(&mut self, dirs: &ProjectDirs) -> ModuleResult {
        fs::write(dirs.design.join("design.txt"), self.draft.as_ref().unwrap())
            .map_err(|e| e.to_string())?;
        self.draft = None;
        Ok(())
    }
}

#[test]
fn lazy_open_and_failed_writes_keep_the_project_and_module_available_for_retry() {
    let ctx = Context::default();
    let mut app = fixture(&ctx);
    app.no_save = false;
    let root = std::env::temp_dir().join(format!(
        "fullapp-shell-{}-{}",
        std::process::id(),
        fullapp_build::core::model::new_id()
    ));
    fs::create_dir(&root).unwrap();
    let dirs = ProjectDirs::new(root.join("project.json"));
    app.open_project(Project::blank("Saved project"), Some(dirs.project.clone()));
    app.studios.borrow_mut().slot(ModuleId::Design).registration.factory = Some(|| Box::<Document>::default());

    send(&mut app, &ctx, Request::Activate(ModuleId::Design));
    assert_eq!(app.studios.borrow_mut().active(), ModuleId::Build);
    assert!(app.studios.borrow_mut().slot(ModuleId::Design).instance.is_none());

    fs::create_dir(&dirs.design).unwrap();
    let document = dirs.design.join("design.txt");
    fs::write(&document, "before").unwrap();
    send(&mut app, &ctx, Request::Activate(ModuleId::Design));
    assert_eq!(app.studios.borrow_mut().active(), ModuleId::Design);
    let edit = root.join("edit.txt");
    fs::write(&edit, "pending edit").unwrap();
    send(
        &mut app,
        &ctx,
        Request::Send {
            to: ModuleId::Design,
            message: ModuleMessage::OpenFile(edit),
        },
    );

    send(&mut app, &ctx, Request::Activate(ModuleId::Build));
    fs::remove_file(&document).unwrap();
    fs::remove_dir(&dirs.design).unwrap();
    send(&mut app, &ctx, Request::Activate(ModuleId::Design));
    assert_eq!(app.studios.borrow_mut().active(), ModuleId::Design);
    send(&mut app, &ctx, Request::Dashboard);
    assert!(app.view == View::Editor);
    assert!(app.studios.borrow_mut().dirty());
    assert_eq!(app.studios.borrow_mut().active(), ModuleId::Design);
    assert!(dirs.project.exists());
    app.open_project(Project::blank("Cannot replace a dirty project"), None);
    assert_eq!(app.project.name, "Saved project");

    let close_window = |app: &mut App| {
        let mut input = egui::RawInput::default();
        input
            .viewports
            .get_mut(&ViewportId::ROOT)
            .unwrap()
            .events
            .push(ViewportEvent::Close);
        ctx.run(input, |ctx| app.handle_window_close(ctx))
            .viewport_output
            .get(&ViewportId::ROOT)
            .unwrap()
            .commands
            .contains(&ViewportCommand::CancelClose)
    };

    assert!(close_window(&mut app));
    assert!(app.studios.borrow_mut().dirty());
    fs::create_dir(&dirs.design).unwrap();
    assert!(!close_window(&mut app));
    assert!(app.view == View::Dashboard);
    assert!(app.studios.borrow_mut().slot(ModuleId::Design).instance.is_none());
    assert_eq!(fs::read_to_string(document).unwrap(), "pending edit");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn demo_activation_does_not_open_sidecars() {
    let ctx = Context::default();
    let mut app = fixture(&ctx);
    app.studios.borrow_mut().slot(ModuleId::Design).registration.factory = Some(|| Box::<Document>::default());
    send(&mut app, &ctx, Request::Activate(ModuleId::Design));
    assert_eq!(app.studios.borrow_mut().active(), ModuleId::Design);
}

#[test]
fn switching_to_a_studio_focuses_it_but_reselecting_does_not() {
    let ctx = Context::default();
    let mut app = fixture(&ctx);
    DOCUMENT_FOCUSES.with(|c| c.set(0));
    app.studios.borrow_mut().slot(ModuleId::Design).registration.factory = Some(|| Box::<Document>::default());
    send(&mut app, &ctx, Request::Activate(ModuleId::Design));
    assert_eq!(DOCUMENT_FOCUSES.with(|c| c.get()), 1);
    send(&mut app, &ctx, Request::Activate(ModuleId::Design));
    assert_eq!(DOCUMENT_FOCUSES.with(|c| c.get()), 1);
    send(&mut app, &ctx, Request::Activate(ModuleId::Build));
    send(&mut app, &ctx, Request::Activate(ModuleId::Design));
    assert_eq!(DOCUMENT_FOCUSES.with(|c| c.get()), 2);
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

fn text_sizes(output: &egui::FullOutput, area: egui::Rect) -> Vec<(String, f32)> {
    output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) => Some(text),
            _ => None,
        })
        .filter(|text| area.contains_rect(text.visual_bounding_rect()))
        .flat_map(|text| {
            let job = &text.galley.job;
            job.sections.iter().filter_map(|section| {
                let words = &job.text[section.byte_range.clone()];
                words
                    .chars()
                    .any(|c| c.is_ascii_alphabetic())
                    .then(|| (words.to_owned(), section.format.font_id.size))
            })
        })
        .collect()
}

#[test]
fn title_bar_text_shares_one_size_and_the_studio_menu_is_smaller() {
    let ctx = Context::default();
    let mut app = fixture(&ctx);
    let bar = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(WIDE[0], 45.0));
    for studio in [ModuleId::Build, ModuleId::Design, ModuleId::Screen] {
        send(&mut app, &ctx, Request::Activate(studio));
        frame(&ctx, &mut app, WIDE, vec![]);
        let sizes = text_sizes(&frame(&ctx, &mut app, WIDE, vec![]), bar);
        for label in ["Build", "Design", "Screen"] {
            assert!(sizes.iter().any(|(text, _)| text == label), "{studio:?}: {sizes:?}");
        }
        assert!(
            sizes
                .iter()
                .all(|(_, size)| *size == fullapp_ui::chrome::TITLE_TEXT_SIZE),
            "{studio:?}: {sizes:?}"
        );
        if studio == ModuleId::Build {
            assert!(sizes.iter().any(|(text, _)| text.starts_with("Search")));
        }
        if studio == ModuleId::Design {
            assert!(sizes.iter().any(|(text, _)| text == "Import Design…"));
        }
    }

    click(&ctx, &mut app, WIDE, chrome::OVERFLOW_ICON);
    let below = egui::Rect::from_min_max(egui::pos2(0.0, 45.0), egui::pos2(WIDE[0], WIDE[1]));
    let menu = text_sizes(&frame(&ctx, &mut app, WIDE, vec![]), below);
    for label in ["Build", "Design", "Screen"] {
        assert!(
            menu.contains(&(label.to_owned(), chrome::MENU_TEXT_SIZE)),
            "{menu:?}"
        );
    }
    assert!(chrome::MENU_TEXT_SIZE < fullapp_ui::chrome::TITLE_TEXT_SIZE);
}

#[test]
fn menus_and_tooltips_follow_a_light_studio_and_the_dashboard_gets_its_colours_back() {
    let ctx = Context::default();
    let mut app = fixture(&ctx);
    app.dashboard.light = true;
    let dark_mode = |ctx: &Context| ctx.style_of(egui::Theme::Dark).visuals.dark_mode;
    let window_fill = |ctx: &Context| ctx.style_of(egui::Theme::Dark).visuals.window_fill;
    frame(&ctx, &mut app, WIDE, vec![]);
    let build = ctx.style_of(egui::Theme::Dark).visuals.clone();
    assert!(!dark_mode(&ctx));
    assert_eq!(window_fill(&ctx), fullapp_theme::light().get(Role::SurfacePanel));
    for studio in [ModuleId::Design, ModuleId::Screen] {
        send(&mut app, &ctx, Request::Activate(studio));
        frame(&ctx, &mut app, WIDE, vec![]);
        assert!(!dark_mode(&ctx), "{studio:?}");
        assert_eq!(window_fill(&ctx), fullapp_theme::light().get(Role::SurfacePanel));
    }
    send(&mut app, &ctx, Request::Activate(ModuleId::Build));
    frame(&ctx, &mut app, WIDE, vec![]);
    assert_eq!(ctx.style_of(egui::Theme::Dark).visuals, build);

    send(&mut app, &ctx, Request::Activate(ModuleId::Design));
    frame(&ctx, &mut app, WIDE, vec![]);
    send(&mut app, &ctx, Request::Dashboard);
    frame(&ctx, &mut app, WIDE, vec![]);
    assert!(dark_mode(&ctx));
    assert_eq!(window_fill(&ctx), fullapp_theme::dark().get(Role::SurfacePanel));
}

#[test]
#[ignore]
fn capture_studios_for_review() {
    let dir = PathBuf::from(std::env::var("STUDIO_SHOTS").expect("STUDIO_SHOTS"));
    fs::create_dir_all(&dir).unwrap();
    for light in [false, true] {
        let ctx = Context::default();
        let mut app = fixture(&ctx);
        app.dashboard.light = light;
        let mut textures = std::collections::HashMap::new();
        for studio in [ModuleId::Build, ModuleId::Design, ModuleId::Screen] {
            send(&mut app, &ctx, Request::Activate(studio));
            let mut last = None;
            for _ in 0..12 {
                let out = frame(&ctx, &mut app, WIDE, vec![]);
                for (id, delta) in &out.textures_delta.set {
                    let egui::ImageData::Color(src) = &delta.image;
                    if let Some([x, y]) = delta.pos {
                        let dst: &mut egui::ColorImage = textures.get_mut(id).unwrap();
                        for row in 0..src.size[1] {
                            let start = (y + row) * dst.size[0] + x;
                            dst.pixels[start..start + src.size[0]].copy_from_slice(
                                &src.pixels[row * src.size[0]..(row + 1) * src.size[0]],
                            );
                        }
                    } else {
                        textures.insert(*id, (**src).clone());
                    }
                }
                last = Some(out);
            }
            let out = last.unwrap();
            let jobs = ctx.tessellate(out.shapes, out.pixels_per_point);
            let name = format!("{studio:?}-{}.png", if light { "light" } else { "dark" });
            fullapp_ui::render::rasterize(&jobs, &textures, WIDE[0] as u32, WIDE[1] as u32)
                .unwrap()
                .save(dir.join(name))
                .unwrap();
        }
    }
}
