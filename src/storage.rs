//! How widget trees are saved (project format 2, PLAN_MIGRATION.md phase 4): each widget keeps only what differs
//! from a new widget of its kind (`widgets::template`), plus its `id`, `kind` and `children` (always written, even
//! empty). Reading fills the rest back from the same template, so the project in memory is exactly the one saved.
//! The templates are therefore part of the format: `golden/templates/` pins them, and changing a default needs a
//! format step in `model::upgrade` that writes the old default into older files.
//!
//! The agent's view (`ai_builder::compact_node`) is built on the same comparison, then shows the props of the
//! registry under their Flutter names.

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

/// A page's root as the agent's views compare it (`ai_builder::compact_page_root`, the Dart writer): a new widget of
/// its kind with what a new page gives its root (`model::new_page_root`: Fill / Fill), so a page doesn't show what
/// every page has. A field the kind's registry props are stored in keeps the kind's default (the registry shows those
/// props against a new widget of the kind). Not how files are saved: there every widget, a root too, is compared with
/// `template_value`.
pub fn page_root_template(kind: Kind) -> Value {
    // A new widget each time, as fix_node completes from: a template's children (StaggeredView's photos) never give
    // their ids twice.
    let fresh = crate::widgets::template(kind);
    let mut props = fresh.props.clone();
    let mut t = serde_json::to_value(fresh).unwrap_or_default();
    crate::model::new_page_root(&mut props);
    let page = serde_json::to_value(&props).unwrap_or_default();
    let covered: Vec<&str> = crate::widgets::spec(kind).map(|s| s.props).unwrap_or_default().iter()
        .flat_map(|p| p.fields.iter().map(|f| f.split('.').next().unwrap_or(f))).collect();
    for (k, v) in page.as_object().into_iter().flatten() {
        if t["props"].get(k) != Some(v) && !covered.contains(&k.as_str()) {
            t["props"][k] = v.clone();
        }
    }
    t
}

/// An enum's value as serde writes it (`{"Theme": "Primary"}`, `{"Hex": "#123456"}`): an object whose keys are
/// variants' names, not fields.
fn is_variant(v: &Value) -> bool {
    v.as_object().is_some_and(|o| !o.is_empty() && o.keys().all(|k| k.starts_with(|c: char| c.is_ascii_uppercase())))
}

/// Whether the field `key`, `a` in one widget and `b` in the other, is one value, compared and copied whole: a colour
/// field (WHOLE_FIELDS), or any enum's value. Merged field by field, a colour of another variant than the template's
/// (Hex for a Theme default: a Checkbox's check colour, a TabBar's indicator…) was saved `{"Hex": …, "Theme": ""}`,
/// and the project no longer opened ("invalid value: map, expected map with a single key").
pub(crate) fn taken_whole(key: &str, a: &Value, b: &Value) -> bool {
    WHOLE_FIELDS.contains(&key) || is_variant(a) || is_variant(b)
}

/// Fill what an object is missing from a template (recursively for objects); lists and values are kept.
pub(crate) fn fill_missing(v: &mut Value, template: &Value) {
    if let (Some(o), Some(t)) = (v.as_object_mut(), template.as_object()) {
        for (k, tv) in t {
            match o.get_mut(k) {
                None => {
                    o.insert(k.clone(), tv.clone());
                }
                Some(cur) if cur.is_object() && tv.is_object() && !taken_whole(k, cur, tv) => fill_missing(cur, tv),
                // A file saved by an earlier build with an enum merged as above: its other variant is the template's,
                // said empty ("" or null); the variant chosen stays.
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
            if cur.is_object() && tv.is_object() && !taken_whole(k, cur, tv) {
                strip_defaults(cur, tv)
            }
        }
    }
}

/// One widget's own fields as saved, from its JSON without `children`: what differs from a new widget of its kind,
/// then its `id` and `kind` (always written).
pub fn compact_own(v: &mut Value) {
    let Some(kind) = v.get("kind").and_then(|k| serde_json::from_value::<Kind>(k.clone()).ok()) else { return };
    compact_own_with(v, &template_value(kind));
}

/// `compact_own` against another template (a page's root: `page_root_template`).
pub fn compact_own_with(v: &mut Value, template: &Value) {
    let (id, kind_v) = (v["id"].clone(), v["kind"].clone());
    // Only the kind's own fields are written (format 5): another kind's take a new widget's value.
    strip_foreign_props(v);
    strip_defaults(v, template);
    if let Some(o) = v.as_object_mut() {
        o.remove("children");
        o.insert("id".into(), id);
        o.insert("kind".into(), kind_v);
    }
}

/// A widget's JSON (whole or compact) without the stored fields of other kinds (`widgets::strip_foreign`): project
/// format 5, applied to older files when they are read (`model::upgrade_keeping_trees`) and to every widget written.
pub fn strip_foreign_props(v: &mut Value) {
    let Some(kind) = v.get("kind").and_then(|k| serde_json::from_value::<Kind>(k.clone()).ok()) else { return };
    if let Some(props) = v.get_mut("props") {
        crate::widgets::strip_foreign(kind, props, &template_value(kind)["props"]);
    }
}

/// A widget tree's JSON (as `serde_json::to_value` writes a `Node`) made compact, in place.
pub fn compact_tree(v: &mut Value) {
    let children = v.as_object_mut().and_then(|o| o.remove("children")).unwrap_or_else(|| Value::Array(vec![]));
    compact_own(v);
    let mut children = match children { Value::Array(c) => c, _ => vec![] };
    children.iter_mut().for_each(compact_tree);
    v["children"] = Value::Array(children);
}

/// A widget tree as saved.
#[cfg(test)]
pub fn compact_node(n: &crate::model::Node) -> Value {
    let mut v = serde_json::to_value(n).unwrap_or_default();
    compact_tree(&mut v);
    v
}

/// A saved widget tree brought back whole, in place: each widget gets from its template what it left out. FullApp
/// always writes `id` and `children`; a widget written without them (by hand, or by the agent) gets a new id and a
/// new widget's children (StaggeredView's photos), with new ids: the template's are never reused.
pub fn expand_tree(v: &mut Value) -> Result<(), String> {
    let kind_v = v.get("kind").cloned().ok_or("a widget has no \"kind\"")?;
    let kind: Kind = serde_json::from_value(kind_v.clone()).map_err(|_| format!("unknown widget kind {kind_v}"))?;
    if let Some(o) = v.as_object_mut() {
        o.entry("id").or_insert_with(|| crate::model::new_id().into());
        if !o.contains_key("children") {
            let fresh = crate::widgets::template(kind).children;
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

/// The widget trees of a project's JSON, each with the name of its page or component: every `root` of `pages` and
/// `components` (the only places a project keeps widgets).
fn trees(v: &mut Value) -> Vec<(String, &mut Value)> {
    let mut out = vec![];
    for (list, items) in v.as_object_mut().into_iter().flatten() {
        if list != "pages" && list != "components" {
            continue;
        }
        for item in items.as_array_mut().into_iter().flatten() {
            let name = item.get("name").and_then(|n| n.as_str()).unwrap_or_default().to_string();
            // A page's app bar title is a widget too (model::AppBar::title_widget).
            for (key, value) in item.as_object_mut().into_iter().flatten() {
                if key == "root" {
                    out.push((name.clone(), value));
                } else if key == "app_bar" {
                    // … and its background (crate::app_bar::Options::background).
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

/// Every widget of a project's JSON as saved (compact or whole), each before its children, changed by `f` in place.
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

/// Every widget tree of a project's JSON made compact (format 2), in place.
pub fn compact_project(v: &mut Value) {
    for (_, root) in trees(v) {
        compact_tree(root);
    }
}

/// Every widget tree of a format-2 project's JSON brought back whole, in place.
pub fn expand_project(v: &mut Value) -> Result<(), String> {
    for (name, root) in trees(v) {
        expand_tree(root).map_err(|e| format!("{name}: {e}"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{project_from_json, project_to_json, Node, Project, PROJECT_FORMAT};

    /// A colour of another kind than the template's (a hex Check Color where a new Checkbox has a theme colour) was
    /// merged field by field: saved `{"Hex": …, "Theme": ""}`, the project no longer opened ("invalid value: map,
    /// expected map with a single key"; ~30 colours of the registry: a TabBar's indicator, a Switch's track…). It is
    /// saved whole, and a file an earlier build saved that way opens with the colour chosen.
    #[test]
    fn a_colour_of_another_kind_than_the_new_widgets_saves_and_opens() {
        let mut p = Project::blank("Colours");
        let mut check = Node::new(Kind::Checkbox);
        let spec = crate::widgets::spec(Kind::Checkbox).unwrap();
        let prop = spec.props.iter().find(|p| p.name == "checkColor").unwrap();
        assert!((prop.get)(&check.props).as_str().is_some_and(|c| !c.starts_with('#')), "a new Checkbox's check colour is the theme's");
        (prop.set)(&mut check.props, serde_json::json!("#123456")).unwrap();
        p.pages[0].root.children.push(check.clone());
        let saved = project_to_json(&p);
        let opened = project_from_json(&saved).expect("the project opens");
        assert_eq!((prop.get)(&opened.pages[0].root.children[0].props), serde_json::json!("#123456"));
        // As an earlier build saved it.
        let mut v: Value = serde_json::from_str(&saved).unwrap();
        let color = v.pointer_mut("/pages/0/root/children/0/props/form/check_color").expect("saved apart from the template's");
        assert_eq!(color.as_object().map(|o| o.len()), Some(1), "{color}");
        color.as_object_mut().unwrap().insert("Theme".into(), Value::String(String::new()));
        let opened = project_from_json(&v.to_string()).expect("the earlier file opens");
        assert_eq!((prop.get)(&opened.pages[0].root.children[0].props), serde_json::json!("#123456"));
    }

    /// A template as golden/templates/ keeps it: node ids (its own, its children's) at 0, since they are never compared.
    fn pinned(kind: Kind) -> Value {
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

    fn template_file(kind: Kind) -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("golden/templates/{kind:?}.json"))
    }

    /// Writes golden/templates/ (`cargo test record_templates -- --ignored`): only with a format step in
    /// `model::upgrade` for each default that changed (see `templates_are_the_ones_saved_files_rely_on`).
    #[test]
    #[ignore = "writes golden/templates/: only with a format step for each changed default"]
    fn record_templates() {
        std::fs::create_dir_all(template_file(Kind::Text).parent().unwrap()).unwrap();
        for spec in crate::widgets::ALL {
            std::fs::write(template_file(spec.kind), serde_json::to_string_pretty(&pinned(spec.kind)).unwrap() + "\n").unwrap();
        }
    }

    /// Format-2 files leave out every value a widget shares with a new widget of its kind: the defaults are part of the
    /// format, and a changed one would silently change every saved widget that relied on it.
    #[test]
    fn templates_are_the_ones_saved_files_rely_on() {
        let kinds: std::collections::HashSet<Kind> = crate::widgets::ALL.iter().map(|s| s.kind).collect();
        assert_eq!(kinds.len(), crate::widgets::ALL.len(), "a kind is described twice in widgets::ALL");
        let mut changed = vec![];
        for spec in crate::widgets::ALL {
            let pinned_text = std::fs::read_to_string(template_file(spec.kind)).unwrap_or_default();
            if serde_json::from_str::<Value>(&pinned_text).ok() != Some(pinned(spec.kind)) {
                changed.push(format!("{:?}", spec.kind));
            }
        }
        assert!(
            changed.is_empty(),
            "The template of {} (widgets::template) is not the one in golden/templates/. Format-2 project files rely on \
             these defaults: a widget saves only what differs from them. Changing a default needs a format step in \
             model::upgrade (PROJECT_FORMAT + 1) that writes the old default into the widgets of older files where they \
             left it out; then record the templates again (cargo test record_templates -- --ignored). A new kind only \
             needs recording.",
            changed.join(", ")
        );
    }

    /// Two new widgets of a kind differ only by their ids: what a file leaves out is the same in every session.
    #[test]
    fn templates_are_the_same_on_every_call() {
        for spec in crate::widgets::ALL {
            let first = pinned(spec.kind);
            crate::model::new_id();
            assert_eq!(first, pinned(spec.kind), "{:?}", spec.kind);
        }
    }

    /// Each field of each kind left at its default (as serde leaves it out) reads back the same: what the template
    /// has and the widget doesn't is saved as empty.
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
        for spec in crate::widgets::ALL {
            let template = template_value(spec.kind);
            let mut all = vec![];
            paths(&template, &[], &mut all);
            for p in all.iter().filter(|p| !["id", "kind", "children"].contains(&p[0].as_str())) {
                let mut v = template.clone();
                let (last, parents) = p.split_last().unwrap();
                let at = parents.iter().fold(&mut v, |at, k| &mut at[k.as_str()]);
                at.as_object_mut().unwrap().remove(last);
                // Fields without a default can't be left out: nothing to check.
                let Ok(n) = serde_json::from_value::<Node>(v) else { continue };
                let mut saved = compact_node(&n);
                expand_tree(&mut saved).unwrap();
                // A field of another kind takes a new widget's value (format 5): the kind's own fields come back.
                if serde_json::from_value::<Node>(saved).ok().as_ref() != Some(&crate::widgets::own_only(&n)) {
                    wrong.push(format!("{:?} {}", spec.kind, p.join(".")));
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    fn test_projects() -> Vec<(String, Project)> {
        let mut out = vec![("kitchen_sink".to_string(), crate::codegen::kitchen_sink())];
        let mut files: Vec<_> = std::fs::read_dir("golden/projects").unwrap().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "json")).map(|f| f.path()).collect();
        files.sort();
        for f in files {
            // The fixtures are format-1 files: reading them is the upgrade.
            let text = std::fs::read_to_string(&f).unwrap();
            assert!(!text.contains("\"format_version\": 2") && !text.contains("\"format_version\":2"), "{f:?} must stay a format-1 file");
            out.push((f.file_stem().unwrap().to_string_lossy().into(), project_from_json(&text).unwrap()));
        }
        out
    }

    /// Every test project (format-1 fixtures and kitchen_sink): saved in format 2 and opened again, the same project;
    /// saved again, the same bytes.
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

    /// golden/format2/tasks.json was saved in format 2 from golden/projects/tasks.json (format 1): both open as the
    /// same project, in this build and every later one.
    #[test]
    fn a_format_2_file_opens_as_the_format_1_file_it_was_saved_from() {
        let old = project_from_json(&std::fs::read_to_string("golden/projects/tasks.json").unwrap()).unwrap();
        let text = std::fs::read_to_string("golden/format2/tasks.json").unwrap();
        assert!(text.contains("\"format_version\": 2"));
        assert!(project_from_json(&text).unwrap() == old);
    }

    #[test]
    fn a_widget_saves_only_what_differs_from_a_new_one() {
        let mut p = Project::blank("Compact");
        let mut text = Node::new(Kind::Text);
        *text.props.text_mut() = "Hello".into();
        let stagger = Node::new(Kind::StaggeredView);
        let mut emptied = Node::new(Kind::StaggeredView);
        emptied.children.clear();
        p.pages[0].root.children = vec![text.clone(), stagger, emptied];
        let v = crate::model::project_to_value(&p);
        let saved = &v["pages"][0]["root"]["children"];
        assert_eq!(saved[0], serde_json::json!({ "id": text.id, "kind": "Text", "props": { "text": "Hello" }, "children": [] }));
        // Children are always written, never taken from the template.
        assert_eq!(saved[1]["children"].as_array().unwrap().len(), 6);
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

    /// Sizes of the test projects saved by the previous build (format 1, pretty) and now (format 2), for
    /// PLAN_MIGRATION.md: `cargo test format_2_sizes -- --ignored --nocapture`.
    #[test]
    #[ignore = "measurement for PLAN_MIGRATION.md (--nocapture)"]
    fn format_2_sizes() {
        println!("| projet | fichier de test | format 1 | format 2 | écriture format 1 → 2 |");
        for (name, p) in test_projects() {
            let on_disk = std::fs::metadata(format!("golden/projects/{name}.json")).map(|m| m.len() as usize).unwrap_or(0);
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
