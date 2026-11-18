//! LanguageSelector in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): a Container holding a
//! DropdownButton of the app's languages (`FFLocalizations.supportedLocales`, the project's localisation written by
//! crate::localization), the current one chosen (`FFLocalizations.resolveCode`), `setAppLanguage` on change; each
//! language with its flag (ffLanguageFlag: FlutterFlow's table of each language's country, its flag emoji or a
//! picture, as flutterflow_ui's languageToCountryInfo; "fr" has the French flag) unless Hide Flags is on. Its
//! colours, radius, border, flag size and gap, and its text style (the text block: props of crate::widgets::text, editor
//! right::text_block without Styling). No package or helper class. Its rows are spec rows (`ROWS`); Width and Height are
//! the widget's own stored `width` / `height` (the size pair, ⚙ "width" / "height"), common stored fields.
//!
//! The ⚙ of Flag Size, Flag & Text Gap and Hide Flags are exported (Hide Flags' tested at run time), Text Align and Text
//! Overflow Replacement on each language's Text. The stored `options` (four language names), `radius`, `border_color`
//! and `fill` of a new selector have no row and are never exported (the languages are the project's).

use super::panel::{spec_rows, Editor, Row};
use super::text::{BOLD, COLOR, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, LINE_THROUGH, OVERFLOW, SHADOWS, TEXT_ALIGN, THEME_STYLE, UNDERLINE};
use super::{spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node, TextAlignment};
use crate::widget_specs::{h, r, F, R};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::LanguageSelector,
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: ROWS,
    title: Some("Language Selector"),
    packages: &[],
    description: "A dropdown of the app's languages (the project's localisation) that sets the app language, each with its country's flag unless hideFlags: its \
        colours, corners, border, flag size and gap, and text style. Width and Height are the widget's stored width / height.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
};

/// The Language Selector rows (right/strips/languageselector), drawn by right::spec_ui.
pub(crate) static ROWS: &[R] = &[
    r("", "", F::Size),
    h("Background Color", "background", F::Color("Secondary Background")), h("Border Radius", "radius", F::Num(8.0)),
    h("Border Color", "border", F::Color("#00000000")),
    h("Dropdown Items Color", "items", F::Color("")), h("Dropdown Icon Color", "icon", F::Color("")),
    h("Flag Size", "flag", F::Num(24.0)), h("Flag & Text Gap", "gap", F::Opt),
    r("Hide Flags", "hide_flags", F::Switch(true)),
    r("Text Style", "", F::TextBlock),
];

static PROPS: [PropSpec; 22] = [
    spec_prop!("backgroundColor", "Background Color", PropType::Color, SpecValue::Color, "background", Some("background"), "null: Secondary Background; \"\": none"),
    // Not `radius`: the stored one is another field.
    spec_prop!("borderRadius", "Border Radius", PropType::Number, SpecValue::Number, "radius", Some("radius"), "the box's corners; null: 8"),
    spec_prop!("borderColor", "Border Color", PropType::Color, SpecValue::Color, "border", Some("border"), "null: transparent (#00000000); \"\": transparent"),
    spec_prop!("dropdownColor", "Dropdown Items Color", PropType::Color, SpecValue::Color, "items", Some("items"), "the menu's background; null or \"\": Flutter's own"),
    spec_prop!("iconEnabledColor", "Dropdown Icon Color", PropType::Color, SpecValue::Color, "icon", Some("icon"), "the arrow's colour; null or \"\": Flutter's own"),
    spec_prop!("flagSize", "Flag Size", PropType::Number, SpecValue::Number, "flag", Some("flag"), "the flags' font size; null: 24"),
    spec_prop!("flagTextGap", "Flag & Text Gap", PropType::Number, SpecValue::Number, "gap", Some("gap"), "between a flag and its language; null or \"\": 8"),
    spec_prop!("hideFlags", "Hide Flags", PropType::Bool, SpecValue::Bool, "hide_flags", Some("hide_flags"), "the languages without their flags; null: on"),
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

/// A language's flag: Some(country) for an emoji flag ("fr"), Some("") for a picture (a language without a country),
/// None for none.
pub fn language_flag(code: &str) -> Option<String> {
    let flags = &languages_table()["flags"];
    let base = code.split(['_', '-']).next().unwrap_or(code);
    match flags.get(code).or_else(|| flags.get(base)) {
        Some(serde_json::Value::String(country)) => Some(country.clone()),
        Some(_) => Some(String::new()),
        None => code.split_once(['_', '-']).map(|(_, country)| country.to_lowercase()).filter(|c| c.len() == 2),
    }
}

/// The Language Selector section: its rows.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(spec_rows))];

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
    let text_style = g.text_style_code(p, if p.style.is_empty() { "Body Medium" } else { &p.style });
    // The language's Text with the text block's Text Align and Text Overflow Replacement.
    // Its name as FlutterFlow's selector shows it (ffLanguageName: « français », not « fr »).
    let mut language = Call::new("Text").inline("ffLanguageName(locale)");
    if p.text_align != TextAlignment::Start {
        language = language.arg("textAlign", format!("TextAlign.{}", match p.text_align { TextAlignment::Center => "center", TextAlignment::Justify => "justify", _ => "end" }));
    }
    if let Some(mode) = p.text_overflow { language = language.arg("overflow", mode.dart()); }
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
        format!("(locale) {{ final flag = ffLanguageFlag(locale, {size:.1}); return DropdownMenuItem(value: locale.toString(), child: Row(mainAxisSize: MainAxisSize.min, children: [if ({shown}flag != null) ...[flag, {}SizedBox(width: {gap:.1})], {language}])); }}",
            constant("gap"))
    };
    let mut dropdown = Call::new("DropdownButton<String>").arg("isExpanded", "true");
    if let Some(c) = g.spec_color(p, k, "items") { dropdown = dropdown.arg("dropdownColor", c); }
    if let Some(c) = g.spec_color(p, k, "icon") { dropdown = dropdown.arg("iconEnabledColor", c); }
    let dropdown = dropdown
        .arg("style", text_style)
        .arg("value", "FFLocalizations.resolveCode(Localizations.localeOf(context))")
        .arg("onChanged", "(v) { if (v != null) setAppLanguage(context, v); }")
        .arg("items", format!("FFLocalizations.supportedLocales.map({item}).toList()"));
    Call::new("Container")
        .one_line()
        .arg("width", w)
        .arg("height", h)
        .arg("padding", "const EdgeInsets.symmetric(horizontal: 12.0)")
        .arg("decoration", format!("BoxDecoration(color: {bg}, borderRadius: BorderRadius.circular({:.1}), border: Border.all(color: {border}))", g.number(p, "radius", ws::num(p, k, "radius"))))
        .arg_call("child", Call::new("DropdownButtonHideUnderline").arg_call("child", dropdown))
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5, step 7): `Container(width:, height:, padding:
/// symmetric(horizontal: 12), decoration: … Border.all(…))` (the border adds 1 all round) › `DropdownButton
/// (isExpanded: true)`: as wide as the room, `kMinInteractiveDimension` (48) high. The whole selector is reserved.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::reserved::{self, Dim};
    use crate::layout::{compose, geom::Edges};
    let (width, height) = reserved::dims(cx, &n.props);
    let rule = reserved::RuleBox { w: Dim::Max, h: Dim::Fixed(48.0) };
    let dropdown = compose::single(&mut cx.tree, crate::layout::prim::Prim::Custom(std::rc::Rc::new(rule)), None, "DropdownButton");
    let spec = compose::ContainerSpec { width, height, padding: Some(Edges::symmetric(13.0, 1.0)), child: Some(dropdown), ..Default::default() };
    let b = compose::container(&mut cx.tree, spec);
    reserved::content(cx, n, b)
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(Kind::LanguageSelector).unwrap();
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
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Container(width: 200.0, height: 40.0, padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: Color(0xFF123456), \
            borderRadius: BorderRadius.circular(12.0), border: Border.all(color: FlutterFlowTheme.of(context).primary)), child: DropdownButtonHideUnderline(child: \
            DropdownButton<String>(isExpanded: true, dropdownColor: FlutterFlowTheme.of(context).secondaryBackground, iconEnabledColor: FlutterFlowTheme.of(context).tertiary, \
            style: FlutterFlowTheme.of(context).bodySmall.override(fontSize: 13.0), value:"), "{code}");
        assert!(code.contains("final flag = ffLanguageFlag(locale, 28.0);") && code.contains("[if (flag != null) ...[flag, const SizedBox(width: 6.0)], "), "{code}");
        // Every language has its flag as FlutterFlow's selector gives it ("fr" the French one, not only "fr_FR"), from
        // the table in the widgets file.
        let widgets = crate::codegen::widgets_file(&p).text;
        assert!(widgets.contains("const Map<String, Object> ffLanguageFlags = {") && widgets.contains("  \"fr\": \"fr\",\n") && widgets.contains("Widget? ffLanguageFlag(Locale locale, double size) {"), "{widgets}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["hideFlags"], &view["props"]["backgroundColor"]), (&json!(false), &json!("#123456")));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "backgroundColor": null, "borderRadius": null, "borderColor": null, "dropdownColor": null, "iconEnabledColor": null, "flagSize": null,
            "flagTextGap": null, "hideFlags": null })).unwrap();
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("decoration: BoxDecoration(color: FlutterFlowTheme.of(context).secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: \
            Border.all(color: Color(0x00000000))), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, style:"), "{code}");
        assert!(code.contains("child: Text(ffLanguageName(locale)))).toList()))),"), "{code}");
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
        selector.props.text_align = TextAlignment::End;
        selector.props.text_overflow = Some(TextOverflowMode::Fade);
        p.pages[0].root.children.push(selector);
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("final flag = ffLanguageFlag(locale, (FFAppState().value).toDouble());") && code.contains("children: [if (!(FFAppState().flag) && flag != null) ...[flag, \
            SizedBox(width: (FFAppState().value).toDouble())], Text(ffLanguageName(locale), textAlign: TextAlign.end, overflow: TextOverflow.fade)]));"), "{code}");
    }

    /// The selector names and flags languages as FlutterFlow's does (flutterflow_ui's tables): « français » with the
    /// French flag for « fr » (it showed « fr » and no flag), a picture for Arabic, the locale's own country otherwise.
    #[test]
    fn languages_are_named_and_flagged_as_the_original() {
        assert_eq!((super::language_name("fr"), super::language_name("en"), super::language_name("xx")), ("français".to_string(), "English".to_string(), "xx".to_string()));
        assert_eq!(super::language_flag("fr").as_deref(), Some("fr"));
        assert_eq!(super::language_flag("en").as_deref(), Some("gb"));
        assert_eq!(super::language_flag("ar").as_deref(), Some(""));
        assert_eq!(super::language_flag("xx_CA").as_deref(), Some("ca"));
        assert_eq!(super::language_flag("xx"), None);
        let widgets = crate::codegen::widgets_file(&{ let mut p = Project::blank("L"); p.pages[0].root.children.push(Node::new(Kind::LanguageSelector)); p }).text;
        assert!(widgets.contains("  \"fr\": \"français\",\n") && widgets.contains("String ffLanguageName(Locale locale) =>"), "{widgets}");
    }
}
