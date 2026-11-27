//! Project documents and Design preferences.

use serde::{Deserialize, Serialize};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use fullapp_store::atomic_write;
use fullapp_module::ProjectDirs;

use crate::model::Design;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub ai_key: String,
    pub ai_model: String,
    #[serde(skip_serializing)]
    pub dark_ui: bool,
    /// what generates: Automatic (a connected subscription first), Claude, Codex, API key, Offline
    pub provider: crate::agents::Provider,
    /// chosen models ("" = the agent's own default)
    pub claude_model: String,
    pub codex_model: String,
    /// the person's free Pixabay key: real photos in Image layers (images.rs)
    pub pixabay_key: String,
    /// the bundled MediConnect project was put in once: deleting it keeps it deleted
    pub sample_added: bool,
}

fn app_dir() -> PathBuf {
    if let Some(directory) = fullapp_store::preference::preferences_directory() {
        return directory.join("Design");
    }
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    if cfg!(target_os = "macos") {
        home.join("Library/Application Support/FullApp")
            .join("Design")
    } else {
        home.join(".fullapp").join("Design")
    }
}

pub(crate) fn legacy_directory() -> PathBuf {
    if let Some(directory) = std::env::var_os("SCREEN_DESIGNER_DATA") {
        return directory.into();
    }
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    if cfg!(target_os = "macos") {
        home.join("Library/Application Support/ScreenDesigner")
    } else if cfg!(windows) {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or(home)
            .join("ScreenDesigner")
    } else {
        home.join(".local/share/screen-designer")
    }
}

pub fn fonts_dir() -> PathBuf {
    app_dir().join("fonts")
}

pub fn open_design(dirs: &ProjectDirs) -> Result<(Design, Option<String>), String> {
    let path = dirs.design.join("design.json");
    let mut recovery = None;
    match fs::read(&path) {
        Ok(bytes) => match read_design(&bytes) {
            Ok(mut design) => {
                prepare_design(&mut design);
                return Ok((design, None));
            }
            Err(err) => {
                let backup = archive_unreadable(&path, &bytes)?;
                recovery = Some(format!(
                    "The Design file could not be read ({err}). It was moved to {}.",
                    backup.display()
                ));
            }
        },
        Err(err) if err.kind() == ErrorKind::NotFound => {}
        Err(err) => return Err(format!("{}: {err}", path.display())),
    }

    let name = dirs
        .project
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("Design");
    Ok((Design::new(name, crate::theme::default_theme()), recovery))
}

fn read_design(bytes: &[u8]) -> Result<Design, String> {
    let design: Design = serde_json::from_slice(bytes).map_err(|err| err.to_string())?;
    validate_ids(&design)?;
    Ok(design)
}

fn validate_ids(design: &Design) -> Result<(), String> {
    if design.max_id() == u64::MAX {
        return Err("The design uses an out-of-range object ID.".into());
    }
    Ok(())
}

/// Make a uniquely named durable backup before removing the corrupted file.
fn archive_unreadable(path: &Path, bytes: &[u8]) -> Result<PathBuf, String> {
    let protect_error = |err| format!("Could not protect {}: {err}", path.display());
    let archive = tempfile::Builder::new()
        .prefix("recovery-")
        .tempdir_in(path.parent().expect("document parent"))
        .map_err(protect_error)?;
    let backup = archive
        .path()
        .join(path.file_name().expect("document name"));
    atomic_write(&backup, bytes).map_err(protect_error)?;
    fs::remove_file(path).map_err(protect_error)?;
    let _kept = archive.keep();
    Ok(backup)
}

pub fn save_design(dir: &Path, design: &Design) -> Result<(), String> {
    let path = dir.join("design.json");
    let mut durable = design.clone();
    durable.frames.retain(|f| !f.pending);
    write_json(&path, &durable)
}

pub fn read_legacy(path: &Path) -> Result<Vec<Design>, String> {
    let bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let designs: Vec<Design> =
        serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    if designs.is_empty() {
        return Err(format!("{} contains no designs.", path.display()));
    }
    for design in &designs {
        validate_ids(design)
            .map_err(|err| format!("{} · {}: {err}", path.display(), design.name))?;
    }
    Ok(designs)
}

pub fn prepare_design(design: &mut Design) {
    use crate::model::{bump_ids_past, Kind, Size};

    design.frames.retain(|f| !f.pending);
    let old_mediconnect = design.name == "MediConnect"
        && design.frames.iter().any(|f| f.name == "Dossier Patient")
        && design.theme.shadows.is_empty()
        && [
            "MediConnect",
            "Slate",
            "Fern",
            "Ember",
            "Mono",
            "Orchid",
            "Lagoon",
        ]
        .contains(&design.theme.name.as_str());
    if old_mediconnect {
        let theme = crate::generator::mediconnect_design().theme;
        design.theme = theme.clone();
        design.generated_theme = Some(theme);
    }
    crate::theme::upgrade(&mut design.theme);
    for frame in &mut design.frames {
        frame.root.walk_mut(&mut |node| {
            if node.kind == Kind::Column {
                for child in &mut node.children {
                    if child.kind == Kind::Divider
                        && child.name == "Divider"
                        && child.props.height == Size::Fixed(1.0)
                        && child.props.fill == "divider"
                    {
                        child.name = "$divider".into();
                    }
                }
            }
        });
    }
    bump_ids_past(design.max_id());
}

pub fn load_settings() -> Result<Settings, String> {
    if let Some(settings) =
        fullapp_store::preference::read_preferences("design").map_err(|error| error.to_string())?
    {
        return Ok(settings);
    }
    for directory in [app_dir(), legacy_directory()] {
        let path = directory.join("settings.json");
        match fs::read(&path) {
            Ok(bytes) => {
                return serde_json::from_slice(&bytes)
                    .map_err(|error| format!("{}: {error}", path.display()))
            }
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(format!("{}: {error}", path.display())),
        }
    }
    Ok(Settings::default())
}

pub fn save_settings(settings: &Settings) -> Result<(), String> {
    fullapp_store::preference::write_preferences("design", settings).map_err(|error| error.to_string())
}

fn write_json(path: &Path, value: &impl Serialize) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(value).map_err(|e| format!("{}: {e}", path.display()))?;
    atomic_write(path, &bytes).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn safe_name(s: &str) -> String {
    let t: String = s
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    let t = t.trim_matches('-').to_string();
    if t.is_empty() {
        "screen".into()
    } else {
        t
    }
}
