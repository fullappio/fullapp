//! The editor application: dashboard, builder, preview and their shared state.

use crate::editor::property::inspector::Fresh;
use crate::action::ActionTitle;
use crate::core::model::*;
use crate::core::diagnostics::DocDiagnostics;
use crate::editor::preview::PreviewKind;
use crate::editor::canvas::screen::DEVICES;
use egui::{vec2, Align, Color32, CornerRadius, FontId, Layout, RichText, Stroke, Ui};
use fullapp_ui::chrome::TITLE_TEXT_SIZE;
use fullapp_module::{Module, ModuleId, ModuleResult, ProjectDirs, Request, Shell};
use std::collections::HashSet;
use std::path::PathBuf;

// ---------------------------------------------------------------- editor palette (dark builder chrome)

pub use fullapp_ui::chrome::{ACCENT, ACCENT_HI, BG, BORDER, MUTED, PANEL, PANEL2, TEXT};
pub const GREEN: Color32 = Color32::from_rgb(0x3C, 0xC2, 0x7A);
pub const RED: Color32 = Color32::from_rgb(0xF0, 0x5A, 0x63);
pub const YELLOW: Color32 = Color32::from_rgb(0xF2, 0xC5, 0x4B);
/// The properties panel on the right: its cards 302 wide from 1288 to 1590 in a 1600 window (FlutterFlow 7.2.44,
/// evidence/parite/proprietes/flutterflow/*/01-panneau-haut), inside the panel's margins (6 left, 10 right).
pub const RIGHT_PANEL_WIDTH: f32 = 318.0;

// The original toolbar uses line icons (reference 001). Resolve their names
// through the map for the exact bundled font instead of platform emoji.
fn chrome_icon(name: &str, size: f32) -> RichText {
    RichText::new(crate::render::nav_icons::glyph(name).to_string()).font(crate::render::nav_icons::font(size))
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
    pub editor: crate::editor::Editor,
    pub view: View,
    pub agent_preferences: Option<ModuleId>,
    pub outbox: Vec<Request>,
    pub companions: Option<std::rc::Rc<std::cell::RefCell<dyn fullapp_module::Companions>>>,
    pub projects: Vec<ProjectEntry>,
    pub unreadable_projects: Vec<(PathBuf, String)>,
    pub canvas: crate::editor::canvas::CanvasView,
    pub preview: crate::editor::preview::PreviewState,
    pub test_mode: crate::run::dart_preview::TestMode,
    pub left_panel: crate::editor::left::LeftPanel,
    pub palette: crate::editor::left::palette::PaletteState,
    pub dialogs: crate::studio::dialogs::Dialogs,
    pub right_panel_width: Option<f32>,
    pub(crate) page_capture: crate::editor::canvas::page_capture::State,
    pub(crate) design_import_warnings: Vec<String>,
    pub screenshot: Option<(PathBuf, u32)>,
    pub offline: bool,
    pub local: crate::run::localrun::LocalRun,
    pub ai: crate::ai::builder::AiBuilder,
    pub home_ai: crate::ai::home::HomeAi,
    pub dashboard: crate::dashboard::Dashboard,
    pub schema: crate::editor::data::schema::SchemaUi,
    pub story: crate::editor::canvas::storyboard::StoryUi,
    pub dart_preview: crate::run::dart_preview::DartPreview,
    pub test_live: Option<crate::marketplace::test_live::TestLive>,
    pub code_check: crate::editor::code::check::Checker,
    pub versions: crate::editor::versions::VersionsUi,
    pub page_overview: crate::editor::canvas::page_overview::PageOverview,
}

impl std::ops::Deref for FlowApp {
    type Target = crate::editor::Editor;

    fn deref(&self) -> &Self::Target {
        &self.editor
    }
}

impl std::ops::DerefMut for FlowApp {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.editor
    }
}

pub enum Launch {
    Projects,
    Scene { screenshot: Option<PathBuf> },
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
/// The marketplace bench (crate::gate::marketplace_bench) checks a cloned template after the same steps.
pub fn prepare_opened(p: &mut Project) {
    crate::widget::upgrade_project(p);
    // Settings › Gemini isn't a page of the original 7.2.44: its keys become Dev Environments values.
    crate::setting::integration::upgrade(p);
}

impl FlowApp {
    pub fn new(cc: &eframe::CreationContext, screenshot: Option<PathBuf>, start_preview: bool, args: &crate::cli::Args) -> Self {
        let launch = match screenshot {
            Some(path) => Launch::Scene { screenshot: Some(path) },
            None => {
                fullapp_store::preference::configure_preferences(crate::brand::data_dir().join("studio-preferences.json"));
                Launch::Projects
            }
        };
        let mut app = Self::launched(&cc.egui_ctx, launch, start_preview, args);
        if app.screenshot.is_none() {
            if let Some(storage) = cc.storage {
                app.ai.window_geometry = crate::ai::window::Geometry::load(storage);
                app.dashboard.light = crate::studio::desktop_theme::load_light(storage);
                app.page_overview.load(storage);
                app.palette.list = app.palette.preferences.restore(storage, app.editor.path.as_deref());
            }
        }
        if args.has("--agent-window") {
            app.ai.open = true;
            app.ai.window = true;
        }
        if let Some(web) = args.value("--open-dart-preview") {
            if let Err(error) = app.dart_preview.open_compiled(std::path::Path::new(web)) { app.editor.toast(error); }
        }
        app
    }

    pub fn scene(ctx: &egui::Context, args: &crate::cli::Args) -> Self {
        Self::launched(ctx, Launch::Scene { screenshot: None }, false, args)
    }

    pub fn for_test_sample(ctx: &egui::Context) -> Self {
        Self::scene(ctx, &crate::cli::Args::default())
    }

    pub fn for_test(ctx: &egui::Context, project: Project) -> Self {
        let mut app = Self::for_test_sample(ctx);
        app.open_project(project, None);
        app
    }

    fn launched(ctx: &egui::Context, launch: Launch, start_preview: bool, args: &crate::cli::Args) -> Self {
        let (scene, screenshot) = match launch {
            Launch::Scene { screenshot } => (true, screenshot),
            Launch::Projects => (false, None),
        };
        if scene {
            ctx.memory_mut(|m| *m = egui::Memory::default());
        }
        crate::setup_style_at(ctx, crate::interface_scale(args.value("--interface-scale")), true);
        let mut app = FlowApp {
            editor: crate::editor::Editor::new(Project::blank("My App")),
            view: View::Dashboard,
            agent_preferences: None,
            outbox: Vec::new(),
            companions: None,
            projects: vec![],
            unreadable_projects: vec![],
            canvas: Default::default(),
            preview: Default::default(),
            test_mode: Default::default(),
            left_panel: Default::default(),
            palette: Default::default(),
            dialogs: Default::default(),
            right_panel_width: None,
            page_capture: Default::default(),
            design_import_warnings: Vec::new(),
            screenshot: screenshot.map(|p| (p, 0)),
            offline: scene,
            local: Default::default(),
            ai: Default::default(),
            home_ai: Default::default(),
            dashboard: crate::dashboard::Dashboard::new(),
            schema: Default::default(),
            story: Default::default(),
            dart_preview: Default::default(),
            test_live: None,
            code_check: Default::default(),
            versions: Default::default(),
            page_overview: Default::default(),
        };
        if scene {
            app.editor.no_save = true;
            let file = args.value("--project");
            crate::render::media::set_project_file(file.map(std::path::Path::new));
            let p = file
                .and_then(|path| std::fs::read_to_string(path).ok()).and_then(|text| project_from_json(&text).ok())
                .unwrap_or_else(|| if args.has("--custom-sample") { crate::editor::code::custom::sample_project() } else { project_from_template("Travel App", "My App") });
            app.open_project(p, None);
            app.editor.left = LeftTab::Pages;
            if let Some(name) = args.value("--page") {
                if let Some(page) = app.editor.project.pages.iter().find(|p| p.name == name) { app.editor.editing = Editing::Page(page.id); }
                else if let Some(c) = app.editor.project.components.iter().find(|c| c.name == name) { app.editor.editing = Editing::Component(c.id); }
            }
            if let Some(index) = args.value("--canvas-device").and_then(|name| crate::editor::canvas::screen::device_index(&name)) { app.canvas.device = index; }
            if args.has("--landscape") { app.canvas.landscape = true; }
            if args.has("--canvas-dark") { app.canvas.dark = true; }
            if args.has("--no-frame") { app.canvas.frame = false; }
            if args.has("--no-safe-area") { app.canvas.safe_area = false; }
            if start_preview {
                app.start_preview();
            }
            if args.has("--schema-sample") {
                crate::editor::data::schema::fill_sample(app.editor.project.scope());
                if args.has("--api-open") {
                    app.schema.api_open = Some(0);
                }
                if args.has("--agent-open") {
                    app.schema.agent_open = Some(0);
                }
                app.schema.test_sel = Some((0, 0));
            }
            if let Some(kind) = args.value("--select-kind") {
                fn find(node: &Node, kind: &str) -> Option<u64> {
                    if node.kind.label() == kind { return Some(node.id); }
                    node.children.iter().find_map(|c| find(c, kind))
                }
                app.editor.selected = app.editor.root().and_then(|r| find(r, kind));
            }
            if let Some(level) = args.value("--issues-open") {
                let level: u8 = if level == "warnings" { 1 } else { 2 };
                ctx.data_mut(|d| d.insert_temp(egui::Id::new("review_issues_open"), level));
            }
            if args.has("--builder-light") { app.dashboard.light = true; }
            if let Some(query) = args.value("--prop-query") {
                app.editor.prop_query = query.to_string();
            }
            if let Some(tab) = args.value("--icon-picker") {
                ctx.data_mut(|d| d.insert_temp(egui::Id::new(crate::editor::property::icon_picker::REVIEW_OPEN), tab.to_string()));
            }
            if let Some(tab) = args.value("--icon-picker") {
                ctx.data_mut(|d| d.insert_temp(egui::Id::new(crate::editor::property::icon_picker::REVIEW_OPEN), tab.to_string()));
            }
            if let Some(tab) = args.value("--left") {
                app.editor.left = match tab {
                    "palette" => LeftTab::Palette,
                    "theme" => LeftTab::Theme,
                    "search" => LeftTab::Search,
                    "components" => LeftTab::Components,
                    "media" => LeftTab::Media,
                    "settings" => {
                        if let Some(n) = args.value("--settings-section").and_then(|v| v.parse().ok()) {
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
                        app.editor.left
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
            if args.has("--select-button") {
                if let Some(pg) = app.editor.project.pages.iter().find(|p| p.name == "DestinationDetails") {
                    let mut found = None;
                    pg.root.walk(&mut |n| {
                        if n.kind == Kind::Button {
                            found = Some(n.id)
                        }
                    });
                    app.editor.editing = Editing::Page(pg.id);
                    app.editor.selected = found;
                    app.editor.right = RightTab::Actions;
                }
            }
            if let Some(i) = args.value("--gallery").and_then(|v| v.parse::<usize>().ok()) {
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
                    if k == Kind::ShaderWrapper && node.children.is_empty() { node.children.push(Node::new(Kind::Image)); }
                    page.root.children.push(node);
                }
                let id = page.id;
                let wanted = args.value("--select-kind");
                if let Some(wanted) = wanted {
                    let mut found = None;
                    page.root.walk(&mut |n| if found.is_none() && n.kind.label() == wanted { found = Some(n.id) });
                    app.editor.selected = found;
                    if let (Some(id), Some(spec)) = (found, args.value("--spec")) {
                        if let Some(n) = page.root.find_mut(id) {
                            for pair in spec.split(';') {
                                if let Some((k, v)) = pair.split_once('=') { n.props.spec.insert(k.trim().into(), v.trim().into()); }
                            }
                        }
                    }
                }
                app.editor.project.scope().pages.push(page);
                app.editor.editing = Editing::Page(id);
                app.editor.left = LeftTab::Palette;
            }
            if args.has("--nav-component") {
                let first = app.editor.project.pages[0].id;
                app.editor.project.scope().pages[0].nav_item = Some(NavItem { label: "Home".into(), icon: "home".into() });
                if app.editor.project.pages.len() < 2 { app.editor.project.scope().pages.push(Page::new("SecondTab")); }
                app.editor.project.scope().pages[1].nav_item = Some(NavItem { label: "Saved".into(), icon: "favorite".into() });
                app.editor.project.scope().show_nav_bar = true;
                crate::core::project_setting::navbar::STYLE.set(app.editor.project.scope(), "Custom Nav Bar Component");
                let _ = crate::setting::general::nav_bar_component::create_nav_bar_component(app.editor.project.scope());
                app.editor.editing = Editing::Page(first);
            }
            if args.has("--flow") || args.has("--flow-pick") {
                let pid = app.editor.project.pages.iter().find(|p| p.name == "DestinationDetails").map(|p| p.id);
                if let Some(pid) = pid {
                    app.editor.editing = Editing::Page(pid);
                    let mut bid = None;
                    if let Some(pg) = app.editor.project.scope().pages.iter_mut().find(|p| p.id == pid) {
                        pg.root.walk_mut(&mut |n| {
                            if n.kind == Kind::Button {
                                let mut confirm = crate::action::new_call(crate::action::def("confirm_dialog").unwrap());
                                confirm.params.insert("title".into(), "Book this stay?".into());
                                let rest = std::mem::take(&mut n.flows[0].actions);
                                n.flows[0].actions = vec![
                                    Action::Do(confirm),
                                    Action::Conditional {
                                        condition: Condition { left: "confirmDialogResponse".into(), op: CondOp::IsTrue, right: String::new(), ..Default::default() },
                                        then: rest,
                                        else_ifs: vec![],
                                        otherwise: vec![
                                            Action::Do(crate::action::new_call(crate::action::def("haptic_feedback").unwrap())),
                                            Action::Conditional {
                                                condition: Condition { left: "favoriteCount".into(), op: CondOp::Greater, right: "2".into(), ..Default::default() },
                                                then: vec![Action::Do(crate::action::new_call(crate::action::def("informational_dialog").unwrap()))],
                                                else_ifs: vec![ElseIf {
                                                    condition: Condition { left: "favoriteCount".into(), op: CondOp::Equal, right: "1".into(), ..Default::default() },
                                                    actions: vec![Action::Do(crate::action::new_call(crate::action::def("debug_log").unwrap()))],
                                                }],
                                                otherwise: vec![],
                                            },
                                        ],
                                    },
                                    Action::Loop {
                                        condition: Condition { left: "favoriteCount".into(), op: CondOp::Less, right: "3".into(), ..Default::default() },
                                        body: vec![Action::UpdateAppState { variable: "favoriteCount".into(), op: StateOp::Increment, value: "1".into(), index: String::new() }],
                                    },
                                    Action::Parallel { branches: vec![vec![Action::Do(crate::action::new_call(crate::action::def("api_call").unwrap()))], vec![Action::Do(crate::action::new_call(crate::action::def("debug_log").unwrap()))]] },
                                ];
                                bid = Some(n.id);
                            }
                        });
                    }
                    if let Some(bid) = bid {
                        app.editor.selected = Some(bid);
                        app.editor.right = RightTab::Actions;
                        let mut ed = crate::action::FlowEditor::new(crate::action::FlowTarget::Widget(bid), Trigger::OnTap);
                        ed.sel = Some(crate::action::Sel { path: vec![], idx: 0 });
                        if args.has("--flow-pick") {
                            ed.picking = Some((crate::action::Sel { path: vec![], idx: 2 }, false));
                        }
                        app.editor.flow_editor = Some(ed);
                    }
                }
            }
            if args.has("--custom-sample") {
                app.schema.code_tab = args.value("--custom-tab").and_then(|v| v.parse().ok()).unwrap_or(0);
                if args.has("--custom-flow") {
                    let id = app.editor.project.pages[0].root.children[2].id;
                    app.editor.selected = Some(id);
                    let mut ed = crate::action::FlowEditor::new(crate::action::FlowTarget::Widget(id), Trigger::OnTap);
                    ed.sel = Some(crate::action::Sel { path: vec![], idx: 0 });
                    app.editor.flow_editor = Some(ed);
                    app.editor.left = LeftTab::Pages;
                }
            }
            if args.has("--localrun") {
                app.local.panel = true;
                app.local.embed = true;
                app.local.tab = 1;
                if args.has("--localrun-panel") || args.has("--localrun-devices") {
                    app.local.tab = 0;
                    app.local.demo_run();
                }
                if args.has("--localrun-logs") {
                    app.local.tab = 0;
                    app.local.demo_run();
                    app.local.logs_popped = true;
                }
                if args.has("--localrun-window") {
                    app.local.embed = false;
                    app.local.tab = 0;
                    app.local.demo_run();
                }
            }
            if args.has("--dashboard") {
                app.view = View::Dashboard;
                app.projects = PROJECT_TEMPLATES
                    .iter()
                    .map(|t| ProjectEntry { path: PathBuf::new(), project: project_from_template(t, &format!("{t} demo")) })
                    .collect();
                match args.value("--dashboard-page") {
                    Some("templates") => app.dashboard.page = crate::dashboard::Page::Templates,
                    Some("resources") => app.dashboard.page = crate::dashboard::Page::Resources,
                    Some("list") => app.dashboard.list = true,
                    _ => {}
                }
            }
        } else if let Some(request) = crate::marketplace::test_live::request() {
            app.editor.no_save = true;
            app.test_live = Some(crate::marketplace::test_live::TestLive::start(request));
        } else {
            app.reload_projects();
            if app.projects.is_empty() {
                let p = project_from_template("Travel App", "My App");
                let path = projects_dir().join(format!("{}.json", now_secs()));
                if let Err(error) = save_project(&path, &p) { app.editor.toast(format!("Could not create project: {error}")); }
                app.reload_projects();
            }
        }
        if args.has("--marketplace") {
            app.view = View::Dashboard;
            app.dashboard.page = crate::dashboard::Page::Templates;
        }
        app.editor.project.frame(false);
        app
    }

    pub fn reload_projects(&mut self) {
        if self.offline {
            return;
        }
        let mut v = vec![];
        let mut unreadable = vec![];
        if let Ok(rd) = std::fs::read_dir(projects_dir()) {
            for e in rd.flatten() {
                let path = e.path();
                if path.extension().map(|x| x == "json").unwrap_or(false) && path.file_name().is_some_and(|n| n != "dashboard.json") {
                    match std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|text| crate::core::model::project_from_json(&text)) {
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
        self.editor.dirty_at = None;
        self.editor.file_editor = Default::default();
        self.schema.skills = Default::default();
        self.dart_preview.stop();
        bump_ids(&p);
        let mut p = p;
        prepare_opened(&mut p);
        let rewritten = std::mem::take(&mut p.code_rewrites);
        let first = p.page(p.initial_page).map(|x| x.id).or(p.pages.first().map(|x| x.id)).unwrap_or(0);
        self.editor.project.open(p);
        self.editor.sync_status = crate::render::status_rules::SyncStatus::Synced;
        self.canvas.status_bar = crate::core::project_setting::display::STATUS_BAR.on(&self.editor.project);
        self.canvas.capture = None;
        self.editor.path = path.filter(|path| !path.as_os_str().is_empty());
        self.palette.open(self.editor.path.as_deref());
        self.editor.editing = Editing::Page(first);
        self.editor.selected = None;
        self.canvas.zoom = None;
        self.canvas.scroll = 0.0;
        self.canvas.view_scroll.clear();
        self.left_panel.media_query.clear();
        self.preview.running = None;
        self.preview.kind = crate::editor::preview::PreviewKind::Preview;
        self.test_mode.clear_session();
        self.story = Default::default();
        self.page_overview.close_for_project_change();
        self.view = View::Editor;
        self.dialogs.code_rewrites.clear();
        if !rewritten.is_empty() {
            let mut before = self.editor.project.clone();
            for r in &rewritten { crate::export::codegen::custom_rewrite::put_back(&mut before, r); }
            self.editor.project.record_before(before);
            self.editor.dirty_at = Some(self.editor.time);
            self.dialogs.code_rewrites = rewritten;
            self.dialogs.code_rewrite_undo = true;
        }
    }

    pub fn sync_palette_view(&mut self, storage: &mut dyn eframe::Storage) {
        self.palette.sync(storage, self.editor.path.as_deref());
    }

    fn track_changes(&mut self, ctx: &egui::Context) {
        let busy = ctx.input(|i| i.pointer.any_down()) || ctx.wants_keyboard_input();
        let editor = &mut self.editor;
        if editor.project.take_changed() {
            editor.dirty_at = Some(editor.time);
        }
        if !busy {
            editor.project.settle();
        }
        if let Some(t) = editor.dirty_at {
            if editor.time - t > 0.8 && !busy {
                if editor.save() { editor.dirty_at = None; }
                else { editor.dirty_at = Some(editor.time); }
            }
        }
        self.palette.follow(self.editor.path.as_deref());
    }

    /// The same problems for any project: severity (2 error, 1 warning, 0 suggestion), message and, when it has
    /// one, the page or component and widget it is about. `--check-project` gives them to the AI agent.
    pub fn project_issues(p: &Project) -> Vec<(u8, String, Option<(u64, u64)>)> {
        let mut v = vec![];
        // IN APP PURCHASES: what a service turned on still lacks (crate::setting::integration::payment::model, the original's messages).
        // « Stripe Config: … » : the Issues panel shows the source in bold and opens its page (crate::core::diagnostics::entry).
        for (group, message) in crate::setting::integration::payment::model::issues(p) { v.push((2, format!("{group}: {message}"), None)); }
        for message in crate::setting::project_setup::dynamic_links::issues(p) { v.push((1, message, None)); }
        for (owner, node, error) in crate::editor::property::inspector::widget_errors(p) { v.push((2, error, Some((owner, node)))); }
        // _orphanedChildSlotErrors (0x13f546c): a ChildSlot whose parameter is gone (crate::widget::child_slot).
        for component in &p.components {
            for (severity, message) in crate::widget::child_slot::orphaned(component) {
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
        for (owner, _, node, _, problem) in crate::ai::builder::binding_issues(p) { v.push((1, problem, Some((owner, node)))); }
        if let Some(error) = crate::editor::data::sources::cloud_package_error(p) { v.push((2, error, None)); }
        // FlutterFlow's « Data Type Setup » error (7.2.41, pp+0xf1210; seen: shots/chasse-bugs/ff/C8-11).
        for d in &p.data_types {
            if d.fields.is_empty() { v.push((2, format!("Data Type \"{}\" currently has no fields.", d.name), None)); }
        }
        // Platforms › Advanced Web Settings: a CORS proxy to deploy with Firebase, which FullApp doesn't deploy.
        for (severity, message) in crate::setting::project_setup::platforms::issues(p) { v.push((severity, message, None)); }
        // Firestore (« Firestore Setup »), then the INTEGRATIONS (Supabase Setup, SQLite Configuration, …), then what the
        // Firestore collections need from Firebase (« Firebase Setup », « Firestore Rules Setup »), in the original's order.
        for (severity, message) in crate::setting::project_setup::firebase::page::firestore_collection_issues(p) { v.push((severity, message, None)); }
        for (severity, message) in crate::setting::integration::issues(p) { v.push((severity, message, None)); }
        for (severity, message) in crate::setting::project_setup::firebase::page::firestore_project_issues(p) { v.push((severity, message, None)); }
        // FlutterFlow's « Environment Values Config » error (7.2.44): a value left empty in an environment.
        for (value, env) in crate::setting::project_setup::environment::page::missing_values(p) {
            v.push((2, crate::setting::project_setup::environment::page::missing_value_message(&value, &env), None));
        }
        for agent in &p.ai_agents {
            if let Some(error) = crate::editor::data::schema::agent_name_error(&agent.name) {
                v.push((2, format!("AI Agent {}: {error}", agent.name), None));
            }
        }
        for group in &p.test_groups {
            if let Some(error) = crate::editor::test_pilot::group_name_error(&group.name) {
                v.push((2, format!("Test Pilot {}: {error}", group.name), None));
            }
        }
        for error in crate::editor::code::custom::project_errors(p) { v.push((2, error, None)); }
        for error in crate::editor::code::file_editor::project_errors(p) { v.push((2, error, None)); }
        for source in &p.custom_code {
            if let Some(error) = crate::editor::data::sources::source_error(source, &p.custom_code) { v.push((2, format!("{}: {error}", source.name), None)); }
        }
        let vars: HashSet<&str> = p.app_state.iter().map(|v| v.name.as_str()).collect();
        let mut check_actions = |acts: &[Action], page: u64, node: u64, v: &mut Vec<(u8, String, Option<(u64, u64)>)>| {
            let mut all = vec![];
            crate::action::walk(acts, &mut |a| all.push(a));
            for a in all {
                // ScrollToIndexActionCodeGen.projectErrorsInternal (0x11cc2bc).
                if let Action::Do(c) = a {
                    if c.kind == "scroll_to_index" && !c.disabled {
                        let owner = p.page(page).map(|pg| &pg.root).or_else(|| p.component(page).map(|component| &component.root));
                        if let Some(error) = owner.and_then(|root| crate::action::scroll_to_index_error(c, p, root)) {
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
                for msg in crate::action::problems(a, p) {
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
                let mut rest = if crate::editor::code::custom::decode(n.props.text()).is_some() { "" } else { n.props.text().as_str() };
                while let Some(i) = rest.find("{{") {
                    if let Some(j) = rest[i..].find("}}") {
                        let key = rest[i + 2..i + j].trim();
                        if let Some(code) = key.strip_prefix('=') {
                            // A code expression is an action's value only (crate::action::code_expr), not a text's.
                            v.push((2, format!("\"{{{{={code}}}}}\": a code expression is only an action's value; a text shows a variable ({{{{name}}}}): compute the value into an app state variable in an action, or use a custom function"), Some((pg.id, n.id))));
                        } else if !vars.contains(key) {
                            v.push((2, format!("\"{key}\" isn't an app state variable"), Some((pg.id, n.id))));
                        }
                        rest = &rest[i + j + 2..];
                    } else {
                        break;
                    }
                }
                // A Button or IconButton without actions (crate::widget::rules), before the other checks.
                if let Some((severity, message)) = crate::widget::rules::missing_action(n, &pg.name) {
                    v.push((severity, message, Some((pg.id, n.id))));
                }
                // A component instance of a deleted component (crate::widget::component_ref).
                if let Some((severity, message)) = crate::widget::component_ref::missing_component(p, n) {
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
                // _orphanedChildSlotErrors (0x13f546c): an instance slot whose parameter is gone (crate::widget::component_ref).
                for (severity, message, slot) in crate::widget::component_ref::orphaned_slots(p, n, &pg.name) {
                    v.push((severity, message, Some((pg.id, slot))));
                }
                // A SlidableListTile without actions (crate::widget::slidable_list_tile), before the checks below.
                if let Some((severity, message)) = crate::widget::slidable_list_tile::missing_actions(n) {
                    v.push((severity, message, Some((pg.id, n.id))));
                }
                // Nested primary scrollables (Column, ListView, GridView), before the widget's own checks.
                if let Some((severity, message)) = crate::widget::rules::nested_primary_scroll(n) {
                    v.push((severity, message, Some((pg.id, n.id))));
                }
                // ListViewCodeGen.projectErrorsInternal (0x4df278), in the original's order (crate::widget::list_view).
                for (severity, message) in crate::widget::list_view::issues(p, n) {
                    v.push((severity, message, Some((pg.id, n.id))));
                }
                // paginatedDataTableErrors (0x4e058c), at its place (crate::widget::data_table).
                for (severity, message) in crate::widget::data_table::issues(n) {
                    v.push((severity, message, Some((pg.id, n.id))));
                }
                // ActionInputsModule.baseVariableErrorMessage (0x23f1868).
                for error in crate::action::action_input_errors(n) {
                    v.push((2, error.to_string(), Some((pg.id, n.id))));
                }
                // TabBarCodeGen.projectErrorsInternal (0x4e4544), at its place (crate::widget::tab_bar).
                for (severity, message) in crate::widget::tab_bar::issues(n) {
                    v.push((severity, message, Some((pg.id, n.id))));
                }
                // _misconfiguredFocusBorderErrors (0x13f5db4).
                for error in crate::editor::property::inspector::focus_border_errors(n) {
                    v.push((2, error.into(), Some((pg.id, n.id))));
                }
                // "Add Warnings for Semantic Widgets" (0x13fa3c8, a warning).
                if let Some(warning) = crate::editor::property::inspector::missing_semantic_label_warning(p, n) {
                    v.push((1, warning, Some((pg.id, n.id))));
                }
                // Spans outside a RichText, before the registry's rules, whose nested dynamic children warning
                // (crate::widget::rules) came after it.
                for (severity, message, span) in crate::widget::rules::misplaced_spans(n) {
                    v.push((severity, message, Some((pg.id, span))));
                }
                // The rules of the widget's kind in the registry (crate::widget).
                if let Some(spec) = crate::widget::spec(n.kind) {
                    for (severity, message) in (spec.rules)(p, n) {
                        v.push((severity, message, Some((pg.id, n.id))));
                    }
                }
            });
            // An empty page is not a problem: FlutterFlow's new blank project (an empty HomePage) shows « No issues ».
        }
        v
    }

    pub fn start_preview(&mut self) {
        self.preview.start(&self.editor, self.canvas.dark);
    }

    pub fn open_test_mode(&mut self) {
        self.test_mode.open(&mut self.editor);
    }

    pub fn start_test_preview(&mut self) {
        self.preview.start_test(&self.editor, self.canvas.dark);
    }

    pub fn start_run_mode(&mut self, ctx: &egui::Context) {
        if self.dart_preview.begin(&self.editor.project, ctx, &self.local.custom_sdk, crate::run::dart_preview::OpenWhenBuilt::Browser) {
            self.editor.toast("Building Run Mode…");
        } else {
            self.local.open = true;
            self.local.step = 0;
            self.editor.toast("Set up Flutter in Local Run before running the app.");
        }
    }

    fn test_mode_sync(&mut self, ctx: &egui::Context) {
        if !self.test_mode.auto_sync || self.preview.kind != crate::editor::preview::PreviewKind::Test || self.preview.running.is_none() {
            self.test_mode.sync_due = None;
            return;
        }
        if self.dart_preview.building() || self.dart_preview.is_synced(&self.editor.project) {
            self.test_mode.sync_due = None;
            return;
        }
        let due = *self.test_mode.sync_due.get_or_insert(self.editor.time + 1.5);
        if self.editor.time >= due {
            self.test_mode.sync_due = None;
            self.dart_preview.begin(&self.editor.project, ctx, &self.local.custom_sdk, crate::run::dart_preview::OpenWhenBuilt::None);
            self.editor.toast("Test Mode synced your changes.");
        }
    }

    pub fn run_preview_actions(&mut self, ctx: &egui::Context) {
        self.preview.run_actions(&self.editor.project, ctx, self.editor.time);
    }

    // ------------------------------------------------------------ chrome

    pub fn shortcuts(&mut self, ctx: &egui::Context) {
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
            self.dialogs.command_open = !self.dialogs.command_open;
            self.dialogs.command_query.clear();
        }
        // ⌘⇧D: the builder's light / dark look (project menu "Light Mode ⌘⇧D", round13/home).
        if ctx.input(|i| i.modifiers.command && i.modifiers.shift && i.key_pressed(egui::Key::D)) {
            self.dashboard.light = !self.dashboard.light;
        }
        if esc && self.editor.flow_editor.is_some() {
            // the Action Flow Editor closes itself
        } else if esc {
            if self.dialogs.command_open {
                self.dialogs.command_open = false;
            } else if self.dialogs.code_open {
                self.dialogs.code_open = false;
            } else if self.preview.running.is_some() {
                self.preview.running = None;
                self.preview.kind = PreviewKind::Preview;
                self.test_mode.confirm_end = false;
            } else {
                self.editor.selected = None;
            }
        }
        if self.view != View::Editor || self.preview.running.is_some() {
            return;
        }
        // Tab+1, Tab+2, Tab+3: the palette, the File Explorer & Widget Tree (the File Explorer when the views are
        // separate, the Widget Tree on Tab+3 then), Search.
        let separated = crate::editor::left::explorer_separated(ctx);
        if let Some((tab, tree)) = ctx.input(|input| {
            if !input.key_down(egui::Key::Tab) { return None; }
            [(egui::Key::Num1, (LeftTab::Palette, false)), (egui::Key::Num2, (LeftTab::Pages, false)),
                (egui::Key::Num3, if separated { (LeftTab::Pages, true) } else { (LeftTab::Search, false) })].into_iter()
                .find_map(|(key, tab)| input.key_pressed(key).then_some(tab))
        }) {
            self.editor.left = tab;
            if tab != LeftTab::Pages { crate::editor::code::file_editor::close(self); }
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
            self.editor.do_undo();
        }
        if shift_z || y {
            self.editor.do_redo();
        }
        // These commands edit the canvas selection. File workspaces and full
        // pages keep that selection for when the person returns, but must not
        // delete, duplicate or move a widget that is no longer on screen.
        if !crate::editor::canvas::workspace::is_builder_tab(self.editor.left)
            || crate::editor::code::file_editor::active(self)
            || self.page_overview.open || self.dialogs.code_open || self.dialogs.command_open
            || self.editor.flow_editor.is_some()
        {
            return;
        }
        if d {
            self.editor.duplicate_selected();
        }
        if c {
            self.editor.copy_selected();
        }
        if v {
            self.editor.paste();
        }
        if del {
            self.editor.delete_selected();
        }
        if up {
            self.editor.move_selected(-1);
        }
        if down {
            self.editor.move_selected(1);
        }
    }

    pub fn build_toolbar(&mut self, ui: &mut Ui, shell: &mut Shell) {
        let width = ui.available_width();
        let name = if width >= 180.0 { self.editor.project.name.clone() } else { String::new() };
        let r = ui.add(egui::Button::new((RichText::new(name).strong().size(TITLE_TEXT_SIZE), lucide(LUCIDE_CHEVRONS_UP_DOWN, 13.0).color(MUTED))).frame(false).truncate())
            .on_hover_text(&self.editor.project.name);
        egui::Popup::menu(&r).show(|ui| {
            ui.set_min_width(200.0);
            // FlutterFlow's project menu (captures 22/11, barre-haut/01-menu-projet): its entries first, then FullApp's
            // own (rename, history, download…) under a separator. Where FlutterFlow writes its name, FullApp writes
            // « FullApp » (doc/parite_methode.md).
            let project_id = format!("{}-{:06x}", self.editor.project.name.to_lowercase().replace(' ', "-"),
                self.editor.project.pages.iter().map(|p| p.id).fold(0u64, |a, b| a.wrapping_mul(31).wrapping_add(b)) & 0xffffff);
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
                self.dialogs.rename_project = Some(self.editor.project.name.clone());
            }
            if ui.button("⚙  Project settings").clicked() {
                self.editor.left = LeftTab::Settings;
            }
            if ui.button("Version history").clicked() {
                if self.editor.path.is_none() { self.editor.save(); }
                self.versions.open = true;
                ui.close();
            }
            if ui.button("⬇  Download code…").clicked() {
                self.download_code();
            }
            if ui.add_enabled(self.editor.page().is_some() && !self.page_capture.busy(), egui::Button::new("Send page to Screen…")).clicked() {
                self.page_capture.open(
                    self.canvas.current_device(), self.canvas.landscape, self.canvas.safe_area, self.canvas.dark,
                    crate::localization::shown_language(&self.editor.project),
                );
                ui.close();
            }
            if ui.button("Send theme to Design").clicked() {
                let (theme, warnings) = crate::import::design::theme_for_design(&self.editor.project.theme);
                shell.request(Request::Send {
                    to: ModuleId::Design,
                    message: fullapp_module::ModuleMessage::ApplyTheme(theme),
                });
                self.design_import_warnings = warnings;
                ui.close();
            }
            // round13/home/project-menu.png: "Light Mode  ⌘⇧D" ("Dark Mode" while light).
            if ui.button(format!("{}    ⌘⇧D", if self.dashboard.light { "☾  Dark Mode" } else { "☀  Light Mode" })).clicked() {
                self.dashboard.light = !self.dashboard.light;
                ui.close();
            }
            fullapp_platform::native_window::appearance_menu(ui);
            ui.separator();
            if ui.button("+  New page").clicked() {
                self.editor.new_page = Some(NewPageDialog { name: String::new(), template: 0, component: false, description: String::new(), templates: true, item: None });
            }
        });
        if width >= 310.0 {
            let can_undo = self.editor.project.can_undo();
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
                if self.editor.project.can_redo() {
                    if ui.button("Redo").clicked() { shell.request(Request::Redo); ui.close(); }
                }
            });
            if ui.add_enabled(self.editor.project.can_redo(), egui::Button::new(chrome_icon("redo_outlined", 17.0)).frame(false)).on_hover_text("Redo (⇧⌘Z)").clicked() {
                shell.request(Request::Redo);
            }
        }
        if width >= 450.0 {
            let label = match self.editor.editing {
                Editing::Page(_) => self.editor.editing_name(),
                Editing::Component(_) => format!("◇ {}", self.editor.editing_name()),
            };
            ui.add(egui::Label::new(RichText::new(label).color(TEXT).size(TITLE_TEXT_SIZE)).truncate());
            if let Some(pg) = self.editor.page() {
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
                crate::render::nav_icons::glyph("search_outlined"), crate::render::nav_icons::font(15.0), MUTED);
            p.text(rect.left_center() + vec2(33.0, 0.0), egui::Align2::LEFT_CENTER,
                "Search or run a command…", FontId::proportional(TITLE_TEXT_SIZE), MUTED);
            p.text(rect.right_center() - vec2(12.0, 0.0), egui::Align2::RIGHT_CENTER, "⌘K", FontId::proportional(TITLE_TEXT_SIZE), MUTED);
            resp.clicked()
        } else {
            ui.add(egui::Button::new(chrome_icon("search_outlined", 17.0)).frame(false))
                .on_hover_text("Search or run a command (⌘K)").clicked()
        };
        if search_clicked {
            self.dialogs.command_open = true;
            self.dialogs.command_query.clear();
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

    pub fn build_toolbar_right(&mut self, ui: &mut Ui) {
        ui.add_space(10.0);
        // Purple split button: the bolt starts Test Mode; the chevron opens the Test, Run & Publish menu.
        ui.spacing_mut().item_spacing.x = 0.0;
        let running = self.local.running_count();
        let test_active = self.preview.running.is_some() && self.preview.kind == PreviewKind::Test;
        let chevron = egui::Button::new(lucide(LUCIDE_CHEVRON_DOWN, 16.0).color(Color32::WHITE)).fill(ACCENT)
            .corner_radius(CornerRadius { nw: 0, sw: 0, ne: 8, se: 8 }).min_size(vec2(30.0, 30.0));
        let chevron = ui.add(chevron).on_hover_text("Test, Run & Publish");
        if chevron.clicked() { self.test_mode.run_more_open = false; }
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
        let web = crate::core::project_setting::platform::WEB.on_or(&self.editor.project, true);
        if !self.local.detected {
            self.local.refresh_detection();
        }
        let devices = self.local.devices.clone();
        let (local_status, local_color) = crate::run::localrun::status_line(&self.local);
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
        let menu_subtitle = if self.test_mode.new_mode { "Faster sandbox-based test runs." } else { "Currently using the legacy test mode." };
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
                crate::run::localrun::auto_probe_devices(&mut self.local, ui.ctx());
                ui.set_min_width(row_w);
                ui.set_max_width(row_w);
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Test, Run & Publish").font(fullapp_ui::product_sans(15.4)).color(TEXT));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::new(RichText::new("Test").color(Color32::WHITE).size(13.0)).fill(ACCENT)
                            .corner_radius(6).min_size(vec2(58.0, 29.0))).clicked() {
                            if self.test_mode.new_mode { self.open_test_mode(); } else { self.start_preview(); }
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
                            self.test_mode.new_mode = !self.test_mode.new_mode;
                        }
                        ui.add_space(6.0);
                        shifted_up(ui, 2.5, |ui| {
                            if ui.add(egui::Label::new(RichText::new(menu_subtitle).size(12.0).color(MUTED)).sense(egui::Sense::click())).clicked() {
                                self.test_mode.new_mode = !self.test_mode.new_mode;
                            }
                        });
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_space(4.0);
                        fullapp_ui::control::toggle(ui, &mut self.test_mode.new_mode, "Use new test mode");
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
                        if more.clicked() { self.test_mode.run_more_open = !self.test_mode.run_more_open; }
                        if self.test_mode.run_more_open {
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
                                                if let Err(e) = fullapp_platform::open_with::open_folder(&self.local.project_dir()) { self.editor.toast(e); }
                                                self.test_mode.run_more_open = false;
                                                ui.close();
                                            }
                                            if item(ui, "code", "Open in VS Code") {
                                                if let Err(e) = fullapp_platform::open_with::open_in_ide("Visual Studio Code", &self.local.project_dir()) { self.editor.toast(e); }
                                                self.test_mode.run_more_open = false;
                                                ui.close();
                                            }
                                            if item(ui, "build", "Open in Xcode") {
                                                crate::run::localrun::open_in_xcode(&self.local.project_dir(), false);
                                                self.test_mode.run_more_open = false;
                                                ui.close();
                                            }
                                            ui.add_space(5.0);
                                            rule(ui);
                                            ui.add_space(5.0);
                                            header(ui, "Devices");
                                            if ui.add_sized([193.0, 33.0], egui::Button::new(RichText::new("Start iOS Simulator").size(13.0).color(TEXT)).frame(false)).clicked() {
                                                if sim_sdk.is_empty() { self.editor.toast(crate::run::localrun::NO_SIMULATOR); }
                                                else { crate::run::localrun::start_ios_simulator(&self.local.sim_task, ui.ctx(), sim_sdk.clone()); }
                                                self.test_mode.run_more_open = false;
                                                ui.close();
                                            }
                                            if ui.add_sized([193.0, 33.0], egui::Button::new(RichText::new("Start Android Emulator").size(13.0).color(TEXT)).frame(false)).clicked() {
                                                crate::run::localrun::list_android_emulators(&self.local.emulators_task, ui.ctx());
                                                self.editor.toast("Listing Android emulators…");
                                                self.test_mode.run_more_open = false;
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
                                                self.test_mode.run_more_open = false;
                                                ui.close();
                                            }
                                        });
                                });
                            let pointer = ui.ctx().pointer_interact_pos();
                            let inside = pointer.is_some_and(|p| area.response.rect.contains(p));
                            if (ui.ctx().input(|i| i.pointer.any_click()) && !inside && !more.contains_pointer())
                                || ui.ctx().input(|i| i.key_pressed(egui::Key::Escape)) {
                                self.test_mode.run_more_open = false;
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
                            crate::run::localrun::restart_all(&mut self.local, &mut self.editor, ui.ctx());
                        }
                        if icon(ui, "bolt", "Hot reload") {
                            crate::run::localrun::hot_reload_all(&mut self.local, &mut self.editor, ui.ctx());
                        }
                        if icon(ui, "play_arrow", "Run the selected devices") {
                            crate::run::localrun::run_selected(&mut self.local, &mut self.editor, ui.ctx());
                            ui.close();
                        }
                    });
                });
                ui.add_space(13.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Devices").size(12.0).color(MUTED));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::new(chrome_icon("refresh", 15.0).color(MUTED)).frame(false)).on_hover_text("Refresh devices").clicked() {
                            crate::run::localrun::refresh_devices(&mut self.local, ui.ctx());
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
                            crate::render::nav_icons::glyph("warning").to_string(), crate::render::nav_icons::font(14.0), YELLOW);
                    }
                    let check = egui::Rect::from_center_size(egui::pos2(check_x + 8.0, cy), vec2(16.0, 16.0));
                    ui.painter().rect(check, 3,
                        if on { ACCENT } else { Color32::TRANSPARENT },
                        Stroke::new(1.0, if on { ACCENT } else { Color32::from_rgb(0x4a, 0x4f, 0x57) }), egui::StrokeKind::Inside);
                    if on {
                        ui.painter().text(check.center(), egui::Align2::CENTER_CENTER,
                            crate::render::nav_icons::glyph("check").to_string(), crate::render::nav_icons::font(11.0), Color32::WHITE);
                    }
                    let (glyph, font) = match d.platform.split('-').next().unwrap_or("") {
                        "darwin" | "macos" => (Some(crate::render::nav_icons::glyph("laptop_mac").to_string()), crate::render::nav_icons::font(15.0)),
                        "web" | "chrome" => (Some(crate::render::nav_icons::glyph("public").to_string()), crate::render::nav_icons::font(15.0)),
                        "android" => (Some('\u{f17b}'.to_string()), FontId::new(15.0, egui::FontFamily::Name("font-awesome-brands".into()))),
                        // The original's unavailable iPhone has no device icon, only its warning and checkbox.
                        "ios" => (None, crate::render::nav_icons::font(15.0)),
                        _ => (Some(crate::render::nav_icons::glyph("devices").to_string()), crate::render::nav_icons::font(15.0)),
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
                    crate::render::nav_icons::glyph("play_arrow").to_string(), crate::render::nav_icons::font(15.0), MUTED);
                ui.painter().text(egui::pos2(ios.0.left() + 30.0, ios.0.center().y), egui::Align2::LEFT_CENTER,
                    "\u{f179}".to_string(), FontId::new(15.0, egui::FontFamily::Name("font-awesome-brands".into())), TEXT);
                ui.painter().text(egui::pos2(ios.0.left() + 53.0, ios.0.center().y), egui::Align2::LEFT_CENTER,
                    "Start iOS Simulator", FontId::proportional(13.0), TEXT);
                if ios.1.clicked() {
                    if sim_sdk.is_empty() { self.editor.toast(crate::run::localrun::NO_SIMULATOR); }
                    else { crate::run::localrun::start_ios_simulator(&self.local.sim_task, ui.ctx(), sim_sdk.clone()); }
                }
                let android = ui.allocate_exact_size(vec2(row_w, 35.0), egui::Sense::click());
                if android.1.hovered() { ui.painter().rect_filled(android.0, 4, PANEL2); }
                ui.painter().text(egui::pos2(android.0.left() + 3.0, android.0.center().y), egui::Align2::LEFT_CENTER,
                    crate::render::nav_icons::glyph("play_arrow").to_string(), crate::render::nav_icons::font(15.0), MUTED);
                ui.painter().text(egui::pos2(android.0.left() + 30.0, android.0.center().y), egui::Align2::LEFT_CENTER,
                    "\u{f17b}".to_string(), FontId::new(15.0, egui::FontFamily::Name("font-awesome-brands".into())), TEXT);
                ui.painter().text(egui::pos2(android.0.left() + 53.0, android.0.center().y), egui::Align2::LEFT_CENTER,
                    "Start Android Emulator", FontId::proportional(13.0), TEXT);
                ui.painter().text(egui::pos2(android.0.right() - 4.0, android.0.center().y), egui::Align2::RIGHT_CENTER,
                    crate::render::nav_icons::glyph("expand_more").to_string(), crate::render::nav_icons::font(14.0), MUTED);
                egui::Popup::menu(&android.1).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
                    ui.set_min_width(250.0);
                    let avds = crate::run::localrun::parse_emulators(&emulator_lines);
                    if avds.is_empty() {
                        ui.label(RichText::new(if emulator_busy { "Listing emulators…" } else { "No Android emulators found. Create one in Android Studio." }).size(11.5).color(MUTED));
                        if ui.button("Refresh emulators").clicked() {
                            crate::run::localrun::list_android_emulators(&self.local.emulators_task, ui.ctx());
                        }
                    } else {
                        for (id, name) in avds {
                            if ui.button(name).clicked() {
                                crate::run::localrun::start_android_emulator(&self.local.sim_task, ui.ctx(), id);
                                ui.close();
                            }
                        }
                    }
                });
                if emulator_lines.is_empty() && !emulator_busy {
                    // First open: ask the Android SDK for its AVDs; the next frame fills the submenu.
                    crate::run::localrun::list_android_emulators(&self.local.emulators_task, ui.ctx());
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
                            self.editor.left = LeftTab::Settings;
                            self.schema.settings_sel = crate::setting::SECTIONS.iter().position(|s| s.name == if web { "Web Deployment" } else { "Platforms" }).unwrap_or(0);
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
                    fullapp_ui::control::hover_tip_at(ui, &info,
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
            crate::run::localrun::top_bar_controls(&mut self.local, &mut self.editor, ui);
            ui.add_space(4.0);
        }
        // _PreviewProjectButtonState::build 0x14a0784: Lucide eye at size 19;
        // without a valid project (blocking errors, 0x18e4808) it is disabled.
        let blocking = self.editor.issues().iter().any(|issue| issue.0 == 2);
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
        // refactor view (crate::editor::refactor).
        let dev = ui.add(egui::Button::new(lucide(LUCIDE_CODE, 18.0).color(TEXT)).frame(false)).on_hover_text("Developer Menu");
        // round14/developer-menu.png: View Code, Connect GitHub Repo, Download Code, Open in
        // VS Code, Refactor Project (BETA), Download Project YAMLs, Download APK, then the
        // FlutterFlow CLI command (account-bound items are shown disabled here).
        egui::Popup::menu(&dev).show(|ui| {
            ui.set_min_width(240.0);
            if ui.button("View Code").clicked() {
                self.dialogs.code_open = true;
                self.dialogs.code_file = 0;
                ui.close();
            }
            if ui.button("Connect GitHub Repo").clicked() {
                self.editor.left = LeftTab::Settings;
                self.schema.settings_sel = crate::setting::SECTIONS.iter().position(|s| s.name == "GitHub").unwrap_or(0);
                ui.close();
            }
            if ui.button("Download Code").clicked() {
                self.download_code();
                ui.close();
            }
            if ui.button("Open in VS Code").clicked() {
                self.editor.open_in_vscode();
                ui.close();
            }
            if ui.button(RichText::new("Refactor Project  BETA")).clicked() {
                ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("create-commit"), String::new()));
                ui.close();
            }
            // "Project YAMLs": view, validate and edit the YAML files (yaml_edit.rs).
            if ui.button("Project YAMLs").clicked() {
                crate::editor::data::yaml_edit::open(ui.ctx());
                ui.close();
            }
            if ui.button("Download Project YAMLs").clicked() {
                self.editor.download_yamls();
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
                self.editor.toast("Export to Designer requires the FlutterFlow Designer app.");
                ui.close();
            }
            if ui.button("Paste from Designer").clicked() {
                self.editor.toast("Paste from Designer requires the FlutterFlow Designer app.");
                ui.close();
            }
        });
        self.create_commit_dialog(ui.ctx());
        crate::editor::data::yaml_edit::window(self, ui.ctx());
        crate::editor::refactor::window(self, ui.ctx());
    }

    /// Refactor Project starts with "Create Commit" on the branch (round14/refactor.png): a commit
    /// message and Commit, which keeps a version of the project with that message; then the refactor
    /// session starts ("Starting refactor session...", crate::editor::refactor).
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
            if self.editor.path.is_none() { self.editor.save(); }
            let result = self.editor.path.clone().map(|path| crate::editor::versions::capture(&path, &self.editor.project, message.trim(), false));
            match result {
                Some(Ok(())) => {
                    self.editor.toast(format!("Committed: {}", message.trim()));
                    crate::editor::refactor::open(ctx);
                }
                Some(Err(e)) => self.editor.toast(format!("Couldn't commit: {e}")),
                None => self.editor.toast("Save the project first"),
            }
            close = true;
        }
        if close { ctx.data_mut(|d| d.remove::<String>(id)); } else { ctx.data_mut(|d| d.insert_temp(id, message)); }
    }

    pub fn download_code(&mut self) {
        // With project errors the original asks first ("Download code?", "Download anyway").
        let errors = self.editor.issues().iter().filter(|i| i.0 == 2).count();
        if errors > 0 {
            self.dialogs.download_warning = Some(errors);
            return;
        }
        self.download_code_now();
    }

    pub fn download_code_now(&mut self) {
        if let Some(dir) = crate::studio::file_dialog::FileDialog::new().set_title("Choose where to save the Flutter project").pick_folder() {
            let dir = dir.join(&self.editor.project.package_name);
            match crate::export::codegen::export(&self.editor.project, &dir) {
                // App Details › Run "dart fix": the downloaded code gets `dart fix --apply` (Flutter's SDK found).
                Ok(n) if crate::core::project_setting::download::DART_FIX.on(&self.editor.project) => {
                    let sdk = crate::editor::code::check::sdk(self.local.chosen_sdk().as_ref().map(|s| s.path.as_path()));
                    match crate::setting::general::app_details::dart_fix(sdk.as_deref(), &dir) {
                        Ok(()) => self.editor.toast(format!("Saved {n} files to {} (dart fix applied)", dir.display())),
                        Err(e) => self.editor.toast(format!("Saved {n} files to {}; dart fix didn't run: {e}", dir.display())),
                    }
                }
                Ok(n) => self.editor.toast(format!("Saved {n} files to {}", dir.display())),
                Err(e) => self.editor.toast(format!("Couldn't save the code: {e}")),
            }
        }
    }

    fn status_bar(&mut self, ui: &mut Ui) {
        // `issues` and the file and line of an error of Dart's analyzer in the custom code (`code_check`).
        let diagnostics = self.editor.project.diagnostics();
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
                if self.editor.path.is_none() { self.editor.save(); }
                self.versions.open = true;
            }
            ui.add_space(6.0);
            // The environments of Settings › Dev Environments, the active one checked (crate::editor::bottom_bar).
            crate::editor::bottom_bar::environment(&mut self.schema, &mut self.editor, ui);
            ui.add_space(6.0);
            if item(ui, LUCIDE_TERMINAL, "Logs", MUTED).clicked() {
                self.dialogs.logs = !self.dialogs.logs;
            }
            ui.add_space(6.0);
            // SyncIndicator::build 0x272e6c4: label, tooltip and icon by SyncStatus.
            use crate::render::status_rules::{AnalysisIcon, AnalysisStatus, SyncStatus};
            let sync = if self.editor.dirty_at.is_some() { SyncStatus::Pending } else { self.editor.sync_status };
            let color = if sync == SyncStatus::TimedOut { YELLOW } else { MUTED };
            let response = match sync.icon() {
                Some(glyph) => item(ui, glyph, sync.label(), color),
                None => ui.horizontal(|ui| { ui.add(egui::Spinner::new().size(12.0).color(MUTED)); ui.label(RichText::new(sync.label()).size(12.5).color(MUTED)) }).inner,
            };
            response.on_hover_text(sync.tooltip());
            ui.add_space(6.0);
            // _analyzerLabel 0x270b320 / toStatusWidget 0x1cd3d20: the state of the custom code's check by Dart's
            // analyzer (crate::editor::code::check), or the code export running.
            let check = self.code_check.state();
            let analysis = match &check {
                _ if self.local.export_task.lock().unwrap().running => AnalysisStatus::ProjectGenerating,
                crate::editor::code::check::State::Running => AnalysisStatus::ProjectGenerating,
                crate::editor::code::check::State::NoSdk => AnalysisStatus::NotSupported,
                crate::editor::code::check::State::Failed(e) if e.starts_with("flutter pub get") => AnalysisStatus::PubGetFailed,
                crate::editor::code::check::State::Failed(_) => AnalysisStatus::AnalyzerInitializationFailed,
                _ => AnalysisStatus::Ready,
            };
            let analysis_tip = match &check {
                crate::editor::code::check::State::NoSdk => crate::editor::code::check::NO_SDK_NOTE.to_string(),
                crate::editor::code::check::State::Failed(e) => e.clone(),
                crate::editor::code::check::State::Done { errors, seconds, skipped } => format!("Custom code checked{}: {errors} error{}{}",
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
                        let [r8, g, b] = crate::render::status_rules::WARNING_COLOR;
                        ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, LUCIDE_CIRCLE_ALERT.to_string(), FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), Color32::from_rgb(r8, g, b));
                    }
                }
                ui.label(RichText::new(analysis.label()).size(12.5).color(MUTED)).on_hover_text(&analysis_tip);
            });
            if ui.add(egui::Label::new(lucide(LUCIDE_ROTATE_CW, 14.0).color(MUTED)).sense(egui::Sense::click())).on_hover_text(crate::render::status_rules::REFRESH_ANALYZER).clicked() {
                crate::editor::code::check::request_for_app(&mut self.local, &mut self.code_check, &mut self.editor, true, Some(ui.ctx().clone()));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(8.0);
                item(ui, LUCIDE_HEADPHONES, "Help", MUTED);
                ui.add_space(6.0);
                // « No issues » or the warnings and errors, the suggestions, and their panels (crate::editor::bottom_bar).
                crate::editor::bottom_bar::issues(&mut self.schema, &mut self.editor, ui, &diagnostics);
                ui.add_space(6.0);
                item(ui, LUCIDE_MESSAGE_SQUARE, "Comments", MUTED);
                let _ = small;
            });
        });
    }

    fn toasts_ui(&mut self, ctx: &egui::Context) {
        let t = self.editor.time;
        self.editor.toasts.retain(|x| x.1 > t);
        // FlutterFlow's toasts (widgets/flutterflow/11-verticaldivider/00, 07-listview/05): 360 wide at the window's
        // bottom right, 17 from its edge and 43 from its bottom, stacked upwards. A refusal (`toast_error`): a red ⓘ and
        // its line; « Change undone »: an orange ⚠, the title, the body and « Layout docs »; another: its lines.
        let screen = ctx.content_rect();
        let mut bottom = screen.bottom() - 43.0;
        let mut closed = None;
        for (i, (msg, _)) in self.editor.toasts.iter().enumerate().rev() {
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
                ui.painter().rect(r, 8, fullapp_ui::control::PANEL, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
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
        if let Some(i) = closed { self.editor.toasts.remove(i); }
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
                // Not a capture of fullapp_ui::backdrop (the window behind a modal).
                egui::Event::Screenshot { image, user_data, .. } if user_data.data.as_ref().is_none_or(|d| !d.is::<fullapp_ui::backdrop::Tag>()) => Some(image.clone()),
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
            match crate::action::code_expr::of_key(key) {
                // A code expression (crate::action::code_expr), computed with the variables' values.
                Some(source) => out.push_str(&crate::action::code_expr::parse(source).ok().and_then(|e| crate::action::code_expr::eval(&e, vars)).unwrap_or_default()),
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
    let text = crate::core::model::project_to_json(p);
    crate::editor::versions::before_save(path, p)?;
    fullapp_store::atomic_write(path, text.as_bytes())
}

pub struct Build<'a>(pub &'a mut FlowApp);

impl Module for Build<'_> {
    fn toolbar(&mut self, ui: &mut Ui, shell: &mut Shell) {
        self.0.build_toolbar(ui, shell);
    }

    fn ui(&mut self, ctx: &egui::Context, _shell: &mut Shell) {
        self.0.draw_build(ctx);
    }

    fn undo(&mut self) { self.0.editor.do_undo(); }
    fn redo(&mut self) { self.0.editor.do_redo(); }
    fn dirty(&self) -> bool { self.0.editor.dirty_at.is_some() }
    fn save(&mut self, _dirs: &ProjectDirs) -> ModuleResult { self.0.editor.write_project() }

    fn receive(&mut self, message: fullapp_module::ModuleMessage, shell: &mut Shell) -> ModuleResult {
        let fullapp_module::ModuleMessage::ImportDesign(transfer) = message else {
            return Err("Build expects a Design frame.".into());
        };
        let design: fullapp_module::design::model::Design = serde_json::from_str(&transfer.document).map_err(|error| error.to_string())?;
        let (page, theme, warnings) = crate::import::design::convert(&self.0.editor.project, &design, transfer.frame, &transfer.sizes)?;
        let Some(source) = design.frames.iter().find(|source| source.id == transfer.frame) else {
            return Err("The Design frame no longer exists.".into());
        };
        let app = &mut self.0;
        app.editor.editing = Editing::Page(page.id);
        app.editor.selected = None;
        app.canvas.custom_device = Some([source.w, source.h]);
        app.canvas.landscape = false;
        app.canvas.zoom = None;
        app.editor.project.step(|p| {
            crate::core::project_setting::design::reference_size(page.id).set(p, format!("{},{}", source.w, source.h));
            p.pages.push(page);
            p.theme = theme;
        });
        app.editor.dirty_at = Some(app.editor.time);
        app.design_import_warnings = warnings;
        app.editor.toast("Design added as an editable Build page.");
        shell.request(Request::Activate(ModuleId::Build));
        Ok(())
    }

    fn close(&mut self) {
        self.0.preview.running = None;
        self.0.dart_preview.stop();
        self.0.page_capture = Default::default();
        self.0.agent_preferences = None;
        self.0.design_import_warnings.clear();
    }
}

impl FlowApp {
    pub fn flush_build(&mut self, force_build_save: bool, others_dirty: bool) -> ModuleResult {
        let dirs = ProjectDirs::from_path(self.editor.path.as_deref());
        let mut build = Build(self);
        if force_build_save || build.dirty() || (dirs.is_none() && others_dirty) {
            if let Some(dirs) = &dirs {
                build.save(dirs)?;
            } else {
                build.0.editor.write_project()?;
            }
        }
        self.palette.follow(self.editor.path.as_deref());
        Ok(())
    }

    pub fn flush_project(&mut self, force_build_save: bool) -> ModuleResult {
        if self.editor.no_save {
            return Ok(());
        }
        let others = self.companions.as_ref().is_some_and(|c| c.borrow().dirty());
        self.flush_build(force_build_save, others)?;
        if let (Some(dirs), Some(companions)) = (ProjectDirs::from_path(self.editor.path.as_deref()), &self.companions) {
            companions.borrow_mut().save(&dirs)?;
        }
        Ok(())
    }

    pub fn close_project(&mut self, force_build_save: bool) -> bool {
        if let Err(error) = self.flush_project(force_build_save) {
            self.editor.toast(error);
            return false;
        }
        Build(self).close();
        if let Some(companions) = &self.companions {
            companions.borrow_mut().close();
        }
        self.view = View::Dashboard;
        true
    }

    pub fn project_path(&self) -> Option<&std::path::Path> {
        self.editor.path.as_deref().filter(|_| !self.editor.no_save)
    }

    pub fn dispatch_shell(&mut self, ctx: &egui::Context, shell: &mut Shell) {
        for request in self.outbox.drain(..) {
            shell.request(request);
        }
        while let Some(request) = shell.pop() {
            if self.view != View::Editor {
                continue;
            }
            let result = match request {
                Request::Activate(ModuleId::Build) => Ok(()),
                Request::Send { to: ModuleId::Build, message } => Build(self).receive(message, shell),
                Request::Activate(id) | Request::Send { to: id, .. } => Err(format!("{id:?} is not open beside Build.")),
                Request::Preferences(id) => {
                    self.agent_preferences = Some(id);
                    ctx.request_repaint();
                    Ok(())
                }
                Request::Dashboard => {
                    if self.close_project(true) && !self.editor.no_save {
                        self.reload_projects();
                    }
                    ctx.request_repaint();
                    Ok(())
                }
                Request::Undo => {
                    Build(self).undo();
                    Ok(())
                }
                Request::Redo => {
                    Build(self).redo();
                    Ok(())
                }
                Request::Save => self.flush_project(true),
            };
            if let Err(error) = result {
                self.editor.toast(error);
                ctx.request_repaint();
            }
        }
    }

    pub fn begin_frame(&mut self, ctx: &egui::Context) -> bool {
        crate::editor::property::icon_picker::register_project_fonts(ctx, &self.editor.project);
        self.editor.time = ctx.input(|i| i.time);
        if self.test_live.is_some() {
            self.run_preview_actions(ctx);
            crate::localization::set_running_language(self.preview.running.as_ref().and_then(|pv| pv.language.clone()));
            crate::marketplace::test_live::draw(self, ctx);
            self.toasts_ui(ctx);
            return false;
        }
        self.editor.project.frame(true);
        true
    }

    pub fn creating(&self) -> bool {
        self.home_ai.creation.as_ref().is_some_and(|creation| creation.visible)
    }

    pub fn after_input(&mut self, ctx: &egui::Context) {
        crate::localization::set_running_language(self.preview.running.as_ref().and_then(|pv| pv.language.clone()));
        let imported = crate::ai::builder::apply_pending(&mut self.local, &mut self.ai, &mut self.code_check, &mut self.editor);
        if let Some(creation) = &mut self.home_ai.creation { creation.imported |= imported; }
        if imported && self.view == View::Dashboard && !self.editor.no_save {
            if self.editor.save() { self.reload_projects(); }
            else { self.editor.dirty_at = Some(self.editor.time); }
        }
    }

    pub fn dashboard_ui(&mut self, ctx: &egui::Context) {
        crate::studio::dialogs::dashboard(self, ctx);
    }

    pub fn overlays(&mut self, ctx: &egui::Context, build: bool) {
        crate::studio::dialogs::new_project(self, ctx);
        if build {
            crate::studio::dialogs::code_rewrites(self, ctx);
            crate::run::dart_preview::window(&mut self.local, &mut self.dart_preview, &mut self.editor, ctx);
            crate::editor::canvas::finish_capture(&mut self.canvas, &mut self.editor, ctx);
        }
        crate::ai::home::progress::show(self, ctx);
    }

    pub fn end_frame(&mut self, ctx: &egui::Context) {
        self.track_changes(ctx);
        if let Some(result) = self.page_capture.result() {
            match result {
                Ok(capture) => self.outbox.push(Request::Send {
                    to: ModuleId::Screen,
                    message: fullapp_module::ModuleMessage::Screenshot(capture),
                }),
                Err(error) => self.editor.toast(error),
            }
        }
    }

    pub fn finish_frame(&mut self, ctx: &egui::Context, build: bool) {
        self.editor.project.frame(false);
        self.toasts_ui(ctx);
        crate::run::localrun::tick(&mut self.local, &mut self.editor, ctx);
        self.handle_screenshot(ctx);
        if (self.preview.running.is_some() && build) || self.editor.dirty_at.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(30));
        }
    }

    pub fn title_bar(&mut self, ui: &mut Ui, build: bool, studios: impl FnOnce(&mut Self, &mut Ui)) {
        let mut bounds = ui.max_rect();
        if build {
            let mut right = fullapp_ui::chrome::toolbar_row(ui, bounds, true, "build_tools");
            self.build_toolbar_right(&mut right);
            bounds.max.x = right.min_rect().left();
        }
        let mut row = fullapp_ui::chrome::toolbar_row(ui, bounds, false, "modules");
        studios(self, &mut row);
    }

    pub fn draw_ui(&mut self, ctx: &egui::Context) {
        if !self.begin_frame(ctx) {
            return;
        }
        let mut shell = Shell::new(self.dashboard.light);
        if !self.creating() {
            if self.view == View::Editor {
                self.dispatch_shell(ctx, &mut shell);
            }
            self.shortcuts(ctx);
        }
        self.run_preview_actions(ctx);
        self.after_input(ctx);
        fullapp_ui::chrome::sync_studio_visuals(ctx, false);
        match self.view {
            View::Dashboard => self.dashboard_ui(ctx),
            View::Editor => {
                fullapp_ui::chrome::title_bar(ctx, BG, false, |ui| {
                    self.title_bar(ui, true, |app, row| Build(app).toolbar(row, &mut shell));
                });
                Build(self).ui(ctx, &mut shell);
            }
        }
        self.overlays(ctx, true);
        self.draw_agent_preferences(ctx);
        self.end_frame(ctx);
        self.dispatch_shell(ctx, &mut shell);
        self.finish_frame(ctx, true);
    }

    pub fn handle_window_close(&mut self, ctx: &egui::Context) {
        if ctx.input(|input| input.viewport().close_requested()) {
            let editing = self.view == View::Editor;
            if (editing || self.editor.dirty_at.is_some()) && !self.close_project(editing) {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                ctx.request_repaint();
            }
        }
    }

    pub fn agents_panel(&mut self, ui: &mut Ui) {
        crate::ai::builder::agents_panel(&mut self.local, &mut self.ai, &mut self.editor, ui);
    }

    fn draw_agent_preferences(&mut self, ctx: &egui::Context) {
        let Some(studio) = self.agent_preferences else { return };
        let response = egui::Modal::new(egui::Id::new("fullapp-agent-preferences")).show(ctx, |ui| {
            ui.set_width(520.0);
            ui.heading("Agents and API keys");
            ui.separator();
            egui::ScrollArea::vertical().id_salt(studio as u8)
                .max_height((ctx.content_rect().height() - 190.0).max(250.0))
                .show(ui, |ui| self.agents_panel(ui));
            ui.separator();
            ui.button("Done").clicked()
        });
        self.agent_preferences = (!response.inner && !response.should_close()).then_some(studio);
    }

    pub fn before_frame(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        if !self.editor.no_save { crate::render::media::set_project_file(self.editor.path.as_deref()); }
        if self.screenshot.is_none() {
            if let Some(storage) = frame.storage_mut() { self.sync_palette_view(storage); }
        }
        fullapp_platform::sound::update(ctx);
        fullapp_platform::native_window::update(frame, ctx, matches!(self.view, View::Editor | View::Dashboard));
        ctx.data_mut(|d| d.remove::<egui::Rect>(egui::Id::new(crate::studio::light_editor::KEEP_RECT)));
    }

    pub fn after_frame(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame, build: bool) {
        if self.dashboard.light && self.view != View::Dashboard && build {
            let keep = ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new(crate::studio::light_editor::KEEP_RECT)));
            crate::studio::light_editor::apply(ctx, keep);
        }
        crate::studio::desktop_theme::apply(frame, ctx, self.dashboard.light);
        if self.screenshot.is_none() {
            if let Some(storage) = frame.storage_mut() {
                self.ai.window_geometry.flush_changes(storage);
            }
        }
    }

    pub fn save_preferences(&mut self, storage: &mut dyn eframe::Storage) {
        if self.screenshot.is_none() {
            self.ai.window_geometry.save(storage);
            crate::studio::desktop_theme::save_light(storage, self.dashboard.light);
            self.page_overview.save(storage);
            self.palette.preferences.flush(storage);
        }
    }

    pub fn draw_build(&mut self, ctx: &egui::Context) {
        self.test_mode_sync(ctx);
        egui::TopBottomPanel::bottom("status").exact_height(28.0).frame(egui::Frame::new().fill(BG)).show(ctx, |ui| self.status_bar(ui));
        if self.preview.running.is_some() && self.preview.kind == PreviewKind::Preview {
            egui::CentralPanel::default().frame(egui::Frame::new().fill(BG)).show(ctx, |ui| crate::editor::canvas::preview(&mut self.canvas, &mut self.preview, &mut self.dart_preview, &mut self.editor, ui));
        } else {
            egui::SidePanel::left("rail").exact_width(48.0).resizable(false).show_separator_line(false).frame(egui::Frame::new().fill(BG)).show(ctx, |ui| crate::editor::left::rail(self, ui));
            // the AI Agent panel docks beside the editor, whatever page is open
            crate::ai::builder::dock(self, ctx);
            if !crate::editor::canvas::workspace::is_builder_tab(self.editor.left) {
                // a full page (API Calls, Data Schema, App Values, Storyboard...): no side panels, no canvas
                egui::CentralPanel::default().frame(egui::Frame::new().fill(BG)).show(ctx, |ui| crate::editor::canvas::workspace::page(self, ui));
            } else {
            // A custom function, action or widget narrows the explorer (orig/08-custom-items/03: its
            // edge at 373 instead of 421).
            let code_open = self.editor.file_editor.path.as_ref().is_some_and(|path| self.editor.project.custom_code.iter()
                .any(|f| !crate::editor::data::sources::is_server(f) && crate::editor::data::sources::source_path(f) == *path));
            // The File Explorer & Widget Tree column is narrower than the palette's (card 52-372 in a 1600 window).
            let explorer = self.editor.left == LeftTab::Pages && !code_open;
            // Separate views: 2 wider (card 52-374, 03-vue-separee).
            let split = explorer && crate::editor::left::explorer_separated(ctx);
            // The palette's card 2 wider than the explorer's (52-373 against 52-371, widgets/01-palette/01-palette-haut).
            let palette = matches!(self.editor.left, LeftTab::Palette | LeftTab::Components) && !code_open;
            // Theme's card is the palette's width (52-374 in the original's 1500 x 1346 captures).
            let theme = self.editor.left == LeftTab::Theme && !code_open;
            let width = if code_open { 332.0 } else if explorer { crate::editor::left::panel_width(ctx.content_rect().width()).min(crate::editor::left::EXPLORER_PANEL_WIDTH) + if split { 2.0 } else { 0.0 } }
                else if palette || theme { crate::editor::left::panel_width(ctx.content_rect().width()).min(crate::editor::left::EXPLORER_PANEL_WIDTH) + 2.0 } else { crate::editor::left::panel_width(ctx.content_rect().width()) };
            egui::SidePanel::left(if code_open { "left_code" } else if split { "left_explorer_split" } else if explorer { "left_explorer" } else if palette { "left_palette" } else if theme { "left_theme" } else { "left" }).default_width(width).width_range(260.0..=460.0).show_separator_line(false).frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin { left: 4, right: 6, top: 0, bottom: 6 })).show(ctx, |ui| {
                let bounds = ui.available_rect_before_wrap();
                let mut content = ui.new_child(egui::UiBuilder::new().id_salt("content").max_rect(bounds));
                content.set_clip_rect(bounds);
                crate::editor::left::panel(self, &mut content);
                ui.allocate_rect(bounds, egui::Sense::hover());
            });
            if crate::editor::code::file_editor::active(self) {
                egui::CentralPanel::default().frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin { left: 0, right: 8, top: 0, bottom: 6 })).show(ctx, |ui| crate::editor::code::file_editor::workspace(&mut self.local, &mut self.schema, &mut self.dart_preview, &mut self.code_check, &mut self.editor, ui));
            } else {
            egui::SidePanel::right("right").default_width(self.right_panel_width.unwrap_or(RIGHT_PANEL_WIDTH)).width_range(self.right_panel_width.map(|w| w..=w).unwrap_or(270.0..=460.0)).show_separator_line(false).frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin { left: 6, right: 10, top: 0, bottom: 6 })).show(ctx, |ui| {
                let bounds = ui.available_rect_before_wrap();
                let mut content = ui.new_child(egui::UiBuilder::new().id_salt("content").max_rect(bounds));
                content.set_clip_rect(bounds);
                crate::editor::property::panel(self, &mut content);
                ui.allocate_rect(bounds, egui::Sense::hover());
            });
            // View All Pages takes the canvas's place, the panels on both sides staying (04-vue-toutes-pages).
            if self.page_overview.open && self.editor.left == LeftTab::Pages {
                egui::CentralPanel::default().frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin { left: 0, right: 0, top: 0, bottom: 6 })).show(ctx, |ui| crate::editor::canvas::page_overview::panel(&mut self.canvas, &mut self.page_overview, &mut self.editor, ui));
            } else {
                egui::CentralPanel::default().frame(egui::Frame::new().fill(BG)).show(ctx, |ui| crate::editor::canvas::editor(&mut self.ai, &mut self.schema, &mut self.canvas, &mut self.preview, &mut self.editor, ui));
            }
            }
            }
        }
        crate::studio::dialogs::code_view(self, ctx);
        crate::studio::dialogs::download_warning(self, ctx);
        crate::studio::dialogs::command_palette(self, ctx);
        crate::studio::dialogs::new_page(&mut self.story, &mut self.editor, ctx);
        crate::editor::left::folder_dialog(self, ctx);
        crate::editor::left::explorer_dialogs(self, ctx);
        crate::editor::left::widget_picker_dialog(self, ctx);
        crate::editor::left::request_widget_dialog(ctx);
        crate::editor::left::palette::floating(&mut self.schema, &mut self.canvas, &mut self.left_panel, &mut self.palette, &mut self.editor, ctx);
        crate::editor::left::tree_add_popover(&mut self.schema, &mut self.canvas, &mut self.left_panel, &mut self.palette, &mut self.editor, ctx);
        crate::studio::dialogs::rename_project(&mut self.dialogs, &mut self.editor, ctx);
        crate::studio::dialogs::logs(&mut self.local, &mut self.dialogs, ctx);
        crate::editor::theme::editor(&mut self.schema, &mut self.editor, ctx);
        crate::editor::versions::window(&mut self.schema, &mut self.preview, &mut self.dialogs, &mut self.versions, &mut self.editor, ctx);
        crate::action::editor(&mut self.schema, &mut self.editor, ctx);
        crate::run::localrun::window(&mut self.local, &mut self.editor, ctx);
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
        let source = match self.editor.editing {
            Editing::Page(id) => self.editor.project.page(id).map(|page| (self.editor.project.get(), page)),
            Editing::Component(_) => None,
        };
        self.page_capture.ui(ctx, source, self.editor.path.clone());
    }

    pub fn on_exit(&mut self) {
        let editing = self.view == View::Editor;
        if editing || self.editor.dirty_at.is_some() {
            match self.flush_project(editing) {
                Err(error) => eprintln!("{error}"),
                Ok(()) => {
                    if let Some(companions) = &self.companions {
                        companions.borrow_mut().close();
                    }
                }
            }
        }
        self.shut_down();
    }

    pub fn shut_down(&mut self) {
        self.local.stop_all();
        self.dart_preview.stop();
        self.ai.stop();
        self.test_live = None;
    }
}

impl eframe::App for FlowApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.before_frame(ctx, frame);
        self.draw_ui(ctx);
        self.handle_window_close(ctx);
        self.after_frame(ctx, frame, true);
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.save_preferences(storage);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        FlowApp::on_exit(self);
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

pub mod desktop_theme;
pub mod dialogs;
pub mod file_dialog;
pub mod light_editor;
pub mod window;
