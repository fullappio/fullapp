use crate::export::codegen::{Gen, color, edge};
use crate::core::dart::Call;
use crate::core::model::{ColorRef, Kind, Node, TextAlignment};
use serde_json::json;
use super::icon::ICON_HELP;
use super::text::{BOLD, COLOR, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, LINE_THROUGH, OVERFLOW, SHADOWS, TEXT_ALIGN, THEME_STYLE, UNDERLINE};
use super::{PropSpec, PropType, WidgetSpec, color_from, color_value, from, value};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::CountController,
    label: "CountController",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &["limit", "min", "max", "circular", "gradient", "gradient_to", "spec.gradient_colors", "spec.gradient_stops", "spec.gradient_type",
        "spec.gradient_radius", "spec.gradient_angle", "spec.inc_icon_size"],
    description: "A count with decrement and increment buttons in a box, between optional limits; the page keeps the count and its On Changed actions run on each change. count can come from an Integer variable (binding \"value\").",
    props: &PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e92b}'),
    value: Some(super::WidgetValue { ty: crate::core::model::VarType::Double, initial: Some(super::number_value), focus: false }),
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
    *p.style_mut() = "Title Large".into();
    p.button_mut().font_weight = 600;
    *p.value_mut() = 0.0;
    *p.step_mut() = 1.0;
    *p.min_mut() = 0.0;
    *p.max_mut() = 10.0;
    *p.fill_mut() = ColorRef::theme("Secondary Background");
    *p.radius_mut() = 8.0;
    p.width_mode = SizeMode::Fixed;
    p.width = 120.0;
    p.height_mode = SizeMode::Fixed;
    p.height = 40.0;
}

macro_rules! limit {
    ($name:literal, $label:literal, $key:literal, $field:ident) => {
        PropSpec { name: $name, label: $label, ty: PropType::Number, optional: true, help: "null for none", binding: Some($key), fields: &[concat!("form.", stringify!($field))],
            get: |p| json!(p.form().$field), set: |p, v| { p.form_mut().$field = from($name, v)?; Ok(()) }, ff: None, dart: None }
    };
}

macro_rules! button_icon {
    ($name:literal, $label:literal, $key:literal, $field:ident) => {
        PropSpec { name: $name, label: $label, ty: PropType::Text, optional: false, help: ICON_HELP, binding: Some($key), fields: &[concat!("form.", stringify!($field))],
            get: |p| json!(p.form().$field), set: |p, v| { p.form_mut().$field = from($name, v)?; Ok(()) }, ff: None, dart: None }
    };
}

macro_rules! button_color {
    ($name:literal, $label:literal, $help:literal, $key:literal, $field:ident) => {
        PropSpec { name: $name, label: $label, ty: PropType::Color, optional: true, help: $help, binding: Some($key), fields: &[concat!("form.", stringify!($field))],
            get: |p| color_value(&p.form().$field), set: |p, v| { p.form_mut().$field = color_from($name, v)?; Ok(()) }, ff: None, dart: None }
    };
}

static PROPS: [PropSpec; 30] = [
    PropSpec { name: "count", label: "Initial Count", ty: PropType::Number, optional: false,
        help: "Flutter's count: the count at the start (and in the editor) when it has no variable; the page then keeps it (a whole number)",
        binding: Some("value"), fields: &["value"], get: |p| json!(p.value()), set: |p, v| { *p.value_mut() = from("count", v)?; Ok(()) }, ff: Some("countController.initialCountValue"), dart: None },
    PropSpec { name: "stepSize", label: "Step Size", ty: PropType::Integer, optional: false, help: "a whole number; less than 1 counts by 1", binding: None, fields: &["step"],
        get: |p| value::whole(p.step()), set: |p, v| { *p.step_mut() = from("stepSize", v)?; Ok(()) }, ff: Some("countController.stepSizeValue"), dart: None },
    limit!("minimum", "Minimum", "count_min", count_min).with_ff("countController.minimumValue"),
    limit!("maximum", "Maximum", "count_max", count_max).with_ff("countController.maximumValue"),
    button_icon!("decrementIcon", "Decrement Icon", "decrement_icon", decrement_icon),
    button_icon!("incrementIcon", "Increment Icon", "increment_icon", increment_icon),
    PropSpec { name: "iconSize", label: "Icon Size", ty: PropType::Number, optional: false, help: "both icons' size", binding: Some("control_icon_size"), fields: &["form.control_icon_size"],
        get: |p| json!(p.form().control_icon_size), set: |p, v| { p.form_mut().control_icon_size = from("iconSize", v)?; Ok(()) }, ff: None, dart: None },
    button_color!("decrementColor", "Decrement Icon › Icon Color", "", "decrement_color", decrement_color),
    button_color!("incrementColor", "Increment Icon › Icon Color", "", "increment_color", increment_color),
    button_color!("disabledColor", "Disabled Icon Color", "an icon at its limit", "disabled_icon_color", disabled_icon_color).with_ff("countController.disabledColorValue"),
    PropSpec { help: "Flutter's textStyle: a theme text style; empty for Title Large", ..THEME_STYLE },
    PropSpec { help: "the count's colour", ..COLOR },
    FONT_SIZE,
    FONT_WEIGHT,
    BOLD,
    FONT_FAMILY,
    ITALIC,
    UNDERLINE,
    LINE_THROUGH,
    LETTER_SPACING,
    LINE_HEIGHT,
    PropSpec { help: "the count's alignment (textAlign)", ..TEXT_ALIGN },
    PropSpec { help: "the count's overflow (overflow)", ..OVERFLOW },
    SHADOWS,
    PropSpec { name: "contentPadding", label: "Content Padding", ty: PropType::Object, optional: false, help: "around the count, between the buttons: [start, top, end, bottom]", binding: None,
        fields: &["form.content_padding"], get: |p| json!(p.form().content_padding), set: |p, v| { p.form_mut().content_padding = from("contentPadding", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "fillColor", label: "Fill Color", ty: PropType::Color, optional: true, help: "the box's colour; null for Secondary Background", binding: Some("fill"), fields: &["fill"],
        get: |p| color_value(p.fill()), set: |p, v| { *p.fill_mut() = color_from("fillColor", v)?; Ok(()) }, ff: Some("countController.containerProps.boxDecoration.colorValue"), dart: None },
    PropSpec { name: "borderColor", label: "Border Color", ty: PropType::Color, optional: true, help: "null for none", binding: Some("border_color"), fields: &["border_color"],
        get: |p| color_value(p.border_color()), set: |p, v| { *p.border_color_mut() = color_from("borderColor", v)?; Ok(()) }, ff: Some("countController.containerProps.boxDecoration.borderColorValue"), dart: None },
    PropSpec { name: "borderWidth", label: "Border Width", ty: PropType::Number, optional: false, help: "", binding: None, fields: &["border_width"],
        get: |p| json!(p.border_width()), set: |p, v| { *p.border_width_mut() = from("borderWidth", v)?; Ok(()) }, ff: Some("countController.containerProps.boxDecoration.borderWidthValue"), dart: None },
    PropSpec { name: "borderRadius", label: "Border Radius", ty: PropType::Number, optional: false, help: "every corner", binding: None, fields: &["radius"],
        get: |p| json!(p.radius()), set: |p, v| { *p.radius_mut() = from("borderRadius", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "elevation", label: "Elevation", ty: PropType::Number, optional: false, help: "the box's shadow", binding: Some("elevation"), fields: &["elevation"],
        get: |p| json!(p.elevation()), set: |p, v| { *p.elevation_mut() = from("elevation", v)?; Ok(()) }, ff: Some("countController.containerProps.elevationValue"), dart: None },
];

pub(crate) fn increment_size(p: &crate::core::model::WidgetProps) -> f32 {
    p.spec.get("inc_icon_size").and_then(|v| v.parse().ok()).unwrap_or(p.form().control_icon_size)
}

pub(crate) fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let f = p.form();
    let bound = |key: &str| crate::core::bindings::dart_value(g.project, p, key);
    let count = bound("value").map(|v| format!("({v}).toInt()")).unwrap_or_else(|| format!("(_values['{}'] as int?) ?? {}", n.id, p.value() as i64));
    let (head, body) = value::on_changed(g, n, "c");
    let minimum = bound("count_min").or_else(|| f.count_min.or(p.limit().then_some(p.min())).map(|v| (v as i64).to_string()));
    let maximum = bound("count_max").or_else(|| f.count_max.or(p.limit().then_some(p.max())).map(|v| (v as i64).to_string()));
    let mut counter = Call::new(g.names.count_controller).one_line()
        .arg("count", count)
        .arg_callback("updateCount", head, body)
        .arg("stepSize", (p.step().max(1.0) as i64).to_string());
    if let Some(v) = minimum { counter = counter.arg("minimum", v); }
    if let Some(v) = maximum { counter = counter.arg("maximum", v); }
    let counter = counter
        .arg("decrementIcon", g.bound_icon(p, "decrement_icon", &f.decrement_icon))
        .arg("incrementIcon", g.bound_icon(p, "increment_icon", &f.increment_icon))
        .arg("iconSize", format!("{:.1}", g.number(p, "control_icon_size", f.control_icon_size)))
        .arg_if(p.spec.contains_key("inc_icon_size") || p.bindings.contains_key("inc_icon_size"), "incrementIconSize", || format!("{:.1}", g.number(p, "inc_icon_size", increment_size(p))))
        .arg("decrementColor", g.bound_color(p, "decrement_color", &f.decrement_color))
        .arg("incrementColor", g.bound_color(p, "increment_color", &f.increment_color))
        .arg("disabledColor", g.bound_color(p, "disabled_icon_color", &f.disabled_icon_color))
        .arg("textStyle", g.text_style_code(p, if p.style().is_empty() { "Title Large" } else { p.style() }))
        .arg_if(p.text_align() != TextAlignment::Start, "textAlign", || format!("TextAlign.{}", match p.text_align() { TextAlignment::Center => "center", TextAlignment::End => "end", _ => "justify" }))
        .arg_if(p.text_overflow().is_some(), "overflow", || p.text_overflow().map(|m| m.dart()).unwrap_or_default().to_string())
        .arg("contentPadding", edge(&f.content_padding));
    let fill = if *p.fill() == ColorRef::None { color(&ColorRef::theme("Secondary Background")) } else { g.bound_color(p, "fill", p.fill()) };
    let border = if *p.border_color() == ColorRef::None && !p.bindings.contains_key("border_color") { "Colors.transparent".to_string() } else { g.bound_color(p, "border_color", p.border_color()) };
    let shadow = match crate::core::bindings::dart_value(g.project, p, "elevation") {
        Some(_) => {
            let e = g.number(p, "elevation", p.elevation());
            Some(format!("[BoxShadow(blurRadius: {e} * 2, color: Color(0x33000000), offset: Offset(0, {e}))]"))
        }
        None => (p.elevation() > 0.0).then(|| format!("[BoxShadow(blurRadius: {:.1}, color: Color(0x33000000), offset: Offset(0, {:.1}))]", p.elevation() * 2.0, p.elevation())),
    };
    let decoration = Call::new("BoxDecoration")
        .arg("color", fill)
        .arg_if(p.gradient(), "gradient", || crate::widget::container::gradient_code(g.names, p))
        .arg_if(!p.circular(), "borderRadius", || format!("BorderRadius.circular({:.1})", g.number(p, "radius", p.radius())))
        .arg_if(p.circular(), "shape", || "BoxShape.circle".into())
        .arg("border", format!("Border.all(color: {border}, width: {:.1})", g.number(p, "border_width", p.border_width())))
        .arg_if(shadow.is_some(), "boxShadow", || shadow.clone().unwrap_or_default());
    Call::new("Container")
        .inline(format!("width: {}", g.dimension(p, "width", p.width_mode, p.width).unwrap_or("120.0".into())))
        .inline(format!("height: {}", g.dimension(p, "height", p.height_mode, p.height).unwrap_or("40.0".into())))
        .inline(format!("decoration: {}", decoration.flat()))
        .child_inline(counter)
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::CountController).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["count"]["default"], json!(0.0));
        assert_eq!(props["count"]["bindable"], json!("value"));
        assert_eq!(props["stepSize"]["default"], json!(1));
        assert_eq!(props["minimum"]["default"], serde_json::Value::Null);
        assert_eq!(props["decrementIcon"]["default"], json!("remove_rounded"));
        assert_eq!(props["themeStyle"]["default"], json!("Title Large"));
        assert_eq!(props["fontWeight"]["default"], json!(600));
        assert_eq!(props["fillColor"]["default"], json!("Secondary Background"));
        assert_eq!(props["contentPadding"]["default"], json!([12.0, 0.0, 12.0, 0.0]));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("CountController");
        let counter = Node::new(Kind::CountController);
        let id = counter.id;
        p.pages[0].root.children.push(counter);
        let set = json!({ "count": 3, "stepSize": 2, "minimum": 1, "maximum": 9, "decrementIcon": "arrow_back", "incrementIcon": "arrow_forward", "iconSize": 18, "decrementColor": "#FF5722",
            "incrementColor": "Secondary", "disabledColor": null, "themeStyle": "Title Medium", "fontSize": 18, "contentPadding": [8, 2, 8, 2], "fillColor": null, "borderColor": "Primary",
            "borderWidth": 1.5, "borderRadius": 12, "elevation": 3 });
        crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.step(), n.props.form().count_min, n.props.radius()), (2.0, Some(1.0), 12.0));
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = format!("            Container(width: 120.0, height: 40.0, decoration: BoxDecoration(color: context.appColors.secondaryBackground, borderRadius: BorderRadius.circular(12.0), border: Border.all(color: context.appColors.primary, width: 1.5), boxShadow: [BoxShadow(blurRadius: 6.0, color: Color(0x33000000), offset: Offset(0, 3.0))]), child:\n              FullCountController(count: (_values['{id}'] as int?) ?? 3, updateCount: (c) async {{\nsafeSetState(() {{ _values['{id}'] = c; }});\n}}, stepSize: 2, minimum: 1, maximum: 9, decrementIcon: Icons.arrow_back, incrementIcon: Icons.arrow_forward, iconSize: 18.0, decrementColor: Color(0xFFFF5722), incrementColor: context.appColors.secondary, disabledColor: Colors.transparent, textStyle: context.appTextStyles.titleMedium.override(fontSize: 18.0, fontWeight: FontWeight.w600), contentPadding: EdgeInsetsDirectional.fromSTEB(8.0, 2.0, 8.0, 2.0)),\n            ),\n");
        assert!(code.contains(&expected), "{code}");
        assert!(crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "minimum": "one" }) }).is_err());
    }

    fn bug_code(nodes: Vec<Node>) -> (String, String) {
        let mut p = Project::blank("Bugs");
        p.app_state.push(crate::core::model::Variable::new("value", crate::core::model::VarType::Double, "4"));
        p.app_state.push(crate::core::model::Variable::new("tint", crate::core::model::VarType::Color, "#FF5722"));
        p.pages[0].root.children = nodes;
        (crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text, crate::export::codegen::widgets_file(&p).text)
    }

    #[test]
    fn the_border_color_and_elevation_variables_are_exported() {
        let mut counter = Node::new(Kind::CountController);
        for (key, name, ty) in [("border_color", "tint", "Color"), ("elevation", "value", "Double")] {
            counter.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        }
        let (code, _) = bug_code(vec![counter]);
        assert!(code.contains("border: Border.all(color: tint, width: 0.0), boxShadow: [BoxShadow(blurRadius: (value).toDouble() * 2, color: Color(0x33000000), offset: Offset(0, (value).toDouble()))]"), "{code}");
    }

    #[test]
    fn the_counts_text_align_and_overflow_are_exported() {
        let mut counter = Node::new(Kind::CountController);
        *counter.props.text_align_mut() = crate::core::model::TextAlignment::Center;
        *counter.props.text_overflow_mut() = Some(crate::core::model::TextOverflowMode::Ellipsis);
        let (code, widgets) = bug_code(vec![counter]);
        assert!(code.contains("textAlign: TextAlign.center, overflow: TextOverflow.ellipsis,"), "{code}");
        assert!(widgets.contains("Text('$count', style: widget.textStyle, textAlign: widget.textAlign, overflow: widget.overflow)"), "{widgets}");
    }
}

#[cfg(test)]
mod parity_tests {
    use crate::core::model::{Kind, Node, Project, SizeMode};

    fn page_code(n: Node) -> String {
        let mut p = Project::blank("Counter");
        p.pages[0].root.children = vec![n];
        crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text
    }

    #[test]
    fn each_icon_has_its_size() {
        let mut n = Node::new(Kind::CountController);
        assert_eq!((n.props.width_mode, n.props.width, n.props.height_mode, n.props.height), (SizeMode::Fixed, 120.0, SizeMode::Fixed, 40.0));
        assert_eq!(*n.props.color(), crate::core::model::ColorRef::None);
        let code = page_code(n.clone());
        assert!(code.contains("width: 120.0") && code.contains("height: 40.0") && !code.contains("incrementIconSize"), "{code}");
        n.props.spec.insert("inc_icon_size".into(), "30".into());
        *n.props.circular_mut() = true;
        *n.props.gradient_mut() = true;
        let code = page_code(n);
        for expected in ["iconSize: 24.0, incrementIconSize: 30.0", "shape: BoxShape.circle", "gradient: "] {
            assert!(code.contains(expected), "{expected}\n{code}");
        }
    }
}
