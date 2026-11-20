//! Free photos for the designs' Image layers. The original's proposals show real photos from
//! Pixabay, a free stock-photo library; the rebuild does the same with the person's own free
//! Pixabay key (Settings). An Image layer's name says what it shows ("yoga class at sunrise");
//! that is searched (only those words leave the computer), the best photo for the frame's
//! shape is downloaded once and kept in the data folder's images/, then drawn cropped to the
//! layer ("cover"). Pixabay's rules are kept: searches are cached for 24 h, photos are kept
//! locally rather than loaded from their site each time, and "Photos: Pixabay" is shown
//! wherever one is drawn. Without a key, offline, or when nothing matches, the grey picture
//! placeholder stays.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use egui::{pos2, ColorImage, Rect, TextureHandle, TextureId, Vec2};

/// Searches running at once (Pixabay allows about 100 a minute).
const MAX_PARALLEL: usize = 4;
/// How long a search result is reused (Pixabay asks for 24 h caching).
const SEARCH_TTL_SECS: u64 = 24 * 3600;

#[derive(Default)]
struct Registry {
    key: String,
    ready: HashMap<String, (TextureHandle, [usize; 2])>,
    arrived: Vec<(String, Result<ColorImage, String>)>,
    pending: HashSet<String>,
    failed: HashSet<String>,
    queue: Vec<(String, String, &'static str, bool)>,
    running: usize,
    /// a message to show once (the key was refused)
    notice: Option<String>,
    refused: bool,
    /// what Pixabay said of the key when it was set: Some(true) accepted, Some(false) refused
    key_ok: Option<bool>,
}

fn reg() -> &'static Mutex<Registry> {
    static R: OnceLock<Mutex<Registry>> = OnceLock::new();
    R.get_or_init(|| Mutex::new(Registry::default()))
}

static SHOWN: AtomicBool = AtomicBool::new(false);

/// The person's key, from the settings, every frame. A new key retries what failed and is
/// checked once with one small search, so the Settings window can say whether it works.
pub fn set_key(key: &str) {
    if let Ok(mut r) = reg().lock() {
        let k = key.trim();
        if r.key != k {
            r.key = k.to_string();
            r.failed.clear();
            r.refused = false;
            r.key_ok = None;
            if !k.is_empty() && !cfg!(test) {
                let k = k.to_string();
                std::thread::spawn(move || {
                    let ok = check_key(&k);
                    if let Ok(mut r) = reg().lock() {
                        if r.key == k {
                            if let Some(ok) = ok {
                                r.key_ok = Some(ok);
                                if !ok {
                                    if !r.refused {
                                        r.notice = Some("Pixabay refused the key in Settings: photos stay as placeholders".into());
                                    }
                                    r.refused = true;
                                }
                            }
                        }
                    }
                });
            }
        }
    }
}

/// One small search to see whether Pixabay accepts a key (None: no answer, e.g. offline).
fn check_key(key: &str) -> Option<bool> {
    let url = format!("https://pixabay.com/api/?key={key}&q=flower&image_type=photo&per_page=3");
    let mut resp = agent().get(&url).call().ok()?;
    let status = resp.status().as_u16();
    let body = resp.body_mut().read_to_string().unwrap_or_default();
    if status == 200 {
        Some(true)
    } else if status == 400 && body.to_lowercase().contains("key") {
        Some(false)
    } else {
        None
    }
}

/// Where the key stands, for the Settings window.
pub fn status() -> &'static str {
    let Ok(r) = reg().lock() else { return "" };
    if r.key.is_empty() {
        "Not set: Image layers keep the grey placeholder."
    } else if r.refused || r.key_ok == Some(false) {
        "Refused by Pixabay: check the key (it is case-sensitive and must be complete)."
    } else if r.key_ok == Some(true) {
        "Working: Pixabay accepted the key; Image layers get photos."
    } else {
        "Checking the key with Pixabay…"
    }
}

/// A message to show once (a refused key), if any.
pub fn take_notice() -> Option<String> {
    reg().lock().ok().and_then(|mut r| r.notice.take())
}

/// Whether a Pixabay photo was drawn since the last call (for the "Photos: Pixabay" line).
pub fn take_shown() -> bool {
    SHOWN.swap(false, Ordering::Relaxed)
}

/// What an Image layer shows, as search words: its name without words such as "image" or
/// "photo"; None when nothing is left (a plain "Image" stays a placeholder).
pub fn query_of(name: &str) -> Option<String> {
    // words that say "a picture" or where it sits, not what it shows
    const NOISE: [&str; 22] = [
        "image", "images", "photo", "photos", "picture", "pic", "img", "placeholder", "illustration", "hero", "cover", "thumbnail", "main", "banner", "background", "header", "card", "top",
        "large", "small", "featured", "feature",
    ];
    let words: Vec<String> = name
        .split(|c: char| !c.is_alphanumeric() && c != '\'' && c != '-')
        .filter(|w| !w.is_empty())
        .map(|w| w.to_lowercase())
        .filter(|w| !NOISE.contains(&w.as_str()) && !w.chars().all(|c| c.is_ascii_digit()))
        .collect();
    let q = words.join(" ");
    (q.chars().count() >= 3).then(|| q.chars().take(90).collect())
}

/// The language of the search words for Pixabay's `lang` (French or English).
pub fn lang_of(q: &str) -> &'static str {
    let french_marks = q.chars().any(|c| "éèêëàâùûüôîïç".contains(c));
    let french_words = [" de ", " du ", " des ", " la ", " le ", " les ", " et ", " au ", " aux ", " pour ", " avec "];
    let padded = format!(" {q} ");
    if french_marks || french_words.iter().any(|w| padded.contains(w)) {
        "fr"
    } else {
        "en"
    }
}

/// The photo shape that suits a layer.
pub fn orientation_of(size: Vec2) -> &'static str {
    let a = size.x / size.y.max(1.0);
    if a > 1.2 {
        "horizontal"
    } else if a < 0.83 {
        "vertical"
    } else {
        "all"
    }
}

/// The part of a photo (as texture coordinates) that fills a box of `target` shape without
/// stretching ("cover": the photo is cropped around its centre).
pub fn cover_uv(image: [usize; 2], target: Vec2) -> Rect {
    let ia = image[0] as f32 / image[1].max(1) as f32;
    let ta = target.x / target.y.max(0.01);
    if ia > ta {
        let w = ta / ia;
        Rect::from_min_max(pos2((1.0 - w) / 2.0, 0.0), pos2((1.0 + w) / 2.0, 1.0))
    } else {
        let h = ia / ta;
        Rect::from_min_max(pos2(0.0, (1.0 - h) / 2.0), pos2(1.0, (1.0 + h) / 2.0))
    }
}

/// The photo for an Image layer when it is here (a texture and its pixel size); otherwise it
/// is asked for (once) and None is returned so the placeholder is drawn meanwhile.
pub fn texture_for(ctx: &egui::Context, name: &str, size: Vec2) -> Option<(TextureId, [usize; 2])> {
    if cfg!(test) {
        return None;
    }
    let q = query_of(name)?;
    let orient = orientation_of(size);
    let key = format!("{orient}:{q}");
    let Ok(mut r) = reg().lock() else { return None };
    if r.key.is_empty() {
        return None;
    }
    // photos that finished downloading become textures here, on the UI thread
    if !r.arrived.is_empty() {
        let arrived: Vec<_> = r.arrived.drain(..).collect();
        for (k, res) in arrived {
            r.pending.remove(&k);
            match res {
                Ok(img) => {
                    let px = img.size;
                    let tex = ctx.load_texture(format!("pixabay:{k}"), img, egui::TextureOptions::LINEAR);
                    r.ready.insert(k, (tex, px));
                }
                Err(e) => {
                    if e.contains("key") {
                        if !r.refused {
                            r.notice = Some("Pixabay refused the key in Settings: photos stay as placeholders".into());
                        }
                        r.refused = true;
                    }
                    r.failed.insert(k);
                }
            }
        }
        ctx.request_repaint();
    }
    if let Some((tex, px)) = r.ready.get(&key) {
        SHOWN.store(true, Ordering::Relaxed);
        return Some((tex.id(), *px));
    }
    if !r.pending.contains(&key) && !r.failed.contains(&key) {
        r.pending.insert(key.clone());
        let allow_api = !r.refused;
        r.queue.push((key, q, orient, allow_api));
        start_more(&mut r, ctx.clone());
    }
    None
}

fn start_more(r: &mut Registry, ctx: egui::Context) {
    while r.running < MAX_PARALLEL && !r.queue.is_empty() {
        let (key, q, orient, allow_api) = r.queue.remove(0);
        let api_key = r.key.clone();
        r.running += 1;
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let got = fetch(&api_key, &q, orient, allow_api);
            if let Ok(mut r) = reg().lock() {
                r.arrived.push((key, got));
                r.running -= 1;
                start_more(&mut r, ctx.clone());
            }
            ctx.request_repaint();
        });
    }
}

fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn slug(s: &str) -> String {
    let mut h: u64 = 1469598103934665603;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(1099511628211);
    }
    format!("{h:016x}")
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder().timeout_global(Some(std::time::Duration::from_secs(25))).http_status_as_error(false).build().into()
}

/// Search (or reuse a search under 24 h old), keep the chosen photo in the data folder, decode it.
/// With `allow_api` false (a refused key) only photos already on this computer are used.
fn fetch(api_key: &str, q: &str, orient: &str, allow_api: bool) -> Result<ColorImage, String> {
    let dir = crate::storage::data_dir().join("images");
    let _ = std::fs::create_dir_all(&dir);
    let search_file = dir.join(format!("search-{}.json", slug(&format!("{orient}:{q}"))));
    let cached: Option<serde_json::Value> = std::fs::read_to_string(&search_file)
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .filter(|v| now_secs().saturating_sub(v["t"].as_u64().unwrap_or(0)) < SEARCH_TTL_SECS);
    let hits = match cached {
        Some(v) => v["hits"].clone(),
        None if !allow_api => return Err("no photo on this computer and the Pixabay key was refused".into()),
        None => {
            let url = format!(
                "https://pixabay.com/api/?key={}&q={}&image_type=photo&orientation={}&safesearch=true&per_page=10&lang={}",
                api_key,
                q.split_whitespace().map(encode).collect::<Vec<_>>().join("+"),
                orient,
                lang_of(q)
            );
            let mut resp = agent().get(&url).call().map_err(|e| format!("Pixabay: {e}"))?;
            let status = resp.status().as_u16();
            let body = resp.body_mut().read_to_string().map_err(|e| format!("Pixabay: {e}"))?;
            if status == 400 && body.to_lowercase().contains("key") {
                return Err("Pixabay refused the key".into());
            }
            if status != 200 {
                return Err(format!("Pixabay answered {status}"));
            }
            let v: serde_json::Value = serde_json::from_str(&body).map_err(|e| format!("Pixabay: {e}"))?;
            // only what is needed is kept (Pixabay asks not to store more of its API data)
            let hits: Vec<serde_json::Value> = v["hits"]
                .as_array()
                .map(|a| a.iter().map(|h| serde_json::json!({"id": h["id"], "webformatURL": h["webformatURL"]})).collect())
                .unwrap_or_default();
            let _ = std::fs::write(&search_file, serde_json::json!({"t": now_secs(), "hits": hits}).to_string());
            serde_json::Value::Array(hits)
        }
    };
    let first = hits.as_array().and_then(|a| a.first()).ok_or_else(|| format!("no photo for \"{q}\""))?;
    let id = first["id"].as_u64().unwrap_or(0);
    let url = first["webformatURL"].as_str().ok_or("no photo address")?;
    let ext = if url.to_lowercase().ends_with(".png") { "png" } else { "jpg" };
    let file = dir.join(format!("px-{id}.{ext}"));
    let bytes = match std::fs::read(&file) {
        Ok(b) => b,
        Err(_) => {
            let mut resp = agent().get(url).call().map_err(|e| format!("Pixabay photo: {e}"))?;
            let b = resp.body_mut().with_config().limit(8 * 1024 * 1024).read_to_vec().map_err(|e| format!("Pixabay photo: {e}"))?;
            let _ = std::fs::write(&file, &b);
            b
        }
    };
    let img = image::load_from_memory(&bytes).map_err(|e| format!("photo unreadable: {e}"))?.to_rgba8();
    let (w, h) = img.dimensions();
    Ok(ColorImage::from_rgba_unmultiplied([w as usize, h as usize], img.as_raw()))
}

/// Percent-encoding for one search word.
fn encode(w: &str) -> String {
    let mut out = String::new();
    for b in w.as_bytes() {
        match *b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(*b as char),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}
