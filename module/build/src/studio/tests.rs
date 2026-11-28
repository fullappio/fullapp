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
                    let nested = crate::studio::look::legacy(ui, |ui| ui.visuals().dark_mode);
                    seen = Some((inner, ui.ctx().style().visuals.dark_mode, nested));
                    ui.painter().rect_filled(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(4.0, 4.0)), 0, inner);
                });
                assert!(ui.visuals().dark_mode && ctx.style().visuals.dark_mode);
            });
            assert!(!fullapp_theme::exempt(ctx).is_empty());
        });
        let (text, ctx_dark, nested_dark) = seen.unwrap();
        assert_eq!(text, fullapp_theme::of(!light).get(fullapp_theme::Role::Text));
        assert_eq!(ctx_dark, !light);
        assert!(nested_dark);
    }
}

#[test]
fn the_build_roles_keep_the_dark_colours_and_the_light_recolouring() {
    assert_eq!(fullapp_theme::dark().get(fullapp_theme::Role::BuildStudioRed), crate::studio::RED);
    assert_eq!(fullapp_theme::dark().get(fullapp_theme::Role::BuildStudioYellow), crate::studio::YELLOW);
    assert_eq!(fullapp_theme::light().get(fullapp_theme::Role::BuildStudioMenuFill), fullapp_theme::recolour(fullapp_theme::dark().get(fullapp_theme::Role::BuildStudioMenuFill)));
}
