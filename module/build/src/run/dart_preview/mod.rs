//! Compiled Flutter preview. The Rust canvas remains an instant layout preview;
//! this path runs the project's actual Dart, including custom code.
use crate::{studio::*, run::localrun::Sdk, core::model::Project, editor::preview::PreviewKind};
use egui::{vec2, Color32, RichText};
use crate::ai::builder::AiBuilder;
use crate::editor::canvas::CanvasView;
use crate::editor::Editor;
use crate::run::localrun::LocalRun;
use crate::editor::preview::PreviewState;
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

#[derive(Clone)]
pub struct RunVersion {
    /// Local date and time of the build, as the menu lists it.
    pub at: String,
    /// The loopback link the session serves.
    pub url: String,
    /// The same build on the local network (phone), when one is reachable.
    pub share_url: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum OpenWhenBuilt {
    /// Test Mode shows the device in its own session page.
    #[default]
    None,
    /// The default browser, as FlutterFlow's Run Mode.
    Browser,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TestPanel {
    #[default]
    None,
    Tree,
    Debug,
    Errors,
    Info,
    Settings,
    Qr,
}

pub struct TestMode {
    pub autostart: bool,
    pub confirm_end: bool,
    pub panel: TestPanel,
    pub tree_query: String,
    pub debug_query: String,
    pub highlight: Option<u64>,
    pub inspect: bool,
    pub auto_sync: bool,
    pub sync_due: Option<f64>,
    pub run_more_open: bool,
    pub new_mode: bool,
}

impl Default for TestMode {
    fn default() -> Self {
        TestMode {
            autostart: false,
            confirm_end: false,
            panel: TestPanel::None,
            tree_query: String::new(),
            debug_query: String::new(),
            highlight: None,
            inspect: false,
            auto_sync: true,
            sync_due: None,
            run_more_open: false,
            new_mode: true,
        }
    }
}

impl TestMode {
    pub fn open(&mut self, editor: &mut crate::editor::Editor) {
        editor.left = LeftTab::TestMode;
        self.autostart = true;
        self.confirm_end = false;
    }

    pub fn clear_session(&mut self) {
        self.confirm_end = false;
        self.panel = TestPanel::None;
        self.sync_due = None;
        self.run_more_open = false;
        self.highlight = None;
        self.inspect = false;
        self.tree_query.clear();
        self.debug_query.clear();
    }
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
    /// Run versions of this process, newest first (RunModeMenu's list).
    pub versions: Vec<RunVersion>,
    /// What to do with the compiled app when the build finishes.
    auto_open: OpenWhenBuilt,
    error: Option<String>,
    zoom: f64,
    snapshot: String,
    building_snapshot: String,
    /// The project being compiled (its local backend's configuration goes beside the app).
    building_project: Option<Project>,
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
            self.sdks = crate::run::localrun::detect_sdks(custom_sdk);
        }
        if self.zoom == 0.0 {
            self.zoom = DEFAULT_PAGE_ZOOM;
        }
    }

    /// Run Mode starts the same local web build without switching the workspace to Test Mode.
    pub fn begin(&mut self, project: &Project, ctx: &egui::Context, custom_sdk: &str, open_when_built: OpenWhenBuilt) -> bool {
        if self.sdks.is_empty() {
            self.sdks = crate::run::localrun::detect_sdks(custom_sdk);
        }
        if self.sdks.is_empty() { return false; }
        self.auto_open = open_when_built;
        self.start(project, ctx);
        true
    }

    pub fn versions(&self) -> &[RunVersion] { &self.versions }

    /// The link a phone on the same network can open (falls back to the loopback link).
    pub fn share_link(&self) -> Option<String> {
        self.server.as_ref().and_then(|s| s.share_url.clone()).or_else(|| self.url.clone())
    }

    /// Whether the running compiled session was built from the current project.
    pub fn is_synced(&self, project: &Project) -> bool {
        self.snapshot == serde_json::to_string(project).unwrap_or_default()
    }

    pub fn building(&self) -> bool { self.state.lock().unwrap().running }

    /// Test Mode's floating-window button: the compiled app in its own window (macOS).
    pub fn open_floating(&mut self) { self.open_native(); }

    fn record_version(&mut self) {
        let Some(url) = self.url.clone() else { return };
        let share_url = self.server.as_ref().and_then(|s| s.share_url.clone());
        let at = std::process::Command::new("date")
            .arg("+%a, %b %e, %I:%M %p")
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Just now".into());
        self.versions.insert(0, RunVersion { at, url, share_url });
        self.versions.truncate(8);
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
        // The local backend starts while the app compiles (crate::run::local_backend).
        if crate::run::local_backend::firebase(&project) || crate::run::local_backend::supabase(&project) {
            crate::run::local_backend::shared::start(&project, false);
        }
        self.building_project = Some(project.clone());
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let dir = std::env::temp_dir().join(format!(
                "fullapp-preview-{}-{}",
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
            Ok(web) => match {
                // The local backend's ports beside the app (crate::run::local_backend).
                if let Some(project) = &self.building_project { crate::run::local_backend::shared::give_config(project, &web); }
                PreviewServer::start(&web)
            } {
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
                    match self.auto_open {
                        OpenWhenBuilt::Browser => self.open_in_browser(),
                        OpenWhenBuilt::None => {}
                    }
                    self.record_version();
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
        self.record_version();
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

    /// Run Mode's outcome: the default browser, not the editor's floating window.
    fn open_in_browser(&self) {
        if let Some(url) = &self.url {
            open_in_browser(url);
        }
    }
}

/// The default browser on `url` (Run Mode, Test Live).
pub(crate) fn open_in_browser(url: &str) -> bool {
    #[cfg(target_os = "macos")]
    let mut command = Command::new("open");
    #[cfg(target_os = "linux")]
    let mut command = Command::new("xdg-open");
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    return false;
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    {
        // Reaped by a thread of its own: an opener left unwaited stays a zombie until FullApp quits.
        match command.arg(url).stdout(Stdio::null()).stderr(Stdio::null()).spawn() {
            Ok(mut child) => {
                std::thread::spawn(move || child.wait());
                true
            }
            Err(_) => false,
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

/// Test Mode is a workspace entry. The purple Test button starts a local session: the device below is the
/// builder's live renderer, and the compiled Flutter web build runs beside it (browser or floating window).
pub fn test_mode_page(local: &mut LocalRun, ai: &mut AiBuilder, canvas: &mut CanvasView, preview: &mut PreviewState, test_mode: &mut TestMode, dart_preview: &mut DartPreview, editor: &mut Editor, ui: &mut egui::Ui) {
    dart_preview.tick();
    if dart_preview.zoom == 0.0 { dart_preview.zoom = DEFAULT_PAGE_ZOOM; }
    if dart_preview.sdks.is_empty() {
        dart_preview.sdks = crate::run::localrun::detect_sdks(&local.custom_sdk);
    }
    let running = dart_preview.state.lock().unwrap().running;
    // The toolbar's Test button asked for a session: start it now that the page is laid out.
    let autostart = std::mem::take(&mut test_mode.autostart);
    if autostart && preview.running.is_none() && !running && dart_preview.error.is_none() {
        if dart_preview.sdks.is_empty() {
            local.open = true;
            local.step = 0;
        } else {
            preview.start_test(editor, canvas.dark);
            dart_preview.begin(&editor.project, ui.ctx(), &local.custom_sdk, OpenWhenBuilt::None);
        }
    }
    if let Some(error) = dart_preview.error.clone().filter(|_| !running) {
        build_error_page(local, ai, dart_preview, editor, ui, &error);
        return;
    }
    if preview.running.is_some() && preview.kind == PreviewKind::Test {
        session(local, ai, canvas, preview, test_mode, dart_preview, editor, ui);
        return;
    }

    // No active session (Test Mode's entry panel): New Session at the top right and the two centred lines.
    let mut start = false;
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(egui::Button::new(RichText::new("New Session").color(Color32::WHITE).size(13.0)).fill(ACCENT)
                .corner_radius(7).min_size(vec2(118.0, 30.0))).clicked() {
                start = true;
            }
            if (dart_preview.url.is_some() || dart_preview.building())
                && ui.add(egui::Button::new(RichText::new("Resume session").size(12.5))
                    .corner_radius(7).min_size(vec2(126.0, 30.0))).clicked() {
                preview.start_test(editor, canvas.dark);
            }
        });
    });
    let area = ui.available_rect_before_wrap();
    let cy = area.top() + (area.height() * 0.38).max(70.0);
    let font = |size: f32, bold: bool| egui::FontId::new(size, egui::FontFamily::Name(if bold { "storyboard-bold" } else { "storyboard" }.into()));
    ui.painter().text(egui::pos2(area.center().x, cy), egui::Align2::CENTER_CENTER, "No active session", font(15.0, true), TEXT);
    ui.painter().text(egui::pos2(area.center().x, cy + 25.0), egui::Align2::CENTER_CENTER,
        "Click \"New Session\" to start a fresh test mode session", font(13.0, false), MUTED);
    if dart_preview.sdks.is_empty() {
        ui.add_space((cy - ui.cursor().min.y).max(0.0) + 52.0);
        ui.vertical_centered(|ui| {
            ui.colored_label(YELLOW, "A Flutter SDK is required.");
            if ui.button("Set up Flutter in Local Run").clicked() {
                local.open = true;
                local.step = 0;
            }
        });
    }
    if start {
        if dart_preview.sdks.is_empty() {
            local.open = true;
            local.step = 0;
        } else {
            preview.start_test(editor, canvas.dark);
            dart_preview.begin(&editor.project, ui.ctx(), &local.custom_sdk, OpenWhenBuilt::None);
        }
    }
}

/// The running Test Mode session: FlutterFlow's session toolbar, then the device and its app.
fn session(local: &mut LocalRun, ai: &mut AiBuilder, canvas: &mut CanvasView, preview: &mut PreviewState, test_mode: &mut TestMode, dart_preview: &mut DartPreview, editor: &mut Editor, ui: &mut egui::Ui) {
    let running = dart_preview.state.lock().unwrap().running;
    let full = ui.available_rect_before_wrap();
    let bar = egui::Rect::from_min_size(full.min, egui::vec2(full.width(), 52.0));
    let cy = bar.center().y;
    let panel = ui.painter().clone();
    panel.rect_filled(bar, 0.0, BG);
    panel.line_segment([egui::pos2(full.left(), bar.bottom()), egui::pos2(full.right(), bar.bottom())], egui::Stroke::new(1.0, BORDER));

    // "Pauses in ∞" (paid sessions do not expire), as the original's session pill.
    let pause = egui::Rect::from_min_size(egui::pos2(full.left() + 12.0, cy - 15.0), egui::vec2(136.0, 30.0));
    panel.rect(pause, egui::CornerRadius::same(15), PANEL2, egui::Stroke::new(1.0, BORDER), egui::StrokeKind::Inside);
    panel.text(pause.left_center() + egui::vec2(13.0, 0.0), egui::Align2::LEFT_CENTER,
        crate::render::nav_icons::glyph("timer").to_string(), crate::render::nav_icons::font(14.0), MUTED);
    panel.text(pause.left_center() + egui::vec2(32.0, 0.0), egui::Align2::LEFT_CENTER,
        "Pauses in ∞", egui::FontId::proportional(12.5), TEXT);
    panel.text(pause.right_center() - egui::vec2(12.0, 0.0), egui::Align2::RIGHT_CENTER,
        crate::studio::LUCIDE_CHEVRON_DOWN.to_string(), egui::FontId::new(12.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
    let pause_resp = ui.interact(pause, egui::Id::new("test-session-pauses"), egui::Sense::click());
    egui::Popup::menu(&pause_resp).show(|ui| {
        ui.set_min_width(250.0);
        ui.label(RichText::new("Test session").strong().color(TEXT));
        ui.label(RichText::new("Paying users' sessions don't expire while in use.").size(12.0).color(MUTED));
    });
    if session_icon(ui, egui::pos2(pause.right() + 26.0, cy), crate::render::nav_icons::glyph("desktop_windows"), "Open the running app in a floating window", false) {
        if dart_preview.url.is_some() {
            #[cfg(target_os = "macos")]
            dart_preview.open_floating();
            #[cfg(not(target_os = "macos"))]
            if let Some(url) = dart_preview.url.clone() { ui.ctx().open_url(egui::OpenUrl::new_tab(url)); }
        } else {
            editor.toast("Start a session first: the compiled app is not ready yet.");
        }
    }

    // Device pill, centred like the original's.
    let dev = canvas.current_device();
    let devrect = egui::Rect::from_center_size(egui::pos2(full.center().x, cy), egui::vec2(196.0, 30.0));
    panel.rect(devrect, egui::CornerRadius::same(15), PANEL2, egui::Stroke::new(1.0, BORDER), egui::StrokeKind::Inside);
    panel.text(devrect.left_center() + egui::vec2(14.0, 0.0), egui::Align2::LEFT_CENTER,
        crate::render::nav_icons::glyph("phone_iphone").to_string(), crate::render::nav_icons::font(15.0), TEXT);
    panel.text(devrect.left_center() + egui::vec2(34.0, 0.0), egui::Align2::LEFT_CENTER,
        dev.name, egui::FontId::proportional(12.5), TEXT);
    panel.text(devrect.right_center() - egui::vec2(13.0, 0.0), egui::Align2::RIGHT_CENTER,
        crate::studio::LUCIDE_CHEVRON_DOWN.to_string(), egui::FontId::new(12.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
    let dev_resp = ui.interact(devrect, egui::Id::new("test-session-device"), egui::Sense::click());
    egui::Popup::menu(&dev_resp).show(|ui| crate::editor::canvas::device_menu(canvas, ui));

    // Right controls: hot reload, hot restart, brightness, zoom, then the red End session.
    let mut right = full.right() - 12.0;
    let end = egui::Rect::from_min_size(egui::pos2(right - 128.0, cy - 15.0), egui::vec2(128.0, 30.0));
    panel.rect(end, egui::CornerRadius::same(15), RED, egui::Stroke::NONE, egui::StrokeKind::Inside);
    panel.text(end.left_center() + egui::vec2(17.0, 0.0), egui::Align2::LEFT_CENTER,
        crate::studio::LUCIDE_X.to_string(), egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), Color32::WHITE);
    panel.text(end.left_center() + egui::vec2(35.0, 0.0), egui::Align2::LEFT_CENTER,
        "End session", egui::FontId::proportional(12.5), Color32::WHITE);
    if ui.interact(end, egui::Id::new("test-session-end"), egui::Sense::click()).on_hover_text("End session").clicked() {
        test_mode.confirm_end = true;
    }
    right = end.left() - 14.0;
    let zoom_out = egui::Rect::from_center_size(egui::pos2(right - 12.0, cy), egui::vec2(24.0, 26.0));
    panel.text(zoom_out.center(), egui::Align2::CENTER_CENTER, "−", egui::FontId::proportional(15.0), TEXT);
    if ui.interact(zoom_out, egui::Id::new("test-session-zoom-out"), egui::Sense::click()).on_hover_text("Zoom out").clicked() {
        preview.zoom = (preview.zoom - 0.25).max(0.25);
    }
    right -= 26.0;
    let fit = egui::Rect::from_center_size(egui::pos2(right - 20.0, cy), egui::vec2(40.0, 26.0));
    panel.text(fit.center(), egui::Align2::CENTER_CENTER, "Fit", egui::FontId::proportional(12.0), TEXT);
    if ui.interact(fit, egui::Id::new("test-session-fit"), egui::Sense::click()).clicked() { preview.zoom = 1.0; }
    right -= 40.0;
    let zoom_in = egui::Rect::from_center_size(egui::pos2(right - 12.0, cy), egui::vec2(24.0, 26.0));
    panel.text(zoom_in.center(), egui::Align2::CENTER_CENTER, "+", egui::FontId::proportional(15.0), TEXT);
    if ui.interact(zoom_in, egui::Id::new("test-session-zoom-in"), egui::Sense::click()).on_hover_text("Zoom in").clicked() {
        preview.zoom = (preview.zoom + 0.25).min(2.0);
    }
    right -= 34.0;
    if session_icon(ui, egui::pos2(right - 14.0, cy), if canvas.dark { crate::studio::LUCIDE_SUN } else { crate::studio::LUCIDE_MOON }, if canvas.dark { "Switch to light mode" } else { "Switch to dark mode" }, canvas.dark) {
        canvas.dark = !canvas.dark;
    }
    right -= 34.0;
    if session_icon(ui, egui::pos2(right - 14.0, cy), crate::studio::LUCIDE_ROTATE_CW, "Hot restart", false) {
        preview.start_test(editor, canvas.dark);
        dart_preview.begin(&editor.project, ui.ctx(), &local.custom_sdk, OpenWhenBuilt::None);
    }
    right -= 34.0;
    let hot = running;
    if session_icon(ui, egui::pos2(right - 14.0, cy), crate::studio::LUCIDE_ZAP, if hot { "Building…" } else { "Hot reload" }, hot) && !hot {
        // Keep the running device and its navigation; only the compiled web build is refreshed.
        dart_preview.begin(&editor.project, ui.ctx(), &local.custom_sdk, OpenWhenBuilt::None);
        editor.toast("Hot reload: rebuilding the local session…");
    }

    // The device, without Preview Mode's header.
    let body = egui::Rect::from_min_max(egui::pos2(full.left(), bar.bottom() + 1.0), full.max);
    // Inspect Mode: a click in the running app selects the widget under the pointer and jumps to the builder.
    // Checked before the preview handles the click, using the previous frame's placed widgets.
    if test_mode.inspect && ui.ctx().input(|i| i.pointer.primary_clicked()) {
        if let Some(pos) = ui.ctx().input(|i| i.pointer.interact_pos()).filter(|p| body.contains(*p)) {
            let hit = ui.ctx().data(|d| d.get_temp::<Vec<crate::render::Placed>>(egui::Id::new("canvas_placed")))
                .and_then(|placed| placed.into_iter().filter(|p| p.rect.contains(pos)).max_by_key(|p| p.depth));
            if let Some(hit) = hit {
                editor.selected = Some(hit.id);
                test_mode.highlight = Some(hit.id);
            }
            preview.running = None;
            preview.kind = PreviewKind::Preview;
            editor.left = LeftTab::Pages;
            test_mode.inspect = false;
            editor.toast("Widget selected in the UI Builder.");
            return;
        }
    }
    ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| crate::editor::canvas::preview_body(canvas, preview, dart_preview, editor, ui));
    crate::editor::canvas::preview_quick_toggles(canvas, ui, full);
    // Secondary toolbar: Widget Tree, Inspect, Debug Info, Errors, Info, Settings, QR.
    let tools_width = 7.0 * 31.0 + 16.0;
    let tools_y = bar.bottom() + 22.0;
    let tools_bg = egui::Rect::from_center_size(egui::pos2(full.left() + 12.0 + tools_width / 2.0, tools_y), egui::vec2(tools_width, 34.0));
    panel.rect(tools_bg, egui::CornerRadius::same(17), PANEL2, egui::Stroke::new(1.0, BORDER), egui::StrokeKind::Inside);
    let mut tx = tools_bg.left() + 15.0;
    let mut tool = |ui: &mut egui::Ui, glyph: &str, tip: &str, active: bool| -> bool {
        let ch = crate::render::nav_icons::glyph(glyph);
        let hit = session_icon(ui, egui::pos2(tx, tools_y), ch, tip, active);
        tx += 31.0;
        hit
    };
    if tool(ui, "account_tree", "Widget Tree", test_mode.panel == TestPanel::Tree) {
        test_mode.panel = if test_mode.panel == TestPanel::Tree { TestPanel::None } else { TestPanel::Tree };
    }
    if tool(ui, "my_location", "Inspect Mode", test_mode.inspect) {
        test_mode.inspect = !test_mode.inspect;
    }
    if tool(ui, "bug_report", "Debug Info", test_mode.panel == TestPanel::Debug) {
        test_mode.panel = if test_mode.panel == TestPanel::Debug { TestPanel::None } else { TestPanel::Debug };
    }
    if tool(ui, "warning_amber", "Errors", test_mode.panel == TestPanel::Errors) {
        test_mode.panel = if test_mode.panel == TestPanel::Errors { TestPanel::None } else { TestPanel::Errors };
    }
    if tool(ui, "info_outline", "Session info", test_mode.panel == TestPanel::Info) {
        test_mode.panel = if test_mode.panel == TestPanel::Info { TestPanel::None } else { TestPanel::Info };
    }
    if tool(ui, "settings", "Session settings", test_mode.panel == TestPanel::Settings) {
        test_mode.panel = if test_mode.panel == TestPanel::Settings { TestPanel::None } else { TestPanel::Settings };
    }
    if tool(ui, "qr_code_2", "Test Mode on your phone", test_mode.panel == TestPanel::Qr) {
        test_mode.panel = if test_mode.panel == TestPanel::Qr { TestPanel::None } else { TestPanel::Qr };
    }


    if let Some(id) = test_mode.highlight {
        let rect = ui.ctx().data(|d| d.get_temp::<Vec<crate::render::Placed>>(egui::Id::new("canvas_placed")))
            .and_then(|placed| placed.into_iter().filter(|p| p.id == id).max_by_key(|p| p.depth).map(|p| p.rect));
        if let Some(rect) = rect {
            ui.painter().rect_stroke(rect.expand(1.0), egui::CornerRadius::same(2), egui::Stroke::new(2.0, ACCENT_HI), egui::StrokeKind::Outside);
        }
    }

    if test_mode.panel != TestPanel::None {
        test_panel(ai, canvas, preview, test_mode, dart_preview, editor, ui, full, tools_bg.bottom() + 8.0);
    }

    if test_mode.confirm_end {
        let mut keep = false;
        let mut end_now = false;
        egui::Modal::new(egui::Id::new("test-mode-end")).frame(egui::Frame::new().fill(PANEL).stroke(egui::Stroke::new(1.0, BORDER)).corner_radius(12).inner_margin(egui::Margin::same(20))).show(ui.ctx(), |ui| {
            ui.set_width(360.0);
            ui.label(RichText::new("End this test session?").size(15.0).strong().color(TEXT));
            ui.add_space(6.0);
            ui.label(RichText::new("The running app stops, and its phone link stops working.").size(12.5).color(MUTED));
            ui.add_space(14.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new(RichText::new("End session").color(Color32::WHITE)).fill(RED).corner_radius(7)).clicked() {
                    end_now = true;
                }
                if ui.button("Keep testing").clicked() {
                    keep = true;
                }
            });
        });
        if keep {
            test_mode.confirm_end = false;
        }
        if end_now {
            test_mode.confirm_end = false;
            preview.running = None;
            preview.kind = PreviewKind::Preview;
            test_mode.panel = TestPanel::None;
            test_mode.highlight = None;
            test_mode.sync_due = None;
            dart_preview.stop();
        }
        if ui.ctx().input(|i| i.key_pressed(egui::Key::Escape)) {
            test_mode.confirm_end = false;
        }
    }
}

fn session_icon(ui: &mut egui::Ui, center: egui::Pos2, ch: char, tip: &str, active: bool) -> bool {
    let r = egui::Rect::from_center_size(center, egui::vec2(28.0, 28.0));
    let resp = ui.interact(r, egui::Id::new(("test-session-icon", center.x as i32, tip)), egui::Sense::click());
    if active { ui.painter().rect_filled(r, 6, ACCENT); } else if resp.hovered() { ui.painter().rect_filled(r, 6, PANEL2); }
    ui.painter().text(center, egui::Align2::CENTER_CENTER, ch.to_string(), crate::render::nav_icons::font(17.0), if active { Color32::WHITE } else { TEXT });
    resp.on_hover_text(tip).clicked()
}

fn test_panel(ai: &mut AiBuilder, canvas: &mut CanvasView, preview: &mut PreviewState, test_mode: &mut TestMode, dart_preview: &mut DartPreview, editor: &mut Editor, ui: &mut egui::Ui, full: egui::Rect, top: f32) {
    let rect = egui::Rect::from_min_max(egui::pos2(full.left() + 12.0, top), egui::pos2(full.left() + 332.0, full.bottom() - 62.0));
    ui.painter().rect(rect, egui::CornerRadius::same(10), PANEL, egui::Stroke::new(1.0, BORDER), egui::StrokeKind::Inside);
    let inner = rect.shrink(12.0);
    let title = match test_mode.panel {
        TestPanel::Tree => "Widget Tree",
        TestPanel::Debug => "Debug Info",
        TestPanel::Errors => "Errors & Logs",
        TestPanel::Info => "Session Info",
        TestPanel::Settings => "Session Settings",
        TestPanel::Qr => "Test Mode on Mobile",
        TestPanel::None => return,
    };
    let mut close = false;
    ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
        ui.set_clip_rect(inner);
        ui.horizontal(|ui| {
            ui.label(RichText::new(title).size(13.5).strong().color(TEXT));
            if test_mode.panel == TestPanel::Tree {
                if ui.small_button("Open in UI Builder").clicked() {
                    preview.running = None;
                    preview.kind = PreviewKind::Preview;
                    editor.left = LeftTab::Pages;
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new(RichText::new(crate::studio::LUCIDE_X.to_string()).font(egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())))).frame(false)).clicked() { close = true; }
            });
        });
        ui.separator();
        match test_mode.panel {
            TestPanel::Tree => tree_panel(ai, preview, test_mode, editor, ui),
            TestPanel::Debug => debug_panel(preview, test_mode, editor, ui),
            TestPanel::Errors => errors_panel(ai, preview, editor, ui),
            TestPanel::Info => info_panel(dart_preview, editor, ui),
            TestPanel::Settings => settings_panel(canvas, test_mode, ui),
            TestPanel::Qr => qr_panel(dart_preview, ui),
            TestPanel::None => {}
        }
    });
    if close { test_mode.panel = TestPanel::None; }
}

fn tree_rows(node: &crate::core::model::Node, depth: usize, query: &str, out: &mut Vec<(u64, usize, String)>) {
    let name = node.display_name();
    if query.is_empty() || name.to_lowercase().contains(query) {
        out.push((node.id, depth, name));
    }
    for child in &node.children { tree_rows(child, depth + 1, query, out); }
}

fn tree_panel(ai: &mut AiBuilder, preview: &mut PreviewState, test_mode: &mut TestMode, editor: &mut Editor, ui: &mut egui::Ui) {
    let page = preview.running.as_ref().and_then(|p| p.stack.last().copied()).unwrap_or(editor.project.initial_page);
    let Some((page_name, root)) = editor.project.page(page).map(|p| (p.name.clone(), p.root.clone())) else { return };
    ui.add(egui::TextEdit::singleline(&mut test_mode.tree_query).hint_text("Search widgets…").desired_width(f32::INFINITY));
    let query = test_mode.tree_query.trim().to_lowercase();
    let page_row = u64::MAX;
    let mut rows = vec![(page_row, 0, page_name)];
    tree_rows(&root, 1, &query, &mut rows);
    egui::ScrollArea::vertical().id_salt("test-widget-tree").auto_shrink([false, false]).show(ui, |ui| {
        for (id, depth, name) in rows {
            let target = if id == page_row { root.id } else { id };
            let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 26.0), egui::Sense::click());
            if resp.hovered() || test_mode.highlight == Some(target) {
                ui.painter().rect_filled(rect, 5, PANEL2);
            }
            if editor.selected == Some(target) { ui.painter().rect_filled(rect, 5, ACCENT.gamma_multiply(0.18)); }
            ui.painter().text(rect.left_center() + egui::vec2(6.0 + 13.0 * depth as f32, 0.0), egui::Align2::LEFT_CENTER,
                &name, egui::FontId::proportional(12.5), TEXT);
            if resp.hovered() { test_mode.highlight = Some(target); }
            if resp.clicked() { editor.selected = Some(target); test_mode.highlight = Some(target); }
            resp.context_menu(|ui| {
                if ui.button("Open in UI Builder").clicked() {
                    editor.selected = Some(target);
                    preview.running = None;
                    preview.kind = PreviewKind::Preview;
                    editor.left = LeftTab::Pages;
                    test_mode.panel = TestPanel::None;
                    ui.close();
                }
                if ui.button("Add to Agent Chat").clicked() {
                    ai.open = true;
                    ai.prompt = format!("Look at the widget \"{name}\" (id {target}) in this project.");
                    ui.close();
                }
                if ui.button("Ask Agent").clicked() {
                    ai.open = true;
                    ai.prompt = format!("Explain the widget \"{name}\" (id {target}) and what I should change about it.");
                    ui.close();
                }
            });
        }
    });
}

fn debug_panel(preview: &mut PreviewState, test_mode: &mut TestMode, editor: &mut Editor, ui: &mut egui::Ui) {
    ui.add(egui::TextEdit::singleline(&mut test_mode.debug_query).hint_text("Search variables…").desired_width(f32::INFINITY));
    let query = test_mode.debug_query.trim().to_lowercase();
    let page = preview.running.as_ref().and_then(|p| p.stack.last().copied()).unwrap_or(editor.project.initial_page);
    let mut rows: Vec<(String, String, String)> = vec![];
    if let Some(pv) = preview.running.as_ref() {
        for v in &editor.project.app_state {
            rows.push(("App State".into(), format!("{} · {}", v.name, v.ty.label()), pv.rt.app_state.get(&v.name).cloned().unwrap_or_default()));
        }
        if let Some(p) = editor.project.page(page) {
            for v in &p.state {
                rows.push(("Page State".into(), format!("{} · {}", v.name, v.ty.label()), pv.rt.page_state.get(&v.name).cloned().unwrap_or_default()));
            }
        }
        for (id, _) in pv.rt.vals.iter() {
            if let Some(node) = crate::studio::find_node(&editor.project, *id) {
                rows.push(("Widget".into(), node.display_name(), pv.rt.widget_value(*id).unwrap_or_default()));
            }
        }
    }
    egui::ScrollArea::vertical().id_salt("test-debug-info").auto_shrink([false, false]).show(ui, |ui| {
        if rows.is_empty() {
            ui.label(RichText::new("No variables in this session yet.").color(MUTED).size(12.0));
        }
        for (kind, name, value) in rows {
            if !query.is_empty() && !format!("{kind} {name}").to_lowercase().contains(&query) { continue; }
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(kind).size(10.5).color(MUTED));
                ui.label(RichText::new(name).size(12.0).color(TEXT));
                ui.label(RichText::new(value).size(12.0).color(ACCENT_HI).monospace());
            });
        }
    });
}

fn errors_panel(ai: &mut AiBuilder, preview: &mut PreviewState, editor: &mut Editor, ui: &mut egui::Ui) {
    let issues = editor.issues();
    let messages: Vec<String> = issues.iter().map(|(_, m, _)| m.clone()).collect();
    if issues.is_empty() {
        ui.label(RichText::new("No project errors or warnings.").color(GREEN).size(12.5));
    }
    for (severity, message, _) in issues.iter().take(80) {
        let color = match severity { 2 => RED, 1 => YELLOW, _ => MUTED };
        ui.label(RichText::new(message).size(12.0).color(color));
    }
    if !messages.is_empty() && ui.button("✧ Fix with AI").clicked() {
        ai.open = true;
        ai.prompt = format!("Fix these Test Mode errors in the project:\n\n{}", messages.join("\n"));
    }
    if let Some(pv) = preview.running.as_ref() {
        ui.add_space(8.0);
        ui.label(RichText::new("Runtime activity").strong().size(12.5).color(TEXT));
        egui::ScrollArea::vertical().id_salt("test-runtime-log").max_height(280.0).show(ui, |ui| {
            for line in pv.log.iter().rev() { ui.label(RichText::new(line).size(11.5).color(MUTED)); }
        });
    }
}

fn info_panel(dart_preview: &mut DartPreview, editor: &mut Editor, ui: &mut egui::Ui) {
    let running = dart_preview.state.lock().unwrap().running;
    ui.label(RichText::new(format!("Project: {}", editor.project.name)).size(12.5).color(TEXT));
    ui.label(RichText::new(format!("Session: {}", if running { "building" } else if dart_preview.url.is_some() { "running" } else { "starting" })).size(12.5).color(if running { YELLOW } else { GREEN }));
    ui.label(RichText::new(format!("Synced: {}", if dart_preview.is_synced(&editor.project) { "yes" } else { "changes pending" })).size(12.5).color(MUTED));
    let link = dart_preview.share_link().unwrap_or_default();
    if !link.is_empty() {
        ui.add_space(6.0);
        ui.label(RichText::new("Phone link (local network)").size(12.0).color(MUTED));
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(&link).size(11.5).color(ACCENT_HI));
            if ui.small_button("Copy").clicked() { ui.ctx().copy_text(link.clone()); }
        });
    }
    if dart_preview.url.is_some() {
        ui.add_space(6.0);
        if ui.button("Open the compiled app").clicked() {
            if let Some(url) = dart_preview.url.clone() { ui.ctx().open_url(egui::OpenUrl::new_tab(url)); }
        }
    }
}

fn settings_panel(canvas: &mut CanvasView, test_mode: &mut TestMode, ui: &mut egui::Ui) {
    ui.checkbox(&mut test_mode.auto_sync, "Sync changes automatically")
        .on_hover_text("Rebuild the local web session after edits (FlutterFlow's Hot Reload equivalent here).");
    ui.checkbox(&mut canvas.settings.show_overflows, "Show overflows");
    ui.checkbox(&mut canvas.frame, "Show device frame");
    ui.checkbox(&mut canvas.status_bar, "Show system UI");
    ui.checkbox(&mut canvas.safe_area, "Safe area");
    ui.checkbox(&mut canvas.keyboard, "Show keyboard");
    ui.checkbox(&mut canvas.dark, "Dark mode");
}

fn qr_panel(dart_preview: &mut DartPreview, ui: &mut egui::Ui) {
    let Some(link) = dart_preview.share_link() else {
        ui.label(RichText::new("Start a session to get a phone link.").color(MUTED).size(12.5));
        return;
    };
    ui.label(RichText::new("Scan to open this session on your phone.").size(12.5).color(MUTED));
    ui.add_space(8.0);
    let Ok(code) = qrcode::QrCode::new(link.as_bytes()) else {
        ui.label(RichText::new("Could not build the QR code.").color(RED).size(12.0));
        return;
    };
    let modules = code.to_colors();
    let n = code.width();
    let side = ui.available_width().min(232.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(side, side), egui::Sense::hover());
    ui.painter().rect_filled(rect, 8, Color32::WHITE);
    let quiet = 4usize;
    let cell = side / (n + quiet * 2) as f32;
    for y in 0..n {
        for x in 0..n {
            if matches!(modules[y * n + x], qrcode::Color::Dark) {
                let p = rect.min + egui::vec2((x + quiet) as f32 * cell, (y + quiet) as f32 * cell);
                ui.painter().rect_filled(egui::Rect::from_min_size(p, egui::vec2(cell, cell)), 0.0, Color32::BLACK);
            }
        }
    }
    ui.add_space(8.0);
    ui.label(RichText::new(&link).size(11.0).color(ACCENT_HI));
    if ui.button("Copy link").clicked() { ui.ctx().copy_text(link); }
}

fn build_error_page(local: &mut LocalRun, ai: &mut AiBuilder, dart_preview: &mut DartPreview, editor: &mut Editor, ui: &mut egui::Ui, error: &str) {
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
            crate::render::media::paint(ui.painter(), &*crate::repo::root().join("asset/buildFailed.svg").to_string_lossy().into_owned(), rect, crate::core::model::ImageFit::Contain, 0.0);
            ui.add_space(8.0);
            let packages = error.to_lowercase().contains("pub get") || error.to_lowercase().contains("package");
            ui.label(RichText::new(if packages { "Error Getting Packages" } else { "Build Failed" }).size(26.0).strong());
            ui.label(RichText::new("Please make sure there are no errors in your project.").color(MUTED));
            if packages {
                ui.label(RichText::new("•  Check your custom dependencies for version conflicts.").color(MUTED));
                let version = dart_preview.sdks.get(dart_preview.sdk).map(|sdk| format!(" ({})", sdk.version)).unwrap_or_default();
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
            let lines = dart_preview.state.lock().unwrap().lines.join("\n");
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
    if stop { dart_preview.stop(); dart_preview.error = None; }
    if fix {
        ai.open = true;
        ai.prompt = format!("Fix this Test Mode build failure.\n\n{error}\n\n{}", dart_preview.state.lock().unwrap().lines.join("\n"));
    }
    if retry {
        if dart_preview.sdks.is_empty() { local.open = true; local.step = 0; }
        else { dart_preview.start(&editor.project, ui.ctx()); }
    }
}

pub fn window(local: &mut LocalRun, dart_preview: &mut DartPreview, editor: &mut Editor, ctx: &egui::Context) {
    dart_preview.tick();
    if !dart_preview.open {
        return;
    }
    let mut open = true;
    let mut build_now = false;
    let mut setup = false;
    let p = &mut *dart_preview;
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
                if p.snapshot != serde_json::to_string(&editor.project).unwrap_or_default() {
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
    dart_preview.open = open;
    if setup {
        local.open = true;
        local.step = 0;
    }
    if build_now {
        dart_preview.start(&editor.project, ctx);
    }
    if running {
        ctx.request_repaint_after(Duration::from_millis(100));
    }
}

/// What must hold before Flutter runs: no unresolved definitions become stubs.
pub(crate) fn validate(project: &Project) -> Result<(), String> {
    let mut errors = crate::editor::code::custom::project_errors(project);
    errors.extend(crate::editor::code::file_editor::project_errors(project));
    if !errors.is_empty() {
        return Err(errors.join("\n"));
    }
    for file in &project.custom_code {
        if let Some(error) = crate::editor::data::sources::source_error(file, &project.custom_code) {
            return Err(format!("{}: {error}", file.name));
        }
    }
    Ok(())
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
    validate(project)?;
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
    crate::export::codegen::export(project, dir).map_err(|e| e.to_string())?;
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

/// One `flutter` command in `dir`, its output sent line by line to `log`; stopped by `cancel` or after 10 minutes.
pub(crate) fn run(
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
    /// Loopback link, used by the editor and the tests.
    pub url: String,
    /// The same session on the local network, when one is reachable (Test Mode's phone link).
    pub share_url: Option<String>,
    stop: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}
impl PreviewServer {
    pub fn start(root: &Path) -> std::io::Result<Self> {
        let root = root.canonicalize()?;
        // Bind every interface so the QR/phone link works on the same network; the editor keeps the
        // loopback URL. The server is ephemeral and stops with the session.
        let listener = TcpListener::bind((std::net::Ipv4Addr::UNSPECIFIED, 0))?;
        let address = listener.local_addr()?;
        let port = address.port();
        let lan = lan_ip();
        let share_url = lan.map(|ip| format!("http://{ip}:{port}"));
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
                            let _ = serve(stream, &root, port, lan);
                        });
                    }
                    Err(_) => std::thread::sleep(Duration::from_millis(10)),
                }
            }
        });
        Ok(Self {
            url: format!("http://127.0.0.1:{port}"),
            share_url,
            stop,
            thread: Some(thread),
        })
    }
}

/// The machine's address on the local network, learned without sending a packet (a UDP connect only picks the route).
fn lan_ip() -> Option<std::net::IpAddr> {
    let socket = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    let ip = socket.local_addr().ok()?.ip();
    (!ip.is_loopback() && !ip.is_unspecified()).then_some(ip)
}
impl Drop for PreviewServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

fn serve(mut stream: TcpStream, root: &Path, port: u16, lan: Option<std::net::IpAddr>) -> std::io::Result<()> {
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
    let lan_host = lan.map(|ip| format!("{ip}:{port}"));
    let (status, body, content) =
        if host != format!("127.0.0.1:{port}") && host != format!("localhost:{port}") && Some(&host) != lan_host.as_ref() {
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
            "fullapp-large-preview-test-{}", std::process::id()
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
            std::env::temp_dir().join(format!("fullapp-server-test-{}", std::process::id()));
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
        let root = std::env::temp_dir().join(format!("fullapp-path-test-{}", std::process::id()));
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
        let mut project = crate::editor::code::custom::sample_project();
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
            std::env::temp_dir().join(format!("fullapp-unopened-test-{}", std::process::id()));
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
