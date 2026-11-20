use super::raster::{self, Vertex};
use crate::model::Device;
use anyhow::{Context, Result, ensure};
use glam::{Mat4, Vec2, Vec3};
use image::{Rgba, RgbaImage};

struct Part {
    positions: Vec<Vec3>,
    normals: Vec<Vec3>,
    uvs: Vec<Vec2>,
    indices: Vec<u32>,
    color: Rgba<u8>,
    base_color: Vec3,
    metallic: f32,
    roughness: f32,
    emissive: Vec3,
    emissive_texture: Option<usize>,
    texture: Option<usize>,
    name: String,
}
pub struct Phone {
    parts: Vec<Part>,
    textures: Vec<RgbaImage>,
    screen_center: Vec3,
    base_scale: f32,
    screen_min: Vec3,
    screen_max: Vec3,
}
impl Phone {
    pub fn load(samsung: bool) -> Result<Self> {
        let bytes: &[u8] = if samsung {
            include_bytes!("../../assets/models/samsung-galaxy-s25-ultra.glb")
        } else {
            include_bytes!("../../assets/models/iphone-15-pro-max.glb")
        };
        let (doc, buffers, images) = gltf::import_slice(bytes)?;
        let mut parts = vec![];
        fn visit(
            node: gltf::Node<'_>,
            parent: Mat4,
            buffers: &[gltf::buffer::Data],
            parts: &mut Vec<Part>,
        ) {
            let transform = parent * Mat4::from_cols_array_2d(&node.transform().matrix());
            let normal = transform.inverse().transpose();
            if let Some(mesh) = node.mesh() {
                for primitive in mesh.primitives() {
                    let reader = primitive.reader(|b| Some(&buffers[b.index()]));
                    let Some(p) = reader.read_positions() else {
                        continue;
                    };
                    let positions: Vec<Vec3> = p
                        .map(|v| transform.transform_point3(Vec3::from(v)))
                        .collect();
                    let normals = reader
                        .read_normals()
                        .map(|n| {
                            n.map(|v| normal.transform_vector3(Vec3::from(v)).normalize_or_zero())
                                .collect()
                        })
                        .unwrap_or_else(|| vec![Vec3::Z; positions.len()]);
                    let uvs = reader
                        .read_tex_coords(0)
                        .map(|u| u.into_f32().map(Vec2::from).collect())
                        .unwrap_or_else(|| vec![Vec2::ZERO; positions.len()]);
                    let indices = reader
                        .read_indices()
                        .map(|i| i.into_u32().collect())
                        .unwrap_or_else(|| (0..positions.len() as u32).collect());
                    let mat = primitive.material();
                    let pbr = mat.pbr_metallic_roughness();
                    let factor = pbr.base_color_factor();
                    let color = Rgba([
                        (factor[0] * 255.) as u8,
                        (factor[1] * 255.) as u8,
                        (factor[2] * 255.) as u8,
                        (factor[3] * 255.) as u8,
                    ]);
                    let texture = pbr
                        .base_color_texture()
                        .map(|t| t.texture().source().index());
                    parts.push(Part {
                        positions,
                        normals,
                        uvs,
                        indices,
                        color,
                        base_color: Vec3::new(factor[0], factor[1], factor[2]),
                        metallic: pbr.metallic_factor(),
                        roughness: pbr.roughness_factor(),
                        emissive: Vec3::from(mat.emissive_factor()),
                        emissive_texture: mat
                            .emissive_texture()
                            .map(|t| t.texture().source().index()),
                        texture,
                        name: mat.name().unwrap_or("").to_lowercase(),
                    });
                }
            }
            for child in node.children() {
                visit(child, transform, buffers, parts)
            }
        }
        for node in doc
            .default_scene()
            .or_else(|| doc.scenes().next())
            .context("Missing model scene")?
            .nodes()
        {
            visit(node, Mat4::IDENTITY, &buffers, &mut parts)
        }
        let all = parts.iter().flat_map(|p| p.positions.iter().copied());
        let min = all.clone().reduce(Vec3::min).context("Empty phone model")?;
        let max = all.reduce(Vec3::max).unwrap();
        let base_scale = 3.75 / (max - min).max_element();
        // Keep the display calibration from the original GLB integration. The iPhone's
        // largest material named "glass" is the rear camera plate, not the screen.
        let screen_height = 4.3 * if samsung { 0.66 } else { 0.826 };
        let aspect = if samsung {
            1440.0 / 3120.0
        } else {
            1290.0 / 2796.0
        };
        let screen_center = if samsung {
            Vec3::new(0.0, 0.0, 0.08)
        } else {
            Vec3::new(0.027, 0.745, 0.098)
        };
        let half = Vec3::new(screen_height * aspect / 2.0, screen_height / 2.0, 0.0);
        let screen_min = screen_center - half;
        let screen_max = screen_center + half;
        let textures = images
            .into_iter()
            .map(|i| {
                let channels = match i.format {
                    gltf::image::Format::R8 => 1,
                    gltf::image::Format::R8G8 => 2,
                    gltf::image::Format::R8G8B8 => 3,
                    gltf::image::Format::R8G8B8A8 => 4,
                    _ => 0,
                };
                let mut img = RgbaImage::new(i.width, i.height);
                if channels > 0 {
                    for (p, c) in img.pixels_mut().zip(i.pixels.chunks_exact(channels)) {
                        *p = match channels {
                            1 => Rgba([c[0], c[0], c[0], 255]),
                            2 => Rgba([c[0], c[0], c[0], c[1]]),
                            3 => Rgba([c[0], c[1], c[2], 255]),
                            _ => Rgba([c[0], c[1], c[2], c[3]]),
                        }
                    }
                }
                img
            })
            .collect();
        Ok(Self {
            parts,
            textures,
            screen_center,
            base_scale,
            screen_min,
            screen_max,
        })
    }
    pub fn render(
        &self,
        width: u32,
        height: u32,
        image: Option<&RgbaImage>,
        settings: &Device,
        _scale: f32,
    ) -> Result<RgbaImage> {
        ensure!(width > 0 && height > 0, "Invalid 3D render dimensions");
        let mut out = RgbaImage::new(width, height);
        let mut zbuffer = vec![f32::INFINITY; (width * height) as usize];
        let rotation = Mat4::from_euler(
            glam::EulerRot::XYZ,
            settings.rotation_3d.x.to_radians(),
            settings.rotation_3d.y.to_radians(),
            settings.rotation_3d.z.to_radians(),
        );
        let screenshot_scale = settings.scale / 100.;
        let model_scale = self.base_scale * screenshot_scale;
        let focal = height as f32 / (2. * (35_f32.to_radians() / 2.).tan());
        let offset = Vec3::new(
            (settings.x - 50.) / 50. * (1. - screenshot_scale) * 0.9,
            -(settings.y - 50.) / 50. * (1. - screenshot_scale) * 2.,
            0.,
        );
        let project = |p: Vec3| {
            let p = rotation.transform_point3((p - self.screen_center) * model_scale) + offset;
            let z = 6. - p.z;
            Vec3::new(
                width as f32 / 2. + p.x * focal / z,
                height as f32 / 2. - p.y * focal / z,
                z,
            )
        };
        for part in &self.parts {
            let base_color = settings
                .frame_color_3d
                .as_deref()
                .and_then(|id| frame_preset(&settings.device_3d, id))
                .and_then(|preset| preset.materials.get(&part.name))
                .map_or(part.base_color, |hex| {
                    let p = raster::color(hex, 100.);
                    Vec3::new(
                        raster::srgb_linear(p[0]),
                        raster::srgb_linear(p[1]),
                        raster::srgb_linear(p[2]),
                    )
                });
            for tri in part.indices.as_chunks::<3>().0 {
                let ids = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
                if ids.iter().any(|i| *i >= part.positions.len()) {
                    continue;
                }
                let verts = ids.map(|i| Vertex {
                    p: project(part.positions[i]),
                    uv: part.uvs[i],
                });
                let normals = ids.map(|i| {
                    rotation
                        .transform_vector3(part.normals[i])
                        .normalize_or_zero()
                });
                let positions = ids.map(|i| {
                    rotation
                        .transform_point3((part.positions[i] - self.screen_center) * model_scale)
                        + offset
                });
                raster::triangle_pbr(
                    &mut out,
                    &mut zbuffer,
                    verts,
                    part.texture.and_then(|i| self.textures.get(i)),
                    part.color[3],
                    raster::Surface {
                        color: base_color,
                        metallic: part.metallic,
                        roughness: part.roughness,
                        normals,
                        positions,
                        emissive: part.emissive,
                        emissive_texture: part.emissive_texture.and_then(|i| self.textures.get(i)),
                    },
                );
            }
        }
        let screen_w =
            ((self.screen_max.x - self.screen_min.x) * model_scale * focal / 6.).max(1.) as u32;
        let screen_h =
            ((self.screen_max.y - self.screen_min.y) * model_scale * focal / 6.).max(1.) as u32;
        let texture = if let Some(img) = image {
            let mut rounded = img.clone();
            raster::rounded_quadratic(
                &mut rounded,
                img.width() as f32
                    * if settings.device_3d == "samsung" {
                        0.04
                    } else {
                        0.16
                    },
            );
            image::imageops::resize(
                &rounded,
                screen_w.min(8192),
                screen_h.min(8192),
                image::imageops::FilterType::Triangle,
            )
        } else {
            RgbaImage::from_pixel(screen_w, screen_h, raster::color("#111111", 100.))
        };
        let min = self.screen_min;
        let max = self.screen_max;
        let px = 0.;
        let py = 0.;
        let z = max.z;
        let pos = [
            Vec3::new(min.x + px, max.y - py, z),
            Vec3::new(max.x - px, max.y - py, z),
            Vec3::new(max.x - px, min.y + py, z),
            Vec3::new(min.x + px, min.y + py, z),
        ];
        let uv = [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y];
        let vs = std::array::from_fn::<_, 4, _>(|i| Vertex {
            p: project(pos[i]),
            uv: uv[i],
        });
        for ids in [[0, 1, 2], [0, 2, 3]] {
            raster::triangle(
                &mut out,
                Some(&mut zbuffer),
                ids.map(|i| vs[i]),
                Some(&texture),
                Rgba([255; 4]),
                1.,
            )
        }
        Ok(out)
    }
}
#[derive(serde::Deserialize)]
pub struct FramePreset {
    pub id: String,
    pub label: String,
    pub swatch: String,
    pub materials: std::collections::BTreeMap<String, String>,
}
pub fn frame_presets(device: &str) -> &'static [FramePreset] {
    static PRESETS: std::sync::OnceLock<std::collections::BTreeMap<String, Vec<FramePreset>>> =
        std::sync::OnceLock::new();
    PRESETS
        .get_or_init(|| {
            serde_json::from_str(include_str!("../../assets/frame-presets.json"))
                .expect("original device finishes")
        })
        .get(device)
        .map_or(&[], Vec::as_slice)
}
fn frame_preset(device: &str, id: &str) -> Option<&'static FramePreset> {
    frame_presets(device).iter().find(|p| p.id == id)
}
