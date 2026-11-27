//! The local backend: a project without a Firebase or Supabase project of its own (a template cloned from the
//! marketplace, whose author's configuration is never kept) runs on this computer's services instead, with no account:
//!
//! - **Firebase**: the Firebase Emulator Suite (Authentication, Firestore, Storage), started and stopped by FullApp
//!   ([`emulators`]). It needs Node.js and, for Firestore, Java 21; FullApp finds them or installs them in its own
//!   folder ([`tools`]), and says what is missing otherwise.
//! - **Supabase**: a small Supabase server inside FullApp ([`supabase_server`]): sign-up and sign-in (GoTrue), the
//!   tables (PostgREST: select, filters, order, limit, insert, update, delete), storage, and a realtime socket that
//!   accepts the app's subscriptions. Nothing to install.
//! - **Google Maps without a key, RevenueCat, push notifications**: a demonstration map, purchases and notifications
//!   simulated in the app, as FlutterFlow's test mode shows them.
//!
//! The project keeps the choice in its settings (`local.firebase`, `local.supabase`, `local.services`): the Issues
//! panel no longer says « not configured », the export connects the app to the local services
//! (`lib/backend/local_backend.dart`, the ports read at launch from `fullapp_backend.json` beside the web app), and
//! the collections and tables of the template are created and filled with sample data made from their schemas
//! ([`seed`]). Connecting the person's own Firebase project (Settings › Firebase) or Supabase project (Settings ›
//! Supabase) turns the local one off for that service ([`detach_firebase`], [`detach_supabase`]).

pub mod emulators;
pub mod seed;
pub mod supabase_server;
pub mod tools;

use crate::core::model::{Project, VarType};
use crate::core::project_setting as setting;
use std::collections::BTreeMap;

/// The demonstration account every local backend has (Firebase and Supabase).
pub const DEMO_EMAIL: &str = "demo@fullapp.dev";
pub const DEMO_PASSWORD: &str = "fullapp123";
pub const DEMO_NAME: &str = "Demo User";

/// The ports FullApp asks for first (each one replaced by a free port when it is taken: the app reads the ones in use
/// from `fullapp_backend.json`). Not Firebase's defaults, so that the person's own `firebase emulators:start` keeps
/// its ports.
pub const AUTH_PORT: u16 = 9399;
pub const FIRESTORE_PORT: u16 = 8399;
pub const STORAGE_PORT: u16 = 9398;
pub const SUPABASE_PORT: u16 = 54399;

/// The local Supabase's public key: a JWT whose role is `anon` (the Supabase settings page shows it as an anon key,
/// never as a secret one). The local server doesn't check signatures.
pub const SUPABASE_ANON_KEY: &str = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJpc3MiOiJmdWxsYXBwLWxvY2FsIiwicm9sZSI6ImFub24iLCJleHAiOjQxMDI0NDQ4MDB9.ZnVsbGFwcC1sb2NhbC1zdXBhYmFzZQ";
/// The runtime configuration's file name, beside the web app.
pub const CONFIG_FILE: &str = "fullapp_backend.json";

/// Whether the project's Firebase is the local one.
pub fn firebase(p: &Project) -> bool {
    setting::local::FIREBASE.on(p)
}

/// Whether the project's Supabase is the local one (a URL typed in Settings › Supabase › Self-hosted is the person's
/// own project).
pub fn supabase(p: &Project) -> bool {
    setting::local::SUPABASE.on(p) && crate::setting::integration::supabase::page::api_url(p) == format!("http://127.0.0.1:{SUPABASE_PORT}")
}

/// Whether Google Maps without a key, RevenueCat and push notifications are simulated.
pub fn services(p: &Project) -> bool {
    setting::local::SERVICES.on(p)
}

/// Whether anything of the project is local.
pub fn any(p: &Project) -> bool {
    firebase(p) || supabase(p) || services(p)
}

/// Push notifications are shown in the app: nothing deployed sends them (the local Firebase, or no Firebase at all).
pub fn simulates_push(p: &Project) -> bool {
    services(p) && (firebase(p) || !crate::setting::project_setup::firebase::export::connected(p))
}

/// RevenueCat purchases are confirmed in a dialog: RevenueCat isn't set up with a key.
pub fn simulates_purchases(p: &Project) -> bool {
    let keys = [setting::revenuecat::APPLE, setting::revenuecat::GOOGLE, setting::revenuecat::WEB_BILLING].iter().any(|k| !k.is_blank(p));
    services(p) && !(setting::revenuecat::ENABLED.on(p) && keys)
}

/// A Google Map shows the demonstration map on platforms without a Google Maps API key.
pub fn demo_maps(p: &Project) -> bool {
    services(p)
}

// ---------------------------------------------------------------- what a project uses

const FIRESTORE_ACTIONS: &[&str] = &["create_document", "update_document", "read_document", "query_collection", "delete_document", "group_chat"];
const FIREBASE_ACTIONS: &[&str] = &["firebase_analytics", "cloud_function_call", "trigger_push_notification", "stripe_payment", "braintree", "razorpay"];
const SUPABASE_ACTIONS: &[&str] = &["insert_row", "update_row", "delete_row", "query_rows", "supabase_edge_function_call", "supabase_rpc_call"];

fn uses_action(p: &Project, kinds: &[&str]) -> bool {
    crate::action::export::calls(p).iter().any(|c| kinds.contains(&c.kind.as_str()))
}

/// Whether the app reads or writes Firestore.
pub fn uses_firestore(p: &Project) -> bool {
    !p.collections.is_empty() || crate::editor::property::inspector_export::uses_firestore(p) || uses_action(p, FIRESTORE_ACTIONS)
}

/// Whether the app uploads files to Firebase Storage (Upload/Save Media without Supabase, Upload Signature, Delete Data).
pub fn uses_storage(p: &Project) -> bool {
    let calls = crate::action::export::calls(p);
    calls.iter().any(|c| match c.kind.as_str() {
        "upload_save_media" => !c.get("destination").contains("Supabase") && !crate::action::online::supabase(p),
        "delete_data" => !c.get("destination").contains("Supabase"),
        _ => false,
    })
}

fn firebase_auth_on(p: &Project) -> bool {
    setting::auth::ENABLED.on(p) && setting::auth::TYPE.str(p) == "Firebase Auth"
}

/// Whether the project needs Firebase (its data, its sign-in, its uploads or an action that calls it).
pub fn uses_firebase(p: &Project) -> bool {
    uses_firestore(p) || firebase_auth_on(p) || uses_storage(p) || uses_action(p, FIREBASE_ACTIONS) || setting::push::ENABLED.on(p)
}

/// Whether the project needs Supabase (its tables, its sign-in or an action that calls it).
pub fn uses_supabase(p: &Project) -> bool {
    setting::supabase::ENABLED.on(p)
        || (setting::auth::ENABLED.on(p) && setting::auth::TYPE.str(p) == "Supabase")
        || crate::editor::property::inspector_export::uses_query(p, crate::editor::property::inspector::QueryKind::Supabase)
        || uses_action(p, SUPABASE_ACTIONS)
        || crate::action::export::calls(p).iter().any(|c| c.kind == "upload_save_media" && c.get("destination").contains("Supabase"))
}

// ---------------------------------------------------------------- turning it on and off

/// A Firebase project id for `name`: « demo- » (the emulators' offline projects), lower-case letters, digits and
/// hyphens, at most 30 characters.
pub fn project_id_for(name: &str) -> String {
    let mut slug = String::new();
    for c in name.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            slug.push(c);
        } else if !slug.ends_with('-') && !slug.is_empty() {
            slug.push('-');
        }
    }
    let mut id = format!("demo-{}", slug.trim_matches('-'));
    id.truncate(30);
    let id = id.trim_end_matches('-').to_string();
    if id.len() < 6 { "demo-fullapp".into() } else { id }
}

/// The options of the local Firebase project (for each platform): no real key, the project id the data is kept under.
pub fn demo_options(project_id: &str) -> BTreeMap<String, String> {
    let mut f = BTreeMap::new();
    f.insert("apiKey".into(), "fullapp-local-emulators".into());
    f.insert("appId".into(), "1:000000000000:web:0000000000000000000000".into());
    f.insert("messagingSenderId".into(), "000000000000".into());
    f.insert("projectId".into(), project_id.into());
    f.insert("authDomain".into(), format!("{project_id}.firebaseapp.com"));
    f.insert("storageBucket".into(), format!("{project_id}.appspot.com"));
    f
}

/// The project's Firebase becomes the local one, its data kept under `project_id`.
pub fn enable_firebase(p: &mut Project, project_id: &str) {
    setting::local::FIREBASE.set(p, true);
    setting::firebase::PROJECT_ID.set(p, project_id);
    setting::firebase::STORAGE_BUCKET.set(p, format!("{project_id}.appspot.com"));
    let all: BTreeMap<String, BTreeMap<String, String>> = crate::setting::project_setup::firebase::export::PLATFORMS.iter().map(|k| (k.to_string(), demo_options(project_id))).collect();
    setting::firebase::OPTIONS.store(p, &all);
}

/// The person connects their own Firebase project: the local one's settings go (its data stays in the emulators).
pub fn detach_firebase(p: &mut Project) {
    if !firebase(p) {
        return;
    }
    setting::local::FIREBASE.clear(p);
    setting::firebase::PROJECT_ID.clear(p);
    setting::firebase::STORAGE_BUCKET.clear(p);
    setting::firebase::OPTIONS.clear(p);
}

/// The project's Supabase becomes the local one: its tables inferred from what the app reads and writes.
pub fn enable_supabase(p: &mut Project) {
    setting::local::SUPABASE.set(p, true);
    setting::supabase::ENABLED.set(p, true);
    setting::supabase::URL.set(p, format!("http://127.0.0.1:{SUPABASE_PORT}"));
    setting::supabase::ANON_KEY.set(p, SUPABASE_ANON_KEY);
    // The environment-specific copies of the author's connection go: the local one is the same everywhere.
    let scoped = [format!(".{}", setting::supabase::URL.name()), format!(".{}", setting::supabase::ANON_KEY.name())];
    p.settings.retain(|k, _| !(k.starts_with(crate::core::project_setting::environment::PREFIX) && scoped.iter().any(|s| k.ends_with(s.as_str()))));
    let schema = supabase_schema(p);
    if schema.pointer("/definitions").and_then(|d| d.as_object()).is_some_and(|d| !d.is_empty()) {
        let _ = crate::setting::integration::supabase::backend::apply_schema(p, &schema);
    }
}

/// The person connects their own Supabase project: the local one's URL and key go.
pub fn detach_supabase(p: &mut Project) {
    if !supabase(p) {
        return;
    }
    setting::local::SUPABASE.clear(p);
    if setting::supabase::URL.str(p) == format!("http://127.0.0.1:{SUPABASE_PORT}") {
        setting::supabase::URL.clear(p);
    }
    if setting::supabase::ANON_KEY.str(p) == SUPABASE_ANON_KEY {
        setting::supabase::ANON_KEY.clear(p);
    }
}

/// A cloned template (or a Test Live): what it needs runs locally. `namespace` names its Firebase data (the same
/// template's Test Live finds its accounts and data again; a clone gets a fresh one).
pub fn attach(p: &mut Project, namespace: &str) {
    if uses_firebase(p) && !crate::setting::project_setup::firebase::export::connected(p) {
        enable_firebase(p, &project_id_for(namespace));
    }
    if uses_supabase(p) && (crate::setting::integration::supabase::page::api_url(p).is_empty() || crate::setting::integration::supabase::page::api_key(p).is_empty() || !setting::supabase::ENABLED.on(p) || setting::supabase::URL.str(p).contains(".supabase.co")) {
        enable_supabase(p);
    }
    // A template's Supabase Auth without Supabase (its author's project not kept): the local one.
    if setting::auth::ENABLED.on(p) && setting::auth::TYPE.str(p) == "Supabase" && !supabase(p) && !setting::supabase::ENABLED.on(p) {
        enable_supabase(p);
    }
    setting::local::SERVICES.set(p, true);
    setting::local::NAMESPACE.set(p, project_id_for(namespace));
}

/// A clone of a template: its own Firebase data, apart from the template's Test Live and from other clones.
pub fn fresh_namespace(p: &mut Project) {
    if !firebase(p) && !supabase(p) {
        return;
    }
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    let suffix = format!("{:x}", stamp % 0xfffff);
    let base = project_id_for(&p.name);
    let mut id = format!("{}-{suffix}", &base[..base.len().min(30 - suffix.len() - 1)]);
    id = id.replace("--", "-");
    if firebase(p) {
        enable_firebase(p, &id);
    }
    setting::local::NAMESPACE.set(p, id);
}

/// The local Firebase project id the app uses (its Firestore data, its Storage bucket).
pub fn project_id(p: &Project) -> String {
    setting::firebase::PROJECT_ID.or(p, "demo-fullapp")
}

// ---------------------------------------------------------------- running it

/// The name the project's local data is kept under (its Firestore project, its Supabase file).
pub fn namespace(p: &Project) -> String {
    if firebase(p) { project_id(p) } else { setting::local::NAMESPACE.or(p, &project_id_for(&p.name)) }
}

/// The local services of a project while it runs (a Test Live, Run Mode): the Firebase emulators (a lease on the
/// suite), the sample data, the accounts watched, the Supabase server. Dropping it gives them back.
#[derive(Default)]
pub struct Session {
    lease: Option<emulators::Lease>,
    _adopter: Option<seed::Adopter>,
    supabase: Option<supabase_server::Server>,
    /// What didn't start, said for the person (the app runs without it).
    pub problem: Option<String>,
    /// The problem is tools missing: « Install the local backend tools » fixes it.
    pub needs_tools: bool,
    /// What was started, for the log and the window.
    pub summary: Vec<String>,
}

impl Session {
    /// Starts what the project needs (nothing when it has its own Firebase and Supabase).
    pub fn start(p: &Project, log: &mut dyn FnMut(String)) -> Session {
        let mut s = Session::default();
        if firebase(p) {
            let firestore = uses_firestore(p);
            match emulators::Lease::take(firestore, log) {
                Err(e) => {
                    s.needs_tools = !tools::Status::read().ready(firestore);
                    s.problem = Some(e);
                }
                Ok(lease) => {
                    let suite = lease.suite.clone();
                    match seed::firebase(p, &suite, false) {
                        Ok(seeded) if seeded.already => s.summary.push(format!("Firebase: the sample data of {} is kept from the last run.", project_id(p))),
                        Ok(seeded) => s.summary.push(format!("Firebase: {} sample records in {} collections ({}).", seeded.records, seeded.collections, project_id(p))),
                        Err(e) => s.problem = Some(format!("The sample data wasn't written: {e}")),
                    }
                    if firestore && suite.firestore.is_none() {
                        s.problem = Some(tools::Status::read().missing(true).unwrap_or_else(|| "Firestore isn't running.".into()));
                        s.needs_tools = true;
                    }
                    s.summary.push(format!("Sign in with {DEMO_EMAIL} / {DEMO_PASSWORD}, or create an account."));
                    for (email, password) in seed::template_accounts(p) {
                        s.summary.push(format!("The template's own account: {email} / {password}."));
                    }
                    if firestore && suite.firestore.is_some() {
                        s._adopter = Some(seed::Adopter::start(p.clone(), suite));
                    }
                    s.lease = Some(lease);
                }
            }
        }
        if supabase(p) {
            match supabase_server::Server::start(&namespace(p), seed::rows(p), &seed::template_accounts(p)) {
                Ok(server) => {
                    s.summary.push(format!("Supabase: {} ({} tables).", server.url, p.data_types.iter().filter(|t| t.folder == "Supabase").count()));
                    s.supabase = Some(server);
                }
                Err(e) => s.problem = Some(e),
            }
        }
        for line in &s.summary {
            log(format!("Local backend: {line}"));
        }
        if let Some(problem) = &s.problem {
            log(format!("Local backend: {problem}"));
        }
        s
    }

    /// The runtime configuration the app reads at launch.
    pub fn config(&self) -> serde_json::Value {
        let mut c = serde_json::json!({});
        if let Some(lease) = &self.lease {
            c["firebase"] = lease.suite.config();
        }
        if let Some(server) = &self.supabase {
            c["supabase"] = server.config();
        }
        c
    }

    /// Writes `fullapp_backend.json` into the web app's folder.
    pub fn write_config(&self, web: &std::path::Path) -> std::io::Result<()> {
        std::fs::write(web.join(CONFIG_FILE), serde_json::to_string_pretty(&self.config()).unwrap_or_default())
    }
}

/// A session started in the background (the emulators take seconds, a first start a minute).
pub struct Starting {
    result: std::sync::Arc<std::sync::Mutex<Option<Session>>>,
}

impl Starting {
    pub fn spawn(p: Project, log: std::sync::Arc<dyn Fn(String) + Send + Sync>, install_first: bool) -> Starting {
        let result = std::sync::Arc::new(std::sync::Mutex::new(None));
        let slot = result.clone();
        let _ = std::thread::Builder::new().name("local-backend".into()).spawn(move || {
            let mut say = |line: String| log(line);
            if install_first {
                if let Err(e) = tools::install(uses_firestore(&p), &mut say) {
                    *slot.lock().unwrap() = Some(Session { problem: Some(e), needs_tools: true, ..Default::default() });
                    return;
                }
            }
            let session = Session::start(&p, &mut say);
            *slot.lock().unwrap() = Some(session);
        });
        Starting { result }
    }

    /// The session, once started.
    pub fn take(&self) -> Option<Session> {
        self.result.lock().ok()?.take()
    }
}

// ---------------------------------------------------------------- the main window's session

/// The local backend the main window runs (Settings › Firebase / Supabase › Start, Run Mode): one at a time, for the
/// project open.
pub mod shared {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[derive(Default)]
    struct Shared {
        namespace: String,
        starting: Option<Starting>,
        session: Option<Session>,
        log: Vec<String>,
        /// The web app folders (Run Mode) to give the configuration once the backend has started.
        waiting_web: Vec<std::path::PathBuf>,
    }

    static SHARED: Mutex<Option<Shared>> = Mutex::new(None);
    static LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());

    fn with<R>(f: impl FnOnce(&mut Shared) -> R) -> R {
        let mut guard = SHARED.lock().unwrap_or_else(|e| e.into_inner());
        f(guard.get_or_insert_with(Shared::default))
    }

    fn poll(s: &mut Shared) {
        if let Some(session) = s.starting.as_ref().and_then(Starting::take) {
            for web in s.waiting_web.drain(..) {
                let _ = session.write_config(&web);
            }
            s.session = Some(session);
            s.starting = None;
        }
        if let Ok(mut log) = LOG.lock() {
            s.log.append(&mut log);
            let n = s.log.len();
            if n > 200 {
                s.log.drain(..n - 200);
            }
        }
    }

    /// Starts the project's local backend (`install_first`: the tools installed before), unless it runs already.
    pub fn start(p: &Project, install_first: bool) {
        with(|s| {
            poll(s);
            let ns = namespace(p);
            if s.starting.is_some() || (s.session.as_ref().is_some_and(|x| x.problem.is_none()) && s.namespace == ns && !install_first) {
                return;
            }
            s.session = None;
            s.namespace = ns;
            s.log.clear();
            s.starting = Some(Starting::spawn(p.clone(), Arc::new(|line| { if let Ok(mut l) = LOG.lock() { l.push(line); } }), install_first));
        });
    }

    /// Stops the main window's backend (the emulators too, whoever uses them).
    pub fn stop() {
        with(|s| {
            s.session = None;
            s.starting = None;
        });
        emulators::stop();
    }

    /// Empties the project's local data and fills it again with the sample data.
    pub fn reset(p: &Project) -> Result<String, String> {
        if firebase(p) {
            let suite = emulators::running().ok_or("Start the local backend first.")?;
            seed::reset_firebase(p, &suite)?;
            let seeded = seed::firebase(p, &suite, true)?;
            return Ok(format!("{} sample records written again.", seeded.records));
        }
        Err("Only the local Firebase's data can be reset from here.".into())
    }

    /// Run Mode's web app: its configuration now if the backend runs, else once it has started.
    pub fn give_config(p: &Project, web: &std::path::Path) {
        if !(firebase(p) || supabase(p)) {
            return;
        }
        start(p, false);
        with(|s| {
            poll(s);
            match &s.session {
                Some(session) if s.namespace == namespace(p) => { let _ = session.write_config(web); }
                _ => s.waiting_web.push(web.to_path_buf()),
            }
        });
    }

    /// What the settings pages show: (starting, running summary, problem, needs tools, log's last lines).
    pub fn status(p: &Project) -> (bool, Vec<String>, Option<String>, bool, Vec<String>) {
        with(|s| {
            poll(s);
            let mine = s.namespace == namespace(p);
            let session = s.session.as_ref().filter(|_| mine);
            (s.starting.is_some() && mine, session.map(|x| x.summary.clone()).unwrap_or_default(), session.and_then(|x| x.problem.clone()), session.is_some_and(|x| x.needs_tools), if mine { s.log.iter().rev().take(4).rev().cloned().collect() } else { vec![] })
        })
    }
}

/// The « Local backend » block of Settings › Firebase and Settings › Supabase (`supabase`: the Supabase page's): what
/// runs, Start / Stop, Reset sample data, the tools to install, and the way to connect the person's own project.
pub fn settings_block(ui: &mut egui::Ui, p: &mut Project, for_supabase: bool) {
    use egui::RichText;
    let (starting, summary, problem, needs_tools, log) = shared::status(p);
    let muted = egui::Color32::from_rgb(0x95, 0xA1, 0xAC);
    egui::Frame::new().fill(egui::Color32::from_rgb(0x1E, 0x29, 0x3B)).stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(0x39, 0xD2, 0xC0).gamma_multiply(0.5))).corner_radius(8).inner_margin(12).show(ui, |ui| {
        ui.set_width(ui.available_width().min(760.0));
        let what = if for_supabase {
            "This project runs on FullApp's local Supabase: sign-in, tables, storage and realtime on this computer, with sample data from its schema. Nothing to install, no account."
        } else {
            "This project runs on FullApp's local Firebase: the Firebase emulators (Authentication, Firestore, Storage) on this computer, with sample data from its collections. No account needed."
        };
        ui.label(RichText::new("Local backend").strong().size(14.0).color(egui::Color32::WHITE));
        ui.label(RichText::new(what).size(12.5).color(muted));
        ui.label(RichText::new(format!("Demonstration account: {DEMO_EMAIL} / {DEMO_PASSWORD}")).size(12.5).color(muted));
        ui.add_space(6.0);
        if starting {
            ui.horizontal(|ui| { ui.spinner(); ui.label(RichText::new("Starting…").size(12.5)); });
        }
        for line in &summary {
            ui.label(RichText::new(format!("✓ {line}")).size(12.5).color(egui::Color32::from_rgb(0x39, 0xD2, 0xC0)));
        }
        if let Some(problem) = &problem {
            ui.add(egui::Label::new(RichText::new(problem).size(12.5).color(egui::Color32::from_rgb(0xF9, 0xCF, 0x58))).wrap());
        } else if !for_supabase && summary.is_empty() && !starting {
            let status = tools::Status::read();
            if let Some(missing) = status.missing(uses_firestore(p)) {
                ui.add(egui::Label::new(RichText::new(missing).size(12.5).color(egui::Color32::from_rgb(0xF9, 0xCF, 0x58))).wrap());
            }
        }
        for line in &log {
            ui.label(RichText::new(line).size(11.0).monospace().color(muted));
        }
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            let running = !summary.is_empty() && problem.is_none();
            if !running && ui.add_enabled(!starting, egui::Button::new("Start")).on_hover_text("Starts the local services and writes the sample data (once).").clicked() {
                shared::start(p, false);
            }
            if running && ui.button("Stop").clicked() {
                shared::stop();
            }
            if !for_supabase && running && ui.button("Reset sample data").on_hover_text("Deletes this project's local data and writes the sample data again.").clicked() {
                let message = shared::reset(p).unwrap_or_else(|e| e);
                fullapp_ui::control::show_toast(ui.ctx(), &message);
            }
            if !for_supabase && (needs_tools || !tools::Status::read().ready(uses_firestore(p))) && ui.add_enabled(!starting, egui::Button::new("Install the local backend tools")).on_hover_text("Downloads Node.js, Java 21 and the Firebase CLI into FullApp's folder (about 800 MB, no administrator rights).").clicked() {
                shared::start(p, true);
            }
            let own = if for_supabase { "Use my own Supabase project" } else { "Use my own Firebase project" };
            if ui.button(own).on_hover_text("The local backend is turned off for this project: connect your project below.").clicked() {
                if for_supabase { detach_supabase(p) } else { detach_firebase(p) }
            }
        });
    });
}

/// `fullapp --local-backend status|install|start|stop`: what the local Firebase finds, installs what it lacks, starts
/// the emulators (they keep running) or stops them.
/// A template named on the command line: an archive of « Download Project YAMLs » files, else a template of the local
/// marketplace by its identifier (crate::marketplace::import).
fn template_project(template: &str) -> Result<(crate::core::model::Project, crate::import::flutterflow::Report), String> {
    if template.ends_with(".zip") {
        return crate::marketplace::template_page::import_archive(std::path::Path::new(template));
    }
    let root = crate::marketplace::template_page::catalog_root().ok_or("The marketplace-local folder wasn't found.")?;
    crate::marketplace::template_page::import(&root, template)
}

pub fn cli(args: &crate::cli::Args) -> Result<(), String> {
    let mut say = |line: String| println!("{line}");
    match args.first().unwrap_or("status") {
        "install" => {
            tools::install(true, &mut say)?;
        }
        "start" => {
            let suite = emulators::start(true, &mut say)?;
            println!("{}", serde_json::to_string_pretty(&suite).unwrap_or_default());
        }
        // export <template id | archive.zip> <folder>: the template imported as « Clone for Free » does, its Flutter code
        // exported.
        "export" => {
            let (Some(template), Some(dir)) = (args.get(1), args.get(2)) else { return Err("--local-backend export <template id | archive.zip> <folder>".into()) };
            let (project, _) = template_project(template)?;
            let n = crate::export::codegen::export(&project, std::path::Path::new(dir)).map_err(|e| e.to_string())?;
            println!("{n} files; Firebase {}, Supabase {}", firebase(&project), supabase(&project));
        }
        // supabase <template id | archive.zip>: the template's local Supabase, until stopped (^C).
        "supabase" => {
            let template = args.get(1).ok_or("--local-backend supabase <template id | archive.zip>")?;
            let (project, _) = template_project(template)?;
            let server = supabase_server::Server::start(&namespace(&project), seed::rows(&project), &seed::template_accounts(&project))?;
            println!("Local Supabase of {}: {} ({} tables)", project.name, server.url, project.data_types.iter().filter(|t| t.folder == "Supabase").count());
            loop {
                std::thread::sleep(std::time::Duration::from_secs(3600));
            }
        }
        "stop" => {
            emulators::stop();
            println!("Local backend: the Firebase emulators are stopped.");
        }
        _ => {
            let status = tools::Status::read();
            let show = |t: &Option<tools::Tool>| t.as_ref().map(|t| format!("{} ({})", t.path.display(), t.version)).unwrap_or_else(|| "missing".into());
            println!("Node.js: {}\nJava: {}\nFirebase CLI: {}", show(&status.node), show(&status.java), status.firebase_tools.as_ref().map(|p| p.display().to_string()).unwrap_or_else(|| "missing".into()));
            match emulators::running() {
                Some(suite) => println!("Emulators: running (pid {}, Authentication {}, Firestore {:?}, Storage {})", suite.pid, suite.auth, suite.firestore, suite.storage),
                None => println!("Emulators: stopped"),
            }
            if let Some(missing) = status.missing(true) {
                println!("\n{missing}");
            }
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- talking to the local services

/// A request to a local service (the emulators' REST APIs, as their owner: `Authorization: Bearer owner`): its status
/// and its body.
pub fn http(method: &str, url: &str, body: Option<&serde_json::Value>) -> Result<(u16, String), String> {
    let client = fullapp_platform::http::client().map_err(|e| e.to_string())?;
    let request = match method {
        "POST" => client.post(url),
        "PATCH" => client.patch(url),
        "DELETE" => client.delete(url),
        "PUT" => client.put(url),
        _ => client.get(url),
    }
    .header("Authorization", "Bearer owner")
    .timeout(std::time::Duration::from_secs(20));
    let request = match body {
        Some(b) => request.header("Content-Type", "application/json").body(b.to_string()),
        None => request,
    };
    let response = request.send().map_err(|e| format!("{url}: {e}"))?;
    let status = response.status().as_u16();
    Ok((status, response.text().unwrap_or_default()))
}

// ---------------------------------------------------------------- the Supabase tables

/// The tables the app reads and writes, inferred from its queries and its row actions (the template's schema lives in
/// its author's Supabase project): their columns, typed from the values the app gives them; an `id` and a
/// `created_at` each. An OpenAPI (Swagger 2) document, as Settings › Supabase › Get Schema reads one.
pub fn supabase_schema(p: &Project) -> serde_json::Value {
    let mut tables: BTreeMap<String, BTreeMap<String, &'static str>> = BTreeMap::new();
    let mut column = |table: &str, name: &str, ty: &'static str| {
        let table = table.trim();
        let name = name.trim();
        if table.is_empty() || name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || c == '_') {
            return;
        }
        let columns = tables.entry(table.to_string()).or_default();
        let slot = columns.entry(name.to_string()).or_insert(ty);
        if *slot == "string" && ty != "string" {
            *slot = ty;
        }
    };
    // Tables the project already knows (a schema read before).
    for t in p.data_types.iter().filter(|t| t.folder == "Supabase") {
        for f in &t.fields {
            column(&t.name, &f.name, json_type(f.ty));
        }
    }
    for n in crate::editor::property::inspector_export::nodes(p) {
        if let Some(q) = n.inspector.backend.as_ref().filter(|q| q.kind == crate::editor::property::inspector::QueryKind::Supabase) {
            column(&q.source, "id", "integer");
            for f in &q.filters {
                column(&q.source, &f.field, "string");
            }
            for o in &q.orders {
                column(&q.source, &o.field, "string");
            }
        }
    }
    for c in crate::action::export::calls(p).iter().filter(|c| SUPABASE_ACTIONS[..4].contains(&c.kind.as_str())) {
        let table = c.get("table").to_string();
        column(&table, "id", "integer");
        for (name, value) in crate::action::export::field_lines(c.get("fields")) {
            column(&table, &name, value_type(&value));
        }
        // The filters: « column = value » (or !=, <, <=, >, >=), one per line.
        for line in c.get("filter").lines() {
            let name: String = line.trim().chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
            let rest = line.trim()[name.len()..].trim_start();
            if let Some(value) = ["!=", "<=", ">=", "=", "<", ">"].iter().find_map(|op| rest.strip_prefix(op)) {
                column(&table, &name, value_type(value.trim()));
            }
        }
    }
    let mut definitions = serde_json::Map::new();
    for (table, mut columns) in tables {
        columns.entry("id".into()).or_insert("integer");
        columns.entry("created_at".into()).or_insert("timestamp");
        let properties: serde_json::Map<String, serde_json::Value> = columns
            .into_iter()
            .map(|(name, ty)| {
                let spec = match ty {
                    "timestamp" => serde_json::json!({"type": "string", "format": "timestamptz"}),
                    t => serde_json::json!({ "type": t }),
                };
                (name, spec)
            })
            .collect();
        definitions.insert(table, serde_json::json!({ "type": "object", "properties": properties }));
    }
    serde_json::json!({ "swagger": "2.0", "info": { "title": "FullApp local Supabase" }, "definitions": definitions, "paths": {} })
}

fn json_type(ty: VarType) -> &'static str {
    match ty {
        VarType::Integer => "integer",
        VarType::Double => "number",
        VarType::Boolean => "boolean",
        VarType::DateTime => "timestamp",
        _ => "string",
    }
}

/// The JSON type of a value an action gives a column: a literal, else the variable's type when it says one.
fn value_type(value: &str) -> &'static str {
    if value == "true" || value == "false" {
        return "boolean";
    }
    if value.parse::<i64>().is_ok() {
        return "integer";
    }
    if value.parse::<f64>().is_ok() {
        return "number";
    }
    for (ty, json) in [("\"ty\":\"DateTime\"", "timestamp"), ("\"ty\":\"Integer\"", "integer"), ("\"ty\":\"Double\"", "number"), ("\"ty\":\"Boolean\"", "boolean")] {
        if value.ends_with(&format!("{ty}}}}}")) || value.contains(&format!("{ty}}}}}")) {
            return json;
        }
    }
    if value.contains("Current Time") {
        return "timestamp";
    }
    "string"
}

// ---------------------------------------------------------------- the export

/// The packages the local backend's Dart needs.
pub fn packages(p: &Project) -> Vec<(&'static str, &'static str, &'static str)> {
    let mut v = vec![];
    if !any(p) {
        return v;
    }
    if firebase(p) || supabase(p) {
        v.push(("http", "^1.2.2", "Local backend"));
    }
    if firebase(p) {
        v.push(("firebase_core", "4.15.2", "Local backend"));
        v.push(("firebase_auth", "6.7.1", "Local backend"));
        if uses_firestore(p) {
            v.push(("cloud_firestore", "6.10.2", "Local backend"));
        }
        if uses_storage(p) {
            v.push(("firebase_storage", "13.6.1", "Local backend"));
        }
    }
    v
}

/// `lib/backend/local_backend.dart`: where the app finds the local services (the ports FullApp chose, read from
/// `fullapp_backend.json` on the web), connecting Firebase to the emulators, and the simulated services.
pub fn dart_file(p: &Project) -> Option<crate::export::codegen::CodeFile> {
    if !any(p) {
        return None;
    }
    let (fb, sb) = (firebase(p), supabase(p));
    let firestore = fb && uses_firestore(p);
    let storage = fb && uses_storage(p);
    let mut t = String::from("// FullApp's local backend: the services this app runs on while it has no Firebase or Supabase project of its\n// own (Settings › Firebase / Supabase connect one). The ports are FullApp's, read from fullapp_backend.json on the web.\nimport 'dart:async';\n");
    if fb || sb {
        t.push_str("import 'dart:convert';\nimport 'package:http/http.dart' as http;\n");
    }
    t.push_str("import 'package:flutter/foundation.dart';\nimport 'package:flutter/material.dart';\n");
    if fb {
        t.push_str("import 'package:firebase_auth/firebase_auth.dart';\n");
    }
    if firestore {
        t.push_str("import 'package:cloud_firestore/cloud_firestore.dart';\n");
    }
    if storage {
        t.push_str("import 'package:firebase_storage/firebase_storage.dart';\n");
    }
    t.push_str(&format!(
        r#"
class LocalBackend {{
  LocalBackend._();

  static String host = '127.0.0.1';
  static int authPort = {AUTH_PORT};
  static int firestorePort = {FIRESTORE_PORT};
  static int storagePort = {STORAGE_PORT};
  static String supabaseUrl = 'http://127.0.0.1:{SUPABASE_PORT}';
  static String supabaseKey = '{SUPABASE_ANON_KEY}';
  static bool _loaded = false;

  /// The services' ports: FullApp's file beside the web app, else its defaults (an Android emulator reaches this
  /// computer at 10.0.2.2).
  static Future<void> load() async {{
    if (_loaded) return;
    _loaded = true;
    if (!kIsWeb && defaultTargetPlatform == TargetPlatform.android) host = '10.0.2.2';
"#
    ));
    if fb || sb {
        t.push_str(&format!(
            r#"    if (!kIsWeb) return;
    try {{
      final response = await http.get(Uri.parse('${{Uri.base.origin}}/{CONFIG_FILE}')).timeout(const Duration(seconds: 3));
      if (response.statusCode != 200) return;
      final config = jsonDecode(response.body) as Map<String, dynamic>;
      final firebase = config['firebase'] as Map<String, dynamic>?;
      if (firebase != null) {{
        authPort = (firebase['auth'] as num?)?.toInt() ?? authPort;
        firestorePort = (firebase['firestore'] as num?)?.toInt() ?? firestorePort;
        storagePort = (firebase['storage'] as num?)?.toInt() ?? storagePort;
      }}
      final supabase = config['supabase'] as Map<String, dynamic>?;
      if (supabase != null) {{
        supabaseUrl = supabase['url'] as String? ?? supabaseUrl;
        supabaseKey = supabase['anonKey'] as String? ?? supabaseKey;
      }}
    }} catch (error) {{
      debugPrint('Local backend: the configuration of FullApp was not read ($error); the default ports are used.');
    }}
"#
        ));
    }
    t.push_str("  }\n");
    if fb {
        t.push_str("\n  /// Firebase on the emulators FullApp runs (Authentication, Firestore, Storage).\n  static Future<void> connectFirebase() async {\n    await load();\n    await FirebaseAuth.instance.useAuthEmulator(host, authPort);\n");
        if firestore {
            t.push_str("    FirebaseFirestore.instance.useFirestoreEmulator(host, firestorePort);\n");
        }
        if storage {
            t.push_str("    await FirebaseStorage.instance.useStorageEmulator(host, storagePort);\n");
        }
        t.push_str("  }\n");
    }
    t.push_str(SIMULATED_DART);
    t.push_str("}\n");
    Some(crate::export::codegen::CodeFile { path: "lib/backend/local_backend.dart".into(), text: t })
}

/// The simulated services of [`dart_file`]: a purchase confirmed in a dialog, a notification shown in the app.
const SIMULATED_DART: &str = r#"
  /// The entitlements « bought » in this session (RevenueCat simulated: no store, no charge).
  static final Set<String> entitlements = <String>{};
  static final GlobalKey<ScaffoldMessengerState> messenger = GlobalKey<ScaffoldMessengerState>();

  /// RevenueCat simulated: the purchase of `package` confirmed (or not) in a dialog; true when « bought ».
  static Future<bool> simulatedPurchase(BuildContext context, String package) async {
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: const Text('Simulated purchase'),
        content: Text('This app runs on FullApp\'s local backend: no store is charged.\n\nBuy « ${package.isEmpty ? 'the package' : package} »?'),
        actions: [
          TextButton(onPressed: () => Navigator.pop(context, false), child: const Text('Cancel')),
          TextButton(onPressed: () => Navigator.pop(context, true), child: const Text('Buy')),
        ],
      ),
    );
    if (confirmed == true) entitlements.add(package.isEmpty ? 'premium' : package);
    return confirmed == true;
  }

  /// RevenueCat simulated: the purchases of this session, restored.
  static Future<void> simulatedRestore(BuildContext context) async {
    ScaffoldMessenger.maybeOf(context)?.showSnackBar(SnackBar(content: Text(entitlements.isEmpty ? 'No simulated purchase to restore.' : 'Simulated purchases restored.')));
  }

  /// A push notification simulated: shown at the top of the app instead of being sent through Firebase Cloud
  /// Messaging.
  static Future<void> simulatedPush(BuildContext context, String title, String message) async {
    ScaffoldMessenger.maybeOf(context)?.showSnackBar(SnackBar(
      behavior: SnackBarBehavior.floating,
      content: Text(title.isEmpty ? message : '$title\n$message'),
      duration: const Duration(seconds: 4),
    ));
  }
"#;

/// What `main()` runs first for the local backend (after `ensureInitialized()`): the ports read.
pub fn main_load(p: &Project) -> Option<(&'static str, &'static str)> {
    (firebase(p) || supabase(p)).then_some(("import 'backend/local_backend.dart';\n", "  await LocalBackend.load();\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_ids_are_demo_projects() {
        assert_eq!(project_id_for("Meal Planner"), "demo-meal-planner");
        assert_eq!(project_id_for("!!"), "demo-fullapp");
        let long = project_id_for("A very long template name that goes on and on");
        assert!(long.len() <= 30 && long.starts_with("demo-") && !long.ends_with('-'), "{long}");
    }

    #[test]
    fn a_template_with_collections_runs_on_the_local_firebase() {
        let mut p = crate::core::model::project_from_template("Blank", "Meals");
        p.collections.push(crate::core::model::DataType { name: "meals".into(), fields: vec![crate::core::model::Variable::new("name", VarType::String, "")], folder: String::new() });
        assert!(uses_firebase(&p) && !crate::setting::project_setup::firebase::export::connected(&p));
        attach(&mut p, "meals-template");
        assert!(firebase(&p) && services(&p) && !supabase(&p));
        assert!(crate::setting::project_setup::firebase::export::connected(&p) && crate::action::online::firebase(&p));
        assert_eq!(project_id(&p), "demo-meals-template");
        // The person's own project: the local one goes.
        detach_firebase(&mut p);
        assert!(!firebase(&p) && !crate::setting::project_setup::firebase::export::connected(&p));
    }

    #[test]
    fn a_local_project_has_no_account_errors_and_its_export_uses_the_local_services() {
        use crate::core::model::{Action, DataType, Variable};
        let mut p = crate::core::model::project_from_template("Blank", "Shop");
        p.collections.push(DataType { name: "products".into(), fields: vec![Variable::new("name", VarType::String, "")], folder: String::new() });
        setting::auth::ENABLED.set(&mut p, true);
        setting::auth::TYPE.set(&mut p, "Firebase Auth");
        setting::push::ENABLED.set(&mut p, true);
        let call = |kind: &str, params: &[(&str, &str)]| {
            let mut c = crate::action::new_call(crate::action::def(kind).unwrap());
            for (k, v) in params { c.params.insert(k.to_string(), v.to_string()); }
            Action::Do(c)
        };
        p.pages[0].on_load = vec![
            call("revenuecat", &[("action", "Purchase"), ("package", "pro")]),
            call("upload_save_media", &[]),
            call("trigger_push_notification", &[("title", "Hi"), ("message", "There")]),
            call("login", &[("provider", "Email"), ("email", "owner@shop.dev"), ("password", "secret99")]),
        ];
        let account = |m: &str| ["Firebase", "config files", "RevenueCat", "functions not deployed", "upload data", "Google Maps API key"].iter().any(|k| m.contains(k));
        let before: Vec<String> = crate::core::diagnostics::of_project(&p).into_iter().map(|d| d.message).filter(|m| account(m)).collect();
        assert!(!before.is_empty());
        attach(&mut p, "shop");
        let after: Vec<String> = crate::core::diagnostics::of_project(&p).into_iter().filter(|d| d.severity == crate::core::diagnostics::Severity::Error).map(|d| d.message).filter(|m| account(m)).collect();
        assert!(after.is_empty(), "{after:?}");
        // The export: Firebase on the emulators, the purchase and the notification simulated.
        let files = crate::export::codegen::all_files(&p);
        let file = |path: &str| files.iter().find(|f| f.path == path).map(|f| f.text.clone()).unwrap_or_default();
        let main = file("lib/main.dart");
        assert!(main.contains("await LocalBackend.connectFirebase();") && main.contains("DefaultFirebaseOptions.currentPlatform"), "{main}");
        let backend = file("lib/backend/local_backend.dart");
        for s in ["useAuthEmulator(host, authPort)", "useFirestoreEmulator(host, firestorePort)", "useStorageEmulator(host, storagePort)", "fullapp_backend.json", "simulatedPurchase"] {
            assert!(backend.contains(s), "{s}\n{backend}");
        }
        let page = files.iter().find(|f| f.path.starts_with("lib/pages/")).map(|f| f.text.clone()).unwrap_or_default();
        assert!(page.contains("LocalBackend.simulatedPurchase(context, 'pro')") && page.contains("LocalBackend.simulatedPush(context, 'Hi', 'There')"), "{page}");
        assert!(file("web/index.html").contains("firebase-emulator-warning"));
        assert_eq!(seed::template_accounts(&p), vec![("owner@shop.dev".to_string(), "secret99".to_string())]);
    }

    #[test]
    fn the_supabase_tables_come_from_the_row_actions() {
        let mut p = crate::core::model::project_from_template("Blank", "Shop");
        let mut insert = crate::action::new_call(crate::action::def("insert_row").unwrap());
        insert.params.insert("table".into(), "products".into());
        insert.params.insert("fields".into(), "name: Lamp\nprice: 12.5\nstock: 3\nvisible: true".into());
        p.pages[0].on_load = vec![crate::core::model::Action::Do(insert)];
        assert!(uses_supabase(&p));
        attach(&mut p, "shop");
        assert!(supabase(&p) && crate::action::online::supabase(&p));
        let t = crate::action::export::table(&p, "products").expect("the table");
        let ty = |n: &str| t.fields.iter().find(|f| f.name == n).map(|f| f.ty);
        assert_eq!((ty("name"), ty("price"), ty("stock"), ty("visible"), ty("created_at")), (Some(VarType::String), Some(VarType::Double), Some(VarType::Integer), Some(VarType::Boolean), Some(VarType::DateTime)));
        assert!(crate::setting::integration::supabase::page::issues(&p).is_empty());
        // The export reads the local server's URL and key at launch.
        let files = crate::export::codegen::all_files(&p);
        let supa = files.iter().find(|f| f.path == "lib/backend/supabase/supabase.dart").map(|f| f.text.clone()).unwrap_or_default();
        assert!(supa.contains("static String get projectUrl => LocalBackend.supabaseUrl;") && supa.contains("await LocalBackend.load();"), "{supa}");
        detach_supabase(&mut p);
        assert!(!supabase(&p) && crate::setting::integration::supabase::page::api_url(&p).is_empty());
    }
}
