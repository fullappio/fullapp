use crate::core::model::Project;
use crate::setting::project_setup::environment::model::{connection, inherited_value};
use crate::core::project_setting::{self as setting, supabase};
use ecolor::Color32;
use serde::{Deserialize, Serialize};

pub const DOCS: &str = "https://docs.flutterflow.io/integrations/supabase/setup/";
pub const OAUTH_APPS: &str = "https://supabase.com/dashboard/org/_/apps";
pub const URL_CONFIGURATION: &str = "https://supabase.com/docs/guides/auth/redirect-urls";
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
pub const DIALOG_TEXT: &str = "Reading your schema requires a secret key (sb_secret_...) or a legacy service_role key; publishable and anon keys can no longer read it. FullApp keeps it in your system keychain (Admin access), never in the project.";
pub const DIALOG_HINT: &str = "sb_secret_... or service_role key";
pub const ENTER_KEY: &str = "Enter a key.";
pub const PUBLISHABLE_KEY: &str = "This is a publishable key. Reading the schema needs a secret key (sb_secret_...).";
pub const UNREACHABLE: &str = "This instance could not be reached from your browser or from FullApp's servers. If it is on a private network, open this page from a machine that can reach it and allow requests from this editor. Otherwise check the API URL.";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum KeyKind { Unrecognised, Publishable, Secret, LegacyAnon, LegacyServiceRole }

pub fn jwt_role(key: &str) -> Option<String> {
    let parts: Vec<&str> = key.split('.').collect();
    if parts.len() != 3 || !parts[0].starts_with("eyJ") { return None; }
    let payload = base64url(parts[1].trim_end_matches('='))?;
    let v: serde_json::Value = serde_json::from_slice(&payload).ok()?;
    v.get("role").and_then(|r| r.as_str()).map(String::from)
}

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

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UrlVariable {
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
    pub fn describe(&self) -> String {
        if self.source == "constant" { self.constant.clone() } else { "Text Combination".into() }
    }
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

pub fn variable(p: &Project, field: Field) -> Option<UrlVariable> {
    serde_json::from_str(&inherited_value(p, &field.variable())).ok()
}

pub fn api_url(p: &Project) -> String {
    match url_variable(p) { Some(v) => v.value(), None => inherited_value(p, &supabase::URL) }.trim().to_string()
}
pub fn api_key(p: &Project) -> String {
    match variable(p, Field::AnonKey) { Some(v) => v.value(), None => inherited_value(p, &supabase::ANON_KEY) }.trim().to_string()
}

/// Supabase est allumé et a son URL et sa clé publique : seul cas où l'export
/// écrit du code Supabase.
pub fn ready(p: &Project) -> bool {
    supabase::ENABLED.on(p) && !api_url(p).is_empty() && !api_key(p).is_empty()
}

/// Le projet Supabase branché par la connexion OAuth : (ref, nom, organisation).
pub fn connected(p: &Project) -> Option<(String, String, String)> {
    let reference = inherited_value(p, &supabase::PROJECT_REF).trim().to_string();
    if reference.is_empty() || api_url(p).is_empty() { return None; }
    let name = inherited_value(p, &supabase::PROJECT_NAME).trim().to_string();
    Some((reference.clone(), if name.is_empty() { reference } else { name }, inherited_value(p, &supabase::ORGANIZATION).trim().to_string()))
}

/// Où Supabase renvoie l'utilisateur après une connexion Google/Apple/GitHub,
/// la confirmation d'un email ou la réinitialisation d'un mot de passe :
/// le lien profond de l'app (`<schéma>://login-callback`) sauf réglage.
pub fn auth_redirect(p: &Project) -> String {
    let own = supabase::AUTH_REDIRECT.get(p).trim().to_string();
    if !own.is_empty() { return own; }
    default_auth_redirect(p)
}

pub fn default_auth_redirect(p: &Project) -> String {
    format!("{}://login-callback", crate::setting::general::app_details::url_scheme(p))
}

/// Oublie le projet branché dans l'environnement courant (URL, clé, projet) ;
/// Supabase reste allumé et le schéma importé reste là.
pub fn disconnect(p: &mut Project) {
    for key in [supabase::URL, supabase::ANON_KEY, supabase::PROJECT_REF, supabase::PROJECT_NAME, supabase::ORGANIZATION] {
        let scoped = connection(p, &key);
        scoped.clear(p);
    }
    for key in [supabase::URL_VARIABLE, supabase::ANON_KEY_VARIABLE] {
        let scoped = connection(p, &key);
        scoped.clear(p);
    }
    supabase::BUCKET.clear(p);
    crate::core::project_setting::local::SUPABASE.clear(p);
}

pub fn set_conn(p: &mut Project, key: &setting::Key, value: impl Into<String>) {
    let key = connection(p, key);
    key.set(p, value);
}

pub fn reset(p: &mut Project) {
    let fields: [&setting::Key; 7] = [&supabase::URL, &supabase::ANON_KEY, &supabase::URL_VARIABLE, &supabase::ANON_KEY_VARIABLE, &supabase::PROJECT_REF, &supabase::PROJECT_NAME, &supabase::ORGANIZATION];
    p.settings.retain(|k, _| !fields.iter().any(|f| k == f.name() || (k.starts_with(crate::core::project_setting::environment::PREFIX) && k.ends_with(&format!(".{}", f.name())))));
    supabase::ENABLED.set(p, false);
    supabase::PUSH.set(p, false);
    crate::core::project_setting::local::SUPABASE.clear(p);
}

pub fn issues(p: &Project) -> Vec<(u8, String)> {
    let mut v = vec![];
    if !supabase::ENABLED.on(p) { return v; }
    let url_set = url_variable(p).is_some() || !inherited_value(p, &supabase::URL).trim().is_empty();
    let key = api_key(p);
    let key_absent = !connection(p, &supabase::ANON_KEY).is_set(p) && !supabase::ANON_KEY.is_set(p) && variable(p, Field::AnonKey).is_none();
    if !url_set { v.push((2, "Supabase Setup: Project uses Supabase but Project URL is not valid".into())); }
    if key.is_empty() {
        if key_absent && !url_set { v.push((2, "Supabase Setup: Project uses Supabase but API key is not valid".into())); }
        else { v.push((2, "Supabase Setup: Project uses Supabase but API key is not specified".into())); }
    } else if key_kind(&key).secret() {
        let env = crate::editor::data::schema::env_name(&p.current_env);
        v.push((2, format!("Supabase Setup: Supabase secret key detected for {env}. Secret keys bypass Row Level Security and must never ship inside an app. Replace it with your publishable key (sb_publishable_...) in Project Settings › Backend › Supabase.")));
    }
    v
}

#[derive(Clone, Default)]
pub struct View {
    pub pass: u64,
    pub panel: Option<Panel>,
    pub dialog: Option<Dialog>,
    pub fetching: Option<std::sync::Arc<std::sync::Mutex<Option<Result<serde_json::Value, String>>>>>,
    /// La clé secrète tapée dans la boîte de dialogue, gardée au trousseau si le schéma est lu.
    pub typed_secret: Option<String>,
    /// La saisie manuelle (serveur auto-hébergé, émulateur, backend local).
    pub manual: bool,
    /// Les réglages avancés (clé publique, stockage, URL de retour, schéma, tables).
    pub advanced: bool,
    pub oauth: Option<super::connect::Pending>,
    pub projects: Option<super::connect::Job<(super::connect::Tokens, Vec<super::connect::SupaProject>)>>,
    pub tokens: Option<super::connect::Tokens>,
    pub project_list: Vec<super::connect::SupaProject>,
    pub picking: bool,
    pub query: String,
    pub connecting: Option<super::connect::Job<(super::connect::Tokens, super::connect::Fetched)>>,
    pub buckets: Option<super::connect::Job<Vec<super::connect::Bucket>>>,
    pub bucket_list: Option<Vec<super::connect::Bucket>>,
    pub busy: String,
    pub notice: String,
    pub error: bool,
}

#[derive(Clone, Default)]
pub struct Panel {
    pub target: Field,
    pub top: f32,
    pub editing: Option<UrlVariable>,
    pub before: Option<UrlVariable>,
    pub constants_open: bool,
    pub query: String,
    pub menu: bool,
}

#[derive(Clone, Default)]
pub struct Dialog { pub key: String, pub error: Option<&'static str>, pub shown: bool }

impl Dialog {
    pub fn new() -> Self { Dialog { shown: true, ..Default::default() } }
}

pub const VIEW: &str = "supabase-view";

pub fn open_panel(p: &Project, v: &mut View, target: Field, top: f32) {
    v.panel = Some(Panel { target, top, before: variable(p, target), ..Default::default() });
}

pub const PANEL_LEFT: f32 = 100.5;
pub const PANEL_W: f32 = 308.0;
pub const PANEL_H: f32 = 478.0;

pub fn schema_headers(key: &str, kind: KeyKind, schema: &str) -> Vec<(String, String)> {
    let mut headers = vec![("apikey".to_string(), key.to_string()), ("Accept".into(), "application/openapi+json".into()), ("Accept-Profile".into(), schema.to_string())];
    if kind != KeyKind::Secret { headers.push(("Authorization".into(), format!("Bearer {key}"))); }
    headers
}

pub const CLEAR_SCHEMA_DIALOG: &str = "supabase-clear-schema-dialog";
