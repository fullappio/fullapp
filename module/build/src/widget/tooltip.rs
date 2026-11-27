use crate::export::codegen::Gen;
use crate::core::dart::Call;
use crate::core::model::{Kind, Node};
use crate::editor::property::widget_specs::{F, R, h, r};
use serde_json::json;
use super::text::{BOLD, COLOR, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, LINE_THROUGH, OVERFLOW, SHADOWS, TEXT_ALIGN, THEME_STYLE, UNDERLINE};
use super::{PropSpec, PropType, SpecValue, WidgetSpec, choice_from, choice_value, from, spec_prop};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Tooltip,
    label: "Tooltip",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: ROWS,
    title: None,
    packages: &["aligned_tooltip"],
    stored: &[],
    description: "A message in a bubble pointing at its one child (aligned_tooltip's AlignedTooltip), shown on tap, long press or by an action; with showOnFocus, while the child has the focus.",
    props: &PROPS,
    rules: |_, n| if n.children.len() == 1 { vec![] } else { vec![(2, "Widget Configuration: Tooltip must have a single child.".into())] },
    icon: super::WidgetIcon::new("material", '\u{e155}'),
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
    *p.text_mut() = "Message...".into();
    *p.style_mut() = "Body Large".into();
}

pub(crate) static ROWS: &[R] = &[
    r("Show Tooltip on Focus", "focus", F::Switch(false)),
    h("Tail Width", "tail_w", F::Num(24.0)), h("Tail Length", "tail_l", F::Num(12.0)),
    h("Background Color", "background", F::Color("Secondary Background")), h("Offset", "offset", F::Num(4.0)),
    h("Border Radius", "radius", F::Num(8.0)), h("Elevation", "elevation", F::Int(4)),
    r("Padding", "padding", F::Pad(4.0, 4.0, 4.0, 4.0)),
    h("Wait Duration (ms)", "wait", F::Int(100)), h("Show Duration (ms)", "show", F::Int(1500)),
    r("Preferred Direction", "direction", F::Choice(&["Below", "Above", "Left", "Right"], "Below")),
    r("Tooltip Type", "type", F::Choice(&["Text", "Component"], "Text")),
];

const TRIGGERS: &[(&str, &str)] = &[("Tap", "tap"), ("Long Press", "longPress"), ("Manual", "manual")];

const DIRECTIONS: &[&str] = &["down", "up"];

static PROPS: [PropSpec; 26] = [
    PropSpec { name: "message", label: "Text", ty: PropType::Text, optional: false, help: "the text in the bubble", binding: Some("text"), fields: &["text"],
        get: |p| json!(p.text()), set: |p, v| { *p.text_mut() = from("message", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { help: "a theme text style; empty for Body Large", ..THEME_STYLE },
    COLOR,
    FONT_SIZE,
    FONT_WEIGHT,
    BOLD,
    FONT_FAMILY,
    ITALIC,
    UNDERLINE,
    LINE_THROUGH,
    LETTER_SPACING,
    LINE_HEIGHT,
    PropSpec { help: "the message's textAlign", ..TEXT_ALIGN },
    PropSpec { help: "the message's overflow", ..OVERFLOW },
    SHADOWS,
    PropSpec { name: "triggerMode", label: "Trigger Mode", ty: PropType::Choice(&["tap", "longPress", "manual"]), optional: false, help: "what shows the bubble (TooltipTriggerMode); manual: an action", binding: None,
        fields: &["form.tooltip_trigger"], get: |p| choice_value(TRIGGERS, &p.form().tooltip_trigger), set: |p, v| { p.form_mut().tooltip_trigger = choice_from("triggerMode", TRIGGERS, v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "preferredDirection", label: "Preferred Direction", ty: PropType::Choice(DIRECTIONS), optional: false, help: "the side the bubble opens on (AxisDirection): down (Below) or up (Above)", binding: None,
        fields: &["form.prefer_above"], get: |p| json!(DIRECTIONS[usize::from(p.form().prefer_above)]),
        set: |p, v| {
            let s: String = from("preferredDirection", v)?;
            p.form_mut().prefer_above = match s.as_str() { "down" => false, "up" => true, _ => return Err(format!("\"preferredDirection\" is one of {}", DIRECTIONS.join(", "))) };
            Ok(())
        }, ff: None, dart: None },
    spec_prop!("showOnFocus", "Show Tooltip on Focus", PropType::Bool, SpecValue::Bool, "focus", None, "the bubble shows while the child has the focus («tooltip_on_focus»); null: false"),
    spec_prop!("tailBaseWidth", "Tail Width", PropType::Number, SpecValue::Number, "tail_w", Some("tail_w"), "null: 24").with_ff("tooltip.tailBaseWidthValue"),
    spec_prop!("tailLength", "Tail Length", PropType::Number, SpecValue::Number, "tail_l", Some("tail_l"), "null: 12").with_ff("tooltip.tailLengthValue"),
    spec_prop!("backgroundColor", "Background Color", PropType::Color, SpecValue::Color, "background", Some("background"), "the bubble's colour; null: Secondary Background; \"\": Unset (Colors.black87)").with_ff("tooltip.backgroundColorValue"),
    spec_prop!("offset", "Offset", PropType::Number, SpecValue::Number, "offset", Some("offset"), "the gap between the child and the tail; null: 4").with_ff("tooltip.offsetValue"),
    spec_prop!("borderRadius", "Border Radius", PropType::Number, SpecValue::Number, "radius", Some("radius"), "the bubble's corners; null: 8").with_ff("tooltip.borderRadiusValue"),
    spec_prop!("tooltipElevation", "Elevation", PropType::Number, SpecValue::Number, "elevation", Some("elevation"), "the bubble's elevation (AlignedTooltip's elevation); null: 4").with_ff("tooltip.elevationValue"),
    spec_prop!("waitDuration", "Wait Duration (ms)", PropType::Number, SpecValue::Number, "wait", Some("wait"), "ms before the bubble shows; null: 100").with_ff("tooltip.waitDurationValue"),
    spec_prop!("showDuration", "Show Duration (ms)", PropType::Number, SpecValue::Number, "show", Some("show"), "ms the bubble stays; null: 1500").with_ff("tooltip.showDurationValue"),
];

pub fn direction(p: &crate::core::model::WidgetProps) -> &'static str {
    match p.spec.get("direction").map(String::as_str) {
        Some("Left") => "Left",
        Some("Right") => "Right",
        Some("Above") => "Above",
        Some("Below") => "Below",
        _ => if p.form().prefer_above { "Above" } else { "Below" },
    }
}

pub(crate) fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let on_focus = ws::on(p, k, "focus");
    let trigger = match p.form().tooltip_trigger.as_str() { "Long Press" => "longPress", "Manual" => "manual", _ => "tap" };
    let pad = ws::pad(p, k, "padding");
    let pad = if pad.iter().all(|v| *v == pad[0]) { format!("const EdgeInsets.all({:.1})", pad[0]) } else { crate::export::codegen::edge(&pad) };
    let content = format!("Padding(padding: {pad}, child: Text({}, style: {}{}))", g.bound_text(p, "text", p.text()),
        g.text_style_code(p, if p.style().is_empty() { "Body Large" } else { p.style() }), super::text::align_overflow_tail(p));
    let c = Call::new("AlignedTooltip")
        .arg_if(on_focus, "controller", || "tooltipController".into())
        .arg("content", content)
        .arg("triggerMode", format!("TooltipTriggerMode.{trigger}"))
        .arg("preferredDirection", format!("AxisDirection.{}", match direction(p) { "Above" => "up", "Left" => "left", "Right" => "right", _ => "down" }))
        .arg("backgroundColor", g.spec_color(p, k, "background").unwrap_or_else(|| "Colors.black87".into()))
        .arg("elevation", format!("{:.1}", g.number(p, "elevation", ws::num(p, k, "elevation"))))
        .arg("borderRadius", format!("BorderRadius.circular({:.1})", g.number(p, "radius", ws::num(p, k, "radius"))))
        .arg("offset", format!("{:.1}", g.number(p, "offset", ws::num(p, k, "offset"))))
        .arg("tailBaseWidth", format!("{:.1}", g.number(p, "tail_w", ws::num(p, k, "tail_w"))))
        .arg("tailLength", format!("{:.1}", g.number(p, "tail_l", ws::num(p, k, "tail_l"))))
        .arg("waitDuration", duration(g, p, k, "wait", 100.0))
        .arg("showDuration", duration(g, p, k, "show", 1500.0));
    let c = match g.child_block(n, ind) {
        Some(child) => c.children(child),
        None => c.arg("child", "const SizedBox()"),
    };
    if on_focus { Call::new(g.names.tooltip_on_focus).inline("builder: (tooltipController) =>").open().child_same(c) } else { c }
}

fn duration(g: &Gen, p: &crate::core::model::WidgetProps, k: Kind, key: &str, default: f32) -> String {
    use crate::editor::property::widget_specs as ws;
    match crate::core::bindings::dart_value(g.project, p, key) {
        Some(v) => format!("Duration(milliseconds: ({v}).toInt())"),
        None => format!("const Duration(milliseconds: {})", ws::opt(p, k, key).unwrap_or(default) as i64),
    }
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::Tooltip).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["message"]["default"], &props["message"]["bindable"]), (&json!("Message..."), &json!("text")));
        assert_eq!(props["themeStyle"]["default"], json!("Body Large"));
        assert_eq!((&props["triggerMode"]["default"], &props["preferredDirection"]["default"]), (&json!("tap"), &json!("down")));
        assert_eq!((&props["tooltipElevation"]["default"], &props["tooltipElevation"]["bindable"]), (&Value::Null, &json!("elevation")));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Tooltip");
        let mut tooltip = Node::new(Kind::Tooltip);
        let mut text = Node::new(Kind::Text);
        *text.props.text_mut() = "Hover".into();
        tooltip.children.push(text);
        let id = tooltip.id;
        p.pages[0].root.children.push(tooltip);
        let set = |p: &mut Project, props: Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "message": "Help", "fontSize": 12, "triggerMode": "longPress", "preferredDirection": "up", "showOnFocus": true, "tailBaseWidth": 30,
            "backgroundColor": "#123456", "tooltipElevation": 2, "waitDuration": 200, "showDuration": 3000 })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = "            FullTooltipOnFocus(builder: (tooltipController) =>
            AlignedTooltip(
              controller: tooltipController,
              content: Padding(padding: const EdgeInsets.all(4.0), child: Text('Help', style: context.appTextStyles.bodyLarge.override(fontSize: 12.0))),
              triggerMode: TooltipTriggerMode.longPress,
              preferredDirection: AxisDirection.up,
              backgroundColor: Color(0xFF123456),
              elevation: 2.0,
              borderRadius: BorderRadius.circular(8.0),
              offset: 4.0,
              tailBaseWidth: 30.0,
              tailLength: 12.0,
              waitDuration: const Duration(milliseconds: 200),
              showDuration: const Duration(milliseconds: 3000),
              child:
                Text('Hover',
";
        assert!(code.contains(expected), "{code}");
        let stored = &p.pages[0].root.find(id).unwrap().props;
        assert_eq!((stored.form().tooltip_trigger.as_str(), stored.form().prefer_above, stored.spec.get("background").map(String::as_str)), ("Long Press", true, Some("#123456ff")));
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["message"], &view["props"]["triggerMode"], &view["props"]["backgroundColor"]), (&json!("Help"), &json!("longPress"), &json!("#123456")));
        assert!(!view["props"].as_object().unwrap().contains_key("spec") && !view["props"].as_object().unwrap().contains_key("form"), "{view}");
        set(&mut p, json!({ "showOnFocus": null, "triggerMode": "Manual" })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(!code.contains("FullTooltipOnFocus(") && code.contains("triggerMode: TooltipTriggerMode.manual,\n"), "{code}");
        let e = set(&mut p, json!({ "preferredDirection": "left" })).unwrap_err();
        assert!(e.contains("\"preferredDirection\" is one of down, up"), "{e}");
    }

    #[test]
    fn the_durations_from_variables_are_exported() {
        let mut p = Project::blank("Tooltip");
        p.app_state.push(crate::core::model::Variable::new("value", crate::core::model::VarType::Double, "250"));
        p.app_state.push(crate::core::model::Variable::new("count", crate::core::model::VarType::Integer, "2000"));
        let mut tooltip = Node::new(Kind::Tooltip);
        tooltip.props.spec.insert("wait".into(), "300".into());
        for (key, name, ty) in [("wait", "value", "Double"), ("show", "count", "Integer")] {
            tooltip.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        }
        p.pages[0].root.children.push(tooltip);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("  waitDuration: Duration(milliseconds: (value).toInt()),\n"), "{code}");
        assert!(code.contains("  showDuration: Duration(milliseconds: (count).toInt()),\n"), "{code}");
    }
}
