pub use fullapp_build_core::setting::app_setting::push::*;
use crate::studio::FlowApp;
use fullapp_ui::control::*;
use crate::setting::control::open_section;
use crate::core::project_setting as setting;
use egui::{pos2, vec2, Align2, Id, Rect, Sense, Stroke, StrokeKind, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    fullapp_ui::control::page(ui, "push-notifications-scroll", |ui, card, x| content(app, ui, card, x));
}

fn content(app: &mut FlowApp, ui: &mut Ui, card: Rect, x: f32) {
    let (tutorial_label, docs_label) = (t!("build-setting-push-tutorial"), t!("build-setting-push-docs"));
    app_header(ui, x, &t!("build-setting-push-title"), &[(icon::PLAY, &tutorial_label, TUTORIAL), (icon::BOOK_OPEN, &docs_label, DOCS)],
        &t!("build-setting-push-subtitle"));
    space(ui, 12.5);
    let p = app.project.scope();
    let on = enabled(p);
    if let Some(v) = crate::setting::app_setting::auth::top_switch(ui, x, Id::new(setting::push::ENABLED.name()), &t!("build-setting-push-enable"), on, None) { setting::push::ENABLED.set(p, v); }
    if !on { space(ui, 20.0); return; }
    space(ui, 1.0);
    let scheduled = setting::push::SCHEDULING.on(p);
    if let Some(v) = crate::setting::app_setting::auth::switch_line(ui, x, Id::new(setting::push::SCHEDULING.name()), &t!("build-setting-push-allow-scheduling"), scheduled, true, Some(t!("build-setting-push-tip-scheduling").as_str()), 42.0, 340.0) { setting::push::SCHEDULING.set(p, v); }
    if scheduled {
        space(ui, 11.5);
        let r = row(ui, 16.0);
        label(ui, x, r.center().y, &t!("build-setting-push-granularity"), false);
        space(ui, 5.5);
        let r = row(ui, 32.0);
        let current = GRANULARITIES.iter().position(|g| *g == granularity(p));
        let shown: Vec<String> = GRANULARITIES.iter().map(|g| granularity_label(g)).collect();
        let shown: Vec<&str> = shown.iter().map(String::as_str).collect();
        if let Some(i) = select_hint(ui, Rect::from_min_size(pos2(x, r.top()), vec2(360.0, 32.0)), Id::new(setting::push::GRANULARITY.name()), current, &shown, &granularity_label("1 Hour")) {
            setting::push::GRANULARITY.set(p, GRANULARITIES[i]);
        }
        space(ui, 6.5);
    } else {
        space(ui, 1.0);
    }
    let prompt = auto_prompt(p);
    let tip_prompt = [t!("build-setting-push-tip-auto-prompt-1"), String::new(), t!("build-setting-push-tip-auto-prompt-2")].join("\n");
    if let Some(v) = crate::setting::app_setting::auth::switch_line(ui, x, Id::new(setting::push::PERMISSION_ON_LAUNCH.name()), &t!("build-setting-push-auto-prompt"), prompt, true, Some(tip_prompt.as_str()), 42.0, 340.0) {
        setting::push::PERMISSION_ON_LAUNCH.set(p, v);
    }
    if !prompt {
        space(ui, 7.0);
        let (_, clicked) = notice(ui, x, NoticeStyle { semibold_link: true, ..NoticeStyle::INFO }, &t!("build-setting-push-permission-banner"), &t!("build-setting-push-open-permissions"), Id::new("push-open-permissions"));
        if clicked { open_section(app, "Permissions"); }
        space(ui, 12.0);
    } else {
        space(ui, 6.0);
    }
    rule(ui, card);
    deployment(app, ui, x);
}

fn granularity_label(g: &str) -> String {
    match g {
        "1 minute" => t!("build-setting-push-granularity-1-minute"),
        "5 minutes" => t!("build-setting-push-granularity-5-minutes"),
        "15 minutes" => t!("build-setting-push-granularity-15-minutes"),
        "1 Hour" => t!("build-setting-push-granularity-1-hour"),
        other => other.to_string(),
    }
}

fn deployment(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    let fold_id = Id::new("push-deployment-open");
    let mut open = ui.ctx().data(|d| d.get_temp::<bool>(fold_id).unwrap_or(true));
    space(ui, 12.0);
    let r = row(ui, 20.0);
    let t = text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, &t!("build-setting-push-deployment-status"), bold(SECTION), color(ui, Role::FormText));
    let c = text(ui, pos2(t.right() + 13.0, r.center().y + 0.5), Align2::CENTER_CENTER,
        &(if open { icon::CHEVRON_DOWN } else { icon::CHEVRON_RIGHT }).to_string(), lucide(13.0), color(ui, Role::FormTextMuted));
    let resp = ui.interact(t.union(c).expand(3.0), Id::new("push-deployment-fold"), Sense::click());
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if resp.clicked() { open = !open; ui.ctx().data_mut(|d| d.insert_temp(fold_id, open)); }
    if !open { space(ui, 20.0); return; }
    space(ui, 9.0);
    let r = row(ui, 32.0);
    let cy = r.center().y;
    let danger = color(ui, Role::Danger);
    let galley = ui.painter().layout_no_wrap(t!("build-setting-push-not-deployed"), regular(NOTE), danger);
    let pill = Rect::from_min_size(pos2(x, cy - 11.0), vec2(galley.size().x + 32.0, 22.0));
    let p = ui.painter();
    p.rect(pill, 11, color(ui, Role::DangerFill), Stroke::new(1.0, color(ui, Role::BuildSettingPushPillEdge)), StrokeKind::Inside);
    p.circle_filled(pos2(pill.left() + 12.0, cy), 2.5, danger);
    p.galley(pos2(pill.left() + 21.0, cy - galley.size().y / 2.0), galley, danger);
    let button = Rect::from_min_size(pos2(x + WIDE - 96.0, r.top()), vec2(96.0, 32.0));
    if primary_button(ui, button, icon::ROCKET, &t!("build-setting-push-deploy"), Id::new("push-deploy"), true).clicked() {
        app.toast(t!("build-setting-push-deploy-message"));
    }
    space(ui, 20.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::model::*;

    fn sample() -> Project {
        let mut p = project_from_template("Blank", "t");
        setting::auth::ENABLED.set(&mut p, true);
        setting::auth::TYPE.set(&mut p, "Firebase Auth");
        crate::setting::project_setup::firebase::export::connect_for_tests(&mut p, "demo");
        setting::push::ENABLED.set(&mut p, true);
        let mut c = crate::action::new_call(crate::action::def("trigger_push_notification").unwrap());
        c.params.insert("title".into(), "Hello".into());
        c.params.insert("message".into(), "World".into());
        p.pages[0].on_load.push(Action::Do(c));
        p
    }
    fn file(p: &Project, path: &str) -> String {
        crate::action::export::export_files(p).into_iter().find(|f| f.path == path).map(|f| f.text).unwrap_or_else(|| panic!("no {path}"))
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
        assert!(param_shown(&p, "trigger_push_notification", "scheduled_time") && param_shown(&p, "trigger_push_notification", "title"));
        if let Action::Do(c) = &mut p.pages[0].on_load[0] { c.params.insert("scheduled_time".into(), "2026-12-01T09:30:00".into()); }
        let Action::Do(c) = &p.pages[0].on_load[0] else { panic!() };
        let line = crate::action::export::dart_lines(c, &crate::export::codegen::Gen::new(&p), "out").unwrap().join("\n");
        assert!(line.contains("scheduledTime: ") && line.ends_with(",);"), "{line}");
        let page = crate::export::codegen::all_files(&p).into_iter().find(|f| f.text.contains("triggerPushNotification(")).expect("the page calling it").text;
        assert!(page.contains("scheduledTime: "), "{page}");
        let mut off = p.clone();
        setting::push::SCHEDULING.set(&mut off, false);
        assert!(!param_shown(&off, "trigger_push_notification", "scheduled_time"));
        let Action::Do(c) = &off.pages[0].on_load[0] else { panic!() };
        assert!(!crate::action::export::dart_lines(c, &crate::export::codegen::Gen::new(&off), "out").unwrap().join("\n").contains("scheduledTime"));
        setting::push::SCHEDULING.set(&mut p, false);
        assert!(!file(&p, "functions/push_notifications.js").contains("sendScheduledPushNotifications"));
    }

    #[test]
    fn authentication_and_push_controls_persist_without_destroying_hidden_settings() {
        use crate::gate::audit::ui_test::click;
        let ctx = egui::Context::default();
        let mut app = crate::studio::FlowApp::for_test_sample(&ctx);
        app.project.open(Project::blank("Settings"));
        app.editing = crate::studio::Editing::Page(app.project.pages[0].id);
        app.left = crate::studio::LeftTab::Settings;
        let section = |name: &str| crate::setting::SECTIONS.iter().position(|s| s.name == name).unwrap();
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
