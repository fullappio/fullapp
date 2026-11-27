use crate::export::codegen::{Gen, curve_dart, dart_str, main_axis_name};
use crate::core::dart::Call;
use crate::core::model::{Kind, Node, Trigger};
use crate::editor::property::widget_specs::{CURVES, F, MAIN6, R, h, r};
use serde_json::json;
use super::text::{BOLD, COLOR, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, LINE_THROUGH, OVERFLOW, SHADOWS, TEXT_ALIGN, THEME_STYLE, UNDERLINE};
use super::{PropSpec, PropType, SpecValue, WidgetSpec, from, spec_prop, value};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::PinCode,
    label: "PinCode",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: ROWS,
    title: Some("Pin Code Properties"),
    packages: &["pin_code_fields"],
    stored: &[],
    description: "A PIN entry of a few boxes (PinCodeTextField) whose text the page keeps; its On Changed actions run on each change and its On Completed actions once every box is filled.",
    props: &PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e98a}'),
    value: Some(super::WidgetValue { ty: crate::core::model::VarType::String, initial: Some(super::empty_value), focus: true }),
    triggers: &[crate::core::model::Trigger::OnChanged, crate::core::model::Trigger::OnCompleted],
    advanced: &[],
    bound_switches: &["Obscure Text", "Haptic Feedback", "Blink When Obscuring", "Enable Active Fill", "Read Only"],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    *p.columns_mut() = 6;
    *p.style_mut() = "Body Large".into();
    *p.color_mut() = ColorRef::theme("Primary Text");
}

pub(crate) static ROWS: &[R] = &[
    r("Keyboard Type", "keyboard", F::Choice(&["Number", "Visible Password"], "Number")),
    r("Animation", "animation", F::Choice(&["Slide", "Fade", "Scale", "None"], "Slide")),
    r("Animation Curve", "curve", F::Choice(CURVES, "Unset")),
    r("Animation Duration (ms)", "duration", F::Opt),
    r("Obscure Text", "obscure", F::Switch(false)),
    r("Obscuring Character", "obscuring", F::Choice(&["*", "●", "•", "#"], "*")),
    r("Blink When Obscuring", "blink", F::Switch(false)),
    r("Blink Duration", "blink_ms", F::Int(500)),
    r("Hint Text", "hint", F::Switch(true)),
    r("Hint Character", "hint_char", F::Choice(&["●", "*", "-", "_"], "●")).when("hint"),
    r("Auto Focus", "autofocus", F::Switch(true)),
    r("Auto Fill", "autofill", F::Switch(false)),
    r("Pin Code Alignment", "align", F::Seg(MAIN6, "Space Evenly")),
    r("Pin Field Shape", "shape", F::Choice(&["Box", "Circle", "Underline"], "Box")),
    h("Field Height", "field_h", F::Num(44.0)), h("Field Width", "field_w", F::Num(44.0)),
    h("Border Radius", "radius", F::Num(12.0)), h("Border Width", "border_w", F::Num(2.0)),
    h("Active Color", "active", F::Color("Primary Text")), h("Inactive Color", "inactive", F::Color("Alternate")),
    h("Selected Color", "selected", F::Color("Primary")), h("Background Color", "background", F::Color("")),
    h("Error Text Height", "error_h", F::Num(16.0)), h("Error Border Width", "error_w", F::Opt),
    h("Error Border Color", "error_color", F::Color("")),
    r("Read Only", "read_only", F::Switch(false)),
    r("Haptic Feedback", "haptic", F::Switch(false)),
    r("Enable Active Fill", "active_fill", F::Switch(false)),
    h("Active Fill Color", "active_fill_color", F::Color("")).when("active_fill"), h("Inactive Fill Color", "inactive_fill_color", F::Color("")).when("active_fill"),
    h("Selected Fill Color", "selected_fill_color", F::Color("")).when("active_fill"),
    r("Show Cursor", "cursor", F::Switch(true)),
    h("Cursor Color", "cursor_color", F::Color("Primary")).when("cursor"),
    r("Pin Code Text Style", "", F::TextBlock),
];

const KEYBOARDS: &[(&str, &str)] = &[("Number", "number"), ("Visible Password", "visiblePassword"), ("Text", "text"), ("Phone", "phone"), ("Email", "emailAddress")];

const ANIMATIONS: &[(&str, &str)] = &[("Slide", "slide"), ("Fade", "fade"), ("Scale", "scale"), ("None", "none")];

const CURVE_NAMES: &[(&str, &str)] = &[("Unset", "unset"), ("Linear", "linear"), ("Ease", "ease"), ("Ease In", "easeIn"), ("Ease Out", "easeOut"), ("Ease In Out", "easeInOut"),
    ("Fast Out Slow In", "fastOutSlowIn"), ("Bounce In", "bounceIn"), ("Bounce Out", "bounceOut"), ("Elastic In", "elasticIn"), ("Elastic Out", "elasticOut")];

const OBSCURING: &[(&str, &str)] = &[("*", "*"), ("●", "●"), ("•", "•"), ("#", "#")];

const HINTS: &[(&str, &str)] = &[("●", "●"), ("*", "*"), ("-", "-"), ("_", "_")];

const ALIGNMENTS: &[(&str, &str)] = &[("Start", "start"), ("Center", "center"), ("End", "end"), ("Space Evenly", "spaceEvenly"), ("Space Around", "spaceAround"), ("Space Between", "spaceBetween")];

const SHAPES: &[(&str, &str)] = &[("Box", "box"), ("Circle", "circle"), ("Underline", "underline")];

const NOT_EXPORTED: &str = "Pin Code Text Style: shown in the panel and saved, but no effect on a PinCode: PinCodeTextField has no such argument (not exported)";

const fn not_exported(p: PropSpec) -> PropSpec {
    PropSpec { help: NOT_EXPORTED, ..p }
}

static PROPS: [PropSpec; 48] = [
    PropSpec { name: "length", label: "Pin Length", ty: PropType::Integer, optional: false, help: "the number of boxes", binding: Some("columns"), fields: &["columns"],
        get: |p| json!(p.columns()), set: |p, v| { *p.columns_mut() = from("length", v)?; Ok(()) }, ff: Some("pinCode.lengthValue"), dart: None },
    spec_prop!("keyboardType", "Keyboard Type", PropType::Choice(&["number", "visiblePassword", "text", "phone", "emailAddress"]), SpecValue::Choice(KEYBOARDS), "keyboard", None, "TextInputType; null: number").with_ff("pinCode.keyboardType"),
    spec_prop!("animationType", "Animation", PropType::Choice(&["slide", "fade", "scale", "none"]), SpecValue::Choice(ANIMATIONS), "animation", None, "AnimationType; null: slide"),
    spec_prop!("animationCurve", "Animation Curve", PropType::Choice(&["unset", "linear", "ease", "easeIn", "easeOut", "easeInOut", "fastOutSlowIn", "bounceIn", "bounceOut", "elasticIn", "elasticOut"]),
        SpecValue::Choice(CURVE_NAMES), "curve", None, "Flutter's Curves; null or unset: not written"),
    spec_prop!("animationDuration", "Animation Duration (ms)", PropType::Number, SpecValue::Number, "duration", Some("duration"), "milliseconds; null or \"\": not written"),
    spec_prop!("obscureText", "Obscure Text", PropType::Bool, SpecValue::Bool, "obscure", Some("obscure"), "null: off").with_ff("pinCode.obscureTextValue"),
    spec_prop!("obscuringCharacter", "Obscuring Character", PropType::Choice(&["*", "●", "•", "#"]), SpecValue::Choice(OBSCURING), "obscuring", None, "null: *").with_ff("pinCode.obscuringCharacterValue"),
    spec_prop!("blinkWhenObscuring", "Blink When Obscuring", PropType::Bool, SpecValue::Bool, "blink", Some("blink"), "null: off").with_ff("pinCode.blinkWhenObscuringValue"),
    spec_prop!("blinkDuration", "Blink Duration", PropType::Integer, SpecValue::Number, "blink_ms", Some("blink_ms"), "milliseconds; null: 500"),
    spec_prop!("showHintCharacter", "Hint Text", PropType::Bool, SpecValue::Bool, "hint", None, "hintCharacter is written while on; null: on").with_ff("pinCode.hintText"),
    spec_prop!("hintCharacter", "Hint Character", PropType::Choice(&["●", "*", "-", "_"]), SpecValue::Choice(HINTS), "hint_char", None, "with showHintCharacter; null: ●").with_ff("pinCode.hintCharacterValue"),
    spec_prop!("autoFocus", "Auto Focus", PropType::Bool, SpecValue::Bool, "autofocus", None, "null: on").with_ff("pinCode.autoFocus"),
    spec_prop!("enablePinAutofill", "Auto Fill", PropType::Bool, SpecValue::Bool, "autofill", None, "null: off").with_ff("pinCode.autoFill"),
    spec_prop!("mainAxisAlignment", "Pin Code Alignment", PropType::Choice(&["start", "center", "end", "spaceEvenly", "spaceAround", "spaceBetween"]), SpecValue::Choice(ALIGNMENTS), "align", None,
        "the boxes along the row; null: spaceEvenly").with_ff("pinCode.mainAxisAlignment"),
    spec_prop!("shape", "Pin Field Shape", PropType::Choice(&["box", "underline", "circle"]), SpecValue::Choice(SHAPES), "shape", None, "PinTheme's PinCodeFieldShape; null: box").with_ff("pinCode.shape"),
    spec_prop!("fieldHeight", "Field Height", PropType::Number, SpecValue::Number, "field_h", Some("field_h"), "PinTheme's; null: 44").with_ff("pinCode.fieldHeightValue"),
    spec_prop!("fieldWidth", "Field Width", PropType::Number, SpecValue::Number, "field_w", Some("field_w"), "PinTheme's; null: 44").with_ff("pinCode.fieldWidthValue"),
    spec_prop!("borderRadius", "Border Radius", PropType::Number, SpecValue::Number, "radius", Some("radius"), "PinTheme's, each box's corners; null: 12").with_ff("pinCode.borderRadiusValue"),
    spec_prop!("borderWidth", "Border Width", PropType::Number, SpecValue::Number, "border_w", Some("border_w"), "PinTheme's; null: 2").with_ff("pinCode.borderWidthValue"),
    spec_prop!("activeColor", "Active Color", PropType::Color, SpecValue::Color, "active", Some("active"), "PinTheme's border of a filled box; null: Primary Text; \"\": Flutter's own").with_ff("pinCode.activeColorValue"),
    spec_prop!("inactiveColor", "Inactive Color", PropType::Color, SpecValue::Color, "inactive", Some("inactive"), "PinTheme's border of an empty box; null: Alternate; \"\": Flutter's own").with_ff("pinCode.inactiveColorValue"),
    spec_prop!("selectedColor", "Selected Color", PropType::Color, SpecValue::Color, "selected", Some("selected"), "PinTheme's border of the current box; null: Primary; \"\": Flutter's own").with_ff("pinCode.selectedColorValue"),
    spec_prop!("backgroundColor", "Background Color", PropType::Color, SpecValue::Color, "background", Some("background"), "PinCodeTextField's, behind the boxes; null or \"\": none"),
    spec_prop!("activeFillColor", "Active Fill Color", PropType::Color, SpecValue::Color, "active_fill_color", Some("active_fill_color"), "PinTheme's, a filled box (with enableActiveFill); null or \"\": Flutter's own").with_ff("pinCode.activeFillColorValue"),
    spec_prop!("inactiveFillColor", "Inactive Fill Color", PropType::Color, SpecValue::Color, "inactive_fill_color", Some("inactive_fill_color"), "PinTheme's, an empty box (with enableActiveFill); null or \"\": Flutter's own").with_ff("pinCode.inactiveFillColorValue"),
    spec_prop!("selectedFillColor", "Selected Fill Color", PropType::Color, SpecValue::Color, "selected_fill_color", Some("selected_fill_color"), "PinTheme's, the current box (with enableActiveFill); null or \"\": Flutter's own").with_ff("pinCode.selectedFillColorValue"),
    spec_prop!("errorTextSpace", "Error Text Height", PropType::Number, SpecValue::Number, "error_h", Some("error_h"), "null: 16").with_ff("pinCode.errorTextSpace"),
    spec_prop!("errorBorderWidth", "Error Border Width", PropType::Number, SpecValue::Number, "error_w", Some("error_w"), "PinTheme's; null or \"\": not written"),
    spec_prop!("errorBorderColor", "Error Border Color", PropType::Color, SpecValue::Color, "error_color", Some("error_color"), "PinTheme's; null or \"\": not written"),
    spec_prop!("readOnly", "Read Only", PropType::Bool, SpecValue::Bool, "read_only", Some("read_only"), "null: off").with_ff("pinCode.readOnlyValue"),
    spec_prop!("useHapticFeedback", "Haptic Feedback", PropType::Bool, SpecValue::Bool, "haptic", Some("haptic"), "null: off"),
    spec_prop!("enableActiveFill", "Enable Active Fill", PropType::Bool, SpecValue::Bool, "active_fill", Some("active_fill"), "the boxes filled with their fill colours; null: off").with_ff("pinCode.enableActiveFillValue"),
    spec_prop!("showCursor", "Show Cursor", PropType::Bool, SpecValue::Bool, "cursor", None, "null: on").with_ff("pinCode.showCursor"),
    spec_prop!("cursorColor", "Cursor Color", PropType::Color, SpecValue::Color, "cursor_color", Some("cursor_color"), "null: Primary; \"\": Flutter's own").with_ff("pinCode.cursorColorValue"),
    PropSpec { help: "a theme text style; Body Large for a new PinCode, empty for Body Medium", ..THEME_STYLE },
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
    not_exported(TEXT_ALIGN),
    not_exported(OVERFLOW),
    SHADOWS,
];

pub(crate) fn code(g: &Gen, n: &Node) -> Call {
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let s = |key: &str| ws::text(p, k, key);
    let keyboard = match s("keyboard").as_str() { "Visible Password" => "TextInputType.visiblePassword", "Text" => "TextInputType.text", "Phone" => "TextInputType.phone", "Email" => "TextInputType.emailAddress", _ => "TextInputType.number" };
    let animation = match s("animation").as_str() { "Fade" => "fade", "Scale" => "scale", "None" => "none", _ => "slide" };
    let shape = match s("shape").as_str() { "Underline" => "underline", "Circle" => "circle", _ => "box" };
    let mut theme = format!("shape: PinCodeFieldShape.{shape}, fieldHeight: {:.1}, fieldWidth: {:.1}, borderRadius: BorderRadius.circular({:.1}), borderWidth: {:.1}",
        g.number(p, "field_h", ws::num(p, k, "field_h")), g.number(p, "field_w", ws::num(p, k, "field_w")), g.number(p, "radius", ws::num(p, k, "radius")), g.number(p, "border_w", ws::num(p, k, "border_w")));
    for (key, arg) in [("active", "activeColor"), ("inactive", "inactiveColor"), ("selected", "selectedColor"), ("error_color", "errorBorderColor")] {
        if let Some(c) = g.spec_color(p, k, key) { theme.push_str(&format!(", {arg}: {c}")); }
    }
    for (key, arg) in [("active_fill_color", "activeFillColor"), ("inactive_fill_color", "inactiveFillColor"), ("selected_fill_color", "selectedFillColor")] {
        if let Some(c) = g.spec_color(p, k, key) { theme.push_str(&format!(", {arg}: {c}")); }
    }
    let background = g.spec_color(p, k, "background");
    if p.bindings.contains_key("error_w") { theme.push_str(&format!(", errorBorderWidth: {}", g.number(p, "error_w", 0.0))); }
    else if let Some(w) = ws::opt(p, k, "error_w") { theme.push_str(&format!(", errorBorderWidth: {w:.1}")); }
    let validator = crate::editor::property::form_validation::rule_of(g.project, n.id).and_then(|r| crate::editor::property::form_validation::validator_code(&r));
    let mut call = Call::new("PinCodeTextField");
    if n.flows.iter().any(|f| f.trigger == Trigger::OnCompleted) {
        let body = g.callback_body(n, &[Trigger::OnCompleted], "value");
        call = call.inline(format!("onCompleted: (value) async {{\n{body}}}"));
    }
    let curve = curve_dart(&s("curve"));
    let millis = |key: &str, value: f32| match crate::core::bindings::dart_value(g.project, p, key) {
        Some(v) => format!("Duration(milliseconds: ({v}).toInt())"),
        None => format!("const Duration(milliseconds: {})", value as i64),
    };
    let duration = ws::opt(p, k, "duration");
    let cursor = g.spec_color(p, k, "cursor_color");
    let (head, body) = value::on_changed(g, n, "v");
    call.arg("appContext", "context")
        .arg("focusNode", format!("_focus['{}']", n.id))
        .arg("length", g.number(p, "columns", p.columns()).to_string())
        .arg("textStyle", g.text_style_code(p, if p.style().is_empty() { "Body Medium" } else { p.style() }))
        .arg("keyboardType", keyboard)
        .arg("animationType", format!("AnimationType.{animation}"))
        .arg_if(curve.is_some(), "animationCurve", || curve.unwrap_or_default().to_string())
        .arg_if(duration.is_some() || p.bindings.contains_key("duration"), "animationDuration", || millis("duration", duration.unwrap_or_default()))
        .arg("obscureText", g.spec_on(p, k, "obscure"))
        .arg("obscuringCharacter", dart_str(&s("obscuring")))
        .arg("blinkWhenObscuring", g.spec_on(p, k, "blink"))
        .arg("blinkDuration", millis("blink_ms", ws::num(p, k, "blink_ms")))
        .arg_if(ws::on(p, k, "hint"), "hintCharacter", || dart_str(&s("hint_char")))
        .arg("autoFocus", g.spec_on(p, k, "autofocus"))
        .arg("enablePinAutofill", g.spec_on(p, k, "autofill"))
        .arg("mainAxisAlignment", format!("MainAxisAlignment.{}", main_axis_name(&s("align"))))
        .arg("readOnly", g.spec_on(p, k, "read_only"))
        .arg("useHapticFeedback", g.spec_on(p, k, "haptic"))
        .arg("enableActiveFill", g.spec_on(p, k, "active_fill"))
        .arg("showCursor", g.spec_on(p, k, "cursor"))
        .arg_if(cursor.is_some(), "cursorColor", || cursor.clone().unwrap_or_default())
        .arg("errorTextSpace", format!("{:.1}", g.number(p, "error_h", ws::num(p, k, "error_h"))))
        .arg_if(background.is_some(), "backgroundColor", || background.clone().unwrap_or_default())
        .arg("pinTheme", format!("PinTheme({theme})"))
        .arg_if(validator.is_some(), "validator", || validator.clone().unwrap_or_default())
        .arg_callback("onChanged", head, body)
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::PinCode).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["length"]["default"], json!(6));
        assert_eq!(props["length"]["bindable"], json!("columns"));
        assert_eq!(props["keyboardType"]["choices"], json!(["number", "visiblePassword", "text", "phone", "emailAddress"]));
        assert_eq!(props["keyboardType"]["default"], json!(null));
        assert_eq!(props["fieldHeight"]["bindable"], json!("field_h"));
        assert_eq!(props["textAlign"]["help"], json!(super::NOT_EXPORTED));
    }

    #[test]
    fn text_align_and_overflow_say_they_have_no_effect() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::PinCode).unwrap();
        for name in ["textAlign", "overflow"] {
            let help = schema["props"][name]["help"].as_str().unwrap();
            assert!(help.contains("no effect on a PinCode") && help.contains("PinCodeTextField has no such argument"), "{name}: {help}");
        }
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("PinCode");
        let pin = Node::new(Kind::PinCode);
        let id = pin.id;
        p.pages[0].root.children.push(pin);
        let set = json!({ "length": 4, "keyboardType": "phone", "animationType": "fade", "animationCurve": "easeIn", "animationDuration": 300, "obscureText": true,
            "obscuringCharacter": "•", "showHintCharacter": false, "autoFocus": false, "mainAxisAlignment": "center", "shape": "circle", "fieldHeight": 56, "fieldWidth": 48.5,
            "borderRadius": 8, "borderWidth": 1.5, "activeColor": "#FF5722", "inactiveColor": "Secondary", "selectedColor": "", "backgroundColor": "Accent 1", "errorBorderWidth": 3,
            "errorBorderColor": "Error", "readOnly": true, "enableActiveFill": true, "showCursor": true, "cursorColor": "Primary", "fontSize": 20 });
        crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.columns(), n.props.spec.get("keyboard").map(String::as_str), n.props.spec.get("active").map(String::as_str), n.props.font_size()), (4, Some("Phone"), Some("#ff5722ff"), 20.0));
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = format!("            PinCodeTextField(\n              appContext: context,\n              focusNode: _focus['{id}'],\n              length: 4,\n              textStyle: context.appTextStyles.bodyLarge.override(color: context.appColors.primaryText, fontSize: 20.0),\n              keyboardType: TextInputType.phone,\n              animationType: AnimationType.fade,\n              animationCurve: Curves.easeIn,\n              animationDuration: const Duration(milliseconds: 300),\n              obscureText: true,\n              obscuringCharacter: '•',\n              blinkWhenObscuring: false,\n              blinkDuration: const Duration(milliseconds: 500),\n              autoFocus: false,\n              enablePinAutofill: false,\n              mainAxisAlignment: MainAxisAlignment.center,\n              readOnly: true,\n              useHapticFeedback: false,\n              enableActiveFill: true,\n              showCursor: true,\n              cursorColor: context.appColors.primary,\n              errorTextSpace: 16.0,\n              backgroundColor: context.appColors.accent1,\n              pinTheme: PinTheme(shape: PinCodeFieldShape.circle, fieldHeight: 56.0, fieldWidth: 48.5, borderRadius: BorderRadius.circular(8.0), borderWidth: 1.5, activeColor: Color(0xFFFF5722), inactiveColor: context.appColors.secondary, errorBorderColor: context.appColors.error, errorBorderWidth: 3.0),\n              onChanged: (v) async {{\nsafeSetState(() {{ _values['{id}'] = v; }});\n}},\n            ),\n");
        assert!(code.contains(&expected), "{code}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["length"], &view["props"]["keyboardType"], &view["props"]["selectedColor"], &view["props"]["activeColor"]), (&json!(4), &json!("phone"), &json!(""), &json!("#FF5722")));
        assert!(view["props"].get("spec").is_none(), "{view}");
        assert!(crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "shape": "hexagon" }) }).is_err());
    }

    fn bug_code(nodes: Vec<Node>) -> String {
        let mut p = Project::blank("Bugs");
        p.app_state.push(crate::core::model::Variable::new("value", crate::core::model::VarType::Double, "4"));
        p.app_state.push(crate::core::model::Variable::new("count", crate::core::model::VarType::Integer, "3"));
        p.app_state.push(crate::core::model::Variable::new("tint", crate::core::model::VarType::Color, "#FF5722"));
        p.pages[0].root.children = nodes;
        crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text
    }

    fn bind(n: &mut Node, key: &str, name: &str, ty: &str) {
        n.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
    }

    #[test]
    fn the_pin_code_text_style_is_exported() {
        let plain = Node::new(Kind::PinCode);
        let mut styled = Node::new(Kind::PinCode);
        *styled.props.style_mut() = "Title Medium".into();
        styled.props.button_mut().font_weight = 700;
        *styled.props.italic_mut() = true;
        *styled.props.font_size_mut() = 18.0;
        let mut bound = Node::new(Kind::PinCode);
        bind(&mut bound, "font_size", "value", "Double");
        bind(&mut bound, "color", "tint", "Color");
        let code = bug_code(vec![plain, styled, bound]);
        for expected in ["textStyle: context.appTextStyles.bodyLarge.override(color: context.appColors.primaryText),",
            "textStyle: context.appTextStyles.titleMedium.override(color: context.appColors.primaryText, fontSize: 18.0, fontWeight: FontWeight.w700, fontStyle: FontStyle.italic),",
            "textStyle: context.appTextStyles.bodyLarge.override(color: tint, fontSize: (value).toDouble()),"] {
            assert!(code.contains(expected), "{expected}\n{code}");
        }
    }

    #[test]
    fn the_duration_and_error_width_variables_are_exported() {
        let mut pin = Node::new(Kind::PinCode);
        bind(&mut pin, "duration", "count", "Integer");
        bind(&mut pin, "blink_ms", "count", "Integer");
        bind(&mut pin, "error_w", "value", "Double");
        let code = bug_code(vec![pin]);
        for expected in ["animationDuration: Duration(milliseconds: (count).toInt()),", "blinkDuration: Duration(milliseconds: (count).toInt()),",
            ", errorBorderWidth: (value).toDouble()"] {
            assert!(code.contains(expected), "{expected}\n{code}");
        }
    }
}

#[cfg(test)]
mod parity_tests {
    use crate::core::model::{Kind, Node, Project};

    fn page_code(nodes: Vec<Node>) -> String {
        let mut p = Project::blank("Pins");
        p.pages[0].root.children = nodes;
        crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text
    }

    #[test]
    fn a_new_pin_code_has_the_originals_defaults() {
        let n = Node::new(Kind::PinCode);
        assert_eq!(n.props.style().as_str(), "Body Large");
        assert_eq!(crate::editor::property::widget_specs::text(&n.props, Kind::PinCode, "cursor_color"), "Primary");
        assert_eq!(crate::editor::property::widget_specs::text(&n.props, Kind::PinCode, "keyboard"), "Number");
        let code = page_code(vec![n]);
        for expected in ["textStyle: context.appTextStyles.bodyLarge", "cursorColor: context.appColors.primary,", "errorTextSpace: 16.0,"] {
            assert!(code.contains(expected), "{expected}\n{code}");
        }
    }

    #[test]
    fn the_fill_colours_are_pin_theme_ones() {
        let mut n = Node::new(Kind::PinCode);
        for (k, v) in [("active_fill", "true"), ("active_fill_color", "Primary"), ("inactive_fill_color", "Alternate"), ("selected_fill_color", "Accent 1"), ("background", "Secondary"), ("keyboard", "Visible Password")] {
            n.props.spec.insert(k.into(), v.into());
        }
        let back: Node = serde_json::from_str(&serde_json::to_string(&n).unwrap()).unwrap();
        assert_eq!(back.props.spec, n.props.spec);
        let code = page_code(vec![back]);
        for expected in ["activeFillColor: context.appColors.primary, inactiveFillColor: context.appColors.alternate, selectedFillColor: context.appColors.accent1",
            "backgroundColor: context.appColors.secondary,", "keyboardType: TextInputType.visiblePassword,", "enableActiveFill: true,"] {
            assert!(code.contains(expected), "{expected}\n{code}");
        }
    }
}
