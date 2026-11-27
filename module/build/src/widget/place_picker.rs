use crate::export::codegen::{Gen, color, edge};
use crate::core::dart::Call;
use crate::core::model::{ColorRef, Kind, Node, Project, TextAlignment, VarType, WidgetProps};
use crate::editor::property::widget_specs::{F, R, h, head, head_var, r};
use super::text::{BOLD, COLOR, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, LETTER_SPACING, LINE_HEIGHT, OVERFLOW, SHADOWS, TEXT, TEXT_ALIGN, THEME_STYLE};
use super::{PropSpec, PropType, SpecValue, WidgetSpec, spec_prop, spec_size_prop};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::PlacePicker,
    label: "PlacePicker",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: ROWS,
    title: Some("Button Default Style"),
    packages: &["http"],
    stored: &["spec.radii"],
    description: "A place picker's button («place_picker», its button with «button_options»): its size, colours, elevation, border and radius, its text and text style, and its icon (a Material icon \
        name, its size, colour and padding). A tap searches Google's places with the project's Google Maps API keys; the place chosen is the widget's value \
        (a GooglePlace) and its name the button's text.",
    props: &PROPS,
    rules,
    icon: super::WidgetIcon::new("material", '\u{e4c9}'),
    value: Some(super::WidgetValue { ty: crate::core::model::VarType::GooglePlace, initial: None, focus: false }),
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    *p.text_mut() = super::place_picker::NEW_TEXT.into();
    *p.fill_mut() = ColorRef::theme("Primary");
    *p.style_mut() = "Title Small".into();
    *p.color_mut() = ColorRef::theme("Info");
    p.button_mut().font_weight = 0;
    *p.radius_mut() = 8.0;
}

pub(crate) static ROWS: &[R] = &[
    h("Width", "w", F::Num(200.0)), h("Height", "h", F::Num(40.0)),
    h("Fill Color", "fill", F::Color("Primary")), h("Elevation", "elevation", F::Num(0.0)),
    h("Border Color", "border", F::Color("#00000000")), h("Border Width", "border_w", F::Num(1.0)),
    r("Border Radius", "radius", F::Num(8.0)),
    head("Button Text"),
    r("Text", "", F::MainText),
    r("", "", F::TextBlock),
    head_var("Icon", "icon"),
    r("", "icon", F::Icon("place")),
    h("Icon Size", "icon_size", F::Num(16.0)), h("Icon Color", "icon_color", F::Color("Info")),
    r("Icon Padding", "btn_pad", F::Pad(0.0, 0.0, 0.0, 0.0)),
];

static PROPS: [PropSpec; 24] = [
    spec_size_prop!("buttonWidth", "Width", "w", "«button_options»' width: a number, \"<n>%\" of the screen or \"inf\"; null or \"\": 200"),
    spec_size_prop!("buttonHeight", "Height", "h", "«button_options»' height: a number, \"<n>%\" of the screen or \"inf\"; null or \"\": 40"),
    spec_prop!("fillColor", "Fill Color", PropType::Color, SpecValue::Color, "fill", Some("fill"), "the button's colour; null: Primary; \"\": transparent").with_ff("placePicker.buttonOptions.fillColorValue"),
    spec_prop!("buttonElevation", "Elevation", PropType::Number, SpecValue::Number, "elevation", Some("elevation"), "«button_options»' elevation; null: 0").with_ff("placePicker.buttonOptions.elevationValue"),
    spec_prop!("borderColor", "Border Color", PropType::Color, SpecValue::Color, "border", Some("border"), "null: transparent (#00000000); \"\": transparent").with_ff("placePicker.buttonOptions.borderColorValue"),
    spec_prop!("borderWidth", "Border Width", PropType::Number, SpecValue::Number, "border_w", Some("border_w"), "null: 1").with_ff("placePicker.buttonOptions.borderWidthValue"),
    spec_prop!("borderRadius", "Border Radius", PropType::Number, SpecValue::Number, "radius", Some("radius"), "the button's corners; null: 8"),
    PropSpec { help: "the button's text (the panel has no ⚙ for it; the export reads one)", ..TEXT },
    PropSpec { help: "the text's theme text style; empty for Title Small", ..THEME_STYLE },
    FONT_FAMILY,
    FONT_WEIGHT,
    BOLD,
    FONT_SIZE,
    COLOR,
    LINE_HEIGHT,
    LETTER_SPACING,
    PropSpec { help: "«button_options»' textAlign", ..TEXT_ALIGN },
    SHADOWS,
    PropSpec { help: "«button_options»' textOverflow", ..OVERFLOW },
    spec_prop!("maxLines", "Max Lines", PropType::Integer, SpecValue::Number, "max_lines", Some("max_lines"), "the text's lines at most; null, \"\" or below 1: no limit"),
    spec_prop!("buttonIcon", "Icon", PropType::Text, SpecValue::Text, "icon", Some("icon"), "a Material icon's name; \"\": no icon; null: place"),
    spec_prop!("iconSize", "Icon Size", PropType::Number, SpecValue::Number, "icon_size", Some("icon_size"), "null: 16"),
    spec_prop!("iconColor", "Icon Color", PropType::Color, SpecValue::Color, "icon_color", Some("icon_color"), "null or \"\": Info"),
    spec_prop!("iconPadding", "Icon Padding", PropType::Object, SpecValue::Padding, "btn_pad", None, "[start, top, end, bottom] around the icon; null: none"),
];

fn radii(p: &WidgetProps, k: Kind) -> Option<Vec<f32>> {
    let c: Vec<f32> = p.spec.get("radii")?.split(',').map(|x| x.trim().parse().unwrap_or(0.0)).collect();
    let largest = c.iter().copied().fold(0.0, f32::max);
    (c.len() == 4 && !p.bindings.contains_key("radius") && (crate::editor::property::widget_specs::num(p, k, "radius") - largest).abs() < 1e-3).then_some(c)
}

pub(crate) fn spec_dim(g: &Gen, p: &WidgetProps, k: Kind, key: &str) -> String {
    use crate::editor::property::widget_specs as ws;
    if let Some(v) = crate::core::bindings::dart_value(g.project, p, key) { return format!("({v}).toDouble()"); }
    if ws::raw(p, k, key).trim().is_empty() {
        let mut unset = p.clone();
        unset.spec.remove(key);
        return ws::dim(&unset, k, key);
    }
    ws::dim(p, k, key)
}

pub(crate) fn code(g: &Gen, n: &Node) -> Call {
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let fill = g.spec_color(p, k, "fill").unwrap_or_else(|| "Colors.transparent".into());
    let border = g.spec_color(p, k, "border").unwrap_or_else(|| "Colors.transparent".into());
    let mut unstyled = p.clone();
    *unstyled.italic_mut() = false;
    *unstyled.underline_mut() = false;
    unstyled.button_mut().strikethrough = false;
    let text_style = g.text_style_code(&unstyled, if p.style().is_empty() { "Title Small" } else { p.style() });
    let max_lines = crate::core::bindings::dart_value(g.project, p, "max_lines").or_else(|| ws::opt(p, k, "max_lines").filter(|v| *v >= 1.0).map(|v| format!("{}", v as i64)));
    let chosen = Some(ws::text(p, k, "icon")).filter(|g| !g.is_empty());
    let from_string = p.bindings.get("icon").is_some_and(|b| b.ty == Some(VarType::String));
    let glyph = crate::core::bindings::dart_value(g.project, p, "icon").filter(|_| !from_string).or_else(|| chosen.map(|c| g.bound_icon(p, "icon", &c)));
    let icon_arg = match glyph {
        Some(glyph) => format!("Icon({glyph}, color: {}, size: {:.1})", g.spec_color(p, k, "icon_color").unwrap_or_else(|| color(&ColorRef::theme("Info"))),
            g.number(p, "icon_size", ws::num(p, k, "icon_size"))),
        None => "null".into(),
    };
    let mut options = Call::new(g.names.button_options)
        .arg("width", spec_dim(g, p, k, "w"))
        .arg("height", spec_dim(g, p, k, "h"))
        .arg("color", fill)
        .arg("textStyle", text_style)
        .arg("elevation", format!("{:.1}", g.number(p, "elevation", ws::num(p, k, "elevation"))))
        .arg("borderSide", format!("BorderSide(color: {border}, width: {:.1})", g.number(p, "border_w", ws::num(p, k, "border_w"))))
        .arg("borderRadius", match radii(p, k) {
            Some(c) => {
                let at = |i: usize| c.get(i).copied().unwrap_or(0.0);
                format!("BorderRadius.only(topLeft: Radius.circular({:.1}), topRight: Radius.circular({:.1}), bottomLeft: Radius.circular({:.1}), bottomRight: Radius.circular({:.1}))", at(0), at(1), at(2), at(3))
            }
            None => format!("BorderRadius.circular({:.1})", g.number(p, "radius", ws::num(p, k, "radius"))),
        })
        .arg("iconPadding", edge(&ws::pad(p, k, "btn_pad")));
    if let Some(v) = max_lines { options = options.arg("maxLines", v); }
    if p.text_align() != TextAlignment::Start {
        options = options.arg("textAlign", format!("TextAlign.{}", match p.text_align() { TextAlignment::Center => "center", TextAlignment::Justify => "justify", _ => "end" }));
    }
    if let Some(mode) = p.text_overflow() { options = options.arg("textOverflow", mode.dart()); }
    let key = |name: &crate::core::project_setting::Key| crate::export::codegen::state_literal(VarType::String, name.str(g.project).trim());
    Call::new(g.names.place_picker)
        .one_line()
        .arg("iOSGoogleMapsApiKey", key(&crate::core::project_setting::maps::IOS))
        .arg("androidGoogleMapsApiKey", key(&crate::core::project_setting::maps::ANDROID))
        .arg("webGoogleMapsApiKey", key(&crate::core::project_setting::maps::WEB))
        .arg("onSelect", format!("(place) async {{ safeSetState(() => _values['{}'] = place); }}", n.id))
        .arg("defaultText", g.bound_text(p, "text", p.text()))
        .arg("icon", icon_arg)
        .arg_call("buttonOptions", options)
}

pub(crate) fn rules(_: &Project, _: &Node) -> Vec<(u8, String)> {
    vec![]
}

pub const NEW_TEXT: &str = "Select Location";
