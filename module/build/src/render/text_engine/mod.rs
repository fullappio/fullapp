#![allow(dead_code)]

pub mod fonts;
pub mod skia;
#[cfg(test)]
mod tests;

#[derive(Clone, Debug)]
pub struct TextRaster {
    pub width: usize,
    pub height: usize,
    pub scale: f64,
    pub origin: (f64, f64),
    pub rgba_premultiplied: Vec<u8>,
}
