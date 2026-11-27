//! INTEGRATIONS › OneSignal as FlutterFlow Studio 7.2.44 draws it (evidence/settings-parite-20261121/flutterflow/
//! 06-integrations/09-onesignal): « Enable OneSignal », the banner « OneSignal needs Firebase Authentication. » and
//! Open Authentication while the project doesn't sign in with Firebase, the folding « OneSignal Credentials » card
//! (App ID; API Key and Organization API Key with their eye) and « Deployment Status ».
//!
//! The settings are `onesignal.enabled`, `onesignal.app_id`, `onesignal.api_key` and `onesignal.organization_key`;
//! turning OneSignal off resets them (« One Signal Settings: reset to default »). The original's error names the
//! Organization API Key « User Key »: FullApp names it as the field does. The exported Cloud Functions read them
//! (functions/onesignal.js, action_exports_files).
use crate::studio::FlowApp;
use crate::core::model::Project;
use crate::core::project_setting::{self as setting, onesignal, Key};
use fullapp_ui::control::{self as kit, icon, space, FieldOptions};
use fullapp_ui::control::deployment;
use crate::setting::control::labeled_field;
use egui::{Id, Ui};

pub const DOCS: &str = "https://docs.flutterflow.io/concepts/notifications/one-signal/";
pub const FIELDS: [(Key, &str, &str, bool); 3] = [
    (onesignal::APP_ID, "App ID", "In OneSignal: Settings > Keys & IDs.", false),
    (onesignal::API_KEY, "API Key", "In OneSignal: Settings > Keys & IDs > API Keys.", true),
    (onesignal::ORGANIZATION_KEY, "Organization API Key", "In OneSignal: Organizations > Keys & IDs.", true),
];

pub fn on(p: &Project) -> bool { onesignal::ENABLED.on(p) }

/// The project signs in with Firebase Authentication.
pub fn firebase_auth(p: &Project) -> bool {
    setting::auth::ENABLED.on(p) && setting::auth::TYPE.str(p) == "Firebase Auth"
}

pub fn deployed(p: &Project) -> bool {
    let saved = onesignal::DEPLOYED_HASH.get(p);
    let tags: Vec<String> = onesignal::TAGS.load(p);
    !saved.is_empty() && saved == crate::setting::integration::deployment_hash::deployment_hash(p, &[onesignal::APP_ID, onesignal::API_KEY, onesignal::ORGANIZATION_KEY], Some(&format!("[{}]", tags.join(", "))))
}

/// The Issues panel's errors, as the original's (with the Organization API Key named as its field).
pub fn issues(p: &Project) -> Vec<(u8, String)> {
    let mut v = vec![];
    if !on(p) { return v; }
    if !firebase_auth(p) { v.push((2, "Auth Setup: OneSignal requires Firebase Authentication".into())); }
    if onesignal::APP_ID.is_blank(p) { v.push((2, "One Signal Config: Missing App ID for OneSignal".into())); }
    if onesignal::API_KEY.is_blank(p) { v.push((2, "One Signal Config: Missing API Key for OneSignal".into())); }
    if onesignal::ORGANIZATION_KEY.is_blank(p) { v.push((2, "One Signal Config: Missing Organization API Key for OneSignal".into())); }
    if !crate::setting::integration::firebase_configured(p) { v.push((2, "Firebase Setup: Project uses OneSignal requires Firebase but Firebase config files are not uploaded.".into())); }
    if !deployed(p) { v.push((2, "One Signal Config: Firebase functions not deployed for OneSignal.".into())); }
    v
}

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    let mut open_auth = false;
    kit::page(ui, "onesignal-scroll", |ui, card, x| {
        let o = ui.cursor().top() - 48.5;
        kit::header_chips(ui, x, "OneSignal", &[(icon::BOOK_OPEN, "Docs", DOCS)], &[("Send email and SMS notifications with OneSignal.", None)]);
        let p = app.project.scope();
        let enabled = on(p);
        if let (_, Some(nv)) = kit::switch_label(ui, x, o + 150.0, Id::new("onesignal-enable"), "Enable OneSignal", enabled, 42.0) {
            onesignal::ENABLED.set(p, nv);
            if !nv { for (k, ..) in FIELDS { k.clear(p); } }
        }
        if !enabled { kit::goto(ui, o + 175.0); return; }
        let mut top = o + 175.5;
        if !firebase_auth(p) {
            kit::goto(ui, o + 172.5);
            if kit::banner(ui, x, "OneSignal needs Firebase Authentication.", "Open Authentication", Id::new("onesignal-open-auth")).clicked() { open_auth = true; }
            top = o + 236.5;
        }
        kit::goto(ui, top);
        let right = x + fullapp_ui::control::WIDE;
        let left = x + 24.0;
        let w = (right - 24.0 - left - 32.0) / 3.0;
        kit::fold_card(ui, Id::new("onesignal-credentials"), x, right, "OneSignal Credentials", Some("Copy these from your OneSignal dashboard."), |ui, top| {
            for (i, (key, label, tip, secret)) in FIELDS.iter().enumerate() {
                let opts = if *secret { FieldOptions { secret: true, secret_eye_always: true, ..Default::default() } } else { FieldOptions { clear: true, ..Default::default() } };
                labeled_field(p, ui, left + i as f32 * (w + 16.0), top + 89.5, top + 102.0, w, key, label, Some(tip), false, opts);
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
