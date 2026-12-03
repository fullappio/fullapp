use crate::studio::FlowApp;
use fullapp_module::ModuleId;
use std::sync::OnceLock;

pub trait Window: std::ops::DerefMut<Target = FlowApp> {
    fn draw_ui(&mut self, ctx: &egui::Context);
    fn handle_window_close(&mut self, ctx: &egui::Context);
    fn studio(&self) -> ModuleId;
    fn load_preferences(&mut self, storage: &dyn eframe::Storage);
    fn save(&mut self, storage: &mut dyn eframe::Storage);
}

pub struct Host {
    pub window: fn(FlowApp) -> Box<dyn Window>,
}

static HOST: OnceLock<Host> = OnceLock::new();

pub fn install(host: Host) {
    let _ = HOST.set(host);
}

pub fn open(app: FlowApp) -> Box<dyn Window> {
    match HOST.get() {
        Some(host) => (host.window)(app),
        None => Box::new(Alone(app)),
    }
}

pub(crate) fn studio_fonts(fonts: &mut egui::FontDefinitions) {
    crate::design::register_fonts(fonts);
    crate::screen::register_fonts(fonts);
}

struct Alone(FlowApp);

impl std::ops::Deref for Alone {
    type Target = FlowApp;

    fn deref(&self) -> &FlowApp {
        &self.0
    }
}

impl std::ops::DerefMut for Alone {
    fn deref_mut(&mut self) -> &mut FlowApp {
        &mut self.0
    }
}

impl Window for Alone {
    fn draw_ui(&mut self, ctx: &egui::Context) {
        self.0.draw_ui(ctx);
    }

    fn handle_window_close(&mut self, ctx: &egui::Context) {
        self.0.handle_window_close(ctx);
    }

    fn studio(&self) -> ModuleId {
        ModuleId::Build
    }

    fn load_preferences(&mut self, _storage: &dyn eframe::Storage) {}

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.0.save_preferences(storage);
    }
}
