pub mod emulators;
pub mod seed;
pub mod tools;

use crate::core::model::{Project, VarType};
use crate::core::project_setting as setting;
use std::collections::BTreeMap;

pub const DEMO_EMAIL: &str = "demo@fullapp.dev";
pub const DEMO_PASSWORD: &str = "fullapp123";
pub const DEMO_NAME: &str = "Demo User";

pub const AUTH_PORT: u16 = 9399;
pub const FIRESTORE_PORT: u16 = 8399;
pub const STORAGE_PORT: u16 = 9398;
pub const SUPABASE_PORT: u16 = 54399;

pub const SUPABASE_ANON_KEY: &str = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJpc3MiOiJmdWxsYXBwLWxvY2FsIiwicm9sZSI6ImFub24iLCJleHAiOjQxMDI0NDQ4MDB9.ZnVsbGFwcC1sb2NhbC1zdXBhYmFzZQ";
pub const CONFIG_FILE: &str = "fullapp_backend.json";

pub fn firebase(p: &Project) -> bool {
    setting::local::FIREBASE.on(p)
}

pub fn supabase(p: &Project) -> bool {
    setting::local::SUPABASE.on(p) && crate::setting::integration::supabase::page::api_url(p) == format!("http://127.0.0.1:{SUPABASE_PORT}")
}

pub fn services(p: &Project) -> bool {
    setting::local::SERVICES.on(p)
}

pub fn any(p: &Project) -> bool {
    firebase(p) || supabase(p) || services(p)
}

pub fn simulates_push(p: &Project) -> bool {
    services(p) && (firebase(p) || !crate::setting::project_setup::firebase::export::connected(p))
}

pub fn simulates_purchases(p: &Project) -> bool {
    let keys = [setting::revenuecat::APPLE, setting::revenuecat::GOOGLE, setting::revenuecat::WEB_BILLING].iter().any(|k| !k.is_blank(p));
    services(p) && !(setting::revenuecat::ENABLED.on(p) && keys)
}

pub fn demo_maps(p: &Project) -> bool {
    services(p)
}

pub const FIRESTORE_ACTIONS: &[&str] = &["create_document", "update_document", "read_document", "query_collection", "delete_document", "group_chat"];
pub const FIREBASE_ACTIONS: &[&str] = &["firebase_analytics", "firebase_remote_config_fetch", "cloud_function_call", "trigger_push_notification", "stripe_payment", "braintree", "razorpay"];
pub const SUPABASE_ACTIONS: &[&str] = &["insert_row", "update_row", "delete_row", "query_rows", "supabase_edge_function_call", "supabase_rpc_call", "supabase_signed_url"];

pub fn uses_action(p: &Project, kinds: &[&str]) -> bool {
    crate::action::export::calls(p).iter().any(|c| kinds.contains(&c.kind.as_str()))
}

pub fn uses_firestore(p: &Project) -> bool {
    !p.collections.is_empty() || crate::editor::property::inspector_export::uses_firestore(p) || uses_action(p, FIRESTORE_ACTIONS)
}

pub fn uses_storage(p: &Project) -> bool {
    let calls = crate::action::export::calls(p);
    calls.iter().any(|c| match c.kind.as_str() {
        "upload_save_media" => !c.get("destination").contains("Supabase") && !crate::action::online::supabase(p),
        "delete_data" => !c.get("destination").contains("Supabase"),
        _ => false,
    })
}

pub fn firebase_auth_on(p: &Project) -> bool {
    setting::auth::ENABLED.on(p) && setting::auth::TYPE.str(p) == "Firebase Auth"
}

pub fn uses_firebase(p: &Project) -> bool {
    uses_firestore(p) || firebase_auth_on(p) || uses_storage(p) || uses_action(p, FIREBASE_ACTIONS) || setting::push::ENABLED.on(p)
}

pub fn uses_supabase(p: &Project) -> bool {
    setting::supabase::ENABLED.on(p)
        || (setting::auth::ENABLED.on(p) && setting::auth::TYPE.str(p) == "Supabase")
        || crate::editor::property::inspector_export::uses_query(p, crate::editor::property::inspector::QueryKind::Supabase)
        || uses_action(p, SUPABASE_ACTIONS)
        || crate::action::export::calls(p).iter().any(|c| c.kind == "upload_save_media" && c.get("destination").contains("Supabase"))
}

pub fn project_id_for(name: &str) -> String {
    let mut slug = String::new();
    for c in name.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            slug.push(c);
        } else if !slug.ends_with('-') && !slug.is_empty() {
            slug.push('-');
        }
    }
    let mut id = format!("demo-{}", slug.trim_matches('-'));
    id.truncate(30);
    let id = id.trim_end_matches('-').to_string();
    if id.len() < 6 { "demo-fullapp".into() } else { id }
}

pub fn demo_options(project_id: &str) -> BTreeMap<String, String> {
    let mut f = BTreeMap::new();
    f.insert("apiKey".into(), "fullapp-local-emulators".into());
    f.insert("appId".into(), "1:000000000000:web:0000000000000000000000".into());
    f.insert("messagingSenderId".into(), "000000000000".into());
    f.insert("projectId".into(), project_id.into());
    f.insert("authDomain".into(), format!("{project_id}.firebaseapp.com"));
    f.insert("storageBucket".into(), format!("{project_id}.appspot.com"));
    f
}

pub fn enable_firebase(p: &mut Project, project_id: &str) {
    setting::local::FIREBASE.set(p, true);
    setting::firebase::ENABLED.set(p, true);
    setting::firebase::PROJECT_ID.set(p, project_id);
    setting::firebase::STORAGE_BUCKET.set(p, format!("{project_id}.appspot.com"));
    let all: BTreeMap<String, BTreeMap<String, String>> = crate::setting::project_setup::firebase::export::PLATFORMS.iter().map(|k| (k.to_string(), demo_options(project_id))).collect();
    setting::firebase::OPTIONS.store(p, &all);
}

pub fn detach_firebase(p: &mut Project) {
    if !firebase(p) {
        return;
    }
    setting::local::FIREBASE.clear(p);
    setting::firebase::PROJECT_ID.clear(p);
    setting::firebase::STORAGE_BUCKET.clear(p);
    setting::firebase::OPTIONS.clear(p);
}

pub fn enable_supabase(p: &mut Project) {
    setting::local::SUPABASE.set(p, true);
    setting::supabase::ENABLED.set(p, true);
    setting::supabase::URL.set(p, format!("http://127.0.0.1:{SUPABASE_PORT}"));
    setting::supabase::ANON_KEY.set(p, SUPABASE_ANON_KEY);
    let scoped = [format!(".{}", setting::supabase::URL.name()), format!(".{}", setting::supabase::ANON_KEY.name())];
    p.settings.retain(|k, _| !(k.starts_with(crate::core::project_setting::environment::PREFIX) && scoped.iter().any(|s| k.ends_with(s.as_str()))));
    let schema = supabase_schema(p);
    if schema.pointer("/definitions").and_then(|d| d.as_object()).is_some_and(|d| !d.is_empty()) {
        let _ = crate::setting::integration::supabase::backend::apply_schema(p, &schema);
    }
}

pub fn detach_supabase(p: &mut Project) {
    if !supabase(p) {
        return;
    }
    setting::local::SUPABASE.clear(p);
    if setting::supabase::URL.str(p) == format!("http://127.0.0.1:{SUPABASE_PORT}") {
        setting::supabase::URL.clear(p);
    }
    if setting::supabase::ANON_KEY.str(p) == SUPABASE_ANON_KEY {
        setting::supabase::ANON_KEY.clear(p);
    }
}

pub fn attach(p: &mut Project, namespace: &str) {
    if uses_firebase(p) && !crate::setting::project_setup::firebase::export::connected(p) {
        enable_firebase(p, &project_id_for(namespace));
    }
    if uses_supabase(p) && (crate::setting::integration::supabase::page::api_url(p).is_empty() || crate::setting::integration::supabase::page::api_key(p).is_empty() || !setting::supabase::ENABLED.on(p) || setting::supabase::URL.str(p).contains(".supabase.co")) {
        enable_supabase(p);
    }
    if setting::auth::ENABLED.on(p) && setting::auth::TYPE.str(p) == "Supabase" && !supabase(p) && !setting::supabase::ENABLED.on(p) {
        enable_supabase(p);
    }
    setting::local::SERVICES.set(p, true);
    setting::local::NAMESPACE.set(p, project_id_for(namespace));
}

pub fn fresh_namespace(p: &mut Project) {
    if !firebase(p) && !supabase(p) {
        return;
    }
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    let suffix = format!("{:x}", stamp % 0xfffff);
    let base = project_id_for(&p.name);
    let mut id = format!("{}-{suffix}", &base[..base.len().min(30 - suffix.len() - 1)]);
    id = id.replace("--", "-");
    if firebase(p) {
        enable_firebase(p, &id);
    }
    setting::local::NAMESPACE.set(p, id);
}

pub fn project_id(p: &Project) -> String {
    setting::firebase::PROJECT_ID.or(p, "demo-fullapp")
}

pub fn namespace(p: &Project) -> String {
    if firebase(p) { project_id(p) } else { setting::local::NAMESPACE.or(p, &project_id_for(&p.name)) }
}

pub fn http(method: &str, url: &str, body: Option<&serde_json::Value>) -> Result<(u16, String), String> {
    let client = fullapp_platform::http::client().map_err(|e| e.to_string())?;
    let request = match method {
        "POST" => client.post(url),
        "PATCH" => client.patch(url),
        "DELETE" => client.delete(url),
        "PUT" => client.put(url),
        _ => client.get(url),
    }
    .header("Authorization", "Bearer owner")
    .timeout(std::time::Duration::from_secs(20));
    let request = match body {
        Some(b) => request.header("Content-Type", "application/json").body(b.to_string()),
        None => request,
    };
    let response = request.send().map_err(|e| format!("{url}: {e}"))?;
    let status = response.status().as_u16();
    Ok((status, response.text().unwrap_or_default()))
}

pub fn supabase_schema(p: &Project) -> serde_json::Value {
    let mut tables: BTreeMap<String, BTreeMap<String, &'static str>> = BTreeMap::new();
    let mut column = |table: &str, name: &str, ty: &'static str| {
        let table = table.trim();
        let name = name.trim();
        if table.is_empty() || name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || c == '_') {
            return;
        }
        let columns = tables.entry(table.to_string()).or_default();
        let slot = columns.entry(name.to_string()).or_insert(ty);
        if *slot == "string" && ty != "string" {
            *slot = ty;
        }
    };
    for t in p.data_types.iter().filter(|t| t.folder == "Supabase") {
        for f in &t.fields {
            column(&t.name, &f.name, json_type(f.ty));
        }
    }
    for n in crate::editor::property::inspector_export::nodes(p) {
        if let Some(q) = n.inspector.backend.as_ref().filter(|q| q.kind == crate::editor::property::inspector::QueryKind::Supabase) {
            column(&q.source, "id", "integer");
            for f in &q.filters {
                column(&q.source, &f.field, "string");
            }
            for o in &q.orders {
                column(&q.source, &o.field, "string");
            }
        }
    }
    for c in crate::action::export::calls(p).iter().filter(|c| SUPABASE_ACTIONS[..4].contains(&c.kind.as_str())) {
        let table = c.get("table").to_string();
        column(&table, "id", "integer");
        for (name, value) in crate::action::export::field_lines(c.get("fields")) {
            column(&table, &name, value_type(&value));
        }
        for line in c.get("filter").lines() {
            let name: String = line.trim().chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
            let rest = line.trim()[name.len()..].trim_start();
            if let Some(value) = ["!=", "<=", ">=", "=", "<", ">"].iter().find_map(|op| rest.strip_prefix(op)) {
                column(&table, &name, value_type(value.trim()));
            }
        }
    }
    let mut definitions = serde_json::Map::new();
    for (table, mut columns) in tables {
        columns.entry("id".into()).or_insert("integer");
        columns.entry("created_at".into()).or_insert("timestamp");
        let properties: serde_json::Map<String, serde_json::Value> = columns
            .into_iter()
            .map(|(name, ty)| {
                let spec = match ty {
                    "timestamp" => serde_json::json!({"type": "string", "format": "timestamptz"}),
                    t => serde_json::json!({ "type": t }),
                };
                (name, spec)
            })
            .collect();
        definitions.insert(table, serde_json::json!({ "type": "object", "properties": properties }));
    }
    serde_json::json!({ "swagger": "2.0", "info": { "title": "FullApp local Supabase" }, "definitions": definitions, "paths": {} })
}

pub fn json_type(ty: VarType) -> &'static str {
    match ty {
        VarType::Integer => "integer",
        VarType::Double => "number",
        VarType::Boolean => "boolean",
        VarType::DateTime => "timestamp",
        _ => "string",
    }
}

pub fn value_type(value: &str) -> &'static str {
    if value == "true" || value == "false" {
        return "boolean";
    }
    if value.parse::<i64>().is_ok() {
        return "integer";
    }
    if value.parse::<f64>().is_ok() {
        return "number";
    }
    for (ty, json) in [("\"ty\":\"DateTime\"", "timestamp"), ("\"ty\":\"Integer\"", "integer"), ("\"ty\":\"Double\"", "number"), ("\"ty\":\"Boolean\"", "boolean")] {
        if value.ends_with(&format!("{ty}}}}}")) || value.contains(&format!("{ty}}}}}")) {
            return json;
        }
    }
    if value.contains("Current Time") {
        return "timestamp";
    }
    "string"
}

pub fn packages(p: &Project) -> Vec<(&'static str, &'static str, &'static str)> {
    let mut v = vec![];
    if !any(p) {
        return v;
    }
    if firebase(p) || supabase(p) {
        v.push(("http", "^1.2.2", "Local backend"));
    }
    if firebase(p) {
        v.push(("firebase_core", "4.15.2", "Local backend"));
        v.push(("firebase_auth", "6.7.1", "Local backend"));
        if uses_firestore(p) {
            v.push(("cloud_firestore", "6.10.2", "Local backend"));
        }
        if uses_storage(p) {
            v.push(("firebase_storage", "13.6.1", "Local backend"));
        }
    }
    v
}

pub fn dart_file(p: &Project) -> Option<crate::export::codegen::CodeFile> {
    if !any(p) {
        return None;
    }
    let (fb, sb) = (firebase(p), supabase(p));
    let firestore = fb && uses_firestore(p);
    let storage = fb && uses_storage(p);
    let mut t = String::from("// FullApp's local backend: the services this app runs on while it has no Firebase or Supabase project of its\n// own (Settings › Backend › Firebase / Supabase connect one). The ports are FullApp's, read from fullapp_backend.json on the web.\nimport 'dart:async';\n");
    if fb || sb {
        t.push_str("import 'dart:convert';\nimport 'package:http/http.dart' as http;\n");
    }
    t.push_str("import 'package:flutter/foundation.dart';\nimport 'package:flutter/material.dart';\n");
    if fb {
        t.push_str("import 'package:firebase_auth/firebase_auth.dart';\n");
    }
    if firestore {
        t.push_str("import 'package:cloud_firestore/cloud_firestore.dart';\n");
    }
    if storage {
        t.push_str("import 'package:firebase_storage/firebase_storage.dart';\n");
    }
    t.push_str(&format!(
        r#"
class LocalBackend {{
  LocalBackend._();

  static String host = '127.0.0.1';
  static int authPort = {AUTH_PORT};
  static int firestorePort = {FIRESTORE_PORT};
  static int storagePort = {STORAGE_PORT};
  static String supabaseUrl = 'http://127.0.0.1:{SUPABASE_PORT}';
  static String supabaseKey = '{SUPABASE_ANON_KEY}';
  static bool _loaded = false;

  /// The services' ports: FullApp's file beside the web app, else its defaults (an Android emulator reaches this
  /// computer at 10.0.2.2).
  static Future<void> load() async {{
    if (_loaded) return;
    _loaded = true;
    if (!kIsWeb && defaultTargetPlatform == TargetPlatform.android) host = '10.0.2.2';
"#
    ));
    if fb || sb {
        t.push_str(&format!(
            r#"    if (!kIsWeb) return;
    try {{
      final response = await http.get(Uri.parse('${{Uri.base.origin}}/{CONFIG_FILE}')).timeout(const Duration(seconds: 3));
      if (response.statusCode != 200) return;
      final config = jsonDecode(response.body) as Map<String, dynamic>;
      final firebase = config['firebase'] as Map<String, dynamic>?;
      if (firebase != null) {{
        authPort = (firebase['auth'] as num?)?.toInt() ?? authPort;
        firestorePort = (firebase['firestore'] as num?)?.toInt() ?? firestorePort;
        storagePort = (firebase['storage'] as num?)?.toInt() ?? storagePort;
      }}
      final supabase = config['supabase'] as Map<String, dynamic>?;
      if (supabase != null) {{
        supabaseUrl = supabase['url'] as String? ?? supabaseUrl;
        supabaseKey = supabase['anonKey'] as String? ?? supabaseKey;
      }}
    }} catch (error) {{
      debugPrint('Local backend: the configuration of FullApp was not read ($error); the default ports are used.');
    }}
"#
        ));
    }
    t.push_str("  }\n");
    if fb {
        t.push_str("\n  /// Firebase on the emulators FullApp runs (Authentication, Firestore, Storage).\n  static Future<void> connectFirebase() async {\n    await load();\n    await FirebaseAuth.instance.useAuthEmulator(host, authPort);\n");
        if firestore {
            t.push_str("    FirebaseFirestore.instance.useFirestoreEmulator(host, firestorePort);\n");
        }
        if storage {
            t.push_str("    await FirebaseStorage.instance.useStorageEmulator(host, storagePort);\n");
        }
        t.push_str("  }\n");
    }
    t.push_str(SIMULATED_DART);
    t.push_str("}\n");
    Some(crate::export::codegen::CodeFile { path: "lib/backend/local_backend.dart".into(), text: t })
}

pub const SIMULATED_DART: &str = r#"
  /// The entitlements « bought » in this session (RevenueCat simulated: no store, no charge).
  static final Set<String> entitlements = <String>{};
  static final GlobalKey<ScaffoldMessengerState> messenger = GlobalKey<ScaffoldMessengerState>();

  /// RevenueCat simulated: the purchase of `package` confirmed (or not) in a dialog; true when « bought ».
  static Future<bool> simulatedPurchase(BuildContext context, String package) async {
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: const Text('Simulated purchase'),
        content: Text('This app runs on FullApp\'s local backend: no store is charged.\n\nBuy « ${package.isEmpty ? 'the package' : package} »?'),
        actions: [
          TextButton(onPressed: () => Navigator.pop(context, false), child: const Text('Cancel')),
          TextButton(onPressed: () => Navigator.pop(context, true), child: const Text('Buy')),
        ],
      ),
    );
    if (confirmed == true) entitlements.add(package.isEmpty ? 'premium' : package);
    return confirmed == true;
  }

  /// RevenueCat simulated: the purchases of this session, restored.
  static Future<void> simulatedRestore(BuildContext context) async {
    ScaffoldMessenger.maybeOf(context)?.showSnackBar(SnackBar(content: Text(entitlements.isEmpty ? 'No simulated purchase to restore.' : 'Simulated purchases restored.')));
  }

  /// A push notification simulated: shown at the top of the app instead of being sent through Firebase Cloud
  /// Messaging.
  static Future<void> simulatedPush(BuildContext context, String title, String message) async {
    ScaffoldMessenger.maybeOf(context)?.showSnackBar(SnackBar(
      behavior: SnackBarBehavior.floating,
      content: Text(title.isEmpty ? message : '$title\n$message'),
      duration: const Duration(seconds: 4),
    ));
  }
"#;

pub fn main_load(p: &Project) -> Option<(&'static str, &'static str)> {
    (firebase(p) || supabase(p)).then_some(("import 'backend/local_backend.dart';\n", "  await LocalBackend.load();\n"))
}
