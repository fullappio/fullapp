use crate::export::codegen::{Gen, color};
use crate::core::dart::Call;
use crate::core::model::{ColorRef, Kind, Node, Trigger};
use serde_json::json;
use super::icon::{ICON_HELP, icon_call};
use super::{PropSpec, PropType, WidgetSpec, color_from, color_value, from, set_width_value, width_value};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::IconButton,
    label: "IconButton",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "A round-cornered button showing an icon, exported as Flutter's Material › InkWell › icon («icon_button» when it keeps a hover fill or a loading spinner); its On Tap actions run on onPressed.",
    props: &PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("legacy-widget-icons", '\u{e80a}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[("fillColor", "null"), ("iconColor", "\"Primary Text\"")],
};

fn new_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    *p.icon_mut() = "arrow_back".into();
    *p.fill_mut() = ColorRef::theme("Primary");
    *p.color_mut() = ColorRef::theme("Info");
    *p.radius_mut() = 8.0;
    p.width = 40.0;
    *p.icon_size_mut() = 24.0;
}

macro_rules! button_color {
    ($name:literal, $label:literal, $help:literal, $field:ident) => {
        PropSpec { name: $name, label: $label, ty: PropType::Color, optional: true, help: $help, binding: None, fields: &[concat!("button.", stringify!($field))],
            get: |p| color_value(&p.button().$field), set: |p, v| { p.button_mut().$field = color_from($name, v)?; Ok(()) }, ff: None, dart: None }
    };
}

static PROPS: [PropSpec; 16] = [
    PropSpec { name: "icon", label: "Icon", ty: PropType::Text, optional: false, help: ICON_HELP, binding: Some("icon"), fields: &["icon"],
        get: |p| json!(p.icon()), set: |p, v| { *p.icon_mut() = from("icon", v)?; Ok(()) }, ff: Some("iconButton.iconValue.inputValue.iconDataValue.inputValue"), dart: None },
    PropSpec { name: "iconSize", label: "Icon Size", ty: PropType::Number, optional: false, help: "", binding: Some("icon_size"), fields: &["icon_size"],
        get: |p| json!(p.icon_size()), set: |p, v| { *p.icon_size_mut() = from("iconSize", v)?; Ok(()) }, ff: Some("iconButton.iconValue.inputValue.sizeValue"), dart: None },
    PropSpec { name: "iconColor", label: "Icon Color", ty: PropType::Color, optional: true, help: "the icon's colour", binding: Some("color"), fields: &["color"],
        get: |p| color_value(p.color()), set: |p, v| { *p.color_mut() = color_from("iconColor", v)?; Ok(()) }, ff: Some("iconButton.iconValue.inputValue.colorValue"), dart: Some("color|foregroundColor") },
    PropSpec { name: "buttonSize", label: "Button Size", ty: PropType::Number, optional: false, help: "its width and height, a number or \"<n>%\" of the screen's width",
        binding: Some("width"), fields: &["width", "spec.width_unit"], get: width_value, set: |p, v| set_width_value(p, "buttonSize", v), ff: Some("iconButton.buttonSize.pixelsValue"), dart: None },
    PropSpec { name: "fillColor", label: "Fill Color", ty: PropType::Color, optional: true, help: "", binding: Some("fill"), fields: &["fill"],
        get: |p| color_value(p.fill()), set: |p, v| { *p.fill_mut() = color_from("fillColor", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "borderColor", label: "Border Color", ty: PropType::Color, optional: true, help: "null for no border", binding: Some("border_color"), fields: &["border_color"],
        get: |p| color_value(p.border_color()), set: |p, v| { *p.border_color_mut() = color_from("borderColor", v)?; Ok(()) }, ff: Some("iconButton.borderColorValue"), dart: None },
    PropSpec { name: "borderWidth", label: "Border Width", ty: PropType::Number, optional: false, help: "0 for no border", binding: Some("border_width"), fields: &["border_width"],
        get: |p| json!(p.border_width()), set: |p, v| { *p.border_width_mut() = from("borderWidth", v)?; Ok(()) }, ff: Some("iconButton.borderWidthValue"), dart: None },
    PropSpec { name: "borderRadius", label: "Border Radius", ty: PropType::Number, optional: false, help: "", binding: Some("radius"), fields: &["radius"],
        get: |p| json!(p.radius()), set: |p, v| { *p.radius_mut() = from("borderRadius", v)?; Ok(()) }, ff: Some("iconButton.borderRadiusValue"), dart: None },
    PropSpec { name: "showLoadingIndicator", label: "Show Loading Indicator", ty: PropType::Bool, optional: false, help: "a spinner while the actions run", binding: Some("show_loading"), fields: &["form.loading"],
        get: |p| json!(p.form().loading), set: |p, v| { p.form_mut().loading = from("showLoadingIndicator", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "disabled", label: "Disable", ty: PropType::Bool, optional: false, help: "the button doesn't react, in its disabled colours", binding: None, fields: &["button.disable_options"],
        get: |p| json!(p.button().disable_options), set: |p, v| { p.button_mut().disable_options = from("disabled", v)?; Ok(()) }, ff: None, dart: None },
    button_color!("disabledColor", "Disabled Color", "with disabled", disabled_color),
    button_color!("disabledIconColor", "Disabled Icon Color", "with disabled", disabled_text_color),
    PropSpec { name: "hoverStyle", label: "Button Hover Style", ty: PropType::Bool, optional: false, help: "use hoverColor and hoverIconColor under the pointer", binding: None, fields: &["button.hover_style"],
        get: |p| json!(p.button().hover_style), set: |p, v| { p.button_mut().hover_style = from("hoverStyle", v)?; Ok(()) }, ff: None, dart: None },
    button_color!("hoverColor", "Hover Color", "with hoverStyle", hover_color),
    button_color!("hoverBorderColor", "Hover Border Color", "with hoverStyle: the border's colour under the pointer", hover_border_color),
    button_color!("hoverIconColor", "Hover Icon Color", "with hoverStyle", hover_text_color),
];

pub(crate) fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let b = p.button();
    let acts: Vec<crate::core::model::Action> = n.flows.iter().filter(|f| f.trigger == Trigger::OnTap).flat_map(|f| f.actions.clone()).collect();
    if let Some(c) = standard_code(g, n, ind, &acts) { return c; }
    let mut c = Call::new(g.names.icon_button)
        .arg_if(*p.border_color() != ColorRef::None || p.bindings.contains_key("border_color"), "borderColor", || g.bound_color(p, "border_color", p.border_color()))
        .arg_if(p.border_width() > 0.0 || p.bindings.contains_key("border_width"), "borderWidth", || format!("{:.1}", g.number(p, "border_width", p.border_width())))
        .arg_if(b.disable_options && b.disabled_color != ColorRef::None, "disabledColor", || color(&b.disabled_color))
        .arg_if(b.disable_options && b.disabled_text_color != ColorRef::None, "disabledIconColor", || color(&b.disabled_text_color))
        .arg_if(b.hover_style && b.hover_color != ColorRef::None, "hoverColor", || color(&b.hover_color))
        .arg_if(b.hover_style && b.hover_text_color != ColorRef::None, "hoverIconColor", || color(&b.hover_text_color));
    match crate::core::bindings::dart_value(g.project, p, "show_loading") {
        Some(v) => c = c.arg("showLoadingIndicator", v),
        None if p.form().loading => c = c.arg("showLoadingIndicator", "true"),
        None => {}
    }
    c = c.arg_if(b.disable_options, "disabled", || "true".into())
        .arg("borderRadius", format!("{:.1}", g.number(p, "radius", p.radius())))
        .arg("buttonSize", g.dimension(p, "width", crate::core::model::SizeMode::Fixed, p.width).unwrap_or_default())
        .arg("fillColor", g.bound_color(p, "fill", p.fill()))
        .arg("icon", icon_call(g, p).flat());
    let on_pressed = g.block(ind + 1, |g, at| {
        g.line(at, "onPressed: () async {");
        g.actions(at + 1, &acts);
        g.line(at, "},");
    });
    c.arg_block(on_pressed)
}

fn standard_code(g: &mut Gen, n: &Node, ind: usize, acts: &[crate::core::model::Action]) -> Option<Call> {
    let p = &n.props;
    let b = p.button();
    if (b.hover_style && b.hover_color != ColorRef::None) || p.bindings.contains_key("fill") || p.bindings.contains_key("show_loading") { return None; }
    let on_tap = g.block(ind + 2, |g, at| {
        g.line(at, "onTap: () async {");
        g.actions(at + 1, acts);
        g.line(at, "},");
    });
    if p.form().loading && on_tap.iter().any(|(_, line)| line.contains("await ")) { return None; }
    let fill = if b.disable_options && b.disabled_color != ColorRef::None { color(&b.disabled_color) } else { g.bound_color(p, "fill", p.fill()) };
    let radius = format!("BorderRadius.circular({:.1})", g.number(p, "radius", p.radius()));
    let shape = if *p.border_color() != ColorRef::None || p.bindings.contains_key("border_color") {
        let width = if p.border_width() > 0.0 || p.bindings.contains_key("border_width") { format!("{:.1}", g.number(p, "border_width", p.border_width())) } else { "1.0".into() };
        format!("RoundedRectangleBorder(borderRadius: {radius}, side: BorderSide(color: {}, width: {width}))", g.bound_color(p, "border_color", p.border_color()))
    } else {
        format!("RoundedRectangleBorder(borderRadius: {radius})")
    };
    let size = g.dimension(p, "width", crate::core::model::SizeMode::Fixed, p.width).unwrap_or_default();
    let mut ink = Call::new("InkWell");
    ink = if b.disable_options { ink.arg("onTap", "null") } else { ink.arg_block(on_tap) };
    let ink = ink.arg("child", format!("SizedBox(width: {size}, height: {size}, child: Center(child: {}))", icon_call(g, p).flat()));
    Some(Call::new("Material").arg("color", fill).arg("shape", shape).arg("clipBehavior", "Clip.antiAlias").arg_call("child", ink))
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::IconButton).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["buttonSize"]["default"], serde_json::json!(40.0));
        assert_eq!(props["iconColor"]["default"], serde_json::json!("Info"));
        assert_eq!(props["fillColor"]["bindable"], serde_json::json!("fill"));
        assert_eq!(props["hoverColor"]["nullable"], serde_json::json!(true));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("IconButton");
        let button = Node::new(Kind::IconButton).on_tap(crate::core::model::Action::NavigateBack);
        let id = button.id;
        p.pages[0].root.children.push(button);
        let set = serde_json::json!({ "icon": "star", "iconSize": 20, "iconColor": "Primary Text", "buttonSize": "25%", "borderColor": "#112233", "borderWidth": 1.5,
            "disabled": true, "disabledColor": "Alternate", "hoverStyle": true, "hoverIconColor": "#445566", "showLoadingIndicator": true });
        crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.width, n.props.spec.get("width_unit").map(String::as_str), n.props.button().disable_options), (25.0, Some("%"), true));
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = "Material(\n              color: context.appColors.alternate,\n              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0), side: BorderSide(color: Color(0xFF112233), width: 1.5)),\n              clipBehavior: Clip.antiAlias,\n              child: InkWell(\n                onTap: null,\n                child: SizedBox(width: MediaQuery.sizeOf(context).width * 0.25, height: MediaQuery.sizeOf(context).width * 0.25, child: Center(child: Icon(Icons.star, color: context.appColors.primaryText, size: 20.0))),\n              ),\n            ),";
        assert!(code.contains(expected), "{code}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!(view["props"]["buttonSize"], serde_json::json!("25%"));
        crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: serde_json::json!({ "buttonSize": 44 }) }).unwrap();
        assert!(!p.pages[0].root.find(id).unwrap().props.spec.contains_key("width_unit"));
    }

    #[test]
    fn percent_size_and_bound_border_are_exported() {
        let mut p = Project::blank("IconButton");
        p.app_state.push(crate::core::model::Variable::new("tint", crate::core::model::VarType::Color, "#FF0000"));
        p.app_state.push(crate::core::model::Variable::new("w", crate::core::model::VarType::Double, "2"));
        let mut button = Node::new(Kind::IconButton);
        button.props.width = 20.0;
        button.props.spec.insert("width_unit".into(), "%".into());
        *button.props.border_color_mut() = crate::core::model::ColorRef::None;
        *button.props.border_width_mut() = 0.0;
        for (key, name, ty) in [("border_color", "tint", "Color"), ("border_width", "w", "Double")] {
            button.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        }
        p.pages[0].root.children.push(button);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("SizedBox(width: MediaQuery.sizeOf(context).width * 0.20, height: MediaQuery.sizeOf(context).width * 0.20,"), "{code}");
        assert!(code.contains("side: BorderSide(color: tint, width: (w).toDouble())"), "{code}");
    }
}
