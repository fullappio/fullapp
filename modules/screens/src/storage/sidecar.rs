//! FullApp's Screens sidecar. The AppScreen wire format is kept at the import/export boundary.
use super::{data_url, decode_url, parse_projects};
use crate::model::Project;
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, io, path::Path};

const VERSION: u32 = 1;
const FILE_NAME: &str = "screens.json";
const DEFAULT_TAB: &str = "Background";

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Document {
    version: u32,
    pub project: Project,
    #[serde(default)]
    pub tab: String,
    #[serde(default = "default_zoom")]
    pub zoom: f32,
    #[serde(default)]
    assets: BTreeMap<String, String>,
}

fn default_zoom() -> f32 {
    1.
}

impl Default for Document {
    fn default() -> Self {
        Self {
            version: VERSION,
            project: Project::default(),
            tab: DEFAULT_TAB.into(),
            zoom: default_zoom(),
            assets: BTreeMap::new(),
        }
    }
}

pub fn load_document(dir: &Path) -> Result<Option<Document>> {
    let path = dir.join(FILE_NAME);
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error).with_context(|| format!("Reading {}", path.display())),
    };
    parse_document(dir, &bytes)
        .map(Some)
        .with_context(|| format!("Reading {}", path.display()))
}

fn parse_document(dir: &Path, bytes: &[u8]) -> Result<Document> {
    let raw: serde_json::Value = serde_json::from_slice(bytes).context("Invalid Screens JSON")?;
    if raw.get("project").is_none() {
        let selected = raw
            .get("selected")
            .and_then(serde_json::Value::as_u64)
            .and_then(|index| usize::try_from(index).ok())
            .unwrap_or_default();
        let mut projects = parse_projects(bytes)?;
        let index = selected.min(projects.len() - 1);
        let tab = raw
            .get("settings")
            .and_then(|settings| settings.get("tab"))
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned)
            .unwrap_or_else(|| DEFAULT_TAB.into());
        return Ok(Document {
            project: projects.remove(index),
            tab,
            ..Document::default()
        });
    }

    let mut document: Document = serde_json::from_value(raw)?;
    ensure!(
        document.version == VERSION,
        "Unsupported Screens version {}",
        document.version
    );
    let assets = std::mem::take(&mut document.assets);
    let mut decoded = BTreeMap::<String, String>::new();
    let mut asset_dir = None;
    visit_sources(&mut document.project, |src| {
        if src.is_empty() {
            return Ok(());
        }
        let mime = assets
            .get(src)
            .with_context(|| format!("Undeclared Screens asset {src}"))?;
        if let Some(data) = decoded.get(src) {
            *src = data.clone();
            return Ok(());
        }
        let name = src
            .strip_prefix("assets/")
            .context("Invalid Screens asset path")?;
        ensure!(
            !name.is_empty()
                && name != "."
                && name != ".."
                && name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-'),
            "Invalid Screens asset path {src}"
        );
        if asset_dir.is_none() {
            let expected = dir.canonicalize()?.join("assets");
            ensure!(
                expected.canonicalize()? == expected,
                "Screens assets directory is a symlink"
            );
            asset_dir = Some(expected);
        }
        let expected_dir = asset_dir.as_ref().unwrap();
        let path = expected_dir
            .join(name)
            .canonicalize()
            .with_context(|| format!("Resolving Screens asset {src}"))?;
        ensure!(
            path.parent() == Some(expected_dir.as_path()),
            "Screens asset escapes its folder"
        );
        let bytes = fs::read(path).with_context(|| format!("Reading Screens asset {src}"))?;
        let data = data_url(&bytes, mime);
        decoded.insert(std::mem::replace(src, data.clone()), data);
        Ok(())
    })?;
    document.project.normalize();
    document.zoom = document.zoom.clamp(0.25, 3.);
    if document.tab.is_empty() {
        document.tab = DEFAULT_TAB.into();
    }
    Ok(document)
}

pub fn save_document(dir: &Path, document: &Document) -> Result<()> {
    let mut saved = document.clone();
    let assets = &mut saved.assets;
    assets.clear();
    visit_sources(&mut saved.project, |src| {
        if src.is_empty() {
            return Ok(());
        }
        let (prefix, _) = src
            .split_once(',')
            .context("Invalid embedded Screens asset")?;
        let mime = prefix
            .strip_prefix("data:")
            .and_then(|prefix| prefix.strip_suffix(";base64"))
            .context("Invalid embedded Screens asset MIME type")?;
        let bytes = decode_url(src)?;
        let extension = match mime {
            "image/png" => "png",
            "image/svg+xml" => "svg",
            "image/jpeg" => "jpg",
            "image/webp" => "webp",
            "image/gif" => "gif",
            "image/bmp" => "bmp",
            "image/tiff" => "tiff",
            _ => "bin",
        };
        // A later save can write new assets before publishing its manifest. Names already
        // referenced by the previous manifest continue to identify the same body.
        let mut digest = Sha256::new();
        digest.update(mime.as_bytes());
        digest.update([0]);
        digest.update(&bytes);
        let relative = format!("assets/{:x}.{extension}", digest.finalize());
        let path = dir.join(&relative);
        if !assets.contains_key(&relative) && !path.is_file() {
            super::atomic_write(&path, &bytes)
                .with_context(|| format!("Saving Screens asset {}", path.display()))?;
        }
        assets.insert(relative.clone(), mime.to_owned());
        *src = relative;
        Ok(())
    })?;
    super::atomic_write(&dir.join(FILE_NAME), &serde_json::to_vec_pretty(&saved)?)?;
    Ok(())
}

fn visit_sources(
    project: &mut Project,
    mut visit: impl FnMut(&mut String) -> Result<()>,
) -> Result<()> {
    for screen in &mut project.screenshots {
        for asset in screen.localized_images.values_mut() {
            visit(&mut asset.src)?;
        }
        if let Some(src) = &mut screen.background.image_src {
            visit(src)?;
        }
        for element in &mut screen.elements {
            if let Some(src) = &mut element.src {
                visit(src)?;
            }
        }
    }
    if let Some(src) = &mut project.defaults.background.image_src {
        visit(src)?;
    }
    for element in &mut project.defaults.elements {
        if let Some(src) = &mut element.src {
            visit(src)?;
        }
    }
    Ok(())
}

pub(crate) fn legacy_project(path: &Path) -> Result<Option<Project>> {
    let bytes = fs::read(path)?;
    let raw: serde_json::Value = serde_json::from_slice(&bytes)?;
    if raw.get("screenshots").is_none() && raw.get("projects").is_none() {
        return Ok(None);
    }
    Ok(Some(parse_document(Path::new("."), &bytes)?.project))
}
