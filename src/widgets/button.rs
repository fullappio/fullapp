//! Button in the widget registry (PLAN_MIGRATION.md, phase 4, family 2): FlutterFlow's FFButtonWidget with its
//! FFButtonOptions, after the original's ButtonCodeGen. The text style props are Text's (crate::widgets::text), kept
//! in the same fields (the `button` group of `WidgetProps` holds Text's font settings too).
//!
//! What stays outside: "has no action" is a shared rule (crate::widgets::rules::missing_action, with IconButton)
//! checked by `project_issues` at its place; the focus border (FFFocusIndicator around the button, outside its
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
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &["spec.outer_padding"],
    description: "A button with a text and an optional icon (FlutterFlow's «button» and its «button_options»); its On Tap actions run on onPressed.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &SECTIONS,
    build: Some(build),
};

const ICON_ALIGNMENTS: &[&str] = &["start", "end"];

/// A colour of the button's own states (`disabledColor`…): no ⚙.
macro_rules! state_color {
    ($name:literal, $label:literal, $help:literal, $field:ident) => {
        PropSpec { name: $name, label: $label, ty: PropType::Color, optional: true, help: $help, binding: None, fields: &[concat!("button.", stringify!($field))],
            get: |p| color_value(&p.button().$field), set: |p, v| { p.button_mut().$field = color_from($name, v)?; Ok(()) } }
    };
}

static PROPS: [PropSpec; 35] = [
    TEXT,
    PropSpec { help: "a theme text style (Title Small on a new button)", ..THEME_STYLE },
    // The text's colour (textStyle), stored in `color` as Text's; the button's own colour is fillColor.
    PropSpec { help: "the text's colour (textStyle); the button's colour is fillColor", ..COLOR },
    FONT_SIZE,
    PropSpec { help: "100 to 900; 400 keeps the theme style's weight (or bold's)", ..FONT_WEIGHT },
    PropSpec { help: "the same as fontWeight 600 while fontWeight keeps the theme style's (a theme widget style sets it)", ..BOLD },
    FONT_FAMILY,
    ITALIC,
    UNDERLINE,
    LINE_THROUGH,
    LETTER_SPACING,
    LINE_HEIGHT,
    SHADOWS,
    PropSpec { help: "the button's text («button_options»' textOverflow)", ..OVERFLOW },
    PropSpec { name: "icon", label: "Icon", ty: PropType::Text, optional: false, help: "a Material icon name, \"fa:<name>\" for Font Awesome, or empty for no icon", binding: Some("icon"), fields: &["icon"],
        get: |p| json!(p.icon()), set: |p, v| { *p.icon_mut() = from("icon", v)?; Ok(()) } },
    PropSpec { name: "iconSize", label: "Icon Size", ty: PropType::Number, optional: false, help: "", binding: Some("icon_size"), fields: &["icon_size"],
        get: |p| json!(p.icon_size()), set: |p, v| { *p.icon_size_mut() = from("iconSize", v)?; Ok(()) } },
    PropSpec { name: "iconColor", label: "Icon Color", ty: PropType::Color, optional: true, help: "null keeps the text's colour", binding: Some("icon_color"), fields: &["button.icon_color"],
        get: |p| color_value(&p.button().icon_color), set: |p, v| { p.button_mut().icon_color = color_from("iconColor", v)?; Ok(()) } },
    PropSpec { name: "iconAlignment", label: "Icon Position", ty: PropType::Choice(ICON_ALIGNMENTS), optional: false, help: "the icon before the text (start, Leading) or after it (end, Trailing)", binding: None, fields: &["button.icon_trailing"],
        get: |p| json!(ICON_ALIGNMENTS[usize::from(p.button().icon_trailing)]),
        set: |p, v| {
            let s: String = from("iconAlignment", v)?;
            p.button_mut().icon_trailing = match s.as_str() { "start" => false, "end" => true, _ => return Err(format!("\"iconAlignment\" is one of {}", ICON_ALIGNMENTS.join(", "))) };
            Ok(())
        } },
    PropSpec { name: "iconPadding", label: "Icon Padding", ty: PropType::Object, optional: false, help: "around the icon: [start, top, end, bottom]", binding: None, fields: &["button.icon_padding"],
        get: |p| json!(p.button().icon_padding), set: |p, v| { p.button_mut().icon_padding = from("iconPadding", v)?; Ok(()) } },
    // Not `color`: the stored `color` is the text's.
    PropSpec { name: "fillColor", label: "Fill Color", ty: PropType::Color, optional: true, help: "the button's colour («button_options»' color)", binding: Some("fill"), fields: &["fill"],
        get: |p| color_value(p.fill()), set: |p, v| { *p.fill_mut() = color_from("fillColor", v)?; Ok(()) } },
    PropSpec { name: "elevation", label: "Elevation", ty: PropType::Number, optional: false, help: "", binding: Some("elevation"), fields: &["elevation"],
        get: |p| json!(p.elevation()), set: |p, v| { *p.elevation_mut() = from("elevation", v)?; Ok(()) } },
    PropSpec { name: "borderColor", label: "Border Color", ty: PropType::Color, optional: true, help: "the borderSide's colour", binding: Some("border_color"), fields: &["border_color"],
        get: |p| color_value(p.border_color()), set: |p, v| { *p.border_color_mut() = color_from("borderColor", v)?; Ok(()) } },
    PropSpec { name: "borderWidth", label: "Border Width", ty: PropType::Number, optional: false, help: "the borderSide's width; 0 for no border", binding: Some("border_width"), fields: &["border_width"],
        get: |p| json!(p.border_width()), set: |p, v| { *p.border_width_mut() = from("borderWidth", v)?; Ok(()) } },
    BORDER_RADIUS,
    // Not `padding`: on other widgets the stored `padding` is the space around them. A Button's stored `padding` is
    // this one, inside the button; the padding around it is spec "outer_padding".
    PropSpec { name: "buttonPadding", label: "Button Padding", ty: PropType::Object, optional: false, help: "«button_options»' padding, around the text inside the button: [start, top, end, bottom]", binding: None, fields: &["padding"],
        get: |p| json!(p.padding), set: |p, v| { p.padding = from("buttonPadding", v)?; Ok(()) } },
    PropSpec { name: "showLoadingIndicator", label: "Show Loading Indicator", ty: PropType::Bool, optional: false, help: "a spinner while the actions run", binding: Some("show_loading"), fields: &["button.show_loading"],
        get: |p| json!(p.button().show_loading), set: |p, v| { p.button_mut().show_loading = from("showLoadingIndicator", v)?; Ok(()) } },
    // Not `disabled`: the switch only turns the options on; the button is disabled while their condition holds.
    PropSpec { name: "disableOptions", label: "Button Disable Options", ty: PropType::Bool, optional: false, help: "the button is disabled (no onPressed, its disabled colours) while the condition bound to \"disabled\" holds", binding: Some("disabled"), fields: &["button.disable_options"],
        get: |p| json!(p.button().disable_options), set: |p, v| { p.button_mut().disable_options = from("disableOptions", v)?; Ok(()) } },
    state_color!("disabledColor", "Disabled Color", "with disableOptions", disabled_color),
    state_color!("disabledTextColor", "Text/Icon Color", "with disableOptions: the text's and icon's", disabled_text_color),
    PropSpec { name: "disablePreview", label: "Preview in UI Builder", ty: PropType::Bool, optional: false, help: "the canvas shows the button disabled (not exported)", binding: None, fields: &["button.disable_preview"],
        get: |p| json!(p.button().disable_preview), set: |p, v| { p.button_mut().disable_preview = from("disablePreview", v)?; Ok(()) } },
    PropSpec { name: "hoverStyle", label: "Button Hover Style", ty: PropType::Bool, optional: false, help: "use the hover colours and elevation under the pointer", binding: None, fields: &["button.hover_style"],
        get: |p| json!(p.button().hover_style), set: |p, v| { p.button_mut().hover_style = from("hoverStyle", v)?; Ok(()) } },
    state_color!("hoverColor", "Fill Color", "with hoverStyle", hover_color),
    state_color!("hoverBorderColor", "Border Color", "with hoverStyle: the hoverBorderSide's colour (1 wide)", hover_border_color),
    state_color!("hoverTextColor", "Text/Icon Color", "with hoverStyle: the text's and icon's", hover_text_color),
    PropSpec { name: "hoverElevation", label: "Elevation", ty: PropType::Number, optional: true, help: "with hoverStyle", binding: None, fields: &["button.hover_elevation"],
        get: |p| json!(p.button().hover_elevation), set: |p, v| { p.button_mut().hover_elevation = from("hoverElevation", v)?; Ok(()) } },
];

/// The "Button Text" section (right/strips/button): Text ⚙ 文A, the theme style, Font Family and Font Weight
/// dropdowns, Styling, Font Size | Text Color and Line Height | Letter Spacing with ⚙, Shadows, Text Overflow
/// Replacement. Its Font Family and Font Weight show the theme's until set, as Text's don't.
static PANEL: [Row; 8] = [
    Row::Editor(Editor::Custom(text_field)),
    Row::Editor(Editor::Custom(theme_style)),
    Row::Labeled("Font Family", "", Editor::Custom(font_family)),
    Row::Columns([Cell::new("Font Weight", Editor::Custom(font_weight)), Cell::new("Styling", Editor::Styling)]),
    Row::Columns([
        Cell::bound("Font Size", "font_size", VarType::Double, Editor::Number("fontSize", "font-size")),
        Cell::bound("Text Color", "color", VarType::Color, Editor::Color("color", "bt", "Primary Background")),
    ]),
    Row::Columns([
        Cell::bound("Line Height", "line_height", VarType::Double, Editor::Number("lineHeight", "line-height")),
        Cell::bound("Letter Spacing", "letter_spacing", VarType::Double, Editor::Number("letterSpacing", "letter-spacing")),
    ]),
    Row::Editor(Editor::Custom(shadows)),
    Row::Labeled("Text Overflow Replacement", "", Editor::Overflow),
];

/// Button Default Style (Width | Height with ⚙, PX | % and ∞; Fill Color | Elevation and Border Color | Border Width
/// with ⚙; the corner editor; Button Padding; Show Loading Indicator ⚙), the Disable Options and Hover Style
/// switches (each shown when the search finds it), their rows (whatever the search), then Icon Properties with
/// the icon's ⚙ beside its title (right/strips/button).
static SECTIONS: [Section; 6] = [
    Section::Titled("Button Default Style", "width height fill elevation border radius padding loading", &[
        Row::Editor(Editor::Size),
        Row::Columns([
            Cell::bound("Fill Color", "fill", VarType::Color, Editor::Color("fillColor", "bf", "Primary")),
            Cell::bound("Elevation", "elevation", VarType::Double, Editor::Number("elevation", "button-elevation")),
        ]),
        Row::Columns([
            Cell::bound("Border Color", "border_color", VarType::Color, Editor::Color("borderColor", "bb", "")),
            Cell::bound("Border Width", "border_width", VarType::Double, Editor::Number("borderWidth", "button-border-width")),
        ]),
        Row::Editor(Editor::Radius("button-radius")),
        Row::Editor(Editor::Custom(button_padding)),
        Row::BoundSwitch("Show Loading Indicator", "show_loading", VarType::Boolean, "showLoadingIndicator"),
    ]),
    Section::Untitled("Button Disable Options", &[Row::Editor(Editor::Custom(disable_head))]),
    Section::Untitled("Button Hover Style", &[Row::Editor(Editor::Custom(hover_head))]),
    Section::Always(&[
        Row::When(|p| p.button().disable_options, &[
            Row::Editor(Editor::Custom(disabled_condition)),
            Row::Columns([
                Cell::property("Disabled Color", Editor::Color("disabledColor", "bdc", "")),
                Cell::property("Text/Icon Color", Editor::Color("disabledTextColor", "bdt", "")),
            ]),
        ]),
        Row::When(|p| p.button().hover_style, &[
            Row::Columns([
                Cell::property("Fill Color", Editor::Color("hoverColor", "bhc", "")),
                Cell::property("Border Color", Editor::Color("hoverBorderColor", "bhb", "")),
            ]),
            Row::Columns([
                Cell::property("Text/Icon Color", Editor::Color("hoverTextColor", "bht", "")),
                Cell::new("Elevation", Editor::OptionalBox("hoverElevation", "bhe")),
            ]),
        ]),
    ]),
    Section::Titled("Icon Properties", "icon size color position padding", &[
        Row::Labeled("Icon", "", Editor::Custom(icon)),
        Row::Columns([
            Cell::bound("Icon Size", "icon_size", VarType::Double, Editor::Number("iconSize", "button-icon-size")),
            Cell::bound("Icon Color", "icon_color", VarType::Color, Editor::Color("iconColor", "bic", "")),
        ]),
        Row::Labeled("Icon Position", "", Editor::Choice("iconAlignment", &[("Leading", "start"), ("Trailing", "end")])),
        Row::Editor(Editor::Custom(icon_padding)),
    ]),
    // The ⚙ beside "Icon Properties", drawn after the section (and while it is folded).
    Section::Untitled("Icon Properties", &[Row::Editor(Editor::Custom(icon_binding))]),
];

/// "Text ⚙ … 文A" and its field.
fn text_field(ui: &mut Ui, ctx: &mut PanelCtx) {
    crate::right::text_with_translate(ui, ctx.id, "text", ctx.bindings, ctx.choices, ctx.props.text_mut());
}

fn theme_style(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (style, theme, id) = (ctx.props.style_mut(), ctx.theme, ctx.id);
    crate::bindings::row(ui, "Theme Text Style", ctx.kind, id, ctx.bindings, ctx.choices, |ui| crate::right::style_combo(ui, ("bs", id), style, theme));
}

/// Empty while unset, "Theme font" to unset it.
fn font_family(ui: &mut Ui, ctx: &mut PanelCtx) {
    let b = ctx.props.button_mut();
    let family = if b.font_family.is_empty() { String::new() } else { b.font_family.clone() };
    crate::right::dropdown(ui, &family, |ui| {
        if ui.selectable_label(b.font_family.is_empty(), "Theme font").clicked() { b.font_family.clear(); ui.close(); }
        for name in crate::left::FONTS { if ui.selectable_label(b.font_family == *name, *name).clicked() { b.font_family = name.to_string(); ui.close(); } }
    });
}

/// The weight: 600 while Bold is on (a theme widget style sets it) and no weight is chosen (0 or 400), else the
/// theme style's while unset (0), else the one chosen. Choosing a weight turns Bold off.
fn font_weight(ui: &mut Ui, ctx: &mut PanelCtx) {
    let style_def = ctx.theme.styles.iter().find(|s| s.name == *ctx.props.style());
    let theme_weight = if style_def.is_some_and(|s| s.bold) { 600 } else { 400 };
    let p = &mut *ctx.props;
    let shown = match p.button().font_weight { 0 if !p.bold() => theme_weight, w => weight(p.bold(), w).unwrap_or(w) };
    let mut chosen = shown;
    crate::right::dropdown(ui, &crate::right::font_weight_label(shown), |ui| {
        for w in [100u16, 200, 300, 400, 500, 600, 700, 800, 900] { if ui.selectable_value(&mut chosen, w, crate::right::font_weight_label(w)).clicked() { ui.close(); } }
    });
    if chosen != shown {
        p.button_mut().font_weight = chosen;
        *p.bold_mut() = false;
    }
}

/// The weight written: the one chosen (not 0 or 400, the theme style's), else 600 for Bold.
fn weight(bold: bool, font_weight: u16) -> Option<u16> {
    match font_weight {
        0 | 400 => bold.then_some(600),
        w => Some(w),
    }
}

/// "Shadows" in bold, x / y / blur each, and "Add Shadow".
fn shadows(ui: &mut Ui, ctx: &mut PanelCtx) {
    let b = ctx.props.button_mut();
    ui.add_space(4.0);
    ui.label(RichText::new("Shadows").font(FontId::new(13.0, crate::render::bold_family())).color(TEXT_COLOR));
    let mut remove = None;
    for (i, shadow) in b.text_shadows.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            ui.label(RichText::new("x").color(MUTED).size(11.0));
            ui.add(egui::DragValue::new(&mut shadow[0]).range(-50.0..=50.0));
            ui.label(RichText::new("y").color(MUTED).size(11.0));
            ui.add(egui::DragValue::new(&mut shadow[1]).range(-50.0..=50.0));
            ui.label(RichText::new("blur").color(MUTED).size(11.0));
            ui.add(egui::DragValue::new(&mut shadow[2]).range(0.0..=100.0));
            if ui.small_button("×").clicked() { remove = Some(i); }
        });
    }
    if let Some(i) = remove { b.text_shadows.remove(i); }
    if crate::settings_ui::outlined(ui, Some('\u{e13d}'), "Add Shadow", 30.0).clicked() { b.text_shadows.push([2.0, 2.0, 4.0]); }
}

fn button_padding(ui: &mut Ui, ctx: &mut PanelCtx) {
    crate::right::padding_editor_labeled(ui, Some("Button\nPadding"), &mut ctx.props.padding, ctx.spacing_tokens);
}

/// A bold title and its switch on the right, then a line.
fn switch_head(ui: &mut Ui, title: &str, value: &mut bool) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).font(FontId::new(13.5, crate::render::bold_family())).color(TEXT_COLOR));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { crate::right::toggle(ui, value); });
    });
    ui.separator();
}

fn disable_head(ui: &mut Ui, ctx: &mut PanelCtx) {
    switch_head(ui, "Button Disable Options", &mut ctx.props.button_mut().disable_options);
}

fn hover_head(ui: &mut Ui, ctx: &mut PanelCtx) {
    switch_head(ui, "Button Hover Style", &mut ctx.props.button_mut().hover_style);
}

/// The condition that disables the button (the "disabled" binding), then Preview in UI Builder.
fn disabled_condition(ui: &mut Ui, ctx: &mut PanelCtx) {
    crate::bindings::condition_box(ui, ctx.id, "disabled", ctx.bindings, ctx.choices);
    ui.checkbox(&mut ctx.props.button_mut().disable_preview, RichText::new("Preview in UI Builder").color(MUTED).size(12.5));
}

/// "Add" while there is no icon, else the picker with its clear button.
fn icon(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (p, id, custom_icons) = (&mut *ctx.props, ctx.id, ctx.custom_icons);
    ui.horizontal(|ui| {
        if p.icon().is_empty() {
            if crate::settings_ui::outlined(ui, Some('\u{e13d}'), "Add", 30.0).clicked() { *p.icon_mut() = "add".into(); }
        } else {
            crate::icon_picker::button_clearable(ui, ("button-icon", id), p.icon_mut(), custom_icons);
        }
    });
}

fn icon_padding(ui: &mut Ui, ctx: &mut PanelCtx) {
    crate::right::padding_editor_labeled(ui, Some("Icon\nPadding"), &mut ctx.props.button_mut().icon_padding, ctx.spacing_tokens);
}

/// The icon's ⚙ beside the "Icon Properties" title just drawn (right::section keeps where its title ends).
fn icon_binding(ui: &mut Ui, ctx: &mut PanelCtx) {
    if let Some((r, w)) = ui.data(|d| d.get_temp::<(egui::Rect, f32)>(egui::Id::new("section_head"))) {
        let at = egui::Rect::from_min_size(egui::pos2(r.left() + w + 2.0, r.top() + 2.5), vec2(23.0, 21.0));
        crate::bindings::variable_button_at(ui, at, "Icon", ctx.id, "icon", VarType::String, ctx.bindings, ctx.choices);
    }
}

/// FFButtonWidget for a call written at `ind` (ButtonCodeGen): onPressed with the On Tap actions (none while Disable
/// Options' condition holds), the text, the icon, the loading indicator, then FFButtonOptions.
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    if g.standard() { return standard_code(g, n, ind); }
    let p = &n.props;
    let b = p.button();
    let acts: Vec<crate::model::Action> = n.flows.iter().filter(|f| f.trigger == Trigger::OnTap).flat_map(|f| f.actions.clone()).collect();
    // Button Disable Options: no onPressed while the condition holds.
    let condition = if b.disable_options { crate::bindings::dart_value(g.project, p, "disabled") } else { None };
    let on_pressed = g.block(ind + 1, |g, at| {
        match &condition {
            Some(c) => g.line(at, &format!("onPressed: ({c}) ? null : () async {{")),
            None => g.line(at, "onPressed: () async {"),
        }
        g.actions(at + 1, &acts);
        g.line(at, "},");
    });
    let mut c = Call::new(g.names.button)
        .arg_block(on_pressed)
        .arg("text", g.bound_text(p, "text", p.text()))
        .arg_if(!p.icon().is_empty(), "icon", || format!("Icon({}, size: {:.1})", g.icon_code(p), g.number(p, "icon_size", p.icon_size())));
    match crate::bindings::dart_value(g.project, p, "show_loading") {
        Some(v) => c = c.arg("showLoadingIndicator", v),
        None if !b.show_loading => c = c.arg("showLoadingIndicator", "false"),
        None => {}
    }
    c.arg_call("options", options(g, n))
}

/// The button in the standard style (PLAN_CODE_PROPRE.md, lot 4e): the `ElevatedButton` that FullButton/FFButtonWidget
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

/// The button's `ButtonStyle`: what FullButton/FFButtonWidget gave `ElevatedButton.styleFrom` (then `.copyWith` for the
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
        .arg_if(b.disable_options && b.disabled_color != ColorRef::None, "disabledBackgroundColor", || color(g.names, &b.disabled_color))
        .arg_if(b.disable_options && b.disabled_text_color != ColorRef::None, "disabledForegroundColor", || color(g.names, &b.disabled_text_color))
        .arg("elevation", elevation.clone())
        .arg("padding", edge(&p.padding))
        .arg("shape", shape);
    if !b.hover_style { return style; }
    let hovered = |on: String, off: String| format!("WidgetStateProperty.resolveWith((states) => states.contains(WidgetState.hovered) ? {on} : {off})");
    let hover = Call::new(&format!("{}.copyWith", style.flat()))
        .arg_if(b.hover_color != ColorRef::None, "overlayColor", || format!("WidgetStatePropertyAll({})", color(g.names, &b.hover_color)))
        .arg_if(b.hover_border_color != ColorRef::None, "side", || hovered(format!("BorderSide(color: {}, width: 1.0)", color(g.names, &b.hover_border_color)), side.clone().unwrap_or_else(|| "null".into())));
    let hover = match b.hover_elevation { Some(e) => hover.arg("elevation", hovered(format!("{e:.1}"), elevation)), None => hover };
    let hover = hover.arg_if(b.hover_text_color != ColorRef::None, "foregroundColor", || hovered(color(g.names, &b.hover_text_color), text_color.to_string()));
    if hover.args.is_empty() { style } else { hover }
}

/// FFButtonOptions: the icon's colour, padding and side, the disabled and hover states, the size, the padding, the
/// colour, the text style, the elevation, the border and the corners.
fn options(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let b = p.button();
    let mut o = Call::new(g.names.button_options)
        .arg_if(b.icon_color != ColorRef::None || p.bindings.contains_key("icon_color"), "iconColor", || g.bound_color(p, "icon_color", &b.icon_color))
        // round20/code/Button.dart: iconPadding is always written (0 / 0 / 0 / 0 on a new button).
        .arg("iconPadding", edge(&b.icon_padding))
        .arg_if(b.icon_trailing, "iconAlignment", || "IconAlignment.end".into())
        .arg_if(b.disable_options && b.disabled_color != ColorRef::None, "disabledColor", || color(g.names, &b.disabled_color))
        .arg_if(b.disable_options && b.disabled_text_color != ColorRef::None, "disabledTextColor", || color(g.names, &b.disabled_text_color))
        .arg_if(b.hover_style && b.hover_color != ColorRef::None, "hoverColor", || color(g.names, &b.hover_color))
        .arg_if(b.hover_style && b.hover_text_color != ColorRef::None, "hoverTextColor", || color(g.names, &b.hover_text_color))
        .arg_if(b.hover_style && b.hover_border_color != ColorRef::None, "hoverBorderSide", || format!("BorderSide(color: {}, width: 1.0)", color(g.names, &b.hover_border_color)));
    if let Some(e) = b.hover_elevation.filter(|_| b.hover_style) {
        o = o.arg("hoverElevation", format!("{e:.1}"));
    }
    if let Some(w) = g.dimension(p, "width", p.width_mode, p.width) {
        o = o.arg("width", w);
    }
    o.arg("height", format!("{:.1}", g.number(p, "height", p.height)))
        .arg("padding", edge(&p.padding))
        .arg("color", g.bound_color(p, "fill", p.fill()))
        .arg("textStyle", text_style(g, n))
        .arg_if(p.text_overflow().is_some(), "textOverflow", || p.text_overflow().map(|m| m.dart()).unwrap_or_default().into())
        .arg("elevation", format!("{:.1}", g.number(p, "elevation", p.elevation())))
        .arg_if(p.border_width() > 0.0 || p.bindings.contains_key("border_width"), "borderSide", || {
            format!("BorderSide(color: {}, width: {:.1})", g.bound_color(p, "border_color", p.border_color()), g.number(p, "border_width", p.border_width()))
        })
        .arg("borderRadius", g.radius_code(p))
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
    if b.letter_spacing != 0.0 || p.bindings.contains_key("letter_spacing") { extra.push_str(&format!(", letterSpacing: {:.1}", g.number(p, "letter_spacing", b.letter_spacing))); }
    if b.line_height > 0.0 || p.bindings.contains_key("line_height") { extra.push_str(&format!(", lineHeight: {:.2}", g.number(p, "line_height", b.line_height))); }
    if !b.text_shadows.is_empty() {
        let shadows: Vec<String> = b.text_shadows.iter().map(|s| format!("Shadow(color: Color(0x40000000), offset: Offset({:.1}, {:.1}), blurRadius: {:.1})", s[0], s[1], s[2])).collect();
        extra.push_str(&format!(", shadows: [{}]", shadows.join(", ")));
    }
    format!("{}.override(color: {}{extra})", style(g.names, p.style()), g.bound_color(p, "color", p.color()))
}

/// FFButtonWidget's `build` (widgets/support.rs, `_FFButtonWidgetState`) at rest: `SizedBox(width: options.width, height:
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
    let names = crate::codegen::Names::of(cx.project);
    cx.tree.node_mut(sized).origin.flutter = if names.is_standard() { "SizedBox" } else { names.button };
    sized
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::FLUTTERFLOW, Kind::Button).unwrap();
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
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        let expected = "FFButtonWidget(\n              onPressed: () async {\n                context.safePop();\n              },\n              text: 'Pay',\n              icon: Icon(Icons.star, size: 18.0),\n              showLoadingIndicator: false,\n              options: FFButtonOptions(\n                iconColor: Color(0xFF112233),\n                iconPadding: EdgeInsetsDirectional.fromSTEB(4.0, 0.0, 0.0, 0.0),\n                iconAlignment: IconAlignment.end,\n                disabledColor: FlutterFlowTheme.of(context).alternate,\n                hoverColor: Color(0xFF445566),\n                hoverBorderSide: BorderSide(color: FlutterFlowTheme.of(context).primary, width: 1.0),\n                hoverElevation: 4.0,\n                height: 40.0,\n                padding: EdgeInsetsDirectional.fromSTEB(24.0, 8.0, 24.0, 8.0),\n                color: FlutterFlowTheme.of(context).secondary,\n                textStyle: FlutterFlowTheme.of(context).bodyLarge.override(color: FlutterFlowTheme.of(context).primaryText, fontWeight: FontWeight.w700, fontSize: 16.0, fontStyle: FontStyle.italic),\n                elevation: 2.0,\n                borderSide: BorderSide(color: FlutterFlowTheme.of(context).primary, width: 1.5),\n                borderRadius: BorderRadius.only(topLeft: Radius.circular(4.0), topRight: Radius.circular(4.0), bottomLeft: Radius.circular(0.0), bottomRight: Radius.circular(0.0)),\n              ),\n            ),";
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
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF), fontWeight: FontWeight.w600),"), "{code}");
        assert!(code.contains("textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF), fontWeight: FontWeight.w300),"), "{code}");
    }

    /// Text Overflow Replacement is the button text's overflow (FFButtonOptions' textOverflow, which the helper's
    /// Text takes).
    #[test]
    fn text_overflow_is_exported() {
        let mut p = Project::blank("Button");
        let mut button = Node::new(Kind::Button);
        *button.props.text_overflow_mut() = Some(crate::model::TextOverflowMode::Ellipsis);
        p.pages[0].root.children.push(button);
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("override(color: Color(0xFFFFFFFF)),\n                textOverflow: TextOverflow.ellipsis,\n"), "{code}");
        let helper = crate::codegen::all_files(&p).into_iter().find(|f| f.path.ends_with("flutter_flow_widgets.dart")).unwrap().text;
        assert!(helper.contains("final TextOverflow? textOverflow;") && helper.contains("overflow: options.textOverflow"), "{helper}");
    }
}
