//! The scroll views built on slivers (conception § 2.7, step 5): one viewport with one padded sliver, as
//! `BoxScrollView.buildSlivers` writes it (`SliverPadding(padding, sliver: …)`).
//!
//! - `shrink_wrap` = `RenderShrinkWrappingViewport` (rendering/viewport.dart:1937): the cross axis takes the
//!   constraints' maximum (it must be bounded), the main axis `constrain(extent of the slivers)`; otherwise
//!   `RenderViewport`: `constraints.biggest` (both axes must be bounded).
//! - the slivers: `SliverList` (ListView: each child tight on the cross axis, free on the main axis,
//!   `SliverConstraints.asBoxConstraints`), `SliverGrid` with `SliverGridDelegateWithFixedCrossAxisCount` (GridView:
//!   each child tight in its cell), `SliverMasonryGrid.count` (flutter_staggered_grid_view 0.7.0 `MasonryGridView`:
//!   tight width, free height, each child in the first shortest column) and `SliverFillViewport` (PageView,
//!   TabBarView: each child tight to `viewportFraction` of the viewport, `padEnds`).
//!
//! The scroll offset comes from the runtime (`ScrollOffset`), clamped to `[0, maxScrollExtent]`. Every child is laid
//! out (Flutter lays out only those in the viewport and its cache extent: the ones it builds get the same boxes).
//! `reverse` and `cacheExtent` are not ported.

use super::layout;
use super::scroll::ScrollOffset;
use crate::render::layout::geom::{Axis, Constraints, Edges, Offset, Size};
use crate::render::layout::tree::{BoxId, BoxTree, Overflow};

/// The sliver inside the viewport.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SliverLayout {
    /// `SliverList`.
    List,
    /// `SliverGrid` + `SliverGridDelegateWithFixedCrossAxisCount(crossAxisCount, mainAxisSpacing, crossAxisSpacing,
    /// childAspectRatio)`.
    Grid { count: usize, main_spacing: f64, cross_spacing: f64, aspect: f64 },
    /// `SliverMasonryGrid` + `SliverSimpleGridDelegateWithFixedCrossAxisCount`.
    Masonry { count: usize, main_spacing: f64, cross_spacing: f64 },
    /// `SliverFillViewport(viewportFraction, padEnds)`.
    Fill { fraction: f64, pad_ends: bool },
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ViewportSpec {
    pub axis: Axis,
    pub shrink_wrap: bool,
    /// `SliverPadding` (`ListView.padding`…), resolved in LTR.
    pub padding: Edges,
    pub sliver: SliverLayout,
    pub offset: ScrollOffset,
}

impl ViewportSpec {
    pub fn list(axis: Axis, padding: Edges) -> ViewportSpec {
        ViewportSpec { axis, shrink_wrap: true, padding, sliver: SliverLayout::List, offset: ScrollOffset::Pixels(0.0) }
    }
    pub fn flutter_name(&self) -> &'static str {
        if self.shrink_wrap { "RenderShrinkWrappingViewport" } else { "RenderViewport" }
    }
}

fn axis_name(axis: Axis) -> &'static str {
    match axis {
        Axis::Vertical => "Vertical",
        Axis::Horizontal => "Horizontal",
    }
}

/// (main, cross) of a size.
fn split(axis: Axis, s: Size) -> (f64, f64) {
    (s.main(axis), s.cross(axis))
}

pub(super) fn perform(t: &mut BoxTree, id: BoxId, spec: &ViewportSpec, c: Constraints, dry: bool) -> Size {
    let axis = spec.axis;
    let (main_min, main_max, cross_min, cross_max) = match axis {
        Axis::Vertical => (c.min_h, c.max_h, c.min_w, c.max_w),
        Axis::Horizontal => (c.min_w, c.max_w, c.min_h, c.max_h),
    };
    // `debugCheckHasBoundedCrossAxis` / `RenderViewport.computeDryLayout`'s messages.
    let (main_word, cross_word) = match axis {
        Axis::Vertical => ("height", "width"),
        Axis::Horizontal => ("width", "height"),
    };
    let (main_space, cross_space) = match axis {
        Axis::Vertical => ("vertical", "horizontal"),
        Axis::Horizontal => ("horizontal", "vertical"),
    };
    let cross = if cross_max.is_finite() {
        cross_max
    } else {
        if !dry {
            super::report(t, id, format!("{} viewport was given unbounded {cross_word}.\nViewports expand in the cross axis to fill their container and constrain their children to match their extent in the cross axis. In this case, a {main_space} {}viewport was given an unlimited amount of {cross_space} space in which to expand.",
                axis_name(axis), if spec.shrink_wrap { "shrinkwrapping " } else { "" }));
        }
        cross_min
    };
    let bounded_main = main_max.is_finite();
    if !spec.shrink_wrap && !bounded_main && !dry {
        super::report(t, id, format!("{} viewport was given unbounded {main_word}.\nViewports expand in the scrolling direction to fill their container. In this case, a {main_space} viewport was given an unlimited amount of {main_space} space in which to expand. This situation typically happens when a scrollable widget is nested inside another scrollable widget.", axis_name(axis)));
    }
    // The viewport's main extent when it doesn't shrink-wrap (Fill needs it before its children).
    let fixed_main = if bounded_main { main_max } else { main_min };

    let p = spec.padding;
    let (lead, trail, cross_start, cross_end) = match axis {
        Axis::Vertical => (p.top, p.bottom, p.left, p.right),
        Axis::Horizontal => (p.left, p.right, p.top, p.bottom),
    };
    let inner_cross = (cross - cross_start - cross_end).max(0.0);
    let children = t.nodes[id.index()].children.clone();
    // Each child's (main, cross) position inside the sliver.
    let mut at: Vec<(f64, f64)> = Vec::with_capacity(children.len());
    let tight = |main: f64, cross: f64| Constraints::tight(Size::from_axis(axis, main, cross));
    let content = match spec.sliver {
        SliverLayout::List => {
            let cc = match axis {
                Axis::Vertical => Constraints::new(inner_cross, inner_cross, 0.0, f64::INFINITY),
                Axis::Horizontal => Constraints::new(0.0, f64::INFINITY, inner_cross, inner_cross),
            };
            let mut pos = 0.0;
            for &child in &children {
                let (m, _) = split(axis, layout(t, child, cc, dry));
                at.push((pos, 0.0));
                pos += m;
            }
            pos
        }
        SliverLayout::Grid { count, main_spacing, cross_spacing, aspect } => {
            let count = count.max(1);
            let usable = (inner_cross - cross_spacing * (count as f64 - 1.0)).max(0.0);
            let child_cross = usable / count as f64;
            let child_main = if aspect > 0.0 { child_cross / aspect } else { 0.0 };
            for (i, &child) in children.iter().enumerate() {
                layout(t, child, tight(child_main, child_cross), dry);
                at.push(((i / count) as f64 * (child_main + main_spacing), (i % count) as f64 * (child_cross + cross_spacing)));
            }
            // `SliverGridRegularTileLayout.computeMaxScrollOffset`.
            if children.is_empty() {
                0.0
            } else {
                let rows = (children.len() - 1) / count + 1;
                ((child_main + main_spacing) * rows as f64 - main_spacing).max(0.0)
            }
        }
        SliverLayout::Masonry { count, main_spacing, cross_spacing } => {
            let count = count.max(1);
            let stride = (inner_cross + cross_spacing) / count as f64;
            let child_cross = (stride - cross_spacing).max(0.0);
            let cc = match axis {
                Axis::Vertical => Constraints::new(child_cross, child_cross, 0.0, f64::INFINITY),
                Axis::Horizontal => Constraints::new(0.0, f64::INFINITY, child_cross, child_cross),
            };
            let mut offsets = vec![0.0f64; count];
            for &child in &children {
                // `findSmallestIndexWithMinimumValue`.
                let mut k = 0;
                for (j, v) in offsets.iter().enumerate() {
                    if *v < offsets[k] {
                        k = j;
                    }
                }
                let (m, _) = split(axis, layout(t, child, cc, dry));
                at.push((offsets[k], k as f64 * stride));
                offsets[k] += m + main_spacing;
            }
            if children.is_empty() { 0.0 } else { (offsets.iter().cloned().fold(0.0, f64::max) - main_spacing).max(0.0) }
        }
        SliverLayout::Fill { fraction, pad_ends } => {
            let page = fixed_main * fraction;
            // `_SliverFractionalPadding`: half the rest on each side.
            let pad = if pad_ends && fraction < 1.0 { fixed_main * (1.0 - fraction) / 2.0 } else { 0.0 };
            for (i, &child) in children.iter().enumerate() {
                layout(t, child, tight(page, inner_cross), dry);
                at.push((pad + i as f64 * page, 0.0));
            }
            pad * 2.0 + children.len() as f64 * page
        }
    };
    let extent = lead + content + trail;
    let main = if spec.shrink_wrap { extent.clamp(main_min, main_max.max(main_min)) } else { fixed_main };
    let size = Size::from_axis(axis, main, cross);
    if dry {
        return size;
    }
    let max_scroll = (extent - main).max(0.0);
    let pixels = match spec.offset {
        ScrollOffset::Pixels(v) => v,
        ScrollOffset::Fraction(f) => f * max_scroll,
        ScrollOffset::Page(page) => match spec.sliver {
            // `_PagePosition.getPixelsFromPage`.
            SliverLayout::Fill { fraction, .. } => page * main * fraction,
            _ => 0.0,
        },
    }
    .clamp(0.0, max_scroll);
    for (&child, (m, x)) in children.iter().zip(at) {
        t.nodes[child.index()].offset = Offset::from_axis(axis, lead + m - pixels, cross_start + x);
    }
    let n = &mut t.nodes[id.index()];
    n.scroll_extent = max_scroll;
    // `_hasVisualOverflow`: the viewport clips what scrolls out of it.
    if max_scroll > 0.0 {
        n.overflow = Some(Overflow::Visual);
    }
    size
}
