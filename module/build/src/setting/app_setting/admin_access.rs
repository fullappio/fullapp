use crate::core::model::Project;
use crate::setting::integration::admin::{self, Conn, Emulators, Kind, ServiceAccount};
use crate::setting::project_setup::firebase::connect as gc;
use egui::{pos2, vec2, Id, Rect, Sense, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use fullapp_ui::control::{self as kit, icon};
use std::collections::BTreeMap;
use std::sync::Mutex;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Slot { FirebaseGoogle, FirebaseServiceAccount, SupabaseSecretKey, SupabaseAccessToken, AppwriteApiKey,
    /// Les jetons de la connexion « Se connecter avec Supabase » (JSON), hors de la liste des champs.
    SupabaseOAuth }

impl Slot {
    fn tag(self) -> &'static str {
        match self {
            Slot::FirebaseGoogle => "firebase-google",
            Slot::FirebaseServiceAccount => "firebase-service-account",
            Slot::SupabaseSecretKey => "supabase-secret-key",
            Slot::SupabaseAccessToken => "supabase-access-token",
            Slot::AppwriteApiKey => "appwrite-api-key",
            Slot::SupabaseOAuth => "supabase-oauth",
        }
    }

    pub fn kind(self) -> Kind {
        match self { Slot::FirebaseGoogle | Slot::FirebaseServiceAccount => Kind::Firebase, Slot::SupabaseSecretKey | Slot::SupabaseAccessToken | Slot::SupabaseOAuth => Kind::Supabase, Slot::AppwriteApiKey => Kind::Appwrite }
    }

    pub fn of(kind: Kind) -> &'static [Slot] {
        match kind {
            Kind::Firebase => &[Slot::FirebaseGoogle, Slot::FirebaseServiceAccount],
            Kind::Supabase => &[Slot::SupabaseSecretKey, Slot::SupabaseAccessToken],
            Kind::Appwrite => &[Slot::AppwriteApiKey],
            Kind::Sqlite => &[],
        }
    }

    fn label(self) -> String {
        match self {
            Slot::FirebaseGoogle => t!("build-backend-admin-google"),
            Slot::FirebaseServiceAccount => t!("build-backend-admin-service-account"),
            Slot::SupabaseSecretKey => t!("build-backend-admin-secret-key"),
            Slot::SupabaseAccessToken => t!("build-backend-admin-access-token"),
            Slot::AppwriteApiKey => t!("build-backend-admin-api-key"),
            Slot::SupabaseOAuth => t!("build-backend-admin-supabase-account"),
        }
    }

    fn hint(self) -> &'static str {
        match self {
            Slot::FirebaseGoogle | Slot::FirebaseServiceAccount => "",
            Slot::SupabaseSecretKey => "sb_secret_… or service_role key",
            Slot::SupabaseAccessToken => "sbp_…",
            Slot::AppwriteApiKey => "standard_…",
            Slot::SupabaseOAuth => "",
        }
    }
}

pub fn name(p: &Project, slot: Slot) -> Option<String> {
    admin::identity(p, slot.kind()).map(|id| format!("backend:{}:{id}", slot.tag()))
}

#[cfg(test)]
static MEMORY: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());

#[cfg(test)]
fn kept(name: &str) -> Option<String> { MEMORY.lock().unwrap().get(name).cloned() }

#[cfg(test)]
fn keep(name: &str, value: &str) -> Result<(), String> { MEMORY.lock().unwrap().insert(name.to_string(), value.to_string()); Ok(()) }

#[cfg(test)]
fn forget(name: &str) { MEMORY.lock().unwrap().remove(name); }

#[cfg(not(test))]
fn vault(name: &str) -> fullapp_account::Vault { fullapp_account::Vault::secret(name, &crate::brand::data_dir()) }

#[cfg(not(test))]
static CACHE: Mutex<BTreeMap<String, Option<String>>> = Mutex::new(BTreeMap::new());

#[cfg(not(test))]
fn kept(name: &str) -> Option<String> {
    if let Some(v) = CACHE.lock().unwrap().get(name) { return v.clone(); }
    let v = vault(name).load();
    CACHE.lock().unwrap().insert(name.to_string(), v.clone());
    v
}

#[cfg(not(test))]
fn keep(name: &str, value: &str) -> Result<(), String> {
    vault(name).store(value).map_err(|e| e.to_string())?;
    CACHE.lock().unwrap().insert(name.to_string(), Some(value.to_string()));
    Ok(())
}

#[cfg(not(test))]
fn forget(name: &str) {
    vault(name).clear();
    CACHE.lock().unwrap().insert(name.to_string(), None);
}

pub fn load(p: &Project, slot: Slot) -> Option<String> { kept(&name(p, slot)?) }

pub fn store(p: &Project, slot: Slot, value: &str) -> Result<(), String> {
    let name = name(p, slot).ok_or_else(|| t!("build-backend-admin-identity-first"))?;
    let value = value.trim();
    if value.is_empty() { return Err(t!("build-backend-admin-empty")); }
    if slot == Slot::FirebaseServiceAccount { ServiceAccount::parse(value)?; }
    if slot == Slot::FirebaseGoogle && gc::parse_stored(value).is_none() { return Err(t!("build-backend-admin-empty")); }
    keep(&name, value)?;
    crate::editor::data::backend::refresh();
    Ok(())
}

/// Garde un compte de service Firebase : l'ID du projet est pris au JSON
/// quand il n'est pas encore réglé (il nomme le secret dans le trousseau).
pub fn store_service_account(p: &mut Project, text: &str) -> Result<(), String> {
    let account = ServiceAccount::parse(text.trim())?;
    if crate::core::project_setting::firebase::PROJECT_ID.is_blank(p) && !account.project.trim().is_empty() {
        crate::core::project_setting::firebase::PROJECT_ID.set(p, account.project.trim());
    }
    store(p, Slot::FirebaseServiceAccount, text)
}

/// La connexion Google gardée pour ce projet : son jeton de rafraîchissement
/// et l'adresse du compte.
pub fn google(p: &Project) -> Option<(String, String)> { load(p, Slot::FirebaseGoogle).and_then(|text| gc::parse_stored(&text)) }

pub fn clear(p: &Project, slot: Slot) {
    if let Some(name) = name(p, slot) { forget(&name); }
    crate::editor::data::backend::refresh();
}

// Secrets follow their backend. They are kept under the backend's identity (endpoint and project of Appwrite, URL of
// Supabase, project ID of Firebase): when that identity changes, the secrets move to the new one instead of being lost.
// - `follow_identity(p, kind, from)` moves the secrets kept under the identity `from` to the project's current one;
// - `keeping_secrets(p, |p| …)` runs a change of the settings and moves the secrets of every backend it re-identified
//   (for code that sets an endpoint, a URL or a project ID, e.g. after an OAuth connection);
// - `track(scope, p)`, called once per frame by Settings › Backend and the Backend tab, does the same for what is typed in
//   the fields, even when a field is emptied then filled again.

/// Moves the admin secrets of `kind` kept under the identity `from` to the current identity of `p`. Nothing moves when
/// the identity didn't change, has no secret, or the new identity already has its own. Returns whether one moved.
pub fn follow_identity(p: &Project, kind: Kind, from: &str) -> bool {
    let Some(to) = admin::identity(p, kind) else { return false };
    if to == from || from.trim().is_empty() { return false; }
    let mut moved = false;
    for slot in Slot::of(kind) {
        let (old, new) = (format!("backend:{}:{from}", slot.tag()), format!("backend:{}:{to}", slot.tag()));
        let Some(value) = kept(&old) else { continue };
        if kept(&new).is_some() { continue; }
        if keep(&new, &value).is_ok() {
            forget(&old);
            moved = true;
        }
    }
    if moved { crate::editor::data::backend::refresh(); }
    moved
}

/// Runs `change` on the project, then moves the secrets of every backend whose identity it changed.
pub fn keeping_secrets<R>(p: &mut Project, change: impl FnOnce(&mut Project) -> R) -> R {
    let before: Vec<(Kind, Option<String>)> = Kind::ALL.iter().map(|k| (*k, admin::identity(p, *k))).collect();
    let result = change(p);
    for (kind, from) in before {
        if let Some(from) = from { follow_identity(p, kind, &from); }
    }
    result
}

static LAST: Mutex<BTreeMap<(String, &'static str), String>> = Mutex::new(BTreeMap::new());

/// Remembers the identity of each backend of the project `scope` (its file, or its name) and moves the secrets when the
/// identity changed since the last call, even through an empty field.
pub fn track(scope: &str, p: &Project) {
    for kind in Kind::ALL {
        let Some(now) = admin::identity(p, kind) else { continue };
        let key = (scope.to_string(), kind.name());
        let last = LAST.lock().unwrap().get(&key).cloned();
        if let Some(last) = last.filter(|l| *l != now) { follow_identity(p, kind, &last); }
        LAST.lock().unwrap().insert(key, now);
    }
}

/// Les jetons OAuth Supabase gardés pour le projet branché.
pub fn supabase_tokens(p: &Project) -> Option<crate::setting::integration::supabase::connect::Tokens> {
    load(p, Slot::SupabaseOAuth).and_then(|text| crate::setting::integration::supabase::connect::Tokens::parse(&text))
}

pub fn store_supabase_tokens(p: &Project, tokens: &crate::setting::integration::supabase::connect::Tokens) -> Result<(), String> {
    store(p, Slot::SupabaseOAuth, &tokens.text())
}

/// Le jeton d'accès OAuth Supabase, rafraîchi s'il a expiré ; les nouveaux
/// jetons remplacent les anciens dans le trousseau.
fn oauth_token(api: &crate::setting::integration::supabase::connect::Api, client: Option<crate::setting::integration::supabase::connect::Client>, name: &str, tokens: &crate::setting::integration::supabase::connect::Tokens) -> Result<String, String> {
    let fresh = crate::setting::integration::supabase::connect::fresh_with(api, client, tokens)?;
    if fresh != *tokens { keep(name, &fresh.text())?; }
    Ok(fresh.access_token)
}

static TOKENS: Mutex<BTreeMap<String, (String, std::time::Instant)>> = Mutex::new(BTreeMap::new());

fn google_token(account: &ServiceAccount) -> Result<String, String> {
    if let Some((token, at)) = TOKENS.lock().unwrap().get(&account.email) {
        if at.elapsed().as_secs() < 3000 { return Ok(token.clone()); }
    }
    let token = account.token()?;
    TOKENS.lock().unwrap().insert(account.email.clone(), (token.clone(), std::time::Instant::now()));
    Ok(token)
}

pub fn connector(p: &Project, kind: Kind) -> impl FnOnce() -> Result<Conn, String> + Send + 'static {
    connector_in(p, kind, None)
}

pub fn connector_in(p: &Project, kind: Kind, base_dir: Option<&std::path::Path>) -> impl FnOnce() -> Result<Conn, String> + Send + 'static {
    connector_with_in(p, kind, gc::Client::configured(), base_dir)
}

/// Firebase : la connexion Google gardée (jeton de rafraîchissement, avec le
/// client OAuth) d'abord, sinon le compte de service ; rien avec les émulateurs.
pub fn connector_with(p: &Project, kind: Kind, client: Option<gc::Client>) -> impl FnOnce() -> Result<Conn, String> + Send + 'static {
    connector_with_in(p, kind, client, None)
}

pub fn connector_with_in(p: &Project, kind: Kind, client: Option<gc::Client>, base_dir: Option<&std::path::Path>) -> impl FnOnce() -> Result<Conn, String> + Send + 'static {
    let p = p.clone();
    let base_dir = base_dir.map(std::path::Path::to_path_buf);
    let secrets: Vec<Option<String>> = Slot::of(kind).iter().map(|s| load(&p, *s)).collect();
    let oauth = if kind == Kind::Supabase { supabase_tokens(&p).zip(name(&p, Slot::SupabaseOAuth)) } else { None };
    let emulators = if kind == Kind::Firebase { Emulators::local(&p) } else { Emulators::default() };
    move || {
        let secret = |i: usize| secrets.get(i).cloned().flatten().unwrap_or_default();
        Ok(match kind {
            Kind::Firebase => {
                let google = secrets[0].as_deref().and_then(gc::parse_stored).zip(client);
                let token = if emulators.any() {
                    String::new()
                } else if let Some(((refresh, _), client)) = google {
                    client.access_token(&refresh).map_err(|e| failure_text(&e))?
                } else if let Some(text) = secrets[1].as_deref() {
                    google_token(&ServiceAccount::parse(text)?)?
                } else {
                    String::new()
                };
                admin::firebase(&p, emulators, token)
            }
            Kind::Supabase => {
                // La connexion OAuth sert à l'API Management (Edge Functions, secrets) ; son jeton est rafraîchi s'il a expiré.
                let token = match oauth {
                    Some((tokens, name)) => {
                        use crate::setting::integration::supabase::connect;
                        oauth_token(&connect::Api::from_env(), connect::client(), &name, &tokens)?
                    }
                    None => secret(1),
                };
                admin::supabase(&p, secret(0), token)
            }
            Kind::Appwrite => admin::appwrite(&p, secret(0)),
            Kind::Sqlite => admin::sqlite(&p, base_dir.as_deref()),
        })
    }
}

/// Le texte (traduit) d'une erreur de la connexion Google.
pub fn failure_text(e: &gc::Failure) -> String {
    fullapp_i18n::tr_args(&crate::LOCALE, e.key, e.args.iter().map(|(name, value)| (*name, fullapp_i18n::Value::from(value.clone()))).collect())
}

pub fn ready(p: &Project, kind: Kind) -> bool {
    match kind {
        Kind::Firebase => Emulators::local(p).any() || load(p, Slot::FirebaseServiceAccount).is_some() || (google(p).is_some() && gc::client_configured()),
        Kind::Sqlite => true,
        _ => load(p, Slot::of(kind)[0]).is_some(),
    }
}

fn draft_id(slot: Slot) -> Id { Id::new(("backend-admin-draft", slot.tag())) }

/// The fields of the secrets of one backend without the title and the note: Appwrite shows its API key this way, in
/// its connection card.
pub fn fields(ui: &mut Ui, p: &mut Project, x: f32, width: f32, kind: Kind) {
    slots(ui, p, x, width, kind);
}

pub fn block(ui: &mut Ui, p: &mut Project, x: f32, width: f32, kind: Kind) {
    let r = kit::row(ui, 20.0);
    kit::glyph(ui, pos2(x + 7.0, r.center().y), icon::LOCK, 13.0, color(ui, Role::FormText));
    kit::text_at(ui, x + 22.0, r.center().y, &t!("build-backend-admin-title"), kit::semibold(kit::BODY), color(ui, Role::FormText));
    let note = t!("build-backend-admin-note");
    let h = kit::paragraph_height(ui, &note, kit::regular(kit::NOTE), width, 17.0);
    let r = kit::row(ui, h + 4.0);
    kit::paragraph(ui, pos2(x, r.top() + 2.0), &note, kit::regular(kit::NOTE), color(ui, Role::FormTextMuted), width, 17.0);
    if kind == Kind::Firebase && Emulators::local(p).any() {
        let r = kit::row(ui, 22.0);
        kit::glyph(ui, pos2(x + 7.0, r.center().y), icon::CIRCLE_CHECK, 13.0, color(ui, Role::SuccessMuted));
        kit::text_at(ui, x + 22.0, r.center().y, &t!("build-backend-admin-emulators"), kit::regular(kit::BODY), color(ui, Role::FormText));
    }
    slots(ui, p, x, width, kind);
}

fn slots(ui: &mut Ui, p: &mut Project, x: f32, width: f32, kind: Kind) {
    let ctx = ui.ctx().clone();
    let message_id = Id::new(("backend-admin-message", kind.name()));
    for slot in Slot::of(kind) {
        if *slot == Slot::SupabaseAccessToken && supabase_tokens(p).is_some() {
            // Connecté avec Supabase : le jeton OAuth remplace le jeton d'accès sbp_.
            kit::space(ui, 10.0);
            let r = kit::row(ui, 16.0);
            kit::label(ui, x, r.center().y, &Slot::SupabaseOAuth.label(), false);
            kit::space(ui, 4.0);
            let r = kit::row(ui, 32.0);
            kit::glyph(ui, pos2(x + 7.0, r.center().y), icon::CIRCLE_CHECK, 13.0, color(ui, Role::SuccessMuted));
            kit::text_at(ui, x + 22.0, r.center().y, &t!("build-backend-admin-supabase-oauth"), kit::regular(kit::BODY), color(ui, Role::FormText));
            continue;
        }
        if *slot == Slot::FirebaseGoogle && load(p, *slot).is_none() { continue; }
        kit::space(ui, 10.0);
        let r = kit::row(ui, 16.0);
        kit::label(ui, x, r.center().y, &slot.label(), false);
        kit::space(ui, 4.0);
        let r = kit::row(ui, 32.0);
        if let Some(saved) = load(p, *slot) {
            kit::glyph(ui, pos2(x + 7.0, r.center().y), icon::CIRCLE_CHECK, 13.0, color(ui, Role::SuccessMuted));
            let detail = match slot {
                Slot::FirebaseGoogle => gc::parse_stored(&saved).map(|(_, email)| email).filter(|e| !e.is_empty()).unwrap_or_else(|| "Google".into()),
                Slot::FirebaseServiceAccount => ServiceAccount::parse(&saved).map(|a| a.email).unwrap_or_default(),
                _ => crate::setting::integration::supabase::page::masked(&saved),
            };
            let s = kit::text_at(ui, x + 22.0, r.center().y, &t!("build-backend-admin-stored", detail = detail.as_str()), kit::regular(kit::BODY), color(ui, Role::FormText));
            let remove = kit::text_at(ui, s.right() + 14.0, r.center().y, &t!("build-backend-admin-remove"), kit::regular(kit::BODY), color(ui, Role::FormLink));
            let hit = ui.interact(remove.expand(3.0), Id::new(("backend-admin-remove", slot.tag())), Sense::click());
            if hit.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
            if hit.clicked() { clear(p, *slot); }
            continue;
        }
        if *slot == Slot::FirebaseServiceAccount {
            let b = Rect::from_min_size(pos2(x, r.top()), vec2(250.0, 32.0));
            if kit::secondary(ui, b, &t!("build-backend-admin-select-service-account"), ("backend-admin-file", slot.tag())).clicked() {
                if let Some(path) = crate::studio::file_dialog::FileDialog::new().add_filter("JSON", &["json"]).pick_file() {
                    let result = std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|text| store_service_account(p, &text));
                    ctx.data_mut(|d| d.insert_temp(message_id, result.err().unwrap_or_default()));
                }
            }
            continue;
        }
        let mut draft: String = ctx.data(|d| d.get_temp(draft_id(*slot))).unwrap_or_default();
        let field = Rect::from_min_size(pos2(x, r.top()), vec2((width - 96.0).min(420.0), 32.0));
        let id = Id::new(("backend-admin-field", slot.tag()));
        kit::field_frame(ui, field, ui.memory(|m| m.has_focus(id)), kit::Border::Normal);
        kit::line_edit(ui, field, id, &mut draft, Some(slot.hint()), (10, 10), true);
        let save = Rect::from_min_size(pos2(field.right() + 10.0, field.top()), vec2(80.0, 32.0));
        let enter = ui.memory(|m| m.has_focus(id)) && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if kit::secondary(ui, save, &t!("build-backend-admin-save"), ("backend-admin-save", slot.tag())).clicked() || (enter && !draft.trim().is_empty()) {
            match store(p, *slot, &draft) {
                Ok(()) => { draft.clear(); ctx.data_mut(|d| d.insert_temp(message_id, String::new())); }
                Err(e) => ctx.data_mut(|d| d.insert_temp(message_id, e)),
            }
        }
        ctx.data_mut(|d| d.insert_temp(draft_id(*slot), draft));
    }
    let message: String = ctx.data(|d| d.get_temp(message_id)).unwrap_or_default();
    if !message.is_empty() {
        let r = kit::row(ui, 22.0);
        kit::text_at(ui, x, r.center().y, &message, kit::regular(kit::NOTE), color(ui, Role::ErrorText));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secrets_live_outside_the_project_and_its_code() {
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        assert!(store(&p, Slot::AppwriteApiKey, "standard_secret").is_err(), "no identity yet");
        crate::core::project_setting::appwrite::ENABLED.set(&mut p, true);
        crate::core::project_setting::appwrite::ENDPOINT.set(&mut p, "https://cloud.appwrite.io/v1");
        crate::core::project_setting::appwrite::PROJECT_ID.set(&mut p, "fullapp-secret-test");
        store(&p, Slot::AppwriteApiKey, " standard_secret ").unwrap();
        assert_eq!(load(&p, Slot::AppwriteApiKey).as_deref(), Some("standard_secret"));
        assert!(ready(&p, Kind::Appwrite));
        let json = crate::core::model::project_to_json(&p);
        assert!(!json.contains("standard_secret"));
        let code: String = crate::export::codegen::all_files(&p).into_iter().map(|f| f.text).collect();
        assert!(!code.contains("standard_secret"));
        assert!(store(&p, Slot::FirebaseServiceAccount, "{}").is_err());
        clear(&p, Slot::AppwriteApiKey);
        assert!(load(&p, Slot::AppwriteApiKey).is_none() && !ready(&p, Kind::Appwrite));
    }

    /// Le parcours « Se connecter avec Supabase » contre un faux Supabase :
    /// jetons échangés, projet choisi, réglages remplis, clé secrète et jetons
    /// au trousseau (jamais dans le projet), puis le jeton expiré rafraîchi
    /// quand l'onglet Backend s'en sert.
    #[test]
    fn signing_in_with_supabase_fills_the_project_and_keeps_tokens_in_the_vault() {
        use crate::setting::integration::supabase::connect::{self, fake, Api, Client, Session, Tokens};
        let server = fake::start();
        let api = Api { base: server.base.clone(), project_url: server.base.clone() };
        let client = Client { id: "client-id".into(), secret: "client-secret".into() };
        let tokens = connect::exchange(&api, &client, "code", "verifier").unwrap();
        let session = Session::new(api.clone(), &tokens);
        let shop = session.projects().unwrap().into_iter().find(|p| p.name == "Shop").unwrap();
        let mut p = crate::core::model::project_from_template("Blank", "supabaseoauth");
        let fetched = session.fetch(&shop, "public", "supabaseoauth://login-callback").unwrap();
        assert_eq!(connect::apply(&mut p, &fetched), 2);
        store(&p, Slot::SupabaseSecretKey, &fetched.keys.secret).unwrap();
        store_supabase_tokens(&p, &tokens).unwrap();
        assert!(ready(&p, Kind::Supabase));
        assert_eq!(load(&p, Slot::SupabaseSecretKey).as_deref(), Some(fake::SECRET));
        assert_eq!(supabase_tokens(&p).unwrap(), tokens);
        let json = crate::core::model::project_to_json(&p);
        assert!(!json.contains(fake::SECRET) && !json.contains(fake::ACCESS) && !json.contains(fake::REFRESH));
        let code: String = crate::export::codegen::all_files(&p).into_iter().map(|f| f.text).collect();
        assert!(code.contains(fake::PUBLISHABLE) && !code.contains(fake::SECRET) && !code.contains(fake::ACCESS));
        let name = name(&p, Slot::SupabaseOAuth).unwrap();
        assert_eq!(oauth_token(&api, None, &name, &tokens).unwrap(), fake::ACCESS, "a valid token needs no client");
        let expired = Tokens { expires_at: 1, ..tokens.clone() };
        store_supabase_tokens(&p, &expired).unwrap();
        assert_eq!(oauth_token(&api, None, &name, &expired).unwrap_err(), connect::NO_REFRESH);
        assert_eq!(oauth_token(&api, Some(client), &name, &expired).unwrap(), fake::REFRESHED);
        let kept = supabase_tokens(&p).unwrap();
        assert_eq!(kept.access_token, fake::REFRESHED);
        assert!(!kept.expired(connect::now()));
        for slot in [Slot::SupabaseSecretKey, Slot::SupabaseOAuth] { clear(&p, slot); }
        assert!(supabase_tokens(&p).is_none());
    }

    #[test]
    fn a_secret_follows_its_backend_when_the_identity_changes() {
        use crate::core::project_setting::{appwrite, supabase};
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        appwrite::ENABLED.set(&mut p, true);
        appwrite::ENDPOINT.set(&mut p, "https://cloud.appwrite.io/v1");
        appwrite::PROJECT_ID.set(&mut p, "follow-old");
        store(&p, Slot::AppwriteApiKey, "standard_follow").unwrap();
        let old = admin::identity(&p, Kind::Appwrite).unwrap();
        appwrite::PROJECT_ID.set(&mut p, "follow-new");
        assert!(load(&p, Slot::AppwriteApiKey).is_none(), "a new identity has no secret of its own");
        assert!(follow_identity(&p, Kind::Appwrite, &old));
        assert_eq!(load(&p, Slot::AppwriteApiKey).as_deref(), Some("standard_follow"));
        assert!(kept(&format!("backend:appwrite-api-key:{old}")).is_none(), "nothing stays under the old identity");
        assert!(!follow_identity(&p, Kind::Appwrite, &old), "nothing left to move");
        keeping_secrets(&mut p, |p| appwrite::ENDPOINT.set(p, "https://eu.appwrite.example/v1"));
        assert_eq!(load(&p, Slot::AppwriteApiKey).as_deref(), Some("standard_follow"));
        crate::setting::integration::supabase::page::set_conn(&mut p, &supabase::URL, "https://track-old.supabase.co");
        store(&p, Slot::SupabaseSecretKey, "sb_secret_track").unwrap();
        track("follow-test", &p);
        crate::setting::integration::supabase::page::set_conn(&mut p, &supabase::URL, "");
        track("follow-test", &p);
        crate::setting::integration::supabase::page::set_conn(&mut p, &supabase::URL, "https://track-new.supabase.co");
        track("follow-test", &p);
        assert_eq!(load(&p, Slot::SupabaseSecretKey).as_deref(), Some("sb_secret_track"), "the key follows through an emptied field");
        let mut other = p.clone();
        crate::setting::integration::supabase::page::set_conn(&mut other, &supabase::URL, "https://track-own.supabase.co");
        store(&other, Slot::SupabaseSecretKey, "sb_secret_own").unwrap();
        assert!(!follow_identity(&other, Kind::Supabase, "https://track-new.supabase.co"), "an identity with its own secret keeps it");
        assert_eq!(load(&other, Slot::SupabaseSecretKey).as_deref(), Some("sb_secret_own"));
        clear(&other, Slot::SupabaseSecretKey);
        clear(&p, Slot::SupabaseSecretKey);
        clear(&p, Slot::AppwriteApiKey);
    }

    /// Le jeton de rafraîchissement gardé à la connexion Google sert ensuite à
    /// l'onglet Backend (Firestore, Auth, Storage, Functions), sans compte de service.
    #[test]
    fn the_kept_google_sign_in_opens_the_backend_tab() {
        let mock = gc::mock::google(true);
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        p.package_name = "com.mycompany.mytesta".into();
        let session = mock.client().refresh("refresh-1").unwrap().with_email("ada@example.com");
        let fetched = session.fetch_at(&mock.base, &p, "demo-connect").unwrap();
        gc::apply(&mut p, &fetched);
        store(&p, Slot::FirebaseGoogle, &gc::stored("refresh-1", "ada@example.com")).unwrap();
        assert_eq!(google(&p), Some(("refresh-1".to_string(), "ada@example.com".to_string())));
        let json = crate::core::model::project_to_json(&p);
        assert!(!json.contains("refresh-1"), "the token stays out of the project");
        let conn = connector_with(&p, Kind::Firebase, Some(mock.client()))().unwrap();
        let Conn::Firebase { project, bucket, token, .. } = conn else { panic!() };
        assert_eq!((project.as_str(), bucket.as_str(), token.as_str()), ("demo-connect", "demo-connect.firebasestorage.app", "access-2"));
        clear(&p, Slot::FirebaseGoogle);
        let conn = connector_with(&p, Kind::Firebase, Some(mock.client()))().unwrap();
        let Conn::Firebase { token, .. } = conn else { panic!() };
        assert!(token.is_empty());
    }

    #[test]
    fn a_service_account_gives_the_project_id_it_belongs_to() {
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        assert!(store_service_account(&mut p, "{}").is_err());
        let text = serde_json::json!({"type": "service_account", "project_id": "from-the-key", "client_email": "a@from-the-key.iam.gserviceaccount.com", "private_key": "-----BEGIN PRIVATE KEY-----\nAAAA\n-----END PRIVATE KEY-----\n"}).to_string();
        store_service_account(&mut p, &text).unwrap();
        assert_eq!(crate::core::project_setting::firebase::PROJECT_ID.or(&p, ""), "from-the-key");
        assert!(load(&p, Slot::FirebaseServiceAccount).is_some());
        clear(&p, Slot::FirebaseServiceAccount);
    }

    #[test]
    fn every_google_error_is_translated() {
        for key in gc::KEYS {
            for language in fullapp_i18n::Language::ALL {
                assert!(crate::LOCALE.has(language, key), "{key} ({})", language.code());
            }
        }
        let e = gc::Failure { key: gc::API, args: vec![("status", "403".into()), ("message", "denied".into())] };
        assert!(failure_text(&e).contains("403") && failure_text(&e).contains("denied"));
    }
}
