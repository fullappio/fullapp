use crate::export::codegen::CodeFile;
use crate::core::model::Project;
use crate::core::project_setting::firebase;
use std::collections::BTreeMap;

pub const PLATFORMS: [&str; 3] = ["android", "ios", "web"];
pub const ANDROID_PROVIDERS: [&str; 2] = ["Play Integrity", "Debug"];
pub const IOS_PROVIDERS: [&str; 4] = ["Device Check", "Attestation", "Attestation with Device Check Fallback", "Debug"];
pub const REGIONS: [&str; 23] = ["asia-east1", "asia-east2", "asia-northeast1", "asia-northeast2", "asia-northeast3", "asia-southeast1", "asia-southeast2", "asia-south1", "australia-southeast1", "europe-central2", "europe-west1", "europe-west2", "europe-west3", "europe-west6", "northamerica-northeast1", "southamerica-east1", "us-central1", "us-east1", "us-east4", "us-west1", "us-west2", "us-west3", "us-west4"];

pub fn options(p: &Project) -> BTreeMap<String, BTreeMap<String, String>> {
    firebase::OPTIONS.load(p)
}

pub fn set_options(p: &mut Project, platform: &str, fields: BTreeMap<String, String>) {
    if crate::run::local_backend::firebase(p) && !fields.is_empty() {
        crate::run::local_backend::detach_firebase(p);
    }
    let mut all = options(p);
    if fields.is_empty() { all.remove(platform); } else { all.insert(platform.into(), fields); }
    firebase::OPTIONS.store(p, &all);
    if let Some(id) = all.values().find_map(|f| f.get("projectId")).filter(|id| !id.is_empty()) {
        if firebase::PROJECT_ID.is_blank(p) { firebase::PROJECT_ID.set(p, id.clone()); }
    }
    if let Some(bucket) = all.values().find_map(|f| f.get("storageBucket")).filter(|b| !b.trim().is_empty()) {
        if firebase::STORAGE_BUCKET.is_blank(p) { firebase::STORAGE_BUCKET.set(p, bucket.clone()); }
    }
}

pub fn complete(f: &BTreeMap<String, String>) -> bool {
    ["apiKey", "appId", "projectId", "messagingSenderId"].iter().all(|k| f.get(*k).is_some_and(|v| !v.trim().is_empty()))
}

/// Un projet Firebase est relié : son ID et les options complètes d'au moins une plateforme.
pub fn connected(p: &Project) -> bool {
    !firebase::PROJECT_ID.is_blank(p) && options(p).values().any(complete)
}

/// L'interrupteur de Réglages › Backend › Firebase. Un projet relié avant
/// l'interrupteur (sans valeur gardée) compte comme allumé, comme le backend local.
pub fn enabled(p: &Project) -> bool {
    firebase::ENABLED.on_or(p, connected(p)) || crate::run::local_backend::firebase(p)
}

/// La seule condition de tout le code Firebase exporté (actions Firestore,
/// requêtes des widgets, Auth, Storage, Analytics, push, Cloud Functions,
/// `Firebase.initializeApp`) : Firebase allumé et relié à un projet.
pub fn ready(p: &Project) -> bool {
    enabled(p) && connected(p)
}

/// Le bucket Cloud Storage du projet : celui gardé, sinon celui des options.
pub fn storage_bucket(p: &Project) -> String {
    let kept = firebase::STORAGE_BUCKET.get(p).trim().to_string();
    if !kept.is_empty() { return kept; }
    options(p).values().find_map(|f| f.get("storageBucket").filter(|b| !b.trim().is_empty()).cloned()).unwrap_or_default()
}

/// Oublie le projet relié (avant d'en relier un autre) : le backend local
/// laisse sa place, l'ID, le nom, le bucket, les fichiers et les options sont effacés.
pub fn forget_connection(p: &mut Project) {
    crate::run::local_backend::detach_firebase(p);
    for key in [&firebase::PROJECT_ID, &firebase::PROJECT_NAME, &firebase::STORAGE_BUCKET, &firebase::ANDROID_CONFIG, &firebase::ANDROID_JSON, &firebase::IOS_CONFIG, &firebase::IOS_PLIST] { key.clear(p); }
    firebase::OPTIONS.clear(p);
}

pub fn disconnect(p: &mut Project) {
    forget_connection(p);
    crate::core::project_setting::local::FIREBASE.clear(p);
    crate::core::project_setting::local::FIREBASE_REFS.clear(p);
}

/// Un projet relié pour les tests : interrupteur allumé, ID, bucket et options
/// des trois plateformes (valeurs factices).
#[cfg(any(test, feature = "test-support"))]
pub fn connect_for_tests(p: &mut Project, project_id: &str) {
    firebase::ENABLED.set(p, true);
    firebase::PROJECT_ID.set(p, project_id);
    firebase::STORAGE_BUCKET.set(p, format!("{project_id}.firebasestorage.app"));
    let mut all = BTreeMap::new();
    for (platform, app) in [("android", "android:1a2b"), ("ios", "ios:3c4d"), ("web", "web:5e6f")] {
        let mut f = BTreeMap::new();
        f.insert("apiKey".to_string(), format!("AIzaTest{}", platform.to_uppercase()));
        f.insert("appId".to_string(), format!("1:123456789012:{app}"));
        f.insert("messagingSenderId".to_string(), "123456789012".to_string());
        f.insert("projectId".to_string(), project_id.to_string());
        f.insert("storageBucket".to_string(), format!("{project_id}.firebasestorage.app"));
        if platform == "web" { f.insert("authDomain".to_string(), format!("{project_id}.firebaseapp.com")); }
        if platform == "ios" { f.insert("iosBundleId".to_string(), crate::core::model::bundle_id(p)); }
        all.insert(platform.to_string(), f);
    }
    firebase::OPTIONS.store(p, &all);
}

pub fn parse_google_services(text: &str, package: &str) -> Result<BTreeMap<String, String>, String> {
    let v: serde_json::Value = serde_json::from_str(text).map_err(|e| format!("Not a google-services.json file: {e}"))?;
    let info = v.get("project_info").ok_or("Not a google-services.json file: no project_info.")?;
    let clients = v.get("client").and_then(|c| c.as_array()).ok_or("Not a google-services.json file: no client.")?;
    let client = clients.iter().find(|c| c.pointer("/client_info/android_client_info/package_name").and_then(|n| n.as_str()) == Some(package))
        .or_else(|| clients.first()).ok_or("This google-services.json file has no Android app.")?;
    let s = |v: Option<&serde_json::Value>| v.and_then(|v| v.as_str()).unwrap_or("").to_string();
    let mut f = BTreeMap::new();
    f.insert("apiKey".into(), s(client.pointer("/api_key/0/current_key")));
    f.insert("appId".into(), s(client.pointer("/client_info/mobilesdk_app_id")));
    f.insert("messagingSenderId".into(), s(info.get("project_number")));
    f.insert("projectId".into(), s(info.get("project_id")));
    f.insert("storageBucket".into(), s(info.get("storage_bucket")));
    f.retain(|_, v| !v.is_empty());
    if !complete(&f) { return Err("This google-services.json file misses the API key, the app id or the project.".into()); }
    Ok(f)
}

pub fn parse_service_plist(text: &str) -> Result<BTreeMap<String, String>, String> {
    let mut keys = BTreeMap::new();
    let mut rest = text;
    while let Some(i) = rest.find("<key>") {
        let after = &rest[i + 5..];
        let Some(end) = after.find("</key>") else { break };
        let key = after[..end].trim().to_string();
        let tail = &after[end + 6..];
        if let (Some(a), Some(b)) = (tail.find("<string>"), tail.find("</string>")) {
            let next_key = tail.find("<key>").unwrap_or(usize::MAX);
            if a < next_key && a < b { keys.insert(key, tail[a + 8..b].trim().to_string()); }
        }
        rest = tail;
    }
    if keys.is_empty() { return Err("Not a GoogleService-Info.plist file.".into()); }
    let mut f = BTreeMap::new();
    for (from, to) in [("API_KEY", "apiKey"), ("GOOGLE_APP_ID", "appId"), ("GCM_SENDER_ID", "messagingSenderId"), ("PROJECT_ID", "projectId"),
        ("STORAGE_BUCKET", "storageBucket"), ("BUNDLE_ID", "iosBundleId"), ("CLIENT_ID", "iosClientId")] {
        if let Some(v) = keys.get(from).filter(|v| !v.is_empty()) { f.insert(to.to_string(), v.clone()); }
    }
    if !complete(&f) { return Err("This GoogleService-Info.plist file misses the API key, the app id or the project.".into()); }
    Ok(f)
}

pub fn parse_web_config(text: &str) -> Result<BTreeMap<String, String>, String> {
    let mut f = BTreeMap::new();
    for key in ["apiKey", "authDomain", "projectId", "storageBucket", "messagingSenderId", "appId", "measurementId"] {
        let mut search = text;
        while let Some(i) = search.find(key) {
            let after = &search[i + key.len()..];
            let after = after.trim_start_matches(['"', '\'']).trim_start();
            if let Some(after) = after.strip_prefix(':') {
                let after = after.trim_start();
                if let Some(q) = after.chars().next().filter(|c| *c == '"' || *c == '\'') {
                    if let Some(end) = after[1..].find(q) { f.insert(key.to_string(), after[1..1 + end].to_string()); break; }
                }
            }
            search = &search[i + key.len()..];
        }
    }
    if !complete(&f) { return Err("Paste the firebaseConfig object from the Firebase console (apiKey, appId, projectId, messagingSenderId…).".into()); }
    Ok(f)
}

pub fn database_id_valid(s: &str) -> bool {
    let s = s.trim();
    s.is_empty() || s == "(default)" || (s.len() >= 4 && s.len() <= 63 && s.starts_with(|c: char| c.is_ascii_lowercase())
        && !s.ends_with('-') && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'))
}

pub fn site_key_valid(s: &str) -> bool {
    let s = s.trim();
    s.is_empty() || (s.len() == 40 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
}

pub fn parameter_name(s: &str) -> String { s.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').collect() }

pub fn typed_value(ty: crate::core::model::VarType, s: &str) -> String {
    use crate::core::model::VarType::*;
    match ty {
        Integer | Double => {
            let mut out = std::string::String::new();
            for c in s.chars() {
                if c.is_ascii_digit() || (c == '-' && out.is_empty()) || (ty == Double && c == '.' && !out.contains('.')) { out.push(c); }
            }
            out
        }
        Boolean => if s == "true" { "true".into() } else { "false".into() },
        _ => s.to_string(),
    }
}

pub fn database_id(p: &Project) -> Option<String> {
    let id = firebase::DATABASE_ID.str(p).trim().to_string();
    (!id.is_empty() && id != "(default)" && database_id_valid(&id)).then_some(id)
}

/// `main` initialise Firebase (avec les options du projet) dès que Firebase
/// est prêt : toute app qui utilise Firebase l'initialise.
pub fn initializes(p: &Project) -> bool {
    ready(p)
}

pub fn packages(p: &Project) -> Vec<(&'static str, &'static str, &'static str)> {
    let mut v = vec![];
    if !initializes(p) { return v; }
    v.push(("firebase_core", "4.15.2", "Firebase"));
    if firebase::APP_CHECK.on(p) { v.push(("firebase_app_check", "0.4.9", "Firebase App Check")); }
    if firebase::CRASHLYTICS.on(p) { v.push(("firebase_crashlytics", "5.4.1", "Firebase Crashlytics")); }
    if firebase::PERF.on(p) { v.push(("firebase_performance", "0.11.7", "Firebase Performance Monitoring")); }
    if crate::setting::app_setting::push::enabled(p) || crate::setting::app_setting::push::fcm_bridge_active(p) {
        v.push(("firebase_messaging", "16.7.1", "Push Notifications"));
    }
    v
}

pub fn dart(s: &str) -> String { crate::export::codegen::state_literal(crate::core::model::VarType::String, s) }

pub fn options_file(p: &Project) -> Option<CodeFile> {
    if !ready(p) { return None; }
    let all = options(p);
    let mut t = String::from("// The Firebase project's options, from its google-services.json, GoogleService-Info.plist and web config.\nimport 'package:firebase_core/firebase_core.dart' show FirebaseOptions;\nimport 'package:flutter/foundation.dart' show defaultTargetPlatform, kIsWeb, TargetPlatform;\n\nclass DefaultFirebaseOptions {\n  static FirebaseOptions get currentPlatform {\n");
    let has = |k: &str| all.get(k).is_some_and(complete);
    let unsupported = |name: &str| format!("throw UnsupportedError('DefaultFirebaseOptions have not been configured for {name}.')");
    t.push_str(&format!("    if (kIsWeb) {{\n      {};\n    }}\n", if has("web") { "return web".to_string() } else { unsupported("web") }));
    t.push_str("    switch (defaultTargetPlatform) {\n");
    t.push_str(&format!("      case TargetPlatform.android:\n        {};\n", if has("android") { "return android".to_string() } else { unsupported("android") }));
    t.push_str(&format!("      case TargetPlatform.iOS:\n        {};\n", if has("ios") { "return ios".to_string() } else { unsupported("ios") }));
    t.push_str(&format!("      default:\n        {};\n    }}\n  }}\n", unsupported("this platform")));
    for platform in PLATFORMS {
        let Some(f) = all.get(platform).filter(|f| complete(f)) else { continue };
        t.push_str(&format!("\n  static const FirebaseOptions {platform} = FirebaseOptions(\n"));
        let order: &[&str] = match platform {
            "web" => &["apiKey", "appId", "messagingSenderId", "projectId", "authDomain", "storageBucket", "measurementId"],
            "ios" => &["apiKey", "appId", "messagingSenderId", "projectId", "storageBucket", "iosClientId", "iosBundleId"],
            _ => &["apiKey", "appId", "messagingSenderId", "projectId", "storageBucket"],
        };
        for k in order {
            if let Some(v) = f.get(*k).filter(|v| !v.is_empty()) { t.push_str(&format!("    {k}: {},\n", dart(v))); }
        }
        t.push_str("  );\n");
    }
    t.push_str("}\n");
    Some(CodeFile { path: "lib/firebase_options.dart".into(), text: t })
}

pub fn main_init(p: &Project) -> Option<(String, String)> {
    if !initializes(p) { return None; }
    let mut imports = String::from("import 'package:firebase_core/firebase_core.dart';\nimport 'package:flutter/foundation.dart';\nimport 'firebase_options.dart';\n");
    let mut body = String::from("  try {\n");
    body.push_str("    await Firebase.initializeApp(options: DefaultFirebaseOptions.currentPlatform);\n");
    if crate::run::local_backend::firebase(p) {
        imports.push_str("import 'backend/local_backend.dart';\n");
        body.push_str("    await LocalBackend.connectFirebase();\n");
    }
    if firebase::APP_CHECK.on(p) && !crate::run::local_backend::firebase(p) {
        imports.push_str("import 'package:firebase_app_check/firebase_app_check.dart';\n");
        let token = firebase::APP_CHECK_DEBUG_TOKEN.str(p).trim().to_string();
        let debug = |class: &str| if token.is_empty() { format!("{class}()") } else { format!("{class}(debugToken: {})", dart(&token)) };
        let v3 = firebase::RECAPTCHA_V3.str(p).trim().to_string();
        let enterprise = firebase::RECAPTCHA_ENTERPRISE.str(p).trim().to_string();
        let web = if !v3.is_empty() && site_key_valid(&v3) { Some(format!("ReCaptchaV3Provider({})", dart(&v3))) }
            else if !enterprise.is_empty() && site_key_valid(&enterprise) { Some(format!("ReCaptchaEnterpriseProvider({})", dart(&enterprise))) } else { None };
        let web = match (web, token.is_empty()) {
            (Some(w), true) => w,
            (Some(w), false) => format!("kDebugMode ? {} : {w}", debug("WebDebugProvider")),
            (None, false) => debug("WebDebugProvider"),
            (None, true) => String::new(),
        };
        let android = match firebase::ANDROID_PROVIDER.str(p) { "Debug" => format!("const {}", debug("AndroidDebugProvider")), _ => "const AndroidPlayIntegrityProvider()".into() };
        let apple = match firebase::IOS_PROVIDER.str(p) {
            "Attestation" => "const AppleAppAttestProvider()".to_string(),
            "Attestation with Device Check Fallback" => "const AppleAppAttestWithDeviceCheckFallbackProvider()".to_string(),
            "Debug" => format!("const {}", debug("AppleDebugProvider")),
            _ => "const AppleDeviceCheckProvider()".to_string(),
        };
        let mut activate = String::from("await FirebaseAppCheck.instance.activate(\n");
        if !web.is_empty() { activate.push_str(&format!("  providerWeb: {web},\n")); }
        activate.push_str(&format!("  providerAndroid: {android},\n  providerApple: {apple},\n);\n"));
        let indent = |s: &str, n: usize| s.lines().map(|l| format!("{}{l}\n", " ".repeat(n))).collect::<String>();
        if web.is_empty() { body.push_str(&format!("    if (!kIsWeb) {{\n{}    }}\n", indent(&activate, 6))); } else { body.push_str(&indent(&activate, 4)); }
    }
    if firebase::CRASHLYTICS.on(p) {
        imports.push_str("import 'package:firebase_crashlytics/firebase_crashlytics.dart';\n");
        body.push_str("    if (!kIsWeb) {\n      FlutterError.onError = FirebaseCrashlytics.instance.recordFlutterFatalError;\n      PlatformDispatcher.instance.onError = (error, stack) {\n        FirebaseCrashlytics.instance.recordError(error, stack, fatal: true);\n        return true;\n      };\n    }\n");
    }
    if firebase::PERF.on(p) {
        imports.push_str("import 'package:firebase_performance/firebase_performance.dart';\n");
        body.push_str("    await FirebasePerformance.instance.setPerformanceCollectionEnabled(true);\n");
    }
    body.push_str("  } catch (error) {\n    debugPrint('Firebase initialization failed: $error');\n  }\n");
    Some((imports, body))
}

pub fn files(p: &Project) -> Vec<CodeFile> {
    if !ready(p) { return vec![]; }
    let mut v: Vec<CodeFile> = options_file(p).into_iter().collect();
    let android = firebase::ANDROID_JSON.get(p);
    if !android.trim().is_empty() { v.push(CodeFile { path: "android/app/google-services.json".into(), text: android }); }
    let ios = firebase::IOS_PLIST.get(p);
    if !ios.trim().is_empty() { v.push(CodeFile { path: "ios/Runner/GoogleService-Info.plist".into(), text: ios }); }
    v
}

pub fn finish(p: &Project, files: &mut [CodeFile]) {
    let Some(id) = database_id(p) else { return };
    let instance = format!("FirebaseFirestore.instanceFor(app: Firebase.app(), databaseId: {})", dart(&id));
    for f in files.iter_mut().filter(|f| f.path.ends_with(".dart") && f.text.contains("FirebaseFirestore.instance")) {
        f.text = f.text.replace("FirebaseFirestore.instanceFor(", "\u{0}FOR(").replace("FirebaseFirestore.instance", &instance).replace("\u{0}FOR(", "FirebaseFirestore.instanceFor(");
        if !f.text.contains("package:firebase_core/firebase_core.dart") {
            f.text.insert_str(0, "import 'package:firebase_core/firebase_core.dart';\n");
        }
    }
}

/// Le projet de test Firebase (`golden/project/firebase_actions.json`) : relié à
/// un projet factice, Firebase Auth, push, une liste de la collection `items`
/// (Query Collection), un texte lu par Document from Reference, et un bouton
/// par action Firebase (Firestore, Auth, Storage, Analytics, push, Cloud Functions).
#[cfg(any(test, feature = "test-support"))]
pub fn test_project() -> Project {
    use crate::core::bindings::{Binding, Source, Input};
    use crate::core::model::*;
    use crate::core::project_setting as setting;
    use crate::editor::property::inspector::{BackendQuery, QueryKind};
    let mut p = Project::blank("Firebase Actions");
    connect_for_tests(&mut p, "fullapp-firebase-demo");
    for (key, value) in [
        (setting::auth::ENABLED.key(), "true"),
        (&setting::auth::TYPE, "Firebase Auth"),
        (&setting::auth::USERS_COLLECTION, "users"),
        (setting::push::ENABLED.key(), "true"),
    ] {
        key.set(&mut p, value);
    }
    p.collections.push(DataType { name: "users".into(), fields: vec![Variable::new("display_name", VarType::String, "")], folder: String::new() });
    p.collections.push(DataType { name: "items".into(), fields: vec![Variable::new("name", VarType::String, ""), Variable::new("count", VarType::Integer, "0"), Variable::new("owner", VarType::DocumentReference, "")], folder: String::new() });
    let int = |name: &str| crate::editor::code::custom::Parameter { name: name.into(), ty: "int".into(), is_list: false, nullable: false };
    let mut cloud = crate::editor::code::custom::new_file(&p, "Cloud Functions");
    cloud.name = "addNumbers".into();
    cloud.parameters = vec![int("a"), int("b")];
    cloud.return_type = "int".into();
    crate::editor::code::custom::update_signature(&mut cloud);
    p.custom_code.push(cloud);
    let call = |kind: &str, params: &[(&str, &str)], output: Option<&str>| {
        let mut c = crate::action::new_call(crate::action::def(kind).unwrap());
        for (k, v) in params { c.params.insert((*k).into(), (*v).into()); }
        if let Some(o) = output { c.output = o.into(); }
        Action::Do(c)
    };
    let with_id = |kind: Kind, id: u64| { let mut n = Node::new(kind); n.id = id; n };
    let button = |id: u64, label: &str, actions: Vec<Action>| {
        let mut b = with_id(Kind::Button, id);
        *b.props.text_mut() = label.into();
        b.flows.push(ActionFlow { trigger: Trigger::OnTap, actions });
        b
    };
    let home = p.pages[0].id;
    let mut list = with_id(Kind::ListView, 9705);
    list.inspector.backend = Some(BackendQuery { kind: QueryKind::Collection, source: "items".into(), limit: 20, ..Default::default() });
    list.children.push(Node::new(Kind::Text));
    let mut selected = with_id(Kind::Text, 9706);
    let mut reference = Binding::new(Source::PageState, "selectedItem");
    reference.page = Some(home);
    selected.inspector.backend = Some(BackendQuery { kind: QueryKind::Document, source: "items".into(), single: true, reference: Input { ty: VarType::DocumentReference, value: String::new(), variable: Some(Box::new(reference)) }, ..Default::default() });
    let page = &mut p.pages[0];
    page.state.push(Variable::new("selectedItem", VarType::DocumentReference, ""));
    page.state.push(Variable::new("fileUrl", VarType::String, ""));
    page.root.children = vec![
        with_id(Kind::Signature, 9701), list, selected,
        button(9711, "Firestore", vec![
            call("create_document", &[("collection", "items"), ("fields", "name: Apple\ncount: 3\nowner: {{selectedItem}}")], Some("createdItem")),
            call("read_document", &[("document", "{{createdItem.reference}}"), ("collection", "items")], Some("readItem")),
            call("update_document", &[("document", "{{createdItem.reference}}"), ("collection", "items"), ("fields", "count: 4")], None),
            call("query_collection", &[("collection", "items"), ("filter", "count > 2"), ("limit", "5")], Some("bigItems")),
            call("delete_document", &[("document", "{{createdItem.reference}}")], None),
        ]),
        button(9712, "Sign in", vec![
            call("create_account", &[("email", "ada@example.com"), ("password", "secret12"), ("confirm", "secret12")], None),
            call("login", &[("email", "ada@example.com"), ("password", "secret12"), ("then", &home.to_string())], None),
            call("send_email_verification", &[], None),
            call("update_email", &[("email", "ada2@example.com")], None),
            call("update_password", &[("password", "secret34")], None),
            call("reset_password", &[("email", "ada2@example.com")], None),
            call("logout", &[("then", &home.to_string())], None),
        ]),
        button(9713, "Phone", vec![
            call("phone_sign_in", &[("phone", "+33600000000"), ("verify_page", &home.to_string())], None),
            call("verify_sms_code", &[("code", "123456"), ("then", &home.to_string())], None),
            call("delete_user", &[], None),
        ]),
        button(9714, "Storage", vec![
            call("upload_save_media", &[], None),
            call("upload_signature", &[("widget", "9701")], None),
            call("delete_data", &[("destination", "Firebase Storage"), ("url", "{{fileUrl}}")], None),
        ]),
        button(9715, "Analytics and push", vec![
            call("firebase_analytics", &[("event", "button_clicked")], None),
            call("trigger_push_notification", &[("title", "Hello"), ("message", "World"), ("page", &home.to_string())], None),
        ]),
        button(9716, "Functions", vec![
            call("cloud_function_call", &[("name", "addNumbers"), ("arg:a", "1"), ("arg:b", "2")], Some("sum")),
        ]),
    ];
    p
}

#[cfg(test)]
mod test_project_tests {
    use super::*;

    pub const FILE: &str = "golden/project/firebase_actions.json";

    fn exported(p: &Project) -> Vec<CodeFile> { crate::export::codegen::all_files(p) }

    const FIREBASE_CODE: [&str; 13] = ["firebase_core", "cloud_firestore", "firebase_auth", "firebase_storage", "cloud_functions", "firebase_analytics", "firebase_messaging",
        "FirebaseFirestore", "FirebaseAuth", "Firebase.initializeApp", "FirebaseStorage", "FirebaseFunctions", "firebase_options.dart"];

    #[test]
    fn a_connected_project_exports_every_action_and_initializes_firebase() {
        let p = test_project();
        assert!(ready(&p));
        let files = exported(&p);
        let main = files.iter().find(|f| f.path == "lib/main.dart").unwrap();
        assert!(main.text.contains("await Firebase.initializeApp(options: DefaultFirebaseOptions.currentPlatform);"), "{}", main.text);
        let options = files.iter().find(|f| f.path == "lib/firebase_options.dart").unwrap();
        assert!(options.text.contains("projectId: 'fullapp-firebase-demo'") && options.text.contains("storageBucket: 'fullapp-firebase-demo.firebasestorage.app'"));
        let pubspec = files.iter().find(|f| f.path == "pubspec.yaml").unwrap();
        for package in ["firebase_core:", "cloud_firestore:", "firebase_auth:", "firebase_storage:", "cloud_functions:", "firebase_analytics:"] {
            assert!(pubspec.text.contains(package), "{package} missing from\n{}", pubspec.text);
        }
        let dart: String = files.iter().filter(|f| f.path.ends_with(".dart")).map(|f| f.text.as_str()).collect();
        for used in ["FirebaseFirestore", "FirebaseAuth", "FirebaseStorage", "FirebaseFunctions", "FirebaseAnalytics", ".snapshots()", "sendEmailVerification", "verifyPhoneNumber"] {
            assert!(dart.contains(used), "{used} missing from the exported code");
        }
    }

    #[test]
    fn a_project_with_firebase_off_exports_no_firebase_code() {
        let mut p = test_project();
        firebase::ENABLED.set(&mut p, false);
        assert!(!ready(&p) && connected(&p));
        for f in exported(&p).iter().filter(|f| f.path.ends_with(".dart") || f.path == "pubspec.yaml") {
            for word in FIREBASE_CODE {
                assert!(!f.text.contains(word), "{} contains {word}", f.path);
            }
        }
        let push = |p: &Project| { let mut c = crate::action::new_call(crate::action::def("trigger_push_notification").unwrap()); c.params.insert("title".into(), "Hi".into()); c.params.insert("message".into(), "Yo".into()); crate::action::dart_lines(&c, &crate::export::codegen::Gen::new(p)) };
        assert!(push(&p).is_empty());
        let mut q = test_project();
        forget_connection(&mut q);
        assert!(!ready(&q) && firebase::ENABLED.on(&q));
        assert!(exported(&q).iter().all(|f| !f.text.contains("Firebase.initializeApp")));
    }

    #[test]
    fn a_project_id_alone_is_not_a_connection() {
        let mut p = crate::core::model::Project::blank("Only an ID");
        firebase::ENABLED.set(&mut p, true);
        firebase::PROJECT_ID.set(&mut p, "only-an-id");
        assert!(!connected(&p) && !ready(&p));
        assert!(exported(&p).iter().all(|f| !f.text.contains("Firebase.initializeApp")));
    }

    #[test]
    fn the_golden_project_is_the_test_project() {
        let text = std::fs::read_to_string(crate::repo::root().join(FILE)).unwrap();
        let golden = crate::core::model::project_from_json(&text).unwrap();
        let sample = test_project();
        assert_eq!(golden.settings, sample.settings);
        // Les ID des pages sont neufs à chaque projet : on compare les actions, leurs paramètres et leurs sorties.
        let actions = |n: &crate::core::model::Node| n.flows.iter().flat_map(|f| f.actions.iter()).map(|a| match a {
            crate::core::model::Action::Do(c) => format!("{} {:?} {}", c.kind, c.params.keys().collect::<Vec<_>>(), c.output),
            other => format!("{other:?}"),
        }).collect::<Vec<_>>();
        let shape = |p: &Project| p.pages[0].root.children.iter().map(|n| (n.id, n.kind, actions(n), n.inspector.backend.as_ref().map(|q| (q.kind, q.source.clone())))).collect::<Vec<_>>();
        assert_eq!(shape(&golden), shape(&sample));
    }

    #[test]
    #[ignore = "writes golden/project/firebase_actions.json"]
    fn write_the_firebase_test_project() {
        std::fs::write(crate::repo::root().join(FILE), crate::core::model::project_to_json(&test_project())).unwrap();
    }
}

#[cfg(test)]
mod disconnect_tests {
    use super::*;

    #[test]
    fn a_google_setup_without_file_paths_counts_as_connected() {
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        let text = r#"{"project_info":{"project_number":"123456789012","project_id":"demo-connect","storage_bucket":"demo-connect.appspot.com"},
          "client":[{"client_info":{"mobilesdk_app_id":"1:123456789012:android:abc","android_client_info":{"package_name":"com.mycompany.mytesta"}},
          "api_key":[{"current_key":"AIzaAndroid"}]}],"configuration_version":"1"}"#;
        set_options(&mut p, "android", parse_google_services(text, "com.mycompany.mytesta").unwrap());
        assert!(firebase::ANDROID_CONFIG.is_blank(&p) && firebase::IOS_CONFIG.is_blank(&p));
        assert!(connected(&p));
        assert!(crate::setting::app_setting::auth::firebase_files(&p));
    }

    #[test]
    fn disconnecting_removes_the_firebase_project_and_keeps_its_features() {
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        crate::run::local_backend::enable_firebase(&mut p, "demo-mytesta");
        firebase::ANDROID_CONFIG.set(&mut p, "/tmp/google-services.json");
        firebase::CRASHLYTICS.set(&mut p, true);
        assert!(connected(&p) && crate::run::local_backend::firebase(&p));
        disconnect(&mut p);
        assert!(!connected(&p) && !crate::run::local_backend::firebase(&p));
        assert!(firebase::PROJECT_ID.is_blank(&p) && firebase::ANDROID_CONFIG.is_blank(&p) && options(&p).is_empty());
        assert!(firebase::CRASHLYTICS.on(&p));
    }
}
