use crate::core::model::Node;
use super::panel::{Editor, Row};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::GridView, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(crate::editor::property::layout_props::grid_view))];
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::compose;
    use crate::render::layout::geom::{Axis, Edges};
    use crate::render::layout::prim::{ScrollOffset, SliverLayout, ViewportSpec};
    let p = &n.props;
    let horizontal = n.props.spec.get("scrollDirection").is_some_and(|v| v == "horizontal");
    let axis = if horizontal { Axis::Horizontal } else { Axis::Vertical };
    let (lead, trail) = (p.list_view().start_spacing.unwrap_or(0.0) as f64, p.list_view().end_spacing.unwrap_or(0.0) as f64);
    let padding = if horizontal { Edges::ltrb(lead, 0.0, trail, 0.0) } else { Edges::ltrb(0.0, lead, 0.0, trail) };
    let sliver = SliverLayout::Grid {
        count: p.columns().max(1) as usize,
        main_spacing: p.form().main_spacing.unwrap_or(p.spacing()) as f64,
        cross_spacing: p.spacing() as f64,
        aspect: p.aspect() as f64,
    };
    let children = cx.children(n);
    let shrink_wrap = crate::render::layout::scrolling::field_on(n, "shrinkWrap", true);
    let offset = cx.scroll_offset(n.id).unwrap_or(ScrollOffset::Pixels(0.0));
    let b = compose::viewport(&mut cx.tree, ViewportSpec { axis, shrink_wrap, padding, sliver, offset }, &children, "GridView");
    cx.scrollable(n.id, b);
    b
}
