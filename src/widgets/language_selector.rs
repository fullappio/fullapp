//! LanguageSelector in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): a Container holding a
//! DropdownButton of the app's languages (`AppLanguage.supportedLocales`, the project's localisation written by
//! crate::localization), the current one chosen (`AppLanguage.resolveCode`), `setAppLanguage` on change; each
//! language with its flag (ffLanguageFlag: FlutterFlow's table of each language's country, its flag emoji or a
//! picture, as flutterflow_ui's languageToCountryInfo; "fr" has the French flag) unless Hide Flags is on. Its
//! colours, radius, border, flag size and gap, and its text style (the text block: props of crate::widgets::text, editor
//! right::text_block without Styling). No package or helper class. Its rows are spec rows (`ROWS`); Width and Height are
//! the widget's own stored `width` / `height` (the size pair, ⚙ "width" / "height"), common stored fields.
//!
//! The ⚙ of Flag Size, Flag & Text Gap and Hide Flags are exported (Hide Flags' tested at run time), Text Align and Text
//! Overflow Replacement on each language's Text. The stored `options` (four language names), `radius`, `border_color`
//! and `fill` of a new selector have no row and are never exported (the languages are the project's).

use super::panel::{Editor, Row};
use super::text::{BOLD, COLOR, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, LINE_THROUGH, OVERFLOW, SHADOWS, TEXT_ALIGN, THEME_STYLE, UNDERLINE};
use super::{spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node, TextAlignment};
use crate::widget_specs::{h, r, F, R};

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
    // 51-languageselector/02: 1 error while the project has one language only (nothing to choose from).
    rules: |p, _| if crate::localization::codes(p).len() < 2 { vec![(2, "Widget Configuration: LanguageSelector needs at least two languages in the project's Languages settings.".into())] } else { vec![] },
    panel: &PANEL,
    sections: &[super::panel::Section::Titled("Text Style", "text style font", &[Row::Editor(Editor::Custom(text_style))])],
    build: Some(build),
    icon: super::WidgetIcon::new("material", '\u{ebe7}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &["Hide Flags"],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    // WidgetsTest capture: 200 x 40.
    *p.options_mut() = vec!["English".into(), "Français".into(), "Español".into(), "Deutsch".into()];
    p.width_mode = SizeMode::Fixed;
    p.width = 200.0;
    p.height_mode = SizeMode::Fixed;
    p.height = 40.0;
    *p.radius_mut() = 8.0;
    *p.border_color_mut() = ColorRef::theme("Alternate");
    *p.fill_mut() = ColorRef::theme("Secondary Background");
}

/// The Language Selector rows (right/strips/languageselector), drawn by right::spec_ui.
/// 51-languageselector/03: Background Color alone on its line, Border Color | Border Radius, the dropdown's colours,
/// Flag Size | Flag & Text Gap (8.0), Hide Flags on; the text block is the next section, « Text Style ».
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
    // Not `radius`: the stored one is another field.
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

/// FlutterFlow's language names and flags (flutterflow_ui 0.3.1: `_defaultLanguagesList`, `languageToCountryInfo`;
/// assets/language-flags.json, the same tables as the export's language_flags.dart).
fn languages_table() -> &'static serde_json::Value {
    static TABLE: std::sync::OnceLock<serde_json::Value> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| serde_json::from_str(include_str!("../../assets/language-flags.json")).expect("valid bundled language table"))
}

/// A language's name as the selector shows it (« français »), its code when the table has none.
pub fn language_name(code: &str) -> String {
    let names = &languages_table()["names"];
    let base = code.split(['_', '-']).next().unwrap_or(code);
    names.get(code).or_else(|| names.get(base)).and_then(serde_json::Value::as_str).unwrap_or(code).to_string()
}

/// A language's flag (languageFlag).
#[derive(Clone, Debug, PartialEq)]
pub enum LanguageFlag {
    /// Its country's flag emoji ([`flag_emoji`]): the country's code ("fr").
    Country(String),
    /// A picture's address (a language without a country: `Image.network(url, width: size, height: size * 20 / 24)`).
    Picture(String),
}

/// A language's flag as languageFlag finds it: the table's country or picture for the locale, then for its
/// language, else the locale's own country; none for a country code that isn't two letters.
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

/// A country's flag emoji, as languageFlag writes it: each letter of the code in upper case moved to its regional
/// indicator symbol (`c + 127397`).
pub fn flag_emoji(country: &str) -> String {
    country.to_uppercase().chars().map(|c| char::from_u32(c as u32 + 127397).unwrap_or(c)).collect()
}

/// The Language Selector section: its rows at the original's measures (crate::widgets::fine).
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(|ui, ctx| super::fine::spec(ui, ctx, ROWS)))];

/// The Text Style section (51-languageselector/04, 05): the text block without Styling.
fn text_style(ui: &mut egui::Ui, ctx: &mut super::panel::PanelCtx) {
    super::fine::body(ui, |ui, lay| super::fine::text_block(ui, lay, ctx, super::fine::TextBlock { styling: false, color: "Primary Text" }));
}

/// `Container(width: …, height: …, padding: …, decoration: BoxDecoration(…), child: DropdownButtonHideUnderline(child:
/// DropdownButton<String>(…)))` on one line.
pub fn code(g: &Gen, n: &Node) -> Call {
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let w = g.dimension(p, "width", p.width_mode, p.width).unwrap_or_else(|| "null".into());
    let h = g.dimension(p, "height", p.height_mode, p.height).unwrap_or_else(|| "null".into());
    let bg = g.spec_color(p, k, "background").unwrap_or_else(|| "null".into());
    let border = g.spec_color(p, k, "border").unwrap_or_else(|| "Colors.transparent".into());
    let text_style = g.text_style_code(p, if p.style().is_empty() { "Body Medium" } else { p.style() });
    // The language's Text with the text block's Text Align and Text Overflow Replacement.
    // Its name as FlutterFlow's selector shows it (ffLanguageName: « français », not « fr »).
    let mut language = Call::new("Text").inline(&g.names.apply("«language_name»(locale)"));
    if p.text_align() != TextAlignment::Start {
        language = language.arg("textAlign", format!("TextAlign.{}", match p.text_align() { TextAlignment::Center => "center", TextAlignment::Justify => "justify", _ => "end" }));
    }
    if let Some(mode) = p.text_overflow() { language = language.arg("overflow", mode.dart()); }
    let language = language.flat();
    // Hide Flags, or its variable (⚙): the flags shown while it's false.
    let hide = crate::bindings::dart_value(g.project, p, "hide_flags");
    let item = if hide.is_none() && ws::on(p, k, "hide_flags") {
        format!("(locale) => DropdownMenuItem(value: locale.toString(), child: {language})")
    } else {
        // The language's flag as FlutterFlow's selector finds it (ffLanguageFlag: its table of languages' countries, the
        // emoji of the country's regional indicator symbols, or a picture). The flag's size and the gap (or their
        // variables: not const then).
        let (size, gap) = (g.number(p, "flag", ws::num(p, k, "flag")), g.number(p, "gap", ws::opt(p, k, "gap").unwrap_or(8.0)));
        let constant = |key: &str| if p.bindings.contains_key(key) { "" } else { "const " };
        let shown = hide.map(|h| format!("!({h}) && ")).unwrap_or_default();
        format!("(locale) {{ final flag = {language_flag}(locale, {size:.1}); return DropdownMenuItem(value: locale.toString(), child: Row(mainAxisSize: MainAxisSize.min, children: [if ({shown}flag != null) ...[flag, {}SizedBox(width: {gap:.1})], {language}])); }}",
            constant("gap"), language_flag = g.names.language_flag)
    };
    let mut dropdown = Call::new("DropdownButton<String>").arg("isExpanded", "true");
    if let Some(c) = g.spec_color(p, k, "items") { dropdown = dropdown.arg("dropdownColor", c); }
    // The original's chevron (51-languageselector/01: keyboard_arrow_down_rounded), in Dropdown Icon Color.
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

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5, step 7): `Container(width:, height:, padding:
/// symmetric(horizontal: 12), decoration: BoxDecoration(color:, borderRadius:, border: Border.all(color:)))` (the border
/// adds 1 all round) › `DropdownButton<String>(isExpanded: true, style:)` without its underline (dropdown.dart
/// `_DropdownButtonState.build`): `DefaultTextStyle(style)` › `Row(spaceBetween, min)` of `Expanded(IndexedStack(centerStart,
/// [SizedBox(height: 48) › DropdownMenuItem]))` and `Icon(Icons.arrow_drop_down, 24)` in `iconEnabledColor`
/// (`Colors.grey.shade700` unset); the item shown is the app's language (the preview language, else the default),
/// `ConstrainedBox(minHeight: 48) › Align(centerStart)` › its flag unless Hide Flags (languageFlag: its country's
/// emoji in `TextStyle(fontSize:)`, drawn with the platform's colour emoji font, or `Image.network(width:, height:)`)
/// and the gap, then `Text(languageName(locale))`. The style replaces the inherited one (`DefaultTextStyle`).
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::geom::{Alignment, Axis, Constraints, Edges};
    use crate::layout::prim::{CrossAxisAlignment, FlexSpec, MainAxisAlignment, MainAxisSize, StackSpec};
    use crate::layout::text::TextAlign;
    use crate::layout::tree::{Border, Decoration};
    use crate::layout::{compose, reserved, style};
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let (width, height) = reserved::dims(cx, p);
    let codes = crate::localization::codes(cx.project);
    let default = crate::project_setting::lang::DEFAULT.str(cx.project).replace('-', "_");
    let preview = crate::localization::shown_language(cx.project).replace('-', "_");
    // The language picked in the preview's menu (`RtVal.sel`, an index of `codes`), else the Display Language.
    let picked = crate::layout::forms::rt_val(cx, n).and_then(|v| v.sel).filter(|_| cx.preview()).and_then(|i| codes.get(i).cloned());
    let code = picked.or_else(|| [preview, default].into_iter().find(|c| codes.contains(c))).unwrap_or_else(|| codes[0].clone());
    let g = crate::codegen::Gen::new(cx.project);
    let text_style = g.text_style_code(p, if p.style().is_empty() { "Body Medium" } else { p.style() });
    let mut span = style::dart_span(cx, &text_style, language_name(&code), style::NOTHING);
    if span.color.is_none() {
        span.color = Some(style::M3_ON_SURFACE);
    }
    let align = match p.text_align() {
        crate::model::TextAlignment::Center => TextAlign::Center,
        crate::model::TextAlignment::End => TextAlign::End,
        crate::model::TextAlignment::Justify => TextAlign::Justify,
        crate::model::TextAlignment::Start => TextAlign::Start,
    };
    let language = reserved::span_text(cx, span.clone(), align, None);
    let flag = if ws::on(p, k, "hide_flags") { None } else { language_flag(&code) };
    let item = if let Some(flag) = flag {
        let size = ws::num(p, k, "flag") as f64;
        let flag = match flag {
            // `Text(emoji, style: TextStyle(fontSize: size))` under the dropdown's DefaultTextStyle.
            LanguageFlag::Country(country) => {
                let mut flag_span = span.clone();
                flag_span.text = flag_emoji(&country);
                flag_span.font_size = size;
                reserved::span_text(cx, flag_span, TextAlign::Start, None)
            }
            LanguageFlag::Picture(url) => reserved::image(cx, &url, Some(size), Some(size * 20.0 / 24.0), crate::model::ImageFit::ScaleDown, 0.0),
        };
        let gap = compose::sized_box(&mut cx.tree, Some(ws::opt(p, k, "gap").unwrap_or(8.0) as f64), None, None);
        let row = FlexSpec { direction: Axis::Horizontal, main_axis_size: MainAxisSize::Min, ..FlexSpec::default() };
        compose::flex(&mut cx.tree, row, &[flag, gap, language])
    } else {
        language
    };
    let item = compose::align(&mut cx.tree, Alignment::CENTER_LEFT, Some(item));
    let item = compose::constrained_box(&mut cx.tree, Constraints { min_w: 0.0, max_w: f64::INFINITY, min_h: 48.0, max_h: f64::INFINITY }, Some(item));
    let item = compose::sized_box(&mut cx.tree, None, Some(48.0), Some(item));
    let stack = compose::stack(&mut cx.tree, StackSpec { alignment: Alignment::CENTER_LEFT, ..StackSpec::default() }, &[item]);
    cx.tree.node_mut(stack).origin.flutter = "IndexedStack";
    let expanded = compose::expanded(&mut cx.tree, 1, stack);
    let icon_color = match ws::color(p, k, "icon") {
        crate::model::ColorRef::None => 0xFF61_6161,
        c => cx.color(&c),
    };
    let icon = super::icon::icon_box(cx, "keyboard_arrow_down_rounded", 24.0, icon_color);
    let row = FlexSpec {
        direction: Axis::Horizontal,
        main_axis_size: MainAxisSize::Min,
        main_axis_alignment: MainAxisAlignment::SpaceBetween,
        cross_axis_alignment: CrossAxisAlignment::Center,
        ..FlexSpec::default()
    };
    let dropdown = compose::flex(&mut cx.tree, row, &[expanded, icon]);
    cx.tree.node_mut(dropdown).origin.flutter = "DropdownButton";
    let border = match ws::color(p, k, "border") {
        crate::model::ColorRef::None => 0,
        c => cx.color(&c),
    };
    let background = match ws::color(p, k, "background") {
        crate::model::ColorRef::None => None,
        c => Some(cx.color(&c)),
    };
    let radius = ws::num(p, k, "radius") as f64;
    let decoration = Decoration { color: background, border: Some(Border::all(1.0, border)), border_radius: Some([radius; 4]), ..Decoration::default() };
    let spec = compose::ContainerSpec { width, height, padding: Some(Edges::symmetric(12.0, 0.0)), decoration: Some(decoration), child: Some(dropdown), ..Default::default() };
    compose::container(&mut cx.tree, spec)
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    /// The preview's menu lists the app's languages (`localization::codes`) and the language picked there
    /// (`RtVal.sel`) is the one the selector shows.
    #[test]
    fn the_language_picked_in_the_preview_is_shown() {
        let mut p = Project::blank("Languages");
        crate::project_setting::lang::LIST.set_rows(&mut p, &[vec!["en".into(), "English".into()], vec!["fr".into(), "French".into()]]);
        let selector = Node::new(Kind::LanguageSelector);
        let id = selector.id;
        p.pages[0].root.children.push(selector);
        let codes = crate::localization::codes(&p);
        assert_eq!(codes, ["en", "fr"]);
        let mut rt = crate::canvas::editor_runtime(&p);
        let shown = |rt: &crate::render::Runtime| crate::layout::built_texts_and_icons(&p, rt, crate::layout::Mode::Exact).0;
        // Named as the exported selector names them (languageName): « English », « français ».
        let (en, fr) = (super::language_name("en"), super::language_name("fr"));
        assert!(shown(&rt).contains(&en), "{:?}", shown(&rt));
        rt.vals.entry(id).or_default().sel = Some(1);
        assert!(shown(&rt).contains(&fr) && !shown(&rt).contains(&en), "{:?}", shown(&rt));
    }

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::LanguageSelector).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["hideFlags"]["default"], &props["flagSize"]["bindable"]), (&json!(null), &json!("flag")));
    }

    /// The agent's colours, flags and text style reach the dropdown; null gives the rows' defaults back.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Languages");
        let selector = Node::new(Kind::LanguageSelector);
        let id = selector.id;
        p.pages[0].root.children.push(selector);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "backgroundColor": "#123456", "borderRadius": 12, "borderColor": "Primary", "dropdownColor": "Secondary Background", "iconEnabledColor": "Tertiary",
            "flagSize": 28, "flagTextGap": 6, "hideFlags": false, "themeStyle": "Body Small", "fontSize": 13 })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Container(width: 200.0, height: 40.0, padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: Color(0xFF123456), \
            borderRadius: BorderRadius.circular(12.0), border: Border.all(color: context.appColors.primary)), child: DropdownButtonHideUnderline(child: \
            DropdownButton<String>(isExpanded: true, dropdownColor: context.appColors.secondaryBackground, icon: Icon(Icons.keyboard_arrow_down_rounded, \
            color: context.appColors.tertiary), style: context.appTextStyles.bodySmall.override(fontSize: 13.0), value:"), "{code}");
        assert!(code.contains("final flag = languageFlag(locale, 28.0);") && code.contains("[if (flag != null) ...[flag, const SizedBox(width: 6.0)], "), "{code}");
        // Every language has its flag as FlutterFlow's selector gives it ("fr" the French one, not only "fr_FR"), from
        // the table in the widgets file.
        let widgets = crate::codegen::widgets_file(&p).text;
        assert!(widgets.contains("const Map<String, Object> languageFlags = {") && widgets.contains("  \"fr\": \"fr\",\n") && widgets.contains("Widget? languageFlag(Locale locale, double size) {"), "{widgets}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["hideFlags"], &view["props"]["backgroundColor"]), (&json!(false), &json!("#123456")));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "backgroundColor": null, "borderRadius": null, "borderColor": null, "dropdownColor": null, "iconEnabledColor": null, "flagSize": null,
            "flagTextGap": null, "hideFlags": null })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("decoration: BoxDecoration(color: context.appColors.secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: \
            Border.all(color: Color(0x00000000))), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, icon: \
            Icon(Icons.keyboard_arrow_down_rounded, color: context.appColors.secondaryText), style:"), "{code}");
        assert!(code.contains("child: Text(languageName(locale)))).toList()))),"), "{code}");
        let e = set(&mut p, json!({ "hideFlags": "maybe" })).unwrap_err();
        assert!(e.contains("\"hideFlags\" can't be \"maybe\""), "{e}");
    }

    /// The ⚙ of Flag Size, Flag & Text Gap and Hide Flags reach the items (Hide Flags tested at run time, the sizes not
    /// const); Text Align and Text Overflow Replacement reach each language's Text.
    #[test]
    fn variables_align_and_overflow_are_exported() {
        use crate::model::{TextAlignment, TextOverflowMode, VarType, Variable};
        let mut p = Project::blank("Languages");
        p.app_state.push(Variable::new("value", VarType::Double, "4"));
        p.app_state.push(Variable::new("flag", VarType::Boolean, "true"));
        let mut selector = Node::new(Kind::LanguageSelector);
        for (key, name) in [("flag", "value"), ("gap", "value"), ("hide_flags", "flag")] {
            selector.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name })).unwrap());
        }
        *selector.props.text_align_mut() = TextAlignment::End;
        *selector.props.text_overflow_mut() = Some(TextOverflowMode::Fade);
        p.pages[0].root.children.push(selector);
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("final flag = languageFlag(locale, (appValue).toDouble());") && code.contains("children: [if (!(appFlag) && flag != null) ...[flag, \
            SizedBox(width: (appValue).toDouble())], Text(languageName(locale), textAlign: TextAlign.end, overflow: TextOverflow.fade)]));"), "{code}");
    }

    /// The selector names and flags languages as FlutterFlow's does (flutterflow_ui's tables): « français » with the
    /// French flag for « fr » (it showed « fr » and no flag), a picture for Arabic, the locale's own country otherwise.
    #[test]
    fn languages_are_named_and_flagged_as_the_original() {
        assert_eq!((super::language_name("fr"), super::language_name("en"), super::language_name("xx")), ("français".to_string(), "English".to_string(), "xx".to_string()));
        use super::LanguageFlag::{Country, Picture};
        assert_eq!(super::language_flag("fr"), Some(Country("fr".into())));
        assert_eq!(super::language_flag("en"), Some(Country("gb".into())));
        assert!(matches!(super::language_flag("ar"), Some(Picture(url)) if url.ends_with("Flag_of_the_Arab_League.svg.png")), "{:?}", super::language_flag("ar"));
        assert_eq!(super::language_flag("xx_CA"), Some(Country("ca".into())));
        assert_eq!(super::language_flag("xx"), None);
        assert_eq!(super::language_flag("xx_419"), None);
        assert_eq!((super::flag_emoji("fr"), super::flag_emoji("gb")), ("\u{1F1EB}\u{1F1F7}".to_string(), "\u{1F1EC}\u{1F1E7}".to_string()));
        let widgets = crate::codegen::widgets_file(&{ let mut p = Project::blank("L"); p.pages[0].root.children.push(Node::new(Kind::LanguageSelector)); p }).text;
        assert!(widgets.contains("  \"fr\": \"français\",\n") && widgets.contains("String languageName(Locale locale) =>"), "{widgets}");
    }
}
