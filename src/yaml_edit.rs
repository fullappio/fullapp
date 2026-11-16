//! Reading YAML: API definitions given as .yaml / .yml (as the original's "Swagger or OpenAPI, as
//! .json, .yaml or .yml"), and "Project YAMLs" — the project's YAML files in a tree, each viewed
//! and edited in place with its validation errors, the edits applied back to the project ("Edit
//! your project YAMLs directly.", "Pick a file from the tree to view and edit its YAML.",
//! "YAML Validation Errors", "No YAML errors" in the original's strings).

use crate::app::{FlowApp, ACCENT, BORDER, MUTED, RED, TEXT};
use crate::model::{ColorRef, Kind, Node, Project, SizeMode};
use egui::RichText;
use yaml_rust2::{Yaml, YamlLoader};

/// A JSON or YAML document as JSON ("The input is empty. Make sure it is valid YAML or JSON.").
pub fn to_json(text: &str) -> Result<serde_json::Value, String> {
    if text.trim().is_empty() { return Err("The input is empty. Make sure it is valid YAML or JSON.".into()); }
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(text) { return Ok(v); }
    let docs = YamlLoader::load_from_str(text).map_err(|e| format!("YAML error: {e}"))?;
    docs.first().map(yaml_json).ok_or_else(|| "The input is empty. Make sure it is valid YAML or JSON.".into())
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

fn find_node<'a>(node: &'a mut Node, key: &str) -> Option<&'a mut Node> {
    if crate::project_yaml::key(node.id) == key { return Some(node); }
    node.children.iter_mut().find_map(|c| find_node(c, key))
}

fn number(y: &Yaml) -> Option<f32> {
    match y { Yaml::Real(s) => if s == "Infinity" || s == ".inf" { Some(f32::INFINITY) } else { s.parse().ok() }, Yaml::Integer(i) => Some(*i as f32),
        Yaml::String(s) if s == "Infinity" => Some(f32::INFINITY), Yaml::String(s) => s.parse().ok(), _ => None }
}

/// "PRIMARY_TEXT" → the theme colour "Primary Text"; a value → its ARGB colour.
fn color(project: &Project, y: &Yaml) -> Option<ColorRef> {
    let input = &y["inputValue"];
    if let Some(role) = input["themeColor"].as_str() {
        let name = project.theme.colors.iter().map(|c| c.name.clone()).find(|n| crate::project_yaml::style_name(n) == role)
            .unwrap_or_else(|| role.split('_').map(|w| { let mut c = w.chars(); c.next().map(|f| f.to_string() + &c.as_str().to_lowercase()).unwrap_or_default() }).collect::<Vec<_>>().join(" "));
        return Some(ColorRef::Theme(name));
    }
    let v = input["value"].as_str().map(str::to_string).or_else(|| input["value"].as_i64().map(|i| i.to_string()))?;
    let n: u32 = v.parse().ok()?;
    Some(ColorRef::Custom([(n >> 16) as u8, (n >> 8) as u8, n as u8, (n >> 24) as u8]))
}

fn style(project: &Project, role: &str) -> String {
    project.theme.styles.iter().map(|s| s.name.clone()).find(|n| crate::project_yaml::style_name(n) == role).unwrap_or_default()
}

fn dimensions(p: &mut crate::model::Props, y: &Yaml) {
    if y.is_badvalue() { return; }
    for (side, mode, value) in [("width", &mut p.width_mode, &mut p.width), ("height", &mut p.height_mode, &mut p.height)] {
        match number(&y[side]["pixelsValue"]["inputValue"]) {
            Some(v) if v.is_infinite() => *mode = SizeMode::Fill,
            Some(v) => { *mode = SizeMode::Fixed; *value = v; }
            None => *mode = SizeMode::Auto,
        }
    }
}

fn padding(p: &mut [f32; 4], y: &Yaml) {
    if y.is_badvalue() { *p = [0.0; 4]; return; }
    if let Some(all) = number(&y["allValue"]["inputValue"]) { *p = [all; 4]; return; }
    for (i, name) in ["leftValue", "topValue", "rightValue", "bottomValue"].iter().enumerate() {
        p[i] = number(&y[*name]["inputValue"]).unwrap_or(0.0);
    }
}

fn radius(y: &Yaml) -> f32 { number(&y["allValue"]["inputValue"]).unwrap_or(0.0) }

fn text_input(y: &Yaml) -> Option<String> {
    y["textValue"]["inputValue"].as_str().map(str::to_string)
        .or_else(|| number(&y["textValue"]["inputValue"]).map(|n| n.to_string()))
}

/// Applies one node file to its widget: its name and the props the archive writes (the inverse of
/// project_yaml::props_yaml).
fn apply_node(project: &mut Project, path: &str, doc: &Yaml) -> Result<String, String> {
    let key = node_key(path).ok_or("This file isn't a widget's.")?;
    let snapshot = project.clone();
    let node = project.pages.iter_mut().map(|p| &mut p.root).chain(project.components.iter_mut().map(|c| &mut c.root))
        .find_map(|root| find_node(root, &key)).ok_or("No widget has this key any more.")?;
    if let Some(name) = doc["name"].as_str() { node.name = if name == node.kind.label() { String::new() } else { name.to_string() }; }
    let props = &doc["props"];
    let p = &mut node.props;
    match node.kind {
        Kind::Text => {
            let t = &props["text"];
            if let Some(s) = text_input(t) { p.text = s; }
            if let Some(role) = t["themeStyle"].as_str() { let s = style(&snapshot, role); if !s.is_empty() { p.style = s; } }
            p.color = color(&snapshot, &t["colorValue"]).unwrap_or(ColorRef::None);
            p.font_size = number(&t["fontSizeValue"]["inputValue"]).unwrap_or(0.0);
            p.bold = t["fontWeightValue"]["inputValue"].as_str().is_some_and(|w| w >= "w600");
        }
        Kind::Container => {
            let c = &props["container"];
            let d = &c["boxDecoration"];
            p.radius = radius(&d["borderRadius"]);
            p.fill = color(&snapshot, &d["colorValue"]).unwrap_or(ColorRef::None);
            p.border_color = color(&snapshot, &d["border"]["colorValue"]).unwrap_or(ColorRef::None);
            p.border_width = number(&d["border"]["widthValue"]["inputValue"]).unwrap_or(0.0);
            dimensions(p, &c["dimensions"]);
            if let Some(clip) = c["clipContent"].as_bool() { p.container.clip = clip; }
            padding(&mut p.padding, &props["padding"]);
        }
        Kind::Button => {
            let b = &props["button"];
            if let Some(s) = text_input(&b["text"]) { p.text = s; }
            if let Some(c) = color(&snapshot, &b["text"]["colorValue"]) { p.color = c; }
            p.radius = radius(&b["borderRadius"]);
            dimensions(p, &b["dimensions"]);
            if let Some(c) = color(&snapshot, &b["fillColorValue"]) { p.fill = c; }
            let icon = &b["iconValue"]["inputValue"];
            if let Some(name) = icon["iconDataValue"]["inputValue"]["name"].as_str() { p.icon = name.to_string(); }
            if let Some(size) = number(&icon["sizeValue"]["inputValue"]) { p.icon_size = size; }
        }
        Kind::Image => {
            let i = &props["image"];
            if let Some(path) = i["pathValue"]["inputValue"].as_str() { p.image_path = path.to_string(); }
            if let Some(fit) = i["fit"].as_str() {
                use crate::model::ImageFit::*;
                p.image_fit = match fit { "FF_BOX_FIT_CONTAIN" => Contain, "FF_BOX_FIT_FILL" => Fill, "FF_BOX_FIT_FIT_WIDTH" => FitWidth, "FF_BOX_FIT_FIT_HEIGHT" => FitHeight,
                    "FF_BOX_FIT_NONE" => None, "FF_BOX_FIT_SCALE_DOWN" => ScaleDown, _ => Cover };
            }
            dimensions(p, &i["dimensions"]);
            p.radius = radius(&i["borderRadius"]);
        }
        Kind::Column | Kind::Row => {
            let c = if node.kind == Kind::Row { &props["row"] } else { &props["column"] };
            if let Some(scroll) = c["scrollable"].as_bool() { p.scroll.scrollable = scroll; }
            p.spacing = number(&c["listSpacing"]["spacingValue"]["inputValue"]).unwrap_or(0.0);
            use crate::model::{CrossAxis, MainAxis};
            if let Some(m) = c["mainAxisAlignmentValue"]["inputValue"].as_str() {
                p.main_axis = match m { "main_axis_center" => MainAxis::Center, "main_axis_end" => MainAxis::End, "main_axis_space_between" => MainAxis::SpaceBetween,
                    "main_axis_space_around" => MainAxis::SpaceAround, "main_axis_space_evenly" => MainAxis::SpaceEvenly, _ => MainAxis::Start };
            }
            if let Some(x) = c["crossAxisAlignmentValue"]["inputValue"].as_str() {
                p.cross_axis = match x { "cross_axis_center" => CrossAxis::Center, "cross_axis_end" => CrossAxis::End, "cross_axis_stretch" => CrossAxis::Stretch, _ => CrossAxis::Start };
            }
            padding(&mut p.padding, &props["padding"]);
        }
        Kind::Icon => {
            let i = &props["icon"];
            if let Some(size) = number(&i["sizeValue"]["inputValue"]) { p.icon_size = size; }
            if let Some(c) = color(&snapshot, &i["colorValue"]) { p.color = c; }
            if let Some(name) = i["iconDataValue"]["inputValue"]["name"].as_str() { p.icon = name.to_string(); }
        }
        Kind::TextField => {
            let d = &props["textField"]["inputDecoration"];
            if let Some(b) = d["inputBorderType"].as_str() { p.text_field.border_type = match b { "underline" => "Underline", "none" => "None", _ => "Outline" }.into(); }
            p.label = text_input(&d["labelText"]).unwrap_or_default();
            p.hint = text_input(&d["hintText"]).unwrap_or_default();
            if let Some(filled) = d["filledValue"]["inputValue"].as_bool() { p.text_field.not_filled = !filled; }
        }
        Kind::ListView => {
            p.spacing = number(&props["listView"]["listSpacing"]["spacingValue"]["inputValue"]).unwrap_or(0.0);
        }
        Kind::ChoiceChips => {
            if let Some(options) = props["choiceChips"]["options"].as_vec() {
                p.options = options.iter().filter_map(|o| text_input(&o["label"])).collect();
            }
        }
        Kind::Tab => { if let Some(s) = text_input(&props["tab"]["text"]) { p.text = s; } }
        _ => {}
    }
    match props["expanded"]["expandedType"].as_str() {
        Some(t) => { if p.flex == 0 { p.flex = 1; } p.flexible = t == "FLEXIBLE"; }
        None => {}
    }
    Ok(format!("{} updated", node.display_name()))
}

/// Applies an edited file to the project; what can't be applied says so.
pub fn apply(project: &mut Project, path: &str, text: &str) -> Result<String, String> {
    let docs = YamlLoader::load_from_str(text).map_err(|e| format!("Fix YAML errors first. ({})", e.info()))?;
    let doc = docs.first().cloned().unwrap_or(Yaml::Null);
    if is_node(path) { return apply_node(project, path, &doc); }
    if path == "app-details.yaml" {
        if let Some(name) = doc["name"].as_str() { project.name = name.to_string(); }
        return Ok("App details updated".into());
    }
    if let Some(rest) = path.strip_prefix("page/id-Scaffold_").and_then(|r| r.strip_suffix(".yaml")) {
        let page = project.pages.iter_mut().find(|p| crate::project_yaml::key(p.id) == rest).ok_or("No page has this key any more.")?;
        if let Some(name) = doc["name"].as_str() { page.name = name.to_string(); }
        return Ok(format!("{} updated", page.name));
    }
    if let Some(rest) = path.strip_prefix("component/id-Container_").and_then(|r| r.strip_suffix(".yaml")) {
        let c = project.components.iter_mut().find(|c| crate::project_yaml::key(c.id) == rest).ok_or("No component has this key any more.")?;
        if let Some(name) = doc["name"].as_str() { c.name = name.to_string(); }
        return Ok(format!("{} updated", c.name));
    }
    if path == "theme/color-scheme.yaml" {
        let mut changed = 0;
        for c in project.theme.colors.iter_mut() {
            let key = { let mut k = String::new(); for (i, w) in c.name.split_whitespace().enumerate() { let mut ch = w.chars(); if let Some(f) = ch.next() { if i == 0 { k.extend(f.to_lowercase()); } else { k.extend(f.to_uppercase()); } k.push_str(&ch.as_str().to_lowercase()); } } k };
            let entry = &doc[key.as_str()];
            let argb = |y: &Yaml| y.as_str().and_then(|s| s.parse::<u32>().ok()).map(|n| [(n >> 16) as u8, (n >> 8) as u8, n as u8, (n >> 24) as u8]);
            if let Some(v) = argb(&entry["value"]) { if c.light != v { c.light = v; changed += 1; } }
            if let Some(v) = argb(&entry["darkModeColor"]["value"]) { if c.dark != v { c.dark = v; changed += 1; } }
        }
        if let Some(dark) = doc["darkModeEnabled"].as_bool() { project.theme.dark_mode_supported = dark; }
        return Ok(format!("Theme colours updated ({changed})"));
    }
    Err("This file is shown for reference: its changes aren't applied in this version.".into())
}

/// What the "Project YAMLs" view keeps.
#[derive(Clone, Default)]
pub struct State { pub open: bool, pub path: Option<String>, pub draft: Option<String>, pub errors_open: bool, pub query: String, pub message: Option<(bool, String)> }

fn state_id() -> egui::Id { egui::Id::new("project_yamls") }
pub fn open(ctx: &egui::Context) { ctx.data_mut(|d| d.insert_temp(state_id(), State { open: true, ..Default::default() })); }

/// "Project YAMLs": a file tree on the left, the chosen file's YAML on the right with its errors.
pub fn window(app: &mut FlowApp, ctx: &egui::Context) {
    let mut st: State = ctx.data(|d| d.get_temp(state_id())).unwrap_or_default();
    if !st.open { return; }
    let files = crate::project_yaml::files(&app.project);
    let current = st.path.as_ref().and_then(|p| files.iter().find(|(f, _)| f == p)).map(|(_, t)| t.clone());
    let text = st.draft.clone().or(current.clone()).unwrap_or_default();
    let errors: Vec<String> = match &st.path { Some(p) => validate(p, &text), None => vec![] };
    let mut close = false;
    let size = ctx.content_rect().size() * egui::vec2(0.86, 0.84);
    let frame = egui::Frame::new().fill(crate::app::PANEL).stroke(egui::Stroke::new(1.0, BORDER)).corner_radius(12).inner_margin(egui::Margin::same(16));
    egui::Modal::new(egui::Id::new("project_yamls_modal")).frame(frame).show(ctx, |ui| {
        ui.set_width(size.x);
        ui.set_height(size.y);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new("Project YAMLs").font(egui::FontId::new(17.0, crate::render::bold_family())).color(TEXT));
                ui.label(RichText::new("Edit your project YAMLs directly.").size(12.5).color(MUTED));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new(RichText::new(crate::app::LUCIDE_X.to_string()).family(egui::FontFamily::Name("lucide-light".into())).size(16.0).color(MUTED)).frame(false)).clicked() { close = true; }
                if ui.button("Download Project YAMLs").clicked() { app.download_yamls(); }
                let label = if errors.is_empty() { "No YAML errors".to_string() } else { format!("{} YAML error{}", errors.len(), if errors.len() == 1 { "" } else { "s" }) };
                let b = ui.add(egui::Button::new(RichText::new(label).color(if errors.is_empty() { MUTED } else { RED })));
                if b.clicked() { st.errors_open = !st.errors_open; }
            });
        });
        ui.add_space(10.0);
        let body = ui.available_rect_before_wrap();
        let tree = egui::Rect::from_min_size(body.min, egui::vec2(300.0_f32.min(body.width() * 0.32), body.height()));
        let editor = egui::Rect::from_min_max(egui::pos2(tree.right() + 12.0, body.top()), body.max);
        ui.scope_builder(egui::UiBuilder::new().max_rect(tree), |ui| {
            crate::left::search_box(ui, &mut st.query, "Search files...");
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
        ui.scope_builder(egui::UiBuilder::new().max_rect(editor), |ui| {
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
                        match apply(&mut app.project, &path, &text) {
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
        let mut project = crate::model::project_from_template("Travel App", "Yaml");
        let files = crate::project_yaml::files(&project);
        let (path, text) = files.iter().find(|(p, t)| p.contains("/node/id-Text_") && t.contains("inputValue")).cloned().unwrap();
        assert!(validate(&path, &text).is_empty());
        // The line under "textValue:" holds the text.
        let lines: Vec<&str> = text.lines().collect();
        let at = lines.iter().position(|l| l.trim() == "textValue:").unwrap() + 1;
        let edited = lines.iter().enumerate().map(|(i, l)| if i == at { format!("{}inputValue: Edited from YAML", &l[..l.len() - l.trim_start().len()]) } else { l.to_string() }).collect::<Vec<_>>().join("\n");
        apply(&mut project, &path, &edited).unwrap();
        let after = crate::project_yaml::files(&project);
        assert!(after.iter().any(|(p, t)| *p == path && t.contains("Edited from YAML")));
        assert!(!validate(&path, "props: [unclosed").is_empty());
        // Every widget file of the archive reads back to the same file (nothing lost on Save).
        let before = crate::project_yaml::files(&project);
        for (path, text) in before.iter().filter(|(p, _)| p.contains("/node/id-") && !p.contains("trigger_actions")) {
            let _ = apply(&mut project, path, text);
        }
        assert_eq!(crate::project_yaml::files(&project), before);
        assert!(apply(&mut project, &path, "props: [unclosed").is_err());
    }
}
