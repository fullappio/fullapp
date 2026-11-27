//! The builder's hint in an empty widget ("Example ↓ Column", "Top Start … Bottom End"…: the editor's own aid,
//! conception § 3.19), a leaf whose size is the renderer's (`Renderer::hint_size`, the text of the hint measured with
//! the painter's fonts at the canvas's zoom). The measurer is the renderer of the frame being drawn, lent for the
//! duration of a layout (`with_measurer`); without one (diagnostics, tests) a hint is empty.

use super::geom::{Constraints, Size};
use super::prim::{CustomBox, Intrinsic};
use crate::core::model::Node;
use std::cell::RefCell;

/// What measures a hint, in dp (the renderer of the frame: `Renderer::hint_size`).
pub trait Measurer {
    fn hint_size(&mut self, node: &Node, max_w: f64) -> Option<Size>;
}

thread_local! {
    static MEASURERS: RefCell<Vec<*mut (dyn Measurer + 'static)>> = const { RefCell::new(Vec::new()) };
}

/// Runs `f` with `m` as the measurer of the hints laid out meanwhile (nested scopes stack: the innermost wins).
pub fn with_measurer<R>(m: &mut dyn Measurer, f: impl FnOnce() -> R) -> R {
    let ptr: *mut (dyn Measurer + '_) = m;
    // SAFETY: the pointer is only dereferenced by `measure` while this scope runs (the guard pops it on the way
    // out, unwinding included), and `m` stays mutably borrowed by this call for that whole time.
    let ptr: *mut (dyn Measurer + 'static) = unsafe { std::mem::transmute(ptr) };
    MEASURERS.with(|s| s.borrow_mut().push(ptr));
    struct Pop;
    impl Drop for Pop {
        fn drop(&mut self) {
            MEASURERS.with(|s| {
                s.borrow_mut().pop();
            });
        }
    }
    let _pop = Pop;
    f()
}

fn measure<R>(f: impl FnOnce(&mut dyn Measurer) -> R) -> Option<R> {
    let ptr = MEASURERS.with(|s| s.borrow().last().copied())?;
    // SAFETY: see `with_measurer`; the measurer is reached through the innermost scope only.
    Some(f(unsafe { &mut *ptr }))
}

/// The builder's hint in an empty widget (`Renderer::hint_size`).
pub struct HintBox {
    node: Node,
}

impl HintBox {
    pub fn new(n: &Node) -> HintBox {
        HintBox { node: n.clone() }
    }
    fn size(&self, max_w: f64) -> Size {
        measure(|m| m.hint_size(&self.node, max_w)).flatten().unwrap_or(Size::ZERO)
    }
}

impl CustomBox for HintBox {
    fn name(&self) -> &'static str {
        "Hint"
    }
    fn dry_layout(&self, c: Constraints) -> Size {
        c.constrain(self.size(c.max_w))
    }
    fn intrinsic(&self, dim: Intrinsic, _extent: f64) -> f64 {
        let s = self.size(f64::INFINITY);
        if dim == Intrinsic::MinWidth || dim == Intrinsic::MaxWidth { s.w } else { s.h }
    }
}
