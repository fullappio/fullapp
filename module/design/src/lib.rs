mod agents;
mod ai;
mod app;
mod generator;
mod gfonts;
mod prompts;
mod icons;
mod images;
pub mod layout;
mod mcp;
pub use fullapp_module::design::model;
mod render;
mod storage;
mod style;
pub use fullapp_module::design::theme;
mod transfer;
mod ui_canvas;
mod ui_generation;
mod ui_home;
mod ui_import;
mod export;
mod ui_panels;
mod ui_left;
mod ui_toolbar;
mod ui_agents;
mod ui_theme;
mod ui_explorer;
#[cfg(test)]
mod tests;

pub use app::register_fonts;
pub use mcp::MCP_TOOLS;
pub use transfer::frame_for_build;

static LOCALE: fullapp_i18n::Catalog = fullapp_i18n::catalog!("design");

fn tr(key: &str) -> String {
    fullapp_i18n::tr(&LOCALE, key)
}

pub fn module() -> Box<dyn fullapp_module::Module> {
    Box::new(app::App::new())
}

#[cfg(test)]
mod port_tests;
