use crate::core::model::Node;
use egui::Ui;
use super::panel::{Editor, PanelCtx, Row};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::DragTarget, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| super::draggable::type_and_value(ui, lay, ctx, None));
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::compose;
    use crate::render::layout::tree::{Border, Decoration};
    let p = &n.props;
    let child = match n.children.first() {
        Some(c) => cx.child(c),
        None => {
            let decoration = Decoration { border: Some(Border::all(1.0, cx.color(p.border_color()))), border_radius: Some([p.radius() as f64; 4]), ..Decoration::default() };
            compose::container(&mut cx.tree, compose::ContainerSpec { height: Some(p.height as f64), decoration: Some(decoration), ..Default::default() })
        }
    };
    compose::proxy(&mut cx.tree, crate::render::layout::tree::Paint::None, Some(child), "DragTarget")
}
