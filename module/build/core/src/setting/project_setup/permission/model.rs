use crate::core::model::{Action, Project};
use crate::core::project_setting as setting;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

pub fn permission_info(name: &str) -> (Option<&'static str>, Option<&'static str>, &'static str) {
    match name {
        "Camera" => (Some("NSCameraUsageDescription"), Some("android.permission.CAMERA"), "In order to stream a video, this app requires permission to access the camera."),
        "Microphone" => (Some("NSMicrophoneUsageDescription"), Some("android.permission.RECORD_AUDIO"), "This app requires permissions to record audio."),
        "Photo Library" => (Some("NSPhotoLibraryUsageDescription"), Some("android.permission.READ_MEDIA_IMAGES"), "This app requires access to your photo library to pick pictures."),
        "Location" => (Some("NSLocationWhenInUseUsageDescription"), Some("android.permission.ACCESS_FINE_LOCATION"), "In order to search nearby, this app requires access to your current location."),
        "Contacts" => (Some("NSContactsUsageDescription"), Some("android.permission.READ_CONTACTS"), "This app requires access to your contacts."),
        "Calendar" => (Some("NSCalendarsFullAccessUsageDescription"), Some("android.permission.READ_CALENDAR"), "This app requires access to your calendar."),
        "Bluetooth" => (Some("NSBluetoothAlwaysUsageDescription"), Some("android.permission.BLUETOOTH_CONNECT"), "This app requires Bluetooth to connect to nearby devices."),
        "Notifications" => (None, Some("android.permission.POST_NOTIFICATIONS"), "This app sends you notifications."),
        "Background Location" => (Some("NSLocationAlwaysAndWhenInUseUsageDescription"), Some("android.permission.ACCESS_BACKGROUND_LOCATION"), "This app uses your location in the background."),
        "Photo Library Add" => (Some("NSPhotoLibraryAddUsageDescription"), None, "This app saves images to your photo library."),
        "Speech Recognition" => (Some("NSSpeechRecognitionUsageDescription"), None, "This app converts your speech into text."),
        "Motion" => (Some("NSMotionUsageDescription"), Some("android.permission.ACTIVITY_RECOGNITION"), "This app uses motion and fitness data."),
        "Face ID" => (Some("NSFaceIDUsageDescription"), Some("android.permission.USE_BIOMETRIC"), "This app requires permissions to perform a biometric verification."),
        "App Tracking" => (Some("NSUserTrackingUsageDescription"), None, "Allow this app to track activity for personalized content."),
        "Storage" => (None, Some("android.permission.READ_EXTERNAL_STORAGE"), ""),
        "Media Video" => (None, Some("android.permission.READ_MEDIA_VIDEO"), ""),
        "Media Audio" => (None, Some("android.permission.READ_MEDIA_AUDIO"), ""),
        "Exact Alarms" => (None, Some("android.permission.SCHEDULE_EXACT_ALARM"), ""),
        _ => (None, None, ""),
    }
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

pub fn required_permissions(p: &Project) -> Vec<&'static str> {
    let mut required = std::collections::BTreeSet::new();
    if crate::editor::data::variable_sources::uses_global(p, "Current Device Location") { required.insert("Location"); }
    if !crate::setting::app_setting::live_activity::activities(p).is_empty()
        || crate::setting::app_setting::push::ios_push_active(p)
    {
        required.insert("Notifications");
    }
    let mut visit = |actions: &[Action]| {
        crate::action::walk(actions, &mut |action| {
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
        if !required.contains(name) && !setting::perm::on(name).on(p) {
            continue;
        }
        let (ios, android, default) = permission_info(name);
        let mut message = setting::perm::message(name).or(p, default);
        if message.trim().is_empty() {
            message = default.into();
        }
        let permission = Permission {
            name: name.to_string(),
            ios: ios
                .filter(|_| required.contains(name) || setting::perm::ios(name).on(p))
                .map(str::to_string),
            android: android
                .filter(|_| required.contains(name) || setting::perm::android(name).on(p))
                .filter(|_| *name != "Photo Library" || setting::android::BROAD_MEDIA.on(p))
                .map(str::to_string),
            message,
            max_sdk: setting::perm::max_sdk(name).get(p),
        };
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
        && (required.contains(&"Photo Library") || setting::perm::android("Photo Library").on(p)) {
        all.push(Permission {
            name: "Photo Library (Android 32 and below)".into(), ios: None,
            android: Some("android.permission.READ_EXTERNAL_STORAGE".into()),
            message: String::new(), max_sdk: crate::setting::platform_settings::ANDROID_LEGACY_PHOTO_MAX_API.to_string(),
        });
    }
    for row in setting::perm::CUSTOM.rows(p) {
        if row.len() < 4 || (row[1].trim().is_empty() && row[2].trim().is_empty()) || row[3].trim().is_empty() {
            continue;
        }
        all.push(Permission {
            name: row[0].clone(),
            ios: (!row[1].trim().is_empty()).then(|| row[1].trim().to_string()),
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

pub fn xml(s: &str) -> String {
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
        for name in PERMISSION_NAMES {
            let (key, android, _) = permission_info(name);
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

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> std::path::PathBuf {
        let path = crate::repo::root()
            .join("target/test-scratch/project-setup")
            .join(name);
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn feature_permissions_and_broad_media_follow_original_rules() {
        let mut project = Project::blank("Permission Rules");
        let upload = crate::action::new_call(crate::action::def("upload_save_media").unwrap());
        project.pages[0].on_load.push(Action::Do(upload));
        setting::perm::ios("Camera").set(&mut project, false);
        assert_eq!(required_permissions(&project), vec!["Camera", "Photo Library"]);
        assert!(permissions(&project).iter().any(|permission| permission.name == "Camera" && permission.ios.is_some()));
        let (_, android) = permission_fragments(&permissions(&project));
        assert!(android.contains("READ_EXTERNAL_STORAGE\" android:maxSdkVersion=\"32\""));
        assert!(!android.contains("READ_MEDIA_IMAGES"));
        setting::android::BROAD_MEDIA.set(&mut project, true);
        assert!(permission_fragments(&permissions(&project)).1.contains("READ_MEDIA_IMAGES"));
        let mut request = crate::action::new_call(crate::action::def("request_permissions").unwrap());
        request.params.insert("permission".into(), "Photo Library".into());
        assert_eq!(crate::action::dart_lines(&request, &crate::export::codegen::Gen::new(&project)).join("\n").matches("Permission.photos.request()").count(), 2);
        setting::android::BROAD_MEDIA.set(&mut project, false);
        let request = crate::action::dart_lines(&request, &crate::export::codegen::Gen::new(&project)).join("\n");
        assert!(request.contains("Permission.storage.request()"));
        assert_eq!(request.matches("Permission.photos.request()").count(), 1);
        let mut request_action = crate::action::new_call(crate::action::def("request_permissions").unwrap());
        request_action.params.insert("permission".into(), "Photo Library".into());
        project.pages[0].on_load.push(Action::Do(request_action));
        setting::perm::on("Photo Library").set(&mut project, true);
        std::fs::write(crate::repo::root().join("target/setup-pages-photo.json"), serde_json::to_string_pretty(&project).unwrap()).unwrap();
        setting::perm::CUSTOM.set_rows(&mut project, &[vec!["Custom".into(), "".into(), "RECORD_AUDIO".into(), "Record a voice note".into()]]);
        assert!(permissions(&project).iter().any(|permission| permission.android.as_deref() == Some("android.permission.RECORD_AUDIO")));
        setting::perm::CUSTOM.set_rows(&mut project, &[vec!["Draft".into(), "".into(), "CAMERA".into(), "".into()]]);
        assert!(!permissions(&project).iter().any(|permission| permission.name == "Draft"));
        project.pages[0].on_load.clear();
        setting::perm::on("Photo Library").clear(&mut project);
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
        setting::perm::on("Camera").set(&mut p, true);
        setting::perm::CUSTOM.set_rows(&mut p, &[vec![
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
        setting::perm::on("Camera").set(&mut p, false);
        setting::perm::CUSTOM.set_rows(&mut p, &[]);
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
    fn enabled_permissions_reach_info_plist_and_android_manifest() {
        let dir = scratch("perm");
        std::fs::create_dir_all(dir.join("ios/Runner")).unwrap();
        std::fs::create_dir_all(dir.join("android/app/src/main")).unwrap();
        std::fs::write(dir.join("ios/Runner/Info.plist"), "<plist>\n<dict>\n\t<key>CFBundleName</key>\n\t<string>x</string>\n</dict>\n</plist>\n").unwrap();
        std::fs::write(dir.join("android/app/src/main/AndroidManifest.xml"), "<manifest xmlns:android=\"http://schemas.android.com/apk/res/android\">\n    <application/>\n</manifest>\n").unwrap();
        let mut p = Project::blank("x");
        setting::perm::on("Camera").set(&mut p, true);
        let perms = permissions(&p);
        assert_eq!(perms[0].message, "In order to stream a video, this app requires permission to access the camera.");
        assert_eq!(patch_permissions(&dir, &perms).len(), 2);
        let plist = std::fs::read_to_string(dir.join("ios/Runner/Info.plist")).unwrap();
        assert!(plist.contains("<key>NSCameraUsageDescription</key>"));
        let man = std::fs::read_to_string(dir.join("android/app/src/main/AndroidManifest.xml")).unwrap();
        assert!(man.contains("android.permission.CAMERA"));
        assert!(patch_permissions(&dir, &perms).is_empty());
    }
}
