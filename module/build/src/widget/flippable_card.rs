use crate::export::codegen::Gen;
use crate::core::dart::Call;
use crate::core::model::{Kind, Node};
use crate::editor::property::widget_specs::{F, R, r};
use super::{PropSpec, PropType, SpecValue, WidgetSpec, spec_prop};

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
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e98e}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &["Flip on Tap"],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    p.width_mode = SizeMode::Fixed;
    p.width = 100.0;
    p.height_mode = SizeMode::Fixed;
    p.height = 100.0;
}

fn new_children() -> Vec<crate::core::model::Node> {
    #[allow(unused_imports)]
    use crate::core::model::*;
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

const DIRECTIONS: &[(&str, &str)] = &[("Horizontal", "horizontal"), ("Vertical", "vertical")];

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

pub(crate) fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let faces = g.block(ind + 1, |g, at| {
        g.line(at, "front:");
        g.one(n.children.first(), at + 1, "const SizedBox()");
        g.line(at, "back:");
        g.one(n.children.get(1), at + 1, "const SizedBox()");
    });
    let speed = crate::core::bindings::dart_value(g.project, p, "duration").map_or_else(|| (ws::num(p, k, "duration") as i64).to_string(), |v| format!("({v}).toInt()"));
    let card = Call::new("FlipCard")
        .inline(format!("flipOnTouch: {}", g.spec_on(p, k, "flip_tap")))
        .inline(format!("direction: FlipDirection.{}", if ws::text(p, k, "direction") == "Vertical" { "VERTICAL" } else { "HORIZONTAL" }))
        .inline(format!("speed: {speed}"))
        .inline(format!("controller: _flipCardControllers['{}'] ??= FlipCardController()", n.id))
        .children(faces);
    let (w, h) = (g.dimension(p, "width", p.width_mode, p.width), g.dimension(p, "height", p.height_mode, p.height));
    if w.is_none() && h.is_none() { return card; }
    Call::new("SizedBox").arg("width", w.unwrap_or_else(|| "null".into())).arg("height", h.unwrap_or_else(|| "null".into())).arg_call("child", card)
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::FlippableCard).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["direction"]["choices"], json!(["horizontal", "vertical"]));
        assert_eq!((&props["flipOnTouch"]["default"], &props["flipOnTouch"]["bindable"]), (&Value::Null, &json!("flip_tap")));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Flip");
        let card = Node::new(Kind::FlippableCard);
        let id = card.id;
        p.pages[0].root.children.push(card);
        let set = |p: &mut Project, props: Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "flipOnTouch": false, "direction": "vertical", "speed": 750, "editBack": true })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains(&format!("FlipCard(flipOnTouch: false, direction: FlipDirection.VERTICAL, speed: 750, controller: _flipCardControllers['{id}'] ??= FlipCardController(),\n")) && code.contains("back:\n"), "{code}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["direction"], &view["props"]["speed"], &view["props"]["editBack"]), (&json!("vertical"), &json!(750), &json!(true)));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "flipOnTouch": null, "direction": null, "speed": null })).unwrap();
        assert!(crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text.contains(&format!("FlipCard(flipOnTouch: true, direction: FlipDirection.HORIZONTAL, speed: 400, controller: _flipCardControllers['{id}'] ??= FlipCardController(),\n")));
        let e = set(&mut p, json!({ "direction": "diagonal" })).unwrap_err();
        assert!(e.contains("\"direction\" is one of horizontal, vertical"), "{e}");
    }

    #[test]
    fn the_card_takes_its_settings_size_and_action() {
        use crate::core::model::{Action, ActionFlow, Trigger};
        let mut p = Project::blank("Flip");
        p.app_state.push(crate::core::model::Variable::new("value", crate::core::model::VarType::Double, "4"));
        p.app_state.push(crate::core::model::Variable::new("flag", crate::core::model::VarType::Boolean, "true"));
        let mut card = Node::new(Kind::FlippableCard);
        card.id = 7741;
        card.props.width_mode = crate::core::model::SizeMode::Fixed;
        card.props.width = 100.0;
        card.props.height_mode = crate::core::model::SizeMode::Fixed;
        card.props.height = 120.0;
        card.props.bindings.insert("flip_tap".into(), serde_json::from_value(json!({ "source": "AppState", "name": "flag", "ty": "Boolean" })).unwrap());
        card.props.bindings.insert("duration".into(), serde_json::from_value(json!({ "source": "AppState", "name": "value", "ty": "Double" })).unwrap());
        let mut button = Node::new(Kind::Button);
        let mut flip = crate::action::new_call(crate::action::def("flippable_card").unwrap());
        flip.params.insert("widget".into(), "7741".into());
        button.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::Do(flip)] });
        p.pages[0].root.children = vec![card, button];
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("width: 100.0,") && code.contains("height: 120.0,"), "{code}");
        assert!(code.contains("FlipCard(flipOnTouch: flag, direction: FlipDirection.HORIZONTAL, speed: (value).toInt(), controller: _flipCardControllers['7741'] ??= FlipCardController(),"), "{code}");
        assert!(code.contains("await _flipCardControllers['7741']?.toggleCard();") && code.contains("final Map<String, FlipCardController> _flipCardControllers = {};"), "{code}");
    }
}
