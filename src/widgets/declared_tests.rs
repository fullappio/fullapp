use super::*;
use crate::model::Project;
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
        PropType::Choice(_) | PropType::Object => return None,
    })
}

fn same(a: &Value, b: &Value) -> bool {
    a == b || a.as_f64().is_some_and(|x| b.as_f64() == Some(x))
}

fn ff_type(kind: Kind) -> &'static str {
    crate::ff_import::kinds().into_iter().find(|(_, k)| *k == kind).map(|(name, _)| name).unwrap_or(kind.label())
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
    let (project, _) = crate::ff_import::project_from(&files).ok()?;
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
    let (root, _) = crate::dsl::widget_from_dart(code, &project, page.id, &page.root, id, false)
        .map_err(|e| e.iter().map(|e| e.message.clone()).collect::<Vec<_>>().join("; "))?;
    let mut found = None;
    root.walk(&mut |n| if n.kind == kind && found.is_none() { found = Some(n.clone()) });
    found.ok_or_else(|| format!("no {kind:?} read"))
}

fn exported(node: &Node) -> String {
    let mut project = Project::blank("Declared");
    project.pages[0].root.children.push(node.clone());
    crate::codegen::widgets_page_file(&project, &project.pages[0]).text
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
            let Some(arguments) = prop.dart else { continue };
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
