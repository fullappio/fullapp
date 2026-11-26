//! The Firebase Emulator Suite FullApp runs for the projects on the local Firebase: Authentication, Firestore (when
//! Java is there) and Storage, one suite for the whole computer (`<data>/local-backend/firebase`), shared by FullApp's
//! windows. Each project keeps its Firestore data and its files under its own `demo-…` project id; the accounts are
//! the suite's (every local project knows the demonstration account). The data is kept between runs (the suite's
//! export when it stops, imported when it starts again).
//!
//! A window that needs the suite takes a [`Lease`]; the suite stops when the last lease taken by a FullApp still
//! running is given back (and is found again, still running, by the next FullApp otherwise).

use super::tools::{self, Status};
use std::io::Write;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// The project the suite starts with (the accounts' project): the projects' own ids are `demo-…` too.
pub const SUITE_PROJECT: &str = "demo-fullapp-local";

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Suite {
    pub pid: u32,
    pub auth: u16,
    pub firestore: Option<u16>,
    pub storage: u16,
    pub hub: u16,
}

impl Suite {
    /// The runtime configuration the app reads (`fullapp_backend.json`), Firebase's part.
    pub fn config(&self) -> serde_json::Value {
        serde_json::json!({ "auth": self.auth, "firestore": self.firestore.unwrap_or(super::FIRESTORE_PORT), "storage": self.storage })
    }
}

pub fn dir() -> PathBuf {
    tools::root().join("firebase")
}

fn state_file() -> PathBuf {
    dir().join("suite.json")
}

pub fn log_file() -> PathBuf {
    dir().join("emulators.log")
}

fn leases_dir() -> PathBuf {
    dir().join("leases")
}

/// The suites this FullApp started: reaped when they stop (a stopped child would stay a zombie that `kill -0` sees).
static CHILDREN: std::sync::Mutex<Vec<std::process::Child>> = std::sync::Mutex::new(Vec::new());

pub fn pid_alive(pid: u32) -> bool {
    if let Ok(mut children) = CHILDREN.lock() {
        children.retain_mut(|c| !matches!(c.try_wait(), Ok(Some(_))));
        if let Some(child) = children.iter().find(|c| c.id() == pid) {
            return child.id() == pid;
        }
    }
    pid > 0 && Command::new("kill").args(["-0", &pid.to_string()]).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success())
}

fn port_open(port: u16) -> bool {
    TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], port)), Duration::from_millis(300)).is_ok()
}

/// `preferred` when nothing listens there, else a free port the system gives.
fn free_port(preferred: u16, taken: &[u16]) -> u16 {
    if !taken.contains(&preferred) && !port_open(preferred) && TcpListener::bind(("127.0.0.1", preferred)).is_ok() {
        return preferred;
    }
    loop {
        let port = TcpListener::bind(("127.0.0.1", 0)).and_then(|l| l.local_addr()).map(|a| a.port()).unwrap_or(preferred + 1);
        if !taken.contains(&port) {
            return port;
        }
    }
}

/// The suite already running (started by this FullApp or another), answering on its ports.
pub fn running() -> Option<Suite> {
    let suite: Suite = serde_json::from_str(&std::fs::read_to_string(state_file()).ok()?).ok()?;
    (pid_alive(suite.pid) && port_open(suite.auth) && port_open(suite.storage) && suite.firestore.is_none_or(port_open)).then_some(suite)
}

/// Starts the suite (or returns the one running, when it has Firestore if `firestore` is asked). `log` says the
/// steps; the error says what is missing or what the emulators printed.
pub fn start(firestore: bool, log: &mut dyn FnMut(String)) -> Result<Suite, String> {
    if let Some(suite) = running() {
        if suite.firestore.is_some() || !firestore {
            return Ok(suite);
        }
        // Started without Java before: again, with Firestore.
        log("Local backend: restarting the Firebase emulators with Firestore…".into());
        stop_suite(&suite);
    }
    let status = Status::read();
    if let Some(missing) = status.missing(firestore) {
        return Err(missing);
    }
    let node = status.node.clone().ok_or("Node.js")?;
    let cli = status.firebase_tools.clone().ok_or("firebase-tools")?;
    // Firestore when Java is there, even if this project doesn't ask (the next one may).
    let with_firestore = status.java.is_some();
    let dir = dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut taken = vec![];
    let mut port = |preferred: u16| {
        let p = free_port(preferred, &taken);
        taken.push(p);
        p
    };
    let auth = port(super::AUTH_PORT);
    let storage = port(super::STORAGE_PORT);
    let fs = with_firestore.then(|| port(super::FIRESTORE_PORT));
    let ws = port(9397);
    let hub = port(4399);
    let logging = port(4398);
    let mut emulators = serde_json::json!({
        "singleProjectMode": false,
        "auth": { "host": "127.0.0.1", "port": auth },
        "storage": { "host": "127.0.0.1", "port": storage },
        "hub": { "host": "127.0.0.1", "port": hub },
        "logging": { "host": "127.0.0.1", "port": logging },
        "ui": { "enabled": false },
    });
    if let Some(fs) = fs {
        emulators["firestore"] = serde_json::json!({ "host": "127.0.0.1", "port": fs, "websocketPort": ws });
    }
    let config = serde_json::json!({
        "emulators": emulators,
        "firestore": { "rules": "firestore.rules" },
        "storage": { "rules": "storage.rules" },
    });
    let write = |name: &str, text: &str| std::fs::write(dir.join(name), text).map_err(|e| format!("{name}: {e}"));
    write("firebase.json", &serde_json::to_string_pretty(&config).unwrap_or_default())?;
    // Local data, local rules: the app reads and writes everything (no deployment, as in FlutterFlow's test mode).
    write("firestore.rules", "rules_version = '2';\nservice cloud.firestore {\n  match /databases/{database}/documents {\n    match /{document=**} { allow read, write: if true; }\n  }\n}\n")?;
    write("storage.rules", "rules_version = '2';\nservice firebase.storage {\n  match /b/{bucket}/o {\n    match /{allPaths=**} { allow read, write: if true; }\n  }\n}\n")?;
    let only = if with_firestore { "auth,firestore,storage" } else { "auth,storage" };
    let data = dir.join("data");
    let mut command = Command::new(&node.path);
    command.arg(&cli).args(["emulators:start", "--only", only, "--project", SUITE_PROJECT, "--config", "firebase.json", "--export-on-exit", "data"]);
    if data.join("firebase-export-metadata.json").is_file() {
        command.args(["--import", "data"]);
    }
    command.current_dir(&dir).env("PATH", tools::path_with(&[Some(&node), status.java.as_ref()])).stdin(Stdio::null());
    if let Some(java) = &status.java {
        command.env("JAVA_HOME", tools::java_home(java));
    }
    let log_file = std::fs::File::create(log_file()).map_err(|e| e.to_string())?;
    command.stdout(log_file.try_clone().map_err(|e| e.to_string())?).stderr(log_file);
    #[cfg(unix)]
    {
        // Its own process group: the whole suite (the CLI and its Java) stops together, and not with a terminal's ^C.
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    log(format!("Local backend: starting the Firebase emulators ({only}) with {} and {}…", node.version, status.java.as_ref().map(|j| format!("Java {}", j.version)).unwrap_or_else(|| "no Java".into())));
    let mut child = command.spawn().map_err(|e| format!("The Firebase emulators couldn't start: {e}"))?;
    let suite = Suite { pid: child.id(), auth, firestore: fs, storage, hub };
    let began = Instant::now();
    // The first start downloads the Firestore emulator (a minute on a slow connection).
    while began.elapsed() < Duration::from_secs(150) {
        if let Ok(Some(status)) = child.try_wait() {
            return Err(format!("The Firebase emulators stopped ({status}):\n{}", log_tail(12)));
        }
        if port_open(auth) && port_open(storage) && fs.is_none_or(port_open) && firestore_ready(fs) {
            std::fs::write(state_file(), serde_json::to_string(&suite).unwrap_or_default()).map_err(|e| e.to_string())?;
            log(format!("Local backend: Firebase emulators ready (Authentication {auth}, {}Storage {storage}).", fs.map(|p| format!("Firestore {p}, ")).unwrap_or_default()));
            // The child is the suite's: it outlives this handle (the leases stop it), reaped when it stops.
            if let Ok(mut children) = CHILDREN.lock() { children.push(child); }
            return Ok(suite);
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    let _ = child.kill();
    Err(format!("The Firebase emulators didn't answer within 150 seconds:\n{}", log_tail(12)))
}

fn firestore_ready(port: Option<u16>) -> bool {
    let Some(port) = port else { return true };
    super::http("GET", &format!("http://127.0.0.1:{port}/"), None).is_ok_and(|(code, body)| code == 200 && body.trim() == "Ok")
}

/// The emulators' log's last lines (what they printed before stopping).
pub fn log_tail(n: usize) -> String {
    let text = std::fs::read_to_string(log_file()).unwrap_or_default();
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    lines[lines.len().saturating_sub(n)..].join("\n")
}

/// Stops the suite: SIGINT (the CLI exports the data, then stops its emulators), then the whole group if it lingers.
fn stop_suite(suite: &Suite) {
    let pid = suite.pid.to_string();
    let _ = Command::new("kill").args(["-INT", &pid]).status();
    let began = Instant::now();
    while pid_alive(suite.pid) && began.elapsed() < Duration::from_secs(20) {
        std::thread::sleep(Duration::from_millis(200));
    }
    let _ = Command::new("kill").args(["-KILL", "--", &format!("-{pid}")]).stderr(Stdio::null()).status();
    let _ = Command::new("kill").args(["-KILL", &pid]).stderr(Stdio::null()).status();
    let _ = std::fs::remove_file(state_file());
}

/// Stops the suite now (Settings › Firebase › Stop), whoever uses it.
pub fn stop() {
    if let Some(suite) = running() {
        stop_suite(&suite);
    }
    let _ = std::fs::remove_dir_all(leases_dir());
}

/// The leases of FullApps still running.
fn live_leases() -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(leases_dir()) else { return vec![] };
    entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            let alive = p.file_name().and_then(|n| n.to_string_lossy().split('-').next().and_then(|s| s.parse::<u32>().ok())).is_some_and(pid_alive);
            if !alive {
                let _ = std::fs::remove_file(p);
            }
            alive
        })
        .collect()
}

/// A window's use of the suite: given back when dropped, the suite stopping with the last one.
pub struct Lease {
    file: PathBuf,
    pub suite: Suite,
}

static LEASES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

impl Lease {
    /// Starts the suite if needed, and takes a lease on it.
    pub fn take(firestore: bool, log: &mut dyn FnMut(String)) -> Result<Lease, String> {
        let suite = start(firestore, log)?;
        std::fs::create_dir_all(leases_dir()).map_err(|e| e.to_string())?;
        let n = LEASES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let file = leases_dir().join(format!("{}-{n}", std::process::id()));
        let mut f = std::fs::File::create(&file).map_err(|e| e.to_string())?;
        let _ = writeln!(f, "{}", suite.pid);
        Ok(Lease { file, suite })
    }
}

impl Drop for Lease {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.file);
        if live_leases().is_empty() {
            if let Some(suite) = running().filter(|s| s.pid == self.suite.pid) {
                stop_suite(&suite);
            }
        }
    }
}
