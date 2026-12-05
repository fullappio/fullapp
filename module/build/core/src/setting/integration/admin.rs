use crate::core::model::Project;
use crate::core::project_setting::{appwrite, firebase, sqlite as sqlite_setting, supabase};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind { Firebase, Supabase, Appwrite, Sqlite }

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Firebase, Kind::Supabase, Kind::Appwrite, Kind::Sqlite];

    pub fn name(self) -> &'static str {
        match self {
            Kind::Firebase => "Firebase",
            Kind::Supabase => "Supabase",
            Kind::Appwrite => "Appwrite",
            Kind::Sqlite => "SQLite",
        }
    }

    pub fn functions(self) -> &'static str {
        match self {
            Kind::Firebase => "Cloud Functions",
            Kind::Supabase => "Edge Functions",
            Kind::Appwrite => "Functions",
            Kind::Sqlite => "Queries",
        }
    }

    pub fn sections(self) -> &'static [Section] {
        match self {
            Kind::Sqlite => &[Section::Database, Section::Functions, Section::Settings],
            _ => &Section::ALL,
        }
    }

    pub fn of(name: &str) -> Option<Kind> { Kind::ALL.into_iter().find(|k| k.name().eq_ignore_ascii_case(name)) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Section { #[default] Database, Storage, Users, Secrets, Push, Functions, Settings }

impl Section {
    pub const ALL: [Section; 7] = [
        Section::Database,
        Section::Storage,
        Section::Users,
        Section::Secrets,
        Section::Push,
        Section::Functions,
        Section::Settings,
    ];
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Table { pub id: String, pub name: String, pub count: Option<u64> }

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Row { pub id: String, pub values: Map<String, Value> }

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Item { pub id: String, pub name: String, pub detail: String }

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Column {
    pub name: String,
    pub ty: String,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub is_list: bool,
    #[serde(default)]
    pub default: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TableSchema {
    pub id: String,
    pub name: String,
    pub columns: Vec<Column>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FunctionSpec {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub runtime: String,
    pub code: String,
    #[serde(default)]
    pub verify_jwt: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Emulators { pub firestore: Option<String>, pub auth: Option<String>, pub storage: Option<String> }

impl Emulators {
    pub fn from_env() -> Emulators {
        let var = |k: &str| std::env::var(k).ok().filter(|v| !v.trim().is_empty());
        Emulators { firestore: var("FIRESTORE_EMULATOR_HOST"), auth: var("FIREBASE_AUTH_EMULATOR_HOST"), storage: var("FIREBASE_STORAGE_EMULATOR_HOST") }
    }

    pub fn local(p: &Project) -> Emulators {
        let env = Emulators::from_env();
        if env.firestore.is_some() || !crate::run::local_backend::firebase(p) { return env; }
        match crate::run::local_backend::emulators::running() {
            Some(s) => Emulators { firestore: s.firestore.map(|port| format!("127.0.0.1:{port}")), auth: Some(format!("127.0.0.1:{}", s.auth)), storage: Some(format!("127.0.0.1:{}", s.storage)) },
            None => env,
        }
    }

    pub fn any(&self) -> bool { self.firestore.is_some() || self.auth.is_some() || self.storage.is_some() }
}

#[derive(Clone, Debug)]
pub enum Conn {
    Firebase { project: String, database: String, bucket: String, emulators: Emulators, token: String },
    Supabase { url: String, key: String, token: String, management: String, reference: String },
    Appwrite { endpoint: String, project: String, key: String },
    Sqlite { path: PathBuf, name: String },
}

pub const NO_ADMIN: &str = "Add the admin access in Project Settings › Backend to read and change this backend.";
pub const NO_FIREBASE_ACCESS: &str = "Sign in with Google in Project Settings › Backend › Firebase (or add a service account key under Admin access) to read and change this backend.";
const LIMIT: usize = 300;

pub fn firebase(p: &Project, emulators: Emulators, token: String) -> Conn {
    let project = firebase::PROJECT_ID.or(p, "").trim().to_string();
    let database = firebase::DATABASE_ID.or(p, "").trim().to_string();
    let bucket = crate::setting::project_setup::firebase::export::storage_bucket(p);
    Conn::Firebase { bucket, project, database: if database.is_empty() { "(default)".into() } else { database }, emulators, token }
}

pub fn supabase(p: &Project, key: String, token: String) -> Conn {
    let url = crate::setting::integration::supabase::page::api_url(p).trim().trim_end_matches('/').to_string();
    let management = std::env::var("FULLAPP_SUPABASE_MANAGEMENT").unwrap_or_else(|_| "https://api.supabase.com".into());
    Conn::Supabase { reference: supabase_ref(&url).unwrap_or_default(), url, key, token, management }
}

pub fn appwrite(p: &Project, key: String) -> Conn {
    Conn::Appwrite { endpoint: appwrite::ENDPOINT.or(p, "").trim().trim_end_matches('/').to_string(), project: appwrite::PROJECT_ID.or(p, "").trim().to_string(), key }
}

pub fn sqlite(p: &Project, base_dir: Option<&Path>) -> Conn {
    let name = crate::setting::integration::sqlite::database_name(p);
    let configured = sqlite_setting::DATABASE.str(p).trim();
    let fallback = || match base_dir {
        Some(d) => d.join(format!("{}.db", slug(&name))),
        None => std::env::temp_dir().join("fullapp-sqlite").join(format!("{}.db", slug(&name))),
    };
    let path = if !configured.is_empty() {
        let cfg_path = PathBuf::from(configured);
        if cfg_path.is_absolute() && cfg_path.exists() {
            cfg_path
        } else if let Some(d) = base_dir {
            let rel = d.join(&cfg_path);
            if rel.exists() { rel } else { fallback() }
        } else if cfg_path.exists() {
            cfg_path
        } else {
            fallback()
        }
    } else {
        fallback()
    };
    Conn::Sqlite { path, name }
}

pub fn supabase_ref(url: &str) -> Option<String> {
    let host = url.split("://").nth(1)?.split(['/', ':']).next()?;
    host.strip_suffix(".supabase.co").map(str::to_string)
}

pub fn identity(p: &Project, kind: Kind) -> Option<String> {
    let id = match kind {
        Kind::Firebase => firebase::PROJECT_ID.or(p, "").trim().to_string(),
        Kind::Supabase => crate::setting::integration::supabase::page::api_url(p).trim().trim_end_matches('/').to_string(),
        Kind::Appwrite => {
            let (e, id) = (appwrite::ENDPOINT.or(p, ""), appwrite::PROJECT_ID.or(p, ""));
            if e.trim().is_empty() || id.trim().is_empty() { String::new() } else { format!("{}|{}", e.trim().trim_end_matches('/'), id.trim()) }
        }
        Kind::Sqlite => crate::setting::integration::sqlite::database_name(p),
    };
    (!id.is_empty()).then_some(id)
}

pub fn enabled(p: &Project, kind: Kind) -> bool {
    match kind {
        Kind::Firebase => crate::setting::project_setup::firebase::export::enabled(p),
        Kind::Supabase => supabase::ENABLED.on(p),
        Kind::Appwrite => appwrite::ENABLED.on(p),
        Kind::Sqlite => sqlite_setting::ENABLED.on(p),
    }
}

pub struct Reply { pub status: u16, pub range: Option<String>, pub body: String }

pub fn call(method: &str, url: &str, headers: &[(&str, String)], body: Option<String>) -> Result<Reply, String> {
    let client = fullapp_platform::http::client().map_err(|e| e.to_string())?;
    let mut request = match method {
        "POST" => client.post(url),
        "PATCH" => client.patch(url),
        "PUT" => client.put(url),
        "DELETE" => client.delete(url),
        _ => client.get(url),
    }.timeout(std::time::Duration::from_secs(20));
    for (k, v) in headers { request = request.header(*k, v.as_str()); }
    if let Some(b) = body { request = request.header("Content-Type", "application/json").body(b); }
    let response = request.send().map_err(|e| format!("Could not reach {}: {e}", host_of(url)))?;
    let status = response.status().as_u16();
    let range = response.headers().get("content-range").and_then(|v| v.to_str().ok()).map(str::to_string);
    let body = response.text().unwrap_or_default();
    if status >= 400 { return Err(failure(status, &body)); }
    Ok(Reply { status, range, body })
}

fn call_bytes_raw(method: &str, url: &str, headers: &[(&str, String)], content_type: Option<&str>, body: Vec<u8>) -> Result<Reply, String> {
    let client = fullapp_platform::http::client().map_err(|e| e.to_string())?;
    let mut request = match method {
        "POST" => client.post(url),
        "PUT" => client.put(url),
        "PATCH" => client.patch(url),
        "DELETE" => client.delete(url),
        _ => client.get(url),
    }.timeout(std::time::Duration::from_secs(60));
    for (k, v) in headers { request = request.header(*k, v.as_str()); }
    if let Some(ct) = content_type { request = request.header("Content-Type", ct); }
    if !body.is_empty() || matches!(method, "POST" | "PUT" | "PATCH") {
        request = request.body(body);
    }
    let response = request.send().map_err(|e| format!("Could not reach {}: {e}", host_of(url)))?;
    let status = response.status().as_u16();
    let range = response.headers().get("content-range").and_then(|v| v.to_str().ok()).map(str::to_string);
    let body = response.text().unwrap_or_default();
    Ok(Reply { status, range, body })
}

fn check_reply(reply: Reply) -> Result<Reply, String> {
    if reply.status >= 400 { return Err(failure(reply.status, &reply.body)); }
    Ok(reply)
}

fn call_bytes(method: &str, url: &str, headers: &[(&str, String)], content_type: &str, body: Vec<u8>) -> Result<Reply, String> {
    check_reply(call_bytes_raw(method, url, headers, Some(content_type), body)?)
}

fn host_of(url: &str) -> &str { url.split("://").nth(1).and_then(|r| r.split('/').next()).unwrap_or(url) }

fn failure(status: u16, body: &str) -> String {
    let v: Value = serde_json::from_str(body).unwrap_or(Value::Null);
    let message = ["/message", "/error/message", "/msg", "/error_description", "/error"].iter().find_map(|p| v.pointer(p).and_then(Value::as_str)).map(str::to_string)
        .unwrap_or_else(|| body.chars().take(160).collect());
    if message.trim().is_empty() { format!("The backend answered {status}.") } else { format!("The backend answered {status}: {}", message.trim()) }
}

fn json_of(reply: Reply) -> Result<Value, String> {
    if reply.body.trim().is_empty() { return Ok(Value::Null); }
    serde_json::from_str(&reply.body).map_err(|e| format!("Unexpected answer: {e}"))
}

fn str_at<'a>(v: &'a Value, path: &str) -> &'a str { v.pointer(path).and_then(Value::as_str).unwrap_or("") }

fn encode(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

fn slug(s: &str) -> String {
    let mut out = String::new();
    let mut prev_sep = true;
    for c in s.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
            prev_sep = false;
        } else if !prev_sep && (c == '-' || c == '_' || c.is_whitespace()) {
            out.push(if c == '-' { '-' } else { '_' });
            prev_sep = true;
        }
    }
    let trimmed = out.trim_matches(|c| c == '_' || c == '-');
    if trimmed.is_empty() { "item".into() } else { trimmed.to_string() }
}

fn quote_ident(name: &str) -> Result<String, String> {
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed.contains('\0') {
        return Err("SQL identifier cannot be empty.".into());
    }
    Ok(format!("\"{}\"", trimmed.replace('"', "\"\"")))
}

fn split_pg_table(table: &str) -> (&str, &str) {
    match table.split_once('.') {
        Some((s, t)) if !s.trim().is_empty() && !t.trim().is_empty() => (s.trim(), t.trim()),
        _ => ("public", table.trim()),
    }
}

fn split_aw_table(table: &str) -> Result<(&str, &str), String> {
    let (db, col) = table.split_once('/').ok_or_else(|| "Appwrite table id must be '<database>/<collection>'.".to_string())?;
    if db.trim().is_empty() || col.trim().is_empty() {
        return Err("Appwrite table id must be '<database>/<collection>'.".into());
    }
    Ok((db.trim(), col.trim()))
}

fn pg_type(ty: &str, is_list: bool) -> String {
    let base = match ty.trim().to_ascii_lowercase().as_str() {
        "" | "string" | "text" | "varchar" | "imagepath" | "videopath" | "audiopath" => "text",
        "integer" | "int" | "int4" | "int8" | "bigint" => "bigint",
        "double" | "float" | "float8" | "real" | "numeric" => "double precision",
        "boolean" | "bool" => "boolean",
        "datetime" | "timestamp" | "timestamptz" => "timestamptz",
        "date" => "date",
        "uuid" => "uuid",
        "json" | "jsonb" => "jsonb",
        other => {
            if other.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | ' ' | '[' | ']')) {
                return if is_list && !other.ends_with("[]") { format!("{other}[]") } else { other.to_string() };
            }
            "text"
        }
    };
    if is_list { format!("{base}[]") } else { base.to_string() }
}

fn pg_col_def(col: &Column) -> Result<String, String> {
    let mut s = format!("{} {}", quote_ident(&col.name)?, pg_type(&col.ty, col.is_list));
    if col.required { s.push_str(" NOT NULL"); }
    if let Some(def) = col.default.as_deref().map(str::trim).filter(|d| !d.is_empty()) {
        s.push_str(" DEFAULT ");
        s.push_str(def);
    }
    Ok(s)
}

fn sqlite_type(ty: &str) -> &'static str {
    match ty.trim().to_ascii_lowercase().as_str() {
        "integer" | "int" | "bigint" | "boolean" | "bool" => "INTEGER",
        "double" | "float" | "real" | "numeric" => "REAL",
        "blob" | "bytes" => "BLOB",
        _ => "TEXT",
    }
}

fn sqlite_col_def(col: &Column, for_alter: bool) -> Result<String, String> {
    let ty = sqlite_type(&col.ty);
    let mut s = format!("{} {ty}", quote_ident(&col.name)?);
    if col.required { s.push_str(" NOT NULL"); }
    if let Some(def) = col.default.as_deref().map(str::trim).filter(|d| !d.is_empty()) {
        s.push_str(" DEFAULT ");
        s.push_str(def);
    } else if for_alter && col.required {
        let fallback = match ty { "INTEGER" | "REAL" => "0", "BLOB" => "X''", _ => "''" };
        s.push_str(" DEFAULT ");
        s.push_str(fallback);
    }
    Ok(s)
}

fn json_to_sql(v: &Value) -> rusqlite::types::Value {
    match v {
        Value::Null => rusqlite::types::Value::Null,
        Value::Bool(b) => rusqlite::types::Value::Integer(if *b { 1 } else { 0 }),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() { rusqlite::types::Value::Integer(i) }
            else if let Some(u) = n.as_u64() { rusqlite::types::Value::Integer(u as i64) }
            else if let Some(f) = n.as_f64() { rusqlite::types::Value::Real(f) }
            else { rusqlite::types::Value::Null }
        }
        Value::String(s) => rusqlite::types::Value::Text(s.clone()),
        Value::Array(_) | Value::Object(_) => rusqlite::types::Value::Text(v.to_string()),
    }
}

fn sql_to_json(v: rusqlite::types::ValueRef<'_>) -> Value {
    match v {
        rusqlite::types::ValueRef::Null => Value::Null,
        rusqlite::types::ValueRef::Integer(i) => Value::from(i),
        rusqlite::types::ValueRef::Real(f) => serde_json::Number::from_f64(f).map(Value::Number).unwrap_or(Value::Null),
        rusqlite::types::ValueRef::Text(b) => Value::String(String::from_utf8_lossy(b).into_owned()),
        rusqlite::types::ValueRef::Blob(b) => Value::String(base64(b)),
    }
}

fn sqlite_id_info(conn: &rusqlite::Connection, table: &str) -> Result<Option<bool>, String> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({})", quote_ident(table)?))
        .map_err(|e| format!("SQLite schema lookup failed: {e}"))?;
    let rows = stmt.query_map(rusqlite::params![], |r| Ok((r.get::<_, String>(1)?, r.get::<_, String>(2)?)))
        .map_err(|e| format!("SQLite schema lookup failed: {e}"))?;
    for row in rows {
        let (name, ty) = row.map_err(|e| format!("SQLite schema lookup failed: {e}"))?;
        if name == "id" {
            return Ok(Some(ty.to_ascii_uppercase().contains("INT")));
        }
    }
    Ok(None)
}

fn id_param(id: &str, is_int: bool) -> rusqlite::types::Value {
    if is_int {
        if let Ok(i) = id.trim().parse::<i64>() {
            return rusqlite::types::Value::Integer(i);
        }
    }
    rusqlite::types::Value::Text(id.to_string())
}

fn infer_type(v: &Value) -> (&'static str, bool) {
    match v {
        Value::Bool(_) => ("Boolean", false),
        Value::Number(n) if n.is_i64() || n.is_u64() => ("Integer", false),
        Value::Number(_) => ("Double", false),
        Value::Array(a) => {
            let inner = a.first().map(|x| infer_type(x).0).unwrap_or("String");
            (inner, true)
        }
        Value::Object(_) => ("JSON", false),
        Value::String(_) | Value::Null => ("String", false),
    }
}

struct Part<'a> {
    name: &'a str,
    filename: Option<&'a str>,
    content_type: Option<&'a str>,
    data: &'a [u8],
}

fn multipart_body(parts: &[Part<'_>]) -> (String, Vec<u8>) {
    let boundary = "----FullAppBoundary7MA4YWxkTrZu0gW";
    let mut out = Vec::new();
    for p in parts {
        out.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
        match p.filename {
            Some(f) => {
                let safe = f.replace(['"', '\r', '\n'], "_");
                out.extend_from_slice(format!("Content-Disposition: form-data; name=\"{}\"; filename=\"{safe}\"\r\n", p.name).as_bytes());
            }
            None => {
                out.extend_from_slice(format!("Content-Disposition: form-data; name=\"{}\"\r\n", p.name).as_bytes());
            }
        }
        if let Some(ct) = p.content_type {
            out.extend_from_slice(format!("Content-Type: {ct}\r\n").as_bytes());
        }
        out.extend_from_slice(b"\r\n");
        out.extend_from_slice(p.data);
        out.extend_from_slice(b"\r\n");
    }
    out.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
    (format!("multipart/form-data; boundary={boundary}"), out)
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
        }
    }
    !crc
}

fn build_tar_gz(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut tar = Vec::new();
    for &(path, data) in entries {
        let mut header = [0u8; 512];
        let name_bytes = path.as_bytes();
        let len = name_bytes.len().min(100);
        header[..len].copy_from_slice(&name_bytes[..len]);
        header[100..108].copy_from_slice(b"0000644\0");
        header[108..116].copy_from_slice(b"0000000\0");
        header[116..124].copy_from_slice(b"0000000\0");
        let size_str = format!("{:011o}\0", data.len());
        header[124..136].copy_from_slice(size_str.as_bytes());
        header[136..148].copy_from_slice(b"00000000000\0");
        header[148..156].copy_from_slice(b"        ");
        header[156] = b'0';
        header[257..263].copy_from_slice(b"ustar\0");
        header[263..265].copy_from_slice(b"00");
        let sum: u32 = header.iter().map(|&b| b as u32).sum();
        let chk = format!("{sum:06o}\0 ");
        header[148..156].copy_from_slice(chk.as_bytes());
        tar.extend_from_slice(&header);
        tar.extend_from_slice(data);
        let pad = (512 - (data.len() % 512)) % 512;
        tar.resize(tar.len() + pad, 0);
    }
    tar.resize(tar.len() + 1024, 0);
    let deflated = miniz_oxide::deflate::compress_to_vec(&tar, 6);
    let mut gz = Vec::with_capacity(10 + deflated.len() + 8);
    gz.extend_from_slice(&[0x1f, 0x8b, 0x08, 0x00, 0, 0, 0, 0, 0x00, 0xff]);
    gz.extend_from_slice(&deflated);
    gz.extend_from_slice(&crc32(&tar).to_le_bytes());
    gz.extend_from_slice(&(tar.len() as u32).to_le_bytes());
    gz
}

fn build_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut cd = Vec::new();
    for &(path, content) in entries {
        let name = path.as_bytes();
        let crc = crc32(content);
        let compressed = miniz_oxide::deflate::compress_to_vec(content, 6);
        let (method, data): (u16, &[u8]) = if compressed.len() < content.len() { (8, &compressed) } else { (0, content) };
        let offset = out.len() as u32;
        out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&method.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(content.len() as u32).to_le_bytes());
        out.extend_from_slice(&(name.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(name);
        out.extend_from_slice(data);

        cd.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        cd.extend_from_slice(&20u16.to_le_bytes());
        cd.extend_from_slice(&20u16.to_le_bytes());
        cd.extend_from_slice(&0u16.to_le_bytes());
        cd.extend_from_slice(&method.to_le_bytes());
        cd.extend_from_slice(&0u16.to_le_bytes());
        cd.extend_from_slice(&0u16.to_le_bytes());
        cd.extend_from_slice(&crc.to_le_bytes());
        cd.extend_from_slice(&(data.len() as u32).to_le_bytes());
        cd.extend_from_slice(&(content.len() as u32).to_le_bytes());
        cd.extend_from_slice(&(name.len() as u16).to_le_bytes());
        cd.extend_from_slice(&0u16.to_le_bytes());
        cd.extend_from_slice(&0u16.to_le_bytes());
        cd.extend_from_slice(&0u16.to_le_bytes());
        cd.extend_from_slice(&0u16.to_le_bytes());
        cd.extend_from_slice(&0u32.to_le_bytes());
        cd.extend_from_slice(&offset.to_le_bytes());
        cd.extend_from_slice(name);
    }
    let cd_offset = out.len() as u32;
    out.extend_from_slice(&cd);
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&(cd.len() as u32).to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

pub fn size(bytes: u64) -> String {
    match bytes {
        b if b >= 1 << 20 => format!("{:.1} MB", b as f64 / (1u64 << 20) as f64),
        b if b >= 1 << 10 => format!("{:.1} KB", b as f64 / 1024.0),
        b => format!("{b} B"),
    }
}

fn number(v: &Value) -> u64 { v.as_u64().or_else(|| v.as_str().and_then(|s| s.parse().ok())).unwrap_or(0) }

pub fn to_firestore(v: &Value) -> Value {
    match v {
        Value::Null => json!({"nullValue": null}),
        Value::Bool(b) => json!({"booleanValue": b}),
        Value::Number(n) if n.is_i64() || n.is_u64() => json!({"integerValue": n.to_string()}),
        Value::Number(n) => json!({"doubleValue": n.as_f64()}),
        Value::String(s) => json!({"stringValue": s}),
        Value::Array(a) => json!({"arrayValue": {"values": a.iter().map(to_firestore).collect::<Vec<_>>()}}),
        Value::Object(o) => json!({"mapValue": {"fields": o.iter().map(|(k, v)| (k.clone(), to_firestore(v))).collect::<Map<_, _>>()}}),
    }
}

pub fn from_firestore(v: &Value) -> Value {
    let Some((k, x)) = v.as_object().and_then(|o| o.iter().next()) else { return Value::Null };
    match k.as_str() {
        "booleanValue" => x.clone(),
        "integerValue" => x.as_str().and_then(|s| s.parse::<i64>().ok()).map(Value::from).unwrap_or_else(|| x.clone()),
        "doubleValue" => x.clone(),
        "arrayValue" => Value::Array(x.get("values").and_then(Value::as_array).map(|a| a.iter().map(from_firestore).collect()).unwrap_or_default()),
        "mapValue" => Value::Object(x.get("fields").and_then(Value::as_object).map(|o| o.iter().map(|(k, v)| (k.clone(), from_firestore(v))).collect()).unwrap_or_default()),
        "geoPointValue" => Value::String(format!("{}, {}", x["latitude"], x["longitude"])),
        "nullValue" => Value::Null,
        _ => x.clone(),
    }
}

pub fn typed(text: &str, before: Option<&Value>) -> Value {
    let t = text.trim();
    match before {
        Some(Value::Bool(_)) => Value::Bool(t == "true"),
        Some(Value::Number(_)) => t.parse::<i64>().map(Value::from).or_else(|_| t.parse::<f64>().map(Value::from)).unwrap_or(Value::String(text.into())),
        Some(Value::Null) | None if t.is_empty() => Value::Null,
        Some(Value::Array(_)) | Some(Value::Object(_)) => serde_json::from_str(t).unwrap_or(Value::String(text.into())),
        _ => Value::String(text.into()),
    }
}

pub fn shown(v: &Value) -> String {
    match v { Value::Null => "null".into(), Value::String(s) => s.clone(), other => other.to_string() }
}

impl Conn {
    pub fn kind(&self) -> Kind {
        match self {
            Conn::Firebase { .. } => Kind::Firebase,
            Conn::Supabase { .. } => Kind::Supabase,
            Conn::Appwrite { .. } => Kind::Appwrite,
            Conn::Sqlite { .. } => Kind::Sqlite,
        }
    }

    pub fn ready(&self) -> Result<(), String> {
        match self {
            Conn::Firebase { project, emulators, token, .. } => {
                if project.is_empty() { return Err("Set the Firebase project ID in Project Settings › Backend.".into()); }
                if token.is_empty() && !emulators.any() { return Err(NO_FIREBASE_ACCESS.into()); }
            }
            Conn::Supabase { url, key, .. } => {
                if url.is_empty() { return Err("Set the Supabase API URL in Project Settings › Backend.".into()); }
                if key.is_empty() { return Err(NO_ADMIN.into()); }
            }
            Conn::Appwrite { endpoint, project, key } => {
                if endpoint.is_empty() || project.is_empty() { return Err("Set the Appwrite endpoint and project ID in Project Settings › Backend.".into()); }
                if key.is_empty() { return Err(NO_ADMIN.into()); }
            }
            Conn::Sqlite { path, name } => {
                if name.trim().is_empty() && path.as_os_str().is_empty() {
                    return Err("Set the SQLite database name in Project Settings › Backend › SQLite.".into());
                }
                if let Some(parent) = path.parent() {
                    if !parent.as_os_str().is_empty() && !parent.exists() {
                        std::fs::create_dir_all(parent).map_err(|e| format!("Could not prepare SQLite folder: {e}"))?;
                    }
                }
            }
        }
        Ok(())
    }

    fn sqlite_conn(&self) -> Result<rusqlite::Connection, String> {
        let Conn::Sqlite { path, .. } = self else { unreachable!() };
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() && !parent.exists() {
                std::fs::create_dir_all(parent).map_err(|e| format!("Could not prepare SQLite folder: {e}"))?;
            }
        }
        rusqlite::Connection::open(path).map_err(|e| format!("Could not open SQLite database: {e}"))
    }

    fn firestore(&self) -> (String, Vec<(&'static str, String)>) {
        let Conn::Firebase { project, database, emulators, token, .. } = self else { unreachable!() };
        let base = match &emulators.firestore { Some(h) => format!("http://{h}/v1"), None => "https://firestore.googleapis.com/v1".into() };
        (format!("{base}/projects/{project}/databases/{}/documents", encode(database)), vec![("Authorization", format!("Bearer {}", if emulators.firestore.is_some() { "owner" } else { token }))])
    }

    fn identity(&self) -> (String, Vec<(&'static str, String)>) {
        let Conn::Firebase { project, emulators, token, .. } = self else { unreachable!() };
        let base = match &emulators.auth { Some(h) => format!("http://{h}/identitytoolkit.googleapis.com/v1"), None => "https://identitytoolkit.googleapis.com/v1".into() };
        (format!("{base}/projects/{project}"), vec![("Authorization", format!("Bearer {}", if emulators.auth.is_some() { "owner" } else { token }))])
    }

    fn google(&self) -> Result<Vec<(&'static str, String)>, String> {
        let Conn::Firebase { token, .. } = self else { unreachable!() };
        if token.is_empty() { return Err("The local emulators don't run this service: sign in with Google in Project Settings › Backend › Firebase to use your Firebase project.".into()); }
        Ok(vec![("Authorization", format!("Bearer {token}"))])
    }

    fn supa(&self) -> Vec<(&'static str, String)> {
        let Conn::Supabase { key, .. } = self else { unreachable!() };
        let mut h = vec![("apikey", key.clone())];
        if key.starts_with("eyJ") || !key.starts_with("sb_") { h.push(("Authorization", format!("Bearer {key}"))); }
        h
    }

    fn management(&self) -> Result<(String, Vec<(&'static str, String)>), String> {
        let Conn::Supabase { token, management, reference, .. } = self else { unreachable!() };
        if reference.is_empty() { return Err("Edge Functions and secrets are managed by Supabase's Management API: it needs a Supabase-hosted project (https://<ref>.supabase.co).".into()); }
        if token.is_empty() { return Err("Sign in with Supabase in Project Settings › Backend › Supabase (or add an access token) to manage Edge Functions and secrets.".into()); }
        Ok((format!("{management}/v1/projects/{reference}"), vec![("Authorization", format!("Bearer {token}"))]))
    }

    fn aw(&self) -> (String, Vec<(&'static str, String)>) {
        let Conn::Appwrite { endpoint, project, key } = self else { unreachable!() };
        (endpoint.clone(), vec![("X-Appwrite-Project", project.clone()), ("X-Appwrite-Key", key.clone()), ("X-Appwrite-Response-Format", "1.6.0".into())])
    }

    fn appwrite_add_attribute(&self, db: &str, col: &str, c: &Column) -> Result<(), String> {
        let (base, h) = self.aw();
        let attr_base = format!("{base}/databases/{}/collections/{}/attributes", encode(db), encode(col));
        let default = c.default.as_deref().map(str::trim).filter(|d| !d.is_empty());
        let allow_default = !c.required && !c.is_list;
        match c.ty.trim().to_ascii_lowercase().as_str() {
            "integer" | "int" | "int4" | "int8" | "bigint" => {
                let mut body = json!({"key": c.name, "required": c.required, "array": c.is_list});
                if allow_default {
                    if let Some(n) = default.and_then(|d| d.parse::<i64>().ok()) { body["default"] = json!(n); }
                }
                call("POST", &format!("{attr_base}/integer"), &h, Some(body.to_string()))?;
            }
            "double" | "float" | "float8" | "real" | "numeric" => {
                let mut body = json!({"key": c.name, "required": c.required, "array": c.is_list});
                if allow_default {
                    if let Some(n) = default.and_then(|d| d.parse::<f64>().ok()) { body["default"] = json!(n); }
                }
                call("POST", &format!("{attr_base}/float"), &h, Some(body.to_string()))?;
            }
            "boolean" | "bool" => {
                let mut body = json!({"key": c.name, "required": c.required, "array": c.is_list});
                if allow_default {
                    if let Some(b) = default.and_then(|d| d.parse::<bool>().ok()) { body["default"] = json!(b); }
                }
                call("POST", &format!("{attr_base}/boolean"), &h, Some(body.to_string()))?;
            }
            "datetime" | "timestamp" | "timestamptz" | "date" => {
                let mut body = json!({"key": c.name, "required": c.required, "array": c.is_list});
                if allow_default {
                    if let Some(d) = default { body["default"] = json!(d); }
                }
                call("POST", &format!("{attr_base}/datetime"), &h, Some(body.to_string()))?;
            }
            _ => {
                let mut body = json!({"key": c.name, "size": 1024, "required": c.required, "array": c.is_list});
                if allow_default {
                    if let Some(d) = default { body["default"] = json!(d); }
                }
                call("POST", &format!("{attr_base}/string"), &h, Some(body.to_string()))?;
            }
        }
        Ok(())
    }

    pub fn tables(&self, known: &[String]) -> Result<Vec<Table>, String> {
        self.ready()?;
        let mut out: Vec<Table> = known.iter().map(|n| Table { id: n.clone(), name: n.clone(), count: None }).collect();
        let add = |out: &mut Vec<Table>, t: Table| match out.iter_mut().find(|o| o.id == t.id) { Some(o) => *o = t, None => out.push(t) };
        match self {
            Conn::Firebase { .. } => {
                let (base, h) = self.firestore();
                let ids = json_of(call("POST", &format!("{base}:listCollectionIds"), &h, Some("{}".into()))?)?;
                let mut names: Vec<String> = ids["collectionIds"].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect()).unwrap_or_default();
                for k in known { if !names.contains(k) { names.push(k.clone()); } }
                for name in names {
                    let body = json!({"structuredAggregationQuery": {"structuredQuery": {"from": [{"collectionId": name}]}, "aggregations": [{"alias": "n", "count": {}}]}});
                    let count = call("POST", &format!("{base}:runAggregationQuery"), &h, Some(body.to_string())).ok().and_then(|r| json_of(r).ok())
                        .and_then(|v| v.pointer("/0/result/aggregateFields/n/integerValue").map(number));
                    add(&mut out, Table { id: name.clone(), name, count });
                }
            }
            Conn::Supabase { url, .. } => {
                let spec = match call("GET", &format!("{url}/rest/v1/"), &self.supa(), None) {
                    Ok(r) => json_of(r)?,
                    Err(e) if known.is_empty() => return Err(e),
                    Err(_) => Value::Null,
                };
                let mut names: Vec<String> = spec["definitions"].as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
                for k in known { if !names.contains(k) { names.push(k.clone()); } }
                for name in names {
                    let mut h = self.supa();
                    h.push(("Prefer", "count=exact".into()));
                    h.push(("Range", "0-0".into()));
                    let count = call("GET", &format!("{url}/rest/v1/{}?select=*", encode(&name)), &h, None).ok()
                        .and_then(|r| r.range).and_then(|r| r.rsplit('/').next().and_then(|n| n.parse().ok()));
                    add(&mut out, Table { id: name.clone(), name, count });
                }
            }
            Conn::Appwrite { .. } => {
                let (base, h) = self.aw();
                let dbs = json_of(call("GET", &format!("{base}/databases"), &h, None)?)?;
                for db in dbs["databases"].as_array().cloned().unwrap_or_default() {
                    let db_id = str_at(&db, "/$id").to_string();
                    let cols = json_of(call("GET", &format!("{base}/databases/{db_id}/collections"), &h, None)?)?;
                    for c in cols["collections"].as_array().cloned().unwrap_or_default() {
                        let id = format!("{db_id}/{}", str_at(&c, "/$id"));
                        let count = call("GET", &format!("{base}/databases/{id_path}/documents?queries[]={q}", id_path = id.replace('/', "/collections/"), q = encode("{\"method\":\"limit\",\"values\":[1]}")), &h, None).ok()
                            .and_then(|r| json_of(r).ok()).map(|v| number(&v["total"]));
                        add(&mut out, Table { id, name: str_at(&c, "/name").to_string(), count });
                    }
                }
            }
            Conn::Sqlite { .. } => {
                let conn = self.sqlite_conn()?;
                let mut stmt = conn.prepare("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name")
                    .map_err(|e| format!("SQLite tables query failed: {e}"))?;
                let names: Vec<String> = stmt.query_map(rusqlite::params![], |r| r.get(0))
                    .map_err(|e| format!("SQLite tables query failed: {e}"))?
                    .collect::<Result<Vec<_>, _>>()
                    .map_err(|e| format!("SQLite tables query failed: {e}"))?;
                for name in names {
                    let count = quote_ident(&name).ok().and_then(|q| {
                        conn.query_row(&format!("SELECT COUNT(*) FROM {q}"), rusqlite::params![], |r| r.get::<_, i64>(0)).ok()
                    }).map(|n| n.max(0) as u64);
                    add(&mut out, Table { id: name.clone(), name, count });
                }
            }
        }
        Ok(out)
    }

    pub fn rows(&self, table: &str) -> Result<Vec<Row>, String> {
        self.ready()?;
        match self {
            Conn::Firebase { .. } => {
                let (base, h) = self.firestore();
                let v = json_of(call("GET", &format!("{base}/{}?pageSize={LIMIT}", encode(table)), &h, None)?)?;
                Ok(v["documents"].as_array().cloned().unwrap_or_default().iter().map(|d| Row {
                    id: str_at(d, "/name").rsplit('/').next().unwrap_or("").to_string(),
                    values: d["fields"].as_object().map(|o| o.iter().map(|(k, v)| (k.clone(), from_firestore(v))).collect()).unwrap_or_default(),
                }).collect())
            }
            Conn::Supabase { url, .. } => {
                let v = json_of(call("GET", &format!("{url}/rest/v1/{}?select=*&limit={LIMIT}", encode(table)), &self.supa(), None)?)?;
                Ok(v.as_array().cloned().unwrap_or_default().into_iter().map(|r| {
                    let values = r.as_object().cloned().unwrap_or_default();
                    Row { id: values.get("id").map(shown).unwrap_or_default(), values }
                }).collect())
            }
            Conn::Appwrite { .. } => {
                let (base, h) = self.aw();
                let v = json_of(call("GET", &format!("{base}/databases/{}/documents?queries[]={}", table.replace('/', "/collections/"), encode("limit(100)")), &h, None)?)?;
                Ok(v["documents"].as_array().cloned().unwrap_or_default().into_iter().map(|d| Row {
                    id: str_at(&d, "/$id").to_string(),
                    values: d.as_object().map(|o| o.iter().filter(|(k, _)| !k.starts_with('$')).map(|(k, v)| (k.clone(), v.clone())).collect()).unwrap_or_default(),
                }).collect())
            }
            Conn::Sqlite { .. } => {
                let conn = self.sqlite_conn()?;
                let q = quote_ident(table)?;
                let has_id = sqlite_id_info(&conn, table)?.is_some();
                let sql = if has_id {
                    format!("SELECT * FROM {q} LIMIT {LIMIT}")
                } else {
                    format!("SELECT rowid AS _rowid_, * FROM {q} LIMIT {LIMIT}")
                };
                let mut stmt = match conn.prepare(&sql) {
                    Ok(s) => s,
                    Err(_) if !has_id => conn.prepare(&format!("SELECT * FROM {q} LIMIT {LIMIT}"))
                        .map_err(|e| format!("SQLite read failed: {e}"))?,
                    Err(e) => return Err(format!("SQLite read failed: {e}")),
                };
                let cols: Vec<String> = stmt.column_names().into_iter().map(str::to_string).collect();
                let mut rows_iter = stmt.query(rusqlite::params![]).map_err(|e| format!("SQLite read failed: {e}"))?;
                let mut out = Vec::new();
                while let Some(r) = rows_iter.next().map_err(|e| format!("SQLite read failed: {e}"))? {
                    let mut values = Map::new();
                    let mut rowid = String::new();
                    for (i, col) in cols.iter().enumerate() {
                        let val = sql_to_json(r.get_ref(i).map_err(|e| format!("SQLite read failed: {e}"))?);
                        if col == "_rowid_" {
                            rowid = shown(&val);
                        } else {
                            values.insert(col.clone(), val);
                        }
                    }
                    let id = values.get("id").map(shown).unwrap_or(rowid);
                    out.push(Row { id, values });
                }
                Ok(out)
            }
        }
    }

    pub fn save_row(&self, table: &str, id: Option<&str>, values: &Map<String, Value>) -> Result<(), String> {
        self.ready()?;
        match self {
            Conn::Firebase { .. } => {
                let (base, h) = self.firestore();
                let body = json!({"fields": values.iter().map(|(k, v)| (k.clone(), to_firestore(v))).collect::<Map<_, _>>()}).to_string();
                match id {
                    Some(id) => {
                        let mask: Vec<String> = values.keys().map(|k| format!("updateMask.fieldPaths={}", encode(k))).collect();
                        call("PATCH", &format!("{base}/{}/{}?{}", encode(table), encode(id), mask.join("&")), &h, Some(body))?;
                    }
                    None => { call("POST", &format!("{base}/{}", encode(table)), &h, Some(body))?; }
                }
            }
            Conn::Supabase { url, .. } => {
                let mut h = self.supa();
                h.push(("Prefer", "return=minimal".into()));
                let body = Value::Object(values.clone()).to_string();
                match id {
                    Some(id) => { call("PATCH", &format!("{url}/rest/v1/{}?id=eq.{}", encode(table), encode(id)), &h, Some(body))?; }
                    None => { call("POST", &format!("{url}/rest/v1/{}", encode(table)), &h, Some(body))?; }
                }
            }
            Conn::Appwrite { .. } => {
                let (base, h) = self.aw();
                let path = format!("{base}/databases/{}/documents", table.replace('/', "/collections/"));
                match id {
                    Some(id) => { call("PATCH", &format!("{path}/{id}"), &h, Some(json!({"data": values}).to_string()))?; }
                    None => { call("POST", &path, &h, Some(json!({"documentId": "unique()", "data": values}).to_string()))?; }
                }
            }
            Conn::Sqlite { .. } => {
                let conn = self.sqlite_conn()?;
                let q = quote_ident(table)?;
                match id {
                    Some(row_id) => {
                        if values.is_empty() { return Ok(()); }
                        let id_info = sqlite_id_info(&conn, table)?;
                        let (where_col, is_int) = match id_info {
                            Some(is_int) => ("\"id\"", is_int),
                            None => ("rowid", true),
                        };
                        let mut sets = Vec::with_capacity(values.len());
                        let mut params = Vec::with_capacity(values.len() + 1);
                        for (k, v) in values {
                            sets.push(format!("{} = ?", quote_ident(k)?));
                            params.push(json_to_sql(v));
                        }
                        params.push(id_param(row_id, is_int));
                        let sql = format!("UPDATE {q} SET {} WHERE {where_col} = ?", sets.join(", "));
                        conn.execute(&sql, rusqlite::params_from_iter(params))
                            .map_err(|e| format!("SQLite update failed: {e}"))?;
                    }
                    None => {
                        if values.is_empty() {
                            conn.execute(&format!("INSERT INTO {q} DEFAULT VALUES"), rusqlite::params![])
                                .map_err(|e| format!("SQLite insert failed: {e}"))?;
                        } else {
                            let mut cols = Vec::with_capacity(values.len());
                            let mut placeholders = Vec::with_capacity(values.len());
                            let mut params = Vec::with_capacity(values.len());
                            for (k, v) in values {
                                cols.push(quote_ident(k)?);
                                placeholders.push("?");
                                params.push(json_to_sql(v));
                            }
                            let sql = format!("INSERT INTO {q} ({}) VALUES ({})", cols.join(", "), placeholders.join(", "));
                            conn.execute(&sql, rusqlite::params_from_iter(params))
                                .map_err(|e| format!("SQLite insert failed: {e}"))?;
                        }
                    }
                }
            }
        }
        Ok(())
    }

    pub fn delete_row(&self, table: &str, id: &str) -> Result<(), String> {
        self.ready()?;
        match self {
            Conn::Firebase { .. } => { let (base, h) = self.firestore(); call("DELETE", &format!("{base}/{}/{}", encode(table), encode(id)), &h, None)?; }
            Conn::Supabase { url, .. } => { call("DELETE", &format!("{url}/rest/v1/{}?id=eq.{}", encode(table), encode(id)), &self.supa(), None)?; }
            Conn::Appwrite { .. } => { let (base, h) = self.aw(); call("DELETE", &format!("{base}/databases/{}/documents/{id}", table.replace('/', "/collections/")), &h, None)?; }
            Conn::Sqlite { .. } => {
                let conn = self.sqlite_conn()?;
                let q = quote_ident(table)?;
                let (where_col, is_int) = match sqlite_id_info(&conn, table)? {
                    Some(is_int) => ("\"id\"", is_int),
                    None => ("rowid", true),
                };
                conn.execute(&format!("DELETE FROM {q} WHERE {where_col} = ?"), rusqlite::params![id_param(id, is_int)])
                    .map_err(|e| format!("SQLite delete failed: {e}"))?;
            }
        }
        Ok(())
    }

    pub fn table_schema(&self, table: &str) -> Result<TableSchema, String> {
        self.ready()?;
        match self {
            Conn::Firebase { .. } => {
                let rows = self.rows(table)?;
                let mut cols: BTreeMap<String, Column> = BTreeMap::new();
                for row in rows.iter().take(20) {
                    for (k, v) in &row.values {
                        let (ty, is_list) = infer_type(v);
                        cols.entry(k.clone())
                            .and_modify(|c| {
                                if c.ty == "String" && !c.is_list && (ty != "String" || is_list) {
                                    c.ty = ty.into();
                                    c.is_list = is_list;
                                }
                            })
                            .or_insert_with(|| Column { name: k.clone(), ty: ty.into(), required: false, is_list, default: None });
                    }
                }
                Ok(TableSchema { id: table.into(), name: table.into(), columns: cols.into_values().collect() })
            }
            Conn::Supabase { url, .. } => {
                let (schema, tbl) = split_pg_table(table);
                if self.management().is_ok() {
                    let sql = format!(
                        "SELECT column_name, data_type, is_nullable, column_default FROM information_schema.columns WHERE table_schema = '{}' AND table_name = '{}' ORDER BY ordinal_position;",
                        schema.replace('\'', "''"),
                        tbl.replace('\'', "''"),
                    );
                    if let Ok(Value::Array(rows)) = self.run_sql(&sql) {
                        if !rows.is_empty() {
                            let columns = rows.iter().map(|r| {
                                let ty = str_at(r, "/data_type").to_string();
                                let is_list = ty.eq_ignore_ascii_case("ARRAY") || ty.starts_with('_');
                                Column {
                                    name: str_at(r, "/column_name").to_string(),
                                    ty,
                                    required: str_at(r, "/is_nullable").eq_ignore_ascii_case("NO"),
                                    is_list,
                                    default: r.get("column_default").and_then(Value::as_str).map(str::to_string),
                                }
                            }).collect();
                            return Ok(TableSchema { id: table.into(), name: tbl.into(), columns });
                        }
                    }
                }
                let spec = json_of(call("GET", &format!("{url}/rest/v1/"), &self.supa(), None)?)?;
                let def = &spec["definitions"][tbl];
                let req: Vec<String> = def["required"].as_array()
                    .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
                    .unwrap_or_default();
                let columns = def["properties"].as_object().map(|props| {
                    props.iter().map(|(k, p)| {
                        let is_list = p["type"].as_str() == Some("array");
                        let ty = p["format"].as_str().or_else(|| p["type"].as_str()).unwrap_or("text").to_string();
                        Column {
                            name: k.clone(),
                            ty,
                            required: req.contains(k),
                            is_list,
                            default: p.get("default").filter(|d| !d.is_null()).map(shown),
                        }
                    }).collect()
                }).unwrap_or_default();
                Ok(TableSchema { id: table.into(), name: tbl.into(), columns })
            }
            Conn::Appwrite { .. } => {
                let (db, col) = split_aw_table(table)?;
                let (base, h) = self.aw();
                let v = json_of(call("GET", &format!("{base}/databases/{}/collections/{}/attributes", encode(db), encode(col)), &h, None)?)?;
                let columns = v["attributes"].as_array().cloned().unwrap_or_default().iter().map(|a| Column {
                    name: str_at(a, "/key").to_string(),
                    ty: str_at(a, "/type").to_string(),
                    required: a["required"].as_bool().unwrap_or(false),
                    is_list: a["array"].as_bool().unwrap_or(false),
                    default: a.get("default").filter(|d| !d.is_null()).map(shown),
                }).collect();
                Ok(TableSchema { id: table.into(), name: col.into(), columns })
            }
            Conn::Sqlite { .. } => {
                let conn = self.sqlite_conn()?;
                let mut stmt = conn.prepare(&format!("PRAGMA table_info({})", quote_ident(table)?))
                    .map_err(|e| format!("SQLite schema query failed: {e}"))?;
                let columns = stmt.query_map(rusqlite::params![], |r| {
                    let name: String = r.get(1)?;
                    let ty: String = r.get(2)?;
                    let notnull: i64 = r.get(3)?;
                    let default: Option<String> = r.get(4)?;
                    let pk: i64 = r.get(5)?;
                    Ok(Column {
                        name,
                        ty: if ty.is_empty() { "TEXT".into() } else { ty },
                        required: notnull != 0 || pk != 0,
                        is_list: false,
                        default,
                    })
                }).map_err(|e| format!("SQLite schema query failed: {e}"))?
                    .collect::<Result<Vec<_>, _>>()
                    .map_err(|e| format!("SQLite schema query failed: {e}"))?;
                Ok(TableSchema { id: table.into(), name: table.into(), columns })
            }
        }
    }

    pub fn create_table(&self, name: &str, columns: &[Column], database: Option<&str>) -> Result<Table, String> {
        self.ready()?;
        let name = name.trim();
        if name.is_empty() { return Err("Table name cannot be empty.".into()); }
        match self {
            Conn::Firebase { .. } => Ok(Table { id: name.into(), name: name.into(), count: Some(0) }),
            Conn::Supabase { .. } => {
                let schema = database.map(str::trim).filter(|s| !s.is_empty()).unwrap_or("public");
                let has_id = columns.iter().any(|c| c.name.eq_ignore_ascii_case("id"));
                let has_created = columns.iter().any(|c| c.name.eq_ignore_ascii_case("created_at"));
                let mut defs = Vec::new();
                if !has_id { defs.push("id uuid PRIMARY KEY DEFAULT gen_random_uuid()".into()); }
                if !has_created { defs.push("created_at timestamptz NOT NULL DEFAULT now()".into()); }
                for col in columns { defs.push(pg_col_def(col)?); }
                let sql = format!("CREATE TABLE IF NOT EXISTS {}.{} ({});", quote_ident(schema)?, quote_ident(name)?, defs.join(", "));
                self.run_sql(&sql)?;
                Ok(Table { id: name.into(), name: name.into(), count: Some(0) })
            }
            Conn::Appwrite { .. } => {
                let (base, h) = self.aw();
                let db = match database.map(str::trim).filter(|s| !s.is_empty()) {
                    Some(d) => d.to_string(),
                    None => {
                        let dbs = json_of(call("GET", &format!("{base}/databases"), &h, None)?)?;
                        if let Some(first) = dbs["databases"].as_array().and_then(|a| a.first()).map(|d| str_at(d, "/$id")).filter(|s| !s.is_empty()) {
                            first.to_string()
                        } else {
                            call("POST", &format!("{base}/databases"), &h, Some(json!({"databaseId": "main", "name": "Main"}).to_string()))?;
                            "main".to_string()
                        }
                    }
                };
                let col_id: String = slug(name).chars().take(36).collect();
                let body = json!({
                    "collectionId": col_id,
                    "name": name,
                    "permissions": ["read(\"users\")", "create(\"users\")", "update(\"users\")", "delete(\"users\")"]
                });
                call("POST", &format!("{base}/databases/{}/collections", encode(&db)), &h, Some(body.to_string()))?;
                for col in columns {
                    self.appwrite_add_attribute(&db, &col_id, col)?;
                }
                Ok(Table { id: format!("{db}/{col_id}"), name: name.into(), count: Some(0) })
            }
            Conn::Sqlite { .. } => {
                let conn = self.sqlite_conn()?;
                let has_id = columns.iter().any(|c| c.name.eq_ignore_ascii_case("id"));
                let mut defs = Vec::new();
                if !has_id { defs.push("id INTEGER PRIMARY KEY AUTOINCREMENT".into()); }
                for col in columns { defs.push(sqlite_col_def(col, false)?); }
                let sql = format!("CREATE TABLE IF NOT EXISTS {} ({});", quote_ident(name)?, defs.join(", "));
                conn.execute_batch(&sql).map_err(|e| format!("SQLite create table failed: {e}"))?;
                Ok(Table { id: name.into(), name: name.into(), count: Some(0) })
            }
        }
    }

    pub fn alter_table(&self, table: &str, add_columns: &[Column], drop_columns: &[String], rename: Option<&str>) -> Result<(), String> {
        self.ready()?;
        match self {
            Conn::Firebase { .. } => Ok(()),
            Conn::Supabase { .. } => {
                let (schema, tbl) = split_pg_table(table);
                let q_schema = quote_ident(schema)?;
                let q_tbl = quote_ident(tbl)?;
                let mut stmts = Vec::new();
                for col in add_columns {
                    stmts.push(format!("ALTER TABLE {q_schema}.{q_tbl} ADD COLUMN IF NOT EXISTS {};", pg_col_def(col)?));
                }
                for col in drop_columns {
                    stmts.push(format!("ALTER TABLE {q_schema}.{q_tbl} DROP COLUMN IF EXISTS {};", quote_ident(col)?));
                }
                if let Some(new_name) = rename.map(str::trim).filter(|s| !s.is_empty() && *s != tbl) {
                    stmts.push(format!("ALTER TABLE {q_schema}.{q_tbl} RENAME TO {};", quote_ident(new_name)?));
                }
                if !stmts.is_empty() {
                    self.run_sql(&stmts.join("\n"))?;
                }
                Ok(())
            }
            Conn::Appwrite { .. } => {
                let (db, col) = split_aw_table(table)?;
                let (base, h) = self.aw();
                for c in add_columns {
                    self.appwrite_add_attribute(db, col, c)?;
                }
                for c in drop_columns {
                    call("DELETE", &format!("{base}/databases/{}/collections/{}/attributes/{}", encode(db), encode(col), encode(c)), &h, None)?;
                }
                if let Some(new_name) = rename.map(str::trim).filter(|s| !s.is_empty()) {
                    call("PUT", &format!("{base}/databases/{}/collections/{}", encode(db), encode(col)), &h, Some(json!({"name": new_name}).to_string()))?;
                }
                Ok(())
            }
            Conn::Sqlite { .. } => {
                let conn = self.sqlite_conn()?;
                let q_tbl = quote_ident(table)?;
                for col in add_columns {
                    let sql = format!("ALTER TABLE {q_tbl} ADD COLUMN {};", sqlite_col_def(col, true)?);
                    conn.execute_batch(&sql).map_err(|e| format!("SQLite alter table failed: {e}"))?;
                }
                for col in drop_columns {
                    let sql = format!("ALTER TABLE {q_tbl} DROP COLUMN {};", quote_ident(col)?);
                    conn.execute_batch(&sql).map_err(|e| format!("SQLite alter table failed: {e}"))?;
                }
                if let Some(new_name) = rename.map(str::trim).filter(|s| !s.is_empty() && *s != table) {
                    let sql = format!("ALTER TABLE {q_tbl} RENAME TO {};", quote_ident(new_name)?);
                    conn.execute_batch(&sql).map_err(|e| format!("SQLite rename table failed: {e}"))?;
                }
                Ok(())
            }
        }
    }

    pub fn delete_table(&self, table: &str) -> Result<(), String> {
        self.ready()?;
        match self {
            Conn::Firebase { .. } => {
                for row in self.rows(table)? {
                    self.delete_row(table, &row.id)?;
                }
                Ok(())
            }
            Conn::Supabase { .. } => {
                let (schema, tbl) = split_pg_table(table);
                self.run_sql(&format!("DROP TABLE IF EXISTS {}.{} CASCADE;", quote_ident(schema)?, quote_ident(tbl)?))?;
                Ok(())
            }
            Conn::Appwrite { .. } => {
                let (db, col) = split_aw_table(table)?;
                let (base, h) = self.aw();
                call("DELETE", &format!("{base}/databases/{}/collections/{}", encode(db), encode(col)), &h, None)?;
                Ok(())
            }
            Conn::Sqlite { .. } => {
                self.sqlite_conn()?
                    .execute_batch(&format!("DROP TABLE IF EXISTS {};", quote_ident(table)?))
                    .map_err(|e| format!("SQLite drop table failed: {e}"))?;
                Ok(())
            }
        }
    }

    pub fn run_sql(&self, sql: &str) -> Result<Value, String> {
        self.ready()?;
        match self {
            Conn::Supabase { .. } => {
                let (base, h) = self.management()?;
                json_of(call("POST", &format!("{base}/database/query"), &h, Some(json!({"query": sql}).to_string()))?)
            }
            Conn::Sqlite { .. } => {
                let conn = self.sqlite_conn()?;
                let first = sql.trim_start().split(|c: char| !c.is_ascii_alphabetic()).next().unwrap_or("").to_ascii_uppercase();
                if matches!(first.as_str(), "SELECT" | "PRAGMA" | "WITH" | "EXPLAIN") {
                    let mut stmt = conn.prepare(sql).map_err(|e| format!("SQLite query failed: {e}"))?;
                    let cols: Vec<String> = stmt.column_names().into_iter().map(str::to_string).collect();
                    let mut rows_iter = stmt.query(rusqlite::params![]).map_err(|e| format!("SQLite query failed: {e}"))?;
                    let mut out = Vec::new();
                    while let Some(r) = rows_iter.next().map_err(|e| format!("SQLite query failed: {e}"))? {
                        let mut obj = Map::new();
                        for (i, col) in cols.iter().enumerate() {
                            obj.insert(col.clone(), sql_to_json(r.get_ref(i).map_err(|e| format!("SQLite query failed: {e}"))?));
                        }
                        out.push(Value::Object(obj));
                    }
                    Ok(Value::Array(out))
                } else {
                    conn.execute_batch(sql).map_err(|e| format!("SQLite query failed: {e}"))?;
                    Ok(json!({"ok": true}))
                }
            }
            Conn::Firebase { .. } | Conn::Appwrite { .. } => Err("SQL queries are supported on Supabase and SQLite.".into()),
        }
    }

    pub fn buckets(&self) -> Result<Vec<Item>, String> {
        self.ready()?;
        match self {
            Conn::Firebase { bucket, project, emulators, token, .. } => {
                if !bucket.is_empty() || emulators.storage.is_some() || token.is_empty() {
                    return Ok(if bucket.is_empty() { vec![] } else { vec![Item { id: bucket.clone(), name: bucket.clone(), detail: "Cloud Storage".into() }] });
                }
                let gcs = std::env::var("FULLAPP_GCS_API").unwrap_or_else(|_| "https://storage.googleapis.com".into());
                let v = json_of(call("GET", &format!("{}/storage/v1/b?project={}", gcs.trim_end_matches('/'), encode(project)), &self.google()?, None)?)?;
                Ok(v["items"].as_array().cloned().unwrap_or_default().iter().map(|b| Item { id: str_at(b, "/name").into(), name: str_at(b, "/name").into(), detail: format!("Cloud Storage · {}", str_at(b, "/location")) }).collect())
            }
            Conn::Supabase { url, .. } => {
                let v = json_of(call("GET", &format!("{url}/storage/v1/bucket"), &self.supa(), None)?)?;
                Ok(v.as_array().cloned().unwrap_or_default().iter().map(|b| Item { id: str_at(b, "/id").into(), name: str_at(b, "/name").into(), detail: if b["public"].as_bool() == Some(true) { "Public".into() } else { "Private".into() } }).collect())
            }
            Conn::Appwrite { .. } => {
                let (base, h) = self.aw();
                let v = json_of(call("GET", &format!("{base}/storage/buckets"), &h, None)?)?;
                Ok(v["buckets"].as_array().cloned().unwrap_or_default().iter().map(|b| Item { id: str_at(b, "/$id").into(), name: str_at(b, "/name").into(), detail: if b["enabled"].as_bool() == Some(false) { "Disabled".into() } else { "Enabled".into() } }).collect())
            }
            Conn::Sqlite { .. } => Ok(vec![]),
        }
    }

    pub fn create_bucket(&self, name: &str, public: bool) -> Result<Item, String> {
        self.ready()?;
        let name = name.trim();
        if name.is_empty() { return Err("Bucket name cannot be empty.".into()); }
        match self {
            Conn::Firebase { project, .. } => {
                let h = self.google()?;
                let gcs = std::env::var("FULLAPP_GCS_API").unwrap_or_else(|_| "https://storage.googleapis.com".into());
                let v = json_of(call("POST", &format!("{}/storage/v1/b?project={}", gcs.trim_end_matches('/'), encode(project)), &h, Some(json!({"name": name}).to_string()))?)?;
                let id = if str_at(&v, "/name").is_empty() { name.to_string() } else { str_at(&v, "/name").to_string() };
                Ok(Item { id: id.clone(), name: id, detail: "Cloud Storage".into() })
            }
            Conn::Supabase { url, .. } => {
                let v = json_of(call("POST", &format!("{url}/storage/v1/bucket"), &self.supa(), Some(json!({"id": name, "name": name, "public": public}).to_string()))?)?;
                let id = if str_at(&v, "/name").is_empty() { name.to_string() } else { str_at(&v, "/name").to_string() };
                Ok(Item { id, name: name.into(), detail: if public { "Public".into() } else { "Private".into() } })
            }
            Conn::Appwrite { .. } => {
                let (base, h) = self.aw();
                let id: String = slug(name).chars().take(36).collect();
                let permissions = if public {
                    vec!["read(\"any\")", "create(\"users\")", "update(\"users\")", "delete(\"users\")"]
                } else {
                    vec!["read(\"users\")", "create(\"users\")", "update(\"users\")", "delete(\"users\")"]
                };
                let body = json!({"bucketId": id, "name": name, "fileSecurity": false, "enabled": true, "permissions": permissions});
                let v = json_of(call("POST", &format!("{base}/storage/buckets"), &h, Some(body.to_string()))?)?;
                let out_id = if str_at(&v, "/$id").is_empty() { id } else { str_at(&v, "/$id").to_string() };
                Ok(Item { id: out_id, name: name.into(), detail: "Enabled".into() })
            }
            Conn::Sqlite { .. } => Err("Storage buckets are not used by SQLite.".into()),
        }
    }

    pub fn delete_bucket(&self, bucket: &str) -> Result<(), String> {
        self.ready()?;
        match self {
            Conn::Firebase { .. } => {
                let h = self.google()?;
                let gcs = std::env::var("FULLAPP_GCS_API").unwrap_or_else(|_| "https://storage.googleapis.com".into());
                call("DELETE", &format!("{}/storage/v1/b/{}", gcs.trim_end_matches('/'), encode(bucket)), &h, None)?;
            }
            Conn::Supabase { url, .. } => {
                call("DELETE", &format!("{url}/storage/v1/bucket/{}", encode(bucket)), &self.supa(), None)?;
            }
            Conn::Appwrite { .. } => {
                let (base, h) = self.aw();
                call("DELETE", &format!("{base}/storage/buckets/{}", encode(bucket)), &h, None)?;
            }
            Conn::Sqlite { .. } => return Err("Storage buckets are not used by SQLite.".into()),
        }
        Ok(())
    }

    pub fn files(&self, bucket: &str) -> Result<Vec<Item>, String> {
        self.ready()?;
        match self {
            Conn::Firebase { emulators, token, .. } => {
                let base = match &emulators.storage { Some(h) => format!("http://{h}"), None => "https://firebasestorage.googleapis.com".into() };
                let h = vec![("Authorization", format!("Bearer {}", if emulators.storage.is_some() { "owner" } else { token }))];
                let v = json_of(call("GET", &format!("{base}/v0/b/{}/o", encode(bucket)), &h, None)?)?;
                Ok(v["items"].as_array().cloned().unwrap_or_default().iter().map(|f| Item { id: str_at(f, "/name").into(), name: str_at(f, "/name").into(), detail: format!("{} · {}", size(number(&f["size"])), str_at(f, "/contentType")) }).collect())
            }
            Conn::Supabase { url, .. } => {
                let v = json_of(call("POST", &format!("{url}/storage/v1/object/list/{}", encode(bucket)), &self.supa(), Some(json!({"prefix": "", "limit": LIMIT}).to_string()))?)?;
                Ok(v.as_array().cloned().unwrap_or_default().iter().map(|f| Item { id: str_at(f, "/name").into(), name: str_at(f, "/name").into(), detail: format!("{} · {}", size(number(&f["metadata"]["size"])), str_at(f, "/metadata/mimetype")) }).collect())
            }
            Conn::Appwrite { .. } => {
                let (base, h) = self.aw();
                let v = json_of(call("GET", &format!("{base}/storage/buckets/{bucket}/files"), &h, None)?)?;
                Ok(v["files"].as_array().cloned().unwrap_or_default().iter().map(|f| Item { id: str_at(f, "/$id").into(), name: str_at(f, "/name").into(), detail: format!("{} · {}", size(number(&f["sizeOriginal"])), str_at(f, "/mimeType")) }).collect())
            }
            Conn::Sqlite { .. } => Ok(vec![]),
        }
    }

    pub fn upload_file(&self, bucket: &str, path: &str, bytes: &[u8], content_type: &str) -> Result<Item, String> {
        self.ready()?;
        match self {
            Conn::Firebase { emulators, token, .. } => {
                let base = match &emulators.storage { Some(h) => format!("http://{h}"), None => "https://firebasestorage.googleapis.com".into() };
                let h = vec![("Authorization", format!("Bearer {}", if emulators.storage.is_some() { "owner" } else { token }))];
                let url = format!("{base}/v0/b/{}/o?uploadType=media&name={}", encode(bucket), encode(path));
                let v = json_of(call_bytes("POST", &url, &h, content_type, bytes.to_vec())?)?;
                let name = if str_at(&v, "/name").is_empty() { path.to_string() } else { str_at(&v, "/name").to_string() };
                Ok(Item { id: name.clone(), name, detail: format!("{} · {content_type}", size(bytes.len() as u64)) })
            }
            Conn::Supabase { url, .. } => {
                let mut h = self.supa();
                h.push(("x-upsert", "true".into()));
                let clean = path.trim_start_matches('/');
                call_bytes("POST", &format!("{url}/storage/v1/object/{}/{clean}", encode(bucket)), &h, content_type, bytes.to_vec())?;
                Ok(Item { id: clean.into(), name: clean.into(), detail: format!("{} · {content_type}", size(bytes.len() as u64)) })
            }
            Conn::Appwrite { .. } => {
                let (base, h) = self.aw();
                let filename = path.rsplit('/').next().unwrap_or(path);
                let (ct, body) = multipart_body(&[
                    Part { name: "fileId", filename: None, content_type: None, data: b"unique()" },
                    Part { name: "file", filename: Some(filename), content_type: Some(content_type), data: bytes },
                ]);
                let v = json_of(call_bytes("POST", &format!("{base}/storage/buckets/{}/files", encode(bucket)), &h, &ct, body)?)?;
                let id = if str_at(&v, "/$id").is_empty() { filename.to_string() } else { str_at(&v, "/$id").to_string() };
                let name = if str_at(&v, "/name").is_empty() { filename.to_string() } else { str_at(&v, "/name").to_string() };
                Ok(Item { id, name, detail: format!("{} · {content_type}", size(bytes.len() as u64)) })
            }
            Conn::Sqlite { .. } => Err("File storage is not used by SQLite.".into()),
        }
    }

    pub fn delete_file(&self, bucket: &str, file_id: &str) -> Result<(), String> {
        self.ready()?;
        match self {
            Conn::Firebase { emulators, token, .. } => {
                let base = match &emulators.storage { Some(h) => format!("http://{h}"), None => "https://firebasestorage.googleapis.com".into() };
                let h = vec![("Authorization", format!("Bearer {}", if emulators.storage.is_some() { "owner" } else { token }))];
                call("DELETE", &format!("{base}/v0/b/{}/o/{}", encode(bucket), encode(file_id)), &h, None)?;
            }
            Conn::Supabase { url, .. } => {
                call("DELETE", &format!("{url}/storage/v1/object/{}/{}", encode(bucket), file_id.trim_start_matches('/')), &self.supa(), None)?;
            }
            Conn::Appwrite { .. } => {
                let (base, h) = self.aw();
                call("DELETE", &format!("{base}/storage/buckets/{}/files/{}", encode(bucket), encode(file_id)), &h, None)?;
            }
            Conn::Sqlite { .. } => return Err("File storage is not used by SQLite.".into()),
        }
        Ok(())
    }

    pub fn users(&self) -> Result<Vec<Item>, String> {
        self.ready()?;
        match self {
            Conn::Firebase { .. } => {
                let (base, h) = self.identity();
                let v = json_of(call("POST", &format!("{base}/accounts:query"), &h, Some(json!({"returnUserInfo": true}).to_string()))?)?;
                Ok(v["userInfo"].as_array().cloned().unwrap_or_default().iter().map(|u| Item { id: str_at(u, "/localId").into(), name: str_at(u, "/email").into(), detail: providers(u) }).collect())
            }
            Conn::Supabase { url, .. } => {
                let v = json_of(call("GET", &format!("{url}/auth/v1/admin/users?per_page={LIMIT}"), &self.supa(), None)?)?;
                let list = v["users"].as_array().or(v.as_array()).cloned().unwrap_or_default();
                Ok(list.iter().map(|u| Item { id: str_at(u, "/id").into(), name: str_at(u, "/email").into(), detail: str_at(u, "/created_at").chars().take(10).collect() }).collect())
            }
            Conn::Appwrite { .. } => {
                let (base, h) = self.aw();
                let v = json_of(call("GET", &format!("{base}/users"), &h, None)?)?;
                Ok(v["users"].as_array().cloned().unwrap_or_default().iter().map(|u| Item { id: str_at(u, "/$id").into(), name: str_at(u, "/email").into(), detail: str_at(u, "/registration").chars().take(10).collect() }).collect())
            }
            Conn::Sqlite { .. } => Ok(vec![]),
        }
    }

    pub fn add_user(&self, email: &str, password: &str) -> Result<(), String> {
        self.ready()?;
        match self {
            Conn::Firebase { .. } => { let (base, h) = self.identity(); call("POST", &format!("{base}/accounts"), &h, Some(json!({"email": email, "password": password}).to_string()))?; }
            Conn::Supabase { url, .. } => { call("POST", &format!("{url}/auth/v1/admin/users"), &self.supa(), Some(json!({"email": email, "password": password, "email_confirm": true}).to_string()))?; }
            Conn::Appwrite { .. } => { let (base, h) = self.aw(); call("POST", &format!("{base}/users"), &h, Some(json!({"userId": "unique()", "email": email, "password": password}).to_string()))?; }
            Conn::Sqlite { .. } => return Err("SQLite does not manage user accounts.".into()),
        }
        Ok(())
    }

    pub fn delete_user(&self, id: &str) -> Result<(), String> {
        self.ready()?;
        match self {
            Conn::Firebase { .. } => { let (base, h) = self.identity(); call("POST", &format!("{base}/accounts:delete"), &h, Some(json!({"localId": id}).to_string()))?; }
            Conn::Supabase { url, .. } => { call("DELETE", &format!("{url}/auth/v1/admin/users/{}", encode(id)), &self.supa(), None)?; }
            Conn::Appwrite { .. } => { let (base, h) = self.aw(); call("DELETE", &format!("{base}/users/{id}"), &h, None)?; }
            Conn::Sqlite { .. } => return Err("SQLite does not manage user accounts.".into()),
        }
        Ok(())
    }

    pub fn functions(&self) -> Result<Vec<Item>, String> {
        self.ready()?;
        match self {
            Conn::Firebase { project, .. } => {
                let h = self.google()?;
                let cf_base = std::env::var("FULLAPP_CLOUD_FUNCTIONS_API").unwrap_or_else(|_| "https://cloudfunctions.googleapis.com".into());
                let v = json_of(call("GET", &format!("{}/v2/projects/{project}/locations/-/functions", cf_base.trim_end_matches('/')), &h, None)?)?;
                Ok(v["functions"].as_array().cloned().unwrap_or_default().iter().map(|f| {
                    let name = str_at(f, "/name").rsplit('/').next().unwrap_or("").to_string();
                    Item { id: name.clone(), name, detail: format!("{} · {}", str_at(f, "/buildConfig/runtime"), str_at(f, "/state")) }
                }).collect())
            }
            Conn::Supabase { .. } => {
                let (base, h) = self.management()?;
                let v = json_of(call("GET", &format!("{base}/functions"), &h, None)?)?;
                Ok(v.as_array().cloned().unwrap_or_default().iter().map(|f| Item { id: str_at(f, "/slug").into(), name: str_at(f, "/name").into(), detail: format!("v{} · {}", number(&f["version"]), str_at(f, "/status")) }).collect())
            }
            Conn::Appwrite { .. } => {
                let (base, h) = self.aw();
                let v = json_of(call("GET", &format!("{base}/functions"), &h, None)?)?;
                Ok(v["functions"].as_array().cloned().unwrap_or_default().iter().map(|f| Item { id: str_at(f, "/$id").into(), name: str_at(f, "/name").into(), detail: str_at(f, "/runtime").into() }).collect())
            }
            Conn::Sqlite { .. } => Ok(vec![]),
        }
    }

    pub fn create_or_deploy_function(&self, spec: &FunctionSpec) -> Result<Item, String> {
        self.ready()?;
        let fn_slug = slug(if spec.id.trim().is_empty() { &spec.name } else { &spec.id });
        let fn_name = if spec.name.trim().is_empty() { fn_slug.clone() } else { spec.name.trim().to_string() };
        match self {
            Conn::Supabase { .. } => {
                let (base, h) = self.management()?;
                let meta = json!({"name": fn_name, "entrypoint_path": "index.ts", "verify_jwt": spec.verify_jwt}).to_string();
                let (ct, body) = multipart_body(&[
                    Part { name: "metadata", filename: None, content_type: Some("application/json"), data: meta.as_bytes() },
                    Part { name: "file", filename: Some("index.ts"), content_type: Some("application/typescript"), data: spec.code.as_bytes() },
                ]);
                let reply = call_bytes_raw("POST", &format!("{base}/functions/deploy?slug={}", encode(&fn_slug)), &h, Some(&ct), body)?;
                let v = if matches!(reply.status, 404 | 405) {
                    let payload = json!({"slug": fn_slug, "name": fn_name, "body": spec.code, "verify_jwt": spec.verify_jwt}).to_string();
                    json_of(call("POST", &format!("{base}/functions"), &h, Some(payload))?)?
                } else {
                    json_of(check_reply(reply)?)?
                };
                let status = if str_at(&v, "/status").is_empty() { "ACTIVE" } else { str_at(&v, "/status") };
                Ok(Item { id: fn_slug, name: fn_name, detail: format!("v{} · {status}", number(&v["version"]).max(1)) })
            }
            Conn::Appwrite { .. } => {
                let (base, h) = self.aw();
                let fn_id: String = fn_slug.chars().take(36).collect();
                let runtime = if spec.runtime.trim().is_empty() { "node-22".to_string() } else { spec.runtime.trim().to_string() };
                let (entrypoint, manifest): (&str, Option<(&str, &[u8])>) = if runtime.starts_with("python") {
                    ("src/main.py", None)
                } else if runtime.starts_with("dart") {
                    ("lib/main.dart", Some(("pubspec.yaml", b"name: fn\nenvironment:\n  sdk: '>=3.0.0 <4.0.0'\n".as_slice())))
                } else {
                    ("src/main.js", Some(("package.json", br#"{"name":"fn","version":"1.0.0","type":"module","main":"src/main.js"}"#.as_slice())))
                };
                if call("GET", &format!("{base}/functions/{}", encode(&fn_id)), &h, None).is_err() {
                    let create = json!({"functionId": fn_id, "name": fn_name, "runtime": runtime, "entrypoint": entrypoint, "execute": ["any"]});
                    call("POST", &format!("{base}/functions"), &h, Some(create.to_string()))?;
                }
                let mut entries: Vec<(&str, &[u8])> = vec![(entrypoint, spec.code.as_bytes())];
                if let Some(m) = manifest { entries.push(m); }
                let archive = build_tar_gz(&entries);
                let (ct, body) = multipart_body(&[
                    Part { name: "activate", filename: None, content_type: None, data: b"true" },
                    Part { name: "code", filename: Some("code.tar.gz"), content_type: Some("application/gzip"), data: &archive },
                ]);
                call_bytes("POST", &format!("{base}/functions/{}/deployments", encode(&fn_id)), &h, &ct, body)?;
                Ok(Item { id: fn_id, name: fn_name, detail: runtime })
            }
            Conn::Firebase { project, .. } => {
                let h = self.google()?;
                let cf_base = std::env::var("FULLAPP_CLOUD_FUNCTIONS_API").unwrap_or_else(|_| "https://cloudfunctions.googleapis.com".into());
                let cf_base = cf_base.trim_end_matches('/');
                let region = "us-central1";
                let runtime = if spec.runtime.trim().is_empty() { "nodejs20".to_string() } else { spec.runtime.trim().to_string() };
                let entry = if spec.id.trim().is_empty() { fn_slug.clone() } else { spec.id.trim().to_string() };
                let pkg = br#"{"name":"fn","version":"1.0.0","main":"index.js","dependencies":{"@google-cloud/functions-framework":"^3.0.0"}}"#.as_slice();
                let zip = build_zip(&[("index.js", spec.code.as_bytes()), ("package.json", pkg)]);
                let up = json_of(call("POST", &format!("{cf_base}/v2/projects/{project}/locations/{region}/functions:generateUploadUrl"), &h, Some("{}".into()))?)?;
                let upload_url = str_at(&up, "/uploadUrl");
                if upload_url.is_empty() { return Err("Cloud Functions did not return an upload URL.".into()); }
                let storage_source = up.get("storageSource").cloned().unwrap_or_else(|| json!({}));
                call_bytes("PUT", upload_url, &[], "application/zip", zip)?;
                let fn_body = json!({
                    "buildConfig": {
                        "runtime": runtime,
                        "entryPoint": entry,
                        "source": { "storageSource": storage_source }
                    },
                    "serviceConfig": {
                        "availableMemory": "256M",
                        "timeoutSeconds": 60
                    }
                }).to_string();
                let create_url = format!("{cf_base}/v2/projects/{project}/locations/{region}/functions?functionId={}", encode(&fn_slug));
                let reply = call_bytes_raw("POST", &create_url, &h, Some("application/json"), fn_body.as_bytes().to_vec())?;
                if reply.status == 409 {
                    call("PATCH", &format!("{cf_base}/v2/projects/{project}/locations/{region}/functions/{}", encode(&fn_slug)), &h, Some(fn_body))?;
                } else {
                    check_reply(reply)?;
                }
                Ok(Item { id: fn_slug, name: fn_name, detail: format!("{runtime} · DEPLOYING") })
            }
            Conn::Sqlite { .. } => Err("Cloud functions are not deployed to SQLite; add SQLite queries in Settings › Backend › SQLite.".into()),
        }
    }

    pub fn delete_function(&self, id: &str) -> Result<(), String> {
        self.ready()?;
        match self {
            Conn::Firebase { project, .. } => {
                let h = self.google()?;
                let cf_base = std::env::var("FULLAPP_CLOUD_FUNCTIONS_API").unwrap_or_else(|_| "https://cloudfunctions.googleapis.com".into());
                let full_name = if id.contains('/') { id.to_string() } else { format!("projects/{project}/locations/us-central1/functions/{}", encode(id)) };
                call("DELETE", &format!("{}/v2/{full_name}", cf_base.trim_end_matches('/')), &h, None)?;
            }
            Conn::Supabase { .. } => {
                let (base, h) = self.management()?;
                call("DELETE", &format!("{base}/functions/{}", encode(id)), &h, None)?;
            }
            Conn::Appwrite { .. } => {
                let (base, h) = self.aw();
                call("DELETE", &format!("{base}/functions/{}", encode(id)), &h, None)?;
            }
            Conn::Sqlite { .. } => return Err("SQLite does not have cloud functions to delete.".into()),
        }
        Ok(())
    }

    pub fn invoke_function(&self, id: &str, payload: &Value) -> Result<Value, String> {
        self.ready()?;
        match self {
            Conn::Firebase { project, .. } => {
                let h = self.google()?;
                let url = match std::env::var("FULLAPP_CLOUD_FUNCTIONS_INVOKE").ok().filter(|v| !v.trim().is_empty()) {
                    Some(base) => format!("{}/{}", base.trim_end_matches('/'), encode(id)),
                    None => format!("https://us-central1-{project}.cloudfunctions.net/{}", encode(id)),
                };
                json_of(call("POST", &url, &h, Some(payload.to_string()))?)
            }
            Conn::Supabase { url, .. } => {
                json_of(call("POST", &format!("{url}/functions/v1/{}", encode(id)), &self.supa(), Some(payload.to_string()))?)
            }
            Conn::Appwrite { .. } => {
                let (base, h) = self.aw();
                let body = json!({"body": payload.to_string(), "async": false}).to_string();
                json_of(call("POST", &format!("{base}/functions/{}/executions", encode(id)), &h, Some(body))?)
            }
            Conn::Sqlite { .. } => Err("SQLite does not have cloud functions to invoke.".into()),
        }
    }

    pub fn get_rules(&self) -> Result<String, String> {
        self.ready()?;
        match self {
            Conn::Firebase { project, .. } => {
                let h = self.google()?;
                let base = std::env::var("FULLAPP_FIREBASE_RULES_API").unwrap_or_else(|_| "https://firebaserules.googleapis.com/v1".into());
                let base = base.trim_end_matches('/');
                let rel = json_of(call("GET", &format!("{base}/projects/{project}/releases/cloud.firestore"), &h, None)?)?;
                let ruleset = str_at(&rel, "/rulesetName");
                if ruleset.is_empty() { return Ok(String::new()); }
                let rs_url = if ruleset.contains('/') { format!("{base}/{ruleset}") } else { format!("{base}/projects/{project}/rulesets/{ruleset}") };
                let rs = json_of(call("GET", &rs_url, &h, None)?)?;
                Ok(rs.pointer("/source/files/0/content").and_then(Value::as_str).unwrap_or("").to_string())
            }
            _ => Err("Security rules are managed on Firebase.".into()),
        }
    }

    pub fn deploy_rules(&self, rules: &str) -> Result<(), String> {
        self.ready()?;
        match self {
            Conn::Firebase { project, .. } => {
                let h = self.google()?;
                let base = std::env::var("FULLAPP_FIREBASE_RULES_API").unwrap_or_else(|_| "https://firebaserules.googleapis.com/v1".into());
                let base = base.trim_end_matches('/');
                let body = json!({"source": {"files": [{"name": "firestore.rules", "content": rules}]}}).to_string();
                let created = json_of(call("POST", &format!("{base}/projects/{project}/rulesets"), &h, Some(body))?)?;
                let ruleset = str_at(&created, "/name");
                if ruleset.is_empty() { return Err("Firebase Rules did not return a ruleset name.".into()); }
                let release = json!({"release": {"name": format!("projects/{project}/releases/cloud.firestore"), "rulesetName": ruleset}}).to_string();
                call("PATCH", &format!("{base}/projects/{project}/releases/cloud.firestore"), &h, Some(release))?;
                Ok(())
            }
            _ => Err("Security rules are managed on Firebase.".into()),
        }
    }

    pub fn secrets(&self) -> Result<Vec<Item>, String> {
        self.ready()?;
        match self {
            Conn::Firebase { project, .. } => {
                let h = self.google()?;
                let v = json_of(call("GET", &format!("https://secretmanager.googleapis.com/v1/projects/{project}/secrets"), &h, None)?)?;
                Ok(v["secrets"].as_array().cloned().unwrap_or_default().iter().map(|s| {
                    let name = str_at(s, "/name").rsplit('/').next().unwrap_or("").to_string();
                    Item { id: name.clone(), name, detail: str_at(s, "/createTime").chars().take(10).collect() }
                }).collect())
            }
            Conn::Supabase { .. } => {
                let (base, h) = self.management()?;
                let v = json_of(call("GET", &format!("{base}/secrets"), &h, None)?)?;
                Ok(v.as_array().cloned().unwrap_or_default().iter().map(|s| Item { id: str_at(s, "/name").into(), name: str_at(s, "/name").into(), detail: String::new() }).collect())
            }
            Conn::Appwrite { .. } => {
                let (base, h) = self.aw();
                let mut out: Vec<Item> = vec![];
                for f in self.functions()? {
                    let v = json_of(call("GET", &format!("{base}/functions/{}/variables", f.id), &h, None)?)?;
                    for var in v["variables"].as_array().cloned().unwrap_or_default() {
                        let key = str_at(&var, "/key").to_string();
                        match out.iter_mut().find(|i| i.name == key) {
                            Some(i) => { i.detail.push_str(", "); i.detail.push_str(&f.name); }
                            None => out.push(Item { id: key.clone(), name: key, detail: f.name.clone() }),
                        }
                    }
                }
                Ok(out)
            }
            Conn::Sqlite { .. } => Ok(vec![]),
        }
    }

    pub fn set_secret(&self, name: &str, value: &str) -> Result<(), String> {
        self.ready()?;
        match self {
            Conn::Firebase { project, .. } => {
                let h = self.google()?;
                let base = format!("https://secretmanager.googleapis.com/v1/projects/{project}/secrets");
                if call("GET", &format!("{base}/{name}"), &h, None).is_err() {
                    call("POST", &format!("{base}?secretId={}", encode(name)), &h, Some(json!({"replication": {"automatic": {}}}).to_string()))?;
                }
                call("POST", &format!("{base}/{name}:addVersion"), &h, Some(json!({"payload": {"data": base64(value.as_bytes())}}).to_string()))?;
            }
            Conn::Supabase { .. } => {
                let (base, h) = self.management()?;
                call("POST", &format!("{base}/secrets"), &h, Some(json!([{"name": name, "value": value}]).to_string()))?;
            }
            Conn::Appwrite { .. } => {
                let (base, h) = self.aw();
                let functions = self.functions()?;
                if functions.is_empty() { return Err("Appwrite keeps secrets as function variables: create a function first.".into()); }
                for f in functions {
                    let v = json_of(call("GET", &format!("{base}/functions/{}/variables", f.id), &h, None)?)?;
                    let existing = v["variables"].as_array().cloned().unwrap_or_default().into_iter().find(|x| str_at(x, "/key") == name);
                    let body = json!({"key": name, "value": value, "secret": true}).to_string();
                    match existing {
                        Some(x) => { call("PUT", &format!("{base}/functions/{}/variables/{}", f.id, str_at(&x, "/$id")), &h, Some(body))?; }
                        None => { call("POST", &format!("{base}/functions/{}/variables", f.id), &h, Some(body))?; }
                    }
                }
            }
            Conn::Sqlite { .. } => return Err("SQLite does not store cloud secrets.".into()),
        }
        Ok(())
    }

    pub fn delete_secret(&self, name: &str) -> Result<(), String> {
        self.ready()?;
        match self {
            Conn::Firebase { project, .. } => { let h = self.google()?; call("DELETE", &format!("https://secretmanager.googleapis.com/v1/projects/{project}/secrets/{name}"), &h, None)?; }
            Conn::Supabase { .. } => { let (base, h) = self.management()?; call("DELETE", &format!("{base}/secrets"), &h, Some(json!([name]).to_string()))?; }
            Conn::Appwrite { .. } => {
                let (base, h) = self.aw();
                for f in self.functions()? {
                    let v = json_of(call("GET", &format!("{base}/functions/{}/variables", f.id), &h, None)?)?;
                    for x in v["variables"].as_array().cloned().unwrap_or_default().into_iter().filter(|x| str_at(x, "/key") == name) {
                        call("DELETE", &format!("{base}/functions/{}/variables/{}", f.id, str_at(&x, "/$id")), &h, None)?;
                    }
                }
            }
            Conn::Sqlite { .. } => return Err("SQLite does not store cloud secrets.".into()),
        }
        Ok(())
    }

    pub fn push(&self) -> Result<Vec<Item>, String> {
        self.ready()?;
        match self {
            Conn::Appwrite { .. } => {
                let (base, h) = self.aw();
                let v = json_of(call("GET", &format!("{base}/messaging/providers"), &h, None)?)?;
                Ok(v["providers"].as_array().cloned().unwrap_or_default().iter().filter(|p| str_at(p, "/type") == "push").map(|p| Item { id: str_at(p, "/$id").into(), name: str_at(p, "/name").into(), detail: format!("{} · {}", str_at(p, "/provider").to_uppercase(), if p["enabled"].as_bool() == Some(false) { "disabled" } else { "enabled" }) }).collect())
            }
            _ => Ok(vec![]),
        }
    }

    pub fn send_push(&self, title: &str, body: &str, target: &str) -> Result<String, String> {
        self.ready()?;
        let target = target.trim();
        if target.is_empty() { return Err("Specify a push notification topic or device token.".into()); }
        match self {
            Conn::Firebase { project, .. } => {
                let h = self.google()?;
                let fcm = std::env::var("FULLAPP_FCM_API").unwrap_or_else(|_| "https://fcm.googleapis.com/v1".into());
                let mut msg = Map::new();
                msg.insert("notification".into(), json!({"title": title, "body": body}));
                if let Some(topic) = target.strip_prefix("/topics/") {
                    msg.insert("topic".into(), json!(topic));
                } else if !target.contains(':') {
                    msg.insert("topic".into(), json!(target));
                } else {
                    msg.insert("token".into(), json!(target));
                }
                let v = json_of(call("POST", &format!("{}/projects/{project}/messages:send", fcm.trim_end_matches('/')), &h, Some(json!({"message": msg}).to_string()))?)?;
                Ok(if str_at(&v, "/name").is_empty() { "sent".into() } else { str_at(&v, "/name").to_string() })
            }
            Conn::Appwrite { .. } => {
                let (base, h) = self.aw();
                let payload = if let Some(topic) = target.strip_prefix("topic:") {
                    json!({"messageId": "unique()", "title": title, "body": body, "topics": [topic.trim()]})
                } else {
                    json!({"messageId": "unique()", "title": title, "body": body, "targets": [target]})
                };
                let v = json_of(call("POST", &format!("{base}/messaging/messages/push"), &h, Some(payload.to_string()))?)?;
                Ok(if str_at(&v, "/$id").is_empty() { "sent".into() } else { str_at(&v, "/$id").to_string() })
            }
            Conn::Supabase { .. } => {
                let v = self.invoke_function(
                    "send-push-notification",
                    &json!({"title": title, "body": body, "target": target}),
                )?;
                Ok(if str_at(&v, "/id").is_empty() { "sent".into() } else { str_at(&v, "/id").to_string() })
            }
            Conn::Sqlite { .. } => Err("Push notifications are not supported on SQLite.".into()),
        }
    }

    /// Creates or updates an Appwrite Messaging APNs provider automatically from Mobile Deployment App Store credentials.
    #[allow(clippy::too_many_arguments)]
    pub fn upsert_appwrite_apns_provider(
        &self,
        provider_id: &str,
        name: &str,
        auth_key_pem: &str,
        auth_key_id: &str,
        team_id: &str,
        bundle_id: &str,
        sandbox: bool,
    ) -> Result<Item, String> {
        self.ready()?;
        match self {
            Conn::Appwrite { .. } => {
                let (base, h) = self.aw();
                let payload = json!({
                    "providerId": provider_id,
                    "name": name,
                    "authKey": auth_key_pem,
                    "authKeyId": auth_key_id,
                    "teamId": team_id,
                    "bundleId": bundle_id,
                    "sandbox": sandbox,
                    "enabled": true
                });
                let reply = call_bytes_raw(
                    "POST",
                    &format!("{base}/messaging/providers/apns"),
                    &h,
                    Some("application/json"),
                    payload.to_string().into_bytes(),
                )?;
                if reply.status == 409 {
                    let update = json!({
                        "name": name,
                        "authKey": auth_key_pem,
                        "authKeyId": auth_key_id,
                        "teamId": team_id,
                        "bundleId": bundle_id,
                        "sandbox": sandbox,
                        "enabled": true
                    });
                    call("PATCH", &format!("{base}/messaging/providers/apns/{}", encode(provider_id)), &h, Some(update.to_string()))?;
                } else {
                    check_reply(reply)?;
                }
                Ok(Item {
                    id: provider_id.into(),
                    name: name.into(),
                    detail: format!("APNS · {}", if sandbox { "sandbox" } else { "production" }),
                })
            }
            _ => Err("APNs Messaging providers are only provisioned on Appwrite.".into()),
        }
    }

    /// Creates or updates an Appwrite Messaging FCM provider automatically from a Firebase Service Account JSON.
    pub fn upsert_appwrite_fcm_provider(
        &self,
        provider_id: &str,
        name: &str,
        service_account_json: &str,
    ) -> Result<Item, String> {
        self.ready()?;
        match self {
            Conn::Appwrite { .. } => {
                let (base, h) = self.aw();
                let sa: Value = serde_json::from_str(service_account_json)
                    .map_err(|e| format!("Invalid Firebase service account JSON for FCM provider: {e}"))?;
                let payload = json!({
                    "providerId": provider_id,
                    "name": name,
                    "serviceAccountJSON": sa,
                    "enabled": true
                });
                let reply = call_bytes_raw(
                    "POST",
                    &format!("{base}/messaging/providers/fcm"),
                    &h,
                    Some("application/json"),
                    payload.to_string().into_bytes(),
                )?;
                if reply.status == 409 {
                    let update = json!({
                        "name": name,
                        "serviceAccountJSON": sa,
                        "enabled": true
                    });
                    call("PATCH", &format!("{base}/messaging/providers/fcm/{}", encode(provider_id)), &h, Some(update.to_string()))?;
                } else {
                    check_reply(reply)?;
                }
                Ok(Item {
                    id: provider_id.into(),
                    name: name.into(),
                    detail: "FCM · enabled".into(),
                })
            }
            _ => Err("FCM Messaging providers are only provisioned on Appwrite.".into()),
        }
    }
}

fn providers(u: &Value) -> String {
    let p: Vec<&str> = u["providerUserInfo"].as_array().map(|a| a.iter().filter_map(|x| x["providerId"].as_str()).collect()).unwrap_or_default();
    if p.is_empty() { "password".into() } else { p.join(", ") }
}

pub fn base64(bytes: &[u8]) -> String {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

#[derive(Clone, Debug, PartialEq)]
pub struct ServiceAccount { pub email: String, pub project: String, key: String, token_uri: String }

impl ServiceAccount {
    pub fn parse(text: &str) -> Result<ServiceAccount, String> {
        let v: Value = serde_json::from_str(text).map_err(|_| "This is not a service account key (JSON).".to_string())?;
        if v["type"].as_str() != Some("service_account") { return Err("This JSON file is not a service account key: download one from Firebase › Project settings › Service accounts.".into()); }
        let key = v["private_key"].as_str().ok_or("The service account key has no private key.")?.to_string();
        Ok(ServiceAccount { email: str_at(&v, "/client_email").into(), project: str_at(&v, "/project_id").into(), key, token_uri: v["token_uri"].as_str().unwrap_or("https://oauth2.googleapis.com/token").into() })
    }

    pub fn assertion(&self, now: u64) -> Result<String, String> {
        use base64::Engine;
        let b64 = |b: &[u8]| base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(b);
        let scope = "https://www.googleapis.com/auth/cloud-platform https://www.googleapis.com/auth/datastore https://www.googleapis.com/auth/firebase https://www.googleapis.com/auth/identitytoolkit https://www.googleapis.com/auth/devstorage.read_write";
        let head = b64(br#"{"alg":"RS256","typ":"JWT"}"#);
        let claims = b64(json!({"iss": self.email, "scope": scope, "aud": self.token_uri, "iat": now, "exp": now + 3600}).to_string().as_bytes());
        let input = format!("{head}.{claims}");
        let pem: String = self.key.lines().filter(|l| !l.starts_with("-----")).collect();
        let der = base64::engine::general_purpose::STANDARD.decode(pem.trim()).map_err(|_| "The service account private key is not valid.".to_string())?;
        let pair = ring::signature::RsaKeyPair::from_pkcs8(&der).map_err(|_| "The service account private key is not valid.".to_string())?;
        let mut signature = vec![0; pair.public().modulus_len()];
        pair.sign(&ring::signature::RSA_PKCS1_SHA256, &ring::rand::SystemRandom::new(), input.as_bytes(), &mut signature).map_err(|_| "Could not sign the service account request.".to_string())?;
        Ok(format!("{input}.{}", b64(&signature)))
    }

    pub fn token(&self) -> Result<String, String> {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let body = format!("grant_type={}&assertion={}", encode("urn:ietf:params:oauth:grant-type:jwt-bearer"), self.assertion(now)?);
        let client = fullapp_platform::http::client().map_err(|e| e.to_string())?;
        let response = client.post(&self.token_uri).header("Content-Type", "application/x-www-form-urlencoded").body(body).send().map_err(|e| format!("Could not reach Google: {e}"))?;
        let status = response.status().as_u16();
        let text = response.text().unwrap_or_default();
        if status >= 400 { return Err(failure(status, &text)); }
        let v: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        v["access_token"].as_str().map(str::to_string).ok_or_else(|| "Google gave no access token.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Read, Write};
    use std::sync::{Arc, Mutex};

    type Seen = Arc<Mutex<Vec<(String, String, Vec<(String, String)>, String)>>>;
    static ENV_LOCK: Mutex<()> = Mutex::new(());

    fn server(answers: Vec<(&'static str, &'static str)>) -> (String, Seen) {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let seen: Seen = Arc::default();
        let log = seen.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { break };
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut first = String::new();
                if reader.read_line(&mut first).is_err() || first.trim().is_empty() { continue; }
                let mut parts = first.split_whitespace();
                let (method, path) = (parts.next().unwrap_or("").to_string(), parts.next().unwrap_or("").to_string());
                let mut headers = vec![];
                let mut length = 0;
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap_or(0) == 0 { break; }
                    let line = line.trim_end();
                    if line.is_empty() { break; }
                    if let Some((k, v)) = line.split_once(':') {
                        if k.eq_ignore_ascii_case("content-length") { length = v.trim().parse().unwrap_or(0); }
                        headers.push((k.to_lowercase(), v.trim().to_string()));
                    }
                }
                let mut body = vec![0; length];
                if length > 0 { reader.read_exact(&mut body).unwrap(); }
                log.lock().unwrap().push((method.clone(), path.clone(), headers, String::from_utf8_lossy(&body).into_owned()));
                let answer = answers.iter().find(|(p, _)| path.starts_with(p)).map(|a| a.1).unwrap_or("{}");
                let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Range: 0-0/7\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{answer}", answer.len());
            }
        });
        (base, seen)
    }

    fn server_handler<F>(handler: F) -> (String, Seen)
    where
        F: Fn(&str, &str, &str) -> (u16, String) + Send + 'static,
    {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let seen: Seen = Arc::default();
        let log = seen.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { break };
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut first = String::new();
                if reader.read_line(&mut first).is_err() || first.trim().is_empty() { continue; }
                let mut parts = first.split_whitespace();
                let (method, path) = (parts.next().unwrap_or("").to_string(), parts.next().unwrap_or("").to_string());
                let mut headers = vec![];
                let mut length = 0;
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap_or(0) == 0 { break; }
                    let line = line.trim_end();
                    if line.is_empty() { break; }
                    if let Some((k, v)) = line.split_once(':') {
                        if k.eq_ignore_ascii_case("content-length") { length = v.trim().parse().unwrap_or(0); }
                        headers.push((k.to_lowercase(), v.trim().to_string()));
                    }
                }
                let mut body = vec![0; length];
                if length > 0 { reader.read_exact(&mut body).unwrap(); }
                let body_str = String::from_utf8_lossy(&body).into_owned();
                log.lock().unwrap().push((method.clone(), path.clone(), headers, body_str.clone()));
                let (status, answer) = handler(&method, &path, &body_str);
                let reason = match status { 200 => "OK", 201 => "Created", 404 => "Not Found", 405 => "Method Not Allowed", 409 => "Conflict", _ => "OK" };
                let _ = write!(stream, "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{answer}", answer.len());
            }
        });
        (base, seen)
    }

    #[test]
    fn appwrite_reads_and_writes_through_its_api_with_the_key_in_headers_only() {
        let (base, seen) = server(vec![
            ("/v1/databases/main/collections/todos/documents?queries[]=%7B", r#"{"total":2,"documents":[]}"#),
            ("/v1/databases/main/collections/todos/documents", r#"{"total":2,"documents":[{"$id":"a1","$createdAt":"x","title":"Milk","done":false}]}"#),
            ("/v1/databases/main/collections", r#"{"collections":[{"$id":"todos","name":"Todos"}]}"#),
            ("/v1/databases", r#"{"databases":[{"$id":"main"}]}"#),
            ("/v1/users", r#"{"users":[{"$id":"u1","email":"fullapp@example.com","registration":"2026-11-29T10:00:00"}]}"#),
            ("/v1/functions/f1/variables", r#"{"variables":[{"$id":"v1","key":"STRIPE_KEY"}]}"#),
            ("/v1/functions", r#"{"functions":[{"$id":"f1","name":"checkout","runtime":"node-22"}]}"#),
            ("/v1/messaging/providers", r#"{"providers":[{"$id":"p1","name":"FCM","provider":"fcm","type":"push","enabled":true},{"$id":"p2","name":"Mail","provider":"smtp","type":"email"}]}"#),
        ]);
        let conn = Conn::Appwrite { endpoint: format!("{base}/v1"), project: "fullapp".into(), key: "test-key".into() };
        assert_eq!(conn.tables(&[]).unwrap(), vec![Table { id: "main/todos".into(), name: "Todos".into(), count: Some(2) }]);
        let rows = conn.rows("main/todos").unwrap();
        assert_eq!((rows[0].id.as_str(), rows[0].values.len(), rows[0].values["title"].as_str()), ("a1", 2, Some("Milk")));
        let mut values = Map::new();
        values.insert("done".into(), typed("true", Some(&Value::Bool(false))));
        conn.save_row("main/todos", Some("a1"), &values).unwrap();
        assert_eq!(conn.users().unwrap()[0], Item { id: "u1".into(), name: "fullapp@example.com".into(), detail: "2026-11-29".into() });
        assert_eq!(conn.secrets().unwrap(), vec![Item { id: "STRIPE_KEY".into(), name: "STRIPE_KEY".into(), detail: "checkout".into() }]);
        conn.set_secret("STRIPE_KEY", "sk_test_1").unwrap();
        assert_eq!(conn.push().unwrap().len(), 1);
        let seen = seen.lock().unwrap();
        let patch = seen.iter().find(|r| r.0 == "PATCH").unwrap();
        assert_eq!((patch.1.as_str(), patch.3.as_str()), ("/v1/databases/main/collections/todos/documents/a1", r#"{"data":{"done":true}}"#));
        let put = seen.iter().find(|r| r.0 == "PUT").unwrap();
        assert_eq!(put.1, "/v1/functions/f1/variables/v1");
        assert!(seen.iter().any(|r| r.0 == "GET" && r.1 == "/v1/databases/main/collections/todos/documents?queries[]=limit%28100%29"));
        assert!(seen.iter().all(|r| r.2.contains(&("x-appwrite-key".into(), "test-key".into())) && r.2.contains(&("x-appwrite-project".into(), "fullapp".into())) && !r.1.contains("test-key")));
    }

    #[test]
    fn supabase_counts_rows_and_sends_secret_keys_as_apikey() {
        let (base, seen) = server(vec![
            ("/rest/v1/todos", r#"[{"id":1,"title":"Milk"}]"#),
            ("/rest/v1/", r#"{"definitions":{"todos":{}}}"#),
            ("/storage/v1/bucket", r#"[{"id":"avatars","name":"avatars","public":true}]"#),
            ("/auth/v1/admin/users", r#"{"users":[{"id":"u1","email":"fullapp@example.com","created_at":"2026-11-29T10:00:00Z"}]}"#),
            ("/v1/projects/abcd/secrets", r#"[{"name":"STRIPE_KEY"}]"#),
        ]);
        let conn = Conn::Supabase { url: base.clone(), key: "sb_secret_test".into(), token: "sbp_test".into(), management: base.clone(), reference: "abcd".into() };
        assert_eq!(conn.tables(&["todos".into()]).unwrap(), vec![Table { id: "todos".into(), name: "todos".into(), count: Some(7) }]);
        assert_eq!(conn.rows("todos").unwrap()[0].id, "1");
        assert_eq!(conn.buckets().unwrap()[0].detail, "Public");
        assert_eq!(conn.users().unwrap()[0].name, "fullapp@example.com");
        assert_eq!(conn.secrets().unwrap()[0].name, "STRIPE_KEY");
        let seen = seen.lock().unwrap();
        let rest: Vec<_> = seen.iter().filter(|r| !r.1.starts_with("/v1/")).collect();
        assert!(rest.iter().all(|r| r.2.contains(&("apikey".into(), "sb_secret_test".into())) && !r.2.iter().any(|h| h.0 == "authorization")));
        assert!(seen.iter().filter(|r| r.1.starts_with("/v1/")).all(|r| r.2.contains(&("authorization".into(), "Bearer sbp_test".into()))));
        assert!(rest.iter().any(|r| r.2.contains(&("prefer".into(), "count=exact".into()))));
        assert_eq!(supabase_ref("https://abcd.supabase.co"), Some("abcd".into()));
        assert_eq!(supabase_ref("http://127.0.0.1:4200"), None);
    }

    #[test]
    fn firestore_values_round_trip_and_edited_text_keeps_its_type() {
        let v = json!({"a": 1, "b": 1.5, "c": "x", "d": true, "e": [1, "y"], "f": {"g": null}});
        assert_eq!(from_firestore(&to_firestore(&v)), v);
        assert_eq!(typed("12", Some(&json!(3))), json!(12));
        assert_eq!(typed("false", Some(&json!(true))), json!(false));
        assert_eq!(typed("hello", None), json!("hello"));
        assert_eq!(typed("[1,2]", Some(&json!([]))), json!([1, 2]));
        assert_eq!(size(2048), "2.0 KB");
    }

    #[test]
    fn nothing_is_called_without_admin_access() {
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        assert_eq!(appwrite(&p, String::new()).users().unwrap_err(), "Set the Appwrite endpoint and project ID in Project Settings › Backend.");
        crate::core::project_setting::appwrite::ENDPOINT.set(&mut p, "https://cloud.appwrite.io/v1");
        crate::core::project_setting::appwrite::PROJECT_ID.set(&mut p, "fullapp");
        assert_eq!(appwrite(&p, String::new()).tables(&[]).unwrap_err(), NO_ADMIN);
        assert_eq!(identity(&p, Kind::Appwrite).as_deref(), Some("https://cloud.appwrite.io/v1|fullapp"));
        firebase::PROJECT_ID.set(&mut p, "demo-x");
        assert_eq!(firebase(&p, Emulators::default(), String::new()).rows("a").unwrap_err(), NO_FIREBASE_ACCESS);
        let Conn::Firebase { bucket, .. } = firebase(&p, Emulators::default(), String::new()) else { unreachable!() };
        assert!(bucket.is_empty(), "the bucket is read, never guessed: {bucket}");
        firebase::OPTIONS.store(&mut p, &std::collections::BTreeMap::from([("web".to_string(), std::collections::BTreeMap::from([("storageBucket".to_string(), "demo-x.firebasestorage.app".to_string())]))]));
        let Conn::Firebase { bucket, .. } = firebase(&p, Emulators::default(), String::new()) else { unreachable!() };
        assert_eq!(bucket, "demo-x.firebasestorage.app");
    }

    #[test]
    fn a_service_account_signs_its_token_request() {
        let pkcs8 = ring::signature::RsaKeyPair::from_pkcs8(TEST_KEY_DER).is_ok();
        assert!(pkcs8);
        use base64::Engine;
        let pem = format!("-----BEGIN PRIVATE KEY-----\n{}\n-----END PRIVATE KEY-----\n", base64::engine::general_purpose::STANDARD.encode(TEST_KEY_DER));
        let text = json!({"type": "service_account", "project_id": "demo-x", "client_email": "admin@demo-x.iam.gserviceaccount.com", "private_key": pem}).to_string();
        let account = ServiceAccount::parse(&text).unwrap();
        assert_eq!((account.email.as_str(), account.project.as_str()), ("admin@demo-x.iam.gserviceaccount.com", "demo-x"));
        let jwt = account.assertion(1_000).unwrap();
        let parts: Vec<&str> = jwt.split('.').collect();
        assert_eq!(parts.len(), 3);
        let claims: Value = serde_json::from_slice(&base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(parts[1]).unwrap()).unwrap();
        assert_eq!((claims["exp"].as_u64(), claims["iss"].as_str()), (Some(4_600), Some("admin@demo-x.iam.gserviceaccount.com")));
        assert!(ServiceAccount::parse(r#"{"type":"authorized_user"}"#).is_err());
    }

    #[test]
    fn sqlite_full_crud_and_schema_lifecycle() {
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let dir = std::env::temp_dir().join(format!("fullapp-admin-sqlite-{}-{stamp}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut p = crate::core::model::project_from_template("Blank", "shopapp");
        crate::setting::integration::sqlite::turn_on(&mut p, true);
        assert!(enabled(&p, Kind::Sqlite));
        assert_eq!(identity(&p, Kind::Sqlite).as_deref(), Some("shopapp"));
        assert_eq!(Kind::Sqlite.sections(), &[Section::Database, Section::Functions, Section::Settings]);
        assert_eq!(Kind::of("sqlite"), Some(Kind::Sqlite));

        let conn = sqlite(&p, Some(&dir));
        assert_eq!(conn.kind(), Kind::Sqlite);
        conn.ready().unwrap();

        let created = conn.create_table("notes", &[
            Column { name: "title".into(), ty: "String".into(), required: true, is_list: false, default: None },
            Column { name: "done".into(), ty: "Boolean".into(), required: true, is_list: false, default: Some("0".into()) },
            Column { name: "rating".into(), ty: "Double".into(), required: false, is_list: false, default: None },
        ], None).unwrap();
        assert_eq!(created.id, "notes");

        let schema = conn.table_schema("notes").unwrap();
        let col_names: Vec<&str> = schema.columns.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(col_names, vec!["id", "title", "done", "rating"]);

        let mut row1 = Map::new();
        row1.insert("title".into(), json!("Milk"));
        row1.insert("done".into(), json!(false));
        row1.insert("rating".into(), json!(4.5));
        conn.save_row("notes", None, &row1).unwrap();

        let rows = conn.rows("notes").unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].values["title"], json!("Milk"));
        assert_eq!(rows[0].values["rating"], json!(4.5));

        let mut upd = Map::new();
        upd.insert("title".into(), json!("Oat Milk"));
        upd.insert("done".into(), json!(true));
        conn.save_row("notes", Some(&rows[0].id), &upd).unwrap();
        let after = conn.rows("notes").unwrap();
        assert_eq!(after[0].values["title"], json!("Oat Milk"));
        assert_eq!(after[0].values["done"], json!(1));

        conn.alter_table(
            "notes",
            &[Column { name: "priority".into(), ty: "Integer".into(), required: true, is_list: false, default: None }],
            &["rating".into()],
            Some("tasks"),
        ).unwrap();
        let renamed_schema = conn.table_schema("tasks").unwrap();
        let renamed_cols: Vec<&str> = renamed_schema.columns.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(renamed_cols, vec!["id", "title", "done", "priority"]);

        let sql_res = conn.run_sql("SELECT title, priority FROM tasks").unwrap();
        assert_eq!(sql_res.as_array().unwrap().len(), 1);
        assert_eq!(sql_res[0]["title"], json!("Oat Milk"));
        assert_eq!(sql_res[0]["priority"], json!(0));
        assert_eq!(conn.run_sql("UPDATE tasks SET priority = 5").unwrap(), json!({"ok": true}));
        assert_eq!(conn.tables(&[]).unwrap(), vec![Table { id: "tasks".into(), name: "tasks".into(), count: Some(1) }]);

        conn.delete_row("tasks", &after[0].id).unwrap();
        assert!(conn.rows("tasks").unwrap().is_empty());

        conn.delete_table("tasks").unwrap();
        assert!(conn.tables(&[]).unwrap().is_empty());

        assert!(conn.buckets().unwrap().is_empty());
        assert!(conn.create_bucket("a", true).is_err());
        assert!(conn.add_user("a@b.c", "123456").is_err());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn supabase_admin_ddl_storage_and_functions() {
        let (base, seen) = server_handler(|method, path, _| {
            match (method, path) {
                ("POST", p) if p.ends_with("/database/query") => (200, r#"[{"column_name":"id","data_type":"uuid","is_nullable":"NO","column_default":"gen_random_uuid()"}]"#.into()),
                ("POST", "/storage/v1/bucket") => (200, r#"{"name":"media"}"#.into()),
                ("DELETE", p) if p.starts_with("/storage/v1/bucket/") => (200, r#"{"message":"deleted"}"#.into()),
                ("POST", p) if p.starts_with("/storage/v1/object/media/") => (200, r#"{"Key":"media/hello.txt"}"#.into()),
                ("DELETE", p) if p.starts_with("/storage/v1/object/media/") => (200, r#"{"message":"deleted"}"#.into()),
                ("POST", p) if p.contains("/functions/deploy") => (404, r#"{"message":"not found"}"#.into()),
                ("POST", p) if p.ends_with("/functions") => (201, r#"{"slug":"hello","name":"Hello","version":2,"status":"ACTIVE"}"#.into()),
                ("DELETE", p) if p.contains("/functions/hello") => (200, "{}".into()),
                ("POST", "/functions/v1/hello") => (200, r#"{"ok":true,"echo":"hi"}"#.into()),
                _ => (200, "{}".into()),
            }
        });
        let conn = Conn::Supabase { url: base.clone(), key: "sb_secret_test".into(), token: "sbp_tok".into(), management: base.clone(), reference: "projref".into() };

        let t = conn.create_table("orders", &[
            Column { name: "total".into(), ty: "Double".into(), required: true, is_list: false, default: Some("0".into()) },
            Column { name: "tags".into(), ty: "String".into(), required: false, is_list: true, default: None },
        ], None).unwrap();
        assert_eq!(t.id, "orders");

        let schema = conn.table_schema("orders").unwrap();
        assert_eq!(schema.columns[0].name, "id");
        assert!(schema.columns[0].required);

        conn.alter_table("orders", &[Column { name: "note".into(), ty: "String".into(), required: false, is_list: false, default: None }], &["tags".into()], Some("invoices")).unwrap();
        conn.delete_table("invoices").unwrap();
        let res = conn.run_sql("SELECT 1").unwrap();
        assert!(res.is_array());

        let b = conn.create_bucket("media", true).unwrap();
        assert_eq!((b.id.as_str(), b.detail.as_str()), ("media", "Public"));
        let f = conn.upload_file("media", "hello.txt", b"hello world", "text/plain").unwrap();
        assert_eq!(f.id, "hello.txt");
        conn.delete_file("media", "hello.txt").unwrap();
        conn.delete_bucket("media").unwrap();

        let func = conn.create_or_deploy_function(&FunctionSpec {
            id: "hello".into(),
            name: "Hello".into(),
            runtime: "deno".into(),
            code: "Deno.serve(() => new Response('ok'))".into(),
            verify_jwt: true,
        }).unwrap();
        assert_eq!(func.id, "hello");
        assert_eq!(func.detail, "v2 · ACTIVE");

        let invoked = conn.invoke_function("hello", &json!({"msg": "hi"})).unwrap();
        assert_eq!(invoked["echo"], json!("hi"));
        conn.delete_function("hello").unwrap();

        let seen = seen.lock().unwrap();
        assert!(seen.iter().any(|r| r.0 == "POST" && r.1 == "/v1/projects/projref/database/query" && r.3.contains("CREATE TABLE IF NOT EXISTS")));
        assert!(seen.iter().any(|r| r.0 == "POST" && r.1 == "/v1/projects/projref/database/query" && r.3.contains("ALTER TABLE")));
        assert!(seen.iter().any(|r| r.0 == "POST" && r.1 == "/v1/projects/projref/database/query" && r.3.contains("DROP TABLE IF EXISTS")));
        assert!(seen.iter().any(|r| r.0 == "POST" && r.1 == "/storage/v1/object/media/hello.txt" && r.3 == "hello world"));
        assert!(seen.iter().any(|r| r.0 == "POST" && r.1 == "/v1/projects/projref/functions/deploy?slug=hello"));
        assert!(seen.iter().any(|r| r.0 == "POST" && r.1 == "/v1/projects/projref/functions"));
    }

    #[test]
    fn appwrite_admin_ddl_storage_functions_and_push() {
        let (base, seen) = server_handler(|method, path, _| {
            match (method, path) {
                ("GET", "/v1/databases") => (200, r#"{"databases":[{"$id":"main"}]}"#.into()),
                ("POST", "/v1/databases/main/collections") => (201, r#"{"$id":"items","name":"Items"}"#.into()),
                ("POST", p) if p.contains("/attributes/") => (201, "{}".into()),
                ("GET", "/v1/databases/main/collections/items/attributes") => (200, r#"{"attributes":[{"key":"title","type":"string","required":true,"array":false}]}"#.into()),
                ("DELETE", p) if p.contains("/attributes/") => (200, "{}".into()),
                ("PUT", "/v1/databases/main/collections/items") => (200, "{}".into()),
                ("DELETE", "/v1/databases/main/collections/items") => (200, "{}".into()),
                ("POST", "/v1/storage/buckets") => (201, r#"{"$id":"uploads","name":"Uploads"}"#.into()),
                ("POST", "/v1/storage/buckets/uploads/files") => (201, r#"{"$id":"file1","name":"pic.png"}"#.into()),
                ("DELETE", "/v1/storage/buckets/uploads/files/file1") => (200, "{}".into()),
                ("DELETE", "/v1/storage/buckets/uploads") => (200, "{}".into()),
                ("GET", "/v1/functions/greet") => (404, r#"{"message":"not found"}"#.into()),
                ("POST", "/v1/functions") => (201, r#"{"$id":"greet","name":"Greet","runtime":"node-22"}"#.into()),
                ("POST", "/v1/functions/greet/deployments") => (201, r#"{"$id":"dep1"}"#.into()),
                ("POST", "/v1/functions/greet/executions") => (201, r#"{"status":"completed","responseBody":"ok"}"#.into()),
                ("DELETE", "/v1/functions/greet") => (200, "{}".into()),
                ("POST", "/v1/messaging/messages/push") => (201, r#"{"$id":"msg1"}"#.into()),
                _ => (200, "{}".into()),
            }
        });
        let conn = Conn::Appwrite { endpoint: format!("{base}/v1"), project: "proj1".into(), key: "key1".into() };

        let t = conn.create_table("Items", &[
            Column { name: "title".into(), ty: "String".into(), required: true, is_list: false, default: None },
            Column { name: "qty".into(), ty: "Integer".into(), required: false, is_list: false, default: Some("1".into()) },
        ], None).unwrap();
        assert_eq!(t.id, "main/items");

        let schema = conn.table_schema("main/items").unwrap();
        assert_eq!(schema.columns[0].name, "title");

        conn.alter_table("main/items", &[Column { name: "active".into(), ty: "Boolean".into(), required: false, is_list: false, default: None }], &["qty".into()], Some("Products")).unwrap();
        conn.delete_table("main/items").unwrap();

        let b = conn.create_bucket("Uploads", true).unwrap();
        assert_eq!(b.id, "uploads");
        let f = conn.upload_file("uploads", "dir/pic.png", b"\x89PNG", "image/png").unwrap();
        assert_eq!(f.id, "file1");
        conn.delete_file("uploads", "file1").unwrap();
        conn.delete_bucket("uploads").unwrap();

        let func = conn.create_or_deploy_function(&FunctionSpec {
            id: "greet".into(),
            name: "Greet".into(),
            runtime: "node-22".into(),
            code: "export default ({ res }) => res.send('hi');".into(),
            verify_jwt: false,
        }).unwrap();
        assert_eq!((func.id.as_str(), func.detail.as_str()), ("greet", "node-22"));
        let exec = conn.invoke_function("greet", &json!({"name": "Ada"})).unwrap();
        assert_eq!(exec["responseBody"], json!("ok"));
        conn.delete_function("greet").unwrap();

        let push_id = conn.send_push("Hello", "Body", "topic:news").unwrap();
        assert_eq!(push_id, "msg1");

        let seen = seen.lock().unwrap();
        assert!(seen.iter().any(|r| r.0 == "POST" && r.1 == "/v1/databases/main/collections/items/attributes/string"));
        assert!(seen.iter().any(|r| r.0 == "POST" && r.1 == "/v1/databases/main/collections/items/attributes/integer"));
        assert!(seen.iter().any(|r| r.0 == "POST" && r.1 == "/v1/functions/greet/deployments" && r.3.contains("filename=\"code.tar.gz\"")));
        assert!(seen.iter().any(|r| r.0 == "POST" && r.1 == "/v1/messaging/messages/push" && r.3.contains("\"topics\":[\"news\"]")));
    }

    #[test]
    fn firebase_rules_push_and_functions_work_against_mock_apis() {
        let _guard = ENV_LOCK.lock().unwrap();
        let base_holder: Arc<Mutex<String>> = Arc::default();
        let base_ref = base_holder.clone();
        let (base, seen) = server_handler(move |method, path, _| {
            let base_url = base_ref.lock().unwrap().clone();
            match (method, path) {
                ("GET", "/v1/projects/demo-x/releases/cloud.firestore") => (200, r#"{"name":"projects/demo-x/releases/cloud.firestore","rulesetName":"projects/demo-x/rulesets/rs1"}"#.into()),
                ("GET", "/v1/projects/demo-x/rulesets/rs1") => (200, r#"{"source":{"files":[{"name":"firestore.rules","content":"rules_version = '2';"}]}}"#.into()),
                ("POST", "/v1/projects/demo-x/rulesets") => (200, r#"{"name":"projects/demo-x/rulesets/rs2"}"#.into()),
                ("PATCH", "/v1/projects/demo-x/releases/cloud.firestore") => (200, "{}".into()),
                ("POST", "/v1/projects/demo-x/messages:send") => (200, r#"{"name":"projects/demo-x/messages/m42"}"#.into()),
                ("POST", "/v2/projects/demo-x/locations/us-central1/functions:generateUploadUrl") => {
                    (200, format!(r#"{{"uploadUrl":"{base_url}/upload-slot","storageSource":{{"bucket":"b1","object":"o1.zip"}}}}"#))
                }
                ("PUT", "/upload-slot") => (200, String::new()),
                ("POST", p) if p.starts_with("/v2/projects/demo-x/locations/us-central1/functions?functionId=") => (409, r#"{"error":{"message":"exists"}}"#.into()),
                ("PATCH", "/v2/projects/demo-x/locations/us-central1/functions/hello") => (200, r#"{"name":"op1"}"#.into()),
                ("DELETE", "/v2/projects/demo-x/locations/us-central1/functions/hello") => (200, "{}".into()),
                _ => (200, "{}".into()),
            }
        });
        *base_holder.lock().unwrap() = base.clone();

        std::env::set_var("FULLAPP_FIREBASE_RULES_API", format!("{base}/v1"));
        std::env::set_var("FULLAPP_FCM_API", format!("{base}/v1"));
        std::env::set_var("FULLAPP_CLOUD_FUNCTIONS_API", &base);

        let conn = Conn::Firebase { project: "demo-x".into(), database: "(default)".into(), bucket: String::new(), emulators: Emulators::default(), token: "tok".into() };
        let rules = conn.get_rules().unwrap();
        assert_eq!(rules, "rules_version = '2';");
        conn.deploy_rules("rules_version = '2';\nservice cloud.firestore {}").unwrap();

        let msg_topic = conn.send_push("Alert", "Hello", "news").unwrap();
        assert_eq!(msg_topic, "projects/demo-x/messages/m42");
        let msg_token = conn.send_push("Direct", "Hi", "abc:def123").unwrap();
        assert_eq!(msg_token, "projects/demo-x/messages/m42");

        let deployed = conn.create_or_deploy_function(&FunctionSpec {
            id: "hello".into(),
            name: "Hello".into(),
            runtime: "nodejs20".into(),
            code: "exports.hello = (req, res) => res.send('ok');".into(),
            verify_jwt: false,
        }).unwrap();
        assert_eq!(deployed.id, "hello");
        conn.delete_function("hello").unwrap();

        std::env::remove_var("FULLAPP_FIREBASE_RULES_API");
        std::env::remove_var("FULLAPP_FCM_API");
        std::env::remove_var("FULLAPP_CLOUD_FUNCTIONS_API");

        let seen = seen.lock().unwrap();
        assert!(seen.iter().any(|r| r.0 == "PATCH" && r.1 == "/v1/projects/demo-x/releases/cloud.firestore" && r.3.contains("rs2")));
        assert!(seen.iter().any(|r| r.0 == "POST" && r.1 == "/v1/projects/demo-x/messages:send" && r.3.contains("\"topic\":\"news\"")));
        assert!(seen.iter().any(|r| r.0 == "POST" && r.1 == "/v1/projects/demo-x/messages:send" && r.3.contains("\"token\":\"abc:def123\"")));
        assert!(seen.iter().any(|r| r.0 == "PUT" && r.1 == "/upload-slot" && r.3.starts_with("PK")));
        assert!(seen.iter().any(|r| r.0 == "PATCH" && r.1 == "/v2/projects/demo-x/locations/us-central1/functions/hello"));
        assert!(seen.iter().any(|r| r.0 == "DELETE" && r.1 == "/v2/projects/demo-x/locations/us-central1/functions/hello"));
    }

    #[test]
    #[ignore]
    fn firebase_emulators_end_to_end() {
        let host = std::env::var("FULLAPP_FIREBASE_EMULATOR_HOST").unwrap_or_else(|_| "127.0.0.1".into());
        let emulators = Emulators { firestore: Some(format!("{host}:8080")), auth: Some(format!("{host}:9099")), storage: None };
        let conn = Conn::Firebase { project: "demo-fullapp".into(), database: "(default)".into(), bucket: String::new(), emulators, token: String::new() };
        let table = format!("admin_e2e_{}", std::process::id());
        let mut values = Map::new();
        values.insert("title".into(), json!("Milk"));
        values.insert("count".into(), json!(2));
        conn.save_row(&table, None, &values).unwrap();
        let rows = conn.rows(&table).unwrap();
        assert_eq!((rows.len(), rows[0].values["count"].as_i64()), (1, Some(2)));
        values.insert("count".into(), json!(3));
        conn.save_row(&table, Some(&rows[0].id), &values).unwrap();
        assert_eq!(conn.rows(&table).unwrap()[0].values["count"].as_i64(), Some(3));
        assert!(conn.tables(&[]).unwrap().iter().any(|t| t.id == table && t.count == Some(1)));
        conn.delete_row(&table, &rows[0].id).unwrap();
        assert!(conn.rows(&table).unwrap().is_empty());
        let email = format!("admin-e2e-{}@example.com", std::process::id());
        conn.add_user(&email, "test1234").unwrap();
        let user = conn.users().unwrap().into_iter().find(|u| u.name == email).unwrap();
        conn.delete_user(&user.id).unwrap();
        assert!(!conn.users().unwrap().iter().any(|u| u.name == email));
    }

    #[test]
    #[ignore]
    fn supabase_emulator_end_to_end() {
        let url = std::env::var("FULLAPP_SUPABASE").unwrap_or_else(|_| "http://127.0.0.1:4200".into());
        let conn = Conn::Supabase { url, key: "supabase_service_role_key_example".into(), token: String::new(), management: String::new(), reference: String::new() };
        assert!(conn.tables(&["todos".into()]).unwrap().iter().any(|t| t.id == "todos"));
        let before = conn.rows("todos").unwrap();
        assert!(!before.is_empty());
        let mut values = Map::new();
        values.insert("title".into(), json!(format!("admin e2e {}", std::process::id())));
        conn.save_row("todos", Some(&before[0].id), &values).unwrap();
        assert_eq!(conn.rows("todos").unwrap().iter().find(|r| r.id == before[0].id).unwrap().values["title"], values["title"]);
        conn.save_row("todos", Some(&before[0].id), &before[0].values.iter().filter(|(k, _)| *k == "title").map(|(k, v)| (k.clone(), v.clone())).collect()).unwrap();
        assert!(conn.functions().unwrap_err().contains("Supabase-hosted"));
    }

    const TEST_KEY_DER: &[u8] = include_bytes!("admin_test_key.der");
}
