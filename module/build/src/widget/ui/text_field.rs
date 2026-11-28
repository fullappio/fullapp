pub(crate) use crate::widget::text_field::*;
use crate::export::codegen::Gen;
use crate::editor::property::form_kit as kit;
use crate::core::model::{ColorRef, Kind, Node, SizeMode, VarType, WidgetProps};
use crate::editor::tone::ff;
use fullapp_i18n::t;
use egui::Ui;
use super::panel::{Editor, PanelCtx, Row, Section};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::TextField, panel: &PANEL, sections: &SECTIONS, build: Some(build) };

pub static LEAD: [Section; 1] = [Section::Untitled("Width Min Lines Max Lines", &[Row::Editor(Editor::Custom(width_and_lines))])];
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(properties))];
static SECTIONS: [Section; 6] = [
    Section::Titled("Label Properties", "label text align hint custom label style", &[Row::Editor(Editor::Custom(label_rows))]),
    Section::Titled("Hint Properties", "hint text custom hint style", &[Row::Editor(Editor::Custom(hint_rows))]),
    Section::Titled("Input Decoration Properties", "input border type filled border fill focus error width radius hover content padding dense", &[Row::Editor(Editor::Custom(decoration_rows))]),
    Section::Titled("Icon Properties", "prefix suffix icon size color", &[
        Row::Labeled("Prefix Icon", "", Editor::Icon("prefixIcon", "textfield-icon")), Row::Editor(Editor::Custom(remove_icon)), Row::Editor(Editor::Custom(prefix_look)),
        Row::Labeled("Suffix Icon", "", Editor::Icon("suffixIcon", "textfield-suffix")), Row::Editor(Editor::Custom(suffix_rows)),
    ]),
    Section::Always(&[Row::Editor(Editor::Custom(autocomplete_section))]),
    Section::Always(&[Row::Editor(Editor::Custom(additional_section))]),
];
fn field_gear(ui: &mut Ui, after: egui::Rect, name: &str, id: u64, key: &'static str, ty: VarType, fields: &mut crate::widget::field::FieldsMut<'_>, choices: &[crate::core::bindings::Choice]) {
    let mut held: crate::core::bindings::Bindings = fields.get(key).and_then(|i| i.variable).map(|b| [(key.to_string(), *b)].into_iter().collect()).unwrap_or_default();
    kit::gear(ui, after, name, id, key, ty, &mut held, choices);
    #[cfg(test)] crate::core::bindings::SHOWN_KEYS.with(|s| { let mut s = s.borrow_mut(); if s.last().map(String::as_str) == Some(key) { s.pop(); } });
    let variable = held.remove(key).map(Box::new);
    if fields.get(key).and_then(|i| i.variable.clone()) != variable {
        let mut input = fields.get(key).unwrap_or_else(|| crate::core::bindings::Input::literal(ty, fields.value(key)));
        input.variable = variable;
        fields.insert(key, input);
    }
}
#[allow(clippy::too_many_arguments)]
fn field_switch(ui: &mut Ui, x: f32, w: f32, ink: f32, id: u64, key: &'static str, name: &str, gear: bool, fields: &mut crate::widget::field::FieldsMut<'_>, choices: &[crate::core::bindings::Choice]) -> bool {
    let mut on = fields.on(key);
    let mut none = crate::core::bindings::Bindings::new();
    let shown = ff(name);
    let clicked = kit::switch(ui, x, w, ink, (id, key), &shown, None, &mut none, choices, &mut on);
    if gear {
        let l = egui::Rect::from_min_size(egui::pos2(x, ink - 3.0), egui::vec2(fullapp_ui::control::width(ui, &shown, fullapp_ui::control::regular(13.0)), 16.0));
        field_gear(ui, l, name, id, key, VarType::Boolean, fields, choices);
    }
    if clicked { fields.set_value(key, if on { "true" } else { "false" }); }
    clicked
}
fn width_and_lines(ui: &mut Ui, ctx: &mut PanelCtx) {
    let saved = ui.spacing().item_spacing.y;
    let id = ctx.id;
    let (bindings, choices) = (&mut *ctx.bindings, ctx.choices);
    let p = &mut *ctx.props;
    macro_rules! fields { () => { &mut crate::widget::field::FieldsMut { kind: Kind::TextField, spec: &mut p.spec, bindings: &mut *bindings } }; }
    let width_ink = 15.0;
    let lines_ink = width_ink + kit::UNDER + kit::FIELD + 14.0;
    let h = lines_ink + kit::UNDER + kit::FIELD + kit::END_FIELD + 1.0;
    kit::body(ui, h, |ui, x, _w, top| {
        let mut value = match p.width_mode { SizeMode::Auto => None, SizeMode::Fixed => Some(p.width), SizeMode::Fill => Some(f32::INFINITY) };
        let mut percent = p.spec.get("width_unit").is_some_and(|u| u == "%");
        if kit::size(ui, x, top + width_ink, id, &ff("Width"), "width", &mut value, &mut percent, bindings, choices) {
            let (m, v) = match value { None => (SizeMode::Auto, p.width), Some(v) if v.is_infinite() => (SizeMode::Fill, p.width), Some(v) => (SizeMode::Fixed, v) };
            p.width_mode = m;
            p.width = v;
            if percent { p.spec.insert("width_unit".into(), "%".into()); } else { p.spec.remove("width_unit"); }
        }
        let ink = top + lines_ink;
        for (dx, key, name) in [(0.0, "minLines", "Min Lines"), (kit::RIGHT, "maxLines", "Max Lines")] {
            let l = kit::label(ui, x + dx, ink, &ff(name));
            field_gear(ui, l, name, id, key, VarType::Integer, fields!(), choices);
            let r = kit::field(x + dx, ink, kit::HALF);
            let value = fields!().get(key).and_then(|i| i.value.parse::<f32>().ok());
            let edited = if key == "maxLines" { kit::number_clearable(ui, r, egui::Id::new(("tf-lines", id, key)), value) } else { kit::integer(ui, r, egui::Id::new(("tf-lines", id, key)), value) };
            match edited {
                Some(Some(v)) => fields!().set_value(key, format!("{}", v.round().max(0.0) as i64)),
                Some(None) => { fields!().remove(key); }
                None => {}
            }
        }
    });
    ui.spacing_mut().item_spacing.y = saved;
}
fn properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, theme, choices) = (ctx.id, ctx.theme, ctx.choices);
    let bindings = &mut *ctx.bindings;
    let p = &mut *ctx.props;
    let t = kit::FIRST + kit::PITCH + kit::UNDER;
    let h = t + kit::style_group_height(p.button().text_shadows.len(), true) + kit::END_FIELD;
    kit::body(ui, h, |ui, x, w, top| {
        let ink = top + kit::FIRST;
        kit::labelled(ui, x, ink, &ff("Initial Value"), Some((id, "value", VarType::String)), bindings, choices);
        let r = kit::field(x, ink, w);
        if !kit::bound(ui, r, id, "value", bindings) {
            let mut text = p.text_field().initial_value.clone();
            if kit::text_field(ui, r, egui::Id::new(("tf-initial", id)), &mut text, "") { p.text_field_mut().initial_value = text; }
        }
        kit::style_group(ui, x, w, top + t, id, 0, p, theme, bindings, choices, crate::editor::property::widget_specs::OWN, true);
    });
}
fn custom_style_height(p: &WidgetProps, kind: Kind, prefix: &str) -> f32 {
    if crate::editor::property::widget_specs::on(p, kind, &format!("{prefix}.custom")) {
        let s = crate::editor::property::widget_specs::spec_style(p, kind, prefix);
        33.0 + kit::UNDER + kit::style_group_height(s.button().text_shadows.len(), false) + kit::END_FIELD
    } else { kit::END_SWITCH }
}
#[allow(clippy::too_many_arguments)]
fn custom_style(ui: &mut Ui, x: f32, w: f32, ink: f32, ctx: &mut PanelCtx, prefix: &'static str, name: &str, salt: u64) {
    let (id, kind, theme, choices) = (ctx.id, ctx.kind, ctx.theme, ctx.choices);
    let bindings = &mut *ctx.bindings;
    let p = &mut *ctx.props;
    let key = format!("{prefix}.custom");
    let mut on = crate::editor::property::widget_specs::on(p, kind, &key);
    let mut none = crate::core::bindings::Bindings::new();
    if kit::switch(ui, x, w, ink, (id, prefix), &ff(name), None, &mut none, choices, &mut on) {
        kit::clear_spec_style(p, prefix);
        if on {
            p.spec.insert(key, "true".into());
            p.spec.insert(format!("{prefix}.style"), "Body Medium".into());
            p.spec.insert(format!("{prefix}.color"), String::new());
        } else { p.spec.insert(key, "false".into()); }
        return;
    }
    if !on { return; }
    let before = crate::editor::property::widget_specs::spec_style(p, kind, prefix);
    let mut after = before.clone();
    kit::style_group(ui, x, w, ink + 33.0 + kit::UNDER, id, salt, &mut after, theme, bindings, choices, crate::editor::property::widget_specs::prefixed(prefix), false);
    kit::store_spec_style(p, prefix, &before, &after);
}
fn label_rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    let switch = kit::FIRST + kit::UNDER + kit::FIELD + 19.0;
    let rest = custom_style_height(ctx.props, ctx.kind, "label");
    kit::body(ui, switch + kit::SWITCH_PITCH + rest, |ui, x, w, top| {
        let (id, choices) = (ctx.id, ctx.choices);
        let ink = top + kit::FIRST;
        kit::labelled(ui, x, ink, &ff("Label Text"), Some((id, "label", VarType::String)), ctx.bindings, choices);
        let r = kit::field(x, ink, w);
        if !kit::bound(ui, r, id, "label", ctx.bindings) {
            let mut text = ctx.props.label().clone();
            if kit::text_field(ui, r, egui::Id::new(("tf-label", id)), &mut text, "") { *ctx.props.label_mut() = text; }
        }
        let custom_ink = top + switch;
        let mut align = ctx.props.text_field().align_label_with_hint;
        if kit::switch(ui, x, w, custom_ink + kit::SWITCH_PITCH, (id, "align-label"), &ff("Align Label With Hint"), Some((id, "align_label_with_hint", VarType::Boolean)), ctx.bindings, choices, &mut align) {
            ctx.props.text_field_mut().align_label_with_hint = align;
        }
        let mut on = crate::editor::property::widget_specs::on(ctx.props, ctx.kind, "label.custom");
        let mut none = crate::core::bindings::Bindings::new();
        if kit::switch(ui, x, w, custom_ink, (id, "label"), &ff("Custom Label Style"), None, &mut none, choices, &mut on) {
            kit::clear_spec_style(ctx.props, "label");
            ctx.props.spec.insert("label.custom".into(), on.to_string());
            if on { ctx.props.spec.insert("label.style".into(), "Body Medium".into()); ctx.props.spec.insert("label.color".into(), String::new()); }
        } else if on {
            let (kind, theme) = (ctx.kind, ctx.theme);
            let before = crate::editor::property::widget_specs::spec_style(ctx.props, kind, "label");
            let mut after = before.clone();
            kit::style_group(ui, x, w, custom_ink + kit::SWITCH_PITCH + 33.0 + kit::UNDER, id, 1, &mut after, theme, ctx.bindings, choices, crate::editor::property::widget_specs::prefixed("label"), false);
            kit::store_spec_style(ctx.props, "label", &before, &after);
        }
    });
}
fn hint_rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    let switch = kit::FIRST + kit::UNDER + kit::FIELD + 19.0;
    let rest = custom_style_height(ctx.props, ctx.kind, "hint");
    kit::body(ui, switch + rest, |ui, x, w, top| {
        let (id, choices) = (ctx.id, ctx.choices);
        let ink = top + kit::FIRST;
        kit::labelled(ui, x, ink, &ff("Hint Text"), Some((id, "hint", VarType::String)), ctx.bindings, choices);
        let r = kit::field(x, ink, w);
        if !kit::bound(ui, r, id, "hint", ctx.bindings) {
            let mut text = ctx.props.hint().clone();
            if kit::text_field(ui, r, egui::Id::new(("tf-hint", id)), &mut text, "") { *ctx.props.hint_mut() = text; }
        }
        custom_style(ui, x, w, top + switch, ctx, "hint", "Custom Hint Style", 2);
    });
}
fn decoration_rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    let border_type = kit::FIRST;
    let filled = border_type + kit::UNDER + kit::FIELD + 18.0;
    let colors = filled + 34.0;
    let focus = colors + kit::PITCH;
    let error = focus + kit::PITCH;
    let width = error + kit::PITCH;
    let radius = width + 65.0;
    let hover = radius + 66.0;
    let content = hover + kit::PITCH;
    let frame = content + 38.0;
    let dense = frame + 130.0 + 19.0;
    let custom = dense + kit::SWITCH_PITCH;
    let rest = custom_style_height(ctx.props, ctx.kind, "error");
    let tokens = ctx.spacing_tokens;
    kit::body(ui, custom + rest, |ui, x, w, top| {
        let (id, theme, choices) = (ctx.id, ctx.theme, ctx.choices);
        {
            let bindings = &mut *ctx.bindings;
            let p = &mut *ctx.props;
            kit::label(ui, x, top + border_type, &ff("Input Border Type"));
            let shown = if p.text_field().border_type.is_empty() { "Outline".to_string() } else { p.text_field().border_type.clone() };
            let rows: Vec<String> = BORDER_LIST.iter().map(|b| ff(b)).collect();
            let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
            if let Some(i) = kit::select(ui, kit::field(x, top + border_type, w), egui::Id::new(("tf-border-type", id)), &ff(&shown), &rows, BORDER_LIST.iter().position(|b| *b == shown), 3) {
                p.text_field_mut().border_type = if BORDER_LIST[i] == "Outline" { String::new() } else { BORDER_LIST[i].into() };
            }
            let mut on = !p.text_field().not_filled;
            if kit::switch(ui, x, w, top + filled, (id, "filled"), &ff("Filled"), Some((id, "filled", VarType::Boolean)), bindings, choices, &mut on) { p.text_field_mut().not_filled = !on; }
            let ink = top + colors;
            kit::labelled(ui, x, ink, &ff("Border Color"), Some((id, "border_color", VarType::Color)), bindings, choices);
            let r = kit::field(x, ink, kit::HALF);
            if !kit::bound(ui, r, id, "border_color", bindings) { kit::color(ui, r, ("tf-border-color", id), p.border_color_mut(), theme, ColorRef::None, false); }
            if on {
                kit::labelled(ui, x + kit::RIGHT, ink, &ff("Fill Color"), Some((id, "fill", VarType::Color)), bindings, choices);
                let r = kit::field(x + kit::RIGHT, ink, kit::HALF);
                if !kit::bound(ui, r, id, "fill", bindings) { kit::color(ui, r, ("tf-fill", id), p.fill_mut(), theme, ColorRef::None, false); }
            }
            for (row, name, key, salt) in [(focus, "Focus Border Color", "focus_border_color", "tf-focus"), (error, "Error Border Color", "error_border_color", "tf-error"), (hover, "Hover Color", "hover_color", "tf-hover")] {
                let ink = top + row;
                kit::labelled(ui, x, ink, name, Some((id, key, VarType::Color)), bindings, choices);
                let r = kit::field(x, ink, kit::HALF);
                if kit::bound(ui, r, id, key, bindings) { continue; }
                let tf = p.text_field_mut();
                let c = match key { "focus_border_color" => &mut tf.focus_border_color, "error_border_color" => &mut tf.error_border_color, _ => &mut tf.hover_color };
                kit::color(ui, r, (salt, id), c, theme, ColorRef::None, false);
            }
            let ink = top + width;
            kit::labelled(ui, x, ink, &ff("Border Width"), Some((id, "border_width", VarType::Double)), bindings, choices);
            let r = kit::field(x, ink, kit::HALF);
            if !kit::bound(ui, r, id, "border_width", bindings) {
                if let Some(v) = kit::number(ui, r, egui::Id::new(("tf-border-width", id)), Some(p.border_width())) { *p.border_width_mut() = v.unwrap_or(0.0).max(0.0); }
            }
            let mut radius_value = p.radius();
            if kit::radius(ui, x, w, top + radius, id, "radius", &mut radius_value, bindings, choices) { *p.radius_mut() = radius_value; }
            let ink = top + content;
            kit::label(ui, x, ink, &ff("Content"));
            kit::label(ui, x, ink + 19.0, &ff("Padding"));
            let pid = egui::Id::new(("tf-content-padding", id));
            let bar = egui::Rect::from_min_size(egui::pos2(x, ink + 2.0), egui::vec2(w, 24.0));
            let mut pad = p.text_field().content_padding;
            let uniform = crate::editor::property::common_props::padding_bar(ui, pid, bar, x + 72.0, &mut pad, tokens);
            if uniform {
                crate::editor::property::common_props::padding_uniform(ui, pid, egui::Rect::from_min_size(egui::pos2(x, top + frame), egui::vec2(w, kit::FIELD)), &mut pad);
            } else {
                crate::editor::property::common_props::padding_frame(ui, pid, egui::Rect::from_min_size(egui::pos2(x, top + frame), egui::vec2(w, 130.0)), &mut pad);
            }
            if pad != p.text_field().content_padding { p.text_field_mut().content_padding = pad; }
            let mut dense_on = p.text_field().dense;
            if kit::switch(ui, x, w, top + dense, (id, "dense"), &ff("Dense"), Some((id, "dense", VarType::Boolean)), bindings, choices, &mut dense_on) { p.text_field_mut().dense = dense_on; }
        }
        custom_style(ui, x, w, top + custom, ctx, "error", "Custom Error Style", 3);
    });
}
fn remove_icon(ui: &mut Ui, ctx: &mut PanelCtx) {
    let p = &mut *ctx.props;
    if !p.icon().is_empty() && p.icon() != "star" && fullapp_ui::control::add_animated(ui, &t!("build-panel-text-field-remove-icon"), true).clicked() { p.icon_mut().clear(); }
}
fn icon_look_rows(ui: &mut Ui, ctx: &mut PanelCtx, prefix: &'static str) {
    let (id, theme) = (ctx.id, ctx.theme);
    let p = &mut *ctx.props;
    let (size_key, color_key) = (format!("{prefix}_size"), format!("{prefix}_color"));
    kit::body(ui, kit::FIRST + kit::UNDER + kit::FIELD + kit::END_FIELD, |ui, x, _w, top| {
        let ink = top + kit::FIRST;
        kit::label(ui, x, ink, &ff("Icon Size"));
        let size = p.spec.get(&size_key).and_then(|v| v.parse::<f32>().ok());
        if let Some(v) = kit::number(ui, kit::field(x, ink, kit::HALF), egui::Id::new(("tf-icon-size", id, prefix)), size) {
            match v { Some(v) if v > 0.0 => { p.spec.insert(size_key.clone(), crate::export::codegen::dart_f32(v)); } _ => { p.spec.remove(&size_key); } }
        }
        kit::label(ui, x + kit::RIGHT, ink, &ff("Icon Color"));
        let mut c = crate::editor::property::widget_specs::decode_color(p.spec.get(&color_key).map(String::as_str).unwrap_or(""));
        let before = c.clone();
        kit::color(ui, kit::field(x + kit::RIGHT, ink, kit::HALF), ("tf-icon-color", id, prefix), &mut c, theme, ColorRef::None, false);
        if c != before {
            if c == ColorRef::None { p.spec.remove(&color_key); } else { p.spec.insert(color_key.clone(), crate::editor::property::widget_specs::encode_color(&c)); }
        }
    });
}
fn prefix_look(ui: &mut Ui, ctx: &mut PanelCtx) {
    if !ctx.props.icon().is_empty() && ctx.props.icon() != "star" { icon_look_rows(ui, ctx, "prefix"); }
}
fn suffix_rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    if !ctx.props.spec.get("trailing_icon").is_some_and(|i| !i.is_empty()) { return; }
    if fullapp_ui::control::add_animated(ui, &t!("build-panel-text-field-remove-icon"), true).clicked() { ctx.props.spec.remove("trailing_icon"); return; }
    icon_look_rows(ui, ctx, "trailing");
}
fn autocomplete_section(ui: &mut Ui, ctx: &mut PanelCtx) {
    if !field_on(ctx.props, "autocomplete") { return; }
    let q = ctx.query.to_string();
    crate::editor::property::section(ui, &q, &ff("Autocomplete Properties"), "autocomplete options style height elevation background", |ui| {
        let (id, theme, choices, kind) = (ctx.id, ctx.theme, ctx.choices, ctx.kind);
        let bindings = &mut *ctx.bindings;
        let props = &mut *ctx.props;
        macro_rules! fields { () => { &mut crate::widget::field::FieldsMut { kind: Kind::TextField, spec: &mut props.spec, bindings: &mut *bindings } }; }
        let options = autocomplete_options(&props.spec);
        let bound = bindings.contains_key(OPTIONS_BINDING);
        let open_options = !bound && ui.data(|d| d.get_temp::<bool>(egui::Id::new(("tf-ac-options", id)))).unwrap_or(true);
        let open_style = ui.data(|d| d.get_temp::<bool>(egui::Id::new(("tf-ac-style", id)))).unwrap_or(true);
        let head = 13.0;
        let list = head + 45.0;
        let add = list + options.len() as f32 * 41.0 + 3.0;
        let style = if open_options { add + 42.0 } else { head + 40.0 };
        let size = style + 30.0;
        let color = size + kit::PITCH + 1.0;
        let option_ink = color + kit::PITCH + 4.0;
        let option_h = kit::style_group_height(crate::editor::property::widget_specs::spec_style(props, kind, "option").button().text_shadows.len(), false);
        let substring_ink = option_ink + kit::UNDER + option_h + kit::END_FIELD + 24.0;
        let substring_h = kit::style_group_height(crate::editor::property::widget_specs::spec_style(props, kind, "substring").button().text_shadows.len(), false);
        let h = if open_style { substring_ink + kit::UNDER + substring_h + kit::END_FIELD } else { style + kit::END_SWITCH };
        kit::body(ui, h, |ui, x, w, top| {
            let mut opts = options.clone();
            let (o, t) = kit::sub_head(ui, x, w, top + head, egui::Id::new(("tf-ac-options", id)), &ff("Autocomplete Options"));
            kit::gear(ui, t, "Autocomplete Options", id, OPTIONS_BINDING, VarType::String, bindings, choices);
            if o {
                let g = egui::Rect::from_min_size(egui::pos2(x - 2.0, top + head + 25.0), egui::vec2(0.0, 16.0));
                field_gear(ui, g, "Autocomplete Option", id, "autocompleteOption", VarType::String, fields!(), choices);
                let mut remove = None;
                for (i, opt) in opts.iter_mut().enumerate() {
                    let r = egui::Rect::from_min_size(egui::pos2(x, top + list + i as f32 * 41.0), egui::vec2(w, kit::FIELD));
                    if kit::text_clearable(ui, r, egui::Id::new(("tf-ac-option", id, i)), opt).1 { remove = Some(i); }
                }
                if let Some(i) = remove { opts.remove(i); }
                if kit::link(ui, x, top + add, egui::Id::new(("tf-ac-add", id)), &ff("Add Option")) { opts.push(format!("Option {}", opts.len() + 1)); }
            }
            if opts != options { fields!().set_value("autocompleteOptions", serde_json::to_string(&opts).unwrap_or_default()); }
            if kit::sub_head(ui, x, w, top + style, egui::Id::new(("tf-ac-style", id)), &ff("Autocomplete Style")).0 {
                let mut none = crate::core::bindings::Bindings::new();
                let mut height = Some(fields!().value("autocompleteHeight").parse::<f32>().unwrap_or(200.0));
                let mut percent = false;
                if kit::size(ui, x, top + size, id, &ff("Height"), "autocompleteHeight", &mut height, &mut percent, &mut none, choices) {
                    match height { Some(v) => fields!().set_value("autocompleteHeight", crate::export::codegen::dart_f32(v)), None => { fields!().remove("autocompleteHeight"); } }
                }
                let l = kit::label(ui, x + kit::RIGHT, top + size, &ff("Elevation"));
                field_gear(ui, l, "Elevation", id, "autocompleteElevation", VarType::Double, fields!(), choices);
                let elevation = fields!().value("autocompleteElevation").parse::<f32>().unwrap_or(4.0);
                if let Some(v) = kit::number(ui, kit::field(x + kit::RIGHT, top + size, kit::HALF), egui::Id::new(("tf-ac-elevation", id)), Some(elevation)) {
                    fields!().set_value("autocompleteElevation", crate::export::codegen::dart_f32(v.unwrap_or(0.0)));
                }
                let l = kit::label(ui, x, top + color, &ff("Background Color"));
                field_gear(ui, l, "Background Color", id, "autocompleteColor", VarType::Color, fields!(), choices);
                let mut c = crate::editor::property::widget_specs::decode_color(&fields!().spec.get("autocompleteColor").cloned().unwrap_or_else(|| "Primary Background".into()));
                let before = c.clone();
                kit::color(ui, kit::field(x, top + color, kit::HALF), ("tf-ac-color", id), &mut c, theme, ColorRef::None, false);
                if c != before { fields!().set_value("autocompleteColor", crate::editor::property::widget_specs::encode_color(&c)); }
                let l = kit::label(ui, x + kit::RIGHT, top + color, &ff("Highlight Color"));
                field_gear(ui, l, "Highlight Color", id, "autocompleteHighlightColor", VarType::Color, fields!(), choices);
                let mut c = crate::editor::property::widget_specs::decode_color(&fields!().spec.get("autocompleteHighlightColor").cloned().unwrap_or_else(|| "Secondary Background".into()));
                let before = c.clone();
                kit::color(ui, kit::field(x + kit::RIGHT, top + color, kit::HALF), ("tf-ac-highlight", id), &mut c, theme, ColorRef::None, false);
                if c != before { fields!().set_value("autocompleteHighlightColor", crate::editor::property::widget_specs::encode_color(&c)); }
                for (ink, prefix, name, salt) in [(option_ink, "option", "Text Style", 4), (substring_ink, "substring", "Highlight Text Style", 5)] {
                    kit::label(ui, x, top + ink, &ff(name));
                    let before = autocomplete_style(props, kind, prefix);
                    let mut after = before.clone();
                    kit::style_group(ui, x, w, top + ink + kit::UNDER, id, salt, &mut after, theme, bindings, choices, crate::editor::property::widget_specs::prefixed(prefix), false);
                    kit::store_spec_style(props, prefix, &before, &after);
                }
            }
        });
    });
}
fn additional_layout(p: &WidgetProps) -> AdditionalLayout {
    let mut rows = vec![];
    let mut ink = 14.0;
    let mut put = |name: &'static str, ink: &mut f32, step: f32| { rows.push((name, *ink)); *ink += step; };
    put("enabled", &mut ink, kit::SWITCH_PITCH);
    let clear = field_on(p, "showClearIcon");
    if !clear { put("password", &mut ink, kit::SWITCH_PITCH); }
    if p.obscure() && !clear { put("password-icon", &mut ink, 139.0 - kit::SWITCH_PITCH); put("traversal", &mut ink, kit::SWITCH_PITCH); }
    if !p.obscure() { put("showClearIcon", &mut ink, kit::SWITCH_PITCH); }
    if clear && !p.obscure() { put("clear-icon", &mut ink, 139.0 - kit::SWITCH_PITCH); }
    put("autofocus", &mut ink, kit::SWITCH_PITCH);
    put("enableInteractiveSelection", &mut ink, kit::SWITCH_PITCH);
    put("autocomplete", &mut ink, kit::SWITCH_PITCH);
    let autofill = !field_value(p, "autofillHints").is_empty();
    put("autofillHints", &mut ink, if autofill { 103.0 } else { kit::SWITCH_PITCH });
    put("updateOnFocus", &mut ink, kit::SWITCH_PITCH);
    let delay = field_on(p, "updateOnChange");
    put("updateOnChange", &mut ink, 33.0);
    if delay { put("updateDelay", &mut ink, kit::PITCH); }
    put("readOnly", &mut ink, 29.0);
    put("readOnlyCheck", &mut ink, 34.0);
    for key in ["cursorColor", "keyboardType", "mask", "filter", "textCapitalization", "textInputAction", "maxLength"] { put(key, &mut ink, kit::PITCH); }
    put("maxLengthEnforcement", &mut ink, kit::UNDER + kit::FIELD + 27.0);
    put("hideCounter", &mut ink, kit::END_SWITCH);
    AdditionalLayout { rows, end: ink }
}
fn additional_section(ui: &mut Ui, ctx: &mut PanelCtx) {
    let q = ctx.query.to_string();
    crate::editor::property::section(ui, &q, &ff("Additional Properties"), "keyboard input enabled password clear autofocus selection autocomplete fill hint update read only cursor mask filter capitalization submit max length counter", |ui| {
        let (id, theme, choices) = (ctx.id, ctx.theme, ctx.choices);
        let layout = additional_layout(ctx.props);
        kit::body(ui, layout.end, |ui, x, w, top| {
            let p = &mut *ctx.props;
            let bindings = &mut *ctx.bindings;
            macro_rules! fields { () => { &mut crate::widget::field::FieldsMut { kind: Kind::TextField, spec: &mut p.spec, bindings: &mut *bindings } }; }
            for (row, ink) in layout.rows.iter().map(|(r, i)| (*r, top + *i)) {
                match row {
                    "enabled" => { field_switch(ui, x, w, ink, id, "enabled", "Enabled", true, fields!(), choices); }
                    "password" => {
                        let mut on = p.obscure();
                        let mut none = crate::core::bindings::Bindings::new();
                        if kit::switch(ui, x, w, ink, (id, "password"), &ff("Password Field"), None, &mut none, choices, &mut on) {
                            *p.obscure_mut() = on;
                            *p.password_toggle_mut() = on;
                        }
                    }
                    "password-icon" | "clear-icon" => {
                        let (title, size_key, color_key) = if row == "password-icon" { ("Toggle Hide Password Icon", "passwordIconSize", "passwordIconColor") } else { ("Clear Field Icon", "clearIconSize", "clearIconColor") };
                        let head = ink - 1.0;
                        if kit::sub_head(ui, x, w, head, egui::Id::new(("tf-icon-head", id, row)), &ff(title)).0 {
                            let li = head + 30.0;
                            let l = kit::label(ui, x, li, &ff("Icon Size"));
                            field_gear(ui, l, "Icon Size", id, size_key, VarType::Double, fields!(), choices);
                            let value = fields!().get(size_key).and_then(|i| i.value.parse::<f32>().ok());
                            match kit::number(ui, kit::field(x, li, kit::HALF), egui::Id::new(("tf-icon-size", id, row)), value) {
                                Some(Some(v)) => fields!().set_value(size_key, crate::export::codegen::dart_f32(v)),
                                Some(None) => { fields!().remove(size_key); }
                                None => {}
                            }
                            let l = kit::label(ui, x + kit::RIGHT, li, &ff("Icon Color"));
                            field_gear(ui, l, "Icon Color", id, color_key, VarType::Color, fields!(), choices);
                            let mut c = crate::editor::property::widget_specs::decode_color(&fields!().value(color_key));
                            let before = c.clone();
                            kit::color(ui, kit::field(x + kit::RIGHT, li, kit::HALF), ("tf-icon-color", id, row), &mut c, theme, ColorRef::None, false);
                            if c != before { fields!().set_value(color_key, crate::editor::property::widget_specs::encode_color(&c)); }
                        }
                    }
                    "traversal" => {
                        let mut on = p.password_icon_traversal();
                        if kit::switch(ui, x, w, ink, (id, "traversal"), &ff("Allow Keyboard Traversal"), Some((id, "password_icon_traversal", VarType::Boolean)), bindings, choices, &mut on) { *p.password_icon_traversal_mut() = on; }
                    }
                    "showClearIcon" => { field_switch(ui, x, w, ink, id, "showClearIcon", "Show Clear Field Icon", true, fields!(), choices); }
                    "autofocus" => { field_switch(ui, x, w, ink, id, "autofocus", "Autofocus", true, fields!(), choices); }
                    "enableInteractiveSelection" => { field_switch(ui, x, w, ink, id, "enableInteractiveSelection", "Enable Interactive Selection", true, fields!(), choices); }
                    "autocomplete" => { field_switch(ui, x, w, ink, id, "autocomplete", "Autocomplete", false, fields!(), choices); }
                    "autofillHints" => {
                        let value = fields!().value("autofillHints");
                        let mut on = !value.is_empty();
                        let mut none = crate::core::bindings::Bindings::new();
                        if kit::switch(ui, x, w, ink, (id, "autofill"), &ff("Auto Fill Hint"), None, &mut none, choices, &mut on) {
                            if on { fields!().set_value("autofillHints", AUTOFILL[0].0); } else { fields!().remove("autofillHints"); }
                        } else if on {
                            let li = ink + 33.0;
                            kit::label(ui, x, li, &ff("Auto Fill Hint Options"));
                            let current = AUTOFILL.iter().position(|(v, _)| *v == value);
                            let labels: Vec<String> = AUTOFILL.iter().map(|(_, l)| ff(l)).collect();
                            let labels: Vec<&str> = labels.iter().map(String::as_str).collect();
                            if let Some(i) = kit::select(ui, kit::field(x, li, w), egui::Id::new(("tf-autofill", id)), &current.map(|i| ff(AUTOFILL[i].1)).unwrap_or_default(), &labels, current, 8) {
                                fields!().set_value("autofillHints", AUTOFILL[i].0);
                            }
                        }
                    }
                    "updateOnFocus" => { field_switch(ui, x, w, ink, id, "updateOnFocus", "Update Page On Focus Change", true, fields!(), choices); }
                    "updateOnChange" => { field_switch(ui, x, w, ink, id, "updateOnChange", "Update Page On Text Change", false, fields!(), choices); }
                    "updateDelay" => {
                        let l = kit::label(ui, x, ink, &ff("Update Delay (ms)"));
                        field_gear(ui, l, "Update Delay (ms)", id, "updateDelay", VarType::Double, fields!(), choices);
                        let value = fields!().value("updateDelay").parse::<f32>().unwrap_or(2000.0);
                        if let Some(v) = kit::number(ui, kit::field(x, ink, kit::HALF), egui::Id::new(("tf-delay", id)), Some(value)) {
                            fields!().set_value("updateDelay", crate::export::codegen::dart_f32(v.unwrap_or(0.0).max(0.0)));
                        }
                    }
                    "readOnly" => {
                        let l = kit::label(ui, x, ink, &ff("Read Only"));
                        field_gear(ui, l, "Read Only", id, "readOnly", VarType::Boolean, fields!(), choices);
                    }
                    "readOnlyCheck" => {
                        let mut on = fields!().on("readOnly");
                        if kit::check(ui, x, ink, (id, "read-only"), &ff("Read Only"), &mut on) { fields!().set_value("readOnly", if on { "true" } else { "false" }); }
                    }
                    "cursorColor" => {
                        let l = kit::label(ui, x, ink, &ff("Cursor Color"));
                        field_gear(ui, l, "Cursor Color", id, "cursorColor", VarType::Color, fields!(), choices);
                        let mut c = crate::editor::property::widget_specs::decode_color(&fields!().value("cursorColor"));
                        let before = c.clone();
                        kit::color(ui, kit::field(x, ink, kit::HALF), ("tf-cursor", id), &mut c, theme, ColorRef::None, false);
                        if c != before { fields!().set_value("cursorColor", crate::editor::property::widget_specs::encode_color(&c)); }
                    }
                    "maxLength" => {
                        let l = kit::label(ui, x, ink, &ff("Max Length"));
                        field_gear(ui, l, "Max Length", id, "maxLength", VarType::Integer, fields!(), choices);
                        let value = fields!().value("maxLength").parse::<f32>().ok().filter(|v| *v > 0.0);
                        match kit::integer(ui, kit::field(x, ink, kit::HALF), egui::Id::new(("tf-max-length", id)), value) {
                            Some(Some(v)) => fields!().set_value("maxLength", format!("{}", v.round().max(0.0) as i64)),
                            Some(None) => { fields!().remove("maxLength"); }
                            None => {}
                        }
                    }
                    "hideCounter" => { field_switch(ui, x, w, ink, id, "hideCounter", "Hide Max Length Counter", false, fields!(), choices); }
                    key => {
                        let (name, list, gear, unset): (&str, &[(&str, &str)], bool, &str) = match key {
                            "keyboardType" => ("Keyboard Type", KEYBOARD, true, "Text"),
                            "mask" => ("Mask", MASKS, false, "None"),
                            "filter" => ("Filter", FILTERS, false, "None"),
                            "textCapitalization" => ("Capitalization", CAPITALIZATION, false, "None"),
                            "textInputAction" => ("Submit Type", SUBMIT, false, "None"),
                            _ => ("Max Length Enforcement", ENFORCEMENT, false, "Unset"),
                        };
                        let static_key: &'static str = match key { "keyboardType" => "keyboardType", "mask" => "mask", "filter" => "filter", "textCapitalization" => "textCapitalization", "textInputAction" => "textInputAction", _ => "maxLengthEnforcement" };
                        let l = kit::label(ui, x, ink, &ff(name));
                        if gear { field_gear(ui, l, name, id, static_key, VarType::String, fields!(), choices); }
                        let value = fields!().value(static_key);
                        let current = list.iter().position(|(v, _)| *v == value);
                        let labels: Vec<String> = list.iter().map(|(_, l)| ff(l)).collect();
                        let labels: Vec<&str> = labels.iter().map(String::as_str).collect();
                        let shown = ff(current.map(|i| list[i].1).unwrap_or(unset));
                        if let Some(i) = kit::select(ui, kit::field(x, ink, w), egui::Id::new(("tf-list", id, static_key)), &shown, &labels, current, 8) {
                            fields!().set_value(static_key, list[i].0);
                        }
                    }
                }
            }
        });
    });
}
#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::TextField).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), crate::widget::text_field::SPEC.props.len());
        assert_eq!(props["labelText"]["default"], json!("Label here..."));
        assert_eq!(props["labelText"]["bindable"], json!("label"));
        assert_eq!(props["hintText"]["bindable"], json!("hint"));
        assert_eq!(props["borderType"]["default"], json!(null));
        assert_eq!(props["borderType"]["choices"], json!(["outline", "underline", "none"]));
        assert_eq!(props["filled"]["default"], json!(true));
        assert_eq!(props["borderWidth"]["default"], json!(2.0));
        assert_eq!(props["borderColor"]["default"], json!("Alternate"));
        assert_eq!(props["prefixIcon"]["default"], json!("star"));
        assert_eq!(props["contentPadding"]["type"], json!("object"));
        assert_eq!(props["customLabelStyle"]["default"], json!(null));
        assert_eq!(props["passwordIconAllowKeyboardTraversal"]["default"], json!(true));
        assert_eq!(props["initialValue"]["bindable"], json!("value"));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("TextField");
        let field = Node::new(Kind::TextField);
        let id = field.id;
        p.pages[0].root.children.push(field);
        let set = json!({ "initialValue": "Ada", "labelText": "Name", "hintText": "Your name", "customLabelStyle": true, "labelColor": "Primary", "labelFontSize": 12,
            "customHintStyle": true, "hintThemeStyle": "Body Small", "borderType": "underline", "filled": false, "borderColor": "#FF5722", "fillColor": null, "focusBorderColor": "Secondary",
            "errorBorderColor": "Error", "borderWidth": 1, "borderRadius": 4, "hoverColor": "#80112233", "contentPadding": [8, 4, 8, 4], "isDense": true, "alignLabelWithHint": true,
            "prefixIcon": "person", "obscureText": true, "showPasswordToggle": true, "passwordIconAllowKeyboardTraversal": false, "fontSize": 15, "themeStyle": "Body Large", "textAlign": "center" });
        crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.text_field().border_type.as_str(), n.props.text_field().not_filled, n.props.spec.get("label.size").map(String::as_str)), ("Underline", true, Some("12")));
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = format!("            TextFormField(\n              initialValue: (_values['{id}'] ?? 'Ada').toString(),\n              focusNode: _focus['{id}'],\n              onChanged: (v) async {{\nsafeSetState(() {{ _values['{id}'] = v; }});\n}},\n              obscureText: !(_values['{id}_visibility'] as bool? ?? false),\n              decoration: InputDecoration(\n                suffixIcon: InkWell(\n                  onTap: () async {{ safeSetState(() => _values['{id}_visibility'] = !(_values['{id}_visibility'] as bool? ?? false)); }},\n                  focusNode: FocusNode(skipTraversal: !(false)),\n                  child: Icon((_values['{id}_visibility'] as bool? ?? false) ? Icons.visibility_outlined : Icons.visibility_off_outlined,),\n                ),\n                labelText: 'Name',\n                labelStyle: context.appTextStyles.labelMedium.override(color: context.appColors.primary, fontSize: 12.0),\n                hintStyle: context.appTextStyles.bodySmall,\n                hintText: 'Your name',\n                floatingLabelBehavior: FloatingLabelBehavior.always,\n                enabledBorder: UnderlineInputBorder(borderSide: BorderSide(color: Color(0xFFFF5722), width: 1.0), borderRadius: BorderRadius.circular(4.0)),\n                focusedBorder: UnderlineInputBorder(borderSide: BorderSide(color: context.appColors.secondary, width: 1.0), borderRadius: BorderRadius.circular(4.0)),\n                errorBorder: UnderlineInputBorder(borderSide: BorderSide(color: context.appColors.error, width: 1.0), borderRadius: BorderRadius.circular(4.0)),\n                focusedErrorBorder: UnderlineInputBorder(borderSide: BorderSide(color: context.appColors.error, width: 1.0), borderRadius: BorderRadius.circular(4.0)),\n                hoverColor: Color(0x80112233),\n                contentPadding: EdgeInsetsDirectional.fromSTEB(8.0, 4.0, 8.0, 4.0),\n                isDense: true,\n                alignLabelWithHint: true,\n                filled: false,\n                fillColor: Colors.transparent,\n                prefixIcon: Icon(Icons.person),\n              ),\n              style: context.appTextStyles.bodyLarge.override(color: context.appColors.primaryText, fontSize: 15.0),\n              textAlign: TextAlign.center,\n            ),\n");
        assert!(code.contains(&expected), "{code}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["borderType"], &view["props"]["contentPadding"], &view["props"]["labelFontSize"], &view["props"]["filled"]), (&json!("underline"), &json!([8.0, 4.0, 8.0, 4.0]), &json!(12), &json!(false)));
        assert!(view["props"].get("spec").is_none() && view["props"].get("text_field").is_none(), "{view}");
        assert!(crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "borderType": "dashed" }) }).is_err());
        assert!(crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "contentPadding": [1, 2] }) }).is_err());
    }

    fn bug_project() -> Project {
        let mut p = Project::blank("Bugs");
        p.app_state.push(crate::core::model::Variable::new("value", crate::core::model::VarType::Double, "4"));
        p.app_state.push(crate::core::model::Variable::new("name", crate::core::model::VarType::String, "Ada"));
        p.app_state.push(crate::core::model::Variable::new("tint", crate::core::model::VarType::Color, "#FF5722"));
        p
    }

    fn bind(n: &mut Node, key: &str, name: &str, ty: &str) {
        n.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
    }

    #[test]
    fn custom_style_font_size_variables_are_exported() {
        let mut p = bug_project();
        let mut radio = Node::new(Kind::RadioButton);
        bind(&mut radio, "selected.size", "value", "Double");
        let mut group = Node::new(Kind::CheckboxGroup);
        bind(&mut group, "unchecked.size", "value", "Double");
        let mut field = Node::new(Kind::TextField);
        for key in ["label", "hint", "error"] {
            field.props.spec.insert(format!("{key}.custom"), "true".into());
            bind(&mut field, &format!("{key}.size"), "value", "Double");
        }
        p.pages[0].root.children = vec![radio, group, field];
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        for expected in ["selectedTextStyle: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText, fontSize: (value).toDouble())",
            "uncheckedTextStyle: context.appTextStyles.bodyMedium.override(fontSize: (value).toDouble())",
            "labelStyle: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText, fontSize: (value).toDouble())",
            "hintStyle: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText, fontSize: (value).toDouble())",
            "errorStyle: context.appTextStyles.bodySmall.override(color: context.appColors.error, fontSize: (value).toDouble())"] {
            assert!(code.contains(expected), "{expected}\n{code}");
        }
    }

    #[test]
    fn the_initial_value_variable_is_exported() {
        let mut p = bug_project();
        let mut field = Node::new(Kind::TextField);
        field.props.text_field_mut().initial_value = "typed".into();
        bind(&mut field, "value", "name", "String");
        let id = field.id;
        let mut number = Node::new(Kind::TextField);
        bind(&mut number, "value", "value", "Double");
        let number_id = number.id;
        p.pages[0].root.children = vec![field, number];
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains(&format!("initialValue: (_values['{id}'] ?? name).toString(),")), "{code}");
        assert!(code.contains(&format!("initialValue: (_values['{number_id}'] ?? value).toString(),")), "{code}");
    }

    #[test]
    fn a_fixed_width_is_exported() {
        let mut p = bug_project();
        let mut fixed = Node::new(Kind::TextField);
        fixed.props.width_mode = crate::core::model::SizeMode::Fixed;
        fixed.props.width = 240.0;
        let mut percent = Node::new(Kind::TextField);
        percent.props.width_mode = crate::core::model::SizeMode::Fixed;
        percent.props.width = 50.0;
        percent.props.spec.insert("width_unit".into(), "%".into());
        p.pages[0].root.children = vec![fixed, percent];
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("SizedBox(width: 240.0, child:\n") && code.contains("SizedBox(width: MediaQuery.sizeOf(context).width * 0.50, child:\n"), "{code}");
        let mut bound = Node::new(Kind::TextField);
        bound.props.width_mode = crate::core::model::SizeMode::Fixed;
        bind(&mut bound, "width", "value", "Double");
        p.pages[0].root.children = vec![bound, Node::new(Kind::TextField)];
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert_eq!(code.matches("SizedBox(").count(), 1, "{code}");
    }

    #[test]
    fn an_older_unset_focus_border_keeps_its_primary() {
        let primary = serde_json::json!({ "Theme": "Primary" });
        let mut full = serde_json::json!({ "kind": "TextField", "props": { "text_field": { "focus_border_color": "None" } } });
        crate::core::storage::upgrade_to_format_8(&mut full, false);
        assert_eq!(full["props"]["text_field"]["focus_border_color"], primary);
        let mut compact = serde_json::json!({ "kind": "TextField", "props": {} });
        crate::core::storage::upgrade_to_format_8(&mut compact, true);
        assert_eq!(compact["props"]["text_field"]["focus_border_color"], primary);
        let mut set = serde_json::json!({ "kind": "TextField", "props": { "text_field": { "focus_border_color": { "Theme": "Error" } } } });
        crate::core::storage::upgrade_to_format_8(&mut set, true);
        assert_eq!(set["props"]["text_field"]["focus_border_color"], serde_json::json!({ "Theme": "Error" }));
    }

    #[test]
    fn the_palette_field_is_flutterflows() {
        let mut p = Project::blank("Palette");
        let mut field = Node::new(Kind::TextField);
        super::palette_defaults(&mut field);
        let id = field.id;
        assert_eq!((field.props.hint().as_str(), field.props.label().as_str(), field.props.width, field.props.border_width(), field.props.text_field().dense), ("TextField", "", 200.0, 1.0, true));
        assert_eq!(crate::editor::property::widget_specs::text(&field.props, Kind::TextField, "hint.style"), "Label Medium");
        p.pages[0].root.children.push(field);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        for expected in ["SizedBox(width: 200.0, child:", "labelStyle: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText),", "hintStyle: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText),", "hintText: 'TextField',",
            "enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: Color(0x00000000), width: 1.0), borderRadius: BorderRadius.circular(8.0)),",
            "focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: Color(0x00000000), width: 1.0), borderRadius: BorderRadius.circular(8.0)),",
            "errorBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.error, width: 1.0)", "isDense: true,", "fillColor: context.appColors.secondaryBackground,",
            "cursorColor: context.appColors.primaryText,", "maxLines: 1,"] {
            assert!(code.contains(expected), "{expected}\n{code}");
        }
        assert!(!code.contains("labelText:") && !code.contains("prefixIcon:"), "{code}");
        let back: Project = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        let n = back.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.hint().as_str(), n.props.spec["cursorColor"].as_str()), ("TextField", "Primary Text"));
    }

    #[test]
    fn the_custom_styles_keep_their_whole_group() {
        use crate::editor::property::form_kit as kit;
        let mut p = Project::blank("Styles");
        let mut field = Node::new(Kind::TextField);
        super::palette_defaults(&mut field);
        let before = crate::editor::property::widget_specs::spec_style(&field.props, Kind::TextField, "label");
        assert_eq!((before.style().as_str(), before.color()), ("Label Medium", &crate::core::model::ColorRef::None));
        let mut after = before.clone();
        after.button_mut().font_family = "Roboto".into();
        after.button_mut().font_weight = 700;
        *after.italic_mut() = true;
        after.button_mut().letter_spacing = 1.5;
        after.button_mut().text_shadows.push([2.0, 2.0, 2.0]);
        after.button_mut().text_shadow_colors.push(crate::core::model::ColorRef::theme("Secondary Text"));
        *after.color_mut() = crate::core::model::ColorRef::theme("Primary");
        kit::store_spec_style(&mut field.props, "label", &before, &after);
        let id = field.id;
        p.pages[0].root.children.push(field);
        let back: Project = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        let n = back.pages[0].root.find(id).unwrap();
        assert_eq!(crate::editor::property::widget_specs::spec_style(&n.props, Kind::TextField, "label"), after);
        let code = crate::export::codegen::widgets_page_file(&back, &back.pages[0]).text;
        assert!(code.contains("labelStyle: context.appTextStyles.labelMedium.override(color: context.appColors.primary, fontWeight: FontWeight.w700, fontFamily: 'Roboto', fontStyle: FontStyle.italic, letterSpacing: 1.5, shadows: ["), "{code}");
        let mut props = n.props.clone();
        kit::clear_spec_style(&mut props, "label");
        assert!(props.spec.keys().all(|k| !k.starts_with("label.") || k == "label.custom"), "{:?}", props.spec);
    }

    #[test]
    fn the_additional_properties_are_written() {
        use crate::core::bindings::Input;
        use crate::core::model::VarType;
        let mut p = Project::blank("Additional");
        let mut clear = Node::new(Kind::TextField);
        super::palette_defaults(&mut clear);
        for (k, ty, v) in [("showClearIcon", VarType::Boolean, "true"), ("clearIconSize", VarType::Double, "20"), ("clearIconColor", VarType::String, "Primary"), ("enabled", VarType::Boolean, "false"),
            ("autofillHints", VarType::String, "AutofillHints.email"), ("updateOnFocus", VarType::Boolean, "true"), ("readOnly", VarType::Boolean, "true")] {
            crate::widget::field::write(&mut clear.props, k, Input::literal(ty, v));
        }
        let layout = super::additional_layout(&clear.props);
        let names: Vec<&str> = layout.rows.iter().map(|r| r.0).collect();
        assert!(!names.contains(&"password") && names.contains(&"clear-icon"), "{names:?}");
        let mut password = Node::new(Kind::TextField);
        super::palette_defaults(&mut password);
        *password.props.obscure_mut() = true;
        *password.props.password_toggle_mut() = true;
        crate::widget::field::write(&mut password.props, "passwordIconColor", Input::literal(VarType::String, "Secondary Text"));
        let layout = super::additional_layout(&password.props);
        let names: Vec<&str> = layout.rows.iter().map(|r| r.0).collect();
        assert!(names.contains(&"password-icon") && names.contains(&"traversal") && !names.contains(&"showClearIcon"), "{names:?}");
        p.pages[0].root.children = vec![clear, password];
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        for expected in ["suffixIcon: IconButton(icon: Icon(Icons.clear, size: 20.0, color: context.appColors.primary,)", "enabled: false,", "autofillHints: [AutofillHints.email],",
            "Focus(onFocusChange: (hasFocus) => safeSetState(() {})", "readOnly: true,", "Icons.visibility_off_outlined, color: context.appColors.secondaryText,)"] {
            assert!(code.contains(expected), "{expected}\n{code}");
        }
    }

    #[test]
    fn an_empty_label_writes_no_label_text() {
        let mut p = bug_project();
        let mut field = Node::new(Kind::TextField);
        field.props.label_mut().clear();
        let mut bound = Node::new(Kind::TextField);
        bound.props.label_mut().clear();
        bind(&mut bound, "label", "name", "String");
        p.pages[0].root.children = vec![field, bound];
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(!code.contains("labelText: '',") && code.matches("labelText: ").count() == 1 && code.contains("labelText: name,"), "{code}");
    }
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::forms::{self as f, Dart};
    let dart = crate::editor::property::inspector::apply_advanced(&code_with(&Gen::new(cx.project), n, false).flat(), n, cx.project);
    let call = Dart::parse(&dart).unwrap_or_default();
    let field = call.find("TextFormField").unwrap_or_default();
    let value = match f::rt_val(cx, n) {
        Some(v) => v.text.clone(),
        None => crate::render::resolve_text(cx.project, cx.rt, &n.props.text_field().initial_value),
    };
    let error = cx.rt.constants.get(&format!("error.{}", n.id)).cloned();
    let b = f::text_form_field(cx, &field, &value, error, Some(n.id));
    match call.name.as_str() {
        "SizedBox" => {
            let w = call.get("width").and_then(|v| f::dart_len(cx, v));
            crate::render::layout::compose::sized_box(&mut cx.tree, w, None, Some(b))
        }
        _ => b,
    }
}
