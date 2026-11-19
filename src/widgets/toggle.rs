//! What the form widgets holding a bool share in the widget registry (PLAN_MIGRATION.md, phase 4, family 3):
//! Checkbox, Switch and their list tiles (crate::widgets::checkbox, switch, list_tile). Their value is Initial Value,
//! or its variable, kept in the page's `_ffValues`; onChanged keeps the new value there, then runs the On Toggled On /
//! Off actions; "… Disable Options" makes onChanged null while its condition (bound to "disabled") holds, and gives
//! the disabled colours.

use super::panel::PanelCtx;
use super::{color_from, color_value, from, PropSpec, PropType};
use crate::app::{MUTED, TEXT};
use crate::codegen::Gen;
use crate::model::{ColorRef, Node, WidgetProps, Trigger, VarType};
use crate::right::{color_chip, switch_line};
use egui::{RichText, Ui};
use serde_json::{json, Value};

fn get_checked(p: &WidgetProps) -> Value {
    json!(p.checked())
}

fn set_checked(p: &mut WidgetProps, v: Value) -> Result<(), String> {
    *p.checked_mut() = from("initialValue", v)?;
    Ok(())
}

/// "Checkbox / Switch Initial Value ⚙". Not Flutter's `value`: the stored `value` is another field (a number).
pub(super) const fn initial_value(label: &'static str) -> PropSpec {
    PropSpec { name: "initialValue", label, ty: PropType::Bool, optional: false,
        help: "Flutter's value: on or off at the start (and in the editor) when it has no variable; the page then keeps the person's choice",
        binding: Some("checked"), fields: &["checked"], get: get_checked, set: set_checked }
}

/// "… Disable Options": the switch only turns the options on; the widget is disabled while their condition holds.
pub(super) const fn disable_options(label: &'static str) -> PropSpec {
    PropSpec { name: "disableOptions", label, ty: PropType::Bool, optional: false,
        help: "the widget is disabled (onChanged null, its disabled colours) while the condition bound to \"disabled\" holds",
        binding: Some("disabled"), fields: &["form.disable_options"],
        get: |p| json!(p.form().disable_options), set: |p, v| { p.form_mut().disable_options = from("disableOptions", v)?; Ok(()) } }
}

pub(super) const DISABLE_PREVIEW: PropSpec = PropSpec { name: "disablePreview", label: "Preview in UI Builder", ty: PropType::Bool, optional: false,
    help: "the canvas shows the widget disabled (not exported)", binding: None, fields: &["form.disable_preview"],
    get: |p| json!(p.form().disable_preview), set: |p, v| { p.form_mut().disable_preview = from("disablePreview", v)?; Ok(()) } };

/// A disabled colour: slot `$slot` of `form.disabled_colors`, with Disable Options (no ⚙).
macro_rules! disabled_color {
    ($name:literal, $label:literal, $help:literal, $slot:literal) => {
        PropSpec { name: $name, label: $label, ty: PropType::Color, optional: true, help: $help, binding: None, fields: &["form.disabled_colors"],
            get: |p| color_value(&p.form().disabled_colors[$slot]), set: |p, v| { p.form_mut().disabled_colors[$slot] = color_from($name, v)?; Ok(()) } }
    };
}
pub(super) use disabled_color;

/// The Checkbox's disabled colour (the box's fill while disabled), its list tile's too.
pub(super) const DISABLED_CHECK_COLOR: PropSpec = disabled_color!("disabledCheckColor", "Disabled Check Color", "with disableOptions: the box's fill while disabled", 0);

/// The four disabled colours of a Switch and of its list tile (Flutter's thumbColor / trackColor while disabled).
pub(super) const DISABLED_ACTIVE_TRACK_COLOR: PropSpec = disabled_color!("disabledActiveTrackColor", "Disabled Active Track Color", "with disableOptions: the track while on", 1);
pub(super) const DISABLED_INACTIVE_TRACK_COLOR: PropSpec = disabled_color!("disabledInactiveTrackColor", "Disabled Inactive Track Color", "with disableOptions: the track while off", 2);
pub(super) const DISABLED_INACTIVE_THUMB_COLOR: PropSpec = disabled_color!("disabledInactiveThumbColor", "Disabled Inactive Thumb Color", "with disableOptions: the thumb while off", 3);

/// "Platform Type" of a Switch and its list tile: Adaptive (Switch.adaptive) or Android (Material).
pub(super) const PLATFORM_TYPE: PropSpec = PropSpec { name: "platformType", label: "Platform Type", ty: PropType::Choice(&["adaptive", "android"]), optional: false,
    help: "adaptive: the platform's own switch (.adaptive); android: Material's everywhere", binding: None, fields: &["form.platform_android"],
    get: |p| json!(if p.form().platform_android { "android" } else { "adaptive" }),
    set: |p, v| {
        let s: String = from("platformType", v)?;
        p.form_mut().platform_android = match s.as_str() { "android" | "Android" => true, "adaptive" | "Adaptive" => false, _ => return Err("\"platformType\" is one of adaptive, android".into()) };
        Ok(())
    } };

/// "… Initial Value ⚙" with the original's square check (right/strips/checkbox, switch, switchlisttile).
pub(super) fn initial_value_row(ui: &mut Ui, ctx: &mut PanelCtx, label: &str) {
    let checked = ctx.props.checked_mut();
    crate::bindings::row_keyed(ui, label, ctx.id, "checked", VarType::Boolean, ctx.bindings, ctx.choices, |ui| { crate::right::square_check(ui, checked, label, TEXT); });
}

/// "… Disable Options" of a Switch, a Checkbox or their list tiles: the title, its tooltip (the original's text) and
/// the disabled colours with the slot of FormExtras.disabled_colors each edits.
pub(super) type DisableSpec = (&'static str, &'static str, &'static [(&'static str, usize)]);
pub(super) const SWITCH_DISABLE: DisableSpec = ("Switch Disable Options", "Turn on to set the disabled condition below. When true, the switch will not be clickable.",
    &[("Disabled Active Color", 0), ("Disabled Active Track Color", 1), ("Disabled Inactive Track Color", 2), ("Disabled Inactive Thumb Color", 3)]);
pub(super) const SWITCH_TILE_DISABLE: DisableSpec = ("Switch Disable Options", "Turn on to set the disabled condition below. When true, the switch will not be clickable.",
    &[("Disabled Active Thumb Color", 0), ("Disabled Active Track Color", 1), ("Disabled Inactive Thumb Color", 3), ("Disabled Inactive Track Color", 2)]);
pub(super) const CHECK_DISABLE: DisableSpec = ("Checkbox Disable Options", "Turn on to set the disabled condition below. When true, the checkbox will not be clickable.",
    &[("Disabled Check Color", 0)]);

/// round13/switch, checkbox, checkboxlisttile, swlt: a bold switch row; on, the condition box (red "Unset" until a
/// Boolean is bound), "Preview in UI Builder" and the disabled colours.
pub(super) fn disable_block(ui: &mut Ui, ctx: &mut PanelCtx, spec: DisableSpec) {
    let (id, theme) = (ctx.id, ctx.theme);
    let f = ctx.props.form_mut();
    let (title, tip, colors) = spec;
    ui.separator();
    switch_line(ui, title, true, &mut f.disable_options).on_hover_text(tip);
    if !f.disable_options { return; }
    crate::bindings::condition_box(ui, id, "disabled", ctx.bindings, ctx.choices);
    ui.checkbox(&mut f.disable_preview, RichText::new("Preview in UI Builder").color(MUTED).size(12.5));
    for (label, slot) in colors {
        ui.columns(2, |cols| {
            cols[0].label(RichText::new(*label).color(MUTED).size(12.5));
            color_chip(&mut cols[0], ("disabled-color", id, *slot), &mut f.disabled_colors[*slot], theme, ColorRef::None);
        });
    }
}

/// The widget's value: Initial Value's variable, or the one the page keeps in `_ffValues`.
pub(super) fn value(g: &Gen, n: &Node) -> String {
    crate::bindings::dart_value(g.project, &n.props, "checked").unwrap_or_else(|| format!("(_ffValues['{}'] as bool? ?? {})", n.id, n.props.checked()))
}

/// onChanged as `Arg::Callback`: its head (null first while Disable Options' condition holds) and its body, which
/// keeps the new value in `_ffValues` then runs the On Changed / On Selected actions and the On Toggled On / Off ones
/// under their test, at the margin (`Gen::callback_body`, on a generator of its own as before).
pub(super) fn on_changed(g: &Gen, n: &Node) -> (String, Vec<String>) {
    let p = &n.props;
    let head = "(v) async {";
    let condition = if p.form().disable_options { crate::bindings::dart_value(g.project, p, "disabled") } else { None };
    let head = match condition {
        Some(condition) => format!("({condition}) ? null : {head}"),
        None => head.to_string(),
    };
    let body = g.callback_body(n, &[Trigger::OnChanged, Trigger::OnSelected, Trigger::OnToggledOn, Trigger::OnToggledOff], "v");
    (head, body.lines().map(String::from).collect())
}

/// A Checkbox's fill through WidgetStateProperty while Disable Options has its colour (round13/checkbox): the
/// disabled colour, the active colour when checked.
pub(super) fn disabled_fill(n: &crate::codegen::Names, disabled: &ColorRef, active: &str) -> String {
    format!("WidgetStateProperty.resolveWith((states) => states.contains(WidgetState.disabled) ? {} : states.contains(WidgetState.selected) ? {active} : null)", crate::codegen::color(n, disabled))
}
