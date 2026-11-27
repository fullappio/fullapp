use super::*;

static SAMPLE: Catalog = Catalog::new("sample", ["hello = Hello { $name }\nonly-en = Only\n", "hello = Bonjour { $name }\n"]);

#[test]
fn every_common_text_exists_in_every_language() {
    assert_eq!(check::problems(&COMMON), Vec::<String>::new());
    for key in ["cancel", "save", "delete", "close", "add", "ok", "done"] {
        assert!(COMMON.has(Language::English, key) && COMMON.has(Language::French, key), "{key}");
    }
}

#[test]
fn a_text_falls_back_to_english_then_to_its_key() {
    assert_eq!(tr_in(&SAMPLE, Language::French, "hello", vec![("name", Value::from("Ada"))]), "Bonjour Ada");
    assert_eq!(tr_in(&SAMPLE, Language::French, "only-en", Vec::new()), "Only");
    assert_eq!(tr_in(&SAMPLE, Language::French, "cancel", Vec::new()), "Annuler");
    assert_eq!(tr_in(&SAMPLE, Language::English, "cancel", Vec::new()), "Cancel");
    assert_eq!(tr_in(&SAMPLE, Language::English, "nowhere", Vec::new()), "nowhere");
}

#[test]
fn the_check_finds_missing_texts_and_different_arguments() {
    static ODD: Catalog = Catalog::new("odd", ["a = A { $x }\nb = B\n", "a = A { $y }\nc = C\n"]);
    let problems = check::problems(&ODD);
    assert!(problems.iter().any(|p| p.contains("missing b")), "{problems:?}");
    assert!(problems.iter().any(|p| p.contains("c is not in en")), "{problems:?}");
    assert!(problems.iter().any(|p| p.contains("a takes")), "{problems:?}");
    assert!(check::problems(&SAMPLE).iter().any(|p| p.contains("missing only-en")));
}

#[test]
fn system_locales_name_a_language() {
    assert_eq!(Language::from_code("fr-FR"), Some(Language::French));
    assert_eq!(Language::from_code("fr_CA.UTF-8"), Some(Language::French));
    assert_eq!(Language::from_code("en-GB"), Some(Language::English));
    assert_eq!(Language::from_code("de-DE"), None);
    assert_eq!(language(), Language::English);
}

#[test]
fn the_label_guard_sees_literal_texts_but_not_keys() {
    let dir = std::env::temp_dir().join(format!("fullapp-i18n-guard-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("sample.rs"),
        "fn f(ui: &mut Ui) {\n    ui.label(\"Hello there\");\n    ui.label(t!(\"hello-there\"));\n    text(ui, pos, Align2::LEFT_CENTER, \"#\", font, c);\n    ui.button(format!(\"{} ({})\", a, b));\n    let id = Id::new(\"Some id\");\n    ui.label(name);\n}\n",
    )
    .unwrap();
    let found = check::hardcoded_labels(&dir);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("Hello there"));
    assert_eq!(check::used_keys(&dir).into_iter().map(|(_, key)| key).collect::<Vec<_>>(), vec!["hello-there"]);
    let _ = std::fs::remove_dir_all(&dir);
}
