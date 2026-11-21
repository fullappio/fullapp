//! What is left of the older integration pages (the pages are drawn by crate::integrations, crate::payments_page):
//! the recovered deployment hash of the Cloud Functions' credentials and the SQLite queries' format and migration.
use crate::{app::*, model::*, settings::{get, rows}};
use egui::Ui;
use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};

/// Dart String.trim includes BOM and excludes Unicode NEXT LINE (U+0085).
fn dart_trim(value: &str) -> &str {
    value.trim_matches(|c: char| (c.is_whitespace() && c != '\u{0085}') || c == '\u{feff}')
}

/// The sections the audit opens (their pages are crate::payments_page's).
pub(crate) const NAMES: [&str; 2] = ["Braintree", "Razorpay"];

/// The title, description and docs of an older generic page: none is left.
pub(crate) fn metadata(_name: &str) -> Option<(&'static str, &'static str, &'static str)> { None }

pub(crate) fn content(_app: &mut FlowApp, _ui: &mut Ui, _name: &str) {}

/// Original credential order and SHA-1 chain at 0x25778a4 / 0x263be2c /
/// 0x2634304 / 0x2635c0c -> 0x24bb3c -> 0xd6d34.
pub(crate) fn deployment_hash(p: &Project, prefix: &str) -> String {
    let keys: &[&str] = match prefix {
        "braintree" => &[
            "braintree.sandbox.merchant",
            "braintree.sandbox.public_key",
            "braintree.sandbox.private_key",
            "braintree.production.merchant",
            "braintree.production.public_key",
            "braintree.production.private_key",
        ],
        "razorpay" => &[
            "razorpay.test.key", "razorpay.test.secret",
            "razorpay.production.key", "razorpay.production.secret",
        ],
        "mux" => &["mux.token_id", "mux.token_secret"],
        "onesignal" => &["onesignal.app_id", "onesignal.api_key", "onesignal.organization_key"],
        _ => unreachable!("unsupported deployment provider"),
    };
    let mut input = String::new();
    for key in keys {
        input.push_str(dart_trim(&get(p, key, "")));
    }
    if prefix == "onesignal" {
        // Original fourth input is the ordered list's full Dart string, including [].
        let tags: Vec<String> = serde_json::from_str(&get(p, "onesignal.tags", "[]")).unwrap_or_default();
        input.push_str(dart_trim(&format!("[{}]", tags.join(", "))));
    }
    format!("{:x}", Sha1::digest(input.as_bytes()))
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub(crate) struct SqlQuery {
    pub name: String,
    pub sql: String,
    pub variables: Vec<Vec<String>>,
    pub columns: Vec<Vec<String>>,
}

/// The queries of an older project (`sqlite.queries`, one list) split into read and update queries, once.
pub(crate) fn migrate_sqlite(p: &mut Project) {
    if get(p, "sqlite.queries_migrated", "false") == "true" { return; }
    let old = rows(p, "sqlite.queries");
    // Nothing to split: the project stays as it is (opening it must not change it).
    if old.is_empty() { return; }
    for (key, read) in [("sqlite.read_queries", true), ("sqlite.update_queries", false)] {
        let mut entries: Vec<SqlQuery> = serde_json::from_str(&get(p, key, "[]")).unwrap_or_default();
        for row in &old {
            let sql = row.get(1).cloned().unwrap_or_default();
            let first = sql.split_whitespace().next().unwrap_or("").to_ascii_uppercase();
            let is_read = matches!(first.as_str(), "SELECT" | "WITH" | "PRAGMA" | "EXPLAIN");
            let name = row.first().cloned().unwrap_or_default();
            if is_read == read && !entries.iter().any(|q| q.name == name && q.sql == sql) {
                entries.push(SqlQuery { name, sql, ..Default::default() });
            }
        }
        if !entries.is_empty() { p.settings.insert(key.into(), serde_json::to_string(&entries).unwrap()); }
    }
    // Keep the historical list intact as well as the migrated, editable queries.
    p.settings.insert("sqlite.queries_migrated".into(), "true".into());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::set_rows;

    #[test]
    fn sqlite_legacy_queries_remain_available_after_upgrade() {
        let mut p = Project::blank("SQLite");
        set_rows(&mut p, "sqlite.queries", &[vec!["GetNotes".into(), "SELECT * FROM Notes".into()], vec!["AddNote".into(), "INSERT INTO Notes VALUES (1)".into()]]);
        migrate_sqlite(&mut p); migrate_sqlite(&mut p);
        let n = |k: &str| serde_json::from_str::<Vec<SqlQuery>>(&get(&p, k, "[]")).unwrap().len();
        assert_eq!(n("sqlite.read_queries"), 1);
        assert_eq!(n("sqlite.update_queries"), 1);
        assert_eq!(rows(&p, "sqlite.queries").len(), 2);
    }

    #[test]
    fn recovered_deployment_hashes_use_trimmed_ordered_credentials() {
        let mut p = Project::blank("Hash");
        for (key, value) in [("braintree.sandbox.merchant", " a "), ("braintree.sandbox.public_key", "b"), ("braintree.sandbox.private_key", "c"), ("braintree.production.merchant", "d"), ("braintree.production.public_key", "e"), ("braintree.production.private_key", " f ")] {
            p.settings.insert(key.into(), value.into());
        }
        let hash = deployment_hash(&p, "braintree");
        assert_eq!(hash, "1f8ac10f23c5b5bc1167bda84b833e5c057a77d2");
        p.settings.insert("braintree.sandbox.tokenization".into(), "ignored-by-original-hash".into());
        p.settings.insert("braintree.sandbox".into(), "false".into());
        assert_eq!(deployment_hash(&p, "braintree"), hash);
        p.settings.insert("braintree.production.private_key".into(), "changed".into());
        assert_ne!(deployment_hash(&p, "braintree"), hash);
        for (prefix, fields) in [("razorpay", vec!["test.key", "test.secret", "production.key", "production.secret"]), ("mux", vec!["token_id", "token_secret"]), ("onesignal", vec!["app_id", "api_key", "organization_key"])] {
            let input: String = fields.iter().enumerate().map(|(i, field)| {
                let value = char::from(b'a' + i as u8).to_string();
                p.settings.insert(format!("{prefix}.{field}"), format!(" {value} "));
                value
            }).collect();
            let expected_input = if prefix == "onesignal" { format!("{input}[]") } else { input };
            assert_eq!(deployment_hash(&p, prefix), format!("{:x}", Sha1::digest(expected_input.as_bytes())));
        }
        p.settings.insert("onesignal.tags".into(), "[\"first\",\"second\"]".into());
        assert_eq!(deployment_hash(&p, "onesignal"), format!("{:x}", Sha1::digest(b"abc[first, second]")));
        assert_eq!(dart_trim("\u{feff} key \u{feff}"), "key");
        assert_eq!(dart_trim("\u{0085}key\u{0085}"), "\u{0085}key\u{0085}");
    }
}
