//! INTEGRATIONS › Mux Livestream as FlutterFlow Studio 7.2.44 draws it (evidence/settings-parite-20261121/
//! flutterflow/06-integrations/08-mux-livestream): « Enable Mux Broadcast », the folding « Mux Access Tokens » card
//! (Token ID with its « × », Token Secret with its eye) and « Deployment Status » under a rule.
//!
//! The settings are `mux.enabled`, `mux.token_id` and `mux.token_secret`; turning Mux off resets the tokens (« Mux
//! Broadcast Api Access Tokens: reset to default »). The exported Cloud Functions read them (action_exports_files).
use crate::app::FlowApp;
use crate::model::Project;
use crate::setup_kit::flow::{self as kit, glyph, space, FieldOptions};
use crate::setup_kit::integration::{deployment, labeled_field};
use egui::{Id, Ui};

pub const DOCS: &str = "https://docs.flutterflow.io/integrations/mux/";
pub const TUTORIAL: &str = "https://www.youtube.com/watch?v=lrkqKDrhYvU";

pub fn on(p: &Project) -> bool { kit::on(p, "mux.enabled", false) }

/// Deployed with the tokens the project has now.
pub fn deployed(p: &Project) -> bool {
    let saved = crate::settings::get(p, "mux.deployed_hash", "");
    !saved.is_empty() && saved == crate::provider_pages::deployment_hash(p, "mux")
}

/// The Issues panel's « Mux Broadcast Config » and Firebase errors.
pub fn issues(p: &Project) -> Vec<(u8, String)> {
    let mut v = vec![];
    if !on(p) { return v; }
    if crate::settings::get(p, "mux.token_id", "").trim().is_empty() { v.push((2, "Mux Broadcast Config: Missing Token ID for Mux Broadcast".into())); }
    if crate::settings::get(p, "mux.token_secret", "").trim().is_empty() { v.push((2, "Mux Broadcast Config: Missing Token Secret for Mux Broadcast".into())); }
    if !crate::integrations::firebase_configured(p) { v.push((2, "Firebase Setup: Project uses Mux Broadcast requires Firebase but Firebase config files are not uploaded.".into())); }
    if !deployed(p) { v.push((2, "Mux Broadcast Config: Firebase functions not deployed for Mux Broadcast.".into())); }
    v
}

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    kit::page(ui, "mux-scroll", |ui, card, x| {
        let o = ui.cursor().top() - 48.5;
        kit::header_chips(ui, x, "Mux Livestream", &[(glyph::PLAY, "Tutorial", TUTORIAL), (glyph::BOOK_OPEN, "Docs", DOCS)], &[("Stream live video with the MuxBroadcast widget.", None)]);
        let p = app.project.scope();
        let enabled = on(p);
        if let (_, Some(nv)) = kit::switch_label(ui, x, o + 150.0, Id::new("mux-enable"), "Enable Mux Broadcast", enabled, 42.0) {
            kit::set(p, "mux.enabled", nv.to_string());
            if !nv { for k in ["mux.token_id", "mux.token_secret"] { p.settings.remove(k); } }
        }
        if !enabled { kit::goto(ui, o + 175.0); return; }
        kit::goto(ui, o + 175.5);
        let right = x + crate::setup_kit::flow::WIDE;
        let left = x + 24.0;
        let half = (right - 40.0 - left - 16.0) / 2.0;
        kit::fold_card(ui, Id::new("mux-tokens"), x, right, "Mux Access Tokens", Some("Create a token pair in your Mux dashboard."), |ui, top| {
            labeled_field(p, ui, left, top + 89.5, top + 102.0, half, "mux.token_id", "Token ID", None, false, FieldOptions { clear: true, ..Default::default() });
            labeled_field(p, ui, left + half + 16.0, top + 89.5, top + 102.0, half, "mux.token_secret", "Token Secret", None, false, FieldOptions { secret: true, secret_eye_always: true, ..Default::default() });
            kit::goto(ui, top + 157.5);
        });
        space(ui, 12.5);
        let deployed = deployed(p);
        deployment(ui, card, x, right, Id::new("mux-deployment"), deployed);
        space(ui, 30.0);
    });
    crate::setup_kit::toasts(ui.ctx());
}
