pub(crate) use crate::widgets::mouse_region::*;
use crate::model::Node;
use super::panel::{Editor, Row};

pub(crate) static SPEC: crate::widgets::ui::WidgetUi = crate::widgets::ui::WidgetUi { kind: crate::model::Kind::MouseRegion, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(|ui, ctx| super::fine::spec(ui, ctx, ROWS)))];
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    let child = super::aspect_ratio::one_child(cx, n);
    crate::layout::compose::proxy(&mut cx.tree, crate::layout::tree::Paint::None, Some(child), "MouseRegion")
}
