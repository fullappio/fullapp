use crate::model::Node;
use super::panel::{Editor, Row};

pub(crate) static SPEC: crate::widgets::ui::WidgetUi = crate::widgets::ui::WidgetUi { kind: crate::model::Kind::PdfViewer, panel: &PANEL, sections: &SECTIONS, build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
static PROXY: [Row; 1] = [Row::Editor(Editor::Custom(proxy_panel))];
static SECTIONS: [super::panel::Section; 1] = [super::panel::Section::Titled("Proxy Settings", "proxy custom url prefix", &PROXY)];
fn panel(ui: &mut egui::Ui, ctx: &mut super::panel::PanelCtx) { super::ff_rows::group(ui, ctx, 0); }
fn proxy_panel(ui: &mut egui::Ui, ctx: &mut super::panel::PanelCtx) { super::ff_rows::group(ui, ctx, 1); }
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::{prim::LeafRule, reserved};
    let (w, h) = reserved::dims(cx, &n.props);
    reserved::painted_sized(cx, n, w, h, LeafRule::Biggest)
}
