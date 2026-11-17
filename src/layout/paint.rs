//! The paint step (conception § 3.7): the laid-out tree becomes a display list in dp (`display_list`), which a
//! backend draws; the egui backend (`paint_egui`) scales it by the zoom around the screen origin and hands the
//! widgets the new engine doesn't build to the old renderer. The `Placed` of each node (selection, drop, handles,
//! scroll) come from the boxes, never from a measure made again at paint.
//!
//! What egui can't draw — a transform, a rounded or oval clip, an opacity layer, a shader mask — is a *layer*: the
//! ops from its push to its pop are rasterized together by Skia (`paint_skia`, Flutter's own painter: the same
//! anti-aliased clips, `saveLayer` opacity, blurred shadows) into a texture drawn by egui. A layer holding a widget
//! of the old renderer (or another op Skia doesn't draw) is captured instead: its egui shapes are tessellated, then
//! clipped to the shape and transformed vertex by vertex (`capture`), its opacity applied shape by shape as before.

use super::build::{BuildCx, Special};
use super::geom::{Axis, Offset, Rect};
use super::prim::Prim;
use super::text::TextLines;
use super::tree::{Border, BoxId, BoxShadow, BoxShape, DecorationPosition, Overflow, Paint, ShaderGradient, Transform};
use crate::model::Node;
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
    TransformPop,
    /// `ShaderMaskLayer` (blend mode `modulate`): the ops up to its pop, then the gradient over `rect`.
    ShaderMaskPush { rect: Rect, gradient: ShaderGradient },
    ShaderMaskPop,
    /// The content of a widget the new engine sized, drawn by the old canvas in its box (`layout::reserved`,
    /// `layout::legacy::paint`).
    Reserved { node: Rc<Node>, rect: Rect, depth: usize },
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
    Image { rect: Rect, source: String, fit: crate::model::ImageFit, radius: f64 },
}

#[derive(Default, Clone)]
pub struct DisplayList {
    pub ops: Vec<Op>,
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
                ops.push(Op::Border { rect, radius, circle, border });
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
        Paint::Transform(tr) => {
            let m = tr.effective(at, b.size);
            if m != Transform::IDENTITY {
                out.ops.push(Op::TransformPush(m));
                after.push(Op::TransformPop);
            }
        }
        Paint::ShaderMask(g) => {
            out.ops.push(Op::ShaderMaskPush { rect, gradient: g.clone() });
            after.push(Op::ShaderMaskPop);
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
        Some(Special::Reserved(n, d)) => out.ops.push(Op::Reserved { node: n.clone(), rect, depth: *d }),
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
        Op::ClipRRect { .. } | Op::ShaderMaskPush { .. } => true,
        Op::TransformPush(m) => *m != Transform::IDENTITY,
        _ => false,
    }
}

pub(super) fn is_push(op: &Op) -> bool {
    matches!(op, Op::ClipPush(_) | Op::ClipRRect { .. } | Op::OpacityPush(_) | Op::TransformPush(_) | Op::ShaderMaskPush { .. })
}

pub(super) fn is_pop(op: &Op) -> bool {
    matches!(op, Op::ClipPop | Op::OpacityPop | Op::TransformPop | Op::ShaderMaskPop)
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
}

#[cfg(test)]
fn record_texts(list: &DisplayList, ctx: &egui::Context, to_screen: &dyn Fn(Rect) -> egui::Rect) {
    let key = (super::text::app::context_token(ctx), ctx.cumulative_pass_nr());
    PAINTED.with(|p| {
        let mut p = p.borrow_mut();
        if (p.0, p.1) != key {
            *p = (key.0, key.1, Vec::new());
        }
        for op in &list.ops {
            if let Op::Text { origin, lines } = op {
                if let Some(l) = lines.as_any().downcast_ref::<crate::text_engine::skia::SkiaLines>() {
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
/// for the pushes and pops, and for a reserved content (the `Placed` of the children it draws are wanted, cut).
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
        _ => None,
    }
}

/// What a pop undoes in the egui backend.
enum Frame {
    Clip(egui::Rect),
    Opacity(f32),
    /// Shapes from `start` (in the painter's layer) to the pop, cut to `clip` (a convex polygon on the screen) and/or
    /// moved by `transform` (on the screen) once tessellated, then drawn within `saved`.
    Capture { start: usize, saved: egui::Rect, clip: Option<Vec<egui::Pos2>>, transform: Option<[f32; 6]> },
    None,
}

/// Draws the list with the old renderer's painter, `origin` being the root's top left on the screen, at its zoom.
pub fn paint_egui(list: &DisplayList, r: &mut Renderer, origin: egui::Pos2) {
    let s = r.s;
    let to_screen = |rc: Rect| egui::Rect::from_min_size(origin + vec2(rc.x as f32 * s, rc.y as f32 * s), vec2(rc.w as f32 * s, rc.h as f32 * s));
    #[cfg(test)]
    record_texts(list, r.painter.ctx(), &to_screen);
    let mut frames: Vec<Frame> = Vec::new();
    let ops = &list.ops;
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
        if is_layer(op) {
            let end = matching_pop(ops, i);
            if super::paint_skia::layer(&ops[i..=end], &r.painter, origin, s) {
                i = end + 1;
                continue;
            }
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
                frames.push(Frame::Capture { start: capture_start(&r.painter), saved, clip: Some(poly), transform: None });
                r.painter.set_clip_rect(saved.intersect(rc));
            }
            Op::TransformPush(m) => {
                // Captured: the shapes inside are moved once tessellated, and the outside's clip applies after.
                let saved = r.painter.clip_rect();
                let screen = screen_matrix(*m, origin, s);
                frames.push(Frame::Capture { start: capture_start(&r.painter), saved, clip: None, transform: Some(screen) });
                r.painter.set_clip_rect(egui::Rect::EVERYTHING);
            }
            Op::ShaderMaskPush { .. } => frames.push(Frame::None),
            Op::OpacityPush(o) => {
                frames.push(Frame::Opacity(r.painter.opacity()));
                r.painter.multiply_opacity(*o as f32);
            }
            Op::ClipPop | Op::OpacityPop | Op::TransformPop | Op::ShaderMaskPop => match frames.pop() {
                Some(Frame::Clip(c)) => r.painter.set_clip_rect(c),
                Some(Frame::Opacity(o)) => r.painter.set_opacity(o),
                Some(Frame::Capture { start, saved, clip, transform }) => {
                    r.painter.set_clip_rect(saved);
                    capture(&r.painter, start, clip.as_deref(), transform);
                }
                Some(Frame::None) | None => {}
            },
            Op::Reserved { node, rect, depth } => {
                // The `Placed` of the children it draws (a table's cells) are cut to the clips around it (a table
                // scrolled out of its list's view).
                let before = r.out.len();
                super::legacy::paint::draw_reserved(r, node, to_screen(*rect), *depth);
                let clip = r.painter.clip_rect();
                for p in &mut r.out[before..] {
                    p.rect = p.rect.intersect(clip);
                }
            }
            Op::Hint { node, rect } => {
                r.draw_hint(node, to_screen(*rect));
            }
            Op::EmptyRoot { node, rect } => r.empty_hint(to_screen(*rect), node.kind.label()),
            Op::Widget { node, part, rect } => crate::widgets::paint_part(r, node, *part, to_screen(*rect)),
            Op::Dim { rect } => {
                painter.rect_filled(to_screen(*rect), CornerRadius::ZERO, Color32::from_rgba_unmultiplied(128, 128, 128, 90));
            }
            // The app (the preview, T6) shows Flutter's band in debug; the editor only with Canvas Settings › Show
            // Overflows (0x1e710e0: « as they will appear in Test Mode »).
            Op::OverflowBand { rect, axis, amount } if r.preview || r.rt.show_overflows => r.overflow_band(to_screen(*rect), *amount as f32 * s, *axis == Axis::Vertical),
            Op::OverflowBand { .. } => {}
            Op::ErrorHatch { rect } => hatch(&painter, to_screen(*rect).expand(0.5), s),
            Op::Glyph { rect, icon, size, color } => {
                let font = crate::icon_picker::font(icon, *size as f32 * s);
                painter.text(to_screen(*rect).center(), egui::Align2::CENTER_CENTER, crate::render::icon_glyph(icon), font, argb(*color));
            }
            Op::Image { rect, source, fit, radius } => {
                let rc = to_screen(*rect);
                let radius = if radius.is_finite() { *radius as f32 * s } else { rc.width().min(rc.height()) / 2.0 };
                if rc.width() > 0.0 && rc.height() > 0.0 {
                    crate::media::paint_on_canvas(&painter, source, rc, *fit, radius);
                }
            }
        }
    }
}

/// A matrix of the root's dp as a matrix of screen points (`origin + s × p`).
fn screen_matrix(m: [f64; 6], origin: egui::Pos2, s: f32) -> [f32; 6] {
    let s = s as f64;
    let (ox, oy) = (origin.x as f64, origin.y as f64);
    // T(origin) · S(s) · m · S(1 / s) · T(−origin)
    let inner = super::tree::concat(m, [1.0 / s, 0.0, 0.0, 1.0 / s, -ox / s, -oy / s]);
    super::tree::concat([s, 0.0, 0.0, s, ox, oy], inner).map(|v| v as f32)
}

fn capture_start(painter: &egui::Painter) -> usize {
    let layer = painter.layer_id();
    painter.ctx().graphics_mut(|g| g.entry(layer).next_idx().0)
}

/// The shapes painted since `start` in the painter's layer, replaced by their tessellation cut to `clip` and moved
/// by `transform` (both on the screen).
fn capture(painter: &egui::Painter, start: usize, clip: Option<&[egui::Pos2]>, transform: Option<[f32; 6]>) {
    let ctx = painter.ctx().clone();
    let layer = painter.layer_id();
    let shapes: Vec<egui::epaint::ClippedShape> = ctx.graphics_mut(|g| {
        let list = g.entry(layer);
        let end = list.next_idx().0;
        let shapes: Vec<_> = list.all_entries().skip(start).cloned().collect();
        for k in start..end {
            list.reset_shape(egui::layers::ShapeIdx(k));
        }
        shapes
    });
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
        if let Some([a, b, c, d, e, f]) = transform {
            for v in &mut mesh.vertices {
                let (x, y) = (v.pos.x, v.pos.y);
                v.pos = pos2(a * x + c * y + e, b * x + d * y + f);
            }
        }
        if !mesh.is_empty() {
            painter.add(egui::Shape::mesh(mesh));
        }
    }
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

/// The `Placed` of the nodes the engine built (a reserved content adds those of the children it draws), `origin` being the
/// root's top left on the screen. Each takes its box under the `Align` (§ 3.5), cut to the scroll views around it
/// (what is scrolled out of view can't be hovered or picked), and its own scroll view's extent and axis.
pub fn placed(cx: &BuildCx, origin: egui::Pos2, s: f32, base_depth: usize) -> Vec<Placed> {
    let to_screen = |r: Rect| egui::Rect::from_min_size(origin + vec2(r.x as f32 * s, r.y as f32 * s), vec2(r.w as f32 * s, r.h as f32 * s));
    // A reserved content's box is its widget's only part (where the old drawing puts what the preview hits: a
    // calendar's days, a player's controls).
    let reserved: HashMap<u64, BoxId> = cx.special.iter().filter_map(|(b, sp)| match sp {
        Special::Reserved(n, _) => Some((n.id, *b)),
        _ => None,
    }).collect();
    cx.nodes
        .iter()
        .map(|n| {
            let rect = screen_rect(cx, n.placed, &to_screen);
            let parts = match (n.parts.is_empty(), reserved.get(&n.id)) {
                (true, Some(b)) => vec![screen_rect(cx, *b, &to_screen)],
                _ => n.parts.iter().map(|b| screen_rect(cx, *b, &to_screen)).collect(),
            };
            let (extent, horizontal) = scroll_of(cx, n.id, n.own);
            Placed {
                id: n.id,
                kind: n.kind,
                rect,
                depth: base_depth + n.depth,
                in_component: n.in_component,
                scroll_extent: extent as f32,
                scroll_horizontal: horizontal,
                parts,
            }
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
