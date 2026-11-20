//! Draw a frame at one pixel per design point in an isolated egui context.

use std::collections::HashMap;
use std::path::Path;

use egui::{pos2, vec2, ColorImage, LayerId, Rect, TextureId};
use image::{codecs::png::PngEncoder, ImageEncoder, RgbaImage};

use crate::{
    gfonts,
    images::Photos,
    layout,
    model::{Design, Frame},
    render, storage,
};

pub fn fonts_for_export(ctx: &egui::Context, theme: &crate::theme::Theme) -> egui::FontDefinitions {
    let mut fonts = ctx.fonts(|fonts| fonts.definitions().clone());
    gfonts::register_for_export(
        &mut fonts,
        &storage::fonts_dir(),
        &[&theme.font_primary, &theme.font_secondary, &theme.font_mono],
    );
    fonts
}

pub fn frame_png(
    design: &Design,
    frame: &Frame,
    project: Option<&Path>,
    fonts: egui::FontDefinitions,
) -> Result<(Vec<u8>, [u32; 2]), String> {
    let size = pixel_size(frame)?;
    let rgba = raster_frame(design, frame, size, project, fonts, |_| {})?;
    let mut output = Vec::new();
    PngEncoder::new(&mut output)
        .write_image(
            rgba.as_raw(),
            size[0],
            size[1],
            image::ExtendedColorType::Rgba8,
        )
        .map_err(|error| error.to_string())?;
    Ok((output, size))
}

pub(crate) fn pixel_size(frame: &Frame) -> Result<[u32; 2], String> {
    if frame.pending {
        return Err("Generation is still in progress.".into());
    }
    let [w, h] = [frame.w, frame.h].map(|points| points.round().max(1.0));
    // Bound allocation even for malformed imported dimensions.
    if !w.is_finite() || !h.is_finite() || frame.w <= 0.0 || frame.h <= 0.0 || w * h > 64_000_000.0
    {
        return Err("Frame dimensions are outside the supported PNG size.".into());
    }
    Ok([w as u32, h as u32])
}

pub(crate) fn raster_frame(
    design: &Design,
    frame: &Frame,
    size: [u32; 2],
    project: Option<&Path>,
    fonts: egui::FontDefinitions,
    mut inspect_layout: impl FnMut(&[layout::Laid<'_>]),
) -> Result<RgbaImage, String> {
    let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(frame.w, frame.h));
    let screen = Rect::from_min_size(rect.min, vec2(size[0] as f32, size[1] as f32));
    let ctx = egui::Context::default();
    ctx.set_fonts(fonts);
    let photos = Photos::for_export(project);
    let expanded = layout::expand(&frame.root, &design.components);
    let output = ctx.run(
        egui::RawInput {
            screen_rect: Some(screen),
            ..Default::default()
        },
        |ctx| {
            let painter = ctx
                .layer_painter(LayerId::background())
                .with_clip_rect(rect);
            let paint = render::Paint {
                painter: &painter,
                origin: rect.min,
                zoom: 1.0,
                theme: &design.theme,
                dark: design.dark,
                photos: &photos,
            };
            let laid = render::paint_frame(&paint, &expanded, rect.size());
            inspect_layout(&laid);
        },
    );
    let jobs = ctx.tessellate(output.shapes, output.pixels_per_point);
    let mut textures: HashMap<TextureId, ColorImage> = HashMap::new();
    for (id, delta) in output.textures_delta.set {
        let egui::ImageData::Color(img) = delta.image;
        if let Some([x, y]) = delta.pos {
            let image = textures
                .get_mut(&id)
                .ok_or("Missing base texture for frame export.")?;
            for (row, pixels) in img.pixels.chunks_exact(img.size[0]).enumerate() {
                let offset = (y + row) * image.size[0] + x;
                image.pixels[offset..offset + pixels.len()].copy_from_slice(pixels);
            }
        } else {
            textures.insert(id, (*img).clone());
        }
    }
    fullapp_kit::render::rasterize(&jobs, &textures, size[0], size[1])
        .map_err(|error| error.to_string())
}
