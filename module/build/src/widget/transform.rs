use crate::export::codegen::Gen;
use crate::core::dart::Call;
use crate::core::model::{Kind, Node};
use crate::editor::property::widget_specs::{F, R, h, r};
use super::{PropSpec, PropType, SpecValue, WidgetSpec, spec_prop};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Transform,
    label: "Transform",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: ROWS,
    title: Some("Transform Properties"),
    packages: &[],
    stored: &[],
    description: "Rotates (degrees), scales or moves its one child (Transform.rotate / scale / translate), around an origin; rotate and scale can animate their changes (AnimatedRotation / AnimatedScale).",
    props: &PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("material", '\u{e678}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    *p.value_mut() = 1.0;
    *p.max_mut() = 0.0;
}

const ORIGINS: &[&str] = &["Center", "Top Left", "Top Center", "Top Right", "Center Left", "Center Right", "Bottom Left", "Bottom Center", "Bottom Right"];

pub(crate) static ROWS: &[R] = &[
    r("Transform Type", "type", F::Choice(&["Scale", "Skew", "Rotate", "Translate"], "Rotate")),
    r("Rotate (degree)", "rotate", F::Num(0.0)).when("type=Rotate"),
    r("Scale", "scale", F::Num(1.0)).when("type=Scale"),
    h("Translate X", "dx", F::Num(0.0)).when("type=Translate"), h("Translate Y", "dy", F::Num(0.0)).when("type=Translate"),
    h("Skew X (degree)", "skew_x", F::Num(0.0)).when("type=Skew"), h("Skew Y (degree)", "skew_y", F::Num(0.0)).when("type=Skew"),
    r("Transform Origin and Alignment", "origin", F::Choice(ORIGINS, "Center")),
    r("Implicit Animation", "animate", F::Switch(false)),
    r("Animation Curve", "curve", F::Choice(CURVE_NAMES, "Ease In Out")),
    r("Duration (ms)", "duration", F::Num(300.0)),
];

pub(crate) const CURVE_NAMES: &[&str] = &["Linear", "Ease", "Ease In", "Ease Out", "Ease In Out", "Fast Out Slow In", "Bounce In", "Bounce Out", "Elastic In", "Elastic Out"];

const TYPES: &[(&str, &str)] = &[("Scale", "scale"), ("Skew", "skew"), ("Rotate", "rotate"), ("Translate", "translate")];

const ALIGNMENTS: &[(&str, &str)] = &[("Center", "center"), ("Top Left", "topLeft"), ("Top Center", "topCenter"), ("Top Right", "topRight"), ("Center Left", "centerLeft"),
    ("Center Right", "centerRight"), ("Bottom Left", "bottomLeft"), ("Bottom Center", "bottomCenter"), ("Bottom Right", "bottomRight")];

static PROPS: [PropSpec; 7] = [
    spec_prop!("transformType", "Transform Type", PropType::Choice(&["scale", "skew", "rotate", "translate"]), SpecValue::Choice(TYPES), "type", None,
        "Transform.scale, a skew (Matrix4.skew), Transform.rotate or Transform.translate; null: rotate (or scale, for an old project whose stored `value` isn't 1 or 0)"),
    spec_prop!("angleDegrees", "Rotate (degree)", PropType::Number, SpecValue::Number, "rotate", Some("rotate"),
        "with rotate: the angle in degrees (Transform.rotate's angle in radians, AnimatedRotation's turns); null: 0"),
    spec_prop!("scale", "Scale", PropType::Number, SpecValue::Number, "scale", Some("scale"),
        "with scale; null: 1 (or an old project's stored `value`)"),
    spec_prop!("dx", "Translate X", PropType::Number, SpecValue::Number, "dx", Some("dx"), "with translate: the horizontal offset; null: 0"),
    spec_prop!("dy", "Translate Y", PropType::Number, SpecValue::Number, "dy", Some("dy"), "with translate: the vertical offset; null: 0"),
    spec_prop!("alignment", "Transform Origin and Alignment", PropType::Choice(&["center", "topLeft", "topCenter", "topRight", "centerLeft", "centerRight", "bottomLeft", "bottomCenter", "bottomRight"]),
        SpecValue::Choice(ALIGNMENTS), "origin", None, "the origin of a rotation or a scale (Alignment); null: center"),
    spec_prop!("implicitAnimation", "Implicit Animation", PropType::Bool, SpecValue::Bool, "animate", None,
        "animate changes of a rotation or a scale (AnimatedRotation / AnimatedScale, 300 ms); null: false"),
];

pub(crate) fn kind_of(p: &crate::core::model::WidgetProps) -> String {
    if !p.spec.contains_key("type") && p.value() != 1.0 && p.value() != 0.0 { "Scale".to_string() } else { crate::editor::property::widget_specs::text(p, Kind::Transform, "type") }
}

pub(crate) fn origin_alignment(p: &crate::core::model::WidgetProps) -> Option<(f32, f32)> {
    let read = |key: &str| p.spec.get(key).and_then(|v| v.trim().parse::<f32>().ok());
    if let (Some(x), Some(y)) = (read("origin_x"), read("origin_y")) { return Some((x, y)); }
    let name = ALIGNMENTS.iter().find(|(label, _)| *label == crate::editor::property::widget_specs::text(p, Kind::Transform, "origin")).map_or("center", |(_, name)| *name);
    if name == "center" { return None; }
    let x = if name.ends_with("Left") { -1.0 } else if name.ends_with("Right") { 1.0 } else { 0.0 };
    let y = if name.starts_with("top") { -1.0 } else if name.starts_with("bottom") { 1.0 } else { 0.0 };
    Some((x, y))
}

pub(crate) fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let kind = kind_of(p);
    let animate = ws::on(p, k, "animate");
    let duration = format!("duration: const Duration(milliseconds: {})", ws::opt(p, k, "duration").map_or(300, |d| d.round() as i64));
    let duration = match p.spec.get("curve") { Some(c) if !c.is_empty() => format!("{duration}, curve: Curves.{}", crate::action::curve_name(c)), _ => duration };
    let c = match kind.as_str() {
        "Scale" => {
            let scale = g.number(p, "scale", if p.spec.contains_key("scale") || p.value() == 0.0 { ws::num(p, k, "scale") } else { p.value() });
            if animate {
                Call::new("AnimatedScale").inline(format!("scale: {scale:.2}")).inline(duration.clone())
            } else {
                Call::new("Transform.scale").inline(format!("scale: {scale:.2}"))
            }
        }
        "Translate" => {
            let (dx, dy) = (g.number(p, "dx", ws::num(p, k, "dx")), g.number(p, "dy", ws::num(p, k, "dy")));
            let constant = if p.bindings.contains_key("dx") || p.bindings.contains_key("dy") { "" } else { "const " };
            Call::new("Transform.translate").inline(format!("offset: {constant}Offset({dx:.1}, {dy:.1})"))
        }
        "Skew" => {
            let (x, y) = (ws::num(p, k, "skew_x").to_radians(), ws::num(p, k, "skew_y").to_radians());
            Call::new("Transform").inline(format!("transform: Matrix4.skew({x:.5}, {y:.5})"))
        }
        _ => {
            let deg = ws::num(p, k, "rotate");
            let bound = crate::core::bindings::dart_value(g.project, p, "rotate").map(|v| format!("({v}).toDouble()"));
            if animate {
                let turns = bound.as_ref().map_or_else(|| format!("{:.4}", deg / 360.0), |v| format!("{v} / 360"));
                Call::new("AnimatedRotation").inline(format!("turns: {turns}")).inline(duration.clone())
            } else {
                let angle = bound.as_ref().map_or_else(|| format!("{:.5}", deg.to_radians()), |v| format!("{v} * 3.141592653589793 / 180"));
                Call::new("Transform.rotate").inline(format!("angle: {angle}"))
            }
        }
    };
    let named = ALIGNMENTS.iter().find(|(label, _)| *label == ws::text(p, k, "origin")).map_or("center", |(_, name)| *name);
    let c = if kind == "Translate" { c }
        else if let (Some(x), Some(y)) = (p.spec.get("origin_x").and_then(|v| v.parse::<f32>().ok()), p.spec.get("origin_y").and_then(|v| v.parse::<f32>().ok())) {
            c.inline(format!("alignment: Alignment({}, {})", crate::render::shaders::dart_double(x as f64), crate::render::shaders::dart_double(y as f64)))
        } else if named != "center" { c.inline(format!("alignment: Alignment.{named}")) } else { c };
    let (dx, dy) = (ws::opt(p, k, "origin_dx"), ws::opt(p, k, "origin_dy"));
    let c = if kind != "Translate" && !animate && (dx.is_some() || dy.is_some()) {
        c.inline(format!("origin: Offset({}, {})", crate::render::shaders::dart_double(dx.unwrap_or(0.0) as f64), crate::render::shaders::dart_double(dy.unwrap_or(0.0) as f64)))
    } else { c };
    c.children(g.one_child_block(n, ind))
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::Transform).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["transformType"]["choices"], json!(["scale", "skew", "rotate", "translate"]));
        assert_eq!((&props["dx"]["default"], &props["dx"]["bindable"]), (&Value::Null, &json!("dx")));
        assert_eq!(props["alignment"]["default"], Value::Null);
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Transform");
        let transform = Node::new(Kind::Transform);
        let id = transform.id;
        p.pages[0].root.children.push(transform);
        let set = |p: &mut Project, props: Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "transformType": "scale", "scale": 1.5, "alignment": "bottomRight", "implicitAnimation": true })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("AnimatedScale(scale: 1.50, duration: const Duration(milliseconds: 300), alignment: Alignment.bottomRight,\n"), "{code}");
        let spec = &p.pages[0].root.find(id).unwrap().props.spec;
        assert_eq!((spec.get("type").map(String::as_str), spec.get("origin").map(String::as_str)), (Some("Scale"), Some("Bottom Right")));
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["transformType"], &view["props"]["scale"], &view["props"]["alignment"]), (&json!("scale"), &json!(1.5), &json!("bottomRight")));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "transformType": "Rotate", "angleDegrees": 90, "implicitAnimation": null, "alignment": null })).unwrap();
        assert!(crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("Transform.rotate(angle: 1.57080,\n"));
        set(&mut p, json!({ "transformType": "translate", "dx": 12, "dy": -4 })).unwrap();
        assert!(crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("Transform.translate(offset: const Offset(12.0, -4.0),\n"));
        let e = set(&mut p, json!({ "transformType": "shear" })).unwrap_err();
        assert!(e.contains("\"transformType\" is one of scale, skew, rotate, translate"), "{e}");
    }

    #[test]
    fn rotate_and_scale_from_variables_are_exported() {
        let mut p = Project::blank("Transform");
        p.app_state.push(crate::core::model::Variable::new("value", crate::core::model::VarType::Double, "45"));
        let transform = |ty: &str, key: &str, animate: bool| {
            let mut n = Node::new(Kind::Transform);
            n.props.spec.insert("type".into(), ty.into());
            if animate { n.props.spec.insert("animate".into(), "true".into()); }
            n.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": "value", "ty": "Double" })).unwrap());
            n
        };
        p.pages[0].root.children = vec![transform("Rotate", "rotate", false), transform("Rotate", "rotate", true), transform("Scale", "scale", false), transform("Scale", "scale", true)];
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Transform.rotate(angle: (value).toDouble() * 3.141592653589793 / 180,\n"), "{code}");
        assert!(code.contains("AnimatedRotation(turns: (value).toDouble() / 360, duration: const Duration(milliseconds: 300),\n"), "{code}");
        assert!(code.contains("Transform.scale(scale: (value).toDouble(),\n"), "{code}");
        assert!(code.contains("AnimatedScale(scale: (value).toDouble(), duration: const Duration(milliseconds: 300),\n"), "{code}");
    }
}
