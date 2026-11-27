//! Test Live: a marketplace template run on this computer, in a FullApp instance of its own.
//!
//! The template page starts `fullapp --test-live <id> --marketplace-root <folder>` ([`launch`]). That instance imports
//! the template into a temporary project (never in the person's project list, removed when its window closes), shows
//! it at once in the built-in preview, compiles it as a Flutter web app as Run Mode does, serves it on the loopback and
//! opens it in the browser. The compiled app is cached per template (`<cache>/test-live/<id>`), so a second Test Live
//! of an unchanged template starts without compiling.

use crate::studio::*;
use crate::core::model::Project;
use egui::{vec2, Color32, RichText};
use std::{
    io::Write,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex, OnceLock,
    },
    thread::JoinHandle,
    time::{Duration, Instant},
};

pub const FLAG: &str = "--test-live";
const ROOT_FLAG: &str = "--marketplace-root";
const SDK_FLAG: &str = "--flutter-sdk";
/// Compiled templates kept in the cache; the least recently tested go first.
const KEEP_BUILDS: usize = 5;
/// Bumped when the cached build's layout or the way it is built changes.
const CACHE_FORMAT: &str = "test-live 1";

/// The log's first line of each build.
const SDK_LINE: &str = "Test Live: Flutter SDK ";

/// What the instance was started for (its command line).
pub struct Request {
    pub id: String,
    pub root: PathBuf,
    pub sdk: Option<PathBuf>,
}

static REQUEST: OnceLock<Request> = OnceLock::new();

/// Reads `--test-live <id> --marketplace-root <folder> [--flutter-sdk <folder>]`. A template id is letters and digits
/// only, as the catalogue's.
pub fn configure(args: &crate::cli::Args) -> Result<Option<&'static Request>, String> {
    if !args.has(FLAG) {
        return Ok(None);
    }
    let id = args.operand(FLAG).ok_or("--test-live <template id>")?;
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return Err(format!("Invalid template identifier: {id}"));
    }
    let root = match args.operand(ROOT_FLAG) {
        Some(root) => PathBuf::from(root),
        None => crate::marketplace::template_page::catalog_root().ok_or("The marketplace-local folder wasn't found: give it with --marketplace-root <folder>.")?,
    };
    let request = Request { id: id.to_string(), root, sdk: args.operand(SDK_FLAG).map(PathBuf::from) };
    Ok(Some(REQUEST.get_or_init(|| request)))
}

pub fn request() -> Option<&'static Request> {
    REQUEST.get()
}

/// Where each template's compiled app is kept.
pub fn cache_root() -> PathBuf {
    crate::brand::cache_dir().join("test-live")
}

/// Where the Test Live instance keeps its window's state (not the main window's file, which it would overwrite).
pub fn window_state_path() -> PathBuf {
    crate::brand::data_dir().join("test-live-window.ron")
}

// ---------------------------------------------------------------- the template page's side

/// A Test Live window started from the template page.
#[derive(Default)]
pub struct Instance {
    running: AtomicBool,
    /// Why the window stopped, when it didn't close normally (its log's last lines).
    failure: Mutex<Option<String>>,
}

impl Instance {
    pub fn running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }

    /// The window's failure, said once.
    pub fn take_failure(&self) -> Option<String> {
        self.failure.lock().unwrap().take()
    }
}

/// Starts a Test Live instance for template `id`.
pub fn launch(id: &str, root: &Path, custom_sdk: &str) -> Result<Arc<Instance>, String> {
    let exe = std::env::current_exe().map_err(|e| format!("FullApp's program wasn't found: {e}"))?;
    let mut command = std::process::Command::new(exe);
    command.arg(FLAG).arg(id).arg(ROOT_FLAG).arg(root);
    if !custom_sdk.trim().is_empty() {
        command.arg(SDK_FLAG).arg(custom_sdk.trim());
    }
    // The instance's own messages (its steps and Flutter's output) go to a log beside its build, for a report.
    let _ = std::fs::create_dir_all(cache_root());
    let log_path = cache_root().join(format!("{id}.log"));
    match std::fs::File::create(&log_path).and_then(|f| Ok((f.try_clone()?, f))) {
        Ok((out, err)) => command.stdout(out).stderr(err),
        Err(_) => command.stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()),
    };
    command.stdin(std::process::Stdio::null());
    let mut child = command.spawn().map_err(|e| format!("Test Live couldn't start a FullApp window: {e}"))?;
    let instance = Arc::new(Instance { running: AtomicBool::new(true), ..Default::default() });
    let watched = instance.clone();
    std::thread::Builder::new()
        .name("test-live-instance".into())
        .spawn(move || {
            let status = child.wait();
            if !status.as_ref().is_ok_and(|s| s.success()) {
                let log = std::fs::read_to_string(&log_path).unwrap_or_default();
                *watched.failure.lock().unwrap() = Some(stopped_message(&status.map(|s| s.to_string()).unwrap_or_else(|e| e.to_string()), &log));
            }
            watched.running.store(false, Ordering::Relaxed);
        })
        .map_err(|e| e.to_string())?;
    Ok(instance)
}

/// The template page's message for a Test Live window that stopped on its own: how, and its log's last lines (a
/// window that couldn't open says why there, e.g. a graphics library missing).
pub fn stopped_message(status: &str, log: &str) -> String {
    let tail: Vec<&str> = log.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("note: run with")).collect();
    let tail = tail[tail.len().saturating_sub(4)..].join("\n");
    if tail.is_empty() {
        format!("The Test Live window stopped ({status}).")
    } else {
        format!("The Test Live window stopped ({status}):\n{tail}")
    }
}

// ---------------------------------------------------------------- the instance

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Step {
    Import,
    Waiting,
    Prepare,
    Export,
    Packages,
    Compile,
    Backend,
    Serve,
    Ready,
}

const STEPS: [(Step, &str); 7] = [
    (Step::Import, "Import the template"),
    (Step::Prepare, "Prepare the Flutter project"),
    (Step::Export, "Export the Flutter code"),
    (Step::Packages, "Get packages"),
    (Step::Compile, "Compile the web app"),
    (Step::Backend, "Start the local backend"),
    (Step::Serve, "Open it in the browser"),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FailureKind {
    Import,
    Sdk,
    Build,
}

#[derive(Clone, Debug)]
pub struct Failure {
    pub kind: FailureKind,
    pub title: String,
    pub detail: String,
}

#[derive(Default)]
struct Job {
    step: Option<Step>,
    lines: Vec<String>,
    /// The web build, and whether it came from the cache.
    result: Option<Result<(PathBuf, bool), String>>,
}

type Imported = Result<(Project, crate::import::flutterflow::Report), String>;

pub struct TestLive {
    pub id: String,
    pub name: String,
    /// The temporary project's folder, removed with the instance.
    temp: PathBuf,
    import: Option<JoinHandle<Imported>>,
    pub imported: Option<String>,
    sdk_override: Option<PathBuf>,
    sdk_field: String,
    job: Arc<Mutex<Job>>,
    cancel: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
    server: Option<crate::run::dart_preview::PreviewServer>,
    pub url: Option<String>,
    pub failure: Option<Failure>,
    pub cached: bool,
    browser_opened: bool,
    began: Instant,
    elapsed: Option<Duration>,
    show_log: bool,
    /// The local backend (crate::run::local_backend) of a template without its own Firebase or Supabase: starting, then
    /// running while the window is open.
    backend_starting: Option<crate::run::local_backend::Starting>,
    pub backend: Option<crate::run::local_backend::Session>,
    /// The web app compiled, served once the backend has started.
    pending_web: Option<(PathBuf, bool)>,
    /// The web app served (its folder).
    web_dir: Option<PathBuf>,
}

impl TestLive {
    /// Starts importing the template (the build follows once the project is read).
    pub fn start(request: &Request) -> Self {
        sweep_stale_instances();
        let temp = std::env::temp_dir().join(format!("fullapp-test-live-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&temp);
        let _ = std::fs::create_dir_all(&temp);
        let name = crate::marketplace::template_page::listing_name(&request.root, &request.id).unwrap_or_else(|| request.id.clone());
        let job = Arc::new(Mutex::new(Job { step: Some(Step::Import), ..Default::default() }));
        let source = request.root.join("templates").join(format!("{}.pbtxt", request.id));
        say(&job, format!("Test Live: importing {name} ({})", source.display()));
        let (root, id) = (request.root.clone(), request.id.clone());
        let import = std::thread::Builder::new()
            .name("test-live-import".into())
            .stack_size(16 * 1024 * 1024)
            .spawn(move || -> Imported {
                if !source.is_file() {
                    return Err(format!("{} isn't in the marketplace folder: this template can't be imported.", source.display()));
                }
                crate::marketplace::template_page::import(&root, &id)
            })
            .ok();
        let failure = import.is_none().then(|| Failure { kind: FailureKind::Import, title: "Import failed".into(), detail: "The import couldn't start.".into() });
        Self {
            id: request.id.clone(),
            name,
            temp,
            import,
            imported: None,
            sdk_override: request.sdk.clone(),
            sdk_field: request.sdk.as_ref().map(|p| p.display().to_string()).unwrap_or_default(),
            job,
            cancel: Arc::new(AtomicBool::new(false)),
            worker: None,
            server: None,
            url: None,
            failure,
            cached: false,
            browser_opened: false,
            began: Instant::now(),
            elapsed: None,
            show_log: true,
            backend_starting: None,
            backend: None,
            pending_web: None,
            web_dir: None,
        }
    }

    pub fn step(&self) -> Option<Step> {
        self.job.lock().unwrap().step
    }

    pub fn lines(&self) -> Vec<String> {
        self.job.lock().unwrap().lines.clone()
    }

    pub fn building(&self) -> bool {
        self.worker.as_ref().is_some_and(|w| !w.is_finished())
    }

    fn fail(&mut self, kind: FailureKind, title: &str, detail: String) {
        // The step stays: the window marks it as the one that failed.
        say(&self.job, format!("Test Live: {title}: {detail}"));
        self.elapsed = Some(self.began.elapsed());
        self.failure = Some(Failure { kind, title: title.into(), detail });
    }

    /// The Flutter SDK to build with: the one given (command line or this window), else the one saved for Test Live,
    /// else the first found on this computer (as Local Run finds them).
    fn sdk(&self) -> Result<PathBuf, String> {
        if let Some(sdk) = &self.sdk_override {
            return if sdk.join("bin/flutter").exists() {
                Ok(sdk.clone())
            } else {
                Err(format!("{} isn't a Flutter SDK folder (it has no bin/flutter).", sdk.display()))
            };
        }
        let saved = std::fs::read_to_string(saved_sdk_file()).unwrap_or_default();
        crate::run::localrun::detect_sdks(saved.trim())
            .into_iter()
            .next()
            .map(|sdk| sdk.path)
            .ok_or_else(|| "Test Live compiles the template with Flutter, and no Flutter SDK was found on this computer.".into())
    }

    /// Compiles (or takes from the cache) the open temporary project.
    fn start_build(&mut self, project: &Project, ctx: &egui::Context) {
        if self.building() {
            return;
        }
        self.failure = None;
        self.server = None;
        self.url = None;
        self.browser_opened = false;
        self.began = Instant::now();
        self.elapsed = None;
        self.job.lock().unwrap().step = Some(Step::Prepare);
        let sdk = match self.sdk() {
            Ok(sdk) => sdk,
            Err(error) => return self.fail(FailureKind::Sdk, "Flutter SDK not found", error),
        };
        self.cancel = Arc::new(AtomicBool::new(false));
        self.job.lock().unwrap().result = None;
        self.pending_web = None;
        // The local backend starts while Flutter compiles (crate::run::local_backend).
        if self.backend.is_none() && self.backend_starting.is_none() && (crate::run::local_backend::firebase(project) || crate::run::local_backend::supabase(project)) {
            self.start_backend(project, false);
        }
        let (job, cancel, project, id, ctx) = (self.job.clone(), self.cancel.clone(), project.clone(), self.id.clone(), ctx.clone());
        say(&job, format!("{SDK_LINE}{}", sdk.display()));
        self.worker = std::thread::Builder::new()
            .name("test-live-build".into())
            .spawn(move || {
                let result = compile(&project, &sdk, &cache_root().join(&id), &cancel, &job, &ctx);
                job.lock().unwrap().result = Some(result);
                ctx.request_repaint();
            })
            .ok();
    }

    /// Starts the local backend in the background (`install_first`: its tools installed before).
    fn start_backend(&mut self, project: &Project, install_first: bool) {
        let job = self.job.clone();
        self.backend = None;
        self.backend_starting = Some(crate::run::local_backend::Starting::spawn(project.clone(), Arc::new(move |line| say(&job, line)), install_first));
    }

    /// Whether the backend is still starting (taken in when it has).
    fn backend_pending(&mut self) -> bool {
        if let Some(starting) = &self.backend_starting {
            match starting.take() {
                Some(session) => {
                    self.backend = Some(session);
                    self.backend_starting = None;
                    if let (Some(session), Some(web)) = (&self.backend, &self.web_dir) {
                        // Started again (the tools installed): the app served reads the new ports at its next load.
                        let _ = session.write_config(web);
                    }
                }
                None => return true,
            }
        }
        false
    }

    /// Takes in the import and the build when they finish (every frame).
    pub fn tick(app: &mut FlowApp, ctx: &egui::Context) {
        let Some(live) = app.test_live.as_mut() else { return };
        if live.import.as_ref().is_some_and(|job| job.is_finished()) {
            let result = live.import.take().unwrap().join().unwrap_or_else(|_| Err("The template importer stopped.".into()));
            match result {
                Err(error) => live.fail(FailureKind::Import, "Import failed", error),
                Ok((project, report)) => {
                    let summary = format!(
                        "{} pages, {} components, {} actions ({} skipped)",
                        report.pages, report.components, report.actions, report.actions_skipped
                    );
                    say(&live.job, format!("Test Live: imported {summary}"));
                    live.imported = Some(summary);
                    // The temporary project's file: its media are found from it. It isn't in the projects folder, so
                    // the person's project list never shows it, and the instance never saves it again.
                    let file = live.temp.join("project.json");
                    if let Err(error) = save_project(&file, &project) {
                        say(&live.job, format!("Test Live: the temporary project wasn't written ({error}); media may be missing."));
                    }
                    crate::render::media::set_project_file(Some(&file));
                    app.no_save = true;
                    app.open_project(project, Some(file));
                    // Shown by this window only: no builder, nothing to save or to ask about when it closes.
                    app.no_save = true;
                    app.view = View::Dashboard;
                    app.dirty_at = None;
                    app.start_test_preview();
                    let project = app.project.clone();
                    if let Some(live) = app.test_live.as_mut() {
                        live.start_build(&project, ctx);
                    }
                }
            }
            ctx.request_repaint();
            return;
        }
        let mut result = live.job.lock().unwrap().result.take();
        // The compiled app waits for the local backend: its ports go beside it before it is served.
        if let Some(Ok(web)) = &result {
            if live.backend_pending() {
                live.pending_web = Some(web.clone());
                live.job.lock().unwrap().step = Some(Step::Backend);
                result = None;
            }
        }
        if result.is_none() && live.pending_web.is_some() && !live.backend_pending() {
            result = live.pending_web.take().map(Ok);
        }
        if result.is_none() && live.backend_starting.is_some() && !live.building() {
            live.backend_pending();
        }
        match result {
            None => {}
            Some(Err(error)) => {
                let title = if error.contains("cancelled") { "Build stopped" } else { "Build failed" };
                // Flutter's own errors, first: "See build output" alone doesn't say what to fix.
                let lines = live.lines();
                // This build's output only: it starts where its SDK line was written.
                let from = lines.iter().rposition(|l| l.starts_with(SDK_LINE)).unwrap_or(0);
                let (errors, total) = compiler_errors(&lines[from..]);
                let detail = if errors.is_empty() {
                    error
                } else {
                    let more = if total > errors.len() { format!("\n… {total} errors in all (build log).") } else { String::new() };
                    format!("{error}\n\n{}{more}", errors.join("\n"))
                };
                live.fail(FailureKind::Build, title, detail);
            }
            Some(Ok((web, cached))) => {
                live.job.lock().unwrap().step = Some(Step::Serve);
                live.web_dir = Some(web.clone());
                // A configuration left by an earlier run: not this one's ports.
                if live.backend.is_none() {
                    let _ = std::fs::remove_file(web.join(crate::run::local_backend::CONFIG_FILE));
                }
                if let Some(session) = &live.backend {
                    if let Err(error) = session.write_config(&web) {
                        say(&live.job, format!("Local backend: its configuration wasn't written beside the app ({error})."));
                    }
                }
                match crate::run::dart_preview::PreviewServer::start(&web) {
                    Err(error) => live.fail(FailureKind::Build, "The app couldn't be served", error.to_string()),
                    Ok(server) => {
                        live.cached = cached;
                        live.url = Some(server.url.clone());
                        say(&live.job, format!("Test Live: serving {}", server.url));
                        live.server = Some(server);
                        live.elapsed = Some(live.began.elapsed());
                        live.job.lock().unwrap().step = Some(Step::Ready);
                        if !live.browser_opened {
                            live.browser_opened = true;
                            live.open_browser();
                        }
                    }
                }
            }
        }
        if live.import.is_some() || live.building() || live.backend_starting.is_some() || live.pending_web.is_some() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }

    fn open_browser(&self) {
        if let Some(url) = &self.url {
            if !crate::run::dart_preview::open_in_browser(url) {
                say(&self.job, format!("Test Live: no browser could be opened; open {url} yourself."));
            }
        }
    }

    /// Stops the build and the server, and removes the temporary project.
    fn shut_down(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
        self.server = None;
        // The emulators stop with the last window using them; the local Supabase with this one.
        self.backend = None;
        self.backend_starting = None;
        if let Some(worker) = self.worker.take() {
            // Flutter is stopped by the worker when it sees the cancel flag (at most a few tenths of a second).
            let began = Instant::now();
            while !worker.is_finished() && began.elapsed() < Duration::from_secs(5) {
                std::thread::sleep(Duration::from_millis(25));
            }
        }
        let _ = std::fs::remove_dir_all(&self.temp);
    }
}

impl Drop for TestLive {
    fn drop(&mut self) {
        self.shut_down();
    }
}

fn say(job: &Mutex<Job>, line: String) {
    println!("{line}");
    let _ = std::io::stdout().flush();
    let mut job = job.lock().unwrap();
    job.lines.push(line);
    if job.lines.len() > 4000 {
        job.lines.drain(..1000);
    }
}

/// The compiler's and pub's errors in Flutter's output, one line each and each message once (its first place), with
/// how many errors there are in all. Dart prints `lib/x.dart:12:5: Error: …` on one line, or the place on the line
/// before the message (dart2js).
pub fn compiler_errors(lines: &[String]) -> (Vec<String>, usize) {
    const SHOWN: usize = 6;
    let place = |l: &str| {
        let l = l.trim();
        l.ends_with(':') && l.contains(".dart:") && l[..l.len() - 1].rsplit(':').take(2).all(|n| n.parse::<u32>().is_ok())
    };
    let mut shown: Vec<String> = vec![];
    let mut messages: Vec<String> = vec![];
    let mut total = 0;
    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        let (location, message) = if let Some(message) = trimmed.strip_prefix("Error: ") {
            let before = i.checked_sub(1).map(|j| lines[j].trim()).filter(|l| place(l));
            (before.map(|l| l.trim_end_matches(':').to_string()), message.to_string())
        } else if let Some((location, message)) = trimmed.split_once(": Error: ") {
            (Some(location.to_string()), message.to_string())
        } else if trimmed.contains("version solving failed") || trimmed.starts_with("Because ") {
            (None, trimmed.to_string())
        } else {
            continue;
        };
        // Flutter's closing words, not an error of the code.
        if location.is_none() && (message.starts_with("Compilation failed") || message.starts_with("Failed to compile")) {
            continue;
        }
        total += 1;
        if !messages.contains(&message) && shown.len() < SHOWN {
            shown.push(match location {
                Some(location) => format!("{location}: {message}"),
                None => message.clone(),
            });
            messages.push(message);
        }
    }
    (shown, total)
}

fn saved_sdk_file() -> PathBuf {
    crate::brand::data_dir().join("test-live-flutter-sdk")
}

/// Temporary projects of Test Live instances that ended without cleaning up (killed, crashed).
fn sweep_stale_instances() {
    let Ok(entries) = std::fs::read_dir(std::env::temp_dir()) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let Some(pid) = name.strip_prefix("fullapp-test-live-").and_then(|p| p.parse::<u32>().ok()) else { continue };
        if pid != std::process::id() && !pid_alive(pid) {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

fn pid_alive(pid: u32) -> bool {
    #[cfg(target_os = "linux")]
    {
        Path::new("/proc").join(pid.to_string()).exists()
    }
    #[cfg(not(target_os = "linux"))]
    {
        std::process::Command::new("kill")
            .args(["-0", &pid.to_string()])
            .stderr(std::process::Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    }
}

// ---------------------------------------------------------------- the build and its cache

/// One template's build folder at a time: a second instance of the same template waits for the first.
struct Lock(PathBuf);

impl Lock {
    fn acquire(dir: &Path, cancel: &AtomicBool, job: &Mutex<Job>, ctx: &egui::Context) -> Result<Self, String> {
        let path = dir.join("lock");
        let mine = dir.join(format!("lock.{}", std::process::id()));
        std::fs::write(&mine, std::process::id().to_string()).map_err(|e| e.to_string())?;
        let mut said = false;
        let result = loop {
            // A hard link is made whole or not at all: the lock always holds its owner's process id.
            match std::fs::hard_link(&mine, &path) {
                Ok(()) => break Ok(Self(path)),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                    let owner = std::fs::read_to_string(&path).ok().and_then(|t| t.trim().parse::<u32>().ok());
                    if owner.is_none_or(|pid| pid == std::process::id() || !pid_alive(pid)) {
                        let _ = std::fs::remove_file(&path);
                        continue;
                    }
                    if !said {
                        said = true;
                        job.lock().unwrap().step = Some(Step::Waiting);
                        say(job, "Another Test Live window is building this template: waiting for it to finish…".into());
                        ctx.request_repaint();
                    }
                    if cancel.load(Ordering::Relaxed) {
                        break Err("Build cancelled.".into());
                    }
                    std::thread::sleep(Duration::from_millis(300));
                }
                Err(error) => break Err(format!("The build folder can't be locked: {error}")),
            }
        };
        let _ = std::fs::remove_file(&mine);
        result
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// What the build depends on: the Flutter project FullApp exported (its code, assets and web files) and the Flutter
/// SDK. Taken from the files rather than from the project, whose widget ids depend on what the instance loaded before.
pub fn cache_key(app: &Path, sdk: &Path) -> String {
    use sha2::{Digest, Sha256};
    // Written by Flutter, pub or the build: not the template's.
    const SKIPPED: [&str; 8] = ["build", ".dart_tool", ".fullapp", ".idea", "pubspec.lock", ".flutter-plugins", ".flutter-plugins-dependencies", ".metadata"];
    let mut hash = Sha256::new();
    let sdk_version = std::fs::read_to_string(sdk.join("version")).unwrap_or_default();
    for part in [CACHE_FORMAT, &sdk.display().to_string(), sdk_version.trim()] {
        hash.update(part.as_bytes());
        hash.update([0]);
    }
    let mut files = vec![];
    let mut stack = vec![app.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if dir == app && SKIPPED.contains(&name.as_str()) {
                continue;
            }
            match entry.file_type() {
                Ok(t) if t.is_dir() => stack.push(path),
                Ok(t) if t.is_file() => files.push(path),
                _ => {}
            }
        }
    }
    files.sort();
    for file in files {
        hash.update(file.strip_prefix(app).unwrap_or(&file).to_string_lossy().as_bytes());
        hash.update([0]);
        hash.update(std::fs::read(&file).unwrap_or_default());
        hash.update([0]);
    }
    hash.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// The template's web app in `dir/app/build/web`. The code is exported into the template's Flutter project; when it
/// is what the last build compiled, with the same SDK, that build is taken as it is, else Flutter builds again in
/// the same project (its packages and Dart caches make that faster than the first time).
fn compile(project: &Project, sdk: &Path, dir: &Path, cancel: &AtomicBool, job: &Mutex<Job>, ctx: &egui::Context) -> Result<(PathBuf, bool), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let _lock = Lock::acquire(dir, cancel, job, ctx)?;
    let step = |s: Step| {
        job.lock().unwrap().step = Some(s);
        ctx.request_repaint();
    };
    let mut log = |line: String| {
        say(job, line);
        ctx.request_repaint();
    };
    step(Step::Prepare);
    let app = dir.join("app");
    let web = app.join("build/web");
    let stamp = dir.join("stamp");
    let built = |web: &Path| web.join("index.html").is_file() && web.join("main.dart.js").is_file();
    crate::run::dart_preview::validate(project)?;
    if !app.join("pubspec.yaml").is_file() || !app.join("web").is_dir() {
        let _ = std::fs::remove_dir_all(&app);
        let _ = std::fs::remove_file(&stamp);
        std::fs::create_dir_all(&app).map_err(|e| e.to_string())?;
        crate::run::dart_preview::run(sdk, &app, &["create", "--platforms=web", "--no-pub", "--empty", "--project-name", &project.package_name, "."], cancel, &mut log)?;
    } else {
        // The pages of an earlier conversion go: only this project's code is compiled.
        let _ = std::fs::remove_dir_all(app.join("lib"));
    }
    step(Step::Export);
    log("Exporting the Flutter code…".into());
    let written = crate::export::codegen::export(project, &app).map_err(|e| format!("Code export failed: {e}"))?;
    let _ = std::fs::remove_file(app.join("test/widget_test.dart"));
    log(format!("Exported {written} files."));
    let key = cache_key(&app, sdk);
    if std::fs::read_to_string(&stamp).is_ok_and(|s| s.trim() == key) && built(&web) {
        // Touched: the cache keeps the templates tested last.
        let _ = std::fs::write(&stamp, &key);
        log("Test Live: this code was already compiled; using the cached build.".into());
        return Ok((web, true));
    }
    let _ = std::fs::remove_file(&stamp);
    step(Step::Packages);
    // Cached packages make a Test Live work offline; pub.dev is asked only when the cache can't satisfy the template.
    if crate::run::dart_preview::run(sdk, &app, &["pub", "get", "--offline"], cancel, &mut log).is_err() {
        if cancel.load(Ordering::Relaxed) {
            return Err("Build cancelled.".into());
        }
        log("Some packages aren't cached on this computer. Trying pub.dev…".into());
        if let Err(why) = crate::run::dart_preview::run(sdk, &app, &["pub", "get"], cancel, &mut log) {
            // The template's own dependencies may not resolve with the packages the export pins: at any version.
            let relaxed = std::fs::read_to_string(app.join("pubspec.yaml")).ok().and_then(|t| crate::export::codegen::relaxed_pubspec(&t, project));
            let Some(text) = relaxed.filter(|_| !cancel.load(Ordering::Relaxed)) else { return Err(why) };
            log("The template's own packages don't resolve at their versions: trying them at any version…".into());
            std::fs::write(app.join("pubspec.yaml"), text).map_err(|e| e.to_string())?;
            crate::run::dart_preview::run(sdk, &app, &["pub", "get"], cancel, &mut log)?;
        }
    }
    step(Step::Compile);
    crate::run::dart_preview::run(sdk, &app, &["build", "web", "--release", "--no-pub", "--no-web-resources-cdn", "--no-tree-shake-icons"], cancel, &mut log)?;
    if !built(&web) {
        return Err("Flutter finished without producing the web app.".into());
    }
    std::fs::write(&stamp, &key).map_err(|e| e.to_string())?;
    log("Dart compilation succeeded.".into());
    prune(dir);
    Ok((web, false))
}

/// Keeps the [`KEEP_BUILDS`] templates tested last (each holds a Flutter project, its Dart caches and its build).
fn prune(current: &Path) {
    let Some(root) = current.parent() else { return };
    let Ok(entries) = std::fs::read_dir(root) else { return };
    let mut builds: Vec<(std::time::SystemTime, PathBuf)> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir() && p != current)
        .map(|p| (std::fs::metadata(p.join("stamp")).and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH), p))
        .collect();
    builds.sort_by(|a, b| b.0.cmp(&a.0));
    for (_, dir) in builds.into_iter().skip(KEEP_BUILDS - 1) {
        let busy = std::fs::read_to_string(dir.join("lock")).ok().and_then(|t| t.trim().parse::<u32>().ok()).is_some_and(pid_alive);
        if !busy {
            let _ = std::fs::remove_dir_all(&dir);
            let _ = std::fs::remove_file(dir.with_extension("log"));
        }
    }
}

// ---------------------------------------------------------------- the window

fn step_label(step: Step) -> &'static str {
    if step == Step::Backend {
        return "Starting the local backend";
    }
    match step {
        Step::Waiting => "Waiting for another Test Live window",
        s => STEPS.iter().find(|(x, _)| *x == s).map(|(_, l)| *l).unwrap_or("Running"),
    }
}

fn duration(d: Duration) -> String {
    let s = d.as_secs();
    if s < 60 { format!("{s} s") } else { format!("{} min {:02} s", s / 60, s % 60) }
}

/// The Test Live window: its bar, the built-in preview of the template and the compiled app's progress and log.
pub fn draw(app: &mut FlowApp, ctx: &egui::Context) {
    TestLive::tick(app, ctx);
    let Some(live) = app.test_live.as_ref() else { return };
    let step = live.step();
    let status = match (&live.failure, step) {
        (Some(f), _) => (f.title.clone(), RED),
        (None, Some(Step::Ready)) => ("Running".to_string(), GREEN),
        (None, Some(s)) => (format!("{}…", step_label(s)), YELLOW),
        (None, None) => ("Stopped".to_string(), MUTED),
    };
    let mut rebuild = false;
    let mut close = false;
    egui::TopBottomPanel::top("test-live-bar")
        .exact_height(56.0)
        .frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin::symmetric(16, 0)))
        .show(ctx, |ui| {
            ui.horizontal_centered(|ui| {
                let (mark, _) = ui.allocate_exact_size(vec2(24.0, 24.0), egui::Sense::hover());
                crate::brand::paint_mark(ui.painter(), mark, TEXT, ACCENT);
                ui.add_space(6.0);
                ui.label(RichText::new("Test Live").size(16.0).strong().color(TEXT));
                ui.label(RichText::new("·").size(16.0).color(MUTED));
                ui.label(RichText::new(&live.name).size(16.0).color(TEXT));
                ui.add_space(10.0);
                // The status pill, sized to its text.
                let font = egui::FontId::proportional(12.0);
                let width = ui.painter().layout_no_wrap(status.0.clone(), font.clone(), status.1).size().x + 22.0;
                let (pill, _) = ui.allocate_exact_size(vec2(width, 22.0), egui::Sense::hover());
                ui.painter().rect_filled(pill, 11, status.1.gamma_multiply(0.16));
                ui.painter().text(pill.center(), egui::Align2::CENTER_CENTER, &status.0, font, status.1);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    close = ui.add(egui::Button::new("Close").min_size(vec2(72.0, 30.0)).corner_radius(7))
                        .on_hover_text("Stops the app and removes the temporary project.").clicked();
                    let can_rebuild = live.imported.is_some() && !live.building();
                    rebuild = ui.add_enabled(can_rebuild, egui::Button::new("Rebuild").min_size(vec2(84.0, 30.0)).corner_radius(7))
                        .on_hover_text("Compiles the template again (the cached build is used when nothing changed).").clicked();
                    if let Some(url) = &live.url {
                        if ui.add(egui::Button::new(RichText::new("Open in browser").color(Color32::WHITE)).fill(ACCENT).min_size(vec2(132.0, 30.0)).corner_radius(7))
                            .on_hover_text(url).clicked() {
                            live.open_browser();
                        }
                    }
                });
            });
        });
    let mut sdk_choice: Option<PathBuf> = None;
    let mut install_backend = false;
    let mut sdk_field = live.sdk_field.clone();
    let mut show_log = live.show_log;
    egui::SidePanel::right("test-live-build")
        .exact_width(440.0)
        .resizable(false)
        .frame(egui::Frame::new().fill(PANEL).stroke(egui::Stroke::new(1.0, BORDER)).inner_margin(egui::Margin::same(18)))
        .show(ctx, |ui| {
            ui.label(RichText::new("Compiled app").size(15.0).strong().color(TEXT));
            ui.label(RichText::new("The template's Flutter code, compiled for the web and served on this computer.").size(12.0).color(MUTED));
            ui.add_space(12.0);
            for (s, label) in STEPS {
                let current = step == Some(s) || (s == Step::Prepare && step == Some(Step::Waiting));
                let done = step.is_some_and(|c| c > s) && !current || (s == Step::Import && live.imported.is_some());
                let failed = live.failure.is_some() && current;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    let (icon, _) = ui.allocate_exact_size(vec2(16.0, 18.0), egui::Sense::hover());
                    if failed {
                        let (c, r, stroke) = (icon.center(), 4.0, egui::Stroke::new(1.6, RED));
                        ui.painter().line_segment([c - vec2(r, r), c + vec2(r, r)], stroke);
                        ui.painter().line_segment([c + vec2(-r, r), c + vec2(r, -r)], stroke);
                    } else if done {
                        ui.painter().text(icon.center(), egui::Align2::CENTER_CENTER, "✓", egui::FontId::proportional(14.0), GREEN);
                    } else if current && live.failure.is_none() {
                        egui::Spinner::new().size(13.0).color(ACCENT).paint_at(ui, icon.shrink(1.5));
                    } else {
                        ui.painter().circle_stroke(icon.center(), 5.0, egui::Stroke::new(1.0, MUTED));
                    }
                    let label = if current && step == Some(Step::Waiting) { step_label(Step::Waiting) } else { label };
                    ui.label(RichText::new(label).size(13.0).color(if done || current { TEXT } else { MUTED }));
                });
            }
            ui.add_space(8.0);
            let elapsed = live.elapsed.unwrap_or_else(|| live.began.elapsed());
            if let Some(url) = &live.url {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Running at").size(12.5).color(MUTED));
                    if ui.link(RichText::new(url).size(12.5)).clicked() {
                        live.open_browser();
                    }
                });
                ui.label(RichText::new(if live.cached { "Started from the cached build.".to_string() } else { format!("Compiled in {}.", duration(elapsed)) }).size(12.0).color(MUTED));
                ui.label(RichText::new("Closing this window stops the app.").size(12.0).color(MUTED));
            } else if live.failure.is_none() {
                ui.label(RichText::new(format!("{} elapsed. A first build takes a few minutes; the next ones start from the cache.", duration(elapsed))).size(12.0).color(MUTED));
            }
            if let Some(summary) = &live.imported {
                ui.label(RichText::new(format!("Imported: {summary}")).size(12.0).color(MUTED));
            }
            // The local backend (crate::run::local_backend): what runs, or what is missing and how to get it.
            if live.backend.is_some() || live.backend_starting.is_some() {
                ui.add_space(10.0);
                let (fill, stroke) = match &live.backend { Some(b) if b.problem.is_some() => (Color32::from_rgb(38, 32, 20), YELLOW.gamma_multiply(0.4)), _ => (Color32::from_rgb(22, 30, 38), BORDER) };
                egui::Frame::new().fill(fill).stroke(egui::Stroke::new(1.0, stroke)).corner_radius(8).inner_margin(12).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new("Local backend").strong().color(TEXT));
                    match &live.backend {
                        None => { ui.label(RichText::new("Starting the template's backend on this computer (no account needed)…").size(12.0).color(MUTED)); }
                        Some(b) => {
                            for line in &b.summary {
                                ui.add(egui::Label::new(RichText::new(line).size(12.0).color(TEXT)).wrap().selectable(true));
                            }
                            if let Some(problem) = &b.problem {
                                ui.add_space(4.0);
                                ui.add(egui::Label::new(RichText::new(problem).size(12.0).color(YELLOW)).wrap().selectable(true));
                                if b.needs_tools && ui.button("Install the local backend tools").on_hover_text("Downloads Node.js, Java and the Firebase CLI into FullApp's folder (no administrator rights), then starts the backend.").clicked() {
                                    install_backend = true;
                                }
                            }
                        }
                    }
                });
            }
            if let Some(failure) = &live.failure {
                ui.add_space(10.0);
                egui::Frame::new().fill(Color32::from_rgb(35, 24, 25)).stroke(egui::Stroke::new(1.0, RED.gamma_multiply(0.35))).corner_radius(8).inner_margin(12).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(&failure.title).strong().color(RED));
                    ui.add_space(4.0);
                    egui::ScrollArea::vertical().id_salt("test-live-error").max_height(150.0).show(ui, |ui| {
                        ui.add(egui::Label::new(RichText::new(&failure.detail).size(12.0).color(TEXT)).wrap().selectable(true));
                    });
                    match failure.kind {
                        FailureKind::Sdk => {
                            ui.add_space(6.0);
                            ui.label(RichText::new("Install Flutter (flutter.dev), or set up Flutter in Local Run, or give the folder where it is installed:").size(12.0).color(MUTED));
                            ui.add(egui::TextEdit::singleline(&mut sdk_field).hint_text("/path/to/flutter").desired_width(f32::INFINITY));
                            ui.horizontal(|ui| {
                                if ui.button("Choose…").clicked() {
                                    if let Some(folder) = crate::studio::file_dialog::FileDialog::new().pick_folder() {
                                        sdk_field = folder.display().to_string();
                                    }
                                }
                                if ui.add_enabled(!sdk_field.trim().is_empty(), egui::Button::new("Use this SDK")).clicked() {
                                    sdk_choice = Some(PathBuf::from(sdk_field.trim()));
                                }
                            });
                        }
                        FailureKind::Build => {
                            ui.add_space(6.0);
                            ui.label(RichText::new("The template's converted code doesn't compile yet: the build log below shows the first errors.").size(12.0).color(MUTED));
                        }
                        FailureKind::Import => {}
                    }
                });
                if failure.kind != FailureKind::Import {
                    ui.add_space(6.0);
                    rebuild |= ui.add_enabled(live.imported.is_some(), egui::Button::new("Retry")).clicked();
                }
            }
            ui.add_space(12.0);
            let lines = live.lines();
            ui.horizontal(|ui| {
                let (arrow, _) = ui.allocate_exact_size(vec2(10.0, 16.0), egui::Sense::hover());
                let c = arrow.center();
                let points = if show_log {
                    vec![c + vec2(-4.0, -2.0), c + vec2(4.0, -2.0), c + vec2(0.0, 3.0)]
                } else {
                    vec![c + vec2(-2.0, -4.0), c + vec2(3.0, 0.0), c + vec2(-2.0, 4.0)]
                };
                ui.painter().add(egui::Shape::convex_polygon(points, TEXT, egui::Stroke::NONE));
                if ui.add(egui::Label::new(RichText::new(format!("Build log ({} lines)", lines.len())).size(13.0).strong().color(TEXT)).sense(egui::Sense::click())).clicked() {
                    show_log = !show_log;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Copy").on_hover_text("Copies the whole log").clicked() {
                        ui.ctx().copy_text(lines.join("\n"));
                    }
                });
            });
            if show_log {
                egui::Frame::new().fill(BG).stroke(egui::Stroke::new(1.0, BORDER)).corner_radius(6).inner_margin(8).show(ui, |ui| {
                    egui::ScrollArea::both().id_salt("test-live-log").stick_to_bottom(true).auto_shrink([false, false]).show(ui, |ui| {
                        let text = lines.iter().rev().take(600).rev().cloned().collect::<Vec<_>>().join("\n");
                        ui.add(egui::Label::new(RichText::new(text).monospace().size(11.0).color(MUTED)).extend().selectable(true));
                    });
                });
            }
        });
    egui::CentralPanel::default().frame(egui::Frame::new().fill(Color32::from_rgb(0x10, 0x11, 0x14))).show(ctx, |ui| {
        let full = ui.max_rect();
        if app.preview.running.is_some() {
            ui.scope_builder(egui::UiBuilder::new().max_rect(full.shrink2(vec2(0.0, 0.0)).with_min_y(full.top() + 30.0)), |ui| crate::editor::canvas::preview_body(&mut app.canvas, &mut app.preview, &mut app.dart_preview, &mut app.editor, ui));
            crate::editor::canvas::preview_quick_toggles(&mut app.canvas, ui, full);
            ui.painter().text(egui::pos2(full.center().x, full.top() + 16.0), egui::Align2::CENTER_CENTER,
                "Built-in preview — the compiled app opens in your browser", egui::FontId::proportional(12.0), MUTED);
        } else if let Some(live) = app.test_live.as_ref() {
            let center = full.center();
            if live.failure.is_some() {
                ui.painter().text(center, egui::Align2::CENTER_CENTER, "The template couldn't be opened.", egui::FontId::proportional(15.0), MUTED);
            } else {
                egui::Spinner::new().size(28.0).color(ACCENT).paint_at(ui, egui::Rect::from_center_size(center - vec2(0.0, 30.0), vec2(28.0, 28.0)));
                ui.painter().text(center + vec2(0.0, 10.0), egui::Align2::CENTER_CENTER, format!("Importing {}…", live.name), egui::FontId::proportional(15.0), TEXT);
            }
        }
    });
    let project = app.project.clone();
    if let Some(live) = app.test_live.as_mut() {
        live.show_log = show_log;
        live.sdk_field = sdk_field;
        if let Some(sdk) = sdk_choice {
            if sdk.join("bin/flutter").exists() {
                // Remembered for the next Test Live windows.
                let saved = saved_sdk_file();
                if let Err(error) = saved.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|_| std::fs::write(&saved, sdk.display().to_string())) {
                    say(&live.job, format!("Test Live: the Flutter SDK folder wasn't remembered ({error})."));
                }
                live.sdk_override = Some(sdk);
                rebuild = true;
            } else {
                live.fail(FailureKind::Sdk, "Flutter SDK not found", format!("{} isn't a Flutter SDK folder (it has no bin/flutter).", sdk.display()));
            }
        }
        if rebuild && live.imported.is_some() {
            live.start_build(&project, ctx);
        }
        if install_backend {
            live.start_backend(&project, true);
        }
    }
    if close {
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("fullapp-test-live-tests-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn args(list: &[&str]) -> crate::cli::Args {
        crate::cli::Args::new(list.iter().map(|s| s.to_string()).collect())
    }

    #[test]
    fn a_failed_build_says_the_compiler_errors() {
        let lines = args(&[
            "Target dart2js failed: ProcessException: Process exited abnormally with exit code 1:",
            "lib/core/app_theme.dart:184:35:",
            "Error: Member not found: 'GoogleFonts.brazila'.",
            "        displayLarge: GoogleFonts.brazila(color: colors.primaryText),",
            "lib/core/app_theme.dart:185:36:",
            "Error: Member not found: 'GoogleFonts.brazila'.",
            "lib/pages/home.dart:12:5: Error: Undefined name 'x'.",
            "Because app depends on foo ^9.0.0 which doesn't match any versions, version solving failed.",
            "Compiling lib/main.dart for the Web...",
            "Error: Compilation failed.",
            "Error: Failed to compile application for the Web.",
        ]);
        let (errors, total) = compiler_errors(lines.words());
        assert_eq!(total, 4);
        assert_eq!(errors, [
            "lib/core/app_theme.dart:184:35: Member not found: 'GoogleFonts.brazila'.",
            "lib/pages/home.dart:12:5: Undefined name 'x'.",
            "Because app depends on foo ^9.0.0 which doesn't match any versions, version solving failed.",
        ]);
        assert_eq!(compiler_errors(args(&["flutter build web", "Built build/web"]).words()), (vec![], 0));
    }

    #[test]
    fn a_window_that_stopped_says_why() {
        let log = "Test Live: importing Meal Planner\n\nthread 'main' panicked at x11.rs:59:28:\nLibrary libxkbcommon-x11.so could not be loaded.\nnote: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n";
        assert_eq!(
            stopped_message("exit status: 101", log),
            "The Test Live window stopped (exit status: 101):\nTest Live: importing Meal Planner\nthread 'main' panicked at x11.rs:59:28:\nLibrary libxkbcommon-x11.so could not be loaded."
        );
        assert_eq!(stopped_message("signal: 9 (SIGKILL)", ""), "The Test Live window stopped (signal: 9 (SIGKILL)).");
    }

    #[test]
    fn the_command_line_needs_a_catalogue_identifier() {
        assert!(configure(&args(&["fullapp"])).unwrap().is_none());
        assert!(configure(&args(&["fullapp", "--test-live"])).is_err());
        assert!(configure(&args(&["fullapp", "--test-live", "../etc", "--marketplace-root", "/m"])).is_err());
        assert!(configure(&args(&["fullapp", "--test-live", "--marketplace-root", "/m"])).is_err());
    }

    #[test]
    fn the_cache_key_follows_the_exported_code_and_the_sdk() {
        let dir = scratch("key");
        let (app, sdk) = (dir.join("app"), dir.join("sdk"));
        std::fs::create_dir_all(app.join("lib")).unwrap();
        std::fs::create_dir_all(&sdk).unwrap();
        std::fs::write(app.join("lib/main.dart"), "void main() {}").unwrap();
        std::fs::write(app.join("pubspec.yaml"), "name: x").unwrap();
        let key = cache_key(&app, &sdk);
        assert_eq!(key, cache_key(&app, &sdk));
        // What Flutter and pub write doesn't count.
        std::fs::create_dir_all(app.join("build/web")).unwrap();
        std::fs::write(app.join("build/web/main.dart.js"), "x").unwrap();
        std::fs::write(app.join("pubspec.lock"), "lock").unwrap();
        assert_eq!(key, cache_key(&app, &sdk));
        std::fs::write(app.join("lib/main.dart"), "void main() { run(); }").unwrap();
        let changed = cache_key(&app, &sdk);
        assert_ne!(key, changed, "other code compiles again");
        std::fs::write(sdk.join("version"), "9.9.9").unwrap();
        assert_ne!(changed, cache_key(&app, &sdk), "another Flutter version compiles again");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn an_unchanged_template_starts_from_its_cached_build() {
        let dir = scratch("cached");
        let sdk = dir.join("sdk");
        std::fs::create_dir_all(&sdk).unwrap();
        let project = crate::core::model::project_from_template("Travel App", "My App");
        let template = dir.join("template");
        let app = template.join("app");
        // A Flutter project as `flutter create` leaves it (no Flutter here: only the cache can answer).
        std::fs::create_dir_all(app.join("web")).unwrap();
        std::fs::write(app.join("pubspec.yaml"), "name: my_app").unwrap();
        let job = Mutex::new(Job::default());
        let ctx = egui::Context::default();
        let first = compile(&project, &sdk, &template, &AtomicBool::new(false), &job, &ctx);
        assert!(first.is_err(), "no Flutter to build with: {first:?}");
        assert!(app.join("lib/main.dart").is_file(), "the code is exported before the build");
        // As a build would leave it.
        let web = app.join("build/web");
        std::fs::create_dir_all(&web).unwrap();
        std::fs::write(web.join("index.html"), "<html>").unwrap();
        std::fs::write(web.join("main.dart.js"), "main()").unwrap();
        std::fs::write(template.join("stamp"), cache_key(&app, &sdk)).unwrap();
        let cached = compile(&project, &sdk, &template, &AtomicBool::new(false), &job, &ctx);
        assert_eq!(cached, Ok((web.clone(), true)));
        assert!(!template.join("lock").exists(), "the lock goes with the build");
        // Another project: other code, and Flutter is needed again.
        let mut other = project.clone();
        other.pages[0].name.push_str("Other");
        let result = compile(&other, &sdk, &template, &AtomicBool::new(false), &job, &ctx);
        assert!(result.is_err(), "{result:?}");
        assert!(!template.join("stamp").exists(), "a stale build isn't taken for the new one");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_lock_left_by_a_finished_process_is_taken_over() {
        let dir = scratch("lock");
        // No process has this id (above the Linux maximum).
        std::fs::write(dir.join("lock"), "4294967").unwrap();
        let job = Mutex::new(Job::default());
        let lock = Lock::acquire(&dir, &AtomicBool::new(false), &job, &egui::Context::default()).unwrap();
        assert_eq!(std::fs::read_to_string(dir.join("lock")).unwrap(), std::process::id().to_string());
        drop(lock);
        assert!(!dir.join("lock").exists());
        // Held by a running process (pid 1): a cancelled wait gives up.
        std::fs::write(dir.join("lock"), "1").unwrap();
        let cancelled = Lock::acquire(&dir, &AtomicBool::new(true), &job, &egui::Context::default());
        assert!(cancelled.is_err());
        assert_eq!(job.lock().unwrap().step, Some(Step::Waiting));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_cache_keeps_the_templates_tested_last() {
        let root = scratch("prune");
        for (i, id) in ["a", "b", "c", "d", "e", "f", "g"].iter().enumerate() {
            let dir = root.join(id);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(root.join(format!("{id}.log")), "log").unwrap();
            std::fs::write(dir.join("stamp"), "k").unwrap();
            let time = std::time::UNIX_EPOCH + Duration::from_secs(1_000_000 + i as u64 * 60);
            std::fs::File::options().write(true).open(dir.join("stamp")).unwrap().set_modified(time).unwrap();
        }
        prune(&root.join("a"));
        let mut left: Vec<String> = std::fs::read_dir(&root).unwrap().flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect();
        left.sort();
        // The current template, then the four tested last, with their logs.
        assert_eq!(left, ["a", "a.log", "d", "d.log", "e", "e.log", "f", "f.log", "g", "g.log"]);
        let _ = std::fs::remove_dir_all(root);
    }
}
