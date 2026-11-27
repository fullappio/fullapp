//! rendering/stack_test.dart and size_test.dart.

use super::*;
use crate::render::layout::prim::{StackFit, StackSpec};
use crate::render::layout::tree::Positioned;

#[test]
fn stack_parent_data_basic_test() {
    let stack_size = Size::new(800.0, 600.0);
    let mut p = Positioned::default();
    assert!(!p.is_positioned());
    p.width = Some(-100.0);
    assert!(p.is_positioned());
    assert_eq!(p.child_constraints(stack_size), Constraints::tight_for(Some(0.0), None));
    p.width = Some(100.0);
    assert_eq!(p.child_constraints(stack_size), Constraints::tight_for(Some(100.0), None));
    p.left = Some(0.0);
    p.right = Some(0.0);
    assert_eq!(p.child_constraints(stack_size), Constraints::tight_for(Some(800.0), None));
    p.height = Some(-100.0);
    assert_eq!(p.child_constraints(stack_size), Constraints::tight_for(Some(800.0), Some(0.0)));
    p.height = Some(100.0);
    assert_eq!(p.child_constraints(stack_size), Constraints::tight_for(Some(800.0), Some(100.0)));
    p.top = Some(0.0);
    p.bottom = Some(0.0);
    assert_eq!(p.child_constraints(stack_size), Constraints::tight_for(Some(800.0), Some(600.0)));
    p.bottom = Some(1000.0);
    assert_eq!(p.child_constraints(stack_size), Constraints::tight_for(Some(800.0), Some(0.0)));
}

#[test]
fn stack_can_layout_with_top_right_bottom_left_0() {
    let mut t = BoxTree::new();
    let size = cbox(&mut t, Constraints::tight(Size::new(100.0, 100.0)));
    let red = add(&mut t, Prim::Proxy, &[size]);
    let green = decorated(&mut t);
    let stack = add(&mut t, Prim::Stack(StackSpec::default()), &[red, green]);
    t.node_mut(green).parent_data.positioned = Positioned::FILL;
    layout_box(&mut t, stack, Some(Constraints::default()));
    assert_eq!(t.size(stack), Size::new(100.0, 100.0));
    assert_eq!(t.size(red), Size::new(100.0, 100.0));
    assert_eq!(t.size(green), Size::new(100.0, 100.0));
}

#[test]
fn stack_can_layout_with_no_children() {
    let mut t = BoxTree::new();
    let stack = add(&mut t, Prim::Stack(StackSpec::default()), &[]);
    layout_box(&mut t, stack, Some(Constraints::tight(Size::new(100.0, 100.0))));
    assert_eq!(t.size(stack), Size::new(100.0, 100.0));
}

/// size_test.dart (named like the stack test it was copied from).
#[test]
fn size_test_constrained_box_in_unconstrained() {
    let mut t = BoxTree::new();
    let b = cbox(&mut t, Constraints::tight(Size::new(100.0, 100.0)));
    layout_box(&mut t, b, Some(Constraints::default()));
    assert_eq!(t.size(b), Size::new(100.0, 100.0));
}

/// `RenderStack.layoutPositionedChild`: left/right/top/bottom, else the alignment; visual overflow.
#[test]
fn stack_positioned_children_and_alignment() {
    let mut t = BoxTree::new();
    let base = square(&mut t, 200.0, 100.0);
    let small = square(&mut t, 20.0, 20.0);
    let right = square(&mut t, 30.0, 30.0);
    let sized = decorated(&mut t);
    let spec = StackSpec { alignment: Alignment::BOTTOM_RIGHT, ..StackSpec::default() };
    let stack = add(&mut t, Prim::Stack(spec), &[base, small, right, sized]);
    t.node_mut(right).parent_data.positioned = Positioned { right: Some(5.0), top: Some(-10.0), ..Positioned::default() };
    t.node_mut(sized).parent_data.positioned = Positioned { width: Some(50.0), height: Some(40.0), ..Positioned::default() };
    layout_box(&mut t, stack, Some(Constraints::default()));
    assert_eq!(t.size(stack), Size::new(200.0, 100.0));
    assert_eq!(t.offset(small), crate::render::layout::geom::Offset::new(180.0, 80.0));
    assert_eq!(t.offset(right), crate::render::layout::geom::Offset::new(165.0, -10.0));
    assert_eq!(t.size(sized), Size::new(50.0, 40.0));
    assert_eq!(t.offset(sized), crate::render::layout::geom::Offset::new(150.0, 60.0));
    assert_eq!(t.node(stack).overflow, Some(crate::render::layout::tree::Overflow::Visual));
}

#[test]
fn stack_fit_loose_expand_passthrough() {
    let mut t = BoxTree::new();
    let child = square(&mut t, 50.0, 50.0);
    let stack = add(&mut t, Prim::Stack(StackSpec::default()), &[child]);
    let root = layout_box(&mut t, stack, Some(Constraints::new(100.0, 300.0, 100.0, 300.0)));
    // loose: the child keeps its size, the stack takes the parent's minimum.
    assert_eq!(t.size(child), Size::new(50.0, 50.0));
    assert_eq!(t.size(stack), Size::new(100.0, 100.0));
    t.set_prim(stack, Prim::Stack(StackSpec { fit: StackFit::Expand, ..StackSpec::default() }));
    pump(&mut t, root);
    assert_eq!(t.size(child), Size::new(300.0, 300.0));
    assert_eq!(t.size(stack), Size::new(300.0, 300.0));
    t.set_prim(stack, Prim::Stack(StackSpec { fit: StackFit::Passthrough, ..StackSpec::default() }));
    pump(&mut t, root);
    assert_eq!(t.size(child), Size::new(100.0, 100.0));
    assert_eq!(t.size(stack), Size::new(100.0, 100.0));
}

#[test]
fn stack_intrinsics_ignore_positioned_children() {
    let mut t = BoxTree::new();
    let a = square(&mut t, 50.0, 70.0);
    let p = square(&mut t, 500.0, 700.0);
    t.node_mut(p).parent_data.positioned = Positioned { left: Some(0.0), ..Positioned::default() };
    let stack = add(&mut t, Prim::Stack(StackSpec::default()), &[a, p]);
    assert_eq!(min_w(&mut t, stack, INF), 50.0);
    assert_eq!(max_h(&mut t, stack, INF), 70.0);
}
