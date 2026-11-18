//! LanguageSelector in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): a Container holding a
//! DropdownButton of the app's languages (`FFLocalizations.supportedLocales`, the project's localisation written by
//! crate::localization), the current one chosen (`FFLocalizations.resolveCode`), `setAppLanguage` on change; each
//! language with its country's flag emoji (worked out from the language code at run time) unless Hide Flags is on. Its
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
    let mut language = Call::new("Text").inline("locale.toString()");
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
        // emoji_flag_converter's conversion: each letter of the country code to its regional indicator symbol. The flag's
        // size and the gap (or their variables: not const then).
        let (size, gap) = (g.number(p, "flag", ws::num(p, k, "flag")), g.number(p, "gap", ws::opt(p, k, "gap").unwrap_or(8.0)));
        let constant = |key: &str| if p.bindings.contains_key(key) { "" } else { "const " };
        let shown = hide.map(|h| format!("!({h}) && ")).unwrap_or_default();
        format!("(locale) {{ final region = (locale.countryCode ?? '').toUpperCase(); final flag = region.length == 2 ? String.fromCharCodes(region.codeUnits.map((c) => c + 127397)) : ''; return DropdownMenuItem(value: locale.toString(), child: Row(mainAxisSize: MainAxisSize.min, children: [if ({shown}flag.isNotEmpty) ...[Text(flag, style: {}TextStyle(fontSize: {size:.1})), {}SizedBox(width: {gap:.1})], {language}])); }}",
            constant("flag"), constant("gap"))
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
/// symmetric(horizontal: 12), decoration: BoxDecoration(color:, borderRadius:, border: Border.all(color:)))` (the border
/// adds 1 all round) › `DropdownButton<String>(isExpanded: true, style:)` without its underline (dropdown.dart
/// `_DropdownButtonState.build`): `DefaultTextStyle(style)` › `Row(spaceBetween, min)` of `Expanded(IndexedStack(centerStart,
/// [SizedBox(height: 48) › DropdownMenuItem]))` and `Icon(Icons.arrow_drop_down, 24)` in `iconEnabledColor`
/// (`Colors.grey.shade700` unset); the item shown is the app's language (the preview language, else the default),
/// `ConstrainedBox(minHeight: 48) › Align(centerStart)` › its flag (a country code's emoji, `TextStyle(fontSize:)`) and
/// gap unless Hide Flags, then `Text(locale.toString())`. The style replaces the inherited one (`DefaultTextStyle`).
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
    let default = crate::settings::get(cx.project, "lang.default", "en").replace('-', "_");
    let preview = crate::settings::get(cx.project, "lang.preview", &default).replace('-', "_");
    // The language picked in the preview's menu (`RtVal.sel`, an index of `codes`), else the Display Language.
    let picked = crate::layout::forms::rt_val(cx, n).and_then(|v| v.sel).filter(|_| cx.preview()).and_then(|i| codes.get(i).cloned());
    let code = picked.or_else(|| [preview, default].into_iter().find(|c| codes.contains(c))).unwrap_or_else(|| codes[0].clone());
    let g = crate::codegen::Gen::new(cx.project);
    let text_style = g.text_style_code(p, if p.style.is_empty() { "Body Medium" } else { &p.style });
    let mut span = style::dart_span(cx, &text_style, code.clone(), style::NOTHING);
    if span.color.is_none() {
        span.color = Some(style::M3_ON_SURFACE);
    }
    let align = match p.text_align {
        crate::model::TextAlignment::Center => TextAlign::Center,
        crate::model::TextAlignment::End => TextAlign::End,
        crate::model::TextAlignment::Justify => TextAlign::Justify,
        crate::model::TextAlignment::Start => TextAlign::Start,
    };
    let language = reserved::span_text(cx, span.clone(), align, None);
    // `(locale.countryCode ?? '').toUpperCase()`: the regional indicators of a two-letter country.
    let region: String = code.split('_').skip(1).filter(|part| part.len() != 4).last().unwrap_or("").to_uppercase();
    let flag: String = if region.len() == 2 && region.chars().all(|c| c.is_ascii_uppercase()) {
        region.chars().map(|c| char::from_u32(c as u32 + 127397).unwrap_or(c)).collect()
    } else {
        String::new()
    };
    let item = if ws::on(p, k, "hide_flags") || flag.is_empty() {
        language
    } else {
        let mut flag_span = span.clone();
        flag_span.text = flag;
        flag_span.font_size = ws::num(p, k, "flag") as f64;
        let flag = reserved::span_text(cx, flag_span, TextAlign::Start, None);
        let gap = compose::sized_box(&mut cx.tree, Some(ws::opt(p, k, "gap").unwrap_or(8.0) as f64), None, None);
        let row = FlexSpec { direction: Axis::Horizontal, main_axis_size: MainAxisSize::Min, ..FlexSpec::default() };
        compose::flex(&mut cx.tree, row, &[flag, gap, language])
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
    let icon = super::icon::icon_box(cx, "arrow_drop_down", 24.0, icon_color);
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
        crate::settings::set_rows(&mut p, "lang.list", &[vec!["en".into(), "English".into()], vec!["fr".into(), "French".into()]]);
        let selector = Node::new(Kind::LanguageSelector);
        let id = selector.id;
        p.pages[0].root.children.push(selector);
        let codes = crate::localization::codes(&p);
        assert_eq!(codes, ["en", "fr"]);
        let mut rt = crate::canvas::editor_runtime(&p);
        let shown = |rt: &crate::render::Runtime| crate::layout::built_texts_and_icons(&p, rt, crate::layout::Mode::Exact).0;
        assert!(shown(&rt).contains(&codes[0]), "{:?}", shown(&rt));
        rt.vals.entry(id).or_default().sel = Some(1);
        assert!(shown(&rt).contains(&codes[1]) && !shown(&rt).contains(&codes[0]), "{:?}", shown(&rt));
    }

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
        assert!(code.contains("children: [if (!(FFAppState().flag) && flag.isNotEmpty) ...[Text(flag, style: TextStyle(fontSize: (FFAppState().value).toDouble())), \
            SizedBox(width: (FFAppState().value).toDouble())], Text(locale.toString(), textAlign: TextAlign.end, overflow: TextOverflow.fade)]));"), "{code}");
    }
}
