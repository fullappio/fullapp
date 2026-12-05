use crate::preference::{self, Preferences, Section};
use egui::Ui;
use fullapp_build::studio::window::Window;
use fullapp_build::studio::{FlowApp, LeftTab};
use fullapp_i18n::t;
use fullapp_module::{ModuleId, ModuleInfo, Shell};

static BUILD: ModuleInfo = ModuleInfo {
    id: ModuleId::Build,
    label: "Build",
    mcp_tools: &[
        fullapp_build::ai::mcp_tools::TOOLS,
        fullapp_build::ai::backend_mcp::TOOLS,
        fullapp_build::design::MCP_TOOLS,
    ],
    cli_commands: fullapp_build::cli::COMMANDS,
};

pub(crate) fn registered() -> impl Iterator<Item = &'static ModuleInfo> {
    [&BUILD].into_iter()
}

pub fn install() {
    fullapp_build::studio::window::install(fullapp_build::studio::window::Host {
        window: |build| Box::new(App::new(build)),
    });
}

pub struct App {
    build: FlowApp,
    preferences: Preferences,
    window: preference::Window,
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
            preferences: Preferences::transient(),
            window: preference::Window::default(),
        }
    }

    pub fn start(cc: &eframe::CreationContext, args: &fullapp_module::cli::Args) -> Self {
        let build = FlowApp::new(cc, args.path("--screenshot"), args.has("--preview"), args);
        let mut app = Self::new(build);
        if app.build.screenshot.is_none() {
            app.preferences = Preferences::load();
        }
        if let Some(language) = args.value("--language").and_then(fullapp_i18n::Language::from_code) {
            app.preferences.force_language(language);
        }
        match args.value("--studio") {
            Some("design") => app.build.editor.left = LeftTab::Design,
            Some("screen" | "screens") => app.build.editor.left = LeftTab::Screens,
            _ => {}
        }
        if let Some(section) = args.value("--preferences").map(|key| Section::from_key(key).unwrap_or_default()).or_else(|| args.has("--preferences").then_some(Section::Appearance)) {
            app.window.open_at(section);
        }
        app
    }

    fn draw_preferences(&mut self, ctx: &egui::Context) {
        if std::mem::take(&mut self.build.open_preferences) {
            self.window.open_at(Section::Appearance);
        }
        let light = self.build.dashboard.light;
        let mut window = std::mem::take(&mut self.window);
        let mut shell = Shell::new(light);
        window.show(ctx, light, |ui, section, agents| match section {
            Section::Appearance => preference::window::appearance(ui, &mut self.preferences),
            Section::Language => preference::window::language(ui, &mut self.preferences),
            Section::Agents => self.agents_section(ui, agents, &mut shell),
            Section::Account => preference::account::section(ui, &mut self.build.dashboard.account),
        });
        self.window = window;
        self.build.dispatch_shell(ctx, &mut shell);
    }

    fn agents_section(&mut self, ui: &mut Ui, agents: &mut ModuleId, shell: &mut Shell) {
        preference::window::section_head(ui, &t!("preferences-agents"), &t!("preferences-agents-help"));
        let studios = [ModuleId::Build, ModuleId::Design, ModuleId::Screen];
        let names = studios.map(|studio| match studio {
            ModuleId::Build => t!("studio-build"),
            ModuleId::Design => t!("studio-design"),
            ModuleId::Screen => t!("studio-screen"),
        });
        let labels: Vec<(Option<(char, egui::FontFamily)>, &str)> = names.iter().map(|name| (None, name.as_str())).collect();
        let current = studios.iter().position(|studio| studio == agents).unwrap_or(0);
        *agents = studios[fullapp_ui::segmented(ui, "preferences-agents-studio", &labels, current)];
        ui.add_space(10.0);
        let studio = *agents;
        let ctx = ui.ctx().clone();
        let height = (ctx.content_rect().height() - 330.0).clamp(160.0, 300.0);
        egui::ScrollArea::vertical().id_salt(("preferences-agents", studio as u8)).max_height(height).show(ui, |ui| match studio {
            ModuleId::Build => self.build.agents_panel(ui),
            ModuleId::Design => self.build.design.preferences(ui, shell),
            ModuleId::Screen => self.build.screens.preferences(ui, shell),
        });
    }

    fn preferences_shortcut() -> egui::KeyboardShortcut {
        egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::Comma)
    }
}

impl Window for App {
    fn draw_ui(&mut self, ctx: &egui::Context) {
        self.preferences.sync(ctx, &mut self.build.dashboard);
        if ctx.input_mut(|input| input.consume_shortcut(&App::preferences_shortcut())) {
            self.window.open_at(Section::Appearance);
        }
        self.build.draw_ui(ctx);
        self.draw_preferences(ctx);
    }

    fn handle_window_close(&mut self, ctx: &egui::Context) {
        self.build.handle_window_close(ctx);
    }

    fn studio(&self) -> ModuleId {
        ModuleId::Build
    }

    fn load_preferences(&mut self, _storage: &dyn eframe::Storage) {}

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.build.save_preferences(storage);
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.build.before_frame(ctx, frame);
        self.draw_ui(ctx);
        self.handle_window_close(ctx);
        self.build.after_frame(ctx, frame);
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        Window::save(self, storage);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.build.on_exit();
    }
}

#[cfg(test)]
mod tests;