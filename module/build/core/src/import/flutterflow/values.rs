use serde_json::Value;
use std::collections::{BTreeMap, HashMap};

const SPACING: &[(&str, f64)] = &[("xs", 4.0), ("sm", 8.0), ("md", 16.0), ("lg", 24.0), ("xl", 32.0), ("xxl", 48.0)];
const RADIUS: &[(&str, f64)] = &[("sm", 8.0), ("md", 16.0), ("lg", 24.0), ("full", 9999.0)];

fn constants(files: &BTreeMap<String, String>) -> HashMap<String, Value> {
    let mut out = HashMap::new();
    let Some(Value::Array(fields)) = crate::import::flutterflow::yaml(files, "app-constants.yaml").and_then(|v| v.get("fields").cloned()) else { return out };
    for f in &fields {
        let scalar = crate::import::flutterflow::text_of(f, "parameter.dataType.scalarType").unwrap_or_default();
        if crate::import::flutterflow::at(f, "parameter.dataType.listType").is_some() { continue }
        let text = match f.get("serializedValue") {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Array(a)) => a.first().and_then(Value::as_str).unwrap_or_default().to_string(),
            Some(Value::Number(n)) => n.to_string(),
            Some(Value::Bool(b)) => b.to_string(),
            _ => continue,
        };
        let value = match scalar.as_str() {
            "Integer" | "Double" => text.trim().parse::<f64>().ok().and_then(serde_json::Number::from_f64).map(Value::Number),
            "Boolean" => match text.trim() { "true" => Some(Value::Bool(true)), "false" => Some(Value::Bool(false)), _ => None },
            _ => None,
        };
        let Some(value) = value else { continue };
        for k in ["parameter.identifier.key", "parameter.identifier.name"] {
            if let Some(id) = crate::import::flutterflow::text_of(f, k).filter(|s| !s.is_empty()) { out.insert(id, value.clone()); }
        }
    }
    out
}

fn tokens(files: &BTreeMap<String, String>) -> HashMap<(String, String), f64> {
    let theme = crate::import::flutterflow::yaml(files, "theme.yaml").unwrap_or(Value::Null);
    let mut out = HashMap::new();
    for (ty, field, defaults) in [("SPACING", "spacingTokens", SPACING), ("RADIUS", "radiusTokens", RADIUS)] {
        match theme.get(field).and_then(Value::as_array).filter(|a| !a.is_empty()) {
            Some(list) => for t in list {
                let Some(value) = crate::import::flutterflow::num(t, "value") else { continue };
                for k in ["identifier.key", "identifier.name"] {
                    if let Some(id) = crate::import::flutterflow::text_of(t, k).filter(|s| !s.is_empty()) { out.insert((ty.to_string(), id), value as f64); }
                }
            },
            None => for (name, value) in defaults { out.insert((ty.to_string(), name.to_string()), *value); },
        }
    }
    out
}

fn value_of(var: &Value, constants: &HashMap<String, Value>, tokens: &HashMap<(String, String), f64>) -> Option<Value> {
    if var.get("operations").and_then(Value::as_array).is_some_and(|a| !a.is_empty()) { return None }
    match crate::import::flutterflow::text_of(var, "source")?.as_str() {
        "CONSTANTS" => {
            let c = crate::import::flutterflow::at(var, "baseVariable.constants")?;
            ["identifier.key", "identifier.name"].iter().filter_map(|k| crate::import::flutterflow::text_of(c, k)).find_map(|id| constants.get(&id).cloned())
        }
        "DESIGN_TOKENS" => {
            let t = crate::import::flutterflow::at(var, "baseVariable.designToken")?;
            let ty = crate::import::flutterflow::text_of(t, "tokenType")?;
            let value = ["token.key", "token.name"].iter().filter_map(|k| crate::import::flutterflow::text_of(t, k)).find_map(|id| tokens.get(&(ty.clone(), id)).copied())?;
            serde_json::Number::from_f64(value).map(Value::Number)
        }
        _ => None,
    }
}

fn fill(v: &mut Value, constants: &HashMap<String, Value>, tokens: &HashMap<(String, String), f64>) -> usize {
    let mut n = 0;
    match v {
        Value::Object(o) => {
            if !o.contains_key("inputValue") {
                if let Some(value) = o.get("variable").and_then(|var| value_of(var, constants, tokens)) {
                    o.insert("inputValue".into(), value);
                    n += 1;
                }
            }
            for x in o.values_mut() { n += fill(x, constants, tokens); }
        }
        Value::Array(a) => for x in a { n += fill(x, constants, tokens); },
        _ => {}
    }
    n
}

pub fn resolve(files: &mut BTreeMap<String, String>) -> usize {
    let widgets: Vec<String> = files.iter()
        .filter(|(k, t)| (k.starts_with("page/") || k.starts_with("component/")) && k.contains("/node/") && !k.contains("/trigger_actions/") && k.ends_with(".yaml")
            && (t.contains("CONSTANTS") || t.contains("DESIGN_TOKENS")))
        .map(|(k, _)| k.clone()).collect();
    if widgets.is_empty() { return 0 }
    let (constants, tokens) = (constants(files), tokens(files));
    let mut n = 0;
    for path in widgets {
        let Ok(mut v) = crate::editor::data::yaml_edit::to_json(&files[&path]) else { continue };
        let Some(props) = v.get_mut("props") else { continue };
        let k = fill(props, &constants, &tokens);
        if k > 0 {
            n += k;
            files.insert(path, v.to_string());
        }
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_padding_from_a_constant_or_a_token_has_its_value() {
        let mut files = BTreeMap::new();
        files.insert("app-constants.yaml".to_string(), r#"{"fields": [{"parameter": {"identifier": {"name": "side", "key": "7dmvhd"}, "dataType": {"scalarType": "Double"}}, "serializedValue": "20"}]}"#.to_string());
        files.insert("theme.yaml".to_string(), r#"{"spacingTokens": [{"identifier": {"name": "md", "key": "md"}, "value": 16}]}"#.to_string());
        let node = "page/id-Scaffold_a/page-widget-tree-outline/node/id-Row_r.yaml";
        files.insert(node.to_string(), r#"{"key": "Row_r", "type": "Row", "props": {"padding": {
            "leftValue": {"variable": {"source": "CONSTANTS", "baseVariable": {"constants": {"identifier": {"key": "7dmvhd"}}}}},
            "rightValue": {"variable": {"source": "DESIGN_TOKENS", "baseVariable": {"designToken": {"tokenType": "SPACING", "token": {"name": "md", "key": "md"}}}}},
            "topValue": {"variable": {"source": "DESIGN_TOKENS", "baseVariable": {"designToken": {"tokenType": "RADIUS", "token": {"key": "full"}}}}},
            "bottomValue": {"inputValue": 3}},
            "text": {"textValue": {"variable": {"source": "CONSTANTS", "baseVariable": {"constants": {"identifier": {"key": "other"}}}}}}}}"#.to_string());
        assert_eq!(resolve(&mut files), 3);
        let v = crate::import::flutterflow::yaml(&files, node).unwrap();
        assert_eq!(crate::import::flutterflow::num(&v, "props.padding.leftValue.inputValue"), Some(20.0));
        assert_eq!(crate::import::flutterflow::num(&v, "props.padding.rightValue.inputValue"), Some(16.0));
        assert_eq!(crate::import::flutterflow::num(&v, "props.padding.topValue.inputValue"), Some(9999.0));
        assert_eq!(crate::import::flutterflow::num(&v, "props.padding.bottomValue.inputValue"), Some(3.0));
        assert!(crate::import::flutterflow::at(&v, "props.padding.leftValue.variable").is_some());
        assert!(crate::import::flutterflow::at(&v, "props.text.textValue.inputValue").is_none());
    }
}
