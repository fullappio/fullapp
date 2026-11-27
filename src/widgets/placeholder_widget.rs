//! PlaceholderWidget in the widget registry (PLAN_MIGRATION.md, phase 4, family 7): an empty place that holds one
//! widget (FFPlaceholderWidgetClass): a page of a TabBar, a PageView or a Carousel, a branch of a ConditionalBuilder, a
//! Child Widget slot of a component instance (named after the parameter, crate::widgets::component_ref). Its code is its
//! child's, or `Container()` when empty (PlaceholderWidgetCodeGen 0x46b140); the widgets holding it write it through
//! `Gen::node` like any child, except an instance, which gives its slots' children as arguments. Its colour is the
//! dotted box the canvas draws while it is empty.

use super::panel::{Editor, PanelCtx, Row};
use super::{color_from, color_value, PropSpec, PropType, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node};
use crate::right::color_field;
use egui::Ui;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::PlaceholderWidget,
    label: "Placeholder",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, ind| { code(g, n, ind); super::Code::Written },
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "An empty place holding one widget (PlaceholderWidget): a page of a TabBar, PageView or Carousel, a branch of a ConditionalBuilder, a Child Widget slot of a component instance (named after the parameter). Exported as its child, or Container() when empty; `color` is the empty box's on the canvas, not exported.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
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
    // FFPlaceholderWidgetClass: a page slot of a TabBar, PageView or Carousel; it
    // shows its one child, or Container() when empty (PlaceholderWidgetCodeGen 0x46b140).
    p.width_mode = SizeMode::Fill;
    p.height_mode = SizeMode::Fill;
    *p.color_mut() = ColorRef::theme("Secondary Text");
}

static PROPS: [PropSpec; 1] = [
    PropSpec { name: "color", label: "Color", ty: PropType::Color, optional: true, help: "the colour of the empty box on the canvas; not exported; null: none", binding: Some("color"),
        fields: &["color"], get: |p| color_value(p.color()), set: |p, v| { *p.color_mut() = color_from("color", v)?; Ok(()) }, ff: None, dart: None },
];

/// The Placeholder Properties section: Color ⚙.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];

fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (k, id, theme) = (ctx.kind, ctx.id, ctx.theme);
    let p = &mut *ctx.props;
    crate::bindings::row(ui, "Color", k, id, ctx.bindings, ctx.choices, |ui| color_field(ui, ("ph", id), p.color_mut(), theme, false));
}

/// The child's code, or `Container(),` when empty.
pub fn code(g: &mut Gen, n: &Node, ind: usize) {
    match n.children.first() {
        Some(c) => g.node(c, ind),
        None => g.call(&Call::new("Container").one_line(), ind),
    }
}

/// `code()` lowered: the child as it is, or an empty `Container()` (`LimitedBox(0, 0)` › `ConstrainedBox.expand`).
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    match n.children.first() {
        Some(c) => cx.child(c),
        None => crate::layout::compose::container(&mut cx.tree, Default::default()),
    }
}

#[cfg(test)]
mod tests {
    use crate::model::{ColorRef, Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::PlaceholderWidget).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::PROPS.len());
        assert_eq!((&props["color"]["default"], &props["color"]["bindable"]), (&json!("Secondary Text"), &json!("color")));
    }

    /// The agent's colour reaches the slot (not its code: a child's, or Container()); a wrong value is refused.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Slots");
        let slot = Node::new(Kind::PlaceholderWidget);
        let id = slot.id;
        p.pages[0].root.children.push(slot);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "color": "#123456" })).unwrap();
        assert_eq!(*p.pages[0].root.find(id).unwrap().props.color(), ColorRef::Custom([0x12, 0x34, 0x56, 0xFF]));
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("          children: <Widget>[\n            Container(),\n          ],"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!(&view["props"]["color"], &json!("#123456"));
        set(&mut p, json!({ "color": null })).unwrap();
        assert_eq!(*p.pages[0].root.find(id).unwrap().props.color(), ColorRef::None);
        assert!(set(&mut p, json!({ "color": 3 })).is_err());
    }
}
