//! Les sauvegardes de projets dans le cloud (fullbase, `api.fullapp.dev`) :
//! chaque projet a son dossier `<utilisateur>/projets/<projet>/project.json`,
//! ses informations dans `<utilisateur>/informations/projets/<projet>.json`,
//! et les anciennes sauvegardes à la racine sont migrées.

use crate::core::model::{project_from_json, project_to_json, Project};
use crate::core::project_setting::cloud_backup as cloud;
use crate::dashboard::account::Account;
use fullapp_account::{
    query_cursor_after, query_equal, query_limit, query_starts_with, Client, CloudFile, CloudPage, Error as AccountError, User,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::time::{Duration, Instant};

/// Le bucket des sauvegardes, créé par `fullapp --cloud-setup`.
pub const BUCKET: &str = fullapp_account::admin::PROJECTS_BUCKET;
/// Le dossier des projets d'un utilisateur.
pub const PROJECTS: &str = "projets";
/// Le dossier des informations d'un utilisateur.
pub const INFORMATIONS: &str = "informations";
/// Le délai minimal entre deux vérifications de la date du fichier courant.
const EVERY: Duration = Duration::from_secs(2);
/// La taille d'une page de listing.
const PAGE: u32 = 100;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Status {
    #[default]
    Idle,
    Saving,
    Saved,
    Loading,
    Restoring,
    Migrating,
    Failed,
}

impl Status {
    pub fn busy(self) -> bool {
        matches!(self, Status::Saving | Status::Loading | Status::Restoring | Status::Migrating)
    }
}

/// Les informations d'un projet, gardées à côté de sa sauvegarde pour que la
/// page Compte puisse afficher son nom sans télécharger tout le projet.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectInfo {
    #[serde(default)]
    pub schema: u32,
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub package: String,
    #[serde(default)]
    pub updated: u64,
    #[serde(default)]
    pub size: u64,
    #[serde(default)]
    pub file_id: String,
    #[serde(default)]
    pub folder: String,
    #[serde(default)]
    pub hash: String,
}

impl ProjectInfo {
    fn from_project(p: &Project, id: &str, file_id: &str, folder: &str, size: u64, hash: &str) -> ProjectInfo {
        ProjectInfo {
            schema: 1,
            id: id.to_string(),
            name: p.name.clone(),
            package: p.package_name.clone(),
            updated: p.updated,
            size,
            file_id: file_id.to_string(),
            folder: folder.to_string(),
            hash: hash.to_string(),
        }
    }
}

/// Le résultat d'une migration des anciennes sauvegardes racine.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MigrationReport {
    pub migrated: usize,
    pub skipped: usize,
    pub linked: usize,
    pub failed: Vec<String>,
}

struct CloudList {
    user: String,
    files: Vec<CloudFile>,
    legacy: Vec<CloudFile>,
    info: BTreeMap<String, ProjectInfo>,
}

struct SavedFile {
    file: CloudFile,
    info: Option<ProjectInfo>,
}

enum Message {
    Saved(u64, Result<SavedFile, String>),
    Files(u64, Result<CloudList, String>),
    Restored(u64, Result<PathBuf, String>),
    Migrated(u64, Result<MigrationReport, String>),
}

#[derive(Default)]
pub struct Cloud {
    pub status: Status,
    pub files: Vec<CloudFile>,
    pub legacy: Vec<CloudFile>,
    pub info: BTreeMap<String, ProjectInfo>,
    pub error: Option<String>,
    pub restored: Option<PathBuf>,
    pub migration: Option<MigrationReport>,
    pub loaded: bool,
    reload: bool,
    task: Option<Receiver<Message>>,
    synced: Option<(PathBuf, String, u128)>,
    pending: Option<(PathBuf, String, u128)>,
    last_tick: Option<Instant>,
    generation: u64,
    info_sent: Option<String>,
}

/// Le chemin logique du dossier d'un projet, sans slash final.
pub fn project_folder(user_id: &str, project_id: &str) -> String {
    format!("{}/{}/{}", segment(user_id), PROJECTS, segment(project_id))
}

/// Le dossier d'un projet tel qu'il est stocké et interrogé, avec slash final.
pub fn project_folder_query(user_id: &str, project_id: &str) -> String {
    format!("{}/", project_folder(user_id, project_id))
}

/// Le dossier des informations d'un utilisateur, sans slash final.
pub fn information_folder(user_id: &str) -> String {
    format!("{}/{}", segment(user_id), INFORMATIONS)
}

/// Le dossier des informations d'un projet, sans slash final.
pub fn project_information_folder(user_id: &str) -> String {
    format!("{}/{}/projets", segment(user_id), INFORMATIONS)
}

/// L'identifiant du fichier d'une version de projet : stable pour un même
/// contenu, et unique pour un utilisateur et un projet.
pub fn project_file_id(user_id: &str, project_id: &str, content_hash: &str) -> String {
    hashed_id('p', &[user_id, project_id, content_hash])
}

/// L'identifiant du fichier d'informations d'un projet.
pub fn project_information_file_id(user_id: &str, project_id: &str) -> String {
    hashed_id('i', &[user_id, project_id, "projet"])
}

/// L'identifiant du fichier d'informations du compte.
pub fn account_information_file_id(user_id: &str) -> String {
    hashed_id('i', &[user_id, "compte"])
}

/// Le dossier d'un fichier, sans slash final.
pub fn normalize_folder(folder: &str) -> String {
    folder.trim_matches('/').to_string()
}

/// L'identifiant du projet porté par le dossier d'un fichier.
pub fn project_id_of(file: &CloudFile, user_id: &str) -> Option<String> {
    let folder = normalize_folder(&file.folder);
    let prefix = format!("{}/{}/", segment(user_id), PROJECTS);
    folder
        .strip_prefix(&prefix)
        .filter(|rest| !rest.is_empty() && !rest.contains('/'))
        .map(str::to_string)
}

/// L'identifiant historique d'un fichier racine, encore utile pour reconnaître
/// les anciennes sauvegardes.
pub fn legacy_key_for(path: &Path) -> String {
    let text = path.canonicalize().unwrap_or_else(|_| path.to_path_buf()).display().to_string();
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("p{hash:016x}")
}

/// Les anciennes sauvegardes racine appartenant à cet utilisateur.
pub fn legacy_files(client: &Client, session: &str, user_id: &str) -> Result<Vec<CloudFile>, String> {
    root_files(client, session, user_id)
}

/// Migre les anciennes sauvegardes racine dans les dossiers par utilisateur.
pub fn migrate_legacy(client: &Client, session: &str, user_id: &str, legacy: &[CloudFile], local: Option<&Path>) -> Result<MigrationReport, String> {
    let mut report = MigrationReport::default();
    let active_files = list_all(client, session, vec![query_starts_with("folder", &format!("{}/projets/", segment(user_id)))])?;
    let mut active: BTreeMap<String, CloudFile> = BTreeMap::new();
    for file in active_files {
        if !file.owned_by(user_id) || file.name != "project.json" {
            continue;
        }
        let Some(id) = project_id_of(&file, user_id) else { continue };
        match active.get(&id) {
            Some(existing) if existing.updated > file.updated => {}
            _ => {
                active.insert(id, file);
            }
        }
    }
    for file in legacy {
        if !file.owned_by(user_id) {
            report.skipped += 1;
            continue;
        }
        if file.size > fullapp_account::admin::MAX_FILE {
            report.failed.push(format!("{} : dépasse la limite de 5 Mo", file.name));
            continue;
        }
        let bytes = client.download_file(session, BUCKET, &file.id).map_err(|error| error.message())?;
        let mut project = match project_from_json(&String::from_utf8_lossy(&bytes)) {
            Ok(project) => project,
            Err(error) => {
                report.failed.push(format!("{} : projet illisible ({error})", file.name));
                continue;
            }
        };
        let existing_id = cloud::get(&project);
        let project_id = if valid_project_id(&existing_id) {
            existing_id
        } else {
            legacy_project_id(&file.id)
        };
        cloud::ID.set(&mut project, project_id.clone());
        let text = project_to_json(&project);
        let new_bytes = text.as_bytes();
        if new_bytes.len() as u64 > fullapp_account::admin::MAX_FILE {
            report.failed.push(format!("{} : projet trop volumineux", file.name));
            continue;
        }
        if let Some(existing) = active.get(&project_id) {
            if existing.updated >= file.updated {
                let same_project = client
                    .download_file(session, BUCKET, &existing.id)
                    .ok()
                    .and_then(|existing_bytes| project_from_json(&String::from_utf8_lossy(&existing_bytes)).ok())
                    .filter(|existing_project| cloud::get(existing_project) == project_id)
                    .is_some_and(|existing_project| existing_project.updated >= project.updated);
                if same_project {
                    let _ = client.delete_file(session, BUCKET, &file.id);
                }
                report.skipped += 1;
                continue;
            }
        }
        let hash = content_hash(new_bytes);
        let folder = project_folder(user_id, &project_id);
        let new_id = project_file_id(user_id, &project_id, &hash);
        let saved = match client.upload_file(session, BUCKET, &new_id, "project.json", Some(&folder), user_id, new_bytes) {
            Ok(saved) => saved,
            Err(error) => {
                report.failed.push(format!("{} : {error}", file.name));
                continue;
            }
        };
        if normalize_folder(&saved.folder) != normalize_folder(&folder) {
            report.failed.push(format!("{} : le serveur n'a pas gardé le dossier", file.name));
            continue;
        }
        if let Some(existing) = active.get(&project_id).filter(|existing| existing.id != new_id) {
            let _ = client.delete_file(session, BUCKET, &existing.id);
        }
        let info = ProjectInfo::from_project(&project, &project_id, &new_id, &folder, new_bytes.len() as u64, &hash);
        let _ = save_info(client, session, user_id, &info);
        if let Some(dir) = local {
            if link_local(dir, &file.name, &project, &project_id) {
                report.linked += 1;
            }
        }
        if let Err(error) = client.delete_file(session, BUCKET, &file.id) {
            report.failed.push(format!("{} : copie migrée mais ancien fichier non supprimé ({error})", file.name));
            continue;
        }
        active.insert(project_id, saved);
        report.migrated += 1;
    }
    Ok(report)
}

fn link_local(dir: &Path, cloud_name: &str, legacy: &Project, project_id: &str) -> bool {
    let Some(name) = Path::new(cloud_name).file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    let path = dir.join(name);
    let Ok(text) = std::fs::read_to_string(&path) else {
        return false;
    };
    let Ok(mut local) = project_from_json(&text) else {
        return false;
    };
    if local.name != legacy.name && local.package_name != legacy.package_name {
        return false;
    }
    if valid_project_id(&cloud::get(&local)) {
        return false;
    }
    cloud::ID.set(&mut local, project_id);
    let text = project_to_json(&local);
    fullapp_store::atomic_write(&path, text.as_bytes()).is_ok()
}

fn segment(value: &str) -> String {
    let value = value.trim();
    if !value.is_empty() && value.len() <= 36 && value.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_')) {
        value.to_string()
    } else {
        hashed_id('x', &[value])
    }
}

fn hashed_id(prefix: char, parts: &[&str]) -> String {
    let mut hash = Sha256::new();
    for part in parts {
        hash.update(part.as_bytes());
        hash.update([0u8]);
    }
    let digest = hash.finalize();
    let mut out = String::with_capacity(33);
    out.push(prefix);
    for byte in digest.iter().take(16) {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

fn content_hash(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

fn valid_project_id(id: &str) -> bool {
    id.len() == 12 && id.chars().all(|c| c.is_ascii_hexdigit())
}

fn legacy_project_id(file_id: &str) -> String {
    let mut hash = Sha256::new();
    hash.update(b"legacy");
    hash.update([0u8]);
    hash.update(file_id.as_bytes());
    let digest = hash.finalize();
    let mut out = String::with_capacity(12);
    for byte in digest.iter().take(6) {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

fn modified(path: &Path) -> u128 {
    std::fs::metadata(path)
        .and_then(|meta| meta.modified())
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|since| since.as_nanos())
        .unwrap_or(0)
}

impl Cloud {
    pub fn busy(&self) -> bool {
        self.status.busy() || self.task.is_some()
    }

    /// Vrai quand la migration a changé des fichiers locaux à relire.
    pub fn take_reload(&mut self) -> bool {
        std::mem::take(&mut self.reload)
    }

    pub fn reset(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.status = Status::Idle;
        self.files.clear();
        self.legacy.clear();
        self.info.clear();
        self.error = None;
        self.restored = None;
        self.migration = None;
        self.loaded = false;
        self.reload = false;
        self.task = None;
        self.synced = None;
        self.pending = None;
        self.last_tick = None;
        self.info_sent = None;
    }

    /// Le nom lisible d'une sauvegarde, quand ses informations sont connues.
    pub fn project_name(&self, user_id: &str, file: &CloudFile) -> String {
        let Some(id) = project_id_of(file, user_id) else { return file.name.clone() };
        self.info
            .get(&id)
            .map(|info| info.name.clone())
            .filter(|name| !name.trim().is_empty())
            .unwrap_or(id)
    }

    /// Copie le projet courant quand son fichier a changé depuis la dernière copie.
    pub fn tick(&mut self, ctx: &egui::Context, account: &Account, path: Option<&Path>, project_id: Option<&str>) {
        if self.task.is_some() {
            return;
        }
        let now = Instant::now();
        if self.last_tick.is_some_and(|last| now.duration_since(last) < EVERY) {
            return;
        }
        self.last_tick = Some(now);
        let Some(path) = path else { return };
        let Some(project_id) = project_id.filter(|id| !id.is_empty()) else { return };
        if !account.signed() {
            self.status = Status::Idle;
            self.error = None;
            return;
        }
        if self.status == Status::Failed && self.error.is_none() {
            self.status = Status::Idle;
        }
        let size = std::fs::metadata(path).map(|meta| meta.len()).unwrap_or(0);
        if size > fullapp_account::admin::MAX_FILE {
            self.status = Status::Failed;
            self.error = Some(AccountError::FileTooLarge.message());
            return;
        }
        let stamp = modified(path);
        if self
            .synced
            .as_ref()
            .is_some_and(|(synced, id, when)| synced == path && id == project_id && *when == stamp)
        {
            return;
        }
        self.upload(ctx, account, path, project_id);
    }

    fn upload(&mut self, ctx: &egui::Context, account: &Account, path: &Path, project_id: &str) {
        let (Some(client), Some(session), Some(owner)) = (
            account.client().cloned(),
            account.session().map(str::to_string),
            account.user().map(|user| user.id.clone()),
        ) else {
            return;
        };
        let Ok(bytes) = std::fs::read(path) else {
            self.status = Status::Failed;
            self.error = Some(format!("lecture de {} impossible", path.display()));
            return;
        };
        if bytes.len() as u64 > fullapp_account::admin::MAX_FILE {
            self.status = Status::Failed;
            self.error = Some(AccountError::FileTooLarge.message());
            return;
        }
        let folder = project_folder(&owner, project_id);
        let hash = content_hash(&bytes);
        let file_id = project_file_id(&owner, project_id, &hash);
        let info = project_from_json(&String::from_utf8_lossy(&bytes))
            .ok()
            .map(|project| ProjectInfo::from_project(&project, project_id, &file_id, &folder, bytes.len() as u64, &hash));
        let stamp = modified(path);
        let generation = self.generation;
        let (sender, receiver) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = save_project(&client, &session, &owner, &folder, &file_id, &bytes, info);
            let _ = sender.send(Message::Saved(generation, result));
            ctx.request_repaint();
        });
        self.pending = Some((path.to_path_buf(), project_id.to_string(), stamp));
        self.task = Some(receiver);
        self.status = Status::Saving;
        self.error = None;
        self.migration = None;
    }

    /// Enregistre tout de suite le projet courant.
    pub fn save_now(&mut self, ctx: &egui::Context, account: &Account, path: Option<&Path>, project_id: Option<&str>) {
        let Some(path) = path else { return };
        let Some(project_id) = project_id.filter(|id| !id.is_empty()) else { return };
        if self.task.is_some() || !account.signed() {
            return;
        }
        self.upload(ctx, account, path, project_id);
    }

    /// Relit la liste des sauvegardes du compte.
    pub fn refresh(&mut self, ctx: &egui::Context, account: &Account) {
        let (Some(client), Some(session), Some(user)) = (
            account.client().cloned(),
            account.session().map(str::to_string),
            account.user().cloned(),
        ) else {
            return;
        };
        if self.task.is_some() {
            return;
        }
        let generation = self.generation;
        let send_info = self.info_sent.as_deref() != Some(user.id.as_str());
        let (sender, receiver) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = list_cloud(&client, &session, &user, send_info);
            let _ = sender.send(Message::Files(generation, result));
            ctx.request_repaint();
        });
        self.task = Some(receiver);
        self.status = Status::Loading;
        self.error = None;
    }

    /// Télécharge une sauvegarde dans le dossier des projets.
    pub fn restore(&mut self, ctx: &egui::Context, account: &Account, file: CloudFile) {
        let (Some(client), Some(session), Some(user)) = (
            account.client().cloned(),
            account.session().map(str::to_string),
            account.user().cloned(),
        ) else {
            return;
        };
        if self.task.is_some() {
            return;
        }
        let generation = self.generation;
        let (sender, receiver) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = (|| {
                let bytes = client.download_file(&session, BUCKET, &file.id).map_err(|error| error.message())?;
                let mut project = project_from_json(&String::from_utf8_lossy(&bytes))
                    .map_err(|error| format!("sauvegarde illisible : {error}"))?;
                let id = project_id_of(&file, &user.id).unwrap_or_else(|| cloud::get(&project));
                if id.is_empty() {
                    cloud::ensure(&mut project);
                } else {
                    cloud::ID.set(&mut project, id);
                }
                let stamp = crate::studio::now_secs_pub();
                let path = crate::studio::projects_dir()
                    .join(format!("restored-{stamp}-{}.json", cloud::get(&project)));
                let text = project_to_json(&project);
                fullapp_store::atomic_write(&path, text.as_bytes()).map_err(|error| error.to_string())?;
                Ok(path)
            })();
            let _ = sender.send(Message::Restored(generation, result));
            ctx.request_repaint();
        });
        self.task = Some(receiver);
        self.status = Status::Restoring;
        self.error = None;
    }

    /// Migre les anciennes sauvegardes à la racine vers les dossiers.
    pub fn migrate(&mut self, ctx: &egui::Context, account: &Account) {
        let (Some(client), Some(session), Some(user)) = (
            account.client().cloned(),
            account.session().map(str::to_string),
            account.user().cloned(),
        ) else {
            return;
        };
        if self.task.is_some() || self.legacy.is_empty() {
            return;
        }
        let generation = self.generation;
        let legacy = self.legacy.clone();
        let (sender, receiver) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = migrate_legacy(&client, &session, &user.id, &legacy, Some(&crate::studio::projects_dir()));
            let _ = sender.send(Message::Migrated(generation, result));
            ctx.request_repaint();
        });
        self.task = Some(receiver);
        self.status = Status::Migrating;
        self.error = None;
        self.migration = None;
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
                self.loaded = true;
                self.status = Status::Failed;
                self.error = Some(crate::dashboard::tr("build-dashboard-cloud-interrupted"));
                return None;
            }
        };
        self.task = None;
        let mut restored = None;
        match message {
            Message::Saved(generation, result) if generation == self.generation => match result {
                Ok(saved) => {
                    self.synced = self.pending.take();
                    self.status = Status::Saved;
                    self.error = None;
                    let folder = saved.file.folder.clone();
                    self.files.retain(|file| file.folder != folder);
                    self.files.push(saved.file);
                    self.files.sort_by(|a, b| b.updated.cmp(&a.updated));
                    if let Some(info) = saved.info {
                        self.info.insert(info.id.clone(), info);
                    }
                }
                Err(error) => {
                    self.pending = None;
                    self.status = Status::Failed;
                    self.error = Some(error);
                }
            },
            Message::Files(generation, result) if generation == self.generation => match result {
                Ok(list) => {
                    self.files = list.files;
                    self.legacy = list.legacy;
                    self.info = list.info;
                    self.info_sent = Some(list.user);
                    self.loaded = true;
                    self.status = Status::Idle;
                    self.error = None;
                }
                Err(error) => {
                    self.loaded = true;
                    self.status = Status::Failed;
                    self.error = Some(error);
                }
            },
            Message::Restored(generation, result) if generation == self.generation => match result {
                Ok(path) => {
                    self.restored = Some(path.clone());
                    self.status = Status::Idle;
                    self.error = None;
                    restored = Some(path);
                }
                Err(error) => {
                    self.status = Status::Failed;
                    self.error = Some(error);
                }
            },
            Message::Migrated(generation, result) if generation == self.generation => match result {
                Ok(report) => {
                    self.migration = Some(report);
                    self.loaded = false;
                    self.reload = true;
                    self.status = Status::Idle;
                    self.error = None;
                }
                Err(error) => {
                    self.status = Status::Failed;
                    self.error = Some(error);
                }
            },
            _ => {}
        }
        restored
    }
}

fn save_project(
    client: &Client,
    session: &str,
    owner: &str,
    folder: &str,
    file_id: &str,
    bytes: &[u8],
    info: Option<ProjectInfo>,
) -> Result<SavedFile, String> {
    let folder_query = format!("{}/", normalize_folder(folder));
    let queries = vec![query_equal("folder", &[folder_query.as_str()]), query_limit(500)];
    let page: CloudPage = client.files(session, BUCKET, &queries).map_err(|error| error.message())?;
    let existing = page.files.iter().find(|file| file.id == file_id).cloned();
    let file = match existing {
        Some(file) => file,
        None => client
            .upload_file(session, BUCKET, file_id, "project.json", Some(folder), owner, bytes)
            .map_err(|error| error.message())?,
    };
    if normalize_folder(&file.folder) != normalize_folder(folder) {
        let _ = client.delete_file(session, BUCKET, &file.id);
        return Err(AccountError::FolderUnsupported.message());
    }
    if file.name != "project.json" || file.size != bytes.len() as u64 {
        let _ = client.delete_file(session, BUCKET, &file.id);
        return Err(format!(
            "le serveur a enregistré {} ({} o) au lieu de project.json ({} o)",
            file.name,
            file.size,
            bytes.len()
        ));
    }
    for old in page.files.iter().chain(std::iter::once(&file)) {
        if old.id != file.id && old.name == "project.json" {
            let _ = client.delete_file(session, BUCKET, &old.id);
        }
    }
    if let Some(info) = &info {
        let _ = save_info(client, session, owner, info);
    }
    Ok(SavedFile { file, info })
}

fn save_info(client: &Client, session: &str, owner: &str, info: &ProjectInfo) -> Result<(), String> {
    let folder = project_information_folder(owner);
    let file_id = project_information_file_id(owner, &info.id);
    let name = format!("{}.json", info.id);
    let bytes = serde_json::to_vec_pretty(info).map_err(|error| error.to_string())?;
    let _ = client.delete_file(session, BUCKET, &file_id);
    let file = client
        .upload_file(session, BUCKET, &file_id, &name, Some(&folder), owner, &bytes)
        .map_err(|error| error.message())?;
    if normalize_folder(&file.folder) != normalize_folder(&folder) {
        let _ = client.delete_file(session, BUCKET, &file_id);
        return Err(AccountError::FolderUnsupported.message());
    }
    Ok(())
}

fn save_account_info(client: &Client, session: &str, user: &User) -> Result<(), String> {
    let folder = information_folder(&user.id);
    let file_id = account_information_file_id(&user.id);
    let bytes = serde_json::to_vec_pretty(&serde_json::json!({
        "id": user.id,
        "email": user.email,
        "name": user.name,
    }))
    .map_err(|error| error.to_string())?;
    let _ = client.delete_file(session, BUCKET, &file_id);
    let file = client
        .upload_file(session, BUCKET, &file_id, "compte.json", Some(&folder), &user.id, &bytes)
        .map_err(|error| error.message())?;
    if normalize_folder(&file.folder) != normalize_folder(&folder) {
        let _ = client.delete_file(session, BUCKET, &file_id);
        return Err(AccountError::FolderUnsupported.message());
    }
    Ok(())
}

fn list_cloud(client: &Client, session: &str, user: &User, send_info: bool) -> Result<CloudList, String> {
    if send_info {
        let _ = save_account_info(client, session, user);
    }
    let files = list_all(client, session, vec![query_starts_with("folder", &format!("{}/", segment(&user.id)))])?;
    let mut project_files = Vec::new();
    let mut info_files = Vec::new();
    for file in files {
        if !file.owned_by(&user.id) {
            continue;
        }
        let folder = normalize_folder(&file.folder);
        if folder.starts_with(&format!("{}/{}/", segment(&user.id), PROJECTS)) {
            project_files.push(file);
        } else if folder.starts_with(&format!("{}/{}/", segment(&user.id), INFORMATIONS)) {
            info_files.push(file);
        }
    }
    let mut active: BTreeMap<String, CloudFile> = BTreeMap::new();
    for file in project_files {
        if file.name != "project.json" {
            continue;
        }
        let Some(id) = project_id_of(&file, &user.id) else { continue };
        match active.get(&id) {
            Some(existing) if existing.updated > file.updated => {}
            _ => {
                active.insert(id, file);
            }
        }
    }
    let mut files: Vec<CloudFile> = active.into_values().collect();
    files.sort_by(|a, b| b.updated.cmp(&a.updated));
    let info_folder = format!("{}/{}/projets", segment(&user.id), INFORMATIONS);
    let mut info = BTreeMap::new();
    for file in info_files.iter().filter(|file| normalize_folder(&file.folder) == info_folder).take(100) {
        if !file.name.ends_with(".json") {
            continue;
        }
        let Ok(bytes) = client.download_file(session, BUCKET, &file.id) else { continue };
        let Ok(parsed) = serde_json::from_slice::<ProjectInfo>(&bytes) else { continue };
        let id = if parsed.id.is_empty() {
            file.name.trim_end_matches(".json").to_string()
        } else {
            parsed.id.clone()
        };
        info.insert(id, parsed);
    }
    let legacy = root_files(client, session, &user.id)?;
    Ok(CloudList { user: user.id.clone(), files, legacy, info })
}

fn root_files(client: &Client, session: &str, user_id: &str) -> Result<Vec<CloudFile>, String> {
    let files = match list_all(client, session, vec![query_equal("folder", &[""])]) {
        Ok(files) => files,
        Err(_) => list_all(client, session, vec![])?,
    };
    let mut legacy: Vec<CloudFile> = files
        .into_iter()
        .filter(|file| file.folder.is_empty() && file.owned_by(user_id) && file.name.ends_with(".json"))
        .collect();
    legacy.sort_by(|a, b| b.updated.cmp(&a.updated));
    Ok(legacy)
}

fn list_all(client: &Client, session: &str, base: Vec<String>) -> Result<Vec<CloudFile>, String> {
    let mut out = Vec::new();
    let mut cursor: Option<String> = None;
    for _ in 0..100 {
        let mut queries = base.clone();
        queries.push(query_limit(PAGE));
        if let Some(cursor) = &cursor {
            queries.push(query_cursor_after(cursor));
        }
        let page = client.files(session, BUCKET, &queries).map_err(|error| error.message())?;
        let count = page.files.len();
        out.extend(page.files);
        if count < PAGE as usize {
            break;
        }
        cursor = out.last().map(|file| file.id.clone());
        if cursor.is_none() {
            break;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use fullapp_account::{Config, Method, Request, Response, Transport};
    use std::sync::{Arc, Mutex};

    const USER: &str = "6b0b830169780930926a";
    const PROJECT: &str = "1f3a9c2d4e5f";

    #[derive(Default)]
    struct FakeCloud {
        files: Mutex<Vec<(CloudFile, Vec<u8>)>>,
        uploads: Mutex<Vec<(String, String)>>,
        deletes: Mutex<Vec<String>>,
    }

    impl FakeCloud {
        fn add(&self, file: CloudFile, bytes: Vec<u8>) {
            self.files.lock().unwrap().push((file, bytes));
        }

        fn list(&self) -> Vec<(CloudFile, Vec<u8>)> {
            self.files.lock().unwrap().clone()
        }

        fn bytes(&self, id: &str) -> Option<Vec<u8>> {
            self.list().into_iter().find(|(file, _)| file.id == id).map(|(_, bytes)| bytes)
        }
    }

    impl Transport for FakeCloud {
        fn send(&self, _config: &Config, request: &Request) -> Result<Response, AccountError> {
            match request.method {
                Method::Get => {
                    let files: Vec<CloudFile> = self.list().into_iter().map(|(file, _)| file).collect();
                    let body = serde_json::json!({ "total": files.len(), "files": files });
                    Ok(Response::json(200, &body.to_string()))
                }
                Method::Delete => {
                    let id = request.path.rsplit('/').next().unwrap_or_default().to_string();
                    self.deletes.lock().unwrap().push(id.clone());
                    self.files.lock().unwrap().retain(|(file, _)| file.id != id);
                    Ok(Response::json(204, ""))
                }
                _ => Ok(Response::json(404, "")),
            }
        }

        fn upload(&self, _config: &Config, _path: &str, fields: Vec<(String, String)>, file: (&str, &str, &[u8]), _session: Option<&str>) -> Result<Response, AccountError> {
            let id = fields.iter().find(|(name, _)| name == "fileId").map(|(_, value)| value.clone()).unwrap_or_default();
            let folder = fields.iter().find(|(name, _)| name == "folder").map(|(_, value)| value.clone()).unwrap_or_default();
            let bytes = file.2.to_vec();
            let stored = CloudFile {
                id: id.clone(),
                name: file.1.to_string(),
                size: bytes.len() as u64,
                folder: if folder.is_empty() { String::new() } else { format!("{folder}/") },
                permissions: vec![format!("read(\"user:{USER}\")")],
                updated: "2026-12-02T12:00:00.000+00:00".into(),
                ..CloudFile::default()
            };
            self.uploads.lock().unwrap().push((folder, id));
            self.files.lock().unwrap().push((stored.clone(), bytes));
            Ok(Response::json(201, &serde_json::to_string(&stored).unwrap()))
        }

        fn download(&self, _config: &Config, path: &str, _session: Option<&str>) -> Result<Vec<u8>, AccountError> {
            let id = path.trim_end_matches("/download").rsplit('/').next().unwrap_or_default();
            self.bytes(id).ok_or(AccountError::Unreachable)
        }
    }

    fn fake() -> (Client, Arc<FakeCloud>) {
        let cloud = Arc::new(FakeCloud::default());
        let config = Config { endpoint: "https://example.test/v1".into(), project: "project".into(), recovery_url: String::new() };
        (Client::with_transport(config, cloud.clone()), cloud)
    }

    #[test]
    fn a_project_has_its_own_folder() {
        assert_eq!(project_folder(USER, PROJECT), format!("{USER}/projets/{PROJECT}"));
        assert_eq!(project_folder_query(USER, PROJECT), format!("{USER}/projets/{PROJECT}/"));
        assert_eq!(information_folder(USER), format!("{USER}/informations"));
        assert_eq!(project_information_folder(USER), format!("{USER}/informations/projets"));
    }

    #[test]
    fn a_folder_gives_its_project_back() {
        let file = CloudFile {
            folder: format!("{USER}/projets/{PROJECT}/"),
            ..CloudFile::default()
        };
        assert_eq!(project_id_of(&file, USER).as_deref(), Some(PROJECT));
        assert_eq!(project_id_of(&file, "another-user"), None);
    }

    #[test]
    fn a_project_file_id_is_stable_and_appwrite_safe() {
        let first = project_file_id(USER, PROJECT, "abc");
        assert_eq!(first, project_file_id(USER, PROJECT, "abc"));
        assert_ne!(first, project_file_id(USER, PROJECT, "abcd"));
        assert_ne!(first, project_file_id(USER, "2f3a9c2d4e5f", "abc"));
        assert!(first.starts_with('p'));
        assert!(first.len() <= 36);
        assert!(first.chars().all(|c| c.is_ascii_alphanumeric()));
        let info = project_information_file_id(USER, PROJECT);
        assert!(info.starts_with('i'));
        assert!(info.len() <= 36);
        assert!(info.chars().all(|c| c.is_ascii_alphanumeric()));
    }

    #[test]
    fn information_files_live_beside_projects() {
        let id = account_information_file_id(USER);
        assert!(id.starts_with('i'));
        assert!(id.len() <= 36);
        assert_eq!(normalize_folder(&format!("/{USER}/informations/")), format!("{USER}/informations"));
    }

    #[test]
    fn the_old_root_key_is_still_stable() {
        let path = Path::new("/tmp/projects/Travel App.json");
        assert_eq!(legacy_key_for(path), legacy_key_for(path));
        assert!(legacy_key_for(path).starts_with('p'));
        assert_eq!(legacy_key_for(path).len(), 17);
        assert_ne!(legacy_key_for(path), legacy_key_for(Path::new("/tmp/projects/Shop.json")));
    }

    #[test]
    fn a_legacy_project_gets_a_stable_id() {
        assert!(valid_project_id(&legacy_project_id("p123")));
        assert_eq!(legacy_project_id("p123"), legacy_project_id("p123"));
        assert_ne!(legacy_project_id("p123"), legacy_project_id("p456"));
        assert!(!valid_project_id(""));
        assert!(!valid_project_id("p123"));
    }

    #[test]
    fn a_project_name_comes_from_its_information_file() {
        let mut cloud = Cloud::default();
        cloud.info.insert(PROJECT.to_string(), ProjectInfo { id: PROJECT.to_string(), name: "Mon App".into(), ..ProjectInfo::default() });
        let file = CloudFile { folder: format!("{USER}/projets/{PROJECT}/"), ..CloudFile::default() };
        assert_eq!(cloud.project_name(USER, &file), "Mon App");
        let unknown = CloudFile { folder: format!("{USER}/projets/2f3a9c2d4e5f/"), ..CloudFile::default() };
        assert_eq!(cloud.project_name(USER, &unknown), "2f3a9c2d4e5f");
    }

    #[test]
    fn an_old_root_backup_moves_into_the_user_folder() {
        let (client, cloud) = fake();
        let project = crate::core::model::project_from_template("Travel App", "Old App");
        let bytes = project_to_json(&project).into_bytes();
        let legacy = CloudFile {
            id: "pold".into(),
            name: "Old App.json".into(),
            size: bytes.len() as u64,
            folder: String::new(),
            permissions: vec![format!("read(\"user:{USER}\")")],
            updated: "2026-12-01T10:00:00.000+00:00".into(),
            ..CloudFile::default()
        };
        cloud.add(legacy.clone(), bytes);
        let local = tempfile::tempdir().unwrap();
        let local_path = local.path().join("Old App.json");
        std::fs::write(&local_path, project_to_json(&project)).unwrap();
        let report = migrate_legacy(&client, "session", USER, std::slice::from_ref(&legacy), Some(local.path())).unwrap();
        assert_eq!(report.migrated, 1, "{report:?}");
        assert_eq!(report.linked, 1, "{report:?}");
        assert!(cloud.bytes("pold").is_none());
        let stored = cloud.list();
        let (project_file, project_bytes) = stored
            .iter()
            .find(|(file, _)| file.name == "project.json")
            .expect("project file");
        let project_id = project_id_of(project_file, USER).expect("project folder");
        assert_eq!(normalize_folder(&project_file.folder), format!("{USER}/projets/{project_id}"));
        assert!(project_file.permissions.iter().any(|permission| permission.contains(&format!("user:{USER}"))));
        let information = stored
            .iter()
            .find(|(file, _)| file.folder.starts_with(&format!("{USER}/informations/projets")) && file.name.ends_with(".json"))
            .expect("project information");
        assert!(information.0.name.starts_with(&project_id));
        let parsed = project_from_json(&String::from_utf8_lossy(project_bytes)).unwrap();
        assert!(crate::core::project_setting::cloud_backup::is_valid(
            &crate::core::project_setting::cloud_backup::get(&parsed)
        ));
        let linked = project_from_json(&std::fs::read_to_string(&local_path).unwrap()).unwrap();
        assert_eq!(crate::core::project_setting::cloud_backup::get(&linked), project_id);
    }
}