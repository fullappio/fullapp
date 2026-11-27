//! `rendering/stack.dart` `RenderStack`: `_computeSize` (:623), `performLayout` (:676), `layoutPositionedChild`
//! (:540), `computeDryBaseline` (:596), intrinsics (:483).

use super::{dry_baseline, intrinsic, layout, min_baseline, Intrinsic};
use crate::render::layout::geom::{Alignment, Constraints, Offset, Size, TextBaseline};
use crate::render::layout::tree::{BoxId, BoxTree, Overflow, Positioned};

/// `StackFit`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub enum StackFit {
    #[default]
    Loose,
    Expand,
    Passthrough,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct StackSpec {
    /// Resolved alignment (`AlignmentDirectional.topStart` in LTR = top left, the default).
    pub alignment: Alignment,
    pub fit: StackFit,
    /// `clipBehavior != Clip.none` (default `Clip.hardEdge`; paint only).
    pub clip: bool,
}

impl Default for StackSpec {
    fn default() -> Self {
        StackSpec { alignment: Alignment::TOP_LEFT, fit: StackFit::Loose, clip: true }
    }
}

impl StackSpec {
    fn non_positioned_constraints(&self, c: Constraints) -> Constraints {
        match self.fit {
            StackFit::Loose => c.loosen(),
            StackFit::Expand => Constraints::tight(c.biggest()),
            StackFit::Passthrough => c,
        }
    }
}

fn positioned(t: &BoxTree, id: BoxId) -> Positioned {
    t.nodes[id.index()].parent_data.positioned
}

/// `_computeSize`.
fn compute_size(t: &mut BoxTree, id: BoxId, spec: &StackSpec, c: Constraints, dry: bool) -> Size {
    let children = t.nodes[id.index()].children.clone();
    if children.is_empty() {
        let b = c.biggest();
        return if b.is_finite() { b } else { c.smallest() };
    }
    let mut w = c.min_w;
    let mut h = c.min_h;
    let npc = spec.non_positioned_constraints(c);
    let mut has_non_positioned = false;
    for child in children {
        if !positioned(t, child).is_positioned() {
            has_non_positioned = true;
            let s = layout(t, child, npc, dry);
            w = w.max(s.w);
            h = h.max(s.h);
        }
    }
    // Only positioned children: `biggest`, which must be finite (else the infinite-size fallback applies).
    if has_non_positioned {
        Size::new(w, h)
    } else {
        c.biggest()
    }
}

/// `RenderStack.layoutPositionedChild`; true when the child overflows the stack.
pub fn layout_positioned_child(t: &mut BoxTree, child: BoxId, size: Size, alignment: Alignment) -> bool {
    let p = positioned(t, child);
    let cs = layout(t, child, p.child_constraints(size), false);
    let x = match (p.left, p.right) {
        (Some(l), _) => l,
        (None, Some(r)) => size.w - r - cs.w,
        (None, None) => alignment.along_offset(size.minus(cs)).x,
    };
    let y = match (p.top, p.bottom) {
        (Some(tp), _) => tp,
        (None, Some(b)) => size.h - b - cs.h,
        (None, None) => alignment.along_offset(size.minus(cs)).y,
    };
    t.nodes[child.index()].offset = Offset::new(x, y);
    x < 0.0 || x + cs.w > size.w || y < 0.0 || y + cs.h > size.h
}

pub(super) fn perform(t: &mut BoxTree, id: BoxId, spec: &StackSpec, c: Constraints, dry: bool) -> Size {
    let size = compute_size(t, id, spec, c, dry);
    if dry {
        return size;
    }
    // The positioned children need a finite stack size: the fallback of an infinite one is used here, and the error
    // is recorded when the size is returned.
    let size_for_children = Size::new(
        if size.w.is_finite() { size.w } else { c.constrain_width(0.0) },
        if size.h.is_finite() { size.h } else { c.constrain_height(0.0) },
    );
    let mut visual_overflow = false;
    let children = t.nodes[id.index()].children.clone();
    for child in children {
        if !positioned(t, child).is_positioned() {
            let cs = t.nodes[child.index()].size;
            t.nodes[child.index()].offset = spec.alignment.along_offset(size_for_children.minus(cs));
        } else {
            visual_overflow |= layout_positioned_child(t, child, size_for_children, spec.alignment);
        }
    }
    if visual_overflow {
        t.nodes[id.index()].overflow = Some(Overflow::Visual);
    }
    size
}

/// `getIntrinsicDimension`: the largest non-positioned child.
pub(super) fn intrinsic_size(t: &mut BoxTree, id: BoxId, dim: Intrinsic, extent: f64) -> f64 {
    let children = t.nodes[id.index()].children.clone();
    let mut v: f64 = 0.0;
    for child in children {
        if !positioned(t, child).is_positioned() {
            v = v.max(intrinsic(t, child, dim, extent));
        }
    }
    v
}

pub(super) fn baseline_dry(t: &mut BoxTree, id: BoxId, spec: &StackSpec, c: Constraints, which: TextBaseline) -> Option<f64> {
    let npc = spec.non_positioned_constraints(c);
    let size = layout(t, id, c, true);
    let children = t.nodes[id.index()].children.clone();
    let mut result = None;
    for child in children {
        // `_baselineForChild`.
        let p = positioned(t, child);
        let cc = if p.is_positioned() { p.child_constraints(size) } else { npc };
        let b = match dry_baseline(t, child, cc, which) {
            None => None,
            Some(b) => {
                let y = match (p.top, p.bottom) {
                    (Some(tp), _) => tp,
                    (None, Some(bt)) => size.h - bt - layout(t, child, cc, true).h,
                    (None, None) => spec.alignment.along_offset(size.minus(layout(t, child, cc, true))).y,
                };
                Some(b + y)
            }
        };
        result = min_baseline(result, b);
    }
    result
}
