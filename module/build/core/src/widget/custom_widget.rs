use crate::export::codegen::{Gen, pascal};
use crate::core::dart::Call;
use crate::core::model::{Kind, Node, Project, SizeMode, Trigger, VarType};
use serde_json::json;
use super::{PropSpec, PropType, WidgetSpec, from};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::CustomWidget,
    label: "Custom Widget",
    new: |_| {},
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, ind| code(g, n, ind).map_or_else(|| super::Code::Line(MISSING.into()), super::Code::Call),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "A widget of the project's custom code (Custom Code › Widgets), exported as `custom_widgets.<widgetName>(width:, height:, <parameter>: <value>, …)`. `parameters` are the values by parameter name, each the text the panel keeps (\"Rate us\", \"4\", \"true\", \"[\\\"a\\\"]\", \"{{variable}}\"); an Action parameter's value is the trigger (\"On Tap\", \"On Long Press\"…) whose action flow of this widget becomes the callback. The size is the widget's width / height; with enforceWidthAndHeight a Container of that size holds it.",
    props: &PROPS,
    rules,
    icon: super::WidgetIcon::new("widget-lucide", '\u{e29c}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

pub static PROPS: [PropSpec; 3] = [
    PropSpec { name: "widgetName", label: "Custom Widget", ty: PropType::Text, optional: false, help: "the name of the custom code widget (Custom Code › Widgets); one without a definition exports const SizedBox.shrink()",
        binding: None, fields: &["custom_name"], get: |p| json!(p.custom_name()), set: |p, v| { *p.custom_name_mut() = from("widgetName", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "parameters", label: "Parameters", ty: PropType::Object, optional: true,
        help: "the values of the widget's parameters by name, each the text of its value (\"4\", \"true\", \"[\\\"a\\\"]\", \"{{variable}}\"; an Action parameter's is a trigger, \"On Tap\"); an object changes the values it names (null takes one out), null takes them all out",
        binding: None, fields: &["custom_args"], get: super::component_ref::parameters_value, set: |p, v| super::component_ref::set_parameters(p, "parameters", v), ff: None, dart: None },
    PropSpec { name: "enforceWidthAndHeight", label: "Enforce Width and Height", ty: PropType::Bool, optional: false,
        help: "wrap the widget in a Container of its width and height (new widgets: true); off when the widget sizes itself", binding: None,
        fields: &["enforce_custom_widget_dimensions"], get: |p| json!(p.enforce_custom_widget_dimensions()),
        set: |p, v| { *p.enforce_custom_widget_dimensions_mut() = from("enforceWidthAndHeight", v)?; Ok(()) }, ff: None, dart: None },
];

pub fn var_type(arg: &crate::editor::code::custom::Parameter) -> VarType {
    match arg.ty.as_str() {
        "double" => VarType::Double, "int" => VarType::Integer, "bool" => VarType::Boolean, "Color" => VarType::Color, "DateTime" => VarType::DateTime,
        "ImagePath" => VarType::ImagePath, "JSON" | "dynamic" => VarType::Json, _ => VarType::String,
    }
}

pub fn configured(list: &[crate::core::model::Action]) -> usize {
    use crate::core::model::Action;
    let state = |a: &Action| match a { Action::Do(call) if call.kind.starts_with("update_") && call.kind.ends_with("_state") => Some(call.kind.clone()), _ => None };
    let mut n = 0;
    let mut previous: Option<String> = None;
    for a in list {
        if matches!(a, Action::Conditional { .. }) {
            previous = None;
        } else {
            let kind = state(a);
            if kind.is_none() || kind != previous { n += 1; }
            previous = kind;
        }
        n += a.branches().into_iter().map(|b| configured(b)).sum::<usize>();
    }
    n
}

pub const IMPORT: &str = "import '/custom_code/widgets/index.dart' as custom_widgets;";

pub const MISSING: &str = "const SizedBox.shrink(), // Missing custom widget definition";

pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Option<Call> {
    let p = &n.props;
    let project = g.project;
    let file = crate::editor::code::custom::find(project, "Widgets", p.custom_name()).filter(|f| !f.exclude)?;
    let args: Vec<String> = file.parameters.iter().filter(|arg| arg.ty != "Action").filter_map(|arg| {
        let value = p.custom_args().get(&arg.name).map(String::as_str).unwrap_or("");
        if arg.ty == "Icon" {
            let icon_expr = if value.trim().is_empty() {
                "const SizedBox.shrink()".to_string()
            } else if value.contains("{{") {
                let expr = crate::editor::code::custom::argument_dart(value, arg, project);
                format!("((v) => v is Widget ? v : (v is IconData ? Icon(v) : const SizedBox.shrink()))({expr})")
            } else {
                format!("Icon({})", crate::export::codegen::icon(value))
            };
            return Some(format!("{}: {icon_expr}", arg.name));
        }
        if value.trim().is_empty() && has_default(&file.source, &arg.name) { return None; }
        let value = builder_callbacks(g, n, value, project);
        Some(format!("{}: {}", arg.name, crate::editor::code::custom::argument_dart(&value, arg, project)))
    }).collect();
    let width = g.dimension(p, "width", p.width_mode, p.width).unwrap_or("null".into());
    let height = g.dimension(p, "height", p.height_mode, p.height).unwrap_or("null".into());
    let mut call = Call::new(&format!("custom_widgets.{}", pascal(&file.name))).inline(format!("width: {width}")).inline(format!("height: {height}"));
    for arg in args {
        call = call.inline(arg);
    }
    let callbacks: Vec<_> = file.parameters.iter().filter(|arg| arg.ty == "Action").collect();
    if callbacks.is_empty() {
        return Some(call.one_line());
    }
    for arg in callbacks {
        let trigger = p.custom_args().get(&arg.name).and_then(|v| Trigger::from_label(v));
        call = match trigger {
            Some(trigger) => {
                let arguments = callback_arguments(&file.source, &arg.name).join(", ");
                let lines = g.block(ind + 1, |g, at| {
                    g.line(at, &format!("{}: ({arguments}) async {{", arg.name));
                    if let Some(flow) = n.flows.iter().find(|f| f.trigger == trigger) { g.actions(at + 1, &flow.actions); }
                    g.line(at, "},");
                });
                call.arg_block(lines)
            }
            None => call.arg(&arg.name, &format!("({}) async {{}}", callback_arguments(&file.source, &arg.name).iter().enumerate().map(|(i, _)| "_".repeat(i + 1)).collect::<Vec<_>>().join(", "))),
        };
    }
    Some(call)
}

fn has_default(source: &str, name: &str) -> bool {
    regex::Regex::new(&format!(r"\bthis\.{}\s*=[^=]", regex::escape(name))).is_ok_and(|r| r.is_match(source))
}

fn builder_callbacks(g: &Gen, n: &Node, value: &str, project: &crate::core::model::Project) -> String {
    let Some(mut spec) = value.strip_prefix("{{builder:").and_then(|v| v.strip_suffix("}}")).filter(|v| v.contains("{{callback:")).and_then(|j| serde_json::from_str::<serde_json::Value>(j).ok()) else { return value.to_string() };
    let component = spec.get("component").and_then(serde_json::Value::as_u64).and_then(|id| project.components.iter().find(|c| c.id == id));
    let Some(args) = spec.get_mut("args").and_then(serde_json::Value::as_object_mut) else { return value.to_string() };
    for (name, v) in args.iter_mut() {
        let Some(label) = v.as_str().and_then(|s| s.strip_prefix("{{callback:")).and_then(|s| s.strip_suffix("}}")).map(str::to_string) else { continue };
        let names: Vec<String> = component.and_then(|c| c.root.inspector.component_parameters.iter().find(|p| p.name == *name))
            .map(|p| p.action_args.iter().map(|a| crate::export::codegen::camel(&a.name)).collect()).unwrap_or_default();
        let mut child = g.child();
        if let Some(flow) = Trigger::from_label(&label).and_then(|t| n.flows.iter().find(|f| f.trigger == t)) { child.actions(1, &flow.actions); }
        g.imports.borrow_mut().extend(child.imports.borrow().iter().copied());
        if child.uses_state.get() { g.uses_state.set(true); }
        *v = serde_json::Value::String(format!("{{{{dart:({}) async {{\n  if (!context.mounted) return;\n{}}}}}}}", names.join(", "), child.out));
    }
    format!("{{{{builder:{spec}}}}}")
}

pub fn callback_arguments(source: &str, name: &str) -> Vec<String> {
    if let Ok(single) = regex::Regex::new(&format!(r"\b(ValueChanged|ValueSetter)\s*<[^;]*>\s*\??\s+{}\s*;", regex::escape(name))) {
        if single.is_match(source) { return vec!["value".into()]; }
    }
    let Ok(declaration) = regex::Regex::new(&format!(r"Function\s*\(([^()]*)\)\s*\??\s+{}\s*;", regex::escape(name))) else { return vec![] };
    let Some(found) = declaration.captures(source) else { return vec![] };
    found[1].split(',').filter_map(|a| a.trim().trim_start_matches(['{', '[']).trim_end_matches(['}', ']']).split_whitespace().last().map(str::to_string))
        .filter(|a| !a.is_empty()).collect()
}

pub fn enforced_size(g: &Gen, n: &Node) -> Option<String> {
    if n.kind != Kind::CustomWidget || !n.props.enforce_custom_widget_dimensions() {
        return None;
    }
    let p = &n.props;
    let width = g.dimension(p, "width", p.width_mode, p.width).unwrap_or("null".into());
    let height = g.dimension(p, "height", p.height_mode, p.height).unwrap_or("null".into());
    Some(format!("Container(width: {width}, height: {height}, child:"))
}

pub fn callback_triggers(project: &Project, n: &Node) -> Vec<Trigger> {
    if n.kind == Kind::ComponentRef { return super::component_ref::callback_triggers(project, n); }
    if n.kind != Kind::CustomWidget { return vec![]; }
    let Some(file) = crate::editor::code::custom::find(project, "Widgets", n.props.custom_name()) else { return vec![] };
    file.parameters.iter().filter(|p| p.ty == "Action")
        .filter_map(|p| n.props.custom_args().get(&p.name).and_then(|v| Trigger::from_label(v)))
        .collect()
}

pub fn rules(project: &Project, n: &Node) -> Vec<(u8, String)> {
    match crate::editor::code::custom::find(project, "Widgets", n.props.custom_name()) {
        Some(file) if file.exclude => vec![(1, format!("Custom widget '{}' is excluded from compilation: the export leaves an empty space.", file.name))],
        _ => vec![],
    }
}

pub fn missing_definition(project: &Project, n: &Node) -> Option<String> {
    (n.kind == Kind::CustomWidget && crate::editor::code::custom::find(project, "Widgets", n.props.custom_name()).is_none()).then(|| match n.props.custom_name().as_str() {
        "" => "Custom widget has no definition selected: choose one of the project's custom widgets".to_string(),
        name => format!("Custom widget '{name}' has no definition"),
    })
}

pub fn dimension_error(node: &Node) -> Option<&'static str> {
    if node.kind != Kind::CustomWidget || !node.props.enforce_custom_widget_dimensions() {
        return None;
    }
    let unset = |axis: &str, mode: SizeMode| mode == SizeMode::Auto && !node.props.bindings.contains_key(axis) && !node.props.spec.contains_key(&format!("{axis}_null"));
    match (unset("width", node.props.width_mode), unset("height", node.props.height_mode)) {
        (true, true) => Some("Dimensions not specified for custom code widget. Set a width and height, or uncheck 'Enforce Width and Height'."),
        (true, false) => Some("Width not specified for custom code widget. Set a width, or uncheck 'Enforce Width and Height'."),
        (false, true) => Some("Height not specified for custom code widget. Set a height, or uncheck 'Enforce Width and Height'."),
        (false, false) => None,
    }
}
