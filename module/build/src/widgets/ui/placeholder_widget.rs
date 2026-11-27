use crate::model::Node;
use crate::right::color_field;
use egui::Ui;
use super::panel::{Editor, PanelCtx, Row};

pub(crate) static SPEC: crate::widgets::ui::WidgetUi = crate::widgets::ui::WidgetUi { kind: crate::model::Kind::PlaceholderWidget, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (k, id, theme) = (ctx.kind, ctx.id, ctx.theme);
    let p = &mut *ctx.props;
    crate::bindings::row(ui, "Color", k, id, ctx.bindings, ctx.choices, |ui| color_field(ui, ("ph", id), p.color_mut(), theme, false));
}
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    match n.children.first() {
        Some(c) => cx.child(c),
        None => crate::layout::compose::container(&mut cx.tree, Default::default()),
    }
}
