//! INTEGRATIONS › OneSignal as FlutterFlow Studio 7.2.44 draws it (evidence/settings-parite-20261121/flutterflow/
//! 06-integrations/09-onesignal): « Enable OneSignal », the banner « OneSignal needs Firebase Authentication. » and
//! Open Authentication while the project doesn't sign in with Firebase, the folding « OneSignal Credentials » card
//! (App ID; API Key and Organization API Key with their eye) and « Deployment Status ».
//!
//! The settings are `onesignal.enabled`, `onesignal.app_id`, `onesignal.api_key` and `onesignal.organization_key`;
//! turning OneSignal off resets them (« One Signal Settings: reset to default »). The original's error names the
//! Organization API Key « User Key »: FullApp names it as the field does. The exported Cloud Functions read them
//! (functions/onesignal.js, action_exports_files).
use crate::app::FlowApp;
use crate::model::Project;
use crate::setup_kit::flow::{self as kit, glyph, space, FieldOptions};
use crate::setup_kit::integration::{deployment, labeled_field};
use egui::{Id, Ui};

pub const DOCS: &str = "https://docs.flutterflow.io/concepts/notifications/one-signal/";
pub const FIELDS: [(&str, &str, &str, bool); 3] = [
    ("onesignal.app_id", "App ID", "In OneSignal: Settings > Keys & IDs.", false),
    ("onesignal.api_key", "API Key", "In OneSignal: Settings > Keys & IDs > API Keys.", true),
    ("onesignal.organization_key", "Organization API Key", "In OneSignal: Organizations > Keys & IDs.", true),
];

pub fn on(p: &Project) -> bool { kit::on(p, "onesignal.enabled", false) }

/// The project signs in with Firebase Authentication.
pub fn firebase_auth(p: &Project) -> bool {
    kit::on(p, "auth.enabled", false) && crate::settings::get(p, "auth.type", "Firebase Auth") == "Firebase Auth"
}

pub fn deployed(p: &Project) -> bool {
    let saved = crate::settings::get(p, "onesignal.deployed_hash", "");
    !saved.is_empty() && saved == crate::provider_pages::deployment_hash(p, "onesignal")
}

/// The Issues panel's errors, as the original's (with the Organization API Key named as its field).
pub fn issues(p: &Project) -> Vec<(u8, String)> {
    let mut v = vec![];
    if !on(p) { return v; }
    if !firebase_auth(p) { v.push((2, "Auth Setup: OneSignal requires Firebase Authentication".into())); }
    let empty = |k: &str| crate::settings::get(p, k, "").trim().is_empty();
    if empty("onesignal.app_id") { v.push((2, "One Signal Config: Missing App ID for OneSignal".into())); }
    if empty("onesignal.api_key") { v.push((2, "One Signal Config: Missing API Key for OneSignal".into())); }
    if empty("onesignal.organization_key") { v.push((2, "One Signal Config: Missing Organization API Key for OneSignal".into())); }
    if !crate::integrations::firebase_configured(p) { v.push((2, "Firebase Setup: Project uses OneSignal requires Firebase but Firebase config files are not uploaded.".into())); }
    if !deployed(p) { v.push((2, "One Signal Config: Firebase functions not deployed for OneSignal.".into())); }
    v
}

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    let mut open_auth = false;
    kit::page(ui, "onesignal-scroll", |ui, card, x| {
        let o = ui.cursor().top() - 48.5;
        kit::header_chips(ui, x, "OneSignal", &[(glyph::BOOK_OPEN, "Docs", DOCS)], &[("Send email and SMS notifications with OneSignal.", None)]);
        let p = app.project.scope();
        let enabled = on(p);
        if let (_, Some(nv)) = kit::switch_label(ui, x, o + 150.0, Id::new("onesignal-enable"), "Enable OneSignal", enabled, 42.0) {
            kit::set(p, "onesignal.enabled", nv.to_string());
            if !nv { for (k, ..) in FIELDS { p.settings.remove(k); } }
        }
        if !enabled { kit::goto(ui, o + 175.0); return; }
        let mut top = o + 175.5;
        if !firebase_auth(p) {
            kit::goto(ui, o + 172.5);
            if kit::banner(ui, x, "OneSignal needs Firebase Authentication.", "Open Authentication", Id::new("onesignal-open-auth")).clicked() { open_auth = true; }
            top = o + 236.5;
        }
        kit::goto(ui, top);
        let right = x + crate::setup_kit::flow::WIDE;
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
        if let Some(i) = crate::settings::SECTIONS.iter().position(|s| s.name == "Authentication") { app.schema.settings_sel = i; }
    }
    crate::setup_kit::toasts(ui.ctx());
}
