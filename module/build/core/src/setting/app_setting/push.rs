//! APP SETTINGS › Push Notifications as FlutterFlow Studio 7.2.44 draws it, measured on its captures
//! (evidence/settings-parite-20261121/flutterflow/03-app-settings/02-push-notifications, 1600×1000): Enable Push
//! Notifications, Allow Scheduling and its Scheduler Granularity, Automatically Prompt Users for Permission and, off,
//! the banner that opens the Permissions page, the folding Deployment Status; the problems the original lists; their
//! effect on the exported code (the permission asked or not when the user signs in, the scheduled sending in the
//! Cloud Functions).
//!
//! The settings (`project.settings`): `push.enabled`, `push.scheduling`, `push.granularity` (« 1 minute »,
//! « 5 minutes », « 15 minutes », « 1 Hour »), `push.permission_on_launch`.
//!
//! The original turns the Notifications permission on without a message when Automatically Prompt is turned off
//! (and leaves it on: an error stays after Push is turned off). FullApp leaves the Permissions page alone: the banner
//! says what to do and opens it.
use crate::core::model::Project;
use crate::core::project_setting as setting;

pub const DOCS: &str = "https://docs.flutterflow.io/concepts/notifications/push-notifications/";
pub const TUTORIAL: &str = "https://www.youtube.com/watch?v=MNWa3mTzw7o";
pub const GRANULARITIES: [&str; 4] = ["1 minute", "5 minutes", "15 minutes", "1 Hour"];

pub const TIP_SCHEDULING: &str = "Allow you or your users to schedule push notifications to be sent at a later date.";
pub const TIP_AUTO_PROMPT: &str = "If true, your app will automatically prompt the user for permission to receive push notifications when your app detects that this is necessary. If false, you will need to manually request permission using the Request Permissions action at the appropriate time in your app.\n\nOn web, prefer the manual flow: browsers require a user gesture to show the permission prompt. Safari rejects a gesture-less request outright and Chrome deprioritizes it, so an automatic prompt right after login is unreliable.";
pub const PERMISSION_BANNER: &str = "Turn on the Notifications permission in the Permissions tab and give it a permission message.";

// The original's issues panel (capture 08).
pub const ERROR_CONFIG: &str = "Push Notifications Config — In order to use push notifications, the project must use Firebase Auth and have a Users Collection configured.";
pub const ERROR_NOT_DEPLOYED: &str = "Push Notifications Config — Firebase functions not deployed for push notifications.";
pub const DEPLOY_MESSAGE: &str = "Deploying the push notification functions needs your Firebase account: export the code, then run « firebase deploy --only functions ».";

// ------------------------------------------------------------------------------------------------ the settings

pub fn enabled(p: &Project) -> bool { setting::push::ENABLED.on(p) }
pub fn scheduling(p: &Project) -> bool { enabled(p) && setting::push::SCHEDULING.on(p) }
pub fn auto_prompt(p: &Project) -> bool { setting::push::PERMISSION_ON_LAUNCH.on(p) }
/// Scheduler Granularity as the list names it (« 1 Hour » by default).
pub fn granularity(p: &Project) -> &'static str {
    let g = setting::push::GRANULARITY.get(p);
    GRANULARITIES.iter().copied().find(|x| *x == g).unwrap_or("1 Hour")
}
/// The scheduler's period in minutes.
pub fn granularity_minutes(p: &Project) -> u32 {
    match granularity(p) { "1 minute" => 1, "5 minutes" => 5, "15 minutes" => 15, _ => 60 }
}

pub fn issues(p: &Project) -> Vec<(u8, String)> {
    if !enabled(p) { return vec![]; }
    let mut v = vec![];
    if !crate::action::online::firebase_auth(p) || setting::auth::USERS_COLLECTION.is_blank(p) {
        v.push((2, ERROR_CONFIG.into()));
    }
    // Deploy (the Firebase functions) needs the person's Firebase account: the functions are never deployed from here.
    // On the local backend, notifications are shown in the app instead (crate::run::local_backend).
    if !crate::run::local_backend::services(p) { v.push((2, ERROR_NOT_DEPLOYED.into())); }
    v
}

// ------------------------------------------------------------------------------------------------ the export

/// lib/backend/push_notifications/push_notifications_util.dart (crate::action_exports_files' template) with these
/// settings: without Automatically Prompt the app asks no permission itself (the Request Permissions action does);
/// with Allow Scheduling a notification can be given the time to send it.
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

/// Whether the action editor shows a parameter: Trigger Push Notification's Scheduled Time only while Allow
/// Scheduling is on (crate::action' editors).
pub fn param_shown(p: &Project, action: &str, key: &str) -> bool {
    !(action == "trigger_push_notification" && key == "scheduled_time") || scheduling(p)
}

/// Trigger Push Notification's call with its Scheduled Time (`scheduledTime:`, read by the util and the Cloud
/// Functions) when Allow Scheduling is on and a time is given.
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

/// functions/push_notifications.js with these settings: with Allow Scheduling, a notification whose time is later
/// waits for sendScheduledPushNotifications, which runs at the Scheduler Granularity.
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
