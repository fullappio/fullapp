use crate::core::model::Node;
use crate::editor::property::color_field;
use egui::Ui;
use super::panel::{Editor, PanelCtx, Row};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::PlaceholderWidget, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (k, id, theme) = (ctx.kind, ctx.id, ctx.theme);
    let p = &mut *ctx.props;
    crate::core::bindings::row(ui, "Color", k, id, ctx.bindings, ctx.choices, |ui| color_field(ui, ("ph", id), p.color_mut(), theme, false));
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    match n.children.first() {
        Some(c) => cx.child(c),
        None => crate::render::layout::compose::container(&mut cx.tree, Default::default()),
    }
}
