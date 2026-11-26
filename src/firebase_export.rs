//! What the Firebase settings (PROJECT SETUP > Firebase) change in the exported Flutter app:
//! - `lib/firebase_options.dart` (FlutterFire's `DefaultFirebaseOptions`) from the project's Firebase options, read
//!   from its `google-services.json`, `GoogleService-Info.plist` and web config (the setup wizard's second step);
//!   the two native files themselves under `android/app/` and `ios/Runner/`;
//! - `main()` initialising Firebase with those options, then App Check (its web, Android and Apple providers, the
//!   debug token), Crashlytics (Flutter and platform errors) and Performance Monitoring;
//! - a Firestore Database ID other than `(default)`: every `FirebaseFirestore.instance` reads that database;
//! - the packages (`firebase_core`, `firebase_app_check`, `firebase_crashlytics`, `firebase_performance`).
//! Remote Config's parameters and their defaults are written by `variable_sources::export_file`.
use crate::codegen::CodeFile;
use crate::model::Project;
use crate::settings::get;
use std::collections::BTreeMap;

pub const PLATFORMS: [&str; 3] = ["android", "ios", "web"];
pub const ANDROID_PROVIDERS: [&str; 2] = ["Play Integrity", "Debug"];
pub const IOS_PROVIDERS: [&str; 4] = ["Device Check", "Attestation", "Attestation with Device Check Fallback", "Debug"];
/// The Cloud Functions regions the original lists after « [Default] ».
pub const REGIONS: [&str; 23] = ["asia-east1", "asia-east2", "asia-northeast1", "asia-northeast2", "asia-northeast3", "asia-southeast1", "asia-southeast2", "asia-south1", "australia-southeast1", "europe-central2", "europe-west1", "europe-west2", "europe-west3", "europe-west6", "northamerica-northeast1", "southamerica-east1", "us-central1", "us-east1", "us-east4", "us-west1", "us-west2", "us-west3", "us-west4"];

fn on(p: &Project, key: &str) -> bool { get(p, key, "false") == "true" }

/// The options saved for each platform (`firebase.options`: platform → field → value).
pub fn options(p: &Project) -> BTreeMap<String, BTreeMap<String, String>> {
    serde_json::from_str(&get(p, "firebase.options", "{}")).unwrap_or_default()
}

pub fn set_options(p: &mut Project, platform: &str, fields: BTreeMap<String, String>) {
    // The person's own project: the local backend's options go first (crate::local_backend).
    if crate::local_backend::firebase(p) && !fields.is_empty() {
        crate::local_backend::detach_firebase(p);
    }
    let mut all = options(p);
    if fields.is_empty() { all.remove(platform); } else { all.insert(platform.into(), fields); }
    p.settings.insert("firebase.options".into(), serde_json::to_string(&all).unwrap_or_default());
    if let Some(id) = all.values().find_map(|f| f.get("projectId")).filter(|id| !id.is_empty()) {
        if get(p, "firebase.project_id", "").trim().is_empty() { p.settings.insert("firebase.project_id".into(), id.clone()); }
    }
}

/// A platform whose options can initialise Firebase (an API key, an app id, a project id).
fn complete(f: &BTreeMap<String, String>) -> bool {
    ["apiKey", "appId", "projectId", "messagingSenderId"].iter().all(|k| f.get(*k).is_some_and(|v| !v.trim().is_empty()))
}

/// A Firebase project is connected: its id, and at least one platform's options.
pub fn connected(p: &Project) -> bool {
    !get(p, "firebase.project_id", "").trim().is_empty() && options(p).values().any(complete)
}

/// `google-services.json` → the Android options (the client of the app's package, else the first).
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

/// `GoogleService-Info.plist` → the iOS options.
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

/// The web config the Firebase console shows (`const firebaseConfig = { apiKey: "…", … }`, or its JSON) → the web
/// options.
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

/// A Firestore database id: « (default) », or 4 to 63 lower-case letters, digits and hyphens, starting with a letter
/// and not ending with a hyphen (Firestore's rule). Empty = the default database.
pub fn database_id_valid(s: &str) -> bool {
    let s = s.trim();
    s.is_empty() || s == "(default)" || (s.len() >= 4 && s.len() <= 63 && s.starts_with(|c: char| c.is_ascii_lowercase())
        && !s.ends_with('-') && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'))
}

/// A reCAPTCHA site key: 40 characters of letters, digits, « - » and « _ » (empty: none).
pub fn site_key_valid(s: &str) -> bool {
    let s = s.trim();
    s.is_empty() || (s.len() == 40 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
}

/// A Remote Config parameter name as the original keeps it while typing: letters, digits and « _ » only.
pub fn parameter_name(s: &str) -> String { s.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').collect() }

/// A typed default value kept to its type: an Integer keeps its digits and a leading « - » (« ab-1.5x » → « -15 »),
/// a Double one « . » too.
pub fn typed_value(ty: crate::model::VarType, s: &str) -> String {
    use crate::model::VarType::*;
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

fn database_id(p: &Project) -> Option<String> {
    let id = get(p, "firebase.database_id", "").trim().to_string();
    (!id.is_empty() && id != "(default)" && database_id_valid(&id)).then_some(id)
}

/// Whether the exported app starts Firebase itself in `main()`.
pub fn initializes(p: &Project) -> bool {
    connected(p) || on(p, "firebase.app_check") || on(p, "firebase.crashlytics") || on(p, "firebase.perf")
}

pub fn packages(p: &Project) -> Vec<(&'static str, &'static str, &'static str)> {
    let mut v = vec![];
    if initializes(p) { v.push(("firebase_core", "4.15.2", "Firebase")); }
    // The versions that go with firebase_core 4.15 (pub.dev, 21/11/2026).
    if on(p, "firebase.app_check") { v.push(("firebase_app_check", "0.4.9", "Firebase App Check")); }
    if on(p, "firebase.crashlytics") { v.push(("firebase_crashlytics", "5.4.1", "Firebase Crashlytics")); }
    if on(p, "firebase.perf") { v.push(("firebase_performance", "0.11.7", "Firebase Performance Monitoring")); }
    v
}

fn dart(s: &str) -> String { crate::codegen::state_literal(crate::model::VarType::String, s) }

/// `lib/firebase_options.dart`, as `flutterfire configure` writes it.
pub fn options_file(p: &Project) -> Option<CodeFile> {
    if !connected(p) { return None; }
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

/// The imports `main.dart` needs and the lines `main()` runs after `ensureInitialized()`.
pub fn main_init(p: &Project) -> Option<(String, String)> {
    if !initializes(p) { return None; }
    let mut imports = String::from("import 'package:firebase_core/firebase_core.dart';\nimport 'package:flutter/foundation.dart';\n");
    let options = connected(p);
    if options { imports.push_str("import 'firebase_options.dart';\n"); }
    let mut body = String::from("  try {\n");
    body.push_str(if options { "    await Firebase.initializeApp(options: DefaultFirebaseOptions.currentPlatform);\n" } else { "    await Firebase.initializeApp();\n" });
    // The local backend: Authentication, Firestore and Storage on the emulators FullApp runs (crate::local_backend).
    if crate::local_backend::firebase(p) {
        imports.push_str("import 'backend/local_backend.dart';\n");
        body.push_str("    await LocalBackend.connectFirebase();\n");
    }
    if on(p, "firebase.app_check") && !crate::local_backend::firebase(p) {
        imports.push_str("import 'package:firebase_app_check/firebase_app_check.dart';\n");
        let token = get(p, "firebase.app_check_debug_token", "").trim().to_string();
        let debug = |class: &str| if token.is_empty() { format!("{class}()") } else { format!("{class}(debugToken: {})", dart(&token)) };
        let v3 = get(p, "firebase.recaptcha_v3", "").trim().to_string();
        let enterprise = get(p, "firebase.recaptcha_enterprise", "").trim().to_string();
        let web = if !v3.is_empty() && site_key_valid(&v3) { Some(format!("ReCaptchaV3Provider({})", dart(&v3))) }
            else if !enterprise.is_empty() && site_key_valid(&enterprise) { Some(format!("ReCaptchaEnterpriseProvider({})", dart(&enterprise))) } else { None };
        let web = match (web, token.is_empty()) {
            (Some(w), true) => w,
            (Some(w), false) => format!("kDebugMode ? {} : {w}", debug("WebDebugProvider")),
            (None, false) => debug("WebDebugProvider"),
            (None, true) => String::new(),
        };
        // The Android and Apple debug providers have constant constructors (prefer_const_constructors).
        let android = match get(p, "firebase.android_provider", "Play Integrity").as_str() { "Debug" => format!("const {}", debug("AndroidDebugProvider")), _ => "const AndroidPlayIntegrityProvider()".into() };
        let apple = match get(p, "firebase.ios_provider", "Device Check").as_str() {
            "Attestation" => "const AppleAppAttestProvider()".to_string(),
            "Attestation with Device Check Fallback" => "const AppleAppAttestWithDeviceCheckFallbackProvider()".to_string(),
            "Debug" => format!("const {}", debug("AppleDebugProvider")),
            _ => "const AppleDeviceCheckProvider()".to_string(),
        };
        // On the web App Check needs a reCAPTCHA key (or the debug token): without one it isn't activated there.
        let mut activate = String::from("await FirebaseAppCheck.instance.activate(\n");
        if !web.is_empty() { activate.push_str(&format!("  providerWeb: {web},\n")); }
        activate.push_str(&format!("  providerAndroid: {android},\n  providerApple: {apple},\n);\n"));
        let indent = |s: &str, n: usize| s.lines().map(|l| format!("{}{l}\n", " ".repeat(n))).collect::<String>();
        if web.is_empty() { body.push_str(&format!("    if (!kIsWeb) {{\n{}    }}\n", indent(&activate, 6))); } else { body.push_str(&indent(&activate, 4)); }
    }
    if on(p, "firebase.crashlytics") {
        imports.push_str("import 'package:firebase_crashlytics/firebase_crashlytics.dart';\n");
        // Crashlytics has no web SDK: on Android and iOS the Flutter framework's and the platform's errors go to it.
        body.push_str("    if (!kIsWeb) {\n      FlutterError.onError = FirebaseCrashlytics.instance.recordFlutterFatalError;\n      PlatformDispatcher.instance.onError = (error, stack) {\n        FirebaseCrashlytics.instance.recordError(error, stack, fatal: true);\n        return true;\n      };\n    }\n");
    }
    if on(p, "firebase.perf") {
        imports.push_str("import 'package:firebase_performance/firebase_performance.dart';\n");
        body.push_str("    await FirebasePerformance.instance.setPerformanceCollectionEnabled(true);\n");
    }
    body.push_str("  } catch (error) {\n    debugPrint('Firebase initialization failed: $error');\n  }\n");
    Some((imports, body))
}

/// The files the Firebase settings add to the export.
pub fn files(p: &Project) -> Vec<CodeFile> {
    let mut v: Vec<CodeFile> = options_file(p).into_iter().collect();
    let android = get(p, "firebase.android_json", "");
    if !android.trim().is_empty() { v.push(CodeFile { path: "android/app/google-services.json".into(), text: android }); }
    let ios = get(p, "firebase.ios_plist", "");
    if !ios.trim().is_empty() { v.push(CodeFile { path: "ios/Runner/GoogleService-Info.plist".into(), text: ios }); }
    v
}

/// The passes over the whole export: the Firestore database chosen.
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

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::model::VarType;

    fn project() -> Project { crate::model::project_from_template("Blank", "mytesta") }

    const GOOGLE_SERVICES: &str = r#"{"project_info":{"project_number":"123456789012","project_id":"mytesta-1","storage_bucket":"mytesta-1.appspot.com"},
      "client":[{"client_info":{"mobilesdk_app_id":"1:123456789012:android:abc","android_client_info":{"package_name":"com.mycompany.mytesta"}},
      "api_key":[{"current_key":"AIzaTestAndroidKey"}]}],"configuration_version":"1"}"#;
    const PLIST: &str = "<plist><dict><key>API_KEY</key><string>AIzaTestIosKey</string><key>GCM_SENDER_ID</key><string>123456789012</string><key>PROJECT_ID</key><string>mytesta-1</string><key>STORAGE_BUCKET</key><string>mytesta-1.appspot.com</string><key>GOOGLE_APP_ID</key><string>1:123456789012:ios:def</string><key>BUNDLE_ID</key><string>com.mycompany.mytesta</string><key>IS_ADS_ENABLED</key><false></false></dict></plist>";

    #[test]
    fn config_files_give_the_options_file() {
        let mut p = project();
        assert!(options_file(&p).is_none() && main_init(&p).is_none() && packages(&p).is_empty());
        set_options(&mut p, "android", parse_google_services(GOOGLE_SERVICES, "com.mycompany.mytesta").unwrap());
        set_options(&mut p, "ios", parse_service_plist(PLIST).unwrap());
        set_options(&mut p, "web", parse_web_config("const firebaseConfig = {\n  apiKey: \"AIzaWeb\",\n  authDomain: \"mytesta-1.firebaseapp.com\",\n  projectId: \"mytesta-1\",\n  messagingSenderId: \"123456789012\",\n  appId: \"1:123456789012:web:9\"\n};").unwrap());
        assert_eq!(get(&p, "firebase.project_id", ""), "mytesta-1");
        let back = crate::model::project_from_json(&crate::model::project_to_json(&p)).unwrap();
        let file = options_file(&back).unwrap();
        assert_eq!(file.path, "lib/firebase_options.dart");
        for s in ["class DefaultFirebaseOptions", "static const FirebaseOptions android = FirebaseOptions(", "apiKey: 'AIzaTestAndroidKey'",
            "iosBundleId: 'com.mycompany.mytesta'", "authDomain: 'mytesta-1.firebaseapp.com'", "case TargetPlatform.iOS:\n        return ios;"] {
            assert!(file.text.contains(s), "{s}\n{}", file.text);
        }
        let (imports, body) = main_init(&back).unwrap();
        assert!(imports.contains("import 'firebase_options.dart';") && body.contains("Firebase.initializeApp(options: DefaultFirebaseOptions.currentPlatform)"));
        assert!(parse_google_services("{}", "x").is_err() && parse_service_plist("nope").is_err() && parse_web_config("{}").is_err());
    }

    #[test]
    fn app_check_crashlytics_and_performance_change_main_and_the_packages() {
        let mut p = project();
        for k in ["firebase.app_check", "firebase.crashlytics", "firebase.perf"] { p.settings.insert(k.into(), "true".into()); }
        p.settings.insert("firebase.recaptcha_v3".into(), "6LcAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA1".into());
        p.settings.insert("firebase.android_provider".into(), "Debug".into());
        p.settings.insert("firebase.ios_provider".into(), "Attestation with Device Check Fallback".into());
        p.settings.insert("firebase.app_check_debug_token".into(), "tok-123".into());
        let (imports, body) = main_init(&p).unwrap();
        for s in ["firebase_app_check.dart", "firebase_crashlytics.dart", "firebase_performance.dart"] { assert!(imports.contains(s)); }
        for s in ["providerWeb: kDebugMode ? WebDebugProvider(debugToken: 'tok-123') : ReCaptchaV3Provider('6LcAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA1')",
            "providerAndroid: const AndroidDebugProvider(debugToken: 'tok-123')", "providerApple: const AppleAppAttestWithDeviceCheckFallbackProvider()",
            "FirebaseCrashlytics.instance.recordFlutterFatalError", "setPerformanceCollectionEnabled(true)"] {
            assert!(body.contains(s), "{s}\n{body}");
        }
        let names: Vec<_> = packages(&p).iter().map(|p| p.0).collect();
        assert_eq!(names, ["firebase_core", "firebase_app_check", "firebase_crashlytics", "firebase_performance"]);
        let main = crate::codegen::main_file(&p).text;
        assert!(main.contains("await FirebaseAppCheck.instance.activate(") && main.contains("Firebase.initializeApp()"), "{main}");
        let pubspec = crate::codegen::all_files(&p).into_iter().find(|f| f.path == "pubspec.yaml").unwrap().text;
        assert!(pubspec.contains("firebase_app_check: 0.4.9") && pubspec.contains("firebase_crashlytics: 5.4.1"), "{pubspec}");
        // Without a key on the web, App Check is only activated on Android and iOS.
        p.settings.insert("firebase.recaptcha_v3".into(), String::new());
        p.settings.insert("firebase.app_check_debug_token".into(), String::new());
        let (_, body) = main_init(&p).unwrap();
        assert!(body.contains("if (!kIsWeb) {\n      await FirebaseAppCheck.instance.activate(") && !body.contains("providerWeb"), "{body}");
    }

    #[test]
    fn database_id_and_validations() {
        assert!(database_id_valid("") && database_id_valid("(default)") && database_id_valid("my-db-2"));
        assert!(!database_id_valid("Base Invalide!/é") && !database_id_valid("ab") && !database_id_valid("1db") && !database_id_valid("db-"));
        assert!(site_key_valid("") && site_key_valid("6LcAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA1") && !site_key_valid("<script>!!! pas une clé"));
        assert_eq!(parameter_name("mon param!"), "monparam");
        assert_eq!(typed_value(VarType::Integer, "ab-1.5x"), "-15");
        assert_eq!(typed_value(VarType::Double, "-1.5.2x"), "-1.52");
        let mut p = project();
        let mut files = vec![CodeFile { path: "lib/a.dart".into(), text: "x = FirebaseFirestore.instance.collection('a');".into() }];
        p.settings.insert("firebase.database_id".into(), "Base Invalide!/é".into());
        finish(&p, &mut files);
        assert!(!files[0].text.contains("instanceFor"));
        p.settings.insert("firebase.database_id".into(), "my-db".into());
        finish(&p, &mut files);
        assert!(files[0].text.contains("FirebaseFirestore.instanceFor(app: Firebase.app(), databaseId: 'my-db').collection('a')") && files[0].text.starts_with("import 'package:firebase_core/"), "{}", files[0].text);
    }

    /// The project the export check compiles (`flutter analyze` on `fullapp --export … --project` of this file):
    /// every PROJECT SETUP setting of Collaboration, Firebase and Languages set.
    pub fn setup_sample() -> Project {
        let mut p = project();
        set_options(&mut p, "android", parse_google_services(GOOGLE_SERVICES, "com.mycompany.mytesta").unwrap());
        set_options(&mut p, "ios", parse_service_plist(PLIST).unwrap());
        set_options(&mut p, "web", parse_web_config("apiKey: 'AIzaWeb', authDomain: 'mytesta-1.firebaseapp.com', projectId: 'mytesta-1', messagingSenderId: '123456789012', appId: '1:123456789012:web:9'").unwrap());
        p.settings.insert("firebase.android_json".into(), GOOGLE_SERVICES.into());
        p.settings.insert("firebase.ios_plist".into(), PLIST.into());
        for (k, v) in [("firebase.app_check", "true"), ("firebase.crashlytics", "true"), ("firebase.perf", "true"), ("firebase.remote_config", "true"),
            ("firebase.recaptcha_v3", "6LcAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA1"), ("firebase.android_provider", "Debug"), ("firebase.ios_provider", "Attestation"),
            ("firebase.app_check_debug_token", "tok-123"), ("firebase.region", "europe-west1"), ("firebase.database_id", "my-db"),
            ("collab.plan_sharing", "Restricted Team Project"), ("collab.hide_duplicate", "true"), ("lang.persist", "true")] {
            p.settings.insert(k.into(), v.into());
        }
        p.remote_config.push(crate::model::Variable::new("monparam", VarType::Integer, "-15"));
        p.remote_config.push(crate::model::Variable::new("banner", VarType::String, "Hello"));
        crate::collab_page::invite(&mut p, &["test@example.invalid".into()], "Editor");
        crate::languages_page::add_language(&mut p, "fr");
        crate::languages_page::add_language(&mut p, "es");
        crate::languages_page::set_primary(&mut p, "fr");
        let source = crate::localization::sources(&p).into_iter().next().unwrap();
        crate::localization::set_translation(&mut p, &source.key, "es", "Título".into());
        p
    }

    #[test]
    fn the_export_sample_is_written() {
        let p = setup_sample();
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/project-setup-sample.json");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, crate::model::project_to_json(&p)).unwrap();
        let files = crate::codegen::all_files(&p);
        for f in ["lib/firebase_options.dart", "android/app/google-services.json", "ios/Runner/GoogleService-Info.plist"] { assert!(files.iter().any(|x| x.path == f), "{f}"); }
    }
}

