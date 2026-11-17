//! Ports of Flutter's rendering tests (`packages/flutter/test/rendering/*`, Flutter 3.38.9): same inputs, same
//! expected numbers. Each Rust test names the Dart test it ports. Tests about painting, layers, semantics, hit
//! testing or `toString` dumps are not ported (nothing to compare in a layout engine without them).
//! `subtle.rs` holds the engine's own cases listed by the design (conception § 2).

mod box_constraints;
mod flex;
mod layers;
mod paragraph;
mod proxy;
mod stack;
mod subtle;
mod viewport;
mod wrap;

use super::geom::{Alignment, Constraints, Size, TextBaseline};
use super::prim::{layout_root, CustomBox, Intrinsic, LeafRule, Prim};
use super::tree::{BoxId, BoxTree, RBox};
use std::rc::Rc;

/// The test view of `TestRenderingFlutterBinding`: 800×600 logical pixels, tight.
pub(super) fn view() -> Constraints {
    Constraints::tight(Size::new(800.0, 600.0))
}

/// rendering_tester.dart `layout(box, constraints:, alignment:)`: with constraints, the box is put in
/// `RenderPositionedBox(alignment, RenderConstrainedBox(constraints, box))`; the root fills the 800×600 view.
/// Returns the root, to lay out again with `pump`.
pub(super) fn layout_with(t: &mut BoxTree, b: BoxId, constraints: Option<Constraints>, alignment: Alignment) -> BoxId {
    let root = match constraints {
        Some(c) => {
            let cb = t.add_with(Prim::ConstrainedBox(c), &[b]);
            t.add_with(Prim::Align { alignment, width_factor: None, height_factor: None }, &[cb])
        }
        None => b,
    };
    pump(t, root);
    root
}

pub(super) fn layout_box(t: &mut BoxTree, b: BoxId, constraints: Option<Constraints>) -> BoxId {
    layout_with(t, b, constraints, Alignment::CENTER)
}

/// `pumpFrame()`.
pub(super) fn pump(t: &mut BoxTree, root: BoxId) {
    layout_root(t, root, view());
}

pub(super) fn add(t: &mut BoxTree, prim: Prim, children: &[BoxId]) -> BoxId {
    t.add_with(prim, children)
}

/// `RenderConstrainedBox(additionalConstraints: c)` without child.
pub(super) fn cbox(t: &mut BoxTree, c: Constraints) -> BoxId {
    t.add_with(Prim::ConstrainedBox(c), &[])
}

/// `RenderConstrainedBox(BoxConstraints.tightFor(width, height))`.
pub(super) fn square(t: &mut BoxTree, w: f64, h: f64) -> BoxId {
    cbox(t, Constraints::tight_for(Some(w), Some(h)))
}

/// `RenderDecoratedBox(decoration: BoxDecoration())` without child (a proxy).
pub(super) fn decorated(t: &mut BoxTree) -> BoxId {
    t.add_with(Prim::Proxy, &[])
}

/// rendering_tester.dart `RenderSizedBox`.
pub(super) fn sized(t: &mut BoxTree, w: f64, h: f64) -> BoxId {
    t.add_with(Prim::Leaf(LeafRule::Fixed(Size::new(w, h))), &[])
}

pub(super) fn custom(t: &mut BoxTree, b: impl CustomBox + 'static) -> BoxId {
    t.add(RBox::new(Prim::Custom(Rc::new(b))))
}

pub(super) fn set_flex(t: &mut BoxTree, id: BoxId, flex: u32, fit: super::tree::FlexFit) {
    let n = t.node_mut(id);
    n.parent_data.flex = flex;
    n.parent_data.fit = fit;
}

pub(super) fn intr(t: &mut BoxTree, id: BoxId, dim: Intrinsic, extent: f64) -> f64 {
    super::prim::intrinsic(t, id, dim, extent)
}

pub(super) fn min_w(t: &mut BoxTree, id: BoxId, e: f64) -> f64 {
    intr(t, id, Intrinsic::MinWidth, e)
}
pub(super) fn max_w(t: &mut BoxTree, id: BoxId, e: f64) -> f64 {
    intr(t, id, Intrinsic::MaxWidth, e)
}
pub(super) fn min_h(t: &mut BoxTree, id: BoxId, e: f64) -> f64 {
    intr(t, id, Intrinsic::MinHeight, e)
}
pub(super) fn max_h(t: &mut BoxTree, id: BoxId, e: f64) -> f64 {
    intr(t, id, Intrinsic::MaxHeight, e)
}

pub(super) fn dry(t: &mut BoxTree, id: BoxId, c: Constraints) -> Size {
    super::prim::dry_layout(t, id, c)
}

pub(super) fn dry_base(t: &mut BoxTree, id: BoxId, c: Constraints) -> Option<f64> {
    super::prim::dry_baseline(t, id, c, TextBaseline::Alphabetic)
}

pub(super) const INF: f64 = f64::INFINITY;

/// `closeTo(v, tol)`.
pub(super) fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

/// rendering/intrinsic_width_test.dart `RenderTestBox`: intrinsics read from the four bounds, size halfway.
pub(super) struct TestBox(pub Constraints);

impl CustomBox for TestBox {
    fn dry_layout(&self, c: Constraints) -> Size {
        let d = self.0;
        c.constrain(Size::new(d.min_w + (d.max_w - d.min_w) / 2.0, d.min_h + (d.max_h - d.min_h) / 2.0))
    }
    fn intrinsic(&self, dim: Intrinsic, _extent: f64) -> f64 {
        match dim {
            Intrinsic::MinWidth => self.0.min_w,
            Intrinsic::MaxWidth => self.0.max_w,
            Intrinsic::MinHeight => self.0.min_h,
            Intrinsic::MaxHeight => self.0.max_h,
        }
    }
}

/// rendering/flex_test.dart `RenderFlowBaselineTestBox`: 10×10 grid cells flowing in lines.
pub(super) struct FlowBaselineTestBox {
    pub grid_count: usize,
    pub baseline_placer: fn(f64) -> Option<f64>,
}

impl FlowBaselineTestBox {
    fn line_grid_count(&self, width: f64) -> usize {
        let per_line = if width >= self.grid_count as f64 * 10.0 { self.grid_count } else { (width / 10.0).floor() as usize };
        per_line.max(1)
    }
    fn line_count(&self, width: f64) -> usize {
        (self.grid_count as f64 / self.line_grid_count(width) as f64).ceil() as usize
    }
}

impl CustomBox for FlowBaselineTestBox {
    fn dry_layout(&self, c: Constraints) -> Size {
        c.constrain(Size::new(10.0 * self.line_grid_count(c.max_w) as f64, 10.0 * self.line_count(c.max_w) as f64))
    }
    fn intrinsic(&self, dim: Intrinsic, extent: f64) -> f64 {
        match dim {
            Intrinsic::MinWidth => 10.0,
            Intrinsic::MaxWidth => 10.0 * self.grid_count as f64,
            Intrinsic::MinHeight | Intrinsic::MaxHeight => 10.0 * self.line_count(extent) as f64,
        }
    }
    fn baseline(&self, size: Size, _which: TextBaseline) -> Option<f64> {
        (self.baseline_placer)(size.h)
    }
}
