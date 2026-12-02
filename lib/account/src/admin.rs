//! Les ressources serveur du studio dans Appwrite (clé serveur, jamais dans l'application) :
//! le bucket qui garde les sauvegardes de projets.

use crate::Config;
use serde_json::{json, Value};
use std::time::Duration;

/// Le bucket des sauvegardes de projets.
pub const PROJECTS_BUCKET: &str = "projects";
/// La variable qui porte la clé serveur (`--cloud-setup`).
pub const ADMIN_KEY_VAR: &str = "FULLAPP_APPWRITE_KEY";
/// La limite par fichier acceptée par l'offre Appwrite : 5 Mo.
pub const MAX_FILE: u64 = 5 * 1024 * 1024;
/// La seule permission du bucket : un compte connecté peut y créer un fichier.
const CREATE_PERMISSION: &str = "create(\"users\")";

/// Ce que `ensure_projects_bucket` a changé au bucket.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BucketState {
    Created,
    Updated,
    Unchanged,
}

fn http() -> reqwest::blocking::Client {
    reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(30))
        .connect_timeout(Duration::from_secs(10))
        .user_agent(format!("FullApp/{}", env!("CARGO_PKG_VERSION")))
        .build()
        .unwrap_or_else(|_| reqwest::blocking::Client::new())
}

fn call(config: &Config, key: &str, method: reqwest::Method, path: &str, body: Option<Value>) -> Result<(u16, String), String> {
    let mut request = http()
        .request(method, format!("{}{}", config.endpoint.trim_end_matches('/'), path))
        .header("X-Appwrite-Project", &config.project)
        .header("X-Appwrite-Key", key)
        .header("Content-Type", "application/json");
    if let Some(body) = &body {
        request = request.body(body.to_string());
    }
    let response = request.send().map_err(|error| format!("Appwrite injoignable : {error}"))?;
    let status = response.status().as_u16();
    let text = response.text().unwrap_or_default();
    Ok((status, text))
}

fn field_text(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_string)
}

fn flag(value: &Value, key: &str) -> Option<bool> {
    value.get(key).and_then(Value::as_bool)
}

fn listed(value: &Value, key: &str) -> Option<Vec<String>> {
    value.get(key)?.as_array()?.iter().map(|item| item.as_str().map(str::to_string)).collect()
}

fn permissions(value: &Value) -> Option<Vec<String>> {
    listed(value, "$permissions").or_else(|| listed(value, "permissions"))
}

fn safe_permissions(value: &Value) -> bool {
    permissions(value).is_some_and(|list| list.len() == 1 && list[0] == CREATE_PERMISSION)
}

fn safe_extensions(value: &Value) -> bool {
    listed(value, "allowedFileExtensions").is_some_and(|list| list.len() == 1 && list[0] == "json")
}

fn create_projects_bucket(config: &Config, key: &str) -> Result<BucketState, String> {
    let body = json!({
        "bucketId": PROJECTS_BUCKET,
        "name": "FullApp projects",
        "permissions": [CREATE_PERMISSION],
        "fileSecurity": true,
        "enabled": true,
        "maximumFileSize": MAX_FILE,
        "allowedFileExtensions": ["json"],
        "compression": "none",
        "encryption": false,
        "antivirus": false
    });
    let (status, body) = call(config, key, reqwest::Method::POST, "/storage/buckets", Some(body))?;
    if !(200..300).contains(&status) {
        return Err(format!("création du bucket : HTTP {status} {body}"));
    }
    Ok(BucketState::Created)
}

/// Crée le bucket `projects` s'il n'existe pas, ou corrige son ACL et ses limites.
///
/// L'ACL du bucket doit rester `create("users")` seule : avec `read("users")`, tout compte
/// pourrait lire les sauvegardes de tous les autres. La mise à jour est un remplacement complet
/// côté serveur : les réglages existants qui ne sont pas corrigés sont donc repris tels quels.
pub fn ensure_projects_bucket(config: &Config, key: &str) -> Result<BucketState, String> {
    let path = format!("/storage/buckets/{PROJECTS_BUCKET}");
    let (status, body) = call(config, key, reqwest::Method::GET, &path, None)?;
    match status {
        200 => {}
        404 => return create_projects_bucket(config, key),
        _ => return Err(format!("lecture du bucket : HTTP {status} {body}")),
    }
    let existing: Value = serde_json::from_str(&body).map_err(|error| format!("lecture du bucket : réponse illisible ({error})"))?;
    let unchanged = safe_permissions(&existing)
        && flag(&existing, "fileSecurity") == Some(true)
        && flag(&existing, "enabled") == Some(true)
        && existing.get("maximumFileSize").and_then(Value::as_u64) == Some(MAX_FILE)
        && safe_extensions(&existing);
    if unchanged {
        return Ok(BucketState::Unchanged);
    }
    let body = json!({
        "name": field_text(&existing, "name").unwrap_or_else(|| "FullApp projects".to_string()),
        "permissions": [CREATE_PERMISSION],
        "fileSecurity": true,
        "enabled": true,
        "maximumFileSize": MAX_FILE,
        "allowedFileExtensions": ["json"],
        "compression": field_text(&existing, "compression").unwrap_or_else(|| "none".to_string()),
        "encryption": flag(&existing, "encryption").unwrap_or(false),
        "antivirus": flag(&existing, "antivirus").unwrap_or(false),
        "transformations": flag(&existing, "transformations").unwrap_or(true),
        "stripMetadata": flag(&existing, "stripMetadata").unwrap_or(false),
        "description": field_text(&existing, "description").unwrap_or_default()
    });
    let (status, body) = call(config, key, reqwest::Method::PUT, &path, Some(body))?;
    if !(200..300).contains(&status) {
        return Err(format!("mise à jour du bucket : HTTP {status} {body}"));
    }
    Ok(BucketState::Updated)
}