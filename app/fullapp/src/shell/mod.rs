mod chrome;

use egui::{Key, Ui};
use fullapp_build::studio::{Build, FlowApp, View, RED};
use fullapp_build::studio::window::Window;
use fullapp_module::Request;
use fullapp_ui::chrome::BG;
use fullapp_module::{Module, ModuleId, ModuleInfo, ModuleMessage, ModuleResult, ProjectDirs, Shell};
use std::path::Path;

static BUILD: ModuleInfo = ModuleInfo {
    id: ModuleId::Build,
    label: "Build",
    icon: "construction_outlined",
    shortcut: Key::Num1,
    mcp_tools: Some(fullapp_build::ai::mcp_tools::TOOLS),
    cli_commands: fullapp_build::cli::COMMANDS,
};
static DESIGN: ModuleInfo = ModuleInfo {
    id: ModuleId::Design,
    label: "Design",
    icon: "palette_outlined",
    shortcut: Key::Num2,
    mcp_tools: Some(fullapp_design::MCP_TOOLS),
    cli_commands: &[],
};
static SCREEN: ModuleInfo = ModuleInfo {
    id: ModuleId::Screen,
    label: "Screen",
    icon: "screenshot_outlined",
    shortcut: Key::Num3,
    mcp_tools: None,
    cli_commands: fullapp_screen::CLI_COMMANDS,
};

pub(crate) struct Registration {
    info: &'static ModuleInfo,
    factory: Option<fn() -> Box<dyn Module>>,
}

const REGISTRY: [Registration; 3] = [
    Registration {
        info: &BUILD,
        factory: None,
    },
    Registration {
        info: &DESIGN,
        factory: Some(fullapp_design::module),
    },
    Registration {
        info: &SCREEN,
        factory: Some(fullapp_screen::module),
    },
];

static REGISTERED: [&ModuleInfo; 3] = [&BUILD, &DESIGN, &SCREEN];

pub(crate) fn registered() -> impl Iterator<Item = &'static ModuleInfo> {
    REGISTERED.into_iter()
}

struct Slot {
    registration: Registration,
    visible: bool,
    instance: Option<Box<dyn Module>>,
}

pub(crate) struct Modules {
    active: ModuleId,
    slots: [Slot; REGISTRY.len()],
}

impl Default for Modules {
    fn default() -> Self {
        Self {
            active: ModuleId::Build,
            slots: REGISTRY.map(|registration| Slot {
                registration,
                visible: true,
                instance: None,
            }),
        }
    }
}

impl Modules {
    pub(crate) fn active(&self) -> ModuleId {
        self.active
    }

    fn slot(&mut self, id: ModuleId) -> &mut Slot {
        self.slots
            .iter_mut()
            .find(|slot| slot.registration.info.id == id)
            .expect("registered module")
    }

    pub(crate) fn current(&mut self) -> Option<&mut (dyn Module + 'static)> {
        self.slot(self.active).instance.as_deref_mut()
    }

    pub(crate) fn tick(&mut self, ctx: &egui::Context, shell: &mut Shell) {
        for module in self
            .slots
            .iter_mut()
            .filter_map(|slot| slot.instance.as_mut())
        {
            module.tick(ctx, shell);
        }
    }

    fn load(&mut self, id: ModuleId, path: Option<&Path>) -> Result<&mut Slot, String> {
        let slot = self.slot(id);
        if let (None, Some(factory)) = (&slot.instance, slot.registration.factory) {
            let mut instance = factory();
            if let Some(dirs) = ProjectDirs::from_path(path) {
                instance.open(&dirs).map_err(|error| {
                    format!("Could not open {}: {error}", slot.registration.info.label)
                })?;
            }
            slot.instance = Some(instance);
        }
        Ok(slot)
    }

    pub(crate) fn activate(&mut self, id: ModuleId, path: Option<&Path>) -> ModuleResult {
        self.load(id, path)?;
        self.active = id;
        Ok(())
    }

    pub(crate) fn receive(
        &mut self,
        id: ModuleId,
        message: ModuleMessage,
        path: Option<&Path>,
        shell: &mut Shell,
    ) -> ModuleResult {
        let slot = self.load(id, path)?;
        let label = slot.registration.info.label;
        let instance = slot.instance.as_mut().expect("module with a factory");
        instance
            .receive(message, shell)
            .map_err(|error| format!("{label}: {error}"))
    }

    pub(crate) fn preferences(
        &mut self,
        id: ModuleId,
        path: Option<&Path>,
        ui: &mut egui::Ui,
        shell: &mut Shell,
    ) -> ModuleResult {
        let slot = self.load(id, path)?;
        if let Some(module) = &mut slot.instance {
            module.preferences(ui, shell);
        }
        Ok(())
    }

    pub(crate) fn dirty(&self) -> bool {
        self.slots
            .iter()
            .any(|slot| slot.instance.as_ref().is_some_and(|module| module.dirty()))
    }

    pub(crate) fn save(&mut self, dirs: &ProjectDirs) -> ModuleResult {
        let errors: Vec<_> = self
            .slots
            .iter_mut()
            .filter_map(|slot| {
                let module = slot.instance.as_mut().filter(|module| module.dirty())?;
                module.save(dirs).err().map(|error| {
                    format!("Could not save {}: {error}", slot.registration.info.label)
                })
            })
            .collect();
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors.join("\n"))
        }
    }

    pub(crate) fn close(&mut self) {
        for slot in &mut self.slots {
            if let Some(mut module) = slot.instance.take() {
                module.close();
            }
        }
        self.active = ModuleId::Build;
    }

    fn reorder(&mut self, id: ModuleId, insertion: usize) {
        let Some(from) = self
            .slots
            .iter()
            .position(|slot| slot.registration.info.id == id)
        else {
            return;
        };
        let to = if from < insertion {
            insertion - 1
        } else {
            insertion
        };
        if from < to {
            self.slots[from..=to].rotate_left(1);
        } else if to < from {
            self.slots[to..=from].rotate_right(1);
        }
    }

    pub(crate) fn load_preferences(&mut self, storage: &dyn eframe::Storage) {
        if let Some(order) = storage.get_string("module-order") {
            self.slots.sort_by_key(|slot| {
                order
                    .split(',')
                    .position(|label| label == slot.registration.info.label)
                    .unwrap_or(usize::MAX)
            });
        }
        for slot in &mut self.slots {
            let key = visibility_key(slot.registration.info);
            slot.visible = storage.get_string(&key).as_deref() != Some("false");
        }
    }

    pub(crate) fn save_preferences(&self, storage: &mut dyn eframe::Storage) {
        let order = self
            .slots
            .each_ref()
            .map(|slot| slot.registration.info.label);
        storage.set_string("module-order", order.join(","));
        for slot in &self.slots {
            storage.set_string(
                &visibility_key(slot.registration.info),
                slot.visible.to_string(),
            );
        }
    }
}

fn visibility_key(info: &ModuleInfo) -> String {
    format!("module-visible-{}", info.label.to_ascii_lowercase())
}

pub fn studio_fonts(fonts: &mut egui::FontDefinitions) {
    fullapp_design::register_fonts(fonts);
    fullapp_screen::register_fonts(fonts);
}

pub fn install() {
    fullapp_build::studio::window::install(fullapp_build::studio::window::Host {
        window: |build| Box::new(App::new(build)),
        fonts: studio_fonts,
    });
}

pub struct App {
    build: FlowApp,
    studios: Modules,
}

impl std::ops::Deref for App {
    type Target = FlowApp;

    fn deref(&self) -> &FlowApp {
        &self.build
    }
}

impl std::ops::DerefMut for App {
    fn deref_mut(&mut self) -> &mut FlowApp {
        &mut self.build
    }
}

impl App {
    pub fn new(build: FlowApp) -> Self {
        Self {
            build,
            studios: Modules::default(),
        }
    }

    pub fn start(cc: &eframe::CreationContext, args: &fullapp_module::cli::Args) -> Self {
        let build = FlowApp::new(cc, args.path("--screenshot"), args.has("--preview"), args);
        let mut app = Self::new(build);
        if app.build.screenshot.is_none() {
            if let Some(storage) = cc.storage {
                app.studios.load_preferences(storage);
            }
        }
        app
    }

    fn flush_project(&mut self, force_build_save: bool) -> ModuleResult {
        if self.build.editor.no_save {
            return Ok(());
        }
        self.build.flush_build(force_build_save, self.studios.dirty())?;
        if let Some(dirs) = ProjectDirs::from_path(self.build.editor.path.as_deref()) {
            self.studios.save(&dirs)?;
        }
        Ok(())
    }

    fn close_project(&mut self, force_build_save: bool) -> bool {
        if let Err(error) = self.flush_project(force_build_save) {
            self.build.editor.toast(error);
            return false;
        }
        Build(&mut self.build).close();
        self.studios.close();
        self.build.view = View::Dashboard;
        true
    }

    fn draw_agent_preferences(&mut self, ctx: &egui::Context, shell: &mut Shell) {
        let Some(mut studio) = self.build.agent_preferences else { return };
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
                        self.build.agents_panel(ui);
                    } else {
                        let path = self.build.project_path();
                        if let Err(error) = self.studios.preferences(studio, path, ui, shell) {
                            ui.colored_label(RED, error);
                        }
                    }
                });
            ui.separator();
            ui.button("Done").clicked()
        });
        self.build.agent_preferences = (!response.inner && !response.should_close()).then_some(studio);
    }

    fn title_bar(&mut self, ui: &mut Ui, shell: &mut Shell) {
        let build = self.studios.active() == ModuleId::Build;
        let studios = &mut self.studios;
        self.build.title_bar(ui, build, |build, row| {
            studios.selector(row, shell);
            match studios.current() {
                Some(module) => module.toolbar(row, shell),
                None => Build(build).toolbar(row, shell),
            }
        });
    }
}

impl Window for App {
    fn draw_ui(&mut self, ctx: &egui::Context) {
        if !self.build.begin_frame(ctx) {
            return;
        }
        let mut shell = Shell::new(self.build.dashboard.light);
        if !self.build.creating() {
            if self.build.view == View::Editor {
                self.studios.tick(ctx, &mut shell);
                self.studios.shortcuts(ctx, &mut shell);
                self.dispatch_shell(ctx, &mut shell);
            }
            if self.studios.active() == ModuleId::Build {
                self.build.shortcuts(ctx);
            }
        }
        if self.studios.active() == ModuleId::Build {
            self.build.run_preview_actions(ctx);
        }
        self.build.after_input(ctx);
        let studio_light = self.build.view == View::Editor && self.build.dashboard.light && self.studios.active() != ModuleId::Build;
        fullapp_ui::chrome::sync_studio_visuals(ctx, studio_light);
        match self.build.view {
            View::Dashboard => self.build.dashboard_ui(ctx),
            View::Editor => {
                fullapp_ui::chrome::title_bar(ctx, chrome::chrome_color(BG, studio_light), studio_light, |ui| self.title_bar(ui, &mut shell));
                match self.studios.current() {
                    Some(module) => module.ui(ctx, &mut shell),
                    None => Build(&mut self.build).ui(ctx, &mut shell),
                }
            }
        }
        self.build.overlays(ctx, self.studios.active() == ModuleId::Build);
        self.draw_agent_preferences(ctx, &mut shell);
        self.build.end_frame(ctx);
        self.dispatch_shell(ctx, &mut shell);
        self.build.finish_frame(ctx, self.studios.active() == ModuleId::Build);
    }

    fn dispatch_shell(&mut self, ctx: &egui::Context, shell: &mut Shell) {
        for request in self.build.outbox.drain(..) {
            shell.request(request);
        }
        while let Some(request) = shell.pop() {
            if self.build.view != View::Editor {
                continue;
            }
            let path = self.build.project_path().map(Path::to_path_buf);
            let path = path.as_deref();
            let result = match request {
                Request::Activate(id) => {
                    let previous = self.studios.active();
                    let result = self.studios.activate(id, path);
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
                    self.build.agent_preferences = Some(id);
                    ctx.request_repaint();
                    Ok(())
                }
                Request::Dashboard => {
                    if self.close_project(true) && !self.build.editor.no_save {
                        self.build.reload_projects();
                    }
                    ctx.request_repaint();
                    Ok(())
                }
                Request::Undo => {
                    match self.studios.current() {
                        Some(module) => module.undo(),
                        None => Build(&mut self.build).undo(),
                    }
                    Ok(())
                }
                Request::Redo => {
                    match self.studios.current() {
                        Some(module) => module.redo(),
                        None => Build(&mut self.build).redo(),
                    }
                    Ok(())
                }
                Request::Save => self.flush_project(true),
                Request::Send { to: ModuleId::Build, message } => Build(&mut self.build).receive(message, shell),
                Request::Send { to, message } => {
                    let notice = match &message {
                        ModuleMessage::Screenshot(_) if to == ModuleId::Screen => Some("Screenshot added to Screen."),
                        ModuleMessage::ApplyTheme(_) if to == ModuleId::Design => Some("Theme shared with Design."),
                        _ => None,
                    };
                    let result = self.studios.receive(to, message, path, shell);
                    if let (Ok(()), Some(notice)) = (&result, notice) {
                        self.build.editor.toast(notice);
                    }
                    result
                }
            };
            if let Err(error) = result {
                self.build.editor.toast(error);
                ctx.request_repaint();
            }
        }
    }

    fn handle_window_close(&mut self, ctx: &egui::Context) {
        if ctx.input(|input| input.viewport().close_requested()) {
            let editing = self.build.view == View::Editor;
            if (editing || self.build.editor.dirty_at.is_some()) && !self.close_project(editing) {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                ctx.request_repaint();
            }
        }
    }

    fn studio(&self) -> ModuleId {
        self.studios.active()
    }

    fn load_preferences(&mut self, storage: &dyn eframe::Storage) {
        self.studios.load_preferences(storage);
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.build.save_preferences(storage);
        if self.build.screenshot.is_none() {
            self.studios.save_preferences(storage);
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.build.before_frame(ctx, frame);
        self.draw_ui(ctx);
        self.handle_window_close(ctx);
        let build = self.studios.active() == ModuleId::Build;
        self.build.after_frame(ctx, frame, build);
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        Window::save(self, storage);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        let editing = self.build.view == View::Editor;
        if editing || self.build.editor.dirty_at.is_some() {
            if let Err(error) = self.flush_project(editing) {
                eprintln!("{error}");
            } else {
                self.studios.close();
            }
        }
        self.build.shut_down();
    }
}

#[cfg(test)]
mod tests;
