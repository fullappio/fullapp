//! INTEGRATIONS as FlutterFlow Studio 7.2.44 draws them (evidence/settings-parite-20261121/flutterflow/
//! 06-integrations): one file per page; this one sends each section to its page and gathers what they give the
//! project: their Issues, their packages, their files and what main.dart runs at launch.
use crate::core::model::Project;
use crate::core::project_setting::{gemini, Key};

/// A Firebase project is connected (its config files given): what Analytics, Mux and OneSignal need.
pub fn firebase_configured(p: &Project) -> bool { crate::setting::project_setup::firebase::export::connected(p) }

/// The Issues these pages' settings give the project, as (severity, message).
pub fn issues(p: &Project) -> Vec<(u8, String)> {
    let mut v = vec![];
    v.extend(crate::setting::integration::supabase::page::issues(p));
    v.extend(crate::setting::integration::sqlite::issues(p));
    v.extend(crate::setting::integration::algolia::issues(p));
    v.extend(crate::setting::integration::analytics::issues(p));
    v.extend(crate::setting::integration::mux::issues(p));
    v.extend(crate::setting::integration::onesignal::issues(p));
    v
}

/// The packages the exported app needs for them (name, version, why).
pub fn packages(p: &Project) -> Vec<(&'static str, &'static str, &'static str)> {
    let mut v = vec![];
    if crate::setting::integration::sqlite::exported(p) {
        v.push(("sqflite", "2.3.3+1", "SQLite"));
        v.push(("path", "^1.9.0", "SQLite"));
    }
    if crate::setting::integration::analytics::exported(p) { v.push(("firebase_analytics", "^12.0.0", "Google Analytics")); }
    v
}

/// Their files in the exported app.
pub fn export_files(p: &Project) -> Vec<crate::export::codegen::CodeFile> {
    let mut v = vec![];
    v.extend(crate::setting::integration::sqlite::export_files(p));
    v.extend(crate::setting::integration::analytics::export_file(p));
    v
}

/// What main.dart runs before the app starts: (import, statement).
pub fn main_init(p: &Project) -> Vec<(String, String)> {
    let mut v = vec![];
    if crate::setting::integration::sqlite::exported(p) {
        v.push(("import 'backend/sqlite/sqlite_manager.dart';".to_string(), "await SQLiteManager.initialize();".to_string()));
    }
    v
}

// ------------------------------------------------------------------------------------------------ Gemini

/// FlutterFlow 7.2.44 has no Gemini page any more (00-colonne/verification-finale.json): the keys an older project
/// kept in its settings become Dev Environments values (the same in every environment), which the Gemini
/// action's code reads; the settings stay as they were.
pub static GEMINI_VALUES: [(Key, &str); 3] = [(gemini::API_KEY, "geminiApiKey"), (gemini::ANDROID_KEY, "geminiAndroidApiKey"), (gemini::IOS_KEY, "geminiIosApiKey")];

pub fn upgrade(p: &mut Project) {
    // An older project's one list of SQLite queries, split into read and update queries.
    crate::setting::integration::sqlite::migrate_sqlite(p);
    let n = crate::setting::project_setup::environment::model::environments(p).len().max(crate::editor::data::schema::ENVIRONMENTS.len());
    for (key, name) in GEMINI_VALUES.iter().map(|(k, n)| (k, *n)) {
        let value = key.str(p).trim().to_string();
        if value.is_empty() || p.env_values.iter().any(|v| v.name == name) { continue; }
        p.env_values.push(crate::editor::data::schema::EnvValue { name: name.into(), ty: crate::core::model::VarType::String, private: false, values: vec![value; n] });
    }
}

/// A Gemini key: its Dev Environments value in the current environment, else the older setting.
pub fn gemini_key(p: &Project, key: &Key) -> String {
    let Some((_, name)) = GEMINI_VALUES.iter().find(|(k, _)| k.name() == key.name()) else { return String::new() };
    if p.env_values.iter().any(|v| v.name == *name) {
        return crate::editor::data::schema::env_text(p, &format!("{{{{env.{name}}}}}")).trim().to_string();
    }
    key.str(p).trim().to_string()
}

/// The Gemini action can run: a key, or an older project that had turned Gemini on.
pub fn gemini_on(p: &Project) -> bool {
    gemini::ENABLED.on(p) || GEMINI_VALUES.iter().any(|(k, _)| !gemini_key(p, k).is_empty())
}

/// What the Gemini action says when it can't run.
pub fn gemini_errors(p: &Project) -> Vec<&'static str> {
    if GEMINI_VALUES.iter().all(|(k, _)| gemini_key(p, k).is_empty()) {
        return vec!["Missing API Key for Gemini: add the Dev Environments value geminiApiKey."];
    }
    vec![]
}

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
pub mod deployment_hash;
pub mod github;
pub mod maps;
pub mod mux;
pub mod onesignal;
pub mod payment;
pub mod service_request;
pub mod sqlite;
pub mod supabase;
