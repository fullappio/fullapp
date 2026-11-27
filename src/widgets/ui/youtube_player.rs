pub(crate) use crate::widgets::youtube_player::*;
use crate::model::Node;
use super::panel::{Editor, PanelCtx, Row};

pub(crate) static SPEC: crate::widgets::ui::WidgetUi = crate::widgets::ui::WidgetUi { kind: crate::model::Kind::YoutubePlayer, panel: &PANEL, sections: &[], build: Some(build) };

fn youtube_panel(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    super::ff_rows::draw(ui, ctx);
    ui.add_space(2.0);
}
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(youtube_panel))];
impl crate::layout::prim::CustomBox for YoutubeBox {
    fn name(&self) -> &'static str {
        "RenderAspectRatio"
    }
    fn dry_layout(&self, c: crate::layout::Constraints) -> crate::layout::Size {
        let ratio = if c.max_w > c.max_h { self.screen } else { 16.0 / 9.0 };
        crate::layout::prim::basic::apply_aspect_ratio(ratio, c)
    }
}
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::{compose, prim::Prim, reserved};
    let (w, h) = reserved::dims(cx, &n.props);
    let screen = cx.media.size.w / cx.media.size.h.max(1.0);
    let player = compose::single(&mut cx.tree, Prim::Custom(std::rc::Rc::new(YoutubeBox { screen })), None, "AspectRatio");
    let player = reserved::painted(cx, n, player, 0);
    compose::sized_box(&mut cx.tree, w, h, Some(player))
}
