//! The paint step (conception § 3.7): the laid-out tree becomes a display list in dp (`display_list`), which a
//! backend draws; the egui backend (`paint_egui`) scales it by the zoom around the screen origin, a part a widget
//! draws itself (`Op::Widget`) by the widget. The `Placed` of each node (selection, drop, handles, scroll) come from
//! the boxes, never from a measure made again at paint.
//!
//! What egui can't draw — a transform, a rounded or oval clip, an opacity layer, a shader mask — is a *layer*: the
//! ops from its push to its pop are rasterized together by Skia (`paint_skia`, Flutter's own painter: the same
//! anti-aliased clips, `saveLayer` opacity, blurred shadows) into a texture drawn by egui. An op inside a layer that
//! only egui draws (a widget's own painting, a hint, a glyph without its font) is first painted by egui and its
//! shapes tessellated into an `Op::Meshes` (`substitute`), which Skia draws as vertices with egui's font atlas and
//! textures: the layer's blur, mask or opacity then applies to it exactly. A `BackdropFilter` (`Op::BackdropPush`)
//! is drawn the same way, over the ops painted before it. Only a layer Skia can't draw at all (a texture Skia
//! doesn't know) falls back to egui: its shapes clipped and transformed vertex by vertex (`capture`).

use super::build::{BuildCx, Special};
use super::geom::{Axis, Offset, Rect};
use super::prim::Prim;
use super::text::TextLines;
use super::tree::{Border, BoxId, BoxShadow, BoxShape, DecorationPosition, MaskBlend, Overflow, Paint, ShaderGradient, Transform};
use crate::core::model::Node;
use crate::render::{Placed, Renderer};
use egui::{pos2, vec2, Color32, CornerRadius, Stroke, StrokeKind};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

/// One drawing operation, in dp from the root's origin. Radii are top-left, top-right, bottom-right, bottom-left.
#[derive(Clone)]
pub enum Op {
    Shadow { rect: Rect, radius: [f64; 4], circle: bool, shadow: BoxShadow },
    Fill { rect: Rect, radius: [f64; 4], circle: bool, color: u32 },
    /// A top-to-bottom linear gradient (the export's `begin: (0, -1), end: (0, 1)`).
    Gradient { rect: Rect, radius: [f64; 4], colors: Vec<u32> },
    Border { rect: Rect, radius: [f64; 4], circle: bool, border: Border },
    Text { origin: Offset, lines: Arc<dyn TextLines> },
    /// A hard-edged rectangular clip (`ClipRect`, a Stack's or a Flex's overflow).
    ClipPush(Rect),
    /// An anti-aliased rounded or oval clip (`ClipRRect`, `ClipOval`, a Container's `ClipPath`); popped by `ClipPop`.
    ClipRRect { rect: Rect, radius: [f64; 4], oval: bool },
    ClipPop,
    /// `OpacityLayer`: the ops up to its pop composited together, then at this opacity.
    OpacityPush(f64),
    OpacityPop,
    /// `TransformLayer`: a matrix in the root's dp, already around its pivot (see [`Transform::effective`]).
    TransformPush([f64; 6]),
    /// A `TransformLayer` with depth (a flip, a tilt): the row-major 3 × 3 matrix in the root's dp, around its pivot
    /// ([`Transform::effective_projective`]); popped by `TransformPop`.
    PerspectivePush([f64; 9]),
    TransformPop,
    /// `ShaderMaskLayer`: the ops up to its pop, then the gradient over `rect` in the blend mode.
    ShaderMaskPush { rect: Rect, gradient: ShaderGradient, blend: MaskBlend },
    ShaderMaskPop,
    /// `ImageFilterLayer` of a blur (sigmas in dp, `TileMode.decal`); popped by `FilterPop`.
    BlurPush { sigma_x: f64, sigma_y: f64 },
    /// `ColorFilterLayer` of a matrix (Flutter's: offsets in 0…255); popped by `FilterPop`.
    ColorMatrixPush([f64; 20]),
    FilterPop,
    Hint { node: Rc<Node>, rect: Rect },
    EmptyRoot { node: Rc<Node>, rect: Rect },
    Dim { rect: Rect },
    /// A part a widget draws itself (`Special::Paint`), in its box.
    Widget { node: Rc<Node>, part: u8, rect: Rect },
    /// Flutter's debug overflow indicator on a Flex (`RBox.overflow`).
    OverflowBand { rect: Rect, axis: Axis, amount: f64 },
    /// A constraint error of Flutter (conception § 3.8): hatched in red.
    ErrorHatch { rect: Rect },
    /// An icon's glyph centred in `rect`.
    Glyph { rect: Rect, icon: String, size: f64, color: u32 },
    /// A picture fitted in `rect`, its corners rounded by `radius` (infinite: a circle).
    Image { rect: Rect, source: String, fit: crate::core::model::ImageFit, radius: f64 },
    /// `Canvas.drawPath` (`layout::sketch`), always drawn by Skia.
    Path { path: Rc<super::sketch::Path>, paint: super::sketch::SketchPaint },
    /// `BackdropFilterLayer` of a blur (sigmas in dp): what is already painted behind it, within the clip, blurred;
    /// popped by `FilterPop`.
    BackdropPush { sigma_x: f64, sigma_y: f64 },
    /// What egui drew for an op Skia doesn't draw itself (a widget's own painting, a hint…), tessellated: so that a
    /// layer holding it is drawn by Skia like the rest (`paint_skia`), its effects exact.
    Meshes(Rc<Meshes>),
}

/// egui's triangles for an op (`capture_op`): positions in the root's dp, premultiplied colours, each mesh's texture
/// (egui's font atlas, a picture's); `hash` fingerprints them.
pub struct Meshes {
    pub meshes: Vec<egui::epaint::Mesh>,
    pub hash: u64,
}

#[derive(Default, Clone)]
pub struct DisplayList {
    pub ops: Vec<Op>,
}

/// The border of an outlined field (`InputDecorator`'s `_BorderContainer`) whose label floats: the three parts it is
/// drawn in around its gap (`OutlineInputBorder.paint`: from 4 before the label to 4 after its 0.75 scaled width, on its
/// top edge), in the same coordinates as `rect`.
fn outline_gap(cx: &BuildCx, id: BoxId, rect: Rect) -> Option<[Rect; 3]> {
    let b = cx.tree.node(id);
    if b.origin.flutter != "_BorderContainer" { return None; }
    let parent = cx.tree.node(b.parent?);
    let Prim::InputDecorator(spec) = &parent.prim else { return None };
    if !spec.outline || !spec.label || spec.floating_label_progress < 1.0 { return None; }
    let label = *parent.children.get(if spec.input { 2 } else { 1 })?;
    let l = cx.tree.node(label);
    let (gap_x, gap_w) = (l.offset.x - b.offset.x - 4.0, l.size.w * 0.75 + 8.0);
    let band = spec.border_weight.max(1.0) * 2.0 + 1.0;
    let (x0, y0, w, h) = (rect.x, rect.y, rect.w, rect.h);
    let gx0 = (x0 + gap_x).max(x0);
    let gx1 = (x0 + gap_x + gap_w).min(x0 + w);
    let big = 1.0e4;
    Some([
        Rect::new(x0 - big, y0 + band, w + 2.0 * big, h + big),
        Rect::new(x0 - big, y0 - big, gx0 - (x0 - big), big + band),
        Rect::new(gx1, y0 - big, (x0 + w + big) - gx1, big + band),
    ])
}

fn rect_at(cx: &BuildCx, id: BoxId, at: Offset) -> Rect {
    Rect::from_origin_size(at, cx.tree.node(id).size)
}

/// The display list of the tree under `root` (laid out).
pub fn display_list(cx: &BuildCx, root: BoxId) -> DisplayList {
    // A node's error is hatched over its selection box.
    let placed_of: HashMap<u64, BoxId> = cx.nodes.iter().map(|n| (n.id, n.placed)).collect();
    let mut errors: HashMap<BoxId, ()> = HashMap::new();
    for e in &cx.tree.errors {
        let b = e.node.and_then(|n| placed_of.get(&n).copied()).unwrap_or(e.box_id);
        errors.insert(b, ());
    }
    let mut list = DisplayList::default();
    visit(cx, root, Offset::ZERO, &errors, &mut list);
    list
}

fn radii(r: Option<[f64; 4]>) -> [f64; 4] {
    r.unwrap_or([0.0; 4])
}

fn visit(cx: &BuildCx, id: BoxId, parent: Offset, errors: &HashMap<BoxId, ()>, out: &mut DisplayList) {
    let b = cx.tree.node(id);
    let at = parent.plus(b.offset);
    let rect = rect_at(cx, id, at);
    let mut after: Vec<Op> = Vec::new();
    match &b.paint {
        Paint::Decoration(d, pos) => {
            let radius = radii(d.border_radius);
            let circle = d.shape == BoxShape::Circle;
            let mut ops = Vec::new();
            for s in &d.shadows {
                ops.push(Op::Shadow { rect, radius, circle, shadow: *s });
            }
            if let Some(g) = &d.gradient {
                ops.push(Op::Gradient { rect, radius, colors: g.clone() });
            } else if let Some(c) = d.color {
                ops.push(Op::Fill { rect, radius, circle, color: c });
            }
            if let Some(border) = d.border {
                match outline_gap(cx, id, rect) {
                    // An outlined field's border opens under its floating label (`OutlineInputBorder`'s gap): drawn in the
                    // three parts around it.
                    Some(gap) => for part in gap {
                        ops.push(Op::ClipPush(part));
                        ops.push(Op::Border { rect, radius, circle, border });
                        ops.push(Op::ClipPop);
                    },
                    None => ops.push(Op::Border { rect, radius, circle, border }),
                }
            }
            match pos {
                DecorationPosition::Background => out.ops.extend(ops),
                DecorationPosition::Foreground => after.extend(ops),
            }
        }
        Paint::Color(c) => out.ops.push(Op::Fill { rect, radius: [0.0; 4], circle: false, color: *c }),
        Paint::Opacity(o) => {
            out.ops.push(Op::OpacityPush(*o));
            after.push(Op::OpacityPop);
        }
        Paint::Clip { radius, oval } => {
            let radius = radii(*radius);
            out.ops.push(if *oval || radius.iter().any(|r| *r > 0.0) { Op::ClipRRect { rect, radius, oval: *oval } } else { Op::ClipPush(rect) });
            after.push(Op::ClipPop);
        }
        Paint::Transform(tr) if tr.perspective != [0.0; 2] => {
            out.ops.push(Op::PerspectivePush(tr.effective_projective(at, b.size)));
            after.push(Op::TransformPop);
        }
        Paint::Transform(tr) => {
            let m = tr.effective(at, b.size);
            if m != Transform::IDENTITY {
                out.ops.push(Op::TransformPush(m));
                after.push(Op::TransformPop);
            }
        }
        Paint::ShaderMask(g, blend) => {
            out.ops.push(Op::ShaderMaskPush { rect, gradient: g.clone(), blend: *blend });
            after.push(Op::ShaderMaskPop);
        }
        Paint::Blur { sigma_x, sigma_y } => {
            out.ops.push(Op::BlurPush { sigma_x: *sigma_x, sigma_y: *sigma_y });
            after.push(Op::FilterPop);
        }
        Paint::ColorMatrix(m) => {
            out.ops.push(Op::ColorMatrixPush(*m));
            after.push(Op::FilterPop);
        }
        Paint::Backdrop { sigma_x, sigma_y } => {
            out.ops.push(Op::BackdropPush { sigma_x: *sigma_x, sigma_y: *sigma_y });
            after.push(Op::FilterPop);
        }
        Paint::Material { color, elevation, radius, circle } => {
            let radius = radii(*radius);
            if *elevation > 0.0 {
                let shadow = BoxShadow { color: 0x3300_0000, dx: 0.0, dy: *elevation, blur_radius: elevation * 2.0, spread_radius: 0.0 };
                out.ops.push(Op::Shadow { rect, radius, circle: *circle, shadow });
            }
            out.ops.push(Op::Fill { rect, radius, circle: *circle, color: *color });
        }
        Paint::Hint | Paint::None => {}
    }
    // What a primitive paints itself, and its clip.
    let clips = match &b.prim {
        Prim::Stack(s) => s.clip && b.overflow == Some(Overflow::Visual),
        Prim::Wrap(w) => w.clip && b.overflow == Some(Overflow::Visual),
        Prim::Flex(f) => f.clip && matches!(b.overflow, Some(Overflow::Flex { .. })),
        Prim::ScrollView { .. } | Prim::Viewport(_) => b.overflow == Some(Overflow::Visual),
        Prim::Paragraph(_) => matches!(b.overflow, Some(Overflow::Text { .. })),
        _ => false,
    };
    if clips {
        out.ops.push(Op::ClipPush(rect));
    }
    if let (Prim::Paragraph(_), Some(t)) = (&b.prim, &b.text) {
        if t.paint_offset.x.is_finite() {
            out.ops.push(Op::Text { origin: at.plus(t.paint_offset), lines: t.lines.clone() });
        }
    }
    match cx.special.get(&id) {
        Some(Special::Hint(n)) => out.ops.push(Op::Hint { node: n.clone(), rect }),
        Some(Special::Glyph { icon, size, color }) => out.ops.push(Op::Glyph { rect, icon: icon.clone(), size: *size, color: *color }),
        Some(Special::Image { source, fit, radius }) => out.ops.push(Op::Image { rect, source: source.clone(), fit: *fit, radius: *radius }),
        Some(Special::Paint(n, part)) => out.ops.push(Op::Widget { node: n.clone(), part: *part, rect }),
        Some(Special::Sketch(f)) => out.ops.extend(f(rect)),
        _ => {}
    }
    for c in &b.children {
        visit(cx, *c, at, errors, out);
    }
    if clips {
        out.ops.push(Op::ClipPop);
    }
    if let Some(Overflow::Flex { axis, amount }) = b.overflow {
        out.ops.push(Op::OverflowBand { rect, axis, amount });
    }
    match cx.special.get(&id) {
        Some(Special::EmptyRoot(n)) => out.ops.push(Op::EmptyRoot { node: n.clone(), rect }),
        Some(Special::Dim) => out.ops.push(Op::Dim { rect }),
        _ => {}
    }
    out.ops.extend(after);
    if errors.contains_key(&id) {
        out.ops.push(Op::ErrorHatch { rect });
    }
}

fn argb(c: u32) -> Color32 {
    Color32::from_rgba_unmultiplied((c >> 16) as u8, (c >> 8) as u8, c as u8, (c >> 24) as u8)
}

fn corner_radius(r: [f64; 4], s: f32) -> CornerRadius {
    let c = |v: f64| (v as f32 * s).round().clamp(0.0, 255.0) as u8;
    CornerRadius { nw: c(r[0]), ne: c(r[1]), se: c(r[2]), sw: c(r[3]) }
}

/// Whether a push needs a layer (egui can't draw it as shapes in place).
fn is_layer(op: &Op) -> bool {
    match op {
        Op::OpacityPush(o) => *o > 0.0 && *o < 1.0,
        Op::ClipRRect { .. } | Op::ShaderMaskPush { .. } | Op::PerspectivePush(_) | Op::BlurPush { .. } | Op::ColorMatrixPush(_) | Op::BackdropPush { .. } => true,
        Op::TransformPush(m) => *m != Transform::IDENTITY,
        _ => false,
    }
}

pub(super) fn is_push(op: &Op) -> bool {
    matches!(
        op,
        Op::ClipPush(_)
            | Op::ClipRRect { .. }
            | Op::OpacityPush(_)
            | Op::TransformPush(_)
            | Op::PerspectivePush(_)
            | Op::ShaderMaskPush { .. }
            | Op::BlurPush { .. }
            | Op::ColorMatrixPush(_)
            | Op::BackdropPush { .. }
    )
}

pub(super) fn is_pop(op: &Op) -> bool {
    matches!(op, Op::ClipPop | Op::OpacityPop | Op::TransformPop | Op::ShaderMaskPop | Op::FilterPop)
}

/// The index of the pop that closes the push at `i`.
pub fn matching_pop(ops: &[Op], i: usize) -> usize {
    let mut depth = 0usize;
    for (k, op) in ops.iter().enumerate().skip(i) {
        if is_push(op) {
            depth += 1;
        } else if is_pop(op) {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                return k;
            }
        }
    }
    ops.len() - 1
}

#[cfg(test)]
thread_local! {
    /// The paragraphs painted in the current pass of each context: (context, pass) → (text, rectangle on the screen).
    static PAINTED: std::cell::RefCell<(u64, u64, Vec<(String, egui::Rect)>)> = const { std::cell::RefCell::new((0, 0, Vec::new())) };
    /// Painting what tests don't look for (`unrecorded`).
    static UNRECORDED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Paints with `f` without recording its paragraphs for the tests (`painted_texts`): the page a preview transition
/// leaves, drawn under the page it shows.
pub fn unrecorded<R>(f: impl FnOnce() -> R) -> R {
    #[cfg(test)]
    UNRECORDED.with(|u| u.set(true));
    let r = f();
    #[cfg(test)]
    UNRECORDED.with(|u| u.set(false));
    r
}

#[cfg(test)]
fn record_texts(list: &DisplayList, ctx: &egui::Context, to_screen: &dyn Fn(Rect) -> egui::Rect) {
    if UNRECORDED.with(|u| u.get()) {
        return;
    }
    let key = (super::text::app::context_token(ctx), ctx.cumulative_pass_nr());
    PAINTED.with(|p| {
        let mut p = p.borrow_mut();
        if (p.0, p.1) != key {
            *p = (key.0, key.1, Vec::new());
        }
        for op in &list.ops {
            if let Op::Text { origin, lines } = op {
                if let Some(l) = lines.as_any().downcast_ref::<crate::render::text_engine::skia::SkiaLines>() {
                    let (x0, x1) = lines.lines().iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), m| (a.min(m.left), b.max(m.left + m.width)));
                    let (x0, x1) = if x0.is_finite() { (x0, x1) } else { (0.0, 0.0) };
                    p.2.push((l.text().to_string(), to_screen(Rect::new(origin.x + x0, origin.y, x1 - x0, lines.height()))));
                }
            }
        }
    });
}

/// Tests: the paragraphs the exact engine painted in the last pass of `ctx` (their text and screen rectangle), in
/// painting order — the canvas's text is a texture, not an egui text shape.
#[cfg(test)]
pub fn painted_texts(ctx: &egui::Context) -> Vec<(String, egui::Rect)> {
    let token = super::text::app::context_token(ctx);
    PAINTED.with(|p| {
        let p = p.borrow();
        if p.0 == token { p.2.clone() } else { Vec::new() }
    })
}

/// The box (dp) a leaf operation draws in, shadows and the overflow label apart (`paint_egui` adds a margin); `None`
/// for the pushes and pops.
fn leaf_bounds(op: &Op) -> Option<Rect> {
    match op {
        Op::Shadow { rect, shadow, .. } => {
            let grow = shadow.blur_radius + shadow.spread_radius + shadow.dx.abs().max(shadow.dy.abs());
            Some(Rect::new(rect.x - grow, rect.y - grow, rect.w + 2.0 * grow, rect.h + 2.0 * grow))
        }
        Op::Fill { rect, .. } | Op::Gradient { rect, .. } | Op::Border { rect, .. } | Op::Hint { rect, .. } | Op::EmptyRoot { rect, .. }
        | Op::Dim { rect } | Op::Widget { rect, .. } | Op::OverflowBand { rect, .. } | Op::ErrorHatch { rect } | Op::Glyph { rect, .. }
        | Op::Image { rect, .. } => Some(*rect),
        Op::Text { origin, lines } => Some(Rect::new(origin.x, origin.y, lines.width().max(lines.longest_line()), lines.height())),
        Op::Meshes(m) => m.bounds(),
        _ => None,
    }
}

/// What a pop undoes in the egui backend.
enum Frame {
    Clip(egui::Rect),
    Opacity(f32),
    /// Shapes from `start` (in the painter's layer) to the pop, cut to `clip` (a convex polygon on the screen) and/or
    /// moved by `transform` (a row-major 3 × 3 matrix on the screen, perspective included) once tessellated, changed
    /// by `effect`, then drawn within `saved`.
    Capture { start: usize, saved: egui::Rect, clip: Option<Vec<egui::Pos2>>, transform: Option<[f32; 9]>, effect: Shading },
    None,
}

/// What a captured layer does to its tessellated shapes, when Skia can't draw the layer (it holds a widget's own
/// painting, a picture not decoded yet, a `custom:` icon without its font or a hint): the egui backend's stand-ins
/// for the layers Skia draws exactly.
enum Shading {
    None,
    /// `ColorFiltered`: the matrix on each vertex's colour (exact for flat shapes and glyphs; a picture's texture keeps
    /// its colours).
    Color([f64; 20]),
    /// `ShaderMask`: the gradient at each vertex (the triangles cut small first), blended with its colour (exact at
    /// the vertices of flat shapes and glyphs).
    Mask { gradient: ShaderGradient, rect: Rect, blend: MaskBlend, origin: egui::Pos2, s: f32 },
    /// `ImageFiltered` blur (sigmas on the screen): 16 copies spread over ±√3 σ, each faint, approximating it.
    Blur(f32, f32),
}

/// Draws the list with the renderer's painter, `origin` being the root's top left on the screen, at its zoom.
pub fn paint_egui(list: &DisplayList, r: &mut Renderer, origin: egui::Pos2) {
    #[cfg(test)]
    {
        let s = r.s;
        let to_screen = |rc: Rect| egui::Rect::from_min_size(origin + vec2(rc.x as f32 * s, rc.y as f32 * s), vec2(rc.w as f32 * s, rc.h as f32 * s));
        record_texts(list, r.painter.ctx(), &to_screen);
    }
    paint_ops(&list.ops, true, false, r, origin);
}

/// Whether egui draws the op (Skia doesn't: a widget's own painting, the editor's hints, a picture not decoded yet,
/// an icon whose font isn't loaded, a paragraph not shaped by Skia).
fn egui_drawn(op: &Op, ctx: &egui::Context) -> bool {
    match op {
        Op::Widget { .. } | Op::Hint { .. } | Op::EmptyRoot { .. } | Op::Dim { .. } | Op::OverflowBand { .. } | Op::ErrorHatch { .. } => true,
        Op::Glyph { icon, .. } => crate::editor::property::icon_picker::glyph_font(icon).is_none(),
        Op::Image { source, .. } => !crate::render::media::has_pixels(ctx, source),
        Op::Text { lines, .. } => lines.as_any().downcast_ref::<crate::render::text_engine::skia::SkiaLines>().is_none(),
        _ => false,
    }
}

/// The ops with each one egui draws replaced by what egui draws for it, tessellated (`capture_op`).
fn substitute(ops: &[Op], r: &mut Renderer, origin: egui::Pos2) -> Vec<Op> {
    let ctx = r.painter.ctx().clone();
    ops.iter().map(|op| if egui_drawn(op, &ctx) { Op::Meshes(capture_op(op, r, origin)) } else { op.clone() }).collect()
}

/// What egui draws for a leaf op, taken out of the painter's layer and tessellated, in the root's dp (no clip but the
/// shapes' own, at full opacity: the layer around it applies those).
fn capture_op(op: &Op, r: &mut Renderer, origin: egui::Pos2) -> Rc<Meshes> {
    use std::hash::{Hash, Hasher};
    let s = r.s;
    let (clip, opacity) = (r.painter.clip_rect(), r.painter.opacity());
    r.painter.set_clip_rect(egui::Rect::EVERYTHING);
    r.painter.set_opacity(1.0);
    let start = capture_start(&r.painter);
    paint_leaf(op, r, origin);
    let shapes = take_shapes(&r.painter, start);
    r.painter.set_clip_rect(clip);
    r.painter.set_opacity(opacity);
    let ctx = r.painter.ctx().clone();
    let mut meshes = Vec::new();
    let mut h = std::collections::hash_map::DefaultHasher::new();
    if !shapes.is_empty() {
        for p in ctx.tessellate(shapes, ctx.pixels_per_point()) {
            let egui::epaint::Primitive::Mesh(mut mesh) = p.primitive else { continue };
            let bounds = mesh.calc_bounds();
            if p.clip_rect.is_finite() && !p.clip_rect.contains_rect(bounds) {
                let c = p.clip_rect;
                mesh = clip_mesh(&mesh, &[c.left_top(), c.right_top(), c.right_bottom(), c.left_bottom()]);
            }
            if mesh.is_empty() {
                continue;
            }
            for v in &mut mesh.vertices {
                v.pos = pos2((v.pos.x - origin.x) / s, (v.pos.y - origin.y) / s);
                (v.pos.x.to_bits(), v.pos.y.to_bits(), v.uv.x.to_bits(), v.uv.y.to_bits(), v.color.to_array()).hash(&mut h);
            }
            (format!("{:?}", mesh.texture_id), &mesh.indices).hash(&mut h);
            meshes.push(mesh);
        }
    }
    Rc::new(Meshes { meshes, hash: h.finish() })
}

impl Meshes {
    /// The box (dp) the triangles cover.
    pub fn bounds(&self) -> Option<Rect> {
        let mut b: Option<egui::Rect> = None;
        for m in &self.meshes {
            let r = m.calc_bounds();
            b = Some(b.map_or(r, |x| x.union(r)));
        }
        b.filter(|b| b.is_finite()).map(|b| Rect::new(b.min.x as f64, b.min.y as f64, b.width() as f64, b.height() as f64))
    }
}

/// Paints `ops` (balanced pushes and pops); `top`: the display list itself (what is behind a layer is the ops before
/// it); `in_layer`: `ops` is a layer Skia didn't draw, its first push is egui's.
fn paint_ops(ops: &[Op], top: bool, in_layer: bool, r: &mut Renderer, origin: egui::Pos2) {
    let s = r.s;
    let to_screen = |rc: Rect| egui::Rect::from_min_size(origin + vec2(rc.x as f32 * s, rc.y as f32 * s), vec2(rc.w as f32 * s, rc.h as f32 * s));
    let mut frames: Vec<Frame> = Vec::new();
    let mut i = 0;
    while i < ops.len() {
        let op = &ops[i];
        if let Op::OpacityPush(o) = op {
            if *o <= 0.0 {
                // `RenderOpacity` paints nothing at alpha 0.
                i = matching_pop(ops, i) + 1;
                continue;
            }
        }
        if is_layer(op) && !(in_layer && i == 0) {
            let end = matching_pop(ops, i);
            let layer = &ops[i..=end];
            // What egui draws inside is tessellated and drawn by Skia with the rest (its effects exact); what is
            // behind a backdrop filter (the ops before the layer) too.
            let ctx = r.painter.ctx().clone();
            let egui_ops = layer.iter().any(|o| egui_drawn(o, &ctx));
            let sub = if egui_ops { substitute(layer, r, origin) } else { Vec::new() };
            let layer_ops: &[Op] = if egui_ops { &sub } else { layer };
            let backdrop = layer_ops.iter().any(|o| matches!(o, Op::BackdropPush { .. }));
            let before = if backdrop && top {
                // The page's background first (egui paints it under the root), then the ops before the layer.
                let mut before: Vec<Op> = r
                    .backdrop
                    .map(|c| {
                        let [cr, cg, cb, ca] = c.to_srgba_unmultiplied();
                        let color = u32::from_be_bytes([ca, cr, cg, cb]);
                        Op::Fill { rect: Rect::new(-1e5, -1e5, 2e5, 2e5), radius: [0.0; 4], circle: false, color }
                    })
                    .into_iter()
                    .collect();
                before.extend(substitute(&ops[..i], r, origin));
                before
            } else {
                Vec::new()
            };
            if super::paint_skia::layer(layer_ops, &before, &r.painter, origin, s) {
                i = end + 1;
                continue;
            }
            if egui_ops {
                paint_ops(&sub, false, true, r, origin);
                i = end + 1;
                continue;
            }
        }
        if let Op::Path { .. } = op {
            // Paths are Skia's: a run of them is one texture.
            let end = i + ops[i..].iter().take_while(|o| matches!(o, Op::Path { .. })).count();
            super::paint_skia::layer(&ops[i..end], &[], &r.painter, origin, s);
            i = end;
            continue;
        }
        i += 1;
        // A leaf entirely outside what the painter shows (a PageView's next pages, what a list scrolled away) is not
        // drawn: egui would cull it at tessellation anyway, after its text and textures were made.
        if let Some(bounds) = leaf_bounds(op) {
            let margin = 32.0 * s;
            if !to_screen(bounds).expand(margin).intersects(r.painter.clip_rect()) {
                continue;
            }
        }
        match op {
            Op::ClipPush(rect) => {
                let saved = r.painter.clip_rect();
                frames.push(Frame::Clip(saved));
                r.painter.set_clip_rect(saved.intersect(to_screen(*rect)));
            }
            Op::ClipRRect { rect, radius, oval } => {
                // Captured: the shapes inside are cut to the shape once tessellated.
                let saved = r.painter.clip_rect();
                let rc = to_screen(*rect);
                let poly = if *oval { oval_polygon(rc) } else { rrect_polygon(rc, radius.map(|v| v as f32 * s)) };
                frames.push(Frame::Capture { start: capture_start(&r.painter), saved, clip: Some(poly), transform: None, effect: Shading::None });
                r.painter.set_clip_rect(saved.intersect(rc));
            }
            Op::TransformPush(m) => {
                // Captured: the shapes inside are moved once tessellated, and the outside's clip applies after.
                let saved = r.painter.clip_rect();
                let screen = screen_matrix(super::tree::to3(*m), origin, s);
                frames.push(Frame::Capture { start: capture_start(&r.painter), saved, clip: None, transform: Some(screen), effect: Shading::None });
                r.painter.set_clip_rect(egui::Rect::EVERYTHING);
            }
            Op::PerspectivePush(m) => {
                let saved = r.painter.clip_rect();
                let screen = screen_matrix(*m, origin, s);
                frames.push(Frame::Capture { start: capture_start(&r.painter), saved, clip: None, transform: Some(screen), effect: Shading::None });
                r.painter.set_clip_rect(egui::Rect::EVERYTHING);
            }
            Op::ShaderMaskPush { rect, gradient, blend } => {
                let saved = r.painter.clip_rect();
                let effect = Shading::Mask { gradient: gradient.clone(), rect: *rect, blend: *blend, origin, s };
                frames.push(Frame::Capture { start: capture_start(&r.painter), saved, clip: None, transform: None, effect });
            }
            Op::BlurPush { sigma_x, sigma_y } => {
                let saved = r.painter.clip_rect();
                let effect = Shading::Blur(*sigma_x as f32 * s, *sigma_y as f32 * s);
                frames.push(Frame::Capture { start: capture_start(&r.painter), saved, clip: None, transform: None, effect });
            }
            Op::ColorMatrixPush(m) => {
                let saved = r.painter.clip_rect();
                frames.push(Frame::Capture { start: capture_start(&r.painter), saved, clip: None, transform: None, effect: Shading::Color(*m) });
            }
            Op::OpacityPush(o) => {
                frames.push(Frame::Opacity(r.painter.opacity()));
                r.painter.multiply_opacity(*o as f32);
            }
            Op::ClipPop | Op::OpacityPop | Op::TransformPop | Op::ShaderMaskPop | Op::FilterPop => match frames.pop() {
                Some(Frame::Clip(c)) => r.painter.set_clip_rect(c),
                Some(Frame::Opacity(o)) => r.painter.set_opacity(o),
                Some(Frame::Capture { start, saved, clip, transform, effect }) => {
                    r.painter.set_clip_rect(saved);
                    capture(&r.painter, start, clip.as_deref(), transform, &effect);
                }
                Some(Frame::None) | None => {}
            },
            // In a layer Skia couldn't draw: nothing blurred behind (what is behind was drawn by egui).
            Op::BackdropPush { .. } => frames.push(Frame::None),
            op => paint_leaf(op, r, origin),
        }
    }
}

/// Draws a leaf op with egui.
fn paint_leaf(op: &Op, r: &mut Renderer, origin: egui::Pos2) {
    let s = r.s;
    let to_screen = |rc: Rect| egui::Rect::from_min_size(origin + vec2(rc.x as f32 * s, rc.y as f32 * s), vec2(rc.w as f32 * s, rc.h as f32 * s));
    let painter = r.painter.clone();
    match op {
            Op::Shadow { rect, radius, circle, shadow } => {
                let rc = to_screen(*rect);
                let cr = if *circle { CornerRadius::same((rc.width().min(rc.height()) / 2.0).min(255.0) as u8) } else { corner_radius(*radius, s) };
                let sh = egui::epaint::Shadow {
                    offset: [(shadow.dx as f32 * s).round().clamp(-128.0, 127.0) as i8, (shadow.dy as f32 * s).round().clamp(-128.0, 127.0) as i8],
                    blur: (shadow.blur_radius as f32 * s).clamp(0.0, 255.0) as u8,
                    spread: (shadow.spread_radius as f32 * s).clamp(0.0, 255.0) as u8,
                    color: argb(shadow.color),
                };
                painter.add(sh.as_shape(rc, cr));
            }
            Op::Fill { rect, radius, circle, color } => {
                let rc = to_screen(*rect);
                if *circle {
                    painter.circle_filled(rc.center(), rc.width().min(rc.height()) / 2.0, argb(*color));
                } else {
                    painter.rect_filled(rc, corner_radius(*radius, s), argb(*color));
                }
            }
            Op::Gradient { rect, radius, colors } => {
                let top = colors.first().copied().map(argb).unwrap_or(Color32::TRANSPARENT);
                let bottom = colors.last().copied().map(argb).unwrap_or(top);
                crate::render::gradient_rrect(&painter, to_screen(*rect), radius[0] as f32 * s, top, bottom);
            }
            Op::Border { rect, radius, circle, border } => {
                let rc = to_screen(*rect);
                let sides = [border.top, border.right, border.bottom, border.left];
                if *circle {
                    let w = border.top.width as f32 * s;
                    painter.circle_stroke(rc.center(), rc.width().min(rc.height()) / 2.0 - w / 2.0, Stroke::new(w, argb(border.top.color)));
                } else if sides.iter().all(|x| *x == sides[0]) {
                    if sides[0].width > 0.0 {
                        painter.rect_stroke(rc, corner_radius(*radius, s), Stroke::new(sides[0].width as f32 * s, argb(sides[0].color)), StrokeKind::Inside);
                    }
                } else {
                    // Each side on its own, inside the box (`BorderSide.strokeAlignInside`).
                    let side = |a: egui::Pos2, b: egui::Pos2, w: f64, c: u32| {
                        if w > 0.0 {
                            painter.line_segment([a, b], Stroke::new(w as f32 * s, argb(c)));
                        }
                    };
                    let (t, ri, bo, l) = (border.top.width as f32 * s / 2.0, border.right.width as f32 * s / 2.0, border.bottom.width as f32 * s / 2.0, border.left.width as f32 * s / 2.0);
                    side(pos2(rc.left(), rc.top() + t), pos2(rc.right(), rc.top() + t), border.top.width, border.top.color);
                    side(pos2(rc.right() - ri, rc.top()), pos2(rc.right() - ri, rc.bottom()), border.right.width, border.right.color);
                    side(pos2(rc.left(), rc.bottom() - bo), pos2(rc.right(), rc.bottom() - bo), border.bottom.width, border.bottom.color);
                    side(pos2(rc.left() + l, rc.top()), pos2(rc.left() + l, rc.bottom()), border.left.width, border.left.color);
                }
            }
            Op::Text { origin: o, lines } => {
                let at = origin + vec2(o.x as f32 * s, o.y as f32 * s);
                super::text::app::paint(lines, &painter, at, s);
            }
            Op::Hint { node, rect } => {
                r.draw_hint(node, to_screen(*rect));
            }
            Op::EmptyRoot { node, rect } => r.empty_hint(to_screen(*rect), node.kind.label()),
            Op::Widget { node, part, rect } => crate::widget::ui::paint_part(r, node, *part, to_screen(*rect)),
            Op::Dim { rect } => {
                painter.rect_filled(to_screen(*rect), CornerRadius::ZERO, Color32::from_rgba_unmultiplied(128, 128, 128, 90));
            }
            // The app (the preview, T6) shows Flutter's band in debug; the editor only with Canvas Settings › Show
            // Overflows (0x1e710e0: « as they will appear in Test Mode »).
            Op::OverflowBand { rect, axis, amount } if r.preview || r.rt.show_overflows => r.overflow_band(to_screen(*rect), *amount as f32 * s, *axis == Axis::Vertical),
            Op::OverflowBand { .. } => {}
            Op::ErrorHatch { rect } => hatch(&painter, to_screen(*rect).expand(0.5), s),
            Op::Glyph { rect, icon, size, color } => {
                let font = crate::render::atlas_safe_font(painter.ctx(), crate::editor::property::icon_picker::font(icon, *size as f32 * s));
                painter.text(to_screen(*rect).center(), egui::Align2::CENTER_CENTER, crate::render::icon_glyph(icon), font, argb(*color));
            }
            Op::Path { .. } => {}
            Op::Image { rect, source, fit, radius } => {
                let rc = to_screen(*rect);
                let radius = if radius.is_finite() { *radius as f32 * s } else { rc.width().min(rc.height()) / 2.0 };
                if rc.width() > 0.0 && rc.height() > 0.0 {
                    crate::render::media::paint_on_canvas(&painter, source, rc, *fit, radius);
                }
            }
            Op::Meshes(m) => {
                for mesh in &m.meshes {
                    let mut mesh = mesh.clone();
                    for v in &mut mesh.vertices {
                        v.pos = origin + vec2(v.pos.x * s, v.pos.y * s);
                    }
                    painter.add(egui::Shape::mesh(mesh));
                }
            }
            _ => {}
        }
}

/// A row-major 3 × 3 matrix of the root's dp as one of screen points (`origin + s × p`).
fn screen_matrix(m: [f64; 9], origin: egui::Pos2, s: f32) -> [f32; 9] {
    use super::tree::concat3;
    let s = s as f64;
    let (ox, oy) = (origin.x as f64, origin.y as f64);
    // T(origin) · S(s) · m · S(1 / s) · T(−origin)
    let inner = concat3(m, [1.0 / s, 0.0, -ox / s, 0.0, 1.0 / s, -oy / s, 0.0, 0.0, 1.0]);
    concat3([s, 0.0, ox, 0.0, s, oy, 0.0, 0.0, 1.0], inner).map(|v| v as f32)
}

fn capture_start(painter: &egui::Painter) -> usize {
    let layer = painter.layer_id();
    painter.ctx().graphics_mut(|g| g.entry(layer).next_idx().0)
}

/// The shapes painted since `start` in the painter's layer, taken out of it.
fn take_shapes(painter: &egui::Painter, start: usize) -> Vec<egui::epaint::ClippedShape> {
    let layer = painter.layer_id();
    painter.ctx().graphics_mut(|g| {
        let list = g.entry(layer);
        let end = list.next_idx().0;
        let shapes: Vec<_> = list.all_entries().skip(start).cloned().collect();
        for k in start..end {
            list.reset_shape(egui::layers::ShapeIdx(k));
        }
        shapes
    })
}

/// The shapes painted since `start` in the painter's layer, replaced by their tessellation cut to `clip`, moved by
/// `transform` (both on the screen) and changed by `effect`.
fn capture(painter: &egui::Painter, start: usize, clip: Option<&[egui::Pos2]>, transform: Option<[f32; 9]>, effect: &Shading) {
    let ctx = painter.ctx().clone();
    let shapes = take_shapes(painter, start);
    if shapes.is_empty() {
        return;
    }
    let primitives = ctx.tessellate(shapes, ctx.pixels_per_point());
    for p in primitives {
        let egui::epaint::Primitive::Mesh(mut mesh) = p.primitive else { continue };
        let bounds = mesh.calc_bounds();
        if p.clip_rect.is_finite() && !p.clip_rect.contains_rect(bounds) {
            let r = p.clip_rect;
            mesh = clip_mesh(&mesh, &[r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()]);
        }
        if let Some(poly) = clip {
            mesh = clip_mesh(&mesh, poly);
        }
        if let Some(m) = transform {
            if m[6] != 0.0 || m[7] != 0.0 {
                // With depth, a texture is still interpolated linearly inside each triangle: cut them small first.
                mesh = subdivide(&mesh, 8.0);
            }
            for v in &mut mesh.vertices {
                let (x, y) = (v.pos.x, v.pos.y);
                let w = (m[6] * x + m[7] * y + m[8]).max(1e-6);
                v.pos = pos2((m[0] * x + m[1] * y + m[2]) / w, (m[3] * x + m[4] * y + m[5]) / w);
            }
        }
        if mesh.is_empty() {
            continue;
        }
        match effect {
            Shading::None => {
                painter.add(egui::Shape::mesh(mesh));
            }
            Shading::Color(m) => {
                for v in &mut mesh.vertices {
                    v.color = color_matrix(m, v.color);
                }
                painter.add(egui::Shape::mesh(mesh));
            }
            Shading::Mask { gradient, rect, blend, origin, s } => {
                let mut mesh = subdivide(&mesh, 6.0);
                for v in &mut mesh.vertices {
                    let at = super::geom::Offset::new(((v.pos.x - origin.x) / s) as f64, ((v.pos.y - origin.y) / s) as f64);
                    v.color = mask(*blend, gradient_at(gradient, rect, at), v.color);
                }
                painter.add(egui::Shape::mesh(mesh));
            }
            Shading::Blur(sx, sy) => {
                // 4 × 4 copies over the box filter of the Gaussian's variance (half-width √3 σ), each with the opacity
                // that makes 16 of them over each other opaque at 98 %.
                let n = 4;
                let alpha = 1.0 - 0.02f32.powf(1.0 / (n * n) as f32);
                for i in 0..n {
                    for j in 0..n {
                        let f = |k: usize| (k as f32 + 0.5) / n as f32 * 2.0 - 1.0;
                        let d = vec2(f(i) * 3f32.sqrt() * sx, f(j) * 3f32.sqrt() * sy);
                        let mut copy = mesh.clone();
                        for v in &mut copy.vertices {
                            v.pos += d;
                            v.color = v.color.gamma_multiply(alpha);
                        }
                        painter.add(egui::Shape::mesh(copy));
                    }
                }
            }
        }
    }
}

/// `mesh` with each triangle cut into smaller ones (edges at most about `edge` points), colours and texture
/// coordinates interpolated.
fn subdivide(mesh: &egui::epaint::Mesh, edge: f32) -> egui::epaint::Mesh {
    let mut out = egui::epaint::Mesh::with_texture(mesh.texture_id);
    for tri in mesh.indices.chunks_exact(3) {
        let [a, b, c] = [0, 1, 2].map(|k| mesh.vertices[tri[k] as usize]);
        let longest = [(a.pos, b.pos), (b.pos, c.pos), (c.pos, a.pos)].iter().map(|(p, q)| (*q - *p).length()).fold(0.0f32, f32::max);
        let n = ((longest / edge).ceil() as usize).clamp(1, 32);
        if n == 1 {
            let base = out.vertices.len() as u32;
            out.vertices.extend([a, b, c]);
            out.indices.extend([base, base + 1, base + 2]);
            continue;
        }
        // The barycentric grid: row i (0…n) has n − i + 1 points.
        let base = out.vertices.len() as u32;
        let index = |i: usize, j: usize| base + (i * (2 * n + 3 - i) / 2 + j) as u32;
        for i in 0..=n {
            for j in 0..=n - i {
                out.vertices.push(barycentric(&a, &b, &c, i as f32 / n as f32, j as f32 / n as f32));
            }
        }
        for i in 0..n {
            for j in 0..n - i {
                out.indices.extend([index(i, j), index(i + 1, j), index(i, j + 1)]);
                if j + 1 < n - i {
                    out.indices.extend([index(i + 1, j), index(i + 1, j + 1), index(i, j + 1)]);
                }
            }
        }
    }
    out
}

/// The vertex at `a + u (b − a) + v (c − a)`, its colour and texture coordinates interpolated.
fn barycentric(a: &egui::epaint::Vertex, b: &egui::epaint::Vertex, c: &egui::epaint::Vertex, u: f32, v: f32) -> egui::epaint::Vertex {
    let w = 1.0 - u - v;
    let (ca, cb, cc) = (a.color.to_array(), b.color.to_array(), c.color.to_array());
    let ch = |k: usize| (ca[k] as f32 * w + cb[k] as f32 * u + cc[k] as f32 * v).round().clamp(0.0, 255.0) as u8;
    egui::epaint::Vertex {
        pos: pos2(a.pos.x * w + b.pos.x * u + c.pos.x * v, a.pos.y * w + b.pos.y * u + c.pos.y * v),
        uv: pos2(a.uv.x * w + b.uv.x * u + c.uv.x * v, a.uv.y * w + b.uv.y * u + c.uv.y * v),
        color: Color32::from_rgba_premultiplied(ch(0), ch(1), ch(2), ch(3)),
    }
}

/// A premultiplied colour through Flutter's `ColorFilter.matrix` (on the unpremultiplied colour, offsets in 0…255).
fn color_matrix(m: &[f64; 20], c: Color32) -> Color32 {
    let [r, g, b, a] = c.to_array().map(|v| v as f64);
    if a == 0.0 {
        return c;
    }
    let un = [r * 255.0 / a, g * 255.0 / a, b * 255.0 / a, a];
    let row = |k: usize| (m[k * 5] * un[0] + m[k * 5 + 1] * un[1] + m[k * 5 + 2] * un[2] + m[k * 5 + 3] * un[3] + m[k * 5 + 4]).clamp(0.0, 255.0);
    let (r, g, b, a) = (row(0), row(1), row(2), row(3));
    let p = |v: f64| (v * a / 255.0).round() as u8;
    Color32::from_rgba_premultiplied(p(r), p(g), p(b), a.round() as u8)
}

/// The colour (ARGB, unpremultiplied) of a `ShaderMask`'s gradient at `p` (root dp), its box being `rect`: `Gradient
/// .createShader(Offset.zero & size)` with its transform, clamped.
fn gradient_at(g: &ShaderGradient, rect: &Rect, p: super::geom::Offset) -> [f64; 4] {
    use super::tree::GradientKind;
    // The point in the box's coordinates, then back through the gradient's transform.
    let mut q = super::geom::Offset::new(p.x - rect.x, p.y - rect.y);
    if let Some([a, b, c, d, e, f]) = g.transform.map(|t| t.matrix(rect.w, rect.h)) {
        let det = a * d - b * c;
        if det.abs() > 1e-12 {
            let (x, y) = (q.x - e, q.y - f);
            q = super::geom::Offset::new((d * x - c * y) / det, (-b * x + a * y) / det);
        }
    }
    let within = |al: super::geom::Alignment| super::geom::Offset::new((al.x + 1.0) / 2.0 * rect.w, (al.y + 1.0) / 2.0 * rect.h);
    let t = match g.kind {
        GradientKind::Linear { begin, end } => {
            let (p0, p1) = (within(begin), within(end));
            let (dx, dy) = (p1.x - p0.x, p1.y - p0.y);
            let len = dx * dx + dy * dy;
            if len > 0.0 { ((q.x - p0.x) * dx + (q.y - p0.y) * dy) / len } else { 0.0 }
        }
        GradientKind::Radial { center, radius } => {
            let c = within(center);
            let r = radius * rect.w.min(rect.h);
            if r > 0.0 { ((q.x - c.x).powi(2) + (q.y - c.y).powi(2)).sqrt() / r } else { 0.0 }
        }
    }
    .clamp(0.0, 1.0);
    let n = g.colors.len();
    if n == 0 {
        return [0.0; 4];
    }
    let stops: Vec<f64> = g.stops.clone().unwrap_or_else(|| (0..n).map(|k| if n > 1 { k as f64 / (n - 1) as f64 } else { 0.0 }).collect());
    let argb = |c: u32| [(c >> 24 & 0xFF) as f64, (c >> 16 & 0xFF) as f64, (c >> 8 & 0xFF) as f64, (c & 0xFF) as f64];
    let k = stops.iter().position(|s| *s >= t).unwrap_or(n - 1);
    if k == 0 {
        return argb(g.colors[0]);
    }
    let (s0, s1) = (stops[k - 1], stops[k]);
    let f = if s1 > s0 { (t - s0) / (s1 - s0) } else { 1.0 };
    let (c0, c1) = (argb(g.colors[k - 1]), argb(g.colors[k]));
    [0, 1, 2, 3].map(|i| c0[i] + (c1[i] - c0[i]) * f)
}

/// A vertex's premultiplied colour under the gradient's colour `g` (ARGB, unpremultiplied) in the blend mode:
/// `modulate` (src × dst) or `srcATop` (src × dst.a + dst × (1 − src.a)).
fn mask(blend: MaskBlend, g: [f64; 4], c: Color32) -> Color32 {
    let ga = g[0] / 255.0;
    let src = [g[1] * ga, g[2] * ga, g[3] * ga, g[0]];
    let d = c.to_array().map(|v| v as f64);
    let out = match blend {
        MaskBlend::Modulate => [0, 1, 2, 3].map(|i| src[i] * d[i] / 255.0),
        MaskBlend::SrcATop => {
            let da = d[3] / 255.0;
            [src[0] * da + d[0] * (1.0 - ga), src[1] * da + d[1] * (1.0 - ga), src[2] * da + d[2] * (1.0 - ga), d[3]]
        }
    };
    let [r, g, b, a] = out.map(|v| v.round().clamp(0.0, 255.0) as u8);
    Color32::from_rgba_premultiplied(r, g, b, a)
}

/// A rounded rectangle as a convex polygon (8 segments a corner), clockwise on the screen.
fn rrect_polygon(rc: egui::Rect, r: [f32; 4]) -> Vec<egui::Pos2> {
    let half = rc.width().min(rc.height()) / 2.0;
    let r = r.map(|v| v.clamp(0.0, half));
    let corners = [
        (pos2(rc.left() + r[0], rc.top() + r[0]), r[0], 180.0f32),
        (pos2(rc.right() - r[1], rc.top() + r[1]), r[1], 270.0),
        (pos2(rc.right() - r[2], rc.bottom() - r[2]), r[2], 0.0),
        (pos2(rc.left() + r[3], rc.bottom() - r[3]), r[3], 90.0),
    ];
    let mut out = Vec::new();
    for (c, radius, from) in corners {
        if radius <= 0.0 {
            out.push(c);
            continue;
        }
        for k in 0..=8 {
            let a = (from + 90.0 * k as f32 / 8.0).to_radians();
            out.push(pos2(c.x + radius * a.cos(), c.y + radius * a.sin()));
        }
    }
    out
}

fn oval_polygon(rc: egui::Rect) -> Vec<egui::Pos2> {
    let c = rc.center();
    (0..64)
        .map(|k| {
            let a = (k as f32 / 64.0) * std::f32::consts::TAU + std::f32::consts::PI;
            pos2(c.x + rc.width() / 2.0 * a.cos(), c.y + rc.height() / 2.0 * a.sin())
        })
        .collect()
}

fn lerp_vertex(a: &egui::epaint::Vertex, b: &egui::epaint::Vertex, t: f32) -> egui::epaint::Vertex {
    let c = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    let (ca, cb) = (a.color.to_array(), b.color.to_array());
    egui::epaint::Vertex {
        pos: a.pos + (b.pos - a.pos) * t,
        uv: a.uv + (b.uv - a.uv) * t,
        color: Color32::from_rgba_premultiplied(c(ca[0], cb[0]), c(ca[1], cb[1]), c(ca[2], cb[2]), c(ca[3], cb[3])),
    }
}

/// The triangles of `mesh` cut to the convex polygon `poly` (Sutherland–Hodgman; colours and texture coordinates
/// interpolated).
fn clip_mesh(mesh: &egui::epaint::Mesh, poly: &[egui::Pos2]) -> egui::epaint::Mesh {
    let area: f32 = (0..poly.len())
        .map(|k| {
            let (p, q) = (poly[k], poly[(k + 1) % poly.len()]);
            p.x * q.y - q.x * p.y
        })
        .sum();
    let sign = if area >= 0.0 { 1.0 } else { -1.0 };
    let side = |p: egui::Pos2, a: egui::Pos2, b: egui::Pos2| sign * ((b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x));
    let mut out = egui::epaint::Mesh::with_texture(mesh.texture_id);
    for tri in mesh.indices.chunks_exact(3) {
        let mut pts: Vec<egui::epaint::Vertex> = tri.iter().map(|&i| mesh.vertices[i as usize]).collect();
        for k in 0..poly.len() {
            if pts.is_empty() {
                break;
            }
            let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
            let input = std::mem::take(&mut pts);
            for j in 0..input.len() {
                let (cur, prev) = (&input[j], &input[(j + input.len() - 1) % input.len()]);
                let (dc, dp) = (side(cur.pos, a, b), side(prev.pos, a, b));
                if (dc >= 0.0) != (dp >= 0.0) {
                    pts.push(lerp_vertex(prev, cur, dp / (dp - dc)));
                }
                if dc >= 0.0 {
                    pts.push(*cur);
                }
            }
        }
        if pts.len() >= 3 {
            let base = out.vertices.len() as u32;
            out.vertices.extend(pts.iter().copied());
            for k in 1..pts.len() as u32 - 1 {
                out.indices.extend([base, base + k, base + k + 1]);
            }
        }
    }
    out
}

/// Red diagonal hatching with a red outline (a box Flutter can't size).
fn hatch(painter: &egui::Painter, rc: egui::Rect, s: f32) {
    let rc = if rc.width() < 4.0 || rc.height() < 4.0 { egui::Rect::from_min_size(rc.min, rc.size().max(vec2(24.0 * s, 24.0 * s))) } else { rc };
    let red = Color32::from_rgb(0xE5, 0x39, 0x35);
    let clip = painter.with_clip_rect(rc.intersect(painter.clip_rect()));
    clip.rect_filled(rc, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(0xE5, 0x39, 0x35, 0x22));
    let step = 8.0 * s.max(0.5);
    let mut c = rc.left() + rc.top() - rc.height();
    while c < rc.right() + rc.bottom() {
        clip.line_segment([pos2(c - rc.top(), rc.top()), pos2(c - rc.bottom(), rc.bottom())], Stroke::new(1.0, red));
        c += step;
    }
    painter.rect_stroke(rc, CornerRadius::ZERO, Stroke::new(1.5, red), StrokeKind::Inside);
}

/// The `Placed` of the nodes the engine built, `origin` being the root's top left on the screen. Each takes its box under the `Align` (§ 3.5), cut to the scroll views around it
/// (what is scrolled out of view can't be hovered or picked), and its own scroll view's extent and axis.
pub fn placed(cx: &BuildCx, origin: egui::Pos2, s: f32, base_depth: usize) -> Vec<Placed> {
    let to_screen = |r: Rect| egui::Rect::from_min_size(origin + vec2(r.x as f32 * s, r.y as f32 * s), vec2(r.w as f32 * s, r.h as f32 * s));
    let finite = |r: &egui::Rect| r.min.x.is_finite() && r.min.y.is_finite() && r.max.x.is_finite() && r.max.y.is_finite();
    cx.nodes
        .iter()
        // A box its parent placed with an infinite extent (« BoxConstraints forces an infinite height », reported:
        // centred at ∞ / 2, from the end at ∞ − ∞ = NaN) is not painted (`paint_egui` culls it); it isn't placed
        // either: the editor hit, outlined and handled pages of a filled PageView at y = NaN.
        .filter_map(|n| {
            let rect = screen_rect(cx, n.placed, &to_screen);
            if !finite(&rect) { return None; }
            // An Expandable's hidden view is laid out but not seen: it can't be hovered, picked nor dropped on.
            if cx.tree.faded_out(n.placed) { return None; }
            let parts = n.parts.iter().map(|b| screen_rect(cx, *b, &to_screen)).map(|r| if finite(&r) { r } else { egui::Rect::from_min_size(rect.min, egui::Vec2::ZERO) }).collect();
            let (extent, horizontal) = scroll_of(cx, n.id, n.own);
            Some(Placed {
                id: n.id,
                kind: n.kind,
                rect,
                depth: base_depth + n.depth,
                in_component: n.in_component,
                scroll_extent: extent as f32,
                scroll_horizontal: horizontal,
                parts,
            })
        })
        .collect()
}

/// A box on the screen: under a transform, the bounding box of its moved corners; cut to the scroll views around it.
fn screen_rect(cx: &BuildCx, b: BoxId, to_screen: &dyn Fn(Rect) -> egui::Rect) -> egui::Rect {
    let size = cx.tree.size(b);
    let (at, size) = match cx.tree.transform_to_root(b) {
        None => (cx.tree.global_offset(b), size),
        Some(m) => {
            let pts = [(0.0, 0.0), (size.w, 0.0), (0.0, size.h), (size.w, size.h)].map(|(x, y)| super::tree::apply(m, Offset::new(x, y)));
            let (x0, y0) = pts.iter().fold((f64::INFINITY, f64::INFINITY), |a, p| (a.0.min(p.x), a.1.min(p.y)));
            let (x1, y1) = pts.iter().fold((f64::NEG_INFINITY, f64::NEG_INFINITY), |a, p| (a.0.max(p.x), a.1.max(p.y)));
            (Offset::new(x0, y0), super::geom::Size::new(x1 - x0, y1 - y0))
        }
    };
    let mut rect = to_screen(Rect::from_origin_size(at, size));
    if let Some(clip) = scroll_clip(cx, b) {
        rect = rect.intersect(to_screen(clip));
    }
    rect
}

/// The visible part of the scroll views around a box (dp from the root), if any.
pub fn scroll_clip(cx: &BuildCx, id: BoxId) -> Option<Rect> {
    let mut clip: Option<Rect> = None;
    let mut cur = cx.tree.node(id).parent;
    while let Some(a) = cur {
        let b = cx.tree.node(a);
        if matches!(b.prim, Prim::ScrollView { .. } | Prim::Viewport(_)) {
            let r = Rect::from_origin_size(cx.tree.global_offset(a), b.size);
            clip = Some(match clip {
                None => r,
                Some(c) => {
                    let (x0, y0) = (c.x.max(r.x), c.y.max(r.y));
                    Rect::new(x0, y0, (c.right().min(r.right()) - x0).max(0.0), (c.bottom().min(r.bottom()) - y0).max(0.0))
                }
            });
        }
        cur = b.parent;
    }
    clip
}

/// How far a node's scroll view scrolls and along which axis (horizontal = true): the one its `build` recorded,
/// else one at the top of its own composition.
fn scroll_of(cx: &BuildCx, node: u64, own: BoxId) -> (f64, bool) {
    let mut id = cx.scrolls.get(&node).copied().unwrap_or(own);
    loop {
        let b = cx.tree.node(id);
        match &b.prim {
            Prim::ScrollView { axis, .. } => return (b.scroll_extent, *axis == Axis::Horizontal),
            Prim::Viewport(v) => return (b.scroll_extent, v.axis == Axis::Horizontal),
            Prim::IntrinsicHeight | Prim::IntrinsicWidth { .. } | Prim::Proxy => match b.children.first() {
                Some(c) => id = *c,
                None => return (0.0, false),
            },
            _ => return (0.0, false),
        }
    }
}

#[cfg(test)]
mod fallback_tests {
    use super::*;
    use egui::epaint::{Mesh, Vertex};

    fn triangle(color: Color32) -> Mesh {
        let mut m = Mesh::default();
        for p in [pos2(0.0, 0.0), pos2(40.0, 0.0), pos2(0.0, 40.0)] {
            m.vertices.push(Vertex { pos: p, uv: egui::epaint::WHITE_UV, color });
        }
        m.indices.extend([0, 1, 2]);
        m
    }

    fn area(m: &Mesh) -> f32 {
        m.indices.chunks_exact(3).map(|t| {
            let [a, b, c] = [0, 1, 2].map(|k| m.vertices[t[k] as usize].pos);
            ((b - a).x * (c - a).y - (b - a).y * (c - a).x).abs() / 2.0
        }).sum()
    }

    /// Cut small, a triangle keeps its area and its corners; no edge is longer than asked (about).
    #[test]
    fn subdivide_keeps_the_triangle() {
        let m = subdivide(&triangle(Color32::RED), 8.0);
        assert!((area(&m) - 800.0).abs() < 1e-2, "{}", area(&m));
        assert_eq!(m.indices.len() / 3, 64);
        assert!(m.vertices.iter().any(|v| v.pos == pos2(40.0, 0.0)) && m.vertices.iter().all(|v| v.color == Color32::RED));
    }

    /// The egui stand-ins match Skia's layers at the vertices: a desaturating matrix on a premultiplied colour, the
    /// shimmer's gradient (`srcATop`) where the band passes and where it doesn't.
    #[test]
    fn shading_matches_the_layers() {
        let grey = [0.33, 0.59, 0.11, 0.0, 0.0, 0.33, 0.59, 0.11, 0.0, 0.0, 0.33, 0.59, 0.11, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0];
        assert_eq!(color_matrix(&grey, Color32::from_rgba_premultiplied(128, 0, 0, 128)), Color32::from_rgba_premultiplied(42, 42, 42, 128));
        let g = ShaderGradient {
            kind: super::super::tree::GradientKind::Linear { begin: super::super::geom::Alignment::CENTER_LEFT, end: super::super::geom::Alignment::CENTER_RIGHT },
            colors: vec![0x00FF_FFFF, 0xFFFF_FFFF, 0x00FF_FFFF],
            stops: None,
            transform: Some(super::super::tree::Sweep { ratio: 0.5, angle: 30f64.to_radians(), scale: 1.0 }),
        };
        let r = Rect::new(0.0, 0.0, 40.0, 20.0);
        let centre = gradient_at(&g, &r, super::super::geom::Offset::new(20.0, 10.0));
        assert!(centre[0] > 250.0, "{centre:?}");
        assert_eq!(mask(MaskBlend::SrcATop, centre, Color32::RED).to_array()[1], centre[0].round() as u8);
        let swept = ShaderGradient { transform: Some(super::super::tree::Sweep { ratio: 0.0, angle: 30f64.to_radians(), scale: 1.0 }), ..g };
        assert_eq!(gradient_at(&swept, &r, super::super::geom::Offset::new(20.0, 10.0))[0], 0.0);
        assert_eq!(mask(MaskBlend::SrcATop, [0.0, 255.0, 255.0, 255.0], Color32::RED), Color32::RED);
    }
}
