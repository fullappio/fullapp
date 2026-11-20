use std::io::{self, Write};
use std::path::Path;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

static PREFERENCES_FILE: OnceLock<PathBuf> = OnceLock::new();
static PREFERENCES_LOCK: Mutex<()> = Mutex::new(());

pub fn configure_preferences(path: PathBuf) {
    let _ = PREFERENCES_FILE.set(path);
}

pub fn preferences_directory() -> Option<&'static Path> {
    PREFERENCES_FILE.get().and_then(|path| path.parent())
}

pub fn read_preferences<T: serde::de::DeserializeOwned>(studio: &str) -> io::Result<Option<T>> {
    let Some(path) = PREFERENCES_FILE.get() else {
        return Ok(None);
    };
    let mut settings = preferences(path)?;
    settings
        .remove(studio)
        .map(serde_json::from_value)
        .transpose()
        .map_err(io::Error::other)
}

pub fn write_preferences<T: serde::Serialize>(studio: &str, value: &T) -> io::Result<()> {
    let Some(path) = PREFERENCES_FILE.get() else {
        return Ok(());
    };
    let _lock = PREFERENCES_LOCK
        .lock()
        .unwrap_or_else(|lock| lock.into_inner());
    let mut settings = preferences(path)?;
    settings.insert(studio.to_owned(), serde_json::to_value(value)?);
    atomic_write(path, &serde_json::to_vec(&settings)?)
}

fn preferences(path: &Path) -> io::Result<serde_json::Map<String, serde_json::Value>> {
    match std::fs::read(path) {
        Ok(data) => serde_json::from_slice(&data).map_err(io::Error::other),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(serde_json::Map::new()),
        Err(error) => Err(error),
    }
}

/// Write and synchronize a private temporary file before replacing the saved copy.
pub fn atomic_write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let directory = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    std::fs::create_dir_all(directory)?;
    let mut file = tempfile::NamedTempFile::new_in(directory)?;
    file.write_all(bytes)?;
    file.as_file().sync_all()?;
    file.persist(path).map_err(|error| error.error)?;
    Ok(())
}
