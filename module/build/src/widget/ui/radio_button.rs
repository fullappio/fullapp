pub(crate) use crate::widget::radio_button::*;
use crate::export::codegen::Gen;
use crate::editor::property::form_kit as kit;
use crate::core::model::{ColorRef, Kind, Node, VarType};
use egui::Ui;
use super::options;
use super::panel::{Editor, PanelCtx, Row, Section};
use crate::editor::tone::ff;

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::RadioButton, panel: &PANEL, sections: &SECTIONS, build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
static SECTIONS: [Section; 4] = [
    Section::Titled("Radio Button Text Style", "folded theme text style font family weight size color line height letter spacing align shadows overflow", &[Row::Editor(Editor::Custom(text_rows))]),
    Section::Always(&[Row::Editor(Editor::Custom(selected_rows))]),
    Section::Titled("Radio Button Properties", "option height width spacing margin axis alignment button position selected unselected color allow unselected", &[Row::Editor(Editor::Custom(property_rows))]),
    Section::Always(&[Row::Editor(Editor::Custom(disable_section))]),
];
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let id = ctx.id;
    let from_variable = options::options_from_variable(ui, ctx);
    let n = if from_variable { 0 } else { ctx.props.options().len() };
    let last = if n == 0 { kit::FIRST } else { kit::FIRST + (n as f32 - 1.0) * kit::PITCH + kit::UNDER + kit::FIELD };
    let add = last + 16.0;
    let initial = add + 32.0;
    kit::body(ui, initial + kit::UNDER + kit::FIELD + kit::END_FIELD, |ui, x, w, top| {
        let (choices, bindings) = (ctx.choices, &mut *ctx.bindings);
        let p = &mut *ctx.props;
        let mut opts = p.options().clone();
        if n > 0 {
            let (_, remove) = kit::options(ui, x, w, top + kit::FIRST, id, "rb", &mut opts, true, bindings, choices);
            if let Some(i) = remove { opts.remove(i); }
        }
        if !from_variable && kit::link(ui, x + 8.0, top + add, egui::Id::new(("rb-add", id)), &ff("Add Option")) { opts.push(format!("Option {}", opts.len() + 1)); }
        if opts != *p.options() { *p.options_mut() = opts; }
        kit::labelled(ui, x, top + initial, &ff("Initial Option"), Some((id, "initial_option", VarType::String)), bindings, choices);
        let r = kit::field(x, top + initial, w);
        if !kit::bound(ui, r, id, "initial_option", bindings) { kit::text_field(ui, r, egui::Id::new(("rb-initial", id)), &mut p.form_mut().initial_option, ""); }
    });
}
fn text_rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    let t = kit::FIRST + kit::UNDER;
    kit::body(ui, t + kit::style_group_height_with(ctx.props.button().text_shadows.len(), true, false) + kit::END_FIELD, |ui, x, w, top| {
        let unset = ctx.props.style().is_empty();
        if unset { *ctx.props.style_mut() = "Body Medium".into(); }
        kit::style_group_with(ui, x, w, top + t, ctx.id, 0, ctx.props, ctx.theme, ctx.bindings, ctx.choices, crate::editor::property::widget_specs::OWN, true, false);
        if unset && ctx.props.style() == "Body Medium" { ctx.props.style_mut().clear(); }
    });
}
fn selected_rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    let on = crate::editor::property::widget_specs::on(ctx.props, Kind::RadioButton, "selected.custom");
    let saved = ui.spacing().item_spacing.y;
    let switch = 10.0;
    let head = switch + 41.0;
    let t = head + 30.0 + kit::UNDER;
    let shadows = crate::editor::property::widget_specs::spec_style(ctx.props, Kind::RadioButton, "selected").button().text_shadows.len();
    let h = if on { t + kit::style_group_height_with(shadows, true, false) + kit::END_FIELD + 3.0 } else { switch + kit::END_SWITCH + 2.0 };
    kit::body(ui, h, |ui, x, w, top| {
        let (id, theme, choices) = (ctx.id, ctx.theme, ctx.choices);
        let mut value = on;
        let mut none = crate::core::bindings::Bindings::new();
        if kit::switch(ui, x, w, top + switch, (id, "rb-selected"), &ff("Change Selected Text Style"), None, &mut none, choices, &mut value) {
            ctx.props.spec.insert("selected.custom".into(), value.to_string());
        }
        if !on { return; }
        kit::sub_head(ui, x, w, top + head, egui::Id::new(("rb-selected-head", id)), &ff("Radio Button Selected Text Style"));
        let before = crate::editor::property::widget_specs::spec_style(ctx.props, Kind::RadioButton, "selected");
        let mut after = before.clone();
        kit::style_group_with(ui, x, w, top + t, id, 6, &mut after, theme, ctx.bindings, choices, crate::editor::property::widget_specs::prefixed("selected"), true, false);
        kit::store_spec_style(ctx.props, "selected", &before, &after);
    });
    crate::editor::property::section_rule(ui);
    ui.spacing_mut().item_spacing.y = saved;
}
fn property_rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    let sizes = kit::FIRST;
    let spacing = sizes + 64.0;
    let margin = spacing + 65.0;
    let axis = margin + 22.0 + 130.0 + 11.0;
    let colors = axis + 3.0 * kit::PITCH;
    let allow = colors + kit::PITCH + kit::UNDER + kit::FIELD + 19.0;
    let tokens = ctx.spacing_tokens;
    kit::body(ui, allow + kit::END_SWITCH, |ui, x, w, top| {
        let (id, theme, choices) = (ctx.id, ctx.theme, ctx.choices);
        let bindings = &mut *ctx.bindings;
        let p = &mut *ctx.props;
        let k = Kind::RadioButton;
        let mut height = crate::editor::property::widget_specs::opt(p, k, "height").or(Some(32.0));
        let mut no_unit = false;
        kit::labelled(ui, x, top + sizes, &ff("Option Height"), Some((id, "height", VarType::Double)), bindings, choices);
        let r = kit::field(x, top + sizes, kit::HALF);
        if !kit::bound(ui, r, id, "height", bindings) {
            if let Some(v) = kit::number(ui, r, egui::Id::new(("rb-height", id)), height) { height = v; p.spec.insert("height".into(), height.map(|v| v.to_string()).unwrap_or_default()); }
        }
        let mut width = crate::editor::property::widget_specs::opt(p, k, "width");
        if kit::size_cell(ui, x + kit::RIGHT, kit::HALF, top + sizes, id, &ff("Option Width"), "width", &mut width, &mut no_unit, true, bindings, choices) {
            p.spec.insert("width".into(), width.map(|v| v.to_string()).unwrap_or_default());
        }
        kit::labelled(ui, x, top + spacing, &ff("Option Spacing"), Some((id, "spacing", VarType::Double)), bindings, choices);
        let r = kit::field(x, top + spacing, kit::HALF);
        if !kit::bound(ui, r, id, "spacing", bindings) {
            if let Some(v) = kit::number(ui, r, egui::Id::new(("rb-spacing", id)), crate::editor::property::widget_specs::opt(p, k, "spacing")) { p.spec.insert("spacing".into(), v.map(|v| v.to_string()).unwrap_or_default()); }
        }
        kit::label(ui, x, top + margin, &ff("Margin"));
        let mut pad = crate::editor::property::widget_specs::pad(p, k, "margin");
        let before = pad;
        let pid = egui::Id::new(("rb-margin", id));
        let uniform = crate::editor::property::common_props::padding_bar(ui, pid, egui::Rect::from_min_size(egui::pos2(x, top + margin - 7.0), egui::vec2(w, 24.0)), x + 60.0, &mut pad, tokens);
        let fr = egui::Rect::from_min_size(egui::pos2(x, top + margin + 22.0), egui::vec2(w, if uniform { kit::FIELD } else { 130.0 }));
        if uniform { crate::editor::property::common_props::padding_uniform(ui, pid, fr, &mut pad); } else { crate::editor::property::common_props::padding_frame(ui, pid, fr, &mut pad); }
        if pad != before { p.spec.insert("margin".into(), format!("{},{},{},{}", pad[0], pad[1], pad[2], pad[3])); }
        for (i, (name, key, list)) in [("Axis", "axis", &["Vertical", "Horizontal"][..]), ("Alignment", "align", &["Start", "Center", "End"][..]), ("Button Position", "position", &["Left", "Right"][..])].into_iter().enumerate() {
            let ink = top + axis + i as f32 * kit::PITCH;
            kit::label(ui, x, ink, &ff(name));
            let value = crate::editor::property::widget_specs::text(p, k, key);
            let current = list.iter().position(|v| *v == value);
            let names: Vec<String> = list.iter().map(|v| ff(v)).collect();
            let shown: Vec<&str> = names.iter().map(String::as_str).collect();
            if let Some(j) = kit::select(ui, kit::field(x, ink, w), egui::Id::new(("rb-list", id, key)), &ff(&value), &shown, current, list.len()) { p.spec.insert(key.into(), list[j].into()); }
        }
        for (i, (name, key)) in [("Selected Color", "selected_color"), ("Unselected Color", "unselected_color")].into_iter().enumerate() {
            let ink = top + colors + i as f32 * kit::PITCH;
            let static_key: &'static str = if i == 0 { "selected_color" } else { "unselected_color" };
            kit::labelled(ui, x, ink, &ff(name), Some((id, static_key, VarType::Color)), bindings, choices);
            let r = kit::field(x, ink, kit::HALF);
            if kit::bound(ui, r, id, key, bindings) { continue; }
            let mut c = crate::editor::property::widget_specs::color(p, k, key);
            let before = c.clone();
            kit::color(ui, r, ("rb-color", id, i), &mut c, theme, ColorRef::None, false);
            if c != before { p.spec.insert(key.into(), crate::editor::property::widget_specs::encode_color(&c)); }
        }
        let mut on = crate::editor::property::widget_specs::on(p, k, "allow_unselected");
        if kit::switch(ui, x, w, top + allow, (id, "rb-allow"), &ff("Allow Unselected"), Some((id, "allow_unselected", VarType::Boolean)), bindings, choices, &mut on) { p.spec.insert("allow_unselected".into(), on.to_string()); }
    });
}
fn disable_section(ui: &mut Ui, ctx: &mut PanelCtx) {
    let saved = ui.spacing().item_spacing.y;
    let was_on = crate::editor::property::widget_specs::on(ctx.props, Kind::RadioButton, "disable");
    kit::body(ui, if was_on { 51.0 + kit::FIELD + 10.0 } else { 51.0 }, |ui, x, w, top| {
        let mut on = was_on;
        if kit::title_switch(ui, x, w, top + 21.0, (ctx.id, "rb-disable"), &ff("Disable"), &mut on) { ctx.props.spec.insert("disable".into(), on.to_string()); }
        if !was_on { return; }
        let r = egui::Rect::from_min_size(egui::pos2(x, top + 21.0 + 32.0), egui::vec2(w, kit::FIELD));
        if !kit::bound(ui, r, ctx.id, "disable", ctx.bindings) {
            let resp = kit::unset_box(ui, r, egui::Id::new(("rb-disable-condition", ctx.id)));
            crate::editor::property::page_panel::variable_popup(ui, &resp, r.left_center(), egui::Id::new(("rb-disable-popup", ctx.id)), VarType::Boolean, "disable", ctx.bindings, ctx.choices);
        }
    });
    ui.spacing_mut().item_spacing.y = saved;
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::compose;
    use crate::render::layout::forms::{self as f, Dart};
    use crate::render::layout::style::BODY_MEDIUM;
    let d = Dart::parse(&code(&Gen::new(cx.project), n).flat()).unwrap_or_default();
    let options = d.get("options").and_then(|v| f::dart_texts(cx, v)).unwrap_or_else(|| n.props.options().clone());
    let sel = selected(f::rt_val(cx, n).and_then(|v| v.sel), &options, d.get("initialValue").and_then(|v| f::dart_shown(cx, v)));
    let style = d.get("textStyle").unwrap_or("").to_string();
    let selected_style = d.get("selectedTextStyle").map(str::to_string);
    let right = d.flag("buttonOnRight").unwrap_or(false);
    let radio = f::toggle_size(f::tap_target_padded(cx), false);
    let mut items = Vec::new();
    for (i, o) in options.iter().enumerate() {
        let st = if sel == Some(i) { selected_style.clone().unwrap_or_else(|| style.clone()) } else { style.clone() };
        let label = f::dart_text(cx, &st, o, BODY_MEDIUM);
        let button = f::painted_leaf(cx, n, radio, i.min(254) as u8, "Radio");
        let row = f::row_min(cx, &if right { [label, button] } else { [button, label] });
        let item = compose::sized_box(&mut cx.tree, d.num("optionWidth"), d.num("optionHeight"), Some(row));
        cx.part(n.id, item);
        items.push(item);
    }
    let spacing = d.num("spacing").unwrap_or(0.0);
    let wrap = f::wrap(cx, d.get("direction") != Some("Axis.horizontal"), d.get("alignment").unwrap_or(""), spacing, spacing, &items);
    let margin = d.get("margin").and_then(f::dart_edges).unwrap_or(crate::render::layout::geom::Edges::ZERO);
    compose::padding(&mut cx.tree, margin, Some(wrap))
}
pub fn paint(r: &crate::render::Renderer, n: &Node, part: u8, rect: egui::Rect) {
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let k = Kind::RadioButton;
    let s = r.s;
    let sel = r.rt(n.id).and_then(|v| v.sel).or_else(|| p.options().iter().position(|o| !p.form().initial_option.is_empty() && *o == p.form().initial_option));
    let on = sel == Some(part as usize);
    let dim = if ws::on(p, k, "disable") { 0.45 } else { 1.0 };
    let col = if on { r.sc(p, k, "selected_color") } else { r.sc(p, k, "unselected_color") };
    r.painter.circle_stroke(rect.center(), 9.0 * s, egui::Stroke::new(2.0 * s, col.gamma_multiply(dim)));
    if on {
        r.painter.circle_filled(rect.center(), 5.0 * s, col.gamma_multiply(dim));
    }
}
