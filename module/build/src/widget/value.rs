//! What the form widgets holding a number share in the widget registry (PLAN_MIGRATION.md, phase 4, family 3):
//! Slider, RatingBar and CountController (crate::widgets::slider, rating_bar, count_controller). Their value is the
//! stored `value` (Initial Value, Initial Rating, Initial Count), or its variable (⚙ "value"), kept in the page's
//! `_values`; the callback keeps the new value there, then runs the On Changed / On Selected actions.
//! variable_sources reads the same `value` for the Widget State.

use crate::export::codegen::Gen;
use crate::core::model::{Node, Trigger};
use serde_json::{json, Value};

/// The value as a double: Initial Value's variable, or the one the page keeps in `_values`.
pub(super) fn double(g: &Gen, n: &Node) -> String {
    crate::core::bindings::dart_value(g.project, &n.props, "value").unwrap_or_else(|| format!("((_values['{}'] as num?)?.toDouble() ?? {})", n.id, n.props.value()))
}

/// The callback keeping the new value (`variable`) as `Arg::Callback`: its head and its body, which runs the On
/// Changed / On Selected actions at the margin (`Gen::callback_body`, on a generator of its own, as the rewrite of
/// `(v) => safeSetState(…)` it replaces did).
pub(super) fn on_changed(g: &Gen, n: &Node, variable: &str) -> (String, Vec<String>) {
    let body = g.callback_body(n, &[Trigger::OnChanged, Trigger::OnSelected, Trigger::OnToggledOn, Trigger::OnToggledOff], variable);
    (format!("({variable}) async {{"), body.lines().map(String::from).collect())
}

/// A whole number kept in a float field (RatingBar's itemCount, CountController's stepSize) as the agent reads it: an
/// integer when it is one, else the number as stored (written by hand), so that it reads back exactly.
pub(super) fn whole(v: f32) -> Value {
    if v.is_finite() && v.fract() == 0.0 && v.abs() < 1e15 { json!(v as i64) } else { json!(v) }
}
