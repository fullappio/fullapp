use fullapp_theme::{color as hue, Role};
use fullapp_i18n::t;
pub use fullapp_build_core::studio::*;
use crate::core::model::*;
use crate::core::diagnostics::DocDiagnostics;

use crate::editor::preview::PreviewKind;
use crate::editor::canvas::screen::DEVICES;
use egui::{vec2, Align, Color32, CornerRadius, FontId, Layout, RichText, Stroke, Ui};
use fullapp_ui::chrome::TITLE_TEXT_SIZE;
use fullapp_module::{Module, ModuleId, ModuleResult, ProjectDirs, Request, Shell};
use std::collections::HashSet;
use std::path::PathBuf;

pub const RIGHT_PANEL_WIDTH: f32 = 318.0;

pub fn light_visuals(dark: &egui::Visuals) -> egui::Visuals {
    crate::editor::tone::light_visuals(dark)
}
const FLUTTER_VERSION: &str = "Flutter v3.47.8";
const MAIN_BRANCH: &str = " main ";
const WARNING_ICON: &str = "warning";
const CHECK_ICON: &str = "check";
const PLAY_ICON: &str = "play_arrow";
const EXPAND_ICON: &str = "expand_more";

fn chrome_icon(name: &str, size: f32) -> RichText {
    RichText::new(crate::render::nav_icons::glyph(name).to_string()).font(crate::render::nav_icons::font(size))
}

fn shifted_up(ui: &mut Ui, dy: f32, add: impl FnOnce(&mut Ui)) {
    let start = ui.cursor().min;
    let rect = egui::Rect::from_min_size(start - vec2(0.0, dy), vec2(ui.available_width(), 64.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(rect), add);
    ui.add_space(dy);
}

pub const LUCIDE_GIT_BRANCH: char = '\u{e0e2}';
pub const LUCIDE_TERMINAL: char = '\u{e181}';
pub const LUCIDE_CLOUD: char = '\u{e66e}';
pub const LUCIDE_CIRCLE_CHECK: char = '\u{e226}';
pub const LUCIDE_ROTATE_CW: char = '\u{e149}';
pub const LUCIDE_CIRCLE_ALERT: char = '\u{e077}';
pub const LUCIDE_TRIANGLE_ALERT: char = '\u{e193}';
pub const LUCIDE_CODE: char = '\u{e093}';
pub const LUCIDE_EXTERNAL_LINK: char = '\u{e0b9}';
pub const LUCIDE_EYE: char = '\u{e0ba}';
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
    Backend,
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
    Design,
    Screens,
    Onboarding,
    Paywall,
}

impl LeftTab {
    pub const fn key(self) -> &'static str {
        match self {
            Self::Palette => "palette",
            Self::Pages => "pages",
            Self::Search => "search",
            Self::Components => "components",
            Self::Storyboard => "storyboard",
            Self::TestMode => "test-mode",
            Self::DataTypes => "data-types",
            Self::Backend => "backend",
            Self::CloudFunctions => "cloud-functions",
            Self::CustomCode => "custom-code",
            Self::AppState => "app-state",
            Self::Media => "media",
            Self::Theme => "theme",
            Self::Settings => "settings",
            Self::ApiCalls => "api-calls",
            Self::AppEvents => "app-events",
            Self::AiAgents => "ai-agents",
            Self::TestPilot => "test-pilot",
            Self::Design => "design",
            Self::Screens => "screens",
            Self::Onboarding => "onboarding",
            Self::Paywall => "paywall",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        [
            Self::Palette, Self::Pages, Self::Search, Self::Components, Self::Storyboard, Self::TestMode, Self::DataTypes,
            Self::Backend, Self::CloudFunctions, Self::CustomCode, Self::AppState, Self::Media, Self::Theme, Self::Settings,
            Self::ApiCalls, Self::AppEvents, Self::AiAgents, Self::TestPilot, Self::Design, Self::Screens, Self::Onboarding,
            Self::Paywall,
        ].into_iter().find(|tab| tab.key() == key)
    }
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

#[derive(Clone, Debug)]
pub enum DragItem {
    New(Kind),
    Component(u64),
    CustomWidget(String),
    Move(u64),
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
    pub templates: bool,
    pub item: Option<String>,
}

pub struct ProjectEntry {
    pub path: PathBuf,
    pub project: Project,
}

pub const TOAST_ERROR: &str = "\u{1}";
pub const UNDONE_TITLE: &str = "Change undone";
pub const UNDONE_BODY: &str = "That change would have crashed the layout,\nso it was undone.";

pub struct FlowApp {
    pub editor: crate::editor::Editor,
    pub view: View,
    pub agent_preferences: Option<ModuleId>,
    pub open_preferences: bool,
    pub outbox: Vec<Request>,
    pub design: crate::design::App,
    pub screens: crate::screen::Studio,
    pub projects: Vec<ProjectEntry>,
    pub unreadable_projects: Vec<(PathBuf, String)>,
    pub canvas: crate::editor::canvas::CanvasView,
    pub preview: crate::editor::preview::PreviewState,
    pub test_mode: crate::run::dart_preview::TestMode,
    pub left_panel: crate::editor::left::LeftPanel,
    pub rail_order: crate::editor::left::rail_order::RailOrder,
    pub backend_order: crate::setting::app_setting::backend_order::BackendOrder,
    pub palette: crate::editor::left::palette::PaletteState,
    pub dialogs: crate::studio::dialogs::Dialogs,
    pub right_panel_width: Option<f32>,
    pub(crate) page_capture: crate::editor::canvas::page_capture::State,
    pub(crate) design_import_warnings: Vec<String>,
    pub screenshot: Option<(PathBuf, u32)>,
    pub offline: bool,
    pub local: crate::run::localrun::LocalRun,
    pub ai: crate::ai::builder::AiBuilder,
    last_synced_ai_config: Option<fullapp_agent::provider::AiConfig>,
    pub home_ai: crate::ai::home::HomeAi,
    pub dashboard: crate::dashboard::Dashboard,
    pub schema: crate::editor::data::schema::SchemaUi,
    pub story: crate::editor::canvas::storyboard::StoryUi,
    pub dart_preview: crate::run::dart_preview::DartPreview,
    pub test_live: Option<crate::marketplace::test_live::TestLive>,
    pub code_check: crate::editor::code::check::Checker,
    pub versions: crate::editor::versions::VersionsUi,
    pub page_overview: crate::editor::canvas::page_overview::PageOverview,
    pub layout: crate::studio::layout::WorkspaceLayout,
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
        t!("build-studio-minutes-ago", count = d / 60)
    } else if d < 86400 {
        t!("build-studio-hours-ago", count = d / 3600)
    } else {
        t!("build-studio-days-ago", count = d / 86400)
    }
}

pub fn format_relative_timestamp(elapsed_secs: u64) -> String {
    let minutes = elapsed_secs / 60;
    if minutes < 1 {
        return "just now".into();
    }
    if minutes < 60 {
        return t!("build-studio-minutes-ago-short", count = minutes);
    }
    let hours = elapsed_secs / 3600;
    if hours < 24 {
        return t!("build-studio-hours-ago-short", count = hours);
    }
    let days = elapsed_secs / 86400;
    if days < 7 {
        t!("build-studio-days-ago-short", count = days)
    } else if days < 30 {
        t!("build-studio-weeks-ago-short", count = days / 7)
    } else if days < 365 {
        t!("build-studio-months-ago-short", count = days / 30)
    } else {
        t!("build-studio-years-ago-short", count = days / 365)
    }
}

pub fn project_meta_line(updated: u64) -> String {
    let updated = if updated == 0 { now_secs() } else { updated };
    t!("build-studio-edited-by-you", when = format_relative_timestamp(now_secs().saturating_sub(updated)))
}

pub fn prepare_opened(p: &mut Project) {
    crate::widget::upgrade_project(p);
    crate::setting::integration::upgrade(p);
}

impl FlowApp {
    pub fn new(cc: &eframe::CreationContext, screenshot: Option<PathBuf>, start_preview: bool, args: &crate::cli::Args) -> Self {
        let launch = match screenshot {
            Some(path) => Launch::Scene { screenshot: Some(path) },
            None if args.value("--flow-widget").is_some() => Launch::Scene { screenshot: None },
            None => {
                fullapp_store::preference::configure_preferences(crate::brand::data_dir().join("studio-preferences.json"));
                Launch::Projects
            }
        };
        let mut app = Self::launched(&cc.egui_ctx, launch, start_preview, args);
        if app.screenshot.is_none() && !cfg!(test) {
            app.ai.load_config();
        }
        app.sync_ai_config();
        if app.screenshot.is_none() {
            if let Some(storage) = cc.storage {
                app.ai.window_geometry = crate::ai::window::Geometry::load(storage);
                app.dashboard.light = crate::studio::desktop_theme::load_light(storage);
                app.page_overview.load(storage);
                app.rail_order.restore(&*storage);
                app.backend_order.restore(&*storage);
                app.palette.list = app.palette.preferences.restore(storage, app.editor.path.as_deref());
            }
        }
        if args.has("--agent-window") {
            app.ai.open = true;
            app.ai.window = true;
        }
        if app.screenshot.is_none() && app.test_live.is_none() && !args.has("--agent-window") && !args.has("--open-dart-preview") && args.value("--flow-widget").is_none() {
            app.dashboard.account.launch(&crate::brand::data_dir(), &cc.egui_ctx);
        }
        if let Some(web) = args.value("--open-dart-preview") {
            if let Err(error) = app.dart_preview.open_compiled(std::path::Path::new(web)) { app.editor.toast(error); }
        }
        app
    }

    pub fn scene(ctx: &egui::Context, args: &crate::cli::Args) -> Self {
        let mut app = Self::launched(ctx, Launch::Scene { screenshot: None }, false, args);
        if !cfg!(test) {
            app.ai.load_config();
            app.sync_ai_config();
        }
        app.layout.workspace_open = false;
        if args.value("--left") != Some("ai") {
            app.ai.open = false;
        }
        app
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
            open_preferences: false,
            outbox: Vec::new(),
            design: crate::design::App::new(),
            screens: crate::screen::Studio::new(),
            projects: vec![],
            unreadable_projects: vec![],
            canvas: Default::default(),
            preview: Default::default(),
            test_mode: Default::default(),
            left_panel: Default::default(),
            rail_order: Default::default(),
            backend_order: Default::default(),
            palette: Default::default(),
            dialogs: Default::default(),
            right_panel_width: None,
            page_capture: Default::default(),
            design_import_warnings: Vec::new(),
            screenshot: screenshot.map(|p| (p, 0)),
            offline: scene,
            local: Default::default(),
            ai: Default::default(),
            last_synced_ai_config: None,
            home_ai: Default::default(),
            dashboard: crate::dashboard::Dashboard::new(),
            schema: Default::default(),
            story: Default::default(),
            dart_preview: Default::default(),
            test_live: None,
            code_check: Default::default(),
            versions: Default::default(),
            page_overview: Default::default(),
            layout: Default::default(),
        };
        if scene {
            app.editor.no_save = true;
            let file = args.value("--project");
            crate::render::media::set_project_file(file.map(std::path::Path::new));
            let p = file
                .and_then(|path| std::fs::read_to_string(path).ok()).and_then(|text| project_from_json(&text).ok())
                .unwrap_or_else(|| if args.has("--custom-sample") { crate::editor::code::custom::sample_project() } else { project_from_template("Travel App", "My App") });
            app.open_project(p, None);
            if std::env::var("FULLAPP_FF_REWRITES").is_err() { app.dialogs.code_rewrites.clear(); }
            app.editor.left = LeftTab::Pages;
            if let Some(name) = args.value("--page") {
                if let Some(page) = app.editor.project.pages.iter().find(|p| p.name == name) { app.editor.editing = Editing::Page(page.id); }
                else if let Some(c) = app.editor.project.components.iter().find(|c| c.name == name) { app.editor.editing = Editing::Component(c.id); }
            }
            if let Some(index) = args.value("--canvas-device").and_then(|name| crate::editor::canvas::screen::device_index(&name)) { app.canvas.device = index; }
            if args.has("--landscape") { app.canvas.landscape = true; }
            if args.has("--canvas-folded") { app.canvas.folded = true; }
            if let Some(openness) = args.value("--canvas-fold").and_then(|value| value.parse::<f32>().ok()) {
                app.canvas.fold_preview = Some(openness.clamp(0.0, 1.0));
                app.canvas.folded = openness < 0.5;
            }
            if let Some(progress) = args.value("--canvas-turn").and_then(|value| value.parse::<f32>().ok()) {
                let device = app.canvas.current_device();
                let from_landscape = app.canvas.landscape;
                let from = crate::editor::canvas::screen::device_size(&device, from_landscape);
                app.canvas.landscape = !app.canvas.landscape;
                let to = crate::editor::canvas::screen::device_size(&device, app.canvas.landscape);
                app.canvas.turn_preview = Some(progress.clamp(0.0, 1.0));
                app.canvas.turn_transition = Some(crate::editor::canvas::TurnTransition { from_size: from, to_size: to, start: 0.0, from_landscape });
            }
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
                        // Réglages › Backend ouvert sur un backend précis (captures).
                        if let Some(name) = args.value("--settings-backend") {
                            app.schema.settings_focus = Some(name.to_string());
                            if name.eq_ignore_ascii_case("firebase") {
                                app.project.silent(|p| crate::core::project_setting::firebase::ENABLED.set(p, true));
                            }
                        }
                        LeftTab::Settings
                    }
                    "state" => LeftTab::AppState,
                    "test-mode" => LeftTab::TestMode,
                    "types" => LeftTab::DataTypes,
                    "firestore" | "backend" => LeftTab::Backend,
                    "cloud" => LeftTab::CloudFunctions,
                    "custom" => LeftTab::CustomCode,
                    "story" => LeftTab::Storyboard,
                    "api" => LeftTab::ApiCalls,
                    "events" => LeftTab::AppEvents,
                    "agents" => LeftTab::AiAgents,
                    "tests" => LeftTab::TestPilot,
                    "design" => LeftTab::Design,
                    "screens" | "screen" => LeftTab::Screens,
                    "onboarding" => LeftTab::Onboarding,
                    "paywall" | "paywalls" => LeftTab::Paywall,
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
            if let Some(text) = args.value("--flow-widget") {
                let mut found = None;
                if let Some(root) = app.editor.root() {
                    root.walk(&mut |n| {
                        if found.is_none() && n.props.text().as_str() == text && (n.kind == Kind::Button || !n.flows.is_empty()) {
                            found = Some(n.id);
                        }
                    });
                }
                if found.is_none() {
                    if let Some(root) = app.editor.root() {
                        root.walk(&mut |n| if found.is_none() && n.props.text().as_str() == text { found = Some(n.id); });
                    }
                }
                if let Some(id) = found {
                    app.editor.selected = Some(id);
                    app.editor.right = RightTab::Actions;
                    let trigger = app.editor.root().and_then(|r| r.find(id)).and_then(|n| n.flows.first().map(|f| f.trigger)).unwrap_or(Trigger::OnTap);
                    let mut ed = crate::action::FlowEditor::new(crate::action::FlowTarget::Widget(id), trigger);
                    ed.sel = args.value("--flow-index").and_then(|v| v.parse::<usize>().ok()).map(|idx| crate::action::Sel { path: vec![], idx });
                    app.editor.flow_editor = Some(ed);
                }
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
                    Some("new") => app.dashboard.page = crate::dashboard::Page::New,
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
                if let Err(error) = save_project(&path, &p) { app.editor.toast(t!("build-studio-could-not-create-project", error = error.to_string())); }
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
        self.open_studio_documents();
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

    fn open_studio_documents(&mut self) {
        match ProjectDirs::from_path(self.editor.path.as_deref()) {
            Some(dirs) => {
                if let Err(error) = self.design.open(&dirs) {
                    self.editor.toast(error);
                }
                if let Err(error) = self.screens.open(&dirs) {
                    self.editor.toast(error);
                }
            }
            None => {
                self.design.reset(&self.editor.project.name);
                self.screens.close();
            }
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

    pub fn project_issues(p: &Project) -> Vec<(u8, String, Option<(u64, u64)>)> {
        let mut v = vec![];
        for (group, message) in crate::setting::integration::payment::model::issues(p) { v.push((2, format!("{group}: {message}"), None)); }
        for message in crate::setting::project_setup::dynamic_links::issues(p) { v.push((1, message, None)); }
        for (owner, node, error) in crate::editor::property::inspector::widget_errors(p) { v.push((2, error, Some((owner, node)))); }
        for component in &p.components {
            for (severity, message) in crate::widget::child_slot::orphaned(component) {
                v.push((severity, message, None));
            }
        }
        for page in &p.pages {
            page.root.walk(&mut |n| if n.kind == Kind::ChildSlot {
                v.push((2, format!("Child Widget \"{}\" references a parameter that no longer exists. Delete this node or re-add the parameter.", n.props.label()), Some((page.id, n.id))));
            });
        }
        for (owner, _, node, _, problem) in crate::ai::builder::binding_issues(p) { v.push((1, problem, Some((owner, node)))); }
        if let Some(error) = crate::editor::data::sources::cloud_package_error(p) { v.push((2, error, None)); }
        for d in &p.data_types {
            if d.fields.is_empty() { v.push((2, format!("Data Type \"{}\" currently has no fields.", d.name), None)); }
        }
        for (severity, message) in crate::setting::project_setup::platforms::issues(p) { v.push((severity, message, None)); }
        for (severity, message) in crate::setting::project_setup::firebase::page::firestore_collection_issues(p) { v.push((severity, message, None)); }
        for (severity, message) in crate::setting::integration::issues(p) { v.push((severity, message, None)); }
        for (severity, message) in crate::setting::project_setup::firebase::page::firestore_project_issues(p) { v.push((severity, message, None)); }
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
        let check_actions = |acts: &[Action], page: u64, node: u64, v: &mut Vec<(u8, String, Option<(u64, u64)>)>| {
            let mut all = vec![];
            crate::action::walk(acts, &mut |a| all.push(a));
            for a in all {
                if let Action::Do(c) = a {
                    if c.kind == "scroll_to_index" && !c.disabled {
                        let owner = p.page(page).map(|pg| &pg.root).or_else(|| p.component(page).map(|component| &component.root));
                        if let Some(error) = owner.and_then(|root| crate::action::scroll_to_index_error(c, p, root)) {
                            v.push((2, error.into(), Some((page, node))));
                        }
                    }
                }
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
                            v.push((2, format!("\"{{{{={code}}}}}\": a code expression is only an action's value; a text shows a variable ({{{{name}}}}): compute the value into an app state variable in an action, or use a custom function"), Some((pg.id, n.id))));
                        } else if !vars.contains(key) {
                            v.push((2, format!("\"{key}\" isn't an app state variable"), Some((pg.id, n.id))));
                        }
                        rest = &rest[i + j + 2..];
                    } else {
                        break;
                    }
                }
                if let Some((severity, message)) = crate::widget::rules::missing_action(n, &pg.name) {
                    v.push((severity, message, Some((pg.id, n.id))));
                }
                if let Some((severity, message)) = crate::widget::component_ref::missing_component(p, n) {
                    v.push((severity, message, Some((pg.id, n.id))));
                }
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
                for (severity, message, slot) in crate::widget::component_ref::orphaned_slots(p, n, &pg.name) {
                    v.push((severity, message, Some((pg.id, slot))));
                }
                if let Some((severity, message)) = crate::widget::slidable_list_tile::missing_actions(n) {
                    v.push((severity, message, Some((pg.id, n.id))));
                }
                if let Some((severity, message)) = crate::widget::rules::nested_primary_scroll(n) {
                    v.push((severity, message, Some((pg.id, n.id))));
                }
                for (severity, message) in crate::widget::list_view::issues(p, n) {
                    v.push((severity, message, Some((pg.id, n.id))));
                }
                for (severity, message) in crate::widget::data_table::issues(n) {
                    v.push((severity, message, Some((pg.id, n.id))));
                }
                for error in crate::action::action_input_errors(n) {
                    v.push((2, error.to_string(), Some((pg.id, n.id))));
                }
                for (severity, message) in crate::widget::tab_bar::issues(n) {
                    v.push((severity, message, Some((pg.id, n.id))));
                }
                for error in crate::editor::property::inspector::focus_border_errors(n) {
                    v.push((2, error.into(), Some((pg.id, n.id))));
                }
                if let Some(warning) = crate::editor::property::inspector::missing_semantic_label_warning(p, n) {
                    v.push((1, warning, Some((pg.id, n.id))));
                }
                for (severity, message, span) in crate::widget::rules::misplaced_spans(n) {
                    v.push((severity, message, Some((pg.id, span))));
                }
                if let Some(spec) = crate::widget::spec(n.kind) {
                    for (severity, message) in (spec.rules)(p, n) {
                        v.push((severity, message, Some((pg.id, n.id))));
                    }
                }
            });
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
            self.editor.toast(t!("build-studio-building-run-mode"));
        } else {
            self.local.open = true;
            self.local.step = 0;
            self.editor.toast(t!("build-studio-set-up-flutter-in-local"));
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
            self.editor.toast(t!("build-studio-test-mode-synced-your-changes"));
        }
    }

    pub fn run_preview_actions(&mut self, ctx: &egui::Context) {
        self.preview.run_actions(&self.editor.project, ctx, self.editor.time);
    }

    pub fn shortcuts(&mut self, ctx: &egui::Context) {
        if matches!(self.editor.left, LeftTab::Design | LeftTab::Screens) { return; }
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
        if ctx.input(|i| i.modifiers.command && i.modifiers.shift && i.key_pressed(egui::Key::D)) {
            self.dashboard.light = !self.dashboard.light;
        }
        if esc && self.editor.flow_editor.is_some() {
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
        crate::studio::layout::handle_shortcuts(ctx, &mut self.layout, &mut self.ai.open);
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
        crate::studio::look::zone(ui, |ui| self.toolbar_left(ui, shell));
    }

    fn toolbar_left(&mut self, ui: &mut Ui, shell: &mut Shell) {
        let width = ui.available_width();
        let name = if width >= 120.0 { self.editor.project.name.clone() } else { String::new() };
        let initial: String = self.editor.project.name.chars().find(|c| c.is_alphanumeric())
            .map(|c| c.to_uppercase().to_string()).unwrap_or_else(|| "P".into());
        let [raised, hover, text, muted] = fullapp_theme::colors(ui, [Role::SurfaceRaised, Role::Hover, Role::Text, Role::TextMuted]);
        let name_galley = ui.painter().layout_no_wrap(name.clone(), FontId::new(TITLE_TEXT_SIZE, crate::render::bold_family()), text);
        let pill_w = (5.0 + 15.0 + 6.0 + name_galley.size().x + 6.0 + 12.0 + 6.0).min(width.max(40.0));
        let (pill_rect, r) = ui.allocate_exact_size(vec2(pill_w, 24.0), egui::Sense::click());
        if r.hovered() {
            ui.painter().rect_filled(pill_rect, CornerRadius::same(5), hover);
        }
        // Small monochrome B&W project monogram
        let badge = egui::Rect::from_center_size(egui::pos2(pill_rect.left() + 12.5, pill_rect.center().y), vec2(15.0, 15.0));
        ui.painter().rect_filled(badge, CornerRadius::same(4), raised);
        ui.painter().text(badge.center(), egui::Align2::CENTER_CENTER, initial, FontId::new(8.5, crate::render::bold_family()), text);
        ui.painter().galley(egui::pos2(badge.right() + 6.0, pill_rect.center().y - name_galley.size().y / 2.0), name_galley, text);
        ui.painter().text(egui::pos2(pill_rect.right() - 10.0, pill_rect.center().y), egui::Align2::CENTER_CENTER, LUCIDE_CHEVRON_DOWN.to_string(), FontId::new(12.0, egui::FontFamily::Name("lucide-light".into())), muted);
        let r = r.on_hover_text(&self.editor.project.name);
        egui::Popup::menu(&r).show(|ui| {
            ui.set_min_width(200.0);
            let project_id = format!("{}-{:06x}", self.editor.project.name.to_lowercase().replace(' ', "-"),
                self.editor.project.pages.iter().map(|p| p.id).fold(0u64, |a, b| a.wrapping_mul(31).wrapping_add(b)) & 0xffffff);
            if ui.button(t!("build-studio-copy-project-id")).clicked() {
                ui.ctx().copy_text(project_id.clone());
                ui.close();
            }
            ui.label(RichText::new(&project_id).size(11.5).color(hue(ui, Role::TextMuted)));
            if ui.button(t!("build-studio-home")).clicked() {
                shell.request(Request::Dashboard);
                ui.close();
            }
            if ui.button(format!("{}    ⌘⇧D", if self.dashboard.light { t!("build-studio-dark-mode") } else { t!("build-studio-light-mode") })).clicked() {
                self.dashboard.light = !self.dashboard.light;
                ui.close();
            }
            if ui.button(format!("{}    ⌘,", t!("build-studio-preferences"))).clicked() {
                self.open_preferences = true;
                ui.close();
            }
            if ui.button(t!("build-studio-switch-to-classic-ui")).clicked() { ui.close(); }
            if ui.button(t!("build-studio-new-builder-tour")).clicked() { ui.close(); }
            ui.menu_button("❓  Need Help", |ui| {
                if ui.button(t!("build-studio-documentation")).clicked() { ui.close(); }
                if ui.button(t!("build-studio-keyboard-shortcuts-2")).clicked() { ui.close(); }
            });
            if ui.button(t!("build-studio-keyboard-shortcuts")).clicked() { ui.close(); }
            if ui.button(t!("build-studio-copy-project-link")).clicked() {
                ui.ctx().copy_text(format!("https://app.flutterflow.io/project/{project_id}"));
                ui.close();
            }
            if ui.button(t!("build-studio-what-s-new")).clicked() { ui.close(); }
            ui.label(RichText::new(t!("build-studio-fullapp-v7-2-44-nov")).size(11.0).color(hue(ui, Role::TextMuted)));
            ui.label(RichText::new(FLUTTER_VERSION).size(11.0).color(hue(ui, Role::TextMuted)));
            ui.separator();
            if ui.button(t!("build-studio-back-to-dashboard")).clicked() {
                shell.request(Request::Dashboard);
                ui.close();
            }
            if ui.button(t!("build-studio-rename-project")).clicked() {
                self.dialogs.rename_project = Some(self.editor.project.name.clone());
            }
            if ui.button(t!("build-studio-project-settings")).clicked() {
                self.editor.left = LeftTab::Settings;
            }
            if ui.button(t!("build-studio-version-history")).clicked() {
                if self.editor.path.is_none() { self.editor.save(); }
                self.versions.open = true;
                ui.close();
            }
            if ui.button(t!("build-studio-download-code-2")).clicked() {
                self.download_code();
            }
            if ui.add_enabled(self.editor.page().is_some() && !self.page_capture.busy(), egui::Button::new(t!("build-studio-send-page-to-screen"))).clicked() {
                self.page_capture.open(
                    self.canvas.current_device(), self.canvas.landscape, self.canvas.safe_area, self.canvas.dark,
                    crate::localization::shown_language(&self.editor.project),
                );
                ui.close();
            }
            if ui.button(t!("build-studio-send-theme-to-design")).clicked() {
                let (theme, warnings) = crate::import::design::theme_for_design(&self.editor.project.theme);
                shell.request(Request::Send {
                    to: ModuleId::Design,
                    message: fullapp_module::ModuleMessage::ApplyTheme(theme),
                });
                self.design_import_warnings = warnings;
                ui.close();
            }
            fullapp_platform::native_window::appearance_menu(ui);
            ui.separator();
            if ui.button(t!("build-studio-new-page")).clicked() {
                self.editor.new_page = Some(NewPageDialog { name: String::new(), template: 0, component: false, description: String::new(), templates: true, item: None });
            }
        });
    }

    pub fn build_toolbar_right(&mut self, ui: &mut Ui) {
        crate::studio::look::zone(ui, |ui| self.toolbar_right(ui));
    }

    fn toolbar_right(&mut self, ui: &mut Ui) {
        ui.add_space(10.0);
        ui.spacing_mut().item_spacing.x = 6.0;
        let test_active = self.preview.running.is_some() && self.preview.kind == PreviewKind::Test;
        let [raised, line, text, muted, hover] = fullapp_theme::colors(ui, [
            Role::SurfaceRaised, Role::Line, Role::Text, Role::TextMuted, Role::Hover,
        ]);
        let run_label = t!("build-studio-run");
        let run_galley = ui.painter().layout_no_wrap(run_label.clone(), FontId::new(11.5, crate::render::bold_family()), text);
        let run_w = (10.0 + 10.0 + 6.0 + run_galley.size().x + 5.0 + 11.0 + 8.0).max(66.0);
        let (run_rect, run_resp) = ui.allocate_exact_size(vec2(run_w, 25.0), egui::Sense::click());
        ui.painter().rect(run_rect, CornerRadius::same(6), if run_resp.hovered() { hover } else { raised }, Stroke::new(1.0, if run_resp.hovered() { muted } else { line }), egui::StrokeKind::Inside);
        crate::studio::layout::paint_play_icon(ui.painter(), egui::pos2(run_rect.left() + 14.0, run_rect.center().y), text);
        ui.painter().galley(egui::pos2(run_rect.left() + 25.0, run_rect.center().y - run_galley.size().y / 2.0), run_galley, text);
        ui.painter().text(egui::pos2(run_rect.right() - 12.0, run_rect.center().y), egui::Align2::CENTER_CENTER, LUCIDE_CHEVRON_DOWN.to_string(), FontId::new(11.5, egui::FontFamily::Name("lucide-light".into())), muted);
        let run_button = run_resp.on_hover_text(if test_active { t!("build-studio-test-mode-running") } else { t!("build-studio-test-run-publish") });
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("run-menu-button"), run_button.rect));
        let versions = self.dart_preview.versions().to_vec();
        let web = crate::core::project_setting::platform::WEB.on(&self.editor.project);
        if !self.local.detected {
            self.local.refresh_detection();
        }
        let devices = self.local.devices.clone();
        let (local_status, local_role, local_idle) = crate::run::localrun::status_line(&self.local);
        let local_color = hue(ui, local_role);
        let sim_sdk = self.local.xcode.lock().unwrap().sim_sdk.clone();
        let emulator_lines = self.local.emulators_task.lock().unwrap().lines.clone();
        let emulator_busy = self.local.emulators_task.lock().unwrap().running;
        let emulator_code = self.local.emulators_task.lock().unwrap().code;
        let menu_fill = hue(ui, Role::BuildStudioMenuFill);
        let menu_edge = hue(ui, Role::BuildStudioMenuEdge);
        let menu_width = 430.0;
        let menu_left = run_button.rect.right() - menu_width;
        let menu_right = run_button.rect.right();
        let rule = |ui: &mut Ui| {
            let y = ui.cursor().top();
            ui.painter().hline(menu_left..=menu_right, y, Stroke::new(1.0, menu_edge));
            ui.add_space(1.0);
        };
        let (menu_status, menu_color) = if !devices.is_empty() && local_idle {
            (t!("build-studio-ready").to_string(), hue(ui, Role::Success))
        } else { (local_status.clone(), local_color) };
        let menu_subtitle = if self.test_mode.new_mode { t!("build-studio-faster-sandbox-based-test-runs") } else { t!("build-studio-currently-using-the-legacy-test") };
        let row_w = menu_width - 24.0;
        let android_open_id = egui::Id::new("run-menu-android-open");
        let mut android_open = ui.ctx().data(|d| d.get_temp::<bool>(android_open_id).unwrap_or(false));
        egui::Popup::menu(&run_button)
            .at_position(egui::pos2(run_button.rect.right() - 1.0, run_button.rect.bottom() + 5.0))
            .align(egui::RectAlign { parent: egui::Align2::RIGHT_TOP, child: egui::Align2::RIGHT_TOP })
            .align_alternatives(&[])
            .gap(0.0)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .width(menu_width)
            .frame(egui::Frame::new().fill(menu_fill).stroke(Stroke::new(1.0, menu_edge)).corner_radius(0)
                .inner_margin(egui::Margin { left: 11, right: 11, top: 10, bottom: 1 })
                .shadow(egui::epaint::Shadow { offset: [0, 6], blur: 18, spread: 0, color: hue(ui, Role::ShadowTip) }))
            .show(|ui| {
                crate::run::localrun::auto_probe_devices(&mut self.local, ui.ctx());
                ui.set_min_width(row_w);
                ui.set_max_width(row_w);
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t!("build-studio-test-run-publish")).font(fullapp_ui::product_sans(15.4)).color(hue(ui, Role::Text)));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::new(RichText::new(t!("build-studio-test")).color(hue(ui, Role::AccentText)).size(13.0)).fill(hue(ui, Role::Accent))
                            .corner_radius(6).min_size(vec2(58.0, 29.0))).clicked() {
                            if self.test_mode.new_mode { self.open_test_mode(); } else { self.start_preview(); }
                            ui.close();
                        }
                        ui.add_space(2.0);
                        if ui.add(egui::Button::new(chrome_icon("play_arrow", 17.0).color(hue(ui, Role::Text))).frame(true)
                            .stroke(Stroke::new(1.0, menu_edge)).corner_radius(6)
                            .min_size(vec2(32.0, 29.0))).on_hover_text(t!("build-studio-run-mode")).clicked() {
                            self.start_run_mode(ui.ctx());
                            ui.close();
                        }
                    });
                });
                shifted_up(ui, 4.0, |ui| {
                    ui.label(RichText::new(t!("build-studio-use-test-mode-for-faster")).size(12.0).color(hue(ui, Role::TextMuted)));
                });
                ui.add_space(9.0);
                rule(ui);
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        if ui.add(egui::Label::new(RichText::new(t!("build-studio-use-new-test-mode")).size(13.0).strong().color(hue(ui, Role::Text))).sense(egui::Sense::click())).clicked() {
                            self.test_mode.new_mode = !self.test_mode.new_mode;
                        }
                        ui.add_space(6.0);
                        shifted_up(ui, 2.5, |ui| {
                            if ui.add(egui::Label::new(RichText::new(menu_subtitle).size(12.0).color(hue(ui, Role::TextMuted))).sense(egui::Sense::click())).clicked() {
                                self.test_mode.new_mode = !self.test_mode.new_mode;
                            }
                        });
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_space(4.0);
                        fullapp_ui::control::toggle(ui, &mut self.test_mode.new_mode, &t!("build-studio-use-new-test-mode"));
                    });
                });
                ui.add_space(9.0);
                rule(ui);
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t!("build-studio-local-run-2")).size(13.0).strong().color(hue(ui, Role::Text)));
                    ui.label(RichText::new("●").size(8.0).color(menu_color));
                    ui.label(RichText::new(&menu_status).size(12.0).color(menu_color));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let icon = |ui: &mut Ui, glyph: &str, tip: &str| -> bool {
                            ui.add(egui::Button::new(chrome_icon(glyph, 16.0).color(hue(ui, Role::TextMuted))).frame(false))
                                .on_hover_text(tip).clicked()
                        };
                        let (sepline, _) = ui.allocate_exact_size(vec2(9.0, 18.0), egui::Sense::hover());
                        ui.painter().vline(sepline.center().x, (sepline.top() + 2.0)..=(sepline.bottom() - 2.0), Stroke::new(1.0, menu_edge));
                        if icon(ui, "description", &t!("build-studio-open-the-run-logs")) {
                            self.local.panel = true;
                            self.local.tab = 0;
                            self.local.show_logs = true;
                            ui.close();
                        }
                        if icon(ui, "stop", &t!("build-studio-stop-all-runs")) {
                            self.local.stop_all();
                        }
                        if icon(ui, "refresh", &t!("build-studio-hot-restart")) {
                            crate::run::localrun::restart_all(&mut self.local, &mut self.editor, ui.ctx());
                        }
                        if icon(ui, "bolt", &t!("build-studio-hot-reload")) {
                            crate::run::localrun::hot_reload_all(&mut self.local, &mut self.editor, ui.ctx());
                        }
                        if icon(ui, "play_arrow", &t!("build-studio-run-the-selected-devices")) {
                            crate::run::localrun::run_selected(&mut self.local, &mut self.editor, ui.ctx());
                            ui.close();
                        }
                    });
                });
                ui.add_space(13.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t!("build-studio-devices")).size(12.0).color(hue(ui, Role::TextMuted)));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::new(chrome_icon("refresh", 15.0).color(hue(ui, Role::TextMuted))).frame(false)).on_hover_text(t!("build-studio-refresh-devices")).clicked() {
                            crate::run::localrun::refresh_devices(&mut self.local, ui.ctx());
                        }
                        if ui.add(egui::Button::new(chrome_icon("list", 15.0).color(hue(ui, Role::TextMuted))).frame(false)).on_hover_text(t!("build-studio-show-unavailable-devices")).clicked() {
                            self.local.show_unavailable = !self.local.show_unavailable;
                        }
                    });
                });
                ui.add_space(2.5);
                if devices.is_empty() {
                    ui.label(RichText::new(t!("build-studio-no-devices-found-connect-a")).size(11.5).color(hue(ui, Role::TextMuted)));
                }
                for d in devices.iter() {
                    let mut on = self.local.selected.contains(&d.id);
                    let (rect, response) = ui.allocate_exact_size(vec2(row_w, 34.0), if d.supported { egui::Sense::click() } else { egui::Sense::hover() });
                    if d.supported && response.clicked() {
                        on = !on;
                        if on { self.local.selected.insert(d.id.clone()); } else { self.local.selected.remove(&d.id); }
                    }
                    if d.supported && on { ui.painter().rect_filled(rect, 4, hue(ui, Role::BuildStudioDeviceOn)); }
                    else if response.hovered() { ui.painter().rect_filled(rect, 4, hue(ui, Role::SurfaceRaised)); }
                    let warn = !d.supported;
                    let check_x = rect.left() + if warn { 27.5 } else { 1.5 };
                    let icon_x = rect.left() + if warn { 47.0 } else { 31.0 };
                    let name_x = rect.left() + 51.0;
                    let cy = rect.center().y;
                    let color = if d.supported { hue(ui, Role::Text) } else { hue(ui, Role::TextMuted) };
                    if warn {
                        ui.painter().text(egui::pos2(rect.left() + 4.0, cy), egui::Align2::LEFT_CENTER,
                            crate::render::nav_icons::glyph(WARNING_ICON).to_string(), crate::render::nav_icons::font(14.0), hue(ui, Role::BuildStudioYellow));
                    }
                    let check = egui::Rect::from_center_size(egui::pos2(check_x + 8.0, cy), vec2(16.0, 16.0));
                    ui.painter().rect(check, 3,
                        if on { hue(ui, Role::Accent) } else { Color32::TRANSPARENT },
                        Stroke::new(1.0, if on { hue(ui, Role::Accent) } else { hue(ui, Role::BuildStudioCheckEdge) }), egui::StrokeKind::Inside);
                    if on {
                        ui.painter().text(check.center(), egui::Align2::CENTER_CENTER,
                            crate::render::nav_icons::glyph(CHECK_ICON).to_string(), crate::render::nav_icons::font(11.0), hue(ui, Role::AccentText));
                    }
                    let (glyph, font) = match d.platform.split('-').next().unwrap_or("") {
                        "darwin" | "macos" => (Some(crate::render::nav_icons::glyph("laptop_mac").to_string()), crate::render::nav_icons::font(15.0)),
                        "web" | "chrome" => (Some(crate::render::nav_icons::glyph("public").to_string()), crate::render::nav_icons::font(15.0)),
                        "android" => (Some('\u{f17b}'.to_string()), FontId::new(15.0, egui::FontFamily::Name("font-awesome-brands".into()))),
                        "ios" => (None, crate::render::nav_icons::font(15.0)),
                        _ => (Some(crate::render::nav_icons::glyph("devices").to_string()), crate::render::nav_icons::font(15.0)),
                    };
                    if let Some(glyph) = glyph {
                        ui.painter().text(egui::pos2(icon_x, cy), egui::Align2::LEFT_CENTER, glyph, font, color);
                    }
                    ui.painter().text(egui::pos2(name_x, cy), egui::Align2::LEFT_CENTER,
                        &d.name, FontId::proportional(13.0), color);
                    ui.painter().text(egui::pos2(rect.right() - 1.0, cy), egui::Align2::RIGHT_CENTER,
                        &d.detail, FontId::proportional(12.0), hue(ui, Role::TextMuted));
                }
                let ios = ui.allocate_exact_size(vec2(row_w, 34.0), egui::Sense::click());
                if ios.1.hovered() { ui.painter().rect_filled(ios.0, 4, hue(ui, Role::SurfaceRaised)); }
                ui.painter().text(egui::pos2(ios.0.left() + 3.0, ios.0.center().y), egui::Align2::LEFT_CENTER,
                    crate::render::nav_icons::glyph(PLAY_ICON).to_string(), crate::render::nav_icons::font(15.0), hue(ui, Role::TextMuted));
                ui.painter().text(egui::pos2(ios.0.left() + 30.0, ios.0.center().y), egui::Align2::LEFT_CENTER,
                    "\u{f179}".to_string(), FontId::new(15.0, egui::FontFamily::Name("font-awesome-brands".into())), hue(ui, Role::Text));
                ui.painter().text(egui::pos2(ios.0.left() + 53.0, ios.0.center().y), egui::Align2::LEFT_CENTER,
                    t!("build-studio-start-ios-simulator"), FontId::proportional(13.0), hue(ui, Role::Text));
                if ios.1.clicked() {
                    if sim_sdk.is_empty() { self.editor.toast(crate::run::localrun::NO_SIMULATOR); }
                    else { crate::run::localrun::start_ios_simulator(&self.local.sim_task, ui.ctx(), sim_sdk.clone()); }
                }
                let android = ui.allocate_exact_size(vec2(row_w, 35.0), egui::Sense::click());
                if android.1.hovered() { ui.painter().rect_filled(android.0, 4, hue(ui, Role::SurfaceRaised)); }
                ui.painter().text(egui::pos2(android.0.left() + 3.0, android.0.center().y), egui::Align2::LEFT_CENTER,
                    crate::render::nav_icons::glyph(PLAY_ICON).to_string(), crate::render::nav_icons::font(15.0), hue(ui, Role::TextMuted));
                ui.painter().text(egui::pos2(android.0.left() + 30.0, android.0.center().y), egui::Align2::LEFT_CENTER,
                    "\u{f17b}".to_string(), FontId::new(15.0, egui::FontFamily::Name("font-awesome-brands".into())), hue(ui, Role::Text));
                ui.painter().text(egui::pos2(android.0.left() + 53.0, android.0.center().y), egui::Align2::LEFT_CENTER,
                    t!("build-studio-start-android-emulator"), FontId::proportional(13.0), hue(ui, Role::Text));
                ui.painter().text(egui::pos2(android.0.right() - 4.0, android.0.center().y), egui::Align2::RIGHT_CENTER,
                    crate::render::nav_icons::glyph(EXPAND_ICON).to_string(), crate::render::nav_icons::font(14.0), hue(ui, Role::TextMuted));
                if android.1.clicked() {
                    android_open = !android_open;
                    if android_open && !emulator_busy && emulator_code.is_none() {
                        crate::run::localrun::list_android_emulators(&self.local.emulators_task, ui.ctx());
                    }
                }
                if android_open {
                    ui.horizontal(|ui| {
                        ui.add_space(53.0);
                        ui.vertical(|ui| {
                            if emulator_busy {
                                ui.horizontal(|ui| {
                                    ui.add(egui::Spinner::new().size(12.0).color(hue(ui, Role::TextMuted)));
                                    ui.label(RichText::new(t!("build-studio-listing-emulators")).size(11.5).color(hue(ui, Role::TextMuted)));
                                });
                            } else if emulator_code == Some(1) {
                                ui.label(RichText::new(emulator_lines.join(" ")).size(11.5).color(hue(ui, Role::BuildStudioYellow)));
                            } else if emulator_lines.is_empty() {
                                ui.label(RichText::new(t!("build-studio-no-android-emulators-found-create")).size(11.5).color(hue(ui, Role::TextMuted)));
                            } else {
                                for avd in &emulator_lines {
                                    if ui.add(egui::Button::new(RichText::new(format!("▶  {}", crate::run::localrun::format_android_emulator_name(avd))).size(12.5).color(hue(ui, Role::Text))).frame(false)).clicked() {
                                        crate::run::localrun::start_android_emulator(&self.local.sim_task, ui.ctx(), avd.clone());
                                        ui.close();
                                    }
                                }
                            }
                            if !emulator_busy && ui.add(egui::Button::new(RichText::new(t!("build-studio-refresh-emulators")).size(11.5).color(hue(ui, Role::TextMuted))).frame(false)).clicked() {
                                crate::run::localrun::list_android_emulators(&self.local.emulators_task, ui.ctx());
                            }
                        });
                    });
                    ui.add_space(3.0);
                }
                ui.add_space(3.0);
                ui.horizontal(|ui| {
                    let action = |ui: &mut Ui, glyph: &str, tip: &str| -> bool {
                        ui.add(egui::Button::new(chrome_icon(glyph, 15.0).color(hue(ui, Role::TextMuted))).frame(false))
                            .on_hover_text(tip).clicked()
                    };
                    if action(ui, "folder_open", &t!("build-studio-open-project-folder")) {
                        if let Err(e) = fullapp_platform::open_with::open_folder(&self.local.project_dir()) { self.editor.toast(e); }
                        ui.close();
                    }
                    if action(ui, "code", &t!("build-studio-open-in-vs-code")) {
                        if let Err(e) = fullapp_platform::open_with::open_in_ide("Visual Studio Code", &self.local.project_dir()) { self.editor.toast(e); }
                        ui.close();
                    }
                    if action(ui, "build", &t!("build-studio-open-in-xcode")) {
                        crate::run::localrun::open_in_xcode(&self.local.project_dir(), false);
                        ui.close();
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::new(RichText::new(t!("build-studio-local-run-settings")).size(12.0).color(hue(ui, Role::TextMuted))).frame(false)).clicked() {
                            self.local.panel = true;
                            self.local.tab = 1;
                            self.local.step = 0;
                            ui.close();
                        }
                    });
                });
                ui.add_space(6.0);
                rule(ui);
                ui.add_space(7.0);
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        if web {
                            ui.label(RichText::new(t!("build-studio-your-app-is-ready-to")).size(11.5).color(hue(ui, Role::TextMuted)));
                        } else {
                            ui.label(RichText::new(t!("build-studio-turn-on-the-web-platform")).size(12.0).color(hue(ui, Role::TextMuted)));
                            ui.add_space(4.0);
                            ui.label(RichText::new(t!("build-studio-to-the-web")).size(12.0).color(hue(ui, Role::TextMuted)));
                        }
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::new(RichText::new(if web { t!("build-studio-publish") } else { t!("build-studio-open-settings") }).color(hue(ui, Role::AccentText)).size(12.0))
                            .fill(hue(ui, Role::Accent)).corner_radius(6).min_size(vec2(104.0, 30.0))).clicked() {
                            self.editor.left = LeftTab::Settings;
                            self.schema.settings_sel = crate::setting::SECTIONS.iter().position(|s| s.name == "Platforms").unwrap_or(0);
                            ui.close();
                        }
                    });
                });
                ui.add_space(9.0);
                rule(ui);
                ui.add_space(6.5);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t!("build-studio-project-run-versions")).size(13.0).strong().color(hue(ui, Role::Text)));
                    ui.add_space(2.0);
                    let info = ui.add(egui::Button::new(chrome_icon("info_outline", 15.0).color(hue(ui, Role::TextMuted))).frame(false));
                    fullapp_ui::control::hover_tip_at(ui, &info,
                        egui::pos2(menu_left + 9.0, info.rect.bottom() + 6.0), egui::Align2::LEFT_TOP,
                        &[(&t!("build-studio-note-due-to-security-concerns"), hue(ui, Role::Text))], 280.0);
                });
                ui.add_space(3.0);
                ui.label(RichText::new(t!("build-studio-below-are-the-versions-of")).size(12.0).color(hue(ui, Role::TextMuted)));
                ui.label(RichText::new(t!("build-studio-you-can-copy-and-share")).size(12.0).color(hue(ui, Role::TextMuted)));
                ui.add_space(13.0);
                if versions.is_empty() {
                    ui.label(RichText::new(t!("build-studio-no-builds-yet-use-run")).size(12.0).color(hue(ui, Role::TextMuted)));
                } else {
                    for v in versions.iter().take(4) {
                        egui::Frame::new().fill(hue(ui, Role::SurfacePanel)).stroke(Stroke::new(1.0, hue(ui, Role::Line))).corner_radius(8)
                            .inner_margin(egui::Margin::symmetric(10, 7)).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.label(RichText::new(&v.at).size(12.0).strong().color(hue(ui, Role::Text)));
                                        let link = v.share_url.as_deref().unwrap_or(&v.url);
                                        ui.label(RichText::new(link).size(11.0).color(hue(ui, Role::AccentHover)));
                                    });
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if ui.add(egui::Button::new(chrome_icon("content_copy", 15.0).color(hue(ui, Role::TextMuted))).frame(false))
                                            .on_hover_text(t!("build-studio-copy-link")).clicked() {
                                            ui.ctx().copy_text(v.share_url.clone().unwrap_or_else(|| v.url.clone()));
                                        }
                                    });
                                });
                            });
                    }
                }
            });
        ui.ctx().data_mut(|d| d.insert_temp(android_open_id, android_open));
        let blocking = self.editor.issues().iter().any(|issue| issue.0 == 2);
        let (dev_rect, dev_resp) = ui.allocate_exact_size(vec2(24.0, 24.0), egui::Sense::click());
        if dev_resp.hovered() {
            ui.painter().rect_filled(dev_rect, CornerRadius::same(5), hover);
        }
        ui.painter().text(dev_rect.center(), egui::Align2::CENTER_CENTER, LUCIDE_CODE.to_string(), FontId::new(15.0, egui::FontFamily::Name("lucide-light".into())), if dev_resp.hovered() { text } else { muted });
        let dev = dev_resp.on_hover_text(t!("build-studio-developer-menu"));
        egui::Popup::menu(&dev).show(|ui| {
            ui.set_min_width(240.0);
            if ui.add_enabled(!blocking, egui::Button::new(t!("build-studio-preview-app"))).clicked() {
                self.start_preview();
                ui.close();
            }
            if ui.button(t!("build-studio-view-code")).clicked() {
                self.dialogs.code_open = true;
                self.dialogs.code_file = 0;
                ui.close();
            }
            if ui.button(t!("build-studio-connect-github-repo")).clicked() {
                self.editor.left = LeftTab::Settings;
                self.schema.settings_sel = crate::setting::SECTIONS.iter().position(|s| s.name == "GitHub").unwrap_or(0);
                ui.close();
            }
            if ui.button(t!("build-studio-download-code")).clicked() {
                self.download_code();
                ui.close();
            }
            if ui.button(t!("build-studio-open-in-vs-code")).clicked() {
                self.editor.open_in_vscode();
                ui.close();
            }
            if ui.button(RichText::new(t!("build-studio-refactor-project-beta"))).clicked() {
                ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("create-commit"), String::new()));
                ui.close();
            }
            if ui.button(t!("build-studio-project-yamls")).clicked() {
                crate::editor::data::yaml_edit::open(ui.ctx());
                ui.close();
            }
            if ui.button(t!("build-studio-download-project-yamls")).clicked() {
                self.editor.download_yamls();
                ui.close();
            }
            ui.add_enabled(false, egui::Button::new(t!("build-studio-download-apk")));
        });
        let (sep_r, _) = ui.allocate_exact_size(vec2(6.0, 16.0), egui::Sense::hover());
        ui.painter().vline(sep_r.center().x, sep_r.y_range(), Stroke::new(1.0, line));
        crate::studio::layout::layout_toggle_group(self, ui);
        self.create_commit_dialog(ui.ctx());
        let ctx = ui.ctx().clone();
        crate::editor::data::yaml_edit::window(self, &ctx);
        crate::editor::refactor::window(self, &ctx);
    }

    fn create_commit_dialog(&mut self, ctx: &egui::Context) {
        let id = egui::Id::new("create-commit");
        let Some(mut message) = ctx.data(|d| d.get_temp::<String>(id)) else { return };
        let mut close = false;
        let mut commit = false;
        egui::Modal::new(egui::Id::new("create-commit-modal")).frame(egui::Frame::new().fill(hue(ctx, Role::SurfacePanel)).stroke(Stroke::new(1.0, hue(ctx, Role::Line))).corner_radius(12).inner_margin(egui::Margin::same(20))).show(ctx, |ui| {
            ui.set_width(420.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(t!("build-studio-create-commit")).strong().size(16.0).color(hue(ui, Role::Text)));
                ui.label(RichText::new(MAIN_BRANCH).size(11.5).color(hue(ui, Role::TextMuted)).background_color(hue(ui, Role::SurfaceRaised)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { if ui.add(egui::Button::new("×").frame(false)).clicked() { close = true; } });
            });
            ui.add_space(10.0);
            ui.add_sized([ui.available_width(), 32.0], egui::TextEdit::singleline(&mut message).hint_text(t!("build-studio-commit-message-here")).vertical_align(egui::Align::Center));
            ui.add_space(10.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                commit = ui.add_enabled(!message.trim().is_empty(), egui::Button::new(RichText::new(t!("build-studio-commit")).color(hue(ui, Role::AccentText))).fill(hue(ui, Role::Accent))).clicked();
            });
        });
        if commit {
            if self.editor.path.is_none() { self.editor.save(); }
            let result = self.editor.path.clone().map(|path| crate::editor::versions::capture(&path, &self.editor.project, message.trim(), false));
            match result {
                Some(Ok(())) => {
                    self.editor.toast(t!("build-studio-committed", message = message.trim()));
                    crate::editor::refactor::open(ctx);
                }
                Some(Err(e)) => self.editor.toast(t!("build-studio-could-not-commit", error = e.to_string())),
                None => self.editor.toast(t!("build-studio-save-the-project-first")),
            }
            close = true;
        }
        if close { ctx.data_mut(|d| d.remove::<String>(id)); } else { ctx.data_mut(|d| d.insert_temp(id, message)); }
    }

    pub fn download_code(&mut self) {
        let errors = self.editor.issues().iter().filter(|i| i.0 == 2).count();
        if errors > 0 {
            self.dialogs.download_warning = Some(errors);
            return;
        }
        self.download_code_now();
    }

    pub fn download_code_now(&mut self) {
        if let Some(dir) = crate::studio::file_dialog::FileDialog::new().set_title(t!("build-studio-choose-where-to-save-the")).pick_folder() {
            let dir = dir.join(&self.editor.project.package_name);
            match crate::export::codegen::export(&self.editor.project, &dir) {
                Ok(n) if crate::core::project_setting::download::DART_FIX.on(&self.editor.project) => {
                    let sdk = crate::editor::code::check::sdk(self.local.chosen_sdk().as_ref().map(|s| s.path.as_path()));
                    match crate::setting::general::app_details::dart_fix(sdk.as_deref(), &dir) {
                        Ok(()) => self.editor.toast(t!("build-studio-saved-files-dart-fix", count = n, folder = dir.display().to_string())),
                        Err(e) => self.editor.toast(t!("build-studio-saved-files-no-dart-fix", count = n, folder = dir.display().to_string(), error = e.to_string())),
                    }
                }
                Ok(n) => self.editor.toast(t!("build-studio-saved-files", count = n, folder = dir.display().to_string())),
                Err(e) => self.editor.toast(t!("build-studio-could-not-save-code", error = e.to_string())),
            }
        }
    }

    fn status_bar(&mut self, ui: &mut Ui) {
        crate::studio::look::zone(ui, |ui| self.status_line(ui));
    }

    fn status_line(&mut self, ui: &mut Ui) {
        use crate::render::status_rules::{AnalysisStatus, SyncStatus};
        fn sync_label(sync: SyncStatus) -> String {
            match sync {
                SyncStatus::Synced => t!("build-studio-sync-synced"),
                SyncStatus::Pending => t!("build-studio-sync-pending"),
                SyncStatus::Sent => t!("build-studio-sync-sent"),
                SyncStatus::TimedOut => t!("build-studio-sync-timed-out"),
            }
        }
        fn analysis_label(analysis: AnalysisStatus) -> String {
            match analysis {
                AnalysisStatus::NotSupported => t!("build-studio-analysis-not-supported"),
                AnalysisStatus::ProjectGenerating => t!("build-studio-analysis-project-generating"),
                AnalysisStatus::ProjectGenerationFailed => t!("build-studio-analysis-project-generation-failed"),
                AnalysisStatus::PubGetRunning => t!("build-studio-analysis-pub-get-running"),
                AnalysisStatus::PubGetFailed => t!("build-studio-analysis-pub-get-failed"),
                AnalysisStatus::DependenciesOutdated => t!("build-studio-analysis-dependencies-outdated"),
                AnalysisStatus::AnalyzerInitializing => t!("build-studio-analysis-analyzer-initializing"),
                AnalysisStatus::AnalyzerInitializationFailed => t!("build-studio-analysis-analyzer-initialization-failed"),
                AnalysisStatus::Ready => t!("build-studio-analysis-ready"),
            }
        }
        let diagnostics = self.editor.project.diagnostics();
        let line_col = hue(ui, Role::Line);
        let sep = |ui: &mut Ui| {
            let (sr, _) = ui.allocate_exact_size(vec2(6.0, 14.0), egui::Sense::hover());
            ui.painter().vline(sr.center().x, sr.y_range(), Stroke::new(1.0, line_col));
        };
        ui.horizontal_centered(|ui| {
            ui.add_space(6.0);
            ui.spacing_mut().item_spacing.x = 4.0;
            let item = |ui: &mut Ui, glyph: char, text: &str, color: Color32| {
                let icon = if glyph == LUCIDE_CIRCLE_CHECK { hue(ui, Role::Success) } else { color };
                ui.add(egui::Button::new((lucide(glyph, 12.5).color(icon), RichText::new(text).size(11.0).color(color))).frame(false))
            };
            if item(ui, LUCIDE_GIT_BRANCH, "main", hue(ui, Role::TextMuted)).on_hover_text(t!("build-studio-version-control")).clicked() {
                if self.editor.path.is_none() { self.editor.save(); }
                self.versions.open = true;
            }
            sep(ui);
            crate::editor::bottom_bar::environment(&mut self.schema, &mut self.editor, ui);
            sep(ui);
            if item(ui, LUCIDE_TERMINAL, &t!("build-studio-logs"), hue(ui, Role::TextMuted)).clicked() {
                self.dialogs.logs = !self.dialogs.logs;
            }
            sep(ui);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.label(RichText::new(t!("build-studio-status-label")).size(11.0).color(hue(ui, Role::TextMuted)));
                let (dr, _) = ui.allocate_exact_size(vec2(8.0, 8.0), egui::Sense::hover());
                let dot_col = if self.canvas.stopped { hue(ui, Role::BuildStudioYellow) } else { hue(ui, Role::Success) };
                ui.painter().circle_filled(dr.center(), 3.5, dot_col);
                let label = if self.canvas.stopped { t!("build-studio-status-stopped") } else { t!("build-studio-status-running") };
                ui.label(RichText::new(label).size(11.0).color(hue(ui, Role::Text)));
            });
            sep(ui);
            use crate::render::status_rules::AnalysisIcon;
            let sync = if self.editor.dirty_at.is_some() { SyncStatus::Pending } else { self.editor.sync_status };
            let color = if sync == SyncStatus::TimedOut { hue(ui, Role::BuildStudioYellow) } else { hue(ui, Role::TextMuted) };
            let response = match sync.icon() {
                Some(glyph) => item(ui, glyph, &sync_label(sync), color),
                None => ui.horizontal(|ui| { ui.add(egui::Spinner::new().size(11.0).color(hue(ui, Role::TextMuted))); ui.label(RichText::new(sync_label(sync)).size(11.0).color(hue(ui, Role::TextMuted))) }).inner,
            };
            response.on_hover_text(sync.tooltip());
            sep(ui);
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
                crate::editor::code::check::State::Done { errors, skipped: true, .. } => t!("build-studio-code-checked-unchanged", count = *errors),
                crate::editor::code::check::State::Done { errors, seconds, .. } => t!("build-studio-code-checked", count = *errors, seconds = format!("{seconds:.1}")),
                _ => t!("build-studio-dart-s-analyzer-checks-the").to_string(),
            };
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(14.0, 14.0), egui::Sense::hover());
                match analysis.icon() {
                    AnalysisIcon::Ready => {
                        ui.painter().circle_stroke(r.center(), 5.5, Stroke::new(1.5, hue(ui, Role::Success)));
                        ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, '\u{e06c}'.to_string(), FontId::new(8.5, egui::FontFamily::Name("lucide-light".into())), hue(ui, Role::Success));
                    }
                    AnalysisIcon::Progress => { ui.put(r, egui::Spinner::new().size(11.0).color(hue(ui, Role::TextMuted))); }
                    AnalysisIcon::Failed => { ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, LUCIDE_CIRCLE_ALERT.to_string(), FontId::new(12.5, egui::FontFamily::Name("lucide-light".into())), hue(ui, Role::BuildStudioRed)); }
                    AnalysisIcon::Unsupported => {
                        let [r8, g, b] = crate::render::status_rules::WARNING_COLOR;
                        ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, LUCIDE_CIRCLE_ALERT.to_string(), FontId::new(12.5, egui::FontFamily::Name("lucide-light".into())), Color32::from_rgb(r8, g, b));
                    }
                }
                ui.label(RichText::new(analysis_label(analysis)).size(11.0).color(hue(ui, Role::TextMuted))).on_hover_text(&analysis_tip);
            });
            if ui.add(egui::Label::new(lucide(LUCIDE_ROTATE_CW, 12.5).color(hue(ui, Role::TextMuted))).sense(egui::Sense::click())).on_hover_text(crate::render::status_rules::REFRESH_ANALYZER).clicked() {
                crate::editor::code::check::request_for_app(&mut self.local, &mut self.code_check, &mut self.editor, true, Some(ui.ctx().clone()));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(8.0);
                crate::editor::bottom_bar::issues(&mut self.schema, &mut self.editor, ui, &diagnostics);
            });
        });
    }

    fn toasts_ui(&mut self, ctx: &egui::Context) {
        crate::studio::look::over(ctx, || self.toasts(ctx));
    }

    fn toasts(&mut self, ctx: &egui::Context) {
        let t = self.editor.time;
        self.editor.toasts.retain(|x| x.1 > t);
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
                let edge = if warning { hue(ui, Role::BuildStudioToastWarningEdge) } else if error { hue(ui, Role::BuildStudioToastErrorEdge) } else { hue(ui, Role::Line) };
                ui.painter().rect(r, 8, hue(ui, Role::FormSurface), Stroke::new(1.0, edge), egui::StrokeKind::Inside);
                let lucide = |size: f32| egui::FontId::new(size, egui::FontFamily::Name("lucide-light".into()));
                let regular = egui::FontId::proportional(13.0);
                let body = hue(ui, Role::BuildStudioToastBody);
                if warning {
                    ui.painter().text(egui::pos2(r.left() + 19.0, r.top() + 23.0), egui::Align2::CENTER_CENTER, '\u{e193}'.to_string(), lucide(16.0), hue(ui, Role::BuildStudioToastWarning));
                    ui.painter().text(egui::pos2(r.left() + 38.0, r.top() + 21.0), egui::Align2::LEFT_CENTER, lines[0], egui::FontId::new(13.0, crate::render::bold_family()), hue(ui, Role::Text));
                    for (k, line) in lines.iter().skip(1).enumerate() {
                        ui.painter().text(egui::pos2(r.left() + 38.0, r.top() + 34.0 + 19.0 * k as f32), egui::Align2::LEFT_TOP, *line, regular.clone(), body);
                    }
                    let close = egui::Rect::from_center_size(egui::pos2(r.right() - 20.0, r.top() + 23.0), vec2(20.0, 20.0));
                    let resp = ui.interact(close, egui::Id::new(("toast-close", i)), egui::Sense::click());
                    ui.painter().text(close.center(), egui::Align2::CENTER_CENTER, '\u{e1b2}'.to_string(), lucide(14.0), if resp.hovered() { hue(ui, Role::Text) } else { hue(ui, Role::TextMuted) });
                    if resp.clicked() { closed = Some(i); }
                    let docs = egui::Rect::from_min_size(egui::pos2(r.left() + 38.0, r.bottom() - 37.0), vec2(94.0, 27.0));
                    let resp = ui.interact(docs, egui::Id::new(("toast-docs", i)), egui::Sense::click());
                    ui.painter().rect_filled(docs, 6, if resp.hovered() { hue(ui, Role::BuildStudioToastDocsHover) } else { hue(ui, Role::BuildStudioToastDocs) });
                    ui.painter().text(docs.center(), egui::Align2::CENTER_CENTER, t!("build-studio-layout-docs"), regular.clone(), hue(ui, Role::BuildStudioToastDocsText));
                    if resp.clicked() { ui.ctx().open_url(egui::OpenUrl::new_tab("https://docs.flutterflow.io/resources/ui/widgets/layout-elements/")); }
                } else {
                    let x = if error { r.left() + 38.0 } else { r.left() + 16.0 };
                    if error {
                        ui.painter().text(egui::pos2(r.left() + 19.0, r.top() + 21.5), egui::Align2::CENTER_CENTER, '\u{e077}'.to_string(), lucide(16.0), hue(ui, Role::BuildStudioToastError));
                    }
                    for (k, line) in lines.iter().enumerate() {
                        ui.painter().text(egui::pos2(x, r.top() + 21.5 + 19.0 * k as f32), egui::Align2::LEFT_CENTER, *line, regular.clone(), hue(ui, Role::Text));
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

    fn ui(&mut self, ctx: &egui::Context, shell: &mut Shell) {
        self.0.draw_build(ctx, shell);
    }

    fn undo(&mut self) { self.0.editor.do_undo(); }
    fn redo(&mut self) { self.0.editor.do_redo(); }
    fn dirty(&self) -> bool {
        self.0.editor.dirty_at.is_some() || self.0.design.dirty() || self.0.screens.dirty()
    }
    fn save(&mut self, _dirs: &ProjectDirs) -> ModuleResult { self.0.editor.write_project() }

    fn receive(&mut self, message: fullapp_module::ModuleMessage, _shell: &mut Shell) -> ModuleResult {
        let fullapp_module::ModuleMessage::ImportDesign(transfer) = message else {
            return Err("Build expects a Design frame.".into());
        };
        self.0.import_design(transfer)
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
    pub fn import_design(&mut self, transfer: fullapp_module::design::DesignFrame) -> ModuleResult {
        let design: fullapp_module::design::model::Design = serde_json::from_str(&transfer.document).map_err(|error| error.to_string())?;
        let (page, theme, warnings) = crate::import::design::convert(&self.editor.project, &design, transfer.frame, &transfer.sizes)?;
        let Some(source) = design.frames.iter().find(|source| source.id == transfer.frame) else {
            return Err("The Design frame no longer exists.".into());
        };
        self.editor.editing = Editing::Page(page.id);
        self.editor.selected = None;
        self.canvas.custom_device = Some([source.w, source.h]);
        self.canvas.landscape = false;
        self.canvas.zoom = None;
        self.editor.project.step(|p| {
            crate::core::project_setting::design::reference_size(page.id).set(p, format!("{},{}", source.w, source.h));
            p.pages.push(page);
            p.theme = theme;
        });
        self.editor.dirty_at = Some(self.editor.time);
        self.design_import_warnings = warnings;
        self.editor.left = LeftTab::Pages;
        self.editor.toast(t!("build-studio-design-added-as-an-editable"));
        Ok(())
    }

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
        let others = self.design.dirty() || self.screens.dirty();
        self.flush_build(force_build_save, others)?;
        if let Some(dirs) = ProjectDirs::from_path(self.editor.path.as_deref()) {
            self.design.save(&dirs)?;
            self.screens.save(&dirs)?;
        }
        Ok(())
    }

    pub fn close_project(&mut self, force_build_save: bool) -> bool {
        if let Err(error) = self.flush_project(force_build_save) {
            self.editor.toast(error);
            return false;
        }
        Build(self).close();
        self.design.close();
        self.screens.close();
        self.view = View::Dashboard;
        true
    }

    pub fn project_path(&self) -> Option<&std::path::Path> {
        self.editor.path.as_deref().filter(|_| !self.editor.no_save)
    }

    pub fn receive_studio_message(&mut self, to: ModuleId, message: fullapp_module::ModuleMessage, shell: &mut Shell) -> ModuleResult {
        match (to, message) {
            (ModuleId::Build, message) => Build(self).receive(message, shell),
            (ModuleId::Design, message) => {
                let themed = matches!(message, fullapp_module::ModuleMessage::ApplyTheme(_));
                let result = self.design.receive(message, shell);
                if result.is_ok() && themed {
                    self.editor.toast(t!("build-studio-theme-shared"));
                }
                result
            }
            (ModuleId::Screen, fullapp_module::ModuleMessage::Screenshot(capture)) => {
                self.screens.receive(fullapp_module::ModuleMessage::Screenshot(capture), shell)?;
                self.editor.left = LeftTab::Screens;
                self.editor.toast(t!("build-studio-screenshot-added"));
                Ok(())
            }
            (ModuleId::Screen, message) => self.screens.receive(message, shell),
        }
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
                Request::Activate(ModuleId::Design) => {
                    self.editor.left = LeftTab::Design;
                    Ok(())
                }
                Request::Activate(ModuleId::Screen) => {
                    self.editor.left = LeftTab::Screens;
                    Ok(())
                }
                Request::Send { to, message } => self.receive_studio_message(to, message, shell),
                Request::Preferences(id) => {
                    self.agent_preferences = Some(id);
                    ctx.request_repaint();
                    Ok(())
                }
                Request::FocusProvider => {
                    let viewport_w = ctx.content_rect().width();
                    self.layout.set_open(
                        crate::studio::layout::Pane::Provider,
                        &mut self.ai.open,
                        true,
                        viewport_w,
                    );
                    self.ai.setup = false;
                    self.ai.thread_list_open = false;
                    self.ai.focus_composer = true;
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
                Request::ToggleLight => {
                    self.dashboard.light = !self.dashboard.light;
                    ctx.request_repaint();
                    Ok(())
                }
                Request::Undo => {
                    match self.editor.left {
                        LeftTab::Design => self.design.undo(),
                        LeftTab::Screens => self.screens.undo(),
                        _ => Build(self).undo(),
                    }
                    Ok(())
                }
                Request::Redo => {
                    match self.editor.left {
                        LeftTab::Design => self.design.redo(),
                        LeftTab::Screens => self.screens.redo(),
                        _ => Build(self).redo(),
                    }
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
        crate::dashboard::account::poll(&mut self.dashboard, &mut self.editor);
        if self.dashboard.account.gate() {
            crate::dashboard::account::show(&mut self.dashboard, ctx);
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
        crate::studio::look::set_light(ctx, self.dashboard.light);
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

    pub fn dashboard_title_bar(&mut self, ui: &mut Ui) {
        let full = ui.max_rect();
        let viewport_w = ui.ctx().content_rect().width();
        let inset = fullapp_platform::native_window::title_bar_inset(ui.ctx());
        let ws_open = crate::studio::layout::is_workspace_open(self, viewport_w);
        let [line, raised, text, muted, faint, hover] = fullapp_theme::colors(ui, [
            Role::Line, Role::SurfaceRaised, Role::Text, Role::TextMuted, Role::TextFaint, Role::Hover,
        ]);

        let right_zone_left = if ws_open {
            let left_w = self.layout.workspace_width;
            let top_l = egui::Rect::from_min_max(full.min, egui::pos2(full.left() + left_w, full.bottom()));
            let mut lrow = fullapp_ui::chrome::toolbar_row(ui, top_l, false, "dash_workspace_top");
            lrow.add_space(10.0 + inset);

            let (rect, response) = lrow.allocate_exact_size(vec2(24.0, 24.0), egui::Sense::click());
            let home_tip = t!("build-studio-brand-home");
            response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &home_tip));
            if response.hovered() {
                lrow.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                lrow.painter().rect_filled(rect, CornerRadius::same(5), hover);
            }
            let fbox = egui::Rect::from_center_size(rect.center(), vec2(18.0, 18.0));
            crate::studio::layout::paint_brand_f_box(lrow.painter(), fbox, line);
            if response.on_hover_text(home_tip).clicked() {
                self.dashboard.page = crate::dashboard::Page::Projects;
            }

            let arr_bounds = egui::Rect::from_min_max(egui::pos2(rect.right() + 4.0, top_l.top()), egui::pos2(top_l.right() - 6.0, top_l.bottom()));
            let mut arow = fullapp_ui::chrome::toolbar_row(ui, arr_bounds, true, "dash_workspace_arrows");
            arow.spacing_mut().item_spacing.x = 2.0;
            let (redo_r, _) = arow.allocate_exact_size(vec2(22.0, 22.0), egui::Sense::hover());
            crate::studio::layout::paint_arrow_right(arow.painter(), redo_r.center(), faint);
            let can_back = self.dashboard.page != crate::dashboard::Page::Projects;
            let (undo_r, undo_resp) = arow.allocate_exact_size(vec2(22.0, 22.0), if can_back { egui::Sense::click() } else { egui::Sense::hover() });
            if can_back && undo_resp.hovered() { arow.painter().rect_filled(undo_r, CornerRadius::same(5), hover); }
            crate::studio::layout::paint_arrow_left(arow.painter(), undo_r.center(), if !can_back { faint } else if undo_resp.hovered() { text } else { muted });
            if can_back && undo_resp.clicked() {
                self.dashboard.page = crate::dashboard::Page::Projects;
            }

            ui.ctx().data_mut(|d| {
                d.insert_temp(egui::Id::new("brand_f_rect"), fbox);
                d.insert_temp(egui::Id::new("undo_arrow_rect"), undo_r);
                d.insert_temp(egui::Id::new("redo_arrow_rect"), redo_r);
            });
            ui.painter().vline(top_l.right() - 0.5, top_l.y_range(), Stroke::new(1.0, line));
            top_l.right()
        } else {
            ui.ctx().data_mut(|d| {
                d.remove::<egui::Rect>(egui::Id::new("brand_f_rect"));
                d.remove::<egui::Rect>(egui::Id::new("undo_arrow_rect"));
                d.remove::<egui::Rect>(egui::Id::new("redo_arrow_rect"));
            });
            full.left() + inset + 8.0
        };

        let bounds = egui::Rect::from_min_max(egui::pos2(right_zone_left, full.top()), full.max);
        let mut right = fullapp_ui::chrome::toolbar_row(ui, bounds, true, "dash_tools");
        right.spacing_mut().item_spacing.x = 4.0;
        right.add_space(6.0);

        let icon_btn = |ui: &mut Ui, glyph: char, label: &str| -> egui::Response {
            let (r, resp) = ui.allocate_exact_size(vec2(24.0, 24.0), egui::Sense::click());
            if resp.hovered() { ui.painter().rect_filled(r, CornerRadius::same(5), hover); }
            ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, glyph.to_string(),
                FontId::new(13.5, egui::FontFamily::Name("lucide-light".into())), if resp.hovered() { text } else { muted });
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
            resp.on_hover_text(label)
        };

        let notif_label = t!("build-dashboard-notifications");
        let notif = icon_btn(&mut right, crate::dashboard::glyph::BELL, &notif_label);
        egui::Popup::menu(&notif).show(|ui| {
            ui.set_max_width(240.0);
            ui.label(RichText::new(&notif_label).strong().size(12.0));
            ui.label(RichText::new(t!("build-dashboard-notifications-empty")).size(11.5).color(muted));
        });

        let theme_glyph = if self.dashboard.light { crate::dashboard::glyph::MOON } else { crate::dashboard::glyph::SUN };
        if icon_btn(&mut right, theme_glyph, &t!("build-dashboard-toggle-appearance")).clicked() {
            self.dashboard.light = !self.dashboard.light;
            self.dashboard.appearance = if self.dashboard.light { crate::dashboard::Appearance::Light } else { crate::dashboard::Appearance::Dark };
        }
        if icon_btn(&mut right, crate::dashboard::glyph::HELP, &t!("build-dashboard-help-support")).clicked() {
            right.ctx().open_url(egui::OpenUrl::new_tab(crate::brand::REPOSITORY));
        }

        let (sep_r, _) = right.allocate_exact_size(vec2(6.0, 16.0), egui::Sense::hover());
        right.painter().vline(sep_r.center().x, sep_r.y_range(), Stroke::new(1.0, line));

        let (tog_r, tog_resp) = right.allocate_exact_size(vec2(28.0, 23.0), egui::Sense::click());
        if ws_open {
            right.painter().rect_filled(tog_r, CornerRadius::same(6), raised);
        } else if tog_resp.hovered() {
            right.painter().rect_filled(tog_r, CornerRadius::same(6), hover);
        }
        right.painter().rect_stroke(tog_r, CornerRadius::same(6), Stroke::new(1.0, line), egui::StrokeKind::Inside);
        crate::studio::layout::paint_pane_icon(right.painter(), tog_r.center(), crate::studio::layout::Pane::Workspace, if ws_open || tog_resp.hovered() { text } else { muted });
        let ws_tip = t!("build-studio-toggle-workspace");
        tog_resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, ws_open, &ws_tip));
        if tog_resp.on_hover_text(ws_tip).clicked() {
            self.layout.workspace_open = !self.layout.workspace_open;
        }

        let left_bounds = egui::Rect::from_min_max(bounds.min, egui::pos2(right.min_rect().left(), bounds.bottom()));
        let mut ltitle = fullapp_ui::chrome::toolbar_row(ui, left_bounds, false, "dash_crumb");
        ltitle.add_space(10.0);
        let page_title = match self.dashboard.page {
            crate::dashboard::Page::Projects => t!("build-dashboard-projects"),
            crate::dashboard::Page::New => t!("build-studio-new"),
            crate::dashboard::Page::Templates | crate::dashboard::Page::TemplateDetail => t!("build-dashboard-templates"),
            crate::dashboard::Page::Resources => t!("build-dashboard-resources"),
            crate::dashboard::Page::Account => t!("build-dashboard-account"),
            crate::dashboard::Page::Billing => t!("build-dashboard-billing"),
        };
        ltitle.label(RichText::new(page_title).font(FontId::new(12.0, crate::render::bold_family())).color(text));
    }

    pub fn title_bar(&mut self, ui: &mut Ui, build: bool, studios: impl FnOnce(&mut Self, &mut Ui)) {
        let full = ui.max_rect();
        let viewport_w = ui.ctx().content_rect().width();
        let inset = fullapp_platform::native_window::title_bar_inset(ui.ctx());
        let ws_open = self.layout.is_open(crate::studio::layout::Pane::Workspace, self.ai.open, viewport_w);
        let [line, text, muted, faint, hover] = fullapp_theme::colors(ui, [
            Role::Line, Role::Text, Role::TextMuted, Role::TextFaint, Role::Hover,
        ]);

        let right_zone_left = if ws_open {
            let left_w = self.layout.workspace_width;
            let top_l = egui::Rect::from_min_max(full.min, egui::pos2(full.left() + left_w, full.bottom()));
            let mut lrow = fullapp_ui::chrome::toolbar_row(ui, top_l, false, "workspace_top");
            lrow.add_space(10.0 + inset);

            // FullApp monochrome F logo ONLY (black box, white F)
            let (rect, response) = lrow.allocate_exact_size(vec2(24.0, 24.0), egui::Sense::click());
            let back = t!("build-studio-brand-home");
            response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &back));
            if response.hovered() {
                lrow.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                lrow.painter().rect_filled(rect, CornerRadius::same(5), hover);
            }
            let fbox = egui::Rect::from_center_size(rect.center(), vec2(18.0, 18.0));
            crate::studio::layout::paint_brand_f_box(lrow.painter(), fbox, line);
            if response.on_hover_text(back).clicked() {
                self.outbox.push(Request::Dashboard);
            }

            // Straight horizontal Undo / Redo arrows inside Workspace top zone
            let arr_bounds = egui::Rect::from_min_max(egui::pos2(rect.right() + 4.0, top_l.top()), egui::pos2(top_l.right() - 6.0, top_l.bottom()));
            let mut arow = fullapp_ui::chrome::toolbar_row(ui, arr_bounds, true, "workspace_arrows");
            arow.spacing_mut().item_spacing.x = 2.0;
            let can_redo = self.editor.project.can_redo();
            let (redo_r, redo_resp) = arow.allocate_exact_size(vec2(22.0, 22.0), if can_redo { egui::Sense::click() } else { egui::Sense::hover() });
            if can_redo && redo_resp.hovered() { arow.painter().rect_filled(redo_r, CornerRadius::same(5), hover); }
            crate::studio::layout::paint_arrow_right(arow.painter(), redo_r.center(), if !can_redo { faint } else if redo_resp.hovered() { text } else { muted });
            if can_redo && redo_resp.on_hover_text(t!("build-studio-redo-z")).clicked() {
                self.outbox.push(Request::Redo);
            }
            let can_undo = self.editor.project.can_undo();
            let (undo_r, undo_resp) = arow.allocate_exact_size(vec2(22.0, 22.0), if can_undo { egui::Sense::click() } else { egui::Sense::hover() });
            if can_undo && undo_resp.hovered() { arow.painter().rect_filled(undo_r, CornerRadius::same(5), hover); }
            crate::studio::layout::paint_arrow_left(arow.painter(), undo_r.center(), if !can_undo { faint } else if undo_resp.hovered() { text } else { muted });
            let undo = undo_resp.on_hover_text(if can_undo { t!("build-studio-undo-changes-z") } else { t!("build-studio-undo-changes-history") });
            if can_undo && undo.clicked() {
                self.outbox.push(Request::Undo);
            }
            undo.context_menu(|ui| {
                ui.label(RichText::new(t!("build-studio-edit-history")).strong());
                ui.separator();
                if can_undo {
                    if ui.button(t!("build-studio-undo-changes")).clicked() { self.outbox.push(Request::Undo); ui.close(); }
                } else {
                    ui.add_enabled(false, egui::Button::new(t!("build-studio-nothing-to-undo")));
                }
                if can_redo {
                    if ui.button(t!("build-studio-redo")).clicked() { self.outbox.push(Request::Redo); ui.close(); }
                }
            });

            // Vertical divider seamlessly aligned with Workspace's right edge / Provider's left edge
            ui.ctx().data_mut(|d| {
                d.insert_temp(egui::Id::new("brand_f_rect"), fbox);
                d.insert_temp(egui::Id::new("undo_arrow_rect"), undo_r);
                d.insert_temp(egui::Id::new("redo_arrow_rect"), redo_r);
            });
            ui.painter().vline(top_l.right() - 0.5, top_l.y_range(), Stroke::new(1.0, line));
            top_l.right()
        } else {
            // When Workspace is retracted, both the F logo and the 2 arrows disappear with Workspace
            ui.ctx().data_mut(|d| {
                d.remove::<egui::Rect>(egui::Id::new("brand_f_rect"));
                d.remove::<egui::Rect>(egui::Id::new("undo_arrow_rect"));
                d.remove::<egui::Rect>(egui::Id::new("redo_arrow_rect"));
            });
            full.left() + inset + 8.0
        };

        let mut bounds = egui::Rect::from_min_max(egui::pos2(right_zone_left, full.top()), full.max);
        if build {
            let mut right = fullapp_ui::chrome::toolbar_row(ui, bounds, true, "build_tools");
            self.build_toolbar_right(&mut right);
            bounds.max.x = right.min_rect().left();
        }
        let mut row = fullapp_ui::chrome::toolbar_row(ui, bounds, false, "modules");
        row.add_space(5.0);
        studios(self, &mut row);
    }

    pub fn sync_ai_config(&mut self) {
        let active_from_sel = fullapp_agent::provider::ProviderId::from_index(self.ai.sel);
        if self.ai.config.active != active_from_sel {
            self.ai.config.active = active_from_sel;
        }
        if self.last_synced_ai_config.as_ref() != Some(&self.ai.config) {
            self.design.set_ai_config(self.ai.config.clone());
            self.screens.set_ai_config(self.ai.config.clone());
            self.last_synced_ai_config = Some(self.ai.config.clone());
        }
        self.design.set_ai_probes(self.ai.probes());
    }

    fn drain_external_provider_logs(&mut self) {
        let mut logs = self.design.take_provider_log();
        logs.extend(self.screens.take_provider_log());
        if !logs.is_empty() {
            {
                let mut chat = self.ai.chat.lock().unwrap();
                for (is_error, text) in logs {
                    let role = if is_error {
                        crate::ai::builder::Role::Error
                    } else {
                        crate::ai::builder::Role::Agent
                    };
                    chat.push(crate::ai::builder::line(role, text));
                }
            }
            self.ai.sync_active_thread();
        }
    }

    pub fn draw_ui(&mut self, ctx: &egui::Context) {
        if !self.begin_frame(ctx) {
            return;
        }
        if !self.ai.checked && !self.offline {
            crate::ai::builder::check_all(&mut self.ai, ctx);
        } else if !self.offline {
            let interval = self.ai.config.runtime.health_check_interval_secs;
            if interval > 0 && !*self.ai.checking.lock().unwrap() {
                let due = self.ai.checked_at.lock().unwrap().is_some_and(|at| at.elapsed().as_secs() >= interval);
                if due {
                    crate::ai::builder::check_all(&mut self.ai, ctx);
                }
            }
        }
        self.sync_ai_config();
        let mut shell = Shell::new(self.dashboard.light);
        if !self.creating() {
            if self.view == View::Editor {
                self.dispatch_shell(ctx, &mut shell);
                self.design.tick(ctx, &mut shell);
                self.screens.tick(ctx, &mut shell);
                self.drain_external_provider_logs();
            }
            self.shortcuts(ctx);
        }
        self.run_preview_actions(ctx);
        self.after_input(ctx);
        let light = self.dashboard.light;
        fullapp_ui::chrome::sync_studio_visuals(ctx, light.then_some(light_visuals as fn(&egui::Visuals) -> egui::Visuals));
        fullapp_ui::chrome::title_bar(ctx, hue(ctx, Role::SurfacePanel), light, |ui| {
            if self.view == View::Dashboard {
                self.dashboard_title_bar(ui);
            } else {
                self.title_bar(ui, true, |app, row| Build(app).toolbar(row, &mut shell));
            }
        });
        match self.view {
            View::Dashboard => self.dashboard_ui(ctx),
            View::Editor => Build(self).ui(ctx, &mut shell),
        }
        self.overlays(ctx, true);
        self.draw_agent_preferences(ctx, &mut shell);
        self.sync_ai_config();
        self.end_frame(ctx);
        self.dispatch_shell(ctx, &mut shell);
        self.finish_frame(ctx, true);
    }

    pub fn handle_window_close(&mut self, ctx: &egui::Context) {
        if ctx.input(|input| input.viewport().close_requested()) {
            let editing = self.view == View::Editor;
            if (editing || self.editor.dirty_at.is_some() || self.design.dirty() || self.screens.dirty()) && !self.close_project(editing) {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                ctx.request_repaint();
            }
        }
    }

    pub fn agents_panel(&mut self, ui: &mut Ui) {
        crate::ai::builder::agents_panel(&mut self.local, &mut self.ai, &mut self.editor, ui);
    }

    fn draw_agent_preferences(&mut self, ctx: &egui::Context, _shell: &mut Shell) {
        let Some(studio) = self.agent_preferences else { return };
        let response = crate::studio::look::over(ctx, || egui::Modal::new(egui::Id::new("fullapp-agent-preferences")).show(ctx, |ui| {
            ui.set_width(760.0);
            ui.heading(t!("build-studio-agents-and-api-keys"));
            ui.separator();
            egui::ScrollArea::vertical().id_salt("fullapp-unified-ai-providers")
                .max_height((ctx.content_rect().height() - 190.0).max(280.0))
                .show(ui, |ui| self.agents_panel(ui));
            ui.separator();
            ui.button(t!("done")).clicked()
        }));
        self.agent_preferences = (!response.inner && !response.should_close()).then_some(studio);
    }

    pub fn before_frame(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        if !self.editor.no_save { crate::render::media::set_project_file(self.editor.path.as_deref()); }
        if self.screenshot.is_none() {
            if let Some(storage) = frame.storage_mut() { self.sync_palette_view(storage); }
        }
        fullapp_platform::sound::update(ctx);
        fullapp_platform::native_window::update(frame, ctx, matches!(self.view, View::Editor | View::Dashboard));
    }

    pub fn after_frame(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        crate::studio::desktop_theme::apply(frame, ctx, self.dashboard.light);
        if !cfg!(test) {
            let (path, project_id) = if self.editor.no_save || self.editor.path.is_none() || self.screenshot.is_some() {
                (None, None)
            } else {
                let id = crate::core::project_setting::cloud_backup::get(&self.editor.project);
                let missing_file = self.editor.path.as_ref().is_some_and(|path| !path.exists());
                if !crate::core::project_setting::cloud_backup::is_valid(&id) && self.editor.dirty_at.is_none() && missing_file {
                    if self.editor.write_project().is_err() {
                        self.editor.dirty_at = Some(self.editor.time);
                    }
                }
                let path = self.editor.path.clone();
                let id = crate::core::project_setting::cloud_backup::get(&self.editor.project);
                let project_id = crate::core::project_setting::cloud_backup::is_valid(&id).then_some(id);
                (path, project_id)
            };
            let (restored, reload) = {
                let crate::dashboard::Dashboard { cloud, account, .. } = &mut self.dashboard;
                cloud.tick(ctx, account, path.as_deref(), project_id.as_deref());
                let restored = cloud.poll(ctx);
                (restored, cloud.take_reload())
            };
            if let Some(restored) = restored {
                let name = restored.file_name().and_then(|name| name.to_str()).unwrap_or_default().to_string();
                self.reload_projects();
                self.toast(t!("build-dashboard-cloud-restored", name = name));
            } else if reload {
                self.reload_projects();
            }
        }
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
            self.rail_order.flush(storage);
            self.backend_order.flush(storage);
            self.palette.preferences.flush(storage);
        }
    }

    pub fn draw_build(&mut self, ctx: &egui::Context, shell: &mut Shell) {
        self.test_mode_sync(ctx);
        let viewport_w = ctx.content_rect().width();
        if ctx.data_mut(|d| d.remove_temp::<bool>(egui::Id::new("canvas_toggle_focus"))).unwrap_or(false) {
            self.layout.toggle_focus(&mut self.ai.open, viewport_w);
        }
        ctx.data_mut(|d| d.insert_temp(egui::Id::new("canvas_focus_active"), self.layout.focused()));
        egui::TopBottomPanel::bottom("status")
            .exact_height(crate::studio::layout::STATUS_BAR_HEIGHT)
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(hue(ctx, Role::SurfacePanel)).inner_margin(egui::Margin::ZERO))
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                ui.painter().hline(rect.x_range(), rect.top() + 0.5, Stroke::new(1.0, hue(ui, Role::Line)));
                self.status_bar(ui);
            });
        if self.preview.running.is_some() && self.preview.kind == PreviewKind::Preview {
            egui::CentralPanel::default().frame(egui::Frame::new().fill(hue(ctx, Role::BgWindow))).show(ctx, |ui| crate::editor::canvas::preview(&mut self.canvas, &mut self.preview, &mut self.dart_preview, &mut self.editor, ui));
        } else {
            // 1. Workspace global sidebar (open or 28px retracted strip)
            crate::studio::layout::workspace_panel(self, ctx);

            // 2. Provider panel (open or 28px retracted strip), BEFORE the vertical icon rail
            crate::ai::builder::dock(self, ctx);

            // 3. Icons-only vertical project rail (40px, never expandable)
            egui::SidePanel::left("rail")
                .exact_width(crate::studio::layout::RAIL_WIDTH)
                .resizable(false)
                .show_separator_line(false)
                .frame(egui::Frame::new().fill(hue(ctx, Role::SurfacePanel)).inner_margin(egui::Margin::ZERO))
                .show(ctx, |ui| {
                    let full = ui.max_rect();
                    crate::editor::left::rail(self, ui);
                    ui.painter().vline(full.right() - 0.5, full.y_range(), Stroke::new(1.0, hue(ui, Role::Line)));
                });

            if !crate::editor::canvas::workspace::is_builder_tab(self.editor.left) {
                egui::CentralPanel::default().frame(egui::Frame::new().fill(hue(ctx, Role::BgWindow))).show(ctx, |ui| crate::editor::canvas::workspace::page(self, ui, shell));
            } else {
                // 4. Contextual left panel (open or 28px retracted strip)
                let code_open = self.editor.file_editor.path.as_ref().is_some_and(|path| self.editor.project.custom_code.iter()
                    .any(|f| !crate::editor::data::sources::is_server(f) && crate::editor::data::sources::source_path(f) == *path));
                let explorer = self.editor.left == LeftTab::Pages && !code_open;
                let split = explorer && crate::editor::left::explorer_separated(ctx);
                let palette = matches!(self.editor.left, LeftTab::Palette | LeftTab::Components) && !code_open;
                let theme = self.editor.left == LeftTab::Theme && !code_open;
                let left_title = crate::studio::layout::left_panel_title(self.editor.left, crate::editor::code::file_editor::active(self));

                if self.layout.is_open(crate::studio::layout::Pane::Left, self.ai.open, viewport_w) {
                    let panel_id = if code_open { "left_code" } else if split { "left_explorer_split" } else if explorer { "left_explorer" } else if palette { "left_palette" } else if theme { "left_theme" } else { "left" };
                    let default_w = if code_open { 300.0 } else { self.layout.left_width };
                    let left_resp = egui::SidePanel::left(panel_id)
                        .default_width(default_w)
                        .width_range(crate::studio::layout::LEFT_MIN..=crate::studio::layout::LEFT_MAX)
                        .show_separator_line(false)
                        .frame(egui::Frame::new().fill(hue(ctx, Role::SurfacePanel)).inner_margin(egui::Margin::ZERO))
                        .show(ctx, |ui| {
                            let full = ui.max_rect();
                            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("left_panel_rect"), full));
                            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                            if crate::studio::layout::panel_header(ui, "left_panel", &left_title, None) {
                                self.layout.set_open(crate::studio::layout::Pane::Left, &mut self.ai.open, false, viewport_w);
                            }
                            let bounds = egui::Rect::from_min_max(egui::pos2(full.left(), ui.cursor().top()), egui::pos2(full.right() - 1.0, full.bottom()));
                            let mut content = ui.new_child(egui::UiBuilder::new().id_salt("content").max_rect(bounds));
                            content.set_clip_rect(bounds);
                            crate::editor::left::panel(self, &mut content);
                            ui.allocate_rect(bounds, egui::Sense::hover());
                            ui.painter().vline(full.right() - 0.5, full.y_range(), Stroke::new(1.0, hue(ui, Role::Line)));
                        });
                    if !code_open {
                        self.layout.left_width = left_resp.response.rect.width().clamp(crate::studio::layout::LEFT_MIN, crate::studio::layout::LEFT_MAX);
                    }
                } else {
                    let out = crate::studio::layout::retracted_strip_panel(
                        ctx,
                        "left_strip",
                        false,
                        crate::studio::layout::Pane::Left,
                        &left_title,
                        None,
                    );
                    if out.opened {
                        self.layout.set_open(crate::studio::layout::Pane::Left, &mut self.ai.open, true, viewport_w);
                    }
                }

                if crate::editor::code::file_editor::active(self) {
                    egui::CentralPanel::default().frame(egui::Frame::new().fill(hue(ctx, Role::BgWindow)).inner_margin(egui::Margin { left: 0, right: 8, top: 0, bottom: 6 })).show(ctx, |ui| crate::editor::code::file_editor::workspace(&mut self.local, &mut self.schema, &mut self.dart_preview, &mut self.code_check, &mut self.editor, ui));
                } else {
                    // 6. Properties right panel (open or 28px retracted strip)
                    if self.layout.is_open(crate::studio::layout::Pane::Properties, self.ai.open, viewport_w) {
                        let prop_resp = egui::SidePanel::right("right")
                            .default_width(self.right_panel_width.unwrap_or(self.layout.properties_width))
                            .width_range(self.right_panel_width.map(|w| w..=w).unwrap_or(crate::studio::layout::PROPERTIES_MIN..=crate::studio::layout::PROPERTIES_MAX))
                            .show_separator_line(false)
                            .frame(egui::Frame::new().fill(hue(ctx, Role::SurfacePanel)).inner_margin(egui::Margin::ZERO))
                            .show(ctx, |ui| {
                                let full = ui.max_rect();
                                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                                if crate::studio::layout::panel_header(ui, "props_panel", &t!("build-studio-properties"), None) {
                                    self.layout.set_open(crate::studio::layout::Pane::Properties, &mut self.ai.open, false, viewport_w);
                                }
                                let bounds = egui::Rect::from_min_max(egui::pos2(full.left() + 1.0, ui.cursor().top()), full.max);
                                let mut content = ui.new_child(egui::UiBuilder::new().id_salt("content").max_rect(bounds));
                                content.set_clip_rect(bounds);
                                crate::editor::property::panel(self, &mut content);
                                ui.allocate_rect(bounds, egui::Sense::hover());
                                ui.painter().vline(full.left() + 0.5, full.y_range(), Stroke::new(1.0, hue(ui, Role::Line)));
                            });
                        if self.right_panel_width.is_none() {
                            self.layout.properties_width = prop_resp.response.rect.width().clamp(crate::studio::layout::PROPERTIES_MIN, crate::studio::layout::PROPERTIES_MAX);
                        }
                    } else {
                        let out = crate::studio::layout::retracted_strip_panel(
                            ctx,
                            "props_strip",
                            true,
                            crate::studio::layout::Pane::Properties,
                            &t!("build-studio-properties"),
                            None,
                        );
                        if out.opened {
                            self.layout.set_open(crate::studio::layout::Pane::Properties, &mut self.ai.open, true, viewport_w);
                        }
                    }

                    // 5. Center Preview / Canvas
                    if self.page_overview.open && self.editor.left == LeftTab::Pages {
                        egui::CentralPanel::default().frame(egui::Frame::new().fill(hue(ctx, Role::BgWindow)).inner_margin(egui::Margin::ZERO)).show(ctx, |ui| crate::editor::canvas::page_overview::panel(&mut self.canvas, &mut self.page_overview, &mut self.editor, ui));
                    } else {
                        egui::CentralPanel::default().frame(egui::Frame::new().fill(hue(ctx, Role::BgWindow)).inner_margin(egui::Margin::ZERO)).show(ctx, |ui| crate::editor::canvas::editor(&mut self.ai, &mut self.schema, &mut self.canvas, &mut self.preview, &mut self.editor, ui));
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
            let warnings = &self.design_import_warnings;
            let response = crate::studio::look::over(ctx, || egui::Modal::new(egui::Id::new("design-import-warnings")).show(ctx, |ui| {
                ui.set_width(480.0);
                ui.heading(t!("build-studio-design-transfer-details"));
                egui::ScrollArea::vertical().max_height(340.0).show(ui, |ui| {
                    for warning in warnings { ui.label(warning); }
                });
                ui.button(t!("done")).clicked()
            }));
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
                Ok(()) => {}
            }
        }
        self.shut_down();
    }

    pub fn shut_down(&mut self) {
        self.local.stop_all();
        self.dart_preview.stop();
        self.ai.stop();
        self.test_live = None;
        self.design.close();
        self.screens.close();
    }
}

impl eframe::App for FlowApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.before_frame(ctx, frame);
        self.draw_ui(ctx);
        self.handle_window_close(ctx);
        self.after_frame(ctx, frame);
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.save_preferences(storage);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        FlowApp::on_exit(self);
    }
}

pub fn section_title(ui: &mut Ui, t: &str) {
    ui.add_space(6.0);
    ui.label(RichText::new(t.to_uppercase()).size(11.5).color(hue(ui, Role::TextMuted)).strong());
    ui.add_space(2.0);
}

pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(hue(ui, Role::SurfacePanel))
        .stroke(Stroke::new(1.0, hue(ui, Role::Line)))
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
pub mod layout;
pub mod look;
pub mod window;
#[cfg(test)]
mod tests;
