//! L'identité cloud d'un projet : un identifiant court, stable d'un appareil à
//! l'autre, qui nomme son dossier dans les sauvegardes.

use crate::core::model::Project;
use crate::core::project_setting::Key;
use ring::rand::SecureRandom;
use sha2::{Digest, Sha256};
use std::sync::atomic::{AtomicU64, Ordering};

/// La clé du projet dans le stockage cloud, gardée dans ses réglages pour
/// survivre aux clients qui ne connaissent pas encore ce champ.
pub const ID: Key = Key::new("cloud.id", "");

/// Toutes les clés de réglages propres au cloud, à ne pas exporter.
pub const PREFIX: &str = "cloud.";

static FALLBACK: AtomicU64 = AtomicU64::new(0);

/// Un identifiant de projet : 12 caractères hexadécimaux, assez courts pour
/// tenir dans un `fileId` Appwrite à côté de l'identifiant utilisateur.
pub fn new_id() -> String {
    let mut bytes = [0u8; 6];
    if ring::rand::SystemRandom::new().fill(&mut bytes).is_ok() {
        return hex(&bytes);
    }
    let mut hash = Sha256::new();
    hash.update(std::process::id().to_le_bytes());
    hash.update(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
            .to_le_bytes(),
    );
    hash.update(FALLBACK.fetch_add(1, Ordering::Relaxed).to_le_bytes());
    hex(&hash.finalize()[..6])
}

/// Pose un identifiant si le projet n'en a pas. Rend `true` quand il vient
/// d'être créé (l'appelant doit alors réécrire le projet).
pub fn ensure(project: &mut Project) -> bool {
    if is_valid(ID.str(project)) {
        return false;
    }
    ID.set(project, new_id());
    true
}

/// Vrai pour un identifiant de projet cloud : 12 caractères hexadécimaux.
pub fn is_valid(id: &str) -> bool {
    id.len() == 12 && id.chars().all(|c| c.is_ascii_hexdigit())
}

/// L'identifiant cloud du projet, ou une chaîne vide s'il n'en a pas encore.
pub fn get(project: &Project) -> String {
    ID.get(project)
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::model::project_from_template;

    #[test]
    fn a_project_without_a_cloud_id_gets_one_once() {
        let mut project = project_from_template("Travel App", "My App");
        assert!(ID.is_blank(&project));
        assert!(ensure(&mut project));
        let id = get(&project);
        assert_eq!(id.len(), 12);
        assert!(id.chars().all(|c| c.is_ascii_hexdigit()));
        assert!(!ensure(&mut project));
        assert_eq!(get(&project), id);
    }

    #[test]
    fn two_projects_do_not_share_an_id() {
        let mut first = project_from_template("Travel App", "One");
        let mut second = project_from_template("Travel App", "Two");
        assert!(ensure(&mut first));
        assert!(ensure(&mut second));
        assert_ne!(get(&first), get(&second));
    }
}