use crate::export::codegen::{Gen, edge};
use crate::core::dart::Call;
use crate::core::model::{Kind, Node, TextAlignment};
use crate::editor::property::widget_specs::{F, R, h, head, r};
use super::text::{BOLD, COLOR, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, LINE_THROUGH, OVERFLOW, SHADOWS, TEXT_ALIGN, THEME_STYLE, UNDERLINE};
use super::{PropSpec, PropType, SpecValue, WidgetSpec, spec_prop};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::CreditCardForm,
    label: "CreditCardForm",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: ROWS,
    title: Some("Credit Card Form"),
    packages: &[],
    stored: &[],
    description: "A credit card form (card number, expiry date, CVV) in one widget («credit_card_form»), with its text style and input decoration.",
    props: &PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("material", '\u{e19f}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &["Obscure Card Number"],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    p.width_mode = SizeMode::Fill;
    *p.fill_mut() = ColorRef::theme("Primary");
    *p.gradient_to_mut() = ColorRef::theme("Tertiary");
}

pub(crate) static ROWS: &[R] = &[
    r("Obscure Card Number", "obscure_number", F::Switch(true)),
    r("Obscure CVV", "obscure_cvv", F::Switch(false)),
    r("Line Spacing", "spacing", F::Num(12.0)),
    r("Text Style", "", F::TextBlock),
    head("Input Decoration Properties"),
    r("Input Border Type", "border_type", F::Choice(&["Outline", "Underline", "None"], "Outline")),
    r("Filled", "filled", F::Switch(true)),
    h("Border Color", "border", F::Color("")), h("Fill Color", "fill", F::Color("Secondary Background")),
    h("Border Width", "border_w", F::Opt), h("Border Radius", "radius", F::Num(8.0)),
    r("Content Padding", "content_pad", F::Pad(0.0, 0.0, 0.0, 0.0)),
    r("Dense", "dense", F::Switch(false)),
];

const BORDER_TYPES: &[(&str, &str)] = &[("Outline", "outline"), ("Underline", "underline"), ("None", "none")];

static PROPS: [PropSpec; 25] = [
    spec_prop!("obscureNumber", "Obscure Card Number", PropType::Bool, SpecValue::Bool, "obscure_number", Some("obscure_number"), "null: on").with_ff("creditCardForm.obscureCardValue"),
    spec_prop!("obscureCvv", "Obscure CVV", PropType::Bool, SpecValue::Bool, "obscure_cvv", Some("obscure_cvv"), "null: off").with_ff("creditCardForm.obscureCvvValue"),
    spec_prop!("lineSpacing", "Line Spacing", PropType::Number, SpecValue::Number, "spacing", Some("spacing"), "«credit_card_form»'s spacing between the fields; null: 12").with_ff("creditCardForm.spacingValue"),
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
    spec_prop!("filled", "Filled", PropType::Bool, SpecValue::Bool, "filled", None, "the fields filled with fillColor; null: on").with_ff("creditCardForm.inputDecoration.filledValue"),
    spec_prop!("borderColor", "Border Color", PropType::Color, SpecValue::Color, "border", Some("border"), "null or \"\": the theme's").with_ff("creditCardForm.inputDecoration.borderColorValue"),
    spec_prop!("fillColor", "Fill Color", PropType::Color, SpecValue::Color, "fill", Some("fill"), "null: Secondary Background; \"\": the theme's").with_ff("creditCardForm.inputDecoration.fillColorValue"),
    spec_prop!("borderWidth", "Border Width", PropType::Number, SpecValue::Number, "border_w", Some("border_w"), "null or \"\": 1 (not written)").with_ff("creditCardForm.inputDecoration.borderWidthValue"),
    spec_prop!("borderRadius", "Border Radius", PropType::Number, SpecValue::Number, "radius", Some("radius"), "null: 8"),
    spec_prop!("contentPadding", "Content Padding", PropType::Object, SpecValue::Padding, "content_pad", None, "[start, top, end, bottom] inside each field; null: none (the theme's)"),
    spec_prop!("dense", "Dense", PropType::Bool, SpecValue::Bool, "dense", None, "null: off").with_ff("creditCardForm.inputDecoration.denseValue"),
];

pub(crate) fn code(g: &Gen, n: &Node) -> Call {
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let border = g.spec_color(p, k, "border");
    let fill = g.spec_color(p, k, "fill");
    Call::new(g.names.credit_card_form).one_line()
        .arg("obscureNumber", g.spec_on(p, k, "obscure_number"))
        .arg("obscureCvv", g.spec_on(p, k, "obscure_cvv"))
        .arg("spacing", format!("{:.1}", g.number(p, "spacing", ws::num(p, k, "spacing"))))
        .arg("textStyle", g.text_style_code(p, if p.style().is_empty() { "Body Medium" } else { p.style() }))
        .arg_if(p.text_align() != TextAlignment::Start, "textAlign", || format!("TextAlign.{}", match p.text_align() { TextAlignment::Center => "center", TextAlignment::End => "end", _ => "justify" }))
        .arg("borderType", g.spec_text(p, k, "border_type"))
        .arg("filled", g.spec_on(p, k, "filled"))
        .arg_if(border.is_some(), "borderColor", || border.clone().unwrap_or_default())
        .arg_if(fill.is_some(), "fillColor", || fill.clone().unwrap_or_default())
        .arg_if(p.bindings.contains_key("border_w") || ws::opt(p, k, "border_w").is_some(), "borderWidth", || format!("{:.1}", g.number(p, "border_w", ws::num(p, k, "border_w"))))
        .arg("borderRadius", format!("{:.1}", g.number(p, "radius", ws::num(p, k, "radius"))))
        .arg_if(ws::pad(p, k, "content_pad").iter().any(|v| *v != 0.0), "contentPadding", || edge(&ws::pad(p, k, "content_pad")))
        .arg("dense", g.spec_on(p, k, "dense"))
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::CreditCardForm).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["lineSpacing"]["bindable"], json!("spacing"));
        assert_eq!(props["borderType"]["choices"], json!(["outline", "underline", "none"]));
        assert_eq!(props["obscureNumber"]["default"], json!(null));
        assert_eq!(props["themeStyle"]["default"], json!("Body Medium"));
        assert_eq!(props["contentPadding"]["type"], json!("object"));
    }

    #[test]
    fn text_overflow_says_it_has_no_effect() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::CreditCardForm).unwrap();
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
        crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.spec.get("spacing").map(String::as_str), n.props.spec.get("border_type").map(String::as_str), n.props.spacing()), (Some("16"), Some("Underline"), Node::new(Kind::CreditCardForm).props.spacing()));
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = "            FullCreditCardForm(obscureNumber: false, obscureCvv: true, spacing: 16.0, textStyle: context.appTextStyles.bodySmall.override(fontSize: 15.0), borderType: 'Underline', filled: false, borderColor: Color(0xFFFF5722), borderWidth: 2.0, borderRadius: 12.5, contentPadding: EdgeInsetsDirectional.fromSTEB(8.0, 4.0, 8.0, 4.0), dense: true),\n";
        assert!(code.contains(expected), "{code}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["lineSpacing"], &view["props"]["borderType"], &view["props"]["fillColor"], &view["props"]["contentPadding"]), (&json!(16), &json!("underline"), &json!(""), &json!([8, 4, 8, 4])));
        assert!(view["props"].get("spec").is_none(), "{view}");
        assert!(crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "contentPadding": [1, 2] }) }).is_err());
    }

    #[test]
    fn text_align_is_exported() {
        let mut p = Project::blank("Bugs");
        let mut card = Node::new(Kind::CreditCardForm);
        *card.props.text_align_mut() = crate::core::model::TextAlignment::Center;
        p.pages[0].root.children = vec![card, Node::new(Kind::CreditCardForm)];
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert_eq!(code.matches("textAlign: ").count(), 1, "{code}");
        assert!(code.contains("textStyle: context.appTextStyles.bodyMedium, textAlign: TextAlign.center,"), "{code}");
        let widgets = crate::export::codegen::widgets_file(&p).text;
        assert_eq!(widgets.matches("textAlign: textAlign,").count(), 3, "{widgets}");
    }
}
