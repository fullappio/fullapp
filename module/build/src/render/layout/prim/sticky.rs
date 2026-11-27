//! sticky_headers 0.3.0+2's `RenderStickyHeader` (lib/sticky_headers/render.dart:97-113), at rest (not scrolled):
//! the content and the header laid out in the loosened constraints, the box as wide as the content, as high as both
//! (the content alone with `overlapHeaders`), the content under the header, the header at the top. Children: the
//! content, then the header (painted over it). Without a scroll view above it, the error the app throws.

use super::{intrinsic, layout, Intrinsic};
use crate::render::layout::geom::{Constraints, Offset, Size};
use crate::render::layout::tree::{BoxId, BoxTree};

pub fn perform(t: &mut BoxTree, id: BoxId, overlap: bool, c: Constraints, dry: bool) -> Size {
    let kids = t.nodes[id.index()].children.clone();
    let (Some(&content), Some(&header)) = (kids.first(), kids.get(1)) else { return c.smallest() };
    let loose = c.loosen();
    let cs = layout(t, content, loose, dry);
    let hs = layout(t, header, loose, dry);
    let w = c.constrain_width(c.min_w.max(cs.w));
    let h = c.constrain_height(c.min_h.max(if overlap { cs.h } else { hs.h + cs.h }));
    if !dry {
        // `StickyHeader.createRenderObject` reads `Scrollable.of(context).position`: without a scroll view above, the
        // app throws (`Scrollable.of() was called with a context that does not contain a Scrollable widget.`).
        let mut up = t.nodes[id.index()].parent;
        let mut scrolls = false;
        while let Some(a) = up {
            if matches!(t.nodes[a.index()].prim, super::Prim::ScrollView { .. } | super::Prim::Viewport(_)) {
                scrolls = true;
                break;
            }
            up = t.nodes[a.index()].parent;
        }
        if !scrolls {
            super::report(t, id, "Scrollable.of() was called with a context that does not contain a Scrollable widget. No Scrollable widget ancestor could be found starting from the context that was passed to Scrollable.of() (StickyHeader).".into());
        }
        t.nodes[content.index()].offset = Offset::new(0.0, if overlap { 0.0 } else { hs.h });
        t.nodes[header.index()].offset = Offset::ZERO;
    }
    Size::new(w, h)
}

pub fn intrinsic_size(t: &mut BoxTree, id: BoxId, overlap: bool, dim: Intrinsic, extent: f64) -> f64 {
    let kids = t.nodes[id.index()].children.clone();
    let (Some(&content), Some(&header)) = (kids.first(), kids.get(1)) else { return 0.0 };
    match dim {
        Intrinsic::MinWidth | Intrinsic::MaxWidth => intrinsic(t, content, dim, extent),
        Intrinsic::MinHeight | Intrinsic::MaxHeight => {
            let c = intrinsic(t, content, dim, extent);
            if overlap { c } else { c + intrinsic(t, header, dim, extent) }
        }
    }
}
