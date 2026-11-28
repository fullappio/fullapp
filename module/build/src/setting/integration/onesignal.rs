pub use fullapp_build_core::setting::integration::onesignal::*;
use crate::studio::FlowApp;
use crate::core::project_setting::onesignal;
use fullapp_ui::control::{self as kit, icon, space, FieldOptions};
use fullapp_ui::control::deployment;
use crate::setting::control::labeled_field;
use fullapp_i18n::t;
use egui::{Id, Ui};

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    let mut open_auth = false;
    kit::page(ui, "onesignal-scroll", |ui, card, x| {
        let o = ui.cursor().top() - 48.5;
        let (docs, subtitle) = (t!("build-setting-integration-docs"), t!("build-setting-onesignal-send-email-and-sms"));
        kit::header_chips(ui, x, "OneSignal", &[(icon::BOOK_OPEN, docs.as_str(), DOCS)], &[(subtitle.as_str(), None)]);
        let p = app.project.scope();
        let enabled = on(p);
        if let (_, Some(nv)) = kit::switch_label(ui, x, o + 150.0, Id::new("onesignal-enable"), &t!("build-setting-onesignal-enable-onesignal"), enabled, 42.0) {
            onesignal::ENABLED.set(p, nv);
            if !nv { for (k, ..) in FIELDS { k.clear(p); } }
        }
        if !enabled { kit::goto(ui, o + 175.0); return; }
        let mut top = o + 175.5;
        if !firebase_auth(p) {
            kit::goto(ui, o + 172.5);
            if kit::banner(ui, x, &t!("build-setting-onesignal-needs-firebase-authentication"), &t!("build-setting-onesignal-open-authentication"), Id::new("onesignal-open-auth")).clicked() { open_auth = true; }
            top = o + 236.5;
        }
        kit::goto(ui, top);
        let right = x + fullapp_ui::control::WIDE;
        let left = x + 24.0;
        let w = (right - 24.0 - left - 32.0) / 3.0;
        kit::fold_card(ui, Id::new("onesignal-credentials"), x, right, &t!("build-setting-onesignal-onesignal-credentials"), Some(t!("build-setting-onesignal-copy-these-from-your-dashboard").as_str()), |ui, top| {
            for (i, (key, label, tip, secret)) in FIELDS.iter().enumerate() {
                let opts = if *secret { FieldOptions { secret: true, secret_eye_always: true, ..Default::default() } } else { FieldOptions { clear: true, ..Default::default() } };
                labeled_field(p, ui, left + i as f32 * (w + 16.0), top + 89.5, top + 102.0, w, key, &field_text(label), Some(field_text(tip).as_str()), false, opts);
            }
            kit::goto(ui, top + 157.0);
        });
        space(ui, 13.0);
        let deployed = deployed(p);
        deployment(ui, card, x, right, Id::new("onesignal-deployment"), deployed);
        space(ui, 30.0);
    });
    if open_auth {
        if let Some(i) = crate::setting::SECTIONS.iter().position(|s| s.name == "Authentication") { app.schema.settings_sel = i; }
    }
    fullapp_ui::control::toasts(ui.ctx());
}

fn field_text(text: &str) -> String {
    match text {
        "App ID" => t!("build-setting-onesignal-app-id"),
        "API Key" => t!("build-setting-onesignal-api-key"),
        "Organization API Key" => t!("build-setting-onesignal-organization-api-key"),
        "In OneSignal: Settings > Keys & IDs." => t!("build-setting-onesignal-in-onesignal-settings-keys"),
        "In OneSignal: Settings > Keys & IDs > API Keys." => t!("build-setting-onesignal-in-onesignal-settings-api-keys"),
        "In OneSignal: Organizations > Keys & IDs." => t!("build-setting-onesignal-in-onesignal-organizations"),
        other => other.to_string(),
    }
}
