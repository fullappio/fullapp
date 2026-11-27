use crate::model::Node;
use super::panel::{Editor, Row};

pub(crate) static SPEC: crate::widgets::ui::WidgetUi = crate::widgets::ui::WidgetUi { kind: crate::model::Kind::Stack, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(crate::layout_props::stack))];
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose::{self, ContainerSpec};
    use crate::layout::geom::Alignment;
    use crate::layout::prim::StackSpec;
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
