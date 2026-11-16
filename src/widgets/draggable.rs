//! Draggable in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): Flutter's Draggable<T> carrying a value
//! of the chosen type; its first child is what shows (and, by default, what follows the pointer), its second what
//! stays in place while dragging (Child When Dragging › Enable), its third what follows the pointer (Use Custom
//! Feedback). Its rows are spec rows (`ROWS`). A DragTarget (crate::widgets::drag_target) receives it.
//!
//! Kept as they were (PLAN_MIGRATION.md, bugs): the ⚙ of Value is shown and saved, never exported; the feedback writes
//! the child's code a second time.

use super::panel::{spec_rows, Editor, Row};
use super::{spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::{dart_str, Gen};
use crate::dart::Call;
use crate::model::{Kind, Node};
use crate::widget_specs::{head, r, F, R};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Draggable,
    description: "Lets its first child be dragged (Flutter's Draggable<T>) with a value of a type (String, int, double, bool) that a DragTarget receives; with childWhenDragging its second child stays in place while dragging, with customFeedback its third follows the pointer instead of the first.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
};

/// Type (label, the agent's name).
const TYPES: &[(&str, &str)] = &[("String", "string"), ("Integer", "int"), ("Double", "double"), ("Boolean", "bool")];

/// Its rows (right/strips/draggable, right/live/draggable-*-open), drawn by right::spec_ui.
pub(crate) static ROWS: &[R] = &[
    r("Type", "type", F::Choice(&["String", "Integer", "Double", "Boolean"], "String")),
    r("Value", "value", F::Text("")),
    // right/live/draggable-*-open: two folded sections, each a switch; when on, the second and
    // third children are what shows in place and under the pointer.
    head("Child When Dragging"),
    r("Enable", "child_when_dragging", F::Switch(false)),
    head("Feedback"),
    r("Use Custom Feedback", "custom_feedback", F::Switch(false)),
];

static PROPS: [PropSpec; 4] = [
    spec_prop!("dataType", "Type", PropType::Choice(&["string", "int", "double", "bool"]), SpecValue::Choice(TYPES), "type", None,
        "the type of the dragged value (Draggable<T>); null: string"),
    spec_prop!("data", "Value", PropType::Text, SpecValue::Text, "value", Some("value"),
        "the dragged value as typed: a number for int / double (0 when it isn't one), true for bool; null: \"\"; its ⚙ isn't exported"),
    spec_prop!("childWhenDragging", "Child When Dragging › Enable", PropType::Bool, SpecValue::Bool, "child_when_dragging", None,
        "the second child stays in place while the first is dragged; null: false"),
    spec_prop!("customFeedback", "Use Custom Feedback", PropType::Bool, SpecValue::Bool, "custom_feedback", None,
        "the third child follows the pointer instead of the first (the first while there is no third); null: false"),
];

/// The Draggable Properties section: Type, Value ⚙, then Child When Dragging and Feedback (folded).
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(spec_rows))];

/// `Draggable<T>(data: …,` then `feedback:` (the custom feedback or the child, in a transparent Material),
/// `childWhenDragging:` while enabled and `child:`, for a call written at `ind`.
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let value = ws::text(p, k, "value");
    let (ty, data) = match ws::text(p, k, "type").as_str() {
        "Integer" => ("int", value.trim().parse::<i64>().unwrap_or(0).to_string()),
        "Double" => ("double", format!("{:.2}", value.trim().parse::<f64>().unwrap_or(0.0))),
        "Boolean" => ("bool", (value.trim() == "true").to_string()),
        _ => ("String", dart_str(&value)),
    };
    let parts = g.block(ind + 1, |g, at| {
        // Feedback shows the child unless "Use Custom Feedback" picks the third child;
        // "Child When Dragging › Enable" puts the second child in place (right/live/draggable-*).
        let render = |g: &mut Gen, c: &Node| { let start = g.out.len(); g.node(c, at + 1); g.out.split_off(start) };
        let child = n.children.first().map(|c| render(g, c));
        let when = if ws::on(p, k, "child_when_dragging") { n.children.get(1).map(|c| render(g, c)) } else { None };
        let custom = if ws::on(p, k, "custom_feedback") { n.children.get(2).map(|c| render(g, c)) } else { None };
        let feedback = custom.or_else(|| child.clone());
        match feedback {
            Some(code) => { g.line(at, "feedback: Material(color: Colors.transparent, child:"); g.out.push_str(&code); g.line(at, "),"); }
            None => g.line(at, "feedback: const SizedBox(),"),
        }
        if let Some(code) = when { g.line(at, "childWhenDragging:"); g.out.push_str(&code); }
        match child {
            Some(code) => { g.line(at, "child:"); g.out.push_str(&code); }
            None => g.line(at, "child: const SizedBox(),"),
        }
    });
    Call::new(&format!("Draggable<{ty}>")).inline(format!("data: {data}")).children(parts)
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(Kind::Draggable).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["dataType"]["choices"], json!(["string", "int", "double", "bool"]));
        assert_eq!((&props["data"]["default"], &props["data"]["bindable"]), (&Value::Null, &json!("value")));
        assert!(schema["description"].as_str().unwrap().contains("third follows the pointer"));
    }

    /// The agent's type, value and children choices reach the Draggable; null gives the rows' defaults back.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Drag");
        let mut drag = Node::new(Kind::Draggable);
        let id = drag.id;
        for t in ["Card", "Ghost", "Flying"] {
            let mut c = Node::new(Kind::Text);
            c.props.text = t.into();
            drag.children.push(c);
        }
        p.pages[0].root.children.push(drag);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "dataType": "int", "data": "42", "childWhenDragging": true, "customFeedback": true })).unwrap();
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Draggable<int>(data: 42,\n"), "{code}");
        let feedback = code.find("feedback: Material(color: Colors.transparent, child:\n").unwrap();
        let (flying, ghost) = (code.find("Text('Flying'").unwrap(), code.find("childWhenDragging:\n").unwrap());
        assert!(feedback < flying && flying < ghost && code[ghost..].contains("Text('Ghost'"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["dataType"], &view["props"]["data"], &view["props"]["customFeedback"]), (&json!("int"), &json!("42"), &json!(true)));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "dataType": "Double", "data": "2.5", "childWhenDragging": null, "customFeedback": null })).unwrap();
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Draggable<double>(data: 2.50,\n") && !code.contains("childWhenDragging:"), "{code}");
        set(&mut p, json!({ "dataType": null, "data": "it's" })).unwrap();
        assert!(crate::codegen::page_file(&p, &p.pages[0]).text.contains("Draggable<String>(data: 'it\\'s',\n"));
        let e = set(&mut p, json!({ "dataType": "list" })).unwrap_err();
        assert!(e.contains("\"dataType\" is one of string, int, double, bool"), "{e}");
    }
}
