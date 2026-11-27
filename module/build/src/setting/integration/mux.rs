//! INTEGRATIONS › Mux Livestream as FlutterFlow Studio 7.2.44 draws it (evidence/settings-parite-20261121/
//! flutterflow/06-integrations/08-mux-livestream): « Enable Mux Broadcast », the folding « Mux Access Tokens » card
//! (Token ID with its « × », Token Secret with its eye) and « Deployment Status » under a rule.
//!
//! The settings are `mux.enabled`, `mux.token_id` and `mux.token_secret`; turning Mux off resets the tokens (« Mux
//! Broadcast Api Access Tokens: reset to default »). The exported Cloud Functions read them (action_exports_files).
use crate::studio::FlowApp;
use crate::core::model::Project;
use crate::core::project_setting::mux;
use fullapp_ui::control::{self as kit, icon, space, FieldOptions};
use fullapp_ui::control::deployment;
use crate::setting::control::labeled_field;
use egui::{Id, Ui};

pub const DOCS: &str = "https://docs.flutterflow.io/integrations/mux/";
pub const TUTORIAL: &str = "https://www.youtube.com/watch?v=lrkqKDrhYvU";

pub fn on(p: &Project) -> bool { mux::ENABLED.on(p) }

/// Deployed with the tokens the project has now.
pub fn deployed(p: &Project) -> bool {
    let saved = mux::DEPLOYED_HASH.get(p);
    !saved.is_empty() && saved == crate::setting::integration::deployment_hash::deployment_hash(p, &[mux::TOKEN_ID, mux::TOKEN_SECRET], None)
}

/// The Issues panel's « Mux Broadcast Config » and Firebase errors.
pub fn issues(p: &Project) -> Vec<(u8, String)> {
    let mut v = vec![];
    if !on(p) { return v; }
    if mux::TOKEN_ID.is_blank(p) { v.push((2, "Mux Broadcast Config: Missing Token ID for Mux Broadcast".into())); }
    if mux::TOKEN_SECRET.is_blank(p) { v.push((2, "Mux Broadcast Config: Missing Token Secret for Mux Broadcast".into())); }
    if !crate::setting::integration::firebase_configured(p) { v.push((2, "Firebase Setup: Project uses Mux Broadcast requires Firebase but Firebase config files are not uploaded.".into())); }
    if !deployed(p) { v.push((2, "Mux Broadcast Config: Firebase functions not deployed for Mux Broadcast.".into())); }
    v
}

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    kit::page(ui, "mux-scroll", |ui, card, x| {
        let o = ui.cursor().top() - 48.5;
        kit::header_chips(ui, x, "Mux Livestream", &[(icon::PLAY, "Tutorial", TUTORIAL), (icon::BOOK_OPEN, "Docs", DOCS)], &[("Stream live video with the MuxBroadcast widget.", None)]);
        let p = app.project.scope();
        let enabled = on(p);
        if let (_, Some(nv)) = kit::switch_label(ui, x, o + 150.0, Id::new("mux-enable"), "Enable Mux Broadcast", enabled, 42.0) {
            mux::ENABLED.set(p, nv);
            if !nv { for k in [mux::TOKEN_ID, mux::TOKEN_SECRET] { k.clear(p); } }
        }
        if !enabled { kit::goto(ui, o + 175.0); return; }
        kit::goto(ui, o + 175.5);
        let right = x + fullapp_ui::control::WIDE;
        let left = x + 24.0;
        let half = (right - 40.0 - left - 16.0) / 2.0;
        kit::fold_card(ui, Id::new("mux-tokens"), x, right, "Mux Access Tokens", Some("Create a token pair in your Mux dashboard."), |ui, top| {
            labeled_field(p, ui, left, top + 89.5, top + 102.0, half, &mux::TOKEN_ID, "Token ID", None, false, FieldOptions { clear: true, ..Default::default() });
            labeled_field(p, ui, left + half + 16.0, top + 89.5, top + 102.0, half, &mux::TOKEN_SECRET, "Token Secret", None, false, FieldOptions { secret: true, secret_eye_always: true, ..Default::default() });
            kit::goto(ui, top + 157.5);
        });
        space(ui, 12.5);
        let deployed = deployed(p);
        deployment(ui, card, x, right, Id::new("mux-deployment"), deployed);
        space(ui, 30.0);
    });
    fullapp_ui::control::toasts(ui.ctx());
}
