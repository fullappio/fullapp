use crate::core::model::Project;
use crate::core::project_setting as setting;

pub const DOCS: &str = "https://docs.flutterflow.io/concepts/notifications/push-notifications/";
pub const TUTORIAL: &str = "https://www.youtube.com/watch?v=MNWa3mTzw7o";
pub const GRANULARITIES: [&str; 4] = ["1 minute", "5 minutes", "15 minutes", "1 Hour"];

pub const TIP_SCHEDULING: &str = "Allow you or your users to schedule push notifications to be sent at a later date.";
pub const TIP_AUTO_PROMPT: &str = "If true, your app will automatically prompt the user for permission to receive push notifications when your app detects that this is necessary. If false, you will need to manually request permission using the Request Permissions action at the appropriate time in your app.\n\nOn web, prefer the manual flow: browsers require a user gesture to show the permission prompt. Safari rejects a gesture-less request outright and Chrome deprioritizes it, so an automatic prompt right after login is unreliable.";
pub const PERMISSION_BANNER: &str = "Turn on the Notifications permission in the Permissions tab and give it a permission message.";

pub const BACKENDS: [(&str, &str); 5] = [
    ("Firebase", "Firebase (Cloud Functions + FCM)"),
    ("Firebase FCM Only", "Firebase FCM Only (Push without Firebase backend)"),
    ("Supabase", "Supabase (Edge Function + APNs / FCM)"),
    ("Appwrite", "Appwrite (Messaging APNs / FCM)"),
    ("OneSignal", "OneSignal"),
];

pub const ERROR_CONFIG: &str = "Push Notifications Config — In order to use push notifications, the project must use Firebase Auth and have a Users Collection configured.";
pub const ERROR_NOT_DEPLOYED: &str = "Push Notifications Config — Firebase functions not deployed for push notifications.";
pub const ERROR_FCM_ONLY_FIREBASE: &str = "Push Notifications Config — Firebase FCM Only needs a Firebase project connected in Project Settings › Backend › Firebase (no Firebase Auth or Firestore required).";
pub const ERROR_SUPABASE_BACKEND: &str = "Push Notifications Config — Supabase push requires Supabase to be enabled and configured in Project Settings › Backend › Supabase.";
pub const ERROR_SUPABASE_NOT_DEPLOYED: &str = "Push Notifications Config — Supabase push tables and Edge Function are not deployed yet. Click Deploy Push System.";
pub const ERROR_APPWRITE_BACKEND: &str = "Push Notifications Config — Appwrite push requires Appwrite to be enabled and configured in Project Settings › Backend › Appwrite.";
pub const ERROR_APPWRITE_NOT_DEPLOYED: &str = "Push Notifications Config — Appwrite Messaging providers (APNs/FCM) are not deployed yet. Click Deploy Push System.";
pub const ERROR_ONESIGNAL_BACKEND: &str = "Push Notifications Config — OneSignal push requires OneSignal to be enabled and configured in Settings › OneSignal.";
pub const WARNING_IOS_APP_STORE_APNS: &str = "Push Notifications Config — iOS push delivery requires Apple Team ID and App Store / APNs key in Mobile Deployment App Store.";
pub const DEPLOY_MESSAGE: &str = "Deploying the push notification functions needs your Firebase account: export the code, then run « firebase deploy --only functions ».";

pub fn enabled(p: &Project) -> bool { setting::push::ENABLED.on(p) }

/// Switches Push Notifications on or off. Turning it off also clears dependent push sub-flags
/// so disabled push notifications never leak FCM/Supabase/Appwrite push transport or iOS APNs flags.
pub fn set_enabled(p: &mut Project, on: bool) {
    setting::push::ENABLED.set(p, on);
    if !on {
        setting::push::SCHEDULING.set(p, false);
        setting::push::PERMISSION_ON_LAUNCH.set(p, false);
        setting::push::USE_FCM_TRANSPORT.set(p, false);
        setting::supabase::PUSH.set(p, false);
        setting::appwrite::PUSH.set(p, false);
    }
}

pub fn backend(p: &Project) -> &'static str {
    let raw = setting::push::BACKEND.get(p);
    BACKENDS
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(raw.trim()))
        .map(|(k, _)| *k)
        .unwrap_or("Firebase")
}

pub fn is_fcm_only(p: &Project) -> bool {
    enabled(p) && backend(p) == "Firebase FCM Only"
}

pub fn uses_fcm_transport(p: &Project) -> bool {
    if !enabled(p) {
        return fcm_bridge_active(p);
    }
    match backend(p) {
        "Firebase" | "Firebase FCM Only" => crate::setting::project_setup::firebase::export::ready(p),
        "Supabase" | "Appwrite" => {
            setting::push::USE_FCM_TRANSPORT.on(p)
                && crate::setting::project_setup::firebase::export::ready(p)
        }
        _ => false,
    }
}

pub fn scheduling(p: &Project) -> bool { enabled(p) && setting::push::SCHEDULING.on(p) }
pub fn auto_prompt(p: &Project) -> bool { enabled(p) && setting::push::PERMISSION_ON_LAUNCH.on(p) }

pub fn firebase_push_active(p: &Project) -> bool {
    let fb_on = crate::setting::project_setup::firebase::export::enabled(p);
    (enabled(p) && matches!(backend(p), "Firebase" | "Firebase FCM Only") && fb_on)
        || (crate::setting::project_setup::firebase::export::ready(p)
            && crate::action::export::uses(p, &["trigger_push_notification"]))
}

pub fn supabase_push_active(p: &Project) -> bool {
    setting::supabase::ENABLED.on(p)
        && (setting::supabase::PUSH.on(p) || (enabled(p) && backend(p) == "Supabase"))
}

pub fn appwrite_push_active(p: &Project) -> bool {
    setting::appwrite::ENABLED.on(p)
        && (setting::appwrite::PUSH.on(p) || (enabled(p) && backend(p) == "Appwrite"))
}

pub fn onesignal_push_active(p: &Project) -> bool {
    setting::onesignal::ENABLED.on(p) && (enabled(p) && backend(p) == "OneSignal" || !enabled(p))
        || setting::onesignal::ENABLED.on(p)
}

/// True whenever any enabled push notification setup requires iOS APNs & remote notifications
/// (`aps-environment`, `UIBackgroundModes: remote-notification`, `UNUserNotificationCenter` delegate,
/// and `CODE_SIGN_ENTITLEMENTS` in Xcode).
pub fn ios_push_active(p: &Project) -> bool {
    firebase_push_active(p)
        || supabase_push_active(p)
        || appwrite_push_active(p)
        || onesignal_push_active(p)
}

/// True when Supabase or Appwrite push uses Firebase Cloud Messaging alongside an active Firebase connection.
pub fn fcm_bridge_active(p: &Project) -> bool {
    crate::setting::project_setup::firebase::export::ready(p)
        && ((supabase_push_active(p) && setting::push::USE_FCM_TRANSPORT.on(p))
            || (appwrite_push_active(p) && setting::push::USE_FCM_TRANSPORT.on(p))
            || (enabled(p) && backend(p) == "Firebase FCM Only"))
}

pub fn deployment_hash(p: &Project) -> String {
    let b = backend(p);
    let sig = format!(
        "{b}|{}|{}|{}|{}|{}|{}|{}",
        scheduling(p),
        granularity(p),
        setting::push::USE_FCM_TRANSPORT.on(p),
        crate::setting::app_setting::mobile_deployment::team_id(p),
        crate::setting::app_setting::mobile_deployment::apns_key_id(p),
        crate::setting::app_setting::mobile_deployment::apns_sandbox(p),
        crate::setting::general::app_details::ios_bundle(p),
    );
    crate::run::localrun::podfile_hash(sig.as_bytes())
}

pub fn deployed(p: &Project) -> bool {
    let saved = setting::push::DEPLOYED_HASH.get(p);
    let saved_backend = setting::push::DEPLOYED_BACKEND.get(p);
    !saved.is_empty() && saved == deployment_hash(p) && saved_backend == backend(p)
}

pub fn active_backend_ready(p: &Project) -> bool {
    if !enabled(p) {
        return false;
    }
    match backend(p) {
        "Firebase" => {
            crate::setting::project_setup::firebase::export::ready(p)
                && crate::action::online::firebase_auth(p)
                && !setting::auth::USERS_COLLECTION.is_blank(p)
        }
        "Firebase FCM Only" => crate::setting::project_setup::firebase::export::ready(p),
        "Supabase" => crate::setting::integration::supabase::page::ready(p),
        "Appwrite" => crate::setting::integration::appwrite::active(p),
        "OneSignal" => setting::onesignal::ENABLED.on(p) && !setting::onesignal::APP_ID.is_blank(p),
        _ => false,
    }
}

const XML_START: &str = "<!-- FullApp push -->";
const XML_END: &str = "<!-- /FullApp push -->";
const MODE_START: &str = "<!-- FullApp push mode -->";
const MODE_END: &str = "<!-- /FullApp push mode -->";
const SWIFT_IMPORT: &str = "import UserNotifications // FullApp push-import\n";
const SWIFT_START: &str = "// FullApp push-delegate";
const SWIFT_END: &str = "// /FullApp push-delegate";

fn strip_marked_blocks(mut s: String, start: &str, end: &str) -> String {
    while let Some(a) = s.find(start) {
        let Some(rel_b) = s[a..].find(end) else { break };
        let line_start = s[..a]
            .rfind('\n')
            .map(|n| n + 1)
            .filter(|&ls| s[ls..a].trim().is_empty())
            .unwrap_or(a);
        let mut after = a + rel_b + end.len();
        if s[after..].starts_with('\n') {
            after += 1;
        }
        s.replace_range(line_start..after, "");
    }
    s
}

fn insert_before_last_dict_close(s: &mut String, block: &str) {
    if let Some(at) = s.rfind("</dict>") {
        let line = s[..at].rfind('\n').map(|n| n + 1).unwrap_or(at);
        let at = if s[line..at].trim().is_empty() { line } else { at };
        s.insert_str(at, block);
    }
}

fn patch_ios_entitlements(active: bool, sandbox: bool, source: String) -> String {
    let mut s = strip_marked_blocks(source, XML_START, XML_END);
    if !active || s.contains("<key>aps-environment</key>") {
        return s;
    }
    let env = if sandbox { "development" } else { "production" };
    let block = format!(
        "    {XML_START}\n    <key>aps-environment</key>\n    <string>{env}</string>\n    {XML_END}\n"
    );
    insert_before_last_dict_close(&mut s, &block);
    s
}

fn patch_ios_info_plist(active: bool, source: String) -> String {
    let mut s = strip_marked_blocks(source, XML_START, XML_END);
    s = strip_marked_blocks(s, MODE_START, MODE_END);
    if !active {
        return s;
    }
    const KEY: &str = "<key>UIBackgroundModes</key>";
    if let Some(kpos) = s.find(KEY) {
        let after_key = kpos + KEY.len();
        if let Some(arr_rel) = s[after_key..].find("<array>") {
            let arr_start = after_key + arr_rel + "<array>".len();
            if let Some(end_rel) = s[arr_start..].find("</array>") {
                let arr_end = arr_start + end_rel;
                let existing = &s[arr_start..arr_end];
                let mut add = String::new();
                for mode in ["fetch", "remote-notification"] {
                    let needle = format!("<string>{mode}</string>");
                    if !existing.contains(&needle) {
                        add.push_str(&format!("        {MODE_START}{needle}{MODE_END}\n"));
                    }
                }
                if !add.is_empty() {
                    let line = s[..arr_end].rfind('\n').map(|n| n + 1).unwrap_or(arr_end);
                    let at = if s[line..arr_end].trim().is_empty() { line } else { arr_end };
                    s.insert_str(at, &add);
                }
            }
        }
        return s;
    }
    let block = format!(
        "    {XML_START}\n    <key>UIBackgroundModes</key>\n    <array>\n        <string>fetch</string>\n        <string>remote-notification</string>\n    </array>\n    {XML_END}\n"
    );
    insert_before_last_dict_close(&mut s, &block);
    s
}

fn patch_ios_app_delegate(active: bool, source: String) -> String {
    let mut s = source.replace(SWIFT_IMPORT, "");
    s = strip_marked_blocks(s, SWIFT_START, SWIFT_END);
    if !active {
        return s;
    }
    if !s.contains("import UserNotifications") {
        if let Some(i) = s.find("import UIKit\n") {
            s.insert_str(i + "import UIKit\n".len(), SWIFT_IMPORT);
        } else {
            s.insert_str(0, SWIFT_IMPORT);
        }
    }
    if !s.contains("UNUserNotificationCenter.current().delegate") {
        let anchor = s
            .find("    GeneratedPluginRegistrant.register(with: self)")
            .or_else(|| s.find("    return super.application("));
        if let Some(at) = anchor {
            let snippet = format!(
                "    {SWIFT_START}\n    if #available(iOS 10.0, *) {{\n      UNUserNotificationCenter.current().delegate = self as? UNUserNotificationCenterDelegate\n    }}\n    {SWIFT_END}\n"
            );
            s.insert_str(at, &snippet);
        }
    }
    s
}

/// Reconciles iOS push notification native files (`Runner.entitlements`, `Info.plist`, `AppDelegate.swift`)
/// cleanly on both activation and deactivation.
pub fn platform_file(p: &Project, path: &str, source: String) -> String {
    let active = ios_push_active(p);
    let sandbox = crate::setting::app_setting::mobile_deployment::apns_sandbox(p);
    match path {
        "ios/Runner/Runner.entitlements" => patch_ios_entitlements(active, sandbox, source),
        "ios/Runner/Info.plist" => patch_ios_info_plist(active, source),
        "ios/Runner/AppDelegate.swift" => patch_ios_app_delegate(active, source),
        _ => source,
    }
}
pub fn granularity(p: &Project) -> &'static str {
    let g = setting::push::GRANULARITY.get(p);
    GRANULARITIES.iter().copied().find(|x| *x == g).unwrap_or("1 Hour")
}
pub fn granularity_minutes(p: &Project) -> u32 {
    match granularity(p) { "1 minute" => 1, "5 minutes" => 5, "15 minutes" => 15, _ => 60 }
}

/// Returns `(severity, message, target_section)` for every Push Notifications prerequisite/deployment issue.
pub fn prerequisite_issues(p: &Project) -> Vec<(u8, String, &'static str)> {
    if !enabled(p) { return vec![]; }
    let mut v = vec![];
    match backend(p) {
        "Firebase" => {
            if !crate::action::online::firebase_auth(p) || setting::auth::USERS_COLLECTION.is_blank(p) {
                v.push((2, ERROR_CONFIG.into(), "Authentication"));
            }
            if !crate::run::local_backend::services(p) && !deployed(p) {
                v.push((2, ERROR_NOT_DEPLOYED.into(), "Push Notifications"));
            }
        }
        "Firebase FCM Only" => {
            if !crate::setting::project_setup::firebase::export::ready(p) {
                v.push((2, ERROR_FCM_ONLY_FIREBASE.into(), "Firebase"));
            }
        }
        "Supabase" => {
            if !crate::setting::integration::supabase::page::ready(p) {
                v.push((2, ERROR_SUPABASE_BACKEND.into(), "Supabase"));
            } else if !deployed(p) {
                v.push((1, ERROR_SUPABASE_NOT_DEPLOYED.into(), "Push Notifications"));
            }
        }
        "Appwrite" => {
            if !crate::setting::integration::appwrite::active(p) {
                v.push((2, ERROR_APPWRITE_BACKEND.into(), "Appwrite"));
            } else if !deployed(p) {
                v.push((1, ERROR_APPWRITE_NOT_DEPLOYED.into(), "Push Notifications"));
            }
        }
        "OneSignal" => {
            if !setting::onesignal::ENABLED.on(p) || setting::onesignal::APP_ID.is_blank(p) {
                v.push((2, ERROR_ONESIGNAL_BACKEND.into(), "OneSignal"));
            }
        }
        _ => {}
    }
    if crate::setting::platform_settings::enabled(p).contains(&"ios")
        && !crate::setting::app_setting::mobile_deployment::apns_ready(p)
        && backend(p) != "Firebase"
    {
        v.push((1, WARNING_IOS_APP_STORE_APNS.into(), "Mobile Deployment"));
    }
    v
}

pub fn issues(p: &Project) -> Vec<(u8, String)> {
    prerequisite_issues(p).into_iter().map(|(s, m, _)| (s, m)).collect()
}

pub fn util_dart(p: &Project, util: &str) -> String {
    let mut t = util.to_string();
    if !auto_prompt(p) {
        t = t.replace("    await FirebaseMessaging.instance.requestPermission();\n", "");
    }
    if scheduling(p) {
        t = t.replacen("  required Map<String, dynamic> parameterData,\n}) {", "  required Map<String, dynamic> parameterData,\n  DateTime? scheduledTime,\n}) {", 1)
            .replacen("    'timestamp': FieldValue.serverTimestamp(),\n", "    'timestamp': FieldValue.serverTimestamp(),\n    if (scheduledTime != null) 'scheduled_time': Timestamp.fromDate(scheduledTime),\n", 1);
    }
    t
}

pub fn param_shown(p: &Project, action: &str, key: &str) -> bool {
    !(action == "trigger_push_notification" && key == "scheduled_time") || scheduling(p)
}

pub fn with_schedule(p: &Project, c: &crate::core::model::ActionCall, line: String) -> String {
    let value = c.get("scheduled_time");
    if !scheduling(p) || value.trim().is_empty() { return line; }
    let ty = crate::editor::code::custom::Parameter { name: "scheduled_time".into(), ty: "DateTime".into(), is_list: false, nullable: true };
    let time = crate::editor::code::custom::value_dart(value, &ty, p);
    match line.strip_suffix(");") {
        Some(head) => format!("{head} scheduledTime: {time},);"),
        None => line,
    }
}

pub fn functions_js(p: &Project, js: String) -> String {
    if !scheduling(p) { return js; }
    let minutes = granularity_minutes(p);
    let start = "  .onCreate(async (snapshot) => {\n    const data = snapshot.data();\n";
    let end = "    await snapshot.ref.update({ status: \"succeeded\", num_sent: tokens.length });\n  });\n";
    if !js.contains(start) || !js.contains(end) { return js; }
    let js = js.replacen(start, "  .onCreate(async (snapshot) => {\n    if (scheduledLater(snapshot.data())) return;\n    await sendPushNotification(snapshot);\n  });\n\nasync function sendPushNotification(snapshot) {\n    const data = snapshot.data();\n", 1)
        .replacen(end, "    await snapshot.ref.update({ status: \"succeeded\", num_sent: tokens.length });\n}\n", 1);
    format!("{js}
// Allow Scheduling (Scheduler Granularity: {granularity}): a notification whose scheduled_time is later is sent by
// this function, which runs every {minutes} minutes.
function scheduledLater(data) {{
  return Boolean(data.scheduled_time) && data.scheduled_time.toDate() > new Date();
}}

exports.sendScheduledPushNotifications = functions.pubsub
  .schedule(\"every {minutes} minutes\")
  .onRun(async () => {{
    const due = await firestore
      .collection(\"ff_push_notifications\")
      .where(\"scheduled_time\", \"<=\", admin.firestore.Timestamp.now())
      .get();
    for (const doc of due.docs) {{
      if (doc.data().status) continue;
      await sendPushNotification(doc);
    }}
  }});
", granularity = granularity(p))
}

#[cfg(test)]
mod ios_push_tests {
    use super::*;
    use crate::core::model::project_from_template;
    use crate::editor::code::file_editor;
    use crate::export::codegen;
    use crate::setting::platform_settings;

    fn file(p: &Project, path: &str) -> String {
        codegen::all_files(p)
            .into_iter()
            .find(|f| f.path == path)
            .map(|f| f.text)
            .unwrap_or_else(|| panic!("missing {path}"))
    }

    const SAMPLE_PBX: &str = "\t\t\t\tPRODUCT_BUNDLE_IDENTIFIER = com.mycompany.mytesta;\n\t\t\t\tPRODUCT_BUNDLE_IDENTIFIER = com.mycompany.mytesta.RunnerTests;\n\t\t\t\tPRODUCT_BUNDLE_IDENTIFIER = com.mycompany.mytesta.LiveActivitiesWidget;\n";

    fn assert_ios_push(p: &Project, expected: bool) {
        assert_eq!(ios_push_active(p), expected, "ios_push_active mismatch");
        let ent = file(p, "ios/Runner/Runner.entitlements");
        let plist = file(p, "ios/Runner/Info.plist");
        let delegate = file(p, "ios/Runner/AppDelegate.swift");
        assert!(file_editor::xml_errors("ios/Runner/Runner.entitlements", &ent).is_empty(), "{ent}");
        assert!(file_editor::xml_errors("ios/Runner/Info.plist", &plist).is_empty(), "{plist}");
        assert_eq!(ent.contains("<key>aps-environment</key>"), expected, "entitlements:\n{ent}");
        assert_eq!(plist.contains("<key>UIBackgroundModes</key>"), expected, "plist:\n{plist}");
        assert_eq!(plist.contains("<string>remote-notification</string>"), expected, "plist:\n{plist}");
        assert_eq!(delegate.contains("UNUserNotificationCenter.current().delegate"), expected, "delegate:\n{delegate}");
        assert_eq!(delegate.contains("import UserNotifications"), expected, "delegate:\n{delegate}");
        let pbx = platform_settings::xcode_entitlements(p, SAMPLE_PBX);
        let expected_pbx = if platform_settings::has_ios_entitlements(p) { 1 } else { 0 };
        assert_eq!(pbx.matches("CODE_SIGN_ENTITLEMENTS = Runner/Runner.entitlements;").count(), expected_pbx, "pbx:\n{pbx}");
    }

    #[test]
    fn every_backend_push_activates_and_deactivates_cleanly() {
        let mut p = project_from_template("Blank", "mytesta");
        assert_ios_push(&p, false);

        // 1. Firebase push on -> off, and push on + Firebase off -> off
        crate::setting::project_setup::firebase::export::connect_for_tests(&mut p, "demo");
        setting::push::ENABLED.set(&mut p, true);
        assert_ios_push(&p, true);
        setting::push::ENABLED.set(&mut p, false);
        assert_ios_push(&p, false);
        setting::push::ENABLED.set(&mut p, true);
        setting::firebase::ENABLED.set(&mut p, false);
        assert_ios_push(&p, false);
        setting::push::ENABLED.set(&mut p, false);

        // 2. Supabase push on -> off, and push on + Supabase off -> off
        setting::supabase::ENABLED.set(&mut p, true);
        setting::supabase::URL.set(&mut p, "https://example.supabase.co");
        setting::supabase::ANON_KEY.set(&mut p, "anon_key");
        setting::supabase::PUSH.set(&mut p, true);
        assert!(issues(&p).is_empty(), "Supabase push must not require Firebase Auth");
        assert_ios_push(&p, true);
        setting::supabase::PUSH.set(&mut p, false);
        assert_ios_push(&p, false);
        setting::supabase::PUSH.set(&mut p, true);
        setting::supabase::ENABLED.set(&mut p, false);
        assert_ios_push(&p, false);
        setting::supabase::PUSH.set(&mut p, false);

        // 3. Appwrite push on -> off, and push on + Appwrite off -> off
        setting::appwrite::ENABLED.set(&mut p, true);
        setting::appwrite::ENDPOINT.set(&mut p, "https://cloud.appwrite.io/v1");
        setting::appwrite::PROJECT_ID.set(&mut p, "proj1");
        setting::appwrite::PUSH.set(&mut p, true);
        assert!(issues(&p).is_empty());
        assert_ios_push(&p, true);
        setting::appwrite::PUSH.set(&mut p, false);
        assert_ios_push(&p, false);
        setting::appwrite::PUSH.set(&mut p, true);
        setting::appwrite::ENABLED.set(&mut p, false);
        assert_ios_push(&p, false);
        setting::appwrite::PUSH.set(&mut p, false);

        // 4. OneSignal on -> off
        setting::onesignal::ENABLED.set(&mut p, true);
        assert_ios_push(&p, true);
        setting::onesignal::ENABLED.set(&mut p, false);
        assert_ios_push(&p, false);
    }

    #[test]
    fn supabase_and_appwrite_fcm_bridge_follow_firebase_state() {
        let mut p = project_from_template("Blank", "mytesta");
        setting::supabase::ENABLED.set(&mut p, true);
        setting::supabase::URL.set(&mut p, "https://example.supabase.co");
        setting::supabase::ANON_KEY.set(&mut p, "anon_key");
        setting::supabase::PUSH.set(&mut p, true);
        // Without Firebase connected: iOS APNs is on, no firebase_messaging import in SupaFlow.
        assert!(!file(&p, "pubspec.yaml").contains("firebase_messaging"));
        assert!(!file(&p, "lib/backend/supabase/supabase.dart").contains("getFcmToken"));

        // Connect Firebase alongside Supabase Auth + Supabase Push (Kealy Studio flow)
        crate::setting::project_setup::firebase::export::connect_for_tests(&mut p, "demo");
        assert!(file(&p, "pubspec.yaml").contains("firebase_messaging:"));
        let sb = file(&p, "lib/backend/supabase/supabase.dart");
        assert!(sb.contains("getFcmToken") && sb.contains("getAPNSToken") && sb.contains("requestPushPermission"), "{sb}");

        // Appwrite + Firebase FCM bridge
        setting::appwrite::ENABLED.set(&mut p, true);
        setting::appwrite::ENDPOINT.set(&mut p, "https://cloud.appwrite.io/v1");
        setting::appwrite::PROJECT_ID.set(&mut p, "proj1");
        setting::appwrite::PUSH.set(&mut p, true);
        let aw = file(&p, "lib/backend/appwrite/appwrite.dart");
        assert!(aw.contains("getFcmToken") && aw.contains("getAPNSToken") && aw.contains("requestPushPermission"), "{aw}");

        // Disable Firebase: FCM helpers & package disappear, iOS APNs stays on for Supabase/Appwrite
        setting::firebase::ENABLED.set(&mut p, false);
        assert!(!file(&p, "pubspec.yaml").contains("firebase_messaging"));
        assert!(!file(&p, "lib/backend/supabase/supabase.dart").contains("getFcmToken"));
        assert!(!file(&p, "lib/backend/appwrite/appwrite.dart").contains("getFcmToken"));
        assert_ios_push(&p, true);
    }

    #[test]
    fn dynamic_links_and_custom_plist_entries_survive_push_toggling() {
        let mut p = project_from_template("Blank", "mytesta");
        setting::dl::ENABLED.set(&mut p, true);
        setting::dl::DOMAIN.set(&mut p, "links.example.com");
        setting::supabase::ENABLED.set(&mut p, true);
        setting::supabase::PUSH.set(&mut p, true);

        let ent = file(&p, "ios/Runner/Runner.entitlements");
        assert!(ent.contains("applinks:links.example.com") && ent.contains("aps-environment"), "{ent}");
        assert!(file_editor::xml_errors("ios/Runner/Runner.entitlements", &ent).is_empty());

        // Turn off push: Dynamic Links & CODE_SIGN_ENTITLEMENTS remain, aps-environment & plist push go away
        setting::supabase::PUSH.set(&mut p, false);
        let ent = file(&p, "ios/Runner/Runner.entitlements");
        assert!(ent.contains("applinks:links.example.com") && !ent.contains("aps-environment"), "{ent}");
        let pbx = platform_settings::xcode_entitlements(&p, SAMPLE_PBX);
        assert_eq!(pbx.matches("CODE_SIGN_ENTITLEMENTS = Runner/Runner.entitlements;").count(), 1);
        assert!(!file(&p, "ios/Runner/Info.plist").contains("UIBackgroundModes"));

        // Custom UIBackgroundModes + custom aps-environment must not duplicate and must survive deactivation
        let custom_plist = "<plist version=\"1.0\"><dict>\n    <key>UIBackgroundModes</key>\n    <array>\n        <string>audio</string>\n    </array>\n</dict></plist>\n";
        let merged = patch_ios_info_plist(true, custom_plist.into());
        assert!(file_editor::xml_errors("ios/Runner/Info.plist", &merged).is_empty(), "{merged}");
        assert_eq!(merged.matches("<key>UIBackgroundModes</key>").count(), 1, "{merged}");
        assert!(merged.contains("<string>audio</string>") && merged.contains("<string>fetch</string>") && merged.contains("<string>remote-notification</string>"), "{merged}");
        let cleaned = patch_ios_info_plist(false, merged);
        assert!(cleaned.contains("<string>audio</string>") && !cleaned.contains("remote-notification") && !cleaned.contains("<string>fetch</string>"), "{cleaned}");

        let custom_ent = "<plist version=\"1.0\"><dict>\n    <key>aps-environment</key>\n    <string>development</string>\n</dict></plist>\n";
        let ent_on = patch_ios_entitlements(true, false, custom_ent.into());
        assert_eq!(ent_on.matches("<key>aps-environment</key>").count(), 1);
        assert!(ent_on.contains("<string>development</string>"));
        let ent_off = patch_ios_entitlements(false, false, ent_on);
        assert!(ent_off.contains("<string>development</string>"), "user custom aps-environment kept");
    }

    #[test]
    fn reexport_on_disk_reconciles_activation_and_deactivation() {
        let dir = crate::repo::root().join("target/test-scratch/ios-push-reexport");
        let _ = std::fs::remove_dir_all(&dir);
        let mut p = project_from_template("Blank", "mytesta");
        setting::supabase::ENABLED.set(&mut p, true);
        setting::supabase::URL.set(&mut p, "https://example.supabase.co");
        setting::supabase::ANON_KEY.set(&mut p, "anon_key");
        setting::supabase::PUSH.set(&mut p, true);

        // Export 1: Supabase push ON
        codegen::export_report(&p, &dir).unwrap();
        let read = |rel: &str| std::fs::read_to_string(dir.join(rel)).unwrap();
        assert!(read("ios/Runner/Runner.entitlements").contains("aps-environment"));
        assert!(read("ios/Runner/Info.plist").contains("remote-notification"));
        assert!(read("ios/Runner/AppDelegate.swift").contains("UNUserNotificationCenter.current().delegate"));
        assert!(read("ios/Runner.xcodeproj/project.pbxproj").contains("CODE_SIGN_ENTITLEMENTS = Runner/Runner.entitlements;"));
        assert!(read("android/app/src/main/AndroidManifest.xml").contains("android.permission.POST_NOTIFICATIONS"));

        // Export 2: Turn Supabase push OFF -> everything cleanly stripped on disk!
        setting::supabase::PUSH.set(&mut p, false);
        codegen::export_report(&p, &dir).unwrap();
        assert!(!read("ios/Runner/Runner.entitlements").contains("aps-environment"));
        assert!(!read("ios/Runner/Info.plist").contains("remote-notification"));
        assert!(!read("ios/Runner/Info.plist").contains("UIBackgroundModes"));
        assert!(!read("ios/Runner/AppDelegate.swift").contains("UNUserNotificationCenter.current().delegate"));
        assert!(!read("ios/Runner/AppDelegate.swift").contains("import UserNotifications"));
        assert!(read("ios/Runner/AppDelegate.swift").contains("class AppDelegate") && read("ios/Runner/AppDelegate.swift").contains("GeneratedPluginRegistrant.register(with: self)"));
        assert!(!read("ios/Runner.xcodeproj/project.pbxproj").contains("CODE_SIGN_ENTITLEMENTS = Runner/Runner.entitlements;"));
        assert!(!read("android/app/src/main/AndroidManifest.xml").contains("android.permission.POST_NOTIFICATIONS"));

        // Export 3: Turn Appwrite + Appwrite push ON -> cleanly re-enabled on disk without duplicates!
        setting::appwrite::ENABLED.set(&mut p, true);
        setting::appwrite::ENDPOINT.set(&mut p, "https://cloud.appwrite.io/v1");
        setting::appwrite::PROJECT_ID.set(&mut p, "proj1");
        setting::appwrite::PUSH.set(&mut p, true);
        codegen::export_report(&p, &dir).unwrap();
        assert_eq!(read("ios/Runner/Runner.entitlements").matches("<key>aps-environment</key>").count(), 1);
        assert_eq!(read("ios/Runner/Info.plist").matches("<key>UIBackgroundModes</key>").count(), 1);
        assert_eq!(read("ios/Runner/AppDelegate.swift").matches("UNUserNotificationCenter.current().delegate").count(), 1);
        assert!(read("ios/Runner.xcodeproj/project.pbxproj").contains("CODE_SIGN_ENTITLEMENTS = Runner/Runner.entitlements;"));

        // Export 4: Turn Appwrite OFF (leaving appwrite.push = true) -> cleanly stripped on disk!
        setting::appwrite::ENABLED.set(&mut p, false);
        codegen::export_report(&p, &dir).unwrap();
        assert!(!read("ios/Runner/Runner.entitlements").contains("aps-environment"));
        assert!(!read("ios/Runner/Info.plist").contains("remote-notification"));
        assert!(!read("ios/Runner/AppDelegate.swift").contains("UNUserNotificationCenter.current().delegate"));
        assert!(!read("ios/Runner.xcodeproj/project.pbxproj").contains("CODE_SIGN_ENTITLEMENTS = Runner/Runner.entitlements;"));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
