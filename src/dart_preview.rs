//! Compiled Flutter preview. The Rust canvas remains an instant layout preview;
//! this path runs the project's actual Dart, including custom code.
use crate::{app::*, localrun::Sdk, model::Project};
use egui::RichText;
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    path::{Component, Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    time::{Duration, Instant},
};

// Installed 7.2.41 main, SHA256 edca4544…: factory 0x10000d154,
// default at 0x10000d280. The constructor 0x10000a854 does not clamp zoom.
// Full Ghidra results and the separately awaited Craft reads are preserved in
// evidence/main-preview-deep20261111; these are not Dart editor zoom limits.
const DEFAULT_PAGE_ZOOM: f64 = f64::from_bits(0x3ff0000000000000);
#[cfg(target_os = "macos")]
const USER_SCRIPT_INJECTION_TIME: isize = 0;
#[cfg(target_os = "macos")]
const USER_SCRIPT_MAIN_FRAME_ONLY: bool = true;
#[cfg(target_os = "macos")]
const WEBVIEW_AUTORESIZING_MASK: usize = 0x12;
#[cfg(target_os = "macos")]
const URL_REQUEST_CACHE_POLICY: usize = 0;
#[cfg(target_os = "macos")]
const URL_REQUEST_TIMEOUT_SECONDS: f64 = f64::from_bits(0x404e000000000000);

/// Native construction supplies 1.0 only when the Double cast is absent or
/// fails. Finite/positive rejection is our WebKit renderer safeguard.
fn renderer_page_zoom(requested: f64) -> f64 {
    if requested.is_finite() && requested > 0.0 {
        requested
    } else {
        DEFAULT_PAGE_ZOOM
    }
}

#[cfg(target_os = "macos")]
fn zoom_control(ui: &mut egui::Ui, zoom: &mut f64) -> bool {
    let before = *zoom;
    ui.horizontal_wrapped(|ui| {
        ui.label("Zoom");
        // The original factory passes a supplied Double through unchanged.
        // Keep positive finite renderer input; do not impose the old 0.5–1.5
        // reconstruction-only bounds. The control's layout/step are adapters.
        ui.add(egui::DragValue::new(zoom)
            .speed(0.01).max_decimals(3).suffix("×"));
        if ui.button("100%").clicked() {
            *zoom = DEFAULT_PAGE_ZOOM;
        }
    });
    *zoom = renderer_page_zoom(*zoom);
    before != *zoom
}

#[derive(Default)]
struct BuildState {
    running: bool,
    lines: Vec<String>,
    result: Option<Result<PathBuf, String>>,
}

#[derive(Default)]
pub struct DartPreview {
    pub open: bool,
    sdks: Vec<Sdk>,
    sdk: usize,
    state: Arc<Mutex<BuildState>>,
    cancel: Arc<AtomicBool>,
    server: Option<PreviewServer>,
    directory: Option<PathBuf>,
    pub url: Option<String>,
    error: Option<String>,
    zoom: f64,
    snapshot: String,
    building_snapshot: String,
    #[cfg(target_os = "macos")]
    native: Option<native::Window>,
}

impl DartPreview {
    pub(crate) fn page_zoom(&self) -> f64 {
        self.zoom
    }

    /// CPU-rendered review state; does not build, open or impersonate a preview.
    pub(crate) fn review_zoom(&mut self, zoom: f64) {
        self.open = true;
        self.zoom = renderer_page_zoom(zoom);
    }
    pub(crate) fn review_build_error(&mut self, message: &str, output: &[&str]) {
        self.error = Some(message.into());
        self.state.lock().unwrap().lines = output.iter().map(|line| line.to_string()).collect();
    }
    pub fn show(&mut self, custom_sdk: &str) {
        self.open = true;
        if self.sdks.is_empty() {
            self.sdks = crate::localrun::detect_sdks(custom_sdk);
        }
        if self.zoom == 0.0 {
            self.zoom = DEFAULT_PAGE_ZOOM;
        }
    }

    fn start(&mut self, project: &Project, ctx: &egui::Context) {
        if self.state.lock().unwrap().running {
            return;
        }
        let Some(sdk) = self.sdks.get(self.sdk).cloned() else {
            return;
        };
        if let Some(Ok(web)) = self.state.lock().unwrap().result.take() {
            if let Some(dir) = web.parent().and_then(Path::parent) {
                let _ = std::fs::remove_dir_all(dir);
            }
        }
        self.error = None;
        self.cancel = Arc::new(AtomicBool::new(false));
        *self.state.lock().unwrap() = BuildState {
            running: true,
            ..Default::default()
        };
        let state = self.state.clone();
        let cancel = self.cancel.clone();
        let project = project.clone();
        self.building_snapshot = serde_json::to_string(&project).unwrap_or_default();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let dir = std::env::temp_dir().join(format!(
                "flowcraft-preview-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
            let mut log = |line: String| {
                let mut state = state.lock().unwrap();
                state.lines.push(line);
                if state.lines.len() > 2000 {
                    state.lines.remove(0);
                }
                ctx.request_repaint();
            };
            let result = build(&project, &sdk.path, &dir, &cancel, &mut log);
            let mut state = state.lock().unwrap();
            let cancelled = cancel.load(Ordering::Relaxed);
            if result.is_err() || cancelled {
                let _ = std::fs::remove_dir_all(&dir);
            }
            state.running = false;
            state.result = Some(if cancelled {
                Err("Preview cancelled.".into())
            } else {
                result
            });
            ctx.request_repaint();
        });
    }

    pub fn stop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
        if let Some(Ok(web)) = self.state.lock().unwrap().result.take() {
            if let Some(dir) = web.parent().and_then(Path::parent) {
                let _ = std::fs::remove_dir_all(dir);
            }
        }
        #[cfg(target_os = "macos")]
        {
            self.native = None;
        }
        self.server = None;
        self.url = None;
        if let Some(dir) = self.directory.take() {
            let _ = std::fs::remove_dir_all(dir);
        }
    }

    pub fn tick(&mut self) {
        let result = self.state.lock().unwrap().result.take();
        let Some(result) = result else {
            return;
        };
        match result {
            Err(error) => self.error = Some(error),
            Ok(web) => match PreviewServer::start(&web) {
                Err(error) => {
                    self.error = Some(format!("Could not start preview: {error}"));
                    let _ = std::fs::remove_dir_all(web.parent().and_then(Path::parent).unwrap());
                }
                Ok(server) => {
                    self.stop();
                    self.directory = web.parent().and_then(Path::parent).map(Path::to_path_buf);
                    self.url = Some(server.url.clone());
                    self.server = Some(server);
                    self.snapshot = self.building_snapshot.clone();
                    self.open_native();
                }
            },
        }
    }

    /// Open an already compiled preview without taking ownership of its files.
    pub fn open_compiled(&mut self, web: &Path) -> Result<(), String> {
        if !web.join("index.html").is_file() {
            return Err("Preview index.html is missing.".into());
        }
        let server = PreviewServer::start(web).map_err(|e| e.to_string())?;
        self.stop();
        self.zoom = DEFAULT_PAGE_ZOOM;
        self.url = Some(server.url.clone());
        self.server = Some(server);
        self.open_native();
        Ok(())
    }

    fn open_native(&mut self) {
        #[cfg(target_os = "macos")]
        if let Some(url) = &self.url {
            match native::Window::open(url, self.zoom) {
                Ok(window) => {
                    self.native = Some(window);
                    self.error = None;
                }
                Err(error) => self.error = Some(error),
            }
        }
    }
}
impl Drop for DartPreview {
    fn drop(&mut self) {
        self.stop();
        // Give the worker time to terminate and reap Flutter on application exit.
        let began = Instant::now();
        while self.state.lock().unwrap().running && began.elapsed() < Duration::from_secs(2) {
            std::thread::sleep(Duration::from_millis(25));
        }
    }
}

/// Test Mode is a workspace entry. This build uses the existing local Dart
/// compiler/server and shows their actual output and failures.
pub fn test_mode_page(app: &mut FlowApp, ui: &mut egui::Ui) {
    app.dart_preview.tick();
    if app.dart_preview.zoom == 0.0 { app.dart_preview.zoom = DEFAULT_PAGE_ZOOM; }
    if app.dart_preview.sdks.is_empty() {
        app.dart_preview.sdks = crate::localrun::detect_sdks(&app.local.custom_sdk);
    }
    let running = app.dart_preview.state.lock().unwrap().running;
    let active = app.dart_preview.url.is_some();
    if let Some(error) = app.dart_preview.error.clone().filter(|_| !running) {
        build_error_page(app, ui, &error);
        return;
    }
    let mut start = false;
    let mut stop = false;
    ui.horizontal_wrapped(|ui| {
        ui.heading("Test Mode");
        ui.hyperlink_to("Docs", "https://docs.flutterflow.io/testing/run-your-app/");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if active || running {
                stop = ui.add(egui::Button::new("End session").fill(RED)).clicked();
            }
        });
    });
    ui.separator();
    if running {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label("Building your app…");
        });
        ui.ctx().request_repaint_after(Duration::from_millis(100));
    } else if let Some(error) = &app.dart_preview.error {
        ui.add_space(28.0);
        ui.heading("Unable to start Test Mode");
        ui.colored_label(RED, error);
        start = ui.button("Retry").clicked();
    } else if let Some(url) = app.dart_preview.url.clone() {
        ui.horizontal_wrapped(|ui| {
            if ui.button("Open in browser").clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab(url));
            }
            #[cfg(target_os = "macos")]
            if ui.button("Floating Window").clicked() {
                app.dart_preview.open_native();
            }
            start = ui.button("Rebuild app").clicked();
            ui.add_enabled(false, egui::Button::new("Hot Reload"))
                .on_disabled_hover_text("This local session uses a compiled web build. Rebuild app to sync changes.");
        });
        if app.dart_preview.snapshot != serde_json::to_string(&app.project).unwrap_or_default() {
            ui.colored_label(YELLOW, "Project changes are ready to sync. Rebuild app to update this session.");
        }
        ui.label("This session runs the exported Flutter app on this computer.");
    } else {
        ui.add_space((ui.available_height() * 0.2).max(20.0));
        ui.vertical_centered(|ui| {
            ui.heading("Test your app");
            ui.label("Build and run your Flutter app in a browser or floating window.");
            ui.add_space(12.0);
            start = ui.add_enabled(!app.dart_preview.sdks.is_empty(), egui::Button::new("Start Test Mode").fill(ACCENT)).clicked();
            if app.dart_preview.sdks.is_empty() {
                ui.colored_label(YELLOW, "A Flutter SDK is required.");
                if ui.button("Set up Flutter in Local Run").clicked() {
                    app.local.open = true;
                    app.local.step = 0;
                }
            }
        });
    }
    if !app.dart_preview.sdks.is_empty() && !running && !active {
        ui.add_space(16.0);
        egui::ComboBox::from_id_salt("test_mode_sdk")
            .selected_text(format!("Flutter {}", app.dart_preview.sdks[app.dart_preview.sdk].version))
            .show_ui(ui, |ui| {
                for (i, sdk) in app.dart_preview.sdks.iter().enumerate() {
                    ui.selectable_value(&mut app.dart_preview.sdk, i, format!("{} · {}", sdk.version, sdk.path.display()));
                }
            });
    }
    ui.add_space(16.0);
    egui::CollapsingHeader::new("Build Output").default_open(running || app.dart_preview.error.is_some()).show(ui, |ui| {
        egui::ScrollArea::vertical().max_height(320.0).stick_to_bottom(true).show(ui, |ui| {
            for line in &app.dart_preview.state.lock().unwrap().lines {
                ui.monospace(line);
            }
        });
    });
    if stop { app.dart_preview.stop(); }
    if start { app.dart_preview.start(&app.project, ui.ctx()); }
}

fn build_error_page(app: &mut FlowApp, ui: &mut egui::Ui, error: &str) {
    let mut stop = false;
    ui.horizontal(|ui| {
        ui.label(RichText::new("▣").size(20.0).color(MUTED));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            stop = ui.add(egui::Button::new("⊗ End session").fill(RED).corner_radius(18)).clicked();
        });
    });
    let width = ui.available_width().min(570.0);
    let offset = (ui.available_width() - width) / 2.0;
    ui.add_space((ui.available_height() * 0.13).max(24.0));
    let mut retry = false;
    let mut fix = false;
    ui.horizontal(|ui| {
        ui.add_space(offset);
        ui.vertical(|ui| {
            ui.set_width(width);
            let (rect, _) = ui.allocate_exact_size(egui::vec2(100.0, 100.0), egui::Sense::hover());
            crate::media::paint(ui.painter(), concat!(env!("CARGO_MANIFEST_DIR"), "/assets/buildFailed.svg"), rect, crate::model::ImageFit::Contain, 0.0);
            ui.add_space(8.0);
            let packages = error.to_lowercase().contains("pub get") || error.to_lowercase().contains("package");
            ui.label(RichText::new(if packages { "Error Getting Packages" } else { "Build Failed" }).size(26.0).strong());
            ui.label(RichText::new("Please make sure there are no errors in your project.").color(MUTED));
            if packages {
                ui.label(RichText::new("•  Check your custom dependencies for version conflicts.").color(MUTED));
                let version = app.dart_preview.sdks.get(app.dart_preview.sdk).map(|sdk| format!(" ({})", sdk.version)).unwrap_or_default();
                ui.label(RichText::new(format!("•  Ensure all packages are compatible with the current Flutter SDK{version}.")).color(MUTED));
            }
            ui.add_space(12.0);
            egui::Frame::new().fill(egui::Color32::from_rgb(35, 24, 25)).stroke(egui::Stroke::new(1.0, RED.gamma_multiply(0.3))).corner_radius(8).inner_margin(12).show(ui, |ui| {
                ui.set_width(width - 26.0);
                ui.label(RichText::new("Error Details").strong());
                ui.label(RichText::new(error).color(MUTED).size(12.0));
            });
            ui.add_space(12.0);
            ui.label(RichText::new("Build Output").strong());
            let lines = app.dart_preview.state.lock().unwrap().lines.join("\n");
            egui::ScrollArea::vertical().id_salt("test_mode_error_output").max_height(180.0).show(ui, |ui| {
                ui.label(RichText::new(&lines).color(MUTED).size(12.0));
            });
            ui.add_space(32.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                retry = ui.add_sized([120.0, 36.0], egui::Button::new("Retry").fill(ACCENT)).clicked();
                fix = ui.add_sized([144.0, 36.0], egui::Button::new("✧ Fix with AI")).clicked();
            });
        });
    });
    if stop { app.dart_preview.stop(); app.dart_preview.error = None; }
    if fix {
        app.ai.open = true;
        app.ai.prompt = format!("Fix this Test Mode build failure.\n\n{error}\n\n{}", app.dart_preview.state.lock().unwrap().lines.join("\n"));
    }
    if retry {
        if app.dart_preview.sdks.is_empty() { app.local.open = true; app.local.step = 0; }
        else { app.dart_preview.start(&app.project, ui.ctx()); }
    }
}

pub fn window(app: &mut FlowApp, ctx: &egui::Context) {
    app.dart_preview.tick();
    if !app.dart_preview.open {
        return;
    }
    let mut open = true;
    let mut build_now = false;
    let mut setup = false;
    let p = &mut app.dart_preview;
    let running = p.state.lock().unwrap().running;
    egui::Window::new("Dart Preview")
        .open(&mut open)
        .default_width(700.0)
        .show(ctx, |ui| {
            ui.label("Run your app with its custom functions, actions and widgets.");
            if p.sdks.is_empty() {
                ui.colored_label(YELLOW, "A Flutter SDK is needed to build this preview.");
                setup = ui.button("Set up Flutter in Local Run").clicked();
            } else {
                egui::ComboBox::from_id_salt("dart_preview_sdk")
                    .selected_text(format!("Flutter {}", p.sdks[p.sdk].version))
                    .show_ui(ui, |ui| {
                        for (i, sdk) in p.sdks.iter().enumerate() {
                            ui.selectable_value(
                                &mut p.sdk,
                                i,
                                format!("{} · {}", sdk.version, sdk.path.display()),
                            );
                        }
                    });
            }
            ui.horizontal_wrapped(|ui| {
                build_now = ui
                    .add_enabled(
                        !running && !p.sdks.is_empty(),
                        egui::Button::new("Build & Open Preview"),
                    )
                    .clicked();
                if running {
                    ui.spinner();
                    if ui.button("Cancel build").clicked() {
                        p.cancel.store(true, Ordering::Relaxed);
                    }
                }
                if let Some(url) = p.url.clone() {
                    #[cfg(target_os = "macos")]
                    if ui.button("Open native window").clicked() {
                        p.open_native();
                    }
                    if ui.button("Open in browser").clicked() {
                        ctx.open_url(egui::OpenUrl::new_tab(&url));
                    }
                    if ui.button("Stop preview").clicked() {
                        p.stop();
                    }
                }
            });
            if p.url.is_some() {
                if p.snapshot != serde_json::to_string(&app.project).unwrap_or_default() {
                    ui.colored_label(
                        YELLOW,
                        "The project has changed. Build again to update the preview.",
                    );
                } else if !running && p.error.is_none() {
                    ui.colored_label(GREEN, "Build succeeded. The preview is ready.");
                }
            }
            // Configure the constructor's pageZoom before the first build too.
            // Global interface scale and this native page zoom are independent.
            #[cfg(target_os = "macos")]
            if zoom_control(ui, &mut p.zoom) {
                if let Some(window) = &p.native {
                    window.set_zoom(p.zoom);
                }
            }
            if let Some(error) = &p.error {
                ui.colored_label(RED, error);
                if p.url.is_some() {
                    ui.label("The last successful build remains available in the browser.");
                }
            }
            egui::CollapsingHeader::new("Build output")
                .default_open(true)
                .show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .max_height(300.0)
                        .stick_to_bottom(true)
                        .show(ui, |ui| {
                            for line in &p.state.lock().unwrap().lines {
                                ui.monospace(line);
                            }
                        });
                });
        });
    app.dart_preview.open = open;
    if setup {
        app.local.open = true;
        app.local.step = 0;
    }
    if build_now {
        app.dart_preview.start(&app.project, ctx);
    }
    if running {
        ctx.request_repaint_after(Duration::from_millis(100));
    }
}

/// Shared by the UI and CLI verification. Export and compile a fresh snapshot,
/// so removed/renamed sources and old successful JS cannot mask Dart errors.
pub fn build(
    project: &Project,
    sdk: &Path,
    dir: &Path,
    cancel: &AtomicBool,
    log: &mut impl FnMut(String),
) -> Result<PathBuf, String> {
    if dir.exists() {
        return Err("The preview build folder must be new.".into());
    }
    // Validate before invoking Flutter; no unresolved definitions become stubs.
    let mut errors = crate::custom::project_errors(project);
    errors.extend(crate::file_editor::project_errors(project));
    if !errors.is_empty() {
        return Err(errors.join("\n"));
    }
    for file in &project.custom_code {
        if let Some(error) = crate::sources::source_error(file, &project.custom_code) {
            return Err(format!("{}: {error}", file.name));
        }
    }
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    run(
        sdk,
        dir,
        &[
            "create",
            "--platforms=web",
            "--no-pub",
            "--empty",
            "--project-name",
            &project.package_name,
            ".",
        ],
        cancel,
        log,
    )?;
    crate::codegen::export(project, dir).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(dir.join("test/widget_test.dart"));
    // Cached dependencies make previews usable offline. Retry online only when
    // the cache cannot satisfy this project's dependencies.
    if run(sdk, dir, &["pub", "get", "--offline"], cancel, log).is_err() {
        if cancel.load(Ordering::Relaxed) {
            return Err("Preview cancelled.".into());
        }
        log("Dependencies are not cached. Trying pub.dev…".into());
        run(sdk, dir, &["pub", "get"], cancel, log)?;
    }
    run(
        sdk,
        dir,
        &[
            "build",
            "web",
            "--release",
            "--no-pub",
            "--no-web-resources-cdn",
            "--no-tree-shake-icons",
        ],
        cancel,
        log,
    )?;
    let web = dir.join("build/web");
    if !web.join("index.html").is_file() || !web.join("main.dart.js").is_file() {
        return Err("Flutter finished without producing the web preview.".into());
    }
    log("Dart compilation succeeded. Preview ready.".into());
    Ok(web)
}

fn run(
    sdk: &Path,
    dir: &Path,
    args: &[&str],
    cancel: &AtomicBool,
    log: &mut impl FnMut(String),
) -> Result<(), String> {
    log(format!("flutter {}", args.join(" ")));
    let mut child = Command::new(sdk.join(if cfg!(windows) {
        "bin/flutter.bat"
    } else {
        "bin/flutter"
    }))
    .arg("--suppress-analytics")
    .args(args)
    .current_dir(dir)
    .env("FLUTTER_SUPPRESS_ANALYTICS", "true")
    .env("CI", "true")
    .env(
        "PATH",
        format!(
            "{}{}{}",
            sdk.join("bin").display(),
            if cfg!(windows) { ";" } else { ":" },
            std::env::var("PATH").unwrap_or_default()
        ),
    )
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()
    .map_err(|e| format!("Could not start Flutter: {e}"))?;
    let (tx, rx) = std::sync::mpsc::channel();
    let output: Vec<Box<dyn Read + Send>> = vec![
        Box::new(child.stdout.take().unwrap()),
        Box::new(child.stderr.take().unwrap()),
    ];
    for stream in output {
        let tx = tx.clone();
        std::thread::spawn(move || {
            for line in BufReader::new(stream).lines().map_while(Result::ok) {
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
    }
    drop(tx);
    let began = Instant::now();
    loop {
        for line in rx.try_iter() {
            log(line);
        }
        if cancel.load(Ordering::Relaxed) || began.elapsed() > Duration::from_secs(600) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(if cancel.load(Ordering::Relaxed) {
                "Preview cancelled."
            } else {
                "Flutter build timed out after 10 minutes."
            }
            .into());
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                // Both pipes close after the child exits; keep final compiler diagnostics.
                for line in rx {
                    log(line);
                }
                return if status.success() {
                    Ok(())
                } else {
                    Err(format!(
                        "Flutter {} failed ({}). See build output.",
                        args[0], status
                    ))
                };
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(error.to_string());
            }
        }
    }
}

/// Loopback-only static server, kept alive exactly as long as its preview.
pub struct PreviewServer {
    pub url: String,
    stop: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}
impl PreviewServer {
    pub fn start(root: &Path) -> std::io::Result<Self> {
        let root = root.canonicalize()?;
        let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))?;
        let address = listener.local_addr()?;
        listener.set_nonblocking(true)?;
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let thread = std::thread::spawn(move || {
            while !flag.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let root = root.clone();
                        // Concurrent reads are needed for Flutter's JS, fonts and CanvasKit.
                        std::thread::spawn(move || {
                            let _ = serve(stream, &root, address.port());
                        });
                    }
                    Err(_) => std::thread::sleep(Duration::from_millis(10)),
                }
            }
        });
        Ok(Self {
            url: format!("http://{address}"),
            stop,
            thread: Some(thread),
        })
    }
}
impl Drop for PreviewServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

fn serve(mut stream: TcpStream, root: &Path, port: u16) -> std::io::Result<()> {
    // macOS accepts inherit the listener's nonblocking flag. Each worker must
    // block while sending large JS/WASM files instead of stopping at WouldBlock.
    stream.set_nonblocking(false)?;
    stream.set_read_timeout(Some(Duration::from_secs(3)))?;
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;
    let mut reader = BufReader::new(&stream);
    let mut request = String::new();
    reader.by_ref().take(16 * 1024).read_line(&mut request)?;
    let mut host = String::new();
    let mut bytes = request.len();
    loop {
        let mut header = String::new();
        reader.read_line(&mut header)?;
        bytes += header.len();
        if bytes > 16 * 1024 {
            return Ok(());
        }
        if header == "\r\n" || header.is_empty() {
            break;
        }
        if let Some((name, value)) = header.split_once(':') {
            if name.eq_ignore_ascii_case("host") {
                host = value.trim().into();
            }
        }
    }
    drop(reader);
    let mut fields = request.split_whitespace();
    let method = fields.next().unwrap_or("");
    let path = fields.next().unwrap_or("");
    let (status, body, content) =
        if host != format!("127.0.0.1:{port}") && host != format!("localhost:{port}") {
            (
                "403 Forbidden",
                b"Local preview only".to_vec(),
                "text/plain",
            )
        } else if method != "GET" && method != "HEAD" {
            ("405 Method Not Allowed", vec![], "text/plain")
        } else if let Some(file) = resolve_path(root, path) {
            match std::fs::read(&file) {
                Ok(body) => (
                    "200 OK",
                    body,
                    match file.extension().and_then(|v| v.to_str()).unwrap_or("") {
                        "html" => "text/html; charset=utf-8",
                        "js" => "text/javascript",
                        "wasm" => "application/wasm",
                        "json" => "application/json",
                        "css" => "text/css",
                        "png" => "image/png",
                        "jpg" | "jpeg" => "image/jpeg",
                        "svg" => "image/svg+xml",
                        "ttf" => "font/ttf",
                        "otf" => "font/otf",
                        _ => "application/octet-stream",
                    },
                ),
                Err(_) => ("404 Not Found", vec![], "text/plain"),
            }
        } else {
            ("404 Not Found", vec![], "text/plain")
        };
    write!(stream, "HTTP/1.1 {status}\r\nContent-Type: {content}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n", body.len())?;
    if method != "HEAD" {
        stream.write_all(&body)?;
    }
    Ok(())
}

fn resolve_path(root: &Path, request: &str) -> Option<PathBuf> {
    let path = request.split(['?', '#']).next()?.strip_prefix('/')?;
    let mut decoded = Vec::new();
    let mut bytes = path.bytes();
    while let Some(b) = bytes.next() {
        decoded.push(if b == b'%' {
            let hex = [bytes.next()?, bytes.next()?];
            u8::from_str_radix(std::str::from_utf8(&hex).ok()?, 16).ok()?
        } else {
            b
        });
    }
    let path = std::str::from_utf8(&decoded).ok()?;
    if path.contains(['\0', '\\']) {
        return None;
    }
    let relative = Path::new(if path.is_empty() { "index.html" } else { path });
    if relative
        .components()
        .any(|c| !matches!(c, Component::Normal(_)))
    {
        return None;
    }
    let file = root.join(relative).canonicalize().ok()?;
    (file.starts_with(root) && file.is_file()).then_some(file)
}

#[cfg(target_os = "macos")]
mod native;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn streams_complete_large_flutter_assets() {
        let root = std::env::temp_dir().join(format!(
            "flowcraft-large-preview-test-{}", std::process::id()
        ));
        std::fs::create_dir_all(&root).unwrap();
        let payload: Vec<u8> = (0..8 * 1024 * 1024).map(|i| (i % 251) as u8).collect();
        std::fs::write(root.join("canvaskit.wasm"), &payload).unwrap();
        let server = PreviewServer::start(&root).unwrap();
        let address = server.url.trim_start_matches("http://");
        let mut stream = TcpStream::connect(address).unwrap();
        stream.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
        write!(stream, "GET /canvaskit.wasm HTTP/1.1\r\nHost: {address}\r\n\r\n").unwrap();
        let mut response = Vec::new();
        stream.read_to_end(&mut response).unwrap();
        drop(server);
        std::fs::remove_dir_all(root).unwrap();
        let header_end = response.windows(4).position(|w| w == b"\r\n\r\n").unwrap() + 4;
        let headers = std::str::from_utf8(&response[..header_end]).unwrap();
        assert!(headers.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(headers.contains(&format!("Content-Length: {}\r\n", payload.len())));
        let body = &response[header_end..];
        assert_eq!(body.len(), payload.len(), "Flutter asset was truncated");
        assert_eq!(body, payload);
    }

    #[test]
    fn serves_flutter_assets_without_traversal_or_host_rebinding() {
        let root =
            std::env::temp_dir().join(format!("flowcraft-server-test-{}", std::process::id()));
        std::fs::create_dir_all(root.join("assets")).unwrap();
        std::fs::write(root.join("index.html"), "preview").unwrap();
        std::fs::write(root.join("assets/font name.ttf"), [1, 2, 3]).unwrap();
        std::fs::write(root.join("main.dart.js"), "startApp();").unwrap();
        std::fs::write(root.join("canvaskit.wasm"), b"\0asm\x01\0\0\0").unwrap();
        let server = PreviewServer::start(&root).unwrap();
        let address = server.url.trim_start_matches("http://").to_string();
        let request = |method, path, host: &str| {
            let mut stream = TcpStream::connect(&address).unwrap();
            write!(stream, "{method} {path} HTTP/1.1\r\nHost: {host}\r\n\r\n").unwrap();
            let mut response = String::new();
            stream.read_to_string(&mut response).unwrap();
            response
        };
        let index = request("GET", "/", &address);
        assert!(index.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(index.ends_with("preview"));
        for (path, content_type) in [
            ("/assets/font%20name.ttf?v=1", "font/ttf"),
            ("/main.dart.js", "text/javascript"),
            ("/canvaskit.wasm", "application/wasm"),
        ] {
            let response = request("GET", path, &address);
            assert!(response.starts_with("HTTP/1.1 200 OK\r\n"), "{path}");
            assert!(response.contains(&format!("Content-Type: {content_type}\r\n")), "{path}");
            assert!(response.contains("Cache-Control: no-store\r\n"), "{path}");
        }
        let head = request("HEAD", "/?cache=1", &address);
        assert!(head.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(head.contains("Content-Length: 7\r\n"));
        assert!(head.ends_with("\r\n\r\n"));
        assert!(request("POST", "/", &address).starts_with("HTTP/1.1 405 Method Not Allowed\r\n"));
        for path in [
            "/../Cargo.toml",
            "/%2e%2e/Cargo.toml",
            "/%2fetc/passwd",
            "/%00",
            "/missing.js",
        ] {
            assert!(request("GET", path, &address).contains("404 Not Found"), "{path}");
        }
        assert!(request("GET", "/", "example.com").contains("403 Forbidden"));
        drop(server);
        // Stopped: nothing serves this preview any more. The port is free again, and another test running at the same
        // time may have been given it since (connecting alone then succeeded: the test failed now and then under load).
        if let Ok(mut stream) = TcpStream::connect(&address) {
            stream.set_read_timeout(Some(Duration::from_secs(1))).unwrap();
            let _ = write!(stream, "GET / HTTP/1.1\r\nHost: {address}\r\n\r\n");
            let mut response = String::new();
            let _ = stream.read_to_string(&mut response);
            assert!(!response.ends_with("preview"), "the stopped server still answers");
        }
        let _ = std::fs::remove_dir_all(root);
    }
    #[test]
    fn preview_paths_decode_assets_and_reject_escape_paths() {
        let root = std::env::temp_dir().join(format!("flowcraft-path-test-{}", std::process::id()));
        std::fs::create_dir_all(root.join("assets")).unwrap();
        std::fs::write(root.join("index.html"), "preview").unwrap();
        std::fs::write(root.join("assets/font name.ttf"), "font").unwrap();
        let canonical = root.canonicalize().unwrap();
        assert_eq!(
            resolve_path(&canonical, "/"),
            Some(canonical.join("index.html"))
        );
        assert_eq!(
            resolve_path(&canonical, "/assets/font%20name.ttf?v=1"),
            Some(canonical.join("assets/font name.ttf"))
        );
        for path in [
            "/../Cargo.toml",
            "/%2e%2e/Cargo.toml",
            "/%2fetc/passwd",
            "/%00",
            "/missing.js",
            "/bad%",
            "/bad%xx",
        ] {
            assert_eq!(resolve_path(&canonical, path), None, "{path}");
        }
        let _ = std::fs::remove_dir_all(root);
    }
    #[test]
    fn missing_custom_functions_fail_before_flutter_is_started() {
        let mut project = crate::custom::sample_project();
        project.custom_code.retain(|f| f.category != "Functions");
        let error = build(
            &project,
            Path::new("/no-sdk"),
            &std::env::temp_dir().join("unused-preview"),
            &AtomicBool::new(false),
            &mut |_| {},
        )
        .unwrap_err();
        assert!(
            error.contains("greeting") && error.contains("no definition"),
            "{error}"
        );
    }
    #[test]
    fn failed_build_keeps_the_snapshot_of_the_last_successful_preview() {
        let mut preview = DartPreview::default();
        preview.snapshot = "previous successful project".into();
        preview.building_snapshot = "changed project with a Dart error".into();
        preview.state.lock().unwrap().result = Some(Err("Method not found: greeting".into()));
        preview.tick();
        assert_eq!(preview.snapshot, "previous successful project");
        assert_eq!(preview.error.as_deref(), Some("Method not found: greeting"));
        assert!(preview.url.is_none());
    }
    #[test]
    fn changing_projects_discards_a_completed_but_unopened_preview() {
        let root =
            std::env::temp_dir().join(format!("flowcraft-unopened-test-{}", std::process::id()));
        let web = root.join("build/web");
        std::fs::create_dir_all(&web).unwrap();
        let mut preview = DartPreview::default();
        preview.state.lock().unwrap().result = Some(Ok(web));
        preview.stop();
        preview.tick();
        assert!(preview.url.is_none());
        assert!(!root.exists());
    }
}
