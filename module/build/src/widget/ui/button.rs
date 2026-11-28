pub(crate) use crate::widget::button::*;
use crate::editor::tone::ff;
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use crate::core::model::{ColorRef, Node, VarType};
use egui::{FontId, Ui, vec2};
use super::panel::{Editor, PanelCtx, Row, Section};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::Button, panel: &PANEL, sections: &SECTIONS, build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(button_text))];
static SECTIONS: [Section; 3] = [
    Section::Titled("Button Default Style", "width height fill elevation border radius padding loading", &[Row::Editor(Editor::Custom(default_style))]),
    Section::Untitled("Button Disable Options Button Hover Style disabled hover", &[Row::Editor(Editor::Custom(state_blocks))]),
    Section::Untitled("Icon Properties icon size color position padding", &[Row::Editor(Editor::Custom(icon_properties))]),
];
fn button_text(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::text_rows::{self as tr, Rows};
    use crate::editor::property::text_panel as tp;
    ui.spacing_mut().item_spacing.y = 0.0;
    let id = ctx.id;
    let top = ui.cursor().top();
    let (x, w) = (ui.max_rect().left(), ui.available_width());
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(egui::Rect::from_min_size(egui::pos2(x, top), vec2(w, 3000.0))));
    let field = egui::Rect::from_min_size(egui::pos2(x, top + 25.0), vec2(w, 32.0));
    let l = tp::label(&child, x, field.top() - 22.0, &ff("Text"));
    tp::variable(&mut child, l, &ff("Text"), id, "text", VarType::String, ctx.bindings, ctx.choices);
    if !tp::bound_chip(&mut child, field, (id, "text"), ctx.bindings, "text") {
        let mut text = ctx.props.text().clone();
        if tp::line(&mut child, field, egui::Id::new(("button-text", id)), &mut text, &t!("build-panel-button-type-something")).changed() { *ctx.props.text_mut() = text; }
    }
    let rows = Rows { styling: true, align: false, max_lines: false, shadows: true, overflow: true, color: "White", keys: [Some("font_size"), Some("color"), Some("line_height"), Some("letter_spacing"), None] };
    let bottom = tr::draw(&mut child, x, w, top + 88.0, id, 0, ctx.props, ctx.theme, ctx.bindings, ctx.choices, rows);
    ui.allocate_exact_size(vec2(w, bottom + 10.0 - top), egui::Sense::hover());
}
fn default_style(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::ff_rows::{self as fr, Form, HALF, FIELD};
    let id = ctx.id;
    let mut f = Form::begin(ui);
    fr::stored_size(ui, ctx, &mut f, true);
    let cap = f.line();
    fr::label_var(ui, f.x, cap, &ff("Fill Color"), Some(("fill", VarType::Color)), id, ctx.bindings, ctx.choices);
    fr::label_var(ui, f.right_x(), cap, &ff("Elevation"), Some(("elevation", VarType::Double)), id, ctx.bindings, ctx.choices);
    let cell = f.left(cap + 19.0);
    if !fr::bound_chip(ui, cell, "fill", VarType::Color, ctx.bindings) {
        let default = ColorRef::theme("Primary");
        let mut c = if *ctx.props.fill() == ColorRef::None { default.clone() } else { ctx.props.fill().clone() };
        let clear = c != default;
        if super::fine::color(ui, cell, egui::Id::new(("button-fill", id)), &mut c, ctx.theme, default.clone(), clear) { *ctx.props.fill_mut() = c; }
    }
    let cell = f.right(cap + 19.0);
    if !fr::bound_chip(ui, cell, "elevation", VarType::Double, ctx.bindings) {
        if let Some(t) = fr::number_field(ui, cell, egui::Id::new(("button-elevation", id)), &fr::decimal(ctx.props.elevation() as f64), 0.0) {
            *ctx.props.elevation_mut() = t.parse().unwrap_or(0.0);
        }
    }
    let cap = f.line();
    fr::label_var(ui, f.x, cap, &ff("Border Color"), Some(("border_color", VarType::Color)), id, ctx.bindings, ctx.choices);
    fr::label_var(ui, f.right_x(), cap, &ff("Border Width"), Some(("border_width", VarType::Double)), id, ctx.bindings, ctx.choices);
    let cell = f.left(cap + 19.0);
    if !fr::bound_chip(ui, cell, "border_color", VarType::Color, ctx.bindings) {
        let mut c = ctx.props.border_color().clone();
        if super::fine::color(ui, cell, egui::Id::new(("button-border", id)), &mut c, ctx.theme, ColorRef::None, true) { *ctx.props.border_color_mut() = c; }
    }
    let cell = f.right(cap + 19.0);
    if !fr::bound_chip(ui, cell, "border_width", VarType::Double, ctx.bindings) {
        let v = ctx.props.border_width();
        if let Some(t) = fr::number_field(ui, cell, egui::Id::new(("button-border-width", id)), &if v > 0.0 { fr::decimal(v as f64) } else { String::new() }, 0.0) {
            *ctx.props.border_width_mut() = t.parse().unwrap_or(0.0);
        }
    }
    let before = ctx.props.radius();
    ctx.props.spec.insert("radius".into(), fr::decimal(before as f64));
    fr::border_radius(ui, ctx, &mut f, "radius", true, true);
    let after = ctx.props.spec.remove("radius").and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0);
    if after != before { *ctx.props.radius_mut() = after; }
    padding_block(ui, &mut f, egui::Id::new(("button-padding", id)), "Button", &mut ctx.props.padding, ctx.spacing_tokens);
    let cap = f.switch();
    fr::label_var(ui, f.x, cap, &ff("Show Loading Indicator"), Some(("show_loading", VarType::Boolean)), id, ctx.bindings, ctx.choices);
    let mut on = ctx.props.button().show_loading;
    if fr::switch(ui, egui::Id::new(("button-loading", id)), f.x + f.w, cap + 4.5, &mut on).changed() { ctx.props.button_mut().show_loading = on; }
    f.space(1.0);
    let _ = (HALF, FIELD);
    f.finish(ui);
}
pub(crate) fn padding_block(ui: &mut Ui, f: &mut super::ff_rows::Form, id: egui::Id, name: &str, p: &mut [f32; 4], tokens: &[(String, f32)]) {
    padding_block_at(ui, f, id, name, p, tokens, 28.0, 51.0);
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn padding_block_at(ui: &mut Ui, f: &mut super::ff_rows::Form, id: egui::Id, name: &str, p: &mut [f32; 4], tokens: &[(String, f32)], center: f32, frame_at: f32) {
    use super::ff_rows as fr;
    let top = f.end;
    let center = top + center;
    let muted = color(ui, Role::FormTextMuted);
    fr::label(ui, f.x, center - 14.0, &ff(name), muted);
    fr::label(ui, f.x, center + 5.0, &ff("Padding"), muted);
    let row = egui::Rect::from_min_size(egui::pos2(f.x, center - 12.0), vec2(f.w, 24.0));
    let uniform = crate::editor::property::common_props::padding_bar(ui, id, row, f.x + 59.0, p, tokens);
    if uniform {
        let r = egui::Rect::from_min_size(egui::pos2(f.x, top + frame_at), vec2(f.w, 32.0));
        crate::editor::property::common_props::padding_uniform(ui, id, r, p);
        f.end = top + frame_at + 32.0;
    } else {
        let frame = egui::Rect::from_min_size(egui::pos2(f.x, top + frame_at), vec2(f.w, 130.0));
        crate::editor::property::common_props::padding_frame(ui, id, frame, p);
        f.end = top + frame_at + 130.0;
    }
}
fn state_blocks(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::ff_rows::{self as fr, HALF, FIELD};
    ui.spacing_mut().item_spacing.y = 0.0;
    let id = ctx.id;
    let top = ui.cursor().top();
    let (x, w) = (ui.max_rect().left(), ui.available_width());
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(egui::Rect::from_min_size(egui::pos2(x, top), vec2(w, 2000.0))));
    let ui2 = &mut child;
    let rule = |ui: &Ui, y: f32| state_rule(ui, x, w, y);
    let head = |ui: &mut Ui, cap: f32, title: &str, on: &mut bool, key: &str| -> bool { state_head(ui, x, w, cap, id, title, key, on) };
    let chip = |ui: &mut Ui, ctx: &mut PanelCtx, r: egui::Rect, _name: &str, which: u8| state_color(ui, ctx, r, which);
    let mut cap = top + 21.0;
    let mut on = ctx.props.button().disable_options;
    if head(ui2, cap, "Button Disable Options", &mut on, "disable") { ctx.props.button_mut().disable_options = on; }
    let mut y = cap + 30.0;
    if on {
        let r = egui::Rect::from_min_size(egui::pos2(x, cap + 30.0), vec2(w, FIELD));
        let mut c = ui2.new_child(egui::UiBuilder::new().max_rect(r));
        crate::core::bindings::condition_box(&mut c, id, "disabled", ctx.bindings, ctx.choices);
        let mut preview = ctx.props.button().disable_preview;
        let check = r.bottom() + 26.0;
        if let Some(v) = fr::checkbox(ui2, egui::Id::new(("button-preview", id)), x + 1.0, check - 8.0, preview, &ff("Preview in UI Builder")) { preview = v; ctx.props.button_mut().disable_preview = v; }
        let _ = preview;
        let ccap = check + 31.0;
        fr::label_var(ui2, x, ccap, &ff("Disabled Color"), Some(("disabled_color", VarType::Color)), id, ctx.bindings, ctx.choices);
        fr::label_var(ui2, x + w - HALF, ccap, &ff("Text/Icon Color"), Some(("disabled_text_color", VarType::Color)), id, ctx.bindings, ctx.choices);
        chip(ui2, ctx, egui::Rect::from_min_size(egui::pos2(x, ccap + 18.0), vec2(HALF, FIELD)), "Disabled Color", 0);
        chip(ui2, ctx, egui::Rect::from_min_size(egui::pos2(x + w - HALF, ccap + 18.0), vec2(HALF, FIELD)), "Text/Icon Color", 1);
        y = ccap + 18.0 + FIELD + 10.0;
    }
    rule(ui2, y);
    cap = y + 23.0;
    let mut on = ctx.props.button().hover_style;
    if head(ui2, cap, "Button Hover Style", &mut on, "hover") { ctx.props.button_mut().hover_style = on; }
    y = cap + 30.0;
    if on {
        let c1 = cap + 35.0;
        fr::label_var(ui2, x, c1, &ff("Fill Color"), Some(("hover_color", VarType::Color)), id, ctx.bindings, ctx.choices);
        fr::label_var(ui2, x + w - HALF, c1, &ff("Border Color"), Some(("hover_border_color", VarType::Color)), id, ctx.bindings, ctx.choices);
        chip(ui2, ctx, egui::Rect::from_min_size(egui::pos2(x, c1 + 18.0), vec2(HALF, FIELD)), "Fill Color", 2);
        chip(ui2, ctx, egui::Rect::from_min_size(egui::pos2(x + w - HALF, c1 + 18.0), vec2(HALF, FIELD)), "Border Color", 3);
        let c2 = c1 + 18.0 + FIELD + 15.0;
        fr::label_var(ui2, x, c2, &ff("Text/Icon Color"), Some(("hover_text_color", VarType::Color)), id, ctx.bindings, ctx.choices);
        fr::label_var(ui2, x + w - HALF, c2, &ff("Elevation"), Some(("hover_elevation", VarType::Double)), id, ctx.bindings, ctx.choices);
        chip(ui2, ctx, egui::Rect::from_min_size(egui::pos2(x, c2 + 18.0), vec2(HALF, FIELD)), "Text/Icon Color", 4);
        let cell = egui::Rect::from_min_size(egui::pos2(x + w - HALF, c2 + 18.0), vec2(HALF, FIELD));
        let shown = ctx.props.button().hover_elevation.map(|v| fr::decimal(v as f64)).unwrap_or_default();
        if let Some(t) = fr::number_field(ui2, cell, egui::Id::new(("button-hover-elevation", id)), &shown, 0.0) { ctx.props.button_mut().hover_elevation = t.parse().ok(); }
        y = c2 + 18.0 + FIELD + 10.0;
    }
    rule(ui2, y);
    ui.allocate_exact_size(vec2(w, y + 1.0 - top), egui::Sense::hover());
}
pub(crate) fn state_rule(ui: &Ui, x: f32, w: f32, y: f32) {
    ui.painter().hline((x - 12.0)..=(x + w + 12.0), y + 0.5, egui::Stroke::new(1.0, color(ui, Role::BuildPanelSectionRule)));
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn state_head(ui: &mut Ui, x: f32, w: f32, cap: f32, id: u64, title: &str, key: &str, on: &mut bool) -> bool {
    ui.painter().text(egui::pos2(x, cap - 3.0), egui::Align2::LEFT_TOP, ff(title), fullapp_ui::control::semibold(13.0), color(ui, Role::Text));
    super::ff_rows::switch(ui, egui::Id::new(("button-state", id, key)), x + w, cap + 4.5, on).changed()
}
pub(crate) fn state_color(ui: &mut Ui, ctx: &mut PanelCtx, r: egui::Rect, which: u8) {
    let id = ctx.id;
    let b = ctx.props.button_mut();
    let c = match which { 0 => &mut b.disabled_color, 1 => &mut b.disabled_text_color, 2 => &mut b.hover_color, 3 => &mut b.hover_border_color, _ => &mut b.hover_text_color };
    let mut v = c.clone();
    if super::fine::color(ui, r, egui::Id::new(("button-state-color", id, which)), &mut v, ctx.theme, ColorRef::None, true) { *c = v; }
}
fn icon_properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::ff_rows::{self as fr, Form, FIELD};
    let id = ctx.id;
    let open = icon_head(ui, ctx, "Icon Properties", ("icon", VarType::String));
    if !open { return; }
    let mut f = Form::begin(ui);
    let cap = f.custom(12.0, 22.0 + FIELD, 10.0);
    fr::label(ui, f.x, cap, &ff("Icon"), color(ui, Role::FormTextMuted));
    let r = egui::Rect::from_min_size(egui::pos2(f.x, cap + 22.0), vec2(132.0, FIELD));
    let mut c = ui.new_child(egui::UiBuilder::new().max_rect(r));
    let (p, custom_icons) = (&mut *ctx.props, ctx.custom_icons);
    crate::editor::property::icon_picker::button_clearable(&mut c, ("button-icon", id), p.icon_mut(), custom_icons);
    if !ctx.props.icon().is_empty() {
        let cap = f.line();
        fr::label_var(ui, f.x, cap, &ff("Icon Size"), Some(("icon_size", VarType::Double)), id, ctx.bindings, ctx.choices);
        fr::label_var(ui, f.right_x(), cap, &ff("Icon Color"), Some(("icon_color", VarType::Color)), id, ctx.bindings, ctx.choices);
        let cell = f.left(cap + 19.0);
        if !fr::bound_chip(ui, cell, "icon_size", VarType::Double, ctx.bindings) {
            let v = ctx.props.icon_size();
            if let Some(t) = fr::number_field(ui, cell, egui::Id::new(("button-icon-size", id)), &fr::decimal(if v > 0.0 { v as f64 } else { 24.0 }), 0.0) { *ctx.props.icon_size_mut() = t.parse().unwrap_or(0.0); }
        }
        let cell = f.right(cap + 19.0);
        if !fr::bound_chip(ui, cell, "icon_color", VarType::Color, ctx.bindings) {
            let mut c = ctx.props.button().icon_color.clone();
            if super::fine::color(ui, cell, egui::Id::new(("button-icon-color", id)), &mut c, ctx.theme, ColorRef::None, true) { ctx.props.button_mut().icon_color = c; }
        }
    }
    let cap = f.custom(15.0, 19.0 + FIELD, 10.0);
    fr::label(ui, f.x, cap, &ff("Icon Position"), color(ui, Role::FormTextMuted));
    let at = usize::from(ctx.props.button().icon_trailing);
    if let Some(i) = fr::dropdown(ui, egui::Id::new(("button-icon-position", id)), f.full(cap + 19.0), &[ff("Leading").as_str(), ff("Trailing").as_str()], at) { ctx.props.button_mut().icon_trailing = i == 1; }
    padding_block(ui, &mut f, egui::Id::new(("button-icon-padding", id)), "Icon", &mut ctx.props.button_mut().icon_padding, ctx.spacing_tokens);
    f.space(-10.0);
    f.finish(ui);
}
pub fn icon_head(ui: &mut Ui, ctx: &mut PanelCtx, title: &str, bind: (&'static str, VarType)) -> bool {
    ui.spacing_mut().item_spacing.y = 0.0;
    ui.add_space(14.0);
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), egui::Sense::click());
    let shown = ff(title);
    let galley = ui.painter().text(rect.left_center(), egui::Align2::LEFT_CENTER, &shown, fullapp_ui::control::semibold(13.0), color(ui, Role::TextMuted));
    let key = egui::Id::new(("icon-head", ctx.id, title));
    let mut open = ui.data(|d| d.get_temp::<bool>(key)).unwrap_or(true);
    let at = egui::Rect::from_center_size(egui::pos2(galley.right() + 13.0, rect.center().y), vec2(20.0, 20.0));
    crate::core::bindings::variable_button_at(ui, at, &shown, ctx.id, bind.0, bind.1, ctx.bindings, ctx.choices);
    let chevron = if open { fullapp_ui::control::icon::CHEVRON_DOWN } else { fullapp_ui::control::icon::CHEVRON_RIGHT };
    ui.painter().text(rect.right_center() - vec2(8.0, 0.0), egui::Align2::CENTER_CENTER, chevron.to_string(), FontId::new(15.0, egui::FontFamily::Name("lucide-light".into())), if response.hovered() { color(ui, Role::Text) } else { color(ui, Role::TextMuted) });
    if response.clicked() && !at.contains(ui.input(|i| i.pointer.interact_pos()).unwrap_or_default()) { open = !open; ui.data_mut(|d| d.insert_temp(key, open)); }
    if !open { ui.add_space(15.0); }
    else { ui.add_space(6.0); }
    open || !ctx.query.is_empty()
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::compose::{self, MaterialSpec};
    use crate::render::layout::geom::{Alignment, Axis, Size};
    use crate::render::layout::prim::{FlexSpec, MainAxisSize, ParagraphBox, TextOverflow, TextWidthBasis};
    use crate::render::layout::text::ParagraphSpec;
    use crate::render::layout::tree::{BorderSide, Paint};
    use crate::core::model::TextOverflowMode;
    let p = &n.props;
    let b = p.button();
    let disabled = b.disable_options && b.disable_preview;
    let text = crate::render::resolve_text(cx.project, cx.rt, p.text());
    let mut span = crate::render::layout::style::span_in(cx, p, p.style(), text, crate::render::layout::style::LABEL_LARGE);
    span.font_weight = weight(p.bold(), b.font_weight).unwrap_or(if cx.project.theme.style(p.style()).bold { 600 } else { 400 });
    span.gradient = None;
    let text_color = if disabled && b.disabled_text_color != ColorRef::None {
        cx.color(&b.disabled_text_color)
    } else if *p.color() == ColorRef::None {
        span.color.unwrap_or(0xFF00_0000)
    } else {
        cx.color(p.color())
    };
    span.color = Some(text_color);
    let mut spec = ParagraphSpec::new(vec![span]);
    spec.text_scale = cx.media.text_scale;
    let overflow = match p.text_overflow() {
        None | Some(TextOverflowMode::Clip) => TextOverflow::Clip,
        Some(TextOverflowMode::Ellipsis) => TextOverflow::Ellipsis,
        Some(TextOverflowMode::Fade) => TextOverflow::Fade,
        Some(TextOverflowMode::Visible) => TextOverflow::Visible,
    };
    let label = compose::paragraph(&mut cx.tree, ParagraphBox::new(cx.text, spec, true, overflow, TextWidthBasis::Parent));
    cx.tree.node_mut(label).origin.flutter = "Text";
    let child = if p.icon().is_empty() {
        label
    } else {
        let icon_color = if b.icon_color == ColorRef::None { text_color } else { cx.color(&b.icon_color) };
        let icon = super::icon::icon_box(cx, p.icon(), p.icon_size() as f64, icon_color);
        let icon = compose::padding(&mut cx.tree, crate::render::layout::wrap::edges(b.icon_padding), Some(icon));
        let label = compose::flexible(&mut cx.tree, 1, label);
        let children = if b.icon_trailing { [label, icon] } else { [icon, label] };
        let spec = FlexSpec { direction: Axis::Horizontal, main_axis_size: MainAxisSize::Min, spacing: 8.0, ..FlexSpec::default() };
        compose::flex(&mut cx.tree, spec, &children)
    };
    let align = compose::align_factors(&mut cx.tree, Alignment::CENTER, Some(1.0), Some(1.0), Some(child));
    let d = cx.platform.density_adjustment();
    let padding = crate::render::layout::wrap::edges(p.padding).add(crate::render::layout::geom::Edges::ltrb(d.x.max(0.0), d.y, d.x.max(0.0), d.y));
    let padded = compose::padding(&mut cx.tree, padding, Some(align));
    let ink = compose::proxy(&mut cx.tree, Paint::None, Some(padded), "InkWell");
    let fill = if disabled && b.disabled_color != ColorRef::None { cx.color(&b.disabled_color) } else { cx.color(p.fill()) };
    let side = (p.border_width() > 0.0).then(|| BorderSide::solid(p.border_width() as f64, cx.color(p.border_color())));
    let radius = Some(super::container::radii(p));
    let material = compose::material(&mut cx.tree, MaterialSpec { color: fill, elevation: p.elevation() as f64, radius, side, clip: false, ..MaterialSpec::default() }, Some(ink));
    let constrained = compose::constrained_box(&mut cx.tree, cx.platform.button_constraints(Size::new(64.0, 40.0)), Some(material));
    let button = compose::input_padding(&mut cx.tree, cx.platform.tap_target(), Some(constrained));
    cx.tree.node_mut(button).origin.flutter = if p.icon().is_empty() { "ElevatedButton" } else { "ElevatedButton.icon" };
    let width = cx.dimension(p, "width", p.width_mode, p.width);
    let sized = compose::sized_box(&mut cx.tree, width, Some(p.height as f64), Some(button));
    cx.tree.node_mut(sized).origin.flutter = "SizedBox";
    sized
}
