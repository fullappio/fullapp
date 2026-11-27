use crate::export::codegen::{Gen, camel, list_literal, state_literal};
use crate::core::dart::Call;
use crate::core::model::{Component, Kind, Node, Project, VarType, WidgetProps};
use serde_json::{Value, json};
use super::{PropSpec, PropType, WidgetSpec, from};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::ComponentRef,
    label: "Component",
    new: |_| {},
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, ind| code(g, n, ind).map_or_else(|| super::Code::Line(missing(n)), super::Code::Call),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "An instance of one of the project's components (ComponentRef), exported as `<Name>Widget(<parameter>: <value>, …)`. `component` is the component's id. The values the properties panel gives its parameters are the stored `inspector.component_arguments` (keyed by parameter name, each an input: a literal or a variable), which win over `parameters`; a parameter given neither takes its default. A Child Widget parameter is filled by the instance's PlaceholderWidget child named after it (one is kept per Child Widget parameter); an empty one is `const SizedBox.shrink()`.",
    props: &PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e915}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[super::Field::own(UPDATE_PAGE, "Update Page on Changes", crate::core::model::VarType::Boolean, "false"), super::Field::own(HERO, "Use Hero Animation", crate::core::model::VarType::Boolean, "false"),
        super::Field::own(UNIQUE_KEY, "Unique Key", crate::core::model::VarType::String, "")],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

pub fn parameters_value(p: &WidgetProps) -> Value {
    json!(p.custom_args())
}

pub fn set_parameters(p: &mut WidgetProps, name: &str, v: Value) -> Result<(), String> {
    match v {
        Value::Null => p.custom_args_mut().clear(),
        Value::Object(values) => {
            for (key, value) in values {
                match value {
                    Value::Null => { p.custom_args_mut().remove(&key); }
                    Value::String(s) => { p.custom_args_mut().insert(key, s); }
                    other => { p.custom_args_mut().insert(key, other.to_string()); }
                }
            }
        }
        other => return Err(format!("\"{name}\" can't be {other}")),
    }
    Ok(())
}

pub(crate) static PROPS: [PropSpec; 2] = [
    PropSpec { name: "component", label: "Component", ty: PropType::Integer, optional: false, help: "the id of the component placed (0 or a deleted one: an empty placeholder)", binding: None,
        fields: &["component"], get: |p| json!(p.component()), set: |p, v| { *p.component_mut() = from("component", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "parameters", label: "Parameters", ty: PropType::Object, optional: true,
        help: "values of the component's parameters as an import leaves them, by parameter name, each the text of its value (\"12\", \"true\", \"[\\\"a\\\"]\", \"{{variable}}\"); the panel's inputs (inspector.component_arguments) win over them; an object changes the values it names (null takes one out), null takes them all out",
        binding: None, fields: &["custom_args"], get: parameters_value, set: |p, v| set_parameters(p, "parameters", v), ff: None, dart: None },
];

pub const UPDATE_PAGE: &str = "update_page_on_changes";

pub const HERO: &str = "use_hero_animation";

pub const UNIQUE_KEY: &str = "unique_key";

fn action_trigger(n: &Node, v: &crate::core::model::Variable) -> Option<crate::core::model::Trigger> {
    let value = match n.inspector.component_arguments.get(&v.name) {
        Some(input) if input.variable.is_some() => return None,
        Some(input) => input.value.clone(),
        None => n.props.custom_args().get(&v.name).cloned()?,
    };
    crate::core::model::Trigger::from_label(&value)
}

pub fn callback_triggers(project: &Project, n: &Node) -> Vec<crate::core::model::Trigger> {
    let Some(component) = project.component(n.props.component()) else { return vec![] };
    component.root.inspector.component_parameters.iter().filter(|v| v.ty == VarType::Action).filter_map(|v| action_trigger(n, v)).collect()
}

pub(crate) fn code(g: &mut Gen, n: &Node, ind: usize) -> Option<Call> {
    let p = &n.props;
    let name = g.project.component(p.component())?.name.clone();
    let mut filled = std::collections::HashMap::new();
    for slot in n.children.iter().filter(|c| c.kind == Kind::PlaceholderWidget) {
        if let Some(content) = slot.children.first() {
            let start = g.out.len();
            g.node(content, ind + 1);
            let code = g.out.split_off(start);
            filled.insert(slot.name.clone(), code.trim().trim_end_matches(',').to_string());
        }
    }
    let project = g.project;
    let parameters = project.component(p.component()).map(|c| c.root.inspector.component_parameters.clone()).unwrap_or_default();
    let callbacks = parameters.iter().any(|v| v.ty == VarType::Action && action_trigger(n, v).is_some());
    let mut call = Call::new(&g.names.component_class(&name));
    if !callbacks { call = call.one_line(); }
    for v in &parameters {
        if v.ty == VarType::Action {
            if let Some(trigger) = action_trigger(n, v) {
                let arguments = v.action_args.iter().map(|a| camel(&a.name)).collect::<Vec<_>>().join(", ");
                let lines = g.block(ind + 1, |g, at| {
                    g.line(at, &format!("{}: ({arguments}) async {{", camel(&v.name)));
                    if let Some(flow) = n.flows.iter().find(|f| f.trigger == trigger) { g.actions(at + 1, &flow.actions); }
                    g.line(at, "},");
                });
                call = call.arg_block(lines);
                continue;
            }
        }
        let value = if v.ty == VarType::ChildWidget {
            filled.get(&v.name).cloned().unwrap_or_else(|| "const SizedBox.shrink()".into())
        } else if let Some(input) = n.inspector.component_arguments.get(&v.name) {
            match &input.variable {
                Some(b) if v.ty == VarType::String && !v.is_list && bound_scalar(b, project).is_some_and(|t| matches!(t, VarType::Integer | VarType::Double | VarType::Boolean)) =>
                    format!("({}).toString()", crate::editor::property::inspector::input_dart(input, project)),
                Some(b) if v.is_list && matches!(b.source, crate::core::bindings::Source::DynamicItem | crate::core::bindings::Source::WidgetState) => {
                    let mut raw = (**b).clone();
                    raw.ty = Some(VarType::Json);
                    let mut whole = input.clone();
                    whole.variable = Some(Box::new(raw));
                    let element = match v.ty {
                        VarType::String | VarType::ImagePath | VarType::VideoPath | VarType::AudioPath => "e.toString()",
                        VarType::Integer => "(e as num).toInt()",
                        VarType::Double => "(e as num).toDouble()",
                        VarType::Boolean => "e == true",
                        _ => "e",
                    };
                    format!("((({}) as List?)?.map((e) => {element}).toList() ?? [])", crate::editor::property::inspector::input_dart(&whole, project))
                }
                Some(_) => crate::editor::property::inspector::input_dart(input, project),
                None if v.is_list => list_literal(v.ty, &input.value),
                None if v.ty == VarType::String => crate::localization::expression(project, &input.value),
                None => state_literal(v.ty, &input.value),
            }
        } else {
            let input = p.custom_args().get(&v.name).map(String::as_str).unwrap_or(&v.default);
            if v.is_list { list_literal(v.ty, input) } else { state_literal(v.ty, input) }
        };
        call = call.arg(&camel(&v.name), value);
    }
    Some(call)
}

fn bound_scalar(b: &crate::core::bindings::Binding, project: &crate::core::model::Project) -> Option<VarType> {
    let declared = crate::core::bindings::declared(project, b);
    if declared.is_some_and(|v| v.is_list) || !b.operation.is_empty() { return None; }
    declared.map(|v| v.ty).or(b.ty)
}

pub fn missing(n: &Node) -> String {
    format!("const SizedBox.shrink() /* Missing component {} */,", n.props.component())
}

pub(crate) fn default_args(component: &Component) -> String {
    component.root.inspector.component_parameters.iter().map(|v| {
        if v.ty == VarType::ChildWidget {
            return format!("{}: const SizedBox.shrink()", camel(&v.name));
        }
        format!("{}: {}", camel(&v.name), if v.is_list { list_literal(v.ty, &v.default) } else { state_literal(v.ty, &v.default) })
    }).collect::<Vec<_>>().join(", ")
}

pub fn import(names: &crate::export::codegen::Names, component: &Component) -> String {
    format!("import '/{}';\n", names.component_path(&component.name))
}

pub fn missing_component(p: &Project, n: &Node) -> Option<(u8, String)> {
    (n.kind == Kind::ComponentRef && p.component(n.props.component()).is_none()).then(|| (2, "A component instance points to a deleted component".into()))
}

pub fn orphaned_slots(p: &Project, n: &Node, page: &str) -> Vec<(u8, String, u64)> {
    let mut v = vec![];
    if n.kind == Kind::ComponentRef {
        if let Some(component) = p.component(n.props.component()) {
            let names = crate::widget::child_slot::child_slot_names(component);
            for slot in n.children.iter().filter(|c| c.kind == Kind::PlaceholderWidget && !names.contains(&c.name)) {
                v.push((2, format!("Component \"{}\" on {} references child widget slot \"{}\" that no longer exists.", component.name, page, slot.name), slot.id));
            }
        }
    }
    v
}
