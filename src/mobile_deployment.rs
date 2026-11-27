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
use crate::app::FlowApp;
use crate::setup_kit::app::{self as kit, bold, body, icon, lucide, row, space, text, Border, BODY, FIELD_BORDER, MENU_HIGHLIGHT, MUTED, PANEL, RULE, SECTION, TEXT, TIP, TIP_BORDER};
use crate::model::Project;
use crate::project_setting as setting;
use egui::{pos2, vec2, Align2, Color32, Id, Key, Rect, Sense, Stroke, StrokeKind, Ui};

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
/// The information banner: its fill, its edge, its icon and link (the accent's light tone).
const INFO_FILL: Color32 = Color32::from_rgb(0x1B, 0x1D, 0x27);
const INFO_EDGE: Color32 = Color32::from_rgb(0x28, 0x28, 0x40);
const LINK: Color32 = Color32::from_rgb(0x7F, 0x74, 0xF9);
/// A field's hint (« 1.0.0 »), dimmer than a label.
const HINT: Color32 = Color32::from_rgb(0x4F, 0x52, 0x55);
/// « Incomplete »'s icon.
const ORANGE: Color32 = Color32::from_rgb(0xEC, 0x8B, 0x23);
const GREEN: Color32 = Color32::from_rgb(0x3F, 0xB9, 0x50);
/// A drop-down under the pointer.
const SELECT_HOVER: Color32 = Color32::from_rgb(0x20, 0x23, 0x28);
/// The cards' edge and the page's rules.
const CARD_EDGE: Color32 = Color32::from_rgb(0x1F, 0x22, 0x28);

// Lucide (the original's widget font).
const KEY_ROUND: char = '\u{e4a3}';
const SHIELD_CHECK: char = '\u{e1ff}';
const HISTORY: char = '\u{e1f5}';
const SLIDERS: char = '\u{e29a}';
const CIRCLE_DASHED: char = '\u{e4b0}';
const CIRCLE_ALERT: char = '\u{e077}';
const CIRCLE_CHECK: char = '\u{e226}';
// Font Awesome brands.
const APPLE: char = '\u{f179}';
const GOOGLE_PLAY: char = '\u{f3ab}';

// ------------------------------------------------------------------------------------------------ the settings

fn key(p: &Project, field: &setting::Key) -> setting::Key { crate::dev_environment::connection(p, field) }
/// A deployment setting of the current environment.
pub fn value(p: &Project, field: &setting::Key) -> String { crate::dev_environment::connection_value(p, field) }
fn put(p: &mut Project, field: &setting::Key, v: impl Into<String>) {
    let k = key(p, field);
    let v = v.into();
    if v.is_empty() && field.name() != setting::deploy::KEYSTORE_ALIAS.name() { k.clear(p); } else { k.set(p, v); }
}
fn flag(p: &Project, field: &setting::Key) -> bool { value(p, field) == "true" }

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

const GRADLE_PROPERTIES: &str = "def keystoreProperties = new Properties()\ndef keystorePropertiesFile = rootProject.file('key.properties')\nif (keystorePropertiesFile.exists()) {\n    keystorePropertiesFile.withInputStream { keystoreProperties.load(it) }\n}\n\n";
const GRADLE_SIGNING: &str = "    signingConfigs {\n        release {\n            keyAlias keystoreProperties['keyAlias']\n            keyPassword keystoreProperties['keyPassword'] ?: System.getenv('KEY_PASSWORD')\n            storeFile keystoreProperties['storeFile'] ? file(keystoreProperties['storeFile']) : null\n            storePassword keystoreProperties['storePassword'] ?: System.getenv('KEYSTORE_PASSWORD')\n        }\n    }\n";

/// `android/app/build.gradle` signing its release with the upload keystore (debug keys while key.properties is
/// missing, so that a checkout without it still builds).
pub fn gradle_signing(gradle: &str) -> String {
    if gradle.contains("signingConfigs {") { return gradle.to_string(); }
    let mut g = gradle.replacen("\nandroid {\n", &format!("\n{GRADLE_PROPERTIES}android {{\n"), 1);
    g = g.replacen("    buildTypes {\n", &format!("{GRADLE_SIGNING}    buildTypes {{\n"), 1);
    g.replacen("signingConfig signingConfigs.debug", "signingConfig keystorePropertiesFile.exists() ? signingConfigs.release : signingConfigs.debug", 1)
}

/// What this page adds to the exported platform files (crate::file_editor::export_files): the release signing and
/// key.properties (Android), the privacy manifest (iOS).
pub fn export_files(p: &Project, files: &mut Vec<crate::codegen::CodeFile>) {
    let platforms = crate::platform_settings::enabled(p);
    if platforms.contains(&"android") {
        if let Some(properties) = key_properties(p) {
            if let Some(f) = files.iter_mut().find(|f| f.path == "android/app/build.gradle") { f.text = gradle_signing(&f.text); }
            files.push(crate::codegen::CodeFile { path: "android/key.properties".into(), text: properties });
        }
    }
    if platforms.contains(&"ios") {
        if let Some(manifest) = privacy_manifest(p) {
            files.push(crate::codegen::CodeFile { path: PRIVACY_MANIFEST.into(), text: manifest });
        }
    }
}
pub const PRIVACY_MANIFEST: &str = "ios/Runner/PrivacyInfo.xcprivacy";
const PBXPROJ: &str = "ios/Runner.xcodeproj/project.pbxproj";
const PRIVACY_FILE_REF: &str = "F0A1B2C3D4E5F60718293A01";
const PRIVACY_BUILD_FILE: &str = "F0A1B2C3D4E5F60718293A02";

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
/// wrote one (crate::codegen::export_report).
pub fn patch_xcode(p: &Project, dir: &std::path::Path) -> std::io::Result<()> {
    let path = dir.join(PBXPROJ);
    if !dir.join(PRIVACY_MANIFEST).exists() || privacy_manifest(p).is_none() { return Ok(()); }
    let Ok(pbx) = std::fs::read_to_string(&path) else { return Ok(()) };
    let patched = xcode_with_privacy(&pbx);
    if patched != pbx { std::fs::write(path, patched)?; }
    Ok(())
}

// ------------------------------------------------------------------------------------------------ the pieces

/// The tooltip of an ⓘ: under it, centred on it (the original's, 288 wide at most, a 1-point edge).
fn tip_below(ui: &Ui, id: Id, target: Rect, tip_text: &str) {
    let hovered = ui.rect_contains_pointer(target) && ui.ctx().dragged_id().is_none();
    let since_id = id.with("tip-since");
    let now = ui.input(|i| i.time);
    if !hovered { ui.ctx().data_mut(|d| d.remove::<f64>(since_id)); return; }
    let since = ui.ctx().data_mut(|d| *d.get_temp_mut_or_insert_with(since_id, || now));
    if now - since < 0.5 { ui.ctx().request_repaint(); return; }
    let mut job = egui::text::LayoutJob::simple(tip_text.to_string(), body(TIP), TEXT, 279.0);
    for s in &mut job.sections { s.format.line_height = Some(16.0); }
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let size = vec2(galley.size().x + 14.0, galley.size().y + 10.0);
    let screen = ui.ctx().content_rect();
    let x = (target.center().x - size.x / 2.0).clamp(screen.left() + 4.0, screen.right() - size.x - 4.0);
    let mut y = target.bottom() + 6.0;
    if y + size.y > screen.bottom() - 4.0 { y = target.top() - 6.0 - size.y; }
    let rect = Rect::from_min_size(pos2(x.round(), y.round()), size);
    let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, id.with("tip")));
    painter.add(egui::epaint::Shadow { offset: [0, 2], blur: 8, spread: 0, color: Color32::from_black_alpha(90) }.as_shape(rect, 4));
    painter.rect(rect, 4, PANEL, Stroke::new(1.0, TIP_BORDER), StrokeKind::Inside);
    painter.galley(rect.min + vec2(7.0, 5.0), galley, TEXT);
}

/// An ⓘ (Lucide info, 13; white under the pointer) with its tooltip under it; its rect.
fn info(ui: &Ui, x: f32, cy: f32, id: Id, tooltip: &str) -> Rect {
    let r = Rect::from_center_size(pos2(x + 6.5, cy), vec2(13.0, 13.0));
    let hovered = ui.rect_contains_pointer(r.expand(2.0));
    text(ui, r.center(), Align2::CENTER_CENTER, &icon::INFO.to_string(), lucide(13.0), if hovered { TEXT } else { MUTED });
    tip_below(ui, id, r.expand(2.0), tooltip);
    r
}

/// A muted label with its tooltip above it (the fields' labels).
fn label_tip(ui: &Ui, x: f32, cy: f32, s: &str, id: Id, tooltip: &str) -> Rect {
    let r = kit::label(ui, x, cy, s, false);
    kit::tip(ui, id, r, tooltip);
    r
}

/// A link in the accent's light tone, underlined under the pointer; whether it was clicked.
fn link(ui: &mut Ui, x: f32, cy: f32, s: &str, id: Id) -> (Rect, bool) {
    let galley = ui.painter().layout_no_wrap(s.to_string(), body(BODY), LINK);
    let r = Rect::from_min_size(pos2(x, cy - galley.size().y / 2.0), galley.size());
    let resp = ui.interact(r.expand(2.0), id, Sense::click());
    ui.painter().galley(r.min, galley, LINK);
    if resp.hovered() {
        ui.painter().hline(r.x_range(), r.bottom() - 1.5, Stroke::new(1.0, LINK));
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    (r, resp.clicked())
}

/// A bold title and its chevron, a click folds it; whether it is open.
fn fold_title(ui: &mut Ui, x: f32, cy: f32, title: &str, size: f32, gap: f32, id: Id, open_default: bool) -> (bool, Rect) {
    let mut open = ui.ctx().data(|d| d.get_temp::<bool>(id).unwrap_or(open_default));
    let t = text(ui, pos2(x, cy), Align2::LEFT_CENTER, title, bold(size), TEXT);
    let c = text(ui, pos2(t.right() + gap, cy + 0.5), Align2::CENTER_CENTER,
        &(if open { icon::CHEVRON_DOWN } else { icon::CHEVRON_RIGHT }).to_string(), lucide(13.0), MUTED);
    let resp = ui.interact(t.union(c).expand(3.0), id.with("fold"), Sense::click());
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if resp.clicked() { open = !open; ui.ctx().data_mut(|d| d.insert_temp(id, open)); }
    (open, t.union(c))
}

/// A rule across the whole card at the cursor.
fn rule(ui: &mut Ui, card: Rect) {
    let r = row(ui, 1.0);
    ui.painter().with_clip_rect(card).hline(card.x_range(), r.center().y, Stroke::new(1.0, RULE));
}

/// The information banner (its width its text's): ⓘ, the message, then a bold link; whether the link was clicked.
fn banner(ui: &mut Ui, x: f32, message: &str, link_text: &str, id: Id) -> bool {
    let r = row(ui, 40.0);
    let msg = ui.painter().layout_no_wrap(message.to_string(), body(BODY), TEXT);
    let lk = (!link_text.is_empty()).then(|| ui.painter().layout_no_wrap(link_text.to_string(), kit::semibold(BODY), LINK));
    let w = 39.0 + msg.size().x + lk.as_ref().map(|g| g.size().x + 12.0).unwrap_or(0.0) + 11.0;
    let rect = Rect::from_min_size(pos2(x, r.top()), vec2(w.round(), 40.0));
    let p = ui.painter();
    p.rect(rect, 6, INFO_FILL, Stroke::new(1.0, INFO_EDGE), StrokeKind::Inside);
    p.text(pos2(x + 21.0, rect.center().y), Align2::CENTER_CENTER, icon::INFO.to_string(), lucide(16.5), LINK);
    let mx = x + 39.0;
    let mw = msg.size().x;
    p.galley(pos2(mx, rect.center().y - msg.size().y / 2.0), msg, TEXT);
    let mut clicked = false;
    if let Some(g) = lk {
        let lr = Rect::from_min_size(pos2(mx + mw + 12.0, rect.center().y - g.size().y / 2.0), g.size());
        let resp = ui.interact(lr.expand(3.0), id, Sense::click());
        ui.painter().galley(lr.min, g, LINK);
        if resp.hovered() {
            ui.painter().hline(lr.x_range(), lr.bottom() - 1.5, Stroke::new(1.0, LINK));
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        clicked = resp.clicked();
    }
    clicked
}

/// A one-line field: kit::edit_with, plus the original's « × » that clears it while it has the focus (`clear`), its
/// hint in `hint_color`. The edit as kit's.
#[allow(clippy::too_many_arguments)]
fn field(ui: &mut Ui, rect: Rect, id: Id, saved: &str, hint: &str, hint_color: Color32, allow: fn(char) -> bool, border: Border, clear: bool) -> kit::Edit {
    let draft_id = id.with("draft");
    let mut text_now = ui.ctx().data(|d| d.get_temp::<String>(draft_id)).unwrap_or_else(|| saved.to_string());
    let focused_before = ui.memory(|m| m.has_focus(id));
    kit::field_frame(ui, rect, focused_before && border == Border::Normal, border);
    let x_rect = Rect::from_center_size(pos2(rect.right() - 17.0, rect.center().y), vec2(18.0, 18.0));
    let show_x = clear && focused_before && !text_now.is_empty();
    let right = if clear { 30 } else { 10 };
    let te = egui::TextEdit::singleline(&mut text_now).id(id).frame(false)
        .margin(egui::Margin { left: 10, right, top: 0, bottom: 0 })
        .vertical_align(egui::Align::Center).font(body(BODY)).text_color(TEXT)
        .hint_text(egui::RichText::new(hint).color(hint_color).font(body(BODY)))
        .return_key(None);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let resp = child.add_sized(rect.size(), te);
    let mut changed = false;
    if resp.changed() {
        text_now = text_now.chars().filter(|c| allow(*c)).collect();
        changed = true;
    }
    if show_x {
        let xr = ui.interact(x_rect, id.with("clear"), Sense::click());
        ui.painter().text(x_rect.center(), Align2::CENTER_CENTER, icon::X.to_string(), lucide(13.0), if xr.hovered() { TEXT } else { MUTED });
        if xr.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        if xr.clicked() {
            text_now.clear();
            changed = true;
            ui.memory_mut(|m| m.request_focus(id));
        }
    }
    let focused = resp.has_focus() || (show_x && ui.memory(|m| m.has_focus(id)));
    let enter = focused && ui.input(|i| i.key_pressed(Key::Enter));
    let had_draft = ui.ctx().data(|d| d.get_temp::<String>(draft_id).is_some());
    let left = resp.lost_focus() || (!focused && had_draft);
    if focused { ui.ctx().data_mut(|d| d.insert_temp(draft_id, text_now.clone())); } else { ui.ctx().data_mut(|d| d.remove::<String>(draft_id)); }
    kit::Edit { text: text_now, changed, left, enter, focused }
}

/// A drop-down (kit::select's, with the original's lighter fill under the pointer and its muted placeholder); the
/// index clicked.
fn select(ui: &mut Ui, rect: Rect, id: Id, current: Option<usize>, options: &[&str], placeholder: &str) -> Option<usize> {
    let open_id = id.with("open");
    let mut open = ui.ctx().data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));
    let resp = ui.interact(rect, id, Sense::click());
    let p = ui.painter();
    p.rect(rect, 6, if resp.hovered() { SELECT_HOVER } else { PANEL }, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside);
    let (shown, color) = match current.and_then(|i| options.get(i)) { Some(o) => (*o, TEXT), None => (placeholder, MUTED) };
    p.with_clip_rect(rect.shrink(1.0)).text(pos2(rect.left() + 11.0, rect.center().y), Align2::LEFT_CENTER, shown, body(BODY), color);
    p.text(pos2(rect.right() - 16.5, rect.center().y + 0.5), Align2::CENTER_CENTER, icon::CHEVRON_DOWN.to_string(), lucide(13.0), MUTED);
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if resp.clicked() { open = !open; }
    let mut picked = None;
    if open {
        let menu = Rect::from_min_size(pos2(rect.left(), rect.bottom() + 4.0), vec2(rect.width(), options.len() as f32 * 32.0 + 10.0));
        let area = egui::Area::new(id.with("menu")).order(egui::Order::Foreground).fixed_pos(menu.min).show(ui.ctx(), |ui| {
            let (m, _) = ui.allocate_exact_size(menu.size(), Sense::click());
            let p = ui.painter();
            p.add(egui::epaint::Shadow { offset: [0, 4], blur: 12, spread: 0, color: Color32::from_black_alpha(80) }.as_shape(m, 6));
            p.rect(m, 8, PANEL, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside);
            let item_rect = |i: usize| Rect::from_min_size(pos2(m.left() + 5.0, m.top() + 5.0 + i as f32 * 32.0), vec2(m.width() - 10.0, 32.0));
            let hovered_any = (0..options.len()).any(|i| ui.rect_contains_pointer(item_rect(i)));
            for (i, o) in options.iter().enumerate() {
                let item = item_rect(i);
                let r = ui.interact(item, id.with(("item", i)), Sense::click());
                let lit = if hovered_any { r.hovered() } else { Some(i) == current };
                if lit { ui.painter().rect_filled(item.shrink2(vec2(0.0, 1.0)), 4, MENU_HIGHLIGHT); }
                ui.painter().text(pos2(item.left() + 8.0, item.center().y), Align2::LEFT_CENTER, *o, body(BODY), TEXT);
                if Some(i) == current {
                    ui.painter().text(pos2(item.right() - 14.5, item.center().y), Align2::CENTER_CENTER, icon::CHECK.to_string(), lucide(13.0), TEXT);
                }
                if r.clicked() { picked = Some(i); }
            }
        });
        let outside = ui.input(|i| i.pointer.any_click()) && !resp.clicked() && !area.response.rect.contains(ui.input(|i| i.pointer.interact_pos().unwrap_or_default()));
        if picked.is_some() || outside || ui.input(|i| i.key_pressed(Key::Escape)) { open = false; }
    }
    ui.ctx().data_mut(|d| d.insert_temp(open_id, open));
    picked
}

/// A switch left of its label (42 to its text) and an ⓘ with its tooltip; the new value when clicked.
fn switch_at(ui: &mut Ui, x: f32, cy: f32, id: Id, label_text: &str, value: bool, tooltip: &str) -> Option<bool> {
    let track = Rect::from_min_size(pos2(x, cy - 8.5), vec2(30.0, 17.0));
    kit::switch(ui, track, value, true);
    let l = text(ui, pos2(x + 42.0, cy), Align2::LEFT_CENTER, label_text, body(BODY), MUTED);
    info(ui, l.right() + 8.0, cy, id.with("info"), tooltip);
    let resp = ui.interact(track.union(l).expand2(vec2(2.0, 4.0)), id, Sense::click());
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp.clicked().then_some(!value)
}

/// A file chooser button (the outlined « ⇪ Upload … »): once a file is chosen, its name and a « × » that forgets it.
/// The path is kept in the project (never the file's contents).
fn upload(ui: &mut Ui, p: &mut Project, rect: Rect, field: &setting::Key, label: &str, filter: &str, extensions: &[&str]) {
    let id = Id::new(("mobile-deployment-upload", field.name()));
    let path = value(p, field);
    if path.is_empty() {
        if kit::button(ui, rect, icon::UPLOAD, label, id).clicked() {
            if let Some(file) = crate::file_dialog::FileDialog::new().add_filter(filter, extensions).pick_file() {
                put(p, field, file.display().to_string());
            }
        }
        return;
    }
    let name = std::path::Path::new(&path).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or(path.clone());
    if kit::button(ui, rect, icon::CHECK, &name, id).clicked() {
        if let Some(file) = crate::file_dialog::FileDialog::new().add_filter(filter, extensions).pick_file() {
            put(p, field, file.display().to_string());
        }
    }
    let forget = kit::icon_button(ui, pos2(rect.right() - 17.0, rect.center().y), icon::X, 13.0, id.with("forget"), Some("Remove file"));
    if forget.clicked() { put(p, field, ""); }
}

/// A status at the right of a card's title: « Not set up », « Incomplete » or « Ready » and its icon.
fn status(ui: &Ui, right: f32, cy: f32, s: Setup) {
    let (glyph, gc, label, tc) = match s {
        Setup::NotSetUp => (CIRCLE_DASHED, MUTED, "Not set up", MUTED),
        Setup::Incomplete => (CIRCLE_ALERT, ORANGE, "Incomplete", TEXT),
        Setup::Ready => (CIRCLE_CHECK, GREEN, "Ready", TEXT),
    };
    let t = text(ui, pos2(right, cy), Align2::RIGHT_CENTER, label, body(BODY), tc);
    text(ui, pos2(t.left() - 13.0, cy), Align2::CENTER_CENTER, &glyph.to_string(), lucide(12.0), gc);
}

/// A bordered card: its icon, « Title ⌄ » (a click folds it), `right` at the right of the title's row; open, `help`
/// under the title and `content` (given the content's left edge and the card's top). Folded, 51 high.
#[allow(clippy::too_many_arguments)]
fn card(ui: &mut Ui, x: f32, id: &str, glyph: char, title: &str, help: &str, open_default: bool,
    right: impl FnOnce(&mut Ui, f32, f32), pad: f32, content: impl FnOnce(&mut Ui, f32, f32)) {
    let top = ui.cursor().top();
    let edge = ui.painter().add(egui::Shape::Noop);
    space(ui, 16.0);
    let r = row(ui, 20.0);
    let cy = r.center().y;
    text(ui, pos2(x + 31.5, cy + 1.0), Align2::CENTER_CENTER, &glyph.to_string(), lucide(16.0), MUTED);
    let (open, _) = fold_title(ui, x + 48.0, cy, title, CARD_TITLE, 13.0, Id::new(("mobile-deployment-card", id)), open_default);
    right(ui, x + kit::WIDE - 17.0, cy);
    if open {
        if !help.is_empty() {
            space(ui, 5.5);
            let r = row(ui, 17.0);
            text(ui, pos2(x + 48.0, r.center().y), Align2::LEFT_CENTER, help, body(BODY), MUTED);
        }
        content(ui, x + 24.0, top);
        space(ui, pad);
    } else {
        space(ui, 16.0);
    }
    let rect = Rect::from_min_max(pos2(x, top), pos2(x + kit::WIDE, ui.cursor().top()));
    ui.painter().set(edge, egui::Shape::rect_stroke(rect, 10, Stroke::new(1.0, CARD_EDGE), StrokeKind::Inside));
}

/// A store's header: its logo, « Title ⌄ » (bold 18), Tutorial and Docs, Deploy at the right; « Not deployed yet »
/// under it. Whether it is open.
fn store(app: &mut FlowApp, ui: &mut Ui, x: f32, logo: char, title: &str, tutorial: &str, docs: &str, deploy: &str, how: &str) -> bool {
    let r = row(ui, 32.0);
    let cy = r.center().y;
    text(ui, pos2(x + 10.0, cy), Align2::CENTER_CENTER, &logo.to_string(), egui::FontId::new(20.5, egui::FontFamily::Name("font-awesome-brands".into())), TEXT);
    let (open, t) = fold_title(ui, x + 30.0, cy, title, STORE_TITLE, 13.0, Id::new(("mobile-deployment-store", title)), true);
    let (tr, clicked) = kit::chip(ui, t.right() + 12.0, cy, icon::PLAY, "Tutorial", Id::new(("mobile-deployment-tutorial", title)));
    if clicked { ui.ctx().open_url(egui::OpenUrl::new_tab(tutorial)); }
    let (_, clicked) = kit::chip(ui, tr.right() + 11.0, cy, icon::BOOK_OPEN, "Docs", Id::new(("mobile-deployment-docs", title)));
    if clicked { ui.ctx().open_url(egui::OpenUrl::new_tab(docs)); }
    let galley_w = ui.painter().layout_no_wrap(deploy.to_string(), body(BODY), TEXT).size().x;
    let w = (galley_w + 22.0 + 30.0).round();
    let b = Rect::from_min_max(pos2(x + kit::WIDE - w, r.top()), pos2(x + kit::WIDE, r.bottom()));
    if kit::primary(ui, b, icon::ROCKET, deploy, Id::new(("mobile-deployment-deploy", title)), true).clicked() {
        app.toast(how.to_string());
    }
    space(ui, 8.5);
    let r = row(ui, 17.0);
    text(ui, pos2(x + 30.0, r.center().y), Align2::LEFT_CENTER, "Not deployed yet", body(BODY), MUTED);
    open
}

const LABEL_ROW: f32 = 16.0;
/// A store's title (« App Store », « Google Play Store ») and a card's (« App Store Connect »).
const STORE_TITLE: f32 = 17.0;
const CARD_TITLE: f32 = 13.6;
const FIELD: f32 = 32.0;
const HALF: f32 = 480.0;

// ------------------------------------------------------------------------------------------------ the page

/// Draws the page.
pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    // Deployment Source folds again when the page is opened again, as the original's.
    let pass = ui.ctx().cumulative_pass_nr();
    let last_id = Id::new("mobile-deployment-last-pass");
    let last = ui.ctx().data(|d| d.get_temp::<u64>(last_id));
    if last.is_none_or(|l| pass > l + 1) { ui.ctx().data_mut(|d| d.remove::<bool>(Id::new("mobile-deployment-source"))); }
    ui.ctx().data_mut(|d| d.insert_temp(last_id, pass));
    kit::page(ui, "mobile-deployment-scroll", |ui, card, x| content(app, ui, card, x));
}

fn content(app: &mut FlowApp, ui: &mut Ui, card: Rect, x: f32) {
    kit::header(ui, x, "Mobile Deployment", &[], SUBTITLE_TEXT);
    // Deployment Source.
    space(ui, 17.5);
    let r = row(ui, 18.0);
    let (open, _) = fold_title(ui, x, r.center().y, "Deployment Source", SECTION, 14.0, Id::new("mobile-deployment-source"), false);
    if open {
        space(ui, 7.0);
        let r = row(ui, 17.0);
        text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, SOURCE_HELP, body(BODY), MUTED);
        space(ui, 14.0);
        if banner(ui, x, SOURCE_BANNER, "Open GitHub", Id::new("mobile-deployment-open-github")) { kit::open_section(app, "GitHub"); }
        space(ui, 21.0);
    } else {
        space(ui, 11.0);
    }
    rule(ui, card);
    version(app, ui, x);
    rule(ui, card);
    // App Store.
    space(ui, 12.5);
    let how = "FullApp doesn't upload builds to App Store Connect: build the app with `flutter build ipa` (or Local Run), then upload it with Xcode or Transporter.";
    if store(app, ui, x, APPLE, "App Store", APP_STORE_TUTORIAL, APP_STORE_DOCS, "Deploy to App Store", how) {
        space(ui, 17.5);
        app_store_connect(app, ui, x);
        space(ui, 16.0);
        privacy(app, ui, x);
        space(ui, 16.0);
        history(ui, x, "app-store");
        space(ui, 20.0);
    } else {
        space(ui, 13.0);
    }
    rule(ui, card);
    // Google Play Store.
    space(ui, 12.0);
    let how = "FullApp doesn't upload builds to Google Play: build the app with `flutter build appbundle`, then upload the .aab in the Google Play Console.";
    if store(app, ui, x, GOOGLE_PLAY, "Google Play Store", PLAY_STORE_TUTORIAL, PLAY_STORE_DOCS, "Deploy to Play Store", how) {
        space(ui, 17.5);
        banner(ui, x, PACKAGE_BANNER, "", Id::new("mobile-deployment-package"));
        space(ui, 16.0);
        play_console(app, ui, x);
        space(ui, 16.0);
        advanced(app, ui, x);
        space(ui, 16.0);
        history(ui, x, "play-store");
    }
    space(ui, 38.0);
}

/// « Version ⓘ », its help, App Version (x.y.z or x.y.z+n; an invalid one is red and dropped when left) and Build
/// Number (digits only).
fn version(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    space(ui, 11.5);
    let r = row(ui, 18.0);
    let t = text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, "Version", bold(SECTION), TEXT);
    info(ui, t.right() + 8.0, r.center().y, Id::new("mobile-deployment-version-info"), TIP_VERSION);
    space(ui, 3.5);
    let r = row(ui, 17.0);
    text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, VERSION_HELP, body(BODY), MUTED);
    space(ui, 14.5);
    let r = row(ui, LABEL_ROW);
    kit::label(ui, x, r.center().y, "App Version (Version Name)", false);
    kit::label(ui, x + 264.0, r.center().y, "Build Number (Version Code)", false);
    space(ui, 6.0);
    let r = row(ui, FIELD);
    let p = app.project.scope();
    let id = Id::new("mobile-deployment-version");
    let saved = value(p, &setting::deploy::VERSION);
    let shown = kit::draft(ui, id, &saved);
    let border = if shown.is_empty() || version_valid(&shown) { Border::Normal } else { Border::Error };
    let e = field(ui, Rect::from_min_size(pos2(x, r.top()), vec2(248.0, FIELD)), id, &saved, "1.0.0", HINT, kit::any, border, true);
    if e.changed && (e.text.is_empty() || version_valid(&e.text)) { put(p, &setting::deploy::VERSION, e.text.clone()); }
    let saved = value(p, &setting::deploy::BUILD);
    let e = field(ui, Rect::from_min_size(pos2(x + 264.0, r.top()), vec2(248.0, FIELD)), Id::new("mobile-deployment-build"), &saved, "", HINT, kit::digits, Border::Normal, true);
    if e.changed { put(p, &setting::deploy::BUILD, e.text); }
    space(ui, 19.5);
}

/// App Store Connect: Issuer ID, Private Key (a .p8 file), Key ID and App ID (ten digits), its state at the right.
fn app_store_connect(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    let setup = app_store_setup(&app.project);
    card(ui, x, "app-store-connect", KEY_ROUND, "App Store Connect", ASC_HELP, true, |ui, right, cy| status(ui, right, cy, setup), 24.0, |ui, cx, _| {
        let p = app.project.scope();
        space(ui, 22.0);
        let r = row(ui, LABEL_ROW);
        label_tip(ui, cx, r.center().y, "Issuer ID", Id::new("mobile-deployment-tip-issuer"), TIP_ISSUER);
        label_tip(ui, cx + HALF + 16.0, r.center().y, "Private Key", Id::new("mobile-deployment-tip-private-key"), TIP_PRIVATE_KEY);
        space(ui, 6.0);
        let r = row(ui, FIELD);
        text_field(ui, p, Rect::from_min_size(pos2(cx, r.top()), vec2(HALF, FIELD)), &setting::deploy::ASC_ISSUER);
        upload(ui, p, Rect::from_min_size(pos2(cx + HALF + 16.0, r.top()), vec2(HALF, FIELD)), &setting::deploy::ASC_PRIVATE_KEY, "Upload Private Key", "Private Key", &["p8"]);
        space(ui, 17.0);
        let r = row(ui, LABEL_ROW);
        label_tip(ui, cx, r.center().y, "Key ID", Id::new("mobile-deployment-tip-key-id"), TIP_KEY_ID);
        label_tip(ui, cx + HALF + 16.0, r.center().y, "App ID", Id::new("mobile-deployment-tip-app-id"), TIP_APP_ID);
        space(ui, 6.0);
        let r = row(ui, FIELD);
        text_field(ui, p, Rect::from_min_size(pos2(cx, r.top()), vec2(HALF, FIELD)), &setting::deploy::ASC_KEY_ID);
        // App ID: ten digits or nothing (the original refused to empty it once set: FullApp lets it be emptied).
        let id = Id::new("mobile-deployment-app-id");
        let saved = value(p, &setting::deploy::APP_ID);
        let shown = kit::draft(ui, id, &saved);
        let border = if app_id_valid(&shown) { Border::Normal } else { Border::Error };
        let e = field(ui, Rect::from_min_size(pos2(cx + HALF + 16.0, r.top()), vec2(HALF, FIELD)), id, &saved, "", HINT, kit::any, border, false);
        if e.changed && app_id_valid(&e.text) { put(p, &setting::deploy::APP_ID, e.text); }
    });
}

/// A field saved at each keystroke.
fn text_field(ui: &mut Ui, p: &mut Project, rect: Rect, field_key: &setting::Key) {
    let saved = value(p, field_key);
    let e = field(ui, rect, Id::new(("mobile-deployment-field", field_key.name())), &saved, "", HINT, kit::any, Border::Normal, false);
    if e.changed { put(p, field_key, e.text); }
}

/// The privacy manifest: « n APIs declared » at the right; open, a switch per required reason API and, on, its
/// reason; the link to Apple's page.
fn privacy(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    let n = declared(&app.project);
    let count = match n { 0 => "No APIs declared".to_string(), 1 => "1 API declared".to_string(), n => format!("{n} APIs declared") };
    card(ui, x, "privacy-manifest", SHIELD_CHECK, "Privacy Manifest", PRIVACY_HELP, false,
        |ui, right, cy| { text(ui, pos2(right, cy), Align2::RIGHT_CENTER, &count, body(BODY), MUTED); }, 25.0, |ui, cx, _| {
        let p = app.project.scope();
        space(ui, 20.5);
        for (i, api) in APIS.iter().enumerate() {
            if i > 0 { space(ui, 8.0); }
            let r = row(ui, 32.0);
            let cy = r.center().y;
            let on = api_on(p, api);
            if let Some(v) = switch_at(ui, cx, cy, Id::new(("mobile-deployment-api", api.id)), api.label, on, &api.tooltip()) {
                api.key().set(p, v);
            }
            if on {
                let current = api.reasons.iter().position(|r| *r == api_reason(p, api));
                let rect = Rect::from_min_size(pos2(cx + 292.0, r.top()), vec2(140.0, FIELD));
                if let Some(i) = select(ui, rect, Id::new(("mobile-deployment-reason", api.id)), current, api.reasons, "Reason") {
                    api.reason_key().set(p, api.reasons[i]);
                }
            }
        }
        space(ui, 17.5);
        let r = row(ui, 17.0);
        let (_, clicked) = link(ui, cx, r.center().y, "About required reason APIs", Id::new("mobile-deployment-reason-docs"));
        if clicked { ui.ctx().open_url(egui::OpenUrl::new_tab(REASON_DOCS)); }
    });
}

/// Deployment History, folded at first: no deployment is made from FullApp.
fn history(ui: &mut Ui, x: f32, id: &str) {
    card(ui, x, &format!("{id}-history"), HISTORY, "Deployment History", "", false, |_, _, _| {}, 24.0, |ui, cx, _| {
        space(ui, 22.0);
        let r = row(ui, 17.0);
        text(ui, pos2(cx, r.center().y), Align2::LEFT_CENTER, NO_DEPLOYMENTS, body(BODY), MUTED);
    });
}

/// Google Play Console: the track (Unset until one is chosen) and the service account's credentials (.json).
fn play_console(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    let setup = play_setup(&app.project);
    card(ui, x, "google-play-console", KEY_ROUND, "Google Play Console", GPC_HELP, true, |ui, right, cy| status(ui, right, cy, setup), 24.0, |ui, cx, _| {
        let p = app.project.scope();
        space(ui, 22.0);
        let r = row(ui, LABEL_ROW);
        label_tip(ui, cx, r.center().y, "Google Play Track", Id::new("mobile-deployment-tip-track"), TIP_TRACK);
        let l = label_tip(ui, cx + HALF + 16.0, r.center().y, "Service Account Credentials", Id::new("mobile-deployment-tip-service"), TIP_SERVICE_ACCOUNT);
        let (_, clicked) = link(ui, l.right() + 8.0, r.center().y, "Instructions", Id::new("mobile-deployment-instructions"));
        if clicked { ui.ctx().open_url(egui::OpenUrl::new_tab(SERVICE_ACCOUNT_DOCS)); }
        space(ui, 6.0);
        let r = row(ui, FIELD);
        let track = value(p, &setting::deploy::TRACK);
        let current = TRACKS.iter().position(|t| t.eq_ignore_ascii_case(&track));
        if let Some(i) = select(ui, Rect::from_min_size(pos2(cx, r.top()), vec2(HALF, FIELD)), Id::new("mobile-deployment-track"), current, TRACKS, "Unset") {
            put(p, &setting::deploy::TRACK, TRACKS[i].to_lowercase());
        }
        upload(ui, p, Rect::from_min_size(pos2(cx + HALF + 16.0, r.top()), vec2(HALF, FIELD)), &setting::deploy::PLAY_SERVICE_ACCOUNT, "Upload Credentials", "Service Account Credentials", &["json"]);
    });
}

/// Advanced Settings: Upload Keystore (its file and alias), Changes not sent for review, Submit as draft.
fn advanced(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    card(ui, x, "play-advanced", SLIDERS, "Advanced Settings", "", false, |_, _, _| {}, 18.0, |ui, cx, _| {
        let p = app.project.scope();
        space(ui, 15.0);
        let r = row(ui, 30.0);
        let on = flag(p, &setting::deploy::UPLOAD_KEYSTORE);
        if let Some(v) = switch_at(ui, cx, r.center().y, Id::new("mobile-deployment-upload-keystore"), "Upload Keystore", on, TIP_UPLOAD_KEYSTORE) {
            put(p, &setting::deploy::UPLOAD_KEYSTORE, if v { "true" } else { "" });
        }
        if on {
            space(ui, 12.0);
            let r = row(ui, LABEL_ROW);
            label_tip(ui, cx, r.center().y, "Keystore File", Id::new("mobile-deployment-tip-keystore-file"), TIP_KEYSTORE_FILE);
            label_tip(ui, cx + HALF + 16.0, r.center().y, "Keystore Alias", Id::new("mobile-deployment-tip-keystore-alias"), TIP_KEYSTORE_ALIAS);
            space(ui, 6.0);
            let r = row(ui, FIELD);
            upload(ui, p, Rect::from_min_size(pos2(cx, r.top()), vec2(HALF, FIELD)), &setting::deploy::KEYSTORE, "Upload Keystore", "Keystore", &["jks", "keystore"]);
            let k = key(p, &setting::deploy::KEYSTORE_ALIAS);
            let saved = k.or(p, "mykey");
            let e = field(ui, Rect::from_min_size(pos2(cx + HALF + 16.0, r.top()), vec2(HALF, FIELD)), Id::new("mobile-deployment-alias"), &saved, "", HINT, kit::any, Border::Normal, false);
            if e.changed { k.set(p, e.text); }
            space(ui, 14.0);
        } else {
            space(ui, 2.0);
        }
        for (i, (field_key, name, tooltip)) in [(setting::deploy::CHANGES_NOT_SENT, "Changes not sent for review", TIP_CHANGES_NOT_SENT), (setting::deploy::SUBMIT_DRAFT, "Submit as draft", TIP_SUBMIT_DRAFT)].into_iter().enumerate() {
            if i > 0 { space(ui, 1.0); }
            let r = row(ui, 30.0);
            if let Some(v) = switch_at(ui, cx, r.center().y, Id::new(("mobile-deployment-switch", field_key.name())), name, flag(p, &field_key), tooltip) {
                put(p, &field_key, if v { "true" } else { "" });
            }
        }
    });
}

// ------------------------------------------------------------------------------------------------ tests

#[cfg(test)]
mod tests {
    use super::*;

    fn blank() -> Project { crate::model::project_from_template("Blank", "mytesta") }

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
        let files = crate::codegen::all_files(&p);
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
        crate::dev_environment::add_environment(&mut p, "Staging");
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
        let files = crate::codegen::all_files(&p);
        assert!(files.iter().any(|f| f.path == PRIVACY_MANIFEST && f.text == m));
    }

    #[test]
    fn the_xcode_project_lists_the_privacy_manifest_once() {
        let pbx = crate::platform_scaffold::files(&blank()).into_iter().find(|(p, _)| p == PBXPROJ).map(|(_, b)| String::from_utf8(b).unwrap()).unwrap();
        let patched = xcode_with_privacy(&pbx);
        assert_eq!(patched.matches("PrivacyInfo.xcprivacy").count(), 6, "{patched}");
        assert!(patched.contains(&format!("{PRIVACY_BUILD_FILE} /* PrivacyInfo.xcprivacy in Resources */,")));
        assert_eq!(xcode_with_privacy(&patched), patched);
    }

    #[test]
    fn the_upload_keystore_signs_the_release_without_a_password_in_the_files() {
        let mut p = blank();
        let gradle = |p: &Project| crate::codegen::all_files(p).into_iter().find(|f| f.path == "android/app/build.gradle").unwrap().text;
        assert!(gradle(&p).contains("signingConfig signingConfigs.debug") && !gradle(&p).contains("keystoreProperties"));
        setting::deploy::UPLOAD_KEYSTORE.set(&mut p, true);
        assert!(key_properties(&p).is_none(), "no file chosen: debug keys");
        setting::deploy::KEYSTORE.set(&mut p, "/home/me/keys/upload.jks");
        let props = key_properties(&p).unwrap();
        assert!(props.contains("storeFile=/home/me/keys/upload.jks\nkeyAlias=mykey\n"), "{props}");
        assert!(!props.contains("Password="), "{props}");
        setting::deploy::KEYSTORE_ALIAS.set(&mut p, "upload");
        let files = crate::codegen::all_files(&p);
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
        let back = crate::model::project_from_json(&crate::model::project_to_json(&p)).unwrap();
        for (k, v) in &p.settings {
            if k.starts_with(crate::project_setting::deploy::PREFIX) || k.starts_with(crate::project_setting::privacy::PREFIX) { assert_eq!(back.settings.get(k), Some(v), "{k}"); }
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
        std::fs::write(out, crate::model::project_to_json(&sample())).unwrap();
    }

    #[test]
    fn the_export_writes_the_manifest_into_the_xcode_project_and_signs_android() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/test-scratch/mobile-deployment-export");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let p = sample();
        crate::codegen::export_report(&p, &dir).unwrap();
        let read = |f: &str| std::fs::read_to_string(dir.join(f)).unwrap_or_else(|e| panic!("{f}: {e}"));
        assert!(read("pubspec.yaml").contains("\nversion: 1.0.3+2\n"));
        assert!(read(PRIVACY_MANIFEST).contains("<string>E174.1</string>"));
        assert_eq!(read(PBXPROJ).matches("PrivacyInfo.xcprivacy").count(), 6);
        assert!(read("android/key.properties").contains("keyAlias=upload"));
        assert!(read("android/.gitignore").lines().any(|l| l == "key.properties"));
        assert!(read("android/app/build.gradle").contains("signingConfigs.release"));
        // Exported again into the same folder: the Xcode project lists it once.
        crate::codegen::export_report(&p, &dir).unwrap();
        assert_eq!(read(PBXPROJ).matches("PrivacyInfo.xcprivacy").count(), 6);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod ui_tests {
    use crate::settings_parity::{parse_state, render};

    fn texts(state: serde_json::Value) -> String {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/test-scratch/mobile-deployment");
        let mut state = state;
        state["section"] = "Mobile Deployment".into();
        let state = parse_state(&state).unwrap();
        let file = render(&state, &dir).unwrap();
        std::fs::read_to_string(file.with_extension("txt")).unwrap()
    }

    #[test]
    fn the_page_shows_the_originals_parts() {
        let t = texts(serde_json::json!({"capture": "top"}));
        for s in ["\tMobile Deployment", "\tDeployment Source", "\tVersion", "\tApp Store", "\tDeploy to App Store", "\tApp Store Connect", "\tNot set up", "\tPrivacy Manifest", "\tNo APIs declared", "\tGoogle Play Store"] {
            assert!(t.contains(s), "{s}: {t}");
        }
        let t = texts(serde_json::json!({"capture": "bottom", "steps": [{"scroll": -2000}, {"click": "Advanced Settings"}, {"scroll": -2000}, {"click": "Upload Keystore"}]}));
        assert!(t.contains("\tKeystore Alias") && t.contains("\tmykey") && t.contains("\tUnset"), "{t}");
    }

    #[test]
    fn app_version_drops_an_invalid_value_and_takes_1_0_3_plus_2() {
        let t = texts(serde_json::json!({"capture": "v1", "steps": [{"click_at": [533, 272]}, {"type": "abc"}, {"blur": true}]}));
        assert!(!t.lines().any(|l| l.ends_with("\tabc")), "{t}");
        let t = texts(serde_json::json!({"capture": "v2", "steps": [{"click_at": [533, 272]}, {"type": "1.0.3+2"}, {"blur": true}]}));
        assert!(t.lines().any(|l| l.ends_with("\t1.0.3+2")), "{t}");
        let t = texts(serde_json::json!({"capture": "b", "steps": [{"click_at": [797, 272]}, {"type": "-1a"}, {"blur": true}]}));
        assert!(t.lines().any(|l| l.ends_with("\t1")), "{t}");
    }

    #[test]
    fn app_id_can_be_emptied_and_sets_the_status() {
        let t = texts(serde_json::json!({"capture": "a1", "settings": {"deploy.app_id": "0000000000"}, "steps": [{"click_at": [1169, 586]}, {"key": "End"}, {"key": "Backspace", "times": 10}, {"blur": true}]}));
        assert!(!t.contains("0000000000") && t.contains("\tNot set up"), "{t}");
        let t = texts(serde_json::json!({"capture": "a2", "steps": [{"click_at": [1169, 586]}, {"type": "123"}, {"blur": true}]}));
        assert!(!t.lines().any(|l| l.ends_with("\t123")) && t.contains("\tNot set up"), "{t}");
        let t = texts(serde_json::json!({"capture": "a3", "steps": [{"click_at": [673, 515]}, {"type": "abc"}, {"blur": true}]}));
        assert!(t.contains("\tIncomplete"), "{t}");
    }

    #[test]
    fn a_reason_is_kept_when_its_api_is_turned_off_and_on() {
        let t = texts(serde_json::json!({"capture": "r", "settings": {"privacy.api.file_timestamp": "true", "privacy.api.file_timestamp.reason": "DDA9.1"},
            "steps": [{"click": "Privacy Manifest"}, {"scroll": -201}, {"click": "File timestamp APIs"}, {"click": "File timestamp APIs"}]}));
        assert!(t.contains("\tDDA9.1") && t.contains("\t1 API declared"), "{t}");
    }
}
