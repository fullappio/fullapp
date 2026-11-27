use crate::export::codegen::Gen;
use crate::core::dart::Call;
use crate::core::model::{Kind, Node};
use super::{PropSpec, PropType, WidgetSpec, color_from, color_value};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::PlaceholderWidget,
    label: "Placeholder",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, ind| { code(g, n, ind); super::Code::Written },
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "An empty place holding one widget (PlaceholderWidget): a page of a TabBar, PageView or Carousel, a branch of a ConditionalBuilder, a Child Widget slot of a component instance (named after the parameter). Exported as its child, or Container() when empty; `color` is the empty box's on the canvas, not exported.",
    props: &PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("material", '\u{e1a9}'),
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
    p.width_mode = SizeMode::Fill;
    p.height_mode = SizeMode::Fill;
    *p.color_mut() = ColorRef::theme("Secondary Text");
}

static PROPS: [PropSpec; 1] = [
    PropSpec { name: "color", label: "Color", ty: PropType::Color, optional: true, help: "the colour of the empty box on the canvas; not exported; null: none", binding: Some("color"),
        fields: &["color"], get: |p| color_value(p.color()), set: |p, v| { *p.color_mut() = color_from("color", v)?; Ok(()) }, ff: None, dart: None },
];

pub(crate) fn code(g: &mut Gen, n: &Node, ind: usize) {
    match n.children.first() {
        Some(c) => g.node(c, ind),
        None => g.call(&Call::new("Container").one_line(), ind),
    }
}

#[cfg(test)]
mod tests {
    use crate::core::model::{ColorRef, Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::PlaceholderWidget).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::PROPS.len());
        assert_eq!((&props["color"]["default"], &props["color"]["bindable"]), (&json!("Secondary Text"), &json!("color")));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Slots");
        let slot = Node::new(Kind::PlaceholderWidget);
        let id = slot.id;
        p.pages[0].root.children.push(slot);
        let set = |p: &mut Project, props: Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "color": "#123456" })).unwrap();
        assert_eq!(*p.pages[0].root.find(id).unwrap().props.color(), ColorRef::Custom([0x12, 0x34, 0x56, 0xFF]));
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("          children: <Widget>[\n            Container(),\n          ],"), "{code}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!(&view["props"]["color"], &json!("#123456"));
        set(&mut p, json!({ "color": null })).unwrap();
        assert_eq!(*p.pages[0].root.find(id).unwrap().props.color(), ColorRef::None);
        assert!(set(&mut p, json!({ "color": 3 })).is_err());
    }
}
