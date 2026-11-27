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

pub use fullapp_build_core::run::local_backend::*;
pub mod supabase_server;

use crate::core::model::{Project, VarType};
use crate::core::project_setting as setting;
use std::collections::BTreeMap;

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
