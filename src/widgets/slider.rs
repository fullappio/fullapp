//! Slider in the widget registry (PLAN_MIGRATION.md, phase 4, family 3): Material's Slider (Slider.adaptive unless
//! Platform Type is Android, as a new Slider is), its value kept in `_ffValues` (crate::widgets::value). Platform Type
//! stays drawn by right.rs, in the Platform section it shares with Switch and SwitchListTile.
//!
//! As the export always wrote it: with Round Value (on for a new Slider) onChanged rounds the value and runs no
//! action; the divisions come from the panel's Minimum and Maximum even when they come from variables
//! (PLAN_MIGRATION.md, bugs).

use super::panel::{Cell, Editor, PanelCtx, Row};
use super::{color_from, color_value, from, toggle, value, PropSpec, PropType, WidgetSpec};
use crate::app::MUTED;
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node, SizeMode, VarType};
use crate::right::{number_box, optional_box};
use egui::{vec2, RichText, Ui};
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Slider,
    description: "A slider between min and max whose value the page keeps; its On Selected actions run when it moves (not with roundValue). initialValue can come from a Double variable (binding \"value\").",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
};

static PROPS: [PropSpec; 11] = [
    // Not `value`: the family's name for the starting value (Checkbox, Switch, TextField).
    PropSpec { name: "initialValue", label: "Initial Value", ty: PropType::Number, optional: false,
        help: "Flutter's value: where the thumb starts (and stands in the editor) when it has no variable; the page then keeps the person's choice",
        binding: Some("value"), fields: &["value"], get: |p| json!(p.value), set: |p, v| { p.value = from("initialValue", v)?; Ok(()) } },
    PropSpec { name: "min", label: "Minimum", ty: PropType::Number, optional: false, help: "", binding: Some("min"), fields: &["min"],
        get: |p| json!(p.min), set: |p, v| { p.min = from("min", v)?; Ok(()) } },
    PropSpec { name: "max", label: "Maximum", ty: PropType::Number, optional: false, help: "", binding: Some("max"), fields: &["max"],
        get: |p| json!(p.max), set: |p, v| { p.max = from("max", v)?; Ok(()) } },
    // Not `step`: the stored `step` is a CountController's.
    PropSpec { name: "stepSize", label: "Step Size", ty: PropType::Number, optional: true,
        help: "the value moves by this much: Flutter's divisions is (max - min) / stepSize, rounded (at least 1); null or 0 for a continuous slider",
        binding: None, fields: &["form.step"], get: |p| json!(p.form.step), set: |p, v| { p.form.step = from("stepSize", v)?; Ok(()) } },
    // Not `color`: the stored `color` is this widget's active colour.
    PropSpec { name: "activeColor", label: "Active Color", ty: PropType::Color, optional: true, help: "the track before the thumb, and the thumb", binding: Some("color"), fields: &["color"],
        get: |p| color_value(&p.color), set: |p, v| { p.color = color_from("activeColor", v)?; Ok(()) } },
    PropSpec { name: "inactiveColor", label: "Inactive Color", ty: PropType::Color, optional: true, help: "the track after the thumb", binding: Some("inactive_color"), fields: &["form.inactive_color"],
        get: |p| color_value(&p.form.inactive_color), set: |p, v| { p.form.inactive_color = color_from("inactiveColor", v)?; Ok(()) } },
    // Not `label`: the stored `label` is another widget's text.
    PropSpec { name: "showValue", label: "Show Value", ty: PropType::Bool, optional: false, help: "Flutter's label: the value above the thumb while it moves, with `decimals` places",
        binding: None, fields: &["form.show_value"], get: |p| json!(p.form.show_value), set: |p, v| { p.form.show_value = from("showValue", v)?; Ok(()) } },
    PropSpec { name: "roundValue", label: "Round Value", ty: PropType::Bool, optional: false, help: "the page keeps the value rounded to `decimals` places (onChanged then runs no action, as the export has always written it)",
        binding: None, fields: &["form.round_value"], get: |p| json!(p.form.round_value), set: |p, v| { p.form.round_value = from("roundValue", v)?; Ok(()) } },
    PropSpec { name: "decimals", label: "Num Decimal Places", ty: PropType::Integer, optional: false, help: "the decimal places of showValue and roundValue (0 to 255)",
        binding: None, fields: &["form.decimals"], get: |p| json!(p.form.decimals), set: |p, v| { p.form.decimals = from("decimals", v)?; Ok(()) } },
    PropSpec { name: "disabled", label: "Disable", ty: PropType::Bool, optional: false, help: "onChanged null: the slider doesn't move", binding: None, fields: &["form.disabled"],
        get: |p| json!(p.form.disabled), set: |p, v| { p.form.disabled = from("disabled", v)?; Ok(()) } },
    toggle::PLATFORM_TYPE,
];

/// right/slider (right/strips/slider): Initial Value ⚙, Minimum ⚙ | Maximum ⚙, Step Size | Width ⚙ (∞ only), Active
/// Color ⚙ | Inactive Color ⚙, Show Value, Round Value, Num Decimal Places while rounding; "Disable" below.
static PANEL: [Row; 9] = [
    Row::Editor(Editor::Custom(initial_value)),
    Row::Columns([Cell::property("Minimum", Editor::Value("min", "sl-min")), Cell::property("Maximum", Editor::Number("max", "sl-max"))]),
    Row::Editor(Editor::Custom(step_width)),
    Row::Columns([
        Cell::bound("Active Color", "color", VarType::Color, Editor::Color("activeColor", "slc", "")),
        Cell::bound("Inactive Color", "inactive_color", VarType::Color, Editor::Color("inactiveColor", "sli", "")),
    ]),
    Row::Switch("showValue", "Show Value", ""),
    Row::Switch("roundValue", "Round Value", ""),
    Row::When(|p| p.form.round_value, &[Row::Editor(Editor::Custom(decimals))]),
    Row::Separator,
    Row::BoldSwitch("disabled", "Disable"),
];

/// "Initial Value ⚙" in the left half.
fn initial_value(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (kind, id, choices) = (ctx.kind, ctx.id, ctx.choices);
    let (bindings, value) = (&mut *ctx.bindings, &mut ctx.props.value);
    ui.allocate_ui(vec2(ui.available_width() / 2.0, 52.0), |ui| {
        crate::bindings::row(ui, "Initial Value", kind, id, bindings, choices, |ui| { number_box(ui, ("sl-value", id), value); });
    });
}

/// Step Size (empty while unset) | Width ⚙, fixed, ∞ or unset, without PX | %.
fn step_width(ui: &mut Ui, ctx: &mut PanelCtx) {
    let id = ctx.id;
    let (b, ch) = (&mut *ctx.bindings, ctx.choices);
    let p = &mut *ctx.props;
    let f = &mut p.form;
    let (mode, width) = (&mut p.width_mode, &mut p.width);
    ui.columns(2, |cols| {
        cols[0].label(RichText::new("Step Size").color(MUTED).size(12.5));
        optional_box(&mut cols[0], ("sl-step", id), &mut f.step);
        let mut value = match *mode { SizeMode::Auto => None, SizeMode::Fixed => Some(*width), SizeMode::Fill => Some(f32::INFINITY) };
        if crate::right::size_cell_plain(&mut cols[1], ("sl-width", id), "Width", &mut value, |ui| crate::bindings::variable_button(ui, "Width", id, "width", VarType::Double, b, ch)) {
            match value { None => *mode = SizeMode::Auto, Some(v) if v.is_infinite() => *mode = SizeMode::Fill, Some(v) => { *mode = SizeMode::Fixed; *width = v; } }
        }
    });
}

/// "Num Decimal Places" in the left half.
fn decimals(ui: &mut Ui, ctx: &mut PanelCtx) {
    let id = ctx.id;
    let decimals = &mut ctx.props.form.decimals;
    ui.label(RichText::new("Num Decimal Places").color(MUTED).size(12.5));
    ui.allocate_ui(vec2(ui.available_width() / 2.0, 30.0), |ui| { number_box(ui, ("sl-dec", id), decimals); });
}

/// The Slider on one line (right/slider): its limits, value and colours, the divisions of a step, the value's label,
/// onChanged (null while disabled, rounding the value, or keeping it then running the actions), in a SizedBox when
/// its width is fixed.
pub fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let f = &p.form;
    let value = value::double(g, n);
    let mut c = Call::new(if f.platform_android { "Slider" } else { "Slider.adaptive" }).one_line()
        .arg("min", format!("{:.1}", g.number(p, "min", p.min)))
        .arg("max", format!("{:.1}", g.number(p, "max", p.max)))
        .arg("value", value.clone())
        .arg("activeColor", g.bound_color(p, "color", &p.color))
        .arg("inactiveColor", g.bound_color(p, "inactive_color", &f.inactive_color));
    if let Some(step) = f.step.filter(|s| *s > 0.0) {
        c = c.arg("divisions", (((p.max - p.min) / step).round() as i64).max(1).to_string());
    }
    if f.show_value {
        c = c.arg("label", format!("({value}).toStringAsFixed({})", f.decimals));
    }
    c = if f.disabled {
        c.arg("onChanged", "null")
    } else if f.round_value {
        c.arg("onChanged", format!("(v) => safeSetState(() {{ _ffValues['{}'] = double.parse(v.toStringAsFixed({})); }})", n.id, f.decimals))
    } else {
        let (head, body) = value::on_changed(g, n, "v");
        c.arg_callback("onChanged", head, body)
    };
    match g.dimension(p, "width", p.width_mode, p.width) {
        Some(w) if p.width_mode == SizeMode::Fixed || p.bindings.contains_key("width") => Call::new("SizedBox").one_line().arg("width", w).child_inline(c),
        _ => c,
    }
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(Kind::Slider).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["initialValue"]["default"], json!(5.0));
        assert_eq!(props["initialValue"]["bindable"], json!("value"));
        assert_eq!(props["max"]["default"], json!(10.0));
        assert_eq!(props["stepSize"]["default"], serde_json::Value::Null);
        assert_eq!(props["inactiveColor"]["default"], json!("Alternate"));
        assert_eq!(props["roundValue"]["default"], json!(true));
        assert_eq!(props["platformType"]["default"], json!("android"));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Slider");
        let slider = Node::new(Kind::Slider);
        let id = slider.id;
        p.pages[0].root.children.push(slider);
        let set = json!({ "initialValue": 2.5, "min": -5, "max": 20, "stepSize": 0.5, "activeColor": "#FF5722", "inactiveColor": null, "showValue": true, "roundValue": false,
            "decimals": 1, "platformType": "adaptive" });
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.value, n.props.form.step, n.props.form.decimals), (2.5, Some(0.5), 1));
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        let expected = format!("Slider.adaptive(min: -5.0, max: 20.0, value: ((_ffValues['{id}'] as num?)?.toDouble() ?? 2.5), activeColor: Color(0xFFFF5722), inactiveColor: Colors.transparent, divisions: 50, label: (((_ffValues['{id}'] as num?)?.toDouble() ?? 2.5)).toStringAsFixed(1), onChanged: (v) async {{\nsafeSetState(() {{ _ffValues['{id}'] = v; }});\n}}),");
        assert!(code.contains(&expected), "{code}");
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "disabled": true }) }).unwrap();
        assert!(crate::codegen::page_file(&p, &p.pages[0]).text.contains("onChanged: null)"));
        assert!(crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "decimals": -1 }) }).is_err());
    }
}
