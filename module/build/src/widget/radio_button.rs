use crate::export::codegen::{Gen, dart_str, edge, focus_border_props_named};
use crate::core::dart::Call;
use crate::core::model::{Kind, Node};
use crate::editor::property::widget_specs::{F, R, h, head, r};
use serde_json::json;
use super::text::{BOLD, COLOR, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, LINE_THROUGH, OVERFLOW, SHADOWS, TEXT_ALIGN, THEME_STYLE, UNDERLINE};
use super::{PropSpec, PropType, SpecValue, WidgetSpec, from, options, spec_prop};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::RadioButton,
    label: "RadioButton",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: ROWS,
    title: None,
    packages: &[],
    stored: &[],
    description: "Radio buttons, one per option («radio_button»), whose choice the page keeps; its On Selected actions run when one is picked. The options can come from a list variable (binding \"options\").",
    props: &PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e919}'),
    value: Some(super::WidgetValue { ty: crate::core::model::VarType::String, initial: Some(super::empty_value), focus: false }),
    triggers: &[crate::core::model::Trigger::OnSelected],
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
    p.form_mut().initial_option = "Option 1".into();
    *p.color_mut() = ColorRef::theme("Secondary Text");
}

pub(crate) static ROWS: &[R] = &[
    r("Change Selected Text Style", "selected.custom", F::Switch(true)),
    head("Radio Button Selected Text Style"),
    r("Theme Text Style", "selected.style", F::Style("Body Medium")).when("selected.custom"),
    h("Font Size", "selected.size", F::Opt).when("selected.custom"), h("Text Color", "selected.color", F::Color("Primary Text")).when("selected.custom"),
    head("Radio Button Properties"),
    h("Option Height", "height", F::Num(32.0)), h("Option Width", "width", F::Opt),
    r("Option Spacing", "spacing", F::Opt),
    r("Margin", "margin", F::Pad(0.0, 0.0, 0.0, 0.0)),
    r("Axis", "axis", F::Choice(&["Vertical", "Horizontal"], "Vertical")),
    r("Alignment", "align", F::Choice(&["Start", "Center", "End"], "Start")),
    r("Button Position", "position", F::Choice(&["Left", "Right"], "Left")),
    h("Selected Color", "selected_color", F::Color("Primary")), h("Unselected Color", "unselected_color", F::Color("Secondary Text")),
    r("Allow Unselected", "allow_unselected", F::Switch(false)),
    r("Disable", "disable", F::Switch(false)),
];

const AXES: &[(&str, &str)] = &[("Vertical", "vertical"), ("Horizontal", "horizontal")];

const ALIGNMENTS: &[(&str, &str)] = &[("Start", "start"), ("Center", "center"), ("End", "end")];

const POSITIONS: &[(&str, &str)] = &[("Left", "left"), ("Right", "right")];

static PROPS: [PropSpec; 31] = [
    options::OPTIONS,
    PropSpec { name: "initialValue", label: "Initial Option", ty: PropType::Text, optional: false, help: "the option chosen at the start; empty for none", binding: None, fields: &["form.initial_option"],
        get: |p| json!(p.form().initial_option), set: |p, v| { p.form_mut().initial_option = from("initialValue", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { help: "a theme text style; empty for Body Medium", ..THEME_STYLE },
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
    spec_prop!("changeSelectedTextStyle", "Change Selected Text Style", PropType::Bool, SpecValue::Bool, "selected.custom", None, "the selected option's own text style (selectedTextStyle); null: on"),
    spec_prop!("selectedThemeStyle", "Theme Text Style", PropType::Text, SpecValue::Text, "selected.style", None, "the selected option's theme text style; null: Body Medium"),
    spec_prop!("selectedFontSize", "Font Size", PropType::Number, SpecValue::Number, "selected.size", Some("selected.size"), "the selected option's font size; null or \"\": the style's"),
    spec_prop!("selectedTextColor", "Text Color", PropType::Color, SpecValue::Color, "selected.color", Some("selected.color"), "the selected option's text colour; null: Primary Text; \"\": the style's"),
    spec_prop!("optionHeight", "Option Height", PropType::Number, SpecValue::Number, "height", Some("height"), "each option's height; null: 32"),
    spec_prop!("optionWidth", "Option Width", PropType::Number, SpecValue::Number, "width", Some("width"), "each option's width; null or \"\": unset"),
    spec_prop!("optionSpacing", "Option Spacing", PropType::Number, SpecValue::Number, "spacing", Some("spacing"), "Flutter's spacing between options; null or \"\": unset"),
    spec_prop!("margin", "Margin", PropType::Object, SpecValue::Padding, "margin", None, "[start, top, end, bottom]; null: none"),
    spec_prop!("direction", "Axis", PropType::Choice(&["vertical", "horizontal"]), SpecValue::Choice(AXES), "axis", None, "null: vertical"),
    spec_prop!("alignment", "Alignment", PropType::Choice(&["start", "center", "end"]), SpecValue::Choice(ALIGNMENTS), "align", None, "WrapAlignment of the options; null: start"),
    spec_prop!("buttonPosition", "Button Position", PropType::Choice(&["left", "right"]), SpecValue::Choice(POSITIONS), "position", None, "right: the radio after its label (Flutter's buttonOnRight); null: left"),
    spec_prop!("radioButtonColor", "Selected Color", PropType::Color, SpecValue::Color, "selected_color", Some("selected_color"), "null: Primary; \"\": Flutter's own"),
    spec_prop!("inactiveRadioButtonColor", "Unselected Color", PropType::Color, SpecValue::Color, "unselected_color", Some("unselected_color"), "null: Secondary Text; \"\": Flutter's own"),
    spec_prop!("toggleable", "Allow Unselected", PropType::Bool, SpecValue::Bool, "allow_unselected", None, "a second tap unselects; null: off"),
    spec_prop!("isDisabled", "Disable", PropType::Bool, SpecValue::Bool, "disable", Some("disable"), "null: off; its condition (a variable) once on"),
];

pub(crate) fn code(g: &Gen, n: &Node) -> Call {
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let (head, body) = options::on_changed(g, n);
    let mut c = Call::new(g.names.radio_button).one_line().trailing_comma()
        .arg("options", format!("{}.toList()", options::options_code(g, p, &options::written(g, p))))
        .arg_callback("onChanged", head, body)
        .arg("radioButtonColor", g.spec_color(p, k, "selected_color").unwrap_or_else(|| "null".into()))
        .arg("direction", format!("Axis.{}", if ws::text(p, k, "axis") == "Horizontal" { "horizontal" } else { "vertical" }))
        .arg_if(!p.form().initial_option.trim().is_empty() || p.bindings.contains_key("initial_option"), "initialValue",
            || crate::core::bindings::dart_value(g.project, p, "initial_option").unwrap_or_else(|| dart_str(p.form().initial_option.trim())));
    if let Some(f) = n.inspector.focus_border.as_ref().filter(|_| crate::editor::property::inspector::shows_focus_border(n)) {
        for line in focus_border_props_named(g.names, f, "focusBorder", "focusBorderRadius", "focusBorderPadding") {
            let (name, value) = line.trim_end_matches(',').split_once(": ").unwrap_or_default();
            c = c.arg(name, value);
        }
        c = c.arg_if(!f.border_text, "showBorderAroundRadioButtonAndText", || "false".into());
    }
    c.arg("textStyle", g.text_style_code(p, if p.style().is_empty() { "Body Medium" } else { p.style() }))
        .arg_if(ws::on(p, k, "selected.custom"), "selectedTextStyle", || {
            let s = crate::editor::property::widget_specs::spec_style(p, k, "selected");
            g.text_style_code(&s, if s.style().is_empty() { "Body Medium" } else { s.style() })
        })
        .arg_if(g.spec_color(p, k, "unselected_color").is_some(), "inactiveRadioButtonColor", || g.spec_color(p, k, "unselected_color").unwrap_or_default())
        .arg("optionHeight", format!("{:.1}", g.number(p, "height", ws::num(p, k, "height"))))
        .arg_if(ws::opt(p, k, "width").is_some() || p.bindings.contains_key("width"), "optionWidth", || format!("{:.1}", g.number(p, "width", ws::opt(p, k, "width").unwrap_or_default())))
        .arg_if(ws::opt(p, k, "spacing").is_some() || p.bindings.contains_key("spacing"), "spacing", || format!("{:.1}", g.number(p, "spacing", ws::opt(p, k, "spacing").unwrap_or_default())))
        .arg("margin", edge(&ws::pad(p, k, "margin")))
        .arg("alignment", format!("WrapAlignment.{}", match ws::text(p, k, "align").as_str() { "Center" => "center", "End" => "end", _ => "start" }))
        .arg("buttonOnRight", (ws::text(p, k, "position") == "Right").to_string())
        .arg_if(ws::on(p, k, "allow_unselected") || p.bindings.contains_key("allow_unselected"), "toggleable",
            || crate::core::bindings::dart_value(g.project, p, "allow_unselected").unwrap_or_else(|| "true".into()))
        .arg_if(ws::on(p, k, "disable"), "isDisabled", || crate::core::bindings::dart_value(g.project, p, "disable").unwrap_or_else(|| "true".into()))
}

pub(crate) fn selected(cx_sel: Option<usize>, options: &[String], initial: Option<String>) -> Option<usize> {
    cx_sel.or_else(|| initial.and_then(|i| options.iter().position(|o| *o == i)))
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::RadioButton).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["initialValue"]["default"], json!("Option 1"));
        assert_eq!(props["direction"]["choices"], json!(["vertical", "horizontal"]));
        assert_eq!(props["radioButtonColor"]["bindable"], json!("selected_color"));
        assert_eq!(props["optionHeight"]["nullable"], json!(true));
        assert_eq!(props["color"]["default"], json!("Secondary Text"));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("RadioButton");
        let radio = Node::new(Kind::RadioButton);
        let id = radio.id;
        p.pages[0].root.children.push(radio);
        let set = json!({ "options": ["Yes", "No"], "initialValue": "No", "changeSelectedTextStyle": false, "optionHeight": 40, "optionWidth": 90.5, "optionSpacing": 4,
            "margin": [4, 0, 4, 0], "direction": "horizontal", "alignment": "center", "buttonPosition": "right", "radioButtonColor": "Secondary", "inactiveRadioButtonColor": "",
            "toggleable": true, "isDisabled": false, "fontSize": 16 });
        crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.spec.get("axis").map(String::as_str), n.props.spec.get("selected.custom").map(String::as_str), n.props.spec.get("width").map(String::as_str)), (Some("Horizontal"), Some("false"), Some("90.5")));
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = format!("            FullRadioButton(options: ['Yes', 'No'].toList(), onChanged: (val) async {{\nsafeSetState(() {{ _values['{id}'] = val; }});\n}}, radioButtonColor: context.appColors.secondary, direction: Axis.horizontal, initialValue: 'No', textStyle: context.appTextStyles.bodyMedium.override(color: context.appColors.secondaryText, fontSize: 16.0), optionHeight: 40.0, optionWidth: 90.5, spacing: 4.0, margin: EdgeInsetsDirectional.fromSTEB(4.0, 0.0, 4.0, 0.0), alignment: WrapAlignment.center, buttonOnRight: true, toggleable: true,),\n");
        assert!(code.contains(&expected), "{code}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["direction"], &view["props"]["optionWidth"], &view["props"]["inactiveRadioButtonColor"]), (&json!("horizontal"), &json!(90.5), &json!("")));
        assert!(view["props"].get("spec").is_none(), "{view}");
        assert!(crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "direction": "diagonal" }) }).is_err());
    }

    fn bind(n: &mut Node, key: &str, name: &str, ty: &str) {
        n.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
    }

    fn bug_project(nodes: Vec<Node>) -> String {
        let mut p = Project::blank("Bugs");
        p.app_state.push(crate::core::model::Variable::new("value", crate::core::model::VarType::Double, "4"));
        p.app_state.push(crate::core::model::Variable::new("name", crate::core::model::VarType::String, "Ada"));
        p.pages[0].root.children = nodes;
        crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text
    }

    #[test]
    fn an_options_variable_is_exported() {
        let nodes = [Kind::DropDown, Kind::RadioButton, Kind::CheckboxGroup].map(|kind| {
            let mut n = Node::new(kind);
            bind(&mut n, "option_1", "name", "String");
            n
        });
        let code = bug_project(nodes.into());
        assert!(code.contains("options: ['Option 1', name, 'Option 3'],"), "{code}");
        assert!(code.contains("options: ['Option 1', name, 'Option 3'].toList(),"), "{code}");
        assert!(code.contains("options: ['Option 1', name, 'Option 3'], initiallySelected"), "{code}");
    }

    #[test]
    fn the_option_size_and_spacing_variables_are_exported() {
        let mut radio = Node::new(Kind::RadioButton);
        for key in ["spacing", "height", "width"] { bind(&mut radio, key, "value", "Double"); }
        let code = bug_project(vec![radio]);
        assert!(code.contains("optionHeight: (value).toDouble(), optionWidth: (value).toDouble(), spacing: (value).toDouble(),"), "{code}");
        assert!(!code.contains("SizedBox("), "{code}");
    }
}
