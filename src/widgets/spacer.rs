//! Spacer in the widget registry (PLAN_MIGRATION.md, phase 4, family 1).

use super::panel::{Editor, Row};
use super::{from, PropSpec, PropType, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node};
use serde_json::json;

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
    panel: &PANEL,
    sections: &[],
    build: Some(build),
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e9f1}'),
    value: None,
    triggers: &[],
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    p.flex = 1;
}

static PROPS: [PropSpec; 1] = [
    PropSpec { name: "flex", label: "Flex", ty: PropType::Integer, optional: false, help: "its share of the free space, at most 99 (as the panel takes it); 0 (older projects) counts as 1", binding: Some("flex"), fields: &["flex"],
        get: |p| json!(p.flex), set: |p, v| {
            let flex: u32 = from("flex", v)?;
            // The panel's limit. 0, which older projects hold, stays: shown, drawn and exported as 1, as before.
            if flex > 99 { return Err(format!("\"flex\" is at most 99, not {flex}")); }
            p.flex = flex as _;
            Ok(())
        }, ff: Some("spacer.flexValue"), dart: Some("flex") },
];

/// The Spacer Properties section (09-spacer): Flex ⚙ in a 132-wide field; drawn by crate::layout_props::spacer.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(crate::layout_props::spacer))];

/// `code()` lowered: `Spacer(flex:)` = `Expanded(flex:, child: SizedBox.shrink())` (widgets/spacer.dart).
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    crate::layout::compose::spacer(&mut cx.tree, n.props.flex.max(1) as u32)
}

pub fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    Call::new("Spacer").one_line().arg("flex", g.integer(p, "flex", p.flex.max(1)))
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::Spacer).unwrap();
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
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: serde_json::json!({ "flex": 3 }) }).unwrap();
        assert_eq!(p.pages[0].root.find(id).unwrap().props.flex, 3);
        assert!(crate::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("Spacer(flex: 3),"));
        let e = crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: serde_json::json!({ "flex": -1 }) }).unwrap_err();
        assert!(e.contains("\"flex\" can't be -1"), "{e}");
        // The panel's limit: at most 99.
        let e = crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: serde_json::json!({ "flex": 100 }) }).unwrap_err();
        assert!(e.contains("\"flex\" is at most 99, not 100"), "{e}");
        assert_eq!(p.pages[0].root.find(id).unwrap().props.flex, 3);
    }
}
