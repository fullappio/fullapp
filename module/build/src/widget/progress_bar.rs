use crate::export::codegen::Gen;
use crate::core::dart::Call;
use crate::core::model::{Kind, Node};
use serde_json::{Value, json};
use super::text::{BOLD, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, LINE_THROUGH, OVERFLOW, SHADOWS, TEXT, TEXT_ALIGN, THEME_STYLE, UNDERLINE};
use super::{PropSpec, PropType, SpecValue, WidgetSpec, color_from, color_value, from, spec_prop};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::ProgressBar,
    label: "ProgressBar",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: &[],
    title: None,
    packages: &["percent_indicator"],
    stored: &["spec.end_radius"],
    description: "A progress bar (percent_indicator): circular (CircularPercentIndicator, its diameter) or linear (LinearPercentIndicator, the widget's width), a percent from 0 to 1, an optional text in the middle styled from a theme text style (Headline Small unless set).",
    props: &PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e93b}'),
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
    *p.circular_mut() = true;
    *p.text_mut() = "50%".into();
    *p.style_mut() = "Headline Small".into();
    p.button_mut().font_weight = 0;
    *p.value_mut() = 0.5;
    *p.fill_mut() = ColorRef::theme("Accent 4");
    *p.color_mut() = ColorRef::theme("Primary");
    p.width_mode = SizeMode::Fill;
    p.height = 12.0;
}

static PROPS: [PropSpec; 23] = [
    PropSpec { name: "percent", label: "Progress Value", ty: PropType::Number, optional: false, help: "the progress, from 0 to 1", binding: Some("value"), fields: &["value"],
        get: |p| json!(p.value()), set: |p, v| { *p.value_mut() = from("percent", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "circular", label: "Progress Bar Shape", ty: PropType::Bool, optional: false, help: "Circular (CircularPercentIndicator); false: Linear (LinearPercentIndicator)", binding: None, fields: &["circular"],
        get: |p| json!(p.circular()), set: |p, v| { *p.circular_mut() = from("circular", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "diameter", label: "Diameter", ty: PropType::Number, optional: false, help: "a circular bar's diameter (twice Flutter's radius), a number or \"<n>%\" of the screen width", binding: Some("diameter"),
        fields: &["form.diameter", "spec.diameter_unit"], get: diameter_value, set: set_diameter, ff: None, dart: None },
    PropSpec { name: "lineWidth", label: "Thickness", ty: PropType::Number, optional: false, help: "the bar's thickness (a linear bar's lineHeight, and twice its corner radius)", binding: Some("height"), fields: &["height"],
        get: |p| json!(p.height), set: |p, v| { p.height = from("lineWidth", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "startAngle", label: "Start Angle (degree)", ty: PropType::Number, optional: true, help: "a circular bar's start, in degrees; null for the top", binding: Some("start_angle"), fields: &["form.start_angle"],
        get: |p| json!(p.form().start_angle), set: |p, v| { p.form_mut().start_angle = from("startAngle", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "animation", label: "Animate Progress", ty: PropType::Bool, optional: false, help: "animate changes of the progress (from the last percent)", binding: Some("animate"), fields: &["form.animate"],
        get: |p| json!(p.form().animate), set: |p, v| { p.form_mut().animate = from("animation", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "progressColor", label: "Progress Color", ty: PropType::Color, optional: true, help: "the progress' colour", binding: Some("color"),
        fields: &["color"], get: |p| color_value(p.color()), set: |p, v| { *p.color_mut() = color_from("progressColor", v)?; Ok(()) }, ff: Some("progressBar.progressColorValue"), dart: None },
    PropSpec { name: "backgroundColor", label: "Background Color", ty: PropType::Color, optional: true, help: "the track's colour", binding: Some("fill"), fields: &["fill"],
        get: |p| color_value(p.fill()), set: |p, v| { *p.fill_mut() = color_from("backgroundColor", v)?; Ok(()) }, ff: Some("progressBar.backgroundColorValue"), dart: None },
    PropSpec { help: "the text in the middle (center); empty for none", ..TEXT },
    PropSpec { help: "a theme text style; empty for Headline Small", ..THEME_STYLE },
    spec_prop!("textColor", "Text Color", PropType::Color, SpecValue::Color, "text_color", Some("text_color"), "the centre text's colour; null or \"\": its theme style's"),
    FONT_SIZE,
    FONT_WEIGHT,
    BOLD,
    FONT_FAMILY,
    ITALIC,
    UNDERLINE,
    LINE_THROUGH,
    LETTER_SPACING,
    LINE_HEIGHT,
    PropSpec { help: "the centre Text's textAlign", ..TEXT_ALIGN },
    PropSpec { help: "the centre Text's overflow", ..OVERFLOW },
    SHADOWS,
];

fn diameter_value(p: &crate::core::model::WidgetProps) -> Value {
    if p.spec.get("diameter_unit").is_some_and(|u| u == "%") { json!(format!("{}%", p.form().diameter)) } else { json!(p.form().diameter) }
}

fn set_diameter(p: &mut crate::core::model::WidgetProps, v: Value) -> Result<(), String> {
    let (value, percent) = match &v {
        Value::String(s) if s.ends_with('%') => (s.trim_end_matches('%').trim().parse::<f32>().map_err(|_| format!("\"diameter\" can't be {v}"))?, true),
        _ => (from("diameter", v)?, false),
    };
    p.form_mut().diameter = value;
    if percent { p.spec.insert("diameter_unit".into(), "%".into()); } else { p.spec.remove("diameter_unit"); }
    Ok(())
}

pub(crate) fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let f = p.form();
    let mut text_props = p.clone();
    *text_props.color_mut() = crate::editor::property::widget_specs::decode_color(p.spec.get("text_color").map(String::as_str).unwrap_or(""));
    text_props.bindings.remove("color");
    if let Some(b) = p.bindings.get("text_color") { text_props.bindings.insert("color".into(), b.clone()); }
    let center = (!p.text().is_empty() || p.bindings.contains_key("text"))
        .then(|| format!("Text({}, style: {}{})", g.bound_text(p, "text", p.text()), g.text_style_code(&text_props, if p.style().is_empty() { "Headline Small" } else { p.style() }),
            super::text::align_overflow_tail(p)));
    let animate = crate::core::bindings::dart_value(g.project, p, "animate").unwrap_or_else(|| f.animate.to_string());
    let from_last = f.animate || p.bindings.contains_key("animate");
    let c = if p.circular() {
        let radius = if let Some(d) = crate::core::bindings::dart_value(g.project, p, "diameter") { format!("({d}) / 2") }
            else if p.spec.get("diameter_unit").is_some_and(|u| u == "%") { format!("MediaQuery.sizeOf(context).width * {:.4}", f.diameter / 200.0) } else { format!("{:.1}", f.diameter / 2.0) };
        let angle = crate::core::bindings::dart_value(g.project, p, "start_angle").or_else(|| f.start_angle.map(|a| format!("{a:.1}")));
        Call::new("CircularPercentIndicator").one_line()
            .arg("percent", format!("{:.2}", g.number(p, "value", p.value())))
            .arg("radius", radius)
            .arg("lineWidth", format!("{:.1}", g.number(p, "height", p.height)))
            .arg("animation", animate)
            .arg_if(from_last, "animateFromLastPercent", || "true".into())
            .arg_if(angle.is_some(), "startAngle", || angle.clone().unwrap_or_default())
    } else {
        let width = if let Some(d) = crate::core::bindings::dart_value(g.project, p, "diameter") { format!("({d}).toDouble()") }
            else if p.spec.get("diameter_unit").is_some_and(|u| u == "%") { format!("MediaQuery.sizeOf(context).width * {:.4}", f.diameter / 100.0) } else { format!("{:.1}", f.diameter) };
        Call::new("LinearPercentIndicator").one_line()
            .arg("percent", format!("{:.2}", g.number(p, "value", p.value())))
            .arg("width", width)
            .arg("lineHeight", format!("{:.1}", g.number(p, "height", p.height)))
            .arg("animation", animate)
            .arg_if(from_last, "animateFromLastPercent", || "true".into())
    };
    let c = c.arg_if(center.is_some(), "center", || center.clone().unwrap_or_default())
        .arg("progressColor", g.bound_color(p, "color", p.color()))
        .arg("backgroundColor", g.bound_color(p, "fill", p.fill()));
    let end = crate::core::bindings::dart_value(g.project, p, "end_radius").map(|v| format!("({v}).toDouble()"))
        .or_else(|| p.spec.get("end_radius").and_then(|v| v.trim().parse::<f32>().ok()).map(|v| format!("{v:.1}")));
    let radius = end.unwrap_or_else(|| crate::core::bindings::dart_value(g.project, p, "height").map_or_else(|| format!("{:.1}", p.height / 2.0), |v| format!("({v}).toDouble() / 2")));
    if p.circular() { c } else { c.arg("barRadius", format!("Radius.circular({radius})")).arg("padding", "EdgeInsets.zero") }
}

#[cfg(test)]
mod tests {
    use crate::core::model::{ColorRef, Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::ProgressBar).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["percent"]["default"], &props["percent"]["bindable"]), (&json!(0.5), &json!("value")));
        assert_eq!((&props["diameter"]["default"], &props["lineWidth"]["default"]), (&json!(120.0), &json!(12.0)));
        assert_eq!((&props["progressColor"]["default"], &props["backgroundColor"]["default"]), (&json!("Primary"), &json!("Accent 4")));
        assert_eq!((&props["text"]["default"], &props["themeStyle"]["default"]), (&json!("50%"), &json!("Headline Small")));
        assert_eq!(props["startAngle"]["default"], Value::Null);
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Progress");
        let bar = Node::new(Kind::ProgressBar);
        let id = bar.id;
        p.pages[0].root.children.push(bar);
        let set = |p: &mut Project, props: Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "percent": 0.25, "diameter": "40%", "lineWidth": 8, "startAngle": 90, "animation": false, "progressColor": "#123456", "backgroundColor": "Secondary", "text": "25%", "fontSize": 18 })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("CircularPercentIndicator(percent: 0.25, radius: MediaQuery.sizeOf(context).width * 0.2000, lineWidth: 8.0, animation: false, startAngle: 90.0, center: Text('25%', style: context.appTextStyles.headlineSmall.override(fontSize: 18.0)), progressColor: Color(0xFF123456), backgroundColor: context.appColors.secondary),\n"), "{code}");
        let stored = &p.pages[0].root.find(id).unwrap().props;
        assert_eq!((stored.form().diameter, stored.spec.get("diameter_unit").map(String::as_str), stored.height, stored.color()), (40.0, Some("%"), 8.0, &ColorRef::Custom([0x12, 0x34, 0x56, 0xFF])));
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["diameter"], &view["props"]["startAngle"], &view["props"]["progressColor"]), (&json!("40%"), &json!(90.0), &json!("#123456")));
        assert!(!view["props"].as_object().unwrap().contains_key("form") && !view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "circular": false, "text": "", "animation": true })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("LinearPercentIndicator(percent: 0.25, width: MediaQuery.sizeOf(context).width * 0.4000, lineHeight: 8.0, animation: true, animateFromLastPercent: true, progressColor: Color(0xFF123456), backgroundColor: context.appColors.secondary, barRadius: Radius.circular(4.0), padding: EdgeInsets.zero),\n"), "{code}");
        let e = set(&mut p, json!({ "diameter": "big%" })).unwrap_err();
        assert!(e.contains("\"diameter\" can't be \"big%\""), "{e}");
    }

    #[test]
    fn the_text_has_its_own_colour_and_alignment() {
        fn bind(n: &mut Node, key: &str, name: &str, ty: &str) {
            n.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        }
        let mut p = Project::blank("Bugs");
        p.app_state.push(crate::core::model::Variable::new("value", crate::core::model::VarType::Double, "4"));
        p.app_state.push(crate::core::model::Variable::new("tint", crate::core::model::VarType::Color, "#FF5722"));
        let mut bar = Node::new(Kind::ProgressBar);
        *bar.props.color_mut() = ColorRef::theme("Secondary");
        bar.props.spec.insert("text_color".into(), "Tertiary".into());
        *bar.props.text_align_mut() = crate::core::model::TextAlignment::Center;
        *bar.props.text_overflow_mut() = Some(crate::core::model::TextOverflowMode::Ellipsis);
        let mut bound = Node::new(Kind::ProgressBar);
        *bound.props.circular_mut() = false;
        bind(&mut bound, "text_color", "tint", "Color");
        bind(&mut bound, "height", "value", "Double");
        p.pages[0].root.children = vec![bar, bound];
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("center: Text('50%', style: context.appTextStyles.headlineSmall.override(color: context.appColors.tertiary), textAlign: TextAlign.center, overflow: TextOverflow.ellipsis), progressColor: context.appColors.secondary,"), "{code}");
        assert!(code.contains("center: Text('50%', style: context.appTextStyles.headlineSmall.override(color: tint)), progressColor: context.appColors.primary,"), "{code}");
        assert!(code.contains("barRadius: Radius.circular((value).toDouble() / 2), padding: EdgeInsets.zero),"), "{code}");
    }
}
