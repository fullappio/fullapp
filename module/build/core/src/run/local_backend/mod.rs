//! The local backend: a project without a Firebase or Supabase project of its own (a template cloned from the
//! marketplace, whose author's configuration is never kept) runs on this computer's services instead, with no account:
//!
//! - **Firebase**: the Firebase Emulator Suite (Authentication, Firestore, Storage), started and stopped by FullApp
//!   ([`emulators`]). It needs Node.js and, for Firestore, Java 21; FullApp finds them or installs them in its own
//!   folder ([`tools`]), and says what is missing otherwise.
//! - **Supabase**: a small Supabase server inside FullApp ([`supabase_server`]): sign-up and sign-in (GoTrue), the
//!   tables (PostgREST: select, filters, order, limit, insert, update, delete), storage, and a realtime socket that
//!   accepts the app's subscriptions. Nothing to install.
//! - **Google Maps without a key, RevenueCat, push notifications**: a demonstration map, purchases and notifications
//!   simulated in the app, as FlutterFlow's test mode shows them.
//!
//! The project keeps the choice in its settings (`local.firebase`, `local.supabase`, `local.services`): the Issues
//! panel no longer says « not configured », the export connects the app to the local services
//! (`lib/backend/local_backend.dart`, the ports read at launch from `fullapp_backend.json` beside the web app), and
//! the collections and tables of the template are created and filled with sample data made from their schemas
//! ([`seed`]). Connecting the person's own Firebase project (Settings › Firebase) or Supabase project (Settings ›
//! Supabase) turns the local one off for that service ([`detach_firebase`], [`detach_supabase`]).

pub mod emulators;
pub mod seed;
pub mod tools;

use crate::core::model::{Project, VarType};
use crate::core::project_setting as setting;
use std::collections::BTreeMap;

/// The demonstration account every local backend has (Firebase and Supabase).
pub const DEMO_EMAIL: &str = "demo@fullapp.dev";
pub const DEMO_PASSWORD: &str = "fullapp123";
pub const DEMO_NAME: &str = "Demo User";

/// The ports FullApp asks for first (each one replaced by a free port when it is taken: the app reads the ones in use
/// from `fullapp_backend.json`). Not Firebase's defaults, so that the person's own `firebase emulators:start` keeps
/// its ports.
pub const AUTH_PORT: u16 = 9399;
pub const FIRESTORE_PORT: u16 = 8399;
pub const STORAGE_PORT: u16 = 9398;
pub const SUPABASE_PORT: u16 = 54399;

/// The local Supabase's public key: a JWT whose role is `anon` (the Supabase settings page shows it as an anon key,
/// never as a secret one). The local server doesn't check signatures.
pub const SUPABASE_ANON_KEY: &str = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJpc3MiOiJmdWxsYXBwLWxvY2FsIiwicm9sZSI6ImFub24iLCJleHAiOjQxMDI0NDQ4MDB9.ZnVsbGFwcC1sb2NhbC1zdXBhYmFzZQ";
/// The runtime configuration's file name, beside the web app.
pub const CONFIG_FILE: &str = "fullapp_backend.json";

/// Whether the project's Firebase is the local one.
pub fn firebase(p: &Project) -> bool {
    setting::local::FIREBASE.on(p)
}

/// Whether the project's Supabase is the local one (a URL typed in Settings › Supabase › Self-hosted is the person's
/// own project).
pub fn supabase(p: &Project) -> bool {
    setting::local::SUPABASE.on(p) && crate::setting::integration::supabase::page::api_url(p) == format!("http://127.0.0.1:{SUPABASE_PORT}")
}

/// Whether Google Maps without a key, RevenueCat and push notifications are simulated.
pub fn services(p: &Project) -> bool {
    setting::local::SERVICES.on(p)
}

/// Whether anything of the project is local.
pub fn any(p: &Project) -> bool {
    firebase(p) || supabase(p) || services(p)
}

/// Push notifications are shown in the app: nothing deployed sends them (the local Firebase, or no Firebase at all).
pub fn simulates_push(p: &Project) -> bool {
    services(p) && (firebase(p) || !crate::setting::project_setup::firebase::export::connected(p))
}

/// RevenueCat purchases are confirmed in a dialog: RevenueCat isn't set up with a key.
pub fn simulates_purchases(p: &Project) -> bool {
    let keys = [setting::revenuecat::APPLE, setting::revenuecat::GOOGLE, setting::revenuecat::WEB_BILLING].iter().any(|k| !k.is_blank(p));
    services(p) && !(setting::revenuecat::ENABLED.on(p) && keys)
}

/// A Google Map shows the demonstration map on platforms without a Google Maps API key.
pub fn demo_maps(p: &Project) -> bool {
    services(p)
}

// ---------------------------------------------------------------- what a project uses

pub const FIRESTORE_ACTIONS: &[&str] = &["create_document", "update_document", "read_document", "query_collection", "delete_document", "group_chat"];
pub const FIREBASE_ACTIONS: &[&str] = &["firebase_analytics", "cloud_function_call", "trigger_push_notification", "stripe_payment", "braintree", "razorpay"];
pub const SUPABASE_ACTIONS: &[&str] = &["insert_row", "update_row", "delete_row", "query_rows", "supabase_edge_function_call", "supabase_rpc_call"];

pub fn uses_action(p: &Project, kinds: &[&str]) -> bool {
    crate::action::export::calls(p).iter().any(|c| kinds.contains(&c.kind.as_str()))
}

/// Whether the app reads or writes Firestore.
pub fn uses_firestore(p: &Project) -> bool {
    !p.collections.is_empty() || crate::editor::property::inspector_export::uses_firestore(p) || uses_action(p, FIRESTORE_ACTIONS)
}

/// Whether the app uploads files to Firebase Storage (Upload/Save Media without Supabase, Upload Signature, Delete Data).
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

/// Whether the project needs Firebase (its data, its sign-in, its uploads or an action that calls it).
pub fn uses_firebase(p: &Project) -> bool {
    uses_firestore(p) || firebase_auth_on(p) || uses_storage(p) || uses_action(p, FIREBASE_ACTIONS) || setting::push::ENABLED.on(p)
}

/// Whether the project needs Supabase (its tables, its sign-in or an action that calls it).
pub fn uses_supabase(p: &Project) -> bool {
    setting::supabase::ENABLED.on(p)
        || (setting::auth::ENABLED.on(p) && setting::auth::TYPE.str(p) == "Supabase")
        || crate::editor::property::inspector_export::uses_query(p, crate::editor::property::inspector::QueryKind::Supabase)
        || uses_action(p, SUPABASE_ACTIONS)
        || crate::action::export::calls(p).iter().any(|c| c.kind == "upload_save_media" && c.get("destination").contains("Supabase"))
}

// ---------------------------------------------------------------- turning it on and off

/// A Firebase project id for `name`: « demo- » (the emulators' offline projects), lower-case letters, digits and
/// hyphens, at most 30 characters.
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

/// The options of the local Firebase project (for each platform): no real key, the project id the data is kept under.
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

/// The project's Firebase becomes the local one, its data kept under `project_id`.
pub fn enable_firebase(p: &mut Project, project_id: &str) {
    setting::local::FIREBASE.set(p, true);
    setting::firebase::PROJECT_ID.set(p, project_id);
    setting::firebase::STORAGE_BUCKET.set(p, format!("{project_id}.appspot.com"));
    let all: BTreeMap<String, BTreeMap<String, String>> = crate::setting::project_setup::firebase::export::PLATFORMS.iter().map(|k| (k.to_string(), demo_options(project_id))).collect();
    setting::firebase::OPTIONS.store(p, &all);
}

/// The person connects their own Firebase project: the local one's settings go (its data stays in the emulators).
pub fn detach_firebase(p: &mut Project) {
    if !firebase(p) {
        return;
    }
    setting::local::FIREBASE.clear(p);
    setting::firebase::PROJECT_ID.clear(p);
    setting::firebase::STORAGE_BUCKET.clear(p);
    setting::firebase::OPTIONS.clear(p);
}

/// The project's Supabase becomes the local one: its tables inferred from what the app reads and writes.
pub fn enable_supabase(p: &mut Project) {
    setting::local::SUPABASE.set(p, true);
    setting::supabase::ENABLED.set(p, true);
    setting::supabase::URL.set(p, format!("http://127.0.0.1:{SUPABASE_PORT}"));
    setting::supabase::ANON_KEY.set(p, SUPABASE_ANON_KEY);
    // The environment-specific copies of the author's connection go: the local one is the same everywhere.
    let scoped = [format!(".{}", setting::supabase::URL.name()), format!(".{}", setting::supabase::ANON_KEY.name())];
    p.settings.retain(|k, _| !(k.starts_with(crate::core::project_setting::environment::PREFIX) && scoped.iter().any(|s| k.ends_with(s.as_str()))));
    let schema = supabase_schema(p);
    if schema.pointer("/definitions").and_then(|d| d.as_object()).is_some_and(|d| !d.is_empty()) {
        let _ = crate::setting::integration::supabase::backend::apply_schema(p, &schema);
    }
}

/// The person connects their own Supabase project: the local one's URL and key go.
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

/// A cloned template (or a Test Live): what it needs runs locally. `namespace` names its Firebase data (the same
/// template's Test Live finds its accounts and data again; a clone gets a fresh one).
pub fn attach(p: &mut Project, namespace: &str) {
    if uses_firebase(p) && !crate::setting::project_setup::firebase::export::connected(p) {
        enable_firebase(p, &project_id_for(namespace));
    }
    if uses_supabase(p) && (crate::setting::integration::supabase::page::api_url(p).is_empty() || crate::setting::integration::supabase::page::api_key(p).is_empty() || !setting::supabase::ENABLED.on(p) || setting::supabase::URL.str(p).contains(".supabase.co")) {
        enable_supabase(p);
    }
    // A template's Supabase Auth without Supabase (its author's project not kept): the local one.
    if setting::auth::ENABLED.on(p) && setting::auth::TYPE.str(p) == "Supabase" && !supabase(p) && !setting::supabase::ENABLED.on(p) {
        enable_supabase(p);
    }
    setting::local::SERVICES.set(p, true);
    setting::local::NAMESPACE.set(p, project_id_for(namespace));
}

/// A clone of a template: its own Firebase data, apart from the template's Test Live and from other clones.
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

/// The local Firebase project id the app uses (its Firestore data, its Storage bucket).
pub fn project_id(p: &Project) -> String {
    setting::firebase::PROJECT_ID.or(p, "demo-fullapp")
}

// ---------------------------------------------------------------- running it

/// The name the project's local data is kept under (its Firestore project, its Supabase file).
pub fn namespace(p: &Project) -> String {
    if firebase(p) { project_id(p) } else { setting::local::NAMESPACE.or(p, &project_id_for(&p.name)) }
}

// ---------------------------------------------------------------- talking to the local services

/// A request to a local service (the emulators' REST APIs, as their owner: `Authorization: Bearer owner`): its status
/// and its body.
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

// ---------------------------------------------------------------- the Supabase tables

/// The tables the app reads and writes, inferred from its queries and its row actions (the template's schema lives in
/// its author's Supabase project): their columns, typed from the values the app gives them; an `id` and a
/// `created_at` each. An OpenAPI (Swagger 2) document, as Settings › Supabase › Get Schema reads one.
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
    // Tables the project already knows (a schema read before).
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
        // The filters: « column = value » (or !=, <, <=, >, >=), one per line.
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

/// The JSON type of a value an action gives a column: a literal, else the variable's type when it says one.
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

// ---------------------------------------------------------------- the export

/// The packages the local backend's Dart needs.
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

/// `lib/backend/local_backend.dart`: where the app finds the local services (the ports FullApp chose, read from
/// `fullapp_backend.json` on the web), connecting Firebase to the emulators, and the simulated services.
pub fn dart_file(p: &Project) -> Option<crate::export::codegen::CodeFile> {
    if !any(p) {
        return None;
    }
    let (fb, sb) = (firebase(p), supabase(p));
    let firestore = fb && uses_firestore(p);
    let storage = fb && uses_storage(p);
    let mut t = String::from("// FullApp's local backend: the services this app runs on while it has no Firebase or Supabase project of its\n// own (Settings › Firebase / Supabase connect one). The ports are FullApp's, read from fullapp_backend.json on the web.\nimport 'dart:async';\n");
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

/// The simulated services of [`dart_file`]: a purchase confirmed in a dialog, a notification shown in the app.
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

/// What `main()` runs first for the local backend (after `ensureInitialized()`): the ports read.
pub fn main_load(p: &Project) -> Option<(&'static str, &'static str)> {
    (firebase(p) || supabase(p)).then_some(("import 'backend/local_backend.dart';\n", "  await LocalBackend.load();\n"))
}
