pub(crate) use crate::widget::toggle::*;
use crate::studio::{MUTED, TEXT};
use crate::editor::property::form_kit as kit;
use crate::core::model::{ColorRef, VarType};
use crate::editor::property::{color_chip, switch_line};
use egui::{RichText, Ui};
use serde_json::json;
use super::panel::PanelCtx;

pub(crate) fn initial_value_row(ui: &mut Ui, ctx: &mut PanelCtx, label: &str) {
    let checked = ctx.props.checked_mut();
    crate::core::bindings::row_keyed(ui, label, ctx.id, "checked", VarType::Boolean, ctx.bindings, ctx.choices, |ui| { crate::editor::property::square_check(ui, checked, label, TEXT); });
}
pub(crate) fn disable_block(ui: &mut Ui, ctx: &mut PanelCtx, spec: DisableSpec) {
    let (id, theme) = (ctx.id, ctx.theme);
    let f = ctx.props.form_mut();
    let (title, tip, colors) = spec;
    ui.separator();
    switch_line(ui, title, true, &mut f.disable_options).on_hover_text(tip);
    if !f.disable_options { return; }
    crate::core::bindings::condition_box(ui, id, "disabled", ctx.bindings, ctx.choices);
    ui.checkbox(&mut f.disable_preview, RichText::new("Preview in UI Builder").color(MUTED).size(12.5));
    for (label, slot) in colors {
        ui.columns(2, |cols| {
            cols[0].label(RichText::new(*label).color(MUTED).size(12.5));
            color_chip(&mut cols[0], ("disabled-color", id, *slot), &mut f.disabled_colors[*slot], theme, ColorRef::None);
        });
    }
}
pub(crate) fn prop_color(ui: &mut Ui, r: egui::Rect, ctx: &mut PanelCtx, prop: &str, key: &str) {
    if kit::bound(ui, r, ctx.id, key, ctx.bindings) { return; }
    let mut c = crate::widget::color_from(prop, super::panel::get(ctx.kind, ctx.props, prop)).unwrap_or(ColorRef::None);
    let before = c.clone();
    kit::color(ui, r, ("form-prop-color", ctx.id, prop.to_string()), &mut c, ctx.theme, ColorRef::None, false);
    if c != before { super::panel::set_if_changed(ctx.kind, ctx.props, prop, crate::widget::color_value(&c)); }
}
pub(crate) fn color_row(ui: &mut Ui, ctx: &mut PanelCtx, x: f32, ink: f32, name: &str, prop: &str, key: &'static str) {
    kit::labelled(ui, x, ink, name, Some((ctx.id, key, VarType::Color)), ctx.bindings, ctx.choices);
    prop_color(ui, kit::field(x, ink, kit::HALF), ctx, prop, key);
}
pub(crate) fn initial_rows(ui: &mut Ui, ctx: &mut PanelCtx, x: f32, ink: f32, label: &str) {
    kit::labelled(ui, x, ink, label, Some((ctx.id, "checked", VarType::Boolean)), ctx.bindings, ctx.choices);
    let r = egui::Rect::from_min_size(egui::pos2(x, ink + 22.0), egui::vec2(kit::HALF * 2.0, 24.0));
    if kit::bound(ui, r, ctx.id, "checked", ctx.bindings) { return; }
    let mut on = ctx.props.checked();
    if kit::check(ui, x, ink + 29.0, (ctx.id, "initial"), label, &mut on) { *ctx.props.checked_mut() = on; }
}
pub(crate) fn disable_section(ui: &mut Ui, ctx: &mut PanelCtx, spec: DisableSpec) {
    let on = ctx.props.form().disable_options;
    let (title, tip, colors) = spec;
    let saved = ui.spacing().item_spacing.y;
    let h = 22.0 + if on { 119.0 + (colors.len() as f32 - 1.0) * 65.0 + kit::UNDER + kit::FIELD + 9.0 } else { 29.0 };
    kit::body(ui, h, |ui, x, w, top| {
        let id = ctx.id;
        let ink = top + 22.0;
        let mut value = on;
        if kit::title_switch(ui, x, w, ink, (id, title), title, &mut value) { ctx.props.form_mut().disable_options = value; }
        let head = egui::Rect::from_min_size(egui::pos2(x, ink - 7.0), egui::vec2(w - 40.0, 24.0));
        let resp = ui.interact(head, egui::Id::new(("disable-tip", id)), egui::Sense::hover());
        fullapp_ui::control::hover_tip(ui, &resp, tip);
        if !on { return; }
        let r = egui::Rect::from_min_size(egui::pos2(x, ink + 32.0), egui::vec2(w, kit::FIELD));
        if !kit::bound(ui, r, id, "disabled", ctx.bindings) {
            let resp = kit::unset_box(ui, r, egui::Id::new(("disable-condition", id)));
            crate::editor::property::page_panel::variable_popup(ui, &resp, r.left_center(), egui::Id::new(("disable-popup", id)), VarType::Boolean, "disabled", ctx.bindings, ctx.choices);
        }
        let mut preview = ctx.props.form().disable_preview;
        if kit::check(ui, x, ink + 84.0, (id, "disable-preview"), "Preview in UI Builder", &mut preview) { ctx.props.form_mut().disable_preview = preview; }
        for (i, (label, slot)) in colors.iter().enumerate() {
            let li = ink + 119.0 + i as f32 * 65.0;
            kit::labelled(ui, x, li, label, Some((id, DISABLED_KEYS[*slot], VarType::Color)), ctx.bindings, ctx.choices);
            let r = kit::field(x, li, kit::HALF);
            if kit::bound(ui, r, id, DISABLED_KEYS[*slot], ctx.bindings) { continue; }
            let theme = ctx.theme;
            kit::color(ui, r, ("disabled-color", id, *slot), &mut ctx.props.form_mut().disabled_colors[*slot], theme, ColorRef::None, false);
        }
    });
    crate::editor::property::section_rule(ui);
    ui.spacing_mut().item_spacing.y = saved;
}
pub(crate) fn tile_panel(ui: &mut Ui, ctx: &mut PanelCtx, initial: &str, colors: TileColors, circular: bool, density: bool, disable: DisableSpec) {
    let rows = colors.iter().map(|c| c.0).max().unwrap_or(0) + 1;
    let tile = kit::FIRST + 29.0 + 34.0;
    let content = tile + kit::PITCH * (rows as f32 + 1.0);
    let frame = content + 38.0;
    let radius = frame + 130.0 + 14.0;
    let mut ink = radius + 73.0;
    let circular_ink = ink;
    if circular { ink += kit::SWITCH_PITCH; }
    let dense = if circular { ink } else { radius + 113.0 };
    let leading = dense + kit::SWITCH_PITCH;
    let density_ink = leading + 33.0;
    let rule = if density { density_ink + kit::UNDER + kit::FIELD + 9.0 } else { leading + 30.0 };
    let on = ctx.props.form().disable_options;
    let (title, tip, dcolors) = disable;
    let head = rule + 1.0 + 21.0;
    let end = head + if on { 119.0 + (dcolors.len() as f32 - 1.0) * 65.0 + kit::UNDER + kit::FIELD + 9.0 } else { 30.0 };
    let tokens = ctx.spacing_tokens;
    kit::body(ui, end, |ui, x, w, top| {
        let id = ctx.id;
        let k = ctx.kind;
        initial_rows(ui, ctx, x, top + kit::FIRST, initial);
        color_row(ui, ctx, x, top + tile, "Tile Color", "tileColor", "fill");
        for (row, col, name, prop, key) in colors {
            color_row(ui, ctx, x + *col as f32 * kit::RIGHT, top + tile + kit::PITCH * (*row as f32 + 1.0), name, prop, key);
        }
        let ci = top + content;
        kit::label(ui, x, ci, "Content");
        kit::label(ui, x, ci + 19.0, "Padding");
        let mut pad: [f32; 4] = serde_json::from_value(super::panel::get(k, ctx.props, "contentPadding")).unwrap_or([0.0; 4]);
        let before = pad;
        let pid = egui::Id::new(("tile-padding", id));
        let uniform = crate::editor::property::common_props::padding_bar(ui, pid, egui::Rect::from_min_size(egui::pos2(x, ci + 2.0), egui::vec2(w, 24.0)), x + 60.0, &mut pad, tokens);
        let fr = egui::Rect::from_min_size(egui::pos2(x, top + frame), egui::vec2(w, if uniform { kit::FIELD } else { 130.0 }));
        if uniform { crate::editor::property::common_props::padding_uniform(ui, pid, fr, &mut pad); } else { crate::editor::property::common_props::padding_frame(ui, pid, fr, &mut pad); }
        if pad != before { super::panel::set_if_changed(k, ctx.props, "contentPadding", json!(pad)); }
        let current = super::panel::get(k, ctx.props, "borderRadius");
        if current.is_null() {
            if let Some(v) = kit::radius_unset(ui, x, w, top + radius, id, ctx.bindings, ctx.choices) { super::panel::set_if_changed(k, ctx.props, "borderRadius", v); }
        } else {
            let mut r = current.as_f64().unwrap_or(0.0) as f32;
            if kit::radius(ui, x, w, top + radius, id, "radius", &mut r, ctx.bindings, ctx.choices) { super::panel::set_if_changed(k, ctx.props, "borderRadius", json!(r)); }
        }
        let mut none = crate::core::bindings::Bindings::new();
        if circular {
            let mut v = ctx.props.form().circular_check;
            if kit::switch(ui, x, w, top + circular_ink, (id, "tile-circular"), "Circular Check", None, &mut none, ctx.choices, &mut v) { ctx.props.form_mut().circular_check = v; }
        }
        let mut v = super::panel::get(k, ctx.props, "dense").as_bool().unwrap_or(false);
        if kit::switch(ui, x, w, top + dense, (id, "tile-dense"), "Dense", None, &mut none, ctx.choices, &mut v) { super::panel::set_if_changed(k, ctx.props, "dense", json!(v)); }
        let mut v = super::panel::get(k, ctx.props, "controlAffinity").as_str() == Some("leading");
        if kit::switch(ui, x, w, top + leading, (id, "tile-leading"), "Leading", None, &mut none, ctx.choices, &mut v) {
            super::panel::set_if_changed(k, ctx.props, "controlAffinity", json!(if v { "leading" } else { "trailing" }));
        }
        if density {
            kit::label(ui, x, top + density_ink, "Checkbox Density");
            let list = [("Dense", "Dense"), ("Padded", "Standard"), ("Platform Default", "Platform")];
            let current = list.iter().position(|(_, v)| *v == ctx.props.form().density).unwrap_or(0);
            if let Some(i) = kit::select(ui, kit::field(x, top + density_ink, w), egui::Id::new(("tile-density", id)), list[current].0, &["Dense", "Padded", "Platform Default"], Some(current), 3) {
                ctx.props.form_mut().density = list[i].1.into();
            }
        }
        ui.painter().hline((x - 12.0)..=(x + w + 12.0), top + rule + 0.5, egui::Stroke::new(1.0, crate::editor::property::SECTION_RULE));
        let hi = top + head;
        let mut value = on;
        if kit::title_switch(ui, x, w, hi, (id, title), title, &mut value) { ctx.props.form_mut().disable_options = value; }
        let hr = egui::Rect::from_min_size(egui::pos2(x, hi - 7.0), egui::vec2(w - 40.0, 24.0));
        let resp = ui.interact(hr, egui::Id::new(("tile-disable-tip", id)), egui::Sense::hover());
        fullapp_ui::control::hover_tip(ui, &resp, tip);
        if !on { return; }
        let r = egui::Rect::from_min_size(egui::pos2(x, hi + 32.0), egui::vec2(w, kit::FIELD));
        if !kit::bound(ui, r, id, "disabled", ctx.bindings) {
            let resp = kit::unset_box(ui, r, egui::Id::new(("tile-condition", id)));
            crate::editor::property::page_panel::variable_popup(ui, &resp, r.left_center(), egui::Id::new(("tile-popup", id)), VarType::Boolean, "disabled", ctx.bindings, ctx.choices);
        }
        let mut preview = ctx.props.form().disable_preview;
        if kit::check(ui, x, hi + 84.0, (id, "tile-preview"), "Preview in UI Builder", &mut preview) { ctx.props.form_mut().disable_preview = preview; }
        for (i, (label, slot)) in dcolors.iter().enumerate() {
            let li = hi + 119.0 + i as f32 * 65.0;
            kit::labelled(ui, x, li, label, Some((id, DISABLED_KEYS[*slot], VarType::Color)), ctx.bindings, ctx.choices);
            let r = kit::field(x, li, kit::HALF);
            if kit::bound(ui, r, id, DISABLED_KEYS[*slot], ctx.bindings) { continue; }
            let theme = ctx.theme;
            kit::color(ui, r, ("tile-disabled", id, *slot), &mut ctx.props.form_mut().disabled_colors[*slot], theme, ColorRef::None, false);
        }
    });
}
