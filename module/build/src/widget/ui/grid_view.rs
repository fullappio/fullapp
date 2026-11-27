use crate::core::model::{Node, VarType};
use crate::editor::property::{field_switch_bound, number_box, toggle, value_box};
use egui::Ui;
use super::panel::{Cell, Editor, PanelCtx, Row};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::GridView, panel: &PANEL, sections: &[], build: Some(build) };

pub(crate) const fn ends(start: &'static str, end: &'static str) -> Row {
    Row::Columns([
        Cell::bound("Start Spacing", "start_spacing", VarType::Double, Editor::OptionalBox("startSpacing", start)),
        Cell::bound("End Spacing", "end_spacing", VarType::Double, Editor::OptionalBox("endSpacing", end)),
    ])
}
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(crate::editor::property::layout_props::grid_view))];
fn is_horizontal(ui: &mut Ui, ctx: &mut PanelCtx) {
    let mut horizontal = ctx.props.spec.get("scrollDirection").is_some_and(|v| v == "horizontal");
    let before = horizontal;
    crate::core::bindings::row_inline(ui, "Is Horizontal", ctx.id, "scroll_horizontal", VarType::Boolean, ctx.bindings, ctx.choices, |ui| { toggle(ui, &mut horizontal); });
    if horizontal != before {
        ctx.set_field("scrollDirection", crate::core::bindings::Input::literal(VarType::String, if horizontal { "horizontal" } else { "vertical" }));
    }
}
fn count_and_cross_spacing(ui: &mut Ui, ctx: &mut PanelCtx) {
    let id = ctx.id;
    let (b, ch) = (&mut *ctx.bindings, ctx.choices);
    let p = &mut *ctx.props;
    let (mut columns_v, mut spacing_v) = (p.columns(), p.spacing());
    let (columns, spacing) = (&mut columns_v, &mut spacing_v);
    ui.columns(2, |cols| {
        let mut count = *columns as i64;
        crate::core::bindings::row_keyed(&mut cols[0], "Cross Axis Count", id, "columns", VarType::Integer, b, ch, |ui| { if number_box(ui, ("grid-count", id), &mut count) { *columns = count.max(1) as _; } });
        crate::core::bindings::row_keyed(&mut cols[1], "Cross Axis Spacing", id, "spacing", VarType::Double, b, ch, |ui| { value_box(ui, ("grid-cross", id), spacing); });
    });
    if columns_v != p.columns() { *p.columns_mut() = columns_v; }
    if spacing_v != p.spacing() { *p.spacing_mut() = spacing_v; }
}
fn main_spacing_and_ratio(ui: &mut Ui, ctx: &mut PanelCtx) {
    let id = ctx.id;
    let (b, ch) = (&mut *ctx.bindings, ctx.choices);
    let p = &mut *ctx.props;
    let (mut main_spacing, mut aspect_v, spacing) = (p.form().main_spacing, p.aspect(), p.spacing());
    let aspect = &mut aspect_v;
    ui.columns(2, |cols| {
        let mut main = main_spacing.unwrap_or(spacing);
        crate::core::bindings::row_keyed(&mut cols[0], "Main Axis Spacing", id, "main_spacing", VarType::Double, b, ch, |ui| { if value_box(ui, ("grid-main", id), &mut main) { main_spacing = Some(main); } });
        crate::core::bindings::row_keyed(&mut cols[1], "Child Aspect Ratio", id, "aspect", VarType::Double, b, ch, |ui| { value_box(ui, ("grid-ratio", id), aspect); });
    });
    if main_spacing != p.form().main_spacing { p.form_mut().main_spacing = main_spacing; }
    if aspect_v != p.aspect() { *p.aspect_mut() = aspect_v; }
}
fn scroll_fields(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, choices) = (ctx.id, ctx.choices);
    field_switch_bound(ui, id, &mut ctx.fields(), "shrinkWrap", "Shrink Wrap", true, choices);
    field_switch_bound(ui, id, &mut ctx.fields(), "primary", "Primary", false, choices);
}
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
