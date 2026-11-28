use std::path::{Path, PathBuf};

fn zone() -> [PathBuf; 2] {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    [src.join("editor"), src.join("widget").join("ui")]
}

fn kept(line: &str) -> bool {
    let file = line.split(':').next().unwrap_or_default();
    let name = Path::new(file).file_name().and_then(|name| name.to_str()).unwrap_or_default();
    !name.starts_with("content") && !name.ends_with("tests.rs")
}

fn ff_names(dir: &Path) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for (path, code) in fullapp_theme::guard::sources(dir) {
        if !kept(&path.display().to_string()) {
            continue;
        }
        let mut from = 0;
        while let Some(at) = code[from..].find("ff(\"") {
            let start = from + at;
            from = start + 4;
            if code[..start].chars().next_back().is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') {
                continue;
            }
            let Some(end) = code[from..].find('"') else { break };
            let line = code[..start].lines().count();
            out.push((format!("{}:{line}", path.display()), code[from..from + end].to_string()));
        }
    }
    out
}

#[test]
fn every_editor_text_exists_in_both_languages() {
    assert_eq!(fullapp_i18n::check::problems(&crate::LOCALE), Vec::<String>::new());
    for dir in zone() {
        assert_eq!(fullapp_i18n::check::unknown_keys(&crate::LOCALE, &dir), Vec::<String>::new());
        for (at, name) in ff_names(&dir) {
            let key = super::tone::ff_key(&name);
            for language in fullapp_i18n::Language::ALL {
                assert!(crate::LOCALE.has(language, &key), "{at}: {name} ({key}) in {}", language.code());
            }
        }
    }
}

#[test]
fn no_hardcoded_label_and_no_interface_colour_literal_in_the_editor() {
    for dir in zone() {
        let labels: Vec<String> = fullapp_i18n::check::hardcoded_labels(&dir).into_iter().filter(|line| kept(line)).collect();
        assert_eq!(labels, Vec::<String>::new());
        let colours: Vec<String> = fullapp_theme::guard::literal_colours(&dir).into_iter().filter(|line| kept(line)).collect();
        assert_eq!(colours, Vec::<String>::new());
    }
}

#[test]
fn flutterflow_names_read_french_and_fall_back_to_english() {
    assert_eq!(super::tone::ff_key("Set Dark Mode"), "ff-set-dark-mode");
    assert_eq!(super::tone::ff_key("TextField"), "ff-text-field");
    assert_eq!(super::tone::ff("No Such FlutterFlow Name"), "No Such FlutterFlow Name");
    let french = |key: &str| fullapp_i18n::tr_in(&crate::LOCALE, fullapp_i18n::Language::French, key, Vec::new());
    assert_eq!(french("cancel"), "Annuler");
    assert_eq!(french("ff-column"), "Colonne");
    let english = fullapp_i18n::tr_in(&crate::LOCALE, fullapp_i18n::Language::English, "build-left-tree-title-tip", Vec::new());
    assert!(english.contains("added:\n\n• Orange: Add as child\n") && english.ends_with("Drag and drop is disabled when searching for widgets."), "{english:?}");
    assert!(french("build-left-tree-title-tip").ends_with("pendant une recherche de widgets."));
}

#[test]
fn the_light_editor_paints_with_the_light_visuals() {
    let dark = egui::Visuals::dark();
    let light = super::tone::light_visuals(&dark);
    assert!(!light.dark_mode);
    assert_eq!(light.panel_fill, fullapp_theme::recolour(dark.panel_fill));
    assert_eq!(fullapp_theme::color(&light, fullapp_theme::Role::Text), fullapp_theme::light().get(fullapp_theme::Role::Text));
}
