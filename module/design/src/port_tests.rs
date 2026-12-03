use std::{fs, path::PathBuf};

use egui::{pos2, vec2, Color32, FontDefinitions, Rect};
use fullapp_module::{Module, ModuleMessage, ProjectDirs, Request, Shell};

use crate::{
    app::{Action, App, View},
    export, generator, gfonts,
    model::{Design, Frame, Kind, Node, Size},
    storage, theme,
};

#[test]
fn legacy_import_copies_only_the_selected_design_and_preserves_its_ids() {
    let temp = tempfile::tempdir().unwrap();
    let dirs = ProjectDirs::new(temp.path().join("destination.json"));
    let source = temp.path().join("legacy/designs.json");
    let untouched = Design::new("Other design", theme::default_theme());
    let original = generator::mediconnect_design();
    let bytes = serde_json::to_vec(&[untouched, original.clone()]).unwrap();
    fullapp_store::atomic_write(&source, &bytes).unwrap();

    let mut module = App::new();
    module.open(&dirs).unwrap();
    module
        .receive(
            ModuleMessage::OpenFile(source.clone()),
            &mut Shell::default(),
        )
        .unwrap();
    assert_eq!(module.design().unwrap().name, "destination");
    module.import.as_mut().unwrap().selected = 1;
    module.confirm_import().unwrap();

    let (saved, warning) = storage::open_design(&dirs).unwrap();
    assert!(warning.is_none());
    assert_eq!(saved, original);
    assert_eq!(fs::read(&source).unwrap(), bytes);

    fs::write(&source, b"not json").unwrap();
    assert!(module
        .receive(
            ModuleMessage::OpenFile(source.clone()),
            &mut Shell::default()
        )
        .is_err());
    assert!(module.import_error.is_some());
    assert_eq!(fs::read(source).unwrap(), b"not json");
    assert_eq!(storage::open_design(&dirs).unwrap().0, original);
}

#[test]
fn an_unreadable_sidecar_is_archived_once_and_survives_the_next_save() {
    let temp = tempfile::tempdir().unwrap();
    let dirs = ProjectDirs::new(temp.path().join("app.json"));
    fs::create_dir(&dirs.design).unwrap();
    let active = dirs.design.join("design.json");
    let backups = || {
        fs::read_dir(&dirs.design)
            .unwrap()
            .filter_map(Result::ok)
            .filter(|entry| entry.file_name().to_string_lossy().starts_with("recovery-"))
            .map(|entry| entry.path().join("design.json"))
            .collect::<Vec<_>>()
    };

    let invalid = b"{\xff broken";
    fs::write(&active, invalid).unwrap();
    let (mut fresh, warning) = storage::open_design(&dirs).unwrap();
    let archive = backups().pop().unwrap();
    assert!(warning.unwrap().contains(&archive.display().to_string()));
    assert_eq!(fs::read(&archive).unwrap(), invalid);
    assert!(!active.exists());
    assert!(storage::open_design(&dirs).unwrap().1.is_none());
    assert_eq!(backups(), [archive.clone()]);

    fresh
        .frames
        .push(Frame::new("Edited", "phone-max", generator::blank()));
    storage::save_design(&dirs.design, &fresh).unwrap();
    assert_eq!(storage::open_design(&dirs).unwrap().0, fresh);
    assert_eq!(fs::read(&archive).unwrap(), invalid);

    fs::write(&active, b"{another broken file").unwrap();
    assert!(storage::open_design(&dirs).unwrap().1.is_some());
    assert_eq!(backups().len(), 2);
    assert_eq!(fs::read(&archive).unwrap(), invalid);
}

#[test]
fn arriving_without_a_design_shows_the_home_page_until_creation() {
    let temp = tempfile::tempdir().unwrap();
    let dirs = ProjectDirs::new(temp.path().join("app.json"));
    let mut module = App::new();
    module.open(&dirs).unwrap();
    assert_eq!(module.view, View::Home);

    let ctx = egui::Context::default();
    let mut fonts = FontDefinitions::default();
    crate::register_fonts(&mut fonts);
    ctx.set_fonts(fonts);
    let screen = egui::Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 800.0));
    for _ in 0..2 {
        let input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
        let _ = ctx.run(input, |ctx| module.ui(ctx, &mut Shell::new(true)));
    }
    assert_eq!(module.view, View::Home);

    module.generation_prompt = "A fitness tracking app".into();
    let _ = ctx.run(Default::default(), |ctx| module.generate_app(ctx));
    assert_eq!(module.view, View::Editor);
    assert!(!module.design().unwrap().frames.is_empty());

    storage::save_design(&dirs.design, module.design().unwrap()).unwrap();
    let mut again = App::new();
    again.open(&dirs).unwrap();
    assert_eq!(again.view, View::Home);
    again.open_editor();
    assert_eq!(again.view, View::Editor);
}

#[test]
fn the_home_page_creates_a_blank_design_and_comes_back() {
    let mut module = App::new();
    assert_eq!(module.view, View::Home);
    let ctx = egui::Context::default();
    let _ = ctx.run(Default::default(), |ctx| module.create_design_from_home(ctx, true));
    assert_eq!(module.view, View::Editor);
    assert_eq!(module.design().unwrap().frames.len(), 1);
    let _ = ctx.run(Default::default(), |ctx| module.run(ctx, Action::GoHome));
    assert_eq!(module.view, View::Home);
    module.open_editor();
    module.focused();
    assert_eq!(module.view, View::Home);
    let _ = ctx.run(Default::default(), |ctx| module.delete_design(ctx));
    assert_eq!(module.view, View::Home);
    assert!(module.design().unwrap().frames.is_empty());
}

#[test]
fn a_blank_frame_from_the_home_page_opens_the_editor() {
    let mut module = App::new();
    assert_eq!(module.view, View::Home);
    let ctx = egui::Context::default();
    let _ = ctx.run(Default::default(), |ctx| module.run(ctx, Action::NewBlankFrame));
    assert_eq!(module.view, View::Editor);
    assert_eq!(module.design().unwrap().frames.len(), 1);
}

#[test]
fn send_to_screen_renders_the_full_frame_outside_the_visible_canvas() {
    let temp = tempfile::tempdir().unwrap();
    let dirs = ProjectDirs::new(temp.path().join("app.json"));
    let mut design = Design::new("Studio", theme::default_theme());
    let mut node = Node::new(Kind::Container);
    node.props.width = Size::Fill;
    node.props.height = Size::Fill;
    node.props.fill = "#F27B22".into();
    node.props.radius = 0.0;
    node.props.border_width = 0.0;
    node.props.padding = [0.0; 4];
    let mut photo = Node::new(Kind::Image);
    photo.name = "Sample portrait".into();
    photo.props.width = Size::Fixed(26.0);
    photo.props.height = Size::Fixed(50.0);
    node.children.push(photo);

    let image = image::RgbaImage::from_pixel(8, 16, image::Rgba([34, 149, 200, 255]));
    let mut bytes = std::io::Cursor::new(Vec::new());
    image.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    let file = crate::images::project_image(&dirs.design, "vertical:sample portrait");
    assert!(file
        .strip_prefix(&dirs.design)
        .unwrap()
        .starts_with("images"));
    fullapp_store::atomic_write(&file, &bytes.into_inner()).unwrap();
    let mut frame = Frame::new("Offscreen", "custom", node);
    frame.x = 13000.0;
    frame.y = -2900.0;
    frame.w = 57.0;
    frame.h = 91.0;
    let id = frame.id;
    design.frames.push(frame);
    storage::save_design(&dirs.design, &design).unwrap();

    let mut module = App::new();
    module.open(&dirs).unwrap();
    module.fit_pending = false;
    module.zoom = 0.05;
    module.pan = vec2(-25000.0, 45000.0);
    module.canvas_rect = Rect::from_min_size(pos2(12.0, 43.0), vec2(18.0, 11.0));
    module.sel_frame = Some(id);
    module.want.push(Action::SendToScreen);

    let ctx = egui::Context::default();
    let mut fonts = FontDefinitions::default();
    crate::register_fonts(&mut fonts);
    ctx.set_fonts(fonts);
    let mut shell = Shell::new(true);
    let _ = ctx.run(Default::default(), |ctx| module.ui(ctx, &mut shell));
    let Some(Request::Send {
        to,
        message: ModuleMessage::Screenshot(screenshot),
    }) = shell.pop()
    else {
        panic!("Design did not send the PNG");
    };
    assert_eq!(to, fullapp_module::ModuleId::Screen);
    assert_eq!(screenshot.name, "Offscreen");
    assert_eq!(screenshot.size, [57, 91]);
    assert_eq!(screenshot.language, None);
    let rgba = image::load_from_memory(&screenshot.image_png)
        .unwrap()
        .into_rgba8();
    assert_eq!(rgba.dimensions(), (57, 91));
    let orange = Color32::from_rgb(0xF2, 0x7B, 0x22).to_array();
    let blue = [34, 149, 200, 255];
    for (x, y, expected) in [(0, 0, orange), (28, 45, blue), (56, 90, orange)] {
        let pixel = rgba.get_pixel(x, y).0;
        assert!(
            pixel
                .into_iter()
                .zip(expected)
                .all(|(a, b)| a.abs_diff(b) <= 1),
            "{x}, {y}: {pixel:?} vs {expected:?}"
        );
    }
    assert_eq!(module.zoom, 0.05);
    assert_eq!(module.pan, vec2(-25000.0, 45000.0));
}

#[test]
fn native_fixture_import_layout_and_png() {
    let Some(gate) = std::env::var_os("FULLAPP_DESIGN_NATIVE_GATE").map(PathBuf::from) else {
        return;
    };
    let output = PathBuf::from(
        std::env::var_os("FULLAPP_DESIGN_GATE_OUTPUT")
            .expect("Set the comparison output directory"),
    );
    fs::create_dir_all(&output).unwrap();
    let temp = tempfile::tempdir().unwrap();
    let dirs = ProjectDirs::new(temp.path().join("fixture.json"));
    let source = gate.join("designs.json");
    let original = fs::read(&source).unwrap();

    let mut module = App::new();
    module.open(&dirs).unwrap();
    module
        .receive(
            ModuleMessage::OpenFile(source.clone()),
            &mut Shell::default(),
        )
        .unwrap();
    module.confirm_import().unwrap();
    let (saved, warning) = storage::open_design(&dirs).unwrap();
    let [native]: [Design; 1] = serde_json::from_slice(&original).unwrap();
    assert!(warning.is_none());
    assert!(
        saved == native,
        "The reloaded Design model differs from the native fixture"
    );
    assert_eq!(fs::read(&source).unwrap(), original);

    let stems = [
        "01-connexion",
        "02-tableau-de-bord",
        "03-dossier-patient",
        "04-consultation",
        "05-ordonnances",
        "06-calendrier",
        "07-parametres",
    ];
    assert_eq!((saved.frames.len(), saved.components.len()), (7, 18));

    let mut fonts = FontDefinitions::default();
    crate::register_fonts(&mut fonts);
    let theme = &saved.theme;
    let families = [
        &*theme.font_primary,
        &*theme.font_secondary,
        &*theme.font_mono,
    ];
    gfonts::register_for_export(&mut fonts, &gate.join("fonts"), &families);
    for (stem, frame) in stems.into_iter().zip(&saved.frames) {
        let size = export::pixel_size(frame).unwrap();
        let mut layout = serde_json::Value::Null;
        let rgba = export::raster_frame(
            &saved,
            frame,
            size,
            Some(&dirs.design),
            fonts.clone(),
            |laid| {
                let nodes: Vec<_> = laid.iter().map(|node| serde_json::json!({
                "kind": node.node.kind,
                "name": node.node.name,
                "text": node.node.props.text,
                "depth": node.depth,
                "rect": [node.rect.min.x, node.rect.min.y, node.rect.max.x, node.rect.max.y],
            })).collect();
                layout = serde_json::json!({"name": frame.name, "size": size, "nodes": nodes});
            },
        )
        .unwrap();
        let name = format!("{stem}.layout.json");
        fs::write(
            output.join(&name),
            serde_json::to_vec_pretty(&layout).unwrap(),
        )
        .unwrap();
        let reference: serde_json::Value =
            serde_json::from_slice(&fs::read(gate.join("frames").join(name)).unwrap()).unwrap();
        let dr = reference["nodes"].as_array().unwrap();
        let dc = layout["nodes"].as_array().unwrap();
        assert_eq!(layout["name"], reference["name"]);
        assert_eq!(layout["size"], reference["size"]);
        assert_eq!(dc.len(), dr.len());
        for (candidate, native) in dc.iter().zip(dr) {
            for key in ["kind", "name", "text", "depth"] {
                assert_eq!(candidate[key], native[key], "{stem}: {key}");
            }
            for (candidate, native) in candidate["rect"]
                .as_array()
                .unwrap()
                .iter()
                .zip(native["rect"].as_array().unwrap())
            {
                let delta = (candidate.as_f64().unwrap() - native.as_f64().unwrap()).abs();
                assert!(delta < 0.0001, "{stem}: {candidate} vs {native}");
            }
        }
        assert_eq!(rgba.dimensions(), (size[0], size[1]));
        assert!(rgba.pixels().any(|p| p != rgba.get_pixel(0, 0)));
        rgba.save(output.join(format!("{stem}.png"))).unwrap();
        println!("{stem}\t{}×{}\t{} nœuds", size[0], size[1], dc.len());
    }
}
