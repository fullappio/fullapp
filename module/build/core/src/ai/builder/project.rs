#![allow(unused_imports)]
use super::*;
use ecolor::Color32;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::core::storage::fill_missing;

/// A widget tree as the agent reads it: only what differs from a new widget of the same kind, as a project file saves
/// it (crate::core::storage), with the props of the registry under their names. Reading it back (`fix_node`) gives the
/// same widgets: on travel_app, a widget goes from ≈ 10 KB to a few hundred bytes.
pub fn compact_node(n: &crate::core::model::Node) -> serde_json::Value {
    compact_node_with(n, &crate::core::storage::template_value(n.kind), &crate::widget::template(n.kind), &compact_node)
}

/// `compact_node` for the Dart view (crate::ai::dsl): each widget compared with a new one as Flutter has it
/// (`dsl::dart_template`: a Container without colour and the size of its child…). Read back by `fix_tree` (dart).
pub fn compact_node_dart(n: &crate::core::model::Node) -> serde_json::Value {
    let fresh = crate::ai::dsl::dart_template(n.kind);
    let template = serde_json::to_value(&fresh).unwrap_or_default();
    compact_node_with(n, &template, &fresh, &compact_node_dart)
}

/// `compact_page_root` for the Dart view: the root as `compact_page_root`, its children as `compact_node_dart`.
pub fn compact_page_root_dart(n: &crate::core::model::Node) -> serde_json::Value {
    compact_node_with(n, &crate::core::storage::page_root_template(n.kind), &crate::widget::template(n.kind), &compact_node_dart)
}

/// `compact_node`, the widget itself (not its children) compared with `template`.
/// `fresh` is the new widget its registry props are compared with; `child` writes its children.
pub fn compact_node_with(n: &crate::core::model::Node, template: &serde_json::Value, fresh: &crate::core::model::Node, child: &dyn Fn(&crate::core::model::Node) -> serde_json::Value) -> serde_json::Value {
    let mut v = serde_json::to_value(n).unwrap_or_default();
    crate::core::storage::compact_own_with(&mut v, template);
    // A widget in the registry shows its props under their names (fontSize, textAlign…).
    if crate::widget::spec(n.kind).is_some() {
        let mut props = v.get("props").and_then(|p| p.as_object()).cloned().unwrap_or_default();
        crate::widget::agent_props_with(n, fresh, &mut props);
        match props.is_empty() {
            true => { v.as_object_mut().map(|o| o.remove("props")); }
            false => v["props"] = serde_json::Value::Object(props),
        }
    }
    // No children left: said so when a new widget of the kind comes with some (StaggeredView's photos), or reading
    // it back gave them again.
    let template_children = crate::core::storage::template_value(n.kind).get("children").and_then(|c| c.as_array()).is_some_and(|c| !c.is_empty());
    match n.children.is_empty() {
        true if template_children => v["children"] = serde_json::json!([]),
        true => {}
        false => v["children"] = serde_json::Value::Array(n.children.iter().map(child).collect()),
    }
    v
}

/// Complete a widget tree the agent wrote: defaults for missing fields, unique ids for 0, missing or repeated ones. A
/// binding under a key its widget doesn't have (`widgets::binding_problem`) is refused: it would do nothing.
pub fn fix_node(v: &mut serde_json::Value, seen: &mut std::collections::HashSet<u64>) -> Result<(), String> {
    fix_tree(v, seen, false, false, &KeptBindings::new())
}

/// The bindings under a key their widget doesn't have that a project already holds, by widget id: an old project
/// keeps them (the project's diagnostics say each one, `binding_issues`); only one the agent adds is refused.
pub type KeptBindings = std::collections::HashSet<(u64, String)>;

/// A project's bindings under a key their widget doesn't have, as `KeptBindings`.
pub fn kept_bindings(p: &crate::core::model::Project) -> KeptBindings {
    let mut kept = KeptBindings::new();
    for (owner, _, n, key, _) in binding_issues(p) {
        kept.insert((if n == 0 { owner } else { n }, key));
    }
    kept
}

/// Each binding of a project under a key its widget (or page) doesn't have: the page or component, its name, the
/// widget (0: the page itself), the key and what is wrong (`widgets::binding_problem`).
pub fn binding_issues(p: &crate::core::model::Project) -> Vec<(u64, String, u64, String, String)> {
    let mut out = vec![];
    for pg in &p.pages {
        for key in pg.bindings.keys().filter(|k| *k != PAGE_BINDING) {
            out.push((pg.id, pg.name.clone(), 0, key.clone(), page_binding_problem(key)));
        }
    }
    let roots = p.pages.iter().map(|pg| (pg.id, &pg.name, &pg.root)).chain(p.components.iter().map(|c| (c.id, &c.name, &c.root)));
    for (owner, name, root) in roots {
        root.walk(&mut |n| {
            for key in n.props.bindings.keys() {
                if let Some(problem) = crate::widget::binding_problem(n.kind, key) {
                    out.push((owner, name.clone(), n.id, key.clone(), problem));
                }
            }
        });
    }
    out
}

/// The one binding a page has: its background colour (`codegen::page`).
pub const PAGE_BINDING: &str = "background";

/// What is wrong with a page's binding under another key than `PAGE_BINDING`.
pub fn page_binding_problem(key: &str) -> String {
    format!("bindings: a page has no binding '{key}', it would do nothing; a page binds only '{PAGE_BINDING}' (its background colour), a widget's binding is on the widget")
}

/// `fix_node` or `fix_page_root` (`page_root`), from a new widget as the Dart view has it (`dart`: as Flutter makes
/// it, `compact_node_dart`) or the builder's, keeping the bindings `kept` (an old
/// project's, by widget id) whose key their widget doesn't have.
pub fn fix_tree(v: &mut serde_json::Value, seen: &mut std::collections::HashSet<u64>, page_root: bool, dart: bool, kept: &KeptBindings) -> Result<(), String> {
    let root = |kind| match page_root {
        true => crate::core::storage::page_root_template(kind),
        false => widget_template(kind, dart),
    };
    fix_node_with(v, seen, &root, dart, kept)
}

/// A new widget of the kind as the agent's views compare with: as Flutter has it (`dart`) or the builder's.
pub fn widget_template(kind: crate::core::model::Kind, dart: bool) -> serde_json::Value {
    match dart {
        true => serde_json::to_value(crate::ai::dsl::dart_template(kind)).unwrap_or_default(),
        false => serde_json::to_value(crate::widget::template(kind)).unwrap_or_default(),
    }
}

/// `fix_node`, the widget itself (not its children) completed from `template(kind)`.
pub fn fix_node_with(v: &mut serde_json::Value, seen: &mut std::collections::HashSet<u64>, template: &dyn Fn(crate::core::model::Kind) -> serde_json::Value, dart: bool, kept: &KeptBindings) -> Result<(), String> {
    crate::core::model::formats::fields_to_format_9(v);
    let kind_v = v.get("kind").cloned().ok_or("a widget has no \"kind\"")?;
    let kind: crate::core::model::Kind = serde_json::from_value(kind_v.clone()).map_err(|_| format!("unknown widget kind {kind_v}"))?;
    let given = v.get("id").and_then(|x| x.as_u64()).unwrap_or(0);
    if let Some(bindings) = v.pointer("/props/bindings").and_then(|b| b.as_object()) {
        for key in bindings.keys().filter(|k| given == 0 || !kept.contains(&(given, k.to_string()))) {
            if let Some(problem) = crate::widget::binding_problem(kind, key) {
                let label = if given == 0 { format!("{kind:?} (new)") } else { format!("{kind:?} #{given}") };
                return Err(format!("{label}: {problem}"));
            }
        }
    }
    let template = template(kind);
    // Props under the registry's names (crate::widget: fontSize, textAlign…) are set through it once the rest is
    // complete; stored names are read as they are.
    let mut names = crate::widget::agent_names(kind);
    names.extend(crate::widget::field::declared(kind).iter().map(|f| f.key.to_string()));
    let named: serde_json::Map<String, serde_json::Value> = match v.get_mut("props").and_then(|p| p.as_object_mut()) {
        Some(props) => names.iter().filter_map(|n| props.remove(n).map(|value| (n.clone(), value))).collect(),
        None => Default::default(),
    };
    fill_missing(v, &template);
    if !named.is_empty() {
        set_named_props(kind, v, named)?;
    }
    let id = v.get("id").and_then(|x| x.as_u64()).unwrap_or(0);
    if id == 0 || !seen.insert(id) {
        let n = crate::core::model::new_id();
        seen.insert(n);
        v["id"] = serde_json::json!(n);
    }
    if let Some(children) = v.get_mut("children").and_then(|c| c.as_array_mut()) {
        for c in children {
            fix_node_with(c, seen, &|kind| widget_template(kind, dart), dart, kept)?;
        }
    }
    Ok(())
}

/// Set props given under the registry's names on a widget's JSON, writing back only the fields those props are
/// stored in (anything else, even a misspelt field, stays for the unknown-field check).
pub fn set_named_props(kind: crate::core::model::Kind, v: &mut serde_json::Value, mut named: serde_json::Map<String, serde_json::Value>) -> Result<(), String> {
    let mut props: crate::core::model::WidgetProps = serde_json::from_value(v["props"].clone()).map_err(|e| format!("{kind:?}: {e}"))?;
    crate::widget::set_agent_props(kind, &mut props, &mut named).map_err(|e| format!("{kind:?}: {e}"))?;
    let stored = serde_json::to_value(&props).map_err(|e| e.to_string())?;
    for f in crate::widget::field::declared(kind) {
        if let Some(value) = props.spec.get(f.key) { v["props"]["spec"][f.key] = serde_json::json!(value); }
    }
    for field in crate::widget::spec(kind).map(|s| s.props).unwrap_or_default().iter().flat_map(|p| p.fields) {
        // Numbered spec entries ("spec.color@*": a Chart's series 2, 3…): those stored replace the widget's.
        if field.starts_with("spec.") && field.ends_with("@*") {
            let numbered = |k: &str| crate::widget::field_covers(field, &format!("spec.{k}"));
            if let Some(o) = v["props"].get_mut("spec").and_then(|s| s.as_object_mut()) {
                o.retain(|k, _| !numbered(k));
            }
            for (k, value) in stored.get("spec").and_then(|s| s.as_object()).into_iter().flatten().filter(|(k, _)| numbered(k)) {
                v["props"]["spec"][k] = value.clone();
            }
            continue;
        }
        // A spec entry's key may hold dots itself (a RadioButton's "selected.size").
        let path: Vec<&str> = match field.strip_prefix("spec.") { Some(key) => vec!["spec", key], None => field.split('.').collect() };
        let value = path.iter().try_fold(&stored, |at, k| at.get(k)).cloned();
        let (last, parents) = path.split_last().expect("a field has a name");
        match value {
            Some(value) => {
                let mut at = &mut v["props"];
                for k in parents {
                    at = &mut at[*k];
                }
                at[*last] = value;
            }
            // An entry of a map (spec "radii") the props left unset is taken out, not written as null.
            None => {
                if let Some(o) = parents.iter().try_fold(&mut v["props"], |at, k| at.get_mut(*k)).and_then(|at| at.as_object_mut()) {
                    o.remove(*last);
                }
            }
        }
    }
    Ok(())
}

/// Complete a page the agent wrote (not its widget tree: `fix_node`): what it left out from a new page, a unique id
/// for 0, a missing or repeated one (`page_ids` holds those already taken), a route from its name when it has none.
pub fn complete_page(item: &mut serde_json::Value, name: &str, page_ids: &mut std::collections::HashSet<u64>) {
    let mut template = serde_json::to_value(crate::core::model::Page::new(name)).unwrap_or_default();
    // The root is never completed from a new page's Column: a saved root (it has its id) leaves out what a new widget
    // of its kind has (crate::core::storage), fix_node completes it from that template; a new root (id 0 or none) is a new
    // page's root of its own kind (fix_page_root), as the Dart reader reads it. Only a page without a root gets the
    // new page's.
    if item.get("root").is_some_and(|r| r.is_object()) {
        template.as_object_mut().map(|o| o.remove("root"));
    }
    fill_missing(item, &template);
    let id = item.get("id").and_then(|x| x.as_u64()).unwrap_or(0);
    if id == 0 || !page_ids.insert(id) {
        let n = crate::core::model::new_id();
        page_ids.insert(n);
        item["id"] = serde_json::json!(n);
    }
    if item.get("route").and_then(|x| x.as_str()).unwrap_or("").is_empty() {
        let mut r = name.replace(' ', "");
        if let Some(f) = r.get(..1) {
            r = f.to_lowercase() + &r[1..];
        }
        item["route"] = serde_json::json!(format!("/{r}"));
    }
}

/// The known name nearest to `name`, when it is close enough to be a typo.
pub fn closest<'a>(name: &str, known: &'a [String]) -> Option<&'a String> {
    fn plain(s: &str) -> String { s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect() }
    fn distance(a: &str, b: &str) -> usize {
        let b: Vec<char> = b.chars().collect();
        let mut row: Vec<usize> = (0..=b.len()).collect();
        for (i, ca) in a.chars().enumerate() {
            let mut prev = row[0];
            row[0] = i + 1;
            for j in 0..b.len() {
                let cur = row[j + 1];
                row[j + 1] = (prev + usize::from(ca != b[j])).min(row[j] + 1).min(cur + 1);
                prev = cur;
            }
        }
        row[b.len()]
    }
    let name = plain(name);
    known.iter().map(|k| (distance(&name, &plain(k)), k)).filter(|(d, _)| *d <= 2.max(name.len() / 4)).min_by_key(|(d, _)| *d).map(|(_, k)| k)
}
