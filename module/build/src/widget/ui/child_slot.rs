use crate::editor::tone::ff;
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use crate::core::model::{Kind, Node};
use crate::editor::property::row;
use egui::{RichText, Ui};
use super::panel::{Editor, PanelCtx, Row, Section};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::ChildSlot, panel: &[], sections: &SECTIONS, build: Some(build) };

static SECTIONS: [Section; 1] = [Section::Titled("Preview Dimensions", "width height preview", &PREVIEW)];
static PREVIEW: [Row; 1] = [Row::Editor(Editor::Custom(preview))];
fn preview(ui: &mut Ui, ctx: &mut PanelCtx) {
    let p = &mut *ctx.props;
    ui.label(RichText::new(t!("build-panel-child-slot-dimensions-help")).color(color(ui, Role::TextMuted)).size(12.0));
    row(ui, &ff("Width"), |ui| { ui.add(egui::DragValue::new(&mut p.width).range(1.0..=2000.0)); });
    row(ui, &ff("Height"), |ui| { ui.add(egui::DragValue::new(&mut p.height).range(1.0..=2000.0)); });
}
pub fn panel(editor: &mut crate::editor::Editor, ui: &mut Ui) {
    let theme = editor.project.theme.clone();
    let q = editor.prop_query.clone();
    let Some(mut n_part) = editor.selected_node_mut() else { return };
    let n = &mut *n_part;
    let mut bindings = n.props.bindings.clone();
    let mut ctx = PanelCtx { kind: Kind::ChildSlot, id: n.id, props: &mut n.props, theme: &theme, bindings: &mut bindings, choices: &[], assets: &[], custom_icons: &[],
        spacing_tokens: &[], children: &n.children, media_directory: std::path::Path::new(""), imported: None, undone: false,
        testing_key: &mut n.inspector.testing_key, query: &q, components: &[], paginated: false, index_host: None, name: "", columns: None, select_parent: false, vars: &[],
        custom_code: &[], component_definitions: &[], component_arguments: &mut n.inspector.component_arguments, open_custom: None, open_flow: None, flows: &[] };
    super::panel::draw_sections(ui, &q, SPEC.sections, &mut ctx);
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::{compose, prim::LeafRule, reserved, Size};
    let p = &n.props;
    let filled = cx.components.last().and_then(|s| s.slots.iter().find(|(name, _)| *name == *p.label())).and_then(|(_, slot)| slot.children.first().cloned());
    match filled {
        Some(content) => cx.child(&content),
        None if cx.mode == crate::render::layout::Mode::Builder => reserved::painted_leaf(cx, n, LeafRule::Fixed(Size::new(p.width as f64, p.height as f64))),
        None => compose::sized_box_shrink(&mut cx.tree, None),
    }
}
