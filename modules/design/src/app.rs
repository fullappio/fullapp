//! Application state, update loop, undo/redo, shortcuts and actions.

use std::collections::HashMap;
use std::sync::Arc;

use egui::{vec2, Color32, Context, Key, Modifiers, Pos2, Rect, Vec2};

use crate::ai;
use crate::generator;
use crate::model::*;
use crate::storage::{self, Settings};
use crate::theme;

/// Zoom range of the original canvas (sub_b9800 / sub_ffffd0 clamp with 0.05 and 4.5).
pub const ZOOM_MIN: f32 = 0.05;
pub const ZOOM_MAX: f32 = 4.5;
pub const ZOOM_STEP: f32 = 1.25; // estimated: the original's Zoom In/Out factor wasn't found
/// Fit-to-rect constants (sub_1000570).
pub const FIT_PADDING_FRACTION: f32 = 0.32;
pub const FIT_PADDING_MAX: f32 = 96.0;
pub const FIT_MAX_ZOOM: f32 = 1.05;
pub const FIT_MIN_ZOOM_DELTA: f32 = 0.02;
pub const FIT_MIN_ZOOM_RATIO: f32 = 0.07;
pub const FIT_MIN_MOVE_PX: f32 = 8.0;
pub const UNDO_DEPTH: usize = 100; // estimated
/// Camera glide when another frame is picked: filmed on the original (60 fps screen
/// recording of a pick in the Frames list, MECHANICS.md §12): an ease-out cubic,
/// 1 − (1 − t)³, lasting 0.34 s (best fit, 4.7 px rms over 16 frames). The original's
/// spring camera (sub_fff034: stiffness 121, damping 22) belongs to the AI-agent follow mode
/// and is not what a frame pick uses.
pub const CAM_GLIDE_SECS: f64 = 0.34;
/// Room the fit leaves for the floating chrome: the top bar (52 px) and the prompt box with
/// its margin (116 px). Measured: a 440×956 frame fits at 56 % in a 900 px high window and at
/// 48 % in an 816 px one, a 440×1281 frame at 38 % in an 844 px one — all three give
/// (height − 168 − 2·96) / frame height. The frame is centred in the whole canvas.
pub const FIT_CHROME_Y: f32 = 168.0;

/// A camera move in progress: from where, to where, since when.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraGlide {
    pub zoom: f32,
    pub pan: Vec2,
    pub from_zoom: f32,
    pub from_pan: Vec2,
    pub start: Option<f64>,
}

/// Ease-out cubic: fast at first, settling softly.
pub fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// Camera at `elapsed` seconds into a glide; the flag says it has arrived.
pub fn glide_at(g: &CameraGlide, elapsed: f64) -> (f32, Vec2, bool) {
    let t = (elapsed / CAM_GLIDE_SECS) as f32;
    if t >= 1.0 {
        return (g.zoom, g.pan, true);
    }
    let e = ease_out_cubic(t);
    (g.from_zoom + (g.zoom - g.from_zoom) * e, g.from_pan + (g.pan - g.from_pan) * e, false)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum View {
    Home,
    Editor,
    /// the Style Explorer: proposals made from the home prompt
    Explorer,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Undo,
    Redo,
    ZoomIn,
    ZoomOut,
    ZoomTo(f32),
    FitAll,
    FitSelection,
    NewBlankFrame,
    ToggleCanvasDark,
    ToggleAppDark,
    ToggleLeft,
    ToggleRight,
    ExportPng(bool),
    ExportPrompt,
    CopyDsl,
    CopyTheme,
    Delete,
    Duplicate,
    Copy,
    Cut,
    PasteJson(String),
    SelectAll,
    GoHome,
    OpenStudio(u64),
    BackToCanvas,
    SelectFrame(u64),
    /// bring a frame into view without changing the selection (a skeleton being generated)
    Reveal(u64),
    WrapIn(Kind),
    MoveSibling(i32),
    CreateComponent,
    Insert(Kind),
    InsertComponent(u64),
    OpenPalette,
    OpenSettings,
    ToggleComments,
}

/// What a press-and-drag on the canvas is doing (behaviour observed on the original,
/// shots/original/behaviour: empty canvas = selection rectangle, frame title = move the
/// frame, a handle of the selected frame = resize it, a layer inside a frame = move it).
#[derive(Clone, Debug, PartialEq)]
pub enum CanvasDrag {
    None,
    Pan,
    Marquee(Pos2),
    Frames(Vec<u64>),
    /// frame, which handle (0, 0.5 or 1 on each axis), the frame's x, y, w, h at the start
    Resize { frame: u64, hx: f32, hy: f32, start: [f32; 4] },
    Node { frame: u64, node: u64 },
}

/// Where a dragged layer would land: inside `parent`, before its child number `index`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DropSpot {
    pub parent: u64,
    pub index: usize,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub enum Clip {
    Node(Node),
    Frame(Frame),
}

pub enum AiTarget {
    /// a new design: the skeleton frames shown while it is made
    #[allow(dead_code)]
    NewDesign(Vec<u64>),
    /// new screen(s): the skeleton frames shown while they are made
    NewFrames(Vec<u64>),
    Frame(u64),
    /// one layer of a frame (frame id, node id)
    Node(u64, u64),
    /// one layer of a component (component id, node id)
    ComponentNode(u64, u64),
    /// the plan of a new app: its skeletons (renamed, added or removed when the plan
    /// arrives), the frame that already exists first (a chosen style), the idea
    Plan { skeletons: Vec<u64>, first: Option<u64>, idea: String, desktop: bool, refs: Vec<std::path::PathBuf> },
    /// one proposal of the Style Explorer
    Variant(usize),
}

impl AiTarget {
    /// The target of a request that changes a design (not the Style Explorer).
    fn in_design(&self) -> bool {
        !matches!(self, AiTarget::Variant(_))
    }
}

/// A request waiting for the one before it (several frames selected).
pub struct PendingAi {
    pub req: ai::Request,
    pub target: AiTarget,
    pub label: String,
    /// the design it belongs to (its context is read from it when it starts)
    pub design: Option<u64>,
}

pub struct ExportJob {
    pub frames: Vec<u64>,
    pub countdown: u32,
    pub sent: bool,
}

pub struct App {
    pub designs: Vec<Design>,
    pub cur: Option<usize>,
    pub view: View,
    pub studio: Option<u64>,
    pub editing: Option<(usize, usize)>,
    pub sel_frame: Option<u64>,
    pub sel_node: Option<u64>,
    pub hover_node: Option<u64>,
    pub pan: Vec2,
    pub zoom: f32,
    pub fit_pending: bool,
    /// camera glide in progress (frame changes, fit, zoom presets)
    pub glide: Option<CameraGlide>,
    pub prompt: String,
    pub home_prompt: String,
    pub home_desktop: bool,
    pub home_theme: usize,
    pub settings: Settings,
    pub show_settings: bool,
    pub show_left: bool,
    pub show_right: bool,
    pub palette: Option<String>,
    pub insert_query: String,
    pub comment_mode: bool,
    pub open_comment: Option<u64>,
    pub history_open: bool,
    pub inline_edit: Option<(u64, String, Rect)>,
    pub clipboard: Option<Clip>,
    pub undo: Vec<Design>,
    pub redo: Vec<Design>,
    pub pending: Option<Design>,
    pub last_change: f64,
    pub toast: Option<(String, f64)>,
    /// requests running side by side (pages of a new app, style proposals, edits), each with
    /// the design it belongs to
    pub ai_jobs: Vec<(ai::Job, AiTarget, Option<u64>)>,
    pub ai_queue: Vec<PendingAi>,
    /// the Style Explorer (proposals made from the home prompt)
    pub explorer: Option<crate::ui_explorer::Explorer>,
    /// the home prompt's mode: 0 Explore Styles, 1 Instant Generation
    pub home_mode: usize,
    /// pictures attached to the home prompt with "+" (references for the AI)
    pub home_attachments: Vec<std::path::PathBuf>,
    /// the file chooser opened by "Attach image"
    pub attach_rx: Option<std::sync::mpsc::Receiver<Vec<std::path::PathBuf>>>,
    /// thumbnails of the attached pictures
    pub thumbs: std::collections::HashMap<std::path::PathBuf, egui::TextureHandle>,
    /// frame title buttons drawn this frame: (frame, regenerate rect, picture rect)
    pub title_buttons: Vec<(u64, Rect, Rect)>,
    /// when each skeleton frame was first drawn (its entry and pulse animations)
    pub skel_born: std::collections::HashMap<u64, f64>,
    /// the last generation's outcome, shown by the agent pill
    pub ai_last: String,
    /// the person's coding agents, checked automatically
    pub claude: crate::agents::AgentStatus,
    pub codex: crate::agents::AgentStatus,
    pub agent_rx: Option<std::sync::mpsc::Receiver<(crate::agents::AgentStatus, crate::agents::AgentStatus)>>,
    pub agent_next_check: f64,
    /// after a "Connect": check again every few seconds until this time
    pub agent_watch_until: f64,
    pub last_rects: HashMap<u64, Rect>,
    pub canvas_rect: Rect,
    pub screenshot: Option<String>,
    pub export: Option<ExportJob>,
    pub frame_no: u64,
    pub drag_frame: Option<u64>,
    pub canvas_drag: CanvasDrag,
    /// frames selected besides sel_frame (selection rectangle over several frames)
    pub extra_frames: Vec<u64>,
    /// frame under the pointer (canvas or frames list), drawn highlighted
    pub hover_frame: Option<u64>,
    pub list_hover_frame: Option<u64>,
    /// layer being dragged in the layers list, and where it would land
    pub layer_drag: Option<u64>,
    pub drop_spot: Option<DropSpot>,
    pub layer_rows_info: Vec<(u64, Rect, usize, bool)>,
    /// a layer selected on the canvas, to scroll into view in the layers list
    pub scroll_layer: Option<u64>,
    pub want: Vec<Action>,
    pub renaming: Option<(u64, String)>,
    pub collapsed: std::collections::HashSet<u64>,
    pub dirty: bool,
    #[allow(dead_code)]
    pub home_tab: usize,
    pub left_tab: usize,
    pub save_at: Option<f64>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext, screenshot: Option<String>) -> App {
        setup_fonts(&cc.egui_ctx);
        let mut settings = if screenshot.is_some() { Settings::default() } else { storage::load_settings() };
        apply_style(&cc.egui_ctx, settings.dark_ui);
        let mut designs = if screenshot.is_some() { None } else { storage::load_designs() }.unwrap_or_default();
        // the person's real project read from the original is always there; designs saved
        // by earlier versions of the rebuild (made before it was imported) don't replace it
        let has_real = designs.iter().any(|d| {
            d.name == "MediConnect" && d.frames.iter().any(|f| f.name == "Dossier Patient" && f.h == 1281.0)
        });
        // (only once: a person who deleted it doesn't get it back at the next start)
        let first_run = !has_real && !settings.sample_added;
        if first_run {
            designs.push(generator::mediconnect_design());
        }
        if !settings.sample_added && screenshot.is_none() {
            settings.sample_added = true;
            storage::save_settings(&settings);
        }
        // designs saved before the theme carried its own spacing / radius scales get them back
        // from the original project they came from
        let bundled = generator::mediconnect_design();
        const OLD_PRESETS: [&str; 6] = ["Slate", "Fern", "Ember", "Mono", "Orchid", "Lagoon"];
        for d in designs.iter_mut() {
            // skeletons of a generation the app was closed during
            d.frames.retain(|f| !f.pending);
            // the person's MediConnect follows its theme in the original (fonts, colours,
            // scales, shadows) instead of the rebuild's old stand-in presets
            let real_mediconnect = d.name == "MediConnect" && d.frames.iter().any(|f| f.name == "Dossier Patient");
            // (only themes saved before this version, which had no shadow tokens: later edits stay)
            let old_save = d.theme.shadows.is_empty();
            if real_mediconnect && old_save && (d.theme.name == "MediConnect" || OLD_PRESETS.contains(&d.theme.name.as_str())) {
                d.theme = bundled.theme.clone();
                d.generated_theme = Some(bundled.theme.clone());
            }
            theme::upgrade(&mut d.theme);
            if d.generated_theme.is_none() {
                d.generated_theme = Some(d.theme.clone());
            }
        }
        // designs saved by an earlier version list a column's automatic dividers as layers;
        // the original doesn't
        for d in designs.iter_mut() {
            for f in d.frames.iter_mut() {
                f.root.walk_mut(&mut |n| {
                    if n.kind == Kind::Column {
                        for c in n.children.iter_mut() {
                            if c.kind == Kind::Divider && c.name == "Divider" && c.props.height == Size::Fixed(1.0) && c.props.fill == "divider" {
                                c.name = "$divider".into();
                            }
                        }
                    }
                });
            }
        }
        let max = designs.iter().map(|d| d.max_id()).max().unwrap_or(0);
        bump_ids_past(max);
        let mut app = App {
            designs,
            cur: None,
            view: View::Editor,
            studio: None,
            editing: None,
            sel_frame: None,
            sel_node: None,
            hover_node: None,
            pan: vec2(40.0, 60.0),
            zoom: 0.6,
            fit_pending: true,
            glide: None,
            prompt: String::new(),
            home_prompt: String::new(),
            home_desktop: false,
            home_theme: 0,
            settings,
            show_settings: false,
            show_left: true,
            show_right: true,
            palette: None,
            insert_query: String::new(),
            comment_mode: false,
            open_comment: None,
            history_open: false,
            inline_edit: None,
            clipboard: None,
            undo: Vec::new(),
            redo: Vec::new(),
            pending: None,
            last_change: 0.0,
            toast: None,
            ai_jobs: Vec::new(),
            ai_queue: Vec::new(),
            explorer: None,
            home_mode: 0,
            home_attachments: Vec::new(),
            attach_rx: None,
            thumbs: std::collections::HashMap::new(),
            title_buttons: Vec::new(),
            skel_born: std::collections::HashMap::new(),
            ai_last: String::new(),
            claude: Default::default(),
            codex: Default::default(),
            agent_rx: None,
            agent_next_check: 0.0,
            agent_watch_until: 0.0,
            last_rects: HashMap::new(),
            canvas_rect: Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0)),
            screenshot,
            export: None,
            frame_no: 0,
            drag_frame: None,
            canvas_drag: CanvasDrag::None,
            extra_frames: Vec::new(),
            hover_frame: None,
            list_hover_frame: None,
            layer_drag: None,
            drop_spot: None,
            layer_rows_info: Vec::new(),
            scroll_layer: None,
            want: Vec::new(),
            renaming: None,
            collapsed: Default::default(),
            dirty: false,
            home_tab: 0,
            left_tab: 0,
            save_at: None,
        };
        // the original opens straight into the last project (no start page)
        let last = app
            .designs
            .iter()
            .enumerate()
            .max_by_key(|(_, d)| d.updated)
            .map(|(i, _)| i)
            .unwrap_or(0);
        let real = app.designs.iter().position(|d| d.name == "MediConnect").unwrap_or(0);
        if app.designs.is_empty() {
            // every project was deleted: the start page, to make a new one
            app.view = View::Home;
        } else {
            app.open_design(if app.screenshot.is_some() || first_run { real } else { last });
        }
        if app.screenshot.is_some() || first_run {
            // same view as the latest capture of the original (shots/original/views/reopened3.png):
            // "Dossier Patient" selected, 38 % zoom, Connexion's left edge 17 px into the canvas
            // and the frames' top 180 px down
            let pick = app.design().and_then(|d| d.frames.iter().find(|f| f.name == "Dossier Patient")).map(|f| f.id);
            if let Some(fid) = pick {
                app.sel_frame = Some(fid);
                app.sel_node = None;
                app.zoom = 0.38;
                app.pan = vec2(17.0, 180.0);
                app.fit_pending = false;
            }
        }
        // developer aid for checking other views in screenshots: SD_VIEW=home|studio|dark|theme,
        // SD_ATTACH=<picture> shows the home prompt with that picture attached
        if app.screenshot.is_some() {
            if let Ok(p) = std::env::var("SD_ATTACH") {
                app.home_attachments.push(std::path::PathBuf::from(p));
            }
            match std::env::var("SD_VIEW").unwrap_or_default().as_str() {
                "home" => app.view = View::Home,
                "studio" => {
                    if let Some(c) = app.design().and_then(|d| d.components.first()).map(|c| c.id) {
                        app.want.push(Action::OpenStudio(c));
                    }
                }
                "dark" => {
                    app.settings.dark_ui = true;
                    apply_style(&cc.egui_ctx, true);
                    if let Some(d) = app.design_mut() {
                        d.dark = true;
                    }
                }
                "theme" => {
                    app.sel_frame = None;
                    app.sel_node = None;
                }
                _ => {}
            }
            // SD_FRAME=<frame name> [SD_ZOOM=0.66]: show one frame large, to compare it with
            // the original's own capture of that frame (shots/original/frames)
            if let Ok(name) = std::env::var("SD_FRAME") {
                let z: f32 = std::env::var("SD_ZOOM").ok().and_then(|v| v.parse().ok()).unwrap_or(0.66);
                if let Some((id, x)) = app.design().and_then(|d| d.frames.iter().find(|f| f.name == name)).map(|f| (f.id, f.x)) {
                    app.sel_frame = Some(id);
                    app.sel_node = None;
                    app.zoom = z;
                    app.pan = vec2(300.0 - x * z, 40.0);
                }
            }
        }
        app
    }

    // ------------------------------------------------------------ accessors

    pub fn design(&self) -> Option<&Design> {
        self.cur.and_then(|i| self.designs.get(i))
    }

    pub fn design_mut(&mut self) -> Option<&mut Design> {
        match self.cur {
            Some(i) => self.designs.get_mut(i),
            None => None,
        }
    }

    pub fn open_design(&mut self, idx: usize) {
        self.cur = Some(idx);
        self.view = View::Editor;
        self.studio = None;
        self.editing = None;
        self.sel_frame = None;
        self.sel_node = None;
        self.undo.clear();
        self.redo.clear();
        self.pending = None;
        self.fit_pending = true;
        self.prompt.clear();
    }

    pub fn notify(&mut self, ctx: &Context, msg: impl Into<String>) {
        let t = ctx.input(|i| i.time);
        self.toast = Some((msg.into(), t + 4.5));
    }

    pub fn ai_enabled(&self) -> bool {
        self.engine().is_some()
    }

    /// What generates now: the chosen agent if it is connected; in Automatic mode Claude
    /// Code, then Codex, then the API key; None = offline templates.
    pub fn engine(&self) -> Option<ai::Engine> {
        use crate::agents::Provider::*;
        if self.screenshot.is_some() {
            return None;
        }
        let claude = || {
            (self.claude.logged_in).then(|| self.claude.path.clone()).flatten().map(|path| ai::Engine::Agent { provider: Claude, path, model: self.settings.claude_model.clone() })
        };
        let codex = || {
            (self.codex.logged_in).then(|| self.codex.path.clone()).flatten().map(|path| ai::Engine::Agent { provider: Codex, path, model: self.settings.codex_model.clone() })
        };
        let api = || (!self.settings.ai_key.trim().is_empty()).then(|| ai::Engine::Api { key: self.settings.ai_key.clone(), model: self.settings.ai_model.clone() });
        match self.settings.provider {
            Auto => claude().or_else(codex).or_else(api),
            Claude => claude(),
            Codex => codex(),
            ApiKey => api(),
            Offline => None,
        }
    }

    /// The engine for quick work made side by side (style proposals, an app's plan and
    /// pages). Measured on this computer for one proposal: Claude Code thinks before writing
    /// (about 55 s, 14 000 thinking tokens even at low effort), Codex at low effort answers in
    /// about 21 s, so Automatic prefers Codex here; a chosen agent is kept.
    pub fn quick_engine(&self) -> Option<ai::Engine> {
        use crate::agents::Provider::*;
        if self.settings.provider == Auto && self.codex.logged_in {
            if let Some(path) = self.codex.path.clone() {
                return Some(ai::Engine::Agent { provider: Codex, path, model: self.settings.codex_model.clone() });
            }
        }
        self.engine()
    }

    /// Check both agents' logins on a background thread.
    pub fn check_agents(&mut self, now: f64) {
        if self.agent_rx.is_some() || self.screenshot.is_some() {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let c = crate::agents::check_claude();
            let x = crate::agents::check_codex();
            let _ = tx.send((c, x));
        });
        self.agent_rx = Some(rx);
        self.agent_next_check = now + 120.0;
    }

    fn poll_agents(&mut self, ctx: &Context) {
        let now = ctx.input(|i| i.time);
        if let Some(rx) = &self.agent_rx {
            if let Ok((c, x)) = rx.try_recv() {
                let was = (self.claude.logged_in, self.codex.logged_in);
                self.claude = c;
                self.codex = x;
                self.agent_rx = None;
                let newly = (!was.0 && self.claude.logged_in) || (!was.1 && self.codex.logged_in);
                if newly && self.claude.checked && now > 5.0 {
                    let who = if self.claude.logged_in && !was.0 { "Claude Code" } else { "Codex" };
                    self.notify(ctx, format!("{} connected", who));
                    self.agent_watch_until = 0.0;
                }
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(250));
            }
        } else if now >= self.agent_next_check || (self.agent_watch_until > now && now >= self.agent_next_check - 116.0) {
            self.check_agents(now);
        }
    }

/// How many requests run at once: the original makes the pages of a new app and its style
/// proposals side by side (frame.create_from_prompt_many with a concurrency, 8 proposals in
/// about 20 s). Agents run as separate programs, so fewer of them at a time.
    pub fn ai_parallel(&self) -> usize {
        // eight at once: the eight style proposals all come in together, as the original's
        8
    }

    /// Start (or queue) an AI request for the open design (or the Style Explorer).
    pub fn start_ai(&mut self, req: ai::Request, target: AiTarget, label: String) {
        let design = if target.in_design() { self.design().map(|d| d.id) } else { None };
        self.start_ai_in(req, target, label, design);
    }

    fn start_ai_in(&mut self, req: ai::Request, target: AiTarget, label: String, design: Option<u64>) {
        let quick = matches!(req, ai::Request::Variant { .. } | ai::Request::Plan { .. } | ai::Request::Page { .. });
        let Some(engine) = (if quick { self.quick_engine() } else { self.engine() }) else { return };
        if self.ai_jobs.len() >= self.ai_parallel() {
            self.ai_queue.push(PendingAi { req, target, label, design });
            return;
        }
        let skip = match &target {
            AiTarget::Frame(f) | AiTarget::Node(f, _) => Some(*f),
            _ => None,
        };
        let d = design.and_then(|id| self.designs.iter().find(|d| d.id == id));
        let (context, comps) = d.map(|d| (ai::design_context(d, skip), d.components.clone())).unwrap_or_default();
        let job = ai::start(engine, req, context, comps, label);
        self.ai_jobs.push((job, target, design));
    }

    /// Stop every running generation and drop the queued ones.
    pub fn stop_ai(&mut self) {
        for (job, _, _) in &self.ai_jobs {
            job.stop();
        }
        let queued: Vec<PendingAi> = self.ai_queue.drain(..).collect();
        for q in queued {
            self.drop_placeholders(&q.target);
            if let (AiTarget::Variant(i), Some(ex)) = (&q.target, self.explorer.as_mut()) {
                if let Some(v) = ex.variants.get_mut(*i) {
                    v.busy = false;
                    v.error = Some("Stopped".into());
                }
            }
        }
    }

    pub fn ai_running(&self) -> bool {
        !self.ai_jobs.is_empty()
    }

    /// The name the original gives a screen made from the prompt box: "New Screen <n>", one
    /// past the highest number already used.
    pub fn next_new_screen_name(&self) -> String {
        let n = self
            .design()
            .map(|d| d.frames.iter().filter_map(|f| f.name.strip_prefix("New Screen ").and_then(|k| k.trim().parse::<u32>().ok())).max().unwrap_or(0))
            .unwrap_or(0);
        format!("New Screen {}", n + 1)
    }

    /// Skeleton frames shown at once where the generated screens will go (the original's
    /// _createSkeletonFrames / _FrameSkeleton). They are filled in place by the reply.
    pub fn add_placeholders(&mut self, names: &[String], desktop: bool) -> Vec<u64> {
        let dev = if desktop { "desktop" } else { DEFAULT_PHONE };
        let mut ids = Vec::new();
        if let Some(d) = self.design_mut() {
            for name in names {
                let mut f = Frame::new(name, dev, generator::blank());
                f.pending = true;
                ids.push(d.add_frame(f));
            }
        }
        if let Some(first) = ids.first() {
            self.want.push(Action::Reveal(*first));
        }
        ids
    }

    /// Take away the skeletons of a request that ended without a reply.
    fn drop_placeholders(&mut self, target: &AiTarget) {
        let ids = match target {
            AiTarget::NewDesign(ids) | AiTarget::NewFrames(ids) => ids.clone(),
            AiTarget::Plan { skeletons, .. } => skeletons.clone(),
            _ => return,
        };
        if let Some(d) = self.design_mut() {
            d.frames.retain(|f| !(f.pending && ids.contains(&f.id)));
        }
        for id in &ids {
            self.skel_born.remove(id);
        }
        self.fix_selection();
    }

    /// The frame (and layer) the running request is changing, for the "Regenerating..."
    /// overlay, and the frames waiting in the queue.
    pub fn busy_frames(&self) -> Vec<(u64, Option<u64>, bool)> {
        let mut out = Vec::new();
        for (_, t, _) in &self.ai_jobs {
            match t {
                AiTarget::Frame(f) => out.push((*f, None, true)),
                AiTarget::Node(f, n) => out.push((*f, Some(*n), true)),
                _ => {}
            }
        }
        for q in &self.ai_queue {
            match &q.target {
                AiTarget::Frame(f) => out.push((*f, None, false)),
                AiTarget::Node(f, n) => out.push((*f, Some(*n), false)),
                _ => {}
            }
        }
        out
    }

    pub fn selected_desktop(&self) -> bool {
        self.design()
            .and_then(|d| self.sel_frame.and_then(|f| d.frame(f)))
            .map(|f| f.is_desktop())
            .unwrap_or_else(|| self.design().and_then(|d| d.frames.first()).map(|f| f.is_desktop()).unwrap_or(false))
    }

    /// The node tree currently shown in layers (selected frame or studio component).
    pub fn current_root(&self) -> Option<&Node> {
        let d = self.design()?;
        if let Some(c) = self.studio {
            return d.component(c).map(|c| &c.root);
        }
        d.frame(self.sel_frame?).map(|f| &f.root)
    }

    pub fn current_root_mut(&mut self) -> Option<&mut Node> {
        let studio = self.studio;
        let sf = self.sel_frame;
        let d = self.design_mut()?;
        if let Some(c) = studio {
            return d.component_mut(c).map(|c| &mut c.root);
        }
        d.frame_mut(sf?).map(|f| &mut f.root)
    }

    /// Every selected frame (sel_frame first).
    pub fn selected_frames(&self) -> Vec<u64> {
        let mut v: Vec<u64> = self.sel_frame.into_iter().collect();
        for f in &self.extra_frames {
            if !v.contains(f) {
                v.push(*f);
            }
        }
        if let Some(d) = self.design() {
            v.retain(|id| d.frame(*id).is_some());
        }
        v
    }

    /// Move a layer of the current tree into `parent` before child `index` (the original's
    /// layer drag: "Cannot drop a node into its own descendant" is refused the same way).
    pub fn move_node(&mut self, node: u64, parent: u64, index: usize) -> bool {
        let Some(root) = self.current_root() else { return false };
        if node == root.id || node == parent {
            return false;
        }
        let Some(moving) = root.find(node) else { return false };
        if moving.find(parent).is_some() {
            return false;
        }
        match root.find(parent) {
            Some(p) if p.kind != Kind::Instance => {}
            _ => return false,
        }
        let Some(old_parent) = root.parent_of(node) else { return false };
        let old_index = root.find(old_parent).and_then(|p| p.children.iter().position(|c| c.id == node)).unwrap_or(0);
        let mut index = index;
        if old_parent == parent {
            if index == old_index || index == old_index + 1 {
                return false; // same place
            }
            if old_index < index {
                index -= 1;
            }
        }
        let Some(r) = self.current_root_mut() else { return false };
        let Some((n, _, _)) = r.remove(node) else { return false };
        if let Some(p) = r.find_mut(parent) {
            let i = index.min(p.children.len());
            p.children.insert(i, n);
        }
        self.sel_node = Some(node);
        true
    }

    // ------------------------------------------------------------ undo

    fn commit_pending(&mut self) {
        if let Some(p) = self.pending.take() {
            self.undo.push(p);
            if self.undo.len() > UNDO_DEPTH {
                self.undo.remove(0);
            }
            self.redo.clear();
            self.dirty = true;
        }
    }

    fn do_undo(&mut self, ctx: &Context) {
        self.commit_pending();
        if let Some(prev) = self.undo.pop() {
            if let Some(i) = self.cur {
                let now = std::mem::replace(&mut self.designs[i], prev);
                self.redo.push(now);
                self.dirty = true;
                self.fix_selection();
            }
        } else {
            self.notify(ctx, "Nothing to undo");
        }
    }

    fn do_redo(&mut self, ctx: &Context) {
        if let Some(next) = self.redo.pop() {
            if let Some(i) = self.cur {
                let now = std::mem::replace(&mut self.designs[i], next);
                self.undo.push(now);
                self.dirty = true;
                self.fix_selection();
            }
        } else {
            self.notify(ctx, "Nothing to redo");
        }
    }

    fn fix_selection(&mut self) {
        let (sf, sn, st) = (self.sel_frame, self.sel_node, self.studio);
        let Some(d) = self.design() else { return };
        let frame_ok = sf.map(|f| d.frame(f).is_some()).unwrap_or(true);
        let studio_ok = st.map(|c| d.component(c).is_some()).unwrap_or(true);
        let node_ok = sn
            .map(|n| self.current_root().map(|r| r.find(n).is_some()).unwrap_or(false))
            .unwrap_or(true);
        if !frame_ok {
            self.sel_frame = None;
            self.sel_node = None;
        }
        if !studio_ok {
            self.studio = None;
        }
        if !node_ok {
            self.sel_node = None;
        }
    }

    // ------------------------------------------------------------ camera

    pub fn zoom_about(&mut self, factor: f32, about: Pos2) {
        let old = self.zoom;
        let new = (old * factor).clamp(ZOOM_MIN, ZOOM_MAX);
        let p = about - self.canvas_rect.min;
        self.pan = p - (p - self.pan) * (new / old);
        self.zoom = new;
    }

    pub fn content_bounds(&self) -> Option<Rect> {
        let d = self.design()?;
        if self.studio.is_some() {
            return None;
        }
        let mut r: Option<Rect> = None;
        for f in &d.frames {
            let fr = Rect::from_min_size(egui::pos2(f.x, f.y - 30.0), vec2(f.w, f.h + 30.0));
            r = Some(r.map(|x| x.union(fr)).unwrap_or(fr));
        }
        r
    }

    /// Fit a design-space rect in the canvas, following the original's fit routine
    /// (sub_1000570): padding = min(max(0, shortest side × 0.32), 96); available size =
    /// max(1, view − 2·padding); zoom = min(availW/w, availH/h) clamped to
    /// [0.05, min(4.5, 1.05)]; a change under 0.02 / 7 % of zoom keeps the current zoom, and
    /// nothing moves when the centre would shift less than 8 px as well.
    pub fn fit_rect(&mut self, r: Rect) {
        if let Some((zoom, pan)) = fit_camera_chrome(self.canvas_rect.size(), r, self.zoom, self.pan, FIT_CHROME_Y) {
            self.glide_to(zoom, pan);
        }
    }

    /// Fit without gliding (first view of a design, picture export).
    pub fn fit_rect_now(&mut self, r: Rect) {
        if let Some((zoom, pan)) = fit_camera_chrome(self.canvas_rect.size(), r, self.zoom, self.pan, FIT_CHROME_Y) {
            self.glide = None;
            self.zoom = zoom;
            self.pan = pan;
        }
    }

    /// Glide the camera to a zoom and pan, keeping the current speed if it is already moving
    /// (the original retargets its spring the same way). Screenshots jump straight there.
    pub fn glide_to(&mut self, zoom: f32, pan: Vec2) {
        if self.screenshot.is_some() {
            self.zoom = zoom;
            self.pan = pan;
            self.glide = None;
            return;
        }
        // a new target while moving starts a fresh glide from where the camera is now
        self.glide = Some(CameraGlide { zoom, pan, from_zoom: self.zoom, from_pan: self.pan, start: None });
    }

    /// Jump to where a glide was heading.
    pub fn finish_glide(&mut self) {
        if let Some(g) = self.glide.take() {
            self.zoom = g.zoom;
            self.pan = g.pan;
        }
    }

    /// Place the camera on the glide for the current time.
    fn step_glide(&mut self, ctx: &Context) {
        let Some(mut g) = self.glide else { return };
        let now = ctx.input(|i| i.time);
        // the first frame of the move already shows one frame of progress, as the original's
        let start = *g.start.get_or_insert(now - 1.0 / 60.0);
        let (z, p, done) = glide_at(&g, now - start);
        self.zoom = z;
        self.pan = p;
        self.glide = if done { None } else { Some(g) };
        if !done {
            ctx.request_repaint();
        }
    }

    /// Bring a frame into view: nothing moves when it is already on screen (the original
    /// leaves the camera alone when the new skeleton is visible); otherwise the camera slides
    /// at the same zoom when the frame fits, or fits the frame.
    pub fn reveal_frame(&mut self, id: u64) {
        let Some(r) = self.design().and_then(|d| d.frame(id)).map(|f| Rect::from_min_size(egui::pos2(f.x, f.y - 30.0), vec2(f.w, f.h + 30.0))) else { return };
        let view = self.canvas_rect.size();
        if view.x <= 0.0 || view.y <= 0.0 {
            return;
        }
        let (z, pan) = self.glide.map(|g| (g.zoom, g.pan)).unwrap_or((self.zoom, self.pan));
        let on = Rect::from_min_size((pan + r.min.to_vec2() * z).to_pos2(), r.size() * z);
        let visible = on.min.x >= 0.0 && on.max.x <= view.x - 24.0 && on.min.y < view.y - 120.0 && on.max.y > 120.0;
        if visible {
            return;
        }
        if on.width() <= view.x - 128.0 {
            let mut np = pan;
            if on.max.x > view.x - 64.0 {
                np.x -= on.max.x - (view.x - 64.0);
            }
            if on.min.x + (np.x - pan.x) < 64.0 {
                np.x += 64.0 - (on.min.x + (np.x - pan.x));
            }
            if on.min.y > view.y - 120.0 || on.max.y < 120.0 {
                np.y += 64.0 - on.min.y;
            }
            self.glide_to(z, np);
        } else {
            self.fit_rect(r);
        }
    }

    /// Zoom about a screen point, gliding (zoom menu presets and buttons).
    pub fn glide_zoom_about(&mut self, new_zoom: f32, about: Pos2) {
        let (cur_z, cur_p) = self.glide.map(|g| (g.zoom, g.pan)).unwrap_or((self.zoom, self.pan));
        let new = new_zoom.clamp(ZOOM_MIN, ZOOM_MAX);
        let p = about - self.canvas_rect.min;
        let pan = p - (p - cur_p) * (new / cur_z);
        self.glide_to(new, pan);
    }

    // ------------------------------------------------------------ actions

    pub fn run(&mut self, ctx: &Context, a: Action) {
        match a {
            Action::Undo => self.do_undo(ctx),
            Action::Redo => self.do_redo(ctx),
            Action::ZoomIn => {
                let c = self.canvas_rect.center();
                let target = self.glide.map(|g| g.zoom).unwrap_or(self.zoom) * ZOOM_STEP;
                self.glide_zoom_about(target, c)
            }
            Action::ZoomOut => {
                let c = self.canvas_rect.center();
                let target = self.glide.map(|g| g.zoom).unwrap_or(self.zoom) / ZOOM_STEP;
                self.glide_zoom_about(target, c)
            }
            Action::ZoomTo(z) => {
                let c = self.canvas_rect.center();
                self.glide_zoom_about(z, c)
            }
            Action::FitAll => {
                if let Some(r) = self.content_bounds() {
                    self.fit_rect(r);
                } else {
                    self.fit_pending = true;
                }
            }
            Action::FitSelection => {
                let fr = self.design().and_then(|d| self.sel_frame.and_then(|f| d.frame(f))).map(|f| {
                    Rect::from_min_size(egui::pos2(f.x, f.y), vec2(f.w, f.h))
                });
                if let Some(r) = fr {
                    self.fit_rect(r);
                } else {
                    self.run(ctx, Action::FitAll);
                }
            }
            Action::NewBlankFrame => {
                let dev = if self.selected_desktop() { "desktop" } else { DEFAULT_PHONE };
                if let Some(d) = self.design_mut() {
                    let n = d.frames.len() + 1;
                    let id = d.add_frame(Frame::new(&format!("Screen {}", n), dev, generator::blank()));
                    self.sel_frame = Some(id);
                    self.sel_node = None;
                    self.studio = None;
                    self.run(ctx, Action::FitSelection);
                }
            }
            Action::ToggleCanvasDark => {
                if let Some(d) = self.design_mut() {
                    d.dark = !d.dark;
                }
            }
            Action::ToggleAppDark => {
                self.settings.dark_ui = !self.settings.dark_ui;
                apply_style(ctx, self.settings.dark_ui);
                if self.screenshot.is_none() {
                    storage::save_settings(&self.settings);
                }
            }
            Action::ToggleLeft => self.show_left = !self.show_left,
            Action::ToggleRight => self.show_right = !self.show_right,
            Action::ExportPng(all) => {
                let frames: Vec<u64> = match (all, self.sel_frame) {
                    (false, Some(_)) => self.selected_frames(),
                    _ => self.design().map(|d| d.frames.iter().map(|f| f.id).collect()).unwrap_or_default(),
                };
                if frames.is_empty() {
                    self.notify(ctx, "Create or open a design with at least one frame before exporting.");
                    return;
                }
                if frames.len() == 1 {
                    self.run(ctx, Action::FitSelection);
                } else {
                    self.run(ctx, Action::FitAll);
                }
                // pictures are taken from a still view
                self.finish_glide();
                self.export = Some(ExportJob { frames, countdown: 3, sent: false });
                self.notify(ctx, "Preparing screenshots...");
            }
            Action::ExportPrompt => {
                let Some(d) = self.design() else { return };
                let picked = self.selected_frames();
                let frames: Vec<&Frame> = if picked.is_empty() {
                    d.frames.iter().collect()
                } else {
                    picked.iter().filter_map(|id| d.frame(*id)).collect()
                };
                if frames.is_empty() {
                    self.notify(ctx, "Select a frame to export its prompt.");
                    return;
                }
                let md = agent_prompt(d, &frames);
                let name: String = frames[0].name.chars().map(|c| if c.is_alphanumeric() { c } else { '-' }).collect();
                let path = storage::export_dir().join(format!("{}-prompt.md", name));
                let msg = match std::fs::write(&path, md) {
                    Ok(()) => format!("Saved {}", path.display()),
                    Err(e) => format!("Could not save the prompt: {}", e),
                };
                self.notify(ctx, &msg);
            }
            Action::CopyDsl => {
                let txt = if let Some(n) = self.sel_node.and_then(|n| self.current_root().and_then(|r| r.find(n))) {
                    serde_json::to_string_pretty(n).ok()
                } else if let Some(f) = self.design().and_then(|d| self.sel_frame.and_then(|f| d.frame(f))) {
                    serde_json::to_string_pretty(f).ok()
                } else {
                    self.design().and_then(|d| serde_json::to_string_pretty(d).ok())
                };
                if let Some(t) = txt {
                    ctx.copy_text(t);
                    self.notify(ctx, "Copied DSL to the clipboard");
                }
            }
            Action::CopyTheme => {
                if let Some(t) = self.design().and_then(|d| serde_json::to_string_pretty(&d.theme).ok()) {
                    ctx.copy_text(t);
                    self.notify(ctx, "Copied theme");
                }
            }
            Action::Delete => self.delete_selection(),
            Action::Duplicate => self.duplicate_selection(),
            Action::Copy | Action::Cut => {
                let clip = if let Some(n) = self.sel_node.and_then(|n| self.current_root().and_then(|r| r.find(n))) {
                    Some(Clip::Node(n.clone()))
                } else {
                    self.design()
                        .and_then(|d| self.sel_frame.and_then(|f| d.frame(f)))
                        .map(|f| Clip::Frame(f.clone()))
                };
                if let Some(c) = clip {
                    if let Ok(t) = serde_json::to_string(&c) {
                        ctx.copy_text(format!("SCREENDESIGNER:{}", t));
                    }
                    self.clipboard = Some(c);
                    if a == Action::Cut {
                        self.delete_selection();
                    }
                }
            }
            Action::PasteJson(text) => {
                let clip = text
                    .strip_prefix("SCREENDESIGNER:")
                    .and_then(|t| serde_json::from_str::<Clip>(t).ok())
                    .or_else(|| self.clipboard.clone());
                if let Some(c) = clip {
                    self.paste(c);
                }
            }
            Action::SelectAll => {
                if let Some(r) = self.current_root().map(|r| r.id) {
                    self.sel_node = Some(r);
                }
            }
            Action::GoHome => {
                self.commit_pending();
                self.view = View::Home;
                self.studio = None;
                self.dirty = true;
            }
            Action::OpenStudio(id) => {
                self.studio = Some(id);
                self.sel_node = None;
                self.editing = self.design().and_then(|d| d.component(id)).and_then(|c| {
                    c.axes.first().map(|a| (0usize, a.default))
                });
                self.fit_pending = true;
            }
            Action::BackToCanvas => {
                self.studio = None;
                self.sel_node = None;
                self.editing = None;
                self.fit_pending = true;
            }
            Action::SelectFrame(id) => {
                self.studio = None;
                self.extra_frames.clear();
                self.sel_frame = Some(id);
                self.sel_node = None;
                // picking a frame fits it to the screen with a short glide (original, filmed)
                self.run(ctx, Action::FitSelection);
            }
            Action::Reveal(id) => self.reveal_frame(id),
            Action::WrapIn(kind) => self.wrap_selection(kind),
            Action::MoveSibling(dir) => self.move_selection(dir),
            Action::CreateComponent => self.create_component(ctx),
            Action::Insert(kind) => {
                let n = Node::new(kind);
                self.insert_node(n);
            }
            Action::InsertComponent(cid) => {
                let comp = self.design().and_then(|d| d.component(cid)).cloned();
                if let Some(c) = comp {
                    let mut n = Node::new(Kind::Instance);
                    n.name = c.name.clone();
                    n.props.component = c.id;
                    n.props.variant = c.default_choice();
                    self.insert_node(n);
                }
            }
            Action::OpenPalette => self.palette = Some(String::new()),
            Action::OpenSettings => self.show_settings = true,
            Action::ToggleComments => self.comment_mode = !self.comment_mode,
        }
    }

    fn delete_selection(&mut self) {
        if let Some(n) = self.sel_node {
            let root_id = self.current_root().map(|r| r.id);
            if Some(n) == root_id {
                return; // the screen body itself stays
            }
            let parent = self.current_root().and_then(|r| r.parent_of(n));
            if let Some(r) = self.current_root_mut() {
                r.remove(n);
            }
            self.sel_node = parent;
        } else if let (Some(_), None) = (self.sel_frame, self.studio) {
            let gone = self.selected_frames();
            if let Some(d) = self.design_mut() {
                d.frames.retain(|x| !gone.contains(&x.id));
            }
            self.sel_frame = None;
            self.extra_frames.clear();
        }
    }

    fn duplicate_selection(&mut self) {
        if let Some(n) = self.sel_node {
            let root = self.current_root().cloned();
            let Some(root) = root else { return };
            if root.id == n {
                return;
            }
            if let (Some(node), Some(pid)) = (root.find(n).cloned(), root.parent_of(n)) {
                let mut copy = node;
                copy.reassign_ids();
                let new_id = copy.id;
                if let Some(r) = self.current_root_mut() {
                    if let Some(p) = r.find_mut(pid) {
                        let i = p.children.iter().position(|c| c.id == n).unwrap_or(0);
                        p.children.insert(i + 1, copy);
                    }
                }
                self.sel_node = Some(new_id);
            }
        } else if let Some(f) = self.sel_frame {
            if let Some(d) = self.design_mut() {
                if let Some(fr) = d.frame(f).cloned() {
                    let mut c = fr;
                    c.id = new_id();
                    c.root.reassign_ids();
                    c.name = format!("{} copy", c.name);
                    let id = d.add_frame(c);
                    self.sel_frame = Some(id);
                }
            }
        }
    }

    fn paste(&mut self, c: Clip) {
        match c {
            Clip::Node(mut n) => {
                n.reassign_ids();
                self.insert_node(n);
            }
            Clip::Frame(mut f) => {
                f.id = new_id();
                f.root.reassign_ids();
                if let Some(d) = self.design_mut() {
                    let id = d.add_frame(f);
                    self.sel_frame = Some(id);
                    self.sel_node = None;
                }
            }
        }
    }

    /// Insert into the selected layout node, after a selected leaf, or into the screen body.
    pub fn insert_node(&mut self, n: Node) {
        let new_id = n.id;
        let sel = self.sel_node;
        let Some(root) = self.current_root().cloned() else { return };
        let (target, index) = match sel.and_then(|s| root.find(s)) {
            Some(s) if s.kind.is_layout() => (s.id, None),
            Some(s) => {
                let pid = root.parent_of(s.id).unwrap_or(root.id);
                let p = root.find(pid).unwrap();
                let i = p.children.iter().position(|c| c.id == s.id).map(|i| i + 1);
                (pid, i)
            }
            None => {
                let main = root.children.iter().find(|c| c.name == "Main").map(|c| c.id);
                (main.unwrap_or(root.id), None)
            }
        };
        if let Some(r) = self.current_root_mut() {
            if let Some(t) = r.find_mut(target) {
                match index {
                    Some(i) if i <= t.children.len() => t.children.insert(i, n),
                    _ => t.children.push(n),
                }
            }
        }
        self.sel_node = Some(new_id);
    }

    fn wrap_selection(&mut self, kind: Kind) {
        let Some(n) = self.sel_node else { return };
        let Some(root) = self.current_root().cloned() else { return };
        if root.id == n {
            return;
        }
        let Some(pid) = root.parent_of(n) else { return };
        let mut wrapper = Node::new(kind);
        let wid = wrapper.id;
        if let Some(r) = self.current_root_mut() {
            if let Some(p) = r.find_mut(pid) {
                if let Some(i) = p.children.iter().position(|c| c.id == n) {
                    let child = p.children.remove(i);
                    wrapper.children.push(child);
                    p.children.insert(i, wrapper);
                }
            }
        }
        self.sel_node = Some(wid);
    }

    fn move_selection(&mut self, dir: i32) {
        let Some(n) = self.sel_node else { return };
        let Some(pid) = self.current_root().and_then(|r| r.parent_of(n)) else { return };
        if let Some(r) = self.current_root_mut() {
            if let Some(p) = r.find_mut(pid) {
                if let Some(i) = p.children.iter().position(|c| c.id == n) {
                    let j = i as i32 + dir;
                    if j >= 0 && (j as usize) < p.children.len() {
                        p.children.swap(i, j as usize);
                    }
                }
            }
        }
    }

    fn create_component(&mut self, ctx: &Context) {
        if self.studio.is_some() {
            return;
        }
        let Some(n) = self.sel_node else {
            self.notify(ctx, "Select a layer to turn into a component");
            return;
        };
        let Some(root) = self.current_root().cloned() else { return };
        if root.id == n {
            return;
        }
        let Some(node) = root.find(n).cloned() else { return };
        let comp = Component {
            id: new_id(),
            name: if node.name.is_empty() { "Component".into() } else { node.name.clone() },
            root: node.clone(),
            params: Vec::new(),
            axes: Vec::new(),
            overrides: Vec::new(),
            bindings: Vec::new(),
        };
        let mut inst = Node::new(Kind::Instance);
        inst.name = comp.name.clone();
        inst.props.component = comp.id;
        inst.props.width = node.props.width;
        inst.props.height = Size::Hug;
        let inst_id = inst.id;
        if let Some(r) = self.current_root_mut() {
            if let Some(pid) = r.parent_of(n) {
                if let Some(p) = r.find_mut(pid) {
                    if let Some(i) = p.children.iter().position(|c| c.id == n) {
                        p.children[i] = inst;
                    }
                }
            }
        }
        let name = comp.name.clone();
        if let Some(d) = self.design_mut() {
            d.components.push(comp);
        }
        self.sel_node = Some(inst_id);
        self.notify(ctx, format!("Created shared component “{}”", name));
    }

    // ------------------------------------------------------------ prompts

    pub fn submit_prompt(&mut self, ctx: &Context) {
        let text = self.prompt.trim().to_string();
        if text.is_empty() {
            return;
        }
        if let Some(d) = self.design_mut() {
            d.prompts.retain(|p| p != &text);
            d.prompts.insert(0, text.clone());
            d.prompts.truncate(50);
        }
        self.prompt.clear();
        let desktop = self.selected_desktop();
        let ai_on = self.ai_enabled();
        // studio: changes to the component (its selected layer, or the whole component)
        if let Some(cid) = self.studio {
            if ai_on {
                if let Some(c) = self.design().and_then(|d| d.component(cid)).cloned() {
                    let nid = self.sel_node.filter(|n| c.root.find(*n).is_some()).unwrap_or(c.root.id);
                    let node = c.root.find(nid).cloned().unwrap_or(c.root.clone());
                    let where_ = format!("the shared component \"{}\"", c.name);
                    self.start_ai(ai::Request::EditNode { prompt: text.clone(), where_, node }, AiTarget::ComponentNode(cid, nid), text);
                }
                return;
            }
            let sel = self.sel_node;
            let mut note = String::new();
            if let Some(d) = self.design_mut() {
                let mut theme = d.theme.clone();
                let mut dark = d.dark;
                if let Some(c) = d.component_mut(cid) {
                    let mut f = Frame::new("tmp", "phone", c.root.clone());
                    f.root = c.root.clone();
                    note = generator::edit_frame(&text, &mut f, &mut theme, &mut dark, sel);
                    c.root = f.root;
                }
                d.theme = theme;
                d.dark = dark;
            }
            self.notify(ctx, note);
            return;
        }
        let frames = self.selected_frames();
        match self.sel_frame {
            Some(fid) => {
                if ai_on {
                    let root_id = self.design().and_then(|d| d.frame(fid)).map(|f| f.root.id);
                    match self.sel_node.filter(|n| Some(*n) != root_id) {
                        // one layer selected: only that layer changes
                        Some(nid) => {
                            let found = self.design().and_then(|d| d.frame(fid)).and_then(|f| f.root.find(nid).cloned().map(|n| (f.name.clone(), n)));
                            if let Some((fname, node)) = found {
                                let where_ = format!("the screen \"{}\"", fname);
                                self.start_ai(ai::Request::EditNode { prompt: text.clone(), where_, node }, AiTarget::Node(fid, nid), text);
                            }
                        }
                        // one or several frames: each screen is changed in turn
                        None => {
                            for f in frames {
                                let found = self.design().and_then(|d| d.frame(f)).map(|fr| (fr.name.clone(), fr.root.clone(), fr.is_desktop()));
                                if let Some((name, screen, desk)) = found {
                                    self.start_ai(ai::Request::EditScreen { prompt: text.clone(), desktop: desk, name, screen }, AiTarget::Frame(f), text.clone());
                                }
                            }
                        }
                    }
                } else {
                    let sel = self.sel_node;
                    let mut note = String::new();
                    if let Some(d) = self.design_mut() {
                        let mut theme = d.theme.clone();
                        let mut dark = d.dark;
                        for f in frames {
                            if let Some(fr) = d.frame_mut(f) {
                                note = generator::edit_frame(&text, fr, &mut theme, &mut dark, sel);
                            }
                        }
                        d.theme = theme;
                        d.dark = dark;
                    }
                    self.fix_selection();
                    self.notify(ctx, note);
                }
            }
            None => {
                if ai_on {
                    // the original shows the new frame's skeleton at once, named "New Screen n"
                    let name = self.next_new_screen_name();
                    let ids = self.add_placeholders(&[name], desktop);
                    self.start_ai(ai::Request::NewScreens { prompt: text.clone(), desktop }, AiTarget::NewFrames(ids), text);
                } else {
                    self.add_frames_local(&text, desktop);
                    let n = self.design().map(|d| d.frames.len()).unwrap_or(0);
                    self.notify(ctx, format!("Created a screen offline ({} frames in this design)", n));
                }
            }
        }
    }

    /// Generate a frame again from the prompt it was made from (the frame title's ↻).
    pub fn regenerate_frame(&mut self, ctx: &Context, fid: u64) {
        let Some((prompt, name, screen, desk)) = self.design().and_then(|d| d.frame(fid)).map(|f| (f.prompt.clone(), f.name.clone(), f.root.clone(), f.is_desktop())) else { return };
        let ask = if prompt.trim().is_empty() { format!("Redesign the screen \"{}\" with a fresh, polished layout, keeping its content and purpose.", name) } else { format!("Generate this screen again from scratch, differently: {}", prompt) };
        if self.ai_enabled() {
            self.start_ai(ai::Request::EditScreen { prompt: ask.clone(), desktop: desk, name, screen }, AiTarget::Frame(fid), ask);
        } else if !prompt.trim().is_empty() {
            let made = generator::frames_for_prompt(&prompt, desk);
            if let Some((_, body)) = made.into_iter().next() {
                if let Some(f) = self.design_mut().and_then(|d| d.frame_mut(fid)) {
                    let mut b = body;
                    b.props.width = Size::Fill;
                    b.props.height = Size::Fill;
                    f.root = b;
                }
            }
            self.notify(ctx, "Frame regenerated from offline templates");
        } else {
            self.notify(ctx, "Connect Claude or Codex (bottom of the prompt box) to regenerate this frame");
        }
    }

    pub fn add_frames_local(&mut self, text: &str, desktop: bool) {
        let dev = if desktop { "desktop" } else { DEFAULT_PHONE };
        let made = generator::frames_for_prompt(text, desktop);
        let hue = generator::hue_from_prompt(text);
        let dark = generator::wants_dark(text);
        let mut last = None;
        if let Some(d) = self.design_mut() {
            if let Some(h) = hue {
                d.theme.tint(h);
            }
            if let Some(k) = dark {
                d.dark = k;
            }
            let snap = d.clone();
            for (name, mut body) in made {
                // same design system as the rest of the design
                if !snap.frames.is_empty() {
                    crate::style::conform(&mut body, &snap);
                }
                let mut f = Frame::new(&name, dev, body);
                f.prompt = text.to_string();
                last = Some(d.add_frame(f));
            }
        }
        if let Some(id) = last {
            self.sel_frame = Some(id);
            self.sel_node = None;
            self.want.push(Action::FitAll);
        }
    }

    pub fn create_design_from_home(&mut self, ctx: &Context, blank: bool) {
        let text = self.home_prompt.trim().to_string();
        // Explore Styles (the original's default): eight style proposals first
        if !blank && !text.is_empty() && self.home_mode == 0 && self.ai_enabled() {
            self.home_prompt.clear();
            let desktop = self.home_desktop;
            self.start_explorer(&text, desktop);
            return;
        }
        let presets = theme::presets();
        let th = presets.get(self.home_theme).cloned().unwrap_or_else(theme::default_theme);
        let name = if text.is_empty() || blank { format!("Untitled design {}", self.designs.len() + 1) } else { generator::title_from_prompt(&text) };
        let mut d = Design::new(&name, th);
        if !text.is_empty() {
            d.prompts.push(text.clone());
        }
        self.designs.insert(0, d);
        self.open_design(0);
        self.home_prompt.clear();
        let desktop = self.home_desktop;
        if blank || text.is_empty() {
            let dev = if desktop { "desktop" } else { DEFAULT_PHONE };
            if let Some(d) = self.design_mut() {
                let id = d.add_frame(Frame::new("Screen 1", dev, generator::blank()));
                self.sel_frame = Some(id);
            }
        } else if self.ai_enabled() {
            // Instant Generation: skeletons of the app's screens at once, a short plan (name,
            // theme, tabs, screens), then every screen made side by side
            let refs = std::mem::take(&mut self.home_attachments);
            self.start_app_generation(&text, desktop, None, None, refs);
        } else {
            self.add_frames_local(&text, desktop);
            self.notify(ctx, "Design created offline from built-in templates");
        }
        self.dirty = true;
    }

    /// A new app made by the AI: the design shows skeletons for its screens at once (4 until
    /// the plan says how many), a short plan names the app and its screens and picks the
    /// theme (unless a style is fixed), then the screens are made side by side, each filling
    /// its skeleton when it is ready. `first` is a screen that already exists (a chosen style).
    pub fn start_app_generation(&mut self, idea: &str, desktop: bool, style: Option<String>, first: Option<u64>, refs: Vec<std::path::PathBuf>) {
        let n = if first.is_some() { 3 } else { 4 };
        let names: Vec<String> = (1..=n).map(|i| format!("Screen {}", i + usize::from(first.is_some()))).collect();
        let ids = self.add_placeholders(&names, desktop);
        self.want.push(Action::FitAll);
        let first_name = first.and_then(|f| self.design().and_then(|d| d.frame(f)).map(|f| f.name.clone()));
        self.start_ai(
            ai::Request::Plan { prompt: idea.to_string(), desktop, style, first: first_name, refs: refs.clone() },
            AiTarget::Plan { skeletons: ids, first, idea: idea.to_string(), desktop, refs },
            idea.to_string(),
        );
    }

    fn poll_ai(&mut self, ctx: &Context) {
        // start what waits while there is room
        while !self.ai_queue.is_empty() && self.ai_jobs.len() < self.ai_parallel() {
            let next = self.ai_queue.remove(0);
            self.start_ai_in(next.req, next.target, next.label, next.design);
        }
        if self.ai_jobs.is_empty() {
            return;
        }
        let mut finished = Vec::new();
        for (i, (job, _, _)) in self.ai_jobs.iter().enumerate() {
            if let Ok(r) = job.rx.try_recv() {
                finished.push((i, r));
            }
        }
        if finished.is_empty() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
            return;
        }
        // take them out from the end so the indexes stay right
        let mut done: Vec<(ai::Job, AiTarget, Option<u64>, Result<ai::Reply, String>)> = Vec::new();
        for (i, r) in finished.into_iter().rev() {
            let (job, target, did) = self.ai_jobs.remove(i);
            done.push((job, target, did, r));
        }
        for (job, target, did, result) in done.into_iter().rev() {
            self.handle_ai_result(ctx, job, target, did, result);
        }
        ctx.request_repaint();
    }

    fn handle_ai_result(&mut self, ctx: &Context, job: ai::Job, target: AiTarget, did: Option<u64>, result: Result<ai::Reply, String>) {
        let secs = job.started.elapsed().as_secs();
        // a reply for a design that is not the open one goes into its own design
        let prev = self.cur;
        let mut switched = false;
        if let Some(id) = did {
            if self.design().map(|d| d.id) != Some(id) {
                match self.designs.iter().position(|d| d.id == id) {
                    Some(i) => {
                        self.cur = Some(i);
                        switched = true;
                    }
                    None => return, // the design was deleted meanwhile
                }
            }
        }
        match result {
            Ok(reply) => {
                let msg = self.apply_ai(reply, target, &job.label);
                self.ai_last = format!("{} ({} s, {})", msg, secs, job.engine);
                if !msg.is_empty() && self.ai_jobs.is_empty() && self.ai_queue.is_empty() {
                    self.notify(ctx, msg);
                }
            }
            Err(e) if e == "stopped" => {
                self.drop_placeholders(&target);
                self.variant_failed(&target, "Stopped");
                self.ai_last = "Generation stopped".into();
                self.notify(ctx, "Generation stopped");
            }
            Err(e) => {
                self.drop_placeholders(&target);
                self.variant_failed(&target, &e);
                self.ai_last = format!("Failed: {}", e);
                self.notify(ctx, format!("{} — nothing was changed.", e));
            }
        }
        if switched {
            self.cur = prev;
            self.fix_selection();
        }
        self.dirty = true;
    }

    fn variant_failed(&mut self, target: &AiTarget, why: &str) {
        if let (AiTarget::Variant(i), Some(ex)) = (target, self.explorer.as_mut()) {
            if let Some(v) = ex.variants.get_mut(*i) {
                v.busy = false;
                v.error = Some(why.to_string());
            }
        }
    }

    /// Put generated screens into their skeleton frames (in place, at once, as the original's
    /// _replaceSkeletonWithFrame); screens beyond the skeletons become new frames beside them,
    /// and skeletons left over are taken away. Returns the frames that got a screen.
    fn fill_placeholders(&mut self, skeletons: &[u64], screens: Vec<(String, Node)>, keep_names: bool, dev: &str, prompt: &str) -> Vec<u64> {
        let mut out = Vec::new();
        let Some(d) = self.design_mut() else { return out };
        let mut free: Vec<u64> = skeletons.iter().copied().filter(|id| d.frame(*id).map(|f| f.pending).unwrap_or(false)).collect();
        for (sname, mut root) in screens {
            root.props.width = Size::Fill;
            root.props.height = Size::Fill;
            if root.props.fill.is_empty() {
                root.props.fill = "background".into();
            }
            if !free.is_empty() {
                let id = free.remove(0);
                if let Some(f) = d.frame_mut(id) {
                    f.root = root;
                    f.pending = false;
                    f.prompt = prompt.to_string();
                    if !keep_names && !sname.trim().is_empty() {
                        f.name = sname;
                    }
                    out.push(id);
                }
            } else {
                let mut f = Frame::new(&sname, dev, root);
                f.prompt = prompt.to_string();
                out.push(d.add_frame(f));
            }
        }
        d.frames.retain(|f| !(f.pending && free.contains(&f.id)));
        for id in skeletons {
            self.skel_born.remove(id);
        }
        self.fix_selection();
        out
    }

    /// Put an AI reply into the design; returns what happened in a few words.
    fn apply_ai(&mut self, reply: ai::Reply, target: AiTarget, prompt: &str) -> String {
        let desktop = self.selected_desktop() || self.home_desktop;
        let dev = if desktop { "desktop" } else { DEFAULT_PHONE };
        // every generated tree is brought onto the design's one design system first
        let reply = match (reply, self.design().cloned()) {
            (ai::Reply::Screens(mut list), Some(d)) => {
                for (_, root) in list.iter_mut() {
                    crate::style::conform(root, &d);
                }
                ai::Reply::Screens(list)
            }
            (ai::Reply::Node(mut n), Some(d)) => {
                crate::style::conform(&mut n, &d);
                ai::Reply::Node(n)
            }
            (other, _) => other,
        };
        let skeletons = match &target {
            AiTarget::NewDesign(ids) | AiTarget::NewFrames(ids) => ids.clone(),
            _ => Vec::new(),
        };
        match (reply, target) {
            (ai::Reply::Design { name, colors, dark, screens }, _) => {
                let mut list = Vec::new();
                if let Some(d) = self.design_mut() {
                    if d.frames.iter().all(|f| f.pending) || d.name.starts_with("Untitled") || d.prompts.first().map(|p| p == prompt).unwrap_or(false) {
                        d.name = name.clone();
                    }
                    for (k, v) in &colors {
                        d.theme.set_color(k, false, v.clone());
                    }
                    d.theme.ensure_readable();
                    if let Some(dk) = dark {
                        d.dark = dk;
                    }
                    let snap = d.clone();
                    for (sname, mut root) in screens {
                        crate::style::conform(&mut root, &snap);
                        list.push((sname, root));
                    }
                }
                // a new design names its screens itself
                let ids = self.fill_placeholders(&skeletons, list, false, dev, prompt);
                self.sel_frame = None;
                self.sel_node = None;
                self.want.push(Action::FitAll);
                format!("Designed \"{}\": {} screens", name, ids.len())
            }
            (ai::Reply::Screens(screens), AiTarget::Frame(fid)) => {
                if let Some((_, root)) = screens.into_iter().next() {
                    if let Some(f) = self.design_mut().and_then(|d| d.frame_mut(fid)) {
                        let mut root = root;
                        root.props.width = Size::Fill;
                        root.props.height = Size::Fill;
                        f.root = root;
                        if f.prompt.is_empty() {
                            f.prompt = prompt.to_string();
                        }
                    }
                }
                self.sel_node = None;
                "Frame updated".into()
            }
            (ai::Reply::Screens(screens), t) => {
                // the skeleton is filled where it stands and keeps its "New Screen n" name;
                // the selection and the camera stay as they are (original, filmed)
                let keep = matches!(t, AiTarget::NewFrames(_));
                let ids = self.fill_placeholders(&skeletons, screens, keep, dev, prompt);
                if skeletons.is_empty() {
                    if let Some(id) = ids.last() {
                        self.want.push(Action::Reveal(*id));
                    }
                }
                if ids.len() == 1 { "Screen added".into() } else { format!("{} screens added", ids.len()) }
            }
            (ai::Reply::Node(mut node), AiTarget::Node(fid, nid)) => {
                node.id = nid;
                let done = if let Some(f) = self.design_mut().and_then(|d| d.frame_mut(fid)) {
                    if f.root.id == nid {
                        node.props.width = Size::Fill;
                        node.props.height = Size::Fill;
                        f.root = node;
                        true
                    } else if let Some(x) = f.root.find_mut(nid) {
                        *x = node;
                        true
                    } else {
                        false
                    }
                } else {
                    false
                };
                self.sel_node = Some(nid);
                if done { "Layer updated".into() } else { "The layer was removed meanwhile; nothing changed".into() }
            }
            (ai::Reply::Node(mut node), AiTarget::ComponentNode(cid, nid)) => {
                node.id = nid;
                if let Some(c) = self.design_mut().and_then(|d| d.component_mut(cid)) {
                    if c.root.id == nid {
                        c.root = node;
                    } else if let Some(x) = c.root.find_mut(nid) {
                        *x = node;
                    }
                }
                "Component updated".into()
            }
            (ai::Reply::Node(_), _) => "Nothing to change".into(),
            (ai::Reply::Plan { name, style, nav, screens }, AiTarget::Plan { skeletons, first, idea, desktop, refs }) => {
                let dev = if desktop { "desktop" } else { DEFAULT_PHONE };
                let mut plan = screens;
                let mut ids: Vec<u64> = Vec::new();
                if let Some(d) = self.design_mut() {
                    d.name = name.clone();
                    // the plan picks the theme unless a style was chosen in the Style Explorer
                    if first.is_none() {
                        if let Some(p) = style.as_ref().and_then(|s| theme::presets().into_iter().find(|p| p.name.eq_ignore_ascii_case(s.trim()))) {
                            d.theme = p.clone();
                            d.generated_theme = Some(p);
                        }
                    }
                    // the chosen style's screen is the first planned one
                    if let Some(fid) = first {
                        if !plan.is_empty() {
                            let (fname, _) = plan.remove(0);
                            if let Some(f) = d.frame_mut(fid) {
                                f.name = fname;
                            }
                        }
                    }
                    // skeletons: renamed to the planned screens, added or taken away to match
                    let mut free: Vec<u64> = skeletons.iter().copied().filter(|id| d.frame(*id).map(|f| f.pending).unwrap_or(false)).collect();
                    for (sname, _) in &plan {
                        let id = if !free.is_empty() {
                            let id = free.remove(0);
                            if let Some(f) = d.frame_mut(id) {
                                f.name = sname.clone();
                            }
                            id
                        } else {
                            let mut f = Frame::new(sname, dev, generator::blank());
                            f.pending = true;
                            d.add_frame(f)
                        };
                        ids.push(id);
                    }
                    d.frames.retain(|f| !(f.pending && free.contains(&f.id)));
                    // frames side by side again after skeletons went away
                    let mut x = 0.0;
                    let y0 = d.frames.iter().map(|f| f.y).fold(f32::MAX, f32::min);
                    for f in d.frames.iter_mut() {
                        f.x = x;
                        f.y = if y0 == f32::MAX { 0.0 } else { y0 };
                        x += f.w + FRAME_GAP;
                    }
                }
                let n = ids.len();
                for (id, (sname, brief)) in ids.into_iter().zip(plan) {
                    self.start_ai(
                        ai::Request::Page { idea: idea.clone(), desktop, app: name.clone(), name: sname.clone(), brief, nav: nav.clone(), refs: refs.clone() },
                        AiTarget::NewFrames(vec![id]),
                        format!("{name} · {sname}"),
                    );
                }
                self.want.push(Action::FitAll);
                format!("\"{name}\": {n} screens on the way")
            }
            (ai::Reply::Variant { name, root }, AiTarget::Variant(i)) => {
                if let Some(ex) = self.explorer.as_mut() {
                    if let Some(v) = ex.variants.get_mut(i) {
                        let mut root = root;
                        crate::style::conform(&mut root, &Design::new("proposal", v.theme.clone()));
                        root.props.width = Size::Fill;
                        root.props.height = Size::Fill;
                        if root.props.fill.is_empty() {
                            root.props.fill = "background".into();
                        }
                        v.root = Some(root);
                        if !name.trim().is_empty() {
                            v.name = name.trim().to_string();
                        }
                        v.busy = false;
                        v.error = None;
                    }
                }
                String::new()
            }
            (ai::Reply::Plan { .. }, _) | (ai::Reply::Variant { .. }, _) => String::new(),
        }
    }

    // ------------------------------------------------------------ shortcuts

    fn shortcuts(&mut self, ctx: &Context) -> Vec<Action> {
        let mut out = Vec::new();
        if self.view != View::Editor {
            return out;
        }
        let typing = ctx.wants_keyboard_input();
        ctx.input_mut(|i| {
            if i.consume_key(Modifiers::COMMAND, Key::K) {
                out.push(Action::OpenPalette);
            }
            if typing {
                return;
            }
            if i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z) {
                out.push(Action::Redo);
            }
            if i.consume_key(Modifiers::COMMAND, Key::Z) {
                out.push(Action::Undo);
            }
            if i.consume_key(Modifiers::COMMAND, Key::Y) {
                out.push(Action::Redo);
            }
            if i.consume_key(Modifiers::COMMAND, Key::D) {
                out.push(Action::Duplicate);
            }
            if i.consume_key(Modifiers::COMMAND, Key::A) {
                out.push(Action::SelectAll);
            }
            if i.consume_key(Modifiers::COMMAND, Key::Equals) || i.consume_key(Modifiers::COMMAND, Key::Plus) {
                out.push(Action::ZoomIn);
            }
            if i.consume_key(Modifiers::COMMAND, Key::Minus) {
                out.push(Action::ZoomOut);
            }
            if i.consume_key(Modifiers::COMMAND, Key::Num0) || i.consume_key(Modifiers::SHIFT, Key::Num1) {
                out.push(Action::FitAll);
            }
            if i.consume_key(Modifiers::SHIFT, Key::Num2) {
                out.push(Action::FitSelection);
            }
            if i.consume_key(Modifiers::NONE, Key::Delete) || i.consume_key(Modifiers::NONE, Key::Backspace) {
                out.push(Action::Delete);
            }
            for e in &i.events {
                match e {
                    egui::Event::Copy => out.push(Action::Copy),
                    egui::Event::Cut => out.push(Action::Cut),
                    egui::Event::Paste(t) => out.push(Action::PasteJson(t.clone())),
                    _ => {}
                }
            }
        });
        if !typing && ctx.input(|i| i.key_pressed(Key::Escape)) {
            if self.sel_node.is_some() {
                // walk up to the parent like the original
                let p = self.sel_node.and_then(|n| self.current_root().and_then(|r| r.parent_of(n)));
                self.sel_node = p;
            } else {
                self.sel_frame = None;
            }
            self.comment_mode = false;
        }
        out
    }

    // ------------------------------------------------------------ screenshot / export

    fn handle_capture(&mut self, ctx: &Context) {
        let shots: Vec<Arc<egui::ColorImage>> = ctx.input(|i| {
            i.events
                .iter()
                .filter_map(|e| match e {
                    egui::Event::Screenshot { image, .. } => Some(image.clone()),
                    _ => None,
                })
                .collect()
        });
        if let Some(path) = self.screenshot.clone() {
            ctx.request_repaint();
            if self.frame_no == 115 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
            }
            if let Some(img) = shots.first() {
                let ok = save_png(img, None, &path);
                if !ok {
                    eprintln!("could not save screenshot to {}", path);
                }
                std::process::exit(if ok { 0 } else { 1 });
            }
            if self.frame_no > 600 {
                eprintln!("screenshot timed out");
                std::process::exit(2);
            }
            return;
        }
        if let Some(job) = &mut self.export {
            if !job.sent {
                if job.countdown == 0 {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
                    job.sent = true;
                } else {
                    job.countdown -= 1;
                }
                ctx.request_repaint();
            } else if let Some(img) = shots.first() {
                let job = self.export.take().unwrap();
                let ppp = ctx.pixels_per_point();
                let mut saved = Vec::new();
                let (dname, frames): (String, Vec<(u64, String, Rect)>) = match self.design() {
                    Some(d) => (
                        d.name.clone(),
                        job.frames
                            .iter()
                            .filter_map(|id| d.frame(*id))
                            .map(|f| {
                                let min = self.canvas_rect.min + self.pan + vec2(f.x, f.y) * self.zoom;
                                (f.id, f.name.clone(), Rect::from_min_size(min, vec2(f.w, f.h) * self.zoom))
                            })
                            .collect(),
                    ),
                    None => (String::new(), vec![]),
                };
                for (_, name, r) in frames {
                    let vis = r.intersect(self.canvas_rect);
                    let px = Rect::from_min_max((vis.min.to_vec2() * ppp).to_pos2(), (vis.max.to_vec2() * ppp).to_pos2());
                    let file = storage::export_dir().join(format!("{}-{}.png", storage::safe_name(&dname), storage::safe_name(&name)));
                    if save_png(img, Some(px), &file.to_string_lossy()) {
                        saved.push(file.display().to_string());
                    }
                }
                if saved.is_empty() {
                    self.notify(ctx, "Export failed");
                } else {
                    let msg = if saved.len() == 1 { format!("Exported {}", saved[0]) } else { format!("Exported {} PNGs to Downloads", saved.len()) };
                    self.notify(ctx, msg);
                }
            } else {
                ctx.request_repaint();
            }
        }
    }
}

/// The original's fit routine (sub_1000570) as a pure function: returns the new zoom and pan,
/// or None when the camera would barely change.
#[cfg(test)]
pub fn fit_camera(view: Vec2, r: Rect, current: f32, pan: Vec2) -> Option<(f32, Vec2)> {
    fit_camera_chrome(view, r, current, pan, 0.0)
}

/// fit_camera leaving `chrome_y` pixels of the height for the top bar and the prompt box
/// (the zoom is chosen in what remains; the rect is still centred in the whole view).
pub fn fit_camera_chrome(view: Vec2, r: Rect, current: f32, pan: Vec2, chrome_y: f32) -> Option<(f32, Vec2)> {
    if r.width() <= 0.0 || r.height() <= 0.0 || view.x <= 0.0 || view.y <= 0.0 || current <= 0.0 {
        return None;
    }
    let padding = (view.x.min(view.y) * FIT_PADDING_FRACTION).max(0.0).min(FIT_PADDING_MAX);
    let avail_w = (view.x - 2.0 * padding).max(1.0);
    let avail_h = (view.y - chrome_y - 2.0 * padding).max(1.0);
    let target = (avail_w / r.width())
        .min(avail_h / r.height())
        .clamp(ZOOM_MIN, ZOOM_MAX.min(FIT_MAX_ZOOM));
    let zoom_changed =
        (target - current).abs() >= FIT_MIN_ZOOM_DELTA && (target / current - 1.0).abs() >= FIT_MIN_ZOOM_RATIO;
    let zoom = if zoom_changed { target } else { current };
    let new_pan = view / 2.0 - r.center().to_vec2() * zoom;
    // how far the rect's centre would travel on screen
    let old_center = pan + r.center().to_vec2() * current;
    let moved = (old_center - view / 2.0).length() >= FIT_MIN_MOVE_PX;
    if !moved && !zoom_changed {
        return None;
    }
    Some((zoom, new_pan))
}

pub fn save_png(img: &egui::ColorImage, crop: Option<Rect>, path: &str) -> bool {
    let [w, h] = img.size;
    let (x0, y0, x1, y1) = match crop {
        Some(r) => (
            (r.min.x.max(0.0) as usize).min(w),
            (r.min.y.max(0.0) as usize).min(h),
            (r.max.x.max(0.0) as usize).min(w),
            (r.max.y.max(0.0) as usize).min(h),
        ),
        None => (0, 0, w, h),
    };
    if x1 <= x0 || y1 <= y0 {
        return false;
    }
    let mut buf = image::RgbaImage::new((x1 - x0) as u32, (y1 - y0) as u32);
    for y in y0..y1 {
        for x in x0..x1 {
            let c = img.pixels[y * w + x];
            let [r, g, b, a] = c.to_srgba_unmultiplied();
            buf.put_pixel((x - x0) as u32, (y - y0) as u32, image::Rgba([r, g, b, a.max(255)]));
        }
    }
    if let Some(parent) = std::path::Path::new(path).parent() {
        if !parent.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(parent);
        }
    }
    buf.save(path).is_ok()
}

impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        self.frame_no += 1;
        let now = ctx.input(|i| i.time);
        // fonts of the theme that finished downloading (gfonts)
        crate::gfonts::poll(ctx);
        // free photos for Image layers with the person's Pixabay key (images.rs)
        crate::images::set_key(&self.settings.pixabay_key);
        if let Some(msg) = crate::images::take_notice() {
            self.notify(ctx, msg);
        }
        self.handle_capture(ctx);
        self.step_glide(ctx);
        self.poll_agents(ctx);

        // undo/redo run before the change snapshot so they are not recorded as edits
        let mut wants: Vec<Action> = std::mem::take(&mut self.want);
        let mut keys = self.shortcuts(ctx);
        wants.append(&mut keys);
        let (hist, rest): (Vec<Action>, Vec<Action>) = wants.into_iter().partition(|a| matches!(a, Action::Undo | Action::Redo));
        for a in hist {
            self.run(ctx, a);
        }

        let before = self.design().cloned();
        self.poll_ai(ctx);
        for a in rest {
            self.run(ctx, a);
        }

        match self.view {
            View::Home => self.home_ui(ctx),
            View::Explorer => self.explorer_ui(ctx),
            View::Editor => {
                if self.cur.is_none() {
                    self.view = View::Home;
                } else {
                    self.editor_ui(ctx);
                }
            }
        }
        self.overlays(ctx);

        // change tracking for undo: one step per drag / typing burst
        if let Some(b) = before {
            let same_design = self.design().map(|d| d.id) == Some(b.id);
            if same_design && Some(&b) != self.design() {
                self.save_at = Some(now + 1.5);
                if self.pending.is_none() {
                    self.pending = Some(b);
                }
                self.last_change = now;
                ctx.request_repaint_after(std::time::Duration::from_millis(900));
            }
        }
        if self.design().is_some() && before_changed(&self.pending) {
            let pointer_down = ctx.input(|i| i.pointer.any_down());
            let typing = ctx.wants_keyboard_input();
            if !pointer_down && (!typing || now - self.last_change > 0.8) {
                self.commit_pending();
            }
        }

        if self.save_at.map(|t| now > t).unwrap_or(false) {
            self.save_at = None;
            self.dirty = true;
        }
        if self.dirty && self.screenshot.is_none() {
            if let Some(d) = self.design_mut() {
                d.updated = now_secs();
            }
            storage::save_designs(&self.designs);
            self.dirty = false;
        }
        if self.export.is_some() || self.ai_running() || self.save_at.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }
    }
}

fn before_changed(p: &Option<Design>) -> bool {
    p.is_some()
}

// ------------------------------------------------------------ look & feel

pub struct Palette {
    pub panel: Color32,
    pub canvas: Color32,
    pub border: Color32,
    pub text: Color32,
    pub weak: Color32,
    pub faint: Color32,
    pub accent: Color32,
    pub select: Color32,
    pub title_sel: Color32,
    pub pink: Color32,
    pub row_sel: Color32,
    pub band: Color32,
    pub track: Color32,
    pub field: Color32,
    pub field_border: Color32,
    pub hover: Color32,
    pub dark_button: Color32,
    pub dark_button_text: Color32,
}

/// Colours sampled from a capture of the original (app/shots/original/start.png).
pub fn pal(dark: bool) -> Palette {
    if dark {
        Palette {
            panel: Color32::from_rgb(0x17, 0x17, 0x19),
            canvas: Color32::from_rgb(0x0E, 0x0E, 0x10),
            border: Color32::from_rgb(0x2A, 0x2A, 0x2E),
            text: Color32::from_rgb(0xEC, 0xEC, 0xEE),
            weak: Color32::from_rgb(0xB0, 0xB0, 0xB6),
            faint: Color32::from_rgb(0x80, 0x80, 0x88),
            accent: Color32::from_rgb(0x6C, 0x63, 0xF0),
            select: Color32::from_rgb(0x2B, 0x6D, 0xF9),
            title_sel: Color32::from_rgb(0x8A, 0x8E, 0xF5),
            pink: Color32::from_rgb(0xC2, 0x6C, 0xA7),
            row_sel: Color32::from_rgb(0x2C, 0x2C, 0x30),
            band: Color32::from_rgb(0x1E, 0x1E, 0x21),
            track: Color32::from_rgb(0x24, 0x24, 0x28),
            field: Color32::from_rgb(0x1E, 0x1E, 0x21),
            field_border: Color32::from_rgb(0x34, 0x34, 0x38),
            hover: Color32::from_rgb(0x24, 0x24, 0x28),
            dark_button: Color32::from_rgb(0xF2, 0xF2, 0xF2),
            dark_button_text: Color32::from_rgb(0x11, 0x11, 0x11),
        }
    } else {
        Palette {
            panel: Color32::from_rgb(0xFC, 0xFC, 0xFC),
            canvas: Color32::from_rgb(0xF4, 0xF4, 0xF4),
            border: Color32::from_rgb(0xE9, 0xE9, 0xEA),
            text: Color32::from_rgb(0x0B, 0x0B, 0x0E),
            weak: Color32::from_rgb(0x45, 0x45, 0x46),
            faint: Color32::from_rgb(0x8E, 0x8E, 0x93),
            accent: Color32::from_rgb(0x44, 0x49, 0xC5),
            select: Color32::from_rgb(0x2B, 0x6D, 0xF9),
            title_sel: Color32::from_rgb(0x44, 0x49, 0xC5),
            pink: Color32::from_rgb(0xC2, 0x6C, 0xA7),
            row_sel: Color32::from_rgb(0xE1, 0xE2, 0xE2),
            band: Color32::from_rgb(0xF4, 0xF4, 0xF4),
            track: Color32::from_rgb(0xEF, 0xEF, 0xEF),
            field: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            field_border: Color32::from_rgb(0xE1, 0xE2, 0xE2),
            hover: Color32::from_rgb(0xEF, 0xEF, 0xEF),
            dark_button: Color32::from_rgb(0x0B, 0x0B, 0x0E),
            dark_button_text: Color32::WHITE,
        }
    }
}

pub fn apply_style(ctx: &Context, dark: bool) {
    let p = pal(dark);
    let mut v = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    v.panel_fill = p.panel;
    v.window_fill = p.panel;
    v.extreme_bg_color = p.field;
    v.faint_bg_color = p.hover;
    v.window_stroke = egui::Stroke::new(1.0, p.border);
    v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, p.border);
    v.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, p.text);
    v.widgets.inactive.bg_fill = p.field;
    v.widgets.inactive.weak_bg_fill = p.field;
    v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, p.field_border);
    v.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, p.text);
    v.widgets.hovered.weak_bg_fill = p.hover;
    v.widgets.hovered.bg_fill = p.hover;
    v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, p.field_border);
    v.widgets.hovered.fg_stroke = egui::Stroke::new(1.0, p.text);
    v.widgets.active.weak_bg_fill = p.hover;
    v.widgets.active.fg_stroke = egui::Stroke::new(1.0, p.text);
    v.selection.bg_fill = p.accent;
    v.selection.stroke = egui::Stroke::new(1.0, Color32::WHITE);
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = egui::CornerRadius::same(8);
    }
    v.window_corner_radius = egui::CornerRadius::same(10);
    v.menu_corner_radius = egui::CornerRadius::same(8);
    v.override_text_color = Some(p.text);
    let theme = if dark { egui::Theme::Dark } else { egui::Theme::Light };
    ctx.set_theme(theme);
    ctx.set_visuals_of(theme, v);
    ctx.style_mut_of(theme, |s| {
        s.spacing.item_spacing = vec2(6.0, 6.0);
        s.spacing.button_padding = vec2(8.0, 4.0);
        s.spacing.interact_size.y = 26.0;
        s.text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(13.0));
        s.text_styles.insert(egui::TextStyle::Button, egui::FontId::proportional(13.0));
        s.text_styles.insert(egui::TextStyle::Small, egui::FontId::proportional(11.0));
        s.text_styles.insert(egui::TextStyle::Heading, egui::FontId::proportional(18.0));
        s.text_styles.insert(egui::TextStyle::Monospace, egui::FontId::monospace(12.0));
    });
}

pub(crate) fn setup_fonts(ctx: &Context) {
    let mut fonts = egui::FontDefinitions::default();
    // the interface font of the original: Geist (SIL OFL 1.1, assets/fonts), with the system
    // UI font and egui's own fonts behind it for anything Geist lacks
    let defaults = fonts.families.get(&egui::FontFamily::Proportional).cloned().unwrap_or_default();
    let mut behind: Vec<String> = Vec::new();
    for c in ["/System/Library/Fonts/SFNS.ttf", "C:\\Windows\\Fonts\\segoeui.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"] {
        if let Ok(bytes) = std::fs::read(c) {
            fonts.font_data.insert("system-ui".into(), Arc::new(egui::FontData::from_owned(bytes)));
            behind.push("system-ui".into());
            break;
        }
    }
    behind.extend(defaults);
    for (name, bytes) in [
        ("ui-400", &include_bytes!("../assets/fonts/Geist-400.ttf")[..]),
        ("ui-500", &include_bytes!("../assets/fonts/Geist-500.ttf")[..]),
        ("ui-600", &include_bytes!("../assets/fonts/Geist-600.ttf")[..]),
        ("ui-mono", &include_bytes!("../assets/fonts/GeistMono-400.ttf")[..]),
    ] {
        fonts.font_data.insert(name.into(), Arc::new(egui::FontData::from_static(bytes)));
        let mut fam = vec![name.to_string()];
        fam.extend(behind.iter().cloned());
        fonts.families.insert(egui::FontFamily::Name(name.into()), fam);
    }
    let mut prop = vec!["ui-400".to_string()];
    prop.extend(behind.iter().cloned());
    fonts.families.insert(egui::FontFamily::Proportional, prop);
    if let Some(m) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
        m.insert(0, "ui-mono".into());
    }
    // the original's icon font: Lucide (ISC licence, assets/fonts)
    fonts.font_data.insert("lucide".into(), Arc::new(egui::FontData::from_static(include_bytes!("../assets/fonts/lucide.ttf"))));
    fonts.families.insert(egui::FontFamily::Name("lucide".into()), vec!["lucide".into()]);
    // the designs' own font: Inter (SIL OFL 1.1, assets/fonts), one family per weight, each
    // falling back to the UI font and the emoji fonts for symbols Inter lacks
    let fallbacks = fonts.families.get(&egui::FontFamily::Proportional).cloned().unwrap_or_default();
    for (name, bytes) in [
        ("design-400", &include_bytes!("../assets/fonts/Inter-Regular.ttf")[..]),
        ("design-500", &include_bytes!("../assets/fonts/Inter-Medium.ttf")[..]),
        ("design-600", &include_bytes!("../assets/fonts/Inter-SemiBold.ttf")[..]),
        ("design-700", &include_bytes!("../assets/fonts/Inter-Bold.ttf")[..]),
    ] {
        fonts.font_data.insert(name.into(), Arc::new(egui::FontData::from_static(bytes)));
        let mut fam = vec![name.to_string()];
        fam.extend(fallbacks.iter().cloned());
        fonts.families.insert(egui::FontFamily::Name(name.into()), fam);
    }
    // the themes' Google fonts are added to these as they arrive (gfonts)
    crate::gfonts::set_base(&fonts);
    ctx.set_fonts(fonts);
}

/// Markdown handed to a coding agent: what each frame is, the theme and the layout tree
/// (the original's "Export Agent Prompt" carries the same three parts).
pub fn agent_prompt(d: &Design, frames: &[&Frame]) -> String {
    let mut s = String::new();
    s.push_str(&format!("# {}\n\n", d.name));
    if let Some(p) = d.prompts.first() {
        s.push_str(&format!("## Original prompt\n\n```text\n{}\n```\n\n", p));
    }
    s.push_str("## Theme (JSON)\n\n```json\n");
    s.push_str(&serde_json::to_string_pretty(&d.theme).unwrap_or_default());
    s.push_str("\n```\n\n## Pages\n\n");
    for (i, f) in frames.iter().enumerate() {
        s.push_str(&format!("### {}. {}\n\n- Size: {:.0} x {:.0}\n", i + 1, f.name, f.w, f.h));
        if !f.prompt.is_empty() {
            s.push_str(&format!("- Page prompt: \"{}\"\n", f.prompt));
        }
        s.push_str("\n#### Layout (JSON)\n\n```json\n");
        s.push_str(&serde_json::to_string_pretty(&f.root).unwrap_or_default());
        s.push_str("\n```\n\n");
    }
    let used: Vec<&crate::model::Component> = d.components.iter().filter(|c| {
        let mut hit = false;
        for f in frames {
            f.root.walk_mut_ref(&mut |n| hit |= n.kind == Kind::Instance && n.props.component == c.id);
        }
        hit
    }).collect();
    if !used.is_empty() {
        s.push_str("## Components\n\n");
        for c in used {
            s.push_str(&format!("### {}\n\n```json\n{}\n```\n\n", c.name, serde_json::to_string_pretty(c).unwrap_or_default()));
        }
    }
    s
}
