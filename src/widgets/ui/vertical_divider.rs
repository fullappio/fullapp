use crate::model::Node;
use super::panel::{Editor, Row};

pub(crate) static SPEC: crate::widgets::ui::WidgetUi = crate::widgets::ui::WidgetUi { kind: crate::model::Kind::VerticalDivider, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(crate::layout_props::divider))];
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose;
    let p = &n.props;
    let f = p.form();
    let line = super::divider::line_box(cx, n, false);
    let centered = compose::center(&mut cx.tree, Some(line));
    let divider = compose::sized_box(&mut cx.tree, Some(f.line_width.unwrap_or(16.0) as f64), None, Some(centered));
    cx.tree.node_mut(divider).origin.flutter = "VerticalDivider";
    compose::sized_box(&mut cx.tree, None, Some(p.height as f64), Some(divider))
}
