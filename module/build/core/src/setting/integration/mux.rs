//! INTEGRATIONS › Mux Livestream as FlutterFlow Studio 7.2.44 draws it (evidence/settings-parite-20261121/
//! flutterflow/06-integrations/08-mux-livestream): « Enable Mux Broadcast », the folding « Mux Access Tokens » card
//! (Token ID with its « × », Token Secret with its eye) and « Deployment Status » under a rule.
//!
//! The settings are `mux.enabled`, `mux.token_id` and `mux.token_secret`; turning Mux off resets the tokens (« Mux
//! Broadcast Api Access Tokens: reset to default »). The exported Cloud Functions read them (action_exports_files).
use crate::core::model::Project;
use crate::core::project_setting::mux;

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
