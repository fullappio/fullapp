pub(crate) use crate::widget::checkbox::*;
use crate::export::codegen::Gen;
use crate::editor::property::form_kit as kit;
use crate::core::model::Node;
use super::panel::{Editor, PanelCtx, Row, Section};
use super::{list_tile, toggle};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::Checkbox, panel: &PANEL, sections: &SECTIONS, build: Some(build) };
pub(crate) static LIST_TILE: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::CheckboxListTile, panel: &TILE_PANEL, sections: &list_tile::SECTIONS, build: Some(tile_build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
static SECTIONS: [Section; 1] = [Section::Always(&[Row::Editor(Editor::Custom(|ui, ctx| toggle::disable_section(ui, ctx, toggle::CHECK_DISABLE)))])];
fn panel(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    let ink = kit::FIRST;
    let colors = ink + 29.0 + 34.0;
    let check = colors + kit::PITCH;
    let radius = check + 65.0;
    let circular = radius + 72.0;
    let density = circular + 33.0;
    kit::body(ui, density + kit::UNDER + kit::FIELD + 10.0, |ui, x, w, top| {
        toggle::initial_rows(ui, ctx, x, top + ink, "Checkbox Initial Value");
        toggle::color_row(ui, ctx, x, top + colors, "Checked Color", "activeColor", "color");
        toggle::color_row(ui, ctx, x + kit::RIGHT, top + colors, "Check Border Color", "borderColor", "check_border");
        toggle::color_row(ui, ctx, x, top + check, "Check Color", "checkColor", "check_color");
        let mut corners = check_corners(ctx.props);
        if kit::radius(ui, x, w, top + radius, ctx.id, "radius", &mut corners[0], ctx.bindings, ctx.choices) { set_check_corners(ctx.props, [corners[0]; 4]); }
        let mut on = ctx.props.form().circular_check;
        let mut none = crate::core::bindings::Bindings::new();
        if kit::switch(ui, x, w, top + circular, (ctx.id, "circular"), "Circular Check", None, &mut none, ctx.choices, &mut on) { ctx.props.form_mut().circular_check = on; }
        kit::label(ui, x, top + density, "Density");
        let current = DENSITY_LIST.iter().position(|(_, v)| *v == ctx.props.form().density).unwrap_or(0);
        let labels: Vec<&str> = DENSITY_LIST.iter().map(|(l, _)| *l).collect();
        if let Some(i) = kit::select(ui, kit::field(x, top + density, w), egui::Id::new(("ck-density", ctx.id)), DENSITY_LIST[current].0, &labels, Some(current), 3) {
            ctx.props.form_mut().density = DENSITY_LIST[i].1.into();
        }
    });
}
static TILE_PANEL: [Row; 1] = [Row::Editor(Editor::Custom(|ui, ctx| toggle::tile_panel(ui, ctx, "Checkbox Initial Value", &[(0, 0, "Checked Color", "activeColor", "color"), (0, 1, "Unchecked Color", "borderColor", "check_border"), (1, 0, "Check Color", "checkColor", "check_color")], true, true, toggle::CHECK_DISABLE)))];
fn check_radius(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    let id = ctx.id;
    let before = check_corners(ctx.props);
    let mut radius = Some(before);
    crate::editor::property::corner_radius_editor_bound(ui, ("check-radius", id), &mut radius, Some((id, &mut *ctx.bindings, ctx.choices)));
    let after = radius.unwrap_or([0.0; 4]);
    if after != before { set_check_corners(ctx.props, after); }
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::forms as f;
    let d = f::Dart::parse(&code(&Gen::new(cx.project), n).flat()).unwrap_or_default();
    let padded = d.get("materialTapTargetSize") != Some("MaterialTapTargetSize.shrinkWrap") && f::tap_target_padded(cx);
    let size = f::toggle_size(padded, d.get("visualDensity") == Some("VisualDensity.compact"));
    f::painted_leaf(cx, n, size, 0, "Checkbox")
}
pub fn tile_build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::forms as f;
    let d = f::Dart::parse(&tile_code(&Gen::new(cx.project), n).flat()).unwrap_or_default();
    let control = f::painted_leaf(cx, n, f::toggle_size(false, false), 0, "Checkbox");
    list_tile::tile_build(cx, n, &d, "CheckboxListTile", Some(control))
}
pub fn paint(r: &crate::render::Renderer, n: &Node, part: u8, rect: egui::Rect) {
    let p = &n.props;
    if part != 0 {
        return list_tile::paint(r, n, part, rect);
    }
    let on = r.rt(n.id).and_then(|v| v.on).unwrap_or(p.checked());
    r.draw_check_with(rect.center(), on, r.preview_disabled(p, 0).unwrap_or_else(|| r.color(p.color())), Some(p.form()));
}
