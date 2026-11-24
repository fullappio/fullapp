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
///
/// `perspective` is the bottom row `[g, h]` of a projective `Matrix4` seen in the plane (x' = (a·x + c·y + e) / w,
/// w = g·x + h·y + 1, around the same pivot): a flip_card face turned by `rotateY` under `setEntry(3, 2, 0.001)`, a
/// flutter_animate flip or tilt. It moves the box `getRect` measures (`BoxTree::global_rect`) and the paint
/// ([`Transform::effective_projective`], drawn by Skia with its depth).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Transform {
    pub matrix: [f64; 6],
    pub origin: Offset,
    pub alignment: Option<Alignment>,
    pub perspective: [f64; 2],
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
        Transform { matrix: [cos, sin, -sin, cos, 0.0, 0.0], origin: Offset::ZERO, alignment: Some(alignment), perspective: [0.0; 2] }
    }

    /// `Transform.scale(scaleX:, scaleY:, alignment:)`.
    pub fn scale(sx: f64, sy: f64, alignment: Alignment) -> Transform {
        Transform { matrix: [sx, 0.0, 0.0, sy, 0.0, 0.0], origin: Offset::ZERO, alignment: Some(alignment), perspective: [0.0; 2] }
    }

    /// `Transform.translate(offset:)`.
    pub fn translate(dx: f64, dy: f64) -> Transform {
        Transform { matrix: [1.0, 0.0, 0.0, 1.0, dx, dy], origin: Offset::ZERO, alignment: None, perspective: [0.0; 2] }
    }

    /// `Matrix4.identity()..setEntry(3, 2, depth)..rotateX(x)..rotateY(y)` about `alignment`, seen in the plane (a point
    /// `(x, y, 0)`: `rotateY` gives `(cos y · x, y, −sin y · x)`, `rotateX` then `(…, cos x · y + sin x sin y · x, sin x · y
    /// − cos x sin y · x)`, `w = 1 + depth · z`): flutter_animate's tilt and two-axis flip (`FullAnimatedWidget`'s
    /// `CustomEffect`), and with `y = 0` its `FlipEffect` (`rotateX(value × π)` under an entry (3, 2) of 0.002).
    pub fn tilt(x: f64, y: f64, depth: f64, alignment: Alignment) -> Transform {
        // A turn that ends whole (sin(2π) ≈ −2.4e-16) leaves no depth behind.
        let snap = |v: f64| if v.abs() < 1e-12 { 0.0 } else { v };
        let (sx, cx, sy, cy) = (snap(x.sin()), snap(x.cos()), snap(y.sin()), snap(y.cos()));
        Transform { matrix: [cy, sx * sy, 0.0, cx, 0.0, 0.0], origin: Offset::ZERO, alignment: Some(alignment), perspective: [snap(-depth * cx * sy), snap(depth * sx)] }
    }

    /// The whole transform (perspective included) in the coordinates of the box's parent, the box being at `at` with
    /// `size`: the row-major 3 × 3 matrix `T(pivot) · [a c e; b d f; g h 1] · T(−pivot)`.
    pub fn effective_projective(&self, at: Offset, size: super::geom::Size) -> [f64; 9] {
        let mut pivot = self.origin;
        if let Some(a) = self.alignment {
            pivot = pivot.plus(a.along_offset(Offset::new(size.w, size.h)));
        }
        let (px, py) = (at.x + pivot.x, at.y + pivot.y);
        let [a, b, c, d, e, f] = self.matrix;
        let [g, h] = self.perspective;
        let m = [a, c, e, b, d, f, g, h, 1.0];
        concat3(concat3([1.0, 0.0, px, 0.0, 1.0, py, 0.0, 0.0, 1.0], m), [1.0, 0.0, -px, 0.0, 1.0, -py, 0.0, 0.0, 1.0])
    }

    /// `Matrix4.identity()..setEntry(3, 2, depth)..rotateY(angle)` (`rotateX` when `vertical`) about `alignment`: the
    /// turn of a flip_card face (flip_card.dart `AnimationCard`).
    pub fn turn(angle: f64, depth: f64, vertical: bool, alignment: Alignment) -> Transform {
        let (sin, cos) = (angle.sin(), angle.cos());
        let (matrix, perspective) = if vertical { ([1.0, 0.0, 0.0, cos, 0.0, 0.0], [0.0, depth * sin]) } else { ([cos, 0.0, 0.0, 1.0, 0.0, 0.0], [-depth * sin, 0.0]) };
        Transform { matrix, origin: Offset::ZERO, alignment: Some(alignment), perspective }
    }

    /// A point of the box (in its parent's coordinates, the box being at `at` with `size`) moved by the whole
    /// transform, perspective included.
    pub fn project(&self, at: Offset, size: super::geom::Size, p: Offset) -> Offset {
        let mut pivot = self.origin;
        if let Some(a) = self.alignment {
            pivot = pivot.plus(a.along_offset(Offset::new(size.w, size.h)));
        }
        let (px, py) = (at.x + pivot.x, at.y + pivot.y);
        let (x, y) = (p.x - px, p.y - py);
        let [a, b, c, d, e, f] = self.matrix;
        let w = self.perspective[0] * x + self.perspective[1] * y + 1.0;
        Offset::new((a * x + c * y + e) / w + px, (b * x + d * y + f) / w + py)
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

/// `m1 · m2` of row-major 3 × 3 matrices (m2 applied first).
pub fn concat3(m1: [f64; 9], m2: [f64; 9]) -> [f64; 9] {
    let mut out = [0.0; 9];
    for r in 0..3 {
        for c in 0..3 {
            out[r * 3 + c] = (0..3).map(|k| m1[r * 3 + k] * m2[k * 3 + c]).sum();
        }
    }
    out
}

/// An affine `[a, b, c, d, e, f]` as a row-major 3 × 3 matrix.
pub fn to3(m: [f64; 6]) -> [f64; 9] {
    let [a, b, c, d, e, f] = m;
    [a, c, e, b, d, f, 0.0, 0.0, 1.0]
}

/// A point moved by a row-major 3 × 3 matrix (divided by its `w`, kept above 0: a point behind the eye lands far).
pub fn apply3(m: [f64; 9], p: Offset) -> Offset {
    let w = (m[6] * p.x + m[7] * p.y + m[8]).max(1e-6);
    Offset::new((m[0] * p.x + m[1] * p.y + m[2]) / w, (m[3] * p.x + m[4] * p.y + m[5]) / w)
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
    /// `Gradient.transform`: flutter_animate's `_SweepingGradientTransform`, its matrix made for the box the gradient
    /// is created on (`Sweep::matrix`).
    pub transform: Option<Sweep>,
}

/// flutter_animate's `_SweepingGradientTransform(ratio:, angle:, scale:)` (ShimmerEffect).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Sweep {
    pub ratio: f64,
    pub angle: f64,
    pub scale: f64,
}

impl Sweep {
    /// `transform(Offset.zero & size)` as an affine matrix: `T(c − M·c) · M · T(range × (ratio − 0.5), 0)`, `M =
    /// rotateZ(angle) · scale(r / w × scale)`, `r = |cos a · w| + |sin a · h|`, `range = w (1 + scale) / scale`, `c` the
    /// box's centre (widths and heights at least 0.01).
    pub fn matrix(&self, w: f64, h: f64) -> [f64; 6] {
        let (w, h) = (w.max(0.01), h.max(0.01));
        let r = (self.angle.cos() * w).abs() + (self.angle.sin() * h).abs();
        let k = r / w * self.scale;
        let m = [self.angle.cos() * k, self.angle.sin() * k, -self.angle.sin() * k, self.angle.cos() * k, 0.0, 0.0];
        let range = w * (1.0 + self.scale) / self.scale;
        let c = Offset::new(w * 0.5, h * 0.5);
        let loc = apply(m, c);
        concat(concat([1.0, 0.0, 0.0, 1.0, c.x - loc.x, c.y - loc.y], m), [1.0, 0.0, 0.0, 1.0, range * (self.ratio - 0.5), 0.0])
    }
}

/// The blend mode of a `ShaderMask`'s gradient over its child.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum MaskBlend {
    /// simple_gradient_text's `GradientText`.
    #[default]
    Modulate,
    /// flutter_animate's `ShimmerEffect`.
    SrcATop,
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
    /// `RenderShaderMask`: the subtree, then the gradient over the box in the blend mode.
    ShaderMask(ShaderGradient, MaskBlend),
    /// `ImageFiltered(imageFilter: ImageFilter.blur(sigmaX:, sigmaY:, tileMode: TileMode.decal))`: the subtree blurred.
    Blur { sigma_x: f64, sigma_y: f64 },
    /// `ColorFiltered(colorFilter: ColorFilter.matrix(…))`: the 4 × 5 row-major matrix, the offsets in 0…255 as
    /// Flutter takes them, applied to the subtree's unpremultiplied colours.
    ColorMatrix([f64; 20]),
    /// `BackdropFilter(filter: ImageFilter.blur(…))`: what is painted behind the box, within the clip around it,
    /// blurred, then the subtree.
    Backdrop { sigma_x: f64, sigma_y: f64 },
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
    /// Real layouts under way with constraints that force an infinite size (`prim::layout`): only the outermost is
    /// reported, as Flutter stops at it.
    pub(crate) forcing_infinite: usize,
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
    /// Whether the box is under a `FadeTransition` faded out: an Expandable's hidden view, in the tree but not seen.
    pub fn faded_out(&self, id: BoxId) -> bool {
        let mut cur = self.nodes[id.index()].parent;
        while let Some(c) = cur {
            let n = &self.nodes[c.index()];
            if matches!(n.paint, Paint::Opacity(o) if o <= 0.0) && n.origin.flutter == "FadeTransition" { return true; }
            cur = n.parent;
        }
        false
    }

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
    fn perspective_above(&self, id: BoxId) -> bool {
        let mut cur = self.nodes[id.index()].parent;
        while let Some(c) = cur {
            if let Paint::Transform(tr) = &self.nodes[c.index()].paint {
                if tr.perspective != [0.0; 2] {
                    return true;
                }
            }
            cur = self.nodes[c.index()].parent;
        }
        false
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
    /// A point of a box in the root's coordinates, through every transform above it (perspective included).
    fn project_to_root(&self, id: BoxId, mut p: Offset) -> Offset {
        let mut cur = id;
        while let Some(parent) = self.nodes[cur.index()].parent {
            p = p.plus(self.nodes[cur.index()].offset);
            let n = &self.nodes[parent.index()];
            if let Paint::Transform(tr) = &n.paint {
                p = tr.project(Offset::ZERO, n.size, p);
            }
            cur = parent;
        }
        p
    }
    /// `tester.getRect`: the box's top-left and bottom-right corners moved to the root (a `Rect.fromPoints`).
    pub fn global_rect(&self, id: BoxId) -> super::geom::Rect {
        let size = self.nodes[id.index()].size;
        let (p, q) = match self.transform_to_root(id) {
            Some(_) if self.perspective_above(id) => (self.project_to_root(id, Offset::ZERO), self.project_to_root(id, Offset::new(size.w, size.h))),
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
