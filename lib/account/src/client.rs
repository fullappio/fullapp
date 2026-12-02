use crate::{Config, Error};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
    Patch,
    Put,
    Delete,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub method: Method,
    pub path: String,
    pub body: Option<Value>,
    pub session: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Response {
    pub status: u16,
    pub body: String,
    pub headers: Vec<(String, String)>,
}

impl Response {
    pub fn json(status: u16, body: &str) -> Response {
        Response { status, body: body.to_string(), headers: Vec::new() }
    }

    pub fn with_header(mut self, name: &str, value: &str) -> Response {
        self.headers.push((name.to_ascii_lowercase(), value.to_string()));
        self
    }

    fn header_values<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a str> + 'a {
        self.headers.iter().filter(move |(key, _)| key.eq_ignore_ascii_case(name)).map(|(_, value)| value.as_str())
    }
}

pub trait Transport: Send + Sync {
    fn send(&self, config: &Config, request: &Request) -> Result<Response, Error>;

    /// Téléverse un fichier (Appwrite Storage) en multipart.
    fn upload(&self, _config: &Config, _path: &str, _fields: Vec<(String, String)>, _file: (&str, &str, &[u8]), _session: Option<&str>) -> Result<Response, Error> {
        Err(Error::Unreachable)
    }

    /// Lit un fichier binaire (Appwrite Storage).
    fn download(&self, _config: &Config, _path: &str, _session: Option<&str>) -> Result<Vec<u8>, Error> {
        Err(Error::Unreachable)
    }
}

pub struct Http {
    client: reqwest::blocking::Client,
}

impl Default for Http {
    fn default() -> Http {
        Http::new()
    }
}

impl Http {
    pub fn new() -> Http {
        let client = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(20))
            .connect_timeout(Duration::from_secs(10))
            .user_agent(format!("FullApp/{}", env!("CARGO_PKG_VERSION")))
            .build()
            .unwrap_or_else(|_| reqwest::blocking::Client::new());
        Http { client }
    }
}

impl Transport for Http {
    fn send(&self, config: &Config, request: &Request) -> Result<Response, Error> {
        let method = match request.method {
            Method::Get => reqwest::Method::GET,
            Method::Post => reqwest::Method::POST,
            Method::Patch => reqwest::Method::PATCH,
            Method::Put => reqwest::Method::PUT,
            Method::Delete => reqwest::Method::DELETE,
        };
        let mut builder = self
            .client
            .request(method, format!("{}{}", config.endpoint, request.path))
            .header("X-Appwrite-Project", &config.project)
            .header("Content-Type", "application/json");
        if let Some(session) = &request.session {
            builder = builder.header("X-Appwrite-Session", session);
        }
        if let Some(body) = &request.body {
            builder = builder.body(body.to_string());
        }
        let response = builder.send().map_err(|_| Error::Unreachable)?;
        let status = response.status().as_u16();
        let headers = response.headers().iter().filter_map(|(name, value)| Some((name.as_str().to_ascii_lowercase(), value.to_str().ok()?.to_string()))).collect();
        let body = response.text().map_err(|_| Error::Unreachable)?;
        Ok(Response { status, body, headers })
    }

    fn upload(&self, config: &Config, path: &str, fields: Vec<(String, String)>, file: (&str, &str, &[u8]), session: Option<&str>) -> Result<Response, Error> {
        let mut form = reqwest::blocking::multipart::Form::new();
        for (name, value) in fields {
            form = form.text(name, value);
        }
        let part = reqwest::blocking::multipart::Part::bytes(file.2.to_vec())
            .file_name(file.1.to_string())
            .mime_str("application/octet-stream")
            .map_err(|_| Error::Unreachable)?;
        form = form.part(file.0.to_string(), part);
        let mut builder = self
            .client
            .post(format!("{}{}", config.endpoint, path))
            .header("X-Appwrite-Project", &config.project)
            .multipart(form);
        if let Some(session) = session {
            builder = builder.header("X-Appwrite-Session", session);
        }
        let response = builder.send().map_err(|_| Error::Unreachable)?;
        let status = response.status().as_u16();
        let body = response.text().map_err(|_| Error::Unreachable)?;
        Ok(Response { status, body: body, headers: Vec::new() })
    }

    fn download(&self, config: &Config, path: &str, session: Option<&str>) -> Result<Vec<u8>, Error> {
        let mut builder = self
            .client
            .get(format!("{}{}", config.endpoint, path))
            .header("X-Appwrite-Project", &config.project);
        if let Some(session) = session {
            builder = builder.header("X-Appwrite-Session", session);
        }
        let response = builder.send().map_err(|_| Error::Unreachable)?;
        if !response.status().is_success() {
            let status = response.status().as_u16();
            let body = response.text().unwrap_or_default();
            return Err(Error::from_response(status, &body));
        }
        response.bytes().map(|bytes| bytes.to_vec()).map_err(|_| Error::Unreachable)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct User {
    #[serde(rename = "$id", default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub email: String,
    #[serde(default, rename = "emailVerification")]
    pub email_verified: bool,
}

impl User {
    pub fn display_name(&self) -> String {
        let name = self.name.trim();
        if name.is_empty() {
            self.email.split('@').next().unwrap_or_default().to_string()
        } else {
            name.to_string()
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pub id: String,
    pub user_id: String,
    pub secret: String,
    pub expire: String,
}

#[derive(Default, Deserialize)]
struct SessionBody {
    #[serde(rename = "$id", default)]
    id: String,
    #[serde(rename = "userId", default)]
    user_id: String,
    #[serde(default)]
    secret: String,
    #[serde(default)]
    expire: String,
}

#[derive(Clone)]
pub struct Client {
    config: Config,
    transport: Arc<dyn Transport>,
}

fn email(text: &str) -> Result<String, Error> {
    let text = text.trim();
    let valid = match text.split_once('@') {
        Some((local, domain)) => !local.is_empty() && domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.') && !domain.contains('@'),
        None => false,
    };
    if valid && !text.chars().any(char::is_whitespace) {
        Ok(text.to_string())
    } else {
        Err(Error::EmailInvalid)
    }
}

fn new_password(password: &str) -> Result<(), Error> {
    if password.chars().count() < 8 {
        Err(Error::PasswordTooShort)
    } else {
        Ok(())
    }
}

fn given_password(password: &str) -> Result<(), Error> {
    if password.is_empty() {
        Err(Error::PasswordMissing)
    } else {
        Ok(())
    }
}

fn decoded(text: &str) -> String {
    let bytes = text.as_bytes();
    let hex = |byte: u8| (byte as char).to_digit(16).map(|digit| digit as u8);
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match (bytes[i], bytes.get(i + 1).copied().and_then(hex), bytes.get(i + 2).copied().and_then(hex)) {
            (b'%', Some(high), Some(low)) => {
                out.push(high * 16 + low);
                i += 3;
            }
            (b'+', _, _) => {
                out.push(b' ');
                i += 1;
            }
            (byte, _, _) => {
                out.push(byte);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub fn recovery_link(link: &str) -> Option<(String, String)> {
    let query = link.trim().split_once('?').map_or(link.trim(), |(_, query)| query);
    let query = query.split('#').next().unwrap_or(query);
    let mut user = None;
    let mut secret = None;
    for pair in query.split('&') {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        match key {
            "userId" => user = Some(decoded(value)),
            "secret" => secret = Some(decoded(value)),
            _ => {}
        }
    }
    Some((user.filter(|u| !u.is_empty())?, secret.filter(|s| !s.is_empty())?))
}

impl Client {
    pub fn new(config: Config) -> Client {
        Client::with_transport(config, Arc::new(Http::new()))
    }

    pub fn with_transport(config: Config, transport: Arc<dyn Transport>) -> Client {
        Client { config, transport }
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    fn call(&self, method: Method, path: &str, body: Option<Value>, session: Option<&str>) -> Result<Response, Error> {
        let request = Request { method, path: path.to_string(), body, session: session.map(str::to_string) };
        let response = self.transport.send(&self.config, &request)?;
        if (200..300).contains(&response.status) {
            Ok(response)
        } else {
            Err(Error::from_response(response.status, &response.body))
        }
    }

    fn user(response: Response) -> Result<User, Error> {
        serde_json::from_str(&response.body).map_err(|_| Error::Server { code: response.status, message: String::new() })
    }

    pub fn sign_up(&self, name: &str, address: &str, password: &str) -> Result<User, Error> {
        let name = name.trim();
        if name.is_empty() {
            return Err(Error::NameMissing);
        }
        let address = email(address)?;
        new_password(password)?;
        let body = json!({ "userId": "unique()", "email": address, "password": password, "name": name });
        Client::user(self.call(Method::Post, "/account", Some(body), None)?)
    }

    pub fn sign_in(&self, address: &str, password: &str) -> Result<Session, Error> {
        let address = email(address)?;
        given_password(password)?;
        let response = self.call(Method::Post, "/account/sessions/email", Some(json!({ "email": address, "password": password })), None)?;
        let body: SessionBody = serde_json::from_str(&response.body).unwrap_or_default();
        let cookie = format!("a_session_{}", self.config.project);
        let fallback = || {
            response.header_values("x-fallback-cookies").find_map(|value| {
                let cookies: serde_json::Map<String, Value> = serde_json::from_str(value).ok()?;
                cookies.get(&cookie)?.as_str().map(str::to_string)
            })
        };
        let set_cookie = || {
            response.header_values("set-cookie").find_map(|value| {
                let first = value.split(';').next()?.trim();
                let (name, secret) = first.split_once('=')?;
                (name == cookie).then(|| decoded(secret))
            })
        };
        let secret = Some(body.secret).filter(|s| !s.is_empty()).or_else(fallback).or_else(set_cookie).filter(|s| !s.is_empty()).ok_or(Error::NoSessionSecret)?;
        Ok(Session { id: body.id, user_id: body.user_id, secret, expire: body.expire })
    }

    pub fn account(&self, secret: &str) -> Result<User, Error> {
        Client::user(self.call(Method::Get, "/account", None, Some(secret))?)
    }

    pub fn update_name(&self, secret: &str, name: &str) -> Result<User, Error> {
        let name = name.trim();
        if name.is_empty() {
            return Err(Error::NameMissing);
        }
        Client::user(self.call(Method::Patch, "/account/name", Some(json!({ "name": name })), Some(secret))?)
    }

    pub fn update_email(&self, secret: &str, address: &str, password: &str) -> Result<User, Error> {
        let address = email(address)?;
        given_password(password)?;
        Client::user(self.call(Method::Patch, "/account/email", Some(json!({ "email": address, "password": password })), Some(secret))?)
    }

    pub fn update_password(&self, secret: &str, password: &str, old: &str) -> Result<User, Error> {
        given_password(old)?;
        new_password(password)?;
        Client::user(self.call(Method::Patch, "/account/password", Some(json!({ "password": password, "oldPassword": old })), Some(secret))?)
    }

    pub fn recover(&self, address: &str) -> Result<(), Error> {
        let address = email(address)?;
        self.call(Method::Post, "/account/recovery", Some(json!({ "email": address, "url": self.config.recovery_url })), None).map(|_| ())
    }

    pub fn finish_recovery(&self, link: &str, password: &str) -> Result<(), Error> {
        let (user, secret) = recovery_link(link).ok_or(Error::RecoveryLinkInvalid)?;
        new_password(password)?;
        self.call(Method::Put, "/account/recovery", Some(json!({ "userId": user, "secret": secret, "password": password })), None).map(|_| ())
    }

    pub fn sign_out(&self, secret: &str) -> Result<(), Error> {
        self.call(Method::Delete, "/account/sessions/current", None, Some(secret)).map(|_| ())
    }

    /// Téléverse un fichier dans un bucket et rend sa fiche.
    ///
    /// `folder` range le fichier dans un dossier ; sans lui, il reste à la racine.
    pub fn upload_file(&self, secret: &str, bucket: &str, file_id: &str, name: &str, folder: Option<&str>, owner: &str, bytes: &[u8]) -> Result<CloudFile, Error> {
        if bytes.len() as u64 > crate::admin::MAX_FILE {
            return Err(Error::FileTooLarge);
        }
        let folder = folder.map(|folder| folder.trim_end_matches('/')).filter(|folder| !folder.is_empty());
        let mut fields = vec![
            ("fileId".to_string(), file_id.to_string()),
            ("permissions[]".to_string(), format!("read(\"user:{owner}\")")),
            ("permissions[]".to_string(), format!("update(\"user:{owner}\")")),
            ("permissions[]".to_string(), format!("delete(\"user:{owner}\")")),
        ];
        if let Some(folder) = folder {
            fields.push(("folder".to_string(), folder.to_string()));
        }
        let path = format!("/storage/buckets/{bucket}/files");
        let response = self.transport.upload(&self.config, &path, fields, ("file", name, bytes), Some(secret))?;
        if !(200..300).contains(&response.status) {
            return Err(Error::from_response(response.status, &response.body));
        }
        let file: CloudFile = serde_json::from_str(&response.body).map_err(|error| Error::Server { code: response.status, message: format!("fiche du fichier illisible : {error}") })?;
        if let Some(folder) = folder {
            let returned = file.folder.trim_matches('/');
            let wanted = folder.trim_matches('/');
            if returned.is_empty() {
                return Err(Error::FolderUnsupported);
            }
            if returned != wanted {
                return Err(Error::Server { code: response.status, message: format!("le serveur a rangé le fichier dans « {returned} » au lieu de « {wanted} »") });
            }
        }
        if file.name != name {
            return Err(Error::Server { code: response.status, message: format!("le serveur a nommé le fichier « {} » au lieu de « {name} »", file.name) });
        }
        if file.size != bytes.len() as u64 {
            return Err(Error::Server { code: response.status, message: format!("le serveur annonce {} octets au lieu de {}", file.size, bytes.len()) });
        }
        Ok(file)
    }

    /// Les fichiers du bucket visibles par la session, avec leurs requêtes Appwrite.
    pub fn files(&self, secret: &str, bucket: &str, queries: &[String]) -> Result<CloudPage, Error> {
        let mut path = format!("/storage/buckets/{bucket}/files");
        if !queries.is_empty() {
            let params: Vec<String> = queries.iter().map(|query| format!("queries[]={}", url_encode(query))).collect();
            path.push('?');
            path.push_str(&params.join("&"));
        }
        let response = self.call(Method::Get, &path, None, Some(secret))?;
        serde_json::from_str(&response.body).map_err(|error| Error::Server { code: response.status, message: format!("liste des fichiers illisible : {error}") })
    }

    /// Le contenu d'un fichier du bucket.
    pub fn download_file(&self, secret: &str, bucket: &str, file_id: &str) -> Result<Vec<u8>, Error> {
        let path = format!("/storage/buckets/{bucket}/files/{file_id}/download");
        self.transport.download(&self.config, &path, Some(secret))
    }

    /// Supprime un fichier du bucket. Un fichier déjà absent n'est pas une erreur.
    pub fn delete_file(&self, secret: &str, bucket: &str, file_id: &str) -> Result<(), Error> {
        match self.call(Method::Delete, &format!("/storage/buckets/{bucket}/files/{file_id}"), None, Some(secret)) {
            Ok(_) => Ok(()),
            Err(Error::Server { code: 404, .. }) => Ok(()),
            Err(error) => Err(error),
        }
    }
}

/// Une requête Appwrite : les fichiers dont `attribute` vaut l'une des `values`.
pub fn query_equal(attribute: &str, values: &[&str]) -> String {
    json!({ "method": "equal", "attribute": attribute, "values": values }).to_string()
}

/// Une requête Appwrite : les fichiers dont `attribute` commence par `value`.
pub fn query_starts_with(attribute: &str, value: &str) -> String {
    json!({ "method": "startsWith", "attribute": attribute, "values": [value] }).to_string()
}

/// Une requête Appwrite : au plus `limit` fichiers.
pub fn query_limit(limit: u32) -> String {
    json!({ "method": "limit", "values": [limit] }).to_string()
}

/// Une requête Appwrite : les fichiers après celui d'identifiant `id`.
pub fn query_cursor_after(id: &str) -> String {
    json!({ "method": "cursorAfter", "values": [id] }).to_string()
}

fn url_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(byte as char),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// Un fichier de projet gardé dans Appwrite Storage.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct CloudFile {
    #[serde(rename = "$id", default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(rename = "sizeOriginal", default)]
    pub size: u64,
    #[serde(default)]
    pub folder: String,
    #[serde(default)]
    pub key: String,
    #[serde(rename = "$permissions", default)]
    pub permissions: Vec<String>,
    #[serde(rename = "$createdAt", default)]
    pub created: String,
    #[serde(rename = "$updatedAt", default)]
    pub updated: String,
}

impl CloudFile {
    /// Vrai quand une permission du fichier appartient à `user_id`.
    pub fn owned_by(&self, user_id: &str) -> bool {
        let owner = format!("user:{user_id}");
        self.permissions.iter().any(|permission| permission.contains(&owner))
    }
}

/// Une page de fichiers du bucket (réponse de liste Appwrite).
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct CloudPage {
    pub total: u64,
    pub files: Vec<CloudFile>,
}

#[cfg(any(test, feature = "test-support"))]
pub struct Recorded {
    replies: std::sync::Mutex<std::collections::VecDeque<Result<Response, Error>>>,
    sent: std::sync::Mutex<Vec<Request>>,
}

#[cfg(any(test, feature = "test-support"))]
impl Recorded {
    pub fn new(replies: Vec<Result<Response, Error>>) -> Arc<Recorded> {
        Arc::new(Recorded { replies: std::sync::Mutex::new(replies.into()), sent: std::sync::Mutex::new(Vec::new()) })
    }

    pub fn requests(&self) -> Vec<Request> {
        self.sent.lock().unwrap_or_else(|lock| lock.into_inner()).clone()
    }
}

#[cfg(any(test, feature = "test-support"))]
impl Transport for Recorded {
    fn send(&self, _config: &Config, request: &Request) -> Result<Response, Error> {
        self.sent.lock().unwrap_or_else(|lock| lock.into_inner()).push(request.clone());
        self.replies.lock().unwrap_or_else(|lock| lock.into_inner()).pop_front().unwrap_or(Err(Error::Unreachable))
    }
}
