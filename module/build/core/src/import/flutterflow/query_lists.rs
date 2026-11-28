use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};

const LISTS: &[&str] = &["ListView", "GridView", "Column", "Row", "Wrap", "PageView", "Carousel", "StaggeredView"];
const QUERY_SOURCES: &[&str] = &["FIRESTORE_REQUEST", "POSTGRES_QUERY", "SUPABASE_REQUEST"];

fn text<'a>(v: &'a Value, path: &str) -> Option<&'a str> {
    v.pointer(path).and_then(Value::as_str)
}

fn tree(outline: &Value, children: &mut HashMap<String, Vec<String>>, slots: &mut HashMap<String, Vec<String>>) {
    fn walk(v: &Value, children: &mut HashMap<String, Vec<String>>, slots: &mut HashMap<String, Vec<String>>) -> Vec<String> {
        match v {
            Value::Object(o) => {
                let key = o.get("key").and_then(Value::as_str).map(str::to_string);
                let (mut own, mut slotted) = (vec![], vec![]);
                for (k, x) in o {
                    if k == "children" {
                        if let Value::Array(a) = x {
                            for c in a {
                                own.extend(walk(c, children, slots));
                            }
                        }
                    } else if k != "key" {
                        slotted.extend(walk(x, children, slots));
                    }
                }
                match key {
                    Some(key) => {
                        children.insert(key.clone(), own);
                        slots.insert(key.clone(), slotted);
                        vec![key]
                    }
                    None => own.into_iter().chain(slotted).collect(),
                }
            }
            Value::Array(a) => a.iter().flat_map(|x| walk(x, children, slots)).collect(),
            _ => vec![],
        }
    }
    walk(outline, children, slots);
}

fn descendants(key: &str, children: &HashMap<String, Vec<String>>, slots: &HashMap<String, Vec<String>>, out: &mut Vec<String>) {
    out.push(key.to_string());
    for c in children.get(key).into_iter().chain(slots.get(key)).flatten() {
        descendants(c, children, slots, out);
    }
}

fn item_name(kind: &str, source: &str, supabase: bool) -> String {
    let mut s: String = kind.chars().next().map(|c| c.to_ascii_lowercase()).into_iter().chain(kind.chars().skip(1)).collect();
    s.push_str(&crate::export::codegen::pascal(source));
    s.push_str(if supabase { "Row" } else { "Record" });
    s
}

fn parameter_types(files: &BTreeMap<String, String>) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for (_, body) in files.iter().filter(|(p, _)| (p.starts_with("component/") || p.starts_with("page/")) && p.matches('/').count() == 1) {
        let Ok(v) = crate::editor::data::yaml_edit::to_json(body) else { continue };
        if let Some(params) = v.get("params").and_then(Value::as_object) {
            for (key, p) in params {
                if let Some(t) = text(p, "/dataType/scalarType") {
                    out.insert(key.clone(), t.to_string());
                }
            }
        }
    }
    out
}

fn point_at_item(v: &mut Value, list: &str, parameter: Option<&str>, types: &HashMap<String, String>) -> bool {
    let mut changed = false;
    match v {
        Value::Object(o) => {
            let ours = o.get("source").and_then(Value::as_str).is_some_and(|s| QUERY_SOURCES.contains(&s))
                && o.get("nodeKeyRef").and_then(|k| k.get("key")).and_then(Value::as_str) == Some(list);
            if ours {
                o.insert("source".into(), json!("GENERATOR_VARIABLE"));
                o.insert("baseVariable".into(), json!({ "generatorVariable": {} }));
                let mut ops: Vec<Value> = o.get("operations").and_then(Value::as_array).cloned().unwrap_or_default();
                for op in ops.iter_mut() {
                    let field = op.get("accessDocumentField").or_else(|| op.get("accessPostgresRowField")).cloned();
                    if let Some(f) = field {
                        let name = if text(&f, "/documentProperty") == Some("REFERENCE") { Some("reference".to_string()) } else { text(&f, "/fieldIdentifier/name").map(str::to_string) };
                        if let Some(name) = name {
                            *op = json!({ "accessDataStructField": { "fieldIdentifier": { "name": name } } });
                        }
                    }
                }
                if ops.is_empty() && parameter.and_then(|k| types.get(k)).is_some_and(|t| t == "DocumentReference") {
                    ops.push(json!({ "accessDataStructField": { "fieldIdentifier": { "name": "reference" } } }));
                }
                o.insert("operations".into(), Value::Array(ops));
                changed = true;
            }
            let pass_key = o.get("paramIdentifier").and_then(|p| p.get("key")).and_then(Value::as_str).map(str::to_string);
            for (_, x) in o.iter_mut() {
                changed |= point_at_item(x, list, pass_key.as_deref().or(parameter), types);
            }
        }
        Value::Array(a) => {
            for x in a {
                changed |= point_at_item(x, list, parameter, types);
            }
        }
        _ => {}
    }
    changed
}

pub fn rewrite(files: &mut BTreeMap<String, String>) -> usize {
    let outlines: Vec<String> = files.keys().filter(|k| k.ends_with("-widget-tree-outline.yaml")).cloned().collect();
    let types = parameter_types(files);
    let mut count = 0;
    for outline_path in outlines {
        let Some(outline) = files.get(&outline_path).and_then(|t| crate::editor::data::yaml_edit::to_json(t).ok()) else { continue };
        let dir = format!("{}/node/", outline_path.trim_end_matches(".yaml"));
        let (mut children, mut slots) = (HashMap::new(), HashMap::new());
        tree(&outline, &mut children, &mut slots);
        for (key, kids) in children.clone() {
            if kids.len() != 1 {
                continue;
            }
            let path = format!("{dir}id-{key}.yaml");
            let Some(mut node) = files.get(&path).and_then(|t| crate::editor::data::yaml_edit::to_json(t).ok()) else { continue };
            let kind = node.get("type").and_then(Value::as_str).unwrap_or("").to_string();
            let request = node.get("databaseRequest").cloned().unwrap_or(Value::Null);
            if !LISTS.contains(&kind.as_str()) || node.get("generatorVariable").is_some() || request.get("apiCall").is_some() || request.pointer("/returnParameter/dataType/listType").is_none() {
                continue;
            }
            let supabase = request.get("postgres").is_some() || request.get("postgresQuery").is_some() || request.get("supabaseQuery").is_some();
            let firestore = request.get("firestore").is_some() || request.get("firestoreQuery").is_some();
            if !supabase && !firestore {
                continue;
            }
            let source = text(&request, "/returnParameter/dataType/subType/collectionIdentifier/name")
                .or_else(|| text(&request, "/returnParameter/dataType/subType/tableIdentifier/name"))
                .or_else(|| text(&request, "/firestore/collectionIdentifier/name"))
                .or_else(|| text(&request, "/postgres/tableIdentifier/name"))
                .unwrap_or("item")
                .to_string();
            let item = item_name(&kind, &source, supabase);
            let query_source = if supabase { "POSTGRES_QUERY" } else { "FIRESTORE_REQUEST" };
            node["generatorVariable"] = json!({ "identifier": { "name": item }, "variable": { "source": query_source, "baseVariable": { "firestore": {} }, "nodeKeyRef": { "key": key } } });
            files.insert(path, node.to_string());
            let mut inside = vec![];
            descendants(&kids[0], &children, &slots, &mut inside);
            for d in inside {
                let own = format!("{dir}id-{d}.yaml");
                let folder = format!("{dir}id-{d}/");
                let paths: Vec<String> = files.keys().filter(|p| **p == own || p.starts_with(&folder)).cloned().collect();
                for p in paths {
                    let Some(mut v) = files.get(&p).and_then(|t| crate::editor::data::yaml_edit::to_json(t).ok()) else { continue };
                    if point_at_item(&mut v, &key, None, &types) {
                        files.insert(p, v.to_string());
                    }
                }
            }
            count += 1;
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_of_its_own_query_generates_its_child() {
        let mut files = BTreeMap::new();
        let dir = "page/id-Scaffold_d/page-widget-tree-outline";
        files.insert(format!("{dir}.yaml"), r#"{"node":{"key":"Scaffold_d","body":{"key":"Column_c","children":[{"key":"GridView_g","children":[{"key":"Container_m"}]}]}}}"#.to_string());
        files.insert(format!("{dir}/node/id-GridView_g.yaml"), r#"{"key":"GridView_g","type":"GridView","databaseRequest":{"returnParameter":{"dataType":{"listType":{"scalarType":"Document"},"subType":{"collectionIdentifier":{"name":"meals"}}}},"firestore":{"collectionIdentifier":{"name":"meals"}}}}"#.to_string());
        files.insert(format!("{dir}/node/id-Container_m.yaml"), r#"{"key":"Container_m","type":"Container","parameterValues":{"parameterPasses":{"k1":{"paramIdentifier":{"name":"mealRef","key":"k1"},"variable":{"source":"FIRESTORE_REQUEST","baseVariable":{"firestore":{}},"nodeKeyRef":{"key":"GridView_g"}}},"k2":{"paramIdentifier":{"name":"meal","key":"k2"},"variable":{"source":"FIRESTORE_REQUEST","baseVariable":{"firestore":{}},"nodeKeyRef":{"key":"GridView_g"}}}}}}"#.to_string());
        files.insert("component/id-Container_card.yaml".into(), r#"{"params":{"k1":{"identifier":{"name":"mealRef","key":"k1"},"dataType":{"scalarType":"DocumentReference"}},"k2":{"identifier":{"name":"meal","key":"k2"},"dataType":{"scalarType":"Document"}}}}"#.to_string());
        files.insert(format!("{dir}/node/id-Container_m/trigger_actions/id-0.yaml"), r#"{"x":{"source":"FIRESTORE_REQUEST","operations":[{"accessDocumentField":{"fieldIdentifier":{"name":"meal_name"}}}],"nodeKeyRef":{"key":"GridView_g"}}}"#.to_string());
        files.insert(format!("{dir}/node/id-Column_c.yaml"), r#"{"key":"Column_c","type":"Column"}"#.to_string());
        assert_eq!(rewrite(&mut files), 1);
        let grid: Value = serde_json::from_str(&files[&format!("{dir}/node/id-GridView_g.yaml")]).unwrap();
        assert_eq!(grid.pointer("/generatorVariable/identifier/name").and_then(Value::as_str), Some("gridViewMealsRecord"));
        let card: Value = serde_json::from_str(&files[&format!("{dir}/node/id-Container_m.yaml")]).unwrap();
        let pass = card.pointer("/parameterValues/parameterPasses/k1/variable").unwrap();
        assert_eq!(pass["source"], "GENERATOR_VARIABLE");
        assert_eq!(pass.pointer("/operations/0/accessDataStructField/fieldIdentifier/name").and_then(Value::as_str), Some("reference"));
        assert_eq!(card.pointer("/parameterValues/parameterPasses/k2/variable/operations").and_then(Value::as_array).map(Vec::len), Some(0));
        let action: Value = serde_json::from_str(&files[&format!("{dir}/node/id-Container_m/trigger_actions/id-0.yaml")]).unwrap();
        assert_eq!(action.pointer("/x/operations/0/accessDataStructField/fieldIdentifier/name").and_then(Value::as_str), Some("meal_name"));
        assert!(!files[&format!("{dir}/node/id-Column_c.yaml")].contains("generatorVariable"));
        assert_eq!(rewrite(&mut files), 0);
    }

    #[test]
    fn the_nodes_of_a_slot_inside_the_item_read_the_item() {
        let mut files = BTreeMap::new();
        let dir = "page/id-Scaffold_d/page-widget-tree-outline";
        files.insert(format!("{dir}.yaml"), r#"{"node":{"key":"Scaffold_d","body":{"key":"ListView_l","children":[{"key":"Container_i","children":[{"key":"Expandable_e","header":{"key":"Text_h"},"expanded":{"key":"PlaceholderWidget_p","children":[{"key":"CheckboxListTile_c"}]}}]}]}}}"#.to_string());
        files.insert(format!("{dir}/node/id-ListView_l.yaml"), r#"{"key":"ListView_l","type":"ListView","databaseRequest":{"returnParameter":{"dataType":{"listType":{"scalarType":"Document"},"subType":{"collectionIdentifier":{"name":"servicoPacotes"}}}},"firestore":{"collectionIdentifier":{"name":"servicoPacotes"}}}}"#.to_string());
        let read = r#"{"source":"FIRESTORE_REQUEST","baseVariable":{"firestore":{}},"nodeKeyRef":{"key":"ListView_l"},"operations":[{"accessDocumentField":{"fieldIdentifier":{"name":"nomePacote"}}}]}"#;
        files.insert(format!("{dir}/node/id-CheckboxListTile_c.yaml"), format!(r#"{{"key":"CheckboxListTile_c","type":"CheckboxListTile","props":{{"checkboxListTile":{{"title":{{"textValue":{{"variable":{read}}}}}}}}}}}"#));
        files.insert(format!("{dir}/node/id-Text_h.yaml"), format!(r#"{{"key":"Text_h","type":"Text","props":{{"text":{{"textValue":{{"variable":{read}}}}}}}}}"#));
        assert_eq!(rewrite(&mut files), 1);
        for node in ["CheckboxListTile_c", "Text_h"] {
            let v: Value = serde_json::from_str(&files[&format!("{dir}/node/id-{node}.yaml")]).unwrap();
            let var = v.pointer(if node == "Text_h" { "/props/text/textValue/variable" } else { "/props/checkboxListTile/title/textValue/variable" }).unwrap();
            assert_eq!((var["source"].as_str(), var.pointer("/operations/0/accessDataStructField/fieldIdentifier/name").and_then(Value::as_str)), (Some("GENERATOR_VARIABLE"), Some("nomePacote")), "{node}");
        }
    }
}
