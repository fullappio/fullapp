//! FullApp's own Supabase server for the projects on the local Supabase: what `supabase_flutter` asks of a Supabase
//! project, on the loopback, with nothing to install.
//!
//! - **Auth (GoTrue)**: sign-up (confirmed at once), sign-in with a password, refresh, the user (read and update),
//!   sign-out, password recovery (accepted). The demonstration account (`demo@fullapp.dev`) exists.
//! - **Tables (PostgREST)**: `select` (columns, `*`), the filters `eq neq gt gte lt lte like ilike is in cs cd` (and
//!   `not.`), `or=(…)`, `order`, `limit`, `offset`, `Range`, a single object (`vnd.pgrst.object+json`), insert (one
//!   row or several, upsert), update, delete, `Prefer: return=representation` and `count=exact`; the OpenAPI schema
//!   on `/rest/v1/`. A table the schema doesn't know is created by its first insert.
//! - **Storage**: upload, public and signed downloads.
//! - **Realtime**: the socket the app's `.stream()` joins (Phoenix protocol 1.0.0 and 2.0.0), with the inserts,
//!   updates and deletes of the tables sent to the subscribed channels.
//!
//! The data is kept per project in `<data>/local-backend/supabase/<name>.json` (the files beside it). Row Level
//! Security isn't applied: every row is readable and writable, as the local data is the person's.

use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Data {
    tables: BTreeMap<String, Vec<Map<String, Value>>>,
    users: Vec<User>,
    #[serde(default)]
    seeded: u32,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct User {
    id: String,
    email: String,
    password: String,
    #[serde(default)]
    metadata: Map<String, Value>,
    created_at: String,
}

struct Subscriber {
    sender: mpsc::Sender<String>,
    /// (topic, table, binding id, join ref, protocol 2).
    channels: Vec<(String, String, u64, Value, bool)>,
}

struct State {
    data: Mutex<Data>,
    file: PathBuf,
    files: PathBuf,
    port: u16,
    subscribers: Mutex<Vec<Arc<Mutex<Subscriber>>>>,
    ids: AtomicU64,
}

/// A running server: stops when dropped.
pub struct Server {
    pub port: u16,
    pub url: String,
    stop: Arc<AtomicBool>,
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        // Wakes the accept loop.
        let _ = TcpStream::connect(("127.0.0.1", self.port));
    }
}

pub fn dir() -> PathBuf {
    super::tools::root().join("supabase")
}

fn now() -> String {
    super::seed::date(0.0)
}

fn epoch() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

impl Server {
    /// Starts the server for the project (its data under `name`), its tables filled from `seed` the first time.
    pub fn start(name: &str, seed: BTreeMap<String, Vec<Map<String, Value>>>, accounts: &[(String, String)]) -> Result<Server, String> {
        let dir = dir();
        std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let slug: String = name.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '-' }).collect();
        let file = dir.join(format!("{slug}.json"));
        let mut data: Data = std::fs::read_to_string(&file).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        if data.seeded < super::seed::VERSION {
            for (table, rows) in seed {
                let existing = data.tables.entry(table).or_default();
                if existing.is_empty() {
                    *existing = rows;
                }
            }
            data.seeded = super::seed::VERSION;
        }
        if !data.users.iter().any(|u| u.email == super::DEMO_EMAIL) {
            let mut metadata = Map::new();
            metadata.insert("display_name".into(), json!(super::DEMO_NAME));
            data.users.push(User { id: uuid(1), email: super::DEMO_EMAIL.into(), password: super::DEMO_PASSWORD.into(), metadata, created_at: now() });
        }
        // The template's own sign-in accounts.
        for (i, (email, password)) in accounts.iter().enumerate() {
            if !data.users.iter().any(|u| &u.email == email) {
                data.users.push(User { id: uuid(100 + i as u64), email: email.clone(), password: password.clone(), metadata: Map::new(), created_at: now() });
            }
        }
        let listener = TcpListener::bind(("127.0.0.1", super::SUPABASE_PORT)).or_else(|_| TcpListener::bind(("127.0.0.1", 0))).map_err(|e| format!("The local Supabase couldn't listen: {e}"))?;
        let port = listener.local_addr().map_err(|e| e.to_string())?.port();
        let state = Arc::new(State { data: Mutex::new(data), file, files: dir.join(format!("{slug}-files")), port, subscribers: Mutex::new(vec![]), ids: AtomicU64::new(epoch() % 100_000) });
        state.save();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        std::thread::Builder::new()
            .name("local-supabase".into())
            .spawn(move || {
                for stream in listener.incoming() {
                    if flag.load(Ordering::Relaxed) {
                        break;
                    }
                    let Ok(stream) = stream else { continue };
                    let state = state.clone();
                    std::thread::spawn(move || {
                        let _ = handle(stream, &state);
                    });
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Server { port, url: format!("http://127.0.0.1:{port}"), stop })
    }

    /// The runtime configuration the app reads (`fullapp_backend.json`), Supabase's part.
    pub fn config(&self) -> Value {
        json!({ "url": self.url, "anonKey": super::SUPABASE_ANON_KEY })
    }
}

impl State {
    fn save(&self) {
        if let Ok(data) = self.data.lock() {
            if let Ok(text) = serde_json::to_string(&*data) {
                let _ = std::fs::write(&self.file, text);
            }
        }
    }

    /// Sends a change of `table` to the channels subscribed to it.
    fn broadcast(&self, table: &str, kind: &str, record: &Map<String, Value>, old: &Map<String, Value>) {
        let Ok(subscribers) = self.subscribers.lock() else { return };
        for s in subscribers.iter() {
            let Ok(s) = s.lock() else { continue };
            for (topic, t, id, join_ref, v2) in &s.channels {
                if t != table && t != "*" {
                    continue;
                }
                let columns: Vec<Value> = record.keys().map(|k| json!({ "name": k, "type": "text" })).collect();
                let payload = json!({ "ids": [id], "data": { "type": kind, "schema": "public", "table": table, "commit_timestamp": now(), "errors": null, "columns": columns, "record": record, "old_record": old } });
                let _ = s.sender.send(frame(*v2, join_ref, &Value::Null, topic, "postgres_changes", payload));
            }
        }
    }
}

fn frame(v2: bool, join_ref: &Value, r#ref: &Value, topic: &str, event: &str, payload: Value) -> String {
    if v2 {
        json!([join_ref, r#ref, topic, event, payload]).to_string()
    } else {
        json!({ "topic": topic, "event": event, "payload": payload, "ref": r#ref, "join_ref": join_ref }).to_string()
    }
}

fn uuid(n: u64) -> String {
    use sha2::{Digest, Sha256};
    let h = Sha256::digest(format!("fullapp-local-{n}-{}", epoch()).as_bytes());
    let x: String = h.iter().map(|b| format!("{b:02x}")).collect();
    format!("{}-{}-4{}-a{}-{}", &x[0..8], &x[8..12], &x[13..16], &x[17..20], &x[20..32])
}

fn b64url(bytes: &[u8]) -> String {
    base64(bytes, true)
}

pub fn base64(bytes: &[u8], url: bool) -> String {
    let table: &[u8] = if url { b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_" } else { b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/" };
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let n = (chunk[0] as u32) << 16 | (*chunk.get(1).unwrap_or(&0) as u32) << 8 | *chunk.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(table[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else if !url {
                out.push('=');
            }
        }
    }
    out
}

fn b64url_decode(s: &str) -> Vec<u8> {
    let val = |c: u8| -> u32 {
        match c {
            b'A'..=b'Z' => (c - b'A') as u32,
            b'a'..=b'z' => (c - b'a' + 26) as u32,
            b'0'..=b'9' => (c - b'0' + 52) as u32,
            b'-' | b'+' => 62,
            _ => 63,
        }
    };
    let bytes: Vec<u8> = s.bytes().filter(|c| *c != b'=').collect();
    let mut out = vec![];
    for chunk in bytes.chunks(4) {
        let mut n = 0u32;
        for (i, c) in chunk.iter().enumerate() {
            n |= val(*c) << (18 - 6 * i);
        }
        for i in 0..chunk.len().saturating_sub(1) {
            out.push((n >> (16 - 8 * i) & 255) as u8);
        }
    }
    out
}

/// A session for `user`: an access token (a JWT the app reads its expiry and user from), a refresh token.
fn session(user: &User) -> Value {
    let exp = epoch() + 3600;
    let header = b64url(br#"{"alg":"HS256","typ":"JWT"}"#);
    let claims = json!({ "sub": user.id, "email": user.email, "role": "authenticated", "aud": "authenticated", "exp": exp, "iat": epoch(), "iss": "fullapp-local", "session_id": uuid(exp), "user_metadata": user.metadata, "app_metadata": { "provider": "email", "providers": ["email"] } });
    let token = format!("{header}.{}.{}", b64url(claims.to_string().as_bytes()), b64url(b"fullapp-local-signature"));
    json!({ "access_token": token, "token_type": "bearer", "expires_in": 3600, "expires_at": exp, "refresh_token": format!("refresh-{}", user.id), "user": user_json(user) })
}

fn user_json(user: &User) -> Value {
    json!({ "id": user.id, "aud": "authenticated", "role": "authenticated", "email": user.email, "email_confirmed_at": user.created_at, "phone": "", "confirmed_at": user.created_at, "last_sign_in_at": now(), "app_metadata": { "provider": "email", "providers": ["email"] }, "user_metadata": user.metadata, "identities": [], "created_at": user.created_at, "updated_at": now(), "is_anonymous": false })
}

/// The user a request's bearer token names.
fn bearer_user(data: &Data, headers: &BTreeMap<String, String>) -> Option<User> {
    let token = headers.get("authorization")?.strip_prefix("Bearer ")?.trim();
    let claims: Value = serde_json::from_slice(&b64url_decode(token.split('.').nth(1)?)).ok()?;
    let sub = claims["sub"].as_str()?;
    data.users.iter().find(|u| u.id == sub).cloned()
}

struct Request {
    method: String,
    path: String,
    query: Vec<(String, String)>,
    headers: BTreeMap<String, String>,
    body: Vec<u8>,
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = vec![];
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' if i + 2 < bytes.len() => {
                match u8::from_str_radix(std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("zz"), 16) {
                    Ok(b) => { out.push(b); i += 3; continue; }
                    Err(_) => out.push(b'%'),
                }
            }
            b'+' => out.push(b' '),
            b => out.push(b),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn read_request(reader: &mut BufReader<TcpStream>) -> Option<Request> {
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    let mut parts = line.split_whitespace();
    let method = parts.next()?.to_string();
    let target = parts.next()?.to_string();
    let mut headers = BTreeMap::new();
    loop {
        let mut h = String::new();
        if reader.read_line(&mut h).ok()? == 0 || h.trim().is_empty() {
            break;
        }
        if let Some((k, v)) = h.split_once(':') {
            headers.insert(k.trim().to_lowercase(), v.trim().to_string());
        }
    }
    let length: usize = headers.get("content-length").and_then(|l| l.parse().ok()).unwrap_or(0);
    let mut body = vec![0; length.min(64 * 1024 * 1024)];
    reader.read_exact(&mut body).ok()?;
    let (path, query) = target.split_once('?').unwrap_or((&target, ""));
    let query = query.split('&').filter(|s| !s.is_empty()).map(|kv| {
        let (k, v) = kv.split_once('=').unwrap_or((kv, ""));
        (percent_decode(k), percent_decode(v))
    }).collect();
    Some(Request { method, path: percent_decode(path), query, headers, body })
}

fn respond(stream: &mut TcpStream, status: u16, content_type: &str, extra: &[(&str, String)], body: &[u8]) -> std::io::Result<()> {
    let reason = match status { 200 => "OK", 201 => "Created", 204 => "No Content", 206 => "Partial Content", 400 => "Bad Request", 401 => "Unauthorized", 404 => "Not Found", 406 => "Not Acceptable", 422 => "Unprocessable Entity", _ => "Error" };
    let mut head = format!("HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Headers: *\r\nAccess-Control-Allow-Methods: GET, POST, PATCH, PUT, DELETE, OPTIONS, HEAD\r\nAccess-Control-Expose-Headers: Content-Range, X-Supabase-Api-Version\r\n", body.len());
    for (k, v) in extra {
        head.push_str(&format!("{k}: {v}\r\n"));
    }
    head.push_str("\r\n");
    stream.write_all(head.as_bytes())?;
    stream.write_all(body)?;
    stream.flush()
}

fn respond_json(stream: &mut TcpStream, status: u16, value: &Value, extra: &[(&str, String)]) -> std::io::Result<()> {
    respond(stream, status, "application/json; charset=utf-8", extra, value.to_string().as_bytes())
}

fn handle(stream: TcpStream, state: &State) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(30)))?;
    let mut reader = BufReader::new(stream.try_clone()?);
    let Some(req) = read_request(&mut reader) else { return Ok(()) };
    let mut stream = stream;
    if req.method == "OPTIONS" {
        return respond(&mut stream, 204, "text/plain", &[], b"");
    }
    if req.path.starts_with("/realtime/v1/websocket") && req.headers.get("upgrade").is_some_and(|u| u.eq_ignore_ascii_case("websocket")) {
        return websocket(stream, reader, &req, state);
    }
    if let Some(rest) = req.path.strip_prefix("/auth/v1/") {
        return auth(&mut stream, rest, &req, state);
    }
    if let Some(rest) = req.path.strip_prefix("/storage/v1/") {
        return storage(&mut stream, rest, &req, state);
    }
    if let Some(rest) = req.path.strip_prefix("/rest/v1/") {
        return rest_api(&mut stream, rest.trim_end_matches('/'), &req, state);
    }
    if req.path == "/rest/v1" {
        return rest_api(&mut stream, "", &req, state);
    }
    respond_json(&mut stream, 404, &json!({ "message": "Not found on FullApp's local Supabase." }), &[])
}

// ---------------------------------------------------------------- auth

fn auth_error(stream: &mut TcpStream, status: u16, code: &str, message: &str) -> std::io::Result<()> {
    respond_json(stream, status, &json!({ "code": status, "error_code": code, "msg": message, "error": code, "error_description": message, "message": message }), &[])
}

fn auth(stream: &mut TcpStream, rest: &str, req: &Request, state: &State) -> std::io::Result<()> {
    let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
    let q = |k: &str| req.query.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str());
    match (req.method.as_str(), rest) {
        ("GET", "settings") => respond_json(stream, 200, &json!({ "external": { "email": true, "phone": false }, "disable_signup": false, "mailer_autoconfirm": true, "phone_autoconfirm": true }), &[]),
        ("GET", "health") => respond_json(stream, 200, &json!({ "name": "GoTrue", "description": "FullApp local" }), &[]),
        ("POST", "signup") => {
            let email = body["email"].as_str().unwrap_or("").trim().to_lowercase();
            let password = body["password"].as_str().unwrap_or("").to_string();
            if email.is_empty() || !email.contains('@') {
                return auth_error(stream, 400, "validation_failed", "Unable to validate email address: invalid format");
            }
            if password.len() < 6 {
                return auth_error(stream, 422, "weak_password", "Password should be at least 6 characters.");
            }
            let mut data = state.data.lock().unwrap();
            if data.users.iter().any(|u| u.email == email) {
                drop(data);
                return auth_error(stream, 422, "user_already_exists", "User already registered");
            }
            let metadata = body["data"].as_object().cloned().unwrap_or_default();
            let user = User { id: uuid(state.ids.fetch_add(1, Ordering::Relaxed)), email, password, metadata, created_at: now() };
            data.users.push(user.clone());
            drop(data);
            state.save();
            respond_json(stream, 200, &session(&user), &[])
        }
        ("POST", "token") => {
            let data = state.data.lock().unwrap();
            let user = match q("grant_type") {
                Some("refresh_token") => {
                    let token = body["refresh_token"].as_str().unwrap_or("");
                    data.users.iter().find(|u| token == format!("refresh-{}", u.id)).cloned()
                }
                _ => {
                    let email = body["email"].as_str().unwrap_or("").trim().to_lowercase();
                    data.users.iter().find(|u| u.email == email && Some(u.password.as_str()) == body["password"].as_str()).cloned()
                }
            };
            drop(data);
            match user {
                Some(user) => respond_json(stream, 200, &session(&user), &[]),
                None if q("grant_type") == Some("refresh_token") => auth_error(stream, 400, "refresh_token_not_found", "Invalid Refresh Token: Refresh Token Not Found"),
                None => auth_error(stream, 400, "invalid_credentials", "Invalid login credentials"),
            }
        }
        ("GET", "user") | ("PUT", "user") => {
            let mut data = state.data.lock().unwrap();
            let Some(user) = bearer_user(&data, &req.headers) else {
                drop(data);
                return auth_error(stream, 401, "no_authorization", "This endpoint requires a Bearer token");
            };
            let mut user = user;
            if req.method == "PUT" {
                if let Some(u) = data.users.iter_mut().find(|u| u.id == user.id) {
                    if let Some(e) = body["email"].as_str() { u.email = e.trim().to_lowercase(); }
                    if let Some(p) = body["password"].as_str() { u.password = p.to_string(); }
                    if let Some(m) = body["data"].as_object() { for (k, v) in m { u.metadata.insert(k.clone(), v.clone()); } }
                    user = u.clone();
                }
            }
            drop(data);
            if req.method == "PUT" {
                state.save();
            }
            respond_json(stream, 200, &user_json(&user), &[])
        }
        ("POST", "logout") => respond(stream, 204, "text/plain", &[], b""),
        ("POST", "recover") | ("POST", "otp") | ("POST", "resend") => respond_json(stream, 200, &json!({}), &[]),
        _ => auth_error(stream, 404, "not_found", "This sign-in method isn't available on FullApp's local Supabase (email and password are)."),
    }
}

// ---------------------------------------------------------------- storage

fn storage(stream: &mut TcpStream, rest: &str, req: &Request, state: &State) -> std::io::Result<()> {
    let safe = |p: &str| p.split('/').filter(|s| !s.is_empty() && *s != "..").collect::<Vec<_>>().join("/");
    let file_of = |p: &str| state.files.join(safe(p));
    let serve = |stream: &mut TcpStream, p: &str| -> std::io::Result<()> {
        match std::fs::read(file_of(p)) {
            Ok(bytes) => {
                let ct = match p.rsplit('.').next().unwrap_or("").to_lowercase().as_str() { "png" => "image/png", "jpg" | "jpeg" => "image/jpeg", "gif" => "image/gif", "webp" => "image/webp", "mp4" => "video/mp4", "mp3" => "audio/mpeg", "pdf" => "application/pdf", _ => "application/octet-stream" };
                respond(stream, 200, ct, &[], &bytes)
            }
            Err(_) => respond_json(stream, 404, &json!({ "statusCode": "404", "error": "not_found", "message": "Object not found" }), &[]),
        }
    };
    if let Some(p) = rest.strip_prefix("object/public/").or_else(|| rest.strip_prefix("object/authenticated/")) {
        return serve(stream, p);
    }
    if let Some(p) = rest.strip_prefix("object/sign/") {
        if req.method == "POST" {
            return respond_json(stream, 200, &json!({ "signedURL": format!("/object/sign/{}?token=local", safe(p)) }), &[]);
        }
        return serve(stream, p);
    }
    if let Some(p) = rest.strip_prefix("object/") {
        if matches!(req.method.as_str(), "POST" | "PUT") {
            let path = file_of(p);
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            std::fs::write(&path, &req.body)?;
            return respond_json(stream, 200, &json!({ "Key": safe(p), "Id": uuid(req.body.len() as u64) }), &[]);
        }
        if req.method == "DELETE" {
            let _ = std::fs::remove_file(file_of(p));
            return respond_json(stream, 200, &json!({ "message": "Successfully deleted" }), &[]);
        }
        return serve(stream, p);
    }
    if rest.starts_with("bucket") {
        return respond_json(stream, 200, &json!([]), &[]);
    }
    respond_json(stream, 404, &json!({ "message": "Not found" }), &[])
}

// ---------------------------------------------------------------- tables

/// A value of the query compared with a row's: numbers as numbers, the rest as text.
fn compare(a: &Value, b: &str) -> Option<std::cmp::Ordering> {
    match a {
        Value::Number(n) => n.as_f64().zip(b.parse::<f64>().ok()).and_then(|(x, y)| x.partial_cmp(&y)),
        Value::Bool(x) => Some(x.to_string().as_str().cmp(b)),
        Value::String(s) => Some(s.as_str().cmp(b)),
        Value::Null => None,
        other => Some(other.to_string().as_str().cmp(b)),
    }
}

fn like(value: &str, pattern: &str, insensitive: bool) -> bool {
    let (v, p) = if insensitive { (value.to_lowercase(), pattern.to_lowercase()) } else { (value.to_string(), pattern.to_string()) };
    let p = p.replace('*', "%");
    fn m(v: &[char], p: &[char]) -> bool {
        match p.first() {
            None => v.is_empty(),
            Some('%') => (0..=v.len()).any(|i| m(&v[i..], &p[1..])),
            Some('_') => !v.is_empty() && m(&v[1..], &p[1..]),
            Some(c) => v.first() == Some(c) && m(&v[1..], &p[1..]),
        }
    }
    m(&v.chars().collect::<Vec<_>>(), &p.chars().collect::<Vec<_>>())
}

fn list_values(s: &str) -> Vec<String> {
    s.trim_start_matches(['(', '{', '[']).trim_end_matches([')', '}', ']']).split(',').map(|x| x.trim().trim_matches('"').to_string()).filter(|x| !x.is_empty()).collect()
}

/// Whether `row` passes `column=op.value`.
fn passes(row: &Map<String, Value>, column: &str, spec: &str) -> bool {
    let (negate, spec) = match spec.strip_prefix("not.") { Some(s) => (true, s), None => (false, spec) };
    let (op, value) = spec.split_once('.').unwrap_or((spec, ""));
    let cell = row.get(column).unwrap_or(&Value::Null);
    let text = |v: &Value| match v { Value::String(s) => s.clone(), Value::Null => String::new(), o => o.to_string() };
    use std::cmp::Ordering::*;
    let result = match op {
        "eq" => compare(cell, value) == Some(Equal),
        "neq" => compare(cell, value) != Some(Equal),
        "gt" => compare(cell, value) == Some(Greater),
        "gte" => matches!(compare(cell, value), Some(Greater | Equal)),
        "lt" => compare(cell, value) == Some(Less),
        "lte" => matches!(compare(cell, value), Some(Less | Equal)),
        "like" => like(&text(cell), value, false),
        "ilike" => like(&text(cell), value, true),
        "is" => match value { "null" => cell.is_null(), "true" => cell == &Value::Bool(true), "false" => cell == &Value::Bool(false), _ => false },
        "in" => list_values(value).iter().any(|v| compare(cell, v) == Some(Equal)),
        "cs" => {
            let wanted = list_values(value);
            match cell { Value::Array(a) => wanted.iter().all(|w| a.iter().any(|x| compare(x, w) == Some(Equal))), Value::String(s) => wanted.iter().all(|w| s.contains(w.as_str())), _ => false }
        }
        "cd" => {
            let allowed = list_values(value);
            match cell { Value::Array(a) => a.iter().all(|x| allowed.iter().any(|w| compare(x, w) == Some(Equal))), _ => false }
        }
        "fts" | "plfts" | "phfts" | "wfts" => {
            let words: Vec<String> = value.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty() && *w != "and" && *w != "or").map(str::to_lowercase).collect();
            let t = text(cell).to_lowercase();
            words.iter().all(|w| t.contains(w.as_str()))
        }
        _ => true,
    };
    result != negate
}

/// `or=(a.eq.1,b.gt.2)`.
fn passes_or(row: &Map<String, Value>, expr: &str) -> bool {
    let inner = expr.trim().trim_start_matches('(').trim_end_matches(')');
    inner.split(',').any(|cond| match cond.split_once('.') {
        Some((column, spec)) => passes(row, column, spec),
        None => false,
    })
}

const RESERVED: &[&str] = &["select", "order", "limit", "offset", "on_conflict", "columns", "or", "and"];

fn matching(rows: &[Map<String, Value>], req: &Request) -> Vec<usize> {
    (0..rows.len())
        .filter(|&i| {
            req.query.iter().all(|(k, v)| match k.as_str() {
                "or" => passes_or(&rows[i], v),
                "and" => v.trim_start_matches('(').trim_end_matches(')').split(',').all(|c| c.split_once('.').is_some_and(|(col, spec)| passes(&rows[i], col, spec))),
                k if RESERVED.contains(&k) => true,
                k => passes(&rows[i], k, v),
            })
        })
        .collect()
}

fn project_columns(row: &Map<String, Value>, select: &str) -> Map<String, Value> {
    let select = select.trim();
    if select.is_empty() || select == "*" {
        return row.clone();
    }
    let mut out = Map::new();
    let mut depth = 0;
    let mut part = String::new();
    let mut parts = vec![];
    for c in select.chars() {
        match c {
            '(' => { depth += 1; part.push(c); }
            ')' => { depth -= 1; part.push(c); }
            ',' if depth == 0 => parts.push(std::mem::take(&mut part)),
            c => part.push(c),
        }
    }
    parts.push(part);
    for p in parts.iter().map(|p| p.trim()).filter(|p| !p.is_empty()) {
        if p == "*" {
            out.extend(row.clone());
            continue;
        }
        // An embedded table (`author(*)`): not related locally.
        if let Some((name, _)) = p.split_once('(') {
            let name = name.split(':').next().unwrap_or(name).split('!').next().unwrap_or(name);
            out.insert(name.trim().to_string(), Value::Null);
            continue;
        }
        let (alias, column) = p.split_once(':').unwrap_or((p, p));
        let column = column.split("::").next().unwrap_or(column);
        out.insert(alias.trim().to_string(), row.get(column.trim()).cloned().unwrap_or(Value::Null));
    }
    out
}

fn order(rows: &mut [Map<String, Value>], spec: &str) {
    let keys: Vec<(String, bool, bool)> = spec.split(',').filter(|s| !s.is_empty()).map(|s| {
        let mut parts = s.split('.');
        let column = parts.next().unwrap_or("").to_string();
        let rest: Vec<&str> = parts.collect();
        (column, rest.contains(&"desc"), rest.contains(&"nullsfirst"))
    }).collect();
    rows.sort_by(|a, b| {
        for (column, desc, nulls_first) in &keys {
            let (x, y) = (a.get(column).unwrap_or(&Value::Null), b.get(column).unwrap_or(&Value::Null));
            let o = match (x.is_null(), y.is_null()) {
                (true, true) => std::cmp::Ordering::Equal,
                (true, false) => if *nulls_first { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater },
                (false, true) => if *nulls_first { std::cmp::Ordering::Greater } else { std::cmp::Ordering::Less },
                _ => {
                    let o = match (x.as_f64(), y.as_f64()) { (Some(p), Some(q)) => p.partial_cmp(&q).unwrap_or(std::cmp::Ordering::Equal), _ => x.to_string().cmp(&y.to_string()) };
                    if *desc { o.reverse() } else { o }
                }
            };
            if o != std::cmp::Ordering::Equal {
                return o;
            }
        }
        std::cmp::Ordering::Equal
    });
}

fn openapi(data: &Data) -> Value {
    let mut definitions = Map::new();
    let mut paths = Map::new();
    for (name, rows) in &data.tables {
        let mut properties = Map::new();
        for row in rows.iter().take(20) {
            for (k, v) in row {
                let ty = match v { Value::Number(n) if n.is_i64() => "integer", Value::Number(_) => "number", Value::Bool(_) => "boolean", Value::Array(_) => "array", _ => "string" };
                properties.entry(k.clone()).or_insert(json!({ "type": ty }));
            }
        }
        definitions.insert(name.clone(), json!({ "type": "object", "properties": properties }));
        paths.insert(format!("/{name}"), json!({}));
    }
    json!({ "swagger": "2.0", "info": { "title": "FullApp local Supabase" }, "definitions": definitions, "paths": paths })
}

fn rest_api(stream: &mut TcpStream, table: &str, req: &Request, state: &State) -> std::io::Result<()> {
    if table.is_empty() {
        let data = state.data.lock().unwrap();
        let schema = openapi(&data);
        drop(data);
        return respond(stream, 200, "application/openapi+json", &[], schema.to_string().as_bytes());
    }
    if let Some(function) = table.strip_prefix("rpc/") {
        return respond_json(stream, 404, &json!({ "code": "PGRST202", "message": format!("The function {function} isn't on FullApp's local Supabase (it runs SQL functions only on your Supabase project)."), "details": null, "hint": null }), &[]);
    }
    let q = |k: &str| req.query.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone());
    let prefer = req.headers.get("prefer").cloned().unwrap_or_default();
    let representation = prefer.contains("return=representation");
    let single = req.headers.get("accept").is_some_and(|a| a.contains("vnd.pgrst.object"));
    let select = q("select").unwrap_or_else(|| "*".into());
    let mut data = state.data.lock().unwrap();
    match req.method.as_str() {
        "GET" | "HEAD" => {
            let rows = data.tables.get(table).cloned().unwrap_or_default();
            drop(data);
            let mut found: Vec<Map<String, Value>> = matching(&rows, req).into_iter().map(|i| rows[i].clone()).collect();
            if let Some(o) = q("order") {
                order(&mut found, &o);
            }
            let total = found.len();
            let mut offset: usize = q("offset").and_then(|o| o.parse().ok()).unwrap_or(0);
            let mut limit: Option<usize> = q("limit").and_then(|l| l.parse().ok());
            if let Some((a, b)) = req.headers.get("range").and_then(|r| r.split_once('-')) {
                if let (Ok(a), Ok(b)) = (a.trim().parse::<usize>(), b.trim().parse::<usize>()) {
                    offset = a;
                    limit = Some(b.saturating_sub(a) + 1);
                }
            }
            let page: Vec<Value> = found.iter().skip(offset).take(limit.unwrap_or(usize::MAX)).map(|r| Value::Object(project_columns(r, &select))).collect();
            let range = if page.is_empty() { format!("*/{total}") } else { format!("{offset}-{}/{total}", offset + page.len() - 1) };
            let extra = [("Content-Range", range)];
            if single {
                return if page.len() == 1 {
                    respond_json(stream, 200, &page[0], &extra)
                } else {
                    respond_json(stream, 406, &json!({ "code": "PGRST116", "details": format!("The result contains {} rows", page.len()), "hint": null, "message": "JSON object requested, multiple (or no) rows returned" }), &extra)
                };
            }
            respond_json(stream, 200, &Value::Array(page), &extra)
        }
        "POST" => {
            let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
            let incoming: Vec<Map<String, Value>> = match body { Value::Array(a) => a.into_iter().filter_map(|v| v.as_object().cloned()).collect(), Value::Object(o) => vec![o], _ => vec![] };
            let upsert = prefer.contains("resolution=merge-duplicates") || prefer.contains("resolution=ignore-duplicates");
            let conflict = q("on_conflict").unwrap_or_else(|| "id".into());
            let rows = data.tables.entry(table.to_string()).or_default();
            let integer_ids = rows.iter().any(|r| r.get("id").is_some_and(Value::is_i64)) || rows.is_empty();
            let mut written = vec![];
            let mut changes = vec![];
            for mut row in incoming {
                if let Some(existing) = upsert.then(|| rows.iter_mut().find(|r| r.get(&conflict).is_some() && r.get(&conflict) == row.get(&conflict))).flatten() {
                    let old = existing.clone();
                    if !prefer.contains("ignore-duplicates") {
                        existing.extend(row);
                    }
                    written.push(existing.clone());
                    changes.push(("UPDATE", existing.clone(), old));
                    continue;
                }
                if !row.contains_key("id") {
                    let id = if integer_ids { json!(rows.iter().filter_map(|r| r.get("id").and_then(Value::as_i64)).max().unwrap_or(0) + 1) } else { json!(uuid(state.ids.fetch_add(1, Ordering::Relaxed))) };
                    row.insert("id".into(), id);
                }
                row.entry("created_at").or_insert_with(|| json!(now()));
                rows.push(row.clone());
                written.push(row.clone());
                changes.push(("INSERT", row, Map::new()));
            }
            drop(data);
            state.save();
            for (kind, record, old) in &changes {
                state.broadcast(table, kind, record, old);
            }
            let out: Vec<Value> = written.iter().map(|r| Value::Object(project_columns(r, &select))).collect();
            if !representation {
                return respond(stream, 201, "application/json", &[], b"");
            }
            if single {
                return respond_json(stream, 201, out.first().unwrap_or(&Value::Null), &[]);
            }
            respond_json(stream, 201, &Value::Array(out), &[])
        }
        "PATCH" | "DELETE" => {
            let body: Map<String, Value> = serde_json::from_slice(&req.body).ok().and_then(|v: Value| v.as_object().cloned()).unwrap_or_default();
            let rows = data.tables.entry(table.to_string()).or_default();
            let hits = matching(rows, req);
            let mut out = vec![];
            let mut changes = vec![];
            if req.method == "PATCH" {
                for i in &hits {
                    let old = rows[*i].clone();
                    rows[*i].extend(body.clone());
                    out.push(rows[*i].clone());
                    changes.push(("UPDATE", rows[*i].clone(), old));
                }
            } else {
                for i in hits.iter().rev() {
                    let old = rows.remove(*i);
                    out.insert(0, old.clone());
                    changes.push(("DELETE", Map::new(), old));
                }
            }
            drop(data);
            state.save();
            for (kind, record, old) in &changes {
                state.broadcast(table, kind, record, old);
            }
            if !representation {
                return respond(stream, 204, "application/json", &[], b"");
            }
            let out: Vec<Value> = out.iter().map(|r| Value::Object(project_columns(r, &select))).collect();
            if single {
                return respond_json(stream, 200, out.first().unwrap_or(&Value::Null), &[]);
            }
            respond_json(stream, 200, &Value::Array(out), &[])
        }
        _ => {
            drop(data);
            respond_json(stream, 405, &json!({ "message": "Method not allowed" }), &[])
        }
    }
}

// ---------------------------------------------------------------- realtime

fn ws_send(stream: &mut TcpStream, opcode: u8, payload: &[u8]) -> std::io::Result<()> {
    let mut head = vec![0x80 | opcode];
    match payload.len() {
        n if n < 126 => head.push(n as u8),
        n if n < 65536 => { head.push(126); head.extend_from_slice(&(n as u16).to_be_bytes()); }
        n => { head.push(127); head.extend_from_slice(&(n as u64).to_be_bytes()); }
    }
    stream.write_all(&head)?;
    stream.write_all(payload)?;
    stream.flush()
}

/// One frame from the client: (opcode, payload). None: nothing yet (the read timed out).
fn ws_read(reader: &mut BufReader<TcpStream>) -> std::io::Result<Option<(u8, Vec<u8>)>> {
    let mut head = [0u8; 2];
    match reader.read_exact(&mut head) {
        Ok(()) => {}
        Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => return Ok(None),
        Err(e) => return Err(e),
    }
    let opcode = head[0] & 0x0f;
    let masked = head[1] & 0x80 != 0;
    let mut len = (head[1] & 0x7f) as u64;
    if len == 126 {
        let mut b = [0u8; 2];
        reader.read_exact(&mut b)?;
        len = u16::from_be_bytes(b) as u64;
    } else if len == 127 {
        let mut b = [0u8; 8];
        reader.read_exact(&mut b)?;
        len = u64::from_be_bytes(b);
    }
    let mut mask = [0u8; 4];
    if masked {
        reader.read_exact(&mut mask)?;
    }
    let mut payload = vec![0u8; len.min(16 * 1024 * 1024) as usize];
    reader.read_exact(&mut payload)?;
    if masked {
        for (i, b) in payload.iter_mut().enumerate() {
            *b ^= mask[i % 4];
        }
    }
    Ok(Some((opcode, payload)))
}

fn websocket(mut stream: TcpStream, mut reader: BufReader<TcpStream>, req: &Request, state: &State) -> std::io::Result<()> {
    use sha1::{Digest, Sha1};
    let key = req.headers.get("sec-websocket-key").cloned().unwrap_or_default();
    let accept = base64(&Sha1::digest(format!("{key}258EAFA5-E914-47DA-95CA-C5AB0DC85B11").as_bytes()), false);
    stream.write_all(format!("HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n\r\n").as_bytes())?;
    let (sender, receiver) = mpsc::channel::<String>();
    let me = Arc::new(Mutex::new(Subscriber { sender, channels: vec![] }));
    state.subscribers.lock().unwrap().push(me.clone());
    reader.get_ref().set_read_timeout(Some(Duration::from_millis(200)))?;
    let result = (|| -> std::io::Result<()> {
        loop {
            while let Ok(text) = receiver.try_recv() {
                ws_send(&mut stream, 1, text.as_bytes())?;
            }
            let Some((opcode, payload)) = ws_read(&mut reader)? else { continue };
            match opcode {
                8 => return Ok(()),
                9 => ws_send(&mut stream, 10, &payload)?,
                1 => {
                    let Ok(msg) = serde_json::from_slice::<Value>(&payload) else { continue };
                    // Protocol 2.0.0: [join_ref, ref, topic, event, payload]; 1.0.0: an object.
                    let v2 = msg.is_array();
                    let (join_ref, r#ref, topic, event, body) = if v2 {
                        (msg[0].clone(), msg[1].clone(), msg[2].as_str().unwrap_or("").to_string(), msg[3].as_str().unwrap_or("").to_string(), msg[4].clone())
                    } else {
                        (msg["join_ref"].clone(), msg["ref"].clone(), msg["topic"].as_str().unwrap_or("").to_string(), msg["event"].as_str().unwrap_or("").to_string(), msg["payload"].clone())
                    };
                    let reply = |response: Value| frame(v2, &join_ref, &r#ref, &topic, "phx_reply", json!({ "status": "ok", "response": response }));
                    match event.as_str() {
                        "phx_join" => {
                            let mut changes = vec![];
                            let mut sub = me.lock().unwrap();
                            for binding in body.pointer("/config/postgres_changes").and_then(Value::as_array).cloned().unwrap_or_default() {
                                let id = state.ids.fetch_add(1, Ordering::Relaxed);
                                let table = binding["table"].as_str().unwrap_or("*").to_string();
                                sub.channels.push((topic.clone(), table, id, join_ref.clone(), v2));
                                let mut b = binding.clone();
                                b["id"] = json!(id);
                                changes.push(b);
                            }
                            drop(sub);
                            ws_send(&mut stream, 1, reply(json!({ "postgres_changes": changes })).as_bytes())?;
                            let system = frame(v2, &join_ref, &Value::Null, &topic, "system", json!({ "channel": topic, "extension": "postgres_changes", "message": "Subscribed to PostgreSQL", "status": "ok" }));
                            ws_send(&mut stream, 1, system.as_bytes())?;
                        }
                        "phx_leave" => {
                            me.lock().unwrap().channels.retain(|c| c.0 != topic);
                            ws_send(&mut stream, 1, reply(json!({})).as_bytes())?;
                        }
                        _ => ws_send(&mut stream, 1, reply(json!({})).as_bytes())?,
                    }
                }
                _ => {}
            }
        }
    })();
    state.subscribers.lock().unwrap().retain(|s| !Arc::ptr_eq(s, &me));
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(port: u16, method: &str, path: &str, headers: &[(&str, &str)], body: &str) -> (u16, String) {
        let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
        let mut head = format!("{method} {path} HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\n", body.len());
        for (k, v) in headers {
            head.push_str(&format!("{k}: {v}\r\n"));
        }
        s.write_all(format!("{head}\r\n{body}").as_bytes()).unwrap();
        let mut out = String::new();
        s.read_to_string(&mut out).unwrap();
        let status = out.split_whitespace().nth(1).and_then(|c| c.parse().ok()).unwrap_or(0);
        (status, out.split("\r\n\r\n").nth(1).unwrap_or("").to_string())
    }

    #[test]
    fn the_local_supabase_signs_in_and_serves_the_tables() {
        let root = std::env::temp_dir().join(format!("fullapp-local-supabase-{}", std::process::id()));
        std::env::set_var("FULLAPP_LOCAL_BACKEND", &root);
        let mut seed = BTreeMap::new();
        let rows: Vec<Map<String, Value>> = (1..=3).map(|i| json!({ "id": i, "name": format!("Lamp {i}"), "price": i as f64 * 10.0, "tags": ["a", "b"] }).as_object().unwrap().clone()).collect();
        seed.insert("products".to_string(), rows);
        let server = Server::start("test-shop", seed, &[("owner@shop.dev".into(), "secret99".into())]).unwrap();
        let port = server.port;
        // Sign-in with the demonstration account, sign-up, the user from the token.
        let (code, body) = call(port, "POST", "/auth/v1/token?grant_type=password", &[], &json!({ "email": "demo@fullapp.dev", "password": "fullapp123" }).to_string());
        assert_eq!(code, 200, "{body}");
        let token = serde_json::from_str::<Value>(&body).unwrap()["access_token"].as_str().unwrap().to_string();
        let (code, _) = call(port, "POST", "/auth/v1/token?grant_type=password", &[], &json!({ "email": "demo@fullapp.dev", "password": "wrong" }).to_string());
        assert_eq!(code, 400);
        let (code, body) = call(port, "POST", "/auth/v1/signup", &[], &json!({ "email": "Ana@Example.com", "password": "secret1" }).to_string());
        assert_eq!(code, 200, "{body}");
        let (code, body) = call(port, "GET", "/auth/v1/user", &[("Authorization", &format!("Bearer {token}"))], "");
        assert!(code == 200 && body.contains("demo@fullapp.dev"), "{body}");
        // Filters, order, limit, a single object, insert, update, delete.
        let (_, body) = call(port, "GET", "/rest/v1/products?select=name,price&price=gte.20&order=price.desc", &[], "");
        assert_eq!(serde_json::from_str::<Value>(&body).unwrap(), json!([{ "name": "Lamp 3", "price": 30.0 }, { "name": "Lamp 2", "price": 20.0 }]));
        let (_, body) = call(port, "GET", "/rest/v1/products?name=ilike.*lamp%202*&tags=cs.%7Ba%7D", &[], "");
        assert_eq!(serde_json::from_str::<Value>(&body).unwrap().as_array().unwrap().len(), 1);
        let (code, _) = call(port, "GET", "/rest/v1/products?id=eq.9", &[("Accept", "application/vnd.pgrst.object+json")], "");
        assert_eq!(code, 406);
        let (code, body) = call(port, "POST", "/rest/v1/products?select=*", &[("Prefer", "return=representation")], &json!({ "name": "Desk" }).to_string());
        assert!(code == 201 && body.contains("\"id\":4") && body.contains("created_at"), "{body}");
        let (code, _) = call(port, "PATCH", "/rest/v1/products?id=eq.4", &[], &json!({ "price": 99 }).to_string());
        assert_eq!(code, 204);
        let (_, body) = call(port, "GET", "/rest/v1/products?or=(price.eq.99,name.eq.Lamp%201)&order=id", &[], "");
        assert_eq!(serde_json::from_str::<Value>(&body).unwrap().as_array().unwrap().iter().map(|r| r["id"].as_i64().unwrap()).collect::<Vec<_>>(), [1, 4]);
        let (code, _) = call(port, "DELETE", "/rest/v1/products?id=eq.4", &[], "");
        assert_eq!(code, 204);
        // A table not in the schema: empty, then created by its first insert.
        let (_, body) = call(port, "GET", "/rest/v1/notes", &[], "");
        assert_eq!(body, "[]");
        // The data is kept.
        drop(server);
        let kept = std::fs::read_to_string(dir().join("test-shop.json")).unwrap();
        assert!(kept.contains("ana@example.com") && kept.contains("Lamp 3") && !kept.contains("Desk"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn like_and_base64() {
        assert!(like("Grilled Salad", "%salad", true) && !like("Grilled Salad", "%salad", false) && like("abc", "a_c", false));
        assert_eq!(base64(b"hello", false), "aGVsbG8=");
        assert_eq!(b64url_decode(&b64url(b"{\"sub\":\"x\"}")), b"{\"sub\":\"x\"}");
    }
}
