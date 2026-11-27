//! FullApp's copy of the FlutterFlow marketplace (`marketplace-local`), brought up to date by FullApp itself, without
//! an account: `fullapp --marketplace-update [<marketplace-local>]`, and « Update marketplace » on the Templates page.
//!
//! 1. The catalogue: the published listings (`marketplace_items` where `status == PUBLISHED`) read from the
//!    marketplace's public Firestore at one read time: their count (`runAggregationQuery`), then 100 at a time in the
//!    order of their names (`runQuery`), the total checked; each listing as the former `catalog.mjs` wrote it.
//! 2. The free templates' sources: a listing without a price (none, or 0) whose project FlutterFlow stores
//!    (`content_storage_path`, in the bucket of its cover) has its serialized project fetched as
//!    `templates/<id>.pbtxt`, when new, or when its listing's version or last update changed since it was fetched
//!    (`sources-state.json`; `refresh` fetches them all again).
//! 3. The listings' pictures (cover, gallery, screenshots): those missing fetched as `catalog::media_path` names them
//!    (`media/<sha256 of the address>[:2]/<sha256><ext>`).
//! 4. The checks of the former `build.py`: every listing once and as many as counted, every free source there and
//!    read by `proto::decode` (with no field the learned schema doesn't know: one would be lost on import), every
//!    picture there; `checksums.json` (size, SHA-256 and message of each source) and `decode-report.json`.
//!
//! `catalog.json` and `free-sources.json` are written last (through a temporary file, then renamed): the Templates
//! page sees the new listings once their sources and pictures are there. Downloads go through temporary files too;
//! the update can be stopped and run again, it goes on where it was. It is polite to the service: a few requests at
//! once (`workers`), at most `rate` a second, waiting as asked when it answers 429 or 503, and the files it has are
//! not fetched again. What changed (listings, prices, reviews, sources, pictures) is in `update-report.json`.

use super::catalog::{hex, media_path, valid_id};
use super::files::Item;
use super::json::{self, obj, Obj, J};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const FIRESTORE: &str = "https://firestore.googleapis.com/v1/projects/flutterflow-io-6f20/databases/(default)/documents";
const SITE: &str = "https://marketplace.flutterflow.io/";
const STORAGE_HOST: &str = "firebasestorage.googleapis.com";
/// The listing's fields kept (`content_storage_path` gives the source's address and isn't kept).
const FIELDS: &[&str] = &["name", "status", "type", "category", "price_cents", "description", "full_description", "documentation_url",
    "cover_image_url", "gallery_image_urls", "screenshot_urls", "keywords", "tags", "flutterflow_features", "supported_platforms",
    "third_party_services", "usage_instructions", "version", "last_updated", "run_mode_url", "num_times_added", "ratings",
    "content_storage_path", "objects", "template_type", "is_storing_project_proto", "sample_app_type"];
const FROM: &str = r#"[{"collectionId":"marketplace_items"}]"#;
const WHERE: &str = r#"{"fieldFilter":{"field":{"fieldPath":"status"},"op":"EQUAL","value":{"stringValue":"PUBLISHED"}}}"#;
/// The HTTP statuses that say an address is dead: not tried again in this update.
const DEAD: &[u16] = &[400, 401, 403, 404, 410];

/// How an update runs.
#[derive(Clone, Debug)]
pub struct Options {
    /// Downloads at once.
    pub workers: usize,
    /// Requests a second at most (0: no limit).
    pub rate: f64,
    /// Every source fetched again, changed or not.
    pub refresh: bool,
    /// The listings' pictures fetched too.
    pub media: bool,
    /// Listings per page of the catalogue.
    pub page: usize,
    /// A stand-in server every address goes to (`https://host/path` → `<via>/host/path`): the tests'.
    pub via: Option<String>,
}

impl Default for Options {
    fn default() -> Self {
        Options { workers: 8, rate: 25.0, refresh: false, media: true, page: 100, via: None }
    }
}

/// An update's progress, shared with whoever shows it; `stop` asks it to stop (it can be run again to go on).
#[derive(Default)]
pub struct Progress {
    pub stop: AtomicBool,
    step: Mutex<Step>,
}

/// Where an update is: its phase, and how many of the phase's files are done.
#[derive(Clone, Default, Debug)]
pub struct Step {
    pub phase: &'static str,
    pub done: usize,
    pub total: usize,
    pub failed: usize,
    pub bytes: u64,
}

impl Progress {
    pub fn step(&self) -> Step {
        self.step.lock().unwrap().clone()
    }

    pub fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    fn begin(&self, phase: &'static str, total: usize) {
        *self.step.lock().unwrap() = Step { phase, total, ..Default::default() };
    }

    fn advance(&self, failed: bool, bytes: u64) {
        let mut s = self.step.lock().unwrap();
        s.done += 1;
        s.failed += failed as usize;
        s.bytes += bytes;
    }
}

/// What an update did and found.
#[derive(Default, Debug)]
pub struct Report {
    /// The catalogue's read time, and the one before (none: a first update).
    pub fetched_at: String,
    pub previous: Option<String>,
    pub listings: usize,
    pub added: Vec<String>,
    pub removed: Vec<String>,
    /// Listings with any field changed, and among them those whose price, reviews, or version changed.
    pub changed: usize,
    pub price: Vec<String>,
    pub ratings: usize,
    pub revised: Vec<String>,
    pub sources: usize,
    pub sources_new: Vec<String>,
    pub sources_updated: Vec<String>,
    /// Sources fetched again and found the same, and sources kept without fetching.
    pub sources_same: usize,
    pub sources_kept: usize,
    pub sources_removed: Vec<String>,
    pub sources_failed: BTreeMap<String, String>,
    pub media: usize,
    pub media_fetched: usize,
    pub media_failed: BTreeMap<String, String>,
    pub bytes: u64,
    /// The sources by message (FFProject, FFWidgetClass, FFCustomCode).
    pub schemas: BTreeMap<String, usize>,
    /// The fields the learned schema doesn't know (`<message context> #<field number>`) and the sources having them.
    pub unknown_fields: BTreeMap<String, BTreeSet<String>>,
    /// What the checks found wrong (empty: the folder is complete and every source reads).
    pub problems: Vec<String>,
    pub seconds: BTreeMap<&'static str, f64>,
}

impl Report {
    /// One line for the Templates page and the command line.
    pub fn summary(&self) -> String {
        let mut parts = vec![format!("{} listings", self.listings)];
        let mut listing = vec![];
        if self.previous.is_some() {
            listing.push(format!("{} new", self.added.len()));
            listing.push(format!("{} removed", self.removed.len()));
            listing.push(format!("{} changed", self.changed));
            if !self.price.is_empty() {
                listing.push(format!("{} prices", self.price.len()));
            }
            if self.ratings > 0 {
                listing.push(format!("{} reviews", self.ratings));
            }
        }
        if !listing.is_empty() {
            parts[0] += &format!(" ({})", listing.join(", "));
        }
        parts.push(format!("{} sources ({} new, {} updated)", self.sources, self.sources_new.len(), self.sources_updated.len()));
        parts.push(format!("{} pictures fetched", self.media_fetched));
        let failed = self.sources_failed.len() + self.media_failed.len();
        if failed > 0 {
            parts.push(format!("{failed} downloads failed"));
        }
        parts.push(if self.problems.is_empty() { "checks passed".into() } else { format!("{} problems", self.problems.len()) });
        format!("{} · {}", parts.join(" · "), duration(self.seconds.get("total").copied().unwrap_or(0.0)))
    }

    fn to_value(&self) -> serde_json::Value {
        serde_json::json!({
            "fetchedAt": self.fetched_at, "previous": self.previous, "listings": self.listings, "added": self.added,
            "removed": self.removed, "changed": self.changed, "priceChanged": self.price, "ratingsChanged": self.ratings,
            "revised": self.revised, "sources": self.sources, "sourcesNew": self.sources_new, "sourcesUpdated": self.sources_updated,
            "sourcesSame": self.sources_same, "sourcesKept": self.sources_kept, "sourcesRemoved": self.sources_removed,
            "sourcesFailed": self.sources_failed, "media": self.media, "mediaFetched": self.media_fetched,
            "mediaFailed": self.media_failed, "bytes": self.bytes, "schemas": self.schemas, "unknownFields": self.unknown_fields,
            "problems": self.problems, "seconds": self.seconds,
        })
    }
}

fn duration(seconds: f64) -> String {
    let s = seconds.round() as u64;
    if s >= 60 { format!("{} min {:02} s", s / 60, s % 60) } else { format!("{seconds:.1} s") }
}

/// The pace of the requests: one start every `interval` at most, held back when the service asks to wait.
struct Pace {
    next: Mutex<Instant>,
    interval: Duration,
}

impl Pace {
    fn new(rate: f64) -> Pace {
        let interval = if rate > 0.0 { Duration::from_secs_f64(1.0 / rate) } else { Duration::ZERO };
        Pace { next: Mutex::new(Instant::now()), interval }
    }

    fn wait(&self) {
        let at = {
            let mut next = self.next.lock().unwrap();
            let at = (*next).max(Instant::now());
            *next = at + self.interval;
            at
        };
        let now = Instant::now();
        if at > now {
            std::thread::sleep(at - now);
        }
    }

    /// No request starts for `d`.
    fn hold(&self, d: Duration) {
        let mut next = self.next.lock().unwrap();
        let until = Instant::now() + d;
        if *next < until {
            *next = until;
        }
    }
}

/// How the requests go out: their pace and where (the service, or a stand-in).
struct Net {
    pace: Pace,
    via: Option<String>,
}

enum Failure {
    /// The address is dead (404…): not tried again.
    Dead(String),
    /// Worth trying again, after the time the service asked for, if it did.
    Again(String, Option<Duration>),
}

impl Net {
    fn url(&self, url: &str) -> String {
        match (&self.via, url.split_once("://")) {
            (Some(via), Some((_, rest))) => format!("{}/{rest}", via.trim_end_matches('/')),
            _ => url.to_string(),
        }
    }

    /// Why a status isn't a success, and whether to try again (the pace held back on 429 and 503).
    fn status(&self, response: &fullapp_kit::http::Response) -> Result<(), Failure> {
        let status = response.status();
        if status.is_success() {
            return Ok(());
        }
        let code = status.as_u16();
        let why = format!("HTTP Error {code}: {}", status.canonical_reason().unwrap_or(""));
        if DEAD.contains(&code) {
            return Err(Failure::Dead(why));
        }
        let after = response.headers().get("retry-after").and_then(|v| v.to_str().ok()).and_then(|v| v.trim().parse::<u64>().ok())
            .map(|s| Duration::from_secs(s.min(300)));
        if code == 429 || code == 503 {
            self.pace.hold(after.unwrap_or(Duration::from_secs(5)));
        }
        Err(Failure::Again(why, after))
    }

    /// A Firestore operation's answer (three tries).
    fn post(&self, operation: &str, body: &str) -> Result<J, String> {
        let url = self.url(&format!("{FIRESTORE}:{operation}"));
        let mut last = String::new();
        for attempt in 0..3 {
            self.pace.wait();
            let sent = fullapp_kit::http::client().map_err(|e| e.to_string())
                .and_then(|c| c.post(&url).header("Content-Type", "application/json").body(body.to_string()).timeout(Duration::from_secs(120)).send()
                    .map_err(|e| e.to_string()));
            let wait = match sent {
                Ok(response) => match self.status(&response) {
                    Ok(()) => {
                        let text = response.text().map_err(|e| format!("{operation}: {e}"))?;
                        return json::loads(&text).map_err(|e| format!("{operation}: {e}"));
                    }
                    Err(Failure::Dead(why)) => return Err(format!("{operation} {why}")),
                    Err(Failure::Again(why, after)) => {
                        last = format!("{operation} {why}");
                        after
                    }
                },
                Err(e) => {
                    last = format!("{operation}: {e}");
                    None
                }
            };
            if attempt < 2 {
                std::thread::sleep(wait.unwrap_or(Duration::from_secs(1 << attempt)));
            }
        }
        Err(last)
    }

    /// The file at `url` written to `dest` (through a temporary file): its size.
    fn get_once(&self, url: &str, dest: &Path) -> Result<u64, Failure> {
        static PART: AtomicUsize = AtomicUsize::new(0);
        self.pace.wait();
        let client = fullapp_kit::http::client().map_err(|e| Failure::Again(e.to_string(), None))?;
        let mut response = client.get(self.url(url)).timeout(Duration::from_secs(300)).send()
            .map_err(|e| Failure::Again(format!("<urlopen error {e}>"), None))?;
        self.status(&response)?;
        let content_type = response.headers().get("content-type").and_then(|v| v.to_str().ok())
            .map(|t| t.split(';').next().unwrap_or("").trim().to_lowercase()).unwrap_or_default();
        if content_type == "text/html" || content_type == "application/json" {
            return Err(Failure::Again("Unexpected response type".into(), None));
        }
        let length = response.content_length();
        let parent = dest.parent().ok_or_else(|| Failure::Dead("no folder".into()))?;
        std::fs::create_dir_all(parent).map_err(|e| Failure::Again(e.to_string(), None))?;
        let name = dest.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let tmp = parent.join(format!("{name}.{}-{}.part", std::process::id(), PART.fetch_add(1, Ordering::Relaxed)));
        let written = std::fs::File::create(&tmp).and_then(|mut file| std::io::copy(&mut response, &mut file));
        let size = match written {
            Ok(n) if n > 0 && length.is_none_or(|l| l == n) => n,
            Ok(_) => {
                let _ = std::fs::remove_file(&tmp);
                return Err(Failure::Again("Incomplete response".into(), None));
            }
            Err(e) => {
                let _ = std::fs::remove_file(&tmp);
                return Err(Failure::Again(e.to_string(), None));
            }
        };
        std::fs::rename(&tmp, dest).map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            Failure::Again(e.to_string(), None)
        })?;
        Ok(size)
    }

    /// `get_once`, tried three times unless the address is dead or the update stops.
    fn get(&self, url: &str, dest: &Path, progress: &Progress) -> Result<u64, String> {
        let mut last = String::new();
        for attempt in 0..3 {
            match self.get_once(url, dest) {
                Ok(n) => return Ok(n),
                Err(Failure::Dead(why)) => return Err(why),
                Err(Failure::Again(why, after)) => {
                    last = why;
                    if attempt == 2 || progress.stopped() {
                        break;
                    }
                    std::thread::sleep(after.unwrap_or(Duration::from_secs(1 << attempt)));
                }
            }
        }
        Err(last)
    }
}

/// A Firestore value as the former collector read it: lists and maps by their values, integers as numbers, anything
/// else as its only value (text, number, boolean, null, time, reference…).
pub fn firestore_value(v: &J) -> J {
    if let Some(a) = v.get("arrayValue") {
        return J::Arr(a.get("values").map(J::items).unwrap_or(&[]).iter().map(firestore_value).collect());
    }
    if let Some(m) = v.get("mapValue") {
        return J::Obj(m.get("fields").and_then(J::as_obj).map(|f| f.iter().map(|(k, x)| (k.clone(), firestore_value(x))).collect()).unwrap_or_default());
    }
    if let Some(i) = v.get("integerValue") {
        return match i {
            J::Str(s) => s.trim().parse::<i64>().map(J::Int).or_else(|_| s.trim().parse::<f64>().map(J::Float)).unwrap_or(J::Null),
            other => other.clone(),
        };
    }
    v.as_obj().and_then(|o| o.values().next()).cloned().unwrap_or(J::Null)
}

/// JavaScript's `encodeURIComponent`.
pub fn encode_uri_component(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// The address of a free listing's source: the object at `path` in the bucket of its cover.
pub fn source_url(id: &str, cover: &str, path: &str) -> Result<String, String> {
    let unexpected = || format!("Unexpected published storage path for {id}");
    let rest = cover.strip_prefix("https://").ok_or_else(unexpected)?;
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let host = rest[..end].to_lowercase();
    let pathname = rest[end..].split(['?', '#']).next().unwrap_or("");
    if host != STORAGE_HOST || !path.starts_with(&format!("marketplace/items/{id}/")) {
        return Err(unexpected());
    }
    let bucket = pathname.split("/o/").next().unwrap_or("");
    Ok(format!("https://{host}{bucket}/o/{}?alt=media", encode_uri_component(path)))
}

/// The published listings at one read time, as the former collector wrote them: (catalog.json, free-sources.json).
fn read_marketplace(net: &Net, page: usize) -> Result<(J, Vec<J>), String> {
    let count = net.post("runAggregationQuery", &format!(
        r#"{{"structuredAggregationQuery":{{"structuredQuery":{{"from":{FROM},"where":{WHERE}}},"aggregations":[{{"alias":"total","count":{{}}}}]}}}}"#))?;
    let first = count.items().first().ok_or("runAggregationQuery: no answer")?;
    let expected = match firestore_value(first.sub("result").sub("aggregateFields").sub("total")) {
        J::Int(n) => n as usize,
        _ => return Err("runAggregationQuery: no count".into()),
    };
    let fetched_at = first.str_at("readTime").ok_or("runAggregationQuery: no read time")?.to_string();
    let select = FIELDS.iter().map(|f| format!(r#"{{"fieldPath":"{f}"}}"#)).collect::<Vec<_>>().join(",");
    let mut items = vec![];
    let mut sources = vec![];
    let mut start_at = String::new();
    loop {
        let body = format!(r#"{{"readTime":{},"structuredQuery":{{"from":{FROM},"where":{WHERE},"select":{{"fields":[{select}]}},"orderBy":[{{"field":{{"fieldPath":"__name__"}},"direction":"ASCENDING"}}]{start_at},"limit":{page}}}}}"#,
            json::dumps(&J::Str(fetched_at.clone())));
        let answer = net.post("runQuery", &body)?;
        let docs: Vec<&J> = answer.items().iter().filter_map(|x| x.get("document")).collect();
        for doc in &docs {
            let name = doc.str_at("name").unwrap_or("");
            let id = name.rsplit('/').next().unwrap_or("").to_string();
            let mut h: Obj = doc.get("fields").and_then(J::as_obj).map(|f| f.iter().map(|(k, v)| (k.clone(), firestore_value(v))).collect()).unwrap_or_default();
            let path = h.shift_remove("content_storage_path");
            let price = h.get("price_cents").cloned();
            let free = match &price {
                None | Some(J::Null) => true,
                Some(J::Int(0)) => true,
                Some(J::Float(f)) => *f == 0.0,
                _ => false,
            };
            if let (true, Some(J::Str(path))) = (free, &path) {
                if !path.is_empty() {
                    let cover = h.get("cover_image_url").and_then(J::as_str).unwrap_or("");
                    let mut s = Obj::new();
                    s.insert("id".into(), J::Str(id.clone()));
                    for (key, field) in [("name", "name"), ("type", "type")] {
                        if let Some(v) = h.get(field) {
                            s.insert(key.into(), v.clone());
                        }
                    }
                    s.insert("priceBasis".into(), J::from(if matches!(price, None | Some(J::Null)) { "omitted" } else { "zero" }));
                    for (key, field) in [("objects", "objects"), ("templateType", "template_type"), ("projectProto", "is_storing_project_proto")] {
                        if let Some(v) = h.get(field) {
                            s.insert(key.into(), v.clone());
                        }
                    }
                    s.insert("source".into(), J::Str(source_url(&id, cover, path)?));
                    sources.push(J::Obj(s));
                }
            }
            h.insert("objectID".into(), J::Str(id));
            items.push(J::Obj(h));
        }
        if docs.len() < page {
            break;
        }
        let last = docs.last().and_then(|d| d.str_at("name")).unwrap_or("");
        start_at = format!(r#","startAt":{{"values":[{{"referenceValue":{}}}],"before":false}}"#, json::dumps(&J::from(last)));
    }
    let ids: BTreeSet<&str> = items.iter().filter_map(|i| i.str_at("objectID")).collect();
    if ids.len() != expected || items.len() != expected {
        return Err(format!("Incomplete snapshot: {} / {expected}", items.len()));
    }
    let catalog = obj([("fetchedAt", J::Str(fetched_at)), ("source", J::from(SITE)), ("expected", J::Int(expected as i64)), ("items", J::Arr(items))]);
    Ok((catalog, sources))
}

/// What a source was fetched for: its listing's version and last update.
fn mark(item: Option<&J>) -> J {
    let field = |k: &str| item.and_then(|i| i.get(k)).cloned().unwrap_or(J::Null);
    obj([("version", field("version")), ("updated", field("last_updated"))])
}

fn same_mark(a: &J, b: &J) -> bool {
    ["version", "updated"].iter().all(|k| json::dumps(a.get(k).unwrap_or(&J::Null)) == json::dumps(b.get(k).unwrap_or(&J::Null)))
}

fn read_json(path: &Path) -> Option<J> {
    std::fs::read_to_string(path).ok().and_then(|t| json::loads(&t).ok())
}

fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    let tmp = path.with_file_name(format!("{}.{}.tmp", path.file_name().unwrap_or_default().to_string_lossy(), std::process::id()));
    std::fs::write(&tmp, text).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("{}: {e}", path.display()))
}

fn write_state(root: &Path, state: &BTreeMap<String, J>) -> Result<(), String> {
    let v = J::Obj(state.iter().map(|(k, v)| (k.clone(), v.clone())).collect());
    write_atomic(&root.join("sources-state.json"), &json::dumps(&v))
}

fn sha256_of(path: &Path) -> Option<String> {
    std::fs::read(path).ok().filter(|b| !b.is_empty()).map(|b| hex(&Sha256::digest(&b)))
}

fn non_empty(path: &Path) -> bool {
    std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() > 0)
}

/// Jobs run `workers` at a time until done or stopped.
fn parallel<T: Sync>(jobs: &[T], workers: usize, progress: &Progress, each: impl Fn(&T) + Sync) {
    let next = AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..workers.max(1).min(jobs.len().max(1)) {
            s.spawn(|| loop {
                if progress.stopped() {
                    break;
                }
                let Some(job) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) else { break };
                each(job);
            });
        }
    });
}

/// The folder taken by one update at a time.
struct Lock(PathBuf);

impl Lock {
    fn take(root: &Path) -> Result<Lock, String> {
        let path = root.join(".update.lock");
        for _ in 0..2 {
            match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(mut file) => {
                    use std::io::Write;
                    let _ = write!(file, "{}", std::process::id());
                    return Ok(Lock(path));
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    let pid: Option<u32> = std::fs::read_to_string(&path).ok().and_then(|t| t.trim().parse().ok());
                    if pid.is_some_and(alive) {
                        return Err(format!("An update of {} is already running (process {}).", root.display(), pid.unwrap_or(0)));
                    }
                    let _ = std::fs::remove_file(&path);
                }
                Err(e) => return Err(format!("{}: {e}", path.display())),
            }
        }
        Err(format!("{}: can't be taken", path.display()))
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn alive(pid: u32) -> bool {
    if pid == std::process::id() {
        return true;
    }
    if cfg!(unix) {
        std::process::Command::new("kill").args(["-0", &pid.to_string()]).stderr(std::process::Stdio::null()).status().is_ok_and(|s| s.success())
    } else {
        false
    }
}

/// The addresses of a listing's pictures in their order, each once: cover, gallery, screenshots.
fn picture_urls(item: &J) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let cover = item.get("cover_image_url").into_iter();
    let lists = ["gallery_image_urls", "screenshot_urls"].into_iter().flat_map(|k| item.get(k).map(J::items).unwrap_or(&[]));
    for u in cover.chain(lists) {
        if let Some(u) = u.as_str().filter(|u| !u.is_empty()) {
            if !out.iter().any(|x| x == u) {
                out.push(u.to_string());
            }
        }
    }
    out
}

/// The sources' and pictures' checks of the folder (the former build.py's), with `checksums.json` and
/// `decode-report.json` as their text.
pub struct Checks {
    pub problems: Vec<String>,
    pub checksums: String,
    pub decode_report: String,
    pub schemas: BTreeMap<String, usize>,
    pub unknown_fields: BTreeMap<String, BTreeSet<String>>,
}

/// The checks of `root` for the catalogue's `items` and the free `sources` it gives.
pub fn check(root: &Path, items: &[J], sources: &[J], media: bool) -> Checks {
    let mut problems = vec![];
    let mut seen = BTreeSet::new();
    for item in items {
        let id = item.str_at("objectID").unwrap_or("");
        if !valid_id(id) {
            problems.push(format!("Invalid listing identifier {id:?}"));
        }
        if !seen.insert(id) {
            problems.push(format!("Duplicate listing {id}"));
        }
    }
    let by_id: HashMap<&str, &J> = items.iter().filter_map(|i| Some((i.str_at("objectID")?, i))).collect();
    let ids: Vec<&str> = sources.iter().filter_map(|s| s.str_at("id")).collect();
    let results: Mutex<HashMap<&str, Result<(usize, String, &'static str, J, BTreeSet<String>), String>>> = Mutex::new(HashMap::new());
    let workers = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    parallel(&ids, workers, &Progress::default(), |id| {
        let got = (|| -> Result<(usize, String, &'static str, J, BTreeSet<String>), String> {
            let item = by_id.get(id).ok_or("not in the catalogue")?;
            let text = |k: &str| item.str_at(k).map(str::to_string);
            let it = Item { id: id.to_string(), name: text("name").unwrap_or_default(), kind: text("type").unwrap_or_default(),
                template_type: text("template_type"), project_proto: item.get("is_storing_project_proto") == Some(&J::Bool(true)) };
            let schema = it.schema();
            let bytes = std::fs::read(root.join(format!("templates/{id}.pbtxt"))).map_err(|e| e.to_string())?;
            if bytes.is_empty() {
                return Err("empty".to_string());
            }
            let decoded = super::proto::decode(&bytes, schema)?;
            if decoded.as_obj().is_none_or(|o| o.is_empty()) {
                return Err("empty once decoded".to_string());
            }
            let unknown = super::proto::unknown_fields(&bytes, schema);
            let count = |k: &str| J::Int(decoded.get(k).map(|v| match v { J::Obj(o) => o.len(), J::Arr(a) => a.len(), _ => 0 }).unwrap_or(0) as i64);
            let report = match schema {
                "FFProject" => obj([("schema", J::from(schema)), ("name", decoded.get("name").cloned().unwrap_or(J::Null)), ("widgetClasses", count("widgetClasses")),
                    ("pages", count("pageKeys")), ("components", count("componentKeys"))]),
                "FFWidgetClass" => match decoded.get("name") {
                    Some(name) => obj([("schema", J::from(schema)), ("name", name.clone())]),
                    None => obj([("schema", J::from(schema))]),
                },
                _ => obj([("schema", J::from(schema))]),
            };
            Ok((bytes.len(), hex(&Sha256::digest(&bytes)), schema, report, unknown))
        })();
        results.lock().unwrap().insert(*id, got);
    });
    let mut results = results.into_inner().unwrap();
    let mut checksums = Obj::new();
    let mut report = BTreeMap::new();
    let mut schemas = BTreeMap::new();
    let mut unknown_fields: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for id in &ids {
        match results.remove(id) {
            Some(Ok((size, sha, schema, entry, unknown))) => {
                checksums.insert(id.to_string(), obj([("bytes", J::Int(size as i64)), ("sha256", J::Str(sha)), ("schema", J::from(schema))]));
                report.insert(id.to_string(), entry);
                *schemas.entry(schema.to_string()).or_insert(0) += 1;
                for field in unknown {
                    unknown_fields.entry(field).or_default().insert(id.to_string());
                }
            }
            Some(Err(e)) => problems.push(format!("Template verification failed: {id} ({e})")),
            None => problems.push(format!("Template verification failed: {id}")),
        }
    }
    if !unknown_fields.is_empty() {
        let sources: BTreeSet<&String> = unknown_fields.values().flatten().collect();
        problems.push(format!("{} sources have {} fields the learned schema doesn't know (lost on import until it is learned again): {}",
            sources.len(), unknown_fields.len(), unknown_fields.keys().take(5).cloned().collect::<Vec<_>>().join(", ")));
    }
    if media {
        let mut missing = BTreeSet::new();
        for item in items {
            for url in picture_urls(item) {
                if !non_empty(&root.join(media_path(&url))) {
                    missing.insert(url);
                }
            }
        }
        if !missing.is_empty() {
            problems.push(format!("Missing {} catalogue images (see media-errors.json).", missing.len()));
        }
    }
    let report = J::Obj(report.into_iter().collect());
    Checks { problems, checksums: json::dumps_ascii(&J::Obj(checksums), Some(2)), decode_report: json::dumps(&report), schemas, unknown_fields }
}

/// The listings' changes since the catalogue before.
fn compare(report: &mut Report, before: &[J], after: &[J]) {
    let old: HashMap<&str, &J> = before.iter().filter_map(|i| Some((i.str_at("objectID")?, i))).collect();
    let new: HashMap<&str, &J> = after.iter().filter_map(|i| Some((i.str_at("objectID")?, i))).collect();
    let field = |i: &J, k: &str| json::to_value(i.get(k).unwrap_or(&J::Null));
    for item in after {
        let id = item.str_at("objectID").unwrap_or("");
        let Some(was) = old.get(id) else {
            report.added.push(id.to_string());
            continue;
        };
        if json::to_value(was) == json::to_value(item) {
            continue;
        }
        report.changed += 1;
        if field(was, "price_cents") != field(item, "price_cents") {
            report.price.push(id.to_string());
        }
        if field(was, "ratings") != field(item, "ratings") {
            report.ratings += 1;
        }
        if field(was, "version") != field(item, "version") || field(was, "last_updated") != field(item, "last_updated") {
            report.revised.push(id.to_string());
        }
    }
    report.removed = before.iter().filter_map(|i| i.str_at("objectID")).filter(|id| !new.contains_key(id)).map(str::to_string).collect();
}

/// The marketplace folder `root` brought up to date (created when missing): see the module's description.
pub fn update(root: &Path, how: &Options, progress: &Progress) -> Result<Report, String> {
    let started = Instant::now();
    let templates = root.join("templates");
    std::fs::create_dir_all(&templates).map_err(|e| format!("{}: {e}", templates.display()))?;
    let _lock = Lock::take(root)?;
    let net = Net { pace: Pace::new(how.rate), via: how.via.clone() };
    let mut report = Report::default();
    let mut seconds = BTreeMap::new();

    // What each source here was fetched for: its listing in the catalogue before (when this folder wasn't updated
    // by FullApp yet), kept before the catalogue changes so a stopped update knows it when run again.
    progress.begin("Reading the catalog", 0);
    let before = read_json(&root.join("catalog.json"));
    let before_items: Vec<J> = before.as_ref().map(|c| c.sub("items").items().to_vec()).unwrap_or_default();
    report.previous = before.as_ref().and_then(|c| c.str_at("fetchedAt")).map(str::to_string);
    let mut state: BTreeMap<String, J> = read_json(&root.join("sources-state.json")).and_then(|s| s.as_obj().cloned()).unwrap_or_default().into_iter().collect();
    let old: HashMap<&str, &J> = before_items.iter().filter_map(|i| Some((i.str_at("objectID")?, i))).collect();
    let mut on_disk = BTreeSet::new();
    for entry in std::fs::read_dir(&templates).map_err(|e| e.to_string())?.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(".part") || name.ends_with(".tmp") {
            let _ = std::fs::remove_file(entry.path());
        } else if let Some(id) = name.strip_suffix(".pbtxt") {
            on_disk.insert(id.to_string());
            if let (false, Some(item)) = (state.contains_key(id), old.get(id)) {
                state.insert(id.to_string(), mark(Some(*item)));
            }
        }
    }
    state.retain(|id, _| on_disk.contains(id));
    write_state(root, &state)?;

    let (catalog, sources) = read_marketplace(&net, how.page.max(1))?;
    report.fetched_at = catalog.str_at("fetchedAt").unwrap_or("").to_string();
    let items = catalog.sub("items").items();
    report.listings = items.len();
    report.sources = sources.len();
    compare(&mut report, &before_items, items);
    seconds.insert("catalog", started.elapsed().as_secs_f64());

    // The sources.
    let by_id: HashMap<&str, &J> = items.iter().filter_map(|i| Some((i.str_at("objectID")?, i))).collect();
    let mut jobs = vec![];
    for s in &sources {
        let (Some(id), Some(url)) = (s.str_at("id"), s.str_at("source")) else { continue };
        if !valid_id(id) {
            return Err(format!("Invalid listing identifier {id:?}"));
        }
        let wanted = mark(by_id.get(id).copied());
        let path = templates.join(format!("{id}.pbtxt"));
        let current = non_empty(&path) && state.get(id).is_some_and(|m| same_mark(m, &wanted));
        if how.refresh || !current {
            jobs.push((id.to_string(), url.to_string(), wanted, path));
        } else {
            report.sources_kept += 1;
        }
    }
    let phase = Instant::now();
    progress.begin("Fetching template sources", jobs.len());
    let state = Mutex::new(state);
    let outcomes: Mutex<Vec<(usize, Result<(bool, bool), String>)>> = Mutex::new(vec![]);
    let order: HashMap<&str, usize> = jobs.iter().enumerate().map(|(i, j)| (j.0.as_str(), i)).collect();
    parallel(&jobs, how.workers, progress, |(id, url, wanted, path)| {
        let before = sha256_of(path);
        let got = net.get(url, path, progress).map(|size| {
            let sha = sha256_of(path).unwrap_or_default();
            let mut m = wanted.clone();
            if let J::Obj(o) = &mut m {
                o.insert("sha256".into(), J::Str(sha.clone()));
            }
            let mut state = state.lock().unwrap();
            state.insert(id.clone(), m);
            if state.len() % 25 == 0 {
                let _ = write_state(root, &state);
            }
            (size, before.is_none(), before.as_deref() != Some(sha.as_str()))
        });
        progress.advance(got.is_err(), got.as_ref().map(|g| g.0).unwrap_or(0));
        outcomes.lock().unwrap().push((order[id.as_str()], got.map(|(_, new, changed)| (new, changed))));
    });
    let mut state = state.into_inner().unwrap();
    let mut outcomes = outcomes.into_inner().unwrap();
    outcomes.sort_by_key(|(i, _)| *i);
    let mut source_errors = Obj::new();
    for (i, got) in outcomes {
        let id = &jobs[i].0;
        match got {
            Ok((true, _)) => report.sources_new.push(id.clone()),
            Ok((false, true)) => report.sources_updated.push(id.clone()),
            Ok((false, false)) => report.sources_same += 1,
            Err(why) => {
                source_errors.insert(format!("templates/{id}.pbtxt"), J::Str(why.clone()));
                report.sources_failed.insert(id.clone(), why);
            }
        }
    }
    seconds.insert("sources", phase.elapsed().as_secs_f64());
    report.bytes = progress.step().bytes;
    if progress.stopped() {
        write_state(root, &state)?;
        return Err("Stopped: run the update again to go on where it stopped.".into());
    }
    // The sources of listings no longer free, or no longer published.
    let free: BTreeSet<&str> = sources.iter().filter_map(|s| s.str_at("id")).collect();
    for id in &on_disk {
        if !free.contains(id.as_str()) {
            let _ = std::fs::remove_file(templates.join(format!("{id}.pbtxt")));
            state.remove(id);
            report.sources_removed.push(id.clone());
        }
    }
    write_state(root, &state)?;

    // The listings' pictures.
    let mut media_jobs: Vec<(String, String)> = vec![];
    let mut seen = BTreeSet::new();
    for item in items {
        for url in picture_urls(item) {
            let name = media_path(&url);
            if seen.insert(name.clone()) {
                media_jobs.push((name, url));
            }
        }
    }
    report.media = media_jobs.len();
    let mut media_errors = Obj::new();
    if how.media {
        let phase = Instant::now();
        media_jobs.retain(|(name, _)| !non_empty(&root.join(name)));
        progress.begin("Fetching pictures", media_jobs.len());
        let failures: Mutex<Vec<(usize, String)>> = Mutex::new(vec![]);
        let fetched = AtomicUsize::new(0);
        let order: HashMap<&str, usize> = media_jobs.iter().enumerate().map(|(i, j)| (j.0.as_str(), i)).collect();
        parallel(&media_jobs, how.workers, progress, |(name, url)| {
            let got = net.get(url, &root.join(name), progress);
            progress.advance(got.is_err(), *got.as_ref().unwrap_or(&0));
            match got {
                Ok(_) => {
                    fetched.fetch_add(1, Ordering::Relaxed);
                }
                Err(why) => failures.lock().unwrap().push((order[name.as_str()], why)),
            }
        });
        report.media_fetched = fetched.into_inner();
        report.bytes += progress.step().bytes;
        let mut failures = failures.into_inner().unwrap();
        failures.sort_by_key(|(i, _)| *i);
        for (i, why) in failures {
            media_errors.insert(media_jobs[i].0.clone(), J::Str(why.clone()));
            report.media_failed.insert(media_jobs[i].1.clone(), why);
        }
        seconds.insert("media", phase.elapsed().as_secs_f64());
        if progress.stopped() {
            return Err("Stopped: run the update again to go on where it stopped.".into());
        }
    }

    // The catalogue, then the checks.
    progress.begin("Checking", sources.len());
    let phase = Instant::now();
    write_atomic(&root.join("catalog.json"), &json::dumps_js(&catalog))?;
    write_atomic(&root.join("free-sources.json"), &json::dumps_js(&J::Arr(sources.clone())))?;
    write_atomic(&root.join("sources-errors.json"), &json::dumps_ascii(&J::Obj(source_errors), Some(2)))?;
    if how.media {
        write_atomic(&root.join("media-errors.json"), &json::dumps_ascii(&J::Obj(media_errors), Some(2)))?;
    }
    let checks = check(root, items, &sources, how.media);
    write_atomic(&root.join("checksums.json"), &checks.checksums)?;
    write_atomic(&root.join("decode-report.json"), &checks.decode_report)?;
    report.problems = checks.problems;
    for (id, why) in &report.sources_failed {
        report.problems.insert(0, format!("Source of {id} not fetched: {why}"));
    }
    report.schemas = checks.schemas;
    report.unknown_fields = checks.unknown_fields;
    seconds.insert("checks", phase.elapsed().as_secs_f64());
    seconds.insert("total", started.elapsed().as_secs_f64());
    report.seconds = seconds;
    let text = serde_json::to_string_pretty(&report.to_value()).map_err(|e| e.to_string())?;
    write_atomic(&root.join("update-report.json"), &text)?;
    Ok(report)
}

/// `fullapp --marketplace-update [<marketplace-local>] [--workers N] [--rate R] [--refresh] [--no-media] [--json <file>]`:
/// the folder (else the Templates page's, else `<data>/marketplace-local`) brought up to date; true when every check
/// passed.
pub fn cli(args: &[String], default_root: Option<PathBuf>) -> Result<bool, String> {
    let value = |flag: &str| args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1));
    let root = args.first().filter(|a| !a.starts_with("--")).map(PathBuf::from).or(default_root)
        .unwrap_or_else(|| crate::brand::data_dir().join("marketplace-local"));
    let mut how = Options { refresh: args.iter().any(|a| a == "--refresh"), media: !args.iter().any(|a| a == "--no-media"), ..Default::default() };
    if let Some(n) = value("--workers") {
        how.workers = n.parse().map_err(|_| format!("--workers {n}: a number"))?;
    }
    if let Some(r) = value("--rate") {
        how.rate = r.parse().map_err(|_| format!("--rate {r}: requests a second"))?;
    }
    println!("Updating {} from {SITE}", root.display());
    let progress = Progress::default();
    let done = AtomicBool::new(false);
    let result = std::thread::scope(|s| {
        s.spawn(|| {
            let mut shown = (String::new(), 0usize, Instant::now());
            while !done.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(200));
                let step = progress.step();
                let phase_changed = shown.0 != step.phase;
                if phase_changed || (step.done >= shown.1 + 500) || (shown.2.elapsed() > Duration::from_secs(15) && step.done != shown.1) {
                    if step.total > 0 || phase_changed {
                        println!("{}: {} / {} ({} failed, {:.1} MB)", step.phase, step.done, step.total, step.failed, step.bytes as f64 / 1e6);
                    }
                    shown = (step.phase.to_string(), step.done, Instant::now());
                }
            }
        });
        let result = update(&root, &how, &progress);
        done.store(true, Ordering::Relaxed);
        result
    })?;
    println!("{}", result.summary());
    for problem in &result.problems {
        println!("problem: {problem}");
    }
    if let Some(path) = value("--json") {
        std::fs::copy(root.join("update-report.json"), path).map_err(|e| format!("{path}: {e}"))?;
    }
    println!("report: {}", root.join("update-report.json").display());
    Ok(result.problems.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::sync::Arc;

    #[test]
    fn firestore_values_are_read_as_the_former_collector_read_them() {
        let v = json::loads(r#"{"mapValue":{"fields":{"a":{"integerValue":"12"},"b":{"doubleValue":4.5},"c":{"arrayValue":{}},
            "d":{"nullValue":null},"e":{"stringValue":"x"},"f":{"arrayValue":{"values":[{"booleanValue":true},{"timestampValue":"2026-01-01T00:00:00Z"}]}}}}}"#).unwrap();
        assert_eq!(json::dumps(&firestore_value(&v)), r#"{"a":12,"b":4.5,"c":[],"d":null,"e":"x","f":[true,"2026-01-01T00:00:00Z"]}"#);
    }

    #[test]
    fn a_source_is_the_object_beside_the_cover() {
        let cover = "https://firebasestorage.googleapis.com/v0/b/flutterflow-io-6f20.appspot.com/o/marketplace%2Fitems%2Fabc%2Fcover.png?alt=media&token=t";
        assert_eq!(source_url("abc", cover, "marketplace/items/abc/u1/serialized_proto.pbtxt").unwrap(),
            "https://firebasestorage.googleapis.com/v0/b/flutterflow-io-6f20.appspot.com/o/marketplace%2Fitems%2Fabc%2Fu1%2Fserialized_proto.pbtxt?alt=media");
        assert!(source_url("abc", cover, "marketplace/items/other/x.pbtxt").is_err());
        assert!(source_url("abc", "https://example.com/o/x.png", "marketplace/items/abc/x.pbtxt").is_err());
        assert_eq!(encode_uri_component("a b/é(!)"), "a%20b%2F%C3%A9(!)");
    }

    #[test]
    fn the_fixtures_pass_the_checks() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/marketplace_import/fixtures");
        let items = json::loads(&std::fs::read_to_string(root.join("catalog.json")).unwrap()).unwrap().sub("items").items().to_vec();
        let sources: Vec<J> = items.iter().filter(|i| root.join(format!("templates/{}.pbtxt", i.str_at("objectID").unwrap())).is_file())
            .map(|i| obj([("id", i.get("objectID").unwrap().clone())])).collect();
        let checks = check(&root, &items, &sources, false);
        assert!(checks.problems.is_empty(), "{:?}", checks.problems);
        assert!(checks.unknown_fields.is_empty());
        assert_eq!(checks.schemas.values().sum::<usize>(), sources.len());
        assert!(checks.checksums.contains("\"sha256\": "));
        // A field FlutterFlow would have added since (number 999 at the root) is told.
        let mut bytes = std::fs::read(root.join("templates/Swc1cs83qkMvJjHGawqx.pbtxt")).unwrap();
        bytes.extend([0xB8, 0x3E, 0x01]);
        assert_eq!(super::super::proto::unknown_fields(&bytes, "FFWidgetClass").into_iter().collect::<Vec<_>>(), vec!["^FFWidgetClass #999"]);
    }

    /// A stand-in for the marketplace's Firestore and storage: `docs` (name → fields as Firestore gives them) and
    /// `files` (address without its scheme → bytes); counts the requests by path.
    struct Stand {
        docs: Mutex<Vec<(String, String)>>,
        files: Mutex<HashMap<String, Vec<u8>>>,
        hits: Mutex<Vec<String>>,
    }

    fn serve(stand: Arc<Stand>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            for conn in listener.incoming().flatten() {
                let stand = stand.clone();
                std::thread::spawn(move || {
                    let mut reader = BufReader::new(conn.try_clone().unwrap());
                    let mut conn = conn;
                    loop {
                        let mut line = String::new();
                        if reader.read_line(&mut line).unwrap_or(0) == 0 {
                            return;
                        }
                        let mut parts = line.split_whitespace();
                        let (method, target) = (parts.next().unwrap_or("").to_string(), parts.next().unwrap_or("").to_string());
                        let mut length = 0;
                        loop {
                            let mut h = String::new();
                            reader.read_line(&mut h).unwrap();
                            if h.trim().is_empty() {
                                break;
                            }
                            if let Some((k, v)) = h.split_once(':') {
                                if k.eq_ignore_ascii_case("content-length") {
                                    length = v.trim().parse().unwrap();
                                }
                            }
                        }
                        let mut body = vec![0; length];
                        reader.read_exact(&mut body).unwrap();
                        let path = target.trim_start_matches('/').to_string();
                        stand.hits.lock().unwrap().push(path.clone());
                        let (status, kind, out) = if method == "POST" {
                            (200, "application/json", stand.firestore(&path, &String::from_utf8_lossy(&body)).into_bytes())
                        } else {
                            match stand.files.lock().unwrap().get(&path) {
                                Some(b) => (200, "application/octet-stream", b.clone()),
                                None => (404, "text/plain", b"missing".to_vec()),
                            }
                        };
                        let head = format!("HTTP/1.1 {status} X\r\nContent-Type: {kind}\r\nContent-Length: {}\r\n\r\n", out.len());
                        if conn.write_all(head.as_bytes()).and_then(|_| conn.write_all(&out)).is_err() {
                            return;
                        }
                    }
                });
            }
        });
        format!("http://{addr}")
    }

    impl Stand {
        fn firestore(&self, path: &str, body: &str) -> String {
            let docs = self.docs.lock().unwrap();
            if path.ends_with(":runAggregationQuery") {
                return format!(r#"[{{"result":{{"aggregateFields":{{"total":{{"integerValue":"{}"}}}}}},"readTime":"2026-11-27T10:00:00Z"}}]"#, docs.len());
            }
            let q = json::loads(body).unwrap();
            let q = q.sub("structuredQuery");
            let limit = match q.get("limit") { Some(J::Int(n)) => *n as usize, _ => 100 };
            let after = q.sub("startAt").sub("values").items().first().and_then(|v| v.str_at("referenceValue")).unwrap_or("").to_string();
            let page: Vec<String> = docs.iter().filter(|(n, _)| *n > after).take(limit)
                .map(|(n, f)| format!(r#"{{"document":{{"name":"{n}","fields":{f}}},"readTime":"2026-11-27T10:00:00Z"}}"#)).collect();
            format!("[{}]", page.join(","))
        }
    }

    fn doc(id: &str, price: Option<i64>, version: i64, source: bool) -> (String, String) {
        let cover = format!("https://firebasestorage.googleapis.com/v0/b/bucket/o/marketplace%2Fitems%2F{id}%2Fcover.png?alt=media");
        let mut fields = format!(r#"{{"name":{{"stringValue":"Listing {id}"}},"type":{{"stringValue":"TEMPLATE"}},"cover_image_url":{{"stringValue":"{cover}"}},
            "screenshot_urls":{{"arrayValue":{{"values":[{{"stringValue":"https://img.example.com/{id}/shot.jpg"}}]}}}},"version":{{"integerValue":"{version}"}},
            "ratings":{{"mapValue":{{"fields":{{"avg_rating":{{"doubleValue":4.5}}}}}}}}"#);
        if let Some(p) = price {
            fields += &format!(r#","price_cents":{{"integerValue":"{p}"}}"#);
        }
        if source {
            fields += &format!(r#","content_storage_path":{{"stringValue":"marketplace/items/{id}/u/serialized_proto.pbtxt"}}"#);
        }
        (format!("projects/p/databases/(default)/documents/marketplace_items/{id}"), fields + "}")
    }

    #[test]
    fn an_update_fetches_the_catalogue_its_sources_and_pictures_then_only_what_changed() {
        let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/marketplace_import/fixtures/templates");
        // Sources of the oldest kind (a widget class alone), as the stand-in's listings say (a TEMPLATE, not a project).
        let proto = std::fs::read(fixtures.join("Swc1cs83qkMvJjHGawqx.pbtxt")).unwrap();
        let other = std::fs::read(fixtures.join("u9m557EOUlYPZae2U88C.pbtxt")).unwrap();
        let stand = Arc::new(Stand { docs: Mutex::new(vec![doc("aaa1", Some(0), 1, true), doc("bbb2", Some(900), 1, true), doc("ccc3", None, 2, true), doc("ddd4", Some(0), 1, false)]),
            files: Mutex::new(HashMap::new()), hits: Mutex::new(vec![]) });
        for id in ["aaa1", "bbb2", "ccc3", "ddd4", "eee5"] {
            let mut files = stand.files.lock().unwrap();
            files.insert(format!("firebasestorage.googleapis.com/v0/b/bucket/o/marketplace%2Fitems%2F{id}%2Fu%2Fserialized_proto.pbtxt?alt=media"), proto.clone());
            files.insert(format!("firebasestorage.googleapis.com/v0/b/bucket/o/marketplace%2Fitems%2F{id}%2Fcover.png?alt=media"), b"\x89PNG cover".to_vec());
            files.insert(format!("img.example.com/{id}/shot.jpg"), b"\xff\xd8\xff shot".to_vec());
        }
        let via = serve(stand.clone());
        let root = std::env::temp_dir().join(format!("fullapp-marketplace-update-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let how = Options { rate: 0.0, workers: 3, page: 2, via: Some(via), ..Default::default() };
        let report = update(&root, &how, &Progress::default()).unwrap();
        assert_eq!(report.listings, 4);
        // Free: a price of 0 or none, with a source; the paid one and the one without a source aren't fetched.
        assert_eq!(report.sources_new, vec!["aaa1", "ccc3"]);
        assert_eq!(report.media_fetched, 8);
        assert!(report.problems.is_empty(), "{:?}", report.problems);
        let catalog = std::fs::read_to_string(root.join("catalog.json")).unwrap();
        assert!(catalog.starts_with(r#"{"fetchedAt":"2026-11-27T10:00:00Z","source":"https://marketplace.flutterflow.io/","expected":4,"items":[{"name":"Listing aaa1""#), "{catalog}");
        assert!(catalog.contains(r#""ratings":{"avg_rating":4.5},"price_cents":0,"objectID":"aaa1"}"#) && !catalog.contains("content_storage_path"));
        let sources = std::fs::read_to_string(root.join("free-sources.json")).unwrap();
        assert!(sources.contains(r#"{"id":"ccc3","name":"Listing ccc3","type":"TEMPLATE","priceBasis":"omitted","source":"https://firebasestorage"#), "{sources}");
        assert_eq!(std::fs::read(root.join("templates/aaa1.pbtxt")).unwrap(), proto);
        assert!(std::fs::read_to_string(root.join("checksums.json")).unwrap().contains(&hex(&Sha256::digest(&proto))));
        let listings = super::super::catalog::listings(&root).unwrap();
        assert_eq!(listings.iter().filter(|l| l["available"] == serde_json::json!(true)).count(), 2);

        // Again: nothing fetched but the catalogue.
        let hits = stand.hits.lock().unwrap().len();
        let report = update(&root, &how, &Progress::default()).unwrap();
        assert_eq!((report.sources_kept, report.media_fetched, report.changed), (2, 0, 0));
        assert!(stand.hits.lock().unwrap()[hits..].iter().all(|h| h.contains("documents:run")));

        // A new version of one source, a price changed, a listing removed and one added.
        {
            let mut docs = stand.docs.lock().unwrap();
            docs[0] = doc("aaa1", Some(0), 2, true);
            docs[1] = doc("bbb2", Some(500), 1, true);
            docs.remove(2);
            docs.push(doc("eee5", Some(0), 1, true));
            let mut files = stand.files.lock().unwrap();
            files.insert("firebasestorage.googleapis.com/v0/b/bucket/o/marketplace%2Fitems%2Faaa1%2Fu%2Fserialized_proto.pbtxt?alt=media".into(), other.clone());
            files.insert("firebasestorage.googleapis.com/v0/b/bucket/o/marketplace%2Fitems%2Feee5%2Fu%2Fserialized_proto.pbtxt?alt=media".into(), proto.clone());
        }
        let report = update(&root, &how, &Progress::default()).unwrap();
        assert_eq!((report.added.clone(), report.removed.clone(), report.price.clone()), (vec!["eee5".to_string()], vec!["ccc3".to_string()], vec!["bbb2".to_string()]));
        assert_eq!((report.sources_new.clone(), report.sources_updated.clone(), report.sources_removed.clone()), (vec!["eee5".to_string()], vec!["aaa1".to_string()], vec!["ccc3".to_string()]));
        assert_eq!(report.media_fetched, 2);
        assert!(report.problems.is_empty(), "{:?}", report.problems);
        assert_eq!(std::fs::read(root.join("templates/aaa1.pbtxt")).unwrap(), other);
        assert!(!root.join("templates/ccc3.pbtxt").exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn one_update_at_a_time() {
        let root = std::env::temp_dir().join(format!("fullapp-marketplace-lock-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let lock = Lock::take(&root).unwrap();
        assert!(Lock::take(&root).is_err());
        drop(lock);
        assert!(Lock::take(&root).is_ok());
        std::fs::write(root.join(".update.lock"), "999999999").unwrap();
        assert!(Lock::take(&root).is_ok(), "a lock left by a process that is gone is taken");
        let _ = std::fs::remove_dir_all(&root);
    }
}
