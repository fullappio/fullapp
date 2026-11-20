pub mod phone;
pub mod raster;
pub mod text;
use crate::{model::*, storage};
use anyhow::{Context, Result, ensure};
use glam::Vec2;
use image::{
    Rgba, RgbaImage,
    imageops::{self, FilterType},
};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    io::{Cursor, Write},
    path::Path,
    sync::Arc,
};
use text::{TextSpec, Typography};

#[derive(Default)]
pub struct Renderer {
    typography: Typography,
    images: HashMap<String, Arc<RgbaImage>>,
    phones: HashMap<String, phone::Phone>,
}
impl Renderer {
    pub fn image(&mut self, src: &str) -> Result<Arc<RgbaImage>> {
        let key = format!("{:x}", Sha256::digest(src.as_bytes()));
        if let Some(i) = self.images.get(&key) {
            return Ok(i.clone());
        }
        let bytes = storage::decode_url(src)?;
        let image = if src.starts_with("data:image/svg+xml") {
            svg(&bytes, 1024)?
        } else {
            storage::decode_image(&bytes)?.into_rgba8()
        };
        const CACHE_BYTES: usize = 128 * 1024 * 1024;
        let bytes = image.as_raw().len();
        let cached_bytes: usize = self.images.values().map(|i| i.as_raw().len()).sum();
        if self.images.len() >= 48 || cached_bytes.saturating_add(bytes) > CACHE_BYTES {
            self.images.clear()
        }
        let image = Arc::new(image);
        if bytes <= CACHE_BYTES {
            self.images.insert(key, image.clone());
        }
        Ok(image)
    }
    pub fn render(
        &mut self,
        p: &Project,
        index: usize,
        lang: &str,
        max_side: Option<u32>,
    ) -> Result<RgbaImage> {
        self.render_mode(p, index, lang, max_side, 50., true)
    }
    /// Neighboring previews and ZIP export follow the original secondary Canvas noise strength.
    pub fn render_secondary(
        &mut self,
        p: &Project,
        index: usize,
        lang: &str,
        max_side: Option<u32>,
    ) -> Result<RgbaImage> {
        self.render_mode(p, index, lang, max_side, 255., false)
    }
    fn render_mode(
        &mut self,
        p: &Project,
        index: usize,
        lang: &str,
        max_side: Option<u32>,
        noise_strength: f32,
        scale_noise: bool,
    ) -> Result<RgbaImage> {
        let screenshot = p.screenshots.get(index).context("No screenshot selected")?;
        let (ow, oh) = p.dimensions();
        let factor = max_side
            .map(|s| (s as f32 / ow.max(oh) as f32).min(1.))
            .unwrap_or(1.);
        let width = (ow as f32 * factor).round().max(1.) as u32;
        let height = (oh as f32 * factor).round().max(1.) as u32;
        let scale = width as f32 / ow as f32;
        let mut out = self.background(
            &screenshot.background,
            width,
            height,
            scale,
            noise_strength * if scale_noise { scale } else { 1. },
        )?;
        self.elements(
            &mut out,
            &screenshot.elements,
            "behind-screenshot",
            lang,
            scale,
        )?;
        let img = screenshot
            .asset(lang, &p.project_languages)
            .map(|a| self.image(&a.src))
            .transpose()?;
        if screenshot.screenshot.use_3d {
            let device = &screenshot.screenshot;
            let kind = if device.device_3d == "samsung" {
                "samsung"
            } else {
                "iphone"
            };
            if !self.phones.contains_key(kind) {
                self.phones
                    .insert(kind.into(), phone::Phone::load(kind == "samsung")?);
            }
            let phone = self.phones[kind].render(width, height, img.as_deref(), device, scale)?;
            raster::over(&mut out, &phone, 0, 0);
        } else if let Some(img) = &img {
            self.device(&mut out, img, &screenshot.screenshot, scale)?;
        }
        self.elements(
            &mut out,
            &screenshot.elements,
            "above-screenshot",
            lang,
            scale,
        )?;
        if let Some(img) = img {
            for popout in &screenshot.popouts {
                let x = (img.width() as f32 * popout.crop_x.clamp(0., 99.9) / 100.) as u32;
                let y = (img.height() as f32 * popout.crop_y.clamp(0., 99.9) / 100.) as u32;
                let w = ((img.width() as f32 * popout.crop_width.clamp(0.1, 100.) / 100.) as u32)
                    .max(1)
                    .min(img.width() - x);
                let h = ((img.height() as f32 * popout.crop_height.clamp(0.1, 100.) / 100.) as u32)
                    .max(1)
                    .min(img.height() - y);
                let crop = imageops::crop_imm(img.as_ref(), x, y, w, h).to_image();
                let dw = (width as f32 * popout.width / 100.).clamp(1., width as f32 * 4.) as u32;
                let dh = (dw as f32 * h as f32 / w as f32).clamp(1., height as f32 * 4.) as u32;
                let mut layer = imageops::resize(&crop, dw, dh, FilterType::Triangle);
                raster::rounded(&mut layer, popout.corner_radius * dw as f32 / 300.);
                let center = Vec2::new(
                    width as f32 * popout.x / 100.,
                    height as f32 * popout.y / 100.,
                );
                self.framed_layer(
                    &mut out,
                    &layer,
                    center,
                    popout.rotation,
                    0.,
                    popout.opacity,
                    &popout.shadow,
                    &popout.border,
                    popout.corner_radius * dw as f32 / 300.,
                    scale,
                );
            }
        }
        self.titles(&mut out, &screenshot.text, lang, scale);
        self.elements(&mut out, &screenshot.elements, "above-text", lang, scale)?;
        Ok(out)
    }
    fn background(
        &mut self,
        b: &Background,
        w: u32,
        h: u32,
        scale: f32,
        noise_strength: f32,
    ) -> Result<RgbaImage> {
        let mut out = RgbaImage::from_pixel(w, h, raster::color(&b.solid, 100.));
        if b.kind == "gradient" {
            let mut stops = b.gradient.stops.clone();
            stops.sort_by(|a, b| a.position.total_cmp(&b.position));
            if stops.is_empty() {
                stops.push(Stop::default())
            }
            let colors: Vec<_> = stops
                .iter()
                .map(|s| raster::color(&s.color, 100.))
                .collect();
            let angle = b.gradient.angle.to_radians();
            // Match Canvas.createLinearGradient endpoints, which scale X and Y
            // independently by output width and height in the original renderer.
            let d = Vec2::new(angle.cos() * w as f32, angle.sin() * h as f32);
            let denominator = (2. * d.length_squared()).max(1.);
            for (x, y, p) in out.enumerate_pixels_mut() {
                let t = (0.5
                    + Vec2::new(
                        x as f32 + 0.5 - w as f32 / 2.,
                        y as f32 + 0.5 - h as f32 / 2.,
                    )
                    .dot(d)
                        / denominator)
                    * 100.;
                let right = stops.partition_point(|s| s.position < t);
                if right == 0 {
                    *p = colors[0]
                } else if right == stops.len() {
                    *p = *colors.last().unwrap()
                } else {
                    let a = right - 1;
                    let f = ((t - stops[a].position)
                        / (stops[right].position - stops[a].position).max(0.001))
                    .clamp(0., 1.);
                    for c in 0..4 {
                        p[c] = (colors[a][c] as f32 * (1. - f) + colors[right][c] as f32 * f) as u8
                    }
                }
            }
        } else if b.kind == "image"
            && let Some(src) = &b.image_src
        {
            let img = self.image(src)?;
            let sized = match b.image_fit.as_str() {
                "stretch" => imageops::resize(img.as_ref(), w, h, FilterType::Triangle),
                "contain" => {
                    let f = (w as f32 / img.width() as f32).min(h as f32 / img.height() as f32);
                    imageops::resize(
                        img.as_ref(),
                        (img.width() as f32 * f).max(1.) as u32,
                        (img.height() as f32 * f).max(1.) as u32,
                        FilterType::Triangle,
                    )
                }
                _ => image::DynamicImage::ImageRgba8((*img).clone())
                    .resize_to_fill(w, h, FilterType::Triangle)
                    .into_rgba8(),
            };
            let sized = if b.image_blur > 0. {
                imageops::blur(&sized, (b.image_blur * scale).clamp(0.1, 100.))
            } else {
                sized
            };
            raster::over(
                &mut out,
                &sized,
                (w as i32 - sized.width() as i32) / 2,
                (h as i32 - sized.height() as i32) / 2,
            );
        }
        if b.kind == "image" && b.overlay_opacity > 0. {
            let col = raster::color(&b.overlay_color, b.overlay_opacity);
            for p in out.pixels_mut() {
                raster::blend(p, col)
            }
        }
        if b.noise {
            let mut rng = 0x9e3779b9u32;
            for p in out.pixels_mut() {
                rng ^= rng << 13;
                rng ^= rng >> 17;
                rng ^= rng << 5;
                let n = ((rng & 65535) as f32 / 65535. - 0.5) * b.noise_intensity.clamp(0., 100.)
                    / 100.
                    * noise_strength;
                for i in 0..3 {
                    p[i] = (p[i] as f32 + n).round().clamp(0., 255.) as u8
                }
            }
        }
        Ok(out)
    }
    fn device(
        &mut self,
        out: &mut RgbaImage,
        img: &RgbaImage,
        s: &Device,
        scale: f32,
    ) -> Result<()> {
        let f = (out.width() as f32 / img.width() as f32)
            .min(out.height() as f32 / img.height() as f32)
            * s.scale.clamp(1., 300.)
            / 100.;
        let w = (img.width() as f32 * f).clamp(1., 16384.) as u32;
        let h = (img.height() as f32 * f).clamp(1., 16384.) as u32;
        let mut layer = imageops::resize(img, w, h, FilterType::Triangle);
        let radius = s.corner_radius * w as f32 / 400.;
        raster::rounded(&mut layer, radius);
        let mx = (out.width() as f32 - w as f32).max(out.width() as f32 * 0.15);
        let my = (out.height() as f32 - h as f32).max(out.height() as f32 * 0.15);
        let center = Vec2::new(
            out.width() as f32 / 2. + (s.x / 100. - 0.5) * mx,
            out.height() as f32 / 2. + (s.y / 100. - 0.5) * my,
        );
        let border = Border {
            width: s.frame.width * w as f32 / 400. / scale,
            ..s.frame.clone()
        };
        self.framed_layer(
            out,
            &layer,
            center,
            s.rotation,
            s.perspective,
            100.,
            &s.shadow,
            &border,
            radius,
            scale,
        );
        Ok(())
    }
    #[allow(clippy::too_many_arguments)]
    fn framed_layer(
        &self,
        out: &mut RgbaImage,
        img: &RgbaImage,
        center: Vec2,
        angle: f32,
        tilt: f32,
        opacity: f32,
        s: &Shadow,
        b: &Border,
        radius: f32,
        scale: f32,
    ) {
        let border = if b.enabled {
            (b.width * scale).clamp(0., 512.) as u32
        } else {
            0
        };
        let pad = border
            + if s.enabled {
                (s.blur * scale * 2.).clamp(0., 512.) as u32
            } else {
                0
            };
        let mut frame = RgbaImage::new(img.width() + 2 * pad, img.height() + 2 * pad);
        if border > 0 {
            let mut rim = RgbaImage::from_pixel(
                img.width() + 2 * border,
                img.height() + 2 * border,
                raster::color(&b.color, b.opacity),
            );
            raster::rounded(&mut rim, radius + border as f32);
            raster::over(
                &mut frame,
                &rim,
                (pad - border) as i32,
                (pad - border) as i32,
            )
        }
        raster::over(&mut frame, img, pad as i32, pad as i32);
        let size = Vec2::new(frame.width() as f32, frame.height() as f32);
        if s.enabled {
            let shadow = shadow(&frame, s, scale);
            raster::layer(
                out,
                &shadow,
                center + Vec2::new(s.x, s.y) * scale,
                size,
                angle,
                tilt,
                opacity,
            );
        }
        raster::layer(out, &frame, center, size, angle, tilt, opacity);
    }
    fn titles(&mut self, out: &mut RgbaImage, t: &Text, lang: &str, scale: f32) {
        let l = t.layout(lang);
        let width = (out.width() as f32 * 0.84).max(1.) as u32;
        let head = localized(&t.headlines, lang);
        let sub = localized(&t.subheadlines, lang);
        let headline = if t.headline_enabled && !head.is_empty() {
            Some(self.typography.render(&TextSpec {
                text: head,
                family: &t.headline_font,
                size: l.headline_size * scale,
                weight: &t.headline_weight,
                italic: t.headline_italic,
                color: raster::color(&t.headline_color, 100.),
                width,
                line_height: l.line_height / 100.,
                underline: t.headline_underline,
                strike: t.headline_strikethrough,
            }))
        } else {
            None
        };
        let subline = if t.subheadline_enabled && !sub.is_empty() {
            Some(self.typography.render(&TextSpec {
                text: sub,
                family: &t.subheadline_font,
                size: l.subheadline_size * scale,
                weight: &t.subheadline_weight,
                italic: t.subheadline_italic,
                color: raster::color(&t.subheadline_color, t.subheadline_opacity),
                width,
                line_height: 1.4,
                underline: t.subheadline_underline,
                strike: t.subheadline_strikethrough,
            }))
        } else {
            None
        };
        let offset = (out.height() as f32 * l.offset_y / 100.) as i32;
        let headline_height = headline.as_ref().map_or(0, |i| i.height() as i32);
        let x = (out.width() as i32 - width as i32) / 2;
        let y = if l.position == "bottom" {
            out.height() as i32 - offset - headline_height
        } else {
            offset
        };
        if let Some(img) = headline {
            raster::over(out, &img, x, y);
        }
        if let Some(img) = subline {
            raster::over(out, &img, x, y + headline_height);
        }
    }

    fn elements(
        &mut self,
        out: &mut RgbaImage,
        elements: &[Element],
        layer: &str,
        lang: &str,
        scale: f32,
    ) -> Result<()> {
        for e in elements.iter().filter(|e| e.layer == layer) {
            let width = (out.width() as f32 * e.width / 100.).clamp(1., 8192.) as u32;
            let center = Vec2::new(
                out.width() as f32 * e.x / 100.,
                out.height() as f32 * e.y / 100.,
            );
            let image = match e.kind.as_str() {
                "graphic" => {
                    let Some(src) = &e.src else { continue };
                    let img = self.image(src)?;
                    let h = (width as f32 * img.height() as f32 / img.width() as f32)
                        .clamp(1., 16384.) as u32;
                    imageops::resize(img.as_ref(), width, h, FilterType::Triangle)
                }
                "icon" => {
                    let Some(src) = &e.src else { continue };
                    let bytes = storage::decode_url(src)?;
                    let svg = String::from_utf8(bytes)?
                        .replace("currentColor", &normalized_color(&e.icon_color))
                        .replace(
                            "stroke-width=\"2\"",
                            &format!("stroke-width=\"{}\"", e.icon_stroke_width.clamp(0.5, 8.)),
                        );
                    svg_image(&svg, width, width)?
                }
                "emoji" => self.typography.render(&TextSpec {
                    text: &e.emoji,
                    family: "\"Apple Color Emoji\", \"Segoe UI Emoji\", \"Noto Color Emoji\", sans-serif",
                    size: width as f32 * 0.85,
                    weight: "400",
                    italic: false,
                    color: raster::color("#ffffff", 100.),
                    width,
                    line_height: 1.2,
                    underline: false,
                    strike: false,
                }),
                _ => {
                    let text = if e.texts.is_empty() {
                        &e.text
                    } else {
                        localized(&e.texts, lang)
                    };
                    let spec = TextSpec {
                        text,
                        family: &e.font,
                        size: e.font_size * scale,
                        weight: &e.font_weight,
                        italic: e.italic,
                        color: raster::color(&e.font_color, 100.),
                        width,
                        line_height: 1.05,
                        underline: false,
                        strike: false,
                    };
                    let metrics = self.typography.measure(&spec);
                    let img = self.typography.render(&spec);
                    if e.frame != "none" {
                        self.decorate(&img, e, scale, metrics)?
                    } else {
                        img
                    }
                }
            };
            let size = Vec2::new(image.width() as f32, image.height() as f32);
            if e.kind == "icon" && e.icon_shadow.enabled {
                let sh = shadow(&image, &e.icon_shadow, scale);
                raster::layer(
                    out,
                    &sh,
                    center + Vec2::new(e.icon_shadow.x, e.icon_shadow.y) * scale,
                    size,
                    e.rotation,
                    0.,
                    e.opacity,
                )
            }
            raster::layer(out, &image, center, size, e.rotation, 0., e.opacity);
        }
        Ok(())
    }
    fn decorate(
        &mut self,
        img: &RgbaImage,
        e: &Element,
        scale: f32,
        metrics: (f32, usize),
    ) -> Result<RgbaImage> {
        let frame_scale = e.frame_scale / 100.;
        let font_size = e.font_size * scale;
        let padding = font_size * 0.4 * frame_scale;
        let frame_w = metrics.0 + padding * 2.;
        let text_h = (metrics.1.saturating_sub(1) as f32) * font_size * 1.05 + font_size;
        let frame_h = text_h + padding * 2.;
        let stroke = (font_size * 0.04).max(2. * scale) * frame_scale;
        let col = normalized_color(&e.frame_color);
        let is_laurel = e.frame.starts_with("laurel-");
        let detailed = e.frame.contains("detailed");
        let bytes: &[u8] = if detailed {
            include_bytes!("../../assets/decorations/laurel-detailed-left.svg")
        } else {
            include_bytes!("../../assets/decorations/laurel-simple-left.svg")
        };
        let branch = if is_laurel {
            Some(svg(
                bytes,
                (frame_h * 1.1 * frame_scale).ceil().max(1.) as u32,
            )?)
        } else {
            None
        };
        let branch_h = branch.as_ref().map_or(0., |i| i.height() as f32);
        let branch_w = branch.as_ref().map_or(0., |i| i.width() as f32);
        let radius = frame_w.max(frame_h) / 2. + padding * 0.5;
        let (fw, fh) = if is_laurel {
            (
                frame_w + branch_w * 2. + 4. * frame_scale,
                branch_h.max(frame_h + font_size * frame_scale),
            )
        } else if e.frame == "badge-circle" {
            (radius * 2., radius * 2.)
        } else {
            (frame_w + padding, frame_h + padding * 1.5)
        };
        let w = fw.max(img.width() as f32).ceil() as u32 + 4;
        let h = fh.max(img.height() as f32).ceil() as u32 + 4;
        let (cx, cy) = (w as f32 / 2., h as f32 / 2.);
        let shape = if e.frame == "badge-circle" {
            format!(
                "<circle cx='{cx}' cy='{cy}' r='{radius}' fill='none' stroke='{col}' stroke-width='{stroke}'/>"
            )
        } else if e.frame == "badge-ribbon" {
            let (sw, sh) = (frame_w + padding, frame_h + padding * 1.5);
            format!(
                "<path d='M{} {} H{} V{} L{} {} L{} {} Z' fill='none' stroke='{col}' stroke-width='{stroke}'/>",
                cx - sw / 2.,
                cy - sh / 2.,
                cx + sw / 2.,
                cy + sh / 2. - padding,
                cx,
                cy + sh / 2.,
                cx - sw / 2.,
                cy + sh / 2. - padding
            )
        } else {
            String::new()
        };
        let mut out = svg_image(
            &format!(
                "<svg xmlns='http://www.w3.org/2000/svg' width='{w}' height='{h}'>{shape}</svg>"
            ),
            w,
            h,
        )?;
        if let Some(mut branch) = branch {
            let c = raster::color(&col, 100.);
            for p in branch.pixels_mut() {
                p[0] = c[0];
                p[1] = c[1];
                p[2] = c[2];
            }
            let left = cx - frame_w / 2. - branch_w - 2. * frame_scale;
            let top = cy - branch_h / 2.;
            raster::over(&mut out, &branch, left as i32, top as i32);
            raster::over(
                &mut out,
                &imageops::flip_horizontal(&branch),
                (cx + frame_w / 2. + 2. * frame_scale) as i32,
                top as i32,
            );
            if e.frame.ends_with("-star") {
                let star_y = cy - frame_h / 2. - font_size * 0.2 * frame_scale;
                let size = font_size * 0.3 * frame_scale;
                let mut path = String::new();
                for i in 0..10 {
                    let a = i as f32 * std::f32::consts::PI / 5. - std::f32::consts::FRAC_PI_2;
                    let r = if i % 2 == 0 { size } else { size * 0.4 };
                    path.push_str(&format!(
                        "{}{} {} ",
                        if i == 0 { "M" } else { "L" },
                        cx + a.cos() * r,
                        star_y + a.sin() * r
                    ));
                }
                let star = svg_image(
                    &format!(
                        "<svg xmlns='http://www.w3.org/2000/svg' width='{w}' height='{h}'><path d='{path}Z' fill='{col}'/></svg>"
                    ),
                    w,
                    h,
                )?;
                raster::over(&mut out, &star, 0, 0);
            }
        }
        raster::over(
            &mut out,
            img,
            (w as i32 - img.width() as i32) / 2,
            (h as i32 - img.height() as i32) / 2,
        );
        Ok(out)
    }
    pub fn element_thumbnail(&mut self, element: &Element, lang: &str) -> Result<RgbaImage> {
        let mut e = element.clone();
        e.x = 50.;
        e.y = 50.;
        e.width = 90.;
        e.rotation = 0.;
        e.opacity = 100.;
        e.frame = "none".into();
        e.icon_shadow.enabled = false;
        e.font_size = 20.;
        let layer = e.layer.clone();
        let mut out = RgbaImage::new(56, 56);
        self.elements(&mut out, &[e], &layer, lang, 1.)?;
        Ok(out)
    }
}
fn normalized_color(c: &str) -> String {
    let c = raster::color(c, 100.);
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}
pub fn svg(bytes: &[u8], max_side: u32) -> Result<RgbaImage> {
    let tree = resvg::usvg::Tree::from_data(bytes, &resvg::usvg::Options::default())?;
    let size = tree.size();
    let scale = max_side as f32 / size.width().max(size.height());
    svg_image_tree(
        &tree,
        (size.width() * scale).max(1.) as u32,
        (size.height() * scale).max(1.) as u32,
    )
}
fn svg_image(text: &str, w: u32, h: u32) -> Result<RgbaImage> {
    let tree = resvg::usvg::Tree::from_str(text, &resvg::usvg::Options::default())?;
    svg_image_tree(&tree, w, h)
}
fn svg_image_tree(tree: &resvg::usvg::Tree, w: u32, h: u32) -> Result<RgbaImage> {
    let mut pixmap = resvg::tiny_skia::Pixmap::new(w, h).context("SVG is too large")?;
    resvg::render(
        tree,
        resvg::tiny_skia::Transform::from_scale(
            w as f32 / tree.size().width(),
            h as f32 / tree.size().height(),
        ),
        &mut pixmap.as_mut(),
    );
    let mut out = RgbaImage::new(w, h);
    for (p, c) in out.pixels_mut().zip(pixmap.pixels()) {
        let c = c.demultiply();
        *p = Rgba([c.red(), c.green(), c.blue(), c.alpha()])
    }
    Ok(out)
}
fn shadow(image: &RgbaImage, s: &Shadow, scale: f32) -> RgbaImage {
    let tint = raster::color(&s.color, s.opacity);
    let mut sh = RgbaImage::new(image.width(), image.height());
    for (p, src) in sh.pixels_mut().zip(image.pixels()) {
        *p = Rgba([
            tint[0],
            tint[1],
            tint[2],
            (src[3] as f32 * tint[3] as f32 / 255.) as u8,
        ])
    }
    if s.blur > 0. {
        imageops::blur(&sh, (s.blur * scale / 2.).clamp(0.1, 100.))
    } else {
        sh
    }
}
pub fn png_bytes(image: &RgbaImage) -> Result<Vec<u8>> {
    let mut png = Cursor::new(Vec::new());
    image.write_to(&mut png, image::ImageFormat::Png)?;
    Ok(png.into_inner())
}
pub fn export_png(project: &Project, path: &Path) -> Result<()> {
    let image = Renderer::default().render(
        project,
        project.selected_index,
        &project.current_language,
        None,
    )?;
    Ok(storage::atomic_write(path, &png_bytes(&image)?)?)
}
pub fn export_zip(
    project: &Project,
    path: &Path,
    language: Option<&str>,
    mut progress: impl FnMut(f32),
) -> Result<()> {
    ensure!(
        !project.screenshots.is_empty(),
        "Add screenshots before exporting"
    );
    if let Some(lang) = language {
        ensure!(
            project.project_languages.iter().any(|l| l == lang),
            "Unknown project language"
        )
    }
    let langs: Vec<&str> = language.map(|l| vec![l]).unwrap_or_else(|| {
        project
            .project_languages
            .iter()
            .map(String::as_str)
            .collect()
    });
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    std::fs::create_dir_all(parent)?;
    let mut file = tempfile::NamedTempFile::new_in(parent)?;
    {
        let mut zip = zip::ZipWriter::new(file.as_file_mut());
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        let mut renderer = Renderer::default();
        let total = langs.len() * project.screenshots.len();
        let mut done = 0;
        for lang in langs {
            ensure!(valid_language(lang), "Invalid language code");
            for (i, s) in project.screenshots.iter().enumerate() {
                let img = renderer.render_secondary(project, i, lang, None)?;
                zip.start_file(
                    format!(
                        "{}/{:02}_{}.png",
                        storage::safe_name(lang),
                        i + 1,
                        storage::safe_name(&s.name)
                    ),
                    options,
                )?;
                zip.write_all(&png_bytes(&img)?)?;
                done += 1;
                progress(done as f32 / total as f32)
            }
        }
        zip.finish()?;
    }
    file.as_file().sync_all()?;
    file.persist(path).map_err(|e| e.error)?;
    Ok(())
}

/// Aspect-preserving thumbnails, matching object-fit rather than stretching.
pub fn thumbnail(image: &image::RgbaImage, max_w: u32, max_h: u32) -> image::RgbaImage {
    let factor = (max_w as f32 / image.width() as f32)
        .min(max_h as f32 / image.height() as f32)
        .min(1.);
    image::imageops::thumbnail(
        image,
        (image.width() as f32 * factor).round().max(1.) as u32,
        (image.height() as f32 * factor).round().max(1.) as u32,
    )
}
