pub(crate) use crate::widget::component_ref::*;
use crate::core::model::{Kind, Node, VarType};
use egui::{RichText, Ui};
use super::panel::{Editor, PanelCtx, Row};
use crate::editor::tone::ff;
use fullapp_i18n::t;
use fullapp_theme::{color, Role};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::ComponentRef, panel: &PANEL, sections: &SECTIONS, build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(properties))];
static SECTIONS: [super::panel::Section; 1] = [super::panel::Section::Titled("Component Parameters", "parameters arguments values", &PARAMETERS)];
static PARAMETERS: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
fn properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    for (key, label) in [(UPDATE_PAGE, "Update Page on Changes"), (HERO, "Use Hero Animation")] {
        let mut on = ctx.field(key).is_some_and(|input| input.value == "true");
        if crate::editor::property::switch_line(ui, &ff(label), false, &mut on).changed() {
            if on { ctx.set_field(key, crate::core::bindings::Input::literal(VarType::Boolean, "true")); } else { ctx.remove_field(key); }
        }
    }
    let tint = color(ui, Role::TextMuted);
    ui.label(RichText::new(ff("Unique Key (Optional)")).color(tint).size(12.5));
    let mut input = ctx.field(UNIQUE_KEY).unwrap_or_else(|| crate::core::bindings::Input::literal(VarType::String, ""));
    let before = input.clone();
    match input.variable.clone() {
        Some(binding) => {
            let chip = crate::core::bindings::chip(ui, ("unique_key", ctx.id), crate::core::bindings::type_glyph(VarType::String, false), &crate::core::bindings::describe(&binding), true);
            if chip.removed { input.variable = None; }
        }
        None => { ui.add(egui::TextEdit::singleline(&mut input.value).desired_width(f32::INFINITY).min_size(egui::vec2(0.0, 30.0)).vertical_align(egui::Align::Center)); }
    }
    if input != before {
        if input.variable.is_none() && input.value.is_empty() { ctx.remove_field(UNIQUE_KEY); } else { ctx.set_field(UNIQUE_KEY, input); }
    }
}
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let id = ctx.id;
    let p = &mut *ctx.props;
    if let Some(component) = ctx.component_definitions.iter().find(|component| component.id == p.component()) {
        for variable in component.root.inspector.component_parameters.iter().filter(|v| v.ty != VarType::ChildWidget) {
            if variable.ty == VarType::Action && ctx.component_arguments.get(&variable.name).is_none_or(|input| input.variable.is_none()) {
                action_parameter_ui(ui, id, variable, ctx.component_arguments, p.custom_args().get(&variable.name).map(String::as_str));
                continue;
            }
            crate::editor::property::inspector::component_parameter_ui(ui, variable, ctx.component_arguments, ctx.choices, p.custom_args().get(&variable.name).map(String::as_str));
        }
    } else {
        let tint = color(ui, Role::BuildEditorRed);
        ui.colored_label(tint, t!("build-panel-component-ref-missing-component"));
    }
}
fn action_parameter_ui(ui: &mut Ui, id: u64, variable: &crate::core::model::Variable, arguments: &mut std::collections::BTreeMap<String, crate::core::bindings::Input>, imported: Option<&str>) {
    use crate::core::model::Trigger;
    let tint = color(ui, Role::TextMuted);
    ui.label(RichText::new(crate::editor::property::inspector::component_parameter_title(variable)).color(tint).size(12.5));
    let current = arguments.get(&variable.name).map(|input| input.value.clone()).or_else(|| imported.map(str::to_string)).unwrap_or_default();
    let shown = Trigger::from_label(&current).map(|t| t.label()).unwrap_or("Not connected");
    let mut chosen = shown.to_string();
    egui::ComboBox::from_id_salt(("cr_action", id, variable.name.as_str())).selected_text(ff(shown)).show_ui(ui, |ui| {
        let unconnected = "Not connected";
        ui.selectable_value(&mut chosen, unconnected.to_string(), ff(unconnected));
        let imported = arguments.values().any(|input| matches!(Trigger::from_label(&input.value), Some(Trigger::Callback(_))));
        let callbacks = if imported { arguments.values().filter(|input| input.ty == VarType::Action).count() } else { 0 };
        for trigger in Trigger::ALL.into_iter().chain(Trigger::callbacks(callbacks)) { ui.selectable_value(&mut chosen, trigger.label().to_string(), ff(&trigger.label())); }
    });
    if chosen != shown {
        let value = if chosen == "Not connected" { String::new() } else { chosen };
        arguments.insert(variable.name.clone(), crate::core::bindings::Input::literal(VarType::Action, value));
    }
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::build::{BuildCx, ComponentScope};
    use crate::render::layout::{compose, prim::LeafRule, reserved, Size};
    let id = n.props.component();
    let project = cx.project;
    let component = project.component(id).filter(|_| !cx.components.iter().any(|s| s.component == id));
    let Some(component) = component else {
        if cx.mode == crate::render::layout::Mode::Builder {
            return reserved::painted_leaf(cx, n, LeafRule::Fixed(Size::new(120.0, 40.0)));
        }
        return compose::sized_box_shrink(&mut cx.tree, None);
    };
    let mut runtime = cx.rt.clone();
    for parameter in &component.root.inspector.component_parameters {
        let input = n.inspector.component_arguments.get(&parameter.name);
        if !cx.preview() && input.is_some_and(|i| i.value.is_empty() && i.variable.as_deref().is_some_and(|b| b.source == crate::core::bindings::Source::DynamicItem
            && crate::editor::data::variable_sources::evaluate(b, Some(project), cx.rt, cx.viewport(), cx.dark).is_none_or(|v| v.trim().is_empty()))) {
            runtime.constants.insert(format!("component.{id}.parameter.{}", parameter.name), format!("[{}]", parameter.name));
            continue;
        }
        let value = n.inspector.component_arguments.get(&parameter.name)
            .and_then(|input| match &input.variable {
                Some(_) if !cx.preview() && input.value.starts_with('[') && input.value.ends_with(']') => Some(input.value.clone()),
                Some(binding) => {
                    let value = crate::editor::data::variable_sources::evaluate(binding, Some(project), cx.rt, cx.viewport(), cx.dark);
                    let unset = value.as_deref().is_none_or(|v| v.trim().is_empty());
                    match project.app_state.iter().find(|v| v.name == binding.name) {
                        Some(variable) if cx.preview() && unset && binding.source == crate::core::bindings::Source::AppState && binding.operation.is_empty() => Some(crate::render::initial_value(variable)),
                        _ => value,
                    }
                }
                None => Some(cx.rt.resolve(&input.value)),
            })
            .unwrap_or_else(|| parameter.default.clone());
        runtime.constants.insert(format!("component.{id}.parameter.{}", parameter.name), value);
    }
    let slots = n.children.iter().filter(|c| c.kind == Kind::PlaceholderWidget).map(|c| (c.name.clone(), c.clone())).collect();
    let mut sub = BuildCx::new(project, &runtime, cx.media, cx.platform, cx.mode, cx.dark, cx.text, cx.ctx.clone());
    sub.time = cx.time;
    sub.anim_t0 = cx.anim_t0;
    sub.tree = std::mem::replace(&mut cx.tree, crate::render::layout::BoxTree::new());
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
    use crate::core::model::{Component, Kind, Node, Project, VarType, Variable};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::ComponentRef).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::PROPS.len());
        assert_eq!((&props["component"]["default"], &props["parameters"]["default"], &props["parameters"]["type"]), (&json!(0), &json!({}), &json!("object")));
        assert!(schema["description"].as_str().unwrap().contains("component_arguments"), "{schema}");
    }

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
        let set = |p: &mut Project, props: Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "component": 77, "parameters": { "title": "Lamp", "count": 3, "tags": ["a", "b"] } })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("ProductCard(title: 'Lamp', count: 3, tags: <String>['a', 'b']),"), "{code}");
        set(&mut p, json!({ "parameters": { "count": null } })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("ProductCard(title: 'Lamp', count: 1, tags: <String>['a', 'b']),"), "{code}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["component"], &view["props"]["parameters"]), (&json!(77), &json!({ "tags": "[\"a\",\"b\"]", "title": "Lamp" })));
        assert!(!view["props"].as_object().unwrap().contains_key("custom_args"), "{view}");
        set(&mut p, json!({ "parameters": null })).unwrap();
        assert!(crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("ProductCard(title: 'Product', count: 1, tags: <String>[]),"));
        let e = set(&mut p, json!({ "parameters": "x" })).unwrap_err();
        assert!(e.contains("\"parameters\" can't be"), "{e}");
        assert!(set(&mut p, json!({ "component": "Card" })).is_err());
    }

    #[test]
    fn action_parameters_and_slots_export() {
        use crate::core::model::{Action, ActionFlow, Trigger};
        let mut p = Project::blank("Instances");
        let mut root = Node::new(Kind::Column);
        let mut on_buy = Variable::new("onBuy", VarType::Action, "");
        on_buy.action_args = vec![Variable::new("count", VarType::Integer, "")];
        root.inspector.component_parameters = vec![on_buy, Variable::new("content", VarType::ChildWidget, "")];
        p.components.push(Component { id: 77, name: "Product Card".into(), root });
        let mut i = Node::new(Kind::ComponentRef);
        *i.props.component_mut() = 77;
        i.inspector.component_arguments.insert("onBuy".into(), crate::core::bindings::Input::literal(VarType::Action, "On Long Press"));
        i.flows.push(ActionFlow { trigger: Trigger::OnLongPress, actions: vec![Action::ShowSnackBar { message: "Bought".into(), millis: 4000 }] });
        let mut slot = Node::new(Kind::PlaceholderWidget);
        slot.name = "content".into();
        let mut inside = Node::new(Kind::Text);
        *inside.props.text_mut() = "Inside".into();
        slot.children.push(inside);
        i.children.push(slot);
        p.pages[0].root.children.push(i);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("onBuy: (count) async {") && code.contains("Bought") && !code.contains("onLongPress:"), "{code}");
        let line = code.lines().find(|l| l.trim_start().starts_with("content: Text('Inside',")).unwrap_or_else(|| panic!("{code}"));
        let depth = line.len() - line.trim_start().len();
        let next = code.lines().skip_while(|l| !l.trim_start().starts_with("content: Text('Inside',")).nth(1).unwrap();
        assert!(next.len() - next.trim_start().len() > depth, "{code}");
    }

    #[test]
    fn painted_content_reads_the_instance_runtime() {
        use crate::render::layout::build::Special;
        use crate::render::layout::{BuildCx, Constraints, Edges, Media, Mode, Platform, Size};
        let mut p = Project::blank("Instances");
        let mut root = Node::new(Kind::Column);
        root.inspector.component_parameters = vec![Variable::new("site", VarType::String, "https://default.test")];
        let mut web = Node::new(Kind::WebView);
        web.props.bindings.insert("label".into(), serde_json::from_value(json!({ "source": "ComponentParameter", "name": "site", "ty": "String", "page": 78 })).unwrap());
        root.children.push(web);
        p.components.push(Component { id: 78, name: "Site".into(), root });
        let mut i = Node::new(Kind::ComponentRef);
        *i.props.component_mut() = 78;
        i.inspector.component_arguments.insert("site".into(), crate::core::bindings::Input::literal(VarType::String, "https://instance.test"));
        p.pages[0].root.children.push(i);
        let rt = crate::editor::canvas::editor_runtime(&p);
        let engine = crate::render::layout::text::fixed::FixedTextEngine;
        let media = Media { size: Size::new(300.0, 800.0), padding: Edges::ZERO, text_scale: 1.0 };
        let mut cx = BuildCx::new(&p, &rt, media, Platform::Android, Mode::Exact, false, &engine, egui::Context::default());
        let page_root = p.pages[0].root.clone();
        let top = crate::render::layout::wrap::node(&mut cx, &page_root, false).unwrap();
        crate::render::layout::layout_root(&mut cx.tree, top, Constraints::loose(Size::new(300.0, 800.0)));
        let painted: Vec<String> = cx.special.values().filter_map(|s| match s {
            Special::Paint(n, _) if n.kind == Kind::WebView => Some(n.props.label().clone()),
            _ => None,
        }).collect();
        assert_eq!(painted, ["https://instance.test"]);
    }
}
