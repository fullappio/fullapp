//! APP SETTINGS › Mobile Deployment as FlutterFlow Studio 7.2.44 draws it, measured on its captures
//! (evidence/settings-parite-20261121/flutterflow/03-app-settings/04-mobile-deployment, 1600×1000): Deployment
//! Source, Version, the App Store (App Store Connect, Privacy Manifest, Deployment History) and the Google Play Store
//! (Google Play Console, Advanced Settings, Deployment History), with the original's validations and tooltips.
//!
//! The settings are the project's (`project.settings`; the deployment's own per environment, as
//! `dev_environment::connection` scopes them). Their effect on the exported code is here too: the pubspec's
//! `version: x.y.z+n` (Android's versionName/versionCode and iOS's build name/number follow it), the release signing
//! with the upload keystore (`android/key.properties`, `signingConfigs.release`) and iOS's privacy manifest
//! (`ios/Runner/PrivacyInfo.xcprivacy`, in the Runner target's resources). Uploads to the stores are FlutterFlow's
//! build servers': Deploy says how to build and upload locally instead.
use crate::core::model::Project;
use crate::core::project_setting as setting;
use ecolor::Color32;

// ------------------------------------------------------------------------------------------------ the original's words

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

/// Google Play's tracks (the list's options; the setting keeps the lower-case name Codemagic takes).
pub const TRACKS: &[&str] = &["Internal", "Alpha", "Beta", "Production"];

/// The required reason APIs of the privacy manifest: the switch's label, the category Apple names and its reasons.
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

// Colours sampled on the captures.
pub const LINK: Color32 = Color32::from_rgb(0x7F, 0x74, 0xF9);
/// A field's hint (« 1.0.0 »), dimmer than a label.
pub const HINT: Color32 = Color32::from_rgb(0x4F, 0x52, 0x55);
/// « Incomplete »'s icon.
pub const ORANGE: Color32 = Color32::from_rgb(0xEC, 0x8B, 0x23);
pub const GREEN: Color32 = Color32::from_rgb(0x3F, 0xB9, 0x50);
/// The cards' edge and the page's rules.
pub const CARD_EDGE: Color32 = Color32::from_rgb(0x1F, 0x22, 0x28);

// Lucide (the original's widget font).
pub const KEY_ROUND: char = '\u{e4a3}';
pub const SHIELD_CHECK: char = '\u{e1ff}';
pub const HISTORY: char = '\u{e1f5}';
pub const SLIDERS: char = '\u{e29a}';
pub const CIRCLE_DASHED: char = '\u{e4b0}';
pub const CIRCLE_ALERT: char = '\u{e077}';
pub const CIRCLE_CHECK: char = '\u{e226}';
// Font Awesome brands.
pub const APPLE: char = '\u{f179}';
pub const GOOGLE_PLAY: char = '\u{f3ab}';

// ------------------------------------------------------------------------------------------------ the settings

pub fn key(p: &Project, field: &setting::Key) -> setting::Key { crate::setting::project_setup::environment::model::connection(p, field) }
/// A deployment setting of the current environment.
pub fn value(p: &Project, field: &setting::Key) -> String { crate::setting::project_setup::environment::model::connection_value(p, field) }
pub fn put(p: &mut Project, field: &setting::Key, v: impl Into<String>) {
    let k = key(p, field);
    let v = v.into();
    if v.is_empty() && field.name() != setting::deploy::KEYSTORE_ALIAS.name() { k.clear(p); } else { k.set(p, v); }
}
pub fn flag(p: &Project, field: &setting::Key) -> bool { value(p, field) == "true" }

/// An app version FullApp accepts: x.y.z, or x.y.z+n as the tooltip's example (1.0.3+2).
pub fn version_valid(s: &str) -> bool {
    let (name, build) = match s.split_once('+') { Some((n, b)) => (n, Some(b)), None => (s, None) };
    let parts: Vec<&str> = name.split('.').collect();
    parts.len() == 3 && parts.iter().all(|p| !p.is_empty() && p.len() <= 9 && p.chars().all(|c| c.is_ascii_digit()))
        && build.is_none_or(|b| !b.is_empty() && b.len() <= 9 && b.chars().all(|c| c.is_ascii_digit()))
}
/// An App Store app's ID: ten digits (or none).
pub fn app_id_valid(s: &str) -> bool { s.is_empty() || (s.len() == 10 && s.chars().all(|c| c.is_ascii_digit())) }

/// The pubspec's `version`: App Version's x.y.z (1.0.0 without one), then the build number: Build Number's, else
/// App Version's +n, else 1.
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

/// Whether an API of the privacy manifest is on, and its reason (kept while it is off: turned back on, it has it).
pub fn api_on(p: &Project, api: &Api) -> bool { api.key().on(p) }
pub fn api_reason(p: &Project, api: &Api) -> String { api.reason_key().get(p) }
pub fn declared(p: &Project) -> usize { APIS.iter().filter(|a| api_on(p, a)).count() }

/// App Store Connect's state: none of its four values, some, all.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Setup { NotSetUp, Incomplete, Ready }
pub fn app_store_setup(p: &Project) -> Setup {
    let filled = [setting::deploy::ASC_ISSUER, setting::deploy::ASC_PRIVATE_KEY, setting::deploy::ASC_KEY_ID, setting::deploy::APP_ID].iter().filter(|f| !value(p, f).trim().is_empty()).count();
    match filled { 0 => Setup::NotSetUp, 4 => Setup::Ready, _ => Setup::Incomplete }
}
/// Google Play Console's: the service account's credentials make it; a track without them doesn't (the original stays
/// « Not set up » with a track chosen).
pub fn play_setup(p: &Project) -> Setup {
    match (!value(p, &setting::deploy::PLAY_SERVICE_ACCOUNT).is_empty(), !value(p, &setting::deploy::TRACK).is_empty()) {
        (false, _) => Setup::NotSetUp,
        (true, false) => Setup::Incomplete,
        (true, true) => Setup::Ready,
    }
}

/// The problems this page's settings make (severity 2 error, 1 warning; message). The original lists none, even for
/// an API declared without a reason, which App Store Connect refuses: FullApp warns about it.
pub fn issues(p: &Project) -> Vec<(u8, String)> {
    APIS.iter().filter(|a| api_on(p, a) && api_reason(p, a).is_empty())
        .map(|a| (1, format!("Privacy Manifest: choose a reason for {}.", a.label))).collect()
}

// ------------------------------------------------------------------------------------------------ export

/// The privacy manifest (`ios/Runner/PrivacyInfo.xcprivacy`) with the APIs declared and their reasons; None when no
/// API is on.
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

/// The keystore the release is signed with (Upload Keystore on and a file chosen) and its alias (« mykey » when the
/// field is empty, as its tooltip says).
pub fn upload_keystore(p: &Project) -> Option<(String, String)> {
    let file = value(p, &setting::deploy::KEYSTORE);
    if !flag(p, &setting::deploy::UPLOAD_KEYSTORE) || file.trim().is_empty() { return None; }
    let alias = key(p, &setting::deploy::KEYSTORE_ALIAS).or(p, "mykey");
    Some((file, if alias.trim().is_empty() { "mykey".into() } else { alias.trim().to_string() }))
}

/// `android/key.properties`: where the keystore is and its alias. No password: they stay out of the exported files
/// (Gradle reads them from KEYSTORE_PASSWORD and KEY_PASSWORD, or from lines added to this file, which
/// android/.gitignore keeps out of the repository).
pub fn key_properties(p: &Project) -> Option<String> {
    let (file, alias) = upload_keystore(p)?;
    let escape = |s: &str| s.replace('\\', "\\\\").replace(':', "\\:").replace('=', "\\=");
    Some(format!("# The upload keystore (Mobile Deployment > Upload Keystore). Kept out of git by android/.gitignore.\n# Passwords: set KEYSTORE_PASSWORD and KEY_PASSWORD, or add the storePassword and keyPassword properties here.\nstoreFile={}\nkeyAlias={}\n", escape(&file), escape(&alias)))
}

pub const GRADLE_PROPERTIES: &str = "def keystoreProperties = new Properties()\ndef keystorePropertiesFile = rootProject.file('key.properties')\nif (keystorePropertiesFile.exists()) {\n    keystorePropertiesFile.withInputStream { keystoreProperties.load(it) }\n}\n\n";
pub const GRADLE_SIGNING: &str = "    signingConfigs {\n        release {\n            keyAlias keystoreProperties['keyAlias']\n            keyPassword keystoreProperties['keyPassword'] ?: System.getenv('KEY_PASSWORD')\n            storeFile keystoreProperties['storeFile'] ? file(keystoreProperties['storeFile']) : null\n            storePassword keystoreProperties['storePassword'] ?: System.getenv('KEYSTORE_PASSWORD')\n        }\n    }\n";

/// `android/app/build.gradle` signing its release with the upload keystore (debug keys while key.properties is
/// missing, so that a checkout without it still builds).
pub fn gradle_signing(gradle: &str) -> String {
    if gradle.contains("signingConfigs {") { return gradle.to_string(); }
    let mut g = gradle.replacen("\nandroid {\n", &format!("\n{GRADLE_PROPERTIES}android {{\n"), 1);
    g = g.replacen("    buildTypes {\n", &format!("{GRADLE_SIGNING}    buildTypes {{\n"), 1);
    g.replacen("signingConfig signingConfigs.debug", "signingConfig keystorePropertiesFile.exists() ? signingConfigs.release : signingConfigs.debug", 1)
}

/// What this page adds to the exported platform files (crate::editor::code::file_editor::export_files): the release signing and
/// key.properties (Android), the privacy manifest (iOS).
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

/// The Xcode project with PrivacyInfo.xcprivacy in the Runner group and its resources (Xcode copies only the files
/// a target lists into the app). Unchanged when it has it already.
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

/// After the export wrote the platform folders: the Xcode project of `dir` lists the privacy manifest when the export
/// wrote one (crate::export::codegen::export_report).
pub fn patch_xcode(p: &Project, dir: &std::path::Path) -> std::io::Result<()> {
    let path = dir.join(PBXPROJ);
    if !dir.join(PRIVACY_MANIFEST).exists() || privacy_manifest(p).is_none() { return Ok(()); }
    let Ok(pbx) = std::fs::read_to_string(&path) else { return Ok(()) };
    let patched = xcode_with_privacy(&pbx);
    if patched != pbx { std::fs::write(path, patched)?; }
    Ok(())
}

pub const LABEL_ROW: f32 = 16.0;
/// A store's title (« App Store », « Google Play Store ») and a card's (« App Store Connect »).
pub const STORE_TITLE: f32 = 17.0;
pub const CARD_TITLE: f32 = 13.6;
pub const FIELD: f32 = 32.0;
pub const HALF: f32 = 480.0;

// ------------------------------------------------------------------------------------------------ tests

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
        // Off then on again: the reason is kept.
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

    /// A project using every setting of the page, as the parity states set them.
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
        // Exported again into the same folder: the Xcode project lists it once.
        crate::export::codegen::export_report(&p, &dir).unwrap();
        assert_eq!(read(PBXPROJ).matches("PrivacyInfo.xcprivacy").count(), 6);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
