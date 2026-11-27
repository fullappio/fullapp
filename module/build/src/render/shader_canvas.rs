use eframe::egui::{self, Rect};
use eframe::glow::{self, HasContext};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

#[derive(serde::Deserialize)]
struct Layout {
    children: bool,
    fields: Vec<(String, String)>,
}

fn layouts() -> &'static HashMap<String, Layout> {
    static TABLE: OnceLock<HashMap<String, Layout>> = OnceLock::new();
    TABLE.get_or_init(|| serde_json::from_str(include_str!("shader_layouts.json")).unwrap_or_default())
}

macro_rules! frags {
    ($($name:literal),* $(,)?) => {
        fn frag_source(name: &str) -> Option<&'static str> {
            match name { $($name => Some(include_str!(concat!("../../../../asset/shader/", $name))),)* _ => None }
        }
    };
}
frags!("tappable_smoke.frag", "voronoi_gradient.frag", "radial_smoke.frag", "tappable_slurp.frag", "metal_smoke.frag",
    "turbulence_gradient.frag", "perlin_gradient.frag", "tappable_pixel_dissolve.frag", "gritty_gradient.frag", "fbm_gradient.frag",
    "radial_simplex_gradient.frag", "crepuscular_rays.frag", "fur_planar.frag", "radial_fbm_gradient.frag", "ripple.frag",
    "click_ripple.frag", "pixel_dissolve.frag", "dither_wrap.frag", "iridescent_liquid_wrap.frag", "radial_pixel_dissolve.frag",
    "turbulence_wrap.frag", "radial_turbulence_gradient.frag", "radial_gritty_gradient.frag", "tappable_burn.frag",
    "radial_perlin_gradient.frag", "radial_burn.frag", "marble_smear.frag", "voronoise_gradient.frag", "simplex_gradient.frag",
    "peel_wrap.frag", "burn.frag", "liquid_patina.frag", "iridescent_liquid.frag", "kuwahara.frag", "fur_planar_mask.frag",
    "radial_voronoise_gradient.frag", "radial_voronoi_gradient.frag", "smoke.frag");

pub fn supported(frag: &str) -> bool {
    layouts().get(frag).is_some_and(|l| !l.children) && frag_source(frag).is_some()
}

pub fn supported_wrapper(frag: &str) -> bool {
    layouts().get(frag).is_some_and(|l| l.children) && frag_source(frag).is_some_and(|s| !samplers(s).is_empty())
}

fn samplers(source: &str) -> Vec<String> {
    source.lines().filter_map(|l| l.trim().strip_prefix("uniform sampler2D ")).map(|r| r.trim().trim_end_matches(';').trim().to_string()).collect()
}

fn uniforms(source: &str) -> Vec<(String, usize, usize)> {
    let mut out = Vec::new();
    for line in source.lines() {
        let line = line.trim();
        let Some(rest) = line.strip_prefix("uniform ") else { continue };
        let rest = rest.split("//").next().unwrap_or("").trim().trim_end_matches(';').trim();
        let mut parts = rest.split_whitespace();
        let (Some(ty), Some(name)) = (parts.next(), parts.next()) else { continue };
        let width = match ty { "float" => 1, "vec2" => 2, "vec3" => 3, "vec4" => 4, _ => continue };
        let (name, count) = match name.split_once('[') {
            Some((n, c)) => (n.to_string(), c.trim_end_matches(']').parse().unwrap_or(1)),
            None => (name.to_string(), 1),
        };
        out.push((name, width, count));
    }
    out
}

fn floats(frag: &str, size: egui::Vec2, time: f32, values: &[(String, f64)], colors: &[(String, [f32; 4])]) -> Vec<f32> {
    let mut out = vec![size.x, size.y, time];
    let Some(layout) = layouts().get(frag) else { return out };
    for (key, kind) in &layout.fields {
        match kind.as_str() {
            "float" => out.push(values.iter().find(|(k, _)| k == key).map(|(_, v)| *v as f32).unwrap_or(0.0)),
            _ => {
                let c = colors.iter().find(|(k, _)| k == key).map(|(_, c)| *c).unwrap_or([0.0, 0.0, 0.0, 1.0]);
                out.extend_from_slice(&c[..if kind == "rgba" { 4 } else { 3 }]);
            }
        }
    }
    out
}

struct Program {
    program: glow::Program,
    vao: glow::VertexArray,
    uniforms: Vec<(Option<glow::UniformLocation>, usize, usize, String)>,
    viewport: Option<glow::UniformLocation>,
    scale: Option<glow::UniformLocation>,
    sampler: Option<glow::UniformLocation>,
    texture: Option<glow::Texture>,
}

unsafe impl Send for Program {}

fn programs() -> &'static Mutex<HashMap<String, Option<Program>>> {
    static CACHE: OnceLock<Mutex<HashMap<String, Option<Program>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

const PRELUDE: &str = "#version 330 core\nuniform vec4 ffViewport;\nuniform vec2 ffScale;\nvec2 FlutterFragCoord() { return vec2(gl_FragCoord.x - ffViewport.x, ffViewport.y + ffViewport.w - gl_FragCoord.y) * ffScale; }\nvec4 ffSample(sampler2D s, vec2 uv) { return texture(s, vec2(uv.x, 1.0 - uv.y)); }\n";
const VERTEX: &str = "#version 330 core\nvoid main() { vec2 p = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2)); gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0); }\n";

unsafe fn compile(gl: &glow::Context, frag: &str) -> Option<Program> {
    let source = frag_source(frag)?;
    let mut body: String = source.lines().filter(|l| !l.trim_start().starts_with("#include") && !l.trim_start().starts_with("#version")).collect::<Vec<_>>().join("\n");
    for sampler in samplers(source) {
        body = body.replace(&format!("texture({sampler},"), &format!("ffSample({sampler},")).replace(&format!("texture({sampler} ,"), &format!("ffSample({sampler},"));
    }
    let fragment = format!("{PRELUDE}{body}\n");
    unsafe {
        let program = gl.create_program().ok()?;
        let mut shaders = Vec::new();
        for (kind, src) in [(glow::VERTEX_SHADER, VERTEX.to_string()), (glow::FRAGMENT_SHADER, fragment)] {
            let shader = gl.create_shader(kind).ok()?;
            gl.shader_source(shader, &src);
            gl.compile_shader(shader);
            if !gl.get_shader_compile_status(shader) {
                eprintln!("shader {frag}: {}", gl.get_shader_info_log(shader));
                return None;
            }
            gl.attach_shader(program, shader);
            shaders.push(shader);
        }
        gl.link_program(program);
        for s in shaders { gl.detach_shader(program, s); gl.delete_shader(s); }
        if !gl.get_program_link_status(program) {
            eprintln!("shader {frag}: {}", gl.get_program_info_log(program));
            return None;
        }
        let vao = gl.create_vertex_array().ok()?;
        let uniforms = uniforms(source).into_iter().map(|(name, width, count)| (gl.get_uniform_location(program, &name), width, count, name)).collect();
        let sampler = samplers(source).first().and_then(|name| gl.get_uniform_location(program, name));
        let texture = if sampler.is_some() { gl.create_texture().ok() } else { None };
        Some(Program { viewport: gl.get_uniform_location(program, "ffViewport"), scale: gl.get_uniform_location(program, "ffScale"), program, vao, uniforms, sampler, texture })
    }
}

pub const SOFTWARE_RASTER: &str = "software_raster";

pub fn stand_in(painter: &egui::Painter, rect: Rect, frag: &str, logical: egui::Vec2, values: &[(String, f64)], colors: &[(String, [f32; 4])]) {
    let value = |k: &str, d: f64| values.iter().find(|(n, _)| n == k).map_or(d, |(_, v)| *v);
    let c = |i: usize| colors.get(i).map(|(_, v)| egui::Color32::from_rgba_unmultiplied((v[0] * 255.0) as u8, (v[1] * 255.0) as u8, (v[2] * 255.0) as u8, (v[3] * 255.0) as u8));
    let (Some(a), b) = (c(0), c(1)) else { return };
    let b = b.unwrap_or(a);
    let scale = rect.width() / logical.x.max(1.0);
    let cell = 3.0 * scale;
    let angle = (value("gradientAngle", 90.0) as f32).to_radians();
    let (dx, dy) = (angle.cos(), angle.sin());
    let grit = frag.contains("gritty");
    let (cols, rows) = ((rect.width() / cell).ceil() as i32, (rect.height() / cell).ceil() as i32);
    let mut mesh = egui::Mesh::default();
    for j in 0..rows {
        for i in 0..cols {
            let (u, v) = ((i as f32 + 0.5) / cols as f32 - 0.5, (j as f32 + 0.5) / rows as f32 - 0.5);
            let t = u * dx + v * dy + 0.5;
            let noise = ((i as u32).wrapping_mul(73_856_093) ^ (j as u32).wrapping_mul(19_349_663)).wrapping_mul(2_654_435_761) >> 8;
            let n = (noise % 1000) as f32 / 1000.0 - 0.5;
            let color = if grit { if t + n * 0.45 > 0.5 { b } else { a } } else { a.lerp_to_gamma(b, t.clamp(0.0, 1.0)) };
            let r = Rect::from_min_size(rect.min + egui::vec2(i as f32 * cell, j as f32 * cell), egui::vec2(cell, cell)).intersect(rect);
            mesh.add_colored_rect(r, color);
        }
    }
    painter.add(egui::Shape::mesh(mesh));
}

pub fn paint(painter: &egui::Painter, rect: Rect, frag: &str, logical: egui::Vec2, time: f32, values: &[(String, f64)], colors: &[(String, [f32; 4])]) -> bool {
    if !(supported(frag) || supported_wrapper(frag)) || rect.width() < 1.0 || rect.height() < 1.0 { return false; }
    if painter.ctx().data(|d| d.get_temp::<bool>(egui::Id::new(SOFTWARE_RASTER))).unwrap_or(false) {
        stand_in(painter, rect, frag, logical, values, colors);
        return true;
    }
    let data = floats(frag, logical, time, values, colors);
    let frag = frag.to_string();
    let callback = eframe::egui_glow::CallbackFn::new(move |info, glow_painter| {
        let gl: &Arc<glow::Context> = glow_painter.gl();
        let mut cache = programs().lock().unwrap();
        let entry = cache.entry(frag.clone()).or_insert_with(|| unsafe { compile(gl, &frag) });
        let Some(program) = entry else { return };
        let px = info.viewport_in_pixels();
        unsafe {
            if let (Some(texture), Some(_)) = (program.texture, program.sampler.as_ref()) {
                gl.active_texture(glow::TEXTURE0);
                gl.bind_texture(glow::TEXTURE_2D, Some(texture));
                gl.copy_tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA, px.left_px, px.from_bottom_px, px.width_px.max(1), px.height_px.max(1), 0);
                for (name, value) in [(glow::TEXTURE_MIN_FILTER, glow::LINEAR), (glow::TEXTURE_MAG_FILTER, glow::LINEAR), (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE), (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE)] {
                    gl.tex_parameter_i32(glow::TEXTURE_2D, name, value as i32);
                }
            }
            gl.use_program(Some(program.program));
            gl.bind_vertex_array(Some(program.vao));
            if let Some(sampler) = program.sampler.as_ref() { gl.uniform_1_i32(Some(sampler), 0); }
            gl.uniform_4_f32(program.viewport.as_ref(), px.left_px as f32, px.from_bottom_px as f32, px.width_px as f32, px.height_px as f32);
            gl.uniform_2_f32(program.scale.as_ref(), logical.x / px.width_px.max(1) as f32, logical.y / px.height_px.max(1) as f32);
            let mut at = 0usize;
            for (location, width, count, _) in &program.uniforms {
                let n = width * count;
                let slice: Vec<f32> = (0..n).map(|i| data.get(at + i).copied().unwrap_or(0.0)).collect();
                at += n;
                match width {
                    1 => gl.uniform_1_f32_slice(location.as_ref(), &slice),
                    2 => gl.uniform_2_f32_slice(location.as_ref(), &slice),
                    3 => gl.uniform_3_f32_slice(location.as_ref(), &slice),
                    _ => gl.uniform_4_f32_slice(location.as_ref(), &slice),
                }
            }
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            gl.bind_vertex_array(None);
        }
    });
    painter.add(egui::PaintCallback { rect, callback: Arc::new(callback) });
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fills_write_their_uniforms_as_material_palette() {
        assert!(supported("perlin_gradient.frag"));
        let source = frag_source("perlin_gradient.frag").unwrap();
        let declared: usize = uniforms(source).iter().map(|(_, w, c)| w * c).sum::<usize>();
        let written = floats("perlin_gradient.frag", egui::vec2(100.0, 50.0), 0.0, &[], &[]).len();
        assert_eq!(declared, written);
        assert!(!supported("ripple.frag") || layouts()["ripple.frag"].children == false);
        assert!(supported_wrapper("ripple.frag"));
        let ripple = frag_source("ripple.frag").unwrap();
        assert_eq!(samplers(ripple), vec!["uTexture".to_string()]);
        let declared: usize = uniforms(ripple).iter().map(|(_, w, c)| w * c).sum::<usize>();
        assert_eq!(declared, floats("ripple.frag", egui::vec2(100.0, 50.0), 0.0, &[], &[]).len() + 1);
    }
}
