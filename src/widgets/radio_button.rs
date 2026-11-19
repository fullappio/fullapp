//! RadioButton in the widget registry (PLAN_MIGRATION.md, phase 4, family 3): FlutterFlowRadioButton with its
//! options (crate::widgets::options), initial option, text style (the text block: props of crate::widgets::text,
//! editor right::text_block), selected text style and layout (spec rows, `ROWS`). Its focus border goes to the
//! radio button's own focus parameters (0x46ca64), not around it. The ⚙ of Option Height and Option Width (keys
//! "height" and "width") size each option: `Gen::node_inner` writes no box around the widget for them.

use super::panel::{Editor, PanelCtx, Row};
use super::text::{BOLD, COLOR, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, LINE_THROUGH, OVERFLOW, SHADOWS, TEXT_ALIGN, THEME_STYLE, UNDERLINE};
use super::{from, options, spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::app::MUTED;
use crate::codegen::{dart_str, edge, focus_border_props_named, Gen};
use crate::dart::Call;
use crate::model::{Kind, Node};
use crate::widget_specs::{h, head, r, F, R};
use egui::{RichText, Ui};
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::RadioButton,
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: ROWS,
    title: None,
    packages: &[],
    stored: &[],
    description: "Radio buttons, one per option («radio_button»), whose choice the page keeps; its On Selected actions run when one is picked. The options can come from a list variable (binding \"options\").",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
};

/// The selected text style and the layout (right/strips/radiobutton), drawn after the text block.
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
    // Not `value`: the stored `value` is another field (a number).
    PropSpec { name: "initialValue", label: "Initial Option", ty: PropType::Text, optional: false, help: "the option chosen at the start; empty for none", binding: None, fields: &["form.initial_option"],
        get: |p| json!(p.form().initial_option), set: |p, v| { p.form_mut().initial_option = from("initialValue", v)?; Ok(()) } },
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
    // Not `spacing`: the stored `spacing` is another field.
    spec_prop!("optionSpacing", "Option Spacing", PropType::Number, SpecValue::Number, "spacing", Some("spacing"), "Flutter's spacing between options; null or \"\": unset"),
    spec_prop!("margin", "Margin", PropType::Object, SpecValue::Padding, "margin", None, "[start, top, end, bottom]; null: none"),
    spec_prop!("direction", "Axis", PropType::Choice(&["vertical", "horizontal"]), SpecValue::Choice(AXES), "axis", None, "null: vertical"),
    spec_prop!("alignment", "Alignment", PropType::Choice(&["start", "center", "end"]), SpecValue::Choice(ALIGNMENTS), "align", None, "WrapAlignment of the options; null: start"),
    spec_prop!("buttonPosition", "Button Position", PropType::Choice(&["left", "right"]), SpecValue::Choice(POSITIONS), "position", None, "right: the radio after its label (Flutter's buttonOnRight); null: left"),
    spec_prop!("radioButtonColor", "Selected Color", PropType::Color, SpecValue::Color, "selected_color", Some("selected_color"), "null: Primary; \"\": Flutter's own"),
    spec_prop!("inactiveRadioButtonColor", "Unselected Color", PropType::Color, SpecValue::Color, "unselected_color", Some("unselected_color"), "null: Secondary Text; \"\": Flutter's own"),
    spec_prop!("toggleable", "Allow Unselected", PropType::Bool, SpecValue::Bool, "allow_unselected", None, "a second tap unselects; null: off"),
    spec_prop!("isDisabled", "Disable", PropType::Bool, SpecValue::Bool, "disable", None, "null: off"),
];

/// The Define Options section of a RadioButton (right/radiobutton, right/strips/radiobutton).
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];

/// The options, Initial Option, the text block under "Radio Button Text Style", then the selected text style and the
/// layout rows.
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (k, id) = (Kind::RadioButton, ctx.id);
    options::define_options(ui, ctx);
    ui.separator();
    let p = &mut *ctx.props;
    let f = p.form_mut();
    ui.label(RichText::new("Initial Option").color(MUTED).size(12.5));
    ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut f.initial_option).vertical_align(egui::Align::Center));
    crate::right::text_block(ui, k, id, p, ctx.theme, ctx.bindings, ctx.choices, Some("Radio Button Text Style"));
    crate::right::spec_ui(ui, k, id, p, ctx.theme, ctx.bindings, ctx.choices, ctx.custom_icons, ctx.spacing_tokens, 0..usize::MAX);
}

/// FlutterFlowRadioButton on one line, closed by `,)` (right/radiobutton): the options, onChanged, colours, axis,
/// initial option, the focus border's own parameters, the text styles, sizes, layout, Allow Unselected and Disable.
pub fn code(g: &Gen, n: &Node) -> Call {
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let (head, body) = options::on_changed(g, n);
    let mut c = Call::new(g.names.radio_button).one_line().trailing_comma()
        .arg("options", format!("{}.toList()", options::options_code(g, p, &options::written(g, p))))
        .arg_callback("onChanged", head, body)
        .arg("radioButtonColor", g.spec_color(p, k, "selected_color").unwrap_or_else(|| "null".into()))
        .arg("direction", format!("Axis.{}", if ws::text(p, k, "axis") == "Horizontal" { "horizontal" } else { "vertical" }))
        .arg_if(!p.form().initial_option.trim().is_empty(), "initialValue", || dart_str(g.names, p.form().initial_option.trim()));
    // 0x46ca64: the focus border goes to the radio button's own focus parameters.
    if let Some(f) = n.inspector.focus_border.as_ref().filter(|_| crate::inspector::shows_focus_border(n)) {
        for line in focus_border_props_named(g.names, f, "focusBorder", "focusBorderRadius", "focusBorderPadding") {
            let (name, value) = line.trim_end_matches(',').split_once(": ").unwrap_or_default();
            c = c.arg(name, value);
        }
        c = c.arg_if(!f.border_text, "showBorderAroundRadioButtonAndText", || "false".into());
    }
    c.arg("textStyle", g.text_style_code(p, if p.style().is_empty() { "Body Medium" } else { p.style() }))
        .arg_if(ws::on(p, k, "selected.custom"), "selectedTextStyle", || g.spec_style(p, k, "selected"))
        .arg_if(g.spec_color(p, k, "unselected_color").is_some(), "inactiveRadioButtonColor", || g.spec_color(p, k, "unselected_color").unwrap_or_default())
        // Option Height, Option Width and Option Spacing, or their variables (⚙ "height", "width", "spacing": each
        // option's size, not the widget's, Gen::node_inner leaving them out).
        .arg("optionHeight", format!("{:.1}", g.number(p, "height", ws::num(p, k, "height"))))
        .arg_if(ws::opt(p, k, "width").is_some() || p.bindings.contains_key("width"), "optionWidth", || format!("{:.1}", g.number(p, "width", ws::opt(p, k, "width").unwrap_or_default())))
        .arg_if(ws::opt(p, k, "spacing").is_some() || p.bindings.contains_key("spacing"), "spacing", || format!("{:.1}", g.number(p, "spacing", ws::opt(p, k, "spacing").unwrap_or_default())))
        .arg("margin", edge(&ws::pad(p, k, "margin")))
        .arg("alignment", format!("WrapAlignment.{}", match ws::text(p, k, "align").as_str() { "Center" => "center", "End" => "end", _ => "start" }))
        .arg("buttonOnRight", (ws::text(p, k, "position") == "Right").to_string())
        // Allow Unselected and Disable (right/strips/radiobutton).
        .arg_if(ws::on(p, k, "allow_unselected"), "toggleable", || "true".into())
        .arg_if(ws::on(p, k, "disable"), "isDisabled", || "true".into())
}

/// The option chosen in the canvas: picked in the preview, else Initial Value.
fn selected(cx_sel: Option<usize>, options: &[String], initial: Option<String>) -> Option<usize> {
    cx_sel.or_else(|| initial.and_then(|i| options.iter().position(|o| *o == i)))
}

/// `code()` lowered (conception § 3.5, step 6), as `FlutterFlowRadioButton.build` writes it
/// (flutter_flow_widgets.dart): `Padding(margin)` › `Wrap(direction, alignment, spacing, runSpacing: spacing)` ›
/// for each option `SizedBox(height: optionHeight, width: optionWidth)` › `Row(min, [Radio, Text])` (the Text
/// first with the button on the right). The Radio is 48 × 48 on a phone (radio.dart:732), drawn by `paint`.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose;
    use crate::layout::forms::{self as f, Dart};
    use crate::layout::style::BODY_MEDIUM;
    let d = Dart::parse(&code(&Gen::new(cx.project), n).flat()).unwrap_or_default();
    let options = d.get("options").and_then(|v| f::dart_texts(cx.project, v)).unwrap_or_else(|| n.props.options().clone());
    let sel = selected(f::rt_val(cx, n).and_then(|v| v.sel), &options, d.get("initialValue").and_then(|v| f::dart_shown(cx.project, v)));
    let style = d.get("textStyle").unwrap_or("").to_string();
    let selected_style = d.get("selectedTextStyle").map(str::to_string);
    let right = d.flag("buttonOnRight").unwrap_or(false);
    let radio = f::toggle_size(f::tap_target_padded(cx), false);
    let mut items = Vec::new();
    for (i, o) in options.iter().enumerate() {
        let st = if sel == Some(i) { selected_style.clone().unwrap_or_else(|| style.clone()) } else { style.clone() };
        let label = f::dart_text(cx, &st, o, BODY_MEDIUM);
        let button = f::painted_leaf(cx, n, radio, i.min(254) as u8, "Radio");
        let row = f::row_min(cx, &if right { [label, button] } else { [button, label] });
        let item = compose::sized_box(&mut cx.tree, d.num("optionWidth"), d.num("optionHeight"), Some(row));
        // The option a tap picks in the preview.
        cx.part(n.id, item);
        items.push(item);
    }
    let spacing = d.num("spacing").unwrap_or(0.0);
    let wrap = f::wrap(cx, d.get("direction") != Some("Axis.horizontal"), d.get("alignment").unwrap_or(""), spacing, spacing, &items);
    let margin = d.get("margin").and_then(f::dart_edges).unwrap_or(crate::layout::geom::Edges::ZERO);
    compose::padding(&mut cx.tree, margin, Some(wrap))
}

/// The radio of option `part` in its box (moved from render.rs): a ring of 9, its dot of 5 when chosen, in the
/// selected / unselected colours, dimmed when disabled.
pub fn paint(r: &crate::render::Renderer, n: &Node, part: u8, rect: egui::Rect) {
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = Kind::RadioButton;
    let s = r.s;
    let sel = r.rt(n.id).and_then(|v| v.sel).or_else(|| p.options().iter().position(|o| !p.form().initial_option.is_empty() && *o == p.form().initial_option));
    let on = sel == Some(part as usize);
    let dim = if ws::on(p, k, "disable") { 0.45 } else { 1.0 };
    let col = if on { r.sc(p, k, "selected_color") } else { r.sc(p, k, "unselected_color") };
    r.painter.circle_stroke(rect.center(), 9.0 * s, egui::Stroke::new(2.0 * s, col.gamma_multiply(dim)));
    if on {
        r.painter.circle_filled(rect.center(), 5.0 * s, col.gamma_multiply(dim));
    }
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::FLUTTERFLOW, Kind::RadioButton).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["initialValue"]["default"], json!("Option 1"));
        assert_eq!(props["direction"]["choices"], json!(["vertical", "horizontal"]));
        assert_eq!(props["radioButtonColor"]["bindable"], json!("selected_color"));
        assert_eq!(props["optionHeight"]["nullable"], json!(true));
        assert_eq!(props["color"]["default"], json!("Primary"));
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
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.spec.get("axis").map(String::as_str), n.props.spec.get("selected.custom").map(String::as_str), n.props.spec.get("width").map(String::as_str)), (Some("Horizontal"), Some("false"), Some("90.5")));
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        let expected = format!("            FlutterFlowRadioButton(options: ['Yes', 'No'].toList(), onChanged: (val) async {{\nsafeSetState(() {{ _ffValues['{id}'] = val; }});\n}}, radioButtonColor: FlutterFlowTheme.of(context).secondary, direction: Axis.horizontal, initialValue: 'No', textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primary, fontSize: 16.0), optionHeight: 40.0, optionWidth: 90.5, spacing: 4.0, margin: EdgeInsetsDirectional.fromSTEB(4.0, 0.0, 4.0, 0.0), alignment: WrapAlignment.center, buttonOnRight: true, toggleable: true,),\n");
        assert!(code.contains(&expected), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["direction"], &view["props"]["optionWidth"], &view["props"]["inactiveRadioButtonColor"]), (&json!("horizontal"), &json!(90.5), &json!("")));
        assert!(view["props"].get("spec").is_none(), "{view}");
        assert!(crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "direction": "diagonal" }) }).is_err());
    }

    fn bind(n: &mut Node, key: &str, name: &str, ty: &str) {
        n.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
    }

    fn bug_project(nodes: Vec<Node>) -> String {
        let mut p = Project::blank("Bugs");
        p.app_state.push(crate::model::Variable::new("value", crate::model::VarType::Double, "4"));
        p.app_state.push(crate::model::Variable::new("name", crate::model::VarType::String, "Ada"));
        p.pages[0].root.children = nodes;
        crate::codegen::page_file(&p, &p.pages[0]).text
    }

    /// The ⚙ of an option ("option_1") gives that option in a DropDown, a RadioButton and a CheckboxGroup, as in
    /// ChoiceChips (bug: shown and saved, never exported).
    #[test]
    fn an_options_variable_is_exported() {
        let nodes = [Kind::DropDown, Kind::RadioButton, Kind::CheckboxGroup].map(|kind| {
            let mut n = Node::new(kind);
            bind(&mut n, "option_1", "name", "String");
            n
        });
        let code = bug_project(nodes.into());
        assert!(code.contains("options: ['Option 1', FFAppState().name, 'Option 3'],"), "{code}");
        assert!(code.contains("options: ['Option 1', FFAppState().name, 'Option 3'].toList(),"), "{code}");
        assert!(code.contains("options: ['Option 1', FFAppState().name, 'Option 3'], initiallySelected"), "{code}");
    }

    /// The ⚙ of Option Spacing, Option Height and Option Width are exported as the static values are, the last two
    /// on each option, not as a box around the widget (bug: never exported; a SizedBox around the widget).
    #[test]
    fn the_option_size_and_spacing_variables_are_exported() {
        let mut radio = Node::new(Kind::RadioButton);
        for key in ["spacing", "height", "width"] { bind(&mut radio, key, "value", "Double"); }
        let code = bug_project(vec![radio]);
        assert!(code.contains("optionHeight: (FFAppState().value).toDouble(), optionWidth: (FFAppState().value).toDouble(), spacing: (FFAppState().value).toDouble(),"), "{code}");
        assert!(!code.contains("SizedBox("), "{code}");
    }
}
