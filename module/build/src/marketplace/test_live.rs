use crate::studio::*;
use crate::core::model::Project;
use egui::{vec2, RichText};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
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
const KEEP_BUILDS: usize = 5;
const CACHE_FORMAT: &str = "test-live 1";

const SDK_LINE: &str = "Test Live: Flutter SDK ";

pub struct Request {
    pub id: String,
    pub root: PathBuf,
    pub sdk: Option<PathBuf>,
}

static REQUEST: OnceLock<Request> = OnceLock::new();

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

pub fn cache_root() -> PathBuf {
    crate::brand::cache_dir().join("test-live")
}

pub fn window_state_path() -> PathBuf {
    crate::brand::data_dir().join("test-live-window.ron")
}

#[derive(Default)]
pub struct Instance {
    running: AtomicBool,
    failure: Mutex<Option<String>>,
}

impl Instance {
    pub fn running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }

    pub fn take_failure(&self) -> Option<String> {
        self.failure.lock().unwrap().take()
    }
}

pub fn launch(id: &str, root: &Path, custom_sdk: &str) -> Result<Arc<Instance>, String> {
    let exe = std::env::current_exe().map_err(|e| format!("FullApp's program wasn't found: {e}"))?;
    let mut command = std::process::Command::new(exe);
    command.arg(FLAG).arg(id).arg(ROOT_FLAG).arg(root);
    if !custom_sdk.trim().is_empty() {
        command.arg(SDK_FLAG).arg(custom_sdk.trim());
    }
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

pub fn stopped_message(status: &str, log: &str) -> String {
    let tail: Vec<&str> = log.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("note: run with")).collect();
    let tail = tail[tail.len().saturating_sub(4)..].join("\n");
    if tail.is_empty() {
        t!("build-marketplace-live-window-stopped", status = status)
    } else {
        format!("{}\n{tail}", t!("build-marketplace-live-window-stopped-with-log", status = status))
    }
}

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

const STEPS: [Step; 7] = [Step::Import, Step::Prepare, Step::Export, Step::Packages, Step::Compile, Step::Backend, Step::Serve];

const SDK_HINT: &str = "/path/to/flutter";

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
    result: Option<Result<(PathBuf, bool), String>>,
}

type Imported = Result<(Project, crate::import::flutterflow::Report), String>;

pub struct TestLive {
    pub id: String,
    pub name: String,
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
    pub web: Option<crate::run::web_screen::WebScreen>,
    pub web_error: Option<String>,
    began: Instant,
    elapsed: Option<Duration>,
    show_log: bool,
    backend_starting: Option<crate::run::local_backend::Starting>,
    pub backend: Option<crate::run::local_backend::Session>,
    pending_web: Option<(PathBuf, bool)>,
    web_dir: Option<PathBuf>,
}

impl TestLive {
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
        let failure = import.is_none().then(|| Failure { kind: FailureKind::Import, title: t!("build-marketplace-live-import-failed"), detail: t!("build-marketplace-live-the-import-couldnt-start") });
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
            web: None,
            web_error: None,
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
        say(&self.job, format!("Test Live: {title}: {detail}"));
        self.elapsed = Some(self.began.elapsed());
        self.failure = Some(Failure { kind, title: title.into(), detail });
    }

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
            .ok_or_else(|| t!("build-marketplace-live-no-flutter-sdk"))
    }

    fn start_build(&mut self, project: &Project, ctx: &egui::Context) {
        if self.building() {
            return;
        }
        self.failure = None;
        self.server = None;
        self.url = None;
        self.web = None;
        self.web_error = None;
        self.began = Instant::now();
        self.elapsed = None;
        self.job.lock().unwrap().step = Some(Step::Prepare);
        let sdk = match self.sdk() {
            Ok(sdk) => sdk,
            Err(error) => return self.fail(FailureKind::Sdk, &t!("build-marketplace-live-flutter-sdk-not-found"), error),
        };
        self.cancel = Arc::new(AtomicBool::new(false));
        self.job.lock().unwrap().result = None;
        self.pending_web = None;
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

    fn start_backend(&mut self, project: &Project, install_first: bool) {
        let job = self.job.clone();
        self.backend = None;
        self.backend_starting = Some(crate::run::local_backend::Starting::spawn(project.clone(), Arc::new(move |line| say(&job, line)), install_first));
    }

    fn backend_pending(&mut self) -> bool {
        if let Some(starting) = &self.backend_starting {
            match starting.take() {
                Some(session) => {
                    self.backend = Some(session);
                    self.backend_starting = None;
                    if let (Some(session), Some(web)) = (&self.backend, &self.web_dir) {
                        let _ = session.write_config(web);
                    }
                }
                None => return true,
            }
        }
        false
    }

    pub fn tick(app: &mut FlowApp, ctx: &egui::Context) {
        let Some(live) = app.test_live.as_mut() else { return };
        if live.import.as_ref().is_some_and(|job| job.is_finished()) {
            let result = live.import.take().unwrap().join().unwrap_or_else(|_| Err("The template importer stopped.".into()));
            match result {
                Err(error) => live.fail(FailureKind::Import, &t!("build-marketplace-live-import-failed"), error),
                Ok((project, report)) => {
                    let summary = format!(
                        "{} pages, {} components, {} actions ({} skipped)",
                        report.pages, report.components, report.actions, report.actions_skipped
                    );
                    say(&live.job, format!("Test Live: imported {summary}"));
                    live.imported = Some(summary);
                    let file = live.temp.join("project.json");
                    if let Err(error) = save_project(&file, &project) {
                        say(&live.job, format!("Test Live: the temporary project wasn't written ({error}); media may be missing."));
                    }
                    crate::render::media::set_project_file(Some(&file));
                    app.no_save = true;
                    app.open_project(project, Some(file));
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
                let title = if error.contains("cancelled") { t!("build-marketplace-live-build-stopped") } else { t!("build-marketplace-live-build-failed") };
                let lines = live.lines();
                let from = lines.iter().rposition(|l| l.starts_with(SDK_LINE)).unwrap_or(0);
                let (errors, total) = compiler_errors(&lines[from..]);
                let detail = if errors.is_empty() {
                    error
                } else {
                    let more = if total > errors.len() { format!("\n… {total} errors in all (build log).") } else { String::new() };
                    format!("{error}\n\n{}{more}", errors.join("\n"))
                };
                live.fail(FailureKind::Build, &title, detail);
            }
            Some(Ok((web, cached))) => {
                live.job.lock().unwrap().step = Some(Step::Serve);
                live.web_dir = Some(web.clone());
                if live.backend.is_none() {
                    let _ = std::fs::remove_file(web.join(crate::run::local_backend::CONFIG_FILE));
                }
                if let Some(session) = &live.backend {
                    if let Err(error) = session.write_config(&web) {
                        say(&live.job, format!("Local backend: its configuration wasn't written beside the app ({error})."));
                    }
                }
                match crate::run::dart_preview::PreviewServer::start(&web) {
                    Err(error) => live.fail(FailureKind::Build, &t!("build-marketplace-live-the-app-couldnt-be-served"), error.to_string()),
                    Ok(server) => {
                        live.cached = cached;
                        live.url = Some(server.url.clone());
                        say(&live.job, format!("Test Live: serving {}", server.url));
                        live.server = Some(server);
                        live.elapsed = Some(live.began.elapsed());
                        live.job.lock().unwrap().step = Some(Step::Ready);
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

    fn shut_down(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
        self.web = None;
        self.server = None;
        self.backend = None;
        self.backend_starting = None;
        if let Some(worker) = self.worker.take() {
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

struct Lock(PathBuf);

impl Lock {
    fn acquire(dir: &Path, cancel: &AtomicBool, job: &Mutex<Job>, ctx: &egui::Context) -> Result<Self, String> {
        let path = dir.join("lock");
        let mine = dir.join(format!("lock.{}", std::process::id()));
        std::fs::write(&mine, std::process::id().to_string()).map_err(|e| e.to_string())?;
        let mut said = false;
        let result = loop {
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

pub fn cache_key(app: &Path, sdk: &Path) -> String {
    use sha2::{Digest, Sha256};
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
        let _ = std::fs::remove_dir_all(app.join("lib"));
    }
    step(Step::Export);
    log("Exporting the Flutter code…".into());
    let written = crate::export::codegen::export(project, &app).map_err(|e| format!("Code export failed: {e}"))?;
    let _ = std::fs::remove_file(app.join("test/widget_test.dart"));
    log(format!("Exported {written} files."));
    let key = cache_key(&app, sdk);
    if std::fs::read_to_string(&stamp).is_ok_and(|s| s.trim() == key) && built(&web) {
        let _ = std::fs::write(&stamp, &key);
        log("Test Live: this code was already compiled; using the cached build.".into());
        return Ok((web, true));
    }
    let _ = std::fs::remove_file(&stamp);
    step(Step::Packages);
    if crate::run::dart_preview::run(sdk, &app, &["pub", "get", "--offline"], cancel, &mut log).is_err() {
        if cancel.load(Ordering::Relaxed) {
            return Err("Build cancelled.".into());
        }
        log("Some packages aren't cached on this computer. Trying pub.dev…".into());
        if let Err(why) = crate::run::dart_preview::run(sdk, &app, &["pub", "get"], cancel, &mut log) {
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

fn step_label(step: Step) -> String {
    match step {
        Step::Backend => t!("build-marketplace-live-starting-the-local-backend"),
        Step::Waiting => t!("build-marketplace-live-waiting-for-another-window"),
        Step::Ready => t!("build-marketplace-live-running"),
        s => step_name(s),
    }
}

fn step_name(step: Step) -> String {
    match step {
        Step::Import => t!("build-marketplace-live-import-the-template"),
        Step::Prepare => t!("build-marketplace-live-prepare-the-flutter-project"),
        Step::Export => t!("build-marketplace-live-export-the-flutter-code"),
        Step::Packages => t!("build-marketplace-live-get-packages"),
        Step::Compile => t!("build-marketplace-live-compile-the-web-app"),
        Step::Backend => t!("build-marketplace-live-start-the-local-backend"),
        Step::Serve => t!("build-marketplace-live-open-it-in-the-browser"),
        Step::Waiting | Step::Ready => t!("build-marketplace-live-running"),
    }
}

fn duration(d: Duration) -> String {
    let s = d.as_secs();
    if s < 60 { t!("build-marketplace-live-seconds", seconds = s.to_string()) } else { t!("build-marketplace-live-minutes-seconds", minutes = (s / 60).to_string(), seconds = format!("{:02}", s % 60)) }
}

pub fn draw(app: &mut FlowApp, ctx: &egui::Context) {
    TestLive::tick(app, ctx);
    if app.test_live.is_none() { return; }
    let device = app.canvas.current_device();
    if let Some(live) = app.test_live.as_mut() {
        if live.web.is_none() && live.web_error.is_none() {
            if let Some(url) = live.url.clone() {
                match crate::run::web_screen::WebScreen::start(&url, device.w.round() as u32, device.h.round() as u32, ctx) {
                    Ok(web) => live.web = Some(web),
                    Err(error) => live.web_error = Some(error),
                }
            }
        }
    }
    let light = app.dashboard.light;
    let (mut rebuild, mut close, mut sdk_choice, mut install_backend) = (false, false, None, false);
    let (mut sdk_field, mut show_log) = app.test_live.as_ref().map(|live| (live.sdk_field.clone(), live.show_log)).unwrap_or_default();
    crate::setting::look::zone_ctx(ctx, light, || {
        let Some(live) = app.test_live.as_ref() else { return };
        chrome(ctx, live, &mut rebuild, &mut close, &mut sdk_choice, &mut install_backend, &mut sdk_field, &mut show_log);
    });
    let canvas = color(ctx, Role::BuildMarketplaceLiveCanvas);
    egui::CentralPanel::default().frame(egui::Frame::new().fill(canvas)).show(ctx, |ui| {
        let full = ui.max_rect();
        let live_web = app.test_live.as_mut().and_then(|live| live.web.as_mut());
        if let Some(web) = live_web {
            ui.scope_builder(egui::UiBuilder::new().max_rect(full.shrink2(vec2(0.0, 0.0)).with_min_y(full.top() + 30.0)), |ui| crate::editor::canvas::preview_web(&mut app.canvas, &mut app.preview, web, ui));
            crate::editor::canvas::preview_quick_toggles(&mut app.canvas, ui, full);
            crate::setting::look::zone(ui, light, |ui| {
                let muted = color(ui, Role::TextMuted);
                ui.painter().text(egui::pos2(full.center().x, full.top() + 16.0), egui::Align2::CENTER_CENTER,
                    t!("build-marketplace-live-built-in-preview"), egui::FontId::proportional(12.0), muted);
            });
        } else if app.preview.running.is_some() {
            ui.scope_builder(egui::UiBuilder::new().max_rect(full.shrink2(vec2(0.0, 0.0)).with_min_y(full.top() + 30.0)), |ui| crate::editor::canvas::preview_body(&mut app.canvas, &mut app.preview, &mut app.dart_preview, &mut app.editor, ui));
            crate::editor::canvas::preview_quick_toggles(&mut app.canvas, ui, full);
            crate::setting::look::zone(ui, light, |ui| {
                let muted = color(ui, Role::TextMuted);
                ui.painter().text(egui::pos2(full.center().x, full.top() + 16.0), egui::Align2::CENTER_CENTER,
                    t!("build-marketplace-live-built-in-preview"), egui::FontId::proportional(12.0), muted);
            });
        } else if let Some(live) = app.test_live.as_ref() {
            crate::setting::look::zone(ui, light, |ui| {
                let center = full.center();
                let (ink, muted, accent) = (color(ui, Role::Text), color(ui, Role::TextMuted), color(ui, Role::Accent));
                if live.failure.is_some() {
                    ui.painter().text(center, egui::Align2::CENTER_CENTER, t!("build-marketplace-live-the-template-couldnt-be-opened"), egui::FontId::proportional(15.0), muted);
                } else {
                    egui::Spinner::new().size(28.0).color(accent).paint_at(ui, egui::Rect::from_center_size(center - vec2(0.0, 30.0), vec2(28.0, 28.0)));
                    ui.painter().text(center + vec2(0.0, 10.0), egui::Align2::CENTER_CENTER, t!("build-marketplace-live-importing", name = live.name.as_str()), egui::FontId::proportional(15.0), ink);
                }
            });
        }
    });
    let project = app.project.clone();
    if let Some(live) = app.test_live.as_mut() {
        live.show_log = show_log;
        live.sdk_field = sdk_field;
        if let Some(sdk) = sdk_choice {
            if sdk.join("bin/flutter").exists() {
                let saved = saved_sdk_file();
                if let Err(error) = saved.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|_| std::fs::write(&saved, sdk.display().to_string())) {
                    say(&live.job, format!("Test Live: the Flutter SDK folder wasn't remembered ({error})."));
                }
                live.sdk_override = Some(sdk);
                rebuild = true;
            } else {
                live.fail(FailureKind::Sdk, &t!("build-marketplace-live-flutter-sdk-not-found"), t!("build-marketplace-live-not-a-flutter-sdk-folder", folder = sdk.display().to_string()));
            }
        }
        if rebuild && live.imported.is_some() {
            live.web = None;
            live.web_error = None;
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

#[allow(clippy::too_many_arguments)]
fn chrome(ctx: &egui::Context, live: &TestLive, rebuild: &mut bool, close: &mut bool, sdk_choice: &mut Option<PathBuf>, install_backend: &mut bool, sdk_field: &mut String, show_log: &mut bool) {
    let [ink, muted, accent, bg, panel, border, red, green, yellow] = fullapp_theme::colors(ctx, [Role::Text, Role::TextMuted, Role::Accent, Role::BgWindow, Role::SurfacePanel, Role::Line, Role::BuildMarketplaceLiveRed, Role::Success, Role::BuildMarketplaceLiveYellow]);
    let step = live.step();
    let status = match (&live.failure, step) {
        (Some(f), _) => (f.title.clone(), red),
        (None, Some(Step::Ready)) => (t!("build-marketplace-live-running"), green),
        (None, Some(s)) => (format!("{}…", step_label(s)), yellow),
        (None, None) => (t!("build-marketplace-live-stopped"), muted),
    };
    egui::TopBottomPanel::top("test-live-bar")
        .exact_height(56.0)
        .frame(egui::Frame::new().fill(bg).inner_margin(egui::Margin::symmetric(16, 0)))
        .show(ctx, |ui| {
            ui.horizontal_centered(|ui| {
                let (mark, _) = ui.allocate_exact_size(vec2(24.0, 24.0), egui::Sense::hover());
                crate::brand::paint_mark(ui.painter(), mark, accent);
                ui.add_space(6.0);
                ui.label(RichText::new(t!("build-marketplace-live-test-live")).size(16.0).strong().color(ink));
                ui.label(RichText::new("·").size(16.0).color(muted));
                ui.label(RichText::new(&live.name).size(16.0).color(ink));
                ui.add_space(10.0);
                let font = egui::FontId::proportional(12.0);
                let width = ui.painter().layout_no_wrap(status.0.clone(), font.clone(), status.1).size().x + 22.0;
                let (pill, _) = ui.allocate_exact_size(vec2(width, 22.0), egui::Sense::hover());
                ui.painter().rect_filled(pill, 11, status.1.gamma_multiply(0.16));
                ui.painter().text(pill.center(), egui::Align2::CENTER_CENTER, &status.0, font, status.1);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    *close = ui.add(egui::Button::new(t!("close")).min_size(vec2(72.0, 30.0)).corner_radius(7))
                        .on_hover_text(t!("build-marketplace-live-stops-the-app")).clicked();
                    let can_rebuild = live.imported.is_some() && !live.building();
                    *rebuild = ui.add_enabled(can_rebuild, egui::Button::new(t!("build-marketplace-live-rebuild")).min_size(vec2(84.0, 30.0)).corner_radius(7))
                        .on_hover_text(t!("build-marketplace-live-compiles-the-template-again")).clicked();
                    if let Some(url) = &live.url {
                        let on_accent = color(ui, Role::AccentText);
                        if ui.add(egui::Button::new(RichText::new(t!("build-marketplace-live-open-in-browser")).color(on_accent)).fill(accent).min_size(vec2(132.0, 30.0)).corner_radius(7))
                            .on_hover_text(url).clicked() {
                            live.open_browser();
                        }
                    }
                });
            });
        });
    egui::SidePanel::right("test-live-build")
        .exact_width(440.0)
        .resizable(false)
        .frame(egui::Frame::new().fill(panel).stroke(egui::Stroke::new(1.0, border)).inner_margin(egui::Margin::same(18)))
        .show(ctx, |ui| {
            ui.label(RichText::new(t!("build-marketplace-live-compiled-app")).size(15.0).strong().color(ink));
            ui.label(RichText::new(t!("build-marketplace-live-the-templates-flutter-code")).size(12.0).color(muted));
            ui.add_space(12.0);
            for s in STEPS {
                let current = step == Some(s) || (s == Step::Prepare && step == Some(Step::Waiting));
                let done = step.is_some_and(|c| c > s) && !current || (s == Step::Import && live.imported.is_some());
                let failed = live.failure.is_some() && current;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    let (icon, _) = ui.allocate_exact_size(vec2(16.0, 18.0), egui::Sense::hover());
                    if failed {
                        let (c, r, stroke) = (icon.center(), 4.0, egui::Stroke::new(1.6, red));
                        ui.painter().line_segment([c - vec2(r, r), c + vec2(r, r)], stroke);
                        ui.painter().line_segment([c + vec2(-r, r), c + vec2(r, -r)], stroke);
                    } else if done {
                        ui.painter().text(icon.center(), egui::Align2::CENTER_CENTER, "✓", egui::FontId::proportional(14.0), green);
                    } else if current && live.failure.is_none() {
                        egui::Spinner::new().size(13.0).color(accent).paint_at(ui, icon.shrink(1.5));
                    } else {
                        ui.painter().circle_stroke(icon.center(), 5.0, egui::Stroke::new(1.0, muted));
                    }
                    let label = if current && step == Some(Step::Waiting) { step_label(Step::Waiting) } else { step_name(s) };
                    ui.label(RichText::new(label).size(13.0).color(if done || current { ink } else { muted }));
                });
            }
            ui.add_space(8.0);
            let elapsed = live.elapsed.unwrap_or_else(|| live.began.elapsed());
            if let Some(url) = &live.url {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(t!("build-marketplace-live-running-at")).size(12.5).color(muted));
                    if ui.link(RichText::new(url).size(12.5)).clicked() {
                        live.open_browser();
                    }
                });
                ui.label(RichText::new(if live.cached { t!("build-marketplace-live-started-from-the-cached-build") } else { t!("build-marketplace-live-compiled-in", duration = duration(elapsed)) }).size(12.0).color(muted));
                ui.label(RichText::new(t!("build-marketplace-live-closing-this-window")).size(12.0).color(muted));
            } else if live.failure.is_none() {
                ui.label(RichText::new(t!("build-marketplace-live-elapsed", duration = duration(elapsed))).size(12.0).color(muted));
            }
            if let Some(summary) = &live.imported {
                ui.label(RichText::new(t!("build-marketplace-live-imported", summary = summary.as_str())).size(12.0).color(muted));
            }
            if let Some(error) = &live.web_error {
                ui.add_space(8.0);
                ui.add(egui::Label::new(RichText::new(error).size(12.0).color(yellow)).wrap().selectable(true));
            }
            if live.backend.is_some() || live.backend_starting.is_some() {
                ui.add_space(10.0);
                let (fill, stroke) = match &live.backend { Some(b) if b.problem.is_some() => (color(ui, Role::BuildMarketplaceLiveWarningFill), yellow.gamma_multiply(0.4)), _ => (color(ui, Role::BuildMarketplaceLiveBackendFill), border) };
                egui::Frame::new().fill(fill).stroke(egui::Stroke::new(1.0, stroke)).corner_radius(8).inner_margin(12).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(t!("build-marketplace-live-local-backend")).strong().color(ink));
                    match &live.backend {
                        None => { ui.label(RichText::new(t!("build-marketplace-live-starting-the-templates-backend")).size(12.0).color(muted)); }
                        Some(b) => {
                            for line in &b.summary {
                                ui.add(egui::Label::new(RichText::new(line).size(12.0).color(ink)).wrap().selectable(true));
                            }
                            if let Some(problem) = &b.problem {
                                ui.add_space(4.0);
                                ui.add(egui::Label::new(RichText::new(problem).size(12.0).color(yellow)).wrap().selectable(true));
                                if b.needs_tools && ui.button(t!("build-marketplace-live-install-the-local-backend-tools")).on_hover_text(t!("build-marketplace-live-downloads-nodejs-java")).clicked() {
                                    *install_backend = true;
                                }
                            }
                        }
                    }
                });
            }
            if let Some(failure) = &live.failure {
                ui.add_space(10.0);
                egui::Frame::new().fill(color(ui, Role::BuildMarketplaceLiveFailureFill)).stroke(egui::Stroke::new(1.0, red.gamma_multiply(0.35))).corner_radius(8).inner_margin(12).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(&failure.title).strong().color(red));
                    ui.add_space(4.0);
                    egui::ScrollArea::vertical().id_salt("test-live-error").max_height(150.0).show(ui, |ui| {
                        ui.add(egui::Label::new(RichText::new(&failure.detail).size(12.0).color(ink)).wrap().selectable(true));
                    });
                    match failure.kind {
                        FailureKind::Sdk => {
                            ui.add_space(6.0);
                            ui.label(RichText::new(t!("build-marketplace-live-install-flutter")).size(12.0).color(muted));
                            ui.add(egui::TextEdit::singleline(sdk_field).hint_text(SDK_HINT).desired_width(f32::INFINITY));
                            ui.horizontal(|ui| {
                                if ui.button(t!("build-marketplace-live-choose")).clicked() {
                                    if let Some(folder) = crate::studio::file_dialog::FileDialog::new().pick_folder() {
                                        *sdk_field = folder.display().to_string();
                                    }
                                }
                                if ui.add_enabled(!sdk_field.trim().is_empty(), egui::Button::new(t!("build-marketplace-live-use-this-sdk"))).clicked() {
                                    *sdk_choice = Some(PathBuf::from(sdk_field.trim()));
                                }
                            });
                        }
                        FailureKind::Build => {
                            ui.add_space(6.0);
                            ui.label(RichText::new(t!("build-marketplace-live-converted-code-doesnt-compile")).size(12.0).color(muted));
                        }
                        FailureKind::Import => {}
                    }
                });
                if failure.kind != FailureKind::Import {
                    ui.add_space(6.0);
                    *rebuild |= ui.add_enabled(live.imported.is_some(), egui::Button::new(t!("retry"))).clicked();
                }
            }
            ui.add_space(12.0);
            let lines = live.lines();
            ui.horizontal(|ui| {
                let (arrow, _) = ui.allocate_exact_size(vec2(10.0, 16.0), egui::Sense::hover());
                let c = arrow.center();
                let points = if *show_log {
                    vec![c + vec2(-4.0, -2.0), c + vec2(4.0, -2.0), c + vec2(0.0, 3.0)]
                } else {
                    vec![c + vec2(-2.0, -4.0), c + vec2(3.0, 0.0), c + vec2(-2.0, 4.0)]
                };
                ui.painter().add(egui::Shape::convex_polygon(points, ink, egui::Stroke::NONE));
                if ui.add(egui::Label::new(RichText::new(t!("build-marketplace-live-build-log", count = lines.len())).size(13.0).strong().color(ink)).sense(egui::Sense::click())).clicked() {
                    *show_log = !*show_log;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button(t!("copy")).on_hover_text(t!("build-marketplace-live-copies-the-whole-log")).clicked() {
                        ui.ctx().copy_text(lines.join("\n"));
                    }
                });
            });
            if *show_log {
                egui::Frame::new().fill(bg).stroke(egui::Stroke::new(1.0, border)).corner_radius(6).inner_margin(8).show(ui, |ui| {
                    egui::ScrollArea::both().id_salt("test-live-log").stick_to_bottom(true).auto_shrink([false, false]).show(ui, |ui| {
                        let text = lines.iter().rev().take(600).rev().cloned().collect::<Vec<_>>().join("\n");
                        ui.add(egui::Label::new(RichText::new(text).monospace().size(11.0).color(muted)).extend().selectable(true));
                    });
                });
            }
        });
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
        std::fs::create_dir_all(app.join("web")).unwrap();
        std::fs::write(app.join("pubspec.yaml"), "name: my_app").unwrap();
        let job = Mutex::new(Job::default());
        let ctx = egui::Context::default();
        let first = compile(&project, &sdk, &template, &AtomicBool::new(false), &job, &ctx);
        assert!(first.is_err(), "no Flutter to build with: {first:?}");
        assert!(app.join("lib/main.dart").is_file(), "the code is exported before the build");
        let web = app.join("build/web");
        std::fs::create_dir_all(&web).unwrap();
        std::fs::write(web.join("index.html"), "<html>").unwrap();
        std::fs::write(web.join("main.dart.js"), "main()").unwrap();
        std::fs::write(template.join("stamp"), cache_key(&app, &sdk)).unwrap();
        let cached = compile(&project, &sdk, &template, &AtomicBool::new(false), &job, &ctx);
        assert_eq!(cached, Ok((web.clone(), true)));
        assert!(!template.join("lock").exists(), "the lock goes with the build");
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
        std::fs::write(dir.join("lock"), "4294967").unwrap();
        let job = Mutex::new(Job::default());
        let lock = Lock::acquire(&dir, &AtomicBool::new(false), &job, &egui::Context::default()).unwrap();
        assert_eq!(std::fs::read_to_string(dir.join("lock")).unwrap(), std::process::id().to_string());
        drop(lock);
        assert!(!dir.join("lock").exists());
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
        assert_eq!(left, ["a", "a.log", "d", "d.log", "e", "e.log", "f", "f.log", "g", "g.log"]);
        let _ = std::fs::remove_dir_all(root);
    }
}
