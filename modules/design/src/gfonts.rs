//! The designs' own fonts. A theme names Google Fonts families ("Source Sans 3", "Cabin",
//! "JetBrains Mono"); the original fetches them at run time with its google_fonts package and
//! keeps the files (~/Library/Application Support/<its id>/SourceSans3_500_<hash>.ttf). The
//! rebuild does the same: the first time a family is drawn it is asked from Google Fonts'
//! public CSS service (weights 400, 500, 600, 700, or 400 alone when a family has fewer),
//! saved under the data folder's fonts/, and registered with egui one family per weight.
//! Until it is there, and when there is no network, text falls back to the bundled Inter.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock};

use egui::{FontData, FontDefinitions, FontFamily};

const WEIGHTS: [u16; 4] = [400, 500, 600, 700];
/// Fonts fetched at the same time at most.
const MAX_PARALLEL: usize = 4;

#[derive(Default)]
struct Registry {
    pending: HashSet<String>,
    failed: HashSet<String>,
    arrived: Vec<(String, Result<Vec<(u16, Vec<u8>)>, String>)>,
    loaded: HashMap<String, Vec<(u16, Arc<FontData>)>>,
    /// families waiting for a free fetch slot
    queue: Vec<String>,
    running: usize,
}

fn reg() -> &'static Mutex<Registry> {
    static R: OnceLock<Mutex<Registry>> = OnceLock::new();
    R.get_or_init(|| Mutex::new(Registry::default()))
}

/// Families the app carries itself: Inter is the bundled design font, Geist the interface's.
fn builtin(family: &str, weight: f32) -> Option<Option<String>> {
    match family.trim() {
        "" | "Inter" => Some(None),
        "Geist" => Some(Some(
            if weight >= 550.0 {
                "design:ui-600"
            } else if weight >= 450.0 {
                "design:ui-500"
            } else {
                "design:ui-400"
            }
            .to_string(),
        )),
        _ => None,
    }
}

fn key(family: &str, w: u16) -> String {
    format!("design:gf:{family}:{w}")
}

/// The egui family to draw `family` at `weight` with, when it is ready; otherwise asks for it
/// (once) and returns None so the caller uses Inter meanwhile.
pub fn family_for(ctx: &egui::Context, family: &str, weight: f32) -> Option<String> {
    if let Some(builtin) = builtin(family, weight) {
        return builtin;
    }
    let installed = installed_family(ctx, family, weight);
    if installed.is_none() {
        request(family);
    }
    installed
}

/// Preview a font present in this context without starting a download.
pub fn family_for_preview(ctx: &egui::Context, family: &str) -> Option<String> {
    match family {
        "Inter" => Some("design:design-400".into()),
        "Geist" => Some("design:ui-400".into()),
        _ => installed_family(ctx, family, 400.0),
    }
}

fn installed_family(ctx: &egui::Context, family: &str, weight: f32) -> Option<String> {
    ctx.fonts(|fonts| {
        WEIGHTS.into_iter()
            .filter(|w| fonts.definitions().families.contains_key(&FontFamily::Name(key(family, *w).into())))
            .min_by_key(|w| ((*w as f32 - weight).abs() * 10.0) as u32)
            .map(|w| key(family, w))
    })
}

/// Ask for a family without drawing it yet (the theme's fonts when a design opens, the
/// font picker's first rows).
pub fn request(family: &str) {
    if builtin(family, 400.0).is_some() {
        return;
    }
    if let Ok(mut r) = reg().lock() {
        request_locked(&mut r, family);
    }
}

fn request_locked(r: &mut Registry, family: &str) {
    if cfg!(test) || family.trim().is_empty() {
        return;
    }
    if r.loaded.contains_key(family) || r.pending.contains(family) || r.failed.contains(family) {
        return;
    }
    r.pending.insert(family.to_string());
    r.queue.push(family.to_string());
    start_more(r);
}

fn start_more(r: &mut Registry) {
    while r.running < MAX_PARALLEL && !r.queue.is_empty() {
        let family = r.queue.remove(0);
        r.running += 1;
        std::thread::spawn(move || {
            let got = fetch(&family);
            if let Ok(mut r) = reg().lock() {
                r.arrived.push((family, got));
                r.running -= 1;
                start_more(&mut r);
            }
        });
    }
}

/// Extend the live host definitions, preserving the host's families and fallbacks.
pub fn poll(ctx: &egui::Context) {
    let Ok(mut r) = reg().lock() else { return };
    let arrived = std::mem::take(&mut r.arrived);
    for (family, result) in arrived {
        r.pending.remove(&family);
        match result {
            Ok(files) if !files.is_empty() => {
                let files = files.into_iter().map(|(w, bytes)| (w, Arc::new(FontData::from_owned(bytes)))).collect();
                r.loaded.insert(family, files);
            }
            _ => { r.failed.insert(family); }
        }
    }
    if !r.pending.is_empty() {
        ctx.request_repaint_after(std::time::Duration::from_millis(250));
    }
    let missing = ctx.fonts(|fonts| {
        r.loaded.iter().any(|(family, files)| {
            files.iter().any(|(w, _)| !fonts.definitions().font_data.contains_key(&key(family, *w)))
        })
    });
    if missing {
        let mut defs = ctx.fonts(|fonts| fonts.definitions().clone());
        register_loaded(&mut defs, &r.loaded);
        ctx.set_fonts(defs);
        ctx.request_repaint();
    }
}

fn register_loaded(defs: &mut FontDefinitions, fonts: &HashMap<String, Vec<(u16, Arc<FontData>)>>) {
    for (family, weights) in fonts {
        for (weight, font) in weights {
            register_family(defs, family, *weight, font.clone());
        }
    }
}

fn register_family(defs: &mut FontDefinitions, family: &str, weight: u16, font: Arc<FontData>) {
    let name = key(family, weight);
    let mut faces = vec![name.clone()];
    faces.extend(defs.families.get(&FontFamily::Name("design:design-400".into())).into_iter().flatten().cloned());
    defs.font_data.insert(name.clone(), font);
    defs.families.insert(FontFamily::Name(name.into()), faces);
}

/// Populate an isolated export context from cached fonts even if no canvas has been drawn.
pub fn register_for_export(defs: &mut FontDefinitions, cache: &Path, families: &[&str]) {
    if let Ok(r) = reg().lock() {
        register_loaded(defs, &r.loaded);
    }
    for family in families {
        if builtin(family, 400.0).is_some() {
            continue;
        }
        for (weight, bytes) in read_cache(cache, family) {
            let name = key(family, weight);
            if !defs.font_data.contains_key(&name) {
                register_family(defs, family, weight, Arc::new(FontData::from_owned(bytes)));
            }
        }
    }
}

fn file_slug(family: &str) -> String {
    family.chars().filter(|c| c.is_ascii_alphanumeric()).collect()
}

fn read_cache(dir: &Path, family: &str) -> Vec<(u16, Vec<u8>)> {
    let slug = file_slug(family);
    let Ok(list) = std::fs::read_to_string(dir.join(format!("{slug}.weights"))) else { return Vec::new() };
    list.split_whitespace().filter_map(|w| {
        let w = w.parse::<u16>().ok()?;
        std::fs::read(dir.join(format!("{slug}-{w}.ttf"))).ok().map(|bytes| (w, bytes))
    }).collect()
}

/// The family's files: from the fonts folder, else from Google Fonts.
fn fetch(family: &str) -> Result<Vec<(u16, Vec<u8>)>, String> {
    let dir = crate::storage::fonts_dir();
    let cached = read_cache(&dir, family);
    if !cached.is_empty() {
        return Ok(cached);
    }
    let slug = file_slug(family);
    let marker = dir.join(format!("{slug}.weights"));
    let enc = family.replace(' ', "+");
    let all = WEIGHTS.iter().map(|w| w.to_string()).collect::<Vec<_>>().join(";");
    let css = get_text(&format!("https://fonts.googleapis.com/css2?family={enc}:wght@{all}&display=swap"))
        .or_else(|_| get_text(&format!("https://fonts.googleapis.com/css2?family={enc}&display=swap")))?;
    let mut files = Vec::new();
    for block in css.split("@font-face").skip(1) {
        if block.contains("font-style: italic") {
            continue;
        }
        let w = block
            .split("font-weight:")
            .nth(1)
            .and_then(|s| s.trim().split(|c: char| !c.is_ascii_digit()).next())
            .and_then(|s| s.parse::<u16>().ok())
            .unwrap_or(400);
        let Some(url) = block.split("url(").nth(1).and_then(|s| s.split(')').next()) else { continue };
        if files.iter().any(|(fw, _)| *fw == w) {
            continue;
        }
        let bytes = get_bytes(url)?;
        files.push((w, bytes));
    }
    if files.is_empty() {
        return Err(format!("no files for {family}"));
    }
    if std::fs::create_dir_all(&dir).is_ok() {
        for (w, b) in &files {
            let _ = fullapp_kit::storage::atomic_write(&dir.join(format!("{slug}-{w}.ttf")), b);
        }
        let list = files.iter().map(|(w, _)| w.to_string()).collect::<Vec<_>>().join(" ");
        let _ = fullapp_kit::storage::atomic_write(&marker, list.as_bytes());
    }
    Ok(files)
}


fn get(url: &str) -> Result<fullapp_kit::http::Response, String> {
    fullapp_kit::http::client().map_err(|error| error.to_string())?
        .get(url).timeout(std::time::Duration::from_secs(20)).send()
        .and_then(|response| response.error_for_status())
        .map_err(|error| error.without_url().to_string())
}

fn get_text(url: &str) -> Result<String, String> {
    get(url)?.text().map_err(|error| error.without_url().to_string())
}

fn get_bytes(url: &str) -> Result<Vec<u8>, String> {
    fullapp_kit::http::read_limited(get(url)?, 8 * 1024 * 1024).map_err(|error| error.to_string())
}
