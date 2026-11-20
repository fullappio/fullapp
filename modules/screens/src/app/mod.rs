mod chrome;
mod commands;
mod fonts;
mod history;
mod imports;
mod inspector;
mod jobs;
mod modals;
mod pickers;
mod preview;
mod theme;
use crate::{model::*, render, services, storage};
use anyhow::Result;
use commands::{Command, ProjectDialog};
use eframe::egui::{self, ColorImage, TextureHandle};
use preview::spawn_renderer;
use std::{
    collections::{HashMap, VecDeque},
    path::PathBuf,
    sync::mpsc::{self, Receiver, Sender},
    thread,
    time::{Duration, Instant},
};

#[derive(Clone)]
enum FontTarget {
    Headline,
    Subheadline,
    Element(String),
}
#[derive(Clone)]
enum AssetTarget {
    Screenshots(String),
    Background(String),
    Graphic(String),
    Localized(String, String),
}
enum Event {
    Imported(Vec<Asset>, AssetTarget),
    Projects(Vec<Project>),
    Done(String),
    Ai(String, u64, Result<Vec<services::TextPatch>>),
    Catalog(Vec<String>),
    Translation(Result<Vec<services::TextPatch>>),
    Font(String),
    Icon(String, String, String),
    PickerIcons(Vec<(String, String)>),
    Saved(u64, Option<String>),
}
struct RenderRequest {
    revision: u64,
    project: Project,
}
struct Preview {
    images: Vec<(String, ColorImage)>,
    source: Option<ColorImage>,
    project_id: String,
    screenshot_id: String,
    language: String,
}
struct PreviewResult {
    revision: u64,
    result: Result<Preview>,
}
#[derive(Clone)]
struct PendingImport {
    asset: Asset,
    target: String,
    project_id: String,
    lang: String,
}

enum CanvasDrag {
    Element(String),
    Popout(String),
    Rotate,
    Move,
}
pub struct Studio {
    workspace: Workspace,
    tx: Sender<Result<Event>>,
    rx: Receiver<Result<Event>>,
    preview_tx: Sender<RenderRequest>,
    preview_rx: Receiver<PreviewResult>,
    preview_busy: bool,
    rendered_revision: u64,
    textures: HashMap<String, TextureHandle>,
    source: Option<TextureHandle>,
    revision: u64,
    dirty: bool,
    last_edit: Instant,
    last_render: Instant,
    save_running: bool,
    save_thread: Option<thread::JoinHandle<()>>,
    save_blocked: bool,
    status: String,
    error: bool,
    jobs: usize,
    export_progress: std::sync::Arc<std::sync::atomic::AtomicU32>,
    settings_open: bool,
    backdrop_pending: bool,
    backdrop_ready: bool,
    capture_backdrop: bool,
    settings_draft: Option<Settings>,
    show_api_key: bool,
    about_open: bool,
    languages_open: bool,
    translations_open: bool,
    export_choice_open: bool,
    apply_style_open: bool,
    translation_draft: Option<modals::TranslationDraft>,
    project_duplicate_from: Option<String>,
    project_dialog: Option<ProjectDialog>,
    delete_project: bool,
    project_name: String,
    selected_element: Option<String>,
    selected_popout: Option<String>,
    import_queue: VecDeque<(String, Asset)>,
    pending_import: Option<PendingImport>,
    transfer_target: Option<usize>,
    canvas_drag: Option<CanvasDrag>,
    history: Vec<Project>,
    redo: Vec<Project>,
    checkpoint: Project,
    last_history: Instant,
    fonts_open: bool,
    font_target: FontTarget,
    font_anchor: Option<egui::Rect>,
    font_category: String,
    font_search: String,
    font_catalog: Vec<String>,
    local_fonts: Vec<String>,
    font_previewer: Option<render::text::Typography>,
    font_previews: HashMap<String, TextureHandle>,
    font_catalog_requested: bool,
    icons_open: bool,
    emoji_open: bool,
    picker_search: String,
    picker_focus: bool,
    picker_category: String,
    picker_icons: HashMap<String, (String, TextureHandle)>,
    picker_requested: std::collections::HashSet<String>,
    picker_typography: Option<render::text::Typography>,
    emoji_textures: HashMap<String, TextureHandle>,
    ai_confirm: Option<bool>,
    ai_running: bool,
}
fn image_data(image: &image::RgbaImage) -> ColorImage {
    ColorImage::from_rgba_unmultiplied(
        [image.width() as usize, image.height() as usize],
        image.as_raw(),
    )
}
impl Studio {
    pub fn visual_is_ready(&self) -> bool {
        self.preview_is_ready() && self.jobs == 0 && (!self.backdrop_pending || self.backdrop_ready)
    }
    /// True once the current revision has reached the native preview.
    fn preview_is_ready(&self) -> bool {
        self.rendered_revision == self.revision && !self.preview_busy
    }
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let ctx = cc.egui_ctx.clone();
        let loaded = storage::load_workspace();
        let (workspace, status, error, save_blocked) = match loaded {
            Ok(w) => (
                w,
                "Ready — import screenshots or create a blank screen".into(),
                false,
                false,
            ),
            Err(e) => (
                Workspace::default(),
                format!("{e:#}. Autosave is disabled to preserve the original workspace."),
                true,
                true,
            ),
        };
        match workspace.settings.theme.as_str() {
            "light" => ctx.set_theme(egui::Theme::Light),
            "system" => ctx.set_theme(egui::ThemePreference::System),
            _ => ctx.set_theme(egui::Theme::Dark),
        }
        theme::setup(&ctx);
        let (tx, rx) = mpsc::channel();
        let (preview_tx, preview_rx) = spawn_renderer(ctx.clone());
        let local_fonts = render::text::Typography::default().families();
        let checkpoint = workspace.project().clone();
        let now = Instant::now();
        Self {
            workspace,
            tx,
            rx,
            preview_tx,
            preview_rx,
            preview_busy: false,
            rendered_revision: u64::MAX,
            textures: HashMap::new(),
            source: None,
            revision: 0,
            dirty: false,
            last_edit: now,
            last_render: now - Duration::from_secs(2),
            save_running: false,
            save_thread: None,
            save_blocked,
            status,
            error,
            jobs: 0,
            export_progress: Default::default(),
            settings_open: false,
            backdrop_pending: false,
            backdrop_ready: false,
            capture_backdrop: cc.gl.is_some(),
            settings_draft: None,
            show_api_key: false,
            about_open: false,
            languages_open: false,
            translations_open: false,
            export_choice_open: false,
            apply_style_open: false,
            translation_draft: None,
            project_duplicate_from: None,
            project_dialog: None,
            delete_project: false,
            project_name: String::new(),
            selected_element: None,
            selected_popout: None,
            import_queue: VecDeque::new(),
            pending_import: None,
            transfer_target: None,
            canvas_drag: None,
            history: vec![],
            redo: vec![],
            checkpoint,
            last_history: now - Duration::from_secs(10),
            fonts_open: false,
            font_target: FontTarget::Headline,
            font_anchor: None,
            font_category: "popular".into(),
            font_search: String::new(),
            font_catalog: vec![],
            local_fonts,
            font_previewer: None,
            font_previews: HashMap::new(),
            font_catalog_requested: false,
            icons_open: false,
            emoji_open: false,
            picker_search: String::new(),
            picker_focus: false,
            picker_category: "popular".into(),
            picker_icons: HashMap::new(),
            picker_requested: Default::default(),
            picker_typography: None,
            emoji_textures: HashMap::new(),
            ai_confirm: None,
            ai_running: false,
        }
    }
    fn message(&mut self, message: impl Into<String>, error: bool) {
        self.status = message.into();
        self.error = error
    }
}
fn snap(v: &mut f32) {
    if (*v - 50.).abs() < 1.5 {
        *v = 50.
    }
}
impl eframe::App for Studio {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.events(&ctx);
        let mut commands = vec![];
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        let paths: Vec<PathBuf> = dropped
            .into_iter()
            .map(|f| f.path().to_path_buf())
            .collect();
        if !paths.is_empty() {
            let project_id = self.workspace.project().id.clone();
            self.job(&ctx, "Importing dropped images…", move || {
                let assets = paths
                    .iter()
                    .map(|p| storage::read_asset(p))
                    .collect::<Result<Vec<_>>>()?;
                Ok(Event::Imported(
                    assets,
                    AssetTarget::Screenshots(project_id),
                ))
            });
        }
        if !ctx.egui_wants_keyboard_input() {
            ctx.input(|i| {
                if i.modifiers.command && i.key_pressed(egui::Key::Z) {
                    commands.push(if i.modifiers.shift {
                        Command::Redo
                    } else {
                        Command::Undo
                    })
                }
                if i.modifiers.command && i.key_pressed(egui::Key::O) {
                    commands.push(Command::Import)
                }
                if i.modifiers.command && i.key_pressed(egui::Key::S) {
                    commands.push(Command::ExportBackup)
                }
                if i.key_pressed(egui::Key::ArrowRight)
                    && self.workspace.project().selected_index + 1
                        < self.workspace.project().screenshots.len()
                {
                    commands.push(Command::Select(self.workspace.project().selected_index + 1))
                }
                if i.key_pressed(egui::Key::ArrowLeft)
                    && self.workspace.project().selected_index > 0
                {
                    commands.push(Command::Select(self.workspace.project().selected_index - 1))
                }
            });
        }
        self.left(ui, &mut commands);
        self.right(ui, &mut commands);
        self.center(ui, &mut commands);
        self.dialogs(&ctx, &mut commands);
        for c in commands {
            self.run_command(&ctx, c)
        }
        self.timers(&ctx);
    }
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if let Some(handle) = self.save_thread.take() {
            let _ = handle.join();
        }
        if !self.save_blocked
            && let Err(e) = storage::save_workspace(&self.workspace)
        {
            eprintln!("Could not save workspace: {e:#}")
        }
    }
}

#[cfg(test)]
mod tests;
