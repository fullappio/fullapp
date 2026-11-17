//! The paint step (conception § 3.7): the laid-out tree becomes a display list in dp (`display_list`), which a
//! backend draws; the egui backend (`paint_egui`) scales it by the zoom around the screen origin and hands the
//! widgets the new engine doesn't build to the old renderer. The `Placed` of each node (selection, drop, handles,
//! scroll) come from the boxes, never from a measure made again at paint.

use super::build::{BuildCx, Special};
use super::geom::{Axis, Offset, Rect};
use super::prim::Prim;
use super::text::TextLines;
use super::tree::{Border, BoxId, BoxShadow, BoxShape, DecorationPosition, Overflow, Paint};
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
    ClipPush(Rect),
    ClipPop,
    OpacityPush(f64),
    OpacityPop,
    /// A widget the old renderer draws (with its subtree) at this depth of the widget tree.
    Legacy { node: Rc<Node>, rect: Rect, depth: usize },
    Hint { node: Rc<Node>, rect: Rect },
    EmptyRoot { node: Rc<Node>, rect: Rect },
    Dim { rect: Rect },
    /// Flutter's debug overflow indicator on a Flex (`RBox.overflow`).
    OverflowBand { rect: Rect, axis: Axis, amount: f64 },
    /// A constraint error of Flutter (conception § 3.8): hatched in red.
    ErrorHatch { rect: Rect },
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
    let depth: HashMap<BoxId, usize> = cx.nodes.iter().filter(|n| n.legacy).map(|n| (n.own, n.depth)).collect();
    // A node's error is hatched over its selection box.
    let placed_of: HashMap<u64, BoxId> = cx.nodes.iter().map(|n| (n.id, n.placed)).collect();
    let mut errors: HashMap<BoxId, ()> = HashMap::new();
    for e in &cx.tree.errors {
        let b = e.node.and_then(|n| placed_of.get(&n).copied()).unwrap_or(e.box_id);
        errors.insert(b, ());
    }
    let mut list = DisplayList::default();
    visit(cx, root, Offset::ZERO, &depth, &errors, &mut list);
    list
}

fn radii(r: Option<[f64; 4]>) -> [f64; 4] {
    r.unwrap_or([0.0; 4])
}

fn visit(cx: &BuildCx, id: BoxId, parent: Offset, depth: &HashMap<BoxId, usize>, errors: &HashMap<BoxId, ()>, out: &mut DisplayList) {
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
        Paint::Clip { .. } => {
            out.ops.push(Op::ClipPush(rect));
            after.push(Op::ClipPop);
        }
        Paint::Material { color, elevation, radius, circle } => {
            let radius = radii(*radius);
            if *elevation > 0.0 {
                let shadow = BoxShadow { color: 0x3300_0000, dx: 0.0, dy: *elevation, blur_radius: elevation * 2.0, spread_radius: 0.0 };
                out.ops.push(Op::Shadow { rect, radius, circle: *circle, shadow });
            }
            out.ops.push(Op::Fill { rect, radius, circle: *circle, color: *color });
        }
        Paint::Transform(_) | Paint::Hint | Paint::None => {}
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
        Some(Special::Legacy(n)) => out.ops.push(Op::Legacy { node: n.clone(), rect, depth: depth.get(&id).copied().unwrap_or(0) }),
        Some(Special::Hint(n)) => out.ops.push(Op::Hint { node: n.clone(), rect }),
        _ => {}
    }
    for c in &b.children {
        visit(cx, *c, at, depth, errors, out);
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

/// Draws the list with the old renderer's painter, `origin` being the root's top left on the screen, at its zoom.
pub fn paint_egui(list: &DisplayList, r: &mut Renderer, origin: egui::Pos2) {
    let s = r.s;
    let to_screen = |rc: Rect| egui::Rect::from_min_size(origin + vec2(rc.x as f32 * s, rc.y as f32 * s), vec2(rc.w as f32 * s, rc.h as f32 * s));
    let mut clips: Vec<egui::Rect> = Vec::new();
    let mut opacities: Vec<f32> = Vec::new();
    for op in &list.ops {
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
                clips.push(saved);
                r.painter.set_clip_rect(saved.intersect(to_screen(*rect)));
            }
            Op::ClipPop => {
                if let Some(c) = clips.pop() {
                    r.painter.set_clip_rect(c);
                }
            }
            Op::OpacityPush(o) => {
                opacities.push(r.painter.opacity());
                r.painter.multiply_opacity(*o as f32);
            }
            Op::OpacityPop => {
                if let Some(o) = opacities.pop() {
                    r.painter.set_opacity(o);
                }
            }
            Op::Legacy { node, rect, depth } => {
                // Its `Placed` are cut to the clips around it (a widget scrolled out of its list's view).
                let before = r.out.len();
                r.draw(node, to_screen(*rect), *depth);
                let clip = r.painter.clip_rect();
                for p in &mut r.out[before..] {
                    p.rect = p.rect.intersect(clip);
                }
            }
            Op::Hint { node, rect } => {
                r.draw_hint(node, to_screen(*rect));
            }
            Op::EmptyRoot { node, rect } => r.empty_hint(to_screen(*rect), node.kind.label()),
            Op::Dim { rect } => {
                painter.rect_filled(to_screen(*rect), CornerRadius::ZERO, Color32::from_rgba_unmultiplied(128, 128, 128, 90));
            }
            Op::OverflowBand { rect, axis, amount } => r.overflow_band(to_screen(*rect), *amount as f32 * s, *axis == Axis::Vertical),
            Op::ErrorHatch { rect } => hatch(&painter, to_screen(*rect).expand(0.5), s),
        }
    }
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

/// The `Placed` of the nodes the new engine built (the old renderer adds those it draws itself), `origin` being the
/// root's top left on the screen. Each takes its box under the `Align` (§ 3.5), cut to the scroll views around it
/// (what is scrolled out of view can't be hovered or picked), and its own scroll view's extent and axis.
pub fn placed(cx: &BuildCx, origin: egui::Pos2, s: f32, base_depth: usize) -> Vec<Placed> {
    let to_screen = |r: Rect| egui::Rect::from_min_size(origin + vec2(r.x as f32 * s, r.y as f32 * s), vec2(r.w as f32 * s, r.h as f32 * s));
    cx.nodes
        .iter()
        .filter(|n| !n.legacy)
        .map(|n| {
            let at = cx.tree.global_offset(n.placed);
            let size = cx.tree.size(n.placed);
            let mut rect = to_screen(Rect::from_origin_size(at, size));
            if let Some(clip) = scroll_clip(cx, n.placed) {
                rect = rect.intersect(to_screen(clip));
            }
            let (extent, horizontal) = scroll_of(cx, n.id, n.own);
            Placed {
                id: n.id,
                kind: n.kind,
                rect,
                depth: base_depth + n.depth,
                accepts: n.accepts,
                in_component: n.in_component,
                scroll_extent: extent as f32,
                scroll_horizontal: horizontal,
            }
        })
        .collect()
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
