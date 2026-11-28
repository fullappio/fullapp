use crate::core::model::Project;
use crate::core::project_setting::{self as setting, onesignal, Key};

pub const DOCS: &str = "https://docs.flutterflow.io/concepts/notifications/one-signal/";
pub const FIELDS: [(Key, &str, &str, bool); 3] = [
    (onesignal::APP_ID, "App ID", "In OneSignal: Settings > Keys & IDs.", false),
    (onesignal::API_KEY, "API Key", "In OneSignal: Settings > Keys & IDs > API Keys.", true),
    (onesignal::ORGANIZATION_KEY, "Organization API Key", "In OneSignal: Organizations > Keys & IDs.", true),
];

pub fn on(p: &Project) -> bool { onesignal::ENABLED.on(p) }

pub fn firebase_auth(p: &Project) -> bool {
    setting::auth::ENABLED.on(p) && setting::auth::TYPE.str(p) == "Firebase Auth"
}

pub fn deployed(p: &Project) -> bool {
    let saved = onesignal::DEPLOYED_HASH.get(p);
    let tags: Vec<String> = onesignal::TAGS.load(p);
    !saved.is_empty() && saved == crate::setting::integration::deployment_hash::deployment_hash(p, &[onesignal::APP_ID, onesignal::API_KEY, onesignal::ORGANIZATION_KEY], Some(&format!("[{}]", tags.join(", "))))
}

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
