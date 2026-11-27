pub(crate) use crate::widget::animation::*;
use crate::core::model::Node;
use super::panel::{Editor, Row};

pub(crate) static LOTTIE: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::LottieAnimation, panel: &PANEL, sections: &[], build: Some(build_lottie) };
pub(crate) static RIVE: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::RiveAnimation, panel: &PANEL, sections: &[], build: Some(build_rive) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(super::ff_rows::draw))];
impl crate::render::layout::prim::CustomBox for LottieBox {
    fn name(&self) -> &'static str {
        "RenderLottie"
    }
    fn dry_layout(&self, c: crate::render::layout::Constraints) -> crate::render::layout::Size {
        let c = crate::render::layout::Constraints::tight_for(self.w, self.h).enforce(c);
        c.constrain_size_and_attempt_to_preserve_aspect_ratio(crate::render::layout::Size::new(200.0, 200.0))
    }
}
pub fn build_lottie(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::{compose, prim::Prim, reserved};
    let p = &n.props;
    let (w, h) = (reserved::sheet_dim(cx, p, n.kind, "w"), reserved::sheet_dim(cx, p, n.kind, "h"));
    let path = cx.rt.resolve(&path(p, n.kind));
    if cx.preview() && crate::render::lottie::load(&cx.ctx, &path).is_none() && crate::render::lottie::failed(&path) {
        let message = lottie_error(p, n.kind, &path);
        let painter = reserved::error_painter(cx, message);
        let b = compose::leaf(&mut cx.tree, crate::render::layout::prim::LeafRule::Biggest);
        cx.special.insert(b, crate::render::layout::build::Special::Sketch(painter));
        return compose::sized_box(&mut cx.tree, w, h, Some(b));
    }
    let b = compose::single(&mut cx.tree, Prim::Custom(std::rc::Rc::new(LottieBox { w, h })), None, "RenderLottie");
    reserved::painted(cx, n, b, 0)
}
pub fn build_rive(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::{compose, prim::LeafRule, reserved};
    let p = &n.props;
    let (width, height) = (reserved::sheet_dim(cx, p, n.kind, "w"), reserved::sheet_dim(cx, p, n.kind, "h"));
    let rive = reserved::painted_leaf(cx, n, LeafRule::Biggest);
    compose::container(&mut cx.tree, compose::ContainerSpec { width, height, child: Some(rive), ..Default::default() })
}
