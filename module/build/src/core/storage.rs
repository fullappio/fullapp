use crate::core::model::Kind;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

pub(crate) const WHOLE_FIELDS: [&str; 4] = ["color", "fill", "border_color", "background"];

pub fn template_value(kind: Kind) -> Value {
    static CACHE: OnceLock<Mutex<HashMap<Kind, Value>>> = OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    if let Some(v) = cache.lock().unwrap().get(&kind) {
        return v.clone();
    }
    let v = serde_json::to_value(crate::widget::template(kind)).unwrap_or_default();
    cache.lock().unwrap().entry(kind).or_insert(v).clone()
}

pub fn page_root_template(kind: Kind) -> Value {
    let fresh = crate::widget::template(kind);
    let mut props = fresh.props.clone();
    let mut t = serde_json::to_value(fresh).unwrap_or_default();
    crate::core::model::new_page_root(&mut props);
    let page = serde_json::to_value(&props).unwrap_or_default();
    let covered: Vec<&str> = crate::widget::spec(kind).map(|s| s.props).unwrap_or_default().iter()
        .flat_map(|p| p.fields.iter().map(|f| f.split('.').next().unwrap_or(f))).collect();
    for (k, v) in page.as_object().into_iter().flatten() {
        if t["props"].get(k) != Some(v) && !covered.contains(&k.as_str()) {
            t["props"][k] = v.clone();
        }
    }
    t
}

fn is_variant(v: &Value) -> bool {
    v.as_object().is_some_and(|o| !o.is_empty() && o.keys().all(|k| k.starts_with(|c: char| c.is_ascii_uppercase())))
}

pub(crate) fn taken_whole(key: &str, a: &Value, b: &Value) -> bool {
    WHOLE_FIELDS.contains(&key) || is_variant(a) || is_variant(b)
}

pub(crate) fn fill_missing(v: &mut Value, template: &Value) {
    if let (Some(o), Some(t)) = (v.as_object_mut(), template.as_object()) {
        for (k, tv) in t {
            match o.get_mut(k) {
                None => {
                    o.insert(k.clone(), tv.clone());
                }
                Some(cur) if cur.is_object() && tv.is_object() && !taken_whole(k, cur, tv) => fill_missing(cur, tv),
                Some(cur) if is_variant(tv) && cur.as_object().is_some_and(|o| o.len() > 1) => {
                    if let Some(o) = cur.as_object_mut() {
                        for variant in tv.as_object().into_iter().flat_map(|t| t.keys()) {
                            if o.len() > 1 && o.get(variant).is_some_and(|x| x.is_null() || x == "" || x == &serde_json::json!({}) || x == &serde_json::json!([])) {
                                o.remove(variant);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

pub(crate) fn strip_defaults(v: &mut Value, template: &Value) {
    let (Some(o), Some(t)) = (v.as_object_mut(), template.as_object()) else { return };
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
            if cur.is_object() && tv.is_object() && !taken_whole(k, cur, tv) {
                strip_defaults(cur, tv)
            }
        }
    }
}

pub fn compact_own(v: &mut Value) {
    let Some(kind) = v.get("kind").and_then(|k| serde_json::from_value::<Kind>(k.clone()).ok()) else { return };
    compact_own_with(v, &template_value(kind));
}

pub fn compact_own_with(v: &mut Value, template: &Value) {
    let (id, kind_v) = (v["id"].clone(), v["kind"].clone());
    strip_foreign_props(v);
    strip_defaults(v, template);
    if let Some(o) = v.as_object_mut() {
        o.remove("children");
        o.insert("id".into(), id);
        o.insert("kind".into(), kind_v);
    }
}

pub fn strip_foreign_props(v: &mut Value) {
    let Some(kind) = v.get("kind").and_then(|k| serde_json::from_value::<Kind>(k.clone()).ok()) else { return };
    if let Some(props) = v.get_mut("props") {
        crate::widget::strip_foreign(kind, props, &template_value(kind)["props"]);
    }
}

fn format_7_defaults(kind: &str) -> Option<Value> {
    use serde_json::json;
    Some(match kind {
        "AudioPlayer" => json!({ "spec": { "title": "" } }),
        "Blur" => json!({ "radius": 12.0, "value": 4.0, "fill": { "Custom": [255, 255, 255, 60] } }),
        "Calendar" => json!({ "spec": { "selected_style": "Title Small", "title_style": "Title Medium" } }),
        "Chart" => json!({ "options": ["4", "7", "3", "8", "6", "9"] }),
        "CheckboxGroup" => json!({ "color": { "Theme": "Primary" } }),
        "ChoiceChips" => json!({ "chips": {
            "initial_option": "Option 1",
            "selected": { "icon_size": null, "icon_color": "None", "padding": [12.0, 8.0, 12.0, 8.0] },
            "unselected": { "border_width": 1.0, "icon_size": null, "border_color": { "Theme": "Alternate" }, "icon_color": "None", "padding": [12.0, 8.0, 12.0, 8.0] },
        } }),
        "CountController" => json!({ "width_mode": "Auto", "width": 100.0, "height_mode": "Auto", "height": 100.0, "color": { "Theme": "Primary" },
            "border_width": 2.0, "border_color": { "Theme": "Alternate" } }),
        "CreditCardForm" => json!({ "spec": { "border_w": "1", "content_pad": "12,12,12,12" } }),
        "Expandable" => json!({ "width_mode": "Auto", "height_mode": "Auto", "height": 100.0, "spec": { "collapsed_icon": "expand_more", "expanded_icon": "expand_less" } }),
        "Flex" => json!({ "cross_axis": "Start" }),
        "Form" => json!({ "width_mode": "Fill" }),
        "GenUIChat" => json!({ "width_mode": "Fill", "height_mode": "Fixed", "height": 420.0, "fill": { "Theme": "Primary" }, "hint": "Ask me anything..." }),
        "LanguageSelector" => json!({ "spec": { "gap": "", "icon": "" } }),
        "MuxBroadcast" => json!({ "width_mode": "Fill", "height_mode": "Fixed", "height": 200.0, "radius": 8.0, "spec": { "start_icon": "play_arrow" } }),
        "PinCode" => json!({ "style": "Body Medium", "spec": { "cursor_color": "" } }),
        "PlacePicker" => json!({ "width_mode": "Fixed", "width": 200.0, "height_mode": "Fixed", "height": 40.0 }),
        "RadioButton" => json!({ "color": { "Theme": "Primary" } }),
        "Signature" | "Slider" => json!({ "width_mode": "Fill" }),
        "SlidableListTile" => json!({ "radius": 0.0 }),
        "StaticMap" => json!({ "spec": { "radius": "0" } }),
        "Tooltip" => json!({ "spec": { "show": "", "wait": "" } }),
        "Wrap" => json!({ "spacing": 8.0 }),
        _ => return None,
    })
}

const RENAMED_CHOICES: &[(&str, &str, &str, &str)] = &[("Calendar", "style", "Classic", "Material"), ("GoogleMap", "marker_icon", "Asset", "Image"),
    ("MediaDisplay", "view", "Video", "Video Player"), ("RiveAnimation", "type", "Loop", "Continuous"),
    ("AudioPlayer", "background", "Disabled", "Disabled, pause")];

pub fn upgrade_to_format_8(node: &mut Value, compact: bool) {
    let Some(kind) = node.get("kind").and_then(Value::as_str).map(str::to_string) else { return };
    let renamed: Vec<_> = RENAMED_CHOICES.iter().filter(|(k, ..)| *k == kind).collect();
    let old = format_7_defaults(&kind);
    let Some(o) = node.as_object_mut() else { return };
    let Some(props) = o.entry("props").or_insert_with(|| serde_json::json!({})).as_object_mut() else { return };
    if kind == "Container" && props.get("container").and_then(|c| c.get("box_shadow")).and_then(Value::as_bool) == Some(true) {
        let elevation = props.get("elevation").and_then(Value::as_f64).filter(|e| *e > 0.0).unwrap_or(2.0);
        if let Some(s) = props.entry("spec").or_insert_with(|| serde_json::json!({})).as_object_mut() {
            if !s.contains_key("shadow_blur") { s.insert("shadow_blur".into(), Value::from(crate::render::shaders::dart_double(elevation * 3.0))); }
            if !s.contains_key("shadow_dy") { s.insert("shadow_dy".into(), Value::from(crate::render::shaders::dart_double(elevation))); }
        }
    }
    if kind == "TextField" {
        let present = props.contains_key("text_field");
        if let Some(t) = props.entry("text_field").or_insert_with(|| serde_json::json!({})).as_object_mut() {
            let unset = match t.get("focus_border_color") { None => compact || !present, Some(v) => v.as_str() == Some("None") };
            if unset { t.insert("focus_border_color".into(), serde_json::json!({ "Theme": "Primary" })); }
        }
    }
    if renamed.is_empty() && old.is_none() { return; }
    let mut old = old.unwrap_or_else(|| serde_json::json!({}));
    let rows = old.as_object_mut().and_then(|o| o.remove("spec"));
    if let (Ok(k), Some(fields)) = (serde_json::from_value::<Kind>(Value::from(kind.as_str())), old.as_object_mut()) {
        let own = crate::widget::own_fields(k);
        fields.retain(|field, _| own.has(field));
    }
    if compact {
        let mut whole = Value::Object(std::mem::take(props));
        fill_missing(&mut whole, &old);
        if let Value::Object(filled) = whole { *props = filled; }
    }
    let had_spec = props.contains_key("spec");
    let spec = props.entry("spec").or_insert_with(|| serde_json::json!({}));
    if let Some(rows) = rows { fill_missing(spec, &rows); }
    for (_, key, from, to) in renamed {
        if let Some(v) = spec.get_mut(*key).filter(|v| v.as_str() == Some(from)) { *v = Value::from(*to); }
    }
    if !had_spec && spec.as_object().is_some_and(|s| s.is_empty()) { props.remove("spec"); }
}

pub fn compact_tree(v: &mut Value) {
    let children = v.as_object_mut().and_then(|o| o.remove("children")).unwrap_or_else(|| Value::Array(vec![]));
    compact_own(v);
    let mut children = match children { Value::Array(c) => c, _ => vec![] };
    children.iter_mut().for_each(compact_tree);
    v["children"] = Value::Array(children);
}

#[cfg(test)]
pub fn compact_node(n: &crate::core::model::Node) -> Value {
    let mut v = serde_json::to_value(n).unwrap_or_default();
    compact_tree(&mut v);
    v
}

pub fn expand_tree(v: &mut Value) -> Result<(), String> {
    let kind_v = v.get("kind").cloned().ok_or("a widget has no \"kind\"")?;
    let kind: Kind = serde_json::from_value(kind_v.clone()).map_err(|_| format!("unknown widget kind {kind_v}"))?;
    if let Some(o) = v.as_object_mut() {
        o.entry("id").or_insert_with(|| crate::core::model::new_id().into());
        if !o.contains_key("children") {
            let fresh = crate::widget::template(kind).children;
            o.insert("children".into(), serde_json::to_value(fresh).unwrap_or_default());
        }
    }
    fill_missing(v, &template_value(kind));
    if let Some(children) = v.get_mut("children").and_then(|c| c.as_array_mut()) {
        for c in children {
            expand_tree(c)?;
        }
    }
    Ok(())
}

fn trees(v: &mut Value) -> Vec<(String, &mut Value)> {
    let mut out = vec![];
    for (list, items) in v.as_object_mut().into_iter().flatten() {
        if list != "pages" && list != "components" {
            continue;
        }
        for item in items.as_array_mut().into_iter().flatten() {
            let name = item.get("name").and_then(|n| n.as_str()).unwrap_or_default().to_string();
            for (key, value) in item.as_object_mut().into_iter().flatten() {
                if key == "root" {
                    out.push((name.clone(), value));
                } else if key == "app_bar" {
                    for (part, widget) in value.as_object_mut().into_iter().flatten() {
                        if part == "title_widget" && widget.is_object() {
                            out.push((format!("{name} > AppBar"), widget));
                        } else if part == "options" {
                            if let Some(background) = widget.get_mut("background").filter(|b| b.is_object()) {
                                out.push((format!("{name} > AppBar Background"), background));
                            }
                        }
                    }
                }
            }
        }
    }
    out
}

pub(crate) fn each_widget(v: &mut Value, f: &mut impl FnMut(&mut Value)) {
    fn walk(v: &mut Value, f: &mut impl FnMut(&mut Value)) {
        f(v);
        for c in v.get_mut("children").and_then(|c| c.as_array_mut()).into_iter().flatten() {
            walk(c, f);
        }
    }
    for (_, root) in trees(v) {
        walk(root, f);
    }
}

pub fn compact_project(v: &mut Value) {
    for (_, root) in trees(v) {
        compact_tree(root);
    }
}

pub fn expand_project(v: &mut Value) -> Result<(), String> {
    for (name, root) in trees(v) {
        expand_tree(root).map_err(|e| format!("{name}: {e}"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::model::{project_from_json, project_to_json, Node, Project, PROJECT_FORMAT};

    #[test]
    fn a_colour_of_another_kind_than_the_new_widgets_saves_and_opens() {
        let mut p = Project::blank("Colours");
        let mut check = Node::new(Kind::Checkbox);
        let spec = crate::widget::spec(Kind::Checkbox).unwrap();
        let prop = spec.props.iter().find(|p| p.name == "checkColor").unwrap();
        assert!((prop.get)(&check.props).as_str().is_some_and(|c| !c.starts_with('#')), "a new Checkbox's check colour is the theme's");
        (prop.set)(&mut check.props, serde_json::json!("#123456")).unwrap();
        p.pages[0].root.children.push(check.clone());
        let saved = project_to_json(&p);
        let opened = project_from_json(&saved).expect("the project opens");
        assert_eq!((prop.get)(&opened.pages[0].root.children[0].props), serde_json::json!("#123456"));
        let mut v: Value = serde_json::from_str(&saved).unwrap();
        let color = v.pointer_mut("/pages/0/root/children/0/props/form/check_color").expect("saved apart from the template's");
        assert_eq!(color.as_object().map(|o| o.len()), Some(1), "{color}");
        color.as_object_mut().unwrap().insert("Theme".into(), Value::String(String::new()));
        let opened = project_from_json(&v.to_string()).expect("the earlier file opens");
        assert_eq!((prop.get)(&opened.pages[0].root.children[0].props), serde_json::json!("#123456"));
    }

    fn pinned(kind: Kind) -> Value {
        fn zero_ids(v: &mut Value) {
            if let Some(o) = v.as_object_mut() {
                o.insert("id".into(), Value::from(0));
                o.get_mut("children").and_then(|c| c.as_array_mut()).into_iter().flatten().for_each(zero_ids);
            }
        }
        let mut v = serde_json::to_value(crate::widget::template(kind)).unwrap();
        zero_ids(&mut v);
        v
    }

    fn template_file(kind: Kind) -> std::path::PathBuf {
        crate::repo::root().join(format!("golden/template/{kind:?}.json"))
    }

    #[test]
    #[ignore = "writes golden/template/: only with a format step for each changed default"]
    fn record_templates() {
        std::fs::create_dir_all(template_file(Kind::Text).parent().unwrap()).unwrap();
        for spec in crate::widget::ALL {
            std::fs::write(template_file(spec.kind), serde_json::to_string_pretty(&pinned(spec.kind)).unwrap() + "\n").unwrap();
        }
    }

    #[test]
    fn templates_are_the_ones_saved_files_rely_on() {
        let kinds: std::collections::HashSet<Kind> = crate::widget::ALL.iter().map(|s| s.kind).collect();
        assert_eq!(kinds.len(), crate::widget::ALL.len(), "a kind is described twice in widgets::ALL");
        let mut changed = vec![];
        for spec in crate::widget::ALL {
            let pinned_text = std::fs::read_to_string(template_file(spec.kind)).unwrap_or_default();
            if serde_json::from_str::<Value>(&pinned_text).ok() != Some(pinned(spec.kind)) {
                changed.push(format!("{:?}", spec.kind));
            }
        }
        assert!(
            changed.is_empty(),
            "The template of {} (widgets::template) is not the one in golden/template/. Format-2 project files rely on \
             these defaults: a widget saves only what differs from them. Changing a default needs a format step in \
             model::upgrade (PROJECT_FORMAT + 1) that writes the old default into the widgets of older files where they \
             left it out; then record the templates again (cargo test record_templates -- --ignored). A new kind only \
             needs recording.",
            changed.join(", ")
        );
    }

    #[test]
    fn templates_are_the_same_on_every_call() {
        for spec in crate::widget::ALL {
            let first = pinned(spec.kind);
            crate::core::model::new_id();
            assert_eq!(first, pinned(spec.kind), "{:?}", spec.kind);
        }
    }

    #[test]
    fn a_field_left_at_its_default_reads_back_the_same() {
        fn paths(v: &Value, at: &[String], out: &mut Vec<Vec<String>>) {
            for (k, x) in v.as_object().into_iter().flatten() {
                let p: Vec<String> = at.iter().cloned().chain([k.clone()]).collect();
                if !WHOLE_FIELDS.contains(&k.as_str()) {
                    paths(x, &p, out);
                }
                out.push(p);
            }
        }
        let mut wrong = vec![];
        for spec in crate::widget::ALL {
            let template = template_value(spec.kind);
            let mut all = vec![];
            paths(&template, &[], &mut all);
            for p in all.iter().filter(|p| !["id", "kind", "children"].contains(&p[0].as_str())) {
                let mut v = template.clone();
                let (last, parents) = p.split_last().unwrap();
                let at = parents.iter().fold(&mut v, |at, k| &mut at[k.as_str()]);
                at.as_object_mut().unwrap().remove(last);
                let Ok(n) = serde_json::from_value::<Node>(v) else { continue };
                let mut saved = compact_node(&n);
                expand_tree(&mut saved).unwrap();
                if serde_json::from_value::<Node>(saved).ok().as_ref() != Some(&crate::widget::own_only(&n)) {
                    wrong.push(format!("{:?} {}", spec.kind, p.join(".")));
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    fn test_projects() -> Vec<(String, Project)> {
        let mut out = vec![("kitchen_sink".to_string(), crate::export::codegen::kitchen_sink())];
        let mut files: Vec<_> = std::fs::read_dir(crate::repo::root().join("golden/project")).unwrap().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "json")).map(|f| f.path()).collect();
        files.sort();
        for f in files {
            let text = std::fs::read_to_string(&f).unwrap();
            assert!(!text.contains("\"format_version\": 2") && !text.contains("\"format_version\":2"), "{f:?} must stay a format-1 file");
            out.push((f.file_stem().unwrap().to_string_lossy().into(), project_from_json(&text).unwrap()));
        }
        out
    }

    #[test]
    fn every_test_project_reads_back_the_same_from_format_2() {
        for (name, p) in test_projects() {
            assert_eq!(p.format_version, PROJECT_FORMAT);
            let saved = project_to_json(&p);
            assert!(saved.contains(&format!("\"format_version\": {PROJECT_FORMAT}")), "{name}");
            let back = project_from_json(&saved).unwrap();
            assert!(back == p, "{name} changed after saving in format 2");
            assert!(project_to_json(&p) == saved, "{name}: saving twice gave different files");
            assert!(project_to_json(&back) == saved, "{name}: saving the reopened project gave a different file");
        }
    }

    #[test]
    fn a_format_2_file_opens_as_the_format_1_file_it_was_saved_from() {
        let old = project_from_json(&std::fs::read_to_string(crate::repo::root().join("golden/project/tasks.json")).unwrap()).unwrap();
        let text = std::fs::read_to_string(crate::repo::root().join("golden/format2/tasks.json")).unwrap();
        assert!(text.contains("\"format_version\": 2"));
        assert!(project_from_json(&text).unwrap() == old);
    }

    #[test]
    fn a_widget_saves_only_what_differs_from_a_new_one() {
        let mut p = Project::blank("Compact");
        let mut text = Node::new(Kind::Text);
        *text.props.text_mut() = "Hello".into();
        let stack = Node::new(Kind::SwipeableStack);
        let mut emptied = Node::new(Kind::SwipeableStack);
        emptied.children.clear();
        p.pages[0].root.children = vec![text.clone(), stack, emptied];
        let v = crate::core::model::project_to_value(&p);
        let saved = &v["pages"][0]["root"]["children"];
        assert_eq!(saved[0], serde_json::json!({ "id": text.id, "kind": "Text", "props": { "text": "Hello" }, "children": [] }));
        assert_eq!(saved[1]["children"].as_array().unwrap().len(), 4);
        assert_eq!(saved[2]["children"], serde_json::json!([]));
        assert!(project_from_json(&v.to_string()).unwrap() == p);
    }

    #[test]
    fn a_newer_format_is_refused_with_a_message() {
        let saved = project_to_json(&Project::blank("Later"));
        let later = saved.replace(&format!("\"format_version\": {PROJECT_FORMAT}"), &format!("\"format_version\": {}", PROJECT_FORMAT + 1));
        assert_eq!(
            project_from_json(&later).unwrap_err(),
            format!("This project was saved by a newer version of FullApp (format {}; this one reads up to {PROJECT_FORMAT}).", PROJECT_FORMAT + 1)
        );
    }

    #[test]
    #[ignore = "measurement for PLAN_MIGRATION.md (--nocapture)"]
    fn format_2_sizes() {
        println!("| projet | fichier de test | format 1 | format 2 | écriture format 1 → 2 |");
        for (name, p) in test_projects() {
            let on_disk = std::fs::metadata(crate::repo::root().join(format!("golden/project/{name}.json"))).map(|m| m.len() as usize).unwrap_or(0);
            let t = std::time::Instant::now();
            let full = serde_json::to_string_pretty(&p).unwrap().len();
            let (t_full, t) = (t.elapsed(), std::time::Instant::now());
            let saved = project_to_json(&p);
            let (t_compact, t) = (t.elapsed(), std::time::Instant::now());
            project_from_json(&saved).unwrap();
            let t_read = t.elapsed();
            let compact = saved.len();
            println!("| {name} | {} Ko | {} Ko | {} Ko ({:.1} %) | {t_full:.1?} → {t_compact:.1?} (lecture {t_read:.1?}) |", on_disk / 1024, full / 1024, compact / 1024, compact as f64 * 100.0 / full as f64);
        }
    }
}
