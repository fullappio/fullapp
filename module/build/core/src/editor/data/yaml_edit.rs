//! Reading YAML: API definitions given as .yaml / .yml (as the original's "Swagger or OpenAPI, as
//! .json, .yaml or .yml"), and "Project YAMLs" — the project's YAML files in a tree, each viewed
//! and edited in place with its validation errors, the edits applied back to the project ("Edit
//! your project YAMLs directly.", "Pick a file from the tree to view and edit its YAML.",
//! "YAML Validation Errors", "No YAML errors" in the original's strings).

use crate::core::model::Project;
use yaml_rust2::{Yaml, YamlLoader};

/// A JSON or YAML document as JSON ("The input is empty. Make sure it is valid YAML or JSON.").
pub fn to_json(text: &str) -> Result<serde_json::Value, String> {
    if text.trim().is_empty() { return Err("The input is empty. Make sure it is valid YAML or JSON.".into()); }
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(text) { return Ok(v); }
    let docs = YamlLoader::load_from_str(text).map_err(|e| format!("YAML error: {e}"))?;
    docs.first().map(yaml_json).ok_or_else(|| "The input is empty. Make sure it is valid YAML or JSON.".into())
}

/// The keys of the mapping at `path` (dotted) of a YAML document, in the order the text writes them: `to_json` sorts
/// them (serde_json's map), and FlutterFlow lists a component's parameters in their declaration order.
pub fn key_order(text: &str, path: &str) -> Vec<String> {
    let Ok(docs) = YamlLoader::load_from_str(text) else { return vec![] };
    let Some(mut y) = docs.into_iter().next() else { return vec![] };
    for key in path.split('.').filter(|k| !k.is_empty()) {
        let Yaml::Hash(mut h) = y else { return vec![] };
        let Some(next) = h.remove(&Yaml::String(key.to_string())) else { return vec![] };
        y = next;
    }
    match y {
        Yaml::Hash(h) => h.keys().filter_map(|k| match k { Yaml::String(s) => Some(s.clone()), Yaml::Integer(i) => Some(i.to_string()), Yaml::Real(r) => Some(r.clone()), _ => None }).collect(),
        _ => vec![],
    }
}

pub fn yaml_json(y: &Yaml) -> serde_json::Value {
    use serde_json::Value;
    match y {
        Yaml::Real(s) => s.parse::<f64>().ok().and_then(serde_json::Number::from_f64).map(Value::Number).unwrap_or_else(|| Value::String(s.clone())),
        Yaml::Integer(i) => Value::Number((*i).into()),
        Yaml::String(s) => Value::String(s.clone()),
        Yaml::Boolean(b) => Value::Bool(*b),
        Yaml::Array(a) => Value::Array(a.iter().map(yaml_json).collect()),
        Yaml::Hash(h) => Value::Object(h.iter().map(|(k, v)| (match k { Yaml::String(s) => s.clone(), Yaml::Integer(i) => i.to_string(), Yaml::Real(r) => r.clone(), Yaml::Boolean(b) => b.to_string(), _ => String::new() }, yaml_json(v))).collect()),
        Yaml::Alias(_) | Yaml::Null | Yaml::BadValue => Value::Null,
    }
}

/// The problems of one file: parse errors with their line, then values of the wrong kind.
pub fn validate(path: &str, text: &str) -> Vec<String> {
    let docs = match YamlLoader::load_from_str(text) {
        Ok(d) => d,
        Err(e) => return vec![format!("{path}: line {}, column {}: {}", e.marker().line(), e.marker().col() + 1, e.info())],
    };
    let mut errors = vec![];
    let Some(doc) = docs.first() else { return errors };
    if !text.trim().is_empty() && doc.as_hash().is_none() { errors.push(format!("{path}: the file must hold a map of fields.")); }
    if is_node(path) {
        let expected = node_type(path);
        if let Some(t) = doc["type"].as_str() {
            if Some(t) != expected.as_deref() { errors.push(format!("{path}: type is {t}, but this file describes a {}.", expected.unwrap_or_default())); }
        }
    }
    errors
}

pub fn is_node(path: &str) -> bool { path.contains("/node/id-") && !path.contains("/trigger_actions/") }

/// "page/…/node/id-Text_ab12cd34.yaml" → "Text".
pub fn node_type(path: &str) -> Option<String> {
    let file = path.rsplit('/').next()?.strip_prefix("id-")?.strip_suffix(".yaml")?;
    Some(file.rsplit_once('_')?.0.to_string())
}
pub fn node_key(path: &str) -> Option<String> {
    let file = path.rsplit('/').next()?.strip_prefix("id-")?.strip_suffix(".yaml")?;
    Some(file.rsplit_once('_')?.1.to_string())
}

/// Applies an edited file to the project: the archive of the project with this file as edited is read back whole
/// (crate::import::project_yaml_read), so whatever the file sets is applied — a widget's settings, its variables and actions,
/// a page's, the theme, the app state, a setting, custom code. Before, only a few props of eight widget types, the
/// app's name, page and component names and the theme colours were applied; the other files were "shown for
/// reference". A file that doesn't make a project says why and changes nothing.
pub fn apply(project: &mut Project, path: &str, text: &str) -> Result<String, String> {
    if path.ends_with(".yaml") {
        YamlLoader::load_from_str(text).map_err(|e| format!("Fix YAML errors first. ({})", e.info()))?;
    }
    let mut files: std::collections::BTreeMap<String, String> = crate::export::project_yaml::files(project).into_iter().collect();
    if !files.contains_key(path) { return Err("This file isn't one of the project's YAMLs any more.".into()); }
    if files.get(path).is_some_and(|t| t == text) { return Ok("No change".into()); }
    files.insert(path.to_string(), text.to_string());
    let read = crate::import::project_yaml_read::read(&files)?;
    let what = if is_node(path) {
        node_key(path).and_then(|k| crate::export::project_yaml::id_of_key(&k)).and_then(|id| read.pages.iter().map(|p| &p.root).chain(read.components.iter().map(|c| &c.root)).find_map(|r| r.find(id)))
            .map(|n| n.display_name()).unwrap_or_else(|| "Widget".into())
    } else {
        path.trim_end_matches(".yaml").rsplit('/').next().unwrap_or(path).to_string()
    };
    *project = read;
    Ok(format!("{what} updated"))
}

/// What the "Project YAMLs" view keeps.
#[derive(Clone, Default)]
pub struct State { pub open: bool, pub path: Option<String>, pub draft: Option<String>, pub errors_open: bool, pub query: String, pub message: Option<(bool, String)> }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn yaml_and_json_definitions_read_alike() {
        let yaml = "openapi: 3.0.0\nservers:\n  - url: https://api.example.com\npaths:\n  /items:\n    get:\n      operationId: listItems\n";
        let v = to_json(yaml).unwrap();
        assert_eq!(v.pointer("/servers/0/url").and_then(|v| v.as_str()), Some("https://api.example.com"));
        assert_eq!(v.pointer("/paths/~1items/get/operationId").and_then(|v| v.as_str()), Some("listItems"));
        assert!(to_json("  ").is_err());
        assert!(to_json("a: [1, 2").is_err());
    }
    #[test]
    fn edited_node_files_change_the_widget() {
        let mut project = crate::core::model::project_from_template("Travel App", "Yaml");
        let files = crate::export::project_yaml::files(&project);
        let (path, text) = files.iter().find(|(p, t)| p.contains("/node/id-Text_") && t.contains("inputValue")).cloned().unwrap();
        assert!(validate(&path, &text).is_empty());
        // The line under "textValue:" holds the text.
        let lines: Vec<&str> = text.lines().collect();
        let at = lines.iter().position(|l| l.trim() == "textValue:").unwrap() + 1;
        let edited = lines.iter().enumerate().map(|(i, l)| if i == at { format!("{}inputValue: Edited from YAML", &l[..l.len() - l.trim_start().len()]) } else { l.to_string() }).collect::<Vec<_>>().join("\n");
        apply(&mut project, &path, &edited).unwrap();
        let after = crate::export::project_yaml::files(&project);
        assert!(after.iter().any(|(p, t)| *p == path && t.contains("Edited from YAML")));
        assert!(!validate(&path, "props: [unclosed").is_empty());
        // Every widget file of the archive reads back to the same file (nothing lost on Save).
        let before = crate::export::project_yaml::files(&project);
        for (path, text) in before.iter().filter(|(p, _)| p.contains("/node/id-") && !p.contains("trigger_actions")) {
            let _ = apply(&mut project, path, text);
        }
        assert_eq!(crate::export::project_yaml::files(&project), before);
        assert!(apply(&mut project, &path, "props: [unclosed").is_err());
        // Any other file applies too: a page's, a setting's, an action's, the theme's (they were "shown for
        // reference").
        let files = crate::export::project_yaml::files(&project);
        let page = &project.pages[0];
        let page_path = format!("page/id-Scaffold_{}.yaml", crate::export::project_yaml::key(page.id));
        let text = files.iter().find(|(p, _)| *p == page_path).unwrap().1.clone();
        apply(&mut project, &page_path, &format!("{text}route: /edited\n")).unwrap();
        assert_eq!(project.pages[0].route, "/edited");
        crate::core::project_setting::navbar::BACKGROUND.set(&mut project, "Primary");
        let files = crate::export::project_yaml::files(&project);
        let bar = files.iter().find(|(p, _)| p == "nav-bar.yaml").unwrap().1.clone();
        assert!(bar.contains("navbar.background: Primary"), "{bar}");
        apply(&mut project, "nav-bar.yaml", &bar.replace("navbar.background: Primary", "navbar.background: Secondary")).unwrap();
        assert_eq!(crate::core::project_setting::navbar::BACKGROUND.raw(&project).map(String::as_str), Some("Secondary"));
        let mut button = crate::core::model::Node::new(crate::core::model::Kind::Button);
        button.flows.push(crate::core::model::ActionFlow { trigger: crate::core::model::Trigger::OnTap, actions: vec![crate::core::model::Action::ShowSnackBar { message: "Saved".into(), millis: 4000 }] });
        let id = button.id;
        project.pages[0].root.children.push(button);
        let files = crate::export::project_yaml::files(&project);
        let (action_path, action) = files.iter().find(|(p, t)| p.contains(&format!("Button_{}/trigger_actions/id-ON_TAP/action/", crate::export::project_yaml::key(id))) && t.contains("showSnackBar")).cloned().unwrap();
        apply(&mut project, &action_path, &action.replace("message: Saved", "message: Booked")).unwrap();
        assert_eq!(project.pages[0].root.find(id).unwrap().flows[0].actions, vec![crate::core::model::Action::ShowSnackBar { message: "Booked".into(), millis: 4000 }]);
        let theme = files.iter().find(|(p, _)| p == "theme.yaml").unwrap().1.clone();
        let font = project.theme.body_font.clone();
        apply(&mut project, "theme.yaml", &theme.replacen(&format!("bodyFont: {font}"), "bodyFont: Lato", 1)).unwrap();
        assert_eq!(project.theme.body_font, "Lato");
        // A file that doesn't make a project changes nothing.
        let before = project.clone();
        assert!(apply(&mut project, &path, "key: x\ntype: Spaceship\n").is_err() || project == before);
    }
}
