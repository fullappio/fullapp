//! Local Run: run the project on real devices with the Flutter SDK installed on this computer.
//! Steps and wording follow the original's Local Run (RunnerDialog: Setup Flutter, Flutter Doctor,
//! Code Export, Configure IDE, run on devices; see MECHANICS.md).

use crate::studio::*;
use egui::{vec2, Color32, RichText, Stroke, Ui};
use std::collections::HashSet;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex};
use crate::editor::Editor;

/// The Flutter version the original's generated apps use ("Generated apps, Test Mode, and web and
/// Android builds now use Flutter 3.47.8" in its changelog; "the current Flutter SDK (3.47.8)" in its UI).
pub const REQUIRED_FLUTTER: &str = "3.47.8";

/// Where the original downloads Flutter SDKs from (text in the program at 0x3e1e190);
/// macOS archives are `macos/flutter_macos_<arch>_<version>-stable.zip` under it.
pub const SDK_DOWNLOAD_BASE: &str = "https://storage.googleapis.com/flutter_infra_release/releases/stable/";

pub fn sdk_archive_url(version: &str) -> String {
    let arch = if cfg!(target_arch = "aarch64") { "arm64" } else { "x64" };
    if arch == "arm64" {
        format!("{SDK_DOWNLOAD_BASE}macos/flutter_macos_arm64_{version}-stable.zip")
    } else {
        format!("{SDK_DOWNLOAD_BASE}macos/flutter_macos_{version}-stable.zip")
    }
}

/// Folder where FullApp keeps SDKs it downloads.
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
    /// The run menu's right column: "macOS 26.6.2 25G83 darwin-arm64", "Google Chrome 157.0.8103.80" (the
    /// original shows the device's OS and browser versions, not just its target platform).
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
    /// How far the log was checked for "hot reload can't apply this" messages.
    pub scanned: usize,
    pub started: std::time::Instant,
    /// When "Stop" was pressed: the run is ended for good if flutter hasn't quit 5 s later.
    pub kill_at: Shared<Option<std::time::Instant>>,
}

pub const STEPS: [&str; 5] = ["Setup Flutter", "Flutter Doctor", "Code Export", "Configure IDE", "Run on devices"];
const MODES: [&str; 3] = ["Debug", "Profile", "Release"];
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
    /// The project export_dir was chosen for.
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
    pub sessions: Vec<Session>,
    pub log_view: Option<usize>,
    pub send: String,
    pub last_check: f64,
    pub run_after_export: bool,
    pub download_task: Shared<Task>,
    pub download_version: String,
    /// What the running apps were last given: pubspec text and the state model (fields and types).
    pub last_pubspec: String,
    pub last_state_sig: String,
    /// Xcode, its iOS Simulator SDK and the installed iOS runtimes (checked in the background).
    pub xcode: Shared<XcodeInfo>,
    pub platform_task: Shared<Task>,
    /// "Clean and run again": flutter clean and the CocoaPods files, then a fresh export and run.
    pub clean_task: Shared<Task>,
    /// A run to start as soon as nothing else is busy (Try again, Clean and run again).
    pub pending_run: Option<Vec<String>>,
    /// The devices of the last run started, for Try again.
    pub last_targets: Vec<String>,
    /// The docked Local Run panel (the original's LocalRunPanelV2); `open` is the setup window.
    pub panel: bool,
    /// Device filter of the panel (the original's local-run-device-filter): All, iOS, Android, macOS, Web.
    pub device_filter: usize,
    pub show_logs: bool,
    /// The debug logs are in their own window (the original's "Open in separate window", 0x3e3c0c0).
    pub logs_popped: bool,
    /// Tab of the Local Run window: 0 Run, 1 Setup.
    pub tab: usize,
    /// Draw the Local Run window inside the main window (test scenes, so screenshots show it).
    pub embed: bool,
    /// Devices the next run starts on (all selected ones, or the one whose Run button was pressed).
    pub run_targets: Vec<String>,
    /// Waiting for the person to confirm running on iOS while the iOS platform is missing.
    pub confirm_ios: bool,
    pub log_filter: String,
    /// Log filter (the original's local-run-filter-menu): 0 all, 1 errors, 2 warnings and errors, 3 Local Run messages.
    pub log_level: usize,
    pub sim_task: Shared<Task>,
    /// When "Open in Xcode" was last pressed, to show "Opening in Xcode..." for a moment.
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
            sessions: vec![],
            log_view: None,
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
            pending_run: None,
            last_targets: vec![],
            panel: false,
            device_filter: 0,
            show_logs: true,
            logs_popped: false,
            tab: 0,
            embed: false,
            run_targets: vec![],
            confirm_ios: false,
            log_filter: String::new(),
            log_level: 0,
            sim_task: Default::default(),
            xcode_opened: None,
        }
    }
}

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into()))
}

// ---------------------------------------------------------------- SDK and tools

fn sdk_version(root: &Path) -> Option<String> {
    let json = std::fs::read_to_string(root.join("bin/cache/flutter.version.json")).ok();
    if let Some(v) = json.and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()).and_then(|v| v.get("frameworkVersion").and_then(|x| x.as_str()).map(String::from)) {
        return Some(v);
    }
    std::fs::read_to_string(root.join("version")).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

/// The folder a project's Flutter code goes to: ~/FullApp Projects/<package>, unless another project already uses
/// it (two projects named "my_app" would otherwise share one folder and mix their code); then <package>-<project id>.
/// The owner is recorded in .fullapp/owner.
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

/// Point Local Run (and the AI agent) at the open project's own folder; switching projects switches folders.
pub fn ensure_folder(local: &mut LocalRun, editor: &mut Editor) {
    let key = editor.path.as_ref().map(|p| p.display().to_string()).unwrap_or_else(|| editor.project.package_name.clone());
    if local.export_dir.is_empty() || local.export_for != key {
        local.export_dir = project_folder(&editor.project, editor.path.as_deref()).display().to_string();
        local.export_for = key;
    }
}

/// Flutter SDKs found on this computer (the original keeps its own under Application Support).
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
    for dir in fullapp_platform::tools::search_dirs() {
        let f = dir.join("flutter");
        if f.exists() {
            let root = std::fs::canonicalize(&f).ok().and_then(|p| p.parent().and_then(|b| b.parent()).map(Path::to_path_buf));
            if let Some(r) = root {
                cands.push((r, "On PATH"));
            }
        }
    }
    for p in ["/opt/homebrew/share/flutter", "/usr/local/share/flutter", "/opt/flutter"] {
        cands.push((PathBuf::from(p), "System"));
    }
    let mut out: Vec<Sdk> = vec![];
    for (p, src) in cands {
        if !p.join("bin/flutter").exists() {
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

fn parse_ver(v: &str) -> Vec<u32> {
    v.split(|c: char| !c.is_ascii_digit()).filter(|x| !x.is_empty()).take(3).filter_map(|x| x.parse().ok()).collect()
}

/// (label, colour, ok to run) for an SDK version against the version generated code targets.
pub fn version_status(v: &str) -> (&'static str, Color32, bool) {
    let (a, b) = (parse_ver(v), parse_ver(REQUIRED_FLUTTER));
    if a.is_empty() {
        ("Flutter SDK version unknown", YELLOW, true)
    } else if a == b {
        ("Flutter SDK is ready to use", GREEN, true)
    } else if a < b {
        ("Flutter SDK is outdated", YELLOW, true)
    } else {
        ("Flutter SDK is newer than the tested version", YELLOW, true)
    }
}

fn prereqs() -> Vec<(String, bool, String)> {
    let h = home();
    let exists = |p: &str| Path::new(p).exists();
    let pod = ["/opt/homebrew/bin/pod", "/usr/local/bin/pod", "/usr/bin/pod"].iter().any(|p| exists(p)) || h.join(".gem/bin/pod").exists();
    let android = std::env::var("ANDROID_HOME").map(|p| Path::new(&p).exists()).unwrap_or(false) || h.join("Library/Android/sdk").exists();
    vec![
        ("Git".into(), exists("/usr/bin/git") && (exists("/Library/Developer/CommandLineTools") || exists("/Applications/Xcode.app")), "Flutter needs Git, which comes with the Xcode command-line tools.".into()),
        ("Xcode".into(), exists("/Applications/Xcode.app"), "Needed for iOS and macOS devices. Download Xcode: https://developer.apple.com/xcode".into()),
        ("CocoaPods".into(), pod, "CocoaPods is required for running apps on iOS and macOS devices.".into()),
        ("Android SDK".into(), android, "Needed for Android devices and emulators (Android Studio installs it).".into()),
        ("Google Chrome".into(), exists("/Applications/Google Chrome.app"), "Needed to run the web version.".into()),
    ]
}

#[derive(Clone, Default, Debug)]
pub struct XcodeInfo {
    pub checked: bool,
    pub installed: bool,
    pub version: String,
    /// Version of Xcode's iOS Simulator SDK (e.g. 26.5): the iOS platform Xcode builds for.
    pub sim_sdk: String,
    /// iOS simulator runtimes that are installed and available.
    pub runtimes: Vec<String>,
}

impl XcodeInfo {
    /// Xcode can't build for iOS when no installed runtime matches its iOS SDK
    /// ("iOS 26.5 is not installed. Please download and install the platform from Xcode > Settings > Components").
    pub fn missing_ios(&self) -> bool {
        self.installed && !self.sim_sdk.is_empty() && !self.runtimes.iter().any(|v| *v == self.sim_sdk)
    }
}

/// The original's runtime pattern (text at 0x3d76c90):
/// `com\.apple\.CoreSimulator\.SimRuntime\.([A-Za-z]+)-(\d+(?:-\d+)*)`. Gives ("iOS", "26.2") for
/// `com.apple.CoreSimulator.SimRuntime.iOS-26-2`.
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

/// iOS simulators from `xcrun simctl list devices available -j` (the original runs `xcrun` + `simctl`, texts at
/// 0x3e66610 and 0x42414b0, and reads the "Booted" state, 0x4235900).
pub fn list_sims() -> Vec<Sim> {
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

/// The original's `_defaultIosSimulator`: an already booted iPhone first, then an iPhone whose name matches
/// `^iPhone \d+ Pro$` (text at 0x3c85040), then any iPhone; the newest iOS runtime wins, preferring the one
/// Xcode builds for. None gives "No iPhone simulator found. Add one in Xcode, or check that Xcode is installed."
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

/// The Android SDK as the original finds it: `ANDROID_HOME` (0x3d15c30), then `ANDROID_SDK_ROOT` (0x417a1f0),
/// then Android Studio's default folder (estimated: not in the original's text).
pub fn android_sdk() -> Option<PathBuf> {
    let home = std::env::var("HOME").unwrap_or_default();
    ["ANDROID_HOME", "ANDROID_SDK_ROOT"]
        .iter()
        .filter_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty()).map(PathBuf::from))
        .chain(std::iter::once(PathBuf::from(home).join("Library/Android/sdk")))
        .find(|p| p.is_dir())
}

/// The original's `formatAndroidEmulatorName` (name at 0x3d5d040): AVD folder names use underscores
/// ("Medium_Phone_API_36"), shown with spaces ("Medium Phone API 36"). The exact rule is estimated.
pub fn format_android_emulator_name(avd: &str) -> String {
    avd.replace('_', " ").trim().to_string()
}

/// `adb devices` serials of running emulators: they start with "emulator-" (0x4229180).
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

/// `listAndroidEmulators` (0x41133d0): `<sdk>/emulator/emulator -list-avds` (0x422b400).
pub fn list_android_emulators(task: &Shared<Task>, ctx: &egui::Context) {
    *task.lock().unwrap() = Task { running: true, ..Default::default() };
    let (task, ctx) = (task.clone(), ctx.clone());
    std::thread::spawn(move || {
        let emu = android_sdk().map(|s| s.join("emulator/emulator")).filter(|e| e.exists());
        let t = match emu {
            None => Task { running: false, lines: vec!["The Android SDK emulator was not found.".into()], code: Some(1) },
            Some(e) => match Command::new(e).arg("-list-avds").output() {
                Ok(o) if o.status.success() => Task {
                    running: false,
                    lines: String::from_utf8_lossy(&o.stdout).lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty() && !l.starts_with("INFO")).collect(),
                    code: Some(0),
                },
                _ => Task { running: false, lines: vec!["The Android SDK emulator was not found.".into()], code: Some(1) },
            },
        };
        *task.lock().unwrap() = t;
        ctx.request_repaint();
    });
}

/// `startAndroidEmulator` (0x428a6a0, "Start Android Emulator" 0x3d487a0): `emulator -avd <name>`, then wait for its
/// "emulator-" serial in `adb devices` (up to 90 s, estimated).
pub fn start_android_emulator(task: &Shared<Task>, ctx: &egui::Context, avd: String) {
    let shown = format_android_emulator_name(&avd);
    *task.lock().unwrap() = Task { running: true, lines: vec![format!("Starting {shown}...")], code: None };
    let (task, ctx) = (task.clone(), ctx.clone());
    std::thread::spawn(move || {
        let fail = |task: &Shared<Task>| {
            *task.lock().unwrap() = Task { running: false, lines: vec!["Could not start the Android Emulator.".into()], code: Some(1) };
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
                *task.lock().unwrap() = Task { running: false, lines: vec![format!("{shown} is running. Refresh devices to run on it.")], code: Some(0) };
                ctx.request_repaint();
                return;
            }
        }
        fail(&task);
    });
}

/// "Close emulator" (0x3f70740): `adb -s emulator-NNNN emu kill`; "Could not close the emulator." (0x411ca80).
fn close_android_emulator(task: &Shared<Task>, ctx: &egui::Context, serial: String) {
    *task.lock().unwrap() = Task { running: true, lines: vec![], code: None };
    let (task, ctx) = (task.clone(), ctx.clone());
    std::thread::spawn(move || {
        let ok = android_sdk()
            .and_then(|sdk| Command::new(sdk.join("platform-tools/adb")).args(["-s", &serial, "emu", "kill"]).output().ok())
            .map(|o| o.status.success())
            .unwrap_or(false);
        *task.lock().unwrap() = Task {
            running: false,
            lines: vec![if ok { format!("{serial} closed. Refresh devices to run on it.") } else { "Could not close the emulator.".into() }],
            code: Some(if ok { 0 } else { 1 }),
        };
        ctx.request_repaint();
    });
}

pub const NO_SIMULATOR: &str = "No iPhone simulator found. Add one in Xcode, or check that Xcode is installed.";

/// "Start iOS Simulator" (0x40e3bb0): boot the default simulator and show the Simulator app.
pub fn start_ios_simulator(task: &Shared<Task>, ctx: &egui::Context, sdk: String) {
    *task.lock().unwrap() = Task { running: true, lines: vec!["Launching iOS Simulator...".into()], code: None };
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
                push("Could not boot the iOS Simulator.".into(), Some(1));
                return;
            }
        }
        let _ = Command::new("open").arg("-a").arg("Simulator").spawn();
        push(format!("{} is running. Refresh devices to run on it.", sim.name), Some(0));
    });
}

/// "Shut down simulator" (0x3c624c0) for every booted iOS simulator.
fn shutdown_ios_simulators(task: &Shared<Task>, ctx: &egui::Context) {
    *task.lock().unwrap() = Task { running: true, lines: vec![], code: None };
    let (task, ctx) = (task.clone(), ctx.clone());
    std::thread::spawn(move || {
        let mut code = 0;
        let mut lines = vec![];
        for s in list_sims().into_iter().filter(|s| s.booted) {
            let ok = Command::new("/usr/bin/xcrun").args(["simctl", "shutdown", &s.udid]).output().map(|o| o.status.success()).unwrap_or(false);
            lines.push(if ok { format!("{} shut down", s.name) } else { "Could not shut down the simulator.".to_string() });
            if !ok {
                code = 1;
            }
        }
        if lines.is_empty() {
            lines.push("No simulator is running.".into());
        }
        *task.lock().unwrap() = Task { running: false, lines, code: Some(code) };
        ctx.request_repaint();
    });
}

pub fn check_xcode() -> XcodeInfo {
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
    /// Start the last run again (export, then run).
    Retry,
    /// flutter clean and the CocoaPods files, then the last run again.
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

/// Known Flutter / Xcode / Android problems in a run's log, explained in plain words with fixes.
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
            title: format!("The iOS {ver} platform isn't installed in Xcode"),
            detail: format!(
                "{} builds for iOS {ver}, but that platform isn't installed (installed: {}). Install it once and iOS runs will work. It is a large download.",
                if xc.version.is_empty() { "Xcode".into() } else { xc.version.clone() },
                if xc.runtimes.is_empty() { "none".into() } else { xc.runtimes.join(", ") }
            ),
            fixes: vec![
                ("⬇ Install iOS platform".into(), Fix::InstallIosPlatform),
                ("Open Xcode (Settings › Components)".into(), Fix::OpenXcode),
            ],
        });
    } else if has("No Xcode build settings have been found") {
        v.push(Issue {
            title: "Xcode couldn't read the iOS project".into(),
            detail: "Clean the build and run again: that fixes most of these. If it comes back, open the project in Xcode: it shows the exact problem (missing platform, licence or signing).".into(),
            fixes: vec![("🧹 Clean and run again".into(), Fix::CleanRun), ("Open in Xcode".into(), Fix::OpenXcode), ("Run Flutter Doctor".into(), Fix::Doctor)],
        });
    }
    if has("agreed to the Xcode license") || has("Xcode license") {
        v.push(Issue {
            title: "The Xcode licence hasn't been accepted".into(),
            detail: "Accept it once in Terminal with the command below (it asks for your Mac password).".into(),
            fixes: vec![("Copy: sudo xcodebuild -license accept".into(), Fix::Copy("sudo xcodebuild -license accept".into()))],
        });
    }
    if has("requires a development team") || has("No profiles for") || has("Signing for \"Runner\"") || has("No valid code signing") {
        v.push(Issue {
            title: "iOS signing needs your Apple team".into(),
            detail: "Running on a real iPhone needs a signing team. In Xcode, select Runner › Signing & Capabilities and choose your team.".into(),
            fixes: vec![("Open in Xcode".into(), Fix::OpenXcode)],
        });
    }
    if has("CocoaPods not installed") || has("pod: command not found") || has("CocoaPods not found") {
        v.push(Issue {
            title: "CocoaPods is missing".into(),
            detail: "CocoaPods is required for running apps on iOS and macOS devices. Install it with Homebrew.".into(),
            fixes: vec![("Copy: brew install cocoapods".into(), Fix::Copy("brew install cocoapods".into()))],
        });
    }
    if has("CocoaPods's specs repository is too out-of-date") {
        v.push(Issue {
            title: "CocoaPods needs an update of its package list".into(),
            detail: "Run the command below in Terminal, then run again.".into(),
            fixes: vec![("Copy: pod repo update".into(), Fix::Copy("pod repo update".into()))],
        });
    }
    if has("Unable to boot") || has("Unable to launch") && has("Simulator") {
        v.push(Issue { title: "The simulator didn't start".into(), detail: "Open the Simulator app, wait for the phone to start, then run again.".into(), fixes: vec![("Open Simulator".into(), Fix::OpenSimulator)] });
    }
    if has("Android license status unknown") || has("android-licenses") {
        v.push(Issue {
            title: "Android licences aren't accepted".into(),
            detail: "Accept them once in Terminal.".into(),
            fixes: vec![("Copy: flutter doctor --android-licenses".into(), Fix::Copy("flutter doctor --android-licenses".into()))],
        });
    }
    if has("No supported devices found with name or id matching") || has("No devices found with name or id matching") || has("is not connected") {
        v.push(Issue {
            title: "This device isn't available anymore".into(),
            detail: "It was turned off or disconnected since the list was made. Start it again (or reconnect it), refresh the devices, then run.".into(),
            fixes: vec![("⟳ Refresh devices".into(), Fix::RefreshDevices), ("Open Simulator".into(), Fix::OpenSimulator)],
        });
    }
    if has("Waiting for another flutter command to release the startup lock") {
        v.push(Issue {
            title: "Another Flutter command is still running".into(),
            detail: "Flutter runs one command at a time per SDK. This run waits for the other one (a run, Flutter Doctor or a terminal) to finish. Stop the other runs if it doesn't move.".into(),
            fixes: vec![("■ Stop all runs".into(), Fix::StopAll)],
        });
    }
    if has("Error running pod install") || has("pod install` failed") || has("CocoaPods could not find compatible versions") {
        v.push(Issue {
            title: "CocoaPods couldn't install the iOS libraries".into(),
            detail: "Cleaning the build makes CocoaPods start over, which usually fixes it. If it keeps failing, update its package list.".into(),
            fixes: vec![("🧹 Clean and run again".into(), Fix::CleanRun), ("Copy: pod repo update".into(), Fix::Copy("pod repo update".into()))],
        });
    }
    if has("Unicode Normalization not appropriate for ASCII-8BIT") || has("requires your terminal to be using UTF-8") {
        v.push(Issue {
            title: "CocoaPods needed UTF-8 text".into(),
            detail: "Runs now always use UTF-8. Run again.".into(),
            fixes: vec![("↻ Try again".into(), Fix::Retry)],
        });
    }
    if has("Unsupported class file major version") || has("requires Java") || has("Could not determine java version") || has("Unable to locate a Java Runtime") {
        v.push(Issue {
            title: "Android builds need a newer Java".into(),
            detail: "Point Flutter at the Java that comes with Android Studio (copy the command below, run it in Terminal), then run again.".into(),
            fixes: vec![
                ("Copy: flutter config --jdk-dir …".into(), Fix::Copy("flutter config --jdk-dir \"/Applications/Android Studio.app/Contents/jbr/Contents/Home\"".into())),
                ("Run Flutter Doctor".into(), Fix::Doctor),
            ],
        });
    }
    // A package made for an older Android Gradle Plugin: "Namespace not specified. Specify a namespace in the module's
    // build file: …/.pub-cache/hosted/pub.dev/record-4.4.4/android/build.gradle" (VocoStar's custom code).
    let namespace = lines.iter().find(|l| l.contains("Namespace not specified"));
    if let Some(line) = namespace {
        let package = line.split("pub.dev/").nth(1).and_then(|rest| rest.split('/').next())
            .map(|folder| folder.rsplit_once('-').map(|(name, version)| format!("{name} {version}")).unwrap_or_else(|| folder.to_string()));
        let package = package.unwrap_or_else(|| "A package".into());
        v.push(Issue {
            title: format!("{package} is too old for this Android build"),
            detail: format!("{package} declares no namespace, which the Android Gradle Plugin 8 requires. Export the code again and run: android/build.gradle.kts then gives such packages one, as FlutterFlow's build.gradle does. A newer version of the package (Custom Code › dependencies) fixes it too."),
            fixes: vec![("↻ Export and run again".into(), Fix::Retry)],
        });
    }
    if namespace.is_none() && (has("Gradle task assembleDebug failed") || has("Gradle build failed")) {
        v.push(Issue { title: "The Android build failed".into(), detail: "Flutter Doctor usually shows what's missing in the Android setup.".into(), fixes: vec![("Run Flutter Doctor".into(), Fix::Doctor)] });
    }
    if let Some(l) = lines.iter().find(|l| l.contains("lib/") && l.contains(".dart:") && l.contains("Error")) {
        v.push(Issue {
            title: "The generated code has an error".into(),
            detail: format!("{l}\nThis is a problem in the exported code; please report it. Removing the widget or action named in the file usually avoids it."),
            fixes: vec![],
        });
    }
    if v.is_empty() && (has("Error launching application") || has("Could not build the application") || has("BUILD FAILED") || has("Error: Unable to") || has("Failed to build")) {
        v.push(Issue {
            title: "The app couldn't be built or started".into(),
            detail: "Most of the time an old build is in the way: clean it and run again. If that doesn't help, Flutter Doctor shows what's missing.".into(),
            fixes: vec![("🧹 Clean and run again".into(), Fix::CleanRun), ("↻ Try again".into(), Fix::Retry), ("Run Flutter Doctor".into(), Fix::Doctor)],
        });
    }
    if has("Developer Mode") && has("disabled") {
        v.push(Issue {
            title: "Developer Mode is off on the device".into(),
            detail: "On the iPhone: Settings › Privacy & Security › Developer Mode, turn it on and restart the phone.".into(),
            fixes: vec![],
        });
    }
    v
}

/// Open the exported project in Xcode as the original's `_openXcode` does: `ios/Runner.xcodeproj` (text at
/// 0x3f82d40; the original has no `.xcworkspace` text), with "Opening in Xcode..." (0x3d4d710) on screen.
pub fn open_in_xcode(dir: &Path, macos: bool) -> bool {
    let base = dir.join(if macos { "macos" } else { "ios" });
    for f in ["Runner.xcodeproj", "Runner.xcworkspace"] {
        if base.join(f).exists() {
            return Command::new("open").arg("-a").arg("Xcode").arg(base.join(f)).spawn().is_ok();
        }
    }
    false
}

fn apply_fix(lr: &mut LocalRun, ctx: &egui::Context, fix: &Fix, macos: bool) {
    match fix {
        Fix::InstallIosPlatform => {
            spawn_task(&lr.platform_task, ctx, PathBuf::from("/usr/bin/xcodebuild"), vec!["-downloadPlatform".into(), "iOS".into()], None, "/usr/bin:/bin:/usr/sbin:/sbin".into());
        }
        Fix::OpenXcode => {
            if !open_in_xcode(&lr.project_dir(), macos) {
                let _ = Command::new("open").arg("-a").arg("Xcode").spawn();
            }
        }
        Fix::OpenSimulator => {
            let _ = Command::new("open").arg("-a").arg("Simulator").spawn();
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
        Fix::Retry => lr.pending_run = Some(lr.last_targets.clone()),
        Fix::CleanRun => {
            lr.stop_all();
            start_clean(lr, ctx);
            lr.pending_run = Some(lr.last_targets.clone());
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
    egui::Frame::new().fill(Color32::from_rgb(0x2A, 0x1E, 0x14)).stroke(Stroke::new(1.0, YELLOW)).corner_radius(10).inner_margin(egui::Margin::same(12)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(format!("⚠  {}", issue.title)).strong().size(14.5).color(YELLOW));
        ui.label(RichText::new(&issue.detail).color(TEXT));
        if !issue.fixes.is_empty() {
            ui.horizontal_wrapped(|ui| {
                for (label, fix) in &issue.fixes {
                    let primary = matches!(fix, Fix::InstallIosPlatform | Fix::CleanRun | Fix::Retry | Fix::RefreshDevices);
                    let b = if primary { egui::Button::new(RichText::new(label).color(Color32::WHITE)).fill(ACCENT) } else { egui::Button::new(label.as_str()) };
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
                    ui.label(RichText::new("Installing the iOS platform with Xcode… this can take a while.").color(MUTED));
                });
            }
            if !lines.is_empty() {
                task_log(ui, "platform_log", &lines, 120.0);
            }
            if code == Some(0) {
                ui.label(RichText::new("✔ iOS platform installed. Run again.").color(GREEN));
            }
        }
    });
    ui.add_space(6.0);
}

/// The known IDEs installed: their application on macOS, their command in the PATH elsewhere (fullapp_platform::open_with).
fn detect_ides() -> Vec<(String, PathBuf)> {
    fullapp_platform::open_with::installed(fullapp_platform::open_with::Os::current(), &home(), &fullapp_platform::open_with::which)
}

fn path_env(sdk: &Path) -> String {
    let h = home();
    let android = android_sdk().unwrap_or_else(|| h.join("Library/Android/sdk"));
    let mut dirs = vec![sdk.join("bin")];
    dirs.extend(fullapp_platform::tools::path_dirs());
    dirs.extend(["/opt/homebrew/bin", "/opt/homebrew/sbin", "/usr/local/bin", "/opt/homebrew/opt/ruby/bin", "/usr/local/opt/ruby/bin"].map(PathBuf::from));
    dirs.extend([h.join(".rbenv/shims"), h.join(".gem/bin")]);
    dirs.extend(fullapp_platform::tools::usual_dirs());
    dirs.extend([android.join("platform-tools"), android.join("emulator"), h.join(".pub-cache/bin")]);
    fullapp_platform::tools::join_unique(dirs).to_string_lossy().into_owned()
}

/// The environment every Flutter command gets: the PATH above, UTF-8 (CocoaPods refuses to run without it,
/// "Unicode Normalization not appropriate for ASCII-8BIT"), and the Android SDK when it is found.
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

    /// The Flutter SDK Local Run builds with, as the person set it up: the custom folder of Setup until the SDKs are
    /// detected again, else the one of its list (the custom folder first: `refresh_detection`). None before any setup:
    /// the custom code's check and the agent then take the one found on this computer
    /// (`ai_builder::detected_flutter`).
    pub fn chosen_sdk(&self) -> Option<Sdk> {
        let custom = Path::new(self.custom_sdk.trim());
        if !self.detected && !self.custom_sdk.trim().is_empty() && custom.join("bin/flutter").exists() {
            let version = sdk_version(custom).unwrap_or_else(|| "unknown".into());
            return Some(Sdk { path: custom.to_path_buf(), version, source: "Custom path".into() });
        }
        self.current_sdk().cloned()
    }

    fn flutter(&self) -> Option<PathBuf> {
        self.current_sdk().map(|s| s.path.join("bin/flutter"))
    }

    pub fn refresh_detection(&mut self) {
        self.sdks = detect_sdks(&self.custom_sdk);
        // the custom folder the person chose, else the version generated code targets, then the newest
        self.sdk = self
            .sdks
            .iter()
            .position(|s| s.source == "Custom path")
            .or_else(|| self.sdks.iter().position(|s| s.version == REQUIRED_FLUTTER))
            .or_else(|| (0..self.sdks.len()).max_by_key(|i| parse_ver(&self.sdks[*i].version)))
            .unwrap_or(0);
        self.prereqs = prereqs();
        let xc = self.xcode.clone();
        std::thread::spawn(move || *xc.lock().unwrap() = check_xcode());
        self.ides = detect_ides();
        if self.ide.is_empty() {
            self.ide = self.ides.first().map(|i| i.0.clone()).unwrap_or_default();
        }
        self.detected = true;
    }

    pub fn project_dir(&self) -> PathBuf {
        PathBuf::from(&self.export_dir)
    }

    /// Test scene: sample devices and a run that failed the way it does when the iOS platform is missing.
    pub fn demo_run(&mut self) {
        let dev = |id: &str, name: &str, platform: &str, emulator: bool| FDevice { id: id.into(), name: name.into(), platform: platform.into(), detail: platform.into(), emulator, supported: true };
        self.devices = vec![
            dev("D48ABBC7-A752-42AA-AA93-EFE44268DD5C", "iPhone 16e", "ios", true),
            dev("macos", "macOS", "darwin", false),
            dev("chrome", "Chrome", "web-javascript", false),
        ];
        self.devices.push(FDevice { id: "emulator-5554".into(), name: "sdk gphone16k arm64".into(), platform: "android-arm64".into(), detail: "android-arm64".into(), emulator: true, supported: true });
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

// ---------------------------------------------------------------- running commands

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
            task.lock().unwrap().lines.push(format!("Could not start: {e}"));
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

/// FNV-1a over the Podfile's bytes, as hex (the original's hash function isn't readable; estimated).
pub fn podfile_hash(bytes: &[u8]) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

/// Write the generated files; files changed since FullApp last wrote them are kept (see codegen::write_generated)
/// and reported at the next Code Export: "[CLI ERROR] …" for generated code (codegen::hand_edit_errors), "[CLI WARN]
/// Kept your changes in …" for the others.
fn write_files(dir: &Path, files: &[crate::export::codegen::CodeFile], project: &crate::core::model::Project) -> std::io::Result<usize> {
    let errors = crate::editor::code::file_editor::project_errors(project);
    if !errors.is_empty() { return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, errors.join("\n"))); }
    let images = crate::render::media::export_files(project)?;
    let export_files = crate::editor::code::file_editor::for_export(project, dir, files);
    crate::editor::code::file_editor::validate_export(&export_files)?;
    let (n, mut kept) = crate::export::codegen::write_generated(dir, &export_files)?;
    let bytes: Vec<_> = images.iter().map(|(p,b)| (p.as_str(),b.as_slice())).collect();
    let (_,image_kept) = crate::export::codegen::write_generated_bytes(dir,&bytes)?;
    kept.extend(image_kept);
    KEPT.lock().unwrap().extend(kept);
    Ok(n+images.len())
}

/// Files kept by the last writes, waiting to be logged.
static KEPT: Mutex<Vec<String>> = Mutex::new(Vec::new());

pub fn take_kept() -> Vec<String> {
    std::mem::take(&mut *KEPT.lock().unwrap())
}

/// The state model: app state and page state fields with their types (a change needs a full restart).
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

/// Local Run's export step, as its button starts it (tests of other modules).
#[cfg(test)]
pub fn start_export_for_test(local: &mut LocalRun, editor: &mut Editor, ctx: &egui::Context) {
    start_export(local, editor, ctx);
}

/// Said after the custom code's errors, when Local Run stops on them.
pub const CUSTOM_CODE_ERRORS: &str = "[CLI ERROR] The custom code doesn't compile: fix it first (Custom Code shows each error at its line).";

/// Code Export: create the Flutter project once (flutter create), write the generated code,
/// format it (optional), fetch packages and point VS Code at the chosen SDK.
fn start_export(local: &mut LocalRun, editor: &mut Editor, ctx: &egui::Context) {
    // Custom code Dart's analyzer already found wrong (crate::editor::code::check): stop now, before minutes of build.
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
    let flutter = sdk.path.join("bin/flutter");
    let dart = sdk.path.join("bin/dart");
    let dir = lr.project_dir();
    let files = crate::export::codegen::all_files(&editor.project);
    let project = editor.project.clone();
    let platforms = crate::setting::platform_settings::enabled(&project);
    if platforms.is_empty() {
        lr.export_task.lock().unwrap().lines.push("[CLI ERROR] Enable at least one platform in Settings > Platforms.".into());
        return;
    }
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
        // The custom code checked by Dart's analyzer first; not run again when it didn't change since its last check.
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
            // the template's sample test refers to the counter app; the generated app replaces it
            let _ = std::fs::remove_file(dir.join("test/widget_test.dart"));
            match write_files(&dir, &files, &project) {
                Ok(n) => {
                    say(format!("Wrote {n} generated files"));
                    let kept_exports = take_kept();
                    let preserved = crate::editor::code::file_editor::preserve_kept(&dir, &kept_exports);
                    // Generated code changed by hand is an error (the file is kept, never overwritten); a changed
                    // platform file or image stays a notice (codegen::hand_edit_errors).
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
                        Ok(kept) => for file in kept { say(format!("[CLI WARN] Kept your changes in {file}")); },
                        Err(error) => { say(format!("[CLI ERROR] Platform configuration failed: {error}")); code = 1; }
                    }
                    if let Err(error)=crate::editor::code::file_editor::restore_kept(preserved).and_then(|_|crate::editor::code::file_editor::finish_export(&project,&dir,&kept_exports)) {say(format!("[CLI ERROR] Could not finalize platform files: {error}"));code=1;}
                }
                Err(e) => {
                    say(format!("Failed to export code: {e}"));
                    code = 1;
                }
            }
            // .ff_podfile_lock_hash (0x3fa4250, next to "Podfile.lock" 0x3fbc830): when the Podfile changed since
            // the last export, CocoaPods starts over instead of failing on an old Podfile.lock.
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
        // Formatting doesn't hold up the run: the original formats in the background and only warns when it
        // fails ("[CLI WARN] Background formatting failed: " 0x427e200, "...error: " 0x4028ed0).
        if code == 0 && format {
            let ft: Shared<Task> = Default::default();
            // The files still as FullApp wrote them: once formatted, they stay the builder's (codegen::record_formatted).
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

/// The output of a small system query, trimmed; empty when the tool is missing (not every platform has it).
fn command_text(command: &str, args: &[&str]) -> String {
    Command::new(command).args(args).output().ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

/// The run menu's right column (the original shows the device's OS or browser version beside its name).
fn device_detail(platform: &str) -> String {
    if platform.contains("darwin") {
        let version = command_text("sw_vers", &["-productVersion"]);
        let kernel = command_text("uname", &["-r"]);
        if version.is_empty() { return platform.into(); }
        return format!("macOS {version}{} {platform}", if kernel.is_empty() { String::new() } else { format!(" {kernel}") });
    }
    if platform.contains("web") {
        let version = command_text("defaults", &["read", "/Applications/Google Chrome.app/Contents/Info.plist", "CFBundleShortVersionString"]);
        if !version.is_empty() { return format!("Google Chrome {version}"); }
    }
    platform.into()
}

fn parse_devices(lines: &[String]) -> Vec<FDevice> {
    let text = lines.iter().filter(|l| !l.starts_with("$ ")).cloned().collect::<Vec<_>>().join("\n");
    // warnings before the JSON can hold brackets too ("[!]"): the list starts at a line beginning with '['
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
    // A web device builds as Platforms › Advanced Web Settings asks (Use WASM: --wasm).
    args.extend(extra.iter().map(|a| a.to_string()));
    if lr.brightness > 0 {
        // The define the exported app reads (crate::export::codegen::Names::brightness_define).
        args.push(format!("--dart-define={}={}", crate::export::codegen::Names::STANDARD.brightness_define, BRIGHTNESS[lr.brightness].to_lowercase()));
    }
    let log: Shared<Vec<String>> = Arc::new(Mutex::new(vec![format!("[CLI INFO] Code exported to {}", dir.display()), format!("$ flutter {}", args.join(" "))]));
    let status: Shared<String> = Arc::new(Mutex::new("Building".into()));
    let mut cmd = Command::new(sdk.path.join("bin/flutter"));
    cmd.args(&args).current_dir(&dir).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    tool_env(&mut cmd, &path_env(&sdk.path));
    let session = match cmd.spawn() {
        Err(e) => {
            log.lock().unwrap().push(format!("[CLI ERROR] Failed to run app: {e}"));
            *status.lock().unwrap() = "Failed".into();
            Session { device: dev, child: Arc::new(Mutex::new(None)), stdin: Arc::new(Mutex::new(None)), log, status, scanned: 0, started: std::time::Instant::now(), kill_at: Default::default() }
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
                    // each successful reload or restart is a new generation of the app, as the original logs it:
                    // "Hot reload completed (generation=" (0x4299590), "Hot restart completed (generation=" (0x3d418c0)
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
            Session { device: dev, child, stdin: Arc::new(Mutex::new(stdin)), log, status, scanned: 0, started: std::time::Instant::now(), kill_at: Default::default() }
        }
    };
    lr.sessions.push(session);
    lr.log_view = Some(lr.sessions.len() - 1);
}

/// flutter clean, then the CocoaPods files (they are made again by the next iOS or macOS build).
fn start_clean(lr: &mut LocalRun, ctx: &egui::Context) {
    let Some(sdk) = lr.current_sdk().cloned() else { return };
    let dir = lr.project_dir();
    let task = lr.clean_task.clone();
    *task.lock().unwrap() = Task { running: true, lines: vec!["Cleaning the build (flutter clean and CocoaPods files)...".into()], code: None };
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let code = if dir.join("pubspec.yaml").exists() { run_into(&task, &ctx, &sdk.path.join("bin/flutter"), &["clean".into()], Some(&dir), &path_env(&sdk.path)) } else { 0 };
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

/// Auto hot reload: "Local Run will automatically trigger a hot reload whenever you make changes to the
/// project". Auto hot restart (off by default): "automatically perform a full restart (including pub
/// get) when it detects runtime errors that hot reload can't fix, such as new dependencies added or new
/// state model fields".
/// Work that runs every frame while Local Run is in use (setup window, panel or runs): device list, queued
/// runs, forced stops and runs waiting for their export.
fn housekeeping(local: &mut LocalRun, editor: &mut Editor, ctx: &egui::Context) {
    // parse the device list once its command finishes
    {
        let t = local.devices_task.lock().unwrap();
        if !t.running && t.code.is_some() && local.parsed_devices_at != t.lines.len() {
            let devices = parse_devices(&t.lines);
            let n = t.lines.len();
            drop(t);
            local.devices = devices;
            local.parsed_devices_at = n;
            if local.selected.is_empty() {
                if let Some(d) = local.devices.iter().find(|d| d.supported && d.platform.contains("darwin")).or(local.devices.iter().find(|d| d.supported)) {
                    local.selected.insert(d.id.clone());
                }
            }
        }
    }
    // Try again / Clean and run again: start once the clean and the export are done
    if local.pending_run.is_some() && !local.clean_task.lock().unwrap().running && !local.export_task.lock().unwrap().running && !local.run_after_export {
        let t = local.pending_run.take().unwrap_or_default();
        start_run(local, editor, ctx, t);
    }
    // a stopped run that didn't quit: end it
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
    // a run waiting for the export to finish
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
    if local.open || local.panel || !local.sessions.is_empty() || local.pending_run.is_some() || local.run_after_export {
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
    // a reload the running app rejected: restart it, when allowed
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
    // "[CLI INFO] Hot reload already in progress, skipping" (0x3e3f740): wait for the reload that's running;
    // the change is picked up on a later check because the exported hash isn't updated yet.
    let busy: Vec<Shared<Vec<String>>> = local.sessions.iter().filter(|s| matches!(s.status.lock().unwrap().as_str(), "Reloading" | "Restarting")).map(|s| s.log.clone()).collect();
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
    // full restart, with pub get first when packages changed
    let Some(sdk) = local.current_sdk().cloned() else { return };
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        for (_, log) in &running {
            log.lock().unwrap().push("[AUTO-RELOAD] New packages or state fields: full restart (including pub get)".into());
        }
        if new_deps {
            let t: Shared<Task> = Default::default();
            let code = run_into(&t, &ctx, &sdk.path.join("bin/flutter"), &["pub".into(), "get".into()], Some(&dir), &path_env(&sdk.path));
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

/// Download a Flutter SDK the way the original does, into FullApp's own folder.
fn start_download(lr: &mut LocalRun, ctx: &egui::Context) {
    let version = lr.download_version.trim().to_string();
    let url = sdk_archive_url(&version);
    let dest = managed_sdk_dir().join(format!("flutter_{version}"));
    let task = lr.download_task.clone();
    *task.lock().unwrap() = Task { running: true, ..Default::default() };
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let path = format!("/usr/bin:/bin:/usr/sbin:/sbin:{}", std::env::var("PATH").unwrap_or_default());
        let _ = std::fs::create_dir_all(&dest);
        let zip = dest.join("flutter.zip");
        task.lock().unwrap().lines.push(format!("Downloading {url}"));
        let mut code = run_into(&task, &ctx, Path::new("/usr/bin/curl"), &["-fL".into(), "--progress-bar".into(), "-o".into(), zip.display().to_string(), url.clone()], None, &path);
        if code != 0 {
            task.lock().unwrap().lines.push(format!("Flutter SDK download failed ({code}). Check the version number and your connection."));
        } else {
            task.lock().unwrap().lines.push("Preparing the Flutter SDK".into());
            code = run_into(&task, &ctx, Path::new("/usr/bin/ditto"), &["-x".into(), "-k".into(), zip.display().to_string(), dest.display().to_string()], None, &path);
            let _ = std::fs::write(&zip, b"");
            if code == 0 && !dest.join("flutter/bin/flutter").exists() {
                task.lock().unwrap().lines.push("Flutter SDK archive is missing bin/flutter".into());
                code = 1;
            }
            if code == 0 {
                let fl = dest.join("flutter/bin/flutter");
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

// ---------------------------------------------------------------- window

fn pill(ui: &mut Ui, text: &str, col: Color32) {
    egui::Frame::new().fill(col.gamma_multiply(0.15)).stroke(Stroke::new(1.0, col)).corner_radius(10).inner_margin(egui::Margin::symmetric(8, 2)).show(ui, |ui| {
        ui.label(RichText::new(text).size(11.5).color(col));
    });
}

fn task_log(ui: &mut Ui, id: &str, lines: &[String], height: f32) {
    egui::Frame::new().fill(Color32::from_rgb(0x0B, 0x0C, 0x0E)).stroke(Stroke::new(1.0, BORDER)).corner_radius(8).inner_margin(egui::Margin::same(8)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        egui::ScrollArea::vertical().id_salt(id).max_height(height).stick_to_bottom(true).auto_shrink([false, true]).show(ui, |ui| {
            for l in lines {
                let col = if l.contains("[✓]") || l.contains("finished") {
                    GREEN
                } else if l.contains("[✗]") || l.to_lowercase().contains("error") || l.contains("failed") {
                    RED
                } else if l.contains("[!]") || l.contains("Warning") {
                    YELLOW
                } else if l.starts_with("$ ") {
                    ACCENT_HI
                } else {
                    Color32::from_rgb(0xC8, 0xCA, 0xD0)
                };
                ui.label(RichText::new(l).monospace().size(11.5).color(col));
            }
            if lines.is_empty() {
                ui.label(RichText::new("No output yet.").color(MUTED).size(12.0));
            }
        });
    });
}

fn status_color(s: &str) -> Color32 {
    match s {
        "Running" => GREEN,
        "Building" | "Reloading" | "Restarting" => YELLOW,
        "Failed" => RED,
        _ => MUTED,
    }
}

/// Local Run lives in one window of its own (a separate OS window, not inside the editor), with two tabs:
/// Run (devices, runs and logs) and Setup (Flutter SDK, Doctor, Code Export, IDE). The editor keeps only the
/// small controls in its top bar.
pub fn window(local: &mut LocalRun, editor: &mut Editor, ctx: &egui::Context) {
    // older entry points ask for the setup steps: open the window on its Setup tab
    if local.open {
        local.open = false;
        local.panel = true;
        local.tab = 1;
    }
    logs_window(local, editor, ctx);
    if !local.panel {
        return;
    }
    if !local.detected {
        local.refresh_detection();
    }
    ensure_folder(local, editor);
    let title = format!("Local Run — {}", editor.project.name);
    if local.embed {
        let mut open = true;
        egui::Window::new(RichText::new(format!("⚡ {title}")).strong())
            .id(egui::Id::new("local_run_embedded"))
            .open(&mut open)
            .fixed_size(vec2(760.0, 860.0))
            .collapsible(false)
            .frame(egui::Frame::window(&ctx.style()).fill(BG).stroke(Stroke::new(1.0, BORDER)).corner_radius(14).inner_margin(egui::Margin::same(12)))
            .show(ctx, |ui| contents(local, editor, ui));
        local.panel = open;
        return;
    }
    let builder = egui::ViewportBuilder::default().with_title(&title).with_inner_size([760.0, 900.0]).with_min_inner_size([520.0, 560.0]);
    ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("local_run_window"), builder, |vctx, class| {
        if class == egui::ViewportClass::Embedded {
            // this platform can't open another window: show it on top of the editor instead
            let mut open = true;
            egui::Window::new(RichText::new("⚡ Local Run").strong()).open(&mut open).fixed_size(vec2(760.0, 860.0)).show(vctx, |ui| contents(local, editor, ui));
            local.panel = open;
        } else {
            egui::CentralPanel::default().frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin::same(12))).show(vctx, |ui| contents(local, editor, ui));
            if vctx.input(|i| i.viewport().close_requested()) {
                local.panel = false;
            }
        }
    });
}

fn contents(local: &mut LocalRun, editor: &mut Editor, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    header_bar(local, editor, ui);
    ui.add_space(8.0);
    let ready = local.current_sdk().is_some();
    ui.horizontal(|ui| {
        for (i, name) in ["▶  Run", "⚙  Setup"].iter().enumerate() {
            let on = local.tab == i;
            let b = egui::Button::new(RichText::new(*name).strong().color(if on { Color32::WHITE } else { TEXT }))
                .fill(if on { ACCENT } else { PANEL2 })
                .stroke(Stroke::new(1.0, if on { ACCENT } else { BORDER }))
                .corner_radius(8.0)
                .min_size(vec2(110.0, 30.0));
            if ui.add(b).clicked() {
                local.tab = i;
            }
        }
        if !ready {
            ui.label(RichText::new("Finish the setup to run on devices").color(YELLOW).size(12.0));
        }
    });
    ui.add_space(6.0);
    if local.tab == 1 {
        setup_tab(local, editor, ui, &ctx);
    } else {
        panel(local, editor, ui);
    }
}

/// The setup steps, one after the other (the original's "Local Run setup", 0x41d9e60).
fn setup_tab(local: &mut LocalRun, editor: &mut Editor, ui: &mut Ui, ctx: &egui::Context) {
    if local.step > 3 {
        local.step = 0;
    }
    let done = step_done(local);
    ui.horizontal_wrapped(|ui| {
        for (i, s) in STEPS.iter().take(4).enumerate() {
            let on = local.step == i;
            let mark = if done[i] { "✔" } else { "○" };
            let b = egui::Button::new(RichText::new(format!("{mark} {}. {s}", i + 1)).size(12.5).color(if on { Color32::WHITE } else if done[i] { GREEN } else { TEXT }))
                .fill(if on { Color32::from_rgb(0x2A, 0x26, 0x55) } else { PANEL })
                .stroke(Stroke::new(1.0, if on { ACCENT_HI } else { BORDER }))
                .corner_radius(8.0)
                .min_size(vec2(0.0, 28.0));
            if ui.add(b).clicked() {
                local.step = i;
            }
            if i < 3 {
                ui.label(RichText::new("›").color(MUTED));
            }
        }
    });
    ui.separator();
    let h = ui.available_height() - 44.0;
    egui::ScrollArea::vertical().id_salt("lr_setup").max_height(h.max(200.0)).auto_shrink([false, false]).show(ui, |ui| match local.step {
        0 => setup_step(local, ui),
        1 => doctor_step(local, ui, ctx),
        2 => export_step(local, editor, ui, ctx),
        _ => ide_step(local, editor, ui),
    });
    ui.separator();
    ui.horizontal(|ui| {
        let step = local.step;
        if step > 0 && ui.button("‹ Back").clicked() {
            local.step -= 1;
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if step < 3 {
                if ui.add(egui::Button::new(RichText::new("Next ›").color(Color32::WHITE)).fill(ACCENT)).clicked() {
                    local.step += 1;
                }
            } else if ui.add_enabled(local.current_sdk().is_some(), egui::Button::new(RichText::new("Done: run on devices ▶").color(Color32::WHITE)).fill(ACCENT)).clicked() {
                local.tab = 0;
            }
        });
    });
}

/// Always-visible strip: SDK, project folder and quick access to Xcode, the IDE and Finder.
fn header_bar(local: &mut LocalRun, editor: &mut Editor, ui: &mut Ui) {
    let lr = &mut *local;
    let dir = lr.project_dir();
    let exported = dir.join("pubspec.yaml").exists();
    egui::Frame::new().fill(PANEL).stroke(Stroke::new(1.0, BORDER)).corner_radius(10).inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            match lr.current_sdk() {
                Some(s) => {
                    let (_, col, _) = version_status(&s.version);
                    pill(ui, &format!("Flutter {}", s.version), col);
                }
                None => pill(ui, "No Flutter SDK", RED),
            }
            let xc = lr.xcode.lock().unwrap().clone();
            if xc.checked {
                if !xc.installed {
                    pill(ui, "Xcode not installed", YELLOW);
                } else if xc.missing_ios() {
                    pill(ui, &format!("iOS {} platform missing", xc.sim_sdk), YELLOW);
                } else {
                    pill(ui, &format!("iOS {} ready", xc.sim_sdk), GREEN);
                }
            }
            ui.label(RichText::new(format!("📁 {}", dir.display())).color(MUTED).size(12.0)).on_hover_text("Project folder (Code Export)");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add_enabled(exported, egui::Button::new("📂 Finder")).on_hover_text("Access Exported Project").clicked() {
                    if let Err(e) = fullapp_platform::open_with::open_folder(&dir) { editor.toasts.push((e, editor.time + 3.0)); }
                }
                if !lr.ide.is_empty() && lr.ide != "Xcode" {
                    let app_path = lr.ides.iter().find(|i| i.0 == lr.ide).map(|i| i.1.clone());
                    if ui.add_enabled(exported && app_path.is_some(), egui::Button::new(format!("Open in {}", lr.ide))).clicked() {
                        if let Some(a) = app_path {
                            if let Err(e) = fullapp_platform::open_with::open_in_ide(&a.display().to_string(), &dir) { editor.toasts.push((e, editor.time + 3.0)); }
                        }
                    }
                }
                let xb = egui::Button::new(RichText::new("🔨 Open in Xcode").color(Color32::WHITE)).fill(Color32::from_rgb(0x1C, 0x6E, 0xD8));
                if ui
                    .add_enabled(exported && Path::new("/Applications/Xcode.app").exists(), xb)
                    .on_hover_text("Open ios/Runner.xcworkspace to set signing, see build errors or run from Xcode. Export the code first.")
                    .clicked()
                {
                    open_in_xcode(&dir, false);
                    lr.xcode_opened = Some(ui.input(|i| i.time));
                }
                if let Some(t) = lr.xcode_opened {
                    if ui.input(|i| i.time) - t < 3.0 {
                        ui.label(RichText::new("Opening in Xcode...").color(MUTED));
                        ui.ctx().request_repaint();
                    }
                }
            });
        });
    });
}

fn step_done(lr: &LocalRun) -> [bool; 5] {
    let ok = |t: &Shared<Task>| t.lock().unwrap().code == Some(0);
    [lr.current_sdk().is_some(), ok(&lr.doctor), ok(&lr.export_task), !lr.ide.is_empty() && lr.project_dir().join("pubspec.yaml").exists(), lr.running_count() > 0]
}

fn heading(ui: &mut Ui, title: &str, sub: &str) {
    ui.label(RichText::new(title).strong().size(18.0));
    ui.label(RichText::new(sub).color(MUTED));
    ui.add_space(8.0);
}

fn setup_step(local: &mut LocalRun, ui: &mut Ui) {
    heading(ui, "Set up the Flutter SDK", "Local Run needs the Flutter SDK. Choose which one to use; the generated code targets Flutter 3.47.8.");
    let lr = &mut *local;
    if lr.sdks.is_empty() {
        egui::Frame::new().fill(PANEL).stroke(Stroke::new(1.0, YELLOW)).corner_radius(10).inner_margin(egui::Margin::same(12)).show(ui, |ui| {
            ui.label(RichText::new("No Flutter SDK found").strong().color(YELLOW));
            ui.label("Flutter SDK is required to run apps. Download it, or enter the folder where it is installed below.");
            if ui.link("flutter.dev — install Flutter").clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab("https://docs.flutter.dev/get-started/install/macos"));
            }
        });
    }
    let mut pick = None;
    for (i, s) in lr.sdks.iter().enumerate() {
        let (label, col, _) = version_status(&s.version);
        let on = lr.sdk == i;
        egui::Frame::new().fill(PANEL).stroke(Stroke::new(if on { 2.0 } else { 1.0 }, if on { ACCENT_HI } else { BORDER })).corner_radius(10).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                if ui.radio(on, "").clicked() {
                    pick = Some(i);
                }
                ui.label(RichText::new(format!("Flutter {}", s.version)).strong().size(15.0));
                pill(ui, label, col);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Copy path").on_hover_text("Flutter SDK path copied!").clicked() {
                        ui.ctx().copy_text(s.path.display().to_string());
                    }
                });
            });
            ui.label(RichText::new(format!("{}  ·  {}", s.source, s.path.display())).color(MUTED).size(12.0));
        });
        ui.add_space(4.0);
    }
    if let Some(i) = pick {
        lr.sdk = i;
    }
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label("Custom Flutter SDK folder");
        ui.add(egui::TextEdit::singleline(&mut lr.custom_sdk).hint_text("/path/to/flutter").desired_width(300.0));
        if ui.button("Browse…").clicked() {
            if let Some(d) = crate::studio::file_dialog::FileDialog::new().set_title("Choose the Flutter SDK folder").pick_folder() {
                lr.custom_sdk = d.display().to_string();
                lr.refresh_detection();
            }
        }
        if ui.button("⟳ Detect again").clicked() {
            lr.refresh_detection();
        }
    });
    ui.add_space(12.0);
    ui.label(RichText::new("Prerequisites").strong().size(15.0));
    let git_ok = lr.prereqs.first().map(|p| p.1).unwrap_or(false);
    for (name, ok, help) in &lr.prereqs {
        ui.horizontal(|ui| {
            ui.label(RichText::new(if *ok { "✔" } else { "✗" }).color(if *ok { GREEN } else { YELLOW }).strong());
            ui.label(RichText::new(name).strong());
            ui.label(RichText::new(help).color(MUTED).size(12.0));
        });
    }
    ui.add_space(12.0);
    ui.label(RichText::new("Xcode and iOS").strong().size(15.0));
    let xc = lr.xcode.lock().unwrap().clone();
    if !xc.checked {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(RichText::new("Checking Xcode…").color(MUTED));
        });
    } else if !xc.installed {
        ui.label(RichText::new("Xcode isn't installed: iOS and macOS runs need it (Mac App Store).").color(YELLOW));
    } else {
        ui.label(RichText::new(format!("{}  ·  iOS SDK {}  ·  iOS simulators installed: {}", xc.version, xc.sim_sdk, if xc.runtimes.is_empty() { "none".into() } else { xc.runtimes.join(", ") })).color(MUTED).size(12.5));
        if xc.missing_ios() {
            let issue = diagnose(&["is not installed. Please download and install the platform".to_string()], &xc).remove(0);
            let ctx2 = ui.ctx().clone();
            issue_card(lr, ui, &ctx2, &issue, false);
        } else {
            ui.label(RichText::new(format!("✔ iOS {} platform installed", xc.sim_sdk)).color(GREEN));
        }
    }
    ui.add_space(12.0);
    ui.label(RichText::new("Download a Flutter SDK").strong().size(15.0));
    ui.label(RichText::new(format!("Get the version the generated code targets ({REQUIRED_FLUTTER}) or another stable version. It is kept in {}.", managed_sdk_dir().display())).color(MUTED).size(12.0));
    let (dl_running, dl_lines, dl_code) = {
        let t = lr.download_task.lock().unwrap();
        (t.running, t.lines.clone(), t.code)
    };
    ui.horizontal(|ui| {
        ui.label("Version");
        ui.add(egui::TextEdit::singleline(&mut lr.download_version).desired_width(90.0));
        let can = git_ok && !dl_running && !lr.download_version.trim().is_empty();
        if ui.add_enabled(can, egui::Button::new("⬇ Download Flutter SDK")).clicked() {
            start_download(lr, ui.ctx());
        }
        if dl_running {
            ui.spinner();
        }
    });
    if !git_ok {
        ui.label(RichText::new("Please check the above prerequisites to continue downloading the Flutter SDK.").color(YELLOW).size(12.0));
    }
    if !dl_lines.is_empty() {
        task_log(ui, "download_log", &dl_lines, 140.0);
    }
    if dl_code == Some(0) && !lr.sdks.iter().any(|s| s.source == "Downloaded by FullApp") {
        lr.refresh_detection();
    }
    ui.add_space(10.0);
    if lr.current_sdk().is_some() && ui.add(egui::Button::new(RichText::new("Next: Flutter Doctor →").color(Color32::WHITE)).fill(ACCENT)).clicked() {
        lr.step = 1;
    }
}

fn doctor_step(local: &mut LocalRun, ui: &mut Ui, ctx: &egui::Context) {
    heading(ui, "Flutter Doctor", "Flutter Doctor checks your Flutter installation and the tools it depends on.");
    let lr = &mut *local;
    let (running, lines, code) = {
        let t = lr.doctor.lock().unwrap();
        (t.running, t.lines.clone(), t.code)
    };
    ui.horizontal(|ui| {
        let label = if code.is_some() { "⟳ Run Flutter Doctor again" } else { "▶ Run Flutter Doctor" };
        if ui.add_enabled(!running && lr.flutter().is_some(), egui::Button::new(RichText::new(label).color(Color32::WHITE)).fill(ACCENT)).clicked() {
            if let (Some(f), Some(s)) = (lr.flutter(), lr.current_sdk()) {
                spawn_task(&lr.doctor, ctx, f, vec!["doctor".into(), "-v".into()], None, path_env(&s.path));
            }
        }
        if running {
            ui.spinner();
            ui.label(RichText::new("Checking…").color(MUTED));
        }
        if ui.add_enabled(!lines.is_empty(), egui::Button::new("Copy Flutter Doctor output")).clicked() {
            ui.ctx().copy_text(lines.join("\n"));
        }
    });
    ui.add_space(6.0);
    let summary: Vec<&String> = lines.iter().filter(|l| l.starts_with('[')).collect();
    if !summary.is_empty() {
        for l in summary {
            let col = if l.starts_with("[✓]") { GREEN } else if l.starts_with("[!]") { YELLOW } else if l.starts_with("[✗]") { RED } else { TEXT };
            ui.label(RichText::new(l).color(col));
        }
        ui.add_space(6.0);
    }
    task_log(ui, "doctor_log", &lines, 360.0);
    if code.is_some() && ui.add(egui::Button::new(RichText::new("Next: Code Export →").color(Color32::WHITE)).fill(ACCENT)).clicked() {
        lr.step = 2;
    }
}

fn export_step(local: &mut LocalRun, editor: &mut Editor, ui: &mut Ui, ctx: &egui::Context) {
    heading(ui, "Code Export", "Choose how Local Run exports your project code. The first export creates the Flutter project (iOS, Android, macOS and web).");
    {
        let lr = &mut *local;
        ui.horizontal(|ui| {
            ui.label("Project folder");
            ui.add(egui::TextEdit::singleline(&mut lr.export_dir).desired_width(420.0));
            if ui.button("Browse…").clicked() {
                if let Some(d) = crate::studio::file_dialog::FileDialog::new().set_title("Choose where Local Run exports the project").pick_folder() {
                    lr.export_dir = d.display().to_string();
                }
            }
        });
        ui.horizontal(|ui| {
            crate::editor::property::toggle(ui, &mut lr.format_code);
            ui.label("Format exported code");
            ui.label(RichText::new("Disabling code formatting improves code export speed which helps in faster iteration.").color(MUTED).size(12.0));
        });
    }
    ui.add_space(6.0);
    let (running, lines, code) = {
        let t = local.export_task.lock().unwrap();
        (t.running, t.lines.clone(), t.code)
    };
    ui.horizontal(|ui| {
        if ui.add_enabled(!running && local.current_sdk().is_some(), egui::Button::new(RichText::new("⬇ Export code").color(Color32::WHITE)).fill(ACCENT)).clicked() {
            start_export(local, editor, ctx);
        }
        if running {
            ui.spinner();
            ui.label(RichText::new("Exporting the generated code…").color(MUTED));
        }
        if ui.add_enabled(local.project_dir().exists(), egui::Button::new("📂 Access Exported Project")).clicked() {
            if let Err(e) = fullapp_platform::open_with::open_folder(&local.project_dir()) { editor.toast(e); }
        }
    });
    ui.add_space(6.0);
    task_log(ui, "export_log", &lines, 360.0);
    if code == Some(0) && ui.add(egui::Button::new(RichText::new("Next: Configure IDE →").color(Color32::WHITE)).fill(ACCENT)).clicked() {
        local.step = 3;
    }
}

fn ide_step(local: &mut LocalRun, editor: &mut Editor, ui: &mut Ui) {
    heading(
        ui,
        "Configure IDE",
        "Set an IDE to open and debug your project locally. Changes made in the IDE do not sync back and are overwritten when you edit the project here.",
    );
    let lr = &mut *local;
    let dir = lr.project_dir();
    let exported = dir.join("pubspec.yaml").exists();
    if !exported {
        ui.label(RichText::new("Export the code first (step 3).").color(YELLOW));
    }
    crate::editor::left::search_box(ui, &mut lr.ide_query, "Search IDEs");
    ui.add_space(4.0);
    ui.label(RichText::new("Installed IDEs").size(11.5).color(MUTED).strong());
    let q = lr.ide_query.to_lowercase();
    if lr.ides.is_empty() {
        ui.label(RichText::new(if fullapp_platform::open_with::Os::current() == fullapp_platform::open_with::Os::MacOs { "No known IDE found in Applications." } else { "No known IDE found in the PATH." }).color(MUTED));
    }
    let mut open_with: Option<PathBuf> = None;
    let mut failed: Option<String> = None;
    for (name, path) in lr.ides.clone() {
        if !q.is_empty() && !name.to_lowercase().contains(&q) {
            continue;
        }
        ui.horizontal(|ui| {
            if ui.radio(lr.ide == name, RichText::new(&name).strong()).clicked() {
                lr.ide = name.clone();
            }
            ui.label(RichText::new(path.display().to_string()).color(MUTED).size(11.5));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add_enabled(exported, egui::Button::new(format!("Open in {name}"))).clicked() {
                    lr.ide = name.clone();
                    open_with = Some(path.clone());
                }
            });
        });
    }
    ui.horizontal(|ui| {
        ui.label("Or enter a custom IDE name");
        ui.add(egui::TextEdit::singleline(&mut lr.custom_ide).hint_text("e.g. Nova").desired_width(180.0));
        if ui.add_enabled(exported && !lr.custom_ide.trim().is_empty(), egui::Button::new("Open")).clicked() {
            lr.ide = lr.custom_ide.trim().to_string();
            if let Err(e) = fullapp_platform::open_with::open_in_ide(lr.custom_ide.trim(), &dir) { failed = Some(e); }
        }
    });
    if let Some(app_path) = open_with {
        if app_path.ends_with("Xcode.app") {
            let ws = dir.join("ios/Runner.xcworkspace");
            if let Err(e) = fullapp_platform::open_with::open_folder(&if ws.exists() { ws } else { dir.join("ios") }) { failed = Some(e); }
        } else if let Err(e) = fullapp_platform::open_with::open_in_ide(&app_path.display().to_string(), &dir) {
            failed = Some(e);
        }
    }
    if let Some(e) = failed { editor.toasts.push((e, editor.time + 3.0)); }
    ui.add_space(8.0);
    if let Some(s) = lr.current_sdk() {
        ui.label(RichText::new(format!("Point your IDE at the Flutter SDK: {}  (written to .vscode/settings.json on export)", s.path.display())).color(MUTED).size(12.0));
    }
    ui.add_space(8.0);
    if ui.add(egui::Button::new(RichText::new("Next: Run on devices →").color(Color32::WHITE)).fill(ACCENT)).clicked() {
        lr.step = 4;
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

/// Where a run is: Export → Packages → Build → Running (read from its log).
/// The steps of a run, with the original's texts: "Exporting project..." (0x4000b80), "Running pub get"
/// (0x4253bb0), "Building the app" (0x405f3c0), installing, "Running on devices" (0x3d50ee0).
pub const PHASES: [(&str, &str); 5] = [
    ("Export", "Exporting project..."),
    ("Packages", "Running pub get"),
    ("Build", "Building the app"),
    ("Install", "Installing the app on the device"),
    ("Running", "Running on devices"),
];

/// Where a run is, read from its log the way the original does: each line lower-cased and matched against
/// "launching" (0x3d2c400), "building" (0x3f4bd50), "running gradle" (0x41dddc0), "running xcode build"
/// (0x42420e0) and "installing " (0x3df2ce0).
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

/// The tab text of a run's state; "Reloading your app" (0x3fcc090) and "Restarting..." (0x4241000) as in the original.
fn status_text(st: &str) -> &str {
    match st {
        "Reloading" => "Reloading your app",
        "Restarting" => "Restarting...",
        other => other,
    }
}

fn start_run(local: &mut LocalRun, editor: &mut Editor, ctx: &egui::Context, targets: Vec<String>) {
    local.last_targets = targets.clone();
    local.run_targets = targets;
    local.run_after_export = true;
    local.confirm_ios = false;
    start_export(local, editor, ctx);
}

fn run_step(local: &mut LocalRun, editor: &mut Editor, ui: &mut Ui, ctx: &egui::Context) {
    let xc = local.xcode.lock().unwrap().clone();
    let path = local.current_sdk().map(|s| path_env(&s.path));
    let (dev_running, emu_running, emu_lines) = {
        let d = local.devices_task.lock().unwrap();
        let e = local.emulators_task.lock().unwrap();
        (d.running, e.running, e.lines.clone())
    };
    // first visit: fetch devices on our own
    if local.devices.is_empty() && !dev_running && local.devices_task.lock().unwrap().code.is_none() {
        if let (Some(f), Some(p)) = (local.flutter(), path.clone()) {
            spawn_task(&local.devices_task, ctx, f, vec!["devices".into(), "--machine".into()], None, p);
        }
    }
    ui.horizontal(|ui| {
        ui.label(RichText::new("Run on devices").strong().size(18.0));
        if dev_running {
            ui.spinner();
            ui.label(RichText::new("Fetching devices...").color(MUTED));
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add_enabled(!dev_running && path.is_some(), egui::Button::new("⟳ Refresh devices")).clicked() {
                if let (Some(f), Some(p)) = (local.flutter(), path.clone()) {
                    spawn_task(&local.devices_task, ctx, f, vec!["devices".into(), "--machine".into()], None, p);
                }
            }
            ui.checkbox(&mut local.show_unavailable, "Show unavailable devices");
        });
    });
    ui.label(RichText::new("Choose the devices, run mode and brightness for this run. Can't find your device? Reconnect it or refresh the list.").color(MUTED));
    ui.add_space(6.0);

    // device cards grouped by platform
    let lr = &mut *local;
    let mut quick_run: Option<String> = None;
    let mut groups: Vec<(&'static str, &'static str, Vec<FDevice>)> = vec![];
    for d in lr.devices.clone() {
        if !d.supported && !lr.show_unavailable {
            continue;
        }
        let (icon, name) = platform_icon(&d.platform);
        match groups.iter_mut().find(|g| g.1 == name) {
            Some(g) => g.2.push(d),
            None => groups.push((icon, name, vec![d])),
        }
    }
    if groups.is_empty() && !dev_running {
        egui::Frame::new().fill(PANEL).stroke(Stroke::new(1.0, BORDER)).corner_radius(10).inner_margin(egui::Margin::same(12)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label("No devices found. Connect a device or start a simulator, then refresh.");
        });
    }
    for (icon, name, devs) in &groups {
        ui.label(RichText::new(format!("{icon}  {name}")).strong().color(MUTED));
        ui.horizontal_wrapped(|ui| {
            for d in devs {
                let on = lr.selected.contains(&d.id);
                let ios_blocked = d.platform.starts_with("ios") && xc.missing_ios();
                let fr = egui::Frame::new()
                    .fill(if on { Color32::from_rgb(0x22, 0x20, 0x3A) } else { PANEL })
                    .stroke(Stroke::new(if on { 2.0 } else { 1.0 }, if on { ACCENT_HI } else { BORDER }))
                    .corner_radius(10)
                    .inner_margin(egui::Margin::same(10))
                    .show(ui, |ui| ui.vertical(|ui| {
                        ui.set_width(230.0);
                        ui.horizontal(|ui| {
                            let mut c = on;
                            if ui.add_enabled(d.supported, egui::Checkbox::new(&mut c, "")).changed() {
                                if c {
                                    lr.selected.insert(d.id.clone());
                                } else {
                                    lr.selected.remove(&d.id);
                                }
                            }
                            ui.label(RichText::new(&d.name).strong());
                        });
                        ui.label(RichText::new(if d.emulator { format!("{} · simulator", d.platform) } else { d.platform.clone() }).color(MUTED).size(11.5));
                        if ios_blocked {
                            ui.label(RichText::new(format!("⚠ iOS {} platform missing in Xcode", xc.sim_sdk)).color(YELLOW).size(11.5));
                        }
                        ui.horizontal(|ui| {
                            if ui.add_enabled(d.supported, egui::Button::new(RichText::new("▶ Run").color(Color32::WHITE)).fill(ACCENT)).on_hover_text("Run only on this device").clicked() {
                                quick_run = Some(d.id.clone());
                            }
                            if (d.platform.starts_with("ios") || d.platform.contains("darwin")) && ui.small_button("Xcode").on_hover_text("Open in Xcode").clicked() {
                                open_in_xcode(&lr.project_dir(), d.platform.contains("darwin"));
                            }
                            if d.id.starts_with("emulator-") && ui.small_button("Close emulator").clicked() {
                                close_android_emulator(&lr.sim_task, ctx, d.id.clone());
                            }
                        });
                    }));
                let _ = fr;
            }
        });
        ui.add_space(4.0);
    }
    ui.horizontal(|ui| {
        let sim_busy = lr.sim_task.lock().unwrap().running;
        if ui.add_enabled(!sim_busy && xc.installed, egui::Button::new("📱 Start iOS Simulator")).on_hover_text("Launch iOS Simulator").clicked() {
            start_ios_simulator(&lr.sim_task, ctx, xc.sim_sdk.clone());
        }
        if ui.add_enabled(!sim_busy && xc.installed, egui::Button::new("■ Shut down simulator")).clicked() {
            shutdown_ios_simulators(&lr.sim_task, ctx);
        }
        if ui.add_enabled(!emu_running, egui::Button::new("◉ Android emulators")).on_hover_text("List the emulators of your Android SDK").clicked() {
            list_android_emulators(&lr.emulators_task, ctx);
        }
        let emu_code = lr.emulators_task.lock().unwrap().code;
        if emu_code == Some(1) {
            ui.label(RichText::new(emu_lines.join(" ")).color(YELLOW));
        } else if emu_code == Some(0) && emu_lines.is_empty() {
            ui.label(RichText::new("No Android emulators. Create one in Android Studio (Device Manager).").color(MUTED));
        } else if emu_code == Some(0) {
            for avd in &emu_lines {
                if ui.add_enabled(!sim_busy, egui::Button::new(format!("▶ {}", format_android_emulator_name(avd)))).on_hover_text("Start Android Emulator").clicked() {
                    start_android_emulator(&lr.sim_task, ctx, avd.clone());
                }
            }
        }
    });
    {
        let (running, lines, code) = {
            let t = lr.sim_task.lock().unwrap();
            (t.running, t.lines.clone(), t.code)
        };
        if running || !lines.is_empty() {
            ui.horizontal(|ui| {
                if running {
                    ui.spinner();
                }
                let col = if code == Some(1) { YELLOW } else if code == Some(0) { GREEN } else { MUTED };
                ui.label(RichText::new(lines.iter().filter(|l| !l.starts_with('[')).cloned().collect::<Vec<_>>().join("  ·  ")).color(col));
            });
        }
        if code == Some(0) && !lines.iter().any(|l| l == "[refreshed]") && lines.iter().any(|l| l.ends_with("Refresh devices to run on it.")) {
            lr.sim_task.lock().unwrap().lines.push("[refreshed]".into());
            if let (Some(f), Some(p)) = (lr.flutter(), path.clone()) {
                spawn_task(&lr.devices_task, ctx, f, vec!["devices".into(), "--machine".into()], None, p);
            }
        }
    }
    ui.separator();

    // options in one row
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("Run Mode").color(MUTED));
        for (i, m) in MODES.iter().enumerate() {
            ui.selectable_value(&mut lr.mode, i, *m);
        }
        ui.add_space(14.0);
        ui.label(RichText::new("Brightness").color(MUTED));
        for (i, b) in BRIGHTNESS.iter().enumerate() {
            ui.selectable_value(&mut lr.brightness, i, *b);
        }
        ui.add_space(14.0);
        crate::editor::property::toggle(ui, &mut lr.auto_reload);
        ui.label("Auto hot reload").on_hover_text("Hot reload whenever you make changes to the project.");
        ui.add_space(8.0);
        crate::editor::property::toggle(ui, &mut lr.auto_restart);
        ui.label("Auto hot restart").on_hover_text("Full restart (including pub get) when hot reload can't apply a change, such as new packages or new state fields. Off by default: a full restart is slower.");
    });
    ui.add_space(6.0);

    let selected: Vec<String> = lr.devices.iter().filter(|d| lr.selected.contains(&d.id)).map(|d| d.id.clone()).collect();
    let cleaning = lr.clean_task.lock().unwrap().running;
    let busy = lr.export_task.lock().unwrap().running || lr.run_after_export || cleaning || lr.pending_run.is_some();
    let mut run_on: Option<Vec<String>> = None;
    ui.horizontal(|ui| {
        let label = if selected.len() > 1 { format!("▶ Run on {} devices", selected.len()) } else { "▶ Run".into() };
        if ui
            .add_enabled(lr.current_sdk().is_some() && !selected.is_empty() && !busy, egui::Button::new(RichText::new(label).strong().color(Color32::WHITE)).fill(ACCENT).min_size(vec2(150.0, 36.0)))
            .on_hover_text("Run the app in debug mode on the selected devices")
            .clicked()
        {
            run_on = Some(selected.clone());
        }
        if selected.is_empty() {
            ui.label(RichText::new("Select at least one device.").color(MUTED));
        }
        if lr.running_count() > 0 && ui.button("■ Stop all").clicked() {
            lr.stop_all();
        }
        if busy {
            ui.spinner();
            let last = lr.export_task.lock().unwrap().lines.iter().rev().find(|l| !l.trim().is_empty() && !l.starts_with("$ ")).cloned().unwrap_or_default();
            let what = if cleaning { "Cleaning the build...".to_string() } else if last.is_empty() { "Exporting project... then building".into() } else { format!("Preparing: {}", last.chars().take(70).collect::<String>()) };
            ui.label(RichText::new(what).color(MUTED));
        }
    });
    if let Some(id) = quick_run {
        run_on = Some(vec![id]);
    }
    // iOS preflight: say why it would fail before spending minutes on a build
    if let Some(targets) = run_on {
        let ios = lr.devices.iter().any(|d| targets.contains(&d.id) && d.platform.starts_with("ios"));
        if ios && xc.missing_ios() {
            lr.confirm_ios = true;
            lr.run_targets = targets;
        } else {
            start_run(local, editor, ctx, targets);
        }
    }
    let lr = &mut *local;
    if lr.confirm_ios {
        let issue = diagnose(&["is not installed. Please download and install the platform".to_string()], &xc).remove(0);
        issue_card(lr, ui, ctx, &issue, false);
        let mut go = false;
        ui.horizontal(|ui| {
            if ui.button("Run anyway").clicked() {
                go = true;
            }
            if ui.button("Cancel").clicked() {
                lr.confirm_ios = false;
            }
        });
        if go {
            let t = std::mem::take(&mut local.run_targets);
            start_run(local, editor, ctx, t);
        }
    }
    let lr = &mut *local;

    export_problems(lr, ui, ctx, &xc);

    // runs as tabs
    if lr.sessions.is_empty() {
        return;
    }
    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        for (i, s) in lr.sessions.iter().enumerate() {
            let st = s.status.lock().unwrap().clone();
            let on = lr.log_view == Some(i);
            let secs = s.started.elapsed().as_secs();
            let time = if matches!(st.as_str(), "Building" | "Reloading" | "Restarting") { format!("  {}:{:02}", secs / 60, secs % 60) } else { String::new() };
            if !time.is_empty() {
                ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
            }
            let b = egui::Button::new(RichText::new(format!("● {}  ·  {}{time}", s.device.name, status_text(&st))).color(if on { Color32::WHITE } else { status_color(&st) }))
                .fill(if on { PANEL2 } else { PANEL })
                .stroke(Stroke::new(1.0, if on { ACCENT_HI } else { BORDER }));
            if ui.add(b).clicked() {
                lr.log_view = Some(i);
            }
        }
    });
    let i = lr.log_view.unwrap_or(0).min(lr.sessions.len() - 1);
    lr.log_view = Some(i);
    let (st, lines, dev) = {
        let s = &lr.sessions[i];
        (s.status.lock().unwrap().clone(), s.log.lock().unwrap().clone(), s.device.clone())
    };
    let alive = matches!(st.as_str(), "Running" | "Building" | "Reloading" | "Restarting");
    let macos = dev.platform.contains("darwin");
    let mut rerun: Option<String> = None;
    egui::Frame::new().fill(PANEL).stroke(Stroke::new(1.0, BORDER)).corner_radius(10).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        // progress
        let ph = phase(&lines, &st);
        ui.horizontal(|ui| {
            for (k, (name, what)) in PHASES.iter().enumerate() {
                let failed = st == "Failed" && k == ph;
                let col = if failed {
                    RED
                } else if k < ph || (k == ph && st == "Running") {
                    GREEN
                } else if k == ph && alive {
                    YELLOW
                } else {
                    MUTED
                };
                let mark = if failed {
                    "✗"
                } else if k < ph || (k == 4 && st == "Running") {
                    "✔"
                } else if k == ph && alive {
                    "◌"
                } else {
                    "○"
                };
                ui.label(RichText::new(format!("{mark} {name}")).color(col).strong()).on_hover_text(*what);
                if k < 4 {
                    ui.label(RichText::new("—").color(MUTED));
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let s = &lr.sessions[i];
                if !alive && ui.small_button("✕ Close").clicked() {
                    lr.sessions.remove(i);
                    lr.log_view = None;
                    return;
                }
                if !alive && ui.button("↻ Run again").clicked() {
                    rerun = Some(s.device.id.clone());
                }
                if alive && ui.button("■ Stop").clicked() {
                    send_keys(s, "q");
                    *s.kill_at.lock().unwrap() = Some(std::time::Instant::now());
                }
                if ui.add_enabled(st == "Running", egui::Button::new("↻ Hot restart")).clicked() {
                    send_keys(s, "R");
                }
                if ui.add_enabled(st == "Running", egui::Button::new(RichText::new("⚡ Hot reload").color(Color32::WHITE)).fill(ACCENT)).clicked() {
                    send_keys(s, "r");
                }
                if (dev.platform.starts_with("ios") || macos) && ui.button("Open in Xcode").clicked() {
                    open_in_xcode(&lr.project_dir(), macos);
                }
            });
        });
    });
    if let Some(id) = rerun {
        // export the latest project, then start on this device again
        lr.sessions.remove(i);
        lr.log_view = None;
        start_run(local, editor, ctx, vec![id]);
    }
    let lr = &mut *local;
    if matches!(st.as_str(), "Building" | "Reloading" | "Restarting") {
        let ph = phase(&lines, &st);
        let ios_first = ph == 2 && dev.platform.starts_with("ios") && lr.sessions.get(i).map(|s| s.started.elapsed().as_secs() > 60).unwrap_or(false);
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(RichText::new(if st == "Building" { PHASES[ph].1 } else { status_text(&st) }).color(MUTED));
            if ios_first {
                ui.label(RichText::new("· the first iOS build takes a few minutes (CocoaPods and Xcode)").color(MUTED).size(12.0));
            }
        });
    }
    ui.add_space(6.0);
    // problems explained
    for issue in diagnose(&lines, &xc) {
        issue_card(lr, ui, ctx, &issue, macos);
    }
    // logs
    ui.horizontal(|ui| {
        ui.label(RichText::new(format!("Local Run Logs — {}", dev.name)).strong());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.small_button("Copy").clicked() {
                ui.ctx().copy_text(lines.join("\n"));
            }
            if ui.small_button("Clear").clicked() {
                if let Some(s) = lr.sessions.get(i) {
                    s.log.lock().unwrap().clear();
                }
            }
            egui::ComboBox::from_id_salt("wiz_level").width(150.0).selected_text(LOG_LEVELS[lr.log_level]).show_ui(ui, |ui| {
                for (k, n) in LOG_LEVELS.iter().enumerate() {
                    ui.selectable_value(&mut lr.log_level, k, *n);
                }
            });
            ui.add(egui::TextEdit::singleline(&mut lr.log_filter).hint_text("Filter logs…").desired_width(160.0));
        });
    });
    let q = lr.log_filter.to_lowercase();
    let shown: Vec<String> = lines
        .iter()
        .filter(|l| q.is_empty() || l.to_lowercase().contains(&q))
        .filter(|l| keep_line(lr.log_level, l))
        .cloned()
        .collect();
    task_log(ui, "run_log", &shown, 300.0);
    if let Some(s) = lr.sessions.get(i) {
        ui.horizontal(|ui| {
            let r = ui.add(egui::TextEdit::singleline(&mut lr.send).hint_text("Send to the app (r: reload, R: restart)").desired_width(320.0));
            if (r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) || ui.button("Send").clicked() {
                let keys = std::mem::take(&mut lr.send);
                send_keys(s, &keys);
            }
        });
    }
}


// ---------------------------------------------------------------- Local Run panel and top bar (the original's
// LocalRunPanelV2 and _localRunTopBarControls, texts at 0x3ebd960 and 0x414e490)

const DEVICE_FILTERS: [&str; 5] = ["All devices", "iOS", "Android", "macOS", "Web"];

fn device_matches(filter: usize, d: &FDevice) -> bool {
    filter == 0 || platform_icon(&d.platform).1 == DEVICE_FILTERS[filter]
}

/// "Open DevTools" (0x3dddcc0): the address flutter run prints for DevTools.
pub fn devtools_url(lines: &[String]) -> Option<String> {
    lines
        .iter()
        .rev()
        .find(|l| l.contains("DevTools") && l.contains("http"))
        .and_then(|l| l.find("http").map(|i| l[i..].split_whitespace().next().unwrap_or("").trim_end_matches(['.', ',']).to_string()))
        .filter(|u| !u.is_empty())
}

pub const LOG_LEVELS: [&str; 4] = ["All logs", "Errors", "Warnings", "Local Run messages"];

/// The level of a log line. The original tags its own lines "[CLI INFO]", "[CLI WARN]" and "[CLI ERROR]"
/// (e.g. 0x3d2fe30, 0x3d447a0, 0x40cb730); Flutter's own lines are classed by their words.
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

/// "Local Run Status: " (0x3d82ef0) with the original's wording.
pub fn status_line(lr: &LocalRun) -> (String, Color32) {
    let sts: Vec<String> = lr.sessions.iter().map(|s| s.status.lock().unwrap().clone()).collect();
    let running = sts.iter().filter(|s| matches!(s.as_str(), "Running" | "Reloading" | "Restarting")).count();
    if lr.clean_task.lock().unwrap().running {
        ("Cleaning the build...".into(), YELLOW)
    } else if lr.export_task.lock().unwrap().running || lr.run_after_export || lr.pending_run.is_some() {
        ("Exporting project...".into(), YELLOW)
    } else if sts.iter().any(|s| s == "Reloading") {
        ("Hot Reloading App...".into(), YELLOW)
    } else if sts.iter().any(|s| s == "Building") {
        ("Building the app".into(), YELLOW)
    } else if running > 0 {
        (format!("Running on {running} device{}", if running == 1 { "" } else { "s" }), GREEN)
    } else if sts.iter().any(|s| s == "Failed") {
        ("App is not running".into(), RED)
    } else if lr.current_sdk().is_none() {
        ("Set up local run".into(), YELLOW)
    } else {
        ("Not running on devices".into(), MUTED)
    }
}

/// Run on these devices, warning first when iOS can't build (see the iOS platform check).
/// Refresh the device list from `flutter devices`. One probe at a time: a click while it runs is ignored.
pub fn refresh_devices(local: &mut LocalRun, ctx: &egui::Context) {
    if local.devices_task.lock().unwrap().running {
        return;
    }
    apply_fix(local, ctx, &Fix::RefreshDevices, cfg!(target_os = "macos"));
}

/// The last automatic `flutter devices` of this process. The editor and the panel tests build many `FlowApp`s, and
/// each one used to start its own probe: hundreds of Flutter processes, all waiting for the startup lock, then the
/// machine ran out of memory (the panel tests died with SIGKILL). A probe every `AUTO_PROBE_EVERY` is enough to fill
/// an empty list when the Run menu opens.
static LAST_AUTO_PROBE: Mutex<Option<std::time::Instant>> = Mutex::new(None);
const AUTO_PROBE_EVERY: std::time::Duration = std::time::Duration::from_secs(30);

/// Probe the devices on a Run menu opening when the list is still empty, at most once every `AUTO_PROBE_EVERY` for
/// the whole process. The explicit refresh button (`refresh_devices`) is not limited.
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

/// The Run menu's play button: run the selected devices (all when none is checked).
pub fn run_selected(local: &mut LocalRun, editor: &mut Editor, ctx: &egui::Context) {
    let targets: Vec<String> = local.devices.iter()
        .filter(|d| d.supported && local.selected.contains(&d.id))
        .map(|d| d.id.clone()).collect();
    if targets.is_empty() {
        local.panel = true;
        local.tab = 0;
        return;
    }
    request_run(local, editor, ctx, targets);
}

/// The Run menu's restart button: Flutter's "R" hot restart on every running session.
pub fn restart_all(local: &mut LocalRun, editor: &mut Editor, ctx: &egui::Context) {
    push_and_send(local, editor, ctx, "R", None);
}

fn request_run(local: &mut LocalRun, editor: &mut Editor, ctx: &egui::Context, targets: Vec<String>) {
    let missing = local.xcode.lock().unwrap().missing_ios();
    let ios = local.devices.iter().any(|d| targets.contains(&d.id) && d.platform.starts_with("ios"));
    if ios && missing {
        local.confirm_ios = true;
        local.run_targets = targets;
        local.panel = true;
    } else {
        start_run(local, editor, ctx, targets);
    }
}

/// Hot reload / hot restart from a button: write the latest generated code first (without it a manual reload
/// has nothing new to load), run pub get when packages changed, then send the key to every running app.
/// Hot reload every running app ("r" to the Flutter tool), the run menu's lightning button.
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
    std::thread::spawn(move || {
        for (_, log) in &targets {
            log.lock().unwrap().push("New packages: running pub get, then a hot restart".into());
        }
        let t: Shared<Task> = Default::default();
        run_into(&t, &ctx, &sdk.path.join("bin/flutter"), &["pub".into(), "get".into()], Some(&dir), &path_env(&sdk.path));
        for (_, log) in &targets {
            log.lock().unwrap().extend(t.lock().unwrap().lines.iter().cloned());
        }
        send(&targets, "R");
        ctx.request_repaint();
    });
}

fn icon_button(ui: &mut Ui, enabled: bool, icon: &str, tip: &str, fill: Option<Color32>) -> bool {
    let mut b = egui::Button::new(RichText::new(icon).size(14.0).color(if fill.is_some() { Color32::WHITE } else { TEXT })).min_size(vec2(28.0, 26.0)).corner_radius(6.0);
    b = match fill {
        Some(f) => b.fill(f),
        None => b.frame(false),
    };
    ui.add_enabled(enabled, b).on_hover_text(tip).clicked()
}

/// The controls the original puts in the top bar: status, devices, Run App / Stop, Hot Reload, Hot restart.
pub fn top_bar_controls(local: &mut LocalRun, editor: &mut Editor, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let lr = &mut *local;
    let (status, col) = status_line(lr);
    let any_alive = lr.sessions.iter().any(|s| alive(&s.status.lock().unwrap()));
    let any_running = lr.sessions.iter().any(|s| s.status.lock().unwrap().as_str() == "Running");
    let busy = lr.export_task.lock().unwrap().running || lr.run_after_export || lr.pending_run.is_some() || lr.clean_task.lock().unwrap().running;
    let selected: Vec<String> = lr.devices.iter().filter(|d| lr.selected.contains(&d.id)).map(|d| d.id.clone()).collect();
    let mut action: Option<&str> = None;
    egui::Frame::new().fill(PANEL2).stroke(Stroke::new(1.0, if lr.panel { ACCENT_HI } else { BORDER })).corner_radius(8).inner_margin(egui::Margin::symmetric(6, 1)).show(ui, |ui| {
        // the top bar lays out right to left: add the controls last to first so they read
        // status, devices, Run App / Stop, Hot Reload, Hot restart
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let ready = lr.detected && lr.current_sdk().is_some();
            if !ready {
                if ui.add(egui::Button::new(RichText::new("Local Run").size(12.5).color(TEXT)).frame(false)).clicked() {
                    lr.panel = true;
                }
            } else {
                if icon_button(ui, any_running, "↻", "Hot restart", None) {
                    action = Some("restart");
                }
                if icon_button(ui, any_running, "⚡", "Hot Reload (fast)", None) {
                    action = Some("reload");
                }
                if busy {
                    ui.add(egui::Spinner::new().size(14.0));
                } else if any_alive {
                    if icon_button(ui, true, "■", "Stop", None) {
                        action = Some("stop");
                    }
                } else if icon_button(ui, !selected.is_empty(), "▶", "Run App", Some(ACCENT)) {
                    action = Some("run");
                }
                let label = match selected.len() {
                    0 => "Select devices".to_string(),
                    1 => lr.devices.iter().find(|d| d.id == selected[0]).map(|d| format!("{} {}", platform_icon(&d.platform).0, d.name)).unwrap_or_default(),
                    n => format!("{n} devices"),
                };
                let r = ui.add(egui::Button::new(RichText::new(format!("{}  ⏷", label.chars().take(22).collect::<String>())).size(12.5).color(TEXT)).frame(false)).on_hover_text("Selected Devices");
                egui::Popup::menu(&r).show(|ui| {
                    ui.set_min_width(240.0);
                    ui.label(RichText::new("Selected Devices").strong().color(MUTED).size(12.0));
                    if lr.devices.is_empty() {
                        ui.label(RichText::new("No devices found. Connect a device or start a simulator, then refresh.").color(MUTED).size(12.0));
                    }
                    for d in lr.devices.clone() {
                        if !d.supported && !lr.show_unavailable {
                            continue;
                        }
                        let mut on = lr.selected.contains(&d.id);
                        if ui.add_enabled(d.supported, egui::Checkbox::new(&mut on, format!("{}  {}", platform_icon(&d.platform).0, d.name))).changed() {
                            if on {
                                lr.selected.insert(d.id.clone());
                            } else {
                                lr.selected.remove(&d.id);
                            }
                        }
                    }
                    ui.separator();
                    if ui.button("⟳  Refresh devices").clicked() {
                        action = Some("refresh");
                    }
                    if ui.button("▤  Open the Local Run window").clicked() {
                        lr.panel = true;
                    }
                });
            }
            let r = ui.add(egui::Button::new(RichText::new("⚡").color(col).size(14.0)).frame(false)).on_hover_text(format!("Local Run Status: {status}\nClick to open or close the Local Run window"));
            if r.clicked() {
                lr.panel = !lr.panel;
            }
        });
    });
    match action {
        Some("run") => {
            local.panel = true;
            request_run(local, editor, &ctx, selected);
        }
        Some("stop") => local.stop_all(),
        Some("reload") => push_and_send(local, editor, &ctx, "r", None),
        Some("restart") => push_and_send(local, editor, &ctx, "R", None),
        Some("refresh") => apply_fix(local, &ctx, &Fix::RefreshDevices, false),
        _ => {}
    }
}

fn section(ui: &mut Ui, title: &str) {
    ui.add_space(8.0);
    ui.label(RichText::new(title).strong().size(13.0).color(TEXT));
    ui.add_space(2.0);
}

/// The docked Local Run panel.
pub fn panel(local: &mut LocalRun, editor: &mut Editor, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    if !local.detected {
        local.refresh_detection();
    }
    ensure_folder(local, editor);
    let xc = local.xcode.lock().unwrap().clone();
    let path = local.current_sdk().map(|s| path_env(&s.path));
    let dev_running = local.devices_task.lock().unwrap().running;
    let export_running = local.export_task.lock().unwrap().running;
    if local.devices.is_empty() && !dev_running && !export_running && local.devices_task.lock().unwrap().code.is_none() {
        if let (Some(f), Some(p)) = (local.flutter(), path.clone()) {
            spawn_task(&local.devices_task, &ctx, f, vec!["devices".into(), "--machine".into()], None, p);
        }
    }
    let (status, scol) = status_line(local);
    let mut action: Option<(&str, Option<usize>)> = None;
    let mut run_on: Option<Vec<String>> = None;

    // header
    {
        let lr = &mut *local;
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Local Run Status:").color(MUTED).size(12.5));
            ui.label(RichText::new(&status).color(scol).size(12.5).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let r = ui.add(egui::Button::new(RichText::new("⋯").size(16.0)).frame(false)).on_hover_text("More");
                egui::Popup::menu(&r).show(|ui| {
                    ui.set_min_width(230.0);
                    let exported = lr.project_dir().join("pubspec.yaml").exists();
                    if ui.add_enabled(exported, egui::Button::new("📂  Open Project Folder")).clicked() {
                        if let Err(e) = fullapp_platform::open_with::open_folder(&lr.project_dir()) { editor.toasts.push((e, editor.time + 3.0)); }
                    }
                    if ui.add_enabled(exported && xc.installed, egui::Button::new("🔨  Open in Xcode")).clicked() {
                        open_in_xcode(&lr.project_dir(), false);
                    }
                    if !lr.ide.is_empty() && lr.ide != "Xcode" {
                        if let Some(a) = lr.ides.iter().find(|i| i.0 == lr.ide).map(|i| i.1.clone()) {
                            if ui.add_enabled(exported, egui::Button::new(format!("</>  Open in {}", lr.ide))).clicked() {
                                if let Err(e) = fullapp_platform::open_with::open_in_ide(&a.display().to_string(), &lr.project_dir()) { editor.toasts.push((e, editor.time + 3.0)); }
                            }
                        }
                    }
                    ui.separator();
                    ui.checkbox(&mut lr.format_code, "Format exported code").on_hover_text(
                        "Whether the code exported by Local Run should be formatted.\n\nDisabling code formatting improves code export speed which helps in faster iteration.",
                    );
                    ui.separator();
                    if ui.button("⚙  Set up local run").clicked() {
                        lr.tab = 1;
                        lr.step = 0;
                    }
                    if ui.button("🩺  Flutter Doctor").clicked() {
                        lr.tab = 1;
                        lr.step = 1;
                    }
                    if ui.button("?  Local Run docs").clicked() {
                        ui.ctx().open_url(egui::OpenUrl::new_tab("https://docs.flutterflow.io"));
                    }
                    if lr.running_count() > 0 && ui.button("■  Stop all").clicked() {
                        lr.stop_all();
                    }
                });
            });
        });
        ui.separator();
        if lr.current_sdk().is_none() {
            egui::Frame::new().fill(PANEL).stroke(Stroke::new(1.0, BORDER)).corner_radius(10).inner_margin(egui::Margin::same(12)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("Set up local run").strong());
                ui.label(RichText::new("Local Run runs your app on your own devices with the Flutter SDK installed on this computer.").color(MUTED));
                if ui.add(egui::Button::new(RichText::new("Setup Local Run").color(Color32::WHITE)).fill(ACCENT)).clicked() {
                    lr.tab = 1;
                    lr.step = 0;
                }
            });
            return;
        }
    }

    let avail = ui.available_height();
    let logs_h = if local.show_logs && !local.sessions.is_empty() { (avail * 0.38).clamp(160.0, 420.0) } else { 0.0 };
    egui::ScrollArea::vertical().id_salt("lr_panel").max_height((avail - logs_h - 30.0).max(120.0)).auto_shrink([false, true]).show(ui, |ui| {
        let lr = &mut *local;
        // devices
        ui.horizontal(|ui| {
            ui.label(RichText::new("Selected Devices").strong().size(13.0));
            if dev_running {
                ui.add(egui::Spinner::new().size(12.0));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add_enabled(!dev_running, egui::Button::new("⟳").frame(false)).on_hover_text("Refresh devices").clicked() {
                    action = Some(("refresh", None));
                }
                let r = ui.add(egui::Button::new(RichText::new(format!("{} ⏷", DEVICE_FILTERS[lr.device_filter])).size(12.0)).frame(false)).on_hover_text("Filter devices");
                egui::Popup::menu(&r).show(|ui| {
                    for (i, f) in DEVICE_FILTERS.iter().enumerate() {
                        ui.radio_value(&mut lr.device_filter, i, *f);
                    }
                    ui.separator();
                    ui.checkbox(&mut lr.show_unavailable, "Show unavailable devices");
                });
            });
        });
        let devs: Vec<FDevice> = lr.devices.iter().filter(|d| (d.supported || lr.show_unavailable) && device_matches(lr.device_filter, d)).cloned().collect();
        if devs.is_empty() && !dev_running {
            ui.label(RichText::new("No devices found. Connect a device or start a simulator, then refresh.").color(MUTED).size(12.0));
        }
        for d in &devs {
            let on = lr.selected.contains(&d.id);
            let st = lr.sessions.iter().rev().find(|s| s.device.id == d.id).map(|s| s.status.lock().unwrap().clone());
            let ios_blocked = d.platform.starts_with("ios") && xc.missing_ios();
            egui::Frame::new()
                .fill(if on { Color32::from_rgb(0x22, 0x20, 0x3A) } else { PANEL })
                .stroke(Stroke::new(1.0, if on { ACCENT_HI } else { BORDER }))
                .corner_radius(8)
                .inner_margin(egui::Margin::symmetric(8, 5))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let mut c = on;
                        if ui.add_enabled(d.supported, egui::Checkbox::new(&mut c, "")).changed() {
                            if c {
                                lr.selected.insert(d.id.clone());
                            } else {
                                lr.selected.remove(&d.id);
                            }
                        }
                        ui.label(RichText::new(platform_icon(&d.platform).0).size(15.0));
                        ui.vertical(|ui| {
                            ui.label(RichText::new(&d.name).strong().size(13.0));
                            let cap = if d.emulator { format!("{} · {}", platform_icon(&d.platform).1, if d.platform.starts_with("ios") { "simulator" } else { "emulator" }) } else { platform_icon(&d.platform).1.to_string() };
                            ui.label(RichText::new(cap).color(MUTED).size(11.0));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add_enabled(d.supported, egui::Button::new(RichText::new("▶").color(Color32::WHITE)).fill(ACCENT).min_size(vec2(26.0, 22.0))).on_hover_text("Run App on this device").clicked() {
                                run_on = Some(vec![d.id.clone()]);
                            }
                            if d.id.starts_with("emulator-") && ui.small_button("Close").on_hover_text("Close emulator").clicked() {
                                close_android_emulator(&lr.sim_task, &ctx, d.id.clone());
                            }
                            if let Some(st) = &st {
                                ui.label(RichText::new(format!("● {}", status_text(st))).color(status_color(st)).size(11.5));
                            }
                        });
                    });
                    if ios_blocked {
                        ui.label(RichText::new(format!("⚠ iOS {} platform missing in Xcode", xc.sim_sdk)).color(YELLOW).size(11.0));
                    }
                });
            ui.add_space(3.0);
        }
        // simulators and emulators
        let sim_busy = lr.sim_task.lock().unwrap().running;
        let (emu_running, emu_code, emu_lines) = {
            let t = lr.emulators_task.lock().unwrap();
            (t.running, t.code, t.lines.clone())
        };
        ui.horizontal_wrapped(|ui| {
            if ui.add_enabled(!sim_busy && xc.installed, egui::Button::new(RichText::new("📱 Start iOS Simulator").size(12.0))).on_hover_text("Launch iOS Simulator").clicked() {
                start_ios_simulator(&lr.sim_task, &ctx, xc.sim_sdk.clone());
            }
            let r = ui.add_enabled(!sim_busy, egui::Button::new(RichText::new("◉ Start Android Emulator ⏷").size(12.0)));
            if r.clicked() && emu_code.is_none() && !emu_running {
                list_android_emulators(&lr.emulators_task, &ctx);
            }
            egui::Popup::menu(&r).show(|ui| {
                ui.set_min_width(220.0);
                if emu_running {
                    ui.spinner();
                } else if emu_code == Some(1) {
                    ui.label(RichText::new(emu_lines.join(" ")).color(YELLOW));
                } else if emu_lines.is_empty() {
                    ui.label(RichText::new("No Android emulators. Create one in Android Studio (Device Manager).").color(MUTED));
                }
                if emu_code == Some(0) {
                    for avd in &emu_lines {
                        if ui.button(format!("▶  {}", format_android_emulator_name(avd))).clicked() {
                            start_android_emulator(&lr.sim_task, &ctx, avd.clone());
                        }
                    }
                }
                ui.separator();
                if ui.button("⟳  Refresh list").clicked() {
                    list_android_emulators(&lr.emulators_task, &ctx);
                }
            });
            if ui.add_enabled(!sim_busy && xc.installed, egui::Button::new(RichText::new("Shut down").size(12.0))).on_hover_text("Shut down simulator").clicked() {
                shutdown_ios_simulators(&lr.sim_task, &ctx);
            }
        });
        {
            let (running, lines, code) = {
                let t = lr.sim_task.lock().unwrap();
                (t.running, t.lines.clone(), t.code)
            };
            let shown: Vec<String> = lines.iter().filter(|l| !l.starts_with('[')).cloned().collect();
            if running || !shown.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    if running {
                        ui.add(egui::Spinner::new().size(12.0));
                    }
                    let col = if code == Some(1) { YELLOW } else if code == Some(0) { GREEN } else { MUTED };
                    ui.label(RichText::new(shown.join("  ·  ")).color(col).size(12.0));
                });
            }
            if code == Some(0) && !lines.iter().any(|l| l == "[refreshed]") && lines.iter().any(|l| l.ends_with("Refresh devices to run on it.")) {
                lr.sim_task.lock().unwrap().lines.push("[refreshed]".into());
                action = Some(("refresh", None));
            }
        }

        // run settings
        section(ui, "Run settings");
        egui::Grid::new("lr_opts").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
            ui.label(RichText::new("Run Mode").color(MUTED).size(12.0));
            ui.horizontal(|ui| {
                for (i, m) in MODES.iter().enumerate() {
                    ui.selectable_value(&mut lr.mode, i, RichText::new(*m).size(12.0));
                }
            });
            ui.end_row();
            ui.label(RichText::new("Brightness").color(MUTED).size(12.0));
            ui.horizontal(|ui| {
                for (i, b) in BRIGHTNESS.iter().enumerate() {
                    ui.selectable_value(&mut lr.brightness, i, RichText::new(*b).size(12.0));
                }
            });
            ui.end_row();
            ui.label(RichText::new("Auto Hot Reload").color(MUTED).size(12.0)).on_hover_text(
                "When enabled, Local Run will automatically trigger a hot reload whenever you make changes to the project.\n\nThis eliminates the need to manually press the hot reload shortcut after each change.",
            );
            crate::editor::property::toggle(ui, &mut lr.auto_reload);
            ui.end_row();
            ui.label(RichText::new("Auto hot restart").color(MUTED).size(12.0)).on_hover_text(
                "Full restart (including pub get) when hot reload can't apply a change, such as new dependencies or new state fields. Disabled by default since a full restart is slower than a hot reload.",
            );
            crate::editor::property::toggle(ui, &mut lr.auto_restart);
            ui.end_row();
        });
        ui.add_space(10.0);

        // main actions
        let selected: Vec<String> = lr.devices.iter().filter(|d| lr.selected.contains(&d.id)).map(|d| d.id.clone()).collect();
        let cleaning = lr.clean_task.lock().unwrap().running;
        let busy = lr.export_task.lock().unwrap().running || lr.run_after_export || cleaning || lr.pending_run.is_some();
        let any_alive = lr.sessions.iter().any(|s| alive(&s.status.lock().unwrap()));
        let any_running = lr.sessions.iter().any(|s| s.status.lock().unwrap().as_str() == "Running");
        let w = ui.available_width();
        if busy {
            ui.horizontal(|ui| {
                ui.spinner();
                let last = lr.export_task.lock().unwrap().lines.iter().rev().find(|l| !l.trim().is_empty() && !l.starts_with("$ ")).cloned().unwrap_or_default();
                let what = if cleaning { "Cleaning the build...".to_string() } else if last.is_empty() { "Exporting project...".into() } else { last.chars().take(60).collect() };
                ui.label(RichText::new(what).color(MUTED).size(12.0));
            });
        } else if !any_alive {
            let label = if selected.len() > 1 { format!("▶  Run App on {} devices", selected.len()) } else { "▶  Run App".into() };
            if ui.add_enabled(!selected.is_empty(), egui::Button::new(RichText::new(label).strong().color(Color32::WHITE)).fill(ACCENT).min_size(vec2(w, 36.0)).corner_radius(8.0)).clicked() {
                run_on = Some(selected.clone());
            }
            let mode = MODES[lr.mode].to_lowercase();
            ui.label(RichText::new(if selected.is_empty() { "Select at least one device.".to_string() } else { format!("Click \"Run App\" to run the app in {mode} mode on the selected devices.") }).color(MUTED).size(12.0));
        } else {
            ui.horizontal(|ui| {
                let bw = (w - 16.0) / 3.0;
                if ui.add_enabled(any_running, egui::Button::new(RichText::new("⚡ Hot Reload (fast)").color(Color32::WHITE).size(12.5)).fill(ACCENT).min_size(vec2(bw, 34.0))).clicked() {
                    action = Some(("reload", None));
                }
                if ui.add_enabled(any_running, egui::Button::new(RichText::new("↻ Hot restart").size(12.5)).min_size(vec2(bw, 34.0))).clicked() {
                    action = Some(("restart", None));
                }
                if ui.add(egui::Button::new(RichText::new("■ Stop").size(12.5)).min_size(vec2(bw, 34.0))).clicked() {
                    action = Some(("stop", None));
                }
            });
            let unrun: Vec<String> = selected.iter().filter(|id| !lr.sessions.iter().any(|s| &s.device.id == *id && alive(&s.status.lock().unwrap()))).cloned().collect();
            if !unrun.is_empty() && ui.small_button(format!("▶ Also run on {} more selected device{}", unrun.len(), if unrun.len() == 1 { "" } else { "s" })).clicked() {
                run_on = Some(unrun);
            }
        }
        // changes made since the app was built
        if any_running && !lr.auto_reload && project_hash(&editor.project) != lr.exported_hash {
            egui::Frame::new().fill(Color32::from_rgb(0x1E, 0x22, 0x3A)).stroke(Stroke::new(1.0, ACCENT_HI)).corner_radius(8).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("Hot reload or restart to get\nthe latest version of the project.").color(TEXT));
                ui.label(RichText::new("Use the Hot Reload button to push changes when you're ready.").color(MUTED).size(12.0));
            });
        }
        let lr = &mut *local;
        if lr.confirm_ios {
            let issue = diagnose(&["is not installed. Please download and install the platform".to_string()], &xc).remove(0);
            issue_card(lr, ui, &ctx, &issue, false);
            ui.horizontal(|ui| {
                if ui.button("Run anyway").clicked() {
                    action = Some(("run_anyway", None));
                }
                if ui.button("Cancel").clicked() {
                    lr.confirm_ios = false;
                }
            });
        }
        export_problems(lr, ui, &ctx, &xc);

        // runs
        if !lr.sessions.is_empty() {
            section(ui, "Runs");
        }
        let n = lr.sessions.len();
        let view = lr.log_view.unwrap_or(n.saturating_sub(1)).min(n.saturating_sub(1));
        for i in 0..n {
            let (st, lines, dev, secs) = {
                let s = &lr.sessions[i];
                (s.status.lock().unwrap().clone(), s.log.lock().unwrap().clone(), s.device.clone(), s.started.elapsed().as_secs())
            };
            let on = i == view;
            let ph = phase(&lines, &st);
            let is_alive = alive(&st);
            let macos = dev.platform.contains("darwin");
            let r = egui::Frame::new()
                .fill(if on { PANEL2 } else { PANEL })
                .stroke(Stroke::new(1.0, if on { ACCENT_HI } else { BORDER }))
                .corner_radius(10)
                .inner_margin(egui::Margin::same(10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(platform_icon(&dev.platform).0).size(15.0));
                        ui.label(RichText::new(&dev.name).strong());
                        pill(ui, status_text(&st), status_color(&st));
                        if matches!(st.as_str(), "Building" | "Reloading" | "Restarting") {
                            ui.label(RichText::new(format!("{}:{:02}", secs / 60, secs % 60)).color(MUTED).size(11.5));
                            ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if !is_alive {
                                if ui.small_button("✕").on_hover_text("Close").clicked() {
                                    action = Some(("close", Some(i)));
                                }
                                if ui.small_button("↻ Run again").clicked() {
                                    action = Some(("again", Some(i)));
                                }
                            } else {
                                if ui.small_button("■").on_hover_text("Stop").clicked() {
                                    action = Some(("stop_one", Some(i)));
                                }
                                if ui.add_enabled(st == "Running", egui::Button::new("↻").small()).on_hover_text("Hot restart").clicked() {
                                    action = Some(("restart_one", Some(i)));
                                }
                                if ui.add_enabled(st == "Running", egui::Button::new("⚡").small()).on_hover_text("Hot Reload (fast)").clicked() {
                                    action = Some(("reload_one", Some(i)));
                                }
                            }
                            if let Some(u) = devtools_url(&lines) {
                                if ui.small_button("Open DevTools").on_hover_text(&u).clicked() {
                                    ui.ctx().open_url(egui::OpenUrl::new_tab(u));
                                }
                            }
                            if (dev.platform.starts_with("ios") || macos) && ui.small_button("🔨").on_hover_text("Open in Xcode").clicked() {
                                open_in_xcode(&lr.project_dir(), macos);
                            }
                        });
                    });
                    // steps, as dots with the current step's text
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        for (k, (name, _)) in PHASES.iter().enumerate() {
                            let failed = st == "Failed" && k == ph;
                            let done = k < ph || (k == 4 && st == "Running");
                            let col = if failed { RED } else if done { GREEN } else if k == ph && is_alive { YELLOW } else { MUTED };
                            let mark = if failed { "✗" } else if done { "●" } else if k == ph && is_alive { "◐" } else { "○" };
                            ui.label(RichText::new(format!("{mark} {name}")).color(col).size(11.0));
                        }
                    });
                    if matches!(st.as_str(), "Building" | "Reloading" | "Restarting") {
                        let text = if st == "Building" { PHASES[ph].1 } else { status_text(&st) };
                        ui.horizontal(|ui| {
                            ui.add(egui::Spinner::new().size(12.0));
                            ui.label(RichText::new(text).color(MUTED).size(12.0));
                        });
                        if ph == 2 && dev.platform.starts_with("ios") && secs > 60 {
                            ui.label(RichText::new("The first iOS build takes a few minutes (CocoaPods and Xcode).").color(MUTED).size(11.5));
                        }
                    }
                    if on {
                        for issue in diagnose(&lines, &xc) {
                            issue_card(lr, ui, &ctx, &issue, macos);
                        }
                    }
                });
            if r.response.interact(egui::Sense::click()).clicked() {
                lr.log_view = Some(i);
            }
            ui.add_space(4.0);
        }
    });

    // logs of the selected run
    let lr = &mut *local;
    if lr.logs_popped {
        ui.separator();
        ui.horizontal(|ui| {
            ui.label(RichText::new("Debug logs are open in a separate window.").color(MUTED).size(12.0));
            if ui.small_button("Bring them back here").clicked() {
                lr.logs_popped = false;
            }
        });
    } else if !lr.sessions.is_empty() {
        ui.separator();
        logs_view(lr, ui, false);
    }

    if let Some(t) = run_on {
        request_run(local, editor, &ctx, t);
    }
    match action {
        Some(("refresh", _)) => apply_fix(local, &ctx, &Fix::RefreshDevices, false),
        Some(("reload", only)) | Some(("reload_one", only)) => push_and_send(local, editor, &ctx, "r", only),
        Some(("restart", only)) | Some(("restart_one", only)) => push_and_send(local, editor, &ctx, "R", only),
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
                start_run(local, editor, &ctx, vec![id]);
            }
        }
        Some(("run_anyway", _)) => {
            let t = std::mem::take(&mut local.run_targets);
            start_run(local, editor, &ctx, t);
        }
        _ => {}
    }
}

/// The debug logs: one tab per device (the original's DebugLogsDeviceV2, 0x3e98830), a level menu, a filter,
/// copy and clear. `popped` when drawn in the separate Debug Logs window.
fn logs_view(lr: &mut LocalRun, ui: &mut Ui, popped: bool) {
    if lr.sessions.is_empty() {
        ui.label(RichText::new("No runs yet. The logs of each device show here when the app runs.").color(MUTED));
        return;
    }
    let n = lr.sessions.len();
    let i = lr.log_view.unwrap_or(n - 1).min(n - 1);
    let lines = lr.sessions[i].log.lock().unwrap().clone();
    ui.horizontal(|ui| {
        if popped {
            ui.label(RichText::new("Debug Logs").strong().size(13.0));
        } else {
            let arrow = if lr.show_logs { "⏷" } else { "⏵" };
            if ui.add(egui::Button::new(RichText::new(format!("{arrow} Logs")).strong().size(12.5)).frame(false)).on_hover_text(if lr.show_logs { "Hide logs" } else { "Show logs" }).clicked() {
                lr.show_logs = !lr.show_logs;
            }
        }
        for k in 0..n {
            let (name, st) = (lr.sessions[k].device.name.clone(), lr.sessions[k].status.lock().unwrap().clone());
            let on = k == i;
            let b = egui::Button::new(RichText::new(format!("● {name}")).size(12.0).color(if on { Color32::WHITE } else { status_color(&st) }))
                .fill(if on { PANEL2 } else { Color32::TRANSPARENT })
                .stroke(Stroke::new(1.0, if on { ACCENT_HI } else { BORDER }))
                .corner_radius(6.0);
            if ui.add(b).on_hover_text(status_text(&st)).clicked() {
                lr.log_view = Some(k);
            }
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if popped {
                if ui.small_button("Back to Local Run").on_hover_text("Show the logs in the Local Run window again").clicked() {
                    lr.logs_popped = false;
                }
            } else if ui.small_button("↗").on_hover_text("Open in separate window").clicked() {
                lr.logs_popped = true;
            }
            if ui.small_button("Copy").clicked() {
                ui.ctx().copy_text(lines.join("\n"));
            }
            if ui.small_button("Clear").clicked() {
                lr.sessions[i].log.lock().unwrap().clear();
            }
            let r = ui.small_button(format!("{} ⏷", LOG_LEVELS[lr.log_level]));
            egui::Popup::menu(&r).show(|ui| {
                for (k, name) in LOG_LEVELS.iter().enumerate() {
                    ui.radio_value(&mut lr.log_level, k, *name);
                }
            });
        });
    });
    if lr.show_logs || popped {
        ui.add(egui::TextEdit::singleline(&mut lr.log_filter).hint_text("Filter logs…").desired_width(f32::INFINITY));
        let q = lr.log_filter.to_lowercase();
        let shown: Vec<String> = lines.iter().filter(|l| q.is_empty() || l.to_lowercase().contains(&q)).filter(|l| keep_line(lr.log_level, l)).cloned().collect();
        task_log(ui, if popped { "popped_log" } else { "panel_log" }, &shown, (ui.available_height() - 50.0).max(100.0));
        ui.horizontal(|ui| {
            let r = ui.add(egui::TextEdit::singleline(&mut lr.send).hint_text("Send to the app (r: reload, R: restart)").desired_width(ui.available_width() - 50.0));
            if (r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) || ui.button("Send").clicked() {
                let keys = std::mem::take(&mut lr.send);
                send_keys(&lr.sessions[i], &keys);
            }
        });
    }
}

/// The separate Debug Logs window (the original's DebugLogsWindowV2 on the "flutterflow/debug_logs_window"
/// channel, 0x421d840), opened with "Open in separate window".
fn logs_window(local: &mut LocalRun, editor: &mut Editor, ctx: &egui::Context) {
    if !local.logs_popped {
        return;
    }
    let title = format!("Debug Logs — {}", editor.project.name);
    if local.embed {
        let mut open = true;
        egui::Window::new(RichText::new(&title).strong()).id(egui::Id::new("debug_logs_embedded")).open(&mut open).fixed_size(vec2(620.0, 520.0)).show(ctx, |ui| logs_view(local, ui, true));
        local.logs_popped = open;
        return;
    }
    let builder = egui::ViewportBuilder::default().with_title(&title).with_inner_size([720.0, 560.0]).with_min_inner_size([420.0, 300.0]);
    ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("debug_logs_window"), builder, |vctx, class| {
        if class == egui::ViewportClass::Embedded {
            let mut open = true;
            egui::Window::new(RichText::new("Debug Logs").strong()).open(&mut open).fixed_size(vec2(620.0, 520.0)).show(vctx, |ui| logs_view(local, ui, true));
            local.logs_popped = open;
        } else {
            egui::CentralPanel::default().frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin::same(12))).show(vctx, |ui| logs_view(local, ui, true));
            if vctx.input(|i| i.viewport().close_requested()) {
                local.logs_popped = false;
            }
        }
    });
}

/// The export (or the device list) failed: explain it instead of silently not running.
fn export_problems(lr: &mut LocalRun, ui: &mut Ui, ctx: &egui::Context, xc: &XcodeInfo) {
    let (ex_running, ex_code, ex_lines) = {
        let t = lr.export_task.lock().unwrap();
        (t.running, t.code, t.lines.clone())
    };
    if !ex_running && matches!(ex_code, Some(c) if c != 0) && !lr.last_targets.is_empty() && lr.pending_run.is_none() {
        let mut issues = diagnose(&ex_lines, xc);
        if issues.is_empty() {
            issues.push(Issue {
                title: "The project couldn't be prepared".into(),
                detail: "Exporting the code or fetching its packages failed, so nothing was started. The end of the log is below.".into(),
                fixes: vec![("↻ Try again".into(), Fix::Retry), ("🧹 Clean and try again".into(), Fix::CleanRun), ("Run Flutter Doctor".into(), Fix::Doctor)],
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
        for i in diagnose(&dv_lines, xc) {
            issue_card(lr, ui, ctx, &i, false);
        }
        task_log(ui, "devices_fail_log", &dv_lines[dv_lines.len().saturating_sub(8)..], 110.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Local Run for real, as its Export step runs (`start_export`: flutter create, the generated code, pub get) with
    /// the machine's Flutter SDK, then the app built for the web and Android (`flutter build web`, `flutter build apk
    /// --debug`). `FULLAPP_LOCAL_RUN_DIR` keeps the folder (to serve build/web and see the app start).
    #[test]
    #[ignore = "needs a Flutter SDK with the Android toolchain, and runs it (minutes)"]
    fn local_run_exports_and_builds_the_app() {
        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test(&ctx, crate::core::model::project_from_template("Travel App", "Local Run Check"));
        app.local.sdks = detect_sdks("");
        assert!(!app.local.sdks.is_empty(), "no Flutter SDK found");
        app.local.sdk = 0;
        let dir = std::env::var("FULLAPP_LOCAL_RUN_DIR").map(PathBuf::from)
            .unwrap_or_else(|_| std::env::temp_dir().join(format!("fullapp-local-run-{}", std::process::id())));
        let _ = std::fs::remove_dir_all(&dir);
        app.local.export_dir = dir.display().to_string();
        start_export(&mut app.local, &mut app.editor, &ctx);
        let started = std::time::Instant::now();
        while app.local.export_task.lock().unwrap().running {
            assert!(started.elapsed().as_secs() < 1200, "the export didn't end");
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
        let (code, lines) = { let task = app.local.export_task.lock().unwrap(); (task.code, task.lines.clone()) };
        assert_eq!(code, Some(0), "{}", lines.join("\n"));
        let flutter = app.local.current_sdk().unwrap().path.join("bin/flutter");
        let path = path_env(&app.local.current_sdk().unwrap().path);
        for args in [&["build", "web"][..], &["build", "apk", "--debug"][..]] {
            let out = Command::new(&flutter).args(args).current_dir(&dir).env("PATH", &path).output().unwrap();
            assert!(out.status.success(), "flutter {args:?}:\n{}\n{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        }
        if std::env::var("FULLAPP_LOCAL_RUN_DIR").is_err() { let _ = std::fs::remove_dir_all(&dir); }
    }

    #[test]
    fn sdk_rules() {
        assert!(sdk_archive_url("3.47.8").starts_with(SDK_DOWNLOAD_BASE));
        assert!(sdk_archive_url("3.47.8").ends_with("_3.47.8-stable.zip"));
        assert_eq!(version_status(REQUIRED_FLUTTER).0, "Flutter SDK is ready to use");
        assert_eq!(version_status("3.38.9").0, "Flutter SDK is outdated");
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
        let lines: Vec<String> = ["[!] Flutter is out of date", "[", "  {\"name\": \"iPhone 16e\", \"id\": \"A1\", \"targetPlatform\": \"ios\", \"emulator\": true}", "]"].iter().map(|l| l.to_string()).collect();
        let d = parse_devices(&lines);
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].id, "A1");
        let xc = XcodeInfo::default();
        let gone = diagnose(&["No supported devices found with name or id matching 'A1'.".to_string()], &xc);
        assert_eq!(gone[0].fixes[0].1, Fix::RefreshDevices);
        // The Android build of VocoStar on 2312DRA50G: a package without namespace, named, and re-exporting fixes it.
        let namespace = diagnose(&["   > Namespace not specified. Specify a namespace in the module's build file: /Users/a/.pub-cache/hosted/pub.dev/record-4.4.4/android/build.gradle. See https://d.android.com/r/tools/upgrade-assistant/set-namespace for information about setting the namespace.".to_string(), "Error: Gradle task assembleDebug failed with exit code 1".to_string()], &xc);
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
