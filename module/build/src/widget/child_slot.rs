use crate::export::codegen::camel;
use crate::core::model::{Component, Kind, Node};
use serde_json::json;
use super::{PropSpec, PropType, WidgetSpec, from};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::ChildSlot,
    label: "ChildSlot",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Line(format!("{},", code(g.project, n))),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "Where a component shows one of its Child Widget parameters (ChildSlot), only in a component: `widget.<parameterName> ?? const SizedBox.shrink()`. Its preview size in the component editor is the widget's width / height (100 × 100 when new).",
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
    p.width_mode = SizeMode::Fixed;
    p.width = 100.0;
    p.height_mode = SizeMode::Fixed;
    p.height = 100.0;
}

static PROPS: [PropSpec; 1] = [
    PropSpec { name: "parameterName", label: "Parameter", ty: PropType::Text, optional: false, help: "the component's Child Widget parameter it shows", binding: None,
        fields: &["label"], get: |p| json!(p.label()), set: |p, v| { *p.label_mut() = from("parameterName", v)?; Ok(()) }, ff: None, dart: None },
];

pub fn code(project: &crate::core::model::Project, n: &Node) -> String {
    let fallback = "const SizedBox.shrink()";
    let owner = project.components.iter().find(|c| c.root.find(n.id).is_some());
    if owner.is_none_or(|c| !child_slot_names(c).contains(n.props.label())) {
        return fallback.into();
    }
    format!("widget.{} ?? {fallback}", camel(n.props.label()))
}

pub fn orphaned(component: &Component) -> Vec<(u8, String)> {
    let mut v = vec![];
    let names = child_slot_names(component);
    component.root.walk(&mut |n| {
        if n.kind == Kind::ChildSlot && !names.contains(n.props.label()) {
            v.push((2, format!("Child Widget \"{}\" references a parameter that no longer exists. Delete this node or re-add the parameter.", n.props.label())));
        }
    });
    v
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Component, Kind, Node, Project, VarType, Variable};
    use serde_json::{json, Value};

    #[test]
    fn a_child_slot_outside_a_component_compiles() {
        let mut p = Project::blank("Slot");
        let slot = Node::new(Kind::ChildSlot);
        p.pages[0].root.children.push(slot.clone());
        assert_eq!(super::code(&p, &slot), "const SizedBox.shrink()");
    }

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::ChildSlot).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::PROPS.len());
        assert_eq!(&props["parameterName"]["default"], &json!(""));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Slots");
        let mut root = Node::new(Kind::Column);
        root.inspector.component_parameters.push(Variable::new("footer area", VarType::ChildWidget, ""));
        let slot = Node::new(Kind::ChildSlot);
        let id = slot.id;
        root.children.push(slot);
        p.components.push(Component { id: 5, name: "Shell".into(), root });
        let set = |p: &mut Project, props: Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "Shell".into(), widget_id: id, props });
        set(&mut p, json!({ "parameterName": "footer area" })).unwrap();
        let code = crate::export::codegen::widgets_component_file(&p, &p.components[0]).text;
        assert!(code.contains("widget.footerArea ?? const SizedBox.shrink(),"), "{code}");
        let view = crate::ai::builder::compact_node(p.components[0].root.find(id).unwrap());
        assert_eq!(&view["props"]["parameterName"], &json!("footer area"));
        assert!(!view["props"].as_object().unwrap().contains_key("label"), "{view}");
        assert!(set(&mut p, json!({ "parameterName": 3 })).is_err());
    }
}

pub fn child_slot_names(component: &crate::core::model::Component) -> Vec<String> {
    component.root.inspector.component_parameters.iter().filter(|v| v.ty == crate::core::model::VarType::ChildWidget).map(|v| v.name.clone()).collect()
}

pub fn child_slots_missing(project: &crate::core::model::Project) -> bool {
    let slots: std::collections::HashMap<u64, Vec<String>> = project.components.iter().map(|c| (c.id, child_slot_names(c))).collect();
    let mut missing = false;
    let mut visit = |n: &Node| {
        if n.kind == Kind::ComponentRef {
            missing |= slots.get(&n.props.component()).into_iter().flatten().any(|name| !n.children.iter().any(|c| c.kind == Kind::PlaceholderWidget && c.name == *name));
        }
    };
    for root in project.pages.iter().map(|p| &p.root).chain(project.components.iter().map(|c| &c.root)) {
        root.walk(&mut visit);
    }
    missing
}

pub fn sync_child_slots(project: &mut crate::core::model::Project) {
    let slots: std::collections::HashMap<u64, Vec<String>> = project.components.iter().map(|c| (c.id, child_slot_names(c))).collect();
    let mut visit = |n: &mut Node| {
        if n.kind != Kind::ComponentRef {
            return;
        }
        for name in slots.get(&n.props.component()).into_iter().flatten() {
            if !n.children.iter().any(|c| c.kind == Kind::PlaceholderWidget && c.name == *name) {
                let mut slot = Node::new(Kind::PlaceholderWidget);
                slot.name = name.clone();
                n.children.push(slot);
            }
        }
    };
    for page in &mut project.pages {
        page.root.walk_mut(&mut visit);
    }
    for comp in &mut project.components {
        comp.root.walk_mut(&mut visit);
    }
}
