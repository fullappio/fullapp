//! Project text inventory and Flutter localization. Keys depend on source text, never page order.
pub use fullapp_build_core::localization::*;
use crate::{export::codegen::CodeFile, core::model::*};
use crate::core::project_setting as setting;
use std::collections::{BTreeMap, BTreeSet};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_texts_are_named_after_their_words() {
        assert_eq!(text_name("Select Location"), "selectLocation");
        assert_eq!(text_name("ANNUAIRE MÉDICAL"), "annuaireMedical");
        assert_eq!(text_name("{{selectedDate}} à {{selectedTime}}"), "selectedDateASelectedTime");
        assert_eq!(text_name("50%"), "text50");
        assert_eq!(text_name("class"), "classText");
        let placeholders = standard_placeholders("Hi {{user.name}}");
        assert_eq!(placeholders, vec![("user.name".to_string(), "userName".to_string())]);
        assert_eq!(icu_message("Hi {{user.name}} l'{x}", &placeholders, true), "Hi {userName} l'''{'x'}'");
        assert_eq!(icu_message("Hi {{user.name}} l'x", &placeholders, false), "Hi {userName} l'x");
    }

    #[test]
    fn the_standard_style_exports_gen_l10n_files() {
        let mut p = Project::blank("Langues");
        setting::lang::LIST.set_rows(&mut p, &[vec!["en".into()], vec!["pt_BR".into()]]);
        setting::lang::PERSIST.set(&mut p, true);
        let files = export_files(&p);
        let path = |f: &str| files.iter().find(|x| x.path == f).map(|x| x.text.clone()).unwrap_or_default();
        assert!(path("l10n.yaml").contains("template-arb-file: app_en.arb\n"), "{}", path("l10n.yaml"));
        assert!(path("lib/l10n/app_pt.arb").starts_with("{\n  \"@@locale\": \"pt\""), "gen-l10n wants pt for pt_BR");
        let language = path("lib/core/internationalization.dart");
        assert!(language.contains("static const List<String> codes = ['en', 'pt_BR'];") && language.contains("  await AppLanguage.storeLocale(code);\n"), "{language}");
        assert!(!language.contains("STORE") && !language.contains("getText"), "{language}");
    }
    #[test]
    fn variable_diagnostics_preserve_saved_text_and_protect_export() {
        let mut p = crate::localization::translation_editor::review_project();
        let sources = sources(&p);
        let source = sources.iter().find(|s| s.text == "Welcome {{name}}").unwrap();
        assert_eq!(variable_issues(&source.text,"Bienvenue").missing, ["name"]);
        assert_eq!(usable_translation(&p,source,"fr"),source.text);
        assert_eq!(translation(&p,source,"fr"),"Bienvenue");
        let bad = variable_issues(&source.text,"Bonjour {{nom}} {{broken");
        assert_eq!(bad.missing,["name"]);
        assert_eq!(bad.unexpected,["nom"]);
        assert!(bad.malformed);
        assert!(malformed_variables("Hello {{}}"));
        assert!(malformed_variables("Hello }}"));
        assert!(!variable_issues(&source.text,"Bonjour {{ name }} {{name}}").any());
        set_translation(&mut p,&source.key,"fr","Bonjour {{ name }}".into());
        assert_eq!(usable_translation(&p,source,"fr"),"Bonjour {{ name }}");
        // Text must be in the inventory to generate localization; repeated tokens use a single binding.
        p.pages[0].root.children.push(Node::new(Kind::Text).with(|props|*props.text_mut()="Hello {{name}} {{name}}".into()));
        let code = expression(&p,"Hello {{name}} {{name}}");
        assert_eq!(code.matches(".toString()").count(),1,"{code}");
        let unknown = sources.iter().find(|s|s.text.contains("bookingCode")).unwrap();
        assert_eq!(undefined_variables(&p,unknown),["bookingCode"]);
        p.pages[0].state.push(Variable::new("bookingCode",VarType::String,"AB12"));
        assert!(undefined_variables(&p,unknown).is_empty());
        p.pages.push(Page::new("OtherPage"));
        p.pages[1].root = Node::new(Kind::Text).with(|props|*props.text_mut()=unknown.text.clone());
        let both = super::sources(&p).into_iter().find(|s|s.text==unknown.text).unwrap();
        assert_eq!(undefined_variables(&p,&both),["bookingCode"]);
        let files = export_files(&p);
        let fr = &files.iter().find(|f|f.path.ends_with("app_fr.arb")).unwrap().text;
        assert!(fr.contains("Bonjour {name}"), "{fr}");
        // Reproducible Flutter fixture: broken saved translation, valid variable text and language switching.
        let mut runtime = crate::localization::translation_editor::review_project();
        runtime.package_name = "translation_review".into();
        runtime.app_state.push(Variable::new("bookingCode",VarType::String,"AB12"));
        runtime.pages[0].root.children.push(Node::new(Kind::LanguageSelector));
        setting::lang::DEFAULT.set(&mut runtime,"fr");
        setting::lang::DETECT_DEVICE.set(&mut runtime,false);
        setting::perm::on("Camera").set(&mut runtime,true);
        let path = crate::repo::root().join("target/translations-runtime-project.json");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path,serde_json::to_string_pretty(&runtime).unwrap()).unwrap();
    }

    #[test]
    fn enabled_permission_messages_join_inventory_and_localized_platform_export() {
        let mut p = Project::blank("Permissions");
        setting::lang::LIST.set_rows(&mut p,&[vec!["en".into()],vec!["fr".into()]]);
        setting::perm::on("Camera").set(&mut p,true);
        setting::perm::message("Camera").set(&mut p,"Allow camera access");
        let source = sources(&p).into_iter().find(|s|s.text=="Allow camera access").unwrap();
        assert!(source.locations[0].starts_with("iOS Permission Messages /"));
        set_translation(&mut p,&source.key,"fr","Autoriser l’accès à la caméra".into());
        let files = export_files(&p);
        let strings = &files.iter().find(|f|f.path=="ios/Runner/fr.lproj/InfoPlist.strings").unwrap().text;
        assert!(strings.contains("NSCameraUsageDescription"));
        assert!(strings.contains("Autoriser l’accès à la caméra"));
    }

    #[test]
    fn saved_locale_aliases_keep_order_and_translations_when_exported() {
        let mut p = crate::core::model::Project::blank("Locale aliases");
        setting::lang::LIST.set_rows(&mut p, &[
            vec!["fr-CA".into()], vec!["en".into()], vec!["fr_CA".into()],
        ]);
        setting::lang::DEFAULT.set(&mut p, "fr-CA");
        let source = super::sources(&p).into_iter().next().unwrap();
        setting::lang::TRANSLATIONS.set_rows(&mut p, &[
            vec![source.key.clone(), "fr-CA".into(), "Texte enregistré".into()],
        ]);
        assert_eq!(super::codes(&p), ["fr_CA", "en"]);
        assert_eq!(super::translation(&p, &source, "fr_CA"), "Texte enregistré");
        let exported = super::export_files(&p);
        let arb = exported.iter().find(|f| f.path.ends_with("app_fr_CA.arb")).unwrap();
        let values: serde_json::Value = serde_json::from_str(&arb.text).unwrap();
        // Each text under its name (lot 4d).
        assert_eq!(values[&super::standard_names(&p)[&source.key]], "Texte enregistré");
        assert_eq!(values["@@locale"], "fr_CA");
        // Updating through either spelling replaces the same saved translation.
        super::set_translation(&mut p, &source.key, "fr_CA", "Nouveau texte".into());
        assert_eq!(setting::lang::TRANSLATIONS.rows(&p).len(), 1);
        assert_eq!(super::translation(&p, &source, "fr-CA"), "Nouveau texte");
    }
}
pub mod page;
pub mod translation_editor;
