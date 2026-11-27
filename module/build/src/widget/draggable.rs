use crate::export::codegen::{Gen, dart_str};
use crate::core::dart::Call;
use crate::core::model::{Kind, Node};
use crate::editor::property::widget_specs::{F, R, r};
use super::{PropSpec, PropType, SpecValue, WidgetSpec, spec_prop};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Draggable,
    label: "Draggable",
    new: |_| {},
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: ROWS,
    title: Some("Draggable Properties"),
    packages: &[],
    stored: &[],
    description: "Lets its first child be dragged (Flutter's Draggable<T>) with a value of a type (String, int, double, bool) that a DragTarget receives; with childWhenDragging its second child stays in place while dragging, with customFeedback its third follows the pointer instead of the first.",
    props: &PROPS,
    rules: |_, n| if n.children.is_empty() { vec![(2, "Widget Configuration: Draggable must have a child.".into())] } else { vec![] },
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e9e7}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

const TYPES: &[(&str, &str)] = &[("String", "string"), ("Integer", "int"), ("Double", "double"), ("Boolean", "bool")];

pub(crate) static ROWS: &[R] = &[
    r("Type", "type", F::Choice(&["String", "Integer", "Double", "Boolean"], "String")),
    r("Value", "value", F::Text("")),
    r("Enable", "child_when_dragging", F::Switch(false)),
    r("Use Custom Feedback", "custom_feedback", F::Switch(false)),
];

static PROPS: [PropSpec; 4] = [
    spec_prop!("dataType", "Type", PropType::Choice(&["string", "int", "double", "bool"]), SpecValue::Choice(TYPES), "type", None,
        "the type of the dragged value (Draggable<T>); null: string"),
    spec_prop!("data", "Value", PropType::Text, SpecValue::Text, "value", Some("value"),
        "the dragged value as typed: a number for int / double (0 when it isn't one), true for bool; null: \"\""),
    spec_prop!("childWhenDragging", "Child When Dragging › Enable", PropType::Bool, SpecValue::Bool, "child_when_dragging", None,
        "the second child stays in place while the first is dragged; null: false"),
    spec_prop!("customFeedback", "Use Custom Feedback", PropType::Bool, SpecValue::Bool, "custom_feedback", None,
        "the third child follows the pointer instead of the first (the first while there is no third); null: false"),
];

pub(crate) fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let value = ws::text(p, k, "value");
    let label = ws::text(p, k, "type");
    let (ty, data) = match super::code::dart_type(&label) {
        "int" => ("int", value.trim().parse::<i64>().unwrap_or(0).to_string()),
        "double" => ("double", format!("{:.2}", value.trim().parse::<f64>().unwrap_or(0.0))),
        "bool" => ("bool", (value.trim() == "true").to_string()),
        "String" => ("String", dart_str(&value)),
        other => (other, "null".to_string()),
    };
    let data = match crate::core::bindings::dart_value(g.project, p, "value") {
        Some(v) => match ty { "int" => format!("({v}).toInt()"), "double" => format!("({v}).toDouble()"), "String" => g.bound_text(p, "value", &value), _ => v },
        None => data,
    };
    let custom = ws::on(p, k, "custom_feedback") && n.children.get(2).is_some();
    if let Some(child) = n.children.first().filter(|_| !custom) {
        let when = ws::on(p, k, "child_when_dragging").then(|| n.children.get(1)).flatten();
        let body = g.block(ind + 1, |g, at| {
            g.line(at, "final draggableChild =");
            g.node(child, at + 1);
            let end = g.out.trim_end().len();
            g.out.truncate(if g.out[..end].ends_with(',') { end - 1 } else { end });
            g.out.push_str(";\n");
            g.line(at, &format!("return Draggable<{ty}>(data: {data},"));
            g.line(at + 1, "feedback: Material(color: Colors.transparent, child: draggableChild),");
            if let Some(c) = when {
                g.line(at + 1, "childWhenDragging:");
                g.node(c, at + 2);
            }
            g.line(at + 1, "child: draggableChild,");
            g.line(at, ");");
        });
        return Call::new("Builder").function("builder: (context)", body);
    }
    let parts = g.block(ind + 1, |g, at| {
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
    use crate::core::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::Draggable).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["dataType"]["choices"], json!(["string", "int", "double", "bool"]));
        assert_eq!((&props["data"]["default"], &props["data"]["bindable"]), (&Value::Null, &json!("value")));
        assert!(schema["description"].as_str().unwrap().contains("third follows the pointer"));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Drag");
        let mut drag = Node::new(Kind::Draggable);
        let id = drag.id;
        for t in ["Card", "Ghost", "Flying"] {
            let mut c = Node::new(Kind::Text);
            *c.props.text_mut() = t.into();
            drag.children.push(c);
        }
        p.pages[0].root.children.push(drag);
        let set = |p: &mut Project, props: Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "dataType": "int", "data": "42", "childWhenDragging": true, "customFeedback": true })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Draggable<int>(data: 42,\n"), "{code}");
        let feedback = code.find("feedback: Material(color: Colors.transparent, child:\n").unwrap();
        let (flying, ghost) = (code.find("Text('Flying'").unwrap(), code.find("childWhenDragging:\n").unwrap());
        assert!(feedback < flying && flying < ghost && code[ghost..].contains("Text('Ghost'"), "{code}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["dataType"], &view["props"]["data"], &view["props"]["customFeedback"]), (&json!("int"), &json!("42"), &json!(true)));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "dataType": "Double", "data": "2.5", "childWhenDragging": null, "customFeedback": null })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Draggable<double>(data: 2.50,\n") && !code.contains("childWhenDragging:"), "{code}");
        set(&mut p, json!({ "dataType": null, "data": "it's" })).unwrap();
        assert!(crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("Draggable<String>(data: 'it\\'s',\n"));
        let e = set(&mut p, json!({ "dataType": "list" })).unwrap_err();
        assert!(e.contains("\"dataType\" is one of string, int, double, bool"), "{e}");
    }

    #[test]
    fn the_value_from_a_variable_is_exported() {
        let mut p = Project::blank("Drag");
        p.app_state.push(crate::core::model::Variable::new("value", crate::core::model::VarType::Double, "4"));
        p.app_state.push(crate::core::model::Variable::new("name", crate::core::model::VarType::String, "Ada"));
        let drag = |ty: &str, name: &str, var: &str| {
            let mut n = Node::new(Kind::Draggable);
            n.props.spec.insert("type".into(), ty.into());
            n.props.spec.insert("value".into(), "7".into());
            n.props.bindings.insert("value".into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": var })).unwrap());
            n
        };
        p.pages[0].root.children = vec![drag("Integer", "value", "Double"), drag("Double", "value", "Double"), drag("String", "name", "String"), drag("String", "value", "Double")];
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Draggable<int>(data: (value).toInt(),\n"), "{code}");
        assert!(code.contains("Draggable<double>(data: (value).toDouble(),\n"), "{code}");
        assert!(code.contains("Draggable<String>(data: name,\n"), "{code}");
        assert!(code.contains("Draggable<String>(data: (value).toString(),\n"), "{code}");
    }
}
