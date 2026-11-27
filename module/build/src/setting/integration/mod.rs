//! INTEGRATIONS as FlutterFlow Studio 7.2.44 draws them (evidence/settings-parite-20261121/flutterflow/
//! 06-integrations): one file per page; this one sends each section to its page and gathers what they give the
//! project: their Issues, their packages, their files and what main.dart runs at launch.
pub use fullapp_build_core::setting::integration::*;
use crate::core::model::Project;
use crate::core::project_setting::{gemini, Key};

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::core::model::{Action, ActionFlow, Kind, Node, Trigger};

    /// The project the export check compiles (`fullapp --export <dir> --project target/integrations-sample.json`,
    /// then `flutter analyze`): every INTEGRATIONS setting set, with the widgets and an action that use them.
    pub fn integrations_sample() -> Project {
        let mut p = crate::setting::project_setup::firebase::export::tests::setup_sample();
        let db = crate::repo::root().join("golden/sqlite/online_actions.db").display().to_string();
        let reads = r#"[{"name":"Get Items","sql":"SELECT id, name, price, created FROM items WHERE price > ${minPrice} AND tags = ${tags}","variables":[["minPrice","Double","false","false"],["tags","String","true","true"]],"columns":[["id","Integer","false","false"],["name","String","false","true"],["price","Double","false","true"],["created","DateTime","false","true"],["flags","Boolean","true","true"],["meta","JSON","false","true"]]}]"#;
        let updates = r#"[{"name":"Rename Item","sql":"UPDATE items SET name = ${name}, seen = ${seen}, at = ${at} WHERE id = ${id}","variables":[["name","String","false","true"],["seen","Boolean","false","false"],["at","DateTime","false","true"],["id","Integer","false","false"]],"columns":[]}]"#;
        use crate::core::project_setting::{admob, algolia, ga, github, maps, mux, onesignal, sqlite, supabase};
        let settings: &[(&Key, &str)] = &[
            (&supabase::ENABLED, "true"), (&supabase::URL, "https://abcd.supabase.co"), (&supabase::ANON_KEY, "sb_publishable_abcd"),
            (&sqlite::ENABLED, "true"), (&sqlite::NAME, "shop data"), (&sqlite::DATABASE, db.as_str()), (&sqlite::READ_QUERIES, reads), (&sqlite::UPDATE_QUERIES, updates),
            (&github::DART_FIX, "false"),
            (&algolia::ENABLED, "true"), (&algolia::APP_ID, "APPID"), (&algolia::SEARCH_KEY, "search-key"), (&algolia::INDEXES, r#"[["products","products"]]"#),
            (&ga::ENABLED, "true"), (&ga::PAGE_VIEW, "true"), (&ga::ACTION_START, "true"), (&ga::ACTIONS, "true"), (&ga::AUTH, "true"),
            (&maps::ANDROID, "android-key"), (&maps::IOS, "ios-key"), (&maps::WEB, "web-key"),
            (&admob::ENABLED, "true"), (&admob::IOS_APP, "ca-app-pub-3940256099942544~1458002511"), (&admob::ANDROID_APP, "ca-app-pub-3940256099942544~3347511713"),
            (&admob::TEST_ADS, "false"), (&admob::CONSENT_AT_LAUNCH, "true"), (&admob::CHILD_DIRECTED, "true"), (&admob::UNDER_AGE, "true"), (&admob::CONTENT_RATING, "PG"),
            (&mux::ENABLED, "true"), (&mux::TOKEN_ID, "token-id"), (&mux::TOKEN_SECRET, "token-secret"),
            (&onesignal::ENABLED, "true"), (&onesignal::APP_ID, "app-id"), (&onesignal::API_KEY, "api-key"), (&onesignal::ORGANIZATION_KEY, "org-key"),
        ];
        for (k, v) in settings {
            k.set(&mut p, *v);
        }
        p.collections.push(crate::core::model::DataType { name: "products".into(), fields: vec![crate::core::model::Variable::new("name", crate::core::model::VarType::String, "")], folder: String::new() });
        let home = p.pages[0].id;
        let mut button = Node::new(Kind::Button);
        button.name = "SaveButton".into();
        button.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::NavigateTo { page: home }] });
        p.pages[0].root.children.push(button);
        p.pages[0].root.children.push(Node::new(Kind::AdBanner));
        p.pages[0].root.children.push(Node::new(Kind::GoogleMap));
        p
    }

    #[test]
    fn the_export_sample_is_written() {
        let p = integrations_sample();
        let path = crate::repo::root().join("target/integrations-sample.json");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, crate::core::model::project_to_json(&p)).unwrap();
        let files = crate::export::codegen::all_files(&p);
        let get = |path: &str| files.iter().find(|f| f.path == path).map(|f| f.text.clone()).unwrap_or_else(|| panic!("{path}"));
        let main = get("lib/main.dart");
        assert!(main.contains("await SQLiteManager.initialize();"), "{main}");
        assert!(main.contains("FirebaseAnalyticsObserver(analytics: FirebaseAnalytics.instance)"), "{main}");
        assert!(main.contains("showConsentAtLaunch: true") && main.contains("maxAdContentRating: 'PG'"), "{main}");
        let pubspec = get("pubspec.yaml");
        for dep in ["sqflite:", "path:", "firebase_analytics:", "supabase_flutter:", "google_mobile_ads:"] { assert!(pubspec.contains(dep), "{dep}"); }
        assert!(pubspec.contains("- assets/database.db"));
        assert!(get("lib/backend/sqlite/queries/read.dart").contains("performGetItems"));
        assert!(get(crate::setting::integration::analytics::FILE).contains("void logFirebaseEvent"));
        let home = files.iter().find(|f| f.path.starts_with("lib/") && f.text.contains("logFirebaseEvent('SaveButton_ON_TAP')")).map(|f| f.text.clone());
        let home = home.unwrap();
        assert!(home.contains("logFirebaseEvent('SaveButton_navigate_to')"), "{home}");
        assert!(get("lib/backend/supabase/supabase.dart").contains("https://abcd.supabase.co"));
    }

    #[test]
    fn settings_are_kept_and_read_back() {
        let p = integrations_sample();
        let back = crate::core::model::project_from_json(&crate::core::model::project_to_json(&p)).unwrap();
        use crate::core::project_setting::{admob, algolia, ga, github, mux, onesignal, sqlite};
        let keys: [&Key; 7] = [&sqlite::READ_QUERIES, &algolia::INDEXES, &admob::CONTENT_RATING, &ga::AUTH, &mux::TOKEN_SECRET, &onesignal::ORGANIZATION_KEY, &github::DART_FIX];
        for k in keys {
            assert_eq!(k.raw(&back), k.raw(&p), "{}", k.name());
        }
    }

    #[test]
    fn the_issues_of_a_full_project_are_the_deployments_only() {
        let p = integrations_sample();
        let all: Vec<String> = issues(&p).into_iter().map(|(_, m)| m).collect();
        // Firebase is connected; what is left: OneSignal's Firebase Authentication, the functions not deployed.
        assert_eq!(all, ["Mux Broadcast Config: Firebase functions not deployed for Mux Broadcast.", "Auth Setup: OneSignal requires Firebase Authentication", "One Signal Config: Firebase functions not deployed for OneSignal."]);
    }

    #[test]
    fn gemini_keys_become_dev_environment_values() {
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        assert!(!gemini_on(&p) && !gemini_errors(&p).is_empty());
        gemini::ENABLED.set(&mut p, true);
        gemini::API_KEY.set(&mut p, "web-key");
        upgrade(&mut p);
        upgrade(&mut p);
        assert_eq!(p.env_values.iter().filter(|v| v.name == "geminiApiKey").count(), 1);
        assert_eq!(gemini_key(&p, &gemini::API_KEY), "web-key");
        assert!(gemini_on(&p) && gemini_errors(&p).is_empty());
        // The value edited in Dev Environments is the one the app uses; the setting stays as it was.
        p.env_values.iter_mut().find(|v| v.name == "geminiApiKey").unwrap().values = vec!["new-key".into(); 2];
        assert_eq!(gemini_key(&p, &gemini::API_KEY), "new-key");
        assert_eq!(gemini::API_KEY.or(&p, ""), "web-key");
        assert!(!crate::setting::SECTIONS.iter().any(|s| s.name == "Gemini"));
    }
}

pub mod admob;
pub mod algolia;
pub mod analytics;
pub mod github;
pub mod maps;
pub mod mux;
pub mod onesignal;
pub mod payment;
pub mod service_request;
pub mod sqlite;
pub mod supabase;
