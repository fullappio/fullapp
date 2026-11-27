use crate::export::codegen::{Gen, dart_str, edge, focus_border_props, icon};
use crate::core::dart::Call;
use crate::core::model::{ColorRef, Kind, Node, SizeMode, TextAlignment, Trigger, VarType, WidgetProps};
use crate::editor::property::widget_specs::{F, R, h, r};
use serde_json::{Value, json};
use super::text::{BOLD, COLOR, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, LINE_THROUGH, OVERFLOW, SHADOWS, TEXT_ALIGN, THEME_STYLE, UNDERLINE};
use super::{PropSpec, PropType, SpecValue, WidgetSpec, choice_from, choice_value, color_from, color_value, from, spec_prop};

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
    description: "A text input (TextFormField) whose text the page keeps; On Change and On Submit run their actions; a prefix and a suffix icon; Autocomplete's options in a list under it (RawAutocomplete); the Form's rules its validator. Keyboard type, max length, min / max lines, mask, filter and the other Additional Properties are its declared fields (`fields` in get_schema), kept in its spec.",
    props: &PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("textfield-icons", '\u{e819}'),
    value: Some(super::WidgetValue { ty: crate::core::model::VarType::String, initial: Some(super::empty_value), focus: true }),
    triggers: &[crate::core::model::Trigger::OnChanged, crate::core::model::Trigger::OnSubmit, crate::core::model::Trigger::OnFocusChange],
    advanced: super::text_field::ADVANCED,
    bound_switches: &["Filled", "Hint Text", "Read Only"],
    plain_half: &[],
    plain_icon_titles: true,
    unwritten: super::text_field::unwritten,
    dart_new: &[("labelText", "\"\""), ("prefixIcon", "\"\"")],
};

fn new_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    *p.label_mut() = "Label here...".into();
    *p.hint_mut() = "".into();
    p.width_mode = SizeMode::Fill;
    *p.radius_mut() = 8.0;
    *p.border_color_mut() = ColorRef::theme("Alternate");
    *p.border_width_mut() = 2.0;
    *p.fill_mut() = ColorRef::theme("Secondary Background");
    *p.color_mut() = ColorRef::theme("Primary Text");
}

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

pub const OPTIONS_BINDING: &str = "autocomplete_options";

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
    PropSpec { name: "labelText", label: "Label Text", ty: PropType::Text, optional: false, help: "InputDecoration's labelText (binding \"label\": no ⚙ in the panel)", binding: Some("label"),
        fields: &["label"], get: |p| json!(p.label()), set: |p, v| { *p.label_mut() = from("labelText", v)?; Ok(()) }, ff: None, dart: Some("decoration.labelText") },
    bool_prop!("alignLabelWithHint", "Align Label With Hint", "", text_field/text_field_mut.align_label_with_hint).with_ff("textField.inputDecoration.alignLabelWithHintValue").with_dart("decoration.alignLabelWithHint"),
    spec_prop!("customLabelStyle", "Custom Label Style", PropType::Bool, SpecValue::Bool, "label.custom", None, "labelStyle from the three props below while on; null: off (Label Medium)"),
    spec_prop!("labelThemeStyle", "Theme Text Style", PropType::Text, SpecValue::Text, "label.style", None, "with customLabelStyle: a theme text style; null: Label Medium"),
    spec_prop!("labelFontSize", "Font Size", PropType::Number, SpecValue::Number, "label.size", Some("label.size"), "with customLabelStyle; null or \"\": the style's"),
    spec_prop!("labelColor", "Text Color", PropType::Color, SpecValue::Color, "label.color", Some("label.color"), "with customLabelStyle; null or \"\": the style's"),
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
    bool_prop!("obscureText", "Password Field", "a password: the text is hidden", obscure/obscure_mut).with_ff("textField.passwordField"),
    bool_prop!("showPasswordToggle", "Toggle Hide Password Icon", "with obscureText: an eye icon (suffixIcon) shows or hides the text", password_toggle/password_toggle_mut),
    bool_prop!("passwordIconAllowKeyboardTraversal", "Allow Keyboard Traversal", "with showPasswordToggle: the eye icon can take keyboard focus (and then a focus border)", password_icon_traversal/password_icon_traversal_mut).with_ff("textField.passwordIconAllowKeyboardTraversal"),
];

pub(crate) fn field_value(p: &WidgetProps, key: &str) -> String {
    super::field::Fields { kind: Kind::TextField, props: p }.value(key)
}

pub(crate) fn field_on(p: &WidgetProps, key: &str) -> bool { field_value(p, key) == "true" }

pub(crate) fn set_field(p: &mut WidgetProps, key: &str, value: impl Into<String>) {
    super::field::set_value(p, key, value)
}

pub(crate) const BORDER_LIST: [&str; 3] = ["Underline", "Outline", "None"];

fn trailing_icon(p: &WidgetProps) -> Option<&str> {
    p.spec.get("trailing_icon").map(String::as_str).filter(|i| !i.trim().is_empty())
}

fn decoration_icon(name: &str, p: &WidgetProps, prefix: &str) -> String {
    let mut look = String::new();
    let c = crate::editor::property::widget_specs::decode_color(p.spec.get(&format!("{prefix}_color")).map(String::as_str).unwrap_or(""));
    if c != ColorRef::None { look.push_str(&format!(", color: {}", crate::export::codegen::color(&c))); }
    if let Some(s) = p.spec.get(&format!("{prefix}_size")).and_then(|s| s.parse::<f32>().ok()).filter(|s| *s > 0.0) { look.push_str(&format!(", size: {}", crate::export::codegen::dart_f32(s))); }
    format!("Icon({}{look})", icon(name))
}

pub(crate) fn autocomplete_options(spec: &super::field::Spec) -> Vec<String> {
    spec.get("autocompleteOptions").and_then(|v| serde_json::from_str(v).ok()).unwrap_or_else(|| vec!["Option 1".to_string()])
}

pub(crate) fn autocomplete_style(p: &WidgetProps, kind: Kind, prefix: &str) -> WidgetProps {
    let mut s = crate::editor::property::widget_specs::spec_style(p, kind, prefix);
    if s.style().is_empty() { *s.style_mut() = "Body Medium".into(); }
    s
}

pub(crate) const KEYBOARD: &[(&str, &str)] = &[("text", "Text"), ("multiline", "Multiline"), ("number", "Number"), ("numberWithOptions(decimal: true)", "Number (with decimal)"),
    ("numberWithOptions(signed: true, decimal: true)", "Number (+/- and decimal)"), ("phone", "Phone"), ("datetime", "Date Time"), ("emailAddress", "Email Address"),
    ("url", "URL"), ("visiblePassword", "Visible Password"), ("name", "Name"), ("streetAddress", "Street Address"), ("none", "None")];

pub(crate) const MASKS: &[(&str, &str)] = &[("", "None"), ("+# (###) ###-##-##", "+# (###) ###-##-##"), ("(###) ###-####", "(###) ###-####"), ("##.##.####", "##.##.####"), ("##/##/####", "##/##/####"), ("custom", "Custom")];

pub(crate) const FILTERS: &[(&str, &str)] = &[("", "None"), ("[a-zA-Z0-9]", "Alphanumeric"), ("[0-9]", "Digits"), ("[a-zA-Z]", "English Letters"), ("custom", "Custom Regexp")];

pub(crate) const CAPITALIZATION: &[(&str, &str)] = &[("none", "None"), ("words", "Words"), ("sentences", "Sentences"), ("characters", "Characters")];

pub(crate) const SUBMIT: &[(&str, &str)] = &[("", "None"), ("done", "Done"), ("next", "Next"), ("previous", "Previous"), ("send", "Send"), ("search", "Search"), ("go", "Go")];

pub(crate) const ENFORCEMENT: &[(&str, &str)] = &[("none", "Not Enforced"), ("enforced", "Enforced")];

pub(crate) const AUTOFILL: &[(&str, &str)] = &[("AutofillHints.email", "Email"), ("AutofillHints.name", "Name"), ("AutofillHints.username", "Username"), ("AutofillHints.password", "Password"),
    ("AutofillHints.newPassword", "New Password"), ("AutofillHints.telephoneNumber", "Telephone Number"), ("AutofillHints.streetAddressLine1", "Street Address"),
    ("AutofillHints.postalCode", "Postal Code"), ("AutofillHints.oneTimeCode", "One Time Code")];

pub(crate) struct AdditionalLayout { pub(crate) rows: Vec<(&'static str, f32)>, pub(crate) end: f32 }

pub fn code(g: &Gen, n: &Node) -> Call {
    code_with(g, n, true)
}

pub(crate) fn code_with(g: &Gen, n: &Node, autocomplete: bool) -> Call {
    let p = &n.props;
    let auto = autocomplete && field_on(&n.props, "autocomplete");
    let mut call = Call::new("TextFormField");
    if n.flows.iter().any(|f| f.trigger == Trigger::OnSubmit) {
        let body = g.callback_body(n, &[Trigger::OnSubmit], "value");
        call = call.inline(format!("onFieldSubmitted: (value) async {{\n{body}}}"));
    }
    let visible = format!("(_values['{}_visibility'] as bool? ?? false)", n.id);
    let eye = p.obscure() && p.password_toggle();
    let changed = g.callback_body(n, &[Trigger::OnChanged, Trigger::OnSelected, Trigger::OnToggledOn, Trigger::OnToggledOff], "v");
    let fields = super::field::of(n);
    let keep = format!("safeSetState(() {{ _values['{}'] = v; }});", n.id);
    let changed = match fields.get("updateOnChange").map(|i| i.value.trim() == "true") {
        Some(false) if fields.get("updateOnChange").is_some_and(|i| i.variable.is_none()) => changed.replacen(&keep, &format!("_values['{}'] = v;", n.id), 1),
        Some(true) => match field_value(p, "updateDelay").trim().parse::<f32>().ok().filter(|ms| ms.is_finite() && *ms > 0.0) {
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
    let initial = crate::core::bindings::dart_value(g.project, p, "value").unwrap_or_else(|| dart_str(&p.text_field().initial_value));
    let field = call.arg_if(crate::action::export::text_field_is_reset(g.project, n.id), "key", || format!("ValueKey('{}-${{_values['{}#'] ?? 0}}')", n.id, n.id))
        .arg_if(!auto, "initialValue", || format!("(_values['{}'] ?? {initial}).toString()", n.id))
        .arg_if(auto, "controller", || "controller".into())
        .arg("focusNode", format!("_focus['{}']", n.id))
        .arg_callback("onChanged", "(v) async {".into(), changed.lines().map(String::from).collect())
        .arg("obscureText", if eye { format!("!{visible}") } else { p.obscure().to_string() })
        .arg_call("decoration", decoration(g, n, eye.then_some(visible.as_str())))
        .arg("style", g.text_style_code(p, &base))
        .arg_if(align.is_some(), "textAlign", || align.unwrap_or_default().to_string());
    let field = match crate::editor::property::form_validation::rule_of(g.project, n.id).and_then(|r| crate::editor::property::form_validation::validator_code(&r)) {
        Some(v) => field.arg("validator", v),
        None => field,
    };
    let field = if field_on(p, "updateOnFocus") {
        Call::new("Focus").inline("onFocusChange: (hasFocus) => safeSetState(() {})".to_string()).child_inline(field)
    } else { field };
    let field = if auto { autocomplete_code(g, n, &initial, field) } else { field };
    match g.dimension(p, "width", p.width_mode, p.width) {
        Some(w) if p.width_mode == SizeMode::Fixed && !p.bindings.contains_key("width") => Call::new("SizedBox").inline(format!("width: {w}")).child_inline(field),
        _ => field,
    }
}

fn autocomplete_code(g: &Gen, n: &Node, initial: &str, field: Call) -> Call {
    let p = &n.props;
    let id = n.id;
    let fields = &n.props;
    let controller = format!("(_values['{id}_controller${{_values['{id}#'] ?? 0}}'] ??= TextEditingController(text: (_values['{id}'] ?? {initial}).toString())) as TextEditingController");
    let options = match crate::core::bindings::dart_value(g.project, p, OPTIONS_BINDING) {
        Some(v) => format!("(({v}) as List? ?? []).map((e) => e.toString())"),
        None => format!("<String>[{}]", autocomplete_options(&fields.spec).iter().map(|o| dart_str(o)).collect::<Vec<_>>().join(", ")),
    };
    let number = |key: &str, default: f32| crate::export::codegen::dart_f32(field_value(fields, key).parse::<f32>().unwrap_or(default));
    let colour = |key: &str, default: &str| {
        let c = crate::editor::property::widget_specs::decode_color(&fields.spec.get(key).cloned().unwrap_or_else(|| default.into()));
        crate::export::codegen::color(&c)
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
    let body: crate::core::dart::Block = lines.into_iter().map(|(level, line)| (level.checked_sub(1), line)).collect();
    Call::new("RawAutocomplete<String>")
        .inline(format!("textEditingController: {controller}"))
        .inline(format!("focusNode: _focus[\"{id}\"]"))
        .inline(format!("optionsBuilder: (textEditingValue) {{ if (textEditingValue.text == '') {{ return const Iterable<String>.empty(); }} return {options}.where((option) => option.toLowerCase().contains(textEditingValue.text.toLowerCase())); }}"))
        .inline(view)
        .inline(format!("onSelected: (selection) {{ safeSetState(() => _values['{id}'] = selection); FocusScope.of(context).unfocus(); }}"))
        .function("fieldViewBuilder: (context, controller, focusNode, onFieldSubmitted)", body)
}

fn custom_style_code(g: &Gen, p: &WidgetProps, k: Kind, prefix: &str) -> String {
    let mut s = crate::editor::property::widget_specs::spec_style(p, k, prefix);
    if *s.color() == ColorRef::None && !s.bindings.contains_key("color") && s.style().starts_with("Label") {
        *s.color_mut() = crate::editor::property::widget_specs::style_color(s.style());
    }
    g.text_style_code(&s, s.style())
}

fn icon_look(n: &Node, size: &str, color: &str) -> String {
    let fields = super::field::of(n);
    let mut out = String::new();
    if let Some(v) = fields.get(size).and_then(|i| i.value.parse::<f32>().ok()) { out.push_str(&format!(" size: {},", crate::export::codegen::dart_f32(v))); }
    let c = crate::editor::property::widget_specs::decode_color(&fields.get(color).map(|i| i.value.clone()).unwrap_or_default());
    if c != ColorRef::None { out.push_str(&format!(" color: {},", crate::export::codegen::color(&c))); }
    out
}

fn decoration(g: &Gen, n: &Node, visible: Option<&str>) -> Call {
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let tf = p.text_field();
    let mut call = Call::new("InputDecoration");
    let suffix_free = visible.is_none() && !field_on(&n.props, "showClearIcon");
    if let Some(visible) = visible {
        let flip = format!("() async {{ safeSetState(() => _values['{}_visibility'] = !{visible}); }}", n.id);
        let eye = format!("Icon({visible} ? Icons.visibility_outlined : Icons.visibility_off_outlined,{})", icon_look(n, "passwordIconSize", "passwordIconColor"));
        let icon = match n.inspector.focus_border.as_ref().filter(|_| crate::editor::property::inspector::shows_focus_border(n)) {
            Some(focus) => Call::new(g.names.focus_indicator).arg("onTap", flip).arg_block(focus_border_props(g.names, focus).into_iter().map(|line| (Some(0), line)).collect()),
            None => Call::new("InkWell").arg("onTap", flip).arg("focusNode", format!("FocusNode(skipTraversal: !({}))", p.password_icon_traversal())),
        };
        call = call.arg_call("suffixIcon", icon.arg("child", eye));
    } else if field_on(&n.props, "showClearIcon") {
        call = call.arg("suffixIcon", format!("IconButton(icon: Icon(Icons.clear,{}), onPressed: () => safeSetState(() => _values['{}'] = ''),)", icon_look(n, "clearIconSize", "clearIconColor"), n.id));
    }
    let custom = |prefix: &str| ws::on(p, k, &format!("{prefix}.custom")).then(|| custom_style_code(g, p, k, prefix));
    let width = g.number(p, "border_width", p.border_width());
    let radius = g.radius_code(p);
    let border = |color: String| match tf.border_type.as_str() {
        "None" => "InputBorder.none".to_string(),
        "Underline" => format!("UnderlineInputBorder(borderSide: BorderSide(color: {color}, width: {width:.1}), borderRadius: {radius})"),
        _ => format!("OutlineInputBorder(borderSide: BorderSide(color: {color}, width: {width:.1}), borderRadius: {radius})"),
    };
    let side = |key: &str, c: &ColorRef| if *c == ColorRef::None && !p.bindings.contains_key(key) { "Color(0x00000000)".to_string() } else { g.bound_color(p, key, c) };
    let focus = side("focus_border_color", &tf.focus_border_color);
    let error = (tf.error_border_color != ColorRef::None).then(|| border(g.bound_color(p, "error_border_color", &tf.error_border_color)));
    call.arg_if(!p.label().is_empty() || p.bindings.contains_key("label"), "labelText", || g.bound_text(p, "label", p.label()))
        .arg_if(custom("label").is_some(), "labelStyle", || custom("label").unwrap_or_default())
        .arg_if(custom("hint").is_some(), "hintStyle", || custom("hint").unwrap_or_default())
        .arg_if(custom("error").is_some(), "errorStyle", || custom("error").unwrap_or_default())
        .arg_if(!p.hint().is_empty() || p.bindings.contains_key("hint"), "hintText", || g.bound_text(p, "hint", p.hint()))
        .arg_if((!p.label().is_empty() || p.bindings.contains_key("label")) && (!p.hint().is_empty() || p.bindings.contains_key("hint")), "floatingLabelBehavior", || "FloatingLabelBehavior.always".into())
        .arg("enabledBorder", border(side("border_color", p.border_color())))
        .arg("focusedBorder", border(focus))
        .arg_if(error.is_some(), "errorBorder", || error.clone().unwrap_or_default())
        .arg_if(error.is_some(), "focusedErrorBorder", || error.clone().unwrap_or_default())
        .arg_if(tf.hover_color != ColorRef::None, "hoverColor", || g.bound_color(p, "hover_color", &tf.hover_color))
        .arg_if(tf.content_padding.iter().any(|v| *v > 0.0), "contentPadding", || edge(&tf.content_padding))
        .arg_if(tf.dense || p.bindings.contains_key("dense"), "isDense", || crate::core::bindings::dart_value(g.project, p, "dense").unwrap_or_else(|| "true".into()))
        .arg_if(tf.align_label_with_hint || p.bindings.contains_key("align_label_with_hint"), "alignLabelWithHint", || crate::core::bindings::dart_value(g.project, p, "align_label_with_hint").unwrap_or_else(|| "true".into()))
        .arg("filled", crate::core::bindings::dart_value(g.project, p, "filled").unwrap_or_else(|| (!tf.not_filled).to_string()))
        .arg("fillColor", g.bound_color(p, "fill", p.fill()))
        .arg_if(!p.icon().is_empty() && p.icon() != "star", "prefixIcon", || decoration_icon(p.icon(), p, "prefix"))
        .arg_if(suffix_free && trailing_icon(p).is_some(), "suffixIcon", || decoration_icon(trailing_icon(p).unwrap_or_default(), p, "trailing"))
}

pub(crate) const ADVANCED: &[super::Field] = {
    use super::Field;
    use VarType::*;
    &[
        Field::new("enabled", "Enabled", Boolean, "true", &[], "").with_ff("textField.enabledValue"),
        Field::new("showClearIcon", "Show Clear Field Icon", Boolean, "false", &[], "special").with_ff("textField.showClearButton"),
        Field::new("autofocus", "Autofocus", Boolean, "false", &[], "").with_ff("textField.autofocusValue"),
        Field::new("enableInteractiveSelection", "Enable Interactive Selection", Boolean, "true", &[], "").with_ff("textField.enableInteractiveSelection"),
        Field::new("autocomplete", "Autocomplete", Boolean, "false", &[], "special"),
        Field::new("autofillHints", "Auto Fill Hint", String, "", &["|None","AutofillHints.name|Name","AutofillHints.email|Email","AutofillHints.username|Username","AutofillHints.password|Password","AutofillHints.newPassword|New Password","AutofillHints.telephoneNumber|Telephone Number","AutofillHints.streetAddressLine1|Street Address","AutofillHints.postalCode|Postal Code","AutofillHints.oneTimeCode|One Time Code"], "list"),
        Field::new("readOnly", "Read Only", Boolean, "false", &[], "").with_ff("textField.readOnlyValue"),
        Field::new("cursorColor", "Cursor Color", String, "Primary Text", &[], "special"),
        Field::new("keyboardType", "Keyboard Type", String, "text", &["text|Text","multiline|Multiline","number|Number","numberWithOptions(decimal: true)|Number (with decimal)","numberWithOptions(signed: true, decimal: true)|Number (+/- and decimal)","phone|Phone","datetime|Date Time","emailAddress|Email Address","url|URL","visiblePassword|Visible Password","name|Name","streetAddress|Street Address","none|None"], "TextInputType"),
        Field::new("mask", "Mask", String, "", &["|None","+# (###) ###-##-##|+# (###) ###-##-##","(###) ###-####|(###) ###-####","##.##.####|##.##.####","##/##/####|##/##/####","custom|Custom"], "special"),
        Field::new("filter", "Filter", String, "", &["|None","[a-zA-Z0-9]|Alphanumeric","[0-9]|Digits","[a-zA-Z]|English Letters","custom|Custom Regexp"], "special"),
        Field::new("textCapitalization", "Capitalization", String, "none", &["none|None","words|Words","sentences|Sentences","characters|Characters"], "TextCapitalization"),
        Field::new("textInputAction", "Submit Type", String, "", &["|None","done|Done","next|Next","previous|Previous","send|Send","search|Search","go|Go"], "TextInputAction"),
        Field::new("maxLength", "Max Length", Integer, "0", &[], ""),
        Field::new("maxLengthEnforcement", "Max Length Enforcement", String, "", &["|Unset","none|Not Enforced","enforced|Enforced"], "MaxLengthEnforcement"),
        Field::new("hideCounter", "Hide Max Length Counter", Boolean, "false", &[], "special").with_ff("textField.hideMaxLengthCounter"),
        Field::new("minLines", "Min Lines", Integer, "1", &[], "").with_ff("textField.minLinesValue"),
        Field::new("maxLines", "Max Lines", Integer, "1", &[], "").with_ff("textField.maxLinesValue"),
        Field::own("updateOnChange", "Update Page On Text Change", Boolean, "false").with_ff("textField.setStateOnChanged"),
        Field::own("updateDelay", "Update Delay (ms)", Double, ""),
        Field::own("updateOnFocus", "Update Page On Focus Change", Boolean, "false").with_ff("textField.setStateOnFocusChanged"),
        Field::own("autocompleteOptions", "Autocomplete Options", String, ""),
        Field::own("autocompleteOption", "Autocomplete Option", String, ""),
        Field::own("autocompleteHeight", "Autocomplete Height", Double, ""),
        Field::own("autocompleteElevation", "Autocomplete Elevation", Double, ""),
        Field::own("autocompleteColor", "Autocomplete Background Color", String, ""),
        Field::own("autocompleteHighlightColor", "Autocomplete Highlight Color", String, ""),
        Field::own("passwordIconSize", "Toggle Hide Password Icon Size", Double, ""),
        Field::own("passwordIconColor", "Toggle Hide Password Icon Color", String, ""),
        Field::own("clearIconSize", "Clear Field Icon Size", Double, ""),
        Field::own("clearIconColor", "Clear Field Icon Color", String, ""),
    ]
};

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
    n.props.spec.insert("maxLines".into(), "1".into());
    n.props.spec.insert("cursorColor".into(), "Primary Text".into());
}

pub(crate) fn special_argument(key: &str, value: &str, _code: &mut String) -> Option<String> {
    match key {
        "hideCounter" if value == "true" => Some("buildCounter: (context, {required currentLength, required isFocused, maxLength}) => null,".into()),
        "filter" if !value.is_empty() && value != "custom" => Some(format!("inputFormatters: [FilteringTextInputFormatter.allow(RegExp('{value}'))],")),
        "mask" if !value.is_empty() && value != "custom" => Some(format!("inputFormatters: [MaskTextInputFormatter(mask: '{value}')],")),
        "cursorColor" if !value.is_empty() => Some(format!("cursorColor: {},", crate::export::codegen::color(&crate::editor::property::widget_specs::decode_color(value)))),
        _ => None,
    }
}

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

pub(crate) fn insert_advanced(code: &str, id: u64, arguments: &str) -> String {
    let Some(marker) = code.find(&format!("focusNode: _focus['{id}']")) else { return code.into() };
    let field = code[..marker].rmatch_indices("TextFormField(").map(|(i, _)| i + "TextFormField".len())
        .find(|&open| crate::editor::property::inspector::closing_paren(code, open).is_some_and(|close| close > marker));
    match field {
        Some(open) => crate::editor::property::inspector::insert_at_close(code, open, arguments),
        None => code.into(),
    }
}

pub fn unwritten(n: &crate::core::model::Node, setting: &str) -> Option<&'static str> {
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
