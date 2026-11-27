//! The Templates page's listings, read from the marketplace's catalogue snapshot (`catalog.json`, the published
//! items as the marketplace's Firestore gives them) and its media (`media/<sha256 of the address>.<ext>`), and the
//! listings' cover thumbnails, made once in FullApp's cache.

use sha2::{Digest, Sha256};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// Published cards in the marketplace's Featured collections at capture time.
const FEATURED: &[&str] = &["1Eeqnrfmq7mxFo2Y9B1Z", "ITGGXshlBT1ydLn42xDJ", "WfNCaCxXYzYt1jEofZmL", "ZVBmWMGpXe6vqnASRHDA", "7zGelBCZegMNkfBNRGET",
    "8doEh16pNyhYwDF0WEID", "cNlm0zWW1Nfq11cFXBmp", "dm1cuOwYzDv6yQL2QOFb"];

/// A listing's identifier as the catalogue writes them (also a file name: letters and digits only).
pub fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// The catalogue's listings, as published.
pub fn raw_items(root: &Path) -> Result<Vec<Value>, String> {
    let path = root.join("catalog.json");
    let text = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let catalog: Value = serde_json::from_slice(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    match catalog.get("items") {
        Some(Value::Array(items)) => Ok(items.clone()),
        _ => Err(format!("{} has no listings.", path.display())),
    }
}

/// Where the catalogue's picture at `url` is kept: `media/<first 2>/<sha256 of the address><extension>`.
pub fn media_path(url: &str) -> String {
    let key = hex(&Sha256::digest(url.as_bytes()));
    let path = url.split(['?', '#']).next().unwrap_or("");
    let path = path.split_once("://").map(|(_, rest)| rest.find('/').map(|i| &rest[i..]).unwrap_or("")).unwrap_or(path);
    let last = percent_decode(path).rsplit('/').next().unwrap_or("").to_string();
    let suffix = match last.rfind('.') {
        Some(i) if i > 0 => last[i..].to_lowercase(),
        _ => String::new(),
    };
    let suffix = if [".jpg", ".jpeg", ".gif", ".png", ".webp", ".avif"].contains(&suffix.as_str()) { suffix } else { ".img".into() };
    format!("media/{}/{key}{suffix}", &key[..2])
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Python's `urllib.parse.unquote`: `%XX` sequences decoded as UTF-8 (invalid ones replaced).
pub fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hexd = |c: u8| (c as char).to_digit(16).map(|d| d as u8);
        if let (b'%', Some(Some(hi)), Some(Some(lo))) = (b[i], b.get(i + 1).map(|c| hexd(*c)), b.get(i + 2).map(|c| hexd(*c))) {
            out.push(hi << 4 | lo);
            i += 3;
            continue;
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn text(item: &Value, key: &str) -> String {
    item.get(key).and_then(Value::as_str).unwrap_or("").to_string()
}

fn list(item: &Value, key: &str) -> Value {
    match item.get(key) {
        Some(Value::Array(a)) if !a.is_empty() => Value::Array(a.clone()),
        _ => json!([]),
    }
}

/// The addresses in their order, each once, empty ones left out.
fn distinct<'a>(urls: impl IntoIterator<Item = &'a Value>) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for u in urls {
        if let Some(u) = u.as_str().filter(|u| !u.is_empty()) {
            if !out.iter().any(|x| x == u) {
                out.push(u.to_string());
            }
        }
    }
    out
}

/// One listing as the Templates page reads it (`local_marketplace::Listing`); `available`: its source is in the
/// marketplace folder.
pub fn listing(item: &Value, available: bool) -> Value {
    let id = text(item, "objectID");
    let name = text(item, "name");
    let kind = text(item, "type");
    let mut objects = serde_json::Map::new();
    for v in item.get("objects").and_then(Value::as_array).into_iter().flatten() {
        if let Some(t) = v.get("type").and_then(Value::as_str) {
            objects.insert(t.to_string(), json!(v.get("identifiers").and_then(Value::as_array).map(Vec::len).unwrap_or(0)));
        }
    }
    let cover = item.get("cover_image_url").cloned().unwrap_or(Value::Null);
    let empty = vec![];
    let gallery = item.get("gallery_image_urls").and_then(Value::as_array).unwrap_or(&empty);
    let screenshots = item.get("screenshot_urls").and_then(Value::as_array).unwrap_or(&empty);
    let images: Vec<String> = distinct(std::iter::once(&cover).chain(gallery).chain(screenshots)).iter().map(|u| media_path(u)).collect();
    let photos = distinct(std::iter::once(&cover).chain(gallery)).len();
    let ratings = match item.get("ratings") {
        Some(Value::Object(o)) if !o.is_empty() => Value::Object(o.clone()),
        _ => json!({}),
    };
    let description = Some(text(item, "full_description")).filter(|d| !d.is_empty()).unwrap_or_else(|| text(item, "description"));
    json!({
        "starter": kind == "SAMPLE_APP" && name.contains("Official FlutterFlow Template"),
        "featured": FEATURED.contains(&id.as_str()),
        "platforms": list(item, "supported_platforms"),
        "features": list(item, "flutterflow_features"),
        "services": list(item, "third_party_services"),
        "objects": objects,
        "ratings": ratings,
        "updated": text(item, "last_updated").chars().take(10).collect::<String>(),
        "demo": text(item, "run_mode_url"),
        "documentation": text(item, "documentation_url"),
        "tags": list(item, "tags"),
        "version": item.get("version").cloned().unwrap_or(Value::Null),
        "images": images,
        "gallery": photos,
        "instructions": text(item, "usage_instructions"),
        "id": id,
        "name": name,
        "kind": kind,
        "category": text(item, "category"),
        "description": description,
        "price": item.get("price_cents").cloned().unwrap_or(Value::Null),
        "available": available,
        "downloads": item.get("num_times_added").filter(|n| n.as_f64().is_some_and(|x| x != 0.0)).cloned().unwrap_or(json!(0)),
    })
}

/// The catalogue's listings of `root`, the most added first (then by name): what the Templates page shows.
pub fn listings(root: &Path) -> Result<Vec<Value>, String> {
    let items = raw_items(root)?;
    let sources = super::Sources::from_items(root, &items);
    let mut out: Vec<Value> = items.iter().map(|item| {
        let id = item.get("objectID").and_then(Value::as_str).unwrap_or("");
        listing(item, sources.item(id).is_some())
    }).collect();
    out.sort_by(|a, b| {
        let d = |v: &Value| v["downloads"].as_f64().unwrap_or(0.0);
        d(b).partial_cmp(&d(a)).unwrap_or(std::cmp::Ordering::Equal).then_with(|| a["name"].as_str().unwrap_or("").cmp(b["name"].as_str().unwrap_or("")))
    });
    Ok(out)
}

/// The folder of the listings' cover thumbnails.
fn thumbnails_dir() -> PathBuf {
    crate::brand::cache_dir().join("marketplace-thumbnails")
}

/// The cover thumbnail of a listing (360 × 230 at most, JPEG), made from `cover` (a file of the marketplace's media)
/// when it is missing or older than the cover; None when the picture can't be read. It is named by the cover too
/// (`<id>-<start of the cover's name>.jpg`): a new cover (« Update marketplace ») gets its own.
pub fn thumbnail(id: &str, cover: &Path) -> Option<PathBuf> {
    if !valid_id(id) {
        return None;
    }
    let stem: String = cover.file_stem().map(|s| s.to_string_lossy().chars().filter(char::is_ascii_alphanumeric).take(12).collect()).unwrap_or_default();
    let out = thumbnails_dir().join(format!("{id}-{stem}.jpg"));
    let modified = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    if let (Some(t), Some(c)) = (modified(&out), modified(cover)) {
        if t >= c {
            return Some(out);
        }
    }
    let bytes = std::fs::read(cover).ok()?;
    let image = image::load_from_memory(&bytes).ok()?;
    let image = image.thumbnail(360, 230).to_rgb8();
    std::fs::create_dir_all(out.parent()?).ok()?;
    let tmp = out.with_extension(format!("{}.tmp", std::process::id()));
    let mut file = std::io::BufWriter::new(std::fs::File::create(&tmp).ok()?);
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut file, 83).encode_image(&image).ok()?;
    drop(file);
    std::fs::rename(&tmp, &out).ok()?;
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn media_are_named_as_the_collector_names_them() {
        let url = "https://firebasestorage.googleapis.com/v0/b/x/o/a%2Fcover.PNG?alt=media";
        let path = media_path(url);
        assert!(path.starts_with("media/") && path.ends_with(".png"), "{path}");
        assert!(media_path("https://example.com/picture").ends_with(".img"));
    }
}
