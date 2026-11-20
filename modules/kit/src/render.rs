use egui::{ColorImage, TextureId};
use std::collections::HashMap;

/// Rasterize egui meshes in framebuffer coordinates using the native canvas audit rules.
pub fn rasterize(
    jobs: &[egui::ClippedPrimitive],
    textures: &HashMap<TextureId, ColorImage>,
    w: u32,
    h: u32,
) -> Result<image::RgbaImage, Box<dyn std::error::Error>> {
    let mut dst = image::RgbaImage::from_pixel(w, h, image::Rgba([16, 17, 20, 255]));
    for job in jobs {
        let egui::epaint::Primitive::Mesh(mesh) = &job.primitive else {
            return Err("unsupported paint callback".into());
        };
        let tex = textures
            .get(&mesh.texture_id)
            .ok_or("missing mesh texture")?;
        for tri in mesh.indices.chunks_exact(3) {
            let v = [
                mesh.vertices[tri[0] as usize],
                mesh.vertices[tri[1] as usize],
                mesh.vertices[tri[2] as usize],
            ];
            let edge = |a: egui::Pos2, b: egui::Pos2, p: egui::Pos2| {
                (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x)
            };
            let area = edge(v[0].pos, v[1].pos, v[2].pos);
            if area.abs() < 0.0001 {
                continue;
            }
            let bounds = egui::Rect::from_min_max(
                egui::pos2(
                    v.iter().map(|v| v.pos.x).fold(f32::INFINITY, f32::min),
                    v.iter().map(|v| v.pos.y).fold(f32::INFINITY, f32::min),
                ),
                egui::pos2(
                    v.iter().map(|v| v.pos.x).fold(f32::NEG_INFINITY, f32::max),
                    v.iter().map(|v| v.pos.y).fold(f32::NEG_INFINITY, f32::max),
                ),
            )
            .intersect(job.clip_rect)
            .intersect(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(w as f32, h as f32),
            ));
            for y in
                bounds.top().max(0.0).floor() as u32..bounds.bottom().min(h as f32).ceil() as u32
            {
                for x in bounds.left().max(0.0).floor() as u32
                    ..bounds.right().min(w as f32).ceil() as u32
                {
                    let p = egui::pos2(x as f32 + 0.5, y as f32 + 0.5);
                    if !job.clip_rect.contains(p) {
                        continue;
                    }
                    // A pixel centre on an edge two triangles share must be drawn once, as a GPU's
                    // fill rule does; nudging the sample off the edge picks exactly one of them
                    // (otherwise translucent rounded fills got a dark doubled rim in captures).
                    let q = p + egui::vec2(1.0e-3, 1.7e-3);
                    let (qa, qb) = (
                        edge(v[1].pos, v[2].pos, q) / area,
                        edge(v[2].pos, v[0].pos, q) / area,
                    );
                    if qa < 0.0 || qb < 0.0 || 1.0 - qa - qb < 0.0 {
                        continue;
                    }
                    // Colours and texture coordinates still come from the pixel centre itself.
                    let a = (edge(v[1].pos, v[2].pos, p) / area).max(0.0);
                    let b = (edge(v[2].pos, v[0].pos, p) / area).max(0.0);
                    let c = (1.0 - a - b).max(0.0);
                    let uv = v[0].uv.to_vec2() * a + v[1].uv.to_vec2() * b + v[2].uv.to_vec2() * c;
                    let tx = (uv.x * tex.size[0] as f32 - 0.5).clamp(0.0, (tex.size[0] - 1) as f32);
                    let ty = (uv.y * tex.size[1] as f32 - 0.5).clamp(0.0, (tex.size[1] - 1) as f32);
                    let ix = tx.floor() as usize;
                    let iy = ty.floor() as usize;
                    let fx = tx.fract();
                    let fy = ty.fract();
                    let samples = [
                        (ix, iy, (1.0 - fx) * (1.0 - fy)),
                        ((ix + 1).min(tex.size[0] - 1), iy, fx * (1.0 - fy)),
                        (ix, (iy + 1).min(tex.size[1] - 1), (1.0 - fx) * fy),
                        (
                            (ix + 1).min(tex.size[0] - 1),
                            (iy + 1).min(tex.size[1] - 1),
                            fx * fy,
                        ),
                    ];
                    let mut src = [0.0; 4];
                    for k in 0..4 {
                        let t: f32 = samples
                            .iter()
                            .map(|(x, y, f)| tex.pixels[y * tex.size[0] + x][k] as f32 * f)
                            .sum();
                        src[k] = t
                            * (v[0].color[k] as f32 * a
                                + v[1].color[k] as f32 * b
                                + v[2].color[k] as f32 * c)
                            / 255.0;
                    }
                    let pixel = dst.get_pixel_mut(x, y);
                    for k in 0..3 {
                        pixel[k] = (src[k] + pixel[k] as f32 * (1.0 - src[3] / 255.0))
                            .clamp(0.0, 255.0) as u8;
                    }
                }
            }
        }
    }
    Ok(dst)
}
