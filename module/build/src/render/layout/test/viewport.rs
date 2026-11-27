//! Step 5: the scroll views on slivers (`prim/viewport.rs`), composed like the exported ListView, GridView,
//! MasonryGridView and PageView compose them. Expected numbers follow Flutter's rules (viewport.dart,
//! sliver_list.dart, sliver_grid.dart, sliver_fill.dart, flutter_staggered_grid_view's sliver_masonry_grid.dart).

use super::*;
use crate::render::layout::compose;
use crate::render::layout::geom::{Axis, Edges, Offset};
use crate::render::layout::prim::{ScrollOffset, SliverLayout, ViewportSpec};

fn root_in(t: &mut BoxTree, b: BoxId, c: Constraints) -> BoxId {
    layout_with(t, b, Some(c), Alignment::TOP_LEFT)
}

#[test]
fn a_shrink_wrapping_list_stretches_its_items_and_scrolls_past_its_room() {
    let mut t = BoxTree::new();
    let items: Vec<BoxId> = (0..4).map(|_| square(&mut t, 60.0, 50.0)).collect();
    let spec = ViewportSpec { offset: ScrollOffset::Pixels(30.0), ..ViewportSpec::list(Axis::Vertical, Edges::ltrb(0.0, 10.0, 0.0, 5.0)) };
    let list = compose::viewport(&mut t, spec, &items, "ListView");
    root_in(&mut t, list, Constraints::loose(Size::new(240.0, 160.0)));
    // Cross axis: the constraints' maximum; main axis: 10 + 4 × 50 + 5 = 215, at most 160.
    assert_eq!(t.size(list), Size::new(240.0, 160.0));
    assert_eq!(t.node(list).scroll_extent, 55.0);
    // Each item tight across (asBoxConstraints), one after the other from the padding, scrolled by 30.
    assert_eq!(t.size(items[0]), Size::new(240.0, 50.0));
    assert_eq!(t.offset(items[0]), Offset::new(0.0, -20.0));
    assert_eq!(t.offset(items[3]), Offset::new(0.0, 130.0));
    assert!(t.errors.is_empty());
}

#[test]
fn a_short_list_shrink_wraps_and_the_end_fraction_is_its_furthest_offset() {
    let mut t = BoxTree::new();
    let items: Vec<BoxId> = (0..2).map(|_| square(&mut t, 60.0, 30.0)).collect();
    let spec = ViewportSpec { offset: ScrollOffset::Fraction(1.0), ..ViewportSpec::list(Axis::Horizontal, Edges::ZERO) };
    let list = compose::viewport(&mut t, spec, &items, "ListView");
    root_in(&mut t, list, Constraints::loose(Size::new(240.0, 80.0)));
    assert_eq!(t.size(list), Size::new(120.0, 80.0));
    assert_eq!(t.size(items[1]), Size::new(60.0, 80.0));
    assert_eq!(t.offset(items[1]), Offset::new(60.0, 0.0));
    assert_eq!(t.node(list).scroll_extent, 0.0);
}

#[test]
fn a_viewport_without_shrink_wrap_needs_a_bounded_main_axis() {
    let mut t = BoxTree::new();
    let item = square(&mut t, 60.0, 30.0);
    let spec = ViewportSpec { shrink_wrap: false, ..ViewportSpec::list(Axis::Vertical, Edges::ZERO) };
    let list = compose::viewport(&mut t, spec, &[item], "ListView");
    let column = compose::flex(&mut t, crate::render::layout::prim::FlexSpec::column(), &[list]);
    root_in(&mut t, column, Constraints::loose(Size::new(240.0, 160.0)));
    assert_eq!(t.errors.len(), 1);
    assert!(t.errors[0].message.starts_with("Vertical viewport was given unbounded height."), "{}", t.errors[0].message);
    assert_eq!(t.errors[0].summary(), "Vertical viewport was given unbounded height.");
    assert_eq!(t.size(list), Size::new(240.0, 0.0));
}

#[test]
fn a_grid_puts_each_child_tight_in_its_cell() {
    let mut t = BoxTree::new();
    let items: Vec<BoxId> = (0..5).map(|_| square(&mut t, 10.0, 10.0)).collect();
    let spec = ViewportSpec { sliver: SliverLayout::Grid { count: 2, main_spacing: 4.0, cross_spacing: 10.0, aspect: 2.0 }, ..ViewportSpec::list(Axis::Vertical, Edges::ltrb(0.0, 6.0, 0.0, 0.0)) };
    let grid = compose::viewport(&mut t, spec, &items, "GridView");
    root_in(&mut t, grid, Constraints::loose(Size::new(240.0, 400.0)));
    // (240 − 10) / 2 = 115 across, 115 / 2 = 57.5 down; three rows: 3 × 61.5 − 4 + 6.
    assert_eq!(t.size(items[0]), Size::new(115.0, 57.5));
    assert_eq!(t.offset(items[3]), Offset::new(125.0, 67.5));
    assert_eq!(t.offset(items[4]), Offset::new(0.0, 129.0));
    assert_eq!(t.size(grid), Size::new(240.0, 186.5));
}

#[test]
fn a_masonry_grid_fills_the_first_shortest_column() {
    let mut t = BoxTree::new();
    let heights = [40.0, 70.0, 30.0, 50.0];
    let items: Vec<BoxId> = heights.iter().map(|h| square(&mut t, 10.0, *h)).collect();
    let spec = ViewportSpec { shrink_wrap: false, sliver: SliverLayout::Masonry { count: 2, main_spacing: 8.0, cross_spacing: 8.0 }, ..ViewportSpec::list(Axis::Vertical, Edges::ZERO) };
    let grid = compose::viewport(&mut t, spec, &items, "MasonryGridView");
    root_in(&mut t, grid, Constraints::loose(Size::new(240.0, 160.0)));
    assert_eq!(t.size(grid), Size::new(240.0, 160.0));
    assert_eq!(t.size(items[0]), Size::new(116.0, 40.0));
    assert_eq!(t.offset(items[1]), Offset::new(124.0, 0.0));
    // Column 0 ends at 48, column 1 at 78: the third goes left (column 0 then ends at 86), the fourth right.
    assert_eq!(t.offset(items[2]), Offset::new(0.0, 48.0));
    assert_eq!(t.offset(items[3]), Offset::new(124.0, 78.0));
}

#[test]
fn a_page_view_shows_its_page_tight_to_the_view() {
    let mut t = BoxTree::new();
    let pages: Vec<BoxId> = (0..3).map(|_| square(&mut t, 10.0, 10.0)).collect();
    let spec = ViewportSpec { shrink_wrap: false, sliver: SliverLayout::Fill { fraction: 1.0, pad_ends: true }, offset: ScrollOffset::Page(1.0), ..ViewportSpec::list(Axis::Horizontal, Edges::ZERO) };
    let view = compose::viewport(&mut t, spec, &pages, "PageView");
    root_in(&mut t, view, Constraints::loose(Size::new(240.0, 100.0)));
    assert_eq!(t.size(view), Size::new(240.0, 100.0));
    assert_eq!(t.size(pages[0]), Size::new(240.0, 100.0));
    assert_eq!(t.offset(pages[1]), Offset::new(0.0, 0.0));
    assert_eq!(t.offset(pages[2]), Offset::new(240.0, 0.0));
}
