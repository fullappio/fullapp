//! Text engine (phase 5, step 2): Flutter's text layout, reproduced with SkParagraph.
//!
//! Flutter lays text out with SkParagraph on every renderer (engine `txt/src/skia/paragraph_builder_skia.cc`);
//! [`skia::SkiaTextEngine`] builds the same paragraphs with the same settings, so line breaks, widths, heights and
//! baselines are Flutter's to the bit (golden/text: 48 + 33 cases against Flutter 3.38.9).
//!
//! It implements the layout's interface, `crate::layout::text::{TextEngine, ShapedText, TextLines}`; TextPainter's
//! rules stay in `layout/prim/paragraph.rs`. The paint handle (`TextLines::as_any`) is a [`skia::SkiaLines`], whose
//! [`skia::SkiaLines::raster`] draws the paragraph into an RGBA image for an egui texture (wired in step 3).
//!
//! Fonts are the exported app's: see [`fonts`].
// Wired into the canvas through crate::layout::text::app (phase 5, step 3); some of it serves only the tests.
#![allow(dead_code)]

pub mod fonts;
mod google_fonts_table;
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
