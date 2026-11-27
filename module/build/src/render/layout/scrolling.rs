//! Step 5 (conception § 3.11): what the scrolling widgets' `build` share — a component the export writes inline (a
//! list's separator or drag handle), Flutter's implicit padding of a `BoxScrollView`, the field switches of the
//! Additional Properties.

use super::build::BuildCx;
use super::compose;
use super::geom::{Axis, Edges};
use super::tree::BoxId;
use crate::core::model::{Kind, Node};

/// A component the export writes as `<Name>Widget()` without a node of its own (a separator, a drag handle): its
/// tree built in place as an instance's (`widgets::ui::component_ref::build`), without a box of the instance (it can't be
/// selected; its nodes are inside a component, as an instance's are).
pub fn component_leaf(cx: &mut BuildCx, component: u64) -> BoxId {
    let mut n = Node::new(Kind::ComponentRef);
    *n.props.component_mut() = component;
    crate::widget::ui::component_ref::build(cx, &n)
}

/// `BoxScrollView.build` without a padding: the `MediaQuery.padding` of its axis (conception § 2.7), removed for
/// the children (none is consumed below a SafeArea or an app bar).
pub fn implicit_padding(cx: &BuildCx, axis: Axis) -> Edges {
    let m = cx.media.padding;
    match axis {
        Axis::Vertical => Edges::ltrb(0.0, m.top, 0.0, m.bottom),
        Axis::Horizontal => Edges::ltrb(m.left, 0.0, m.right, 0.0),
    }
}

/// An Additional Properties switch of the widget (`shrinkWrap`, `primary`…): its literal value, a variable counting
/// as on, `default` when unset.
pub fn field_on(n: &Node, key: &str, default: bool) -> bool {
    match crate::widget::field::of(&n).get(key) {
        Some(i) if i.variable.is_some() => true,
        Some(i) if !i.value.is_empty() => i.value == "true",
        _ => default,
    }
}
