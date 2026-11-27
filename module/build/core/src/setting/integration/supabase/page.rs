//! INTEGRATIONS › Supabase as FlutterFlow Studio 7.2.44 draws it, measured on its captures
//! (evidence/settings-parite-20261121/flutterflow/06-integrations/01-supabase, 1600×1000): the folding « Connection »
//! card and its two tabs (Supabase OAuth, Self-hosted), the self-hosted switch, API URL (a text, or a variable: the
//! « Set Variable » panel, Combine Text and the constants) and API key (its dots and its eye), the « Stored key » row
//! that names the key from its prefix (publishable, secret, legacy anon or service_role JWT, unrecognised) with the
//! warnings of a secret or legacy key, and « Get schema » with its « Enter secret key » dialog.
//!
//! The settings are the project's: `supabase.enabled` (the self-hosted connection), `supabase.url`,
//! `supabase.anon_key` and `supabase.url_variable` (the URL's variable, JSON), each of them per environment
//! (`dev_environment::connection`). Turning the connection off resets them (« Supabase Self Hosted Config:
//! reset to default »). The exported app initialises Supabase with them (`project_settings`, SUPABASE_CODE).
//! Where the original keeps a Combine Text that Cancel was pressed on, FullApp gives back the value from before.
use crate::core::model::Project;
use crate::setting::project_setup::environment::model::{connection, connection_value};
use crate::core::project_setting::{self as setting, supabase};
use ecolor::Color32;
use serde::{Deserialize, Serialize};

pub const DOCS: &str = "https://docs.flutterflow.io/integrations/supabase/setup/";
pub const OAUTH_URL: &str = "https://supabase.com/dashboard/projects";
pub const LEARN_MORE: &str = "https://supabase.com/docs/guides/api/api-keys";

pub const SUBTITLE: &str = "Connect to your Supabase project and fetch your database schemas.";
pub const SIGN_IN: &str = "Sign in to Supabase to pick or create a project.";
pub const SELF_HOSTED: &str = "For self-hosted Supabase, or to manage API keys yourself. Hosted Supabase projects should use Supabase OAuth.";
pub const SWITCH: &str = "Enable self-hosted Supabase connection";
pub const TIP_URL: &str = "The API URL of your Supabase project, e.g. https://<project-ref>.supabase.co. See https://supabase.com/docs/guides/api/api-keys for more information.";
pub const TIP_KEY: &str = "Your project's publishable key (sb_publishable_...) from Supabase > Project Settings > API Keys. Legacy anon keys (long keys starting with eyJ) still work until Supabase retires them. Never paste a secret (sb_secret_) or service_role key here: this value ships inside your app.";
pub const TIP_SCHEMA: &str = "Add the API URL and API key first.";
pub const SECRET_WARNING: &str = "This is a secret key. Secret keys bypass Row Level Security and must never ship inside an app. Use your publishable key (sb_publishable_...) here instead.";
pub const LEGACY_WARNING: &str = "This is a legacy anon key (JWT). Supabase is retiring legacy API keys in late 2026. If this is a Supabase-hosted project on a custom domain, paste your publishable key (sb_publishable_...) from Supabase > Project Settings > API Keys here now. If you self-host Supabase, your gateway needs to accept publishable keys first; once it does, paste the key here and re-publish.";
pub const DIALOG_TEXT: &str = "Reading your schema requires a secret key (sb_secret_...) or a legacy service_role key; publishable and anon keys can no longer read it. FullApp uses the key for this one request and never stores it.";
pub const DIALOG_HINT: &str = "sb_secret_... or service_role key";
pub const ENTER_KEY: &str = "Enter a key.";
pub const PUBLISHABLE_KEY: &str = "This is a publishable key. Reading the schema needs a secret key (sb_secret_...).";
pub const UNREACHABLE: &str = "This instance could not be reached from your browser or from FullApp's servers. If it is on a private network, open this page from a machine that can reach it and allow requests from this editor. Otherwise check the API URL.";

// ------------------------------------------------------------------------------------------------ the key

/// What the API key is, read from its prefix (the « Stored key » pill).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum KeyKind { Unrecognised, Publishable, Secret, LegacyAnon, LegacyServiceRole }

/// A JWT's role (its payload's « role »), None when the key isn't a JWT.
pub fn jwt_role(key: &str) -> Option<String> {
    let parts: Vec<&str> = key.split('.').collect();
    if parts.len() != 3 || !parts[0].starts_with("eyJ") { return None; }
    let payload = base64url(parts[1].trim_end_matches('='))?;
    let v: serde_json::Value = serde_json::from_slice(&payload).ok()?;
    v.get("role").and_then(|r| r.as_str()).map(String::from)
}

/// Base64url without padding (a JWT's parts), or None.
pub fn base64url(s: &str) -> Option<Vec<u8>> {
    let mut bits = 0u32;
    let mut n = 0;
    let mut out = vec![];
    for c in s.bytes() {
        let v = match c { b'A'..=b'Z' => c - b'A', b'a'..=b'z' => c - b'a' + 26, b'0'..=b'9' => c - b'0' + 52, b'-' | b'+' => 62, b'_' | b'/' => 63, _ => return None } as u32;
        bits = (bits << 6) | v;
        n += 6;
        if n >= 8 { n -= 8; out.push((bits >> n) as u8); bits &= (1 << n) - 1; }
    }
    Some(out)
}

pub fn key_kind(key: &str) -> KeyKind {
    let key = key.trim();
    if key.starts_with("sb_publishable_") { return KeyKind::Publishable; }
    if key.starts_with("sb_secret_") { return KeyKind::Secret; }
    match jwt_role(key).as_deref() {
        Some("anon") => KeyKind::LegacyAnon,
        Some("service_role") => KeyKind::LegacyServiceRole,
        _ => KeyKind::Unrecognised,
    }
}

impl KeyKind {
    pub fn label(self) -> &'static str {
        match self {
            KeyKind::Unrecognised => "Unrecognised key",
            KeyKind::Publishable => "Publishable key",
            KeyKind::Secret => "Secret key",
            KeyKind::LegacyAnon => "Legacy anon key (JWT)",
            KeyKind::LegacyServiceRole => "Legacy service_role key (JWT)",
        }
    }
    pub fn secret(self) -> bool { matches!(self, KeyKind::Secret | KeyKind::LegacyServiceRole) }
    pub fn color(self) -> Color32 {
        match self {
            KeyKind::Unrecognised => Color32::from_rgb(0xB4, 0xBA, 0xC2),
            KeyKind::Publishable => Color32::from_rgb(0x39, 0xC5, 0xB0),
            KeyKind::Secret | KeyKind::LegacyServiceRole => Color32::from_rgb(0xE0, 0x5A, 0x48),
            KeyKind::LegacyAnon => Color32::from_rgb(0xF5, 0x9E, 0x0B),
        }
    }
}

/// The key as the « Stored key » row shows it: its prefix, four dots, and the last four of a publishable key.
pub fn masked(key: &str) -> String {
    let key = key.trim();
    match key_kind(key) {
        KeyKind::Publishable => {
            let rest = &key["sb_publishable_".len()..];
            let tail: String = rest.chars().rev().take(4).collect::<Vec<_>>().into_iter().rev().collect();
            format!("sb_publishable_••••{}", if rest.chars().count() >= 4 { tail } else { String::new() })
        }
        KeyKind::Secret => "sb_secret_••••".into(),
        KeyKind::LegacyAnon | KeyKind::LegacyServiceRole => "eyJ••••".into(),
        KeyKind::Unrecognised => "••••".into(),
    }
}

// ------------------------------------------------------------------------------------------------ the URL's variable

/// The API URL set from a variable: a Combine Text (its texts, the default value) or a constant.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UrlVariable {
    /// « combine » or « constant ».
    pub source: String,
    #[serde(default)]
    pub texts: Vec<String>,
    #[serde(default)]
    pub default: String,
    #[serde(default)]
    pub constant: String,
}

impl UrlVariable {
    pub fn combine() -> Self { UrlVariable { source: "combine".into(), texts: vec![String::new()], ..Default::default() } }
    pub fn constant(name: &str) -> Self { UrlVariable { source: "constant".into(), constant: name.into(), ..Default::default() } }
    /// The field's text: « Text Combination », or the constant's name.
    pub fn describe(&self) -> String {
        if self.source == "constant" { self.constant.clone() } else { "Text Combination".into() }
    }
    /// The value it gives: the texts joined (the default when that's empty), a constant's text.
    pub fn value(&self) -> String {
        if self.source == "constant" {
            return match self.constant.as_str() { "True" => "true", "False" => "false", "Infinity" => "Infinity", _ => "" }.into();
        }
        let joined: String = self.texts.concat();
        if joined.is_empty() { self.default.clone() } else { joined }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Field { #[default] Url, AnonKey }

impl Field {
    pub fn key(self) -> setting::Key {
        match self { Field::Url => supabase::URL, Field::AnonKey => supabase::ANON_KEY }
    }
    pub fn variable(self) -> setting::Json {
        match self { Field::Url => supabase::URL_VARIABLE, Field::AnonKey => supabase::ANON_KEY_VARIABLE }
    }
}

pub fn url_variable(p: &Project) -> Option<UrlVariable> { variable(p, Field::Url) }

/// A field's variable (`supabase.url` or `supabase.anon_key`), kept under « …_variable ».
pub fn variable(p: &Project, field: Field) -> Option<UrlVariable> {
    serde_json::from_str(&connection_value(p, &field.variable())).ok()
}

/// The URL the app connects to: the variable's value, else the URL typed.
pub fn api_url(p: &Project) -> String {
    match url_variable(p) { Some(v) => v.value(), None => connection_value(p, &supabase::URL) }.trim().to_string()
}
pub fn api_key(p: &Project) -> String {
    match variable(p, Field::AnonKey) { Some(v) => v.value(), None => connection_value(p, &supabase::ANON_KEY) }.trim().to_string()
}

pub fn set_conn(p: &mut Project, key: &setting::Key, value: impl Into<String>) {
    let key = connection(p, key);
    key.set(p, value);
}

/// « Supabase Self Hosted Config: reset to default »: the switch off forgets the URL, its variable and the key in
/// every environment.
pub fn reset(p: &mut Project) {
    let fields: [&setting::Key; 4] = [&supabase::URL, &supabase::ANON_KEY, &supabase::URL_VARIABLE, &supabase::ANON_KEY_VARIABLE];
    p.settings.retain(|k, _| !fields.iter().any(|f| k == f.name() || (k.starts_with(crate::core::project_setting::environment::PREFIX) && k.ends_with(&format!(".{}", f.name())))));
    supabase::ENABLED.set(p, false);
}

/// The Issues panel's « Supabase Setup » errors (as the original words them).
pub fn issues(p: &Project) -> Vec<(u8, String)> {
    let mut v = vec![];
    if !supabase::ENABLED.on(p) { return v; }
    let url_set = url_variable(p).is_some() || !connection_value(p, &supabase::URL).trim().is_empty();
    let key = api_key(p);
    let key_absent = !connection(p, &supabase::ANON_KEY).is_set(p) && variable(p, Field::AnonKey).is_none();
    if !url_set { v.push((2, "Supabase Setup: Project uses Supabase but Project URL is not valid".into())); }
    if key.is_empty() {
        // Never given: « not valid »; emptied: « not specified » (the original's two messages).
        if key_absent && !url_set { v.push((2, "Supabase Setup: Project uses Supabase but API key is not valid".into())); }
        else { v.push((2, "Supabase Setup: Project uses Supabase but API key is not specified".into())); }
    } else if key_kind(&key).secret() {
        let env = crate::editor::data::schema::env_name(&p.current_env);
        v.push((2, format!("Supabase Setup: Supabase secret key detected for {env}. Secret keys bypass Row Level Security and must never ship inside an app. Replace it with your publishable key (sb_publishable_...) in Settings > Supabase.")));
    }
    v
}

// ------------------------------------------------------------------------------------------------ the state

/// What the page keeps between frames (not the project): the tab, the panel, the dialog, the request.
#[derive(Clone, Default)]
pub struct View {
    pub tab: usize,
    /// The pass the page was last drawn on: back on the page, the tab is Supabase OAuth again.
    pub pass: u64,
    pub panel: Option<Panel>,
    pub dialog: Option<Dialog>,
    pub fetching: Option<std::sync::Arc<std::sync::Mutex<Option<Result<serde_json::Value, String>>>>>,
}

#[derive(Clone, Default)]
pub struct Panel {
    /// The field it sets: `supabase.url` or `supabase.anon_key`.
    pub target: Field,
    /// The panel's top (it opens beside its button).
    pub top: f32,
    /// None: the list of sources; Some: the Combine Text being edited.
    pub editing: Option<UrlVariable>,
    /// The variable before the panel opened (Cancel gives it back).
    pub before: Option<UrlVariable>,
    pub constants_open: bool,
    pub query: String,
    pub menu: bool,
}

#[derive(Clone, Default)]
pub struct Dialog { pub key: String, pub error: Option<&'static str>, pub shown: bool }

impl Dialog {
    /// The key typed shows by default (the original's field opens with its eye struck through).
    pub fn new() -> Self { Dialog { shown: true, ..Default::default() } }
}

pub const VIEW: &str = "supabase-view";

pub fn open_panel(p: &Project, v: &mut View, target: Field, top: f32) {
    v.panel = Some(Panel { target, top, before: variable(p, target), ..Default::default() });
}

// ------------------------------------------------------------------------------------------------ the panel

pub const PANEL_LEFT: f32 = 100.5;
pub const PANEL_W: f32 = 308.0;
pub const PANEL_H: f32 = 478.0;

/// The request's headers: the key as « apikey » (and, a service_role JWT, as the bearer), the OpenAPI description of
/// the schema asked.
pub fn schema_headers(key: &str, kind: KeyKind, schema: &str) -> Vec<(String, String)> {
    let mut headers = vec![("apikey".to_string(), key.to_string()), ("Accept".into(), "application/openapi+json".into()), ("Accept-Profile".into(), schema.to_string())];
    if kind != KeyKind::Secret { headers.push(("Authorization".into(), format!("Bearer {key}"))); }
    headers
}

pub const CLEAR_SCHEMA_DIALOG: &str = "supabase-clear-schema-dialog";
