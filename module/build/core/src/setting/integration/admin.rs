use crate::core::model::Project;
use crate::core::project_setting::{appwrite, firebase, supabase};
use serde_json::{json, Map, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind { Firebase, Supabase, Appwrite }

impl Kind {
    pub const ALL: [Kind; 3] = [Kind::Firebase, Kind::Supabase, Kind::Appwrite];

    pub fn name(self) -> &'static str {
        match self { Kind::Firebase => "Firebase", Kind::Supabase => "Supabase", Kind::Appwrite => "Appwrite" }
    }

    pub fn functions(self) -> &'static str {
        match self { Kind::Firebase => "Cloud Functions", Kind::Supabase => "Edge Functions", Kind::Appwrite => "Functions" }
    }

    pub fn of(name: &str) -> Option<Kind> { Kind::ALL.into_iter().find(|k| k.name().eq_ignore_ascii_case(name)) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Section { #[default] Database, Storage, Users, Secrets, Push, Functions }

impl Section {
    pub const ALL: [Section; 6] = [Section::Database, Section::Storage, Section::Users, Section::Secrets, Section::Push, Section::Functions];
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Table { pub id: String, pub name: String, pub count: Option<u64> }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row { pub id: String, pub values: Map<String, Value> }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Item { pub id: String, pub name: String, pub detail: String }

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
    };
    (!id.is_empty()).then_some(id)
}

pub fn enabled(p: &Project, kind: Kind) -> bool {
    match kind {
        Kind::Firebase => crate::setting::project_setup::firebase::export::enabled(p),
        Kind::Supabase => supabase::ENABLED.on(p) || crate::run::local_backend::supabase(p),
        Kind::Appwrite => appwrite::ENABLED.on(p),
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
        match self { Conn::Firebase { .. } => Kind::Firebase, Conn::Supabase { .. } => Kind::Supabase, Conn::Appwrite { .. } => Kind::Appwrite }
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
        }
        Ok(())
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
        if token.is_empty() { return Err("Add a Supabase access token in Project Settings › Backend to manage Edge Functions and secrets.".into()); }
        Ok((format!("{management}/v1/projects/{reference}"), vec![("Authorization", format!("Bearer {token}"))]))
    }

    fn aw(&self) -> (String, Vec<(&'static str, String)>) {
        let Conn::Appwrite { endpoint, project, key } = self else { unreachable!() };
        (endpoint.clone(), vec![("X-Appwrite-Project", project.clone()), ("X-Appwrite-Key", key.clone()), ("X-Appwrite-Response-Format", "1.6.0".into())])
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
                let v = json_of(call("GET", &format!("{base}/databases/{}/documents", table.replace('/', "/collections/")), &h, None)?)?;
                Ok(v["documents"].as_array().cloned().unwrap_or_default().into_iter().map(|d| Row {
                    id: str_at(&d, "/$id").to_string(),
                    values: d.as_object().map(|o| o.iter().filter(|(k, _)| !k.starts_with('$')).map(|(k, v)| (k.clone(), v.clone())).collect()).unwrap_or_default(),
                }).collect())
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
        }
        Ok(())
    }

    pub fn delete_row(&self, table: &str, id: &str) -> Result<(), String> {
        self.ready()?;
        match self {
            Conn::Firebase { .. } => { let (base, h) = self.firestore(); call("DELETE", &format!("{base}/{}/{}", encode(table), encode(id)), &h, None)?; }
            Conn::Supabase { url, .. } => { call("DELETE", &format!("{url}/rest/v1/{}?id=eq.{}", encode(table), encode(id)), &self.supa(), None)?; }
            Conn::Appwrite { .. } => { let (base, h) = self.aw(); call("DELETE", &format!("{base}/databases/{}/documents/{id}", table.replace('/', "/collections/")), &h, None)?; }
        }
        Ok(())
    }

    pub fn buckets(&self) -> Result<Vec<Item>, String> {
        self.ready()?;
        match self {
            Conn::Firebase { bucket, project, emulators, token, .. } => {
                if !bucket.is_empty() || emulators.storage.is_some() || token.is_empty() {
                    return Ok(if bucket.is_empty() { vec![] } else { vec![Item { id: bucket.clone(), name: bucket.clone(), detail: "Cloud Storage".into() }] });
                }
                let v = json_of(call("GET", &format!("https://storage.googleapis.com/storage/v1/b?project={}", encode(project)), &self.google()?, None)?)?;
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
        }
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
        }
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
        }
    }

    pub fn add_user(&self, email: &str, password: &str) -> Result<(), String> {
        self.ready()?;
        match self {
            Conn::Firebase { .. } => { let (base, h) = self.identity(); call("POST", &format!("{base}/accounts"), &h, Some(json!({"email": email, "password": password}).to_string()))?; }
            Conn::Supabase { url, .. } => { call("POST", &format!("{url}/auth/v1/admin/users"), &self.supa(), Some(json!({"email": email, "password": password, "email_confirm": true}).to_string()))?; }
            Conn::Appwrite { .. } => { let (base, h) = self.aw(); call("POST", &format!("{base}/users"), &h, Some(json!({"userId": "unique()", "email": email, "password": password}).to_string()))?; }
        }
        Ok(())
    }

    pub fn delete_user(&self, id: &str) -> Result<(), String> {
        self.ready()?;
        match self {
            Conn::Firebase { .. } => { let (base, h) = self.identity(); call("POST", &format!("{base}/accounts:delete"), &h, Some(json!({"localId": id}).to_string()))?; }
            Conn::Supabase { url, .. } => { call("DELETE", &format!("{url}/auth/v1/admin/users/{}", encode(id)), &self.supa(), None)?; }
            Conn::Appwrite { .. } => { let (base, h) = self.aw(); call("DELETE", &format!("{base}/users/{id}"), &h, None)?; }
        }
        Ok(())
    }

    pub fn functions(&self) -> Result<Vec<Item>, String> {
        self.ready()?;
        match self {
            Conn::Firebase { project, .. } => {
                let h = self.google()?;
                let v = json_of(call("GET", &format!("https://cloudfunctions.googleapis.com/v2/projects/{project}/locations/-/functions"), &h, None)?)?;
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
                if reader.read_line(&mut first).is_err() { continue; }
                let mut parts = first.split_whitespace();
                let (method, path) = (parts.next().unwrap_or("").to_string(), parts.next().unwrap_or("").to_string());
                let mut headers = vec![];
                let mut length = 0;
                loop {
                    let mut line = String::new();
                    reader.read_line(&mut line).unwrap();
                    let line = line.trim_end();
                    if line.is_empty() { break; }
                    let (k, v) = line.split_once(':').unwrap();
                    if k.eq_ignore_ascii_case("content-length") { length = v.trim().parse().unwrap(); }
                    headers.push((k.to_lowercase(), v.trim().to_string()));
                }
                let mut body = vec![0; length];
                reader.read_exact(&mut body).unwrap();
                log.lock().unwrap().push((method.clone(), path.clone(), headers, String::from_utf8_lossy(&body).into_owned()));
                let answer = answers.iter().find(|(p, _)| path.starts_with(p)).map(|a| a.1).unwrap_or("{}");
                let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Range: 0-0/7\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{answer}", answer.len());
            }
        });
        (base, seen)
    }

    #[test]
    fn appwrite_reads_and_writes_through_its_api_with_the_key_in_headers_only() {
        let (base, seen) = server(vec![
            ("/v1/databases/main/collections/todos/documents?", r#"{"total":2,"documents":[]}"#),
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
