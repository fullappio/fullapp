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
pub mod model;
mod render;
mod storage;
mod style;
pub mod theme;
mod ui_canvas;
mod ui_generation;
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

pub fn module() -> Box<dyn fullapp_kit::Module> {
    Box::new(app::App::new())
}

#[cfg(test)]
mod port_tests;
