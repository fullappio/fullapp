pub(crate) use crate::widget::mouse_region::*;
use crate::core::model::Node;
use super::panel::{Editor, Row};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::MouseRegion, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(|ui, ctx| super::fine::spec(ui, ctx, ROWS)))];
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    let child = super::aspect_ratio::one_child(cx, n);
    crate::render::layout::compose::proxy(&mut cx.tree, crate::render::layout::tree::Paint::None, Some(child), "MouseRegion")
}
