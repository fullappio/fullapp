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

pub mod admob;
pub mod algolia;
pub mod analytics;
pub mod deployment_hash;
pub mod mux;
pub mod onesignal;
pub mod payment;
pub mod sqlite;
pub mod supabase;
