//! Connexion Google et configuration automatique d'un projet Firebase.
//!
//! Le client OAuth est un client « application de bureau » : la redirection se
//! fait sur `http://127.0.0.1:<port>` (PKCE). Ses identifiants viennent de
//! l'environnement (`FULLAPP_GOOGLE_CLIENT_ID`, `FULLAPP_GOOGLE_CLIENT_SECRET`)
//! ou sont intégrés à la compilation (`option_env!` des mêmes noms). Le jeton de
//! rafraîchissement obtenu est gardé par l'appelant (trousseau, Accès admin) et
//! sert ensuite à l'onglet Backend. Sans client OAuth, un compte de service
//! (JSON) fait les mêmes appels.
//!
//! Les erreurs sont des clés de traduction (`Failure`), traduites par l'interface.

use crate::core::model::{bundle_id, Project};
use crate::core::project_setting::firebase;
use base64::Engine;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::export;

pub const CLIENT_ID_ENV: &str = "FULLAPP_GOOGLE_CLIENT_ID";
pub const CLIENT_SECRET_ENV: &str = "FULLAPP_GOOGLE_CLIENT_SECRET";
pub const TOKEN_ENV: &str = "FULLAPP_GOOGLE_TOKEN_URL";
pub const API_ENV: &str = "FULLAPP_FIREBASE_API";
pub const RESOURCE_MANAGER_ENV: &str = "FULLAPP_RESOURCE_MANAGER_API";
/// Les autorisations demandées : `cloud-platform` couvre l'API Firebase
/// Management, Cloud Resource Manager, Firestore, Identity Toolkit, Cloud
/// Storage, Cloud Functions et Secret Manager ; `openid email` donne l'adresse
/// du compte, montrée dans le panneau.
pub const SCOPES: &str = "openid email https://www.googleapis.com/auth/cloud-platform";
const AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const APP_WAIT: Duration = Duration::from_secs(180);
const PROJECT_WAIT: Duration = Duration::from_secs(300);

/// Une erreur de la connexion : la clé de traduction (`build-setting-firebase-error-…`)
/// et ses valeurs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    pub key: &'static str,
    pub args: Vec<(&'static str, String)>,
}

impl Failure {
    pub fn new(key: &'static str) -> Failure { Failure { key, args: vec![] } }
    pub fn with(key: &'static str, name: &'static str, value: impl Into<String>) -> Failure { Failure { key, args: vec![(name, value.into())] } }
    pub fn other(error: impl Into<String>) -> Failure { Failure::with(OTHER, "error", error) }
    pub fn arg(&self, name: &str) -> &str { self.args.iter().find(|(n, _)| *n == name).map(|(_, v)| v.as_str()).unwrap_or("") }
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.key)?;
        for (name, value) in &self.args { write!(f, " {name}={value}")?; }
        Ok(())
    }
}

pub const MISSING_CLIENT: &str = "build-setting-firebase-error-missing-client";
pub const NO_PROJECT: &str = "build-setting-firebase-error-no-project";
pub const LISTEN: &str = "build-setting-firebase-error-listen";
pub const DENIED: &str = "build-setting-firebase-error-denied";
pub const STATE: &str = "build-setting-firebase-error-state";
pub const NO_CODE: &str = "build-setting-firebase-error-no-code";
pub const EXPIRED: &str = "build-setting-firebase-error-expired";
pub const CALLBACK: &str = "build-setting-firebase-error-callback";
pub const UNREACHABLE: &str = "build-setting-firebase-error-unreachable";
pub const API: &str = "build-setting-firebase-error-api";
pub const UNREADABLE: &str = "build-setting-firebase-error-unreadable";
pub const NO_TOKEN: &str = "build-setting-firebase-error-no-token";
pub const APP_NAME: &str = "build-setting-firebase-error-app-name";
pub const CONFIG_MISSING: &str = "build-setting-firebase-error-config-missing";
pub const CONFIG_FORMAT: &str = "build-setting-firebase-error-config-format";
pub const WEB_INCOMPLETE: &str = "build-setting-firebase-error-web-incomplete";
pub const OPERATION: &str = "build-setting-firebase-error-operation";
pub const OPERATION_TIMEOUT: &str = "build-setting-firebase-error-operation-timeout";
pub const PROJECT_NAME: &str = "build-setting-firebase-error-project-name";
pub const OTHER: &str = "build-setting-firebase-error-other";
/// Toutes les clés, pour vérifier qu'elles sont traduites.
pub const KEYS: [&str; 20] = [MISSING_CLIENT, NO_PROJECT, LISTEN, DENIED, STATE, NO_CODE, EXPIRED, CALLBACK, UNREACHABLE, API, UNREADABLE, NO_TOKEN,
    APP_NAME, CONFIG_MISSING, CONFIG_FORMAT, WEB_INCOMPLETE, OPERATION, OPERATION_TIMEOUT, PROJECT_NAME, OTHER];

/// Un travail lancé hors du fil de l'interface ; son résultat est lu une fois.
pub struct Job<T> {
    slot: Arc<Mutex<Option<Result<T, Failure>>>>,
}

impl<T> Clone for Job<T> {
    fn clone(&self) -> Self { Self { slot: self.slot.clone() } }
}

impl<T: Send + 'static> Job<T> {
    pub fn spawn(work: impl FnOnce() -> Result<T, Failure> + Send + 'static) -> Job<T> {
        let slot: Arc<Mutex<Option<Result<T, Failure>>>> = Arc::default();
        let done = slot.clone();
        std::thread::spawn(move || {
            let result = work();
            *done.lock().unwrap() = Some(result);
        });
        Job { slot }
    }

    pub fn poll(&self) -> Option<Result<T, Failure>> { self.slot.lock().unwrap().take() }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FirebaseProject {
    pub id: String,
    pub name: String,
}

/// Le client OAuth « application de bureau » de FullApp.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Client {
    pub id: String,
    pub secret: Option<String>,
    pub token_url: String,
}

impl Client {
    /// Le client de l'environnement, sinon celui intégré à la compilation.
    pub fn configured() -> Option<Client> {
        let pick = |env: &str, built: Option<&'static str>| std::env::var(env).ok().filter(|v| !v.trim().is_empty())
            .or_else(|| built.map(str::to_string).filter(|v| !v.trim().is_empty())).map(|v| v.trim().to_string());
        let id = pick(CLIENT_ID_ENV, option_env!("FULLAPP_GOOGLE_CLIENT_ID"))?;
        let secret = pick(CLIENT_SECRET_ENV, option_env!("FULLAPP_GOOGLE_CLIENT_SECRET"));
        let token_url = std::env::var(TOKEN_ENV).ok().filter(|v| !v.trim().is_empty()).unwrap_or_else(|| TOKEN_URL.into());
        Some(Client { id, secret, token_url })
    }

    fn token_request(&self, mut body: String) -> Result<Value, Failure> {
        body.push_str(&format!("&client_id={}", encode(&self.id)));
        if let Some(secret) = &self.secret { body.push_str(&format!("&client_secret={}", encode(secret))); }
        let client = fullapp_platform::http::client().map_err(|e| Failure::other(e.to_string()))?;
        let response = client.post(&self.token_url).header("Content-Type", "application/x-www-form-urlencoded").body(body)
            .timeout(Duration::from_secs(30)).send().map_err(|e| Failure::with(UNREACHABLE, "error", e.to_string()))?;
        let status = response.status().as_u16();
        let text = response.text().unwrap_or_default();
        if status >= 400 { return Err(failure(status, &text)); }
        serde_json::from_str(&text).map_err(|e| Failure::with(UNREADABLE, "error", e.to_string()))
    }

    fn exchange(&self, redirect: &str, code: &str, verifier: &str) -> Result<Session, Failure> {
        let value = self.token_request(format!("code={}&redirect_uri={}&grant_type=authorization_code&code_verifier={}", encode(code), encode(redirect), encode(verifier)))?;
        session_of(&value, None)
    }

    /// Une session neuve à partir d'un jeton de rafraîchissement gardé.
    pub fn refresh(&self, refresh_token: &str) -> Result<Session, Failure> {
        let value = self.token_request(format!("grant_type=refresh_token&refresh_token={}", encode(refresh_token)))?;
        session_of(&value, Some(refresh_token))
    }

    /// Un jeton d'accès pour un jeton de rafraîchissement, gardé en mémoire
    /// jusqu'à peu avant son expiration (l'onglet Backend en demande souvent).
    pub fn access_token(&self, refresh_token: &str) -> Result<String, Failure> {
        static CACHE: Mutex<BTreeMap<String, (String, Instant)>> = Mutex::new(BTreeMap::new());
        let key = format!("{}|{}", self.token_url, hex(&Sha256::digest(refresh_token.as_bytes())));
        if let Some((token, until)) = CACHE.lock().unwrap().get(&key) {
            if Instant::now() < *until { return Ok(token.clone()); }
        }
        let value = self.token_request(format!("grant_type=refresh_token&refresh_token={}", encode(refresh_token)))?;
        let session = session_of(&value, Some(refresh_token))?;
        let life = value.get("expires_in").and_then(Value::as_u64).unwrap_or(3600).saturating_sub(300).max(60);
        CACHE.lock().unwrap().insert(key, (session.token.clone(), Instant::now() + Duration::from_secs(life)));
        Ok(session.token)
    }
}

fn session_of(value: &Value, refresh: Option<&str>) -> Result<Session, Failure> {
    let token = value.get("access_token").and_then(Value::as_str).filter(|t| !t.is_empty()).ok_or_else(|| Failure::new(NO_TOKEN))?;
    let refresh = value.get("refresh_token").and_then(Value::as_str).filter(|t| !t.is_empty()).or(refresh).map(str::to_string);
    let email = value.get("id_token").and_then(Value::as_str).and_then(id_token_email).unwrap_or_default();
    Ok(Session { token: token.to_string(), refresh, email })
}

fn id_token_email(token: &str) -> Option<String> {
    let payload = token.split('.').nth(1)?;
    let bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(payload.trim_end_matches('=')).ok()?;
    let claims: Value = serde_json::from_slice(&bytes).ok()?;
    claims.get("email").and_then(Value::as_str).map(str::to_string)
}

pub fn client_configured() -> bool { Client::configured().is_some() }

/// Ce que le trousseau garde d'une connexion Google : le jeton de
/// rafraîchissement et l'adresse du compte.
pub fn stored(refresh_token: &str, email: &str) -> String {
    json!({"refresh_token": refresh_token, "email": email}).to_string()
}

pub fn parse_stored(text: &str) -> Option<(String, String)> {
    let v: Value = serde_json::from_str(text).ok()?;
    let refresh = v.get("refresh_token").and_then(Value::as_str).filter(|t| !t.trim().is_empty())?.to_string();
    Some((refresh, v.get("email").and_then(Value::as_str).unwrap_or("").to_string()))
}

#[derive(Clone)]
pub struct Session {
    token: String,
    refresh: Option<String>,
    email: String,
}

/// Sans les jetons : une session peut paraître dans un message d'erreur.
impl std::fmt::Debug for Session {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Session").field("email", &self.email).finish_non_exhaustive()
    }
}

impl Session {
    pub fn from_token(token: impl Into<String>) -> Session { Session { token: token.into(), refresh: None, email: String::new() } }

    pub fn from_service_account(text: &str) -> Result<Session, Failure> {
        let account = crate::setting::integration::admin::ServiceAccount::parse(text).map_err(Failure::other)?;
        Ok(Session { token: account.token().map_err(Failure::other)?, refresh: None, email: account.email })
    }

    pub fn token(&self) -> &str { &self.token }
    pub fn refresh_token(&self) -> Option<&str> { self.refresh.as_deref() }
    pub fn email(&self) -> &str { &self.email }
    pub fn with_email(mut self, email: &str) -> Session { if self.email.is_empty() { self.email = email.to_string(); } self }

    /// Ce que le trousseau doit garder de cette session (seulement une
    /// connexion Google, qui a un jeton de rafraîchissement).
    pub fn keep(&self) -> Option<String> { self.refresh.as_deref().map(|r| stored(r, &self.email)) }

    pub fn projects(&self) -> Result<Vec<FirebaseProject>, Failure> { self.projects_at(&api_base()) }

    pub fn projects_at(&self, base: &str) -> Result<Vec<FirebaseProject>, Failure> {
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
    /// Les apps absentes sont créées pour le paquet du projet (l'opération
    /// longue de l'API est attendue).
    pub fn fetch(&self, project: &Project, project_id: &str) -> Result<Fetched, Failure> { self.fetch_at(&api_base(), project, project_id) }

    pub fn fetch_at(&self, base: &str, project: &Project, project_id: &str) -> Result<Fetched, Failure> {
        let base = base.trim_end_matches('/').to_string();
        let project_id = project_id.trim();
        if project_id.is_empty() { return Err(Failure::new(NO_PROJECT)); }
        let mut missing = vec![];
        let about = get_json(&format!("{base}/v1beta1/projects/{project_id}"), &self.token).unwrap_or(Value::Null);

        let android = match self.ensure_app(&base, project_id, "androidApps", Some(("packageName", project.package_name.as_str())),
            json!({"packageName": project.package_name, "displayName": project.name})) {
            Ok(app) => Some(read_config(&base, &self.token, &app, "android", &project.package_name)?),
            Err(e) => { missing.push(("Android".to_string(), e)); None }
        };
        let ios_bundle = bundle_id(project);
        let ios = match self.ensure_app(&base, project_id, "iosApps", Some(("bundleId", ios_bundle.as_str())),
            json!({"bundleId": ios_bundle, "displayName": project.name})) {
            Ok(app) => Some(read_config(&base, &self.token, &app, "ios", &ios_bundle)?),
            Err(e) => { missing.push(("iOS".to_string(), e)); None }
        };
        let web = match self.ensure_app(&base, project_id, "webApps", None, json!({"displayName": project.name})) {
            Ok(app) => Some(read_config(&base, &self.token, &app, "web", &project.name)?.1),
            Err(e) => { missing.push(("Web".to_string(), e)); None }
        };

        let storage_bucket = android.as_ref().and_then(|(_, f)| f.get("storageBucket").cloned())
            .or_else(|| ios.as_ref().and_then(|(_, f)| f.get("storageBucket").cloned()))
            .or_else(|| web.as_ref().and_then(|f| f.get("storageBucket").cloned()))
            .filter(|b| !b.trim().is_empty())
            .or_else(|| about.pointer("/resources/storageBucket").and_then(Value::as_str).map(str::to_string))
            .unwrap_or_default();
        let project_name = about.get("displayName").and_then(Value::as_str).filter(|n| !n.trim().is_empty()).unwrap_or(project_id).to_string();
        Ok(Fetched { project_id: project_id.to_string(), project_name, storage_bucket, android, ios, web, missing })
    }

    /// L'app de la plateforme, créée si elle manque.
    fn ensure_app(&self, base: &str, project: &str, platform: &str, matching: Option<(&str, &str)>, body: Value) -> Result<Value, Failure> {
        let display = body.get("displayName").and_then(Value::as_str).unwrap_or("").to_string();
        if let Some(app) = self.app(base, project, platform, matching, &display)? { return Ok(app); }
        let mut url = format!("{base}/v1beta1/projects/{project}/{platform}");
        if let Some((field, value)) = matching { url.push_str(&format!("?{field}={}", encode(value))); }
        let operation = post_json(&url, &self.token, body)?;
        let created = wait_operation(base, "v1beta1", &self.token, operation, APP_WAIT)?;
        if created.get("name").and_then(Value::as_str).is_some_and(|n| !n.is_empty()) { return Ok(created); }
        self.app(base, project, platform, matching, &display)?.ok_or_else(|| Failure::new(APP_NAME))
    }

    fn app(&self, base: &str, project: &str, platform: &str, matching: Option<(&str, &str)>, display: &str) -> Result<Option<Value>, Failure> {
        let answer = get_json(&format!("{base}/v1beta1/projects/{project}/{platform}"), &self.token)?;
        let apps = answer.get("apps").and_then(Value::as_array).cloned().unwrap_or_default();
        Ok(match matching {
            Some((field, value)) => apps.iter().find(|app| app.get(field).and_then(Value::as_str) == Some(value)).cloned(),
            None => apps.iter().find(|app| app.get("displayName").and_then(Value::as_str) == Some(display)).or(apps.first()).cloned(),
        })
    }

    /// Crée un projet Google Cloud (Cloud Resource Manager) puis y ajoute
    /// Firebase (`projects:addFirebase`), en attendant chaque opération.
    pub fn create_project(&self, name: &str) -> Result<FirebaseProject, Failure> {
        self.create_project_at(&resource_manager_base(), &api_base(), name, &random_suffix())
    }

    pub fn create_project_at(&self, manager: &str, base: &str, name: &str, suffix: &str) -> Result<FirebaseProject, Failure> {
        let (manager, base) = (manager.trim_end_matches('/'), base.trim_end_matches('/'));
        let name: String = name.trim().chars().filter(|c| c.is_ascii_alphanumeric() || " -'\"!".contains(*c)).take(30).collect();
        let name = name.trim().to_string();
        if name.len() < 4 { return Err(Failure::new(PROJECT_NAME)); }
        let id = new_project_id(&name, suffix);
        let operation = post_json(&format!("{manager}/v1/projects"), &self.token, json!({"projectId": id, "name": name}))?;
        wait_operation(manager, "v1", &self.token, operation, PROJECT_WAIT)?;
        let operation = post_json(&format!("{base}/v1beta1/projects/{id}:addFirebase"), &self.token, json!({}))?;
        wait_operation(base, "v1beta1", &self.token, operation, PROJECT_WAIT)?;
        Ok(FirebaseProject { id, name })
    }
}

/// Un ID de projet Google Cloud : 6 à 30 lettres minuscules, chiffres et
/// tirets, commençant par une lettre, suivi d'un suffixe pour être unique.
pub fn new_project_id(name: &str, suffix: &str) -> String {
    let mut slug = String::new();
    for c in name.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() { slug.push(c); } else if !slug.ends_with('-') && !slug.is_empty() { slug.push('-'); }
    }
    let mut slug = slug.trim_matches('-').to_string();
    if !slug.starts_with(|c: char| c.is_ascii_lowercase()) { slug.insert_str(0, "app-"); }
    let room = 30 - 1 - suffix.len().min(10);
    slug.truncate(room);
    format!("{}-{}", slug.trim_end_matches('-'), &suffix[..suffix.len().min(10)])
}

fn random_suffix() -> String {
    use ring::rand::{SecureRandom, SystemRandom};
    let mut bytes = [0u8; 6];
    SystemRandom::new().fill(&mut bytes).expect("random");
    bytes.iter().map(|b| b"abcdefghijklmnopqrstuvwxyz0123456789"[*b as usize % 36] as char).collect()
}

/// Attend une opération longue de Google (`done`), en relisant `{base}/{version}/{name}`.
fn wait_operation(base: &str, version: &str, token: &str, mut operation: Value, limit: Duration) -> Result<Value, Failure> {
    let start = Instant::now();
    let mut pause = Duration::from_millis(200);
    loop {
        if operation.get("done").and_then(Value::as_bool) == Some(true) {
            if let Some(error) = operation.get("error") {
                let message = error.get("message").and_then(Value::as_str).unwrap_or("").to_string();
                return Err(Failure::with(OPERATION, "error", message));
            }
            return Ok(operation.get("response").cloned().unwrap_or(Value::Null));
        }
        let Some(name) = operation.get("name").and_then(Value::as_str).filter(|n| !n.is_empty()).map(str::to_string) else {
            // Une réponse sans opération : la ressource elle-même.
            return Ok(operation);
        };
        if !name.starts_with("operations/") && !name.contains("/operations/") { return Ok(operation); }
        if start.elapsed() >= limit { return Err(Failure::new(OPERATION_TIMEOUT)); }
        std::thread::sleep(pause);
        pause = (pause * 2).min(Duration::from_secs(2));
        operation = get_json(&format!("{base}/{version}/{name}"), token)?;
    }
}

#[derive(Clone, Debug, Default)]
pub struct Fetched {
    pub project_id: String,
    pub project_name: String,
    pub storage_bucket: String,
    pub android: Option<(String, BTreeMap<String, String>)>,
    pub ios: Option<(String, BTreeMap<String, String>)>,
    pub web: Option<BTreeMap<String, String>>,
    pub missing: Vec<(String, Failure)>,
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

/// Écrit la configuration lue dans le projet à la place de l'ancienne : ID,
/// nom, bucket, fichiers et options des trois plateformes. Firebase est allumé.
pub fn apply(project: &mut Project, fetched: &Fetched) {
    export::forget_connection(project);
    if !fetched.project_id.is_empty() { firebase::PROJECT_ID.set(project, fetched.project_id.clone()); }
    if !fetched.project_name.is_empty() && fetched.project_name != fetched.project_id { firebase::PROJECT_NAME.set(project, fetched.project_name.clone()); }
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

/// Prépare la connexion OAuth (PKCE) et lance l'attente du retour du
/// navigateur sur 127.0.0.1. Rend l'URL à ouvrir et le travail qui donnera la
/// session. `done` et `failed` sont les messages (traduits) de la page que le
/// navigateur montre au retour.
pub fn start_oauth(client: &Client, done: &str, failed: &str) -> Result<(Job<Session>, String), Failure> {
    if client.id.trim().is_empty() { return Err(Failure::new(MISSING_CLIENT)); }
    let listener = TcpListener::bind(("127.0.0.1", 0)).map_err(|e| Failure::with(LISTEN, "error", e.to_string()))?;
    let port = listener.local_addr().map_err(|e| Failure::with(LISTEN, "error", e.to_string()))?.port();
    let redirect = format!("http://127.0.0.1:{port}");
    let verifier = random_token();
    let challenge = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let state = random_token();
    let url = auth_url(&client.id, &redirect, &state, &challenge);
    let (client, pages) = (client.clone(), (done.to_string(), failed.to_string()));
    let job = Job::spawn(move || {
        let code = wait_for_code(&listener, &state, &pages)?;
        client.exchange(&redirect, &code, &verifier)
    });
    Ok((job, url))
}

pub fn auth_url(client_id: &str, redirect: &str, state: &str, challenge: &str) -> String {
    format!("{AUTH_URL}?client_id={}&redirect_uri={}&response_type=code&scope={}&state={}&code_challenge={}&code_challenge_method=S256&access_type=offline&prompt={}",
        encode(client_id), encode(redirect), encode(SCOPES), encode(state), encode(challenge), encode("select_account consent"))
}

fn wait_for_code(listener: &TcpListener, expected_state: &str, pages: &(String, String)) -> Result<String, Failure> {
    listener.set_nonblocking(true).map_err(|e| Failure::with(LISTEN, "error", e.to_string()))?;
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
                let message = html(if ok { &pages.0 } else { &pages.1 });
                let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nConnection: close\r\n\r\n<!doctype html><meta charset=utf-8><title>FullApp</title><p>{message}</p>");
                if let Some(error) = params.get("error") { return Err(Failure::with(DENIED, "error", error.clone())); }
                if params.get("state").map(String::as_str) != Some(expected_state) { return Err(Failure::new(STATE)); }
                return params.get("code").cloned().filter(|c| !c.is_empty()).ok_or_else(|| Failure::new(NO_CODE));
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                if Instant::now() >= deadline { return Err(Failure::new(EXPIRED)); }
                std::thread::sleep(Duration::from_millis(120));
            }
            Err(e) => return Err(Failure::with(CALLBACK, "error", e.to_string())),
        }
    }
}

fn html(text: &str) -> String { text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;") }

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

pub fn api_base() -> String {
    std::env::var(API_ENV).ok().filter(|v| !v.trim().is_empty()).unwrap_or_else(|| "https://firebase.googleapis.com".into()).trim_end_matches('/').to_string()
}

pub fn resource_manager_base() -> String {
    std::env::var(RESOURCE_MANAGER_ENV).ok().filter(|v| !v.trim().is_empty()).unwrap_or_else(|| "https://cloudresourcemanager.googleapis.com".into()).trim_end_matches('/').to_string()
}

fn get_json(url: &str, token: &str) -> Result<Value, Failure> {
    let client = fullapp_platform::http::client().map_err(|e| Failure::other(e.to_string()))?;
    let response = client.get(url).bearer_auth(token).timeout(Duration::from_secs(30)).send().map_err(|e| Failure::with(UNREACHABLE, "error", e.to_string()))?;
    answer(response)
}

fn post_json(url: &str, token: &str, body: Value) -> Result<Value, Failure> {
    let client = fullapp_platform::http::client().map_err(|e| Failure::other(e.to_string()))?;
    let response = client.post(url).bearer_auth(token).json(&body).timeout(Duration::from_secs(30)).send().map_err(|e| Failure::with(UNREACHABLE, "error", e.to_string()))?;
    answer(response)
}

fn answer(response: fullapp_platform::http::Response) -> Result<Value, Failure> {
    let status = response.status().as_u16();
    let text = response.text().unwrap_or_default();
    if status >= 400 { return Err(failure(status, &text)); }
    if text.trim().is_empty() { return Ok(Value::Null); }
    serde_json::from_str(&text).map_err(|e| Failure::with(UNREADABLE, "error", e.to_string()))
}

fn failure(status: u16, body: &str) -> Failure {
    let value: Value = serde_json::from_str(body).unwrap_or(Value::Null);
    let message = value.pointer("/error/message").or_else(|| value.get("error_description")).or_else(|| value.get("message"))
        .or_else(|| value.get("error").filter(|e| e.is_string())).and_then(Value::as_str)
        .map(str::to_string).unwrap_or_else(|| body.chars().take(160).collect());
    Failure { key: API, args: vec![("status", status.to_string()), ("message", message)] }
}

fn read_config(base: &str, token: &str, app: &Value, platform: &str, package: &str) -> Result<(String, BTreeMap<String, String>), Failure> {
    let Some(name) = app.get("name").and_then(Value::as_str).filter(|n| !n.is_empty()) else {
        return Err(Failure::new(APP_NAME));
    };
    let value = get_json(&format!("{base}/v1beta1/{name}/config"), token)?;
    if platform == "web" {
        return Ok((String::new(), web_fields(&value)?));
    }
    let raw = config_text(&value)?;
    let fields = if platform == "android" { export::parse_google_services(&raw, package) } else { export::parse_service_plist(&raw) }.map_err(Failure::other)?;
    Ok((raw, fields))
}

fn config_text(value: &Value) -> Result<String, Failure> {
    let Some(content) = value.get("configFileContents") else { return Err(Failure::new(CONFIG_MISSING)) };
    let bytes = if let Some(text) = content.as_str() {
        base64::engine::general_purpose::STANDARD.decode(text).or_else(|_| base64::engine::general_purpose::URL_SAFE.decode(text))
            .map_err(|_| Failure::new(CONFIG_FORMAT))?
    } else if let Some(items) = content.as_array() {
        items.iter().filter_map(Value::as_u64).map(|b| b as u8).collect()
    } else {
        return Err(Failure::new(CONFIG_FORMAT));
    };
    String::from_utf8(bytes).map_err(|_| Failure::new(CONFIG_FORMAT))
}

pub fn web_fields(value: &Value) -> Result<BTreeMap<String, String>, Failure> {
    let object = if let Some(text) = value.get("sdkConfig").and_then(Value::as_str) {
        serde_json::from_str::<Value>(text).map_err(|e| Failure::with(UNREADABLE, "error", e.to_string()))?
    } else if value.get("sdkConfig").is_some_and(Value::is_object) {
        value["sdkConfig"].clone()
    } else {
        value.clone()
    };
    let mut fields = BTreeMap::new();
    for key in ["apiKey", "authDomain", "projectId", "storageBucket", "messagingSenderId", "appId", "measurementId", "databaseURL"] {
        if let Some(text) = object.get(key).and_then(Value::as_str).filter(|t| !t.is_empty()) { fields.insert(key.to_string(), text.to_string()); }
    }
    if !export::complete(&fields) { return Err(Failure::new(WEB_INCOMPLETE)); }
    Ok(fields)
}

fn hex(bytes: &[u8]) -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() }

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

/// Un faux Google pour les tests : jetons, API Firebase Management et Cloud
/// Resource Manager. Chaque requête est notée ; les apps créées le sont par une
/// opération longue qui finit au deuxième passage.
#[cfg(any(test, feature = "test-support"))]
pub mod mock {
    use super::*;
    use std::io::{BufRead, BufReader};

    pub const GOOGLE_SERVICES: &str = r#"{"project_info":{"project_number":"123456789012","project_id":"demo-connect","storage_bucket":"demo-connect.firebasestorage.app"},
      "client":[{"client_info":{"mobilesdk_app_id":"1:123456789012:android:abc","android_client_info":{"package_name":"com.mycompany.mytesta"}},
      "api_key":[{"current_key":"AIzaAndroid"}]}],"configuration_version":"1"}"#;
    pub const PLIST: &str = "<plist><dict><key>API_KEY</key><string>AIzaIos</string><key>GCM_SENDER_ID</key><string>123456789012</string><key>PROJECT_ID</key><string>demo-connect</string><key>STORAGE_BUCKET</key><string>demo-connect.firebasestorage.app</string><key>GOOGLE_APP_ID</key><string>1:123456789012:ios:def</string><key>BUNDLE_ID</key><string>com.mycompany.mytesta</string></dict></plist>";

    pub struct Google {
        pub base: String,
        pub seen: Arc<Mutex<Vec<(String, String, String)>>>,
    }

    impl Google {
        pub fn token_url(&self) -> String { format!("{}/token", self.base) }
        pub fn client(&self) -> Client { Client { id: "client.apps.googleusercontent.com".into(), secret: Some("desktop-secret".into()), token_url: self.token_url() } }
        pub fn requests(&self) -> Vec<(String, String, String)> { self.seen.lock().unwrap().clone() }
        pub fn count(&self, method: &str, path: &str) -> usize { self.requests().iter().filter(|(m, p, _)| m == method && p.starts_with(path)).count() }
    }

    /// `ios_exists` : faux, l'app iOS manque et doit être créée.
    pub fn google(ios_exists: bool) -> Google {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let seen: Arc<Mutex<Vec<(String, String, String)>>> = Arc::default();
        let log = seen.clone();
        let b64 = |text: &str| base64::engine::general_purpose::STANDARD.encode(text.as_bytes());
        std::thread::spawn(move || {
            let mut ios_created = ios_exists;
            let mut polls = 0;
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { break };
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut first = String::new();
                if reader.read_line(&mut first).is_err() { continue; }
                let mut parts = first.split_whitespace();
                let (method, path) = (parts.next().unwrap_or("").to_string(), parts.next().unwrap_or("").to_string());
                let mut length = 0;
                let mut auth = String::new();
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).is_err() { break; }
                    let line = line.trim_end();
                    if line.is_empty() { break; }
                    if let Some((k, v)) = line.split_once(':') {
                        if k.eq_ignore_ascii_case("content-length") { length = v.trim().parse().unwrap_or(0); }
                        if k.eq_ignore_ascii_case("authorization") { auth = v.trim().to_string(); }
                    }
                }
                let mut body = vec![0; length];
                let _ = reader.read_exact(&mut body);
                let body = String::from_utf8_lossy(&body).into_owned();
                log.lock().unwrap().push((method.clone(), path.clone(), if method == "POST" && path == "/token" { body.clone() } else { auth.clone() }));
                let id_token = format!("x.{}.y", base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(br#"{"email":"ada@example.com"}"#));
                let ok = |text: String| (200, text);
                let (status, text) = match (method.as_str(), path.as_str()) {
                    ("POST", "/token") if body.contains("grant_type=authorization_code") => ok(format!(r#"{{"access_token":"access-1","refresh_token":"refresh-1","expires_in":3599,"id_token":"{id_token}"}}"#)),
                    ("POST", "/token") if body.contains("refresh_token=refresh-1") => ok(r#"{"access_token":"access-2","expires_in":3599}"#.into()),
                    ("POST", "/token") => (400, r#"{"error":"invalid_grant","error_description":"Bad Request"}"#.into()),
                    _ if !auth.starts_with("Bearer access-") => (401, r#"{"error":{"message":"no token"}}"#.into()),
                    ("GET", "/v1beta1/projects?pageSize=100") => ok(r#"{"results":[{"projectId":"demo-connect","displayName":"Demo Connect"},{"projectId":"other-one","displayName":"Other One"}]}"#.into()),
                    ("GET", "/v1beta1/projects/demo-connect") | ("GET", "/v1beta1/projects/other-one") => {
                        let id = path.rsplit('/').next().unwrap();
                        ok(format!(r#"{{"projectId":"{id}","displayName":"{}","resources":{{"storageBucket":"{id}.firebasestorage.app"}}}}"#, if id == "demo-connect" { "Demo Connect" } else { "Other One" }))
                    }
                    ("GET", p) if p.ends_with("/androidApps") => ok(format!(r#"{{"apps":[{{"name":"{}/1","packageName":"com.mycompany.mytesta"}}]}}"#, p.trim_start_matches("/v1beta1/"))),
                    ("GET", p) if p.ends_with("/androidApps/1/config") => ok(format!(r#"{{"configFileContents":"{}"}}"#, b64(&GOOGLE_SERVICES.replace("demo-connect", p.split('/').nth(3).unwrap_or(""))))),
                    ("GET", p) if p.ends_with("/iosApps") => ok(if ios_created { format!(r#"{{"apps":[{{"name":"{}/1","bundleId":"com.mycompany.mytesta"}}]}}"#, p.trim_start_matches("/v1beta1/")) } else { "{}".into() }),
                    ("POST", p) if p.contains("/iosApps?bundleId=") => ok(r#"{"name":"operations/create-ios"}"#.into()),
                    ("GET", "/v1beta1/operations/create-ios") => {
                        polls += 1;
                        if polls < 2 { ok(r#"{"name":"operations/create-ios","done":false}"#.into()) } else {
                            ios_created = true;
                            ok(r#"{"name":"operations/create-ios","done":true,"response":{"name":"projects/demo-connect/iosApps/1","bundleId":"com.mycompany.mytesta"}}"#.into())
                        }
                    }
                    ("GET", p) if p.ends_with("/iosApps/1/config") => ok(format!(r#"{{"configFileContents":"{}"}}"#, b64(&PLIST.replace("demo-connect", p.split('/').nth(3).unwrap_or(""))))),
                    ("GET", p) if p.ends_with("/webApps") => ok(format!(r#"{{"apps":[{{"name":"{}/1","displayName":"mytesta"}}]}}"#, p.trim_start_matches("/v1beta1/"))),
                    ("GET", p) if p.ends_with("/webApps/1/config") => {
                        let id = p.split('/').nth(3).unwrap_or("demo-connect");
                        ok(format!(r#"{{"sdkConfig":{{"apiKey":"AIzaWeb","authDomain":"{id}.firebaseapp.com","projectId":"{id}","messagingSenderId":"123456789012","appId":"1:123456789012:web:9","storageBucket":"{id}.firebasestorage.app"}}}}"#))
                    }
                    ("POST", "/v1/projects") => ok(r#"{"name":"operations/cp.42"}"#.into()),
                    ("GET", "/v1/operations/cp.42") => ok(r#"{"name":"operations/cp.42","done":true,"response":{"projectId":"x"}}"#.into()),
                    ("POST", p) if p.ends_with(":addFirebase") => ok(r#"{"name":"operations/add-firebase","done":false}"#.into()),
                    ("GET", "/v1beta1/operations/add-firebase") => ok(r#"{"name":"operations/add-firebase","done":true,"response":{"projectId":"x"}}"#.into()),
                    _ => (404, r#"{"error":{"message":"not found"}}"#.into()),
                };
                let reason = if status == 200 { "OK" } else { "Error" };
                let _ = write!(stream, "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}", text.len());
            }
        });
        Google { base, seen }
    }
}

#[cfg(test)]
mod tests {
    use super::mock::{GOOGLE_SERVICES, PLIST};
    use super::*;

    fn project() -> Project { crate::core::model::project_from_template("Blank", "mytesta") }
    const PAGES: (&str, &str) = ("Signed in.", "Failed.");

    fn pages() -> (String, String) { (PAGES.0.to_string(), PAGES.1.to_string()) }

    #[test]
    fn the_oauth_url_carries_pkce_offline_access_and_the_cloud_scope() {
        let url = auth_url("client.apps.googleusercontent.com", "http://127.0.0.1:4567", "state-1", "challenge-2");
        for part in ["client_id=client.apps.googleusercontent.com", "redirect_uri=http%3A%2F%2F127.0.0.1%3A4567", "response_type=code",
            "code_challenge=challenge-2", "code_challenge_method=S256", "state=state-1", "access_type=offline", "prompt=select_account%20consent",
            "scope=openid%20email%20https%3A%2F%2Fwww.googleapis.com%2Fauth%2Fcloud-platform"] {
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
        assert_eq!(wait_for_code(&listener, "s1", &pages()).unwrap(), "the-code");
        assert!(browser.join().unwrap().contains("Signed in."));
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
        assert_eq!(wait_for_code(&listener, "s2", &pages()).unwrap(), "after-probe");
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
            answer
        });
        assert_eq!(wait_for_code(&listener, "expected", &pages()).unwrap_err(), Failure::new(STATE));
        assert!(browser.join().unwrap().contains("Failed."));
    }

    /// Le parcours complet : navigateur → code → jetons → projets → apps (iOS
    /// créée par une opération longue) → configuration écrite, bucket compris ;
    /// puis le jeton de rafraîchissement gardé redonne un accès sans navigateur.
    #[test]
    fn the_whole_google_flow_configures_the_chosen_project() {
        let google = mock::google(false);
        let client = google.client();
        let (job, url) = start_oauth(&client, PAGES.0, PAGES.1).unwrap();
        let state = url.split("state=").nth(1).unwrap().split('&').next().unwrap().to_string();
        let redirect = decode(url.split("redirect_uri=").nth(1).unwrap().split('&').next().unwrap());
        let port: u16 = redirect.rsplit(':').next().unwrap().parse().unwrap();
        let mut browser = TcpStream::connect(("127.0.0.1", port)).unwrap();
        write!(browser, "GET /?state={state}&code=code-1 HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
        let mut page = String::new();
        browser.read_to_string(&mut page).unwrap();
        assert!(page.contains("Signed in."));
        let start = Instant::now();
        let session = loop {
            if let Some(result) = job.poll() { break result.unwrap(); }
            assert!(start.elapsed() < Duration::from_secs(20), "no session");
            std::thread::sleep(Duration::from_millis(20));
        };
        assert_eq!((session.token(), session.refresh_token(), session.email()), ("access-1", Some("refresh-1"), "ada@example.com"));
        let exchange = google.requests().into_iter().find(|(m, p, _)| m == "POST" && p == "/token").unwrap().2;
        for part in ["grant_type=authorization_code", "code=code-1", "code_verifier=", "client_id=client.apps.googleusercontent.com", "client_secret=desktop-secret"] {
            assert!(exchange.contains(part), "{part}: {exchange}");
        }

        let projects = session.projects_at(&google.base).unwrap();
        assert_eq!(projects[0], FirebaseProject { id: "demo-connect".into(), name: "Demo Connect".into() });
        let mut p = project();
        p.package_name = "com.mycompany.mytesta".into();
        crate::run::local_backend::enable_firebase(&mut p, "demo-mytesta");
        let fetched = session.fetch_at(&google.base, &p, "demo-connect").unwrap();
        assert!(fetched.missing.is_empty(), "{:?}", fetched.missing);
        assert_eq!(fetched.platforms(), ["Android", "iOS", "Web"]);
        assert_eq!(google.count("POST", "/v1beta1/projects/demo-connect/iosApps?bundleId="), 1, "the iOS app is created");
        assert_eq!(google.count("GET", "/v1beta1/operations/create-ios"), 2, "the operation is awaited");
        apply(&mut p, &fetched);
        assert!(!crate::run::local_backend::firebase(&p), "the local backend gives way");
        assert_eq!(firebase::PROJECT_ID.or(&p, ""), "demo-connect");
        assert_eq!(firebase::PROJECT_NAME.or(&p, ""), "Demo Connect");
        assert_eq!(firebase::STORAGE_BUCKET.or(&p, ""), "demo-connect.firebasestorage.app", "the bucket survives the options");
        assert_eq!(firebase::ANDROID_JSON.get(&p), GOOGLE_SERVICES);
        assert_eq!(firebase::IOS_PLIST.get(&p), PLIST);
        assert!(export::ready(&p) && firebase::ENABLED.on(&p));

        let kept = session.keep().unwrap();
        let (refresh, email) = parse_stored(&kept).unwrap();
        assert_eq!((refresh.as_str(), email.as_str()), ("refresh-1", "ada@example.com"));
        assert_eq!(client.access_token(&refresh).unwrap(), "access-2");
        assert_eq!(client.access_token(&refresh).unwrap(), "access-2");
        assert_eq!(google.count("POST", "/token"), 2, "the access token is kept in memory");
        assert_eq!(client.refresh("revoked").unwrap_err().key, API);
    }

    #[test]
    fn changing_project_replaces_the_whole_configuration() {
        let google = mock::google(true);
        let session = google.client().refresh("refresh-1").unwrap();
        let mut p = project();
        p.package_name = "com.mycompany.mytesta".into();
        let fetched = session.fetch_at(&google.base, &p, "demo-connect").unwrap();
        apply(&mut p, &fetched);
        firebase::ANDROID_CONFIG.set(&mut p, "/old/google-services.json");
        let other = session.fetch_at(&google.base, &p, "other-one").unwrap();
        apply(&mut p, &other);
        assert_eq!(firebase::PROJECT_ID.or(&p, ""), "other-one");
        assert_eq!(firebase::STORAGE_BUCKET.or(&p, ""), "other-one.firebasestorage.app");
        assert!(firebase::ANDROID_CONFIG.is_blank(&p));
        assert_eq!(export::options(&p)["web"]["projectId"], "other-one");
        assert!(export::ready(&p));
    }

    #[test]
    fn a_new_project_is_created_then_given_firebase() {
        let google = mock::google(true);
        let session = Session::from_token("access-1");
        let created = session.create_project_at(&google.base, &google.base, "My Shop App", "a1b2c3").unwrap();
        assert_eq!(created, FirebaseProject { id: "my-shop-app-a1b2c3".into(), name: "My Shop App".into() });
        assert_eq!(google.count("POST", "/v1/projects"), 1);
        assert_eq!(google.count("POST", "/v1beta1/projects/my-shop-app-a1b2c3:addFirebase"), 1);
        assert_eq!(google.count("GET", "/v1beta1/operations/add-firebase"), 1);
        assert_eq!(session.create_project_at(&google.base, &google.base, "ab", "x").unwrap_err(), Failure::new(PROJECT_NAME));
        assert_eq!(new_project_id("2048 game", "zz9"), "app-2048-game-zz9");
        assert!(new_project_id("A very long project name that goes on", "abcdef").len() <= 30);
    }

    #[test]
    fn a_fetched_configuration_fills_the_project_like_the_manual_files() {
        let mut p = project();
        let android = export::parse_google_services(GOOGLE_SERVICES, &p.package_name).unwrap();
        let ios = export::parse_service_plist(PLIST).unwrap();
        let web = web_fields(&json!({"sdkConfig": "{\"apiKey\":\"AIzaWeb\",\"authDomain\":\"demo-connect.firebaseapp.com\",\"projectId\":\"demo-connect\",\"messagingSenderId\":\"123456789012\",\"appId\":\"1:123456789012:web:9\"}"})).unwrap();
        let fetched = Fetched { project_id: "demo-connect".into(), project_name: "Demo".into(), storage_bucket: "demo-connect.firebasestorage.app".into(),
            android: Some((GOOGLE_SERVICES.into(), android)), ios: Some((PLIST.into(), ios)), web: Some(web), missing: vec![] };
        assert_eq!(fetched.platforms(), ["Android", "iOS", "Web"]);
        apply(&mut p, &fetched);
        assert!(firebase::ENABLED.on(&p) && firebase::PROJECT_ID.or(&p, "") == "demo-connect");
        let options = export::options(&p);
        assert_eq!(options.get("android").unwrap().get("apiKey").unwrap(), "AIzaAndroid");
        assert_eq!(options.get("ios").unwrap().get("apiKey").unwrap(), "AIzaIos");
        assert_eq!(options.get("web").unwrap().get("apiKey").unwrap(), "AIzaWeb");
        assert!(export::connected(&p));
    }

    #[test]
    fn web_configuration_accepts_an_object_and_rejects_an_incomplete_one() {
        assert_eq!(web_fields(&json!({"apiKey":"a","authDomain":"b","projectId":"c","messagingSenderId":"d","appId":"e"})).unwrap().len(), 5);
        assert_eq!(web_fields(&json!({"apiKey":"a"})).unwrap_err(), Failure::new(WEB_INCOMPLETE));
    }

    #[test]
    fn a_service_account_session_rejects_anything_else() {
        assert_eq!(Session::from_service_account("pas du json").err().unwrap().key, OTHER);
        assert!(Session::from_service_account("{}").is_err());
    }

    #[test]
    fn errors_are_translation_keys_not_french_text() {
        let source = include_str!("connect.rs");
        let code = source.split("#[cfg(any(test, feature = \"test-support\"))]").next().unwrap();
        for word in ["Connexion Google terminée", "a refusé", "injoignable", "illisible", "introuvable"] {
            assert!(!code.contains(&format!("\"{word}")) && !code.contains(&format!("{word}\"")), "{word}");
        }
        assert!(KEYS.iter().all(|k| k.starts_with("build-setting-firebase-error-")));
    }
}
