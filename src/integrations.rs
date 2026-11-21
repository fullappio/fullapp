//! INTEGRATIONS as FlutterFlow Studio 7.2.44 draws them (evidence/settings-parite-20261121/flutterflow/
//! 06-integrations): one file per page; this one sends each section to its page and gathers what they give the
//! project: their Issues, their packages, their files and what main.dart runs at launch.
use crate::app::FlowApp;
use crate::model::Project;
use egui::Ui;

/// The page of an INTEGRATIONS section, drawn; false for another section.
pub fn page(app: &mut FlowApp, ui: &mut Ui, name: &str) -> bool {
    match name {
        "Supabase" => crate::supabase_page::page(app, ui),
        "SQLite" => crate::sqlite_page::page(app, ui),
        "GitHub" => crate::github_page::page(app, ui),
        "Algolia" => crate::algolia_page::page(app, ui),
        "Google Analytics" => crate::analytics_page::page(app, ui),
        "Google Maps" => crate::maps_page::page(app, ui),
        "AdMob" => crate::admob_page::page(app, ui),
        "Mux Livestream" => crate::mux_page::page(app, ui),
        "OneSignal" => crate::onesignal_page::page(app, ui),
        _ => return false,
    }
    true
}

/// A Firebase project is connected (its config files given): what Analytics, Mux and OneSignal need.
pub fn firebase_configured(p: &Project) -> bool { crate::firebase_export::connected(p) }

/// The Issues these pages' settings give the project, as (severity, message).
pub fn issues(p: &Project) -> Vec<(u8, String)> {
    let mut v = vec![];
    v.extend(crate::supabase_page::issues(p));
    v.extend(crate::sqlite_page::issues(p));
    v.extend(crate::algolia_page::issues(p));
    v.extend(crate::analytics_page::issues(p));
    v.extend(crate::mux_page::issues(p));
    v.extend(crate::onesignal_page::issues(p));
    v
}

/// The packages the exported app needs for them (name, version, why).
pub fn packages(p: &Project) -> Vec<(&'static str, &'static str, &'static str)> {
    let mut v = vec![];
    if crate::sqlite_page::exported(p) {
        v.push(("sqflite", "2.3.3+1", "SQLite"));
        v.push(("path", "^1.9.0", "SQLite"));
    }
    if crate::analytics_page::exported(p) { v.push(("firebase_analytics", "^12.0.0", "Google Analytics")); }
    v
}

/// Their files in the exported app.
pub fn export_files(p: &Project) -> Vec<crate::codegen::CodeFile> {
    let mut v = vec![];
    v.extend(crate::sqlite_page::export_files(p));
    v.extend(crate::analytics_page::export_file(p));
    v
}

/// What main.dart runs before the app starts: (import, statement).
pub fn main_init(p: &Project) -> Vec<(String, String)> {
    let mut v = vec![];
    if crate::sqlite_page::exported(p) {
        v.push(("import 'backend/sqlite/sqlite_manager.dart';".to_string(), "await SQLiteManager.initialize();".to_string()));
    }
    v
}

// ------------------------------------------------------------------------------------------------ Gemini

/// FlutterFlow 7.2.44 has no Gemini page any more (00-colonne/verification-finale.json): the keys an older project
/// kept in its settings become Dev Environments values (the same in every environment), which the Gemini
/// action's code reads; the settings stay as they were.
pub const GEMINI_VALUES: [(&str, &str); 3] = [("gemini.api_key", "geminiApiKey"), ("gemini.android_key", "geminiAndroidApiKey"), ("gemini.ios_key", "geminiIosApiKey")];

pub fn upgrade(p: &mut Project) {
    // An older project's one list of SQLite queries, split into read and update queries.
    crate::provider_pages::migrate_sqlite(p);
    let n = crate::project_settings::environments(p).len().max(crate::schema::ENVIRONMENTS.len());
    for (key, name) in GEMINI_VALUES {
        let value = crate::settings::get(p, key, "").trim().to_string();
        if value.is_empty() || p.env_values.iter().any(|v| v.name == name) { continue; }
        p.env_values.push(crate::schema::EnvValue { name: name.into(), ty: crate::model::VarType::String, private: false, values: vec![value; n] });
    }
}

/// A Gemini key: its Dev Environments value in the current environment, else the older setting.
pub fn gemini_key(p: &Project, key: &str) -> String {
    let Some((_, name)) = GEMINI_VALUES.iter().find(|(k, _)| *k == key) else { return String::new() };
    if p.env_values.iter().any(|v| v.name == *name) {
        return crate::schema::env_text(p, &format!("{{{{env.{name}}}}}")).trim().to_string();
    }
    crate::settings::get(p, key, "").trim().to_string()
}

/// The Gemini action can run: a key, or an older project that had turned Gemini on.
pub fn gemini_on(p: &Project) -> bool {
    crate::settings::get(p, "gemini.enabled", "false") == "true" || GEMINI_VALUES.iter().any(|(k, _)| !gemini_key(p, k).is_empty())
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
    use crate::model::{Action, ActionFlow, Kind, Node, Trigger};

    /// The project the export check compiles (`fullapp --export <dir> --project target/integrations-sample.json`,
    /// then `flutter analyze`): every INTEGRATIONS setting set, with the widgets and an action that use them.
    pub fn integrations_sample() -> Project {
        let mut p = crate::firebase_export::tests::setup_sample();
        let db = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("golden/sqlite/online_actions.db").display().to_string();
        let reads = r#"[{"name":"Get Items","sql":"SELECT id, name, price, created FROM items WHERE price > ${minPrice} AND tags = ${tags}","variables":[["minPrice","Double","false","false"],["tags","String","true","true"]],"columns":[["id","Integer","false","false"],["name","String","false","true"],["price","Double","false","true"],["created","DateTime","false","true"],["flags","Boolean","true","true"],["meta","JSON","false","true"]]}]"#;
        let updates = r#"[{"name":"Rename Item","sql":"UPDATE items SET name = ${name}, seen = ${seen}, at = ${at} WHERE id = ${id}","variables":[["name","String","false","true"],["seen","Boolean","false","false"],["at","DateTime","false","true"],["id","Integer","false","false"]],"columns":[]}]"#;
        for (k, v) in [
            ("supabase.enabled", "true"), ("supabase.url", "https://abcd.supabase.co"), ("supabase.anon_key", "sb_publishable_abcd"),
            ("sqlite.enabled", "true"), ("sqlite.name", "shop data"), ("sqlite.database", db.as_str()), ("sqlite.read_queries", reads), ("sqlite.update_queries", updates),
            ("github.dart_fix", "false"),
            ("algolia.enabled", "true"), ("algolia.app_id", "APPID"), ("algolia.search_key", "search-key"), ("algolia.indexes", r#"[["products","products"]]"#),
            ("ga.enabled", "true"), ("ga.page_view", "true"), ("ga.action_start", "true"), ("ga.actions", "true"), ("ga.auth", "true"),
            ("maps.android", "android-key"), ("maps.ios", "ios-key"), ("maps.web", "web-key"),
            ("admob.enabled", "true"), ("admob.ios_app", "ca-app-pub-3940256099942544~1458002511"), ("admob.android_app", "ca-app-pub-3940256099942544~3347511713"),
            ("admob.test_ads", "false"), ("admob.consent_at_launch", "true"), ("admob.child_directed", "true"), ("admob.under_age", "true"), ("admob.content_rating", "PG"),
            ("mux.enabled", "true"), ("mux.token_id", "token-id"), ("mux.token_secret", "token-secret"),
            ("onesignal.enabled", "true"), ("onesignal.app_id", "app-id"), ("onesignal.api_key", "api-key"), ("onesignal.organization_key", "org-key"),
        ] {
            p.settings.insert(k.into(), v.into());
        }
        p.collections.push(crate::model::DataType { name: "products".into(), fields: vec![crate::model::Variable::new("name", crate::model::VarType::String, "")], folder: String::new() });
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
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/integrations-sample.json");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, crate::model::project_to_json(&p)).unwrap();
        let files = crate::codegen::all_files(&p);
        let get = |path: &str| files.iter().find(|f| f.path == path).map(|f| f.text.clone()).unwrap_or_else(|| panic!("{path}"));
        let main = get("lib/main.dart");
        assert!(main.contains("await SQLiteManager.initialize();"), "{main}");
        assert!(main.contains("FirebaseAnalyticsObserver(analytics: FirebaseAnalytics.instance)"), "{main}");
        assert!(main.contains("showConsentAtLaunch: true") && main.contains("maxAdContentRating: 'PG'"), "{main}");
        let pubspec = get("pubspec.yaml");
        for dep in ["sqflite:", "path:", "firebase_analytics:", "supabase_flutter:", "google_mobile_ads:"] { assert!(pubspec.contains(dep), "{dep}"); }
        assert!(pubspec.contains("- assets/database.db"));
        assert!(get("lib/backend/sqlite/queries/read.dart").contains("performGetItems"));
        assert!(get(crate::analytics_page::FILE).contains("void logFirebaseEvent"));
        let home = files.iter().find(|f| f.path.starts_with("lib/") && f.text.contains("logFirebaseEvent('SaveButton_ON_TAP')")).map(|f| f.text.clone());
        let home = home.unwrap();
        assert!(home.contains("logFirebaseEvent('SaveButton_navigate_to')"), "{home}");
        assert!(get("lib/backend/supabase/supabase.dart").contains("https://abcd.supabase.co"));
    }

    #[test]
    fn settings_are_kept_and_read_back() {
        let p = integrations_sample();
        let back = crate::model::project_from_json(&crate::model::project_to_json(&p)).unwrap();
        for k in ["sqlite.read_queries", "algolia.indexes", "admob.content_rating", "ga.auth", "mux.token_secret", "onesignal.organization_key", "github.dart_fix"] {
            assert_eq!(back.settings.get(k), p.settings.get(k), "{k}");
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
        let mut p = crate::model::project_from_template("Blank", "mytesta");
        assert!(!gemini_on(&p) && !gemini_errors(&p).is_empty());
        p.settings.insert("gemini.enabled".into(), "true".into());
        p.settings.insert("gemini.api_key".into(), "web-key".into());
        upgrade(&mut p);
        upgrade(&mut p);
        assert_eq!(p.env_values.iter().filter(|v| v.name == "geminiApiKey").count(), 1);
        assert_eq!(gemini_key(&p, "gemini.api_key"), "web-key");
        assert!(gemini_on(&p) && gemini_errors(&p).is_empty());
        // The value edited in Dev Environments is the one the app uses; the setting stays as it was.
        p.env_values.iter_mut().find(|v| v.name == "geminiApiKey").unwrap().values = vec!["new-key".into(); 2];
        assert_eq!(gemini_key(&p, "gemini.api_key"), "new-key");
        assert_eq!(crate::settings::get(&p, "gemini.api_key", ""), "web-key");
        assert!(!crate::settings::SECTIONS.iter().any(|s| s.name == "Gemini"));
    }
}
