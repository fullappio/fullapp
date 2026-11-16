//! Widgets told by what differs from a new widget of their kind (`widgets::template`): the agent's view
//! (`ai_builder::compact_node`, which then shows the props of the registry under their Flutter names) and, next, the
//! saved project (format 2, PLAN_MIGRATION.md phase 4).

use crate::model::Kind;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

/// Fields taken whole, never field by field: a colour is one value.
pub(crate) const WHOLE_FIELDS: [&str; 4] = ["color", "fill", "border_color", "background"];

/// A new widget of the kind as JSON (`widgets::template`), made once per kind. Its ids (its own and its children's)
/// are whatever the first call gave: they are never compared.
pub fn template_value(kind: Kind) -> Value {
    static CACHE: OnceLock<Mutex<HashMap<Kind, Value>>> = OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    if let Some(v) = cache.lock().unwrap().get(&kind) {
        return v.clone();
    }
    let v = serde_json::to_value(crate::widgets::template(kind)).unwrap_or_default();
    cache.lock().unwrap().entry(kind).or_insert(v).clone()
}

/// Fill what an object is missing from a template (recursively for objects); lists and values are kept.
pub(crate) fn fill_missing(v: &mut Value, template: &Value) {
    if let (Some(o), Some(t)) = (v.as_object_mut(), template.as_object()) {
        for (k, tv) in t {
            match o.get_mut(k) {
                None => {
                    o.insert(k.clone(), tv.clone());
                }
                Some(cur) if cur.is_object() && tv.is_object() && !WHOLE_FIELDS.contains(&k.as_str()) => fill_missing(cur, tv),
                _ => {}
            }
        }
    }
}

/// The inverse of `fill_missing`: leave out what the template already says, so that `fill_missing` gives `v` back.
pub(crate) fn strip_defaults(v: &mut Value, template: &Value) {
    let (Some(o), Some(t)) = (v.as_object_mut(), template.as_object()) else { return };
    // A field the template has but `v` left out (saved as empty) must be said empty, or reading it back would
    // take the template's value.
    for (k, tv) in t {
        if !o.contains_key(k) {
            let empty = match tv {
                Value::Array(_) => serde_json::json!([]),
                Value::Object(_) => serde_json::json!({}),
                Value::String(_) => serde_json::json!(""),
                _ => Value::Null,
            };
            o.insert(k.clone(), empty);
        }
    }
    o.retain(|k, cur| t.get(k) != Some(cur));
    for (k, cur) in o.iter_mut() {
        if let Some(tv) = t.get(k) {
            if cur.is_object() && tv.is_object() && !WHOLE_FIELDS.contains(&k.as_str()) {
                strip_defaults(cur, tv)
            }
        }
    }
}

/// One widget's own fields as saved, from its JSON without `children`: what differs from a new widget of its kind,
/// then its `id` and `kind` (always written).
pub fn compact_own(v: &mut Value) {
    let Some(kind) = v.get("kind").and_then(|k| serde_json::from_value::<Kind>(k.clone()).ok()) else { return };
    let (id, kind_v) = (v["id"].clone(), v["kind"].clone());
    strip_defaults(v, &template_value(kind));
    if let Some(o) = v.as_object_mut() {
        o.remove("children");
        o.insert("id".into(), id);
        o.insert("kind".into(), kind_v);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A new widget as JSON with node ids (its own, its children's) at 0, since they are never compared.
    fn without_ids(kind: Kind) -> Value {
        fn zero_ids(v: &mut Value) {
            if let Some(o) = v.as_object_mut() {
                o.insert("id".into(), Value::from(0));
                o.get_mut("children").and_then(|c| c.as_array_mut()).into_iter().flatten().for_each(zero_ids);
            }
        }
        let mut v = serde_json::to_value(crate::widgets::template(kind)).unwrap();
        zero_ids(&mut v);
        v
    }

    /// Two new widgets of a kind differ only by their ids: what is left out is the same in every session.
    #[test]
    fn templates_are_the_same_on_every_call() {
        for spec in crate::widgets::ALL {
            let first = without_ids(spec.kind);
            crate::model::new_id();
            assert_eq!(first, without_ids(spec.kind), "{:?}", spec.kind);
        }
    }
}
