//! Saving designs and settings as JSON in the user's application-support folder.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::model::Design;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub ai_key: String,
    pub ai_model: String,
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

pub fn data_dir() -> PathBuf {
    let home = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")).unwrap_or_else(|_| ".".into());
    // a separate folder for trying things without touching the person's designs
    let base = if let Ok(dir) = std::env::var("SCREEN_DESIGNER_DATA") {
        PathBuf::from(dir)
    } else if cfg!(target_os = "macos") {
        PathBuf::from(&home).join("Library/Application Support/ScreenDesigner")
    } else if cfg!(windows) {
        std::env::var("APPDATA").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from(&home)).join("ScreenDesigner")
    } else {
        PathBuf::from(&home).join(".local/share/screen-designer")
    };
    let _ = std::fs::create_dir_all(&base);
    base
}

pub fn export_dir() -> PathBuf {
    let home = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")).unwrap_or_else(|_| ".".into());
    let d = PathBuf::from(home).join("Downloads");
    if d.is_dir() {
        d
    } else {
        data_dir()
    }
}

pub fn load_designs() -> Option<Vec<Design>> {
    let s = std::fs::read_to_string(data_dir().join("designs.json")).ok()?;
    serde_json::from_str(&s).ok()
}

pub fn save_designs(d: &[Design]) {
    if let Ok(s) = serde_json::to_string(d) {
        let path = data_dir().join("designs.json");
        let tmp = path.with_extension("json.tmp");
        if std::fs::write(&tmp, s).is_ok() {
            let _ = std::fs::rename(&tmp, &path);
        }
    }
}

pub fn load_settings() -> Settings {
    std::fs::read_to_string(data_dir().join("settings.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_settings(s: &Settings) {
    if let Ok(t) = serde_json::to_string_pretty(s) {
        let _ = std::fs::write(data_dir().join("settings.json"), t);
    }
}

pub fn safe_name(s: &str) -> String {
    let t: String = s
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '-' })
        .collect();
    let t = t.trim_matches('-').to_string();
    if t.is_empty() {
        "screen".into()
    } else {
        t
    }
}
