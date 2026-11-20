use glam::{Vec2, Vec3};
use image::{Rgba, RgbaImage};

pub fn color(hex: &str, opacity: f32) -> Rgba<u8> {
    let h = hex.trim_start_matches('#');
    let n = u32::from_str_radix(h, 16).unwrap_or(0xffffff);
    let (r, g, b) = if h.len() == 3 {
        (((n >> 8) & 15) * 17, ((n >> 4) & 15) * 17, (n & 15) * 17)
    } else {
        ((n >> 16) & 255, (n >> 8) & 255, n & 255)
    };
    Rgba([
        r as u8,
        g as u8,
        b as u8,
        (opacity.clamp(0., 100.) * 2.55).round() as u8,
    ])
}
pub fn blend(dst: &mut Rgba<u8>, src: Rgba<u8>) {
    let a = src[3] as f32 / 255.;
    if a <= 0. {
        return;
    }
    let da = dst[3] as f32 / 255.;
    let out = a + da * (1. - a);
    for i in 0..3 {
        dst[i] = ((src[i] as f32 * a + dst[i] as f32 * da * (1. - a)) / out)
            .round()
            .clamp(0., 255.) as u8
    }
    dst[3] = (out * 255.).round() as u8;
}
pub fn over(dst: &mut RgbaImage, src: &RgbaImage, x: i32, y: i32) {
    for sy in 0..src.height() {
        let dy = y + sy as i32;
        if dy < 0 || dy >= dst.height() as i32 {
            continue;
        }
        for sx in 0..src.width() {
            let dx = x + sx as i32;
            if dx >= 0 && dx < dst.width() as i32 {
                blend(
                    dst.get_pixel_mut(dx as u32, dy as u32),
                    *src.get_pixel(sx, sy),
                )
            }
        }
    }
}
pub fn sample(img: &RgbaImage, uv: Vec2) -> Rgba<u8> {
    let x = uv.x.clamp(0., 1.) * (img.width() - 1) as f32;
    let y = uv.y.clamp(0., 1.) * (img.height() - 1) as f32;
    let x0 = x as u32;
    let y0 = y as u32;
    let x1 = (x0 + 1).min(img.width() - 1);
    let y1 = (y0 + 1).min(img.height() - 1);
    let tx = x - x0 as f32;
    let ty = y - y0 as f32;
    let p = [
        img.get_pixel(x0, y0),
        img.get_pixel(x1, y0),
        img.get_pixel(x0, y1),
        img.get_pixel(x1, y1),
    ];
    let weights = [
        (1. - tx) * (1. - ty),
        tx * (1. - ty),
        (1. - tx) * ty,
        tx * ty,
    ];
    // Interpolate premultiplied color to keep transparent edges clean.
    let a: f32 = (0..4).map(|i| p[i][3] as f32 * weights[i]).sum();
    let mut out = Rgba([0, 0, 0, a.round() as u8]);
    if a > 0. {
        for c in 0..3 {
            out[c] = ((0..4)
                .map(|i| p[i][c] as f32 * p[i][3] as f32 * weights[i])
                .sum::<f32>()
                / a) as u8
        }
    }
    out
}
#[derive(Clone, Copy)]
pub struct Vertex {
    pub p: Vec3,
    pub uv: Vec2,
}
fn edge(a: Vec2, b: Vec2, c: Vec2) -> f32 {
    (c.x - a.x) * (b.y - a.y) - (c.y - a.y) * (b.x - a.x)
}
pub fn triangle(
    out: &mut RgbaImage,
    depth: Option<&mut [f32]>,
    v: [Vertex; 3],
    texture: Option<&RgbaImage>,
    tint: Rgba<u8>,
    light: f32,
) {
    triangle_impl(out, depth, v, texture, tint, light, None);
}
/// Parameters for the upstream MeshStandardMaterial lighting model.
#[derive(Clone, Copy)]
pub struct Surface<'a> {
    pub color: Vec3,
    pub metallic: f32,
    pub roughness: f32,
    pub normals: [Vec3; 3],
    pub positions: [Vec3; 3],
    pub emissive: Vec3,
    pub emissive_texture: Option<&'a RgbaImage>,
}
pub fn triangle_pbr(
    out: &mut RgbaImage,
    depth: &mut [f32],
    v: [Vertex; 3],
    texture: Option<&RgbaImage>,
    alpha: u8,
    surface: Surface<'_>,
) {
    triangle_impl(
        out,
        Some(depth),
        v,
        texture,
        Rgba([255, 255, 255, alpha]),
        1.,
        Some(surface),
    );
}
#[allow(clippy::too_many_arguments)]
fn triangle_impl(
    out: &mut RgbaImage,
    mut depth: Option<&mut [f32]>,
    v: [Vertex; 3],
    texture: Option<&RgbaImage>,
    tint: Rgba<u8>,
    light: f32,
    surface: Option<Surface<'_>>,
) {
    let p = v.map(|v| v.p.truncate());
    let area = edge(p[0], p[1], p[2]);
    if area.abs() < 0.0001 || v.iter().any(|v| !v.p.is_finite() || v.p.z <= 0.) {
        return;
    }
    let min = p.iter().copied().reduce(Vec2::min).unwrap().max(Vec2::ZERO);
    let max = p
        .iter()
        .copied()
        .reduce(Vec2::max)
        .unwrap()
        .min(Vec2::new(out.width() as f32 - 1., out.height() as f32 - 1.));
    if min.x > max.x || min.y > max.y {
        return;
    }
    for y in min.y.floor() as u32..=max.y.ceil() as u32 {
        for x in min.x.floor() as u32..=max.x.ceil() as u32 {
            let pixel = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            let b = [
                edge(p[1], p[2], pixel) / area,
                edge(p[2], p[0], pixel) / area,
                edge(p[0], p[1], pixel) / area,
            ];
            // Half-open edge ownership prevents an alpha seam along the quad diagonal.
            if b.iter().any(|b| *b < 0.) {
                continue;
            }
            if (b[0] == 0. && !top_left(p[1], p[2]))
                || (b[1] == 0. && !top_left(p[2], p[0]))
                || (b[2] == 0. && !top_left(p[0], p[1]))
            {
                continue;
            }
            let iz = b[0] / v[0].p.z + b[1] / v[1].p.z + b[2] / v[2].p.z;
            let z = 1. / iz;
            let idx = (y * out.width() + x) as usize;
            if let Some(d) = depth.as_deref_mut()
                && z >= d[idx]
            {
                continue;
            }
            let weights = Vec3::new(b[0] / v[0].p.z, b[1] / v[1].p.z, b[2] / v[2].p.z) / iz;
            let uv = v[0].uv * weights.x + v[1].uv * weights.y + v[2].uv * weights.z;
            let mut c = texture.map_or(Rgba([255; 4]), |t| sample(t, uv));
            if let Some(surface) = surface {
                let albedo = Vec3::new(srgb_linear(c[0]), srgb_linear(c[1]), srgb_linear(c[2]))
                    * surface.color;
                let mut normal = (surface.normals[0] * weights.x
                    + surface.normals[1] * weights.y
                    + surface.normals[2] * weights.z)
                    .normalize_or_zero();
                // Projection reverses Y; a negative area is the back face.
                if area < 0. {
                    normal = -normal;
                }
                let point = surface.positions[0] * weights.x
                    + surface.positions[1] * weights.y
                    + surface.positions[2] * weights.z;
                let view = (Vec3::new(0., 0., 6.) - point).normalize_or_zero();
                let diffuse = albedo * (1. - surface.metallic);
                let f0 = Vec3::splat(0.04).lerp(albedo, surface.metallic);
                let mut color = diffuse * 0.5;
                let roughness = surface.roughness.max(0.0525);
                let alpha = roughness * roughness;
                let a2 = alpha * alpha;
                let nv = normal.dot(view).clamp(0.0001, 1.);
                for (direction, intensity) in [
                    (Vec3::new(2., 3., 4.).normalize(), 0.8),
                    (Vec3::new(-2., 1., 2.).normalize(), 0.4),
                    (Vec3::new(0., -2., -3.).normalize(), 0.3),
                ] {
                    let nl = normal.dot(direction).max(0.);
                    if nl == 0. {
                        continue;
                    }
                    let half = (direction + view).normalize_or_zero();
                    let nh = normal.dot(half).max(0.);
                    let vh = view.dot(half).max(0.);
                    let fresnel = f0 + (Vec3::ONE - f0) * ((-5.55473 * vh - 6.98316) * vh).exp2();
                    let distribution =
                        a2 / (std::f32::consts::PI * (nh * nh * (a2 - 1.) + 1.).powi(2));
                    let visibility = 0.5
                        / (nl * (nv * nv * (1. - a2) + a2).sqrt()
                            + nv * (nl * nl * (1. - a2) + a2).sqrt())
                        .max(0.000001);
                    color += (diffuse
                        + fresnel * (std::f32::consts::PI * visibility * distribution))
                        * (nl * intensity);
                }
                let emissive_texture = surface.emissive_texture.map_or(Vec3::ONE, |image| {
                    let p = sample(image, uv);
                    Vec3::new(srgb_linear(p[0]), srgb_linear(p[1]), srgb_linear(p[2]))
                });
                color += surface.emissive * emissive_texture;
                for i in 0..3 {
                    c[i] = linear_srgb(color[i]);
                }
            } else {
                for i in 0..3 {
                    c[i] = (c[i] as f32 * tint[i] as f32 / 255. * light).clamp(0., 255.) as u8;
                }
            }
            c[3] = (c[3] as f32 * tint[3] as f32 / 255.) as u8;
            if c[3] == 0 {
                continue;
            }
            if let Some(d) = depth.as_deref_mut() {
                d[idx] = z
            }
            blend(out.get_pixel_mut(x, y), c);
        }
    }
}
fn top_left(a: Vec2, b: Vec2) -> bool {
    a.y < b.y || (a.y == b.y && a.x > b.x)
}
pub fn layer(
    out: &mut RgbaImage,
    img: &RgbaImage,
    center: Vec2,
    size: Vec2,
    angle: f32,
    tilt: f32,
    opacity: f32,
) {
    let r = angle.to_radians();
    let yaw = tilt.to_radians();
    let distance = size.max_element() * 3.;
    let corners = [
        (-0.5, -0.5, 0., 0.),
        (0.5, -0.5, 1., 0.),
        (0.5, 0.5, 1., 1.),
        (-0.5, 0.5, 0., 1.),
    ];
    let vertices = corners.map(|(x, y, u, v)| {
        let x = x * size.x;
        let y = y * size.y;
        let z = distance + x * yaw.sin();
        let px = x * yaw.cos() * distance / z;
        let py = y * distance / z;
        Vertex {
            p: Vec3::new(
                center.x + px * r.cos() - py * r.sin(),
                center.y + px * r.sin() + py * r.cos(),
                z,
            ),
            uv: Vec2::new(u, v),
        }
    });
    let tint = color("#ffffff", opacity);
    triangle(
        out,
        None,
        [vertices[0], vertices[1], vertices[2]],
        Some(img),
        tint,
        1.,
    );
    triangle(
        out,
        None,
        [vertices[0], vertices[2], vertices[3]],
        Some(img),
        tint,
        1.,
    );
}
pub fn rounded(img: &mut RgbaImage, radius: f32) {
    let r = radius
        .min(img.width() as f32 / 2.)
        .min(img.height() as f32 / 2.)
        .max(0.);
    if r < 0.1 {
        return;
    }
    for y in 0..img.height() {
        for x in 0..img.width() {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let dx = (r - px).max(px - (img.width() as f32 - r)).max(0.);
            let dy = (r - py).max(py - (img.height() as f32 - r)).max(0.);
            let coverage = (r + 0.5 - (dx * dx + dy * dy).sqrt()).clamp(0., 1.);
            let p = img.get_pixel_mut(x, y);
            p[3] = (p[3] as f32 * coverage) as u8
        }
    }
}

/// Quadratic corners used by the original 3D display texture.
pub fn rounded_quadratic(image: &mut RgbaImage, radius: f32) {
    let r = radius
        .min(image.width() as f32 / 2.)
        .min(image.height() as f32 / 2.)
        .max(0.);
    if r < 1. {
        return;
    }
    let (w, h) = image.dimensions();
    for y in 0..r.ceil() as u32 {
        for x in 0..r.ceil() as u32 {
            let mut coverage = 0.;
            for dy in [0.25, 0.75] {
                for dx in [0.25, 0.75] {
                    if ((x as f32 + dx) / r).sqrt() + ((y as f32 + dy) / r).sqrt() >= 1. {
                        coverage += 0.25;
                    }
                }
            }
            for (px, py) in [
                (x, y),
                (w - 1 - x, y),
                (x, h - 1 - y),
                (w - 1 - x, h - 1 - y),
            ] {
                let p = image.get_pixel_mut(px, py);
                p[3] = (p[3] as f32 * coverage).round() as u8;
            }
        }
    }
}

pub fn srgb_linear(value: u8) -> f32 {
    let c = value as f32 / 255.;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}
fn linear_srgb(value: f32) -> u8 {
    let v = value.max(0.);
    ((if v <= 0.0031308 {
        v * 12.92
    } else {
        1.055 * v.powf(1. / 2.4) - 0.055
    }) * 255.)
        .clamp(0., 255.) as u8
}
