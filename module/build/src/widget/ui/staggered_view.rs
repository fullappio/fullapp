use crate::core::model::{Node, VarType};
use crate::editor::tone::ff;
use fullapp_i18n::t;
use egui::Ui;
use super::panel::{Editor, PanelCtx, Row};
use super::strip::{HALF, Strip};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::StaggeredView, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(properties))];
fn properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    let p = &mut *ctx.props;
    let mut s = Strip::new(ui, ctx.id, ctx.bindings, ctx.choices, 7.0);
    let right = s.x + 140.0;
    s.label(ui, s.x, &ff("Cross Axis Count"), Some(("cross_axis_count", VarType::Integer)), "");
    s.label(ui, right, &ff("Cross Axis Spacing"), Some(("cross_axis_spacing", VarType::Double)), "");
    let mut count = p.columns().max(1) as u32;
    if s.integer(ui, s.x, HALF, Some("cross_axis_count"), "count", &mut count) { *p.columns_mut() = count.max(1) as _; }
    let mut cross = p.spacing();
    if s.double(ui, right, HALF, Some("cross_axis_spacing"), "cross", &mut cross) { *p.spacing_mut() = cross.max(0.0); }
    s.ink += 63.0;
    s.label(ui, s.x, &ff("Main Axis Spacing"), Some(("main_axis_spacing", VarType::Double)), "");
    let mut main = p.form().main_spacing.unwrap_or(p.spacing());
    if s.double(ui, s.x, HALF, Some("main_axis_spacing"), "main", &mut main) { p.form_mut().main_spacing = Some(main.max(0.0)); }
    s.ink += 63.0;
    let end = s.right();
    s.label(ui, s.x, &ff("Start Spacing"), Some(("start_spacing", VarType::Double)), &t!("build-panel-flex-panel-start-tip"));
    s.label(ui, end, &ff("End Spacing"), Some(("end_spacing", VarType::Double)), &t!("build-panel-flex-panel-end-tip"));
    let lv = p.list_view_mut();
    s.optional(ui, s.x, HALF, Some("start_spacing"), "start", "", &mut lv.start_spacing);
    s.optional(ui, end, HALF, Some("end_spacing"), "end", "", &mut lv.end_spacing);
    s.ink += 70.0;
    let mut shrink = p.spec.get("shrink_wrap").map(|v| v == "true").unwrap_or(false);
    if s.switch(ui, &ff("Shrink Wrap"), None, "", &mut shrink) { p.spec.insert("shrink_wrap".into(), shrink.to_string()); }
    s.ink += 33.0;
    s.label(ui, s.x, &ff("Scrollable"), None, "");
    let scroll = p.spec.get("scrollable").map(|v| v != "false").unwrap_or(true);
    let bar = egui::Rect::from_min_size(egui::pos2(s.x, s.ink + 23.0), egui::vec2(s.w, 32.0));
    if let Some(i) = super::strip::icon_bar(ui, egui::Id::new(("sv-scroll", s.node)), bar, &['\u{e175}', '\u{e1c7}'], &[t!("build-panel-staggered-view-not-scrollable").as_str(), t!("build-panel-staggered-view-scroll-vertically").as_str()], usize::from(scroll), false) {
        p.spec.insert("scrollable".into(), (i == 1).to_string());
    }
    s.finish(ui, 63.0);
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::compose;
    use crate::render::layout::geom::{Axis, Edges};
    use crate::render::layout::prim::{ScrollOffset, SliverLayout, ViewportSpec};
    let p = &n.props;
    let lv = p.list_view();
    let padding = if lv.start_spacing.is_some() || lv.end_spacing.is_some() {
        Edges::ltrb(0.0, lv.start_spacing.unwrap_or(0.0) as f64, 0.0, lv.end_spacing.unwrap_or(0.0) as f64)
    } else {
        crate::render::layout::scrolling::implicit_padding(cx, Axis::Vertical)
    };
    let sliver = SliverLayout::Masonry { count: p.columns().max(1) as usize, main_spacing: p.form().main_spacing.unwrap_or(p.spacing()) as f64, cross_spacing: p.spacing() as f64 };
    let children = cx.children(n);
    let shrink_wrap = p.spec.get("shrink_wrap").is_some_and(|v| v == "true");
    let offset = cx.scroll_offset(n.id).unwrap_or(ScrollOffset::Pixels(0.0));
    let b = compose::viewport(&mut cx.tree, ViewportSpec { axis: Axis::Vertical, shrink_wrap, padding, sliver, offset }, &children, "MasonryGridView");
    cx.scrollable(n.id, b);
    b
}
