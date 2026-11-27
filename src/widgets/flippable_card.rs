//! FlippableCard in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): flip_card's FlipCard, its first child
//! the front and its second the back (two Containers reading "Front" and "Back" on a new one, WidgetSpec::children).
//! The package (flip_card, exported by widgets.dart) is named in its registry entry (`WidgetSpec::packages`); the Flippable Card action
//! is in actions.rs. Its rows are spec rows (`ROWS`).
//!
//! Fixed (PLAN_MIGRATION.md, bugs): the ⚙ of Flip on Tap and of the duration are exported (they were shown and saved
//! only); the card's width and height (100 × 100 on a new one, drawn so on the canvas) are a SizedBox around it (they
//! weren't exported); the Flippable Card action reaches the card's FlipCardController (`_flipCardControllers`; it was
//! exported as a comment).

use super::panel::{Editor, PanelCtx, Row};
use super::strip::{Strip, HALF};
use super::{spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node, VarType};
use egui::Ui;
use crate::widget_specs::{r, F, R};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::FlippableCard,
    label: "FlippableCard",
    new: new_props,
    children: new_children,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: ROWS,
    title: Some("Flippable Card Properties"),
    packages: &["flip_card"],
    stored: &[],
    description: "A card that flips between two faces (flip_card's FlipCard): its first child is the front, its second the back.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e98e}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &["Flip on Tap"],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    // WidgetsTest capture: a 100 x 100 card reading "Front".
    p.width_mode = SizeMode::Fixed;
    p.width = 100.0;
    p.height_mode = SizeMode::Fixed;
    p.height = 100.0;
}

fn new_children() -> Vec<crate::model::Node> {
    #[allow(unused_imports)]
    use crate::model::*;
    // 19-flippablecard/01-ajout: « Card Front » and « Card Back » slots, each a Container filling the card
    // (Primary, then Secondary; corners 8; its Text in the middle) reading « Front » and « Back » in white.
    ["Front", "Back"]
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let face = Node::new(Kind::Container)
                .with(|p| {
                    p.width_mode = SizeMode::Fill;
                    p.height_mode = SizeMode::Fill;
                    *p.radius_mut() = 8.0;
                    *p.fill_mut() = ColorRef::theme(if i == 0 { "Primary" } else { "Secondary" });
                    *p.align_mut() = Align9 { x: 0, y: 0 };
                })
                .kids(vec![Node::new(Kind::Text).with(|p| {
                    *p.text_mut() = (*t).into();
                    *p.style_mut() = "Body Medium".into();
                    *p.color_mut() = ColorRef::Custom([255, 255, 255, 255]);
                })]);
            let mut slot = Node::new(Kind::PlaceholderWidget).kids(vec![face]);
            slot.name = if i == 0 { "Card Front" } else { "Card Back" }.into();
            slot
        })
        .collect()
}

/// Flip Direction (label, FlipDirection's name in lower case).
const DIRECTIONS: &[(&str, &str)] = &[("Horizontal", "horizontal"), ("Vertical", "vertical")];

/// Its rows (right/strips/flippablecard), drawn by right::spec_ui.
pub(crate) static ROWS: &[R] = &[
    r("Edit Back of Card", "back", F::Switch(false)),
    r("Flip on Tap", "flip_tap", F::Switch(true)),
    r("Flip Direction", "direction", F::Choice(&["Horizontal", "Vertical"], "Horizontal")),
    r("Flip Animation Duration (ms)", "duration", F::Int(400)),
];

static PROPS: [PropSpec; 4] = [
    spec_prop!("editBack", "Edit Back of Card", PropType::Bool, SpecValue::Bool, "back", None, "the canvas shows the back (second child); null: false; not exported"),
    spec_prop!("flipOnTouch", "Flip on Tap", PropType::Bool, SpecValue::Bool, "flip_tap", Some("flip_tap"), "a tap flips the card; null: true").with_ff("flippableCard.flipOnTapValue"),
    spec_prop!("direction", "Flip Direction", PropType::Choice(&["horizontal", "vertical"]), SpecValue::Choice(DIRECTIONS), "direction", None,
        "FlipDirection.HORIZONTAL or VERTICAL; null: horizontal"),
    spec_prop!("speed", "Flip Animation Duration (ms)", PropType::Number, SpecValue::Number, "duration", Some("duration"),
        "the flip's duration in milliseconds (whole); null: 400").with_ff("flippableCard.animationDurationMillisValue"),
];

/// The Flippable Card Properties section (19-flippablecard/02…06): Edit Back of Card, Flip on Tap ⚙, Flip Direction
/// (Vertical, Horizontal), Flip Animation Duration (ms) ⚙; the inks 36, 40, 33 and 63 apart.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(properties))];

fn properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    use crate::widget_specs as ws;
    let k = ctx.kind;
    let p = &mut *ctx.props;
    let mut s = Strip::new(ui, ctx.id, ctx.bindings, ctx.choices, 13.0);
    let mut back = ws::on(p, k, "back");
    if s.switch(ui, "Edit Back of Card", None, "", &mut back) { p.spec.insert("back".into(), back.to_string()); }
    s.ink += 40.0;
    let mut tap = ws::on(p, k, "flip_tap");
    if s.switch(ui, "Flip on Tap", Some(("flip_tap", VarType::Boolean)), "", &mut tap) { p.spec.insert("flip_tap".into(), tap.to_string()); }
    s.ink += 33.0;
    s.label(ui, s.x, "Flip Direction", None, "");
    let vertical = ws::text(p, k, "direction") == "Vertical";
    if let Some(i) = s.select(ui, "direction", &["Vertical", "Horizontal"], usize::from(!vertical)) { p.spec.insert("direction".into(), if i == 0 { "Vertical" } else { "Horizontal" }.into()); }
    s.ink += 63.0;
    s.label(ui, s.x, "Flip Animation Duration (ms)", Some(("duration", VarType::Integer)), "");
    let mut ms = ws::num(p, k, "duration").max(0.0).round() as u32;
    if s.integer(ui, s.x, HALF, Some("duration"), "duration", &mut ms) { p.spec.insert("duration".into(), ms.to_string()); }
    s.finish(ui, 60.0);
}

/// `FlipCard(flipOnTouch: …, direction: …, speed: …,` then `front:` and `back:` (`[child][0]`, or `const SizedBox()`),
/// for a call written at `ind`.
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let faces = g.block(ind + 1, |g, at| {
        g.line(at, "front:");
        g.one(n.children.first(), at + 1, "const SizedBox()");
        g.line(at, "back:");
        g.one(n.children.get(1), at + 1, "const SizedBox()");
    });
    let speed = crate::bindings::dart_value(g.project, p, "duration").map_or_else(|| (ws::num(p, k, "duration") as i64).to_string(), |v| format!("({v}).toInt()"));
    let card = Call::new("FlipCard")
        .inline(format!("flipOnTouch: {}", g.spec_on(p, k, "flip_tap")))
        .inline(format!("direction: FlipDirection.{}", if ws::text(p, k, "direction") == "Vertical" { "VERTICAL" } else { "HORIZONTAL" }))
        .inline(format!("speed: {speed}"))
        // The Flippable Card action's controller (actions::controller_fields).
        .inline(format!("controller: _flipCardControllers['{}'] ??= FlipCardController()", n.id))
        .children(faces);
    // The card's own width and height (the canvas draws it so).
    let (w, h) = (g.dimension(p, "width", p.width_mode, p.width), g.dimension(p, "height", p.height_mode, p.height));
    if w.is_none() && h.is_none() { return card; }
    Call::new("SizedBox").arg("width", w.unwrap_or_else(|| "null".into())).arg("height", h.unwrap_or_else(|| "null".into())).arg_call("child", card)
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5, step 7): `[SizedBox(width:, height:)] › FlipCard`,
/// flip_card 0.7.0's `Stack(fit: passthrough, alignment: center)` of both faces (flip_card.dart:205-242), each
/// `const SizedBox()` when missing. The face turned away (the back at rest, the front once flipped in the preview)
/// is turned by its `Transform`: not painted here.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::geom::Alignment;
    use crate::layout::prim::{StackFit, StackSpec};
    use crate::layout::tree::{Paint, Transform};
    use crate::layout::{compose, reserved};
    let p = &n.props;
    let flipped = cx.preview() && cx.rt.vals.get(&n.id).and_then(|v| v.on).unwrap_or(false);
    let vertical = crate::widget_specs::text(p, n.kind, "direction") == "Vertical";
    let mut faces = Vec::with_capacity(2);
    for i in 0..2 {
        let face = reserved::one_or(cx, n.children.get(i), |cx| compose::sized_box(&mut cx.tree, None, None, None));
        // At rest the face turned away is `rotateY(pi / 2)` (`rotateX` flipping vertically) under the perspective of
        // `setEntry(3, 2, 0.001)`, about its centre: edge-on, a line without width (height).
        let away = (i == 1) != flipped;
        let paint = if away { Paint::Transform(Transform::turn(std::f64::consts::FRAC_PI_2, 0.001, vertical, Alignment::CENTER)) } else { Paint::None };
        faces.push(compose::proxy(&mut cx.tree, paint, Some(face), "Transform"));
    }
    let spec = StackSpec { alignment: Alignment::CENTER, fit: StackFit::Passthrough, clip: false };
    let card = compose::stack(&mut cx.tree, spec, &faces);
    let card = compose::proxy(&mut cx.tree, Paint::None, Some(card), "GestureDetector");
    let (w, h) = reserved::dims(cx, p);
    if w.is_none() && h.is_none() {
        return card;
    }
    compose::sized_box(&mut cx.tree, w, h, Some(card))
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::FlippableCard).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["direction"]["choices"], json!(["horizontal", "vertical"]));
        assert_eq!((&props["flipOnTouch"]["default"], &props["flipOnTouch"]["bindable"]), (&Value::Null, &json!("flip_tap")));
    }

    /// The agent's settings reach the FlipCard; null gives the rows' defaults back.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Flip");
        let card = Node::new(Kind::FlippableCard);
        let id = card.id;
        p.pages[0].root.children.push(card);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "flipOnTouch": false, "direction": "vertical", "speed": 750, "editBack": true })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains(&format!("FlipCard(flipOnTouch: false, direction: FlipDirection.VERTICAL, speed: 750, controller: _flipCardControllers['{id}'] ??= FlipCardController(),\n")) && code.contains("back:\n"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["direction"], &view["props"]["speed"], &view["props"]["editBack"]), (&json!("vertical"), &json!(750), &json!(true)));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "flipOnTouch": null, "direction": null, "speed": null })).unwrap();
        assert!(crate::codegen::widgets_page_file(&p, &p.pages[0]).text.contains(&format!("FlipCard(flipOnTouch: true, direction: FlipDirection.HORIZONTAL, speed: 400, controller: _flipCardControllers['{id}'] ??= FlipCardController(),\n")));
        let e = set(&mut p, json!({ "direction": "diagonal" })).unwrap_err();
        assert!(e.contains("\"direction\" is one of horizontal, vertical"), "{e}");
    }

    /// The ⚙ of Flip on Tap and of the duration are exported, the card's width and height around it, and the Flippable
    /// Card action reaches its FlipCardController.
    #[test]
    fn the_card_takes_its_settings_size_and_action() {
        use crate::model::{Action, ActionFlow, Trigger};
        let mut p = Project::blank("Flip");
        p.app_state.push(crate::model::Variable::new("value", crate::model::VarType::Double, "4"));
        p.app_state.push(crate::model::Variable::new("flag", crate::model::VarType::Boolean, "true"));
        let mut card = Node::new(Kind::FlippableCard);
        card.id = 7741;
        card.props.width_mode = crate::model::SizeMode::Fixed;
        card.props.width = 100.0;
        card.props.height_mode = crate::model::SizeMode::Fixed;
        card.props.height = 120.0;
        card.props.bindings.insert("flip_tap".into(), serde_json::from_value(json!({ "source": "AppState", "name": "flag", "ty": "Boolean" })).unwrap());
        card.props.bindings.insert("duration".into(), serde_json::from_value(json!({ "source": "AppState", "name": "value", "ty": "Double" })).unwrap());
        let mut button = Node::new(Kind::Button);
        let mut flip = crate::actions::new_call(crate::actions::def("flippable_card").unwrap());
        flip.params.insert("widget".into(), "7741".into());
        button.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::Do(flip)] });
        p.pages[0].root.children = vec![card, button];
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("width: 100.0,") && code.contains("height: 120.0,"), "{code}");
        assert!(code.contains("FlipCard(flipOnTouch: flag, direction: FlipDirection.HORIZONTAL, speed: (value).toInt(), controller: _flipCardControllers['7741'] ??= FlipCardController(),"), "{code}");
        assert!(code.contains("await _flipCardControllers['7741']?.toggleCard();") && code.contains("final Map<String, FlipCardController> _flipCardControllers = {};"), "{code}");
    }
}
