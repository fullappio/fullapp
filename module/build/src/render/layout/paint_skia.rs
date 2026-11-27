//! The display list's layers drawn by Skia (conception § 3.7, "a Skia backend into a texture"): a transform, a rounded
//! or oval clip, an opacity layer, a shader mask, a blur or a colour filter, with what is inside, painted the way
//! Flutter's engine paints them (`TransformLayer` with its perspective, `ClipRRectLayer` anti-aliased, `OpacityLayer` =
//! `saveLayer` with an alpha, `ShaderMaskLayer`, `ImageFilterLayer` and `ColorFilterLayer` = `saveLayer` with the filter,
//! `BoxDecoration`'s shadows blurred by sigma, the text by `ui.Paragraph.paint`, an icon's glyph as `Icon`'s
//! `RichText`, a picture as `paintImage` in its `ClipRRect`), into an egui texture laid on the screen's pixels.
//! Textures are kept by what was drawn (ops, zoom, sub-pixel position) and dropped after 120 frames unused, like the
//! text's.

use super::geom::Rect;
use super::paint::{is_pop, is_push, Op};
use super::text::TextLines;
use super::tree::{apply3, concat3, to3, BoxShadow, GradientKind, MaskBlend, ShaderGradient};
use crate::render::text_engine::skia::SkiaLines;
use skia_safe::textlayout::{FontCollection, TypefaceFontProvider};
use skia_safe::{
    AlphaType, BlendMode, BlurStyle, ClipOp, Color, ColorType, ImageInfo, MaskFilter, Matrix, Paint, Point, RRect, Shader, TileMode, Vector,
};
use std::cell::RefCell;
use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

/// A layer's pictures by source: their decoded pixels (unpremultiplied RGBA, at most 2048 px a side) and their own
/// size (`media::pixels`).
pub type Pictures = HashMap<String, (Arc<image::RgbaImage>, [usize; 2])>;

/// The textures egui's triangles in a layer sample (`Op::Meshes`): its font atlas, a picture's, registered pixels.
pub type Textures = HashMap<egui::TextureId, skia_safe::Image>;

/// The largest layer (pixels); a larger one is cut to the visible part of the screen.
const LAYER_LIMIT: f64 = (16 << 20) as f64;

/// Whether Skia draws every op of the layer (a widget's own painting, the editor's hints and the overflow band are
/// egui's, and so are a picture not decoded yet and the letter of a `custom:` icon whose font isn't loaded).
pub fn drawable(ops: &[Op], pictures: &Pictures, textures: &Textures) -> bool {
    ops.iter().all(|op| match op {
        Op::Meshes(m) => m.meshes.iter().all(|mesh| textures.contains_key(&mesh.texture_id)),
        Op::Shadow { .. } | Op::Fill { .. } | Op::Gradient { .. } | Op::Border { .. } | Op::Path { .. } => true,
        Op::Text { lines, .. } => lines.as_any().downcast_ref::<SkiaLines>().is_some(),
        Op::Glyph { icon, .. } => crate::editor::property::icon_picker::glyph_font(icon).is_some(),
        Op::Image { source, .. } => pictures.contains_key(source),
        op => is_push(op) || is_pop(op),
    })
}

/// `Shadow.convertRadiusToSigma`.
fn sigma(radius: f64) -> f64 {
    if radius > 0.0 { radius * 0.57735 + 0.5 } else { 0.0 }
}

fn union(a: Option<Rect>, b: Rect) -> Option<Rect> {
    Some(match a {
        None => b,
        Some(a) => {
            let (x0, y0) = (a.x.min(b.x), a.y.min(b.y));
            Rect::new(x0, y0, a.right().max(b.right()) - x0, a.bottom().max(b.bottom()) - y0)
        }
    })
}

fn intersect(a: Rect, b: Rect) -> Rect {
    let (x0, y0) = (a.x.max(b.x), a.y.max(b.y));
    Rect::new(x0, y0, (a.right().min(b.right()) - x0).max(0.0), (a.bottom().min(b.bottom()) - y0).max(0.0))
}

/// The bounding box of `r` moved by `m` (row-major 3 × 3).
fn moved(m: [f64; 9], r: Rect) -> Rect {
    let pts = [(r.x, r.y), (r.right(), r.y), (r.x, r.bottom()), (r.right(), r.bottom())].map(|(x, y)| apply3(m, super::geom::Offset::new(x, y)));
    let (x0, y0) = pts.iter().fold((f64::INFINITY, f64::INFINITY), |a, p| (a.0.min(p.x), a.1.min(p.y)));
    let (x1, y1) = pts.iter().fold((f64::NEG_INFINITY, f64::NEG_INFINITY), |a, p| (a.0.max(p.x), a.1.max(p.y)));
    Rect::new(x0, y0, x1 - x0, y1 - y0)
}

/// Where the ops may paint, in the root's dp (a blur spreads what is inside it by 3 σ).
fn bounds(ops: &[Op]) -> Option<Rect> {
    const IDENTITY: [f64; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    let mut out = None;
    let mut m = IDENTITY;
    let mut clip: Option<Rect> = None;
    let mut grow = 0.0;
    let mut stack: Vec<([f64; 9], Option<Rect>, f64)> = Vec::new();
    for op in ops {
        let r = match op {
            Op::Shadow { rect, shadow, .. } => {
                let grow = shadow.spread_radius + 3.0 * sigma(shadow.blur_radius) + 1.0;
                Some(Rect::new(rect.x + shadow.dx - grow, rect.y + shadow.dy - grow, rect.w + 2.0 * grow, rect.h + 2.0 * grow))
            }
            Op::Fill { rect, .. } | Op::Gradient { rect, .. } | Op::Border { rect, .. } | Op::Image { rect, .. } => Some(*rect),
            // A glyph may stand out of its em square (a wide Font Awesome icon, an overhang).
            Op::Glyph { rect, size, .. } => {
                let (w, h) = (rect.w.max(2.0 * size), rect.h.max(2.0 * size));
                Some(Rect::new(rect.x + rect.w / 2.0 - w / 2.0, rect.y + rect.h / 2.0 - h / 2.0, w, h))
            }
            Op::Path { path, paint } => path.bounds().map(|r| {
                let g = paint.outset();
                Rect::new(r.x - g, r.y - g, r.w + 2.0 * g, r.h + 2.0 * g)
            }),
            Op::Text { origin, lines } => lines
                .as_any()
                .downcast_ref::<SkiaLines>()
                .and_then(|l| l.paint_bounds())
                .map(|[x, y, w, h]| Rect::new(origin.x + x, origin.y + y, w, h)),
            Op::ClipPush(rect) | Op::ClipRRect { rect, .. } => {
                stack.push((m, clip, grow));
                // What it keeps is still spread by the blurs around it.
                let c = moved(m, Rect::new(rect.x - grow, rect.y - grow, rect.w + 2.0 * grow, rect.h + 2.0 * grow));
                clip = Some(clip.map_or(c, |k| intersect(k, c)));
                None
            }
            Op::OpacityPush(_) | Op::ShaderMaskPush { .. } | Op::ColorMatrixPush(_) => {
                stack.push((m, clip, grow));
                None
            }
            Op::BlurPush { sigma_x, sigma_y } => {
                stack.push((m, clip, grow));
                grow += 3.0 * sigma_x.max(*sigma_y);
                None
            }
            // A backdrop filter paints everywhere its clip lets it (what is behind, blurred).
            Op::BackdropPush { .. } => {
                stack.push((m, clip, grow));
                Some(Rect::new(-1e6, -1e6, 2e6, 2e6))
            }
            Op::Meshes(meshes) => meshes.bounds(),
            Op::TransformPush(t) => {
                stack.push((m, clip, grow));
                m = concat3(m, to3(*t));
                None
            }
            Op::PerspectivePush(t) => {
                stack.push((m, clip, grow));
                m = concat3(m, *t);
                None
            }
            op if is_pop(op) => {
                if let Some((sm, sc, sg)) = stack.pop() {
                    m = sm;
                    clip = sc;
                    grow = sg;
                }
                None
            }
            _ => None,
        };
        if let Some(r) = r {
            let r = Rect::new(r.x - grow, r.y - grow, r.w + 2.0 * grow, r.h + 2.0 * grow);
            let r = moved(m, r);
            let r = clip.map_or(r, |c| intersect(c, r));
            if r.w > 0.0 && r.h > 0.0 {
                out = union(out, r);
            }
        }
    }
    out
}

fn hash_f(h: &mut DefaultHasher, v: f64) {
    v.to_bits().hash(h);
}

fn hash_rect(h: &mut DefaultHasher, r: &Rect) {
    for v in [r.x, r.y, r.w, r.h] {
        hash_f(h, v);
    }
}

fn hash_gradient(h: &mut DefaultHasher, g: &ShaderGradient) {
    match g.kind {
        GradientKind::Linear { begin, end } => (0u8, begin.x.to_bits(), begin.y.to_bits(), end.x.to_bits(), end.y.to_bits()).hash(h),
        GradientKind::Radial { center, radius } => (1u8, center.x.to_bits(), center.y.to_bits(), radius.to_bits()).hash(h),
    }
    g.colors.hash(h);
    g.stops.as_ref().map(|s| s.iter().map(|v| v.to_bits()).collect::<Vec<_>>()).hash(h);
    g.transform.map(|t| (t.ratio.to_bits(), t.angle.to_bits(), t.scale.to_bits())).hash(h);
}

/// A fingerprint of what the ops draw (a paragraph and a picture's pixels by their address: the cache keeps them
/// alive).
fn fingerprint(ops: &[Op], pictures: &Pictures, textures: &Textures, h: &mut DefaultHasher) {
    for op in ops {
        std::mem::discriminant(op).hash(h);
        match op {
            Op::Shadow { rect, radius, circle, shadow } => {
                hash_rect(h, rect);
                radius.map(f64::to_bits).hash(h);
                circle.hash(h);
                let BoxShadow { color, dx, dy, blur_radius, spread_radius } = *shadow;
                (color, dx.to_bits(), dy.to_bits(), blur_radius.to_bits(), spread_radius.to_bits()).hash(h);
            }
            Op::Fill { rect, radius, circle, color } => {
                hash_rect(h, rect);
                radius.map(f64::to_bits).hash(h);
                (circle, color).hash(h);
            }
            Op::Gradient { rect, radius, colors } => {
                hash_rect(h, rect);
                radius.map(f64::to_bits).hash(h);
                colors.hash(h);
            }
            Op::Border { rect, radius, circle, border } => {
                hash_rect(h, rect);
                radius.map(f64::to_bits).hash(h);
                circle.hash(h);
                for s in [border.left, border.top, border.right, border.bottom] {
                    (s.width.to_bits(), s.color, s.stroke_align.to_bits()).hash(h);
                }
            }
            Op::Text { origin, lines } => {
                (origin.x.to_bits(), origin.y.to_bits(), Arc::as_ptr(lines) as *const () as usize).hash(h);
            }
            Op::Path { path, paint } => {
                format!("{path:?}{paint:?}").hash(h);
            }
            Op::Glyph { rect, icon, size, color } => {
                hash_rect(h, rect);
                (icon, size.to_bits(), color).hash(h);
            }
            Op::Image { rect, source, fit, radius } => {
                hash_rect(h, rect);
                (source, std::mem::discriminant(fit), radius.to_bits()).hash(h);
                pictures.get(source).map(|(_, size)| size).hash(h);
            }
            Op::ClipPush(rect) => hash_rect(h, rect),
            Op::ClipRRect { rect, radius, oval } => {
                hash_rect(h, rect);
                radius.map(f64::to_bits).hash(h);
                oval.hash(h);
            }
            Op::OpacityPush(o) => hash_f(h, *o),
            Op::TransformPush(m) => m.map(f64::to_bits).hash(h),
            Op::PerspectivePush(m) => m.map(f64::to_bits).hash(h),
            Op::ShaderMaskPush { rect, gradient, blend } => {
                hash_rect(h, rect);
                hash_gradient(h, gradient);
                blend.hash(h);
            }
            Op::BlurPush { sigma_x, sigma_y } | Op::BackdropPush { sigma_x, sigma_y } => (sigma_x.to_bits(), sigma_y.to_bits()).hash(h),
            Op::Meshes(m) => {
                m.hash.hash(h);
                for mesh in &m.meshes {
                    (format!("{:?}", mesh.texture_id), textures.contains_key(&mesh.texture_id)).hash(h);
                }
            }
            Op::ColorMatrixPush(m) => m.map(f64::to_bits).hash(h),
            _ => {}
        }
    }
}

fn sk_rect(r: &Rect) -> skia_safe::Rect {
    skia_safe::Rect::from_xywh(r.x as f32, r.y as f32, r.w as f32, r.h as f32)
}

fn rrect(r: &Rect, radius: [f64; 4]) -> RRect {
    let v = |k: usize| Vector::new(radius[k] as f32, radius[k] as f32);
    RRect::new_rect_radii(sk_rect(r), &[v(0), v(1), v(2), v(3)])
}

fn color_paint(c: u32) -> Paint {
    let mut p = Paint::default();
    p.set_anti_alias(true);
    p.set_color(Color::new(c));
    p
}

/// `_BoxDecorationPainter._paintBox`: a circle in the shortest side, else the rounded rectangle.
fn draw_box(canvas: &skia_safe::Canvas, r: &Rect, radius: [f64; 4], circle: bool, paint: &Paint) {
    if circle {
        let c = Point::new((r.x + r.w / 2.0) as f32, (r.y + r.h / 2.0) as f32);
        canvas.draw_circle(c, (r.w.min(r.h) / 2.0) as f32, paint);
    } else if radius.iter().all(|v| *v == 0.0) {
        canvas.draw_rect(sk_rect(r), paint);
    } else {
        canvas.draw_rrect(rrect(r, radius), paint);
    }
}

/// `Alignment.withinRect`.
fn within(a: super::geom::Alignment, r: &Rect) -> Point {
    Point::new((r.x + (a.x + 1.0) / 2.0 * r.w) as f32, (r.y + (a.y + 1.0) / 2.0 * r.h) as f32)
}

/// `LinearGradient.createShader(rect)` / `RadialGradient.createShader(rect)` (clamped, stops even when unset), its
/// `transform` (made for the box at the origin) as the shader's local matrix, moved to the box.
pub(super) fn shader(g: &ShaderGradient, r: &Rect) -> Option<Shader> {
    let colors: Vec<Color> = g.colors.iter().map(|c| Color::new(*c)).collect();
    let stops: Option<Vec<f32>> = g.stops.as_ref().map(|s| s.iter().map(|v| *v as f32).collect());
    let local = g.transform.map(|sweep| {
        let t = concat3([1.0, 0.0, r.x, 0.0, 1.0, r.y, 0.0, 0.0, 1.0], concat3(to3(sweep.matrix(r.w, r.h)), [1.0, 0.0, -r.x, 0.0, 1.0, -r.y, 0.0, 0.0, 1.0]));
        sk_matrix(t)
    });
    match g.kind {
        GradientKind::Linear { begin, end } => {
            Shader::linear_gradient((within(begin, r), within(end, r)), colors.as_slice(), stops.as_deref(), TileMode::Clamp, None, local.as_ref())
        }
        GradientKind::Radial { center, radius } => Shader::radial_gradient(
            within(center, r),
            (radius * r.w.min(r.h)) as f32,
            colors.as_slice(),
            stops.as_deref(),
            TileMode::Clamp,
            None,
            local.as_ref(),
        ),
    }
}

/// A row-major 3 × 3 matrix as Skia's.
fn sk_matrix(m: [f64; 9]) -> Matrix {
    let m = m.map(|v| v as f32);
    Matrix::new_all(m[0], m[1], m[2], m[3], m[4], m[5], m[6], m[7], m[8])
}

/// `ui.Path` as Skia's.
fn sk_path(path: &super::sketch::Path) -> skia_safe::Path {
    use super::sketch::Seg;
    let pt = |o: &super::geom::Offset| Point::new(o.x as f32, o.y as f32);
    let mut b = skia_safe::PathBuilder::new_with_fill_type(if path.even_odd { skia_safe::PathFillType::EvenOdd } else { skia_safe::PathFillType::Winding });
    for s in &path.segs {
        match s {
            Seg::MoveTo(p) => {
                b.move_to(pt(p));
            }
            Seg::LineTo(p) => {
                b.line_to(pt(p));
            }
            Seg::QuadTo(a, p) => {
                b.quad_to(pt(a), pt(p));
            }
            Seg::CubicTo(a, c, p) => {
                b.cubic_to(pt(a), pt(c), pt(p));
            }
            Seg::ArcTo { oval, start, sweep, force_move } => {
                b.arc_to(sk_rect(oval), start.to_degrees() as f32, sweep.to_degrees() as f32, *force_move);
            }
            Seg::AddArc { oval, start, sweep } => {
                b.add_arc(sk_rect(oval), start.to_degrees() as f32, sweep.to_degrees() as f32);
            }
            Seg::AddRect(r) => {
                b.add_rect(sk_rect(r), None, None);
            }
            Seg::AddRRect(r, radius) => {
                b.add_rrect(rrect(r, *radius), None, None);
            }
            Seg::AddOval(r) => {
                b.add_oval(sk_rect(r), None, None);
            }
            Seg::Close => {
                b.close();
            }
        }
    }
    b.detach()
}

/// `ui.Paint` as Skia's.
fn sk_paint(paint: &super::sketch::SketchPaint) -> Paint {
    use super::sketch::{Cap, Join};
    let mut p = color_paint(paint.color);
    p.set_anti_alias(paint.anti_alias);
    if let Some(s) = paint.stroke {
        p.set_style(skia_safe::paint::Style::Stroke);
        p.set_stroke_width(s.width as f32);
        p.set_stroke_cap(match s.cap {
            Cap::Butt => skia_safe::paint::Cap::Butt,
            Cap::Round => skia_safe::paint::Cap::Round,
            Cap::Square => skia_safe::paint::Cap::Square,
        });
        p.set_stroke_join(match s.join {
            Join::Miter => skia_safe::paint::Join::Miter,
            Join::Round => skia_safe::paint::Join::Round,
            Join::Bevel => skia_safe::paint::Join::Bevel,
        });
    }
    if let Some((g, r)) = &paint.shader {
        p.set_shader(shader(g, r));
    }
    if let Some(d) = &paint.dash {
        let intervals: Vec<f32> = d.iter().map(|v| *v as f32).collect();
        p.set_path_effect(skia_safe::PathEffect::dash(&intervals, 0.0));
    }
    p
}

/// The typefaces of the icon fonts (by family and file) in the collection their glyphs are shaped with.
struct IconFonts {
    provider: TypefaceFontProvider,
    collection: FontCollection,
    families: Vec<(String, usize)>,
}

thread_local! {
    static ICON_FONTS: RefCell<Option<IconFonts>> = const { RefCell::new(None) };
    /// The pictures as Skia images, by their pixels' address (kept alive here), the most recently used last.
    static IMAGES: RefCell<Vec<(Arc<image::RgbaImage>, skia_safe::Image)>> = const { RefCell::new(Vec::new()) };
}

/// `Icon`'s glyph (widgets/icon.dart): a `RichText` of the code point in the icon's font at `fontSize: size`,
/// `height: 1.0`, `TextLeadingDistribution.even` (SkParagraph, with the settings Flutter imposes: hinting off, no
/// rounding hack), at most `size` wide, centred in the icon's `SizedBox(size, size)` (`rect`'s centre).
fn draw_glyph(canvas: &skia_safe::Canvas, rect: &Rect, icon: &str, size: f64, color: u32) {
    use skia_safe::textlayout::{ParagraphBuilder, ParagraphStyle, TextStyle};
    let Some((family, bytes)) = crate::editor::property::icon_picker::glyph_font(icon) else { return };
    let ch = crate::editor::property::icon_picker::glyph(icon);
    let Some(collection) = ICON_FONTS.with(|f| {
        let mut f = f.borrow_mut();
        let fonts = f.get_or_insert_with(|| {
            let provider = TypefaceFontProvider::new();
            let mut collection = FontCollection::new();
            collection.set_asset_font_manager(skia_safe::FontMgr::from(provider.clone()));
            collection.disable_font_fallback();
            IconFonts { provider, collection, families: Vec::new() }
        });
        let key = (family.clone(), bytes.as_ptr() as usize);
        if !fonts.families.contains(&key) {
            let tf = skia_safe::FontMgr::new().new_from_data(bytes, None)?;
            fonts.provider.register_typeface(tf, Some(family.as_str()));
            fonts.collection.clear_caches();
            fonts.families.retain(|(f, _)| *f != family);
            fonts.families.push(key);
        }
        Some(fonts.collection.clone())
    }) else {
        return;
    };
    let mut ts = TextStyle::new();
    ts.set_color(Color::new(color));
    ts.set_font_size(size as f32);
    ts.set_font_families(&[family.as_str()]);
    ts.set_font_style(skia_safe::FontStyle::normal());
    ts.set_height(1.0);
    ts.set_height_override(true);
    ts.set_half_leading(true);
    let mut style = ParagraphStyle::new();
    style.set_text_style(&ts);
    style.turn_hinting_off();
    style.set_apply_rounding_hack(false);
    let mut b = ParagraphBuilder::new(&style, collection);
    b.push_style(&ts);
    b.add_text(ch.to_string());
    b.pop();
    let mut para = b.build();
    para.layout(size as f32);
    let (w, h) = ((para.max_intrinsic_width() as f64).min(size), (para.height() as f64).min(size));
    para.paint(canvas, (((rect.x + rect.w / 2.0) - w / 2.0) as f32, ((rect.y + rect.h / 2.0) - h / 2.0) as f32));
}

/// A picture as a Skia image (made once for its pixels).
fn sk_image(pixels: &Arc<image::RgbaImage>) -> Option<skia_safe::Image> {
    IMAGES.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some(k) = cache.iter().position(|(p, _)| Arc::ptr_eq(p, pixels)) {
            let e = cache.remove(k);
            let image = e.1.clone();
            cache.push(e);
            return Some(image);
        }
        let (w, h) = (pixels.width() as i32, pixels.height() as i32);
        let info = ImageInfo::new((w, h), ColorType::RGBA8888, AlphaType::Unpremul, None);
        let image = skia_safe::images::raster_from_data(&info, skia_safe::Data::new_copy(pixels.as_raw()), w as usize * 4)?;
        if cache.len() >= 4 {
            cache.remove(0);
        }
        cache.push((pixels.clone(), image.clone()));
        Some(image)
    })
}

/// A picture in `rect` as the app draws it: `paintImage` (BoxFit, centred, `FilterQuality.medium`: bilinear and
/// mipmaps, not anti-aliased) inside the `ClipRRect` of its corners (anti-aliased), the same fitting and corners as
/// the egui backend (`media::paint`).
fn draw_picture(canvas: &skia_safe::Canvas, rect: &Rect, fit: crate::core::model::ImageFit, radius: f64, picture: &(Arc<image::RgbaImage>, [usize; 2])) {
    if rect.w <= 0.0 || rect.h <= 0.0 {
        return;
    }
    let (pixels, size) = picture;
    let Some(image) = sk_image(pixels) else { return };
    let rc = egui::Rect::from_min_size(egui::pos2(rect.x as f32, rect.y as f32), egui::vec2(rect.w as f32, rect.h as f32));
    let (dest, uv) = crate::render::media::image_rect(rc, egui::vec2(size[0] as f32, size[1] as f32), fit);
    if dest.width() <= 0.0 || dest.height() <= 0.0 {
        return;
    }
    let (pw, ph) = (pixels.width() as f32, pixels.height() as f32);
    let src = skia_safe::Rect::from_ltrb(uv.min.x * pw, uv.min.y * ph, uv.max.x * pw, uv.max.y * ph);
    let dst = skia_safe::Rect::from_ltrb(dest.min.x, dest.min.y, dest.max.x, dest.max.y);
    let radius = if radius.is_finite() { radius } else { rect.w.min(rect.h) / 2.0 };
    let radius = radius.max(0.0).min(rect.w.min(rect.h) / 2.0);
    canvas.save();
    canvas.clip_rrect(rrect(rect, [radius; 4]), ClipOp::Intersect, true);
    let sampling = skia_safe::SamplingOptions::new(skia_safe::FilterMode::Linear, skia_safe::MipmapMode::Linear);
    canvas.draw_image_rect_with_sampling_options(&image, Some((&src, skia_safe::canvas::SrcRectConstraint::Fast)), dst, sampling, &Paint::default());
    canvas.restore();
}

/// The tile mode of a `BackdropFilter`'s blur (`ImageFilter.blur` without one). It only shows where the blur reaches
/// the edge of the surface: on T6 `paint/backdrop_text_icon`, clamp, mirror and decal score the same.
const BACKDROP_TILE: TileMode = TileMode::Clamp;

/// egui's triangles (`Op::Meshes`, in dp) as egui draws them: each vertex's colour times its texture's colour there
/// (premultiplied), the texture sampled bilinearly.
fn draw_meshes(canvas: &skia_safe::Canvas, m: &super::paint::Meshes, textures: &Textures) {
    use skia_safe::vertices::{Builder, BuilderFlags, VertexMode};
    for mesh in &m.meshes {
        let Some(image) = textures.get(&mesh.texture_id) else { continue };
        let (tw, th) = (image.width() as f32, image.height() as f32);
        let Some(shader) = image.to_shader((TileMode::Clamp, TileMode::Clamp), skia_safe::SamplingOptions::new(skia_safe::FilterMode::Linear, skia_safe::MipmapMode::None), None) else {
            continue;
        };
        let mut paint = Paint::default();
        paint.set_shader(shader);
        for part in mesh.clone().split_to_u16() {
            let n = part.vertices.len();
            let mut b = Builder::new(VertexMode::Triangles, n, part.indices.len(), BuilderFlags::HAS_TEX_COORDS | BuilderFlags::HAS_COLORS);
            for (p, v) in b.positions().iter_mut().zip(&part.vertices) {
                *p = Point::new(v.pos.x, v.pos.y);
            }
            if let Some(t) = b.tex_coords() {
                for (t, v) in t.iter_mut().zip(&part.vertices) {
                    *t = Point::new(v.uv.x * tw, v.uv.y * th);
                }
            }
            if let Some(c) = b.colors() {
                for (c, v) in c.iter_mut().zip(&part.vertices) {
                    // egui's colours are premultiplied, Skia's vertex colours not.
                    let [r, g, bl, a] = v.color.to_array();
                    let un = |x: u8| if a == 0 { 0 } else { ((x as u32 * 255 + a as u32 / 2) / a as u32).min(255) as u8 };
                    *c = Color::from_argb(a, un(r), un(g), un(bl));
                }
            }
            if let Some(i) = b.indices() {
                i.copy_from_slice(&part.indices);
            }
            canvas.draw_vertices(&b.detach(), BlendMode::Modulate, &paint);
        }
    }
}

/// egui's font atlas as a Skia image (premultiplied), fetched once a pass at most.
fn atlas_image(ctx: &egui::Context) -> Option<skia_safe::Image> {
    thread_local! {
        static ATLAS: RefCell<Option<((u64, u64), skia_safe::Image)>> = const { RefCell::new(None) };
    }
    let key = (super::text::app::context_token(ctx), ctx.cumulative_pass_nr());
    if let Some(i) = ATLAS.with(|a| a.borrow().as_ref().filter(|(k, _)| *k == key).map(|(_, i)| i.clone())) {
        return Some(i);
    }
    let atlas = ctx.fonts(|f| f.image());
    let [w, h] = atlas.size;
    let bytes: Vec<u8> = atlas.pixels.iter().flat_map(|c| c.to_array()).collect();
    let info = ImageInfo::new((w as i32, h as i32), ColorType::RGBA8888, AlphaType::Premul, None);
    let image = skia_safe::images::raster_from_data(&info, skia_safe::Data::new_copy(&bytes), w * 4)?;
    ATLAS.with(|a| *a.borrow_mut() = Some((key, image.clone())));
    Some(image)
}

/// The Skia image of a texture egui's triangles sample, when its pixels are known.
fn texture_image(ctx: &egui::Context, id: egui::TextureId) -> Option<skia_safe::Image> {
    thread_local! {
        static PIXELS: RefCell<Vec<(Arc<crate::render::media::TexPixels>, skia_safe::Image)>> = const { RefCell::new(Vec::new()) };
    }
    if id == egui::TextureId::default() {
        return atlas_image(ctx);
    }
    match crate::render::media::texture_pixels(ctx, id)? {
        crate::render::media::TextureSource::Picture(p) => sk_image(&p),
        crate::render::media::TextureSource::Pixels(px) => PIXELS.with(|cache| {
            let mut cache = cache.borrow_mut();
            if let Some((_, i)) = cache.iter().find(|(p, _)| Arc::ptr_eq(p, &px)) {
                return Some(i.clone());
            }
            let [w, h] = px.size;
            let alpha = if px.premultiplied { AlphaType::Premul } else { AlphaType::Unpremul };
            let info = ImageInfo::new((w as i32, h as i32), ColorType::RGBA8888, alpha, None);
            let image = skia_safe::images::raster_from_data(&info, skia_safe::Data::new_copy(&px.rgba), w * 4)?;
            if cache.len() >= 8 {
                cache.remove(0);
            }
            cache.push((px.clone(), image.clone()));
            Some(image)
        }),
    }
}

/// Paints the ops on a canvas whose units are the root's dp, the pictures' pixels from `pictures`.
pub fn draw(canvas: &skia_safe::Canvas, ops: &[Op], pictures: &Pictures, textures: &Textures) {
    let mut masks: Vec<(Rect, ShaderGradient, MaskBlend)> = Vec::new();
    for op in ops {
        match op {
            Op::Shadow { rect, radius, circle, shadow } => {
                // `BoxShadow.toPaint` and `_paintShadows`: the box moved and grown, the same radii, blurred by sigma.
                let mut p = color_paint(shadow.color);
                let s = sigma(shadow.blur_radius);
                if s > 0.0 {
                    p.set_mask_filter(MaskFilter::blur(BlurStyle::Normal, s as f32, None));
                }
                let g = shadow.spread_radius;
                let r = Rect::new(rect.x + shadow.dx - g, rect.y + shadow.dy - g, rect.w + 2.0 * g, rect.h + 2.0 * g);
                draw_box(canvas, &r, *radius, *circle, &p);
            }
            Op::Fill { rect, radius, circle, color } => draw_box(canvas, rect, *radius, *circle, &color_paint(*color)),
            Op::Gradient { rect, radius, colors } => {
                let g = ShaderGradient {
                    kind: GradientKind::Linear { begin: super::geom::Alignment::TOP_CENTER, end: super::geom::Alignment::BOTTOM_CENTER },
                    colors: colors.clone(),
                    stops: None,
                    transform: None,
                };
                let mut p = color_paint(0xFF00_0000);
                p.set_shader(shader(&g, rect));
                draw_box(canvas, rect, *radius, false, &p);
            }
            Op::Border { rect, radius, circle, border } => {
                let sides = [border.top, border.right, border.bottom, border.left];
                if *circle {
                    // `_paintUniformBorderWithCircle`, inside.
                    let w = border.top.width;
                    let mut p = color_paint(border.top.color);
                    p.set_style(skia_safe::paint::Style::Stroke);
                    p.set_stroke_width(w as f32);
                    let c = Point::new((rect.x + rect.w / 2.0) as f32, (rect.y + rect.h / 2.0) as f32);
                    canvas.draw_circle(c, ((rect.w.min(rect.h) - w) / 2.0) as f32, &p);
                } else if sides.iter().all(|x| x.width == sides[0].width && x.color == sides[0].color) {
                    // `_paintUniformBorderWithRadius`: the ring between the box and the box less the width.
                    let w = sides[0].width;
                    if w > 0.0 {
                        let outer = rrect(rect, *radius);
                        let inner_rect = Rect::new(rect.x + w, rect.y + w, (rect.w - 2.0 * w).max(0.0), (rect.h - 2.0 * w).max(0.0));
                        let inner = rrect(&inner_rect, radius.map(|r| (r - w).max(0.0)));
                        canvas.draw_drrect(outer, inner, &color_paint(sides[0].color));
                    }
                } else {
                    // `paintBorder`: each side a trapezoid.
                    let (l, t, r, b) = (rect.x as f32, rect.y as f32, rect.right() as f32, rect.bottom() as f32);
                    let (lw, tw, rw, bw) = (border.left.width as f32, border.top.width as f32, border.right.width as f32, border.bottom.width as f32);
                    let quads = [
                        (border.top.color, tw, [(l, t), (r, t), (r - rw, t + tw), (l + lw, t + tw)]),
                        (border.right.color, rw, [(r, t), (r, b), (r - rw, b - bw), (r - rw, t + tw)]),
                        (border.bottom.color, bw, [(r, b), (l, b), (l + lw, b - bw), (r - rw, b - bw)]),
                        (border.left.color, lw, [(l, b), (l, t), (l + lw, t + tw), (l + lw, b - bw)]),
                    ];
                    for (c, w, q) in quads {
                        if w > 0.0 {
                            let mut path = skia_safe::PathBuilder::new();
                            path.move_to(q[0]);
                            for p in &q[1..] {
                                path.line_to(*p);
                            }
                            path.close();
                            canvas.draw_path(&path.detach(), &color_paint(c));
                        }
                    }
                }
            }
            Op::Text { origin, lines } => {
                if let Some(l) = lines.as_any().downcast_ref::<SkiaLines>() {
                    l.paint_on(canvas, origin.x, origin.y);
                }
            }
            Op::Path { path, paint } => {
                canvas.draw_path(&sk_path(path), &sk_paint(paint));
            }
            Op::Glyph { rect, icon, size, color } => draw_glyph(canvas, rect, icon, *size, *color),
            Op::Image { rect, source, fit, radius } => {
                if let Some(p) = pictures.get(source) {
                    draw_picture(canvas, rect, *fit, *radius, p);
                }
            }
            Op::ClipPush(rect) => {
                canvas.save();
                canvas.clip_rect(sk_rect(rect), ClipOp::Intersect, false);
            }
            Op::ClipRRect { rect, radius, oval } => {
                canvas.save();
                let r = if *oval { RRect::new_oval(sk_rect(rect)) } else { rrect(rect, *radius) };
                canvas.clip_rrect(r, ClipOp::Intersect, true);
            }
            Op::OpacityPush(o) => {
                // `Color.getAlphaFromOpacity`.
                canvas.save_layer_alpha(None, (o.clamp(0.0, 1.0) * 255.0).round() as u32);
            }
            Op::TransformPush(m) => {
                canvas.save();
                canvas.concat(&sk_matrix(to3(*m)));
            }
            Op::PerspectivePush(m) => {
                canvas.save();
                canvas.concat(&sk_matrix(*m));
            }
            Op::ShaderMaskPush { rect, gradient, blend } => {
                canvas.save_layer(&skia_safe::canvas::SaveLayerRec::default());
                masks.push((*rect, gradient.clone(), *blend));
            }
            Op::ShaderMaskPop => {
                if let Some((rect, g, blend)) = masks.pop() {
                    let mut p = Paint::default();
                    p.set_shader(shader(&g, &rect));
                    p.set_blend_mode(match blend {
                        MaskBlend::Modulate => BlendMode::Modulate,
                        MaskBlend::SrcATop => BlendMode::SrcATop,
                    });
                    canvas.draw_rect(sk_rect(&rect), &p);
                }
                canvas.restore();
            }
            Op::BlurPush { sigma_x, sigma_y } => {
                // `ImageFilterLayer`: the blur's sigmas are the layer's (dp), mapped by the canvas's scale.
                let mut p = Paint::default();
                p.set_image_filter(skia_safe::image_filters::blur((*sigma_x as f32, *sigma_y as f32), TileMode::Decal, None, None));
                canvas.save_layer(&skia_safe::canvas::SaveLayerRec::default().paint(&p));
            }
            Op::BackdropPush { sigma_x, sigma_y } => {
                // `BackdropFilterLayer`: a layer starting from what is painted behind it, blurred (within the clip).
                let filter = skia_safe::image_filters::blur((*sigma_x as f32, *sigma_y as f32), BACKDROP_TILE, None, None);
                match filter {
                    Some(f) => canvas.save_layer(&skia_safe::canvas::SaveLayerRec::default().backdrop(&f)),
                    None => canvas.save(),
                };
            }
            Op::Meshes(m) => draw_meshes(canvas, m, textures),
            Op::ColorMatrixPush(m) => {
                // `ColorFilter.matrix`: Flutter's offsets are in 0…255, Skia's in 0…1 (color_filter.cc).
                let mut a = m.map(|v| v as f32);
                for k in [4, 9, 14, 19] {
                    a[k] /= 255.0;
                }
                let mut p = Paint::default();
                p.set_color_filter(skia_safe::color_filters::matrix_row_major(&a, None));
                canvas.save_layer(&skia_safe::canvas::SaveLayerRec::default().paint(&p));
            }
            Op::ClipPop | Op::OpacityPop | Op::TransformPop | Op::FilterPop => {
                canvas.restore();
            }
            _ => {}
        }
    }
}

/// A layer rasterized: premultiplied RGBA, `w × h` pixels.
pub struct LayerRaster {
    pub w: usize,
    pub h: usize,
    pub rgba: Vec<u8>,
}

/// The ops drawn into `w × h` pixels, the root's dp `p` landing on pixel `off + k × p`.
pub fn raster(ops: &[Op], k: f64, off: (f64, f64), w: usize, h: usize) -> Option<LayerRaster> {
    raster_with(ops, &[], &Pictures::new(), &Textures::new(), k, off, w, h)
}

/// [`raster`] with the layer's pictures and textures, what is behind it drawn first (`before`: for a backdrop filter).
#[allow(clippy::too_many_arguments)]
pub fn raster_with(ops: &[Op], before: &[Op], pictures: &Pictures, textures: &Textures, k: f64, off: (f64, f64), w: usize, h: usize) -> Option<LayerRaster> {
    let info = ImageInfo::new((w as i32, h as i32), ColorType::RGBA8888, AlphaType::Premul, None);
    let mut surface = skia_safe::surfaces::raster(&info, None, None)?;
    let canvas = surface.canvas();
    canvas.clear(Color::TRANSPARENT);
    canvas.translate((off.0 as f32, off.1 as f32));
    canvas.scale((k as f32, k as f32));
    if !before.is_empty() {
        let n = canvas.save();
        draw(canvas, before, pictures, textures);
        canvas.restore_to_count(n);
    }
    draw(canvas, ops, pictures, textures);
    canvas.restore_to_count(1);
    let mut rgba = vec![0u8; w * h * 4];
    surface.read_pixels(&info, &mut rgba, w * 4, (0, 0)).then_some(LayerRaster { w, h, rgba })
}

struct Cached {
    /// Keeps the paragraphs (and so the addresses in the key) alive.
    _lines: Vec<Arc<dyn TextLines>>,
    texture: egui::TextureHandle,
    used: u64,
}

thread_local! {
    static TEXTURES: RefCell<HashMap<(u64, u64), Cached>> = RefCell::new(HashMap::new());
}

/// Draws a layer (`ops` from its push to its pop) with Skia into a texture, laid on the screen's pixels; false when
/// Skia can't draw one of its ops (the egui backend then captures it).
pub fn layer(ops: &[Op], before: &[Op], painter: &egui::Painter, origin: egui::Pos2, s: f32) -> bool {
    let ctx = painter.ctx();
    let mut pictures = Pictures::new();
    let mut textures = Textures::new();
    let gather = |list: &[Op], pictures: &mut Pictures, textures: &mut Textures| -> bool {
        for op in list {
            match op {
                Op::Image { source, .. } if !pictures.contains_key(source) => {
                    // Not decoded yet (or not readable): egui's, which loads it.
                    let Some(p) = crate::render::media::pixels(ctx, source) else { return false };
                    pictures.insert(source.clone(), p);
                }
                Op::Meshes(m) => {
                    for mesh in &m.meshes {
                        if !textures.contains_key(&mesh.texture_id) {
                            let Some(i) = texture_image(ctx, mesh.texture_id) else { return false };
                            textures.insert(mesh.texture_id, i);
                        }
                    }
                }
                _ => {}
            }
        }
        true
    };
    if !gather(ops, &mut pictures, &mut textures) || !drawable(ops, &pictures, &textures) {
        return false;
    }
    // What is behind a backdrop filter: drawn first when Skia can (else the filter blurs nothing).
    let before = if !before.is_empty() && gather(before, &mut pictures, &mut textures) && drawable(before, &pictures, &textures) { before } else { &[] };
    let Some(b) = bounds(ops) else { return true };
    let ppp = ctx.pixels_per_point() as f64;
    let k = s as f64 * ppp;
    // The bounds in the screen's pixels, whole pixels.
    let (ox, oy) = (origin.x as f64 * ppp, origin.y as f64 * ppp);
    let mut px = [(ox + k * b.x).floor(), (oy + k * b.y).floor(), (ox + k * b.right()).ceil(), (oy + k * b.bottom()).ceil()];
    if (px[2] - px[0]) * (px[3] - px[1]) > LAYER_LIMIT {
        let c = painter.clip_rect();
        let c = [c.min.x as f64 * ppp, c.min.y as f64 * ppp, c.max.x as f64 * ppp, c.max.y as f64 * ppp];
        px = [px[0].max(c[0].floor()), px[1].max(c[1].floor()), px[2].min(c[2].ceil()), px[3].min(c[3].ceil())];
        if (px[2] - px[0]) * (px[3] - px[1]) > LAYER_LIMIT {
            return true;
        }
    }
    if px[2] <= px[0] || px[3] <= px[1] {
        return true;
    }
    let (mut w, mut h) = ((px[2] - px[0]) as usize, (px[3] - px[1]) as usize);
    let mut off = (ox - px[0], oy - px[1]);
    // A texture can't be larger than the GPU allows (egui panics): a layer that big on the screen (a high zoom) is
    // rasterized at the largest scale that fits and stretched over the same pixels.
    let max_side = ctx.input(|i| i.max_texture_side).max(1);
    let mut k = k;
    if w.max(h) > max_side {
        let f = (max_side - 1) as f64 / w.max(h) as f64;
        k *= f;
        off = (off.0 * f, off.1 * f);
        (w, h) = (((w as f64 * f).ceil() as usize).clamp(1, max_side), ((h as f64 * f).ceil() as usize).clamp(1, max_side));
    }
    let mut hasher = DefaultHasher::new();
    fingerprint(ops, &pictures, &textures, &mut hasher);
    fingerprint(before, &pictures, &textures, &mut hasher);
    // What the pictures and textures are (their bytes or pixels kept by their makers; the atlas by its size: it only
    // grows, a glyph added changes the triangles).
    let mut sources: Vec<&String> = pictures.keys().collect();
    sources.sort();
    for source in sources {
        crate::render::media::picture_identity(ctx, source).hash(&mut hasher);
    }
    let mut ids: Vec<String> = textures.keys().map(|id| format!("{id:?}")).collect();
    ids.sort();
    ids.hash(&mut hasher);
    for id in textures.keys() {
        if *id == egui::TextureId::default() {
            textures[id].dimensions().width.hash(&mut hasher);
            textures[id].dimensions().height.hash(&mut hasher);
        } else {
            crate::render::media::texture_identity(ctx, *id).hash(&mut hasher);
        }
    }
    (k.to_bits(), off.0.to_bits(), off.1.to_bits(), w, h).hash(&mut hasher);
    let key = (super::text::app::context_token(ctx), hasher.finish());
    let pass = ctx.cumulative_pass_nr();
    let texture = TEXTURES.with(|t| {
        let mut t = t.borrow_mut();
        if let Some(c) = t.get_mut(&key) {
            c.used = pass;
            return Some(c.texture.clone());
        }
        t.retain(|k, c| k.0 != key.0 || c.used + 120 >= pass);
        let r = raster_with(ops, before, &pictures, &textures, k, off, w, h)?;
        let image = egui::ColorImage::from_rgba_premultiplied([r.w, r.h], &r.rgba);
        let texture = ctx.load_texture(format!("layer-{}", key.1), image, egui::TextureOptions::LINEAR);
        let lines = ops.iter().chain(before).filter_map(|op| if let Op::Text { lines, .. } = op { Some(lines.clone()) } else { None }).collect();
        t.insert(key, Cached { _lines: lines, texture: texture.clone(), used: pass });
        Some(texture)
    });
    let Some(texture) = texture else { return false };
    let rect = egui::Rect::from_min_max(egui::pos2((px[0] / ppp) as f32, (px[1] / ppp) as f32), egui::pos2((px[2] / ppp) as f32, (px[3] / ppp) as f32));
    painter.image(texture.id(), rect, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
    true
}
