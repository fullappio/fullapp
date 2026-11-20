//! Screens editing and headless App Store screenshot export for FullApp.
mod app;
pub mod model;
pub mod render;
pub mod services;
pub mod storage;

use fullapp_kit::{Module, ProjectDirs};
use std::path::Path;

/// Create the Screens editor for one FullApp project.
pub fn module() -> Box<dyn Module> {
    Box::new(app::Studio::new())
}

/// Add the module's named font families to the host's font definitions.
pub fn register_fonts(fonts: &mut egui::FontDefinitions) {
    app::register_fonts(fonts);
}

/// Export an existing FullApp Screens sidecar or an AppScreen JSON backup as a ZIP.
/// With no language or with `all`, export every project language.
pub fn export(project_json: &Path, output: &Path, language: Option<&str>) -> Result<(), String> {
    let dirs = ProjectDirs::new(project_json);
    let project = match storage::load_document(&dirs.screens).map_err(|e| format!("{e:#}"))? {
        Some(document) => document.project,
        None => storage::legacy_project(project_json)
            .map_err(|e| format!("{e:#}"))?
            .ok_or_else(|| format!("No Screens document at {}", dirs.screens.display()))?,
    };
    render::export_zip(
        &project,
        output,
        language.filter(|lang| *lang != "all"),
        |_| {},
    )
    .map_err(|e| format!("{e:#}"))
}
