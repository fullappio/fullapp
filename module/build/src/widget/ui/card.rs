use crate::core::model::Node;
use super::panel::{Editor, Row};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::Card, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(crate::editor::property::layout_props::card))];
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::compose::{self, MaterialSpec};
    let p = &n.props;
    let child = match n.children.first() {
        Some(c) => {
            let b = cx.child(c);
            Some(if p.padding != [0.0; 4] { compose::padding(&mut cx.tree, crate::render::layout::wrap::edges(p.padding), Some(b)) } else { b })
        }
        None if cx.mode == crate::render::layout::Mode::Builder => Some(compose::leaf(&mut cx.tree, crate::render::layout::prim::LeafRule::Fixed(crate::render::layout::Size::new(100.0, 100.0)))),
        None => None,
    };
    let fill = cx.color(p.fill());
    let radius = Some(super::container::radii(p));
    let material = compose::material(&mut cx.tree, MaterialSpec { color: fill, elevation: p.elevation() as f64, radius, clip: true, ..MaterialSpec::default() }, child);
    let b = compose::padding(&mut cx.tree, crate::render::layout::Edges::all(4.0), Some(material));
    cx.tree.node_mut(b).origin.flutter = "Card";
    b
}
