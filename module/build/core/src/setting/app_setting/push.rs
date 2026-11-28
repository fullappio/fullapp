use crate::core::model::Project;
use crate::core::project_setting as setting;

pub const DOCS: &str = "https://docs.flutterflow.io/concepts/notifications/push-notifications/";
pub const TUTORIAL: &str = "https://www.youtube.com/watch?v=MNWa3mTzw7o";
pub const GRANULARITIES: [&str; 4] = ["1 minute", "5 minutes", "15 minutes", "1 Hour"];

pub const TIP_SCHEDULING: &str = "Allow you or your users to schedule push notifications to be sent at a later date.";
pub const TIP_AUTO_PROMPT: &str = "If true, your app will automatically prompt the user for permission to receive push notifications when your app detects that this is necessary. If false, you will need to manually request permission using the Request Permissions action at the appropriate time in your app.\n\nOn web, prefer the manual flow: browsers require a user gesture to show the permission prompt. Safari rejects a gesture-less request outright and Chrome deprioritizes it, so an automatic prompt right after login is unreliable.";
pub const PERMISSION_BANNER: &str = "Turn on the Notifications permission in the Permissions tab and give it a permission message.";

pub const ERROR_CONFIG: &str = "Push Notifications Config — In order to use push notifications, the project must use Firebase Auth and have a Users Collection configured.";
pub const ERROR_NOT_DEPLOYED: &str = "Push Notifications Config — Firebase functions not deployed for push notifications.";
pub const DEPLOY_MESSAGE: &str = "Deploying the push notification functions needs your Firebase account: export the code, then run « firebase deploy --only functions ».";

pub fn enabled(p: &Project) -> bool { setting::push::ENABLED.on(p) }
pub fn scheduling(p: &Project) -> bool { enabled(p) && setting::push::SCHEDULING.on(p) }
pub fn auto_prompt(p: &Project) -> bool { setting::push::PERMISSION_ON_LAUNCH.on(p) }
pub fn granularity(p: &Project) -> &'static str {
    let g = setting::push::GRANULARITY.get(p);
    GRANULARITIES.iter().copied().find(|x| *x == g).unwrap_or("1 Hour")
}
pub fn granularity_minutes(p: &Project) -> u32 {
    match granularity(p) { "1 minute" => 1, "5 minutes" => 5, "15 minutes" => 15, _ => 60 }
}

pub fn issues(p: &Project) -> Vec<(u8, String)> {
    if !enabled(p) { return vec![]; }
    let mut v = vec![];
    if !crate::action::online::firebase_auth(p) || setting::auth::USERS_COLLECTION.is_blank(p) {
        v.push((2, ERROR_CONFIG.into()));
    }
    if !crate::run::local_backend::services(p) { v.push((2, ERROR_NOT_DEPLOYED.into())); }
    v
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
