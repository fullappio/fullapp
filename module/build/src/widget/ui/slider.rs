use crate::core::model::{Node, SizeMode, VarType};
use egui::Ui;
use super::panel::{Editor, PanelCtx, Row, Section};
use crate::editor::tone::ff;
use fullapp_i18n::t;

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::Slider, panel: &PANEL, sections: &SECTIONS, build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
static SECTIONS: [Section; 1] = [Section::Untitled("Disable", &[Row::Editor(Editor::Custom(disable))])];
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, HALF, ROW};
    use super::form_b as b;
    fine::body(ui, |ui, lay| {
        let r = b::right(lay);
        let v = ctx.props.value();
        if let Some(Some(v)) = b::number(ui, lay, ctx, lay.x, HALF, &ff("Initial Value"), Some(("value", VarType::Double)), Some(v), false) { *ctx.props.value_mut() = v; }
        lay.next(ROW);
        let (min, max) = (ctx.props.min(), ctx.props.max());
        if let Some(Some(v)) = b::number(ui, lay, ctx, lay.x, HALF, &ff("Minimum"), Some(("min", VarType::Double)), Some(min), false) { *ctx.props.min_mut() = v; }
        if let Some(Some(v)) = b::number(ui, lay, ctx, r, HALF, &ff("Maximum"), Some(("max", VarType::Double)), Some(max), false) { *ctx.props.max_mut() = v; }
        lay.next(ROW);
        let step = ctx.props.form().step;
        if let Some(v) = b::number(ui, lay, ctx, lay.x, HALF, &ff("Step Size"), None, step, false) { ctx.props.form_mut().step = v.filter(|v| *v > 0.0); }
        fine::label(ui, ctx, r, lay.y, &ff("Width"), Some(("width", VarType::Double)));
        let field = b::field(lay, r, HALF);
        if !crate::editor::property::text_panel::bound_chip(ui, field, (ctx.id, "width"), ctx.bindings, "width") {
            let p = &mut *ctx.props;
            let value = match p.width_mode { SizeMode::Auto => None, SizeMode::Fixed => Some(p.width), SizeMode::Fill => Some(f32::INFINITY) };
            if let Some(nv) = crate::editor::property::layout_props::infinite_number(ui, field, egui::Id::new(("slider-width", ctx.id)), value, &t!("build-panel-slider-set-to-infinity-fill-the-available-width")) {
                match nv { None => p.width_mode = SizeMode::Auto, Some(w) if w.is_infinite() => p.width_mode = SizeMode::Fill, Some(w) => { p.width_mode = SizeMode::Fixed; p.width = w; } }
            }
        }
        lay.next(ROW);
        let mut active = ctx.props.color().clone();
        if b::color(ui, lay, ctx, lay.x, &ff("Active Color"), Some(("color", VarType::Color)), &mut active) { *ctx.props.color_mut() = active; }
        let mut inactive = ctx.props.form().inactive_color.clone();
        if b::color(ui, lay, ctx, r, &ff("Inactive Color"), Some(("inactive_color", VarType::Color)), &mut inactive) { ctx.props.form_mut().inactive_color = inactive; }
        lay.next(ROW);
        let mut on = ctx.props.form().show_value;
        if b::switch(ui, lay, ctx, &ff("Show Value"), None, &mut on) { ctx.props.form_mut().show_value = on; }
        let mut on = ctx.props.form().round_value;
        if b::switch(ui, lay, ctx, &ff("Round Value"), None, &mut on) { ctx.props.form_mut().round_value = on; }
        if ctx.props.form().round_value {
            let d = ctx.props.form().decimals as f32;
            if let Some(Some(v)) = b::number(ui, lay, ctx, lay.x, HALF, &ff("Num Decimal Places"), None, Some(d), true) { ctx.props.form_mut().decimals = v.clamp(0.0, 255.0) as u8; }
            lay.next(ROW);
        }
    });
}
fn disable(ui: &mut Ui, ctx: &mut PanelCtx) {
    let mut on = ctx.props.form().disabled;
    super::form_b::switch_section(ui, ctx, &ff("Disable"), "disabled", &mut on, |_, _, _| 0.0);
    if on != ctx.props.form().disabled { ctx.props.form_mut().disabled = on; }
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::prim::Prim;
    let b = crate::render::layout::compose::single(&mut cx.tree, Prim::Custom(std::rc::Rc::new(crate::render::layout::forms::MaxOr { w: 192.0, h: 48.0 })), None, "Slider");
    cx.special.insert(b, crate::render::layout::build::Special::Paint(std::rc::Rc::new(n.clone()), 0));
    cx.part(n.id, b);
    b
}
pub fn track(rect: egui::Rect, s: f32) -> (f32, f32) {
    let inset = (24.0 * s).min(rect.width() / 2.0);
    (rect.left() + inset, rect.right() - inset)
}
pub fn paint(r: &crate::render::Renderer, n: &Node, _part: u8, rect: egui::Rect) {
    use egui::{pos2, CornerRadius, Rect};
    let p = &n.props;
    let s = r.s;
    let painter = &r.painter;
    let v = r.rt(n.id).and_then(|v| v.num).unwrap_or(p.value());
    let t = ((v - p.min()) / (p.max() - p.min()).max(0.0001)).clamp(0.0, 1.0);
    let y = rect.center().y;
    let (l, right) = track(rect, s);
    let col = r.color(p.color());
    let inactive = if p.form().inactive_color == crate::core::model::ColorRef::None { col.gamma_multiply(0.3) } else { r.color(&p.form().inactive_color) };
    let x = l + (right - l) * t;
    let round = |h: f32| CornerRadius::same((h / 2.0) as u8);
    painter.rect_filled(Rect::from_min_max(pos2(x, y - 2.0 * s), pos2(right, y + 2.0 * s)), round(4.0 * s), inactive);
    painter.rect_filled(Rect::from_min_max(pos2(l, y - 3.0 * s), pos2(x, y + 3.0 * s)), round(6.0 * s), col);
    painter.circle_filled(pos2(x, y), 10.0 * s, col);
}
