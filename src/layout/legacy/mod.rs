//! What is left of the old canvas (conception § 3.19): since step 8 the exact engine lays out and draws every widget,
//! but the content of a reserved box (`layout::reserved`: Markdown, HTML, tables, calendar, charts, maps, players,
//! embeds…) is still the old canvas' drawing (`paint`), and the text a few of them lay out themselves is still the old
//! canvas' measure (`measure`, through `LegacyBox`). The reserved-content work replaces them widget by widget: nothing
//! else may call into this module. The builder's hints are measured here too (`HintBox`, the editor's own aid).
//!
//! The measurer is the renderer of the frame being drawn, lent for the duration of a layout (`with_measurer`);
//! without one (diagnostics, tests) such a leaf is empty.

pub mod measure;
pub mod paint;

use super::geom::{Constraints, Size};
use super::prim::{CustomBox, Intrinsic};
use crate::model::Node;
use std::cell::RefCell;
use std::collections::HashMap;

/// What the old renderer measures, in dp (a maximum may be infinite).
pub trait Measurer {
    fn legacy_size(&mut self, node: &Node, max_w: f64, max_h: f64) -> Size;
    fn hint_size(&mut self, node: &Node, max_w: f64) -> Option<Size>;
}

thread_local! {
    static MEASURERS: RefCell<Vec<*mut (dyn Measurer + 'static)>> = const { RefCell::new(Vec::new()) };
}

/// Runs `f` with `m` as the measurer of the legacy leaves (nested scopes stack: the innermost wins).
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
    // SAFETY: see `with_measurer`; the measurer is reached through the innermost scope only, so a nested scope
    // (a migrated widget inside a legacy one) borrows it again through this very call.
    Some(f(unsafe { &mut *ptr }))
}

/// A reserved content the old canvas measures (`layout::reserved::measured`): `c.constrain(size(node, max_w·s,
/// max_h·s) / s)`, the old canvas only knowing maxima.
pub struct LegacyBox {
    node: Node,
    cache: RefCell<HashMap<[u64; 2], Size>>,
}

impl LegacyBox {
    pub fn new(n: &Node) -> LegacyBox {
        LegacyBox { node: n.clone(), cache: RefCell::new(HashMap::new()) }
    }
    fn size(&self, max_w: f64, max_h: f64) -> Size {
        let key = [max_w.to_bits(), max_h.to_bits()];
        if let Some(s) = self.cache.borrow().get(&key) {
            return *s;
        }
        let s = measure(|m| m.legacy_size(&self.node, max_w, max_h)).unwrap_or(Size::ZERO);
        self.cache.borrow_mut().insert(key, s);
        s
    }
}

impl CustomBox for LegacyBox {
    fn name(&self) -> &'static str {
        "Legacy"
    }
    fn dry_layout(&self, c: Constraints) -> Size {
        c.constrain(self.size(c.max_w, c.max_h))
    }
    fn intrinsic(&self, dim: Intrinsic, extent: f64) -> f64 {
        match dim {
            Intrinsic::MinWidth | Intrinsic::MaxWidth => self.size(f64::INFINITY, extent).w,
            Intrinsic::MinHeight | Intrinsic::MaxHeight => self.size(extent, f64::INFINITY).h,
        }
    }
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
