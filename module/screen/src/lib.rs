//! Screens editing and headless App Store screenshot export for FullApp.
mod app;
pub mod model;
pub mod render;
pub mod services;
pub mod storage;

use fullapp_module::{Module, ProjectDirs};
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

const USAGE: &str = "Usage: fullapp screens export <project.json> <output.zip> [language|all]";

pub const CLI_COMMANDS: &[fullapp_module::cli::Command] = &[fullapp_module::cli::Command {
    name: "screens",
    trigger: fullapp_module::cli::Trigger::Word,
    usage: "export <project.json> <output.zip> [language|all]",
    help: "The project's App Store screenshots exported as a ZIP (every language without one).",
    run: screens_command,
}];

fn screens_command(args: &fullapp_module::cli::Args) -> i32 {
    match args.words() {
        [_, _, command, project, output, rest @ ..] if command == "export" && rest.len() <= 1 => {
            match export(Path::new(project), Path::new(output), rest.first().map(String::as_str)) {
                Ok(()) => 0,
                Err(error) => {
                    eprintln!("Screen export failed: {error}");
                    1
                }
            }
        }
        [_, _, help] if help == "--help" || help == "-h" => {
            println!("{USAGE}");
            0
        }
        _ => {
            eprintln!("{USAGE}");
            2
        }
    }
}
