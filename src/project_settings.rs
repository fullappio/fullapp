//! Working project setup tools. Remote operations are explicit, asynchronous and report actual responses.
use crate::{
    app::*,
    model::*,
    settings::{get, rows, set_rows},
};
use egui::{vec2, RichText, Ui};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    path::Path,
    sync::{Arc, Mutex},
};

fn note(ui: &mut Ui, text: impl Into<String>) {
    ui.add(egui::Label::new(RichText::new(text.into()).color(MUTED).size(12.0)).wrap());
}
fn heading(ui: &mut Ui, text: &str) {
    ui.add_space(8.0);
    ui.label(RichText::new(text).strong().size(15.0));
    ui.separator();
}
fn text(p: &mut Project, ui: &mut Ui, key: &str, label: &str, default: &str, secret: bool) {
    ui.label(label);
    let mut value = get(p, key, default);
    if ui
        .add(
            egui::TextEdit::singleline(&mut value)
                .password(secret)
                .desired_width(f32::INFINITY),
        )
        .changed()
    {
        p.settings.insert(key.into(), value);
    }
}
fn toggle(p: &mut Project, ui: &mut Ui, key: &str, label: &str, default: bool) {
    let mut value = get(p, key, if default { "true" } else { "false" }) == "true";
    if ui.checkbox(&mut value, label).changed() {
        p.settings.insert(key.into(), value.to_string());
    }
}
fn choice(p: &mut Project, ui: &mut Ui, key: &str, label: &str, options: &[&str], default: &str) {
    ui.label(label);
    let mut value = get(p, key, default);
    egui::ComboBox::from_id_salt(key)
        .selected_text(&value)
        .width(ui.available_width())
        .show_ui(ui, |ui| {
            for option in options {
                ui.selectable_value(&mut value, option.to_string(), *option);
            }
        });
    if value != get(p, key, default) {
        p.settings.insert(key.into(), value);
    }
}
fn draft(ui: &mut Ui, name: &str, hint: &str) -> String {
    let id = ui.id().with(name);
    let mut value = ui
        .ctx()
        .data_mut(|d| d.get_temp::<String>(id).unwrap_or_default());
    ui.add(
        egui::TextEdit::singleline(&mut value)
            .hint_text(hint)
            .desired_width(f32::INFINITY),
    );
    ui.ctx().data_mut(|d| d.insert_temp(id, value.clone()));
    value
}
pub(crate) fn message(ui: &mut Ui, message: impl Into<String>) {
    ui.ctx()
        .data_mut(|d| d.insert_temp(egui::Id::new("project-setup-message"), message.into()));
}

#[derive(Default)]
struct Job {
    running: bool,
    result: Option<Result<Value, String>>,
}
pub(crate) fn remote(
    ui: &mut Ui,
    id: &str,
    label: &str,
    work: impl FnOnce() -> Result<Value, String> + Send + 'static,
) -> Option<Value> {
    let id = ui.id().with(id);
    let state = ui.ctx().data_mut(|d| {
        d.get_temp::<Arc<Mutex<Job>>>(id).unwrap_or_else(|| {
            let state = Arc::new(Mutex::new(Job::default()));
            d.insert_temp(id, state.clone());
            state
        })
    });
    let mut job = state.lock().unwrap();
    if ui
        .add_enabled(!job.running, egui::Button::new(label))
        .clicked()
    {
        job.running = true;
        job.result = None;
        let state = state.clone();
        let ctx = ui.ctx().clone();
        std::thread::spawn(move || {
            let result = work();
            let mut job = state.lock().unwrap();
            job.result = Some(result);
            job.running = false;
            ctx.request_repaint();
        });
    }
    if job.running {
        ui.spinner();
        note(ui, "Request in progress…");
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(100));
    }
    if let Some(result) = job.result.take() {
        match result {
            Ok(value) => return Some(value),
            Err(error) => message(ui, format!("Request failed: {error}")),
        }
    }
    None
}

/// Call a project service without forwarding credentials through redirects.
pub fn request(
    url: &str,
    headers: &[(String, String)],
    body: Option<Value>,
) -> Result<Value, String> {
    use fullapp_kit::http::{Url, client_without_redirects, read_limited};
    use std::time::Duration;

    const CONNECTION_ERROR: &str = "Could not reach the server (connection error or timeout).";
    const MAX_RESPONSE_BYTES: usize = 32 * 1024 * 1024;

    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("Enter an http:// or https:// URL.".into());
    }
    let url = Url::parse(url).map_err(|_| CONNECTION_ERROR.to_owned())?;
    let client = client_without_redirects().map_err(|_| CONNECTION_ERROR.to_owned())?;
    let mut request = match &body {
        Some(body) => client.post(url.clone()).json(body),
        None => client.get(url.clone()),
    }
    .timeout(Duration::from_secs(30));
    for (name, value) in headers {
        request = request.header(name.as_str(), value.as_str());
    }
    let response = request.send().map_err(|_| CONNECTION_ERROR.to_owned())?;
    let status = response.status().as_u16();
    let bytes = read_limited(response, MAX_RESPONSE_BYTES).map_err(|error| {
        if error.kind() == std::io::ErrorKind::InvalidData {
            format!("HTTP {status}: the response exceeds the download limit.")
        } else {
            CONNECTION_ERROR.to_owned()
        }
    })?;
    let value: Value = serde_json::from_str(&String::from_utf8_lossy(&bytes))
        .map_err(|_| format!("HTTP {status}: the server did not return JSON."))?;
    if !(200..300).contains(&status) {
        let detail = value
            .pointer("/error/message")
            .or_else(|| value.get("message"))
            .and_then(Value::as_str)
            .filter(|detail| !mentions_credentials(detail, &url, headers, body.as_ref()))
            .unwrap_or("Request rejected");
        return Err(format!(
            "HTTP {status}: {}",
            detail.chars().take(240).collect::<String>()
        ));
    }
    Ok(value)
}

fn mentions_credentials(
    detail: &str,
    url: &fullapp_kit::http::Url,
    headers: &[(String, String)],
    body: Option<&Value>,
) -> bool {
    let contains = |value: &str| !value.is_empty() && detail.contains(value);
    headers.iter().any(|(name, value)| {
        contains(value)
            || (name.eq_ignore_ascii_case("authorization")
                && value.split_whitespace().nth(1).is_some_and(contains))
    }) || contains(url.username())
        || url.password().is_some_and(contains)
        || url.query_pairs().any(|(_, value)| contains(&value))
        || url.query().is_some_and(|query| {
            query.split('&').any(|pair| {
                pair.split_once('=').is_some_and(|(_, value)| contains(value))
            })
        })
        || body
            .and_then(|body| body.get("key"))
            .and_then(Value::as_str)
            .is_some_and(contains)
}

pub fn content(app: &mut FlowApp, ui: &mut Ui, section: &str, tab: usize) -> bool {
    let handled = match section {
        "Collaboration" => {
            collaboration(app, ui, tab);
            true
        }
        "Languages" => {
            languages(app, ui, tab);
            true
        }
        "Dev Environments" => {
            environment(app, ui, tab);
            true
        }
        "Supabase" => {
            supabase(app, ui, tab);
            true
        }
        _ => false,
    };
    if handled {
        if app.root().is_none() {
            if let Some(page) = app.project.pages.first() {
                app.editing = Editing::Page(page.id);
                app.selected = None;
            }
        }
        if let Some(text) = ui
            .ctx()
            .data_mut(|d| d.get_temp::<String>(egui::Id::new("project-setup-message")))
        {
            ui.add_space(12.0);
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                note(ui, text);
                if ui.small_button("Dismiss").clicked() {
                    ui.ctx()
                        .data_mut(|d| d.remove::<String>(egui::Id::new("project-setup-message")));
                }
            });
        }
    }
    handled
}

fn languages(app: &mut FlowApp, ui: &mut Ui, _tab: usize) {
    crate::translation_editor::page(app, ui);
}

/// Local adapter for FlutterFlow's Google Translate operation. The original uses
/// an authenticated service; this standalone build requires a Google API key.
pub(crate) fn translate_dialog(p: &mut Project, ui: &mut Ui, scope: &str) {
    note(ui, "Automatic translation uses Google Cloud Translation. This standalone app requires your Google API key.");
    text(p, ui, "lang.api_key", "Google Translation API key", "", true);
    let key = get(p, "lang.api_key", "");
    let codes = crate::localization::codes(p);
    let primary = get(p, "lang.default", &codes[0]);
    let sources = crate::localization::sources(p).into_iter()
        .filter(|s| crate::translation_editor::in_scope(s, scope)).collect::<Vec<_>>();
    let pending = codes.iter().filter(|c| **c != primary).flat_map(|locale| {
        // Locked languages, a section's locked column and locked texts stay as they are (languages_page).
        sources.iter().filter(|s| crate::languages_page::translatable(p, s, scope, locale))
            .map(|s| (locale.clone(), s.clone(), crate::localization::translation(p, s, locale))).collect::<Vec<_>>()
    }).collect::<Vec<_>>();
    let ready = !key.is_empty() && !pending.is_empty();
    ui.add_space(8.0);
    note(ui, "Fixed texts are preserved. The selected texts are sent to Google when you click Translate.");
    ui.add_enabled_ui(ready, |ui| {
        if let Some(value) = remote(ui, &format!("translate-{}-{scope}",p.package_name), "Translate", move || {
            let mut results = vec![];
            for locale in codes.iter().filter(|c| **c != primary) {
                let entries = pending.iter().filter(|(code,_,_)| code == locale).collect::<Vec<_>>();
                for batch in entries.chunks(64) {
                    let body = json!({"q":batch.iter().map(|(_,s,_)|s.text.clone()).collect::<Vec<_>>(),"source":primary.split('_').next().unwrap_or("en"),"target":locale.split('_').next().unwrap_or("en"),"format":"text","key":key});
                    let response = request("https://translation.googleapis.com/language/translate/v2", &[], Some(body))?;
                    let values = response.pointer("/data/translations").and_then(Value::as_array).ok_or("Google returned no translations.")?;
                    if values.len() != batch.len() { return Err("Google returned an incomplete translation batch.".into()); }
                    for ((_,source,before),value) in batch.iter().zip(values) {
                        let translated = value["translatedText"].as_str().unwrap_or("");
                        if translated.trim().is_empty() || crate::localization::variable_issues(&source.text, translated).any() {
                            return Err("Google returned empty text or changed a variable. No translations were applied.".into());
                        }
                        results.push(json!({"locale":locale,"key":source.key,"before":before,"text":translated}));
                    }
                }
            }
            Ok(json!(results))
        }) {
            let count=crate::translation_editor::apply_results(p,&value);
            message(ui, format!("{count} translations updated."));
        }
    });
    if !ready { note(ui, "Add another language and enter a Google API key to translate."); }
}

pub const PERMISSION_NAMES: &[&str] = &[
    "Camera",
    "Microphone",
    "Photo Library",
    "Location",
    "Background Location",
    "Contacts",
    "Calendar",
    "Bluetooth",
    "Notifications",
    "Photo Library Add",
    "Speech Recognition",
    "Motion",
    "Face ID",
    "App Tracking",
    "Storage",
    "Media Video",
    "Media Audio",
    "Exact Alarms",
];

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Permission {
    pub name: String,
    pub ios: Option<String>,
    pub android: Option<String>,
    pub message: String,
    pub max_sdk: String,
}

/// Features with FlutterFlow's built-in permission flow keep their rows enabled.
pub fn required_permissions(p: &Project) -> Vec<&'static str> {
    let mut required = std::collections::BTreeSet::new();
    if crate::variable_sources::uses_global(p, "Current Device Location") { required.insert("Location"); }
    let mut visit = |actions: &[Action]| {
        crate::actions::walk(actions, &mut |action| {
            if let Action::Do(call) = action {
                match call.kind.as_str() {
                    "upload_save_media" => {
                        if call.get("source") != "Gallery" {
                            required.insert("Camera");
                            if call.get("media") != "Image" { required.insert("Microphone"); }
                        }
                        if call.get("source") != "Camera" { required.insert("Photo Library"); }
                    }
                    "start_audio_recording" => { required.insert("Microphone"); }
                    _ => {},
                }
            }
        });
    };
    for page in &p.pages {
        visit(&page.on_load);
        visit(&page.on_dispose);
        page.root.walk(&mut |node| { for flow in &node.flows { visit(&flow.actions); } });
    }
    for component in &p.components {
        component.root.walk(&mut |node| { for flow in &node.flows { visit(&flow.actions); } });
    }
    required.into_iter().collect()
}

/// The declarations a permission needs besides its main one (`settings::permission_info`), as permission_handler
/// reads them: (label, Info.plist key) for iOS and (label, AndroidManifest name, maxSdkVersion) for Android.
/// Bluetooth scans and connects from Android 12 (the older BLUETOOTH and BLUETOOTH_ADMIN below it), a fine location
/// comes with the coarse one Android 12 lets the person choose instead, a calendar is written as well as read, and
/// iOS before 17 reads the calendar's older key.
pub fn companion_permissions(name: &str) -> (&'static [(&'static str, &'static str)], &'static [(&'static str, &'static str, &'static str)]) {
    match name {
        "Bluetooth" => (&[], &[
            ("scan", "android.permission.BLUETOOTH_SCAN", ""),
            ("Android 11 and below", "android.permission.BLUETOOTH", "30"),
            ("Android 11 and below, admin", "android.permission.BLUETOOTH_ADMIN", "30"),
        ]),
        "Location" => (&[], &[("coarse", "android.permission.ACCESS_COARSE_LOCATION", "")]),
        "Calendar" => (&[("iOS 16 and below", "NSCalendarsUsageDescription")], &[("write", "android.permission.WRITE_CALENDAR", "")]),
        _ => (&[], &[]),
    }
}

pub fn permissions(p: &Project) -> Vec<Permission> {
    let mut all = vec![];
    let required = required_permissions(p);
    for name in PERMISSION_NAMES {
        if !required.contains(name) && get(p, &format!("perm.{name}"), "false") != "true" {
            continue;
        }
        let (ios, android, default) = crate::settings::permission_info(name);
        let mut message = get(p, &format!("perm.{name}.message"), default);
        if message.trim().is_empty() {
            message = default.into();
        }
        let permission = Permission {
            name: name.to_string(),
            ios: ios
                .filter(|_| required.contains(name) || get(p, &format!("perm.{name}.ios"), "true") == "true")
                .map(str::to_string),
            android: android
                .filter(|_| required.contains(name) || get(p, &format!("perm.{name}.android"), "true") == "true")
                .filter(|_| *name != "Photo Library" || get(p, "android.broad_media", "false") == "true")
                .map(str::to_string),
            message,
            max_sdk: get(p, &format!("perm.{name}.max_sdk"), ""),
        };
        // What the platform asks for besides the permission's main declaration (`companion_permissions`), with the
        // same message, on the platforms the permission is declared on.
        let (ios_more, android_more) = companion_permissions(name);
        let more: Vec<Permission> = ios_more.iter().filter(|_| permission.ios.is_some())
            .map(|(label, key)| Permission { name: format!("{name} ({label})"), ios: Some(key.to_string()), android: None, message: permission.message.clone(), max_sdk: String::new() })
            .chain(android_more.iter().filter(|_| permission.android.is_some())
                .map(|(label, key, max_sdk)| Permission { name: format!("{name} ({label})"), ios: None, android: Some(key.to_string()), message: String::new(), max_sdk: max_sdk.to_string() }))
            .collect();
        all.push(permission);
        all.extend(more);
    }
    if all.iter().any(|permission| permission.name == "Photo Library")
        && (required.contains(&"Photo Library") || get(p, "perm.Photo Library.android", "true") == "true") {
        // Original warning at 0x41859f0 gates broad media on Android 33+.
        all.push(Permission {
            name: "Photo Library (Android 32 and below)".into(), ios: None,
            android: Some("android.permission.READ_EXTERNAL_STORAGE".into()),
            message: String::new(), max_sdk: crate::platform_settings::ANDROID_LEGACY_PHOTO_MAX_API.to_string(),
        });
    }
    for row in rows(p, "perm.custom") {
        if row.len() < 4 || (row[1].trim().is_empty() && row[2].trim().is_empty()) || row[3].trim().is_empty() {
            continue;
        }
        all.push(Permission {
            name: row[0].clone(),
            ios: (!row[1].trim().is_empty()).then(|| row[1].trim().to_string()),
            // « android.permission. » with no name (an import's, as FlutterFlow keeps it) asks for nothing on Android.
            android: (!row[2].trim().is_empty() && !row[2].trim().ends_with('.')).then(|| {
                if row[2].contains('.') { row[2].trim().into() }
                else { format!("android.permission.{}", row[2].trim()) }
            }),
            message: row[3].clone(),
            max_sdk: row.get(4).cloned().unwrap_or_default(),
        });
    }
    all
}

fn xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

pub fn permission_fragments(perms: &[Permission]) -> (String, String) {
    let mut plist = BTreeMap::new();
    let mut manifest = BTreeMap::new();
    for p in perms {
        if let Some(key) = &p.ios {
            if !key.is_empty() {
                plist.insert(
                    key.clone(),
                    format!(
                        "\t<key>{}</key>\n\t<string>{}</string>\n",
                        xml(key),
                        xml(&p.message)
                    ),
                );
            }
        }
        if let Some(key) = &p.android {
            if !key.is_empty() {
                manifest.insert(
                    key.clone(),
                    format!(
                        "    <uses-permission android:name=\"{}\"{}/>\n",
                        xml(key),
                        p.max_sdk
                            .parse::<u32>()
                            .ok()
                            .map(|n| format!(" android:maxSdkVersion=\"{n}\""))
                            .unwrap_or_default()
                    ),
                );
            }
        }
    }
    (
        plist.into_values().collect(),
        manifest.into_values().collect(),
    )
}

/// Reconciles an owned block, including removals, while preserving unrelated platform configuration.
pub fn patch_permissions(dir: &Path, perms: &[Permission]) -> Vec<String> {
    let (plist, manifest) = permission_fragments(perms);
    let mut log = vec![];
    for (relative, fragment, ios) in [
        ("ios/Runner/Info.plist", plist, true),
        ("android/app/src/main/AndroidManifest.xml", manifest, false),
    ] {
        let path = dir.join(relative);
        let Ok(mut source) = std::fs::read_to_string(&path) else {
            continue;
        };
        let before = source.clone();
        let start = "<!-- FullApp permissions -->";
        let end = "<!-- /FullApp permissions -->";
        if let (Some(a), Some(b)) = (source.find(start), source.find(end)) {
            if b >= a {
                source.replace_range(a..b + end.len(), "");
            }
        }
        // Remove values managed by the earlier exporter, so disabling an old preset also works.
        for name in PERMISSION_NAMES {
            let (key, android, _) = crate::settings::permission_info(name);
            if ios {
                if let Some(key) = key {
                    let tag = format!("<key>{key}</key>");
                    if let Some(a) = source.find(&tag) {
                        if let Some(b) = source[a + tag.len()..].find("</string>") {
                            source.replace_range(a..a + tag.len() + b + 9, "");
                        }
                    }
                }
            } else if let Some(key) = android {
                let tag = format!("android:name=\"{key}\"");
                if let Some(pos) = source.find(&tag) {
                    if let (Some(a), Some(b)) = (
                        source[..pos].rfind("<uses-permission"),
                        source[pos..].find("/>"),
                    ) {
                        source.replace_range(a..pos + b + 2, "");
                    }
                }
            }
        }
        // Avoid blank-line accumulation on repeated exports.
        while source.contains("\n\n\n") {
            source = source.replace("\n\n\n", "\n\n");
        }
        if !fragment.is_empty() {
            let block = format!("{start}\n{fragment}{end}");
            let position = if ios {
                source.rfind("</dict>")
            } else {
                source
                    .find("<manifest")
                    .and_then(|a| source[a..].find('>').map(|b| a + b + 1))
            };
            if let Some(position) = position {
                source.insert_str(position, &block);
            }
        }
        if source != before && std::fs::write(&path, source).is_ok() {
            log.push(format!(
                "[CLI INFO] Permissions written to {}",
                path.display()
            ));
        }
    }
    let podfile = dir.join("ios/Podfile");
    if let Ok(mut source) = std::fs::read_to_string(&podfile) {
        let before = source.clone();
        let start = "# FullApp permission handlers";
        let end = "# /FullApp permission handlers";
        if let (Some(a), Some(b)) = (source.find(start), source.find(end)) {
            let a = source[..a].rfind('\n').unwrap_or(a);
            source.replace_range(a..b + end.len(), "");
        }
        let macros: Vec<_> = perms
            .iter()
            .filter(|p| p.ios.is_some())
            .filter_map(|p| match p.name.as_str() {
                "Camera" => Some("PERMISSION_CAMERA"),
                "Microphone" => Some("PERMISSION_MICROPHONE"),
                "Photo Library" => Some("PERMISSION_PHOTOS"),
                "Photo Library Add" => Some("PERMISSION_PHOTOS_ADD_ONLY"),
                "Location" | "Background Location" => Some("PERMISSION_LOCATION"),
                "Contacts" => Some("PERMISSION_CONTACTS"),
                "Calendar" => Some("PERMISSION_EVENTS_FULL_ACCESS"),
                "Bluetooth" => Some("PERMISSION_BLUETOOTH"),
                "Speech Recognition" => Some("PERMISSION_SPEECH_RECOGNIZER"),
                "Motion" => Some("PERMISSION_SENSORS"),
                "App Tracking" => Some("PERMISSION_APP_TRACKING_TRANSPARENCY"),
                _ => None,
            })
            .chain(
                perms
                    .iter()
                    .filter(|p| p.name == "Notifications")
                    .map(|_| "PERMISSION_NOTIFICATIONS"),
            )
            .collect();
        let mut macros = macros;
        macros.sort();
        macros.dedup();
        if !macros.is_empty() {
            if let Some(position) = source
                .find("post_install do |installer|")
                .map(|i| i + "post_install do |installer|".len())
            {
                let definitions = macros
                    .iter()
                    .map(|m| format!("'{m}=1'"))
                    .collect::<Vec<_>>()
                    .join(", ");
                let block=format!("\n  {start}\n  installer.pods_project.targets.each do |target|\n    target.build_configurations.each do |config|\n      config.build_settings['GCC_PREPROCESSOR_DEFINITIONS'] ||= ['$(inherited)']\n      config.build_settings['GCC_PREPROCESSOR_DEFINITIONS'] += [{definitions}]\n    end\n  end\n  {end}");
                source.insert_str(position, &block);
            }
        }
        while source.contains("\n\n\n") {
            source = source.replace("\n\n\n", "\n\n");
        }
        if source != before && std::fs::write(&podfile, source).is_ok() {
            log.push(format!(
                "[CLI INFO] Permission handlers written to {}",
                podfile.display()
            ));
        }
    }
    log
}

/// The AdMob app keys (Settings › AdMob) of a project with an AdBanner, in the platform files as the original writes
/// them: `com.google.android.gms.ads.APPLICATION_ID` meta-data in AndroidManifest.xml's `<application>`,
/// `GADApplicationIdentifier` in Info.plist (google_mobile_ads stops the app at launch without them). A block of its
/// own, replaced on every export and taken out once the project has no banner or no key (as `patch_permissions`).
pub fn patch_admob(p: &Project, dir: &Path) -> Vec<String> {
    let banner = crate::widgets::embed::uses_ad_banner(p);
    let key = |k: &str| Some(get(p, k, "").trim().to_string()).filter(|v| banner && !v.is_empty());
    let (start, end) = ("<!-- FullApp AdMob -->", "<!-- /FullApp AdMob -->");
    let mut log = vec![];
    for (relative, value, ios) in [
        ("android/app/src/main/AndroidManifest.xml", key("admob.android_app"), false),
        ("ios/Runner/Info.plist", key("admob.ios_app"), true),
    ] {
        let path = dir.join(relative);
        let Ok(mut source) = std::fs::read_to_string(&path) else { continue };
        let before = source.clone();
        // The block's lines, from the start of its first to the end of its last.
        let line_start = |s: &str, at: usize| s[..at].rfind('\n').map_or(0, |i| i + 1);
        if let (Some(a), Some(b)) = (source.find(start), source.find(end)) {
            if b >= a {
                let b = b + end.len() + usize::from(source[b + end.len()..].starts_with('\n'));
                source.replace_range(line_start(&source, a)..b, "");
            }
        }
        if let Some(value) = value {
            let (pad, entry, anchor) = if ios {
                ("\t", format!("<key>GADApplicationIdentifier</key>\n\t<string>{}</string>", xml(&value)), source.rfind("</dict>"))
            } else {
                ("        ", format!("<meta-data android:name=\"com.google.android.gms.ads.APPLICATION_ID\" android:value=\"{}\" />", xml(&value)), source.rfind("</application>"))
            };
            if let Some(position) = anchor {
                let position = line_start(&source, position);
                source.insert_str(position, &format!("{pad}{start}\n{pad}{entry}\n{pad}{end}\n"));
            }
        }
        if source != before && std::fs::write(&path, source).is_ok() {
            log.push(format!("[CLI INFO] AdMob app key written to {}", path.display()));
        }
    }
    log
}

#[derive(Clone, Debug)]
pub struct Dependency {
    pub name: String,
    pub version: String,
    pub sources: Vec<String>,
}

/// Read Dart import/export directives, skipping comments and ordinary strings.
pub fn imports(source: &str) -> Vec<String> {
    let bytes = source.as_bytes();
    let mut i = 0;
    let mut result = vec![];
    let mut directive = false;
    while i < bytes.len() {
        if bytes[i..].starts_with(b"//") {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if bytes[i..].starts_with(b"/*") {
            i += 2;
            let mut depth = 1;
            while i + 1 < bytes.len() && depth > 0 {
                if bytes[i..].starts_with(b"/*") {
                    depth += 1;
                    i += 2;
                } else if bytes[i..].starts_with(b"*/") {
                    depth -= 1;
                    i += 2;
                } else {
                    i += 1;
                }
            }
            continue;
        }
        if bytes[i] == b';' {
            directive = false;
            i += 1;
            continue;
        }
        if bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let word = &source[start..i];
            if word == "import" || word == "export" {
                directive = true;
            }
            continue;
        }
        if bytes[i] == b'\'' || bytes[i] == b'"' {
            let quote = bytes[i];
            i += 1;
            let start = i;
            while i < bytes.len() && bytes[i] != quote {
                if bytes[i] == b'\\' {
                    i += 1;
                }
                i += 1;
            }
            if directive {
                if let Some(uri) = source
                    .get(start..i)
                    .and_then(|s| s.strip_prefix("package:"))
                {
                    if let Some((name, _)) = uri.split_once('/') {
                        if !result.iter().any(|s| s == name) {
                            result.push(name.into());
                        }
                    }
                }
            }
            i = (i + 1).min(bytes.len());
            continue;
        }
        i += 1;
    }
    result
}

pub fn detected_dependencies(p: &Project) -> Vec<Dependency> {
    let mut dependencies = BTreeMap::<String, Dependency>::new();
    let mut add = |name: &str, version: &str, reason: String| {
        if name == p.package_name
            || name == "flutter"
            || name == "flutter_test"
            || name == "integration_test"
        {
            return;
        }
        let d = dependencies
            .entry(name.into())
            .or_insert_with(|| Dependency {
                name: name.into(),
                version: version.into(),
                sources: vec![],
            });
        if d.version == "any" && version != "any" {
            d.version = version.into();
        }
        if !d.sources.contains(&reason) {
            d.sources.push(reason);
        }
    };
    for (name, version) in [
        ("google_fonts", "6.3.3"),
        ("provider", "6.1.5"),
        ("shared_preferences", "2.5.3"),
        ("url_launcher", "6.3.1"),
    ] {
        add(name, version, "Generated application".into());
    }
    add("intl", "any", "Set from Variable formatting".into());
    if crate::codegen::uses_font_awesome(p) { add("font_awesome_flutter", "11.0.0", "Font Awesome icons".into()); }
    if crate::widgets::image::uses_cached_images(p) { add("cached_network_image", "3.4.1", "Cached images".into()); }
    // DividerCodeGen.requiredPackagesInternal (0x40b640): a line that isn't solid (version: pub.dev, 17/11/2026).
    if crate::widgets::divider::uses_styled_divider(p) { add("styled_divider", "1.0.6", "Divider Line Style".into()); }
    // Use Blur Hash (the App's template imports octo_image and flutter_blurhash; versions not
    // read from the App).
    if crate::widgets::image::uses_blur_hash(p) {
        add("octo_image", "2.1.0", "Blur Hash placeholder".into());
        add("flutter_blurhash", "0.8.2", "Blur Hash placeholder".into());
    }
    // TextField › Additional Properties › Mask (right/live/menu-tf-mask).
    fn masked(n: &crate::model::Node) -> bool { n.inspector.widget_fields.get("mask").is_some_and(|i| !i.value.is_empty() && i.value != "custom") || n.children.iter().any(masked) }
    if p.pages.iter().any(|pg| masked(&pg.root)) || p.components.iter().any(|c| masked(&c.root)) { add("mask_text_input_formatter", "2.9.0", "TextField mask".into()); }
    if crate::inspector_export::uses_animations(p) { add("flutter_animate", "4.5.0", "Widget animations".into()); }
    if crate::inspector_export::uses_query(p,crate::inspector::QueryKind::Collection) || crate::inspector_export::uses_query(p,crate::inspector::QueryKind::Document) {
        add("firebase_core", "4.15.2", "Backend Query".into()); add("cloud_firestore", "any", "Backend Query".into());
    }
    // A Google Map's Document markers read Firestore documents too.
    if crate::widgets::google_map::uses_firestore(p) {
        add("firebase_core", "4.15.2", "Google Map Document markers".into()); add("cloud_firestore", "any", "Google Map Document markers".into());
    }
    if crate::inspector_export::uses_query(p,crate::inspector::QueryKind::Supabase) { add("supabase_flutter", "^2.16.0", "Backend Query".into()); }
    if crate::inspector_export::uses_query(p,crate::inspector::QueryKind::Algolia) { add("http", "^1.2.2", "Algolia Backend Query".into()); }
    if crate::inspector_export::uses_sqlite(p) { add("sqflite", "2.3.3+1", "SQLite Backend Query".into()); }
    if crate::variable_sources::uses_global(p, "Current Device Location") { add("geolocator", "^14.1.2", "Current Device Location".into()); }
    if get(p, "firebase.remote_config", "false") == "true" || (get(p, "auth.enabled", "false") == "true" && get(p, "auth.type", "Firebase Auth") == "Firebase Auth") {
        add("firebase_core", "4.15.2", "Firebase variable sources".into());
    }
    if get(p, "firebase.remote_config", "false") == "true" { add("firebase_remote_config", "any", "Firebase Remote Config".into()); }
    for (name, version, reason) in crate::firebase_export::packages(p) { add(name, version, reason.into()); }
    if get(p, "auth.enabled", "false") == "true" && get(p, "auth.type", "Firebase Auth") == "Firebase Auth" { add("firebase_auth", "any", "Global authentication properties".into()); }
    if get(p, "revenuecat.enabled", "false") == "true" { add("purchases_flutter", "10.2.3", "RevenueCat variable sources".into()); }
    if !p.enums.is_empty() {
        add("collection", "1.19.1", "Enums".into());
    }
    if get(p, "state.secure_persisted", "false") == "true" {
        add("flutter_secure_storage", "any", "Secure persisted app state".into());
    }
    // TextCodeGen.requiredPackagesInternal (0x40c4a0), from the registry.
    for (name, version, label) in crate::widgets::text::packages(p) { add(name, version, label.into()); }
    for (name, version) in crate::codegen::widget_dependencies(p) {
        add(&name, &version, "Widgets / action flows / API calls".into());
    }
    // The original's FlutterFlowAdBanner (crate::widgets::embed); version: the original's dependency table (slot
    // @9ca78, the AdMob action's too).
    if crate::widgets::embed::uses_ad_banner(p) { add("google_mobile_ads", "8.0.0", "AdBanner".into()); }
    if get(p, "supabase.enabled", "false") == "true" {
        add("supabase_flutter", "^2.16.0", "Supabase integration".into());
    }
    for (name, version, reason) in crate::online_actions::packages(p) {
        add(name, version, reason.into());
    }
    for (name, version, reason) in crate::action_exports::packages(p) {
        add(name, version, reason.into());
    }
    for file in &p.custom_code {
        // Cloud functions aren't Dart of the app; excluded files aren't compiled.
        if file.category == "Cloud Functions" || file.category == crate::online_actions::EDGE || file.exclude {
            continue;
        }
        for name in imports(&file.source) {
            // A package FlutterFlow's custom code is written against whose newest major broke it: `any` resolved
            // google_sign_in 7, where `GoogleSignIn(scopes:, serverClientId:)` is gone (VocoStar's signlinkWithGoogle
            // didn't compile).
            let version = match name.as_str() { "google_sign_in" => "^6.2.1", _ => "any" };
            add(&name, version, crate::sources::source_path(file));
        }
    }
    for row in rows(p, "deps.detected") {
        if row.len() >= 3 {
            add(&row[0], &row[1], row[2].clone());
        }
    }
    for (name, version) in crate::settings::custom_dependencies(p) {
        let d = dependencies.entry(name.clone()).or_insert(Dependency {
            name,
            version: version.clone(),
            sources: vec![],
        });
        d.version = version;
        d.sources.push("Custom dependency".into());
    }
    dependencies.into_values().collect()
}

/// Scan the current local Flutter directory without traversing generated caches or symlink trees.
pub fn scan_dependencies(dir: &Path) -> Result<Vec<Vec<String>>, String> {
    if !dir.join("pubspec.yaml").is_file() {
        return Err("Choose a Flutter project folder containing pubspec.yaml.".into());
    }
    let mut versions = BTreeMap::new();
    let spec = std::fs::read_to_string(dir.join("pubspec.yaml")).map_err(|e| e.to_string())?;
    let mut in_deps = false;
    for line in spec.lines() {
        if !line.starts_with(' ') && !line.trim().is_empty() {
            in_deps = line.trim() == "dependencies:";
            continue;
        }
        if in_deps && line.starts_with("  ") && !line.starts_with("   ") {
            if let Some((name, version)) = line.trim().split_once(':') {
                let version = version.trim().trim_matches(['\'', '"']);
                versions.insert(
                    name.to_string(),
                    if version.is_empty() {
                        "any".into()
                    } else {
                        version.to_string()
                    },
                );
            }
        }
    }
    let mut out = vec![];
    fn visit(
        dir: &Path,
        root: &Path,
        versions: &BTreeMap<String, String>,
        out: &mut Vec<Vec<String>>,
        depth: usize,
    ) {
        if depth > 16 {
            return;
        }
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_symlink() {
                continue;
            }
            if kind.is_dir() {
                if !matches!(
                    entry.file_name().to_str(),
                    Some("build" | ".dart_tool" | ".git" | "node_modules")
                ) {
                    visit(&path, root, versions, out, depth + 1);
                }
            } else if path.extension().is_some_and(|s| s == "dart")
                && entry.metadata().is_ok_and(|m| m.len() < 2_000_000)
            {
                if let Ok(source) = std::fs::read_to_string(&path) {
                    for name in imports(&source) {
                        out.push(vec![
                            name.clone(),
                            versions.get(&name).cloned().unwrap_or("any".into()),
                            path.strip_prefix(root)
                                .unwrap_or(&path)
                                .display()
                                .to_string(),
                        ]);
                    }
                }
            }
        }
    }
    visit(&dir.join("lib"), dir, &versions, &mut out, 0);
    for (name, version) in versions {
        out.push(vec![name, version, "Current pubspec.yaml".into()]);
    }
    out.sort();
    out.dedup();
    Ok(out)
}

pub fn environments(p: &Project) -> Vec<String> {
    let mut names = vec!["Production".into(), "Development".into()];
    for row in rows(p, "env.manage") {
        if let Some(name) = row.first().map(|s| s.trim()).filter(|s| !s.is_empty()) {
            if !names.iter().any(|n| n == name) {
                names.push(name.into());
            }
        }
    }
    names
}

pub fn remove_environment(p: &mut Project, name: &str) {
    let names = environments(p);
    let Some(index) = names.iter().position(|n| n == name).filter(|n| *n >= 2) else {
        return;
    };
    for value in &mut p.env_values {
        if index < value.values.len() {
            value.values.remove(index);
        }
    }
    let mut managed = rows(p, "env.manage");
    managed.retain(|row| row.first().is_none_or(|n| n != name));
    set_rows(p, "env.manage", &managed);
    p.settings
        .retain(|key, _| !key.starts_with(&format!("environment.{name}.")));
    if p.current_env == name {
        p.current_env = "Production".into();
    }
}

pub fn connection_key(p: &Project, field: &str) -> String {
    let name = crate::schema::env_name(&p.current_env);
    if name == "Production" {
        field.into()
    } else {
        format!("environment.{name}.{field}")
    }
}
pub fn connection_value(p: &Project, field: &str) -> String {
    let key = connection_key(p, field);
    // Empty non-production values must stay empty, to avoid using production data accidentally.
    get(p, &key, "")
}

fn environment(app: &mut FlowApp, ui: &mut Ui, tab: usize) {
    if tab == 1 {
        crate::schema::env_values(app, ui);
        return;
    }
    if tab == 2 {
        let p = &mut app.project;
        heading(ui, "Flutter development setup");
        text(
            p,
            ui,
            "dev.flutter_version",
            "Preferred Flutter SDK version",
            "",
            false,
        );
        text(
            p,
            ui,
            "dev.dart_sdk",
            "Dart SDK constraint",
            ">=3.0.0 <4.0.0",
            false,
        );
        text(
            p,
            ui,
            "dev.sdk_path",
            "Custom Flutter SDK folder",
            "",
            false,
        );
        text(
            p,
            ui,
            "dev.export_path",
            "Local Flutter project folder",
            &app.local.export_dir,
            false,
        );
        choice(
            p,
            ui,
            "dev.build_mode",
            "Build mode",
            &["Debug", "Profile", "Release"],
            "Debug",
        );
        toggle(p, ui, "dev.auto_reload", "Auto hot reload", true);
        toggle(p, ui, "dev.auto_restart", "Auto hot restart", false);
        if ui.button("Apply setup and open Local Run").clicked() {
            let sdk = get(p, "dev.sdk_path", "");
            if !sdk.is_empty() {
                app.local.custom_sdk = sdk;
                app.local.detected = false;
            }
            let output = get(p, "dev.export_path", "");
            if !output.is_empty() {
                app.local.export_dir = output;
            }
            app.local.mode = match get(p, "dev.build_mode", "Debug").as_str() {
                "Profile" => 1,
                "Release" => 2,
                _ => 0,
            };
            app.local.auto_reload = get(p, "dev.auto_reload", "true") == "true";
            app.local.auto_restart = get(p, "dev.auto_restart", "false") == "true";
            app.local.open = true;
        }
        note(ui,"Local Run detects SDKs, checks prerequisites, runs Flutter Doctor, lists devices and manages export / run / hot reload. The Dart SDK constraint is written to pubspec.yaml.");
        return;
    }
    let p = &mut app.project;
    heading(ui, "Build environment");
    let names = environments(p);
    let mut active = crate::schema::env_name(&p.current_env).to_string();
    egui::ComboBox::from_id_salt("setup-current-env")
        .selected_text(&active)
        .width(ui.available_width())
        .show_ui(ui, |ui| {
            for name in &names {
                ui.selectable_value(&mut active, name.clone(), name);
            }
        });
    if active != crate::schema::env_name(&p.current_env) {
        p.current_env = active.clone();
    }
    note(ui,format!("Export and Local Run use {active}. Public environment values are compiled into environment_values.dart; private values remain on the backend."));
    toggle(p, ui, "env.test_mode", "Test mode", false);
    heading(ui, "Environments");
    let mut remove = None;
    for (index, name) in names.iter().enumerate() {
        ui.push_id(name, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(name).strong());
                if name == &active {
                    note(ui, "Current");
                }
                if index >= 2 && ui.button("Delete environment").clicked() {
                    remove = Some(name.clone());
                }
            });
            text(
                p,
                ui,
                &format!("environment.{name}.description"),
                "Description",
                "",
                false,
            );
            note(ui, format!("{} environment values", p.env_values.len()));
        });
    }
    if let Some(name) = remove {
        remove_environment(p, &name);
        message(
            ui,
            format!("{name} removed; other environment values were preserved."),
        );
    }
    heading(ui, "Add environment");
    let name = draft(ui, "new-environment", "For example: Staging");
    let valid = !name.trim().is_empty()
        && !names.iter().any(|n| n.eq_ignore_ascii_case(name.trim()))
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || c == ' ' || c == '_' || c == '-');
    if ui
        .add_enabled(valid, egui::Button::new("+ Add environment"))
        .clicked()
    {
        let mut managed = rows(p, "env.manage");
        managed.push(vec![name.trim().into(), String::new()]);
        set_rows(p, "env.manage", &managed);
        for value in &mut p.env_values {
            value.values.resize(names.len() + 1, String::new());
        }
        message(
            ui,
            format!(
                "{} added. Set its values in Environment Values.",
                name.trim()
            ),
        );
    }
}

/// The project as a branch keeps it: without the save time and the branches themselves.
fn branch_state(p: &Project) -> Project {
    let mut snapshot = p.clone();
    snapshot.updated=0;
    snapshot.settings.retain(|k, _| !k.starts_with("collab."));
    snapshot
}
/// A branch's snapshot as stored in the project's settings: a project file on one line (compact widgets, read back by
/// `model::project_from_json`). Older snapshots are format-1 files, read the same way.
fn branch_snapshot(p: &Project) -> String {
    serde_json::to_string(&crate::model::project_to_value(&branch_state(p))).unwrap()
}
/// A stored snapshot as the whole JSON of its project, to merge with another (`merge_json` compares like with like).
fn branch_value(snapshot: &str) -> Result<Value, String> {
    serde_json::to_value(crate::model::project_from_json(snapshot)?).map_err(|e| e.to_string())
}
fn branch_map(p: &Project, key: &str) -> BTreeMap<String, String> {
    serde_json::from_str(&get(p, key, "{}")).unwrap_or_default()
}

/// The branches saved with the project (`collab.snapshots`), by name.
pub fn branch_names(p: &Project) -> Vec<String> { branch_map(p, "collab.snapshots").into_keys().collect() }

pub fn create_branch(p: &mut Project, name: &str) -> Result<(), String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Enter a branch name.".into());
    }
    let active = get(p, "collab.current_branch", "main");
    let mut branches = branch_map(p, "collab.snapshots");
    if name == active || name == "main" || branches.contains_key(name) {
        return Err("A branch with that name already exists.".into());
    }
    let snapshot = branch_snapshot(p);
    branches.insert(active, snapshot.clone());
    branches.insert(name.into(), snapshot.clone());
    let mut bases = branch_map(p, "collab.bases");
    bases.insert(name.into(), snapshot);
    p.settings.insert(
        "collab.snapshots".into(),
        serde_json::to_string(&branches).unwrap(),
    );
    p.settings.insert(
        "collab.bases".into(),
        serde_json::to_string(&bases).unwrap(),
    );
    p.settings
        .insert("collab.current_branch".into(), name.into());
    Ok(())
}
pub fn switch_branch(p: &mut Project, name: &str) -> Result<(), String> {
    let active = get(p, "collab.current_branch", "main");
    let mut branches = branch_map(p, "collab.snapshots");
    let target = branches.get(name).ok_or("Branch not found")?.clone();
    let mut next: Project = crate::model::project_from_json(&target)?;
    branches.insert(active, branch_snapshot(p));
    for (k, v) in &p.settings {
        if k.starts_with("collab.") {
            next.settings.insert(k.clone(), v.clone());
        }
    }
    next.settings.insert(
        "collab.snapshots".into(),
        serde_json::to_string(&branches).unwrap(),
    );
    next.settings
        .insert("collab.current_branch".into(), name.into());
    crate::model::bump_ids(&next);
    *p = next;
    Ok(())
}

fn merge_value(
    base: &Value,
    current: &Value,
    incoming: &Value,
    path: &str,
) -> Result<Value, String> {
    merge_json(base, current, incoming, path).map_err(|path| format!("Merge conflict at {path}. Both branches changed this value; keep both branches and resolve it before merging."))
}

/// Three-way merge of JSON values: what only one side changed is taken, lists of objects with an `id` are merged
/// item by item. A value both sides changed differently is a conflict: its path is returned.
pub(crate) fn merge_json(
    base: &Value,
    current: &Value,
    incoming: &Value,
    path: &str,
) -> Result<Value, String> {
    if current == incoming || incoming == base {
        return Ok(current.clone());
    }
    if current == base {
        return Ok(incoming.clone());
    }
    if let (Some(b), Some(c), Some(i)) =
        (base.as_object(), current.as_object(), incoming.as_object())
    {
        let mut keys: Vec<_> = b.keys().chain(c.keys()).chain(i.keys()).cloned().collect();
        keys.sort();
        keys.dedup();
        let mut out = serde_json::Map::new();
        for key in keys {
            let value = merge_json(
                b.get(&key).unwrap_or(&Value::Null),
                c.get(&key).unwrap_or(&Value::Null),
                i.get(&key).unwrap_or(&Value::Null),
                &format!("{path}/{key}"),
            )?;
            if !value.is_null() {
                out.insert(key, value);
            }
        }
        return Ok(Value::Object(out));
    }
    if let (Some(b), Some(c), Some(i)) = (base.as_array(), current.as_array(), incoming.as_array())
    {
        if b.iter().chain(c).chain(i).all(|v| v.get("id").is_some()) {
            let map = |a: &Vec<Value>| -> Value {
                Value::Object(a.iter().map(|v| (v["id"].to_string(), v.clone())).collect())
            };
            let merged = merge_json(&map(b), &map(c), &map(i), path)?;
            let mut order: Vec<_> = c.iter().chain(i).map(|v| v["id"].to_string()).collect();
            let mut seen = std::collections::BTreeSet::new();
            order.retain(|v| seen.insert(v.clone()));
            return Ok(Value::Array(
                order
                    .iter()
                    .filter_map(|id| merged.get(id).cloned())
                    .collect(),
            ));
        }
    }
    Err(path.to_string())
}

pub fn merge_branch(p: &mut Project, name: &str) -> Result<(), String> {
    let branches = branch_map(p, "collab.snapshots");
    let bases = branch_map(p, "collab.bases");
    let incoming = branch_value(branches.get(name).ok_or("Branch not found")?)?;
    let base = branch_value(
        bases
            .get(name)
            .ok_or("This branch has no common base; switch to it or export it instead.")?,
    )?;
    let current = serde_json::to_value(branch_state(p)).map_err(|e| e.to_string())?;
    let merged = merge_value(&base, &current, &incoming, "")?;
    let mut next: Project = crate::model::project_from_full_value(merged)?;
    for (k, v) in &p.settings {
        if k.starts_with("collab.") {
            next.settings.insert(k.clone(), v.clone());
        }
    }
    crate::model::bump_ids(&next);
    *p = next;
    Ok(())
}

pub fn share_project(p: &Project) -> Project {
    let mut shared = p.clone();
    shared.settings.retain(|k, _| {
        !matches!(
            k.as_str(),
            "collab.snapshots" | "collab.bases" | "lang.api_key" | "supabase.access_token"
        ) && !k.contains("secret")
            && !k.contains("private_key")
            && !k.ends_with(".scan_path")
    });
    for value in &mut shared.env_values {
        if value.private {
            value.values.fill(String::new());
        }
    }
    shared
}

fn collaboration(app: &mut FlowApp, ui: &mut Ui, tab: usize) {
    let p = &mut app.project;
    note(ui,"Local collaboration · no Firebase required. Collaborators and branches are saved with the project. Share a project file to exchange work; this mode does not send invitations or provide live multi-user editing.");
    match tab {
        0 => {
            heading(ui, "Collaborators");
            let mut people = rows(p, "collab.people");
            let before = people.clone();
            let mut remove = None;
            for (index, person) in people.iter_mut().enumerate() {
                person.resize(3, String::new());
                ui.push_id(index, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(&person[0]);
                        egui::ComboBox::from_id_salt("role")
                            .selected_text(&person[1])
                            .show_ui(ui, |ui| {
                                for role in ["Owner", "Editor", "Viewer"] {
                                    ui.selectable_value(&mut person[1], role.into(), role);
                                }
                            });
                        if ui.small_button("Remove").clicked() {
                            remove = Some(index);
                        }
                    });
                    ui.add(
                        egui::TextEdit::singleline(&mut person[2])
                            .hint_text("Notes")
                            .desired_width(f32::INFINITY),
                    );
                    ui.separator();
                });
            }
            if let Some(index) = remove {
                people.remove(index);
            }
            let email = draft(ui, "new-collaborator", "Collaborator email");
            let valid = email.split_once('@').is_some_and(|(name, domain)| {
                !name.is_empty() && domain.contains('.') && !email.contains(char::is_whitespace)
            }) && !people
                .iter()
                .any(|r| r[0].eq_ignore_ascii_case(email.trim()));
            if ui
                .add_enabled(valid, egui::Button::new("+ Add collaborator"))
                .clicked()
            {
                people.push(vec![email.trim().into(), "Editor".into(), String::new()]);
            }
            if people != before {
                set_rows(p, "collab.people", &people);
            }
            heading(ui, "Role reference");
            note(ui,"Owner: manages the project and members. Editor: edits pages, code and settings. Viewer: reviews shared files. Roles describe your team agreement; local copies remain editable by their owner.");
        }
        1 => {
            heading(ui, "Share a project file");
            note(ui,"Exports pages, components, translations, settings and collaborator details. Private environment values and editor translation / management tokens are removed. Local image files remain referenced by path.");
            if ui.button("Export shared project…").clicked() {
                if let Some(path) = crate::file_dialog::FileDialog::new()
                    .set_file_name(format!("{}.json", p.package_name))
                    .save_file()
                {
                    match std::fs::write(
                        &path,
                        crate::model::project_to_json(&share_project(p)),
                    ) {
                        Ok(_) => message(ui, format!("Shared project saved to {}", path.display())),
                        Err(e) => message(ui, e.to_string()),
                    }
                }
            }
            if ui
                .button("Import pages and components from a shared project…")
                .clicked()
            {
                if let Some(path) = crate::file_dialog::FileDialog::new()
                    .add_filter("Project JSON", &["json"])
                    .pick_file()
                {
                    let incoming = std::fs::read_to_string(path)
                        .ok()
                        .and_then(|s| crate::model::project_from_json(&s).ok());
                    match incoming {
                        Some(incoming) => {
                            let count = import_shared(p, incoming);
                            message(ui,format!("Imported {count} pages as copies. Existing pages were preserved."));
                        }
                        None => message(ui, "This file is not a valid project."),
                    }
                }
            }
            heading(ui, "Sharing preferences");
            toggle(
                p,
                ui,
                "collab.clone",
                "Allow recipients to clone this project",
                false,
            );
            note(ui,"This preference is included in the project file. Public hosting and access enforcement require a connected collaboration service.");
        }
        _ => {
            heading(ui, "Local branches");
            let active = get(p, "collab.current_branch", "main");
            note(ui, format!("Current branch: {active}"));
            let branches = branch_map(p, "collab.snapshots");
            for (name, snapshot) in &branches {
                ui.push_id(name, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(name).strong());
                        if name != &active {
                            if ui.button("Switch").clicked() {
                                match switch_branch(p, name) {
                                    Ok(_) => message(
                                        ui,
                                        format!("Switched to {name}; previous branch saved."),
                                    ),
                                    Err(e) => message(ui, e),
                                }
                            }
                            if ui.button("Merge into current").clicked() {
                                match merge_branch(p, name) {
                                    Ok(_) => message(ui, format!("Merged {name} into {active}.")),
                                    Err(e) => message(ui, e),
                                }
                            }
                            if name != "main" && ui.button("Delete").clicked() {
                                let mut branches = branch_map(p, "collab.snapshots");
                                branches.remove(name);
                                p.settings.insert(
                                    "collab.snapshots".into(),
                                    serde_json::to_string(&branches).unwrap(),
                                );
                            }
                        }
                    });
                    if let Ok(project) = crate::model::project_from_json(snapshot) {
                        note(
                            ui,
                            format!(
                                "{} pages · {} components",
                                project.pages.len(),
                                project.components.len()
                            ),
                        );
                    }
                });
            }
            let name = draft(ui, "new-branch", "New branch name");
            if ui
                .add_enabled(
                    !name.trim().is_empty(),
                    egui::Button::new("Create branch from current project"),
                )
                .clicked()
            {
                match create_branch(p, &name) {
                    Ok(_) => message(ui, format!("Created and switched to {}.", name.trim())),
                    Err(e) => message(ui, e),
                }
            }
            note(ui,"Switching saves your current branch. Merge uses the common base, preserves independent edits and reports conflicts without replacing the current project.");
        }
    }
}

/// Collaboration as the original's capture (settings/collaboration.png): "Plan Sharing Settings"
/// and "Read-Only Access" side by side, then "Access control and activity" with
/// "Project-level access" (the users table) and "Branch-level access" (local branches).
/// Collaborators are kept with the project; nothing is sent.
pub fn collaboration_page(app: &mut FlowApp, ui: &mut Ui) {
    let p = &mut app.project;
    crate::settings_ui::columns(ui, 2, |cols| {
        let [left, right] = cols else { return };
        crate::settings_ui::card(left, "plan-sharing", "Plan Sharing Settings", None, "", |_| {}, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.label(RichText::new("Choose whether to share this project with some or all ").size(14.0).color(MUTED));
                ui.label(RichText::new("team members").size(14.0).color(ACCENT_HI));
                ui.label(RichText::new(" in your plan.").size(14.0).color(MUTED));
            });
            ui.add_space(8.0);
            let mut sharing = get(p, "collab.plan_sharing", "Team Project");
            egui::ComboBox::from_id_salt("plan-sharing").width(ui.available_width()).selected_text(&sharing).show_ui(ui, |ui| {
                for option in ["Team Project", "Personal Project"] { ui.selectable_value(&mut sharing, option.to_string(), option); }
            });
            if sharing != get(p, "collab.plan_sharing", "Team Project") { p.settings.insert("collab.plan_sharing".into(), sharing); }
            ui.add_space(52.0);
        });
        crate::settings_ui::card(right, "read-only-access", "Read-Only Access", None, "", |ui| {
            // The copy button: the local adapter shares a project file instead of a link.
            ui.menu_button(RichText::new(LUCIDE_COPY.to_string()).font(egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into()))).color(MUTED), |ui| {
                if ui.button("Export shared project…").clicked() {
                    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("collaboration-export"), true));
                    ui.close();
                }
            });
        }, |ui| {
            ui.label(RichText::new("Change the read access settings on the project so that all FlutterFlow users can view it. Make sure you don't have keys or sensitive information before sharing. You can also optionally expose the option to clone it.").size(14.0).color(MUTED));
            ui.add_space(10.0);
            crate::settings_ui::switch_setting(p, ui, "collab.public_read", "Give all FlutterFlow users Read-Only access", false, false);
            ui.add_space(4.0);
            crate::settings_ui::switch_setting(p, ui, "collab.hide_duplicate", "Hide duplicate project button for Read-Only users", false, false);
        });
    });
    if ui.ctx().data_mut(|d| d.remove_temp::<bool>(egui::Id::new("collaboration-export"))).unwrap_or(false) {
        if let Some(path) = crate::file_dialog::FileDialog::new().set_file_name(format!("{}.json", p.package_name)).save_file() {
            match std::fs::write(&path, crate::model::project_to_json(&share_project(p))) {
                Ok(_) => message(ui, format!("Shared project saved to {}", path.display())),
                Err(e) => message(ui, e.to_string()),
            }
        }
    }
    ui.add_space(14.0);
    ui.label(RichText::new("Access control and activity").font(crate::settings_ui::bold(15.0)).color(TEXT));
    let tab_id = ui.make_persistent_id("collaboration-access-tab");
    let mut tab = ui.data(|d| d.get_temp::<usize>(tab_id).unwrap_or(0));
    ui.horizontal(|ui| {
        ui.add_space(12.0);
        crate::settings_ui::tabs(ui, &mut tab, &["Project-level access", "Branch-level access"]);
    });
    ui.data_mut(|d| d.insert_temp(tab_id, tab));
    crate::settings_ui::rule(ui);
    ui.add_space(16.0);
    if tab == 1 {
        collaboration(app, ui, 2);
        return;
    }
    let mut people = rows(p, "collab.people");
    let before = people.clone();
    let query_id = ui.make_persistent_id("collaboration-user-search");
    let mut query = ui.data(|d| d.get_temp::<String>(query_id).unwrap_or_default());
    let count = people.len() + 1;
    egui::Frame::new().fill(crate::settings_ui::CARD_FILL).stroke(egui::Stroke::new(1.0, crate::settings_ui::CARD_BORDER)).corner_radius(12).show(ui, |ui| {
        ui.set_width(ui.available_width());
        egui::Frame::new().inner_margin(egui::Margin { left: 16, right: 16, top: 24, bottom: 16 }).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width((ui.available_width() - 470.0).max(260.0));
                    crate::settings_ui::row(ui, 22.0, |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        ui.label(RichText::new("Users with access").font(crate::settings_ui::bold(15.0)).color(TEXT));
                        crate::settings_ui::badge(ui, &count.to_string());
                        crate::settings_ui::info(ui, "People who can open this project.");
                    });
                    ui.add_space(2.0);
                    ui.label(RichText::new("Invite people by email. Anyone not on FlutterFlow yet gets an invite, and people outside the team join as read-only.").size(14.0).color(MUTED));
                });
                let width = ui.available_width();
                ui.allocate_ui_with_layout(vec2(width, 44.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if crate::settings_ui::primary(ui, Some('\u{e1a2}'), "Add users").clicked() {
                        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("collaboration-add-users"), (String::new(), "Editor".to_string())));
                    }
                    let _ = crate::settings_ui::icon_button(ui, LUCIDE_SLIDERS_HORIZONTAL, "Filter");
                    let field = ui.add_sized([280.0, 32.0], egui::TextEdit::singleline(&mut query).hint_text("Search users")
                        .vertical_align(egui::Align::Center).margin(egui::Margin { left: 30, right: 8, top: 0, bottom: 0 }));
                    ui.painter().text(field.rect.left_center() + vec2(15.0, 0.0), egui::Align2::CENTER_CENTER, '\u{e151}'.to_string(),
                        egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
                });
            });
        });
        ui.data_mut(|d| d.insert_temp(query_id, query.clone()));
        let width = ui.available_width();
        let header = |ui: &mut Ui, cells: [(&str, f32); 3], muted: bool| {
            let (rect, _) = ui.allocate_exact_size(vec2(width, 36.0), egui::Sense::hover());
            ui.painter().line_segment([rect.left_top(), rect.right_top()], egui::Stroke::new(1.0, crate::settings_ui::CARD_BORDER));
            for (text, x) in cells {
                ui.painter().text(rect.left_center() + vec2(x, 0.0), egui::Align2::LEFT_CENTER, text, egui::FontId::proportional(13.0), if muted { MUTED } else { TEXT });
            }
        };
        let role_x = width * 0.45 + 16.0;
        let status_x = width * 0.70 + 16.0;
        header(ui, [("User  \u{21c5}", 16.0), ("Role", role_x), ("Status", status_x)], true);
        let owner = std::env::var("USER").unwrap_or_else(|_| "You".into());
        let mut list: Vec<(String, String, String, Option<usize>)> = vec![(owner.clone(), String::new(), "Owner".into(), None)];
        for (index, person) in people.iter().enumerate() {
            list.push((person.first().cloned().unwrap_or_default(), String::new(), person.get(1).cloned().unwrap_or_else(|| "Editor".into()), Some(index)));
        }
        let mut remove = None;
        for (name, _, role, index) in list {
            if !query.trim().is_empty() && !name.to_lowercase().contains(&query.trim().to_lowercase()) { continue; }
            let (rect, response) = ui.allocate_exact_size(vec2(width, 52.0), egui::Sense::click());
            let painter = ui.painter();
            painter.line_segment([rect.left_top(), rect.right_top()], egui::Stroke::new(1.0, crate::settings_ui::CARD_BORDER));
            let avatar = rect.left_center() + vec2(30.0, 0.0);
            painter.circle_filled(avatar, 13.0, egui::Color32::BLACK);
            let initials: String = name.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).take(2).filter_map(|w| w.chars().next()).collect::<String>().to_uppercase();
            painter.text(avatar, egui::Align2::CENTER_CENTER, if initials.is_empty() { "?".into() } else { initials }, egui::FontId::new(11.0, crate::render::bold_family()), egui::Color32::WHITE);
            let display = name.split('@').next().unwrap_or(&name).to_string();
            painter.text(rect.left_center() + vec2(54.0, -8.0), egui::Align2::LEFT_CENTER, &display, egui::FontId::new(13.5, crate::render::bold_family()), TEXT);
            painter.text(rect.left_center() + vec2(54.0, 9.0), egui::Align2::LEFT_CENTER, if index.is_none() { "Saved on this computer" } else { name.as_str() }, egui::FontId::proportional(12.5), MUTED);
            let role_galley = painter.layout_no_wrap(role.clone(), egui::FontId::new(12.0, crate::render::bold_family()), TEXT);
            let role_rect = egui::Rect::from_min_size(egui::pos2(rect.left() + role_x, rect.center().y - 11.0), vec2(role_galley.size().x + 18.0, 22.0));
            painter.rect_filled(role_rect, 11, PANEL2);
            painter.galley(role_rect.center() - role_galley.size() / 2.0, role_galley, TEXT);
            let (dot, label) = if index.is_none() { (GREEN, "Active") } else { (MUTED, "Invited") };
            painter.circle_filled(egui::pos2(rect.left() + status_x + 4.0, rect.center().y), 3.5, dot);
            painter.text(egui::pos2(rect.left() + status_x + 16.0, rect.center().y), egui::Align2::LEFT_CENTER, label, egui::FontId::proportional(13.5), TEXT);
            if let Some(index) = index {
                response.context_menu(|ui| {
                    for option in ["Editor", "Viewer"] {
                        if ui.button(format!("Make {option}")).clicked() {
                            if let Some(row) = people.get_mut(index) { row.resize(3, String::new()); row[1] = option.into(); }
                            ui.close();
                        }
                    }
                    if ui.button("Remove").clicked() { remove = Some(index); ui.close(); }
                });
            }
        }
        if let Some(index) = remove { people.remove(index); }
    });
    if people != before { set_rows(p, "collab.people", &people); }
    add_users_dialog(p, ui.ctx());
}

/// "Add users": an email and a role, kept with the project.
fn add_users_dialog(p: &mut Project, ctx: &egui::Context) {
    let id = egui::Id::new("collaboration-add-users");
    let Some((mut email, mut role)) = ctx.data_mut(|d| d.get_temp::<(String, String)>(id)) else { return; };
    let mut close = false;
    egui::Modal::new(id.with("modal")).show(ctx, |ui| {
        ui.set_width(400.0);
        heading(ui, "Add users");
        ui.add_space(10.0);
        ui.add(egui::TextEdit::singleline(&mut email).hint_text("Email").desired_width(f32::INFINITY));
        ui.add_space(8.0);
        egui::ComboBox::from_id_salt("collaboration-add-role").selected_text(&role).show_ui(ui, |ui| {
            for option in ["Editor", "Viewer"] { ui.selectable_value(&mut role, option.to_string(), option); }
        });
        let people = rows(p, "collab.people");
        let valid = email.split_once('@').is_some_and(|(name, domain)| !name.is_empty() && domain.contains('.') && !email.contains(char::is_whitespace))
            && !people.iter().any(|r| r.first().is_some_and(|e| e.eq_ignore_ascii_case(email.trim())));
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            if ui.button("Cancel").clicked() { close = true; }
            if ui.add_enabled(valid, egui::Button::new("Add").fill(ACCENT)).clicked() {
                let mut people = people;
                people.push(vec![email.trim().into(), role.clone(), String::new()]);
                set_rows(p, "collab.people", &people);
                close = true;
            }
        });
    });
    ctx.data_mut(|d| if close { d.remove::<(String, String)>(id); } else { d.insert_temp(id, (email, role)); });
}

/// "Import pages and components from a shared project": copies of its pages and components with fresh ids, their
/// references to each other (navigation, component instances) following them; the project's own stay. Their names are
/// made unique as the export needs them ("Home (shared)" was refused by the export: a page name is an identifier).
/// The number of pages imported.
pub(crate) fn import_shared(p: &mut Project, mut incoming: Project) -> usize {
    crate::model::bump_ids(p);
    crate::model::bump_ids(&incoming);
    let page_ids: BTreeMap<u64, u64> = incoming.pages.iter().map(|page| (page.id, new_id())).collect();
    let component_ids: BTreeMap<u64, u64> = incoming.components.iter().map(|c| (c.id, new_id())).collect();
    let count = incoming.pages.len();
    for mut page in std::mem::take(&mut incoming.pages) {
        page.id = page_ids[&page.id];
        page.name = crate::document_names::unique(p, &format!("{}Shared", page.name), "SharedPage", true);
        page.route = crate::model::route_for(&page.name);
        remap_node(&mut page.root, &page_ids, &component_ids);
        let mut on_load = serde_json::to_value(&page.on_load).unwrap_or_default();
        remap_value(&mut on_load, &page_ids, &component_ids);
        if let Ok(actions) = serde_json::from_value(on_load) { page.on_load = actions; }
        let mut on_dispose = serde_json::to_value(&page.on_dispose).unwrap_or_default();
        remap_value(&mut on_dispose, &page_ids, &component_ids);
        if let Ok(actions) = serde_json::from_value(on_dispose) { page.on_dispose = actions; }
        p.pages.push(page);
    }
    for mut component in std::mem::take(&mut incoming.components) {
        component.id = component_ids[&component.id];
        component.name = crate::document_names::unique(p, &format!("{}Shared", component.name), "SharedComponent", false);
        remap_node(&mut component.root, &page_ids, &component_ids);
        p.components.push(component);
    }
    count
}

/// A page's or a component's id under "page" / "component", as a number (a component instance) or as the text of an
/// action's field (Navigate To's `page: "12"`, which wasn't followed), replaced by its copy's.
fn remap_value(value: &mut Value, pages: &BTreeMap<u64, u64>, components: &BTreeMap<u64, u64>) {
    match value {
        Value::Object(map) => {
            for (key, value) in map {
                let ids = match key.as_str() { "page" => Some(pages), "component" => Some(components), _ => None };
                let id = value.as_u64().or_else(|| value.as_str().and_then(|s| s.parse().ok()));
                match (ids, id) {
                    (Some(ids), Some(id)) if ids.contains_key(&id) => {
                        *value = if value.is_string() { json!(ids[&id].to_string()) } else { json!(ids[&id]) };
                    }
                    _ => remap_value(value, pages, components),
                }
            }
        }
        Value::Array(array) => array.iter_mut().for_each(|v| remap_value(v, pages, components)),
        _ => {}
    }
}

fn remap_node(node: &mut Node, pages: &BTreeMap<u64, u64>, components: &BTreeMap<u64, u64>) {
    // Fresh ids for the whole tree, references to other widgets following (cloned_fresh), then the pages' and
    // components' ids through the JSON (every action kind and nested branch covered). A tree that doesn't read back
    // (it can't happen with the model's own JSON) is kept with its references as they were, rather than a panic.
    *node = node.cloned_fresh();
    let mut data = serde_json::to_value(&*node).unwrap_or_default();
    remap_value(&mut data, pages, components);
    if let Ok(n) = serde_json::from_value(data) {
        *node = n;
    }
}

pub fn schema_tables(schema: &Value) -> Vec<DataType> {
    let Some(definitions) = schema
        .get("definitions")
        .or_else(|| schema.pointer("/components/schemas"))
        .and_then(Value::as_object)
    else {
        return vec![];
    };
    definitions
        .iter()
        .filter_map(|(name, definition)| {
            let properties = definition.get("properties")?.as_object()?;
            let fields = properties
                .iter()
                .map(|(name, spec)| {
                    let item = if spec["type"] == "array" { &spec["items"] } else { spec };
                    let ty = match item["type"].as_str().unwrap_or("string") {
                        "integer" => VarType::Integer,
                        "number" => VarType::Double,
                        "boolean" => VarType::Boolean,
                        "string" if matches!(item["format"].as_str(), Some("date" | "date-time" | "timestamp" | "timestamptz")) => VarType::DateTime,
                        _ => VarType::String,
                    };
                    let mut field = Variable::new(name, ty, "");
                    field.is_list = spec["type"] == "array";
                    field
                })
                .collect();
            Some(DataType {
                name: name.clone(),
                fields,
                folder: "Supabase".into(),
            })
        })
        .collect()
}

pub(crate) fn apply_schema(p: &mut Project, schema: &Value) -> Result<usize, String> {
    let tables = schema_tables(schema);
    if tables.is_empty() {
        return Err("No table definitions were found. Import an OpenAPI schema containing definitions or components/schemas.".into());
    }
    let count = tables.len();
    // Synchronization updates only Supabase-owned types, preserving other schemas.
    for table in tables {
        if let Some(existing) = p
            .data_types
            .iter_mut()
            .find(|t| t.folder == "Supabase" && t.name == table.name)
        {
            *existing = table;
        } else if !p.data_types.iter().any(|t| t.name == table.name) {
            p.data_types.push(table);
        }
    }
    p.settings
        .insert("supabase.schema_json".into(), schema.to_string());
    Ok(count)
}

fn supabase(app: &mut FlowApp, ui: &mut Ui, tab: usize) {
    let p = &mut app.project;
    toggle(p, ui, "supabase.enabled", "Enable Supabase", false);
    note(
        ui,
        format!(
            "Project Setup / Supabase · {} environment",
            crate::schema::env_name(&p.current_env)
        ),
    );
    if get(p, "supabase.enabled", "false") != "true" {
        note(ui,"Enable Supabase to connect your database, authentication and storage to the exported Flutter application.");
        return;
    }
    let url = connection_value(p, "supabase.url")
        .trim_end_matches('/')
        .to_string();
    let key = connection_value(p, "supabase.anon_key");
    match tab {
        0 => {
            for (field, label, secret) in [
                ("supabase.url", "Project API URL", false),
                ("supabase.anon_key", "Publishable / anon key", true),
            ] {
                let key = connection_key(p, field);
                text(p, ui, &key, label, "", secret);
            }
            text(p, ui, "supabase.schema", "Database schema", "public", false);
            text(p, ui, "supabase.ref", "Project reference", "", false);
            note(ui,"Use the public client key. Each environment has its own URL and key. The generated SupaFlow client initializes before the app starts and exposes database, auth, storage and realtime APIs.");
            let ready = !url.is_empty() && !key.trim().is_empty();
            let fingerprint = crate::localization::key(&format!("{url}{key}"));
            ui.add_enabled_ui(ready,|ui| {
                if let Some(result)=remote(ui,&format!("supabase-connect-{fingerprint}"),"Test connection",move || request(&format!("{url}/auth/v1/settings"),&[("apikey".into(),key)],None)) {
                    let providers=result.get("external").and_then(Value::as_object).map(|v|v.iter().filter(|(_,v)|v.as_bool()==Some(true)).map(|(k,_)|k.clone()).collect::<Vec<_>>().join(", ")).unwrap_or_default();
                    p.settings.insert("supabase.checked".into(),fingerprint.clone());message(ui,format!("Connected: Supabase Auth settings responded successfully. Enabled providers: {providers}. Database access still follows your project's row-level security."));
                }
            });
            if !ready {
                note(
                    ui,
                    "Enter this environment's URL and public key to test the connection.",
                );
            }
        }
        1 => {
            heading(ui, "Database schema");
            text(p, ui, "supabase.ref", "Project reference", "", false);
            text(
                p,
                ui,
                "supabase.access_token",
                "Management access token (editor only)",
                "",
                true,
            );
            note(ui,"Schema sync uses the Supabase Management API. The management token is never included in Flutter code or shared project exports. You can also import an OpenAPI JSON or YAML file.");
            let reference = get(p, "supabase.ref", "");
            let token = get(p, "supabase.access_token", "");
            ui.add_enabled_ui(!reference.is_empty() && !token.is_empty(), |ui| {
                if let Some(schema) = remote(
                    ui,
                    &format!(
                        "supabase-schema-{}",
                        crate::localization::key(&format!("{reference}{token}"))
                    ),
                    "Get schema / Sync tables",
                    move || {
                        request(
                            &format!(
                                "https://api.supabase.com/v1/projects/{reference}/database/openapi"
                            ),
                            &[("Authorization".into(), format!("Bearer {token}"))],
                            None,
                        )
                    },
                ) {
                    match apply_schema(p, &schema) {
                        Ok(count) => message(
                            ui,
                            format!("Synchronized {count} tables into Data Schema / Supabase."),
                        ),
                        Err(e) => message(ui, e),
                    }
                }
            });
            if ui.button("Import OpenAPI (JSON or YAML)…").clicked() {
                if let Some(path) = crate::file_dialog::FileDialog::new()
                    .add_filter("OpenAPI", &["json", "yaml", "yml"])
                    .pick_file()
                {
                    match std::fs::read_to_string(path)
                        .ok()
                        .and_then(|s| crate::yaml_edit::to_json(&s).ok())
                    {
                        Some(schema) => match apply_schema(p, &schema) {
                            Ok(n) => message(ui, format!("Imported {n} tables.")),
                            Err(e) => message(ui, e),
                        },
                        None => message(ui, "Could not read this OpenAPI file. Make sure it is valid YAML or JSON."),
                    }
                }
            }
            let tables: Vec<_> = p
                .data_types
                .iter()
                .filter(|t| t.folder == "Supabase")
                .cloned()
                .collect();
            if tables.is_empty() {
                note(ui, "No synchronized tables yet.");
            }
            for table in &tables {
                heading(ui, &table.name);
                for field in &table.fields {
                    note(
                        ui,
                        format!(
                            "{} · {}{}",
                            field.name,
                            field.ty.dart(),
                            if field.is_list { "[]" } else { "" }
                        ),
                    );
                }
            }
            if ui
                .add_enabled(
                    !tables.is_empty() && !url.is_empty() && !key.is_empty(),
                    egui::Button::new("Connect tables to API Calls"),
                )
                .clicked()
            {
                for table in tables {
                    let name = format!("Supabase {}", table.name);
                    let call = crate::schema::ApiCall {
                        name: name.clone(),
                        group: "Supabase".into(),
                        url: format!("{url}/rest/v1/{}?select=*", table.name),
                        headers: vec![
                            crate::schema::KeyValue {
                                key: "apikey".into(),
                                value: key.clone(),
                            },
                            crate::schema::KeyValue {
                                key: "Accept-Profile".into(),
                                value: get(p, "supabase.schema", "public"),
                            },
                        ],
                        ..Default::default()
                    };
                    if let Some(existing) = p
                        .api_calls
                        .iter_mut()
                        .find(|c| c.name == name && c.group == "Supabase")
                    {
                        *existing = call;
                    } else {
                        p.api_calls.push(call);
                    }
                }
                message(ui,"Table read calls are available in API Calls. Exported SupaFlow also supports insert, update, delete and realtime subscriptions.");
            }
            note(ui,"Only exposed tables are synchronized. Sync does not change the remote database or its security policies.");
        }
        2 => {
            heading(ui, "Supabase Authentication");
            toggle(p, ui, "auth.enabled", "Enable Authentication", false);
            if ui.button("Use Supabase Auth").clicked() {
                p.settings.insert("auth.enabled".into(), "true".into());
                p.settings.insert("auth.type".into(), "Supabase".into());
            }
            note(
                ui,
                format!(
                    "Current authentication provider: {}",
                    get(p, "auth.type", "Firebase Auth")
                ),
            );
            text(
                p,
                ui,
                "supabase.auth_redirect",
                "OAuth / magic-link redirect URL",
                "",
                false,
            );
            text(
                p,
                ui,
                "supabase.users_table",
                "User profile table",
                "users",
                false,
            );
            text(p, ui, "supabase.user_id", "User ID column", "id", false);
            note(ui,"Generated SupaFlow exposes signIn, signUp, signOut, resetPassword and OAuth sign-in. Configure allowed redirect URLs and providers in your Supabase project. Entry and logged-in pages remain selectable in Authentication.");
            if ui.button("Open Authentication settings").clicked() {
                if let Some(index) = crate::settings::SECTIONS
                    .iter()
                    .position(|s| s.name == "Authentication")
                {
                    app.schema.settings_sel = index;
                }
            }
        }
        _ => {
            heading(ui, "Storage");
            text(
                p,
                ui,
                "supabase.bucket",
                "Default storage bucket",
                "",
                false,
            );
            toggle(p, ui, "supabase.private_bucket", "Private bucket", true);
            text(
                p,
                ui,
                "supabase.signed_expiry",
                "Signed URL expiry (seconds)",
                "3600",
                false,
            );
            note(ui,"The Flutter client supports uploadBinary, remove, getPublicUrl and createSignedUrl. Bucket access and realtime subscriptions use the signed-in user's policies.");
            let bucket = get(p, "supabase.bucket", "");
            ui.add_enabled_ui(
                !url.is_empty() && !key.is_empty() && !bucket.is_empty(),
                |ui| {
                    if let Some(value) = remote(
                        ui,
                        &format!(
                            "supabase-storage-{}",
                            crate::localization::key(&format!("{url}{key}{bucket}"))
                        ),
                        "Test bucket access",
                        move || {
                            request(
                                &format!("{url}/storage/v1/object/list/{bucket}"),
                                &[("apikey".into(), key)],
                                Some(json!({"limit":1,"offset":0,"prefix":""})),
                            )
                        },
                    ) {
                        message(
                            ui,
                            format!(
                                "Storage request succeeded ({} visible objects in sample).",
                                value.as_array().map(Vec::len).unwrap_or(0)
                            ),
                        );
                    }
                },
            );
        }
    }
}

pub fn extra_export_files(p: &Project) -> Vec<crate::codegen::CodeFile> {
    let mut files = vec![];
    let mut imports = String::new();
    for row in rows(p, "deps.classes") {
        if let Some(path) = row.get(1).filter(|s| !s.trim().is_empty()) {
            imports.push_str(&format!(
                "export {};\n",
                crate::localization::dart_string(path)
            ));
        }
    }
    if !imports.is_empty() {
        files.push(crate::codegen::CodeFile {
            path: format!("lib/{}", crate::codegen::Names::STANDARD.support("custom_classes.dart")),
            text: imports,
        });
    }
    if get(p, "supabase.enabled", "false") == "true" {
        let q = crate::localization::dart_string;
        let mut code = SUPABASE_CODE
            .replace("PROJECT_URL", &q(&connection_value(p, "supabase.url")))
            .replace("PUBLIC_KEY", &q(&connection_value(p, "supabase.anon_key")))
            .replace("SCHEMA_NAME", &q(&get(p, "supabase.schema", "public")))
            .replace("BUCKET_NAME", &q(&get(p, "supabase.bucket", "")))
            .replace("AUTH_REDIRECT", &q(&get(p, "supabase.auth_redirect", "")));
        code = code
            .replace(
                "SIGNED_EXPIRY",
                &get(p, "supabase.signed_expiry", "3600")
                    .parse::<u32>()
                    .unwrap_or(3600)
                    .max(1)
                    .to_string(),
            )
            // A private bucket's files are read through a signed URL, a public one's directly.
            .replace(
                "FILE_URL",
                if get(p, "supabase.private_bucket", "true") == "true" {
                    "await signedUrl(path)"
                } else {
                    "client.storage.from(defaultBucket).getPublicUrl(path)"
                },
            );
        if p.data_types.iter().any(|t| t.folder == "Supabase" && crate::action_exports::uses_table(p, &t.name)) {
            code.push_str(crate::action_exports::SUPABASE_TABLE);
        }
        for table in p.data_types.iter().filter(|t| t.folder == "Supabase") {
            // A table an action writes or reads (crate::action_exports) is also the original's XTable(): its insert,
            // update, delete and queryRows.
            if crate::action_exports::uses_table(p, &table.name) {
                code.push_str(&format!("\n// Table: {}\nclass {}Table extends SupabaseTable {{\n  {}Table() : super({});\n  static SupabaseQueryBuilder get query => SupaFlow.client.from({});\n}}\n",table.name,crate::codegen::pascal(&table.name),crate::codegen::pascal(&table.name),q(&table.name),q(&table.name)));
            } else {
                code.push_str(&format!("\n// Table: {}\nclass {}Table {{\n  static SupabaseQueryBuilder get query => SupaFlow.client.from({});\n}}\n",table.name,crate::codegen::pascal(&table.name),q(&table.name)));
            }
        }
        files.push(crate::codegen::CodeFile {
            path: "lib/backend/supabase/supabase.dart".into(),
            text: code,
        });
    }
    files
}

const SUPABASE_CODE: &str = r#"import 'dart:typed_data';
import 'package:supabase_flutter/supabase_flutter.dart';
export 'package:supabase_flutter/supabase_flutter.dart';

class SupaFlow {
  static const projectUrl = String.fromEnvironment('SUPABASE_URL', defaultValue: PROJECT_URL);
  static const publicKey = String.fromEnvironment('SUPABASE_ANON_KEY', defaultValue: PUBLIC_KEY);
  static const schema = SCHEMA_NAME;
  static const defaultBucket = BUCKET_NAME;
  static const redirectUrl = AUTH_REDIRECT;
  static SupabaseClient get client => Supabase.instance.client;
  static User? get currentUser => client.auth.currentUser;
  static Future<void> initialize() async {
    if (projectUrl.isEmpty || publicKey.isEmpty) { throw StateError('Set Supabase URL and public key for this environment.'); }
    await Supabase.initialize(url: projectUrl, publishableKey: publicKey, postgrestOptions: const PostgrestClientOptions(schema: schema));
  }
  static SupabaseQueryBuilder table(String name) => client.from(name);
  static Future<AuthResponse> signIn(String email, String password) => client.auth.signInWithPassword(email: email, password: password);
  static Future<AuthResponse> signUp(String email, String password) => client.auth.signUp(email: email, password: password, emailRedirectTo: redirectUrl.isEmpty ? null : redirectUrl);
  static Future<void> signOut() => client.auth.signOut();
  static Future<void> resetPassword(String email) => client.auth.resetPasswordForEmail(email, redirectTo: redirectUrl.isEmpty ? null : redirectUrl);
  static Future<bool> signInWithOAuth(OAuthProvider provider) => client.auth.signInWithOAuth(provider, redirectTo: redirectUrl.isEmpty ? null : redirectUrl);
  static Future<String> upload(String path, Uint8List bytes) => client.storage.from(defaultBucket).uploadBinary(path, bytes);
  static Future<String> fileUrl(String path) async => FILE_URL;
  static Future<String> signedUrl(String path, {int expiresIn = SIGNED_EXPIRY}) => client.storage.from(defaultBucket).createSignedUrl(path, expiresIn);
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    /// "Import pages and components from a shared project": the pages came as "Home (shared)", a name the export
    /// refuses (the project no longer exported), and a Navigate To between them kept the shared project's page id
    /// (the catalogue's action holds it as text). Imported twice, the names stay unique; the project exports.
    #[test]
    fn shared_pages_import_as_pages_the_export_takes() {
        let mut shared = crate::model::project_from_template("Travel App", "Shared");
        let (first, second) = (shared.pages[0].id, shared.pages[1].id);
        let mut go = crate::actions::new_call(crate::actions::def("navigate_to").unwrap());
        go.params.insert("page".into(), second.to_string());
        shared.pages[0].on_load = vec![crate::model::Action::Do(go)];
        let mut p = Project::blank("Mine");
        let before = p.pages.len();
        assert_eq!(import_shared(&mut p, shared.clone()), shared.pages.len());
        import_shared(&mut p, shared.clone());
        assert_eq!(p.pages.len(), before + 2 * shared.pages.len());
        let names: std::collections::HashSet<_> = p.pages.iter().map(|pg| pg.name.clone()).collect();
        assert_eq!(names.len(), p.pages.len(), "{names:?}");
        assert!(crate::document_names::project_errors(&p).is_empty(), "{:?}", crate::document_names::project_errors(&p));
        // The copy of the first page goes to the copy of the second.
        let copy = &p.pages[before];
        let crate::model::Action::Do(call) = &copy.on_load[0] else { panic!() };
        let target: u64 = call.get("page").parse().unwrap();
        assert!(target != second && target != first && p.page(target).is_some_and(|pg| pg.name.starts_with(&shared.pages[1].name)), "{target}");
        assert!(crate::diagnostics::export_groups(&p).iter().all(|g| g.is_empty()), "{:?}", crate::diagnostics::export_groups(&p));
    }

    fn scratch(name: &str) -> std::path::PathBuf {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target/test-scratch/project-setup")
            .join(name);
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn branch_switch_and_three_way_merge_preserve_independent_edits_and_reject_conflicts() {
        let mut p = Project::blank("Branches");
        let original = p.pages[0].name.clone();
        create_branch(&mut p, "feature").unwrap();
        p.pages[0].name = "FeatureHome".into();
        switch_branch(&mut p, "main").unwrap();
        assert_eq!(p.pages[0].name, original);
        p.settings
            .insert("app.description".into(), "Main branch description".into());
        merge_branch(&mut p, "feature").unwrap();
        assert_eq!(p.pages[0].name, "FeatureHome");
        assert_eq!(get(&p, "app.description", ""), "Main branch description");
        switch_branch(&mut p, "feature").unwrap();
        p.pages[0].name = "DifferentFeatureHome".into();
        switch_branch(&mut p, "main").unwrap();
        p.pages[0].name = "MainHome".into();
        let before = p.clone();
        assert!(merge_branch(&mut p, "feature")
            .unwrap_err()
            .contains("conflict"));
        assert_eq!(p, before);
        let reloaded: Project = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(reloaded, p);
    }

    /// Branch snapshots are saved like project files (format 2, compact widgets); snapshots saved by an earlier build
    /// (format 1, whole widgets) still switch and merge, and give the same result.
    #[test]
    fn branches_with_compact_and_older_whole_snapshots_switch_and_merge_alike() {
        let sink = crate::codegen::kitchen_sink();
        let run = |older: bool| {
            let mut p = sink.clone();
            create_branch(&mut p, "feature").unwrap();
            let snapshots = branch_map(&p, "collab.snapshots");
            assert!(snapshots["feature"].contains(&format!("\"format_version\":{}", crate::model::PROJECT_FORMAT)));
            assert!(snapshots["feature"].len() * 5 < serde_json::to_string(&branch_state(&p)).unwrap().len());
            if older {
                let whole = |text: &String| {
                    let mut v = serde_json::to_value(crate::model::project_from_json(text).unwrap()).unwrap();
                    v["format_version"] = 1.into();
                    v.to_string()
                };
                for key in ["collab.snapshots", "collab.bases"] {
                    let map: BTreeMap<String, String> = branch_map(&p, key).iter().map(|(k, v)| (k.clone(), whole(v))).collect();
                    p.settings.insert(key.into(), serde_json::to_string(&map).unwrap());
                }
            }
            // A widget changed on the branch, another on main: both are kept.
            let (first, second) = (p.pages[0].root.children[0].id, p.pages[0].root.children[0].children[1].id);
            p.pages[0].root.find_mut(first).unwrap().name = "FeatureName".into();
            switch_branch(&mut p, "main").unwrap();
            assert_eq!(p.pages[0].root.find(first).unwrap().name, sink.pages[0].root.children[0].name);
            p.pages[0].root.find_mut(second).unwrap().props.padding = [3.0; 4];
            merge_branch(&mut p, "feature").unwrap();
            assert_eq!(p.pages[0].root.find(first).unwrap().name, "FeatureName");
            assert_eq!(p.pages[0].root.find(second).unwrap().props.padding, [3.0; 4]);
            p.settings.retain(|k, _| !k.starts_with("collab."));
            p
        };
        assert!(run(false) == run(true));
    }

    #[test]
    fn environments_follow_value_columns_and_keep_private_values_out_of_code_and_sharing() {
        let mut p = Project::blank("Environments");
        set_rows(
            &mut p,
            "env.manage",
            &[vec!["Staging".into()], vec!["QA".into()]],
        );
        p.env_values.push(crate::schema::EnvValue {
            name: "apiBase".into(),
            values: vec!["prod".into(), "dev".into(), "stage".into(), "qa".into()],
            ..Default::default()
        });
        p.env_values.push(crate::schema::EnvValue {
            name: "secretKey".into(),
            private: true,
            values: vec![
                "hidden-production".into(),
                "hidden-development".into(),
                "hidden-stage".into(),
                "hidden-qa".into(),
            ],
            ..Default::default()
        });
        p.current_env = "QA".into();
        remove_environment(&mut p, "Staging");
        assert_eq!(p.env_values[0].values, vec!["prod", "dev", "qa"]);
        let code = crate::schema::env_file(&p).unwrap().text;
        assert!(code.contains("'qa'"));
        assert!(!code.contains("hidden-"));
        assert_eq!(
            crate::custom::value_dart("{{env.apiBase}}", &Default::default(), &p),
            "EnvironmentValues().apiBase"
        );
        p.settings
            .insert("lang.api_key".into(), "translation-token".into());
        p.settings
            .insert("supabase.access_token".into(), "management-token".into());
        let shared = serde_json::to_string(&share_project(&p)).unwrap();
        assert!(!shared.contains("hidden-"));
        assert!(!shared.contains("translation-token"));
        assert!(!shared.contains("management-token"));
        p.settings
            .insert("supabase.url".into(), "https://production.example".into());
        assert_eq!(connection_value(&p, "supabase.url"), "");
    }

    #[test]
    fn imports_and_current_code_scan_detect_real_packages_without_duplicates() {
        let source="// import 'package:fake/a.dart';\n/* export 'package:nope/b.dart'; */\nimport 'package:dio/dio.dart';\nexport 'package:dio/src/a.dart';\nconst s = \"package:bogus/main.dart\";\nimport 'package:collection/collection.dart' if (dart.library.html) 'package:web/web.dart';";
        assert_eq!(imports(source), vec!["dio", "collection", "web"]);
        let dir = scratch("scan");
        std::fs::create_dir_all(dir.join("lib")).unwrap();
        std::fs::write(dir.join("lib/main.dart"), source).unwrap();
        std::fs::write(dir.join("pubspec.yaml"),"name: sample\ndependencies:\n  dio: ^5.8.0\n  collection: ^1.18.0\ndev_dependencies:\n  fake: any\n").unwrap();
        let scanned = scan_dependencies(&dir).unwrap();
        assert!(scanned.iter().any(|r| r[0] == "dio" && r[1] == "^5.8.0"));
        assert!(!scanned.iter().any(|r| r[0] == "fake"));
        let mut p = Project::blank("Scan");
        set_rows(&mut p, "deps.detected", &scanned);
        set_rows(
            &mut p,
            "deps.custom",
            &[
                vec!["dio".into(), "^5.9.0".into()],
                vec!["provider".into(), "^6.1.5".into()],
            ],
        );
        let pubspec = crate::codegen::pubspec(&p).text;
        assert_eq!(pubspec.matches("  dio:").count(), 1);
        assert_eq!(pubspec.matches("  provider:").count(), 1);
        assert!(pubspec.contains("dio: ^5.9.0"));
    }

    #[test]
    fn feature_permissions_and_broad_media_follow_original_rules() {
        let mut project = Project::blank("Permission Rules");
        let upload = crate::actions::new_call(crate::actions::def("upload_save_media").unwrap());
        project.pages[0].on_load.push(Action::Do(upload));
        project.settings.insert("perm.Camera.ios".into(), "false".into());
        assert_eq!(required_permissions(&project), vec!["Camera", "Photo Library"]);
        assert!(permissions(&project).iter().any(|permission| permission.name == "Camera" && permission.ios.is_some()));
        let (_, android) = permission_fragments(&permissions(&project));
        assert!(android.contains("READ_EXTERNAL_STORAGE\" android:maxSdkVersion=\"32\""));
        assert!(!android.contains("READ_MEDIA_IMAGES"));
        project.settings.insert("android.broad_media".into(), "true".into());
        assert!(permission_fragments(&permissions(&project)).1.contains("READ_MEDIA_IMAGES"));
        let mut request = crate::actions::new_call(crate::actions::def("request_permissions").unwrap());
        request.params.insert("permission".into(), "Photo Library".into());
        assert_eq!(crate::actions::dart_lines(&request, &crate::codegen::Gen::new(&project)).join("\n").matches("Permission.photos.request()").count(), 2);
        project.settings.insert("android.broad_media".into(), "false".into());
        let request = crate::actions::dart_lines(&request, &crate::codegen::Gen::new(&project)).join("\n");
        assert!(request.contains("Permission.storage.request()"));
        assert_eq!(request.matches("Permission.photos.request()").count(), 1);
        let mut request_action = crate::actions::new_call(crate::actions::def("request_permissions").unwrap());
        request_action.params.insert("permission".into(), "Photo Library".into());
        project.pages[0].on_load.push(Action::Do(request_action));
        project.settings.insert("perm.Photo Library".into(), "true".into());
        std::fs::write(Path::new(env!("CARGO_MANIFEST_DIR")).join("target/setup-pages-photo.json"), serde_json::to_string_pretty(&project).unwrap()).unwrap();
        set_rows(&mut project, "perm.custom", &[vec!["Custom".into(), "".into(), "RECORD_AUDIO".into(), "Record a voice note".into()]]);
        assert!(permissions(&project).iter().any(|permission| permission.android.as_deref() == Some("android.permission.RECORD_AUDIO")));
        set_rows(&mut project, "perm.custom", &[vec!["Draft".into(), "".into(), "CAMERA".into(), "".into()]]);
        assert!(!permissions(&project).iter().any(|permission| permission.name == "Draft"));
        project.pages[0].on_load.clear();
        project.settings.remove("perm.Photo Library");
        assert!(required_permissions(&project).is_empty());
        assert!(permissions(&project).is_empty());
    }

    #[test]
    fn permission_export_reconciles_removal_and_custom_entries_without_destroying_platform_files() {
        let dir = scratch("permissions");
        std::fs::create_dir_all(dir.join("ios/Runner")).unwrap();
        std::fs::create_dir_all(dir.join("android/app/src/main")).unwrap();
        std::fs::write(
            dir.join("ios/Runner/Info.plist"),
            "<plist><dict><key>CFBundleName</key><string>Preserved</string></dict></plist>",
        )
        .unwrap();
        std::fs::write(dir.join("android/app/src/main/AndroidManifest.xml"),"<manifest xmlns:android=\"http://schemas.android.com/apk/res/android\"><application android:label=\"Preserved\"/></manifest>").unwrap();
        std::fs::write(dir.join("ios/Podfile"),"post_install do |installer|\n  puts 'Preserved'\nend\n").unwrap();
        let mut p = Project::blank("Permissions");
        p.settings.insert("perm.Camera".into(), "true".into());
        set_rows(
            &mut p,
            "perm.custom",
            &[vec![
                "Custom".into(),
                "NSCustomUsageDescription".into(),
                "example.permission.CUSTOM".into(),
                "Use <custom> & data".into(),
                "32".into(),
            ]],
        );
        patch_permissions(&dir, &permissions(&p));
        let first = std::fs::read_to_string(dir.join("ios/Runner/Info.plist")).unwrap();
        assert!(first.contains("&lt;custom&gt; &amp; data"));
        assert!(patch_permissions(&dir, &permissions(&p)).is_empty());
        p.settings.insert("perm.Camera".into(), "false".into());
        set_rows(&mut p, "perm.custom", &[]);
        patch_permissions(&dir, &permissions(&p));
        let plist = std::fs::read_to_string(dir.join("ios/Runner/Info.plist")).unwrap();
        let manifest =
            std::fs::read_to_string(dir.join("android/app/src/main/AndroidManifest.xml")).unwrap();
        assert!(!plist.contains("UsageDescription"));
        assert!(!manifest.contains("uses-permission"));
        assert!(plist.contains("Preserved"));
        assert!(manifest.contains("Preserved"));
    }

    #[test]
    fn schema_sync_and_export_connect_client_and_follow_environment() {
        let mut p = Project::blank("Supabase");
        let schema = json!({"definitions":{"profiles":{"properties":{"id":{"type":"string"},"active":{"type":"boolean"}}}}});
        assert_eq!(apply_schema(&mut p, &schema).unwrap(), 1);
        assert_eq!(apply_schema(&mut p, &schema).unwrap(), 1);
        assert_eq!(p.data_types.len(), 1);
        for (key, value) in [
            ("supabase.enabled", "true"),
            ("supabase.url", "https://prod.example"),
            ("supabase.anon_key", "public-client-key"),
            ("supabase.access_token", "private-management-token"),
        ] {
            p.settings.insert(key.into(), value.into());
        }
        p.current_env = "Development".into();
        p.settings.insert(
            connection_key(&p, "supabase.url"),
            "https://dev.example".into(),
        );
        p.settings.insert(
            connection_key(&p, "supabase.anon_key"),
            "dev-public-key".into(),
        );
        let files = crate::codegen::all_files(&p);
        let text = files
            .iter()
            .map(|f| f.text.clone())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(text.contains("https://dev.example"));
        assert!(!text.contains("https://prod.example"));
        assert!(!text.contains("private-management-token"));
        assert!(files
            .iter()
            .find(|f| f.path == "lib/main.dart")
            .unwrap()
            .text
            .contains("await SupaFlow.initialize()"));
        assert!(text.contains("class ProfilesTable"));
        assert!(text.contains("supabase_flutter:"));
    }

    #[test]
    fn http_worker_handles_post_headers_success_and_server_errors() {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let worker = std::thread::spawn(move || {
            for index in 0..4 {
                let (mut connection, _) = listener.accept().unwrap();
                let mut request = vec![];
                let mut buffer = [0; 4096];
                loop {
                    let count = connection.read(&mut buffer).unwrap();
                    request.extend_from_slice(&buffer[..count]);
                    if count == 0 {
                        break;
                    }
                    if let Some(end) = request.windows(4).position(|b| b == b"\r\n\r\n") {
                        let header = String::from_utf8_lossy(&request[..end]).to_lowercase();
                        let length = header
                            .lines()
                            .find_map(|l| l.strip_prefix("content-length: "))
                            .and_then(|s| s.parse::<usize>().ok())
                            .unwrap_or(0);
                        if request.len() >= end + 4 + length {
                            break;
                        }
                    }
                }
                let request = String::from_utf8_lossy(&request);
                assert!(request.contains("apikey: fixture-key"));
                assert!(request.contains("hello"));
                let (status, body) = match index {
                    0 => (
                        "200 OK",
                        "{\"data\":{\"translations\":[{\"translatedText\":\"bonjour\"}]}} ",
                    ),
                    1 => ("401 Unauthorized", "{\"message\":\"Invalid key\"}"),
                    2 => ("401 Unauthorized", "{\"error\":{\"message\":\"Invalid fixture-key\"}}"),
                    _ => ("302 Found", "redirect"),
                };
                write!(connection,"HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nLocation: /redirect\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
            }
        });
        let headers = vec![("apikey".into(), "fixture-key".into())];
        let url = format!("http://{address}/translate");
        let response = request(&url, &headers, Some(json!({"q":["hello"]}))).unwrap();
        assert_eq!(
            response["data"]["translations"][0]["translatedText"],
            "bonjour"
        );
        for expected in [
            "HTTP 401: Invalid key",
            "HTTP 401: Request rejected",
            "HTTP 302: the server did not return JSON.",
        ] {
            assert_eq!(request(&url, &headers, Some(json!({"q":"hello"}))).unwrap_err(), expected);
        }
        worker.join().unwrap();
    }

    #[test]
    fn setup_controls_toggle_real_saved_settings() {
        use crate::audit::ui_test::click;
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        app.left = LeftTab::Settings;
        app.schema.settings_sel = crate::settings::SECTIONS
            .iter()
            .position(|s| s.name == "Permissions")
            .unwrap();
        click(&ctx, &mut app, [1600.0, 1400.0], "Camera");
        assert_eq!(get(&app.project, "perm.Camera", "false"), "true");
        app.schema.settings_sel = crate::settings::SECTIONS
            .iter()
            .position(|s| s.name == "Supabase")
            .unwrap();
        click(&ctx, &mut app, [1600.0, 1400.0], "Self-hosted");
        click(&ctx, &mut app, [1600.0, 1400.0], "Enable Supabase");
        assert_eq!(get(&app.project, "supabase.enabled", "false"), "true");
        // The settings sidebar also contains Authentication. Open the panel header.
        let output = crate::audit::ui_test::frame(&ctx, &mut app, [1600.0, 1400.0], vec![]);
        let pos = output.shapes.iter().rev().find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.job.text == "Authentication" => Some(text.pos + text.galley.size() / 2.0),
            _ => None,
        }).unwrap();
        for pressed in [true, false] {
            crate::audit::ui_test::frame(&ctx, &mut app, [1600.0, 1400.0], vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE },
            ]);
        }
        click(&ctx, &mut app, [1600.0, 1400.0], "Use Supabase Auth");
        assert_eq!(get(&app.project, "auth.type", ""), "Supabase");
    }

    #[test]
    fn translation_export_fixture_links_pages_components_and_device_language() {
        let mut p = Project::blank("Project Setup Preview");
        p.package_name = "project_setup_preview".into();
        p.pages[0].app_bar.as_mut().unwrap().title = "Welcome".into();
        p.pages[0].root = Node::new(Kind::Column);
        p.pages[0].root.children = vec![
            Node::new(Kind::Text).with(|p| *p.text_mut() = "Hello world".into()),
            Node::new(Kind::LanguageSelector),
        ];
        set_rows(
            &mut p,
            "lang.list",
            &[
                vec!["en".into(), "English".into()],
                vec!["fr".into(), "French".into()],
            ],
        );
        p.settings
            .insert("lang.detect_device".into(), "true".into());
        p.settings.insert("lang.default".into(), "en".into());
        for (source, value) in [
            ("Welcome", "Bienvenue"),
            ("Hello world", "Bonjour le monde"),
        ] {
            crate::localization::set_translation(
                &mut p,
                &crate::localization::key(source),
                "fr",
                value.into(),
            );
        }
        let sources = crate::localization::sources(&p);
        assert_eq!(sources.len(), 2);
        let key = crate::localization::key("Hello world");
        p.pages[0].name = "RenamedPage".into();
        assert!(crate::localization::sources(&p)
            .iter()
            .any(|s| s.key == key));
        let files = crate::codegen::all_files(&p);
        assert!(files
            .iter()
            .find(|f| f.path.starts_with("lib/pages/"))
            .unwrap()
            .text
            .contains("AppLocalizations.of(context)!.helloWorld"));
        assert!(files
            .iter()
            .any(|f| f.path == "lib/l10n/app_fr.arb" && f.text.contains("Bonjour le monde")));
        p.pages[0].nav_item=Some(NavItem{label:"Home".into(),icon:"home".into()});p.show_nav_bar=true;
        let mut second_page = Page::new("SavedPage");
        second_page.nav_item = Some(NavItem { label: "Saved".into(), icon: "favorite".into() });
        p.pages.push(second_page);
        crate::localization::set_translation(&mut p,&crate::localization::key("Home"),"fr","Accueil".into());
        assert!(crate::codegen::main_file(&p).text.contains(&format!("AppLocalizations.of(context)!.{}",crate::localization::standard_names(&p)[&crate::localization::key("Home")])));
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/project-setup-project.json");
        std::fs::write(path, serde_json::to_string_pretty(&p).unwrap()).unwrap();
        let mut button = Node::new(Kind::Button).with(|p| *p.text_mut() = "Request camera".into());
        button.flows.push(ActionFlow {
            trigger: Trigger::OnTap,
            actions: vec![
                Action::Do(crate::actions::new_call(
                    crate::actions::def("request_permissions").unwrap(),
                )),
                Action::Do(crate::actions::new_call(
                    crate::actions::def("set_app_language").unwrap(),
                )),
            ],
        });
        p.pages[0].root.children.push(button);
        p.settings.insert("supabase.enabled".into(), "true".into());
        p.settings
            .insert("supabase.url".into(), "http://127.0.0.1:9999".into());
        p.settings
            .insert("supabase.anon_key".into(), "public-fixture-key".into());
        apply_schema(
            &mut p,
            &json!({"definitions":{"profiles":{"properties":{"id":{"type":"string"}}}}}),
        )
        .unwrap();
        std::fs::write(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("target/project-setup-supabase.json"),
            serde_json::to_string_pretty(&p).unwrap(),
        )
        .unwrap();
    }
}
