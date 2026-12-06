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
use fullapp_i18n::t;
use crate::screen::{model::*, render, services, storage};
use anyhow::Result;
use commands::Command;
use egui::{ColorImage, TextureHandle};
use fullapp_module::{ModuleId, ModuleMessage, ModuleResult, ProjectDirs, Request, Shell};
use std::{
    collections::{HashMap, VecDeque},
    path::PathBuf,
    sync::mpsc::{self, Receiver, Sender},
    thread,
    time::{Duration, Instant},
};
pub(crate) use theme::register_fonts;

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
    lang: String,
}

enum CanvasDrag {
    Element(String),
    Popout(String),
    Rotate,
    Move,
}
pub struct Studio {
    document: storage::Document,
    settings: Settings,
    directory: Option<PathBuf>,
    light: bool,
    tx: Sender<Result<Event>>,
    rx: Receiver<Result<Event>>,
    preview_tx: Option<Sender<RenderRequest>>,
    preview_rx: Receiver<PreviewResult>,
    preview_busy: bool,
    rendered_revision: u64,
    textures: HashMap<String, TextureHandle>,
    source: Option<TextureHandle>,
    revision: u64,
    dirty: bool,
    last_edit: Instant,
    last_render: Instant,
    save_thread: Option<thread::JoinHandle<(u64, Result<()>)>>,
    status: String,
    error: bool,
    jobs: usize,
    export_progress: std::sync::Arc<std::sync::atomic::AtomicU32>,
    settings_draft: Option<Settings>,
    settings_frame: Option<u64>,
    settings_error: Option<String>,
    about_open: bool,
    languages_open: bool,
    translations_open: bool,
    export_choice_open: bool,
    apply_style_open: bool,
    translation_draft: Option<modals::TranslationDraft>,
    selected_element: Option<String>,
    selected_popout: Option<String>,
    import_queue: VecDeque<(String, Asset)>,
    backup_projects: Vec<Project>,
    pending_import: Option<PendingImport>,
    transfer_target: Option<usize>,
    canvas_drag: Option<CanvasDrag>,
    history: fullapp_store::History<Project>,
    checkpoint: Project,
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
    pub ai_config: fullapp_agent::provider::AiConfig,
    provider_log: Vec<(bool, String)>,
}
fn image_data(image: &image::RgbaImage) -> ColorImage {
    ColorImage::from_rgba_unmultiplied(
        [image.width() as usize, image.height() as usize],
        image.as_raw(),
    )
}
impl Studio {
    fn preview_is_ready(&self) -> bool {
        self.rendered_revision == self.revision && !self.preview_busy
    }
    pub fn new() -> Self {
        let document = storage::Document::default();
        let checkpoint = document.project.clone();
        let (tx, rx) = mpsc::channel();
        let local_fonts = render::text::Typography::default().families();
        let now = Instant::now();
        Self {
            document,
            settings: storage::load_settings().unwrap_or_default(),
            directory: None,
            light: false,
            tx,
            rx,
            preview_tx: None,
            preview_rx: mpsc::channel().1,
            preview_busy: false,
            rendered_revision: u64::MAX,
            textures: HashMap::new(),
            source: None,
            revision: 0,
            dirty: false,
            last_edit: now,
            last_render: now - Duration::from_secs(2),
            save_thread: None,
            status: String::new(),
            error: false,
            jobs: 0,
            export_progress: Default::default(),
            settings_draft: None,
            settings_frame: None,
            settings_error: None,
            about_open: false,
            languages_open: false,
            translations_open: false,
            export_choice_open: false,
            apply_style_open: false,
            translation_draft: None,
            selected_element: None,
            selected_popout: None,
            import_queue: VecDeque::new(),
            backup_projects: Vec::new(),
            pending_import: None,
            transfer_target: None,
            canvas_drag: None,
            history: history::new(),
            checkpoint,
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
            ai_config: fullapp_agent::provider::AiConfig::default(),
            provider_log: Vec::new(),
        }
    }
    fn project(&self) -> &Project {
        &self.document.project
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
impl Studio {
    pub fn open(&mut self, dirs: &ProjectDirs) -> ModuleResult {
        if let Some(worker) = self.save_thread.take() {
            let _ = worker.join();
        }
        self.document =
            storage::load_document(&dirs.screens).map_err(|e| format!("{e:#}"))?.unwrap_or_default();
        self.directory = Some(dirs.screens.clone());
        self.dirty = false;
        self.revision += 1;
        self.preview_busy = false;
        self.rendered_revision = u64::MAX;
        self.reset_history();
        Ok(())
    }

    pub fn toolbar(&mut self, ui: &mut egui::Ui, shell: &mut Shell) {
        self.light = shell.light();
        let mut commands = vec![];
        ui.scope(|ui| {
            theme::apply(ui, self.light);
            ui.spacing_mut().item_spacing.x = 4.;
            self.tools(ui, shell, &mut commands);
        });
        for command in commands {
            self.run_command(ui.ctx(), command);
        }
    }

    pub fn preferences(&mut self, ui: &mut egui::Ui, shell: &mut Shell) {
        ui.scope(|ui| {
            theme::apply(ui, shell.light());
            self.settings_form(ui, shell);
        });
    }

    pub fn set_ai_config(&mut self, cfg: fullapp_agent::provider::AiConfig) {
        self.ai_config = cfg;
    }

    pub fn is_ai_running(&self) -> bool {
        self.ai_running
    }

    pub fn provider_context_label(&self) -> String {
        let count = self.project().screenshots.len();
        let noun = if count == 1 { "screenshot" } else { "screenshots" };
        format!("Screens · {count} {noun}")
    }

    pub fn submit_external_prompt(
        &mut self,
        ctx: &egui::Context,
        text: &str,
    ) -> Result<String, String> {
        if self.ai_running {
            return Err("Screens AI is already running.".into());
        }
        let trimmed = text.trim();
        let lower = trimmed.to_ascii_lowercase();
        let is_translate =
            lower.contains("translat") || lower.contains("tradui") || lower.contains("lang");
        if !is_translate && !trimmed.is_empty() {
            self.settings.title_context = trimmed.to_string();
        }
        let project = self.project().clone();
        let settings = self.settings.clone();
        let ai = self.ai_config.clone();
        let rev = self.revision;
        self.ai_running = true;
        if is_translate {
            self.job(ctx, &t!("screen-translating-text"), move || {
                Ok(Event::Ai(
                    project.id.clone(),
                    rev,
                    services::translate(&project, &settings, &ai),
                ))
            });
            Ok("Translating screenshots...".into())
        } else {
            self.job(ctx, &t!("screen-generating-titles"), move || {
                Ok(Event::Ai(
                    project.id.clone(),
                    rev,
                    services::generate_titles(&project, &settings, &ai),
                ))
            });
            Ok("Generating App Store titles...".into())
        }
    }

    pub fn take_provider_log(&mut self) -> Vec<(bool, String)> {
        std::mem::take(&mut self.provider_log)
    }

    pub fn tick(&mut self, ctx: &egui::Context, _shell: &mut Shell) {
        self.events(ctx);
        self.autosave(ctx);
    }

    pub fn ui(&mut self, ctx: &egui::Context, shell: &mut Shell) {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| self.embed_ui(ui, shell));
    }

    pub fn embed_ui(&mut self, ui: &mut egui::Ui, shell: &mut Shell) {
        self.light = shell.light();
        let ctx = ui.ctx().clone();
        let mut commands = vec![];
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        let paths: Vec<PathBuf> = dropped.into_iter().filter_map(|f| f.path).collect();
        if !paths.is_empty() {
            let project_id = self.project().id.clone();
            let job_ctx = ctx.clone();
            self.job(&job_ctx, &t!("screen-importing-dropped-images"), move || {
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
        if !ctx.wants_keyboard_input() {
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
                    shell.request(Request::Save);
                }
                if i.key_pressed(egui::Key::ArrowRight)
                    && self.project().selected_index + 1 < self.project().screenshots.len()
                {
                    commands.push(Command::Select(self.project().selected_index + 1))
                }
                if i.key_pressed(egui::Key::ArrowLeft) && self.project().selected_index > 0 {
                    commands.push(Command::Select(self.project().selected_index - 1))
                }
            });
        }
        theme::apply(ui, self.light);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.;
            self.tools(ui, shell, &mut commands);
        });
        theme::apply(ui, self.light);
        self.left(ui, &mut commands);
        self.right(ui, &mut commands);
        self.center(ui, &mut commands);
        self.dialogs(&ctx, &mut commands);
        for c in commands {
            self.run_command(&ctx, c)
        }
        self.schedule_preview(&ctx);
    }

    pub fn undo(&mut self) {
        self.undo_edit();
    }

    pub fn redo(&mut self) {
        self.redo_edit();
    }

    pub fn dirty(&self) -> bool {
        self.dirty
    }

    pub fn save(&mut self, dirs: &ProjectDirs) -> ModuleResult {
        if let Some(worker) = self.save_thread.take() {
            let _ = worker.join();
        }
        storage::save_document(&dirs.screens, &self.document).map_err(|e| format!("{e:#}"))?;
        self.directory = Some(dirs.screens.clone());
        self.dirty = false;
        Ok(())
    }

    pub fn receive(&mut self, message: ModuleMessage, shell: &mut Shell) -> ModuleResult {
        match message {
            ModuleMessage::Screenshot(capture) => {
                self.add_capture(capture).map_err(|e| format!("{e:#}"))?;
                shell.request(Request::Activate(ModuleId::Screen));
                Ok(())
            }
            ModuleMessage::OpenFile(path) => {
                let projects = storage::import_projects(&path).map_err(|e| format!("{e:#}"))?;
                self.offer_backup(projects);
                shell.request(Request::Activate(ModuleId::Screen));
                Ok(())
            }
            #[allow(unreachable_patterns)]
            _ => Err(t!("screen-screens-cannot-receive-that-item")),
        }
    }

    pub fn close(&mut self) {
        if let Some(worker) = self.save_thread.take() {
            let _ = worker.join();
        }
        let ai_config = self.ai_config.clone();
        *self = Self::new();
        self.ai_config = ai_config;
    }
}

#[cfg(test)]
mod tests;
