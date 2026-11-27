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
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use fullapp_store::atomic_write;

use egui::{pos2, ColorImage, Rect, TextureHandle, TextureId, Vec2};

/// Searches running at once (Pixabay allows about 100 a minute).
const MAX_PARALLEL: usize = 4;
/// How long a search result is reused (Pixabay asks for 24 h caching).
const SEARCH_TTL_SECS: u64 = 24 * 3600;

#[derive(Default)]
struct Registry {
    dir: Option<PathBuf>,
    key: String,
    shown: bool,
    ready: HashMap<String, (TextureHandle, [usize; 2])>,
    arrived: Vec<(String, Result<ColorImage, String>)>,
    pending: HashSet<String>,
    failed: HashSet<String>,
    queue: Vec<(String, String, &'static str)>,
    running: usize,
    /// a message to show once (the key was refused)
    notice: Option<String>,
    refused: bool,
    /// what Pixabay said of the key when it was set: Some(true) accepted, Some(false) refused
    key_ok: Option<bool>,
}

#[derive(Clone, Default)]
pub struct Photos {
    inner: Arc<Mutex<Registry>>,
    _demo_dir: Option<Arc<tempfile::TempDir>>,
}

impl Photos {
    pub fn new(dir: Option<PathBuf>) -> Self {
        Self {
            inner: Arc::new(Mutex::new(Registry { dir, ..Default::default() })),
            _demo_dir: None,
        }
    }

    pub fn in_demo(dir: Arc<tempfile::TempDir>) -> Self {
        let mut photos = Self::new(Some(dir.path().to_owned()));
        photos._demo_dir = Some(dir);
        photos
    }

    /// A fresh texture registry for the offscreen egui context. It reads the same
    /// project images but never launches a network request.
    pub fn for_export(dir: Option<&Path>) -> Self {
        Self::new(dir.map(Path::to_owned))
    }

    /// A new key retries failed lookups and is checked once for Settings.
    pub fn set_key(&self, key: &str) {
        let Ok(mut r) = self.inner.lock() else { return };
        let key = key.trim();
        if r.key == key {
            return;
        }
        r.key = key.to_owned();
        let queued = std::mem::take(&mut r.queue);
        for (key, _, _) in queued {
            r.pending.remove(&key);
        }
        r.failed.clear();
        r.refused = false;
        r.key_ok = None;
        if !key.is_empty() && !cfg!(test) {
            let key = key.to_owned();
            let photos = self.clone();
            std::thread::spawn(move || {
                if let Ok(mut r) = photos.inner.lock() {
                    // Drop the lock before the request.
                    if r.key != key {
                        return;
                    }
                    drop(r);
                    let ok = check_key(&key);
                    r = match photos.inner.lock() {
                        Ok(registry) => registry,
                        Err(_) => return,
                    };
                    if r.key == key {
                        r.key_ok = ok;
                        if ok == Some(false) {
                            r.refuse_key();
                        }
                    }
                }
            });
        }
    }

    pub fn status(&self) -> &'static str {
        let Ok(r) = self.inner.lock() else { return "" };
        if r.key.is_empty() {
            "Set a key to fetch new photos for Image layers."
        } else if r.refused || r.key_ok == Some(false) {
            "Refused by Pixabay: check the key (it is case-sensitive and must be complete)."
        } else if r.key_ok == Some(true) {
            "Working: Pixabay accepted the key; Image layers get photos."
        } else {
            "Checking the key with Pixabay…"
        }
    }

    pub fn take_notice(&self) -> Option<String> {
        self.inner.lock().ok().and_then(|mut r| r.notice.take())
    }

    pub fn take_shown(&self) -> bool {
        self.inner.lock().map(|mut r| std::mem::take(&mut r.shown)).unwrap_or(false)
    }

    pub fn poll(&self, ctx: &egui::Context) {
        let Ok(mut r) = self.inner.lock() else { return };
        let arrived = std::mem::take(&mut r.arrived);
        for (key, res) in arrived {
            r.pending.remove(&key);
            match res {
                Ok(img) => { r.load_texture(ctx, key, img); }
                Err(error) => {
                    if error == "Pixabay refused the key" {
                        r.refuse_key();
                    }
                    r.failed.insert(key);
                }
            }
        }
    }

    pub fn texture_for(&self, ctx: &egui::Context, name: &str, size: Vec2) -> Option<(TextureId, [usize; 2])> {
        let query = query_of(name)?;
        let orient = orientation_of(size);
        let key = format!("{orient}:{query}");
        let mut r = self.inner.lock().ok()?;
        if let Some((tex, px)) = r.ready.get(&key) {
            let result = (tex.id(), *px);
            r.shown = true;
            return Some(result);
        }

        if r.pending.contains(&key) || r.failed.contains(&key) {
            return None;
        }
        let dir = r.dir.clone()?;
        let file = project_image(&dir, &key);
        if let Ok(img) = std::fs::read(&file).map_err(|e| e.to_string()).and_then(|bytes| decode(&bytes)) {
            r.shown = true;
            return Some(r.load_texture(ctx, key, img));
        }
        if r.key.is_empty() || r.refused || cfg!(test) {
            r.failed.insert(key);
            return None;
        }
        r.pending.insert(key.clone());
        r.queue.push((key, query, orient));
        self.start_more(&mut r, ctx);
        None
    }

    fn start_more(&self, r: &mut Registry, ctx: &egui::Context) {
        while r.running < MAX_PARALLEL && !r.queue.is_empty() {
            let Some(dir) = r.dir.clone() else { return };
            let (key, q, orient) = r.queue.remove(0);
            let api_key = r.key.clone();
            r.running += 1;
            let ctx = ctx.clone();
            let photos = self.clone();
            std::thread::spawn(move || {
                let result = fetch(&dir, &api_key, &q, orient, &key);
                if let Ok(mut r) = photos.inner.lock() {
                    // A response from an old key cannot invalidate the current key.
                    if r.key != api_key && result.is_err() {
                        r.pending.remove(&key);
                    } else {
                        r.arrived.push((key, result));
                    }
                    r.running -= 1;
                    photos.start_more(&mut r, &ctx);
                }
                ctx.request_repaint();
            });
        }
    }
}

impl Registry {
    fn refuse_key(&mut self) {
        if !self.refused {
            self.notice = Some("Pixabay refused the key in Settings: photos stay as placeholders".into());
            self.refused = true;
        }
    }

    fn load_texture(&mut self, ctx: &egui::Context, key: String, img: ColorImage) -> (TextureId, [usize; 2]) {
        let size = img.size;
        let texture = ctx.load_texture(format!("design:pixabay:{key}"), img, egui::TextureOptions::LINEAR);
        let id = texture.id();
        self.ready.insert(key, (texture, size));
        self.shown = true;
        (id, size)
    }
}

/// One small search to see whether Pixabay accepts a key (None: no answer, e.g. offline).
fn check_key(key: &str) -> Option<bool> {
    let url = format!("https://pixabay.com/api/?key={key}&q=flower&image_type=photo&per_page=3");
    let resp = request(&url).ok()?;
    let status = resp.status().as_u16();
    let body = resp.text().unwrap_or_default();
    if status == 200 {
        Some(true)
    } else if status == 400 && body.to_lowercase().contains("key") {
        Some(false)
    } else {
        None
    }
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


fn request(url: &str) -> Result<fullapp_platform::http::Response, String> {
    fullapp_platform::http::client().map_err(|error| error.to_string())?
        .get(url).timeout(std::time::Duration::from_secs(25)).send()
        .map_err(|error| error.without_url().to_string())
}


/// Search (or reuse a search under 24 h old), keep the chosen photo in the data folder, decode it.
fn fetch(project: &Path, api_key: &str, q: &str, orient: &str, key: &str) -> Result<ColorImage, String> {
    let dir = project.join("images").join("pixabay");
    let search_file = dir.join(format!("search-{}.json", slug(&format!("{orient}:{q}"))));
    let cached: Option<serde_json::Value> = std::fs::read_to_string(&search_file)
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .filter(|v| now_secs().saturating_sub(v["t"].as_u64().unwrap_or(0)) < SEARCH_TTL_SECS);
    let hits = match cached {
        Some(v) => v["hits"].clone(),
        None => {
            let url = format!(
                "https://pixabay.com/api/?key={}&q={}&image_type=photo&orientation={}&safesearch=true&per_page=10&lang={}",
                api_key,
                q.split_whitespace().map(encode).collect::<Vec<_>>().join("+"),
                orient,
                lang_of(q)
            );
            let resp = request(&url).map_err(|e| format!("Pixabay: {e}"))?;
            let status = resp.status().as_u16();
            let body = resp.text().map_err(|e| format!("Pixabay: {}", e.without_url()))?;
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
            let _ = atomic_write(&search_file, serde_json::json!({"t": now_secs(), "hits": hits}).to_string().as_bytes());
            serde_json::Value::Array(hits)
        }
    };
    let first = hits.as_array().and_then(|a| a.first()).ok_or_else(|| format!("no photo for \"{q}\""))?;
    let url = first["webformatURL"].as_str().ok_or("no photo address")?;
    let response = request(url).map_err(|e| format!("Pixabay photo: {e}"))?;
    if !response.status().is_success() {
        return Err(format!("Pixabay photo returned {}", response.status()));
    }
    let bytes = fullapp_platform::http::read_limited(response, 8 * 1024 * 1024).map_err(|e| format!("Pixabay photo: {e}"))?;
    let img = decode(&bytes)?;
    atomic_write(&project_image(project, key), &bytes).map_err(|e| format!("Could not save photo: {e}"))?;
    Ok(img)
}

pub(crate) fn project_image(project: &Path, key: &str) -> PathBuf {
    project.join("images").join("pixabay").join(format!("{}.img", slug(key)))
}

fn decode(bytes: &[u8]) -> Result<ColorImage, String> {
    let img = image::load_from_memory(bytes).map_err(|e| format!("photo unreadable: {e}"))?.to_rgba8();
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
