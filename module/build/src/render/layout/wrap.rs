//! The common wrappers of `Gen::node_inner` (codegen/tree.rs), in the same order from the outside in
//! (conception § 3.5): backend query, `FullAnimatedWidget`, opacity, `KeyedSubtree`, `Semantics` (proxies), visibility,
//! `Expanded` / `Flexible` (parent data), a size bound to a variable (`SizedBox`), the tap wrapper (proxy), the
//! widget's own `Align`, its `Padding`, then the widget (`spec.build`).

use super::build::{BuildCx, Mode, NodeBoxes, Special};
use super::compose;
use super::geom::{Alignment, Edges};
use super::prim::{LeafRule, Prim};
use super::tree::{BoxId, FlexFit, Paint};
use crate::core::model::{Kind, Node, Trigger};
use std::rc::Rc;

/// How a widget's visibility comes out (`Gen::visibility_condition` and the old `Renderer::is_visible`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shown {
    Yes,
    /// Hidden in the app, shown greyed in the editor (Builder mode).
    Dimmed,
    No,
}

pub fn shown(cx: &BuildCx, n: &Node) -> Shown {
    shown_bound(cx, n, n.props.bindings.contains_key("visible"))
}

/// `shown` for a node whose bindings were resolved (`BuildCx::resolved` drops them): `bound` says whether its visibility
/// came from a variable.
fn shown_bound(cx: &BuildCx, n: &Node, bound: bool) -> Shown {
    let p = &n.props;
    if !p.responsive_visibility.allows(cx.project.theme.breakpoints, cx.media.size.w as f32) {
        return Shown::No;
    }
    let preview = cx.preview();
    // A condition (a variable, or bound to « visible »: an import's) left out of the builder (Show in UI Builder off).
    let conditional = !p.visible_if.is_empty() || bound;
    if !preview && conditional && !p.show_in_builder {
        return Shown::No;
    }
    // A condition shown in the UI Builder: the builder shows the widget whatever the condition gives (FlutterFlow's
    // builder, VocoStar UserLibrary's media list under « userHasMedia == true »); the preview and the app follow it.
    if !preview && bound && p.show_in_builder {
        return Shown::Yes;
    }
    if !p.visible {
        return if preview { Shown::No } else { Shown::Dimmed };
    }
    if !p.visible_if.is_empty() && preview {
        let rt = cx.rt;
        let v = rt.app_state.get(&p.visible_if).or_else(|| rt.page_state.get(&p.visible_if)).or_else(|| rt.constants.get(&p.visible_if)).map(|s| s.as_str()).unwrap_or("false");
        if v == "false" || v == "0" || v.is_empty() {
            return Shown::No;
        }
    }
    Shown::Yes
}

/// The node lowered with its wrappers; `None` when it is left out of its parent's list (`in_list`: an `if (…)` of a
/// collection in Exact mode).
pub fn node(cx: &mut BuildCx, n: &Node, in_list: bool) -> Option<BoxId> {
    // The generated list's copies and the data-driven children are the parent's business (`BuildCx::children`);
    // a node itself starts from its bound values.
    let bound = n.props.bindings.contains_key("visible");
    let resolved = cx.resolved(n);
    let n = &resolved;
    let shown = shown_bound(cx, n, bound);
    if shown == Shown::No && (in_list || cx.mode == Mode::Exact) {
        if in_list {
            return None;
        }
        // `Visibility(visible: false)` = `SizedBox.shrink` (widgets/visibility.dart without maintainSize).
        let b = compose::sized_box_shrink(&mut cx.tree, None);
        mark(cx, b, n, super::tree::Role::Outer, "Visibility");
        return Some(b);
    }
    if shown == Shown::No {
        // Hidden in the editor as well (responsive visibility, a condition not shown in the builder).
        let b = compose::sized_box_shrink(&mut cx.tree, None);
        mark(cx, b, n, super::tree::Role::Outer, "Visibility");
        return Some(b);
    }
    let Some(build) = crate::widget::ui::ui(n.kind).build else {
        // A RichText's span, a TabBar's tab, a SlidableListTile's action only exist in their parent, which builds
        // them (`reserved::every_widget_has_its_lowering`); met on their own, nothing (the export writes nothing).
        let b = compose::sized_box_shrink(&mut cx.tree, None);
        mark(cx, b, n, super::tree::Role::Outer, "SizedBox");
        return Some(b);
    };

    // ---- 9. the widget, built first: the wrappers go around it from the inside out.
    let parts_from = cx.parts.len();
    let own = match super::editor::substitute(cx, n) {
        Some(b) => b,
        None => build(cx, n),
    };
    // Its parts (those of its children, built in between, stay theirs).
    let mut parts = Vec::new();
    let mut i = parts_from;
    while i < cx.parts.len() {
        if cx.parts[i].0 == n.id {
            parts.push(cx.parts.remove(i).1);
        } else {
            i += 1;
        }
    }
    mark(cx, own, n, super::tree::Role::Own, "");
    // A Spacer is `Expanded(flex, SizedBox.shrink())`: its parent data moves out with the wrappers.
    let own_flex = cx.tree.node(own).parent_data;
    let mut top = own;

    {
        // ---- 7. padding (Container, Card and Button keep theirs; a Button's own outer padding).
        let p = &n.props;
        // A Button's padding around it (spec "outer_padding"; its `padding` is FullButtonOptions' own): inside the
        // other one, as `Gen::node_inner` writes them.
        if let Some(outer) = p.spec.get("outer_padding").filter(|_| n.kind == Kind::Button) {
            let v: Vec<f32> = outer.split(',').filter_map(|x| x.trim().parse().ok()).collect();
            if v.len() == 4 {
                top = compose::padding(&mut cx.tree, edges([v[0], v[1], v[2], v[3]]), Some(top));
                mark(cx, top, n, super::tree::Role::Outer, "Padding");
            }
        }
        if p.padding != [0.0; 4] && !matches!(n.kind, Kind::Container | Kind::Card | Kind::Button) {
            top = compose::padding(&mut cx.tree, edges(p.padding), Some(top));
            mark(cx, top, n, super::tree::Role::Outer, "Padding");
        }
    }
    let placed = top;
    // ---- 6. the widget's own alignment.
    if let Some((x, y)) = crate::render::align_self(n) {
        top = compose::align(&mut cx.tree, Alignment::new(x as f64, y as f64), Some(top));
        mark(cx, top, n, super::tree::Role::Outer, "Align");
    }
    {
        // ---- 5. the tap wrapper (InkWell / FullFocusIndicator): no effect on layout.
        if n.flows.iter().any(|f| matches!(f.trigger, Trigger::OnTap | Trigger::OnDoubleTap | Trigger::OnLongPress) && !f.actions.is_empty())
            && !matches!(n.kind, Kind::Button | Kind::IconButton)
        {
            top = compose::proxy(&mut cx.tree, Paint::None, Some(top), "InkWell");
            mark(cx, top, n, super::tree::Role::Outer, "InkWell");
        }
        // ---- 4. a size bound to a variable, unless the widget writes it itself.
        let (own_w, own_h) = crate::widget::own_bound_size(n.kind);
        let bw = n.props.bindings.contains_key("width") && !own_w;
        let bh = n.props.bindings.contains_key("height") && !own_h;
        if bw || bh {
            let p = &n.props;
            top = compose::sized_box(&mut cx.tree, bw.then_some(p.width as f64), bh.then_some(p.height as f64), Some(top));
            mark(cx, top, n, super::tree::Role::Outer, "SizedBox");
        }
    }
    // ---- 3. Expanded / Flexible: parent data of the box the parent sees.
    if (n.props.flex > 0 || n.props.bindings.contains_key("flex")) && n.kind != Kind::Spacer {
        let pd = &mut cx.tree.node_mut(top).parent_data;
        pd.flex = n.props.flex.max(1) as u32;
        pd.fit = if n.props.flexible { FlexFit::Loose } else { FlexFit::Tight };
    } else if own_flex.flex > 0 && top != own {
        cx.tree.node_mut(top).parent_data = own_flex;
        let pd = &mut cx.tree.node_mut(own).parent_data;
        pd.flex = 0;
    }
    {
        // ---- 1. opacity (the rest of this group only paints).
        let opacity = crate::editor::property::opacity::native(&n.props.opacity, &cx.ctx, egui::Id::new(("node-opacity", n.id)), cx.project, cx.rt, cx.viewport(), cx.dark, cx.preview(), cx.time);
        if opacity < 1.0 || crate::editor::property::opacity::dart_open(&n.props.opacity, cx.project).is_some() {
            let flex = cx.tree.node(top).parent_data;
            top = compose::opacity(&mut cx.tree, opacity as f64, Some(top));
            mark(cx, top, n, super::tree::Role::Outer, "Opacity");
            // The parent data stays on the box the parent lays out.
            cx.tree.node_mut(top).parent_data = flex;
        }
    }
    if shown == Shown::Dimmed {
        cx.special.insert(placed, Special::Dim);
    }
    cx.nodes.push(NodeBoxes {
        id: n.id,
        kind: n.kind,
        outer: top,
        placed,
        own,
        depth: cx.depth,
        in_component: cx.in_component,
        parts,
    });
    // ---- 1. `FullAnimatedWidget`, above the `KeyedSubtree` (so above the node's outer box).
    top = super::anim::wrap(cx, n, top);
    Some(top)
}

/// Gives a box its node (the first lowering of a box keeps its own Flutter name).
fn mark(cx: &mut BuildCx, b: BoxId, n: &Node, role: super::tree::Role, flutter: &'static str) {
    let o = &mut cx.tree.node_mut(b).origin;
    if o.node.is_none() {
        o.node = Some(n.id);
        o.role = role;
    }
    if !flutter.is_empty() && o.flutter.is_empty() {
        o.flutter = flutter;
    }
}

/// `EdgeInsetsDirectional.fromSTEB` of the panel's padding (start, top, end, bottom), resolved in LTR.
pub fn edges(p: [f32; 4]) -> Edges {
    Edges::ltrb(p[0] as f64, p[1] as f64, p[2] as f64, p[3] as f64)
}

/// A leaf of the builder's hint (`Renderer::hint_size`) or of a fixed size.
pub fn hint_leaf(cx: &mut BuildCx, n: &Node, fixed: Option<super::geom::Size>) -> BoxId {
    let b = match fixed {
        Some(s) => compose::leaf(&mut cx.tree, LeafRule::Fixed(s)),
        None => compose::single(&mut cx.tree, Prim::Custom(Rc::new(super::hint::HintBox::new(n))), None, "Hint"),
    };
    cx.special.insert(b, Special::Hint(Rc::new(n.clone())));
    b
}
