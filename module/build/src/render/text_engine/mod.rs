pub use fullapp_build_core::render::text_engine::*;
pub mod skia;
#[cfg(test)]
mod tests;

/// A laid-out paragraph drawn into an image: premultiplied RGBA, `width × height` pixels, at `scale` pixels per
/// logical pixel. The image's top-left corner is at `origin` (logical pixels) in the paragraph's coordinates, so
/// glyphs that overhang the line boxes (italics, shadows, tall ascents) are kept.
#[derive(Clone, Debug)]
pub struct TextRaster {
    pub width: usize,
    pub height: usize,
    pub scale: f64,
    pub origin: (f64, f64),
    pub rgba_premultiplied: Vec<u8>,
}
