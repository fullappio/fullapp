use super::{intrinsic, layout, Intrinsic};
use crate::render::layout::geom::{Constraints, Offset, Size};
use crate::render::layout::tree::{BoxId, BoxTree};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SlidableSpec {
    pub ratio: f64,
    pub open: f64,
    pub drag: f64,
}

impl SlidableSpec {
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
