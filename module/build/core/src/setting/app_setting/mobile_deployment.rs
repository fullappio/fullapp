use crate::core::model::Project;
use crate::core::project_setting as setting;
use ecolor::Color32;

pub const SUBTITLE_TEXT: &str = "Deploy your app to the App Store and Play Store.";
pub const SOURCE_HELP: &str = "Deploy from the FullApp branch, or from any branch of the GitHub repo connected to this project.";
pub const SOURCE_BANNER: &str = "This project is not connected to a GitHub repo. Connecting one is optional.";
pub const VERSION_HELP: &str = "Leave the build number empty to increment it automatically on each deployment.";
pub const TIP_VERSION: &str = "Specify the version of your app here (e.g. 1.0.3+2). By default, FullApp will automatically increment the build number based on your most recent submission.\nHowever, if you want to also set your own build number you may do so as well.\n\nSetting a version number is optional, but may be required for specific cases.\nIf you are updating an existing app that has not been deployed using FullApp yet, you will want to specify a version number.\nIt may also be useful when troubleshooting deploy errors.";
pub const ASC_HELP: &str = "The API key FullApp uses to upload builds to App Store Connect.";
pub const TIP_ISSUER: &str = "The issuer ID can be found in your App Store Connect account under \"Users and Access\".";
pub const TIP_PRIVATE_KEY: &str = "Once a key has been added to your App Store Connect account, the private key is downloaded as a *.p8 file. Upload this file here.";
pub const TIP_KEY_ID: &str = "The key ID can be found in your App Store Connect account once a key has been added to \"Users and Access\".";
pub const TIP_APP_ID: &str = "The App ID is found under the \"App Information\" tab once you create your App Store app in App Store Connect. It is a 10-digit number.";
pub const PRIVACY_HELP: &str = "Declare why your app uses APIs that Apple requires a reason for.";
pub const PACKAGE_BANNER: &str = "Make sure the package name matches in FullApp and the Google Play Console.";
pub const GPC_HELP: &str = "Where to publish and the service account FullApp uses to upload builds.";
pub const TIP_TRACK: &str = "Publish your app to the selected track.";
pub const TIP_SERVICE_ACCOUNT: &str = "Create a service account, connect it to your Google Play Console, and upload the .json file here.";
pub const TIP_UPLOAD_KEYSTORE: &str = "Turn this on if you already deployed to the Play Store with your own keystore file. Otherwise, we will generate one for you.";
pub const TIP_KEYSTORE_FILE: &str = "Upload the keystore file (.jks or .keystore) you used to sign your app on the Play Store.";
pub const TIP_KEYSTORE_ALIAS: &str = "Enter the alias you used to generate your keystore. If you did not specify an alias, leave as 'mykey'.";
pub const TIP_CHANGES_NOT_SENT: &str = "Turn this on only if your deployment fails with 'Changes cannot be sent for review automatically.'";
pub const TIP_SUBMIT_DRAFT: &str = "Turn this on only if your deployment fails with 'Only releases with status draft may be created on draft app.'";
pub const NO_DEPLOYMENTS: &str = "No deployments yet.";

pub const APP_STORE_DOCS: &str = "https://docs.flutterflow.io/deployment/deploy-to-app-store";
pub const APP_STORE_TUTORIAL: &str = "https://docs.flutterflow.io/deployment/mobile-deployment";
pub const PLAY_STORE_DOCS: &str = "https://docs.flutterflow.io/deployment/deploy-to-play-store";
pub const PLAY_STORE_TUTORIAL: &str = "https://docs.flutterflow.io/deployment/mobile-deployment";
pub const SERVICE_ACCOUNT_DOCS: &str = "https://docs.flutterflow.io/deployment/deploy-to-play-store#service-account";
pub const REASON_DOCS: &str = "https://developer.apple.com/documentation/bundleresources/describing-use-of-required-reason-api";

pub const TRACKS: &[&str] = &["Internal", "Alpha", "Beta", "Production"];

pub struct Api { pub id: &'static str, pub label: &'static str, pub category: &'static str, pub reasons: &'static [&'static str] }
pub const APIS: &[Api] = &[
    Api { id: "file_timestamp", label: "File timestamp APIs", category: "NSPrivacyAccessedAPICategoryFileTimestamp", reasons: &["DDA9.1", "C617.1", "3B52.1", "0A2A.1"] },
    Api { id: "boot_time", label: "System boot time APIs", category: "NSPrivacyAccessedAPICategorySystemBootTime", reasons: &["35F9.1", "8FFB.1", "3D61.1"] },
    Api { id: "disk_space", label: "Disk space APIs", category: "NSPrivacyAccessedAPICategoryDiskSpace", reasons: &["85F4.1", "E174.1", "7D9E.1", "B728.1"] },
    Api { id: "active_keyboard", label: "Active keyboard APIs", category: "NSPrivacyAccessedAPICategoryActiveKeyboards", reasons: &["3EC4.1", "54BD.1"] },
    Api { id: "user_defaults", label: "User defaults APIs", category: "NSPrivacyAccessedAPICategoryUserDefaults", reasons: &["CA92.1", "1C8F.1", "C56D.1", "AC6B.1"] },
];
impl Api {
    pub fn tooltip(&self) -> String { format!("If your app requires \"{}\" enable this and choose the reason.", self.category) }
    pub fn key(&self) -> setting::Flag { setting::privacy::api(self.id) }
    pub fn reason_key(&self) -> setting::Text { setting::privacy::api_reason(self.id) }
}

pub const LINK: Color32 = Color32::from_rgb(0x7F, 0x74, 0xF9);
pub const HINT: Color32 = Color32::from_rgb(0x4F, 0x52, 0x55);
pub const ORANGE: Color32 = Color32::from_rgb(0xEC, 0x8B, 0x23);
pub const GREEN: Color32 = Color32::from_rgb(0x3F, 0xB9, 0x50);
pub const CARD_EDGE: Color32 = Color32::from_rgb(0x1F, 0x22, 0x28);

pub const KEY_ROUND: char = '\u{e4a3}';
pub const SHIELD_CHECK: char = '\u{e1ff}';
pub const HISTORY: char = '\u{e1f5}';
pub const SLIDERS: char = '\u{e29a}';
pub const CIRCLE_DASHED: char = '\u{e4b0}';
pub const CIRCLE_ALERT: char = '\u{e077}';
pub const CIRCLE_CHECK: char = '\u{e226}';
pub const APPLE: char = '\u{f179}';
pub const GOOGLE_PLAY: char = '\u{f3ab}';

pub fn key(p: &Project, field: &setting::Key) -> setting::Key { crate::setting::project_setup::environment::model::connection(p, field) }
pub fn value(p: &Project, field: &setting::Key) -> String { crate::setting::project_setup::environment::model::connection_value(p, field) }
pub fn put(p: &mut Project, field: &setting::Key, v: impl Into<String>) {
    let k = key(p, field);
    let v = v.into();
    if v.is_empty() && field.name() != setting::deploy::KEYSTORE_ALIAS.name() { k.clear(p); } else { k.set(p, v); }
}
pub fn flag(p: &Project, field: &setting::Key) -> bool { value(p, field) == "true" }

pub fn version_valid(s: &str) -> bool {
    let (name, build) = match s.split_once('+') { Some((n, b)) => (n, Some(b)), None => (s, None) };
    let parts: Vec<&str> = name.split('.').collect();
    parts.len() == 3 && parts.iter().all(|p| !p.is_empty() && p.len() <= 9 && p.chars().all(|c| c.is_ascii_digit()))
        && build.is_none_or(|b| !b.is_empty() && b.len() <= 9 && b.chars().all(|c| c.is_ascii_digit()))
}
pub fn app_id_valid(s: &str) -> bool { s.is_empty() || (s.len() == 10 && s.chars().all(|c| c.is_ascii_digit())) }

pub fn pubspec_version(p: &Project) -> String {
    let version = value(p, &setting::deploy::VERSION);
    let version = if version_valid(version.trim()) { version.trim().to_string() } else { "1.0.0".into() };
    let (name, from_version) = match version.split_once('+') { Some((n, b)) => (n.to_string(), Some(b.to_string())), None => (version.clone(), None) };
    let build = value(p, &setting::deploy::BUILD);
    let build = build.trim();
    let build = if !build.is_empty() && build.chars().all(|c| c.is_ascii_digit()) { build.trim_start_matches('0').to_string() } else { String::new() };
    let build = if !build.is_empty() { build } else if value(p, &setting::deploy::BUILD).trim().chars().any(|c| c.is_ascii_digit()) { "0".into() } else { from_version.unwrap_or_else(|| "1".into()) };
    format!("{name}+{build}")
}

pub fn api_on(p: &Project, api: &Api) -> bool { api.key().on(p) }
pub fn api_reason(p: &Project, api: &Api) -> String { api.reason_key().get(p) }
pub fn declared(p: &Project) -> usize { APIS.iter().filter(|a| api_on(p, a)).count() }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Setup { NotSetUp, Incomplete, Ready }
pub fn app_store_setup(p: &Project) -> Setup {
    let filled = [setting::deploy::ASC_ISSUER, setting::deploy::ASC_PRIVATE_KEY, setting::deploy::ASC_KEY_ID, setting::deploy::APP_ID].iter().filter(|f| !value(p, f).trim().is_empty()).count();
    match filled { 0 => Setup::NotSetUp, 4 => Setup::Ready, _ => Setup::Incomplete }
}
pub fn play_setup(p: &Project) -> Setup {
    match (!value(p, &setting::deploy::PLAY_SERVICE_ACCOUNT).is_empty(), !value(p, &setting::deploy::TRACK).is_empty()) {
        (false, _) => Setup::NotSetUp,
        (true, false) => Setup::Incomplete,
        (true, true) => Setup::Ready,
    }
}

pub fn team_id_valid(s: &str) -> bool {
    let s = s.trim();
    s.len() == 10 && s.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
}

/// Apple Developer Team ID: prefers Mobile Deployment App Store (`deploy.team_id`), falls back to Dynamic Links (`dl.team_id`).
pub fn team_id(p: &Project) -> String {
    let direct = value(p, &setting::deploy::TEAM_ID).trim().to_uppercase();
    if !direct.is_empty() { return direct; }
    setting::dl::TEAM_ID.str(p).trim().to_uppercase()
}

/// APNs Key ID: uses dedicated `deploy.apns_key_id` when provided, otherwise reuses App Store Connect `deploy.asc_key_id`.
pub fn apns_key_id(p: &Project) -> String {
    let dedicated = value(p, &setting::deploy::APNS_KEY_ID).trim().to_string();
    if !dedicated.is_empty() { return dedicated; }
    value(p, &setting::deploy::ASC_KEY_ID).trim().to_string()
}

/// APNs .p8 private key file path: uses dedicated `deploy.apns_private_key`, otherwise reuses `deploy.asc_private_key`.
pub fn apns_private_key_path(p: &Project) -> String {
    let dedicated = value(p, &setting::deploy::APNS_PRIVATE_KEY).trim().to_string();
    if !dedicated.is_empty() { return dedicated; }
    value(p, &setting::deploy::ASC_PRIVATE_KEY).trim().to_string()
}

/// Reads the `.p8` private key content from disk for server-side push provisioning (never written into exported app code).
pub fn apns_private_key_pem(p: &Project) -> Option<String> {
    let raw = apns_private_key_path(p);
    if raw.is_empty() { return None; }
    if raw.contains("BEGIN PRIVATE KEY") { return Some(raw); }
    let text = std::fs::read_to_string(&raw).ok()?;
    text.contains("BEGIN PRIVATE KEY").then_some(text)
}

pub fn apns_sandbox(p: &Project) -> bool {
    flag(p, &setting::deploy::APNS_SANDBOX)
}

/// True when App Store Connect credentials AND Apple Team ID are configured on Mobile Deployment App Store.
pub fn app_store_ready(p: &Project) -> bool {
    app_store_setup(p) == Setup::Ready && team_id_valid(&team_id(p))
}

/// True when iOS APNs push credentials (Team ID + Key ID + .p8 key path) are ready for automatic backend push setup.
pub fn apns_ready(p: &Project) -> bool {
    team_id_valid(&team_id(p)) && !apns_key_id(p).is_empty() && !apns_private_key_path(p).is_empty()
}

/// iOS Google OAuth Client ID: reads `deploy.google_ios_client_id`, or falls back to Firebase's iOS `iosClientId` when connected.
pub fn google_ios_client_id(p: &Project) -> String {
    let direct = value(p, &setting::deploy::GOOGLE_IOS_CLIENT_ID).trim().to_string();
    if !direct.is_empty() { return direct; }
    crate::setting::project_setup::firebase::export::options(p)
        .get("ios")
        .and_then(|ios| ios.get("iosClientId"))
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

/// Computes the reversed Google Client ID URL scheme (`com.googleusercontent.apps.<id>`) for iOS `Info.plist`.
pub fn reversed_google_client_id(p: &Project) -> Option<String> {
    let raw = google_ios_client_id(p);
    if raw.is_empty() { return None; }
    if raw.starts_with("com.googleusercontent.apps.") {
        return Some(raw);
    }
    let prefix = raw.strip_suffix(".apps.googleusercontent.com")?;
    (!prefix.is_empty()).then(|| format!("com.googleusercontent.apps.{prefix}"))
}

pub fn android_sha256(p: &Project) -> String {
    let direct = value(p, &setting::deploy::ANDROID_SHA256).trim().to_uppercase();
    if !direct.is_empty() { return direct; }
    setting::dl::ANDROID_SHA256.str(p).trim().to_uppercase()
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct SyncReport {
    pub applied: Vec<String>,
    pub warnings: Vec<String>,
}

/// One-click environment synchronization: propagates App Store / Play / APNs / OAuth information
/// from Mobile Deployment App Store into Dynamic Links, iOS Auth, Push Notifications, and every environment.
pub fn sync_all_environments(p: &mut Project) -> SyncReport {
    let mut report = SyncReport::default();

    // 1. Bidirectional sync of Apple Team ID between Mobile Deployment App Store & Dynamic Links
    let tid = team_id(p);
    if team_id_valid(&tid) {
        if value(p, &setting::deploy::TEAM_ID).trim().to_uppercase() != tid {
            put(p, &setting::deploy::TEAM_ID, tid.clone());
            report.applied.push(format!("Synced Apple Team ID ({tid}) into Mobile Deployment App Store."));
        }
        if setting::dl::TEAM_ID.str(p).trim().to_uppercase() != tid {
            setting::dl::TEAM_ID.set(p, tid.clone());
            report.applied.push(format!("Synced Apple Team ID ({tid}) into Dynamic Links."));
        }
    } else if tid.is_empty() {
        report.warnings.push("Apple Team ID (10 characters) is missing in Mobile Deployment App Store.".into());
    } else {
        report.warnings.push(format!("Apple Team ID \"{tid}\" must be 10 uppercase letters/digits."));
    }

    // 2. Sync APNs push key defaults from App Store Connect key if dedicated APNs fields are blank
    let asc_key = value(p, &setting::deploy::ASC_KEY_ID).trim().to_string();
    let asc_p8 = value(p, &setting::deploy::ASC_PRIVATE_KEY).trim().to_string();
    if value(p, &setting::deploy::APNS_KEY_ID).trim().is_empty() && !asc_key.is_empty() {
        put(p, &setting::deploy::APNS_KEY_ID, asc_key.clone());
        report.applied.push(format!("Linked APNs Key ID ({asc_key}) from App Store Connect."));
    }
    if value(p, &setting::deploy::APNS_PRIVATE_KEY).trim().is_empty() && !asc_p8.is_empty() {
        put(p, &setting::deploy::APNS_PRIVATE_KEY, asc_p8.clone());
        report.applied.push("Linked APNs .p8 private key from App Store Connect.".into());
    }

    // 3. Auto-fill Google iOS Client ID from Firebase GoogleService-Info.plist if connected
    if value(p, &setting::deploy::GOOGLE_IOS_CLIENT_ID).trim().is_empty() {
        let fb_ios = google_ios_client_id(p);
        if !fb_ios.is_empty() {
            put(p, &setting::deploy::GOOGLE_IOS_CLIENT_ID, fb_ios);
            report.applied.push("Imported iOS Google Client ID from Firebase iOS configuration.".into());
        }
    }

    // 4. Bidirectional sync of Android SHA-256 fingerprint between Mobile Deployment & Dynamic Links
    let sha = android_sha256(p);
    if !sha.is_empty() {
        if value(p, &setting::deploy::ANDROID_SHA256).trim().to_uppercase() != sha {
            put(p, &setting::deploy::ANDROID_SHA256, sha.clone());
            report.applied.push("Synced Android SHA-256 fingerprint into Mobile Deployment App Store.".into());
        }
        if setting::dl::ANDROID_SHA256.str(p).trim().to_uppercase() != sha {
            setting::dl::ANDROID_SHA256.set(p, sha);
            report.applied.push("Synced Android SHA-256 fingerprint into Dynamic Links.".into());
        }
    }

    // 5. Readiness warnings so the user & AI immediately see any remaining gap
    if app_store_setup(p) != Setup::Ready {
        report.warnings.push("App Store Connect setup is incomplete (Issuer ID, Key ID, .p8 Private Key, and 10-digit App ID).".into());
    }
    if !apns_ready(p) {
        report.warnings.push("iOS Push APNs is not ready yet (needs Apple Team ID, APNs Key ID, and .p8 Private Key).".into());
    }
    if play_setup(p) != Setup::Ready {
        report.warnings.push("Google Play Console setup is incomplete (Service Account JSON and track).".into());
    }

    // 6. Store sync fingerprint
    let sig = format!(
        "{}|{}|{}|{}|{}",
        team_id(p),
        apns_key_id(p),
        apns_private_key_path(p),
        google_ios_client_id(p),
        value(p, &setting::deploy::APP_ID),
    );
    let hash = crate::run::localrun::podfile_hash(sig.as_bytes());
    put(p, &setting::deploy::SYNCED_HASH, hash);
    report
}

pub fn readiness_summary(p: &Project) -> serde_json::Value {
    let setup_str = |s: Setup| match s {
        Setup::NotSetUp => "not_set_up",
        Setup::Incomplete => "incomplete",
        Setup::Ready => "ready",
    };
    let ios_bundle = crate::setting::general::app_details::ios_bundle(p);
    let android_pkg = crate::setting::general::app_details::android_package(p);
    let tid = team_id(p);
    let google_ios = google_ios_client_id(p);
    let reversed = reversed_google_client_id(p);
    serde_json::json!({
        "version": pubspec_version(p),
        "ios_bundle_id": ios_bundle,
        "android_package": android_pkg,
        "app_store_setup": setup_str(app_store_setup(p)),
        "app_store_ready": app_store_ready(p),
        "team_id": tid,
        "team_id_valid": team_id_valid(&tid),
        "app_id": value(p, &setting::deploy::APP_ID),
        "has_asc_issuer": !value(p, &setting::deploy::ASC_ISSUER).trim().is_empty(),
        "has_asc_key_id": !value(p, &setting::deploy::ASC_KEY_ID).trim().is_empty(),
        "has_asc_private_key": !value(p, &setting::deploy::ASC_PRIVATE_KEY).trim().is_empty(),
        "apns_ready": apns_ready(p),
        "apns_key_id": apns_key_id(p),
        "has_apns_private_key": !apns_private_key_path(p).is_empty(),
        "apns_sandbox": apns_sandbox(p),
        "google_ios_client_id": google_ios,
        "google_ios_url_scheme": reversed,
        "play_setup": setup_str(play_setup(p)),
        "play_track": value(p, &setting::deploy::TRACK),
        "has_play_service_account": !value(p, &setting::deploy::PLAY_SERVICE_ACCOUNT).trim().is_empty(),
        "android_sha256": android_sha256(p),
        "synced": !value(p, &setting::deploy::SYNCED_HASH).is_empty(),
    })
}

pub fn issues(p: &Project) -> Vec<(u8, String)> {
    let mut v: Vec<(u8, String)> = APIS.iter().filter(|a| api_on(p, a) && api_reason(p, a).is_empty())
        .map(|a| (1, format!("Privacy Manifest: choose a reason for {}.", a.label))).collect();
    let tid = value(p, &setting::deploy::TEAM_ID);
    if !tid.trim().is_empty() && !team_id_valid(&tid) {
        v.push((2, "Mobile Deployment App Store — Apple Team ID must be 10 uppercase letters or digits.".into()));
    }
    v
}

pub fn privacy_manifest(p: &Project) -> Option<String> {
    let apis: Vec<&Api> = APIS.iter().filter(|a| api_on(p, a)).collect();
    if apis.is_empty() { return None; }
    let mut types = String::new();
    for a in apis {
        let reason = api_reason(p, a);
        let reasons = if a.reasons.contains(&reason.as_str()) { format!("\t\t\t<array>\n\t\t\t\t<string>{reason}</string>\n\t\t\t</array>\n") } else { "\t\t\t<array/>\n".into() };
        types.push_str(&format!("\t\t<dict>\n\t\t\t<key>NSPrivacyAccessedAPIType</key>\n\t\t\t<string>{}</string>\n\t\t\t<key>NSPrivacyAccessedAPITypeReasons</key>\n{reasons}\t\t</dict>\n", a.category));
    }
    Some(format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n<dict>\n\t<key>NSPrivacyAccessedAPITypes</key>\n\t<array>\n{types}\t</array>\n\t<key>NSPrivacyCollectedDataTypes</key>\n\t<array/>\n\t<key>NSPrivacyTracking</key>\n\t<false/>\n</dict>\n</plist>\n"))
}

pub fn upload_keystore(p: &Project) -> Option<(String, String)> {
    let file = value(p, &setting::deploy::KEYSTORE);
    if !flag(p, &setting::deploy::UPLOAD_KEYSTORE) || file.trim().is_empty() { return None; }
    let alias = key(p, &setting::deploy::KEYSTORE_ALIAS).or(p, "mykey");
    Some((file, if alias.trim().is_empty() { "mykey".into() } else { alias.trim().to_string() }))
}

pub fn key_properties(p: &Project) -> Option<String> {
    let (file, alias) = upload_keystore(p)?;
    let escape = |s: &str| s.replace('\\', "\\\\").replace(':', "\\:").replace('=', "\\=");
    Some(format!("# The upload keystore (Mobile Deployment > Upload Keystore). Kept out of git by android/.gitignore.\n# Passwords: set KEYSTORE_PASSWORD and KEY_PASSWORD, or add the storePassword and keyPassword properties here.\nstoreFile={}\nkeyAlias={}\n", escape(&file), escape(&alias)))
}

pub const GRADLE_PROPERTIES: &str = "def keystoreProperties = new Properties()\ndef keystorePropertiesFile = rootProject.file('key.properties')\nif (keystorePropertiesFile.exists()) {\n    keystorePropertiesFile.withInputStream { keystoreProperties.load(it) }\n}\n\n";
pub const GRADLE_SIGNING: &str = "    signingConfigs {\n        release {\n            keyAlias keystoreProperties['keyAlias']\n            keyPassword keystoreProperties['keyPassword'] ?: System.getenv('KEY_PASSWORD')\n            storeFile keystoreProperties['storeFile'] ? file(keystoreProperties['storeFile']) : null\n            storePassword keystoreProperties['storePassword'] ?: System.getenv('KEYSTORE_PASSWORD')\n        }\n    }\n";

pub fn gradle_signing(gradle: &str) -> String {
    if gradle.contains("signingConfigs {") { return gradle.to_string(); }
    let mut g = gradle.replacen("\nandroid {\n", &format!("\n{GRADLE_PROPERTIES}android {{\n"), 1);
    g = g.replacen("    buildTypes {\n", &format!("{GRADLE_SIGNING}    buildTypes {{\n"), 1);
    g.replacen("signingConfig signingConfigs.debug", "signingConfig keystorePropertiesFile.exists() ? signingConfigs.release : signingConfigs.debug", 1)
}

pub fn export_files(p: &Project, files: &mut Vec<crate::export::codegen::CodeFile>) {
    let platforms = crate::setting::platform_settings::enabled(p);
    if platforms.contains(&"android") {
        if let Some(properties) = key_properties(p) {
            if let Some(f) = files.iter_mut().find(|f| f.path == "android/app/build.gradle") { f.text = gradle_signing(&f.text); }
            files.push(crate::export::codegen::CodeFile { path: "android/key.properties".into(), text: properties });
        }
    }
    if platforms.contains(&"ios") {
        if let Some(manifest) = privacy_manifest(p) {
            files.push(crate::export::codegen::CodeFile { path: PRIVACY_MANIFEST.into(), text: manifest });
        }
    }
}
pub const PRIVACY_MANIFEST: &str = "ios/Runner/PrivacyInfo.xcprivacy";
pub const PBXPROJ: &str = "ios/Runner.xcodeproj/project.pbxproj";
pub const PRIVACY_FILE_REF: &str = "F0A1B2C3D4E5F60718293A01";
pub const PRIVACY_BUILD_FILE: &str = "F0A1B2C3D4E5F60718293A02";

pub fn xcode_with_privacy(pbx: &str) -> String {
    if pbx.contains("PrivacyInfo.xcprivacy") { return pbx.to_string(); }
    let mut out = String::with_capacity(pbx.len() + 600);
    for line in pbx.split_inclusive('\n') {
        out.push_str(line);
        let t = line.trim();
        if t == "/* Begin PBXBuildFile section */" {
            out.push_str(&format!("\t\t{PRIVACY_BUILD_FILE} /* PrivacyInfo.xcprivacy in Resources */ = {{isa = PBXBuildFile; fileRef = {PRIVACY_FILE_REF} /* PrivacyInfo.xcprivacy */; }};\n"));
        } else if t == "/* Begin PBXFileReference section */" {
            out.push_str(&format!("\t\t{PRIVACY_FILE_REF} /* PrivacyInfo.xcprivacy */ = {{isa = PBXFileReference; lastKnownFileType = text.xml; path = PrivacyInfo.xcprivacy; sourceTree = \"<group>\"; }};\n"));
        } else if t.ends_with("/* Info.plist */,") && !t.contains("isa") {
            out.push_str(&format!("\t\t\t\t{PRIVACY_FILE_REF} /* PrivacyInfo.xcprivacy */,\n"));
        } else if t.ends_with("/* Main.storyboard in Resources */,") {
            out.push_str(&format!("\t\t\t\t{PRIVACY_BUILD_FILE} /* PrivacyInfo.xcprivacy in Resources */,\n"));
        }
    }
    out
}

pub fn patch_xcode(p: &Project, dir: &std::path::Path) -> std::io::Result<()> {
    let path = dir.join(PBXPROJ);
    if !dir.join(PRIVACY_MANIFEST).exists() || privacy_manifest(p).is_none() { return Ok(()); }
    let Ok(pbx) = std::fs::read_to_string(&path) else { return Ok(()) };
    let patched = xcode_with_privacy(&pbx);
    if patched != pbx { std::fs::write(path, patched)?; }
    Ok(())
}

pub const LABEL_ROW: f32 = 16.0;
pub const STORE_TITLE: f32 = 17.0;
pub const CARD_TITLE: f32 = 13.6;
pub const FIELD: f32 = 32.0;
pub const HALF: f32 = 480.0;

#[cfg(test)]
mod tests {
    use super::*;

    fn blank() -> Project { crate::core::model::project_from_template("Blank", "mytesta") }

    #[test]
    fn versions_take_x_y_z_and_x_y_z_plus_n() {
        for ok in ["1.0.0", "1.2.3", "1.0.3+2", "10.20.30+400"] { assert!(version_valid(ok), "{ok}"); }
        for bad in ["abc", "-1", "1.2", "1.2.3+", "1.2.3+a", "1..3", "", "1.2.3.4", " 1.2.3"] { assert!(!version_valid(bad), "{bad}"); }
        for ok in ["", "0000000000", "1234567890"] { assert!(app_id_valid(ok), "{ok}"); }
        for bad in ["abc", "123", "12345678901", "123456789a"] { assert!(!app_id_valid(bad), "{bad}"); }
    }

    #[test]
    fn the_pubspec_version_follows_app_version_and_build_number() {
        let mut p = blank();
        assert_eq!(pubspec_version(&p), "1.0.0+1");
        setting::deploy::VERSION.set(&mut p, "1.2.3");
        assert_eq!(pubspec_version(&p), "1.2.3+1");
        setting::deploy::VERSION.set(&mut p, "1.0.3+2");
        assert_eq!(pubspec_version(&p), "1.0.3+2", "the +n is the build number when there is no other");
        setting::deploy::BUILD.set(&mut p, "7");
        assert_eq!(pubspec_version(&p), "1.0.3+7", "Build Number wins");
        setting::deploy::BUILD.set(&mut p, "0");
        assert_eq!(pubspec_version(&p), "1.0.3+0");
        setting::deploy::VERSION.set(&mut p, "abc");
        assert_eq!(pubspec_version(&p), "1.0.0+0", "an invalid version (an import's) isn't exported");
        let files = crate::export::codegen::all_files(&p);
        let pubspec = files.iter().find(|f| f.path == "pubspec.yaml").unwrap();
        assert!(pubspec.text.contains("\nversion: 1.0.0+0\n"), "{}", pubspec.text);
    }

    #[test]
    fn statuses_follow_the_fields() {
        let mut p = blank();
        assert_eq!(app_store_setup(&p), Setup::NotSetUp);
        setting::deploy::ASC_ISSUER.set(&mut p, "abc");
        assert_eq!(app_store_setup(&p), Setup::Incomplete);
        setting::deploy::ASC_PRIVATE_KEY.set(&mut p, "/k/AuthKey.p8");
        setting::deploy::ASC_KEY_ID.set(&mut p, "K");
        setting::deploy::APP_ID.set(&mut p, "0000000000");
        assert_eq!(app_store_setup(&p), Setup::Ready);
        assert_eq!(play_setup(&p), Setup::NotSetUp);
        setting::deploy::TRACK.set(&mut p, "internal");
        assert_eq!(play_setup(&p), Setup::NotSetUp, "a track alone doesn't set it up (the original's)");
        setting::deploy::PLAY_SERVICE_ACCOUNT.set(&mut p, "/k/sa.json");
        assert_eq!(play_setup(&p), Setup::Ready);
    }

    #[test]
    fn deployment_settings_belong_to_the_environment() {
        let mut p = blank();
        put(&mut p, &setting::deploy::VERSION, "2.0.0");
        assert_eq!(setting::deploy::VERSION.raw(&p).map(String::as_str), Some("2.0.0"));
        crate::setting::project_setup::environment::model::add_environment(&mut p, "Staging");
        p.current_env = "Staging".into();
        assert_eq!(value(&p, &setting::deploy::VERSION), "");
        put(&mut p, &setting::deploy::VERSION, "2.1.0");
        assert_eq!(setting::environment::scoped("Staging", &setting::deploy::VERSION).raw(&p).map(String::as_str), Some("2.1.0"));
        assert_eq!(pubspec_version(&p), "2.1.0+1");
    }

    #[test]
    fn the_privacy_manifest_lists_the_apis_and_their_reasons() {
        let mut p = blank();
        assert!(privacy_manifest(&p).is_none());
        assert!(issues(&p).is_empty());
        setting::privacy::api("file_timestamp").set(&mut p, true);
        setting::privacy::api_reason("file_timestamp").set(&mut p, "C617.1");
        setting::privacy::api("user_defaults").set(&mut p, true);
        let m = privacy_manifest(&p).unwrap();
        assert!(m.contains("<string>NSPrivacyAccessedAPICategoryFileTimestamp</string>\n\t\t\t<key>NSPrivacyAccessedAPITypeReasons</key>\n\t\t\t<array>\n\t\t\t\t<string>C617.1</string>"), "{m}");
        assert!(m.contains("NSPrivacyAccessedAPICategoryUserDefaults") && !m.contains("SystemBootTime"), "{m}");
        assert!(roxmltree::Document::parse_with_options(&m, roxmltree::ParsingOptions { allow_dtd: true, ..Default::default() }).is_ok());
        assert_eq!(issues(&p), vec![(1, "Privacy Manifest: choose a reason for User defaults APIs.".to_string())]);
        setting::privacy::api("file_timestamp").set(&mut p, false);
        assert!(!privacy_manifest(&p).unwrap().contains("FileTimestamp"));
        setting::privacy::api("file_timestamp").set(&mut p, true);
        assert!(privacy_manifest(&p).unwrap().contains("C617.1"));
        let files = crate::export::codegen::all_files(&p);
        assert!(files.iter().any(|f| f.path == PRIVACY_MANIFEST && f.text == m));
    }

    #[test]
    fn the_xcode_project_lists_the_privacy_manifest_once() {
        let pbx = crate::export::platform_scaffold::files(&blank()).into_iter().find(|(p, _)| p == PBXPROJ).map(|(_, b)| String::from_utf8(b).unwrap()).unwrap();
        let patched = xcode_with_privacy(&pbx);
        assert_eq!(patched.matches("PrivacyInfo.xcprivacy").count(), 6, "{patched}");
        assert!(patched.contains(&format!("{PRIVACY_BUILD_FILE} /* PrivacyInfo.xcprivacy in Resources */,")));
        assert_eq!(xcode_with_privacy(&patched), patched);
    }

    #[test]
    fn the_upload_keystore_signs_the_release_without_a_password_in_the_files() {
        let mut p = blank();
        let gradle = |p: &Project| crate::export::codegen::all_files(p).into_iter().find(|f| f.path == "android/app/build.gradle").unwrap().text;
        assert!(gradle(&p).contains("signingConfig signingConfigs.debug") && !gradle(&p).contains("keystoreProperties"));
        setting::deploy::UPLOAD_KEYSTORE.set(&mut p, true);
        assert!(key_properties(&p).is_none(), "no file chosen: debug keys");
        setting::deploy::KEYSTORE.set(&mut p, "/home/me/keys/upload.jks");
        let props = key_properties(&p).unwrap();
        assert!(props.contains("storeFile=/home/me/keys/upload.jks\nkeyAlias=mykey\n"), "{props}");
        assert!(!props.contains("Password="), "{props}");
        setting::deploy::KEYSTORE_ALIAS.set(&mut p, "upload");
        let files = crate::export::codegen::all_files(&p);
        assert!(files.iter().any(|f| f.path == "android/key.properties" && f.text.contains("keyAlias=upload\n")));
        let g = gradle(&p);
        assert!(g.contains("def keystorePropertiesFile = rootProject.file('key.properties')"), "{g}");
        assert!(g.contains("storeFile keystoreProperties['storeFile'] ? file(keystoreProperties['storeFile']) : null"), "{g}");
        assert!(g.contains("signingConfig keystorePropertiesFile.exists() ? signingConfigs.release : signingConfigs.debug"), "{g}");
        assert_eq!(gradle_signing(&g), g, "applied once");
        setting::deploy::KEYSTORE_ALIAS.set(&mut p, "");
        assert!(key_properties(&p).unwrap().contains("keyAlias=mykey\n"), "an empty alias is the default one");
    }

    #[test]
    fn every_setting_survives_saving() {
        let p = sample();
        let back = crate::core::model::project_from_json(&crate::core::model::project_to_json(&p)).unwrap();
        for (k, v) in &p.settings {
            if k.starts_with(crate::core::project_setting::deploy::PREFIX) || k.starts_with(crate::core::project_setting::privacy::PREFIX) { assert_eq!(back.settings.get(k), Some(v), "{k}"); }
        }
        assert_eq!(pubspec_version(&back), "1.0.3+2");
        assert_eq!(privacy_manifest(&back), privacy_manifest(&p));
    }

    pub fn sample() -> Project {
        let mut p = blank();
        for (k, v) in [(setting::deploy::VERSION, "1.0.3+2"), (setting::deploy::ASC_ISSUER, "abc"), (setting::deploy::ASC_KEY_ID, "K1"), (setting::deploy::APP_ID, "0000000000"),
            (setting::deploy::TRACK, "internal"), (setting::deploy::KEYSTORE, "/tmp/upload-keystore.jks"), (setting::deploy::KEYSTORE_ALIAS, "upload")] {
            k.set(&mut p, v);
        }
        for k in [setting::deploy::UPLOAD_KEYSTORE, setting::deploy::CHANGES_NOT_SENT, setting::deploy::SUBMIT_DRAFT] {
            k.set(&mut p, true);
        }
        for (api, reason) in [("file_timestamp", "C617.1"), ("user_defaults", "CA92.1"), ("disk_space", "E174.1")] {
            setting::privacy::api(api).set(&mut p, true);
            setting::privacy::api_reason(api).set(&mut p, reason);
        }
        p
    }

    #[test]
    #[ignore = "writes the sample project for the Flutter build check (FULLAPP_SAMPLE_OUT=<file.json>)"]
    fn write_mobile_deployment_sample() {
        let out = std::env::var("FULLAPP_SAMPLE_OUT").expect("FULLAPP_SAMPLE_OUT");
        std::fs::write(out, crate::core::model::project_to_json(&sample())).unwrap();
    }

    #[test]
    fn the_export_writes_the_manifest_into_the_xcode_project_and_signs_android() {
        let dir = crate::repo::root().join("target/test-scratch/mobile-deployment-export");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let p = sample();
        crate::export::codegen::export_report(&p, &dir).unwrap();
        let read = |f: &str| std::fs::read_to_string(dir.join(f)).unwrap_or_else(|e| panic!("{f}: {e}"));
        assert!(read("pubspec.yaml").contains("\nversion: 1.0.3+2\n"));
        assert!(read(PRIVACY_MANIFEST).contains("<string>E174.1</string>"));
        assert_eq!(read(PBXPROJ).matches("PrivacyInfo.xcprivacy").count(), 6);
        assert!(read("android/key.properties").contains("keyAlias=upload"));
        assert!(read("android/.gitignore").lines().any(|l| l == "key.properties"));
        assert!(read("android/app/build.gradle").contains("signingConfigs.release"));
        crate::export::codegen::export_report(&p, &dir).unwrap();
        assert_eq!(read(PBXPROJ).matches("PrivacyInfo.xcprivacy").count(), 6);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
