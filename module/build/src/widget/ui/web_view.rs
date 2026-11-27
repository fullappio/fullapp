use crate::core::model::Node;
use super::panel::{Editor, PanelCtx, Row};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::WebView, panel: &PANEL, sections: &[], build: Some(build) };

fn webview_panel(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    super::ff_rows::draw(ui, ctx);
    ui.add_space(2.0);
}
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(webview_panel))];
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::{prim::LeafRule, reserved};
    let (w, h) = reserved::dims(cx, &n.props);
    reserved::painted_sized(cx, n, w, Some(h.unwrap_or(500.0)), LeafRule::Biggest)
}
