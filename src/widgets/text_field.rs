//! TextField in the widget registry (PLAN_MIGRATION.md, phase 4, family 3): a TextFormField whose text the page keeps
//! in `_ffValues` (its focus node in `_ffFocus`, crate::variable_sources::widget_fields), with its initial value, text
//! style (the text props of crate::widgets::text), label, hint and their custom styles (spec rows, `ROWS`), the
//! InputDecoration rows, a prefix icon and the password field with its eye icon. On Change and On Submit run their
//! actions in onChanged / onFieldSubmitted (On Focus Change is the Focus around it, `Gen::widget_callbacks`).
//!
//! Its Additional Properties (keyboard type, max length, min / max lines, mask, filter, clear icon…) are fields of
//! `inspector.widget_fields`, not props: `ADVANCED` lists them, `inspector::apply_advanced` adds them to the code
//! (`special_argument`, `insert_advanced`); Min / Max Lines are drawn in the untitled group before the panel (`LEAD`).
//!
//! Initial Value's ⚙ is bound to "value"; a fixed width (in pixels or %) is a SizedBox around the field, a width from
//! a variable the one `Gen::node_inner` writes.

use super::panel::{Cell, Editor, PanelCtx, Row, Section};
use super::text::{BOLD, COLOR, FONT_FAMILY, FONT_FAMILY_ROW, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, LINE_THROUGH, OVERFLOW, OVERFLOW_ROW, SHADOWS, SIZE_COLOR_ROW,
    SPACING_ROW, TEXT_ALIGN, THEME_STYLE, THEME_STYLE_ROW, UNDERLINE, WEIGHT_STYLING_ROW};
use super::{choice_from, choice_value, color_from, color_value, from, spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::app::MUTED;
use crate::codegen::{dart_str, edge, focus_border_props, icon, style, Gen};
use crate::dart::Call;
use crate::model::{ColorRef, Kind, Node, WidgetProps, SizeMode, TextAlignment, Trigger, VarType};
use crate::right::{color_chip, dropdown, number_box, optional_box, padding_editor_labeled, size_mode, spec_ui, switch_line};
use crate::widget_specs::{h, r, F, R};
use egui::{RichText, Ui};
use serde_json::{json, Value};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::TextField,
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: ROWS,
    title: None,
    packages: &[],
    stored: &[],
    description: "A text input (TextFormField) whose text the page keeps; On Change and On Submit run their actions. Keyboard type, max length, min / max lines, mask, filter and the other Additional Properties are fields of the widget's inspector (`widget_fields`), not props.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &SECTIONS,
    build: Some(build),
};

/// The custom label, hint and error styles (right/textfield), drawn by right::spec_ui in ranges: 0..4 in Label
/// Properties, 4..8 in Hint Properties, 8..12 at the end of Input Decoration Properties.
pub(crate) static ROWS: &[R] = &[
    r("Custom Label Style", "label.custom", F::Switch(false)),
    r("Theme Text Style", "label.style", F::Style("Label Medium")).when("label.custom"),
    h("Font Size", "label.size", F::Opt).when("label.custom"), h("Text Color", "label.color", F::Color("")).when("label.custom"),
    r("Custom Hint Style", "hint.custom", F::Switch(false)),
    r("Theme Text Style", "hint.style", F::Style("Label Medium")).when("hint.custom"),
    h("Font Size", "hint.size", F::Opt).when("hint.custom"), h("Text Color", "hint.color", F::Color("")).when("hint.custom"),
    r("Custom Error Style", "error.custom", F::Switch(false)),
    r("Theme Text Style", "error.style", F::Style("Body Small")).when("error.custom"),
    h("Font Size", "error.size", F::Opt).when("error.custom"), h("Text Color", "error.color", F::Color("Error")).when("error.custom"),
];

/// Input Border Type as the panel keeps it (its label; empty is Outline) and its name for the agent.
const BORDER_TYPES: &[(&str, &str)] = &[("Outline", "outline"), ("Underline", "underline"), ("None", "none")];

macro_rules! color_prop {
    ($name:literal, $label:literal, $binding:literal, $help:literal, $top:ident / $top_mut:ident) => {
        PropSpec { name: $name, label: $label, ty: PropType::Color, optional: true, help: $help, binding: Some($binding), fields: &[stringify!($top)],
            get: |p| color_value(p.$top()), set: |p, v| { *p.$top_mut() = color_from($name, v)?; Ok(()) } }
    };
    ($name:literal, $label:literal, $binding:literal, $help:literal, $top:ident / $top_mut:ident . $sub:ident) => {
        PropSpec { name: $name, label: $label, ty: PropType::Color, optional: true, help: $help, binding: Some($binding),
            fields: &[concat!(stringify!($top), ".", stringify!($sub))],
            get: |p| color_value(&p.$top().$sub), set: |p, v| { p.$top_mut().$sub = color_from($name, v)?; Ok(()) } }
    };
}

macro_rules! bool_prop {
    ($name:literal, $label:literal, $help:literal, $top:ident / $top_mut:ident) => {
        PropSpec { name: $name, label: $label, ty: PropType::Bool, optional: false, help: $help, binding: None, fields: &[stringify!($top)],
            get: |p| json!(p.$top()), set: |p, v| { *p.$top_mut() = from($name, v)?; Ok(()) } }
    };
    ($name:literal, $label:literal, $help:literal, $top:ident / $top_mut:ident . $sub:ident) => {
        PropSpec { name: $name, label: $label, ty: PropType::Bool, optional: false, help: $help, binding: None,
            fields: &[concat!(stringify!($top), ".", stringify!($sub))],
            get: |p| json!(p.$top().$sub), set: |p, v| { p.$top_mut().$sub = from($name, v)?; Ok(()) } }
    };
}

static PROPS: [PropSpec; 45] = [
    // Not `value`: the stored `value` is another field (a number), which its ⚙ is bound to.
    PropSpec { name: "initialValue", label: "Initial Value", ty: PropType::Text, optional: false,
        help: "Flutter's initialValue: the text at the start, until the person types (the page keeps it); its ⚙ is binding \"value\"",
        binding: Some("value"), fields: &["text_field.initial_value"],
        get: |p| json!(p.text_field().initial_value), set: |p, v| { p.text_field_mut().initial_value = from("initialValue", v)?; Ok(()) } },
    PropSpec { help: "a theme text style; empty for Body Medium", ..THEME_STYLE },
    FONT_FAMILY,
    FONT_WEIGHT,
    BOLD,
    FONT_SIZE,
    COLOR,
    LINE_HEIGHT,
    LETTER_SPACING,
    ITALIC,
    UNDERLINE,
    LINE_THROUGH,
    TEXT_ALIGN,
    PropSpec { help: "shown in the panel, not exported", ..OVERFLOW },
    SHADOWS,
    // Not `label`: the stored `label` is the field it is kept in, under the name Flutter's InputDecoration gives it.
    PropSpec { name: "labelText", label: "Label Text", ty: PropType::Text, optional: false, help: "InputDecoration's labelText (binding \"label\": no ⚙ in the panel)", binding: Some("label"),
        fields: &["label"], get: |p| json!(p.label()), set: |p, v| { *p.label_mut() = from("labelText", v)?; Ok(()) } },
    bool_prop!("alignLabelWithHint", "Align Label With Hint", "", text_field/text_field_mut.align_label_with_hint),
    spec_prop!("customLabelStyle", "Custom Label Style", PropType::Bool, SpecValue::Bool, "label.custom", None, "labelStyle from the three props below while on; null: off (Label Medium)"),
    spec_prop!("labelThemeStyle", "Theme Text Style", PropType::Text, SpecValue::Text, "label.style", None, "with customLabelStyle: a theme text style; null: Label Medium"),
    spec_prop!("labelFontSize", "Font Size", PropType::Number, SpecValue::Number, "label.size", Some("label.size"), "with customLabelStyle; null or \"\": the style's"),
    spec_prop!("labelColor", "Text Color", PropType::Color, SpecValue::Color, "label.color", Some("label.color"), "with customLabelStyle; null or \"\": the style's"),
    // Not `hint`: the stored `hint` is the field it is kept in.
    PropSpec { name: "hintText", label: "Hint Text", ty: PropType::Text, optional: false, help: "InputDecoration's hintText, shown while empty; \"\" for none", binding: Some("hint"),
        fields: &["hint"], get: |p| json!(p.hint()), set: |p, v| { *p.hint_mut() = from("hintText", v)?; Ok(()) } },
    spec_prop!("customHintStyle", "Custom Hint Style", PropType::Bool, SpecValue::Bool, "hint.custom", None, "hintStyle from the three props below while on; null: off"),
    spec_prop!("hintThemeStyle", "Theme Text Style", PropType::Text, SpecValue::Text, "hint.style", None, "with customHintStyle: a theme text style; null: Label Medium"),
    spec_prop!("hintFontSize", "Font Size", PropType::Number, SpecValue::Number, "hint.size", Some("hint.size"), "with customHintStyle; null or \"\": the style's"),
    spec_prop!("hintColor", "Text Color", PropType::Color, SpecValue::Color, "hint.color", Some("hint.color"), "with customHintStyle; null or \"\": the style's"),
    spec_prop!("customErrorStyle", "Custom Error Style", PropType::Bool, SpecValue::Bool, "error.custom", None, "errorStyle from the three props below while on; null: off"),
    spec_prop!("errorThemeStyle", "Theme Text Style", PropType::Text, SpecValue::Text, "error.style", None, "with customErrorStyle: a theme text style; null: Body Small"),
    spec_prop!("errorFontSize", "Font Size", PropType::Number, SpecValue::Number, "error.size", Some("error.size"), "with customErrorStyle; null or \"\": the style's"),
    spec_prop!("errorColor", "Text Color", PropType::Color, SpecValue::Color, "error.color", Some("error.color"), "with customErrorStyle; null: Error; \"\": the style's"),
    PropSpec { name: "borderType", label: "Input Border Type", ty: PropType::Choice(&["outline", "underline", "none"]), optional: true,
        help: "the enabled, focused and error borders: OutlineInputBorder, UnderlineInputBorder or InputBorder.none; null: outline", binding: None, fields: &["text_field.border_type"],
        get: |p| if p.text_field().border_type.is_empty() { Value::Null } else { choice_value(BORDER_TYPES, &p.text_field().border_type) },
        set: |p, v| {
            p.text_field_mut().border_type = if v.is_null() { String::new() } else { choice_from("borderType", BORDER_TYPES, v)? };
            Ok(())
        } },
    PropSpec { name: "filled", label: "Filled", ty: PropType::Bool, optional: false, help: "the field is filled with fillColor", binding: None, fields: &["text_field.not_filled"],
        get: |p| json!(!p.text_field().not_filled), set: |p, v| { p.text_field_mut().not_filled = !from::<bool>("filled", v)?; Ok(()) } },
    color_prop!("borderColor", "Border Color", "border_color", "the enabled border's colour", border_color/border_color_mut),
    color_prop!("fillColor", "Fill Color", "fill", "with filled", fill/fill_mut),
    color_prop!("focusBorderColor", "Focus Border Color", "focus_border_color", "the focused border's colour; null: Primary (its binding is read only while a colour is set)", text_field/text_field_mut.focus_border_color),
    color_prop!("errorBorderColor", "Error Border Color", "error_border_color", "the error and focused error borders' colour; null: none written", text_field/text_field_mut.error_border_color),
    PropSpec { name: "borderWidth", label: "Border Width", ty: PropType::Number, optional: false, help: "every border's width", binding: Some("border_width"), fields: &["border_width"],
        get: |p| json!(p.border_width()), set: |p, v| { *p.border_width_mut() = from("borderWidth", v)?; Ok(()) } },
    PropSpec { name: "borderRadius", label: "Border Radius", ty: PropType::Number, optional: false, help: "every border's radius", binding: Some("radius"), fields: &["radius"],
        get: |p| json!(p.radius()), set: |p, v| { *p.radius_mut() = from("borderRadius", v)?; Ok(()) } },
    color_prop!("hoverColor", "Hover Color", "hover_color", "null: none written", text_field/text_field_mut.hover_color),
    PropSpec { name: "contentPadding", label: "Content Padding", ty: PropType::Object, optional: false, help: "[start, top, end, bottom]; all 0 keeps Flutter's", binding: None,
        fields: &["text_field.content_padding"],
        get: |p| json!(p.text_field().content_padding), set: |p, v| { p.text_field_mut().content_padding = from("contentPadding", v)?; Ok(()) } },
    bool_prop!("isDense", "Dense", "", text_field/text_field_mut.dense),
    PropSpec { name: "prefixIcon", label: "Prefix Icon", ty: PropType::Text, optional: false, help: "a Material icon name; \"\" or \"star\" (a new field's) for none", binding: None,
        fields: &["icon"], get: |p| json!(p.icon()), set: |p, v| { *p.icon_mut() = from("prefixIcon", v)?; Ok(()) } },
    // Not `obscure`: the stored field it is kept in.
    bool_prop!("obscureText", "Password Field", "a password: the text is hidden", obscure/obscure_mut),
    bool_prop!("showPasswordToggle", "Toggle Hide Password Icon", "with obscureText: an eye icon (suffixIcon) shows or hides the text", password_toggle/password_toggle_mut),
    bool_prop!("passwordIconAllowKeyboardTraversal", "Allow Keyboard Traversal", "with showPasswordToggle: the eye icon can take keyboard focus (and then a focus border)", password_icon_traversal/password_icon_traversal_mut),
];

/// Width and Min / Max Lines in an untitled group before the panel (tf-0.png), drawn by right.rs.
pub static LEAD: [Section; 1] = [Section::Untitled("Width Min Lines Max Lines", &[Row::Editor(Editor::Custom(width_and_lines))])];

/// The Text Field Properties section: Initial Value ⚙ and the text block (right/strips/text).
static PANEL: [Row; 9] = [
    Row::Property("Initial Value", Editor::TextLine("initialValue")),
    THEME_STYLE_ROW,
    FONT_FAMILY_ROW,
    WEIGHT_STYLING_ROW,
    SIZE_COLOR_ROW,
    SPACING_ROW,
    Row::Columns([Cell::new("Text Align", Editor::TextAlign), Cell::none()]),
    Row::Editor(Editor::Shadows),
    OVERFLOW_ROW,
];

/// The sections after it (right/textfield): label, hint, decoration, prefix icon (folded until opened).
static SECTIONS: [Section; 4] = [
    Section::Titled("Label Properties", "label text align hint", &[
        Row::Property("Label Text", Editor::TextLine("labelText")),
        Row::Switch("alignLabelWithHint", "Align Label With Hint", ""),
        Row::Editor(Editor::Custom(|ui, ctx| style_rows(ui, ctx, 0..4))),
    ]),
    Section::Titled("Hint Properties", "hint text", &[
        Row::Property("Hint Text", Editor::TextLine("hintText")),
        Row::Editor(Editor::Custom(|ui, ctx| style_rows(ui, ctx, 4..8))),
    ]),
    Section::Titled("Input Decoration Properties", "input border type filled border fill focus error width radius hover content padding dense", &[Row::Editor(Editor::Custom(decoration_rows))]),
    Section::Titled("Icon Properties", "prefix icon", &[Row::Labeled("Prefix Icon", "", Editor::Icon("prefixIcon", "textfield-icon")), Row::Editor(Editor::Custom(remove_icon))]),
];

/// Width ⚙ and Min Lines | Max Lines (Additional Properties fields), then a separator.
fn width_and_lines(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (kind, id) = (ctx.kind, ctx.id);
    let p = &mut *ctx.props;
    crate::bindings::row(ui, "Width", kind, id, ctx.bindings, ctx.choices, |ui| size_mode(ui, "w", &mut p.width_mode, &mut p.width));
    let fields = &mut *ctx.fields;
    ui.columns(2, |cols| {
        for (col, key, label) in [(0, "minLines", "Min Lines"), (1, "maxLines", "Max Lines")] {
            cols[col].label(RichText::new(label).color(MUTED).size(12.5));
            let mut value = fields.get(key).and_then(|i| i.value.parse::<f32>().ok());
            let before = value;
            optional_box(&mut cols[col], (key, id), &mut value);
            if value != before {
                match value { Some(v) => { fields.insert(key.into(), crate::bindings::Input::literal(VarType::Integer, format!("{}", v.round() as i64))); } None => { fields.remove(key); } }
            }
        }
    });
    ui.add_space(6.0);
    ui.separator();
}

/// The custom style rows of `range` (`ROWS`).
fn style_rows(ui: &mut Ui, ctx: &mut PanelCtx, range: std::ops::Range<usize>) {
    spec_ui(ui, ctx.kind, ctx.id, ctx.props, ctx.theme, ctx.bindings, ctx.choices, ctx.custom_icons, ctx.spacing_tokens, range);
}

/// Input Border Type, Filled, Border Color ⚙ | Fill Color ⚙, Focus, Error Border Color, Border Width | Border Radius,
/// Hover Color, Content Padding, Dense and the custom error style.
fn decoration_rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (k, id, theme, choices, tokens) = (ctx.kind, ctx.id, ctx.theme, ctx.choices, ctx.spacing_tokens);
    let bindings = &mut *ctx.bindings;
    let p = &mut *ctx.props;
    let tf = p.text_field_mut();
    ui.label(RichText::new("Input Border Type").color(MUTED).size(12.5));
    let shown = if tf.border_type.is_empty() { "Outline".to_string() } else { tf.border_type.clone() };
    dropdown(ui, &shown, |ui| {
        for kind in ["Outline", "Underline", "None"] { if ui.selectable_label(shown == kind, kind).clicked() { tf.border_type = kind.into(); ui.close(); } }
    });
    let mut filled = !tf.not_filled;
    if switch_line(ui, "Filled", false, &mut filled).changed() { tf.not_filled = !filled; }
    ui.columns(2, |cols| {
        crate::bindings::row(&mut cols[0], "Border Color", k, id, bindings, choices, |ui| color_chip(ui, ("tfb", id), p.border_color_mut(), theme, ColorRef::None));
        crate::bindings::row(&mut cols[1], "Fill Color", k, id, bindings, choices, |ui| color_chip(ui, ("tff", id), p.fill_mut(), theme, ColorRef::None));
    });
    let tf = p.text_field_mut();
    ui.columns(2, |cols| {
        cols[0].label(RichText::new("Focus Border Color").color(MUTED).size(12.5));
        color_chip(&mut cols[0], ("tffb", id), &mut tf.focus_border_color, theme, ColorRef::None);
    });
    ui.columns(2, |cols| {
        cols[0].label(RichText::new("Error Border Color").color(MUTED).size(12.5));
        color_chip(&mut cols[0], ("tfeb", id), &mut tf.error_border_color, theme, ColorRef::None);
    });
    ui.columns(2, |cols| {
        crate::bindings::row(&mut cols[0], "Border Width", k, id, bindings, choices, |ui| { number_box(ui, ("tf-border-width", id), p.border_width_mut()); });
        crate::bindings::row(&mut cols[1], "Border Radius", k, id, bindings, choices, |ui| { number_box(ui, ("tf-radius", id), p.radius_mut()); });
    });
    let tf = p.text_field_mut();
    ui.columns(2, |cols| {
        cols[0].label(RichText::new("Hover Color").color(MUTED).size(12.5));
        color_chip(&mut cols[0], ("tfh", id), &mut tf.hover_color, theme, ColorRef::None);
    });
    padding_editor_labeled(ui, Some("Content\nPadding"), &mut tf.content_padding, tokens);
    switch_line(ui, "Dense", false, &mut tf.dense);
    spec_ui(ui, k, id, p, theme, bindings, choices, ctx.custom_icons, tokens, 8..12);
}

/// "Remove Icon" under the picker while an icon is chosen ("star", a new field's, included).
fn remove_icon(ui: &mut Ui, ctx: &mut PanelCtx) {
    let p = &mut *ctx.props;
    if !p.icon().is_empty() && crate::settings_ui::add_animated(ui, "Remove Icon", true).clicked() { p.icon_mut().clear(); }
}

/// "Password Field", then "Toggle Hide Password Icon" and its "Allow Keyboard Traversal", among the Additional
/// Properties before Show Clear Field Icon (right/strips/textfield; crate::inspector::advanced_ui).
pub fn password_rows(ui: &mut Ui, p: &mut WidgetProps) {
    crate::inspector::toggle(ui, "Password Field", p.obscure_mut());
    if p.obscure() {
        crate::inspector::toggle(ui, "Toggle Hide Password Icon", p.password_toggle_mut());
        if p.password_toggle() { crate::inspector::toggle(ui, "Allow Keyboard Traversal", p.password_icon_traversal_mut()); }
    }
}

/// TextFormField over several lines (decorationFromProp 0x47f494 for the decoration): On Submit's actions on the first
/// line, then the initial value, focus node, onChanged (On Change's actions), obscureText, the decoration, the text
/// style and its alignment.
pub fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let mut call = Call::new("TextFormField");
    if n.flows.iter().any(|f| f.trigger == Trigger::OnSubmit) {
        let body = g.callback_body(n, &[Trigger::OnSubmit], "value");
        call = call.inline(format!("onFieldSubmitted: (value) async {{\n{body}}}"));
    }
    // The eye icon flips a visibility flag.
    let visible = format!("(_ffValues['{}_visibility'] as bool? ?? false)", n.id);
    let eye = p.obscure() && p.password_toggle();
    let changed = g.callback_body(n, &[Trigger::OnChanged, Trigger::OnSelected, Trigger::OnToggledOn, Trigger::OnToggledOff], "v");
    let base = if p.style().is_empty() { "Body Medium".to_string() } else { p.style().clone() };
    let align = match p.text_align() {
        TextAlignment::Center => Some("TextAlign.center"),
        TextAlignment::End => Some("TextAlign.end"),
        TextAlignment::Justify => Some("TextAlign.justify"),
        TextAlignment::Start => None,
    };
    // Initial Value, or its variable (⚙ "value").
    let initial = crate::bindings::dart_value(g.project, p, "value").unwrap_or_else(|| dart_str(g.names, &p.text_field().initial_value));
    // A field an action clears, sets or resets: its key follows the value (crate::action_exports).
    let field = call.arg_if(crate::action_exports::text_field_is_reset(g.project, n.id), "key", || format!("ValueKey('{}-${{_ffValues['{}#'] ?? 0}}')", n.id, n.id))
        .arg("initialValue", format!("(_ffValues['{}'] ?? {initial}).toString()", n.id))
        .arg("focusNode", format!("_ffFocus['{}']", n.id))
        .arg_callback("onChanged", "(v) async {".into(), changed.lines().map(String::from).collect())
        .arg("obscureText", if eye { format!("!{visible}") } else { p.obscure().to_string() })
        .arg_call("decoration", decoration(g, n, eye.then_some(visible.as_str())))
        .arg("style", g.text_style_code(p, &base))
        .arg_if(align.is_some(), "textAlign", || align.unwrap_or_default().to_string());
    // A fixed width (pixels or % of the screen); a width from a variable is Gen::node_inner's SizedBox.
    match g.dimension(p, "width", p.width_mode, p.width) {
        Some(w) if p.width_mode == SizeMode::Fixed && !p.bindings.contains_key("width") => Call::new("SizedBox").inline(format!("width: {w}")).child_inline(field),
        _ => field,
    }
}

/// InputDecoration: the eye icon (`visible`, its flag, with a password toggle), label, styles, hint, the borders,
/// hover colour, content padding, dense, label alignment, fill and the prefix icon.
fn decoration(g: &Gen, n: &Node, visible: Option<&str>) -> Call {
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let tf = p.text_field();
    let mut call = Call::new("InputDecoration");
    if let Some(visible) = visible {
        let flip = format!("() async {{ safeSetState(() => _ffValues['{}_visibility'] = !{visible}); }}", n.id);
        let eye = format!("Icon({visible} ? Icons.visibility_outlined : Icons.visibility_off_outlined,)");
        let icon = match n.inspector.focus_border.as_ref().filter(|_| crate::inspector::shows_focus_border(n)) {
            // wrapWithFocusIndicator at 0x4805f8.
            Some(focus) => Call::new(g.names.focus_indicator).arg("onTap", flip).arg_block(focus_border_props(g.names, focus).into_iter().map(|line| (Some(0), line)).collect()),
            None => Call::new("InkWell").arg("onTap", flip).arg("focusNode", format!("FocusNode(skipTraversal: !({}))", p.password_icon_traversal())),
        };
        call = call.arg_call("suffixIcon", icon.arg("child", eye));
    }
    // Custom Label / Hint / Error Style (right/textfield).
    let label_style = if ws::on(p, k, "label.custom") { g.spec_style(p, k, "label") } else { style(g.names, "Label Medium") };
    // Input Decoration Properties (right/textfield): border type, the enabled, focused and error borders, filled,
    // hover colour, content padding, dense.
    let width = g.number(p, "border_width", p.border_width());
    let radius = g.number(p, "radius", p.radius());
    let border = |color: String| match tf.border_type.as_str() {
        "None" => "InputBorder.none".to_string(),
        "Underline" => format!("UnderlineInputBorder(borderSide: BorderSide(color: {color}, width: {width:.1}), borderRadius: BorderRadius.circular({radius:.1}))"),
        _ => format!("OutlineInputBorder(borderSide: BorderSide(color: {color}, width: {width:.1}), borderRadius: BorderRadius.circular({radius:.1}))"),
    };
    let focus = if tf.focus_border_color == ColorRef::None { g.names.apply("«theme».of(context).primary") } else { g.bound_color(p, "focus_border_color", &tf.focus_border_color) };
    let error = (tf.error_border_color != ColorRef::None).then(|| border(g.bound_color(p, "error_border_color", &tf.error_border_color)));
    call.arg_if(!p.label().is_empty() || p.bindings.contains_key("label"), "labelText", || g.bound_text(p, "label", p.label()))
        .arg("labelStyle", label_style)
        .arg_if(ws::on(p, k, "hint.custom"), "hintStyle", || g.spec_style(p, k, "hint"))
        .arg_if(ws::on(p, k, "error.custom"), "errorStyle", || g.spec_style(p, k, "error"))
        .arg_if(!p.hint().is_empty() || p.bindings.contains_key("hint"), "hintText", || g.bound_text(p, "hint", p.hint()))
        .arg("enabledBorder", border(g.bound_color(p, "border_color", p.border_color())))
        .arg("focusedBorder", border(focus))
        .arg_if(error.is_some(), "errorBorder", || error.clone().unwrap_or_default())
        .arg_if(error.is_some(), "focusedErrorBorder", || error.clone().unwrap_or_default())
        .arg_if(tf.hover_color != ColorRef::None, "hoverColor", || g.bound_color(p, "hover_color", &tf.hover_color))
        .arg_if(tf.content_padding.iter().any(|v| *v > 0.0), "contentPadding", || edge(&tf.content_padding))
        .arg_if(tf.dense, "isDense", || "true".into())
        .arg_if(tf.align_label_with_hint, "alignLabelWithHint", || "true".into())
        .arg("filled", (!tf.not_filled).to_string())
        .arg("fillColor", g.bound_color(p, "fill", p.fill()))
        // A new field's "star" is no icon.
        .arg_if(!p.icon().is_empty() && p.icon() != "star", "prefixIcon", || format!("Icon({})", icon(p.icon())))
}

/// The Additional Properties of a TextField (key, label, type, default, options "value|Label", prefix: a Dart type,
/// "" for the value as it is, "list" for a list, "special" for `special_argument`), in the panel's order
/// (crate::inspector::advanced_fields).
pub(crate) const ADVANCED: &[crate::inspector::AdvancedField] = {
    use VarType::*;
    &[
        ("enabled","Enabled",Boolean,"true", &[],""),
        ("showClearIcon","Show Clear Field Icon",Boolean,"false", &[],"special"),
        ("autofocus","Autofocus",Boolean,"false", &[],""),
        ("enableInteractiveSelection","Enable Interactive Selection",Boolean,"true", &[],""),
        ("autocomplete","Autocomplete",Boolean,"false", &[],"special"),
        ("autofillHints","Auto Fill Hint",String,"", &["|None","AutofillHints.name|Name","AutofillHints.email|Email","AutofillHints.username|Username","AutofillHints.password|Password","AutofillHints.newPassword|New Password","AutofillHints.telephoneNumber|Telephone Number","AutofillHints.streetAddressLine1|Street Address","AutofillHints.postalCode|Postal Code","AutofillHints.oneTimeCode|One Time Code"],"list"),
        ("readOnly","Read Only",Boolean,"false", &[],""),
        ("cursorColor","Cursor Color",Color,"", &[],""),
        ("keyboardType","Keyboard Type",String,"text", &["text|Text","multiline|Multiline","number|Number","numberWithOptions(decimal: true)|Number (with decimal)","numberWithOptions(signed: true, decimal: true)|Number (+/- and decimal)","phone|Phone","datetime|Date Time","emailAddress|Email Address"],"TextInputType"),
        ("mask","Mask",String,"", &["|None","+# (###) ###-##-##|+# (###) ###-##-##","(###) ###-####|(###) ###-####","########|########","##/##/####|##/##/####","custom|Custom"],"special"),
        ("filter","Filter",String,"", &["|None","[a-zA-Z0-9]|Alphanumeric","[0-9]|Digits","[a-zA-Z]|English Letters","custom|Custom Regexp"],"special"),
        ("textCapitalization","Capitalization",String,"none", &["none|None","words|Words","sentences|Sentences","characters|Characters"],"TextCapitalization"),
        ("textInputAction","Submit Type",String,"", &["|None","done|Done","next|Next","previous|Previous","send|Send","search|Search","go|Go"],"TextInputAction"),
        ("maxLength","Max Length",Integer,"0", &[],""),
        ("maxLengthEnforcement","Max Length Enforcement",String,"", &["|Unset","none|Not Enforced","enforced|Enforced"],"MaxLengthEnforcement"),
        ("hideCounter","Hide Max Length Counter",Boolean,"false", &[],"special"),
        ("minLines","Min Lines",Integer,"1", &[],""),("maxLines","Max Lines",Integer,"1", &[],""),
    ]
};

/// The Additional Properties the panel draws in its own rows (`LEAD`), not in the Additional Properties section.
pub(crate) fn drawn_by_panel(key: &str) -> bool {
    matches!(key, "minLines" | "maxLines")
}

/// The argument of a "special" Additional Property with its value: the counter hidden, a filter or a mask (not
/// custom); the clear icon goes into the decoration's suffix of `code` instead (no argument). Autocomplete has none.
pub(crate) fn special_argument(key: &str, value: &str, code: &mut String) -> Option<String> {
    match key {
        "hideCounter" if value == "true" => Some("buildCounter: (context, {required currentLength, required isFocused, maxLength}) => null,".into()),
        "filter" if !value.is_empty() && value != "custom" => Some(format!("inputFormatters: [FilteringTextInputFormatter.allow(RegExp('{value}'))],")),
        "mask" if !value.is_empty() && value != "custom" => Some(format!("inputFormatters: [MaskTextInputFormatter(mask: '{value}')],")),
        "showClearIcon" if value == "true" => {
            // The clear button sits in the decoration's suffix.
            if let Some(at) = code.find("decoration: InputDecoration(") { code.insert_str(at + "decoration: InputDecoration(".len(), "suffixIcon: IconButton(icon: const Icon(Icons.clear, size: 18), onPressed: () => safeSetState(() {}),), "); }
            None
        }
        _ => None,
    }
}

/// A Mask and a Filter together (each its own `inputFormatters` from `special_argument`) as one list where the first
/// one stood: the filter, then the mask (Dart refuses the argument twice).
pub(crate) fn join_formatters(arguments: &mut Vec<String>) {
    const MASK: &str = "inputFormatters: [MaskTextInputFormatter(";
    const FILTER: &str = "inputFormatters: [FilteringTextInputFormatter.";
    let (Some(mask), Some(filter)) = (arguments.iter().position(|a| a.starts_with(MASK)), arguments.iter().position(|a| a.starts_with(FILTER))) else { return };
    let item = |a: &str| a["inputFormatters: [".len()..a.len() - "],".len()].to_string();
    let joined = format!("inputFormatters: [{}, {}],", item(&arguments[filter]), item(&arguments[mask]));
    let (first, second) = (mask.min(filter), mask.max(filter));
    arguments[first] = joined;
    arguments.remove(second);
}

/// `arguments` (Additional Properties, Additional Flutter Properties) before the closing parenthesis of the field's
/// own TextFormField (the one holding its focus node), whatever wraps it (Focus of On Focus Change, SizedBox) and
/// whatever its actions write.
pub(crate) fn insert_advanced(code: &str, id: u64, arguments: &str) -> String {
    let Some(marker) = code.find(&format!("focusNode: _ffFocus['{id}']")) else { return code.into() };
    let field = code[..marker].rmatch_indices("TextFormField(").map(|(i, _)| i + "TextFormField".len())
        .find(|&open| crate::inspector::closing_paren(code, open).is_some_and(|close| close > marker));
    match field {
        Some(open) => crate::inspector::insert_at_close(code, open, arguments),
        None => code.into(),
    }
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::FLUTTERFLOW, Kind::TextField).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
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

    /// The agent's Flutter names reach the field and its Dart: decoration, styles, password, text style.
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
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.text_field().border_type.as_str(), n.props.text_field().not_filled, n.props.spec.get("label.size").map(String::as_str)), ("Underline", true, Some("12")));
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        let expected = format!("            TextFormField(\n              initialValue: (_ffValues['{id}'] ?? 'Ada').toString(),\n              focusNode: _ffFocus['{id}'],\n              onChanged: (v) async {{\nsafeSetState(() {{ _ffValues['{id}'] = v; }});\n}},\n              obscureText: !(_ffValues['{id}_visibility'] as bool? ?? false),\n              decoration: InputDecoration(\n                suffixIcon: InkWell(\n                  onTap: () async {{ safeSetState(() => _ffValues['{id}_visibility'] = !(_ffValues['{id}_visibility'] as bool? ?? false)); }},\n                  focusNode: FocusNode(skipTraversal: !(false)),\n                  child: Icon((_ffValues['{id}_visibility'] as bool? ?? false) ? Icons.visibility_outlined : Icons.visibility_off_outlined,),\n                ),\n                labelText: 'Name',\n                labelStyle: FlutterFlowTheme.of(context).labelMedium.override(fontSize: 12.0, color: FlutterFlowTheme.of(context).primary),\n                hintStyle: FlutterFlowTheme.of(context).bodySmall,\n                hintText: 'Your name',\n                enabledBorder: UnderlineInputBorder(borderSide: BorderSide(color: Color(0xFFFF5722), width: 1.0), borderRadius: BorderRadius.circular(4.0)),\n                focusedBorder: UnderlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).secondary, width: 1.0), borderRadius: BorderRadius.circular(4.0)),\n                errorBorder: UnderlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).error, width: 1.0), borderRadius: BorderRadius.circular(4.0)),\n                focusedErrorBorder: UnderlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).error, width: 1.0), borderRadius: BorderRadius.circular(4.0)),\n                hoverColor: Color(0x80112233),\n                contentPadding: EdgeInsetsDirectional.fromSTEB(8.0, 4.0, 8.0, 4.0),\n                isDense: true,\n                alignLabelWithHint: true,\n                filled: false,\n                fillColor: Colors.transparent,\n                prefixIcon: Icon(Icons.person),\n              ),\n              style: FlutterFlowTheme.of(context).bodyLarge.override(color: FlutterFlowTheme.of(context).primaryText, fontSize: 15.0),\n              textAlign: TextAlign.center,\n            ),\n");
        assert!(code.contains(&expected), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["borderType"], &view["props"]["contentPadding"], &view["props"]["labelFontSize"], &view["props"]["filled"]), (&json!("underline"), &json!([8.0, 4.0, 8.0, 4.0]), &json!(12), &json!(false)));
        assert!(view["props"].get("spec").is_none() && view["props"].get("text_field").is_none(), "{view}");
        assert!(crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "borderType": "dashed" }) }).is_err());
        assert!(crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "contentPadding": [1, 2] }) }).is_err());
    }

    /// The project of the bug tests: a Double, a String and a Color variable.
    fn bug_project() -> Project {
        let mut p = Project::blank("Bugs");
        p.app_state.push(crate::model::Variable::new("value", crate::model::VarType::Double, "4"));
        p.app_state.push(crate::model::Variable::new("name", crate::model::VarType::String, "Ada"));
        p.app_state.push(crate::model::Variable::new("tint", crate::model::VarType::Color, "#FF5722"));
        p
    }

    fn bind(n: &mut Node, key: &str, name: &str, ty: &str) {
        n.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
    }

    /// The ⚙ of Font Size in the short custom styles (a RadioButton's selected text, a CheckboxGroup's unchecked
    /// label, a TextField's label / hint / error) is exported, as the static size is (bug: shown and saved, never
    /// exported).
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
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        for expected in ["selectedTextStyle: FlutterFlowTheme.of(context).bodyMedium.override(fontSize: (FFAppState().value).toDouble(), color: FlutterFlowTheme.of(context).primaryText)",
            "uncheckedTextStyle: FlutterFlowTheme.of(context).bodyMedium.override(fontSize: (FFAppState().value).toDouble())",
            "labelStyle: FlutterFlowTheme.of(context).labelMedium.override(fontSize: (FFAppState().value).toDouble())",
            "hintStyle: FlutterFlowTheme.of(context).labelMedium.override(fontSize: (FFAppState().value).toDouble())",
            "errorStyle: FlutterFlowTheme.of(context).bodySmall.override(fontSize: (FFAppState().value).toDouble(), color: FlutterFlowTheme.of(context).error)"] {
            assert!(code.contains(expected), "{expected}\n{code}");
        }
    }

    /// Initial Value's ⚙ (binding "value") is the field's text at the start, until the person types (bug: the
    /// panel's text was written instead).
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
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains(&format!("initialValue: (_ffValues['{id}'] ?? FFAppState().name).toString(),")), "{code}");
        assert!(code.contains(&format!("initialValue: (_ffValues['{number_id}'] ?? FFAppState().value).toString(),")), "{code}");
    }

    /// A fixed width (in pixels or in % of the screen) sizes the field, as a width from a variable does, once (bug:
    /// only a width from a variable was exported).
    #[test]
    fn a_fixed_width_is_exported() {
        let mut p = bug_project();
        let mut fixed = Node::new(Kind::TextField);
        fixed.props.width_mode = crate::model::SizeMode::Fixed;
        fixed.props.width = 240.0;
        let mut percent = Node::new(Kind::TextField);
        percent.props.width_mode = crate::model::SizeMode::Fixed;
        percent.props.width = 50.0;
        percent.props.spec.insert("width_unit".into(), "%".into());
        p.pages[0].root.children = vec![fixed, percent];
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("SizedBox(width: 240.0, child:\n") && code.contains("SizedBox(width: MediaQuery.sizeOf(context).width * 0.50, child:\n"), "{code}");
        let mut bound = Node::new(Kind::TextField);
        bound.props.width_mode = crate::model::SizeMode::Fixed;
        bind(&mut bound, "width", "value", "Double");
        p.pages[0].root.children = vec![bound, Node::new(Kind::TextField)];
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert_eq!(code.matches("SizedBox(").count(), 1, "{code}");
    }

    /// An empty label writes no labelText (bug: `labelText: ''`).
    #[test]
    fn an_empty_label_writes_no_label_text() {
        let mut p = bug_project();
        let mut field = Node::new(Kind::TextField);
        field.props.label_mut().clear();
        let mut bound = Node::new(Kind::TextField);
        bound.props.label_mut().clear();
        bind(&mut bound, "label", "name", "String");
        p.pages[0].root.children = vec![field, bound];
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(!code.contains("labelText: '',") && code.matches("labelText: ").count() == 1 && code.contains("labelText: FFAppState().name,"), "{code}");
    }
}

/// `code()` lowered (conception § 3.5, step 6): `[SizedBox(width)]` › TextFormField › its InputDecorator
/// (`layout::forms::text_form_field`), showing what was typed in the preview, else Initial Value.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::forms::{self as f, Dart};
    let call = Dart::parse(&code(&Gen::new(cx.project), n).flat()).unwrap_or_default();
    let field = call.find("TextFormField").unwrap_or_default();
    let value = match f::rt_val(cx, n) {
        Some(v) => v.text.clone(),
        None => crate::render::resolve_text(cx.project, cx.rt, &n.props.text_field().initial_value),
    };
    // A field that failed Validate Form in the preview shows the message under it until typed in.
    let error = cx.rt.constants.get(&format!("error.{}", n.id)).cloned();
    let b = f::text_form_field(cx, &field, &value, error, Some(n.id));
    match call.name.as_str() {
        "SizedBox" => {
            let w = call.get("width").and_then(|v| f::dart_len(cx, v));
            crate::layout::compose::sized_box(&mut cx.tree, w, None, Some(b))
        }
        _ => b,
    }
}
