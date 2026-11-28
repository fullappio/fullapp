pub(crate) use crate::widget::drop_down::*;
use crate::export::codegen::Gen;
use crate::editor::property::form_kit as kit;
use crate::core::model::{ColorRef, Kind, Node, SizeMode, VarType};
use egui::Ui;
use super::options;
use super::panel::{Editor, PanelCtx, Row, Section};
use crate::editor::tone::ff;
use fullapp_i18n::t;

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::DropDown, panel: &PANEL, sections: &SECTIONS, build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
static SECTIONS: [Section; 9] = [
    Section::Titled("Initial Configuration", "initial option value hint text", &[Row::Editor(Editor::Custom(initial_rows))]),
    Section::Always(&[Row::Editor(Editor::Custom(disable_section))]),
    Section::Titled("DropDown Multi Select", "allow multi select", &[Row::Editor(Editor::Custom(multi_rows))]),
    Section::Titled("DropDown Search", "is searchable search hint text", &[Row::Editor(Editor::Custom(search_rows))]),
    Section::Titled("DropDown Text Style", "theme text style font family weight size color line height letter spacing shadows overflow", &[Row::Editor(Editor::Custom(text_rows))]),
    Section::Titled("DropDown Properties", "width height max height margin", &[Row::Editor(Editor::Custom(size_rows))]),
    Section::Titled("DropDown Style", "fill color menu elevation border width radius focus hides underline fix position menu offset", &[Row::Editor(Editor::Custom(style_rows))]),
    Section::Titled("Icon Properties", "icon size color", &[Row::Editor(Editor::Custom(icon_rows))]),
    Section::When(|p| !crate::editor::property::widget_specs::on(p, Kind::DropDown, "fix_position"),
        &[Section::Titled("DropDown Label Text", "label text style", &[Row::Editor(Editor::Custom(label_rows))])]),
];
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let id = ctx.id;
    let labelled = labels_on(ctx.props);
    let from_variable = options::options_from_variable(ui, ctx);
    let tips = [ff("Reset options"), ff("Generate options from a data type")];
    if kit::head_icons(ui, egui::Id::new(("dd-head", id)), &[('\u{e148}', "lucide-light", tips[0].as_str()), ('\u{e959}', "flutterflow-icons", tips[1].as_str())]) == Some(0) {
        *ctx.props.options_mut() = vec!["Option 1".into(), "Option 2".into(), "Option 3".into()];
    }
    let n = if from_variable { 0 } else { ctx.props.options().len() };
    let first = if labelled { 3.0 } else { kit::FIRST };
    let last_bottom = if n == 0 { first } else if labelled { first + (n as f32 - 1.0) * 40.0 + kit::FIELD } else { first + (n as f32 - 1.0) * kit::PITCH + kit::UNDER + kit::FIELD };
    let add = last_bottom + if labelled { 13.0 } else { 11.0 };
    let data_type = add + 28.0;
    let switch = if labelled { data_type + kit::UNDER + kit::FIELD + 30.0 } else { add + 41.0 };
    let labels_head = switch + 49.0;
    let h = if labelled { labels_head + 30.0 + (n.max(1) as f32 - 1.0) * kit::PITCH + kit::UNDER + kit::FIELD + kit::END_FIELD } else { switch + 38.0 };
    kit::body(ui, h, |ui, x, w, top| {
        let (theme, choices) = (ctx.theme, ctx.choices);
        let bindings = &mut *ctx.bindings;
        let p = &mut *ctx.props;
        let _ = theme;
        let mut opts = p.options().clone();
        let mut labels: Vec<String> = p.spec.get("option_label_list").map(|s| s.split('\n').map(str::to_string).collect()).unwrap_or_default();
        if n > 0 {
            let (_, remove) = if labelled { kit::options(ui, x, w, top + first, id, "dd", &mut opts, false, bindings, choices) } else { kit::options(ui, x, w, top + first, id, "dd", &mut opts, true, bindings, choices) };
            if let Some(i) = remove { opts.remove(i); if i < labels.len() { labels.remove(i); } }
        }
        if !from_variable && kit::link(ui, x, top + add, egui::Id::new(("dd-add", id)), &ff("Add Option")) { opts.push(format!("Option {}", opts.len() + 1)); }
        if opts != *p.options() { *p.options_mut() = opts; }
        if labelled {
            kit::label(ui, x, top + data_type, &ff("Option Value Data Type"));
            let shown = p.spec.get("option_type").cloned().unwrap_or_else(|| "String".into());
            if let Some(i) = kit::select(ui, kit::field(x, top + data_type, w), egui::Id::new(("dd-type", id)), &shown, &DATA_TYPES, DATA_TYPES.iter().position(|t| *t == shown), 3) {
                if i == 0 { p.spec.remove("option_type"); } else { p.spec.insert("option_type".into(), DATA_TYPES[i].into()); }
            }
        }
        let mut on = labelled;
        let mut none = crate::core::bindings::Bindings::new();
        if kit::switch(ui, x, w, top + switch, (id, "dd-labels"), &ff("Add Option Labels"), None, &mut none, choices, &mut on) {
            p.spec.insert("option_labels".into(), on.to_string());
            if on && labels.iter().all(|l| l.is_empty()) { labels = p.options().clone(); }
        }
        if labelled && on {
            let head = top + labels_head;
            let (_, t) = kit::sub_head(ui, x, w, head, egui::Id::new(("dd-labels-head", id)), &ff("Define Options Labels"));
            kit::gear(ui, t, &ff("Define Options Labels"), id, "option_labels", VarType::String, bindings, choices);
            let lucide = egui::FontId::new(15.0, egui::FontFamily::Name("lucide-light".into()));
            if crate::editor::property::common_props::icon_button(ui, egui::pos2(x + w - 68.0, head + 5.0), '\u{e148}', lucide, egui::Id::new(("dd-labels-reset", id)), &ff("Reset labels")).clicked() { labels = p.options().clone(); }
            crate::editor::property::common_props::icon_button(ui, egui::pos2(x + w - 40.0, head + 5.0), '\u{e959}', egui::FontId::new(15.0, egui::FontFamily::Name("flutterflow-icons".into())), egui::Id::new(("dd-labels-type", id)), &ff("Generate labels from a data type"));
            for i in 0..p.options().len() {
                while labels.len() <= i { labels.push(String::new()); }
                let li = head + 30.0 + i as f32 * kit::PITCH;
                let key: &'static str = ["label_0", "label_1", "label_2", "label_3", "label_4", "label_5", "label_6", "label_7", "label_8", "label_9"].get(i).copied().unwrap_or("label_n");
                kit::labelled(ui, x, li, &t!("build-panel-drop-down-label-number", number = (i + 1).to_string()), Some((id, key, VarType::String)), bindings, choices);
                kit::text_field(ui, kit::field(x, li, w), egui::Id::new(("dd-label", id, i)), &mut labels[i], "");
            }
        }
        if p.spec.get("option_labels").is_some_and(|v| v == "true") {
            let joined = labels.join("\n");
            if p.spec.get("option_label_list") != Some(&joined) { p.spec.insert("option_label_list".into(), joined); }
        }
    });
}
fn initial_rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    let multi = crate::editor::property::widget_specs::on(ctx.props, Kind::DropDown, "multi");
    kit::body(ui, kit::FIRST + kit::PITCH + kit::UNDER + kit::FIELD + kit::END_FIELD, |ui, x, w, top| {
        let (id, choices) = (ctx.id, ctx.choices);
        let bindings = &mut *ctx.bindings;
        let p = &mut *ctx.props;
        let ink = top + kit::FIRST;
        if multi {
            kit::labelled(ui, x, ink, &ff("Initial Option Values"), Some((id, "initial_options", VarType::String)), bindings, choices);
            let r = kit::field(x, ink, w);
            if !kit::bound(ui, r, id, "initial_options", bindings) { kit::unset_box(ui, r, egui::Id::new(("dd-initial-values", id))); }
        } else {
            kit::labelled(ui, x, ink, &ff("Initial Option Value"), Some((id, "initial_option", VarType::String)), bindings, choices);
            let r = kit::field(x, ink, w);
            if !kit::bound(ui, r, id, "initial_option", bindings) { kit::text_field(ui, r, egui::Id::new(("dd-initial", id)), &mut p.form_mut().initial_option, ""); }
        }
        let ink = ink + kit::PITCH;
        kit::labelled(ui, x, ink, &ff("Hint Text"), Some((id, "hint", VarType::String)), bindings, choices);
        let r = kit::field(x, ink, w);
        if !kit::bound(ui, r, id, "hint", bindings) { kit::text_field(ui, r, egui::Id::new(("dd-hint", id)), p.hint_mut(), ""); }
    });
}
fn disable_section(ui: &mut Ui, ctx: &mut PanelCtx) {
    let on = ctx.props.form().disabled;
    let saved = ui.spacing().item_spacing.y;
    let h = 22.0 + if on { 31.0 + kit::FIELD + 9.0 } else { 29.0 };
    kit::body(ui, h, |ui, x, w, top| {
        let (id, choices) = (ctx.id, ctx.choices);
        let ink = top + 21.0;
        let mut value = on;
        if kit::title_switch(ui, x, w, ink, (id, "dd-disable"), &ff("Disable Dropdown"), &mut value) { ctx.props.form_mut().disabled = value; }
        if on {
            let r = egui::Rect::from_min_size(egui::pos2(x, ink + 31.0), egui::vec2(w, kit::FIELD));
            if !kit::bound(ui, r, id, "disabled", ctx.bindings) {
                let resp = kit::unset_box(ui, r, egui::Id::new(("dd-disabled-var", id)));
                crate::editor::property::page_panel::variable_popup(ui, &resp, r.left_center(), egui::Id::new(("dd-disabled-popup", id)), VarType::Boolean, "disabled", ctx.bindings, choices);
            }
        }
    });
    crate::editor::property::section_rule(ui);
    ui.spacing_mut().item_spacing.y = saved;
}
#[allow(clippy::too_many_arguments)]
fn bold_switch(ui: &mut Ui, x: f32, w: f32, ink: f32, id: u64, key: &str, name: &str, p: &mut crate::core::model::WidgetProps) -> bool {
    let mut on = crate::editor::property::widget_specs::on(p, Kind::DropDown, key);
    let changed = kit::title_switch(ui, x, w, ink, (id, name), name, &mut on);
    if changed { p.spec.insert(key.into(), on.to_string()); }
    on
}
fn multi_rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    kit::body(ui, 14.0 + kit::END_SWITCH, |ui, x, w, top| { bold_switch(ui, x, w, top + 14.0, ctx.id, "multi", &ff("Allow Multi Select"), ctx.props); });
}
fn search_rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    let on = crate::editor::property::widget_specs::on(ctx.props, Kind::DropDown, "search");
    let shadows = crate::editor::property::widget_specs::spec_style(ctx.props, Kind::DropDown, "search").button().text_shadows.len();
    let head = 14.0 + 39.0;
    let text = head + 30.0;
    let t = text + kit::PITCH + kit::UNDER;
    let h = if on { t + kit::style_group_height_with(shadows, false, false) + kit::END_FIELD } else { 14.0 + kit::END_SWITCH };
    kit::body(ui, h, |ui, x, w, top| {
        let (id, theme, choices) = (ctx.id, ctx.theme, ctx.choices);
        bold_switch(ui, x, w, top + 14.0, id, "search", &ff("Is Searchable"), ctx.props);
        if !on { return; }
        kit::sub_head(ui, x, w, top + head, egui::Id::new(("dd-search-head", id)), &ff("Search Hint Text"));
        kit::labelled(ui, x, top + text, &ff("Text"), Some((id, "search_hint", VarType::String)), ctx.bindings, choices);
        let r = kit::field(x, top + text, w);
        if !kit::bound(ui, r, id, "search_hint", ctx.bindings) {
            let mut hint = crate::editor::property::widget_specs::text(ctx.props, Kind::DropDown, "search_hint");
            if kit::text_field(ui, r, egui::Id::new(("dd-search-hint", id)), &mut hint, "") { ctx.props.spec.insert("search_hint".into(), hint); }
        }
        let before = crate::editor::property::widget_specs::spec_style(ctx.props, Kind::DropDown, "search");
        let mut after = before.clone();
        kit::style_group_with(ui, x, w, top + t, id, 5, &mut after, theme, ctx.bindings, choices, crate::editor::property::widget_specs::prefixed("search"), false, false);
        kit::store_spec_style(ctx.props, "search", &before, &after);
    });
}
fn label_rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    let shadows = crate::editor::property::widget_specs::spec_style(ctx.props, Kind::DropDown, "label").button().text_shadows.len();
    let text = kit::FIRST;
    let t = text + kit::PITCH + kit::UNDER;
    kit::body(ui, t + kit::style_group_height_with(shadows, false, false) + kit::END_FIELD, |ui, x, w, top| {
        let (id, theme, choices) = (ctx.id, ctx.theme, ctx.choices);
        kit::labelled(ui, x, top + text, &ff("Text"), Some((id, "label_text", VarType::String)), ctx.bindings, choices);
        let r = kit::field(x, top + text, w);
        if !kit::bound(ui, r, id, "label_text", ctx.bindings) {
            let mut label = crate::editor::property::widget_specs::text(ctx.props, Kind::DropDown, "label_text");
            if kit::text_field(ui, r, egui::Id::new(("dd-label-text", id)), &mut label, "") { ctx.props.spec.insert("label_text".into(), label); }
        }
        let before = crate::editor::property::widget_specs::spec_style(ctx.props, Kind::DropDown, "label");
        let mut after = before.clone();
        kit::style_group_with(ui, x, w, top + t, id, 6, &mut after, theme, ctx.bindings, choices, crate::editor::property::widget_specs::prefixed("label"), false, false);
        kit::store_spec_style(ctx.props, "label", &before, &after);
    });
}
fn text_rows(ui: &mut Ui, ctx: &mut PanelCtx) { text_look(ui, ctx.id, ctx.props, ctx.theme, ctx.bindings, ctx.choices); }
fn text_look(ui: &mut Ui, id: u64, p: &mut crate::core::model::WidgetProps, theme: &crate::core::model::Theme, bindings: &mut crate::core::bindings::Bindings, choices: &[crate::core::bindings::Choice]) {
    let t = kit::FIRST + kit::UNDER;
    let h = t + kit::style_group_height_with(p.button().text_shadows.len(), false, false) + kit::END_FIELD;
    kit::body(ui, h, |ui, x, w, top| {
        let unset = p.style().is_empty();
        if unset { *p.style_mut() = "Body Medium".into(); }
        kit::style_group_with(ui, x, w, top + t, id, 0, p, theme, bindings, choices, DD_KEYS, false, false);
        if unset && p.style() == "Body Medium" { p.style_mut().clear(); }
    });
}
fn size_rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    let max = kit::FIRST + 64.0;
    let margin = max + 66.0;
    let frame = margin + 21.0;
    let tokens = ctx.spacing_tokens;
    kit::body(ui, frame + 130.0 + 10.0, |ui, x, w, top| {
        let (id, choices) = (ctx.id, ctx.choices);
        let bindings = &mut *ctx.bindings;
        let p = &mut *ctx.props;
        for (col, (name, key)) in [("Width", "width"), ("Height", "height")].into_iter().enumerate() {
            let (mode, v) = if col == 0 { (p.width_mode, p.width) } else { (p.height_mode, p.height) };
            let mut value = match mode { SizeMode::Auto => None, SizeMode::Fixed => Some(v), SizeMode::Fill => Some(f32::INFINITY) };
            let unit = format!("{key}_unit");
            let mut pct = p.spec.get(&unit).is_some_and(|u| u == "%");
            if kit::size_cell(ui, x + col as f32 * kit::RIGHT, kit::HALF, top + kit::FIRST, id, &ff(name), key, &mut value, &mut pct, true, bindings, choices) {
                let (m, val) = match value { None => (SizeMode::Auto, v), Some(x) if x.is_infinite() => (SizeMode::Fill, v), Some(x) => (SizeMode::Fixed, x) };
                if col == 0 { p.width_mode = m; p.width = val; } else { p.height_mode = m; p.height = val; }
                if pct { p.spec.insert(unit, "%".into()); } else { p.spec.remove(&unit); }
            }
        }
        let mut value = crate::editor::property::widget_specs::opt(p, Kind::DropDown, "max_h");
        let mut pct = p.spec.get("max_h_unit").is_some_and(|u| u == "%");
        if kit::size_cell(ui, x, w, top + max, id, &ff("Max Height"), "max_height", &mut value, &mut pct, false, bindings, choices) {
            p.spec.insert("max_h".into(), value.map(|v| v.to_string()).unwrap_or_default());
            if pct { p.spec.insert("max_h_unit".into(), "%".into()); } else { p.spec.remove("max_h_unit"); }
        }
        kit::label(ui, x, top + margin, &ff("Margin"));
        let mut pad = if p.spec.contains_key("margin") { crate::editor::property::widget_specs::pad(p, Kind::DropDown, "margin") } else { [12.0, 0.0, 12.0, 0.0] };
        let before = pad;
        let pid = egui::Id::new(("dd-margin", id));
        let bar = egui::Rect::from_min_size(egui::pos2(x, top + margin - 7.0), egui::vec2(w, 24.0));
        let uniform = crate::editor::property::common_props::padding_bar(ui, pid, bar, x + 60.0, &mut pad, tokens);
        let fr = egui::Rect::from_min_size(egui::pos2(x, top + frame), egui::vec2(w, if uniform { kit::FIELD } else { 130.0 }));
        if uniform { crate::editor::property::common_props::padding_uniform(ui, pid, fr, &mut pad); } else { crate::editor::property::common_props::padding_frame(ui, pid, fr, &mut pad); }
        if pad != before { p.spec.insert("margin".into(), format!("{},{},{},{}", pad[0], pad[1], pad[2], pad[3])); }
    });
}
#[allow(clippy::too_many_arguments)]
fn spec_color(ui: &mut Ui, r: egui::Rect, id: u64, key: &str, p: &mut crate::core::model::WidgetProps, theme: &crate::core::model::Theme, bindings: &mut crate::core::bindings::Bindings) {
    if kit::bound(ui, r, id, key, bindings) { return; }
    let mut c = crate::editor::property::widget_specs::color(p, Kind::DropDown, key);
    let before = c.clone();
    kit::color(ui, r, ("dd-color", id, key.to_string()), &mut c, theme, ColorRef::None, false);
    if c != before { p.spec.insert(key.into(), crate::editor::property::widget_specs::encode_color(&c)); }
}
fn spec_number(ui: &mut Ui, r: egui::Rect, id: u64, key: &str, bind: &str, p: &mut crate::core::model::WidgetProps, bindings: &mut crate::core::bindings::Bindings) {
    if kit::bound(ui, r, id, bind, bindings) { return; }
    if let Some(v) = kit::number(ui, r, egui::Id::new(("dd-number", id, key.to_string())), crate::editor::property::widget_specs::opt(p, Kind::DropDown, key)) {
        p.spec.insert(key.into(), v.map(|v| v.to_string()).unwrap_or_default());
    }
}
fn style_rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    let fixed = crate::editor::property::widget_specs::on(ctx.props, Kind::DropDown, "fix_position");
    let rows = [kit::FIRST, kit::FIRST + kit::PITCH, kit::FIRST + 2.0 * kit::PITCH];
    let hides = rows[2] + kit::UNDER + kit::FIELD + 27.0;
    let fix = hides + kit::SWITCH_PITCH;
    let offset = fix + 37.0;
    let cells = offset + 25.0;
    let h = if fixed { cells + kit::UNDER + kit::FIELD + kit::END_FIELD } else { fix + kit::END_SWITCH };
    kit::body(ui, h, |ui, x, _w, top| {
        let (id, theme, choices) = (ctx.id, ctx.theme, ctx.choices);
        let bindings = &mut *ctx.bindings;
        let p = &mut *ctx.props;
        let right = x + kit::RIGHT;
        let w = _w;
        kit::labelled(ui, x, top + rows[0], &ff("Fill Color"), Some((id, "fill", VarType::Color)), bindings, choices);
        spec_color(ui, kit::field(x, top + rows[0], kit::HALF), id, "fill", p, theme, bindings);
        kit::labelled(ui, right, top + rows[0], &ff("Menu Elevation"), Some((id, "elevation", VarType::Double)), bindings, choices);
        spec_number(ui, kit::field(right, top + rows[0], kit::HALF), id, "elevation", "elevation", p, bindings);
        kit::labelled(ui, x, top + rows[1], &ff("Border Color"), Some((id, "border_color", VarType::Color)), bindings, choices);
        let r = kit::field(x, top + rows[1], kit::HALF);
        if !kit::bound(ui, r, id, "border_color", bindings) { kit::color(ui, r, ("dd-border", id), p.border_color_mut(), theme, ColorRef::None, false); }
        kit::labelled(ui, right, top + rows[1], &ff("Border Width"), Some((id, "border_w", VarType::Double)), bindings, choices);
        spec_number(ui, kit::field(right, top + rows[1], kit::HALF), id, "border_w", "border_w", p, bindings);
        kit::labelled(ui, x, top + rows[2], &ff("Border Radius"), Some((id, "radius", VarType::Double)), bindings, choices);
        let r = kit::field(x, top + rows[2], kit::HALF);
        if !kit::bound(ui, r, id, "radius", bindings) {
            if let Some(v) = kit::number(ui, r, egui::Id::new(("dd-radius", id)), Some(p.radius())) { *p.radius_mut() = v.unwrap_or(0.0).max(0.0); }
        }
        kit::labelled(ui, right, top + rows[2], &ff("Focus Border Color"), Some((id, "focus_border", VarType::Color)), bindings, choices);
        spec_color(ui, kit::field(right, top + rows[2], kit::HALF), id, "focus_border", p, theme, bindings);
        let mut on = crate::editor::property::widget_specs::on(p, Kind::DropDown, "hides_underline");
        if kit::switch(ui, x, w, top + hides, (id, "dd-hides"), &ff("Hides Underline"), Some((id, "hides_underline", VarType::Boolean)), bindings, choices, &mut on) { p.spec.insert("hides_underline".into(), on.to_string()); }
        let mut on = fixed;
        let mut none = crate::core::bindings::Bindings::new();
        if kit::switch(ui, x, w, top + fix, (id, "dd-fix"), &ff("Fix Position"), None, &mut none, choices, &mut on) { p.spec.insert("fix_position".into(), on.to_string()); }
        if fixed {
            let l = kit::label(ui, x, top + offset, &ff("Menu Offset"));
            if crate::editor::property::common_props::icon_button(ui, egui::pos2(l.right() + 13.0, l.center().y), '\u{e148}', egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), egui::Id::new(("dd-offset-reset", id)), &ff("Reset Menu Offset")).clicked() {
                p.spec.remove("offset_x");
                p.spec.remove("offset_y");
            }
            kit::labelled(ui, x, top + cells, &ff("Horizontal"), Some((id, "offset_x", VarType::Double)), bindings, choices);
            spec_number(ui, kit::field(x, top + cells, kit::HALF), id, "offset_x", "offset_x", p, bindings);
            kit::labelled(ui, right, top + cells, &ff("Vertical"), Some((id, "offset_y", VarType::Double)), bindings, choices);
            spec_number(ui, kit::field(right, top + cells, kit::HALF), id, "offset_y", "offset_y", p, bindings);
        }
    });
}
fn icon_rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    if let Some((r, w)) = ui.data(|d| d.get_temp::<(egui::Rect, f32)>(egui::Id::new("section_head"))) {
        let after = egui::Rect::from_min_size(egui::pos2(r.left(), r.top()), egui::vec2(w, r.height()));
        kit::gear(ui, after, &ff("Icon Properties"), ctx.id, "icon", VarType::String, ctx.bindings, ctx.choices);
    }
    let size = kit::FIRST + 67.0;
    kit::body(ui, size + kit::UNDER + kit::FIELD + kit::END_FIELD, |ui, x, _w, top| {
        let (id, theme, choices, custom) = (ctx.id, ctx.theme, ctx.choices, ctx.custom_icons);
        let bindings = &mut *ctx.bindings;
        let p = &mut *ctx.props;
        kit::label(ui, x, top + kit::FIRST, &ff("Icon"));
        let mut icon = crate::editor::property::widget_specs::text(p, Kind::DropDown, "icon");
        let before = icon.clone();
        kit::icon_chip(ui, kit::field(x, top + kit::FIRST, kit::HALF), ("dd-icon", id), &mut icon, custom);
        if icon != before { p.spec.insert("icon".into(), icon); }
        kit::labelled(ui, x, top + size, &ff("Icon Size"), Some((id, "icon_size", VarType::Double)), bindings, choices);
        spec_number(ui, kit::field(x, top + size, kit::HALF), id, "icon_size", "icon_size", p, bindings);
        kit::labelled(ui, x + kit::RIGHT, top + size, &ff("Icon Color"), Some((id, "icon_color", VarType::Color)), bindings, choices);
        spec_color(ui, kit::field(x + kit::RIGHT, top + size, kit::HALF), id, "icon_color", p, theme, bindings);
    });
}
#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::DropDown).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), crate::widget::drop_down::SPEC.props.len());
        assert_eq!(props["options"]["default"], json!(["Option 1", "Option 2", "Option 3"]));
        assert_eq!(props["options"]["bindable"], json!("options"));
        assert_eq!(props["hintText"]["default"], json!("Select..."));
        assert_eq!(props["multiSelect"]["default"], json!(null));
        assert_eq!(props["borderRadius"]["default"], json!(8.0));
        assert_eq!(props["menuElevation"]["bindable"], json!("elevation"));
        assert_eq!(props["margin"]["type"], json!("object"));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("DropDown");
        let drop = Node::new(Kind::DropDown);
        let id = drop.id;
        p.pages[0].root.children.push(drop);
        let set = json!({ "options": ["Small", "Large"], "initialOption": "Large", "hintText": "Size", "multiSelect": true, "searchable": true, "searchHintText": "Find",
            "maxHeight": 300, "fillColor": "", "menuElevation": 4.5, "borderColor": "#FF5722", "borderWidth": 1, "borderRadius": 6, "focusBorderColor": "Primary",
            "margin": [8, 0, 8, 0], "fixPosition": true, "menuOffsetY": 6, "dropdownIcon": "expand_more", "iconColor": "Primary", "showOptionLabels": true, "optionLabels": ["S", "L"],
            "fontSize": 15, "themeStyle": "Body Small" });
        crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.spec.get("margin").map(String::as_str), n.props.spec.get("fill").map(String::as_str), n.props.spec.get("option_label_list").map(String::as_str)), (Some("8,0,8,0"), Some(""), Some("S\nL")));
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = format!("            FullDropDown<String>(\n              options: ['Small', 'Large'],\n              onChanged: (val) async {{\nsafeSetState(() {{ _values['{id}'] = val; }});\n}},\n              width: 200.0,\n              hintText: 'Size',\n              fillColor: Colors.transparent,\n              borderColor: Color(0xFFFF5722),\n              borderRadius: 6.0,\n              initialOption: 'Large',\n              multiSelect: true,\n              onMultiChanged: (vals) => safeSetState(() {{ _values['{id}'] = vals; }}),\n              searchable: true, searchHintText: 'Find',\n              maxHeight: 300.0,\n              elevation: 4.5,\n              borderWidth: 1.0,\n              margin: EdgeInsetsDirectional.fromSTEB(8.0, 0.0, 8.0, 0.0),\n              isOverButton: false,\n              focusBorderColor: context.appColors.primary,\n              menuOffset: const Offset(0.0, 6.0),\n              icon: Icon(Icons.expand_more, color: context.appColors.primary, size: 24.0),\n              optionLabels: ['S', 'L'],\n              textStyle: context.appTextStyles.bodySmall.override(color: context.appColors.primaryText, fontSize: 15.0),\n            ),\n");
        assert!(code.contains(&expected), "{code}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["margin"], &view["props"]["fillColor"], &view["props"]["optionLabels"]), (&json!([8, 0, 8, 0]), &json!(""), &json!(["S", "L"])));
        assert!(view["props"].get("spec").is_none(), "{view}");
        assert!(crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "margin": [1, 2] }) }).is_err());
    }

    fn bind(n: &mut Node, key: &str, name: &str, ty: &str) {
        n.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
    }

    fn bug_project(nodes: Vec<Node>) -> String {
        let mut p = Project::blank("Bugs");
        p.app_state.push(crate::core::model::Variable::new("value", crate::core::model::VarType::Double, "4"));
        p.app_state.push(crate::core::model::Variable::new("name", crate::core::model::VarType::String, "Ada"));
        p.app_state.push(crate::core::model::Variable::new("tint", crate::core::model::VarType::Color, "#FF5722"));
        p.app_state.push(crate::core::model::Variable::new("flag", crate::core::model::VarType::Boolean, "true"));
        p.pages[0].root.children = nodes;
        crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text
    }

    fn full_project(nodes: Vec<Node>) -> String {
        let mut p = Project::blank("Bugs");
        for (name, ty, value) in [("value", crate::core::model::VarType::Double, "4"), ("name", crate::core::model::VarType::String, "Ada"), ("tint", crate::core::model::VarType::Color, "#FF5722"), ("flag", crate::core::model::VarType::Boolean, "true")] {
            p.app_state.push(crate::core::model::Variable::new(name, ty, value));
        }
        let g = crate::export::codegen::Gen::new(&p);
        let mut out = vec![];
        for n in &nodes { super::full_code(&g, n).lines(0, &mut out); }
        out.into_iter().map(|(ind, line)| format!("{}{line}", " ".repeat(ind))).collect::<Vec<_>>().join("\n")
    }

    #[test]
    fn the_initial_option_variable_is_exported() {
        let mut drop = Node::new(Kind::DropDown);
        bind(&mut drop, "initial_option", "name", "String");
        let code = bug_project(vec![drop]);
        assert!(code.contains("initialOption: name,"), "{code}");
    }

    #[test]
    fn multi_select_runs_the_on_selected_actions() {
        let mut drop = Node::new(Kind::DropDown);
        drop.props.spec.insert("multi".into(), "true".into());
        drop.flows.push(crate::core::model::ActionFlow { trigger: crate::core::model::Trigger::OnSelected, actions: vec![crate::core::model::Action::ShowSnackBar { message: "Picked".into(), millis: 4000 }] });
        let id = drop.id;
        let code = bug_project(vec![drop]);
        let multi = &code[code.find("onMultiChanged: ").expect(&code)..];
        assert!(multi.starts_with(&format!("onMultiChanged: (vals) async {{\nsafeSetState(() {{ _values['{id}'] = vals; }});\n")), "{code}");
        assert!(multi[..multi.find("searchable").or(multi.find("elevation:")).unwrap()].contains("Picked"), "{code}");
    }

    #[test]
    fn the_text_color_variable_is_exported() {
        let mut drop = Node::new(Kind::DropDown);
        bind(&mut drop, "text_color", "tint", "Color");
        let code = full_project(vec![drop]);
        assert!(code.contains("textStyle: context.appTextStyles.bodyMedium.override(color: AppState.instance.tint),"), "{code}");
    }

    #[test]
    fn the_menu_variables_and_max_height_in_percent_are_exported() {
        let mut drop = Node::new(Kind::DropDown);
        for (key, name, ty) in [("max_height", "value", "Double"), ("hides_underline", "flag", "Boolean"), ("offset_x", "value", "Double"), ("offset_y", "value", "Double")] {
            bind(&mut drop, key, name, ty);
        }
        let mut percent = Node::new(Kind::DropDown);
        percent.props.spec.insert("max_h".into(), "50".into());
        percent.props.spec.insert("max_h_unit".into(), "%".into());
        let code = full_project(vec![drop, percent]);
        for expected in ["maxHeight: (AppState.instance.value).toDouble(),", "hidesUnderline: AppState.instance.flag,", "menuOffset: Offset((AppState.instance.value).toDouble(), (AppState.instance.value).toDouble()),",
            "maxHeight: MediaQuery.sizeOf(context).height * 0.50,"] {
            assert!(code.contains(expected), "{expected}\n{code}");
        }
    }

    #[test]
    fn the_width_follows_its_mode() {
        let mut percent = Node::new(Kind::DropDown);
        percent.props.width = 50.0;
        percent.props.spec.insert("width_unit".into(), "%".into());
        let mut fill = Node::new(Kind::DropDown);
        fill.props.width_mode = crate::core::model::SizeMode::Fill;
        let code = full_project(vec![percent, fill]);
        assert!(code.contains("width: MediaQuery.sizeOf(context).width * 0.50,") && code.contains("width: double.infinity,"), "{code}");
        let mut auto = Node::new(Kind::DropDown);
        auto.props.width_mode = crate::core::model::SizeMode::Auto;
        let code = full_project(vec![auto]);
        assert!(!code.contains("width:"), "{code}");
    }

    fn look_frame(ctx: &egui::Context, props: &mut crate::core::model::WidgetProps, events: Vec<egui::Event>) -> egui::FullOutput {
        let theme = Project::blank("Look").theme;
        let mut bindings = crate::core::bindings::Bindings::new();
        ctx.run(egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 1400.0))), events, ..Default::default() }, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| super::text_look(ui, 1, props, &theme, &mut bindings, &[]));
        })
    }

    fn find_text(output: &egui::FullOutput, label: &str) -> Option<egui::Pos2> {
        fn locate(shape: &egui::Shape, label: &str) -> Option<egui::Pos2> {
            match shape {
                egui::Shape::Text(t) if t.galley.job.text == label => Some(t.pos + t.galley.size() / 2.0),
                egui::Shape::Vec(shapes) => shapes.iter().find_map(|s| locate(s, label)),
                _ => None,
            }
        }
        output.shapes.iter().find_map(|s| locate(&s.shape, label))
    }

    #[test]
    fn primary_family_is_the_themes_and_the_panel_writes_nothing_when_drawn() {
        let mut drop = Node::new(Kind::DropDown);
        drop.props.button_mut().font_family = "Primary Family".into();
        let code = bug_project(vec![drop]);
        assert!(code.contains("fontFamily: 'Inter Tight'") && !code.contains("Primary Family"), "{code}");
        let ctx = egui::Context::default();
        let _app = crate::studio::FlowApp::for_test_sample(&ctx);
        let mut props = Node::new(Kind::DropDown).props;
        props.style_mut().clear();
        let before = props.clone();
        for _ in 0..3 { look_frame(&ctx, &mut props, vec![]); }
        assert_eq!(props, before);
    }

    #[test]
    fn add_shadow_and_text_overflow_work() {
        let ctx = egui::Context::default();
        let _app = crate::studio::FlowApp::for_test_sample(&ctx);
        let mut props = Node::new(Kind::DropDown).props;
        for _ in 0..3 { look_frame(&ctx, &mut props, vec![]); }
        let at = find_text(&look_frame(&ctx, &mut props, vec![]), "Add Shadow").expect("Add Shadow");
        look_frame(&ctx, &mut props, vec![egui::Event::PointerMoved(at), egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: true, modifiers: egui::Modifiers::NONE }]);
        look_frame(&ctx, &mut props, vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: false, modifiers: egui::Modifiers::NONE }]);
        assert_eq!(props.button().text_shadows.len(), 1);
        *props.text_overflow_mut() = Some(crate::core::model::TextOverflowMode::Ellipsis);
        assert!(find_text(&look_frame(&ctx, &mut props, vec![]), "Ellipsis (...)").is_some());
        let mut drop = Node::new(Kind::DropDown);
        drop.props = props;
        let code = full_project(vec![drop]);
        assert!(code.contains("shadows: [Shadow(") && code.contains("textOverflow: TextOverflow.ellipsis,"), "{code}");
    }
    #[test]
    fn the_dropdown_is_flutterflows_on_dropdown_button2() {
        let mut p = Project::blank("Menu");
        let mut dd = Node::new(Kind::DropDown);
        super::palette_defaults(&mut dd);
        p.pages[0].root.children.push(dd);
        let files = crate::export::codegen::all_files(&p);
        let file = |path: &str| files.iter().find(|f| f.path == path).map(|f| f.text.clone()).unwrap_or_else(|| panic!("{path}"));
        let page = file("lib/pages/home_page/home_page.dart");
        assert!(page.contains("FullDropDown<String>(") && page.contains("isOverButton: false,") && !page.contains("DropdownButtonFormField"), "{page}");
        let support = file("lib/core/widgets/full_drop_down.dart");
        assert!(support.contains("import 'package:dropdown_button2/dropdown_button2.dart';") && support.contains("DropdownButton2<T>(") && support.contains("isOverButton: widget.isOverButton,"), "{support}");
        assert!(files.iter().filter(|f| f.path.ends_with(".dart") && f.path != "lib/core/widgets/full_drop_down.dart").all(|f| !f.text.contains("package:dropdown_button2/")));
        assert!(file("pubspec.yaml").contains("\n  dropdown_button2: 2.3.9\n"));
    }

    #[test]
    fn the_palette_dropdown_is_flutterflows() {
        let mut p = Project::blank("Palette");
        let mut dd = Node::new(Kind::DropDown);
        super::palette_defaults(&mut dd);
        let id = dd.id;
        p.pages[0].root.children.push(dd);
        let back: Project = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        let n = back.pages[0].root.find(id).unwrap();
        assert!(crate::editor::property::widget_specs::on(&n.props, Kind::DropDown, "hides_underline") && crate::editor::property::widget_specs::on(&n.props, Kind::DropDown, "fix_position"));
        assert_eq!((n.props.height, n.props.spec.get("border_w").map(String::as_str)), (40.0, Some("0")));
        let code = crate::export::codegen::widgets_page_file(&back, &back.pages[0]).text;
        assert!(code.contains("SizedBox(height: 40.0") && code.contains("hintText: 'Select...',") && code.contains("isOverButton: false,"), "{code}");
    }

    #[test]
    fn the_label_text_is_saved_and_exported_while_the_position_is_not_fixed() {
        let mut p = Project::blank("Label");
        let mut dd = Node::new(Kind::DropDown);
        super::palette_defaults(&mut dd);
        let id = dd.id;
        p.pages[0].root.children.push(dd);
        let set = |p: &mut Project, props: serde_json::Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props }).unwrap();
        set(&mut p, json!({ "labelText": "Size" }));
        let fixed = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(!fixed.contains("labelText:"), "{fixed}");
        set(&mut p, json!({ "fixPosition": false }));
        let back = crate::core::model::project_from_json(&crate::core::model::project_to_json(&p)).unwrap();
        let n = back.pages[0].root.find(id).unwrap();
        assert_eq!(crate::editor::property::widget_specs::text(&n.props, Kind::DropDown, "label_text"), "Size");
        let code = crate::export::codegen::widgets_page_file(&back, &back.pages[0]).text;
        assert!(code.contains("labelText: 'Size',") && code.contains("labelTextStyle: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText),"), "{code}");
        let mut multi = back.clone();
        multi.pages[0].root.find_mut(id).unwrap().props.spec.insert("multi".into(), "true".into());
        let code = crate::export::codegen::widgets_page_file(&multi, &multi.pages[0]).text;
        assert!(code.contains("labelText: 'Size',") && code.contains("labelTextStyle: context.appTextStyles.labelMedium"), "{code}");
        let widgets = crate::export::codegen::widgets_file(&multi).text;
        assert!(widgets.contains("this.labelText, this.labelTextStyle});") && widgets.contains("labelText: widget.labelText == null") && widgets.contains("labelStyle: widget.labelTextStyle,"), "{widgets}");
        assert!(!crate::export::codegen::widgets_file(&Project::blank("None")).text.contains("labelTextStyle"));
    }

}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::compose;
    use crate::render::layout::forms::{self as f, Dart, Field, FieldBorder};
    use crate::render::layout::geom::{Alignment, Constraints, Edges, Size};
    use crate::render::layout::prim::{FlexSpec, MainAxisAlignment, MainAxisSize, StackFit, StackSpec};
    use crate::render::layout::tree::{Border, BorderSide, Decoration, Positioned};
    let d = Dart::parse(&full_code(&Gen::new(cx.project), n).flat()).unwrap_or_default();
    let options = d.get("options").and_then(|v| f::dart_texts(cx, v)).unwrap_or_else(|| n.props.options().clone());
    let labels = d.get("optionLabels").and_then(|v| f::dart_texts(cx, v)).unwrap_or_default();
    let label_of = |i: usize| labels.get(i).filter(|l| !l.is_empty()).or(options.get(i)).cloned();
    let on = |key: &str| d.get(key).is_some_and(|v| v.trim() == "true");
    let multi = on("multiSelect");
    let dropdown2 = multi || on("searchable") || d.get("isOverButton").is_some_and(|v| v.trim() == "false") || d.get("maxHeight").is_some();
    let picked = f::rt_val(cx, n).and_then(|v| v.sel).or_else(|| {
        let initial = d.get("initialOption").and_then(|v| f::dart_shown(cx, v))?;
        options.iter().position(|o| *o == initial)
    });
    let hint = d.get("hintText").and_then(|v| f::dart_shown(cx, v));
    let style = d.get("textStyle").unwrap_or("").to_string();
    let mut span = crate::render::layout::style::dart_span(cx, &style, String::new(), crate::render::layout::style::BODY_MEDIUM);
    span.letter_spacing = None;
    span.height = None;
    let line = span.font_size * cx.media.text_scale;
    let icon = d.call("icon");
    let icon_size = icon.as_ref().and_then(|i| i.num("size")).unwrap_or(24.0);
    let chosen = if multi {
        let all: Vec<String> = f::rt_val(cx, n).map(|v| v.multi.iter().filter_map(|i| label_of(*i)).collect()).unwrap_or_default();
        (!all.is_empty()).then(|| all.join(", "))
    } else { picked.and_then(label_of) };
    let shown = chosen.or(hint);
    let kids: Vec<_> = shown.map(|t| {
        span.text = t;
        f::text(cx, span.clone(), crate::render::layout::text::TextAlign::Start, dropdown2.then_some(1), true, crate::render::layout::prim::TextOverflow::Clip)
    }).into_iter().collect();
    let border_color = d.get("borderColor").and_then(|c| crate::render::layout::style::dart_color(cx, c)).unwrap_or(0xFF9E_9E9E);
    let margin = d.get("margin").and_then(f::dart_edges).unwrap_or(Edges::ZERO);
    let hides_underline = on("hidesUnderline");
    let glyph = f::painted_leaf(cx, n, Size::new(icon_size, icon_size), 0, "Icon");
    let content = if dropdown2 {
        let item = kids.first().map(|t| compose::align(&mut cx.tree, Alignment::new(-1.0, 0.0), Some(*t)));
        let item = compose::sized_box(&mut cx.tree, None, Some(48.0), item);
        let indexed = compose::stack(&mut cx.tree, StackSpec { alignment: Alignment::new(-1.0, 0.0), fit: StackFit::Loose, clip: false }, &[item]);
        let expanded = compose::expanded(&mut cx.tree, 1, indexed);
        let row = compose::flex(&mut cx.tree, FlexSpec { main_axis_size: MainAxisSize::Min, main_axis_alignment: MainAxisAlignment::SpaceBetween, ..FlexSpec::default() }, &[expanded, glyph]);
        let button = compose::padding(&mut cx.tree, margin, Some(row));
        if hides_underline { button } else {
            let underline = compose::colored_box(&mut cx.tree, 0xFFBD_BDBD, None);
            let underline = compose::sized_box(&mut cx.tree, None, Some(1.0), Some(underline));
            let underline = compose::positioned(&mut cx.tree, Positioned { left: Some(0.0), right: Some(0.0), bottom: Some(8.0), ..Positioned::default() }, underline);
            compose::stack(&mut cx.tree, StackSpec { alignment: Alignment::new(-1.0, -1.0), fit: StackFit::Loose, clip: false }, &[button, underline])
        }
    } else {
        let button_h = line.max(icon_size).max(24.0);
        let indexed = compose::stack(&mut cx.tree, StackSpec { alignment: Alignment::new(-1.0, 0.0), fit: StackFit::Loose, clip: false }, &kids);
        let row = f::row_min(cx, &[indexed]);
        let input = compose::sized_box(&mut cx.tree, None, Some(button_h), Some(row));
        let padded = compose::padding(&mut cx.tree, Edges::ltrb(0.0, 0.0, 12.0, 0.0), Some(glyph));
        let suffix = compose::constrained_box(&mut cx.tree, Constraints::new(icon_size + 12.0, f64::INFINITY, icon_size, f64::INFINITY), Some(padded));
        let label = d.get("labelText").and_then(|v| f::dart_shown(cx, v)).filter(|t| !t.is_empty())
            .map(|t| crate::render::layout::style::dart_span(cx, d.get("labelTextStyle").unwrap_or(""), t, crate::render::layout::style::BODY_MEDIUM));
        let border = if hides_underline { FieldBorder::None } else { FieldBorder::Underline(BorderSide::solid(1.0, 0xFF49_454F), None) };
        let decorator = f::input_decorator(cx, Field {
            input: Some(input),
            label,
            hint: None,
            prefix_icon: None,
            suffix_icon: Some(suffix),
            content_padding: None,
            dense: false,
            filled: false,
            fill: None,
            border,
            is_empty: false,
            error: None,
            density_dy: 0.0,
        });
        compose::padding(&mut cx.tree, margin, Some(decorator))
    };
    let decoration = Decoration {
        color: d.get("fillColor").and_then(|c| crate::render::layout::style::dart_color(cx, c)),
        border: Some(Border::all(d.num("borderWidth").unwrap_or(2.0), border_color)),
        border_radius: Some([d.num("borderRadius").unwrap_or(8.0); 4]),
        ..Decoration::default()
    };
    let boxed = compose::decorated_box(&mut cx.tree, decoration, Some(content));
    let w = d.get("width").and_then(|v| f::dart_len(cx, v));
    let h = (n.props.height_mode == SizeMode::Fixed).then_some(n.props.height as f64);
    compose::sized_box(&mut cx.tree, w, h, Some(boxed))
}
pub fn paint(r: &crate::render::Renderer, n: &Node, _part: u8, rect: egui::Rect) {
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let icon = ws::text(p, Kind::DropDown, "icon");
    super::list_tile::paint_icon(r, &icon, rect, r.sc(p, Kind::DropDown, "icon_color"));
}
