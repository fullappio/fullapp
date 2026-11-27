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
use crate::app::FlowApp;
use crate::setup_kit::app::*;
use crate::model::Project;
use crate::project_setting as setting;
use egui::{pos2, vec2, Align2, Color32, Id, Rect, Sense, Stroke, StrokeKind, Ui};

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
    if !crate::online_actions::firebase_auth(p) || setting::auth::USERS_COLLECTION.is_blank(p) {
        v.push((2, ERROR_CONFIG.into()));
    }
    // Deploy (the Firebase functions) needs the person's Firebase account: the functions are never deployed from here.
    // On the local backend, notifications are shown in the app instead (crate::local_backend).
    if !crate::local_backend::services(p) { v.push((2, ERROR_NOT_DEPLOYED.into())); }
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
/// Scheduling is on (crate::actions' editors).
pub fn param_shown(p: &Project, action: &str, key: &str) -> bool {
    !(action == "trigger_push_notification" && key == "scheduled_time") || scheduling(p)
}

/// Trigger Push Notification's call with its Scheduled Time (`scheduledTime:`, read by the util and the Cloud
/// Functions) when Allow Scheduling is on and a time is given.
pub fn with_schedule(p: &Project, c: &crate::model::ActionCall, line: String) -> String {
    let value = c.get("scheduled_time");
    if !scheduling(p) || value.trim().is_empty() { return line; }
    let ty = crate::custom::Parameter { name: "scheduled_time".into(), ty: "DateTime".into(), is_list: false, nullable: true };
    let time = crate::custom::value_dart(value, &ty, p);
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

// ------------------------------------------------------------------------------------------------ the page

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    crate::setup_kit::app::page(ui, "push-notifications-scroll", |ui, card, x| content(app, ui, card, x));
}

fn content(app: &mut FlowApp, ui: &mut Ui, card: Rect, x: f32) {
    header(ui, x, "Push Notifications", &[(icon::PLAY, "Tutorial", TUTORIAL), (icon::BOOK_OPEN, "Docs", DOCS)],
        "Allow users to receive push notifications inside of your app. Setup only takes a few steps.");
    space(ui, 12.5);
    let p = app.project.scope();
    let on = enabled(p);
    if let Some(v) = crate::auth_page::top_switch(ui, x, Id::new(setting::push::ENABLED.name()), "Enable Push Notifications", on, None) { setting::push::ENABLED.set(p, v); }
    if !on { space(ui, 20.0); return; }
    space(ui, 1.0);
    let scheduled = setting::push::SCHEDULING.on(p);
    if let Some(v) = crate::auth_page::switch_line(ui, x, Id::new(setting::push::SCHEDULING.name()), "Allow Scheduling", scheduled, true, Some(TIP_SCHEDULING), 42.0, 340.0) { setting::push::SCHEDULING.set(p, v); }
    if scheduled {
        space(ui, 11.5);
        let r = row(ui, 16.0);
        label(ui, x, r.center().y, "Scheduler Granularity", false);
        space(ui, 5.5);
        let r = row(ui, 32.0);
        let current = GRANULARITIES.iter().position(|g| *g == granularity(p));
        if let Some(i) = select(ui, Rect::from_min_size(pos2(x, r.top()), vec2(360.0, 32.0)), Id::new(setting::push::GRANULARITY.name()), current, &GRANULARITIES, "1 Hour") {
            setting::push::GRANULARITY.set(p, GRANULARITIES[i]);
        }
        space(ui, 6.5);
    } else {
        space(ui, 1.0);
    }
    let prompt = auto_prompt(p);
    if let Some(v) = crate::auth_page::switch_line(ui, x, Id::new(setting::push::PERMISSION_ON_LAUNCH.name()), "Automatically Prompt Users for Permission", prompt, true, Some(TIP_AUTO_PROMPT), 42.0, 340.0) {
        setting::push::PERMISSION_ON_LAUNCH.set(p, v);
    }
    if !prompt {
        space(ui, 7.0);
        let (_, clicked) = banner(ui, x, Banner::Info, PERMISSION_BANNER, "Open Permissions", Id::new("push-open-permissions"));
        if clicked { open_section(app, "Permissions"); }
        space(ui, 12.0);
    } else {
        space(ui, 6.0);
    }
    rule(ui, card);
    deployment(app, ui, x);
}

/// The kit's banner (crate::setup_kit::app::banner) with the link semibold, as « Open Permissions » is drawn.
/// A banner at `x` (its height 40, its width its text's): ⚠ (or ⓘ) then `message`, then a bold `link` in the
/// banner's colour (none: ""). Its rect and whether the link was clicked.
fn banner(ui: &mut Ui, x: f32, kind: Banner, message: &str, link: &str, id: Id) -> (Rect, bool) {
    let r = row(ui, 40.0);
    let (fill, edge, color, glyph) = match kind {
        Banner::Warning => (WARN_FILL, WARN_EDGE, WARN, icon::TRIANGLE_ALERT),
        Banner::Info => (Color32::from_rgb(0x1B, 0x1B, 0x2A), Color32::from_rgb(0x2F, 0x2C, 0x5C), Color32::from_rgb(0xAE, 0xA5, 0xFB), icon::INFO),
    };
    let msg = ui.painter().layout_no_wrap(message.to_string(), body(BODY), TEXT);
    let lk = (!link.is_empty()).then(|| ui.painter().layout_no_wrap(link.to_string(), semibold(BODY), color));
    let w = 38.0 + msg.size().x + lk.as_ref().map(|g| g.size().x + 12.0).unwrap_or(0.0) + 12.0;
    let rect = Rect::from_min_size(pos2(x, r.top()), vec2(w, 40.0));
    let p = ui.painter();
    p.rect(rect, 6, fill, Stroke::new(1.0, edge), StrokeKind::Inside);
    p.text(pos2(x + 20.0, rect.center().y), Align2::CENTER_CENTER, glyph.to_string(), lucide(15.0), color);
    let my = rect.center().y - msg.size().y / 2.0;
    let mx = x + 38.0 + msg.size().x;
    p.galley(pos2(x + 38.0, my), msg, TEXT);
    let mut clicked = false;
    if let Some(g) = lk {
        let lr = Rect::from_min_size(pos2(mx + 12.0, rect.center().y - g.size().y / 2.0), g.size());
        p.galley(lr.min, g, color);
        let resp = ui.interact(lr.expand(3.0), id, Sense::click());
        if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        clicked = resp.clicked();
    }
    (rect, clicked)
}

/// « Deployment Status ⌄ » (it folds) and, open, the red « • Not deployed » pill and Deploy at the right.
fn deployment(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    let fold_id = Id::new("push-deployment-open");
    let mut open = ui.ctx().data(|d| d.get_temp::<bool>(fold_id).unwrap_or(true));
    space(ui, 12.0);
    let r = row(ui, 20.0);
    let t = text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, "Deployment Status", bold(SECTION), TEXT);
    let c = text(ui, pos2(t.right() + 13.0, r.center().y + 0.5), Align2::CENTER_CENTER,
        &(if open { icon::CHEVRON_DOWN } else { icon::CHEVRON_RIGHT }).to_string(), lucide(13.0), MUTED);
    let resp = ui.interact(t.union(c).expand(3.0), Id::new("push-deployment-fold"), Sense::click());
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if resp.clicked() { open = !open; ui.ctx().data_mut(|d| d.insert_temp(fold_id, open)); }
    if !open { space(ui, 20.0); return; }
    space(ui, 9.0);
    let r = row(ui, 32.0);
    let cy = r.center().y;
    // The pill: 22 high, its text 12 in the danger colour after a dot.
    let galley = ui.painter().layout_no_wrap("Not deployed".into(), body(NOTE), DANGER);
    let pill = Rect::from_min_size(pos2(x, cy - 11.0), vec2(galley.size().x + 32.0, 22.0));
    let p = ui.painter();
    p.rect(pill, 11, DANGER_FILL, Stroke::new(1.0, Color32::from_rgb(0x4A, 0x2A, 0x29)), StrokeKind::Inside);
    p.circle_filled(pos2(pill.left() + 12.0, cy), 2.5, DANGER);
    p.galley(pos2(pill.left() + 21.0, cy - galley.size().y / 2.0), galley, DANGER);
    let button = Rect::from_min_size(pos2(x + WIDE - 96.0, r.top()), vec2(96.0, 32.0));
    if primary(ui, button, icon::ROCKET, "Deploy", Id::new("push-deploy"), true).clicked() {
        app.toast(DEPLOY_MESSAGE);
    }
    space(ui, 20.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::*;


    /// Firebase Auth with push on and the Trigger Push Notification action on the home page.
    fn sample() -> Project {
        let mut p = project_from_template("Blank", "t");
        setting::auth::ENABLED.set(&mut p, true);
        setting::auth::TYPE.set(&mut p, "Firebase Auth");
        setting::firebase::PROJECT_ID.set(&mut p, "demo");
        setting::push::ENABLED.set(&mut p, true);
        let mut c = crate::actions::new_call(crate::actions::def("trigger_push_notification").unwrap());
        c.params.insert("title".into(), "Hello".into());
        c.params.insert("message".into(), "World".into());
        p.pages[0].on_load.push(Action::Do(c));
        p
    }
    fn file(p: &Project, path: &str) -> String {
        crate::action_exports::export_files(p).into_iter().find(|f| f.path == path).map(|f| f.text).unwrap_or_else(|| panic!("no {path}"))
    }

    #[test]
    fn every_push_setting_survives_saving() {
        let mut p = sample();
        setting::push::SCHEDULING.set(&mut p, true);
        setting::push::GRANULARITY.set(&mut p, "15 minutes");
        setting::push::PERMISSION_ON_LAUNCH.set(&mut p, false);
        let back = project_from_json(&project_to_json(&p)).unwrap();
        for k in [setting::push::ENABLED.name(), setting::push::SCHEDULING.name(), setting::push::GRANULARITY.name(), setting::push::PERMISSION_ON_LAUNCH.name()] {
            assert_eq!(back.settings.get(k), p.settings.get(k), "{k}");
        }
        assert_eq!((granularity(&back), granularity_minutes(&back)), ("15 minutes", 15));
        setting::push::GRANULARITY.set(&mut p, "nonsense");
        assert_eq!((granularity(&p), granularity_minutes(&p)), ("1 Hour", 60));
    }

    #[test]
    fn the_problems_of_push() {
        let mut p = project_from_template("Blank", "t");
        assert!(issues(&p).is_empty());
        setting::push::ENABLED.set(&mut p, true);
        assert_eq!(issues(&p), vec![(2, ERROR_CONFIG.to_string()), (2, ERROR_NOT_DEPLOYED.to_string())]);
        setting::auth::ENABLED.set(&mut p, true);
        setting::auth::TYPE.set(&mut p, "Firebase Auth");
        assert_eq!(issues(&p), vec![(2, ERROR_NOT_DEPLOYED.to_string())]);
        setting::auth::USERS_COLLECTION.set(&mut p, " ");
        assert_eq!(issues(&p).len(), 2);
        // Automatically Prompt off changes no permission (the original's hidden change is not reproduced).
        setting::push::PERMISSION_ON_LAUNCH.set(&mut p, false);
        assert!(!p.settings.keys().any(|k| k.starts_with(setting::perm::PREFIX)));
    }

    #[test]
    fn automatically_prompt_decides_who_asks_the_permission() {
        let mut p = sample();
        assert!(file(&p, "lib/backend/push_notifications/push_notifications_util.dart").contains("await FirebaseMessaging.instance.requestPermission();"));
        setting::push::PERMISSION_ON_LAUNCH.set(&mut p, false);
        let util = file(&p, "lib/backend/push_notifications/push_notifications_util.dart");
        assert!(!util.contains("requestPermission") && util.contains("FirebaseMessaging.instance.getToken()"), "{util}");
    }

    #[test]
    fn scheduling_sends_at_the_granularity() {
        let mut p = sample();
        let js = file(&p, "functions/push_notifications.js");
        assert!(!js.contains("sendScheduledPushNotifications") && !file(&p, "lib/backend/push_notifications/push_notifications_util.dart").contains("scheduledTime"));
        setting::push::SCHEDULING.set(&mut p, true);
        let js = file(&p, "functions/push_notifications.js");
        assert!(js.contains(".schedule(\"every 60 minutes\")") && js.contains("if (scheduledLater(snapshot.data())) return;") && js.contains("async function sendPushNotification(snapshot) {"), "{js}");
        assert_eq!(js.matches('{').count(), js.matches('}').count(), "{js}");
        setting::push::GRANULARITY.set(&mut p, "1 minute");
        assert!(file(&p, "functions/push_notifications.js").contains(".schedule(\"every 1 minutes\")"));
        let util = file(&p, "lib/backend/push_notifications/push_notifications_util.dart");
        assert!(util.contains("  DateTime? scheduledTime,\n") && util.contains("if (scheduledTime != null) 'scheduled_time': Timestamp.fromDate(scheduledTime),"), "{util}");
        // The action's Scheduled Time (shown only while scheduling is allowed) reaches the call.
        assert!(param_shown(&p, "trigger_push_notification", "scheduled_time") && param_shown(&p, "trigger_push_notification", "title"));
        if let Action::Do(c) = &mut p.pages[0].on_load[0] { c.params.insert("scheduled_time".into(), "2026-12-01T09:30:00".into()); }
        let Action::Do(c) = &p.pages[0].on_load[0] else { panic!() };
        let line = crate::action_exports::dart_lines(c, &crate::codegen::Gen::new(&p), "out").unwrap().join("\n");
        assert!(line.contains("scheduledTime: ") && line.ends_with(",);"), "{line}");
        let page = crate::codegen::all_files(&p).into_iter().find(|f| f.text.contains("triggerPushNotification(")).expect("the page calling it").text;
        assert!(page.contains("scheduledTime: "), "{page}");
        // Off, the granularity kept has no effect, the parameter is hidden and not sent.
        let mut off = p.clone();
        setting::push::SCHEDULING.set(&mut off, false);
        assert!(!param_shown(&off, "trigger_push_notification", "scheduled_time"));
        let Action::Do(c) = &off.pages[0].on_load[0] else { panic!() };
        assert!(!crate::action_exports::dart_lines(c, &crate::codegen::Gen::new(&off), "out").unwrap().join("\n").contains("scheduledTime"));
        setting::push::SCHEDULING.set(&mut p, false);
        assert!(!file(&p, "functions/push_notifications.js").contains("sendScheduledPushNotifications"));
    }

    /// The pages' controls change the project's settings and keep what they hide (formerly in deployment_pages).
    #[test]
    fn authentication_and_push_controls_persist_without_destroying_hidden_settings() {
        use crate::audit::ui_test::click;
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        app.project.open(Project::blank("Settings"));
        app.editing = crate::app::Editing::Page(app.project.pages[0].id);
        app.left = crate::app::LeftTab::Settings;
        let section = |name: &str| crate::settings::SECTIONS.iter().position(|s| s.name == name).unwrap();
        app.schema.settings_sel = section("Authentication");
        setting::auth::GOOGLE.set(app.project.setup(), true);
        let size = [1600.0, 1000.0];
        click(&ctx, &mut app, size, "Enable Authentication");
        assert_eq!((setting::auth::ENABLED.or(&app.project, ""), setting::auth::TYPE.or(&app.project, "")), ("true".into(), "Unset".into()));
        click(&ctx, &mut app, size, "Unset");
        click(&ctx, &mut app, size, "Custom");
        assert_eq!(setting::auth::TYPE.or(&app.project, ""), "Custom");
        click(&ctx, &mut app, size, "Persist Auth Sessions");
        assert_eq!(setting::auth::PERSIST.or(&app.project, ""), "false");
        click(&ctx, &mut app, size, "Store Auth Session Securely");
        assert!(setting::auth::SECURE_STORAGE.raw(&app.project).is_none(), "inert while sessions are not persisted");
        click(&ctx, &mut app, size, "Persist Auth Sessions");
        click(&ctx, &mut app, size, "Store Auth Session Securely");
        assert_eq!(setting::auth::SECURE_STORAGE.or(&app.project, ""), "false");
        click(&ctx, &mut app, size, "Associate User Data Type");
        assert_eq!(setting::auth::ASSOCIATE_DATA.or(&app.project, ""), "true");
        click(&ctx, &mut app, size, "Enable Authentication");
        assert_eq!(setting::auth::GOOGLE.or(&app.project, ""), "true");
        assert_eq!(setting::auth::TYPE.or(&app.project, ""), "Custom");
        app.schema.settings_sel = section("Push Notifications");
        click(&ctx, &mut app, size, "Enable Push Notifications");
        click(&ctx, &mut app, size, "Allow Scheduling");
        click(&ctx, &mut app, size, "1 Hour");
        click(&ctx, &mut app, size, "5 minutes");
        click(&ctx, &mut app, size, "Automatically Prompt Users for Permission");
        assert_eq!(setting::push::SCHEDULING.or(&app.project, ""), "true");
        assert_eq!(setting::push::GRANULARITY.or(&app.project, ""), "5 minutes");
        assert_eq!(setting::push::PERMISSION_ON_LAUNCH.or(&app.project, ""), "false");
        assert!(!app.project.settings.keys().any(|k| k.contains("deployed") || k.starts_with(setting::perm::PREFIX)));
        click(&ctx, &mut app, size, "Open Permissions");
        assert_eq!(app.schema.settings_sel, section("Permissions"));
    }
}
