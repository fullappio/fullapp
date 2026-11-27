//! The pictures, animations and fonts the templates use, cached so a cloned template shows them without network.
//!
//! The templates name their files by address: their own uploads as `projects/<project>/assets/<key>/<name>` (kept in
//! FlutterFlow's storage bucket, sometimes written with the bucket's whole address), and pictures from the web
//! (picsum.photos, unsplash, imgur, firebasestorage…). Each is downloaded once into the cache folder
//! (`<marketplace-local>/template-assets`, else `$FULLAPP_TEMPLATE_ASSETS`):
//!
//! ```text
//! <cache>/<sha256 of the reference>[:2]/<sha256><extension found from the content>
//! <cache>/index.json   {reference: "ab/ab12….png"}   what `ff_import::marketplace_project_at` reads
//! <cache>/errors.json  {reference: {error, templates}}   addresses that couldn't be fetched (dead)
//! ```
//!
//! Safe to resume: files already there aren't fetched again (`refresh` does), errors are retried (`retry_dead` for
//! the 404s too). Videos and sounds aren't cached: the canvas doesn't play them. A clone fetches what its template
//! misses (`ensure`); `fullapp --marketplace-assets <marketplace-local>` fills the cache for every template.

use super::catalog::{hex, percent_decode};
use super::json::J;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

const BUCKET: &str = "https://storage.googleapis.com/flutterflow-io-6f20.appspot.com/";
const MEDIA: &[&str] = &[".png", ".jpg", ".jpeg", ".gif", ".webp", ".svg", ".avif", ".bmp", ".ico", ".json", ".riv", ".ttf", ".otf"];
const SKIPPED: &[&str] = &[".mp4", ".mov", ".webm", ".m4v", ".mp3", ".wav", ".m4a", ".aac", ".ogg", ".pdf"];
const HOSTS: &[&str] = &["picsum.photos", "images.unsplash.com", "source.unsplash.com", "plus.unsplash.com", "i.imgur.com", "imgur.com",
    "firebasestorage.googleapis.com", "storage.googleapis.com", "images.pexels.com", "cdn.pixabay.com",
    "lottie.host", "assets.lottiefiles.com", "lottiefiles.com", "i.pravatar.cc", "randomuser.me", "ui-avatars.com",
    "res.cloudinary.com", "img.icons8.com", "cdn-icons-png.flaticon.com", "dummyimage.com", "via.placeholder.com",
    "placehold.co", "i.ibb.co", "raw.githubusercontent.com"];
/// What an address in a picture's field ends with when it isn't a picture whatever it serves.
const NOT_MEDIA: &[&str] = &[".html", ".htm", ".js", ".css", ".txt", ".csv", ".xml", ".zip", ".md"];
/// Services shut down since the templates were made: every address of theirs is dead (Unsplash Source answers 503 to
/// all since 2024).
const DISCONTINUED: &[&str] = &["source.unsplash.com"];
const MAX_BYTES: u64 = 64 << 20;
/// The HTTP statuses that say an address is dead: not tried again unless asked.
const DEAD: &[&str] = &["404", "403", "410", "400", "401"];

/// The media cache of the marketplace folder `root`: `<root>/template-assets`, else `$FULLAPP_TEMPLATE_ASSETS`.
pub fn cache_dir(root: &Path) -> Option<PathBuf> {
    let beside = root.join("template-assets");
    if beside.is_dir() {
        return Some(beside);
    }
    std::env::var_os("FULLAPP_TEMPLATE_ASSETS").map(PathBuf::from)
}

/// The suffix of a path's last part, lower-cased (Python's `PurePath(p).suffix`).
fn suffix(path: &str) -> String {
    let name = path.trim_end_matches('/').rsplit('/').next().unwrap_or("");
    match name.rfind('.') {
        Some(i) if i > 0 && i < name.len() - 1 => name[i..].to_lowercase(),
        _ => String::new(),
    }
}

/// An address split as `urllib.parse.urlsplit` does: (host, path).
fn split_url(url: &str) -> Option<(Option<String>, String)> {
    let (_, rest) = url.split_once("://")?;
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let netloc = &rest[..end];
    let after = &rest[end..];
    let path = after.split(['?', '#']).next().unwrap_or("").to_string();
    if netloc.contains('[') != netloc.contains(']') {
        return None;
    }
    let host = netloc.rsplit('@').next().unwrap_or("");
    let host = if host.starts_with('[') { host.split(']').next().map(|h| h.trim_start_matches('[')).unwrap_or("") } else { host.split(':').next().unwrap_or("") };
    let host = (!host.is_empty()).then(|| host.to_lowercase());
    Some((host, path))
}

/// The reference a string makes to a file, normalised (`projects/…` or `teams/…` for the bucket's own, a stray
/// trailing backslash dropped), or None. A web address without a media extension counts on a known picture host, or
/// in a field holding a picture (`media_field`: a path or image field, a component's image parameter) whatever its host
/// and its ending (`image.axd?picture=….jpg`, `images?q=tbn:…`): what it serves is checked when fetched (`fetch`).
pub fn reference(value: &str, media_field: bool) -> Option<String> {
    if value.starts_with("data:image/") && value.chars().take(64).collect::<String>().contains(";base64,") {
        return (value.chars().count() < 8 << 20).then(|| value.to_string());
    }
    if value.chars().count() > 2048 || value.contains('\n') {
        return None;
    }
    let mut v = value.trim().trim_end_matches('\\').trim();
    if let Some(rest) = v.strip_prefix(BUCKET) {
        v = rest;
    }
    if v.starts_with("projects/") || v.starts_with("teams/") {
        let v = percent_decode(v);
        let parts: Vec<&str> = v.split('/').collect();
        return (parts.len() >= 5 && parts[2] == "assets" && !parts[4].is_empty() && !parts.contains(&"..")).then(|| v.clone());
    }
    // FlutterFlow's former random pictures, its search alone (« 500x500?paris cafe#4 »): Unsplash Source's address,
    // as the import reads it (`ff_import::Reader::asset`).
    if media_field {
        let size = v.split_once('?').map(|(size, _)| size).filter(|size| size.split_once('x').is_some_and(|(w, h)| !w.is_empty() && !h.is_empty() && w.chars().chain(h.chars()).all(|c| c.is_ascii_digit())));
        if size.is_some() {
            return Some(format!("https://source.unsplash.com/random/{v}"));
        }
    }
    if !v.starts_with("http://") && !v.starts_with("https://") {
        return None;
    }
    let (host, path) = split_url(v)?;
    let suffix = suffix(&percent_decode(&path));
    if SKIPPED.contains(&suffix.as_str()) {
        return None;
    }
    let host = host.unwrap_or_default();
    if MEDIA.contains(&suffix.as_str()) || HOSTS.iter().any(|h| host == *h || host.ends_with(&format!(".{h}"))) {
        return Some(v.to_string());
    }
    if media_field && !NOT_MEDIA.contains(&suffix.as_str()) {
        return Some(v.to_string());
    }
    None
}

/// Whether an address is a picture's by itself: a media ending, or a picture host.
fn known(reference: &str) -> bool {
    let Some((host, path)) = split_url(reference) else { return true };
    let host = host.unwrap_or_default();
    MEDIA.contains(&suffix(&percent_decode(&path)).as_str()) || HOSTS.iter().any(|h| host == *h || host.ends_with(&format!(".{h}")))
}

fn word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The addresses inside a text (JSON kept as a string, a sample response): `https?://…`, and `projects/…` or
/// `teams/…` not inside a word or a path.
fn embedded(s: &str) -> Vec<&str> {
    let mut out = vec![];
    let mut i = 0;
    let stop = |c: char| c.is_whitespace() || ['"', '\'', '\\', '<', '>'].contains(&c);
    while i < s.len() {
        let rest = &s[i..];
        let before = s[..i].chars().next_back();
        let prefix = if rest.starts_with("https://") {
            8
        } else if rest.starts_with("http://") {
            7
        } else if (rest.starts_with("projects/") || rest.starts_with("teams/")) && !before.is_some_and(|c| word(c) || c == '/') {
            if rest.starts_with("projects/") { 9 } else { 6 }
        } else {
            0
        };
        if prefix > 0 {
            let body = &rest[prefix..];
            let len = body.find(stop).unwrap_or(body.len());
            if len > 0 {
                out.push(&rest[..prefix + len]);
                i += prefix + len;
                continue;
            }
        }
        i += rest.chars().next().map(char::len_utf8).unwrap_or(1);
    }
    out
}

/// Every reference a decoded template makes (its JSON, as read from its source).
pub fn collect(value: &J, out: &mut BTreeSet<String>) {
    let mut images = BTreeSet::new();
    image_parameters(value, &mut images);
    walk(value, false, &images, out);
}

/// The keys of the parameters and fields holding a picture (`dataType.scalarType: ImagePath`): a component's image
/// parameter is given by its key (`parameterPasses: {g8e8tr: …}`), which says nothing of a picture.
fn image_parameters(v: &J, out: &mut BTreeSet<String>) {
    match v {
        J::Obj(o) => {
            let t = v.sub("dataType");
            let image = [t.get("scalarType"), t.sub("listType").get("scalarType")].into_iter().flatten().any(|s| s.as_str() == Some("ImagePath"));
            if image {
                if let Some(key) = v.sub("identifier").get("key").and_then(J::as_str).filter(|k| !k.is_empty()) { out.insert(key.to_string()); }
            }
            for x in o.values() { image_parameters(x, out); }
        }
        J::Arr(a) => for x in a { image_parameters(x, out); },
        _ => {}
    }
}

fn walk(v: &J, media: bool, images: &BTreeSet<String>, out: &mut BTreeSet<String>) {
    match v {
        J::Obj(o) => {
            for (k, x) in o {
                let low = k.to_lowercase();
                walk(x, media || ["path", "image", "avatar", "photo"].iter().any(|w| low.contains(w)) || images.contains(k), images, out);
            }
        }
        J::Arr(a) => {
            for x in a {
                walk(x, media, images, out);
            }
        }
        J::Str(s) => {
            if let Some(r) = reference(s, media) {
                out.insert(r);
            } else if s.contains("http") || s.contains("projects/") {
                // Addresses inside a text: JSON kept as a string (a data default, a sample response).
                for found in embedded(s) {
                    if let Some(r) = reference(found, media) {
                        out.insert(r);
                    }
                }
            }
        }
        _ => {}
    }
}

/// Python's `urllib.parse.quote(s)`: everything but letters, digits, `_.-~` and `/` percent-encoded.
fn quote(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"_.-~/".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub fn url_of(reference: &str) -> String {
    if reference.starts_with("projects/") || reference.starts_with("teams/") { format!("{BUCKET}{}", quote(reference)) } else { reference.replace(' ', "%20") }
}

fn name_of(reference: &str, ext: &str) -> String {
    let key = hex(&Sha256::digest(reference.as_bytes()));
    format!("{}/{key}{ext}", &key[..2])
}

/// The file's extension, from its first bytes, else its type, else its address.
fn sniff(head: &[u8], content_type: &str, reference: &str) -> String {
    for (magic, ext) in [(&b"\x89PNG"[..], ".png"), (b"\xff\xd8\xff", ".jpg"), (b"GIF8", ".gif"), (b"RIFF", ".webp"), (b"BM", ".bmp"),
        (b"\x00\x01\x00\x00", ".ttf"), (b"OTTO", ".otf"), (b"true", ".ttf"), (b"RIVE", ".riv"), (b"\x00\x00\x01\x00", ".ico")] {
        if head.starts_with(magic) {
            return ext.into();
        }
    }
    if head.get(4..12).is_some_and(|h| h == b"ftypavif" || h == b"ftypavis") {
        return ".avif".into();
    }
    let start = head.iter().position(|b| !b" \t\n\r\x0b\x0c".contains(b)).unwrap_or(head.len());
    let text: Vec<u8> = head[start..].iter().take(200).map(u8::to_ascii_lowercase).collect();
    let lower: Vec<u8> = head.iter().map(u8::to_ascii_lowercase).collect();
    if text.starts_with(b"<svg") || (text.starts_with(b"<?xml") && lower.windows(4).any(|w| w == b"<svg")) {
        return ".svg".into();
    }
    if text.starts_with(b"{") || text.starts_with(b"[") {
        return ".json".into();
    }
    for (t, ext) in [("png", ".png"), ("jpeg", ".jpg"), ("gif", ".gif"), ("webp", ".webp"), ("svg", ".svg"), ("json", ".json")] {
        if content_type.contains(t) {
            return ext.into();
        }
    }
    let path = split_url(&url_of(reference)).map(|(_, p)| p).unwrap_or_default();
    let s = suffix(&percent_decode(&path));
    if MEDIA.contains(&s.as_str()) { s } else { ".bin".into() }
}

fn base64_decode(s: &str) -> Result<Vec<u8>, String> {
    let mut out = vec![];
    let (mut buf, mut bits) = (0u32, 0);
    for c in s.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => break,
            // Python's b64decode leaves out what isn't of the alphabet.
            _ => continue,
        };
        buf = buf << 6 | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
        }
    }
    Ok(out)
}

/// How a missing file is fetched: how many tries, how many at once, whether files already there are fetched again.
#[derive(Clone)]
pub struct Fetch {
    pub attempts: usize,
    pub workers: usize,
    pub refresh: bool,
    pub retry_dead: bool,
}

impl Default for Fetch {
    /// A clone's: one try each (offline, the clone isn't held up), 16 at once.
    fn default() -> Self {
        Fetch { attempts: 1, workers: 16, refresh: false, retry_dead: false }
    }
}

/// One reference fetched into the cache: its file's name there, or why it couldn't be.
fn fetch(reference: &str, cache: &Path, index: &BTreeMap<String, String>, how: &Fetch) -> Result<String, String> {
    if !how.refresh {
        if let Some(name) = index.get(reference).filter(|n| !n.contains("..") && cache.join(n).is_file()) {
            return Ok(name.clone());
        }
    }
    if let Some(data) = reference.strip_prefix("data:") {
        // An inline picture: written out as a file like the others.
        let body = base64_decode(data.split_once(',').map(|(_, b)| b).unwrap_or(""))?;
        let kind = &data[..data.find(';').unwrap_or(0)];
        let name = name_of(reference, &sniff(&body[..body.len().min(512)], kind, reference));
        let path = cache.join(&name);
        std::fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
        write_atomic(&path, &body)?;
        return Ok(name);
    }
    let url = url_of(reference);
    if split_url(&url).and_then(|(h, _)| h).is_some_and(|h| DISCONTINUED.contains(&h.as_str())) {
        return Err(format!("Discontinued service: {} no longer serves pictures", split_url(&url).and_then(|(h, _)| h).unwrap_or_default()));
    }
    let mut last = String::new();
    for attempt in 0..how.attempts.max(1) {
        match download(&url) {
            Ok((body, content_type)) => {
                let ext = sniff(&body[..body.len().min(512)], &content_type, reference);
                // An address taken for being in a picture's field (no media ending, no picture host) is kept only if
                // it served a picture, an animation or a font.
                if ext == ".bin" && !known(reference) {
                    return Err(format!("Not a media file ({})", if content_type.is_empty() { "no type" } else { content_type.as_str() }));
                }
                let name = name_of(reference, &ext);
                let path = cache.join(&name);
                std::fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
                write_atomic(&path, &body)?;
                return Ok(name);
            }
            Err((why, dead)) => {
                last = why;
                if dead || attempt + 1 >= how.attempts {
                    break;
                }
                std::thread::sleep(Duration::from_secs(1 << attempt));
            }
        }
    }
    Err(last)
}

/// The body at `url` and its type; else why not, and whether the address is dead.
fn download(url: &str) -> Result<(Vec<u8>, String), (String, bool)> {
    let client = fullapp_kit::http::client().map_err(|e| (e.to_string(), false))?;
    let response = client.get(url).header("User-Agent", "Mozilla/5.0 (template asset cache)").timeout(Duration::from_secs(300)).send()
        .map_err(|e| (format!("<urlopen error {e}>"), false))?;
    let status = response.status();
    if status.as_u16() >= 400 {
        let code = status.as_u16();
        return Err((format!("HTTP Error {code}: {}", status.canonical_reason().unwrap_or("")), [400, 401, 403, 404, 410].contains(&code)));
    }
    let content_type = response.headers().get("content-type").and_then(|v| v.to_str().ok()).map(|t| t.split(';').next().unwrap_or("").trim().to_lowercase()).unwrap_or_default();
    if content_type == "text/html" {
        return Err(("Unexpected response type text/html".into(), false));
    }
    let mut body = vec![];
    response.take(MAX_BYTES + 1).read_to_end(&mut body).map_err(|e| (e.to_string(), false))?;
    if body.is_empty() || body.len() as u64 > MAX_BYTES {
        return Err((format!("Unexpected size {}", body.len()), false));
    }
    Ok((body, content_type))
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let tmp = path.with_extension(format!("tmp-{}-{:?}", std::process::id(), std::thread::current().id()).replace(['(', ')'], ""));
    std::fs::write(&tmp, bytes).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())
}

fn read_index(cache: &Path) -> BTreeMap<String, String> {
    std::fs::read_to_string(cache.join("index.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// The addresses that couldn't be fetched: reference → (error, templates).
fn read_errors(cache: &Path) -> BTreeMap<String, (String, BTreeSet<String>)> {
    let v: serde_json::Value = std::fs::read_to_string(cache.join("errors.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    v.as_object().into_iter().flatten().map(|(r, e)| {
        let error = e.get("error").and_then(|x| x.as_str()).or(e.as_str()).unwrap_or("").to_string();
        let templates = e.get("templates").and_then(|t| t.as_array()).map(|t| t.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default();
        (r.clone(), (error, templates))
    }).collect()
}

fn write_index(cache: &Path, index: &BTreeMap<String, String>) -> Result<(), String> {
    let v = J::Obj(index.iter().map(|(k, v)| (k.clone(), J::Str(v.clone()))).collect());
    write_atomic(&cache.join("index.json"), super::json::dumps_ascii(&v, None).as_bytes())
}

fn write_errors(cache: &Path, errors: &BTreeMap<String, (String, BTreeSet<String>)>) -> Result<(), String> {
    let v = J::Obj(errors.iter().map(|(r, (e, t))| (r.clone(), super::json::obj([("error", J::Str(e.clone())), ("templates", J::Arr(t.iter().map(|x| J::Str(x.clone())).collect()))]))).collect());
    write_atomic(&cache.join("errors.json"), super::json::dumps_ascii(&v, Some(1)).as_bytes())
}

/// Whether an address answered as dead before.
fn is_dead(error: &str) -> bool {
    DEAD.iter().any(|c| error.contains(c)) || error.starts_with("Discontinued service") || error.starts_with("Not a media file")
}

/// What a fetch did.
#[derive(Default, Debug)]
pub struct Outcome {
    pub references: usize,
    pub cached: usize,
    pub fetched: usize,
    pub failed: usize,
}

/// Fetches into `cache` the references of `wanted` (reference → the templates using it) it doesn't have yet, in
/// parallel, then writes the index and the errors (merged with what another FullApp wrote meanwhile). Nothing is
/// fetched (no network) when every reference is cached or dead.
pub fn fetch_missing(cache: &Path, wanted: &BTreeMap<String, BTreeSet<String>>, how: &Fetch, all: bool, progress: &(dyn Fn(usize, usize, usize) + Sync)) -> Result<Outcome, String> {
    std::fs::create_dir_all(cache).map_err(|e| format!("{}: {e}", cache.display()))?;
    let index = read_index(cache);
    let old_errors = read_errors(cache);
    let jobs: Vec<&String> = wanted.keys().filter(|r| {
        let present = index.get(*r).is_some_and(|n| cache.join(n).is_file());
        (how.refresh || !present) && (how.retry_dead || !old_errors.get(*r).is_some_and(|(e, _)| is_dead(e)))
    }).collect();
    let mut outcome = Outcome { references: wanted.len(), cached: wanted.len() - jobs.len(), ..Default::default() };
    if jobs.is_empty() && !all {
        return Ok(outcome);
    }
    let results: Mutex<Vec<(String, Result<String, String>)>> = Mutex::new(vec![]);
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..how.workers.max(1).min(jobs.len().max(1)) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(r) = jobs.get(i) else { break };
                let got = fetch(r, cache, &index, how);
                let mut all = results.lock().unwrap();
                all.push(((*r).clone(), got));
                let failed = all.iter().filter(|(_, g)| g.is_err()).count();
                progress(all.len(), jobs.len(), failed);
            });
        }
    });
    // Merged with the index and errors as they are now (another FullApp may have written them meanwhile).
    let mut index = read_index(cache);
    let mut errors = read_errors(cache);
    if all {
        // The whole cache's errors: those of references no template makes any more left out.
        errors.retain(|r, _| wanted.contains_key(r));
    }
    for (r, got) in results.into_inner().unwrap() {
        match got {
            Ok(name) => {
                index.insert(r.clone(), name);
                errors.remove(&r);
                outcome.fetched += 1;
            }
            Err(why) => {
                let templates = wanted.get(&r).cloned().unwrap_or_default();
                let entry = errors.entry(r).or_insert_with(|| (String::new(), BTreeSet::new()));
                entry.0 = why;
                entry.1.extend(templates);
                outcome.failed += 1;
            }
        }
    }
    if all {
        for (r, (_, templates)) in errors.iter_mut() {
            *templates = wanted.get(r).cloned().unwrap_or_default();
        }
    }
    write_index(cache, &index)?;
    write_errors(cache, &errors)?;
    Ok(outcome)
}

/// The references template `id` makes (its source, and the libraries it takes components from).
pub fn template_references(sources: &super::Sources, id: &str, decoded: &J) -> BTreeMap<String, BTreeSet<String>> {
    let mut refs = BTreeSet::new();
    collect(decoded, &mut refs);
    for dep in decoded.get("dependencies").map(J::items).unwrap_or(&[]) {
        if let Some(library) = sources.library(dep.get("name")) {
            collect(&library, &mut refs);
        }
    }
    refs.into_iter().map(|r| (r, BTreeSet::from([id.to_string()]))).collect()
}

/// Whether a clone may fetch the media its template misses (not in tests, nor with FULLAPP_NO_ASSET_DOWNLOAD).
pub fn may_download() -> bool {
    !cfg!(test) && std::env::var_os("FULLAPP_NO_ASSET_DOWNLOAD").is_none()
}

/// `fullapp --marketplace-assets <marketplace-local> [--workers N] [--refresh] [--retry-dead]`: every template's
/// media fetched into the cache.
pub fn cli(args: &[String]) -> Result<(), String> {
    let root = PathBuf::from(args.first().ok_or("--marketplace-assets <marketplace-local> [--workers N] [--refresh] [--retry-dead]")?);
    let workers = args.iter().position(|a| a == "--workers").and_then(|i| args.get(i + 1)).and_then(|n| n.parse().ok()).unwrap_or(16);
    let how = Fetch { attempts: 3, workers, refresh: args.iter().any(|a| a == "--refresh"), retry_dead: args.iter().any(|a| a == "--retry-dead") };
    let cache = cache_dir(&root).unwrap_or_else(|| root.join("template-assets"));
    let sources = super::Sources::of(&root)?;
    let mut wanted: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for id in sources.ids() {
        let decoded = sources.decoded(id)?;
        let mut refs = BTreeSet::new();
        collect(&decoded, &mut refs);
        for r in refs {
            wanted.entry(r).or_default().insert(id.clone());
        }
    }
    let outcome = fetch_missing(&cache, &wanted, &how, true, &|done, total, failed| {
        if done % 500 == 0 || done == total {
            println!("{done} / {total} errors {failed}");
        }
    })?;
    let templates: BTreeSet<&String> = wanted.values().flatten().collect();
    let index = read_index(&cache);
    let errors = read_errors(&cache);
    println!("{} references in {} templates: {} cached, {} unreachable ({} fetched now) -> {}", outcome.references, templates.len(),
        wanted.keys().filter(|r| index.contains_key(*r)).count(), errors.len(), outcome.fetched, cache.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn references_are_found_as_the_cache_keys_them() {
        assert_eq!(reference("https://storage.googleapis.com/flutterflow-io-6f20.appspot.com/projects/p/assets/k/a%20b.png", false).as_deref(), Some("projects/p/assets/k/a b.png"));
        assert_eq!(reference("https://picsum.photos/seed/1/600", false).as_deref(), Some("https://picsum.photos/seed/1/600"));
        assert_eq!(reference("https://example.com/v.mp4", true), None);
        assert_eq!(reference("https://example.com/x", false), None);
        assert_eq!(reference("https://example.com/x", true).as_deref(), Some("https://example.com/x"));
        // In a picture's field, whatever the host and the ending; not a page.
        assert!(reference("https://www.news-medical.net/image.axd?picture=2019%2F4%2FBy_Rido.jpg", true).is_some());
        assert!(reference("https://example.com/page.html", true).is_none());
        // A component's image parameter is given by its key.
        let mut refs = BTreeSet::new();
        collect(&super::super::json::loads(r#"{"widgetClasses": {"c": {"params": {"g8e8tr": {"identifier": {"name": "pic", "key": "g8e8tr"}, "dataType": {"scalarType": "ImagePath"}}}}},
            "node": {"parameterValues": {"parameterPasses": {"g8e8tr": {"inputValue": {"serializedValue": "https://lh5.googleusercontent.com/p/AF1Qip=w231-h385"}}}}}}"#).unwrap(), &mut refs);
        assert!(refs.contains("https://lh5.googleusercontent.com/p/AF1Qip=w231-h385"));
        assert!(is_dead("Discontinued service: source.unsplash.com no longer serves pictures"));
        assert_eq!(reference("500x500?paris cafe#4", true).as_deref(), Some("https://source.unsplash.com/random/500x500?paris cafe#4"));
        assert_eq!(reference("500x500?paris cafe#4", false), None);
        assert_eq!(embedded("see https://a.b/c.png and xprojects/no, \"projects/p/assets/k/n.png\""), vec!["https://a.b/c.png", "projects/p/assets/k/n.png"]);
        assert_eq!(url_of("projects/p/assets/k/a b.png"), format!("{BUCKET}projects/p/assets/k/a%20b.png"));
        assert_eq!(sniff(b"\x89PNG....", "", "x"), ".png");
        assert_eq!(sniff(b"  <svg ", "", "x"), ".svg");
    }
}
