//! Connexion Google et configuration automatique d'un projet Firebase.
//!
//! Le client OAuth est un client « application de bureau » : la redirection se
//! fait sur `http://127.0.0.1:<port>` (PKCE, aucun secret dans l'URL). Sans
//! client OAuth configuré, le panneau le dit et propose le compte de service
//! déjà enregistré dans Réglages › Backend › Accès admin.

use crate::core::model::{bundle_id, Project};
use crate::core::project_setting::firebase;
use base64::Engine;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::export;

pub const CLIENT_ID_ENV: &str = "FULLAPP_GOOGLE_CLIENT_ID";
pub const CLIENT_SECRET_ENV: &str = "FULLAPP_GOOGLE_CLIENT_SECRET";
pub const API_ENV: &str = "FULLAPP_FIREBASE_API";
pub const SCOPE: &str = "https://www.googleapis.com/auth/cloud-platform";
pub const MISSING_CLIENT: &str = "La connexion Google demande un client OAuth de type « application de bureau » : définissez FULLAPP_GOOGLE_CLIENT_ID et FULLAPP_GOOGLE_CLIENT_SECRET, ou enregistrez un compte de service Firebase dans Accès admin.";
const AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";

/// Un travail lancé hors du fil de l'interface ; son résultat est lu une fois.
pub struct Job<T> {
    slot: Arc<Mutex<Option<Result<T, String>>>>,
}

impl<T> Clone for Job<T> {
    fn clone(&self) -> Self { Self { slot: self.slot.clone() } }
}

impl<T: Send + 'static> Job<T> {
    pub fn spawn(work: impl FnOnce() -> Result<T, String> + Send + 'static) -> Job<T> {
        let slot: Arc<Mutex<Option<Result<T, String>>>> = Arc::default();
        let done = slot.clone();
        std::thread::spawn(move || {
            let result = work();
            *done.lock().unwrap() = Some(result);
        });
        Job { slot }
    }

    pub fn poll(&self) -> Option<Result<T, String>> { self.slot.lock().unwrap().take() }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FirebaseProject {
    pub id: String,
    pub name: String,
}

#[derive(Clone)]
pub struct Session {
    token: String,
}

impl Session {
    pub fn from_token(token: impl Into<String>) -> Session { Session { token: token.into() } }

    pub fn from_service_account(text: &str) -> Result<Session, String> {
        let account = crate::setting::integration::admin::ServiceAccount::parse(text)?;
        Ok(Session { token: account.token()? })
    }

    pub fn projects(&self) -> Result<Vec<FirebaseProject>, String> { self.projects_at(&api_base()) }

    pub fn projects_at(&self, base: &str) -> Result<Vec<FirebaseProject>, String> {
        let base = base.trim_end_matches('/');
        let mut out = vec![];
        let mut page: Option<String> = None;
        for _ in 0..20 {
            let mut url = format!("{base}/v1beta1/projects?pageSize=100");
            if let Some(token) = &page { url.push_str(&format!("&pageToken={}", encode(token))); }
            let value = get_json(&url, &self.token)?;
            let rows = value.get("results").or_else(|| value.get("projects")).and_then(Value::as_array).cloned().unwrap_or_default();
            out.extend(rows.iter().filter_map(|row| {
                let id = row.get("projectId").and_then(Value::as_str).unwrap_or("").trim();
                if id.is_empty() { return None; }
                let name = row.get("displayName").and_then(Value::as_str).filter(|n| !n.trim().is_empty()).unwrap_or(id);
                Some(FirebaseProject { id: id.to_string(), name: name.to_string() })
            }));
            page = value.get("nextPageToken").and_then(Value::as_str).filter(|p| !p.is_empty()).map(str::to_string);
            if page.is_none() { break; }
        }
        out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then(a.id.cmp(&b.id)));
        Ok(out)
    }

    /// Lit la configuration des apps Android, iOS et Web du projet Firebase.
    /// Les apps absentes sont créées pour le paquet du projet.
    pub fn fetch(&self, project: &Project, project_id: &str) -> Result<Fetched, String> { self.fetch_at(&api_base(), project, project_id) }

    pub fn fetch_at(&self, base: &str, project: &Project, project_id: &str) -> Result<Fetched, String> {
        let base = base.trim_end_matches('/').to_string();
        let project_id = project_id.trim();
        if project_id.is_empty() { return Err("Le projet Firebase n'est pas choisi.".into()); }
        let mut missing = vec![];

        let android = match self.app(&base, project_id, "androidApps", "packageName", &project.package_name)? {
            Some(app) => Some(read_config(&base, &self.token, &app, "android", &project.package_name)?),
            None => {
                if let Err(e) = create_app(&base, &self.token, project_id, "androidApps", &format!("packageName={}", encode(&project.package_name)), serde_json::json!({
                    "packageName": project.package_name,
                    "displayName": project.name,
                })) {
                    missing.push(format!("Android ({e})"));
                    None
                } else {
                    match self.wait_app(&base, project_id, "androidApps", "packageName", &project.package_name)? {
                        Some(app) => Some(read_config(&base, &self.token, &app, "android", &project.package_name)?),
                        None => { missing.push("Android (app créée mais introuvable)".into()); None }
                    }
                }
            }
        };

        let ios_bundle = bundle_id(project);
        let ios = match self.app(&base, project_id, "iosApps", "bundleId", &ios_bundle)? {
            Some(app) => Some(read_config(&base, &self.token, &app, "ios", &ios_bundle)?),
            None => {
                if let Err(e) = create_app(&base, &self.token, project_id, "iosApps", &format!("bundleId={}", encode(&ios_bundle)), serde_json::json!({
                    "bundleId": ios_bundle,
                    "displayName": project.name,
                })) {
                    missing.push(format!("iOS ({e})"));
                    None
                } else {
                    match self.wait_app(&base, project_id, "iosApps", "bundleId", &ios_bundle)? {
                        Some(app) => Some(read_config(&base, &self.token, &app, "ios", &ios_bundle)?),
                        None => { missing.push("iOS (app créée mais introuvable)".into()); None }
                    }
                }
            }
        };

        let web = match self.app(&base, project_id, "webApps", "displayName", &project.name)? {
            Some(app) => Some(read_config(&base, &self.token, &app, "web", "")?.1),
            None => {
                if let Err(e) = create_app(&base, &self.token, project_id, "webApps", "", serde_json::json!({ "displayName": project.name })) {
                    missing.push(format!("Web ({e})"));
                    None
                } else {
                    match self.wait_app(&base, project_id, "webApps", "displayName", &project.name)? {
                        Some(app) => Some(read_config(&base, &self.token, &app, "web", "")?.1),
                        None => { missing.push("Web (app créée mais introuvable)".into()); None }
                    }
                }
            }
        };

        let storage = android.as_ref().and_then(|(_, f)| f.get("storageBucket").cloned())
            .or_else(|| ios.as_ref().and_then(|(_, f)| f.get("storageBucket").cloned()))
            .unwrap_or_else(|| format!("{project_id}.appspot.com"));
        Ok(Fetched { project_id: project_id.to_string(), storage_bucket: storage, android, ios, web, missing })
    }

    fn wait_app(&self, base: &str, project: &str, platform: &str, field: &str, value: &str) -> Result<Option<Value>, String> {
        for _ in 0..20 {
            if let Some(app) = self.app(base, project, platform, field, value)? { return Ok(Some(app)); }
            std::thread::sleep(Duration::from_millis(250));
        }
        Ok(None)
    }

    fn app(&self, base: &str, project: &str, platform: &str, field: &str, value: &str) -> Result<Option<Value>, String> {
        if platform == "webApps" {
            let answer = get_json(&format!("{base}/v1beta1/projects/{project}/webApps"), &self.token)?;
            return Ok(answer.get("apps").and_then(Value::as_array).and_then(|apps| apps.first()).cloned());
        }
        let answer = get_json(&format!("{base}/v1beta1/projects/{project}/{platform}"), &self.token)?;
        Ok(answer.get("apps").and_then(Value::as_array).and_then(|apps| {
            apps.iter().find(|app| app.get(field).and_then(Value::as_str) == Some(value)).cloned()
        }))
    }
}

#[derive(Clone, Debug, Default)]
pub struct Fetched {
    pub project_id: String,
    pub storage_bucket: String,
    pub android: Option<(String, BTreeMap<String, String>)>,
    pub ios: Option<(String, BTreeMap<String, String>)>,
    pub web: Option<BTreeMap<String, String>>,
    pub missing: Vec<String>,
}

impl Fetched {
    pub fn platforms(&self) -> Vec<&'static str> {
        let mut out = vec![];
        if self.android.is_some() { out.push("Android"); }
        if self.ios.is_some() { out.push("iOS"); }
        if self.web.is_some() { out.push("Web"); }
        out
    }
}

/// Écrit la configuration lue dans le projet : ID, fichiers et options des
/// trois plateformes. Firebase est activé au passage.
pub fn apply(project: &mut Project, fetched: &Fetched) {
    if !fetched.project_id.is_empty() { firebase::PROJECT_ID.set(project, fetched.project_id.clone()); }
    if !fetched.storage_bucket.is_empty() { firebase::STORAGE_BUCKET.set(project, fetched.storage_bucket.clone()); }
    if let Some((raw, fields)) = &fetched.android {
        firebase::ANDROID_JSON.set(project, raw.clone());
        export::set_options(project, "android", fields.clone());
    }
    if let Some((raw, fields)) = &fetched.ios {
        firebase::IOS_PLIST.set(project, raw.clone());
        export::set_options(project, "ios", fields.clone());
    }
    if let Some(fields) = &fetched.web { export::set_options(project, "web", fields.clone()); }
    firebase::ENABLED.set(project, true);
}

pub fn client_configured() -> bool {
    [CLIENT_ID_ENV, CLIENT_SECRET_ENV].iter().all(|key| std::env::var(key).is_ok_and(|value| !value.trim().is_empty()))
}

/// Prépare la connexion OAuth (PKCE) et lance l'attente du retour du
/// navigateur sur 127.0.0.1. Rend l'URL à ouvrir et le travail qui donnera la
/// session.
pub fn start_oauth() -> Result<(Job<Session>, String), String> {
    let client_id = std::env::var(CLIENT_ID_ENV).map_err(|_| MISSING_CLIENT.to_string())?;
    if client_id.trim().is_empty() { return Err(MISSING_CLIENT.into()); }
    let client_secret = std::env::var(CLIENT_SECRET_ENV).ok().filter(|s| !s.trim().is_empty());
    let listener = TcpListener::bind(("127.0.0.1", 0)).map_err(|e| format!("Le retour de Google ne peut pas écouter : {e}"))?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let redirect = format!("http://127.0.0.1:{port}");
    let verifier = random_token();
    let challenge = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let state = random_token();
    let url = auth_url(&client_id, &redirect, &state, &challenge);
    let job = Job::spawn(move || {
        let code = wait_for_code(&listener, &state)?;
        let token = exchange(&client_id, client_secret.as_deref(), &redirect, &code, &verifier)?;
        Ok(Session { token })
    });
    Ok((job, url))
}

pub fn auth_url(client_id: &str, redirect: &str, state: &str, challenge: &str) -> String {
    format!("{AUTH_URL}?client_id={}&redirect_uri={}&response_type=code&scope={}&state={}&code_challenge={}&code_challenge_method=S256&access_type=online&prompt=select_account",
        encode(client_id), encode(redirect), encode(SCOPE), encode(state), encode(challenge))
}

fn wait_for_code(listener: &TcpListener, expected_state: &str) -> Result<String, String> {
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let deadline = Instant::now() + Duration::from_secs(300);
    loop {
        match listener.accept() {
            Ok((mut stream, _)) => {
                let request = read_request(&mut stream);
                let first = request.lines().next().unwrap_or("");
                let query = first.split_whitespace().nth(1).and_then(|path| path.split_once('?').map(|(_, q)| q)).unwrap_or("");
                let params: BTreeMap<String, String> = query.split('&').filter_map(|pair| pair.split_once('=')).map(|(k, v)| (k.to_string(), decode(v))).collect();
                if params.is_empty() {
                    let _ = write!(stream, "HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n");
                    continue;
                }
                let ok = params.get("state").map(String::as_str) == Some(expected_state) && params.contains_key("code");
                let message = if ok { "Connexion Google terminée. Vous pouvez fermer cette fenêtre." } else { "La connexion Google a échoué : revenez dans FullApp." };
                let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nConnection: close\r\n\r\n<!doctype html><meta charset=utf-8><title>FullApp</title><p>{message}</p>");
                if let Some(error) = params.get("error") { return Err(format!("Google a refusé la connexion : {error}")); }
                if params.get("state").map(String::as_str) != Some(expected_state) { return Err("Le retour de Google ne correspond pas à la demande.".into()); }
                return params.get("code").cloned().filter(|c| !c.is_empty()).ok_or_else(|| "Google n'a pas renvoyé de code d'autorisation.".into());
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                if Instant::now() >= deadline { return Err("La connexion Google a expiré.".into()); }
                std::thread::sleep(Duration::from_millis(120));
            }
            Err(e) => return Err(format!("Le retour de Google a échoué : {e}")),
        }
    }
}

fn read_request(stream: &mut TcpStream) -> String {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let mut buffer = [0u8; 8192];
    let mut text = String::new();
    loop {
        match stream.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => {
                text.push_str(&String::from_utf8_lossy(&buffer[..n]));
                if text.contains("\r\n\r\n") || text.len() >= buffer.len() { break; }
            }
            Err(_) => break,
        }
    }
    text
}

fn exchange(client_id: &str, client_secret: Option<&str>, redirect: &str, code: &str, verifier: &str) -> Result<String, String> {
    let mut body = format!("code={}&client_id={}&redirect_uri={}&grant_type=authorization_code&code_verifier={}",
        encode(code), encode(client_id), encode(redirect), encode(verifier));
    if let Some(secret) = client_secret { body.push_str(&format!("&client_secret={}", encode(secret))); }
    let client = fullapp_platform::http::client().map_err(|e| e.to_string())?;
    let response = client.post(TOKEN_URL).header("Content-Type", "application/x-www-form-urlencoded").body(body)
        .timeout(Duration::from_secs(30)).send().map_err(|e| format!("Google est injoignable : {e}"))?;
    let status = response.status().as_u16();
    let text = response.text().unwrap_or_default();
    if status >= 400 { return Err(failure(status, &text)); }
    let value: Value = serde_json::from_str(&text).map_err(|e| format!("Réponse de Google illisible : {e}"))?;
    value.get("access_token").and_then(Value::as_str).filter(|t| !t.is_empty()).map(str::to_string)
        .ok_or_else(|| "Google n'a pas donné de jeton d'accès.".into())
}

fn api_base() -> String {
    std::env::var(API_ENV).unwrap_or_else(|_| "https://firebase.googleapis.com".into()).trim_end_matches('/').to_string()
}

fn get_json(url: &str, token: &str) -> Result<Value, String> {
    let client = fullapp_platform::http::client().map_err(|e| e.to_string())?;
    let response = client.get(url).bearer_auth(token).timeout(Duration::from_secs(30)).send().map_err(|e| format!("Firebase est injoignable : {e}"))?;
    let status = response.status().as_u16();
    let text = response.text().unwrap_or_default();
    if status >= 400 { return Err(failure(status, &text)); }
    if text.trim().is_empty() { return Ok(Value::Null); }
    serde_json::from_str(&text).map_err(|e| format!("Réponse de Firebase illisible : {e}"))
}

fn post_json(url: &str, token: &str, body: Value) -> Result<Value, String> {
    let client = fullapp_platform::http::client().map_err(|e| e.to_string())?;
    let response = client.post(url).bearer_auth(token).json(&body).timeout(Duration::from_secs(30)).send().map_err(|e| format!("Firebase est injoignable : {e}"))?;
    let status = response.status().as_u16();
    let text = response.text().unwrap_or_default();
    if status >= 400 { return Err(failure(status, &text)); }
    if text.trim().is_empty() { return Ok(Value::Null); }
    serde_json::from_str(&text).map_err(|e| format!("Réponse de Firebase illisible : {e}"))
}

fn failure(status: u16, body: &str) -> String {
    let value: Value = serde_json::from_str(body).unwrap_or(Value::Null);
    let message = value.pointer("/error/message").or_else(|| value.get("message")).and_then(Value::as_str)
        .map(str::to_string).unwrap_or_else(|| body.chars().take(160).collect());
    format!("Firebase a répondu {status} : {message}")
}

fn create_app(base: &str, token: &str, project: &str, platform: &str, query: &str, body: Value) -> Result<(), String> {
    let mut url = format!("{base}/v1beta1/projects/{project}/{platform}");
    if !query.is_empty() { url.push('?'); url.push_str(query); }
    post_json(&url, token, body)?;
    Ok(())
}

fn read_config(base: &str, token: &str, app: &Value, platform: &str, package: &str) -> Result<(String, BTreeMap<String, String>), String> {
    let Some(name) = app.get("name").and_then(Value::as_str).filter(|n| !n.is_empty()) else {
        return Err("Firebase n'a pas donné le nom de l'app.".into());
    };
    let value = get_json(&format!("{base}/v1beta1/{name}/config"), token)?;
    if platform == "web" {
        return Ok((String::new(), web_fields(&value)?));
    }
    let raw = config_text(&value)?;
    let fields = if platform == "android" { export::parse_google_services(&raw, package)? } else { export::parse_service_plist(&raw)? };
    Ok((raw, fields))
}

fn config_text(value: &Value) -> Result<String, String> {
    let Some(content) = value.get("configFileContents") else { return Err("Firebase n'a pas renvoyé le fichier de configuration.".into()) };
    let bytes = if let Some(text) = content.as_str() {
        base64::engine::general_purpose::STANDARD.decode(text).or_else(|_| base64::engine::general_purpose::URL_SAFE.decode(text))
            .map_err(|_| "Le fichier de configuration n'est pas du base64.".to_string())?
    } else if let Some(items) = content.as_array() {
        items.iter().filter_map(Value::as_u64).map(|b| b as u8).collect()
    } else {
        return Err("Le fichier de configuration n'a pas le format attendu.".into());
    };
    String::from_utf8(bytes).map_err(|_| "Le fichier de configuration n'est pas du texte.".into())
}

pub fn web_fields(value: &Value) -> Result<BTreeMap<String, String>, String> {
    let object = if let Some(text) = value.get("sdkConfig").and_then(Value::as_str) {
        serde_json::from_str::<Value>(text).map_err(|e| format!("La configuration web est illisible : {e}"))?
    } else if value.get("sdkConfig").is_some_and(Value::is_object) {
        value["sdkConfig"].clone()
    } else {
        value.clone()
    };
    let mut fields = BTreeMap::new();
    for key in ["apiKey", "authDomain", "projectId", "storageBucket", "messagingSenderId", "appId", "measurementId", "databaseURL"] {
        if let Some(text) = object.get(key).and_then(Value::as_str).filter(|t| !t.is_empty()) { fields.insert(key.to_string(), text.to_string()); }
    }
    if !export::complete(&fields) { return Err("La configuration web n'a pas la clé API, l'app id ni le projet.".into()); }
    Ok(fields)
}

fn encode(text: &str) -> String {
    text.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = vec![];
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(byte) = u8::from_str_radix(&text[i + 1..i + 3], 16) { out.push(byte); i += 3; continue; }
        }
        if bytes[i] == b'+' { out.push(b' '); } else { out.push(bytes[i]); }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn random_token() -> String {
    use ring::rand::{SecureRandom, SystemRandom};
    let mut bytes = [0u8; 48];
    SystemRandom::new().fill(&mut bytes).expect("random");
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOGLE_SERVICES: &str = r#"{"project_info":{"project_number":"123456789012","project_id":"demo-connect","storage_bucket":"demo-connect.appspot.com"},
      "client":[{"client_info":{"mobilesdk_app_id":"1:123456789012:android:abc","android_client_info":{"package_name":"com.mycompany.mytesta"}},
      "api_key":[{"current_key":"AIzaAndroid"}]}],"configuration_version":"1"}"#;
    const PLIST: &str = "<plist><dict><key>API_KEY</key><string>AIzaIos</string><key>GCM_SENDER_ID</key><string>123456789012</string><key>PROJECT_ID</key><string>demo-connect</string><key>STORAGE_BUCKET</key><string>demo-connect.appspot.com</string><key>GOOGLE_APP_ID</key><string>1:123456789012:ios:def</string><key>BUNDLE_ID</key><string>com.mycompany.mytesta</string></dict></plist>";

    fn project() -> Project { crate::core::model::project_from_template("Blank", "mytesta") }

    #[test]
    fn the_oauth_url_carries_pkce_and_the_cloud_scope() {
        let url = auth_url("client.apps.googleusercontent.com", "http://127.0.0.1:4567", "state-1", "challenge-2");
        for part in ["client_id=client.apps.googleusercontent.com", "redirect_uri=http%3A%2F%2F127.0.0.1%3A4567", "response_type=code",
            "code_challenge=challenge-2", "code_challenge_method=S256", "state=state-1",
            "scope=https%3A%2F%2Fwww.googleapis.com%2Fauth%2Fcloud-platform"] {
            assert!(url.contains(part), "{part}\n{url}");
        }
    }

    #[test]
    fn the_loopback_callback_returns_googles_code() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let browser = std::thread::spawn(move || {
            let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
            write!(stream, "GET /?state=s1&code=the-code HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
            let mut answer = String::new();
            stream.read_to_string(&mut answer).unwrap();
            answer
        });
        assert_eq!(wait_for_code(&listener, "s1").unwrap(), "the-code");
        assert!(browser.join().unwrap().contains("Connexion Google terminée"));
    }

    #[test]
    fn the_loopback_callback_ignores_a_request_without_a_query() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let browser = std::thread::spawn(move || {
            let mut probe = TcpStream::connect(("127.0.0.1", port)).unwrap();
            write!(probe, "GET / HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
            let mut answer = [0u8; 64];
            let _ = probe.read(&mut answer);
            let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
            write!(stream, "GET /?state=s2&code=after-probe HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
            let mut rest = String::new();
            stream.read_to_string(&mut rest).unwrap();
        });
        assert_eq!(wait_for_code(&listener, "s2").unwrap(), "after-probe");
        browser.join().unwrap();
    }

    #[test]
    fn the_loopback_callback_refuses_another_state() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let browser = std::thread::spawn(move || {
            let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
            write!(stream, "GET /?state=other&code=stolen HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
            let mut answer = String::new();
            let _ = stream.read_to_string(&mut answer);
        });
        let error = wait_for_code(&listener, "expected").unwrap_err();
        assert!(error.contains("ne correspond pas"), "{error}");
        browser.join().unwrap();
    }

    fn mock_firebase(requests: usize) -> (String, std::thread::JoinHandle<()>) {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let base64 = |text: &str| base64::engine::general_purpose::STANDARD.encode(text.as_bytes());
        let android = base64(GOOGLE_SERVICES);
        let ios = base64(PLIST);
        let server = std::thread::spawn(move || {
            for _ in 0..requests {
                let (mut stream, _) = listener.accept().unwrap();
                let request = read_request(&mut stream);
                let path = request.lines().next().and_then(|line| line.split_whitespace().nth(1)).unwrap_or("/");
                let body = match path {
                    "/v1beta1/projects?pageSize=100" => r#"{"results":[{"projectId":"demo-connect","displayName":"Demo Connect"}]}"#.to_string(),
                    "/v1beta1/projects/demo-connect/androidApps" => r#"{"apps":[{"name":"projects/demo-connect/androidApps/1","packageName":"com.mycompany.mytesta"}]}"#.to_string(),
                    "/v1beta1/projects/demo-connect/androidApps/1/config" => format!(r#"{{"configFileContents":"{android}"}}"#),
                    "/v1beta1/projects/demo-connect/iosApps" => r#"{"apps":[{"name":"projects/demo-connect/iosApps/1","bundleId":"com.mycompany.mytesta"}]}"#.to_string(),
                    "/v1beta1/projects/demo-connect/iosApps/1/config" => format!(r#"{{"configFileContents":"{ios}"}}"#),
                    "/v1beta1/projects/demo-connect/webApps" => r#"{"apps":[{"name":"projects/demo-connect/webApps/1"}]}"#.to_string(),
                    "/v1beta1/projects/demo-connect/webApps/1/config" => r#"{"sdkConfig":"{\"apiKey\":\"AIzaWeb\",\"authDomain\":\"demo-connect.firebaseapp.com\",\"projectId\":\"demo-connect\",\"messagingSenderId\":\"123456789012\",\"appId\":\"1:123456789012:web:9\"}"}"#.to_string(),
                    other => { let _ = write!(stream, "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"); panic!("unexpected Firebase request: {other}"); }
                };
                let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
            }
        });
        (format!("http://127.0.0.1:{port}"), server)
    }

    #[test]
    fn a_google_session_lists_projects_and_configures_the_chosen_one() {
        let (base, server) = mock_firebase(7);
        let session = Session::from_token("access-token");
        let projects = session.projects_at(&base).unwrap();
        assert_eq!(projects, [FirebaseProject { id: "demo-connect".into(), name: "Demo Connect".into() }]);
        let mut p = project();
        p.package_name = "com.mycompany.mytesta".into();
        let fetched = session.fetch_at(&base, &p, &projects[0].id).unwrap();
        assert!(fetched.missing.is_empty(), "{:?}", fetched.missing);
        assert_eq!(fetched.platforms(), ["Android", "iOS", "Web"]);
        apply(&mut p, &fetched);
        assert_eq!(firebase::PROJECT_ID.or(&p, ""), "demo-connect");
        assert_eq!(firebase::ANDROID_JSON.get(&p), GOOGLE_SERVICES);
        assert_eq!(firebase::IOS_PLIST.get(&p), PLIST);
        assert!(export::connected(&p));
        server.join().unwrap();
    }

    #[test]
    fn a_fetched_configuration_fills_the_project_like_the_manual_files() {
        let mut p = project();
        let android = export::parse_google_services(GOOGLE_SERVICES, &p.package_name).unwrap();
        let ios = export::parse_service_plist(PLIST).unwrap();
        let web = web_fields(&serde_json::json!({"sdkConfig": "{\"apiKey\":\"AIzaWeb\",\"authDomain\":\"demo-connect.firebaseapp.com\",\"projectId\":\"demo-connect\",\"messagingSenderId\":\"123456789012\",\"appId\":\"1:123456789012:web:9\"}"})).unwrap();
        let fetched = Fetched { project_id: "demo-connect".into(), storage_bucket: "demo-connect.appspot.com".into(),
            android: Some((GOOGLE_SERVICES.into(), android)), ios: Some((PLIST.into(), ios)), web: Some(web), missing: vec![] };
        assert_eq!(fetched.platforms(), ["Android", "iOS", "Web"]);
        apply(&mut p, &fetched);
        assert!(firebase::ENABLED.on(&p) && firebase::PROJECT_ID.or(&p, "") == "demo-connect");
        assert_eq!(firebase::ANDROID_JSON.get(&p), GOOGLE_SERVICES);
        assert_eq!(firebase::IOS_PLIST.get(&p), PLIST);
        let options = export::options(&p);
        assert_eq!(options.get("android").unwrap().get("apiKey").unwrap(), "AIzaAndroid");
        assert_eq!(options.get("ios").unwrap().get("apiKey").unwrap(), "AIzaIos");
        assert_eq!(options.get("web").unwrap().get("apiKey").unwrap(), "AIzaWeb");
        assert!(export::connected(&p));
    }

    #[test]
    fn web_configuration_accepts_an_object_and_rejects_an_incomplete_one() {
        assert_eq!(web_fields(&serde_json::json!({"apiKey":"a","authDomain":"b","projectId":"c","messagingSenderId":"d","appId":"e"})).unwrap().len(), 5);
        assert!(web_fields(&serde_json::json!({"apiKey":"a"})).is_err());
    }

    #[test]
    fn projects_are_parsed_with_their_display_names() {
        let value = serde_json::json!({"results":[{"projectId":"zeta","displayName":"Zêta"},{"projectId":"alpha"},{"displayName":"sans id"}]});
        let mut out: Vec<FirebaseProject> = value["results"].as_array().unwrap().iter().filter_map(|row| {
            let id = row.get("projectId")?.as_str()?;
            Some(FirebaseProject { id: id.into(), name: row.get("displayName").and_then(Value::as_str).unwrap_or(id).into() })
        }).collect();
        out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then(a.id.cmp(&b.id)));
        assert_eq!(out, [FirebaseProject { id: "alpha".into(), name: "alpha".into() }, FirebaseProject { id: "zeta".into(), name: "Zêta".into() }]);
    }

    #[test]
    fn a_service_account_session_rejects_anything_else() {
        assert!(Session::from_service_account("pas du json").is_err());
        assert!(Session::from_service_account("{}").is_err());
    }
}