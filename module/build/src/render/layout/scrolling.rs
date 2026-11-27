use super::build::BuildCx;
use super::compose;
use super::geom::{Axis, Edges};
use super::tree::BoxId;
use crate::core::model::{Kind, Node};

pub fn component_leaf(cx: &mut BuildCx, component: u64) -> BoxId {
    let mut n = Node::new(Kind::ComponentRef);
    *n.props.component_mut() = component;
    crate::widget::ui::component_ref::build(cx, &n)
}

pub fn implicit_padding(cx: &BuildCx, axis: Axis) -> Edges {
    let m = cx.media.padding;
    match axis {
        Axis::Vertical => Edges::ltrb(0.0, m.top, 0.0, m.bottom),
        Axis::Horizontal => Edges::ltrb(m.left, 0.0, m.right, 0.0),
    }
}

pub fn field_on(n: &Node, key: &str, default: bool) -> bool {
    match crate::widget::field::of(&n).get(key) {
        Some(i) if i.variable.is_some() => true,
        Some(i) if !i.value.is_empty() => i.value == "true",
        _ => default,
    }
}
