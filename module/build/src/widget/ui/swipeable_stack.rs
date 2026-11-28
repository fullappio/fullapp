pub(crate) use crate::widget::swipeable_stack::*;
use crate::core::model::{Node, VarType};
use egui::Ui;
use super::panel::{Editor, PanelCtx, Row};
use super::strip::{HALF, Strip};
use crate::editor::tone::ff;

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::SwipeableStack, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(properties))];
fn properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    use crate::editor::property::widget_specs as ws;
    let (k, tokens) = (ctx.kind, ctx.spacing_tokens);
    let p = &mut *ctx.props;
    let mut s = Strip::new(ui, ctx.id, ctx.bindings, ctx.choices, 14.0);
    let (left, right) = (s.x, s.right());
    let mut looping = ws::on(p, k, "loop");
    if s.switch(ui, &ff("Loop"), Some(("loop", VarType::Boolean)), "", &mut looping) { p.spec.insert("loop".into(), looping.to_string()); }
    s.ink += 33.0;
    s.label(ui, s.x, &ff("Allowed Swipe Direction"), None, "");
    let names: Vec<&str> = DIRECTIONS.iter().map(|(l, _)| *l).collect();
    let at = names.iter().position(|l| *l == ws::text(p, k, "direction")).unwrap_or(0);
    let translated: Vec<String> = names.iter().map(|l| ff(l)).collect();
    let shown: Vec<&str> = translated.iter().map(String::as_str).collect();
    if let Some(i) = s.select(ui, "direction", &shown, at) { p.spec.insert("direction".into(), names[i].into()); }
    s.ink += 63.0;
    s.label(ui, s.x, &ff("Card Display Count"), Some(("count", VarType::Integer)), "");
    s.label(ui, right, &ff("Next Card Scale"), Some(("scale", VarType::Double)), "");
    let mut count = ws::num(p, k, "count").round().max(0.0) as u32;
    if s.integer(ui, s.x, HALF, Some("count"), "count", &mut count) { p.spec.insert("count".into(), count.max(1).to_string()); }
    let mut scale = ws::num(p, k, "scale");
    if s.double(ui, right, HALF, Some("scale"), "scale", &mut scale) { p.spec.insert("scale".into(), scale.to_string()); }
    s.ink += 63.0;
    let optional = |ui: &mut Ui, s: &mut Strip, x: f32, key: &'static str, p: &mut crate::core::model::WidgetProps| {
        let mut v = ws::opt(p, k, key);
        if s.optional(ui, x, HALF, Some(key), key, "", &mut v) {
            match v { Some(v) => { p.spec.insert(key.into(), v.to_string()); } None => { p.spec.remove(key); } }
        }
    };
    s.label(ui, s.x, &ff("Swipe Threshold"), Some(("threshold", VarType::Double)), "");
    s.label(ui, right, &ff("Max Angle"), Some(("max_angle", VarType::Double)), "");
    optional(ui, &mut s, left, "threshold", p);
    optional(ui, &mut s, right, "max_angle", p);
    s.ink += 67.0;
    let title = s.label(ui, s.x, &ff("Back Card Offset"), None, "");
    if super::strip::reset(ui, egui::Id::new(("swipe-offset-reset", s.node)), egui::pos2(title.right() + 14.0, s.ink + 5.0), &ff("Reset")) {
        p.spec.remove("offset_x");
        p.spec.remove("offset_y");
    }
    s.ink += 25.0;
    s.label(ui, s.x, &ff("Horizontal"), Some(("offset_x", VarType::Double)), "");
    s.label(ui, right, &ff("Vertical"), Some(("offset_y", VarType::Double)), "");
    optional(ui, &mut s, left, "offset_x", p);
    optional(ui, &mut s, right, "offset_y", p);
    s.ink += 67.0;
    let mut pad = ws::pad(p, k, "card_pad");
    let before = pad;
    let bar_x = s.x + 70.0;
    let bottom = s.padding(ui, &[ff("Card").as_str(), ff("Padding").as_str()], "card-padding", bar_x, 38.0, &mut pad, tokens);
    if pad != before { p.spec.insert("card_pad".into(), format!("{},{},{},{}", pad[0], pad[1], pad[2], pad[3])); }
    s.ink = bottom;
    s.finish(ui, 10.0);
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::geom::Edges;
    use crate::render::layout::prim::StackSpec;
    use crate::render::layout::geom::Alignment;
    use crate::render::layout::tree::{Paint, Positioned, Transform};
    use crate::render::layout::{compose, editor};
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let height = p.height as f64;
    let cards = editor::generated(cx, n).children.clone();
    let count = cards.len();
    let looping = ws::on(p, k, "loop");
    let top = cx.rt.vals.get(&n.id).and_then(|v| v.sel).filter(|_| cx.preview()).unwrap_or(0);
    if count == 0 || (!looping && top >= count) {
        return compose::sized_box(&mut cx.tree, None, Some(height), None);
    }
    let remaining = if looping { count } else { count - top };
    let shown = remaining.min((ws::num(p, k, "count").round() as usize).max(1));
    let pad = ws::pad(p, k, "card_pad");
    let mut holder = n.clone();
    holder.inspector.dynamic = None;
    holder.props.spec.remove("generator");
    holder.children = (0..shown).rev().map(|i| cards[(top + i) % count].clone()).collect();
    let built = cx.children(&holder);
    let scale = (ws::num(p, k, "scale") as f64 * 100.0).round() / 100.0;
    let offset = |key: &str, unset: f64| ws::opt(p, k, key).map_or(unset, |v| (v as f64 * 10.0).round() / 10.0);
    let (dx, dy) = (offset("offset_x", 0.0), offset("offset_y", 40.0));
    let drag = cx.rt.vals.get(&n.id).filter(|_| cx.preview()).map_or((0.0, 0.0), |v| (v.num.unwrap_or(0.0) as f64, v.drag_y as f64));
    let mut tilt = None;
    let mut layers = Vec::with_capacity(built.len());
    for (j, card) in built.into_iter().enumerate() {
        let card = compose::padding(&mut cx.tree, Edges::ltrb(pad[0] as f64, pad[1] as f64, pad[2] as f64, pad[3] as f64), Some(card));
        let behind = shown - 1 - j;
        let card = if behind > 0 {
            let factor = scale.powi(behind as i32);
            let scaled = compose::proxy(&mut cx.tree, Paint::Transform(Transform::scale(factor, factor, Alignment::CENTER)), Some(card), "Transform");
            compose::proxy(&mut cx.tree, Paint::Transform(Transform::translate(dx * behind as f64, dy * behind as f64)), Some(scaled), "Transform")
        } else if drag != (0.0, 0.0) {
            let rotated = compose::proxy(&mut cx.tree, Paint::Transform(Transform::rotate(0.0, Alignment::CENTER)), Some(card), "Transform");
            tilt = Some(rotated);
            compose::proxy(&mut cx.tree, Paint::Transform(Transform::translate(drag.0, drag.1)), Some(rotated), "Transform")
        } else {
            card
        };
        layers.push(compose::positioned(&mut cx.tree, Positioned::FILL, card));
    }
    let mut stack = compose::stack(&mut cx.tree, StackSpec { clip: false, ..StackSpec::default() }, &layers);
    if let Some(rotated) = tilt {
        let max_angle = (ws::opt(p, k, "max_angle").unwrap_or(30.0) as f64 * 10.0).round() / 10.0;
        let hook = Tilt { rotated, dx: drag.0, max_angle };
        stack = compose::single(&mut cx.tree, crate::render::layout::prim::Prim::LayoutBuilder(std::rc::Rc::new(hook)), Some(stack), "LayoutBuilder");
    }
    let padded = compose::padding(&mut cx.tree, Edges::symmetric(20.0, 25.0), Some(stack));
    compose::sized_box(&mut cx.tree, None, Some(height), Some(padded))
}
struct Tilt {
    rotated: crate::render::layout::BoxId,
    dx: f64,
    max_angle: f64,
}
impl crate::render::layout::prim::table::LayoutHook for Tilt {
    fn name(&self) -> &'static str {
        "_RenderLayoutBuilder"
    }
    fn constraints(&self, _c: crate::render::layout::Constraints) {}
    fn build(&self, t: &mut crate::render::layout::tree::BoxTree, c: crate::render::layout::Constraints) {
        use crate::render::layout::tree::{Paint, Transform};
        let w = c.max_w;
        let angle = if w > 0.0 { (self.dx / w).clamp(-1.0, 1.0) } else { 0.0 } * self.max_angle * std::f64::consts::PI / 180.0;
        t.node_mut(self.rotated).paint = Paint::Transform(Transform::rotate(angle, crate::render::layout::geom::Alignment::CENTER));
    }
}
#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::SwipeableStack).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), crate::widget::swipeable_stack::SPEC.props.len());
        assert_eq!(props["direction"]["choices"], json!(["all", "down", "up", "left", "right", "horizontal", "vertical"]));
        assert_eq!((&props["nextCardScale"]["default"], &props["nextCardScale"]["bindable"]), (&Value::Null, &json!("scale")));
        assert_eq!(props["cardPadding"]["type"], json!("object"));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Swipe");
        let stack = Node::new(Kind::SwipeableStack);
        let id = stack.id;
        p.pages[0].root.children.push(stack);
        let set = |p: &mut Project, props: Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "loop": true, "direction": "vertical", "displayCount": 4.6, "nextCardScale": 0.75, "threshold": 0.25, "maxAngle": 15, "backCardOffsetX": 2,
            "backCardOffsetY": -6, "cardPadding": [1, 2, 3, 4], "activePage": 2 })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains(&format!("FullSwipeableStack(height: 280.0, loop: true, direction: 'Vertical', displayCount: 5, nextCardScale: 0.75, maxAngle: 15.0, threshold: 0.25, backCardOffset: const Offset(2.0, -6.0), \
            cardPadding: EdgeInsetsDirectional.fromSTEB(1.0, 2.0, 3.0, 4.0), controller: _swipeableStackControllers['{id}'] ??= FullSwipeableStackController(), children:\n")), "{code}");
        let spec = &p.pages[0].root.find(id).unwrap().props.spec;
        assert_eq!((spec.get("direction").map(String::as_str), spec.get("card_pad").map(String::as_str), spec.get("active_page").map(String::as_str)), (Some("Vertical"), Some("1,2,3,4"), Some("2")));
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["direction"], &view["props"]["cardPadding"], &view["props"]["activePage"]), (&json!("vertical"), &json!([1, 2, 3, 4]), &json!(2)));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "loop": null, "direction": null, "displayCount": null, "nextCardScale": null, "threshold": null, "maxAngle": null, "backCardOffsetX": null, "backCardOffsetY": null })).unwrap();
        assert!(crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text.contains(&format!("FullSwipeableStack(height: 280.0, loop: false, direction: 'All', displayCount: 3, nextCardScale: 0.90, maxAngle: 30.0, threshold: 0.50, \
            backCardOffset: const Offset(0.0, 40.0), cardPadding: EdgeInsetsDirectional.fromSTEB(1.0, 2.0, 3.0, 4.0), \
            controller: _swipeableStackControllers['{id}'] ??= FullSwipeableStackController(), children:\n")));
        let e = set(&mut p, json!({ "direction": "diagonal" })).unwrap_err();
        assert!(e.contains("\"direction\" is one of all, down, up, left, right, horizontal, vertical"), "{e}");
    }

    #[test]
    fn the_stack_takes_its_settings_and_its_actions() {
        use crate::core::model::{Action, ActionFlow, Trigger};
        let mut p = Project::blank("Swipe");
        p.app_state.push(crate::core::model::Variable::new("value", crate::core::model::VarType::Double, "4"));
        let mut stack = Node::new(Kind::SwipeableStack);
        stack.id = 7731;
        stack.props.spec.insert("card_pad".into(), "4,8,4,8".into());
        for key in ["count", "threshold", "max_angle", "offset_y"] {
            stack.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": "value", "ty": "Double" })).unwrap());
        }
        let mut button = Node::new(Kind::Button);
        let action = |kind: &str, a: &str| { let mut c = crate::action::new_call(crate::action::def(kind).unwrap()); c.params.insert("widget".into(), "7731".into()); c.params.insert("action".into(), a.into()); Action::Do(c) };
        button.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![action("swipeable_stack", "Swipe Right"), action("swipeable_stack", "Undo"), action("clear_swipeable_stack", "")] });
        p.pages[0].root.children = vec![stack, button];
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("displayCount: (value).round(), nextCardScale: 0.90, maxAngle: (value).toDouble(), threshold: (value).toDouble(), \
            backCardOffset: Offset(0.0, (value).toDouble()), cardPadding: EdgeInsetsDirectional.fromSTEB(4.0, 8.0, 4.0, 8.0), \
            controller: _swipeableStackControllers['7731'] ??= FullSwipeableStackController(), children:"), "{code}");
        for method in ["swipeRight", "undo", "reset"] { assert!(code.contains(&format!("_swipeableStackControllers['7731']?.{method}();")), "{code}"); }
        assert!(!code.contains("needs its online service"), "{code}");
    }

    #[test]
    fn the_dragged_card_follows_the_pointer() {
        use crate::render::layout::{wrap, BuildCx, Constraints, Edges, Media, Mode, Offset, Platform, Size};
        let mut p = Project::blank("Swipe");
        let mut stack = Node::new(Kind::SwipeableStack);
        stack.id = 7740;
        stack.props.spec.insert("max_angle".into(), "20".into());
        stack.children = (0..3).map(|i| { let mut c = Node::new(Kind::Container); c.id = 7741 + i; c }).collect();
        p.pages[0].root.children = vec![stack];
        let corners = |drag: Option<(f32, f32)>| {
            let mut rt = crate::render::Runtime::default();
            if let Some((x, y)) = drag {
                rt.vals.insert(7740, crate::render::RtVal { num: Some(x), drag_y: y, ..Default::default() });
            }
            let engine = crate::render::layout::text::fixed::FixedTextEngine;
            let media = Media { size: Size::new(300.0, 800.0), padding: Edges::ZERO, text_scale: 1.0 };
            let mut cx = BuildCx::new(&p, &rt, media, Platform::Android, Mode::Exact, false, &engine, egui::Context::default());
            let root = wrap::node(&mut cx, &p.pages[0].root, false).unwrap();
            crate::render::layout::layout_root(&mut cx.tree, root, Constraints::loose(Size::new(300.0, 800.0)));
            let card = cx.nodes.iter().find(|b| b.id == 7741).unwrap().outer;
            let behind = cx.nodes.iter().find(|b| b.id == 7742).unwrap().outer;
            let size = cx.tree.size(card);
            let m = cx.tree.transform_to_root(card);
            let at = |q: Offset| m.map_or_else(|| cx.tree.global_offset(card).plus(q), |m| crate::render::layout::tree::apply(m, q));
            (at(Offset::ZERO), at(Offset::new(size.w, size.h)), size, cx.tree.global_rect(behind))
        };
        let (tl, br, size, behind) = corners(None);
        let (dx, dy) = (65.0, -12.0);
        let (tl2, br2, size2, behind2) = corners(Some((dx as f32, dy as f32)));
        assert_eq!((size2, behind2), (size, behind));
        let angle = (dx / size.w).clamp(-1.0, 1.0) * 20.0f64.to_radians();
        let c = Offset::new((tl.x + br.x) / 2.0, (tl.y + br.y) / 2.0);
        let turned = |q: Offset| {
            let (x, y) = (q.x - c.x, q.y - c.y);
            Offset::new(c.x + x * angle.cos() - y * angle.sin() + dx, c.y + x * angle.sin() + y * angle.cos() + dy)
        };
        for (got, want) in [(tl2, turned(tl)), (br2, turned(br))] {
            assert!((got.x - want.x).abs() < 1e-9 && (got.y - want.y).abs() < 1e-9, "{got:?} {want:?}");
        }
        assert!(angle > 0.05);
    }

}
