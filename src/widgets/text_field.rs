//! TextField in the widget registry (PLAN_MIGRATION.md, phase 4, family 3): a TextFormField whose text the page keeps
//! in `_values` (its focus node in `_focus`, crate::variable_sources::widget_fields), with its initial value, text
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

use super::panel::{Editor, PanelCtx, Row, Section};
use super::text::{BOLD, COLOR, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, LINE_THROUGH, OVERFLOW, SHADOWS, TEXT_ALIGN, THEME_STYLE, UNDERLINE};
use super::{choice_from, choice_value, color_from, color_value, from, spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::{dart_str, edge, focus_border_props, icon, Gen};
use crate::dart::Call;
use crate::model::{ColorRef, Kind, Node, WidgetProps, SizeMode, TextAlignment, Trigger, VarType};
use crate::form_kit as kit;
use crate::widget_specs::{h, r, F, R};
use egui::Ui;
use serde_json::{json, Value};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::TextField,
    label: "TextField",
    new: new_props,
    children: Vec::new,
    dropped: super::text_field::palette_defaults,
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: ROWS,
    title: None,
    packages: &[],
    stored: STORED,
    description: "A text input (TextFormField) whose text the page keeps; On Change and On Submit run their actions; a prefix and a suffix icon; Autocomplete's options in a list under it (RawAutocomplete); the Form's rules its validator. Keyboard type, max length, min / max lines, mask, filter and the other Additional Properties are fields of the widget's inspector (`widget_fields`), not props.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &SECTIONS,
    build: Some(build),
    icon: super::WidgetIcon::new("textfield-icons", '\u{e819}'),
    value: Some(super::WidgetValue { ty: crate::model::VarType::String, initial: Some(super::empty_value), focus: true }),
    triggers: &[crate::model::Trigger::OnChanged, crate::model::Trigger::OnSubmit, crate::model::Trigger::OnFocusChange],
    advanced: super::text_field::ADVANCED,
    bound_switches: &["Filled", "Hint Text", "Read Only"],
    plain_half: &[],
    plain_icon_titles: true,
    unwritten: super::text_field::unwritten,
};

fn new_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    *p.label_mut() = "Label here...".into();
    *p.hint_mut() = "".into();
    p.width_mode = SizeMode::Fill;
    *p.radius_mut() = 8.0;
    *p.border_color_mut() = ColorRef::theme("Alternate");
    *p.border_width_mut() = 2.0;
    *p.fill_mut() = ColorRef::theme("Secondary Background");
    *p.color_mut() = ColorRef::theme("Primary Text");
}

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

/// The spec keys kept besides the rows' and the props': the custom styles' whole group (label, hint, error),
/// Autocomplete's option and highlighted-part styles, the corners one by one, the icons' sizes and colours.
static STORED: &[&str] = &[
    "spec.label.family", "spec.label.weight", "spec.label.line_height", "spec.label.letter_spacing", "spec.label.italic", "spec.label.underline",
    "spec.label.strike", "spec.label.shadows", "spec.label.overflow", "spec.hint.family", "spec.hint.weight", "spec.hint.line_height",
    "spec.hint.letter_spacing", "spec.hint.italic", "spec.hint.underline", "spec.hint.strike", "spec.hint.shadows", "spec.hint.overflow",
    "spec.error.family", "spec.error.weight", "spec.error.line_height", "spec.error.letter_spacing", "spec.error.italic", "spec.error.underline",
    "spec.error.strike", "spec.error.shadows", "spec.error.overflow", "spec.option.style", "spec.option.size", "spec.option.color",
    "spec.option.family", "spec.option.weight", "spec.option.line_height", "spec.option.letter_spacing", "spec.option.italic", "spec.option.underline",
    "spec.option.strike", "spec.option.shadows", "spec.option.overflow", "spec.substring.style", "spec.substring.size", "spec.substring.color",
    "spec.substring.family", "spec.substring.weight", "spec.substring.line_height", "spec.substring.letter_spacing", "spec.substring.italic", "spec.substring.underline",
    "spec.substring.strike", "spec.substring.shadows", "spec.substring.overflow",
    "spec.radii", "spec.prefix_size", "spec.prefix_color", "spec.trailing_size", "spec.trailing_color",
];

/// The binding of Autocomplete's options from a variable (a list of texts: Autocomplete Options ⚙).
pub const OPTIONS_BINDING: &str = "autocomplete_options";

/// Input Border Type as the panel keeps it (its label; empty is Outline) and its name for the agent.
const BORDER_TYPES: &[(&str, &str)] = &[("Outline", "outline"), ("Underline", "underline"), ("None", "none")];

macro_rules! color_prop {
    ($name:literal, $label:literal, $binding:literal, $help:literal, $top:ident / $top_mut:ident) => {
        PropSpec { name: $name, label: $label, ty: PropType::Color, optional: true, help: $help, binding: Some($binding), fields: &[stringify!($top)],
            get: |p| color_value(p.$top()), set: |p, v| { *p.$top_mut() = color_from($name, v)?; Ok(()) }, ff: None, dart: None }
    };
    ($name:literal, $label:literal, $binding:literal, $help:literal, $top:ident / $top_mut:ident . $sub:ident) => {
        PropSpec { name: $name, label: $label, ty: PropType::Color, optional: true, help: $help, binding: Some($binding),
            fields: &[concat!(stringify!($top), ".", stringify!($sub))],
            get: |p| color_value(&p.$top().$sub), set: |p, v| { p.$top_mut().$sub = color_from($name, v)?; Ok(()) }, ff: None, dart: None }
    };
}

macro_rules! bool_prop {
    ($name:literal, $label:literal, $help:literal, $top:ident / $top_mut:ident) => {
        PropSpec { name: $name, label: $label, ty: PropType::Bool, optional: false, help: $help, binding: None, fields: &[stringify!($top)],
            get: |p| json!(p.$top()), set: |p, v| { *p.$top_mut() = from($name, v)?; Ok(()) }, ff: None, dart: None }
    };
    ($name:literal, $label:literal, $help:literal, $top:ident / $top_mut:ident . $sub:ident) => {
        PropSpec { name: $name, label: $label, ty: PropType::Bool, optional: false, help: $help, binding: None,
            fields: &[concat!(stringify!($top), ".", stringify!($sub))],
            get: |p| json!(p.$top().$sub), set: |p, v| { p.$top_mut().$sub = from($name, v)?; Ok(()) }, ff: None, dart: None }
    };
}

static PROPS: [PropSpec; 50] = [
    // Not `value`: the stored `value` is another field (a number), which its ⚙ is bound to.
    PropSpec { name: "initialValue", label: "Initial Value", ty: PropType::Text, optional: false,
        help: "Flutter's initialValue: the text at the start, until the person types (the page keeps it); its ⚙ is binding \"value\"",
        binding: Some("value"), fields: &["text_field.initial_value"],
        get: |p| json!(p.text_field().initial_value), set: |p, v| { p.text_field_mut().initial_value = from("initialValue", v)?; Ok(()) }, ff: None, dart: None },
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
        fields: &["label"], get: |p| json!(p.label()), set: |p, v| { *p.label_mut() = from("labelText", v)?; Ok(()) }, ff: None, dart: Some("decoration.labelText") },
    bool_prop!("alignLabelWithHint", "Align Label With Hint", "", text_field/text_field_mut.align_label_with_hint).with_ff("textField.inputDecoration.alignLabelWithHintValue").with_dart("decoration.alignLabelWithHint"),
    spec_prop!("customLabelStyle", "Custom Label Style", PropType::Bool, SpecValue::Bool, "label.custom", None, "labelStyle from the three props below while on; null: off (Label Medium)"),
    spec_prop!("labelThemeStyle", "Theme Text Style", PropType::Text, SpecValue::Text, "label.style", None, "with customLabelStyle: a theme text style; null: Label Medium"),
    spec_prop!("labelFontSize", "Font Size", PropType::Number, SpecValue::Number, "label.size", Some("label.size"), "with customLabelStyle; null or \"\": the style's"),
    spec_prop!("labelColor", "Text Color", PropType::Color, SpecValue::Color, "label.color", Some("label.color"), "with customLabelStyle; null or \"\": the style's"),
    // Not `hint`: the stored `hint` is the field it is kept in.
    PropSpec { name: "hintText", label: "Hint Text", ty: PropType::Text, optional: false, help: "InputDecoration's hintText, shown while empty; \"\" for none", binding: Some("hint"),
        fields: &["hint"], get: |p| json!(p.hint()), set: |p, v| { *p.hint_mut() = from("hintText", v)?; Ok(()) }, ff: None, dart: Some("decoration.hintText") },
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
        }, ff: None, dart: None },
    PropSpec { name: "filled", label: "Filled", ty: PropType::Bool, optional: false, help: "the field is filled with fillColor", binding: None, fields: &["text_field.not_filled"],
        get: |p| json!(!p.text_field().not_filled), set: |p, v| { p.text_field_mut().not_filled = !from::<bool>("filled", v)?; Ok(()) }, ff: Some("textField.inputDecoration.filledValue"), dart: Some("decoration.filled") },
    color_prop!("borderColor", "Border Color", "border_color", "the enabled border's colour", border_color/border_color_mut),
    color_prop!("fillColor", "Fill Color", "fill", "with filled", fill/fill_mut).with_dart("decoration.fillColor|backgroundColor"),
    color_prop!("focusBorderColor", "Focus Border Color", "focus_border_color", "the focused border's colour; null: none, transparent (its binding is read only while a colour is set)", text_field/text_field_mut.focus_border_color).with_ff("textField.inputDecoration.focusBorderColorValue"),
    color_prop!("errorBorderColor", "Error Border Color", "error_border_color", "the error and focused error borders' colour; null: none written", text_field/text_field_mut.error_border_color).with_ff("textField.inputDecoration.errorBorderColorValue"),
    PropSpec { name: "borderWidth", label: "Border Width", ty: PropType::Number, optional: false, help: "every border's width", binding: Some("border_width"), fields: &["border_width"],
        get: |p| json!(p.border_width()), set: |p, v| { *p.border_width_mut() = from("borderWidth", v)?; Ok(()) }, ff: Some("textField.inputDecoration.borderWidthValue"), dart: None },
    PropSpec { name: "borderRadius", label: "Border Radius", ty: PropType::Number, optional: false, help: "every border's radius", binding: Some("radius"), fields: &["radius"],
        get: |p| json!(p.radius()), set: |p, v| { *p.radius_mut() = from("borderRadius", v)?; Ok(()) }, ff: None, dart: None },
    color_prop!("hoverColor", "Hover Color", "hover_color", "null: none written", text_field/text_field_mut.hover_color).with_ff("textField.inputDecoration.hoverColorValue").with_dart("decoration.hoverColor"),
    PropSpec { name: "contentPadding", label: "Content Padding", ty: PropType::Object, optional: false, help: "[start, top, end, bottom]; all 0 keeps Flutter's", binding: None,
        fields: &["text_field.content_padding"],
        get: |p| json!(p.text_field().content_padding), set: |p, v| { p.text_field_mut().content_padding = from("contentPadding", v)?; Ok(()) }, ff: None, dart: None },
    bool_prop!("isDense", "Dense", "", text_field/text_field_mut.dense).with_ff("textField.inputDecoration.denseValue").with_dart("decoration.isDense"),
    PropSpec { name: "prefixIcon", label: "Prefix Icon", ty: PropType::Text, optional: false, help: "a Material icon name; \"\" or \"star\" (a new field's) for none", binding: None,
        fields: &["icon"], get: |p| json!(p.icon()), set: |p, v| { *p.icon_mut() = from("prefixIcon", v)?; Ok(()) }, ff: None, dart: None },
    spec_prop!("prefixIconSize", "Icon Size", PropType::Number, SpecValue::Number, "prefix_size", None, "the prefix icon's size; null: Flutter's (24)").with_ff("textField.leadingIconValue.inputValue.sizeValue"),
    spec_prop!("prefixIconColor", "Icon Color", PropType::Color, SpecValue::Color, "prefix_color", None, "the prefix icon's colour; null: the theme's").with_ff("textField.leadingIconValue.inputValue.colorValue"),
    spec_prop!("suffixIcon", "Suffix Icon", PropType::Text, SpecValue::Text, "trailing_icon", None, "the trailing icon (suffixIcon), a Material icon name; null: none (a password's eye or the clear icon take its place)").with_ff("textField.trailingIconValue.inputValue.iconDataValue.inputValue").with_dart("decoration.suffixIcon"),
    spec_prop!("suffixIconSize", "Icon Size", PropType::Number, SpecValue::Number, "trailing_size", None, "the suffix icon's size; null: Flutter's (24)").with_ff("textField.trailingIconValue.inputValue.sizeValue"),
    spec_prop!("suffixIconColor", "Icon Color", PropType::Color, SpecValue::Color, "trailing_color", None, "the suffix icon's colour; null: the theme's").with_ff("textField.trailingIconValue.inputValue.colorValue"),
    // Not `obscure`: the stored field it is kept in.
    bool_prop!("obscureText", "Password Field", "a password: the text is hidden", obscure/obscure_mut).with_ff("textField.passwordField"),
    bool_prop!("showPasswordToggle", "Toggle Hide Password Icon", "with obscureText: an eye icon (suffixIcon) shows or hides the text", password_toggle/password_toggle_mut),
    bool_prop!("passwordIconAllowKeyboardTraversal", "Allow Keyboard Traversal", "with showPasswordToggle: the eye icon can take keyboard focus (and then a focus border)", password_icon_traversal/password_icon_traversal_mut).with_ff("textField.passwordIconAllowKeyboardTraversal"),
];

/// Width and Min / Max Lines in an untitled group before the panel (69-textfield/02), drawn by right.rs.
pub static LEAD: [Section; 1] = [Section::Untitled("Width Min Lines Max Lines", &[Row::Editor(Editor::Custom(width_and_lines))])];

/// The Text Field Properties section: Initial Value ⚙ and the text style group (69-textfield/02…04).
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(properties))];

/// The sections after it (69-textfield/04…12): label, hint, decoration, prefix icon (folded until opened), the
/// autocomplete's (while on) and the Additional Properties.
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

/// The value of a field of the Additional Properties, or its default (`ADVANCED`).
fn field_value(fields: &std::collections::BTreeMap<String, crate::bindings::Input>, key: &str) -> String {
    fields.get(key).map(|i| i.value.clone()).unwrap_or_else(|| ADVANCED.iter().find(|f| f.0 == key).map(|f| f.3.to_string()).unwrap_or_default())
}

fn field_on(fields: &std::collections::BTreeMap<String, crate::bindings::Input>, key: &str) -> bool { field_value(fields, key) == "true" }

fn set_field(fields: &mut std::collections::BTreeMap<String, crate::bindings::Input>, key: &str, ty: VarType, value: impl Into<String>) {
    let variable = fields.get(key).and_then(|i| i.variable.clone());
    let mut input = crate::bindings::Input::literal(ty, value);
    input.variable = variable;
    fields.insert(key.into(), input);
}

/// A field's ⚙ (its variable is kept in the field's Input), after `after`.
fn field_gear(ui: &mut Ui, after: egui::Rect, name: &str, id: u64, key: &'static str, ty: VarType, fields: &mut std::collections::BTreeMap<String, crate::bindings::Input>, choices: &[crate::bindings::Choice]) {
    let mut held: crate::bindings::Bindings = fields.get(key).and_then(|i| i.variable.as_ref()).map(|b| [(key.to_string(), (**b).clone())].into_iter().collect()).unwrap_or_default();
    kit::gear(ui, after, name, id, key, ty, &mut held, choices);
    // Not one of the widget's bindings (tests: `widgets::binding_keys`): the field's Input keeps it.
    #[cfg(test)] crate::bindings::SHOWN_KEYS.with(|s| { let mut s = s.borrow_mut(); if s.last().map(String::as_str) == Some(key) { s.pop(); } });
    let variable = held.remove(key).map(Box::new);
    if fields.get(key).and_then(|i| i.variable.clone()) != variable {
        let mut input = fields.get(key).cloned().unwrap_or_else(|| crate::bindings::Input::literal(ty, field_value(fields, key)));
        input.variable = variable;
        fields.insert(key.into(), input);
    }
}

/// A switch on a field of the Additional Properties (its ⚙ when `gear`); true when clicked.
#[allow(clippy::too_many_arguments)]
fn field_switch(ui: &mut Ui, x: f32, w: f32, ink: f32, id: u64, key: &'static str, name: &str, gear: bool, fields: &mut std::collections::BTreeMap<String, crate::bindings::Input>, choices: &[crate::bindings::Choice]) -> bool {
    let mut on = field_on(fields, key);
    let mut none = crate::bindings::Bindings::new();
    let clicked = kit::switch(ui, x, w, ink, (id, key), name, None, &mut none, choices, &mut on);
    if gear {
        let l = egui::Rect::from_min_size(egui::pos2(x, ink - 3.0), egui::vec2(crate::setup_kit::width(ui, name, crate::setup_kit::regular(13.0)), 16.0));
        field_gear(ui, l, name, id, key, VarType::Boolean, fields, choices);
    }
    if clicked { set_field(fields, key, VarType::Boolean, if on { "true" } else { "false" }); }
    clicked
}

/// Width ⚙ PX | % and its field with ∞, then Min Lines ⚙ | Max Lines ⚙ (Additional Properties fields), the rule 9
/// under them (69-textfield/02).
fn width_and_lines(ui: &mut Ui, ctx: &mut PanelCtx) {
    let saved = ui.spacing().item_spacing.y;
    let id = ctx.id;
    let (bindings, choices) = (&mut *ctx.bindings, ctx.choices);
    let p = &mut *ctx.props;
    let fields = &mut *ctx.fields;
    // Width's label 14 under the rule of Value Key; Min Lines' 14 under its field.
    let width_ink = 15.0;
    let lines_ink = width_ink + kit::UNDER + kit::FIELD + 14.0;
    let h = lines_ink + kit::UNDER + kit::FIELD + kit::END_FIELD + 1.0;
    kit::body(ui, h, |ui, x, _w, top| {
        let mut value = match p.width_mode { SizeMode::Auto => None, SizeMode::Fixed => Some(p.width), SizeMode::Fill => Some(f32::INFINITY) };
        let mut percent = p.spec.get("width_unit").is_some_and(|u| u == "%");
        if kit::size(ui, x, top + width_ink, id, "Width", "width", &mut value, &mut percent, bindings, choices) {
            let (m, v) = match value { None => (SizeMode::Auto, p.width), Some(v) if v.is_infinite() => (SizeMode::Fill, p.width), Some(v) => (SizeMode::Fixed, v) };
            p.width_mode = m;
            p.width = v;
            if percent { p.spec.insert("width_unit".into(), "%".into()); } else { p.spec.remove("width_unit"); }
        }
        let ink = top + lines_ink;
        for (dx, key, name) in [(0.0, "minLines", "Min Lines"), (kit::RIGHT, "maxLines", "Max Lines")] {
            let l = kit::label(ui, x + dx, ink, name);
            field_gear(ui, l, name, id, key, VarType::Integer, fields, choices);
            let r = kit::field(x + dx, ink, kit::HALF);
            let value = fields.get(key).and_then(|i| i.value.parse::<f32>().ok());
            let edited = if key == "maxLines" { kit::number_clearable(ui, r, egui::Id::new(("tf-lines", id, key)), value) } else { kit::integer(ui, r, egui::Id::new(("tf-lines", id, key)), value) };
            match edited {
                Some(Some(v)) => set_field(fields, key, VarType::Integer, format!("{}", v.round().max(0.0) as i64)),
                Some(None) => { fields.remove(key); }
                None => {}
            }
        }
    });
    ui.spacing_mut().item_spacing.y = saved;
}

/// Text Field Properties (69-textfield/02…04): Initial Value ⚙, then the text's style group with Text Align.
fn properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, theme, choices) = (ctx.id, ctx.theme, ctx.choices);
    let bindings = &mut *ctx.bindings;
    let p = &mut *ctx.props;
    let t = kit::FIRST + kit::PITCH + kit::UNDER;
    let h = t + kit::style_group_height(p.button().text_shadows.len(), true) + kit::END_FIELD;
    kit::body(ui, h, |ui, x, w, top| {
        let ink = top + kit::FIRST;
        kit::labelled(ui, x, ink, "Initial Value", Some((id, "value", VarType::String)), bindings, choices);
        let r = kit::field(x, ink, w);
        if !kit::bound(ui, r, id, "value", bindings) {
            let mut text = p.text_field().initial_value.clone();
            if kit::text_field(ui, r, egui::Id::new(("tf-initial", id)), &mut text, "") { p.text_field_mut().initial_value = text; }
        }
        kit::style_group(ui, x, w, top + t, id, 0, p, theme, bindings, choices, crate::widget_specs::OWN, true);
    });
}

/// A custom style's switch and, while on, its group (label, hint, error); its rows from the switch's ink `ink`. The
/// height the rows take from `ink`.
fn custom_style_height(p: &WidgetProps, kind: Kind, prefix: &str) -> f32 {
    if crate::widget_specs::on(p, kind, &format!("{prefix}.custom")) {
        let s = crate::widget_specs::spec_style(p, kind, prefix);
        33.0 + kit::UNDER + kit::style_group_height(s.button().text_shadows.len(), false) + kit::END_FIELD
    } else { kit::END_SWITCH }
}

#[allow(clippy::too_many_arguments)]
fn custom_style(ui: &mut Ui, x: f32, w: f32, ink: f32, ctx: &mut PanelCtx, prefix: &'static str, name: &str, salt: u64) {
    let (id, kind, theme, choices) = (ctx.id, ctx.kind, ctx.theme, ctx.choices);
    let bindings = &mut *ctx.bindings;
    let p = &mut *ctx.props;
    let key = format!("{prefix}.custom");
    let mut on = crate::widget_specs::on(p, kind, &key);
    let mut none = crate::bindings::Bindings::new();
    if kit::switch(ui, x, w, ink, (id, prefix), name, None, &mut none, choices, &mut on) {
        // Off forgets the style; on starts again from Body Medium (69-textfield/14, 16).
        kit::clear_spec_style(p, prefix);
        if on {
            p.spec.insert(key, "true".into());
            p.spec.insert(format!("{prefix}.style"), "Body Medium".into());
            p.spec.insert(format!("{prefix}.color"), String::new());
        } else { p.spec.insert(key, "false".into()); }
        return;
    }
    if !on { return; }
    let before = crate::widget_specs::spec_style(p, kind, prefix);
    let mut after = before.clone();
    // The group's variables are the custom style's (prefixed) keys.
    kit::style_group(ui, x, w, ink + 33.0 + kit::UNDER, id, salt, &mut after, theme, bindings, choices, crate::widget_specs::prefixed(prefix), false);
    kit::store_spec_style(p, prefix, &before, &after);
}

/// Label Properties (69-textfield/04, 05, 13, 14): Label Text ⚙, Custom Label Style, Align Label With Hint ⚙, the
/// custom style while on.
fn label_rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    let switch = kit::FIRST + kit::UNDER + kit::FIELD + 19.0;
    let rest = custom_style_height(ctx.props, ctx.kind, "label");
    kit::body(ui, switch + kit::SWITCH_PITCH + rest, |ui, x, w, top| {
        let (id, choices) = (ctx.id, ctx.choices);
        let ink = top + kit::FIRST;
        kit::labelled(ui, x, ink, "Label Text", Some((id, "label", VarType::String)), ctx.bindings, choices);
        let r = kit::field(x, ink, w);
        if !kit::bound(ui, r, id, "label", ctx.bindings) {
            let mut text = ctx.props.label().clone();
            if kit::text_field(ui, r, egui::Id::new(("tf-label", id)), &mut text, "") { *ctx.props.label_mut() = text; }
        }
        // Custom Label Style, then Align Label With Hint ⚙, then the style (14: under both switches).
        let custom_ink = top + switch;
        let mut align = ctx.props.text_field().align_label_with_hint;
        if kit::switch(ui, x, w, custom_ink + kit::SWITCH_PITCH, (id, "align-label"), "Align Label With Hint", Some((id, "align_label_with_hint", VarType::Boolean)), ctx.bindings, choices, &mut align) {
            ctx.props.text_field_mut().align_label_with_hint = align;
        }
        // The style's rows follow the second switch: drawn from its ink.
        let mut on = crate::widget_specs::on(ctx.props, ctx.kind, "label.custom");
        let mut none = crate::bindings::Bindings::new();
        if kit::switch(ui, x, w, custom_ink, (id, "label"), "Custom Label Style", None, &mut none, choices, &mut on) {
            kit::clear_spec_style(ctx.props, "label");
            ctx.props.spec.insert("label.custom".into(), on.to_string());
            if on { ctx.props.spec.insert("label.style".into(), "Body Medium".into()); ctx.props.spec.insert("label.color".into(), String::new()); }
        } else if on {
            let (kind, theme) = (ctx.kind, ctx.theme);
            let before = crate::widget_specs::spec_style(ctx.props, kind, "label");
            let mut after = before.clone();
            kit::style_group(ui, x, w, custom_ink + kit::SWITCH_PITCH + 33.0 + kit::UNDER, id, 1, &mut after, theme, ctx.bindings, choices, crate::widget_specs::prefixed("label"), false);
            kit::store_spec_style(ctx.props, "label", &before, &after);
        }
    });
}

/// Hint Properties (69-textfield/05…07, 15, 16): Hint Text ⚙, Custom Hint Style, the custom style while on.
fn hint_rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    let switch = kit::FIRST + kit::UNDER + kit::FIELD + 19.0;
    let rest = custom_style_height(ctx.props, ctx.kind, "hint");
    kit::body(ui, switch + rest, |ui, x, w, top| {
        let (id, choices) = (ctx.id, ctx.choices);
        let ink = top + kit::FIRST;
        kit::labelled(ui, x, ink, "Hint Text", Some((id, "hint", VarType::String)), ctx.bindings, choices);
        let r = kit::field(x, ink, w);
        if !kit::bound(ui, r, id, "hint", ctx.bindings) {
            let mut text = ctx.props.hint().clone();
            if kit::text_field(ui, r, egui::Id::new(("tf-hint", id)), &mut text, "") { *ctx.props.hint_mut() = text; }
        }
        custom_style(ui, x, w, top + switch, ctx, "hint", "Custom Hint Style", 2);
    });
}

/// Input Border Type as the list shows it (69-textfield/29: Underline, Outline, None), its label kept.
const BORDER_LIST: [&str; 3] = ["Underline", "Outline", "None"];

/// Input Decoration Properties (69-textfield/07…09, 16…18, 29): Input Border Type, Filled ⚙, Border Color ⚙ | Fill
/// Color ⚙ (while filled), Focus Border Color ⚙, Error Border Color ⚙, Border Width ⚙, Border Radius, Hover Color ⚙,
/// Content Padding, Dense ⚙, Custom Error Style and its style.
fn decoration_rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    // From the body's top: the rows' inks.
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
            kit::label(ui, x, top + border_type, "Input Border Type");
            let shown = if p.text_field().border_type.is_empty() { "Outline".to_string() } else { p.text_field().border_type.clone() };
            if let Some(i) = kit::select(ui, kit::field(x, top + border_type, w), egui::Id::new(("tf-border-type", id)), &shown, &BORDER_LIST, BORDER_LIST.iter().position(|b| *b == shown), 3) {
                p.text_field_mut().border_type = if BORDER_LIST[i] == "Outline" { String::new() } else { BORDER_LIST[i].into() };
            }
            let mut on = !p.text_field().not_filled;
            if kit::switch(ui, x, w, top + filled, (id, "filled"), "Filled", Some((id, "filled", VarType::Boolean)), bindings, choices, &mut on) { p.text_field_mut().not_filled = !on; }
            let ink = top + colors;
            kit::labelled(ui, x, ink, "Border Color", Some((id, "border_color", VarType::Color)), bindings, choices);
            let r = kit::field(x, ink, kit::HALF);
            if !kit::bound(ui, r, id, "border_color", bindings) { kit::color(ui, r, ("tf-border-color", id), p.border_color_mut(), theme, ColorRef::None, false); }
            if on {
                kit::labelled(ui, x + kit::RIGHT, ink, "Fill Color", Some((id, "fill", VarType::Color)), bindings, choices);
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
            kit::labelled(ui, x, ink, "Border Width", Some((id, "border_width", VarType::Double)), bindings, choices);
            let r = kit::field(x, ink, kit::HALF);
            if !kit::bound(ui, r, id, "border_width", bindings) {
                if let Some(v) = kit::number(ui, r, egui::Id::new(("tf-border-width", id)), Some(p.border_width())) { *p.border_width_mut() = v.unwrap_or(0.0).max(0.0); }
            }
            let mut radius_value = p.radius();
            if kit::radius(ui, x, w, top + radius, id, "radius", &mut radius_value, bindings, choices) { *p.radius_mut() = radius_value; }
            // Content Padding: its two-line label, the bar beside it, the frame under it.
            let ink = top + content;
            kit::label(ui, x, ink, "Content");
            kit::label(ui, x, ink + 19.0, "Padding");
            let pid = egui::Id::new(("tf-content-padding", id));
            let bar = egui::Rect::from_min_size(egui::pos2(x, ink + 2.0), egui::vec2(w, 24.0));
            let mut pad = p.text_field().content_padding;
            let uniform = crate::common_props::padding_bar(ui, pid, bar, x + 72.0, &mut pad, tokens);
            if uniform {
                crate::common_props::padding_uniform(ui, pid, egui::Rect::from_min_size(egui::pos2(x, top + frame), egui::vec2(w, kit::FIELD)), &mut pad);
            } else {
                crate::common_props::padding_frame(ui, pid, egui::Rect::from_min_size(egui::pos2(x, top + frame), egui::vec2(w, 130.0)), &mut pad);
            }
            if pad != p.text_field().content_padding { p.text_field_mut().content_padding = pad; }
            let mut dense_on = p.text_field().dense;
            if kit::switch(ui, x, w, top + dense, (id, "dense"), "Dense", Some((id, "dense", VarType::Boolean)), bindings, choices, &mut dense_on) { p.text_field_mut().dense = dense_on; }
        }
        custom_style(ui, x, w, top + custom, ctx, "error", "Custom Error Style", 3);
    });
}

/// "Remove Icon" under the picker while an icon is chosen ("star", a new field's, is none).
fn remove_icon(ui: &mut Ui, ctx: &mut PanelCtx) {
    let p = &mut *ctx.props;
    if !p.icon().is_empty() && p.icon() != "star" && crate::settings_ui::add_animated(ui, "Remove Icon", true).clicked() { p.icon_mut().clear(); }
}

/// Icon Size | Icon Color of an icon of the field (spec "<prefix>_size", "<prefix>_color").
fn icon_look_rows(ui: &mut Ui, ctx: &mut PanelCtx, prefix: &'static str) {
    let (id, theme) = (ctx.id, ctx.theme);
    let p = &mut *ctx.props;
    let (size_key, color_key) = (format!("{prefix}_size"), format!("{prefix}_color"));
    kit::body(ui, kit::FIRST + kit::UNDER + kit::FIELD + kit::END_FIELD, |ui, x, _w, top| {
        let ink = top + kit::FIRST;
        kit::label(ui, x, ink, "Icon Size");
        let size = p.spec.get(&size_key).and_then(|v| v.parse::<f32>().ok());
        if let Some(v) = kit::number(ui, kit::field(x, ink, kit::HALF), egui::Id::new(("tf-icon-size", id, prefix)), size) {
            match v { Some(v) if v > 0.0 => { p.spec.insert(size_key.clone(), crate::codegen::dart_f32(v)); } _ => { p.spec.remove(&size_key); } }
        }
        kit::label(ui, x + kit::RIGHT, ink, "Icon Color");
        let mut c = crate::widget_specs::decode_color(p.spec.get(&color_key).map(String::as_str).unwrap_or(""));
        let before = c.clone();
        kit::color(ui, kit::field(x + kit::RIGHT, ink, kit::HALF), ("tf-icon-color", id, prefix), &mut c, theme, ColorRef::None, false);
        if c != before {
            if c == ColorRef::None { p.spec.remove(&color_key); } else { p.spec.insert(color_key.clone(), crate::widget_specs::encode_color(&c)); }
        }
    });
}

/// The prefix icon's size and colour while it has one.
fn prefix_look(ui: &mut Ui, ctx: &mut PanelCtx) {
    if !ctx.props.icon().is_empty() && ctx.props.icon() != "star" { icon_look_rows(ui, ctx, "prefix"); }
}

/// The suffix icon's « Remove Icon », size and colour while it has one.
fn suffix_rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    if !ctx.props.spec.get("trailing_icon").is_some_and(|i| !i.is_empty()) { return; }
    if crate::settings_ui::add_animated(ui, "Remove Icon", true).clicked() { ctx.props.spec.remove("trailing_icon"); return; }
    icon_look_rows(ui, ctx, "trailing");
}

/// The suffix (trailing) icon of a field, if it has one.
fn trailing_icon(p: &WidgetProps) -> Option<&str> {
    p.spec.get("trailing_icon").map(String::as_str).filter(|i| !i.trim().is_empty())
}

/// An icon of the decoration with its colour and size (spec "<prefix>_color", "<prefix>_size").
fn decoration_icon(name: &str, p: &WidgetProps, prefix: &str) -> String {
    let mut look = String::new();
    let c = crate::widget_specs::decode_color(p.spec.get(&format!("{prefix}_color")).map(String::as_str).unwrap_or(""));
    if c != ColorRef::None { look.push_str(&format!(", color: {}", crate::codegen::color(&c))); }
    if let Some(s) = p.spec.get(&format!("{prefix}_size")).and_then(|s| s.parse::<f32>().ok()).filter(|s| *s > 0.0) { look.push_str(&format!(", size: {}", crate::codegen::dart_f32(s))); }
    format!("Icon({}{look})", icon(name))
}

/// Autocomplete's options, kept as a JSON list in the field « autocompleteOptions » (a new list: « Option 1 »).
pub(crate) fn autocomplete_options(fields: &std::collections::BTreeMap<String, crate::bindings::Input>) -> Vec<String> {
    fields.get("autocompleteOptions").and_then(|i| serde_json::from_str(&i.value).ok()).unwrap_or_else(|| vec!["Option 1".to_string()])
}

/// Autocomplete Properties, while Autocomplete is on (69-textfield/24): Autocomplete Options ⚙ (a field per option
/// with ×, Add Option), Autocomplete Style: Height ⚙ PX | % | Elevation ⚙, Background Color ⚙.
fn autocomplete_section(ui: &mut Ui, ctx: &mut PanelCtx) {
    if !field_on(ctx.fields, "autocomplete") { return; }
    let q = ctx.query.to_string();
    crate::right::section(ui, &q, "Autocomplete Properties", "autocomplete options style height elevation background", |ui| {
        let (id, theme, choices, kind) = (ctx.id, ctx.theme, ctx.choices, ctx.kind);
        let fields = &mut *ctx.fields;
        let bindings = &mut *ctx.bindings;
        let props = &mut *ctx.props;
        let options = autocomplete_options(fields);
        // Options from a variable: its chip instead of the list.
        let bound = bindings.contains_key(OPTIONS_BINDING);
        let open_options = !bound && ui.data(|d| d.get_temp::<bool>(egui::Id::new(("tf-ac-options", id)))).unwrap_or(true);
        let open_style = ui.data(|d| d.get_temp::<bool>(egui::Id::new(("tf-ac-style", id)))).unwrap_or(true);
        // From the body's top: Autocomplete Options' head, its ⚙ line, the options 41 apart, Add Option, the style.
        let head = 13.0;
        let list = head + 45.0;
        let add = list + options.len() as f32 * 41.0 + 3.0;
        let style = if open_options { add + 42.0 } else { head + 40.0 };
        let size = style + 30.0;
        let color = size + kit::PITCH + 1.0;
        // Text Style and Highlight Text Style (the options' text, the typed part in them): their whole groups.
        let option_ink = color + kit::PITCH + 4.0;
        let option_h = kit::style_group_height(crate::widget_specs::spec_style(props, kind, "option").button().text_shadows.len(), false);
        let substring_ink = option_ink + kit::UNDER + option_h + kit::END_FIELD + 24.0;
        let substring_h = kit::style_group_height(crate::widget_specs::spec_style(props, kind, "substring").button().text_shadows.len(), false);
        let h = if open_style { substring_ink + kit::UNDER + substring_h + kit::END_FIELD } else { style + kit::END_SWITCH };
        kit::body(ui, h, |ui, x, w, top| {
            let mut opts = options.clone();
            let (o, t) = kit::sub_head(ui, x, w, top + head, egui::Id::new(("tf-ac-options", id)), "Autocomplete Options");
            kit::gear(ui, t, "Autocomplete Options", id, OPTIONS_BINDING, VarType::String, bindings, choices);
            if o {
                // The options' own ⚙ on a line of its own above them.
                let g = egui::Rect::from_min_size(egui::pos2(x - 2.0, top + head + 25.0), egui::vec2(0.0, 16.0));
                field_gear(ui, g, "Autocomplete Option", id, "autocompleteOption", VarType::String, fields, choices);
                let mut remove = None;
                for (i, opt) in opts.iter_mut().enumerate() {
                    let r = egui::Rect::from_min_size(egui::pos2(x, top + list + i as f32 * 41.0), egui::vec2(w, kit::FIELD));
                    if kit::text_clearable(ui, r, egui::Id::new(("tf-ac-option", id, i)), opt).1 { remove = Some(i); }
                }
                if let Some(i) = remove { opts.remove(i); }
                if kit::link(ui, x, top + add, egui::Id::new(("tf-ac-add", id)), "Add Option") { opts.push(format!("Option {}", opts.len() + 1)); }
            }
            if opts != options { set_field(fields, "autocompleteOptions", VarType::String, serde_json::to_string(&opts).unwrap_or_default()); }
            if kit::sub_head(ui, x, w, top + style, egui::Id::new(("tf-ac-style", id)), "Autocomplete Style").0 {
                let mut none = crate::bindings::Bindings::new();
                let mut height = Some(field_value(fields, "autocompleteHeight").parse::<f32>().unwrap_or(200.0));
                let mut percent = false;
                if kit::size(ui, x, top + size, id, "Height", "autocompleteHeight", &mut height, &mut percent, &mut none, choices) {
                    match height { Some(v) => set_field(fields, "autocompleteHeight", VarType::Double, crate::codegen::dart_f32(v)), None => { fields.remove("autocompleteHeight"); } }
                }
                let l = kit::label(ui, x + kit::RIGHT, top + size, "Elevation");
                field_gear(ui, l, "Elevation", id, "autocompleteElevation", VarType::Double, fields, choices);
                let elevation = field_value(fields, "autocompleteElevation").parse::<f32>().unwrap_or(4.0);
                if let Some(v) = kit::number(ui, kit::field(x + kit::RIGHT, top + size, kit::HALF), egui::Id::new(("tf-ac-elevation", id)), Some(elevation)) {
                    set_field(fields, "autocompleteElevation", VarType::Double, crate::codegen::dart_f32(v.unwrap_or(0.0)));
                }
                let l = kit::label(ui, x, top + color, "Background Color");
                field_gear(ui, l, "Background Color", id, "autocompleteColor", VarType::Color, fields, choices);
                let mut c = crate::widget_specs::decode_color(&fields.get("autocompleteColor").map(|i| i.value.clone()).unwrap_or_else(|| "Primary Background".into()));
                let before = c.clone();
                kit::color(ui, kit::field(x, top + color, kit::HALF), ("tf-ac-color", id), &mut c, theme, ColorRef::None, false);
                if c != before { set_field(fields, "autocompleteColor", VarType::String, crate::widget_specs::encode_color(&c)); }
                let l = kit::label(ui, x + kit::RIGHT, top + color, "Highlight Color");
                field_gear(ui, l, "Highlight Color", id, "autocompleteHighlightColor", VarType::Color, fields, choices);
                let mut c = crate::widget_specs::decode_color(&fields.get("autocompleteHighlightColor").map(|i| i.value.clone()).unwrap_or_else(|| "Secondary Background".into()));
                let before = c.clone();
                kit::color(ui, kit::field(x + kit::RIGHT, top + color, kit::HALF), ("tf-ac-highlight", id), &mut c, theme, ColorRef::None, false);
                if c != before { set_field(fields, "autocompleteHighlightColor", VarType::String, crate::widget_specs::encode_color(&c)); }
                for (ink, prefix, name, salt) in [(option_ink, "option", "Text Style", 4), (substring_ink, "substring", "Highlight Text Style", 5)] {
                    kit::label(ui, x, top + ink, name);
                    let before = autocomplete_style(props, kind, prefix);
                    let mut after = before.clone();
                    kit::style_group(ui, x, w, top + ink + kit::UNDER, id, salt, &mut after, theme, bindings, choices, crate::widget_specs::prefixed(prefix), false);
                    kit::store_spec_style(props, prefix, &before, &after);
                }
            }
        });
    });
}

/// An Autocomplete style (option, substring) as the panel edits it: Body Medium until set.
fn autocomplete_style(p: &WidgetProps, kind: Kind, prefix: &str) -> WidgetProps {
    let mut s = crate::widget_specs::spec_style(p, kind, prefix);
    if s.style().is_empty() { *s.style_mut() = "Body Medium".into(); }
    s
}

/// Keyboard Type, Mask, Filter, Capitalization, Submit Type and Max Length Enforcement as their lists show them
/// (69-textfield/30…35): (value kept, label).
const KEYBOARD: &[(&str, &str)] = &[("text", "Text"), ("multiline", "Multiline"), ("number", "Number"), ("numberWithOptions(decimal: true)", "Number (with decimal)"),
    ("numberWithOptions(signed: true, decimal: true)", "Number (+/- and decimal)"), ("phone", "Phone"), ("datetime", "Date Time"), ("emailAddress", "Email Address"),
    ("url", "URL"), ("visiblePassword", "Visible Password"), ("name", "Name"), ("streetAddress", "Street Address"), ("none", "None")];
const MASKS: &[(&str, &str)] = &[("", "None"), ("+# (###) ###-##-##", "+# (###) ###-##-##"), ("(###) ###-####", "(###) ###-####"), ("##.##.####", "##.##.####"), ("##/##/####", "##/##/####"), ("custom", "Custom")];
const FILTERS: &[(&str, &str)] = &[("", "None"), ("[a-zA-Z0-9]", "Alphanumeric"), ("[0-9]", "Digits"), ("[a-zA-Z]", "English Letters"), ("custom", "Custom Regexp")];
const CAPITALIZATION: &[(&str, &str)] = &[("none", "None"), ("words", "Words"), ("sentences", "Sentences"), ("characters", "Characters")];
const SUBMIT: &[(&str, &str)] = &[("", "None"), ("done", "Done"), ("next", "Next"), ("previous", "Previous"), ("send", "Send"), ("search", "Search"), ("go", "Go")];
const ENFORCEMENT: &[(&str, &str)] = &[("none", "Not Enforced"), ("enforced", "Enforced")];
/// Auto Fill Hint Options (69-textfield/25: Email first).
const AUTOFILL: &[(&str, &str)] = &[("AutofillHints.email", "Email"), ("AutofillHints.name", "Name"), ("AutofillHints.username", "Username"), ("AutofillHints.password", "Password"),
    ("AutofillHints.newPassword", "New Password"), ("AutofillHints.telephoneNumber", "Telephone Number"), ("AutofillHints.streetAddressLine1", "Street Address"),
    ("AutofillHints.postalCode", "Postal Code"), ("AutofillHints.oneTimeCode", "One Time Code")];

/// The inks of the Additional Properties' rows from the body's top, as the switches show them.
struct AdditionalLayout { rows: Vec<(&'static str, f32)>, end: f32 }

fn additional_layout(p: &WidgetProps, fields: &std::collections::BTreeMap<String, crate::bindings::Input>) -> AdditionalLayout {
    let mut rows = vec![];
    let mut ink = 14.0;
    let mut put = |name: &'static str, ink: &mut f32, step: f32| { rows.push((name, *ink)); *ink += step; };
    put("enabled", &mut ink, kit::SWITCH_PITCH);
    let clear = field_on(fields, "showClearIcon");
    // Password Field and Show Clear Field Icon exclude each other (20, 21).
    if !clear { put("password", &mut ink, kit::SWITCH_PITCH); }
    if p.obscure() && !clear { put("password-icon", &mut ink, 139.0 - kit::SWITCH_PITCH); put("traversal", &mut ink, kit::SWITCH_PITCH); }
    if !p.obscure() { put("showClearIcon", &mut ink, kit::SWITCH_PITCH); }
    if clear && !p.obscure() { put("clear-icon", &mut ink, 139.0 - kit::SWITCH_PITCH); }
    put("autofocus", &mut ink, kit::SWITCH_PITCH);
    put("enableInteractiveSelection", &mut ink, kit::SWITCH_PITCH);
    put("autocomplete", &mut ink, kit::SWITCH_PITCH);
    let autofill = !field_value(fields, "autofillHints").is_empty();
    put("autofillHints", &mut ink, if autofill { 103.0 } else { kit::SWITCH_PITCH });
    put("updateOnFocus", &mut ink, kit::SWITCH_PITCH);
    let delay = field_on(fields, "updateOnChange");
    put("updateOnChange", &mut ink, 33.0);
    if delay { put("updateDelay", &mut ink, kit::PITCH); }
    put("readOnly", &mut ink, 29.0);
    put("readOnlyCheck", &mut ink, 34.0);
    for key in ["cursorColor", "keyboardType", "mask", "filter", "textCapitalization", "textInputAction", "maxLength"] { put(key, &mut ink, kit::PITCH); }
    put("maxLengthEnforcement", &mut ink, kit::UNDER + kit::FIELD + 27.0);
    put("hideCounter", &mut ink, kit::END_SWITCH);
    AdditionalLayout { rows, end: ink }
}

/// Additional Properties (69-textfield/09…12, 19…28, 30…35): the switches (Password Field's eye icon, the clear
/// icon, Auto Fill Hint's options, Update Delay while on), Read Only ⚙, Cursor Color ⚙, the lists, Max Length ⚙, Max
/// Length Enforcement and Hide Max Length Counter.
fn additional_section(ui: &mut Ui, ctx: &mut PanelCtx) {
    let q = ctx.query.to_string();
    crate::right::section(ui, &q, "Additional Properties", "keyboard input enabled password clear autofocus selection autocomplete fill hint update read only cursor mask filter capitalization submit max length counter", |ui| {
        let (id, theme, choices) = (ctx.id, ctx.theme, ctx.choices);
        let layout = additional_layout(ctx.props, ctx.fields);
        kit::body(ui, layout.end, |ui, x, w, top| {
            let fields = &mut *ctx.fields;
            let p = &mut *ctx.props;
            let bindings = &mut *ctx.bindings;
            for (row, ink) in layout.rows.iter().map(|(r, i)| (*r, top + *i)) {
                match row {
                    "enabled" => { field_switch(ui, x, w, ink, id, "enabled", "Enabled", true, fields, choices); }
                    "password" => {
                        let mut on = p.obscure();
                        let mut none = crate::bindings::Bindings::new();
                        if kit::switch(ui, x, w, ink, (id, "password"), "Password Field", None, &mut none, choices, &mut on) {
                            *p.obscure_mut() = on;
                            // The eye icon comes with it (20: Toggle Hide Password Icon).
                            *p.password_toggle_mut() = on;
                        }
                    }
                    "password-icon" | "clear-icon" => {
                        let (title, size_key, color_key) = if row == "password-icon" { ("Toggle Hide Password Icon", "passwordIconSize", "passwordIconColor") } else { ("Clear Field Icon", "clearIconSize", "clearIconColor") };
                        let head = ink - 1.0;
                        if kit::sub_head(ui, x, w, head, egui::Id::new(("tf-icon-head", id, row)), title).0 {
                            let li = head + 30.0;
                            let l = kit::label(ui, x, li, "Icon Size");
                            field_gear(ui, l, "Icon Size", id, size_key, VarType::Double, fields, choices);
                            let value = fields.get(size_key).and_then(|i| i.value.parse::<f32>().ok());
                            match kit::number(ui, kit::field(x, li, kit::HALF), egui::Id::new(("tf-icon-size", id, row)), value) {
                                Some(Some(v)) => set_field(fields, size_key, VarType::Double, crate::codegen::dart_f32(v)),
                                Some(None) => { fields.remove(size_key); }
                                None => {}
                            }
                            let l = kit::label(ui, x + kit::RIGHT, li, "Icon Color");
                            field_gear(ui, l, "Icon Color", id, color_key, VarType::Color, fields, choices);
                            let mut c = crate::widget_specs::decode_color(&field_value(fields, color_key));
                            let before = c.clone();
                            kit::color(ui, kit::field(x + kit::RIGHT, li, kit::HALF), ("tf-icon-color", id, row), &mut c, theme, ColorRef::None, false);
                            if c != before { set_field(fields, color_key, VarType::String, crate::widget_specs::encode_color(&c)); }
                        }
                    }
                    "traversal" => {
                        let mut on = p.password_icon_traversal();
                        if kit::switch(ui, x, w, ink, (id, "traversal"), "Allow Keyboard Traversal", Some((id, "password_icon_traversal", VarType::Boolean)), bindings, choices, &mut on) { *p.password_icon_traversal_mut() = on; }
                    }
                    "showClearIcon" => { field_switch(ui, x, w, ink, id, "showClearIcon", "Show Clear Field Icon", true, fields, choices); }
                    "autofocus" => { field_switch(ui, x, w, ink, id, "autofocus", "Autofocus", true, fields, choices); }
                    "enableInteractiveSelection" => { field_switch(ui, x, w, ink, id, "enableInteractiveSelection", "Enable Interactive Selection", true, fields, choices); }
                    "autocomplete" => { field_switch(ui, x, w, ink, id, "autocomplete", "Autocomplete", false, fields, choices); }
                    "autofillHints" => {
                        let value = field_value(fields, "autofillHints");
                        let mut on = !value.is_empty();
                        let mut none = crate::bindings::Bindings::new();
                        if kit::switch(ui, x, w, ink, (id, "autofill"), "Auto Fill Hint", None, &mut none, choices, &mut on) {
                            if on { set_field(fields, "autofillHints", VarType::String, AUTOFILL[0].0); } else { fields.remove("autofillHints"); }
                        } else if on {
                            let li = ink + 33.0;
                            kit::label(ui, x, li, "Auto Fill Hint Options");
                            let current = AUTOFILL.iter().position(|(v, _)| *v == value);
                            let labels: Vec<&str> = AUTOFILL.iter().map(|(_, l)| *l).collect();
                            if let Some(i) = kit::select(ui, kit::field(x, li, w), egui::Id::new(("tf-autofill", id)), current.map(|i| AUTOFILL[i].1).unwrap_or(""), &labels, current, 8) {
                                set_field(fields, "autofillHints", VarType::String, AUTOFILL[i].0);
                            }
                        }
                    }
                    "updateOnFocus" => { field_switch(ui, x, w, ink, id, "updateOnFocus", "Update Page On Focus Change", true, fields, choices); }
                    "updateOnChange" => { field_switch(ui, x, w, ink, id, "updateOnChange", "Update Page On Text Change", false, fields, choices); }
                    "updateDelay" => {
                        let l = kit::label(ui, x, ink, "Update Delay (ms)");
                        field_gear(ui, l, "Update Delay (ms)", id, "updateDelay", VarType::Double, fields, choices);
                        let value = field_value(fields, "updateDelay").parse::<f32>().unwrap_or(2000.0);
                        if let Some(v) = kit::number(ui, kit::field(x, ink, kit::HALF), egui::Id::new(("tf-delay", id)), Some(value)) {
                            set_field(fields, "updateDelay", VarType::Double, crate::codegen::dart_f32(v.unwrap_or(0.0).max(0.0)));
                        }
                    }
                    "readOnly" => {
                        let l = kit::label(ui, x, ink, "Read Only");
                        field_gear(ui, l, "Read Only", id, "readOnly", VarType::Boolean, fields, choices);
                    }
                    "readOnlyCheck" => {
                        let mut on = field_on(fields, "readOnly");
                        if kit::check(ui, x, ink, (id, "read-only"), "Read Only", &mut on) { set_field(fields, "readOnly", VarType::Boolean, if on { "true" } else { "false" }); }
                    }
                    "cursorColor" => {
                        let l = kit::label(ui, x, ink, "Cursor Color");
                        field_gear(ui, l, "Cursor Color", id, "cursorColor", VarType::Color, fields, choices);
                        let mut c = crate::widget_specs::decode_color(&field_value(fields, "cursorColor"));
                        let before = c.clone();
                        kit::color(ui, kit::field(x, ink, kit::HALF), ("tf-cursor", id), &mut c, theme, ColorRef::None, false);
                        if c != before { set_field(fields, "cursorColor", VarType::String, crate::widget_specs::encode_color(&c)); }
                    }
                    "maxLength" => {
                        let l = kit::label(ui, x, ink, "Max Length");
                        field_gear(ui, l, "Max Length", id, "maxLength", VarType::Integer, fields, choices);
                        let value = field_value(fields, "maxLength").parse::<f32>().ok().filter(|v| *v > 0.0);
                        match kit::integer(ui, kit::field(x, ink, kit::HALF), egui::Id::new(("tf-max-length", id)), value) {
                            Some(Some(v)) => set_field(fields, "maxLength", VarType::Integer, format!("{}", v.round().max(0.0) as i64)),
                            Some(None) => { fields.remove("maxLength"); }
                            None => {}
                        }
                    }
                    "hideCounter" => { field_switch(ui, x, w, ink, id, "hideCounter", "Hide Max Length Counter", false, fields, choices); }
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
                        let l = kit::label(ui, x, ink, name);
                        if gear { field_gear(ui, l, name, id, static_key, VarType::String, fields, choices); }
                        let value = field_value(fields, static_key);
                        let current = list.iter().position(|(v, _)| *v == value);
                        let labels: Vec<&str> = list.iter().map(|(_, l)| *l).collect();
                        let shown = current.map(|i| list[i].1).unwrap_or(unset);
                        if let Some(i) = kit::select(ui, kit::field(x, ink, w), egui::Id::new(("tf-list", id, static_key)), shown, &labels, current, 8) {
                            set_field(fields, static_key, VarType::String, list[i].0);
                        }
                    }
                }
            }
        });
    });
}

/// TextFormField over several lines (decorationFromProp 0x47f494 for the decoration): On Submit's actions on the first
/// line, then the initial value, focus node, onChanged (On Change's actions), obscureText, the decoration, the text
/// style and its alignment.
pub fn code(g: &Gen, n: &Node) -> Call {
    code_with(g, n, true)
}

/// `code`, with Autocomplete's RawAutocomplete around the field or not (the canvas lays the field out alone).
fn code_with(g: &Gen, n: &Node, autocomplete: bool) -> Call {
    let p = &n.props;
    let auto = autocomplete && field_on(&n.inspector.widget_fields, "autocomplete");
    let mut call = Call::new("TextFormField");
    if n.flows.iter().any(|f| f.trigger == Trigger::OnSubmit) {
        let body = g.callback_body(n, &[Trigger::OnSubmit], "value");
        call = call.inline(format!("onFieldSubmitted: (value) async {{\n{body}}}"));
    }
    // The eye icon flips a visibility flag.
    let visible = format!("(_values['{}_visibility'] as bool? ?? false)", n.id);
    let eye = p.obscure() && p.password_toggle();
    let changed = g.callback_body(n, &[Trigger::OnChanged, Trigger::OnSelected, Trigger::OnToggledOn, Trigger::OnToggledOff], "v");
    // Update Page On Text Change (setStateOnChanged) and its Update Delay (ms), as FlutterFlow writes them: off (an
    // imported field's « false »), the text is kept without rebuilding the page; on with a delay, the page is rebuilt
    // once the typing pauses (FlutterFlow's EasyDebounce). Unset, the page is rebuilt at once.
    let fields = &n.inspector.widget_fields;
    let keep = format!("safeSetState(() {{ _values['{}'] = v; }});", n.id);
    let changed = match fields.get("updateOnChange").map(|i| i.value.trim() == "true") {
        Some(false) if fields.get("updateOnChange").is_some_and(|i| i.variable.is_none()) => changed.replacen(&keep, &format!("_values['{}'] = v;", n.id), 1),
        Some(true) => match field_value(fields, "updateDelay").trim().parse::<f32>().ok().filter(|ms| ms.is_finite() && *ms > 0.0) {
            // (A count of the changes, the last one rebuilding the page: no Timer, which dart:async would have to give.)
            Some(ms) => changed.replacen(&keep, &format!("_values['{id}'] = v;\nfinal debounceTick = (_values['{id}#debounce'] as int? ?? 0) + 1;\n_values['{id}#debounce'] = debounceTick;\nFuture.delayed(const Duration(milliseconds: {}), () {{ if (_values['{id}#debounce'] == debounceTick) safeSetState(() {{}}); }});", ms.round() as i64, id = n.id), 1),
            None => changed,
        },
        _ => changed,
    };
    let base = if p.style().is_empty() { "Body Medium".to_string() } else { p.style().clone() };
    let align = match p.text_align() {
        TextAlignment::Center => Some("TextAlign.center"),
        TextAlignment::End => Some("TextAlign.end"),
        TextAlignment::Justify => Some("TextAlign.justify"),
        TextAlignment::Start => None,
    };
    // Initial Value, or its variable (⚙ "value").
    let initial = crate::bindings::dart_value(g.project, p, "value").unwrap_or_else(|| dart_str(&p.text_field().initial_value));
    // A field an action clears, sets or resets: its key follows the value (crate::action_exports).
    let field = call.arg_if(crate::action_exports::text_field_is_reset(g.project, n.id), "key", || format!("ValueKey('{}-${{_values['{}#'] ?? 0}}')", n.id, n.id))
        .arg_if(!auto, "initialValue", || format!("(_values['{}'] ?? {initial}).toString()", n.id))
        .arg_if(auto, "controller", || "controller".into())
        .arg("focusNode", format!("_focus['{}']", n.id))
        .arg_callback("onChanged", "(v) async {".into(), changed.lines().map(String::from).collect())
        .arg("obscureText", if eye { format!("!{visible}") } else { p.obscure().to_string() })
        .arg_call("decoration", decoration(g, n, eye.then_some(visible.as_str())))
        .arg("style", g.text_style_code(p, &base))
        .arg_if(align.is_some(), "textAlign", || align.unwrap_or_default().to_string());
    // The Form's rules for it (crate::form_validation): its validator.
    let field = match crate::form_validation::rule_of(g.project, n.id).and_then(|r| crate::form_validation::validator_code(&r)) {
        Some(v) => field.arg("validator", v),
        None => field,
    };
    // Update Page On Focus Change (69-textfield/26): the page is rebuilt when the field takes or loses the focus.
    let field = if field_on(&n.inspector.widget_fields, "updateOnFocus") {
        Call::new("Focus").inline("onFocusChange: (hasFocus) => safeSetState(() {})".to_string()).child_inline(field)
    } else { field };
    let field = if auto { autocomplete_code(g, n, &initial, field) } else { field };
    // A fixed width (pixels or % of the screen); a width from a variable is Gen::node_inner's SizedBox.
    match g.dimension(p, "width", p.width_mode, p.width) {
        Some(w) if p.width_mode == SizeMode::Fixed && !p.bindings.contains_key("width") => Call::new("SizedBox").inline(format!("width: {w}")).child_inline(field),
        _ => field,
    }
}

/// Autocomplete (69-textfield/24): the field in a RawAutocomplete as FlutterFlow's (its options filtered by what is
/// typed, in a list under the field: Height, Elevation, Background and Highlight Colors, Text Style and the typed part's
/// Highlight Text Style), the page keeping its controller (`_values['<id>_controller…']`) and the choice.
fn autocomplete_code(g: &Gen, n: &Node, initial: &str, field: Call) -> Call {
    let p = &n.props;
    let id = n.id;
    let fields = &n.inspector.widget_fields;
    let controller = format!("(_values['{id}_controller${{_values['{id}#'] ?? 0}}'] ??= TextEditingController(text: (_values['{id}'] ?? {initial}).toString())) as TextEditingController");
    let options = match crate::bindings::dart_value(g.project, p, OPTIONS_BINDING) {
        Some(v) => format!("(({v}) as List? ?? []).map((e) => e.toString())"),
        None => format!("<String>[{}]", autocomplete_options(fields).iter().map(|o| dart_str(o)).collect::<Vec<_>>().join(", ")),
    };
    let number = |key: &str, default: f32| crate::codegen::dart_f32(field_value(fields, key).parse::<f32>().unwrap_or(default));
    let colour = |key: &str, default: &str| {
        let c = crate::widget_specs::decode_color(&fields.get(key).map(|i| i.value.clone()).unwrap_or_else(|| default.into()));
        crate::codegen::color(&c)
    };
    let style = |prefix: &str| { let s = autocomplete_style(p, n.kind, prefix); g.text_style_code(&s, s.style()) };
    let (text, highlight) = (style("option"), if p.spec.keys().any(|k| k.starts_with("substring.")) { style("substring") } else { style("option") });
    let item = format!("final typed = controller.text.toLowerCase(); final at = typed.isEmpty ? -1 : option.toLowerCase().indexOf(typed); \
final spans = at < 0 ? [TextSpan(text: option, style: {text})] : [TextSpan(text: option.substring(0, at), style: {text}), TextSpan(text: option.substring(at, at + typed.length), style: {highlight}), TextSpan(text: option.substring(at + typed.length), style: {text})]; \
return InkWell(onTap: () => onSelected(option), child: Builder(builder: (context) {{ final highlighted = AutocompleteHighlightedOption.of(context) == index; return Container(color: highlighted ? {} : null, padding: const EdgeInsets.all(16.0), child: Text.rich(TextSpan(children: spans))); }}));",
        colour("autocompleteHighlightColor", "Secondary Background"));
    let view = format!("optionsViewBuilder: (context, onSelected, options) {{ final controller = {controller}; return Align(alignment: AlignmentDirectional.topStart, child: Material(elevation: {}, color: {}, child: ConstrainedBox(constraints: BoxConstraints(maxHeight: {}), child: ListView.builder(padding: EdgeInsets.zero, shrinkWrap: true, itemCount: options.length, itemBuilder: (context, index) {{ final option = options.elementAt(index); {item} }})))); }}",
        number("autocompleteElevation", 4.0), colour("autocompleteColor", "Primary Background"), number("autocompleteHeight", 200.0));
    let mut lines = vec![];
    field.statement("return ").lines(1, &mut lines);
    let body: crate::dart::Block = lines.into_iter().map(|(level, line)| (level.checked_sub(1), line)).collect();
    // Its focus node is the field's (written with double quotes: the field's own `focusNode: _focus['<id>']` is where
    // its Additional Properties go, `insert_advanced`).
    Call::new("RawAutocomplete<String>")
        .inline(format!("textEditingController: {controller}"))
        .inline(format!("focusNode: _focus[\"{id}\"]"))
        .inline(format!("optionsBuilder: (textEditingValue) {{ if (textEditingValue.text == '') {{ return const Iterable<String>.empty(); }} return {options}.where((option) => option.toLowerCase().contains(textEditingValue.text.toLowerCase())); }}"))
        .inline(view)
        .inline(format!("onSelected: (selection) {{ safeSetState(() => _values['{id}'] = selection); FocusScope.of(context).unfocus(); }}"))
        .function("fieldViewBuilder: (context, controller, focusNode, onFieldSubmitted)", body)
}

/// A custom style (label, hint, error) as Dart: its theme style with what the group set over it.
fn custom_style_code(g: &Gen, p: &WidgetProps, k: Kind, prefix: &str) -> String {
    let mut s = crate::widget_specs::spec_style(p, k, prefix);
    // A Label style left without a colour is in its own Secondary Text, as the panel shows it (69-textfield/04…06)
    // and the original's canvas draws the hint (69-textfield/01-ajout).
    if *s.color() == ColorRef::None && !s.bindings.contains_key("color") && s.style().starts_with("Label") {
        *s.color_mut() = crate::widget_specs::style_color(s.style());
    }
    g.text_style_code(&s, s.style())
}

/// The size and colour of an icon of the field (`, size: 20.0, color: …`), from its fields.
fn icon_look(n: &Node, size: &str, color: &str) -> String {
    let fields = &n.inspector.widget_fields;
    let mut out = String::new();
    if let Some(v) = fields.get(size).and_then(|i| i.value.parse::<f32>().ok()) { out.push_str(&format!(" size: {},", crate::codegen::dart_f32(v))); }
    let c = crate::widget_specs::decode_color(&fields.get(color).map(|i| i.value.clone()).unwrap_or_default());
    if c != ColorRef::None { out.push_str(&format!(" color: {},", crate::codegen::color(&c))); }
    out
}

/// InputDecoration: the eye icon (`visible`, its flag, with a password toggle), label, styles, hint, the borders,
/// hover colour, content padding, dense, label alignment, fill and the prefix icon.
fn decoration(g: &Gen, n: &Node, visible: Option<&str>) -> Call {
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let tf = p.text_field();
    let mut call = Call::new("InputDecoration");
    let suffix_free = visible.is_none() && !field_on(&n.inspector.widget_fields, "showClearIcon");
    if let Some(visible) = visible {
        let flip = format!("() async {{ safeSetState(() => _values['{}_visibility'] = !{visible}); }}", n.id);
        let eye = format!("Icon({visible} ? Icons.visibility_outlined : Icons.visibility_off_outlined,{})", icon_look(n, "passwordIconSize", "passwordIconColor"));
        let icon = match n.inspector.focus_border.as_ref().filter(|_| crate::inspector::shows_focus_border(n)) {
            // wrapWithFocusIndicator at 0x4805f8.
            Some(focus) => Call::new(g.names.focus_indicator).arg("onTap", flip).arg_block(focus_border_props(g.names, focus).into_iter().map(|line| (Some(0), line)).collect()),
            None => Call::new("InkWell").arg("onTap", flip).arg("focusNode", format!("FocusNode(skipTraversal: !({}))", p.password_icon_traversal())),
        };
        call = call.arg_call("suffixIcon", icon.arg("child", eye));
    } else if field_on(&n.inspector.widget_fields, "showClearIcon") {
        // Show Clear Field Icon (69-textfield/21): a clear button at the end, its size and colour.
        call = call.arg("suffixIcon", format!("IconButton(icon: Icon(Icons.clear,{}), onPressed: () => safeSetState(() => _values['{}'] = ''),)", icon_look(n, "clearIconSize", "clearIconColor"), n.id));
    }
    // Custom Label / Hint / Error Style (69-textfield/04…07, 18): the whole text style kept under its prefix.
    let custom = |prefix: &str| ws::on(p, k, &format!("{prefix}.custom")).then(|| custom_style_code(g, p, k, prefix));
    // Input Decoration Properties (right/textfield): border type, the enabled, focused and error borders, filled,
    // hover colour, content padding, dense.
    let width = g.number(p, "border_width", p.border_width());
    // Its corners one by one (spec "radii"), else the radius.
    let radius = g.radius_code(p);
    let border = |color: String| match tf.border_type.as_str() {
        "None" => "InputBorder.none".to_string(),
        "Underline" => format!("UnderlineInputBorder(borderSide: BorderSide(color: {color}, width: {width:.1}), borderRadius: {radius})"),
        _ => format!("OutlineInputBorder(borderSide: BorderSide(color: {color}, width: {width:.1}), borderRadius: {radius})"),
    };
    // An unset colour is transparent, as the original writes it (Color(0x00000000)).
    let side = |key: &str, c: &ColorRef| if *c == ColorRef::None && !p.bindings.contains_key(key) { "Color(0x00000000)".to_string() } else { g.bound_color(p, key, c) };
    let focus = side("focus_border_color", &tf.focus_border_color);
    let error = (tf.error_border_color != ColorRef::None).then(|| border(g.bound_color(p, "error_border_color", &tf.error_border_color)));
    call.arg_if(!p.label().is_empty() || p.bindings.contains_key("label"), "labelText", || g.bound_text(p, "label", p.label()))
        .arg_if(custom("label").is_some(), "labelStyle", || custom("label").unwrap_or_default())
        .arg_if(custom("hint").is_some(), "hintStyle", || custom("hint").unwrap_or_default())
        .arg_if(custom("error").is_some(), "errorStyle", || custom("error").unwrap_or_default())
        .arg_if(!p.hint().is_empty() || p.bindings.contains_key("hint"), "hintText", || g.bound_text(p, "hint", p.hint()))
        // A label with a hint floats above it, as FlutterFlow's canvas and its templates' captures show the field
        // (FinWallet's loginPage): Flutter otherwise hides the hint under the inline label (layout::forms).
        .arg_if((!p.label().is_empty() || p.bindings.contains_key("label")) && (!p.hint().is_empty() || p.bindings.contains_key("hint")), "floatingLabelBehavior", || "FloatingLabelBehavior.always".into())
        .arg("enabledBorder", border(side("border_color", p.border_color())))
        .arg("focusedBorder", border(focus))
        .arg_if(error.is_some(), "errorBorder", || error.clone().unwrap_or_default())
        .arg_if(error.is_some(), "focusedErrorBorder", || error.clone().unwrap_or_default())
        .arg_if(tf.hover_color != ColorRef::None, "hoverColor", || g.bound_color(p, "hover_color", &tf.hover_color))
        .arg_if(tf.content_padding.iter().any(|v| *v > 0.0), "contentPadding", || edge(&tf.content_padding))
        .arg_if(tf.dense || p.bindings.contains_key("dense"), "isDense", || crate::bindings::dart_value(g.project, p, "dense").unwrap_or_else(|| "true".into()))
        .arg_if(tf.align_label_with_hint || p.bindings.contains_key("align_label_with_hint"), "alignLabelWithHint", || crate::bindings::dart_value(g.project, p, "align_label_with_hint").unwrap_or_else(|| "true".into()))
        .arg("filled", crate::bindings::dart_value(g.project, p, "filled").unwrap_or_else(|| (!tf.not_filled).to_string()))
        .arg("fillColor", g.bound_color(p, "fill", p.fill()))
        // A new field's "star" is no icon.
        .arg_if(!p.icon().is_empty() && p.icon() != "star", "prefixIcon", || decoration_icon(p.icon(), p, "prefix"))
        // The suffix icon, unless a password's eye or the clear icon takes its place.
        .arg_if(suffix_free && trailing_icon(p).is_some(), "suffixIcon", || decoration_icon(trailing_icon(p).unwrap_or_default(), p, "trailing"))
}

/// The Additional Properties of a TextField (key, label, type, default, options "value|Label", prefix: a Dart type,
/// "" for the value as it is, "list" for a list, "special" for `special_argument`), in the panel's order
/// (crate::inspector::advanced_fields).
pub(crate) const ADVANCED: &[super::AdvancedField] = {
    use VarType::*;
    &[
        ("enabled","Enabled",Boolean,"true", &[],""),
        ("showClearIcon","Show Clear Field Icon",Boolean,"false", &[],"special"),
        ("autofocus","Autofocus",Boolean,"false", &[],""),
        ("enableInteractiveSelection","Enable Interactive Selection",Boolean,"true", &[],""),
        ("autocomplete","Autocomplete",Boolean,"false", &[],"special"),
        ("autofillHints","Auto Fill Hint",String,"", &["|None","AutofillHints.name|Name","AutofillHints.email|Email","AutofillHints.username|Username","AutofillHints.password|Password","AutofillHints.newPassword|New Password","AutofillHints.telephoneNumber|Telephone Number","AutofillHints.streetAddressLine1|Street Address","AutofillHints.postalCode|Postal Code","AutofillHints.oneTimeCode|One Time Code"],"list"),
        ("readOnly","Read Only",Boolean,"false", &[],""),
        ("cursorColor","Cursor Color",String,"Primary Text", &[],"special"),
        ("keyboardType","Keyboard Type",String,"text", &["text|Text","multiline|Multiline","number|Number","numberWithOptions(decimal: true)|Number (with decimal)","numberWithOptions(signed: true, decimal: true)|Number (+/- and decimal)","phone|Phone","datetime|Date Time","emailAddress|Email Address","url|URL","visiblePassword|Visible Password","name|Name","streetAddress|Street Address","none|None"],"TextInputType"),
        ("mask","Mask",String,"", &["|None","+# (###) ###-##-##|+# (###) ###-##-##","(###) ###-####|(###) ###-####","##.##.####|##.##.####","##/##/####|##/##/####","custom|Custom"],"special"),
        ("filter","Filter",String,"", &["|None","[a-zA-Z0-9]|Alphanumeric","[0-9]|Digits","[a-zA-Z]|English Letters","custom|Custom Regexp"],"special"),
        ("textCapitalization","Capitalization",String,"none", &["none|None","words|Words","sentences|Sentences","characters|Characters"],"TextCapitalization"),
        ("textInputAction","Submit Type",String,"", &["|None","done|Done","next|Next","previous|Previous","send|Send","search|Search","go|Go"],"TextInputAction"),
        ("maxLength","Max Length",Integer,"0", &[],""),
        ("maxLengthEnforcement","Max Length Enforcement",String,"", &["|Unset","none|Not Enforced","enforced|Enforced"],"MaxLengthEnforcement"),
        ("hideCounter","Hide Max Length Counter",Boolean,"false", &[],"special"),
        ("minLines","Min Lines",Integer,"1", &[],""),("maxLines","Max Lines",Integer,"1", &[],""),
    ]
};

/// What the palette's TextField has from the start in FlutterFlow (69-textfield/01…12): no label, « TextField » as
/// hint, 200 wide, the label and hint styles custom (Label Medium), no border colour, 1 wide and 8 round, dense, the
/// error border in Error, no icon, Max Lines 1 and the cursor in Primary Text.
pub fn palette_defaults(n: &mut Node) {
    let p = &mut n.props;
    p.label_mut().clear();
    *p.hint_mut() = "TextField".into();
    p.width_mode = SizeMode::Fixed;
    p.width = 200.0;
    *p.border_color_mut() = ColorRef::None;
    *p.border_width_mut() = 1.0;
    *p.radius_mut() = 8.0;
    *p.password_icon_traversal_mut() = false;
    let tf = p.text_field_mut();
    tf.dense = true;
    tf.error_border_color = ColorRef::theme("Error");
    for prefix in ["label", "hint"] {
        p.spec.insert(format!("{prefix}.custom"), "true".into());
        p.spec.insert(format!("{prefix}.style"), "Label Medium".into());
    }
    let fields = &mut n.inspector.widget_fields;
    fields.insert("maxLines".into(), crate::bindings::Input::literal(VarType::Integer, "1"));
    fields.insert("cursorColor".into(), crate::bindings::Input::literal(VarType::String, "Primary Text"));
}

/// The argument of a "special" Additional Property with its value: the counter hidden, a filter or a mask (not
/// custom); the clear icon goes into the decoration's suffix of `code` instead (no argument). Autocomplete has none.
pub(crate) fn special_argument(key: &str, value: &str, _code: &mut String) -> Option<String> {
    match key {
        "hideCounter" if value == "true" => Some("buildCounter: (context, {required currentLength, required isFocused, maxLength}) => null,".into()),
        "filter" if !value.is_empty() && value != "custom" => Some(format!("inputFormatters: [FilteringTextInputFormatter.allow(RegExp('{value}'))],")),
        "mask" if !value.is_empty() && value != "custom" => Some(format!("inputFormatters: [MaskTextInputFormatter(mask: '{value}')],")),
        // Cursor Color (69-textfield/10: Primary Text by default).
        "cursorColor" if !value.is_empty() => Some(format!("cursorColor: {},", crate::codegen::color(&crate::widget_specs::decode_color(value)))),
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
    let Some(marker) = code.find(&format!("focusNode: _focus['{id}']")) else { return code.into() };
    let field = code[..marker].rmatch_indices("TextFormField(").map(|(i, _)| i + "TextFormField".len())
        .find(|&open| crate::inspector::closing_paren(code, open).is_some_and(|close| close > marker));
    match field {
        Some(open) => crate::inspector::insert_at_close(code, open, arguments),
        None => code.into(),
    }
}

pub fn unwritten(n: &crate::model::Node, setting: &str) -> Option<&'static str> {
    let p = &n.props;
    let borders = ["textField.inputDecoration.border", "textField.inputDecoration.focusBorder", "textField.inputDecoration.errorBorder", "textField.inputDecoration.focusedErrorBorder"];
    if p.text_field().border_type == "None" && borders.iter().any(|k| setting.starts_with(k)) {
        return Some("the field has no border (inputBorderType none): FlutterFlow writes InputBorder.none, without colour, width or corners");
    }
    if p.obscure() && p.password_toggle() && (setting.starts_with("textField.trailingIcon") || setting.starts_with("textField.showClearButton")) {
        return Some("a password field: its suffix is the eye icon, FlutterFlow writes no clear or trailing icon");
    }
    None
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::TextField).unwrap();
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
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = format!("            TextFormField(\n              initialValue: (_values['{id}'] ?? 'Ada').toString(),\n              focusNode: _focus['{id}'],\n              onChanged: (v) async {{\nsafeSetState(() {{ _values['{id}'] = v; }});\n}},\n              obscureText: !(_values['{id}_visibility'] as bool? ?? false),\n              decoration: InputDecoration(\n                suffixIcon: InkWell(\n                  onTap: () async {{ safeSetState(() => _values['{id}_visibility'] = !(_values['{id}_visibility'] as bool? ?? false)); }},\n                  focusNode: FocusNode(skipTraversal: !(false)),\n                  child: Icon((_values['{id}_visibility'] as bool? ?? false) ? Icons.visibility_outlined : Icons.visibility_off_outlined,),\n                ),\n                labelText: 'Name',\n                labelStyle: context.appTextStyles.labelMedium.override(color: context.appColors.primary, fontSize: 12.0),\n                hintStyle: context.appTextStyles.bodySmall,\n                hintText: 'Your name',\n                floatingLabelBehavior: FloatingLabelBehavior.always,\n                enabledBorder: UnderlineInputBorder(borderSide: BorderSide(color: Color(0xFFFF5722), width: 1.0), borderRadius: BorderRadius.circular(4.0)),\n                focusedBorder: UnderlineInputBorder(borderSide: BorderSide(color: context.appColors.secondary, width: 1.0), borderRadius: BorderRadius.circular(4.0)),\n                errorBorder: UnderlineInputBorder(borderSide: BorderSide(color: context.appColors.error, width: 1.0), borderRadius: BorderRadius.circular(4.0)),\n                focusedErrorBorder: UnderlineInputBorder(borderSide: BorderSide(color: context.appColors.error, width: 1.0), borderRadius: BorderRadius.circular(4.0)),\n                hoverColor: Color(0x80112233),\n                contentPadding: EdgeInsetsDirectional.fromSTEB(8.0, 4.0, 8.0, 4.0),\n                isDense: true,\n                alignLabelWithHint: true,\n                filled: false,\n                fillColor: Colors.transparent,\n                prefixIcon: Icon(Icons.person),\n              ),\n              style: context.appTextStyles.bodyLarge.override(color: context.appColors.primaryText, fontSize: 15.0),\n              textAlign: TextAlign.center,\n            ),\n");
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
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        for expected in ["selectedTextStyle: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText, fontSize: (value).toDouble())",
            "uncheckedTextStyle: context.appTextStyles.bodyMedium.override(fontSize: (value).toDouble())",
            "labelStyle: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText, fontSize: (value).toDouble())",
            "hintStyle: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText, fontSize: (value).toDouble())",
            "errorStyle: context.appTextStyles.bodySmall.override(color: context.appColors.error, fontSize: (value).toDouble())"] {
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
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains(&format!("initialValue: (_values['{id}'] ?? name).toString(),")), "{code}");
        assert!(code.contains(&format!("initialValue: (_values['{number_id}'] ?? value).toString(),")), "{code}");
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
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("SizedBox(width: 240.0, child:\n") && code.contains("SizedBox(width: MediaQuery.sizeOf(context).width * 0.50, child:\n"), "{code}");
        let mut bound = Node::new(Kind::TextField);
        bound.props.width_mode = crate::model::SizeMode::Fixed;
        bind(&mut bound, "width", "value", "Double");
        p.pages[0].root.children = vec![bound, Node::new(Kind::TextField)];
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert_eq!(code.matches("SizedBox(").count(), 1, "{code}");
    }

    /// A TextField from the palette has FlutterFlow's values (69-textfield/01…12) and writes them.
    /// Format 8: an older TextField whose Focus Border Color was unset (exported in Primary then) keeps Primary.
    #[test]
    fn an_older_unset_focus_border_keeps_its_primary() {
        let primary = serde_json::json!({ "Theme": "Primary" });
        let mut full = serde_json::json!({ "kind": "TextField", "props": { "text_field": { "focus_border_color": "None" } } });
        crate::storage::upgrade_to_format_8(&mut full, false);
        assert_eq!(full["props"]["text_field"]["focus_border_color"], primary);
        let mut compact = serde_json::json!({ "kind": "TextField", "props": {} });
        crate::storage::upgrade_to_format_8(&mut compact, true);
        assert_eq!(compact["props"]["text_field"]["focus_border_color"], primary);
        let mut set = serde_json::json!({ "kind": "TextField", "props": { "text_field": { "focus_border_color": { "Theme": "Error" } } } });
        crate::storage::upgrade_to_format_8(&mut set, true);
        assert_eq!(set["props"]["text_field"]["focus_border_color"], serde_json::json!({ "Theme": "Error" }));
    }

    #[test]
    fn the_palette_field_is_flutterflows() {
        let mut p = Project::blank("Palette");
        let mut field = Node::new(Kind::TextField);
        super::palette_defaults(&mut field);
        let id = field.id;
        assert_eq!((field.props.hint().as_str(), field.props.label().as_str(), field.props.width, field.props.border_width(), field.props.text_field().dense), ("TextField", "", 200.0, 1.0, true));
        assert_eq!(crate::widget_specs::text(&field.props, Kind::TextField, "hint.style"), "Label Medium");
        p.pages[0].root.children.push(field);
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        for expected in ["SizedBox(width: 200.0, child:", "labelStyle: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText),", "hintStyle: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText),", "hintText: 'TextField',",
            "enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: Color(0x00000000), width: 1.0), borderRadius: BorderRadius.circular(8.0)),",
            "focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: Color(0x00000000), width: 1.0), borderRadius: BorderRadius.circular(8.0)),",
            "errorBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.error, width: 1.0)", "isDense: true,", "fillColor: context.appColors.secondaryBackground,",
            "cursorColor: context.appColors.primaryText,", "maxLines: 1,"] {
            assert!(code.contains(expected), "{expected}\n{code}");
        }
        assert!(!code.contains("labelText:") && !code.contains("prefixIcon:"), "{code}");
        // Saved and read back.
        let back: Project = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        let n = back.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.hint().as_str(), n.inspector.widget_fields["cursorColor"].value.as_str()), ("TextField", "Primary Text"));
    }

    /// The custom label, hint and error styles keep the whole group (family, weight, styling, spacing, shadows,
    /// overflow), read it back and write it; switched off they are forgotten, on again they start from Body Medium.
    #[test]
    fn the_custom_styles_keep_their_whole_group() {
        use crate::form_kit as kit;
        let mut p = Project::blank("Styles");
        let mut field = Node::new(Kind::TextField);
        super::palette_defaults(&mut field);
        let before = crate::widget_specs::spec_style(&field.props, Kind::TextField, "label");
        assert_eq!((before.style().as_str(), before.color()), ("Label Medium", &crate::model::ColorRef::None));
        let mut after = before.clone();
        after.button_mut().font_family = "Roboto".into();
        after.button_mut().font_weight = 700;
        *after.italic_mut() = true;
        after.button_mut().letter_spacing = 1.5;
        after.button_mut().text_shadows.push([2.0, 2.0, 2.0]);
        after.button_mut().text_shadow_colors.push(crate::model::ColorRef::theme("Secondary Text"));
        *after.color_mut() = crate::model::ColorRef::theme("Primary");
        kit::store_spec_style(&mut field.props, "label", &before, &after);
        let id = field.id;
        p.pages[0].root.children.push(field);
        let back: Project = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        let n = back.pages[0].root.find(id).unwrap();
        assert_eq!(crate::widget_specs::spec_style(&n.props, Kind::TextField, "label"), after);
        let code = crate::codegen::widgets_page_file(&back, &back.pages[0]).text;
        assert!(code.contains("labelStyle: context.appTextStyles.labelMedium.override(color: context.appColors.primary, fontWeight: FontWeight.w700, fontFamily: 'Roboto', fontStyle: FontStyle.italic, letterSpacing: 1.5, shadows: ["), "{code}");
        let mut props = n.props.clone();
        kit::clear_spec_style(&mut props, "label");
        assert!(props.spec.keys().all(|k| !k.starts_with("label.") || k == "label.custom"), "{:?}", props.spec);
    }

    /// The Additional Properties: Password Field and Show Clear Field Icon exclude each other, each one's icon
    /// takes its size and colour; Auto Fill Hint, Update Page On Focus Change, Enabled and the cursor are written.
    #[test]
    fn the_additional_properties_are_written() {
        use crate::bindings::Input;
        use crate::model::VarType;
        let mut p = Project::blank("Additional");
        let mut clear = Node::new(Kind::TextField);
        super::palette_defaults(&mut clear);
        for (k, ty, v) in [("showClearIcon", VarType::Boolean, "true"), ("clearIconSize", VarType::Double, "20"), ("clearIconColor", VarType::String, "Primary"), ("enabled", VarType::Boolean, "false"),
            ("autofillHints", VarType::String, "AutofillHints.email"), ("updateOnFocus", VarType::Boolean, "true"), ("readOnly", VarType::Boolean, "true")] {
            clear.inspector.widget_fields.insert(k.into(), Input::literal(ty, v));
        }
        let layout = super::additional_layout(&clear.props, &clear.inspector.widget_fields);
        let names: Vec<&str> = layout.rows.iter().map(|r| r.0).collect();
        assert!(!names.contains(&"password") && names.contains(&"clear-icon"), "{names:?}");
        let mut password = Node::new(Kind::TextField);
        super::palette_defaults(&mut password);
        *password.props.obscure_mut() = true;
        *password.props.password_toggle_mut() = true;
        password.inspector.widget_fields.insert("passwordIconColor".into(), Input::literal(VarType::String, "Secondary Text"));
        let layout = super::additional_layout(&password.props, &password.inspector.widget_fields);
        let names: Vec<&str> = layout.rows.iter().map(|r| r.0).collect();
        assert!(names.contains(&"password-icon") && names.contains(&"traversal") && !names.contains(&"showClearIcon"), "{names:?}");
        p.pages[0].root.children = vec![clear, password];
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        for expected in ["suffixIcon: IconButton(icon: Icon(Icons.clear, size: 20.0, color: context.appColors.primary,)", "enabled: false,", "autofillHints: [AutofillHints.email],",
            "Focus(onFocusChange: (hasFocus) => safeSetState(() {})", "readOnly: true,", "Icons.visibility_off_outlined, color: context.appColors.secondaryText,)"] {
            assert!(code.contains(expected), "{expected}\n{code}");
        }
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
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(!code.contains("labelText: '',") && code.matches("labelText: ").count() == 1 && code.contains("labelText: name,"), "{code}");
    }
}

/// `code()` lowered (conception § 3.5, step 6): `[SizedBox(width)]` › TextFormField › its InputDecorator
/// (`layout::forms::text_form_field`), showing what was typed in the preview, else Initial Value.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::forms::{self as f, Dart};
    // With its Additional Properties (Enabled off draws the disabled field: 69-textfield/19).
    let dart = crate::inspector::apply_advanced(&code_with(&Gen::new(cx.project), n, false).flat(), n, cx.project);
    let call = Dart::parse(&dart).unwrap_or_default();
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
