use fullapp_i18n::t;
use std::path::{Path, PathBuf};
use fullapp_module::{ModuleId, ModuleMessage, ModuleResult, ProjectDirs, Request, Shell};

use std::collections::HashMap;
use std::sync::Arc;

use egui::{vec2, Context, Key, Modifiers, Pos2, Rect, Vec2};

use crate::design::ai;
use crate::design::generator;
use crate::design::model::*;
use crate::design::storage::{self, Settings};
use crate::design::theme;

pub const ZOOM_MIN: f32 = 0.05;
pub const ZOOM_MAX: f32 = 4.5;
pub const ZOOM_STEP: f32 = 1.25;
pub const FIT_PADDING_FRACTION: f32 = 0.32;
pub const FIT_PADDING_MAX: f32 = 96.0;
pub const FIT_MAX_ZOOM: f32 = 1.05;
pub const FIT_MIN_ZOOM_DELTA: f32 = 0.02;
pub const FIT_MIN_ZOOM_RATIO: f32 = 0.07;
pub const FIT_MIN_MOVE_PX: f32 = 8.0;
pub const UNDO_DEPTH: usize = 100;
pub const CAM_GLIDE_SECS: f64 = 0.34;
pub const FIT_CHROME_Y: f32 = 168.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraGlide {
    pub zoom: f32,
    pub pan: Vec2,
    pub from_zoom: f32,
    pub from_pan: Vec2,
    pub start: Option<f64>,
}

pub fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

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
    ToggleAppDark,
    ImportLegacy,
    SendToScreen,
    OpenStudio(u64),
    BackToCanvas,
    SelectFrame(u64),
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

#[derive(Clone, Debug, PartialEq)]
pub enum CanvasDrag {
    None,
    Pan,
    Marquee(Pos2),
    Frames(Vec<u64>),
    Resize { frame: u64, hx: f32, hy: f32, start: [f32; 4] },
    Node { frame: u64, node: u64 },
}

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
    NewFrames(Vec<u64>),
    Frame(u64),
    Node(u64, u64),
    ComponentNode(u64, u64),
    Plan { skeletons: Vec<u64>, first: Option<u64>, idea: String, desktop: bool, refs: Vec<std::path::PathBuf> },
    Variant(usize),
}

pub struct PendingAi {
    pub engine: ai::Engine,
    pub req: ai::Request,
    pub target: AiTarget,
    pub label: String,
}

pub struct App {
    design: Design,
    pub project_dir: Option<PathBuf>,
    pub demo_dir: Option<Arc<tempfile::TempDir>>,
    pub recovery: Option<String>,
    pub import: Option<crate::design::ui_import::LegacyImport>,
    pub import_rx: Option<std::sync::mpsc::Receiver<Option<PathBuf>>>,
    pub import_error: Option<String>,
    pub import_path: String,
    pub show_import: bool,
    pub photos: crate::design::images::Photos,
    ui_style: Arc<egui::Style>,
    pub view: View,
    pub studio: Option<u64>,
    pub editing: Option<(usize, usize)>,
    pub sel_frame: Option<u64>,
    pub sel_node: Option<u64>,
    pub hover_node: Option<u64>,
    pub pan: Vec2,
    pub zoom: f32,
    pub fit_pending: bool,
    pub glide: Option<CameraGlide>,
    pub prompt: String,
    pub generation_prompt: String,
    pub generation_desktop: bool,
    pub generation_theme: usize,
    pub settings: Settings,
    pub ai_config: fullapp_agent::provider::AiConfig,
    pub ai_probes: [fullapp_agent::complete::ProviderProbe; 4],
    provider_log: Vec<(bool, String)>,
    pub(crate) request_focus_provider: bool,
    request_preferences: bool,
    request_toggle_light: bool,
    pub settings_status: Option<ModuleResult>,
    pub show_left: bool,
    pub show_right: bool,
    pub palette: Option<String>,
    pub insert_query: String,
    pub comment_mode: bool,
    pub open_comment: Option<u64>,
    pub inline_edit: Option<(u64, String, Rect)>,
    pub clipboard: Option<Clip>,
    pub history: fullapp_store::History<Design>,
    pub last_change: f64,
    pub toast: Option<(String, f64)>,
    pub ai_jobs: Vec<(ai::Job, AiTarget)>,
    pub ai_queue: Vec<PendingAi>,
    pub explorer: Option<crate::design::ui_explorer::Explorer>,
    pub generation_mode: usize,
    pub generation_attachments: Vec<std::path::PathBuf>,
    pub attach_rx: Option<std::sync::mpsc::Receiver<Vec<std::path::PathBuf>>>,
    pub thumbs: std::collections::HashMap<std::path::PathBuf, egui::TextureHandle>,
    pub title_buttons: Vec<(u64, Rect, Rect)>,
    pub skel_born: std::collections::HashMap<u64, f64>,
    pub ai_last: String,
    pub last_rects: HashMap<u64, Rect>,
    pub canvas_rect: Rect,
    pub drag_frame: Option<u64>,
    pub canvas_drag: CanvasDrag,
    pub extra_frames: Vec<u64>,
    pub hover_frame: Option<u64>,
    pub list_hover_frame: Option<u64>,
    pub layer_drag: Option<u64>,
    pub drop_spot: Option<DropSpot>,
    pub layer_rows_info: Vec<(u64, Rect, usize, bool)>,
    pub scroll_layer: Option<u64>,
    pub want: Vec<Action>,
    pub renaming: Option<(u64, String)>,
    pub collapsed: std::collections::HashSet<u64>,
    pub dirty: bool,
    pub left_tab: usize,
    save_at: Option<f64>,
    history_action: Option<Action>,
    screenshots: Vec<fullapp_module::Screenshot>,
    settings_loaded: bool,
}

impl App {
    pub fn new() -> App {
        App {
            design: Design::new("Design", theme::default_theme()),
            project_dir: None,
            demo_dir: None,
            recovery: None,
            import: None,
            import_rx: None,
            import_error: None,
            import_path: String::new(),
            show_import: false,
            photos: Default::default(),
            ui_style: Arc::new(design_style(false)),
            view: View::Home,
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
            generation_prompt: String::new(),
            generation_desktop: false,
            generation_theme: 0,
            settings: Settings::default(),
            ai_config: fullapp_agent::provider::AiConfig::default(),
            ai_probes: std::array::from_fn(|_| fullapp_agent::complete::ProviderProbe::default()),
            provider_log: Vec::new(),
            request_focus_provider: false,
            request_preferences: false,
            request_toggle_light: false,
            settings_status: None,
            show_left: true,
            show_right: true,
            palette: None,
            insert_query: String::new(),
            comment_mode: false,
            open_comment: None,
            inline_edit: None,
            clipboard: None,
            history: fullapp_store::History::new(UNDO_DEPTH),
            last_change: 0.0,
            toast: None,
            ai_jobs: Vec::new(),
            ai_queue: Vec::new(),
            explorer: None,
            generation_mode: 0,
            generation_attachments: Vec::new(),
            attach_rx: None,
            thumbs: std::collections::HashMap::new(),
            title_buttons: Vec::new(),
            skel_born: std::collections::HashMap::new(),
            ai_last: String::new(),
            last_rects: HashMap::new(),
            canvas_rect: Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0)),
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
            left_tab: 0,
            save_at: None,
            history_action: None,
            screenshots: Vec::new(),
            settings_loaded: false,
        }
    }

    pub fn design(&self) -> Option<&Design> {
        Some(&self.design)
    }

    pub fn design_mut(&mut self) -> Option<&mut Design> {
        Some(&mut self.design)
    }

    pub fn asset_dir(&mut self) -> Result<PathBuf, String> {
        if let Some(dir) = &self.project_dir {
            return Ok(dir.clone());
        }
        if self.demo_dir.is_none() {
            let temp = Arc::new(tempfile::tempdir().map_err(|e| e.to_string())?);
            self.photos = crate::design::images::Photos::in_demo(temp.clone());
            self.demo_dir = Some(temp);
        }
        Ok(self.demo_dir.as_ref().unwrap().path().to_owned())
    }

    pub fn replace_design(&mut self, design: Design) {
        self.stop_ai();
        self.ai_jobs.clear();
        self.explorer = None;
        self.view = if design.frames.is_empty() { View::Home } else { View::Editor };
        self.design = design;
        self.studio = None;
        self.editing = None;
        self.sel_frame = None;
        self.sel_node = None;
        self.extra_frames.clear();
        self.inline_edit = None;
        self.renaming = None;
        self.open_comment = None;
        self.collapsed.clear();
        self.last_rects.clear();
        self.canvas_drag = CanvasDrag::None;
        self.glide = None;
        self.fit_pending = true;
        self.want.clear();
    }

    pub fn open_editor(&mut self) {
        self.view = View::Editor;
        self.fit_pending = true;
    }

    pub fn ui_style(&self) -> Arc<egui::Style> {
        self.ui_style.clone()
    }

    pub fn notify(&mut self, ctx: &Context, msg: impl Into<String>) {
        let t = ctx.input(|i| i.time);
        self.toast = Some((msg.into(), t + 4.5));
    }

    pub fn set_ai_config(&mut self, cfg: fullapp_agent::provider::AiConfig) {
        self.ai_config = cfg;
    }

    pub fn set_ai_probes(&mut self, probes: [fullapp_agent::complete::ProviderProbe; 4]) {
        self.ai_probes = probes;
    }

    pub fn is_ai_running(&self) -> bool {
        !self.ai_jobs.is_empty() || !self.ai_queue.is_empty()
    }

    pub fn take_provider_log(&mut self) -> Vec<(bool, String)> {
        std::mem::take(&mut self.provider_log)
    }

    pub fn provider_context_label(&self) -> String {
        match self.view {
            View::Home => "Design · New screen".to_string(),
            View::Explorer => {
                if let Some(ex) = &self.explorer {
                    if let Some(name) = ex.change_for.and_then(|i| ex.variants.get(i)).map(|v| v.name.as_str()) {
                        return format!("Design · {name}");
                    }
                }
                "Design · Style Explorer".to_string()
            }
            View::Editor => {
                if let Some(cid) = self.studio {
                    let comp_name = self.design().and_then(|d| d.component(cid)).map(|c| c.name.as_str()).unwrap_or("Component");
                    let node_name = self
                        .sel_node
                        .and_then(|nid| self.design().and_then(|d| d.component(cid)).and_then(|c| (nid != c.root.id).then(|| c.root.find(nid)).flatten()))
                        .map(|n| n.name.as_str());
                    return match node_name {
                        Some(n) if !n.is_empty() => format!("Design · {comp_name} / {n}"),
                        _ => format!("Design · {comp_name}"),
                    };
                }
                if let Some(fid) = self.sel_frame {
                    let frames = self.selected_frames();
                    let root_id = self.design().and_then(|d| d.frame(fid)).map(|f| f.root.id);
                    let sel_child = self.sel_node.filter(|n| Some(*n) != root_id);
                    if frames.len() > 1 && sel_child.is_none() {
                        return format!("Design · {} screens", frames.len());
                    }
                    let frame_name = self.design().and_then(|d| d.frame(fid)).map(|f| f.name.as_str()).unwrap_or("Screen");
                    let node_name = sel_child
                        .and_then(|nid| self.design().and_then(|d| d.frame(fid)).and_then(|f| f.root.find(nid)))
                        .map(|n| {
                            if n.kind == Kind::Instance {
                                format!("@{}", n.name.to_lowercase().replace(' ', "_"))
                            } else {
                                n.name.clone()
                            }
                        });
                    return match node_name {
                        Some(n) if !n.is_empty() => format!("Design · {frame_name} / {n}"),
                        _ => format!("Design · {frame_name}"),
                    };
                }
                "Design · New screen".to_string()
            }
        }
    }

    pub fn submit_external_prompt(&mut self, ctx: &egui::Context, text: &str) -> String {
        let trimmed = text.trim().to_string();
        if trimmed.is_empty() {
            return String::new();
        }
        self.prompt = trimmed.clone();
        match self.view {
            View::Home => {
                self.generation_prompt = trimmed;
                self.create_design_from_home(ctx, false);
                if self.is_ai_running() {
                    "Generating design...".to_string()
                } else {
                    "Design created from templates.".to_string()
                }
            }
            View::Explorer => {
                if let Some(i) = self.explorer.as_ref().and_then(|e| e.change_for) {
                    let (name, base) = {
                        let ex = self.explorer.as_mut().unwrap();
                        ex.change_for = None;
                        (
                            ex.variants.get(i).map(|v| v.name.clone()).unwrap_or_else(|| "style".into()),
                            ex.variants.get(i).and_then(|v| v.root.clone()),
                        )
                    };
                    self.request_variant(i, base, Some(trimmed));
                    if self.is_ai_running() {
                        format!("Updating {name}...")
                    } else {
                        "No AI provider configured.".to_string()
                    }
                } else {
                    self.generation_prompt = trimmed;
                    self.create_design_from_home(ctx, false);
                    if self.is_ai_running() {
                        "Generating design...".to_string()
                    } else {
                        "Design created from templates.".to_string()
                    }
                }
            }
            View::Editor => {
                let target = self
                    .provider_context_label()
                    .strip_prefix("Design · ")
                    .unwrap_or("screen")
                    .to_string();
                let had_target = self.studio.is_some() || self.sel_frame.is_some();
                self.submit_prompt(ctx);
                if self.is_ai_running() {
                    if had_target {
                        format!("Updating {target}...")
                    } else {
                        "Generating screen...".to_string()
                    }
                } else if let Some((msg, _)) = &self.toast {
                    msg.clone()
                } else if had_target {
                    format!("Updated {target}.")
                } else {
                    "Screen created from templates.".to_string()
                }
            }
        }
    }

    pub fn ai_enabled(&self) -> bool {
        self.engine().is_some()
    }

    pub fn engine(&self) -> Option<ai::Engine> {
        let active = self.ai_config.active;
        let probe = &self.ai_probes[active.index()];
        fullapp_agent::complete::resolve_route_cached(&self.ai_config, active, probe)
    }

    pub fn ai_parallel(&self) -> usize {
        self.ai_config.runtime.effective_design_parallel()
    }

    pub fn start_ai(&mut self, req: ai::Request, target: AiTarget, label: String) {
        let Some(engine) = self.engine() else { return };
        self.start_ai_with(engine, req, target, label);
    }

    pub(crate) fn start_ai_with(&mut self, engine: ai::Engine, req: ai::Request, target: AiTarget, label: String) {
        if self.ai_jobs.len() >= self.ai_parallel() {
            self.ai_queue.push(PendingAi { engine, req, target, label });
            return;
        }
        let skip = match &target {
            AiTarget::Frame(f) | AiTarget::Node(f, _) => Some(*f),
            _ => None,
        };
        let d = self.design();
        let (context, comps) = d.map(|d| (ai::design_context(d, skip), d.components.clone())).unwrap_or_default();
        let job = ai::start(engine, req, context, comps, label, self.ai_config.clone());
        self.ai_jobs.push((job, target));
    }

    pub fn stop_ai(&mut self) {
        let had_work = !self.ai_jobs.is_empty() || !self.ai_queue.is_empty();
        let running: Vec<_> = self.ai_jobs.drain(..).collect();
        for (job, target) in running {
            job.stop();
            self.drop_placeholders(&target);
            self.variant_failed(&target, &t!("design-stopped"));
        }
        let queued: Vec<PendingAi> = self.ai_queue.drain(..).collect();
        for q in queued {
            self.drop_placeholders(&q.target);
            self.variant_failed(&q.target, &t!("design-stopped"));
        }
        if had_work {
            self.ai_last = t!("design-generation-stopped");
            self.provider_log.push((false, self.ai_last.clone()));
        }
    }

    pub fn next_new_screen_name(&self) -> String {
        let n = self
            .design()
            .map(|d| d.frames.iter().filter_map(|f| f.name.strip_prefix("New Screen ").and_then(|k| k.trim().parse::<u32>().ok())).max().unwrap_or(0))
            .unwrap_or(0);
        format!("New Screen {}", n + 1)
    }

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

    fn drop_placeholders(&mut self, target: &AiTarget) {
        let ids = match target {
            AiTarget::NewFrames(ids) => ids.clone(),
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

    pub fn busy_frames(&self) -> Vec<(u64, Option<u64>, bool)> {
        let mut out = Vec::new();
        for (_, t) in &self.ai_jobs {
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
                return false;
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

    fn commit_pending(&mut self) {
        self.history.commit();
    }

    fn do_undo(&mut self, ctx: &Context) {
        if self.history.undo(&mut self.design) {
            self.dirty = true;
            self.queue_save(ctx);
            self.fix_selection();
        } else {
            self.notify(ctx, &t!("design-nothing-to-undo"));
        }
    }

    fn do_redo(&mut self, ctx: &Context) {
        self.commit_pending();
        if self.history.redo(&mut self.design) {
            self.dirty = true;
            self.queue_save(ctx);
            self.fix_selection();
        } else {
            self.notify(ctx, &t!("design-nothing-to-redo"));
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

    pub fn fit_rect(&mut self, r: Rect) {
        if let Some((zoom, pan)) = fit_camera_chrome(self.canvas_rect.size(), r, self.zoom, self.pan, FIT_CHROME_Y) {
            self.glide_to(zoom, pan);
        }
    }

    pub fn fit_rect_now(&mut self, r: Rect) {
        if let Some((zoom, pan)) = fit_camera_chrome(self.canvas_rect.size(), r, self.zoom, self.pan, FIT_CHROME_Y) {
            self.glide = None;
            self.zoom = zoom;
            self.pan = pan;
        }
    }

    pub fn glide_to(&mut self, zoom: f32, pan: Vec2) {
        self.glide = Some(CameraGlide { zoom, pan, from_zoom: self.zoom, from_pan: self.pan, start: None });
    }

    fn step_glide(&mut self, ctx: &Context) {
        let Some(mut g) = self.glide else { return };
        let now = ctx.input(|i| i.time);
        let start = *g.start.get_or_insert(now - 1.0 / 60.0);
        let (z, p, done) = glide_at(&g, now - start);
        self.zoom = z;
        self.pan = p;
        self.glide = if done { None } else { Some(g) };
        if !done {
            ctx.request_repaint();
        }
    }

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

    pub fn glide_zoom_about(&mut self, new_zoom: f32, about: Pos2) {
        let (cur_z, cur_p) = self.glide.map(|g| (g.zoom, g.pan)).unwrap_or((self.zoom, self.pan));
        let new = new_zoom.clamp(ZOOM_MIN, ZOOM_MAX);
        let p = about - self.canvas_rect.min;
        let pan = p - (p - cur_p) * (new / cur_z);
        self.glide_to(new, pan);
    }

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
                    self.view = View::Editor;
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
            Action::ToggleLeft => self.show_left = !self.show_left,
            Action::ToggleRight => self.show_right = !self.show_right,
            Action::ExportPng(all) => self.export_frames(ctx, all, false),
            Action::SendToScreen => self.export_frames(ctx, false, true),
            Action::ImportLegacy => self.choose_legacy(),
            Action::ExportPrompt => {
                let Some(d) = self.design() else { return };
                let picked = self.selected_frames();
                let frames: Vec<&Frame> = if picked.is_empty() {
                    d.frames.iter().collect()
                } else {
                    picked.iter().filter_map(|id| d.frame(*id)).collect()
                };
                if frames.is_empty() {
                    self.notify(ctx, &t!("design-select-a-frame-to-export-its"));
                    return;
                }
                let md = agent_prompt(d, &frames);
                let name: String = frames[0].name.chars().map(|c| if c.is_alphanumeric() { c } else { '-' }).collect();
                let Some(path) = rfd::FileDialog::new().set_file_name(format!("{name}-prompt.md")).save_file() else { return };
                let msg = match fullapp_store::atomic_write(&path, md.as_bytes()) {
                    Ok(()) => t!("design-saved-path", path = path.display().to_string()),
                    Err(e) => t!("design-prompt-not-saved", error = e.to_string()),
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
                    self.notify(ctx, &t!("design-copied-dsl-to-the-clipboard"));
                }
            }
            Action::CopyTheme => {
                if let Some(t) = self.design().and_then(|d| serde_json::to_string_pretty(&d.theme).ok()) {
                    ctx.copy_text(t);
                    self.notify(ctx, &t!("design-copied-theme"));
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
            Action::OpenSettings => self.request_preferences = true,
            Action::GoHome => {
                self.commit_pending();
                self.view = View::Home;
                self.studio = None;
                self.sel_node = None;
            }
            Action::ToggleAppDark => self.request_toggle_light = true,
            Action::ToggleComments => self.comment_mode = !self.comment_mode,
        }
    }

    fn delete_selection(&mut self) {
        if let Some(n) = self.sel_node {
            let root_id = self.current_root().map(|r| r.id);
            if Some(n) == root_id {
                return;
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
            self.notify(ctx, &t!("design-select-a-layer-to-turn-into"));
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
        self.notify(ctx, t!("design-component-created", name = name.as_str()));
    }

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
        let engine = self.engine();
        if let Some(cid) = self.studio {
            if let Some(engine) = engine {
                if let Some(c) = self.design().and_then(|d| d.component(cid)).cloned() {
                    let nid = self.sel_node.filter(|n| c.root.find(*n).is_some()).unwrap_or(c.root.id);
                    let node = c.root.find(nid).cloned().unwrap_or(c.root.clone());
                    let where_ = format!("the shared component \"{}\"", c.name);
                    self.start_ai_with(engine, ai::Request::EditNode { prompt: text.clone(), where_, node }, AiTarget::ComponentNode(cid, nid), text);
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
                if let Some(engine) = engine {
                    let root_id = self.design().and_then(|d| d.frame(fid)).map(|f| f.root.id);
                    match self.sel_node.filter(|n| Some(*n) != root_id) {
                        Some(nid) => {
                            let found = self.design().and_then(|d| d.frame(fid)).and_then(|f| f.root.find(nid).cloned().map(|n| (f.name.clone(), n)));
                            if let Some((fname, node)) = found {
                                let where_ = format!("the screen \"{}\"", fname);
                                self.start_ai_with(engine, ai::Request::EditNode { prompt: text.clone(), where_, node }, AiTarget::Node(fid, nid), text);
                            }
                        }
                        None => {
                            for f in frames {
                                let found = self.design().and_then(|d| d.frame(f)).map(|fr| (fr.name.clone(), fr.root.clone(), fr.is_desktop()));
                                if let Some((name, screen, desk)) = found {
                                    self.start_ai_with(engine.clone(), ai::Request::EditScreen { prompt: text.clone(), desktop: desk, name, screen }, AiTarget::Frame(f), text.clone());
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
                if let Some(engine) = engine {
                    let name = self.next_new_screen_name();
                    let ids = self.add_placeholders(&[name], desktop);
                    self.start_ai_with(engine, ai::Request::NewScreens { prompt: text.clone(), desktop }, AiTarget::NewFrames(ids), text);
                } else {
                    self.add_frames_local(&text, desktop);
                    let n = self.design().map(|d| d.frames.len()).unwrap_or(0);
                    self.notify(ctx, t!("design-screen-created-offline", count = n));
                }
            }
        }
    }

    pub fn regenerate_frame(&mut self, ctx: &Context, fid: u64) {
        let Some((prompt, name, screen, desk)) = self.design().and_then(|d| d.frame(fid)).map(|f| (f.prompt.clone(), f.name.clone(), f.root.clone(), f.is_desktop())) else { return };
        let ask = if prompt.trim().is_empty() { format!("Redesign the screen \"{}\" with a fresh, polished layout, keeping its content and purpose.", name) } else { format!("Generate this screen again from scratch, differently: {}", prompt) };
        if let Some(engine) = self.engine() {
            self.start_ai_with(engine, ai::Request::EditScreen { prompt: ask.clone(), desktop: desk, name, screen }, AiTarget::Frame(fid), ask);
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
            self.notify(ctx, &t!("design-frame-regenerated-from-offline-templates"));
        } else {
            self.notify(ctx, &t!("design-connect-claude-or-codex-bottom-of"));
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
                if !snap.frames.is_empty() {
                    crate::design::style::conform(&mut body, &snap);
                }
                let mut f = Frame::new(&name, dev, body);
                f.prompt = text.to_string();
                last = Some(d.add_frame(f));
            }
        }
        if let Some(id) = last {
            self.view = View::Editor;
            self.sel_frame = Some(id);
            self.sel_node = None;
            self.want.push(Action::FitAll);
        }
    }

    pub fn create_design_from_home(&mut self, ctx: &Context, blank: bool) {
        let text = self.generation_prompt.trim().to_string();
        let engine = if !blank && !text.is_empty() { self.engine() } else { None };
        if !blank && !text.is_empty() && self.generation_mode == 0 {
            if let Some(engine) = engine {
                self.generation_prompt.clear();
                let desktop = self.generation_desktop;
                self.start_explorer_with(engine, &text, desktop);
                return;
            }
        }
        let th = theme::presets().get(self.generation_theme).cloned().unwrap_or_else(theme::default_theme);
        let name = if text.is_empty() || blank { "Untitled design".to_string() } else { generator::title_from_prompt(&text) };
        let mut d = Design::new(&name, th);
        if !text.is_empty() {
            d.prompts.push(text.clone());
        }
        self.history.record(self.design.clone());
        self.replace_design(d);
        self.generation_prompt.clear();
        let desktop = self.generation_desktop;
        if blank || text.is_empty() {
            let dev = if desktop { "desktop" } else { DEFAULT_PHONE };
            if let Some(d) = self.design_mut() {
                let id = d.add_frame(Frame::new("Screen 1", dev, generator::blank()));
                self.sel_frame = Some(id);
            }
            self.open_editor();
        } else if let Some(engine) = engine {
            let refs = self.take_attachments();
            self.start_app_generation_with(engine, &text, desktop, None, None, refs);
        } else {
            self.add_frames_local(&text, desktop);
            self.notify(ctx, t!("design-created-offline"));
        }
        self.dirty = true;
        self.queue_save(ctx);
    }

    pub fn delete_design(&mut self, ctx: &Context) {
        self.history.record(self.design.clone());
        self.replace_design(Design::new("Untitled design", theme::default_theme()));
        self.dirty = true;
        self.queue_save(ctx);
        self.notify(ctx, t!("design-project-deleted"));
    }

    pub fn generate_app(&mut self, ctx: &Context) {
        let text = std::mem::take(&mut self.generation_prompt);
        let text = text.trim();
        if text.is_empty() {
            return;
        }
        let engine = self.engine();
        if self.generation_mode == 0 {
            if let Some(engine) = engine {
                self.start_explorer_with(engine, text, self.generation_desktop);
                return;
            }
        }
        if self.design.frames.is_empty() {
            if let Some(theme) = theme::presets().into_iter().nth(self.generation_theme) {
                self.design.theme = theme.clone();
                self.design.generated_theme = Some(theme);
            }
        }
        self.design.prompts.insert(0, text.to_owned());
        if let Some(engine) = engine {
            let refs = self.take_attachments();
            self.start_app_generation_with(engine, text, self.generation_desktop, None, None, refs);
        } else {
            self.add_frames_local(text, self.generation_desktop);
            self.notify(ctx, &t!("design-frames-generated-from-built-in-templates"));
        }
    }

    pub fn start_app_generation(&mut self, idea: &str, desktop: bool, style: Option<String>, first: Option<u64>, refs: Vec<std::path::PathBuf>) {
        let Some(engine) = self.engine() else { return };
        self.start_app_generation_with(engine, idea, desktop, style, first, refs);
    }

    pub(crate) fn start_app_generation_with(&mut self, engine: ai::Engine, idea: &str, desktop: bool, style: Option<String>, first: Option<u64>, refs: Vec<std::path::PathBuf>) {
        self.view = View::Editor;
        let n = if first.is_some() { 3 } else { 4 };
        let names: Vec<String> = (1..=n).map(|i| format!("Screen {}", i + usize::from(first.is_some()))).collect();
        let ids = self.add_placeholders(&names, desktop);
        self.want.push(Action::FitAll);
        let first_name = first.and_then(|f| self.design().and_then(|d| d.frame(f)).map(|f| f.name.clone()));
        self.start_ai_with(
            engine,
            ai::Request::Plan { prompt: idea.to_string(), desktop, style, first: first_name, refs: refs.clone() },
            AiTarget::Plan { skeletons: ids, first, idea: idea.to_string(), desktop, refs },
            idea.to_string(),
        );
    }

    fn poll_ai(&mut self, ctx: &Context) {
        while !self.ai_queue.is_empty() && self.ai_jobs.len() < self.ai_parallel() {
            let next = self.ai_queue.remove(0);
            self.start_ai_with(next.engine, next.req, next.target, next.label);
        }
        if self.ai_jobs.is_empty() {
            return;
        }
        let mut finished = Vec::new();
        for (i, (job, _)) in self.ai_jobs.iter().enumerate() {
            match job.rx.try_recv() {
                Ok(result) => finished.push((i, result)),
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    finished.push((i, Err(t!("design-generation-worker-stopped-unexpectedly"))));
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
        if finished.is_empty() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
            return;
        }
        self.commit_pending();
        let mut done: Vec<_> = Vec::new();
        for (i, r) in finished.into_iter().rev() {
            let (job, target) = self.ai_jobs.remove(i);
            done.push((job, target, r));
        }
        for (job, target, result) in done.into_iter().rev() {
            self.handle_ai_result(ctx, job, target, result);
        }
        ctx.request_repaint();
    }

    fn handle_ai_result(&mut self, ctx: &Context, job: ai::Job, target: AiTarget, result: Result<ai::Reply, String>) {
        let secs = job.started.elapsed().as_secs();
        match result {
            Ok(reply) => {
                let msg = self.apply_ai(reply, target, &job.label);
                self.ai_last = format!("{} ({} s, {})", msg, secs, job.engine);
                if !msg.is_empty() {
                    self.provider_log.push((false, format!("{} ({} s, {})", msg, secs, job.engine)));
                    if self.ai_jobs.is_empty() && self.ai_queue.is_empty() {
                        self.notify(ctx, msg);
                    }
                } else if self.ai_jobs.is_empty() && self.ai_queue.is_empty() {
                    if let Some(ex) = &self.explorer {
                        self.provider_log.push((false, format!("Style Explorer ready ({} variants, {} s, {})", ex.ready(), secs, job.engine)));
                    }
                }
            }
            Err(e) if e == "stopped" => {
                self.drop_placeholders(&target);
                self.variant_failed(&target, &t!("design-stopped"));
                self.ai_last = t!("design-generation-stopped");
                self.provider_log.push((false, self.ai_last.clone()));
                self.notify(ctx, &t!("design-generation-stopped"));
            }
            Err(e) => {
                self.drop_placeholders(&target);
                self.variant_failed(&target, &e);
                self.ai_last = t!("design-failed", error = e.to_string());
                self.provider_log.push((true, self.ai_last.clone()));
                self.notify(ctx, t!("design-failed-nothing-changed", error = e.to_string()));
            }
        }
    }

    fn variant_failed(&mut self, target: &AiTarget, why: &str) {
        if let (AiTarget::Variant(i), Some(ex)) = (target, self.explorer.as_mut()) {
            if let Some(v) = ex.variants.get_mut(*i) {
                v.busy = false;
                v.error = Some(why.to_string());
            }
        }
    }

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

    fn apply_ai(&mut self, reply: ai::Reply, target: AiTarget, prompt: &str) -> String {
        let desktop = self.selected_desktop() || self.generation_desktop;
        let dev = if desktop { "desktop" } else { DEFAULT_PHONE };
        let reply = match (reply, self.design().cloned()) {
            (ai::Reply::Screens(mut list), Some(d)) => {
                for (_, root) in list.iter_mut() {
                    crate::design::style::conform(root, &d);
                }
                ai::Reply::Screens(list)
            }
            (ai::Reply::Node(mut n), Some(d)) => {
                crate::design::style::conform(&mut n, &d);
                ai::Reply::Node(n)
            }
            (other, _) => other,
        };
        let skeletons = match &target {
            AiTarget::NewFrames(ids) => ids.clone(),
            _ => Vec::new(),
        };
        match (reply, target) {
            (ai::Reply::Design { name, colors, dark, screens }, _) => {
                let mut list = Vec::new();
                if let Some(d) = self.design_mut() {
                    if d.frames.iter().all(|f| f.pending) || d.name.starts_with("Untitled") || d.prompts.first().map(|p| p == prompt).unwrap_or(false) {
                        if d.frames.iter().all(|f| f.pending) {
                        d.name = name.clone();
                    }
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
                        crate::design::style::conform(&mut root, &snap);
                        list.push((sname, root));
                    }
                }
                let ids = self.fill_placeholders(&skeletons, list, false, dev, prompt);
                self.sel_frame = None;
                self.sel_node = None;
                self.want.push(Action::FitAll);
                t!("design-designed", name = name.as_str(), count = ids.len())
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
                t!("design-frame-updated")
            }
            (ai::Reply::Screens(screens), t) => {
                let keep = matches!(t, AiTarget::NewFrames(_));
                let ids = self.fill_placeholders(&skeletons, screens, keep, dev, prompt);
                if skeletons.is_empty() {
                    if let Some(id) = ids.last() {
                        self.want.push(Action::Reveal(*id));
                    }
                }
                if ids.len() == 1 { t!("design-screen-added") } else { t!("design-screens-added", count = ids.len()) }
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
                if done { t!("design-layer-updated") } else { t!("design-the-layer-was-removed-meanwhile-nothing") }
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
                t!("design-component-updated")
            }
            (ai::Reply::Node(_), _) => t!("design-nothing-to-change"),
            (ai::Reply::Plan { name, style, nav, screens }, AiTarget::Plan { skeletons, first, idea, desktop, refs }) => {
                let dev = if desktop { "desktop" } else { DEFAULT_PHONE };
                let mut plan = screens;
                let mut ids: Vec<u64> = Vec::new();
                if let Some(d) = self.design_mut() {
                    if d.frames.iter().all(|f| f.pending) {
                        d.name = name.clone();
                    }
                    if first.is_none() && d.frames.iter().all(|f| f.pending) {
                        if let Some(p) = style.as_ref().and_then(|s| theme::presets().into_iter().find(|p| p.name.eq_ignore_ascii_case(s.trim()))) {
                            d.theme = p.clone();
                            d.generated_theme = Some(p);
                        }
                    }
                    if let Some(fid) = first {
                        if !plan.is_empty() {
                            let (fname, _) = plan.remove(0);
                            if let Some(f) = d.frame_mut(fid) {
                                f.name = fname;
                            }
                        }
                    }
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
                    if let Some((mut x, y)) = ids.first().and_then(|id| d.frame(*id)).map(|f| (f.x, f.y)) {
                        for id in &ids {
                            if let Some(f) = d.frame_mut(*id) {
                                f.x = x;
                                f.y = y;
                                x += f.w + FRAME_GAP;
                            }
                        }
                    }
                }
                let n = ids.len();
                if let Some(engine) = self.engine() {
                    for (id, (sname, brief)) in ids.into_iter().zip(plan) {
                        self.start_ai_with(
                            engine.clone(),
                            ai::Request::Page { idea: idea.clone(), desktop, app: name.clone(), name: sname.clone(), brief, nav: nav.clone(), refs: refs.clone() },
                            AiTarget::NewFrames(vec![id]),
                            format!("{name} · {sname}"),
                        );
                    }
                }
                self.want.push(Action::FitAll);
                format!("\"{name}\": {n} screens on the way")
            }
            (ai::Reply::Variant { name, root }, AiTarget::Variant(i)) => {
                if let Some(ex) = self.explorer.as_mut() {
                    if let Some(v) = ex.variants.get_mut(i) {
                        let mut root = root;
                        crate::design::style::conform(&mut root, &Design::new("proposal", v.theme.clone()));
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

    fn shortcuts(&mut self, ctx: &Context) -> Vec<Action> {
        let mut out = Vec::new();
        if self.view == View::Home {
            ctx.input_mut(|i| {
                if i.consume_key(Modifiers::COMMAND, Key::K) {
                    out.push(Action::OpenPalette);
                }
            });
            return out;
        }
        if self.view != View::Editor {
            return out;
        }
        if self.show_import {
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
                let p = self.sel_node.and_then(|n| self.current_root().and_then(|r| r.parent_of(n)));
                self.sel_node = p;
            } else {
                self.sel_frame = None;
            }
            self.comment_mode = false;
        }
        out
    }

}

#[cfg(test)]
pub fn fit_camera(view: Vec2, r: Rect, current: f32, pan: Vec2) -> Option<(f32, Vec2)> {
    fit_camera_chrome(view, r, current, pan, 0.0)
}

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
    let old_center = pan + r.center().to_vec2() * current;
    let moved = (old_center - view / 2.0).length() >= FIT_MIN_MOVE_PX;
    if !moved && !zoom_changed {
        return None;
    }
    Some((zoom, new_pan))
}

impl App {
    pub(crate) fn open(&mut self, dirs: &ProjectDirs) -> ModuleResult {
        let (mut design, recovery) = storage::open_design(dirs)?;
        design.updated = now_secs();
        self.replace_design(design);
        self.project_dir = Some(dirs.design.clone());
        self.photos = crate::design::images::Photos::new(self.project_dir.clone());
        self.recovery = recovery;
        Ok(())
    }

    pub(crate) fn reset(&mut self, name: &str) {
        let ai_config = self.ai_config.clone();
        let ai_probes = self.ai_probes.clone();
        *self = Self::new();
        self.ai_config = ai_config;
        self.ai_probes = ai_probes;
        self.design.name = name.to_string();
    }

    pub(crate) fn toolbar(&mut self, ui: &mut egui::Ui, shell: &mut Shell) {
        let text = |label: &str| egui::Button::new(label).frame_when_inactive(false);
        if ui.add(text(&t!("design-import-design-ellipsis"))).clicked() {
            self.choose_legacy();
        }
        let frame = self.sel_frame.and_then(|id| self.design.frame(id)).filter(|frame| !frame.pending).map(|frame| frame.id);
        if ui.add_enabled(frame.is_some(), text(&t!("design-send-frame-to-build"))).clicked() {
            if let Some(frame) = frame {
                match crate::design::transfer::frame_for_build(&self.design, frame) {
                    Ok(transfer) => shell.request(Request::Send {
                        to: ModuleId::Build,
                        message: ModuleMessage::ImportDesign(transfer),
                    }),
                    Err(error) => self.notify(ui.ctx(), t!("design-frame-not-sent", error = error.to_string())),
                }
            }
        }
    }

    pub fn preferences(&mut self, ui: &mut egui::Ui, shell: &mut Shell) {
        self.load_preferences();
        self.sync_ui_theme(shell.light());
        ui.scope(|ui| {
            ui.set_style(self.ui_style());
            self.settings_ui(ui);
        });
    }

    #[allow(dead_code)]
    pub(crate) fn ui(&mut self, ctx: &Context, shell: &mut Shell) {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| self.embed_ui(ui, shell));
    }

    pub(crate) fn embed_ui(&mut self, ui: &mut egui::Ui, shell: &mut Shell) {
        let ctx = ui.ctx().clone();
        self.sync_ui_theme(shell.light());
        self.step_glide(&ctx);

        let mut wants = self.shortcuts(&ctx);
        wants.extend(self.history_action.take());
        wants.extend(std::mem::take(&mut self.want));
        let (history, actions): (Vec<_>, _) = wants.into_iter()
            .partition(|a| matches!(a, Action::Undo | Action::Redo));
        for action in history {
            self.run(&ctx, action);
        }

        let before = self.design.clone();
        for action in actions {
            self.run(&ctx, action);
        }
        self.recovery_ui(ui);
        if self.view == View::Editor {
            ui.horizontal(|ui| self.toolbar(ui, shell));
        }
        match self.view {
            View::Home => self.home_ui(ui),
            View::Explorer => self.explorer_ui(ui),
            View::Editor => self.editor_ui(ui),
        }
        self.overlays(&ctx);
        self.track_change(&ctx, before);
        self.import_ui(&ctx);

        let now = ctx.input(|i| i.time);
        if self.history.is_pending() && !ctx.input(|i| i.pointer.any_down())
            && (!ctx.wants_keyboard_input() || now - self.last_change > 0.8)
        {
            self.commit_pending();
        }

        if std::mem::take(&mut self.request_focus_provider) {
            shell.request(Request::FocusProvider);
        }
        if std::mem::take(&mut self.request_preferences) {
            shell.request(Request::Preferences(ModuleId::Design));
        }
        if std::mem::take(&mut self.request_toggle_light) {
            shell.request(Request::ToggleLight);
        }
        for screenshot in self.screenshots.drain(..) {
            shell.request(Request::Send {
                to: ModuleId::Screen,
                message: ModuleMessage::Screenshot(screenshot),
            });
        }
        if !self.want.is_empty() {
            ctx.request_repaint();
        }
    }

    pub(crate) fn tick(&mut self, ctx: &Context, _shell: &mut Shell) {
        self.load_preferences();
        crate::design::gfonts::poll(ctx);
        if self.project_dir.is_none() && self.demo_dir.is_none() && !self.settings.pixabay_key.is_empty() {
            if let Err(err) = self.asset_dir() {
                self.notify(ctx, err);
            }
        }
        self.photos.set_key(&self.settings.pixabay_key);
        self.photos.poll(ctx);
        if let Some(msg) = self.photos.take_notice() {
            self.notify(ctx, msg);
        }

        if let Some(action) = self.history_action.take() {
            self.run(ctx, action);
        }
        let before = self.design.clone();
        self.poll_ai(ctx);
        self.poll_import(ctx);
        self.poll_attachments(ctx);
        self.track_change(ctx, before);

        if let Some(at) = self.save_at {
            let now = ctx.input(|i| i.time);
            if now >= at {
                self.save_at = None;
                if let Some(dir) = &self.project_dir {
                    let dir = dir.clone();
                    if let Err(err) = self.save_to(&dir) {
                        self.notify(ctx, err);
                    }
                }
            } else {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(at - now));
            }
        }
    }

    pub(crate) fn undo(&mut self) {
        self.history_action = Some(Action::Undo);
    }

    pub(crate) fn redo(&mut self) {
        self.history_action = Some(Action::Redo);
    }

    pub(crate) fn dirty(&self) -> bool {
        self.dirty
    }

    pub(crate) fn save(&mut self, dirs: &ProjectDirs) -> ModuleResult {
        self.save_to(&dirs.design)
    }

    pub(crate) fn receive(&mut self, message: ModuleMessage, _shell: &mut Shell) -> ModuleResult {
        match message {
            ModuleMessage::OpenFile(path) => self.read_legacy(&path),
            ModuleMessage::ApplyTheme(theme) => {
                let updated = crate::design::theme::apply_build_theme(&self.design.theme, theme);
                if updated != self.design.theme {
                    self.commit_pending();
                    self.history.record(self.design.clone());
                    if self.design.generated_theme.is_none() {
                        self.design.generated_theme = Some(self.design.theme.clone());
                    }
                    self.design.theme = updated;
                    self.dirty = true;
                    if let Some(directory) = self.project_dir.clone() {
                        self.save_to(&directory)?;
                    }
                }
                Ok(())
            }
            _ => Err(t!("design-cannot-receive")),
        }
    }

    pub(crate) fn close(&mut self) {
        self.stop_ai();
        let ai_config = self.ai_config.clone();
        let ai_probes = self.ai_probes.clone();
        *self = Self::new();
        self.ai_config = ai_config;
        self.ai_probes = ai_probes;
    }
}

impl App {
    fn load_preferences(&mut self) {
        if self.settings_loaded {
            return;
        }
        match storage::load_settings() {
            Ok(settings) => self.settings = settings,
            Err(error) => self.settings_status = Some(Err(error)),
        }
        self.settings_loaded = true;
    }

    fn sync_ui_theme(&mut self, light: bool) {
        self.settings.dark_ui = !light;
        if self.ui_style.visuals.dark_mode != self.settings.dark_ui {
            self.ui_style = Arc::new(design_style(self.settings.dark_ui));
        }
    }

    fn track_change(&mut self, ctx: &Context, before: Design) {
        if self.design == before {
            return;
        }
        if self.design.theme != before.theme && self.design.generated_theme.is_none() {
            self.design.generated_theme = Some(before.theme.clone());
        }
        let now = ctx.input(|i| i.time);
        self.history.begin(|| before);
        self.last_change = now;
        self.dirty = true;
        self.queue_save(ctx);
    }

    pub fn import_design(&mut self, design: Design) -> ModuleResult {
        if let Some(dir) = &self.project_dir {
            storage::save_design(dir, &design)?;
        }
        self.history.record(self.design.clone());
        self.replace_design(design);
        self.dirty = self.project_dir.is_none();
        self.save_at = None;
        Ok(())
    }

    pub(crate) fn queue_save(&mut self, ctx: &Context) {
        if self.project_dir.is_some() {
            self.save_at = Some(ctx.input(|i| i.time) + 1.5);
            ctx.request_repaint_after(std::time::Duration::from_millis(1500));
        }
    }

    fn save_to(&mut self, dir: &Path) -> ModuleResult {
        if self.dirty {
            storage::save_design(dir, &self.design)?;
            self.dirty = false;
            self.save_at = None;
        }
        Ok(())
    }

    fn export_frames(&mut self, ctx: &Context, all: bool, send: bool) {
        let ids = self.selected_frames();
        let frames: Vec<_> = self.design.frames.iter().filter(|f| all || (ids.is_empty() && !send) || ids.contains(&f.id)).collect();
        if frames.is_empty() {
            self.notify(ctx, t!("design-select-a-frame-to-export"));
            return;
        }
        let output = if send {
            None
        } else if let Some(dir) = rfd::FileDialog::new().set_title(t!("design-export-pngs-title")).pick_folder() {
            Some(dir)
        } else {
            return;
        };
        let image_dir = self.project_dir.as_deref().or_else(|| self.demo_dir.as_ref().map(|dir| dir.path()));
        let fonts = crate::design::export::fonts_for_export(ctx, &self.design.theme);
        let mut successes = 0;
        let mut errors = Vec::new();
        let mut used_names = std::collections::HashSet::new();
        for frame in frames {
            let result = crate::design::export::frame_png(&self.design, frame, image_dir, fonts.clone())
                .and_then(|(image_png, size)| {
                    if let Some(dir) = &output {
                        let stem = format!("{}-{}", storage::safe_name(&self.design.name), storage::safe_name(&frame.name));
                        let mut name = stem.clone();
                        let mut n = 2;
                        while !used_names.insert(name.to_lowercase()) {
                            name = format!("{stem}-{n}");
                            n += 1;
                        }
                        let file = dir.join(format!("{name}.png"));
                        fullapp_store::atomic_write(&file, &image_png)
                            .map_err(|e| format!("{}: {e}", file.display()))?;
                    } else {
                        self.screenshots.push(fullapp_module::Screenshot {
                            name: frame.name.clone(),
                            image_png,
                            size,
                            language: None,
                        });
                    }
                    Ok(())
                });
            match result {
                Ok(()) => successes += 1,
                Err(err) => errors.push(format!("{}: {err}", frame.name)),
            }
        }
        if send && errors.is_empty() {
            return;
        }
        let mut message = if send {
            t!("design-frames-prepared", count = successes)
        } else {
            t!("design-frames-exported", count = successes)
        };
        if !errors.is_empty() {
            message.push_str(&format!("
{}", errors.join("
")));
        }
        self.notify(ctx, message);
    }
}

fn design_style(dark: bool) -> egui::Style {
    fullapp_ui::style(!dark)
}

pub fn register_fonts(fonts: &mut egui::FontDefinitions) {
    fullapp_ui::register_fonts(fonts);
    let behind = fonts.families.get(&fullapp_ui::body_family()).cloned().unwrap_or_default();
    for (name, bytes) in [
        ("design:geist-400", &include_bytes!("asset/font/Geist-400.ttf")[..]),
        ("design:geist-500", &include_bytes!("asset/font/Geist-500.ttf")[..]),
        ("design:geist-600", &include_bytes!("asset/font/Geist-600.ttf")[..]),
    ] {
        fonts.font_data.insert(name.into(), Arc::new(egui::FontData::from_static(bytes)));
        let mut fam = vec![name.to_string()];
        fam.extend(behind.iter().cloned());
        fonts.families.insert(egui::FontFamily::Name(name.into()), fam);
    }
    fonts.font_data.insert("design:lucide".into(), Arc::new(egui::FontData::from_static(include_bytes!("asset/font/lucide.ttf"))));
    fonts.families.insert(egui::FontFamily::Name("design:lucide".into()), vec!["design:lucide".into()]);
    for (name, bytes) in [
        ("design:design-400", &include_bytes!("asset/font/Inter-Regular.ttf")[..]),
        ("design:design-500", &include_bytes!("asset/font/Inter-Medium.ttf")[..]),
        ("design:design-600", &include_bytes!("asset/font/Inter-SemiBold.ttf")[..]),
        ("design:design-700", &include_bytes!("asset/font/Inter-Bold.ttf")[..]),
    ] {
        fonts.font_data.insert(name.into(), Arc::new(egui::FontData::from_static(bytes)));
        let mut fam = vec![name.to_string()];
        fam.extend(behind.iter().cloned());
        fonts.families.insert(egui::FontFamily::Name(name.into()), fam);
    }
}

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
    let used: Vec<&crate::design::model::Component> = d.components.iter().filter(|c| {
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
