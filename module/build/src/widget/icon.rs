use crate::export::codegen::Gen;
use crate::core::dart::Call;
use crate::core::model::{Kind, Node, WidgetProps};
use serde_json::json;
use super::{PropSpec, PropType, WidgetSpec, color_from, color_value, from};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Icon,
    label: "Icon",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "An icon of the Material set, Font Awesome or the project's own icons, at a size and in a colour.",
    props: &PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e903}'),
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
    *p.icon_mut() = "arrow_back".into();
    *p.color_mut() = ColorRef::theme("Primary Text");
}

pub(super) const ICON_HELP: &str = "a Material icon's name (\"arrow_back\"), \"fa:<name>\" for Font Awesome, or a project icon as the icon picker writes it";

static PROPS: [PropSpec; 3] = [
    PropSpec { name: "icon", label: "Icon", ty: PropType::Text, optional: false, help: ICON_HELP, binding: Some("icon"), fields: &["icon"],
        get: |p| json!(p.icon()), set: |p, v| { *p.icon_mut() = from("icon", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "size", label: "Icon Size", ty: PropType::Number, optional: false, help: "", binding: Some("icon_size"), fields: &["icon_size"],
        get: |p| json!(p.icon_size()), set: |p, v| { *p.icon_size_mut() = from("size", v)?; Ok(()) }, ff: Some("icon.sizeValue"), dart: None },
    PropSpec { name: "color", label: "Icon Color", ty: PropType::Color, optional: true, help: "", binding: Some("color"), fields: &["color"],
        get: |p| color_value(p.color()), set: |p, v| { *p.color_mut() = color_from("color", v)?; Ok(()) }, ff: None, dart: None },
];

pub(super) fn icon_call(g: &Gen, p: &WidgetProps) -> Call {
    Call::new("Icon").one_line().inline(g.icon_code(p))
        .arg("color", g.bound_color(p, "color", p.color()))
        .arg("size", format!("{:.1}", g.number(p, "icon_size", p.icon_size())))
}

pub(crate) fn code(g: &Gen, n: &Node) -> Call {
    icon_call(g, &n.props)
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::Icon).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["icon"]["default"], serde_json::json!("arrow_back"));
        assert_eq!(props["color"]["default"], serde_json::json!("Primary Text"));
        assert_eq!(props["size"]["bindable"], serde_json::json!("icon_size"));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Icon");
        let icon = Node::new(Kind::Icon);
        let id = icon.id;
        p.pages[0].root.children.push(icon);
        let set = serde_json::json!({ "icon": "favorite", "size": 32, "color": "#FF5722" });
        crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.icon().as_str(), n.props.icon_size()), ("favorite", 32.0));
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Icon(Icons.favorite, color: Color(0xFFFF5722), size: 32.0),"), "{code}");
        assert!(crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: serde_json::json!({ "size": "big" }) }).is_err());
    }
}
