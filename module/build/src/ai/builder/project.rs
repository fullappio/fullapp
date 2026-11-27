#![allow(unused_imports)]
use super::*;
use egui::{vec2, Color32, RichText, Stroke, Ui};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub fn project_dir(local: &LocalRun, editor: &Editor) -> PathBuf {
    if local.export_dir.is_empty() {
        crate::run::localrun::project_folder(&editor.project, editor.path.as_deref())
    } else {
        PathBuf::from(&local.export_dir)
    }
}

pub const PROJECT_FILE: &str = "fullapp/project.json";

pub fn write_project_file(dir: &Path, p: &crate::core::model::Project) -> Option<String> {
    let text = crate::core::model::project_to_json(p);
    let path = dir.join(PROJECT_FILE);
    std::fs::create_dir_all(path.parent()?).ok()?;
    std::fs::write(&path, &text).ok()?;
    std::fs::write(path.with_file_name(KNOWN_ISSUES_FILE), known_issues_text(p)).ok()?;
    record_media_project(&path);
    std::fs::write(dir.join("fullapp/README.md"), PROJECT_README).ok()?;
    crate::ai::dsl::workspace::write_files(dir, p).ok()?;
    Some(crate::run::localrun::podfile_hash(text.as_bytes()))
}

pub(crate) const PROJECT_README: &str = "# project.json\n\n\
This is the FullApp builder's project: every page, component, widget, app state value, data type and setting the\n\
person sees in the builder. Edit it to build what they ask, then FullApp loads it back into the builder and\n\
regenerates the Flutter code under lib/ from it.\n\n\
- `pages[]`: `id`, `name`, `route` (\"/myPage\"), `root` (the page's widget tree). `initial_page` is the start page id.\n\
- A widget: `{ \"id\": 0, \"kind\": \"Column\", \"name\": \"\", \"props\": { ... }, \"children\": [ ... ] }`. `kind` is a\n\
  widget name as used in the file (Column, Row, Container, Card, Stack, ListView, GridView, Text, Image, Icon, Button,\n\
  IconButton, TextField, Checkbox, Switch, DropDown, ChoiceChips, Calendar, ListTile, Divider, Spacer…). Copy the\n\
  shape of an existing widget of the same kind; props you leave out get their defaults. Each widget in the file lists\n\
  only what differs from a new widget of its kind (and always its `id`, `kind` and `children`).\n\
- Use `\"id\": 0` for new pages and widgets: FullApp gives them unique ids.\n\
- Colours: `{\"Theme\": \"Primary\"}` (a theme colour name from `theme`), `{\"Custom\": [r, g, b, a]}` or `{\"Hex\": \"#FF5722\"}`.\n\
  In the props of a Text (and the kinds get_schema describes), a colour is simply \"Primary\" or \"#FF5722\".\n\
- `custom_code[]`: the custom actions, functions and widgets (`name`, `category`, `source`: Dart). Their code is\n\
  standard Flutter, as the exported app is: `AppState.instance.value`, `context.appColors.primary`,\n\
  `context.appTextStyles.bodyMedium`, `AppLocalizations.of(context)!.name`, `ElevatedButton`, imports from '/core/'.\n\
  Never FlutterFlow's names (FFAppState, FlutterFlowTheme, FFButtonWidget, '/flutter_flow/'): the diagnostics list them.\n\
- Keep what is there: change or add, don't rebuild the project from scratch.\n\
- Check the file with the command in AGENTS.md before you finish.\n";

use crate::core::storage::fill_missing;
use crate::editor::Editor;
use crate::run::localrun::LocalRun;

pub fn compact_node(n: &crate::core::model::Node) -> serde_json::Value {
    compact_node_with(n, &crate::core::storage::template_value(n.kind), &crate::widget::template(n.kind), &compact_node)
}

pub fn compact_node_dart(n: &crate::core::model::Node) -> serde_json::Value {
    let fresh = crate::ai::dsl::dart_template(n.kind);
    let template = serde_json::to_value(&fresh).unwrap_or_default();
    compact_node_with(n, &template, &fresh, &compact_node_dart)
}

pub fn compact_page_root_dart(n: &crate::core::model::Node) -> serde_json::Value {
    compact_node_with(n, &crate::core::storage::page_root_template(n.kind), &crate::widget::template(n.kind), &compact_node_dart)
}

pub fn compact_page_root(n: &crate::core::model::Node) -> serde_json::Value {
    compact_node_with(n, &crate::core::storage::page_root_template(n.kind), &crate::widget::template(n.kind), &compact_node)
}

pub(crate) fn compact_node_with(n: &crate::core::model::Node, template: &serde_json::Value, fresh: &crate::core::model::Node, child: &dyn Fn(&crate::core::model::Node) -> serde_json::Value) -> serde_json::Value {
    let mut v = serde_json::to_value(n).unwrap_or_default();
    crate::core::storage::compact_own_with(&mut v, template);
    if crate::widget::spec(n.kind).is_some() {
        let mut props = v.get("props").and_then(|p| p.as_object()).cloned().unwrap_or_default();
        crate::widget::agent_props_with(n, fresh, &mut props);
        match props.is_empty() {
            true => { v.as_object_mut().map(|o| o.remove("props")); }
            false => v["props"] = serde_json::Value::Object(props),
        }
    }
    let template_children = crate::core::storage::template_value(n.kind).get("children").and_then(|c| c.as_array()).is_some_and(|c| !c.is_empty());
    match n.children.is_empty() {
        true if template_children => v["children"] = serde_json::json!([]),
        true => {}
        false => v["children"] = serde_json::Value::Array(n.children.iter().map(child).collect()),
    }
    v
}

pub(crate) fn fix_node(v: &mut serde_json::Value, seen: &mut std::collections::HashSet<u64>) -> Result<(), String> {
    fix_tree(v, seen, false, false, &KeptBindings::new())
}

pub(crate) fn fix_page_root(v: &mut serde_json::Value, seen: &mut std::collections::HashSet<u64>) -> Result<(), String> {
    fix_tree(v, seen, true, false, &KeptBindings::new())
}

pub(crate) type KeptBindings = std::collections::HashSet<(u64, String)>;

pub(crate) fn kept_bindings(p: &crate::core::model::Project) -> KeptBindings {
    let mut kept = KeptBindings::new();
    for (owner, _, n, key, _) in binding_issues(p) {
        kept.insert((if n == 0 { owner } else { n }, key));
    }
    kept
}

pub(crate) fn binding_issues(p: &crate::core::model::Project) -> Vec<(u64, String, u64, String, String)> {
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

pub(crate) const PAGE_BINDING: &str = "background";

pub(crate) fn page_binding_problem(key: &str) -> String {
    format!("bindings: a page has no binding '{key}', it would do nothing; a page binds only '{PAGE_BINDING}' (its background colour), a widget's binding is on the widget")
}

pub(crate) fn fix_tree(v: &mut serde_json::Value, seen: &mut std::collections::HashSet<u64>, page_root: bool, dart: bool, kept: &KeptBindings) -> Result<(), String> {
    let root = |kind| match page_root {
        true => crate::core::storage::page_root_template(kind),
        false => widget_template(kind, dart),
    };
    fix_node_with(v, seen, &root, dart, kept)
}

pub(crate) fn widget_template(kind: crate::core::model::Kind, dart: bool) -> serde_json::Value {
    match dart {
        true => serde_json::to_value(crate::ai::dsl::dart_template(kind)).unwrap_or_default(),
        false => serde_json::to_value(crate::widget::template(kind)).unwrap_or_default(),
    }
}

pub(crate) fn fix_node_with(v: &mut serde_json::Value, seen: &mut std::collections::HashSet<u64>, template: &dyn Fn(crate::core::model::Kind) -> serde_json::Value, dart: bool, kept: &KeptBindings) -> Result<(), String> {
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

pub(crate) fn set_named_props(kind: crate::core::model::Kind, v: &mut serde_json::Value, mut named: serde_json::Map<String, serde_json::Value>) -> Result<(), String> {
    let mut props: crate::core::model::WidgetProps = serde_json::from_value(v["props"].clone()).map_err(|e| format!("{kind:?}: {e}"))?;
    crate::widget::set_agent_props(kind, &mut props, &mut named).map_err(|e| format!("{kind:?}: {e}"))?;
    let stored = serde_json::to_value(&props).map_err(|e| e.to_string())?;
    for f in crate::widget::field::declared(kind) {
        if let Some(value) = props.spec.get(f.key) { v["props"]["spec"][f.key] = serde_json::json!(value); }
    }
    for field in crate::widget::spec(kind).map(|s| s.props).unwrap_or_default().iter().flat_map(|p| p.fields) {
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
            None => {
                if let Some(o) = parents.iter().try_fold(&mut v["props"], |at, k| at.get_mut(*k)).and_then(|at| at.as_object_mut()) {
                    o.remove(*last);
                }
            }
        }
    }
    Ok(())
}

pub fn load_agent_project(text: &str, current: &crate::core::model::Project) -> Result<crate::core::model::Project, String> {
    load_agent_project_checked(text, current).map(|(p, _)| p)
}

pub const KNOWN_ISSUES_FILE: &str = "known-issues.txt";

pub(crate) const MEDIA_PROJECT_FILE: &str = ".project-file";

pub(crate) fn record_media_project(agent_file: &Path) {
    let file = agent_file.with_file_name(MEDIA_PROJECT_FILE);
    match crate::render::media::project_file().and_then(|f| std::fs::canonicalize(f).ok()) {
        Some(project) => { let _ = std::fs::write(file, project.display().to_string()); }
        None => { let _ = std::fs::remove_file(file); }
    }
}

pub(crate) fn use_media_project(known_issues: &Path) {
    if let Ok(recorded) = std::fs::read_to_string(known_issues.with_file_name(MEDIA_PROJECT_FILE)) {
        let project = PathBuf::from(recorded.trim());
        if project.exists() {
            crate::render::media::set_project_file(Some(&project));
        }
    }
}

pub fn note_custom_code_errors(dir: &Path, base_project: &crate::core::model::Project) {
    if crate::editor::code::check::has_dart_code(base_project) {
        let file = dir.join(PROJECT_FILE);
        if crate::editor::code::check::check_for_agent(base_project, &file).is_none() && !crate::editor::code::check::known_errors(base_project).is_empty() {
            let _ = std::fs::write(file.with_file_name(KNOWN_ISSUES_FILE), known_issues_text(base_project));
        }
    }
}

pub(crate) const KNOWN_WARNING: &str = "(warning) ";

pub(crate) fn known_issues_text(p: &crate::core::model::Project) -> String {
    let (errors, warnings) = check_problems(p);
    errors.into_iter().chain(warnings.into_iter().map(|w| format!("{KNOWN_WARNING}{w}"))).collect::<Vec<_>>().join("\n")
}

pub(crate) fn check_problems(p: &crate::core::model::Project) -> (Vec<String>, Vec<String>) {
    let (mut errors, mut warnings) = (vec![], vec![]);
    for d in crate::core::diagnostics::of_project(p) {
        match d.severity {
            crate::core::diagnostics::Severity::Error => errors.push(crate::core::diagnostics::describe(p, &d)),
            crate::core::diagnostics::Severity::Warning => warnings.push(crate::core::diagnostics::describe(p, &d)),
            crate::core::diagnostics::Severity::Suggestion => {}
        }
    }
    let (practice_errors, practice_warnings) = crate::setting::project_setup::best_practice::rules::report(p);
    errors.extend(practice_errors);
    warnings.extend(practice_warnings);
    (errors, warnings)
}

pub fn check_report(file: &Path) -> (bool, String) {
    let text = match std::fs::read_to_string(file) {
        Ok(text) => text,
        Err(e) => return (false, format!("ERROR: can't read {}: {e}", file.display())),
    };
    let base = crate::core::model::project_from_json(&text).unwrap_or_else(|_| crate::core::model::Project::blank("Check"));
    let (p, unknown) = match load_agent_project_checked(&text, &base) {
        Ok(loaded) => loaded,
        Err(e) => return (false, format!("ERROR: {e}")),
    };
    let note = crate::editor::code::check::check_for_agent(&p, file);
    let (ok, mut report) = project_report(&p, unknown, &file.with_file_name(KNOWN_ISSUES_FILE));
    if let Some(note) = note {
        report.push_str(&format!("\n{note}"));
    }
    (ok, report)
}

pub fn project_report(p: &crate::core::model::Project, unknown: Vec<String>, known_issues: &Path) -> (bool, String) {
    let known: std::collections::HashSet<String> = std::fs::read_to_string(known_issues).unwrap_or_default().lines().map(str::to_string).collect();
    use_media_project(known_issues);
    let (errors, warnings) = check_problems(p);
    let (before, errors): (Vec<String>, Vec<String>) = errors.into_iter().partition(|e| known.contains(e));
    let (warned_before, warnings): (Vec<String>, Vec<String>) = warnings.into_iter().partition(|w| known.contains(&format!("{KNOWN_WARNING}{w}")));
    let dead: std::collections::HashSet<String> = binding_issues(p).into_iter().map(|(owner, _, node, _, message)| {
        crate::core::diagnostics::describe(p, &crate::core::diagnostics::Diagnostic { severity: crate::core::diagnostics::Severity::Warning, message, at: Some((owner, node)), blocks_export: false, file: None })
    }).collect();
    let (added, warnings): (Vec<String>, Vec<String>) = warnings.into_iter().partition(|w| dead.contains(w));
    let errors: Vec<String> = unknown.into_iter().chain(added).chain(errors).collect();
    let widgets: usize = p.pages.iter().map(|pg| { let mut n = 0; pg.root.walk(&mut |_| n += 1); n }).sum();
    let mut out = if errors.is_empty() {
        format!("OK: {} pages, {} widgets, {} generated files", p.pages.len(), widgets, crate::export::codegen::all_files(p).len())
    } else {
        format!("ERROR: {} problem{} to fix:\n{}", errors.len(), if errors.len() == 1 { "" } else { "s" }, errors.iter().map(|e| format!("- {e}")).collect::<Vec<_>>().join("\n"))
    };
    if !warnings.is_empty() {
        out.push_str(&format!("\nWarnings (not blocking):\n{}", warnings.iter().map(|w| format!("- {w}")).collect::<Vec<_>>().join("\n")));
    }
    if !warned_before.is_empty() {
        let n = warned_before.len();
        out.push_str(&format!("\n{n} warning{} already there before this change, not listed (fullapp/known-issues.txt)", if n == 1 { "" } else { "s" }));
    }
    if !before.is_empty() {
        out.push_str(&format!("\nAlready there before this change (leave them unless the person asks):\n{}", before.iter().map(|b| format!("- {b}")).collect::<Vec<_>>().join("\n")));
    }
    (errors.is_empty(), out)
}

pub(crate) fn complete_page(item: &mut serde_json::Value, name: &str, page_ids: &mut std::collections::HashSet<u64>) {
    let mut template = serde_json::to_value(crate::core::model::Page::new(name)).unwrap_or_default();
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

pub fn load_agent_project_checked(text: &str, current: &crate::core::model::Project) -> Result<(crate::core::model::Project, Vec<String>), String> {
    let mut v: serde_json::Value = serde_json::from_str(text).map_err(|e| format!("project.json isn't valid JSON: {e}"))?;
    crate::widget::normalize_hex_colors(&mut v);
    crate::core::model::upgrade_keeping_trees(&mut v)?;
    let cur = serde_json::to_value(current).map_err(|e| e.to_string())?;
    fill_missing(&mut v, &cur);
    let mut seen = std::collections::HashSet::new();
    let mut page_ids = std::collections::HashSet::new();
    let kept = kept_bindings(current);
    for list in ["pages", "components"] {
        if let Some(items) = v.get_mut(list).and_then(|x| x.as_array_mut()) {
            for item in items.iter_mut() {
                let name = item.get("name").and_then(|x| x.as_str()).unwrap_or("Page").to_string();
                let new_root = list == "pages" && item.pointer("/root/id").and_then(|id| id.as_u64()).unwrap_or(0) == 0;
                if list == "pages" {
                    complete_page(item, &name, &mut page_ids);
                } else if item.get("id").and_then(|x| x.as_u64()).unwrap_or(0) == 0 {
                    item["id"] = serde_json::json!(crate::core::model::new_id());
                }
                let id = item.get("id").and_then(|x| x.as_u64()).unwrap_or(0);
                let page_bindings = item.get("bindings").and_then(|b| b.as_object()).filter(|_| list == "pages");
                if let Some(key) = page_bindings.into_iter().flat_map(|b| b.keys()).find(|k| *k != PAGE_BINDING && !kept.contains(&(id, k.to_string()))) {
                    return Err(format!("{name}: {}", page_binding_problem(key)));
                }
                let root = item.get_mut("root").ok_or_else(|| format!("{name} has no \"root\" widget"))?;
                fix_tree(root, &mut seen, new_root, false, &kept).map_err(|e| format!("{name}: {e}"))?;
            }
        }
    }
    let (mut p, unknown) = crate::core::model::project_from_full_value_listing_unknown(v).map_err(|e| format!("project.json doesn't match the builder's format: {e}"))?;
    if p.pages.is_empty() {
        return Err("project.json has no pages left".into());
    }
    if !p.pages.iter().any(|pg| pg.id == p.initial_page) {
        p.initial_page = if p.pages.iter().any(|pg| pg.id == current.initial_page) { current.initial_page } else { p.pages[0].id };
    }
    p.settings = current.settings.clone();
    p.package_name = current.package_name.clone();
    crate::export::codegen::custom_rewrite::upgrade_project(&mut p);
    let unknown = unknown.iter().map(|path| unknown_field_message(&p, path)).collect();
    Ok((p, unknown))
}

pub(crate) fn unknown_field_message(p: &crate::core::model::Project, path: &str) -> String {
    let parts: Vec<&str> = path.split('.').collect();
    let field = parts.last().copied().unwrap_or(path);
    let root = match (parts.first().copied(), parts.get(1).and_then(|i| i.parse::<usize>().ok())) {
        (Some("pages"), Some(i)) => p.pages.get(i).map(|pg| (pg.name.as_str(), &pg.root)),
        (Some("components"), Some(i)) => p.components.get(i).map(|c| (c.name.as_str(), &c.root)),
        _ => None,
    };
    let Some((owner, mut node)) = root.filter(|_| parts.get(2) == Some(&"root")) else {
        return format!("\"{path}\" doesn't exist in the project format and was ignored.");
    };
    let mut rest = &parts[3..];
    while let ["children", i, tail @ ..] = rest {
        match i.parse::<usize>().ok().and_then(|i| node.children.get(i)) {
            Some(child) => { node = child; rest = tail; }
            None => break,
        }
    }
    let known: Vec<String> = match rest.first() {
        Some(&"props") => serde_json::to_value(&node.props).ok().and_then(|v| v.as_object().map(|o| o.keys().cloned().collect())).unwrap_or_default(),
        _ => serde_json::to_value(node).ok().and_then(|v| v.as_object().map(|o| o.keys().cloned().collect())).unwrap_or_default(),
    };
    let suggestion = closest(field, &known).map(|k| format!("; did you mean \"{k}\"?")).unwrap_or_else(|| ".".into());
    format!("{owner} › {:?} #{}: \"{field}\" doesn't exist and was ignored{suggestion}", node.kind, node.id)
}

pub(crate) fn closest<'a>(name: &str, known: &'a [String]) -> Option<&'a String> {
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

pub fn project_diff(a: &crate::core::model::Project, b: &crate::core::model::Project) -> String {
    let added: Vec<&str> = b.pages.iter().filter(|p| !a.pages.iter().any(|q| q.id == p.id)).map(|p| p.name.as_str()).collect();
    let removed: Vec<&str> = a.pages.iter().filter(|p| !b.pages.iter().any(|q| q.id == p.id)).map(|p| p.name.as_str()).collect();
    let changed: Vec<&str> = b.pages.iter().filter(|p| a.pages.iter().any(|q| q.id == p.id && q != *p)).map(|p| p.name.as_str()).collect();
    let mut parts = vec![];
    if !added.is_empty() {
        parts.push(format!("added {}", added.join(", ")));
    }
    if !changed.is_empty() {
        parts.push(format!("changed {}", changed.join(", ")));
    }
    if !removed.is_empty() {
        parts.push(format!("removed {}", removed.join(", ")));
    }
    if a.app_state != b.app_state {
        parts.push("app state".into());
    }
    if a.components != b.components {
        parts.push("components".into());
    }
    if a.data_types != b.data_types {
        parts.push("data types".into());
    }
    let (va, vb) = (serde_json::to_value(a).unwrap_or_default(), serde_json::to_value(b).unwrap_or_default());
    let empty = serde_json::Map::new();
    let (oa, ob) = (va.as_object().unwrap_or(&empty), vb.as_object().unwrap_or(&empty));
    let mut keys: Vec<&String> = oa.keys().chain(ob.keys()).filter(|k| !["pages", "components", "app_state", "data_types"].contains(&k.as_str())).collect();
    keys.sort();
    keys.dedup();
    for k in keys {
        let (x, y) = (oa.get(k), ob.get(k));
        if x == y {
            continue;
        }
        let scalar = |v: Option<&serde_json::Value>| v.filter(|v| !v.is_object() && !v.is_array()).map(|v| v.as_str().map(str::to_string).unwrap_or_else(|| v.to_string()));
        match (scalar(x), scalar(y)) {
            (Some(x), Some(y)) if x.chars().count() + y.chars().count() < 60 => parts.push(format!("{k}: {x} → {y}")),
            _ => parts.push(k.clone()),
        }
    }
    if parts.is_empty() { "settings".into() } else { parts.join("; ") }
}
