pub(crate) use crate::widget::youtube_player::*;
use crate::core::model::Node;
use super::panel::{Editor, PanelCtx, Row};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::YoutubePlayer, panel: &PANEL, sections: &[], build: Some(build) };

fn youtube_panel(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    super::ff_rows::draw(ui, ctx);
    ui.add_space(2.0);
}
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(youtube_panel))];
impl crate::render::layout::prim::CustomBox for YoutubeBox {
    fn name(&self) -> &'static str {
        "RenderAspectRatio"
    }
    fn dry_layout(&self, c: crate::render::layout::Constraints) -> crate::render::layout::Size {
        let ratio = if c.max_w > c.max_h { self.screen } else { 16.0 / 9.0 };
        crate::render::layout::prim::basic::apply_aspect_ratio(ratio, c)
    }
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::{compose, prim::Prim, reserved};
    let (w, h) = reserved::dims(cx, &n.props);
    let screen = cx.media.size.w / cx.media.size.h.max(1.0);
    let player = compose::single(&mut cx.tree, Prim::Custom(std::rc::Rc::new(YoutubeBox { screen })), None, "AspectRatio");
    let player = reserved::painted(cx, n, player, 0);
    compose::sized_box(&mut cx.tree, w, h, Some(player))
}
