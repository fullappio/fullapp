use crate::export::codegen::Gen;
use crate::core::dart::Call;
use crate::core::model::{Kind, Node};
use serde_json::json;
use super::{PropSpec, PropType, WidgetSpec, from};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Spacer,
    label: "Spacer",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "Empty space taking its share (flex) of what's left in a Row or Column.",
    props: &PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e9f1}'),
    value: None,
    triggers: &[],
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
    p.flex = 1;
}

static PROPS: [PropSpec; 1] = [
    PropSpec { name: "flex", label: "Flex", ty: PropType::Integer, optional: false, help: "its share of the free space, at most 99 (as the panel takes it); 0 (older projects) counts as 1", binding: Some("flex"), fields: &["flex"],
        get: |p| json!(p.flex), set: |p, v| {
            let flex: u32 = from("flex", v)?;
            if flex > 99 { return Err(format!("\"flex\" is at most 99, not {flex}")); }
            p.flex = flex as _;
            Ok(())
        }, ff: Some("spacer.flexValue"), dart: Some("flex") },
];

pub(crate) fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    Call::new("Spacer").one_line().arg("flex", g.integer(p, "flex", p.flex.max(1)))
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::Spacer).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["flex"]["default"], serde_json::json!(1));
        assert_eq!(props["flex"]["type"], serde_json::json!("integer"));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Spacer");
        let mut row = Node::new(Kind::Row);
        let spacer = Node::new(Kind::Spacer);
        let id = spacer.id;
        row.children.push(spacer);
        p.pages[0].root.children.push(row);
        crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: serde_json::json!({ "flex": 3 }) }).unwrap();
        assert_eq!(p.pages[0].root.find(id).unwrap().props.flex, 3);
        assert!(crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("Spacer(flex: 3),"));
        let e = crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: serde_json::json!({ "flex": -1 }) }).unwrap_err();
        assert!(e.contains("\"flex\" can't be -1"), "{e}");
        let e = crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: serde_json::json!({ "flex": 100 }) }).unwrap_err();
        assert!(e.contains("\"flex\" is at most 99, not 100"), "{e}");
        assert_eq!(p.pages[0].root.find(id).unwrap().props.flex, 3);
    }
}
