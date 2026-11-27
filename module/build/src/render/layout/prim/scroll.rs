//! `widgets/single_child_scroll_view.dart` `_RenderSingleChildViewport` (:347): the child is unbounded on the scroll
//! axis (`_getInnerConstraints` :455), the viewport takes `constraints.constrain(child)` (:497), the offset is clamped
//! to `[0, maxScrollExtent]` and becomes the child's paint offset (axis directions down / right; `reverse` is not
//! written by the export). ListView / GridView / PageView viewports are `viewport.rs`.

use super::layout;
use crate::render::layout::geom::{Axis, Constraints, Offset, Size};
use crate::render::layout::tree::{BoxId, BoxTree, Overflow};

/// Where a scroll view stands (the runtime's `RtVal.scroll` / `scroll_fraction`, a PageView's page), resolved
/// against `maxScrollExtent` at layout and clamped to `[0, maxScrollExtent]`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ScrollOffset {
    /// `ScrollPosition.pixels`, in dp.
    Pixels(f64),
    /// A share of `maxScrollExtent` (Scroll To, Start at End).
    Fraction(f64),
    /// A page of a `SliverFillViewport` (`PageController.initialPage`).
    Page(f64),
}

impl ScrollOffset {
    pub fn pixels(self, max_scroll: f64) -> f64 {
        match self {
            ScrollOffset::Pixels(v) => v,
            ScrollOffset::Fraction(f) => f * max_scroll,
            ScrollOffset::Page(_) => 0.0,
        }
        .clamp(0.0, max_scroll.max(0.0))
    }
}

pub(super) fn perform(t: &mut BoxTree, id: BoxId, axis: Axis, offset: ScrollOffset, c: Constraints, dry: bool) -> Size {
    let Some(child) = t.nodes[id.index()].children.first().copied() else {
        return c.smallest();
    };
    let inner = match axis {
        Axis::Horizontal => c.height_constraints(),
        Axis::Vertical => c.width_constraints(),
    };
    let cs = layout(t, child, inner, dry);
    let size = c.constrain(cs);
    if dry {
        return size;
    }
    let max_scroll = (cs.main(axis) - size.main(axis)).max(0.0);
    let pixels = offset.pixels(max_scroll);
    let paint_offset = match axis {
        Axis::Horizontal => Offset::new(-pixels, 0.0),
        Axis::Vertical => Offset::new(0.0, -pixels),
    };
    t.nodes[child.index()].offset = paint_offset;
    let n = &mut t.nodes[id.index()];
    n.scroll_extent = max_scroll;
    // `_shouldClipAtPaintOffset`.
    if paint_offset.x < 0.0 || paint_offset.y < 0.0 || paint_offset.x + cs.w > size.w || paint_offset.y + cs.h > size.h {
        n.overflow = Some(Overflow::Visual);
    }
    size
}
