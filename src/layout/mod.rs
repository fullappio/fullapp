//! Phase 5 · the exact layout engine (docs/phase5/conception_mise_en_page.md). Step 1, the core: geometry and
//! `BoxConstraints` (`geom`), the box tree (`tree`), the primitive render boxes ported from Flutter's framework
//! (`prim`), the text engine interface and its test double (`text`), and the compositions of Flutter's own widgets
//! (`compose`). Nothing is wired into the canvas yet (step 3); the module is tested by the ports of Flutter's
//! rendering tests (`tests`).
//!
//! The protocol is Flutter's: a parent gives constraints to each child (`prim::layout`), the child picks a size that
//! satisfies them, the parent writes the child's offset. Logical pixels (dp), `f64`; the zoom only exists at paint.

pub mod compose;
pub mod geom;
pub mod prim;
pub mod text;
pub mod tree;

#[cfg(test)]
mod tests;

pub use geom::{Alignment, Axis, Constraints, Edges, Offset, Rect, Size};
pub use prim::{layout_root, Prim};
pub use tree::{BoxId, BoxTree, RBox};

/// A constraint error of Flutter met during layout (conception § 2.10, § 3.8): the message is Flutter's, the box
/// got a deterministic fallback size. The editor shows it and `diagnostics.rs` will report it (step 3).
#[derive(Clone, PartialEq, Debug)]
pub struct LayoutError {
    pub box_id: BoxId,
    /// The project node the box was lowered from, when known.
    pub node: Option<u64>,
    pub message: String,
}
