use crate::export::codegen::{Gen, dart_str, edge};
use crate::core::dart::Call;
use crate::core::model::{Kind, Node};
use crate::editor::property::widget_specs::{F, R, h, head, r};
use super::text::{BOLD, COLOR, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, LINE_THROUGH, OVERFLOW, SHADOWS, TEXT_ALIGN, THEME_STYLE, UNDERLINE};
use super::{PropSpec, PropType, SpecValue, WidgetSpec, options, set_spec_lines, spec_lines, spec_prop};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::CheckboxGroup,
    label: "CheckboxGroup",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: ROWS,
    title: None,
    packages: &[],
    stored: &[],
    description: "A checkbox for each option («checkbox_group»); the page keeps the options ticked. The options can come from a list variable (binding \"options\").",
    props: &PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e952}'),
    value: None,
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
    *p.options_mut() = vec!["Option 1".into(), "Option 2".into(), "Option 3".into()];
}

pub(crate) static ROWS: &[R] = &[
    r("Disable", "disabled", F::Switch(false)),
    r("Item Padding", "item_pad", F::Pad(0.0, 0.0, 0.0, 0.0)),
    head("Checkbox Style"),
    h("Checked Color", "checked", F::Color("Primary")), h("Check Border Color", "border", F::Color("Secondary Text")),
    h("Check Color", "check", F::Color("Info")),
    r("Border Radius", "radius", F::Num(4.0)),
    head("Label Style"),
    r("Label Padding", "label_pad", F::Pad(0.0, 0.0, 0.0, 0.0)),
    r("Checked Label Text Style", "", F::TextBlock),
    head("Unchecked Label Text Style"),
    r("Theme Text Style", "unchecked.style", F::Style("Body Medium")),
    h("Font Size", "unchecked.size", F::Opt), h("Text Color", "unchecked.color", F::Color("")),
];

static PROPS: [PropSpec; 26] = [
    options::OPTIONS,
    PropSpec { name: "initiallySelected", label: "Initially Selected", ty: PropType::Object, optional: true, help: "the options ticked at the start, a list of texts (empty ones are left out); null: none",
        binding: None, fields: &["spec.initial"],
        get: |p| spec_lines(p, "initial"), set: |p, v| set_spec_lines(p, "initial", "initiallySelected", v), ff: None, dart: None },
    spec_prop!("disabled", "Disable", PropType::Bool, SpecValue::Bool, "disabled", Some("disabled"), "null: off"),
    spec_prop!("itemPadding", "Item Padding", PropType::Object, SpecValue::Padding, "item_pad", None, "[start, top, end, bottom] around each option; null: none"),
    spec_prop!("activeColor", "Checked Color", PropType::Color, SpecValue::Color, "checked", Some("checked"), "the box's fill when checked; null: Primary; \"\": Flutter's own"),
    spec_prop!("checkboxBorderColor", "Check Border Color", PropType::Color, SpecValue::Color, "border", Some("border"), "null: Secondary Text; \"\": Flutter's own"),
    spec_prop!("checkColor", "Check Color", PropType::Color, SpecValue::Color, "check", Some("check"), "the tick's colour; null: Info; \"\": Flutter's own"),
    spec_prop!("borderRadius", "Border Radius", PropType::Number, SpecValue::Number, "radius", Some("radius"), "the box's corners; null: 4"),
    spec_prop!("labelPadding", "Label Padding", PropType::Object, SpecValue::Padding, "label_pad", None, "[start, top, end, bottom] around each label; null: none"),
    PropSpec { help: "the checked label's theme text style (textStyle); empty for Body Medium", ..THEME_STYLE },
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
    PropSpec { help: "shown in the panel; not exported", ..TEXT_ALIGN },
    PropSpec { help: "shown in the panel; not exported", ..OVERFLOW },
    spec_prop!("uncheckedThemeStyle", "Theme Text Style", PropType::Text, SpecValue::Text, "unchecked.style", None, "the unchecked labels' theme text style (uncheckedTextStyle); null: Body Medium"),
    spec_prop!("uncheckedFontSize", "Font Size", PropType::Number, SpecValue::Number, "unchecked.size", Some("unchecked.size"), "null or \"\": the style's"),
    spec_prop!("uncheckedTextColor", "Text Color", PropType::Color, SpecValue::Color, "unchecked.color", Some("unchecked.color"), "null or \"\": the style's"),
];

pub(crate) fn code(g: &Gen, n: &Node) -> Call {
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let initial: Vec<String> = ws::text(p, k, "initial").split('\n').filter(|s| !s.is_empty()).map(|s| dart_str(s)).collect();
    let mut c = Call::new(g.names.checkbox_group).one_line()
        .arg("options", options::options_code(g, p, &options::written(g, p)))
        .arg("initiallySelected", match crate::core::bindings::dart_value(g.project, p, "initial") {
            Some(v) if p.bindings.get("initial").and_then(|b| crate::core::bindings::declared(g.project, b)).is_some_and(|d| d.is_list) => format!("{v}.toList()"),
            Some(v) => format!("[{v}]"),
            None => format!("[{}]", initial.join(", ")),
        })
        .arg("disabled", if ws::on(p, k, "disabled") { crate::core::bindings::dart_value(g.project, p, "disabled").unwrap_or_else(|| "true".into()) } else { "false".into() })
        .arg("itemPadding", edge(&ws::pad(p, k, "item_pad")))
        .arg("labelPadding", edge(&ws::pad(p, k, "label_pad")))
        .arg("borderRadius", format!("{:.1}", g.number(p, "radius", ws::num(p, k, "radius"))))
        .arg("textStyle", g.text_style_code(p, if p.style().is_empty() { "Body Medium" } else { p.style() }))
        .arg("uncheckedTextStyle", { let u = crate::editor::property::widget_specs::spec_style(p, k, "unchecked"); g.text_style_code(&u, if u.style().is_empty() { "Body Medium" } else { u.style() }) });
    for (key, arg) in [("checked", "activeColor"), ("border", "checkboxBorderColor"), ("check", "checkColor")] {
        if let Some(color) = g.spec_color(p, k, key) { c = c.arg(arg, color); }
    }
    use crate::core::model::Trigger;
    if n.flows.iter().any(|f| matches!(f.trigger, Trigger::OnChanged | Trigger::OnSelected) && !f.actions.is_empty()) {
        let (head, body) = super::value::on_changed(g, n, "vals");
        return c.arg_callback("onChanged", head, body);
    }
    c.arg("onChanged", format!("(vals) => safeSetState(() {{ _values['{}'] = vals; }})", n.id))
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::CheckboxGroup).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["options"]["default"], json!(["Option 1", "Option 2", "Option 3"]));
        assert_eq!(props["initiallySelected"]["default"], json!(null));
        assert_eq!(props["activeColor"]["bindable"], json!("checked"));
        assert_eq!(props["color"]["default"], json!(null));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("CheckboxGroup");
        let group = Node::new(Kind::CheckboxGroup);
        let id = group.id;
        p.pages[0].root.children.push(group);
        let set = json!({ "options": ["Tea", "Coffee", "It's"], "initiallySelected": ["Coffee", "It's"], "disabled": true, "itemPadding": [4, 0, 4, 0], "activeColor": "Secondary",
            "checkboxBorderColor": "#80112233", "checkColor": "", "borderRadius": 6.5, "labelPadding": [8, 2, 8, 2], "uncheckedThemeStyle": "Label Large", "uncheckedTextColor": "Error",
            "themeStyle": "Body Large" });
        crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.spec.get("initial").map(String::as_str), n.props.spec.get("border").map(String::as_str)), (Some("Coffee\nIt's"), Some("#11223380")));
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = format!("            FullCheckboxGroup(options: ['Tea', 'Coffee', 'It\\'s'], initiallySelected: ['Coffee', 'It\\'s'], disabled: true, itemPadding: EdgeInsetsDirectional.fromSTEB(4.0, 0.0, 4.0, 0.0), labelPadding: EdgeInsetsDirectional.fromSTEB(8.0, 2.0, 8.0, 2.0), borderRadius: 6.5, textStyle: context.appTextStyles.bodyLarge, uncheckedTextStyle: context.appTextStyles.labelLarge.override(color: context.appColors.error), activeColor: context.appColors.secondary, checkboxBorderColor: Color(0x80112233), onChanged: (vals) => safeSetState(() {{ _values['{id}'] = vals; }})),\n");
        assert!(code.contains(&expected), "{code}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["checkboxBorderColor"], &view["props"]["borderRadius"], &view["props"]["checkColor"]), (&json!("#80112233"), &json!(6.5), &json!("")));
        assert!(view["props"].get("spec").is_none(), "{view}");
        assert!(crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "itemPadding": "wide" }) }).is_err());
    }
}
