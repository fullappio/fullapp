use crate::core::bindings::Source;
use crate::export::codegen::Gen;
use crate::core::dart::Call;
use crate::core::model::{Kind, Node, Trigger};
use serde_json::json;
use super::icon::{ICON_HELP, icon_call};
use super::{PropSpec, PropType, WidgetSpec, color_from, color_value, from};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::ToggleIcon,
    label: "ToggleIcon",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "An icon button switching between onIcon and offIcon (Flutter's IconButton); its On Toggle actions run on each tap. Toggle Value can come from a Boolean variable (binding \"checked\").",
    props: &PROPS,
    rules: toggle_rules,
    icon: super::WidgetIcon::new("material", '\u{e958}'),
    value: Some(super::WidgetValue { ty: crate::core::model::VarType::Boolean, initial: Some(super::checked_value), focus: false }),
    triggers: &[crate::core::model::Trigger::OnToggle],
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
    *p.icon_mut() = "check_box".into();
    *p.color_mut() = ColorRef::theme("Primary");
    *p.icon_size_mut() = 24.0;
    p.form_mut().off_icon = "check_box_outline_blank".into();
    p.form_mut().off_icon_color = ColorRef::theme("Secondary Text");
    *p.checked_mut() = false;
}

static PROPS: [PropSpec; 7] = [
    PropSpec { name: "initialValue", label: "Display Value (in UI Builder)", ty: PropType::Bool, optional: false, help: "Flutter's value: on or off at the start (and in the editor) when Toggle Value has no variable",
        binding: Some("checked"), fields: &["checked"],
        get: |p| json!(p.checked()), set: |p, v| { *p.checked_mut() = from("initialValue", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "onIcon", label: "On Icon Properties › Icon", ty: PropType::Text, optional: false, help: ICON_HELP, binding: Some("icon"), fields: &["icon"],
        get: |p| json!(p.icon()), set: |p, v| { *p.icon_mut() = from("onIcon", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "onIconSize", label: "On Icon Properties › Icon Size", ty: PropType::Number, optional: false, help: "", binding: Some("icon_size"), fields: &["icon_size"],
        get: |p| json!(p.icon_size()), set: |p, v| { *p.icon_size_mut() = from("onIconSize", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "onIconColor", label: "On Icon Properties › Icon Color", ty: PropType::Color, optional: true, help: "", binding: Some("color"), fields: &["color"],
        get: |p| color_value(p.color()), set: |p, v| { *p.color_mut() = color_from("onIconColor", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "offIcon", label: "Off Icon Properties › Icon", ty: PropType::Text, optional: false, help: "as onIcon; empty for the on icon's outlined form (star → star_border)", binding: Some("off_icon"), fields: &["form.off_icon"],
        get: |p| json!(p.form().off_icon), set: |p, v| { p.form_mut().off_icon = from("offIcon", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "offIconSize", label: "Off Icon Properties › Icon Size", ty: PropType::Number, optional: true, help: "null for onIconSize", binding: Some("off_icon_size"), fields: &["form.off_icon_size"],
        get: |p| json!(p.form().off_icon_size), set: |p, v| { p.form_mut().off_icon_size = from("offIconSize", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "offIconColor", label: "Off Icon Properties › Icon Color", ty: PropType::Color, optional: true, help: "", binding: Some("off_icon_color"), fields: &["form.off_icon_color"],
        get: |p| color_value(&p.form().off_icon_color), set: |p, v| { p.form_mut().off_icon_color = color_from("offIconColor", v)?; Ok(()) }, ff: None, dart: None },
];

fn toggle_rules(_: &crate::core::model::Project, n: &Node) -> Vec<(u8, String)> {
    if n.props.bindings.contains_key("checked") { vec![] } else { vec![(2, "ToggleIcon: Toggle Value must be set from a variable".into())] }
}

pub(crate) fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let f = p.form();
    let value = crate::core::bindings::dart_value(g.project, p, "checked").unwrap_or_else(|| format!("(_values['{}'] as bool? ?? {})", n.id, p.checked()));
    let toggled = p.bindings.get("checked")
        .filter(|b| matches!(b.source, Source::AppState | Source::PageState | Source::ComponentState) && b.operation.is_empty())
        .map(|b| if b.source == Source::AppState {
            format!("safeSetState(() => {} = !{value});", crate::export::codegen::app_state_target(&crate::export::codegen::camel(&b.name)))
        } else { format!("safeSetState(() => {value} = !{value});") })
        .unwrap_or_else(|| format!("safeSetState(() {{ _values['{}'] = !(_values['{}'] as bool? ?? {}); }});", n.id, n.id, p.checked()));
    let actions: Vec<crate::core::model::Action> = n.flows.iter().filter(|f| f.trigger == Trigger::OnToggle).flat_map(|f| f.actions.clone()).collect();
    let on_pressed = g.block(ind + 1, |g, at| {
        g.line(at, "onPressed: () async {");
        g.line(at + 1, &toggled);
        g.actions(at + 1, &actions);
        g.line(at, "},");
    });
    let off = if f.off_icon.is_empty() { toggle_off_icon(p.icon()) } else { f.off_icon.clone() };
    let off_icon = Call::new("Icon").one_line()
        .inline(g.bound_icon(p, "off_icon", &off))
        .arg("color", g.bound_color(p, "off_icon_color", &f.off_icon_color))
        .arg("size", format!("{:.1}", g.number(p, "off_icon_size", f.off_icon_size.unwrap_or(p.icon_size()))));
    Call::new("IconButton").arg_block(on_pressed).arg("icon", format!("{value} ? {} : {}", icon_call(g, p).flat(), off_icon.flat()))
        .arg("style", "IconButton.styleFrom(tapTargetSize: MaterialTapTargetSize.shrinkWrap)")
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::ToggleIcon).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["onIcon"]["default"], serde_json::json!("check_box"));
        assert_eq!(props["offIcon"]["default"], serde_json::json!("check_box_outline_blank"));
        assert_eq!(props["offIconSize"]["default"], serde_json::Value::Null);
        assert_eq!(props["initialValue"]["bindable"], serde_json::json!("checked"));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("ToggleIcon");
        let toggle = Node::new(Kind::ToggleIcon);
        let id = toggle.id;
        p.pages[0].root.children.push(toggle);
        let set = serde_json::json!({ "initialValue": true, "onIcon": "favorite", "onIconColor": "#FF5722", "offIcon": "", "offIconSize": 18, "offIconColor": null });
        crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.checked(), n.props.form().off_icon.as_str(), n.props.form().off_icon_size), (true, "", Some(18.0)));
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = format!("IconButton(\n              onPressed: () async {{\n                safeSetState(() {{ _values['{id}'] = !(_values['{id}'] as bool? ?? true); }});\n              }},\n              icon: (_values['{id}'] as bool? ?? true) ? Icon(Icons.favorite, color: Color(0xFFFF5722), size: 24.0) : Icon(Icons.favorite_border, color: Colors.transparent, size: 18.0),\n              style: IconButton.styleFrom(tapTargetSize: MaterialTapTargetSize.shrinkWrap),\n            ),");
        assert!(code.contains(&expected), "{code}");
    }

    #[test]
    fn a_bound_toggle_flips_its_variable() {
        let mut p = Project::blank("Toggle");
        p.app_state.push(crate::core::model::Variable::new("liked", crate::core::model::VarType::Boolean, "false"));
        p.pages[0].state.push(crate::core::model::Variable::new("open", crate::core::model::VarType::Boolean, "false"));
        let bound = |source: &str, name: &str| {
            let mut n = Node::new(Kind::ToggleIcon);
            n.props.bindings.insert("checked".into(), serde_json::from_value(serde_json::json!({ "source": source, "name": name, "ty": "Boolean" })).unwrap());
            n
        };
        p.pages[0].root.children.extend([bound("AppState", "liked"), bound("PageState", "open")]);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("onPressed: () async {\n                safeSetState(() => context.read<AppState>().liked = !liked);\n              },\n              icon: liked ? "), "{code}");
        assert!(code.contains("onPressed: () async {\n                safeSetState(() => open = !open);\n              },\n              icon: open ? "), "{code}");
    }
}

pub fn toggle_off_icon(on: &str) -> String {
    if on.starts_with("fa:") || on.starts_with("custom:") { on.to_string() } else { format!("{on}_border") }
}
