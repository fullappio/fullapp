use super::build::{BuildCx, Mode, Special};
use super::geom::Size;
use crate::core::model::{Kind, Node};
use std::borrow::Cow;
use std::rc::Rc;

pub fn generated<'n>(cx: &BuildCx, n: &'n Node) -> Cow<'n, Node> {
    let builder = cx.mode == Mode::Builder;
    if builder && n.props.spec.contains_key("generator") {
        if let Some(c) = copies(n) {
            return Cow::Owned(c);
        }
    }
    if let Some(e) = crate::editor::property::inspector::expand_dynamic(n, cx.project, cx.rt) {
        if !(builder && e.children.is_empty()) {
            return Cow::Owned(e);
        }
    }
    if builder {
        if let Some(c) = copies(n) {
            return Cow::Owned(c);
        }
    }
    Cow::Borrowed(n)
}

fn copies(n: &Node) -> Option<Node> {
    if n.children.len() != 1 || !matches!(n.kind, Kind::ListView | Kind::GridView | Kind::Column | Kind::Row | Kind::Wrap) {
        return None;
    }
    let from_query = n.props.spec.get("generator_query").is_some_and(|v| v == "true");
    if n.inspector.dynamic.is_none() && n.inspector.backend.is_none() && !from_query {
        return None;
    }
    let imported = n.props.spec.contains_key("generator");
    if !imported && (n.kind != Kind::ListView || crate::core::model::list_horizontal(n)) {
        return None;
    }
    let mut c = n.clone();
    c.inspector.dynamic = None;
    c.props.spec.remove("generator");
    c.props.spec.remove("generator_query");
    c.children = (0..crate::render::BUILDER_COPIES)
        .map(|i| {
            let mut child = n.children[0].clone();
            if i > 0 {
                child.props.opacity.value = crate::core::bindings::Input::literal(crate::core::model::VarType::Double, crate::render::BUILDER_COPY_OPACITY.to_string());
            }
            child
        })
        .collect();
    Some(c)
}

pub fn substitute(cx: &mut BuildCx, n: &Node) -> Option<super::tree::BoxId> {
    if cx.mode != Mode::Builder || !n.children.is_empty() {
        return None;
    }
    if n.kind == Kind::Wrap {
        return Some(super::wrap::hint_leaf(cx, n, Some(Size::new(100.0, 100.0))));
    }
    if n.kind == Kind::Form {
        return Some(super::wrap::hint_leaf(cx, n, Some(Size::new(200.0, 200.0))));
    }
    crate::render::builder_hint(n)?;
    if cx.depth == 0 && matches!(n.kind, Kind::Column | Kind::Flex) && !crate::core::model::lays_out_horizontally(n) && !n.props.scroll().scrollable {
        let build = crate::widget::ui::ui(n.kind).build?;
        let column = build(cx, n);
        let b = super::compose::sized_box(&mut cx.tree, Some(f64::INFINITY), None, Some(column));
        cx.special.insert(b, Special::EmptyRoot(Rc::new(n.clone())));
        return Some(b);
    }
    Some(super::wrap::hint_leaf(cx, n, None))
}
