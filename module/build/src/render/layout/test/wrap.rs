//! rendering/wrap_test.dart (+ RenderWrap placement).

use super::*;
use crate::render::layout::geom::{Axis, Offset};
use crate::render::layout::prim::{WrapAlignment, WrapCrossAlignment, WrapSpec};
use crate::render::layout::text::fixed::FixedTextEngine;
use crate::render::layout::text::ParagraphSpec;

fn min80(t: &mut BoxTree) -> BoxId {
    cbox(t, Constraints::new(80.0, INF, 80.0, INF))
}

fn wrap_of(t: &mut BoxTree, direction: Axis, children: &[BoxId]) -> BoxId {
    add(t, Prim::Wrap(WrapSpec { direction, spacing: 5.0, run_spacing: 5.0, ..WrapSpec::default() }), children)
}

#[test]
fn compute_intrinsic_height_test() {
    let mut t = BoxTree::new();
    let c = [min80(&mut t), min80(&mut t), min80(&mut t)];
    let w = wrap_of(&mut t, Axis::Horizontal, &c);
    for (e, h) in [(245.0, 165.0), (250.0, 80.0), (80.0, 250.0), (79.0, 250.0)] {
        assert_eq!(max_h(&mut t, w, e), h, "max at {e}");
        assert_eq!(min_h(&mut t, w, e), h, "min at {e}");
    }
}

#[test]
fn compute_intrinsic_height_test_for_width_in_height_out_children() {
    let line_height = 15.0;
    let mut t = BoxTree::new();
    let p = crate::render::layout::compose::text(
        &mut t,
        &FixedTextEngine,
        ParagraphSpec::plain("A very very very very very very very very long text", line_height),
    );
    let w = add(&mut t, Prim::Wrap(WrapSpec::default()), &[p]);
    assert_eq!(max_h(&mut t, w, INF), line_height);
    assert_eq!(max_h(&mut t, w, 600.0), 2.0 * line_height);
    assert_eq!(max_h(&mut t, w, 300.0), 3.0 * line_height);
}

#[test]
fn compute_intrinsic_width_test() {
    let mut t = BoxTree::new();
    let c = [min80(&mut t), min80(&mut t), min80(&mut t)];
    let w = wrap_of(&mut t, Axis::Vertical, &c);
    for (e, v) in [(245.0, 165.0), (250.0, 80.0), (80.0, 250.0), (79.0, 250.0)] {
        assert_eq!(max_w(&mut t, w, e), v, "max at {e}");
        assert_eq!(min_w(&mut t, w, e), v, "min at {e}");
    }
}

#[test]
fn compute_intrinsic_height_for_only_one_run() {
    let mut t = BoxTree::new();
    let c = min80(&mut t);
    let w = wrap_of(&mut t, Axis::Horizontal, &[c]);
    for e in [100.0, 79.0, 80.0] {
        assert_eq!(max_h(&mut t, w, e), 80.0);
        assert_eq!(min_h(&mut t, w, e), 80.0);
    }
}

#[test]
fn compute_intrinsic_width_for_only_one_run() {
    let mut t = BoxTree::new();
    let c = min80(&mut t);
    let w = wrap_of(&mut t, Axis::Vertical, &[c]);
    for e in [100.0, 79.0, 80.0] {
        assert_eq!(max_w(&mut t, w, e), 80.0);
        assert_eq!(min_w(&mut t, w, e), 80.0);
    }
}

/// `_computeRuns` / `_positionChildren`: runs, run spacing, alignments.
#[test]
fn wrap_runs_and_alignments() {
    let mut t = BoxTree::new();
    let b: Vec<BoxId> = (0..5).map(|_| square(&mut t, 40.0, 20.0)).collect();
    let tall = square(&mut t, 40.0, 30.0);
    let mut children = b.clone();
    children.insert(1, tall);
    let spec = WrapSpec {
        spacing: 10.0,
        run_spacing: 4.0,
        alignment: WrapAlignment::Center,
        cross_axis_alignment: WrapCrossAlignment::End,
        ..WrapSpec::default()
    };
    let w = add(&mut t, Prim::Wrap(spec), &children);
    layout_with(&mut t, w, Some(Constraints::max(150.0, INF)), Alignment::TOP_LEFT);
    // Runs of 3 (40+10+40+10+40 = 140) and 3; heights 30 and 20; width = max run = 140.
    assert_eq!(t.size(w), Size::new(140.0, 30.0 + 4.0 + 20.0));
    assert_eq!(t.offset(b[0]), Offset::new(0.0, 10.0)); // end-aligned in the 30 high run
    assert_eq!(t.offset(tall), Offset::new(50.0, 0.0));
    assert_eq!(t.offset(b[1]), Offset::new(100.0, 10.0));
    assert_eq!(t.offset(b[2]), Offset::new(0.0, 34.0));
    // A loose parent: the wrap shrinks to its runs, and center has no free space.
    t.set_prim(w, Prim::Wrap(WrapSpec { alignment: WrapAlignment::SpaceBetween, ..spec }));
    let root = layout_with(&mut t, w, Some(Constraints::new(150.0, 150.0, 0.0, INF)), Alignment::TOP_LEFT);
    let _ = root;
    assert_eq!(t.size(w).w, 150.0);
    assert_eq!(t.offset(b[1]), Offset::new(110.0, 10.0));
    assert_eq!(dry(&mut t, w, Constraints::max(150.0, INF)), Size::new(140.0, 54.0));
}

#[test]
fn wrap_without_children_is_smallest() {
    let mut t = BoxTree::new();
    let w = add(&mut t, Prim::Wrap(WrapSpec::default()), &[]);
    layout_box(&mut t, w, Some(Constraints::new(10.0, 100.0, 20.0, 100.0)));
    assert_eq!(t.size(w), Size::new(10.0, 20.0));
}
