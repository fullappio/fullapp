//! Draggable in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): Flutter's Draggable<T> carrying a value
//! of the chosen type; its first child is what shows (and, by default, what follows the pointer), its second what
//! stays in place while dragging (Child When Dragging › Enable), its third what follows the pointer (Use Custom
//! Feedback). Its rows are spec rows (`ROWS`). A DragTarget (crate::widgets::drag_target) receives it.
//!
//! Fixed (PLAN_MIGRATION.md, bugs): the ⚙ of Value is exported in the Draggable's type (it was shown and saved only);
//! when the feedback is the child, the child's code is written once, in a variable both use (it was written twice).

use super::panel::{Editor, Row};
use super::{spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::{dart_str, Gen};
use crate::dart::Call;
use crate::model::{Kind, Node};
use crate::widget_specs::{r, F, R};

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
    // 62-draggable/02: 1 error while it has no child (the original's Tooltip message, 58-tooltip/11, for a Draggable).
    rules: |_, n| if n.children.is_empty() { vec![(2, "Widget Configuration: Draggable must have a child.".into())] } else { vec![] },
    panel: &PANEL,
    sections: &[super::panel::Section::Titled("Child When Dragging", "folded enable dragging", &[Row::Editor(Editor::Custom(child_when_dragging))]),
        super::panel::Section::Titled("Feedback", "folded custom feedback", &[Row::Editor(Editor::Custom(feedback))])],
    build: Some(build),
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e9e7}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

/// Type (label, the agent's name).
const TYPES: &[(&str, &str)] = &[("String", "string"), ("Integer", "int"), ("Double", "double"), ("Boolean", "bool")];

/// Its rows (right/strips/draggable, right/live/draggable-*-open), drawn by right::spec_ui.
pub(crate) static ROWS: &[R] = &[
    r("Type", "type", F::Choice(&["String", "Integer", "Double", "Boolean"], "String")),
    r("Value", "value", F::Text("")),
    // 62-draggable/04, 05: two folded sections after Draggable Properties, each a switch; when on, the second and
    // third children are what shows in place and under the pointer.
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

/// The Draggable Properties section: Type, Value ⚙, then Child When Dragging and Feedback (folded).
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];

/// Type (62-draggable/06: the data types with their icons), Value ⚙ (« Unset » while empty).
fn panel(ui: &mut egui::Ui, ctx: &mut super::panel::PanelCtx) {
    super::fine::body(ui, |ui, lay| type_and_value(ui, lay, ctx, Some(&ROWS[1])));
}

/// Type's row, then Value's (a DragTarget has only Type: 63-dragtarget/03).
pub(crate) fn type_and_value(ui: &mut egui::Ui, lay: &mut super::fine::Lay, ctx: &mut super::panel::PanelCtx, value: Option<&R>) {
    use super::fine;
    use egui::{pos2, vec2, Id, Rect};
    crate::text_panel::label(ui, lay.x, lay.y, "Type");
    let r = Rect::from_min_size(pos2(lay.x, lay.y + fine::UNDER), vec2(lay.w, fine::FIELD));
    let current = crate::widget_specs::text(ctx.props, ctx.kind, "type");
    if let Some(i) = fine::type_select(ui, r, Id::new(("drag-type", ctx.id)), &current) { ctx.props.spec.insert("type".into(), fine::DATA_TYPES[i].0.into()); }
    lay.next(fine::ROW);
    // The section's rule 17 under Value's box (62-draggable/02).
    if let Some(row) = value { fine::spec_rows(ui, lay, ctx, std::slice::from_ref(row)); lay.y += 10.0; }
}

/// Enable, the section 7 longer than it (62-draggable/04: Feedback 65 under Enable).
fn child_when_dragging(ui: &mut egui::Ui, ctx: &mut super::panel::PanelCtx) {
    super::fine::body(ui, |ui, lay| { super::fine::spec_rows(ui, lay, ctx, &ROWS[2..3]); lay.space(7.0); });
}
fn feedback(ui: &mut egui::Ui, ctx: &mut super::panel::PanelCtx) { super::fine::spec(ui, ctx, &ROWS[3..4]); }

/// `Draggable<T>(data: …,` then `feedback:` (the custom feedback or the child, in a transparent Material),
/// `childWhenDragging:` while enabled and `child:`, for a call written at `ind`. When the feedback is the child, in
/// `Builder(builder: (context) {` with `final draggableChild =` the child's code, once.
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let value = ws::text(p, k, "value");
    let label = ws::text(p, k, "type");
    let (ty, data) = match super::fine::dart_type(&label) {
        "int" => ("int", value.trim().parse::<i64>().unwrap_or(0).to_string()),
        "double" => ("double", format!("{:.2}", value.trim().parse::<f64>().unwrap_or(0.0))),
        "bool" => ("bool", (value.trim() == "true").to_string()),
        "String" => ("String", dart_str(&value)),
        // A colour, a date or another type's value comes from a variable (its ⚙); none while typed.
        other => (other, "null".to_string()),
    };
    // Value from a variable (its ⚙), in the Draggable's type.
    let data = match crate::bindings::dart_value(g.project, p, "value") {
        Some(v) => match ty { "int" => format!("({v}).toInt()"), "double" => format!("({v}).toDouble()"), "String" => g.bound_text(p, "value", &value), _ => v },
        None => data,
    };
    let custom = ws::on(p, k, "custom_feedback") && n.children.get(2).is_some();
    if let Some(child) = n.children.first().filter(|_| !custom) {
        // The child is both what shows and what follows the pointer: written once.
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

/// `Draggable(data, feedback, [childWhenDragging], child)` at rest shows its child (the first one, or
/// `const SizedBox()`): a proxy (`RenderMetaData` / `Listener`).
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    let child = super::aspect_ratio::one_child(cx, n);
    crate::layout::compose::proxy(&mut cx.tree, crate::layout::tree::Paint::None, Some(child), "Draggable")
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::Draggable).unwrap();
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
            *c.props.text_mut() = t.into();
            drag.children.push(c);
        }
        p.pages[0].root.children.push(drag);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "dataType": "int", "data": "42", "childWhenDragging": true, "customFeedback": true })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Draggable<int>(data: 42,\n"), "{code}");
        let feedback = code.find("feedback: Material(color: Colors.transparent, child:\n").unwrap();
        let (flying, ghost) = (code.find("Text('Flying'").unwrap(), code.find("childWhenDragging:\n").unwrap());
        assert!(feedback < flying && flying < ghost && code[ghost..].contains("Text('Ghost'"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["dataType"], &view["props"]["data"], &view["props"]["customFeedback"]), (&json!("int"), &json!("42"), &json!(true)));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "dataType": "Double", "data": "2.5", "childWhenDragging": null, "customFeedback": null })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Draggable<double>(data: 2.50,\n") && !code.contains("childWhenDragging:"), "{code}");
        set(&mut p, json!({ "dataType": null, "data": "it's" })).unwrap();
        assert!(crate::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("Draggable<String>(data: 'it\\'s',\n"));
        let e = set(&mut p, json!({ "dataType": "list" })).unwrap_err();
        assert!(e.contains("\"dataType\" is one of string, int, double, bool"), "{e}");
    }

    /// The ⚙ of Value is exported in the Draggable's type.
    #[test]
    fn the_value_from_a_variable_is_exported() {
        let mut p = Project::blank("Drag");
        p.app_state.push(crate::model::Variable::new("value", crate::model::VarType::Double, "4"));
        p.app_state.push(crate::model::Variable::new("name", crate::model::VarType::String, "Ada"));
        let drag = |ty: &str, name: &str, var: &str| {
            let mut n = Node::new(Kind::Draggable);
            n.props.spec.insert("type".into(), ty.into());
            n.props.spec.insert("value".into(), "7".into());
            n.props.bindings.insert("value".into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": var })).unwrap());
            n
        };
        p.pages[0].root.children = vec![drag("Integer", "value", "Double"), drag("Double", "value", "Double"), drag("String", "name", "String"), drag("String", "value", "Double")];
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Draggable<int>(data: (value).toInt(),\n"), "{code}");
        assert!(code.contains("Draggable<double>(data: (value).toDouble(),\n"), "{code}");
        assert!(code.contains("Draggable<String>(data: name,\n"), "{code}");
        assert!(code.contains("Draggable<String>(data: (value).toString(),\n"), "{code}");
    }
}
