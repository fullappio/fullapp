//! Les sauvegardes de projets dans le cloud (Appwrite, `api.fullapp.dev`) : chaque
//! enregistrement d'un projet le copie dans le bucket `projects` du compte, et la page
//! Compte les liste et les restaure.

use crate::dashboard::account::Account;
use fullapp_account::CloudFile;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::time::{Duration, Instant};

/// Le bucket des sauvegardes, créé par `fullapp --cloud-setup`.
pub const BUCKET: &str = "projects";
/// Le délai minimal entre deux vérifications de la date du fichier courant.
const EVERY: Duration = Duration::from_secs(2);

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Status {
    #[default]
    Idle,
    Saving,
    Saved,
    Loading,
    Restoring,
    Failed,
}

impl Status {
    pub fn busy(self) -> bool {
        matches!(self, Status::Saving | Status::Loading | Status::Restoring)
    }
}

enum Message {
    Saved(Result<CloudFile, String>),
    Files(Result<Vec<CloudFile>, String>),
    Restored(Result<PathBuf, String>),
}

#[derive(Default)]
pub struct Cloud {
    pub status: Status,
    pub files: Vec<CloudFile>,
    pub error: Option<String>,
    pub restored: Option<PathBuf>,
    task: Option<Receiver<Message>>,
    synced: Option<(PathBuf, u64)>,
    pending: Option<(PathBuf, u64)>,
    last_tick: Option<Instant>,
}

/// L'identifiant du fichier d'un projet : stable pour un même chemin.
pub fn key_for(path: &Path) -> String {
    let text = path.canonicalize().unwrap_or_else(|_| path.to_path_buf()).display().to_string();
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("p{hash:016x}")
}

fn modified(path: &Path) -> u64 {
    std::fs::metadata(path)
        .and_then(|meta| meta.modified())
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|since| since.as_secs())
        .unwrap_or(0)
}

impl Cloud {
    pub fn busy(&self) -> bool {
        self.status.busy() || self.task.is_some()
    }

    /// Copie le projet courant quand son fichier a changé depuis la dernière copie.
    pub fn tick(&mut self, ctx: &egui::Context, account: &Account, path: Option<&Path>) {
        if self.task.is_some() {
            return;
        }
        let now = Instant::now();
        if self.last_tick.is_some_and(|last| now.duration_since(last) < EVERY) {
            return;
        }
        self.last_tick = Some(now);
        let Some(path) = path else { return };
        if !account.signed() {
            self.status = Status::Failed;
            self.error = None;
            return;
        }
        if self.status == Status::Failed && self.error.is_none() {
            self.status = Status::Idle;
        }
        let stamp = modified(path);
        if self.synced.as_ref().is_some_and(|(synced, when)| synced == path && *when >= stamp) {
            return;
        }
        self.upload(ctx, account, path);
    }

    fn upload(&mut self, ctx: &egui::Context, account: &Account, path: &Path) {
        let (Some(client), Some(session), Some(owner)) = (account.client().cloned(), account.session().map(str::to_string), account.user().map(|user| user.id.clone())) else {
            return;
        };
        let Ok(bytes) = std::fs::read(path) else { return };
        let name = path.file_name().and_then(|name| name.to_str()).unwrap_or("project.json").to_string();
        let id = key_for(path);
        let stamp = modified(path);
        let (sender, receiver) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = client.delete_file(&session, BUCKET, &id);
            let result = client
                .upload_file(&session, BUCKET, &id, &name, &owner, &bytes)
                .map_err(|error| error.message());
            let _ = sender.send(Message::Saved(result));
            ctx.request_repaint();
        });
        self.pending = Some((path.to_path_buf(), stamp));
        self.task = Some(receiver);
        self.status = Status::Saving;
        self.error = None;
    }

    /// Enregistre tout de suite le projet courant.
    pub fn save_now(&mut self, ctx: &egui::Context, account: &Account, path: Option<&Path>) {
        let Some(path) = path else { return };
        if self.task.is_some() || !account.signed() {
            return;
        }
        self.upload(ctx, account, path);
    }

    /// Relit la liste des sauvegardes du compte.
    pub fn refresh(&mut self, ctx: &egui::Context, account: &Account) {
        let Some(session) = account.session().map(str::to_string) else { return };
        let Some(client) = account.client().cloned() else { return };
        if self.task.is_some() {
            return;
        }
        let (sender, receiver) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = client.files(&session, BUCKET, None).map_err(|error| error.message());
            let _ = sender.send(Message::Files(result));
            ctx.request_repaint();
        });
        self.task = Some(receiver);
        self.status = Status::Loading;
        self.error = None;
    }

    /// Télécharge une sauvegarde dans le dossier des projets.
    pub fn restore(&mut self, ctx: &egui::Context, account: &Account, id: &str) {
        let Some(session) = account.session().map(str::to_string) else { return };
        let Some(client) = account.client().cloned() else { return };
        if self.task.is_some() {
            return;
        }
        let id = id.to_string();
        let folder = crate::studio::projects_dir();
        let (sender, receiver) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = (|| {
                let bytes = client.download_file(&session, BUCKET, &id).map_err(|error| error.message())?;
                let stamp = crate::studio::now_secs_pub();
                let path = folder.join(format!("restored-{stamp}.json"));
                std::fs::write(&path, bytes).map_err(|error| error.to_string())?;
                Ok(path)
            })();
            let _ = sender.send(Message::Restored(result));
            ctx.request_repaint();
        });
        self.task = Some(receiver);
        self.status = Status::Restoring;
        self.error = None;
    }

    /// Fait avancer la tâche en cours et rend le chemin d'une sauvegarde restaurée.
    pub fn poll(&mut self, ctx: &egui::Context) -> Option<PathBuf> {
        let Some(receiver) = &self.task else { return None };
        let message = match receiver.try_recv() {
            Ok(message) => message,
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(Duration::from_millis(250));
                return None;
            }
            Err(TryRecvError::Disconnected) => {
                self.task = None;
                self.status = Status::Failed;
                self.error = Some(crate::dashboard::tr("build-dashboard-cloud-interrupted"));
                return None;
            }
        };
        self.task = None;
        match message {
            Message::Saved(Ok(file)) => {
                self.synced = self.pending.take().or(self.synced.take());
                self.status = Status::Saved;
                if !self.files.iter().any(|known| known.id == file.id) {
                    self.files.push(file);
                }
            }
            Message::Saved(Err(error)) => {
                self.pending = None;
                self.status = Status::Failed;
                self.error = Some(error);
            }
            Message::Files(Ok(files)) => {
                self.files = files;
                self.files.sort_by(|a, b| b.updated.cmp(&a.updated));
                self.status = Status::Idle;
            }
            Message::Files(Err(error)) => {
                self.status = Status::Failed;
                self.error = Some(error);
            }
            Message::Restored(Ok(path)) => {
                self.restored = Some(path);
                self.status = Status::Idle;
            }
            Message::Restored(Err(error)) => {
                self.status = Status::Failed;
                self.error = Some(error);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_project_path_keeps_the_same_cloud_identifier() {
        let path = Path::new("/tmp/projects/Travel App.json");
        assert_eq!(key_for(path), key_for(path));
        assert!(key_for(path).starts_with('p'));
        assert_eq!(key_for(path).len(), 17);
        assert_ne!(key_for(path), key_for(Path::new("/tmp/projects/Shop.json")));
    }

    #[test]
    fn a_cloud_identifier_is_accepted_by_appwrite() {
        let key = key_for(Path::new("/Users/app/Projects/Été.json"));
        assert!(key.chars().all(|c| c.is_ascii_alphanumeric()));
        assert!(key.len() <= 36);
    }
}