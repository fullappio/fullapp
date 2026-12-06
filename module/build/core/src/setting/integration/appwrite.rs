use crate::core::model::{DataType, Project, VarType, Variable};
use crate::core::project_setting::{self as setting, appwrite};
use crate::export::codegen::CodeFile;
use serde_json::Value;

pub const DOCS: &str = "https://appwrite.io/docs/products/auth";
pub const EMAIL_DOCS: &str = "https://appwrite.io/docs/products/auth/email-password";
pub const PLATFORM_DOCS: &str = "https://appwrite.io/docs/quick-starts/flutter";
pub const OAUTH_DOCS: &str = "https://appwrite.io/docs/products/auth/oauth2";
pub const ANONYMOUS_DOCS: &str = "https://appwrite.io/docs/products/auth/anonymous";
pub const PACKAGE: &str = "appwrite";
pub const VERSION: &str = "28.6.1";
pub const DESUGAR: &str = "com.android.tools:desugar_jdk_libs:2.1.4";

pub const BACKEND_FILE: &str = "lib/backend/appwrite/appwrite.dart";
pub const AUTH_FILE: &str = "lib/auth/appwrite_auth/appwrite_auth.dart";
pub const WEB_CALLBACK_FILE: &str = "web/auth.html";
pub const CALLBACK_ACTIVITY: &str = "com.linusu.flutter_web_auth_2.CallbackActivity";
pub const OAUTH_PROVIDERS: [(&str, &str); 2] = [("Google", "google"), ("Apple", "apple")];

pub const ERROR_ENDPOINT: &str = "Appwrite Setup: Project uses Appwrite but the API endpoint is not specified";
pub const ERROR_ENDPOINT_URL: &str = "Appwrite Setup: The Appwrite API endpoint must be an http(s) address ending with /v1, e.g. https://appwrite.example.com/v1";
pub const ERROR_PROJECT_ID: &str = "Appwrite Setup: Project uses Appwrite but the Project ID is not specified";
pub const ERROR_REDIRECT_URL: &str = "Appwrite Setup: The redirect URL must be an http(s) address";

pub const DEFAULT_ENDPOINT: &str = "https://cloud.appwrite.io/v1";
pub const ERROR_NO_DATABASE: &str = "This Appwrite project has no database yet: create one in the Appwrite console (Databases), then reimport the schema.";

pub fn enabled(p: &Project) -> bool { appwrite::ENABLED.on(p) }

/// The single condition of everything Appwrite exports (files, package, client in `main`, auth, actions, queries):
/// Appwrite is switched on and its endpoint and project ID are set.
pub fn active(p: &Project) -> bool { enabled(p) && configured(p) }

/// Switches Appwrite on or off; switching it on fills the endpoint of Appwrite Cloud when none is set yet.
pub fn turn_on(p: &mut Project, on: bool) {
    appwrite::ENABLED.set(p, on);
    if on && appwrite::ENDPOINT.is_blank(p) { appwrite::ENDPOINT.set(p, DEFAULT_ENDPOINT); }
    if !on { appwrite::PUSH.set(p, false); }
}

pub fn auth(p: &Project) -> bool {
    setting::auth::ENABLED.on(p) && setting::auth::TYPE.str(p) == "Appwrite" && active(p)
}

pub fn uses(p: &Project) -> bool {
    active(p)
        && (auth(p)
            || crate::action::export::calls(p).iter().any(|c| {
                c.kind.starts_with("appwrite_")
                    || (c.kind == "delete_data" && c.get("destination") == "Appwrite Storage")
                    || (c.kind == "upload_save_media" && crate::action::export::uploads_to_appwrite(p))
            })
            || crate::editor::property::inspector_export::uses_query(p, crate::editor::property::inspector::QueryKind::Appwrite))
}

pub fn endpoint(p: &Project) -> String { appwrite::ENDPOINT.str(p).trim().trim_end_matches('/').to_string() }
pub fn project_id(p: &Project) -> String { appwrite::PROJECT_ID.str(p).trim().to_string() }
pub fn redirect_url(p: &Project) -> String { appwrite::REDIRECT_URL.str(p).trim().to_string() }
pub fn database_id(p: &Project) -> String {
    let id = appwrite::DATABASE_ID.str(p).trim();
    if id.is_empty() { "main".into() } else { id.to_string() }
}
pub fn bucket(p: &Project) -> String {
    let name = appwrite::BUCKET.str(p).trim();
    if name.is_empty() { "media".into() } else { name.to_string() }
}
pub fn collections<'a>(p: &'a Project) -> impl Iterator<Item = &'a DataType> {
    p.data_types.iter().filter(|t| t.folder == "Appwrite")
}

/// The databases of the project as the last connection read them: `(id, name)`.
pub fn databases(p: &Project) -> Vec<(String, String)> {
    appwrite::DATABASES_JSON.parse::<Value>(p).and_then(|v| v.as_array().cloned()).unwrap_or_default().iter()
        .filter_map(|d| Some((d.get("$id")?.as_str()?.to_string(), d.get("name").and_then(Value::as_str).unwrap_or("").to_string()))).collect()
}

/// The storage buckets as the last connection read them (`$id`, `name`, `$permissions`, `fileSecurity`).
pub fn buckets(p: &Project) -> Vec<Value> {
    appwrite::BUCKETS_JSON.parse::<Value>(p).and_then(|v| v.as_array().cloned()).unwrap_or_default()
}

fn http_url(value: &str) -> bool {
    let rest = value.strip_prefix("https://").or_else(|| value.strip_prefix("http://"));
    rest.is_some_and(|r| !r.is_empty() && !r.starts_with('/') && !r.contains(char::is_whitespace))
}

pub fn endpoint_valid(value: &str) -> bool { http_url(value) && value.trim_end_matches('/').ends_with("/v1") }

pub fn configured(p: &Project) -> bool {
    endpoint_valid(&endpoint(p)) && !project_id(p).is_empty()
}

/// What the connection still needs, as a short code (`endpoint`, `endpoint-url`, `project`, `key`), or `None` when the
/// endpoint, the project ID and the key are set. Settings › Backend says it in one sentence.
pub fn missing(p: &Project, has_key: bool) -> Option<&'static str> {
    let url = endpoint(p);
    if url.is_empty() { return Some("endpoint"); }
    if !endpoint_valid(&url) { return Some("endpoint-url"); }
    if project_id(p).is_empty() { return Some("project"); }
    if !has_key { return Some("key"); }
    None
}

pub fn supports(kind: &str, provider: &str) -> bool {
    match kind {
        "phone_sign_in" | "verify_sms_code" => false,
        "login" => matches!(provider, "" | "Email" | "Google" | "Apple" | "Anonymous"),
        _ => true,
    }
}

pub fn signs_in_with(p: &Project, providers: &[&str]) -> bool {
    auth(p) && crate::action::export::calls(p).iter().any(|c| c.kind == "login" && providers.contains(&c.get("provider")))
}

pub fn oauth(p: &Project) -> bool { signs_in_with(p, &["Google", "Apple"]) }
pub fn anonymous(p: &Project) -> bool { signs_in_with(p, &["Anonymous"]) }

pub fn callback_scheme(p: &Project) -> String { format!("appwrite-callback-{}", project_id(p)) }

pub fn oauth_redirect(p: &Project, provider: &str) -> Option<String> {
    configured(p).then(|| format!("{}/account/sessions/oauth2/callback/{provider}/{}", endpoint(p), project_id(p)))
}

fn attribute_type(attribute: &Value) -> VarType {
    match attribute.get("type").and_then(Value::as_str).unwrap_or("string") {
        "integer" => VarType::Integer,
        "double" | "float" | "number" => VarType::Double,
        "boolean" => VarType::Boolean,
        "datetime" | "date" => VarType::DateTime,
        "relationship" | "relation" => VarType::DocumentReference,
        "enum" => VarType::Enum,
        _ => VarType::String,
    }
}

pub fn schema_tables(schema: &Value) -> Vec<DataType> {
    let Some(list) = schema.get("collections").and_then(Value::as_array) else { return vec![] };
    list.iter().filter_map(|collection| {
        let id = collection.get("$id").and_then(Value::as_str).or_else(|| collection.get("name").and_then(Value::as_str))?;
        if id.trim().is_empty() { return None; }
        let fields = collection.get("attributes").and_then(Value::as_array).into_iter().flatten().filter_map(|attribute| {
            let key = attribute.get("key").and_then(Value::as_str)?;
            if key.trim().is_empty() || key.starts_with('$') { return None; }
            let mut field = Variable::new(key, attribute_type(attribute), "");
            field.is_list = attribute.get("array").and_then(Value::as_bool).unwrap_or(false);
            Some(field)
        }).collect();
        Some(DataType { name: id.trim().to_string(), fields, folder: "Appwrite".into() })
    }).collect()
}

/// What importing a schema changed: collections added or updated, collections gone from Appwrite and removed,
/// collections skipped because a data type outside the Appwrite folder already has their name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Applied { pub count: usize, pub removed: Vec<String>, pub skipped: Vec<String> }

pub fn apply_tables(p: &mut Project, tables: Vec<DataType>) -> Applied {
    let mut applied = Applied::default();
    let names: Vec<String> = tables.iter().map(|t| t.name.clone()).collect();
    p.data_types.retain(|t| {
        let gone = t.folder == "Appwrite" && !names.contains(&t.name);
        if gone { applied.removed.push(t.name.clone()); }
        !gone
    });
    for table in tables {
        if let Some(existing) = p.data_types.iter_mut().find(|t| t.folder == "Appwrite" && t.name == table.name) {
            *existing = table;
            applied.count += 1;
        } else if p.data_types.iter().any(|t| t.name == table.name) {
            applied.skipped.push(table.name);
        } else {
            p.data_types.push(table);
            applied.count += 1;
        }
    }
    applied
}

pub fn apply_schema(p: &mut Project, schema: &Value) -> Result<Applied, String> {
    let tables = schema_tables(schema);
    if tables.is_empty() {
        let database = schema.get("database").and_then(Value::as_str).map(str::to_string).unwrap_or_else(|| database_id(p));
        return Err(format!("The Appwrite database \"{database}\" has no collection: create one in the Appwrite console, then reimport the schema."));
    }
    let applied = apply_tables(p, tables);
    appwrite::COLLECTIONS_JSON.set(p, schema.to_string());
    Ok(applied)
}

/// Every database of the project with its collections, and every storage bucket, as the API key reads them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Discovery { pub databases: Vec<Database>, pub buckets: Vec<Value> }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Database { pub id: String, pub name: String, pub collections: Vec<Value> }

fn list_all(base: &str, path: &str, field: &str, headers: &[(&str, String)]) -> Result<Vec<Value>, String> {
    let mut out: Vec<Value> = vec![];
    loop {
        let limit = format!("{{\"method\":\"limit\",\"values\":[100]}}");
        let offset = format!("{{\"method\":\"offset\",\"values\":[{}]}}", out.len());
        let url = format!("{base}{path}?queries[]={}&queries[]={}", encode(&limit), encode(&offset));
        let reply = crate::setting::integration::admin::call("GET", &url, headers, None)?;
        let v: Value = serde_json::from_str(&reply.body).map_err(|e| format!("Unexpected answer from Appwrite: {e}"))?;
        let page = v.get(field).and_then(Value::as_array).cloned().unwrap_or_default();
        let total = v.get("total").and_then(Value::as_u64).unwrap_or(0) as usize;
        let n = page.len();
        out.extend(page);
        if n == 0 || n < 100 || out.len() >= total { break; }
    }
    Ok(out)
}

fn encode(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

pub fn discover(endpoint: &str, project: &str, key: &str) -> Result<Discovery, String> {
    if !endpoint_valid(endpoint) { return Err(ERROR_ENDPOINT_URL.into()); }
    if project.trim().is_empty() { return Err(ERROR_PROJECT_ID.into()); }
    if key.trim().is_empty() { return Err("Add the Appwrite API key in Project Settings › Backend to read the collections.".into()); }
    let base = endpoint.trim().trim_end_matches('/');
    let headers = [("X-Appwrite-Key", key.trim().to_string()), ("X-Appwrite-Project", project.trim().to_string()), ("X-Appwrite-Response-Format", "1.6.0".to_string())];
    let databases = list_all(base, "/databases", "databases", &headers).map_err(|e| format!("Could not read the Appwrite databases. {e}"))?;
    let mut out = Discovery::default();
    for db in databases {
        let id = db.get("$id").and_then(Value::as_str).unwrap_or("").to_string();
        if id.is_empty() { continue; }
        let collections = list_all(base, &format!("/databases/{}/collections", encode(&id)), "collections", &headers)?;
        out.databases.push(Database { name: db.get("name").and_then(Value::as_str).unwrap_or(&id).to_string(), id, collections });
    }
    out.buckets = list_all(base, "/storage/buckets", "buckets", &headers).unwrap_or_default().into_iter()
        .map(|b| serde_json::json!({"$id": b["$id"], "name": b["name"], "$permissions": b["$permissions"], "fileSecurity": b["fileSecurity"]})).collect();
    Ok(out)
}

/// Kept for the callers that read one database only.
pub fn fetch_schema(endpoint: &str, project: &str, key: &str, database: &str) -> Result<Value, String> {
    let found = discover(endpoint, project, key)?;
    let db = found.databases.into_iter().find(|d| d.id == database.trim()).ok_or_else(|| format!("No Appwrite database has the ID \"{}\".", database.trim()))?;
    Ok(serde_json::json!({"database": db.id, "total": db.collections.len(), "collections": db.collections}))
}

/// Stores what the connection read and imports the collections of the chosen database: the only one, or the one
/// already chosen. `Ok(None)` means several databases and none chosen yet.
pub fn apply_discovery(p: &mut Project, found: &Discovery) -> Result<Option<Applied>, String> {
    let list: Vec<Value> = found.databases.iter().map(|d| serde_json::json!({"$id": d.id, "name": d.name})).collect();
    appwrite::DATABASES_JSON.set(p, Value::Array(list).to_string());
    appwrite::BUCKETS_JSON.set(p, Value::Array(found.buckets.clone()).to_string());
    let chosen = appwrite::DATABASE_ID.raw(p).map(|s| s.trim().to_string()).filter(|id| found.databases.iter().any(|d| d.id == *id));
    let bucket_ok = appwrite::BUCKET.raw(p).is_some_and(|b| found.buckets.iter().any(|x| x["$id"] == b.trim()));
    if !bucket_ok {
        if let [only] = found.buckets.as_slice() { appwrite::BUCKET.set(p, only["$id"].as_str().unwrap_or("")); }
    }
    if found.databases.is_empty() { return Err(ERROR_NO_DATABASE.into()); }
    let id = match chosen {
        Some(id) => id,
        None if found.databases.len() == 1 => found.databases[0].id.clone(),
        None => return Ok(None),
    };
    choose_database(p, found, &id).map(Some)
}

pub fn choose_database(p: &mut Project, found: &Discovery, id: &str) -> Result<Applied, String> {
    let db = found.databases.iter().find(|d| d.id == id).ok_or_else(|| format!("No Appwrite database has the ID \"{id}\"."))?;
    appwrite::DATABASE_ID.set(p, db.id.clone());
    apply_schema(p, &serde_json::json!({"database": db.id, "total": db.collections.len(), "collections": db.collections}))
}

/// Does a permission list (`read("any")`, `create("users")`, `write("team:x")`…) grant `op` to some role?
pub fn grants(permissions: &[String], op: &str) -> bool {
    permissions.iter().any(|p| p.starts_with(&format!("{op}(")) || (op != "read" && p.starts_with("write(")))
}

fn permissions_of(v: &Value) -> Option<Vec<String>> {
    v.get("$permissions")?.as_array().map(|a| a.iter().filter_map(|p| p.as_str().map(str::to_string)).collect())
}

/// The operations (`read`, `create`, `update`, `delete`) the app can't do on a collection with its permissions, as the
/// app uses the client SDK without a key. Documents with their own permissions (`documentSecurity`) may still allow
/// reading, updating and deleting them.
pub fn denied(collection: &Value, ops: &[&str]) -> Vec<String> {
    let Some(perms) = permissions_of(collection) else { return vec![] };
    let own = collection.get("documentSecurity").or_else(|| collection.get("fileSecurity")).and_then(Value::as_bool).unwrap_or(false);
    ops.iter().filter(|op| !grants(&perms, op) && !(own && **op != "create")).map(|op| op.to_string()).collect()
}

pub fn schema_collection(p: &Project, name: &str) -> Option<Value> {
    appwrite::COLLECTIONS_JSON.parse::<Value>(p)?.get("collections")?.as_array()?.iter()
        .find(|c| c.get("$id").and_then(Value::as_str) == Some(name) || c.get("name").and_then(Value::as_str) == Some(name)).cloned()
}

pub fn permission_message(what: &str, name: &str, ops: &[String]) -> String {
    let ops: Vec<String> = ops.iter().map(|o| { let mut c = o.chars(); c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default() }).collect();
    format!("Appwrite: the app can't {} the {what} \"{name}\": give the {} permission to Any or Users in the Appwrite console.", ops.join("/").to_lowercase(), ops.join(", "))
}

/// Problems the permissions of the used collections and bucket cause for the exported app.
pub fn permission_issues(p: &Project) -> Vec<(u8, String)> {
    let mut v = vec![];
    if !active(p) { return v; }
    let mut needed: std::collections::BTreeMap<String, Vec<&str>> = Default::default();
    let mut bucket_ops: std::collections::BTreeMap<String, Vec<&str>> = Default::default();
    for c in crate::action::export::calls(p) {
        let ops: &[&str] = match c.kind.as_str() {
            "appwrite_create_document" => &["create"],
            "appwrite_read_document" | "appwrite_query_collection" => &["read"],
            "appwrite_update_document" => &["update"],
            "appwrite_delete_document" => &["delete"],
            "appwrite_upload_file" | "upload_save_media" => {
                if c.kind == "upload_save_media" && !(crate::action::export::uploads_to_appwrite(p)) { continue; }
                let b = c.get("bucket").trim();
                let b = if b.is_empty() { bucket(p) } else { b.to_string() };
                bucket_ops.entry(b).or_default().extend(["create", "read"]);
                continue;
            }
            "appwrite_delete_file" => {
                let b = c.get("bucket").trim();
                let b = if b.is_empty() { bucket(p) } else { b.to_string() };
                bucket_ops.entry(b).or_default().push("delete");
                continue;
            }
            "delete_data" if c.get("destination") == "Appwrite Storage" => {
                bucket_ops.entry(bucket(p)).or_default().push("delete");
                continue;
            }
            _ => continue,
        };
        let name = c.get("collection").trim();
        if !name.is_empty() { needed.entry(name.to_string()).or_default().extend(ops); }
    }
    for n in crate::editor::property::inspector_export::nodes(p) {
        if let Some(q) = n.inspector.backend.as_ref().filter(|q| q.kind == crate::editor::property::inspector::QueryKind::Appwrite) {
            if !q.source.trim().is_empty() { needed.entry(q.source.trim().to_string()).or_default().push("read"); }
        }
    }
    for (name, mut ops) in needed {
        ops.sort(); ops.dedup();
        if let Some(col) = schema_collection(p, &name) {
            let denied = denied(&col, &ops);
            if !denied.is_empty() { v.push((1, permission_message("collection", &name, &denied))); }
        }
    }
    let known = buckets(p);
    for (name, mut ops) in bucket_ops {
        ops.sort(); ops.dedup();
        if let Some(b) = known.iter().find(|b| b["$id"] == name.as_str()) {
            let denied = denied(b, &ops);
            if !denied.is_empty() { v.push((1, permission_message("bucket", &name, &denied))); }
        }
    }
    v
}

pub fn issues(p: &Project) -> Vec<(u8, String)> {
    let mut v = vec![];
    if !enabled(p) { return v; }
    let url = endpoint(p);
    if url.is_empty() { v.push((2, ERROR_ENDPOINT.into())); } else if !endpoint_valid(&url) { v.push((2, ERROR_ENDPOINT_URL.into())); }
    if project_id(p).is_empty() { v.push((2, ERROR_PROJECT_ID.into())); }
    let redirect = redirect_url(p);
    if !redirect.is_empty() && !http_url(&redirect) { v.push((1, ERROR_REDIRECT_URL.into())); }
    v.extend(permission_issues(p));
    v
}

pub fn packages(p: &Project) -> Vec<(&'static str, &'static str, &'static str)> {
    if active(p) { vec![(PACKAGE, VERSION, "Appwrite")] } else { vec![] }
}

pub fn main_init(p: &Project) -> Vec<(String, String)> {
    let mut v = vec![];
    if !active(p) { return v; }
    v.push(("import 'backend/appwrite/appwrite.dart' show AppwriteBackend;".to_string(), "await AppwriteBackend.initialize();".to_string()));
    if auth(p) {
        v.push(("import 'auth/appwrite_auth/appwrite_auth.dart' show restoreAppwriteSession;".to_string(), "await restoreAppwriteSession();".to_string()));
    }
    v
}

pub fn export_files(p: &Project) -> Vec<CodeFile> {
    let mut v = vec![];
    if !active(p) { return v; }
    let q = crate::localization::dart_string;
    let mut code = BACKEND
        .replace("__ENDPOINT__", &q(&endpoint(p)))
        .replace("__PROJECT__", &q(&project_id(p)))
        .replace("__DATABASE__", &q(&database_id(p)))
        .replace("__BUCKET__", &q(&bucket(p)))
        .replace("__REDIRECT__", &q(&redirect_url(p)));
    if crate::setting::app_setting::push::appwrite_push_active(p) && crate::setting::project_setup::firebase::export::ready(p) {
        code = code
            .replacen(
                "import 'package:appwrite/appwrite.dart';\n",
                "import 'package:appwrite/appwrite.dart';\nimport 'package:firebase_messaging/firebase_messaging.dart';\n",
                1,
            )
            .replacen(
                "  static Future<void> deleteFileByUrl(String url) async {\n    final m = RegExp(r'/storage/buckets/([^/]+)/files/([^/?]+)').firstMatch(url);\n    if (m == null) return;\n    await storage.deleteFile(bucketId: Uri.decodeComponent(m.group(1)!), fileId: Uri.decodeComponent(m.group(2)!));\n  }\n}\n",
                "  static Future<void> deleteFileByUrl(String url) async {\n    final m = RegExp(r'/storage/buckets/([^/]+)/files/([^/?]+)').firstMatch(url);\n    if (m == null) return;\n    await storage.deleteFile(bucketId: Uri.decodeComponent(m.group(1)!), fileId: Uri.decodeComponent(m.group(2)!));\n  }\n\n  static Future<NotificationSettings> requestPushPermission() => FirebaseMessaging.instance.requestPermission();\n\n  static Future<String?> getFcmToken() async {\n    if (!kIsWeb && defaultTargetPlatform == TargetPlatform.iOS) {\n      await FirebaseMessaging.instance.getAPNSToken();\n    }\n    return FirebaseMessaging.instance.getToken();\n  }\n}\n",
                1,
            );
    }
    for table in crate::action::export::appwrite_tables(p) {
        let class = crate::export::codegen::pascal(&table);
        code.push_str(&format!("\nclass {class}Table extends AppwriteTable {{\n  {class}Table() : super({});\n}}\n", q(&table)));
    }
    v.push(CodeFile { path: BACKEND_FILE.into(), text: code });
    if auth(p) {
        v.push(CodeFile { path: AUTH_FILE.into(), text: auth_dart(p) });
    }
    if oauth(p) {
        v.push(CodeFile { path: WEB_CALLBACK_FILE.into(), text: WEB_CALLBACK.into() });
    }
    v
}

pub fn auth_dart(p: &Project) -> String {
    let mut s = AUTH.to_string();
    if oauth(p) {
        s = s.replacen("import 'package:appwrite/models.dart' as models;\n", "import 'package:appwrite/enums.dart' as enums;\nimport 'package:appwrite/models.dart' as models;\nimport 'package:flutter/foundation.dart' show kIsWeb;\nimport 'package:flutter/services.dart' show PlatformException;\n", 1);
        s.push_str(OAUTH_DART);
    }
    if anonymous(p) {
        s = s.replacen(CREATE_ACCOUNT_DART, CONVERT_ACCOUNT_DART, 1);
        s.push_str(ANONYMOUS_DART);
    }
    s
}

pub fn auth_util(p: &Project) -> String {
    let mut s = AUTH_UTIL.to_string();
    let mut methods = String::new();
    if signs_in_with(p, &["Google"]) { methods.push_str(GOOGLE_UTIL_DART); }
    if signs_in_with(p, &["Apple"]) { methods.push_str(APPLE_UTIL_DART); }
    if anonymous(p) {
        methods.push_str(ANONYMOUS_UTIL_DART);
        s = s.replacen(PASSWORD_DIALOG_DART, PASSWORD_DIALOG_TITLED_DART, 1).replacen(UPDATE_EMAIL_DIALOG_DART, UPDATE_EMAIL_ANONYMOUS_DART, 1);
    }
    s.replacen(CREATE_ACCOUNT_UTIL_DART, &format!("{CREATE_ACCOUNT_UTIL_DART}{methods}"), 1)
}

pub fn platform_file(p: &Project, path: &str, source: String) -> String {
    match path {
        "android/app/build.gradle" => desugared(p, source),
        "android/app/src/main/AndroidManifest.xml" => with_callback_activity(p, source),
        _ => source,
    }
}

fn with_callback_activity(p: &Project, source: String) -> String {
    if !oauth(p) || source.contains(CALLBACK_ACTIVITY) { return source; }
    let Some(at) = source.rfind("    </application>") else { return source };
    let scheme = crate::setting::app_setting::auth::xml(&callback_scheme(p));
    let activity = format!("        <activity android:name=\"{CALLBACK_ACTIVITY}\" android:exported=\"true\" android:taskAffinity=\"\">\n            <intent-filter android:label=\"flutter_web_auth_2\">\n                <action android:name=\"android.intent.action.VIEW\" />\n                <category android:name=\"android.intent.category.DEFAULT\" />\n                <category android:name=\"android.intent.category.BROWSABLE\" />\n                <data android:scheme=\"{scheme}\" />\n            </intent-filter>\n        </activity>\n");
    let mut s = source;
    s.insert_str(at, &activity);
    s
}

fn desugared(p: &Project, source: String) -> String {
    if !active(p) || source.contains("coreLibraryDesugaringEnabled") { return source; }
    let mut s = source.replacen("    compileOptions {\n", "    compileOptions {\n        coreLibraryDesugaringEnabled true\n", 1);
    if !s.contains("coreLibraryDesugaringEnabled") { return source; }
    s.push_str(&format!("dependencies {{ coreLibraryDesugaring '{DESUGAR}' }}\n"));
    s
}

const BACKEND: &str = r#"import 'dart:typed_data';

import 'package:appwrite/appwrite.dart';
import 'package:flutter/foundation.dart';
export 'package:appwrite/appwrite.dart';

class AppwriteBackend {
  static const endpoint = String.fromEnvironment('APPWRITE_ENDPOINT', defaultValue: __ENDPOINT__);
  static const projectId = String.fromEnvironment('APPWRITE_PROJECT_ID', defaultValue: __PROJECT__);
  static const database = String.fromEnvironment('APPWRITE_DATABASE_ID', defaultValue: __DATABASE__);
  static const bucket = String.fromEnvironment('APPWRITE_BUCKET_ID', defaultValue: __BUCKET__);
  static const redirectUrl = __REDIRECT__;
  static Client client = Client();
  static Account get account => Account(client);
  static Databases get databases => Databases(client);
  static Storage get storage => Storage(client);
  static Functions get functions => Functions(client);
  static String get databaseId => database.isNotEmpty ? database : 'main';
  static String get defaultBucket => bucket.isNotEmpty ? bucket : 'media';
  static bool get configured => endpoint.isNotEmpty && projectId.isNotEmpty;
  static String get redirect => redirectUrl.isNotEmpty ? redirectUrl : (kIsWeb ? Uri.base.origin : 'https://localhost');
  static Future<void> initialize() async {
    if (!configured) {
      debugPrint('Set the Appwrite API endpoint and project ID of this app in Settings › Appwrite.');
      return;
    }
    client = Client(endPoint: endpoint).setProject(projectId);
  }

  static String fileUrl(String bucketId, String fileId) =>
      '$endpoint/storage/buckets/${Uri.encodeComponent(bucketId)}/files/${Uri.encodeComponent(fileId)}/view?project=${Uri.encodeComponent(projectId)}';

  static Future<String> uploadBytes(Uint8List bytes, String filename, {String? bucketId}) async {
    final file = await storage.createFile(
      bucketId: (bucketId == null || bucketId.isEmpty) ? defaultBucket : bucketId,
      fileId: ID.unique(),
      file: InputFile.fromBytes(bytes: bytes, filename: filename),
    );
    return fileUrl((bucketId == null || bucketId.isEmpty) ? defaultBucket : bucketId, file.$id);
  }

  static Future<String> uploadFile(String path, {String? bucketId}) async {
    final file = await storage.createFile(
      bucketId: (bucketId == null || bucketId.isEmpty) ? defaultBucket : bucketId,
      fileId: ID.unique(),
      file: InputFile.fromPath(path: path),
    );
    return fileUrl((bucketId == null || bucketId.isEmpty) ? defaultBucket : bucketId, file.$id);
  }

  static Future<String> executeFunction(String functionId, {String body = '', bool xasync = false}) async {
    final exec = await functions.createExecution(functionId: functionId, body: body, xasync: xasync);
    return exec.responseBody;
  }

  static Future<void> deleteFile(String fileId, {String? bucketId}) =>
      fileId.contains('/storage/buckets/')
          ? deleteFileByUrl(fileId)
          : storage.deleteFile(bucketId: (bucketId == null || bucketId.isEmpty) ? defaultBucket : bucketId, fileId: fileId);

  static Future<void> deleteFileByUrl(String url) async {
    final m = RegExp(r'/storage/buckets/([^/]+)/files/([^/?]+)').firstMatch(url);
    if (m == null) return;
    await storage.deleteFile(bucketId: Uri.decodeComponent(m.group(1)!), fileId: Uri.decodeComponent(m.group(2)!));
  }
}

/// Query strings without exposing Appwrite's Query class to generated pages (Firestore has one too).
class AppwriteFilters {
  static dynamic value(dynamic v) => v is DateTime ? v.toUtc().toIso8601String() : v is List ? v.map(value).toList() : v;
  static String equal(String field, dynamic v) => Query.equal(field, value(v));
  static String notEqual(String field, dynamic v) => Query.notEqual(field, value(v));
  static String greaterThan(String field, dynamic v) => Query.greaterThan(field, value(v));
  static String greaterThanEqual(String field, dynamic v) => Query.greaterThanEqual(field, value(v));
  static String lessThan(String field, dynamic v) => Query.lessThan(field, value(v));
  static String lessThanEqual(String field, dynamic v) => Query.lessThanEqual(field, value(v));
  static String contains(String field, dynamic v) => Query.contains(field, value(v));
  static String containsAny(String field, List<dynamic> values) => Query.containsAny(field, value(values) as List);
  static String notContains(String field, dynamic v) => Query.notContains(field, value(v));
  static String search(String field, dynamic v) => Query.search(field, '${v ?? ''}');
  static String startsWith(String field, dynamic v) => Query.startsWith(field, '${v ?? ''}');
  static String endsWith(String field, dynamic v) => Query.endsWith(field, '${v ?? ''}');
  static String isNull(String field) => Query.isNull(field);
  static String isNotNull(String field) => Query.isNotNull(field);
  static String orderAsc(String field) => Query.orderAsc(field);
  static String orderDesc(String field) => Query.orderDesc(field);
}

/// JSON values for Appwrite: dates become ISO 8601 strings, the way datetime attributes keep them.
Map<String, dynamic> appwriteData(Map<String, dynamic> data) =>
    data.map((key, v) => MapEntry(key, AppwriteFilters.value(v)));

abstract class AppwriteTable {
  AppwriteTable(this.collectionId);
  final String collectionId;
  String get databaseId => AppwriteBackend.databaseId;

  Future<Map<String, dynamic>> insert(Map<String, dynamic> data, {String documentId = ''}) async =>
      (await AppwriteBackend.databases.createDocument(
        databaseId: databaseId,
        collectionId: collectionId,
        documentId: documentId.isEmpty ? ID.unique() : documentId,
        data: appwriteData(data),
      )).data;

  Future<Map<String, dynamic>?> read(String documentId) async {
    try {
      return (await AppwriteBackend.databases.getDocument(
        databaseId: databaseId,
        collectionId: collectionId,
        documentId: documentId,
      )).data;
    } on AppwriteException catch (e) {
      if (e.code == 404) return null;
      rethrow;
    }
  }

  Future<Map<String, dynamic>> update(String documentId, Map<String, dynamic> data) async =>
      (await AppwriteBackend.databases.updateDocument(
        databaseId: databaseId,
        collectionId: collectionId,
        documentId: documentId,
        data: appwriteData(data),
      )).data;

  Future<void> delete(String documentId) async {
    await AppwriteBackend.databases.deleteDocument(
      databaseId: databaseId,
      collectionId: collectionId,
      documentId: documentId,
    );
  }

  Future<List<Map<String, dynamic>>> queryRows({List<String> queries = const [], int? limit}) async {
    final all = [...queries];
    if (limit != null && limit > 0) all.add(Query.limit(limit));
    final result = await AppwriteBackend.databases.listDocuments(
      databaseId: databaseId,
      collectionId: collectionId,
      queries: all,
    );
    return result.documents.map((document) => document.data).toList();
  }
}
"#;



pub const AUTH: &str = r#"import 'dart:async';

import 'package:appwrite/models.dart' as models;

import '/backend/appwrite/appwrite.dart';

models.User? _currentAppwriteUser;
final _appwriteUserChanges = StreamController<models.User?>.broadcast();

models.User? get currentAppwriteUser => _currentAppwriteUser;
Stream<models.User?> get appwriteUserChanges => _appwriteUserChanges.stream;

void _setAppwriteUser(models.User? user) {
  _currentAppwriteUser = user;
  _appwriteUserChanges.add(user);
}

Future<models.User?> restoreAppwriteSession() async {
  if (!AppwriteBackend.configured) return null;
  try {
    _setAppwriteUser(await AppwriteBackend.account.get().timeout(const Duration(seconds: 10)));
  } catch (_) {
    _setAppwriteUser(null);
  }
  return _currentAppwriteUser;
}

Future<void> _endSession() async {
  try {
    await AppwriteBackend.account.deleteSession(sessionId: 'current');
  } on AppwriteException catch (e) {
    if (e.code != 401) rethrow;
  }
}

Future<models.User> appwriteSignIn(String email, String password) async {
  try {
    await AppwriteBackend.account.createEmailPasswordSession(email: email.trim(), password: password);
  } on AppwriteException catch (e) {
    if (e.type != 'user_session_already_exists') rethrow;
    await _endSession();
    await AppwriteBackend.account.createEmailPasswordSession(email: email.trim(), password: password);
  }
  final user = await AppwriteBackend.account.get();
  _setAppwriteUser(user);
  return user;
}

Future<models.User> appwriteCreateAccount(String email, String password) async {
  await AppwriteBackend.account.create(userId: ID.unique(), email: email.trim(), password: password);
  return appwriteSignIn(email, password);
}

Future<void> appwriteSignOut() async {
  try {
    await _endSession();
  } finally {
    _setAppwriteUser(null);
  }
}

Future<void> appwriteResetPassword(String email) =>
    AppwriteBackend.account.createRecovery(email: email.trim(), url: AppwriteBackend.redirect);

Future<models.User> appwriteUpdateEmail(String email, String password) async {
  final user = await AppwriteBackend.account.updateEmail(email: email.trim(), password: password);
  _setAppwriteUser(user);
  return user;
}

Future<models.User> appwriteUpdatePassword(String password, String oldPassword) async {
  final user = await AppwriteBackend.account.updatePassword(password: password, oldPassword: oldPassword);
  _setAppwriteUser(user);
  return user;
}

Future<void> appwriteSendEmailVerification() =>
    AppwriteBackend.account.createEmailVerification(url: AppwriteBackend.redirect);

Future<void> appwriteBlockUser() async {
  await AppwriteBackend.account.updateStatus();
  _setAppwriteUser(null);
}

Future<String> appwriteJwt() async {
  if (_currentAppwriteUser == null) return '';
  try {
    return (await AppwriteBackend.account.createJWT()).jwt;
  } on AppwriteException {
    return '';
  }
}
"#;

pub const AUTH_UTIL: &str = r#"import 'package:appwrite/appwrite.dart' show AppwriteException;
import 'package:appwrite/models.dart' as models;
import 'package:flutter/material.dart';

import 'appwrite_auth/appwrite_auth.dart';

final authManager = AppwriteAuthManager();

String get currentUserUid => currentAppwriteUser?.$id ?? '';
String get currentUserEmail => currentAppwriteUser?.email ?? '';
dynamic get currentUserReference => null;
Map<String, dynamic>? get currentUserDocument => null;
String get currentUserDisplayName => currentAppwriteUser?.name ?? '';
String get currentUserPhoto => '';
String get currentUserPhoneNumber => currentAppwriteUser?.phone ?? '';
bool get currentUserEmailVerified => currentAppwriteUser?.emailVerification ?? false;
Future<String> get currentJwtToken => appwriteJwt();

class AppwriteAuthManager {
  void _error(BuildContext context, Object e) {
    final messenger = ScaffoldMessenger.of(context);
    messenger.hideCurrentSnackBar();
    messenger.showSnackBar(SnackBar(content: Text('Error: ${e is AppwriteException ? e.message ?? e.type ?? e.code : e}')));
  }

  Future<models.User?> _signIn(BuildContext context, Future<models.User> Function() signIn) async {
    try {
      return await signIn();
    } catch (e) {
      if (context.mounted) _error(context, e);
      return null;
    }
  }

  Future<models.User?> signInWithEmail(BuildContext context, String email, String password) =>
      _signIn(context, () => appwriteSignIn(email, password));

  Future<models.User?> createAccountWithEmail(BuildContext context, String email, String password) =>
      _signIn(context, () => appwriteCreateAccount(email, password));

  Future signOut() async {
    try {
      await appwriteSignOut();
    } catch (e) {
      debugPrint('Appwrite sign out: $e');
    }
  }

  Future resetPassword({required String email, required BuildContext context}) async {
    try {
      await appwriteResetPassword(email);
    } catch (e) {
      if (context.mounted) _error(context, e);
      return;
    }
    if (!context.mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(const SnackBar(content: Text('Password reset email sent')));
  }

  Future<String?> _currentPassword(BuildContext context) {
    var password = '';
    return showDialog<String>(
      context: context,
      builder: (dialogContext) => AlertDialog(
        title: const Text('Current password'),
        content: TextField(obscureText: true, autofocus: true, onChanged: (value) => password = value),
        actions: [
          TextButton(onPressed: () => Navigator.of(dialogContext).pop(), child: const Text('Cancel')),
          TextButton(onPressed: () => Navigator.of(dialogContext).pop(password), child: const Text('OK')),
        ],
      ),
    );
  }

  Future updateEmail({required String email, required BuildContext context}) async {
    final password = await _currentPassword(context);
    if (password == null || !context.mounted) return;
    try {
      await appwriteUpdateEmail(email, password);
    } catch (e) {
      if (context.mounted) _error(context, e);
    }
  }

  Future sendEmailVerification() async {
    try {
      await appwriteSendEmailVerification();
    } catch (e) {
      debugPrint('Appwrite email verification: $e');
    }
  }

  Future updatePassword({required String newPassword, required BuildContext context}) async {
    final password = await _currentPassword(context);
    if (password == null || !context.mounted) return;
    try {
      await appwriteUpdatePassword(newPassword, password);
    } catch (e) {
      if (context.mounted) _error(context, e);
      return;
    }
    if (!context.mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(const SnackBar(content: Text('Password updated successfully')));
  }

  Future deleteUser(BuildContext context) async {
    try {
      await appwriteBlockUser();
    } catch (e) {
      if (context.mounted) _error(context, e);
    }
  }
}
"#;

const CREATE_ACCOUNT_DART: &str = "Future<models.User> appwriteCreateAccount(String email, String password) async {\n  await AppwriteBackend.account.create(";
const CONVERT_ACCOUNT_DART: &str = "Future<models.User> appwriteCreateAccount(String email, String password) async {\n  if (appwriteUserIsAnonymous) {\n    final user = await AppwriteBackend.account.updateEmail(email: email.trim(), password: password);\n    _setAppwriteUser(user);\n    return user;\n  }\n  await AppwriteBackend.account.create(";

const OAUTH_DART: &str = r#"
Future<models.User> _appwriteSignInWithOAuth(enums.OAuthProvider provider) async {
  if (_currentAppwriteUser?.email.isNotEmpty ?? false) await _endSession();
  try {
    if (kIsWeb) {
      final callback = '${Uri.base.origin}/auth.html';
      final result = await AppwriteBackend.account.createOAuth2Session(provider: provider, success: callback, failure: callback);
      final error = Uri.tryParse('$result')?.queryParameters['error'];
      if (error != null && error.isNotEmpty) throw AppwriteException(error);
    } else {
      await AppwriteBackend.account.createOAuth2Session(provider: provider);
    }
  } on PlatformException catch (e) {
    throw AppwriteException(e.code == 'CANCELED' ? 'Sign in cancelled' : e.message ?? e.code);
  }
  final user = await AppwriteBackend.account.get();
  _setAppwriteUser(user);
  return user;
}

Future<models.User> appwriteSignInWithGoogle() => _appwriteSignInWithOAuth(enums.OAuthProvider.google);

Future<models.User> appwriteSignInWithApple() => _appwriteSignInWithOAuth(enums.OAuthProvider.apple);
"#;

const ANONYMOUS_DART: &str = r#"
bool get appwriteUserIsAnonymous => _currentAppwriteUser != null && _currentAppwriteUser!.email.isEmpty;

Future<models.User> appwriteSignInAnonymously() async {
  final current = _currentAppwriteUser;
  if (current != null && current.email.isEmpty) return current;
  try {
    await AppwriteBackend.account.createAnonymousSession();
  } on AppwriteException catch (e) {
    if (e.type != 'user_session_already_exists') rethrow;
    await _endSession();
    await AppwriteBackend.account.createAnonymousSession();
  }
  final user = await AppwriteBackend.account.get();
  _setAppwriteUser(user);
  return user;
}
"#;

const CREATE_ACCOUNT_UTIL_DART: &str = "  Future<models.User?> createAccountWithEmail(BuildContext context, String email, String password) =>\n      _signIn(context, () => appwriteCreateAccount(email, password));\n";
const GOOGLE_UTIL_DART: &str = "\n  Future<models.User?> signInWithGoogle(BuildContext context) => _signIn(context, appwriteSignInWithGoogle);\n";
const APPLE_UTIL_DART: &str = "\n  Future<models.User?> signInWithApple(BuildContext context) => _signIn(context, appwriteSignInWithApple);\n";
const ANONYMOUS_UTIL_DART: &str = "\n  Future<models.User?> signInAnonymously(BuildContext context) => _signIn(context, appwriteSignInAnonymously);\n";
const PASSWORD_DIALOG_DART: &str = "  Future<String?> _currentPassword(BuildContext context) {\n    var password = '';\n    return showDialog<String>(\n      context: context,\n      builder: (dialogContext) => AlertDialog(\n        title: const Text('Current password'),\n";
const PASSWORD_DIALOG_TITLED_DART: &str = "  Future<String?> _currentPassword(BuildContext context, {String title = 'Current password'}) {\n    var password = '';\n    return showDialog<String>(\n      context: context,\n      builder: (dialogContext) => AlertDialog(\n        title: Text(title),\n";
const UPDATE_EMAIL_DIALOG_DART: &str = "  Future updateEmail({required String email, required BuildContext context}) async {\n    final password = await _currentPassword(context);\n";
const UPDATE_EMAIL_ANONYMOUS_DART: &str = "  Future updateEmail({required String email, required BuildContext context}) async {\n    final password = await _currentPassword(context, title: appwriteUserIsAnonymous ? 'Choose a password' : 'Current password');\n";

pub const WEB_CALLBACK: &str = r#"<!DOCTYPE html>
<title>Authentication complete</title>
<p>Authentication is complete. If this does not happen automatically, please close the window.</p>
<script>
  function postAuthenticationMessage() {
    const message = {
      'flutter-web-auth-2': window.location.href
    };

    if (window.opener) {
      window.opener.postMessage(message, window.location.origin);
      window.close();
    } else if (window.parent && window.parent !== window) {
      window.parent.postMessage(message, window.location.origin);
    } else {
      localStorage.setItem('flutter-web-auth-2', window.location.href);
      window.close();
    }
  }

  postAuthenticationMessage();
</script>
"#;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::model::*;

    fn sample() -> Project {
        let mut p = project_from_template("Blank", "mytesta");
        let mut second = Page::new("SecondPage");
        second.root.children.push(Node::new(Kind::Text));
        p.pages.push(second);
        crate::setting::app_setting::auth::set_enabled(&mut p, true);
        setting::auth::TYPE.set(&mut p, "Appwrite");
        let (home, second) = (p.pages[0].id, p.pages[1].id);
        setting::auth::ENTRY_PAGE.set(&mut p, home.to_string());
        setting::app::LOGGED_IN_PAGE.set(&mut p, second.to_string());
        p
    }

    fn file<'a>(files: &'a [CodeFile], path: &str) -> &'a str {
        files.iter().find(|f| f.path == path).map(|f| f.text.as_str()).unwrap_or_else(|| panic!("no {path}"))
    }

    #[test]
    fn the_database_schema_becomes_appwrite_collections_and_the_export_carries_documents_and_files() {
        let mut p = sample();
        appwrite::ENABLED.set(&mut p, true);
        appwrite::ENDPOINT.set(&mut p, "https://appwrite.example.com/v1");
        appwrite::PROJECT_ID.set(&mut p, "fullapp-test");
        appwrite::DATABASE_ID.set(&mut p, "shop");
        appwrite::BUCKET.set(&mut p, "avatars");
        let schema = serde_json::json!({"total": 1, "collections": [{"$id": "todos", "name": "Todos", "attributes": [
            {"key": "title", "type": "string", "array": false, "required": true},
            {"key": "done", "type": "boolean", "array": false, "required": false},
            {"key": "due", "type": "datetime", "array": false, "required": false},
            {"key": "tags", "type": "string", "array": true, "required": false}
        ]}]});
        assert_eq!(apply_schema(&mut p, &schema).unwrap().count, 1);
        let table = p.data_types.iter().find(|t| t.folder == "Appwrite").expect("the collection is stored as an Appwrite data type");
        assert_eq!((table.name.as_str(), table.fields.len()), ("todos", 4));
        assert_eq!((table.fields[0].name.as_str(), table.fields[0].ty), ("title", VarType::String));
        assert_eq!((table.fields[1].ty, table.fields[3].ty, table.fields[3].is_list), (VarType::Boolean, VarType::String, true));
        let mut c = crate::action::new_call(crate::action::def("appwrite_query_collection").unwrap());
        c.params.insert("collection".into(), "todos".into());
        let mut button = Node::new(Kind::Button);
        button.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::Do(c)] });
        p.pages[0].root.children.push(button);
        let files = crate::export::codegen::all_files(&p);
        let backend = file(&files, BACKEND_FILE);
        for expected in ["static const database = String.fromEnvironment('APPWRITE_DATABASE_ID', defaultValue: 'shop')", "defaultValue: 'avatars'", "static Databases get databases", "class TodosTable extends AppwriteTable", "Future<Map<String, dynamic>> insert", "Future<String> uploadBytes"] {
            assert!(backend.contains(expected), "{expected} missing: {backend}");
        }
        assert!(backend.contains("queryRows({List<String> queries = const [], int? limit})"), "{backend}");
    }

    type Seen = std::sync::Arc<std::sync::Mutex<Vec<String>>>;

    fn server(answers: Vec<(&'static str, String)>) -> (String, Seen) {
        use std::io::{BufRead, BufReader, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}/v1", listener.local_addr().unwrap());
        let seen: Seen = Default::default();
        let log = seen.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { break };
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut first = String::new();
                if reader.read_line(&mut first).is_err() { continue; }
                loop { let mut l = String::new(); reader.read_line(&mut l).unwrap(); if l.trim().is_empty() { break; } }
                let path = first.split_whitespace().nth(1).unwrap_or("").to_string();
                log.lock().unwrap().push(path.clone());
                let route = path.split('?').next().unwrap_or("").to_string();
                let answer = answers.iter().find(|(p, _)| route == *p).map(|a| a.1.clone()).unwrap_or_else(|| "{}".into());
                let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{answer}", answer.len());
            }
        });
        (base, seen)
    }

    fn collection(id: &str, perms: &[&str]) -> serde_json::Value {
        serde_json::json!({"$id": id, "name": id, "documentSecurity": false, "$permissions": perms, "attributes": [{"key": "title", "type": "string"}, {"key": "done", "type": "boolean"}]})
    }

    #[test]
    fn the_connection_reads_every_database_not_only_main() {
        let (base, seen) = server(vec![
            ("/v1/databases", serde_json::json!({"total": 2, "databases": [{"$id": "6750a1b2c3", "name": "Shop"}, {"$id": "crm", "name": "CRM"}]}).to_string()),
            ("/v1/databases/6750a1b2c3/collections", serde_json::json!({"total": 2, "collections": [collection("todos", &["read(\"users\")"]), collection("orders", &["read(\"any\")", "write(\"users\")"])]}).to_string()),
            ("/v1/databases/crm/collections", serde_json::json!({"total": 1, "collections": [collection("leads", &[])]}).to_string()),
            ("/v1/storage/buckets", serde_json::json!({"total": 1, "buckets": [{"$id": "avatars", "name": "Avatars", "$permissions": ["read(\"any\")"], "fileSecurity": false}]}).to_string()),
        ]);
        let found = discover(&base, "demo", "standard_key").unwrap();
        assert_eq!(found.databases.iter().map(|d| (d.id.as_str(), d.collections.len())).collect::<Vec<_>>(), vec![("6750a1b2c3", 2), ("crm", 1)]);
        assert!(seen.lock().unwrap().iter().all(|path| path.contains("queries%5B%5D=") || path.contains("queries[]=")), "every list asks for its pages");
        let mut p = sample();
        appwrite::ENABLED.set(&mut p, true);
        appwrite::ENDPOINT.set(&mut p, base.clone());
        appwrite::PROJECT_ID.set(&mut p, "demo");
        assert_eq!(apply_discovery(&mut p, &found).unwrap(), None, "two databases: the user chooses");
        assert_eq!(databases(&p), vec![("6750a1b2c3".to_string(), "Shop".to_string()), ("crm".to_string(), "CRM".to_string())]);
        assert_eq!(appwrite::BUCKET.raw(&p).map(String::as_str), Some("avatars"), "the only bucket is chosen");
        let applied = choose_database(&mut p, &found, "6750a1b2c3").unwrap();
        assert_eq!((applied.count, database_id(&p).as_str()), (2, "6750a1b2c3"));
        assert_eq!(collections(&p).map(|t| t.name.as_str()).collect::<Vec<_>>(), vec!["todos", "orders"]);
        assert_eq!(apply_discovery(&mut p, &found).unwrap().map(|a| a.count), Some(2), "the chosen database is kept");
        assert_eq!(denied(&schema_collection(&p, "todos").unwrap(), &["read", "create"]), vec!["create".to_string()]);
        assert!(denied(&schema_collection(&p, "orders").unwrap(), &["read", "create", "update", "delete"]).is_empty());
        let only = Discovery { databases: vec![found.databases[1].clone()], buckets: vec![] };
        let mut q = sample();
        assert_eq!(apply_discovery(&mut q, &only).unwrap().map(|a| a.count), Some(1), "a single database is chosen on its own");
        assert_eq!(database_id(&q), "crm");
    }

    #[test]
    fn an_empty_database_or_project_says_so_and_deleted_collections_go_away() {
        let mut p = sample();
        let err = apply_schema(&mut p, &serde_json::json!({"database": "shop", "collections": []})).unwrap_err();
        assert!(err.contains("\"shop\" has no collection"), "{err}");
        assert_eq!(apply_discovery(&mut p, &Discovery::default()).unwrap_err(), ERROR_NO_DATABASE);
        p.data_types.push(DataType { name: "orders".into(), fields: vec![], folder: String::new() });
        let both = serde_json::json!({"collections": [collection("todos", &[]), collection("notes", &[]), collection("orders", &[])]});
        let applied = apply_schema(&mut p, &both).unwrap();
        assert_eq!((applied.count, applied.skipped.clone()), (2, vec!["orders".to_string()]), "a data type outside Appwrite keeps its name and the collection is reported");
        let applied = apply_schema(&mut p, &serde_json::json!({"collections": [collection("todos", &[])]})).unwrap();
        assert_eq!(applied.removed, vec!["notes".to_string()]);
        assert_eq!(collections(&p).map(|t| t.name.as_str()).collect::<Vec<_>>(), vec!["todos"]);
        assert!(p.data_types.iter().any(|t| t.name == "orders" && t.folder.is_empty()));
    }

    #[test]
    fn every_filter_operator_is_read_and_a_bad_line_is_a_problem() {
        use crate::action::export::{parse_appwrite_filter as parse, APPWRITE_OPERATORS};
        for (op, method) in APPWRITE_OPERATORS {
            let line = if op.starts_with("is ") { format!("title {op}") } else { format!("title {op} Milk") };
            let f = parse(&line).unwrap_or_else(|| panic!("{line}"));
            assert_eq!((f.field.as_str(), f.op, f.method()), ("title", op, method), "{line}");
        }
        assert_eq!(parse("done=true").map(|f| (f.op, f.value)), Some(("=", "true".to_string())));
        assert_eq!(parse("done == true").map(|f| f.op), Some("="));
        assert_eq!(parse("title STARTS WITH \"Mi lk\"").map(|f| (f.op, f.value)), Some(("starts with", "Mi lk".to_string())));
        assert_eq!(parse("title startswith Mi"), None);
        assert_eq!(parse("title"), None);
        assert_eq!(parse("due is null now"), None);
        let mut p = sample();
        appwrite::ENABLED.set(&mut p, true);
        appwrite::ENDPOINT.set(&mut p, "https://appwrite.example.com/v1");
        appwrite::PROJECT_ID.set(&mut p, "demo");
        apply_schema(&mut p, &serde_json::json!({"collections": [collection("todos", &[])]})).unwrap();
        let mut c = crate::action::new_call(crate::action::def("appwrite_query_collection").unwrap());
        c.params.insert("collection".into(), "todos".into());
        c.params.insert("filter".into(), "title = Milk\nnonsense\nmissing > 2".into());
        let problems = crate::action::export::problems(&c, &p);
        assert!(problems.iter().any(|m| m.starts_with("Line 2 of the filter")), "{problems:?}");
        assert!(problems.iter().any(|m| m.contains("\"missing\", which isn't a field of todos")), "{problems:?}");
        c.params.insert("collection".into(), "ghosts".into());
        assert!(crate::action::export::problems(&c, &p).iter().any(|m| m.contains("\"ghosts\" isn't in the imported Appwrite schema")));
    }

    #[test]
    fn a_bound_document_id_is_read_at_run_time() {
        let mut p = sample();
        appwrite::ENABLED.set(&mut p, true);
        appwrite::ENDPOINT.set(&mut p, "https://appwrite.example.com/v1");
        appwrite::PROJECT_ID.set(&mut p, "demo");
        apply_schema(&mut p, &serde_json::json!({"collections": [collection("todos", &[])]})).unwrap();
        p.app_state.push(Variable::new("currentTodo", VarType::String, ""));
        let mut b = crate::core::bindings::Binding::new(crate::core::bindings::Source::AppState, "currentTodo");
        b.ty = Some(VarType::String);
        let bound = crate::core::bindings::bound_value(&b);
        let g = crate::export::codegen::Gen::new(&p);
        for (kind, key) in [("appwrite_read_document", "document"), ("appwrite_delete_document", "document"), ("appwrite_create_document", "document_id")] {
            let mut c = crate::action::new_call(crate::action::def(kind).unwrap());
            c.params.insert("collection".into(), "todos".into());
            c.params.insert(key.into(), bound.clone());
            c.params.insert("fields".into(), "title: x".into());
            let code = crate::action::dart_lines(&c, &g).join("\n");
            assert!(code.contains("currentTodo") && !code.contains("{{var:"), "{kind}: {code}");
        }
    }

    #[test]
    fn the_permissions_of_the_used_collections_are_problems() {
        let mut p = sample();
        appwrite::ENABLED.set(&mut p, true);
        appwrite::ENDPOINT.set(&mut p, "https://appwrite.example.com/v1");
        appwrite::PROJECT_ID.set(&mut p, "demo");
        apply_schema(&mut p, &serde_json::json!({"collections": [collection("todos", &[])]})).unwrap();
        let mut c = crate::action::new_call(crate::action::def("appwrite_query_collection").unwrap());
        c.params.insert("collection".into(), "todos".into());
        p.pages[0].on_load.push(Action::Do(c));
        let found = issues(&p);
        assert!(found.iter().any(|(level, m)| *level == 1 && m.contains("can't read the collection \"todos\"") && m.contains("Read permission")), "{found:?}");
        apply_schema(&mut p, &serde_json::json!({"collections": [collection("todos", &["read(\"any\")"])]})).unwrap();
        assert!(permission_issues(&p).is_empty());
    }

    #[test]
    fn reading_the_schema_names_what_is_missing_first() {
        assert_eq!(fetch_schema("appwrite.example.com", "demo", "key", "main").unwrap_err(), ERROR_ENDPOINT_URL);
        assert_eq!(fetch_schema("https://appwrite.example.com/v1", "", "key", "main").unwrap_err(), ERROR_PROJECT_ID);
        assert!(fetch_schema("https://appwrite.example.com/v1", "demo", "", "main").unwrap_err().contains("API key"));
    }

    #[test]
    fn the_setup_problems_name_what_is_missing() {
        let mut p = sample();
        assert!(issues(&p).is_empty());
        assert!(crate::setting::app_setting::auth::issues(&p).contains(&(2, crate::setting::app_setting::auth::ERROR_APPWRITE.to_string())));
        appwrite::ENABLED.set(&mut p, true);
        assert_eq!(issues(&p), vec![(2, ERROR_ENDPOINT.to_string()), (2, ERROR_PROJECT_ID.to_string())]);
        appwrite::ENDPOINT.set(&mut p, "appwrite.example.com");
        assert!(issues(&p).contains(&(2, ERROR_ENDPOINT_URL.to_string())));
        appwrite::ENDPOINT.set(&mut p, "https://appwrite.example.com/v1/");
        appwrite::PROJECT_ID.set(&mut p, "fullapp-test");
        assert!(issues(&p).is_empty());
        assert!(!crate::setting::app_setting::auth::issues(&p).iter().any(|i| i.0 == 2));
        appwrite::REDIRECT_URL.set(&mut p, "not a url");
        assert_eq!(issues(&p), vec![(1, ERROR_REDIRECT_URL.to_string())]);
        assert_eq!(endpoint(&p), "https://appwrite.example.com/v1");
    }

    #[test]
    fn the_export_creates_the_client_in_main_and_keeps_the_session_in_the_sdk() {
        let mut p = sample();
        appwrite::ENABLED.set(&mut p, true);
        appwrite::ENDPOINT.set(&mut p, "https://appwrite.example.com/v1");
        appwrite::PROJECT_ID.set(&mut p, "fullapp-test");
        let files = crate::export::codegen::all_files(&p);
        let main = file(&files, "lib/main.dart");
        let init = main.find("await AppwriteBackend.initialize();").expect(main);
        let restore = main.find("await restoreAppwriteSession();").expect(main);
        assert!(init < restore && restore < main.find("await AppLanguage.initialize();").unwrap(), "{main}");
        assert!(main.contains("initialRoute: variableServices.loggedIn ? SecondPage.routeName : HomePage.routeName,"), "{main}");
        let backend = file(&files, BACKEND_FILE);
        assert!(backend.contains("defaultValue: 'https://appwrite.example.com/v1'") && backend.contains("defaultValue: 'fullapp-test'"), "{backend}");
        assert!(!backend.to_lowercase().contains("apikey") && !backend.contains("setKey"), "{backend}");
        assert!(file(&files, AUTH_FILE).contains("createEmailPasswordSession"));
        assert!(file(&files, "lib/auth/auth_util.dart").contains("final authManager = AppwriteAuthManager();"));
        let sources = files.iter().find(|f| f.path.ends_with("variable_sources.dart")).unwrap();
        assert!(sources.text.contains("bool get loggedIn => currentAppwriteUser != null;") && sources.text.contains("appwriteUserChanges.listen("), "{}", sources.text);
        let pubspec = file(&files, "pubspec.yaml");
        assert!(pubspec.contains(&format!("appwrite: {VERSION}")) || pubspec.contains(&format!("appwrite: ^{VERSION}")) || pubspec.contains(&format!("appwrite: \"{VERSION}\"")), "{pubspec}");
        let platform = crate::editor::code::file_editor::export_files(&p);
        let gradle = file(&platform, "android/app/build.gradle");
        assert!(gradle.contains("coreLibraryDesugaringEnabled true") && gradle.contains(DESUGAR), "{gradle}");
        assert!(!file(&crate::editor::code::file_editor::export_files(&sample()), "android/app/build.gradle").contains("coreLibraryDesugaring"));
    }

    #[test]
    fn appwrite_without_its_auth_only_connects_the_client() {
        let mut p = project_from_template("Blank", "mytesta");
        appwrite::ENABLED.set(&mut p, true);
        appwrite::ENDPOINT.set(&mut p, "https://appwrite.example.com/v1");
        appwrite::PROJECT_ID.set(&mut p, "fullapp-test");
        let files = crate::export::codegen::all_files(&p);
        assert!(files.iter().any(|f| f.path == BACKEND_FILE) && !files.iter().any(|f| f.path == AUTH_FILE));
        let main = file(&files, "lib/main.dart");
        assert!(main.contains("await AppwriteBackend.initialize();") && !main.contains("restoreAppwriteSession"), "{main}");
    }

    fn signing_in_with(providers: &[&str]) -> Project {
        let mut p = sample();
        appwrite::ENABLED.set(&mut p, true);
        appwrite::ENDPOINT.set(&mut p, "https://appwrite.example.com/v1");
        appwrite::PROJECT_ID.set(&mut p, "fullapp-test");
        for provider in providers {
            let mut c = crate::action::new_call(crate::action::def("login").unwrap());
            c.params.insert("provider".into(), (*provider).into());
            let mut button = Node::new(Kind::Button);
            button.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::Do(c)] });
            p.pages[0].root.children.push(button);
        }
        p
    }

    #[test]
    fn google_and_apple_sign_in_open_an_oauth2_session_and_add_the_callbacks() {
        let p = signing_in_with(&["Google", "Apple"]);
        assert!(oauth(&p) && !anonymous(&p));
        let files = crate::export::codegen::all_files(&p);
        let auth = file(&files, AUTH_FILE);
        for want in ["import 'package:appwrite/enums.dart' as enums;", "createOAuth2Session(provider: provider, success: callback, failure: callback)", "createOAuth2Session(provider: provider);", "enums.OAuthProvider.google", "enums.OAuthProvider.apple", "'${Uri.base.origin}/auth.html'"] {
            assert!(auth.contains(want), "{want}: {auth}");
        }
        assert!(!auth.contains("createAnonymousSession"), "{auth}");
        let util = file(&files, "lib/auth/auth_util.dart");
        assert!(util.contains("signInWithGoogle(BuildContext context) => _signIn(context, appwriteSignInWithGoogle);") && util.contains("signInWithApple(BuildContext context)") && !util.contains("signInAnonymously"), "{util}");
        let page = files.iter().find(|f| f.text.contains("await authManager.signInWithGoogle(context);")).expect("the Google button signs in");
        assert!(page.text.contains("await authManager.signInWithApple(context);"), "{}", page.text);
        assert_eq!(file(&files, WEB_CALLBACK_FILE), WEB_CALLBACK);
        assert!(WEB_CALLBACK.contains("'flutter-web-auth-2': window.location.href") && WEB_CALLBACK.contains("window.opener.postMessage(message, window.location.origin);"));
        let platform = crate::editor::code::file_editor::export_files(&p);
        let manifest = file(&platform, "android/app/src/main/AndroidManifest.xml");
        let activity = manifest.find(CALLBACK_ACTIVITY).expect(manifest);
        assert!(activity < manifest.rfind("</application>").unwrap(), "{manifest}");
        for want in ["android:exported=\"true\"", "android:taskAffinity=\"\"", "<data android:scheme=\"appwrite-callback-fullapp-test\" />", "android.intent.category.BROWSABLE"] {
            assert!(manifest[activity..].contains(want), "{want}: {manifest}");
        }
        assert_eq!(crate::editor::code::file_editor::xml_errors("android/app/src/main/AndroidManifest.xml", manifest), Vec::<String>::new());
        let podfile = file(&platform, "ios/Podfile");
        let ios: f32 = podfile.lines().find_map(|l| l.strip_prefix("platform :ios, '")).and_then(|v| v.trim_end_matches('\'').parse().ok()).expect(podfile);
        assert!(ios >= 13.0, "flutter_web_auth_2 uses ASWebAuthenticationSession: iOS 13 or later ({podfile})");
        let all: String = files.iter().chain(platform.iter()).map(|f| f.text.as_str()).collect();
        assert!(!all.contains("client_secret") && !all.contains("clientSecret") && !all.contains(".p8"));
    }

    #[test]
    fn anonymous_sign_in_creates_an_anonymous_session_and_create_account_converts_it() {
        let p = signing_in_with(&["Anonymous"]);
        assert!(anonymous(&p) && !oauth(&p));
        let files = crate::export::codegen::all_files(&p);
        let auth = file(&files, AUTH_FILE);
        assert!(auth.contains("await AppwriteBackend.account.createAnonymousSession();") && auth.contains("bool get appwriteUserIsAnonymous"), "{auth}");
        let create = auth.find("Future<models.User> appwriteCreateAccount").unwrap();
        assert!(auth[create..].starts_with(CONVERT_ACCOUNT_DART), "{auth}");
        assert!(!auth.contains("createOAuth2Session") && !auth.contains("package:appwrite/enums.dart"), "{auth}");
        let util = file(&files, "lib/auth/auth_util.dart");
        assert!(util.contains("signInAnonymously(BuildContext context) => _signIn(context, appwriteSignInAnonymously);"), "{util}");
        assert!(util.contains("_currentPassword(context, title: appwriteUserIsAnonymous ? 'Choose a password' : 'Current password')") && util.contains("title: Text(title),"), "{util}");
        assert!(!files.iter().any(|f| f.path == WEB_CALLBACK_FILE));
        assert!(!file(&crate::editor::code::file_editor::export_files(&p), "android/app/src/main/AndroidManifest.xml").contains(CALLBACK_ACTIVITY));
        let sources = files.iter().find(|f| f.path.ends_with("variable_sources.dart")).unwrap();
        assert!(sources.text.contains("bool get loggedIn => currentAppwriteUser != null;"));
    }

    #[test]
    fn the_redirect_uri_is_the_appwrite_callback_of_each_provider() {
        let mut p = signing_in_with(&[]);
        assert_eq!(oauth_redirect(&p, "google").as_deref(), Some("https://appwrite.example.com/v1/account/sessions/oauth2/callback/google/fullapp-test"));
        assert_eq!(oauth_redirect(&p, "apple").as_deref(), Some("https://appwrite.example.com/v1/account/sessions/oauth2/callback/apple/fullapp-test"));
        assert_eq!(callback_scheme(&p), "appwrite-callback-fullapp-test");
        appwrite::PROJECT_ID.set(&mut p, "");
        assert_eq!(oauth_redirect(&p, "google"), None);
        assert!(supports("login", "Google") && supports("login", "") && supports("logout", "") && !supports("login", "GitHub") && !supports("login", "JWT Token") && !supports("phone_sign_in", ""));
    }
}

#[cfg(any(test, feature = "test-support"))]
pub const TEST_ENDPOINT: &str = "https://appwrite.example.com/v1";
#[cfg(any(test, feature = "test-support"))]
pub const TEST_PROJECT_ID: &str = "fullapp-test-project";
#[cfg(any(test, feature = "test-support"))]
pub const TEST_PROJECT_FILE: &str = "golden/project/appwrite_auth.json";
#[cfg(any(test, feature = "test-support"))]
pub const TEST_OAUTH_PROJECT_FILE: &str = "golden/project/appwrite_oauth.json";
#[cfg(any(test, feature = "test-support"))]
pub const TEST_PACKAGE: &str = "com.mycompany.appwriteauth";

#[cfg(any(test, feature = "test-support"))]
pub fn test_project() -> Project { build_test_project("appwrite_auth", false) }

#[cfg(any(test, feature = "test-support"))]
pub fn test_oauth_project() -> Project { build_test_project("appwrite_oauth", true) }

#[cfg(any(test, feature = "test-support"))]
fn build_test_project(name: &str, oauth: bool) -> Project {
    use crate::core::bindings::{Binding, Source};
    use crate::core::model::*;
    let call = |kind: &str, params: &[(&str, String)]| {
        let mut c = crate::action::new_call(crate::action::def(kind).unwrap());
        for (k, v) in params { c.params.insert((*k).into(), v.clone()); }
        Action::Do(c)
    };
    let with_id = |kind: Kind, id: u64| { let mut n = Node::new(kind); n.id = id; n };
    let field = |id: u64, label: &str, password: bool| {
        let mut n = with_id(Kind::TextField, id);
        *n.props.label_mut() = label.into();
        *n.props.obscure_mut() = password;
        n
    };
    let button = |id: u64, label: &str, actions: Vec<Action>| {
        let mut b = with_id(Kind::Button, id);
        *b.props.text_mut() = label.into();
        b.flows.push(ActionFlow { trigger: Trigger::OnTap, actions });
        b
    };
    let title = |id: u64, text: &str| { let mut n = with_id(Kind::Text, id); *n.props.text_mut() = text.into(); n };
    let user = |id: u64, name: &str| {
        let mut n = with_id(Kind::Text, id);
        let mut b = Binding::new(Source::Global, name);
        b.ty = Some(VarType::String);
        n.props.bindings.insert("text".into(), b);
        n
    };
    let mut p = project_from_template("Blank", name);
    let home = p.pages[0].id;
    let mut login = Page::new("LoginPage");
    login.id = 9600;
    let mut sign_up = Page::new("SignUpPage");
    sign_up.id = 9610;
    let w = |id: u64| format!("{{{{{}{id}}}}}", crate::editor::data::variable_sources::WIDGET_REF);
    login.root.children = vec![
        title(9605, "Sign in"),
        field(9601, "Email", false),
        field(9602, "Password", true),
        button(9603, "Log In", vec![call("login", &[("email", w(9601)), ("password", w(9602)), ("then", home.to_string())])]),
        button(9604, "Create an account", vec![Action::NavigateTo { page: sign_up.id }]),
        button(9606, "Forgot password?", vec![call("reset_password", &[("email", w(9601))])]),
    ];
    if oauth {
        for (id, label, provider) in [(9607, "Continue with Google", "Google"), (9608, "Continue with Apple", "Apple"), (9609, "Continue as a guest", "Anonymous")] {
            login.root.children.push(button(id, label, vec![call("login", &[("provider", provider.to_string()), ("then", home.to_string())])]));
        }
    }
    sign_up.root.children = vec![
        title(9615, "Create your account"),
        field(9611, "Email", false),
        field(9612, "Password", true),
        field(9613, "Confirm password", true),
        button(9614, "Create Account", vec![call("create_account", &[("email", w(9611)), ("password", w(9612)), ("confirm", w(9613)), ("then", home.to_string())])]),
        button(9616, "Back to sign in", vec![Action::NavigateTo { page: login.id }]),
    ];
    p.pages[0].root.children = vec![
        title(9620, "Signed in"),
        user(9621, "Authenticated User / Email"),
        user(9622, "Authenticated User / User ID"),
        button(9623, "Log Out", vec![call("logout", &[("then", login.id.to_string())])]),
    ];
    if oauth {
        p.pages[0].root.children.push(button(9624, "Save my account", vec![Action::NavigateTo { page: sign_up.id }]));
        crate::core::project_setting::app::PACKAGE_ID.set(&mut p, TEST_PACKAGE);
    }
    let entry = login.id;
    p.pages.push(login);
    p.pages.push(sign_up);
    appwrite::ENABLED.set(&mut p, true);
    appwrite::ENDPOINT.set(&mut p, TEST_ENDPOINT);
    appwrite::PROJECT_ID.set(&mut p, TEST_PROJECT_ID);
    crate::setting::app_setting::auth::set_enabled(&mut p, true);
    setting::auth::TYPE.set(&mut p, "Appwrite");
    setting::auth::ENTRY_PAGE.set(&mut p, entry.to_string());
    p.initial_page = entry;
    setting::app::LOGGED_IN_PAGE.set(&mut p, home.to_string());
    p
}

#[cfg(any(test, feature = "test-support"))]
pub const TEST_ACTIONS_FILE: &str = "golden/project/appwrite_actions.json";

/// Every Appwrite action and the Appwrite Query of a list on one page, with fake values: create, read, update and delete
/// a document (IDs typed and bound), query with every filter operator, upload a file, Upload/Save Media, and the
/// email sign in of `test_project`.
#[cfg(any(test, feature = "test-support"))]
pub fn test_actions_project() -> Project {
    use crate::core::bindings::{bound_value, Binding, Input, Source};
    use crate::core::model::*;
    let mut p = build_test_project("appwrite_actions", false);
    appwrite::DATABASE_ID.set(&mut p, "shop");
    appwrite::BUCKET.set(&mut p, "media");
    let users = |ops: &[&str]| serde_json::Value::Array(ops.iter().map(|o| serde_json::Value::String(format!("{o}(\"users\")"))).collect());
    let schema = serde_json::json!({"database": "shop", "collections": [{"$id": "todos", "name": "Todos", "documentSecurity": false,
        "$permissions": users(&["read", "create", "update", "delete"]), "attributes": [
        {"key": "title", "type": "string"}, {"key": "done", "type": "boolean"}, {"key": "priority", "type": "integer"},
        {"key": "score", "type": "double"}, {"key": "due", "type": "datetime"}, {"key": "tags", "type": "string", "array": true}]}]});
    apply_schema(&mut p, &schema).unwrap();
    appwrite::DATABASES_JSON.set(&mut p, serde_json::json!([{"$id": "shop", "name": "Shop"}]).to_string());
    appwrite::BUCKETS_JSON.set(&mut p, serde_json::json!([{"$id": "media", "name": "Media", "$permissions": ["create(\"users\")", "read(\"any\")"], "fileSecurity": false}]).to_string());
    let call = |kind: &str, params: &[(&str, &str)], out: &str| {
        let mut c = crate::action::new_call(crate::action::def(kind).unwrap());
        for (k, v) in params { c.params.insert((*k).into(), (*v).into()); }
        if !out.is_empty() { c.output = out.into(); }
        Action::Do(c)
    };
    let button = |id: u64, label: &str, actions: Vec<Action>| {
        let mut b = Node::new(Kind::Button);
        b.id = id;
        *b.props.text_mut() = label.into();
        b.flows.push(ActionFlow { trigger: Trigger::OnTap, actions });
        b
    };
    let mut page = Page::new("TodosPage");
    page.id = 9700;
    page.state.push(Variable::new("todoId", VarType::String, ""));
    let mut todo = Binding::new(Source::PageState, "todoId");
    todo.ty = Some(VarType::String);
    todo.page = Some(page.id);
    let todo = bound_value(&todo);
    let mut title = Node::new(Kind::TextField);
    title.id = 9701;
    *title.props.label_mut() = "Title".into();
    let typed = format!("{{{{{}9701}}}}", crate::editor::data::variable_sources::WIDGET_REF);
    let create_fields = format!("title: {typed}\ndone: false\npriority: 2\nscore: 1.5");
    let update_fields = format!("done: true\ntitle: {typed}");
    let filters = "title = Milk\ndone != true\npriority > 1\npriority >= 2\npriority < 9\npriority <= 8\ntitle contains il\ntags not contains x\ntitle starts with Mi\ntitle ends with lk\ntitle search milk\ndue is null\nscore is not null";
    let mut list = Node::new(Kind::ListView);
    list.id = 9710;
    list.inspector.backend = Some(crate::core::model::inspector::BackendQuery {
        kind: crate::core::model::inspector::QueryKind::Appwrite, source: "todos".into(), limit: 20,
        filters: vec![crate::core::model::inspector::QueryFilter { field: "done".into(), relation: "Equal To".into(), value: Input::literal(VarType::Boolean, "false"), ..Default::default() }],
        orders: vec![crate::core::model::inspector::QueryOrder { field: "priority".into(), descending: true }],
        ..Default::default()
    });
    page.root.children = vec![
        title,
        button(9702, "Create", vec![call("appwrite_create_document", &[("collection", "todos"), ("fields", &create_fields)], "createdTodo")]),
        button(9703, "Create with ID", vec![call("appwrite_create_document", &[("collection", "todos"), ("document_id", &todo), ("fields", "title: Named")], "")]),
        button(9704, "Read", vec![call("appwrite_read_document", &[("collection", "todos"), ("document", &todo)], "readTodo")]),
        button(9705, "Update", vec![call("appwrite_update_document", &[("collection", "todos"), ("document", &todo), ("fields", &update_fields)], "")]),
        button(9706, "Delete", vec![call("appwrite_delete_document", &[("collection", "todos"), ("document", "todo-1")], "")]),
        button(9707, "Query", vec![call("appwrite_query_collection", &[("collection", "todos"), ("filter", filters), ("limit", "10")], "todos")]),
        button(9708, "First", vec![call("appwrite_query_collection", &[("collection", "todos"), ("filter", "done=false"), ("single", "true")], "firstTodo")]),
        button(9709, "Upload", vec![call("appwrite_upload_file", &[("path", "/tmp/avatar.png")], "fileUrl")]),
        button(9711, "Upload media", vec![call("upload_save_media", &[], "mediaUrl")]),
        list,
    ];
    p.pages.push(page);
    crate::core::project_setting::app::PACKAGE_ID.set(&mut p, TEST_PACKAGE);
    p
}

#[cfg(test)]
mod project_tests {
    use super::*;

    fn read(file: &str) -> Project {
        let text = std::fs::read_to_string(crate::repo::root().join(file)).expect(file);
        crate::core::model::project_from_json(&text).unwrap()
    }
    fn golden() -> Project { read(TEST_PROJECT_FILE) }

    #[test]
    #[ignore = "writes golden/project/appwrite_auth.json and appwrite_oauth.json from test_project() and test_oauth_project()"]
    fn write_the_test_project() {
        std::fs::write(crate::repo::root().join(TEST_PROJECT_FILE), crate::core::model::project_to_json(&test_project())).unwrap();
        std::fs::write(crate::repo::root().join(TEST_OAUTH_PROJECT_FILE), crate::core::model::project_to_json(&test_oauth_project())).unwrap();
    }

    #[test]
    fn the_oauth_test_project_signs_in_with_google_apple_and_anonymously() {
        let p = read(TEST_OAUTH_PROJECT_FILE);
        assert!(oauth(&p) && anonymous(&p) && crate::setting::app_setting::auth::issues(&p).is_empty() && issues(&p).is_empty());
        let calls = crate::action::export::calls(&p);
        assert!(calls.iter().all(|c| crate::action::export::problems(c, &p).is_empty()), "{calls:?}");
        let files = crate::export::codegen::all_files(&p);
        let all: String = files.iter().map(|f| f.text.as_str()).collect();
        for want in ["await authManager.signInWithGoogle(context);", "await authManager.signInWithApple(context);", "await authManager.signInAnonymously(context);", "authManager.signInWithEmail(context,"] {
            assert!(all.contains(want), "{want}");
        }
        assert!(files.iter().any(|f| f.path == WEB_CALLBACK_FILE));
        let manifest = file_text(&crate::editor::code::file_editor::export_files(&p), "android/app/src/main/AndroidManifest.xml");
        assert!(manifest.contains(&format!("<data android:scheme=\"appwrite-callback-{TEST_PROJECT_ID}\" />")), "{manifest}");
        assert_eq!(crate::setting::general::app_details::android_package(&p), TEST_PACKAGE);
        assert_eq!(crate::setting::general::app_details::android_package(&golden()), TEST_PACKAGE);
    }

    fn file_text(files: &[CodeFile], path: &str) -> String {
        files.iter().find(|f| f.path == path).map(|f| f.text.clone()).unwrap_or_else(|| panic!("no {path}"))
    }

    #[test]
    fn the_test_project_uses_appwrite_with_fake_values_and_exports() {
        let p = golden();
        assert!(auth(&p) && configured(&p));
        assert_eq!((endpoint(&p).as_str(), project_id(&p).as_str()), (TEST_ENDPOINT, TEST_PROJECT_ID));
        assert!(crate::setting::app_setting::auth::issues(&p).is_empty() && issues(&p).is_empty());
        let files = crate::export::codegen::all_files(&p);
        let all: String = files.iter().map(|f| f.text.as_str()).collect();
        for want in ["authManager.signInWithEmail(context,", "authManager.createAccountWithEmail(context,", "authManager.signOut()", "authManager.resetPassword(", "currentUserEmail", "currentUserUid"] {
            assert!(all.contains(want), "{want}");
        }
        let main = files.iter().find(|f| f.path == "lib/main.dart").unwrap();
        assert!(main.text.contains("initialRoute: variableServices.loggedIn ? HomePage.routeName : LoginPage.routeName,"), "{}", main.text);
    }

    #[test]
    fn appwrite_actions_refuse_github_jwt_and_phone() {
        let mut p = golden();
        let unsupported = crate::action::export::APPWRITE_UNSUPPORTED.to_string();
        let login = |provider: &str| {
            let mut c = crate::action::new_call(crate::action::def("login").unwrap());
            c.params.insert("provider".into(), provider.into());
            c
        };
        for provider in ["GitHub", "JWT Token"] {
            assert!(crate::action::export::problems(&login(provider), &p).contains(&unsupported), "{provider}");
        }
        for provider in ["Google", "Apple", "Anonymous"] {
            assert!(!crate::action::export::problems(&login(provider), &p).contains(&unsupported), "{provider}");
        }
        for kind in ["phone_sign_in", "verify_sms_code"] {
            let c = crate::action::new_call(crate::action::def(kind).unwrap());
            assert!(crate::action::export::problems(&c, &p).contains(&unsupported), "{kind}");
        }
        let delete = crate::action::new_call(crate::action::def("delete_user").unwrap());
        p.pages[0].on_load.push(crate::core::model::Action::Do(delete.clone()));
        p.pages[0].on_load.push(crate::core::model::Action::Do(login("GitHub")));
        p.pages[0].on_load.push(crate::core::model::Action::Do(login("JWT Token")));
        assert!(crate::action::export::problems(&delete, &p).is_empty());
        assert!(!oauth(&p) && !anonymous(&p));
        let all: String = crate::export::codegen::all_files(&p).iter().map(|f| f.text.clone()).collect();
        assert!(all.contains("await authManager.deleteUser(context);") && !all.contains("signInWithGithub") && !all.contains("signInWithJwtToken"));
    }

    #[test]
    #[ignore = "writes golden/project/appwrite_actions.json from test_actions_project()"]
    fn write_the_actions_test_project() {
        std::fs::write(crate::repo::root().join(TEST_ACTIONS_FILE), crate::core::model::project_to_json(&test_actions_project())).unwrap();
    }

    #[test]
    fn the_actions_test_project_exports_every_appwrite_action_without_a_problem() {
        let p = read(TEST_ACTIONS_FILE);
        assert!(active(&p) && issues(&p).is_empty(), "{:?}", issues(&p));
        let calls = crate::action::export::calls(&p);
        for c in &calls { assert!(crate::action::export::problems(c, &p).is_empty(), "{}: {:?}", c.kind, crate::action::export::problems(c, &p)); }
        for kind in ["appwrite_create_document", "appwrite_read_document", "appwrite_update_document", "appwrite_delete_document", "appwrite_query_collection", "appwrite_upload_file", "upload_save_media"] {
            assert!(calls.iter().any(|c| c.kind == kind), "{kind}");
        }
        let files = crate::export::codegen::all_files(&p);
        let all: String = files.iter().map(|f| f.text.as_str()).collect();
        for want in ["await TodosTable().insert({'title': ", "'done': false, 'priority': 2, 'score': 1.5}", "await TodosTable().read(todoId)", "await TodosTable().update(todoId, {'done': true",
            "await TodosTable().delete('todo-1')", "AppwriteFilters.equal('title', 'Milk')", "AppwriteFilters.notEqual('done', true)", "AppwriteFilters.greaterThan('priority', 1)",
            "AppwriteFilters.greaterThanEqual('priority', 2)", "AppwriteFilters.lessThan('priority', 9)", "AppwriteFilters.lessThanEqual('priority', 8)", "AppwriteFilters.contains('title', 'il')",
            "AppwriteFilters.notContains('tags', 'x')", "AppwriteFilters.startsWith('title', 'Mi')", "AppwriteFilters.endsWith('title', 'lk')", "AppwriteFilters.search('title', 'milk')",
            "AppwriteFilters.isNull('due')", "AppwriteFilters.isNotNull('score')", "AppwriteFilters.equal('done', false)], limit: 1)", "AppwriteBackend.uploadFile('/tmp/avatar.png')",
            "AppwriteBackend.uploadBytes(", "databaseId: AppwriteBackend.databaseId", "defaultValue: 'shop'"] {
            assert!(all.contains(want), "{want}");
        }
        assert!(!all.contains("'{{var:") && !all.contains("read('{{"), "a bound document ID is a Dart value, not a text");
    }

    #[test]
    fn appwrite_exports_nothing_until_it_is_on_and_configured() {
        let mut p = read(TEST_ACTIONS_FILE);
        appwrite::PROJECT_ID.set(&mut p, "");
        assert!(enabled(&p) && !active(&p));
        let files = crate::export::codegen::all_files(&p);
        assert!(!files.iter().any(|f| f.path == BACKEND_FILE));
        let all: String = files.iter().map(|f| f.text.as_str()).collect();
        assert!(!all.contains("AppwriteBackend") && !all.contains("TodosTable") && !all.contains("package:appwrite"), "one condition for files, packages, actions and queries");
        let c = crate::action::export::calls(&p).into_iter().find(|c| c.kind == "appwrite_read_document").unwrap();
        assert!(crate::action::export::problems(&c, &p).iter().any(|m| m.contains("needs Appwrite")));
        assert!(issues(&p).contains(&(2, ERROR_PROJECT_ID.to_string())));
    }

    #[test]
    fn the_email_test_project_has_no_oauth_code() {
        let p = golden();
        assert!(!oauth(&p) && !anonymous(&p));
        let files = crate::export::codegen::all_files(&p);
        assert!(!files.iter().any(|f| f.path == WEB_CALLBACK_FILE));
        let all: String = files.iter().map(|f| f.text.as_str()).collect();
        assert!(!all.contains("createOAuth2Session") && !all.contains("createAnonymousSession"));
        assert!(!file_text(&crate::editor::code::file_editor::export_files(&p), "android/app/src/main/AndroidManifest.xml").contains(CALLBACK_ACTIVITY));
    }
}

#[cfg(test)]
mod end_to_end {
    use super::*;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    const CONFIG: &str = ".config/fullapp/appwrite-test.env";

    fn config() -> std::collections::BTreeMap<String, String> {
        let home = std::env::var("HOME").expect("HOME");
        let text = std::fs::read_to_string(Path::new(&home).join(CONFIG)).unwrap_or_else(|e| panic!("~/{CONFIG}: {e}"));
        text.lines().filter_map(|l| l.trim().strip_prefix("export ").unwrap_or(l.trim()).split_once('='))
            .map(|(k, v)| (k.trim().to_string(), v.trim().trim_matches(['"', '\'']).to_string())).collect()
    }

    fn flutter() -> PathBuf {
        if let Some(f) = std::env::var_os("FLUTTER") { return f.into(); }
        let home = PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("development/flutter/bin/flutter");
        if home.is_file() { home } else { "flutter".into() }
    }

    fn users_api(endpoint: &str, project: &str, key: &str, delete: bool, path: &str) -> Result<serde_json::Value, String> {
        let client = fullapp_platform::http::client().map_err(|e| e.to_string())?;
        let url = format!("{endpoint}{path}");
        let request = if delete { client.delete(url) } else { client.get(url) };
        let response = request.header("X-Appwrite-Project", project).header("X-Appwrite-Key", key).send().map_err(|e| e.to_string())?;
        let status = response.status();
        let body = response.text().map_err(|e| e.to_string())?;
        if !status.is_success() { return Err(format!("{status}: {body}")); }
        Ok(serde_json::from_str(&body).unwrap_or(serde_json::Value::Null))
    }

    fn delete_user(endpoint: &str, project: &str, key: &str, id: &str) -> bool {
        users_api(endpoint, project, key, true, &format!("/users/{id}")).is_ok()
    }

    fn delete_users(endpoint: &str, project: &str, key: &str, email: &str) -> Vec<String> {
        let search = format!("/users?search={}", email.replace('@', "%40"));
        let found = users_api(endpoint, project, key, false, &search).unwrap_or_else(|e| panic!("Users API: {e}"));
        let ids: Vec<String> = found["users"].as_array().into_iter().flatten().filter(|u| u["email"] == email).filter_map(|u| u["$id"].as_str().map(String::from)).collect();
        for id in &ids {
            users_api(endpoint, project, key, true, &format!("/users/{id}")).unwrap_or_else(|e| panic!("delete {id}: {e}"));
        }
        ids
    }

    fn api(endpoint: &str, project: &str, key: &str, method: &str, path: &str, body: Option<serde_json::Value>) -> Result<serde_json::Value, String> {
        let headers = [("X-Appwrite-Project", project.to_string()), ("X-Appwrite-Key", key.to_string())];
        let reply = crate::setting::integration::admin::call(method, &format!("{endpoint}{path}"), &headers, body.map(|b| b.to_string()))?;
        Ok(serde_json::from_str(&reply.body).unwrap_or(serde_json::Value::Null))
    }

    /// A database with the collection `todos` of `test_actions_project` (title, done, priority, score, due, tags), signed in
    /// users allowed to read and write it; returns once Appwrite made every attribute available.
    fn create_database(endpoint: &str, project: &str, key: &str, database: &str) -> Result<(), String> {
        api(endpoint, project, key, "POST", "/databases", Some(serde_json::json!({"databaseId": database, "name": "FullApp end to end"})))?;
        let perms = ["read(\"users\")", "create(\"users\")", "update(\"users\")", "delete(\"users\")"];
        let base = format!("/databases/{database}/collections");
        api(endpoint, project, key, "POST", &base, Some(serde_json::json!({"collectionId": "todos", "name": "Todos", "permissions": perms, "documentSecurity": false})))?;
        let attributes = format!("{base}/todos/attributes");
        api(endpoint, project, key, "POST", &format!("{attributes}/string"), Some(serde_json::json!({"key": "title", "size": 255, "required": false})))?;
        api(endpoint, project, key, "POST", &format!("{attributes}/boolean"), Some(serde_json::json!({"key": "done", "required": false})))?;
        api(endpoint, project, key, "POST", &format!("{attributes}/integer"), Some(serde_json::json!({"key": "priority", "required": false})))?;
        api(endpoint, project, key, "POST", &format!("{attributes}/float"), Some(serde_json::json!({"key": "score", "required": false})))?;
        api(endpoint, project, key, "POST", &format!("{attributes}/datetime"), Some(serde_json::json!({"key": "due", "required": false})))?;
        api(endpoint, project, key, "POST", &format!("{attributes}/string"), Some(serde_json::json!({"key": "tags", "size": 64, "required": false, "array": true})))?;
        for _ in 0..60 {
            let list = api(endpoint, project, key, "GET", &attributes, None)?;
            let all = list["attributes"].as_array().cloned().unwrap_or_default();
            if all.len() == 6 && all.iter().all(|a| a["status"] == "available") { return Ok(()); }
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
        Err("the attributes are still being made after 30 s".into())
    }

    const DART_TEST: &str = r#"import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:package_info_plus/package_info_plus.dart';
import 'package:path_provider_platform_interface/path_provider_platform_interface.dart';
import 'package:plugin_platform_interface/plugin_platform_interface.dart';
import 'package:__PACKAGE__/auth/appwrite_auth/appwrite_auth.dart';
import 'package:__PACKAGE__/auth/auth_util.dart';
import 'package:__PACKAGE__/backend/appwrite/appwrite.dart';

class _Paths extends PathProviderPlatform with MockPlatformInterfaceMixin {
  _Paths(this.dir);
  final String dir;
  @override
  Future<String?> getApplicationDocumentsPath() async => dir;
  @override
  Future<String?> getApplicationSupportPath() async => dir;
  @override
  Future<String?> getTemporaryPath() async => dir;
  @override
  Future<String?> getApplicationCachePath() async => dir;
}

void main() {
  setUpAll(() async {
    final dir = await Directory.systemTemp.createTemp('fullapp-appwrite-');
    addTearDown(() => dir.delete(recursive: true));
    PathProviderPlatform.instance = _Paths(dir.path);
    PackageInfo.setMockInitialValues(appName: 'appwrite_auth', packageName: '__IDENTIFIER__', version: '1.0.0', buildNumber: '1', buildSignature: '');
    await AppwriteBackend.initialize();
  });

  test('Appwrite: create an account, sign out, sign in again and read the user', () async {
    final email = Platform.environment['FULLAPP_APPWRITE_EMAIL']!;
    final password = Platform.environment['FULLAPP_APPWRITE_PASSWORD']!;
    expect(await restoreAppwriteSession(), isNull);
    final created = await appwriteCreateAccount(email, password);
    expect(created.email, email);
    expect(currentUserEmail, email);
    expect(currentUserUid, created.$id);
    await appwriteSignOut();
    expect(currentAppwriteUser, isNull);
    expect(currentUserEmail, '');
    final again = await appwriteSignIn(email, password);
    expect(again.$id, created.$id);
    final restored = await restoreAppwriteSession();
    expect(restored?.email, email);
    expect(currentUserUid, created.$id);
    expect(currentUserEmailVerified, isFalse);
    expect(currentUserDisplayName, '');
    stdout.writeln('APPWRITE_E2E_OK ${created.$id}');
    await appwriteSignOut();
  });

  test('Appwrite: sign in anonymously, read the user, sign out, then turn a guest into an email account', () async {
    final email = Platform.environment['FULLAPP_APPWRITE_GUEST_EMAIL']!;
    final password = Platform.environment['FULLAPP_APPWRITE_PASSWORD']!;
    expect(await restoreAppwriteSession(), isNull);
    final guest = await appwriteSignInAnonymously();
    stdout.writeln('APPWRITE_ANONYMOUS_USER ${guest.$id}');
    expect(guest.email, '');
    expect(appwriteUserIsAnonymous, isTrue);
    expect(currentUserUid, guest.$id);
    expect(currentUserEmail, '');
    expect((await restoreAppwriteSession())?.$id, guest.$id);
    expect((await appwriteSignInAnonymously()).$id, guest.$id);
    await appwriteSignOut();
    expect(currentAppwriteUser, isNull);
    expect(currentUserUid, '');
    expect(await restoreAppwriteSession(), isNull);
    final second = await appwriteSignInAnonymously();
    stdout.writeln('APPWRITE_ANONYMOUS_USER ${second.$id}');
    expect(second.$id, isNot(guest.$id));
    final converted = await appwriteCreateAccount(email, password);
    expect(converted.$id, second.$id);
    expect(converted.email, email);
    expect(appwriteUserIsAnonymous, isFalse);
    await appwriteSignOut();
    final again = await appwriteSignIn(email, password);
    expect(again.$id, second.$id);
    stdout.writeln('APPWRITE_ANONYMOUS_OK ${guest.$id} ${second.$id}');
    await appwriteSignOut();
  });

  test('Appwrite: create, read, update, query and delete documents through the generated tables', () async {
    final email = Platform.environment['FULLAPP_APPWRITE_DOCS_EMAIL']!;
    final password = Platform.environment['FULLAPP_APPWRITE_PASSWORD']!;
    final user = await appwriteCreateAccount(email, password);
    stdout.writeln('APPWRITE_DOCS_USER ${user.$id}');
    final created = await TodosTable().insert({'title': 'Milk', 'done': false, 'priority': 2, 'score': 1.5, 'due': DateTime.utc(2026, 12, 4, 10), 'tags': ['food']});
    final id = created['\$id'] as String;
    expect((await TodosTable().read(id))?['title'], 'Milk');
    await TodosTable().update(id, {'done': true, 'title': 'Oat milk'});
    final found = await TodosTable().queryRows(queries: [
      AppwriteFilters.equal('done', true),
      AppwriteFilters.startsWith('title', 'Oat'),
      AppwriteFilters.endsWith('title', 'milk'),
      AppwriteFilters.greaterThanEqual('priority', 2),
      AppwriteFilters.lessThan('score', 2),
      AppwriteFilters.isNotNull('due'),
      AppwriteFilters.contains('tags', 'food'),
    ], limit: 5);
    expect(found.map((row) => row['\$id']), [id]);
    expect(await TodosTable().queryRows(queries: [AppwriteFilters.notEqual('done', true)]), isEmpty);
    await TodosTable().delete(id);
    expect(await TodosTable().read(id), isNull);
    final named = await TodosTable().insert({'title': 'Named'}, documentId: 'fullapp-named');
    expect(named['\$id'], 'fullapp-named');
    await TodosTable().delete('fullapp-named');
    stdout.writeln('APPWRITE_DOCS_OK $id');
    await appwriteSignOut();
  });
}
"#;

    #[test]
    #[ignore = "needs ~/.config/fullapp/appwrite-test.env, Flutter and the network: cargo test -p fullapp-build-core appwrite_end_to_end -- --ignored --nocapture"]
    fn appwrite_end_to_end() {
        let env = config();
        let get = |k: &str| env.get(k).cloned().filter(|v| !v.is_empty()).unwrap_or_else(|| panic!("{k} missing from ~/{CONFIG}"));
        let (url, project, key) = (get("APPWRITE_ENDPOINT").trim_end_matches('/').to_string(), get("APPWRITE_PROJECT_ID"), get("APPWRITE_API_KEY"));
        let text = std::fs::read_to_string(crate::repo::root().join(TEST_OAUTH_PROJECT_FILE)).unwrap();
        let mut p = crate::core::model::project_from_json(&text).unwrap();
        appwrite::ENDPOINT.set(&mut p, url.clone());
        appwrite::PROJECT_ID.set(&mut p, project.clone());
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis();
        let database = format!("fullapp-e2e-{stamp}");
        let made = create_database(&url, &project, &key, &database);
        let documents = made.and_then(|()| {
            let found = discover(&url, &project, &key)?;
            choose_database(&mut p, &found, &database)?;
            let actions = crate::core::model::project_from_json(&std::fs::read_to_string(crate::repo::root().join(TEST_ACTIONS_FILE)).unwrap()).unwrap();
            p.pages.extend(actions.pages.into_iter().filter(|page| page.name == "TodosPage"));
            Ok(())
        });
        if let Err(e) = documents {
            api(&url, &project, &key, "DELETE", &format!("/databases/{database}"), None).ok();
            panic!("the test database could not be made: {e}");
        }
        let dir = std::env::temp_dir().join(format!("fullapp-appwrite-e2e-{stamp}"));
        std::fs::create_dir_all(&dir).unwrap();
        crate::export::codegen::export_report(&p, &dir).unwrap_or_else(|e| panic!("export: {e}"));
        let pubspec_path = dir.join("pubspec.yaml");
        let pubspec = std::fs::read_to_string(&pubspec_path).unwrap();
        let package = pubspec.lines().find_map(|l| l.strip_prefix("name: ")).unwrap().trim().to_string();
        let dev = "dev_dependencies:\n  flutter_test:\n    sdk: flutter\n  package_info_plus: any\n  path_provider_platform_interface: any\n  plugin_platform_interface: any\n";
        let pubspec = if pubspec.contains("  flutter_test:") { pubspec.replacen("dev_dependencies:\n", "dev_dependencies:\n  package_info_plus: any\n  path_provider_platform_interface: any\n  plugin_platform_interface: any\n", 1) } else { pubspec.replacen("dev_dependencies:\n", dev, 1) };
        std::fs::write(&pubspec_path, pubspec).unwrap();
        let identifier = crate::setting::general::app_details::android_package(&p);
        std::fs::create_dir_all(dir.join("test")).unwrap();
        std::fs::write(dir.join("test/appwrite_e2e_test.dart"), DART_TEST.replace("__PACKAGE__", &package).replace("__IDENTIFIER__", &identifier)).unwrap();
        let flutter = flutter();
        let got = Command::new(&flutter).args(["pub", "get", "--suppress-analytics"]).current_dir(&dir).output().unwrap();
        assert!(got.status.success(), "flutter pub get: {}{}", String::from_utf8_lossy(&got.stdout), String::from_utf8_lossy(&got.stderr));
        let email = format!("fullapp-test-{stamp}@example.com");
        let guest_email = format!("fullapp-test-{stamp}-guest@example.com");
        let password = format!("Fa-{stamp}-pw");
        let docs_email = format!("fullapp-test-{stamp}-docs@example.com");
        let run = Command::new(&flutter).args(["test", "--suppress-analytics", "test/appwrite_e2e_test.dart"]).current_dir(&dir)
            .env("FULLAPP_APPWRITE_EMAIL", &email).env("FULLAPP_APPWRITE_GUEST_EMAIL", &guest_email).env("FULLAPP_APPWRITE_DOCS_EMAIL", &docs_email).env("FULLAPP_APPWRITE_PASSWORD", &password).output().unwrap();
        let out = format!("{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr));
        let database_deleted = api(&url, &project, &key, "DELETE", &format!("/databases/{database}"), None).is_ok();
        let docs_deleted = delete_users(&url, &project, &key, &docs_email);
        let deleted = delete_users(&url, &project, &key, &email);
        let mut guests: Vec<String> = out.match_indices("APPWRITE_ANONYMOUS_USER ")
            .map(|(i, m)| out[i + m.len()..].chars().take_while(|c| c.is_ascii_alphanumeric()).collect::<String>())
            .filter(|id| !id.is_empty()).collect();
        guests.sort();
        guests.dedup();
        let guests_deleted = guests.iter().filter(|id| delete_user(&url, &project, &key, id)).count();
        let _ = std::fs::remove_dir_all(&dir);
        let shown = out.replace(&url, "<endpoint>").replace(&project, "<project>");
        if out.contains("Invalid Origin") || out.contains("general_unknown_origin") {
            panic!("Appwrite refused the client: declare a Flutter Linux platform with the identifier \"{identifier}\" (Origin appwrite-linux://{identifier}) in the Appwrite console, then run this test again.\n{shown}");
        }
        assert!(run.status.success() && out.contains("APPWRITE_E2E_OK"), "flutter test failed:\n{shown}");
        assert_eq!(deleted.len(), 1, "the test account {email} is deleted through the Users API");
        assert!(out.contains("APPWRITE_ANONYMOUS_OK"), "the anonymous test did not finish:\n{shown}");
        assert_eq!((guests.len(), guests_deleted), (2, 2), "both anonymous accounts are deleted through the Users API: {guests:?}");
        assert!(out.contains("APPWRITE_DOCS_OK"), "the documents test did not finish:\n{shown}");
        assert!(database_deleted && docs_deleted.len() == 1, "the test database {database} and the account {docs_email} are deleted");
        println!("Appwrite documents end to end: database {database} made with the key, read by the connection, documents created, read, updated, queried and deleted by the exported app, then the database and {docs_email} deleted");
        println!("Appwrite end to end: account created, signed out, signed in, user read, then deleted ({email}); anonymous session created, user read, signed out, a second guest turned into {guest_email}, then both deleted ({})", guests.join(", "));
    }
}
