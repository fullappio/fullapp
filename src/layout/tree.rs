//! The box tree (conception § 3.3): an arena of primitive render boxes, built by the lowering (`build`, step 3) or by
//! hand (the tests, `compose.rs`), then laid out by `prim::layout`. Inputs (`prim`, `children`, `parent_data`,
//! `paint`, `origin`) are written before layout; results (`constraints`, `size`, `offset`, `overflow`…) by it.

use super::geom::{Alignment, Axis, Constraints, Edges, Offset, Size};
use super::prim::{Intrinsic, Prim};
use super::text::TextLines;
use super::LayoutError;
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct BoxId(pub u32);

impl BoxId {
    pub fn index(self) -> usize {
        self.0 as usize
    }
}

/// `flex.dart` `FlexFit`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub enum FlexFit {
    #[default]
    Tight,
    Loose,
}

/// `stack.dart` `StackParentData` positioning (`Positioned`).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Positioned {
    pub left: Option<f64>,
    pub top: Option<f64>,
    pub right: Option<f64>,
    pub bottom: Option<f64>,
    pub width: Option<f64>,
    pub height: Option<f64>,
}

impl Positioned {
    /// `Positioned.fill`.
    pub const FILL: Positioned =
        Positioned { left: Some(0.0), top: Some(0.0), right: Some(0.0), bottom: Some(0.0), width: None, height: None };

    pub fn is_positioned(&self) -> bool {
        self.top.is_some()
            || self.right.is_some()
            || self.bottom.is_some()
            || self.left.is_some()
            || self.width.is_some()
            || self.height.is_some()
    }
    /// `StackParentData.positionedChildConstraints`.
    pub fn child_constraints(&self, stack: Size) -> Constraints {
        let w = match (self.left, self.right) {
            (Some(l), Some(r)) => Some(stack.w - r - l),
            _ => self.width,
        };
        let h = match (self.top, self.bottom) {
            (Some(t), Some(b)) => Some(stack.h - b - t),
            _ => self.height,
        };
        Constraints::tight_for(w.map(|w| w.max(0.0)), h.map(|h| h.max(0.0)))
    }
}

/// What a parent reads on its child: `FlexParentData` (`Expanded` / `Flexible` = `flex > 0`) and `StackParentData`.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct ParentData {
    /// `FlexParentData.flex`; 0 = not flexible (`null` in Flutter).
    pub flex: u32,
    pub fit: FlexFit,
    pub positioned: Positioned,
}

/// Which part of a widget a box comes from (conception § 3.5: the `Placed` rectangle is the box just under `Align`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Role {
    /// An enveloping wrapper of `Gen::node_inner` (padding, align_self, visibility…).
    Outer,
    /// The widget's own top box.
    #[default]
    Own,
    /// A box inside the widget's composition.
    Wrapper,
}

/// The node (and Flutter class) a box was lowered from; `flutter` names the Flutter widget or render object for the
/// structure test (T6a).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Origin {
    pub node: Option<u64>,
    pub role: Role,
    pub flutter: &'static str,
}

/// `painting/borders.dart` `BorderSide`.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct BorderSide {
    pub width: f64,
    pub color: u32,
    /// -1 inside (default), 0 center, 1 outside.
    pub stroke_align: f64,
}

impl BorderSide {
    pub fn solid(width: f64, color: u32) -> BorderSide {
        BorderSide { width, color, stroke_align: -1.0 }
    }
    /// `BorderSide.strokeInset` (borders.dart:303). A missing side is `BorderSide.none` = `default()` (width 0).
    pub fn stroke_inset(self) -> f64 {
        self.width * (1.0 - (1.0 + self.stroke_align) / 2.0)
    }
}

/// `painting/box_border.dart` `Border`.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Border {
    pub left: BorderSide,
    pub top: BorderSide,
    pub right: BorderSide,
    pub bottom: BorderSide,
}

impl Border {
    /// `Border.all`.
    pub fn all(width: f64, color: u32) -> Border {
        let s = BorderSide::solid(width, color);
        Border { left: s, top: s, right: s, bottom: s }
    }
    /// `Border.dimensions` (box_border.dart:512).
    pub fn dimensions(&self) -> Edges {
        Edges::ltrb(self.left.stroke_inset(), self.top.stroke_inset(), self.right.stroke_inset(), self.bottom.stroke_inset())
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum BoxShape {
    #[default]
    Rectangle,
    Circle,
}

/// `BoxShadow` (never affects layout).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct BoxShadow {
    pub color: u32,
    pub dx: f64,
    pub dy: f64,
    pub blur_radius: f64,
    pub spread_radius: f64,
}

/// `painting/box_decoration.dart` `BoxDecoration` (the parts the canvas paints; only `border` changes layout).
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Decoration {
    pub color: Option<u32>,
    pub border: Option<Border>,
    /// top-left, top-right, bottom-right, bottom-left.
    pub border_radius: Option<[f64; 4]>,
    pub shape: BoxShape,
    pub shadows: Vec<BoxShadow>,
    /// Linear gradient stops (ARGB) and its begin / end alignments, painted as is.
    pub gradient: Option<Vec<u32>>,
}

impl Decoration {
    /// `BoxDecoration.padding` = `border?.dimensions ?? EdgeInsets.zero` (box_decoration.dart:220): Container adds
    /// it to its padding (`_paddingIncludingDecoration`).
    pub fn padding(&self) -> Edges {
        self.border.map_or(Edges::ZERO, |b| b.dimensions())
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum DecorationPosition {
    #[default]
    Background,
    Foreground,
}

/// A 2D affine transform `[a, b, c, d, e, f]` (x' = a·x + c·y + e, y' = b·x + d·y + f) of `RenderTransform`, applied
/// around `origin` + `alignment.alongSize(size)` (`_effectiveTransform`; the alignment is resolved at paint, against
/// the box's size). The export's `Transform.rotate` / `.scale` (and flutter_animate's effects) turn around the
/// centre, `Transform.translate` has no alignment.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Transform {
    pub matrix: [f64; 6],
    pub origin: Offset,
    pub alignment: Option<Alignment>,
}

impl Transform {
    pub const IDENTITY: [f64; 6] = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

    /// `Transform.rotate(angle:, alignment:)` (`_computeRotation`: exact quarter turns when the sine is ±1 or the
    /// cosine −1).
    pub fn rotate(radians: f64, alignment: Alignment) -> Transform {
        let (sin, cos) = if radians == 0.0 {
            (0.0, 1.0)
        } else {
            let sin = radians.sin();
            if sin == 1.0 || sin == -1.0 {
                (sin, 0.0)
            } else {
                let cos = radians.cos();
                if cos == -1.0 { (0.0, -1.0) } else { (sin, cos) }
            }
        };
        Transform { matrix: [cos, sin, -sin, cos, 0.0, 0.0], origin: Offset::ZERO, alignment: Some(alignment) }
    }

    /// `Transform.scale(scaleX:, scaleY:, alignment:)`.
    pub fn scale(sx: f64, sy: f64, alignment: Alignment) -> Transform {
        Transform { matrix: [sx, 0.0, 0.0, sy, 0.0, 0.0], origin: Offset::ZERO, alignment: Some(alignment) }
    }

    /// `Transform.translate(offset:)`.
    pub fn translate(dx: f64, dy: f64) -> Transform {
        Transform { matrix: [1.0, 0.0, 0.0, 1.0, dx, dy], origin: Offset::ZERO, alignment: None }
    }

    /// The matrix in the coordinates of the box's parent, the box being at `at` with `size`.
    pub fn effective(&self, at: Offset, size: super::geom::Size) -> [f64; 6] {
        let mut pivot = self.origin;
        if let Some(a) = self.alignment {
            pivot = pivot.plus(a.along_offset(Offset::new(size.w, size.h)));
        }
        let (px, py) = (at.x + pivot.x, at.y + pivot.y);
        let [a, b, c, d, e, f] = self.matrix;
        [a, b, c, d, e + px - (a * px + c * py), f + py - (b * px + d * py)]
    }
}

/// `m1 · m2` (m2 applied first).
pub fn concat(m1: [f64; 6], m2: [f64; 6]) -> [f64; 6] {
    let [a1, b1, c1, d1, e1, f1] = m1;
    let [a2, b2, c2, d2, e2, f2] = m2;
    [a1 * a2 + c1 * b2, b1 * a2 + d1 * b2, a1 * c2 + c1 * d2, b1 * c2 + d1 * d2, a1 * e2 + c1 * f2 + e1, b1 * e2 + d1 * f2 + f1]
}

pub fn apply(m: [f64; 6], p: Offset) -> Offset {
    Offset::new(m[0] * p.x + m[2] * p.y + m[4], m[1] * p.x + m[3] * p.y + m[5])
}

/// The gradient of a `ShaderMask` (simple_gradient_text's `GradientText`): `LinearGradient(begin:, end:)` or
/// `RadialGradient(center:, radius:)` over the box, colours ARGB, stops evenly spread when `None`.
#[derive(Clone, PartialEq, Debug)]
pub struct ShaderGradient {
    pub kind: GradientKind,
    pub colors: Vec<u32>,
    pub stops: Option<Vec<f64>>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum GradientKind {
    Linear { begin: Alignment, end: Alignment },
    /// `radius` is a fraction of the box's shortest side.
    Radial { center: Alignment, radius: f64 },
}

/// The paint effect of a box (conception § 3.7); layout never reads it.
#[derive(Clone, PartialEq, Debug, Default)]
pub enum Paint {
    #[default]
    None,
    /// `RenderDecoratedBox`.
    Decoration(Decoration, DecorationPosition),
    /// `ColoredBox`.
    Color(u32),
    /// `RenderOpacity` / `RenderAnimatedOpacity`.
    Opacity(f64),
    /// `RenderTransform`.
    Transform(Transform),
    /// `ClipRect` / `ClipRRect` (radii) / `ClipOval` / `ClipPath` of a decoration.
    Clip { radius: Option<[f64; 4]>, oval: bool },
    /// `Material` / `PhysicalShape`: shape, elevation, color.
    Material { color: u32, elevation: f64, radius: Option<[f64; 4]>, circle: bool },
    /// `RenderShaderMask` (blend mode `modulate`): the subtree, then the gradient over the box.
    ShaderMask(ShaderGradient),
    /// The editor's hint for an empty widget (Builder mode only).
    Hint,
}

/// Why a box clips or paints the overflow band, decided by its layout (conception § 3.7).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Overflow {
    /// `RenderFlex._overflow` (> `precisionErrorTolerance`): yellow and black band, clip to the box.
    Flex { axis: Axis, amount: f64 },
    /// Stack / Wrap / scroll view content outside the box: clip (if the clip behavior is not `none`).
    Visual,
    /// `RenderParagraph`: clip (clip / ellipsis) or fade at the edge.
    Text { fade: bool },
}

/// The text laid out by a `Paragraph` box: what the paint step draws.
#[derive(Clone)]
pub struct TextLayout {
    pub lines: Arc<dyn TextLines>,
    /// `TextPainter.paintOffset` (alignment within the content width).
    pub paint_offset: Offset,
}

impl std::fmt::Debug for TextLayout {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "TextLayout {{ height: {}, paint_offset: {:?} }}", self.lines.height(), self.paint_offset)
    }
}

/// One primitive render box.
#[derive(Clone, Debug)]
pub struct RBox {
    pub prim: Prim,
    pub children: Vec<BoxId>,
    pub parent: Option<BoxId>,
    pub parent_data: ParentData,
    pub origin: Origin,
    pub paint: Paint,
    // ---- results of the last real layout ----
    pub constraints: Option<Constraints>,
    pub size: Size,
    /// Offset in the parent's coordinates (`BoxParentData.offset`; for a scroll view's child, its paint offset).
    pub offset: Offset,
    pub overflow: Option<Overflow>,
    /// Scroll views: `maxScrollExtent`.
    pub scroll_extent: f64,
    pub text: Option<TextLayout>,
}

impl RBox {
    pub fn new(prim: Prim) -> RBox {
        RBox {
            prim,
            children: Vec::new(),
            parent: None,
            parent_data: ParentData::default(),
            origin: Origin::default(),
            paint: Paint::None,
            constraints: None,
            size: Size::ZERO,
            offset: Offset::ZERO,
            overflow: None,
            scroll_extent: 0.0,
            text: None,
        }
    }
    pub fn has_size(&self) -> bool {
        self.constraints.is_some()
    }
}

#[derive(Default, Debug)]
pub(crate) struct Caches {
    pub intrinsics: HashMap<(BoxId, Intrinsic, u64), f64>,
    pub dry: HashMap<(BoxId, [u64; 4]), Size>,
    pub dry_baseline: HashMap<(BoxId, [u64; 4], bool), Option<f64>>,
}

/// The arena. Mutating a box through `node_mut` (or adding children) clears the memoised intrinsics and dry layouts,
/// like `markNeedsLayout` does in Flutter.
#[derive(Default, Debug)]
pub struct BoxTree {
    pub(crate) nodes: Vec<RBox>,
    pub(crate) caches: Caches,
    /// Constraint errors met by the last layouts (conception § 2.10, § 3.8), real layouts only.
    pub errors: Vec<LayoutError>,
}

impl BoxTree {
    pub fn new() -> BoxTree {
        BoxTree::default()
    }
    pub fn len(&self) -> usize {
        self.nodes.len()
    }
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }
    pub fn add(&mut self, b: RBox) -> BoxId {
        let id = BoxId(self.nodes.len() as u32);
        let children = b.children.clone();
        self.nodes.push(b);
        for c in children {
            self.nodes[c.index()].parent = Some(id);
        }
        self.invalidate();
        id
    }
    /// Adds a box with these children (in order).
    pub fn add_with(&mut self, prim: Prim, children: &[BoxId]) -> BoxId {
        let mut b = RBox::new(prim);
        b.children = children.to_vec();
        self.add(b)
    }
    pub fn push_child(&mut self, parent: BoxId, child: BoxId) {
        self.nodes[parent.index()].children.push(child);
        self.nodes[child.index()].parent = Some(parent);
        self.invalidate();
    }
    pub fn node(&self, id: BoxId) -> &RBox {
        &self.nodes[id.index()]
    }
    pub fn node_mut(&mut self, id: BoxId) -> &mut RBox {
        self.invalidate();
        &mut self.nodes[id.index()]
    }
    pub fn set_prim(&mut self, id: BoxId, prim: Prim) {
        self.node_mut(id).prim = prim;
    }
    pub fn set_parent_data(&mut self, id: BoxId, pd: ParentData) {
        self.node_mut(id).parent_data = pd;
    }
    pub fn size(&self, id: BoxId) -> Size {
        self.nodes[id.index()].size
    }
    pub fn offset(&self, id: BoxId) -> Offset {
        self.nodes[id.index()].offset
    }
    /// `getTransformTo(null)` when a `Transform` box is among the ancestors (the matrix from the box's coordinates to
    /// the root's); `None` when only offsets are (then [`Self::global_offset`] is the whole story).
    pub fn transform_to_root(&self, id: BoxId) -> Option<[f64; 6]> {
        let mut m = Transform::IDENTITY;
        let mut transformed = false;
        let mut cur = id;
        while let Some(parent) = self.nodes[cur.index()].parent {
            let o = self.nodes[cur.index()].offset;
            m = concat([1.0, 0.0, 0.0, 1.0, o.x, o.y], m);
            let p = &self.nodes[parent.index()];
            if let Paint::Transform(tr) = &p.paint {
                m = concat(tr.effective(Offset::ZERO, p.size), m);
                transformed = true;
            }
            cur = parent;
        }
        transformed.then_some(m)
    }
    /// `localToGlobal(Offset.zero)`: the sum of the offsets up to the root.
    pub fn global_offset(&self, id: BoxId) -> Offset {
        let mut o = Offset::ZERO;
        let mut cur = Some(id);
        while let Some(c) = cur {
            let n = &self.nodes[c.index()];
            if n.parent.is_some() {
                o = o.plus(n.offset);
            }
            cur = n.parent;
        }
        o
    }
    /// The box's rectangle in the root's coordinates as `WidgetTester.getRect` measures it: its top-left and
    /// bottom-right corners mapped through the offsets and the transforms (`Paint::Transform`) of its ancestors
    /// (`localToGlobal`), then `Rect.fromPoints` (not the bounding box: a rotated box spans its two corners).
    pub fn global_rect(&self, id: BoxId) -> super::geom::Rect {
        let size = self.nodes[id.index()].size;
        let (p, q) = match self.transform_to_root(id) {
            None => {
                let o = self.global_offset(id);
                (o, Offset::new(o.x + size.w, o.y + size.h))
            }
            Some(m) => (apply(m, Offset::ZERO), apply(m, Offset::new(size.w, size.h))),
        };
        let (l, r) = (p.x.min(q.x), p.x.max(q.x));
        let (t, b) = (p.y.min(q.y), p.y.max(q.y));
        super::geom::Rect::from_origin_size(Offset::new(l, t), Size::new(r - l, b - t))
    }
    pub fn children(&self, id: BoxId) -> &[BoxId] {
        &self.nodes[id.index()].children
    }
    pub(crate) fn invalidate(&mut self) {
        self.caches.intrinsics.clear();
        self.caches.dry.clear();
        self.caches.dry_baseline.clear();
    }
}
