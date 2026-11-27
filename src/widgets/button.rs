//! Button in the widget registry (PLAN_MIGRATION.md, phase 4, family 2): FlutterFlow's FFButtonWidget with its
//! FFButtonOptions, after the original's ButtonCodeGen. The text style props are Text's (crate::widgets::text), kept
//! in the same fields (the `button` group of `WidgetProps` holds Text's font settings too).
//!
//! What stays outside: "has no action" is a shared rule (crate::widgets::rules::missing_action, with IconButton)
//! checked by `project_issues` at its place; the focus border (FullFocusIndicator around the button, outside its
//! alignment) and the padding around it (spec "outer_padding") are wrappers of `Gen::node_inner`, like every
//! widget's; the "Button Text" section's title comes from right.rs as every widget's does.

use super::container::BORDER_RADIUS;
use super::panel::{Cell, Editor, PanelCtx, Row, Section};
use super::text::{BOLD, COLOR, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, LINE_THROUGH, OVERFLOW, SHADOWS, TEXT, THEME_STYLE, UNDERLINE};
use super::{color_from, color_value, from, PropSpec, PropType, WidgetSpec};
use crate::app::{MUTED, TEXT as TEXT_COLOR};
use crate::codegen::{color, edge, style, Gen};
use crate::dart::Call;
use crate::model::{ColorRef, Kind, Node, Trigger, VarType};
use egui::{vec2, FontId, RichText, Ui};
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Button,
    label: "Button",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &["spec.outer_padding"],
    description: "A button with a text and an optional icon, exported as Flutter's ElevatedButton (ElevatedButton.icon) in a SizedBox of its size, its look in ElevatedButton.styleFrom («button» when its loading spinner can show); its On Tap actions run on onPressed.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &SECTIONS,
    build: Some(build),
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e962}'),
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
    *p.text_mut() = "Button".into();
    *p.fill_mut() = ColorRef::theme("Primary");
    *p.color_mut() = ColorRef::Custom([255, 255, 255, 255]);
    *p.radius_mut() = 8.0;
    p.width_mode = SizeMode::Auto;
    p.height_mode = SizeMode::Fixed;
    p.height = 40.0;
    p.padding = [16.0, 0.0, 16.0, 0.0];
    *p.style_mut() = "Title Small".into();
    *p.elevation_mut() = 0.0;
    *p.icon_mut() = String::new();
}

const ICON_ALIGNMENTS: &[&str] = &["start", "end"];

/// A colour of the button's own states (`disabledColor`…): no ⚙.
macro_rules! state_color {
    ($name:literal, $label:literal, $help:literal, $field:ident) => {
        PropSpec { name: $name, label: $label, ty: PropType::Color, optional: true, help: $help, binding: None, fields: &[concat!("button.", stringify!($field))],
            get: |p| color_value(&p.button().$field), set: |p, v| { p.button_mut().$field = color_from($name, v)?; Ok(()) }, ff: None, dart: None }
    };
}

static PROPS: [PropSpec; 35] = [
    TEXT,
    PropSpec { help: "a theme text style (Title Small on a new button)", ..THEME_STYLE },
    // The text's colour (textStyle), stored in `color` as Text's; the button's own colour is fillColor.
    PropSpec { help: "the text's colour (textStyle); the button's colour is fillColor", ..COLOR }.with_ff("button.text.colorValue").with_dart("color|foregroundColor|textColor"),
    FONT_SIZE.with_ff("button.text.fontSizeValue"),
    PropSpec { help: "100 to 900; 400 keeps the theme style's weight (or bold's)", ..FONT_WEIGHT },
    PropSpec { help: "the same as fontWeight 600 while fontWeight keeps the theme style's (a theme widget style sets it)", ..BOLD },
    FONT_FAMILY,
    ITALIC,
    UNDERLINE,
    LINE_THROUGH,
    LETTER_SPACING,
    LINE_HEIGHT,
    SHADOWS,
    PropSpec { help: "the button's text (its Text's overflow)", ..OVERFLOW },
    PropSpec { name: "icon", label: "Icon", ty: PropType::Text, optional: false, help: "a Material icon name, \"fa:<name>\" for Font Awesome, or empty for no icon", binding: Some("icon"), fields: &["icon"],
        get: |p| json!(p.icon()), set: |p, v| { *p.icon_mut() = from("icon", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "iconSize", label: "Icon Size", ty: PropType::Number, optional: false, help: "", binding: Some("icon_size"), fields: &["icon_size"],
        get: |p| json!(p.icon_size()), set: |p, v| { *p.icon_size_mut() = from("iconSize", v)?; Ok(()) }, ff: Some("button.iconValue.inputValue.sizeValue"), dart: None },
    PropSpec { name: "iconColor", label: "Icon Color", ty: PropType::Color, optional: true, help: "null keeps the text's colour", binding: Some("icon_color"), fields: &["button.icon_color"],
        get: |p| color_value(&p.button().icon_color), set: |p, v| { p.button_mut().icon_color = color_from("iconColor", v)?; Ok(()) }, ff: Some("button.iconValue.inputValue.colorValue"), dart: None },
    PropSpec { name: "iconAlignment", label: "Icon Position", ty: PropType::Choice(ICON_ALIGNMENTS), optional: false, help: "the icon before the text (start, Leading) or after it (end, Trailing)", binding: None, fields: &["button.icon_trailing"],
        get: |p| json!(ICON_ALIGNMENTS[usize::from(p.button().icon_trailing)]),
        set: |p, v| {
            let s: String = from("iconAlignment", v)?;
            p.button_mut().icon_trailing = match s.as_str() { "start" => false, "end" => true, _ => return Err(format!("\"iconAlignment\" is one of {}", ICON_ALIGNMENTS.join(", "))) };
            Ok(())
        }, ff: None, dart: None },
    PropSpec { name: "iconPadding", label: "Icon Padding", ty: PropType::Object, optional: false, help: "around the icon: [start, top, end, bottom]", binding: None, fields: &["button.icon_padding"],
        get: |p| json!(p.button().icon_padding), set: |p, v| { p.button_mut().icon_padding = from("iconPadding", v)?; Ok(()) }, ff: None, dart: None },
    // Not `color`: the stored `color` is the text's.
    PropSpec { name: "fillColor", label: "Fill Color", ty: PropType::Color, optional: true, help: "the button's colour (styleFrom's backgroundColor)", binding: Some("fill"), fields: &["fill"],
        get: |p| color_value(p.fill()), set: |p, v| { *p.fill_mut() = color_from("fillColor", v)?; Ok(()) }, ff: Some("button.fillColorValue"), dart: Some("backgroundColor") },
    PropSpec { name: "elevation", label: "Elevation", ty: PropType::Number, optional: false, help: "", binding: Some("elevation"), fields: &["elevation"],
        get: |p| json!(p.elevation()), set: |p, v| { *p.elevation_mut() = from("elevation", v)?; Ok(()) }, ff: Some("button.elevationValue"), dart: None },
    PropSpec { name: "borderColor", label: "Border Color", ty: PropType::Color, optional: true, help: "the borderSide's colour", binding: Some("border_color"), fields: &["border_color"],
        get: |p| color_value(p.border_color()), set: |p, v| { *p.border_color_mut() = color_from("borderColor", v)?; Ok(()) }, ff: Some("button.borderColorValue"), dart: None },
    PropSpec { name: "borderWidth", label: "Border Width", ty: PropType::Number, optional: false, help: "the borderSide's width; 0 for no border", binding: Some("border_width"), fields: &["border_width"],
        get: |p| json!(p.border_width()), set: |p, v| { *p.border_width_mut() = from("borderWidth", v)?; Ok(()) }, ff: Some("button.borderWidthValue"), dart: None },
    BORDER_RADIUS,
    // Not `padding`: on other widgets the stored `padding` is the space around them. A Button's stored `padding` is
    // this one, inside the button; the padding around it is spec "outer_padding".
    PropSpec { name: "buttonPadding", label: "Button Padding", ty: PropType::Object, optional: false, help: "the padding around the text inside the button (styleFrom's padding): [start, top, end, bottom]", binding: None, fields: &["padding"],
        get: |p| json!(p.padding), set: |p, v| { p.padding = from("buttonPadding", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "showLoadingIndicator", label: "Show Loading Indicator", ty: PropType::Bool, optional: false, help: "a spinner while the actions run", binding: Some("show_loading"), fields: &["button.show_loading"],
        get: |p| json!(p.button().show_loading), set: |p, v| { p.button_mut().show_loading = from("showLoadingIndicator", v)?; Ok(()) }, ff: Some("button.showLoadingIndicatorValue"), dart: None },
    // Not `disabled`: the switch only turns the options on; the button is disabled while their condition holds.
    PropSpec { name: "disableOptions", label: "Button Disable Options", ty: PropType::Bool, optional: false, help: "the button is disabled (no onPressed, its disabled colours) while the condition bound to \"disabled\" holds", binding: Some("disabled"), fields: &["button.disable_options"],
        get: |p| json!(p.button().disable_options), set: |p, v| { p.button_mut().disable_options = from("disableOptions", v)?; Ok(()) }, ff: None, dart: None },
    state_color!("disabledColor", "Disabled Color", "with disableOptions", disabled_color).with_ff("button.disabledColorValue"),
    state_color!("disabledTextColor", "Text/Icon Color", "with disableOptions: the text's and icon's", disabled_text_color).with_ff("button.disabledTextColorValue"),
    PropSpec { name: "disablePreview", label: "Preview in UI Builder", ty: PropType::Bool, optional: false, help: "the canvas shows the button disabled (not exported)", binding: None, fields: &["button.disable_preview"],
        get: |p| json!(p.button().disable_preview), set: |p, v| { p.button_mut().disable_preview = from("disablePreview", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "hoverStyle", label: "Button Hover Style", ty: PropType::Bool, optional: false, help: "use the hover colours and elevation under the pointer", binding: None, fields: &["button.hover_style"],
        get: |p| json!(p.button().hover_style), set: |p, v| { p.button_mut().hover_style = from("hoverStyle", v)?; Ok(()) }, ff: Some("button.hasHoverStyle"), dart: None },
    state_color!("hoverColor", "Fill Color", "with hoverStyle", hover_color).with_ff("button.hoverColorValue"),
    state_color!("hoverBorderColor", "Border Color", "with hoverStyle: the hoverBorderSide's colour (1 wide)", hover_border_color).with_ff("button.hoverBorderColorValue"),
    state_color!("hoverTextColor", "Text/Icon Color", "with hoverStyle: the text's and icon's", hover_text_color).with_ff("button.hoverTextColorValue"),
    PropSpec { name: "hoverElevation", label: "Elevation", ty: PropType::Number, optional: true, help: "with hoverStyle", binding: None, fields: &["button.hover_elevation"],
        get: |p| json!(p.button().hover_elevation), set: |p, v| { p.button_mut().hover_elevation = from("hoverElevation", v)?; Ok(()) }, ff: Some("button.hoverElevationValue"), dart: None },
];

/// The "Button Text" section (28-button/03-panneau-defile): « Text ⚙ » and its field, then the text rows (Theme Text
/// Style, Font Family, Font Weight | Styling, Font Size ⚙ | Text Color ⚙, Line Height ⚙ | Letter Spacing ⚙, Shadows,
/// Text Overflow Replacement). The field 25 under the body's top, Theme Text Style's 63 under it, the rule 10 under
/// the last list.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(button_text))];

/// Button Default Style, the Disable Options and Hover Style blocks, Icon Properties (28-button/04 … 08).
static SECTIONS: [Section; 3] = [
    Section::Titled("Button Default Style", "width height fill elevation border radius padding loading", &[Row::Editor(Editor::Custom(default_style))]),
    Section::Untitled("Button Disable Options Button Hover Style disabled hover", &[Row::Editor(Editor::Custom(state_blocks))]),
    Section::Untitled("Icon Properties icon size color position padding", &[Row::Editor(Editor::Custom(icon_properties))]),
];

/// The weight written: the one chosen (not 0 or 400, the theme style's), else 600 for Bold.
fn weight(bold: bool, font_weight: u16) -> Option<u16> {
    match font_weight {
        0 | 400 => bold.then_some(600),
        w => Some(w),
    }
}

fn button_text(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::text_rows::{self as tr, Rows};
    use crate::text_panel as tp;
    ui.spacing_mut().item_spacing.y = 0.0;
    let id = ctx.id;
    let top = ui.cursor().top();
    let (x, w) = (ui.max_rect().left(), ui.available_width());
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(egui::Rect::from_min_size(egui::pos2(x, top), vec2(w, 3000.0))));
    let field = egui::Rect::from_min_size(egui::pos2(x, top + 25.0), vec2(w, 32.0));
    let l = tp::label(&child, x, field.top() - 22.0, "Text");
    tp::variable(&mut child, l, "Text", id, "text", VarType::String, ctx.bindings, ctx.choices);
    if !tp::bound_chip(&mut child, field, (id, "text"), ctx.bindings, "text") {
        let mut text = ctx.props.text().clone();
        if tp::line(&mut child, field, egui::Id::new(("button-text", id)), &mut text, "Type something...").changed() { *ctx.props.text_mut() = text; }
    }
    let rows = Rows { styling: true, align: false, max_lines: false, shadows: true, overflow: true, color: "White", keys: [Some("font_size"), Some("color"), Some("line_height"), Some("letter_spacing"), None] };
    let bottom = tr::draw(&mut child, x, w, top + 88.0, id, 0, ctx.props, ctx.theme, ctx.bindings, ctx.choices, rows);
    ui.allocate_exact_size(vec2(w, bottom + 10.0 - top), egui::Sense::hover());
}

/// Width | Height, Fill Color ⚙ | Elevation ⚙, Border Color ⚙ | Border Width ⚙, Border Radius, Button Padding (its
/// label on two lines beside the padding's bar, the frame under them), Show Loading Indicator ⚙.
fn default_style(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::ff_rows::{self as fr, Form, HALF, FIELD};
    let id = ctx.id;
    let mut f = Form::begin(ui);
    fr::stored_size(ui, ctx, &mut f, true);
    let cap = f.line();
    fr::label_var(ui, f.x, cap, "Fill Color", Some(("fill", VarType::Color)), id, ctx.bindings, ctx.choices);
    fr::label_var(ui, f.right_x(), cap, "Elevation", Some(("elevation", VarType::Double)), id, ctx.bindings, ctx.choices);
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
    fr::label_var(ui, f.x, cap, "Border Color", Some(("border_color", VarType::Color)), id, ctx.bindings, ctx.choices);
    fr::label_var(ui, f.right_x(), cap, "Border Width", Some(("border_width", VarType::Double)), id, ctx.bindings, ctx.choices);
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
    // Border Radius, kept in `radius` (spec "radii" once the corners differ).
    let before = ctx.props.radius();
    ctx.props.spec.insert("radius".into(), fr::decimal(before as f64));
    fr::border_radius(ui, ctx, &mut f, "radius", true, true);
    let after = ctx.props.spec.remove("radius").and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0);
    if after != before { *ctx.props.radius_mut() = after; }
    padding_block(ui, &mut f, egui::Id::new(("button-padding", id)), "Button", &mut ctx.props.padding, ctx.spacing_tokens);
    let cap = f.switch();
    fr::label_var(ui, f.x, cap, "Show Loading Indicator", Some(("show_loading", VarType::Boolean)), id, ctx.bindings, ctx.choices);
    let mut on = ctx.props.button().show_loading;
    if fr::switch(ui, egui::Id::new(("button-loading", id)), f.x + f.w, cap + 4.5, &mut on).changed() { ctx.props.button_mut().show_loading = on; }
    f.space(1.0);
    let _ = (HALF, FIELD);
    f.finish(ui);
}

/// « <name> / Padding » on two lines beside the padding's bar (Independent | Uniform, copy, token, reset), then its
/// frame (130 high) 51 under the row's start.
pub(super) fn padding_block(ui: &mut Ui, f: &mut super::ff_rows::Form, id: egui::Id, name: &str, p: &mut [f32; 4], tokens: &[(String, f32)]) {
    padding_block_at(ui, f, id, name, p, tokens, 28.0, 51.0);
}

/// padding_block with the label's middle `center` and the frame `frame` under the row's start.
#[allow(clippy::too_many_arguments)]
pub(super) fn padding_block_at(ui: &mut Ui, f: &mut super::ff_rows::Form, id: egui::Id, name: &str, p: &mut [f32; 4], tokens: &[(String, f32)], center: f32, frame_at: f32) {
    use super::ff_rows as fr;
    let top = f.end;
    let center = top + center;
    fr::label(ui, f.x, center - 14.0, name, fr::MUTED);
    fr::label(ui, f.x, center + 5.0, "Padding", fr::MUTED);
    let row = egui::Rect::from_min_size(egui::pos2(f.x, center - 12.0), vec2(f.w, 24.0));
    let uniform = crate::common_props::padding_bar(ui, id, row, f.x + 59.0, p, tokens);
    if uniform {
        let r = egui::Rect::from_min_size(egui::pos2(f.x, top + frame_at), vec2(f.w, 32.0));
        crate::common_props::padding_uniform(ui, id, r, p);
        f.end = top + frame_at + 32.0;
    } else {
        let frame = egui::Rect::from_min_size(egui::pos2(f.x, top + frame_at), vec2(f.w, 130.0));
        crate::common_props::padding_frame(ui, id, frame, p);
        f.end = top + frame_at + 130.0;
    }
}

/// « Button Disable Options » and « Button Hover Style »: a semibold title and its switch between two rules, the
/// rows they show under it while on (07-disable-options-on, 08-hover-style-on).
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
    // Button Disable Options.
    let mut cap = top + 21.0;
    let mut on = ctx.props.button().disable_options;
    if head(ui2, cap, "Button Disable Options", &mut on, "disable") { ctx.props.button_mut().disable_options = on; }
    let mut y = cap + 30.0;
    if on {
        let r = egui::Rect::from_min_size(egui::pos2(x, cap + 30.0), vec2(w, FIELD));
        let mut c = ui2.new_child(egui::UiBuilder::new().max_rect(r));
        crate::bindings::condition_box(&mut c, id, "disabled", ctx.bindings, ctx.choices);
        let mut preview = ctx.props.button().disable_preview;
        let check = r.bottom() + 26.0;
        if let Some(v) = fr::checkbox(ui2, egui::Id::new(("button-preview", id)), x + 1.0, check - 8.0, preview, "Preview in UI Builder") { preview = v; ctx.props.button_mut().disable_preview = v; }
        let _ = preview;
        let ccap = check + 31.0;
        fr::label_var(ui2, x, ccap, "Disabled Color", Some(("disabled_color", VarType::Color)), id, ctx.bindings, ctx.choices);
        fr::label_var(ui2, x + w - HALF, ccap, "Text/Icon Color", Some(("disabled_text_color", VarType::Color)), id, ctx.bindings, ctx.choices);
        chip(ui2, ctx, egui::Rect::from_min_size(egui::pos2(x, ccap + 18.0), vec2(HALF, FIELD)), "Disabled Color", 0);
        chip(ui2, ctx, egui::Rect::from_min_size(egui::pos2(x + w - HALF, ccap + 18.0), vec2(HALF, FIELD)), "Text/Icon Color", 1);
        y = ccap + 18.0 + FIELD + 10.0;
    }
    rule(ui2, y);
    // Button Hover Style.
    cap = y + 23.0;
    let mut on = ctx.props.button().hover_style;
    if head(ui2, cap, "Button Hover Style", &mut on, "hover") { ctx.props.button_mut().hover_style = on; }
    y = cap + 30.0;
    if on {
        let c1 = cap + 35.0;
        fr::label_var(ui2, x, c1, "Fill Color", Some(("hover_color", VarType::Color)), id, ctx.bindings, ctx.choices);
        fr::label_var(ui2, x + w - HALF, c1, "Border Color", Some(("hover_border_color", VarType::Color)), id, ctx.bindings, ctx.choices);
        chip(ui2, ctx, egui::Rect::from_min_size(egui::pos2(x, c1 + 18.0), vec2(HALF, FIELD)), "Fill Color", 2);
        chip(ui2, ctx, egui::Rect::from_min_size(egui::pos2(x + w - HALF, c1 + 18.0), vec2(HALF, FIELD)), "Border Color", 3);
        let c2 = c1 + 18.0 + FIELD + 15.0;
        fr::label_var(ui2, x, c2, "Text/Icon Color", Some(("hover_text_color", VarType::Color)), id, ctx.bindings, ctx.choices);
        fr::label_var(ui2, x + w - HALF, c2, "Elevation", Some(("hover_elevation", VarType::Double)), id, ctx.bindings, ctx.choices);
        chip(ui2, ctx, egui::Rect::from_min_size(egui::pos2(x, c2 + 18.0), vec2(HALF, FIELD)), "Text/Icon Color", 4);
        let cell = egui::Rect::from_min_size(egui::pos2(x + w - HALF, c2 + 18.0), vec2(HALF, FIELD));
        let shown = ctx.props.button().hover_elevation.map(|v| fr::decimal(v as f64)).unwrap_or_default();
        if let Some(t) = fr::number_field(ui2, cell, egui::Id::new(("button-hover-elevation", id)), &shown, 0.0) { ctx.props.button_mut().hover_elevation = t.parse().ok(); }
        y = c2 + 18.0 + FIELD + 10.0;
    }
    rule(ui2, y);
    ui.allocate_exact_size(vec2(w, y + 1.0 - top), egui::Sense::hover());
}

/// A rule across the card at `y` (the blocks' own, as the sections').
pub(super) fn state_rule(ui: &Ui, x: f32, w: f32, y: f32) {
    ui.painter().hline((x - 12.0)..=(x + w + 12.0), y + 0.5, egui::Stroke::new(1.0, crate::right::SECTION_RULE));
}

/// A block's semibold title (its capitals at `cap`) and its switch at the content's end; true when switched.
#[allow(clippy::too_many_arguments)]
pub(super) fn state_head(ui: &mut Ui, x: f32, w: f32, cap: f32, id: u64, title: &str, key: &str, on: &mut bool) -> bool {
    ui.painter().text(egui::pos2(x, cap - 3.0), egui::Align2::LEFT_TOP, title, crate::setup_kit::semibold(13.0), TEXT_COLOR);
    super::ff_rows::switch(ui, egui::Id::new(("button-state", id, key)), x + w, cap + 4.5, on).changed()
}

/// A state colour's chip (0 disabled, 1 disabled text / icon, 2 hover fill, 3 hover border, 4 hover text / icon).
pub(super) fn state_color(ui: &mut Ui, ctx: &mut PanelCtx, r: egui::Rect, which: u8) {
    let id = ctx.id;
    let b = ctx.props.button_mut();
    let c = match which { 0 => &mut b.disabled_color, 1 => &mut b.disabled_text_color, 2 => &mut b.hover_color, 3 => &mut b.hover_border_color, _ => &mut b.hover_text_color };
    let mut v = c.clone();
    if super::fine::color(ui, r, egui::Id::new(("button-state-color", id, which)), &mut v, ctx.theme, ColorRef::None, true) { *c = v; }
}

/// « Icon Properties ⚙ » (grey, as FlutterFlow's), folding; Icon (« None » or the icon, its picker), Icon Size ⚙ |
/// Icon Color ⚙ once an icon is chosen, Icon Position, Icon Padding.
fn icon_properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::ff_rows::{self as fr, Form, FIELD};
    let id = ctx.id;
    let open = icon_head(ui, ctx, "Icon Properties", ("icon", VarType::String));
    if !open { return; }
    let mut f = Form::begin(ui);
    let cap = f.custom(12.0, 22.0 + FIELD, 10.0);
    fr::label(ui, f.x, cap, "Icon", fr::MUTED);
    let r = egui::Rect::from_min_size(egui::pos2(f.x, cap + 22.0), vec2(132.0, FIELD));
    let mut c = ui.new_child(egui::UiBuilder::new().max_rect(r));
    let (p, custom_icons) = (&mut *ctx.props, ctx.custom_icons);
    crate::icon_picker::button_clearable(&mut c, ("button-icon", id), p.icon_mut(), custom_icons);
    if !ctx.props.icon().is_empty() {
        let cap = f.line();
        fr::label_var(ui, f.x, cap, "Icon Size", Some(("icon_size", VarType::Double)), id, ctx.bindings, ctx.choices);
        fr::label_var(ui, f.right_x(), cap, "Icon Color", Some(("icon_color", VarType::Color)), id, ctx.bindings, ctx.choices);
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
    fr::label(ui, f.x, cap, "Icon Position", fr::MUTED);
    let at = usize::from(ctx.props.button().icon_trailing);
    if let Some(i) = fr::dropdown(ui, egui::Id::new(("button-icon-position", id)), f.full(cap + 19.0), &["Leading", "Trailing"], at) { ctx.props.button_mut().icon_trailing = i == 1; }
    padding_block(ui, &mut f, egui::Id::new(("button-icon-padding", id)), "Icon", &mut ctx.props.button_mut().icon_padding, ctx.spacing_tokens);
    f.space(-10.0);
    f.finish(ui);
}

/// A section head in FlutterFlow's grey (the icon sections: « Icon Properties », « On Icon Properties »…) with the ⚙
/// of `bind` after its title, 14 under the rule above it; whether it is open (a click folds it).
pub fn icon_head(ui: &mut Ui, ctx: &mut PanelCtx, title: &str, bind: (&'static str, VarType)) -> bool {
    ui.spacing_mut().item_spacing.y = 0.0;
    ui.add_space(14.0);
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), egui::Sense::click());
    let galley = ui.painter().text(rect.left_center(), egui::Align2::LEFT_CENTER, title, crate::setup_kit::semibold(13.0), MUTED);
    let key = egui::Id::new(("icon-head", ctx.id, title));
    let mut open = ui.data(|d| d.get_temp::<bool>(key)).unwrap_or(true);
    let at = egui::Rect::from_center_size(egui::pos2(galley.right() + 13.0, rect.center().y), vec2(20.0, 20.0));
    crate::bindings::variable_button_at(ui, at, title, ctx.id, bind.0, bind.1, ctx.bindings, ctx.choices);
    let chevron = if open { crate::setup_kit::icon::CHEVRON_DOWN } else { crate::setup_kit::icon::CHEVRON_RIGHT };
    ui.painter().text(rect.right_center() - vec2(8.0, 0.0), egui::Align2::CENTER_CENTER, chevron.to_string(), FontId::new(15.0, egui::FontFamily::Name("lucide-light".into())), if response.hovered() { TEXT_COLOR } else { MUTED });
    if response.clicked() && !at.contains(ui.input(|i| i.pointer.interact_pos()).unwrap_or_default()) { open = !open; ui.data_mut(|d| d.insert_temp(key, open)); }
    if !open { ui.add_space(15.0); }
    else { ui.add_space(6.0); }
    open || !ctx.query.is_empty()
}

/// The button's code at `ind`: see `standard_code`.
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    standard_code(g, n, ind)
}

/// The button in the standard style (PLAN_CODE_PROPRE.md, lot 4e): the `ElevatedButton` that FullButton/FullButton
/// builds, written out — `SizedBox(width, height)` › `ElevatedButton` (`ElevatedButton.icon` with an icon), its
/// `ButtonStyle` from `ElevatedButton.styleFrom` with the same values (`.copyWith` for the hover state), the text as
/// its child. The same widgets with the same values: the same look in every state. While the On Tap actions run, the
/// old widget showed a spinner (Show Loading Indicator, on by default): visible only when the actions wait for
/// something (`await`); then the button is a `FullButton` (lib/core/widgets/full_button.dart), the same
/// ElevatedButton with that spinner. A button disabled by its Disable Options has no onPressed, so it shows its
/// disabled colours, as the canvas does (the old widget always passed one, and never showed them).
fn standard_code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let b = p.button();
    let acts: Vec<crate::model::Action> = n.flows.iter().filter(|f| f.trigger == Trigger::OnTap).flat_map(|f| f.actions.clone()).collect();
    let condition = if b.disable_options { crate::bindings::dart_value(g.project, p, "disabled") } else { None };
    let on_pressed = g.block(ind + 1, |g, at| {
        match &condition {
            Some(c) => g.line(at, &format!("onPressed: ({c}) ? null : () async {{")),
            None => g.line(at, "onPressed: () async {"),
        }
        g.actions(at + 1, &acts);
        g.line(at, "},");
    });
    let waits = on_pressed.iter().any(|(_, line)| line.contains("await "));
    let loading = match crate::bindings::dart_value(g.project, p, "show_loading") {
        Some(v) => Some(Some(v)),
        None if b.show_loading && waits => Some(None),
        None => None,
    };
    let text_color = g.bound_color(p, "color", p.color());
    let mut label = Call::new("Text").one_line().inline(g.bound_text(p, "text", p.text())).arg("style", text_style(g, n));
    if let Some(m) = p.text_overflow() { label = label.arg("overflow", m.dart()); }
    let icon = (!p.icon().is_empty()).then(|| {
        let mut icon = Call::new("Icon").one_line().inline(g.icon_code(p));
        if b.icon_color != ColorRef::None || p.bindings.contains_key("icon_color") { icon = icon.arg("color", g.bound_color(p, "icon_color", &b.icon_color)); }
        let icon = icon.arg("size", format!("{:.1}", g.number(p, "icon_size", p.icon_size()))).flat();
        if b.icon_padding == [0.0; 4] { icon } else { format!("Padding(padding: {}, child: {icon})", edge(&b.icon_padding)) }
    });
    let name = match (&loading, &icon) {
        (Some(_), _) => g.names.button,
        (None, None) => "ElevatedButton",
        (None, Some(_)) => "ElevatedButton.icon",
    };
    let mut button = Call::new(name).arg_block(on_pressed).arg_call("style", button_style(g, n, &text_color));
    if let Some(icon) = icon { button = button.arg("icon", icon); }
    if b.icon_trailing && !p.icon().is_empty() { button = button.arg("iconAlignment", "IconAlignment.end"); }
    match loading {
        Some(show) => {
            if let Some(v) = show { button = button.arg("showLoadingIndicator", v); }
            button = button.arg("loadingColor", text_color.clone()).arg("child", label.flat());
        }
        None => button = button.arg(if p.icon().is_empty() { "child" } else { "label" }, label.flat()),
    }
    let mut sized = Call::new("SizedBox");
    if let Some(w) = g.dimension(p, "width", p.width_mode, p.width) { sized = sized.inline(format!("width: {w}")); }
    sized.inline(format!("height: {:.1}", g.number(p, "height", p.height))).child_open(button)
}

/// The button's `ButtonStyle`: what FullButton/FullButton gave `ElevatedButton.styleFrom` (then `.copyWith` for the
/// hover colours and elevation), with the button's values.
fn button_style(g: &Gen, n: &Node, text_color: &str) -> Call {
    let p = &n.props;
    let b = p.button();
    let elevation = format!("{:.1}", g.number(p, "elevation", p.elevation()));
    let side = (p.border_width() > 0.0 || p.bindings.contains_key("border_width"))
        .then(|| format!("BorderSide(color: {}, width: {:.1})", g.bound_color(p, "border_color", p.border_color()), g.number(p, "border_width", p.border_width())));
    let shape = match &side {
        Some(side) => format!("RoundedRectangleBorder(borderRadius: {}, side: {side})", g.radius_code(p)),
        None => format!("RoundedRectangleBorder(borderRadius: {})", g.radius_code(p)),
    };
    let style = Call::new("ElevatedButton.styleFrom")
        .arg("backgroundColor", g.bound_color(p, "fill", p.fill()))
        .arg("foregroundColor", text_color)
        // FFButtonOptions' disabledColor / disabledTextColor: written whenever set, as FlutterFlow does (they show
        // while onPressed is null).
        .arg_if(b.disabled_color != ColorRef::None, "disabledBackgroundColor", || color(&b.disabled_color))
        .arg_if(b.disabled_text_color != ColorRef::None, "disabledForegroundColor", || color(&b.disabled_text_color))
        .arg("elevation", elevation.clone())
        .arg("padding", edge(&p.padding))
        .arg("shape", shape);
    if !b.hover_style { return style; }
    let hovered = |on: String, off: String| format!("WidgetStateProperty.resolveWith((states) => states.contains(WidgetState.hovered) ? {on} : {off})");
    let hover = Call::new(&format!("{}.copyWith", style.flat()))
        .arg_if(b.hover_color != ColorRef::None, "overlayColor", || format!("WidgetStatePropertyAll({})", color(&b.hover_color)))
        .arg_if(b.hover_border_color != ColorRef::None, "side", || hovered(format!("BorderSide(color: {}, width: 1.0)", color(&b.hover_border_color)), side.clone().unwrap_or_else(|| "null".into())));
    let hover = match b.hover_elevation { Some(e) => hover.arg("elevation", hovered(format!("{e:.1}"), elevation)), None => hover };
    let hover = hover.arg_if(b.hover_text_color != ColorRef::None, "foregroundColor", || hovered(color(&b.hover_text_color), text_color.to_string()));
    if hover.args.is_empty() { style } else { hover }
}

/// The theme style with the button's text settings over it, the colour always written (Text's leaves an unset
/// colour out and writes Bold).
fn text_style(g: &Gen, n: &Node) -> String {
    let p = &n.props;
    let b = p.button();
    let mut extra = String::new();
    if !b.font_family.is_empty() { extra.push_str(&format!(", fontFamily: '{}'", b.font_family.replace('\'', ""))); }
    // 0 is the style's weight, as 400; Bold is 600.
    if let Some(w) = weight(p.bold(), b.font_weight) { extra.push_str(&format!(", fontWeight: FontWeight.w{w}")); }
    if p.font_size() > 0.0 || p.bindings.contains_key("font_size") { extra.push_str(&format!(", fontSize: {:.1}", g.number(p, "font_size", p.font_size()))); }
    if p.italic() { extra.push_str(", fontStyle: FontStyle.italic"); }
    match (p.underline(), b.strikethrough) {
        (true, true) => extra.push_str(", decoration: TextDecoration.combine([TextDecoration.underline, TextDecoration.lineThrough])"),
        (true, false) => extra.push_str(", decoration: TextDecoration.underline"),
        (false, true) => extra.push_str(", decoration: TextDecoration.lineThrough"),
        _ => {}
    }
    if b.letter_spacing != 0.0 || p.bindings.contains_key("letter_spacing") { extra.push_str(&format!(", letterSpacing: {}", g.number(p, "letter_spacing", crate::codegen::dart_f32(b.letter_spacing)))); }
    if b.line_height > 0.0 || p.bindings.contains_key("line_height") { extra.push_str(&format!(", lineHeight: {:.2}", g.number(p, "line_height", b.line_height))); }
    if !b.text_shadows.is_empty() {
        // Each shadow's own colour (Shadows › Color), else black at 25 %.
        let shadows: Vec<String> = b.text_shadows.iter().enumerate().map(|(i, s)| {
            let c = b.text_shadow_colors.get(i).filter(|c| **c != ColorRef::None).map(color).unwrap_or_else(|| "Color(0x40000000)".into());
            format!("Shadow(color: {c}, offset: Offset({:.1}, {:.1}), blurRadius: {:.1})", s[0], s[1], s[2])
        }).collect();
        extra.push_str(&format!(", shadows: [{}]", shadows.join(", ")));
    }
    format!("{}.override(color: {}{extra})", style(p.style()), g.bound_color(p, "color", p.color()))
}

/// FullButton's `build` (widgets/support.rs, `_FFButtonWidgetState`) at rest: `SizedBox(width: options.width, height:
/// options.height)` › `ElevatedButton` / `ElevatedButton.icon`, a `ButtonStyleButton` (button_style_button.dart:473-600)
/// with the M3 defaults of `_ElevatedButtonDefaultsM3`: `_InputPadding(48 × 48 on a phone)` › `ConstrainedBox(min
/// 64 × 40 + density)` › `Material(color, elevation, RoundedRectangleBorder(radius, side))` › `InkWell` ›
/// `Padding(options.padding + density)` › `Align(center, widthFactor: 1, heightFactor: 1)` › the label (`Text` in the
/// `labelLarge` of the button's `Material`), or with an icon `_ElevatedButtonWithIconChild`: `Row(mainAxisSize: min,
/// spacing: 8, [Padding(iconPadding) › Icon, Flexible(label)])`, the icon after the label with Icon Alignment end.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose::{self, MaterialSpec};
    use crate::layout::geom::{Alignment, Axis, Size};
    use crate::layout::prim::{FlexSpec, MainAxisSize, ParagraphBox, TextOverflow, TextWidthBasis};
    use crate::layout::text::ParagraphSpec;
    use crate::layout::tree::{BorderSide, Paint};
    use crate::model::TextOverflowMode;
    let p = &n.props;
    let b = p.button();
    // Button Disable Options › Preview in UI Builder: the disabled colours.
    let disabled = b.disable_options && b.disable_preview;
    let text = crate::render::resolve_text(cx.project, cx.rt, p.text());
    let mut span = crate::layout::style::span_in(cx, p, p.style(), text, crate::layout::style::LABEL_LARGE);
    span.font_weight = weight(p.bold(), b.font_weight).unwrap_or(if cx.project.theme.style(p.style()).bold { 600 } else { 400 });
    span.gradient = None;
    // Without a colour of its own, the theme style's (`textStyle` without `color:`).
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
        let icon = compose::padding(&mut cx.tree, crate::layout::wrap::edges(b.icon_padding), Some(icon));
        let label = compose::flexible(&mut cx.tree, 1, label);
        let children = if b.icon_trailing { [label, icon] } else { [icon, label] };
        let spec = FlexSpec { direction: Axis::Horizontal, main_axis_size: MainAxisSize::Min, spacing: 8.0, ..FlexSpec::default() };
        compose::flex(&mut cx.tree, spec, &children)
    };
    let align = compose::align_factors(&mut cx.tree, Alignment::CENTER, Some(1.0), Some(1.0), Some(child));
    // `resolvedPadding.add(EdgeInsets.fromLTRB(dx, dy, dx, dy))`, dx never negative.
    let d = cx.platform.density_adjustment();
    let padding = crate::layout::wrap::edges(p.padding).add(crate::layout::geom::Edges::ltrb(d.x.max(0.0), d.y, d.x.max(0.0), d.y));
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

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::Button).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["text"]["default"], serde_json::json!("Button"));
        assert_eq!(props["themeStyle"]["default"], serde_json::json!("Title Small"));
        assert_eq!(props["fillColor"]["default"], serde_json::json!("Primary"));
        assert_eq!(props["color"]["default"], serde_json::json!("#FFFFFF"));
        assert_eq!(props["buttonPadding"]["default"], serde_json::json!([16.0, 0.0, 16.0, 0.0]));
        assert_eq!(props["showLoadingIndicator"]["default"], serde_json::json!(true));
        assert_eq!(props["iconAlignment"]["choices"], serde_json::json!(["start", "end"]));
        assert_eq!(props["disableOptions"]["bindable"], serde_json::json!("disabled"));
        assert_eq!(props["hoverElevation"]["nullable"], serde_json::json!(true));
        assert_eq!(props["borderRadius"]["default"], serde_json::json!(8.0));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Button");
        let button = Node::new(Kind::Button).on_tap(crate::model::Action::NavigateBack);
        let id = button.id;
        p.pages[0].root.children.push(button);
        let set = serde_json::json!({ "text": "Pay", "themeStyle": "Body Large", "color": "Primary Text", "fontSize": 16, "fontWeight": 700, "italic": true,
            "icon": "star", "iconSize": 18, "iconColor": "#112233", "iconAlignment": "end", "iconPadding": [4, 0, 0, 0],
            "fillColor": "Secondary", "elevation": 2, "borderColor": "Primary", "borderWidth": 1.5, "borderRadius": { "topLeft": 4, "topRight": 4, "bottomLeft": 0, "bottomRight": 0 },
            "buttonPadding": [24, 8, 24, 8], "padding": [24, 8, 24, 8], "showLoadingIndicator": false, "disableOptions": true, "disabledColor": "Alternate",
            "hoverStyle": true, "hoverColor": "#445566", "hoverBorderColor": "Primary", "hoverElevation": 4 });
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.padding, n.props.button().icon_trailing, n.props.button().hover_elevation), ([24.0, 8.0, 24.0, 8.0], true, Some(4.0)));
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = "SizedBox(height: 40.0, child: ElevatedButton.icon(\n              onPressed: () async {\n                context.safePop();\n              },\n              style: ElevatedButton.styleFrom(backgroundColor: context.appColors.secondary, foregroundColor: context.appColors.primaryText, disabledBackgroundColor: context.appColors.alternate, elevation: 2.0, padding: EdgeInsetsDirectional.fromSTEB(24.0, 8.0, 24.0, 8.0), shape: RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular(4.0), topRight: Radius.circular(4.0), bottomLeft: Radius.circular(0.0), bottomRight: Radius.circular(0.0)), side: BorderSide(color: context.appColors.primary, width: 1.5))).copyWith(\n                overlayColor: WidgetStatePropertyAll(Color(0xFF445566)),\n                side: WidgetStateProperty.resolveWith((states) => states.contains(WidgetState.hovered) ? BorderSide(color: context.appColors.primary, width: 1.0) : BorderSide(color: context.appColors.primary, width: 1.5)),\n                elevation: WidgetStateProperty.resolveWith((states) => states.contains(WidgetState.hovered) ? 4.0 : 2.0),\n              ),\n              icon: Padding(padding: EdgeInsetsDirectional.fromSTEB(4.0, 0.0, 0.0, 0.0), child: Icon(Icons.star, color: Color(0xFF112233), size: 18.0)),\n              iconAlignment: IconAlignment.end,\n              label: Text('Pay', style: context.appTextStyles.bodyLarge.override(color: context.appColors.primaryText, fontWeight: FontWeight.w700, fontSize: 16.0, fontStyle: FontStyle.italic)),\n            )),";
        assert!(code.contains(expected), "{code}");
        // The agent reads back what it wrote.
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!(view["props"]["iconAlignment"], serde_json::json!("end"));
        assert_eq!(view["props"]["buttonPadding"], serde_json::json!([24.0, 8.0, 24.0, 8.0]));
        assert!(view["props"].get("padding").is_none(), "{view}");
        assert!(crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: serde_json::json!({ "iconAlignment": "left" }) }).is_err());
    }

    /// Bold (a theme widget style sets it) is the text's weight 600 while no weight is chosen; a chosen weight wins.
    #[test]
    fn bold_is_exported() {
        let mut p = Project::blank("Button");
        let mut bold = Node::new(Kind::Button);
        *bold.props.bold_mut() = true;
        let mut light = Node::new(Kind::Button);
        *light.props.bold_mut() = true;
        light.props.button_mut().font_weight = 300;
        p.pages[0].root.children.extend([bold, light]);
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("child: Text('Button', style: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF), fontWeight: FontWeight.w600)),"), "{code}");
        assert!(code.contains("child: Text('Button', style: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF), fontWeight: FontWeight.w300)),"), "{code}");
    }

    /// Text Overflow Replacement is the button text's overflow (the Text's `overflow`; FullButtonOptions' textOverflow
    /// in the Place Picker's button).
    #[test]
    fn text_overflow_is_exported() {
        let mut p = Project::blank("Button");
        let mut button = Node::new(Kind::Button);
        *button.props.text_overflow_mut() = Some(crate::model::TextOverflowMode::Ellipsis);
        p.pages[0].root.children.push(button);
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("child: Text('Button', style: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF)), overflow: TextOverflow.ellipsis),"), "{code}");
    }
}
