use super::*;
use crate::core::model::Project;
use super::field::Field;
use std::collections::BTreeMap;

struct Sample {
    ff: Value,
    dart: String,
    agent: Value,
}

fn sample(prop: &PropSpec, now: &Value) -> Option<Sample> {
    if prop.ff.is_some_and(|p| p.ends_with("iconDataValue.inputValue")) || (prop.ty == PropType::Text && prop.dart.is_some_and(|d| d.ends_with("Icon"))) {
        return Some(Sample { ff: json!({ "name": "home_work" }), dart: "Icon(Icons.home_work)".into(), agent: json!("home_work") });
    }
    Some(match prop.ty {
        PropType::Text => Sample { ff: json!({ "inputValue": "Zq7" }), dart: "'Zq7'".into(), agent: json!("Zq7") },
        PropType::Number => Sample { ff: json!({ "inputValue": 13 }), dart: "13.0".into(), agent: json!(13.0) },
        PropType::Integer => Sample { ff: json!({ "inputValue": 3 }), dart: "3".into(), agent: json!(3) },
        PropType::Bool => {
            let b = !now.as_bool().unwrap_or(false);
            Sample { ff: json!({ "inputValue": b }), dart: b.to_string(), agent: json!(b) }
        }
        PropType::Color => Sample { ff: json!({ "inputValue": { "value": "4279383126" } }), dart: "Color(0xFF123456)".into(), agent: json!("#123456") },
        PropType::Choice(choices) => {
            let c = choices.iter().find(|c| json!(c) != *now).or(choices.first())?;
            Sample { ff: json!(flutterflow_enum(c)), dart: String::new(), agent: json!(c) }
        }
        PropType::Object => return None,
    })
}

fn flutterflow_enum(choice: &str) -> String {
    if !choice.chars().any(|c| c.is_ascii_alphanumeric()) { return choice.to_string(); }
    let mut out = String::new();
    for (i, c) in choice.chars().enumerate() {
        if c.is_ascii_uppercase() && i > 0 { out.push('_'); }
        out.extend(c.to_uppercase());
    }
    out
}

fn wrapped(path: &str, raw: Value) -> Value {
    let last = path.rsplit('.').next().unwrap_or(path);
    if last != "inputValue" && last.ends_with("Value") { json!({ "inputValue": raw }) } else { raw }
}

fn field_sample(f: &Field) -> (Value, String) {
    match f.ty {
        crate::core::model::VarType::Boolean => {
            let b = f.default != "true";
            (json!(b), b.to_string())
        }
        crate::core::model::VarType::Integer => (json!(3), "3".into()),
        crate::core::model::VarType::Double => (json!(13), crate::export::codegen::dart_f32(13.0)),
        _ => (json!("Zq7"), "Zq7".into()),
    }
}

fn at_path<'a>(v: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('.').try_fold(v, |at, key| at.get(key))
}

fn same(a: &Value, b: &Value) -> bool {
    a == b || a.as_f64().is_some_and(|x| b.as_f64() == Some(x))
}

fn ff_type(kind: Kind) -> &'static str {
    crate::import::flutterflow::kinds().into_iter().find(|(_, k)| *k == kind).map(|(name, _)| name).unwrap_or(kind.label())
}

fn imported(kind: Kind, path: &str, value: Value) -> Option<Node> {
    let mut props = json!({});
    let mut at = &mut props;
    for key in path.split('.') {
        at = at.as_object_mut()?.entry(key.to_string()).or_insert_with(|| json!({}));
    }
    *at = value;
    let ty = ff_type(kind);
    let mut files = BTreeMap::new();
    files.insert("app-details.yaml".to_string(), "name: Sample\n".to_string());
    files.insert("page/id-Scaffold_p1.yaml".to_string(), "name: Home\n".to_string());
    files.insert("page/id-Scaffold_p1/page-widget-tree-outline.yaml".to_string(), format!("node:\n  key: Scaffold_p1\n  body:\n    key: {ty}_w1\n"));
    let dir = "page/id-Scaffold_p1/page-widget-tree-outline/node";
    files.insert(format!("{dir}/id-Scaffold_p1.yaml"), "key: Scaffold_p1\ntype: Scaffold\n".to_string());
    files.insert(format!("{dir}/id-{ty}_w1.yaml"), json!({ "key": format!("{ty}_w1"), "type": ty, "props": props }).to_string());
    let (project, _) = crate::import::flutterflow::project_from(&files).ok()?;
    let mut found = None;
    project.pages[0].root.walk(&mut |n| if n.kind == kind && found.is_none() { found = Some(n.clone()) });
    found
}

fn flutter_call(kind: Kind, argument: &str, value: &str) -> String {
    let parts: Vec<&str> = argument.split('.').collect();
    let mut inner = value.to_string();
    for (i, name) in parts.iter().enumerate().rev().skip(1) {
        let class = match *name { "decoration" => "InputDecoration", other => other };
        inner = format!("{class}({}: {inner})", parts[i + 1]);
    }
    format!("{}({}: {inner})", kind.label(), parts[0])
}

fn read_back(kind: Kind, code: &str) -> Result<Node, String> {
    let mut project = Project::blank("Declared");
    let fresh = template(kind);
    let id = fresh.id;
    project.pages[0].root.children.push(fresh);
    let page = project.pages[0].clone();
    let (root, _) = crate::ai::dsl::widget_from_dart(code, &project, page.id, &page.root, id, false)
        .map_err(|e| e.iter().map(|e| e.message.clone()).collect::<Vec<_>>().join("; "))?;
    let mut found = None;
    root.walk(&mut |n| if n.kind == kind && found.is_none() { found = Some(n.clone()) });
    found.ok_or_else(|| format!("no {kind:?} read"))
}

fn exported(node: &Node) -> String {
    let mut project = Project::blank("Declared");
    project.pages[0].root.children.push(node.clone());
    crate::export::codegen::widgets_page_file(&project, &project.pages[0]).text
}

#[test]
fn every_declared_setting_goes_from_flutterflow_to_dart_and_back() {
    let mut problems = vec![];
    let mut checked = 0;
    for spec in ALL {
        for prop in spec.props.iter().filter(|p| p.ff.is_some() || p.dart.is_some()) {
            let now = (prop.get)(&template(spec.kind).props);
            let Some(s) = sample(prop, &now) else {
                problems.push(format!("{:?}.{}: no sample of its type", spec.kind, prop.name));
                continue;
            };
            checked += 1;
            let mut node = template(spec.kind);
            if let Some(path) = prop.ff {
                match imported(spec.kind, path, s.ff.clone()) {
                    None => problems.push(format!("{:?}.{}: {path} imports no widget", spec.kind, prop.name)),
                    Some(n) => {
                        let read = (prop.get)(&n.props);
                        if !same(&read, &s.agent) { problems.push(format!("{:?}.{}: {path} = {} imports as {read}", spec.kind, prop.name, s.ff)); }
                        node = n;
                    }
                }
            } else if let Err(e) = (prop.set)(&mut node.props, s.agent.clone()) {
                problems.push(format!("{:?}.{}: refuses {}: {e}", spec.kind, prop.name, s.agent));
            }
            let Some(arguments) = prop.dart.filter(|_| !s.dart.is_empty()) else { continue };
            let code = exported(&node);
            let lasts: Vec<&str> = arguments.split('|').map(|a| a.rsplit('.').next().unwrap_or(a)).collect();
            if !lasts.iter().any(|last| code.contains(&format!("{last}:"))) {
                problems.push(format!("{:?}.{}: its code has none of {}", spec.kind, prop.name, lasts.join(", ")));
            }
            for argument in arguments.split('|') {
                let code = flutter_call(spec.kind, argument, &s.dart);
                match read_back(spec.kind, &code) {
                    Err(e) => problems.push(format!("{:?}.{}: {code} isn't read: {e}", spec.kind, prop.name)),
                    Ok(n) => {
                        let read = (prop.get)(&n.props);
                        if !same(&read, &s.agent) { problems.push(format!("{:?}.{}: {code} reads as {read}", spec.kind, prop.name)); }
                    }
                }
            }
        }
    }
    assert!(checked > 0);
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn every_declared_field_is_imported_from_flutterflow() {
    let mut problems = vec![];
    let mut checked = 0;
    for spec in ALL {
        for f in spec.advanced.iter().filter(|f| f.ff.is_some()) {
            let path = f.ff.unwrap_or_default();
            let (raw, stored) = field_sample(f);
            checked += 1;
            match imported(spec.kind, path, wrapped(path, raw.clone())) {
                None => problems.push(format!("{:?}.{}: {path} imports no widget", spec.kind, f.key)),
                Some(n) => {
                    let got = n.props.spec.get(f.key).cloned();
                    if got.as_deref() != Some(stored.as_str()) { problems.push(format!("{:?}.{}: {path} = {raw} imports as {got:?}", spec.kind, f.key)); }
                }
            }
        }
    }
    assert!(checked > 0);
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn every_declared_setting_goes_to_the_yaml_and_back() {
    let mut problems = vec![];
    let mut checked = 0;
    for spec in ALL {
        for prop in spec.props.iter().filter(|p| p.ff.is_some()) {
            let path = prop.ff.unwrap_or_default();
            let mut node = template(spec.kind);
            let now = (prop.get)(&node.props);
            let Some(s) = sample(prop, &now) else { continue };
            if (prop.set)(&mut node.props, s.agent.clone()).is_err() { continue; }
            let written = crate::export::project_yaml::declared_props(&node);
            let Some(value) = at_path(&written, path) else { continue };
            checked += 1;
            match imported(spec.kind, path, value.clone()) {
                None => problems.push(format!("{:?}.{}: {path} = {value} imports no widget", spec.kind, prop.name)),
                Some(n) => {
                    let read = (prop.get)(&n.props);
                    if !same(&read, &s.agent) { problems.push(format!("{:?}.{}: written {value} at {path}, read back {read}", spec.kind, prop.name)); }
                }
            }
        }
        for f in spec.advanced.iter().filter(|f| f.ff.is_some()) {
            let path = f.ff.unwrap_or_default();
            let mut node = template(spec.kind);
            let (_, stored) = field_sample(f);
            node.props.spec.insert(f.key.to_string(), stored.clone());
            let written = crate::export::project_yaml::declared_props(&node);
            let Some(value) = at_path(&written, path) else { continue };
            checked += 1;
            let back = imported(spec.kind, path, value.clone()).and_then(|n| n.props.spec.get(f.key).cloned());
            if back.as_deref() != Some(stored.as_str()) { problems.push(format!("{:?}.{}: written {value} at {path}, read back {back:?}", spec.kind, f.key)); }
        }
    }
    assert!(checked > 0);
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn declared_fields_have_keys_of_their_own() {
    let mut problems = vec![];
    for spec in ALL {
        let rows: Vec<&str> = spec.rows.iter().map(|r| r.key).collect();
        let props: Vec<&str> = spec.props.iter().flat_map(|p| p.fields.iter()).filter_map(|f| f.strip_prefix("spec.")).collect();
        for (i, f) in spec.advanced.iter().enumerate() {
            if rows.contains(&f.key) || props.contains(&f.key) { problems.push(format!("{:?}.{}: also a spec row or a prop's", spec.kind, f.key)); }
            if spec.advanced[..i].iter().any(|g| g.key == f.key) { problems.push(format!("{:?}.{}: declared twice", spec.kind, f.key)); }
            if !f.options.is_empty() && !f.values().any(|v| v == f.default) && !f.default.is_empty() { problems.push(format!("{:?}.{}: its default isn't one of its options", spec.kind, f.key)); }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn the_dart_view_of_a_new_widget_comes_from_its_declaration() {
    let stored = serde_json::to_value(crate::core::model::WidgetProps::default()).unwrap_or_default();
    let mut problems = vec![];
    for spec in ALL.iter().filter(|s| !s.dart_new.is_empty()) {
        for (name, value) in spec.dart_new {
            let known = spec.props.iter().any(|p| p.name == *name) || stored.get(*name).is_some();
            if !known { problems.push(format!("{:?}: {name} is neither a prop nor a stored field", spec.kind)); }
            if serde_json::from_str::<Value>(value).is_err() { problems.push(format!("{:?}: {name} = {value} isn't JSON", spec.kind)); }
        }
        let (dart, fresh) = (crate::widget::dart_template(spec.kind), template(spec.kind));
        if serde_json::to_value(&dart.props).ok() == serde_json::to_value(&fresh.props).ok() { problems.push(format!("{:?}: its Dart view is a new widget's", spec.kind)); }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

fn saved_fields(v: &Value, out: &mut Vec<(u64, String, String, bool)>) {
    match v {
        Value::Object(o) => {
            if let (Some(id), Some(Value::Object(fields))) = (o.get("id").and_then(Value::as_u64), o.get("inspector").and_then(|i| i.get("widget_fields"))) {
                for (key, input) in fields {
                    let value = input.get("value").and_then(Value::as_str).unwrap_or_default().to_string();
                    out.push((id, key.clone(), value, input.get("variable").is_some_and(|x| !x.is_null())));
                }
            }
            o.values().for_each(|x| saved_fields(x, out));
        }
        Value::Array(a) => a.iter().for_each(|x| saved_fields(x, out)),
        _ => {}
    }
}

#[test]
fn golden_projects_keep_their_fields_through_format_9() {
    let mut problems = vec![];
    let mut checked = 0;
    for f in std::fs::read_dir(crate::repo::root().join("golden/projects")).unwrap().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "json")) {
        let text = std::fs::read_to_string(f.path()).unwrap();
        let name = f.path().display().to_string();
        let mut entries = vec![];
        saved_fields(&serde_json::from_str(&text).unwrap(), &mut entries);
        let project = crate::core::model::project_from_json(&text).unwrap_or_else(|e| panic!("{name}: {e}"));
        let mut nodes = std::collections::HashMap::new();
        for (_, root) in project.owned_roots() { root.walk(&mut |n| { nodes.insert(n.id, n.clone()); }); }
        for page in &project.pages { page.walk_all(&mut |n| { nodes.insert(n.id, n.clone()); }); }
        for (id, key, value, bound) in entries {
            checked += 1;
            let Some(n) = nodes.get(&id) else { problems.push(format!("{name}: #{id} not found")); continue };
            if n.props.spec.get(&key) != Some(&value) { problems.push(format!("{name}: {:?} #{id}.{key} = {value:?} reads as {:?}", n.kind, n.props.spec.get(&key))); }
            if bound && !n.props.bindings.contains_key(&key) { problems.push(format!("{name}: {:?} #{id}.{key} lost its variable", n.kind)); }
        }
        let again = crate::core::model::project_from_json(&crate::core::model::project_to_json(&project)).unwrap_or_else(|e| panic!("{name} saved: {e}"));
        if crate::core::model::project_to_value(&again) != crate::core::model::project_to_value(&project) { problems.push(format!("{name}: saved and opened again, it isn't the same")); }
    }
    assert!(checked > 20, "{checked} fields");
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
