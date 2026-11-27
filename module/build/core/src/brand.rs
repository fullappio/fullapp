//! The product's name and site, and the folders it keeps the person's data in.

use std::path::{Path, PathBuf};
/// In a project's code folder: the agent's copy of the builder's project (`fullapp/project.json`, `fullapp/dsl/`).
pub const AGENT_DIR: &str = "fullapp";

/// Folders under the home folder. The data folder (projects, downloaded Flutter SDKs, the custom code checks) is under
/// Application Support on a Mac and in a dot folder elsewhere, the caches (fonts, FlutterFlow assets) and the code
/// folders of the projects are under the home folder.
pub const SUPPORT_DIR: &str = "Library/Application Support/FullApp";
pub const DOT_DIR: &str = ".fullapp";
pub const CACHE_DIR: &str = "Library/Caches/fullapp";

pub static AUDIT_DATA_DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

pub fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into()))
}

/// The data folder: projects, downloaded Flutter SDKs, the custom code checks.
pub fn data_dir() -> PathBuf {
    if let Some(directory) = AUDIT_DATA_DIR.get() { return directory.clone(); }
    if cfg!(target_os = "macos") { home().join(SUPPORT_DIR) } else { home().join(DOT_DIR) }
}

/// The caches: Google Fonts, the assets of imported FlutterFlow projects.
pub fn cache_dir() -> PathBuf {
    home().join(CACHE_DIR)
}
