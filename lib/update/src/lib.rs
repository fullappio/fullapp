//! Mises à jour de FullApp : le manifeste publié sur Cloudflare, la comparaison de
//! versions, le téléchargement vérifié et le remplacement de l'application sur macOS.
//!
//! Le manifeste `latest.json` décrit la dernière version publiée et, par plateforme,
//! l'archive à télécharger avec son empreinte SHA-256 :
//!
//! ```json
//! {
//!   "version": "0.0.2",
//!   "released": "2026-12-01",
//!   "notes": "Le menu utilisateur du tableau de bord s'ouvre.",
//!   "macos": { "url": "https://github.com/Mabzadev/fullapp/releases/download/v0.0.2/FullApp-0.0.2-mac.zip", "sha256": "…", "size": 150000000 },
//!   "linux": { "url": "…", "sha256": "…", "size": 0 },
//!   "windows": { "url": "…", "sha256": "…", "size": 0 }
//! }
//! ```
//!
//! Rien ici ne dessine : le tableau de bord lance [`check`], [`download`] et
//! [`apply_macos`] hors du fil de l'interface et affiche l'état.

use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::cmp::Ordering;
use std::path::{Path, PathBuf};

/// Le manifeste publié par la chaîne de livraison (Cloudflare, domaine).
pub const MANIFEST_URL: &str = "https://updates.fullapp.dev/latest.json";
/// Le même manifeste sur le Worker Cloudflare, quand le domaine n'est pas encore attaché.
pub const FALLBACK_URL: &str = "https://fullapp-updates.mbza.workers.dev/latest.json";
/// Remplace l'adresse du manifeste (tests, préproduction).
pub const URL_VAR: &str = "FULLAPP_UPDATE_URL";
/// Coupe toute vérification de mise à jour.
pub const DISABLE_VAR: &str = "FULLAPP_UPDATE_DISABLE";
/// Le nom du paquet macOS produit par la chaîne de livraison.
pub const BUNDLE_NAME: &str = "FullApp.app";

/// Où lire le manifeste : `FULLAPP_UPDATE_URL`, sinon [`MANIFEST_URL`].
pub fn manifest_url() -> String {
    std::env::var(URL_VAR)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| MANIFEST_URL.to_string())
}

/// Les adresses essayées dans l'ordre : l'adresse choisie puis le Worker Cloudflare.
pub fn endpoints() -> Vec<String> {
    let primary = manifest_url();
    if primary == MANIFEST_URL {
        vec![primary, FALLBACK_URL.to_string()]
    } else {
        vec![primary]
    }
}

/// Lit le premier manifeste qui répond (voir [`endpoints`]).
pub fn check_available() -> Result<Option<Release>, String> {
    let mut last = String::new();
    for url in endpoints() {
        match check(&url) {
            Ok(Some(release)) => return Ok(Some(release)),
            Ok(None) => last = format!("aucun manifeste publié ({url})"),
            Err(error) => last = error,
        }
    }
    Err(last)
}

/// La version de travail ne se met jamais à jour vers la version publiée.
pub const DEV: bool = option_env!("FULLAPP_DEV").is_some();

/// Vrai quand l'utilisateur (ou un banc) a coupé les mises à jour, ou en version de travail.
pub fn disabled() -> bool {
    DEV || std::env::var_os(DISABLE_VAR).is_some()
}

/// L'archive d'une plateforme dans le manifeste.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct Asset {
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub sha256: String,
    #[serde(default)]
    pub size: u64,
}

/// La dernière version publiée.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct Release {
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub released: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub macos: Option<Asset>,
    #[serde(default)]
    pub linux: Option<Asset>,
    #[serde(default)]
    pub windows: Option<Asset>,
}

impl Release {
    pub fn parse(text: &str) -> Result<Release, String> {
        serde_json::from_str(text).map_err(|error| format!("manifeste de mise à jour illisible : {error}"))
    }

    /// L'archive de la plateforme courante, si elle est publiée.
    pub fn asset(&self) -> Option<&Asset> {
        let candidate = if cfg!(target_os = "macos") {
            self.macos.as_ref()
        } else if cfg!(target_os = "windows") {
            self.windows.as_ref()
        } else {
            self.linux.as_ref()
        };
        candidate.filter(|asset| !asset.url.trim().is_empty())
    }

    /// Vrai quand cette version est plus récente que `current`.
    pub fn newer_than(&self, current: &str) -> bool {
        compare_versions(&self.version, current) == Ordering::Greater
    }
}

/// Compare deux versions `majeure.mineure.correctif` (un `v` initial et un suffixe
/// de pré-version sont acceptés : `0.1.0-beta` précède `0.1.0`).
pub fn compare_versions(a: &str, b: &str) -> Ordering {
    let split = |text: &str| {
        let text = text.trim().trim_start_matches(['v', 'V']);
        let (numbers, suffix) = match text.split_once(['-', '+']) {
            Some((numbers, suffix)) => (numbers, suffix),
            None => (text, ""),
        };
        let parts: Vec<u64> = numbers.split('.').map(|part| part.trim().parse().unwrap_or(0)).collect();
        (parts, suffix.to_string())
    };
    let (a_parts, a_suffix) = split(a);
    let (b_parts, b_suffix) = split(b);
    for index in 0..a_parts.len().max(b_parts.len()) {
        let left = a_parts.get(index).copied().unwrap_or(0);
        let right = b_parts.get(index).copied().unwrap_or(0);
        match left.cmp(&right) {
            Ordering::Equal => {}
            other => return other,
        }
    }
    match (a_suffix.is_empty(), b_suffix.is_empty()) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        (false, false) => a_suffix.cmp(&b_suffix),
    }
}

fn http(timeout: std::time::Duration) -> reqwest::blocking::Client {
    reqwest::blocking::Client::builder()
        .timeout(timeout)
        .connect_timeout(std::time::Duration::from_secs(10))
        .user_agent(format!("FullApp/{}", env!("CARGO_PKG_VERSION")))
        .build()
        .unwrap_or_else(|_| reqwest::blocking::Client::new())
}

/// Lit le manifeste. `Ok(None)` quand le serveur n'en publie pas encore (`404`).
pub fn check(url: &str) -> Result<Option<Release>, String> {
    let response = http(std::time::Duration::from_secs(15))
        .get(url)
        .header("Accept", "application/json")
        .send()
        .map_err(|error| format!("serveur de mises à jour injoignable : {error}"))?;
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(None);
    }
    if !response.status().is_success() {
        return Err(format!("serveur de mises à jour : HTTP {}", response.status()));
    }
    let text = response.text().map_err(|error| format!("manifeste de mise à jour illisible : {error}"))?;
    Release::parse(&text).map(Some)
}

/// Une version téléchargée, vérifiée et décompressée, prête à remplacer l'app.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Staged {
    pub version: String,
    pub archive: PathBuf,
    /// Le paquet `FullApp.app` décompressé (macOS).
    pub bundle: Option<PathBuf>,
}

fn sha256(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Télécharge l'archive de `release`, vérifie son empreinte et la décompresse dans `dir`.
pub fn download(release: &Release, dir: &Path) -> Result<Staged, String> {
    let asset = release.asset().ok_or_else(|| "aucun paquet pour cette plateforme".to_string())?;
    std::fs::create_dir_all(dir).map_err(|error| format!("dossier de mise à jour : {error}"))?;
    let response = http(std::time::Duration::from_secs(600))
        .get(&asset.url)
        .send()
        .map_err(|error| format!("téléchargement impossible : {error}"))?;
    if !response.status().is_success() {
        return Err(format!("téléchargement : HTTP {}", response.status()));
    }
    let bytes = response.bytes().map_err(|error| format!("téléchargement interrompu : {error}"))?;
    let expected = asset.sha256.trim().trim_start_matches("sha256:");
    if !expected.is_empty() && !expected.eq_ignore_ascii_case(&sha256(bytes.as_ref())) {
        return Err("l'archive téléchargée ne correspond pas à son empreinte".into());
    }
    let version = release.version.trim().to_string();
    let archive = dir.join(format!("FullApp-{version}.zip"));
    std::fs::write(&archive, &bytes).map_err(|error| format!("écriture de l'archive : {error}"))?;
    let folder = dir.join(if version.is_empty() { "latest" } else { version.as_str() });
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).map_err(|error| format!("dossier de mise à jour : {error}"))?;
    let bundle = extract(&archive, &folder)?;
    Ok(Staged { version, archive, bundle })
}

fn extract(archive: &Path, folder: &Path) -> Result<Option<PathBuf>, String> {
    let file = std::fs::File::open(archive).map_err(|error| format!("archive illisible : {error}"))?;
    let mut zip = zip::ZipArchive::new(file).map_err(|error| format!("archive invalide : {error}"))?;
    let mut bundle = None;
    for index in 0..zip.len() {
        let mut entry = zip.by_index(index).map_err(|error| format!("archive invalide : {error}"))?;
        let Some(name) = entry.enclosed_name() else { continue };
        let target = folder.join(&name);
        if entry.is_dir() {
            std::fs::create_dir_all(&target).map_err(|error| format!("décompression : {error}"))?;
            continue;
        }
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|error| format!("décompression : {error}"))?;
        }
        let mut output = std::fs::File::create(&target).map_err(|error| format!("décompression : {error}"))?;
        std::io::copy(&mut entry, &mut output).map_err(|error| format!("décompression : {error}"))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let executable = name.to_string_lossy().contains(".app/Contents/MacOS/") || name.to_string_lossy().contains(".app/Contents/Frameworks/");
            let mode = if executable { 0o755 } else { 0o644 };
            let _ = std::fs::set_permissions(&target, std::fs::Permissions::from_mode(mode));
        }
        if bundle.is_none() {
            let text = name.to_string_lossy();
            if let Some(index) = text.find(".app/") {
                bundle = Some(folder.join(&text[..index + 4]));
            } else if text.ends_with(".app") {
                bundle = Some(target);
            }
        }
    }
    Ok(bundle)
}

/// Le paquet `.app` dont tourne ce binaire, quand on est bien dans une application empaquetée.
pub fn current_bundle() -> Option<PathBuf> {
    let executable = std::env::current_exe().ok()?;
    let macos = executable.parent()?;
    if macos.file_name()? != "MacOS" {
        return None;
    }
    let contents = macos.parent()?;
    if contents.file_name()? != "Contents" {
        return None;
    }
    Some(contents.parent()?.to_path_buf())
}

/// Le script qui attend la fin de l'instance courante, remplace le paquet et relance.
pub fn installer_script(pid: u32, target: &Path, staged: &Path, log: &Path) -> String {
    format!(
        "#!/bin/sh\n\
         # FullApp: remplace le paquet une fois l'application fermée, puis la relance.\n\
         exec >>'{log}' 2>&1\n\
         while kill -0 {pid} 2>/dev/null; do sleep 0.2; done\n\
         rm -rf '{target}'\n\
         cp -R '{staged}' '{target}'\n\
         open '{target}'\n",
        log = log.display(),
        pid = pid,
        target = target.display(),
        staged = staged.display(),
    )
}

/// Remplace l'application sur macOS et la relance. L'application doit se fermer juste
/// après : le script attend son processus.
pub fn apply_macos(staged: &Staged, log: &Path) -> Result<(), String> {
    let target = current_bundle().ok_or_else(|| "FullApp ne tourne pas depuis une application (.app)".to_string())?;
    let new = staged.bundle.as_ref().ok_or_else(|| "l'archive ne contient pas d'application .app".to_string())?;
    let script = staged.archive.with_extension("sh");
    let text = installer_script(std::process::id(), &target, new, log);
    std::fs::write(&script, text).map_err(|error| format!("script d'installation : {error}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755));
    }
    std::process::Command::new("/bin/sh")
        .arg(&script)
        .stdin(std::process::Stdio::null())
        .spawn()
        .map_err(|error| format!("lancement du script d'installation : {error}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const MANIFEST: &str = r#"{
        "version": "0.0.2",
        "released": "2026-12-01",
        "notes": "Le menu utilisateur s'ouvre.",
        "macos": { "url": "https://example.test/FullApp-0.0.2-mac.zip", "sha256": "abc", "size": 10 },
        "linux": { "url": "https://example.test/FullApp-0.0.2-linux.tar.gz", "sha256": "def", "size": 11 }
    }"#;

    #[test]
    fn the_manifest_reads_and_compares_versions() {
        let release = Release::parse(MANIFEST).unwrap();
        assert_eq!(release.version, "0.0.2");
        assert!(release.newer_than("0.0.1"));
        assert!(!release.newer_than("0.0.2"));
        assert!(!release.newer_than("0.0.3"));
        assert!(release.asset().is_some());
        assert!(release.asset().unwrap().url.contains("0.0.2"));
    }

    #[test]
    fn versions_compare_numerically_with_prereleases_and_prefixes() {
        assert_eq!(compare_versions("0.0.1", "0.0.1"), Ordering::Equal);
        assert_eq!(compare_versions("v0.0.1", "0.0.1"), Ordering::Equal);
        assert_eq!(compare_versions("0.0.10", "0.0.9"), Ordering::Greater);
        assert_eq!(compare_versions("0.10.0", "0.9.9"), Ordering::Greater);
        assert_eq!(compare_versions("1.0.0", "0.99.99"), Ordering::Greater);
        assert_eq!(compare_versions("0.1.0-beta", "0.1.0"), Ordering::Less);
        assert_eq!(compare_versions("0.1.0", "0.1.0-beta"), Ordering::Greater);
        assert_eq!(compare_versions("0.0.2", "0.0.1"), Ordering::Greater);
    }

    #[test]
    fn the_manifest_url_follows_the_environment() {
        let previous = std::env::var(URL_VAR).ok();
        std::env::set_var(URL_VAR, " https://staging.test/latest.json ");
        assert_eq!(manifest_url(), "https://staging.test/latest.json");
        std::env::remove_var(URL_VAR);
        assert_eq!(manifest_url(), MANIFEST_URL);
        if let Some(previous) = previous {
            std::env::set_var(URL_VAR, previous);
        }
    }

    #[test]
    fn the_installer_waits_for_the_running_process_then_replaces_and_opens() {
        let script = installer_script(4242, Path::new("/Applications/FullApp.app"), Path::new("/tmp/new/FullApp.app"), Path::new("/tmp/fullapp-update.log"));
        assert!(script.contains("while kill -0 4242"), "{script}");
        assert!(script.contains("rm -rf '/Applications/FullApp.app'"), "{script}");
        assert!(script.contains("cp -R '/tmp/new/FullApp.app' '/Applications/FullApp.app'"), "{script}");
        assert!(script.contains("open '/Applications/FullApp.app'"), "{script}");
        assert!(script.starts_with("#!/bin/sh"), "{script}");
    }

    #[test]
    fn a_zip_with_an_application_is_staged() {
        let dir = tempfile::tempdir().unwrap();
        let archive = dir.path().join("FullApp-0.0.2.zip");
        {
            let file = std::fs::File::create(&archive).unwrap();
            let mut zip = zip::ZipWriter::new(file);
            let options: zip::write::SimpleFileOptions = zip::write::SimpleFileOptions::default();
            zip.add_directory("FullApp.app/Contents/MacOS/", options).unwrap();
            zip.start_file("FullApp.app/Contents/MacOS/fullapp", options).unwrap();
            use std::io::Write;
            zip.write_all(b"#!/bin/sh\n").unwrap();
            zip.finish().unwrap();
        }
        let bundle = extract(&archive, &dir.path().join("out")).unwrap().expect("bundle");
        assert!(bundle.ends_with("FullApp.app"));
        assert!(bundle.join("Contents/MacOS/fullapp").is_file());
    }
}