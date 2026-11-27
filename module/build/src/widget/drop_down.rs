use crate::export::codegen::{Gen, color, dart_str, edge};
use crate::core::dart::Call;
use crate::core::model::{ColorRef, Kind, Node, SizeMode, Trigger};
use crate::editor::property::widget_specs::{F, R, h, head, r};
use serde_json::json;
use super::text::{BOLD, COLOR, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, LINE_THROUGH, OVERFLOW, SHADOWS, THEME_STYLE, UNDERLINE};
use super::{PropSpec, PropType, SpecValue, WidgetSpec, from, options, set_spec_lines, spec_lines, spec_prop};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::DropDown,
    label: "DropDown",
    new: new_props,
    children: Vec::new,
    dropped: super::drop_down::palette_defaults,
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: ROWS,
    title: None,
    packages: &["dropdown_button2"],
    stored: &[],
    description: "A dropdown menu of options, exported as FlutterFlow's dropdown («drop_down», on the dropdown_button2 package: the menu under the field with Fix Position, its height limit and offset, search, multi select) whose choice the page keeps; its On Selected actions run when one is picked. The options can come from a list variable (binding \"options\").",
    props: &PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e918}'),
    value: Some(super::WidgetValue { ty: crate::core::model::VarType::String, initial: Some(super::empty_value), focus: false }),
    triggers: &[crate::core::model::Trigger::OnSelected],
    advanced: &[],
    bound_switches: &["Hides Underline", "Hint Text"],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    *p.options_mut() = vec!["Option 1".into(), "Option 2".into(), "Option 3".into()];
    *p.hint_mut() = "Select...".into();
    p.width = 200.0;
    p.width_mode = SizeMode::Fixed;
    *p.radius_mut() = 8.0;
    *p.border_color_mut() = ColorRef::theme("Alternate");
    *p.fill_mut() = ColorRef::theme("Secondary Background");
    *p.color_mut() = ColorRef::theme("Primary Text");
}

pub(crate) static ROWS: &[R] = &[
    head("DropDown Multi Select"),
    r("Allow Multi Select", "multi", F::Switch(false)),
    head("DropDown Search"),
    r("Is Searchable", "search", F::Switch(false)),
    r("Search Hint Text", "search_hint", F::Text("Search...")).when("search"),
    r("Max Height", "max_h", F::Opt),
    h("Fill Color", "fill", F::Color("Secondary Background")), h("Menu Elevation", "elevation", F::Num(2.0)),
    h("Border Width", "border_w", F::Num(0.0)), h("Focus Border Color", "focus_border", F::Color("")),
    r("Hides Underline", "hides_underline", F::Switch(false)),
    r("Fix Position", "fix_position", F::Switch(false)),
    h("Horizontal", "offset_x", F::Opt), h("Vertical", "offset_y", F::Opt),
    r("Icon", "icon", F::Icon("keyboard_arrow_down_rounded")),
    h("Icon Size", "icon_size", F::Num(24.0)), h("Icon Color", "icon_color", F::Color("Secondary Text")),
    r("Label Text", "label_text", F::Text("")),
    r("Theme Text Style", "label.style", F::Style("Label Medium")),
    h("Font Size", "label.size", F::Opt), h("Text Color", "label.color", F::Color("")),
];

static PROPS: [PropSpec; 40] = [
    options::OPTIONS,
    spec_prop!("showOptionLabels", "Add Option Labels", PropType::Bool, SpecValue::Bool, "option_labels", None, "optionLabels is written while on; null: off"),
    PropSpec { name: "optionLabels", label: "Option N Label", ty: PropType::Object, optional: true,
        help: "Flutter's optionLabels: the text shown for each option, in order (exported while showOptionLabels is on); null: never written",
        binding: None, fields: &["spec.option_label_list"],
        get: |p| spec_lines(p, "option_label_list"), set: |p, v| set_spec_lines(p, "option_label_list", "optionLabels", v), ff: None, dart: None },
    PropSpec { name: "initialOption", label: "Initial Option Value", ty: PropType::Text, optional: false, help: "the option chosen at the start; empty for none",
        binding: Some("initial_option"), fields: &["form.initial_option"],
        get: |p| json!(p.form().initial_option), set: |p, v| { p.form_mut().initial_option = from("initialOption", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "hintText", label: "Hint Text", ty: PropType::Text, optional: false, help: "shown while nothing is chosen", binding: Some("hint"), fields: &["hint"],
        get: |p| json!(p.hint()), set: |p, v| { *p.hint_mut() = from("hintText", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "disabled", label: "Disable Dropdown", ty: PropType::Bool, optional: false, help: "", binding: None, fields: &["form.disabled"],
        get: |p| json!(p.form().disabled), set: |p, v| { p.form_mut().disabled = from("disabled", v)?; Ok(()) }, ff: None, dart: None },
    spec_prop!("multiSelect", "Allow Multi Select", PropType::Bool, SpecValue::Bool, "multi", None, "several options can be chosen (onMultiChanged); null: off").with_ff("dropDown.isMultiSelect"),
    spec_prop!("searchable", "Is Searchable", PropType::Bool, SpecValue::Bool, "search", None, "a search field in the menu; null: off").with_ff("dropDown.isSearchable"),
    spec_prop!("searchHintText", "Search Hint Text", PropType::Text, SpecValue::Text, "search_hint", Some("search_hint"), "with searchable; null: \"Search...\"").with_ff("dropDown.searchHintText.textValue"),
    spec_prop!("maxHeight", "Max Height", PropType::Number, SpecValue::Number, "max_h", Some("max_height"), "the menu's height limit (in % of the screen's height with maxHeightUnit); null or \"\": none"),
    THEME_STYLE_PROP,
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
    SHADOWS,
    PropSpec { help: "the options' text overflow (textOverflow)", ..OVERFLOW },
    spec_prop!("fillColor", "Fill Color", PropType::Color, SpecValue::Color, "fill", Some("fill"), "\"\": transparent; null: the stored fill (Secondary Background)").with_ff("dropDown.fillColorValue"),
    spec_prop!("menuElevation", "Menu Elevation", PropType::Number, SpecValue::Number, "elevation", Some("elevation"), "Flutter's elevation: the open menu's shadow; null: 2").with_ff("dropDown.elevationValue"),
    PropSpec { name: "borderColor", label: "Border Color", ty: PropType::Color, optional: true, help: "", binding: Some("border_color"), fields: &["border_color"],
        get: |p| super::color_value(p.border_color()), set: |p, v| { *p.border_color_mut() = super::color_from("borderColor", v)?; Ok(()) }, ff: Some("dropDown.borderColorValue"), dart: None },
    spec_prop!("borderWidth", "Border Width", PropType::Number, SpecValue::Number, "border_w", Some("border_w"), "null: 0").with_ff("dropDown.borderWidthValue"),
    PropSpec { name: "borderRadius", label: "Border Radius", ty: PropType::Number, optional: false, help: "", binding: Some("radius"), fields: &["radius"],
        get: |p| json!(p.radius()), set: |p, v| { *p.radius_mut() = from("borderRadius", v)?; Ok(()) }, ff: Some("dropDown.borderRadiusValue"), dart: None },
    spec_prop!("focusBorderColor", "Focus Border Color", PropType::Color, SpecValue::Color, "focus_border", Some("focus_border"), "the border while focused; null or \"\": none").with_ff("dropDown.focusBorderColorValue"),
    spec_prop!("margin", "Margin", PropType::Object, SpecValue::Padding, "margin", None, "[start, top, end, bottom] inside the field; null: [12, 0, 12, 0]"),
    spec_prop!("hidesUnderline", "Hides Underline", PropType::Bool, SpecValue::Bool, "hides_underline", Some("hides_underline"), "null: off").with_ff("dropDown.hidesUnderlineValue"),
    spec_prop!("fixPosition", "Fix Position", PropType::Bool, SpecValue::Bool, "fix_position", None, "the menu opens under the field (Flutter's isOverButton: false); null: off").with_ff("dropDown.fixPosition"),
    spec_prop!("menuOffsetX", "Horizontal", PropType::Number, SpecValue::Number, "offset_x", Some("offset_x"), "Flutter's menuOffset dx; null: 0"),
    spec_prop!("menuOffsetY", "Vertical", PropType::Number, SpecValue::Number, "offset_y", Some("offset_y"), "Flutter's menuOffset dy; null: 0"),
    spec_prop!("dropdownIcon", "Icon", PropType::Text, SpecValue::Text, "icon", Some("icon"), "Flutter's icon: a Material icon name; \"\" for none; null: keyboard_arrow_down_rounded (a String variable on it keeps the icon)").with_ff("dropDown.iconValue.inputValue.iconDataValue.inputValue"),
    spec_prop!("iconSize", "Icon Size", PropType::Number, SpecValue::Number, "icon_size", Some("icon_size"), "null: 24").with_ff("dropDown.iconValue.inputValue.sizeValue"),
    spec_prop!("iconColor", "Icon Color", PropType::Color, SpecValue::Color, "icon_color", Some("icon_color"), "null: Secondary Text; \"\": Secondary Text").with_ff("dropDown.iconValue.inputValue.colorValue"),
    spec_prop!("labelText", "Label Text", PropType::Text, SpecValue::Text, "label_text", Some("label_text"),
        "the field's label (labelText) while Fix Position is off; null or \"\": none"),
    spec_prop!("labelThemeStyle", "Label Theme Text Style", PropType::Text, SpecValue::Text, "label.style", None,
        "the label's theme text style (labelTextStyle, with the label's Font Size / Text Color…); null: Label Medium"),
    PropSpec { name: "maxHeightUnit", label: "Max Height (%)", ty: PropType::Choice(&["%"]), optional: true, help: "\"%\": Max Height in % of the screen's height; null: pixels",
        binding: None, fields: &["spec.max_h_unit"],
        get: |p| p.spec.get("max_h_unit").map_or(serde_json::Value::Null, |u| json!(u)),
        set: |p, v| {
            match from::<Option<String>>("maxHeightUnit", v)? {
                Some(u) => { p.spec.insert("max_h_unit".into(), u); }
                None => { p.spec.remove("max_h_unit"); }
            }
            Ok(())
        }, ff: None, dart: None },
];

const THEME_STYLE_PROP: PropSpec = PropSpec { help: "a theme text style; empty for Body Medium", ..THEME_STYLE };

pub(crate) fn labels_on(p: &crate::core::model::WidgetProps) -> bool { p.spec.get("option_labels").is_some_and(|v| v == "true") }

pub(crate) const DATA_TYPES: [&str; 3] = ["String", "Integer", "Double"];

pub(crate) fn writes_label(p: &crate::core::model::WidgetProps) -> bool {
    use crate::editor::property::widget_specs as ws;
    !ws::on(p, Kind::DropDown, "fix_position")
        && (!ws::text(p, Kind::DropDown, "label_text").trim().is_empty() || p.bindings.keys().any(|k| k == "label_text" || k.starts_with("label.")))
}

fn label_style_code(g: &Gen, p: &crate::core::model::WidgetProps) -> String {
    let mut s = crate::editor::property::widget_specs::spec_style(p, Kind::DropDown, "label");
    if *s.color() == ColorRef::None && !s.bindings.contains_key("color") && s.style().starts_with("Label") { *s.color_mut() = crate::editor::property::widget_specs::style_color(s.style()); }
    let style = if s.style().is_empty() { "Label Medium".to_string() } else { s.style().clone() };
    g.text_style_code(&s, &style)
}

pub(crate) const DD_KEYS: crate::editor::property::widget_specs::StyleKeys = crate::editor::property::widget_specs::StyleKeys { size: "font_size", color: "text_color", line_height: "line_height", letter_spacing: "letter_spacing" };

pub fn palette_defaults(n: &mut Node) {
    let p = &mut n.props;
    p.height_mode = SizeMode::Fixed;
    p.height = 40.0;
    *p.border_color_mut() = ColorRef::Custom([0, 0, 0, 0]);
    p.spec.insert("border_w".into(), "0".into());
    p.spec.insert("hides_underline".into(), "true".into());
    p.spec.insert("fix_position".into(), "true".into());
}

pub(crate) fn code(g: &Gen, n: &Node) -> Call {
    let call = full_code(g, n);
    match g.dimension(&n.props, "height", n.props.height_mode, n.props.height) {
        Some(h) if n.props.height_mode == SizeMode::Fixed => Call::new("SizedBox").inline(format!("height: {h}")).child_open(call),
        _ => call,
    }
}

pub(crate) fn full_code(g: &Gen, n: &Node) -> Call {
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let bound = |key: &str| p.bindings.contains_key(key);
    let (head, body) = options::on_changed(g, n);
    let fill = if p.spec.contains_key("fill") { g.spec_color(p, k, "fill").unwrap_or_else(|| "Colors.transparent".into()) } else { g.bound_color(p, "fill", p.fill()) };
    let margin = if p.spec.contains_key("margin") { ws::pad(p, k, "margin") } else { [12.0, 0.0, 12.0, 0.0] };
    let icon_name = ws::text(p, k, "icon");
    let offset = ws::opt(p, k, "offset_x").is_some() || ws::opt(p, k, "offset_y").is_some();
    let multi = ws::on(p, k, "multi");
    let width = g.dimension(p, "width", p.width_mode, p.width);
    let max_height = if bound("max_height") { Some(g.number(p, "max_height", 0.0).to_string()) } else {
        ws::opt(p, k, "max_h").map(|v| if p.spec.get("max_h_unit").is_some_and(|u| u == "%") { format!("MediaQuery.sizeOf(context).height * {:.2}", v / 100.0) } else { format!("{v:.1}") })
    };
    let menu_offset = if bound("offset_x") || bound("offset_y") {
        format!("Offset({:.1}, {:.1})", g.number(p, "offset_x", ws::opt(p, k, "offset_x").unwrap_or(0.0)), g.number(p, "offset_y", ws::opt(p, k, "offset_y").unwrap_or(0.0)))
    } else {
        format!("const Offset({:.1}, {:.1})", ws::opt(p, k, "offset_x").unwrap_or(0.0), ws::opt(p, k, "offset_y").unwrap_or(0.0))
    };
    let multi_changed = g.callback_body(n, &[Trigger::OnChanged, Trigger::OnSelected, Trigger::OnToggledOn, Trigger::OnToggledOff], "vals");
    let multi_actions = multi_changed.lines().count() > 1;
    let mut c = Call::new(&g.names.apply("«drop_down»<String>"))
        .arg("options", options::options_code(g, p, &written(g, p)))
        .arg_callback("onChanged", head, body)
        .arg_if(width.is_some(), "width", || width.clone().unwrap_or_default())
        .arg("hintText", g.bound_text(p, "hint", p.hint()))
        .arg("fillColor", fill)
        .arg("borderColor", g.bound_color(p, "border_color", p.border_color()))
        .arg("borderRadius", format!("{:.1}", g.number(p, "radius", p.radius())))
        .arg_if(!p.form().initial_option.trim().is_empty() || bound("initial_option"), "initialOption", || {
            crate::core::bindings::dart_value(g.project, p, "initial_option").unwrap_or_else(|| dart_str(p.form().initial_option.trim()))
        })
        .arg_if(p.form().disabled, "disabled", || "true".into())
        .arg_if(multi, "multiSelect", || "true".into())
        .arg_if(multi && !multi_actions, "onMultiChanged", || format!("(vals) => safeSetState(() {{ _values['{}'] = vals; }})", n.id));
    if multi && multi_actions {
        c = c.arg_callback("onMultiChanged", "(vals) async {".into(), multi_changed.lines().map(String::from).collect());
    }
    c
        .arg_if(ws::on(p, k, "search"), "searchable", || format!("true, searchHintText: {}", g.spec_text(p, k, "search_hint")))
        .arg_if(max_height.is_some(), "maxHeight", || max_height.clone().unwrap_or_default())
        .arg("elevation", format!("{:.1}", g.number(p, "elevation", ws::num(p, k, "elevation"))))
        .arg("borderWidth", format!("{:.1}", g.number(p, "border_w", ws::num(p, k, "border_w"))))
        .arg("margin", edge(&margin))
        .arg_if(ws::on(p, k, "hides_underline") || bound("hides_underline"), "hidesUnderline", || g.spec_on(p, k, "hides_underline"))
        .arg_if(ws::on(p, k, "fix_position"), "isOverButton", || "false".into())
        .arg_if(g.spec_color(p, k, "focus_border").is_some(), "focusBorderColor", || g.spec_color(p, k, "focus_border").unwrap_or_default())
        .arg_if(offset || bound("offset_x") || bound("offset_y"), "menuOffset", || menu_offset.clone())
        .arg_if(!icon_name.is_empty(), "icon", || format!("Icon({}, color: {}, size: {:.1})", g.bound_icon(p, "icon", &icon_name), g.spec_color(p, k, "icon_color").unwrap_or_else(|| color(&ColorRef::theme("Secondary Text"))), g.number(p, "icon_size", ws::num(p, k, "icon_size"))))
        .arg_if(p.spec.get("option_labels").is_some_and(|v| v == "true"), "optionLabels", || {
            let labels: Vec<String> = p.spec.get("option_label_list").map(|s| s.split('\n').map(|l| g.text(l)).collect()).unwrap_or_default();
            format!("[{}]", labels.join(", "))
        })
        .arg_if(p.text_overflow().is_some(), "textOverflow", || p.text_overflow().map(|m| m.dart()).unwrap_or_default().to_string())
        .arg_if(writes_label(p), "labelText", || g.spec_text(p, k, "label_text"))
        .arg_if(writes_label(p), "labelTextStyle", || label_style_code(g, p))
        .arg("textStyle", g.text_style_code(&text_props(g, p), if p.style().is_empty() { "Body Medium" } else { p.style() }))
}

fn text_props(g: &Gen, p: &crate::core::model::WidgetProps) -> crate::core::model::WidgetProps {
    let mut look = p.clone();
    if let Some(b) = p.bindings.get("text_color").filter(|_| !p.bindings.contains_key("color")) { look.bindings.insert("color".into(), b.clone()); }
    if look.button().font_family == "Primary Family" { look.button_mut().font_family = g.project.theme.heading_font.clone(); }
    look
}

fn written(g: &Gen, p: &crate::core::model::WidgetProps) -> Vec<String> {
    if p.spec.get("option_labels").is_some_and(|v| v == "true") {
        return p.options().iter().enumerate().map(|(i, o)| crate::core::bindings::dart_value(g.project, p, &format!("option_{i}")).unwrap_or_else(|| crate::export::codegen::state_literal(crate::core::model::VarType::String, o))).collect();
    }
    options::written(g, p)
}
