//! Slider in the widget registry (PLAN_MIGRATION.md, phase 4, family 3): Material's Slider (Slider.adaptive unless
//! Platform Type is Android, as a new Slider is), its value kept in `_ffValues` (crate::widgets::value). Platform Type
//! stays drawn by right.rs, in the Platform section it shares with Switch and SwitchListTile.
//!
//! With Round Value (on for a new Slider) onChanged rounds the value, keeps it, then runs the actions; from a variable
//! (Initial Value's ⚙) the thumb starts there and follows the value the page keeps; limits from variables count the
//! divisions in Dart.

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
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "A slider between min and max whose value the page keeps; its On Selected actions run when it moves. initialValue can come from a Double variable (binding \"value\"): the thumb starts there.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
};

static PROPS: [PropSpec; 11] = [
    // Not `value`: the family's name for the starting value (Checkbox, Switch, TextField).
    PropSpec { name: "initialValue", label: "Initial Value", ty: PropType::Number, optional: false,
        help: "Flutter's value: where the thumb starts (and stands in the editor) when it has no variable; the page then keeps the person's choice",
        binding: Some("value"), fields: &["value"], get: |p| json!(p.value()), set: |p, v| { *p.value_mut() = from("initialValue", v)?; Ok(()) } },
    PropSpec { name: "min", label: "Minimum", ty: PropType::Number, optional: false, help: "", binding: Some("min"), fields: &["min"],
        get: |p| json!(p.min()), set: |p, v| { *p.min_mut() = from("min", v)?; Ok(()) } },
    PropSpec { name: "max", label: "Maximum", ty: PropType::Number, optional: false, help: "", binding: Some("max"), fields: &["max"],
        get: |p| json!(p.max()), set: |p, v| { *p.max_mut() = from("max", v)?; Ok(()) } },
    // Not `step`: the stored `step` is a CountController's.
    PropSpec { name: "stepSize", label: "Step Size", ty: PropType::Number, optional: true,
        help: "the value moves by this much: Flutter's divisions is (max - min) / stepSize, rounded (at least 1); null or 0 for a continuous slider",
        binding: None, fields: &["form.step"], get: |p| json!(p.form().step), set: |p, v| { p.form_mut().step = from("stepSize", v)?; Ok(()) } },
    // Not `color`: the stored `color` is this widget's active colour.
    PropSpec { name: "activeColor", label: "Active Color", ty: PropType::Color, optional: true, help: "the track before the thumb, and the thumb", binding: Some("color"), fields: &["color"],
        get: |p| color_value(p.color()), set: |p, v| { *p.color_mut() = color_from("activeColor", v)?; Ok(()) } },
    PropSpec { name: "inactiveColor", label: "Inactive Color", ty: PropType::Color, optional: true, help: "the track after the thumb", binding: Some("inactive_color"), fields: &["form.inactive_color"],
        get: |p| color_value(&p.form().inactive_color), set: |p, v| { p.form_mut().inactive_color = color_from("inactiveColor", v)?; Ok(()) } },
    // Not `label`: the stored `label` is another widget's text.
    PropSpec { name: "showValue", label: "Show Value", ty: PropType::Bool, optional: false, help: "Flutter's label: the value above the thumb while it moves, with `decimals` places",
        binding: None, fields: &["form.show_value"], get: |p| json!(p.form().show_value), set: |p, v| { p.form_mut().show_value = from("showValue", v)?; Ok(()) } },
    PropSpec { name: "roundValue", label: "Round Value", ty: PropType::Bool, optional: false, help: "the page keeps the value rounded to `decimals` places",
        binding: None, fields: &["form.round_value"], get: |p| json!(p.form().round_value), set: |p, v| { p.form_mut().round_value = from("roundValue", v)?; Ok(()) } },
    PropSpec { name: "decimals", label: "Num Decimal Places", ty: PropType::Integer, optional: false, help: "the decimal places of showValue and roundValue (0 to 255)",
        binding: None, fields: &["form.decimals"], get: |p| json!(p.form().decimals), set: |p, v| { p.form_mut().decimals = from("decimals", v)?; Ok(()) } },
    PropSpec { name: "disabled", label: "Disable", ty: PropType::Bool, optional: false, help: "onChanged null: the slider doesn't move", binding: None, fields: &["form.disabled"],
        get: |p| json!(p.form().disabled), set: |p, v| { p.form_mut().disabled = from("disabled", v)?; Ok(()) } },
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
    Row::When(|p| p.form().round_value, &[Row::Editor(Editor::Custom(decimals))]),
    Row::Separator,
    Row::BoldSwitch("disabled", "Disable"),
];

/// "Initial Value ⚙" in the left half.
fn initial_value(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (kind, id, choices) = (ctx.kind, ctx.id, ctx.choices);
    let (bindings, value) = (&mut *ctx.bindings, ctx.props.value_mut());
    ui.allocate_ui(vec2(ui.available_width() / 2.0, 52.0), |ui| {
        crate::bindings::row(ui, "Initial Value", kind, id, bindings, choices, |ui| { number_box(ui, ("sl-value", id), value); });
    });
}

/// Step Size (empty while unset) | Width ⚙, fixed, ∞ or unset, without PX | %.
fn step_width(ui: &mut Ui, ctx: &mut PanelCtx) {
    let id = ctx.id;
    let (b, ch) = (&mut *ctx.bindings, ctx.choices);
    let p = &mut *ctx.props;
    let mut step = p.form().step;
    let (mode, width) = (&mut p.width_mode, &mut p.width);
    ui.columns(2, |cols| {
        cols[0].label(RichText::new("Step Size").color(MUTED).size(12.5));
        optional_box(&mut cols[0], ("sl-step", id), &mut step);
        let mut value = match *mode { SizeMode::Auto => None, SizeMode::Fixed => Some(*width), SizeMode::Fill => Some(f32::INFINITY) };
        if crate::right::size_cell_plain(&mut cols[1], ("sl-width", id), "Width", &mut value, |ui| crate::bindings::variable_button(ui, "Width", id, "width", VarType::Double, b, ch)) {
            match value { None => *mode = SizeMode::Auto, Some(v) if v.is_infinite() => *mode = SizeMode::Fill, Some(v) => { *mode = SizeMode::Fixed; *width = v; } }
        }
    });
    if step != p.form().step { p.form_mut().step = step; }
}

/// "Num Decimal Places" in the left half.
fn decimals(ui: &mut Ui, ctx: &mut PanelCtx) {
    let id = ctx.id;
    let decimals = &mut ctx.props.form_mut().decimals;
    ui.label(RichText::new("Num Decimal Places").color(MUTED).size(12.5));
    ui.allocate_ui(vec2(ui.available_width() / 2.0, 30.0), |ui| { number_box(ui, ("sl-dec", id), decimals); });
}

/// The Slider on one line (right/slider): its limits, value and colours, the divisions of a step, the value's label,
/// onChanged (null while disabled, rounding the value, or keeping it then running the actions), in a SizedBox when
/// its width is fixed.
pub fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let f = p.form();
    // From a variable (Initial Value's ⚙), the thumb starts there, then follows the value the page keeps.
    let value = if p.bindings.contains_key("value") { format!("((_ffValues['{}'] as num?)?.toDouble() ?? {})", n.id, g.number(p, "value", p.value())) } else { value::double(g, n) };
    let (min, max) = (g.number(p, "min", p.min()), g.number(p, "max", p.max()));
    let mut c = Call::new(if f.platform_android { "Slider" } else { "Slider.adaptive" }).one_line()
        .arg("min", format!("{min:.1}"))
        .arg("max", format!("{max:.1}"))
        .arg("value", value.clone())
        .arg("activeColor", g.bound_color(p, "color", p.color()))
        .arg("inactiveColor", g.bound_color(p, "inactive_color", &f.inactive_color));
    if let Some(step) = f.step.filter(|s| *s > 0.0) {
        // Limits from variables: the divisions are counted in Dart.
        let divisions = if p.bindings.contains_key("min") || p.bindings.contains_key("max") {
            format!("(({max:.1} - {min:.1}) / {step}).round().clamp(1, 1000000).toInt()")
        } else {
            (((p.max() - p.min()) / step).round() as i64).max(1).to_string()
        };
        c = c.arg("divisions", divisions);
    }
    if f.show_value {
        c = c.arg("label", format!("({value}).toStringAsFixed({})", f.decimals));
    }
    let (head, body) = value::on_changed(g, n, "v");
    c = if f.disabled {
        c.arg("onChanged", "null")
    } else if f.round_value && body.len() == 1 {
        c.arg("onChanged", format!("(v) => safeSetState(() {{ _ffValues['{}'] = double.parse(v.toStringAsFixed({})); }})", n.id, f.decimals))
    } else if f.round_value {
        // Rounded, kept, then the actions (round19/code/Slider.dart rounds `newValue` first).
        c.arg_callback("onChanged", head, std::iter::once(format!("v = double.parse(v.toStringAsFixed({}));", f.decimals)).chain(body).collect())
    } else {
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
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::Slider).unwrap();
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
        assert_eq!((n.props.value(), n.props.form().step, n.props.form().decimals), (2.5, Some(0.5), 1));
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = format!("Slider.adaptive(min: -5.0, max: 20.0, value: ((_ffValues['{id}'] as num?)?.toDouble() ?? 2.5), activeColor: Color(0xFFFF5722), inactiveColor: Colors.transparent, divisions: 50, label: (((_ffValues['{id}'] as num?)?.toDouble() ?? 2.5)).toStringAsFixed(1), onChanged: (v) async {{\nsafeSetState(() {{ _ffValues['{id}'] = v; }});\n}}),");
        assert!(code.contains(&expected), "{code}");
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "disabled": true }) }).unwrap();
        assert!(crate::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("onChanged: null)"));
        assert!(crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "decimals": -1 }) }).is_err());
    }

    fn bind(n: &mut Node, key: &str) {
        n.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": "value", "ty": "Double" })).unwrap());
    }

    fn bug_code(nodes: Vec<Node>) -> String {
        let mut p = Project::blank("Bugs");
        p.app_state.push(crate::model::Variable::new("value", crate::model::VarType::Double, "4"));
        p.pages[0].root.children = nodes;
        crate::codegen::widgets_page_file(&p, &p.pages[0]).text
    }

    /// With Round Value, onChanged rounds the value, keeps it, then runs the On Selected / On Changed actions (bug:
    /// it ran none).
    #[test]
    fn round_value_runs_the_actions() {
        let mut slider = Node::new(Kind::Slider);
        slider.flows.push(crate::model::ActionFlow { trigger: crate::model::Trigger::OnSelected, actions: vec![crate::model::Action::ShowSnackBar { message: "Slid".into(), millis: 4000 }] });
        let id = slider.id;
        let code = bug_code(vec![slider]);
        let changed = &code[code.find("onChanged: ").expect(&code)..];
        assert!(changed.starts_with(&format!("onChanged: (v) async {{\nv = double.parse(v.toStringAsFixed(2));\nsafeSetState(() {{ _ffValues['{id}'] = v; }});\n")), "{code}");
        assert!(changed.contains("Slid"), "{code}");
    }

    /// From a variable (Initial Value's ⚙), the thumb starts there and then follows the person's choice, which the
    /// page keeps (bug: `value:` read the variable only, the slider didn't move).
    #[test]
    fn a_slider_from_a_variable_moves() {
        let mut slider = Node::new(Kind::Slider);
        bind(&mut slider, "value");
        let id = slider.id;
        let code = bug_code(vec![slider]);
        assert!(code.contains(&format!("value: ((_ffValues['{id}'] as num?)?.toDouble() ?? (AppState().value).toDouble()),")), "{code}");
    }

    /// With Step Size, the divisions come from the limits' variables when they have some (bug: from the panel's
    /// Minimum and Maximum).
    #[test]
    fn the_divisions_follow_the_limits_variables() {
        let mut slider = Node::new(Kind::Slider);
        slider.props.form_mut().step = Some(0.5);
        bind(&mut slider, "max");
        let code = bug_code(vec![slider]);
        assert!(code.contains("divisions: (((AppState().value).toDouble() - 0.0) / 0.5).round().clamp(1, 1000000).toInt(),"), "{code}");
    }
}

/// `code()` lowered (conception § 3.5, step 6): the Slider's box (`_RenderSlider.computeDryLayout`: as wide and high
/// as bounded constraints, else 144 + its parts' 48 wide and 48 high), drawn by `paint`.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::prim::Prim;
    let b = crate::layout::compose::single(&mut cx.tree, Prim::Custom(std::rc::Rc::new(crate::layout::forms::MaxOr { w: 192.0, h: 48.0 })), None, "Slider");
    cx.special.insert(b, crate::layout::build::Special::Paint(std::rc::Rc::new(n.clone()), 0));
    cx.part(n.id, b);
    b
}

/// The track's ends in the slider's box (`paint` draws it there; a tap or a drag in the preview maps to it).
pub fn track(rect: egui::Rect, s: f32) -> (f32, f32) {
    let inset = (24.0 * s).min(rect.width() / 2.0);
    (rect.left() + inset, rect.right() - inset)
}

/// The Slider in its rectangle (moved from render.rs): measured in the original's builder (calendar-0.png), the
/// track starts 24 dp in from each side, 4 dp tall after the thumb and 6 dp before it, thumb 20 dp across.
pub fn paint(r: &crate::render::Renderer, n: &Node, _part: u8, rect: egui::Rect) {
    use egui::{pos2, CornerRadius, Rect};
    let p = &n.props;
    let s = r.s;
    let painter = &r.painter;
    let v = r.rt(n.id).and_then(|v| v.num).unwrap_or(p.value());
    let t = ((v - p.min()) / (p.max() - p.min()).max(0.0001)).clamp(0.0, 1.0);
    let y = rect.center().y;
    let (l, right) = track(rect, s);
    let col = r.color(p.color());
    let inactive = if p.form().inactive_color == crate::model::ColorRef::None { col.gamma_multiply(0.3) } else { r.color(&p.form().inactive_color) };
    let x = l + (right - l) * t;
    let round = |h: f32| CornerRadius::same((h / 2.0) as u8);
    painter.rect_filled(Rect::from_min_max(pos2(x, y - 2.0 * s), pos2(right, y + 2.0 * s)), round(4.0 * s), inactive);
    painter.rect_filled(Rect::from_min_max(pos2(l, y - 3.0 * s), pos2(x, y + 3.0 * s)), round(6.0 * s), col);
    painter.circle_filled(pos2(x, y), 10.0 * s, col);
}
