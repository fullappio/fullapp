//! CreditCardForm in the widget registry (PLAN_MIGRATION.md, phase 4, family 3): the export's FFCreditCardForm (a
//! helper class of flutter_flow_widgets.dart, written whatever the project uses) on one line, with its rows (spec rows,
//! `ROWS`): obscuring, line spacing, the Text Style (the text block: props of crate::widgets::text, editor
//! right::text_block, without Styling) and the Input Decoration Properties.
//!
//! Text Align is each field's textAlign. Kept as they were: Text Overflow Replacement is shown and saved, never
//! exported (a text field has no overflow; kept inert, decided 17/11, its help says so); the stored `fill` and `gradient_to` (Card
//! color, Gradient To of a new form) have no row and are never exported.

use super::panel::{Editor, PanelCtx, Row};
use super::text::{BOLD, COLOR, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, LINE_THROUGH, OVERFLOW, SHADOWS, TEXT_ALIGN, THEME_STYLE, UNDERLINE};
use super::{spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::{edge, Gen};
use crate::dart::Call;
use crate::model::{Kind, Node, TextAlignment};
use crate::right::spec_ui;
use crate::widget_specs::{h, head, r, F, R};
use egui::Ui;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::CreditCardForm,
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: ROWS,
    title: Some("Credit Card Form"),
    packages: &[],
    stored: &[],
    description: "A credit card form (card number, expiry date, CVV) in one widget («credit_card_form»), with its text style and input decoration.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
};

/// The Credit Card Form rows (right/strips/creditcardform), the Text Style among them.
pub(crate) static ROWS: &[R] = &[
    r("Obscure Card Number", "obscure_number", F::Switch(true)),
    r("Obscure CVV", "obscure_cvv", F::Switch(false)),
    r("Line Spacing", "spacing", F::Num(12.0)),
    r("Text Style", "", F::TextBlock),
    head("Input Decoration Properties"),
    r("Input Border Type", "border_type", F::Choice(&["Outline", "Underline", "None"], "Outline")),
    r("Filled", "filled", F::Switch(true)),
    h("Border Color", "border", F::Color("")), h("Fill Color", "fill", F::Color("Secondary Background")),
    h("Border Width", "border_w", F::Num(1.0)), h("Border Radius", "radius", F::Num(8.0)),
    r("Content Padding", "content_pad", F::Pad(12.0, 12.0, 12.0, 12.0)),
    r("Dense", "dense", F::Switch(false)),
];

const BORDER_TYPES: &[(&str, &str)] = &[("Outline", "outline"), ("Underline", "underline"), ("None", "none")];

static PROPS: [PropSpec; 25] = [
    spec_prop!("obscureNumber", "Obscure Card Number", PropType::Bool, SpecValue::Bool, "obscure_number", Some("obscure_number"), "null: on"),
    spec_prop!("obscureCvv", "Obscure CVV", PropType::Bool, SpecValue::Bool, "obscure_cvv", None, "null: off"),
    // Not `spacing`: the stored `spacing` is another field.
    spec_prop!("lineSpacing", "Line Spacing", PropType::Number, SpecValue::Number, "spacing", Some("spacing"), "«credit_card_form»'s spacing between the fields; null: 12"),
    PropSpec { help: "a theme text style; empty for Body Medium", ..THEME_STYLE },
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
    PropSpec { help: "each field's text alignment (textAlign)", ..TEXT_ALIGN },
    PropSpec { help: "shown in the panel and saved, but no effect on a CreditCardForm: its text fields have no such argument (not exported)", ..OVERFLOW },
    SHADOWS,
    spec_prop!("borderType", "Input Border Type", PropType::Choice(&["outline", "underline", "none"]), SpecValue::Choice(BORDER_TYPES), "border_type", None,
        "«credit_card_form»'s borderType ('Outline', 'Underline' or 'None'); null: outline"),
    spec_prop!("filled", "Filled", PropType::Bool, SpecValue::Bool, "filled", None, "the fields filled with fillColor; null: on"),
    spec_prop!("borderColor", "Border Color", PropType::Color, SpecValue::Color, "border", Some("border"), "null or \"\": the theme's"),
    spec_prop!("fillColor", "Fill Color", PropType::Color, SpecValue::Color, "fill", Some("fill"), "null: Secondary Background; \"\": the theme's"),
    spec_prop!("borderWidth", "Border Width", PropType::Number, SpecValue::Number, "border_w", Some("border_w"), "null: 1"),
    spec_prop!("borderRadius", "Border Radius", PropType::Number, SpecValue::Number, "radius", Some("radius"), "null: 8"),
    spec_prop!("contentPadding", "Content Padding", PropType::Object, SpecValue::Padding, "content_pad", None, "[start, top, end, bottom] inside each field; null: [12, 12, 12, 12]"),
    spec_prop!("dense", "Dense", PropType::Bool, SpecValue::Bool, "dense", None, "null: off"),
];

/// The Credit Card Form section (right/strips/creditcardform).
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];

/// The rows, the Text Style and the Input Decoration Properties.
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    spec_ui(ui, Kind::CreditCardForm, ctx.id, ctx.props, ctx.theme, ctx.bindings, ctx.choices, ctx.custom_icons, ctx.spacing_tokens, 0..usize::MAX);
}

/// FFCreditCardForm on one line: obscuring, spacing, the text style, the decoration (border type, filled, colours,
/// border, radius, padding) and Dense.
pub fn code(g: &Gen, n: &Node) -> Call {
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let border = g.spec_color(p, k, "border");
    let fill = g.spec_color(p, k, "fill");
    Call::new(g.names.credit_card_form).one_line()
        .arg("obscureNumber", g.spec_on(p, k, "obscure_number"))
        .arg("obscureCvv", g.spec_on(p, k, "obscure_cvv"))
        .arg("spacing", format!("{:.1}", g.number(p, "spacing", ws::num(p, k, "spacing"))))
        .arg("textStyle", g.text_style_code(p, if p.style().is_empty() { "Body Medium" } else { p.style() }))
        // Text Style's Text Align, on each field.
        .arg_if(p.text_align() != TextAlignment::Start, "textAlign", || format!("TextAlign.{}", match p.text_align() { TextAlignment::Center => "center", TextAlignment::End => "end", _ => "justify" }))
        .arg("borderType", g.spec_text(p, k, "border_type"))
        .arg("filled", g.spec_on(p, k, "filled"))
        .arg_if(border.is_some(), "borderColor", || border.clone().unwrap_or_default())
        .arg_if(fill.is_some(), "fillColor", || fill.clone().unwrap_or_default())
        .arg("borderWidth", format!("{:.1}", g.number(p, "border_w", ws::num(p, k, "border_w"))))
        .arg("borderRadius", format!("{:.1}", g.number(p, "radius", ws::num(p, k, "radius"))))
        .arg("contentPadding", edge(&ws::pad(p, k, "content_pad")))
        .arg("dense", g.spec_on(p, k, "dense"))
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::FLUTTERFLOW, Kind::CreditCardForm).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["lineSpacing"]["bindable"], json!("spacing"));
        assert_eq!(props["borderType"]["choices"], json!(["outline", "underline", "none"]));
        assert_eq!(props["obscureNumber"]["default"], json!(null));
        assert_eq!(props["themeStyle"]["default"], json!("Body Medium"));
        assert_eq!(props["contentPadding"]["type"], json!("object"));
    }

    /// Decided 17/11: Text Overflow Replacement stays (shown, saved, inert); its help tells the agent it has no effect
    /// on a CreditCardForm.
    #[test]
    fn text_overflow_says_it_has_no_effect() {
        let schema = crate::widgets::schema(&crate::codegen::Names::FLUTTERFLOW, Kind::CreditCardForm).unwrap();
        let help = schema["props"]["overflow"]["help"].as_str().unwrap();
        assert!(help.contains("no effect on a CreditCardForm") && help.contains("no such argument"), "{help}");
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("CreditCardForm");
        let card = Node::new(Kind::CreditCardForm);
        let id = card.id;
        p.pages[0].root.children.push(card);
        let set = json!({ "obscureNumber": false, "obscureCvv": true, "lineSpacing": 16, "borderType": "underline", "filled": false, "borderColor": "#FF5722", "fillColor": "",
            "borderWidth": 2, "borderRadius": 12.5, "contentPadding": [8, 4, 8, 4], "dense": true, "themeStyle": "Body Small", "fontSize": 15 });
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.spec.get("spacing").map(String::as_str), n.props.spec.get("border_type").map(String::as_str), n.props.spacing()), (Some("16"), Some("Underline"), Node::new(Kind::CreditCardForm).props.spacing()));
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        let expected = "            FFCreditCardForm(obscureNumber: false, obscureCvv: true, spacing: 16.0, textStyle: FlutterFlowTheme.of(context).bodySmall.override(fontSize: 15.0), borderType: 'Underline', filled: false, borderColor: Color(0xFFFF5722), borderWidth: 2.0, borderRadius: 12.5, contentPadding: EdgeInsetsDirectional.fromSTEB(8.0, 4.0, 8.0, 4.0), dense: true),\n";
        assert!(code.contains(expected), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["lineSpacing"], &view["props"]["borderType"], &view["props"]["fillColor"], &view["props"]["contentPadding"]), (&json!(16), &json!("underline"), &json!(""), &json!([8, 4, 8, 4])));
        assert!(view["props"].get("spec").is_none(), "{view}");
        assert!(crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "contentPadding": [1, 2] }) }).is_err());
    }

    /// Text Align of the Text Style aligns the fields' text (bug: shown and saved, never exported).
    #[test]
    fn text_align_is_exported() {
        let mut p = Project::blank("Bugs");
        let mut card = Node::new(Kind::CreditCardForm);
        *card.props.text_align_mut() = crate::model::TextAlignment::Center;
        p.pages[0].root.children = vec![card, Node::new(Kind::CreditCardForm)];
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert_eq!(code.matches("textAlign: ").count(), 1, "{code}");
        assert!(code.contains("textStyle: FlutterFlowTheme.of(context).bodyMedium, textAlign: TextAlign.center,"), "{code}");
        let widgets = crate::codegen::widgets_file(&p).text;
        assert_eq!(widgets.matches("textAlign: textAlign,").count(), 3, "{widgets}");
    }
}

/// `code()` lowered (conception § 3.5, step 6): FFCreditCardForm as flutter_flow_widgets.dart builds it,
/// `Column(min, [TextFormField('Card number'), SizedBox(height: spacing), Row([Expanded(TextFormField('MM/YY')),
/// SizedBox(width: spacing), Expanded(TextFormField('CVV'))])])`, each field its `_decoration(label)` (the border
/// type, `Colors.grey` without a border colour) through `layout::forms::text_form_field`.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose;
    use crate::layout::forms::{self as f, Dart};
    let d = Dart::parse(&code(&Gen::new(cx.project), n).flat()).unwrap_or_default();
    let spacing = d.num("spacing").unwrap_or(12.0);
    let style = d.get("textStyle").map(str::to_string).unwrap_or_else(|| crate::codegen::style(crate::codegen::Names::of(cx.project), "bodyMedium"));
    let align = d.get("textAlign").unwrap_or("TextAlign.start").to_string();
    let side = format!("BorderSide(color: {}, width: {})", d.get("borderColor").unwrap_or("Color(0xFF9E9E9E)"), d.get("borderWidth").unwrap_or("1.0"));
    let border = match d.get("borderType").and_then(f::dart_string).as_deref() {
        Some("None") => "InputBorder.none".to_string(),
        Some("Underline") => format!("UnderlineInputBorder(borderSide: {side})"),
        _ => format!("OutlineInputBorder(borderSide: {side}, borderRadius: BorderRadius.circular({}))", d.get("borderRadius").unwrap_or("8.0")),
    };
    let field = |cx: &mut crate::layout::BuildCx, label: &str, obscure: bool| {
        let decoration = format!(
            "InputDecoration(labelText: '{label}', filled: {}, fillColor: {}, border: {border}, enabledBorder: {border}, contentPadding: {}, isDense: {})",
            d.get("filled").unwrap_or("true"),
            d.get("fillColor").unwrap_or("null"),
            d.get("contentPadding").unwrap_or("null"),
            d.get("dense").unwrap_or("false"),
        );
        let tff = Dart::parse(&format!("TextFormField(obscureText: {obscure}, style: {style}, textAlign: {align}, decoration: {decoration})")).unwrap_or_default();
        f::text_form_field(cx, &tff, "", None, None)
    };
    let number = field(cx, "Card number", d.flag("obscureNumber").unwrap_or(true));
    let gap = compose::sized_box(&mut cx.tree, None, Some(spacing), None);
    let expiry = field(cx, "MM/YY", false);
    let expiry = compose::expanded(&mut cx.tree, 1, expiry);
    let between = compose::sized_box(&mut cx.tree, Some(spacing), None, None);
    let cvv = field(cx, "CVV", d.flag("obscureCvv").unwrap_or(false));
    let cvv = compose::expanded(&mut cx.tree, 1, cvv);
    let row = compose::flex(&mut cx.tree, crate::layout::prim::FlexSpec::default(), &[expiry, between, cvv]);
    f::column_min(cx, &[number, gap, row])
}
