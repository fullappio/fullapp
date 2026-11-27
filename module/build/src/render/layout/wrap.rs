use super::build::{BuildCx, Mode, NodeBoxes, Special};
use super::compose;
use super::geom::{Alignment, Edges};
use super::prim::{LeafRule, Prim};
use super::tree::{BoxId, FlexFit, Paint};
use crate::core::model::{Kind, Node, Trigger};
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shown {
    Yes,
    Dimmed,
    No,
}

pub fn shown(cx: &BuildCx, n: &Node) -> Shown {
    shown_bound(cx, n, n.props.bindings.contains_key("visible"))
}

fn shown_bound(cx: &BuildCx, n: &Node, bound: bool) -> Shown {
    let p = &n.props;
    if !p.responsive_visibility.allows(cx.project.theme.breakpoints, cx.media.size.w as f32) {
        return Shown::No;
    }
    let preview = cx.preview();
    let conditional = !p.visible_if.is_empty() || bound;
    if !preview && conditional && !p.show_in_builder {
        return Shown::No;
    }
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

pub fn node(cx: &mut BuildCx, n: &Node, in_list: bool) -> Option<BoxId> {
    let bound = n.props.bindings.contains_key("visible");
    let resolved = cx.resolved(n);
    let n = &resolved;
    let shown = shown_bound(cx, n, bound);
    if shown == Shown::No && (in_list || cx.mode == Mode::Exact) {
        if in_list {
            return None;
        }
        let b = compose::sized_box_shrink(&mut cx.tree, None);
        mark(cx, b, n, super::tree::Role::Outer, "Visibility");
        return Some(b);
    }
    if shown == Shown::No {
        let b = compose::sized_box_shrink(&mut cx.tree, None);
        mark(cx, b, n, super::tree::Role::Outer, "Visibility");
        return Some(b);
    }
    let Some(build) = crate::widget::ui::ui(n.kind).build else {
        let b = compose::sized_box_shrink(&mut cx.tree, None);
        mark(cx, b, n, super::tree::Role::Outer, "SizedBox");
        return Some(b);
    };

    let parts_from = cx.parts.len();
    let own = match super::editor::substitute(cx, n) {
        Some(b) => b,
        None => build(cx, n),
    };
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
    let own_flex = cx.tree.node(own).parent_data;
    let mut top = own;

    {
        let p = &n.props;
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
    if let Some((x, y)) = crate::render::align_self(n) {
        top = compose::align(&mut cx.tree, Alignment::new(x as f64, y as f64), Some(top));
        mark(cx, top, n, super::tree::Role::Outer, "Align");
    }
    {
        if n.flows.iter().any(|f| matches!(f.trigger, Trigger::OnTap | Trigger::OnDoubleTap | Trigger::OnLongPress) && !f.actions.is_empty())
            && !matches!(n.kind, Kind::Button | Kind::IconButton)
        {
            top = compose::proxy(&mut cx.tree, Paint::None, Some(top), "InkWell");
            mark(cx, top, n, super::tree::Role::Outer, "InkWell");
        }
        let (own_w, own_h) = crate::widget::own_bound_size(n.kind);
        let bw = n.props.bindings.contains_key("width") && !own_w;
        let bh = n.props.bindings.contains_key("height") && !own_h;
        if bw || bh {
            let p = &n.props;
            top = compose::sized_box(&mut cx.tree, bw.then_some(p.width as f64), bh.then_some(p.height as f64), Some(top));
            mark(cx, top, n, super::tree::Role::Outer, "SizedBox");
        }
    }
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
        let opacity = crate::editor::property::opacity::native(&n.props.opacity, &cx.ctx, egui::Id::new(("node-opacity", n.id)), cx.project, cx.rt, cx.viewport(), cx.dark, cx.preview(), cx.time);
        if opacity < 1.0 || crate::editor::property::opacity::dart_open(&n.props.opacity, cx.project).is_some() {
            let flex = cx.tree.node(top).parent_data;
            top = compose::opacity(&mut cx.tree, opacity as f64, Some(top));
            mark(cx, top, n, super::tree::Role::Outer, "Opacity");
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
    top = super::anim::wrap(cx, n, top);
    Some(top)
}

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

pub fn edges(p: [f32; 4]) -> Edges {
    Edges::ltrb(p[0] as f64, p[1] as f64, p[2] as f64, p[3] as f64)
}

pub fn hint_leaf(cx: &mut BuildCx, n: &Node, fixed: Option<super::geom::Size>) -> BoxId {
    let b = match fixed {
        Some(s) => compose::leaf(&mut cx.tree, LeafRule::Fixed(s)),
        None => compose::single(&mut cx.tree, Prim::Custom(Rc::new(super::hint::HintBox::new(n))), None, "Hint"),
    };
    cx.special.insert(b, Special::Hint(Rc::new(n.clone())));
    b
}
