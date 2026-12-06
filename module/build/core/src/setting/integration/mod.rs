use crate::core::model::Project;
use crate::core::project_setting::{gemini, Key};

pub fn firebase_configured(p: &Project) -> bool { crate::setting::project_setup::firebase::export::ready(p) }

pub fn issues(p: &Project) -> Vec<(u8, String)> {
    let mut v = vec![];
    v.extend(crate::setting::integration::supabase::page::issues(p));
    v.extend(crate::setting::integration::appwrite::issues(p));
    v.extend(crate::setting::integration::sqlite::issues(p));
    v.extend(crate::setting::integration::algolia::issues(p));
    v.extend(crate::setting::integration::analytics::issues(p));
    v.extend(crate::setting::integration::onesignal::issues(p));
    v
}

pub fn packages(p: &Project) -> Vec<(&'static str, &'static str, &'static str)> {
    let mut v = vec![];
    if crate::setting::integration::sqlite::exported(p) {
        v.push(("sqflite", "2.3.3+1", "SQLite"));
        v.push(("path", "^1.9.0", "SQLite"));
    }
    if crate::setting::integration::analytics::exported(p) { v.push(("firebase_analytics", "^12.0.0", "Google Analytics")); }
    v.extend(crate::setting::integration::appwrite::packages(p));
    v
}

pub fn export_files(p: &Project) -> Vec<crate::export::codegen::CodeFile> {
    let mut v = vec![];
    v.extend(crate::setting::integration::sqlite::export_files(p));
    v.extend(crate::setting::integration::analytics::export_file(p));
    v.extend(crate::setting::integration::appwrite::export_files(p));
    v.extend(crate::setting::integration::payment::fullrevenue::export_files(p));
    v
}

pub fn main_init(p: &Project) -> Vec<(String, String)> {
    let mut v = vec![];
    if crate::setting::integration::sqlite::exported(p) {
        v.push(("import 'backend/sqlite/sqlite_manager.dart';".to_string(), "await SQLiteManager.initialize();".to_string()));
    }
    v.extend(crate::setting::integration::appwrite::main_init(p));
    if let Some(init) = crate::setting::integration::payment::fullrevenue::main_init(p) {
        v.push(init);
    }
    v
}

pub static GEMINI_VALUES: [(Key, &str); 3] = [(gemini::API_KEY, "geminiApiKey"), (gemini::ANDROID_KEY, "geminiAndroidApiKey"), (gemini::IOS_KEY, "geminiIosApiKey")];

pub fn upgrade(p: &mut Project) {
    crate::setting::integration::sqlite::migrate_sqlite(p);
    let n = crate::setting::project_setup::environment::model::environments(p).len().max(crate::editor::data::schema::ENVIRONMENTS.len());
    for (key, name) in GEMINI_VALUES.iter().map(|(k, n)| (k, *n)) {
        let value = key.str(p).trim().to_string();
        if value.is_empty() || p.env_values.iter().any(|v| v.name == name) { continue; }
        p.env_values.push(crate::editor::data::schema::EnvValue { name: name.into(), ty: crate::core::model::VarType::String, private: false, values: vec![value; n] });
    }
}

pub fn gemini_key(p: &Project, key: &Key) -> String {
    let Some((_, name)) = GEMINI_VALUES.iter().find(|(k, _)| k.name() == key.name()) else { return String::new() };
    if p.env_values.iter().any(|v| v.name == *name) {
        return crate::editor::data::schema::env_text(p, &format!("{{{{env.{name}}}}}")).trim().to_string();
    }
    key.str(p).trim().to_string()
}

pub fn gemini_on(p: &Project) -> bool {
    gemini::ENABLED.on(p) || GEMINI_VALUES.iter().any(|(k, _)| !gemini_key(p, k).is_empty())
}

pub fn gemini_errors(p: &Project) -> Vec<&'static str> {
    if GEMINI_VALUES.iter().all(|(k, _)| gemini_key(p, k).is_empty()) {
        return vec!["Missing API Key for Gemini: add the Dev Environments value geminiApiKey."];
    }
    vec![]
}

pub mod admin;
pub mod admob;
pub mod algolia;
pub mod appwrite;
pub mod analytics;
pub mod deployment_hash;
pub mod onesignal;
pub mod payment;
pub mod sqlite;
pub mod supabase;
