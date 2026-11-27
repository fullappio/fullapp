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
use crate::app::FlowApp;
use crate::model::Project;
use crate::dev_environment::{connection, connection_value};
use crate::project_setting::{self as setting, supabase};
use crate::setup_kit::flow::{
    self as kit, body, glyph, lucide, semibold, space, text, Border, FieldOptions, BODY, ERROR_TEXT,
    MENU_HIGHLIGHT, MUTED, NOTE, PANEL, RULE, TEXT, TIP_BORDER, VARIABLE_ORANGE,
};
use egui::{pos2, vec2, Align2, Color32, Id, Key, Rect, Sense, Stroke, StrokeKind, Ui};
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

/// The constants a String may be set from (the original lists the non-text ones too).
pub const CONSTANTS: &[(&str, char)] = &[
    ("Empty String", glyph::TYPE), ("True", glyph::TOGGLE_LEFT), ("False", glyph::TOGGLE_LEFT), ("Null", glyph::CIRCLE_HELP),
    ("Breakpoint Small", glyph::PERCENT), ("Breakpoint Medium", glyph::PERCENT), ("Breakpoint Large", glyph::PERCENT),
    ("Infinity", glyph::PERCENT), ("Empty List", glyph::CIRCLE_HELP),
];

// ------------------------------------------------------------------------------------------------ the key

/// What the API key is, read from its prefix (the « Stored key » pill).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum KeyKind { Unrecognised, Publishable, Secret, LegacyAnon, LegacyServiceRole }

/// A JWT's role (its payload's « role »), None when the key isn't a JWT.
fn jwt_role(key: &str) -> Option<String> {
    let parts: Vec<&str> = key.split('.').collect();
    if parts.len() != 3 || !parts[0].starts_with("eyJ") { return None; }
    let payload = base64url(parts[1].trim_end_matches('='))?;
    let v: serde_json::Value = serde_json::from_slice(&payload).ok()?;
    v.get("role").and_then(|r| r.as_str()).map(String::from)
}

/// Base64url without padding (a JWT's parts), or None.
fn base64url(s: &str) -> Option<Vec<u8>> {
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
    fn color(self) -> Color32 {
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

fn set_conn(p: &mut Project, key: &setting::Key, value: impl Into<String>) {
    let key = connection(p, key);
    key.set(p, value);
}

/// « Supabase Self Hosted Config: reset to default »: the switch off forgets the URL, its variable and the key in
/// every environment.
pub fn reset(p: &mut Project) {
    let fields: [&setting::Key; 4] = [&supabase::URL, &supabase::ANON_KEY, &supabase::URL_VARIABLE, &supabase::ANON_KEY_VARIABLE];
    p.settings.retain(|k, _| !fields.iter().any(|f| k == f.name() || (k.starts_with(crate::project_setting::environment::PREFIX) && k.ends_with(&format!(".{}", f.name())))));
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
        let env = crate::schema::env_name(&p.current_env);
        v.push((2, format!("Supabase Setup: Supabase secret key detected for {env}. Secret keys bypass Row Level Security and must never ship inside an app. Replace it with your publishable key (sb_publishable_...) in Settings > Supabase.")));
    }
    v
}

// ------------------------------------------------------------------------------------------------ the state

/// What the page keeps between frames (not the project): the tab, the panel, the dialog, the request.
#[derive(Clone, Default)]
struct View {
    tab: usize,
    /// The pass the page was last drawn on: back on the page, the tab is Supabase OAuth again.
    pass: u64,
    panel: Option<Panel>,
    dialog: Option<Dialog>,
    fetching: Option<std::sync::Arc<std::sync::Mutex<Option<Result<serde_json::Value, String>>>>>,
}

#[derive(Clone, Default)]
struct Panel {
    /// The field it sets: `supabase.url` or `supabase.anon_key`.
    target: Field,
    /// The panel's top (it opens beside its button).
    top: f32,
    /// None: the list of sources; Some: the Combine Text being edited.
    editing: Option<UrlVariable>,
    /// The variable before the panel opened (Cancel gives it back).
    before: Option<UrlVariable>,
    constants_open: bool,
    query: String,
    menu: bool,
}

#[derive(Clone, Default)]
struct Dialog { key: String, error: Option<&'static str>, shown: bool }

impl Dialog {
    /// The key typed shows by default (the original's field opens with its eye struck through).
    fn new() -> Self { Dialog { shown: true, ..Default::default() } }
}

const VIEW: &str = "supabase-view";

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let mut v: View = crate::setup_kit::get(&ctx, VIEW);
    let pass = ctx.cumulative_pass_nr();
    if v.pass + 1 < pass { v.tab = 0; v.panel = None; v.dialog = None; }
    v.pass = pass;
    poll(app, &ctx, &mut v);
    kit::page(ui, "supabase-scroll", |ui, card, x| content(app, ui, &mut v, card, x));
    if v.panel.is_some() { panel(app.project.scope(), &ctx, &mut v); }
    if v.dialog.is_some() { dialog(app, &ctx, &mut v); }
    clear_schema_dialog(app.project.scope(), &ctx);
    crate::setup_kit::toasts(&ctx);
    crate::setup_kit::set(&ctx, VIEW, v);
}

/// The schema request's answer: the tables imported, or the instance that couldn't be reached.
fn poll(app: &mut FlowApp, ctx: &egui::Context, v: &mut View) {
    let Some(job) = v.fetching.clone() else { return };
    let done = job.lock().ok().and_then(|mut j| j.take());
    let Some(result) = done else { ctx.request_repaint(); return };
    v.fetching = None;
    match result {
        Ok(schema) => match crate::supabase_backend::apply_schema(app.project.scope(), &schema) {
            Ok(n) => crate::setup_kit::show_toast(ctx, &format!("Schema fetched: {n} table{}.", if n == 1 { "" } else { "s" })),
            Err(e) => crate::setup_kit::show_toast_kind(ctx, &e, true),
        },
        Err(e) => crate::setup_kit::show_toast_kind(ctx, &e, true),
    }
}

fn content(app: &mut FlowApp, ui: &mut Ui, v: &mut View, card: Rect, x: f32) {
    let origin = ui.cursor().top();
    kit::header_chips(ui, x, "Supabase", &[(glyph::BOOK_OPEN, "Docs", DOCS)], &[(SUBTITLE, None)]);
    kit::goto(ui, origin + 92.0);
    // The local backend (crate::local_backend): its block above the connection.
    if crate::local_backend::supabase(&app.project) {
        let top = ui.cursor().top();
        let area = Rect::from_min_size(egui::pos2(x, top), vec2(crate::setup_kit::flow::WIDE, 600.0));
        let used = ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| crate::local_backend::settings_block(ui, app.project.scope(), true)).response.rect.height();
        kit::goto(ui, top + used + 16.0);
    }
    let right = x + crate::setup_kit::flow::WIDE;
    kit::fold_card(ui, Id::new("supabase-connection"), x, right, "Connection", None, |ui, top| {
        if let Some(t) = kit::tabs(ui, top + 79.0, Id::new("supabase-tabs"), &[(x + 36.0, "Supabase OAuth"), (x + 163.0, "Self-hosted")], v.tab) { v.tab = t; }
        if v.tab == 0 { oauth(ui, x + 24.0, top); } else { self_hosted(app, ui, v, x + 24.0, right - 24.0, top); }
    });
    tables(app.project.scope(), ui, card, x);
    space(ui, 30.0);
}

fn oauth(ui: &mut Ui, x: f32, top: f32) {
    text(ui, pos2(x, top + 133.0), Align2::LEFT_CENTER, SIGN_IN, body(BODY), Color32::from_rgb(0xD6, 0xDA, 0xDF));
    let b = Rect::from_min_size(pos2(x, top + 154.5), vec2(185.0, 32.0));
    let w = kit::accent_button(ui, b, glyph::ZAP, "Connect to Supabase", Id::new("supabase-connect"), true, body(BODY));
    // The OAuth sign-in is FlutterFlow's own (its client and its servers): FullApp opens Supabase's dashboard, where
    // the project's URL and publishable key are, to be set in Self-hosted.
    if w.clicked() { ui.ctx().open_url(egui::OpenUrl::new_tab(OAUTH_URL)); }
    kit::goto(ui, top + 210.0);
}

fn self_hosted(app: &mut FlowApp, ui: &mut Ui, v: &mut View, x: f32, right: f32, top: f32) {
    let p = app.project.scope();
    let on = supabase::ENABLED.on(p);
    if !on {
        text(ui, pos2(x, top + 133.0), Align2::LEFT_CENTER, SELF_HOSTED, body(BODY), Color32::from_rgb(0xD6, 0xDA, 0xDF));
    }
    let cy = if on { top + 133.0 } else { top + 165.0 };
    if let (_, Some(nv)) = kit::switch_label(ui, x, cy, Id::new("supabase-self-hosted"), SWITCH, on, 42.0) {
        if nv { supabase::ENABLED.set(p, true); } else { reset(p); v.panel = None; }
    }
    if !on { kit::goto(ui, top + 210.0); return; }
    // The fields stop 40 inside the card (the warnings 24).
    let half = (right - 16.0 - x - 16.0) / 2.0;
    let key_x = x + half + 16.0;
    // API URL: its label, ⓘ and variable button; its field, or its variable.
    let (_, info) = kit::label_info(ui, x, top + 177.0, "API URL", Some(TIP_URL));
    let var_at = pos2(info.map_or(x + 70.0, |r| r.center().x + 24.0), top + 177.5);
    if variable_button(ui, var_at, Id::new("supabase-url-var")) { open_panel(p, v, Field::Url, var_at.y - 60.0); }
    let url_rect = Rect::from_min_size(pos2(x, top + 194.5), vec2(half, 32.0));
    let shown = |p: &Project, v: &View, target: Field| match v.panel.as_ref().filter(|pn| pn.target == target) {
        Some(pn) => pn.editing.clone().or_else(|| pn.before.clone()),
        None => variable(p, target),
    };
    if let Some(var) = shown(p, v, Field::Url) {
        bound_field(p, ui, v, url_rect, &var, Field::Url);
    } else {
        let key = connection(p, &supabase::URL);
        let hint = if key.is_set(p) { "" } else { "Unset" };
        let saved = key.or(p, "");
        let e = kit::field_with(ui, url_rect, Id::new("supabase-url"), &saved, hint, kit::any, Border::Normal, FieldOptions { clear: true, ..Default::default() });
        if e.changed { set_conn(p, &supabase::URL, e.text.trim().to_string()); }
    }
    // API key: a secret field.
    let (_, info) = kit::label_info(ui, key_x, top + 177.0, "API key", Some(TIP_KEY));
    let kvar_at = pos2(info.map_or(key_x + 70.0, |r| r.center().x + 24.0), top + 177.5);
    if variable_button(ui, kvar_at, Id::new("supabase-key-var")) { open_panel(p, v, Field::AnonKey, kvar_at.y - 60.0); }
    let key_rect = Rect::from_min_size(pos2(key_x, top + 194.5), vec2(half, 32.0));
    let key_text = if let Some(var) = shown(p, v, Field::AnonKey) {
        bound_field(p, ui, v, key_rect, &var, Field::AnonKey);
        api_key(p)
    } else {
        let kkey = connection(p, &supabase::ANON_KEY);
        let hint = if kkey.is_set(p) { "" } else { "Unset" };
        let saved = kkey.or(p, "");
        let e = kit::field_with(ui, key_rect, Id::new("supabase-key"), &saved, hint, kit::any, Border::Normal, FieldOptions { secret: true, ..Default::default() });
        if e.changed { set_conn(p, &supabase::ANON_KEY, e.text.trim().to_string()); }
        e.text
    };
    // Get schema: once both are given.
    let ready = !api_url(p).is_empty() && !api_key(p).is_empty();
    let b = Rect::from_min_size(pos2(x, top + 250.5), vec2(126.0, 32.0));
    let fetching = v.fetching.is_some() || v.dialog.is_some();
    let resp = if fetching {
        let r = kit::accent_button(ui, Rect::from_min_size(b.min, vec2(150.0, 32.0)), glyph::LOADER, "Getting schema…", Id::new("supabase-get-schema"), false, body(BODY));
        ui.ctx().request_repaint();
        r
    } else {
        kit::accent_button(ui, b, glyph::DOWNLOAD, "Get schema", Id::new("supabase-get-schema"), ready, body(BODY))
    };
    if !ready { kit::tip_below(ui, Id::new("supabase-schema-tip"), resp.rect, TIP_SCHEMA); }
    if ready && !fetching && resp.clicked() { v.dialog = Some(Dialog::new()); }
    // Stored key: what the key is, and the warning of a secret or legacy one.
    let key = key_text.trim().to_string();
    if key.is_empty() { kit::goto(ui, top + 305.5); return; }
    let kind = key_kind(&key);
    let cy = top + 310.5;
    text(ui, pos2(x, cy), Align2::LEFT_CENTER, "Stored key", body(BODY), MUTED);
    let pill = pill(ui, x + 74.0, cy, kind.label(), kind.color());
    text(ui, pos2(pill.right() + 10.0, cy + 1.0), Align2::LEFT_CENTER, &masked(&key), body(NOTE), MUTED);
    let pill_id = Id::new("supabase-pill");
    let _ = ui.interact(pill, pill_id, Sense::hover());
    let warning = if kind.secret() { Some((SECRET_WARNING, false)) } else if kind == KeyKind::LegacyAnon { Some((LEGACY_WARNING, true)) } else { None };
    let Some((message, legacy)) = warning else { kit::goto(ui, top + 344.5); return; };
    let box_top = top + 334.0;
    let wrap = if legacy { right - (x + 39.0) - 82.0 } else { right - (x + 39.0) - 20.0 };
    let mut job = egui::text::LayoutJob::single_section(message.to_string(), egui::TextFormat { font_id: body(BODY), color: TEXT, line_height: Some(19.5), ..Default::default() });
    job.wrap.max_width = wrap;
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let rect = Rect::from_min_max(pos2(x, box_top), pos2(right, box_top + galley.size().y + 20.0));
    let (fill, edge, g, color) = if legacy {
        (kit::AMBER_FILL, kit::AMBER_EDGE, glyph::TRIANGLE_ALERT, kit::AMBER)
    } else {
        (kit::RED_FILL, kit::RED_EDGE, glyph::CIRCLE_ALERT, Color32::from_rgb(0xE0, 0x5A, 0x48))
    };
    ui.painter().rect(rect, 6, fill, Stroke::new(1.0, edge), StrokeKind::Inside);
    text(ui, pos2(x + 19.5, rect.top() + 19.5), Align2::CENTER_CENTER, &g.to_string(), lucide(13.0), color);
    ui.painter().galley(pos2(x + 39.0, rect.top() + 10.0), galley, TEXT);
    if legacy {
        let l = text(ui, pos2(right - 11.0, rect.top() + 19.5), Align2::RIGHT_CENTER, "Learn more", semibold(BODY), kit::AMBER);
        let resp = ui.interact(l.expand(2.0), Id::new("supabase-learn-more"), Sense::click());
        if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        if resp.clicked() { ui.ctx().open_url(egui::OpenUrl::new_tab(LEARN_MORE)); }
    }
    kit::goto(ui, rect.bottom() + 24.0);
}

/// A field set from a variable: its type, its name in orange, the pencil that opens it.
fn bound_field(p: &Project, ui: &mut Ui, v: &mut View, rect: Rect, var: &UrlVariable, target: Field) {
    kit::field_frame(ui, rect, false, Border::Normal);
    text(ui, pos2(rect.left() + 17.0, rect.center().y), Align2::CENTER_CENTER, &glyph::TYPE.to_string(), lucide(12.5), MUTED);
    text(ui, pos2(rect.left() + 33.5, rect.center().y), Align2::LEFT_CENTER, &var.describe(), semibold(BODY), VARIABLE_ORANGE);
    let pencil = pos2(rect.right() - 27.0, rect.center().y);
    let r = Rect::from_center_size(pencil, vec2(20.0, 20.0));
    let resp = ui.interact(r, Id::new(("supabase-pencil", target.key().name())), Sense::click());
    if resp.hovered() { ui.painter().rect_filled(r, 4, MENU_HIGHLIGHT); ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    text(ui, pencil, Align2::CENTER_CENTER, &glyph::PENCIL.to_string(), lucide(12.5), if resp.hovered() { TEXT } else { MUTED });
    if resp.clicked() {
        open_panel(p, v, target, pencil.y - 65.0);
        if let Some(pn) = &mut v.panel { pn.editing = Some(var.clone()); }
    }
}

/// The key's pill: its kind in its colour, a thin edge of it, left at `x`.
fn pill(ui: &Ui, x: f32, cy: f32, label: &str, color: Color32) -> Rect {
    let galley = ui.painter().layout_no_wrap(label.to_string(), body(NOTE), color);
    let rect = Rect::from_min_size(pos2(x, cy - 10.0), vec2(galley.size().x + 16.0, 20.0));
    ui.painter().rect(rect, 10, color.gamma_multiply(0.08), Stroke::new(1.0, color.gamma_multiply(0.45)), StrokeKind::Inside);
    ui.painter().galley(pos2(rect.left() + 8.0, cy - galley.size().y / 2.0), galley, color);
    rect
}

/// The orange « Set from variable » button (its tooltip under it); clicked.
fn variable_button(ui: &mut Ui, at: egui::Pos2, id: Id) -> bool {
    let r = Rect::from_center_size(at, vec2(18.0, 18.0));
    let resp = ui.interact(r, id, Sense::click());
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    ui.painter().text(at, Align2::CENTER_CENTER, "\u{e986}", egui::FontId::new(13.0, egui::FontFamily::Name("flutterflow-icons".into())), VARIABLE_ORANGE);
    // Its tooltip opens a little lower than under the glyph (over the field), as the original's.
    kit::tip_below(ui, id.with("tip"), r.translate(vec2(0.0, 10.0)), "Set from variable");
    resp.clicked()
}

fn open_panel(p: &Project, v: &mut View, target: Field, top: f32) {
    v.panel = Some(Panel { target, top, before: variable(p, target), ..Default::default() });
}

/// The tables the schema gave (shown once fetched): their names and fields, as the original lists a connected
/// project's.
fn tables(p: &mut Project, ui: &mut Ui, _card: Rect, x: f32) {
    let list: Vec<_> = p.data_types.iter().filter(|t| t.folder == "Supabase").cloned().collect();
    if list.is_empty() { return; }
    space(ui, 16.0);
    let right = x + crate::setup_kit::flow::WIDE;
    kit::fold_card(ui, Id::new("supabase-tables"), x, right, "Supabase Tables", Some("Below are your tables from Supabase."), |ui, top| {
        let mut y = top + 82.0;
        for t in &list {
            text(ui, pos2(x + 24.0, y), Align2::LEFT_CENTER, &t.name, semibold(BODY), TEXT);
            let fields: Vec<String> = t.fields.iter().map(|f| format!("{} ({}{})", f.name, f.ty.label(), if f.is_list { "[]" } else { "" })).collect();
            let s = fields.join(", ");
            let h = kit::paragraph(ui, pos2(x + 200.0, y - 9.0), &s, body(BODY), MUTED, right - x - 224.0, 18.0).height();
            y += h.max(18.0) + 14.0;
        }
        let clear = Rect::from_min_size(pos2(x + 24.0, y), vec2(120.0, 32.0));
        if kit::button(ui, clear, glyph::TRASH, "Clear schema", Id::new("supabase-clear-schema")) {
            ui.ctx().data_mut(|d| d.insert_temp(Id::new(CLEAR_SCHEMA_DIALOG), true));
        }
        kit::goto(ui, y + 56.0);
    });
}

// ------------------------------------------------------------------------------------------------ the panel

const PANEL_LEFT: f32 = 100.5;
const PANEL_W: f32 = 308.0;
const PANEL_H: f32 = 478.0;

fn panel(p: &mut Project, ctx: &egui::Context, v: &mut View) {
    let Some(mut pn) = v.panel.take() else { return };
    let rect = Rect::from_min_size(pos2(PANEL_LEFT, pn.top), vec2(PANEL_W, PANEL_H));
    let mut close = false;
    let mut apply: Option<Option<UrlVariable>> = None;
    egui::Area::new(Id::new("supabase-variable-panel")).order(egui::Order::Foreground).fixed_pos(rect.min).show(ctx, |ui| {
        ui.allocate_rect(rect, Sense::click());
        let pt = ui.painter();
        pt.add(egui::epaint::Shadow { offset: [0, 4], blur: 16, spread: 0, color: Color32::from_black_alpha(110) }.as_shape(rect, 10));
        pt.rect(rect, 10, PANEL, Stroke::new(1.0, TIP_BORDER), StrokeKind::Inside);
        let x = rect.left() + 11.5;
        let right = rect.right() - 11.5;
        if let Some(var) = pn.editing.as_mut() {
            // The Combine Text: its header, its texts, its default value, its footer.
            text(ui, pos2(x, rect.top() + 20.0), Align2::LEFT_CENTER, "Set Variable", body(NOTE), MUTED);
            text(ui, pos2(x, rect.top() + 41.0), Align2::LEFT_CENTER, "Type: String", semibold(BODY), TEXT);
            rule(ui, rect, rect.top() + 62.0);
            text(ui, pos2(x, rect.top() + 86.0), Align2::LEFT_CENTER, "Variable", body(NOTE), MUTED);
            text(ui, pos2(x, rect.top() + 111.0), Align2::LEFT_CENTER, "Combine Text", semibold(BODY), TEXT);
            let preview = format!("\"{}\"", var.value());
            text(ui, pos2(x, rect.top() + 133.0), Align2::LEFT_CENTER, &preview, body(NOTE), VARIABLE_ORANGE);
            let pencil = pos2(rect.left() + 260.0, rect.top() + 86.0);
            if icon(ui, pencil, glyph::PENCIL, Id::new("supabase-var-pencil"), Some("Change variable"), false) {
                // Back to the sources: another variable may replace this one.
                pn.editing = None;
                return;
            }
            let dots = pos2(rect.left() + 286.0, rect.top() + 86.0);
            if icon(ui, dots, glyph::ELLIPSIS_VERTICAL, Id::new("supabase-var-menu"), None, false) { pn.menu = !pn.menu; }
            rule(ui, rect, rect.top() + 154.0);
            // The scrolling middle.
            let body_rect = Rect::from_min_max(pos2(rect.left() + 1.0, rect.top() + 155.0), pos2(rect.right() - 1.0, rect.bottom() - 57.0));
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(body_rect).layout(egui::Layout::top_down(egui::Align::Min)));
            let mut remove_text = None;
            egui::ScrollArea::vertical().id_salt("supabase-var-scroll").auto_shrink([false, false]).show(&mut child, |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                let top = ui.cursor().top();
                ui.set_width(body_rect.width());
                text(ui, pos2(x, top + 20.0), Align2::LEFT_CENTER, "Combine Text", semibold(BODY), TEXT);
                let mut y = top + 47.0;
                for i in 0..var.texts.len() {
                    let l = text(ui, pos2(x + 26.0, y), Align2::LEFT_CENTER, &format!("Text {}", i + 1), body(BODY), MUTED);
                    let vb = pos2(l.right() + 13.0, y + 0.5);
                    let _ = variable_button(ui, vb, Id::new(("supabase-text-var", i)));
                    if icon(ui, pos2(rect.left() + 286.0, y), glyph::TRASH, Id::new(("supabase-text-trash", i)), Some("Remove text"), true) { remove_text = Some(i); }
                    text(ui, pos2(x + 13.0, y + 29.0), Align2::CENTER_CENTER, &glyph::GRIP_VERTICAL.to_string(), lucide(12.0), MUTED);
                    let f = Rect::from_min_size(pos2(x + 36.0, y + 17.0), vec2(right - x - 38.0, 31.0));
                    let e = kit::field_with(ui, f, Id::new(("supabase-text", i)), &var.texts[i], "", kit::any, Border::Normal, FieldOptions::default());
                    if e.changed { var.texts[i] = e.text; }
                    y += 76.0;
                }
                let add = Rect::from_min_size(pos2(x + 2.0, y + 1.0), vec2(106.0, 30.0));
                if kit::button(ui, add, glyph::PLUS, "Add Text", Id::new("supabase-add-text")) { var.texts.push(String::new()); }
                y += 52.0;
                ui.painter().hline(rect.x_range(), y, Stroke::new(1.0, RULE));
                text(ui, pos2(x, y + 29.0), Align2::LEFT_CENTER, "Default Variable Value", body(BODY), Color32::from_rgb(0xD6, 0xDA, 0xDF));
                let f = Rect::from_min_size(pos2(x + 2.0, y + 45.0), vec2(right - x - 2.0, 30.0));
                let e = kit::field_with(ui, f, Id::new("supabase-var-default"), &var.default, "", kit::any, Border::Normal, FieldOptions { clear: true, clear_always: true, ..Default::default() });
                if e.changed { var.default = e.text; }
                kit::goto(ui, y + 92.0);
            });
            if let Some(i) = remove_text { var.texts.remove(i); }
            // The footer.
            rule(ui, rect, rect.bottom() - 56.0);
            if icon(ui, pos2(rect.left() + 29.5, rect.bottom() - 27.0), glyph::TRASH, Id::new("supabase-var-remove"), Some("Remove variable"), true) { apply = Some(None); }
            let cancel = Rect::from_min_max(pos2(rect.left() + 125.5, rect.bottom() - 42.0), pos2(rect.left() + 199.5, rect.bottom() - 12.0));
            if crate::setup_kit::secondary(ui, cancel, "Cancel", "supabase-var-cancel").clicked() { apply = Some(pn.before.clone()); }
            let confirm = Rect::from_min_max(pos2(rect.left() + 209.5, rect.bottom() - 42.0), pos2(rect.left() + 288.5, rect.bottom() - 12.0));
            if kit::accent_button(ui, confirm, '\0', "Confirm", Id::new("supabase-var-confirm"), true, body(BODY)).clicked() { apply = Some(Some(var.clone())); }
        } else {
            // The sources: the search, Combine Text, the constants.
            text(ui, pos2(x, rect.top() + 21.0), Align2::LEFT_CENTER, "Set Variable", semibold(BODY), TEXT);
            text(ui, pos2(x, rect.top() + 42.0), Align2::LEFT_CENTER, "Type: String", body(NOTE), MUTED);
            if icon(ui, pos2(rect.left() + 290.5, rect.top() + 23.0), glyph::X, Id::new("supabase-var-close"), None, false) { apply = Some(pn.before.clone()); }
            let f = Rect::from_min_max(pos2(x, rect.top() + 62.0), pos2(right, rect.top() + 92.0));
            kit::field_frame(ui, f, true, Border::Normal);
            text(ui, pos2(f.left() + 13.0, f.center().y), Align2::CENTER_CENTER, &glyph::SEARCH.to_string(), lucide(12.5), TEXT);
            let sid = Id::new("supabase-var-search");
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(pos2(f.left() + 28.0, f.top()), f.max)).layout(egui::Layout::left_to_right(egui::Align::Center)));
            child.add_sized(vec2(f.width() - 30.0, f.height()), egui::TextEdit::singleline(&mut pn.query).id(sid).frame(false).vertical_align(egui::Align::Center)
                .font(body(BODY)).text_color(TEXT).hint_text(egui::RichText::new("Search variables").color(MUTED).font(body(BODY))));
            if !ui.memory(|m| m.focused().is_some()) { ui.memory_mut(|m| m.request_focus(sid)); }
            rule(ui, rect, rect.top() + 105.0);
            let list_rect = Rect::from_min_max(pos2(rect.left() + 1.0, rect.top() + 106.0), pos2(rect.right() - 1.0, rect.bottom() - 4.0));
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(list_rect).layout(egui::Layout::top_down(egui::Align::Min)));
            let q = pn.query.trim().to_lowercase();
            let matches = |s: &str| q.is_empty() || s.to_lowercase().contains(&q);
            egui::ScrollArea::vertical().id_salt("supabase-var-sources").auto_shrink([false, false]).show(&mut child, |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                ui.set_width(list_rect.width());
                let top = ui.cursor().top();
                caps(ui, x, top + 21.5, "SOURCE");
                let mut y = top + 49.0;
                if matches("Combine Text") {
                    if source_row(ui, rect, y, x + 8.0, glyph::TYPE, "Combine Text", None, Id::new("supabase-src-combine")) { pn.editing = Some(UrlVariable::combine()); }
                    y += 32.0;
                }
                let any_constant = CONSTANTS.iter().any(|(n, _)| matches(n));
                if matches("Constants") || any_constant {
                    let chevron = if pn.constants_open || !q.is_empty() { glyph::CHEVRON_DOWN } else { glyph::CHEVRON_RIGHT };
                    if source_row(ui, rect, y, x + 8.0, glyph::LOCK, "Constants", Some(chevron), Id::new("supabase-src-constants")) { pn.constants_open = !pn.constants_open; }
                    y += 32.0;
                    if pn.constants_open || !q.is_empty() {
                        for (name, g) in CONSTANTS {
                            if !matches(name) && !matches("Constants") { continue; }
                            if source_row(ui, rect, y, x + 34.0, *g, name, None, Id::new(("supabase-src-const", *name))) { apply = Some(Some(UrlVariable::constant(name))); }
                            y += 32.0;
                        }
                    }
                }
                if y == top + 49.0 { text(ui, pos2(x, y), Align2::LEFT_CENTER, "No results found", body(BODY), MUTED); y += 32.0; }
                kit::goto(ui, y);
            });
        }
    });
    if apply.is_none() && pn.editing.is_some() && pn.menu {
        let menu = Rect::from_min_size(pos2(rect.left() + 276.5, rect.top() + 102.0), vec2(238.0, 83.0));
        egui::Area::new(Id::new("supabase-var-menu-popup")).order(egui::Order::Tooltip).fixed_pos(menu.min).show(ctx, |ui| {
            ui.allocate_rect(menu, Sense::click());
            ui.painter().rect(menu, 8, PANEL, Stroke::new(1.0, TIP_BORDER), StrokeKind::Inside);
            if menu_row(ui, menu, menu.top() + 21.5, glyph::COPY, "Copy Variable", TEXT, Id::new("supabase-copy-var")) {
                if let Some(var) = &pn.editing { ctx.copy_text(serde_json::to_string(var).unwrap_or_default()); }
                pn.menu = false;
            }
            ui.painter().hline(menu.x_range(), menu.top() + 42.5, Stroke::new(1.0, RULE));
            if menu_row(ui, menu, menu.top() + 63.0, glyph::TRASH, "Remove Variable", ERROR_TEXT, Id::new("supabase-remove-var")) { apply = Some(None); }
        });
        if ctx.input(|i| i.pointer.any_pressed()) && !ctx.input(|i| i.pointer.interact_pos()).is_some_and(|p| menu.contains(p) || Rect::from_center_size(pos2(rect.left() + 286.0, rect.top() + 86.0), vec2(20.0, 20.0)).contains(p)) {
            pn.menu = false;
        }
    }
    // A click outside the panel or Escape: as Cancel.
    let outside = ctx.input(|i| i.pointer.any_pressed()) && !ctx.input(|i| i.pointer.interact_pos()).is_some_and(|p| rect.contains(p) || (pn.menu && Rect::from_min_size(pos2(rect.left() + 276.5, rect.top() + 102.0), vec2(238.0, 83.0)).contains(p)));
    if apply.is_none() && (outside || ctx.input(|i| i.key_pressed(Key::Escape))) && !close { apply = Some(pn.before.clone()); }
    match apply {
        Some(value) => {
            let vkey = pn.target.variable();
            match value {
                Some(var) => { set_conn(p, &vkey, serde_json::to_string(&var).unwrap_or_default()); }
                None => {
                    let key = connection(p, &vkey);
                    key.clear(p);
                    // Removed, the field is empty (not « Unset »), as the original shows it.
                    if pn.before.is_some() || pn.editing.is_some() { set_conn(p, &pn.target.key(), String::new()); }
                }
            }
            close = true;
        }
        None => {}
    }
    if !close { v.panel = Some(pn); }
}

fn rule(ui: &Ui, rect: Rect, y: f32) {
    ui.painter().hline(rect.x_range(), y, Stroke::new(1.0, RULE));
}

/// An icon button (its tooltip under it); clicked. `danger`: red while hovered (the trash).
fn icon(ui: &mut Ui, at: egui::Pos2, g: char, id: Id, tooltip: Option<&str>, danger: bool) -> bool {
    let r = Rect::from_center_size(at, vec2(22.0, 22.0));
    let resp = ui.interact(r, id, Sense::click());
    let hovered = resp.hovered();
    if hovered {
        ui.painter().rect_filled(r, 4, if danger { Color32::from_rgb(0x3A, 0x22, 0x24) } else { MENU_HIGHLIGHT });
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let color = if hovered && danger { ERROR_TEXT } else if hovered { TEXT } else { MUTED };
    text(ui, at, Align2::CENTER_CENTER, &g.to_string(), lucide(13.0), color);
    if let Some(t) = tooltip { kit::tip_below(ui, id.with("tip"), r, t); }
    resp.clicked()
}

fn caps(ui: &Ui, x: f32, cy: f32, s: &str) {
    let mut job = egui::text::LayoutJob::default();
    job.append(s, 0.0, egui::TextFormat { font_id: semibold(11.0), color: MUTED, extra_letter_spacing: 0.8, ..Default::default() });
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    ui.painter().galley(pos2(x, cy - galley.size().y / 2.0), galley, MUTED);
}

/// A row of the sources (32 high, lit under the pointer): its glyph at `gx`, its name after it, a chevron.
#[allow(clippy::too_many_arguments)]
fn source_row(ui: &mut Ui, panel: Rect, cy: f32, gx: f32, g: char, name: &str, chevron: Option<char>, id: Id) -> bool {
    let r = Rect::from_min_max(pos2(panel.left() + 4.0, cy - 15.0), pos2(panel.right() - 4.0, cy + 15.0));
    let resp = ui.interact(r, id, Sense::click());
    if resp.hovered() { ui.painter().rect_filled(r, 6, MENU_HIGHLIGHT); ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    text(ui, pos2(gx, cy), Align2::CENTER_CENTER, &g.to_string(), lucide(13.0), MUTED);
    text(ui, pos2(gx + 18.0, cy), Align2::LEFT_CENTER, name, body(BODY), TEXT);
    if let Some(c) = chevron { text(ui, pos2(panel.right() - 18.0, cy), Align2::CENTER_CENTER, &c.to_string(), lucide(13.0), MUTED); }
    resp.clicked()
}

fn menu_row(ui: &mut Ui, menu: Rect, cy: f32, g: char, name: &str, color: Color32, id: Id) -> bool {
    let r = Rect::from_min_max(pos2(menu.left() + 4.0, cy - 16.0), pos2(menu.right() - 4.0, cy + 16.0));
    let resp = ui.interact(r, id, Sense::click());
    if resp.hovered() { ui.painter().rect_filled(r, 6, MENU_HIGHLIGHT); ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    text(ui, pos2(menu.left() + 20.0, cy), Align2::CENTER_CENTER, &g.to_string(), lucide(13.0), color);
    text(ui, pos2(menu.left() + 36.0, cy), Align2::LEFT_CENTER, name, body(BODY), color);
    resp.clicked()
}

// ------------------------------------------------------------------------------------------------ the dialog

fn dialog(app: &mut FlowApp, ctx: &egui::Context, v: &mut View) {
    let Some(mut d) = v.dialog.take() else { return };
    let dimmed = kit::dim(ctx, "supabase-dialog-dim");
    let screen = ctx.content_rect();
    let h: f32 = if let Some(e) = d.error { 286.0 + if e.len() > 60 { 36.0 } else { 18.0 } } else { 286.0 };
    let rect = Rect::from_min_size(pos2((screen.center().x - 218.0).round(), (502.5 - h / 2.0).round()), vec2(436.0, h));
    let mut close = dimmed || ctx.input(|i| i.key_pressed(Key::Escape));
    let mut fetch = false;
    egui::Area::new(Id::new("supabase-secret-dialog")).order(egui::Order::Foreground).fixed_pos(rect.min).show(ctx, |ui| {
        ui.allocate_rect(rect, Sense::click());
        let pt = ui.painter();
        pt.add(egui::epaint::Shadow { offset: [0, 8], blur: 24, spread: 0, color: Color32::from_black_alpha(120) }.as_shape(rect, 12));
        pt.rect(rect, 12, PANEL, Stroke::new(1.0, TIP_BORDER), StrokeKind::Inside);
        let x = rect.left() + 29.0;
        text(ui, pos2(x, rect.top() + 43.5), Align2::LEFT_CENTER, "Enter secret key", semibold(18.0), TEXT);
        if icon(ui, pos2(rect.right() - 41.5, rect.top() + 43.0), glyph::X, Id::new("supabase-dialog-close"), Some("Close"), false) { close = true; }
        kit::paragraph(ui, pos2(x, rect.top() + 68.5), DIALOG_TEXT, body(BODY), MUTED, 374.0, 18.5);
        let f = Rect::from_min_size(pos2(x, rect.top() + 163.5), vec2(377.0, 33.0));
        let id = Id::new("supabase-dialog-key");
        if !ui.memory(|m| m.focused().is_some()) { ui.memory_mut(|m| m.request_focus(id)); }
        let border = if d.error.is_some() { Border::Error } else { Border::Normal };
        let shown_id = id.with("shown");
        ui.ctx().data_mut(|dd| dd.insert_temp(shown_id, d.shown));
        let e = kit::field_with(ui, f, id, &d.key, DIALOG_HINT, kit::any, border, FieldOptions { secret: true, ..Default::default() });
        d.shown = ui.ctx().data(|dd| dd.get_temp::<bool>(shown_id).unwrap_or(false));
        if e.changed { d.key = e.text.clone(); d.error = None; }
        if e.focused { ui.ctx().data_mut(|dd| dd.insert_temp(id.with("draft"), d.key.clone())); }
        let mut by = rect.top() + 225.5;
        if let Some(err) = d.error {
            let r = kit::paragraph(ui, pos2(x, f.bottom() + 9.0), err, body(NOTE), ERROR_TEXT, 377.0, 17.0);
            by += r.height() + 2.0;
        }
        let fetch_rect = Rect::from_min_size(pos2(rect.right() - 147.0, by), vec2(118.0, 31.0));
        let cancel = Rect::from_min_size(pos2(fetch_rect.left() - 84.0, by), vec2(75.0, 31.0));
        if crate::setup_kit::secondary(ui, cancel, "Cancel", "supabase-dialog-cancel").clicked() { close = true; }
        if kit::accent_button(ui, fetch_rect, '\0', "Fetch schema", Id::new("supabase-dialog-fetch"), true, body(BODY)).clicked() || e.enter_pressed(ui) { fetch = true; }
    });
    if fetch {
        let key = d.key.trim().to_string();
        match key_kind(&key) {
            _ if key.is_empty() => { d.error = Some(ENTER_KEY); }
            KeyKind::Publishable | KeyKind::LegacyAnon => { d.error = Some(PUBLISHABLE_KEY); }
            kind => {
                start_fetch(&app.project, v, key, kind, ctx);
                return;
            }
        }
    }
    if !close { v.dialog = Some(d); }
}

trait EnterPressed { fn enter_pressed(&self, ui: &Ui) -> bool; }
impl EnterPressed for kit::FieldEdit {
    fn enter_pressed(&self, ui: &Ui) -> bool { self.left && ui.input(|i| i.key_pressed(Key::Enter)) }
}

/// The schema request, in the background: the OpenAPI description of the API URL's REST endpoint, read with the
/// secret key (a new secret key goes in « apikey » only; a service_role JWT also as the bearer).
fn start_fetch(p: &Project, v: &mut View, key: String, kind: KeyKind, ctx: &egui::Context) {
    let url = api_url(p).trim_end_matches('/').to_string();
    let schema = supabase::SCHEMA.get(p);
    let job = std::sync::Arc::new(std::sync::Mutex::new(None));
    v.fetching = Some(job.clone());
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let result = fetch_schema(&url, &schema_headers(&key, kind, &schema));
        if let Ok(mut j) = job.lock() { *j = Some(result); }
        ctx.request_repaint();
    });
}

/// The request's headers: the key as « apikey » (and, a service_role JWT, as the bearer), the OpenAPI description of
/// the schema asked.
pub fn schema_headers(key: &str, kind: KeyKind, schema: &str) -> Vec<(String, String)> {
    let mut headers = vec![("apikey".to_string(), key.to_string()), ("Accept".into(), "application/openapi+json".into()), ("Accept-Profile".into(), schema.to_string())];
    if kind != KeyKind::Secret { headers.push(("Authorization".into(), format!("Bearer {key}"))); }
    headers
}

/// The answer, or the original's message when the instance can't be reached (any failure to connect, an URL that
/// isn't one); an answer that is an error says it.
pub fn fetch_schema(url: &str, headers: &[(String, String)]) -> Result<serde_json::Value, String> {
    if !(url.starts_with("https://") || url.starts_with("http://")) { return Err(UNREACHABLE.into()); }
    crate::service_request::request(&format!("{url}/rest/v1/"), headers, None).map_err(|e| {
        if e.starts_with("Could not reach") || e.starts_with("Enter an http") { UNREACHABLE.to_string() } else { e }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const JWT_ANON: &str = "eyJhbGciOiJIUzI1NiJ9.eyJyb2xlIjoiYW5vbiJ9.fake";
    const JWT_SERVICE: &str = "eyJhbGciOiJIUzI1NiJ9.eyJyb2xlIjoic2VydmljZV9yb2xlIn0.fake";

    #[test]
    fn keys_are_named_from_their_prefix() {
        assert_eq!(key_kind("fake-key"), KeyKind::Unrecognised);
        assert_eq!(key_kind("eyJfake"), KeyKind::Unrecognised);
        assert_eq!(key_kind("sb_publishable_fake"), KeyKind::Publishable);
        assert_eq!(key_kind("sb_secret_fake"), KeyKind::Secret);
        assert_eq!(key_kind(JWT_ANON), KeyKind::LegacyAnon);
        assert_eq!(key_kind(JWT_SERVICE), KeyKind::LegacyServiceRole);
        assert_eq!(masked("sb_publishable_fake"), "sb_publishable_••••fake");
        assert_eq!(masked("sb_secret_fake"), "sb_secret_••••");
        assert_eq!(masked(JWT_ANON), "eyJ••••");
        assert_eq!(masked("fake-key"), "••••");
    }

    #[test]
    fn issues_follow_the_original() {
        let mut p = crate::model::project_from_template("Blank", "mytesta");
        assert!(issues(&p).is_empty());
        supabase::ENABLED.set(&mut p, true);
        let i: Vec<String> = issues(&p).into_iter().map(|(_, m)| m).collect();
        assert_eq!(i, ["Supabase Setup: Project uses Supabase but Project URL is not valid", "Supabase Setup: Project uses Supabase but API key is not valid"]);
        supabase::URL.set(&mut p, "pas-une-url");
        supabase::ANON_KEY.set(&mut p, "");
        assert_eq!(issues(&p).len(), 1);
        assert!(issues(&p)[0].1.ends_with("API key is not specified"));
        supabase::ANON_KEY.set(&mut p, JWT_SERVICE);
        assert!(issues(&p)[0].1.contains("secret key detected for Production"));
        supabase::ANON_KEY.set(&mut p, "sb_publishable_fake");
        assert!(issues(&p).is_empty());
        reset(&mut p);
        assert!(issues(&p).is_empty());
        assert!(!supabase::URL.is_set(&p) && !supabase::ANON_KEY.is_set(&p));
    }

    #[test]
    fn the_url_variable_gives_the_combined_text() {
        let mut p = crate::model::project_from_template("Blank", "mytesta");
        supabase::ENABLED.set(&mut p, true);
        let var = UrlVariable { source: "combine".into(), texts: vec!["https://abc".into(), ".supabase.co".into()], default: String::new(), constant: String::new() };
        supabase::URL_VARIABLE.store(&mut p, &var);
        assert_eq!(api_url(&p), "https://abc.supabase.co");
        let empty = UrlVariable { texts: vec![String::new()], default: "https://d.example".into(), ..var };
        supabase::URL_VARIABLE.store(&mut p, &empty);
        assert_eq!(api_url(&p), "https://d.example");
        assert_eq!(UrlVariable::constant("Empty String").value(), "");
    }

    #[test]
    fn an_unreachable_instance_gives_the_original_message() {
        assert_eq!(fetch_schema("pas-une-url", &[]).unwrap_err(), UNREACHABLE);
        assert_eq!(fetch_schema("https://fake-test.invalid", &[]).unwrap_err(), UNREACHABLE);
    }

    /// Get schema with a secret key reads a real instance (a local server here) and imports its tables.
    #[test]
    fn the_schema_of_a_real_instance_is_imported() {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream.set_read_timeout(Some(std::time::Duration::from_secs(30))).unwrap();
            let mut buffer = [0; 8192];
            let mut length = 0;
            while !buffer[..length].windows(4).any(|w| w == b"\r\n\r\n") && length < buffer.len() {
                let read = stream.read(&mut buffer[length..]).unwrap();
                if read == 0 { break; }
                length += read;
            }
            let headers = String::from_utf8_lossy(&buffer[..length]).to_lowercase();
            assert!(headers.starts_with("get /rest/v1/ "));
            assert!(headers.contains("apikey: sb_secret_abc"));
            assert!(!headers.contains("authorization:"));
            let body = serde_json::json!({"definitions":{"profiles":{"properties":{
                "created_at":{"type":"string","format":"timestamptz"},
                "scores":{"type":"array","items":{"type":"integer"}}
            }}}}).to_string();
            write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: application/openapi+json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body).unwrap();
        });
        let schema = fetch_schema(&format!("http://{address}"), &schema_headers("sb_secret_abc", KeyKind::Secret, "public")).unwrap();
        server.join().unwrap();
        let mut p = crate::model::project_from_template("Blank", "mytesta");
        assert_eq!(crate::supabase_backend::apply_schema(&mut p, &schema).unwrap(), 1);
        let fields = &p.data_types.iter().find(|t| t.folder == "Supabase" && t.name == "profiles").unwrap().fields;
        assert_eq!(fields.iter().find(|f| f.name == "created_at").unwrap().ty, crate::model::VarType::DateTime);
        assert!(fields.iter().find(|f| f.name == "scores").unwrap().is_list);
        assert!(schema_headers("eyJ.x.y", KeyKind::LegacyServiceRole, "public").iter().any(|(k, _)| k == "Authorization"));
    }
}

pub(crate) const CLEAR_SCHEMA_DIALOG: &str = "supabase-clear-schema-dialog";

pub(crate) fn clear_schema_dialog(p: &mut Project, ctx: &egui::Context) {
    let id = egui::Id::new(CLEAR_SCHEMA_DIALOG);
    if !ctx.data_mut(|d| d.get_temp::<bool>(id).unwrap_or(false)) {
        return;
    }
    let mut close = false;
    let response = egui::Modal::new(id.with("modal")).show(ctx, |ui| {
        ui.set_width(420.0_f32.min(ctx.content_rect().width() - 60.0));
        ui.label(egui::RichText::new("Clear the schema?").font(crate::settings_ui::bold(15.0)).color(crate::app::TEXT));
        ui.add_space(12.0);
        crate::settings_ui::note(ui, "Removes the imported tables from this project. Your Supabase project is unchanged.");
        ui.add_space(18.0);
        ui.horizontal(|ui| {
            if ui.button("Cancel").clicked() {
                close = true;
            }
            if crate::settings_ui::primary(ui, None, "Clear schema").clicked() {
                p.data_types.retain(|t| t.folder != "Supabase");
                supabase::SCHEMA_JSON.clear(p);
                close = true;
            }
        });
    });
    if close || response.should_close() {
        ctx.data_mut(|d| d.remove::<bool>(id));
    }
}
