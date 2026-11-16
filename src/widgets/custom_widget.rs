//! CustomWidget in the widget registry (PLAN_MIGRATION.md, phase 4, family 7): a widget of the project's custom code
//! (Custom Code › Widgets, crate::custom), exported as `custom_widgets.<Name>(width:, height:, <parameter>: <value>, …)`
//! (every page and component file imports `/custom_code/widgets/index.dart` as `custom_widgets`, `IMPORT`). Each value
//! is the text the panel keeps by parameter name (`custom_args`, crate::custom::value_dart); an Action parameter is
//! connected to a trigger whose action flow becomes the callback (`() async {…}`, else `null`), and a flow on On Tap
//! connected so isn't put in a gesture around the widget (`tap_is_a_callback`). With Enforce Width and Height (on for a
//! new one), a `Container(width:, height:)` holds it (`enforced_size`, written by `Gen::node_inner` with the other
//! wrappers). A definition left out of compilation, or none, leaves `const SizedBox.shrink()` and a comment (`MISSING`).
//!
//! Kept as they were (PLAN_MIGRATION.md, bugs): the Container of Enforce Width and Height reads neither % nor a
//! variable (`Container(width: 50.0, …)` around a widget 50 % of the screen wide); a flow connected to a callback other
//! than On Tap is also written in the gesture around the widget.

use super::panel::{Editor, PanelCtx, Row, Section};
use super::{from, PropSpec, PropType, WidgetSpec};
use crate::app::{MUTED, RED};
use crate::codegen::{dim, pascal, Gen};
use crate::dart::Call;
use crate::model::{Kind, Node, Project, SizeMode, Trigger};
use egui::{RichText, Ui};
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::CustomWidget,
    description: "A widget of the project's custom code (Custom Code › Widgets), exported as `custom_widgets.<widgetName>(width:, height:, <parameter>: <value>, …)`. `parameters` are the values by parameter name, each the text the panel keeps (\"Rate us\", \"4\", \"true\", \"[\\\"a\\\"]\", \"{{variable}}\"); an Action parameter's value is the trigger (\"On Tap\", \"On Long Press\"…) whose action flow of this widget becomes the callback. The size is the widget's width / height; with enforceWidthAndHeight a Container of that size holds it.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &SECTIONS,
};

static PROPS: [PropSpec; 3] = [
    // Not `name`: the widget's own name in the tree is the node's.
    PropSpec { name: "widgetName", label: "Custom Widget", ty: PropType::Text, optional: false, help: "the name of the custom code widget (Custom Code › Widgets); one without a definition exports const SizedBox.shrink()",
        binding: None, fields: &["custom_name"], get: |p| json!(p.custom_name), set: |p, v| { p.custom_name = from("widgetName", v)?; Ok(()) } },
    PropSpec { name: "parameters", label: "Parameters", ty: PropType::Object, optional: true,
        help: "the values of the widget's parameters by name, each the text of its value (\"4\", \"true\", \"[\\\"a\\\"]\", \"{{variable}}\"; an Action parameter's is a trigger, \"On Tap\"); an object changes the values it names (null takes one out), null takes them all out",
        binding: None, fields: &["custom_args"], get: super::component_ref::parameters_value, set: |p, v| super::component_ref::set_parameters(p, "parameters", v) },
    PropSpec { name: "enforceWidthAndHeight", label: "Enforce Width and Height", ty: PropType::Bool, optional: false,
        help: "wrap the widget in a Container of its width and height (new widgets: true); off when the widget sizes itself", binding: None,
        fields: &["enforce_custom_widget_dimensions"], get: |p| json!(p.enforce_custom_widget_dimensions),
        set: |p, v| { p.enforce_custom_widget_dimensions = from("enforceWidthAndHeight", v)?; Ok(()) } },
];

/// The Custom Widget Properties section: the widget, its code, its parameters and callbacks.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];

/// "Custom Widget": the Width | Height pair and Enforce Width and Height (the original has no Dimensions section).
static SECTIONS: [Section; 1] = [Section::Titled("Custom Widget", "width height size", &SIZE)];

static SIZE: [Row; 2] = [Row::Editor(Editor::Size), Row::Editor(Editor::Custom(enforce))];

fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, sources) = (ctx.id, ctx.custom_code);
    let p = &mut *ctx.props;
    egui::ComboBox::from_id_salt(("custom_widget", id)).selected_text(&p.custom_name).show_ui(ui, |ui| {
        for file in sources.iter().filter(|f| f.category == "Widgets") { ui.selectable_value(&mut p.custom_name, file.name.clone(), &file.name); }
    });
    if let Some((idx, file)) = sources.iter().enumerate().find(|(_, f)| f.category == "Widgets" && f.name == p.custom_name) {
        if ui.button("</> Open custom widget code").clicked() { ctx.open_custom = Some(idx); }
        let var_names: Vec<_> = ctx.vars.iter().map(|(n, _)| n.clone()).collect();
        crate::custom::arguments_ui(ui, file, &mut p.custom_args, "", &var_names);
        for arg in file.parameters.iter().filter(|arg| arg.ty == "Action") {
            if let Some(trigger) = p.custom_args.get(&arg.name).and_then(|v| Trigger::ALL.iter().copied().find(|t| t.label() == v)) {
                if ui.button(format!("⚡ Edit {} flow", arg.name)).clicked() { ctx.open_flow = Some(trigger); }
            }
        }
    } else { ui.colored_label(RED, "Missing custom widget definition"); }
    ui.label(RichText::new("Use the Actions tab to connect this widget to an action flow. Local Run renders its Dart code.").color(MUTED).size(12.0));
}

fn enforce(ui: &mut Ui, ctx: &mut PanelCtx) {
    ui.checkbox(&mut ctx.props.enforce_custom_widget_dimensions, "Enforce Width and Height")
        .on_hover_text("Wrap this custom widget in a Container with the specified width and height. Disable this when the widget handles its own dimensions.");
}

/// The import every page and component file has.
pub const IMPORT: &str = "import '/custom_code/widgets/index.dart' as custom_widgets;";

/// What stands for a widget whose definition is left out of compilation or missing: it keeps its place, empty.
pub const MISSING: &str = "const SizedBox.shrink(), // Missing custom widget definition";

/// `custom_widgets.<Name>(width:, height:, <parameter>: <value>, …)`, on one line without callbacks; with them, the
/// first line ends after the values and each callback follows (`() async {` and its flow's actions, or `null`). None
/// when the definition is left out of compilation or missing (`MISSING`).
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Option<Call> {
    let p = &n.props;
    let project = g.project;
    let file = crate::custom::find(project, "Widgets", &p.custom_name).filter(|f| !f.exclude)?;
    let args = file.parameters.iter().filter(|arg| arg.ty != "Action").map(|arg| format!("{}: {}", arg.name, crate::custom::value_dart(p.custom_args.get(&arg.name).map(String::as_str).unwrap_or(""), arg, project)));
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
        let trigger = p.custom_args.get(&arg.name).and_then(|v| Trigger::ALL.iter().find(|t| t.label() == v));
        call = match trigger {
            Some(trigger) => {
                let lines = g.block(ind + 1, |g, at| {
                    g.line(at, &format!("{}: () async {{", arg.name));
                    if let Some(flow) = n.flows.iter().find(|f| f.trigger == *trigger) { g.actions(at + 1, &flow.actions); }
                    g.line(at, "},");
                });
                call.arg_block(lines)
            }
            None => call.arg(&arg.name, "null"),
        };
    }
    Some(call)
}

/// Enforce Width and Height (original custom-widget inspector help at 0x41afec0): the first line of the Container
/// holding the widget, `Container(width: …, height: …, child:`, its stored size (null when automatic).
pub fn enforced_size(n: &Node) -> Option<String> {
    if n.kind != Kind::CustomWidget || !n.props.enforce_custom_widget_dimensions {
        return None;
    }
    let width = dim(n.props.width_mode, n.props.width).unwrap_or("null".into());
    let height = dim(n.props.height_mode, n.props.height).unwrap_or("null".into());
    Some(format!("Container(width: {width}, height: {height}, child:"))
}

/// Whether one of the widget's Action parameters is connected to On Tap: its On Tap flow is then that callback, not a
/// gesture around the widget.
pub fn tap_is_a_callback(project: &Project, n: &Node) -> bool {
    n.kind == Kind::CustomWidget
        && crate::custom::find(project, "Widgets", &n.props.custom_name)
            .is_some_and(|file| file.parameters.iter().any(|p| p.ty == "Action" && n.props.custom_args.get(&p.name).is_some_and(|v| v == Trigger::OnTap.label())))
}

/// A custom widget naming no widget of the custom code. crate::custom::project_errors checks it with the project's
/// other custom code (its messages are sorted), so it stays there rather than in the kind's rules.
pub fn missing_definition(project: &Project, n: &Node) -> Option<String> {
    (n.kind == Kind::CustomWidget && crate::custom::find(project, "Widgets", &n.props.custom_name).is_none()).then(|| format!("Custom widget '{}' has no definition", n.props.custom_name))
}

/// Enforce Width and Height without a width or a height (original inspector messages at 0x4090bd0, 0x3e82300 and
/// 0x3cedae0), checked by crate::custom::project_errors.
pub fn dimension_error(node: &Node) -> Option<&'static str> {
    if node.kind != Kind::CustomWidget || !node.props.enforce_custom_widget_dimensions {
        return None;
    }
    match (node.props.width_mode == SizeMode::Auto, node.props.height_mode == SizeMode::Auto) {
        (true, true) => Some("Dimensions not specified for custom code widget. Set a width and height, or uncheck 'Enforce Width and Height'."),
        (true, false) => Some("Width not specified for custom code widget. Set a width, or uncheck 'Enforce Width and Height'."),
        (false, true) => Some("Height not specified for custom code widget. Set a height, or uncheck 'Enforce Width and Height'."),
        (false, false) => None,
    }
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(Kind::CustomWidget).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::PROPS.len());
        assert_eq!((&props["widgetName"]["default"], &props["parameters"]["default"], &props["enforceWidthAndHeight"]["default"]), (&json!(""), &json!({}), &json!(true)));
    }

    /// The agent's widget name, parameter values (a callback connected to a trigger) and Enforce Width and Height reach
    /// the exported call; a wrong value is refused.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = crate::custom::sample_project();
        let w = Node::new(Kind::CustomWidget);
        let id = w.id;
        p.pages[0].root.children.push(w);
        let set = |p: &mut crate::model::Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "widgetName": "WelcomeCard", "parameters": { "caption": "Hi there" }, "width": 120.0, "width_mode": "Fixed", "height": 40.0, "height_mode": "Fixed" })).unwrap();
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Container(width: 120.0, height: 40.0, child:\n") && code.contains("custom_widgets.WelcomeCard(width: 120.0, height: 40.0, caption: 'Hi there'),"), "{code}");
        set(&mut p, json!({ "enforceWidthAndHeight": false, "parameters": { "caption": 7 } })).unwrap();
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(!code.contains("Container(width: 120.0, height: 40.0, child:") && code.contains("custom_widgets.WelcomeCard(width: 120.0, height: 40.0, caption: '7'),"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["widgetName"], &view["props"]["parameters"], &view["props"]["enforceWidthAndHeight"]), (&json!("WelcomeCard"), &json!({ "caption": "7" }), &json!(false)));
        assert!(!view["props"].as_object().unwrap().contains_key("custom_name"), "{view}");
        set(&mut p, json!({ "widgetName": "Gone" })).unwrap();
        assert!(crate::codegen::page_file(&p, &p.pages[0]).text.contains(super::MISSING));
        assert!(set(&mut p, json!({ "enforceWidthAndHeight": "yes" })).is_err());
    }
}
