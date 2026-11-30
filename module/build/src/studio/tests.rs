use std::path::{Path, PathBuf};

const ZONE: [&str; 4] = ["action", "ai", "run", "studio"];

fn src() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

fn table_keys(dir: &Path) -> Vec<String> {
    fullapp_theme::guard::sources(dir)
        .into_iter()
        .flat_map(|(_, code)| {
            let mut keys = Vec::new();
            let mut rest = code.as_str();
            while let Some(at) = rest.find("\"build-") {
                let tail = &rest[at + 1..];
                let end = tail.find('"').unwrap_or(0);
                let key = &tail[..end];
                if key.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
                    keys.push(key.to_string());
                }
                rest = &tail[end..];
            }
            keys
        })
        .collect()
}

#[test]
fn every_text_of_the_studio_zone_exists_in_both_languages() {
    assert_eq!(fullapp_i18n::check::problems(&crate::LOCALE), Vec::<String>::new());
    for dir in ZONE.iter().map(|dir| src().join(dir)).chain([src().join("render")]) {
        assert_eq!(fullapp_i18n::check::unknown_keys(&crate::LOCALE, &dir), Vec::<String>::new());
        for key in table_keys(&dir) {
            for language in fullapp_i18n::Language::ALL {
                assert!(crate::LOCALE.has(language, &key), "{key} ({})", language.code());
            }
        }
    }
}

#[test]
fn no_hardcoded_label_and_no_interface_colour_literal_in_the_studio_zone() {
    let media = |line: &String| line.contains("/render/media.rs:");
    for dir in ZONE {
        assert_eq!(fullapp_i18n::check::hardcoded_labels(&src().join(dir)), Vec::<String>::new(), "{dir}");
        assert_eq!(fullapp_theme::guard::literal_colours(&src().join(dir)), Vec::<String>::new(), "{dir}");
    }
    let render = src().join("render");
    assert_eq!(fullapp_i18n::check::hardcoded_labels(&render).into_iter().filter(media).collect::<Vec<_>>(), Vec::<String>::new());
    assert_eq!(fullapp_theme::guard::literal_colours(&render).into_iter().filter(media).collect::<Vec<_>>(), Vec::<String>::new());
}

#[test]
fn the_run_bar_keeps_a_single_menu_with_one_copy_of_each_action() {
    use crate::gate::audit::ui_test::{click, click_at, frame};
    let ctx = egui::Context::default();
    let mut app = crate::studio::FlowApp::for_test_sample(&ctx);
    app.local.demo_run();
    for _ in 0..4 { frame(&ctx, &mut app, [1600.0, 1000.0], vec![]); }
    let button = ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new("run-menu-button"))).expect("the run button");
    click_at(&ctx, &mut app, [1600.0, 1000.0], button.center());
    let output = frame(&ctx, &mut app, [1600.0, 1000.0], vec![]);
    fn collect(shape: &egui::Shape, out: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(text) => out.push(text.galley.job.text.clone()),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| collect(s, out)),
            _ => {}
        }
    }
    let mut texts = vec![];
    for shape in &output.shapes { collect(&shape.shape, &mut texts); }
    for label in ["Test, Run & Publish", "Start iOS Simulator", "Start Android Emulator", "Local run settings"] {
        assert_eq!(texts.iter().filter(|text| *text == label).count(), 1, "{label}: {texts:?}");
    }
    assert!(app.local.embed, "Local Run stays in the app instead of opening a second window");
    click(&ctx, &mut app, [1600.0, 1000.0], "Local run settings");
    assert!(app.local.panel && app.local.tab == 1, "one settings panel, on its setup tab");
}

#[test]
fn the_android_emulator_choice_stays_inside_the_run_menu() {
    use crate::gate::audit::ui_test::{click, click_at, frame};
    let ctx = egui::Context::default();
    let mut app = crate::studio::FlowApp::for_test_sample(&ctx);
    for _ in 0..4 { frame(&ctx, &mut app, [1600.0, 1000.0], vec![]); }
    let button = ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new("run-menu-button"))).expect("the run button");
    click_at(&ctx, &mut app, [1600.0, 1000.0], button.center());
    click(&ctx, &mut app, [1600.0, 1000.0], "Start Android Emulator");
    let output = frame(&ctx, &mut app, [1600.0, 1000.0], vec![]);
    fn collect(shape: &egui::Shape, out: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(text) => out.push(text.galley.job.text.clone()),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| collect(s, out)),
            _ => {}
        }
    }
    let mut texts = vec![];
    for shape in &output.shapes { collect(&shape.shape, &mut texts); }
    assert_eq!(texts.iter().filter(|text| *text == "Test, Run & Publish").count(), 1, "the first menu must stay open: {texts:?}");
    assert_eq!(texts.iter().filter(|text| *text == "Start Android Emulator").count(), 1, "one bar, one action: {texts:?}");
}

#[test]
fn the_studio_zone_reads_french() {
    let french = |key: &str| fullapp_i18n::tr_in(&crate::LOCALE, fullapp_i18n::Language::French, key, Vec::new());
    assert_eq!(french("build-studio-preferences"), "Préférences…");
    assert_eq!(french("build-studio-test-run-publish"), "Tester, lancer et publier");
    assert_eq!(french("cancel"), "Annuler");
    let running = fullapp_i18n::tr_in(&crate::LOCALE, fullapp_i18n::Language::French, "build-run-status-running", vec![("count", fullapp_i18n::Value::from(2))]);
    assert_eq!(running, "Lancée sur 2 appareils");
    let english = fullapp_i18n::tr_in(&crate::LOCALE, fullapp_i18n::Language::English, "build-ai-kept-files", vec![("count", fullapp_i18n::Value::from(1))]);
    assert_eq!(english, "1 edited file no longer follow the builder");
    let tag = fullapp_i18n::tr_in(&crate::LOCALE, fullapp_i18n::Language::English, "build-ai-tag-not-installed", Vec::new());
    assert_eq!(tag, " · not installed");
}

#[test]
fn a_zone_paints_with_the_light_theme_only_when_build_is_light() {
    let ctx = egui::Context::default();
    for light in [false, true] {
        let mut seen = None;
        let _ = ctx.run(Default::default(), |ctx| {
            crate::studio::look::set_light(ctx, light);
            egui::CentralPanel::default().show(ctx, |ui| {
                crate::studio::look::zone(ui, |ui| {
                    let inner = fullapp_theme::color(ui, fullapp_theme::Role::Text);
                    seen = Some((inner, ui.ctx().style().visuals.dark_mode));
                });
                assert!(ui.visuals().dark_mode && ctx.style().visuals.dark_mode);
            });
        });
        let (text, ctx_dark) = seen.unwrap();
        assert_eq!(text, fullapp_theme::of(!light).get(fullapp_theme::Role::Text));
        assert_eq!(ctx_dark, !light);
    }
}

#[test]
fn the_build_roles_keep_the_dark_colours_and_the_light_recolouring() {
    assert_eq!(fullapp_theme::dark().get(fullapp_theme::Role::BuildStudioRed), egui::Color32::from_rgb(0xF0, 0x5A, 0x63));
    assert_eq!(fullapp_theme::dark().get(fullapp_theme::Role::BuildStudioYellow), egui::Color32::from_rgb(0xF2, 0xC5, 0x4B));
    assert_eq!(fullapp_theme::light().get(fullapp_theme::Role::BuildStudioMenuFill), fullapp_theme::recolour(fullapp_theme::dark().get(fullapp_theme::Role::BuildStudioMenuFill)));
}
