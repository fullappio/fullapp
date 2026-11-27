use crate::export::codegen::Gen;
use crate::core::dart::Call;
use crate::core::model::{Kind, Node};
use crate::editor::property::widget_specs::{F, R, r};
use super::{PropSpec, PropType, SpecValue, WidgetSpec, spec_prop};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::MouseRegion,
    label: "MouseRegion",
    new: |_| {},
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: ROWS,
    title: Some("Mouse Region Properties"),
    packages: &[],
    stored: &[],
    description: "Sets the mouse pointer's cursor over its one child (Flutter's MouseRegion); opaque keeps the pointer from the widgets under it.",
    props: &PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e99c}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &["Opaque"],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

const CURSORS: &[(&str, &str)] = &[("Automatic", "defer"), ("Basic", "basic"), ("Click", "click"), ("None", "none"), ("Forbidden", "forbidden"), ("Wait", "wait"), ("Progress", "progress"), ("Context Menu", "contextMenu"), ("Help", "help"), ("Text", "text"), ("Vertical Text", "verticalText"), ("Cell", "cell"), ("Precise", "precise"), ("Move", "move"), ("Grab", "grab"), ("Grabbing", "grabbing"), ("No Drop", "noDrop"), ("Alias", "alias"), ("Copy", "copy"), ("Disappearing", "disappearing"), ("All Scroll", "allScroll"), ("Resize Left Right", "resizeLeftRight"), ("Resize Up Down", "resizeUpDown"), ("Resize Up Left Down Right", "resizeUpLeftDownRight"), ("Resize Up Right Down Left", "resizeUpRightDownLeft"), ("Resize Up", "resizeUp"), ("Resize Down", "resizeDown"), ("Resize Left", "resizeLeft"), ("Resize Right", "resizeRight"), ("Resize Up Left", "resizeUpLeft"), ("Resize Up Right", "resizeUpRight"), ("Resize Down Left", "resizeDownLeft"), ("Resize Down Right", "resizeDownRight"), ("Resize Column", "resizeColumn"), ("Resize Row", "resizeRow"), ("Zoom In", "zoomIn"), ("Zoom Out", "zoomOut")];

pub(crate) static ROWS: &[R] = &[
    r("Opaque", "opaque", F::Switch(false)),
    r("Mouse Cursor", "cursor", F::Choice(&["Automatic", "Basic", "Click", "None", "Forbidden", "Wait", "Progress", "Context Menu", "Help", "Text", "Vertical Text", "Cell", "Precise", "Move", "Grab", "Grabbing", "No Drop", "Alias", "Copy", "Disappearing", "All Scroll", "Resize Left Right", "Resize Up Down", "Resize Up Left Down Right", "Resize Up Right Down Left", "Resize Up", "Resize Down", "Resize Left", "Resize Right", "Resize Up Left", "Resize Up Right", "Resize Down Left", "Resize Down Right", "Resize Column", "Resize Row", "Zoom In", "Zoom Out"], "Automatic")),
];

static PROPS: [PropSpec; 2] = [
    spec_prop!("opaque", "Opaque", PropType::Bool, SpecValue::Bool, "opaque", Some("opaque"),
        "the region keeps the pointer from the widgets under it; null: false").with_ff("mouseRegion.opaqueValue"),
    spec_prop!("cursor", "Mouse Cursor", PropType::Choice(&["defer", "basic", "click", "text", "forbidden", "grab", "grabbing", "move", "help", "wait", "precise", "none"]),
        SpecValue::Choice(CURSORS), "cursor", None, "SystemMouseCursors' cursor over the child, defer (MouseCursor.defer: the child's own); null: defer"),
];

pub(crate) fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let label = ws::text(p, n.kind, "cursor");
    let cursor = match CURSORS.iter().find(|(l, name)| *l == label && *name != "defer") {
        Some((_, name)) => format!("SystemMouseCursors.{name}"),
        None => "MouseCursor.defer".to_string(),
    };
    let mut call = Call::new("MouseRegion").inline(format!("cursor: {cursor}")).inline(format!("opaque: {}", g.spec_on(p, n.kind, "opaque")));
    for (trigger, name) in [(crate::core::model::Trigger::OnToggledOn, "onEnter"), (crate::core::model::Trigger::OnToggledOff, "onExit")] {
        let Some(flow) = n.flows.iter().find(|f| f.trigger == trigger) else { continue };
        let mut child = g.child();
        child.actions(0, &flow.actions);
        g.imports.borrow_mut().extend(child.imports.borrow().iter().copied());
        if child.uses_state.get() { g.uses_state.set(true); }
        call = call.arg_callback(name, "(_) async {".into(), child.out.lines().map(String::from).collect());
    }
    call.children(g.one_child_block(n, ind))
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::MouseRegion).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["opaque"]["default"], &props["opaque"]["bindable"]), (&Value::Null, &json!("opaque")));
        assert_eq!(props["cursor"]["choices"].as_array().unwrap().len(), 12);
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Mouse");
        let mouse = Node::new(Kind::MouseRegion);
        let id = mouse.id;
        p.pages[0].root.children.push(mouse);
        let set = |p: &mut Project, props: Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "opaque": true, "cursor": "grab" })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("MouseRegion(cursor: SystemMouseCursors.grab, opaque: true,\n"), "{code}");
        assert_eq!(p.pages[0].root.find(id).unwrap().props.spec.get("cursor").map(String::as_str), Some("Grab"));
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["opaque"], &view["props"]["cursor"]), (&json!(true), &json!("grab")));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "opaque": null, "cursor": "Precise" })).unwrap();
        assert!(crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("MouseRegion(cursor: SystemMouseCursors.precise, opaque: false,\n"));
        set(&mut p, json!({ "cursor": "defer" })).unwrap();
        assert!(crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("MouseRegion(cursor: MouseCursor.defer, opaque: false,\n"));
        let e = set(&mut p, json!({ "cursor": "pointer" })).unwrap_err();
        assert!(e.contains("\"cursor\" is one of defer, basic"), "{e}");
    }

    #[test]
    fn opaque_from_a_variable_is_exported() {
        let mut p = Project::blank("Mouse");
        p.app_state.push(crate::core::model::Variable::new("flag", crate::core::model::VarType::Boolean, "true"));
        let mut mouse = Node::new(Kind::MouseRegion);
        mouse.props.bindings.insert("opaque".into(), serde_json::from_value(json!({ "source": "AppState", "name": "flag", "ty": "Boolean" })).unwrap());
        p.pages[0].root.children.push(mouse);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("MouseRegion(cursor: MouseCursor.defer, opaque: flag,\n"), "{code}");
    }
}
