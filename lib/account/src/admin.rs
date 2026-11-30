//! Les ressources serveur du studio dans Appwrite (clé serveur, jamais dans l'application) :
//! le bucket qui garde les sauvegardes de projets.

use crate::Config;
use serde_json::{json, Value};
use std::time::Duration;

/// Le bucket des sauvegardes de projets.
pub const PROJECTS_BUCKET: &str = "projects";
/// La variable qui porte la clé serveur (`--cloud-setup`).
pub const ADMIN_KEY_VAR: &str = "FULLAPP_APPWRITE_KEY";
/// La limite par fichier acceptee par l'offre Appwrite : 5 Mo.
const MAX_FILE: u64 = 5 * 1024 * 1024;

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

/// Crée le bucket `projects` s'il n'existe pas. Rend `true` quand il vient d'être créé.
pub fn ensure_projects_bucket(config: &Config, key: &str) -> Result<bool, String> {
    let (status, body) = call(config, key, reqwest::Method::GET, &format!("/storage/buckets/{PROJECTS_BUCKET}"), None)?;
    if status == 200 {
        return Ok(false);
    }
    if status != 404 {
        return Err(format!("lecture du bucket : HTTP {status} {body}"));
    }
    let body = json!({
        "bucketId": PROJECTS_BUCKET,
        "name": "FullApp projects",
        "permissions": ["create(\"users\")", "read(\"users\")", "update(\"users\")", "delete(\"users\")"],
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
    Ok(true)
}