use std::path::PathBuf;
pub const AGENT_DIR: &str = "fullapp";

pub const SUPPORT_DIR: &str = "Library/Application Support/FullApp";
pub const DOT_DIR: &str = ".fullapp";
pub const CACHE_DIR: &str = "Library/Caches/fullapp";

pub static AUDIT_DATA_DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

pub fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into()))
}

pub fn data_dir() -> PathBuf {
    if let Some(directory) = AUDIT_DATA_DIR.get() { return directory.clone(); }
    if cfg!(target_os = "macos") { home().join(SUPPORT_DIR) } else { home().join(DOT_DIR) }
}

pub fn cache_dir() -> PathBuf {
    home().join(CACHE_DIR)
}
