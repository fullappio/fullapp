use fullapp_theme::{color as hue, Role};
use fullapp_i18n::t;
pub use fullapp_build_core::run::localrun::*;
use egui::{vec2, Color32, RichText, Stroke, Ui};
use std::collections::HashSet;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use crate::editor::canvas::CanvasView;
use crate::editor::preview::PreviewState;
use crate::editor::Editor;
use crate::run::dart_preview::{DartPreview, OpenWhenBuilt, TestMode};

pub const REQUIRED_FLUTTER: &str = "3.47.8";

pub const SDK_DOWNLOAD_BASE: &str = "https://storage.googleapis.com/flutter_infra_release/releases/stable/";

pub fn sdk_archive_url(version: &str) -> String {
    if cfg!(target_os = "macos") {
        let arch = if cfg!(target_arch = "aarch64") { "arm64" } else { "x64" };
        if arch == "arm64" {
            format!("{SDK_DOWNLOAD_BASE}macos/flutter_macos_arm64_{version}-stable.zip")
        } else {
            format!("{SDK_DOWNLOAD_BASE}macos/flutter_macos_{version}-stable.zip")
        }
    } else if cfg!(target_os = "windows") {
        format!("{SDK_DOWNLOAD_BASE}windows/flutter_windows_{version}-stable.zip")
    } else {
        format!("{SDK_DOWNLOAD_BASE}linux/flutter_linux_{version}-stable.tar.xz")
    }
}

pub fn managed_sdk_dir() -> PathBuf {
    crate::brand::sdk_dir()
}

type Shared<T> = Arc<Mutex<T>>;

#[derive(Clone, Default)]
pub struct Task {
    pub running: bool,
    pub lines: Vec<String>,
    pub code: Option<i32>,
}

#[derive(Clone, Debug)]
pub struct Sdk {
    pub path: PathBuf,
    pub version: String,
    pub source: String,
}

#[derive(Clone, Debug)]
pub struct FDevice {
    pub id: String,
    pub name: String,
    pub platform: String,
    pub detail: String,
    pub emulator: bool,
    pub supported: bool,
}

pub struct Session {
    pub device: FDevice,
    pub child: Shared<Option<Child>>,
    pub stdin: Shared<Option<ChildStdin>>,
    pub log: Shared<Vec<String>>,
    pub status: Shared<String>,
    pub scanned: usize,
    pub started: std::time::Instant,
    pub kill_at: Shared<Option<std::time::Instant>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum LogSource {
    #[default]
    Auto,
    Session(usize),
    Export,
    Apk,
    Doctor,
    WebPreview,
    Download,
    Clean,
}

pub const STEPS: [&str; 5] = ["Setup Flutter", "Flutter Doctor", "Code Export", "Configure IDE", "Run on devices"];
const MODES: [&str; 3] = ["Debug", "Profile", "Release"];
const MODE_KEYS: [&str; 3] = ["build-run-mode-debug", "build-run-mode-profile", "build-run-mode-release"];
const BRIGHTNESS_KEYS: [&str; 3] = ["build-run-brightness-system", "build-run-brightness-light", "build-run-brightness-dark"];
const LEVEL_KEYS: [&str; 4] = ["build-run-level-all", "build-run-level-errors", "build-run-level-warnings", "build-run-level-local-run"];
const BRIGHTNESS: [&str; 3] = ["System", "Light", "Dark"];

pub struct LocalRun {
    pub open: bool,
    pub step: usize,
    pub detected: bool,
    pub sdks: Vec<Sdk>,
    pub sdk: usize,
    pub custom_sdk: String,
    pub prereqs: Vec<(String, bool, String)>,
    pub doctor: Shared<Task>,
    pub export_dir: String,
    pub export_for: String,
    pub format_code: bool,
    pub export_task: Shared<Task>,
    pub exported_hash: u64,
    pub ides: Vec<(String, PathBuf)>,
    pub ide: String,
    pub custom_ide: String,
    pub ide_query: String,
    pub devices_task: Shared<Task>,
    pub devices: Vec<FDevice>,
    pub parsed_devices_at: usize,
    pub selected: HashSet<String>,
    pub show_unavailable: bool,
    pub device_query: String,
    pub emulators_task: Shared<Task>,
    pub mode: usize,
    pub brightness: usize,
    pub auto_reload: bool,
    pub auto_restart: bool,
    pub extra_args: String,
    pub sessions: Vec<Session>,
    pub log_view: Option<usize>,
    pub log_source: LogSource,
    pub send: String,
    pub last_check: f64,
    pub run_after_export: bool,
    pub download_task: Shared<Task>,
    pub download_version: String,
    pub last_pubspec: String,
    pub last_state_sig: String,
    pub xcode: Shared<XcodeInfo>,
    pub platform_task: Shared<Task>,
    pub clean_task: Shared<Task>,
    pub apk_task: Shared<Task>,
    pub pending_run: Option<Vec<String>>,
    pub last_targets: Vec<String>,
    pub panel: bool,
    pub device_filter: usize,
    pub show_logs: bool,
    pub logs_popped: bool,
    pub tab: usize,
    pub embed: bool,
    pub run_targets: Vec<String>,
    pub confirm_ios: bool,
    pub log_filter: String,
    pub log_level: usize,
    pub sim_task: Shared<Task>,
    pub sim_needs_refresh: Arc<AtomicBool>,
    pub android_emulators_open: bool,
    pub xcode_opened: Option<f64>,
}

impl Default for LocalRun {
    fn default() -> Self {
        LocalRun {
            open: false,
            step: 0,
            detected: false,
            sdks: vec![],
            sdk: 0,
            custom_sdk: String::new(),
            prereqs: vec![],
            doctor: Default::default(),
            export_dir: String::new(),
            export_for: String::new(),
            format_code: true,
            export_task: Default::default(),
            exported_hash: 0,
            ides: vec![],
            ide: String::new(),
            custom_ide: String::new(),
            ide_query: String::new(),
            devices_task: Default::default(),
            devices: vec![],
            parsed_devices_at: usize::MAX,
            selected: HashSet::new(),
            show_unavailable: false,
            device_query: String::new(),
            emulators_task: Default::default(),
            mode: 0,
            brightness: 0,
            auto_reload: true,
            auto_restart: false,
            extra_args: String::new(),
            sessions: vec![],
            log_view: None,
            log_source: LogSource::Auto,
            send: String::new(),
            last_check: 0.0,
            run_after_export: false,
            download_task: Default::default(),
            download_version: REQUIRED_FLUTTER.to_string(),
            last_pubspec: String::new(),
            last_state_sig: String::new(),
            xcode: Default::default(),
            platform_task: Default::default(),
            clean_task: Default::default(),
            apk_task: Default::default(),
            pending_run: None,
            last_targets: vec![],
            panel: false,
            device_filter: 0,
            show_logs: true,
            logs_popped: false,
            tab: 0,
            embed: true,
            run_targets: vec![],
            confirm_ios: false,
            log_filter: String::new(),
            log_level: 0,
            sim_task: Default::default(),
            sim_needs_refresh: Arc::new(AtomicBool::new(false)),
            android_emulators_open: false,
            xcode_opened: None,
        }
    }
}

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into()))
}

fn sdk_version(root: &Path) -> Option<String> {
    let json = std::fs::read_to_string(root.join("bin/cache/flutter.version.json")).ok();
    if let Some(v) = json
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v.get("frameworkVersion").and_then(|x| x.as_str()).map(String::from))
    {
        return Some(v);
    }
    std::fs::read_to_string(root.join("version")).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

pub fn project_folder(project: &crate::core::model::Project, path: Option<&Path>) -> PathBuf {
    let me = path.and_then(|p| p.file_stem()).map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| project.package_name.clone());
    let root = crate::brand::code_root();
    let base = root.join(&project.package_name);
    let owner = |d: &Path| std::fs::read_to_string(d.join(".fullapp/owner")).ok().map(|s| s.trim().to_string());
    let dir = match owner(&base) {
        Some(o) if o == me => base,
        None if !base.exists() => base,
        _ => root.join(format!("{}-{}", project.package_name, me.trim_start_matches(&format!("{}-", project.package_name)))),
    };
    if owner(&dir).is_none() {
        let _ = std::fs::create_dir_all(dir.join(".fullapp"));
        let _ = std::fs::write(dir.join(".fullapp/owner"), &me);
    }
    dir
}

pub fn ensure_folder(local: &mut LocalRun, editor: &mut Editor) {
    let key = editor.path.as_ref().map(|p| p.display().to_string()).unwrap_or_else(|| editor.project.package_name.clone());
    if local.export_dir.is_empty() || local.export_for != key {
        local.export_dir = project_folder(&editor.project, editor.path.as_deref()).display().to_string();
        local.export_for = key;
    }
}

fn ensure_exported_for_open(local: &mut LocalRun, editor: &mut Editor) -> Result<PathBuf, String> {
    ensure_folder(local, editor);
    let dir = local.project_dir();
    if !dir.join("pubspec.yaml").exists() {
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        crate::export::codegen::export(&editor.project, &dir).map_err(|e| e.to_string())?;
    }
    Ok(dir)
}

pub fn flutter_platform_for_device(platform: &str) -> Option<&'static str> {
    let p = platform.to_ascii_lowercase();
    if p.starts_with("android") {
        Some("android")
    } else if p.starts_with("ios") {
        Some("ios")
    } else if p.contains("darwin") || p.starts_with("macos") {
        Some("macos")
    } else if p.starts_with("linux") {
        Some("linux")
    } else if p.starts_with("windows") {
        Some("windows")
    } else if p.contains("web") || p.contains("chrome") || p.contains("edge") {
        Some("web")
    } else {
        None
    }
}

pub fn export_platforms_for_devices(mut base: Vec<&'static str>, devices: &[FDevice], targets: &[String]) -> Vec<&'static str> {
    for id in targets {
        if let Some(dev) = devices.iter().find(|d| &d.id == id) {
            if let Some(plat) = flutter_platform_for_device(&dev.platform) {
                if !base.contains(&plat) {
                    base.push(plat);
                }
            }
        }
    }
    if base.is_empty() {
        base.extend(["android", "ios", "web"]);
        if cfg!(target_os = "macos") {
            base.push("macos");
        } else if cfg!(target_os = "linux") {
            base.push("linux");
        } else if cfg!(target_os = "windows") {
            base.push("windows");
        }
    }
    base
}

pub fn detect_sdks(custom: &str) -> Vec<Sdk> {
    let h = home();
    let mut cands: Vec<(PathBuf, &str)> = vec![];
    if !custom.trim().is_empty() {
        cands.push((PathBuf::from(custom.trim()), "Custom path"));
    }
    cands.push((h.join("Library/Application Support/io.flutterflow.prod.mac/flutter"), "Installed by FlutterFlow Studio"));
    if let Ok(rd) = std::fs::read_dir(managed_sdk_dir()) {
        for e in rd.flatten() {
            if e.file_name().to_string_lossy().starts_with("flutter_") {
                cands.push((e.path().join("flutter"), "Downloaded by FullApp"));
            }
        }
    }
    cands.push((h.join("development/flutter"), "~/development/flutter"));
    cands.push((h.join("flutter"), "~/flutter"));
    cands.push((h.join("fvm/default"), "FVM default"));
    cands.push((h.join("sdk/flutter"), "~/sdk/flutter"));
    cands.push((h.join("tools/flutter"), "~/tools/flutter"));
    cands.push((h.join("snap/flutter/common/flutter"), "Snap"));
    for dir in fullapp_platform::tools::search_dirs() {
        let f = dir.join(if cfg!(windows) { "flutter.bat" } else { "flutter" });
        if f.exists() {
            let root = std::fs::canonicalize(&f).ok().and_then(|p| p.parent().and_then(|b| b.parent()).map(Path::to_path_buf));
            if let Some(r) = root {
                cands.push((r, "On PATH"));
            }
        }
    }
    for p in ["/opt/homebrew/share/flutter", "/usr/local/share/flutter", "/opt/flutter", "/usr/lib/flutter"] {
        cands.push((PathBuf::from(p), "System"));
    }
    let mut out: Vec<Sdk> = vec![];
    let bin = if cfg!(windows) { "bin/flutter.bat" } else { "bin/flutter" };
    for (p, src) in cands {
        if !p.join(bin).exists() {
            continue;
        }
        let canon = std::fs::canonicalize(&p).unwrap_or(p.clone());
        if out.iter().any(|s| std::fs::canonicalize(&s.path).unwrap_or(s.path.clone()) == canon) {
            continue;
        }
        let version = sdk_version(&p).unwrap_or_else(|| "unknown".into());
        out.push(Sdk { path: p, version, source: src.into() });
    }
    out
}

fn sdk_source_label(source: &str) -> String {
    match source {
        "Custom path" => t!("build-run-source-custom"),
        "Installed by FlutterFlow Studio" => t!("build-run-source-flutterflow"),
        "Downloaded by FullApp" => t!("build-run-source-fullapp"),
        "On PATH" => t!("build-run-source-path"),
        "System" => t!("build-run-source-system"),
        other => other.to_string(),
    }
}

fn parse_ver(v: &str) -> Vec<u32> {
    v.split(|c: char| !c.is_ascii_digit()).filter(|x| !x.is_empty()).take(3).filter_map(|x| x.parse().ok()).collect()
}

pub fn version_status(v: &str) -> (String, Role, bool) {
    let (a, b) = (parse_ver(v), parse_ver(REQUIRED_FLUTTER));
    if a.is_empty() {
        (t!("build-run-sdk-version-unknown"), Role::BuildStudioYellow, true)
    } else if a == b {
        (t!("build-run-sdk-ready"), Role::Success, true)
    } else if a < b {
        (t!("build-run-sdk-outdated"), Role::BuildStudioYellow, true)
    } else {
        (t!("build-run-sdk-newer"), Role::BuildStudioYellow, true)
    }
}

fn prereqs() -> Vec<(String, bool, String)> {
    let h = home();
    let exists = |p: &str| Path::new(p).exists();
    let has_cmd = |name: &str| fullapp_platform::open_with::which(name).is_some();
    let git_ok = if cfg!(target_os = "macos") {
        (exists("/usr/bin/git") && (exists("/Library/Developer/CommandLineTools") || exists("/Applications/Xcode.app"))) || has_cmd("git")
    } else {
        has_cmd("git")
    };
    let android_ok = android_sdk().is_some();
    let chrome_ok = if cfg!(target_os = "macos") {
        exists("/Applications/Google Chrome.app")
    } else {
        ["google-chrome", "google-chrome-stable", "chromium", "chromium-browser"].iter().any(|c| has_cmd(c))
    };
    let mut list = vec![("Git".into(), git_ok, t!("build-run-needs-git"))];
    if cfg!(target_os = "macos") {
        let pod = ["/opt/homebrew/bin/pod", "/usr/local/bin/pod", "/usr/bin/pod"].iter().any(|p| exists(p)) || h.join(".gem/bin/pod").exists() || has_cmd("pod");
        list.push(("Xcode".into(), exists("/Applications/Xcode.app"), t!("build-run-needs-xcode")));
        list.push(("CocoaPods".into(), pod, t!("build-run-needs-cocoapods")));
    } else if cfg!(target_os = "linux") {
        let linux_desktop = has_cmd("clang++") && has_cmd("cmake") && has_cmd("ninja");
        list.push(("Linux Desktop".into(), linux_desktop, t!("build-run-needs-linux-desktop")));
    }
    list.push(("Android SDK".into(), android_ok, t!("build-run-needs-android")));
    list.push(("Google Chrome".into(), chrome_ok, t!("build-run-needs-chrome")));
    list
}

#[derive(Clone, Default, Debug)]
pub struct XcodeInfo {
    pub checked: bool,
    pub installed: bool,
    pub version: String,
    pub sim_sdk: String,
    pub runtimes: Vec<String>,
}

impl XcodeInfo {
    pub fn missing_ios(&self) -> bool {
        self.installed && !self.sim_sdk.is_empty() && !self.runtimes.iter().any(|v| *v == self.sim_sdk)
    }
}

pub fn parse_runtime_id(id: &str) -> Option<(String, String)> {
    let rest = id.strip_prefix("com.apple.CoreSimulator.SimRuntime.")?;
    let (os, ver) = rest.split_once('-')?;
    if os.is_empty() || !os.chars().all(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    let mut parts = vec![];
    for p in ver.split('-') {
        let d: String = p.chars().take_while(|c| c.is_ascii_digit()).collect();
        if d.is_empty() {
            break;
        }
        let whole = d.len() == p.len();
        parts.push(d);
        if !whole {
            break;
        }
    }
    (!parts.is_empty()).then(|| (os.to_string(), parts.join(".")))
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sim {
    pub udid: String,
    pub name: String,
    pub runtime: String,
    pub booted: bool,
}

pub fn list_sims() -> Vec<Sim> {
    if !cfg!(target_os = "macos") {
        return vec![];
    }
    let Some(o) = Command::new("/usr/bin/xcrun").args(["simctl", "list", "devices", "available", "-j"]).output().ok().filter(|o| o.status.success()) else {
        return vec![];
    };
    sims_from_json(&String::from_utf8_lossy(&o.stdout))
}

pub fn sims_from_json(text: &str) -> Vec<Sim> {
    let mut v = vec![];
    let Ok(j) = serde_json::from_str::<serde_json::Value>(text) else { return v };
    if let Some(m) = j.get("devices").and_then(|d| d.as_object()) {
        for (rt, list) in m {
            let Some((os, ver)) = parse_runtime_id(rt) else { continue };
            if os != "iOS" {
                continue;
            }
            for d in list.as_array().cloned().unwrap_or_default() {
                let get = |k: &str| d.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
                v.push(Sim { udid: get("udid"), name: get("name"), runtime: ver.clone(), booted: get("state") == "Booted" });
            }
        }
    }
    v
}

fn version_key(v: &str) -> Vec<u32> {
    v.split('.').map(|p| p.parse().unwrap_or(0)).collect()
}

pub fn default_sim(sims: &[Sim], sdk: &str) -> Option<Sim> {
    let iphones: Vec<&Sim> = sims.iter().filter(|s| s.name.starts_with("iPhone")).collect();
    if let Some(b) = iphones.iter().find(|s| s.booted) {
        return Some((*b).clone());
    }
    let pro = |n: &str| {
        n.strip_prefix("iPhone ").and_then(|r| r.strip_suffix(" Pro")).map(|d| !d.is_empty() && d.chars().all(|c| c.is_ascii_digit())).unwrap_or(false)
    };
    let rank = |s: &Sim| (s.runtime == sdk, pro(&s.name), version_key(&s.runtime), version_key(s.name.trim_start_matches("iPhone ").split(' ').next().unwrap_or("0")));
    iphones.into_iter().max_by(|a, b| rank(a).cmp(&rank(b))).cloned()
}

pub fn android_sdk() -> Option<PathBuf> {
    let h = home();
    ["ANDROID_HOME", "ANDROID_SDK_ROOT"]
        .iter()
        .filter_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty()).map(PathBuf::from))
        .chain([
            h.join("Library/Android/sdk"),
            h.join("Android/Sdk"),
            h.join("AppData/Local/Android/Sdk"),
            PathBuf::from("/opt/android-sdk"),
        ])
        .find(|p| p.is_dir())
}

pub fn format_android_emulator_name(avd: &str) -> String {
    avd.replace('_', " ").trim().to_string()
}

pub fn running_emulator_serials(adb_output: &str) -> Vec<String> {
    adb_output
        .lines()
        .filter_map(|l| {
            let mut it = l.split_whitespace();
            let serial = it.next()?;
            (serial.starts_with("emulator-") && it.next() == Some("device")).then(|| serial.to_string())
        })
        .collect()
}

fn adb_serials(sdk: &Path) -> Vec<String> {
    Command::new(sdk.join("platform-tools/adb"))
        .arg("devices")
        .output()
        .map(|o| running_emulator_serials(&String::from_utf8_lossy(&o.stdout)))
        .unwrap_or_default()
}

pub fn list_android_emulators(task: &Shared<Task>, ctx: &egui::Context) {
    *task.lock().unwrap() = Task { running: true, ..Default::default() };
    let (task, ctx) = (task.clone(), ctx.clone());
    std::thread::spawn(move || {
        let emu = android_sdk().map(|s| s.join("emulator/emulator")).filter(|e| e.exists())
            .or_else(|| fullapp_platform::open_with::which("emulator"));
        let t = match emu {
            None => Task { running: false, lines: vec![t!("build-run-emulator-not-found")], code: Some(1) },
            Some(e) => match Command::new(e).arg("-list-avds").output() {
                Ok(o) if o.status.success() => Task {
                    running: false,
                    lines: String::from_utf8_lossy(&o.stdout).lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty() && !l.starts_with("INFO")).collect(),
                    code: Some(0),
                },
                _ => Task { running: false, lines: vec![t!("build-run-emulator-not-found")], code: Some(1) },
            },
        };
        *task.lock().unwrap() = t;
        ctx.request_repaint();
    });
}

pub fn start_android_emulator(task: &Shared<Task>, ctx: &egui::Context, avd: String) {
    start_android_emulator_with_refresh(task, None, ctx, avd);
}

fn start_android_emulator_with_refresh(task: &Shared<Task>, refresh_flag: Option<Arc<AtomicBool>>, ctx: &egui::Context, avd: String) {
    let shown = format_android_emulator_name(&avd);
    *task.lock().unwrap() = Task { running: true, lines: vec![t!("build-run-starting-device", name = shown.as_str())], code: None };
    let (task, ctx) = (task.clone(), ctx.clone());
    std::thread::spawn(move || {
        let fail = |task: &Shared<Task>| {
            *task.lock().unwrap() = Task { running: false, lines: vec![t!("build-run-emulator-start-failed")], code: Some(1) };
            ctx.request_repaint();
        };
        let Some(sdk) = android_sdk() else { return fail(&task) };
        let before = adb_serials(&sdk);
        let started = Command::new(sdk.join("emulator/emulator"))
            .args(["-avd", &avd])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        let Ok(mut child) = started else { return fail(&task) };
        for _ in 0..90 {
            std::thread::sleep(std::time::Duration::from_secs(1));
            if let Ok(Some(_)) = child.try_wait() {
                return fail(&task);
            }
            if adb_serials(&sdk).iter().any(|s| !before.contains(s)) {
                *task.lock().unwrap() = Task { running: false, lines: vec![t!("build-run-device-running", name = shown.as_str())], code: Some(0) };
                if let Some(flag) = &refresh_flag {
                    flag.store(true, Ordering::Relaxed);
                }
                ctx.request_repaint();
                return;
            }
        }
        fail(&task);
    });
}

fn close_android_emulator(task: &Shared<Task>, refresh_flag: Arc<AtomicBool>, ctx: &egui::Context, serial: String) {
    *task.lock().unwrap() = Task { running: true, lines: vec![], code: None };
    let (task, ctx) = (task.clone(), ctx.clone());
    std::thread::spawn(move || {
        let ok = android_sdk()
            .and_then(|sdk| Command::new(sdk.join("platform-tools/adb")).args(["-s", &serial, "emu", "kill"]).output().ok())
            .map(|o| o.status.success())
            .unwrap_or(false);
        *task.lock().unwrap() = Task {
            running: false,
            lines: vec![if ok { t!("build-run-device-closed", name = serial.as_str()) } else { t!("build-run-emulator-close-failed") }],
            code: Some(if ok { 0 } else { 1 }),
        };
        if ok {
            refresh_flag.store(true, Ordering::Relaxed);
        }
        ctx.request_repaint();
    });
}

pub const NO_SIMULATOR: &str = "No iPhone simulator found. Add one in Xcode, or check that Xcode is installed.";

pub fn start_ios_simulator(task: &Shared<Task>, ctx: &egui::Context, sdk: String) {
    start_ios_simulator_with_refresh(task, None, ctx, sdk);
}

fn start_ios_simulator_with_refresh(task: &Shared<Task>, refresh_flag: Option<Arc<AtomicBool>>, ctx: &egui::Context, sdk: String) {
    *task.lock().unwrap() = Task { running: true, lines: vec![t!("build-run-launching-simulator")], code: None };
    let (task, ctx) = (task.clone(), ctx.clone());
    std::thread::spawn(move || {
        let push = |l: String, code: Option<i32>| {
            let mut t = task.lock().unwrap();
            t.lines.push(l);
            if code.is_some() {
                t.code = code;
                t.running = false;
            }
            ctx.request_repaint();
        };
        let Some(sim) = default_sim(&list_sims(), &sdk) else {
            push(NO_SIMULATOR.into(), Some(1));
            return;
        };
        push(format!("{} (iOS {})", sim.name, sim.runtime), None);
        if !sim.booted {
            let ok = Command::new("/usr/bin/xcrun").args(["simctl", "boot", &sim.udid]).output().map(|o| o.status.success()).unwrap_or(false);
            if !ok {
                push(t!("build-run-simulator-boot-failed"), Some(1));
                return;
            }
        }
        let _ = Command::new("open").arg("-a").arg("Simulator").spawn();
        if let Some(flag) = &refresh_flag {
            flag.store(true, Ordering::Relaxed);
        }
        push(t!("build-run-device-running", name = sim.name.as_str()), Some(0));
    });
}

fn shutdown_ios_simulators(task: &Shared<Task>, refresh_flag: Arc<AtomicBool>, ctx: &egui::Context) {
    *task.lock().unwrap() = Task { running: true, lines: vec![], code: None };
    let (task, ctx) = (task.clone(), ctx.clone());
    std::thread::spawn(move || {
        let mut code = 0;
        let mut lines = vec![];
        for s in list_sims().into_iter().filter(|s| s.booted) {
            let ok = Command::new("/usr/bin/xcrun").args(["simctl", "shutdown", &s.udid]).output().map(|o| o.status.success()).unwrap_or(false);
            lines.push(if ok { t!("build-run-simulator-shut-down", name = s.name.as_str()) } else { t!("build-run-simulator-shutdown-failed") });
            if !ok {
                code = 1;
            }
        }
        if lines.is_empty() {
            lines.push(t!("build-run-no-simulator-running"));
        }
        *task.lock().unwrap() = Task { running: false, lines, code: Some(code) };
        if code == 0 {
            refresh_flag.store(true, Ordering::Relaxed);
        }
        ctx.request_repaint();
    });
}

pub fn check_xcode() -> XcodeInfo {
    if !cfg!(target_os = "macos") {
        return XcodeInfo { checked: true, installed: false, ..Default::default() };
    }
    let out = |prog: &str, args: &[&str]| {
        Command::new(prog).args(args).output().ok().filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
    };
    if !Path::new("/Applications/Xcode.app").exists() {
        return XcodeInfo { checked: true, ..Default::default() };
    }
    let version = out("/usr/bin/xcodebuild", &["-version"]).and_then(|s| s.lines().next().map(String::from)).unwrap_or_default();
    let sim_sdk = out("/usr/bin/xcrun", &["--sdk", "iphonesimulator", "--show-sdk-version"]).unwrap_or_default();
    let runtimes = out("/usr/bin/xcrun", &["simctl", "list", "runtimes", "-j"])
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v.get("runtimes").and_then(|r| r.as_array()).cloned())
        .map(|a| {
            a.iter()
                .filter(|r| r.get("isAvailable").and_then(|x| x.as_bool()).unwrap_or(false))
                .filter_map(|r| {
                    let id = r.get("identifier").and_then(|x| x.as_str()).unwrap_or("");
                    match parse_runtime_id(id) {
                        Some((os, v)) => (os == "iOS").then_some(v),
                        None => (r.get("platform").and_then(|x| x.as_str()) == Some("iOS")).then(|| r.get("version").and_then(|x| x.as_str()).unwrap_or("").to_string()),
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    XcodeInfo { checked: true, installed: true, version, sim_sdk, runtimes }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Fix {
    InstallIosPlatform,
    Retry,
    CleanRun,
    RefreshDevices,
    StopAll,
    OpenXcode,
    OpenSimulator,
    Doctor,
    Copy(String),
    Url(String),
}

#[derive(Clone, Debug)]
pub struct Issue {
    pub title: String,
    pub detail: String,
    pub fixes: Vec<(String, Fix)>,
}

pub fn diagnose(lines: &[String], xc: &XcodeInfo) -> Vec<Issue> {
    let text = lines.join("\n");
    let has = |p: &str| text.contains(p);
    let mut v = vec![];
    if has("is not installed. Please download and install the platform") || (has("No Xcode build settings have been found") && xc.missing_ios()) {
        let ver = text
            .split("error:iOS ")
            .nth(1)
            .and_then(|r| r.split_whitespace().next())
            .map(String::from)
            .unwrap_or_else(|| xc.sim_sdk.clone());
        v.push(Issue {
            title: t!("build-run-ios-platform-missing-title", version = ver.as_str()),
            detail: t!(
                "build-run-ios-platform-missing-detail",
                version = ver.as_str(),
                xcode = if xc.version.is_empty() { "Xcode".to_string() } else { xc.version.clone() },
                installed = if xc.runtimes.is_empty() { t!("build-run-none") } else { xc.runtimes.join(", ") }
            ),
            fixes: vec![
                (t!("build-run-fix-install-ios-platform"), Fix::InstallIosPlatform),
                (t!("build-run-fix-open-xcode-settings-components"), Fix::OpenXcode),
            ],
        });
    } else if has("No Xcode build settings have been found") {
        v.push(Issue {
            title: t!("build-run-issue-xcode-couldn-t-read-the-ios"),
            detail: t!("build-run-issue-clean-the-build-and-run-again"),
            fixes: vec![(t!("build-run-fix-clean-and-run-again"), Fix::CleanRun), (t!("build-run-fix-open-in-xcode"), Fix::OpenXcode), (t!("build-run-fix-run-flutter-doctor"), Fix::Doctor)],
        });
    }
    if has("agreed to the Xcode license") || has("Xcode license") {
        v.push(Issue {
            title: t!("build-run-issue-the-xcode-licence-hasn-t-been"),
            detail: t!("build-run-issue-accept-it-once-in-terminal-with"),
            fixes: vec![(t!("build-run-fix-copy-sudo-xcodebuild-license-accept"), Fix::Copy("sudo xcodebuild -license accept".into()))],
        });
    }
    if has("requires a development team") || has("No profiles for") || has("Signing for \"Runner\"") || has("No valid code signing") {
        v.push(Issue {
            title: t!("build-run-issue-ios-signing-needs-your-apple-team"),
            detail: t!("build-run-issue-running-on-a-real-iphone-needs"),
            fixes: vec![(t!("build-run-fix-open-in-xcode"), Fix::OpenXcode)],
        });
    }
    if has("CocoaPods not installed") || has("pod: command not found") || has("CocoaPods not found") {
        v.push(Issue {
            title: t!("build-run-issue-cocoapods-is-missing"),
            detail: t!("build-run-issue-cocoapods-is-required-for-running-apps"),
            fixes: vec![(t!("build-run-fix-copy-brew-install-cocoapods"), Fix::Copy("brew install cocoapods".into()))],
        });
    }
    if has("CocoaPods's specs repository is too out-of-date") {
        v.push(Issue {
            title: t!("build-run-issue-cocoapods-needs-an-update-of-its"),
            detail: t!("build-run-issue-run-the-command-below-in-terminal"),
            fixes: vec![(t!("build-run-fix-copy-pod-repo-update"), Fix::Copy("pod repo update".into()))],
        });
    }
    if has("Unable to boot") || (has("Unable to launch") && has("Simulator")) {
        v.push(Issue {
            title: t!("build-run-issue-the-simulator-didn-t-start"),
            detail: t!("build-run-issue-open-the-simulator-app-wait-for"),
            fixes: vec![(t!("build-run-fix-open-simulator"), Fix::OpenSimulator)],
        });
    }
    if has("Android license status unknown") || has("android-licenses") {
        v.push(Issue {
            title: t!("build-run-issue-android-licences-aren-t-accepted"),
            detail: t!("build-run-issue-accept-them-once-in-terminal"),
            fixes: vec![(t!("build-run-fix-copy-flutter-doctor-android-licenses"), Fix::Copy("flutter doctor --android-licenses".into()))],
        });
    }
    if has("No supported devices found with name or id matching") || has("No devices found with name or id matching") || has("is not connected") {
        v.push(Issue {
            title: t!("build-run-issue-this-device-isn-t-available-anymore"),
            detail: t!("build-run-issue-it-was-turned-off-or-disconnected"),
            fixes: vec![(t!("build-run-fix-refresh-devices"), Fix::RefreshDevices), (t!("build-run-fix-open-simulator"), Fix::OpenSimulator)],
        });
    }
    if has("Waiting for another flutter command to release the startup lock") {
        v.push(Issue {
            title: t!("build-run-issue-another-flutter-command-is-still-running"),
            detail: t!("build-run-issue-flutter-runs-one-command-at-a"),
            fixes: vec![(t!("build-run-fix-stop-all-runs"), Fix::StopAll)],
        });
    }
    if has("Error running pod install") || has("pod install` failed") || has("CocoaPods could not find compatible versions") {
        v.push(Issue {
            title: t!("build-run-issue-cocoapods-couldn-t-install-the-ios"),
            detail: t!("build-run-issue-cleaning-the-build-makes-cocoapods-start"),
            fixes: vec![(t!("build-run-fix-clean-and-run-again"), Fix::CleanRun), (t!("build-run-fix-copy-pod-repo-update"), Fix::Copy("pod repo update".into()))],
        });
    }
    if has("Unicode Normalization not appropriate for ASCII-8BIT") || has("requires your terminal to be using UTF-8") {
        v.push(Issue {
            title: t!("build-run-issue-cocoapods-needed-utf-8-text"),
            detail: t!("build-run-issue-runs-now-always-use-utf-8"),
            fixes: vec![(t!("build-run-fix-try-again"), Fix::Retry)],
        });
    }
    if has("Unsupported class file major version") || has("requires Java") || has("Could not determine java version") || has("Unable to locate a Java Runtime") {
        v.push(Issue {
            title: t!("build-run-issue-android-builds-need-a-newer-java"),
            detail: t!("build-run-issue-point-flutter-at-the-java-that"),
            fixes: vec![
                (t!("build-run-fix-copy-flutter-config-jdk-dir"), Fix::Copy("flutter config --jdk-dir \"/Applications/Android Studio.app/Contents/jbr/Contents/Home\"".into())),
                (t!("build-run-fix-run-flutter-doctor"), Fix::Doctor),
            ],
        });
    }
    let namespace = lines.iter().find(|l| l.contains("Namespace not specified"));
    if let Some(line) = namespace {
        let package = line
            .split("pub.dev/")
            .nth(1)
            .and_then(|rest| rest.split('/').next())
            .map(|folder| folder.rsplit_once('-').map(|(name, version)| format!("{name} {version}")).unwrap_or_else(|| folder.to_string()));
        let package = package.unwrap_or_else(|| t!("build-run-a-package"));
        v.push(Issue {
            title: t!("build-run-package-too-old-title", package = package.as_str()),
            detail: t!("build-run-package-too-old-detail", package = package.as_str()),
            fixes: vec![(t!("build-run-fix-export-and-run-again"), Fix::Retry)],
        });
    }
    if namespace.is_none() && (has("Gradle task assembleDebug failed") || has("Gradle build failed")) {
        v.push(Issue {
            title: t!("build-run-issue-the-android-build-failed"),
            detail: t!("build-run-issue-flutter-doctor-usually-shows-what-s"),
            fixes: vec![(t!("build-run-fix-run-flutter-doctor"), Fix::Doctor)],
        });
    }
    if let Some(l) = lines.iter().find(|l| l.contains("lib/") && l.contains(".dart:") && l.contains("Error")) {
        v.push(Issue {
            title: t!("build-run-issue-the-generated-code-has-an-error"),
            detail: t!("build-run-generated-code-error-detail", line = l.as_str()),
            fixes: vec![],
        });
    }
    if v.is_empty() && (has("Error launching application") || has("Could not build the application") || has("BUILD FAILED") || has("Error: Unable to") || has("Failed to build")) {
        v.push(Issue {
            title: t!("build-run-issue-the-app-couldn-t-be-built"),
            detail: t!("build-run-issue-most-of-the-time-an-old"),
            fixes: vec![(t!("build-run-fix-clean-and-run-again"), Fix::CleanRun), (t!("build-run-fix-try-again"), Fix::Retry), (t!("build-run-fix-run-flutter-doctor"), Fix::Doctor)],
        });
    }
    if has("Developer Mode") && has("disabled") {
        v.push(Issue {
            title: t!("build-run-issue-developer-mode-is-off-on-the"),
            detail: t!("build-run-issue-on-the-iphone-settings-privacy-security"),
            fixes: vec![],
        });
    }
    v
}

pub fn open_in_xcode(dir: &Path, macos: bool) -> bool {
    if !cfg!(target_os = "macos") {
        return false;
    }
    let base = dir.join(if macos { "macos" } else { "ios" });
    for f in ["Runner.xcworkspace", "Runner.xcodeproj"] {
        if base.join(f).exists() {
            return Command::new("open").arg("-a").arg("Xcode").arg(base.join(f)).spawn().is_ok();
        }
    }
    false
}

fn apply_fix(lr: &mut LocalRun, ctx: &egui::Context, fix: &Fix, macos: bool) {
    match fix {
        Fix::InstallIosPlatform => {
            if cfg!(target_os = "macos") {
                spawn_task(&lr.platform_task, ctx, PathBuf::from("/usr/bin/xcodebuild"), vec!["-downloadPlatform".into(), "iOS".into()], None, "/usr/bin:/bin:/usr/sbin:/sbin".into());
            }
        }
        Fix::OpenXcode => {
            if cfg!(target_os = "macos") && !open_in_xcode(&lr.project_dir(), macos) {
                let _ = Command::new("open").arg("-a").arg("Xcode").spawn();
            }
        }
        Fix::OpenSimulator => {
            if cfg!(target_os = "macos") {
                let _ = Command::new("open").arg("-a").arg("Simulator").spawn();
            }
        }
        Fix::Doctor => {
            lr.tab = 1;
            lr.step = 1;
            if let (Some(f), Some(s)) = (lr.flutter(), lr.current_sdk()) {
                spawn_task(&lr.doctor, ctx, f, vec!["doctor".into(), "-v".into()], None, path_env(&s.path));
            }
        }
        Fix::Copy(t) => ctx.copy_text(t.clone()),
        Fix::Url(u) => ctx.open_url(egui::OpenUrl::new_tab(u)),
        Fix::Retry => {
            let targets = if lr.last_targets.is_empty() {
                lr.devices.iter().filter(|d| d.supported && lr.selected.contains(&d.id)).map(|d| d.id.clone()).collect()
            } else {
                lr.last_targets.clone()
            };
            if !targets.is_empty() {
                lr.pending_run = Some(targets);
            }
        }
        Fix::CleanRun => {
            lr.stop_all();
            start_clean(lr, ctx);
            let targets = if lr.last_targets.is_empty() {
                lr.devices.iter().filter(|d| d.supported && lr.selected.contains(&d.id)).map(|d| d.id.clone()).collect()
            } else {
                lr.last_targets.clone()
            };
            if !targets.is_empty() {
                lr.pending_run = Some(targets);
            }
        }
        Fix::RefreshDevices => {
            if let (Some(f), Some(s)) = (lr.flutter(), lr.current_sdk()) {
                spawn_task(&lr.devices_task, ctx, f, vec!["devices".into(), "--machine".into()], None, path_env(&s.path));
            }
        }
        Fix::StopAll => lr.stop_all(),
    }
}

fn issue_card(lr: &mut LocalRun, ui: &mut Ui, ctx: &egui::Context, issue: &Issue, macos: bool) {
    egui::Frame::new()
        .fill(hue(ui, Role::BuildRunWarningFill))
        .stroke(Stroke::new(1.0, hue(ui, Role::BuildStudioYellow)))
        .corner_radius(10)
        .inner_margin(egui::Margin::same(10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(format!("⚠  {}", issue.title)).strong().size(13.5).color(hue(ui, Role::BuildStudioYellow)));
            ui.label(RichText::new(&issue.detail).size(12.0).color(hue(ui, Role::Text)));
            if !issue.fixes.is_empty() {
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    for (label, fix) in &issue.fixes {
                        if !cfg!(target_os = "macos") && matches!(fix, Fix::InstallIosPlatform | Fix::OpenXcode | Fix::OpenSimulator) {
                            continue;
                        }
                        let primary = matches!(fix, Fix::InstallIosPlatform | Fix::CleanRun | Fix::Retry | Fix::RefreshDevices);
                        let b = if primary {
                            egui::Button::new(RichText::new(label).color(hue(ui, Role::AccentText))).fill(hue(ui, Role::Accent))
                        } else {
                            egui::Button::new(label.as_str())
                        };
                        let busy = (matches!(fix, Fix::InstallIosPlatform) && lr.platform_task.lock().unwrap().running)
                            || (matches!(fix, Fix::CleanRun | Fix::Retry) && (lr.clean_task.lock().unwrap().running || lr.pending_run.is_some()));
                        if ui.add_enabled(!busy, b).clicked() {
                            apply_fix(lr, ctx, fix, macos);
                        }
                    }
                });
            }
            if matches!(issue.fixes.first(), Some((_, Fix::InstallIosPlatform))) {
                let (running, lines, code) = {
                    let t = lr.platform_task.lock().unwrap();
                    (t.running, t.lines.clone(), t.code)
                };
                if running {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(RichText::new(t!("build-run-installing-the-ios-platform-with")).color(hue(ui, Role::TextMuted)));
                    });
                }
                if !lines.is_empty() {
                    task_log(ui, "platform_log", &lines, 120.0);
                }
                if code == Some(0) {
                    ui.label(RichText::new(t!("build-run-ios-platform-installed-run-again")).color(hue(ui, Role::Success)));
                }
            }
        });
    ui.add_space(6.0);
}

fn detect_ides() -> Vec<(String, PathBuf)> {
    fullapp_platform::open_with::installed(fullapp_platform::open_with::Os::current(), &home(), &fullapp_platform::open_with::which)
}

fn path_env(sdk: &Path) -> String {
    let h = home();
    let android = android_sdk().unwrap_or_else(|| if cfg!(target_os = "macos") { h.join("Library/Android/sdk") } else { h.join("Android/Sdk") });
    let mut dirs = vec![sdk.join("bin")];
    dirs.extend(fullapp_platform::tools::path_dirs());
    dirs.extend(["/opt/homebrew/bin", "/opt/homebrew/sbin", "/usr/local/bin", "/opt/homebrew/opt/ruby/bin", "/usr/local/opt/ruby/bin"].map(PathBuf::from));
    dirs.extend([h.join(".rbenv/shims"), h.join(".gem/bin")]);
    dirs.extend(fullapp_platform::tools::usual_dirs());
    dirs.extend([android.join("platform-tools"), android.join("emulator"), h.join(".pub-cache/bin")]);
    fullapp_platform::tools::join_unique(dirs).to_string_lossy().into_owned()
}

fn tool_env(cmd: &mut Command, path: &str) {
    cmd.env("PATH", path).env("LANG", "en_US.UTF-8").env("LC_ALL", "en_US.UTF-8");
    if std::env::var("ANDROID_HOME").is_err() {
        if let Some(a) = android_sdk() {
            cmd.env("ANDROID_HOME", a);
        }
    }
}

impl LocalRun {
    pub fn current_sdk(&self) -> Option<&Sdk> {
        self.sdks.get(self.sdk)
    }

    pub fn chosen_sdk(&self) -> Option<Sdk> {
        let custom = Path::new(self.custom_sdk.trim());
        let bin = if cfg!(windows) { "bin/flutter.bat" } else { "bin/flutter" };
        if !self.detected && !self.custom_sdk.trim().is_empty() && custom.join(bin).exists() {
            let version = sdk_version(custom).unwrap_or_else(|| "unknown".into());
            return Some(Sdk { path: custom.to_path_buf(), version, source: "Custom path".into() });
        }
        self.current_sdk().cloned()
    }

    fn flutter(&self) -> Option<PathBuf> {
        let bin = if cfg!(windows) { "bin/flutter.bat" } else { "bin/flutter" };
        self.current_sdk().map(|s| s.path.join(bin))
    }

    pub fn refresh_detection(&mut self) {
        self.sdks = detect_sdks(&self.custom_sdk);
        self.sdk = self
            .sdks
            .iter()
            .position(|s| s.source == "Custom path")
            .or_else(|| self.sdks.iter().position(|s| s.version == REQUIRED_FLUTTER))
            .or_else(|| (0..self.sdks.len()).max_by_key(|i| parse_ver(&self.sdks[*i].version)))
            .unwrap_or(0);
        self.prereqs = prereqs();
        let xc = self.xcode.clone();
        if cfg!(target_os = "macos") {
            std::thread::spawn(move || *xc.lock().unwrap() = check_xcode());
        } else {
            *xc.lock().unwrap() = XcodeInfo { checked: true, installed: false, ..Default::default() };
        }
        self.ides = detect_ides();
        if self.ide.is_empty() {
            self.ide = self.ides.first().map(|i| i.0.clone()).unwrap_or_default();
        }
        self.detected = true;
    }

    pub fn project_dir(&self) -> PathBuf {
        PathBuf::from(&self.export_dir)
    }

    pub fn demo_run(&mut self) {
        let dev = |id: &str, name: &str, platform: &str, emulator: bool| FDevice {
            id: id.into(),
            name: name.into(),
            platform: platform.into(),
            detail: platform.into(),
            emulator,
            supported: true,
        };
        self.devices = vec![
            dev("D48ABBC7-A752-42AA-AA93-EFE44268DD5C", "iPhone 16e", "ios", true),
            dev("macos", "macOS", "darwin", false),
            dev("chrome", "Chrome", "web-javascript", false),
        ];
        self.devices.push(FDevice {
            id: "emulator-5554".into(),
            name: "sdk gphone16k arm64".into(),
            platform: "android-arm64".into(),
            detail: "android-arm64".into(),
            emulator: true,
            supported: true,
        });
        self.selected.insert(self.devices[0].id.clone());
        self.selected.insert("macos".into());
        let log = [
            "$ flutter run -d D48ABBC7-A752-42AA-AA93-EFE44268DD5C --debug",
            "Resolving dependencies...",
            "Got dependencies!",
            "Launching lib/main.dart on iPhone 16e in debug mode...",
            "No Xcode build settings have been found. Please check possible errors above.",
            "Could not build the application for the simulator.",
            "Error launching application on iPhone 16e.",
            "flutter run ended (exit code 1)",
        ];
        self.sessions.push(Session {
            device: self.devices[0].clone(),
            child: Default::default(),
            stdin: Default::default(),
            log: std::sync::Arc::new(std::sync::Mutex::new(log.iter().map(|l| l.to_string()).collect())),
            status: std::sync::Arc::new(std::sync::Mutex::new("Failed".into())),
            scanned: 0,
            started: std::time::Instant::now(),
            kill_at: Default::default(),
        });
        let mac = [
            "$ flutter run -d macos --debug",
            "Got dependencies!",
            "Launching lib/main.dart on macOS in debug mode...",
            "Building macOS application...",
            "✓ Built build/macos/Build/Products/Debug/my_app.app",
            "Syncing files to device macOS...",
            "Flutter run key commands.",
            "r Hot reload. 🔥🔥🔥",
            "The Flutter DevTools debugger and profiler on macOS is available at: http://127.0.0.1:9100?uri=http://127.0.0.1:52011/abc=/",
        ];
        self.sessions.push(Session {
            device: self.devices[1].clone(),
            child: Default::default(),
            stdin: Default::default(),
            log: std::sync::Arc::new(std::sync::Mutex::new(mac.iter().map(|l| l.to_string()).collect())),
            status: std::sync::Arc::new(std::sync::Mutex::new("Running".into())),
            scanned: 0,
            started: std::time::Instant::now(),
            kill_at: Default::default(),
        });
        self.log_view = Some(0);
        self.detected = false;
    }

    pub fn running_count(&self) -> usize {
        self.sessions.iter().filter(|s| matches!(s.status.lock().unwrap().as_str(), "Running" | "Building" | "Reloading" | "Restarting")).count()
    }

    pub fn stop_all(&mut self) {
        for s in &self.sessions {
            send_keys(s, "q");
            if let Some(c) = s.child.lock().unwrap().as_mut() {
                let _ = c.kill();
            }
        }
    }
}

fn run_into(task: &Shared<Task>, ctx: &egui::Context, program: &Path, args: &[String], cwd: Option<&Path>, path: &str) -> i32 {
    task.lock().unwrap().lines.push(format!("$ {} {}", program.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default(), args.join(" ")));
    let mut cmd = Command::new(program);
    cmd.args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    tool_env(&mut cmd, path);
    if let Some(c) = cwd {
        cmd.current_dir(c);
    }
    match cmd.spawn() {
        Err(e) => {
            task.lock().unwrap().lines.push(t!("build-run-could-not-start", error = e.to_string()));
            -1
        }
        Ok(mut child) => {
            let err = child.stderr.take();
            let (t2, c2) = (task.clone(), ctx.clone());
            let h = std::thread::spawn(move || {
                if let Some(e) = err {
                    for l in BufReader::new(e).lines().map_while(Result::ok) {
                        t2.lock().unwrap().lines.push(l);
                        c2.request_repaint();
                    }
                }
            });
            if let Some(o) = child.stdout.take() {
                for l in BufReader::new(o).lines().map_while(Result::ok) {
                    task.lock().unwrap().lines.push(l);
                    ctx.request_repaint();
                }
            }
            let _ = h.join();
            child.wait().ok().and_then(|s| s.code()).unwrap_or(-1)
        }
    }
}

fn spawn_task(task: &Shared<Task>, ctx: &egui::Context, program: PathBuf, args: Vec<String>, cwd: Option<PathBuf>, path: String) {
    *task.lock().unwrap() = Task { running: true, ..Default::default() };
    let (task, ctx) = (task.clone(), ctx.clone());
    std::thread::spawn(move || {
        let code = run_into(&task, &ctx, &program, &args, cwd.as_deref(), &path);
        let mut t = task.lock().unwrap();
        t.code = Some(code);
        t.running = false;
        ctx.request_repaint();
    });
}

fn write_files(dir: &Path, files: &[crate::export::codegen::CodeFile], project: &crate::core::model::Project) -> std::io::Result<usize> {
    let errors = crate::editor::code::file_editor::project_errors(project);
    if !errors.is_empty() {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, errors.join("\n")));
    }
    let images = crate::render::media::export_files(project)?;
    let export_files = crate::editor::code::file_editor::for_export(project, dir, files);
    crate::editor::code::file_editor::validate_export(&export_files)?;
    let (n, mut kept) = crate::export::codegen::write_generated(dir, &export_files)?;
    let bytes: Vec<_> = images.iter().map(|(p, b)| (p.as_str(), b.as_slice())).collect();
    let (_, image_kept) = crate::export::codegen::write_generated_bytes(dir, &bytes)?;
    kept.extend(image_kept);
    KEPT.lock().unwrap().extend(kept);
    Ok(n + images.len())
}

static KEPT: Mutex<Vec<String>> = Mutex::new(Vec::new());

pub fn take_kept() -> Vec<String> {
    std::mem::take(&mut *KEPT.lock().unwrap())
}

fn state_sig(p: &crate::core::model::Project) -> String {
    let mut s = String::new();
    for v in &p.app_state {
        s.push_str(&format!("a:{}:{:?}:{};", v.name, v.ty, v.is_list));
    }
    for pg in &p.pages {
        for v in &pg.state {
            s.push_str(&format!("p:{}:{}:{:?};", pg.name, v.name, v.ty));
        }
    }
    for d in &p.data_types {
        for f in &d.fields {
            s.push_str(&format!("d:{}:{}:{:?};", d.name, f.name, f.ty));
        }
    }
    s
}

fn project_hash(p: &crate::core::model::Project) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    serde_json::to_string(p).unwrap_or_default().hash(&mut h);
    h.finish()
}

#[cfg(test)]
pub fn start_export_for_test(local: &mut LocalRun, editor: &mut Editor, ctx: &egui::Context) {
    start_export(local, editor, ctx);
}

pub const CUSTOM_CODE_ERRORS: &str = "[CLI ERROR] The custom code doesn't compile: fix it first (Custom Code shows each error at its line).";

fn start_export(local: &mut LocalRun, editor: &mut Editor, ctx: &egui::Context) {
    ensure_folder(local, editor);
    let known = crate::editor::code::check::known_errors(&editor.project);
    let check_dir = crate::editor::code::check::work_dir(&editor.project, &crate::editor::code::check::owner_of(&editor.project, editor.path.as_deref()));
    let lr = &mut *local;
    let Some(sdk) = lr.current_sdk().cloned() else { return };
    if !known.is_empty() {
        let mut lines: Vec<String> = known.iter().map(|e| format!("[CLI ERROR] {}", e.describe())).collect();
        lines.push(CUSTOM_CODE_ERRORS.into());
        *lr.export_task.lock().unwrap() = Task { lines, code: Some(1), running: false };
        return;
    }
    let bin = if cfg!(windows) { "bin/flutter.bat" } else { "bin/flutter" };
    let dart_bin = if cfg!(windows) { "bin/dart.bat" } else { "bin/dart" };
    let flutter = sdk.path.join(bin);
    let dart = sdk.path.join(dart_bin);
    let dir = lr.project_dir();
    let files = crate::export::codegen::all_files(&editor.project);
    let project = editor.project.clone();
    let targets: Vec<String> = if !lr.run_targets.is_empty() {
        lr.run_targets.clone()
    } else {
        lr.selected.iter().cloned().collect()
    };
    let platforms = export_platforms_for_devices(crate::setting::platform_settings::enabled(&project), &lr.devices, &targets);
    let perms = crate::setting::project_setup::permission::model::permissions(&editor.project);
    let package = editor.project.package_name.clone();
    let format = lr.format_code;
    let path = path_env(&sdk.path);
    lr.exported_hash = project_hash(&editor.project);
    lr.last_pubspec = crate::export::codegen::pubspec(&editor.project).text;
    lr.last_state_sig = state_sig(&editor.project);
    let task = lr.export_task.clone();
    *task.lock().unwrap() = Task { running: true, ..Default::default() };
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let say = |m: String| {
            task.lock().unwrap().lines.push(m);
            ctx.request_repaint();
        };
        say("Exporting project...".into());
        say(format!("[CLI INFO] Flutter version: {}", sdk.version));
        if crate::editor::code::check::has_dart_code(&project) {
            say("[CLI INFO] Checking custom code...".into());
            match crate::editor::code::check::check(&project, Some(&sdk.path), &check_dir, &std::sync::atomic::AtomicBool::new(false), false) {
                crate::editor::code::check::Outcome::Checked { errors, skipped } if errors.is_empty() => {
                    say(if skipped { "[CLI INFO] Custom code unchanged since its last check: no errors".into() } else { "[CLI INFO] Custom code checked: no errors".into() });
                }
                crate::editor::code::check::Outcome::Checked { errors, .. } => {
                    for e in &errors {
                        say(format!("[CLI ERROR] {}", e.describe()));
                    }
                    say(CUSTOM_CODE_ERRORS.into());
                    let mut t = task.lock().unwrap();
                    t.lines.push("Code export failed (exit code 1)".into());
                    t.code = Some(1);
                    t.running = false;
                    ctx.request_repaint();
                    return;
                }
                crate::editor::code::check::Outcome::Failed(e) => say(format!("[CLI WARN] Custom code couldn't be checked: {e}")),
                crate::editor::code::check::Outcome::NoSdk | crate::editor::code::check::Outcome::Cancelled => {}
            }
        }
        say("[CLI INFO] Exporting code...".into());
        let mut code = 0;
        if !dir.join("pubspec.yaml").exists() || platforms.iter().any(|p| !dir.join(p).exists()) {
            let _ = std::fs::create_dir_all(&dir);
            code = run_into(
                &task,
                &ctx,
                &flutter,
                &["create".into(), "--org".into(), "com.fullapp".into(), "--project-name".into(), package.clone(), "--platforms".into(), platforms.join(","), ".".into()],
                Some(&dir),
                &path,
            );
        }
        if code == 0 {
            let _ = std::fs::remove_file(dir.join("test/widget_test.dart"));
            match write_files(&dir, &files, &project) {
                Ok(n) => {
                    say(format!("Wrote {n} generated files"));
                    let kept_exports = take_kept();
                    let preserved = crate::editor::code::file_editor::preserve_kept(&dir, &kept_exports);
                    for k in kept_exports.iter().filter(|k| !crate::export::codegen::is_generated_code(k)) {
                        say(format!("[CLI WARN] Kept your changes in {k} (changed since FullApp wrote it)"));
                    }
                    for e in crate::export::codegen::hand_edit_errors(&kept_exports) {
                        say(format!("[CLI ERROR] {e}"));
                    }
                    for l in crate::setting::project_setup::permission::model::patch_permissions(&dir, &perms) {
                        say(l);
                    }
                    for l in crate::setting::integration::admob::patch_admob(&project, &dir) {
                        say(l);
                    }
                    match crate::setting::platform_settings::patch(&project, &dir) {
                        Ok(kept) => {
                            for file in kept {
                                say(format!("[CLI WARN] Kept your changes in {file}"));
                            }
                        }
                        Err(error) => {
                            say(format!("[CLI ERROR] Platform configuration failed: {error}"));
                            code = 1;
                        }
                    }
                    if let Err(error) = crate::editor::code::file_editor::restore_kept(preserved).and_then(|_| crate::editor::code::file_editor::finish_export(&project, &dir, &kept_exports)) {
                        say(format!("[CLI ERROR] Could not finalize platform files: {error}"));
                        code = 1;
                    }
                }
                Err(e) => {
                    say(format!("Failed to export code: {e}"));
                    code = 1;
                }
            }
            for os in ["ios", "macos"] {
                let podfile = dir.join(os).join("Podfile");
                if let Ok(bytes) = std::fs::read(&podfile) {
                    let hash = podfile_hash(&bytes);
                    let mark = dir.join(os).join(".ff_podfile_lock_hash");
                    let old = std::fs::read_to_string(&mark).unwrap_or_default();
                    if old.trim() != hash {
                        if !old.trim().is_empty() {
                            let _ = std::fs::remove_file(dir.join(os).join("Podfile.lock"));
                            let _ = std::fs::remove_dir_all(dir.join(os).join("Pods"));
                            say(format!("{os}/Podfile changed: CocoaPods will install the libraries again"));
                        }
                        let _ = std::fs::write(&mark, &hash);
                    }
                }
            }
            let vs = dir.join(".vscode");
            let _ = std::fs::create_dir_all(&vs);
            let _ = std::fs::write(vs.join("settings.json"), format!("{{\n  \"dart.flutterSdkPath\": {}\n}}\n", serde_json::to_string(&sdk.path.display().to_string()).unwrap_or_default()));
        }
        if code == 0 {
            say(format!("[CLI INFO] Code exported to {}", dir.display()));
        }
        if code == 0 {
            say("Running pub get".into());
            code = run_into(&task, &ctx, &flutter, &["pub".into(), "get".into()], Some(&dir), &path);
        }
        {
            let mut t = task.lock().unwrap();
            t.lines.push(if code == 0 { "Code export finished".into() } else { format!("Code export failed (exit code {code})") });
            t.code = Some(code);
            t.running = false;
            ctx.request_repaint();
        }
        if code == 0 && format {
            let ft: Shared<Task> = Default::default();
            let before = crate::export::codegen::unchanged_since_written(&dir);
            let fcode = run_into(&ft, &ctx, &dart, &["format".into(), "lib".into()], Some(&dir), &path);
            if fcode == 0 {
                if let Err(error) = crate::export::codegen::record_formatted(&dir, &before) {
                    task.lock().unwrap().lines.push(format!("[CLI WARN] Couldn't record the formatted files: {error}"));
                }
            }
            if fcode != 0 {
                let last = ft.lock().unwrap().lines.last().cloned().unwrap_or_default();
                task.lock().unwrap().lines.push(format!("[CLI WARN] Background formatting failed: {last}"));
                ctx.request_repaint();
            }
        }
    });
}

pub fn start_build_apk(local: &mut LocalRun, editor: &mut Editor, ctx: &egui::Context) {
    ensure_folder(local, editor);
    let Some(sdk) = local.current_sdk().cloned() else {
        local.tab = 1;
        editor.toast(t!("build-run-no-sdk-toast"));
        return;
    };
    let bin = if cfg!(windows) { "bin/flutter.bat" } else { "bin/flutter" };
    let flutter = sdk.path.join(bin);
    let dir = local.project_dir();
    let files = crate::export::codegen::all_files(&editor.project);
    let project = editor.project.clone();
    let mut platforms = crate::setting::platform_settings::enabled(&project);
    if !platforms.contains(&"android") {
        platforms.push("android");
    }
    let perms = crate::setting::project_setup::permission::model::permissions(&editor.project);
    let package = editor.project.package_name.clone();
    let mode_flag = format!("--{}", MODES[local.mode].to_lowercase());
    let path = path_env(&sdk.path);
    let task = local.apk_task.clone();
    *task.lock().unwrap() = Task { running: true, ..Default::default() };
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let say = |m: String| {
            task.lock().unwrap().lines.push(m);
            ctx.request_repaint();
        };
        let mut code = 0;
        if !dir.join("pubspec.yaml").exists() || !dir.join("android").exists() {
            let _ = std::fs::create_dir_all(&dir);
            code = run_into(
                &task,
                &ctx,
                &flutter,
                &["create".into(), "--org".into(), "com.fullapp".into(), "--project-name".into(), package, "--platforms".into(), platforms.join(","), ".".into()],
                Some(&dir),
                &path,
            );
        }
        if code == 0 {
            match write_files(&dir, &files, &project) {
                Ok(n) => {
                    say(format!("Wrote {n} generated files"));
                    let kept_exports = take_kept();
                    let preserved = crate::editor::code::file_editor::preserve_kept(&dir, &kept_exports);
                    for l in crate::setting::project_setup::permission::model::patch_permissions(&dir, &perms) {
                        say(l);
                    }
                    for l in crate::setting::integration::admob::patch_admob(&project, &dir) {
                        say(l);
                    }
                    if let Err(error) = crate::setting::platform_settings::patch(&project, &dir) {
                        say(format!("[CLI ERROR] Platform configuration failed: {error}"));
                        code = 1;
                    }
                    if let Err(error) = crate::editor::code::file_editor::restore_kept(preserved).and_then(|_| crate::editor::code::file_editor::finish_export(&project, &dir, &kept_exports)) {
                        say(format!("[CLI ERROR] Could not finalize platform files: {error}"));
                        code = 1;
                    }
                }
                Err(e) => {
                    say(format!("[CLI ERROR] Failed to export code: {e}"));
                    code = 1;
                }
            }
        }
        if code == 0 {
            code = run_into(&task, &ctx, &flutter, &["pub".into(), "get".into()], Some(&dir), &path);
        }
        if code == 0 {
            code = run_into(&task, &ctx, &flutter, &["build".into(), "apk".into(), mode_flag], Some(&dir), &path);
        }
        let mut t = task.lock().unwrap();
        if code == 0 {
            t.lines.push(format!("[CLI INFO] APK folder: {}", dir.join("build/app/outputs/flutter-apk").display()));
        } else {
            t.lines.push(format!("[CLI ERROR] APK build failed (exit code {code})"));
        }
        t.code = Some(code);
        t.running = false;
        ctx.request_repaint();
    });
}

fn command_text(command: &str, args: &[&str]) -> String {
    Command::new(command)
        .args(args)
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

fn device_detail(platform: &str) -> String {
    if cfg!(target_os = "macos") && platform.contains("darwin") {
        let version = command_text("sw_vers", &["-productVersion"]);
        let kernel = command_text("uname", &["-r"]);
        if version.is_empty() {
            return platform.into();
        }
        return format!("macOS {version}{} {platform}", if kernel.is_empty() { String::new() } else { format!(" {kernel}") });
    }
    if cfg!(target_os = "macos") && platform.contains("web") {
        let version = command_text("defaults", &["read", "/Applications/Google Chrome.app/Contents/Info.plist", "CFBundleShortVersionString"]);
        if !version.is_empty() {
            return format!("Google Chrome {version}");
        }
    }
    platform.into()
}

fn parse_devices(lines: &[String]) -> Vec<FDevice> {
    let text = lines.iter().filter(|l| !l.starts_with("$ ")).cloned().collect::<Vec<_>>().join("\n");
    let mut offset = 0;
    let mut found = None;
    for line in text.split('\n') {
        let rest = line.trim_start().strip_prefix('[');
        if let Some(r) = rest {
            if r.trim().is_empty() || r.trim_start().starts_with('{') || r.trim_start().starts_with(']') {
                found = Some(offset + line.find('[').unwrap_or(0));
                break;
            }
        }
        offset += line.len() + 1;
    }
    let Some(start) = found else { return vec![] };
    let Some(end) = text.rfind(']') else { return vec![] };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&text[start..=end]) else { return vec![] };
    v.as_array()
        .map(|a| {
            a.iter()
                .map(|d| {
                    let platform = d.get("targetPlatform").and_then(|x| x.as_str()).unwrap_or("");
                    FDevice {
                        id: d.get("id").and_then(|x| x.as_str()).unwrap_or("").into(),
                        name: d.get("name").and_then(|x| x.as_str()).unwrap_or("").into(),
                        platform: platform.into(),
                        detail: device_detail(platform),
                        emulator: d.get("emulator").and_then(|x| x.as_bool()).unwrap_or(false),
                        supported: d.get("isSupported").and_then(|x| x.as_bool()).unwrap_or(true),
                    }
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn parse_emulators(lines: &[String]) -> Vec<(String, String)> {
    lines
        .iter()
        .filter(|l| l.contains('•'))
        .filter_map(|l| {
            let parts: Vec<&str> = l.split('•').map(|p| p.trim()).collect();
            (parts.len() >= 3 && parts[0] != "Id").then(|| (parts[0].to_string(), parts[1].to_string()))
        })
        .collect()
}

fn send_keys(s: &Session, keys: &str) {
    if let Some(stdin) = s.stdin.lock().unwrap().as_mut() {
        let _ = stdin.write_all(keys.as_bytes());
        let _ = stdin.flush();
    }
}

fn start_session(lr: &mut LocalRun, ctx: &egui::Context, dev: FDevice, extra: &[&str]) {
    let Some(sdk) = lr.current_sdk().cloned() else { return };
    let dir = lr.project_dir();
    let mut args = vec!["run".to_string(), "-d".into(), dev.id.clone(), format!("--{}", MODES[lr.mode].to_lowercase())];
    args.extend(extra.iter().map(|a| a.to_string()));
    if lr.brightness > 0 {
        args.push(format!("--dart-define={}={}", crate::export::codegen::Names::STANDARD.brightness_define, BRIGHTNESS[lr.brightness].to_lowercase()));
    }
    for tok in lr.extra_args.split_whitespace() {
        args.push(tok.to_string());
    }
    let log: Shared<Vec<String>> = Arc::new(Mutex::new(vec![format!("[CLI INFO] Code exported to {}", dir.display()), format!("$ flutter {}", args.join(" "))]));
    let status: Shared<String> = Arc::new(Mutex::new("Building".into()));
    let bin = if cfg!(windows) { "bin/flutter.bat" } else { "bin/flutter" };
    let mut cmd = Command::new(sdk.path.join(bin));
    cmd.args(&args).current_dir(&dir).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    tool_env(&mut cmd, &path_env(&sdk.path));
    let session = match cmd.spawn() {
        Err(e) => {
            log.lock().unwrap().push(format!("[CLI ERROR] Failed to run app: {e}"));
            *status.lock().unwrap() = "Failed".into();
            Session {
                device: dev,
                child: Arc::new(Mutex::new(None)),
                stdin: Arc::new(Mutex::new(None)),
                log,
                status,
                scanned: 0,
                started: std::time::Instant::now(),
                kill_at: Default::default(),
            }
        }
        Ok(mut child) => {
            let stdin = child.stdin.take();
            let out = child.stdout.take();
            let err = child.stderr.take();
            let child = Arc::new(Mutex::new(Some(child)));
            let (l2, c2) = (log.clone(), ctx.clone());
            let eh = std::thread::spawn(move || {
                if let Some(e) = err {
                    for l in BufReader::new(e).lines().map_while(Result::ok) {
                        l2.lock().unwrap().push(l);
                        c2.request_repaint();
                    }
                }
            });
            let (l3, s3, c3, ch3) = (log.clone(), status.clone(), ctx.clone(), child.clone());
            std::thread::spawn(move || {
                if let Some(o) = out {
                    let mut generation = 0u32;
                    for l in BufReader::new(o).lines().map_while(Result::ok) {
                        let done = if l.contains("Reloaded ") && l.contains("libraries") {
                            generation += 1;
                            Some(format!("Hot reload completed (generation={generation})"))
                        } else if l.contains("Restarted application") {
                            generation += 1;
                            Some(format!("Hot restart completed (generation={generation})"))
                        } else if l.contains("Hot reload was rejected") || l.contains("Hot reload failed") {
                            Some(format!("[CLI ERROR] Failed to hot reload app: {}", l.trim()))
                        } else if l.contains("Hot restart failed") {
                            Some(format!("[CLI ERROR] Failed to hot restart app: {}", l.trim()))
                        } else {
                            None
                        };
                        if let Some(d) = done {
                            l3.lock().unwrap().push(d);
                        }
                        let next = if l.contains("Flutter run key commands") || l.contains("A Dart VM Service") || l.contains("Reloaded ") || l.contains("Restarted application") {
                            Some("Running")
                        } else if l.contains("Performing hot reload") {
                            Some("Reloading")
                        } else if l.contains("Performing hot restart") {
                            Some("Restarting")
                        } else if l.contains("Application finished") || l.contains("Lost connection to device") {
                            Some("Stopped")
                        } else {
                            None
                        };
                        if let Some(n) = next {
                            *s3.lock().unwrap() = n.into();
                        }
                        l3.lock().unwrap().push(l);
                        c3.request_repaint();
                    }
                }
                let _ = eh.join();
                let code = ch3.lock().unwrap().take().and_then(|mut c| c.wait().ok()).and_then(|s| s.code());
                let mut st = s3.lock().unwrap();
                if st.as_str() != "Stopped" {
                    *st = if code == Some(0) { "Stopped".into() } else { "Failed".into() };
                }
                l3.lock().unwrap().push(format!("flutter run ended (exit code {})", code.map(|c| c.to_string()).unwrap_or("?".into())));
                c3.request_repaint();
            });
            Session {
                device: dev,
                child,
                stdin: Arc::new(Mutex::new(stdin)),
                log,
                status,
                scanned: 0,
                started: std::time::Instant::now(),
                kill_at: Default::default(),
            }
        }
    };
    lr.sessions.push(session);
    let idx = lr.sessions.len() - 1;
    lr.log_view = Some(idx);
    lr.log_source = LogSource::Session(idx);
}

fn start_clean(lr: &mut LocalRun, ctx: &egui::Context) {
    let Some(sdk) = lr.current_sdk().cloned() else { return };
    let dir = lr.project_dir();
    let task = lr.clean_task.clone();
    *task.lock().unwrap() = Task { running: true, lines: vec!["Cleaning the build (flutter clean and CocoaPods files)...".into()], code: None };
    let ctx = ctx.clone();
    let bin = if cfg!(windows) { "bin/flutter.bat" } else { "bin/flutter" };
    std::thread::spawn(move || {
        let code = if dir.join("pubspec.yaml").exists() {
            run_into(&task, &ctx, &sdk.path.join(bin), &["clean".into()], Some(&dir), &path_env(&sdk.path))
        } else {
            0
        };
        for f in ["ios/Pods", "ios/.symlinks", "macos/Pods"] {
            let _ = std::fs::remove_dir_all(dir.join(f));
        }
        for f in ["ios/Podfile.lock", "macos/Podfile.lock"] {
            let _ = std::fs::remove_file(dir.join(f));
        }
        let mut t = task.lock().unwrap();
        t.lines.push("Build cleaned".into());
        t.code = Some(code);
        t.running = false;
        ctx.request_repaint();
    });
}

fn pick_default_device(devices: &[FDevice]) -> Option<&FDevice> {
    devices
        .iter()
        .find(|d| d.supported && d.emulator)
        .or_else(|| devices.iter().find(|d| d.supported && (d.platform.starts_with("android") || d.platform.starts_with("ios"))))
        .or_else(|| devices.iter().find(|d| d.supported && (d.platform.contains("darwin") || d.platform.contains("linux") || d.platform.contains("windows"))))
        .or_else(|| devices.iter().find(|d| d.supported))
}

fn housekeeping(local: &mut LocalRun, editor: &mut Editor, ctx: &egui::Context) {
    if local.sim_needs_refresh.swap(false, Ordering::Relaxed) {
        refresh_devices(local, ctx);
    }
    {
        let t = local.devices_task.lock().unwrap();
        if !t.running && t.code.is_some() && local.parsed_devices_at != t.lines.len() {
            let devices = parse_devices(&t.lines);
            let n = t.lines.len();
            drop(t);
            local.devices = devices;
            local.parsed_devices_at = n;
            let valid_ids: HashSet<String> = local.devices.iter().filter(|d| d.supported).map(|d| d.id.clone()).collect();
            local.selected.retain(|id| valid_ids.contains(id));
            if local.selected.is_empty() {
                if let Some(d) = pick_default_device(&local.devices) {
                    local.selected.insert(d.id.clone());
                }
            }
        }
    }
    if local.pending_run.is_some() && !local.clean_task.lock().unwrap().running && !local.export_task.lock().unwrap().running && !local.run_after_export {
        let t = local.pending_run.take().unwrap_or_default();
        start_run(local, editor, ctx, t);
    }
    for s in &local.sessions {
        let due = s.kill_at.lock().unwrap().map(|t| t.elapsed().as_secs_f32() > 5.0).unwrap_or(false);
        if due {
            *s.kill_at.lock().unwrap() = None;
            if let Some(c) = s.child.lock().unwrap().as_mut() {
                let _ = c.kill();
                s.log.lock().unwrap().push("Flutter didn't stop within 5 s: run ended.".into());
            }
        }
    }
    if local.run_after_export {
        let (running, code) = {
            let t = local.export_task.lock().unwrap();
            (t.running, t.code)
        };
        if !running {
            local.run_after_export = false;
            if code == Some(0) {
                let targets = std::mem::take(&mut local.run_targets);
                let devs: Vec<FDevice> = local.devices.iter().filter(|d| targets.contains(&d.id)).cloned().collect();
                let web = crate::setting::platform_settings::web_build_args(&editor.project);
                for d in devs {
                    let extra = if d.platform.starts_with("web") { web.clone() } else { vec![] };
                    start_session(local, ctx, d, &extra);
                }
            }
        }
    }
}

pub const RELOAD_BUSY: &str = "[CLI INFO] Hot reload already in progress, skipping";

pub fn tick(local: &mut LocalRun, editor: &mut Editor, ctx: &egui::Context) {
    let devices_pending = {
        let t = local.devices_task.lock().unwrap();
        !t.running && t.code.is_some() && local.parsed_devices_at != t.lines.len()
    };
    if local.open
        || local.panel
        || !local.sessions.is_empty()
        || local.pending_run.is_some()
        || local.run_after_export
        || devices_pending
        || local.sim_needs_refresh.load(Ordering::Relaxed)
    {
        housekeeping(local, editor, ctx);
    }
    {
        let mut t = local.platform_task.lock().unwrap();
        if !t.running && t.code == Some(0) && !t.lines.iter().any(|l| l == "[checked]") {
            t.lines.push("[checked]".into());
            let xc = local.xcode.clone();
            std::thread::spawn(move || *xc.lock().unwrap() = check_xcode());
        }
    }
    if local.sessions.is_empty() || editor.time - local.last_check < 1.0 {
        return;
    }
    local.last_check = editor.time;
    if local.auto_restart {
        for s in local.sessions.iter_mut() {
            let log = s.log.lock().unwrap();
            let rejected = log[s.scanned.min(log.len())..].iter().any(|l| {
                let l = l.to_lowercase();
                l.contains("hot reload was rejected") || l.contains("requires a full restart") || l.contains("try performing a hot restart") || l.contains("reload failed")
            });
            s.scanned = log.len();
            drop(log);
            if rejected && s.status.lock().unwrap().as_str() == "Running" {
                s.log.lock().unwrap().push("[AUTO-RELOAD] Hot reload can't apply this change: performing a full restart".into());
                send_keys(s, "R");
            }
        }
    }
    if !local.auto_reload || local.running_count() == 0 || local.export_task.lock().unwrap().running || editor.dirty_at.is_some() {
        return;
    }
    let h = project_hash(&editor.project);
    if h == local.exported_hash {
        return;
    }
    let busy: Vec<Shared<Vec<String>>> = local
        .sessions
        .iter()
        .filter(|s| matches!(s.status.lock().unwrap().as_str(), "Reloading" | "Restarting"))
        .map(|s| s.log.clone())
        .collect();
    if !busy.is_empty() {
        for log in busy {
            let mut l = log.lock().unwrap();
            if l.last().map(|x| x.as_str()) != Some(RELOAD_BUSY) {
                l.push(RELOAD_BUSY.into());
            }
        }
        return;
    }
    local.exported_hash = h;
    let pubspec = crate::export::codegen::pubspec(&editor.project).text;
    let sig = state_sig(&editor.project);
    let new_deps = pubspec != local.last_pubspec;
    let new_fields = sig != local.last_state_sig;
    local.last_pubspec = pubspec;
    local.last_state_sig = sig;
    let dir = local.project_dir();
    let files: Vec<crate::export::codegen::CodeFile> = crate::export::codegen::all_files(&editor.project).into_iter().filter(|f| f.path.starts_with("lib/") || f.path == "pubspec.yaml").collect();
    if let Err(e) = write_files(&dir, &files, &editor.project) {
        for s in &local.sessions {
            s.log.lock().unwrap().push(format!("[AUTO-RELOAD] Error during auto hot reload: {e}"));
        }
        return;
    }
    let running: Vec<(Shared<Option<ChildStdin>>, Shared<Vec<String>>)> = local
        .sessions
        .iter()
        .filter(|s| s.status.lock().unwrap().as_str() == "Running")
        .map(|s| (s.stdin.clone(), s.log.clone()))
        .collect();
    let restart = local.auto_restart && (new_deps || new_fields);
    if !restart {
        for (stdin, log) in &running {
            let mut l = log.lock().unwrap();
            l.push("[AUTO-RELOAD] Triggering auto hot reload...".into());
            if new_deps || new_fields {
                l.push("[AUTO-RELOAD] New packages or state fields may need a full restart (turn on Auto hot restart, or press Hot restart)".into());
            }
            drop(l);
            if let Some(i) = stdin.lock().unwrap().as_mut() {
                let _ = i.write_all(b"r");
                let _ = i.flush();
            }
        }
        return;
    }
    let Some(sdk) = local.current_sdk().cloned() else { return };
    let ctx = ctx.clone();
    let bin = if cfg!(windows) { "bin/flutter.bat" } else { "bin/flutter" };
    std::thread::spawn(move || {
        for (_, log) in &running {
            log.lock().unwrap().push("[AUTO-RELOAD] New packages or state fields: full restart (including pub get)".into());
        }
        if new_deps {
            let t: Shared<Task> = Default::default();
            let code = run_into(&t, &ctx, &sdk.path.join(bin), &["pub".into(), "get".into()], Some(&dir), &path_env(&sdk.path));
            for (_, log) in &running {
                log.lock().unwrap().extend(t.lock().unwrap().lines.iter().cloned());
                if code != 0 {
                    log.lock().unwrap().push("[AUTO-RELOAD] Error during auto hot reload: pub get failed".into());
                }
            }
        }
        for (stdin, _) in &running {
            if let Some(i) = stdin.lock().unwrap().as_mut() {
                let _ = i.write_all(b"R");
                let _ = i.flush();
            }
        }
        ctx.request_repaint();
    });
}

fn start_download(lr: &mut LocalRun, ctx: &egui::Context) {
    let version = lr.download_version.trim().to_string();
    let url = sdk_archive_url(&version);
    let dest = managed_sdk_dir().join(format!("flutter_{version}"));
    let task = lr.download_task.clone();
    *task.lock().unwrap() = Task { running: true, ..Default::default() };
    let ctx = ctx.clone();
    let is_tar_xz = url.ends_with(".tar.xz");
    std::thread::spawn(move || {
        let path = format!("/usr/bin:/bin:/usr/sbin:/sbin:{}", std::env::var("PATH").unwrap_or_default());
        let _ = std::fs::create_dir_all(&dest);
        let archive = dest.join(if is_tar_xz { "flutter.tar.xz" } else { "flutter.zip" });
        let curl = fullapp_platform::open_with::which("curl").unwrap_or_else(|| PathBuf::from("/usr/bin/curl"));
        task.lock().unwrap().lines.push(format!("Downloading {url}"));
        let mut code = run_into(&task, &ctx, &curl, &["-fL".into(), "--progress-bar".into(), "-o".into(), archive.display().to_string(), url.clone()], None, &path);
        if code != 0 {
            task.lock().unwrap().lines.push(format!("Flutter SDK download failed ({code}). Check the version number and your connection."));
        } else {
            task.lock().unwrap().lines.push("Preparing the Flutter SDK".into());
            code = if is_tar_xz {
                let tar = fullapp_platform::open_with::which("tar").unwrap_or_else(|| PathBuf::from("/usr/bin/tar"));
                run_into(&task, &ctx, &tar, &["-xJf".into(), archive.display().to_string(), "-C".into(), dest.display().to_string()], None, &path)
            } else if cfg!(target_os = "macos") {
                run_into(&task, &ctx, Path::new("/usr/bin/ditto"), &["-x".into(), "-k".into(), archive.display().to_string(), dest.display().to_string()], None, &path)
            } else {
                let unzip = fullapp_platform::open_with::which("unzip").unwrap_or_else(|| PathBuf::from("/usr/bin/unzip"));
                run_into(&task, &ctx, &unzip, &["-q".into(), archive.display().to_string(), "-d".into(), dest.display().to_string()], None, &path)
            };
            let _ = std::fs::remove_file(&archive);
            let bin = if cfg!(windows) { "flutter/bin/flutter.bat" } else { "flutter/bin/flutter" };
            if code == 0 && !dest.join(bin).exists() {
                task.lock().unwrap().lines.push("Flutter SDK archive is missing bin/flutter".into());
                code = 1;
            }
            if code == 0 {
                let fl = dest.join(bin);
                code = run_into(&task, &ctx, &fl, &["--version".into()], None, &format!("{}:{path}", dest.join("flutter/bin").display()));
            }
            task.lock().unwrap().lines.push(if code == 0 { "Flutter SDK ready".into() } else { "Setting up the Flutter SDK failed.".into() });
        }
        let mut t = task.lock().unwrap();
        t.code = Some(code);
        t.running = false;
        ctx.request_repaint();
    });
}

fn pill(ui: &mut Ui, text: &str, col: Color32) {
    egui::Frame::new()
        .fill(col.gamma_multiply(0.14))
        .stroke(Stroke::new(1.0, col.gamma_multiply(0.6)))
        .corner_radius(10)
        .inner_margin(egui::Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.5).color(col));
        });
}

fn card(ui: &mut Ui, body: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(hue(ui, Role::SurfacePanel))
        .stroke(Stroke::new(1.0, hue(ui, Role::Line)))
        .corner_radius(10)
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            body(ui);
        });
}

fn task_log(ui: &mut Ui, id: &str, lines: &[String], height: f32) {
    egui::Frame::new()
        .fill(hue(ui, Role::BuildRunConsole))
        .stroke(Stroke::new(1.0, hue(ui, Role::Line)))
        .corner_radius(8)
        .inner_margin(egui::Margin::same(8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::ScrollArea::vertical().id_salt(id).max_height(height).stick_to_bottom(true).auto_shrink([false, true]).show(ui, |ui| {
                for l in lines {
                    let col = if l.contains("[✓]") || l.contains("finished") || l.contains("completed") || l.contains("succeeded") {
                        hue(ui, Role::Success)
                    } else if l.contains("[✗]") || l.to_lowercase().contains("error") || l.contains("failed") {
                        hue(ui, Role::BuildStudioRed)
                    } else if l.contains("[!]") || l.contains("Warning") || l.contains("[CLI WARN]") {
                        hue(ui, Role::BuildStudioYellow)
                    } else if l.starts_with("$ ") {
                        hue(ui, Role::AccentHover)
                    } else {
                        hue(ui, Role::BuildRunConsoleText)
                    };
                    ui.label(RichText::new(l).monospace().size(11.5).color(col));
                }
                if lines.is_empty() {
                    ui.label(RichText::new(t!("build-run-no-output-yet")).color(hue(ui, Role::TextMuted)).size(12.0));
                }
            });
        });
}

fn status_color(on: &egui::Ui, s: &str) -> Color32 {
    match s {
        "Running" => hue(on, Role::Success),
        "Building" | "Reloading" | "Restarting" => hue(on, Role::BuildStudioYellow),
        "Failed" => hue(on, Role::BuildStudioRed),
        _ => hue(on, Role::TextMuted),
    }
}

pub fn window(local: &mut LocalRun, editor: &mut Editor, ctx: &egui::Context) {
    let mut test_mode = TestMode::default();
    let mut dart_preview = DartPreview::default();
    let mut preview = PreviewState::default();
    let mut canvas = CanvasView::default();
    window_unified(local, &mut test_mode, &mut dart_preview, &mut preview, &mut canvas, editor, ctx);
}

pub fn window_unified(
    local: &mut LocalRun,
    test_mode: &mut TestMode,
    dart_preview: &mut DartPreview,
    preview: &mut PreviewState,
    canvas: &mut CanvasView,
    editor: &mut Editor,
    ctx: &egui::Context,
) {
    crate::studio::look::over(ctx, || window_now(local, test_mode, dart_preview, preview, canvas, editor, ctx));
}

fn window_now(
    local: &mut LocalRun,
    test_mode: &mut TestMode,
    dart_preview: &mut DartPreview,
    preview: &mut PreviewState,
    canvas: &mut CanvasView,
    editor: &mut Editor,
    ctx: &egui::Context,
) {
    if local.open {
        local.open = false;
        local.panel = true;
        if local.current_sdk().is_none() {
            local.tab = 1;
        }
    }
    local.embed = true;
    local.logs_popped = false;
    if !local.panel {
        return;
    }
    if !local.detected {
        local.refresh_detection();
    }
    ensure_folder(local, editor);
    if local.devices.is_empty() && !local.devices_task.lock().unwrap().running && local.devices_task.lock().unwrap().code.is_none() && local.current_sdk().is_some() {
        refresh_devices(local, ctx);
    }
    let screen = ctx.content_rect();
    let win_w = (screen.width() - 48.0).clamp(680.0, 920.0);
    let win_h = (screen.height() - 64.0).clamp(500.0, 780.0);
    let title = t!("build-run-window-title", project = editor.project.name.as_str());
    let mut open = true;
    let mut close_after = false;
    egui::Window::new(RichText::new(format!("⚡ {title}")).strong())
        .id(egui::Id::new("local_run_embedded"))
        .open(&mut open)
        .default_size(vec2(win_w, win_h))
        .min_size(vec2(640.0, 460.0))
        .max_size(vec2((screen.width() - 24.0).max(640.0), (screen.height() - 40.0).max(460.0)))
        .collapsible(false)
        .resizable(true)
        .frame(
            egui::Frame::window(&ctx.style())
                .fill(hue(ctx, Role::BgWindow))
                .stroke(Stroke::new(1.0, hue(ctx, Role::Line)))
                .corner_radius(12)
                .inner_margin(egui::Margin::same(14)),
        )
        .show(ctx, |ui| {
            close_after = unified_contents(local, test_mode, dart_preview, preview, canvas, editor, ui);
        });
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) && !egui::Popup::is_any_open(ctx) {
        open = false;
    }
    local.panel = open && !close_after;
}

fn unified_contents(
    local: &mut LocalRun,
    test_mode: &mut TestMode,
    dart_preview: &mut DartPreview,
    preview: &mut PreviewState,
    canvas: &mut CanvasView,
    editor: &mut Editor,
    ui: &mut Ui,
) -> bool {
    let ctx = ui.ctx().clone();
    let mut close_window = false;
    let (status, scol_role, _) = status_line(local);
    let scol = hue(ui, scol_role);

    egui::Frame::new()
        .fill(hue(ui, Role::SurfacePanel))
        .stroke(Stroke::new(1.0, hue(ui, Role::Line)))
        .corner_radius(10)
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                pill(ui, &format!("● {status}"), scol);
                match local.current_sdk() {
                    Some(s) => {
                        let (_, col, _) = version_status(&s.version);
                        let sdk_txt = t!("build-run-sdk-pill", version = s.version.as_str());
                        if ui.add(egui::Button::new(RichText::new(sdk_txt).size(11.5).color(hue(ui, col))).fill(hue(ui, col).gamma_multiply(0.12)).stroke(Stroke::new(1.0, hue(ui, col).gamma_multiply(0.5))).corner_radius(10)).clicked() {
                            local.tab = 1;
                        }
                    }
                    None => {
                        let red = hue(ui, Role::BuildStudioRed);
                        if ui.add(egui::Button::new(RichText::new(t!("build-run-no-flutter-sdk")).size(11.5).color(red)).fill(red.gamma_multiply(0.14)).stroke(Stroke::new(1.0, red)).corner_radius(10)).clicked() {
                            local.tab = 1;
                        }
                    }
                }
                if cfg!(target_os = "macos") {
                    let xc = local.xcode.lock().unwrap().clone();
                    if xc.checked {
                        if !xc.installed {
                            pill(ui, &t!("build-run-xcode-not-installed"), hue(ui, Role::BuildStudioYellow));
                        } else if xc.missing_ios() {
                            pill(ui, &t!("build-run-ios-platform-missing", version = xc.sim_sdk.as_str()), hue(ui, Role::BuildStudioYellow));
                        } else {
                            pill(ui, &t!("build-run-ios-ready", version = xc.sim_sdk.as_str()), hue(ui, Role::Success));
                        }
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let web_building = dart_preview.building();
                    let web_label = if web_building { t!("build-run-quick-web-building") } else { t!("build-run-quick-web-run") };
                    if ui
                        .add(
                            egui::Button::new(RichText::new(web_label).size(12.0).color(hue(ui, Role::Text)))
                                .fill(hue(ui, Role::SurfaceRaised))
                                .stroke(Stroke::new(1.0, hue(ui, Role::Line)))
                                .corner_radius(7)
                                .min_size(vec2(0.0, 26.0)),
                        )
                        .on_hover_text(t!("build-run-web-preview-desc"))
                        .clicked()
                    {
                        if web_building {
                            dart_preview.cancel_build();
                        } else if !dart_preview.begin(&editor.project, &ctx, &local.custom_sdk, OpenWhenBuilt::Browser) {
                            local.tab = 1;
                            editor.toast(t!("build-studio-set-up-flutter-in-local"));
                        } else {
                            editor.toast(t!("build-studio-building-run-mode"));
                        }
                    }
                    if ui
                        .add(
                            egui::Button::new(RichText::new(t!("build-run-quick-preview")).size(12.0).color(hue(ui, Role::Text)))
                                .fill(hue(ui, Role::SurfaceRaised))
                                .stroke(Stroke::new(1.0, hue(ui, Role::Line)))
                                .corner_radius(7)
                                .min_size(vec2(0.0, 26.0)),
                        )
                        .clicked()
                    {
                        preview.start(editor, canvas.dark);
                        close_window = true;
                    }
                    if ui
                        .add(
                            egui::Button::new(RichText::new(t!("build-run-quick-test-mode")).size(12.0).color(hue(ui, Role::AccentText)))
                                .fill(hue(ui, Role::Accent))
                                .corner_radius(7)
                                .min_size(vec2(0.0, 26.0)),
                        )
                        .on_hover_text(t!("build-studio-use-test-mode-for-faster"))
                        .clicked()
                    {
                        if test_mode.new_mode {
                            test_mode.open(editor);
                        } else {
                            preview.start(editor, canvas.dark);
                        }
                        close_window = true;
                    }
                });
            });
        });

    ui.add_space(8.0);

    let log_count = local.sessions.len()
        + usize::from(!local.export_task.lock().unwrap().lines.is_empty())
        + usize::from(!local.apk_task.lock().unwrap().lines.is_empty())
        + usize::from(!local.doctor.lock().unwrap().lines.is_empty())
        + usize::from(!dart_preview.build_lines().is_empty());
    let logs_tab_label = if log_count > 0 {
        t!("build-run-tab-logs-count", count = log_count)
    } else {
        t!("build-run-tab-logs")
    };
    let tabs = [
        (0usize, t!("build-run-tab-devices-run")),
        (1usize, t!("build-run-tab-settings-setup")),
        (2usize, logs_tab_label),
    ];
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        for (i, name) in &tabs {
            let on = local.tab == *i;
            let b = egui::Button::new(RichText::new(name.as_str()).strong().size(12.5).color(if on { hue(ui, Role::AccentText) } else { hue(ui, Role::Text) }))
                .fill(if on { hue(ui, Role::Accent) } else { hue(ui, Role::SurfaceRaised) })
                .stroke(Stroke::new(1.0, if on { hue(ui, Role::Accent) } else { hue(ui, Role::Line) }))
                .corner_radius(7)
                .min_size(vec2(118.0, 29.0));
            if ui.add(b).clicked() {
                local.tab = *i;
            }
        }
        if local.current_sdk().is_none() && local.tab != 1 {
            ui.add_space(6.0);
            ui.label(RichText::new(t!("build-run-finish-the-setup-to-run")).color(hue(ui, Role::BuildStudioYellow)).size(12.0));
        }
    });

    ui.add_space(8.0);
    ui.separator();
    ui.add_space(6.0);

    match local.tab {
        1 => unified_settings_tab(local, test_mode, editor, ui, &ctx),
        2 => unified_logs_tab(local, dart_preview, ui, &ctx),
        _ => unified_run_tab(local, dart_preview, editor, ui, &ctx),
    }
    close_window
}

fn unified_run_tab(local: &mut LocalRun, dart_preview: &mut DartPreview, editor: &mut Editor, ui: &mut Ui, ctx: &egui::Context) {
    let xc = local.xcode.lock().unwrap().clone();
    let dev_running = local.devices_task.lock().unwrap().running;
    let export_running = local.export_task.lock().unwrap().running;
    let apk_running = local.apk_task.lock().unwrap().running;
    let cleaning = local.clean_task.lock().unwrap().running;
    let mut action: Option<(&str, Option<usize>)> = None;
    let mut run_on: Option<Vec<String>> = None;

    egui::ScrollArea::vertical().id_salt("lr_unified_run").auto_shrink([false, false]).show(ui, |ui| {
        if local.current_sdk().is_none() {
            card(ui, |ui| {
                ui.label(RichText::new(t!("build-run-set-up-local-run")).strong().size(14.0).color(hue(ui, Role::BuildStudioYellow)));
                ui.label(RichText::new(t!("build-run-local-run-runs-your-app")).color(hue(ui, Role::TextMuted)).size(12.5));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(egui::Button::new(RichText::new(t!("build-run-configure-sdk")).color(hue(ui, Role::AccentText))).fill(hue(ui, Role::Accent)).corner_radius(7))
                        .clicked()
                    {
                        local.tab = 1;
                    }
                    if ui.button(t!("build-run-detect-again")).clicked() {
                        local.refresh_detection();
                        if local.current_sdk().is_some() {
                            refresh_devices(local, ctx);
                        }
                    }
                });
            });
            ui.add_space(10.0);
        }

        // Two-column main dashboard: Left = Devices & Emulators, Right = Launch + Run Settings + Project Actions
        let total_w = ui.available_width();
        let gap = 10.0;
        let left_w = ((total_w - gap) * 0.52).max(280.0);
        let right_w = (total_w - gap - left_w).max(260.0);

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;

            // LEFT COLUMN: Devices & Emulators
            ui.allocate_ui_with_layout(vec2(left_w, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                card(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(t!("build-run-selected-devices")).strong().size(13.5).color(hue(ui, Role::Text)));
                        if dev_running {
                            ui.add(egui::Spinner::new().size(12.0));
                            ui.label(RichText::new(t!("build-run-devices-probing")).size(11.5).color(hue(ui, Role::TextMuted)));
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add_enabled(!dev_running && local.current_sdk().is_some(), egui::Button::new(t!("build-run-refresh-devices")).corner_radius(6))
                                .clicked()
                            {
                                action = Some(("refresh", None));
                            }
                        });
                    });
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        let filters: Vec<(usize, String)> = if cfg!(target_os = "macos") || local.devices.iter().any(|d| d.platform.starts_with("ios")) {
                            vec![
                                (0, t!("build-run-filter-all")),
                                (2, t!("build-run-filter-android")),
                                (1, t!("build-run-filter-ios")),
                                (3, t!("build-run-filter-desktop")),
                                (4, t!("build-run-filter-web")),
                            ]
                        } else {
                            vec![
                                (0, t!("build-run-filter-all")),
                                (2, t!("build-run-filter-android")),
                                (3, t!("build-run-filter-desktop")),
                                (4, t!("build-run-filter-web")),
                            ]
                        };
                        for (id, label) in filters {
                            let on = local.device_filter == id;
                            let b = egui::Button::new(RichText::new(label).size(11.5).color(if on { hue(ui, Role::AccentText) } else { hue(ui, Role::TextMuted) }))
                                .fill(if on { hue(ui, Role::Accent) } else { hue(ui, Role::SurfaceRaised) })
                                .corner_radius(6);
                            if ui.add(b).clicked() {
                                local.device_filter = id;
                            }
                        }
                        ui.checkbox(&mut local.show_unavailable, RichText::new(t!("build-studio-show-unavailable-devices")).size(11.0));
                    });
                    ui.add_space(6.0);

                    let devs: Vec<FDevice> = local.devices.iter().filter(|d| (d.supported || local.show_unavailable) && device_matches(local.device_filter, d)).cloned().collect();
                    if devs.is_empty() && !dev_running {
                        ui.label(RichText::new(t!("build-run-no-devices-found-connect-a")).color(hue(ui, Role::TextMuted)).size(12.0));
                    }
                    for d in &devs {
                        let on = local.selected.contains(&d.id);
                        let session_idx = local.sessions.iter().rposition(|s| s.device.id == d.id);
                        let st = session_idx.map(|idx| local.sessions[idx].status.lock().unwrap().clone());
                        let is_running = st.as_deref() == Some("Running");
                        let is_alive = st.as_deref().is_some_and(alive);
                        let ios_blocked = cfg!(target_os = "macos") && d.platform.starts_with("ios") && xc.missing_ios();
                        egui::Frame::new()
                            .fill(if on { hue(ui, Role::BuildStudioChipOn) } else { hue(ui, Role::SurfaceRaised) })
                            .stroke(Stroke::new(1.0, if on { hue(ui, Role::AccentHover) } else { hue(ui, Role::Line) }))
                            .corner_radius(8)
                            .inner_margin(egui::Margin::symmetric(8, 5))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    let mut c = on;
                                    if ui.add_enabled(d.supported, egui::Checkbox::new(&mut c, "")).changed() {
                                        if c {
                                            local.selected.insert(d.id.clone());
                                        } else {
                                            local.selected.remove(&d.id);
                                        }
                                    }
                                    let (icon, plat_label) = platform_icon(&d.platform);
                                    ui.label(RichText::new(icon).size(14.0));
                                    ui.vertical(|ui| {
                                        ui.label(RichText::new(&d.name).strong().size(12.5).color(if d.supported { hue(ui, Role::Text) } else { hue(ui, Role::TextMuted) }));
                                        let cap = if d.emulator {
                                            let kind = if d.platform.starts_with("ios") { t!("build-run-simulator-label") } else { t!("build-run-emulator-label") };
                                            format!("{plat_label} · {kind}")
                                        } else if !d.detail.is_empty() && d.detail != d.platform {
                                            d.detail.clone()
                                        } else {
                                            plat_label.to_string()
                                        };
                                        ui.label(RichText::new(cap).color(hue(ui, Role::TextMuted)).size(10.5));
                                    });
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if is_alive {
                                            if let Some(idx) = session_idx {
                                                if ui.small_button("■").on_hover_text(t!("build-run-stop")).clicked() {
                                                    action = Some(("stop_one", Some(idx)));
                                                }
                                                if is_running && ui.small_button("↻").on_hover_text(t!("build-run-hot-restart")).clicked() {
                                                    action = Some(("restart_one", Some(idx)));
                                                }
                                                if is_running && ui.small_button("⚡").on_hover_text(t!("build-run-hot-reload-fast")).clicked() {
                                                    action = Some(("reload_one", Some(idx)));
                                                }
                                            }
                                        } else if d.supported {
                                            if ui
                                                .add(
                                                    egui::Button::new(RichText::new(format!("▶ {}", t!("build-run-run-device"))).size(11.0).color(hue(ui, Role::AccentText)))
                                                        .fill(hue(ui, Role::Accent))
                                                        .corner_radius(6)
                                                        .min_size(vec2(52.0, 22.0)),
                                                )
                                                .on_hover_text(t!("build-run-run-app-on-this-device"))
                                                .clicked()
                                            {
                                                run_on = Some(vec![d.id.clone()]);
                                            }
                                        }
                                        if d.id.starts_with("emulator-") && ui.small_button(t!("close")).on_hover_text(t!("build-run-close-emulator")).clicked() {
                                            close_android_emulator(&local.sim_task, local.sim_needs_refresh.clone(), ctx, d.id.clone());
                                        }
                                        if let Some(st) = &st {
                                            ui.label(RichText::new(format!("● {}", status_text(st))).color(status_color(ui, st)).size(11.0));
                                        }
                                    });
                                });
                                if ios_blocked {
                                    ui.label(RichText::new(t!("build-run-ios-platform-missing-xcode", version = xc.sim_sdk.as_str())).color(hue(ui, Role::BuildStudioYellow)).size(11.0));
                                }
                            });
                        ui.add_space(4.0);
                    }

                    // Simulators & Emulators controls (inline — never leaves the window!)
                    ui.add_space(4.0);
                    let sim_busy = local.sim_task.lock().unwrap().running;
                    let (emu_running, emu_code, emu_lines) = {
                        let t = local.emulators_task.lock().unwrap();
                        (t.running, t.code, t.lines.clone())
                    };
                    ui.horizontal_wrapped(|ui| {
                        let emu_arrow = if local.android_emulators_open { "⏷" } else { "⏵" };
                        if ui
                            .add_enabled(!sim_busy, egui::Button::new(RichText::new(format!("{} {emu_arrow}", t!("build-run-android-emulator-btn"))).size(12.0)).corner_radius(6))
                            .clicked()
                        {
                            local.android_emulators_open = !local.android_emulators_open;
                            if local.android_emulators_open && emu_code.is_none() && !emu_running {
                                list_android_emulators(&local.emulators_task, ctx);
                            }
                        }
                        if cfg!(target_os = "macos") && xc.installed {
                            if ui
                                .add_enabled(!sim_busy, egui::Button::new(RichText::new(t!("build-run-start-ios-simulator")).size(12.0)).corner_radius(6))
                                .on_hover_text(t!("build-run-launch-ios-simulator"))
                                .clicked()
                            {
                                start_ios_simulator_with_refresh(&local.sim_task, Some(local.sim_needs_refresh.clone()), ctx, xc.sim_sdk.clone());
                            }
                            if ui
                                .add_enabled(!sim_busy, egui::Button::new(RichText::new(t!("build-run-shut-down")).size(12.0)).corner_radius(6))
                                .on_hover_text(t!("build-run-shut-down-simulator"))
                                .clicked()
                            {
                                shutdown_ios_simulators(&local.sim_task, local.sim_needs_refresh.clone(), ctx);
                            }
                        }
                    });
                    if local.android_emulators_open {
                        ui.add_space(6.0);
                        egui::Frame::new()
                            .fill(hue(ui, Role::BgWindow))
                            .stroke(Stroke::new(1.0, hue(ui, Role::Line)))
                            .corner_radius(8)
                            .inner_margin(egui::Margin::same(8))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                if emu_running {
                                    ui.horizontal(|ui| {
                                        ui.add(egui::Spinner::new().size(12.0));
                                        ui.label(RichText::new(t!("build-studio-listing-emulators")).size(12.0).color(hue(ui, Role::TextMuted)));
                                    });
                                } else if emu_code == Some(1) {
                                    ui.label(RichText::new(emu_lines.join(" ")).size(12.0).color(hue(ui, Role::BuildStudioYellow)));
                                } else if emu_lines.is_empty() {
                                    ui.label(RichText::new(t!("build-run-no-android-emulators-create-one")).size(12.0).color(hue(ui, Role::TextMuted)));
                                } else {
                                    ui.horizontal_wrapped(|ui| {
                                        for avd in &emu_lines {
                                            if ui
                                                .add(egui::Button::new(RichText::new(format!("▶ {}", format_android_emulator_name(avd))).size(12.0)).corner_radius(6))
                                                .clicked()
                                            {
                                                start_android_emulator_with_refresh(&local.sim_task, Some(local.sim_needs_refresh.clone()), ctx, avd.clone());
                                                local.android_emulators_open = false;
                                            }
                                        }
                                    });
                                }
                                if !emu_running {
                                    ui.add_space(4.0);
                                    if ui.small_button(t!("build-run-refresh-list")).clicked() {
                                        list_android_emulators(&local.emulators_task, ctx);
                                    }
                                }
                            });
                    }
                    {
                        let (running, lines, code) = {
                            let t = local.sim_task.lock().unwrap();
                            (t.running, t.lines.clone(), t.code)
                        };
                        let shown: Vec<String> = lines.iter().filter(|l| !l.starts_with('[')).cloned().collect();
                        if running || !shown.is_empty() {
                            ui.add_space(4.0);
                            ui.horizontal_wrapped(|ui| {
                                if running {
                                    ui.add(egui::Spinner::new().size(12.0));
                                }
                                let col = if code == Some(1) { hue(ui, Role::BuildStudioYellow) } else if code == Some(0) { hue(ui, Role::Success) } else { hue(ui, Role::TextMuted) };
                                ui.label(RichText::new(shown.join("  ·  ")).color(col).size(11.5));
                            });
                        }
                    }
                });
            });

            // RIGHT COLUMN: Launch Controls + Run Parameters + Project & Build Actions
            ui.allocate_ui_with_layout(vec2(right_w, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                // Primary Launch & Control Bar
                let selected: Vec<String> = local.devices.iter().filter(|d| d.supported && local.selected.contains(&d.id)).map(|d| d.id.clone()).collect();
                let busy = export_running || local.run_after_export || cleaning || local.pending_run.is_some();
                let any_alive = local.sessions.iter().any(|s| alive(&s.status.lock().unwrap()));
                let any_running = local.sessions.iter().any(|s| s.status.lock().unwrap().as_str() == "Running");
                let w = ui.available_width();

                if busy {
                    card(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            let last = local
                                .export_task
                                .lock()
                                .unwrap()
                                .lines
                                .iter()
                                .rev()
                                .find(|l| !l.trim().is_empty() && !l.starts_with("$ "))
                                .cloned()
                                .unwrap_or_default();
                            let what = if cleaning {
                                t!("build-run-status-cleaning")
                            } else if last.is_empty() {
                                t!("build-run-status-exporting")
                            } else {
                                last.chars().take(52).collect()
                            };
                            ui.label(RichText::new(what).color(hue(ui, Role::Text)).size(12.0));
                        });
                    });
                } else if !any_alive {
                    if !selected.is_empty() {
                        let label = if selected.len() > 1 {
                            t!("build-run-run-app-on-devices", count = selected.len())
                        } else {
                            t!("build-run-run-app-button")
                        };
                        if ui
                            .add(
                                egui::Button::new(RichText::new(label).strong().size(13.5).color(hue(ui, Role::AccentText)))
                                    .fill(hue(ui, Role::Accent))
                                    .min_size(vec2(w, 38.0))
                                    .corner_radius(8),
                            )
                            .clicked()
                        {
                            run_on = Some(selected.clone());
                        }
                        ui.add_space(2.0);
                        ui.label(RichText::new(t!("build-run-click-run-app", mode = fullapp_i18n::tr(&crate::LOCALE, MODE_KEYS[local.mode]))).color(hue(ui, Role::TextMuted)).size(11.0));
                    } else {
                        card(ui, |ui| {
                            ui.label(RichText::new(t!("build-run-select-or-web-hint")).size(11.5).color(hue(ui, Role::TextMuted)));
                            ui.add_space(6.0);
                            if ui
                                .add(
                                    egui::Button::new(RichText::new(t!("build-run-open-browser-fallback")).strong().color(hue(ui, Role::AccentText)))
                                        .fill(hue(ui, Role::Accent))
                                        .corner_radius(7)
                                        .min_size(vec2(ui.available_width(), 32.0)),
                                )
                                .clicked()
                            {
                                if !dart_preview.begin(&editor.project, ctx, &local.custom_sdk, OpenWhenBuilt::Browser) {
                                    local.tab = 1;
                                    editor.toast(t!("build-studio-set-up-flutter-in-local"));
                                }
                            }
                        });
                    }
                } else {
                    ui.horizontal(|ui| {
                        let bw = (w - 12.0) / 3.0;
                        if ui
                            .add_enabled(
                                any_running,
                                egui::Button::new(RichText::new(t!("build-run-hot-reload-fast-2")).strong().color(hue(ui, Role::AccentText)).size(11.5))
                                    .fill(hue(ui, Role::Accent))
                                    .min_size(vec2(bw, 34.0))
                                    .corner_radius(8),
                            )
                            .clicked()
                        {
                            action = Some(("reload", None));
                        }
                        if ui
                            .add_enabled(any_running, egui::Button::new(RichText::new(t!("build-run-hot-restart-2")).size(11.5)).min_size(vec2(bw, 34.0)).corner_radius(8))
                            .clicked()
                        {
                            action = Some(("restart", None));
                        }
                        if ui
                            .add(
                                egui::Button::new(RichText::new(t!("build-run-stop-2")).color(hue(ui, Role::AccentText)).size(11.5))
                                    .fill(hue(ui, Role::BuildStudioRed))
                                    .min_size(vec2(bw, 34.0))
                                    .corner_radius(8),
                            )
                            .clicked()
                        {
                            action = Some(("stop", None));
                        }
                    });
                    let unrun: Vec<String> = selected
                        .iter()
                        .filter(|id| !local.sessions.iter().any(|s| &s.device.id == *id && alive(&s.status.lock().unwrap())))
                        .cloned()
                        .collect();
                    if !unrun.is_empty() {
                        ui.add_space(4.0);
                        if ui.button(t!("build-run-also-run-on", count = unrun.len())).clicked() {
                            run_on = Some(unrun);
                        }
                    }
                }

                if any_running && !local.auto_reload && project_hash(&editor.project) != local.exported_hash {
                    ui.add_space(6.0);
                    egui::Frame::new()
                        .fill(hue(ui, Role::BuildRunNotice))
                        .stroke(Stroke::new(1.0, hue(ui, Role::AccentHover)))
                        .corner_radius(8)
                        .inner_margin(egui::Margin::same(8))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(RichText::new(t!("build-run-hot-reload-or-restart-to")).size(12.0).color(hue(ui, Role::Text)));
                        });
                }

                ui.add_space(8.0);

                // Run Parameters
                card(ui, |ui| {
                    ui.label(RichText::new(t!("build-run-run-settings")).strong().size(13.0).color(hue(ui, Role::Text)));
                    ui.add_space(6.0);
                    egui::Grid::new("lr_unified_opts").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                        ui.label(RichText::new(t!("build-run-run-mode")).color(hue(ui, Role::TextMuted)).size(12.0));
                        ui.horizontal(|ui| {
                            for (i, m) in MODE_KEYS.iter().enumerate() {
                                ui.selectable_value(&mut local.mode, i, RichText::new(fullapp_i18n::tr(&crate::LOCALE, m)).size(11.5));
                            }
                        });
                        ui.end_row();

                        ui.label(RichText::new(t!("build-run-brightness")).color(hue(ui, Role::TextMuted)).size(12.0));
                        ui.horizontal(|ui| {
                            for (i, b) in BRIGHTNESS_KEYS.iter().enumerate() {
                                ui.selectable_value(&mut local.brightness, i, RichText::new(fullapp_i18n::tr(&crate::LOCALE, b)).size(11.5));
                            }
                        });
                        ui.end_row();

                        ui.label(RichText::new(t!("build-run-auto-hot-reload")).color(hue(ui, Role::TextMuted)).size(12.0))
                            .on_hover_text(t!("build-run-when-enabled-local-run-will"));
                        crate::editor::property::toggle(ui, &mut local.auto_reload);
                        ui.end_row();

                        ui.label(RichText::new(t!("build-run-auto-hot-restart")).color(hue(ui, Role::TextMuted)).size(12.0))
                            .on_hover_text(t!("build-run-full-restart-including-pub-get"));
                        crate::editor::property::toggle(ui, &mut local.auto_restart);
                        ui.end_row();

                        ui.label(RichText::new(t!("build-run-format-exported-code")).color(hue(ui, Role::TextMuted)).size(12.0))
                            .on_hover_text(t!("build-run-whether-the-code-exported-by"));
                        crate::editor::property::toggle(ui, &mut local.format_code);
                        ui.end_row();

                        ui.label(RichText::new(t!("build-run-extra-args")).color(hue(ui, Role::TextMuted)).size(12.0))
                            .on_hover_text(t!("build-run-extra-args-tip"));
                        ui.add(egui::TextEdit::singleline(&mut local.extra_args).hint_text(t!("build-run-extra-args-hint")).desired_width(f32::INFINITY));
                        ui.end_row();
                    });
                });

                ui.add_space(8.0);

                // Project & Build Quick Actions (ALL active and visible without scrolling!)
                card(ui, |ui| {
                    ui.label(RichText::new(t!("build-run-project-actions")).strong().size(13.0).color(hue(ui, Role::Text)));
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        if ui.button(t!("build-run-open-folder-short")).on_hover_text(t!("build-run-open-folder-tip")).clicked() {
                            match ensure_exported_for_open(local, editor) {
                                Ok(dir) => {
                                    if let Err(e) = fullapp_platform::open_with::open_folder(&dir) {
                                        editor.toast(e);
                                    }
                                }
                                Err(e) => editor.toast(e),
                            }
                        }
                        let chosen_ide = if !local.ide.is_empty() && local.ide != "Xcode" {
                            Some(local.ide.clone())
                        } else {
                            local.ides.iter().find(|i| i.0 != "Xcode").map(|i| i.0.clone())
                        };
                        if let Some(ide_name) = chosen_ide {
                            let app_arg = local
                                .ides
                                .iter()
                                .find(|i| i.0 == ide_name)
                                .map(|i| i.1.display().to_string())
                                .unwrap_or_else(|| ide_name.clone());
                            if ui
                                .button(t!("build-run-open-in-ide", ide = ide_name.as_str()))
                                .on_hover_text(t!("build-run-open-ide-tip", ide = ide_name.as_str()))
                                .clicked()
                            {
                                match ensure_exported_for_open(local, editor) {
                                    Ok(dir) => {
                                        if let Err(e) = fullapp_platform::open_with::open_in_ide(&app_arg, &dir) {
                                            editor.toast(e);
                                        }
                                    }
                                    Err(e) => editor.toast(e),
                                }
                            }
                        }
                        if cfg!(target_os = "macos") && xc.installed {
                            if ui
                                .add(egui::Button::new(RichText::new(t!("build-run-open-in-xcode-short")).color(hue(ui, Role::AccentText))).fill(hue(ui, Role::BuildRunXcode)))
                                .on_hover_text(t!("build-run-open-ios-runner-xcworkspace-to"))
                                .clicked()
                            {
                                match ensure_exported_for_open(local, editor) {
                                    Ok(dir) => {
                                        open_in_xcode(&dir, false);
                                        local.xcode_opened = Some(ui.input(|i| i.time));
                                    }
                                    Err(e) => editor.toast(e),
                                }
                            }
                        }
                        if ui
                            .add_enabled(!export_running, egui::Button::new(t!("build-run-export-code-short")))
                            .on_hover_text(t!("build-run-export-code-tip"))
                            .clicked()
                        {
                            if local.current_sdk().is_none() {
                                local.tab = 1;
                                editor.toast(t!("build-run-no-sdk-toast"));
                            } else {
                                start_export(local, editor, ctx);
                                local.log_source = LogSource::Export;
                            }
                        }
                        let apk_label = if apk_running { t!("build-run-building-apk") } else { t!("build-run-build-apk") };
                        if ui
                            .add_enabled(!apk_running, egui::Button::new(apk_label))
                            .on_hover_text(t!("build-run-build-apk-tip"))
                            .clicked()
                        {
                            start_build_apk(local, editor, ctx);
                            local.log_source = LogSource::Apk;
                        }
                        if ui
                            .add_enabled(!cleaning, egui::Button::new(t!("build-run-clean-build")))
                            .on_hover_text(t!("build-run-clean-build-tip"))
                            .clicked()
                        {
                            if local.current_sdk().is_none() {
                                local.tab = 1;
                                editor.toast(t!("build-run-no-sdk-toast"));
                            } else {
                                local.stop_all();
                                start_clean(local, ctx);
                                local.log_source = LogSource::Clean;
                            }
                        }
                    });
                    let (apk_running_now, apk_code) = {
                        let t = local.apk_task.lock().unwrap();
                        (t.running, t.code)
                    };
                    if apk_running_now {
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.add(egui::Spinner::new().size(12.0));
                            ui.label(RichText::new(t!("build-run-building-apk")).size(12.0).color(hue(ui, Role::BuildStudioYellow)));
                        });
                    } else if apk_code == Some(0) {
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(t!("build-run-apk-ready")).size(12.0).color(hue(ui, Role::Success)));
                            if ui.small_button(t!("build-run-open-apk-folder")).clicked() {
                                let out = local.project_dir().join("build/app/outputs/flutter-apk");
                                let target = if out.exists() { out } else { local.project_dir() };
                                if let Err(e) = fullapp_platform::open_with::open_folder(&target) {
                                    editor.toast(e);
                                }
                            }
                        });
                    } else if matches!(apk_code, Some(c) if c != 0) {
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(t!("build-run-apk-failed")).size(12.0).color(hue(ui, Role::BuildStudioRed)));
                            if ui.small_button(t!("build-run-web-preview-view-logs")).clicked() {
                                local.log_source = LogSource::Apk;
                                local.tab = 2;
                            }
                        });
                    }
                });
            });
        });

        // 5. Web Run Mode Status Card (when active, building, errored, or has versions)
        let web_building = dart_preview.building();
        let web_url = dart_preview.url.clone();
        let web_err = dart_preview.error_text();
        let web_versions = dart_preview.versions().to_vec();
        if web_building || web_url.is_some() || web_err.is_some() || !web_versions.is_empty() {
            ui.add_space(10.0);
            card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t!("build-run-web-preview-title")).strong().size(13.0).color(hue(ui, Role::Text)));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if web_building {
                            if ui.small_button(t!("build-run-web-preview-cancel")).clicked() {
                                dart_preview.cancel_build();
                            }
                        } else if web_url.is_some() {
                            if ui.small_button(t!("build-run-quick-stop-web")).clicked() {
                                dart_preview.stop();
                            }
                            if ui.small_button(t!("build-run-quick-open-browser")).clicked() {
                                dart_preview.open_browser();
                            }
                        }
                        if ui.small_button(t!("build-run-web-preview-view-logs")).clicked() {
                            local.log_source = LogSource::WebPreview;
                            local.tab = 2;
                        }
                    });
                });
                if web_building {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.add(egui::Spinner::new().size(12.0));
                        let last = dart_preview.build_lines().last().cloned().unwrap_or_else(|| t!("build-run-quick-web-building"));
                        ui.label(RichText::new(last).size(12.0).color(hue(ui, Role::TextMuted)));
                    });
                }
                if let Some(url) = &web_url {
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(t!("build-run-web-preview-ready", url = url.as_str())).size(12.0).color(hue(ui, Role::Success)));
                        if ui.small_button(t!("copy")).clicked() {
                            ui.ctx().copy_text(url.clone());
                        }
                    });
                }
                if let Some(err) = &web_err {
                    ui.add_space(4.0);
                    ui.label(RichText::new(err).size(12.0).color(hue(ui, Role::BuildStudioRed)));
                }
                if !web_versions.is_empty() {
                    ui.add_space(6.0);
                    ui.label(RichText::new(t!("build-run-web-preview-versions")).size(11.5).color(hue(ui, Role::TextMuted)));
                    for v in web_versions.iter().take(3) {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&v.at).size(11.5).strong().color(hue(ui, Role::Text)));
                            let link = v.share_url.as_deref().unwrap_or(&v.url);
                            ui.label(RichText::new(link).size(11.5).color(hue(ui, Role::AccentHover)));
                            if ui.small_button(t!("copy")).clicked() {
                                ui.ctx().copy_text(link.to_string());
                            }
                        });
                    }
                }
            });
        }

        if local.confirm_ios {
            ui.add_space(8.0);
            let issue = diagnose(&["is not installed. Please download and install the platform".to_string()], &xc).remove(0);
            issue_card(local, ui, ctx, &issue, false);
            ui.horizontal(|ui| {
                if ui.button(t!("build-run-run-anyway")).clicked() {
                    action = Some(("run_anyway", None));
                }
                if ui.button(t!("cancel")).clicked() {
                    local.confirm_ios = false;
                }
            });
        }
        export_problems(local, ui, ctx, &xc);

        // 6. Active & Recent Runs + Compact Inline Logs
        if !local.sessions.is_empty() {
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(t!("build-run-active-runs-title")).strong().size(13.5).color(hue(ui, Role::Text)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button(t!("build-run-expand-logs")).clicked() {
                        local.tab = 2;
                    }
                });
            });
            ui.add_space(4.0);
            let n = local.sessions.len();
            let view = local.log_view.unwrap_or(n.saturating_sub(1)).min(n.saturating_sub(1));
            for i in 0..n {
                let (st, lines, dev, secs) = {
                    let s = &local.sessions[i];
                    (s.status.lock().unwrap().clone(), s.log.lock().unwrap().clone(), s.device.clone(), s.started.elapsed().as_secs())
                };
                let on = i == view;
                let ph = phase(&lines, &st);
                let is_alive = alive(&st);
                let macos = dev.platform.contains("darwin");
                let r = egui::Frame::new()
                    .fill(if on { hue(ui, Role::SurfaceRaised) } else { hue(ui, Role::SurfacePanel) })
                    .stroke(Stroke::new(1.0, if on { hue(ui, Role::AccentHover) } else { hue(ui, Role::Line) }))
                    .corner_radius(10)
                    .inner_margin(egui::Margin::same(10))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(platform_icon(&dev.platform).0).size(15.0));
                            ui.label(RichText::new(&dev.name).strong());
                            pill(ui, &status_text(&st), status_color(ui, &st));
                            if matches!(st.as_str(), "Building" | "Reloading" | "Restarting") {
                                ui.label(RichText::new(format!("{}:{:02}", secs / 60, secs % 60)).color(hue(ui, Role::TextMuted)).size(11.5));
                                ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
                            }
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if !is_alive {
                                    if ui.small_button("✕").on_hover_text(t!("close")).clicked() {
                                        action = Some(("close", Some(i)));
                                    }
                                    if ui.small_button(t!("build-run-run-again")).clicked() {
                                        action = Some(("again", Some(i)));
                                    }
                                } else {
                                    if ui.small_button("■").on_hover_text(t!("build-run-stop")).clicked() {
                                        action = Some(("stop_one", Some(i)));
                                    }
                                    if ui.add_enabled(st == "Running", egui::Button::new("↻").small()).on_hover_text(t!("build-run-hot-restart")).clicked() {
                                        action = Some(("restart_one", Some(i)));
                                    }
                                    if ui.add_enabled(st == "Running", egui::Button::new("⚡").small()).on_hover_text(t!("build-run-hot-reload-fast")).clicked() {
                                        action = Some(("reload_one", Some(i)));
                                    }
                                }
                                if let Some(u) = devtools_url(&lines) {
                                    if ui.small_button(t!("build-run-open-devtools")).on_hover_text(&u).clicked() {
                                        ui.ctx().open_url(egui::OpenUrl::new_tab(u));
                                    }
                                }
                                if cfg!(target_os = "macos") && (dev.platform.starts_with("ios") || macos) && ui.small_button("🔨").on_hover_text(t!("build-run-open-in-xcode")).clicked() {
                                    open_in_xcode(&local.project_dir(), macos);
                                }
                            });
                        });
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            let phase_labels = [
                                t!("build-run-phase-export"),
                                t!("build-run-phase-packages-short"),
                                t!("build-run-phase-build-short"),
                                t!("build-run-phase-install-short"),
                                t!("build-run-phase-running-short"),
                            ];
                            for (k, name) in phase_labels.iter().enumerate() {
                                let failed = st == "Failed" && k == ph;
                                let done = k < ph || (k == 4 && st == "Running");
                                let col = if failed {
                                    hue(ui, Role::BuildStudioRed)
                                } else if done {
                                    hue(ui, Role::Success)
                                } else if k == ph && is_alive {
                                    hue(ui, Role::BuildStudioYellow)
                                } else {
                                    hue(ui, Role::TextMuted)
                                };
                                let mark = if failed { "✗" } else if done { "●" } else if k == ph && is_alive { "◐" } else { "○" };
                                ui.label(RichText::new(format!("{mark} {name}")).color(col).size(11.0));
                            }
                        });
                        if matches!(st.as_str(), "Building" | "Reloading" | "Restarting") {
                            let text = if st == "Building" { fullapp_i18n::tr(&crate::LOCALE, PHASE_KEYS[ph]) } else { status_text(&st) };
                            ui.horizontal(|ui| {
                                ui.add(egui::Spinner::new().size(12.0));
                                ui.label(RichText::new(text).color(hue(ui, Role::TextMuted)).size(12.0));
                            });
                            if ph == 2 && dev.platform.starts_with("ios") && secs > 60 {
                                ui.label(RichText::new(t!("build-run-the-first-ios-build-takes")).color(hue(ui, Role::TextMuted)).size(11.5));
                            }
                        }
                        if on {
                            for issue in diagnose(&lines, &xc) {
                                issue_card(local, ui, ctx, &issue, macos);
                            }
                        }
                    });
                if r.response.interact(egui::Sense::click()).clicked() {
                    local.log_view = Some(i);
                    local.log_source = LogSource::Session(i);
                }
                ui.add_space(4.0);
            }

            // Compact inline log preview for active session
            let lines = local.sessions[view].log.lock().unwrap().clone();
            let tail = &lines[lines.len().saturating_sub(24)..];
            task_log(ui, "inline_session_log", tail, 130.0);
        }
    });

    if let Some(t) = run_on {
        request_run(local, editor, ctx, t);
    }
    apply_panel_action(local, editor, ctx, action);
}

fn unified_settings_tab(local: &mut LocalRun, test_mode: &mut TestMode, editor: &mut Editor, ui: &mut Ui, ctx: &egui::Context) {
    egui::ScrollArea::vertical().id_salt("lr_unified_settings").auto_shrink([false, false]).show(ui, |ui| {
        let total_w = ui.available_width();
        let gap = 10.0;
        let left_w = ((total_w - gap) * 0.52).max(280.0);
        let right_w = (total_w - gap - left_w).max(260.0);

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;

            // LEFT COLUMN: Flutter SDK & Prerequisites + Flutter Doctor
            ui.allocate_ui_with_layout(vec2(left_w, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                card(ui, |ui| {
                    ui.label(RichText::new(t!("build-run-section-sdk")).strong().size(13.5).color(hue(ui, Role::Text)));
                    ui.label(RichText::new(t!("build-run-local-run-needs-the-flutter")).size(11.5).color(hue(ui, Role::TextMuted)));
                    ui.add_space(6.0);

                    if local.sdks.is_empty() {
                        egui::Frame::new()
                            .fill(hue(ui, Role::BgWindow))
                            .stroke(Stroke::new(1.0, hue(ui, Role::BuildStudioYellow)))
                            .corner_radius(8)
                            .inner_margin(egui::Margin::same(8))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(RichText::new(t!("build-run-no-flutter-sdk-found")).strong().color(hue(ui, Role::BuildStudioYellow)));
                                ui.label(RichText::new(t!("build-run-flutter-sdk-is-required-to")).size(11.5));
                                if ui.link(t!("build-run-install-flutter-link")).clicked() {
                                    let install_url = if cfg!(target_os = "macos") {
                                        "https://docs.flutter.dev/get-started/install/macos"
                                    } else if cfg!(target_os = "windows") {
                                        "https://docs.flutter.dev/get-started/install/windows"
                                    } else {
                                        "https://docs.flutter.dev/get-started/install/linux"
                                    };
                                    ui.ctx().open_url(egui::OpenUrl::new_tab(install_url));
                                }
                            });
                        ui.add_space(6.0);
                    }

                    let mut pick = None;
                    for (i, s) in local.sdks.iter().enumerate() {
                        let (label, col, _) = version_status(&s.version);
                        let col = hue(ui, col);
                        let on = local.sdk == i;
                        egui::Frame::new()
                            .fill(hue(ui, Role::SurfaceRaised))
                            .stroke(Stroke::new(if on { 1.5 } else { 1.0 }, if on { hue(ui, Role::AccentHover) } else { hue(ui, Role::Line) }))
                            .corner_radius(8)
                            .inner_margin(egui::Margin::same(7))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal_wrapped(|ui| {
                                    if ui.radio(on, "").clicked() {
                                        pick = Some(i);
                                    }
                                    ui.label(RichText::new(t!("build-run-sdk-pill", version = s.version.as_str())).strong().size(12.5));
                                    pill(ui, &label, col);
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if ui.small_button(t!("build-run-copy-path")).on_hover_text(t!("build-run-flutter-sdk-path-copied")).clicked() {
                                            ui.ctx().copy_text(s.path.display().to_string());
                                        }
                                    });
                                });
                                ui.label(RichText::new(format!("{}  ·  {}", sdk_source_label(&s.source), s.path.display())).color(hue(ui, Role::TextMuted)).size(11.0));
                            });
                        ui.add_space(4.0);
                    }
                    if let Some(i) = pick {
                        local.sdk = i;
                        refresh_devices(local, ctx);
                    }

                    ui.add_space(4.0);
                    ui.label(RichText::new(t!("build-run-custom-flutter-sdk-folder")).size(11.5).color(hue(ui, Role::TextMuted)));
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut local.custom_sdk).hint_text(t!("build-run-path-to-flutter")).desired_width((ui.available_width() - 190.0).max(120.0)));
                        if ui.button(t!("build-run-browse")).clicked() {
                            if let Some(d) = crate::studio::file_dialog::FileDialog::new().set_title(t!("build-run-choose-sdk-folder")).pick_folder() {
                                local.custom_sdk = d.display().to_string();
                                local.refresh_detection();
                            }
                        }
                        if ui.button(t!("build-run-detect-again")).clicked() {
                            local.refresh_detection();
                        }
                    });

                    ui.add_space(8.0);
                    ui.label(RichText::new(t!("build-run-download-a-flutter-sdk")).strong().size(12.5));
                    let (dl_running, dl_lines, dl_code) = {
                        let t = local.download_task.lock().unwrap();
                        (t.running, t.lines.clone(), t.code)
                    };
                    let git_ok = local.prereqs.first().map(|p| p.1).unwrap_or(true);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(t!("build-run-version")).size(12.0));
                        ui.add(egui::TextEdit::singleline(&mut local.download_version).desired_width(82.0));
                        let can = git_ok && !dl_running && !local.download_version.trim().is_empty();
                        if ui.add_enabled(can, egui::Button::new(t!("build-run-download-flutter-sdk"))).clicked() {
                            start_download(local, ctx);
                            local.log_source = LogSource::Download;
                        }
                        if dl_running {
                            ui.spinner();
                        }
                    });
                    if !git_ok {
                        ui.label(RichText::new(t!("build-run-please-check-the-above-prerequisites")).color(hue(ui, Role::BuildStudioYellow)).size(11.0));
                    }
                    if !dl_lines.is_empty() {
                        ui.add_space(4.0);
                        task_log(ui, "download_log", &dl_lines, 100.0);
                    }
                    if dl_code == Some(0) && !local.sdks.iter().any(|s| s.source == "Downloaded by FullApp") {
                        local.refresh_detection();
                    }

                    ui.add_space(8.0);
                    ui.label(RichText::new(t!("build-run-prerequisites")).strong().size(12.5));
                    for (name, ok, help) in &local.prereqs {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(if *ok { "✔" } else { "✗" }).color(if *ok { hue(ui, Role::Success) } else { hue(ui, Role::BuildStudioYellow) }).strong());
                            ui.label(RichText::new(name).strong().size(11.5));
                            ui.label(RichText::new(help).color(hue(ui, Role::TextMuted)).size(11.0));
                        });
                    }

                    if cfg!(target_os = "macos") {
                        ui.add_space(8.0);
                        ui.label(RichText::new(t!("build-run-xcode-and-ios")).strong().size(12.5));
                        let xc = local.xcode.lock().unwrap().clone();
                        if !xc.checked {
                            ui.horizontal(|ui| {
                                ui.spinner();
                                ui.label(RichText::new(t!("build-run-checking-xcode")).color(hue(ui, Role::TextMuted)));
                            });
                        } else if !xc.installed {
                            ui.label(RichText::new(t!("build-run-xcode-isn-t-installed-ios")).color(hue(ui, Role::BuildStudioYellow)));
                        } else {
                            ui.label(
                                RichText::new(t!(
                                    "build-run-xcode-summary",
                                    xcode = xc.version.as_str(),
                                    sdk = xc.sim_sdk.as_str(),
                                    runtimes = if xc.runtimes.is_empty() { t!("build-run-none") } else { xc.runtimes.join(", ") }
                                ))
                                .color(hue(ui, Role::TextMuted))
                                .size(11.5),
                            );
                            if xc.missing_ios() {
                                let issue = diagnose(&["is not installed. Please download and install the platform".to_string()], &xc).remove(0);
                                issue_card(local, ui, ctx, &issue, false);
                            } else {
                                ui.label(RichText::new(t!("build-run-ios-platform-installed", version = xc.sim_sdk.as_str())).color(hue(ui, Role::Success)));
                            }
                        }
                    }
                });

                ui.add_space(8.0);

                // Flutter Doctor
                card(ui, |ui| {
                    let (running, lines, code) = {
                        let t = local.doctor.lock().unwrap();
                        (t.running, t.lines.clone(), t.code)
                    };
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(t!("build-run-section-doctor")).strong().size(13.5).color(hue(ui, Role::Text)));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if !lines.is_empty() && ui.small_button(t!("build-run-copy-doctor-output")).clicked() {
                                ui.ctx().copy_text(lines.join("\n"));
                            }
                            let label = if code.is_some() { t!("build-run-doctor-again") } else { t!("build-run-doctor-run") };
                            if ui
                                .add_enabled(!running && local.flutter().is_some(), egui::Button::new(RichText::new(label).color(hue(ui, Role::AccentText))).fill(hue(ui, Role::Accent)))
                                .clicked()
                            {
                                if let (Some(f), Some(s)) = (local.flutter(), local.current_sdk()) {
                                    spawn_task(&local.doctor, ctx, f, vec!["doctor".into(), "-v".into()], None, path_env(&s.path));
                                    local.log_source = LogSource::Doctor;
                                }
                            }
                            if running {
                                ui.spinner();
                            }
                        });
                    });
                    ui.label(RichText::new(t!("build-run-flutter-doctor-checks-your-flutter")).size(11.5).color(hue(ui, Role::TextMuted)));
                    let summary: Vec<&String> = lines.iter().filter(|l| l.starts_with('[')).collect();
                    if !summary.is_empty() {
                        ui.add_space(4.0);
                        for l in summary {
                            let col = if l.starts_with("[✓]") {
                                hue(ui, Role::Success)
                            } else if l.starts_with("[!]") {
                                hue(ui, Role::BuildStudioYellow)
                            } else if l.starts_with("[✗]") {
                                hue(ui, Role::BuildStudioRed)
                            } else {
                                hue(ui, Role::Text)
                            };
                            ui.label(RichText::new(l).size(11.5).color(col));
                        }
                    }
                    if !lines.is_empty() {
                        ui.add_space(4.0);
                        task_log(ui, "doctor_log", &lines, 140.0);
                    }
                });
            });

            // RIGHT COLUMN: Export Folder + IDE Configuration + Test Mode & Local Backend
            ui.allocate_ui_with_layout(vec2(right_w, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                // Export & Build Folder
                card(ui, |ui| {
                    ui.label(RichText::new(t!("build-run-section-export")).strong().size(13.5).color(hue(ui, Role::Text)));
                    ui.label(RichText::new(t!("build-run-choose-how-local-run-exports")).size(11.5).color(hue(ui, Role::TextMuted)));
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut local.export_dir).desired_width((ui.available_width() - 96.0).max(140.0)));
                        if ui.button(t!("build-run-browse")).clicked() {
                            if let Some(d) = crate::studio::file_dialog::FileDialog::new().set_title(t!("build-run-choose-export-folder")).pick_folder() {
                                local.export_dir = d.display().to_string();
                            }
                        }
                    });
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        crate::editor::property::toggle(ui, &mut local.format_code);
                        ui.label(RichText::new(t!("build-run-format-exported-code")).size(12.0));
                    });
                    ui.add_space(6.0);
                    let (ex_running, ex_lines) = {
                        let t = local.export_task.lock().unwrap();
                        (t.running, t.lines.clone())
                    };
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .add_enabled(!ex_running && local.current_sdk().is_some(), egui::Button::new(RichText::new(t!("build-run-export-code")).color(hue(ui, Role::AccentText))).fill(hue(ui, Role::Accent)))
                            .clicked()
                        {
                            start_export(local, editor, ctx);
                        }
                        if ex_running {
                            ui.spinner();
                        }
                        if ui.button(t!("build-run-access-exported-project-button")).clicked() {
                            match ensure_exported_for_open(local, editor) {
                                Ok(dir) => {
                                    if let Err(e) = fullapp_platform::open_with::open_folder(&dir) {
                                        editor.toast(e);
                                    }
                                }
                                Err(e) => editor.toast(e),
                            }
                        }
                        let cleaning = local.clean_task.lock().unwrap().running;
                        if ui.add_enabled(!cleaning && local.current_sdk().is_some(), egui::Button::new(t!("build-run-clean-build"))).clicked() {
                            local.stop_all();
                            start_clean(local, ctx);
                        }
                    });
                    if !ex_lines.is_empty() {
                        ui.add_space(4.0);
                        task_log(ui, "export_log", &ex_lines, 110.0);
                    }
                });

                ui.add_space(8.0);

                // IDE Configuration
                card(ui, |ui| {
                    ui.label(RichText::new(t!("build-run-section-ide")).strong().size(13.5).color(hue(ui, Role::Text)));
                    ui.label(RichText::new(t!("build-run-set-an-ide-to-open")).size(11.5).color(hue(ui, Role::TextMuted)));
                    ui.add_space(4.0);
                    let hint = t!("build-run-search-ides");
                    crate::editor::left::search_box(ui, &mut local.ide_query, &hint);
                    ui.add_space(4.0);
                    let q = local.ide_query.to_lowercase();
                    if local.ides.is_empty() {
                        let msg = if fullapp_platform::open_with::Os::current() == fullapp_platform::open_with::Os::MacOs {
                            t!("build-run-no-known-ide-found-in-2")
                        } else {
                            t!("build-run-no-known-ide-found-in")
                        };
                        ui.label(RichText::new(msg).color(hue(ui, Role::TextMuted)).size(11.5));
                    }
                    let mut open_with: Option<PathBuf> = None;
                    for (name, path) in local.ides.clone() {
                        if !q.is_empty() && !name.to_lowercase().contains(&q) {
                            continue;
                        }
                        ui.horizontal(|ui| {
                            if ui.radio(local.ide == name, RichText::new(&name).strong().size(12.0)).clicked() {
                                local.ide = name.clone();
                            }
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button(t!("build-run-open-in-ide", ide = name.as_str())).clicked() {
                                    local.ide = name.clone();
                                    open_with = Some(path.clone());
                                }
                            });
                        });
                    }
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut local.custom_ide).hint_text(t!("build-run-e-g-nova")).desired_width((ui.available_width() - 72.0).max(120.0)));
                        if !local.custom_ide.trim().is_empty() && ui.button(t!("build-run-open-custom-ide")).clicked() {
                            local.ide = local.custom_ide.trim().to_string();
                            match ensure_exported_for_open(local, editor) {
                                Ok(dir) => {
                                    if let Err(e) = fullapp_platform::open_with::open_in_ide(local.custom_ide.trim(), &dir) {
                                        editor.toast(e);
                                    }
                                }
                                Err(e) => editor.toast(e),
                            }
                        }
                    });
                    if let Some(app_path) = open_with {
                        match ensure_exported_for_open(local, editor) {
                            Ok(dir) => {
                                if app_path.ends_with("Xcode.app") {
                                    let ws = dir.join("ios/Runner.xcworkspace");
                                    if let Err(e) = fullapp_platform::open_with::open_folder(&if ws.exists() { ws } else { dir.join("ios") }) {
                                        editor.toast(e);
                                    }
                                } else if let Err(e) = fullapp_platform::open_with::open_in_ide(&app_path.display().to_string(), &dir) {
                                    editor.toast(e);
                                }
                            }
                            Err(e) => editor.toast(e),
                        }
                    }
                });

                ui.add_space(8.0);

                // Test Mode & Local Backend
                card(ui, |ui| {
                    ui.label(RichText::new(t!("build-run-section-test-backend")).strong().size(13.5).color(hue(ui, Role::Text)));
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        crate::editor::property::toggle(ui, &mut test_mode.new_mode);
                        ui.label(RichText::new(t!("build-studio-use-new-test-mode")).size(12.0));
                    });
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        crate::editor::property::toggle(ui, &mut test_mode.auto_sync);
                        ui.label(RichText::new(t!("build-run-test-mode-auto-sync")).size(12.0));
                    });
                    let uses_fb = crate::run::local_backend::firebase(&editor.project);
                    let uses_sb = crate::run::local_backend::supabase(&editor.project);
                    if uses_fb || uses_sb {
                        ui.add_space(6.0);
                        if uses_fb {
                            crate::run::local_backend::settings_block(ui, &mut editor.project.scope(), false);
                        }
                        if uses_sb {
                            crate::run::local_backend::settings_block(ui, &mut editor.project.scope(), true);
                        }
                    } else {
                        ui.add_space(4.0);
                        ui.label(RichText::new(t!("build-run-local-backend-none")).size(11.5).color(hue(ui, Role::TextMuted)));
                    }
                });
            });
        });
    });
}

fn unified_logs_tab(local: &mut LocalRun, dart_preview: &mut DartPreview, ui: &mut Ui, ctx: &egui::Context) {
    let xc = local.xcode.lock().unwrap().clone();
    // Pick a sensible active source if Auto or stale
    let effective = match local.log_source {
        LogSource::Session(i) if i < local.sessions.len() => LogSource::Session(i),
        LogSource::Export | LogSource::Apk | LogSource::Doctor | LogSource::WebPreview | LogSource::Download | LogSource::Clean => local.log_source,
        _ => {
            if let Some(i) = local.log_view.filter(|&i| i < local.sessions.len()) {
                LogSource::Session(i)
            } else if !local.sessions.is_empty() {
                LogSource::Session(local.sessions.len() - 1)
            } else if !local.export_task.lock().unwrap().lines.is_empty() {
                LogSource::Export
            } else if !local.apk_task.lock().unwrap().lines.is_empty() {
                LogSource::Apk
            } else if !local.doctor.lock().unwrap().lines.is_empty() {
                LogSource::Doctor
            } else if !dart_preview.build_lines().is_empty() {
                LogSource::WebPreview
            } else if !local.download_task.lock().unwrap().lines.is_empty() {
                LogSource::Download
            } else {
                LogSource::Export
            }
        }
    };
    local.log_source = effective;

    // Source selector pills
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        for (k, s) in local.sessions.iter().enumerate() {
            let st = s.status.lock().unwrap().clone();
            let on = effective == LogSource::Session(k);
            let b = egui::Button::new(RichText::new(format!("● {}", s.device.name)).size(12.0).color(if on { hue(ui, Role::AccentText) } else { status_color(ui, &st) }))
                .fill(if on { hue(ui, Role::Accent) } else { hue(ui, Role::SurfaceRaised) })
                .stroke(Stroke::new(1.0, if on { hue(ui, Role::Accent) } else { hue(ui, Role::Line) }))
                .corner_radius(6);
            if ui.add(b).on_hover_text(status_text(&st)).clicked() {
                local.log_source = LogSource::Session(k);
                local.log_view = Some(k);
            }
        }
        let task_sources: [(LogSource, String, bool); 6] = [
            (LogSource::Export, t!("build-run-log-source-export"), !local.export_task.lock().unwrap().lines.is_empty() || local.export_task.lock().unwrap().running),
            (LogSource::Apk, t!("build-run-log-source-apk"), !local.apk_task.lock().unwrap().lines.is_empty() || local.apk_task.lock().unwrap().running),
            (LogSource::Doctor, t!("build-run-log-source-doctor"), !local.doctor.lock().unwrap().lines.is_empty() || local.doctor.lock().unwrap().running),
            (LogSource::WebPreview, t!("build-run-log-source-web"), !dart_preview.build_lines().is_empty() || dart_preview.building()),
            (LogSource::Download, t!("build-run-log-source-download"), !local.download_task.lock().unwrap().lines.is_empty() || local.download_task.lock().unwrap().running),
            (LogSource::Clean, t!("build-run-log-source-clean"), !local.clean_task.lock().unwrap().lines.is_empty() || local.clean_task.lock().unwrap().running),
        ];
        for (src, label, has_data) in task_sources {
            if !has_data && effective != src {
                continue;
            }
            let on = effective == src;
            let b = egui::Button::new(RichText::new(label).size(12.0).color(if on { hue(ui, Role::AccentText) } else { hue(ui, Role::Text) }))
                .fill(if on { hue(ui, Role::Accent) } else { hue(ui, Role::SurfaceRaised) })
                .stroke(Stroke::new(1.0, if on { hue(ui, Role::Accent) } else { hue(ui, Role::Line) }))
                .corner_radius(6);
            if ui.add(b).clicked() {
                local.log_source = src;
            }
        }
    });

    ui.add_space(6.0);

    let (lines, session_idx, macos) = match effective {
        LogSource::Session(i) if i < local.sessions.len() => (
            local.sessions[i].log.lock().unwrap().clone(),
            Some(i),
            local.sessions[i].device.platform.contains("darwin"),
        ),
        LogSource::Export => (local.export_task.lock().unwrap().lines.clone(), None, false),
        LogSource::Apk => (local.apk_task.lock().unwrap().lines.clone(), None, false),
        LogSource::Doctor => (local.doctor.lock().unwrap().lines.clone(), None, false),
        LogSource::WebPreview => (dart_preview.build_lines(), None, false),
        LogSource::Download => (local.download_task.lock().unwrap().lines.clone(), None, false),
        LogSource::Clean => (local.clean_task.lock().unwrap().lines.clone(), None, false),
        _ => (vec![], None, false),
    };

    // Filter + Level + Actions toolbar
    ui.horizontal(|ui| {
        ui.add(egui::TextEdit::singleline(&mut local.log_filter).hint_text(t!("build-run-filter-logs")).desired_width((ui.available_width() - 290.0).max(140.0)));
        let level_btn = ui.button(format!("{} ⏷", fullapp_i18n::tr(&crate::LOCALE, LEVEL_KEYS[local.log_level])));
        egui::Popup::menu(&level_btn).show(|ui| {
            for (k, name) in LEVEL_KEYS.iter().enumerate() {
                ui.radio_value(&mut local.log_level, k, fullapp_i18n::tr(&crate::LOCALE, name));
            }
        });
        if ui.button(t!("copy")).clicked() {
            ui.ctx().copy_text(lines.join("\n"));
        }
        if ui.button(t!("build-run-clear")).clicked() {
            match effective {
                LogSource::Session(i) if i < local.sessions.len() => local.sessions[i].log.lock().unwrap().clear(),
                LogSource::Export => local.export_task.lock().unwrap().lines.clear(),
                LogSource::Apk => local.apk_task.lock().unwrap().lines.clear(),
                LogSource::Doctor => local.doctor.lock().unwrap().lines.clear(),
                LogSource::WebPreview => dart_preview.clear_logs(),
                LogSource::Download => local.download_task.lock().unwrap().lines.clear(),
                LogSource::Clean => local.clean_task.lock().unwrap().lines.clear(),
                _ => {}
            }
        }
        if let Some(u) = devtools_url(&lines) {
            if ui.button(t!("build-run-open-devtools")).on_hover_text(&u).clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab(u));
            }
        }
    });

    ui.add_space(6.0);

    for issue in diagnose(&lines, &xc) {
        issue_card(local, ui, ctx, &issue, macos);
    }

    let q = local.log_filter.to_lowercase();
    let shown: Vec<String> = lines
        .iter()
        .filter(|l| q.is_empty() || l.to_lowercase().contains(&q))
        .filter(|l| keep_line(local.log_level, l))
        .cloned()
        .collect();
    let reserve = if session_idx.is_some() { 42.0 } else { 10.0 };
    if shown.is_empty() && lines.is_empty() {
        card(ui, |ui| {
            ui.label(RichText::new(t!("build-run-no-logs-selected")).color(hue(ui, Role::TextMuted)).size(12.5));
        });
    } else {
        task_log(ui, "unified_full_log", &shown, (ui.available_height() - reserve).max(160.0));
    }

    if let Some(i) = session_idx {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let r = ui.add(egui::TextEdit::singleline(&mut local.send).hint_text(t!("build-run-send-to-the-app-r")).desired_width(ui.available_width() - 80.0));
            if (r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) || ui.button(t!("build-run-send")).clicked() {
                let keys = std::mem::take(&mut local.send);
                if i < local.sessions.len() {
                    send_keys(&local.sessions[i], &keys);
                }
            }
        });
    }
}

fn platform_icon(platform: &str) -> (&'static str, &'static str) {
    if platform.starts_with("ios") {
        ("📱", "iOS")
    } else if platform.starts_with("android") {
        ("◉", "Android")
    } else if platform.contains("darwin") {
        ("💻", "macOS")
    } else if platform.contains("web") {
        ("🌐", "Web")
    } else if platform.contains("linux") {
        ("🐧", "Linux")
    } else if platform.contains("windows") {
        ("🪟", "Windows")
    } else {
        ("▣", "Other")
    }
}

const PHASE_KEYS: [&str; 5] = ["build-run-status-exporting", "build-run-phase-packages", "build-run-status-building", "build-run-phase-install", "build-run-phase-running"];

pub const PHASES: [(&str, &str); 5] = [
    ("Export", "Exporting project..."),
    ("Packages", "Running pub get"),
    ("Build", "Building the app"),
    ("Install", "Installing the app on the device"),
    ("Running", "Running on devices"),
];

pub fn phase(lines: &[String], status: &str) -> usize {
    if status == "Running" || status == "Reloading" || status == "Restarting" {
        return 4;
    }
    let mut ph = 0;
    for l in lines {
        let l = l.to_lowercase();
        let p = if l.contains("installing ") {
            3
        } else if l.contains("running gradle") || l.contains("running xcode build") || l.contains("launching") || l.contains("building") {
            2
        } else if l.contains("resolving dependencies") || l.contains("got dependencies") || l.contains("running pub get") {
            1
        } else {
            0
        };
        ph = ph.max(p);
    }
    ph
}

fn status_text(st: &str) -> String {
    match st {
        "Reloading" => t!("build-run-reloading-your-app"),
        "Restarting" => t!("build-run-restarting"),
        other => other.to_string(),
    }
}

fn start_run(local: &mut LocalRun, editor: &mut Editor, ctx: &egui::Context, targets: Vec<String>) {
    ensure_folder(local, editor);
    local.last_targets = targets.clone();
    local.run_targets = targets;
    local.run_after_export = true;
    local.confirm_ios = false;
    start_export(local, editor, ctx);
}

fn device_matches(filter: usize, d: &FDevice) -> bool {
    match filter {
        0 => true,
        1 => d.platform.starts_with("ios"),
        2 => d.platform.starts_with("android"),
        3 => d.platform.contains("darwin") || d.platform.contains("linux") || d.platform.contains("windows"),
        4 => d.platform.contains("web"),
        _ => true,
    }
}

pub fn devtools_url(lines: &[String]) -> Option<String> {
    lines
        .iter()
        .rev()
        .find(|l| l.contains("DevTools") && l.contains("http"))
        .and_then(|l| l.find("http").map(|i| l[i..].split_whitespace().next().unwrap_or("").trim_end_matches(['.', ',']).to_string()))
        .filter(|u| !u.is_empty())
}

pub const LOG_LEVELS: [&str; 4] = ["All logs", "Errors", "Warnings", "Local Run messages"];

pub fn line_level(l: &str) -> (bool, bool, bool) {
    let low = l.to_lowercase();
    let error = l.starts_with("[CLI ERROR]") || low.contains("error") || low.contains("failed") || l.contains("Exception") || l.contains("[✗]");
    let warn = error || l.starts_with("[CLI WARN]") || low.contains("warning") || l.contains("[!]");
    let cli = l.starts_with("[CLI ") || l.starts_with("[AUTO-RELOAD]") || l.starts_with("Hot reload completed") || l.starts_with("Hot restart completed");
    (error, warn, cli)
}

pub fn keep_line(level: usize, l: &str) -> bool {
    let (e, w, c) = line_level(l);
    match level {
        1 => e,
        2 => w,
        3 => c,
        _ => true,
    }
}

fn alive(st: &str) -> bool {
    matches!(st, "Running" | "Building" | "Reloading" | "Restarting")
}

pub fn status_line(lr: &LocalRun) -> (String, Role, bool) {
    let sts: Vec<String> = lr.sessions.iter().map(|s| s.status.lock().unwrap().clone()).collect();
    let running = sts.iter().filter(|s| matches!(s.as_str(), "Running" | "Reloading" | "Restarting")).count();
    if lr.clean_task.lock().unwrap().running {
        (t!("build-run-status-cleaning"), Role::BuildStudioYellow, false)
    } else if lr.apk_task.lock().unwrap().running {
        (t!("build-run-status-building-apk"), Role::BuildStudioYellow, false)
    } else if lr.export_task.lock().unwrap().running || lr.run_after_export || lr.pending_run.is_some() {
        (t!("build-run-status-exporting"), Role::BuildStudioYellow, false)
    } else if sts.iter().any(|s| s == "Reloading") {
        (t!("build-run-status-reloading"), Role::BuildStudioYellow, false)
    } else if sts.iter().any(|s| s == "Building") {
        (t!("build-run-status-building"), Role::BuildStudioYellow, false)
    } else if running > 0 {
        (t!("build-run-status-running", count = running), Role::Success, false)
    } else if sts.iter().any(|s| s == "Failed") {
        (t!("build-run-status-not-running"), Role::BuildStudioRed, false)
    } else if lr.current_sdk().is_none() {
        (t!("build-run-status-set-up"), Role::BuildStudioYellow, true)
    } else {
        (t!("build-run-status-idle"), Role::TextMuted, true)
    }
}

pub fn refresh_devices(local: &mut LocalRun, ctx: &egui::Context) {
    if local.devices_task.lock().unwrap().running {
        return;
    }
    apply_fix(local, ctx, &Fix::RefreshDevices, cfg!(target_os = "macos"));
}

static LAST_AUTO_PROBE: Mutex<Option<std::time::Instant>> = Mutex::new(None);
const AUTO_PROBE_EVERY: std::time::Duration = std::time::Duration::from_secs(30);

pub fn auto_probe_devices(local: &mut LocalRun, ctx: &egui::Context) {
    if !local.devices.is_empty() || local.devices_task.lock().unwrap().running {
        return;
    }
    let mut last = LAST_AUTO_PROBE.lock().unwrap();
    if last.map(|t| t.elapsed() < AUTO_PROBE_EVERY).unwrap_or(false) {
        return;
    }
    *last = Some(std::time::Instant::now());
    drop(last);
    refresh_devices(local, ctx);
}

pub fn run_selected(local: &mut LocalRun, editor: &mut Editor, ctx: &egui::Context) {
    ensure_folder(local, editor);
    let targets: Vec<String> = local.devices.iter().filter(|d| d.supported && local.selected.contains(&d.id)).map(|d| d.id.clone()).collect();
    if targets.is_empty() {
        local.panel = true;
        local.tab = 0;
        return;
    }
    request_run(local, editor, ctx, targets);
}

pub fn restart_all(local: &mut LocalRun, editor: &mut Editor, ctx: &egui::Context) {
    push_and_send(local, editor, ctx, "R", None);
}

fn request_run(local: &mut LocalRun, editor: &mut Editor, ctx: &egui::Context, targets: Vec<String>) {
    ensure_folder(local, editor);
    if local.current_sdk().is_none() {
        local.panel = true;
        local.tab = 1;
        editor.toast(t!("build-run-no-sdk-toast"));
        return;
    }
    let missing = cfg!(target_os = "macos") && local.xcode.lock().unwrap().missing_ios();
    let ios = local.devices.iter().any(|d| targets.contains(&d.id) && d.platform.starts_with("ios"));
    if ios && missing {
        local.confirm_ios = true;
        local.run_targets = targets;
        local.panel = true;
    } else {
        start_run(local, editor, ctx, targets);
    }
}

pub fn hot_reload_all(local: &mut LocalRun, editor: &mut Editor, ctx: &egui::Context) {
    push_and_send(local, editor, ctx, "r", None);
}

fn push_and_send(local: &mut LocalRun, editor: &mut Editor, ctx: &egui::Context, key: &'static str, only: Option<usize>) {
    let lr = &local;
    for (i, s) in lr.sessions.iter().enumerate() {
        if only.map(|o| o == i).unwrap_or(true) && matches!(s.status.lock().unwrap().as_str(), "Reloading" | "Restarting") {
            s.log.lock().unwrap().push(RELOAD_BUSY.into());
        }
    }
    let targets: Vec<(Shared<Option<ChildStdin>>, Shared<Vec<String>>)> = lr
        .sessions
        .iter()
        .enumerate()
        .filter(|(i, s)| only.map(|o| o == *i).unwrap_or(true) && s.status.lock().unwrap().as_str() == "Running")
        .map(|(_, s)| (s.stdin.clone(), s.log.clone()))
        .collect();
    if targets.is_empty() {
        return;
    }
    let dir = lr.project_dir();
    let files: Vec<crate::export::codegen::CodeFile> = crate::export::codegen::all_files(&editor.project).into_iter().filter(|f| f.path.starts_with("lib/") || f.path == "pubspec.yaml").collect();
    let pubspec = crate::export::codegen::pubspec(&editor.project).text;
    let new_deps = pubspec != local.last_pubspec;
    if let Err(e) = write_files(&dir, &files, &editor.project) {
        for (_, log) in &targets {
            log.lock().unwrap().push(format!("Failed to export code: {e}"));
        }
        return;
    }
    local.exported_hash = project_hash(&editor.project);
    local.last_pubspec = pubspec;
    local.last_state_sig = state_sig(&editor.project);
    let send = move |targets: &[(Shared<Option<ChildStdin>>, Shared<Vec<String>>)], key: &str| {
        for (stdin, _) in targets {
            if let Some(i) = stdin.lock().unwrap().as_mut() {
                let _ = i.write_all(key.as_bytes());
                let _ = i.flush();
            }
        }
    };
    if !new_deps {
        send(&targets, key);
        return;
    }
    let Some(sdk) = local.current_sdk().cloned() else { return };
    let ctx = ctx.clone();
    let bin = if cfg!(windows) { "bin/flutter.bat" } else { "bin/flutter" };
    std::thread::spawn(move || {
        for (_, log) in &targets {
            log.lock().unwrap().push("New packages: running pub get, then a hot restart".into());
        }
        let t: Shared<Task> = Default::default();
        run_into(&t, &ctx, &sdk.path.join(bin), &["pub".into(), "get".into()], Some(&dir), &path_env(&sdk.path));
        for (_, log) in &targets {
            log.lock().unwrap().extend(t.lock().unwrap().lines.iter().cloned());
        }
        send(&targets, "R");
        ctx.request_repaint();
    });
}

fn apply_panel_action(local: &mut LocalRun, editor: &mut Editor, ctx: &egui::Context, action: Option<(&str, Option<usize>)>) {
    match action {
        Some(("refresh", _)) => apply_fix(local, ctx, &Fix::RefreshDevices, false),
        Some(("reload", only)) | Some(("reload_one", only)) => push_and_send(local, editor, ctx, "r", only),
        Some(("restart", only)) | Some(("restart_one", only)) => push_and_send(local, editor, ctx, "R", only),
        Some(("stop", _)) => {
            for s in &local.sessions {
                if alive(&s.status.lock().unwrap()) {
                    send_keys(s, "q");
                    *s.kill_at.lock().unwrap() = Some(std::time::Instant::now());
                }
            }
        }
        Some(("stop_one", Some(i))) => {
            if let Some(s) = local.sessions.get(i) {
                send_keys(s, "q");
                *s.kill_at.lock().unwrap() = Some(std::time::Instant::now());
            }
        }
        Some(("close", Some(i))) => {
            if i < local.sessions.len() {
                local.sessions.remove(i);
                local.log_view = None;
            }
        }
        Some(("again", Some(i))) => {
            if i < local.sessions.len() {
                let id = local.sessions.remove(i).device.id;
                local.log_view = None;
                start_run(local, editor, ctx, vec![id]);
            }
        }
        Some(("run_anyway", _)) => {
            let t = std::mem::take(&mut local.run_targets);
            start_run(local, editor, ctx, t);
        }
        _ => {}
    }
}

pub fn panel(local: &mut LocalRun, editor: &mut Editor, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let mut dart_preview = DartPreview::default();
    unified_run_tab(local, &mut dart_preview, editor, ui, &ctx);
}

fn export_problems(lr: &mut LocalRun, ui: &mut Ui, ctx: &egui::Context, xc: &XcodeInfo) {
    let (ex_running, ex_code, ex_lines) = {
        let t = lr.export_task.lock().unwrap();
        (t.running, t.code, t.lines.clone())
    };
    if !ex_running && matches!(ex_code, Some(c) if c != 0) && !lr.last_targets.is_empty() && lr.pending_run.is_none() {
        ui.add_space(6.0);
        let mut issues = diagnose(&ex_lines, xc);
        if issues.is_empty() {
            issues.push(Issue {
                title: t!("build-run-issue-the-project-couldn-t-be-prepared"),
                detail: t!("build-run-issue-exporting-the-code-or-fetching-its"),
                fixes: vec![(t!("build-run-fix-try-again"), Fix::Retry), (t!("build-run-fix-clean-and-try-again"), Fix::CleanRun), (t!("build-run-fix-run-flutter-doctor"), Fix::Doctor)],
            });
        }
        for i in &issues {
            issue_card(lr, ui, ctx, i, false);
        }
        task_log(ui, "export_fail_log", &ex_lines[ex_lines.len().saturating_sub(14)..], 150.0);
    }
    let (dv_code, dv_lines) = {
        let t = lr.devices_task.lock().unwrap();
        (t.code, t.lines.clone())
    };
    if lr.devices.is_empty() && matches!(dv_code, Some(c) if c != 0) {
        ui.add_space(6.0);
        for i in diagnose(&dv_lines, xc) {
            issue_card(lr, ui, ctx, &i, false);
        }
        task_log(ui, "devices_fail_log", &dv_lines[dv_lines.len().saturating_sub(8)..], 110.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "needs a Flutter SDK with the Android toolchain, and runs it (minutes)"]
    fn local_run_exports_and_builds_the_app() {
        let ctx = egui::Context::default();
        let mut app = crate::studio::FlowApp::for_test(&ctx, crate::core::model::project_from_template("Travel App", "Local Run Check"));
        app.local.sdks = detect_sdks("");
        assert!(!app.local.sdks.is_empty(), "no Flutter SDK found");
        app.local.sdk = 0;
        let dir = std::env::var("FULLAPP_LOCAL_RUN_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| std::env::temp_dir().join(format!("fullapp-local-run-{}", std::process::id())));
        let _ = std::fs::remove_dir_all(&dir);
        app.local.export_dir = dir.display().to_string();
        start_export(&mut app.local, &mut app.editor, &ctx);
        let started = std::time::Instant::now();
        while app.local.export_task.lock().unwrap().running {
            assert!(started.elapsed().as_secs() < 1200, "the export didn't end");
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
        let (code, lines) = {
            let task = app.local.export_task.lock().unwrap();
            (task.code, task.lines.clone())
        };
        assert_eq!(code, Some(0), "{}", lines.join("\n"));
        let flutter = app.local.current_sdk().unwrap().path.join("bin/flutter");
        let path = path_env(&app.local.current_sdk().unwrap().path);
        for args in [&["build", "web"][..], &["build", "apk", "--debug"][..]] {
            let out = Command::new(&flutter).args(args).current_dir(&dir).env("PATH", &path).output().unwrap();
            assert!(out.status.success(), "flutter {args:?}:\n{}\n{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        }
        if std::env::var("FULLAPP_LOCAL_RUN_DIR").is_err() {
            let _ = std::fs::remove_dir_all(&dir);
        }
    }

    #[test]
    fn sdk_rules() {
        let url = sdk_archive_url("3.47.8");
        assert!(url.starts_with(SDK_DOWNLOAD_BASE));
        assert!(url.ends_with("_3.47.8-stable.zip") || url.ends_with("_3.47.8-stable.tar.xz"), "{url}");
        assert_eq!(version_status(REQUIRED_FLUTTER).0, "Flutter SDK is ready to use");
        assert_eq!(version_status("3.38.9").0, "Flutter SDK is outdated");
    }

    #[test]
    fn export_platforms_automatically_include_selected_desktop_and_web_devices() {
        let devices = vec![
            FDevice { id: "macos".into(), name: "macOS".into(), platform: "darwin".into(), detail: String::new(), emulator: false, supported: true },
            FDevice { id: "linux".into(), name: "Linux".into(), platform: "linux-x64".into(), detail: String::new(), emulator: false, supported: true },
            FDevice { id: "chrome".into(), name: "Chrome".into(), platform: "web-javascript".into(), detail: String::new(), emulator: false, supported: true },
        ];
        let with_macos = export_platforms_for_devices(vec!["android", "ios"], &devices, &["macos".into()]);
        assert!(with_macos.contains(&"macos"));
        let with_linux_and_web = export_platforms_for_devices(vec!["android", "ios"], &devices, &["linux".into(), "chrome".into()]);
        assert!(with_linux_and_web.contains(&"linux"));
        assert!(with_linux_and_web.contains(&"web"));
    }

    #[test]
    fn tick_parses_completed_device_probe_even_when_panel_is_closed() {
        let ctx = egui::Context::default();
        let mut app = crate::studio::FlowApp::for_test_sample(&ctx);
        app.local.panel = false;
        app.local.open = false;
        *app.local.devices_task.lock().unwrap() = Task {
            running: false,
            code: Some(0),
            lines: vec![r#"[{"name":"Pixel 9","id":"emulator-5554","targetPlatform":"android-arm64","emulator":true,"isSupported":true}]"#.into()],
        };
        tick(&mut app.local, &mut app.editor, &ctx);
        assert_eq!(app.local.devices.len(), 1);
        assert_eq!(app.local.devices[0].id, "emulator-5554");
        assert!(app.local.selected.contains("emulator-5554"));
    }

    #[test]
    fn log_levels() {
        assert!(keep_line(1, "[CLI ERROR] Failed to run app: x"));
        assert!(!keep_line(1, "[CLI INFO] Exporting code..."));
        assert!(keep_line(2, "[CLI WARN] Background formatting failed: x"));
        assert!(keep_line(3, "Hot reload completed (generation=2)"));
        assert!(!keep_line(3, "Syncing files to device macOS..."));
        assert!(keep_line(0, "anything"));
    }

    #[test]
    fn devtools_address() {
        let l = vec!["The Flutter DevTools debugger and profiler on macOS is available at: http://127.0.0.1:9100?uri=http://127.0.0.1:52011/abc=/".to_string()];
        assert_eq!(devtools_url(&l).as_deref(), Some("http://127.0.0.1:9100?uri=http://127.0.0.1:52011/abc=/"));
        assert_eq!(devtools_url(&["Running".to_string()]), None);
        assert!(device_matches(0, &FDevice { id: "a".into(), name: "x".into(), platform: "ios".into(), detail: String::new(), emulator: true, supported: true }));
        assert!(device_matches(2, &FDevice { id: "a".into(), name: "x".into(), platform: "android-arm64".into(), detail: String::new(), emulator: true, supported: true }));
        assert!(!device_matches(1, &FDevice { id: "a".into(), name: "x".into(), platform: "android-arm64".into(), detail: String::new(), emulator: true, supported: true }));
        assert!(device_matches(3, &FDevice { id: "a".into(), name: "x".into(), platform: "linux-x64".into(), detail: String::new(), emulator: false, supported: true }));
    }

    #[test]
    fn run_phases() {
        let l = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<String>>();
        assert_eq!(phase(&l(&["Resolving dependencies..."]), "Building"), 1);
        assert_eq!(phase(&l(&["Launching lib/main.dart on iPhone 16e in debug mode...", "Running Xcode build..."]), "Building"), 2);
        assert_eq!(phase(&l(&["Running Gradle task 'assembleDebug'...", "Installing build/app/outputs/flutter-apk/app-debug.apk..."]), "Building"), 3);
        assert_eq!(phase(&[], "Running"), 4);
        assert_eq!(podfile_hash(b"a"), podfile_hash(b"a"));
        assert_ne!(podfile_hash(b"a"), podfile_hash(b"b"));
    }

    #[test]
    fn run_problems() {
        let lines: Vec<String> = ["[!] Flutter is out of date", "[", "  {\"name\": \"iPhone 16e\", \"id\": \"A1\", \"targetPlatform\": \"ios\", \"emulator\": true}", "]"]
            .iter()
            .map(|l| l.to_string())
            .collect();
        let d = parse_devices(&lines);
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].id, "A1");
        let xc = XcodeInfo::default();
        let gone = diagnose(&["No supported devices found with name or id matching 'A1'.".to_string()], &xc);
        assert_eq!(gone[0].fixes[0].1, Fix::RefreshDevices);
        let namespace = diagnose(
            &[
                "   > Namespace not specified. Specify a namespace in the module's build file: /Users/a/.pub-cache/hosted/pub.dev/record-4.4.4/android/build.gradle. See https://d.android.com/r/tools/upgrade-assistant/set-namespace for information about setting the namespace.".to_string(),
                "Error: Gradle task assembleDebug failed with exit code 1".to_string(),
            ],
            &xc,
        );
        assert_eq!(namespace.len(), 1, "{namespace:?}");
        assert_eq!(namespace[0].title, "record 4.4.4 is too old for this Android build");
        assert!(matches!(namespace[0].fixes[0].1, Fix::Retry));
        let pods = diagnose(&["Error running pod install".to_string()], &xc);
        assert_eq!(pods[0].fixes[0].1, Fix::CleanRun);
        let generic = diagnose(&["Error launching application on Pixel.".to_string()], &xc);
        assert_eq!(generic[0].fixes[0].1, Fix::CleanRun);
    }

    #[test]
    fn android_emulator_rules() {
        assert_eq!(format_android_emulator_name("Medium_Phone_API_36"), "Medium Phone API 36");
        let out = "List of devices attached\nemulator-5554\tdevice\nR58M123\tdevice\nemulator-5556\toffline\n";
        assert_eq!(running_emulator_serials(out), vec!["emulator-5554".to_string()]);
    }

    #[test]
    fn simulator_rules() {
        assert_eq!(parse_runtime_id("com.apple.CoreSimulator.SimRuntime.iOS-26-2"), Some(("iOS".into(), "26.2".into())));
        assert_eq!(parse_runtime_id("com.apple.CoreSimulator.SimRuntime.watchOS-11-0"), Some(("watchOS".into(), "11.0".into())));
        assert_eq!(parse_runtime_id("com.apple.Other"), None);
        let j = r#"{"devices":{"com.apple.CoreSimulator.SimRuntime.iOS-17-5":[{"udid":"A","name":"iPhone 15 Pro","state":"Shutdown"}],
            "com.apple.CoreSimulator.SimRuntime.iOS-26-2":[{"udid":"B","name":"iPhone 16e","state":"Shutdown"},{"udid":"C","name":"iPhone 17 Pro","state":"Shutdown"},{"udid":"D","name":"iPad Air","state":"Shutdown"}]}}"#;
        let sims = sims_from_json(j);
        assert_eq!(sims.len(), 4);
        assert_eq!(default_sim(&sims, "26.5").unwrap().udid, "C");
        let mut booted = sims.clone();
        booted[1].booted = true;
        assert_eq!(default_sim(&booted, "26.5").unwrap().udid, "B");
        assert!(default_sim(&sims[3..], "26.5").is_none());
    }

    #[test]
    fn ios_platform_missing() {
        let xc = XcodeInfo { checked: true, installed: true, version: "Xcode 26.5".into(), sim_sdk: "26.5".into(), runtimes: vec!["17.5".into(), "26.2".into()] };
        assert!(xc.missing_ios());
        let log = vec!["Launching lib/main.dart on iPhone 16e in debug mode...".to_string(), "No Xcode build settings have been found. Please check possible errors above.".to_string()];
        let issues = diagnose(&log, &xc);
        assert!(issues[0].title.contains("iOS 26.5 platform"));
        assert_eq!(issues[0].fixes[0].1, Fix::InstallIosPlatform);
        let ok = XcodeInfo { runtimes: vec!["26.5".into()], ..xc };
        assert!(!ok.missing_ios());
    }
}
