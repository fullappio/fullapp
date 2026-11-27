//! ProgressBar in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): percent_indicator's
//! CircularPercentIndicator or LinearPercentIndicator, with a text in the middle styled by the text block (the props
//! shared with Text, crate::widgets::text, and the editor right::text_block). The package (percent_indicator, exported
//! by widgets.dart) is named in its registry entry (`WidgetSpec::packages`). width (a linear bar's Width) stays a common stored field.
//!
//! Kept as it was (PLAN_MIGRATION.md, bugs): the ⚙ of Thickness (the stored `height`) also sizes the bar's box
//! (`SizedBox(width: null, height: …)`). Fixed: the text block's Text Color is the centre text's own (spec
//! "text_color", ⚙ "text_color"; it was Progress Color's field and ⚙, two ⚙ buttons of one id, and the text kept its
//! style's colour); Text Align and Text Overflow Replacement are the centre Text's (they were shown, never exported); a
//! linear bar's rounded ends follow the Thickness' ⚙ (they were half the written thickness).

use super::panel::{Editor, PanelCtx, Row};
use super::text::{BOLD, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, LINE_THROUGH, OVERFLOW, SHADOWS, TEXT, TEXT_ALIGN, THEME_STYLE, UNDERLINE};
use super::{color_from, color_value, from, spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{ColorRef, Kind, Node, VarType};
use egui::Ui;
use serde_json::{json, Value};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::ProgressBar,
    label: "ProgressBar",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: &[],
    title: None,
    packages: &["percent_indicator"],
    // A linear bar's End Radius (the panel's row, its code's barRadius; an import's barRadiusValue).
    stored: &["spec.end_radius"],
    description: "A progress bar (percent_indicator): circular (CircularPercentIndicator, its diameter) or linear (LinearPercentIndicator, the widget's width), a percent from 0 to 1, an optional text in the middle styled from a theme text style (Headline Small unless set).",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e93b}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    // right/progressbar: circular, 120 across, 12 thick, "50%" in Headline Small.
    *p.circular_mut() = true;
    *p.text_mut() = "50%".into();
    *p.style_mut() = "Headline Small".into();
    // The weight follows the style ("600 - Semi Bold": right/strips/progressbar).
    p.button_mut().font_weight = 0;
    *p.value_mut() = 0.5;
    *p.fill_mut() = ColorRef::theme("Accent 4");
    *p.color_mut() = ColorRef::theme("Primary");
    p.width_mode = SizeMode::Fill;
    p.height = 12.0;
}

static PROPS: [PropSpec; 23] = [
    // Not `value`: the stored `value` holds it, and is a number of another meaning on other widgets.
    PropSpec { name: "percent", label: "Progress Value", ty: PropType::Number, optional: false, help: "the progress, from 0 to 1", binding: Some("value"), fields: &["value"],
        get: |p| json!(p.value()), set: |p, v| { *p.value_mut() = from("percent", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "circular", label: "Progress Bar Shape", ty: PropType::Bool, optional: false, help: "Circular (CircularPercentIndicator); false: Linear (LinearPercentIndicator)", binding: None, fields: &["circular"],
        get: |p| json!(p.circular()), set: |p, v| { *p.circular_mut() = from("circular", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "diameter", label: "Diameter", ty: PropType::Number, optional: false, help: "a circular bar's diameter (twice Flutter's radius), a number or \"<n>%\" of the screen width", binding: Some("diameter"),
        fields: &["form.diameter", "spec.diameter_unit"], get: diameter_value, set: set_diameter, ff: None, dart: None },
    // Not `height`: the stored `height` holds it, the widget's height elsewhere.
    PropSpec { name: "lineWidth", label: "Thickness", ty: PropType::Number, optional: false, help: "the bar's thickness (a linear bar's lineHeight, and twice its corner radius)", binding: Some("height"), fields: &["height"],
        get: |p| json!(p.height), set: |p, v| { p.height = from("lineWidth", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "startAngle", label: "Start Angle (degree)", ty: PropType::Number, optional: true, help: "a circular bar's start, in degrees; null for the top", binding: Some("start_angle"), fields: &["form.start_angle"],
        get: |p| json!(p.form().start_angle), set: |p, v| { p.form_mut().start_angle = from("startAngle", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "animation", label: "Animate Progress", ty: PropType::Bool, optional: false, help: "animate changes of the progress (from the last percent)", binding: Some("animate"), fields: &["form.animate"],
        get: |p| json!(p.form().animate), set: |p, v| { p.form_mut().animate = from("animation", v)?; Ok(()) }, ff: None, dart: None },
    // Not `color`: the stored `color` holds it, a text's colour elsewhere.
    PropSpec { name: "progressColor", label: "Progress Color", ty: PropType::Color, optional: true, help: "the progress' colour", binding: Some("color"),
        fields: &["color"], get: |p| color_value(p.color()), set: |p, v| { *p.color_mut() = color_from("progressColor", v)?; Ok(()) }, ff: Some("progressBar.progressColorValue"), dart: None },
    PropSpec { name: "backgroundColor", label: "Background Color", ty: PropType::Color, optional: true, help: "the track's colour", binding: Some("fill"), fields: &["fill"],
        get: |p| color_value(p.fill()), set: |p, v| { *p.fill_mut() = color_from("backgroundColor", v)?; Ok(()) }, ff: Some("progressBar.backgroundColorValue"), dart: None },
    PropSpec { help: "the text in the middle (center); empty for none", ..TEXT },
    PropSpec { help: "a theme text style; empty for Headline Small", ..THEME_STYLE },
    spec_prop!("textColor", "Text Color", PropType::Color, SpecValue::Color, "text_color", Some("text_color"), "the centre text's colour; null or \"\": its theme style's"),
    FONT_SIZE,
    FONT_WEIGHT,
    BOLD,
    FONT_FAMILY,
    ITALIC,
    UNDERLINE,
    LINE_THROUGH,
    LETTER_SPACING,
    LINE_HEIGHT,
    PropSpec { help: "the centre Text's textAlign", ..TEXT_ALIGN },
    PropSpec { help: "the centre Text's overflow", ..OVERFLOW },
    SHADOWS,
];

/// The diameter with its unit (spec "diameter_unit"), as the agent reads it: a number, or "<n>%" of the screen width.
fn diameter_value(p: &crate::model::WidgetProps) -> Value {
    if p.spec.get("diameter_unit").is_some_and(|u| u == "%") { json!(format!("{}%", p.form().diameter)) } else { json!(p.form().diameter) }
}

fn set_diameter(p: &mut crate::model::WidgetProps, v: Value) -> Result<(), String> {
    let (value, percent) = match &v {
        Value::String(s) if s.ends_with('%') => (s.trim_end_matches('%').trim().parse::<f32>().map_err(|_| format!("\"diameter\" can't be {v}"))?, true),
        _ => (from("diameter", v)?, false),
    };
    p.form_mut().diameter = value;
    if percent { p.spec.insert("diameter_unit".into(), "%".into()); } else { p.spec.remove("diameter_unit"); }
    Ok(())
}

/// The Progress Bar Properties section.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];

/// Progress Bar Properties (50-progressbar): Progress Value ⚙ (half), Progress Bar Shape (Circular, Linear), Diameter ⚙
/// (PX | %) | Thickness and Start Angle (degree) ⚙ for a circle, Width ⚙ (PX | %) | Thickness and End Radius ⚙ for a
/// line, Animate Progress ⚙, Progress Color ⚙ | Background Color ⚙; « Text » (⌄): Text ⚙, Theme Text Style, Font Family,
/// Font Weight | Styling, Font Size ⚙ | Text Color ⚙, Line Height ⚙ | Letter Spacing ⚙, Text Align, Shadows and Add
/// Shadow, Text Overflow Replacement (the Text panel's own rows, crate::text_panel).
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::ff_rows as ff;
    use crate::text_panel as tp;
    use egui::{pos2, vec2, Id, Rect};
    let (id, theme) = (ctx.id, ctx.theme);
    let mut f = ff::Form::begin(ui);
    let cap = f.line();
    ff::label_var(ui, f.x, cap, "Progress Value", Some(("value", VarType::Double)), id, ctx.bindings, ctx.choices);
    let cell = f.left(cap + 19.0);
    if !ff::bound_chip(ui, cell, "value", VarType::Double, ctx.bindings) {
        if let Some(t) = ff::number_field(ui, cell, Id::new(("pb-value", id)), &ff::decimal(ctx.props.value() as f64), 0.0) { if let Ok(v) = t.parse() { *ctx.props.value_mut() = v; } }
    }
    let cap = f.line();
    ff::label(ui, f.x, cap, "Progress Bar Shape", ff::MUTED);
    let shapes = ["Circular", "Linear"];
    if let Some(i) = ff::dropdown(ui, Id::new(("pb-shape", id)), f.full(cap + 19.0), &shapes, usize::from(!ctx.props.circular())) { *ctx.props.circular_mut() = i == 0; }
    let circular = ctx.props.circular();
    // Diameter (a circle) or Width (a line) ⚙ with PX | %, no ∞; Thickness.
    let cap = f.line_of(20.0, ff::FIELD);
    let size_label = if circular { "Diameter" } else { "Width" };
    ff::label_var(ui, f.x, cap, size_label, Some(("diameter", VarType::Double)), id, ctx.bindings, ctx.choices);
    let mut pct = ctx.props.spec.get("diameter_unit").is_some_and(|u| u == "%");
    // PX | % 9 closer to the label than at the column's end (50-progressbar/02, 08).
    if ff::units(ui, Id::new(("pb-units", id)), f.x + ff::HALF - 9.0, cap, &mut pct) {
        if pct { ctx.props.spec.insert("diameter_unit".into(), "%".into()); } else { ctx.props.spec.remove("diameter_unit"); }
    }
    let cell = Rect::from_min_size(pos2(f.x, cap + 20.0), vec2(ff::HALF, ff::FIELD));
    if !ff::bound_chip(ui, cell, "diameter", VarType::Double, ctx.bindings) {
        let d = ctx.props.form().diameter;
        if let Some(v) = ff::size_field(ui, cell, Id::new(("pb-diameter", id)), (d > 0.0).then_some(d), false, "") { ctx.props.form_mut().diameter = v.filter(|x| x.is_finite()).unwrap_or(0.0); }
    }
    ff::label(ui, f.right_x(), cap, "Thickness", ff::MUTED);
    let cell = Rect::from_min_size(pos2(f.right_x(), cap + 20.0), vec2(ff::HALF, ff::FIELD));
    if !ff::bound_chip(ui, cell, "height", VarType::Double, ctx.bindings) {
        if let Some(t) = ff::number_field(ui, cell, Id::new(("pb-thickness", id)), &ff::decimal(ctx.props.height as f64), 0.0) { if let Ok(v) = t.parse() { ctx.props.height = v; } }
    }
    // Start Angle (degree) ⚙ for a circle, End Radius ⚙ for a line (half wide, empty until set).
    let cap = f.line();
    let cell = f.left(cap + 19.0);
    if circular {
        ff::label_var(ui, f.x, cap, "Start Angle (degree)", Some(("start_angle", VarType::Double)), id, ctx.bindings, ctx.choices);
        if !ff::bound_chip(ui, cell, "start_angle", VarType::Double, ctx.bindings) {
            let shown = ctx.props.form().start_angle.map(|a| ff::decimal(a as f64)).unwrap_or_default();
            if let Some(t) = ff::number_field(ui, cell, Id::new(("pb-angle", id)), &shown, 0.0) { ctx.props.form_mut().start_angle = t.parse().ok(); }
        }
    } else {
        ff::label_var(ui, f.x, cap, "End Radius", Some(("end_radius", VarType::Double)), id, ctx.bindings, ctx.choices);
        if !ff::bound_chip(ui, cell, "end_radius", VarType::Double, ctx.bindings) {
            let shown = ctx.props.spec.get("end_radius").cloned().unwrap_or_default();
            if let Some(t) = ff::number_field(ui, cell, Id::new(("pb-end-radius", id)), &shown, 0.0) {
                if t.is_empty() { ctx.props.spec.remove("end_radius"); } else { ctx.props.spec.insert("end_radius".into(), t); }
            }
        }
    }
    let cap = f.switch();
    ff::switch_label(ui, f.x, cap, "Animate Progress", Some(("animate", VarType::Boolean)), id, ctx.bindings, ctx.choices);
    if !ctx.bindings.contains_key("animate") {
        let mut on = ctx.props.form().animate;
        if ff::switch(ui, Id::new(("pb-animate", id)), f.x + f.w, cap + 4.5, &mut on).changed() { ctx.props.form_mut().animate = on; }
    }
    let cap = f.line();
    ff::label_var(ui, f.x, cap, "Progress Color", Some(("color", VarType::Color)), id, ctx.bindings, ctx.choices);
    ff::label_var(ui, f.right_x(), cap, "Background Color", Some(("fill", VarType::Color)), id, ctx.bindings, ctx.choices);
    if !ff::bound_chip(ui, f.left(cap + 19.0), "color", VarType::Color, ctx.bindings) {
        if let Some(c) = ff::color_cell(ui, f.left(cap + 19.0), ("pc", id), &ctx.props.color().clone(), theme, ColorRef::None, false) { *ctx.props.color_mut() = c; }
    }
    if !ff::bound_chip(ui, f.right(cap + 19.0), "fill", VarType::Color, ctx.bindings) {
        if let Some(c) = ff::color_cell(ui, f.right(cap + 19.0), ("pt", id), &ctx.props.fill().clone(), theme, ColorRef::None, false) { *ctx.props.fill_mut() = c; }
    }
    // « Text » and its rows.
    let (open, title) = ff::sub_title(ui, &mut f, id, "Text", 18.0, true);
    if open {
        f.end = title + 18.0;
        let cap = f.line();
        ff::label_var(ui, f.x, cap, "Text", Some(("text", VarType::String)), id, ctx.bindings, ctx.choices);
        let cell = f.full(cap + 19.0);
        if !ff::bound_chip(ui, cell, "text", VarType::String, ctx.bindings) {
            let mut text = ctx.props.text().clone();
            if ff::text_field(ui, cell, Id::new(("pb-text", id)), &mut text, "", 0.0).changed() { *ctx.props.text_mut() = text; }
        }
        // The Text panel's rows from the Theme Text Style's field (`t`), at their places (crate::text_panel).
        let t = f.end + 12.0 + 19.0;
        let (x, w) = (f.x, f.w);
        let right = x + ff::HALF + ff::GAP;
        let p = &mut *ctx.props;
        if p.style().is_empty() { *p.style_mut() = "Headline Small".into(); }
        tp::label(ui, x, t - 22.0, "Theme Text Style");
        tp::theme_style(ui, Rect::from_min_size(pos2(x, t), vec2(w, ff::FIELD)), id, p, theme);
        let r = t + 63.0;
        tp::label(ui, x, r - 22.0, "Font Family");
        let family_rect = Rect::from_min_size(pos2(x, r), vec2(w, ff::FIELD));
        tp::font_family(ui, family_rect, id, p, theme);
        // The family's name in its own font (« Primary Family » in the theme's heading font: 50-progressbar/03).
        let family = if p.button().font_family.is_empty() { theme.heading_font.clone() } else { p.button().font_family.clone() };
        let shown = if p.button().font_family.is_empty() || p.button().font_family == theme.heading_font { "Primary Family".to_string() }
            else if p.button().font_family == theme.body_font { "Secondary Family".to_string() } else { p.button().font_family.clone() };
        if let Some(font) = ff::family_font(ui.ctx(), &family, 13.0) {
            let inner = Rect::from_min_max(pos2(family_rect.left() + 2.0, family_rect.top() + 2.0), pos2(family_rect.right() - 30.0, family_rect.bottom() - 2.0));
            ui.painter().rect_filled(inner, 6, ff::PANEL);
            ui.painter().text(pos2(family_rect.left() + 11.0, family_rect.center().y), egui::Align2::LEFT_CENTER, shown, font, ff::TEXT);
        }
        let r = t + 127.0;
        tp::label(ui, x, r - 22.0, "Font Weight");
        tp::label(ui, x + 168.0, r - 21.0, "Styling");
        tp::font_weight(ui, Rect::from_min_size(pos2(x, r), vec2(154.0, ff::FIELD)), id, p, theme);
        tp::styling(ui, Rect::from_min_size(pos2(x + 168.0, r), vec2(w - 168.0, ff::FIELD)), id, p);
        let r = t + 191.0;
        let l = tp::label(ui, x, r - 22.0, "Font Size");
        tp::variable(ui, l, "Font Size", id, "font_size", VarType::Double, ctx.bindings, ctx.choices);
        let l = tp::label(ui, right, r - 22.0, "Text Color");
        tp::variable(ui, l, "Text Color", id, "text_color", VarType::Color, ctx.bindings, ctx.choices);
        let size_r = Rect::from_min_size(pos2(x, r), vec2(ff::HALF, ff::FIELD));
        if !ff::bound_chip(ui, size_r, "font_size", VarType::Double, ctx.bindings) {
            let style_size = theme.styles.iter().find(|s| s.name == *p.style()).map(|s| s.size).unwrap_or(14.0);
            let shown = if p.font_size() > 0.0 { p.font_size() } else { style_size };
            if let Some(t) = ff::number_field(ui, size_r, Id::new(("pb-font-size", id)), &ff::decimal(shown as f64), 0.0) {
                let v: f32 = t.parse().unwrap_or(0.0);
                *p.font_size_mut() = if v > 0.0 && v != style_size { v } else { 0.0 };
            }
        }
        let color_r = Rect::from_min_size(pos2(right, r), vec2(ff::HALF, ff::FIELD));
        if !ff::bound_chip(ui, color_r, "text_color", VarType::Color, ctx.bindings) {
            let c = crate::widget_specs::decode_color(p.spec.get("text_color").map(String::as_str).unwrap_or(""));
            let shown = if c == ColorRef::None { ColorRef::theme("Primary Text") } else { c };
            ui.data_mut(|d| d.insert_temp(Id::new("color_chip_inherit"), true));
            if let Some(c) = ff::color_cell(ui, color_r, ("pb-text-color", id), &shown, theme, ColorRef::theme("Primary Text"), false) {
                p.spec.insert("text_color".into(), crate::widget_specs::encode_color(&c));
            }
            ui.data_mut(|d| d.remove::<bool>(Id::new("color_chip_inherit")));
        }
        let r = t + 258.0;
        let l = tp::label(ui, x, r - 22.0, "Line Height");
        tp::variable(ui, l, "Line Height", id, "line_height", VarType::Double, ctx.bindings, ctx.choices);
        let l = tp::label(ui, right, r - 22.0, "Letter Spacing");
        tp::variable(ui, l, "Letter Spacing", id, "letter_spacing", VarType::Double, ctx.bindings, ctx.choices);
        for (c, key) in ["line_height", "letter_spacing"].into_iter().enumerate() {
            let cell = Rect::from_min_size(pos2(if c == 0 { x } else { right }, r), vec2(ff::HALF, ff::FIELD));
            if ff::bound_chip(ui, cell, key, VarType::Double, ctx.bindings) { continue; }
            let v = if c == 0 { p.button().line_height } else { p.button().letter_spacing };
            let shown = if v != 0.0 { ff::decimal(v as f64) } else { String::new() };
            if let Some(t) = ff::number_field(ui, cell, Id::new(("pb-text-spacing", id, key)), &shown, 0.0) {
                let v: f32 = t.parse().unwrap_or(0.0);
                if c == 0 { p.button_mut().line_height = v.max(0.0); } else { p.button_mut().letter_spacing = v; }
            }
        }
        let r = t + 321.0;
        tp::label(ui, x, r - 22.0, "Text Align");
        tp::text_align(ui, Rect::from_min_size(pos2(x, r), vec2(ff::HALF, ff::FIELD)), id, p);
        // Shadows: one card each, then Add Shadow.
        let shadows_top = t + 397.0;
        ui.painter().text(pos2(x, shadows_top - 28.0), egui::Align2::LEFT_TOP, "Shadows", crate::setup_kit::semibold(13.0), ff::TEXT);
        let mut remove = None;
        for i in 0..p.button().text_shadows.len() {
            let card = Rect::from_min_size(pos2(x, shadows_top + i as f32 * (tp::shadow_card_height() + 9.0)), vec2(w, tp::shadow_card_height()));
            if tp::shadow_card(ui, card, id, i, p, theme) { remove = Some(i); }
        }
        if let Some(i) = remove {
            p.button_mut().text_shadows.remove(i);
            let colors = &mut p.button_mut().text_shadow_colors;
            if i < colors.len() { colors.remove(i); }
        }
        let add_top = shadows_top + p.button().text_shadows.len() as f32 * (tp::shadow_card_height() + 9.0);
        if tp::outlined(ui, Rect::from_min_size(pos2(x, add_top), vec2(ff::HALF + 1.0, ff::FIELD)), Id::new(("pb-add-shadow", id)), "Add Shadow").clicked() {
            let b = p.button_mut();
            let n = b.text_shadows.len();
            b.text_shadow_colors.resize(n, ColorRef::None);
            b.text_shadows.push([2.0, 2.0, 2.0]);
            b.text_shadow_colors.push(ColorRef::theme("Secondary Text"));
        }
        // Text Overflow Replacement.
        f.end = add_top + ff::FIELD;
        let cap = f.line();
        tp::label(ui, x, cap - 3.0, "Text Overflow Replacement");
        let or = f.full(cap + 19.0);
        let shown = p.text_overflow().map(|m| if m == crate::model::TextOverflowMode::Ellipsis { "Ellipsis (...)" } else { m.label() }).unwrap_or("Unspecified");
        let oid = Id::new(("pb-text-overflow", id));
        tp::select(ui, or, oid, tp::DARK, shown);
        let rows: Vec<String> = ["Unspecified", "Clip", "Ellipsis (...)", "Fade", "Visible"].iter().map(|s| s.to_string()).collect();
        let current = p.text_overflow().map(|m| 1 + crate::model::TextOverflowMode::ALL.iter().position(|x| *x == m).unwrap_or(0)).unwrap_or(0);
        if let Some(i) = tp::list(ui, oid, or, w, &rows, Some(current), 5) { *p.text_overflow_mut() = if i == 0 { None } else { Some(crate::model::TextOverflowMode::ALL[i - 1]) }; }
    }
    f.finish(ui);
}

/// `CircularPercentIndicator(…)` or `LinearPercentIndicator(…)` on one line: the percent, the diameter (its radius:
/// half the number, the share of the screen width in %, or half the variable) or the line height, the thickness, the
/// animation (and from the last percent when animated or bound), a circular bar's start angle, the centre text
/// (round19/code/ProgressBar.dart: in its theme style's colour), the colours; a linear bar's rounded ends and no padding.
pub fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let f = p.form();
    // The centre text's own colour (spec "text_color" and its ⚙), not the Progress Color.
    let mut text_props = p.clone();
    *text_props.color_mut() = crate::widget_specs::decode_color(p.spec.get("text_color").map(String::as_str).unwrap_or(""));
    text_props.bindings.remove("color");
    if let Some(b) = p.bindings.get("text_color") { text_props.bindings.insert("color".into(), b.clone()); }
    let center = (!p.text().is_empty() || p.bindings.contains_key("text"))
        .then(|| format!("Text({}, style: {}{})", g.bound_text(p, "text", p.text()), g.text_style_code(&text_props, if p.style().is_empty() { "Headline Small" } else { p.style() }),
            super::text::align_overflow_tail(p)));
    // Animate Progress, Diameter and Start Angle can come from variables (their ⚙).
    let animate = crate::bindings::dart_value(g.project, p, "animate").unwrap_or_else(|| f.animate.to_string());
    let from_last = f.animate || p.bindings.contains_key("animate");
    let c = if p.circular() {
        // Diameter in % of the screen width (its PX | % switch), or its variable.
        let radius = if let Some(d) = crate::bindings::dart_value(g.project, p, "diameter") { format!("({d}) / 2") }
            else if p.spec.get("diameter_unit").is_some_and(|u| u == "%") { format!("MediaQuery.sizeOf(context).width * {:.4}", f.diameter / 200.0) } else { format!("{:.1}", f.diameter / 2.0) };
        let angle = crate::bindings::dart_value(g.project, p, "start_angle").or_else(|| f.start_angle.map(|a| format!("{a:.1}")));
        Call::new("CircularPercentIndicator").one_line()
            .arg("percent", format!("{:.2}", g.number(p, "value", p.value())))
            .arg("radius", radius)
            .arg("lineWidth", format!("{:.1}", g.number(p, "height", p.height)))
            .arg("animation", animate)
            .arg_if(from_last, "animateFromLastPercent", || "true".into())
            .arg_if(angle.is_some(), "startAngle", || angle.clone().unwrap_or_default())
    } else {
        // Width (the Diameter's field, PX | % or its variable: 50-progressbar/08).
        let width = if let Some(d) = crate::bindings::dart_value(g.project, p, "diameter") { format!("({d}).toDouble()") }
            else if p.spec.get("diameter_unit").is_some_and(|u| u == "%") { format!("MediaQuery.sizeOf(context).width * {:.4}", f.diameter / 100.0) } else { format!("{:.1}", f.diameter) };
        Call::new("LinearPercentIndicator").one_line()
            .arg("percent", format!("{:.2}", g.number(p, "value", p.value())))
            .arg("width", width)
            .arg("lineHeight", format!("{:.1}", g.number(p, "height", p.height)))
            .arg("animation", animate)
            .arg_if(from_last, "animateFromLastPercent", || "true".into())
    };
    let c = c.arg_if(center.is_some(), "center", || center.clone().unwrap_or_default())
        .arg("progressColor", g.bound_color(p, "color", p.color()))
        .arg("backgroundColor", g.bound_color(p, "fill", p.fill()));
    // A linear bar's rounded ends: its End Radius (or its variable), else half the thickness, or of its variable.
    let end = crate::bindings::dart_value(g.project, p, "end_radius").map(|v| format!("({v}).toDouble()"))
        .or_else(|| p.spec.get("end_radius").and_then(|v| v.trim().parse::<f32>().ok()).map(|v| format!("{v:.1}")));
    let radius = end.unwrap_or_else(|| crate::bindings::dart_value(g.project, p, "height").map_or_else(|| format!("{:.1}", p.height / 2.0), |v| format!("({v}).toDouble() / 2")));
    if p.circular() { c } else { c.arg("barRadius", format!("Radius.circular({radius})")).arg("padding", "EdgeInsets.zero") }
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5, step 7), percent_indicator 4.2.2, at rest (the
/// animation settled on `percent`):
/// - circular (circular_percent_indicator.dart:237-317): `Material › Container › Column(min, center, center) ›
///   Container(width: 2r, height: 2r) › Stack › CustomPaint(_CirclePainter, child: Center(Text) or SizedBox.expand)`:
///   the background circle and the progress arc from `startAngle - 90°`, both stroked `lineWidth` wide on the radius
///   `r - lineWidth / 2` (butt caps);
/// - linear (linear_percent_indicator.dart:238-417): `Material › Container › Row(max, center) › Expanded(Container(width:
///   ∞, height: lineHeight) › Stack › CustomPaint(_LinearPainter, child: Center(Text) or Container()))`: the background
///   rounded by `barRadius`, then the progress `percent` of the width, clipped to it (a progress of 0 is transparent).
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::geom::{Axis, Offset, Rect};
    use crate::layout::paint::Op;
    use crate::layout::prim::{CrossAxisAlignment, FlexSpec, MainAxisAlignment, MainAxisSize};
    use crate::layout::sketch::{self, Cap, Path, SketchPaint};
    use crate::layout::{build::Special, compose, reserved, tree::Paint};
    use std::rc::Rc;
    let p = &n.props;
    let f = p.form();
    let percent = ((p.value() as f64 * 100.0).round() / 100.0).clamp(0.0, 1.0);
    let (progress, background) = (cx.color(p.color()), cx.color(p.fill()));
    // `center: Text(…, style: <theme style>.override(color: <the text's own colour>))`.
    let center = (!p.text().is_empty()).then(|| {
        let mut text_props = p.clone();
        *text_props.color_mut() = crate::widget_specs::decode_color(p.spec.get("text_color").map(String::as_str).unwrap_or(""));
        if text_props.style().is_empty() {
            *text_props.style_mut() = "Headline Small".into();
        }
        let text = cx.rt.resolve(p.text());
        let t = reserved::text(cx, &text_props, text);
        compose::center(&mut cx.tree, Some(t))
    });
    let body = if p.circular() {
        // `radius`: the Diameter / 2, or `MediaQuery.sizeOf(context).width * {diameter / 200:.4}`.
        let r = if p.spec.get("diameter_unit").is_some_and(|u| u == "%") {
            cx.media.size.w * ((f.diameter as f64 / 200.0) * 10000.0).round() / 10000.0
        } else {
            f.diameter as f64 / 2.0
        };
        let line_width = ((p.height as f64) * 10.0).round() / 10.0;
        let start = f.start_angle.unwrap_or(0.0) as f64;
        let child = center.unwrap_or_else(|| compose::sized_box_expand(&mut cx.tree, None));
        let square = compose::sized_box(&mut cx.tree, Some(2.0 * r), Some(2.0 * r), Some(child));
        let painter: sketch::SketchFn = Rc::new(move |rect: Rect| {
            let c = Offset::new(rect.x + rect.w / 2.0, rect.y + rect.h / 2.0);
            let radius = r - line_width / 2.0;
            let oval = Rect::new(c.x - radius, c.y - radius, 2.0 * radius, 2.0 * radius);
            let mut circle = Path::new();
            circle.add_oval(oval);
            let mut arc = Path::new();
            arc.add_arc(oval, (start - 90.0).to_radians(), (percent * 360.0).to_radians());
            vec![sketch::path(circle, SketchPaint::stroke(background, line_width, Cap::Butt)), sketch::path(arc, SketchPaint::stroke(progress, line_width, Cap::Butt))]
        });
        cx.special.insert(square, Special::Sketch(painter));
        let spec = FlexSpec {
            direction: Axis::Vertical,
            main_axis_size: MainAxisSize::Min,
            main_axis_alignment: MainAxisAlignment::Center,
            cross_axis_alignment: CrossAxisAlignment::Center,
            ..FlexSpec::default()
        };
        compose::flex(&mut cx.tree, spec, &[square])
    } else {
        let bar_radius = p.spec.get("end_radius").and_then(|v| v.trim().parse::<f64>().ok()).unwrap_or(p.height as f64 / 2.0);
        // The line's Width (the Diameter's field), a share of the screen in %.
        let width = if p.spec.get("diameter_unit").is_some_and(|u| u == "%") { cx.media.size.w * f.diameter as f64 / 100.0 } else { f.diameter as f64 };
        let child = center.unwrap_or_else(|| compose::sized_box_shrink(&mut cx.tree, None));
        let line = compose::sized_box(&mut cx.tree, Some(width), Some(p.height as f64), Some(child));
        let painter: sketch::SketchFn = Rc::new(move |rect: Rect| {
            let radius = [bar_radius.min(rect.h / 2.0).min(rect.w / 2.0); 4];
            let mut back = Path::new();
            back.add_rrect(rect, radius);
            let mut ops = vec![sketch::path(back, SketchPaint::fill(background))];
            if percent > 0.0 {
                let w = rect.w * percent;
                let mut bar = Path::new();
                bar.add_rrect(Rect::new(rect.x, rect.y, w, rect.h), [bar_radius.min(rect.h / 2.0).min(w / 2.0); 4]);
                ops.push(Op::ClipRRect { rect, radius, oval: false });
                ops.push(sketch::path(bar, SketchPaint::fill(progress)));
                ops.push(Op::ClipPop);
            }
            ops
        });
        cx.special.insert(line, Special::Sketch(painter));
        let spec = FlexSpec { cross_axis_alignment: CrossAxisAlignment::Center, ..FlexSpec::default() };
        compose::flex(&mut cx.tree, spec, &[line])
    };
    compose::proxy(&mut cx.tree, Paint::None, Some(body), "Material")
}

#[cfg(test)]
mod tests {
    use crate::model::{ColorRef, Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::ProgressBar).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["percent"]["default"], &props["percent"]["bindable"]), (&json!(0.5), &json!("value")));
        assert_eq!((&props["diameter"]["default"], &props["lineWidth"]["default"]), (&json!(120.0), &json!(12.0)));
        assert_eq!((&props["progressColor"]["default"], &props["backgroundColor"]["default"]), (&json!("Primary"), &json!("Accent 4")));
        assert_eq!((&props["text"]["default"], &props["themeStyle"]["default"]), (&json!("50%"), &json!("Headline Small")));
        assert_eq!(props["startAngle"]["default"], Value::Null);
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Progress");
        let bar = Node::new(Kind::ProgressBar);
        let id = bar.id;
        p.pages[0].root.children.push(bar);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "percent": 0.25, "diameter": "40%", "lineWidth": 8, "startAngle": 90, "animation": false, "progressColor": "#123456", "backgroundColor": "Secondary", "text": "25%", "fontSize": 18 })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("CircularPercentIndicator(percent: 0.25, radius: MediaQuery.sizeOf(context).width * 0.2000, lineWidth: 8.0, animation: false, startAngle: 90.0, center: Text('25%', style: context.appTextStyles.headlineSmall.override(fontSize: 18.0)), progressColor: Color(0xFF123456), backgroundColor: context.appColors.secondary),\n"), "{code}");
        let stored = &p.pages[0].root.find(id).unwrap().props;
        assert_eq!((stored.form().diameter, stored.spec.get("diameter_unit").map(String::as_str), stored.height, stored.color()), (40.0, Some("%"), 8.0, &ColorRef::Custom([0x12, 0x34, 0x56, 0xFF])));
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["diameter"], &view["props"]["startAngle"], &view["props"]["progressColor"]), (&json!("40%"), &json!(90.0), &json!("#123456")));
        assert!(!view["props"].as_object().unwrap().contains_key("form") && !view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "circular": false, "text": "", "animation": true })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("LinearPercentIndicator(percent: 0.25, width: MediaQuery.sizeOf(context).width * 0.4000, lineHeight: 8.0, animation: true, animateFromLastPercent: true, progressColor: Color(0xFF123456), backgroundColor: context.appColors.secondary, barRadius: Radius.circular(4.0), padding: EdgeInsets.zero),\n"), "{code}");
        let e = set(&mut p, json!({ "diameter": "big%" })).unwrap_err();
        assert!(e.contains("\"diameter\" can't be \"big%\""), "{e}");
    }

    /// The text block's Text Color is the centre text's own (spec "text_color" and its ⚙), not the Progress Color; Text
    /// Align and Text Overflow Replacement are the centre Text's; a linear bar's rounded ends follow Thickness' ⚙.
    #[test]
    fn the_text_has_its_own_colour_and_alignment() {
        fn bind(n: &mut Node, key: &str, name: &str, ty: &str) {
            n.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        }
        let mut p = Project::blank("Bugs");
        p.app_state.push(crate::model::Variable::new("value", crate::model::VarType::Double, "4"));
        p.app_state.push(crate::model::Variable::new("tint", crate::model::VarType::Color, "#FF5722"));
        let mut bar = Node::new(Kind::ProgressBar);
        *bar.props.color_mut() = ColorRef::theme("Secondary");
        bar.props.spec.insert("text_color".into(), "Tertiary".into());
        *bar.props.text_align_mut() = crate::model::TextAlignment::Center;
        *bar.props.text_overflow_mut() = Some(crate::model::TextOverflowMode::Ellipsis);
        let mut bound = Node::new(Kind::ProgressBar);
        *bound.props.circular_mut() = false;
        bind(&mut bound, "text_color", "tint", "Color");
        bind(&mut bound, "height", "value", "Double");
        p.pages[0].root.children = vec![bar, bound];
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("center: Text('50%', style: context.appTextStyles.headlineSmall.override(color: context.appColors.tertiary), textAlign: TextAlign.center, overflow: TextOverflow.ellipsis), progressColor: context.appColors.secondary,"), "{code}");
        assert!(code.contains("center: Text('50%', style: context.appTextStyles.headlineSmall.override(color: tint)), progressColor: context.appColors.primary,"), "{code}");
        assert!(code.contains("barRadius: Radius.circular((value).toDouble() / 2), padding: EdgeInsets.zero),"), "{code}");
    }
}
