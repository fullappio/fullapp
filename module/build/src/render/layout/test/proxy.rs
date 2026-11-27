//! rendering/aspect_ratio_test.dart, limited_box_test.dart, intrinsic_width_test.dart, positioned_box_test.dart,
//! offstage_test.dart, box_test.dart ("Flex and padding").

use super::*;
use crate::render::layout::geom::{Axis, Edges};
use crate::render::layout::prim::{CrossAxisAlignment, FlexSpec, OverflowSpec};

fn intrinsics4(t: &mut BoxTree, b: BoxId, e: f64) -> [f64; 4] {
    [min_w(t, b, e), max_w(t, b, e), min_h(t, b, e), max_h(t, b, e)]
}

// ---- aspect_ratio_test.dart ----

#[test]
fn aspect_ratio_intrinsic_sizing_2() {
    let mut t = BoxTree::new();
    let b = add(&mut t, Prim::AspectRatio(2.0), &[]);
    assert_eq!(intrinsics4(&mut t, b, 200.0), [400.0, 400.0, 100.0, 100.0]);
    assert_eq!(intrinsics4(&mut t, b, 400.0), [800.0, 800.0, 200.0, 200.0]);
    assert_eq!(intrinsics4(&mut t, b, INF), [0.0; 4]);
}

#[test]
fn aspect_ratio_intrinsic_sizing_0_5() {
    let mut t = BoxTree::new();
    let b = add(&mut t, Prim::AspectRatio(0.5), &[]);
    assert_eq!(intrinsics4(&mut t, b, 200.0), [100.0, 100.0, 400.0, 400.0]);
    assert_eq!(intrinsics4(&mut t, b, 400.0), [200.0, 200.0, 800.0, 800.0]);
    assert_eq!(intrinsics4(&mut t, b, INF), [0.0; 4]);
}

#[test]
fn aspect_ratio_intrinsic_sizing_2_with_child() {
    let mut t = BoxTree::new();
    let c = sized(&mut t, 90.0, 70.0);
    let b = add(&mut t, Prim::AspectRatio(2.0), &[c]);
    assert_eq!(intrinsics4(&mut t, b, 200.0), [400.0, 400.0, 100.0, 100.0]);
    assert_eq!(intrinsics4(&mut t, b, 400.0), [800.0, 800.0, 200.0, 200.0]);
    assert_eq!(intrinsics4(&mut t, b, INF), [90.0, 90.0, 70.0, 70.0]);
}

#[test]
fn aspect_ratio_intrinsic_sizing_0_5_with_child() {
    let mut t = BoxTree::new();
    let c = sized(&mut t, 90.0, 70.0);
    let b = add(&mut t, Prim::AspectRatio(0.5), &[c]);
    assert_eq!(intrinsics4(&mut t, b, 200.0), [100.0, 100.0, 400.0, 400.0]);
    assert_eq!(intrinsics4(&mut t, b, 400.0), [200.0, 200.0, 800.0, 800.0]);
    assert_eq!(intrinsics4(&mut t, b, INF), [90.0, 90.0, 70.0, 70.0]);
}

#[test]
fn aspect_ratio_unbounded() {
    let mut t = BoxTree::new();
    let c = sized(&mut t, 90.0, 70.0);
    let ar = add(&mut t, Prim::AspectRatio(0.5), &[c]);
    let b = add(&mut t, Prim::OverflowBox(OverflowSpec { max_w: Some(INF), max_h: Some(INF), ..OverflowSpec::default() }), &[ar]);
    layout_box(&mut t, b, None);
    assert_eq!(t.errors.len(), 2);
    assert_eq!(
        t.errors[0].message,
        "RenderAspectRatio has unbounded constraints.\nThis RenderAspectRatio was given an aspect ratio of 0.5 but \
         was given both unbounded width and unbounded height constraints. Because both constraints were unbounded, \
         this render object doesn't know how much size to consume."
    );
    // Deterministic fallback (conception § 3.8): the smallest size on the infinite axes (the OverflowBox keeps
    // the view's minimums, 800×600).
    assert_eq!(t.size(ar), Size::new(800.0, 600.0));
}

#[test]
fn aspect_ratio_sizing() {
    let mut t = BoxTree::new();
    let inside = add(&mut t, Prim::AspectRatio(1.0), &[]);
    let outside = add(&mut t, Prim::OverflowBox(OverflowSpec::default()), &[inside]);
    layout_box(&mut t, outside, None);
    pump(&mut t, outside);
    assert_eq!(t.size(inside), Size::new(800.0, 600.0));
    let set = |t: &mut BoxTree, ratio: f64, min: (f64, f64), max: (f64, f64), expect: (f64, f64)| {
        t.set_prim(inside, Prim::AspectRatio(ratio));
        t.set_prim(
            outside,
            Prim::OverflowBox(OverflowSpec {
                min_w: Some(min.0),
                min_h: Some(min.1),
                max_w: Some(max.0),
                max_h: Some(max.1),
                ..OverflowSpec::default()
            }),
        );
        pump(t, outside);
        assert_eq!(t.size(inside), Size::new(expect.0, expect.1), "ratio {ratio} min {min:?} max {max:?}");
    };
    set(&mut t, 1.0, (0.0, 0.0), (100.0, 90.0), (90.0, 90.0));
    set(&mut t, 1.0, (0.0, 0.0), (90.0, 100.0), (90.0, 90.0));
    set(&mut t, 1.0, (0.0, 0.0), (INF, 90.0), (90.0, 90.0));
    set(&mut t, 1.0, (0.0, 0.0), (90.0, INF), (90.0, 90.0));
    set(&mut t, 2.0, (0.0, 0.0), (100.0, 90.0), (100.0, 50.0));
    set(&mut t, 2.0, (0.0, 0.0), (90.0, 100.0), (90.0, 45.0));
    set(&mut t, 2.0, (0.0, 0.0), (INF, 90.0), (180.0, 90.0));
    set(&mut t, 2.0, (0.0, 0.0), (90.0, INF), (90.0, 45.0));
    set(&mut t, 2.0, (80.0, 80.0), (100.0, 90.0), (100.0, 80.0));
    set(&mut t, 2.0, (80.0, 80.0), (90.0, 100.0), (90.0, 80.0));
    set(&mut t, 2.0, (80.0, 80.0), (INF, 90.0), (180.0, 90.0));
    set(&mut t, 2.0, (80.0, 80.0), (90.0, INF), (90.0, 80.0));
}

// ---- limited_box_test.dart ----

fn limited_case(spec: OverflowSpec, with_child: bool) -> (BoxTree, BoxId, BoxId) {
    let mut t = BoxTree::new();
    let children: Vec<BoxId> = if with_child { vec![square(&mut t, 300.0, 400.0)] } else { vec![] };
    let limited = add(&mut t, Prim::LimitedBox { max_w: 100.0, max_h: 200.0 }, &children);
    let parent = add(&mut t, Prim::OverflowBox(spec), &[limited]);
    layout_box(&mut t, parent, None);
    let probe = children.first().copied().unwrap_or(limited);
    (t, parent, probe)
}

#[test]
fn limited_box_parent_max_size_is_unconstrained() {
    let spec = OverflowSpec { min_w: Some(0.0), max_w: Some(INF), min_h: Some(0.0), max_h: Some(INF), ..OverflowSpec::default() };
    let (t, parent, child) = limited_case(spec, true);
    assert_eq!(t.size(child), Size::new(100.0, 200.0));
    // From the expected dump: the LimitedBox is centered in the 800×600 parent.
    let limited = t.node(child).parent.unwrap();
    assert_eq!(t.offset(limited), crate::render::layout::geom::Offset::new(350.0, 200.0));
    assert_eq!(t.size(parent), Size::new(800.0, 600.0));
    assert_eq!(t.node(child).constraints, Some(Constraints::max(100.0, 200.0)));
}

#[test]
fn limited_box_parent_max_width_is_unconstrained() {
    let spec = OverflowSpec { min_w: Some(0.0), max_w: Some(INF), min_h: Some(500.0), max_h: Some(500.0), ..OverflowSpec::default() };
    let (t, _, child) = limited_case(spec, true);
    assert_eq!(t.size(child), Size::new(100.0, 500.0));
}

#[test]
fn limited_box_parent_max_height_is_unconstrained() {
    let spec = OverflowSpec { min_w: Some(500.0), max_w: Some(500.0), min_h: Some(0.0), max_h: Some(INF), ..OverflowSpec::default() };
    let (t, _, child) = limited_case(spec, true);
    assert_eq!(t.size(child), Size::new(500.0, 200.0));
}

#[test]
fn limited_box_no_child() {
    let spec = OverflowSpec { min_w: Some(10.0), max_w: Some(500.0), min_h: Some(0.0), max_h: Some(INF), ..OverflowSpec::default() };
    let (t, _, b) = limited_case(spec, false);
    assert_eq!(t.size(b), Size::new(10.0, 0.0));
}

#[test]
fn limited_box_no_child_use_parent() {
    let spec = OverflowSpec { min_w: Some(10.0), ..OverflowSpec::default() };
    let (t, _, b) = limited_case(spec, false);
    assert_eq!(t.size(b), Size::new(10.0, 600.0));
}

// ---- intrinsic_width_test.dart ----

const DIMS: Constraints = Constraints::new(10.0, 100.0, 20.0, 200.0);

fn intrinsic_case(prim: Prim, outer: Constraints, with_child: bool) -> (BoxTree, BoxId, Option<BoxId>) {
    let mut t = BoxTree::new();
    let child = with_child.then(|| custom(&mut t, TestBox(DIMS)));
    let parent = add(&mut t, prim, &child.into_iter().collect::<Vec<_>>());
    layout_box(&mut t, parent, Some(outer));
    (t, parent, child)
}

const OUTER: Constraints = Constraints::new(5.0, 500.0, 8.0, 800.0);

fn iw(step_width: Option<f64>, step_height: Option<f64>) -> Prim {
    Prim::IntrinsicWidth { step_width, step_height }
}

fn check_intrinsics(t: &mut BoxTree, b: BoxId, expect: [f64; 4]) {
    for e in [0.0, 10.0, 80.0, INF] {
        assert_eq!(intrinsics4(t, b, e), expect, "extent {e}");
    }
}

#[test]
fn shrink_wrapping_width() {
    let (mut t, parent, child) = intrinsic_case(iw(None, None), OUTER, true);
    assert_eq!(t.size(parent), Size::new(100.0, 110.0));
    assert_eq!(t.size(child.unwrap()), Size::new(100.0, 110.0));
    check_intrinsics(&mut t, parent, [100.0, 100.0, 20.0, 200.0]);
}

#[test]
fn intrinsic_width_without_a_child() {
    let (mut t, parent, _) = intrinsic_case(iw(None, None), OUTER, false);
    assert_eq!(t.size(parent), Size::new(5.0, 8.0));
    check_intrinsics(&mut t, parent, [0.0; 4]);
}

#[test]
fn shrink_wrapping_width_stepped_width() {
    let (mut t, parent, child) = intrinsic_case(iw(Some(47.0), None), OUTER, true);
    assert_eq!(t.size(parent), Size::new(3.0 * 47.0, 110.0));
    assert_eq!(t.size(child.unwrap()), Size::new(3.0 * 47.0, 110.0));
    check_intrinsics(&mut t, parent, [3.0 * 47.0, 3.0 * 47.0, 20.0, 200.0]);
}

#[test]
fn shrink_wrapping_width_stepped_height() {
    let (mut t, parent, _) = intrinsic_case(iw(None, Some(47.0)), OUTER, true);
    assert_eq!(t.size(parent), Size::new(100.0, 235.0));
    check_intrinsics(&mut t, parent, [100.0, 100.0, 1.0 * 47.0, 5.0 * 47.0]);
}

#[test]
fn shrink_wrapping_width_stepped_everything() {
    let (mut t, parent, _) = intrinsic_case(iw(Some(37.0), Some(47.0)), OUTER, true);
    assert_eq!(t.size(parent), Size::new(3.0 * 37.0, 235.0));
    check_intrinsics(&mut t, parent, [3.0 * 37.0, 3.0 * 37.0, 1.0 * 47.0, 5.0 * 47.0]);
}

#[test]
fn intrinsic_width_loose_constraints_smaller_than_intrinsic_width_of_child() {
    let (t, parent, child) = intrinsic_case(iw(None, None), Constraints::new(50.0, 70.0, 8.0, 800.0), true);
    assert_eq!(t.size(parent), Size::new(70.0, 110.0));
    assert_eq!(t.size(child.unwrap()), Size::new(70.0, 110.0));
}

#[test]
fn intrinsic_width_tight_constraints_larger_than_intrinsic_width_of_child() {
    let (t, parent, child) = intrinsic_case(iw(None, None), Constraints::new(500.0, 500.0, 8.0, 800.0), true);
    assert_eq!(t.size(parent), Size::new(500.0, 110.0));
    assert_eq!(t.size(child.unwrap()), Size::new(500.0, 110.0));
}

#[test]
fn intrinsic_width_tight_constraints_smaller_than_intrinsic_width_of_child() {
    let (t, parent, child) = intrinsic_case(iw(None, None), Constraints::new(50.0, 50.0, 8.0, 800.0), true);
    assert_eq!(t.size(parent), Size::new(50.0, 110.0));
    assert_eq!(t.size(child.unwrap()), Size::new(50.0, 110.0));
}

#[test]
fn shrink_wrapping_height() {
    let (mut t, parent, _) = intrinsic_case(Prim::IntrinsicHeight, OUTER, true);
    assert_eq!(t.size(parent), Size::new(55.0, 200.0));
    check_intrinsics(&mut t, parent, [10.0, 100.0, 200.0, 200.0]);
}

#[test]
fn intrinsic_height_without_a_child() {
    let (mut t, parent, _) = intrinsic_case(Prim::IntrinsicHeight, OUTER, false);
    assert_eq!(t.size(parent), Size::new(5.0, 8.0));
    check_intrinsics(&mut t, parent, [0.0; 4]);
}

#[test]
fn intrinsic_height_loose_constraints_smaller_than_intrinsic_height_of_child() {
    let (t, parent, child) = intrinsic_case(Prim::IntrinsicHeight, Constraints::new(5.0, 500.0, 8.0, 80.0), true);
    assert_eq!(t.size(parent), Size::new(55.0, 80.0));
    assert_eq!(t.size(child.unwrap()), Size::new(55.0, 80.0));
}

#[test]
fn intrinsic_height_tight_constraints_larger_than_intrinsic_height_of_child() {
    let (t, parent, child) = intrinsic_case(Prim::IntrinsicHeight, Constraints::new(5.0, 500.0, 400.0, 400.0), true);
    assert_eq!(t.size(parent), Size::new(55.0, 400.0));
    assert_eq!(t.size(child.unwrap()), Size::new(55.0, 400.0));
}

#[test]
fn intrinsic_height_tight_constraints_smaller_than_intrinsic_height_of_child() {
    let (t, parent, child) = intrinsic_case(Prim::IntrinsicHeight, Constraints::new(5.0, 500.0, 80.0, 80.0), true);
    assert_eq!(t.size(parent), Size::new(55.0, 80.0));
    assert_eq!(t.size(child.unwrap()), Size::new(55.0, 80.0));
}

#[test]
fn padding_and_boring_intrinsics() {
    let mut t = BoxTree::new();
    let c = sized(&mut t, 20.0, 20.0);
    let b = add(&mut t, Prim::Padding(Edges::all(15.0)), &[c]);
    check_intrinsics(&mut t, b, [50.0; 4]);
    layout_box(&mut t, b, Some(Constraints::tight(Size::new(10.0, 10.0))));
    assert_eq!(t.size(b), Size::new(10.0, 10.0));
}

#[test]
fn padding_and_interesting_intrinsics() {
    let mut t = BoxTree::new();
    let c = add(&mut t, Prim::AspectRatio(1.0), &[]);
    let b = add(&mut t, Prim::Padding(Edges::all(15.0)), &[c]);
    for (e, v) in [(0.0, 30.0), (10.0, 30.0), (80.0, 80.0), (INF, 30.0)] {
        assert_eq!(intrinsics4(&mut t, b, e), [v; 4], "extent {e}");
    }
    layout_box(&mut t, b, Some(Constraints::tight(Size::new(10.0, 10.0))));
    assert_eq!(t.size(b), Size::new(10.0, 10.0));
}

// ---- positioned_box_test.dart ----

fn positioner_case(width_factor: Option<f64>, height_factor: Option<f64>) -> (BoxTree, BoxId, BoxId) {
    let mut t = BoxTree::new();
    let d = decorated(&mut t);
    let sizer = add(&mut t, Prim::ConstrainedBox(Constraints::tight(Size::new(100.0, 100.0))), &[d]);
    let positioner = add(&mut t, Prim::Align { alignment: Alignment::CENTER, width_factor, height_factor }, &[sizer]);
    let root = layout_box(&mut t, positioner, Some(Constraints::loose(Size::new(200.0, 200.0))));
    (t, root, positioner)
}

fn set_factors(t: &mut BoxTree, b: BoxId, width_factor: Option<f64>, height_factor: Option<f64>) {
    t.set_prim(b, Prim::Align { alignment: Alignment::CENTER, width_factor, height_factor });
}

#[test]
fn positioned_box_expands() {
    let (t, _, p) = positioner_case(None, None);
    assert_eq!(t.size(p), Size::new(200.0, 200.0));
}

#[test]
fn positioned_box_shrink_wraps() {
    let (mut t, root, p) = positioner_case(Some(1.0), None);
    assert_eq!(t.size(p), Size::new(100.0, 200.0));
    set_factors(&mut t, p, None, Some(1.0));
    pump(&mut t, root);
    assert_eq!(t.size(p), Size::new(200.0, 100.0));
    set_factors(&mut t, p, Some(1.0), Some(1.0));
    pump(&mut t, root);
    assert_eq!(t.size(p), Size::new(100.0, 100.0));
}

#[test]
fn positioned_box_width_and_height_factors() {
    let (mut t, root, p) = positioner_case(Some(1.0), Some(0.0));
    assert_eq!(intrinsics4(&mut t, p, 200.0), [100.0, 100.0, 0.0, 0.0]);
    assert_eq!(t.size(p), Size::new(100.0, 0.0));
    set_factors(&mut t, p, Some(0.5), Some(0.5));
    pump(&mut t, root);
    assert_eq!(intrinsics4(&mut t, p, 200.0), [50.0; 4]);
    assert_eq!(t.size(p), Size::new(50.0, 50.0));
    set_factors(&mut t, p, None, None);
    pump(&mut t, root);
    assert_eq!(intrinsics4(&mut t, p, 200.0), [100.0; 4]);
    assert_eq!(t.size(p), Size::new(200.0, 200.0));
}

// ---- offstage_test.dart ----

#[test]
fn offstage() {
    let mut t = BoxTree::new();
    let child = square(&mut t, 10.0, 10.0);
    // RenderCustomPaint is a proxy for layout.
    let paint = add(&mut t, Prim::Proxy, &[child]);
    let off = add(&mut t, Prim::Offstage(true), &[paint]);
    let cb = cbox(&mut t, Constraints::tight_for(Some(800.0), None));
    t.push_child(cb, off);
    let root = add(&mut t, Prim::Align { alignment: Alignment::CENTER, width_factor: None, height_factor: None }, &[cb]);
    assert!(!t.node(child).has_size());
    layout_box(&mut t, root, None);
    assert!(t.node(child).has_size());
    assert_eq!(t.size(child), Size::new(800.0, 10.0));
    assert_eq!(t.size(off), Size::new(800.0, 0.0));
}

// ---- box_test.dart ----

#[test]
fn flex_and_padding() {
    let mut t = BoxTree::new();
    let size = cbox(&mut t, Constraints::default().tighten(None, Some(100.0)));
    let inner = add(&mut t, Prim::Proxy, &[size]);
    let padding = add(&mut t, Prim::Padding(Edges::all(50.0)), &[inner]);
    let flex = add(
        &mut t,
        Prim::Flex(FlexSpec { direction: Axis::Vertical, cross_axis_alignment: CrossAxisAlignment::Stretch, ..FlexSpec::default() }),
        &[padding],
    );
    let outer = add(&mut t, Prim::Proxy, &[flex]);
    layout_box(&mut t, outer, None);
    assert_eq!(t.size(size), Size::new(700.0, 100.0));
    assert_eq!(t.size(inner), Size::new(700.0, 100.0));
    assert_eq!(t.size(padding), Size::new(800.0, 200.0));
    assert_eq!(t.size(flex), Size::new(800.0, 600.0));
    assert_eq!(t.size(outer), Size::new(800.0, 600.0));
}
