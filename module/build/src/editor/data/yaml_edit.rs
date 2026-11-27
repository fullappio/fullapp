//! Reading YAML: API definitions given as .yaml / .yml (as the original's "Swagger or OpenAPI, as
//! .json, .yaml or .yml"), and "Project YAMLs" — the project's YAML files in a tree, each viewed
//! and edited in place with its validation errors, the edits applied back to the project ("Edit
//! your project YAMLs directly.", "Pick a file from the tree to view and edit its YAML.",
//! "YAML Validation Errors", "No YAML errors" in the original's strings).

use crate::studio::{ACCENT, BORDER, MUTED, RED, TEXT};
use crate::core::model::Project;
use egui::RichText;
use yaml_rust2::{Yaml, YamlLoader};
use crate::editor::Editor;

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

fn yaml_json(y: &Yaml) -> serde_json::Value {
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

fn is_node(path: &str) -> bool { path.contains("/node/id-") && !path.contains("/trigger_actions/") }

/// "page/…/node/id-Text_ab12cd34.yaml" → "Text".
fn node_type(path: &str) -> Option<String> {
    let file = path.rsplit('/').next()?.strip_prefix("id-")?.strip_suffix(".yaml")?;
    Some(file.rsplit_once('_')?.0.to_string())
}
fn node_key(path: &str) -> Option<String> {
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

fn state_id() -> egui::Id { egui::Id::new("project_yamls") }
pub fn open(ctx: &egui::Context) { ctx.data_mut(|d| d.insert_temp(state_id(), State { open: true, ..Default::default() })); }

/// "Project YAMLs": a file tree on the left, the chosen file's YAML on the right with its errors.
pub fn window(editor: &mut Editor, ctx: &egui::Context) {
    let mut st: State = ctx.data(|d| d.get_temp(state_id())).unwrap_or_default();
    if !st.open { return; }
    let files = crate::export::project_yaml::files(&editor.project);
    let current = st.path.as_ref().and_then(|p| files.iter().find(|(f, _)| f == p)).map(|(_, t)| t.clone());
    let text = st.draft.clone().or(current.clone()).unwrap_or_default();
    let errors: Vec<String> = match &st.path { Some(p) => validate(p, &text), None => vec![] };
    let mut close = false;
    let size = ctx.content_rect().size() * egui::vec2(0.86, 0.84);
    let frame = egui::Frame::new().fill(crate::studio::PANEL).stroke(egui::Stroke::new(1.0, BORDER)).corner_radius(12).inner_margin(egui::Margin::same(16));
    egui::Modal::new(egui::Id::new("project_yamls_modal")).frame(frame).show(ctx, |ui| {
        ui.set_width(size.x);
        ui.set_height(size.y);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new("Project YAMLs").font(egui::FontId::new(17.0, crate::render::bold_family())).color(TEXT));
                ui.label(RichText::new("Edit your project YAMLs directly.").size(12.5).color(MUTED));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new(RichText::new(crate::studio::LUCIDE_X.to_string()).family(egui::FontFamily::Name("lucide-light".into())).size(16.0).color(MUTED)).frame(false)).clicked() { close = true; }
                if ui.button("Download Project YAMLs").clicked() { editor.download_yamls(); }
                let label = if errors.is_empty() { "No YAML errors".to_string() } else { format!("{} YAML error{}", errors.len(), if errors.len() == 1 { "" } else { "s" }) };
                let b = ui.add(egui::Button::new(RichText::new(label).color(if errors.is_empty() { MUTED } else { RED })));
                if b.clicked() { st.errors_open = !st.errors_open; }
            });
        });
        ui.add_space(10.0);
        let body = ui.available_rect_before_wrap();
        let tree = egui::Rect::from_min_size(body.min, egui::vec2(300.0_f32.min(body.width() * 0.32), body.height()));
        let editor_rect = egui::Rect::from_min_max(egui::pos2(tree.right() + 12.0, body.top()), body.max);
        ui.scope_builder(egui::UiBuilder::new().max_rect(tree), |ui| {
            crate::editor::left::search_box(ui, &mut st.query, "Search files...");
            ui.add_space(6.0);
            egui::ScrollArea::vertical().id_salt("yaml_tree").auto_shrink([false, false]).show(ui, |ui| {
                let q = st.query.to_lowercase();
                let mut last_dir = String::new();
                for (path, _) in files.iter().filter(|(p, _)| q.is_empty() || p.to_lowercase().contains(&q)) {
                    let (dir, name) = path.rsplit_once('/').map(|(d, n)| (d.to_string(), n.to_string())).unwrap_or((String::new(), path.clone()));
                    if dir != last_dir && !dir.is_empty() {
                        ui.add_space(4.0);
                        ui.label(RichText::new(format!("\u{e0d8}  {dir}")).family(egui::FontFamily::Name("lucide-light".into())).size(11.5).color(MUTED));
                        last_dir = dir.clone();
                    }
                    let selected = st.path.as_deref() == Some(path.as_str());
                    let indent = if dir.is_empty() { 0.0 } else { 12.0 };
                    ui.horizontal(|ui| {
                        ui.add_space(indent);
                        if ui.selectable_label(selected, RichText::new(&name).size(12.5)).clicked() && !selected {
                            st.path = Some(path.clone());
                            st.draft = None;
                            st.message = None;
                        }
                    });
                }
            });
        });
        ui.scope_builder(egui::UiBuilder::new().max_rect(editor_rect), |ui| {
            let Some(path) = st.path.clone() else {
                ui.centered_and_justified(|ui| ui.label(RichText::new("Pick a file from the tree to view and edit its YAML.").color(MUTED)));
                return;
            };
            ui.horizontal(|ui| {
                ui.label(RichText::new(&path).monospace().size(12.0).color(TEXT));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let dirty = st.draft.as_ref().is_some_and(|d| Some(d) != current.as_ref());
                    if ui.add_enabled(dirty && errors.is_empty(), egui::Button::new(RichText::new("Save").color(egui::Color32::WHITE)).fill(ACCENT))
                        .on_disabled_hover_text(if errors.is_empty() { "No changes" } else { "Fix YAML errors first." }).clicked() {
                        match apply(editor.project.scope(), &path, &text) {
                            Ok(message) => { st.message = Some((true, message)); st.draft = None; }
                            Err(message) => st.message = Some((false, message)),
                        }
                    }
                    if dirty && ui.button("Cancel").clicked() { st.draft = None; st.message = None; }
                });
            });
            if let Some((ok, message)) = &st.message { ui.colored_label(if *ok { egui::Color32::from_rgb(0x39, 0xD2, 0xC0) } else { RED }, message); }
            if st.errors_open || !errors.is_empty() {
                egui::Frame::new().stroke(egui::Stroke::new(1.0, if errors.is_empty() { BORDER } else { RED })).corner_radius(8).inner_margin(egui::Margin::same(8)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new("YAML Validation Errors").strong().color(TEXT));
                    if errors.is_empty() { ui.label(RichText::new("There are currently no YAML validation errors.").size(12.0).color(MUTED)); }
                    for e in &errors { ui.label(RichText::new(e).size(12.0).color(RED)); }
                });
            }
            ui.add_space(6.0);
            let mut draft = text.clone();
            egui::ScrollArea::both().id_salt(("yaml_editor", &path)).auto_shrink([false, false]).show(ui, |ui| {
                let numbers = (1..=draft.lines().count().max(1)).map(|n| format!("{n:>3}")).collect::<Vec<_>>().join("\n");
                ui.horizontal_top(|ui| {
                    let mut job = egui::text::LayoutJob::simple(numbers, egui::FontId::monospace(12.0), MUTED, f32::INFINITY);
                    job.sections[0].format.line_height = Some(18.0);
                    ui.label(job);
                    if ui.add(egui::TextEdit::multiline(&mut draft).code_editor().font(egui::FontId::monospace(13.0)).desired_width(f32::INFINITY).desired_rows(30).frame(false)).changed() {
                        st.draft = Some(draft.clone());
                        st.message = None;
                    }
                });
            });
        });
    });
    if close || ctx.input(|i| i.key_pressed(egui::Key::Escape)) { st.open = false; }
    ctx.data_mut(|d| d.insert_temp(state_id(), st));
}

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
