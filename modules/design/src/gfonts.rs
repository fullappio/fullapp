//! The designs' own fonts. A theme names Google Fonts families ("Source Sans 3", "Cabin",
//! "JetBrains Mono"); the original fetches them at run time with its google_fonts package and
//! keeps the files (~/Library/Application Support/<its id>/SourceSans3_500_<hash>.ttf). The
//! rebuild does the same: the first time a family is drawn it is asked from Google Fonts'
//! public CSS service (weights 400, 500, 600, 700, or 400 alone when a family has fewer),
//! saved under the data folder's fonts/, and registered with egui one family per weight.
//! Until it is there, and when there is no network, text falls back to the bundled Inter.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, OnceLock};

use egui::{FontData, FontDefinitions, FontFamily};

const WEIGHTS: [u16; 4] = [400, 500, 600, 700];
/// Fonts fetched at the same time at most.
const MAX_PARALLEL: usize = 4;

#[derive(Default)]
struct Registry {
    /// families drawn with: family → weights registered with egui
    ready: HashMap<String, Vec<u16>>,
    /// registered this frame; usable from the next one (egui switches fonts between frames)
    activating: HashMap<String, Vec<u16>>,
    pending: HashSet<String>,
    failed: HashSet<String>,
    arrived: Vec<(String, Result<Vec<(u16, Vec<u8>)>, String>)>,
    /// every font file registered so far, to rebuild the definitions
    loaded: Vec<(String, u16, Arc<FontData>)>,
    /// the interface's definitions (setup_fonts), the base every rebuild starts from
    base: Option<FontDefinitions>,
    /// families waiting for a free fetch slot
    queue: Vec<String>,
    running: usize,
}

fn reg() -> &'static Mutex<Registry> {
    static R: OnceLock<Mutex<Registry>> = OnceLock::new();
    R.get_or_init(|| Mutex::new(Registry::default()))
}

/// Remember the interface's font definitions (called once by setup_fonts).
pub fn set_base(defs: &FontDefinitions) {
    if let Ok(mut r) = reg().lock() {
        r.base = Some(defs.clone());
    }
}

/// Families the app carries itself: Inter is the bundled design font, Geist the interface's.
fn builtin(family: &str, weight: f32) -> Option<Option<String>> {
    match family.trim() {
        "" | "Inter" => Some(None),
        "Geist" => Some(Some(
            if weight >= 550.0 {
                "ui-600"
            } else if weight >= 450.0 {
                "ui-500"
            } else {
                "ui-400"
            }
            .to_string(),
        )),
        _ => None,
    }
}

fn key(family: &str, w: u16) -> String {
    format!("gf:{family}:{w}")
}

/// The egui family to draw `family` at `weight` with, when it is ready; otherwise asks for it
/// (once) and returns None so the caller uses Inter meanwhile.
pub fn family_for(family: &str, weight: f32) -> Option<String> {
    if let Some(b) = builtin(family, weight) {
        return b;
    }
    let Ok(mut r) = reg().lock() else { return None };
    if let Some(ws) = r.ready.get(family) {
        let w = ws.iter().copied().min_by_key(|w| ((*w as f32 - weight).abs() * 10.0) as i32)?;
        return Some(key(family, w));
    }
    request_locked(&mut r, family);
    None
}

/// The egui family to preview `family` with in the font menu (regular weight), when it is on
/// this computer already; never starts a download.
pub fn family_for_preview(family: &str) -> Option<String> {
    match family {
        "Inter" => return Some("design-400".into()),
        "Geist" => return Some("ui-400".into()),
        _ => {}
    }
    let r = reg().lock().ok()?;
    let ws = r.ready.get(family)?;
    let w = ws.iter().copied().min_by_key(|w| (*w as i32 - 400).abs())?;
    Some(key(family, w))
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
    if r.ready.contains_key(family) || r.activating.contains_key(family) || r.pending.contains(family) || r.failed.contains(family) {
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

/// Register what arrived since the last frame (call at the start of each frame).
pub fn poll(ctx: &egui::Context) {
    let Ok(mut r) = reg().lock() else { return };
    let act: Vec<(String, Vec<u16>)> = r.activating.drain().collect();
    for (f, ws) in act {
        r.ready.insert(f, ws);
    }
    if r.arrived.is_empty() {
        if !r.pending.is_empty() {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }
        return;
    }
    let arrived: Vec<_> = r.arrived.drain(..).collect();
    for (family, got) in arrived {
        r.pending.remove(&family);
        match got {
            Ok(files) if !files.is_empty() => {
                let mut ws = Vec::new();
                for (w, bytes) in files {
                    ws.push(w);
                    r.loaded.push((family.clone(), w, Arc::new(FontData::from_owned(bytes))));
                }
                r.activating.insert(family, ws);
            }
            _ => {
                r.failed.insert(family);
            }
        }
    }
    let Some(mut defs) = r.base.clone() else { return };
    let behind = defs.families.get(&FontFamily::Name("design-400".into())).cloned().unwrap_or_default();
    for (family, w, data) in &r.loaded {
        let k = key(family, *w);
        defs.font_data.insert(k.clone(), data.clone());
        let mut fam = vec![k.clone()];
        fam.extend(behind.iter().cloned());
        defs.families.insert(FontFamily::Name(k.into()), fam);
    }
    ctx.set_fonts(defs);
    ctx.request_repaint();
}

fn file_slug(family: &str) -> String {
    family.chars().filter(|c| c.is_ascii_alphanumeric()).collect()
}

/// The family's files: from the fonts folder, else from Google Fonts (then saved there).
fn fetch(family: &str) -> Result<Vec<(u16, Vec<u8>)>, String> {
    let dir = crate::storage::data_dir().join("fonts");
    let slug = file_slug(family);
    let marker = dir.join(format!("{slug}.weights"));
    if let Ok(list) = std::fs::read_to_string(&marker) {
        let mut out = Vec::new();
        for w in list.split_whitespace().filter_map(|w| w.parse::<u16>().ok()) {
            if let Ok(b) = std::fs::read(dir.join(format!("{slug}-{w}.ttf"))) {
                out.push((w, b));
            }
        }
        if !out.is_empty() {
            return Ok(out);
        }
    }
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
            let _ = std::fs::write(dir.join(format!("{slug}-{w}.ttf")), b);
        }
        let list = files.iter().map(|(w, _)| w.to_string()).collect::<Vec<_>>().join(" ");
        let _ = std::fs::write(&marker, list);
    }
    Ok(files)
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder().timeout_global(Some(std::time::Duration::from_secs(20))).build().into()
}

fn get_text(url: &str) -> Result<String, String> {
    let mut resp = agent().get(url).call().map_err(|e| e.to_string())?;
    resp.body_mut().read_to_string().map_err(|e| e.to_string())
}

fn get_bytes(url: &str) -> Result<Vec<u8>, String> {
    let mut resp = agent().get(url).call().map_err(|e| e.to_string())?;
    resp.body_mut().with_config().limit(8 * 1024 * 1024).read_to_vec().map_err(|e| e.to_string())
}
