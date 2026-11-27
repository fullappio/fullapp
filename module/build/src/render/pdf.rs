//! The first page of a PdfViewer's file, drawn on the canvas as the original's builder shows it (49-pdfviewer/01: the
//! sample PDF's first page, as tall as the viewer, centred across): the file is read (downloaded once, in the
//! background unless FULLAPP_SYNC_MEDIA asks for it before drawing, as the media are), its first page rasterised by
//! hayro (pure Rust, on the CPU) at 1.5 × its size, kept as a texture.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

/// A file's first page: loading, its texture and its size in pixels, or why it can't be shown.
#[derive(Clone)]
pub enum State {
    Loading,
    Ready(egui::TextureHandle, [usize; 2]),
    Error(String),
}

/// The pages read so far, by path (their pixels until made a texture).
fn cache() -> &'static Mutex<HashMap<String, Result<egui::ColorImage, String>>> {
    static CACHE: OnceLock<Mutex<HashMap<String, Result<egui::ColorImage, String>>>> = OnceLock::new();
    CACHE.get_or_init(Default::default)
}

const MAX_BYTES: usize = 64 << 20;
/// The page's pixels per PDF point.
const SCALE: f32 = 1.5;

fn read(source: &str) -> Result<Vec<u8>, String> {
    const DOWNLOAD_ERROR: &str = "Could not download the PDF. Check the path.";
    if let Some(file) = crate::render::media::test_network_file(source) {
        return std::fs::read(file).map_err(|_| DOWNLOAD_ERROR.to_owned());
    }
    if crate::render::media::is_remote(source) {
        let response = fullapp_platform::http::get(source, std::time::Duration::from_secs(20)).map_err(|_| DOWNLOAD_ERROR.to_owned())?
            .error_for_status().map_err(|_| DOWNLOAD_ERROR.to_owned())?;
        fullapp_platform::http::read_limited(response, MAX_BYTES).map_err(|_| DOWNLOAD_ERROR.to_owned())
    } else {
        std::fs::read(crate::render::media::local_path(source)).map_err(|_| "PDF file not found.".to_string())
    }
}

/// The first page of a PDF file's bytes, on white.
pub fn first_page(bytes: Vec<u8>) -> Result<egui::ColorImage, String> {
    let pdf = hayro::hayro_syntax::Pdf::new(std::sync::Arc::new(bytes)).map_err(|_| "Not a PDF file.".to_string())?;
    let pages = pdf.pages();
    let page = pages.first().ok_or_else(|| "The PDF has no page.".to_string())?;
    let cache = hayro::RenderCache::new();
    let pixmap = hayro::render(page, &cache, &hayro::hayro_interpret::InterpreterSettings::default(), &hayro::RenderSettings::default(),
        &hayro::PixmapSettings { x_scale: SCALE, y_scale: SCALE, bg_color: hayro::vello_cpu::color::palette::css::WHITE });
    let (w, h) = (pixmap.width() as usize, pixmap.height() as usize);
    if w == 0 || h == 0 { return Err("The PDF's page is empty.".into()); }
    Ok(egui::ColorImage::from_rgba_premultiplied([w, h], pixmap.data_as_u8_slice()))
}

fn load(source: &str) -> Result<egui::ColorImage, String> {
    read(source).and_then(first_page)
}

/// The first page of the file at `source` (a web address or a file of the project).
pub fn page(ctx: &egui::Context, source: &str) -> State {
    let source = source.trim().to_string();
    if source.is_empty() { return State::Error("Set the path of a PDF.".into()); }
    let texture_id = egui::Id::new(("pdf-page-texture", &source));
    if let Some((handle, size)) = ctx.data(|d| d.get_temp::<(egui::TextureHandle, [usize; 2])>(texture_id)) {
        return State::Ready(handle, size);
    }
    let read = cache().lock().unwrap().get(&source).cloned();
    match read {
        Some(Ok(image)) => {
            let size = image.size;
            let handle = ctx.load_texture(format!("pdf-page {source}"), image, egui::TextureOptions::LINEAR);
            ctx.data_mut(|d| d.insert_temp(texture_id, (handle.clone(), size)));
            State::Ready(handle, size)
        }
        Some(Err(e)) => State::Error(e),
        None if std::env::var_os("FULLAPP_SYNC_MEDIA").is_some() => {
            let result = load(&source);
            cache().lock().unwrap().insert(source.clone(), result);
            page(ctx, &source)
        }
        None => {
            // Marked as loading (an error until it is read), then read in the background.
            let loading = egui::Id::new(("pdf-page-loading", &source));
            if !ctx.data(|d| d.get_temp::<bool>(loading)).unwrap_or(false) {
                ctx.data_mut(|d| d.insert_temp(loading, true));
                let (ctx, source) = (ctx.clone(), source.clone());
                std::thread::spawn(move || {
                    let result = load(&source);
                    cache().lock().unwrap().insert(source, result);
                    ctx.request_repaint();
                });
            }
            State::Loading
        }
    }
}

/// The page painted in `rect`: as tall as it, centred across, clipped to it; whether it was drawn.
pub fn paint(painter: &egui::Painter, rect: egui::Rect, source: &str) -> bool {
    let State::Ready(texture, [w, h]) = page(painter.ctx(), source) else { return false };
    let height = rect.height();
    let width = height * w as f32 / h as f32;
    let at = egui::Rect::from_min_size(egui::pos2(rect.center().x - width / 2.0, rect.top()), egui::vec2(width, height));
    painter.with_clip_rect(rect.intersect(painter.clip_rect())).image(texture.id(), at, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
    true
}

#[cfg(test)]
mod tests {
    /// A one-page PDF drawn by hand: its first page is rasterised at 1.5 × its size, on white, the rectangle it fills
    /// in black where it is.
    #[test]
    fn rasterises_the_first_page() {
        let content = "0 0 0 rg 10 10 30 20 re f";
        let objects = [
            "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
            "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_string(),
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 100 50] /Contents 4 0 R >>".to_string(),
            format!("<< /Length {} >>\nstream\n{content}\nendstream", content.len()),
        ];
        let mut pdf = b"%PDF-1.4\n".to_vec();
        let mut offsets = vec![];
        for (i, o) in objects.iter().enumerate() {
            offsets.push(pdf.len());
            pdf.extend(format!("{} 0 obj\n{o}\nendobj\n", i + 1).as_bytes());
        }
        let xref = pdf.len();
        pdf.extend(format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).as_bytes());
        for o in offsets { pdf.extend(format!("{o:010} 00000 n \n").as_bytes()); }
        pdf.extend(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", objects.len() + 1).as_bytes());
        let image = super::first_page(pdf).unwrap();
        assert_eq!(image.size, [150, 75]);
        // The rectangle's middle (25, 20 in PDF points from the bottom left) is black, the top left corner white.
        let at = |x: usize, y: usize| image.pixels[y * 150 + x];
        assert_eq!(at(37, 37), egui::Color32::BLACK);
        assert_eq!(at(2, 2), egui::Color32::WHITE);
    }
}
