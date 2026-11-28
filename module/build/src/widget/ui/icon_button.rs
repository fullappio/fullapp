use crate::core::model::{ColorRef, Node, VarType};
use super::panel::{Editor, PanelCtx, Row, Section};
use crate::editor::tone::ff;

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::IconButton, panel: &PANEL, sections: &SECTIONS, build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(default_style))];
static SECTIONS: [Section; 2] = [
    Section::Untitled("Icon Properties icon size color", &[Row::Editor(Editor::Custom(icon_properties))]),
    Section::Untitled("Show Loading Indicator Disable Button Hover Style", &[Row::Editor(Editor::Custom(state_rows))]),
];
fn default_style(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    use super::ff_rows::{self as fr, Form, FIELD};
    let id = ctx.id;
    let mut f = Form::begin(ui);
    let cap = f.line_of(19.0, FIELD);
    fr::label_var(ui, f.x, cap, &ff("Button Size"), Some(("width", VarType::Double)), id, ctx.bindings, ctx.choices);
    let mut percent = ctx.props.spec.get("width_unit").is_some_and(|u| u == "%");
    if fr::units(ui, egui::Id::new(("ib-units", id)), f.x + f.w, cap, &mut percent) {
        if percent { ctx.props.spec.insert("width_unit".into(), "%".into()); } else { ctx.props.spec.remove("width_unit"); }
    }
    let cell = f.full(cap + 19.0);
    if !fr::bound_chip(ui, cell, "width", VarType::Double, ctx.bindings) {
        if let Some(Some(v)) = fr::size_field(ui, cell, egui::Id::new(("ib-size", id)), Some(ctx.props.width), true, &fullapp_i18n::t!("build-panel-ff-rows-infinity-width")) {
            if v.is_finite() { ctx.props.width = v; }
        }
    }
    let cap = f.line();
    fr::label_var(ui, f.x, cap, &ff("Fill Color"), Some(("fill", VarType::Color)), id, ctx.bindings, ctx.choices);
    let cell = f.left(cap + 19.0);
    if !fr::bound_chip(ui, cell, "fill", VarType::Color, ctx.bindings) {
        let mut c = ctx.props.fill().clone();
        if super::fine::color(ui, cell, egui::Id::new(("ib-fill", id)), &mut c, ctx.theme, ColorRef::None, true) { *ctx.props.fill_mut() = c; }
    }
    let cap = f.line();
    fr::label_var(ui, f.x, cap, &ff("Border Color"), Some(("border_color", VarType::Color)), id, ctx.bindings, ctx.choices);
    fr::label_var(ui, f.right_x(), cap, &ff("Border Width"), Some(("border_width", VarType::Double)), id, ctx.bindings, ctx.choices);
    let cell = f.left(cap + 19.0);
    if !fr::bound_chip(ui, cell, "border_color", VarType::Color, ctx.bindings) {
        let mut c = ctx.props.border_color().clone();
        if super::fine::color(ui, cell, egui::Id::new(("ib-border", id)), &mut c, ctx.theme, ColorRef::None, true) { *ctx.props.border_color_mut() = c; }
    }
    let cell = f.right(cap + 19.0);
    if !fr::bound_chip(ui, cell, "border_width", VarType::Double, ctx.bindings) {
        let v = ctx.props.border_width();
        if let Some(t) = fr::number_field(ui, cell, egui::Id::new(("ib-border-width", id)), &if v > 0.0 { fr::decimal(v as f64) } else { String::new() }, 0.0) {
            *ctx.props.border_width_mut() = t.parse().unwrap_or(0.0);
        }
    }
    let cap = f.line();
    fr::label_var(ui, f.x, cap, &ff("Border Radius"), Some(("radius", VarType::Double)), id, ctx.bindings, ctx.choices);
    let cell = f.left(cap + 19.0);
    if !fr::bound_chip(ui, cell, "radius", VarType::Double, ctx.bindings) {
        if let Some(t) = fr::number_field(ui, cell, egui::Id::new(("ib-radius", id)), &fr::decimal(ctx.props.radius() as f64), 0.0) {
            *ctx.props.radius_mut() = t.parse().unwrap_or(0.0);
        }
    }
    f.space(8.0);
    f.finish(ui);
}
fn icon_properties(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    use super::ff_rows::{self as fr, Form, FIELD};
    let id = ctx.id;
    if !super::button::icon_head(ui, ctx, "Icon Properties", ("icon", VarType::String)) { crate::editor::property::section_rule(ui); return; }
    let mut f = Form::begin(ui);
    let cap = f.custom(12.0, 22.0 + FIELD, 10.0);
    fr::label(ui, f.x, cap, &ff("Icon"), fullapp_theme::color(ui, fullapp_theme::Role::FormTextMuted));
    let r = egui::Rect::from_min_size(egui::pos2(f.x, cap + 22.0), egui::vec2(132.0, FIELD));
    let mut c = ui.new_child(egui::UiBuilder::new().max_rect(r));
    crate::editor::property::icon_picker::button(&mut c, ("icon-button", id), ctx.props.icon_mut(), ctx.custom_icons);
    let cap = f.line();
    fr::label_var(ui, f.x, cap, &ff("Icon Size"), Some(("icon_size", VarType::Double)), id, ctx.bindings, ctx.choices);
    fr::label_var(ui, f.right_x(), cap, &ff("Icon Color"), Some(("color", VarType::Color)), id, ctx.bindings, ctx.choices);
    let cell = f.left(cap + 19.0);
    if !fr::bound_chip(ui, cell, "icon_size", VarType::Double, ctx.bindings) {
        let v = ctx.props.icon_size();
        if let Some(t) = fr::number_field(ui, cell, egui::Id::new(("ib-icon-size", id)), &fr::decimal(if v > 0.0 { v as f64 } else { 24.0 }), 0.0) { *ctx.props.icon_size_mut() = t.parse().unwrap_or(0.0); }
    }
    let cell = f.right(cap + 19.0);
    if !fr::bound_chip(ui, cell, "color", VarType::Color, ctx.bindings) {
        let mut c = ctx.props.color().clone();
        if super::fine::color(ui, cell, egui::Id::new(("ib-icon-color", id)), &mut c, ctx.theme, ColorRef::None, true) { *ctx.props.color_mut() = c; }
    }
    f.finish(ui);
    crate::editor::property::section_rule(ui);
}
fn state_rows(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    use super::button::{state_color, state_head, state_rule};
    use super::ff_rows::{self as fr, HALF, FIELD};
    ui.spacing_mut().item_spacing.y = 0.0;
    let id = ctx.id;
    let top = ui.cursor().top();
    let (x, w) = (ui.max_rect().left(), ui.available_width());
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(egui::Rect::from_min_size(egui::pos2(x, top), egui::vec2(w, 2000.0))));
    let u = &mut child;
    let cap = top + 21.0;
    fr::label_var(u, x, cap, &ff("Show Loading Indicator"), Some(("show_loading", VarType::Boolean)), id, ctx.bindings, ctx.choices);
    let mut on = ctx.props.form().loading;
    if fr::switch(u, egui::Id::new(("ib-loading", id)), x + w, cap + 4.5, &mut on).changed() { ctx.props.form_mut().loading = on; }
    let mut y = cap + 31.0;
    state_rule(u, x, w, y);
    let cap = y + 23.0;
    let mut on = ctx.props.button().disable_options;
    if state_head(u, x, w, cap, id, "Disable", "disable", &mut on) { ctx.props.button_mut().disable_options = on; }
    y = cap + 30.0;
    if on {
        let r = egui::Rect::from_min_size(egui::pos2(x, cap + 31.0), egui::vec2(w, FIELD));
        let mut c = u.new_child(egui::UiBuilder::new().max_rect(r));
        crate::core::bindings::condition_box(&mut c, id, "disabled", ctx.bindings, ctx.choices);
        let check = r.bottom() + 26.0;
        let preview = ctx.props.button().disable_preview;
        if let Some(v) = fr::checkbox(u, egui::Id::new(("ib-preview", id)), x + 1.0, check - 8.0, preview, &ff("Preview in UI Builder")) { ctx.props.button_mut().disable_preview = v; }
        let ccap = check + 31.0;
        fr::label_var(u, x, ccap, &ff("Fill Color"), Some(("disabled_color", VarType::Color)), id, ctx.bindings, ctx.choices);
        fr::label_var(u, x + w - HALF, ccap, &ff("Icon Color"), Some(("disabled_icon_color", VarType::Color)), id, ctx.bindings, ctx.choices);
        state_color(u, ctx, egui::Rect::from_min_size(egui::pos2(x, ccap + 18.0), egui::vec2(HALF, FIELD)), 0);
        state_color(u, ctx, egui::Rect::from_min_size(egui::pos2(x + w - HALF, ccap + 18.0), egui::vec2(HALF, FIELD)), 1);
        y = ccap + 18.0 + FIELD + 10.0;
    }
    state_rule(u, x, w, y);
    let cap = y + 23.0;
    let mut on = ctx.props.button().hover_style;
    if state_head(u, x, w, cap, id, "Button Hover Style", "hover", &mut on) { ctx.props.button_mut().hover_style = on; }
    y = cap + 21.0;
    if on {
        let c1 = cap + 35.0;
        fr::label_var(u, x, c1, &ff("Fill Color"), Some(("hover_color", VarType::Color)), id, ctx.bindings, ctx.choices);
        fr::label_var(u, x + w - HALF, c1, &ff("Border Color"), Some(("hover_border_color", VarType::Color)), id, ctx.bindings, ctx.choices);
        state_color(u, ctx, egui::Rect::from_min_size(egui::pos2(x, c1 + 18.0), egui::vec2(HALF, FIELD)), 2);
        state_color(u, ctx, egui::Rect::from_min_size(egui::pos2(x + w - HALF, c1 + 18.0), egui::vec2(HALF, FIELD)), 3);
        let c2 = c1 + 18.0 + FIELD + 15.0;
        fr::label_var(u, x, c2, &ff("Icon Color"), Some(("hover_icon_color", VarType::Color)), id, ctx.bindings, ctx.choices);
        state_color(u, ctx, egui::Rect::from_min_size(egui::pos2(x, c2 + 18.0), egui::vec2(HALF, FIELD)), 4);
        y = c2 + 18.0 + FIELD;
    }
    ui.allocate_exact_size(egui::vec2(w, y + 10.0 - top), egui::Sense::hover());
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::compose::{self, MaterialSpec};
    use crate::render::layout::tree::{BorderSide, Paint};
    let p = &n.props;
    let size = cx.dimension(p, "width", crate::core::model::SizeMode::Fixed, p.width).unwrap_or(0.0);
    let color = super::icon::icon_color(cx, p.color());
    let icon = super::icon::icon_box(cx, p.icon(), p.icon_size() as f64, color);
    let center = compose::center(&mut cx.tree, Some(icon));
    let sized = compose::sized_box(&mut cx.tree, Some(size), Some(size), Some(center));
    let ink = compose::proxy(&mut cx.tree, Paint::None, Some(sized), "InkWell");
    let side = (*p.border_color() != ColorRef::None).then(|| BorderSide::solid(if p.border_width() > 0.0 { p.border_width() as f64 } else { 1.0 }, cx.color(p.border_color())));
    let fill = if *p.fill() == ColorRef::None { 0 } else { cx.color(p.fill()) };
    let b = compose::material(&mut cx.tree, MaterialSpec { color: fill, radius: Some([p.radius() as f64; 4]), side, clip: true, ..MaterialSpec::default() }, Some(ink));
    let names = &crate::export::codegen::Names::STANDARD;
    let full = (p.button().hover_style && p.button().hover_color != ColorRef::None) || p.bindings.contains_key("fill") || p.bindings.contains_key("show_loading") || p.form().loading;
    cx.tree.node_mut(b).origin.flutter = if !full { "Material" } else { names.icon_button };
    b
}
