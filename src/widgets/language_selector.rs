//! LanguageSelector in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): a Container holding a
//! DropdownButton of the app's languages (`FFLocalizations.supportedLocales`, the project's localisation written by
//! crate::localization), the current one chosen (`FFLocalizations.resolveCode`), `setAppLanguage` on change; each
//! language with its country's flag emoji (worked out from the language code at run time) unless Hide Flags is on. Its
//! colours, radius, border, flag size and gap, and its text style (the text block: props of crate::widgets::text, editor
//! right::text_block without Styling). No package or helper class. Its rows are spec rows (`ROWS`); Width and Height are
//! the widget's own stored `width` / `height` (the size pair, ⚙ "width" / "height"), common stored fields.
//!
//! Kept as they were (PLAN_MIGRATION.md, bugs): the ⚙ of Flag & Text Gap and Hide Flags aren't exported, nor Text Align
//! and Text Overflow Replacement; the stored `options` (four language names), `radius`, `border_color` and `fill` of a
//! new selector have no row and are never exported (the languages are the project's).

use super::panel::{spec_rows, Editor, Row};
use super::text::{BOLD, COLOR, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, LINE_THROUGH, OVERFLOW, SHADOWS, TEXT_ALIGN, THEME_STYLE, UNDERLINE};
use super::{spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node};
use crate::widget_specs::{h, r, F, R};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::LanguageSelector,
    description: "A dropdown of the app's languages (the project's localisation) that sets the app language, each with its country's flag unless hideFlags: its \
        colours, corners, border, flag size and gap, and text style. Width and Height are the widget's stored width / height.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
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
    spec_prop!("flagTextGap", "Flag & Text Gap", PropType::Number, SpecValue::Number, "gap", Some("gap"), "between a flag and its language; null or \"\": 8; its ⚙ isn't exported"),
    spec_prop!("hideFlags", "Hide Flags", PropType::Bool, SpecValue::Bool, "hide_flags", Some("hide_flags"), "the languages without their flags; null: on; its ⚙ isn't exported"),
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
    PropSpec { help: "shown in the panel; not exported", ..TEXT_ALIGN },
    SHADOWS,
    PropSpec { help: "shown in the panel; not exported", ..OVERFLOW },
];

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
    let item = if ws::on(p, k, "hide_flags") {
        "(locale) => DropdownMenuItem(value: locale.toString(), child: Text(locale.toString()))".to_string()
    } else {
        // emoji_flag_converter's conversion: each letter of the country code to its regional indicator symbol.
        format!("(locale) {{ final region = (locale.countryCode ?? '').toUpperCase(); final flag = region.length == 2 ? String.fromCharCodes(region.codeUnits.map((c) => c + 127397)) : ''; return DropdownMenuItem(value: locale.toString(), child: Row(mainAxisSize: MainAxisSize.min, children: [if (flag.isNotEmpty) ...[Text(flag, style: const TextStyle(fontSize: {:.1})), const SizedBox(width: {:.1})], Text(locale.toString())])); }}",
            g.number(p, "flag", ws::num(p, k, "flag")), ws::opt(p, k, "gap").unwrap_or(8.0))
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
        assert!(code.contains("Text(flag, style: const TextStyle(fontSize: 28.0)), const SizedBox(width: 6.0)"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["hideFlags"], &view["props"]["backgroundColor"]), (&json!(false), &json!("#123456")));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "backgroundColor": null, "borderRadius": null, "borderColor": null, "dropdownColor": null, "iconEnabledColor": null, "flagSize": null,
            "flagTextGap": null, "hideFlags": null })).unwrap();
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("decoration: BoxDecoration(color: FlutterFlowTheme.of(context).secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: \
            Border.all(color: Color(0x00000000))), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, style:"), "{code}");
        assert!(code.contains("child: Text(locale.toString()))).toList()))),"), "{code}");
        let e = set(&mut p, json!({ "hideFlags": "maybe" })).unwrap_err();
        assert!(e.contains("\"hideFlags\" can't be \"maybe\""), "{e}");
    }
}
