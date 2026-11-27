//! rendering/flex_test.dart (+ stack_test.dart "Stack in Flex can layout with no children").

use super::*;
use crate::render::layout::geom::{Axis, Offset, TextDirection, VerticalDirection};
use crate::render::layout::prim::{CrossAxisAlignment, FlexSpec, MainAxisAlignment, MainAxisSize, OverflowSpec, StackSpec};
use crate::render::layout::text::fixed::FixedTextEngine;
use crate::render::layout::text::ParagraphSpec;
use crate::render::layout::tree::{FlexFit, Overflow};

fn flex_box(t: &mut BoxTree, spec: FlexSpec, children: &[BoxId]) -> BoxId {
    add(t, Prim::Flex(spec), children)
}

fn edit(t: &mut BoxTree, flex: BoxId, f: impl FnOnce(&mut FlexSpec)) {
    if let Prim::Flex(s) = &mut t.node_mut(flex).prim {
        f(s);
    }
}

fn overflow_box(t: &mut BoxTree, spec: OverflowSpec, child: BoxId) -> BoxId {
    add(t, Prim::OverflowBox(spec), &[child])
}

fn edit_overflow(t: &mut BoxTree, b: BoxId, f: impl FnOnce(&mut OverflowSpec)) {
    if let Prim::OverflowBox(s) = &mut t.node_mut(b).prim {
        f(s);
    }
}

fn unconstrained_parent() -> OverflowSpec {
    OverflowSpec { min_w: Some(0.0), max_w: Some(INF), min_h: Some(0.0), max_h: Some(400.0), ..OverflowSpec::default() }
}

fn three_squares(t: &mut BoxTree) -> [BoxId; 3] {
    [square(t, 100.0, 100.0), square(t, 100.0, 100.0), square(t, 100.0, 100.0)]
}

fn dx(t: &BoxTree, b: BoxId) -> f64 {
    t.offset(b).x
}
fn dy(t: &BoxTree, b: BoxId) -> f64 {
    t.offset(b).y
}

#[test]
fn overconstrained_flex() {
    let mut t = BoxTree::new();
    let b = decorated(&mut t);
    let flex = flex_box(&mut t, FlexSpec::row(), &[b]);
    layout_box(&mut t, flex, Some(Constraints::new(200.0, 200.0, 200.0, 200.0)));
    assert_eq!(t.size(flex), Size::new(200.0, 200.0));
}

#[test]
fn inconsequential_overflow_is_ignored() {
    let slightly_larger = 438.8571428571429;
    let slightly_smaller = 438.85714285714283;
    let mut t = BoxTree::new();
    let box1 = square(&mut t, slightly_larger, 100.0);
    let flex = flex_box(&mut t, FlexSpec { main_axis_size: MainAxisSize::Min, ..FlexSpec::row() }, &[box1]);
    let spec = OverflowSpec { min_w: Some(0.0), max_w: Some(slightly_smaller), min_h: Some(0.0), max_h: Some(400.0), ..OverflowSpec::default() };
    let parent = overflow_box(&mut t, spec, flex);
    layout_box(&mut t, parent, None);
    assert_eq!(t.size(flex), Size::new(slightly_smaller, 100.0));
    assert_eq!(t.node(flex).overflow, None);
    assert!(t.errors.is_empty());
}

/// "Clip behavior is respected": the clip itself is painting; the overflow that triggers it is layout.
#[test]
fn clip_behavior_overflow_is_detected() {
    let mut t = BoxTree::new();
    let b = square(&mut t, 200.0, 200.0);
    let flex = flex_box(&mut t, FlexSpec { clip: true, ..FlexSpec::column() }, &[b]);
    layout_box(&mut t, flex, Some(Constraints::max(100.0, 100.0)));
    assert_eq!(t.node(flex).overflow, Some(Overflow::Flex { axis: Axis::Vertical, amount: 100.0 }));
}

fn overflow_case(spec: FlexSpec, fixed: Constraints) -> (BoxTree, BoxId, BoxId) {
    let mut t = BoxTree::new();
    let first = cbox(&mut t, fixed);
    let flexible = cbox(&mut t, Constraints::expand());
    let flex = flex_box(&mut t, spec, &[first, flexible]);
    set_flex(&mut t, flexible, 1, FlexFit::Tight);
    layout_box(&mut t, flex, Some(Constraints::max(100.0, 100.0)));
    (t, flex, flexible)
}

#[test]
fn vertical_overflow() {
    let (mut t, flex, flexible) = overflow_case(FlexSpec::column(), Constraints::tight_for(None, Some(200.0)));
    assert_eq!(t.size(flexible).h, 0.0);
    assert_eq!(min_h(&mut t, flex, 100.0), 200.0);
    assert_eq!(max_h(&mut t, flex, 100.0), 200.0);
    assert_eq!(min_w(&mut t, flex, 100.0), 0.0);
    assert_eq!(max_w(&mut t, flex, 100.0), 0.0);
}

#[test]
fn vertical_overflow_with_spacing() {
    let (mut t, flex, flexible) =
        overflow_case(FlexSpec { spacing: 16.0, ..FlexSpec::column() }, Constraints::tight_for(None, Some(200.0)));
    assert_eq!(t.size(flexible).h, 0.0);
    assert_eq!(min_h(&mut t, flex, 100.0), 216.0);
    assert_eq!(max_h(&mut t, flex, 100.0), 216.0);
    assert_eq!(min_w(&mut t, flex, 100.0), 0.0);
    assert_eq!(max_w(&mut t, flex, 100.0), 0.0);
}

#[test]
fn horizontal_overflow() {
    let (mut t, flex, flexible) = overflow_case(FlexSpec::row(), Constraints::tight_for(Some(200.0), None));
    assert_eq!(t.size(flexible).w, 0.0);
    assert_eq!(min_h(&mut t, flex, 100.0), 0.0);
    assert_eq!(max_h(&mut t, flex, 100.0), 0.0);
    assert_eq!(min_w(&mut t, flex, 100.0), 200.0);
    assert_eq!(max_w(&mut t, flex, 100.0), 200.0);
}

#[test]
fn horizontal_overflow_with_spacing() {
    let (mut t, flex, flexible) =
        overflow_case(FlexSpec { spacing: 12.0, ..FlexSpec::row() }, Constraints::tight_for(Some(200.0), None));
    assert_eq!(t.size(flexible).w, 0.0);
    assert_eq!(min_h(&mut t, flex, 100.0), 0.0);
    assert_eq!(max_h(&mut t, flex, 100.0), 0.0);
    assert_eq!(min_w(&mut t, flex, 100.0), 212.0);
    assert_eq!(max_w(&mut t, flex, 100.0), 212.0);
}

#[test]
fn vertical_flipped_constraints() {
    let mut t = BoxTree::new();
    let ar = add(&mut t, Prim::AspectRatio(1.0), &[]);
    let flex = flex_box(&mut t, FlexSpec::column(), &[ar]);
    layout_box(&mut t, flex, Some(Constraints::max(1000.0, 200.0)));
    assert_eq!(max_w(&mut t, flex, 200.0), 0.0);
}

#[test]
fn defaults() {
    let f = FlexSpec::default();
    assert_eq!(f.cross_axis_alignment, CrossAxisAlignment::Center);
    assert_eq!(f.direction, Axis::Horizontal);
    assert_eq!(f.main_axis_alignment, MainAxisAlignment::Start);
    assert_eq!(f.main_axis_size, MainAxisSize::Max);
    assert_eq!(f.vertical_direction, VerticalDirection::Down);
    assert_eq!(f.spacing, 0.0);
}

#[test]
fn parent_data() {
    let mut t = BoxTree::new();
    let box1 = decorated(&mut t);
    let box2 = decorated(&mut t);
    let flex = flex_box(&mut t, FlexSpec::row(), &[box1, box2]);
    let root = layout_box(&mut t, flex, Some(Constraints::max(100.0, 100.0)));
    assert_eq!(t.size(box1), Size::ZERO);
    assert_eq!(t.size(box2), Size::ZERO);
    set_flex(&mut t, box2, 1, FlexFit::Tight);
    pump(&mut t, root);
    assert_eq!(t.size(box1), Size::ZERO);
    assert_eq!(t.size(box2), Size::new(100.0, 0.0));
}

#[test]
fn stretch() {
    let mut t = BoxTree::new();
    let box1 = decorated(&mut t);
    let box2 = decorated(&mut t);
    set_flex(&mut t, box2, 2, FlexFit::Tight);
    let flex = flex_box(&mut t, FlexSpec::row(), &[box1, box2]);
    let root = layout_box(&mut t, flex, Some(Constraints::max(100.0, 100.0)));
    assert_eq!(t.size(box1), Size::ZERO);
    assert_eq!(t.size(box2), Size::new(100.0, 0.0));
    edit(&mut t, flex, |s| s.cross_axis_alignment = CrossAxisAlignment::Stretch);
    pump(&mut t, root);
    assert_eq!(t.size(box1), Size::new(0.0, 100.0));
    assert_eq!(t.size(box2), Size::new(100.0, 100.0));
    edit(&mut t, flex, |s| s.direction = Axis::Vertical);
    pump(&mut t, root);
    assert_eq!(t.size(box1), Size::new(100.0, 0.0));
    assert_eq!(t.size(box2), Size::new(100.0, 100.0));
}

/// The six "MainAxisAlignment… with RenderFlex.spacing" tests and "Space evenly": three 100×100 boxes in 500×400.
fn alignment_case(alignment: MainAxisAlignment, spacing: f64) -> (BoxTree, BoxId, BoxId, [BoxId; 3]) {
    let mut t = BoxTree::new();
    let boxes = three_squares(&mut t);
    let flex = flex_box(&mut t, FlexSpec { main_axis_alignment: alignment, spacing, ..FlexSpec::row() }, &boxes);
    let root = layout_box(&mut t, flex, Some(Constraints::max(500.0, 400.0)));
    (t, root, flex, boxes)
}

fn check_alignment(alignment: MainAxisAlignment, spacing: f64, xs: [f64; 3], ys: [f64; 3]) {
    let (mut t, root, flex, b) = alignment_case(alignment, spacing);
    for i in 0..3 {
        assert_eq!(dx(&t, b[i]), xs[i], "{alignment:?} x[{i}]");
        assert_eq!(t.size(b[i]).w, 100.0);
    }
    edit(&mut t, flex, |s| s.direction = Axis::Vertical);
    pump(&mut t, root);
    for i in 0..3 {
        assert_eq!(dy(&t, b[i]), ys[i], "{alignment:?} y[{i}]");
        assert_eq!(t.size(b[i]).h, 100.0);
    }
}

#[test]
fn space_evenly() {
    check_alignment(MainAxisAlignment::SpaceEvenly, 0.0, [50.0, 200.0, 350.0], [25.0, 150.0, 275.0]);
}

#[test]
fn main_axis_alignment_start_with_spacing() {
    check_alignment(MainAxisAlignment::Start, 14.0, [0.0, 114.0, 228.0], [0.0, 114.0, 228.0]);
}

#[test]
fn main_axis_alignment_end_with_spacing() {
    check_alignment(MainAxisAlignment::End, 14.0, [172.0, 286.0, 400.0], [72.0, 186.0, 300.0]);
}

#[test]
fn main_axis_alignment_center_with_spacing() {
    check_alignment(MainAxisAlignment::Center, 14.0, [86.0, 200.0, 314.0], [36.0, 150.0, 264.0]);
}

#[test]
fn main_axis_alignment_space_evenly_with_spacing() {
    check_alignment(MainAxisAlignment::SpaceEvenly, 14.0, [43.0, 200.0, 357.0], [18.0, 150.0, 282.0]);
}

#[test]
fn main_axis_alignment_space_around_with_spacing() {
    let (mut t, root, flex, b) = alignment_case(MainAxisAlignment::SpaceAround, 14.0);
    assert!(close(dx(&t, b[0]), 28.6, 0.1));
    assert_eq!(dx(&t, b[1]), 200.0);
    assert!(close(dx(&t, b[2]), 371.3, 0.1));
    edit(&mut t, flex, |s| s.direction = Axis::Vertical);
    pump(&mut t, root);
    assert_eq!([dy(&t, b[0]), dy(&t, b[1]), dy(&t, b[2])], [12.0, 150.0, 288.0]);
}

#[test]
fn main_axis_alignment_space_between_with_spacing() {
    check_alignment(MainAxisAlignment::SpaceBetween, 14.0, [0.0, 200.0, 400.0], [0.0, 150.0, 300.0]);
}

#[test]
fn fit_loose() {
    let (mut t, root, _flex, b) = alignment_case(MainAxisAlignment::SpaceBetween, 0.0);
    assert_eq!([dx(&t, b[0]), dx(&t, b[1]), dx(&t, b[2])], [0.0, 200.0, 400.0]);
    set_flex(&mut t, b[0], 1, FlexFit::Loose);
    pump(&mut t, root);
    assert_eq!([dx(&t, b[0]), dx(&t, b[1]), dx(&t, b[2])], [0.0, 200.0, 400.0]);
    assert_eq!(t.size(b[0]).w, 100.0);
    t.set_prim(b[0], Prim::ConstrainedBox(Constraints::tight_for(Some(1000.0), Some(100.0))));
    pump(&mut t, root);
    assert_eq!([dx(&t, b[0]), dx(&t, b[1]), dx(&t, b[2])], [0.0, 300.0, 400.0]);
    assert_eq!([t.size(b[0]).w, t.size(b[1]).w, t.size(b[2]).w], [300.0, 100.0, 100.0]);
}

#[test]
fn flexible_with_main_axis_size_min() {
    let mut t = BoxTree::new();
    let b = three_squares(&mut t);
    let spec = FlexSpec { main_axis_size: MainAxisSize::Min, main_axis_alignment: MainAxisAlignment::SpaceBetween, ..FlexSpec::row() };
    let flex = flex_box(&mut t, spec, &b);
    let root = layout_box(&mut t, flex, Some(Constraints::max(500.0, 400.0)));
    assert_eq!([dx(&t, b[0]), dx(&t, b[1]), dx(&t, b[2])], [0.0, 100.0, 200.0]);
    assert_eq!(t.size(flex).w, 300.0);
    set_flex(&mut t, b[0], 1, FlexFit::Tight);
    pump(&mut t, root);
    assert_eq!([dx(&t, b[0]), dx(&t, b[1]), dx(&t, b[2])], [0.0, 300.0, 400.0]);
    assert_eq!(t.size(b[0]).w, 300.0);
    assert_eq!(t.size(flex).w, 500.0);
    set_flex(&mut t, b[0], 1, FlexFit::Loose);
    pump(&mut t, root);
    assert_eq!([dx(&t, b[0]), dx(&t, b[1]), dx(&t, b[2])], [0.0, 100.0, 200.0]);
    assert_eq!(t.size(b[0]).w, 100.0);
    assert_eq!(t.size(flex).w, 300.0);
}

#[test]
fn main_axis_size_min_inside_unconstrained() {
    let mut t = BoxTree::new();
    let b = three_squares(&mut t);
    let flex = flex_box(&mut t, FlexSpec { main_axis_size: MainAxisSize::Min, ..FlexSpec::row() }, &b);
    let parent = overflow_box(&mut t, unconstrained_parent(), flex);
    layout_box(&mut t, parent, None);
    assert_eq!(t.size(flex), Size::new(300.0, 100.0));
    set_flex(&mut t, b[1], 1, FlexFit::Loose);
    pump(&mut t, parent);
    assert_eq!(t.size(flex), Size::new(300.0, 100.0));
    edit_overflow(&mut t, parent, |s| s.max_w = Some(500.0)); // now with constrained boundaries
    pump(&mut t, parent);
    assert_eq!(t.size(flex), Size::new(300.0, 100.0));
    edit(&mut t, flex, |s| s.main_axis_size = MainAxisSize::Max);
    pump(&mut t, parent);
    assert_eq!(t.size(flex), Size::new(500.0, 100.0));
    edit(&mut t, flex, |s| s.main_axis_size = MainAxisSize::Min);
    set_flex(&mut t, b[1], 1, FlexFit::Tight);
    pump(&mut t, parent);
    assert_eq!(t.size(flex), Size::new(500.0, 100.0));
    edit_overflow(&mut t, parent, |s| s.max_w = Some(505.0));
    pump(&mut t, parent);
    assert_eq!(t.size(flex), Size::new(505.0, 100.0));
    assert!(t.errors.is_empty(), "{:?}", t.errors);
}

#[test]
fn main_axis_size_min_inside_unconstrained_tight_flex_is_an_error() {
    let mut t = BoxTree::new();
    let b = three_squares(&mut t);
    let flex = flex_box(&mut t, FlexSpec { main_axis_size: MainAxisSize::Min, ..FlexSpec::row() }, &b);
    set_flex(&mut t, b[1], 1, FlexFit::Tight);
    let parent = overflow_box(&mut t, unconstrained_parent(), flex);
    layout_box(&mut t, parent, None);
    assert!(!t.errors.is_empty());
    assert!(t.errors[0].message.starts_with("RenderFlex children have non-zero flex but incoming width constraints are unbounded."));
}

#[test]
fn main_axis_size_max_inside_unconstrained_loose_flex_is_an_error() {
    let mut t = BoxTree::new();
    let b = three_squares(&mut t);
    let flex = flex_box(&mut t, FlexSpec::row(), &b);
    set_flex(&mut t, b[1], 1, FlexFit::Loose);
    let parent = overflow_box(&mut t, unconstrained_parent(), flex);
    layout_box(&mut t, parent, None);
    assert!(!t.errors.is_empty());
}

#[test]
fn main_axis_size_min_inside_tightly_constrained() {
    let mut t = BoxTree::new();
    let b = three_squares(&mut t);
    let spec = FlexSpec { text_direction: TextDirection::Rtl, main_axis_size: MainAxisSize::Min, ..FlexSpec::row() };
    let flex = flex_box(&mut t, spec, &b);
    layout_box(&mut t, flex, None);
    assert!(t.node(flex).constraints.unwrap().has_tight_width());
    assert_eq!(t.global_offset(b[0]), Offset::new(700.0, 250.0));
    assert_eq!(t.global_offset(b[1]), Offset::new(600.0, 250.0));
    assert_eq!(t.global_offset(b[2]), Offset::new(500.0, 250.0));
    for x in b {
        assert_eq!(t.size(x), Size::new(100.0, 100.0));
    }
}

#[test]
fn flex_rtl() {
    let mut t = BoxTree::new();
    let b = three_squares(&mut t);
    let flex = flex_box(&mut t, FlexSpec::row(), &b);
    let root = layout_box(&mut t, flex, None);
    let step = |t: &mut BoxTree, f: &dyn Fn(&mut FlexSpec), pos: [(f64, f64); 3], size: (f64, f64)| {
        edit(t, flex, f);
        pump(t, root);
        for i in 0..3 {
            assert_eq!(t.global_offset(b[i]), Offset::new(pos[i].0, pos[i].1), "box{}", i + 1);
            assert_eq!(t.size(b[i]), Size::new(size.0, size.1));
        }
    };
    step(&mut t, &|_| {}, [(0.0, 250.0), (100.0, 250.0), (200.0, 250.0)], (100.0, 100.0));
    step(&mut t, &|s| s.main_axis_alignment = MainAxisAlignment::End, [(500.0, 250.0), (600.0, 250.0), (700.0, 250.0)], (100.0, 100.0));
    step(&mut t, &|s| s.text_direction = TextDirection::Rtl, [(200.0, 250.0), (100.0, 250.0), (0.0, 250.0)], (100.0, 100.0));
    step(&mut t, &|s| s.main_axis_alignment = MainAxisAlignment::Start, [(700.0, 250.0), (600.0, 250.0), (500.0, 250.0)], (100.0, 100.0));
    step(&mut t, &|s| s.cross_axis_alignment = CrossAxisAlignment::Start, [(700.0, 0.0), (600.0, 0.0), (500.0, 0.0)], (100.0, 100.0));
    step(&mut t, &|s| s.cross_axis_alignment = CrossAxisAlignment::End, [(700.0, 500.0), (600.0, 500.0), (500.0, 500.0)], (100.0, 100.0));
    step(&mut t, &|s| s.vertical_direction = VerticalDirection::Up, [(700.0, 0.0), (600.0, 0.0), (500.0, 0.0)], (100.0, 100.0));
    step(&mut t, &|s| s.cross_axis_alignment = CrossAxisAlignment::Start, [(700.0, 500.0), (600.0, 500.0), (500.0, 500.0)], (100.0, 100.0));
    step(&mut t, &|s| s.direction = Axis::Vertical, [(700.0, 500.0), (700.0, 400.0), (700.0, 300.0)], (100.0, 100.0));
    step(&mut t, &|s| s.cross_axis_alignment = CrossAxisAlignment::End, [(0.0, 500.0), (0.0, 400.0), (0.0, 300.0)], (100.0, 100.0));
    step(&mut t, &|s| s.cross_axis_alignment = CrossAxisAlignment::Stretch, [(0.0, 500.0), (0.0, 400.0), (0.0, 300.0)], (800.0, 100.0));
    step(&mut t, &|s| s.text_direction = TextDirection::Ltr, [(0.0, 500.0), (0.0, 400.0), (0.0, 300.0)], (800.0, 100.0));
    step(&mut t, &|s| s.cross_axis_alignment = CrossAxisAlignment::Start, [(0.0, 500.0), (0.0, 400.0), (0.0, 300.0)], (100.0, 100.0));
    step(&mut t, &|s| s.cross_axis_alignment = CrossAxisAlignment::End, [(700.0, 500.0), (700.0, 400.0), (700.0, 300.0)], (100.0, 100.0));
    step(&mut t, &|s| s.vertical_direction = VerticalDirection::Down, [(700.0, 0.0), (700.0, 100.0), (700.0, 200.0)], (100.0, 100.0));
    step(&mut t, &|s| s.main_axis_alignment = MainAxisAlignment::End, [(700.0, 300.0), (700.0, 400.0), (700.0, 500.0)], (100.0, 100.0));
}

#[test]
fn children_with_no_baselines_are_top_aligned() {
    let mut t = BoxTree::new();
    let box1 = square(&mut t, 100.0, 100.0);
    let box2 = square(&mut t, 100.0, 100.0);
    let spec = FlexSpec {
        cross_axis_alignment: CrossAxisAlignment::Baseline,
        text_baseline: Some(TextBaseline::Alphabetic),
        vertical_direction: VerticalDirection::Up,
        ..FlexSpec::row()
    };
    let flex = flex_box(&mut t, spec, &[box1, box2]);
    let root = layout_box(&mut t, flex, None);
    assert_eq!(t.global_offset(box1).y, 0.0);
    assert_eq!(t.global_offset(box2).y, 0.0);
    edit(&mut t, flex, |s| s.vertical_direction = VerticalDirection::Down);
    pump(&mut t, root);
    assert_eq!(t.global_offset(box1).y, 0.0);
    assert_eq!(t.global_offset(box2).y, 0.0);
}

#[test]
fn vertical_flex_baseline() {
    let mut t = BoxTree::new();
    let sq = Constraints::tight_for(Some(100.0), Some(100.0));
    let baseline_box = |t: &mut BoxTree| {
        let inner = custom(t, FlowBaselineTestBox { grid_count: 1, baseline_placer: |_| Some(10.0) });
        add(t, Prim::ConstrainedBox(sq), &[inner])
    };
    let box1 = baseline_box(&mut t);
    let box2 = baseline_box(&mut t);
    let f = [cbox(&mut t, sq), cbox(&mut t, sq), cbox(&mut t, sq)];
    let flex = flex_box(&mut t, FlexSpec::column(), &[f[0], box1, f[1], box2, f[2]]);
    let root = layout_box(&mut t, flex, None);
    let flex_height = t.size(flex).h;
    let c = t.node(flex).constraints.unwrap();
    assert_eq!(dry_base(&mut t, flex, c), Some(100.0 + 10.0));
    edit(&mut t, flex, |s| s.main_axis_alignment = MainAxisAlignment::End);
    pump(&mut t, root);
    assert_eq!(dry_base(&mut t, flex, c), Some(flex_height - 400.0 + 10.0));
    edit(&mut t, flex, |s| s.vertical_direction = VerticalDirection::Up);
    pump(&mut t, root);
    assert_eq!(dry_base(&mut t, flex, c), Some(300.0 + 10.0));
    edit(&mut t, flex, |s| s.main_axis_alignment = MainAxisAlignment::Start);
    pump(&mut t, root);
    assert_eq!(dry_base(&mut t, flex, c), Some(flex_height - 200.0 + 10.0));
}

#[test]
fn intrinsics_main_axis_with_render_aspect_ratio_1() {
    let mut t = BoxTree::new();
    let box1 = square(&mut t, 100.0, 100.0);
    let box2 = square(&mut t, 100.0, 100.0);
    let inner = square(&mut t, 100.0, 100.0);
    let box3 = add(&mut t, Prim::AspectRatio(1.0), &[inner]);
    let flex = flex_box(&mut t, FlexSpec::row(), &[box1, box2, box3]);
    set_flex(&mut t, box2, 1, FlexFit::Tight); // In intrinsics FlexFit.tight should have no effect.
    assert_eq!(min_w(&mut t, flex, INF), 300.0);
    assert_eq!(max_w(&mut t, flex, INF), 300.0);
    assert_eq!(min_w(&mut t, flex, 300.0), 200.0 + 300.0);
    assert_eq!(max_w(&mut t, flex, 300.0), 200.0 + 300.0);
    assert_eq!(min_w(&mut t, flex, 500.0), 200.0 + 500.0);
    assert_eq!(max_w(&mut t, flex, 500.0), 200.0 + 500.0);
}

fn spacing_intrinsics(direction: Axis) {
    let mut t = BoxTree::new();
    let b = three_squares(&mut t);
    let flex = flex_box(&mut t, FlexSpec { direction, spacing: 16.0, ..FlexSpec::row() }, &b);
    let (main, cross) = (332.0, 100.0);
    let (w, h) = if direction == Axis::Horizontal { (main, cross) } else { (cross, main) };
    for e in [INF, 300.0, 500.0] {
        assert_eq!(min_w(&mut t, flex, e), w);
        assert_eq!(max_w(&mut t, flex, e), w);
        assert_eq!(min_h(&mut t, flex, e), h);
        assert_eq!(max_h(&mut t, flex, e), h);
    }
}

#[test]
fn intrinsics_main_cross_horizontal_with_spacing() {
    spacing_intrinsics(Axis::Horizontal);
}

#[test]
fn intrinsics_main_cross_vertical_with_spacing() {
    spacing_intrinsics(Axis::Vertical);
}

fn flow_layout_case(flex2: u32, flex3: u32) -> (BoxTree, BoxId) {
    let mut t = BoxTree::new();
    let engine = FixedTextEngine;
    let text = || ParagraphSpec::plain(&["A"; 3].join("\u{200B}"), 10.0);
    let box1 = square(&mut t, 5.0, 5.0);
    let box2 = crate::render::layout::compose::text(&mut t, &engine, text());
    let box3 = crate::render::layout::compose::text(&mut t, &engine, text());
    let flex = flex_box(&mut t, FlexSpec::row(), &[box1, box2, box3]);
    set_flex(&mut t, box2, flex2, FlexFit::Tight); // In intrinsics FlexFit.tight should have no effect.
    set_flex(&mut t, box3, flex3, FlexFit::Tight);
    (t, flex)
}

#[test]
fn intrinsics_cross_axis_ascending_flex_flow_layout() {
    let (mut t, flex) = flow_layout_case(1, 2);
    for (e, h) in [(INF, 10.0), (95.0, 10.0), (94.0, 20.0), (65.0, 20.0), (35.0, 30.0)] {
        assert_eq!(min_h(&mut t, flex, e), h, "min at {e}");
        assert_eq!(max_h(&mut t, flex, e), h, "max at {e}");
    }
}

#[test]
fn intrinsics_cross_axis_descending_flex_flow_layout() {
    let (mut t, flex) = flow_layout_case(2, 1);
    for (e, h) in [(INF, 10.0), (95.0, 10.0), (65.0, 20.0), (35.0, 30.0)] {
        assert_eq!(min_h(&mut t, flex, e), h, "min at {e}");
        assert_eq!(max_h(&mut t, flex, e), h, "max at {e}");
    }
}

fn baseline_flow_case(placer1: fn(f64) -> Option<f64>, placer2: fn(f64) -> Option<f64>) -> (BoxTree, BoxId) {
    let mut t = BoxTree::new();
    let box1 = custom(&mut t, FlowBaselineTestBox { grid_count: 10, baseline_placer: placer1 });
    let box2 = custom(&mut t, FlowBaselineTestBox { grid_count: 10, baseline_placer: placer2 });
    let spec = FlexSpec {
        text_baseline: Some(TextBaseline::Alphabetic),
        cross_axis_alignment: CrossAxisAlignment::Baseline,
        ..FlexSpec::row()
    };
    let flex = flex_box(&mut t, spec, &[box1, box2]);
    set_flex(&mut t, box1, 2, FlexFit::Tight);
    set_flex(&mut t, box2, 1, FlexFit::Loose);
    (t, flex)
}

#[test]
fn intrinsics_baseline_aligned_flex_flow_compute_dry_layout() {
    let (mut t, flex) = baseline_flow_case(|_| Some(0.0), Some);
    let c = Constraints::loose(Size::new(200.0, 100.0));
    assert_eq!(dry(&mut t, flex, c), Size::new(200.0, 30.0));
    assert_eq!(dry_base(&mut t, flex, c), Some(20.0));
    let c = Constraints::loose(Size::new(300.0, 100.0));
    assert_eq!(dry(&mut t, flex, c), Size::new(300.0, 20.0));
    assert_eq!(dry_base(&mut t, flex, c), Some(10.0));
}

#[test]
fn intrinsics_baseline_aligned_children_cross_intrinsic_size() {
    let (mut t, flex) = baseline_flow_case(|_| Some(0.0), Some);
    assert_eq!(max_h(&mut t, flex, 200.0), 30.0);
    assert_eq!(min_h(&mut t, flex, 200.0), 30.0);
    assert_eq!(max_h(&mut t, flex, 300.0), 20.0);
    assert_eq!(min_h(&mut t, flex, 300.0), 20.0);
}

#[test]
fn intrinsics_children_with_no_baselines_do_not_affect_the_baseline_location() {
    let (mut t, flex) = baseline_flow_case(Some, |_| None);
    let c = Constraints::loose(Size::new(200.0, 100.0));
    assert_eq!(dry(&mut t, flex, c), Size::new(200.0, 20.0));
    assert_eq!(dry_base(&mut t, flex, c), Some(10.0));
    let c = Constraints::loose(Size::new(300.0, 100.0));
    assert_eq!(dry(&mut t, flex, c), Size::new(300.0, 10.0));
    assert_eq!(dry_base(&mut t, flex, c), Some(10.0));
}

/// stack_test.dart "Stack in Flex can layout with no children".
#[test]
fn stack_in_flex_can_layout_with_no_children() {
    let mut t = BoxTree::new();
    let stack = add(&mut t, Prim::Stack(StackSpec::default()), &[]);
    let flex = flex_box(&mut t, FlexSpec { main_axis_alignment: MainAxisAlignment::SpaceEvenly, ..FlexSpec::row() }, &[stack]);
    layout_box(&mut t, flex, Some(Constraints::tight(Size::new(100.0, 100.0))));
    assert!(t.errors.is_empty(), "{:?}", t.errors);
}

/// baseline_test.dart "RenderFlex and RenderIgnoreBaseline (control test -- with baseline)": a baseline-aligned
/// row places its children on the highest baseline.
#[test]
fn flex_baseline_alignment_places_children_on_the_baseline() {
    let mut t = BoxTree::new();
    let engine = FixedTextEngine;
    let a = crate::render::layout::compose::text(&mut t, &engine, ParagraphSpec::plain("a", 10.0));
    let b = crate::render::layout::compose::text(&mut t, &engine, ParagraphSpec::plain("b", 30.0));
    let spec = FlexSpec { cross_axis_alignment: CrossAxisAlignment::Baseline, text_baseline: Some(TextBaseline::Alphabetic), ..FlexSpec::row() };
    let flex = flex_box(&mut t, spec, &[a, b]);
    layout_box(&mut t, flex, None);
    // Ascents 8 and 24: the small text moves down by 16; the row is max ascent + max descent = 24 + 6.
    assert_eq!(t.offset(a), Offset::new(0.0, 16.0));
    assert_eq!(t.offset(b), Offset::new(10.0, 0.0));
    assert_eq!(t.size(flex), Size::new(800.0, 600.0)); // tight view
    let c = Constraints::loose(Size::new(800.0, 600.0));
    assert_eq!(dry(&mut t, flex, c), Size::new(800.0, 30.0));
    assert_eq!(super::super::prim::actual_baseline(&mut t, flex, TextBaseline::Alphabetic), Some(24.0));
}
