//! Languages page reproduced from the official FlutterFlow localization demo.
use crate::{studio::*, localization::{self as l10n, SourceText}, core::{model::*, project_setting as setting}};
use egui::Ui;

pub fn fixed(p: &Project, key: &str, locale: &str) -> bool {
    setting::lang::FIXED.rows(p).iter().any(|r| r.len() >= 2 && r[0] == key && r[1].replace('-', "_") == locale.replace('-', "_"))
}
pub(crate) fn set_fixed(p: &mut Project, key: &str, locale: &str, on: bool) {
    let mut entries = setting::lang::FIXED.rows(p);
    entries.retain(|r| !(r.len() >= 2 && r[0] == key && r[1].replace('-', "_") == locale.replace('-', "_")));
    if on { entries.push(vec![key.into(), locale.into()]); }
    setting::lang::FIXED.set_rows(p, &entries);
}

/// Apply only intact results whose text and Fixed state have not changed in flight.
pub fn apply_results(p: &mut Project, data: &serde_json::Value) -> usize {
    let sources=l10n::sources(p);
    let codes=l10n::codes(p);
    let mut changed=0;
    for row in data.as_array().into_iter().flatten() {
        let locale=row["locale"].as_str().unwrap_or("");
        let key=row["key"].as_str().unwrap_or("");
        let value=row["text"].as_str().unwrap_or("");
        if !codes.iter().any(|code|code==locale) || locale==setting::lang::DEFAULT.str(p) {continue;}
        if let Some(source)=sources.iter().find(|s|s.key==key) {
            if !fixed(p,key,locale) && l10n::translation(p,source,locale)==row["before"].as_str().unwrap_or("")
                && !value.trim().is_empty() && !l10n::variable_issues(&source.text,value).any() {
                l10n::set_translation(p,key,locale,value.into());changed+=1;
            }
        }
    }
    changed
}

fn language_name(code: &str) -> String {
    crate::localization::languages::CATALOG.iter().find(|(c,_)| *c == code).map(|(_,name)| name.to_string()).unwrap_or_else(||code.into())
}

pub fn in_scope(source: &SourceText, scope: &str) -> bool {
    scope == "All pages" || source.locations.iter().any(|loc| loc.starts_with(&format!("{scope} /")))
}

fn select_language(p: &mut Project, mode: &str, code: &str) {
    let mut selected = crate::localization::selected_languages(p);
    match mode {
        "primary" => {setting::lang::DEFAULT.set(p,code);},
        "display" => {setting::lang::PREVIEW.set(p,code);},
        _ => {
            if let Some(index)=mode.strip_prefix("replace:").and_then(|s|s.parse::<usize>().ok()) {
                if index < selected.len() {
                    let old=selected[index][0].clone();
                    selected[index]=vec![code.into(),language_name(code)];
                    for key in [setting::lang::DEFAULT, setting::lang::PREVIEW] {
                        if key.or(p,"")==old {key.set(p,code);}
                    }
                }
            } else if !selected.iter().any(|r|r.first().is_some_and(|c|c==code)) {
                selected.push(vec![code.into(),language_name(code)]);
                if selected.len()==1 {setting::lang::DEFAULT.set(p,code);setting::lang::PREVIEW.set(p,code);}
            }
            setting::lang::LIST.set_rows(p,&selected);
        }
    }
}

/// Representative saved data for the layout review and regression checks.
pub fn review_project() -> Project {
    let mut p = Project::blank("Translation Review");
    p.pages[0].name = "WelcomePage".into();
    p.pages[0].app_bar = None;
    p.pages[0].root = Node::new(Kind::Column);
    p.app_state.push(Variable::new("name", VarType::String, "Camille"));
    for text in ["Welcome {{name}}", "Your booking {{bookingCode}}", "Continue", "Hello {{name}}"] {
        p.pages[0].root.children.push(Node::new(Kind::Text).with(|props| *props.text_mut() = text.into()));
    }
    setting::lang::LIST.set_rows(&mut p, &[vec!["en".into(), "English".into()], vec!["fr".into(), "French".into()], vec!["de".into(), "German".into()]]);
    setting::lang::DEFAULT.set(&mut p, "en");
    setting::lang::EDIT_LOCALE.set(&mut p, "fr");
    for (source, translated) in [("Welcome {{name}}", "Bienvenue"), ("Your booking {{bookingCode}}", "Votre réservation {{bookingCode}}"), ("Hello {{name}}", "Bonjour {{ name }}")] {
        l10n::set_translation(&mut p, &l10n::key(source), "fr", translated.into());
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gate::audit::ui_test::{click, frame};

    #[test]
    fn late_provider_results_preserve_fixed_and_manual_texts_and_reject_lost_variables() {
        let mut p = review_project();
        let welcome = l10n::key("Welcome {{name}}");
        let next = l10n::key("Continue");
        let data=serde_json::json!([
            {"locale":"de","key":welcome,"before":"","text":"Willkommen {{name}}"},
            {"locale":"de","key":next,"before":"","text":"Weiter"}
        ]);
        set_fixed(&mut p,&next,"de",true);
        assert_eq!(apply_results(&mut p,&data),1);
        let source=l10n::sources(&p).into_iter().find(|s|s.key==welcome).unwrap();
        l10n::set_translation(&mut p,&welcome,"de","Meine Übersetzung {{name}}".into());
        set_fixed(&mut p,&next,"de",false);
        assert_eq!(apply_results(&mut p,&data),1);
        assert_eq!(l10n::translation(&p,&source,"de"),"Meine Übersetzung {{name}}");
        l10n::set_translation(&mut p,&welcome,"de",String::new());
        assert_eq!(apply_results(&mut p,&serde_json::json!([{"locale":"de","key":welcome,"before":"","text":"Willkommen"}])),0);
    }

    #[test]
    fn languages_page_uses_original_groups_and_preserves_saved_translations() {
        let ctx=egui::Context::default();
        let mut app=FlowApp::for_test_sample(&ctx);
        app.project.open(review_project());app.editing=Editing::Page(app.project.pages[0].id);
        app.left=LeftTab::Settings;
        app.schema.settings_sel=crate::setting::SECTIONS.iter().position(|s|s.name=="Languages").unwrap();
        let saved=setting::lang::TRANSLATIONS.or(&app.project,"");
        let size=[1600.0,1500.0];
        click(&ctx,&mut app,size,"Persist Selection");
        assert_eq!(setting::lang::PERSIST.get(&app.project),"true");
        click(&ctx,&mut app,size,"Add a language");
        click(&ctx,&mut app,size,"Afrikaans");
        assert!(l10n::codes(&app.project).contains(&"af".to_string()));
        // The toolbar has the same page name: click the last matching label.
        let output=frame(&ctx,&mut app,size,vec![]);
        fn locate(s:&egui::Shape)->Option<egui::Pos2>{match s {egui::Shape::Text(t) if t.galley.job.text=="WelcomePage"=>Some(t.pos+t.galley.size()/2.0),egui::Shape::Vec(ss)=>ss.iter().rev().find_map(locate),_=>None}}
        let pos=output.shapes.iter().rev().find_map(|s|locate(&s.shape)).unwrap();
        for pressed in [true,false]{frame(&ctx,&mut app,size,vec![egui::Event::PointerMoved(pos),egui::Event::PointerButton{pos,button:egui::PointerButton::Primary,pressed,modifiers:egui::Modifiers::NONE}]);}
        let out=frame(&ctx,&mut app,size,vec![]);
        fn labels(s:&egui::Shape,v:&mut Vec<String>) {match s {egui::Shape::Text(t)=>v.push(t.galley.job.text.clone()),egui::Shape::Vec(ss)=>for s in ss {labels(s,v)},_=>{}}}
        let mut text=vec![];for s in out.shapes {labels(&s.shape,&mut text);}
        for expected in ["Primary Language","Display Language","App languages","Translations","PAGES AND COMPONENTS","Translate Page","Afrikaans","English","French","German"] {assert!(text.iter().any(|s|s==expected),"Missing {expected}");}
        for invented in ["Manage translations","Automatic Translation","Translation language","Runtime language","Variable issues","Export translations JSON"] {assert!(!text.iter().any(|s|s==invented),"Invented UI remains: {invented}");}
        assert_eq!(setting::lang::TRANSLATIONS.or(&app.project,""),saved);
        select_language(app.project.setup(),"display","fr");
        assert_eq!(setting::lang::PREVIEW.or(&app.project,""),"fr");
        assert_eq!(setting::lang::TRANSLATIONS.or(&app.project,""),saved);
        let roundtrip:Project=serde_json::from_str(&serde_json::to_string(&app.project).unwrap()).unwrap();
        assert_eq!(setting::lang::TRANSLATIONS.or(&roundtrip,""),saved);
    }
}


pub(crate) fn translate_dialog(p: &mut Project, ui: &mut Ui, scope: &str) {
    fullapp_ui::control::note_size(ui, "Automatic translation uses Google Cloud Translation. This standalone app requires your Google API key.", 12.0);
    ui.label("Google Translation API key");
    let mut typed = crate::core::project_setting::lang::API_KEY.get(p);
    if ui.add(egui::TextEdit::singleline(&mut typed).password(true).desired_width(f32::INFINITY)).changed() {
        crate::core::project_setting::lang::API_KEY.set(p, typed);
    }
    let key = crate::core::project_setting::lang::API_KEY.get(p);
    let codes = crate::localization::codes(p);
    let primary = crate::core::project_setting::lang::DEFAULT.or(p, &codes[0]);
    let sources = crate::localization::sources(p).into_iter()
        .filter(|s| crate::localization::translation_editor::in_scope(s, scope)).collect::<Vec<_>>();
    let pending = codes.iter().filter(|c| **c != primary).flat_map(|locale| {
        sources.iter().filter(|s| crate::localization::page::translatable(p, s, scope, locale))
            .map(|s| (locale.clone(), s.clone(), crate::localization::translation(p, s, locale))).collect::<Vec<_>>()
    }).collect::<Vec<_>>();
    let ready = !key.is_empty() && !pending.is_empty();
    ui.add_space(8.0);
    fullapp_ui::control::note_size(ui, "Fixed texts are preserved. The selected texts are sent to Google when you click Translate.", 12.0);
    ui.add_enabled_ui(ready, |ui| {
        if let Some(value) = crate::setting::integration::service_request::remote(ui, &format!("translate-{}-{scope}",p.package_name), "Translate", move || {
            let mut results = vec![];
            for locale in codes.iter().filter(|c| **c != primary) {
                let entries = pending.iter().filter(|(code,_,_)| code == locale).collect::<Vec<_>>();
                for batch in entries.chunks(64) {
                    let body = serde_json::json!({"q":batch.iter().map(|(_,s,_)|s.text.clone()).collect::<Vec<_>>(),"source":primary.split('_').next().unwrap_or("en"),"target":locale.split('_').next().unwrap_or("en"),"format":"text","key":key});
                    let response = crate::setting::integration::service_request::request("https://translation.googleapis.com/language/translate/v2", &[], Some(body))?;
                    let values = response.pointer("/data/translations").and_then(serde_json::Value::as_array).ok_or("Google returned no translations.")?;
                    if values.len() != batch.len() { return Err("Google returned an incomplete translation batch.".into()); }
                    for ((_,source,before),value) in batch.iter().zip(values) {
                        let translated = value["translatedText"].as_str().unwrap_or("");
                        if translated.trim().is_empty() || crate::localization::variable_issues(&source.text, translated).any() {
                            return Err("Google returned empty text or changed a variable. No translations were applied.".into());
                        }
                        results.push(serde_json::json!({"locale":locale,"key":source.key,"before":before,"text":translated}));
                    }
                }
            }
            Ok(serde_json::json!(results))
        }) {
            let count=crate::localization::translation_editor::apply_results(p,&value);
            crate::setting::integration::service_request::message(ui, format!("{count} translations updated."));
        }
    });
    if !ready { fullapp_ui::control::note_size(ui, "Add another language and enter a Google API key to translate.", 12.0); }
}

#[cfg(test)]
mod fixture_tests {
    use crate::core::model::*;
    use crate::core::project_setting as setting;

    #[test]
    fn translation_export_fixture_links_pages_components_and_device_language() {
        let mut p = Project::blank("Project Setup Preview");
        p.package_name = "project_setup_preview".into();
        p.pages[0].app_bar.as_mut().unwrap().title = "Welcome".into();
        p.pages[0].root = Node::new(Kind::Column);
        p.pages[0].root.children = vec![
            Node::new(Kind::Text).with(|p| *p.text_mut() = "Hello world".into()),
            Node::new(Kind::LanguageSelector),
        ];
        setting::lang::LIST.set_rows(&mut p, &[vec!["en".into(), "English".into()], vec!["fr".into(), "French".into()]]);
        setting::lang::DETECT_DEVICE.set(&mut p, true);
        setting::lang::DEFAULT.set(&mut p, "en");
        for (source, value) in [
            ("Welcome", "Bienvenue"),
            ("Hello world", "Bonjour le monde"),
        ] {
            crate::localization::set_translation(
                &mut p,
                &crate::localization::key(source),
                "fr",
                value.into(),
            );
        }
        let sources = crate::localization::sources(&p);
        assert_eq!(sources.len(), 2);
        let key = crate::localization::key("Hello world");
        p.pages[0].name = "RenamedPage".into();
        assert!(crate::localization::sources(&p)
            .iter()
            .any(|s| s.key == key));
        let files = crate::export::codegen::all_files(&p);
        assert!(files
            .iter()
            .find(|f| f.path.starts_with("lib/pages/"))
            .unwrap()
            .text
            .contains("AppLocalizations.of(context)!.helloWorld"));
        assert!(files
            .iter()
            .any(|f| f.path == "lib/l10n/app_fr.arb" && f.text.contains("Bonjour le monde")));
        p.pages[0].nav_item=Some(NavItem{label:"Home".into(),icon:"home".into()});p.show_nav_bar=true;
        let mut second_page = Page::new("SavedPage");
        second_page.nav_item = Some(NavItem { label: "Saved".into(), icon: "favorite".into() });
        p.pages.push(second_page);
        crate::localization::set_translation(&mut p,&crate::localization::key("Home"),"fr","Accueil".into());
        assert!(crate::export::codegen::main_file(&p).text.contains(&format!("AppLocalizations.of(context)!.{}",crate::localization::standard_names(&p)[&crate::localization::key("Home")])));
        let path = crate::repo::root().join("target/project-setup-project.json");
        std::fs::write(path, serde_json::to_string_pretty(&p).unwrap()).unwrap();
        let mut button = Node::new(Kind::Button).with(|p| *p.text_mut() = "Request camera".into());
        button.flows.push(ActionFlow {
            trigger: Trigger::OnTap,
            actions: vec![
                Action::Do(crate::action::new_call(
                    crate::action::def("request_permissions").unwrap(),
                )),
                Action::Do(crate::action::new_call(
                    crate::action::def("set_app_language").unwrap(),
                )),
            ],
        });
        p.pages[0].root.children.push(button);
        setting::supabase::ENABLED.set(&mut p, true);
        setting::supabase::URL.set(&mut p, "http://127.0.0.1:9999");
        setting::supabase::ANON_KEY.set(&mut p, "public-fixture-key");
        crate::setting::integration::supabase::backend::apply_schema(
            &mut p,
            &serde_json::json!({"definitions":{"profiles":{"properties":{"id":{"type":"string"}}}}}),
        )
        .unwrap();
        std::fs::write(
            crate::repo::root().join("target/project-setup-supabase.json"),
            serde_json::to_string_pretty(&p).unwrap(),
        )
        .unwrap();
    }
}
