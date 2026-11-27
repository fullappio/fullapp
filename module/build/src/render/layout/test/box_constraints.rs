//! rendering/box_constraints_test.dart.

use crate::render::layout::geom::{Constraints, Size};

const C: Constraints = Constraints::new(3.0, 7.0, 11.0, 17.0);

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-10
}

#[test]
fn box_constraints_to_string() {
    assert!(Constraints::expand().to_string().contains("biggest"));
    assert!(Constraints::default().to_string().contains("unconstrained"));
    assert!(Constraints::tight_for(Some(50.0), None).to_string().contains("w=50"));
}

#[test]
fn box_constraints_copy_with() {
    let copy = C;
    assert_eq!(copy, C);
    let copy = Constraints { min_w: 13.0, max_w: 17.0, min_h: 111.0, max_h: 117.0 };
    assert_eq!((copy.min_w, copy.max_w, copy.min_h, copy.max_h), (13.0, 17.0, 111.0, 117.0));
    assert_ne!(copy, C);
    assert_ne!(copy.key(), C.key());
}

#[test]
fn box_constraints_operators() {
    let copy = C.scale(2.0);
    assert_eq!((copy.min_w, copy.max_w, copy.min_h, copy.max_h), (6.0, 14.0, 22.0, 34.0));
    assert_eq!(copy.div(2.0), C);
    let copy = C.trunc_div(2.0);
    assert_eq!((copy.min_w, copy.max_w, copy.min_h, copy.max_h), (1.0, 3.0, 5.0, 8.0));
    let copy = C.rem(3.0);
    assert_eq!((copy.min_w, copy.max_w, copy.min_h, copy.max_h), (0.0, 1.0, 2.0, 2.0));
}

#[test]
fn box_constraints_lerp() {
    assert_eq!(Constraints::lerp(None, None, 0.5), Ok(None));
    let copy = Constraints::lerp(None, Some(C), 0.5).unwrap().unwrap();
    assert!(close(copy.min_w, 1.5) && close(copy.max_w, 3.5) && close(copy.min_h, 5.5) && close(copy.max_h, 8.5));
    let copy = Constraints::lerp(Some(C), None, 0.5).unwrap().unwrap();
    assert!(close(copy.min_w, 1.5) && close(copy.max_w, 3.5) && close(copy.min_h, 5.5) && close(copy.max_h, 8.5));
    let copy = Constraints::lerp(Some(Constraints::new(13.0, 17.0, 111.0, 117.0)), Some(C), 0.2).unwrap().unwrap();
    assert!(close(copy.min_w, 11.0) && close(copy.max_w, 15.0) && close(copy.min_h, 91.0) && close(copy.max_h, 97.0));
}

#[test]
fn box_constraints_lerp_identical() {
    assert_eq!(Constraints::lerp(None, None, 0.0), Ok(None));
    let c = Constraints::default();
    assert_eq!(Constraints::lerp(Some(c), Some(c), 0.5), Ok(Some(c)));
}

#[test]
fn box_constraints_lerp_with_unbounded_width() {
    let c1 = Constraints::new(f64::INFINITY, f64::INFINITY, 10.0, 20.0);
    let c2 = Constraints::new(f64::INFINITY, f64::INFINITY, 20.0, 30.0);
    let c3 = Constraints::new(f64::INFINITY, f64::INFINITY, 15.0, 25.0);
    assert_eq!(Constraints::lerp(Some(c1), Some(c2), 0.5), Ok(Some(c3)));
}

#[test]
fn box_constraints_lerp_with_unbounded_height() {
    let c1 = Constraints::new(10.0, 20.0, f64::INFINITY, f64::INFINITY);
    let c2 = Constraints::new(20.0, 30.0, f64::INFINITY, f64::INFINITY);
    let c3 = Constraints::new(15.0, 25.0, f64::INFINITY, f64::INFINITY);
    assert_eq!(Constraints::lerp(Some(c1), Some(c2), 0.5), Ok(Some(c3)));
}

#[test]
fn box_constraints_lerp_from_bounded_to_unbounded() {
    let c1 = Constraints::new(f64::INFINITY, f64::INFINITY, f64::INFINITY, f64::INFINITY);
    let c2 = Constraints::new(20.0, 30.0, f64::INFINITY, f64::INFINITY);
    let c3 = Constraints::new(f64::INFINITY, f64::INFINITY, 20.0, 30.0);
    assert!(Constraints::lerp(Some(c1), Some(c2), 0.5).is_err());
    assert!(Constraints::lerp(Some(c1), Some(c3), 0.5).is_err());
    assert!(Constraints::lerp(Some(c2), Some(c3), 0.5).is_err());
}

#[test]
fn box_constraints_normalize() {
    let copy = Constraints::new(3.0, 2.0, 11.0, 18.0).normalize();
    assert_eq!((copy.min_w, copy.max_w, copy.min_h, copy.max_h), (3.0, 3.0, 11.0, 18.0));
}

#[test]
fn box_constraints_constrain_size_and_attempt_to_preserve_aspect_ratio_can_handle_empty_size() {
    let c = Constraints::new(10.0, 20.0, 10.0, 20.0);
    assert_eq!(c.constrain_size_and_attempt_to_preserve_aspect_ratio(Size::new(15.0, 0.0)), Size::new(15.0, 10.0));
}

// The operations the layout relies on, with Flutter's arithmetic (box.dart:190-330).
#[test]
fn box_constraints_operations() {
    let c = Constraints::new(10.0, 100.0, 20.0, 200.0);
    assert_eq!(c.deflate(crate::render::layout::geom::Edges::all(15.0)), Constraints::new(0.0, 70.0, 0.0, 170.0));
    assert_eq!(c.deflate(crate::render::layout::geom::Edges::all(200.0)), Constraints::new(0.0, 0.0, 0.0, 0.0));
    assert_eq!(c.loosen(), Constraints::new(0.0, 100.0, 0.0, 200.0));
    // enforce clamps every bound of the inner constraints into the outer ones.
    assert_eq!(Constraints::tight_for(Some(300.0), None).enforce(c), Constraints::new(100.0, 100.0, 20.0, 200.0));
    assert_eq!(Constraints::expand().enforce(c), Constraints::new(100.0, 100.0, 200.0, 200.0));
    assert_eq!(c.tighten(Some(5.0), Some(50.0)), Constraints::new(10.0, 10.0, 50.0, 50.0));
    assert_eq!(c.flipped(), Constraints::new(20.0, 200.0, 10.0, 100.0));
    assert_eq!(c.width_constraints(), Constraints::new(10.0, 100.0, 0.0, f64::INFINITY));
    assert_eq!(c.height_constraints(), Constraints::new(0.0, f64::INFINITY, 20.0, 200.0));
    assert_eq!(c.biggest(), Size::new(100.0, 200.0));
    assert_eq!(c.smallest(), Size::new(10.0, 20.0));
    assert_eq!(Constraints::default().biggest(), Size::INFINITE);
    assert_eq!(c.constrain(Size::new(5.0, 500.0)), Size::new(10.0, 200.0));
    assert!(Constraints::tight(Size::new(1.0, 2.0)).is_tight());
    assert!(!Constraints::default().has_bounded_width());
    assert_eq!(Constraints::tight_for_finite(f64::INFINITY, 5.0), Constraints::new(0.0, f64::INFINITY, 5.0, 5.0));
    assert_eq!(Constraints::expand_to(Some(3.0), None), Constraints::new(3.0, 3.0, f64::INFINITY, f64::INFINITY));
    assert_eq!(
        Constraints::new(0.0, 100.0, 0.0, 100.0).constrain_size_and_attempt_to_preserve_aspect_ratio(Size::new(200.0, 100.0)),
        Size::new(100.0, 50.0)
    );
}
