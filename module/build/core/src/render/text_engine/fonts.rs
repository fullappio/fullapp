use std::collections::HashSet;
use std::io::Read;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use sha2::{Digest, Sha256};

pub const GOOGLE_FONTS_VERSION: &str = "6.3.3";

static TABLE: &[u8] = include_bytes!("google_fonts.bin");

#[derive(Debug)]
pub struct GoogleFile {
    pub weight: u16,
    pub italic: bool,
    pub sha256: &'static str,
    pub len: usize,
    pub source: Option<&'static str>,
}

pub static NOTO_COLOR_EMOJI: GoogleFile = GoogleFile {
    weight: 400,
    italic: false,
    sha256: "39ee3c587e10e89669b9ff32703261d10d5f9c4dd5ad147b6b5a1c5200591817",
    len: 10_643_852,
    source: Some("https://github.com/googlefonts/noto-emoji/raw/v2.047/fonts/NotoColorEmoji.ttf"),
};

pub static TWEMOJI_COLR: GoogleFile = GoogleFile {
    weight: 400,
    italic: false,
    sha256: "6d90152ee0d29e82fe2a87793af5aa4b7ad13e6538360889e141e81ed299ee8e",
    len: 1_474_284,
    source: Some("https://github.com/mozilla/twemoji-colr/releases/download/v0.7.0/Twemoji.Mozilla.ttf"),
};

#[derive(Debug)]
pub struct GoogleFamily {
    pub family: &'static str,
    pub api_family: &'static str,
    pub method: &'static str,
    pub files: &'static [GoogleFile],
}

pub fn families() -> &'static [GoogleFamily] {
    static FAMILIES: OnceLock<Vec<GoogleFamily>> = OnceLock::new();
    FAMILIES.get_or_init(|| parse_table(TABLE).expect("google_fonts.bin is golden/text/google_fonts_table.py's output"))
}

pub fn table_version() -> String {
    let mut r = Reader { b: TABLE, at: 4 };
    r.text().unwrap_or_default().to_string()
}

struct Reader<'a> {
    b: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn bytes(&mut self, n: usize) -> Option<&'a [u8]> {
        let v = self.b.get(self.at..self.at + n)?;
        self.at += n;
        Some(v)
    }
    fn u8(&mut self) -> Option<u8> {
        Some(self.bytes(1)?[0])
    }
    fn text(&mut self) -> Option<&'a str> {
        let n = self.u8()? as usize;
        std::str::from_utf8(self.bytes(n)?).ok()
    }
}

fn parse_table(b: &'static [u8]) -> Option<Vec<GoogleFamily>> {
    let leak = |s: &str| -> &'static str { Box::leak(s.to_string().into_boxed_str()) };
    let mut r = Reader { b, at: 0 };
    if r.bytes(4)? != b"GFT1" {
        return None;
    }
    r.text()?;
    let n = u16::from_le_bytes(r.bytes(2)?.try_into().ok()?) as usize;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let family = leak(r.text()?);
        let api_family = leak(r.text()?);
        let method = leak(r.text()?);
        let count = r.u8()? as usize;
        let mut files = Vec::with_capacity(count);
        for _ in 0..count {
            let v = r.u8()?;
            let len = u32::from_le_bytes(r.bytes(4)?.try_into().ok()?) as usize;
            let sha: String = r.bytes(32)?.iter().map(|b| format!("{b:02x}")).collect();
            files.push(GoogleFile { weight: (v & 0x7f) as u16 * 100, italic: v & 0x80 != 0, sha256: leak(&sha), len, source: None });
        }
        out.push(GoogleFamily { family, api_family, method, files: Box::leak(files.into_boxed_slice()) });
    }
    (r.at == b.len()).then_some(out)
}

pub fn google_family(name: &str) -> Option<&'static GoogleFamily> {
    let all = families();
    match all.binary_search_by(|f| f.family.cmp(name)) {
        Ok(i) => Some(&all[i]),
        Err(_) => all.iter().find(|f| f.api_family == name),
    }
}

pub fn closest_file(family: &GoogleFamily, weight: u16, italic: bool) -> &'static GoogleFile {
    let score = |f: &GoogleFile| -> i32 {
        if f.weight == weight && f.italic == italic {
            return 0;
        }
        (f.weight as i32 - weight as i32).abs() / 100 + if f.italic != italic { 2 } else { 0 }
    };
    let files: &'static [GoogleFile] = family.files;
    let mut best = &files[0];
    for f in &files[1..] {
        if score(f) < score(best) {
            best = f;
        }
    }
    best
}

pub fn variant_name(weight: u16, italic: bool) -> String {
    match (weight, italic) {
        (400, false) => "regular".into(),
        (400, true) => "italic".into(),
        (w, false) => w.to_string(),
        (w, true) => format!("{w}italic"),
    }
}

pub fn google_fonts_families(family: &str, weight: u16, italic: bool) -> Option<(Vec<String>, &'static GoogleFile)> {
    let fam = google_family(family)?;
    let file = closest_file(fam, weight, italic);
    let registered = format!("{}_{}", fam.api_family, variant_name(file.weight, file.italic));
    Some((vec![registered, fam.api_family.to_string()], file))
}

pub fn url(file: &GoogleFile) -> String {
    file.source.map(String::from).unwrap_or_else(|| format!("https://fonts.gstatic.com/s/a/{}.ttf", file.sha256))
}

pub fn verify(file: &GoogleFile, bytes: &[u8]) -> bool {
    bytes.len() == file.len && sha256_hex(bytes) == file.sha256
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

fn bundled(sha256: &str) -> Option<&'static [u8]> {
    const INTER: [(&str, &[u8]); 3] = [
        ("ecdb53099b1a68cd24c6900ea5beeafec81bd3c8cb9d0f3c51b9986583ba3982", include_bytes!("../../../../../../asset/Inter-Regular.ttf")),
        ("d7ba633bab7f40576e539a7e934a1301d7618dceea59c743de477c2c493462fc", include_bytes!("../../../../../../asset/Inter-SemiBold.ttf")),
        ("b7e339223d56e8c4210c86f1ba87b3d43d6c47e03956ea56f0a7a938ae61b2a3", include_bytes!("../../../../../../asset/Inter-Bold.ttf")),
    ];
    INTER.iter().find(|(h, _)| *h == sha256).map(|(_, b)| *b)
}

#[derive(Clone, Debug)]
pub struct FontStore {
    pub cache_dir: PathBuf,
    pub allow_download: bool,
}

static CACHE_WRITES: Mutex<()> = Mutex::new(());

impl Default for FontStore {
    fn default() -> Self {
        Self { cache_dir: Self::default_cache_dir(), allow_download: true }
    }
}

impl FontStore {
    pub fn default_cache_dir() -> PathBuf {
        crate::brand::cache_dir().join("google_fonts")
    }

    fn cache_path(&self, file: &GoogleFile) -> PathBuf {
        self.cache_dir.join(format!("{}.ttf", file.sha256))
    }

    pub fn local_bytes(&self, file: &GoogleFile) -> Option<Vec<u8>> {
        if let Some(b) = bundled(file.sha256) {
            return Some(b.to_vec());
        }
        let path = self.cache_path(file);
        let read = || {
            let cached = std::fs::File::open(&path).ok()?;
            let mut bytes = Vec::new();
            cached
                .take((file.len as u64).saturating_add(1))
                .read_to_end(&mut bytes)
                .ok()?;
            Some(bytes)
        };
        let bytes = read()?;
        if verify(file, &bytes) {
            return Some(bytes);
        }
        drop(bytes);
        let _cache = CACHE_WRITES.lock().unwrap_or_else(|lock| lock.into_inner());
        let bytes = read()?;
        if verify(file, &bytes) {
            return Some(bytes);
        }
        let _ = std::fs::remove_file(path);
        None
    }

    pub fn bytes(&self, file: &GoogleFile) -> Result<Vec<u8>, String> {
        if let Some(b) = self.local_bytes(file) {
            return Ok(b);
        }
        let path = self.cache_path(file);
        if !self.allow_download {
            return Err(format!("font {} not in {}", file.sha256, self.cache_dir.display()));
        }
        let invalid_font = || format!(
            "Font {} did not match the expected length and checksum (google_fonts {GOOGLE_FONTS_VERSION}'s, or the pinned file's)",
            file.sha256
        );
        let response = fullapp_platform::http::get_asset(&url(file), Duration::from_secs(60))?;
        let status = response.status();
        let response = response.error_for_status().map_err(|_| format!("Font download failed (HTTP {status})."))?;
        let b = fullapp_platform::http::read_limited(response, file.len).map_err(|error| {
            if error.kind() == std::io::ErrorKind::InvalidData {
                invalid_font()
            } else {
                "Could not read the font download.".to_owned()
            }
        })?;
        if !verify(file, &b) {
            return Err(invalid_font());
        }
        let _cache = CACHE_WRITES.lock().unwrap_or_else(|lock| lock.into_inner());
        fullapp_store::atomic_write(&path, &b).map_err(|e| e.to_string())?;
        Ok(b)
    }
}

static BLOCKING: AtomicBool = AtomicBool::new(cfg!(any(test, feature = "test-support")));
static GENERATION: AtomicU64 = AtomicU64::new(0);

fn pending() -> &'static Mutex<HashSet<&'static str>> {
    static PENDING: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();
    PENDING.get_or_init(|| Mutex::new(HashSet::new()))
}

fn failed() -> &'static Mutex<HashSet<&'static str>> {
    static FAILED: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();
    FAILED.get_or_init(|| Mutex::new(HashSet::new()))
}

type Ready = Box<dyn Fn() + Send + Sync>;

fn ready_hook() -> &'static Mutex<Option<Ready>> {
    static READY: OnceLock<Mutex<Option<Ready>>> = OnceLock::new();
    READY.get_or_init(|| Mutex::new(None))
}

pub fn set_blocking(on: bool) {
    BLOCKING.store(on, Ordering::Relaxed);
}

pub fn blocking() -> bool {
    BLOCKING.load(Ordering::Relaxed)
}

pub fn generation() -> u64 {
    GENERATION.load(Ordering::Acquire)
}

pub fn on_ready(f: impl Fn() + Send + Sync + 'static) {
    *ready_hook().lock().unwrap_or_else(|e| e.into_inner()) = Some(Box::new(f));
}

pub fn fetch_in_background(store: &FontStore, file: &'static GoogleFile) -> bool {
    if failed().lock().unwrap_or_else(|e| e.into_inner()).contains(file.sha256) {
        return false;
    }
    if !pending().lock().unwrap_or_else(|e| e.into_inner()).insert(file.sha256) {
        return true;
    }
    let store = store.clone();
    std::thread::spawn(move || {
        if store.bytes(file).is_err() {
            failed().lock().unwrap_or_else(|e| e.into_inner()).insert(file.sha256);
        }
        pending().lock().unwrap_or_else(|e| e.into_inner()).remove(file.sha256);
        GENERATION.fetch_add(1, Ordering::AcqRel);
        if let Some(f) = ready_hook().lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
            f();
        }
    });
    true
}
