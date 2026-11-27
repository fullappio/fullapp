use crate::export::codegen::Gen;
use crate::core::model::{Node, Trigger};
use serde_json::{json, Value};

pub(super) fn double(g: &Gen, n: &Node) -> String {
    crate::core::bindings::dart_value(g.project, &n.props, "value").unwrap_or_else(|| format!("((_values['{}'] as num?)?.toDouble() ?? {})", n.id, n.props.value()))
}

pub(super) fn on_changed(g: &Gen, n: &Node, variable: &str) -> (String, Vec<String>) {
    let body = g.callback_body(n, &[Trigger::OnChanged, Trigger::OnSelected, Trigger::OnToggledOn, Trigger::OnToggledOff], variable);
    (format!("({variable}) async {{"), body.lines().map(String::from).collect())
}

pub(super) fn whole(v: f32) -> Value {
    if v.is_finite() && v.fract() == 0.0 && v.abs() < 1e15 { json!(v as i64) } else { json!(v) }
}
