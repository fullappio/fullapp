//! The subtle cases listed by the design (conception § 1.4 and § 2), composed like the exported Dart composes them.
//! Expected numbers follow Flutter's rules (the source line is given for each).

use super::*;
use crate::render::layout::compose::{self, ContainerSpec};
use crate::render::layout::geom::{Axis, Edges, Offset};
use crate::render::layout::prim::{CrossAxisAlignment, FlexSpec, MainAxisAlignment, MainAxisSize, StackSpec};
use crate::render::layout::text::fixed::FixedTextEngine;
use crate::render::layout::text::ParagraphSpec;
use crate::render::layout::tree::{Border, Decoration, Overflow, Positioned};

fn root_in(t: &mut BoxTree, b: BoxId, c: Constraints) -> BoxId {
    layout_with(t, b, Some(c), Alignment::TOP_LEFT)
}

// ---- Flex in an unbounded main axis (flex.dart:1045, conception § 2.2-8, § 2.10) ----

#[test]
fn expanded_in_a_scrollable_column_is_an_error_with_a_fallback() {
    let mut t = BoxTree::new();
    let a = square(&mut t, 50.0, 100.0);
    let empty = compose::container(&mut t, ContainerSpec::default());
    let expanded = compose::expanded(&mut t, 1, empty);
    let column = compose::flex(&mut t, FlexSpec::column(), &[a, expanded]);
    let scroll = compose::scroll_view(&mut t, Axis::Vertical, 0.0, Some(column));
    let root = root_in(&mut t, scroll, Constraints::loose(Size::new(300.0, 400.0)));
    assert_eq!(t.errors.len(), 1);
    assert!(t.errors[0].message.starts_with("RenderFlex children have non-zero flex but incoming height constraints are unbounded."));
    assert_eq!(t.errors[0].box_id, column);
    // Release behaviour: the Expanded child is laid out like the others (the empty Container is 0 high when
    // unbounded, container.dart:385, and as wide as the loose cross axis allows), the Column shrink-wraps.
    assert_eq!(t.size(empty), Size::new(300.0, 0.0));
    assert_eq!(t.size(column), Size::new(300.0, 100.0));
    assert_eq!(t.size(scroll), Size::new(300.0, 100.0));
    // Laying out again does not duplicate the error.
    pump(&mut t, root);
    assert_eq!(t.errors.len(), 1);
}

#[test]
fn flexible_with_main_axis_size_min_in_a_scrollable_is_fine() {
    let mut t = BoxTree::new();
    let a = square(&mut t, 50.0, 100.0);
    let b = square(&mut t, 50.0, 30.0);
    let flexible = compose::flexible(&mut t, 1, b);
    let column = compose::flex(&mut t, FlexSpec { main_axis_size: MainAxisSize::Min, ..FlexSpec::column() }, &[a, flexible]);
    let scroll = compose::scroll_view(&mut t, Axis::Vertical, 0.0, Some(column));
    root_in(&mut t, scroll, Constraints::loose(Size::new(300.0, 400.0)));
    assert!(t.errors.is_empty());
    assert_eq!(t.size(column).h, 130.0);
}

#[test]
fn stretch_with_an_unbounded_cross_axis_is_an_error() {
    let mut t = BoxTree::new();
    let a = compose::container(&mut t, ContainerSpec { width: Some(20.0), ..ContainerSpec::default() });
    let row = compose::flex(&mut t, FlexSpec { cross_axis_alignment: CrossAxisAlignment::Stretch, ..FlexSpec::row() }, &[a]);
    let scroll = compose::scroll_view(&mut t, Axis::Vertical, 0.0, Some(row));
    root_in(&mut t, scroll, Constraints::loose(Size::new(300.0, 400.0)));
    // tightFor(height: ∞) reaches the child: an infinite size, replaced by the smallest one.
    assert!(t.errors.iter().any(|e| e.message.contains("was given an infinite size during layout")));
    assert!(t.size(a).h.is_finite());
}

/// medica: a FullButton of width double.infinity in a Row (`ConstrainedBox(tightFor(width: ∞))` without a
/// bound): `BoxConstraints.debugAssertIsValid` is the first error Flutter reports, once (not for each box below).
#[test]
fn a_tight_infinite_width_in_a_row_forces_an_infinite_width() {
    let mut t = BoxTree::new();
    let inner = square(&mut t, 20.0, 20.0);
    let padded = compose::padding(&mut t, Edges::all(4.0), Some(inner));
    let wide = compose::sized_box(&mut t, Some(f64::INFINITY), Some(40.0), Some(padded));
    let row = compose::flex(&mut t, FlexSpec::row(), &[wide]);
    root_in(&mut t, row, Constraints::loose(Size::new(300.0, 400.0)));
    let forcing: Vec<&crate::render::layout::LayoutError> = t.errors.iter().filter(|e| e.message.starts_with("BoxConstraints forces an infinite width.")).collect();
    assert_eq!(forcing.len(), 1, "{:?}", t.errors);
    assert_eq!(forcing[0].summary(), "BoxConstraints forces an infinite width.");
}

// ---- Align (shifted_box.dart:459) ----

#[test]
fn align_expands_when_bounded_and_shrink_wraps_with_a_factor() {
    let mut t = BoxTree::new();
    let child = square(&mut t, 50.0, 40.0);
    let a = compose::align(&mut t, Alignment::BOTTOM_RIGHT, Some(child));
    let root = root_in(&mut t, a, Constraints::loose(Size::new(300.0, 200.0)));
    assert_eq!(t.size(a), Size::new(300.0, 200.0));
    assert_eq!(t.offset(child), Offset::new(250.0, 160.0));
    t.set_prim(a, Prim::Align { alignment: Alignment::BOTTOM_RIGHT, width_factor: Some(2.0), height_factor: None });
    pump(&mut t, root);
    assert_eq!(t.size(a), Size::new(100.0, 200.0));
    assert_eq!(t.offset(child), Offset::new(50.0, 160.0));
    // Unbounded: shrink-wraps without a factor.
    t.set_prim(a, Prim::Align { alignment: Alignment::CENTER, width_factor: None, height_factor: None });
    let column = compose::flex(&mut t, FlexSpec { cross_axis_alignment: CrossAxisAlignment::Start, ..FlexSpec::column() }, &[a]);
    let scroll = compose::scroll_view(&mut t, Axis::Vertical, 0.0, Some(column));
    root_in(&mut t, scroll, Constraints::loose(Size::new(300.0, 200.0)));
    assert_eq!(t.size(a), Size::new(300.0, 40.0));
}

/// Conception § 1.4 row 15: a Column containing an aligned child is as wide as its parent allows.
#[test]
fn column_with_an_aligned_child_takes_the_full_width() {
    let mut t = BoxTree::new();
    let child = square(&mut t, 50.0, 40.0);
    let a = compose::align(&mut t, Alignment::CENTER_RIGHT, Some(child));
    let column = compose::flex(&mut t, FlexSpec { main_axis_size: MainAxisSize::Min, ..FlexSpec::column() }, &[a]);
    root_in(&mut t, column, Constraints::loose(Size::new(300.0, 400.0)));
    assert_eq!(t.size(column), Size::new(300.0, 40.0));
    assert_eq!(t.global_offset(child), Offset::new(250.0, 0.0));
}

// ---- Container (widgets/container.dart) ----

#[test]
fn container_width_and_height_are_tight_constraints() {
    let mut t = BoxTree::new();
    let c = compose::container(&mut t, ContainerSpec { width: Some(100.0), height: Some(50.0), ..ContainerSpec::default() });
    assert_eq!(t.node(c).prim.flutter_name(), "RenderConstrainedBox");
    let root = root_in(&mut t, c, Constraints::loose(Size::new(300.0, 300.0)));
    assert_eq!(t.size(c), Size::new(100.0, 50.0));
    // A tight parent wins (enforce, box.dart:222).
    let _ = root;
    root_in(&mut t, c, Constraints::tight(Size::new(300.0, 300.0)));
    assert_eq!(t.size(c), Size::new(300.0, 300.0));
    // `constraints.tighten(width:)`: the width is clamped into the Container's own constraints.
    let d = compose::container(
        &mut t,
        ContainerSpec { width: Some(500.0), constraints: Some(Constraints::new(10.0, 200.0, 0.0, INF)), ..ContainerSpec::default() },
    );
    root_in(&mut t, d, Constraints::loose(Size::new(300.0, 300.0)));
    // Not tight in height: the empty Container fills the bounded height.
    assert_eq!(t.size(d), Size::new(200.0, 300.0));
    assert!(t.errors.is_empty());
}

/// Conception § 1.4 row 8: a Container with a child writes `alignment:`, so it takes all the bounded room.
#[test]
fn container_with_alignment_fills_a_bounded_parent() {
    let mut t = BoxTree::new();
    let child = square(&mut t, 20.0, 20.0);
    let c = compose::container(&mut t, ContainerSpec { alignment: Some(Alignment::CENTER), child: Some(child), ..ContainerSpec::default() });
    root_in(&mut t, c, Constraints::loose(Size::new(300.0, 400.0)));
    assert_eq!(t.size(c), Size::new(300.0, 400.0));
    assert_eq!(t.global_offset(child), Offset::new(140.0, 190.0));
    // Without alignment it hugs its child.
    let child2 = square(&mut t, 20.0, 20.0);
    let c2 = compose::container(&mut t, ContainerSpec { child: Some(child2), ..ContainerSpec::default() });
    root_in(&mut t, c2, Constraints::loose(Size::new(300.0, 400.0)));
    assert_eq!(t.size(c2), Size::new(20.0, 20.0));
}

/// Conception § 1.4 row 9: an empty Container fills a bounded parent, is 0 when unbounded.
#[test]
fn empty_container_fills_bounded_and_collapses_unbounded() {
    let mut t = BoxTree::new();
    let c = compose::container(&mut t, ContainerSpec { color: Some(0xFF00FF00), ..ContainerSpec::default() });
    root_in(&mut t, c, Constraints::loose(Size::new(300.0, 400.0)));
    assert_eq!(t.size(c), Size::new(300.0, 400.0));
    let e = compose::container(&mut t, ContainerSpec::default());
    let column = compose::flex(&mut t, FlexSpec { cross_axis_alignment: CrossAxisAlignment::Start, ..FlexSpec::column() }, &[e]);
    let scroll = compose::scroll_view(&mut t, Axis::Vertical, 0.0, Some(column));
    root_in(&mut t, scroll, Constraints::loose(Size::new(300.0, 400.0)));
    // Width: the Column's non-flex constraints are loose on the cross axis (max 300) → the LimitedBox keeps it.
    assert_eq!(t.size(e), Size::new(300.0, 0.0));
    // Stack with an empty Container: the Stack takes all the room (conception § 1.4 row 16).
    let e2 = compose::container(&mut t, ContainerSpec::default());
    let stack = compose::stack(&mut t, StackSpec::default(), &[e2]);
    root_in(&mut t, stack, Constraints::loose(Size::new(300.0, 400.0)));
    assert_eq!(t.size(stack), Size::new(300.0, 400.0));
}

/// Conception § 1.4 row 10: the border's width is added to the padding (`_paddingIncludingDecoration`).
#[test]
fn container_border_insets_its_child() {
    let mut t = BoxTree::new();
    let child = square(&mut t, 20.0, 20.0);
    let decoration = Decoration { border: Some(Border::all(2.0, 0xFF000000)), ..Decoration::default() };
    let c = compose::container(
        &mut t,
        ContainerSpec {
            padding: Some(Edges::all(8.0)),
            decoration: Some(decoration),
            margin: Some(Edges::symmetric(16.0, 0.0)),
            child: Some(child),
            ..ContainerSpec::default()
        },
    );
    root_in(&mut t, c, Constraints::loose(Size::new(300.0, 400.0)));
    assert_eq!(t.global_offset(child), Offset::new(16.0 + 2.0 + 8.0, 2.0 + 8.0));
    assert_eq!(t.size(c), Size::new(16.0 + 20.0 + 20.0 + 16.0, 20.0 + 20.0));
    // Order of the composition, outside in (container.dart:381-440).
    let mut names = vec![];
    let mut cur = Some(c);
    while let Some(id) = cur {
        names.push(t.node(id).origin.flutter);
        cur = t.node(id).children.first().copied();
    }
    assert_eq!(names[..3], ["Padding", "DecoratedBox", "Padding"]);
}

// ---- Flex details ----

/// Conception § 1.4 row 6: `mainAxisSize.max` and the parent's minimums on both axes.
#[test]
fn column_in_a_tight_width_is_full_width() {
    let mut t = BoxTree::new();
    let a = square(&mut t, 40.0, 40.0);
    let column = compose::flex(&mut t, FlexSpec::column(), &[a]);
    root_in(&mut t, column, Constraints::new(300.0, 300.0, 0.0, 500.0));
    assert_eq!(t.size(column), Size::new(300.0, 500.0));
    assert_eq!(t.offset(a), Offset::new(130.0, 0.0));
}

/// Conception § 1.4 row 12: a non-flex child of a Row is unbounded on the main axis: a long text overflows.
#[test]
fn long_text_in_a_row_overflows_instead_of_wrapping() {
    let mut t = BoxTree::new();
    let text = compose::text(&mut t, &FixedTextEngine, ParagraphSpec::plain("aaaa bbbb cccc dddd", 10.0));
    let row = compose::flex(&mut t, FlexSpec::row(), &[text]);
    root_in(&mut t, row, Constraints::loose(Size::new(100.0, 100.0)));
    assert_eq!(t.size(text), Size::new(190.0, 10.0));
    assert_eq!(t.node(row).overflow, Some(Overflow::Flex { axis: Axis::Horizontal, amount: 90.0 }));
    // In an Expanded it wraps.
    compose::expanded(&mut t, 1, text);
    root_in(&mut t, row, Constraints::loose(Size::new(100.0, 100.0)));
    assert_eq!(t.size(text), Size::new(100.0, 20.0));
    assert_eq!(t.node(row).overflow, None);
}

/// Conception § 1.4 row 13: the export's spacing is SizedBox children (`divide`), so spaceBetween spreads the free
/// space over 2n−1 children.
#[test]
fn space_between_with_divided_sized_boxes() {
    let mut t = BoxTree::new();
    let a = square(&mut t, 50.0, 10.0);
    let gap1 = compose::sized_box(&mut t, Some(10.0), None, None);
    let b = square(&mut t, 50.0, 10.0);
    let gap2 = compose::sized_box(&mut t, Some(10.0), None, None);
    let c = square(&mut t, 50.0, 10.0);
    let spec = FlexSpec { main_axis_alignment: MainAxisAlignment::SpaceBetween, ..FlexSpec::row() };
    let row = compose::flex(&mut t, spec, &[a, gap1, b, gap2, c]);
    root_in(&mut t, row, Constraints::loose(Size::new(370.0, 100.0)));
    // Free space 370 − 170 = 200 over 4 gaps = 50.
    assert_eq!([t.offset(a).x, t.offset(b).x, t.offset(c).x], [0.0, 160.0, 320.0]);
}

/// widgets/spacer.dart: `Expanded(flex, SizedBox.shrink())`.
#[test]
fn spacer_pushes_to_the_end() {
    let mut t = BoxTree::new();
    let a = square(&mut t, 50.0, 10.0);
    let s1 = compose::spacer(&mut t, 1);
    let b = square(&mut t, 50.0, 10.0);
    let s2 = compose::spacer(&mut t, 3);
    let row = compose::flex(&mut t, FlexSpec::row(), &[a, s1, b, s2]);
    root_in(&mut t, row, Constraints::loose(Size::new(300.0, 100.0)));
    // 200 free: 50 for flex 1, 150 for flex 3 (spacePerFlex computed once, flex.dart:1183).
    assert_eq!(t.size(s1), Size::new(50.0, 0.0));
    assert_eq!(t.offset(b).x, 100.0);
    assert_eq!(t.size(s2).w, 150.0);
}

/// Conception § 1.4 row 26: a Divider in a Row is 0 wide (`SizedBox(height: 16, Center(Container(height: t)))`).
#[test]
fn divider_in_a_row_is_zero_wide() {
    let mut t = BoxTree::new();
    let line = compose::container(&mut t, ContainerSpec { height: Some(1.0), color: Some(0xFFCCCCCC), ..ContainerSpec::default() });
    let center = compose::center(&mut t, Some(line));
    let divider = compose::sized_box(&mut t, None, Some(16.0), Some(center));
    let other = square(&mut t, 50.0, 10.0);
    let row = compose::flex(&mut t, FlexSpec::row(), &[divider, other]);
    root_in(&mut t, row, Constraints::loose(Size::new(300.0, 100.0)));
    assert_eq!(t.size(divider), Size::new(0.0, 16.0));
    // In a Column it spans the width.
    let column = compose::flex(&mut t, FlexSpec { cross_axis_alignment: CrossAxisAlignment::Stretch, ..FlexSpec::column() }, &[divider]);
    root_in(&mut t, column, Constraints::loose(Size::new(300.0, 100.0)));
    assert_eq!(t.size(divider), Size::new(300.0, 16.0));
    assert_eq!(t.size(line), Size::new(300.0, 1.0));
}

// ---- Stack ----

#[test]
fn stack_with_an_aligned_child_takes_the_full_size() {
    let mut t = BoxTree::new();
    let child = square(&mut t, 30.0, 30.0);
    let a = compose::align(&mut t, Alignment::CENTER, Some(child));
    let other = square(&mut t, 50.0, 50.0);
    let stack = compose::stack(&mut t, StackSpec::default(), &[other, a]);
    root_in(&mut t, stack, Constraints::loose(Size::new(300.0, 200.0)));
    assert_eq!(t.size(stack), Size::new(300.0, 200.0));
    assert_eq!(t.offset(other), Offset::new(0.0, 0.0));
    assert_eq!(t.global_offset(child), Offset::new(135.0, 85.0));
}

#[test]
fn stack_of_positioned_children_needs_bounded_constraints() {
    let mut t = BoxTree::new();
    let child = square(&mut t, 30.0, 30.0);
    compose::positioned(&mut t, Positioned { left: Some(10.0), ..Positioned::default() }, child);
    let stack = compose::stack(&mut t, StackSpec::default(), &[child]);
    let column = compose::flex(&mut t, FlexSpec::column(), &[stack]);
    let scroll = compose::scroll_view(&mut t, Axis::Vertical, 0.0, Some(column));
    root_in(&mut t, scroll, Constraints::loose(Size::new(300.0, 200.0)));
    assert!(t.errors.iter().any(|e| e.box_id == stack));
    assert_eq!(t.size(stack), Size::new(300.0, 0.0));
}

/// Conception § 1.4 row 17: the outer padding is around the widget's own size.
#[test]
fn padding_around_a_fixed_width() {
    let mut t = BoxTree::new();
    let inner = compose::sized_box(&mut t, Some(200.0), Some(50.0), None);
    let p = compose::padding(&mut t, Edges::all(16.0), Some(inner));
    root_in(&mut t, p, Constraints::loose(Size::new(400.0, 400.0)));
    assert_eq!(t.size(p), Size::new(232.0, 82.0));
}

/// Conception § 1.4 row 21: AspectRatio in a parent bounded only in height.
#[test]
fn aspect_ratio_bounded_in_height_only() {
    let mut t = BoxTree::new();
    let ar = compose::aspect_ratio(&mut t, 2.0, None);
    let row = compose::flex(&mut t, FlexSpec::row(), &[ar]);
    root_in(&mut t, row, Constraints::loose(Size::new(800.0, 100.0)));
    assert_eq!(t.size(ar), Size::new(200.0, 100.0));
}

// ---- Scroll view (single_child_scroll_view.dart:455-515) ----

#[test]
fn scroll_view_unbounded_main_axis_and_clamped_offset() {
    let mut t = BoxTree::new();
    let tall = square(&mut t, 100.0, 1000.0);
    let column = compose::flex(&mut t, FlexSpec::column(), &[tall]);
    let scroll = compose::scroll_view(&mut t, Axis::Vertical, 5000.0, Some(column));
    root_in(&mut t, scroll, Constraints::loose(Size::new(300.0, 400.0)));
    assert_eq!(t.node(column).constraints, Some(Constraints::new(0.0, 300.0, 0.0, INF)));
    // The cross axis shrink-wraps (no minimum), the main axis is the content's.
    assert_eq!(t.size(column), Size::new(100.0, 1000.0));
    assert_eq!(t.size(scroll), Size::new(100.0, 400.0));
    assert_eq!(t.node(scroll).scroll_extent, 600.0);
    assert_eq!(t.offset(column), Offset::new(0.0, -600.0));
    assert_eq!(t.node(scroll).overflow, Some(Overflow::Visual));
    assert_eq!(dry(&mut t, scroll, Constraints::loose(Size::new(300.0, 400.0))), Size::new(100.0, 400.0));
}

// ---- IntrinsicHeight around a Row (widgets/flex.rs:323-326) ----

#[test]
fn intrinsic_height_row_stretches_to_the_tallest_child() {
    let mut t = BoxTree::new();
    let a = square(&mut t, 50.0, 80.0);
    let b = compose::container(&mut t, ContainerSpec { width: Some(10.0), color: Some(0xFF000000), ..ContainerSpec::default() });
    let row = compose::flex(&mut t, FlexSpec { cross_axis_alignment: CrossAxisAlignment::Stretch, ..FlexSpec::row() }, &[a, b]);
    let ih = compose::intrinsic_height(&mut t, Some(row));
    root_in(&mut t, ih, Constraints::loose(Size::new(300.0, 400.0)));
    assert_eq!(t.size(ih), Size::new(300.0, 80.0));
    assert_eq!(t.size(b), Size::new(10.0, 80.0));
}

// ---- Material buttons and transforms (step 4, family 2) ----

/// `_RenderInputPadding` (button_style_button.dart:697): at least the tap target, the child centred; a tight
/// parent wins (a 30-high SizedBox around a button).
#[test]
fn input_padding_grows_to_the_tap_target_unless_the_parent_is_tight() {
    let mut t = BoxTree::new();
    let button = square(&mut t, 64.0, 40.0);
    let padded = compose::input_padding(&mut t, Size::new(48.0, 48.0), Some(button));
    root_in(&mut t, padded, Constraints::loose(Size::new(300.0, 300.0)));
    assert_eq!(t.size(padded), Size::new(64.0, 48.0));
    assert_eq!(t.offset(button), Offset::new(0.0, 4.0));

    let mut t = BoxTree::new();
    let inner = compose::constrained_box(&mut t, Constraints { min_w: 64.0, max_w: f64::INFINITY, min_h: 40.0, max_h: f64::INFINITY }, None);
    let padded = compose::input_padding(&mut t, Size::new(48.0, 48.0), Some(inner));
    let sized = compose::sized_box(&mut t, None, Some(30.0), Some(padded));
    root_in(&mut t, sized, Constraints::loose(Size::new(300.0, 300.0)));
    assert_eq!(t.size(sized), Size::new(64.0, 30.0));
    assert_eq!(t.size(inner), Size::new(64.0, 30.0));
}

/// `WidgetTester.getRect` of a child under `Transform.rotate`: its two corners mapped around the centre.
#[test]
fn a_rotated_child_spans_its_two_mapped_corners() {
    use crate::render::layout::tree::Transform;
    let mut t = BoxTree::new();
    let child = square(&mut t, 60.0, 40.0);
    let a = 30f64.to_radians();
    let tr = Transform { matrix: [a.cos(), a.sin(), -a.sin(), a.cos(), 0.0, 0.0], origin: Offset::ZERO, alignment: Some(Alignment::CENTER), perspective: [0.0; 2] };
    let rotated = compose::transform(&mut t, tr, Some(child));
    let padded = compose::padding(&mut t, Edges::ltrb(0.0, 60.0, 0.0, 0.0), Some(rotated));
    root_in(&mut t, padded, Constraints::loose(Size::new(300.0, 300.0)));
    assert_eq!(t.global_rect(rotated).w, 60.0);
    let r = t.global_rect(child);
    let near = |a: f64, b: f64| (a - b).abs() < 0.01;
    assert!(near(r.x, 14.02) && near(r.y, 47.68) && near(r.w, 31.96) && near(r.h, 64.64), "{r:?}");
}
