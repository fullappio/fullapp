use crate::core::model::Node;
use super::panel::{Editor, Row};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::Stack, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(crate::editor::property::layout_props::stack))];
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::compose::{self, ContainerSpec};
    use crate::render::layout::geom::Alignment;
    use crate::render::layout::prim::StackSpec;
    let p = &n.props;
    let children = cx.children(n);
    let spec = StackSpec { alignment: Alignment::new(p.align().x as f64, p.align().y as f64), ..StackSpec::default() };
    let stack = compose::stack(&mut cx.tree, spec, &children);
    let width = (!p.bindings.contains_key("width")).then(|| cx.dimension(p, "width", p.width_mode, p.width)).flatten();
    let height = (!p.bindings.contains_key("height")).then(|| cx.dimension(p, "height", p.height_mode, p.height)).flatten();
    if width.is_none() && height.is_none() {
        return stack;
    }
    compose::container(&mut cx.tree, ContainerSpec { width, height, child: Some(stack), ..ContainerSpec::default() })
}
