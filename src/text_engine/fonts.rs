//! The exported app's fonts.
//!
//! The export styles its text with `GoogleFonts.<family>(…)` (codegen.rs `theme_file`), from the `google_fonts`
//! package pinned in pubspec.yaml (6.3.3, project_settings.rs). At run time that package picks the closest variant
//! of the family (`_closestMatch`), downloads `https://fonts.gstatic.com/s/a/<sha256>.ttf`, checks its length and
//! SHA-256, and registers it with `FontLoader` under the family name `<Family>_<variant>` (e.g. `Inter_600`), with
//! the plain family as fallback. [`google_fonts_families`] gives those names and [`FontStore`] the same files.
//!
//! Where the files live: the editor's 15 families are 178 files, 22 MB — too much for the repository and the binary.
//! The file table (hashes and lengths) is generated into the source (google_fonts_table.rs, 27 KB) and the files are
//! downloaded on first use into `~/Library/Caches/flowcraft-studio/google_fonts/<sha256>.ttf`, checked like
//! google_fonts checks them. The cache is content-addressed, so it is pinned by construction: another google_fonts
//! version names other files. Inter 400/600/700 are the editor's own `assets/Inter-*.ttf` (byte-identical to
//! google_fonts 6.3.3's), so they are always available offline, and the golden tests need nothing else.
//!
//! Characters missing from those fonts go to the platform's fallback (CoreText on macOS and iOS), like the app; see
//! [`super::skia::EngineConfig::fallback`].
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

pub use super::google_fonts_table::{FAMILIES, GOOGLE_FONTS_VERSION};

/// One file of a family (`GoogleFontsVariant` → `GoogleFontsFile`).
#[derive(Debug)]
pub struct GoogleFile {
    pub weight: u16,
    pub italic: bool,
    pub sha256: &'static str,
    pub len: usize,
}

/// A family of the `google_fonts` package.
#[derive(Debug)]
pub struct GoogleFamily {
    /// The name the editor shows ("Inter Tight").
    pub family: &'static str,
    /// The name the package registers ("InterTight").
    pub api_family: &'static str,
    /// The `GoogleFonts.<method>` the export calls.
    pub method: &'static str,
    pub files: &'static [GoogleFile],
}

/// The family, by its editor name or its package name.
pub fn google_family(name: &str) -> Option<&'static GoogleFamily> {
    FAMILIES.iter().find(|f| f.family == name || f.api_family == name)
}

/// `_closestMatch`: the lowest `|Δweight| / 100 + 2 × (style differs)`, the first one on a tie.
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

/// `GoogleFontsVariant.toString()`: "regular", "italic", "600", "600italic".
pub fn variant_name(weight: u16, italic: bool) -> String {
    match (weight, italic) {
        (400, false) => "regular".into(),
        (400, true) => "italic".into(),
        (w, false) => w.to_string(),
        (w, true) => format!("{w}italic"),
    }
}

/// The family a `GoogleFonts.<family>(fontWeight:, fontStyle:)` style ends up with: `[Inter_600, Inter]`
/// (`fontFamily: familyWithVariant.toString(), fontFamilyFallback: [fontFamily]`), and the file to load under the
/// first name. `None` for a family outside the table.
pub fn google_fonts_families(family: &str, weight: u16, italic: bool) -> Option<(Vec<String>, &'static GoogleFile)> {
    let fam = google_family(family)?;
    let file = closest_file(fam, weight, italic);
    let registered = format!("{}_{}", fam.api_family, variant_name(file.weight, file.italic));
    Some((vec![registered, fam.api_family.to_string()], file))
}

/// Where google_fonts downloads the file from (google_fonts_descriptor.dart).
pub fn url(file: &GoogleFile) -> String {
    format!("https://fonts.gstatic.com/s/a/{}.ttf", file.sha256)
}

/// `_isFileSecure`: the expected length and SHA-256.
pub fn verify(file: &GoogleFile, bytes: &[u8]) -> bool {
    bytes.len() == file.len && sha256_hex(bytes) == file.sha256
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// The google_fonts files the editor carries anyway (its UI font): Inter 400, 600 and 700.
fn bundled(sha256: &str) -> Option<&'static [u8]> {
    const INTER: [(&str, &[u8]); 3] = [
        ("ecdb53099b1a68cd24c6900ea5beeafec81bd3c8cb9d0f3c51b9986583ba3982", include_bytes!("../../assets/Inter-Regular.ttf")),
        ("d7ba633bab7f40576e539a7e934a1301d7618dceea59c743de477c2c493462fc", include_bytes!("../../assets/Inter-SemiBold.ttf")),
        ("b7e339223d56e8c4210c86f1ba87b3d43d6c47e03956ea56f0a7a938ae61b2a3", include_bytes!("../../assets/Inter-Bold.ttf")),
    ];
    INTER.iter().find(|(h, _)| *h == sha256).map(|(_, b)| *b)
}

/// Gets the font files: bundled, then the cache, then (if allowed) fonts.gstatic.com.
#[derive(Clone, Debug)]
pub struct FontStore {
    pub cache_dir: PathBuf,
    pub allow_download: bool,
}

impl Default for FontStore {
    fn default() -> Self {
        Self { cache_dir: Self::default_cache_dir(), allow_download: true }
    }
}

impl FontStore {
    /// `~/Library/Caches/flowcraft-studio/google_fonts` (next to ff_import's `flutterflow-assets`).
    pub fn default_cache_dir() -> PathBuf {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        Path::new(&home).join("Library/Caches/flowcraft-studio/google_fonts")
    }

    fn cache_path(&self, file: &GoogleFile) -> PathBuf {
        self.cache_dir.join(format!("{}.ttf", file.sha256))
    }

    /// The file's bytes, checked against its length and SHA-256.
    pub fn bytes(&self, file: &GoogleFile) -> Result<Vec<u8>, String> {
        if let Some(b) = bundled(file.sha256) {
            return Ok(b.to_vec());
        }
        let path = self.cache_path(file);
        if let Ok(b) = std::fs::read(&path) {
            if verify(file, &b) {
                return Ok(b);
            }
            let _ = std::fs::remove_file(&path);
        }
        if !self.allow_download {
            return Err(format!("font {} not in {}", file.sha256, self.cache_dir.display()));
        }
        std::fs::create_dir_all(&self.cache_dir).map_err(|e| format!("{}: {e}", self.cache_dir.display()))?;
        let tmp = self.cache_dir.join(format!("{}.part", file.sha256));
        let out = std::process::Command::new("curl")
            .args(["-fsSL", "--max-time", "60", "-o"])
            .arg(&tmp)
            .arg(url(file))
            .output()
            .map_err(|e| format!("curl: {e}"))?;
        if !out.status.success() {
            let _ = std::fs::remove_file(&tmp);
            return Err(format!("{}: {}", url(file), String::from_utf8_lossy(&out.stderr).trim()));
        }
        let b = std::fs::read(&tmp).map_err(|e| e.to_string())?;
        if !verify(file, &b) {
            let _ = std::fs::remove_file(&tmp);
            return Err(format!("{} did not match google_fonts {GOOGLE_FONTS_VERSION}'s length and checksum", url(file)));
        }
        std::fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
        Ok(b)
    }
}
