//! The editor application: dashboard, builder, preview and their shared state.

use crate::model::*;
use crate::render::Runtime;
use crate::screen::DEVICES;
use egui::{vec2, Align, Color32, CornerRadius, FontId, Layout, RichText, Stroke, Ui};
use fullapp_kit::chrome::TITLE_TEXT_SIZE;
use fullapp_kit::{Module, ModuleId, ModuleResult, ProjectDirs, Request, Shell};
use std::collections::{HashSet, VecDeque};
use std::path::PathBuf;

// ---------------------------------------------------------------- editor palette (dark builder chrome)

pub use fullapp_kit::chrome::{ACCENT, ACCENT_HI, BG, BORDER, MUTED, PANEL, PANEL2, TEXT};
pub const GREEN: Color32 = Color32::from_rgb(0x3C, 0xC2, 0x7A);
pub const RED: Color32 = Color32::from_rgb(0xF0, 0x5A, 0x63);
pub const YELLOW: Color32 = Color32::from_rgb(0xF2, 0xC5, 0x4B);
/// The properties panel on the right: its cards 302 wide from 1288 to 1590 in a 1600 window (FlutterFlow 7.2.44,
/// evidence/parite/proprietes/flutterflow/*/01-panneau-haut), inside the panel's margins (6 left, 10 right).
pub const RIGHT_PANEL_WIDTH: f32 = 318.0;

// The original toolbar uses line icons (reference 001). Resolve their names
// through the map for the exact bundled font instead of platform emoji.
fn chrome_icon(name: &str, size: f32) -> RichText {
    RichText::new(crate::nav_icons::glyph(name).to_string()).font(crate::nav_icons::font(size))
}

/// Draw `add` `dy` points higher than the cursor, then put the cursor back where it would have been:
/// a label that sits above its row without moving the rest of the panel.
fn shifted_up(ui: &mut Ui, dy: f32, add: impl FnOnce(&mut Ui)) {
    let start = ui.cursor().min;
    let rect = egui::Rect::from_min_size(start - vec2(0.0, dy), vec2(ui.available_width(), 64.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(rect), add);
    ui.add_space(dy);
}

// Codepoints in the original's Lucide300.ttf, identified on rendered glyph sheets
// (evidence/original-capture20261112/tools/lucide-*.png) and matched to the
// icons in the original's builder tour videos.
pub const LUCIDE_GIT_BRANCH: char = '\u{e0e2}';
pub const LUCIDE_TERMINAL: char = '\u{e181}';
pub const LUCIDE_CLOUD: char = '\u{e66e}';
pub const LUCIDE_CIRCLE_CHECK: char = '\u{e226}';
pub const LUCIDE_ROTATE_CW: char = '\u{e149}';
pub const LUCIDE_HEADPHONES: char = '\u{e0f1}';
pub const LUCIDE_CIRCLE_ALERT: char = '\u{e077}';
pub const LUCIDE_TRIANGLE_ALERT: char = '\u{e193}';
pub const LUCIDE_MESSAGE_SQUARE: char = '\u{e117}';
pub const LUCIDE_CODE: char = '\u{e093}';
pub const LUCIDE_EXTERNAL_LINK: char = '\u{e0b9}';
pub const LUCIDE_EYE: char = '\u{e0ba}';
pub const LUCIDE_ZAP: char = '\u{e1b4}';
pub const LUCIDE_CHEVRON_DOWN: char = '\u{e06d}';
pub const LUCIDE_CHEVRONS_UP_DOWN: char = '\u{e211}';
pub const LUCIDE_SLIDERS_HORIZONTAL: char = '\u{e29a}';
pub const LUCIDE_BRAIN: char = '\u{e3c6}';
pub const LUCIDE_PENCIL: char = '\u{e1f9}';
pub const LUCIDE_SCAN: char = '\u{e257}';
pub const LUCIDE_SUN: char = '\u{e178}';
pub const LUCIDE_MOON: char = '\u{e11e}';
pub const LUCIDE_SQUARE: char = '\u{e167}';
pub const LUCIDE_X: char = '\u{e1b2}';
pub const LUCIDE_CHEVRON_RIGHT: char = '\u{e06f}';
pub const LUCIDE_COPY: char = '\u{e09e}';
pub const LUCIDE_TRASH: char = '\u{e18e}';

pub fn lucide(glyph: char, size: f32) -> RichText {
    RichText::new(glyph.to_string()).font(FontId::new(size, egui::FontFamily::Name("lucide-light".into())))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum View {
    Dashboard,
    Editor,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LeftTab {
    Palette,
    Pages,
    Search,
    Components,
    Storyboard,
    TestMode,
    DataTypes,
    Firestore,
    CloudFunctions,
    CustomCode,
    AppState,
    Media,
    Theme,
    Settings,
    ApiCalls,
    AppEvents,
    AiAgents,
    TestPilot,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RightTab {
    Properties,
    Actions,
    BackendQuery,
    DynamicChildren,
    Animations,
    LocalState,
    Documentation,
    Code,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Editing {
    Page(u64),
    Component(u64),
}

/// Generated code kept until the project changes: the Code window and the Code tab used to generate it again on
/// every frame (136 ms per frame on a 1 155-widget project, PLAN_MIGRATION.md).
#[derive(Default)]
pub struct CodeCache {
    files: Option<(u64, std::rc::Rc<Vec<crate::codegen::CodeFile>>)>,
    screen: Option<(u64, Editing, std::rc::Rc<String>)>,
}

impl FlowApp {
    /// Every generated file of the project.
    pub fn generated_files(&mut self) -> std::rc::Rc<Vec<crate::codegen::CodeFile>> {
        match &self.code_cache.files {
            Some((revision, files)) if *revision == self.revision => files.clone(),
            _ => {
                let files = std::rc::Rc::new(crate::codegen::all_files(&self.project));
                self.code_cache.files = Some((self.revision, files.clone()));
                files
            }
        }
    }

    /// The generated file of the page or component being edited.
    pub fn generated_screen(&mut self) -> std::rc::Rc<String> {
        match &self.code_cache.screen {
            Some((revision, editing, text)) if *revision == self.revision && *editing == self.editing => text.clone(),
            _ => {
                let text = match self.editing {
                    Editing::Page(id) => self.project.page(id).map(|p| crate::codegen::page_file(&self.project, p).text),
                    Editing::Component(id) => self.project.component(id).map(|c| crate::codegen::component_file(&self.project, c).text),
                }
                .unwrap_or_default();
                let text = std::rc::Rc::new(text);
                self.code_cache.screen = Some((self.revision, self.editing, text.clone()));
                text
            }
        }
    }
}

/// What is being dragged: a new widget from the palette, a component, or an existing widget.
#[derive(Clone, Debug)]
pub enum DragItem {
    New(Kind),
    Component(u64),
    CustomWidget(String),
    Move(u64),
    /// AppBar, FloatingActionButton, Drawer or End Drawer from the palette's PAGE ELEMENTS.
    PageElement(&'static str),
}

/// Which screen the device preview belongs to. FlutterFlow's eye opens Preview Mode (a quick, non-compiled
/// device); the purple Test button opens Test Mode (a session with its own toolbar and End session).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PreviewKind {
    #[default]
    Preview,
    Test,
}

/// Test Mode's left panel, opened from the session toolbar (Widget Tree, Inspect, Debug Info, Errors, Info).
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

pub struct Preview {
    pub rt: Runtime,
    pub stack: Vec<u64>,
    pub t0: f64,
    pub snack: Option<(String, f64)>,
    pub dialog: Option<(String, String)>,
    pub queue: VecDeque<Action>,
    pub wait_until: f64,
    pub dark: bool,
    /// A Scroll To Index action's list, item index and alignment, applied once the page is drawn.
    pub scroll_to_item: Option<(u64, usize, f32)>,
    pub focus_pin: Option<u64>,
    /// The widget with keyboard focus (Tab / Shift+Tab), drawn with its focus border.
    pub key_focus: Option<u64>,
    pub last_tick: f64,
    pub log: Vec<String>,
    /// An open side menu: Some(false) the drawer, Some(true) the end drawer.
    pub drawer: Option<bool>,
    pub confirm: Option<crate::actions::Confirm>,
    /// An open bottom sheet or custom dialog: (component, centred, closes when tapped outside).
    pub sheet: Option<(u64, bool, bool)>,
    pub loop_guard: u32,
    /// Transition of the page change in progress (type, milliseconds).
    pub transition: (String, f32),
    /// The page that transition leaves, drawn under the new one while it comes in (Flutter keeps the previous route
    /// painted under a fade or a slide: without it the preview faded in from a black screen).
    pub from: Option<u64>,
    /// Set by a Navigate To action for the navigation it queues: (type, ms, allow back).
    pub next_nav: Option<(String, f32, bool)>,
    /// An item of a Reorderable ListView being dragged: (list, item index, pointer y at the start).
    pub reorder: Option<(u64, usize, f32)>,
    /// An open DropDown or Language Selector menu, and the search typed in it.
    pub menu: Option<u64>,
    pub menu_search: String,
    /// A Tooltip showing: its widget and when it hides.
    pub tooltip: Option<(u64, f64)>,
    /// The app's language once Set App Language or a Language Selector changed it (the app's `setAppLanguage`); the
    /// translated texts follow it (`localization::set_running_language`).
    pub language: Option<String>,
}

pub struct NewProjectDialog {
    pub name: String,
    pub template: usize,
}

pub struct NewPageDialog {
    pub name: String,
    pub template: usize,
    pub component: bool,
    pub description: String,
    /// Opened from "Use Template" (shows the templates) rather than "Create Blank …".
    pub templates: bool,
    /// The marketplace template picked in the gallery (its id), if any.
    pub item: Option<String>,
}

pub struct ProjectEntry {
    pub path: PathBuf,
    pub project: Project,
}

/// The mark of a refusal's toast (`FlowApp::toast_error`), not shown.
pub const TOAST_ERROR: &str = "\u{1}";
/// The warning of a change undone (the layout would have crashed), its title and body.
pub const UNDONE_TITLE: &str = "Change undone";
pub const UNDONE_BODY: &str = "That change would have crashed the layout,\nso it was undone.";

pub struct FlowApp {
    pub view: View,
    pub(crate) modules: crate::shell::Modules,
    pub(crate) agent_preferences: Option<ModuleId>,
    pub projects: Vec<ProjectEntry>,
    /// Saved projects that couldn't be read, with why: shown on the dashboard instead of vanishing.
    pub unreadable_projects: Vec<(PathBuf, String)>,
    pub project: Project,
    pub path: Option<PathBuf>,
    pub editing: Editing,
    pub selected: Option<u64>,
    pub hovered_tree: Option<u64>,
    pub left: LeftTab,
    pub right: RightTab,
    pub device: usize,
    /// "Custom size (px)" in the device menu: a logical width and height instead of a device.
    pub custom_device: Option<[f32; 2]>,
    pub landscape: bool,
    pub zoom: Option<f32>,
    /// The largest zoom Fit gives: 100 %, as FlutterFlow's. The panel fingerprints (crate::panel_fingerprint) keep
    /// 2.0, with which their references were drawn: shapes of the canvas they hold moved with it.
    pub fit_max: f32,
    pub canvas_dark: bool,
    pub canvas_frame: bool,
    pub canvas_status_bar: bool,
    /// The canvas pill's "Disable safe area" / "Enable safe area" (PreviewQuickToggles 0x2808cc0).
    pub canvas_safe_area: bool,
    /// A fixed width for the right panel (comparison states matching an original capture taken
    /// with a narrower panel); None leaves it to the person.
    pub right_panel_width: Option<f32>,
    /// The Canvas Settings menu's choices (CanvasSettingsMenuWidgetState 0x1e6f4e8).
    pub canvas_settings: crate::canvas::CanvasSettings,
    pub canvas_keyboard: bool,
    pub canvas_capture: Option<(PathBuf, egui::Rect, f32)>,
    page_capture: crate::page_capture::State,
    design_import_warnings: Vec<String>,
    pub undo: Vec<Project>,
    pub redo: Vec<Project>,
    pending: Option<Project>,
    frame_start: Option<Project>,
    /// Goes up each time the project changes (an edit, undo, redo, another project), so views can keep what they
    /// computed from it until then.
    pub revision: u64,
    pub dirty_at: Option<f64>,
    /// Last outcome of writing the project (`SyncStatus`, 0x272e6c4).
    pub sync_status: crate::status_rules::SyncStatus,
    pub clipboard: Option<Node>,
    pub preview: Option<Preview>,
    pub preview_kind: PreviewKind,
    /// The session toolbar's zoom (Fit = 1.0); Preview Mode keeps FlutterFlow's fit scale.
    pub preview_zoom: f32,
    /// FlutterFlow's preview page: a clean screenshot mode (no header/rails) and full-screen toggle.
    pub preview_screenshot_mode: bool,
    pub preview_fullscreen: bool,
    /// The Test button asked for a session; the Test Mode page starts it once it has a layout.
    pub test_mode_autostart: bool,
    /// "End this test session?" is open.
    pub test_mode_confirm_end: bool,
    /// Test Mode's left panel and its search fields.
    pub test_panel: TestPanel,
    pub test_tree_query: String,
    pub test_debug_query: String,
    pub test_highlight: Option<u64>,
    /// FlutterFlow's Inspect Mode: clicks in the running app select the widget in the builder.
    pub test_inspect: bool,
    /// FlutterFlow's "Sync changes automatically": rebuild the local web session after edits.
    pub test_auto_sync: bool,
    pub test_sync_due: Option<f64>,
    /// The run menu's ⋯ submenu (Project, Devices, Setup) is open.
    pub run_more_open: bool,
    /// "Use new test mode" in the Run menu (the original's switch, on by default).
    pub test_new_mode: bool,
    pub show_code: bool,
    pub code_file: usize,
    pub code_cache: CodeCache,
    pub file_editor: crate::file_editor::EditorState,
    pub command_open: bool,
    pub command_query: String,
    pub palette_query: String,
    pub tree_query: String,
    pub search_query: String,
    pub prop_query: String,
    pub media_query: String,
    pub toasts: Vec<(String, f64)>,
    /// "Download code?" asked with this many project errors (round18/download-code.png).
    pub download_warning: Option<usize>,
    pub new_project: Option<NewProjectDialog>,
    pub new_page: Option<NewPageDialog>,
    pub rename_project: Option<String>,
    pub collapsed: HashSet<u64>,
    pub selected_type: usize,
    pub canvas_scroll: f32,
    /// The editor's offset of each scroll view of the exact canvas (dp), what the wheel moved (conception § 3.8).
    pub canvas_view_scroll: std::collections::HashMap<u64, f32>,
    pub screenshot: Option<(PathBuf, u32)>,
    pub no_save: bool,
    pub palette_list: bool,
    pub palette_preferences: crate::palette_view::Preferences,
    pub theme_tab: usize,
    pub show_logs: bool,
    pub time: f64,
    pub flow_editor: Option<crate::actions::FlowEditor>,
    pub local: crate::localrun::LocalRun,
    pub ai: crate::ai_builder::AiBuilder,
    pub home_ai: crate::home_ai::HomeAi,
    pub dashboard: crate::dashboard::Dashboard,
    pub schema: crate::schema::SchemaUi,
    pub story: crate::storyboard::StoryUi,
    pub dart_preview: crate::dart_preview::DartPreview,
    /// A Test Live instance's template run (`--test-live`): the window shows only it.
    pub test_live: Option<crate::test_live::TestLive>,
    /// The custom code checked by Dart's analyzer when it is saved (crate::code_check).
    pub code_check: crate::code_check::Checker,
    pub versions: crate::versions::VersionsUi,
    pub page_overview: crate::page_overview::PageOverview,
    /// The custom code the project's opening rewrote with the standard names (codegen::custom_rewrite): shown once
    /// (dialogs::code_rewrites), Undo puts the old code back.
    pub code_rewrite_notice: Vec<crate::codegen::custom_rewrite::Rewritten>,
    /// Whether the notice's Undo puts the old code back (not after restoring a version: Undo undoes the restore).
    pub code_rewrite_undo: bool,
}

pub fn page_state_defaults(p: &Page) -> std::collections::HashMap<String, String> {
    p.state.iter().map(|v| (v.name.clone(), v.default.clone())).collect()
}

pub fn projects_dir() -> PathBuf {
    let base = crate::brand::data_dir().join("projects");
    let _ = std::fs::create_dir_all(&base);
    base
}

pub fn now_secs_pub() -> u64 {
    now_secs()
}

fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

pub fn ago(t: u64) -> String {
    let d = now_secs().saturating_sub(t);
    if t == 0 {
        "never".into()
    } else if d < 60 {
        "just now".into()
    } else if d < 3600 {
        format!("{} min ago", d / 60)
    } else if d < 86400 {
        format!("{} h ago", d / 3600)
    } else {
        format!("{} days ago", d / 86400)
    }
}

/// formatRelativeTimestamp (0x28996d4): the dashboard's age of a project, from whole minutes, hours
/// and days (weeks of 7, months of 30 and years of 365 days).
pub fn format_relative_timestamp(elapsed_secs: u64) -> String {
    let minutes = elapsed_secs / 60;
    if minutes < 1 {
        return "just now".into();
    }
    if minutes < 60 {
        return format!("{minutes}m ago");
    }
    let hours = elapsed_secs / 3600;
    if hours < 24 {
        return format!("{hours}h ago");
    }
    let days = elapsed_secs / 86400;
    if days < 7 {
        format!("{days}d ago")
    } else if days < 30 {
        format!("{}w ago", days / 7)
    } else if days < 365 {
        format!("{}mo ago", days / 30)
    } else {
        format!("{}y ago", days / 365)
    }
}

/// projectMetaLine (0x28995a4) for a project of the person's own: "Edited <time> by you".
pub fn project_meta_line(updated: u64) -> String {
    // A project without a saved time (a demo) was made now.
    let updated = if updated == 0 { now_secs() } else { updated };
    format!("Edited {} by you", format_relative_timestamp(now_secs().saturating_sub(updated)))
}

/// Find a widget anywhere in the project (pages, then components).
pub fn find_node(p: &Project, id: u64) -> Option<&Node> {
    p.pages.iter().find_map(|pg| pg.find_any(id)).or_else(|| p.components.iter().find_map(|c| c.root.find(id)))
}

/// What opening a project does to it before it is shown (`FlowApp::open_project`): older shapes brought up to date.
/// The marketplace bench (crate::marketplace_bench) checks a cloned template after the same steps.
pub fn prepare_opened(p: &mut Project) {
    crate::extra::upgrade_rich_text_spans(p);
    crate::extra::upgrade_tab_bars(p);
    crate::extra::upgrade_data_tables(p);
    crate::extra::upgrade_slidable_tiles(p);
    crate::extra::sync_child_slots(p);
    // Settings › Gemini isn't a page of the original 7.2.44: its keys become Dev Environments values.
    crate::integrations::upgrade(p);
}

impl FlowApp {
    /// The device the canvas shows: the menu's choice, or a custom size.
    pub fn current_device(&self) -> crate::screen::Device {
        match self.custom_device {
            Some([w, h]) => crate::screen::Device {
                name: "Custom", w, h,
                kind: if w < 600.0 { crate::screen::DeviceKind::Phone } else if w < 1100.0 { crate::screen::DeviceKind::Tablet } else { crate::screen::DeviceKind::Desktop },
                island: false,
            },
            None => DEVICES[self.device.min(DEVICES.len() - 1)],
        }
    }

    pub fn new(cc: &eframe::CreationContext, screenshot: Option<PathBuf>, start_preview: bool) -> Self {
        if screenshot.is_none() {
            fullapp_kit::storage::configure_preferences(crate::brand::data_dir().join("studio-preferences.json"));
        }
        let mut app = Self::new_with_context(&cc.egui_ctx, screenshot, start_preview);
        if app.screenshot.is_none() {
            if let Some(storage) = cc.storage {
                app.ai.window_geometry = crate::agent_window::Geometry::load(storage);
                app.dashboard.light = crate::desktop_theme::load_light(storage);
                app.page_overview.load(storage);
                app.modules.load_preferences(storage);
                app.palette_list = app.palette_preferences.restore(storage, app.path.as_deref());
            }
        }
        let args: Vec<_> = std::env::args().collect();
        if args.iter().any(|a| a == "--agent-window") {
            app.ai.open = true;
            app.ai.window = true;
        }
        if let Some(web) = args.iter().position(|a| a == "--open-dart-preview").and_then(|i| args.get(i + 1)) {
            if let Err(error) = app.dart_preview.open_compiled(std::path::Path::new(web)) { app.toast(error); }
        }
        app
    }

    pub fn new_with_context(ctx: &egui::Context, screenshot: Option<PathBuf>, start_preview: bool) -> Self {
        if screenshot.is_some() {
            ctx.memory_mut(|m| *m = egui::Memory::default());
        }
        crate::setup_style(ctx);
        let mut app = FlowApp {
            view: View::Dashboard,
            modules: Default::default(),
            agent_preferences: None,
            projects: vec![],
            unreadable_projects: vec![],
            project: Project::blank("My App"),
            path: None,
            editing: Editing::Page(0),
            selected: None,
            hovered_tree: None,
            left: LeftTab::Palette,
            right: RightTab::Properties,
            device: 0,
            custom_device: None,
            landscape: false,
            zoom: None,
            fit_max: 1.0,
            canvas_dark: false,
            canvas_frame: true,
            canvas_status_bar: true,
            canvas_safe_area: true,
            right_panel_width: None,
            canvas_settings: Default::default(),
            canvas_keyboard: false,
            canvas_capture: None,
            page_capture: Default::default(),
            design_import_warnings: Vec::new(),
            undo: vec![],
            redo: vec![],
            pending: None,
            frame_start: None,
            revision: 0,
            dirty_at: None,
            sync_status: Default::default(),
            clipboard: None,
            preview: None,
            preview_kind: PreviewKind::Preview,
            preview_zoom: 1.0,
            preview_screenshot_mode: false,
            preview_fullscreen: false,
            test_mode_autostart: false,
            test_mode_confirm_end: false,
            test_panel: TestPanel::None,
            test_tree_query: String::new(),
            test_debug_query: String::new(),
            test_highlight: None,
            test_inspect: false,
            test_auto_sync: true,
            test_sync_due: None,
            run_more_open: false,
            test_new_mode: true,
            show_code: false,
            code_file: 0,
            code_cache: Default::default(),
            file_editor: Default::default(),
            command_open: false,
            command_query: String::new(),
            palette_query: String::new(),
            tree_query: String::new(),
            search_query: String::new(),
            prop_query: String::new(),
            media_query: String::new(),
            toasts: vec![],
            download_warning: None,
            new_project: None,
            new_page: None,
            rename_project: None,
            collapsed: HashSet::new(),
            selected_type: 0,
            canvas_scroll: 0.0,
            canvas_view_scroll: Default::default(),
            screenshot: screenshot.map(|p| (p, 0)),
            no_save: false,
            palette_list: false,
            palette_preferences: Default::default(),
            theme_tab: 0,
            show_logs: false,
            time: 0.0,
            flow_editor: None,
            local: Default::default(),
            schema: Default::default(),
            ai: Default::default(),
            home_ai: Default::default(),
            dashboard: crate::dashboard::Dashboard::new(),
            story: Default::default(),
            dart_preview: Default::default(),
            test_live: None,
            code_check: Default::default(),
            versions: Default::default(),
            page_overview: Default::default(),
            code_rewrite_notice: vec![],
            code_rewrite_undo: false,
        };
        if app.screenshot.is_some() {
            // A fixed, offline scene: the sample project open in the builder.
            app.no_save = true;
            let args: Vec<String> = std::env::args().collect();
            let file = args.iter().position(|a| a == "--project").and_then(|i| args.get(i+1));
            crate::media::set_project_file(file.map(std::path::Path::new));
            let p = file
                .and_then(|path| std::fs::read_to_string(path).ok()).and_then(|text| project_from_json(&text).ok())
                .unwrap_or_else(|| if args.iter().any(|a| a == "--custom-sample") { crate::custom::sample_project() } else { project_from_template("Travel App", "My App") });
            app.open_project(p, None);
            app.left = LeftTab::Pages;
            // Review aids: the page (or component) shown by name, the canvas's device, its rotation and its dark theme.
            let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
            if let Some(name) = arg("--page") {
                if let Some(page) = app.project.pages.iter().find(|p| p.name == name) { app.editing = Editing::Page(page.id); }
                else if let Some(c) = app.project.components.iter().find(|c| c.name == name) { app.editing = Editing::Component(c.id); }
            }
            if let Some(index) = arg("--canvas-device").and_then(|name| crate::screen::device_index(&name)) { app.device = index; }
            if args.iter().any(|a| a == "--landscape") { app.landscape = true; }
            if args.iter().any(|a| a == "--canvas-dark") { app.canvas_dark = true; }
            if args.iter().any(|a| a == "--no-frame") { app.canvas_frame = false; }
            if args.iter().any(|a| a == "--no-safe-area") { app.canvas_safe_area = false; }
            if start_preview {
                app.start_preview();
            }
            if args.iter().any(|a| a == "--schema-sample") {
                // test scene: every left-rail section filled in
                crate::schema::fill_sample(&mut app.project);
                if args.iter().any(|a| a == "--api-open") {
                    app.schema.api_open = Some(0);
                }
                if args.iter().any(|a| a == "--agent-open") {
                    app.schema.agent_open = Some(0);
                }
                app.schema.test_sel = Some((0, 0));
            }
            // Review aid: select the first widget of a kind ("Button") for screenshots.
            if let Some(kind) = args.iter().position(|a| a == "--select-kind").and_then(|i| args.get(i + 1)) {
                fn find(node: &Node, kind: &str) -> Option<u64> {
                    if node.kind.label() == kind { return Some(node.id); }
                    node.children.iter().find_map(|c| find(c, kind))
                }
                app.selected = app.root().and_then(|r| find(r, kind));
            }
            // Review aid: a list of the status bar's issues open ("--issues-open errors").
            if let Some(level) = args.iter().position(|a| a == "--issues-open").and_then(|i| args.get(i + 1)) {
                let level: u8 = if level == "warnings" { 1 } else { 2 };
                ctx.data_mut(|d| d.insert_temp(egui::Id::new("review_issues_open"), level));
            }
            // Review aid: the builder's light look ("Light Mode").
            if args.iter().any(|a| a == "--builder-light") { app.dashboard.light = true; }
            if let Some(query) = args.iter().position(|a| a == "--prop-query").and_then(|i| args.get(i + 1)) {
                app.prop_query = query.clone();
            }
            // Review aid: open the first icon picker drawn on a tab ("--icon-picker Material").
            if let Some(tab) = args.iter().position(|a| a == "--icon-picker").and_then(|i| args.get(i + 1)) {
                ctx.data_mut(|d| d.insert_temp(egui::Id::new(crate::icon_picker::REVIEW_OPEN), tab.clone()));
            }
            // Review aid: open the first icon picker drawn on a tab ("--icon-picker Material").
            if let Some(tab) = args.iter().position(|a| a == "--icon-picker").and_then(|i| args.get(i + 1)) {
                ctx.data_mut(|d| d.insert_temp(egui::Id::new(crate::icon_picker::REVIEW_OPEN), tab.clone()));
            }
            if let Some(tab) = args.iter().position(|a| a == "--left").and_then(|i| args.get(i + 1)) {
                app.left = match tab.as_str() {
                    "palette" => LeftTab::Palette,
                    "theme" => LeftTab::Theme,
                    "search" => LeftTab::Search,
                    "components" => LeftTab::Components,
                    "media" => LeftTab::Media,
                    "settings" => {
                        if let Some(n) = args.iter().position(|a| a == "--settings-section").and_then(|i| args.get(i + 1)).and_then(|v| v.parse().ok()) {
                            app.schema.settings_sel = n;
                        }
                        LeftTab::Settings
                    }
                    "state" => LeftTab::AppState,
                    "test-mode" => LeftTab::TestMode,
                    "types" => LeftTab::DataTypes,
                    "firestore" => LeftTab::Firestore,
                    "cloud" => LeftTab::CloudFunctions,
                    "custom" => LeftTab::CustomCode,
                    "story" => LeftTab::Storyboard,
                    "api" => LeftTab::ApiCalls,
                    "events" => LeftTab::AppEvents,
                    "agents" => LeftTab::AiAgents,
                    "tests" => LeftTab::TestPilot,
                    "ai" => {
                        app.ai.open = true;
                        app.left
                    }
                    "enums" => {
                        app.schema.schema_tab = 1;
                        LeftTab::DataTypes
                    }
                    "env" => {
                        app.schema.values_tab = 1;
                        LeftTab::AppState
                    }
                    _ => LeftTab::Pages,
                };
            }
            if args.iter().any(|a| a == "--select-button") {
                if let Some(pg) = app.project.pages.iter().find(|p| p.name == "DestinationDetails") {
                    let mut found = None;
                    pg.root.walk(&mut |n| {
                        if n.kind == Kind::Button {
                            found = Some(n.id)
                        }
                    });
                    app.editing = Editing::Page(pg.id);
                    app.selected = found;
                    app.right = RightTab::Actions;
                }
            }
            if let Some(i) = args.iter().position(|a| a == "--gallery").and_then(|i| args.get(i + 1)).and_then(|v| v.parse::<usize>().ok()) {
                // A test page holding a slice of the palette (checks how the widgets draw).
                let all: Vec<Kind> = PALETTE.iter().flat_map(|c| c.kinds.iter().copied()).collect();
                let mut seen = std::collections::HashSet::new();
                let all: Vec<Kind> = all.into_iter().filter(|k| seen.insert(*k)).collect();
                let mut page = Page::new("Gallery");
                page.app_bar = Some(AppBar { title: "Gallery".into(), ..AppBar::default() });
                page.drawer = true;
                *page.root.props.spacing_mut() = 12.0;
                page.root.props.padding = [12.0; 4];
                *page.root.props.cross_axis_mut() = CrossAxis::Stretch;
                for k in all.into_iter().skip(i).take(7) {
                    let mut node = Node::new(k);
                    // A wrapper effect shows over a child: give the gallery's one an image.
                    if k == Kind::ShaderWrapper && node.children.is_empty() { node.children.push(Node::new(Kind::Image)); }
                    page.root.children.push(node);
                }
                let id = page.id;
                // --select-kind <label>: select the first gallery widget of that kind (T4 captures).
                let wanted = args.iter().position(|a| a == "--select-kind").and_then(|i| args.get(i + 1));
                if let Some(wanted) = wanted {
                    let mut found = None;
                    page.root.walk(&mut |n| if found.is_none() && n.kind.label() == wanted.as_str() { found = Some(n.id) });
                    app.selected = found;
                    // --spec key=value;key=value: panel values of the selected widget (captures of a state).
                    if let (Some(id), Some(spec)) = (found, args.iter().position(|a| a == "--spec").and_then(|i| args.get(i + 1))) {
                        if let Some(n) = page.root.find_mut(id) {
                            for pair in spec.split(';') {
                                if let Some((k, v)) = pair.split_once('=') { n.props.spec.insert(k.trim().into(), v.trim().into()); }
                            }
                        }
                    }
                }
                app.project.pages.push(page);
                app.editing = Editing::Page(id);
                app.left = LeftTab::Palette;
            }
            if args.iter().any(|a| a == "--nav-component") {
                // Review scene: two Nav Bar pages and a created Custom Nav Bar Component.
                let first = app.project.pages[0].id;
                app.project.pages[0].nav_item = Some(NavItem { label: "Home".into(), icon: "home".into() });
                if app.project.pages.len() < 2 { app.project.pages.push(Page::new("SecondTab")); }
                app.project.pages[1].nav_item = Some(NavItem { label: "Saved".into(), icon: "favorite".into() });
                app.project.show_nav_bar = true;
                app.project.settings.insert("navbar.style".into(), "Custom Nav Bar Component".into());
                let _ = crate::general_settings::create_nav_bar_component(&mut app.project);
                app.editing = Editing::Page(first);
            }
            if args.iter().any(|a| a == "--flow" || a == "--flow-pick") {
                // test scene: the Action Flow Editor on the sample "Reserve" button
                let pid = app.project.pages.iter().find(|p| p.name == "DestinationDetails").map(|p| p.id);
                if let Some(pid) = pid {
                    app.editing = Editing::Page(pid);
                    let mut bid = None;
                    if let Some(pg) = app.project.pages.iter_mut().find(|p| p.id == pid) {
                        pg.root.walk_mut(&mut |n| {
                            if n.kind == Kind::Button {
                                let mut confirm = crate::actions::new_call(crate::actions::def("confirm_dialog").unwrap());
                                confirm.params.insert("title".into(), "Book this stay?".into());
                                let rest = std::mem::take(&mut n.flows[0].actions);
                                n.flows[0].actions = vec![
                                    Action::Do(confirm),
                                    Action::Conditional {
                                        condition: Condition { left: "confirmDialogResponse".into(), op: CondOp::IsTrue, right: String::new(), ..Default::default() },
                                        then: rest,
                                        else_ifs: vec![],
                                        otherwise: vec![
                                            Action::Do(crate::actions::new_call(crate::actions::def("haptic_feedback").unwrap())),
                                            Action::Conditional {
                                                condition: Condition { left: "favoriteCount".into(), op: CondOp::Greater, right: "2".into(), ..Default::default() },
                                                then: vec![Action::Do(crate::actions::new_call(crate::actions::def("informational_dialog").unwrap()))],
                                                else_ifs: vec![ElseIf {
                                                    condition: Condition { left: "favoriteCount".into(), op: CondOp::Equal, right: "1".into(), ..Default::default() },
                                                    actions: vec![Action::Do(crate::actions::new_call(crate::actions::def("debug_log").unwrap()))],
                                                }],
                                                otherwise: vec![],
                                            },
                                        ],
                                    },
                                    Action::Loop {
                                        condition: Condition { left: "favoriteCount".into(), op: CondOp::Less, right: "3".into(), ..Default::default() },
                                        body: vec![Action::UpdateAppState { variable: "favoriteCount".into(), op: StateOp::Increment, value: "1".into(), index: String::new() }],
                                    },
                                    Action::Parallel { branches: vec![vec![Action::Do(crate::actions::new_call(crate::actions::def("api_call").unwrap()))], vec![Action::Do(crate::actions::new_call(crate::actions::def("debug_log").unwrap()))]] },
                                ];
                                bid = Some(n.id);
                            }
                        });
                    }
                    if let Some(bid) = bid {
                        app.selected = Some(bid);
                        app.right = RightTab::Actions;
                        let mut ed = crate::actions::FlowEditor::new(crate::actions::FlowTarget::Widget(bid), Trigger::OnTap);
                        ed.sel = Some(crate::actions::Sel { path: vec![], idx: 0 });
                        if args.iter().any(|a| a == "--flow-pick") {
                            ed.picking = Some((crate::actions::Sel { path: vec![], idx: 2 }, false));
                        }
                        app.flow_editor = Some(ed);
                    }
                }
            }
            if args.iter().any(|a| a == "--custom-sample") {
                app.schema.code_tab = args.iter().position(|a| a == "--custom-tab").and_then(|i| args.get(i + 1)).and_then(|v| v.parse().ok()).unwrap_or(0);
                if args.iter().any(|a| a == "--custom-flow") {
                    let id = app.project.pages[0].root.children[2].id;
                    app.selected = Some(id);
                    let mut ed = crate::actions::FlowEditor::new(crate::actions::FlowTarget::Widget(id), Trigger::OnTap);
                    ed.sel = Some(crate::actions::Sel { path: vec![], idx: 0 });
                    app.flow_editor = Some(ed);
                    app.left = LeftTab::Pages;
                }
            }
            if args.iter().any(|a| a == "--localrun") {
                // test scene: the Local Run window drawn inside the editor so the screenshot shows it
                // (detection only, no commands run); it opens on Setup, or on Run with sample devices and runs
                app.local.panel = true;
                app.local.embed = true;
                app.local.tab = 1;
                if args.iter().any(|a| a == "--localrun-panel" || a == "--localrun-devices") {
                    app.local.tab = 0;
                    app.local.demo_run();
                }
                if args.iter().any(|a| a == "--localrun-logs") {
                    // test scene: the debug logs popped out into their own window
                    app.local.tab = 0;
                    app.local.demo_run();
                    app.local.logs_popped = true;
                }
                if args.iter().any(|a| a == "--localrun-window") {
                    // the real separate window, with sample devices and runs
                    app.local.embed = false;
                    app.local.tab = 0;
                    app.local.demo_run();
                }
            }
            if std::env::args().any(|a| a == "--dashboard") {
                app.view = View::Dashboard;
                app.projects = PROJECT_TEMPLATES
                    .iter()
                    .map(|t| ProjectEntry { path: PathBuf::new(), project: project_from_template(t, &format!("{t} demo")) })
                    .collect();
                let args: Vec<String> = std::env::args().collect();
                match args.iter().position(|a| a == "--dashboard-page").and_then(|i| args.get(i + 1)).map(String::as_str) {
                    Some("templates") => app.dashboard.page = crate::dashboard::Page::Templates,
                    Some("resources") => app.dashboard.page = crate::dashboard::Page::Resources,
                    Some("list") => app.dashboard.list = true,
                    _ => {}
                }
            }
        } else if let Some(request) = crate::test_live::request() {
            // A Test Live instance: the template's temporary project only, never the person's projects.
            app.no_save = true;
            app.test_live = Some(crate::test_live::TestLive::start(request));
        } else {
            app.reload_projects();
            if app.projects.is_empty() {
                let p = project_from_template("Travel App", "My App");
                let path = projects_dir().join(format!("{}.json", now_secs()));
                if let Err(error) = save_project(&path, &p) { app.toast(format!("Could not create project: {error}")); }
                app.reload_projects();
            }
        }
        if std::env::args().any(|arg| arg == "--marketplace") {
            app.view = View::Dashboard;
            app.dashboard.page = crate::dashboard::Page::Templates;
        }
        app
    }

    pub fn reload_projects(&mut self) {
        let mut v = vec![];
        let mut unreadable = vec![];
        if let Ok(rd) = std::fs::read_dir(projects_dir()) {
            for e in rd.flatten() {
                let path = e.path();
                // dashboard.json keeps the dashboard's own state next to the projects.
                if path.extension().map(|x| x == "json").unwrap_or(false) && path.file_name().is_some_and(|n| n != "dashboard.json") {
                    match std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|text| crate::model::project_from_json(&text)) {
                        Ok(project) => v.push(ProjectEntry { path, project }),
                        Err(error) => unreadable.push((path, error)),
                    }
                }
            }
        }
        self.unreadable_projects = unreadable;
        v.sort_by(|a, b| b.project.updated.cmp(&a.project.updated));
        self.projects = v;
    }

    pub fn open_project(&mut self, p: Project, path: Option<PathBuf>) {
        if self.view == View::Editor && !self.close_project(false) {
            return;
        }
        self.dirty_at = None;
        self.file_editor = Default::default();
        self.schema.skills = Default::default();
        self.dart_preview.stop();
        bump_ids(&p);
        let mut p = p;
        prepare_opened(&mut p);
        // The custom code rewritten with the standard names (an older project, an import): said once, undoable.
        let rewritten = std::mem::take(&mut p.code_rewrites);
        let first = p.page(p.initial_page).map(|x| x.id).or(p.pages.first().map(|x| x.id)).unwrap_or(0);
        self.project = p;
        self.sync_status = crate::status_rules::SyncStatus::Synced;
        self.canvas_status_bar = crate::settings::get(&self.project, "display.status_bar", "true") == "true";
        self.canvas_capture = None;
        self.path = path.filter(|path| !path.as_os_str().is_empty());
        self.palette_list = self.palette_preferences.cached(self.path.as_deref());
        self.editing = Editing::Page(first);
        self.selected = None;
        self.zoom = None;
        self.canvas_scroll = 0.0;
        self.canvas_view_scroll.clear();
        self.media_query.clear();
        self.undo.clear();
        self.redo.clear();
        self.pending = None;
        self.frame_start = None;
        self.revision += 1;
        self.preview = None;
        self.preview_kind = PreviewKind::Preview;
        self.test_mode_confirm_end = false;
        self.test_panel = TestPanel::None;
        self.test_sync_due = None;
        self.run_more_open = false;
        self.test_highlight = None;
        self.test_inspect = false;
        self.test_tree_query.clear();
        self.test_debug_query.clear();
        self.story = Default::default();
        self.page_overview.close_for_project_change();
        self.view = View::Editor;
        self.code_rewrite_notice.clear();
        if !rewritten.is_empty() {
            let mut before = self.project.clone();
            for r in &rewritten { crate::codegen::custom_rewrite::put_back(&mut before, r); }
            self.undo.push(before);
            // Saved without the notice: shown once.
            self.dirty_at = Some(self.time);
            self.code_rewrite_notice = rewritten;
            self.code_rewrite_undo = true;
        }
    }

    pub fn toast(&mut self, msg: impl Into<String>) {
        self.toasts.push((msg.into(), self.time + 3.0));
    }

    /// A refusal's toast: the red ⓘ before its line (widgets/flutterflow/11-verticaldivider/00-refus-dans-column).
    pub fn toast_error(&mut self, msg: impl Into<String>) {
        self.toasts.push((format!("{TOAST_ERROR}{}", msg.into()), self.time + 3.0));
    }

    pub fn select_palette_view(&mut self, list: bool) {
        self.palette_list = list;
        self.palette_preferences.select(self.path.as_deref(), list);
    }

    pub fn sync_palette_view(&mut self, storage: &mut dyn eframe::Storage) {
        self.palette_list = self.palette_preferences.restore(storage, self.path.as_deref());
        self.palette_preferences.flush(storage);
    }

    // ------------------------------------------------------------ editing helpers

    pub fn root(&self) -> Option<&Node> {
        match self.editing {
            Editing::Page(id) => self.project.page(id).map(|p| &p.root),
            Editing::Component(id) => self.project.component(id).map(|c| &c.root),
        }
    }

    pub fn root_mut(&mut self) -> Option<&mut Node> {
        match self.editing {
            Editing::Page(id) => self.project.pages.iter_mut().find(|p| p.id == id).map(|p| &mut p.root),
            Editing::Component(id) => self.project.components.iter_mut().find(|c| c.id == id).map(|c| &mut c.root),
        }
    }

    pub fn page(&self) -> Option<&Page> {
        match self.editing {
            Editing::Page(id) => self.project.page(id),
            _ => None,
        }
    }

    pub fn page_mut(&mut self) -> Option<&mut Page> {
        match self.editing {
            Editing::Page(id) => self.project.pages.iter_mut().find(|p| p.id == id),
            _ => None,
        }
    }

    pub fn selected_node(&self) -> Option<&Node> {
        let id = self.selected?;
        self.find_widget(id)
    }

    pub fn selected_node_mut(&mut self) -> Option<&mut Node> {
        let id = self.selected?;
        self.find_widget_mut(id)
    }

    /// A widget of what is being edited: under its root, or the page's app bar title (crate::app_bar_title).
    pub fn find_widget(&self, id: u64) -> Option<&Node> {
        // The page's other widgets: its AppBar's title, Leading, Actions, background and Bottom, its FAB's Icon, its
        // drawers' content (`Page::slots`).
        self.root()?.find(id).or_else(|| self.page().and_then(|p| p.find_in_slots(id)).map(|(_, n)| n))
    }

    pub fn find_widget_mut(&mut self, id: u64) -> Option<&mut Node> {
        if self.root()?.find(id).is_some() { return self.root_mut()?.find_mut(id); }
        self.page_mut()?.find_in_slots_mut(id)
    }

    /// Whether the widget selected is the page's app bar title (crate::app_bar_title).
    pub fn title_selected(&self) -> bool {
        // A title that isn't a Text is selected as any widget (`Page::slots`).
        self.selected.is_some_and(|id| self.page().is_some_and(|p| crate::app_bar_title::find(p, id).is_some_and(|n| n.kind == crate::model::Kind::Text)))
    }

    /// Reveal a canvas selection in the same tree used for editing its hierarchy.
    pub fn select_canvas_widget(&mut self, ctx: &egui::Context, id: u64) {
        self.selected = Some(id);
        self.left = LeftTab::Pages;
        ctx.data_mut(|data| {
            data.insert_temp(egui::Id::new("widget_tree_only"), true);
            data.insert_temp(egui::Id::new("widget_tree_query"), String::new());
            if !data.get_persisted::<bool>(egui::Id::new("lock_widget_tree_scroll_position")).unwrap_or(false) {
                data.insert_temp(egui::Id::new("reveal_widget"), id);
            } else {
                data.remove::<u64>(egui::Id::new("reveal_widget"));
            }
        });
        let mut ancestor = id;
        while let Some((parent, _)) = self.root().and_then(|root| root.parent_of(ancestor)) {
            self.collapsed.remove(&parent);
            ancestor = parent;
        }
        ctx.request_repaint();
    }

    pub fn editing_name(&self) -> String {
        match self.editing {
            Editing::Page(id) => self.project.page(id).map(|p| p.name.clone()).unwrap_or_default(),
            Editing::Component(id) => self.project.component(id).map(|c| c.name.clone()).unwrap_or_default(),
        }
    }

    /// Where a new widget goes: into the selected widget if it can hold one, else after it.
    pub fn insert_target(&self) -> Option<(u64, usize)> {
        let root = self.root()?;
        if let Some(sel) = self.selected.and_then(|id| root.find(id)) {
            if sel.can_take_child() {
                return Some((sel.id, sel.children.len()));
            }
            if let Some((parent, i)) = root.parent_of(sel.id) {
                return Some((parent, i + 1));
            }
        }
        if root.can_take_child() {
            Some((root.id, root.children.len()))
        } else {
            None
        }
    }

    pub fn insert_node(&mut self, node: Node, target: Option<(u64, usize)>) {
        let target = target.or_else(|| self.insert_target());
        let Some((parent, idx)) = target else {
            self.toast("Select a widget that can hold children first");
            return;
        };
        let id = node.id;
        let mut refused = None;
        if self.root().is_some_and(|root| crate::model::nests_tab_bar(root, parent, &node)) {
            refused = Some("Cannot place a Tab Bar inside another Tab Bar".to_string());
        }
        // An instance of a component that shows the one being edited (directly or through others): a cycle.
        if let Editing::Component(editing) = self.editing {
            if crate::model::reaches_component(&self.project, &node, editing) {
                refused = Some("A component can't contain itself".to_string());
            }
        }
        if let Some(root) = self.root_mut().filter(|_| refused.is_none()) {
            if let Some(p) = root.find_mut(parent) {
                if let Some(why) = p.refusal(node.kind) {
                    refused = Some(why);
                } else {
                    let idx = idx.min(p.children.len());
                    p.children.insert(idx, node);
                }
            }
        }
        if let Some(why) = refused {
            // The page is selected again, as in the original (widgets/flutterflow/11-verticaldivider/00).
            self.toast_error(why);
            self.selected = None;
            return;
        }
        self.selected = Some(id);
    }

    pub fn add_kind(&mut self, kind: Kind, target: Option<(u64, usize)>) {
        let mut node = Node::new(kind);
        // What the palette's tile gives the widget in FlutterFlow (crate::widgets::palette_defaults).
        crate::widgets::palette_defaults(&mut node);
        crate::theme::apply_widget_defaults(&self.project, &mut node);
        self.insert_node(node, target);
    }

    pub fn add_component(&mut self, comp: u64, target: Option<(u64, usize)>) {
        if self.editing == Editing::Component(comp) {
            self.toast("A component can't contain itself");
            return;
        }
        let mut n = Node::new(Kind::ComponentRef).with(|p| *p.component_mut() = comp);
        if let Some(component) = self.project.component(comp) {
            for name in crate::extra::child_slot_names(component) {
                let mut slot = Node::new(Kind::PlaceholderWidget);
                slot.name = name;
                n.children.push(slot);
            }
        }
        self.insert_node(n, target);
    }

    /// Why `id` can't leave its parent for another one (a drag in the tree or on the canvas): what the original's
    /// deleteChild refuses (delete_selected), and a Tab Bar's tabs and pages, which only its "Active Tab" selector
    /// adds and removes. Moving them out left a Tab Bar with an odd child, an instance without its child slot, a
    /// Page View without a page.
    pub fn leaving_refusal(&self, id: u64) -> Option<String> {
        let root = self.root()?;
        let (parent, _) = root.parent_of(id)?;
        let p = root.find(parent)?;
        match p.kind {
            Kind::PageView | Kind::Carousel if p.children.len() == 1 => Some("Cannot delete the only page".into()),
            Kind::ComponentRef => Some("Can only delete child widgets by navigating inside the component".into()),
            Kind::SlidableListTile if p.children.len() <= 1 => Some("Cannot delete the only SlidableActionWidget. If you do not want this ListTile to be slidable, uncheck the slidable box in the ListTile \"Slidable Properties\"".into()),
            Kind::PaginatedDataTable => Some("Cannot delete header or cell data widgets. You are free, however, to modify their contents.".into()),
            Kind::TabBar => Some("Add a tab in the \"Active Tab\" selector".into()),
            _ => None,
        }
    }

    pub fn delete_selected(&mut self) {
        let Some(id) = self.selected else { return };
        let is_root = self.root().map(|r| r.id == id).unwrap_or(false);
        if is_root {
            self.toast("The page's top widget can't be deleted");
            return;
        }
        // A widget of the page's slots (its AppBar's Leading, Actions, title, Bottom, a drawer's content: `Page::slots`).
        if self.root().is_some_and(|r| r.find(id).is_none()) {
            if let Some(page) = self.page_mut() { page.remove_from_slots(id); }
            self.selected = None;
            return;
        }
        let parent = self.root().and_then(|r| r.parent_of(id));
        // FFPageViewClass.deleteChild (0xba0bd8) / FFCarouselClass.deleteChild (0xba0770).
        if parent.is_some_and(|(p, _)| self.root().and_then(|r| r.find(p)).is_some_and(|n| matches!(n.kind, Kind::PageView | Kind::Carousel) && n.children.len() == 1)) {
            self.toast("Cannot delete the only page");
            return;
        }
        // childSlotDeleteMessage (0xba1710): an instance's child slot stays.
        if parent.is_some_and(|(p, _)| self.root().and_then(|r| r.find(p)).is_some_and(|n| n.kind == Kind::ComponentRef)) {
            self.toast("Can only delete child widgets by navigating inside the component");
            return;
        }
        // FFListTileClass.deleteChild (0xba0ac8): a slidable tile keeps at least one action.
        if parent.is_some_and(|(p, _)| self.root().and_then(|r| r.find(p)).is_some_and(|n| n.kind == Kind::SlidableListTile && n.children.len() <= 1)) {
            self.toast("Cannot delete the only SlidableActionWidget. If you do not want this ListTile to be slidable, uncheck the slidable box in the ListTile \"Slidable Properties\"");
            return;
        }
        // FFPaginatedDataTableClass.deleteChild (0xba0ce4): headers and cells stay.
        if parent.is_some_and(|(p, _)| self.root().and_then(|r| r.find(p)).is_some_and(|n| n.kind == Kind::PaginatedDataTable)) {
            self.toast("Cannot delete header or cell data widgets. You are free, however, to modify their contents.");
            return;
        }
        // FFTabBarClass.deleteChild (0xba12fc): a tab goes with its page; the last tab and a
        // page on its own can't be deleted.
        if let Some((bar, index)) = parent.filter(|(p, _)| self.root().and_then(|r| r.find(*p)).is_some_and(|n| n.kind == Kind::TabBar)) {
            let count = self.root().and_then(|r| r.find(bar)).map(|n| n.children.len()).unwrap_or(0);
            if count <= 2 {
                self.toast("Cannot delete the only tab");
                return;
            }
            if index % 2 == 1 {
                self.toast("Cannot delete a tab view, only tabs.");
                return;
            }
            if let Some(n) = self.root_mut().and_then(|r| r.find_mut(bar)) {
                let end = (index + 2).min(n.children.len());
                n.children.drain(index..end);
                let tabs = crate::model::tab_bar_parts(n).0.len();
                n.props.tab_bar_mut().active = n.props.tab_bar().active.min(tabs.saturating_sub(1));
            }
            self.selected = Some(bar);
            return;
        }
        if let Some(root) = self.root_mut() {
            root.remove(id);
        }
        self.selected = parent.map(|(p, _)| p);
    }

    pub fn duplicate_selected(&mut self) {
        let Some(id) = self.selected else { return };
        let Some(node) = self.root().and_then(|r| r.find(id)).cloned() else { return };
        let Some((parent, i)) = self.root().and_then(|r| r.parent_of(id)) else { return };
        let copy = node.cloned_fresh();
        let cid = copy.id;
        if let Some(p) = self.root_mut().and_then(|r| r.find_mut(parent)) {
            if p.kind.is_single_child() || !p.can_take(copy.kind) {
                return;
            }
            p.children.insert(i + 1, copy);
        }
        self.selected = Some(cid);
    }

    pub fn move_selected(&mut self, delta: i32) {
        let Some(id) = self.selected else { return };
        let Some((parent, i)) = self.root().and_then(|r| r.parent_of(id)) else { return };
        // A Tab Bar alternates tab and page, a data table keeps its headers before their cells: ⌥↑ / ⌥↓ swapped a tab
        // with a page (or a header with a cell) and broke them.
        if self.root().and_then(|r| r.find(parent)).is_some_and(|p| matches!(p.kind, Kind::TabBar | Kind::PaginatedDataTable)) { return; }
        if let Some(p) = self.root_mut().and_then(|r| r.find_mut(parent)) {
            let j = i as i32 + delta;
            if j >= 0 && (j as usize) < p.children.len() {
                p.children.swap(i, j as usize);
            }
        }
    }

    /// Move an existing widget into `parent` at `idx` (refuses moving into itself).
    pub fn move_node(&mut self, id: u64, parent: u64, idx: usize) {
        let Some(root) = self.root() else { return };
        if root.id == id {
            return;
        }
        if root.find(id).and_then(|n| n.find(parent)).is_some() {
            return;
        }
        if root.find(id).is_some_and(|n| crate::model::nests_tab_bar(root, parent, n)) {
            return;
        }
        let old = root.parent_of(id);
        if old.is_some_and(|(op, _)| op != parent) {
            if let Some(why) = self.leaving_refusal(id) {
                self.toast(why);
                return;
            }
        }
        let Some(root) = self.root_mut() else { return };
        let Some(node) = root.remove(id) else { return };
        let mut idx = idx;
        if let Some((op, oi)) = old {
            if op == parent && oi < idx {
                idx -= 1;
            }
        }
        if let Some(p) = root.find_mut(parent) {
            if p.can_take(node.kind) {
                let idx = idx.min(p.children.len());
                p.children.insert(idx, node);
                self.selected = Some(id);
                return;
            }
        }
        // put it back where it was if the target refused it
        if let Some((op, oi)) = old {
            if let Some(p) = root.find_mut(op) {
                p.children.insert(oi.min(p.children.len()), node);
            }
        }
    }

    pub fn wrap_selected(&mut self, kind: Kind) {
        let Some(id) = self.selected else { return };
        let Some((parent, i)) = self.root().and_then(|r| r.parent_of(id)) else { return };
        // The wrapper takes the widget's place: its parent must take the wrapper (a Tab Bar, a Rich Text, an
        // instance's slots don't) and the wrapper the widget (a Tab, a span, a header only live in their parent).
        let refusal = self.root().and_then(|root| {
            let node = root.find(id)?;
            let mut p = root.find(parent)?.clone();
            p.children.retain(|c| c.id != id);
            p.refusal(kind).or_else(|| Node::new(kind).refusal(node.kind)).or_else(|| crate::model::nests_tab_bar(root, parent, &Node::new(kind).kids(vec![node.clone()])).then(|| "Cannot place a Tab Bar inside another Tab Bar".to_string()))
        });
        if let Some(why) = refusal {
            self.toast(why);
            return;
        }
        let Some(root) = self.root_mut() else { return };
        let Some(node) = root.remove(id) else { return };
        let mut w = Node::new(kind);
        if kind == Kind::Container {
            w.props.width_mode = SizeMode::Auto;
            w.props.height_mode = SizeMode::Auto;
            *w.props.fill_mut() = ColorRef::None;
        }
        let wid = w.id;
        w.children.push(node);
        if let Some(p) = root.find_mut(parent) {
            p.children.insert(i, w);
        }
        self.selected = Some(wid);
    }

    pub fn convert_to_component(&mut self) {
        let Some(id) = self.selected else { return };
        let Some(node) = self.selected_node().cloned() else { return };
        if self.root().map(|r| r.id == id).unwrap_or(true) {
            return;
        }
        let name = crate::document_names::unique(&self.project, &format!("{}Component", node.kind.label()), "Component", false);
        let comp = Component { id: new_id(), name, root: node.cloned_fresh() };
        let cid = comp.id;
        self.project.components.push(comp);
        let Some((parent, i)) = self.root().and_then(|r| r.parent_of(id)) else { return };
        if let Some(root) = self.root_mut() {
            root.remove(id);
            if let Some(p) = root.find_mut(parent) {
                let inst = Node::new(Kind::ComponentRef).with(|p| *p.component_mut() = cid);
                let iid = inst.id;
                p.children.insert(i, inst);
                self.selected = Some(iid);
            }
        }
        self.toast("Converted to a component");
    }

    pub fn copy_selected(&mut self) {
        if let Some(n) = self.selected_node().cloned() {
            self.clipboard = Some(n);
            self.toast("Widget copied");
        }
    }

    pub fn save_selected_as_theme_widget(&mut self) {
        let Some(node) = self.selected_node().cloned() else { return };
        let style = crate::theme_widgets::from_node(&self.project, &node);
        let (id, name) = (style.id, style.name.clone());
        self.project.theme.widgets.push(style);
        if let Some(n) = self.selected_node_mut() { n.props.widget_theme = id; }
        self.toast(format!("Saved theme widget {name}"));
    }

    pub fn paste(&mut self) {
        if let Some(n) = self.clipboard.clone() {
            self.insert_node(n.cloned_fresh(), None);
        }
    }

    pub fn add_page(&mut self, name: &str, template: &str) {
        let name = crate::document_names::unique(&self.project, name, &format!("Page{}", self.project.pages.len() + 1), true);
        let mut page = page_from_template(template, &name);
        crate::settings_visual::apply_app_bar_default(&self.project, &mut page);
        let id = page.id;
        self.project.pages.push(page);
        self.editing = Editing::Page(id);
        self.selected = None;
        self.story.fitted = false;
    }

    pub fn duplicate_page(&mut self, id: u64) {
        let Some(mut page) = self.project.page(id).cloned() else { return };
        page.id = new_id();
        page.root = page.root.cloned_fresh();
        page.name = crate::document_names::unique(&self.project, &format!("{}Copy", page.name), "Page", true);
        page.route = route_for(&page.name);
        let copy_id = page.id;
        self.project.pages.push(page);
        // Keep the copy in the same explorer folder as its source.
        let mut folders = crate::file_editor::configuration(&self.project);
        for folder in &mut folders.folders {
            if folder.pages.contains(&id) { folder.pages.push(copy_id); }
        }
        if folders.folders.iter().any(|folder| folder.pages.contains(&copy_id)) {
            crate::file_editor::store(&mut self.project, &folders);
        }
        self.editing = Editing::Page(copy_id);
        self.selected = None;
        self.story.fitted = false;
    }

    pub fn delete_page(&mut self, id: u64) {
        if self.project.pages.len() <= 1 {
            self.toast("A project needs at least one page");
            return;
        }
        self.project.pages.retain(|p| p.id != id);
        if self.project.initial_page == id {
            self.project.initial_page = self.project.pages[0].id;
        }
        if self.editing == Editing::Page(id) {
            self.editing = Editing::Page(self.project.pages[0].id);
            self.selected = None;
        }
    }

    // ------------------------------------------------------------ undo, save

    fn track_changes(&mut self, ctx: &egui::Context) {
        let busy = ctx.input(|i| i.pointer.any_down()) || ctx.wants_keyboard_input();
        if let Some(start) = self.frame_start.take() {
            if start != self.project {
                self.revision += 1;
                if self.pending.is_none() {
                    self.pending = Some(start);
                }
                self.dirty_at = Some(self.time);
            }
        }
        if !busy {
            if let Some(p) = self.pending.take() {
                self.undo.push(p);
                if self.undo.len() > 200 {
                    self.undo.remove(0);
                }
                self.redo.clear();
            }
        }
        if let Some(t) = self.dirty_at {
            if self.time - t > 0.8 && !busy {
                if self.save() { self.dirty_at = None; }
                else { self.dirty_at = Some(self.time); }
            }
        }
    }

    pub fn do_undo(&mut self) {
        if let Some(p) = self.pending.take().or_else(|| self.undo.pop()) {
            let cur = std::mem::replace(&mut self.project, p);
            crate::file_editor::reconcile_source_history(&mut self.file_editor, &cur, &self.project);
            self.redo.push(cur);
            self.frame_start = None;
            self.revision += 1;
            self.fix_editing();
            self.dirty_at = Some(self.time);
        }
    }

    pub fn do_redo(&mut self) {
        if let Some(p) = self.redo.pop() {
            let cur = std::mem::replace(&mut self.project, p);
            crate::file_editor::reconcile_source_history(&mut self.file_editor, &cur, &self.project);
            self.undo.push(cur);
            self.frame_start = None;
            self.revision += 1;
            self.fix_editing();
            self.dirty_at = Some(self.time);
        }
    }

    pub fn fix_editing(&mut self) {
        let ok = match self.editing {
            Editing::Page(id) => self.project.page(id).is_some(),
            Editing::Component(id) => self.project.component(id).is_some(),
        };
        if !ok {
            self.editing = Editing::Page(self.project.pages[0].id);
        }
        if let Some(s) = self.selected {
            if self.root().and_then(|r| r.find(s)).is_none() {
                self.selected = None;
            }
        }
    }

    pub fn save(&mut self) -> bool {
        match self.write_project() {
            Ok(()) => true,
            Err(error) => {
                self.toast(error);
                false
            }
        }
    }

    fn write_project(&mut self) -> ModuleResult {
        if self.no_save {
            return Ok(());
        }
        let updated = self.project.updated;
        self.project.updated = now_secs();
        let path = self.path.clone().unwrap_or_else(|| projects_dir().join(format!("{}.json", now_secs())));
        match save_project(&path, &self.project) {
            Ok(()) => {
                if self.path.is_none() { self.palette_preferences.bind_new_file(&path); }
                self.path = Some(path);
                self.sync_status = crate::status_rules::SyncStatus::Sent;
                self.dirty_at = None;
                Ok(())
            }
            Err(error) => {
                self.project.updated = updated;
                self.sync_status = crate::status_rules::SyncStatus::TimedOut;
                Err(format!("Could not save project: {error}"))
            }
        }
    }

    // ------------------------------------------------------------ analyzer

    /// Problems the builder points out in the status bar (errors, warnings, suggestions).
    /// Since PLAN_MIGRATION.md phase 2 it also lists what blocks the export (names, missing images…), so the
    /// person sees why a download would fail.
    pub fn issues(&self) -> Vec<(u8, String, Option<(u64, u64)>)> {
        crate::diagnostics::of_project(&self.project).into_iter().map(|d| (d.severity as u8, d.message, d.at)).collect()
    }

    /// The same problems for any project: severity (2 error, 1 warning, 0 suggestion), message and, when it has
    /// one, the page or component and widget it is about. `--check-project` gives them to the AI agent.
    pub fn project_issues(p: &Project) -> Vec<(u8, String, Option<(u64, u64)>)> {
        let mut v = vec![];
        // IN APP PURCHASES: what a service turned on still lacks (crate::payments, the original's messages).
        // « Stripe Config: … » : the Issues panel shows the source in bold and opens its page (crate::diagnostics::entry).
        for (group, message) in crate::payments::issues(p) { v.push((2, format!("{group}: {message}"), None)); }
        for message in crate::dynamic_links_page::issues(p) { v.push((1, message, None)); }
        for (owner, node, error) in crate::inspector::widget_errors(p) { v.push((2, error, Some((owner, node)))); }
        // _orphanedChildSlotErrors (0x13f546c): a ChildSlot whose parameter is gone (crate::widgets::child_slot).
        for component in &p.components {
            for (severity, message) in crate::widgets::child_slot::orphaned(component) {
                v.push((severity, message, None));
            }
        }
        // On a page there is no Child Widget parameter (FlutterFlow can't place a slot there: shots/chasse-bugs/ff/C7);
        // one an import or the agent put there is its orphaned slot.
        for page in &p.pages {
            page.root.walk(&mut |n| if n.kind == Kind::ChildSlot {
                v.push((2, format!("Child Widget \"{}\" references a parameter that no longer exists. Delete this node or re-add the parameter.", n.props.label()), Some((page.id, n.id))));
            });
        }
        // A binding under a key its widget doesn't have does nothing: an old project keeps it (and previews), said at
        // its widget; the readers refuse a new one (ai_builder::fix_node, the Dart reader, --check-project).
        for (owner, _, node, _, problem) in crate::ai_builder::binding_issues(p) { v.push((1, problem, Some((owner, node)))); }
        if let Some(error) = crate::sources::cloud_package_error(p) { v.push((2, error, None)); }
        // FlutterFlow's « Data Type Setup » error (7.2.41, pp+0xf1210; seen: shots/chasse-bugs/ff/C8-11).
        for d in &p.data_types {
            if d.fields.is_empty() { v.push((2, format!("Data Type \"{}\" currently has no fields.", d.name), None)); }
        }
        // Platforms › Advanced Web Settings: a CORS proxy to deploy with Firebase, which FullApp doesn't deploy.
        for (severity, message) in crate::platforms_page::issues(p) { v.push((severity, message, None)); }
        // Firestore (« Firestore Setup »), then the INTEGRATIONS (Supabase Setup, SQLite Configuration, …), then what the
        // Firestore collections need from Firebase (« Firebase Setup », « Firestore Rules Setup »), in the original's order.
        for (severity, message) in crate::firebase_page::firestore_collection_issues(p) { v.push((severity, message, None)); }
        for (severity, message) in crate::integrations::issues(p) { v.push((severity, message, None)); }
        for (severity, message) in crate::firebase_page::firestore_project_issues(p) { v.push((severity, message, None)); }
        // FlutterFlow's « Environment Values Config » error (7.2.44): a value left empty in an environment.
        for (value, env) in crate::environments_page::missing_values(p) {
            v.push((2, crate::environments_page::missing_value_message(&value, &env), None));
        }
        for agent in &p.ai_agents {
            if let Some(error) = crate::schema::agent_name_error(&agent.name) {
                v.push((2, format!("AI Agent {}: {error}", agent.name), None));
            }
        }
        for group in &p.test_groups {
            if let Some(error) = crate::test_pilot::group_name_error(&group.name) {
                v.push((2, format!("Test Pilot {}: {error}", group.name), None));
            }
        }
        for error in crate::custom::project_errors(p) { v.push((2, error, None)); }
        for error in crate::file_editor::project_errors(p) { v.push((2, error, None)); }
        for source in &p.custom_code {
            if let Some(error) = crate::sources::source_error(source, &p.custom_code) { v.push((2, format!("{}: {error}", source.name), None)); }
        }
        let vars: HashSet<&str> = p.app_state.iter().map(|v| v.name.as_str()).collect();
        let mut check_actions = |acts: &[Action], page: u64, node: u64, v: &mut Vec<(u8, String, Option<(u64, u64)>)>| {
            let mut all = vec![];
            crate::actions::walk(acts, &mut |a| all.push(a));
            for a in all {
                // ScrollToIndexActionCodeGen.projectErrorsInternal (0x11cc2bc).
                if let Action::Do(c) = a {
                    if c.kind == "scroll_to_index" && !c.disabled {
                        let owner = p.page(page).map(|pg| &pg.root).or_else(|| p.component(page).map(|component| &component.root));
                        if let Some(error) = owner.and_then(|root| crate::actions::scroll_to_index_error(c, p, root)) {
                            v.push((2, error.into(), Some((page, node))));
                        }
                    }
                }
                // FlutterFlow names the widget whose action it is ("Alert Dialog action for Button…", seen in 7.2.41:
                // shots/chasse-bugs/ff/C4-1, C6-5), the page for a page's own actions; this said the page always.
                let root = p.page(page).map(|pg| &pg.root).or_else(|| p.component(page).map(|c| &c.root));
                let owner = root.and_then(|r| r.find(node)).filter(|_| node != 0).map(|n| n.display_name())
                    .or_else(|| p.page(page).map(|pg| pg.name.clone()).or_else(|| p.component(page).map(|c| c.name.clone())))
                    .unwrap_or_else(|| "This widget".into());
                for msg in crate::actions::problems(a, p) {
                    v.push((2, msg.replace("{owner}", &owner), Some((page, node))));
                }
                match a {
                    Action::NavigateTo { page: target } if p.page(*target).is_none() => {
                        v.push((2, format!("Navigate action for {owner} set to page that doesn't exist."), Some((page, node))))
                    }
                    Action::UpdateAppState { variable, .. } if !vars.contains(variable.as_str()) => {
                        v.push((2, format!("Update App State uses an unknown variable \"{variable}\""), Some((page, node))))
                    }
                    _ => {}
                }
            }
        };
        for pg in &p.pages {
            check_actions(&pg.on_load, pg.id, 0, &mut v);
            pg.root.walk(&mut |n| {
                for f in &n.flows {
                    check_actions(&f.actions, pg.id, n.id, &mut v);
                }
                let mut rest = if crate::custom::decode(n.props.text()).is_some() { "" } else { n.props.text().as_str() };
                while let Some(i) = rest.find("{{") {
                    if let Some(j) = rest[i..].find("}}") {
                        let key = rest[i + 2..i + j].trim();
                        if let Some(code) = key.strip_prefix('=') {
                            // A code expression is an action's value only (crate::code_expr), not a text's.
                            v.push((2, format!("\"{{{{={code}}}}}\": a code expression is only an action's value; a text shows a variable ({{{{name}}}}): compute the value into an app state variable in an action, or use a custom function"), Some((pg.id, n.id))));
                        } else if !vars.contains(key) {
                            v.push((2, format!("\"{key}\" isn't an app state variable"), Some((pg.id, n.id))));
                        }
                        rest = &rest[i + j + 2..];
                    } else {
                        break;
                    }
                }
                // A Button or IconButton without actions (crate::widgets::rules), before the other checks.
                if let Some((severity, message)) = crate::widgets::rules::missing_action(n, &pg.name) {
                    v.push((severity, message, Some((pg.id, n.id))));
                }
                // A component instance of a deleted component (crate::widgets::component_ref).
                if let Some((severity, message)) = crate::widgets::component_ref::missing_component(p, n) {
                    v.push((severity, message, Some((pg.id, n.id))));
                }
                // A condition from a custom function (`fn:{"name": …, "args": {"left": "{{x}}", …}}`): the variables its
                // arguments read; it said the whole call was an unknown variable (medica's specialty filter).
                if let Some(call) = n.props.visible_if.strip_prefix("fn:") {
                    let mut rest = call;
                    while let Some(i) = rest.find("{{") {
                        let Some(j) = rest[i..].find("}}") else { break };
                        let key = rest[i + 2..i + j].trim();
                        if !vars.contains(key) {
                            v.push((1, format!("Visibility uses an unknown variable \"{key}\""), Some((pg.id, n.id))));
                        }
                        rest = &rest[i + j + 2..];
                    }
                } else if !n.props.visible_if.is_empty() && !vars.contains(n.props.visible_if.as_str()) {
                    v.push((1, format!("Visibility uses an unknown variable \"{}\"", n.props.visible_if), Some((pg.id, n.id))));
                }
                // _orphanedChildSlotErrors (0x13f546c): an instance slot whose parameter is gone (crate::widgets::component_ref).
                for (severity, message, slot) in crate::widgets::component_ref::orphaned_slots(p, n, &pg.name) {
                    v.push((severity, message, Some((pg.id, slot))));
                }
                // A SlidableListTile without actions (crate::widgets::slidable_list_tile), before the checks below.
                if let Some((severity, message)) = crate::widgets::slidable_list_tile::missing_actions(n) {
                    v.push((severity, message, Some((pg.id, n.id))));
                }
                // Nested primary scrollables (Column, ListView, GridView), before the widget's own checks.
                if let Some((severity, message)) = crate::widgets::rules::nested_primary_scroll(n) {
                    v.push((severity, message, Some((pg.id, n.id))));
                }
                // ListViewCodeGen.projectErrorsInternal (0x4df278), in the original's order (crate::widgets::list_view).
                for (severity, message) in crate::widgets::list_view::issues(p, n) {
                    v.push((severity, message, Some((pg.id, n.id))));
                }
                // paginatedDataTableErrors (0x4e058c), at its place (crate::widgets::data_table).
                for (severity, message) in crate::widgets::data_table::issues(n) {
                    v.push((severity, message, Some((pg.id, n.id))));
                }
                // ActionInputsModule.baseVariableErrorMessage (0x23f1868).
                for error in crate::actions::action_input_errors(n) {
                    v.push((2, error.to_string(), Some((pg.id, n.id))));
                }
                // TabBarCodeGen.projectErrorsInternal (0x4e4544), at its place (crate::widgets::tab_bar).
                for (severity, message) in crate::widgets::tab_bar::issues(n) {
                    v.push((severity, message, Some((pg.id, n.id))));
                }
                // _misconfiguredFocusBorderErrors (0x13f5db4).
                for error in crate::inspector::focus_border_errors(n) {
                    v.push((2, error.into(), Some((pg.id, n.id))));
                }
                // "Add Warnings for Semantic Widgets" (0x13fa3c8, a warning).
                if let Some(warning) = crate::inspector::missing_semantic_label_warning(p, n) {
                    v.push((1, warning, Some((pg.id, n.id))));
                }
                // Spans outside a RichText, before the registry's rules, whose nested dynamic children warning
                // (crate::widgets::rules) came after it.
                for (severity, message, span) in crate::widgets::rules::misplaced_spans(n) {
                    v.push((severity, message, Some((pg.id, span))));
                }
                // The rules of the widget's kind in the registry (crate::widgets).
                if let Some(spec) = crate::widgets::spec(n.kind) {
                    for (severity, message) in (spec.rules)(p, n) {
                        v.push((severity, message, Some((pg.id, n.id))));
                    }
                }
            });
            // An empty page is not a problem: FlutterFlow's new blank project (an empty HomePage) shows « No issues ».
        }
        v
    }

    // ------------------------------------------------------------ preview

    pub fn start_preview(&mut self) {
        let first = match self.editing {
            Editing::Page(id) => id,
            _ => self.project.initial_page,
        };
        let mut rt = Runtime::from_project(&self.project);
        for v in &self.project.app_state {
            rt.app_state.insert(v.name.clone(), crate::render::initial_value(v));
        }
        let mut pv = Preview {
            rt,
            stack: vec![first],
            t0: self.time,
            snack: None,
            dialog: None,
            queue: VecDeque::new(),
            wait_until: 0.0,
            dark: self.canvas_dark,
            scroll_to_item: None,
            focus_pin: None,
            menu: None,
            menu_search: String::new(),
            tooltip: None,
            key_focus: None,
            last_tick: self.time,
            log: vec!["Preview started".into()],
            drawer: None,
            confirm: None,
            sheet: None,
            loop_guard: 0,
            transition: ("None".into(), 0.0),
            from: None,
            next_nav: None,
            reorder: None,
            language: None,
        };
        if let Some(p) = self.project.page(first) {
            pv.queue.extend(p.on_load.iter().cloned());
            pv.rt.page_state = page_state_defaults(p);
        }
        self.preview = Some(pv);
        self.preview_kind = PreviewKind::Preview;
        self.preview_zoom = 1.0;
        self.preview_screenshot_mode = false;
    }

    /// The purple Test button: Test Mode owns the workspace and starts the local session (FlutterFlow's Test Mode
    /// opens its own tab and gets the session ready). The page starts it on its first frame, once it can lay out.
    pub fn open_test_mode(&mut self) {
        self.left = LeftTab::TestMode;
        self.test_mode_autostart = true;
        self.test_mode_confirm_end = false;
    }

    /// The same device screen, drawn by Test Mode's page: no Preview Mode header, its toolbar is above it.
    pub fn start_test_preview(&mut self) {
        self.start_preview();
        self.preview_kind = PreviewKind::Test;
    }

    /// The run triangle in the menu: build the local web app (FlutterFlow's Run Mode opens it in a browser).
    pub fn start_run_mode(&mut self, ctx: &egui::Context) {
        if self.dart_preview.begin(&self.project, ctx, &self.local.custom_sdk, crate::dart_preview::OpenWhenBuilt::Browser) {
            self.toast("Building Run Mode…");
        } else {
            self.local.open = true;
            self.local.step = 0;
            self.toast("Set up Flutter in Local Run before running the app.");
        }
    }

    /// Test Mode's "Sync changes automatically": while a session is open, edits rebuild its compiled web app
    /// after a short debounce, even when the person went back to the builder to make them.
    fn test_mode_sync(&mut self, ctx: &egui::Context) {
        if !self.test_auto_sync || self.preview_kind != PreviewKind::Test || self.preview.is_none() {
            self.test_sync_due = None;
            return;
        }
        if self.dart_preview.building() || self.dart_preview.is_synced(&self.project) {
            self.test_sync_due = None;
            return;
        }
        let due = *self.test_sync_due.get_or_insert(self.time + 1.5);
        if self.time >= due {
            self.test_sync_due = None;
            self.dart_preview.begin(&self.project, ctx, &self.local.custom_sdk, crate::dart_preview::OpenWhenBuilt::None);
            self.toast("Test Mode synced your changes.");
        }
    }

    pub fn run_preview_actions(&mut self, ctx: &egui::Context) {
        let time = self.time;
        let Some(pv) = self.preview.as_mut() else { return };
        // count down running timers
        if time - pv.last_tick >= 1.0 {
            pv.last_tick = time;
            for v in pv.rt.vals.values_mut() {
                if v.on == Some(true) {
                    if let Some(n) = v.num.as_mut() {
                        if *n > 0.0 {
                            *n -= 1.0;
                        }
                    }
                }
            }
        }
        // A page's On Page Load runs after its first frame (FlutterFlow's `addPostFrameCallback`): after a navigation
        // the rest of the queue waits for the next frame. A page whose On Page Load navigates to itself (golden
        // tiny.json, Page2) ran its actions forever in one frame: the builder froze, then the system killed it.
        let mut navigated = false;
        while time >= pv.wait_until && !navigated {
            // dialogs, sheets and confirmations are awaited before the next action
            if pv.dialog.is_some() || pv.confirm.is_some() || pv.sheet.is_some() {
                break;
            }
            let Some(a) = pv.queue.pop_front() else { break };
            if !matches!(a, Action::Do(_) | Action::Conditional { .. } | Action::Loop { .. } | Action::Parallel { .. } | Action::TryCatch { .. }) {
                pv.log.push(format!("Action: {}", a.title()));
            }
            match a {
                Action::NavigateTo { page } => {
                    if let Some(pg) = self.project.page(page) {
                        let (kind, ms, allow_back) = pv.next_nav.take().unwrap_or((crate::actions::TRANSITION_DEFAULT.into(), crate::actions::TRANSITION_DEFAULT_MS, true));
                        pv.transition = (kind, ms);
                        let is_nav = self.project.show_nav_bar && pg.nav_item.is_some();
                        pv.from = pv.stack.last().copied();
                        if is_nav || !allow_back {
                            pv.stack = vec![page];
                        } else {
                            pv.stack.push(page);
                        }
                        pv.t0 = time;
                        pv.queue.extend(pg.on_load.iter().cloned());
                        pv.rt.page_state = page_state_defaults(pg);
                        navigated = true;
                    }
                }
                Action::NavigateBack => {
                    // safePop (generator template at 0x3f65bb8): pop if possible, else go('/')
                    pv.from = pv.stack.last().copied();
                    if pv.stack.len() > 1 {
                        pv.stack.pop();
                    } else {
                        let home = self.project.initial_page;
                        if let Some(pg) = self.project.page(home) {
                            pv.rt.page_state = page_state_defaults(pg);
                        }
                        if pv.stack.last() == Some(&home) {
                            continue;
                        }
                        pv.stack = vec![home];
                        if let Some(pg) = self.project.page(home) {
                            pv.queue.extend(pg.on_load.iter().cloned());
                        }
                    }
                    pv.t0 = time;
                    navigated = true;
                }
                Action::ShowSnackBar { message, millis } => {
                    let msg = pv.rt.resolve(&message);
                    pv.snack = Some((msg, time + millis as f64 / 1000.0));
                }
                Action::UpdateAppState { variable, op, value, index } => {
                    let ty = self.project.app_state.iter().find(|v| v.name == variable).map(|v| (v.ty, v.default.clone()));
                    if let Some((ty, default)) = ty {
                        let cur = pv.rt.app_state.get(&variable).cloned().unwrap_or_default();
                        let num = |s: &str| s.trim().parse::<f64>().unwrap_or(0.0);
                        let fmt = |x: f64| if ty == VarType::Integer { format!("{}", x.round() as i64) } else { format!("{x}") };
                        let new = match op {
                            StateOp::Set => pv.rt.resolve(&value),
                            StateOp::Toggle => (cur.trim() != "true").to_string(),
                            StateOp::Increment => fmt(num(&cur) + if value.is_empty() { 1.0 } else { num(&value) }),
                            StateOp::Decrement => fmt(num(&cur) - if value.is_empty() { 1.0 } else { num(&value) }),
                            StateOp::Clear => default,
                            op => crate::actions::list_update(&cur, ty, op, &pv.rt.resolve(&value), &pv.rt.resolve(&index)),
                        };
                        pv.rt.app_state.insert(variable, new);
                    }
                }
                Action::LaunchUrl { url } => ctx.open_url(egui::OpenUrl::new_tab(url)),
                Action::Wait { millis } => pv.wait_until = time + millis as f64 / 1000.0,
                Action::CopyToClipboard { text } => {
                    ctx.copy_text(pv.rt.resolve(&text));
                    pv.snack = Some(("Copied to clipboard".into(), time + 2.0));
                }
                Action::ShowAlertDialog { title, message } => {
                    pv.dialog = Some((title, pv.rt.resolve(&message)));
                }
                Action::ToggleDarkMode => pv.dark = !pv.dark,
                Action::Do(call) => {
                    if call.disabled {
                        continue;
                    }
                    // A state update setting several fields: each in turn (crate::actions::each_field).
                    if !crate::actions::more_fields(&call).is_empty() {
                        for each in crate::actions::each_field(&call).into_iter().rev() { pv.queue.push_front(Action::Do(each)); }
                        continue;
                    }
                    if let Some(old) = crate::actions::to_legacy(&call) {
                        if call.kind == "navigate_to" {
                            let ms = call.get("duration").trim().parse::<f32>().unwrap_or(crate::actions::TRANSITION_DEFAULT_MS);
                            pv.next_nav = Some((call.get("transition").to_string(), ms, call.get("allow_back") != "false"));
                        }
                        pv.queue.push_front(old);
                        continue;
                    }
                    crate::actions::run_call(&call, pv, &self.project, ctx, time);
                }
                Action::Conditional { condition, then, else_ifs, otherwise } => {
                    // the first check that passes wins; otherwise the Else actions run
                    let (label, list) = if crate::actions::eval(&condition, &pv.rt) {
                        ("TRUE".to_string(), then)
                    } else if let Some((k, e)) = else_ifs.iter().enumerate().find(|(_, e)| crate::actions::eval(&e.condition, &pv.rt)) {
                        (format!("ELSE IF {}", k + 1), e.actions.clone())
                    } else {
                        (if else_ifs.is_empty() { "FALSE" } else { "ELSE" }.to_string(), otherwise)
                    };
                    pv.log.push(format!("Conditional: {} → {label}", crate::actions::cond_text(&condition)));
                    for x in list.into_iter().rev() {
                        pv.queue.push_front(x);
                    }
                }
                Action::Loop { condition, body } => {
                    pv.loop_guard += 1;
                    if pv.loop_guard < 1000 && crate::actions::eval(&condition, &pv.rt) {
                        pv.queue.push_front(Action::Loop { condition, body: body.clone() });
                        for x in body.into_iter().rev() {
                            pv.queue.push_front(x);
                        }
                    }
                }
                Action::LoopBreak => {
                    while let Some(x) = pv.queue.pop_front() {
                        if matches!(x, Action::Loop { .. }) {
                            break;
                        }
                    }
                }
                Action::Terminate => pv.queue.clear(),
                Action::Parallel { branches } => {
                    for x in branches.into_iter().flatten().collect::<Vec<_>>().into_iter().rev() {
                        pv.queue.push_front(x);
                    }
                }
                Action::TryCatch { body, catch } => {
                    let fails = crate::actions::would_fail(&body, &self.project);
                    pv.log.push(format!("Try/Catch → {}", if fails { "CATCH" } else { "TRY" }));
                    for x in (if fails { catch } else { body }).into_iter().rev() {
                        pv.queue.push_front(x);
                    }
                }
            }
        }
        if pv.snack.as_ref().map(|s| time > s.1).unwrap_or(false) {
            pv.snack = None;
        }
    }

    // ------------------------------------------------------------ chrome

    fn shortcuts(&mut self, ctx: &egui::Context) {
        // Let an open menu/picker handle its own keys. In particular, Escape
        // must close the picker before it can deselect the canvas widget, and
        // Delete must not remove a widget behind the picker.
        if egui::Popup::is_any_open(ctx) || self.schema.skills.editor.is_some() || self.schema.skills.deleting.is_some() { return; }
        let typing = ctx.wants_keyboard_input();
        let (z, shift_z, y, k, d, c, v, del, esc, p, up, down) = ctx.input(|i| {
            let cmd = i.modifiers.command;
            (
                cmd && !i.modifiers.shift && i.key_pressed(egui::Key::Z),
                cmd && i.modifiers.shift && i.key_pressed(egui::Key::Z),
                cmd && i.key_pressed(egui::Key::Y),
                cmd && i.key_pressed(egui::Key::K),
                cmd && !i.modifiers.shift && i.key_pressed(egui::Key::D),
                cmd && i.key_pressed(egui::Key::C),
                cmd && i.key_pressed(egui::Key::V),
                i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace),
                i.key_pressed(egui::Key::Escape),
                cmd && i.key_pressed(egui::Key::P),
                i.modifiers.alt && i.key_pressed(egui::Key::ArrowUp),
                i.modifiers.alt && i.key_pressed(egui::Key::ArrowDown),
            )
        });
        if k {
            self.command_open = !self.command_open;
            self.command_query.clear();
        }
        // ⌘⇧D: the builder's light / dark look (project menu "Light Mode ⌘⇧D", round13/home).
        if ctx.input(|i| i.modifiers.command && i.modifiers.shift && i.key_pressed(egui::Key::D)) {
            self.dashboard.light = !self.dashboard.light;
        }
        if esc && self.flow_editor.is_some() {
            // the Action Flow Editor closes itself
        } else if esc {
            if self.command_open {
                self.command_open = false;
            } else if self.show_code {
                self.show_code = false;
            } else if self.preview.is_some() {
                self.preview = None;
                self.preview_kind = PreviewKind::Preview;
                self.test_mode_confirm_end = false;
            } else {
                self.selected = None;
            }
        }
        if self.view != View::Editor || self.preview.is_some() {
            return;
        }
        // Tab+1, Tab+2, Tab+3: the palette, the File Explorer & Widget Tree (the File Explorer when the views are
        // separate, the Widget Tree on Tab+3 then), Search.
        let separated = crate::left::explorer_separated(ctx);
        if let Some((tab, tree)) = ctx.input(|input| {
            if !input.key_down(egui::Key::Tab) { return None; }
            [(egui::Key::Num1, (LeftTab::Palette, false)), (egui::Key::Num2, (LeftTab::Pages, false)),
                (egui::Key::Num3, if separated { (LeftTab::Pages, true) } else { (LeftTab::Search, false) })].into_iter()
                .find_map(|(key, tab)| input.key_pressed(key).then_some(tab))
        }) {
            self.left = tab;
            if tab != LeftTab::Pages { crate::file_editor::close(self); }
            if tab == LeftTab::Pages {
                ctx.data_mut(|data| data.insert_temp(egui::Id::new("widget_tree_only"), tree));
            }
        }
        if p {
            self.start_preview();
        }
        if typing {
            return;
        }
        if z {
            self.do_undo();
        }
        if shift_z || y {
            self.do_redo();
        }
        // These commands edit the canvas selection. File workspaces and full
        // pages keep that selection for when the person returns, but must not
        // delete, duplicate or move a widget that is no longer on screen.
        if !crate::workspace::is_builder_tab(self.left)
            || crate::file_editor::active(self)
            || self.page_overview.open || self.show_code || self.command_open
            || self.flow_editor.is_some()
        {
            return;
        }
        if d {
            self.duplicate_selected();
        }
        if c {
            self.copy_selected();
        }
        if v {
            self.paste();
        }
        if del {
            self.delete_selected();
        }
        if up {
            self.move_selected(-1);
        }
        if down {
            self.move_selected(1);
        }
    }

    fn build_toolbar(&mut self, ui: &mut Ui, shell: &mut Shell) {
        let width = ui.available_width();
        let name = if width >= 180.0 { self.project.name.clone() } else { String::new() };
        let r = ui.add(egui::Button::new((RichText::new(name).strong().size(TITLE_TEXT_SIZE), lucide(LUCIDE_CHEVRONS_UP_DOWN, 13.0).color(MUTED))).frame(false).truncate())
            .on_hover_text(&self.project.name);
        egui::Popup::menu(&r).show(|ui| {
            ui.set_min_width(200.0);
            // FlutterFlow's project menu (captures 22/11, barre-haut/01-menu-projet): its entries first, then FullApp's
            // own (rename, history, download…) under a separator. Where FlutterFlow writes its name, FullApp writes
            // « FullApp » (docs/parite_methode.md).
            let project_id = format!("{}-{:06x}", self.project.name.to_lowercase().replace(' ', "-"),
                self.project.pages.iter().map(|p| p.id).fold(0u64, |a, b| a.wrapping_mul(31).wrapping_add(b)) & 0xffffff);
            if ui.button("⧉  Copy Project ID").clicked() {
                ui.ctx().copy_text(project_id.clone());
                ui.close();
            }
            ui.label(RichText::new(&project_id).size(11.5).color(MUTED));
            if ui.button("⌂  Home").clicked() {
                shell.request(Request::Dashboard);
                ui.close();
            }
            if ui.button(format!("{}    ⌘⇧D", if self.dashboard.light { "☾  Dark Mode" } else { "☀  Light Mode" })).clicked() {
                self.dashboard.light = !self.dashboard.light;
                ui.close();
            }
            if ui.button("◐  Switch to Classic UI").clicked() { ui.close(); }
            if ui.button("🎓  New Builder Tour").clicked() { ui.close(); }
            ui.menu_button("❓  Need Help", |ui| {
                if ui.button("Documentation").clicked() { ui.close(); }
                if ui.button("Keyboard Shortcuts").clicked() { ui.close(); }
            });
            if ui.button("⌨  Keyboard Shortcuts").clicked() { ui.close(); }
            if ui.button("🔗  Copy Project Link").clicked() {
                ui.ctx().copy_text(format!("https://app.flutterflow.io/project/{project_id}"));
                ui.close();
            }
            if ui.button("✨  What's New").clicked() { ui.close(); }
            ui.label(RichText::new("FullApp v7.2.44, Nov 20, 2026").size(11.0).color(MUTED));
            ui.label(RichText::new("Flutter v3.47.8").size(11.0).color(MUTED));
            ui.separator();
            if ui.button("⌂  Back to Dashboard").clicked() {
                shell.request(Request::Dashboard);
                ui.close();
            }
            if ui.button("✏  Rename project").clicked() {
                self.rename_project = Some(self.project.name.clone());
            }
            if ui.button("⚙  Project settings").clicked() {
                self.left = LeftTab::Settings;
            }
            if ui.button("Version history").clicked() {
                if self.path.is_none() { self.save(); }
                self.versions.open = true;
                ui.close();
            }
            if ui.button("⬇  Download code…").clicked() {
                self.download_code();
            }
            if ui.add_enabled(self.page().is_some() && !self.page_capture.busy(), egui::Button::new("Send page to Screen…")).clicked() {
                self.page_capture.open(
                    self.current_device(), self.landscape, self.canvas_safe_area, self.canvas_dark,
                    crate::localization::shown_language(&self.project),
                );
                ui.close();
            }
            if ui.button("Send theme to Design").clicked() {
                let (theme, warnings) = crate::design_import::theme_for_design(&self.project.theme);
                shell.request(Request::Send {
                    to: ModuleId::Design,
                    message: fullapp_kit::ModuleMessage::ApplyTheme(theme),
                });
                self.design_import_warnings = warnings;
                ui.close();
            }
            // round13/home/project-menu.png: "Light Mode  ⌘⇧D" ("Dark Mode" while light).
            if ui.button(format!("{}    ⌘⇧D", if self.dashboard.light { "☾  Dark Mode" } else { "☀  Light Mode" })).clicked() {
                self.dashboard.light = !self.dashboard.light;
                ui.close();
            }
            crate::native_window::appearance_menu(ui);
            ui.separator();
            if ui.button("+  New page").clicked() {
                self.new_page = Some(NewPageDialog { name: String::new(), template: 0, component: false, description: String::new(), templates: true, item: None });
            }
        });
        if width >= 310.0 {
            let can_undo = !self.undo.is_empty() || self.pending.is_some();
            // FlutterFlow's undo button: hovering says what Undo would do; right-click opens Edit History
            // (captures 22/11, barre-haut/02-menu-edit-history).
            let undo = ui.add_enabled(can_undo, egui::Button::new(chrome_icon("undo_outlined", 17.0)).frame(false))
                .on_hover_text(if can_undo { "Undo Changes (⌘Z)" } else { "Undo Changes (⌘Z)\nNothing to undo\nRight-click or long-press for history" });
            if undo.clicked() {
                shell.request(Request::Undo);
            }
            undo.context_menu(|ui| {
                ui.label(RichText::new("Edit History").strong());
                ui.separator();
                if can_undo {
                    if ui.button("Undo Changes").clicked() { shell.request(Request::Undo); ui.close(); }
                } else {
                    ui.add_enabled(false, egui::Button::new("Nothing to undo"));
                }
                if !self.redo.is_empty() {
                    if ui.button("Redo").clicked() { shell.request(Request::Redo); ui.close(); }
                }
            });
            if ui.add_enabled(!self.redo.is_empty(), egui::Button::new(chrome_icon("redo_outlined", 17.0)).frame(false)).on_hover_text("Redo (⇧⌘Z)").clicked() {
                shell.request(Request::Redo);
            }
        }
        if width >= 450.0 {
            let label = match self.editing {
                Editing::Page(_) => self.editing_name(),
                Editing::Component(_) => format!("◇ {}", self.editing_name()),
            };
            ui.add(egui::Label::new(RichText::new(label).color(TEXT).size(TITLE_TEXT_SIZE)).truncate());
            if let Some(pg) = self.page() {
                ui.label(chrome_icon("link_outlined", 16.0).color(MUTED)).on_hover_text(format!("Route: {}", pg.route));
            }
        }

        let search_w = 312.0;
        let search_clicked = if ui.available_width() >= search_w + 44.0 {
            let centred = ui.ctx().content_rect().center().x - search_w / 2.0 - ui.cursor().min.x;
            ui.add_space(centred.clamp(0.0, ui.available_width() - search_w - 44.0));
            let (rect, resp) = ui.allocate_exact_size(vec2(search_w, 32.0), egui::Sense::click());
            let p = ui.painter();
            p.rect(rect, CornerRadius::same(8), PANEL2, Stroke::new(1.0, BORDER), egui::StrokeKind::Inside);
            p.text(rect.left_center() + vec2(12.0, 0.0), egui::Align2::LEFT_CENTER,
                crate::nav_icons::glyph("search_outlined"), crate::nav_icons::font(15.0), MUTED);
            p.text(rect.left_center() + vec2(33.0, 0.0), egui::Align2::LEFT_CENTER,
                "Search or run a command…", FontId::proportional(TITLE_TEXT_SIZE), MUTED);
            p.text(rect.right_center() - vec2(12.0, 0.0), egui::Align2::RIGHT_CENTER, "⌘K", FontId::proportional(TITLE_TEXT_SIZE), MUTED);
            resp.clicked()
        } else {
            ui.add(egui::Button::new(chrome_icon("search_outlined", 17.0)).frame(false))
                .on_hover_text("Search or run a command (⌘K)").clicked()
        };
        if search_clicked {
            self.command_open = true;
            self.command_query.clear();
        }
        // "Open it from the brain button beside the command palette"
        // (changelog.d/20260711-061410-ai-agent-panel.md; tooltips 0x4183890 / 0x3e6a240).
        ui.add_space(8.0);
        let on = self.ai.open;
        let brain = egui::Button::new(lucide(LUCIDE_BRAIN, 19.0).color(if on { Color32::WHITE } else { TEXT }))
            .fill(if on { ACCENT } else { Color32::TRANSPARENT }).frame(on).corner_radius(8.0).min_size(vec2(30.0, 30.0));
        if ui.add(brain).on_hover_text(if on { "Close AI Agent Panel" } else { "Open AI Agent Panel" }).clicked() {
            self.ai.open = !on;
        }
    }

    fn build_toolbar_right(&mut self, ui: &mut Ui) {
        ui.add_space(10.0);
        // Purple split button: the bolt starts Test Mode; the chevron opens the Test, Run & Publish menu.
        ui.spacing_mut().item_spacing.x = 0.0;
        let running = self.local.running_count();
        let test_active = self.preview.is_some() && self.preview_kind == PreviewKind::Test;
        let chevron = egui::Button::new(lucide(LUCIDE_CHEVRON_DOWN, 16.0).color(Color32::WHITE)).fill(ACCENT)
            .corner_radius(CornerRadius { nw: 0, sw: 0, ne: 8, se: 8 }).min_size(vec2(30.0, 30.0));
        let chevron = ui.add(chevron).on_hover_text("Test, Run & Publish");
        if chevron.clicked() { self.run_more_open = false; }
        let (sep, _) = ui.allocate_exact_size(vec2(1.0, 30.0), egui::Sense::hover());
        ui.painter().rect_filled(sep, 0.0, ACCENT);
        ui.painter().rect_filled(sep.shrink2(vec2(0.0, 7.0)), 0.0, Color32::from_white_alpha(70));
        let zap = egui::Button::new(chrome_icon("bolt", 19.0).color(Color32::WHITE)).fill(ACCENT)
            .corner_radius(CornerRadius { nw: 8, sw: 8, ne: 0, se: 0 }).min_size(vec2(36.0, 30.0));
        let zap = ui.add(zap).on_hover_text(if test_active { "Test Mode running" } else { "Test Mode" });
        // The bolt starts Test Mode; only the chevron opens the menu (the original's split button).
        if zap.clicked() {
            self.open_test_mode();
        }
        ui.spacing_mut().item_spacing.x = 8.0;
        let versions = self.dart_preview.versions().to_vec();
        let web = self.project.settings.get("platform.web").map(String::as_str).unwrap_or("true") == "true";
        if !self.local.detected {
            self.local.refresh_detection();
        }
        let devices = self.local.devices.clone();
        let (local_status, local_color) = crate::localrun::status_line(&self.local);
        let sim_sdk = self.local.xcode.lock().unwrap().sim_sdk.clone();
        let emulator_lines = self.local.emulators_task.lock().unwrap().lines.clone();
        let emulator_busy = self.local.emulators_task.lock().unwrap().running;
        // The original's run panel: a 430-wide menu whose right edge sits under the split button's
        // chevron, square corners and a 1 px #23262c edge (capture 03-menu-run).
        let menu_fill = Color32::from_rgb(0x15, 0x18, 0x1b);
        let menu_edge = Color32::from_rgb(0x23, 0x26, 0x2c);
        let menu_width = 430.0;
        let menu_left = chevron.rect.right() - menu_width;
        let menu_right = chevron.rect.right();
        let rule = |ui: &mut Ui| {
            let y = ui.cursor().top();
            ui.painter().hline(menu_left..=menu_right, y, Stroke::new(1.0, menu_edge));
            ui.add_space(1.0);
        };
        let (menu_status, menu_color) = if !devices.is_empty() && matches!(local_status.as_str(), "Not running on devices" | "Set up local run") {
            ("Ready".to_string(), GREEN)
        } else { (local_status.clone(), local_color) };
        let menu_subtitle = if self.test_new_mode { "Faster sandbox-based test runs." } else { "Currently using the legacy test mode." };
        let row_w = menu_width - 24.0;
        egui::Popup::menu(&chevron)
            .at_position(egui::pos2(chevron.rect.right() - 1.0, chevron.rect.bottom() + 5.0))
            .align(egui::RectAlign { parent: egui::Align2::RIGHT_TOP, child: egui::Align2::RIGHT_TOP })
            .align_alternatives(&[])
            .gap(0.0)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .width(menu_width)
            .frame(egui::Frame::new().fill(menu_fill).stroke(Stroke::new(1.0, menu_edge)).corner_radius(0)
                .inner_margin(egui::Margin { left: 11, right: 11, top: 10, bottom: 1 })
                .shadow(egui::epaint::Shadow { offset: [0, 6], blur: 18, spread: 0, color: Color32::from_black_alpha(90) }))
            .show(|ui| {
                // RunModeMenuState.build (0x1d0d3a8) as FlutterFlow 7.2.44 draws it: Test/Run, the new-test-mode
                // switch, Local run with its devices and simulators, web publishing, and the run versions.
                crate::localrun::auto_probe_devices(self, ui.ctx());
                ui.set_min_width(row_w);
                ui.set_max_width(row_w);
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Test, Run & Publish").font(fullapp_kit::ui::product_sans(15.4)).color(TEXT));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::new(RichText::new("Test").color(Color32::WHITE).size(13.0)).fill(ACCENT)
                            .corner_radius(6).min_size(vec2(58.0, 29.0))).clicked() {
                            if self.test_new_mode { self.open_test_mode(); } else { self.start_preview(); }
                            ui.close();
                        }
                        ui.add_space(2.0);
                        if ui.add(egui::Button::new(chrome_icon("play_arrow", 17.0).color(TEXT)).frame(true)
                            .stroke(Stroke::new(1.0, menu_edge)).corner_radius(6)
                            .min_size(vec2(32.0, 29.0))).on_hover_text("Run Mode").clicked() {
                            self.start_run_mode(ui.ctx());
                            ui.close();
                        }
                    });
                });
                shifted_up(ui, 4.0, |ui| {
                    ui.label(RichText::new("Use test mode for faster iteration.").size(12.0).color(MUTED));
                });
                ui.add_space(9.0);
                rule(ui);
                ui.add_space(8.0);
                // Use new test mode: the original's 30 × 17 pill at the right, its label at the left.
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        if ui.add(egui::Label::new(RichText::new("Use new test mode").size(13.0).strong().color(TEXT)).sense(egui::Sense::click())).clicked() {
                            self.test_new_mode = !self.test_new_mode;
                        }
                        ui.add_space(6.0);
                        shifted_up(ui, 2.5, |ui| {
                            if ui.add(egui::Label::new(RichText::new(menu_subtitle).size(12.0).color(MUTED)).sense(egui::Sense::click())).clicked() {
                                self.test_new_mode = !self.test_new_mode;
                            }
                        });
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_space(4.0);
                        crate::settings_ui::switch(ui, &mut self.test_new_mode, "Use new test mode");
                    });
                });
                ui.add_space(9.0);
                rule(ui);
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Local run").size(13.0).strong().color(TEXT));
                    ui.label(RichText::new("●").size(8.0).color(menu_color));
                    ui.label(RichText::new(&menu_status).size(12.0).color(menu_color));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let icon = |ui: &mut Ui, glyph: &str, tip: &str| -> bool {
                            ui.add(egui::Button::new(chrome_icon(glyph, 16.0).color(MUTED)).frame(false))
                                .on_hover_text(tip).clicked()
                        };
                        let more = ui.add(egui::Button::new(chrome_icon("more_vert", 16.0).color(MUTED)).frame(false));
                        if more.clicked() { self.run_more_open = !self.run_more_open; }
                        if self.run_more_open {
                            let at = egui::pos2(more.rect.right() - 8.0, more.rect.bottom() + 1.0);
                            let area = egui::Area::new(egui::Id::new("run-more-menu"))
                                .order(egui::Order::Tooltip)
                                .fixed_pos(at)
                                .pivot(egui::Align2::RIGHT_TOP)
                                .show(ui.ctx(), |ui| {
                                    egui::Frame::new().fill(menu_fill).stroke(Stroke::new(1.0, menu_edge)).corner_radius(8)
                                        .inner_margin(egui::Margin { left: 12, right: 12, top: 10, bottom: 18 })
                                        .show(ui, |ui| {
                                            ui.set_width(193.0);
                                            ui.spacing_mut().item_spacing.y = 0.0;
                                            let header = |ui: &mut Ui, text: &str| {
                                                ui.add_space(5.0);
                                                ui.label(RichText::new(text).size(11.0).color(MUTED));
                                                ui.add_space(5.0);
                                            };
                                            let item = |ui: &mut Ui, glyph: &str, text: &str| -> bool {
                                                ui.add_sized([193.0, 33.0], egui::Button::new((
                                                    chrome_icon(glyph, 16.0).color(TEXT),
                                                    RichText::new(text).size(13.0).color(TEXT),
                                                )).frame(false)).clicked()
                                            };
                                            header(ui, "Project");
                                            if item(ui, "folder_open", "Open project folder") {
                                                if let Err(e) = crate::open_with::open_folder(&self.local.project_dir()) { self.toast(e); }
                                                self.run_more_open = false;
                                                ui.close();
                                            }
                                            if item(ui, "code", "Open in VS Code") {
                                                if let Err(e) = crate::open_with::open_in_ide("Visual Studio Code", &self.local.project_dir()) { self.toast(e); }
                                                self.run_more_open = false;
                                                ui.close();
                                            }
                                            if item(ui, "build", "Open in Xcode") {
                                                crate::localrun::open_in_xcode(&self.local.project_dir(), false);
                                                self.run_more_open = false;
                                                ui.close();
                                            }
                                            ui.add_space(5.0);
                                            rule(ui);
                                            ui.add_space(5.0);
                                            header(ui, "Devices");
                                            if ui.add_sized([193.0, 33.0], egui::Button::new(RichText::new("Start iOS Simulator").size(13.0).color(TEXT)).frame(false)).clicked() {
                                                if sim_sdk.is_empty() { self.toast(crate::localrun::NO_SIMULATOR); }
                                                else { crate::localrun::start_ios_simulator(&self.local.sim_task, ui.ctx(), sim_sdk.clone()); }
                                                self.run_more_open = false;
                                                ui.close();
                                            }
                                            if ui.add_sized([193.0, 33.0], egui::Button::new(RichText::new("Start Android Emulator").size(13.0).color(TEXT)).frame(false)).clicked() {
                                                crate::localrun::list_android_emulators(&self.local.emulators_task, ui.ctx());
                                                self.toast("Listing Android emulators…");
                                                self.run_more_open = false;
                                                ui.close();
                                            }
                                            ui.add_space(5.0);
                                            rule(ui);
                                            ui.add_space(5.0);
                                            header(ui, "Setup");
                                            if ui.add_sized([193.0, 33.0], egui::Button::new(RichText::new("Local run settings").size(13.0).color(TEXT)).frame(false)).clicked() {
                                                self.local.panel = true;
                                                self.local.tab = 1;
                                                self.local.step = 0;
                                                self.run_more_open = false;
                                                ui.close();
                                            }
                                        });
                                });
                            let pointer = ui.ctx().pointer_interact_pos();
                            let inside = pointer.is_some_and(|p| area.response.rect.contains(p));
                            if (ui.ctx().input(|i| i.pointer.any_click()) && !inside && !more.contains_pointer())
                                || ui.ctx().input(|i| i.key_pressed(egui::Key::Escape)) {
                                self.run_more_open = false;
                            }
                        }
                        let (sepline, _) = ui.allocate_exact_size(vec2(9.0, 18.0), egui::Sense::hover());
                        ui.painter().vline(sepline.center().x, (sepline.top() + 2.0)..=(sepline.bottom() - 2.0), Stroke::new(1.0, menu_edge));
                        if icon(ui, "description", "Open the run logs") {
                            self.local.panel = true;
                            self.local.tab = 0;
                            self.local.show_logs = true;
                            ui.close();
                        }
                        if icon(ui, "stop", "Stop all runs") {
                            self.local.stop_all();
                        }
                        if icon(ui, "refresh", "Hot restart") {
                            crate::localrun::restart_all(self, ui.ctx());
                        }
                        if icon(ui, "bolt", "Hot reload") {
                            crate::localrun::hot_reload_all(self, ui.ctx());
                        }
                        if icon(ui, "play_arrow", "Run the selected devices") {
                            crate::localrun::run_selected(self, ui.ctx());
                            ui.close();
                        }
                    });
                });
                ui.add_space(13.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Devices").size(12.0).color(MUTED));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::new(chrome_icon("refresh", 15.0).color(MUTED)).frame(false)).on_hover_text("Refresh devices").clicked() {
                            crate::localrun::refresh_devices(self, ui.ctx());
                        }
                        if ui.add(egui::Button::new(chrome_icon("list", 15.0).color(MUTED)).frame(false)).on_hover_text("Show unavailable devices").clicked() {
                            self.local.show_unavailable = !self.local.show_unavailable;
                        }
                    });
                });
                ui.add_space(2.5);
                if devices.is_empty() {
                    ui.label(RichText::new("No devices found. Connect a device or start a simulator, then refresh.").size(11.5).color(MUTED));
                }
                for d in devices.iter() {
                    let mut on = self.local.selected.contains(&d.id);
                    let (rect, response) = ui.allocate_exact_size(vec2(row_w, 34.0), if d.supported { egui::Sense::click() } else { egui::Sense::hover() });
                    if d.supported && response.clicked() {
                        on = !on;
                        if on { self.local.selected.insert(d.id.clone()); } else { self.local.selected.remove(&d.id); }
                    }
                    if d.supported && on { ui.painter().rect_filled(rect, 4, Color32::from_rgb(0x24, 0x21, 0x4a)); }
                    else if response.hovered() { ui.painter().rect_filled(rect, 4, PANEL2); }
                    let warn = !d.supported;
                    let check_x = rect.left() + if warn { 27.5 } else { 1.5 };
                    let icon_x = rect.left() + if warn { 47.0 } else { 31.0 };
                    let name_x = rect.left() + 51.0;
                    let cy = rect.center().y;
                    let color = if d.supported { TEXT } else { MUTED };
                    if warn {
                        ui.painter().text(egui::pos2(rect.left() + 4.0, cy), egui::Align2::LEFT_CENTER,
                            crate::nav_icons::glyph("warning").to_string(), crate::nav_icons::font(14.0), YELLOW);
                    }
                    let check = egui::Rect::from_center_size(egui::pos2(check_x + 8.0, cy), vec2(16.0, 16.0));
                    ui.painter().rect(check, 3,
                        if on { ACCENT } else { Color32::TRANSPARENT },
                        Stroke::new(1.0, if on { ACCENT } else { Color32::from_rgb(0x4a, 0x4f, 0x57) }), egui::StrokeKind::Inside);
                    if on {
                        ui.painter().text(check.center(), egui::Align2::CENTER_CENTER,
                            crate::nav_icons::glyph("check").to_string(), crate::nav_icons::font(11.0), Color32::WHITE);
                    }
                    let (glyph, font) = match d.platform.split('-').next().unwrap_or("") {
                        "darwin" | "macos" => (Some(crate::nav_icons::glyph("laptop_mac").to_string()), crate::nav_icons::font(15.0)),
                        "web" | "chrome" => (Some(crate::nav_icons::glyph("public").to_string()), crate::nav_icons::font(15.0)),
                        "android" => (Some('\u{f17b}'.to_string()), FontId::new(15.0, egui::FontFamily::Name("font-awesome-brands".into()))),
                        // The original's unavailable iPhone has no device icon, only its warning and checkbox.
                        "ios" => (None, crate::nav_icons::font(15.0)),
                        _ => (Some(crate::nav_icons::glyph("devices").to_string()), crate::nav_icons::font(15.0)),
                    };
                    if let Some(glyph) = glyph {
                        ui.painter().text(egui::pos2(icon_x, cy), egui::Align2::LEFT_CENTER, glyph, font, color);
                    }
                    ui.painter().text(egui::pos2(name_x, cy), egui::Align2::LEFT_CENTER,
                        &d.name, FontId::proportional(13.0), color);
                    ui.painter().text(egui::pos2(rect.right() - 1.0, cy), egui::Align2::RIGHT_CENTER,
                        &d.detail, FontId::proportional(12.0), MUTED);
                }
                let ios = ui.allocate_exact_size(vec2(row_w, 34.0), egui::Sense::click());
                if ios.1.hovered() { ui.painter().rect_filled(ios.0, 4, PANEL2); }
                ui.painter().text(egui::pos2(ios.0.left() + 3.0, ios.0.center().y), egui::Align2::LEFT_CENTER,
                    crate::nav_icons::glyph("play_arrow").to_string(), crate::nav_icons::font(15.0), MUTED);
                ui.painter().text(egui::pos2(ios.0.left() + 30.0, ios.0.center().y), egui::Align2::LEFT_CENTER,
                    "\u{f179}".to_string(), FontId::new(15.0, egui::FontFamily::Name("font-awesome-brands".into())), TEXT);
                ui.painter().text(egui::pos2(ios.0.left() + 53.0, ios.0.center().y), egui::Align2::LEFT_CENTER,
                    "Start iOS Simulator", FontId::proportional(13.0), TEXT);
                if ios.1.clicked() {
                    if sim_sdk.is_empty() { self.toast(crate::localrun::NO_SIMULATOR); }
                    else { crate::localrun::start_ios_simulator(&self.local.sim_task, ui.ctx(), sim_sdk.clone()); }
                }
                let android = ui.allocate_exact_size(vec2(row_w, 35.0), egui::Sense::click());
                if android.1.hovered() { ui.painter().rect_filled(android.0, 4, PANEL2); }
                ui.painter().text(egui::pos2(android.0.left() + 3.0, android.0.center().y), egui::Align2::LEFT_CENTER,
                    crate::nav_icons::glyph("play_arrow").to_string(), crate::nav_icons::font(15.0), MUTED);
                ui.painter().text(egui::pos2(android.0.left() + 30.0, android.0.center().y), egui::Align2::LEFT_CENTER,
                    "\u{f17b}".to_string(), FontId::new(15.0, egui::FontFamily::Name("font-awesome-brands".into())), TEXT);
                ui.painter().text(egui::pos2(android.0.left() + 53.0, android.0.center().y), egui::Align2::LEFT_CENTER,
                    "Start Android Emulator", FontId::proportional(13.0), TEXT);
                ui.painter().text(egui::pos2(android.0.right() - 4.0, android.0.center().y), egui::Align2::RIGHT_CENTER,
                    crate::nav_icons::glyph("expand_more").to_string(), crate::nav_icons::font(14.0), MUTED);
                egui::Popup::menu(&android.1).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
                    ui.set_min_width(250.0);
                    let avds = crate::localrun::parse_emulators(&emulator_lines);
                    if avds.is_empty() {
                        ui.label(RichText::new(if emulator_busy { "Listing emulators…" } else { "No Android emulators found. Create one in Android Studio." }).size(11.5).color(MUTED));
                        if ui.button("Refresh emulators").clicked() {
                            crate::localrun::list_android_emulators(&self.local.emulators_task, ui.ctx());
                        }
                    } else {
                        for (id, name) in avds {
                            if ui.button(name).clicked() {
                                crate::localrun::start_android_emulator(&self.local.sim_task, ui.ctx(), id);
                                ui.close();
                            }
                        }
                    }
                });
                if emulator_lines.is_empty() && !emulator_busy {
                    // First open: ask the Android SDK for its AVDs; the next frame fills the submenu.
                    crate::localrun::list_android_emulators(&self.local.emulators_task, ui.ctx());
                }
                ui.add_space(6.0);
                rule(ui);
                ui.add_space(7.0);
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        if web {
                            ui.label(RichText::new("Your app is ready to publish to the web.").size(11.5).color(MUTED));
                        } else {
                            ui.label(RichText::new("Turn on the web platform in settings to publish").size(12.0).color(MUTED));
                            ui.add_space(4.0);
                            ui.label(RichText::new("to the web.").size(12.0).color(MUTED));
                        }
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::new(RichText::new(if web { "Publish" } else { "Open settings" }).color(Color32::WHITE).size(12.0))
                            .fill(ACCENT).corner_radius(6).min_size(vec2(104.0, 30.0))).clicked() {
                            self.left = LeftTab::Settings;
                            self.schema.settings_sel = crate::settings::SECTIONS.iter().position(|s| s.name == if web { "Web Deployment" } else { "Platforms" }).unwrap_or(0);
                            ui.close();
                        }
                    });
                });
                ui.add_space(9.0);
                rule(ui);
                ui.add_space(6.5);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Project Run Versions").size(13.0).strong().color(TEXT));
                    ui.add_space(2.0);
                    let info = ui.add(egui::Button::new(chrome_icon("info_outline", 15.0).color(MUTED)).frame(false));
                    crate::setup_kit::hover_tip_at(ui, &info,
                        egui::pos2(menu_left + 9.0, info.rect.bottom() + 6.0), egui::Align2::LEFT_TOP,
                        &[("Note: Due to security concerns, run mode links can only be viewed by users with access to the project (for now). In order to share publicly, please use web publishing instead.", TEXT)], 280.0);
                });
                ui.add_space(3.0);
                ui.label(RichText::new("Below are the versions of your past builds or “run modes”.").size(12.0).color(MUTED));
                ui.label(RichText::new("You can copy and share links.").size(12.0).color(MUTED));
                ui.add_space(13.0);
                if versions.is_empty() {
                    ui.label(RichText::new("No builds yet. Use Run to create one.").size(12.0).color(MUTED));
                } else {
                    for v in versions.iter().take(4) {
                        egui::Frame::new().fill(PANEL).stroke(Stroke::new(1.0, BORDER)).corner_radius(8)
                            .inner_margin(egui::Margin::symmetric(10, 7)).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.label(RichText::new(&v.at).size(12.0).strong().color(TEXT));
                                        let link = v.share_url.as_deref().unwrap_or(&v.url);
                                        ui.label(RichText::new(link).size(11.0).color(ACCENT_HI));
                                    });
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if ui.add(egui::Button::new(chrome_icon("content_copy", 15.0).color(MUTED)).frame(false))
                                            .on_hover_text("Copy link").clicked() {
                                            ui.ctx().copy_text(v.share_url.clone().unwrap_or_else(|| v.url.clone()));
                                        }
                                    });
                                });
                            });
                    }
                }
            });
        ui.add_space(8.0);
        // Local Run's top bar controls (_localRunTopBarControls 0x414e490) only
        // while it is open or running; the tour videos show none otherwise.
        let local_controls = self.local.panel || running > 0;
        let compact = ui.max_rect().width() < 940.0;
        if local_controls && !compact {
            crate::localrun::top_bar_controls(self, ui);
            ui.add_space(4.0);
        }
        // _PreviewProjectButtonState::build 0x14a0784: Lucide eye at size 19;
        // without a valid project (blocking errors, 0x18e4808) it is disabled.
        let blocking = self.issues().iter().any(|issue| issue.0 == 2);
        let preview = ui.add_enabled(!blocking, egui::Button::new(lucide(LUCIDE_EYE, 19.0).color(TEXT)).frame(false));
        let preview = if blocking { preview.on_disabled_hover_text("Make sure your project is valid before previewing.") } else { preview.on_hover_text("Preview App") };
        if preview.clicked() {
            self.start_preview();
        }
        ui.add_space(4.0);
        // Share Project (closure 0x1cb964c, NewFFIcons 0xe999) opens the sharing dialog
        // (ShareProjectDialogState._buildV2 0x1d5362c).
        let share = ui.add(egui::Button::new(RichText::new("\u{e999}").font(FontId::new(18.0, egui::FontFamily::Name("flutterflow-icons".into()))).color(TEXT)).frame(false)).on_hover_text("Share Project");
        egui::Popup::menu(&share).show(|ui| {
            ui.set_min_width(280.0);
            ui.label(RichText::new("Share Project").strong().color(TEXT));
            ui.label(RichText::new("Let others view and clone this project.").size(12.5).color(MUTED));
            ui.add_space(6.0);
            // Public projects and their share URL live on FlutterFlow's servers.
            ui.add_enabled(false, egui::Button::new("Make public"));
        });
        ui.add_space(4.0);
        // DeveloperMenuButton (0x2702f84) opens _buildDeveloperOptionsMenu
        // (0x22f4208): "Developer Menu". Refactor Project commits, then opens the
        // refactor view (crate::refactor).
        let dev = ui.add(egui::Button::new(lucide(LUCIDE_CODE, 18.0).color(TEXT)).frame(false)).on_hover_text("Developer Menu");
        // round14/developer-menu.png: View Code, Connect GitHub Repo, Download Code, Open in
        // VS Code, Refactor Project (BETA), Download Project YAMLs, Download APK, then the
        // FlutterFlow CLI command (account-bound items are shown disabled here).
        egui::Popup::menu(&dev).show(|ui| {
            ui.set_min_width(240.0);
            if ui.button("View Code").clicked() {
                self.show_code = true;
                self.code_file = 0;
                ui.close();
            }
            if ui.button("Connect GitHub Repo").clicked() {
                self.left = LeftTab::Settings;
                self.schema.settings_sel = crate::settings::SECTIONS.iter().position(|s| s.name == "GitHub").unwrap_or(0);
                ui.close();
            }
            if ui.button("Download Code").clicked() {
                self.download_code();
                ui.close();
            }
            if ui.button("Open in VS Code").clicked() {
                self.open_in_vscode();
                ui.close();
            }
            if ui.button(RichText::new("Refactor Project  BETA")).clicked() {
                ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("create-commit"), String::new()));
                ui.close();
            }
            // "Project YAMLs": view, validate and edit the YAML files (yaml_edit.rs).
            if ui.button("Project YAMLs").clicked() {
                crate::yaml_edit::open(ui.ctx());
                ui.close();
            }
            if ui.button("Download Project YAMLs").clicked() {
                self.download_yamls();
                ui.close();
            }
            ui.add_enabled(false, egui::Button::new("Download APK"));
        });
        if local_controls && compact && ui.button("Local Run").clicked() {
            self.local.panel = true;
        }
        // The coloured mark beside the developer menu (the original's FlutterFlow logo button): the Designer
        // menu, drawn with FullApp's own mark in the original's colours.
        let (mark_rect, mark) = ui.allocate_exact_size(vec2(30.0, 30.0), egui::Sense::click());
        if mark.hovered() { ui.painter().rect_filled(mark_rect, 6, PANEL2); }
        crate::brand::paint_mark(ui.painter(), egui::Rect::from_center_size(mark_rect.center(), vec2(18.0, 18.0)),
            Color32::from_rgb(0xF2, 0x9B, 0x4B), Color32::from_rgb(0xF3, 0xF5, 0xF7));
        let wand = mark.on_hover_text("FlutterFlow Designer");
        egui::Popup::menu(&wand).show(|ui| {
            ui.set_min_width(230.0);
            if ui.button("Export to Designer").clicked() {
                self.toast("Export to Designer requires the FlutterFlow Designer app.");
                ui.close();
            }
            if ui.button("Paste from Designer").clicked() {
                self.toast("Paste from Designer requires the FlutterFlow Designer app.");
                ui.close();
            }
        });
        self.create_commit_dialog(ui.ctx());
        crate::yaml_edit::window(self, ui.ctx());
        crate::refactor::window(self, ui.ctx());
    }

    /// Download Project YAMLs:  in Downloads (project_yaml.rs).
    pub fn download_yamls(&mut self) {
        let dir = std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join("Downloads")).unwrap_or_else(std::env::temp_dir);
        let path = dir.join(crate::project_yaml::archive_name(&self.project));
        match std::fs::write(&path, crate::project_yaml::zip(&crate::project_yaml::files(&self.project))) {
            Ok(()) => self.toast("YAMLs downloaded!"),
            Err(e) => self.toast(format!("Couldn't save the YAMLs: {e}")),
        }
    }

    /// Open in VS Code: the project's code, exported next to the saved project (or in a temporary
    /// folder), opened in Visual Studio Code.
    pub fn open_in_vscode(&mut self) {
        let dir = self.path.as_ref().and_then(|p| p.parent().map(|d| d.join(format!("{}-code", self.project.package_name))))
            .unwrap_or_else(|| std::env::temp_dir().join(format!("{}-code", self.project.package_name)));
        match crate::codegen::export_report(&self.project, &dir) {
            Ok((_, kept)) => {
                // `open -a` on macOS, the `code` command elsewhere (crate::open_with).
                let opened = crate::open_with::open_in_ide("Visual Studio Code", &dir);
                // Generated files edited in VS Code are kept, and reported (crate::codegen::hand_edit_errors).
                if let Some(error) = crate::codegen::hand_edit_errors(&kept).first() { self.toast(error.clone()); }
                else { match opened { Ok(()) => self.toast(format!("Opened {} in VS Code", dir.display())), Err(e) => self.toast(e) } }
            }
            Err(e) => self.toast(format!("Couldn't export the code: {e}")),
        }
    }

    /// Refactor Project starts with "Create Commit" on the branch (round14/refactor.png): a commit
    /// message and Commit, which keeps a version of the project with that message; then the refactor
    /// session starts ("Starting refactor session...", crate::refactor).
    fn create_commit_dialog(&mut self, ctx: &egui::Context) {
        let id = egui::Id::new("create-commit");
        let Some(mut message) = ctx.data(|d| d.get_temp::<String>(id)) else { return };
        let mut close = false;
        let mut commit = false;
        egui::Modal::new(egui::Id::new("create-commit-modal")).frame(egui::Frame::new().fill(PANEL).stroke(Stroke::new(1.0, BORDER)).corner_radius(12).inner_margin(egui::Margin::same(20))).show(ctx, |ui| {
            ui.set_width(420.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Create Commit").strong().size(16.0).color(TEXT));
                ui.label(RichText::new(" main ").size(11.5).color(MUTED).background_color(PANEL2));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { if ui.add(egui::Button::new("×").frame(false)).clicked() { close = true; } });
            });
            ui.add_space(10.0);
            ui.add_sized([ui.available_width(), 32.0], egui::TextEdit::singleline(&mut message).hint_text("Commit message here...").vertical_align(egui::Align::Center));
            ui.add_space(10.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                commit = ui.add_enabled(!message.trim().is_empty(), egui::Button::new(RichText::new("Commit").color(Color32::WHITE)).fill(ACCENT)).clicked();
            });
        });
        if commit {
            if self.path.is_none() { self.save(); }
            let result = self.path.clone().map(|path| crate::versions::capture(&path, &self.project, message.trim(), false));
            match result {
                Some(Ok(())) => {
                    self.toast(format!("Committed: {}", message.trim()));
                    crate::refactor::open(ctx);
                }
                Some(Err(e)) => self.toast(format!("Couldn't commit: {e}")),
                None => self.toast("Save the project first"),
            }
            close = true;
        }
        if close { ctx.data_mut(|d| d.remove::<String>(id)); } else { ctx.data_mut(|d| d.insert_temp(id, message)); }
    }

    pub fn download_code(&mut self) {
        // With project errors the original asks first ("Download code?", "Download anyway").
        let errors = self.issues().iter().filter(|i| i.0 == 2).count();
        if errors > 0 {
            self.download_warning = Some(errors);
            return;
        }
        self.download_code_now();
    }

    pub fn download_code_now(&mut self) {
        if let Some(dir) = crate::file_dialog::FileDialog::new().set_title("Choose where to save the Flutter project").pick_folder() {
            let dir = dir.join(&self.project.package_name);
            match crate::codegen::export(&self.project, &dir) {
                // App Details › Run "dart fix": the downloaded code gets `dart fix --apply` (Flutter's SDK found).
                Ok(n) if crate::settings::get(&self.project, "download.dart_fix", "false") == "true" => {
                    let sdk = crate::code_check::sdk(self.local.chosen_sdk().as_ref().map(|s| s.path.as_path()));
                    match crate::app_details::dart_fix(sdk.as_deref(), &dir) {
                        Ok(()) => self.toast(format!("Saved {n} files to {} (dart fix applied)", dir.display())),
                        Err(e) => self.toast(format!("Saved {n} files to {}; dart fix didn't run: {e}", dir.display())),
                    }
                }
                Ok(n) => self.toast(format!("Saved {n} files to {}", dir.display())),
                Err(e) => self.toast(format!("Couldn't save the code: {e}")),
            }
        }
    }

    fn status_bar(&mut self, ui: &mut Ui) {
        // `issues` and the file and line of an error of Dart's analyzer in the custom code (`code_check`).
        let diagnostics = crate::diagnostics::of_project(&self.project);
        // Items, icons and zero-count states follow the original's status bar in
        // builder_v2_tour_status_bar_dark.mp4 / ff_studio_showcase_agent_dark.mp4
        // (evidence/original-capture20261112). Tooltips are App strings.
        ui.horizontal_centered(|ui| {
            ui.add_space(8.0);
            ui.spacing_mut().item_spacing.x = 4.0;
            let small = |t: &str| RichText::new(t).size(12.5).color(MUTED);
            let item = |ui: &mut Ui, glyph: char, text: &str, color: Color32| {
                let icon = if glyph == LUCIDE_CIRCLE_CHECK { GREEN } else { color };
                ui.add(egui::Button::new((lucide(glyph, 14.0).color(icon), RichText::new(text).size(12.5).color(color))).frame(false))
            };
            if item(ui, LUCIDE_GIT_BRANCH, "main", MUTED).on_hover_text("Version control").clicked() {
                if self.path.is_none() { self.save(); }
                self.versions.open = true;
            }
            ui.add_space(6.0);
            // The environments of Settings › Dev Environments, the active one checked (crate::bottom_bar).
            crate::bottom_bar::environment(self, ui);
            ui.add_space(6.0);
            if item(ui, LUCIDE_TERMINAL, "Logs", MUTED).clicked() {
                self.show_logs = !self.show_logs;
            }
            ui.add_space(6.0);
            // SyncIndicator::build 0x272e6c4: label, tooltip and icon by SyncStatus.
            use crate::status_rules::{AnalysisIcon, AnalysisStatus, SyncStatus};
            let sync = if self.dirty_at.is_some() { SyncStatus::Pending } else { self.sync_status };
            let color = if sync == SyncStatus::TimedOut { YELLOW } else { MUTED };
            let response = match sync.icon() {
                Some(glyph) => item(ui, glyph, sync.label(), color),
                None => ui.horizontal(|ui| { ui.add(egui::Spinner::new().size(12.0).color(MUTED)); ui.label(RichText::new(sync.label()).size(12.5).color(MUTED)) }).inner,
            };
            response.on_hover_text(sync.tooltip());
            ui.add_space(6.0);
            // _analyzerLabel 0x270b320 / toStatusWidget 0x1cd3d20: the state of the custom code's check by Dart's
            // analyzer (crate::code_check), or the code export running.
            let check = self.code_check.state();
            let analysis = match &check {
                _ if self.local.export_task.lock().unwrap().running => AnalysisStatus::ProjectGenerating,
                crate::code_check::State::Running => AnalysisStatus::ProjectGenerating,
                crate::code_check::State::NoSdk => AnalysisStatus::NotSupported,
                crate::code_check::State::Failed(e) if e.starts_with("flutter pub get") => AnalysisStatus::PubGetFailed,
                crate::code_check::State::Failed(_) => AnalysisStatus::AnalyzerInitializationFailed,
                _ => AnalysisStatus::Ready,
            };
            let analysis_tip = match &check {
                crate::code_check::State::NoSdk => crate::code_check::NO_SDK_NOTE.to_string(),
                crate::code_check::State::Failed(e) => e.clone(),
                crate::code_check::State::Done { errors, seconds, skipped } => format!("Custom code checked{}: {errors} error{}{}",
                    if *skipped { " (unchanged since the last check)" } else { "" }, if *errors == 1 { "" } else { "s" }, if *skipped { String::new() } else { format!(", in {seconds:.1} s") }),
                _ => "Dart's analyzer checks the custom code when it is saved".to_string(),
            };
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(16.0, 16.0), egui::Sense::hover());
                match analysis.icon() {
                    AnalysisIcon::Ready => {
                        ui.painter().circle_stroke(r.center(), 6.5, Stroke::new(1.6, GREEN));
                        ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, '\u{e06c}'.to_string(), FontId::new(9.0, egui::FontFamily::Name("lucide-light".into())), GREEN);
                    }
                    AnalysisIcon::Progress => { ui.put(r, egui::Spinner::new().size(12.0).color(MUTED)); }
                    AnalysisIcon::Failed => { ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, LUCIDE_CIRCLE_ALERT.to_string(), FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), RED); }
                    AnalysisIcon::Unsupported => {
                        let [r8, g, b] = crate::status_rules::WARNING_COLOR;
                        ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, LUCIDE_CIRCLE_ALERT.to_string(), FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), Color32::from_rgb(r8, g, b));
                    }
                }
                ui.label(RichText::new(analysis.label()).size(12.5).color(MUTED)).on_hover_text(&analysis_tip);
            });
            if ui.add(egui::Label::new(lucide(LUCIDE_ROTATE_CW, 14.0).color(MUTED)).sense(egui::Sense::click())).on_hover_text(crate::status_rules::REFRESH_ANALYZER).clicked() {
                crate::code_check::request_for_app(self, true, Some(ui.ctx().clone()));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(8.0);
                item(ui, LUCIDE_HEADPHONES, "Help", MUTED);
                ui.add_space(6.0);
                // « No issues » or the warnings and errors, the suggestions, and their panels (crate::bottom_bar).
                crate::bottom_bar::issues(self, ui, &diagnostics);
                ui.add_space(6.0);
                item(ui, LUCIDE_MESSAGE_SQUARE, "Comments", MUTED);
                let _ = small;
            });
        });
    }

    fn toasts_ui(&mut self, ctx: &egui::Context) {
        let t = self.time;
        self.toasts.retain(|x| x.1 > t);
        // FlutterFlow's toasts (widgets/flutterflow/11-verticaldivider/00, 07-listview/05): 360 wide at the window's
        // bottom right, 17 from its edge and 43 from its bottom, stacked upwards. A refusal (`toast_error`): a red ⓘ and
        // its line; « Change undone »: an orange ⚠, the title, the body and « Layout docs »; another: its lines.
        let screen = ctx.content_rect();
        let mut bottom = screen.bottom() - 43.0;
        let mut closed = None;
        for (i, (msg, _)) in self.toasts.iter().enumerate().rev() {
            let error = msg.starts_with(TOAST_ERROR);
            let text = msg.trim_start_matches(TOAST_ERROR);
            let warning = text.starts_with(UNDONE_TITLE);
            let lines: Vec<&str> = text.lines().collect();
            let body_lines = if warning { lines.len().saturating_sub(1) } else { lines.len() };
            let h = if warning { 155.0 + 19.0 * (body_lines as f32 - 4.0) } else { 43.0 + 19.0 * (body_lines.max(1) as f32 - 1.0) };
            let rect = egui::Rect::from_min_max(egui::pos2(screen.right() - 376.0, bottom - h), egui::pos2(screen.right() - 16.0, bottom));
            bottom = rect.top() - 8.0;
            egui::Area::new(egui::Id::new(("toast", i))).order(egui::Order::Tooltip).fixed_pos(rect.min).show(ctx, |ui| {
                let (r, _) = ui.allocate_exact_size(rect.size(), egui::Sense::hover());
                let edge = if warning { Color32::from_rgb(0x5D, 0x4A, 0x2D) } else if error { Color32::from_rgb(0x2D, 0x25, 0x2A) } else { BORDER };
                ui.painter().rect(r, 8, crate::app_details::PANEL, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
                let lucide = |size: f32| egui::FontId::new(size, egui::FontFamily::Name("lucide-light".into()));
                let regular = egui::FontId::proportional(13.0);
                let body = Color32::from_rgb(0xB9, 0xBE, 0xC4);
                if warning {
                    ui.painter().text(egui::pos2(r.left() + 19.0, r.top() + 23.0), egui::Align2::CENTER_CENTER, '\u{e193}'.to_string(), lucide(16.0), Color32::from_rgb(0xEB, 0x8A, 0x22));
                    ui.painter().text(egui::pos2(r.left() + 38.0, r.top() + 21.0), egui::Align2::LEFT_CENTER, lines[0], egui::FontId::new(13.0, crate::render::bold_family()), TEXT);
                    for (k, line) in lines.iter().skip(1).enumerate() {
                        ui.painter().text(egui::pos2(r.left() + 38.0, r.top() + 34.0 + 19.0 * k as f32), egui::Align2::LEFT_TOP, *line, regular.clone(), body);
                    }
                    let close = egui::Rect::from_center_size(egui::pos2(r.right() - 20.0, r.top() + 23.0), vec2(20.0, 20.0));
                    let resp = ui.interact(close, egui::Id::new(("toast-close", i)), egui::Sense::click());
                    ui.painter().text(close.center(), egui::Align2::CENTER_CENTER, '\u{e1b2}'.to_string(), lucide(14.0), if resp.hovered() { TEXT } else { MUTED });
                    if resp.clicked() { closed = Some(i); }
                    let docs = egui::Rect::from_min_size(egui::pos2(r.left() + 38.0, r.bottom() - 37.0), vec2(94.0, 27.0));
                    let resp = ui.interact(docs, egui::Id::new(("toast-docs", i)), egui::Sense::click());
                    ui.painter().rect_filled(docs, 6, if resp.hovered() { Color32::from_rgb(0x3A, 0x30, 0x1E) } else { Color32::from_rgb(0x2A, 0x24, 0x19) });
                    ui.painter().text(docs.center(), egui::Align2::CENTER_CENTER, "Layout docs", regular.clone(), Color32::from_rgb(0xEC, 0x8B, 0x22));
                    if resp.clicked() { ui.ctx().open_url(egui::OpenUrl::new_tab("https://docs.flutterflow.io/resources/ui/widgets/layout-elements/")); }
                } else {
                    let x = if error { r.left() + 38.0 } else { r.left() + 16.0 };
                    if error {
                        ui.painter().text(egui::pos2(r.left() + 19.0, r.top() + 21.5), egui::Align2::CENTER_CENTER, '\u{e077}'.to_string(), lucide(16.0), Color32::from_rgb(0xD0, 0x4B, 0x3C));
                    }
                    for (k, line) in lines.iter().enumerate() {
                        ui.painter().text(egui::pos2(x, r.top() + 21.5 + 19.0 * k as f32), egui::Align2::LEFT_CENTER, *line, regular.clone(), TEXT);
                    }
                }
            });
        }
        if let Some(i) = closed { self.toasts.remove(i); }
    }

    fn handle_screenshot(&mut self, ctx: &egui::Context) {
        let Some((path, frames)) = self.screenshot.as_mut() else { return };
        *frames += 1;
        if *frames == 118 {
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
        }
        let path = path.clone();
        let shot = ctx.input(|i| {
            i.raw.events.iter().find_map(|e| match e {
                // Not a capture of crate::backdrop (the window behind a modal).
                egui::Event::Screenshot { image, user_data, .. } if user_data.data.as_ref().is_none_or(|d| !d.is::<crate::backdrop::Tag>()) => Some(image.clone()),
                _ => None,
            })
        });
        if let Some(img) = shot {
            let [w, h] = img.size;
            let mut buf = Vec::with_capacity(w * h * 4);
            for p in &img.pixels {
                buf.extend_from_slice(&p.to_srgba_unmultiplied());
            }
            let saved = (|| -> Result<(), Box<dyn std::error::Error>> {
                if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
                    std::fs::create_dir_all(parent)?;
                }
                let im = image::RgbaImage::from_raw(w as u32, h as u32, buf)
                    .ok_or("Invalid screenshot pixel buffer")?;
                im.save(&path)?;
                Ok(())
            })();
            match saved {
                Ok(()) => println!("Screenshot saved: {} ({w}×{h})", path.display()),
                Err(error) => {
                    eprintln!("Screenshot failed for {}: {error}", path.display());
                    std::process::exit(1);
                }
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        ctx.request_repaint();
    }
}

pub fn resolve_vars(text: &str, vars: &std::collections::HashMap<String, String>) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(i) = rest.find("{{") {
        out.push_str(&rest[..i]);
        if let Some(j) = rest[i..].find("}}") {
            let key = rest[i + 2..i + j].trim();
            match crate::code_expr::of_key(key) {
                // A code expression (crate::code_expr), computed with the variables' values.
                Some(source) => out.push_str(&crate::code_expr::parse(source).ok().and_then(|e| crate::code_expr::eval(&e, vars)).unwrap_or_default()),
                None => out.push_str(vars.get(key).map(|s| s.as_str()).unwrap_or("")),
            }
            rest = &rest[i + j + 2..];
        } else {
            out.push_str(&rest[i..]);
            rest = "";
        }
    }
    out.push_str(rest);
    out
}

pub fn save_project(path: &std::path::Path, p: &Project) -> std::io::Result<()> {
    let text = crate::model::project_to_json(p);
    crate::versions::before_save(path, p)?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(tmp, path)
}

/// Borrow the existing Build state for this frame. The shell owns the other module instances.
struct Build<'a>(&'a mut FlowApp);

impl Module for Build<'_> {
    fn toolbar(&mut self, ui: &mut Ui, shell: &mut Shell) {
        self.0.build_toolbar(ui, shell);
    }

    fn ui(&mut self, ctx: &egui::Context, _shell: &mut Shell) {
        self.0.draw_build(ctx);
    }

    fn undo(&mut self) { self.0.do_undo(); }
    fn redo(&mut self) { self.0.do_redo(); }
    fn dirty(&self) -> bool { self.0.dirty_at.is_some() }
    fn save(&mut self, _dirs: &ProjectDirs) -> ModuleResult { self.0.write_project() }

    fn receive(&mut self, message: fullapp_kit::ModuleMessage, shell: &mut Shell) -> ModuleResult {
        let fullapp_kit::ModuleMessage::ImportDesign { document, frame } = message else {
            return Err("Build expects a Design frame.".into());
        };
        let design: fullapp_design::model::Design = serde_json::from_str(&document).map_err(|error| error.to_string())?;
        let (page, theme, warnings) = crate::design_import::convert(&self.0.project, &design, frame)?;
        let Some(source) = design.frames.iter().find(|source| source.id == frame) else {
            return Err("The Design frame no longer exists.".into());
        };
        let app = &mut self.0;
        if let Some(pending) = app.pending.take() { app.undo.push(pending); }
        app.undo.push(app.project.clone());
        if app.undo.len() > 200 { app.undo.drain(..app.undo.len() - 200); }
        app.redo.clear();
        app.frame_start = None;
        app.editing = Editing::Page(page.id);
        app.selected = None;
        app.project.settings.insert(format!("design.reference_size.{}", page.id), format!("{},{}", source.w, source.h));
        app.custom_device = Some([source.w, source.h]);
        app.landscape = false;
        app.zoom = None;
        app.project.pages.push(page);
        app.project.theme = theme;
        app.revision += 1;
        app.dirty_at = Some(app.time);
        app.design_import_warnings = warnings;
        app.toast("Design added as an editable Build page.");
        shell.request(Request::Activate(ModuleId::Build));
        Ok(())
    }

    fn close(&mut self) {
        self.0.preview = None;
        self.0.dart_preview.stop();
        self.0.page_capture = Default::default();
        self.0.agent_preferences = None;
        self.0.design_import_warnings.clear();
    }
}

impl FlowApp {
    fn flush_project(&mut self, force_build_save: bool) -> ModuleResult {
        if self.no_save {
            return Ok(());
        }
        let dirs = ProjectDirs::from_path(self.path.as_deref());
        let mut build = Build(self);
        if force_build_save || build.dirty() || (dirs.is_none() && build.0.modules.dirty()) {
            if let Some(dirs) = &dirs {
                build.save(dirs)?;
            } else {
                build.0.write_project()?;
            }
        }
        if let Some(dirs) = ProjectDirs::from_path(self.path.as_deref()) {
            self.modules.save(&dirs)?;
        }
        Ok(())
    }

    fn close_project(&mut self, force_build_save: bool) -> bool {
        if let Err(error) = self.flush_project(force_build_save) {
            self.toast(error);
            return false;
        }
        Build(self).close();
        self.modules.close();
        self.view = View::Dashboard;
        true
    }

    pub(crate) fn dispatch_shell(&mut self, ctx: &egui::Context, shell: &mut Shell) {
        while let Some(request) = shell.pop() {
            if self.view != View::Editor {
                continue;
            }
            let path = self.path.as_deref().filter(|_| !self.no_save);
            let result = match request {
                Request::Activate(id) => {
                    let previous = self.modules.active();
                    let result = self.modules.activate(id, path);
                    if result.is_ok() && previous != id {
                        egui::Popup::close_all(ctx);
                        ctx.memory_mut(|memory| {
                            if let Some(focused) = memory.focused() {
                                memory.surrender_focus(focused);
                            }
                        });
                        ctx.request_repaint();
                    }
                    result
                }
                Request::Preferences(id) => {
                    self.agent_preferences = Some(id);
                    ctx.request_repaint();
                    Ok(())
                }
                Request::Dashboard => {
                    if self.close_project(true) {
                        if !self.no_save {
                            self.reload_projects();
                        }
                    }
                    ctx.request_repaint();
                    Ok(())
                }
                Request::Undo => {
                    if let Some(module) = self.modules.current() {
                        module.undo();
                    } else {
                        Build(self).undo();
                    }
                    Ok(())
                }
                Request::Redo => {
                    if let Some(module) = self.modules.current() {
                        module.redo();
                    } else {
                        Build(self).redo();
                    }
                    Ok(())
                }
                Request::Save => self.flush_project(true),
                Request::Send { to: ModuleId::Build, message } => Build(self).receive(message, shell),
                Request::Send { to, message } => {
                    let notice = match &message {
                        fullapp_kit::ModuleMessage::Screenshot(_) if to == ModuleId::Screen => Some("Screenshot added to Screen."),
                        fullapp_kit::ModuleMessage::ApplyTheme(_) if to == ModuleId::Design => Some("Theme shared with Design."),
                        _ => None,
                    };
                    let result = self.modules.receive(to, message, path, shell);
                    if let (Ok(()), Some(notice)) = (&result, notice) {
                        self.toast(notice);
                    }
                    result
                }
            };
            if let Err(error) = result {
                self.toast(error);
                ctx.request_repaint();
            }
        }
    }

    pub fn draw_ui(&mut self, ctx: &egui::Context) {
        crate::icon_picker::register_project_fonts(ctx, &self.project);
        self.time = ctx.input(|i| i.time);
        self.frame_start = Some(self.project.clone());
        if self.test_live.is_some() {
            self.run_preview_actions(ctx);
            crate::localization::set_running_language(self.preview.as_ref().and_then(|pv| pv.language.clone()));
            crate::test_live::draw(self, ctx);
            self.toasts_ui(ctx);
            return;
        }
        let mut shell = Shell::new(self.dashboard.light);
        if !self.home_ai.creation.as_ref().is_some_and(|creation| creation.visible) {
            if self.view == View::Editor {
                self.modules.tick(ctx, &mut shell);
                self.modules.shortcuts(ctx, &mut shell);
                self.dispatch_shell(ctx, &mut shell);
            }
            if self.modules.active() == ModuleId::Build {
                self.shortcuts(ctx);
            }
        }
        if self.modules.active() == ModuleId::Build {
            self.run_preview_actions(ctx);
        }
        crate::localization::set_running_language(self.preview.as_ref().and_then(|pv| pv.language.clone()));

        // Import completed generations even when the person has returned to the home page.
        let imported = crate::ai_builder::apply_pending(self);
        if let Some(creation) = &mut self.home_ai.creation { creation.imported |= imported; }
        if imported && self.view == View::Dashboard && !self.no_save {
            if self.save() { self.reload_projects(); }
            else { self.dirty_at = Some(self.time); }
        }

        let studio_light = self.view == View::Editor && self.dashboard.light && self.modules.active() != ModuleId::Build;
        crate::shell::sync_studio_visuals(ctx, studio_light);
        match self.view {
            View::Dashboard => crate::dialogs::dashboard(self, ctx),
            View::Editor => {
                let module_light = studio_light;
                crate::shell::title_bar(ctx, module_light, |ui| {
                    let mut bounds = ui.max_rect();
                    if self.modules.active() == ModuleId::Build {
                        let mut right = crate::shell::toolbar_row(ui, bounds, true, "build_tools");
                        self.build_toolbar_right(&mut right);
                        bounds.max.x = right.min_rect().left();
                    }
                    let mut row = crate::shell::toolbar_row(ui, bounds, false, "modules");
                    self.modules.selector(&mut row, &mut shell);
                    if let Some(module) = self.modules.current() {
                        module.toolbar(&mut row, &mut shell);
                    } else {
                        Build(self).toolbar(&mut row, &mut shell);
                    }
                });
                if let Some(module) = self.modules.current() {
                    module.ui(ctx, &mut shell);
                } else {
                    Build(self).ui(ctx, &mut shell);
                }
            }
        }
        crate::dialogs::new_project(self, ctx);
        if self.modules.active() == ModuleId::Build {
            crate::dialogs::code_rewrites(self, ctx);
            crate::dart_preview::window(self, ctx);
            crate::canvas::finish_capture(self, ctx);
        }
        crate::home_ai_progress::show(self, ctx);
        self.draw_agent_preferences(ctx, &mut shell);
        self.track_changes(ctx);
        if let Some(result) = self.page_capture.result() {
            match result {
                Ok(capture) => shell.request(Request::Send {
                    to: ModuleId::Screen,
                    message: fullapp_kit::ModuleMessage::Screenshot(capture),
                }),
                Err(error) => self.toast(error),
            }
        }
        self.dispatch_shell(ctx, &mut shell);
        self.toasts_ui(ctx);
        crate::localrun::tick(self, ctx);
        self.handle_screenshot(ctx);
        if (self.preview.is_some() && self.modules.active() == ModuleId::Build) || self.dirty_at.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(30));
        }
    }

    pub(crate) fn handle_window_close(&mut self, ctx: &egui::Context) {
        if ctx.input(|input| input.viewport().close_requested()) {
            let editing = self.view == View::Editor;
            if (editing || self.dirty_at.is_some()) && !self.close_project(editing) {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                ctx.request_repaint();
            }
        }
    }

    fn draw_agent_preferences(&mut self, ctx: &egui::Context, shell: &mut Shell) {
        let Some(mut studio) = self.agent_preferences else { return };
        let response = egui::Modal::new(egui::Id::new("fullapp-agent-preferences")).show(ctx, |ui| {
            ui.set_width(520.0);
            ui.heading("Agents and API keys");
            ui.horizontal(|ui| {
                for (tab, label) in [(ModuleId::Build, "Build"), (ModuleId::Design, "Design"), (ModuleId::Screen, "Screen")] {
                    ui.selectable_value(&mut studio, tab, label);
                }
            });
            ui.separator();
            egui::ScrollArea::vertical().id_salt(studio as u8)
                .max_height((ctx.content_rect().height() - 190.0).max(250.0))
                .show(ui, |ui| {
                    if studio == ModuleId::Build {
                        crate::ai_builder::agents_panel(self, ui);
                    } else {
                        let path = self.path.as_deref().filter(|_| !self.no_save);
                        if let Err(error) = self.modules.preferences(studio, path, ui, shell) {
                            ui.colored_label(RED, error);
                        }
                    }
                });
            ui.separator();
            ui.button("Done").clicked()
        });
        self.agent_preferences = (!response.inner && !response.should_close()).then_some(studio);
    }

    fn draw_build(&mut self, ctx: &egui::Context) {
        self.test_mode_sync(ctx);
        egui::TopBottomPanel::bottom("status").exact_height(28.0).frame(egui::Frame::new().fill(BG)).show(ctx, |ui| self.status_bar(ui));
        if self.preview.is_some() && self.preview_kind == PreviewKind::Preview {
            egui::CentralPanel::default().frame(egui::Frame::new().fill(BG)).show(ctx, |ui| crate::canvas::preview(self, ui));
        } else {
            egui::SidePanel::left("rail").exact_width(48.0).resizable(false).show_separator_line(false).frame(egui::Frame::new().fill(BG)).show(ctx, |ui| crate::left::rail(self, ui));
            // the AI Agent panel docks beside the editor, whatever page is open
            crate::ai_builder::dock(self, ctx);
            if !crate::workspace::is_builder_tab(self.left) {
                // a full page (API Calls, Data Schema, App Values, Storyboard...): no side panels, no canvas
                egui::CentralPanel::default().frame(egui::Frame::new().fill(BG)).show(ctx, |ui| crate::workspace::page(self, ui));
            } else {
            // A custom function, action or widget narrows the explorer (orig/08-custom-items/03: its
            // edge at 373 instead of 421).
            let code_open = self.file_editor.path.as_ref().is_some_and(|path| self.project.custom_code.iter()
                .any(|f| !crate::sources::is_server(f) && crate::sources::source_path(f) == *path));
            // The File Explorer & Widget Tree column is narrower than the palette's (card 52-372 in a 1600 window).
            let explorer = self.left == LeftTab::Pages && !code_open;
            // Separate views: 2 wider (card 52-374, 03-vue-separee).
            let split = explorer && crate::left::explorer_separated(ctx);
            // The palette's card 2 wider than the explorer's (52-373 against 52-371, widgets/01-palette/01-palette-haut).
            let palette = matches!(self.left, LeftTab::Palette | LeftTab::Components) && !code_open;
            // Theme's card is the palette's width (52-374 in the original's 1500 x 1346 captures).
            let theme = self.left == LeftTab::Theme && !code_open;
            let width = if code_open { 332.0 } else if explorer { crate::left::panel_width(ctx.content_rect().width()).min(crate::left::EXPLORER_PANEL_WIDTH) + if split { 2.0 } else { 0.0 } }
                else if palette || theme { crate::left::panel_width(ctx.content_rect().width()).min(crate::left::EXPLORER_PANEL_WIDTH) + 2.0 } else { crate::left::panel_width(ctx.content_rect().width()) };
            egui::SidePanel::left(if code_open { "left_code" } else if split { "left_explorer_split" } else if explorer { "left_explorer" } else if palette { "left_palette" } else if theme { "left_theme" } else { "left" }).default_width(width).width_range(260.0..=460.0).show_separator_line(false).frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin { left: 4, right: 6, top: 0, bottom: 6 })).show(ctx, |ui| {
                let bounds = ui.available_rect_before_wrap();
                let mut content = ui.new_child(egui::UiBuilder::new().id_salt("content").max_rect(bounds));
                content.set_clip_rect(bounds);
                crate::left::panel(self, &mut content);
                ui.allocate_rect(bounds, egui::Sense::hover());
            });
            if crate::file_editor::active(self) {
                egui::CentralPanel::default().frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin { left: 0, right: 8, top: 0, bottom: 6 })).show(ctx, |ui| crate::file_editor::workspace(self, ui));
            } else {
            egui::SidePanel::right("right").default_width(self.right_panel_width.unwrap_or(RIGHT_PANEL_WIDTH)).width_range(self.right_panel_width.map(|w| w..=w).unwrap_or(270.0..=460.0)).show_separator_line(false).frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin { left: 6, right: 10, top: 0, bottom: 6 })).show(ctx, |ui| {
                let bounds = ui.available_rect_before_wrap();
                let mut content = ui.new_child(egui::UiBuilder::new().id_salt("content").max_rect(bounds));
                content.set_clip_rect(bounds);
                crate::right::panel(self, &mut content);
                ui.allocate_rect(bounds, egui::Sense::hover());
            });
            // View All Pages takes the canvas's place, the panels on both sides staying (04-vue-toutes-pages).
            if self.page_overview.open && self.left == LeftTab::Pages {
                egui::CentralPanel::default().frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin { left: 0, right: 0, top: 0, bottom: 6 })).show(ctx, |ui| crate::page_overview::panel(self, ui));
            } else {
                egui::CentralPanel::default().frame(egui::Frame::new().fill(BG)).show(ctx, |ui| crate::canvas::editor(self, ui));
            }
            }
            }
        }
        crate::dialogs::code_view(self, ctx);
        crate::dialogs::download_warning(self, ctx);
        crate::dialogs::command_palette(self, ctx);
        crate::dialogs::new_page(self, ctx);
        crate::left::folder_dialog(self, ctx);
        crate::left::explorer_dialogs(self, ctx);
        crate::left::widget_picker_dialog(self, ctx);
        crate::left::request_widget_dialog(ctx);
        crate::palette::floating(self, ctx);
        crate::left::tree_add_popover(self, ctx);
        crate::dialogs::rename_project(self, ctx);
        crate::dialogs::logs(self, ctx);
        crate::theme::editor(self, ctx);
        crate::versions::window(self, ctx);
        crate::actions::editor(self, ctx);
        crate::localrun::window(self, ctx);
        if !self.design_import_warnings.is_empty() {
            let response = egui::Modal::new(egui::Id::new("design-import-warnings")).show(ctx, |ui| {
                ui.set_width(480.0);
                ui.heading("Design transfer details");
                egui::ScrollArea::vertical().max_height(340.0).show(ui, |ui| {
                    for warning in &self.design_import_warnings { ui.label(warning); }
                });
                ui.button("Done").clicked()
            });
            if response.inner || response.should_close() { self.design_import_warnings.clear(); }
        }
        let source = match self.editing {
            Editing::Page(id) => self.project.page(id).map(|page| (&self.project, page)),
            Editing::Component(_) => None,
        };
        self.page_capture.ui(ctx, source, self.path.clone());
    }
}

impl eframe::App for FlowApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        // The open project's media are found from its file (media::local_path); a fixed scene (no_save) keeps the
        // one the command line gave.
        if !self.no_save { crate::media::set_project_file(self.path.as_deref()); }
        if self.screenshot.is_none() {
            if let Some(storage) = frame.storage_mut() { self.sync_palette_view(storage); }
        }
        crate::sound::update(ctx);
        crate::native_window::update(frame, ctx, matches!(self.view, View::Editor | View::Dashboard));
        ctx.data_mut(|d| d.remove::<egui::Rect>(egui::Id::new(crate::light_editor::KEEP_RECT)));
        self.draw_ui(ctx);
        self.handle_window_close(ctx);
        // One theme preference for the dashboard and the builder ("Light Mode" / "Dark Mode").
        if self.dashboard.light && self.view != View::Dashboard && self.modules.active() == ModuleId::Build {
            let keep = ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new(crate::light_editor::KEEP_RECT)));
            crate::light_editor::apply(ctx, keep);
        }
        crate::desktop_theme::apply(frame, ctx, self.dashboard.light);
        if self.screenshot.is_none() {
            if let Some(storage) = frame.storage_mut() {
                self.ai.window_geometry.flush_changes(storage);
            }
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if self.screenshot.is_none() {
            self.ai.window_geometry.save(storage);
            crate::desktop_theme::save_light(storage, self.dashboard.light);
            self.page_overview.save(storage);
            self.palette_preferences.flush(storage);
            self.modules.save_preferences(storage);
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        let editing = self.view == View::Editor;
        if editing || self.dirty_at.is_some() {
            // Backstop for shutdowns that did not deliver a cancellable window close.
            if let Err(error) = self.flush_project(editing) {
                eprintln!("{error}");
            } else {
                self.modules.close();
            }
        }
        self.local.stop_all();
        self.dart_preview.stop();
        self.ai.stop();
        // Stops the template's build and server and removes its temporary project.
        self.test_live = None;
    }
}

/// Section header used in both side panels.
pub fn section_title(ui: &mut Ui, t: &str) {
    ui.add_space(6.0);
    ui.label(RichText::new(t.to_uppercase()).size(11.5).color(MUTED).strong());
    ui.add_space(2.0);
}

pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(PANEL)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(10)
        .inner_margin(egui::Margin::same(10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

pub fn device_name(i: usize) -> &'static str {
    DEVICES.get(i).map(|d| d.name).unwrap_or("iPhone 18 Pro")
}
