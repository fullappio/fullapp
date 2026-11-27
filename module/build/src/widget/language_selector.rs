use crate::export::codegen::Gen;
use crate::core::dart::Call;
use crate::core::model::{Kind, Node, TextAlignment};
use crate::editor::property::widget_specs::{F, R, h, r};
use super::text::{BOLD, COLOR, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, LINE_THROUGH, OVERFLOW, SHADOWS, TEXT_ALIGN, THEME_STYLE, UNDERLINE};
use super::{PropSpec, PropType, SpecValue, WidgetSpec, spec_prop};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::LanguageSelector,
    label: "LanguageSelector",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: ROWS,
    title: Some("Language Selector"),
    packages: &[],
    stored: &[],
    description: "A dropdown of the app's languages (the project's localisation) that sets the app language, each with its country's flag unless hideFlags: its \
        colours, corners, border, flag size and gap, and text style. Width and Height are the widget's stored width / height.",
    props: &PROPS,
    rules: |p, _| if crate::localization::codes(p).len() < 2 { vec![(2, "Widget Configuration: LanguageSelector needs at least two languages in the project's Languages settings.".into())] } else { vec![] },
    icon: super::WidgetIcon::new("material", '\u{ebe7}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &["Hide Flags"],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    *p.options_mut() = vec!["English".into(), "Français".into(), "Español".into(), "Deutsch".into()];
    p.width_mode = SizeMode::Fixed;
    p.width = 200.0;
    p.height_mode = SizeMode::Fixed;
    p.height = 40.0;
    *p.radius_mut() = 8.0;
    *p.border_color_mut() = ColorRef::theme("Alternate");
    *p.fill_mut() = ColorRef::theme("Secondary Background");
}

pub(crate) static ROWS: &[R] = &[
    r("", "", F::Size),
    R { cols: 1, ..h("Background Color", "background", F::Color("Secondary Background")) },
    h("Border Color", "border", F::Color("#00000000")), h("Border Radius", "radius", F::Num(8.0)),
    h("Dropdown Items Color", "items", F::Color("")), h("Dropdown Icon Color", "icon", F::Color("Secondary Text")),
    h("Flag Size", "flag", F::Num(24.0)), h("Flag & Text Gap", "gap", F::Num(8.0)),
    r("Hide Flags", "hide_flags", F::Switch(true)),
];

static PROPS: [PropSpec; 22] = [
    spec_prop!("backgroundColor", "Background Color", PropType::Color, SpecValue::Color, "background", Some("background"), "null: Secondary Background; \"\": none").with_ff("languageSelector.backgroundColorValue"),
    spec_prop!("borderRadius", "Border Radius", PropType::Number, SpecValue::Number, "radius", Some("radius"), "the box's corners; null: 8").with_ff("languageSelector.borderRadiusValue"),
    spec_prop!("borderColor", "Border Color", PropType::Color, SpecValue::Color, "border", Some("border"), "null: transparent (#00000000); \"\": transparent").with_ff("languageSelector.borderColorValue"),
    spec_prop!("dropdownColor", "Dropdown Items Color", PropType::Color, SpecValue::Color, "items", Some("items"), "the menu's background; null or \"\": Flutter's own").with_ff("languageSelector.dropdownColorValue"),
    spec_prop!("iconEnabledColor", "Dropdown Icon Color", PropType::Color, SpecValue::Color, "icon", Some("icon"), "the arrow's colour; null or \"\": Flutter's own").with_ff("languageSelector.dropdownIconColorValue"),
    spec_prop!("flagSize", "Flag Size", PropType::Number, SpecValue::Number, "flag", Some("flag"), "the flags' font size; null: 24").with_ff("languageSelector.flagSizeValue"),
    spec_prop!("flagTextGap", "Flag & Text Gap", PropType::Number, SpecValue::Number, "gap", Some("gap"), "between a flag and its language; null or \"\": 8").with_ff("languageSelector.flagTextGapValue"),
    spec_prop!("hideFlags", "Hide Flags", PropType::Bool, SpecValue::Bool, "hide_flags", Some("hide_flags"), "the languages without their flags; null: on").with_ff("languageSelector.hideFlagsValue"),
    PropSpec { label: "Text Style › Theme Text Style", help: "the languages' theme text style; empty for Body Medium", ..THEME_STYLE },
    FONT_FAMILY,
    FONT_WEIGHT,
    BOLD,
    FONT_SIZE,
    COLOR,
    LINE_HEIGHT,
    LETTER_SPACING,
    PropSpec { help: "exported; not shown in the panel (no Styling row)", ..ITALIC },
    PropSpec { help: "exported; not shown in the panel (no Styling row)", ..UNDERLINE },
    PropSpec { help: "exported; not shown in the panel (no Styling row)", ..LINE_THROUGH },
    PropSpec { help: "the languages' textAlign", ..TEXT_ALIGN },
    SHADOWS,
    PropSpec { help: "the languages' overflow", ..OVERFLOW },
];

fn languages_table() -> &'static serde_json::Value {
    static TABLE: std::sync::OnceLock<serde_json::Value> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| serde_json::from_str(include_str!("../../../../asset/language-flags.json")).expect("valid bundled language table"))
}

pub fn language_name(code: &str) -> String {
    let names = &languages_table()["names"];
    let base = code.split(['_', '-']).next().unwrap_or(code);
    names.get(code).or_else(|| names.get(base)).and_then(serde_json::Value::as_str).unwrap_or(code).to_string()
}

#[derive(Clone, Debug, PartialEq)]
pub enum LanguageFlag {
    Country(String),
    Picture(String),
}

pub fn language_flag(code: &str) -> Option<LanguageFlag> {
    let flags = &languages_table()["flags"];
    let base = code.split(['_', '-']).next().unwrap_or(code);
    let country = match flags.get(code).or_else(|| flags.get(base)) {
        Some(serde_json::Value::String(country)) => country.clone(),
        Some(info) => return info["flag"].as_str().map(|url| LanguageFlag::Picture(url.to_string())),
        None => code.split_once(['_', '-']).map(|(_, country)| country.to_lowercase())?,
    };
    (country.chars().count() == 2).then_some(LanguageFlag::Country(country))
}

pub fn flag_emoji(country: &str) -> String {
    country.to_uppercase().chars().map(|c| char::from_u32(c as u32 + 127397).unwrap_or(c)).collect()
}

pub(crate) fn code(g: &Gen, n: &Node) -> Call {
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let w = g.dimension(p, "width", p.width_mode, p.width).unwrap_or_else(|| "null".into());
    let h = g.dimension(p, "height", p.height_mode, p.height).unwrap_or_else(|| "null".into());
    let bg = g.spec_color(p, k, "background").unwrap_or_else(|| "null".into());
    let border = g.spec_color(p, k, "border").unwrap_or_else(|| "Colors.transparent".into());
    let text_style = g.text_style_code(p, if p.style().is_empty() { "Body Medium" } else { p.style() });
    let mut language = Call::new("Text").inline(&g.names.apply("«language_name»(locale)"));
    if p.text_align() != TextAlignment::Start {
        language = language.arg("textAlign", format!("TextAlign.{}", match p.text_align() { TextAlignment::Center => "center", TextAlignment::Justify => "justify", _ => "end" }));
    }
    if let Some(mode) = p.text_overflow() { language = language.arg("overflow", mode.dart()); }
    let language = language.flat();
    let hide = crate::core::bindings::dart_value(g.project, p, "hide_flags");
    let item = if hide.is_none() && ws::on(p, k, "hide_flags") {
        format!("(locale) => DropdownMenuItem(value: locale.toString(), child: {language})")
    } else {
        let (size, gap) = (g.number(p, "flag", ws::num(p, k, "flag")), g.number(p, "gap", ws::opt(p, k, "gap").unwrap_or(8.0)));
        let constant = |key: &str| if p.bindings.contains_key(key) { "" } else { "const " };
        let shown = hide.map(|h| format!("!({h}) && ")).unwrap_or_default();
        format!("(locale) {{ final flag = {language_flag}(locale, {size:.1}); return DropdownMenuItem(value: locale.toString(), child: Row(mainAxisSize: MainAxisSize.min, children: [if ({shown}flag != null) ...[flag, {}SizedBox(width: {gap:.1})], {language}])); }}",
            constant("gap"), language_flag = g.names.language_flag)
    };
    let mut dropdown = Call::new("DropdownButton<String>").arg("isExpanded", "true");
    if let Some(c) = g.spec_color(p, k, "items") { dropdown = dropdown.arg("dropdownColor", c); }
    dropdown = dropdown.arg("icon", match g.spec_color(p, k, "icon") { Some(c) => format!("Icon(Icons.keyboard_arrow_down_rounded, color: {c})"), None => "const Icon(Icons.keyboard_arrow_down_rounded)".into() });
    let dropdown = dropdown
        .arg("style", text_style)
        .arg("value", "AppLanguage.resolveCode(Localizations.localeOf(context))")
        .arg("onChanged", "(v) { if (v != null) setAppLanguage(context, v); }")
        .arg("items", format!("AppLanguage.supportedLocales.map({item}).toList()"));
    Call::new("Container")
        .one_line()
        .arg("width", w)
        .arg("height", h)
        .arg("padding", "const EdgeInsets.symmetric(horizontal: 12.0)")
        .arg("decoration", format!("BoxDecoration(color: {bg}, borderRadius: BorderRadius.circular({:.1}), border: Border.all(color: {border}))", g.number(p, "radius", ws::num(p, k, "radius"))))
        .arg_call("child", Call::new("DropdownButtonHideUnderline").arg_call("child", dropdown))
}
