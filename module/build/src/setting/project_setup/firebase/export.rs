//! What the Firebase settings (PROJECT SETUP > Firebase) change in the exported Flutter app:
//! - `lib/firebase_options.dart` (FlutterFire's `DefaultFirebaseOptions`) from the project's Firebase options, read
//!   from its `google-services.json`, `GoogleService-Info.plist` and web config (the setup wizard's second step);
//!   the two native files themselves under `android/app/` and `ios/Runner/`;
//! - `main()` initialising Firebase with those options, then App Check (its web, Android and Apple providers, the
//!   debug token), Crashlytics (Flutter and platform errors) and Performance Monitoring;
//! - a Firestore Database ID other than `(default)`: every `FirebaseFirestore.instance` reads that database;
//! - the packages (`firebase_core`, `firebase_app_check`, `firebase_crashlytics`, `firebase_performance`).
//! Remote Config's parameters and their defaults are written by `variable_sources::export_file`.
pub use fullapp_build_core::setting::project_setup::firebase::export::*;
use crate::export::codegen::CodeFile;
use crate::core::model::Project;
use crate::core::project_setting::firebase;
use std::collections::BTreeMap;

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::core::model::VarType;

    fn project() -> Project { crate::core::model::project_from_template("Blank", "mytesta") }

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
        assert_eq!(firebase::PROJECT_ID.or(&p, ""), "mytesta-1");
        let back = crate::core::model::project_from_json(&crate::core::model::project_to_json(&p)).unwrap();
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
        for k in [firebase::APP_CHECK, firebase::CRASHLYTICS, firebase::PERF] { k.set(&mut p, true); }
        firebase::RECAPTCHA_V3.set(&mut p, "6LcAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA1");
        firebase::ANDROID_PROVIDER.set(&mut p, "Debug");
        firebase::IOS_PROVIDER.set(&mut p, "Attestation with Device Check Fallback");
        firebase::APP_CHECK_DEBUG_TOKEN.set(&mut p, "tok-123");
        let (imports, body) = main_init(&p).unwrap();
        for s in ["firebase_app_check.dart", "firebase_crashlytics.dart", "firebase_performance.dart"] { assert!(imports.contains(s)); }
        for s in ["providerWeb: kDebugMode ? WebDebugProvider(debugToken: 'tok-123') : ReCaptchaV3Provider('6LcAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA1')",
            "providerAndroid: const AndroidDebugProvider(debugToken: 'tok-123')", "providerApple: const AppleAppAttestWithDeviceCheckFallbackProvider()",
            "FirebaseCrashlytics.instance.recordFlutterFatalError", "setPerformanceCollectionEnabled(true)"] {
            assert!(body.contains(s), "{s}\n{body}");
        }
        let names: Vec<_> = packages(&p).iter().map(|p| p.0).collect();
        assert_eq!(names, ["firebase_core", "firebase_app_check", "firebase_crashlytics", "firebase_performance"]);
        let main = crate::export::codegen::main_file(&p).text;
        assert!(main.contains("await FirebaseAppCheck.instance.activate(") && main.contains("Firebase.initializeApp()"), "{main}");
        let pubspec = crate::export::codegen::all_files(&p).into_iter().find(|f| f.path == "pubspec.yaml").unwrap().text;
        assert!(pubspec.contains("firebase_app_check: 0.4.9") && pubspec.contains("firebase_crashlytics: 5.4.1"), "{pubspec}");
        // Without a key on the web, App Check is only activated on Android and iOS.
        firebase::RECAPTCHA_V3.set(&mut p, String::new());
        firebase::APP_CHECK_DEBUG_TOKEN.set(&mut p, String::new());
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
        firebase::DATABASE_ID.set(&mut p, "Base Invalide!/é");
        finish(&p, &mut files);
        assert!(!files[0].text.contains("instanceFor"));
        firebase::DATABASE_ID.set(&mut p, "my-db");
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
        firebase::ANDROID_JSON.set(&mut p, GOOGLE_SERVICES);
        firebase::IOS_PLIST.set(&mut p, PLIST);
        let settings: &[(&crate::core::project_setting::Key, &str)] = &[(&firebase::APP_CHECK, "true"), (&firebase::CRASHLYTICS, "true"), (&firebase::PERF, "true"), (&firebase::REMOTE_CONFIG, "true"),
            (&firebase::RECAPTCHA_V3, "6LcAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA1"), (&firebase::ANDROID_PROVIDER, "Debug"), (&firebase::IOS_PROVIDER, "Attestation"),
            (&firebase::APP_CHECK_DEBUG_TOKEN, "tok-123"), (&firebase::REGION, "europe-west1"), (&firebase::DATABASE_ID, "my-db"),
            (&crate::core::project_setting::collab::PLAN_SHARING, "Restricted Team Project"), (&crate::core::project_setting::collab::HIDE_DUPLICATE, "true"), (&crate::core::project_setting::lang::PERSIST, "true")];
        for (k, v) in settings {
            k.set(&mut p, *v);
        }
        p.remote_config.push(crate::core::model::Variable::new("monparam", VarType::Integer, "-15"));
        p.remote_config.push(crate::core::model::Variable::new("banner", VarType::String, "Hello"));
        crate::setting::project_setup::collab::page::invite(&mut p, &["test@example.invalid".into()], "Editor");
        crate::localization::page::add_language(&mut p, "fr");
        crate::localization::page::add_language(&mut p, "es");
        crate::localization::page::set_primary(&mut p, "fr");
        let source = crate::localization::sources(&p).into_iter().next().unwrap();
        crate::localization::set_translation(&mut p, &source.key, "es", "Título".into());
        p
    }

    #[test]
    fn the_export_sample_is_written() {
        let p = setup_sample();
        let path = crate::repo::root().join("target/project-setup-sample.json");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, crate::core::model::project_to_json(&p)).unwrap();
        let files = crate::export::codegen::all_files(&p);
        for f in ["lib/firebase_options.dart", "android/app/google-services.json", "ios/Runner/GoogleService-Info.plist"] { assert!(files.iter().any(|x| x.path == f), "{f}"); }
    }
}

