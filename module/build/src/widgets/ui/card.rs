use crate::model::Node;
use super::panel::{Editor, Row};

pub(crate) static SPEC: crate::widgets::ui::WidgetUi = crate::widgets::ui::WidgetUi { kind: crate::model::Kind::Card, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(crate::layout_props::card))];
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose::{self, MaterialSpec};
    let p = &n.props;
    let child = match n.children.first() {
        Some(c) => {
            let b = cx.child(c);
            Some(if p.padding != [0.0; 4] { compose::padding(&mut cx.tree, crate::layout::wrap::edges(p.padding), Some(b)) } else { b })
        }
        None if cx.mode == crate::layout::Mode::Builder => Some(compose::leaf(&mut cx.tree, crate::layout::prim::LeafRule::Fixed(crate::layout::Size::new(100.0, 100.0)))),
        None => None,
    };
    let fill = cx.color(p.fill());
    let radius = Some(super::container::radii(p));
    let material = compose::material(&mut cx.tree, MaterialSpec { color: fill, elevation: p.elevation() as f64, radius, clip: true, ..MaterialSpec::default() }, child);
    let b = compose::padding(&mut cx.tree, crate::layout::Edges::all(4.0), Some(material));
    cx.tree.node_mut(b).origin.flutter = "Card";
    b
}
