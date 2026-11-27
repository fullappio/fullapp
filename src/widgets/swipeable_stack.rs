//! SwipeableStack in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): FullSwipeableStack (a class of
//! widgets.dart, widgets/support.rs) showing its children as a stack of cards swiped away one by one (three Cards
//! with a photo on a new one, WidgetSpec::children), or cards generated from a list. Its rows are spec rows
//! (`ROWS`); the card the canvas shows is the "Active Page" selector above Visibility, shared with PageView
//! (`page_view::active_page`, spec "active_page"). The Swipeable Stack actions are in actions.rs.
//!
//! Fixed (PLAN_MIGRATION.md, bugs): Card Padding (cardPadding) and the ⚙ of Card Display Count, Swipe Threshold, Max
//! Angle and the Back Card Offset are exported (they were shown and saved only); the Swipeable Stack actions reach the
//! stack's controller (`_swipeableStackControllers`; they were exported as comments).

use super::panel::{Editor, PanelCtx, Row};
use super::strip::{Strip, HALF};
use super::{spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node, VarType};
use egui::Ui;
use crate::widget_specs::{h, r, F, R};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::SwipeableStack,
    label: "SwipeableStack",
    new: new_props,
    children: new_children,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: ROWS,
    title: Some("SwipeableStack Properties"),
    packages: &[],
    stored: &[],
    description: "A stack of cards swiped away one by one («swipeable_stack»): each child is a card (or cards generated from a list); its height is the stored height.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e989}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &["Loop"],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    p.width_mode = SizeMode::Fill;
    p.height_mode = SizeMode::Fixed;
    p.height = 280.0;
    // Exported in Expanded when added to a page (round19/code, round20/code/DataTable.dart).
    p.flex = 1;
}

fn new_children() -> Vec<crate::model::Node> {
    #[allow(unused_imports)]
    use crate::model::*;
    // 20-swipeablestack/01-ajout: four « SwipeableStack Page » slots, each a photo filling it, corners 16.
    (0..4u32)
        .map(|i| {
            Node::new(Kind::PlaceholderWidget).kids(vec![Node::new(Kind::Image).with(|p| {
                p.width_mode = SizeMode::Fill;
                p.height_mode = SizeMode::Fill;
                *p.radius_mut() = 16.0;
                *p.image_fit_mut() = crate::model::ImageFit::Cover;
                *p.image_seed_mut() = 30 + i;
                *p.image_path_mut() = crate::model::default_photo();
            })])
        })
        .collect()
}

/// Allowed Swipe Direction (label, the agent's name).
/// In the list's order (20-swipeablestack/05).
const DIRECTIONS: &[(&str, &str)] = &[("All", "all"), ("Down", "down"), ("Up", "up"), ("Left", "left"), ("Right", "right"), ("Horizontal", "horizontal"), ("Vertical", "vertical")];

/// The drag (`dx`, `dy`) an Allowed Swipe Direction lets through: an axis (Horizontal, Vertical), one way (Left, Right,
/// Up, Down) or any (All), as FullSwipeableStack's `_allowed` (widgets/support.rs).
pub fn allowed_drag(direction: &str, dx: f32, dy: f32) -> (f32, f32) {
    let mut x = if matches!(direction, "Vertical" | "Up" | "Down") { 0.0 } else { dx };
    let mut y = if matches!(direction, "Horizontal" | "Left" | "Right") { 0.0 } else { dy };
    if (direction == "Left" && x > 0.0) || (direction == "Right" && x < 0.0) { x = 0.0; }
    if (direction == "Up" && y > 0.0) || (direction == "Down" && y < 0.0) { y = 0.0; }
    (x, y)
}

/// Its rows (right/strips/swipeablestack), drawn by right::spec_ui.
pub(crate) static ROWS: &[R] = &[
    r("Loop", "loop", F::Switch(false)),
    r("Allowed Swipe Direction", "direction", F::Choice(&["All", "Down", "Up", "Left", "Right", "Horizontal", "Vertical"], "All")),
    // right/strips/swipeablestack: Swipe Threshold | Max Angle and the offsets are empty until set.
    h("Card Display Count", "count", F::Int(3)), h("Next Card Scale", "scale", F::Num(0.9)),
    h("Swipe Threshold", "threshold", F::Opt), h("Max Angle", "max_angle", F::Opt),
    r("Back Card Offset", "", F::Note),
    h("Horizontal", "offset_x", F::Opt), h("Vertical", "offset_y", F::Opt),
    r("Card Padding", "card_pad", F::Pad(0.0, 0.0, 0.0, 0.0)),
];

static PROPS: [PropSpec; 10] = [
    spec_prop!("loop", "Loop", PropType::Bool, SpecValue::Bool, "loop", Some("loop"), "the first card comes back after the last; null: false").with_ff("swipeableStack.loopValue"),
    spec_prop!("direction", "Allowed Swipe Direction", PropType::Choice(&["all", "down", "up", "left", "right", "horizontal", "vertical"]), SpecValue::Choice(DIRECTIONS), "direction", Some("direction"),
        "the directions a card can be swiped in; null: all"),
    spec_prop!("displayCount", "Card Display Count", PropType::Number, SpecValue::Number, "count", Some("count"),
        "the cards shown at once (rounded, at least 1); null: 3").with_ff("swipeableStack.cardDisplayCountValue"),
    spec_prop!("nextCardScale", "Next Card Scale", PropType::Number, SpecValue::Number, "scale", Some("scale"), "the scale of each card behind the top one; null: 0.9").with_ff("swipeableStack.scaleValue"),
    spec_prop!("threshold", "Swipe Threshold", PropType::Number, SpecValue::Number, "threshold", Some("threshold"),
        "the share of the width a card must be dragged to go; null or empty: 0.5"),
    spec_prop!("maxAngle", "Max Angle", PropType::Number, SpecValue::Number, "max_angle", Some("max_angle"),
        "the card's rotation (degrees) at a full width's drag; null or empty: 30"),
    spec_prop!("backCardOffsetX", "Back Card Offset › Horizontal", PropType::Number, SpecValue::Number, "offset_x", Some("offset_x"),
        "backCardOffset's dx for each card behind; null or empty: 0"),
    spec_prop!("backCardOffsetY", "Back Card Offset › Vertical", PropType::Number, SpecValue::Number, "offset_y", Some("offset_y"),
        "backCardOffset's dy for each card behind; null or empty: 40"),
    spec_prop!("cardPadding", "Card Padding", PropType::Object, SpecValue::Padding, "card_pad", None, "the padding around each card, [start, top, end, bottom]; null: none"),
    // The card the canvas shows: the selector PageView and Carousel have.
    super::page_view::ACTIVE_PAGE,
];

/// The SwipeableStack Properties section (20-swipeablestack/02…06): Loop ⚙, Allowed Swipe Direction, Card Display
/// Count ⚙ | Next Card Scale ⚙, Swipe Threshold ⚙ | Max Angle ⚙, « Back Card Offset ↺ » with Horizontal ⚙ | Vertical
/// ⚙, Card Padding; the inks 33, 63, 63, 67, 25 and 67 apart.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(properties))];

fn properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    use crate::widget_specs as ws;
    let (k, tokens) = (ctx.kind, ctx.spacing_tokens);
    let p = &mut *ctx.props;
    let mut s = Strip::new(ui, ctx.id, ctx.bindings, ctx.choices, 14.0);
    let (left, right) = (s.x, s.right());
    let mut looping = ws::on(p, k, "loop");
    if s.switch(ui, "Loop", Some(("loop", VarType::Boolean)), "", &mut looping) { p.spec.insert("loop".into(), looping.to_string()); }
    s.ink += 33.0;
    s.label(ui, s.x, "Allowed Swipe Direction", None, "");
    let names: Vec<&str> = DIRECTIONS.iter().map(|(l, _)| *l).collect();
    let at = names.iter().position(|l| *l == ws::text(p, k, "direction")).unwrap_or(0);
    if let Some(i) = s.select(ui, "direction", &names, at) { p.spec.insert("direction".into(), names[i].into()); }
    s.ink += 63.0;
    s.label(ui, s.x, "Card Display Count", Some(("count", VarType::Integer)), "");
    s.label(ui, right, "Next Card Scale", Some(("scale", VarType::Double)), "");
    let mut count = ws::num(p, k, "count").round().max(0.0) as u32;
    if s.integer(ui, s.x, HALF, Some("count"), "count", &mut count) { p.spec.insert("count".into(), count.max(1).to_string()); }
    let mut scale = ws::num(p, k, "scale");
    if s.double(ui, right, HALF, Some("scale"), "scale", &mut scale) { p.spec.insert("scale".into(), scale.to_string()); }
    s.ink += 63.0;
    // The optional numbers: stored once typed, taken out when emptied.
    let mut optional = |ui: &mut Ui, s: &mut Strip, x: f32, key: &'static str, p: &mut crate::model::WidgetProps| {
        let mut v = ws::opt(p, k, key);
        if s.optional(ui, x, HALF, Some(key), key, "", &mut v) {
            match v { Some(v) => { p.spec.insert(key.into(), v.to_string()); } None => { p.spec.remove(key); } }
        }
    };
    s.label(ui, s.x, "Swipe Threshold", Some(("threshold", VarType::Double)), "");
    s.label(ui, right, "Max Angle", Some(("max_angle", VarType::Double)), "");
    optional(ui, &mut s, left, "threshold", p);
    optional(ui, &mut s, right, "max_angle", p);
    s.ink += 67.0;
    let title = s.label(ui, s.x, "Back Card Offset", None, "");
    if super::strip::reset(ui, egui::Id::new(("swipe-offset-reset", s.node)), egui::pos2(title.right() + 14.0, s.ink + 5.0), "Reset") {
        p.spec.remove("offset_x");
        p.spec.remove("offset_y");
    }
    s.ink += 25.0;
    s.label(ui, s.x, "Horizontal", Some(("offset_x", VarType::Double)), "");
    s.label(ui, right, "Vertical", Some(("offset_y", VarType::Double)), "");
    optional(ui, &mut s, left, "offset_x", p);
    optional(ui, &mut s, right, "offset_y", p);
    s.ink += 67.0;
    let mut pad = ws::pad(p, k, "card_pad");
    let before = pad;
    let bar_x = s.x + 70.0;
    let bottom = s.padding(ui, &["Card", "Padding"], "card-padding", bar_x, 38.0, &mut pad, tokens);
    if pad != before { p.spec.insert("card_pad".into(), format!("{},{},{},{}", pad[0], pad[1], pad[2], pad[3])); }
    s.ink = bottom;
    s.finish(ui, 10.0);
}

/// `FullSwipeableStack(height: …, loop: …, …, children:` on one line, then its cards (written out, or generated from a
/// list), for a call written at `ind`.
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let cards = g.block(ind + 1, |g, at| {
        if !g.dynamic_list(n, at, "", None) { g.list(&n.children, at); }
    });
    // The offsets from variables (their ⚙): not a const Offset then.
    let (dx, dy) = (g.number(p, "offset_x", ws::opt(p, k, "offset_x").unwrap_or(0.0)), g.number(p, "offset_y", ws::opt(p, k, "offset_y").unwrap_or(40.0)));
    let constant = if p.bindings.contains_key("offset_x") || p.bindings.contains_key("offset_y") { "" } else { "const " };
    let count = crate::bindings::dart_value(g.project, p, "count").map_or_else(|| (ws::num(p, k, "count").round() as i64).max(1).to_string(), |v| format!("({v}).round()"));
    let pad = ws::pad(p, k, "card_pad");
    let mut c = Call::new(g.names.swipeable_stack)
        .inline(format!("height: {:.1}", g.number(p, "height", p.height)))
        .inline(format!("loop: {}", g.spec_on(p, k, "loop")))
        .inline(format!("direction: {}", g.spec_text(p, k, "direction")))
        .inline(format!("displayCount: {count}"))
        .inline(format!("nextCardScale: {:.2}", g.number(p, "scale", ws::num(p, k, "scale"))))
        .inline(format!("maxAngle: {:.1}", g.number(p, "max_angle", ws::opt(p, k, "max_angle").unwrap_or(30.0))))
        .inline(format!("threshold: {:.2}", g.number(p, "threshold", ws::opt(p, k, "threshold").unwrap_or(0.5))))
        .inline(format!("backCardOffset: {constant}Offset({dx:.1}, {dy:.1})"));
    if pad != [0.0; 4] {
        c = c.inline(format!("cardPadding: {}", crate::codegen::edge(&pad)));
    }
    // The Swipeable Stack actions' controller (actions::controller_fields).
    c.inline(format!("controller: _swipeableStackControllers['{}'] ??= {swipeable_stack_controller}()", n.id, swipeable_stack_controller = g.names.swipeable_stack_controller))
        .inline("children:")
        .open()
        .children(cards)
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5, step 7): FullSwipeableStack (widgets/support.rs) is
/// `SizedBox(height:) › Padding(symmetric(horizontal: 20, vertical: 25)) › LayoutBuilder › Stack` of the cards shown
/// (the top one and up to Card Display Count − 1 behind it, the last drawn on top), each `Positioned.fill ›
/// Padding(cardPadding)`; `SizedBox(height:)` alone once the cards are gone. The cards behind are moved and scaled by
/// their `Transform`s (`Transform.translate(backCardOffset × k) › Transform.scale(nextCardScale ^ k)`, at rest), which
/// paint them and move their boxes as `getRect` measures them. In the preview the top card is dragged as the app drags
/// it: `Transform.translate(offset: drag) › Transform.rotate(angle: (drag.dx / w).clamp(-1, 1) × maxAngle)`, `w` the
/// `LayoutBuilder`'s `maxWidth` (the canvas's drag, `RtVal::num` across and `drag_y` down, held to the Allowed Swipe
/// Direction); at rest both are identities and left out.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::geom::Edges;
    use crate::layout::prim::StackSpec;
    use crate::layout::geom::Alignment;
    use crate::layout::tree::{Paint, Positioned, Transform};
    use crate::layout::{compose, editor};
    use crate::widget_specs as ws;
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
    // `backCardOffset × k` then `nextCardScale ^ k` (about the card's centre) for the k-th card behind the top one.
    let scale = (ws::num(p, k, "scale") as f64 * 100.0).round() / 100.0;
    let offset = |key: &str, unset: f64| ws::opt(p, k, key).map_or(unset, |v| (v as f64 * 10.0).round() / 10.0);
    let (dx, dy) = (offset("offset_x", 0.0), offset("offset_y", 40.0));
    // The drag of the top card (the preview's only), and the rotate box whose angle the LayoutBuilder sets.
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
        // `maxAngle` as exported (one decimal).
        let max_angle = (ws::opt(p, k, "max_angle").unwrap_or(30.0) as f64 * 10.0).round() / 10.0;
        let hook = Tilt { rotated, dx: drag.0, max_angle };
        stack = compose::single(&mut cx.tree, crate::layout::prim::Prim::LayoutBuilder(std::rc::Rc::new(hook)), Some(stack), "LayoutBuilder");
    }
    let padded = compose::padding(&mut cx.tree, Edges::symmetric(20.0, 25.0), Some(stack));
    compose::sized_box(&mut cx.tree, None, Some(height), Some(padded))
}

/// FullSwipeableStack's `LayoutBuilder` under a drag: the top card's angle, `(drag.dx / w).clamp(-1.0, 1.0) × maxAngle × π
/// / 180` with `w = c.maxWidth`.
struct Tilt {
    rotated: crate::layout::BoxId,
    dx: f64,
    max_angle: f64,
}

impl crate::layout::prim::table::LayoutHook for Tilt {
    fn name(&self) -> &'static str {
        "_RenderLayoutBuilder"
    }
    fn constraints(&self, _c: crate::layout::Constraints) {}
    fn build(&self, t: &mut crate::layout::tree::BoxTree, c: crate::layout::Constraints) {
        use crate::layout::tree::{Paint, Transform};
        let w = c.max_w;
        let angle = if w > 0.0 { (self.dx / w).clamp(-1.0, 1.0) } else { 0.0 } * self.max_angle * std::f64::consts::PI / 180.0;
        t.node_mut(self.rotated).paint = Paint::Transform(Transform::rotate(angle, crate::layout::geom::Alignment::CENTER));
    }
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::SwipeableStack).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["direction"]["choices"], json!(["all", "down", "up", "left", "right", "horizontal", "vertical"]));
        assert_eq!((&props["nextCardScale"]["default"], &props["nextCardScale"]["bindable"]), (&Value::Null, &json!("scale")));
        assert_eq!(props["cardPadding"]["type"], json!("object"));
    }

    /// The agent's settings reach FullSwipeableStack; null gives the rows' defaults back.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Swipe");
        let stack = Node::new(Kind::SwipeableStack);
        let id = stack.id;
        p.pages[0].root.children.push(stack);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "loop": true, "direction": "vertical", "displayCount": 4.6, "nextCardScale": 0.75, "threshold": 0.25, "maxAngle": 15, "backCardOffsetX": 2,
            "backCardOffsetY": -6, "cardPadding": [1, 2, 3, 4], "activePage": 2 })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains(&format!("FullSwipeableStack(height: 280.0, loop: true, direction: 'Vertical', displayCount: 5, nextCardScale: 0.75, maxAngle: 15.0, threshold: 0.25, backCardOffset: const Offset(2.0, -6.0), \
            cardPadding: EdgeInsetsDirectional.fromSTEB(1.0, 2.0, 3.0, 4.0), controller: _swipeableStackControllers['{id}'] ??= FullSwipeableStackController(), children:\n")), "{code}");
        let spec = &p.pages[0].root.find(id).unwrap().props.spec;
        assert_eq!((spec.get("direction").map(String::as_str), spec.get("card_pad").map(String::as_str), spec.get("active_page").map(String::as_str)), (Some("Vertical"), Some("1,2,3,4"), Some("2")));
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["direction"], &view["props"]["cardPadding"], &view["props"]["activePage"]), (&json!("vertical"), &json!([1, 2, 3, 4]), &json!(2)));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "loop": null, "direction": null, "displayCount": null, "nextCardScale": null, "threshold": null, "maxAngle": null, "backCardOffsetX": null, "backCardOffsetY": null })).unwrap();
        assert!(crate::codegen::widgets_page_file(&p, &p.pages[0]).text.contains(&format!("FullSwipeableStack(height: 280.0, loop: false, direction: 'All', displayCount: 3, nextCardScale: 0.90, maxAngle: 30.0, threshold: 0.50, \
            backCardOffset: const Offset(0.0, 40.0), cardPadding: EdgeInsetsDirectional.fromSTEB(1.0, 2.0, 3.0, 4.0), \
            controller: _swipeableStackControllers['{id}'] ??= FullSwipeableStackController(), children:\n")));
        let e = set(&mut p, json!({ "direction": "diagonal" })).unwrap_err();
        assert!(e.contains("\"direction\" is one of all, down, up, left, right, horizontal, vertical"), "{e}");
    }

    /// Card Padding and the ⚙ of Card Display Count, Swipe Threshold, Max Angle and the Back Card Offset are exported;
    /// the Swipeable Stack actions reach the stack's controller.
    #[test]
    fn the_stack_takes_its_settings_and_its_actions() {
        use crate::model::{Action, ActionFlow, Trigger};
        let mut p = Project::blank("Swipe");
        p.app_state.push(crate::model::Variable::new("value", crate::model::VarType::Double, "4"));
        let mut stack = Node::new(Kind::SwipeableStack);
        stack.id = 7731;
        stack.props.spec.insert("card_pad".into(), "4,8,4,8".into());
        for key in ["count", "threshold", "max_angle", "offset_y"] {
            stack.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": "value", "ty": "Double" })).unwrap());
        }
        let mut button = Node::new(Kind::Button);
        let action = |kind: &str, a: &str| { let mut c = crate::actions::new_call(crate::actions::def(kind).unwrap()); c.params.insert("widget".into(), "7731".into()); c.params.insert("action".into(), a.into()); Action::Do(c) };
        button.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![action("swipeable_stack", "Swipe Right"), action("swipeable_stack", "Undo"), action("clear_swipeable_stack", "")] });
        p.pages[0].root.children = vec![stack, button];
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("displayCount: (value).round(), nextCardScale: 0.90, maxAngle: (value).toDouble(), threshold: (value).toDouble(), \
            backCardOffset: Offset(0.0, (value).toDouble()), cardPadding: EdgeInsetsDirectional.fromSTEB(4.0, 8.0, 4.0, 8.0), \
            controller: _swipeableStackControllers['7731'] ??= FullSwipeableStackController(), children:"), "{code}");
        for method in ["swipeRight", "undo", "reset"] { assert!(code.contains(&format!("_swipeableStackControllers['7731']?.{method}();")), "{code}"); }
        assert!(!code.contains("needs its online service"), "{code}");
    }

    /// The preview's drag moves the top card and turns it as FullSwipeableStack does (`Transform.translate(drag) ›
    /// Transform.rotate((drag.dx / w).clamp(-1, 1) × maxAngle)`, `w` the LayoutBuilder's width); the cards behind stay.
    #[test]
    fn the_dragged_card_follows_the_pointer() {
        use crate::layout::{wrap, BuildCx, Constraints, Edges, Media, Mode, Offset, Platform, Size};
        let mut p = Project::blank("Swipe");
        let mut stack = Node::new(Kind::SwipeableStack);
        stack.id = 7740;
        stack.props.spec.insert("max_angle".into(), "20".into());
        stack.children = (0..3).map(|i| { let mut c = Node::new(Kind::Container); c.id = 7741 + i; c }).collect();
        p.pages[0].root.children = vec![stack];
        // The top card's corners in the root's coordinates, with the runtime's drag.
        let corners = |drag: Option<(f32, f32)>| {
            let mut rt = crate::render::Runtime::default();
            if let Some((x, y)) = drag {
                rt.vals.insert(7740, crate::render::RtVal { num: Some(x), drag_y: y, ..Default::default() });
            }
            let engine = crate::layout::text::fixed::FixedTextEngine;
            let media = Media { size: Size::new(300.0, 800.0), padding: Edges::ZERO, text_scale: 1.0 };
            let mut cx = BuildCx::new(&p, &rt, media, Platform::Android, Mode::Exact, false, &engine, egui::Context::default());
            let root = wrap::node(&mut cx, &p.pages[0].root, false).unwrap();
            crate::layout::layout_root(&mut cx.tree, root, Constraints::loose(Size::new(300.0, 800.0)));
            let card = cx.nodes.iter().find(|b| b.id == 7741).unwrap().outer;
            let behind = cx.nodes.iter().find(|b| b.id == 7742).unwrap().outer;
            let size = cx.tree.size(card);
            let m = cx.tree.transform_to_root(card);
            let at = |q: Offset| m.map_or_else(|| cx.tree.global_offset(card).plus(q), |m| crate::layout::tree::apply(m, q));
            (at(Offset::ZERO), at(Offset::new(size.w, size.h)), size, cx.tree.global_rect(behind))
        };
        let (tl, br, size, behind) = corners(None);
        let (dx, dy) = (65.0, -12.0);
        let (tl2, br2, size2, behind2) = corners(Some((dx as f32, dy as f32)));
        assert_eq!((size2, behind2), (size, behind));
        // The width the LayoutBuilder gets is the card's (Positioned.fill, no Card Padding).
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

/// Swipeable stack (FlutterFlowSwipeableStack template, App __const 0x41e08e9 / 0x41e09b6): `threshold ?? 50`
/// percent of the card width, `padding ?? EdgeInsets.symmetric(horizontal: 20, …)` (the preview's swipe).
pub const THRESHOLD: f32 = 0.5;

pub const PAD_X: f32 = 20.0;
