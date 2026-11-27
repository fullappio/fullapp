//! The editor's substitutions (conception § 3.8, decision 1 of 17/11): what the builder shows and the running app
//! doesn't — the hint in an empty widget, the blank 100 × 100 of an empty Wrap, the copies of a generated list.
//! `Mode::Builder` only; `Mode::Exact` (preview, T6, the layout dump) ignores them all.

use super::build::{BuildCx, Mode, Special};
use super::geom::Size;
use crate::core::model::{Kind, Node};
use std::borrow::Cow;
use std::rc::Rc;

/// The children a multi-child widget lays out: a list generated from data (`inspector::expand_dynamic`), or in the
/// builder the template repeated (`Renderer::builder_copies`), else its own.
pub fn generated<'n>(cx: &BuildCx, n: &'n Node) -> Cow<'n, Node> {
    let builder = cx.mode == Mode::Builder;
    if builder && n.props.spec.contains_key("generator") {
        if let Some(c) = copies(n) {
            return Cow::Owned(c);
        }
    }
    if let Some(e) = crate::editor::property::inspector::expand_dynamic(n, cx.project, cx.rt) {
        // No item: nothing in the app; the builder still shows the template and its faded copies (below).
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

/// `Renderer::builder_copies`: the builder shows a generated vertical list without data as its template four times,
/// the copies faded.
fn copies(n: &Node) -> Option<Node> {
    if n.children.len() != 1 || !matches!(n.kind, Kind::ListView | Kind::GridView | Kind::Column | Kind::Row | Kind::Wrap) {
        return None;
    }
    // Only a list that generates its children: Generate Dynamic Children or a Backend Query on it, or an imported list
    // generated from a query or a document's field (« generator_query »: FlutterFlow repeats it on its canvas, Meal
    // Planner's four diets). An import's mark (« generator ») alone isn't one: a list whose generator couldn't be read
    // shows its child once.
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

/// The builder's substitute for a migrated widget, or `None` to build it as the app does.
pub fn substitute(cx: &mut BuildCx, n: &Node) -> Option<super::tree::BoxId> {
    if cx.mode != Mode::Builder || !n.children.is_empty() {
        return None;
    }
    if n.kind == Kind::Wrap {
        // An empty Wrap is a blank 100 × 100 on the original's canvas (WidgetsTest capture).
        return Some(super::wrap::hint_leaf(cx, n, Some(Size::new(100.0, 100.0))));
    }
    if n.kind == Kind::Form {
        // An empty Form a blank 200 × 200 (widgets/flutterflow/17-form-validation/01-ajout).
        return Some(super::wrap::hint_leaf(cx, n, Some(Size::new(200.0, 200.0))));
    }
    crate::render::builder_hint(n)?;
    // A scrollable one shrinks to its content: the small « Example ↓ Column » at its start (03-column/32).
    if cx.depth == 0 && matches!(n.kind, Kind::Column | Kind::Flex) && !crate::core::model::lays_out_horizontally(n) && !n.props.scroll().scrollable {
        // An empty page root keeps its size and shows « Drag Widgets Into Column » over it.
        let build = crate::widget::ui::ui(n.kind).build?;
        // As wide as the page (a Column with no child is 0 wide): the hint in its middle, the selection around the
        // page (03-column/01).
        let column = build(cx, n);
        let b = super::compose::sized_box(&mut cx.tree, Some(f64::INFINITY), None, Some(column));
        cx.special.insert(b, Special::EmptyRoot(Rc::new(n.clone())));
        return Some(b);
    }
    Some(super::wrap::hint_leaf(cx, n, None))
}
