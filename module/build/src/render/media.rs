//! Real project images shared by the library, canvas, preview and Flutter export.
use crate::{studio::*, core::model::*};
use crate::core::project_setting as setting;
use egui::{
    pos2, vec2, Color32, ColorImage, Context, Painter, Rect, RichText, TextureHandle, Vec2,
};
use crate::editor::Editor;
use crate::editor::left::LeftPanel;
use std::{
    collections::{BTreeSet, HashMap},
    io::Cursor,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Instant,
};

const MAX_BYTES: u64 = 40 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssetKind { Image, Video, Audio, Other }

pub fn asset_kind(source: &str) -> AssetKind {
    let extension = Path::new(source).extension().unwrap_or_default().to_string_lossy().to_ascii_lowercase();
    match extension.as_str() {
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "svg" => AssetKind::Image,
        "mp4" | "mov" | "webm" | "m4v" => AssetKind::Video,
        "mp3" | "wav" | "ogg" | "m4a" | "aac" | "flac" => AssetKind::Audio,
        _ => AssetKind::Other,
    }
}

/// A picture's address rather than a file of the project: a web address, or a `data:` URI (the picture itself, which
/// FlutterFlow's network image takes as it is: ecomhomepage's base64 JPEGs).
pub fn is_remote(source: &str) -> bool {
    source.starts_with("https://") || source.starts_with("http://") || is_data_uri(source)
}

/// A `data:<type>;base64,<bytes>` URI.
pub fn is_data_uri(source: &str) -> bool {
    source.starts_with("data:")
}

/// The bytes a base64 `data:` URI holds.
pub fn data_uri_bytes(source: &str) -> Option<Vec<u8>> {
    let (head, body) = source.strip_prefix("data:")?.split_once(',')?;
    if !head.ends_with(";base64") { return Some(body.as_bytes().to_vec()); }
    let val = |c: u8| -> Option<u32> { Some(match c { b'A'..=b'Z' => c - b'A', b'a'..=b'z' => c - b'a' + 26, b'0'..=b'9' => c - b'0' + 52, b'+' | b'-' => 62, b'/' | b'_' => 63, _ => return None } as u32) };
    let clean: Vec<u8> = body.bytes().filter(|c| !c.is_ascii_whitespace() && *c != b'=').collect();
    let mut out = Vec::with_capacity(clean.len() * 3 / 4);
    for chunk in clean.chunks(4) {
        let mut acc = 0u32;
        for (i, c) in chunk.iter().enumerate() { acc |= val(*c)? << (18 - 6 * i); }
        out.push((acc >> 16) as u8);
        if chunk.len() > 2 { out.push((acc >> 8) as u8); }
        if chunk.len() > 3 { out.push(acc as u8); }
    }
    Some(out)
}

pub fn name(source: &str) -> String {
    let path = Path::new(source);
    let filename = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| source.into());
    if let (Some(stem), Some(ext)) = (path.file_stem(), path.extension()) {
        let stem = stem.to_string_lossy();
        if let Some((label, hash)) = stem.rsplit_once('_') {
            if hash.len() == 16 && hash.chars().all(|c| c.is_ascii_hexdigit()) {
                return format!("{label}.{}", ext.to_string_lossy());
            }
        }
    }
    filename
}

/// The project file the open project was read from or saved to (the editor's `FlowApp::path`, the command line's
/// `--project`): its media are found from it ([`local_path`]).
static PROJECT_FILE: Mutex<Option<PathBuf>> = Mutex::new(None);

thread_local! {
    static SCOPED_PROJECT_FILE: std::cell::RefCell<Option<Option<PathBuf>>> = const { std::cell::RefCell::new(None) };
}

pub(crate) fn with_project_file<T>(path: Option<PathBuf>, action: impl FnOnce() -> T) -> T {
    struct Restore(Option<Option<PathBuf>>);
    impl Drop for Restore {
        fn drop(&mut self) { SCOPED_PROJECT_FILE.with(|file| file.replace(self.0.take())); }
    }

    let previous = SCOPED_PROJECT_FILE.with(|file| file.replace(Some(path)));
    let _restore = Restore(previous);
    action()
}

/// Records where the open project lives (none: a new project not saved yet).
pub fn set_project_file(file: Option<&Path>) {
    let mut current = PROJECT_FILE.lock().unwrap_or_else(|e| e.into_inner());
    if current.as_deref() != file {
        *current = file.map(Path::to_path_buf);
    }
}

pub fn project_file() -> Option<PathBuf> {
    SCOPED_PROJECT_FILE.with(|file| file.borrow().clone())
        .unwrap_or_else(|| PROJECT_FILE.lock().unwrap_or_else(|e| e.into_inner()).clone())
}

/// The file of a project's own media `source` on this computer. A project's media live with it: an imported file is
/// copied into `<project>.media/` beside the project file ([`storage_dir`], [`import_file`]), and a path is read
///
/// 1. an absolute path as it is, when that file exists;
/// 2. a relative path from the project file's folder (`medica.media/doctor_lea_….jpg`: the test projects of
///    golden/projects/, a project moved with its `.media` folder), else from the working folder (as before);
/// 3. by its file name in the project's `.media` folder (an absolute path written on another computer, or into the
///    `.media` folder of the project's old name: `/Users/…/my_ai_app-…-5.media/x.png`).
///
/// Nothing else: not an old export folder (`~/FullApp Projects/<package>/assets/images/`, which the code generator
/// rewrites), nor a search of the disk. Not found: the path as it is (the caller reports it missing).
pub fn local_path(source: &str) -> PathBuf {
    local_path_in(source, project_file())
}

/// [`local_path`] for the project of `file`.
pub fn local_path_in(source: &str, file: Option<PathBuf>) -> PathBuf {
    let path = Path::new(source.trim());
    if is_remote(source) || (path.is_absolute() && path.exists()) {
        return path.to_path_buf();
    }
    if path.is_relative() {
        if let Some(beside) = file.as_ref().map(|f| f.parent().unwrap_or(Path::new("")).join(path)).filter(|p| p.exists()) {
            return beside;
        }
        if path.exists() {
            return path.to_path_buf();
        }
    }
    if let (Some(file), Some(name)) = (file, path.file_name()) {
        let own = storage_dir(Some(&file)).join(name);
        if own.exists() {
            return own;
        }
    }
    path.to_path_buf()
}

pub fn storage_dir(project_file: Option<&Path>) -> PathBuf {
    project_file
        .map(|p| p.with_extension("media"))
        .unwrap_or_else(|| std::env::temp_dir().join("fullapp-media"))
}

pub fn pick_files() -> Option<Vec<PathBuf>> {
    crate::studio::file_dialog::FileDialog::new()
        .add_filter(
            "Images",
            &["png", "jpg", "jpeg", "webp", "gif", "bmp", "svg"],
        )
        .pick_files()
}

fn read_file(path: &Path) -> Result<Vec<u8>, String> {
    // A custom shader's .frag file (Shader Asset) is a shader, not an image.
    let what = if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("frag")) { "Shader" } else { "Image" };
    let metadata = std::fs::metadata(path).map_err(|e| format!("{what} unavailable: {e}"))?;
    if metadata.len() > MAX_BYTES {
        return Err("Image exceeds 40 MB".into());
    }
    std::fs::read(path).map_err(|e| format!("Could not read image: {e}"))
}

fn decode(bytes: &[u8]) -> Result<image::RgbaImage, String> {
    let mut reader = image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    if reader.format().is_some() {
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(8192);
        limits.max_image_height = Some(8192);
        limits.max_alloc = Some(256 * 1024 * 1024);
        reader.limits(limits);
        return reader
            .decode()
            .map(|i| i.into_rgba8())
            .map_err(|e| format!("Invalid image: {e}"));
    }
    let tree = resvg::usvg::Tree::from_data(bytes, &resvg::usvg::Options::default())
        .map_err(|_| "Unsupported or damaged image".to_string())?;
    let size = tree.size().to_int_size();
    if size.width() > 8192 || size.height() > 8192 {
        return Err("SVG exceeds 8192 pixels".into());
    }
    let mut pixmap = resvg::tiny_skia::Pixmap::new(size.width(), size.height())
        .ok_or("SVG has no drawable size")?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::identity(),
        &mut pixmap.as_mut(),
    );
    // tiny-skia is premultiplied; PNG/egui require straight RGBA here.
    let mut pixels = pixmap.take();
    for p in pixels.chunks_exact_mut(4) {
        if p[3] != 0 {
            for k in 0..3 {
                p[k] = ((p[k] as u32 * 255 + p[3] as u32 / 2) / p[3] as u32).min(255) as u8;
            }
        }
    }
    image::RgbaImage::from_raw(size.width(), size.height(), pixels)
        .ok_or_else(|| "Invalid SVG pixels".into())
}

/// Own a copy: moving/deleting the original file no longer breaks the project.
pub fn import_file(source: &Path, directory: &Path) -> Result<String, String> {
    let bytes = read_file(source)?;
    if asset_kind(&source.to_string_lossy()) == AssetKind::Image {
        decode(&bytes)?;
    }
    let stem = source.file_stem().unwrap_or_default().to_string_lossy();
    let stem = crate::export::codegen::snake(&stem)
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
        .take(48)
        .collect::<String>();
    let extension = source
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
    if extension.is_empty() || !extension.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err("Choose a file with a valid extension.".into());
    }
    std::fs::create_dir_all(directory).map_err(|e| e.to_string())?;
    let path = directory.join(format!(
        "{stem}_{}.{}",
        crate::run::localrun::podfile_hash(&bytes),
        extension
    ));
    // Reimporting the same file has no effect, and never mutates a file referenced by undo.
    if !path.exists() {
        std::fs::write(&path, &bytes).map_err(|e| e.to_string())?;
    }
    Ok(path.to_string_lossy().into_owned())
}

pub fn references(project: &Project, source: &str) -> usize {
    let mut count = project.settings.iter().filter(|(key, value)| key.starts_with(setting::assets::PREFIX) && value.as_str() == source).count();
    for root in project
        .pages
        .iter()
        .map(|p| &p.root)
        .chain(project.components.iter().map(|c| &c.root))
    {
        root.walk(&mut |n| {
            if n.props.image_path() == source {
                count += 1;
            }
        });
    }
    count
}

/// The media the exported app carries. App Details › Download Unused Project Assets on: every one of the project's
/// (`sources`); off, as the original, only those the project names somewhere besides its asset list (a widget, a
/// variable's value, a setting, custom code by the asset's source or exported path).
pub fn export_sources(project: &Project) -> BTreeSet<String> {
    let all = sources(project);
    if setting::download::UNUSED_ASSETS.on(project) { return all; }
    let mut named = project.clone();
    named.assets.clear();
    let text = serde_json::to_string(&named).unwrap_or_default();
    all.into_iter().filter(|a| !project.assets.contains(a) || text.contains(a.as_str()) || text.contains(&export_path(a))).collect()
}

pub fn sources(project: &Project) -> BTreeSet<String> {
    let mut sources: BTreeSet<String> = project.assets.iter().cloned().collect();
    for key in [setting::assets::LAUNCHER_ICON, setting::assets::ADAPTIVE_ICON, setting::assets::ADAPTIVE_BACKGROUND_IMAGE, setting::assets::SPLASH_IMAGE, setting::assets::SPLASH_DARK_IMAGE, setting::assets::LOADING_IMAGE, setting::assets::ERROR_IMAGE, setting::assets::FAVICON, setting::web::SOCIAL_IMAGE] {
        if let Some(source) = key.raw(project) { sources.insert(source.clone()); }
    }
    for root in project
        .pages
        .iter()
        .map(|p| &p.root)
        .chain(project.components.iter().map(|c| &c.root))
    {
        root.walk(&mut |n| {
            if matches!(n.kind, Kind::Image | Kind::CircleImage)
                && !n.props.image_path().trim().is_empty()
            {
                sources.insert(n.props.image_path().trim().into());
            }
            // A Google Map's Marker Image (Marker Icon "Asset").
            if n.kind == Kind::GoogleMap {
                if let Some(image) = crate::widget::google_map::marker_image_source(&n.props) { sources.insert(image); }
            }
            // A Lottie or Rive file from the app's assets (Animation Source « Asset »): copied and declared like an
            // image; the code reads it at its exported path (`widgets::animation`). It was written at the project's
            // path (`vocostar.media/…`), never copied when the project didn't list it: the app couldn't load it.
            if matches!(n.kind, Kind::LottieAnimation | Kind::RiveAnimation) && !n.props.bindings.contains_key("path") {
                if let Some(path) = crate::widget::animation::asset_path(&n.props, n.kind) { sources.insert(path); }
            }
            // A custom shader's .frag file ("Shader Asset").
            if matches!(n.kind, Kind::ShaderWrapper | Kind::ShaderFill) && n.props.shader().custom && !n.props.shader().asset.trim().is_empty() {
                sources.insert(n.props.shader().asset.trim().into());
            }
        });
    }
    // The project's own icon fonts (« theme.icon_fonts »: the VocoStar crown), declared under `fonts:` (codegen::pubspec).
    for (_, file) in icon_fonts(project) { sources.insert(file); }
    // The theme's own text fonts (« theme.text_fonts »: a template's SF Pro), declared under `fonts:` too.
    for (_, files) in text_fonts(project) { sources.extend(files); }
    sources.retain(|s| !s.is_empty() && !is_remote(s));
    sources
}

/// The project's text fonts that google_fonts doesn't have: family → its files, regular then bold (« theme.text_fonts »,
/// an import's), those on this computer.
pub fn text_fonts(project: &Project) -> Vec<(String, Vec<String>)> {
    setting::theme::TEXT_FONTS.raw(project)
        .and_then(|map| serde_json::from_str::<std::collections::BTreeMap<String, Vec<String>>>(map).ok())
        .map(|m| m.into_iter().filter(|(family, files)| crate::render::text_engine::fonts::google_family(family).is_none() && !files.is_empty() && files.iter().all(|f| Path::new(f).is_file())).collect())
        .unwrap_or_default()
}

/// The project's icon fonts: family → file (« theme.icon_fonts », an import's).
pub fn icon_fonts(project: &Project) -> Vec<(String, String)> {
    setting::theme::ICON_FONTS.raw(project)
        .and_then(|map| serde_json::from_str::<std::collections::BTreeMap<String, String>>(map).ok())
        .map(|m| m.into_iter().filter(|(_, f)| !f.trim().is_empty()).collect()).unwrap_or_default()
}

/// Source-based suffix avoids collisions between files sharing a name.
pub fn export_path(source: &str) -> String {
    let path = Path::new(source);
    let stem = crate::export::codegen::snake(&path.file_stem().unwrap_or_default().to_string_lossy());
    let stem: String = stem
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
        .take(48)
        .collect();
    let ext = path
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
    let kind = asset_kind(source);
    // ShaderWrapperCodeGen._generateCustomCode (0x473f74): assetPath("shaders", …).
    if ext == "frag" {
        return format!("assets/shaders/{stem}_{}.frag", crate::run::localrun::podfile_hash(source.as_bytes()));
    }
    if kind != AssetKind::Image {
        let folder = match kind { AssetKind::Video => "videos", AssetKind::Audio => "audios", _ => "files" };
        let ext: String = ext.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
        return format!("assets/{folder}/{stem}_{}.{ext}", crate::run::localrun::podfile_hash(source.as_bytes()));
    }
    let ext = if ["png", "jpg", "jpeg", "webp", "gif"].contains(&ext.as_str()) {
        ext.as_str()
    } else {
        "png"
    };
    format!(
        "assets/images/{stem}_{}.{ext}",
        crate::run::localrun::podfile_hash(source.as_bytes())
    )
}

pub fn export_files(project: &Project) -> std::io::Result<Vec<(String, Vec<u8>)>> {
    export_sources(project)
        .into_iter()
        .map(|source| {
            let load = || -> Result<Vec<u8>, String> {
                let bytes = read_file(&local_path(&source))?;
                if asset_kind(&source) != AssetKind::Image { return Ok(bytes); }
                let format = image::guess_format(&bytes).ok();
                // A picture Flutter reads as it is goes into the app as it is: not decoded (a template's 10 000-pixel
                // poster was over the decoder's limit and failed the export).
                if matches!(format, Some(image::ImageFormat::Png | image::ImageFormat::Jpeg | image::ImageFormat::Gif | image::ImageFormat::WebP)) {
                    return Ok(bytes);
                }
                let pixels = decode(&bytes)?;
                if matches!(
                    format,
                    Some(
                        image::ImageFormat::Png
                            | image::ImageFormat::Jpeg
                            | image::ImageFormat::Gif
                            | image::ImageFormat::WebP
                    )
                ) {
                    Ok(bytes) // Preserve GIF/WebP animation in the exported app.
                } else {
                    let mut out = Cursor::new(Vec::new());
                    pixels
                        .write_to(&mut out, image::ImageFormat::Png)
                        .map_err(|e| e.to_string())?;
                    Ok(out.into_inner())
                }
            };
            load()
                .map(|bytes| (export_path(&source), bytes))
                .map_err(|e| {
                    std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        format!("{}: {e}", name(&source)),
                    )
                })
        })
        .collect()
}

#[derive(Clone)]
pub enum ImageState {
    Loading,
    Ready(TextureHandle, [usize; 2]),
    Error(String),
}
type Cache = Arc<Mutex<HashMap<String, (Instant, ImageState)>>>;

fn cache(ctx: &Context) -> Cache {
    ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Cache>(egui::Id::new("project_image_cache"))
            .clone()
    })
}

/// Each picture `load` made a texture of, kept once: its file's bytes (encoded) and its own size; the decoded
/// pixels live in the texture. What Skia draws a layer's picture from (`layout::paint_skia`) is decoded again from the
/// bytes when needed, a few at a time (`pixels`). And each texture's picture (`texture_pixels`).
#[derive(Default)]
struct Encoded {
    by_source: HashMap<String, (Arc<Vec<u8>>, [usize; 2])>,
    by_texture: HashMap<egui::TextureId, String>,
}
type EncodedCache = Arc<Mutex<Encoded>>;

fn encoded_cache(ctx: &Context) -> EncodedCache {
    ctx.data_mut(|d| d.get_temp_mut_or_default::<EncodedCache>(egui::Id::new("project_image_bytes")).clone())
}

/// The pictures decoded again from their bytes, the most recently used last (a few: a layer's).
type Decoded = Vec<(String, Arc<Vec<u8>>, Arc<image::RgbaImage>)>;

thread_local! {
    static DECODED: std::cell::RefCell<Decoded> = const { std::cell::RefCell::new(Vec::new()) };
}

/// A picture's pixels as `load` gives them to its texture: decoded, a larger one scaled down to 2048 px a side.
fn texture_pixels_of(bytes: &[u8]) -> Result<image::RgbaImage, String> {
    let pixels = decode(bytes)?;
    // Only a larger picture is scaled down: `thumbnail` resamples even one that fits (a level darker, its edges a
    // pixel off).
    Ok(if pixels.width() > 2048 || pixels.height() > 2048 {
        image::DynamicImage::ImageRgba8(pixels).thumbnail(2048, 2048).into_rgba8()
    } else {
        pixels
    })
}

/// The pixels of `source` (unpremultiplied RGBA, its texture's) and its own size, once `load` has it `Ready`.
pub fn pixels(ctx: &Context, source: &str) -> Option<(Arc<image::RgbaImage>, [usize; 2])> {
    let (bytes, size) = encoded_cache(ctx).lock().ok()?.by_source.get(source).cloned()?;
    if let Some(p) = DECODED.with(|d| {
        let mut d = d.borrow_mut();
        let k = d.iter().position(|e| e.0 == source && Arc::ptr_eq(&e.1, &bytes))?;
        let e = d.remove(k);
        let p = e.2.clone();
        d.push(e);
        Some(p)
    }) {
        return Some((p, size));
    }
    let p = Arc::new(texture_pixels_of(&bytes).ok()?);
    DECODED.with(|d| {
        let mut d = d.borrow_mut();
        d.retain(|e| e.0 != source);
        if d.len() >= 4 {
            d.remove(0);
        }
        d.push((source.to_string(), bytes, p.clone()));
    });
    Some((p, size))
}

/// Whether [`pixels`] has `source` (its bytes are kept: it is `Ready`).
pub fn has_pixels(ctx: &Context, source: &str) -> bool {
    encoded_cache(ctx).lock().is_ok_and(|e| e.by_source.contains_key(source))
}

/// Tests: the pixels [`pixels`] gives for `source` (with [`preset`]'s `Ready`), kept as a PNG's bytes.
#[cfg(test)]
pub fn preset_pixels(ctx: &Context, source: &str, pixels: image::RgbaImage) {
    let size = [pixels.width() as usize, pixels.height() as usize];
    let mut png = Vec::new();
    pixels.write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
    encoded_cache(ctx).lock().unwrap().by_source.insert(source.into(), (Arc::new(png), size));
}

/// Pixels a texture shows, kept by what made it (a Rive frame, a video frame, a Lottie picture) and registered here
/// (`register_pixels`) so that Skia can draw the texture too.
pub struct TexPixels {
    pub size: [usize; 2],
    /// Premultiplied (else straight) RGBA.
    pub premultiplied: bool,
    pub rgba: Vec<u8>,
}

static REGISTERED: Mutex<Option<HashMap<egui::TextureId, std::sync::Weak<TexPixels>>>> = Mutex::new(None);

/// Registers what `id` shows (dropped with the last `Arc` its maker keeps).
pub fn register_pixels(id: egui::TextureId, pixels: &Arc<TexPixels>) {
    if let Ok(mut r) = REGISTERED.lock() {
        let map = r.get_or_insert_with(HashMap::new);
        map.retain(|_, w| w.strong_count() > 0);
        map.insert(id, Arc::downgrade(pixels));
    }
}

/// What a texture shows, when its maker keeps it: a picture `load` made (decoded again from its bytes) or registered
/// pixels.
pub enum TextureSource {
    Picture(Arc<image::RgbaImage>),
    Pixels(Arc<TexPixels>),
}

/// What a picture is (its bytes kept, by address): a drawing made from it stays good while this doesn't change.
pub fn picture_identity(ctx: &Context, source: &str) -> Option<usize> {
    encoded_cache(ctx).lock().ok()?.by_source.get(source).map(|(b, _)| Arc::as_ptr(b) as usize)
}

/// What a texture shows (its pixels or its picture's bytes, by address).
pub fn texture_identity(ctx: &Context, id: egui::TextureId) -> Option<usize> {
    if let Some(p) = REGISTERED.lock().ok().and_then(|r| r.as_ref().and_then(|m| m.get(&id)).and_then(|w| w.upgrade())) {
        return Some(Arc::as_ptr(&p) as usize);
    }
    let source = encoded_cache(ctx).lock().ok()?.by_texture.get(&id).cloned()?;
    picture_identity(ctx, &source)
}

pub fn texture_pixels(ctx: &Context, id: egui::TextureId) -> Option<TextureSource> {
    if let Some(p) = REGISTERED.lock().ok().and_then(|r| r.as_ref().and_then(|m| m.get(&id)).and_then(|w| w.upgrade())) {
        return Some(TextureSource::Pixels(p));
    }
    let source = encoded_cache(ctx).lock().ok()?.by_texture.get(&id).cloned()?;
    pixels(ctx, &source).map(|(p, _)| TextureSource::Picture(p))
}

pub fn forget(ctx: &Context, source: &str) {
    cache(ctx).lock().unwrap().remove(source);
    let e = encoded_cache(ctx);
    let mut e = e.lock().unwrap();
    e.by_source.remove(source);
    e.by_texture.retain(|_, s| s != source);
}

/// Tests: what `load` gives for `source` from now on, without reading or downloading it (a panel drawn headless
/// must not depend on the network).
#[cfg(test)]
pub fn preset(ctx: &Context, source: &str, state: ImageState) {
    cache(ctx).lock().unwrap().insert(source.into(), (Instant::now(), state));
}

/// Marks a context that is never shown (the layout diagnostics'): `load` never reads nor downloads a picture for it,
/// a picture not loaded there yet stays `Loading` (its texture would never be uploaded nor freed).
pub fn set_offline(ctx: &Context) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("project_image_offline"), true));
}

/// The T6 bench's network (`canvas_t6`): `https://t6.fullapp.test/<file>` is `<dir>/<file>`, as the Flutter test's
/// `HttpOverrides` serve it (golden/canvas/test/canvas_test.dart).
static TEST_NETWORK: std::sync::Mutex<Option<std::path::PathBuf>> = std::sync::Mutex::new(None);

#[cfg(test)]
pub fn set_test_network(dir: Option<std::path::PathBuf>) {
    *TEST_NETWORK.lock().unwrap() = dir;
}

/// The picture the bench's network serves for every other address, when set (the page bench, golden/pages/: the
/// projects' photos, picsum.photos…, are one stand-in picture in the canvas as in the Flutter test).
static TEST_NETWORK_FALLBACK: std::sync::Mutex<Option<std::path::PathBuf>> = std::sync::Mutex::new(None);

#[cfg(test)]
pub fn set_test_network_fallback(file: Option<std::path::PathBuf>) {
    *TEST_NETWORK_FALLBACK.lock().unwrap() = file;
}

/// The file the bench serves for `source` while its network is on: the file of one of its addresses, for any other
/// web address the stand-in picture when there is one, else a path that doesn't exist (the Flutter test answers 404).
pub fn test_network_file(source: &str) -> Option<std::path::PathBuf> {
    if !(source.starts_with("http://") || source.starts_with("https://")) {
        return None;
    }
    let dir = TEST_NETWORK.lock().ok()?.clone()?;
    Some(match source.strip_prefix("https://t6.fullapp.test/") {
        Some(rest) => dir.join(rest),
        None => TEST_NETWORK_FALLBACK.lock().ok().and_then(|f| f.clone()).unwrap_or_else(|| dir.join("not-served")),
    })
}

/// The HTTP status of the last failed download of each address (curl's « returned error: 404 », the bench's 404):
/// what `NetworkImageLoadException` reports in the app (`media::error_text`).
static HTTP_STATUS: std::sync::Mutex<Option<HashMap<String, u16>>> = std::sync::Mutex::new(None);

fn set_http_status(source: &str, status: Option<u16>) {
    let mut map = HTTP_STATUS.lock().unwrap_or_else(|e| e.into_inner());
    let map = map.get_or_insert_with(HashMap::new);
    match status {
        Some(code) => {
            map.insert(source.to_string(), code);
        }
        None => {
            map.remove(source);
        }
    }
}

/// Tests: the HTTP status the last download of `source` failed with.
#[cfg(test)]
pub fn preset_status(source: &str, status: Option<u16>) {
    set_http_status(source, status);
}

/// The text of a picture's load error as the app's `Image` shows it in debug (`_debugBuildErrorWidget`: `'$error'`):
/// `HTTP request failed, statusCode: <n>, <url>` when the server answered an error status; for a picture of the
/// project that can't be read, the error of `Image.asset` without its asset (`PlatformAssetBundle.load`: the export
/// can't copy it), `Unable to load asset: "<exported path>".` and `The asset does not exist or has empty data.` on a
/// second line (the `FlutterError`'s two parts; VocoStar's logo, medica's photos); else the canvas's
/// error.
pub fn error_text(source: &str, error: &str) -> String {
    let status = HTTP_STATUS.lock().ok().and_then(|m| m.as_ref().and_then(|m| m.get(source).copied()));
    match status {
        Some(code) => format!("HTTP request failed, statusCode: {code}, {source}"),
        None if !source.trim().is_empty() && !is_remote(source) => format!("Unable to load asset: \"{}\".\nThe asset does not exist or has empty data.", export_path(source)),
        None => error.to_string(),
    }
}

/// A picture the app carries: the Mux Broadcast camera's place in the builder (the original's sample photo,
/// 54-muxbroadcast/01 and 08).
pub const MUX_CAMERA: &str = "fullapp:mux-camera.jpg";

fn embedded(source: &str) -> Option<&'static [u8]> {
    match source {
        MUX_CAMERA => Some(include_bytes!("../../../../assets/mux_camera.jpg")),
        _ => None,
    }
}

pub fn load(ctx: &Context, source: &str) -> ImageState {
    let cache = cache(ctx);
    {
        let mut entries = cache.lock().unwrap();
        if let Some((used, state)) = entries.get_mut(source) {
            *used = Instant::now();
            return state.clone();
        }
        if embedded(source).is_none() && ctx.data(|d| d.get_temp::<bool>(egui::Id::new("project_image_offline"))).unwrap_or(false) {
            return ImageState::Loading;
        }
        if entries.len() >= 96 {
            if let Some(oldest) = entries
                .iter()
                .filter(|(_, (_, s))| !matches!(s, ImageState::Loading))
                .min_by_key(|(_, (t, _))| *t)
                .map(|(s, _)| s.clone())
            {
                entries.remove(&oldest);
                let e = encoded_cache(ctx);
                let mut e = e.lock().unwrap();
                e.by_source.remove(&oldest);
                e.by_texture.retain(|_, s| *s != oldest);
            }
        }
        entries.insert(source.into(), (Instant::now(), ImageState::Loading));
    }
    let finish =
        |bytes: Result<Vec<u8>, String>, ctx: &Context, source: &str| match bytes.and_then(|b| decode(&b).map(|p| (b, p))) {
            Ok((bytes, pixels)) => {
                let original = [pixels.width() as usize, pixels.height() as usize];
                // Only a larger picture is scaled down: `thumbnail` resamples even one that fits (a level darker,
                // its edges a pixel off).
                let pixels = if pixels.width() > 2048 || pixels.height() > 2048 {
                    image::DynamicImage::ImageRgba8(pixels).thumbnail(2048, 2048).into_rgba8()
                } else {
                    pixels
                };
                let image = ColorImage::from_rgba_unmultiplied(
                    [pixels.width() as usize, pixels.height() as usize],
                    pixels.as_raw(),
                );
                drop(pixels);
                let texture = ctx.load_texture("project-image", image, egui::TextureOptions::LINEAR);
                {
                    let e = encoded_cache(ctx);
                    let mut e = e.lock().unwrap();
                    e.by_source.insert(source.to_string(), (Arc::new(bytes), original));
                    e.by_texture.insert(texture.id(), source.to_string());
                }
                ImageState::Ready(texture, original)
            }
            Err(e) => ImageState::Error(e),
        };
    if let Some(bytes) = embedded(source).map(<[u8]>::to_vec).or_else(|| data_uri_bytes(source)) {
        let state = finish(Ok(bytes), ctx, source);
        cache.lock().unwrap().insert(source.into(), (Instant::now(), state.clone()));
        return state;
    }
    if let Some(file) = test_network_file(source) {
        // The bench's network answers 404 for what it doesn't serve.
        set_http_status(source, (!file.is_file()).then_some(404));
        let state = finish(std::fs::read(&file).map_err(|e| e.to_string()), ctx, source);
        cache.lock().unwrap().insert(source.into(), (Instant::now(), state.clone()));
        return state;
    }
    if is_remote(source) {
        let source = source.to_owned();
        let ctx = ctx.clone();
        // FULLAPP_SYNC_MEDIA: download before drawing, so a one-pass capture (the audit's) shows
        // the picture as a live editor does a moment later.
        let sync = std::env::var_os("FULLAPP_SYNC_MEDIA").is_some()
            || ctx.data(|data| data.get_temp::<bool>(egui::Id::new("offscreen-page-capture"))).unwrap_or(false);
        let fetch = move || {
            let result = fullapp_platform::http::get(&source, std::time::Duration::from_secs(20))
                .map_err(|error| format!("Image download unavailable: {error}"))
                .and_then(|response| {
                    let status = response.status();
                    set_http_status(&source, (!status.is_success()).then_some(status.as_u16()));
                    if !status.is_success() {
                        return Err("Could not download image. Check the URL and try again.".into());
                    }
                    fullapp_platform::http::read_limited(response, MAX_BYTES as usize).map_err(|error| error.to_string())
                });
            let state = finish(result, &ctx, &source);
            cache
                .lock()
                .unwrap()
                .insert(source.clone(), (Instant::now(), state.clone()));
            ctx.request_repaint();
            state
        };
        if sync { return fetch(); }
        std::thread::spawn(move || { fetch(); });
        ImageState::Loading
    } else {
        let state = finish(read_file(&local_path(source)), ctx, source);
        cache
            .lock()
            .unwrap()
            .insert(source.into(), (Instant::now(), state.clone()));
        state
    }
}

/// Mapping shared by thumbnails and both image widget kinds. UV crop is centred.
pub fn image_rect(rect: Rect, size: Vec2, fit: ImageFit) -> (Rect, Rect) {
    let full_uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    if rect.width() <= 0.0 || rect.height() <= 0.0 || size.x <= 0.0 || size.y <= 0.0 {
        return (rect, full_uv);
    }
    match fit {
        ImageFit::Fill => (rect, full_uv),
        ImageFit::Contain => (
            Rect::from_center_size(
                rect.center(),
                size * (rect.width() / size.x).min(rect.height() / size.y),
            ),
            full_uv,
        ),
        ImageFit::Cover => {
            let scale = (rect.width() / size.x).max(rect.height() / size.y);
            let uv_size = rect.size() / (size * scale);
            (rect, Rect::from_center_size(pos2(0.5, 0.5), uv_size))
        }
        // BoxFit.fitWidth / fitHeight / none / scaleDown: scaled, centred, cropped to the box.
        ImageFit::FitWidth | ImageFit::FitHeight | ImageFit::None | ImageFit::ScaleDown => {
            let scale = match fit {
                ImageFit::FitWidth => rect.width() / size.x,
                ImageFit::FitHeight => rect.height() / size.y,
                ImageFit::None => 1.0,
                _ => (rect.width() / size.x).min(rect.height() / size.y).min(1.0),
            };
            let drawn = size * scale;
            let shown = vec2(drawn.x.min(rect.width()), drawn.y.min(rect.height()));
            let uv = vec2(shown.x / drawn.x, shown.y / drawn.y);
            (Rect::from_center_size(rect.center(), shown), Rect::from_center_size(pos2(0.5, 0.5), uv))
        }
    }
}

/// A picture on the page canvas: while it loads or when it can't be read, nothing, as the
/// original's builder shows it (WidgetsTest captures) rather than a box of our own.
pub fn paint_on_canvas(painter: &Painter, source: &str, rect: Rect, fit: ImageFit, radius: f32) -> ImageState {
    if matches!(load(painter.ctx(), source), ImageState::Ready(..)) { paint(painter, source, rect, fit, radius) } else { load(painter.ctx(), source) }
}

pub fn paint(
    painter: &Painter,
    source: &str,
    rect: Rect,
    fit: ImageFit,
    radius: f32,
) -> ImageState {
    let state = load(painter.ctx(), source);
    if let ImageState::Ready(texture, size) = &state {
        let (dest, uv) = image_rect(rect, vec2(size[0] as f32, size[1] as f32), fit);
        let rad = radius.max(0.0).min(rect.width().min(rect.height()) / 2.0);
        // Clip the rounded mask to the fitted rectangle, including circular Contain images.
        let mut polygon = vec![];
        for (center, angle) in [
            (pos2(rect.right() - rad, rect.top() + rad), -90.0f32),
            (pos2(rect.right() - rad, rect.bottom() - rad), 0.0),
            (pos2(rect.left() + rad, rect.bottom() - rad), 90.0),
            (pos2(rect.left() + rad, rect.top() + rad), 180.0),
        ] {
            for i in 0..=12 {
                let a = (angle + 90.0 * i as f32 / 12.0).to_radians();
                polygon.push(center + vec2(a.cos(), a.sin()) * rad);
            }
        }
        for (axis, bound, greater) in [
            (0, dest.left(), true),
            (0, dest.right(), false),
            (1, dest.top(), true),
            (1, dest.bottom(), false),
        ] {
            let old = std::mem::take(&mut polygon);
            if old.is_empty() {
                break;
            }
            let inside = |p: egui::Pos2| {
                if greater {
                    p[axis] >= bound
                } else {
                    p[axis] <= bound
                }
            };
            let mut prev = *old.last().unwrap();
            for cur in old {
                if inside(prev) != inside(cur) {
                    let t = (bound - prev[axis]) / (cur[axis] - prev[axis]);
                    polygon.push(prev + (cur - prev) * t);
                }
                if inside(cur) {
                    polygon.push(cur);
                }
                prev = cur;
            }
        }
        if polygon.len() >= 3 && dest.width() > 0.0 && dest.height() > 0.0 {
            let mut mesh = egui::Mesh::with_texture(texture.id());
            for p in &polygon {
                let q = (*p - dest.min) / dest.size();
                mesh.vertices.push(egui::epaint::Vertex {
                    pos: *p,
                    uv: uv.min + uv.size() * q,
                    color: Color32::WHITE,
                });
            }
            for i in 1..polygon.len() - 1 {
                mesh.add_triangle(0, i as u32, i as u32 + 1);
            }
            painter.add(egui::Shape::mesh(mesh));
        }
    } else {
        painter.rect_filled(
            rect,
            egui::CornerRadius::same(radius.min(255.0) as u8),
            PANEL2,
        );
        let text = if matches!(state, ImageState::Loading) {
            "Loading image…"
        } else {
            "Image unavailable"
        };
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            text,
            egui::FontId::proportional(12.0),
            MUTED,
        );
    }
    state
}

pub fn use_image(editor: &mut Editor, source: String) {
    if editor.selected_node().is_some_and(|n| matches!(n.kind, Kind::Image | Kind::CircleImage)) {
        if let Some(mut node) = editor.selected_node_mut() {
            *node.props.image_path_mut() = source;
        }
    } else {
        editor.insert_node(Node::new(Kind::Image).with(|p| *p.image_path_mut() = source), None);
    }
    editor.left = LeftTab::Pages;
}

pub fn library(left_panel: &mut LeftPanel, editor: &mut Editor, ui: &mut egui::Ui) {
    let tab_id = ui.id().with("media_scope");
    let filter_id = ui.id().with("media_kind");
    let select_id = ui.id().with("media_selecting");
    let selected_id = ui.id().with("media_selected");
    let delete_id = ui.id().with("media_delete_request");
    let mut pending_delete = ui.ctx().data_mut(|data| data.get_temp::<(bool, BTreeSet<String>)>(delete_id));
    let mut selecting = ui.ctx().data_mut(|data| data.get_temp::<bool>(select_id).unwrap_or(false));
    let mut selected = ui.ctx().data_mut(|data| data.get_temp::<BTreeSet<String>>(selected_id).unwrap_or_default());
    selected.retain(|source| editor.project.assets.contains(source));
    let mut team = ui.ctx().data_mut(|data| data.get_temp::<bool>(tab_id).unwrap_or(false));
    let mut filter = ui.ctx().data_mut(|data| data.get_temp::<usize>(filter_id).unwrap_or(0));
    ui.horizontal(|ui| {
        ui.label(RichText::new("Media Assets").family(egui::FontFamily::Name("storyboard-bold".into())).size(20.0));
        let mut scope = usize::from(team);
        crate::editor::canvas::workspace::segmented(ui, &mut scope, &["Project", "Team"]);
        team = scope == 1;
    });
    ui.ctx().data_mut(|data| data.insert_temp(tab_id, team));
    if team {
        ui.add_space(60.0);
        // panels/10-media/01-team.
        ui.label(RichText::new("Images, videos and files shared across every project in your team.").color(MUTED));
        ui.add_space((ui.available_height() / 2.0 - 120.0).max(20.0));
        ui.vertical_centered(|ui| {
            ui.label(RichText::new("Team Media Assets").strong().size(15.0));
            ui.label(RichText::new("You don't have any team media assets.").color(MUTED));
            ui.add_space(6.0);
            ui.label(RichText::new("Navigate to the Team Media Assets page underneath My Team in\nyour dashboard to add assets that you can use across any team\nprojects.").color(MUTED));
        });
        return;
    }
    ui.label(RichText::new("Upload images, videos, audio and other files to use throughout your project.").color(MUTED));
    ui.add_space(10.0);
    // With no media, the row holds only "Upload Media" (panels/10-media/00-page).
    let has_media = !editor.project.assets.is_empty();
    ui.horizontal_wrapped(|ui| {
        if has_media { ui.add(egui::TextEdit::singleline(&mut left_panel.media_query).hint_text("Search media assets...").desired_width(280.0)); }
        for (index, label) in ["All", "Images", "Videos", "Audio", "Other"].iter().enumerate().filter(|_| has_media) {
            let count = editor.project.assets.iter().filter(|source| match index {
                1 => asset_kind(source) == AssetKind::Image,
                2 => asset_kind(source) == AssetKind::Video,
                3 => asset_kind(source) == AssetKind::Audio,
                4 => asset_kind(source) == AssetKind::Other,
                _ => true,
            }).count();
            ui.selectable_value(&mut filter, index, format!("{label} {count}"));
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(egui::Button::new(RichText::new("⇪  Upload Media").color(egui::Color32::WHITE)).fill(ACCENT)).on_hover_text("Upload Media").clicked() {
                if let Some(files) = crate::studio::file_dialog::FileDialog::new().pick_files() {
                    let directory = storage_dir(editor.path.as_deref());
                    let mut added = 0;
                    for file in files {
                        match import_file(&file, &directory) {
                            Ok(source) => {
                                if !editor.project.assets.contains(&source) {
                                    editor.project.scope().assets.push(source);
                                    added += 1;
                                }
                            }
                            Err(e) => editor.toast(format!("{}: {e}", name(&file.to_string_lossy()))),
                        }
                    }
                    if added > 0 {
                        editor.toast(format!("Imported {added} assets"));
                    }
                }
            }
            if has_media && ui.add(egui::Button::new(if selecting { "Cancel" } else { "Select" }).selected(selecting)).clicked() {
                selecting = !selecting;
                selected.clear();
            }
            if selecting && !selected.is_empty() {
                let can_remove = selected.iter().all(|source| references(&editor.project, source) == 0);
                if ui.add_enabled(can_remove, egui::Button::new(format!("Delete selected ({})", selected.len())))
                    .on_disabled_hover_text("Remove existing uses before deleting these assets.").clicked() {
                    pending_delete = Some((true, selected.clone()));
                }
            }
        });
    });
    ui.ctx().data_mut(|data| data.insert_temp(filter_id, filter));
    ui.add_space(12.0);
    let query = left_panel.media_query.to_lowercase();
    let sources: Vec<_> = editor
        .project
        .assets
        .iter()
        .filter(|s| name(s).to_lowercase().contains(&query))
        .filter(|source| match filter {
            1 => asset_kind(source) == AssetKind::Image,
            2 => asset_kind(source) == AssetKind::Video,
            3 => asset_kind(source) == AssetKind::Audio,
            4 => asset_kind(source) == AssetKind::Other,
            _ => true,
        })
        .cloned()
        .collect();
    if sources.is_empty() {
        if editor.project.assets.is_empty() {
            // panels/10-media/00-page.
            ui.add_space((ui.available_height() / 2.0 - 100.0).max(20.0));
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("Project Media").strong().size(15.0));
                ui.label(RichText::new("You don't have any media associated with this project.").color(MUTED));
                ui.add_space(6.0);
                ui.label(RichText::new("Use the Upload Media button in the top right or Drag & Drop to add\nassets that you can use throughout your project.").color(MUTED));
            });
        } else {
            ui.add_space(40.0);
            ui.vertical_centered(|ui| { ui.label(RichText::new("No matching assets").size(18.0)); });
        }
    }
    let columns = ((ui.available_width() + 16.0) / 234.0).floor().max(1.0) as usize;
    let thumbnail_height = if ui.available_width() < 1200.0 { 126.0 } else { 166.0 };
    let mut remove = None;
    let mut use_source = None;
    egui::Grid::new("image_library")
        .num_columns(columns)
        .spacing(vec2(16.0, 16.0))
        .show(ui, |ui| {
            for (index, source) in sources.iter().enumerate() {
                egui::Frame::new()
                    .fill(PANEL)
                    .stroke(egui::Stroke::new(1.0, BORDER))
                    .corner_radius(10)
                    .inner_margin(0)
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.set_width(218.0);
                            let (rect, response) =
                                ui.allocate_exact_size(vec2(218.0, thumbnail_height), egui::Sense::click());
                            ui.painter().rect_filled(rect, 8, PANEL2);
                            let is_image = asset_kind(source) == AssetKind::Image;
                            let state = if is_image {
                                paint(ui.painter(), source, rect, ImageFit::Contain, 6.0)
                            } else if asset_kind(source) == AssetKind::Video {
                                // Its first frame, as the original's Media Assets cards show a video.
                                if let crate::render::video::State::Ready(poster) = crate::render::video::poster(ui.ctx(), source) {
                                    let ratio = poster.size[0] as f32 / poster.size[1].max(1) as f32;
                                    let uv = if rect.width() / rect.height() > ratio {
                                        let h = ratio / (rect.width() / rect.height());
                                        Rect::from_min_max(pos2(0.0, (1.0 - h) / 2.0), pos2(1.0, (1.0 + h) / 2.0))
                                    } else {
                                        let w = (rect.width() / rect.height()) / ratio;
                                        Rect::from_min_max(pos2((1.0 - w) / 2.0, 0.0), pos2((1.0 + w) / 2.0, 1.0))
                                    };
                                    ui.painter().with_clip_rect(rect).image(poster.texture.id(), rect, uv, egui::Color32::WHITE);
                                    ui.painter().circle_filled(rect.center(), 18.0, egui::Color32::from_black_alpha(150));
                                    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, crate::render::icon_glyph("play_arrow"), crate::render::nav_icons::font(22.0), egui::Color32::WHITE);
                                } else {
                                    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "Video", egui::FontId::proportional(20.0), MUTED);
                                }
                                ImageState::Loading
                            } else {
                                let label = match asset_kind(source) {
                                    AssetKind::Video => "Video",
                                    AssetKind::Audio => "Audio",
                                    _ => "File",
                                };
                                ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, label, egui::FontId::proportional(20.0), MUTED);
                                ImageState::Loading
                            };
                            if response.double_clicked() && is_image && !selecting {
                                use_source = Some(source.clone());
                            }
                            if selecting {
                                let mut checked = selected.contains(source);
                                let clicked = response.clicked();
                                ui.scope_builder(egui::UiBuilder::new().max_rect(Rect::from_min_size(rect.min + vec2(8.0, 8.0), vec2(24.0, 24.0))), |ui| {
                                    if ui.checkbox(&mut checked, "").changed() || clicked {
                                        if clicked { checked = !checked; }
                                        if checked { selected.insert(source.clone()); } else { selected.remove(source); }
                                    }
                                });
                            }
                            ui.add(
                                egui::Label::new(RichText::new(name(source)).strong().size(12.0))
                                    .truncate(),
                            )
                            .on_hover_text(source);
                            match state {
                                ImageState::Ready(_, size) => {
                                    ui.label(
                                        RichText::new(format!("{} × {} px", size[0], size[1]))
                                            .color(MUTED)
                                            .size(11.0),
                                    );
                                }
                                ImageState::Error(e) => {
                                    ui.label(RichText::new("Unable to load").color(RED).size(11.0))
                                        .on_hover_text(e);
                                    if ui.small_button("Retry").clicked() {
                                        forget(ui.ctx(), source);
                                    }
                                }
                                _ if is_image => {
                                    ui.label(RichText::new("Loading…").color(MUTED).size(11.0));
                                }
                                _ => {
                                    let size = std::fs::metadata(source).map(|metadata| format!("{} KB", metadata.len().div_ceil(1024))).unwrap_or_else(|_| "File unavailable".into());
                                    ui.label(RichText::new(size).color(MUTED).size(11.0));
                                }
                            }
                            let used = references(&editor.project, source);
                            ui.horizontal(|ui| {
                                if is_image && ui.small_button("Use image").clicked() {
                                    use_source = Some(source.clone());
                                }
                                if ui
                                    .add_enabled(used == 0, egui::Button::new("Remove").small())
                                    .on_disabled_hover_text(format!(
                                        "Used by {used} widgets. Replace their images first."
                                    ))
                                    .clicked()
                                {
                                    remove = Some(source.clone());
                                }
                            });
                            
                        });
                    });
                if (index + 1) % columns == 0 {
                    ui.end_row();
                }
            }
        });
    if let Some(source) = remove {
        pending_delete = Some((false, BTreeSet::from([source])));
    }
    if let Some((bulk, sources)) = &pending_delete {
        // Original confirmDeleteMediaAssetV2 0x19bad54 and
        // _confirmBulkDeleteV2 0x19bdcb8 both await confirmation.
        // The separate typed DELETE ALL dialog does not belong to this path.
        let title = if *bulk { format!("Delete {} assets?", sources.len()) } else { "Delete asset?".into() };
        let mut open = true;
        let mut accepted = false;
        let mut cancelled = false;
        egui::Window::new(title).id(delete_id.with("window")).open(&mut open)
            .collapsible(false).resizable(false).default_width(360.0).show(ui.ctx(), |ui| {
                ui.label(if *bulk { "The selected assets will be removed from this project.".into() }
                    else { format!("\"{}\" will be removed from this project.", name(sources.first().unwrap())) });
                let can_remove = sources.iter().all(|source| references(&editor.project, source) == 0);
                if !can_remove { ui.colored_label(YELLOW, "Remove existing uses before deleting these assets."); }
                ui.horizontal(|ui| {
                    if ui.button("Cancel").clicked() { cancelled = true; }
                    if ui.add_enabled(can_remove, egui::Button::new("Delete").fill(RED)).clicked() { accepted = true; }
                });
            });
        if accepted {
            editor.project.scope().assets.retain(|source| !sources.contains(source));
            selected.retain(|source| !sources.contains(source));
        }
        if accepted || cancelled || !open { pending_delete = None; }
    }
    if let Some(source) = use_source {
        use_image(editor, source);
    }
    ui.ctx().data_mut(|data| {
        data.insert_temp(select_id, selecting);
        data.insert_temp(selected_id, selected);
        if let Some(request) = pending_delete { data.insert_temp(delete_id, request); }
        else { data.remove::<(bool, BTreeSet<String>)>(delete_id); }
    });
}

#[cfg(test)]
mod tests {
    /// A project's media live with it: a path relative to the project file, or an absolute path of another computer
    /// (or of the project's old `.media` folder) found by its name in the project's own `.media` folder.
    #[test]
    fn media_are_found_beside_the_project() {
        let dir = std::env::temp_dir().join(format!("fullapp-media-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("shop.media")).unwrap();
        std::fs::write(dir.join("shop.media/logo_0123456789abcdef.png"), b"png").unwrap();
        let file = Some(dir.join("shop.json"));
        let own = dir.join("shop.media/logo_0123456789abcdef.png");
        assert_eq!(super::local_path_in("shop.media/logo_0123456789abcdef.png", file.clone()), own);
        assert_eq!(super::local_path_in("/Users/someone/Library/old-name.media/logo_0123456789abcdef.png", file.clone()), own);
        // Without the project's file, or not there: the path as it is (reported missing).
        assert_eq!(super::local_path_in("shop.media/logo_0123456789abcdef.png", None), std::path::PathBuf::from("shop.media/logo_0123456789abcdef.png"));
        assert_eq!(super::local_path_in("assets/images/other.png", file), std::path::PathBuf::from("assets/images/other.png"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    use super::*;

    #[test]
    fn media_files_keep_their_bytes_extensions_and_export_categories() {
        let directory = scratch("all-kinds");
        let mut project = Project::blank("Media");
        // Media no widget uses: exported with Download Unused Project Assets (App Details).
        setting::download::UNUSED_ASSETS.set(&mut project, true);
        for (filename, bytes, folder) in [
            ("config.json", b"{\"enabled\":true}".as_slice(), "files"),
            ("clip.mp4", b"video-fixture".as_slice(), "videos"),
            ("sound.mp3", b"audio-fixture".as_slice(), "audios"),
        ] {
            let original = directory.join(filename);
            std::fs::write(&original, bytes).unwrap();
            let imported = import_file(&original, &directory.join("owned")).unwrap();
            assert_eq!(std::fs::read(&imported).unwrap(), bytes);
            assert!(export_path(&imported).starts_with(&format!("assets/{folder}/")));
            assert!(export_path(&imported).ends_with(Path::new(filename).extension().unwrap().to_str().unwrap()));
            project.assets.push(imported);
        }
        let exported = export_files(&project).unwrap();
        assert_eq!(exported.len(), 3);
        assert!(exported.iter().any(|(path, bytes)| path.ends_with(".mp4") && bytes == b"video-fixture"));
        let restored: Project = serde_json::from_str(&serde_json::to_string(&project).unwrap()).unwrap();
        assert_eq!(restored.assets, project.assets);
    }

    fn scratch(name: &str) -> PathBuf {
        let path = crate::repo::root()
            .join("target/test-scratch/media")
            .join(name);
        std::fs::create_dir_all(&path).unwrap();
        path
    }
    fn png(path: &Path, color: [u8; 4]) {
        image::RgbaImage::from_pixel(80, 40, image::Rgba(color))
            .save(path)
            .unwrap();
    }

    #[test]
    fn imported_assets_survive_original_deletion_and_export_with_components() {
        let dir = scratch("roundtrip");
        let a = dir.join("a");
        let b = dir.join("b");
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        png(&a.join("photo.png"), [255, 0, 0, 255]);
        png(&b.join("photo.png"), [0, 0, 255, 255]);
        let first = import_file(&a.join("photo.png"), &dir.join("owned")).unwrap();
        let second = import_file(&b.join("photo.png"), &dir.join("owned")).unwrap();
        assert_ne!(first, second);
        assert_eq!(
            first,
            import_file(&a.join("photo.png"), &dir.join("owned")).unwrap()
        );
        std::fs::remove_file(a.join("photo.png")).unwrap();
        std::fs::remove_file(b.join("photo.png")).unwrap();
        let mut p = Project::blank("Image Test");
        p.assets = vec![first.clone()];
        p.pages[0]
            .root
            .children
            .push(Node::new(Kind::Image).with(|props| {
                *props.image_path_mut() = first.clone();
                *props.image_fit_mut() = ImageFit::Contain;
            }));
        p.pages[0].root.children.push(
            Node::new(Kind::Image)
                .with(|props| *props.image_path_mut() = "https://example.com/a.jpg?x=1&y=2".into()),
        );
        p.components.push(Component {
            id: new_id(),
            name: "Avatar".into(),
            root: Node::new(Kind::CircleImage).with(|props| {
                *props.image_path_mut() = second.clone();
                *props.image_fit_mut() = ImageFit::Fill;
            }),
        });
        let json = serde_json::to_string(&p).unwrap();
        let restored: Project = serde_json::from_str(&json).unwrap();
        assert_eq!(restored, p);
        assert_eq!(references(&p, &second), 1);
        let export_dir = dir.join("flutter");
        // Reset only the generated test files, so repeated test runs have identical conditions.
        let _ = std::fs::remove_dir_all(&export_dir);
        crate::export::codegen::export(&p, &export_dir).unwrap();
        let path = export_dir.join(export_path(&first));
        assert_eq!(
            image::open(&path).unwrap().into_rgba8().get_pixel(0, 0).0,
            [255, 0, 0, 255]
        );
        assert!(export_dir.join(export_path(&second)).is_file());
        let yaml = std::fs::read_to_string(export_dir.join("pubspec.yaml")).unwrap();
        assert!(yaml.contains(&export_path(&first)) && yaml.contains(&export_path(&second)));
        let page =
            std::fs::read_to_string(export_dir.join("lib/pages/home_page/home_page.dart"))
                .unwrap();
        assert!(page.contains("Image.asset(") && page.contains("fit: BoxFit.contain"));
        assert!(page.contains("Image.network('https://example.com/a.jpg?x=1&y=2'"));
        // Keep the fixture for an independent Dart analyzer pass.
        std::fs::write(dir.join("project.json"), json).unwrap();
        std::fs::write(&path, b"user-edited-image").unwrap();
        let (_, kept) = crate::export::codegen::export_report(&p, &export_dir).unwrap();
        assert!(kept.contains(&export_path(&first)));
        assert_eq!(std::fs::read(&path).unwrap(), b"user-edited-image");
        // Put back a real image after checking edit protection.
        std::fs::copy(&first, &path).unwrap();
        *p.pages[0].root.children[0].props.image_path_mut() =
            dir.join("missing.png").to_string_lossy().into_owned();
        let missing = dir.join("missing-export");
        let _ = std::fs::remove_dir_all(&missing);
        assert!(crate::export::codegen::export(&p, &missing).is_err());
        assert!(!missing.join("pubspec.yaml").exists());
    }

    #[test]
    fn svg_is_rasterized_and_gif_export_keeps_animation_bytes() {
        let dir = scratch("formats");
        let svg = dir.join("shape.svg");
        std::fs::write(&svg,"<svg xmlns='http://www.w3.org/2000/svg' width='20' height='10'><rect width='20' height='10' fill='red' fill-opacity='.5'/></svg>").unwrap();
        let source = import_file(&svg, &dir.join("owned")).unwrap();
        let rgba = decode(&std::fs::read(&source).unwrap()).unwrap();
        assert_eq!(rgba.dimensions(), (20, 10));
        assert_eq!(rgba.get_pixel(5, 5).0, [255, 0, 0, 128]);
        let gif = dir.join("animation.gif");
        let mut encoder = image::codecs::gif::GifEncoder::new(std::fs::File::create(&gif).unwrap());
        encoder
            .encode_frame(image::Frame::new(image::RgbaImage::from_pixel(
                10,
                10,
                image::Rgba([255, 0, 0, 255]),
            )))
            .unwrap();
        encoder
            .encode_frame(image::Frame::new(image::RgbaImage::from_pixel(
                10,
                10,
                image::Rgba([0, 0, 255, 255]),
            )))
            .unwrap();
        drop(encoder);
        let mut p = Project::blank("Formats");
        // Media no widget uses: exported with Download Unused Project Assets (App Details).
        setting::download::UNUSED_ASSETS.set(&mut p, true);
        p.assets = vec![source.clone(), gif.to_string_lossy().into_owned()];
        for extension in ["jpg", "webp", "bmp"] {
            let path = dir.join(format!("raster.{extension}"));
            image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(
                20,
                10,
                image::Rgb([255, 0, 0]),
            ))
            .save(&path)
            .unwrap();
            p.assets
                .push(import_file(&path, &dir.join("owned")).unwrap());
        }
        let files = export_files(&p).unwrap();
        let svg_bytes = &files
            .iter()
            .find(|(p, _)| p == &export_path(&source))
            .unwrap()
            .1;
        assert_eq!(
            image::load_from_memory(svg_bytes)
                .unwrap()
                .into_rgba8()
                .get_pixel(5, 5)
                .0,
            [255, 0, 0, 128]
        );
        let gif_bytes = &files.iter().find(|(p, _)| p.ends_with(".gif")).unwrap().1;
        assert_eq!(*gif_bytes, std::fs::read(gif).unwrap());
        let broken = dir.join("broken.png");
        std::fs::write(&broken, b"not an image").unwrap();
        assert!(import_file(&broken, &dir.join("bad-import")).is_err());
        assert!(!dir.join("bad-import").exists());
    }

    #[test]
    fn actual_image_pixels_obey_fit_and_circle_clipping() {
        let dir = scratch("pixels");
        let path = dir.join("solid.png");
        png(&path, [255, 0, 0, 255]);
        let source = path.to_string_lossy();
        for (fit, radius, label) in [
            (ImageFit::Cover, 0.0, "cover"),
            (ImageFit::Contain, 0.0, "contain"),
            (ImageFit::Fill, 50.0, "circle"),
        ] {
            let ctx = Context::default();
            let out = ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(100.0, 100.0))),
                    ..Default::default()
                },
                |ctx| {
                    let painter = ctx.layer_painter(egui::LayerId::background());
                    assert!(matches!(
                        paint(
                            &painter,
                            &source,
                            Rect::from_min_size(egui::Pos2::ZERO, vec2(100.0, 100.0)),
                            fit,
                            radius
                        ),
                        ImageState::Ready(..)
                    ));
                },
            );
            let mut textures = HashMap::new();
            for (id, delta) in &out.textures_delta.set {
                let egui::ImageData::Color(image) = &delta.image;
                textures.insert(*id, (**image).clone());
            }
            let jobs = ctx.tessellate(out.shapes, out.pixels_per_point);
            let pixels = crate::gate::audit::rasterize(&jobs, &textures, 100, 100).unwrap();
            assert_eq!(&pixels.get_pixel(50, 50).0[..3], &[255, 0, 0]);
            let corner = &pixels.get_pixel(2, 2).0[..3];
            if fit == ImageFit::Contain || radius > 0.0 {
                assert_eq!(corner, &[16, 17, 20]);
            } else {
                assert_eq!(corner, &[255, 0, 0]);
            }
            pixels.save(dir.join(format!("{label}.png"))).unwrap();
        }
        let (_, uv) = image_rect(
            Rect::from_min_size(egui::Pos2::ZERO, vec2(100.0, 100.0)),
            vec2(200.0, 100.0),
            ImageFit::Cover,
        );
        assert_eq!(uv, Rect::from_min_max(pos2(0.25, 0.0), pos2(0.75, 1.0)));
    }

    #[test]
    fn library_use_inserts_then_replaces_image_and_old_projects_still_open() {
        let ctx = Context::default();
        let mut app =
            FlowApp::for_test_sample(&ctx);
        app.selected = None;
        let count = app.root().unwrap().children.len();
        use_image(&mut app, "first.png".into());
        assert_eq!(app.root().unwrap().children.len(), count + 1);
        assert_eq!(app.selected_node().unwrap().props.image_path(), "first.png");
        use_image(&mut app, "second.png".into());
        assert_eq!(app.root().unwrap().children.len(), count + 1);
        assert_eq!(app.selected_node().unwrap().props.image_path(), "second.png");
        let mut old = serde_json::to_value(WidgetProps::default()).unwrap();
        old.as_object_mut().unwrap().remove("image_path");
        old.as_object_mut().unwrap().remove("image_fit");
        let restored: WidgetProps = serde_json::from_value(old).unwrap();
        assert_eq!(restored.image_fit(), ImageFit::Cover);
        assert!(restored.image_path().is_empty());
    }

    #[test]
    fn library_buttons_stay_visible_and_click_inserts_the_chosen_image() {
        let dir = scratch("interaction");
        let ctx = Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        app.left = LeftTab::Media;
        app.selected = None;
        app.project.setup().assets.clear();
        for i in 0..6 {
            let path = dir.join(format!("picture-{i}.png"));
            png(&path, [i * 30, 100, 200, 255]);
            app.project.setup().assets.push(path.to_string_lossy().into_owned());
        }
        let screen = Rect::from_min_size(egui::Pos2::ZERO, vec2(1100.0, 700.0));
        let mut output = None;
        for frame in 0..8 {
            output = Some(ctx.run(
                egui::RawInput {
                    screen_rect: Some(screen),
                    time: Some(frame as f64 / 60.0),
                    ..Default::default()
                },
                |ctx| app.draw_ui(ctx),
            ));
        }
        fn buttons(shape: &egui::Shape, points: &mut Vec<egui::Pos2>) {
            match shape {
                egui::Shape::Text(t) if t.galley.job.text == "Use image" => {
                    points.push(t.pos + t.galley.size() / 2.0)
                }
                egui::Shape::Vec(shapes) => {
                    for shape in shapes {
                        buttons(shape, points);
                    }
                }
                _ => {}
            }
        }
        let mut points = vec![];
        for shape in &output.unwrap().shapes {
            buttons(&shape.shape, &mut points);
        }
        assert_eq!(points.len(), 6);
        assert!(points.iter().all(|p| screen.contains(*p)));
        assert!(points[4].y > points[0].y + 100.0);
        let point = points[0];
        for pressed in [true, false] {
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events: vec![
                        egui::Event::PointerMoved(point),
                        egui::Event::PointerButton {
                            pos: point,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                    ..Default::default()
                },
                |ctx| app.draw_ui(ctx),
            );
        }
        assert_eq!(app.left, LeftTab::Pages);
        assert_eq!(app.selected_node().unwrap().kind, Kind::Image);
        assert_eq!(
            *app.selected_node().unwrap().props.image_path(),
            app.project.assets[0]
        );
    }
}
