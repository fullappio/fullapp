use crate::export::codegen::Gen;
use crate::core::model::{ColorRef, Node, Trigger, WidgetProps};
use serde_json::{Value, json};
use super::{PropSpec, PropType, color_from, color_value, from};

fn get_checked(p: &WidgetProps) -> Value {
    json!(p.checked())
}

fn set_checked(p: &mut WidgetProps, v: Value) -> Result<(), String> {
    *p.checked_mut() = from("initialValue", v)?;
    Ok(())
}

pub(super) const fn initial_value(label: &'static str) -> PropSpec {
    PropSpec { name: "initialValue", label, ty: PropType::Bool, optional: false,
        help: "Flutter's value: on or off at the start (and in the editor) when it has no variable; the page then keeps the person's choice",
        binding: Some("checked"), fields: &["checked"], get: get_checked, set: set_checked, ff: None, dart: None }
}

pub(crate) const fn disable_options(label: &'static str) -> PropSpec {
    PropSpec { name: "disableOptions", label, ty: PropType::Bool, optional: false,
        help: "the widget is disabled (onChanged null, its disabled colours) while the condition bound to \"disabled\" holds",
        binding: Some("disabled"), fields: &["form.disable_options"],
        get: |p| json!(p.form().disable_options), set: |p, v| { p.form_mut().disable_options = from("disableOptions", v)?; Ok(()) }, ff: None, dart: None }
}

pub(super) const DISABLE_PREVIEW: PropSpec = PropSpec { name: "disablePreview", label: "Preview in UI Builder", ty: PropType::Bool, optional: false,
    help: "the canvas shows the widget disabled (not exported)", binding: None, fields: &["form.disable_preview"],
    get: |p| json!(p.form().disable_preview), set: |p, v| { p.form_mut().disable_preview = from("disablePreview", v)?; Ok(()) }, ff: None, dart: None };

macro_rules! disabled_color {
    ($name:literal, $label:literal, $help:literal, $slot:literal) => {
        PropSpec { name: $name, label: $label, ty: PropType::Color, optional: true, help: $help, binding: None, fields: &["form.disabled_colors"],
            get: |p| color_value(&p.form().disabled_colors[$slot]), set: |p, v| { p.form_mut().disabled_colors[$slot] = color_from($name, v)?; Ok(()) }, ff: None, dart: None }
    };
}

pub(super) const DISABLED_CHECK_COLOR: PropSpec = disabled_color!("disabledCheckColor", "Disabled Check Color", "with disableOptions: the box's fill while disabled", 0);

pub(super) const DISABLED_ACTIVE_TRACK_COLOR: PropSpec = disabled_color!("disabledActiveTrackColor", "Disabled Active Track Color", "with disableOptions: the track while on", 1);

pub(super) const DISABLED_INACTIVE_TRACK_COLOR: PropSpec = disabled_color!("disabledInactiveTrackColor", "Disabled Inactive Track Color", "with disableOptions: the track while off", 2);

pub(super) const DISABLED_INACTIVE_THUMB_COLOR: PropSpec = disabled_color!("disabledInactiveThumbColor", "Disabled Inactive Thumb Color", "with disableOptions: the thumb while off", 3);

pub(super) const PLATFORM_TYPE: PropSpec = PropSpec { name: "platformType", label: "Platform Type", ty: PropType::Choice(&["adaptive", "android"]), optional: false,
    help: "adaptive: the platform's own switch (.adaptive); android: Material's everywhere", binding: None, fields: &["form.platform_android"],
    get: |p| json!(if p.form().platform_android { "android" } else { "adaptive" }),
    set: |p, v| {
        let s: String = from("platformType", v)?;
        p.form_mut().platform_android = match s.as_str() { "android" | "Android" => true, "adaptive" | "Adaptive" => false, _ => return Err("\"platformType\" is one of adaptive, android".into()) };
        Ok(())
    }, ff: None, dart: None };

pub(crate) type DisableSpec = (&'static str, &'static str, &'static [(&'static str, usize)]);

pub(super) const SWITCH_DISABLE: DisableSpec = ("Switch Disable Options", "Turn on to set the disabled condition below. When true, the switch will not be clickable.",
    &[("Disabled Active Color", 0), ("Disabled Active Track Color", 1), ("Disabled Inactive Track Color", 2), ("Disabled Inactive Thumb Color", 3)]);

pub(super) const SWITCH_TILE_DISABLE: DisableSpec = ("Switch Disable Options", "Turn on to set the disabled condition below. When true, the switch will not be clickable.",
    &[("Disabled Active Thumb Color", 0), ("Disabled Active Track Color", 1), ("Disabled Inactive Thumb Color", 3), ("Disabled Inactive Track Color", 2)]);

pub(super) const CHECK_DISABLE: DisableSpec = ("Checkbox Disable Options", "Turn on to set the disabled condition below. When true, the checkbox will not be clickable.",
    &[("Disabled Check Color", 0)]);

pub(crate) fn value(g: &Gen, n: &Node) -> String {
    crate::core::bindings::dart_value(g.project, &n.props, "checked").unwrap_or_else(|| format!("(_values['{}'] as bool? ?? {})", n.id, n.props.checked()))
}

pub(super) fn on_changed(g: &Gen, n: &Node) -> (String, Vec<String>) {
    let p = &n.props;
    let head = "(v) async {";
    let condition = if p.form().disable_options { crate::core::bindings::dart_value(g.project, p, "disabled") } else { None };
    let head = match condition {
        Some(condition) => format!("({condition}) ? null : {head}"),
        None => head.to_string(),
    };
    let body = g.callback_body(n, &[Trigger::OnChanged, Trigger::OnSelected, Trigger::OnToggledOn, Trigger::OnToggledOff], "v");
    (head, body.lines().map(String::from).collect())
}

pub(super) fn disabled_fill(disabled: &ColorRef, active: &str) -> String {
    format!("WidgetStateProperty.resolveWith((states) => states.contains(WidgetState.disabled) ? {} : states.contains(WidgetState.selected) ? {active} : null)", crate::export::codegen::color(disabled))
}

pub(crate) const DISABLED_KEYS: [&str; 4] = ["disabled_color_0", "disabled_color_1", "disabled_color_2", "disabled_color_3"];

pub(crate) type TileColors = &'static [(usize, usize, &'static str, &'static str, &'static str)];

pub(super) use disabled_color;
