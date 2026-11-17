//! `widgets/single_child_scroll_view.dart` `_RenderSingleChildViewport` (:347): the child is unbounded on the scroll
//! axis (`_getInnerConstraints` :455), the viewport takes `constraints.constrain(child)` (:497), the offset is clamped
//! to `[0, maxScrollExtent]` and becomes the child's paint offset (axis directions down / right; `reverse` is not
//! written by the export). ListView / GridView / PageView viewports come with step 5.

use super::layout;
use crate::layout::geom::{Axis, Constraints, Offset, Size};
use crate::layout::tree::{BoxId, BoxTree, Overflow};

pub(super) fn perform(t: &mut BoxTree, id: BoxId, axis: Axis, offset: f64, c: Constraints, dry: bool) -> Size {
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
    let pixels = offset.clamp(0.0, max_scroll);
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
