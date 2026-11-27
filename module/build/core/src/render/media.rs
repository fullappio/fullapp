//! Real project images shared by the library, canvas, preview and Flutter export.
use crate::core::model::*;
use crate::core::project_setting as setting;
use std::{
    collections::BTreeSet,
    io::Cursor,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

pub const MAX_BYTES: u64 = 40 * 1024 * 1024;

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
pub static PROJECT_FILE: Mutex<Option<PathBuf>> = Mutex::new(None);

thread_local! {
    pub static SCOPED_PROJECT_FILE: std::cell::RefCell<Option<Option<PathBuf>>> = const { std::cell::RefCell::new(None) };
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
///    golden/project/, a project moved with its `.media` folder), else from the working folder (as before);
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

pub fn read_file(path: &Path) -> Result<Vec<u8>, String> {
    // A custom shader's .frag file (Shader Asset) is a shader, not an image.
    let what = if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("frag")) { "Shader" } else { "Image" };
    let metadata = std::fs::metadata(path).map_err(|e| format!("{what} unavailable: {e}"))?;
    if metadata.len() > MAX_BYTES {
        return Err("Image exceeds 40 MB".into());
    }
    std::fs::read(path).map_err(|e| format!("Could not read image: {e}"))
}

pub fn decode(bytes: &[u8]) -> Result<image::RgbaImage, String> {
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

/// The pictures decoded again from their bytes, the most recently used last (a few: a layer's).
pub type Decoded = Vec<(String, Arc<Vec<u8>>, Arc<image::RgbaImage>)>;

thread_local! {
    pub static DECODED: std::cell::RefCell<Decoded> = const { std::cell::RefCell::new(Vec::new()) };
}
