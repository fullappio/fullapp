//! Draw a frame at one pixel per design point in an isolated egui context.

use std::collections::HashMap;
use std::path::Path;

use egui::{pos2, vec2, ColorImage, LayerId, Pos2, Rect, TextureId};
use image::{codecs::png::PngEncoder, ImageEncoder, Rgba, RgbaImage};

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
    // Egui uses its active theme to convert glyph coverage into atlas alpha.
    // Use the exported design's mode, independent of the editor's appearance.
    ctx.set_theme(if design.dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    });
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
    rasterize(&jobs, &textures, size)
}

fn rasterize(
    jobs: &[egui::ClippedPrimitive],
    textures: &HashMap<TextureId, ColorImage>,
    [width, height]: [u32; 2],
) -> Result<RgbaImage, String> {
    // Design exports compose into an opaque, eight-bit framebuffer like the native capture.
    let mut dst = RgbaImage::from_pixel(width, height, Rgba([16, 17, 20, 255]));
    let screen = Rect::from_min_max(Pos2::ZERO, pos2(width as f32, height as f32));
    for job in jobs {
        let egui::epaint::Primitive::Mesh(mesh) = &job.primitive else {
            return Err("Unsupported paint callback in frame export.".into());
        };
        let texture = textures
            .get(&mesh.texture_id)
            .ok_or("Missing frame texture.")?;
        let clip = Rect::from_min_max(
            pos2(job.clip_rect.min.x.round(), job.clip_rect.min.y.round()),
            pos2(job.clip_rect.max.x.round(), job.clip_rect.max.y.round()),
        )
        .intersect(screen);
        for triangle in mesh.indices.chunks_exact(3) {
            paint_triangle(
                [triangle[0], triangle[1], triangle[2]].map(|i| mesh.vertices[i as usize]),
                clip,
                texture,
                &mut dst,
            );
        }
    }
    Ok(dst)
}

fn paint_triangle(
    mut vertices: [egui::epaint::Vertex; 3],
    clip: Rect,
    texture: &ColorImage,
    dst: &mut RgbaImage,
) {
    let [first, second, third] = vertices.map(|v| v.pos);
    let area = edge(first, second)(f64::from(third.x), f64::from(third.y));
    if area == 0.0 || !area.is_finite() {
        return;
    }
    if area < 0.0 {
        vertices.swap(0, 1);
    }
    let [a, b, c] = vertices.map(|v| v.pos);
    let bounds = Rect::from_points(&[a, b, c]).intersect(clip);
    let edges = [(b, c), (c, a), (a, b)];
    // A shared edge owns its pixel centers on exactly one side.
    let inclusive = edges.map(|(from, to)| to.y < from.y || (to.y == from.y && to.x > from.x));
    let edges = edges.map(|(from, to)| edge(from, to));
    let inverse_area = 1.0 / area.abs();
    let [first, second, third] = vertices;
    for y in bounds.min.y.floor() as u32..bounds.max.y.ceil() as u32 {
        for x in bounds.min.x.floor() as u32..bounds.max.x.ceil() as u32 {
            let values = edges
                .each_ref()
                .map(|edge| edge(f64::from(x) + 0.5, f64::from(y) + 0.5));
            if values
                .into_iter()
                .zip(inclusive)
                .any(|(value, inclusive)| value < 0.0 || (value == 0.0 && !inclusive))
            {
                continue;
            }
            let [a, b, c] = values.map(|value| (value * inverse_area) as f32);
            let uv = first.uv.to_vec2() * a + second.uv.to_vec2() * b + third.uv.to_vec2() * c;
            let mut src = sample_linear(texture, uv);
            for (channel, value) in src.iter_mut().enumerate() {
                let color = a * f32::from(first.color[channel])
                    + b * f32::from(second.color[channel])
                    + c * f32::from(third.color[channel]);
                *value *= color / 255.0;
            }

            // Egui's textures and vertex colors use gamma-space premultiplied alpha.
            // Round each blend to the nearest RGBA8 value to avoid darkening layered fills.
            let pixel = dst.get_pixel_mut(x, y);
            let remaining = 1.0 - src[3] / 255.0;
            for channel in 0..3 {
                pixel[channel] = (src[channel] + f32::from(pixel[channel]) * remaining)
                    .clamp(0.0, 255.0)
                    .round() as u8;
            }
        }
    }
}

fn edge(from: Pos2, to: Pos2) -> impl Fn(f64, f64) -> f64 {
    let [x0, y0, x1, y1] = [from.x, from.y, to.x, to.y].map(f64::from);
    let dx = x1 - x0;
    let dy = y1 - y0;
    // Reversing this edge negates its equation, including at shared pixel centers.
    let offset = x0 * y1 - x1 * y0;
    move |x, y| dx * y - dy * x + offset
}

fn sample_linear(texture: &ColorImage, uv: egui::Vec2) -> [f32; 4] {
    // Both the font atlas and the photo textures use linear filtering and clamp to edge.
    let [width, height] = texture.size;
    let x = (uv.x * width as f32 - 0.5).clamp(0.0, (width - 1) as f32);
    let y = (uv.y * height as f32 - 0.5).clamp(0.0, (height - 1) as f32);
    let (x0, y0) = (x as usize, y as usize);
    let (x1, y1) = ((x0 + 1).min(width - 1), (y0 + 1).min(height - 1));
    let [top_left, top_right, bottom_left, bottom_right] =
        [(x0, y0), (x1, y0), (x0, y1), (x1, y1)].map(|(x, y)| texture[(x, y)]);
    std::array::from_fn(|channel| {
        let lerp = |a: egui::Color32, b: egui::Color32| {
            egui::lerp(f32::from(a[channel])..=f32::from(b[channel]), x.fract())
        };
        egui::lerp(
            lerp(top_left, top_right)..=lerp(bottom_left, bottom_right),
            y.fract(),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{epaint, Color32};

    #[test]
    fn translucent_quad_rounds_once_per_pixel() {
        let rect = Rect::from_min_size(Pos2::ZERO, vec2(3.0, 3.0));
        let mut mesh = epaint::Mesh::default();
        mesh.add_colored_rect(rect, Color32::from_rgb(253, 252, 251));
        mesh.add_colored_rect(rect, Color32::from_black_alpha(64));
        let textures =
            HashMap::from([(mesh.texture_id, ColorImage::filled([1, 1], Color32::WHITE))]);
        let jobs = [egui::ClippedPrimitive {
            clip_rect: rect,
            primitive: epaint::Primitive::Mesh(mesh),
        }];

        let png = rasterize(&jobs, &textures, [3, 3]).unwrap();
        assert!(png.pixels().all(|p| p.0 == [190, 189, 188, 255]));
    }
}
