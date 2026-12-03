mod app;
pub mod model;
pub mod render;
pub mod services;
pub mod storage;

pub use app::Studio;
use fullapp_module::ProjectDirs;

#[cfg(test)]
static LOCALE: fullapp_i18n::Catalog = fullapp_i18n::catalog!("screen");
use std::path::Path;

pub fn register_fonts(fonts: &mut egui::FontDefinitions) {
    app::register_fonts(fonts);
}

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

pub(crate) fn screens_command(args: &fullapp_module::cli::Args) -> i32 {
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
