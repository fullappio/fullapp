//! flutter_slidable 3.1's `Slidable` with an end `ActionPane(motion: ScrollMotion())` (the export's
//! `SlidableListTile`): a `Stack` as big as its content, which a `SlideTransition` moves left by the open part of the
//! pane, the pane (`extentRatio` of the width) coming in with it from the right edge, clipped to the box. Closed, the
//! pane isn't laid out (the build leaves it out). Children: the content, then the pane.

use super::{intrinsic, layout, Intrinsic};
use crate::render::layout::geom::{Constraints, Offset, Size};
use crate::render::layout::tree::{BoxId, BoxTree};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SlidableSpec {
    /// `ActionPane.extentRatio`.
    pub ratio: f64,
    /// 1 when open, 0 when closed.
    pub open: f64,
    /// A drag in progress, in dp (positive: to the right, closing).
    pub drag: f64,
}

impl SlidableSpec {
    /// How far the content is moved left for a box `width` wide.
    pub fn offset(&self, width: f64) -> f64 {
        let pane = self.ratio * width;
        (self.open * pane - self.drag).clamp(0.0, pane)
    }
}

pub fn perform(t: &mut BoxTree, id: BoxId, s: &SlidableSpec, c: Constraints, dry: bool) -> Size {
    let kids = t.nodes[id.index()].children.clone();
    let Some(&content) = kids.first() else { return c.smallest() };
    let size = c.constrain(layout(t, content, c, dry));
    if !dry {
        let offset = s.offset(size.w);
        t.nodes[content.index()].offset = Offset::new(-offset, 0.0);
        if let Some(&pane) = kids.get(1) {
            layout(t, pane, Constraints::tight(Size::new(s.ratio * size.w, size.h)), false);
            t.nodes[pane.index()].offset = Offset::new(size.w - offset, 0.0);
        }
    }
    size
}

pub fn intrinsic_size(t: &mut BoxTree, id: BoxId, dim: Intrinsic, extent: f64) -> f64 {
    let kids = t.nodes[id.index()].children.clone();
    kids.first().map_or(0.0, |&content| intrinsic(t, content, dim, extent))
}
