//! ComponentRef in the widget registry (PLAN_MIGRATION.md, phase 4, family 7): an instance of one of the project's
//! components, `<Name>Widget(…)` with an argument per parameter of the component. A parameter's value is the panel's
//! input (`inspector.component_arguments`, a literal or a variable), else the value an import left in `custom_args`,
//! else the parameter's default; a Child Widget parameter gets the widget filling the instance's slot of that name (a
//! PlaceholderWidget child, crate::widgets::child_slot::sync_child_slots), or `const SizedBox.shrink()`. Every page file imports
//! every component (`import`), a component file those its tree places (codegen::component_file).
//!
//! The component being generated (`codegen::Gen::component`, which Execute Callback reads) belongs to the
//! component's own file, not to its instances: it stays in crate::codegen (page.rs).
//!
//! The widget filling a slot is written at the instance's depth; an Action parameter is connected to a trigger whose flow
//! becomes its callback (not a gesture around the instance). A deleted component is written
//! `const SizedBox.shrink() /* Missing component <id> */` (`missing`; it was `MissingWidget()`, a class that doesn't
//! exist).

use super::panel::{Editor, PanelCtx, Row};
use super::{from, PropSpec, PropType, WidgetSpec};
use crate::codegen::{camel, list_literal, state_literal, Gen};
use crate::dart::Call;
use crate::model::{Component, Kind, Node, Project, WidgetProps, VarType};
use egui::{RichText, Ui};
use serde_json::{json, Value};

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
    panel: &PANEL,
    sections: &SECTIONS,
    build: Some(build),
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e915}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

/// A custom code widget's or a component instance's parameter values (stored `custom_args`), as the agent reads them:
/// the text of each value by parameter name.
pub fn parameters_value(p: &WidgetProps) -> Value {
    json!(p.custom_args())
}

/// Parameter values from the agent: an object changes the parameters it names (a text as it is, another value as its
/// JSON text: `4`, `true`, `["a","b"]`; null takes the value out), null takes them all out.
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

static PROPS: [PropSpec; 2] = [
    PropSpec { name: "component", label: "Component", ty: PropType::Integer, optional: false, help: "the id of the component placed (0 or a deleted one: an empty placeholder)", binding: None,
        fields: &["component"], get: |p| json!(p.component()), set: |p, v| { *p.component_mut() = from("component", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "parameters", label: "Parameters", ty: PropType::Object, optional: true,
        help: "values of the component's parameters as an import leaves them, by parameter name, each the text of its value (\"12\", \"true\", \"[\\\"a\\\"]\", \"{{variable}}\"); the panel's inputs (inspector.component_arguments) win over them; an object changes the values it names (null takes one out), null takes them all out",
        binding: None, fields: &["custom_args"], get: parameters_value, set: |p, v| set_parameters(p, "parameters", v), ff: None, dart: None },
];

/// The Component Properties section (04-…-rightpanel.png): Update Page on Changes, Use Hero Animation, Unique Key
/// (Optional). Then the Component Parameters section (`SECTIONS`). The component placed isn't chosen here, as in
/// FlutterFlow (the agent's `component` prop, the palette).
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(properties))];

static SECTIONS: [super::panel::Section; 1] = [super::panel::Section::Titled("Component Parameters", "parameters arguments values", &PARAMETERS)];
static PARAMETERS: [Row; 1] = [Row::Editor(Editor::Custom(panel))];

/// The instance's settings kept in its fields (`inspector.widget_fields`): Update Page on Changes, Use Hero Animation,
/// Unique Key (an import's « dynamicComponentKey »).
pub const UPDATE_PAGE: &str = "update_page_on_changes";
pub const HERO: &str = "use_hero_animation";
pub const UNIQUE_KEY: &str = "unique_key";

fn properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    for (key, label) in [(UPDATE_PAGE, "Update Page on Changes"), (HERO, "Use Hero Animation")] {
        let mut on = ctx.fields.get(key).is_some_and(|input| input.value == "true");
        if crate::right::switch_line(ui, label, false, &mut on).changed() {
            if on { ctx.fields.insert(key.into(), crate::bindings::Input::literal(VarType::Boolean, "true")); } else { ctx.fields.remove(key); }
        }
    }
    ui.label(RichText::new("Unique Key (Optional)").color(crate::app::MUTED).size(12.5));
    let mut input = ctx.fields.get(UNIQUE_KEY).cloned().unwrap_or_else(|| crate::bindings::Input::literal(VarType::String, ""));
    let before = input.clone();
    match input.variable.clone() {
        Some(binding) => {
            let chip = crate::bindings::chip(ui, ("unique_key", ctx.id), crate::bindings::type_glyph(VarType::String, false), &crate::bindings::describe(&binding), true);
            if chip.removed { input.variable = None; }
        }
        None => { ui.add(egui::TextEdit::singleline(&mut input.value).desired_width(f32::INFINITY).min_size(egui::vec2(0.0, 30.0)).vertical_align(egui::Align::Center)); }
    }
    if input != before {
        if input.variable.is_none() && input.value.is_empty() { ctx.fields.remove(UNIQUE_KEY); } else { ctx.fields.insert(UNIQUE_KEY.into(), input); }
    }
}

/// The Component Parameters section: the component's parameters but the Child Widget ones, in their order.
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let id = ctx.id;
    let p = &mut *ctx.props;
    if let Some(component) = ctx.component_definitions.iter().find(|component| component.id == p.component()) {
        for variable in component.root.inspector.component_parameters.iter().filter(|v| v.ty != VarType::ChildWidget) {
            // An Action parameter is connected to a trigger whose action flow becomes the callback (as a custom
            // widget's); one set from a variable keeps its editor.
            if variable.ty == VarType::Action && ctx.component_arguments.get(&variable.name).is_none_or(|input| input.variable.is_none()) {
                action_parameter_ui(ui, id, variable, ctx.component_arguments, p.custom_args().get(&variable.name).map(String::as_str));
                continue;
            }
            // The value an import left (custom_args) is the one exported until the panel gives one: it's shown.
            crate::inspector::component_parameter_ui(ui, variable, ctx.component_arguments, ctx.choices, p.custom_args().get(&variable.name).map(String::as_str));
        }
    } else {
        ui.colored_label(crate::app::RED, "Missing component");
    }
}

/// An Action parameter: "<name> [Action]" and the trigger (On Tap, On Long Press…) whose flow is its callback, "Not
/// connected" for none (stored once chosen, as a literal of the parameter's arguments).
fn action_parameter_ui(ui: &mut Ui, id: u64, variable: &crate::model::Variable, arguments: &mut std::collections::BTreeMap<String, crate::bindings::Input>, imported: Option<&str>) {
    use crate::model::Trigger;
    ui.label(RichText::new(crate::inspector::component_parameter_title(variable)).color(crate::app::MUTED).size(12.5));
    let current = arguments.get(&variable.name).map(|input| input.value.clone()).or_else(|| imported.map(str::to_string)).unwrap_or_default();
    let shown = Trigger::from_label(&current).map(|t| t.label()).unwrap_or("Not connected");
    let mut chosen = shown.to_string();
    egui::ComboBox::from_id_salt(("cr_action", id, variable.name.as_str())).selected_text(shown).show_ui(ui, |ui| {
        ui.selectable_value(&mut chosen, "Not connected".to_string(), "Not connected");
        // The gestures, then one callback trigger per Action parameter (an import connects each to its own).
        // Only once an import connected one (the menu is the original's otherwise).
        let imported = arguments.values().any(|input| matches!(Trigger::from_label(&input.value), Some(Trigger::Callback(_))));
        let callbacks = if imported { arguments.values().filter(|input| input.ty == VarType::Action).count() } else { 0 };
        for trigger in Trigger::ALL.into_iter().chain(Trigger::callbacks(callbacks)) { ui.selectable_value(&mut chosen, trigger.label().to_string(), trigger.label()); }
    });
    if chosen != shown {
        let value = if chosen == "Not connected" { String::new() } else { chosen };
        arguments.insert(variable.name.clone(), crate::bindings::Input::literal(VarType::Action, value));
    }
}

/// The trigger an Action parameter of the instance is connected to: the panel's (`component_arguments`), else the value
/// an import left (`custom_args`); None for a variable or nothing.
fn action_trigger(n: &Node, v: &crate::model::Variable) -> Option<crate::model::Trigger> {
    let value = match n.inspector.component_arguments.get(&v.name) {
        Some(input) if input.variable.is_some() => return None,
        Some(input) => input.value.clone(),
        None => n.props.custom_args().get(&v.name).cloned()?,
    };
    crate::model::Trigger::from_label(&value)
}

/// The triggers the instance's Action parameters are connected to: their flows are the callbacks, not gestures around it
/// (crate::widgets::custom_widget::callback_triggers).
pub fn callback_triggers(project: &Project, n: &Node) -> Vec<crate::model::Trigger> {
    let Some(component) = project.component(n.props.component()) else { return vec![] };
    component.root.inspector.component_parameters.iter().filter(|v| v.ty == VarType::Action).filter_map(|v| action_trigger(n, v)).collect()
}

/// `<Name>Widget(<parameter>: <value>, …)` for a call written at `ind` (_generateChildSlotParamsCode 0x188e10 for the
/// Child Widget parameters): each slot's widget is written first, at the instance's depth, and given as it is. On one
/// line, unless an Action parameter is connected to a trigger: its flow is then the callback (`(<arguments>) async {…}`,
/// one argument a line).
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Option<Call> {
    let p = &n.props;
    // A deleted component: `missing` instead.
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
            // A typed value is written as a value of the parameter's type: an import may have kept it as text
            // (VocoStar's Header: `clean: 'true'` for a Boolean, `amount: '500000'` for a Double didn't compile).
            match &input.variable {
                // A number or a Boolean passed to a String parameter: FlutterFlow writes it converted (VocoStar's
                // `textRight: userCredits`, an int, didn't compile).
                Some(b) if v.ty == VarType::String && !v.is_list && bound_scalar(b, project).is_some_and(|t| matches!(t, VarType::Integer | VarType::Double | VarType::Boolean)) =>
                    format!("({}).toString()", crate::inspector::input_dart(input, project)),
                // A list read from a generated item's field or a widget's state (written as a text when the binding is
                // typed as one item): each of its items of the parameter's type (Landing Page's BTDropdown `options`,
                // `varlist['options']`, was given as a String).
                Some(b) if v.is_list && matches!(b.source, crate::bindings::Source::DynamicItem | crate::bindings::Source::WidgetState) => {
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
                    format!("((({}) as List?)?.map((e) => {element}).toList() ?? [])", crate::inspector::input_dart(&whole, project))
                }
                Some(_) => crate::inspector::input_dart(input, project),
                None if v.is_list => list_literal(v.ty, &input.value),
                // A text: in the app's language (AppLocalizations) when the project is translated.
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

/// The type of a variable an argument is bound to, when it is one value (not a list).
fn bound_scalar(b: &crate::bindings::Binding, project: &crate::model::Project) -> Option<VarType> {
    // The variable's own type: an import types the binding as the parameter (String) it is passed to.
    let declared = crate::bindings::declared(project, b);
    if declared.is_some_and(|v| v.is_list) || !b.operation.is_empty() { return None; }
    declared.map(|v| v.ty).or(b.ty)
}

/// An instance of a deleted component (the project lists the error, `missing_component`): a placeholder that compiles,
/// `const SizedBox.shrink()` and a comment naming the component (its id, all that is left of it), as a missing custom
/// widget (custom_widget::MISSING); a block comment, so that it stays one expression in a slot of another instance.
pub fn missing(n: &Node) -> String {
    format!("const SizedBox.shrink() /* Missing component {} */,", n.props.component())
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
pub fn import(names: &crate::codegen::Names, component: &Component) -> String {
    format!("import '/{}';\n", names.component_path(&component.name))
}

/// A component instance whose component was deleted. `project_issues` checks it at its place (after the missing
/// action, before the Visibility variable), so it stays there rather than in the kind's rules.
pub fn missing_component(p: &Project, n: &Node) -> Option<(u8, String)> {
    (n.kind == Kind::ComponentRef && p.component(n.props.component()).is_none()).then(|| (2, "A component instance points to a deleted component".into()))
}

/// _orphanedChildSlotErrors (0x13f546c): the instance's slots whose Child Widget parameter is gone (severity, message,
/// the slot's id), at their place in `project_issues` (after the Visibility variable).
pub fn orphaned_slots(p: &Project, n: &Node, page: &str) -> Vec<(u8, String, u64)> {
    let mut v = vec![];
    if n.kind == Kind::ComponentRef {
        if let Some(component) = p.component(n.props.component()) {
            let names = crate::widgets::child_slot::child_slot_names(component);
            for slot in n.children.iter().filter(|c| c.kind == Kind::PlaceholderWidget && !names.contains(&c.name)) {
                v.push((2, format!("Component \"{}\" on {} references child widget slot \"{}\" that no longer exists.", component.name, page, slot.name), slot.id));
            }
        }
    }
    v
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5, step 7): `<Component>Widget(…)` builds the
/// component's own tree (`codegen::component_file`: its root with its wrappers), laid out here by the new engine in
/// the instance's place, with the instance's arguments as the component's parameters (as `Renderer::with_component`
/// gives them) and its filled slots for the `ChildSlot`s. A deleted component (or one inside itself) is `const
/// SizedBox.shrink()`; the editor shows it as the old « Missing component » box (120 × 40, reserved).
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::build::{BuildCx, ComponentScope};
    use crate::layout::{compose, prim::LeafRule, reserved, Size};
    let id = n.props.component();
    let project = cx.project;
    let component = project.component(id).filter(|_| !cx.components.iter().any(|s| s.component == id));
    let Some(component) = component else {
        if cx.mode == crate::layout::Mode::Builder {
            return reserved::painted_leaf(cx, n, LeafRule::Fixed(Size::new(120.0, 40.0)));
        }
        return compose::sized_box_shrink(&mut cx.tree, None);
    };
    // The parameters' values in the caller's scope (Renderer::with_component).
    let mut runtime = cx.rt.clone();
    for parameter in &component.root.inspector.component_parameters {
        // An item of a generated list without data on the canvas (a list from a query, Meal Planner's diets): the builder
        // shows the component's own label for it (« [dietType] »), as FlutterFlow's canvas does.
        let input = n.inspector.component_arguments.get(&parameter.name);
        if !cx.preview() && input.is_some_and(|i| i.value.is_empty() && i.variable.as_deref().is_some_and(|b| b.source == crate::bindings::Source::DynamicItem
            && crate::variable_sources::evaluate(b, Some(project), cx.rt, cx.viewport(), cx.dark).is_none_or(|v| v.trim().is_empty()))) {
            runtime.constants.insert(format!("component.{id}.parameter.{}", parameter.name), format!("[{}]", parameter.name));
            continue;
        }
        let value = n.inspector.component_arguments.get(&parameter.name)
            .and_then(|input| match &input.variable {
                Some(_) if !cx.preview() && input.value.starts_with('[') && input.value.ends_with(']') => Some(input.value.clone()),
                Some(binding) => {
                    let value = crate::variable_sources::evaluate(binding, Some(project), cx.rt, cx.viewport(), cx.dark);
                    // App state never set: the app's initial value (0 for a number), as for a widget's own bindings
                    // (`BuildCx::resolved`): VocoStar's credits passed to ButtonSettingsLarge showed nothing.
                    let unset = value.as_deref().is_none_or(|v| v.trim().is_empty());
                    match project.app_state.iter().find(|v| v.name == binding.name) {
                        Some(variable) if cx.preview() && unset && binding.source == crate::bindings::Source::AppState && binding.operation.is_empty() => Some(crate::render::initial_value(variable)),
                        _ => value,
                    }
                }
                None => Some(cx.rt.resolve(&input.value)),
            })
            .unwrap_or_else(|| parameter.default.clone());
        runtime.constants.insert(format!("component.{id}.parameter.{}", parameter.name), value);
    }
    let slots = n.children.iter().filter(|c| c.kind == Kind::PlaceholderWidget).map(|c| (c.name.clone(), c.clone())).collect();
    // The component's tree goes into the same box tree, through a context lent the instance's runtime.
    let mut sub = BuildCx::new(project, &runtime, cx.media, cx.platform, cx.mode, cx.dark, cx.text, cx.ctx.clone());
    sub.time = cx.time;
    sub.anim_t0 = cx.anim_t0;
    sub.tree = std::mem::replace(&mut cx.tree, crate::layout::BoxTree::new());
    sub.nodes = std::mem::take(&mut cx.nodes);
    sub.special = std::mem::take(&mut cx.special);
    sub.scrolls = std::mem::take(&mut cx.scrolls);
    sub.parts = std::mem::take(&mut cx.parts);
    sub.depth = cx.depth;
    sub.in_component = cx.in_component.or(Some(id));
    sub.components = std::mem::take(&mut cx.components);
    sub.components.push(ComponentScope { component: id, slots });
    let root = sub.child(&component.root);
    sub.components.pop();
    cx.tree = sub.tree;
    cx.nodes = sub.nodes;
    cx.special = sub.special;
    cx.scrolls = sub.scrolls;
    cx.parts = sub.parts;
    cx.components = sub.components;
    root
}

#[cfg(test)]
mod tests {
    use crate::model::{Component, Kind, Node, Project, VarType, Variable};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::ComponentRef).unwrap();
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
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("ProductCard(title: 'Lamp', count: 3, tags: <String>['a', 'b']),"), "{code}");
        set(&mut p, json!({ "parameters": { "count": null } })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("ProductCard(title: 'Lamp', count: 1, tags: <String>['a', 'b']),"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["component"], &view["props"]["parameters"]), (&json!(77), &json!({ "tags": "[\"a\",\"b\"]", "title": "Lamp" })));
        assert!(!view["props"].as_object().unwrap().contains_key("custom_args"), "{view}");
        set(&mut p, json!({ "parameters": null })).unwrap();
        assert!(crate::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("ProductCard(title: 'Product', count: 1, tags: <String>[]),"));
        let e = set(&mut p, json!({ "parameters": "x" })).unwrap_err();
        assert!(e.contains("\"parameters\" can't be"), "{e}");
        assert!(set(&mut p, json!({ "component": "Card" })).is_err());
    }

    /// An Action parameter connected to a trigger exports that flow as its callback (not as a gesture around the
    /// instance); the widget filling a slot is written at the instance's depth.
    #[test]
    fn action_parameters_and_slots_export() {
        use crate::model::{Action, ActionFlow, Trigger};
        let mut p = Project::blank("Instances");
        let mut root = Node::new(Kind::Column);
        let mut on_buy = Variable::new("onBuy", VarType::Action, "");
        on_buy.action_args = vec![Variable::new("count", VarType::Integer, "")];
        root.inspector.component_parameters = vec![on_buy, Variable::new("content", VarType::ChildWidget, "")];
        p.components.push(Component { id: 77, name: "Product Card".into(), root });
        let mut i = Node::new(Kind::ComponentRef);
        *i.props.component_mut() = 77;
        i.inspector.component_arguments.insert("onBuy".into(), crate::bindings::Input::literal(VarType::Action, "On Long Press"));
        i.flows.push(ActionFlow { trigger: Trigger::OnLongPress, actions: vec![Action::ShowSnackBar { message: "Bought".into(), millis: 4000 }] });
        let mut slot = Node::new(Kind::PlaceholderWidget);
        slot.name = "content".into();
        let mut inside = Node::new(Kind::Text);
        *inside.props.text_mut() = "Inside".into();
        slot.children.push(inside);
        i.children.push(slot);
        p.pages[0].root.children.push(i);
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("onBuy: (count) async {") && code.contains("Bought") && !code.contains("onLongPress:"), "{code}");
        let line = code.lines().find(|l| l.trim_start().starts_with("content: Text('Inside',")).unwrap_or_else(|| panic!("{code}"));
        let depth = line.len() - line.trim_start().len();
        let next = code.lines().skip_while(|l| !l.trim_start().starts_with("content: Text('Inside',")).nth(1).unwrap();
        assert!(next.len() - next.trim_start().len() > depth, "{code}");
    }

    /// A widget painted in its box inside a component (conception § 3.18, the content of a package widget) gets the
    /// instance's values: its node is resolved in the runtime of the instance (its parameters), not the page's.
    #[test]
    fn painted_content_reads_the_instance_runtime() {
        use crate::layout::build::Special;
        use crate::layout::{BuildCx, Constraints, Edges, Media, Mode, Platform, Size};
        let mut p = Project::blank("Instances");
        let mut root = Node::new(Kind::Column);
        root.inspector.component_parameters = vec![Variable::new("site", VarType::String, "https://default.test")];
        let mut web = Node::new(Kind::WebView);
        web.props.bindings.insert("label".into(), serde_json::from_value(json!({ "source": "ComponentParameter", "name": "site", "ty": "String", "page": 78 })).unwrap());
        root.children.push(web);
        p.components.push(Component { id: 78, name: "Site".into(), root });
        let mut i = Node::new(Kind::ComponentRef);
        *i.props.component_mut() = 78;
        i.inspector.component_arguments.insert("site".into(), crate::bindings::Input::literal(VarType::String, "https://instance.test"));
        p.pages[0].root.children.push(i);
        let rt = crate::canvas::editor_runtime(&p);
        let engine = crate::layout::text::fixed::FixedTextEngine;
        let media = Media { size: Size::new(300.0, 800.0), padding: Edges::ZERO, text_scale: 1.0 };
        let mut cx = BuildCx::new(&p, &rt, media, Platform::Android, Mode::Exact, false, &engine, egui::Context::default());
        let page_root = p.pages[0].root.clone();
        let top = crate::layout::wrap::node(&mut cx, &page_root, false).unwrap();
        crate::layout::layout_root(&mut cx.tree, top, Constraints::loose(Size::new(300.0, 800.0)));
        let painted: Vec<String> = cx.special.values().filter_map(|s| match s {
            Special::Paint(n, _) if n.kind == Kind::WebView => Some(n.props.label().clone()),
            _ => None,
        }).collect();
        assert_eq!(painted, ["https://instance.test"]);
    }
}
