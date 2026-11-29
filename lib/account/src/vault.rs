use crate::Config;
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

pub const SERVICE: &str = "dev.fullapp.studio";
const FILE: &str = "account-session.json";
const SECRETS: &str = "backend-secrets.json";
pub const NO_KEYCHAIN_VAR: &str = "FULLAPP_ACCOUNT_NO_KEYCHAIN";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Keychain,
    File,
}

#[derive(Clone, Debug)]
pub struct Vault {
    name: String,
    dir: PathBuf,
    keychain: bool,
    file: &'static str,
}

impl Vault {
    pub fn new(config: &Config, dir: &Path) -> Vault {
        Vault { name: format!("{}@{}", config.project, config.endpoint), dir: dir.to_path_buf(), keychain: std::env::var_os(NO_KEYCHAIN_VAR).is_none(), file: FILE }
    }

    pub fn secret(name: &str, dir: &Path) -> Vault {
        Vault { name: name.to_string(), dir: dir.to_path_buf(), keychain: std::env::var_os(NO_KEYCHAIN_VAR).is_none(), file: SECRETS }
    }

    pub fn secret_file_only(name: &str, dir: &Path) -> Vault {
        Vault { keychain: false, ..Vault::secret(name, dir) }
    }

    pub fn file_only(config: &Config, dir: &Path) -> Vault {
        Vault { keychain: false, ..Vault::new(config, dir) }
    }

    pub fn path(&self) -> PathBuf {
        self.dir.join(self.file)
    }

    pub fn load(&self) -> Option<String> {
        if self.keychain {
            if let Some(secret) = keychain::load(&self.name) {
                return Some(secret);
            }
        }
        self.read().remove(&self.name).filter(|secret| !secret.is_empty())
    }

    pub fn store(&self, secret: &str) -> io::Result<Place> {
        if self.keychain && keychain::store(&self.name, secret) {
            if self.read().contains_key(&self.name) {
                self.forget_file()?;
            }
            return Ok(Place::Keychain);
        }
        let mut secrets = self.read();
        secrets.insert(self.name.clone(), secret.to_string());
        self.write(&secrets)?;
        Ok(Place::File)
    }

    pub fn clear(&self) {
        if self.keychain {
            keychain::clear(&self.name);
        }
        let _ = self.forget_file();
    }

    fn forget_file(&self) -> io::Result<()> {
        let mut secrets = self.read();
        if secrets.remove(&self.name).is_none() {
            return Ok(());
        }
        if secrets.is_empty() {
            match std::fs::remove_file(self.path()) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
                _ => Ok(()),
            }
        } else {
            self.write(&secrets)
        }
    }

    fn read(&self) -> BTreeMap<String, String> {
        std::fs::read(self.path()).ok().and_then(|data| serde_json::from_slice(&data).ok()).unwrap_or_default()
    }

    fn write(&self, secrets: &BTreeMap<String, String>) -> io::Result<()> {
        std::fs::create_dir_all(&self.dir)?;
        let temporary = self.dir.join(format!("{}.{}", self.file, std::process::id()));
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        {
            use std::io::Write;
            let mut file = options.open(&temporary)?;
            file.write_all(&serde_json::to_vec_pretty(secrets)?)?;
            file.sync_all()?;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&temporary, std::fs::Permissions::from_mode(0o600))?;
        }
        std::fs::rename(&temporary, self.path())
    }
}

#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
mod keychain {
    use super::SERVICE;

    fn entry(name: &str) -> Option<keyring::Entry> {
        keyring::Entry::new(SERVICE, name).ok()
    }

    pub fn load(name: &str) -> Option<String> {
        entry(name)?.get_password().ok().filter(|secret| !secret.is_empty())
    }

    pub fn store(name: &str, secret: &str) -> bool {
        entry(name).is_some_and(|entry| entry.set_password(secret).is_ok() && entry.get_password().is_ok_and(|kept| kept == secret))
    }

    pub fn clear(name: &str) {
        if let Some(entry) = entry(name) {
            let _ = entry.delete_credential();
        }
    }
}

#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
mod keychain {
    pub fn load(_name: &str) -> Option<String> {
        None
    }

    pub fn store(_name: &str, _secret: &str) -> bool {
        false
    }

    pub fn clear(_name: &str) {}
}
