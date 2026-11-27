use crate::export::codegen::Gen;
use crate::core::model::{Node, Trigger, WidgetProps};
use serde_json::json;
use super::{PropSpec, PropType, from};

pub(super) const OPTIONS: PropSpec = PropSpec { name: "options", label: "Define Options", ty: PropType::Object, optional: false,
    help: "the written options, a list of texts; a list variable can give them instead (binding \"options\"); each option's ⚙ is binding \"option_0\", \"option_1\"…",
    binding: Some("options"), fields: &["options"],
    get: |p| json!(p.options()), set: |p, v| { *p.options_mut() = from("options", v)?; Ok(()) }, ff: None, dart: None };

pub(super) fn options_code(g: &Gen, p: &WidgetProps, written: &[String]) -> String {
    crate::core::bindings::dart_value(g.project, p, "options").unwrap_or_else(|| format!("[{}]", written.join(", ")))
}

pub(super) fn written(g: &Gen, p: &WidgetProps) -> Vec<String> {
    p.options().iter().enumerate().map(|(i, o)| crate::core::bindings::dart_value(g.project, p, &format!("option_{i}")).unwrap_or_else(|| g.text(o))).collect()
}

pub(super) fn on_changed(g: &Gen, n: &Node) -> (String, Vec<String>) {
    let body = g.callback_body(n, &[Trigger::OnChanged, Trigger::OnSelected, Trigger::OnToggledOn, Trigger::OnToggledOff], "val");
    ("(val) async {".to_string(), body.lines().map(String::from).collect())
}

pub(crate) fn add_option(p: &mut WidgetProps) {
    let n = p.options().len() + 1;
    p.options_mut().push(format!("Option {n}"));
}
