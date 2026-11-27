use crate::export::codegen::Gen;
use crate::core::dart::Call;
use crate::core::model::{Kind, Node, SizeMode};
use serde_json::json;
use super::{PropSpec, PropType, WidgetSpec, color_from, color_value, from, toggle, value};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Slider,
    label: "Slider",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "A slider between min and max whose value the page keeps; its On Selected actions run when it moves. initialValue can come from a Double variable (binding \"value\"): the thumb starts there.",
    props: &PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e926}'),
    value: Some(super::WidgetValue { ty: crate::core::model::VarType::Double, initial: Some(super::number_value), focus: false }),
    triggers: &[crate::core::model::Trigger::OnSelected],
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
    *p.min_mut() = 0.0;
    *p.max_mut() = 10.0;
    *p.value_mut() = 5.0;
    *p.color_mut() = ColorRef::theme("Primary");
    p.form_mut().platform_android = true;
}

static PROPS: [PropSpec; 11] = [
    PropSpec { name: "initialValue", label: "Initial Value", ty: PropType::Number, optional: false,
        help: "Flutter's value: where the thumb starts (and stands in the editor) when it has no variable; the page then keeps the person's choice",
        binding: Some("value"), fields: &["value"], get: |p| json!(p.value()), set: |p, v| { *p.value_mut() = from("initialValue", v)?; Ok(()) }, ff: Some("slider.initialValueValue"), dart: None },
    PropSpec { name: "min", label: "Minimum", ty: PropType::Number, optional: false, help: "", binding: Some("min"), fields: &["min"],
        get: |p| json!(p.min()), set: |p, v| { *p.min_mut() = from("min", v)?; Ok(()) }, ff: Some("slider.minValue"), dart: None },
    PropSpec { name: "max", label: "Maximum", ty: PropType::Number, optional: false, help: "", binding: Some("max"), fields: &["max"],
        get: |p| json!(p.max()), set: |p, v| { *p.max_mut() = from("max", v)?; Ok(()) }, ff: Some("slider.maxValue"), dart: None },
    PropSpec { name: "stepSize", label: "Step Size", ty: PropType::Number, optional: true,
        help: "the value moves by this much: Flutter's divisions is (max - min) / stepSize, rounded (at least 1); null or 0 for a continuous slider",
        binding: None, fields: &["form.step"], get: |p| json!(p.form().step), set: |p, v| { p.form_mut().step = from("stepSize", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "activeColor", label: "Active Color", ty: PropType::Color, optional: true, help: "the track before the thumb, and the thumb", binding: Some("color"), fields: &["color"],
        get: |p| color_value(p.color()), set: |p, v| { *p.color_mut() = color_from("activeColor", v)?; Ok(()) }, ff: Some("slider.activeColorValue"), dart: None },
    PropSpec { name: "inactiveColor", label: "Inactive Color", ty: PropType::Color, optional: true, help: "the track after the thumb", binding: Some("inactive_color"), fields: &["form.inactive_color"],
        get: |p| color_value(&p.form().inactive_color), set: |p, v| { p.form_mut().inactive_color = color_from("inactiveColor", v)?; Ok(()) }, ff: Some("slider.inactiveColorValue"), dart: None },
    PropSpec { name: "showValue", label: "Show Value", ty: PropType::Bool, optional: false, help: "Flutter's label: the value above the thumb while it moves, with `decimals` places",
        binding: None, fields: &["form.show_value"], get: |p| json!(p.form().show_value), set: |p, v| { p.form_mut().show_value = from("showValue", v)?; Ok(()) }, ff: Some("slider.showValue"), dart: None },
    PropSpec { name: "roundValue", label: "Round Value", ty: PropType::Bool, optional: false, help: "the page keeps the value rounded to `decimals` places",
        binding: None, fields: &["form.round_value"], get: |p| json!(p.form().round_value), set: |p, v| { p.form_mut().round_value = from("roundValue", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "decimals", label: "Num Decimal Places", ty: PropType::Integer, optional: false, help: "the decimal places of showValue and roundValue (0 to 255)",
        binding: None, fields: &["form.decimals"], get: |p| json!(p.form().decimals), set: |p, v| { p.form_mut().decimals = from("decimals", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "disabled", label: "Disable", ty: PropType::Bool, optional: false, help: "onChanged null: the slider doesn't move", binding: None, fields: &["form.disabled"],
        get: |p| json!(p.form().disabled), set: |p, v| { p.form_mut().disabled = from("disabled", v)?; Ok(()) }, ff: None, dart: None },
    toggle::PLATFORM_TYPE,
];

pub(crate) fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let f = p.form();
    let value = if p.bindings.contains_key("value") { format!("((_values['{}'] as num?)?.toDouble() ?? {})", n.id, g.number(p, "value", p.value())) } else { value::double(g, n) };
    let (min, max) = (g.number(p, "min", p.min()), g.number(p, "max", p.max()));
    let mut c = Call::new(if f.platform_android { "Slider" } else { "Slider.adaptive" }).one_line()
        .arg("min", format!("{min:.1}"))
        .arg("max", format!("{max:.1}"))
        .arg("value", value.clone())
        .arg("activeColor", g.bound_color(p, "color", p.color()))
        .arg("inactiveColor", g.bound_color(p, "inactive_color", &f.inactive_color));
    if let Some(step) = f.step.filter(|s| *s > 0.0) {
        let divisions = if p.bindings.contains_key("min") || p.bindings.contains_key("max") {
            format!("(({max:.1} - {min:.1}) / {step}).round().clamp(1, 1000000).toInt()")
        } else {
            (((p.max() - p.min()) / step).round() as i64).max(1).to_string()
        };
        c = c.arg("divisions", divisions);
    }
    if f.show_value {
        c = c.arg("label", format!("({value}).toStringAsFixed({})", f.decimals));
    }
    let (head, body) = value::on_changed(g, n, "v");
    let condition = if f.disabled { crate::core::bindings::dart_value(g.project, p, "disabled") } else { None };
    let (head, body) = match &condition { Some(cond) => (format!("({cond}) ? null : {head}"), body), None => (head, body) };
    c = if f.disabled && condition.is_none() {
        c.arg("onChanged", "null")
    } else if f.round_value && body.len() == 1 && condition.is_none() {
        c.arg("onChanged", format!("(v) => safeSetState(() {{ _values['{}'] = double.parse(v.toStringAsFixed({})); }})", n.id, f.decimals))
    } else if f.round_value {
        c.arg_callback("onChanged", head, std::iter::once(format!("v = double.parse(v.toStringAsFixed({}));", f.decimals)).chain(body).collect())
    } else {
        c.arg_callback("onChanged", head, body)
    };
    match g.dimension(p, "width", p.width_mode, p.width) {
        Some(w) if p.width_mode == SizeMode::Fixed || p.bindings.contains_key("width") => Call::new("SizedBox").one_line().arg("width", w).child_inline(c),
        _ => c,
    }
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::Slider).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["initialValue"]["default"], json!(5.0));
        assert_eq!(props["initialValue"]["bindable"], json!("value"));
        assert_eq!(props["max"]["default"], json!(10.0));
        assert_eq!(props["stepSize"]["default"], serde_json::Value::Null);
        assert_eq!(props["inactiveColor"]["default"], json!("Alternate"));
        assert_eq!(props["roundValue"]["default"], json!(true));
        assert_eq!(props["platformType"]["default"], json!("android"));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Slider");
        let slider = Node::new(Kind::Slider);
        let id = slider.id;
        p.pages[0].root.children.push(slider);
        let set = json!({ "initialValue": 2.5, "min": -5, "max": 20, "stepSize": 0.5, "activeColor": "#FF5722", "inactiveColor": null, "showValue": true, "roundValue": false,
            "decimals": 1, "platformType": "adaptive" });
        crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.value(), n.props.form().step, n.props.form().decimals), (2.5, Some(0.5), 1));
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = format!("Slider.adaptive(min: -5.0, max: 20.0, value: ((_values['{id}'] as num?)?.toDouble() ?? 2.5), activeColor: Color(0xFFFF5722), inactiveColor: Colors.transparent, divisions: 50, label: (((_values['{id}'] as num?)?.toDouble() ?? 2.5)).toStringAsFixed(1), onChanged: (v) async {{\nsafeSetState(() {{ _values['{id}'] = v; }});\n}}),");
        assert!(code.contains(&expected), "{code}");
        crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "disabled": true }) }).unwrap();
        assert!(crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("onChanged: null)"));
        assert!(crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "decimals": -1 }) }).is_err());
    }

    fn bind(n: &mut Node, key: &str) {
        n.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": "value", "ty": "Double" })).unwrap());
    }

    fn bug_code(nodes: Vec<Node>) -> String {
        let mut p = Project::blank("Bugs");
        p.app_state.push(crate::core::model::Variable::new("value", crate::core::model::VarType::Double, "4"));
        p.pages[0].root.children = nodes;
        crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text
    }

    #[test]
    fn round_value_runs_the_actions() {
        let mut slider = Node::new(Kind::Slider);
        slider.flows.push(crate::core::model::ActionFlow { trigger: crate::core::model::Trigger::OnSelected, actions: vec![crate::core::model::Action::ShowSnackBar { message: "Slid".into(), millis: 4000 }] });
        let id = slider.id;
        let code = bug_code(vec![slider]);
        let changed = &code[code.find("onChanged: ").expect(&code)..];
        assert!(changed.starts_with(&format!("onChanged: (v) async {{\nv = double.parse(v.toStringAsFixed(2));\nsafeSetState(() {{ _values['{id}'] = v; }});\n")), "{code}");
        assert!(changed.contains("Slid"), "{code}");
    }

    #[test]
    fn a_slider_from_a_variable_moves() {
        let mut slider = Node::new(Kind::Slider);
        bind(&mut slider, "value");
        let id = slider.id;
        let code = bug_code(vec![slider]);
        assert!(code.contains(&format!("value: ((_values['{id}'] as num?)?.toDouble() ?? (appValue).toDouble()),")), "{code}");
    }

    #[test]
    fn the_divisions_follow_the_limits_variables() {
        let mut slider = Node::new(Kind::Slider);
        slider.props.form_mut().step = Some(0.5);
        bind(&mut slider, "max");
        let code = bug_code(vec![slider]);
        assert!(code.contains("divisions: (((appValue).toDouble() - 0.0) / 0.5).round().clamp(1, 1000000).toInt(),"), "{code}");
    }
}

#[cfg(test)]
mod parity_tests {
    use crate::core::model::{Kind, Node, Project, SizeMode};
    use serde_json::json;

    #[test]
    fn disable_takes_its_condition() {
        let mut p = Project::blank("Slider");
        p.app_state.push(crate::core::model::Variable::new("locked", crate::core::model::VarType::Boolean, "false"));
        let mut slider = Node::new(Kind::Slider);
        assert_eq!(slider.props.width_mode, SizeMode::Auto);
        slider.props.form_mut().disabled = true;
        let plain = slider.clone();
        slider.props.bindings.insert("disabled".into(), serde_json::from_value(json!({ "source": "AppState", "name": "locked", "ty": "Boolean" })).unwrap());
        p.pages[0].root.children = vec![plain, slider];
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(!code.contains("SizedBox(width"), "{code}");
        assert!(code.contains("onChanged: null)"), "{code}");
        assert!(code.contains("onChanged: (FFAppState().locked) ? null : (v) async {") || code.contains("? null : (v) async {"), "{code}");
    }
}
