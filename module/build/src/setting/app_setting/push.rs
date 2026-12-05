pub use fullapp_build_core::setting::app_setting::push::*;
use fullapp_build_core::setting::app_setting::push_deploy::{self, PushDeployReport};
use crate::setting::app_setting::admin_access;
use crate::setting::control::{open_section, text_setting};
use crate::setting::integration::admin::{self, Kind};
use crate::studio::FlowApp;
use fullapp_ui::control::*;
use crate::core::project_setting as setting;
use egui::{pos2, vec2, Align2, Id, Rect, Sense, Stroke, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Paint, Role};
use std::sync::{Arc, Mutex};

const INNER_W: f32 = WIDE - 48.0;

type DeployResult = Result<(PushDeployReport, Vec<(String, String)>), String>;

#[derive(Clone, Default)]
struct PushDeployJob {
    slot: Arc<Mutex<Option<DeployResult>>>,
    running: bool,
}

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    fullapp_ui::control::page(ui, "push-notifications-scroll", |ui, _card, x| content(app, ui, x));
}

fn content(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    app_header(ui, x, &t!("build-setting-push-title"), &[], &t!("build-setting-push-subtitle"));
    space(ui, 12.5);
    let on = enabled(&app.project);
    if let Some(v) = crate::setting::app_setting::auth::top_switch(ui, x, Id::new(setting::push::ENABLED.name()), &t!("build-setting-push-enable"), on, None) {
        setting::push::ENABLED.set(app.project.scope(), v);
    }
    if !enabled(&app.project) {
        space(ui, 20.0);
        return;
    }

    let prereqs: Vec<_> = prerequisite_issues(&app.project)
        .into_iter()
        .filter(|(_, msg, _)| {
            msg != ERROR_NOT_DEPLOYED
                && msg != ERROR_SUPABASE_NOT_DEPLOYED
                && msg != ERROR_APPWRITE_NOT_DEPLOYED
        })
        .collect();
    for (i, (sev, msg, target)) in prereqs.iter().enumerate() {
        space(ui, if i == 0 { 12.0 } else { 7.0 });
        let shown_msg = prereq_message(msg);
        let link_label = prereq_link(target);
        let style = if *sev >= 2 {
            NoticeStyle {
                fill: Paint::Role(Role::DangerSurface),
                edge: Paint::Role(Role::DangerEdge),
                color: Paint::Role(Role::ErrorText),
                ..NoticeStyle::WARNING
            }
        } else {
            NoticeStyle::WARNING
        };
        let (_, clicked) = notice(ui, x, style, &shown_msg, &link_label, Id::new(("push-prereq", i, *target)));
        if clicked && !target.is_empty() && *target != "Push Notifications" {
            open_section(app, target);
        }
    }

    space(ui, 14.0);
    service_and_deploy(app, ui, x);

    space(ui, 14.0);
    options_card(app, ui, x);
    space(ui, 24.0);
}

fn service_and_deploy(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    let job_id = Id::new("push-deploy-job");
    let mut job: PushDeployJob = ui.ctx().data(|d| d.get_temp(job_id)).unwrap_or_default();
    if job.running {
        if let Some(result) = job.slot.lock().unwrap().take() {
            job.running = false;
            match result {
                Ok((report, updates)) => {
                    let p = app.project.scope();
                    for (k, v) in updates {
                        if v.is_empty() {
                            p.settings.remove(&k);
                        } else {
                            p.settings.insert(k, v);
                        }
                    }
                    crate::editor::data::backend::refresh();
                    app.toast(deploy_toast(&report));
                }
                Err(err) => show_toast_kind(ui.ctx(), &err, true),
            }
        } else {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(120));
        }
    }

    folding_card(ui, x, WIDE, Id::new("push-service-card"), &t!("build-setting-push-service-title"), "", true, 16.0, FoldingCard::WEB_DEPLOYMENT, |ui, ix| {
        space(ui, 12.0);
        let r = row(ui, 16.0);
        label(ui, ix, r.center().y, &t!("build-setting-push-backend"), false);
        space(ui, 6.0);
        let r = row(ui, 32.0);
        let active_backend = backend(&app.project);
        let current_backend = BACKENDS.iter().position(|(k, _)| *k == active_backend);
        let backend_labels: Vec<String> = BACKENDS.iter().map(|(k, _)| backend_label(k)).collect();
        let backend_opts: Vec<&str> = backend_labels.iter().map(String::as_str).collect();
        if let Some(i) = select_hint(ui, Rect::from_min_size(pos2(ix, r.top()), vec2(420.0, 32.0)), Id::new(setting::push::BACKEND.name()), current_backend, &backend_opts, &backend_label("Firebase")) {
            setting::push::BACKEND.set(app.project.scope(), BACKENDS[i].0);
        }
        let active_backend = backend(&app.project);
        space(ui, 6.0);
        let r = row(ui, 17.0);
        text(ui, pos2(ix, r.center().y), Align2::LEFT_CENTER, &backend_description(active_backend), regular(BODY), color(ui, Role::FormTextMuted));

        space(ui, 14.0);
        let sep = row(ui, 1.0);
        ui.painter().hline(ix..=(ix + INNER_W), sep.center().y, Stroke::new(1.0, color(ui, Role::FormRule)));
        space(ui, 12.0);

        let r = row(ui, 32.0);
        let cy = r.center().y;
        let is_deployed = deployed(&app.project) || (active_backend == "Firebase" && crate::run::local_backend::services(&app.project));
        if is_deployed {
            status_pill(ui, ix, cy, &t!("build-setting-push-deployed"), color(ui, Role::Success));
        } else {
            status_pill(ui, ix, cy, &t!("build-setting-push-not-deployed"), color(ui, Role::Danger));
        }

        let btn_label = if job.running { t!("build-setting-push-deploying") } else { t!("build-setting-push-deploy-system") };
        let bw = (ui.painter().layout_no_wrap(btn_label.clone(), regular(BODY), color(ui, Role::AccentText)).size().x + 22.0 + 28.0).round().max(128.0);
        let button = Rect::from_min_size(pos2(ix + INNER_W - bw, r.top()), vec2(bw, 32.0));
        if primary_button(ui, button, icon::ROCKET, &btn_label, Id::new("push-deploy"), !job.running).clicked() && !job.running {
            match active_backend {
                "Firebase FCM Only" | "OneSignal" => {
                    match push_deploy::deploy_push_backend(app.project.scope(), None, None) {
                        Ok(report) => app.toast(deploy_toast(&report)),
                        Err(err) => show_toast_kind(ui.ctx(), &err, true),
                    }
                }
                _ => {
                    let kind = match active_backend {
                        "Supabase" => Kind::Supabase,
                        "Appwrite" => Kind::Appwrite,
                        _ => Kind::Firebase,
                    };
                    let connect = admin_access::connector_in(&app.project, kind, app.path.as_deref().and_then(|p| p.parent()));
                    let firebase_sa = admin_access::load(&app.project, admin_access::Slot::FirebaseServiceAccount);
                    let mut proj = app.project.clone();
                    let before = proj.settings.clone();
                    let slot = Arc::default();
                    job.slot = Arc::clone(&slot);
                    job.running = true;
                    let ctx = ui.ctx().clone();
                    std::thread::spawn(move || {
                        let conn_res = connect();
                        let deploy_res = match conn_res {
                            Ok(conn) => push_deploy::deploy_push_backend(&mut proj, Some(&conn), firebase_sa.as_deref()),
                            Err(conn_err) => match push_deploy::deploy_push_backend(&mut proj, None, firebase_sa.as_deref()) {
                                Ok(report) => Ok(report),
                                Err(deploy_err) if deploy_err == admin::NO_ADMIN || deploy_err == admin::NO_FIREBASE_ACCESS => Err(conn_err),
                                Err(deploy_err) => Err(deploy_err),
                            },
                        };
                        let res = deploy_res.map(|report| {
                            let mut diff = Vec::new();
                            for (k, v) in &proj.settings {
                                if before.get(k) != Some(v) {
                                    diff.push((k.clone(), v.clone()));
                                }
                            }
                            for k in before.keys() {
                                if !proj.settings.contains_key(k) {
                                    diff.push((k.clone(), String::new()));
                                }
                            }
                            (report, diff)
                        });
                        *slot.lock().unwrap() = Some(res);
                        ctx.request_repaint();
                    });
                }
            }
        }
    });

    ui.ctx().data_mut(|d| d.insert_temp(job_id, job));
}

fn options_card(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    let active_backend = backend(&app.project);
    folding_card(ui, x, WIDE, Id::new("push-options-card"), &t!("build-setting-push-options-title"), "", true, 16.0, FoldingCard::WEB_DEPLOYMENT, |ui, ix| {
        space(ui, 10.0);
        let p = app.project.scope();
        let prompt = auto_prompt(p);
        let tip_prompt = [t!("build-setting-push-tip-auto-prompt-1"), String::new(), t!("build-setting-push-tip-auto-prompt-2")].join("\n");
        if let Some(v) = crate::setting::app_setting::auth::switch_line(ui, ix, Id::new(setting::push::PERMISSION_ON_LAUNCH.name()), &t!("build-setting-push-auto-prompt"), prompt, true, Some(tip_prompt.as_str()), 42.0, 340.0) {
            setting::push::PERMISSION_ON_LAUNCH.set(p, v);
        }
        if !auto_prompt(&app.project) {
            space(ui, 7.0);
            let (_, clicked) = notice(ui, ix, NoticeStyle { semibold_link: true, ..NoticeStyle::INFO }, &t!("build-setting-push-permission-banner"), &t!("build-setting-push-open-permissions"), Id::new("push-open-permissions"));
            if clicked {
                open_section(app, "Permissions");
            }
            space(ui, 8.0);
        } else {
            space(ui, 4.0);
        }

        let p = app.project.scope();
        let scheduled = setting::push::SCHEDULING.on(p);
        if let Some(v) = crate::setting::app_setting::auth::switch_line(ui, ix, Id::new(setting::push::SCHEDULING.name()), &t!("build-setting-push-allow-scheduling"), scheduled, true, Some(t!("build-setting-push-tip-scheduling").as_str()), 42.0, 340.0) {
            setting::push::SCHEDULING.set(p, v);
        }
        if setting::push::SCHEDULING.on(p) {
            space(ui, 10.0);
            let r = row(ui, 16.0);
            label(ui, ix, r.center().y, &t!("build-setting-push-granularity"), false);
            space(ui, 5.5);
            let r = row(ui, 32.0);
            let current = GRANULARITIES.iter().position(|g| *g == granularity(p));
            let shown: Vec<String> = GRANULARITIES.iter().map(|g| granularity_label(g)).collect();
            let shown: Vec<&str> = shown.iter().map(String::as_str).collect();
            if let Some(i) = select_hint(ui, Rect::from_min_size(pos2(ix, r.top()), vec2(360.0, 32.0)), Id::new(setting::push::GRANULARITY.name()), current, &shown, &granularity_label("1 Hour")) {
                setting::push::GRANULARITY.set(p, GRANULARITIES[i]);
            }
        }

        space(ui, 12.0);
        let sep = row(ui, 1.0);
        ui.painter().hline(ix..=(ix + INNER_W), sep.center().y, Stroke::new(1.0, color(ui, Role::FormRule)));
        space(ui, 8.0);

        let adv_id = Id::new("push-advanced-open");
        let mut adv_open = ui.ctx().data(|d| d.get_temp::<bool>(adv_id).unwrap_or(false));
        let r = row(ui, 22.0);
        let title_r = text(ui, pos2(ix, r.center().y), Align2::LEFT_CENTER, &t!("build-setting-push-advanced"), semibold(BODY), color(ui, Role::FormTextMuted));
        let chev_r = text(ui, pos2(title_r.right() + 11.0, r.center().y + 0.5), Align2::CENTER_CENTER,
            &(if adv_open { icon::CHEVRON_DOWN } else { icon::CHEVRON_RIGHT }).to_string(), lucide(12.5), color(ui, Role::FormTextMuted));
        let resp = ui.interact(title_r.union(chev_r).expand(3.0), Id::new("push-advanced-toggle"), Sense::click());
        if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        if resp.clicked() {
            adv_open = !adv_open;
            ui.ctx().data_mut(|d| d.insert_temp(adv_id, adv_open));
        }

        if adv_open {
            let p = app.project.scope();
            if matches!(active_backend, "Supabase" | "Appwrite") {
                space(ui, 8.0);
                let use_fcm = setting::push::USE_FCM_TRANSPORT.on(p);
                if let Some(v) = crate::setting::app_setting::auth::switch_line(
                    ui,
                    ix,
                    Id::new(setting::push::USE_FCM_TRANSPORT.name()),
                    &t!("build-setting-push-use-fcm"),
                    use_fcm,
                    true,
                    Some(t!("build-setting-push-tip-use-fcm").as_str()),
                    42.0,
                    340.0,
                ) {
                    setting::push::USE_FCM_TRANSPORT.set(p, v);
                }
            }
            space(ui, 10.0);
            let col_w = (INNER_W - 16.0) / 2.0;
            let r = row(ui, 16.0);
            label(ui, ix, r.center().y, &t!("build-setting-push-default-topic"), false);
            label(ui, ix + col_w + 16.0, r.center().y, &t!("build-setting-push-android-channel"), false);
            space(ui, 5.5);
            let r = row(ui, 32.0);
            text_setting(ui, p, Rect::from_min_size(pos2(ix, r.top()), vec2(col_w, 32.0)), &setting::push::DEFAULT_TOPIC, &t!("build-setting-push-default-topic-hint"));
            text_setting(ui, p, Rect::from_min_size(pos2(ix + col_w + 16.0, r.top()), vec2(col_w, 32.0)), &setting::push::ANDROID_CHANNEL, &t!("build-setting-push-android-channel-hint"));
        }
    });
}

fn backend_label(name: &str) -> String {
    match name {
        "Firebase" => t!("build-setting-push-backend-firebase"),
        "Firebase FCM Only" => t!("build-setting-push-backend-fcm-only"),
        "Supabase" => t!("build-setting-push-backend-supabase"),
        "Appwrite" => t!("build-setting-push-backend-appwrite"),
        "OneSignal" => t!("build-setting-push-backend-onesignal"),
        other => other.to_string(),
    }
}

fn backend_description(name: &str) -> String {
    match name {
        "Firebase" => t!("build-setting-push-backend-desc-firebase"),
        "Firebase FCM Only" => t!("build-setting-push-backend-desc-fcm-only"),
        "Supabase" => t!("build-setting-push-backend-desc-supabase"),
        "Appwrite" => t!("build-setting-push-backend-desc-appwrite"),
        "OneSignal" => t!("build-setting-push-backend-desc-onesignal"),
        _ => String::new(),
    }
}

fn prereq_message(msg: &str) -> String {
    if msg == ERROR_CONFIG {
        t!("build-setting-push-issue-firebase-auth")
    } else if msg == ERROR_NOT_DEPLOYED {
        t!("build-setting-push-issue-firebase-not-deployed")
    } else if msg == ERROR_FCM_ONLY_FIREBASE {
        t!("build-setting-push-issue-fcm-only")
    } else if msg == ERROR_SUPABASE_BACKEND {
        t!("build-setting-push-issue-supabase-backend")
    } else if msg == ERROR_SUPABASE_NOT_DEPLOYED {
        t!("build-setting-push-issue-supabase-not-deployed")
    } else if msg == ERROR_APPWRITE_BACKEND {
        t!("build-setting-push-issue-appwrite-backend")
    } else if msg == ERROR_APPWRITE_NOT_DEPLOYED {
        t!("build-setting-push-issue-appwrite-not-deployed")
    } else if msg == ERROR_ONESIGNAL_BACKEND {
        t!("build-setting-push-issue-onesignal")
    } else if msg == WARNING_IOS_APP_STORE_APNS {
        t!("build-setting-push-issue-ios-apns")
    } else {
        msg.to_string()
    }
}

fn prereq_link(target: &str) -> String {
    match target {
        "Mobile Deployment" => t!("build-setting-push-open-mobile-deployment"),
        "Authentication" => t!("build-setting-push-open-auth"),
        "Firebase" | "Supabase" | "Appwrite" => t!("build-setting-push-open-backend"),
        "OneSignal" => t!("build-setting-push-open-onesignal"),
        _ => String::new(),
    }
}

fn deploy_toast(report: &PushDeployReport) -> String {
    let steps = report.steps.len().to_string();
    let name = backend_label(&report.backend);
    if let Some(warning) = report.warnings.first() {
        t!("build-setting-push-deploy-ok-warn", backend = name.as_str(), steps = steps.as_str(), warning = warning.as_str())
    } else {
        t!("build-setting-push-deploy-ok", backend = name.as_str(), steps = steps.as_str())
    }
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
        setting::push::BACKEND.set(&mut p, "Supabase");
        setting::push::USE_FCM_TRANSPORT.set(&mut p, false);
        setting::push::DEFAULT_TOPIC.set(&mut p, "news");
        setting::push::ANDROID_CHANNEL.set(&mut p, "alerts");
        setting::push::SCHEDULING.set(&mut p, true);
        setting::push::GRANULARITY.set(&mut p, "15 minutes");
        setting::push::PERMISSION_ON_LAUNCH.set(&mut p, false);
        let back = project_from_json(&project_to_json(&p)).unwrap();
        for k in [setting::push::ENABLED.name(), setting::push::BACKEND.name(), setting::push::USE_FCM_TRANSPORT.name(), setting::push::DEFAULT_TOPIC.name(), setting::push::ANDROID_CHANNEL.name(), setting::push::SCHEDULING.name(), setting::push::GRANULARITY.name(), setting::push::PERMISSION_ON_LAUNCH.name()] {
            assert_eq!(back.settings.get(k), p.settings.get(k), "{k}");
        }
        assert_eq!(backend(&back), "Supabase");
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
        setting::push::BACKEND.set(&mut p, "Firebase FCM Only");
        assert!(issues(&p).iter().any(|(s, m)| *s == 2 && m == ERROR_FCM_ONLY_FIREBASE));
        setting::push::BACKEND.set(&mut p, "Supabase");
        assert!(issues(&p).iter().any(|(s, m)| *s == 2 && m == ERROR_SUPABASE_BACKEND));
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
        click(&ctx, &mut app, size, "Allow scheduled notifications");
        click(&ctx, &mut app, size, "1 Hour");
        click(&ctx, &mut app, size, "5 minutes");
        click(&ctx, &mut app, size, "Ask permission automatically on launch");
        assert_eq!(setting::push::SCHEDULING.or(&app.project, ""), "true");
        assert_eq!(setting::push::GRANULARITY.or(&app.project, ""), "5 minutes");
        assert_eq!(setting::push::PERMISSION_ON_LAUNCH.or(&app.project, ""), "false");
        assert!(!app.project.settings.keys().any(|k| k.contains("deployed") || k.starts_with(setting::perm::PREFIX)));
        click(&ctx, &mut app, size, "Open Permissions");
        assert_eq!(app.schema.settings_sel, section("Permissions"));
    }
}
