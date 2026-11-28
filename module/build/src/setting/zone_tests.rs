use std::path::{Path, PathBuf};

const ZONE: [&str; 4] = ["setting", "dashboard", "marketplace", "localization"];

const CONTENT: [&str; 2] = ["/setting/visual.rs:", "/marketplace/mod.rs:"];

fn zone() -> Vec<PathBuf> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    ZONE.iter().map(|dir| src.join(dir)).collect()
}

fn content(line: &String) -> bool {
    CONTENT.iter().any(|file| line.contains(file))
}

#[test]
fn every_text_exists_in_both_languages_and_every_used_key_exists() {
    assert_eq!(fullapp_i18n::check::problems(&crate::LOCALE), Vec::<String>::new());
    let unknown: Vec<String> = zone().iter().flat_map(|dir| fullapp_i18n::check::unknown_keys(&crate::LOCALE, dir)).collect();
    assert_eq!(unknown, Vec::<String>::new());
    for section in crate::setting::SECTIONS {
        let key = crate::setting::nav::page_key(section.name);
        for language in fullapp_i18n::Language::ALL {
            assert!(crate::LOCALE.has(language, &key), "{key}");
        }
    }
}

#[test]
fn no_hardcoded_label_and_no_interface_colour_literal() {
    let labels: Vec<String> = zone().iter().flat_map(|dir| fullapp_i18n::check::hardcoded_labels(dir)).filter(|line| !content(line)).collect();
    assert_eq!(labels, Vec::<String>::new());
    let colours: Vec<String> = zone().iter().flat_map(|dir| fullapp_theme::guard::literal_colours(dir)).filter(|line| !content(line)).collect();
    assert_eq!(colours, Vec::<String>::new());
}

#[test]
fn the_settings_read_french() {
    let french = |key: &str| fullapp_i18n::tr_in(&crate::LOCALE, fullapp_i18n::Language::French, key, Vec::new());
    let english = |key: &str| fullapp_i18n::tr_in(&crate::LOCALE, fullapp_i18n::Language::English, key, Vec::new());
    assert_eq!(english(&crate::setting::nav::page_key("App Details")), "App Details");
    assert_eq!(french(&crate::setting::nav::page_key("App Details")), "Détails de l’app");
    assert_eq!(french("cancel"), "Annuler");
}

#[test]
fn the_zone_colours_are_the_old_ones_in_dark() {
    let dark = egui::Visuals::dark();
    assert_eq!(fullapp_theme::color(&dark, fullapp_theme::Role::BuildSettingBright), egui::Color32::WHITE);
    let light = crate::setting::look::lighten(&dark);
    assert!(!light.dark_mode);
}
