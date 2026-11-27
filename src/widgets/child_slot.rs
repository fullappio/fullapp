//! ChildSlot in the widget registry (PLAN_MIGRATION.md, phase 4, family 7): where a component shows one of its Child
//! Widget parameters (FFChildSlotClass), written `widget.<parameter> ?? const SizedBox.shrink()` in the component's file
//! (ChildSlotCodeGen.internalGenerateCode 0x430ae4). Its Preview Dimensions are the size the editor draws it while
//! nothing fills it (the widget's width / height); the component's Child Widget parameters are
//! child_slot_names (the data model, shared with the instances and the tree).
//!
//! A ChildSlot whose parameter is gone (the project lists the error) writes only `const SizedBox.shrink()`, what it
//! shows without a value (it was written `widget.<name> ?? …`, a field the component's class no longer has).

use super::panel::{Editor, PanelCtx, Row, Section};
use super::{from, PropSpec, PropType, WidgetSpec};
use crate::app::MUTED;
use crate::codegen::camel;
use crate::model::{Component, Kind, Node};
use crate::right::row;
use egui::{RichText, Ui};
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::ChildSlot,
    label: "ChildSlot",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Line(format!("{},", code(g.project, n))),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "Where a component shows one of its Child Widget parameters (ChildSlot), only in a component: `widget.<parameterName> ?? const SizedBox.shrink()`. Its preview size in the component editor is the widget's width / height (100 × 100 when new).",
    props: &PROPS,
    rules: super::no_rules,
    panel: &[],
    sections: &SECTIONS,
    build: Some(build),
    icon: super::WidgetIcon::new("material", '\u{e1a9}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    // FFChildSlotClass.defaultProto (0xee2a90): "Preview Dimensions" width and height
    // (defaultChildSlotPlaceholderDimensions 0x5560dc, boxed Doubles: estimated).
    p.width_mode = SizeMode::Fixed;
    p.width = 100.0;
    p.height_mode = SizeMode::Fixed;
    p.height = 100.0;
}

static PROPS: [PropSpec; 1] = [
    // Not `label` / `name`: the stored `label` holds it, the node's name is the tree's.
    PropSpec { name: "parameterName", label: "Parameter", ty: PropType::Text, optional: false, help: "the component's Child Widget parameter it shows", binding: None,
        fields: &["label"], get: |p| json!(p.label()), set: |p, v| { *p.label_mut() = from("parameterName", v)?; Ok(()) }, ff: None, dart: None },
];

/// FFChildSlotClass.internalPropertyEditors (0xce0940): "Preview Dimensions".
static SECTIONS: [Section; 1] = [Section::Titled("Preview Dimensions", "width height preview", &PREVIEW)];

static PREVIEW: [Row; 1] = [Row::Editor(Editor::Custom(preview))];

fn preview(ui: &mut Ui, ctx: &mut PanelCtx) {
    let p = &mut *ctx.props;
    ui.label(RichText::new("Dimensions of the placeholder shown in the component editor").color(MUTED).size(12.0));
    row(ui, "Width", |ui| { ui.add(egui::DragValue::new(&mut p.width).range(1.0..=2000.0)); });
    row(ui, "Height", |ui| { ui.add(egui::DragValue::new(&mut p.height).range(1.0..=2000.0)); });
}

/// A ChildSlot's panel, in place of the whole panel: its sections only.
pub fn panel(editor: &mut crate::editor::Editor, ui: &mut Ui) {
    let theme = editor.project.theme.clone();
    let q = editor.prop_query.clone();
    let Some(mut n_part) = editor.selected_node_mut() else { return };
    let n = &mut *n_part;
    let mut bindings = n.props.bindings.clone();
    let mut ctx = PanelCtx { kind: Kind::ChildSlot, id: n.id, props: &mut n.props, theme: &theme, bindings: &mut bindings, choices: &[], assets: &[], custom_icons: &[],
        spacing_tokens: &[], fields: &mut n.inspector.widget_fields, children: &n.children, media_directory: std::path::Path::new(""), imported: None, undone: false,
        testing_key: &mut n.inspector.testing_key, query: &q, components: &[], paginated: false, index_host: None, name: "", columns: None, select_parent: false, vars: &[],
        custom_code: &[], component_definitions: &[], component_arguments: &mut n.inspector.component_arguments, open_custom: None, open_flow: None, flows: &[] };
    super::panel::draw_sections(ui, &q, SPEC.sections, &mut ctx);
}

/// `widget.<parameter> ?? const SizedBox.shrink()`: a nullable parameter without a default child. A slot of a component
/// that no longer has its parameter (`orphaned`, an error the project lists) writes only what it shows without a value:
/// the class has no such field.
pub fn code(project: &crate::model::Project, n: &Node) -> String {
    let fallback = "const SizedBox.shrink()";
    // Outside a component (on a page: the agent's tools or a file can put one there) there is no `widget.<parameter>`:
    // it was written `widget. ?? …`, which didn't compile.
    let owner = project.components.iter().find(|c| c.root.find(n.id).is_some());
    if owner.is_none_or(|c| !child_slot_names(c).contains(n.props.label())) {
        return fallback.into();
    }
    format!("widget.{} ?? {fallback}", camel(n.props.label()))
}

/// _orphanedChildSlotErrors (0x13f546c): the component's ChildSlots whose parameter is gone. `project_issues` checks
/// them at their place (after the inspector's project errors), so they stay there rather than in the kind's rules.
pub fn orphaned(component: &Component) -> Vec<(u8, String)> {
    let mut v = vec![];
    let names = child_slot_names(component);
    component.root.walk(&mut |n| {
        if n.kind == Kind::ChildSlot && !names.contains(n.props.label()) {
            v.push((2, format!("Child Widget \"{}\" references a parameter that no longer exists. Delete this node or re-add the parameter.", n.props.label())));
        }
    });
    v
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5, step 7): `widget.<slot> ?? const
/// SizedBox.shrink()`: inside an instance (`ComponentScope`), the widget its slot is filled with; else nothing. The
/// editor shows an unfilled slot at its Preview Dimensions (`widgets::platform_paint`).
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::{compose, prim::LeafRule, reserved, Size};
    let p = &n.props;
    let filled = cx.components.last().and_then(|s| s.slots.iter().find(|(name, _)| *name == *p.label())).and_then(|(_, slot)| slot.children.first().cloned());
    match filled {
        Some(content) => cx.child(&content),
        None if cx.mode == crate::layout::Mode::Builder => reserved::painted_leaf(cx, n, LeafRule::Fixed(Size::new(p.width as f64, p.height as f64))),
        None => compose::sized_box_shrink(&mut cx.tree, None),
    }
}

#[cfg(test)]
mod tests {
    use crate::model::{Component, Kind, Node, Project, VarType, Variable};
    use serde_json::{json, Value};

    /// A ChildSlot on a page (no component's parameter to show) was written `widget. ?? const SizedBox.shrink()`.
    #[test]
    fn a_child_slot_outside_a_component_compiles() {
        let mut p = Project::blank("Slot");
        let slot = Node::new(Kind::ChildSlot);
        p.pages[0].root.children.push(slot.clone());
        assert_eq!(super::code(&p, &slot), "const SizedBox.shrink()");
    }

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::ChildSlot).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::PROPS.len());
        assert_eq!(&props["parameterName"]["default"], &json!(""));
    }

    /// The agent's parameter name reaches the component's code and the agent's view; a wrong value is refused.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Slots");
        let mut root = Node::new(Kind::Column);
        root.inspector.component_parameters.push(Variable::new("footer area", VarType::ChildWidget, ""));
        let slot = Node::new(Kind::ChildSlot);
        let id = slot.id;
        root.children.push(slot);
        p.components.push(Component { id: 5, name: "Shell".into(), root });
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "Shell".into(), widget_id: id, props });
        set(&mut p, json!({ "parameterName": "footer area" })).unwrap();
        let code = crate::codegen::widgets_component_file(&p, &p.components[0]).text;
        assert!(code.contains("widget.footerArea ?? const SizedBox.shrink(),"), "{code}");
        let view = crate::ai_builder::compact_node(p.components[0].root.find(id).unwrap());
        assert_eq!(&view["props"]["parameterName"], &json!("footer area"));
        assert!(!view["props"].as_object().unwrap().contains_key("label"), "{view}");
        assert!(set(&mut p, json!({ "parameterName": 3 })).is_err());
    }
}

/// The Child Widget parameters of a component, in order.
pub fn child_slot_names(component: &crate::model::Component) -> Vec<String> {
    component.root.inspector.component_parameters.iter().filter(|v| v.ty == crate::model::VarType::ChildWidget).map(|v| v.name.clone()).collect()
}

/// Every instance of a component holds one PlaceholderWidget per Child Widget parameter,
/// named after it (addChildSlotPlaceholders 0x54fb74); missing ones are added, existing
/// ones and their contents are kept.
pub fn child_slots_missing(project: &crate::model::Project) -> bool {
    let slots: std::collections::HashMap<u64, Vec<String>> = project.components.iter().map(|c| (c.id, child_slot_names(c))).collect();
    let mut missing = false;
    let mut visit = |n: &Node| {
        if n.kind == Kind::ComponentRef {
            missing |= slots.get(&n.props.component()).into_iter().flatten().any(|name| !n.children.iter().any(|c| c.kind == Kind::PlaceholderWidget && c.name == *name));
        }
    };
    for root in project.pages.iter().map(|p| &p.root).chain(project.components.iter().map(|c| &c.root)) {
        root.walk(&mut visit);
    }
    missing
}

pub fn sync_child_slots(project: &mut crate::model::Project) {
    let slots: std::collections::HashMap<u64, Vec<String>> = project.components.iter().map(|c| (c.id, child_slot_names(c))).collect();
    let mut visit = |n: &mut Node| {
        if n.kind != Kind::ComponentRef {
            return;
        }
        for name in slots.get(&n.props.component()).into_iter().flatten() {
            if !n.children.iter().any(|c| c.kind == Kind::PlaceholderWidget && c.name == *name) {
                let mut slot = Node::new(Kind::PlaceholderWidget);
                slot.name = name.clone();
                n.children.push(slot);
            }
        }
    };
    for page in &mut project.pages {
        page.root.walk_mut(&mut visit);
    }
    for comp in &mut project.components {
        comp.root.walk_mut(&mut visit);
    }
}
