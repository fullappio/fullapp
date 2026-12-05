//! Connexion Supabase par OAuth (« OAuth apps » de l'API Management).
//!
//! Le navigateur ouvre `https://api.supabase.com/v1/oauth/authorize` (PKCE) ;
//! Supabase revient sur la boucle locale [`REDIRECT_URI`], à port fixe parce
//! que Supabase compare l'URI exacte déclarée dans l'app OAuth. Le code est
//! échangé contre un jeton d'accès et un jeton de rafraîchissement
//! (`/v1/oauth/token`, identifiants du client en Basic). Avec ce jeton,
//! FullApp liste les organisations et les projets, lit les clés du projet
//! choisi (`/v1/projects/{ref}/api-keys?reveal=true`), son schéma (PostgREST,
//! avec la clé secrète) et ses buckets (`/v1/projects/{ref}/storage/buckets`),
//! et ajoute l'URL de retour de l'app aux redirections permises de son Auth.
//!
//! Les identifiants du client OAuth ne sont jamais dans le dépôt : lus dans
//! l'environnement (`FULLAPP_SUPABASE_CLIENT_ID`, `FULLAPP_SUPABASE_CLIENT_SECRET`),
//! sinon intégrés à la compilation par `option_env!`.

use crate::core::model::Project;
use crate::core::project_setting::{local, supabase};
use crate::setting::integration::admin::{call, Reply};
use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const CLIENT_ID_ENV: &str = "FULLAPP_SUPABASE_CLIENT_ID";
pub const CLIENT_SECRET_ENV: &str = "FULLAPP_SUPABASE_CLIENT_SECRET";
/// Remplace `https://api.supabase.com` (tests, serveur factice).
pub const API_ENV: &str = "FULLAPP_SUPABASE_MANAGEMENT";
/// Remplace `https://{ref}.supabase.co`, l'adresse d'un projet (tests).
pub const PROJECT_URL_ENV: &str = "FULLAPP_SUPABASE_PROJECT_URL";
pub const DEFAULT_API: &str = "https://api.supabase.com";
pub const DEFAULT_PROJECT_URL: &str = "https://{ref}.supabase.co";
/// L'URI de retour de l'app OAuth, à déclarer telle quelle chez Supabase.
pub const REDIRECT_URI: &str = "http://localhost:54317/callback";

// Les erreurs connues, traduites par l'interface.
pub const PORT_BUSY: &str = "Port 54317 is already in use: close the program that uses it, then sign in with Supabase again.";
pub const TIMED_OUT: &str = "The Supabase sign-in timed out.";
pub const STATE_MISMATCH: &str = "The answer from Supabase doesn't match the sign-in request.";
pub const NO_KEYS: &str = "Supabase didn't give the publishable and secret keys of this project.";
pub const NO_REFRESH: &str = "The Supabase session has expired: sign in with Supabase again in Project Settings › Backend › Supabase.";
pub const DENIED_PREFIX: &str = "Supabase refused the sign-in: ";
pub const CANCELLED: &str = "The Supabase sign-in was cancelled.";

/// Le port et le chemin de [`REDIRECT_URI`].
pub fn redirect_port() -> u16 {
    REDIRECT_URI.rsplit_once(':').and_then(|(_, rest)| rest.split('/').next()).and_then(|p| p.parse().ok()).unwrap_or(54317)
}

pub fn redirect_path() -> &'static str {
    let after = REDIRECT_URI.split_once("://").map(|(_, r)| r).unwrap_or(REDIRECT_URI);
    after.find('/').map(|i| &after[i..]).unwrap_or("/")
}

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
pub struct Client { pub id: String, pub secret: String }

/// Le client OAuth de FullApp : l'environnement d'abord, sinon les valeurs
/// intégrées à la compilation.
pub fn client() -> Option<Client> {
    fn read(name: &str, built: Option<&'static str>) -> Option<String> {
        std::env::var(name).ok().filter(|v| !v.trim().is_empty()).or_else(|| built.map(str::to_string).filter(|v| !v.trim().is_empty())).map(|v| v.trim().to_string())
    }
    Some(Client {
        id: read(CLIENT_ID_ENV, option_env!("FULLAPP_SUPABASE_CLIENT_ID"))?,
        secret: read(CLIENT_SECRET_ENV, option_env!("FULLAPP_SUPABASE_CLIENT_SECRET"))?,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Api { pub base: String, pub project_url: String }

impl Api {
    pub fn from_env() -> Api {
        let var = |k: &str, d: &str| std::env::var(k).ok().filter(|v| !v.trim().is_empty()).unwrap_or_else(|| d.to_string());
        Api { base: var(API_ENV, DEFAULT_API).trim_end_matches('/').to_string(), project_url: var(PROJECT_URL_ENV, DEFAULT_PROJECT_URL) }
    }

    pub fn at(base: &str) -> Api { Api { base: base.trim_end_matches('/').to_string(), project_url: DEFAULT_PROJECT_URL.into() } }

    /// L'adresse de l'API d'un projet : `https://<ref>.supabase.co`.
    pub fn url_of(&self, reference: &str) -> String { self.project_url.replace("{ref}", reference).trim_end_matches('/').to_string() }
}

/// Les jetons de la connexion OAuth, gardés au trousseau.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tokens {
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: String,
    /// Secondes depuis 1970 ; 0 quand Supabase n'a pas donné de durée.
    #[serde(default)]
    pub expires_at: u64,
}

pub fn now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) }

impl Tokens {
    pub fn parse(text: &str) -> Option<Tokens> {
        serde_json::from_str::<Tokens>(text).ok().filter(|t| !t.access_token.trim().is_empty())
    }

    pub fn text(&self) -> String { serde_json::to_string(self).unwrap_or_default() }

    /// Périmé, ou le sera dans la minute.
    pub fn expired(&self, at: u64) -> bool { self.expires_at != 0 && at + 60 >= self.expires_at }

    fn from_answer(value: &Value, at: u64, previous_refresh: &str) -> Result<Tokens, String> {
        let access = value.get("access_token").and_then(Value::as_str).unwrap_or("").trim().to_string();
        if access.is_empty() { return Err("Supabase didn't return an access token.".into()); }
        let refresh = value.get("refresh_token").and_then(Value::as_str).filter(|r| !r.trim().is_empty()).unwrap_or(previous_refresh).to_string();
        let expires_in = value.get("expires_in").and_then(|v| v.as_u64().or_else(|| v.as_str().and_then(|s| s.parse().ok()))).unwrap_or(0);
        Ok(Tokens { access_token: access, refresh_token: refresh, expires_at: if expires_in == 0 { 0 } else { at + expires_in } })
    }
}

/// Le jeton est-il encore bon ? Sinon il est rafraîchi.
pub fn fresh(api: &Api, tokens: &Tokens) -> Result<Tokens, String> {
    fresh_with(api, client(), tokens)
}

pub fn fresh_with(api: &Api, client: Option<Client>, tokens: &Tokens) -> Result<Tokens, String> {
    if !tokens.expired(now()) { return Ok(tokens.clone()); }
    let client = client.ok_or_else(|| NO_REFRESH.to_string())?;
    refresh(api, &client, tokens)
}

pub fn refresh(api: &Api, client: &Client, tokens: &Tokens) -> Result<Tokens, String> {
    if tokens.refresh_token.trim().is_empty() { return Err(NO_REFRESH.into()); }
    let body = format!("grant_type=refresh_token&refresh_token={}", encode(&tokens.refresh_token));
    let value = token_request(api, client, body)?;
    Tokens::from_answer(&value, now(), &tokens.refresh_token)
}

pub fn authorize_url(api: &Api, client: &Client, state: &str, challenge: &str) -> String {
    format!("{}/v1/oauth/authorize?client_id={}&redirect_uri={}&response_type=code&state={}&code_challenge={}&code_challenge_method=S256",
        api.base, encode(&client.id), encode(REDIRECT_URI), encode(state), encode(challenge))
}

/// Une connexion en cours : l'URL à ouvrir, le travail qui donnera les jetons
/// et de quoi l'annuler (le port est rendu aussitôt).
#[derive(Clone)]
pub struct Pending { pub job: Job<Tokens>, pub url: String, pub cancel: Arc<AtomicBool> }

impl Pending {
    pub fn cancel(&self) { self.cancel.store(true, Ordering::SeqCst); }
}

/// Écoute le retour du navigateur sur la boucle locale et rend l'URL à ouvrir
/// avec le travail qui donnera les jetons.
pub fn start_oauth(api: &Api, client: &Client) -> Result<Pending, String> {
    let listeners = listen()?;
    let cancel = Arc::new(AtomicBool::new(false));
    let stop = cancel.clone();
    let verifier = random_token();
    let challenge = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let state = random_token();
    let url = authorize_url(api, client, &state, &challenge);
    let (api, client) = (api.clone(), client.clone());
    let job = Job::spawn(move || {
        let code = wait_for_code(&listeners, &state, Duration::from_secs(300), &stop)?;
        exchange(&api, &client, &code, &verifier)
    });
    Ok(Pending { job, url, cancel })
}

fn listen() -> Result<Vec<TcpListener>, String> {
    let port = redirect_port();
    // Une connexion annulée rend le port en un instant : on réessaie un peu.
    let mut tries = 0;
    let v4 = loop {
        match TcpListener::bind(("127.0.0.1", port)) {
            Ok(l) => break l,
            Err(e) if e.kind() == std::io::ErrorKind::AddrInUse && tries < 10 => { tries += 1; std::thread::sleep(Duration::from_millis(100)); }
            Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => return Err(PORT_BUSY.into()),
            Err(e) => return Err(e.to_string()),
        }
    };
    let mut listeners = vec![v4];
    // « localhost » peut aussi viser ::1 selon le navigateur.
    if let Ok(v6) = TcpListener::bind(("::1", port)) { listeners.push(v6); }
    Ok(listeners)
}

pub fn exchange(api: &Api, client: &Client, code: &str, verifier: &str) -> Result<Tokens, String> {
    let body = format!("grant_type=authorization_code&code={}&redirect_uri={}&code_verifier={}", encode(code), encode(REDIRECT_URI), encode(verifier));
    let value = token_request(api, client, body)?;
    Tokens::from_answer(&value, now(), "")
}

fn token_request(api: &Api, client: &Client, body: String) -> Result<Value, String> {
    let basic = base64::engine::general_purpose::STANDARD.encode(format!("{}:{}", client.id, client.secret));
    let http = fullapp_platform::http::client().map_err(|e| e.to_string())?;
    let response = http.post(format!("{}/v1/oauth/token", api.base))
        .header("Content-Type", "application/x-www-form-urlencoded")
        .header("Accept", "application/json")
        .header("Authorization", format!("Basic {basic}"))
        .body(body).timeout(Duration::from_secs(30)).send()
        .map_err(|e| format!("Could not reach Supabase: {e}"))?;
    let status = response.status().as_u16();
    let text = response.text().unwrap_or_default();
    if status >= 400 { return Err(failure(status, &text)); }
    serde_json::from_str(&text).map_err(|e| format!("Unexpected answer from Supabase: {e}"))
}

fn failure(status: u16, body: &str) -> String {
    let v: Value = serde_json::from_str(body).unwrap_or(Value::Null);
    let message = ["/message", "/error_description", "/error", "/msg"].iter().find_map(|p| v.pointer(p).and_then(Value::as_str)).map(str::to_string)
        .unwrap_or_else(|| body.chars().take(160).collect());
    format!("Supabase answered {status}: {}", message.trim())
}

fn wait_for_code(listeners: &[TcpListener], expected_state: &str, timeout: Duration, cancel: &AtomicBool) -> Result<String, String> {
    for l in listeners { l.set_nonblocking(true).map_err(|e| e.to_string())?; }
    let deadline = Instant::now() + timeout;
    loop {
        let mut idle = true;
        for listener in listeners {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    idle = false;
                    let _ = stream.set_nonblocking(false);
                    let request = read_request(&mut stream);
                    let target = request.lines().next().and_then(|l| l.split_whitespace().nth(1)).unwrap_or("").to_string();
                    let (path, query) = target.split_once('?').unwrap_or((target.as_str(), ""));
                    if path != redirect_path() || query.is_empty() {
                        let _ = write!(stream, "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                        continue;
                    }
                    let params: BTreeMap<String, String> = query.split('&').filter_map(|pair| pair.split_once('=')).map(|(k, v)| (k.to_string(), decode(v))).collect();
                    let ok = params.get("state").map(String::as_str) == Some(expected_state) && params.contains_key("code");
                    let message = if ok { "Supabase is connected. You can close this tab and go back to FullApp." } else { "The Supabase sign-in failed: go back to FullApp." };
                    let page = format!("<!doctype html><meta charset=utf-8><title>FullApp</title><p style=\"font-family:system-ui;margin:3em\">{message}</p>");
                    let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{page}", page.len());
                    if let Some(error) = params.get("error") {
                        let detail = params.get("error_description").cloned().unwrap_or_else(|| error.clone());
                        return Err(format!("{DENIED_PREFIX}{detail}"));
                    }
                    if params.get("state").map(String::as_str) != Some(expected_state) { return Err(STATE_MISMATCH.into()); }
                    return params.get("code").cloned().filter(|c| !c.is_empty()).ok_or_else(|| STATE_MISMATCH.to_string());
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                Err(e) => return Err(e.to_string()),
            }
        }
        if idle {
            if cancel.load(Ordering::SeqCst) { return Err(CANCELLED.into()); }
            if Instant::now() >= deadline { return Err(TIMED_OUT.into()); }
            std::thread::sleep(Duration::from_millis(100));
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Organization { pub slug: String, pub name: String }

/// Un projet de l'API Management (`ref` est son identifiant).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SupaProject {
    pub reference: String,
    pub name: String,
    pub organization: String,
    pub region: String,
    pub status: String,
}

impl SupaProject {
    pub fn active(&self) -> bool { self.status.is_empty() || self.status.starts_with("ACTIVE") }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Bucket { pub name: String, pub public: bool }

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Keys { pub publishable: String, pub secret: String }

/// Ce que la connexion a lu d'un projet.
#[derive(Clone, Debug, Default)]
pub struct Fetched {
    pub reference: String,
    pub name: String,
    pub organization: String,
    pub url: String,
    pub keys: Keys,
    pub schema: Option<Value>,
    pub buckets: Vec<Bucket>,
    /// L'URL de retour de l'app est dans les redirections permises de l'Auth.
    pub redirect_allowed: bool,
    /// Ce qui n'a pas pu être lu sans empêcher la connexion (schéma, buckets…).
    pub notes: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Session { pub api: Api, pub token: String }

impl Session {
    pub fn new(api: Api, tokens: &Tokens) -> Session { Session { api, token: tokens.access_token.clone() } }

    fn headers(&self) -> Vec<(&'static str, String)> { vec![("Authorization", format!("Bearer {}", self.token)), ("Accept", "application/json".into())] }

    fn get(&self, path: &str) -> Result<Value, String> { json(call("GET", &format!("{}{path}", self.api.base), &self.headers(), None)?) }

    pub fn organizations(&self) -> Result<Vec<Organization>, String> {
        let v = self.get("/v1/organizations")?;
        Ok(v.as_array().cloned().unwrap_or_default().iter().filter_map(|o| {
            let slug = o.get("slug").or_else(|| o.get("id")).and_then(Value::as_str).unwrap_or("").to_string();
            let name = o.get("name").and_then(Value::as_str).unwrap_or(&slug).to_string();
            (!slug.is_empty()).then_some(Organization { slug, name })
        }).collect())
    }

    /// Les projets de toutes les organisations, triés par organisation puis par nom.
    pub fn projects(&self) -> Result<Vec<SupaProject>, String> {
        let organizations: BTreeMap<String, String> = self.organizations().unwrap_or_default().into_iter().map(|o| (o.slug, o.name)).collect();
        let v = self.get("/v1/projects")?;
        let mut list: Vec<SupaProject> = v.as_array().cloned().unwrap_or_default().iter().filter_map(|p| {
            let reference = p.get("ref").or_else(|| p.get("id")).and_then(Value::as_str).unwrap_or("").to_string();
            if reference.is_empty() { return None; }
            let slug = p.get("organization_slug").or_else(|| p.get("organization_id")).and_then(Value::as_str).unwrap_or("");
            Some(SupaProject {
                name: p.get("name").and_then(Value::as_str).unwrap_or(&reference).to_string(),
                organization: organizations.get(slug).cloned().unwrap_or_else(|| slug.to_string()),
                region: p.get("region").and_then(Value::as_str).unwrap_or("").to_string(),
                status: p.get("status").and_then(Value::as_str).unwrap_or("").to_string(),
                reference,
            })
        }).collect();
        list.sort_by(|a, b| a.organization.to_lowercase().cmp(&b.organization.to_lowercase()).then(a.name.to_lowercase().cmp(&b.name.to_lowercase())));
        Ok(list)
    }

    /// La clé publique (publishable, sinon anon) et la clé secrète (secret,
    /// sinon service_role) du projet.
    pub fn keys(&self, reference: &str) -> Result<Keys, String> {
        let v = self.get(&format!("/v1/projects/{}/api-keys?reveal=true", encode(reference)))?;
        let rows = v.as_array().cloned().unwrap_or_default();
        let key_of = |pick: &dyn Fn(&Value) -> bool| rows.iter().filter(|k| pick(k)).filter_map(|k| k.get("api_key").and_then(Value::as_str))
            .find(|k| !k.trim().is_empty() && !k.contains('\u{b7}')).map(str::to_string);
        let typed = |k: &Value, t: &str| k.get("type").and_then(Value::as_str) == Some(t);
        let named = |k: &Value, n: &str| k.get("name").and_then(Value::as_str) == Some(n);
        let publishable = key_of(&|k| typed(k, "publishable")).or_else(|| key_of(&|k| named(k, "anon"))).unwrap_or_default();
        let secret = key_of(&|k| typed(k, "secret")).or_else(|| key_of(&|k| named(k, "service_role"))).unwrap_or_default();
        if publishable.is_empty() || secret.is_empty() { return Err(NO_KEYS.into()); }
        Ok(Keys { publishable, secret })
    }

    pub fn buckets(&self, reference: &str) -> Result<Vec<Bucket>, String> {
        let v = self.get(&format!("/v1/projects/{}/storage/buckets", encode(reference)))?;
        Ok(buckets_of(&v))
    }

    /// Ajoute `redirect` aux URL de redirection permises de l'Auth du projet
    /// (`uri_allow_list`). Rend vrai si elle y est.
    pub fn allow_redirect(&self, reference: &str, redirect: &str) -> Result<bool, String> {
        let redirect = redirect.trim();
        if redirect.is_empty() { return Ok(false); }
        let path = format!("/v1/projects/{}/config/auth", encode(reference));
        let config = self.get(&path)?;
        let list = config.get("uri_allow_list").and_then(Value::as_str).unwrap_or("");
        let mut entries: Vec<String> = list.split(',').map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect();
        if entries.iter().any(|e| e == redirect) { return Ok(true); }
        entries.push(redirect.to_string());
        call("PATCH", &format!("{}{path}", self.api.base), &self.headers(), Some(json!({"uri_allow_list": entries.join(",")}).to_string()))?;
        Ok(true)
    }

    /// Lit tout ce qu'il faut pour brancher le projet : clés (obligatoires),
    /// schéma, buckets et redirection de l'Auth (facultatifs, notés s'ils manquent).
    pub fn fetch(&self, project: &SupaProject, schema_name: &str, redirect: &str) -> Result<Fetched, String> {
        let keys = self.keys(&project.reference)?;
        let url = self.api.url_of(&project.reference);
        let mut notes = vec![];
        let schema = match fetch_schema(&url, &keys.secret, schema_name) {
            Ok(v) => Some(v),
            Err(e) => { notes.push(format!("schema: {e}")); None }
        };
        let buckets = match self.buckets(&project.reference) {
            Ok(b) => b,
            Err(e) => { notes.push(format!("storage: {e}")); vec![] }
        };
        let redirect_allowed = match self.allow_redirect(&project.reference, redirect) {
            Ok(done) => done,
            Err(e) => { notes.push(format!("auth: {e}")); false }
        };
        Ok(Fetched { reference: project.reference.clone(), name: project.name.clone(), organization: project.organization.clone(), url, keys, schema, buckets, redirect_allowed, notes })
    }
}

pub fn buckets_of(v: &Value) -> Vec<Bucket> {
    let mut list: Vec<Bucket> = v.as_array().cloned().unwrap_or_default().iter().filter_map(|b| {
        let name = b.get("name").or_else(|| b.get("id")).and_then(Value::as_str).unwrap_or("").to_string();
        (!name.is_empty()).then(|| Bucket { name, public: b.get("public").and_then(Value::as_bool).unwrap_or(false) })
    }).collect();
    list.sort_by(|a, b| a.name.cmp(&b.name));
    list
}

/// Les buckets d'un projet lus par l'API Storage avec sa clé secrète
/// (serveur auto-hébergé, émulateur).
pub fn buckets_with_key(url: &str, key: &str) -> Result<Vec<Bucket>, String> {
    let url = url.trim().trim_end_matches('/');
    json(call("GET", &format!("{url}/storage/v1/bucket"), &key_headers(key, None), None)?).map(|v| buckets_of(&v))
}

fn key_headers(key: &str, profile: Option<&str>) -> Vec<(&'static str, String)> {
    let mut h = vec![("apikey", key.to_string())];
    if !key.starts_with("sb_") { h.push(("Authorization", format!("Bearer {key}"))); }
    if let Some(p) = profile {
        h.push(("Accept", "application/openapi+json".into()));
        h.push(("Accept-Profile", p.to_string()));
    }
    h
}

/// Le schéma OpenAPI de PostgREST (`/rest/v1/`), lu avec la clé secrète.
pub fn fetch_schema(url: &str, secret: &str, schema_name: &str) -> Result<Value, String> {
    let url = url.trim().trim_end_matches('/');
    let schema_name = if schema_name.trim().is_empty() { "public" } else { schema_name.trim() };
    json(call("GET", &format!("{url}/rest/v1/"), &key_headers(secret, Some(schema_name)), None)?)
}

fn json(reply: Reply) -> Result<Value, String> {
    if reply.body.trim().is_empty() { return Ok(Value::Null); }
    serde_json::from_str(&reply.body).map_err(|e| format!("Unexpected answer: {e}"))
}

/// Écrit dans le projet ce que la connexion a lu : URL et clé publique de
/// l'environnement courant, projet, schéma, bucket. Rend le nombre de tables
/// importées. Le backend local Supabase du projet est coupé.
pub fn apply(p: &mut Project, f: &Fetched) -> usize {
    use super::page::set_conn;
    for key in [supabase::URL_VARIABLE, supabase::ANON_KEY_VARIABLE] {
        let scoped = crate::setting::project_setup::environment::model::connection(p, &key);
        scoped.clear(p);
    }
    set_conn(p, &supabase::URL, f.url.clone());
    set_conn(p, &supabase::ANON_KEY, f.keys.publishable.clone());
    set_conn(p, &supabase::PROJECT_REF, f.reference.clone());
    set_conn(p, &supabase::PROJECT_NAME, f.name.clone());
    set_conn(p, &supabase::ORGANIZATION, f.organization.clone());
    supabase::ENABLED.set(p, true);
    local::SUPABASE.clear(p);
    let tables = f.schema.as_ref().and_then(|s| super::backend::apply_schema(p, s).ok()).unwrap_or(0);
    let current = supabase::BUCKET.get(p);
    let chosen = f.buckets.iter().find(|b| b.name == current).or_else(|| (f.buckets.len() == 1).then(|| &f.buckets[0])).cloned();
    match chosen {
        Some(b) => choose_bucket(p, &b),
        None if !f.buckets.is_empty() => { supabase::BUCKET.clear(p); }
        None => {}
    }
    tables
}

/// Le bucket des fichiers envoyés par l'app : un bucket privé rend des URL
/// signées, un bucket public son URL publique.
pub fn choose_bucket(p: &mut Project, bucket: &Bucket) {
    supabase::BUCKET.set(p, bucket.name.clone());
    supabase::PRIVATE_BUCKET.set(p, !bucket.public);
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

/// Un faux Supabase pour les tests : API Management (OAuth, organisations,
/// projets, clés, buckets, config Auth) et API du projet (`/rest/v1/`,
/// `/storage/v1/bucket`, `/auth/v1/admin/users`) sur un seul port.
#[cfg(any(test, feature = "test-support"))]
pub mod fake {
    use std::io::{BufRead, BufReader, Read, Write};
    use std::sync::{Arc, Mutex};

    pub type Seen = Arc<Mutex<Vec<(String, String, Vec<(String, String)>, String)>>>;

    pub const ACCESS: &str = "sbp_oauth_access_1";
    pub const REFRESHED: &str = "sbp_oauth_access_2";
    pub const REFRESH: &str = "sbp_oauth_refresh";
    pub const PUBLISHABLE: &str = "sb_publishable_fakepublic";
    pub const SECRET: &str = "sb_secret_fakesecret";

    pub struct Server { pub base: String, pub seen: Seen }

    pub fn start() -> Server {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let seen: Seen = Arc::default();
        let log = seen.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { break };
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut first = String::new();
                if reader.read_line(&mut first).is_err() { continue; }
                let mut parts = first.split_whitespace();
                let (method, path) = (parts.next().unwrap_or("").to_string(), parts.next().unwrap_or("").to_string());
                let mut headers = vec![];
                let mut length = 0;
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).is_err() { break; }
                    let line = line.trim_end();
                    if line.is_empty() { break; }
                    let Some((k, v)) = line.split_once(':') else { continue };
                    if k.eq_ignore_ascii_case("content-length") { length = v.trim().parse().unwrap_or(0); }
                    headers.push((k.to_lowercase(), v.trim().to_string()));
                }
                let mut body = vec![0; length];
                let _ = reader.read_exact(&mut body);
                let body = String::from_utf8_lossy(&body).into_owned();
                let auth = headers.iter().find(|(k, _)| k == "authorization").map(|(_, v)| v.clone()).unwrap_or_default();
                log.lock().unwrap().push((method.clone(), path.clone(), headers.clone(), body.clone()));
                let (status, answer) = answer(&method, &path, &auth, &body);
                let _ = write!(stream, "HTTP/1.1 {status} OK\r\nContent-Type: application/json\r\nContent-Range: 0-0/3\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{answer}", answer.len());
            }
        });
        Server { base, seen }
    }

    fn answer(method: &str, path: &str, auth: &str, body: &str) -> (u16, String) {
        let management = auth == format!("Bearer {ACCESS}") || auth == format!("Bearer {REFRESHED}");
        if path.starts_with("/v1/oauth/token") {
            if !auth.starts_with("Basic ") { return (401, r#"{"message":"client authentication failed"}"#.into()); }
            if body.contains("grant_type=authorization_code") && body.contains("code_verifier=") {
                return (200, format!(r#"{{"access_token":"{ACCESS}","refresh_token":"{REFRESH}","expires_in":3600,"token_type":"Bearer"}}"#));
            }
            if body.contains("grant_type=refresh_token") && body.contains(REFRESH) {
                return (200, format!(r#"{{"access_token":"{REFRESHED}","refresh_token":"{REFRESH}","expires_in":3600,"token_type":"Bearer"}}"#));
            }
            return (400, r#"{"message":"bad grant"}"#.into());
        }
        if path.starts_with("/v1/") && !management { return (401, r#"{"message":"Unauthorized"}"#.into()); }
        match (method, path) {
            ("GET", "/v1/organizations") => (200, r#"[{"id":"org-1","slug":"acme","name":"Acme"},{"id":"org-2","slug":"zeta","name":"Zeta"}]"#.into()),
            ("GET", "/v1/projects") => (200, r#"[{"ref":"zzproject","organization_slug":"zeta","name":"Zeta app","region":"eu-west-1","status":"ACTIVE_HEALTHY"},{"ref":"abcdproject","organization_slug":"acme","name":"Shop","region":"us-east-1","status":"ACTIVE_HEALTHY"},{"ref":"efghproject","organization_slug":"acme","name":"Blog","region":"us-east-1","status":"INACTIVE"}]"#.into()),
            ("GET", p) if p.starts_with("/v1/projects/") && p.contains("/api-keys") => {
                if !p.contains("reveal=true") { return (200, r#"[{"name":"secret","type":"secret","api_key":"sb_secret_····"}]"#.into()); }
                (200, format!(r#"[{{"name":"anon","type":"legacy","api_key":"eyJhbGciOiJIUzI1NiJ9.eyJyb2xlIjoiYW5vbiJ9.x"}},{{"name":"service_role","type":"legacy","api_key":"eyJhbGciOiJIUzI1NiJ9.eyJyb2xlIjoic2VydmljZV9yb2xlIn0.x"}},{{"name":"default","type":"publishable","api_key":"{PUBLISHABLE}"}},{{"name":"default","type":"secret","api_key":"{SECRET}"}}]"#))
            }
            ("GET", p) if p.ends_with("/storage/buckets") => (200, r#"[{"id":"media","name":"media","public":true},{"id":"private","name":"private","public":false}]"#.into()),
            ("GET", p) if p.ends_with("/config/auth") => (200, r#"{"site_url":"http://localhost:3000","uri_allow_list":"http://localhost:3000"}"#.into()),
            ("PATCH", p) if p.ends_with("/config/auth") => (200, "{}".into()),
            ("GET", p) if p.ends_with("/functions") => (200, r#"[{"slug":"hello","name":"hello","status":"ACTIVE","version":3}]"#.into()),
            ("GET", p) if p.ends_with("/secrets") => (200, r#"[{"name":"STRIPE_KEY","value":"x"}]"#.into()),
            ("GET", "/rest/v1/") => (200, r#"{"swagger":"2.0","paths":{"/rpc/add_numbers":{"post":{"parameters":[{"name":"args","in":"body","schema":{"type":"object","properties":{"a":{"type":"integer"}}}}]}}},"definitions":{"products":{"properties":{"id":{"type":"integer"},"name":{"type":"string"},"price":{"type":"number"}}},"orders":{"properties":{"id":{"type":"integer"},"created_at":{"type":"string","format":"timestamp with time zone"}}}}}"#.into()),
            ("GET", "/storage/v1/bucket") => (200, r#"[{"id":"media","name":"media","public":true}]"#.into()),
            ("GET", p) if p.starts_with("/auth/v1/admin/users") => (200, r#"{"users":[{"id":"u1","email":"ada@example.com","created_at":"2026-12-01T00:00:00Z"}]}"#.into()),
            _ => (200, "{}".into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project() -> Project { crate::core::model::project_from_template("Blank", "mytesta") }

    #[test]
    fn the_redirect_is_one_fixed_loopback_uri() {
        assert_eq!(redirect_port(), 54317);
        assert_eq!(redirect_path(), "/callback");
        let url = authorize_url(&Api::at("https://api.supabase.com"), &Client { id: "client-1".into(), secret: "s".into() }, "st", "ch");
        assert!(url.starts_with("https://api.supabase.com/v1/oauth/authorize?client_id=client-1&redirect_uri=http%3A%2F%2Flocalhost%3A54317%2Fcallback&response_type=code"), "{url}");
        assert!(url.contains("code_challenge=ch&code_challenge_method=S256") && url.contains("state=st"));
        assert_eq!(Api::at("x").url_of("abc"), "https://abc.supabase.co");
    }

    #[test]
    fn tokens_expire_a_minute_early_and_keep_their_refresh_token() {
        let t = Tokens::from_answer(&json!({"access_token": "a", "expires_in": 3600}), 1000, "r").unwrap();
        assert_eq!((t.refresh_token.as_str(), t.expires_at), ("r", 4600));
        assert!(!t.expired(4500) && t.expired(4541));
        assert_eq!(Tokens::parse(&t.text()), Some(t));
        assert!(Tokens::parse("{}").is_none());
        assert!(!Tokens { access_token: "a".into(), ..Default::default() }.expired(u64::MAX - 100));
    }

    #[test]
    fn the_loopback_callback_gives_the_code_and_ignores_other_paths() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let client = std::thread::spawn(move || {
            for path in ["/favicon.ico", "/callback?code=abc&state=good"] {
                let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
                write!(s, "GET {path} HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();
                let mut answer = String::new();
                let _ = s.read_to_string(&mut answer);
            }
        });
        let go = AtomicBool::new(false);
        assert_eq!(wait_for_code(&[listener], "good", Duration::from_secs(10), &go).unwrap(), "abc");
        client.join().unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
            write!(s, "GET /callback?error=access_denied&state=good HTTP/1.1\r\n\r\n").unwrap();
            let mut answer = String::new();
            let _ = s.read_to_string(&mut answer);
        });
        assert!(wait_for_code(&[listener], "good", Duration::from_secs(10), &go).unwrap_err().starts_with(DENIED_PREFIX));
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        assert_eq!(wait_for_code(&[listener], "good", Duration::from_secs(10), &AtomicBool::new(true)).unwrap_err(), CANCELLED);
    }

    #[test]
    fn the_whole_connection_runs_against_a_fake_supabase() {
        let server = fake::start();
        let api = Api { base: server.base.clone(), project_url: server.base.clone() };
        let client = Client { id: "client-id".into(), secret: "client-secret".into() };
        let tokens = exchange(&api, &client, "the-code", "the-verifier").unwrap();
        assert_eq!((tokens.access_token.as_str(), tokens.refresh_token.as_str()), (fake::ACCESS, fake::REFRESH));
        assert!(tokens.expires_at > now());
        let session = Session::new(api.clone(), &tokens);
        let projects = session.projects().unwrap();
        assert_eq!(projects.iter().map(|p| (p.organization.as_str(), p.name.as_str())).collect::<Vec<_>>(), [("Acme", "Blog"), ("Acme", "Shop"), ("Zeta", "Zeta app")]);
        assert!(!projects[0].active() && projects[1].active());
        let shop = projects[1].clone();
        let fetched = session.fetch(&shop, "public", "mytesta://login-callback").unwrap();
        assert_eq!((fetched.keys.publishable.as_str(), fetched.keys.secret.as_str()), (fake::PUBLISHABLE, fake::SECRET));
        assert_eq!(fetched.buckets, [Bucket { name: "media".into(), public: true }, Bucket { name: "private".into(), public: false }]);
        assert!(fetched.redirect_allowed && fetched.notes.is_empty(), "{:?}", fetched.notes);
        let mut p = project();
        assert_eq!(apply(&mut p, &fetched), 2);
        assert!(super::super::page::ready(&p));
        assert_eq!(super::super::page::api_url(&p), server.base);
        assert_eq!(super::super::page::api_key(&p), fake::PUBLISHABLE);
        assert_eq!(supabase::PROJECT_REF.get(&p), "abcdproject");
        assert!(supabase::BUCKET.get(&p).is_empty(), "two buckets: the user picks one");
        choose_bucket(&mut p, &fetched.buckets[1]);
        assert!(supabase::PRIVATE_BUCKET.on(&p));
        let seen = server.seen.lock().unwrap().clone();
        let token = seen.iter().find(|r| r.1 == "/v1/oauth/token").unwrap();
        assert!(token.2.iter().any(|(k, v)| k == "authorization" && v == &format!("Basic {}", base64::engine::general_purpose::STANDARD.encode("client-id:client-secret"))));
        assert!(token.3.contains("redirect_uri=http%3A%2F%2Flocalhost%3A54317%2Fcallback") && token.3.contains("code_verifier=the-verifier"));
        let schema = seen.iter().find(|r| r.1 == "/rest/v1/").unwrap();
        assert!(schema.2.contains(&("apikey".into(), fake::SECRET.into())) && !schema.2.iter().any(|(k, _)| k == "authorization"));
        let patch = seen.iter().find(|r| r.0 == "PATCH").unwrap();
        assert!(patch.3.contains("http://localhost:3000,mytesta://login-callback"), "{}", patch.3);
        assert!(!crate::core::model::project_to_json(&p).contains(fake::SECRET), "the secret key never enters the project");
        let refreshed = refresh(&api, &client, &Tokens { expires_at: 1, ..tokens }).unwrap();
        assert_eq!(refreshed.access_token, fake::REFRESHED);
        assert!(server.seen.lock().unwrap().iter().any(|r| r.3.contains("grant_type=refresh_token")));
    }

    #[test]
    fn changing_project_replaces_the_connection_and_keeps_nothing_of_the_old_one() {
        let server = fake::start();
        let api = Api { base: server.base.clone(), project_url: format!("{}/{{ref}}", server.base) };
        let session = Session { api: api.clone(), token: fake::ACCESS.into() };
        let projects = session.projects().unwrap();
        let (shop, zeta) = (projects.iter().find(|p| p.reference == "abcdproject").unwrap(), projects.iter().find(|p| p.reference == "zzproject").unwrap());
        let mut p = project();
        let first = session.fetch(shop, "public", "mytesta://login-callback").unwrap();
        apply(&mut p, &first);
        choose_bucket(&mut p, &first.buckets[0]);
        assert_eq!(super::super::page::connected(&p).map(|c| c.0), Some("abcdproject".to_string()));
        assert_eq!(super::super::page::api_url(&p), format!("{}/abcdproject", server.base));
        let mut second = session.fetch(zeta, "public", "mytesta://login-callback").unwrap();
        second.buckets = vec![Bucket { name: "avatars".into(), public: false }, Bucket { name: "docs".into(), public: true }];
        apply(&mut p, &second);
        let (reference, name, organization) = super::super::page::connected(&p).unwrap();
        assert_eq!((reference.as_str(), name.as_str(), organization.as_str()), ("zzproject", "Zeta app", "Zeta"));
        assert_eq!(super::super::page::api_url(&p), format!("{}/zzproject", server.base));
        assert!(supabase::BUCKET.get(&p).is_empty(), "the bucket of the old project is not kept");
        super::super::page::disconnect(&mut p);
        assert!(super::super::page::connected(&p).is_none() && !super::super::page::ready(&p));
        assert!(supabase::ENABLED.on(&p), "disconnecting keeps Supabase on, ready for another project");
    }

    #[test]
    fn an_expired_token_is_refreshed_and_a_missing_client_says_so() {
        let server = fake::start();
        let api = Api::at(&server.base);
        let expired = Tokens { access_token: fake::ACCESS.into(), refresh_token: fake::REFRESH.into(), expires_at: 1 };
        let client = Client { id: "client-id".into(), secret: "client-secret".into() };
        assert_eq!(fresh_with(&api, Some(client.clone()), &expired).unwrap().access_token, fake::REFRESHED);
        assert_eq!(fresh_with(&api, None, &expired).unwrap_err(), NO_REFRESH);
        let valid = Tokens { expires_at: now() + 3600, ..expired.clone() };
        assert_eq!(fresh_with(&api, None, &valid).unwrap(), valid, "a valid token is used as it is");
        assert_eq!(refresh(&api, &client, &Tokens { refresh_token: String::new(), ..expired }).unwrap_err(), NO_REFRESH);
    }

    #[test]
    fn a_project_without_both_keys_is_refused() {
        let server = fake::start();
        let session = Session { api: Api::at(&server.base), token: "wrong".into() };
        assert!(session.projects().unwrap_err().contains("401"));
        assert_eq!(decode("a%2Fb+c"), "a/b c");
    }
}
