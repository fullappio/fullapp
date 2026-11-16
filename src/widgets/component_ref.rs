//! ComponentRef in the widget registry (PLAN_MIGRATION.md, phase 4, family 7): an instance of one of the project's
//! components, `<Name>Widget(…)` with an argument per parameter of the component. A parameter's value is the panel's
//! input (`inspector.component_arguments`, a literal or a variable), else the value an import left in `custom_args`,
//! else the parameter's default; a Child Widget parameter gets the widget filling the instance's slot of that name (a
//! PlaceholderWidget child, crate::extra::sync_child_slots), or `const SizedBox.shrink()`. Every page file imports
//! every component (`import`), a component file those its tree places (codegen::component_file).
//!
//! The component being generated (`codegen::current_component`, which Execute Callback reads) belongs to the
//! component's own file, not to its instances: it stays in codegen.rs.
//!
//! Kept as they were (PLAN_MIGRATION.md, bugs): the widget filling a slot is written at the margin, inside the
//! instance's line; an Action parameter of an instance can't be given (always `null`). A deleted component is written
//! `const SizedBox.shrink() /* Missing component <id> */` (`missing`; it was `MissingWidget()`, a class that doesn't
//! exist).

use super::panel::{Editor, PanelCtx, Row};
use super::{from, PropSpec, PropType, WidgetSpec};
use crate::codegen::{camel, list_literal, pascal, snake, state_literal, Gen};
use crate::dart::Call;
use crate::model::{Component, Kind, Node, Project, Props, VarType};
use egui::{RichText, Ui};
use serde_json::{json, Value};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::ComponentRef,
    description: "An instance of one of the project's components (ComponentRef), exported as `<Name>Widget(<parameter>: <value>, …)`. `component` is the component's id. The values the properties panel gives its parameters are the stored `inspector.component_arguments` (keyed by parameter name, each an input: a literal or a variable), which win over `parameters`; a parameter given neither takes its default. A Child Widget parameter is filled by the instance's PlaceholderWidget child named after it (one is kept per Child Widget parameter); an empty one is `const SizedBox.shrink()`.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
};

/// A custom code widget's or a component instance's parameter values (stored `custom_args`), as the agent reads them:
/// the text of each value by parameter name.
pub fn parameters_value(p: &Props) -> Value {
    json!(p.custom_args)
}

/// Parameter values from the agent: an object changes the parameters it names (a text as it is, another value as its
/// JSON text: `4`, `true`, `["a","b"]`; null takes the value out), null takes them all out.
pub fn set_parameters(p: &mut Props, name: &str, v: Value) -> Result<(), String> {
    match v {
        Value::Null => p.custom_args.clear(),
        Value::Object(values) => {
            for (key, value) in values {
                match value {
                    Value::Null => { p.custom_args.remove(&key); }
                    Value::String(s) => { p.custom_args.insert(key, s); }
                    other => { p.custom_args.insert(key, other.to_string()); }
                }
            }
        }
        other => return Err(format!("\"{name}\" can't be {other}")),
    }
    Ok(())
}

static PROPS: [PropSpec; 2] = [
    PropSpec { name: "component", label: "Component", ty: PropType::Integer, optional: false, help: "the id of the component placed (0 or a deleted one: an empty placeholder)", binding: None,
        fields: &["component"], get: |p| json!(p.component), set: |p, v| { p.component = from("component", v)?; Ok(()) } },
    PropSpec { name: "parameters", label: "Parameters", ty: PropType::Object, optional: true,
        help: "values of the component's parameters as an import leaves them, by parameter name, each the text of its value (\"12\", \"true\", \"[\\\"a\\\"]\", \"{{variable}}\"); the panel's inputs (inspector.component_arguments) win over them; an object changes the values it names (null takes one out), null takes them all out",
        binding: None, fields: &["custom_args"], get: parameters_value, set: |p, v| set_parameters(p, "parameters", v) },
];

/// The Component Properties section: the component, then its parameters but the Child Widget ones.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];

fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (k, id, comps) = (ctx.kind, ctx.id, ctx.components);
    let p = &mut *ctx.props;
    crate::bindings::row(ui, "Component", k, id, ctx.bindings, ctx.choices, |ui| {
        let cur = comps.iter().find(|c| c.0 == p.component).map(|c| c.1.clone()).unwrap_or("Missing".into());
        egui::ComboBox::from_id_salt(("cr", id)).selected_text(cur).show_ui(ui, |ui| {
            for (cid, name) in comps {
                ui.selectable_value(&mut p.component, *cid, name);
            }
        });
    });
    if let Some(component) = comps.iter().find(|(id, _)| *id == p.component) {
        ui.label(RichText::new(format!("{} Parameters", component.1)).strong());
    }
    if let Some(component) = ctx.component_definitions.iter().find(|component| component.id == p.component) {
        for variable in component.root.inspector.component_parameters.iter().filter(|v| v.ty != VarType::ChildWidget) {
            crate::inspector::component_parameter_ui(ui, variable, ctx.component_arguments, ctx.choices);
        }
    }
}

/// `<Name>Widget(<parameter>: <value>, …)` on one line (_generateChildSlotParamsCode 0x188e10 for the Child Widget
/// parameters): each slot's widget is written first, at the margin, and given as it is.
pub fn code(g: &mut Gen, n: &Node) -> Option<Call> {
    let p = &n.props;
    // A deleted component: `missing` instead.
    let name = g.project.component(p.component)?.name.clone();
    let mut filled = std::collections::HashMap::new();
    for slot in n.children.iter().filter(|c| c.kind == Kind::PlaceholderWidget) {
        if let Some(content) = slot.children.first() {
            let start = g.out.len();
            g.node(content, 0);
            let code = g.out.split_off(start);
            filled.insert(slot.name.clone(), code.trim().trim_end_matches(',').to_string());
        }
    }
    let mut call = Call::new(&format!("{}Widget", pascal(&name))).one_line();
    let project = g.project;
    for v in project.component(p.component).map(|c| c.root.inspector.component_parameters.as_slice()).unwrap_or_default() {
        let value = if v.ty == VarType::ChildWidget {
            filled.get(&v.name).cloned().unwrap_or_else(|| "const SizedBox.shrink()".into())
        } else if let Some(input) = n.inspector.component_arguments.get(&v.name) {
            crate::inspector::input_dart(input, project)
        } else {
            let input = p.custom_args.get(&v.name).map(String::as_str).unwrap_or(&v.default);
            if v.is_list { list_literal(v.ty, input) } else { state_literal(v.ty, input) }
        };
        call = call.arg(&camel(&v.name), value);
    }
    Some(call)
}

/// An instance of a deleted component (the project lists the error, `missing_component`): a placeholder that compiles,
/// `const SizedBox.shrink()` and a comment naming the component (its id, all that is left of it), as a missing custom
/// widget (custom_widget::MISSING); a block comment, so that it stays one expression in a slot of another instance.
pub fn missing(n: &Node) -> String {
    format!("const SizedBox.shrink() /* Missing component {} */,", n.props.component)
}

/// A component's arguments from its parameters' defaults (empty Child Widget slots get `const SizedBox.shrink()`), for
/// a component placed by the generator itself (a ListView's separator, its Empty List Widget).
pub(crate) fn default_args(component: &Component) -> String {
    component.root.inspector.component_parameters.iter().map(|v| {
        if v.ty == VarType::ChildWidget {
            return format!("{}: const SizedBox.shrink()", camel(&v.name));
        }
        format!("{}: {}", camel(&v.name), if v.is_list { list_literal(v.ty, &v.default) } else { state_literal(v.ty, &v.default) })
    }).collect::<Vec<_>>().join(", ")
}

/// The import of a component's file from a page or another component.
pub fn import(component: &Component) -> String {
    format!("import '/components/{}_widget.dart';\n", snake(&component.name))
}

/// A component instance whose component was deleted. `project_issues` checks it at its place (after the missing
/// action, before the Visibility variable), so it stays there rather than in the kind's rules.
pub fn missing_component(p: &Project, n: &Node) -> Option<(u8, String)> {
    (n.kind == Kind::ComponentRef && p.component(n.props.component).is_none()).then(|| (2, "A component instance points to a deleted component".into()))
}

/// _orphanedChildSlotErrors (0x13f546c): the instance's slots whose Child Widget parameter is gone (severity, message,
/// the slot's id), at their place in `project_issues` (after the Visibility variable).
pub fn orphaned_slots(p: &Project, n: &Node, page: &str) -> Vec<(u8, String, u64)> {
    let mut v = vec![];
    if n.kind == Kind::ComponentRef {
        if let Some(component) = p.component(n.props.component) {
            let names = crate::extra::child_slot_names(component);
            for slot in n.children.iter().filter(|c| c.kind == Kind::PlaceholderWidget && !names.contains(&c.name)) {
                v.push((2, format!("Component \"{}\" on {} references child widget slot \"{}\" that no longer exists.", component.name, page, slot.name), slot.id));
            }
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use crate::model::{Component, Kind, Node, Project, VarType, Variable};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(Kind::ComponentRef).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::PROPS.len());
        assert_eq!((&props["component"]["default"], &props["parameters"]["default"], &props["parameters"]["type"]), (&json!(0), &json!({}), &json!("object")));
        assert!(schema["description"].as_str().unwrap().contains("component_arguments"), "{schema}");
    }

    /// The agent's component and parameter values reach the instance's call; an object changes only the values it
    /// names, null takes one out; a wrong value is refused.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Instances");
        let mut root = Node::new(Kind::Column);
        root.inspector.component_parameters = vec![Variable::new("title", VarType::String, "Product"), Variable::new("count", VarType::Integer, "1")];
        let mut tags = Variable::new("tags", VarType::String, "[]");
        tags.is_list = true;
        root.inspector.component_parameters.push(tags);
        p.components.push(Component { id: 77, name: "Product Card".into(), root });
        let i = Node::new(Kind::ComponentRef);
        let id = i.id;
        p.pages[0].root.children.push(i);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "component": 77, "parameters": { "title": "Lamp", "count": 3, "tags": ["a", "b"] } })).unwrap();
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("ProductCardWidget(title: 'Lamp', count: 3, tags: <String>['a', 'b']),"), "{code}");
        set(&mut p, json!({ "parameters": { "count": null } })).unwrap();
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("ProductCardWidget(title: 'Lamp', count: 1, tags: <String>['a', 'b']),"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["component"], &view["props"]["parameters"]), (&json!(77), &json!({ "tags": "[\"a\",\"b\"]", "title": "Lamp" })));
        assert!(!view["props"].as_object().unwrap().contains_key("custom_args"), "{view}");
        set(&mut p, json!({ "parameters": null })).unwrap();
        assert!(crate::codegen::page_file(&p, &p.pages[0]).text.contains("ProductCardWidget(title: 'Product', count: 1, tags: <String>[]),"));
        let e = set(&mut p, json!({ "parameters": "x" })).unwrap_err();
        assert!(e.contains("\"parameters\" can't be"), "{e}");
        assert!(set(&mut p, json!({ "component": "Card" })).is_err());
    }
}
