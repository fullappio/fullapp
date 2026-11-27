use crate::model::*;
use anyhow::{Context, Result, bail, ensure};
use base64::Engine;
use serde_json::Value;
use std::path::{Path, PathBuf};

pub fn data_dir() -> PathBuf {
    fullapp_store::preference::preferences_directory()
        .map(|parent| parent.join("Screen"))
        .unwrap_or_else(legacy_directory)
}

pub(crate) fn legacy_directory() -> PathBuf {
    std::env::var_os("APPSCREEN_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            directories::ProjectDirs::from("com", "yuzu", "appscreen")
                .expect("No application data directory")
                .data_local_dir()
                .to_path_buf()
        })
}
pub(crate) use fullapp_store::atomic_write;

mod sidecar;
pub(crate) use sidecar::legacy_project;
pub use sidecar::{Document, load_document, save_document};

pub(crate) fn load_settings() -> Result<Settings> {
    if let Some(settings) = fullapp_store::preference::read_preferences("screen")? {
        return Ok(settings);
    }
    let dir = legacy_directory();
    match std::fs::read(dir.join("settings.json")) {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            let raw: Value = serde_json::from_slice(&std::fs::read(dir.join("workspace.json"))?)?;
            Ok(serde_json::from_value(raw["settings"].clone())?)
        }
        Err(error) => Err(error.into()),
    }
}

pub(crate) fn save_settings(settings: &Settings) -> Result<()> {
    fullapp_store::preference::write_preferences("screen", settings)?;
    Ok(())
}

pub fn data_url(bytes: &[u8], mime: &str) -> String {
    format!(
        "data:{mime};base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    )
}
pub fn decode_url(src: &str) -> Result<Vec<u8>> {
    let (prefix, data) = src
        .split_once(',')
        .context("Expected an embedded data URL")?;
    ensure!(
        prefix.starts_with("data:") && prefix.ends_with(";base64"),
        "Only embedded base64 assets are supported"
    );
    Ok(base64::engine::general_purpose::STANDARD.decode(data)?)
}
pub fn read_asset(path: &Path) -> Result<Asset> {
    let bytes = std::fs::read(path).with_context(|| format!("Cannot read {}", path.display()))?;
    ensure!(bytes.len() <= 100 * 1024 * 1024, "Image exceeds 100 MB");
    let name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("svg"))
    {
        resvg::usvg::Tree::from_data(&bytes, &resvg::usvg::Options::default())
            .context("Invalid SVG")?;
        return Ok(Asset {
            name,
            src: data_url(&bytes, "image/svg+xml"),
        });
    }
    let image = decode_image(&bytes)?;
    ensure!(
        image.width() <= 16384 && image.height() <= 16384,
        "Image dimensions exceed 16384 pixels"
    );
    // Normalize every input format and orientation into a portable PNG.
    let mut png = std::io::Cursor::new(Vec::new());
    image.write_to(&mut png, image::ImageFormat::Png)?;
    Ok(Asset {
        name,
        src: data_url(png.get_ref(), "image/png"),
    })
}
pub fn decode_image(bytes: &[u8]) -> Result<image::DynamicImage> {
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(16384);
    limits.max_image_height = Some(16384);
    limits.max_alloc = Some(512 * 1024 * 1024);
    reader.limits(limits);
    let orientation = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()?
        .into_decoder()
        .ok()
        .and_then(|mut d| {
            use image::ImageDecoder;
            d.orientation().ok()
        });
    let mut decoded = reader.decode()?;
    if let Some(o) = orientation {
        decoded.apply_orientation(o)
    }
    Ok(decoded)
}
pub fn export_projects(path: &Path, projects: &[Project]) -> Result<()> {
    atomic_write(
        path,
        &serde_json::to_vec_pretty(&serde_json::json!({"version":3,"projects":projects}))?,
    )?;
    Ok(())
}
pub fn import_projects(path: &Path) -> Result<Vec<Project>> {
    parse_projects(&std::fs::read(path)?)
}
pub fn parse_projects(bytes: &[u8]) -> Result<Vec<Project>> {
    let raw: Value = serde_json::from_slice(bytes).context("Invalid project JSON")?;
    if let Some(version) = raw.get("version").and_then(Value::as_u64) {
        ensure!(version <= 3, "Unsupported backup version {version}")
    }
    let records = if let Some(p) = raw.get("projects") {
        p.as_array().context("projects must be an array")?.clone()
    } else if raw.get("screenshots").is_some() {
        vec![raw.clone()]
    } else {
        bail!("Expected a native project or a browser JSON backup")
    };
    let mut out = Vec::new();
    for mut v in records {
        ensure!(v.is_object(), "Invalid project record");
        // IndexedDB backups keep project names in the meta store.
        if v.get("name").is_none()
            && let Some(meta) = raw.get("meta").and_then(Value::as_array)
        {
            for record in meta {
                if let Some(items) = record
                    .get("projects")
                    .or_else(|| record.get("value"))
                    .and_then(Value::as_array)
                    && let Some(m) = items.iter().find(|m| m.get("id") == v.get("id"))
                    && let Some(name) = m.get("name")
                {
                    v["name"] = name.clone()
                }
            }
        }
        let old_version = v.get("formatVersion").and_then(Value::as_u64).unwrap_or(1);
        if let Some(screens) = v.get_mut("screenshots").and_then(Value::as_array_mut) {
            for s in screens {
                ensure!(s.is_object(), "Invalid screenshot record");
                if s.get("localizedImages")
                    .and_then(Value::as_object)
                    .is_none_or(|m| m.is_empty())
                    && let Some(src) = s
                        .get("src")
                        .and_then(Value::as_str)
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned)
                {
                    s["localizedImages"] = serde_json::json!({"en":{"src":src,"name":s.get("name").and_then(Value::as_str).unwrap_or("Screenshot")}})
                }
                for kind in ["background", "screenshot", "text"] {
                    if s.get(kind).is_none_or(Value::is_null) {
                        s[kind] = v_default(kind)
                    }
                }
                if old_version < 2 && s["screenshot"]["use3D"] == true {
                    let scale = s["screenshot"]["scale"].as_f64().unwrap_or(70.) / 100.;
                    if scale < 0.98 {
                        for (axis, factor) in [("x", 2. / 0.9), ("y", 3. / 2.)] {
                            let pos = s["screenshot"][axis].as_f64().unwrap_or(50.);
                            s["screenshot"][axis] =
                                serde_json::json!(50. + (pos - 50.) * factor / (1. - scale))
                        }
                    }
                }
            }
        }
        let mut project: Project = serde_json::from_value(v).context("Invalid project data")?;
        project.normalize();
        project.regenerate_ids();
        for s in &mut project.screenshots {
            for e in &mut s.elements {
                if e.kind == "icon" && e.src.is_none() {
                    e.src = Some(crate::services::fetch_icon(&e.icon_name).with_context(|| {
                        format!("Could not restore legacy icon {}", e.icon_name)
                    })?);
                }
            }
            for a in s.localized_images.values() {
                decode_url(&a.src).context("Backup contains an invalid screenshot asset")?;
            }
        }
        out.push(project);
    }
    ensure!(!out.is_empty(), "Backup has no projects");
    Ok(out)
}
fn v_default(kind: &str) -> Value {
    match kind {
        "background" => serde_json::to_value(Background::default()).unwrap(),
        "screenshot" => serde_json::to_value(Device::default()).unwrap(),
        _ => serde_json::to_value(Text::default()).unwrap(),
    }
}
pub fn safe_name(s: &str) -> String {
    let n: String = s
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .take(100)
        .collect();
    if n.trim_matches('_').is_empty() {
        "screenshot".into()
    } else {
        n
    }
}

/// The original importer labels wide screenshots as iPad and other images as iPhone.
pub fn asset_device_type(asset: &Asset) -> String {
    let dimensions = decode_url(&asset.src).ok().and_then(|bytes| {
        if asset.src.starts_with("data:image/svg+xml") {
            resvg::usvg::Tree::from_data(&bytes, &resvg::usvg::Options::default())
                .ok()
                .map(|t| (t.size().width(), t.size().height()))
        } else {
            image::ImageReader::new(std::io::Cursor::new(bytes))
                .with_guessed_format()
                .ok()
                .and_then(|r| r.into_dimensions().ok())
                .map(|(w, h)| (w as f32, h as f32))
        }
    });
    if dimensions.is_some_and(|(w, h)| w / h > 0.6) {
        "iPad".into()
    } else {
        "iPhone".into()
    }
}
