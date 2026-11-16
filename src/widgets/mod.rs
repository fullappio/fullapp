//! The widget registry (PLAN_MIGRATION.md, phase 3): each widget described in one module (its props, rules and
//! code), and everything else (the agent's view and schema, the generator, the checks) read from there. Text was the
//! pilot; Divider, VerticalDivider and Spacer followed (phase 4); the other widgets still go through codegen.rs,
//! right.rs and render.rs until their turn.
//!
//! Props keep living in `model::Props` for now: each prop here says how to read and write its fields there, under
//! the name the agent uses (Flutter's argument name where there is one).

pub mod divider;
pub mod panel;
pub mod spacer;
pub mod text;
pub mod vertical_divider;

use crate::model::{ColorRef, Kind, Node, Project, Props};
use serde_json::{json, Map, Value};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PropType {
    Text,
    Number,
    Integer,
    Bool,
    /// A theme colour name ("Primary"), "#RRGGBB" / "#AARRGGBB", or null for none.
    Color,
    Choice(&'static [&'static str]),
    /// A JSON object or list, shaped as `help` says.
    Object,
}

pub struct PropSpec {
    /// The name the agent reads and writes: Flutter's argument name where there is one.
    pub name: &'static str,
    /// The label of its row in the properties panel.
    pub label: &'static str,
    pub ty: PropType,
    /// Null is allowed (the prop is then unset).
    pub optional: bool,
    pub help: &'static str,
    /// The ⚙ binding key that can set it from a variable.
    pub binding: Option<&'static str>,
    /// The `Props` fields it is stored in (serialized names, nested with '.'), so the agent's view shows the prop
    /// instead of them.
    pub fields: &'static [&'static str],
    pub get: fn(&Props) -> Value,
    pub set: fn(&mut Props, Value) -> Result<(), String>,
}

pub struct WidgetSpec {
    pub kind: Kind,
    pub description: &'static str,
    pub props: &'static [PropSpec],
    /// Problems of one widget of this kind: (severity 2 error / 1 warning, message).
    pub rules: fn(&Project, &Node) -> Vec<(u8, String)>,
    /// The rows of its properties section, in order (crate::widgets::panel).
    pub panel: &'static [panel::Row],
}

pub fn spec(kind: Kind) -> Option<&'static WidgetSpec> {
    match kind {
        Kind::Text => Some(&text::SPEC),
        Kind::Divider => Some(&divider::SPEC),
        Kind::VerticalDivider => Some(&vertical_divider::SPEC),
        Kind::Spacer => Some(&spacer::SPEC),
        _ => None,
    }
}

/// The rules of a widget that has none.
pub fn no_rules(_: &Project, _: &Node) -> Vec<(u8, String)> {
    vec![]
}

/// A value of the agent's JSON as the field's type.
pub fn from<T: serde::de::DeserializeOwned>(name: &str, v: Value) -> Result<T, String> {
    serde_json::from_value(v.clone()).map_err(|_| format!("\"{name}\" can't be {v}"))
}

/// A colour as the agent writes it: a theme colour name, "#RRGGBB" or "#AARRGGBB", `{"Hex": "#…"}`, the stored
/// forms (`{"Theme": …}`, `{"Custom": [r, g, b, a]}`), or null for none.
pub fn color_from(name: &str, v: Value) -> Result<ColorRef, String> {
    match &v {
        Value::Null => Ok(ColorRef::None),
        Value::String(s) if s.starts_with('#') => hex(s).ok_or(format!("\"{name}\": {s} isn't a colour; write #RRGGBB or #AARRGGBB")),
        Value::String(s) => Ok(ColorRef::Theme(s.clone())),
        Value::Object(o) if o.contains_key("Hex") => color_from(name, o["Hex"].clone()),
        _ => from(name, v),
    }
}

/// The agent's form of a colour: the theme colour's name, "#RRGGBB" (with alpha when not opaque), or null.
pub fn color_value(c: &ColorRef) -> Value {
    match c {
        ColorRef::Theme(n) => json!(n),
        ColorRef::Custom([r, g, b, 255]) => json!(format!("#{r:02X}{g:02X}{b:02X}")),
        ColorRef::Custom([r, g, b, a]) => json!(format!("#{a:02X}{r:02X}{g:02X}{b:02X}")),
        ColorRef::None => Value::Null,
    }
}

fn hex(s: &str) -> Option<ColorRef> {
    let h = s.trim_start_matches('#');
    let n = u32::from_str_radix(h, 16).ok()?;
    match h.len() {
        6 => Some(ColorRef::Custom([(n >> 16) as u8, (n >> 8) as u8, n as u8, 255])),
        8 => Some(ColorRef::Custom([(n >> 16) as u8, (n >> 8) as u8, n as u8, (n >> 24) as u8])),
        _ => None,
    }
}

/// `{"Hex": "#…"}` anywhere in the agent's JSON, stored as `{"Custom": [r, g, b, a]}`: the form AGENTS.md used to
/// give, which the project format never read.
pub fn normalize_hex_colors(v: &mut Value) {
    match v {
        Value::Object(o) if o.len() == 1 && o.get("Hex").is_some_and(|h| h.is_string()) => {
            if let Some(c) = o["Hex"].as_str().and_then(hex) {
                *v = serde_json::to_value(c).unwrap_or(Value::Null);
            }
        }
        Value::Object(o) => o.values_mut().for_each(normalize_hex_colors),
        Value::Array(a) => a.iter_mut().for_each(normalize_hex_colors),
        _ => {}
    }
}

/// A widget's props as the agent sees them: the registry's props under their names, then any other field of the
/// stored props, each only when it differs from a new widget of the kind. `stored` is the compact stored props.
pub fn agent_props(n: &Node, stored: &mut Map<String, Value>) {
    let Some(spec) = spec(n.kind) else { return };
    let fresh = Node::new(n.kind);
    for prop in spec.props {
        for field in prop.fields {
            stored.remove(field.split('.').next().unwrap_or(field));
        }
    }
    // A shared struct (`button`) holds fields of several props: put back what isn't covered by one.
    let covered: Vec<&str> = spec.props.iter().flat_map(|p| p.fields.iter().copied()).collect();
    let full = serde_json::to_value(&n.props).unwrap_or_default();
    let fresh_full = serde_json::to_value(&fresh.props).unwrap_or_default();
    for parent in covered.iter().filter_map(|f| f.split_once('.').map(|(p, _)| p)).collect::<std::collections::BTreeSet<_>>() {
        let (Some(cur), Some(new)) = (full.get(parent).and_then(|v| v.as_object()), fresh_full.get(parent).and_then(|v| v.as_object())) else { continue };
        let rest: Map<String, Value> = cur.iter().filter(|(k, v)| !covered.contains(&format!("{parent}.{k}").as_str()) && new.get(*k) != Some(*v)).map(|(k, v)| (k.clone(), v.clone())).collect();
        if !rest.is_empty() {
            stored.insert(parent.to_string(), Value::Object(rest));
        }
    }
    for prop in spec.props {
        let value = (prop.get)(&n.props);
        if value != (prop.get)(&fresh.props) {
            stored.insert(prop.name.to_string(), value);
        }
    }
}

/// Lay the agent's props over a widget's: the registry's props through their setters (in the registry's order),
/// the rest left in `patch` for the stored fields. A registry prop given under a wrong type is refused.
pub fn set_agent_props(kind: Kind, props: &mut Props, patch: &mut Map<String, Value>) -> Result<(), String> {
    let Some(spec) = spec(kind) else { return Ok(()) };
    for prop in spec.props {
        // A stored field with the same name (text, color, italic…) goes through the prop too.
        if let Some(v) = patch.remove(prop.name) {
            (prop.set)(props, v)?;
        }
    }
    Ok(())
}

/// The names the agent may write for a widget's props.
pub fn agent_names(kind: Kind) -> Vec<String> {
    spec(kind).map(|s| s.props.iter().map(|p| p.name.to_string()).collect()).unwrap_or_default()
}

/// What the agent is told about a kind: its props with type, default, choices and help.
pub fn schema(kind: Kind) -> Option<Value> {
    let spec = spec(kind)?;
    let fresh = Node::new(kind);
    let props: Map<String, Value> = spec
        .props
        .iter()
        .map(|p| {
            let ty = match p.ty {
                PropType::Text => json!("string"),
                PropType::Number => json!("number"),
                PropType::Integer => json!("integer"),
                PropType::Bool => json!("boolean"),
                PropType::Color => json!("color"),
                PropType::Choice(_) => json!("choice"),
                PropType::Object => json!("object"),
            };
            let mut o = json!({ "type": ty, "label": p.label, "default": (p.get)(&fresh.props) });
            if let PropType::Choice(c) = p.ty { o["choices"] = json!(c); }
            if p.optional { o["nullable"] = json!(true); }
            if !p.help.is_empty() { o["help"] = json!(p.help); }
            if let Some(b) = p.binding { o["bindable"] = json!(b); }
            (p.name.to_string(), o)
        })
        .collect();
    Some(json!({ "kind": format!("{:?}", spec.kind), "description": spec.description, "props": props,
        "colors": "a theme colour name (\"Primary\", \"Primary Text\"…), \"#RRGGBB\" or \"#AARRGGBB\", or null",
        "common": "padding, alignment, visibility and the other props every widget has keep their stored names (see get_page)" }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A registry name that is also a stored field must be that same field: the agent's project.json carries stored
    /// fields, and the registry would read a field of another meaning as the prop (`width` on VerticalDivider).
    #[test]
    fn a_prop_name_never_shadows_another_stored_field() {
        let stored: Vec<String> = serde_json::to_value(Props::default()).unwrap().as_object().unwrap().keys().cloned().collect();
        let kinds: Vec<Kind> = crate::model::PALETTE.iter().flat_map(|c| c.kinds.iter().copied()).chain([Kind::VerticalDivider, Kind::Spacer]).collect();
        for kind in kinds {
            let Some(spec) = spec(kind) else { continue };
            for prop in spec.props {
                if stored.iter().any(|s| s == prop.name) {
                    assert!(prop.fields.contains(&prop.name), "{kind:?}: \"{}\" is also the stored field \"{}\", which the prop doesn't store", prop.name, prop.name);
                }
            }
        }
    }
}
