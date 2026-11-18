//! Project format 5 (docs/phase4/props_par_type.md): a widget keeps only its kind's stored fields (`own_fields`). These
//! tests check that no code of a kind reads another field, that older files read the same project, and that a
//! widget in memory holds only its kind's groups.

use crate::model::*;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

fn golden_files() -> Vec<std::path::PathBuf> {
    let mut files: Vec<_> = ["golden/projects", "golden/format2", "golden/format3", "golden/format4"].iter()
        .flat_map(|d| std::fs::read_dir(d).unwrap().flatten().map(|e| e.path())).filter(|p| p.extension().is_some_and(|e| e == "json")).collect();
    files.sort();
    files
}

fn size(n: &Node) -> usize {
    1 + n.children.iter().map(size).sum::<usize>()
}

fn each_json_widget(v: &Value, f: &mut impl FnMut(&Value)) {
    fn walk(v: &Value, f: &mut impl FnMut(&Value)) {
        f(v);
        v.get("children").and_then(|c| c.as_array()).into_iter().flatten().for_each(|c| walk(c, f));
    }
    for list in ["pages", "components"] {
        for item in v[list].as_array().into_iter().flatten() {
            walk(&item["root"], f);
        }
    }
}

/// What a widget gives the rest of the app: its code, its problems, its registry props and its layout (the exact
/// canvas's boxes with what they paint).
fn signature(project: &Project, rt: &crate::render::Runtime, ctx: &egui::Context, n: &Node) -> String {
    use crate::layout::{BuildCx, Constraints, Edges, Media, Mode, Platform, Size};
    let mut out = crate::codegen::widget_code(project, n);
    if let Some(spec) = super::spec(n.kind) {
        out.push_str(&format!("{:?}", (spec.rules)(project, n)));
        for p in spec.props {
            out.push_str(&format!("\n{}={}", p.name, (p.get)(&n.props)));
        }
    }
    let engine = crate::layout::text::fixed::FixedTextEngine;
    let media = Media { size: Size::new(390.0, 844.0), padding: Edges::ZERO, text_scale: 1.0 };
    let mut cx = BuildCx::new(project, rt, media, Platform::Android, Mode::Exact, false, &engine, ctx.clone());
    if let Some(root) = crate::layout::wrap::node(&mut cx, n, false) {
        crate::layout::layout_root(&mut cx.tree, root, Constraints::loose(Size::new(390.0, 844.0)));
        out.push_str(&format!("{:?}{:?}", cx.tree.nodes, cx.tree.errors));
    }
    out
}

/// Every stored field and spec entry that isn't a kind's own (`own_fields`), set on widgets of the kind (a new one
/// and those of the test projects) to the values other widgets of the test projects give it, changes nothing the
/// widget gives the app: no code of the kind reads it, so format 5 can leave it out.
#[test]
fn a_kind_reads_only_its_own_fields() {
    // The values each field and spec entry takes in the test files (as saved: a format-1 file has every field).
    let mut pool: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    let mut add = |key: String, v: &Value| {
        let values = pool.entry(key).or_default();
        if values.len() < 3 && !values.contains(v) { values.push(v.clone()); }
    };
    for f in golden_files() {
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        each_json_widget(&v, &mut |w| {
            for (k, val) in w["props"].as_object().into_iter().flatten() {
                if k == "spec" {
                    val.as_object().into_iter().flatten().for_each(|(key, val)| add(format!("spec.{key}"), val));
                } else {
                    add(k.clone(), val);
                }
            }
        });
    }
    // Widgets of each kind: a new one, then up to three of the test projects (small enough to build quickly).
    let mut projects = vec![crate::codegen::kitchen_sink()];
    projects.extend(golden_files().iter().filter(|f| f.starts_with("golden/projects")).map(|f| project_from_json(&std::fs::read_to_string(f).unwrap()).unwrap()));
    let blank = Project::blank("Fields");
    let ctx = egui::Context::default();
    crate::media::set_offline(&ctx);
    let mut read: BTreeSet<String> = BTreeSet::new();
    for spec in super::ALL.iter() {
        let kind = spec.kind;
        let own = super::own_fields(kind);
        let mut samples: Vec<(&Project, Node)> = vec![(&blank, super::template(kind))];
        for p in &projects {
            for root in p.pages.iter().map(|pg| &pg.root).chain(p.components.iter().map(|c| &c.root)) {
                fn find<'a>(n: &'a Node, kind: Kind, out: &mut Vec<&'a Node>) {
                    if n.kind == kind && out.len() < 3 { out.push(n); }
                    n.children.iter().for_each(|c| find(c, kind, out));
                }
                let mut found = vec![];
                find(root, kind, &mut found);
                for n in found {
                    if samples.iter().filter(|(q, _)| !std::ptr::eq(*q, &blank)).count() < 3 && size(n) < 40 {
                        samples.push((p, n.clone()));
                    }
                }
            }
        }
        for (p, n) in samples {
            let rt = crate::canvas::editor_runtime(p);
            let mut before = signature(p, &rt, &ctx, &n);
            let props = serde_json::to_value(&n.props).unwrap();
            for (field, values) in &pool {
                let foreign = match field.strip_prefix("spec.") { Some(key) => !own.has_spec(key), None => !own.has(field) };
                if !foreign || read.contains(&format!("{kind:?} {field}")) { continue; }
                // The test files' values, then one made from the widget's own (another number, the other boolean, a
                // longer text): a field the files never change is tried too.
                let current = match field.strip_prefix("spec.") { Some(key) => props["spec"].get(key).cloned(), None => props.get(field).cloned() };
                let made = match &current {
                    Some(Value::Bool(b)) => Some(Value::Bool(!b)),
                    Some(Value::Number(n)) if n.is_u64() => Some(Value::from(n.as_u64().unwrap_or(0) + 3)),
                    Some(Value::Number(n)) => Some(Value::from(n.as_f64().unwrap_or(0.0) + 3.5)),
                    Some(Value::String(t)) => Some(Value::from(format!("{t}x7"))),
                    _ => None,
                };
                for value in values.iter().chain(made.iter()) {
                    let mut changed = props.clone();
                    match field.strip_prefix("spec.") {
                        Some(key) => { changed["spec"][key] = value.clone(); }
                        None => { changed[field] = value.clone(); }
                    }
                    let Ok(changed) = serde_json::from_value::<Props>(changed) else { continue };
                    let mut m = n.clone();
                    m.props = changed;
                    // A file loaded in the background (a Lottie's) changes the widget between two calls: compared again
                    // once the widget itself gives the same twice.
                    let mut differs = signature(p, &rt, &ctx, &m) != before;
                    for _ in 0..20 {
                        if !differs { break; }
                        let again = signature(p, &rt, &ctx, &n);
                        if again == before { break; }
                        before = again;
                        std::thread::sleep(std::time::Duration::from_millis(50));
                        differs = signature(p, &rt, &ctx, &m) != before;
                    }
                    if differs {
                        read.insert(format!("{kind:?} {field}"));
                        break;
                    }
                }
            }
        }
    }
    assert!(read.is_empty(), "fields read by kinds that don't own them (add them to the kind's `stored`):\n{}", read.into_iter().collect::<Vec<_>>().join("\n"));
}

/// The parts a widget paints itself (`widgets::paint_part`) read its props when painted, after the layout the test
/// above compares: the fields they read (read in their `paint`) are the kind's own.
#[test]
fn painted_parts_read_their_kinds_fields() {
    let read: &[(&[Kind], &[&str])] = &[
        (&[Kind::ListTile, Kind::SlidableListTile], &["color", "icon", "spec"]),
        (&[Kind::Checkbox, Kind::CheckboxListTile, Kind::Switch, Kind::SwitchListTile], &["checked", "color", "form"]),
        (&[Kind::RadioButton], &["form", "options"]),
        (&[Kind::Slider], &["color", "form", "max", "min", "value"]),
        (&[Kind::RatingBar], &["color", "icon", "icon_size", "value"]),
        (&[Kind::CountController], &["form"]),
        (&[Kind::CheckboxGroup], &["options"]),
        (&[Kind::PinCode], &["color", "columns", "font_size"]),
        (&[Kind::Signature], &["color", "fill"]),
    ];
    for (kinds, fields) in read {
        for kind in *kinds {
            for f in *fields {
                assert!(super::own_fields(*kind).has(f), "{kind:?} paints with {f}, which isn't its own");
            }
        }
    }
}

/// Prints, for each widget module, the stored fields its code reads (`p.<field>`, `props.<field>`) that aren't the own
/// fields of every kind the module describes: to read by hand (a read under a condition on another field escapes
/// `a_kind_reads_only_its_own_fields`; a module's helper may serve another kind). `cargo test module_reads -- --ignored --nocapture`
#[test]
#[ignore = "audit for docs/phase4/props_par_type.md (--nocapture)"]
fn module_reads() {
    let fields: Vec<String> = serde_json::to_value(Props::default()).unwrap().as_object().unwrap().keys().cloned().collect();
    for entry in std::fs::read_dir("src/widgets").unwrap().flatten() {
        let path = entry.path();
        let text = std::fs::read_to_string(&path).unwrap();
        let code = text.split("#[cfg(test)]").next().unwrap_or(&text);
        let kinds: Vec<Kind> = super::ALL.iter().filter(|s| code.contains(&format!("kind: Kind::{:?},", s.kind)) || code.contains(&format!("kind: crate::model::Kind::{:?},", s.kind))).map(|s| s.kind).collect();
        if kinds.is_empty() { continue; }
        let mut out = vec![];
        for f in &fields {
            let used = [format!("p.{f}"), format!("props.{f}")].iter().any(|pat| code.match_indices(pat.as_str()).any(|(i, _)| !code[i + pat.len()..].starts_with(|c: char| c.is_alphanumeric() || c == '_') && !code[..i].ends_with(|c: char| c.is_alphanumeric() || c == '_')));
            if used && kinds.iter().any(|k| !super::own_fields(*k).has(f)) {
                out.push(format!("{f} ({})", kinds.iter().filter(|k| !super::own_fields(**k).has(f)).map(|k| format!("{k:?}")).collect::<Vec<_>>().join(", ")));
            }
        }
        if !out.is_empty() { println!("{}: {}", path.file_name().unwrap().to_string_lossy(), out.join("; ")); }
    }
}

/// Projects saved before tabs, spans, table headers and slidable actions were widgets kept them in fields of the
/// parent (`options`, a tile's `icon` / `color`): read from a file of format 1, they still become those widgets when the
/// project opens (`extra::upgrade_*`, after the format steps): the format step keeps the fields these readers need.
#[test]
fn old_fields_read_when_opening_survive_the_format_step() {
    let mut p = Project::blank("Old");
    let mut bar = Node::new(Kind::TabBar);
    bar.children.clear();
    bar.props.options = vec!["News".into(), "Sport".into()];
    let mut rich = Node::new(Kind::RichText);
    rich.children.clear();
    rich.props.options = vec!["Hello ".into(), "world".into()];
    rich.props.color = ColorRef::theme("Secondary");
    let mut table = Node::new(Kind::PaginatedDataTable);
    table.children.clear();
    table.props.options = vec!["Name".into(), "Age".into(), "City".into()];
    let mut tile = Node::new(Kind::SlidableListTile);
    tile.children.clear();
    tile.props.icon = "delete".into();
    tile.props.color = ColorRef::theme("Error");
    p.pages[0].root.children = vec![bar, rich, table, tile];
    // A format-1 file: every widget whole, no format number.
    let mut v = serde_json::to_value(&p).unwrap();
    v.as_object_mut().unwrap().remove("format_version");
    let mut read = project_from_json(&v.to_string()).unwrap();
    crate::extra::upgrade_rich_text_spans(&mut read);
    crate::extra::upgrade_tab_bars(&mut read);
    crate::extra::upgrade_data_tables(&mut read);
    crate::extra::upgrade_slidable_tiles(&mut read);
    let kids = &read.pages[0].root.children;
    let tabs: Vec<&str> = kids[0].children.iter().filter(|c| c.kind == Kind::Tab).map(|c| c.props.text.as_str()).collect();
    assert_eq!(tabs, ["News", "Sport"]);
    assert_eq!(kids[1].children.iter().map(|c| c.props.text.as_str()).collect::<Vec<_>>(), ["Hello ", "world"]);
    assert_eq!(kids[1].children[1].props.color, ColorRef::theme("Secondary"));
    let headers: Vec<&str> = kids[2].children.iter().filter(|c| c.kind == Kind::DataTableHeader).map(|c| c.children[0].props.text.as_str()).collect();
    assert_eq!(headers, ["Name", "Age", "City"]);
    assert_eq!((kids[3].children[0].props.icon.as_str(), &kids[3].children[0].props.color), ("delete", &ColorRef::theme("Error")));
}

/// After reading any test file, a widget holds no field of another kind (`own_fields`) that differs from a new widget
/// of its kind, and none of the groups (`Own`) it doesn't own is allocated.
#[test]
fn widgets_read_hold_only_their_kinds_fields() {
    for f in golden_files() {
        let p = project_from_json(&std::fs::read_to_string(&f).unwrap()).unwrap();
        for root in p.pages.iter().map(|pg| &pg.root).chain(p.components.iter().map(|c| &c.root)) {
            fn check(n: &Node, f: &std::path::Path) {
                let own = super::own_fields(n.kind);
                let props = serde_json::to_value(&n.props).unwrap();
                let fresh = serde_json::to_value(&super::template(n.kind).props).unwrap();
                for (k, v) in props.as_object().unwrap() {
                    assert!(own.has(k) || fresh.get(k) == Some(v), "{f:?}: {:?} #{} holds {k} of another kind", n.kind, n.id);
                }
                for (k, _) in props["spec"].as_object().into_iter().flatten() {
                    assert!(own.has_spec(k), "{f:?}: {:?} #{} holds spec {k} of another kind", n.kind, n.id);
                }
                let groups = [("form", n.props.form.is_set()), ("chips", n.props.chips.is_set()), ("data_table", n.props.data_table.is_set()),
                    ("tab_bar", n.props.tab_bar.is_set()), ("list_tile", n.props.list_tile.is_set()), ("shader", n.props.shader.is_set()),
                    ("button", n.props.button.is_set()), ("text_field", n.props.text_field.is_set()), ("list_view", n.props.list_view.is_set()),
                    ("page_view", n.props.page_view.is_set()), ("container", n.props.container.is_set())];
                for (g, set) in groups {
                    assert!(!set || own.has(g), "{f:?}: {:?} #{} has the group {g} allocated", n.kind, n.id);
                }
                n.children.iter().for_each(|c| check(c, f));
            }
            check(root, &f);
        }
    }
}

/// The format step changes nothing the app shows (docs/phase4/props_par_type.md): every test file read with it and
/// without it gives the same export (every file), and each widget the same code, problems, registry props, common fields
/// and layout. Saved again, the project reads back the same, and saving it twice gives the same bytes.
#[test]
fn the_props_step_changes_nothing_the_app_shows() {
    let ctx = egui::Context::default();
    crate::media::set_offline(&ctx);
    for f in golden_files() {
        let text = std::fs::read_to_string(&f).unwrap();
        let new = project_from_json(&text).unwrap();
        crate::model::SKIP_PROPS_STEP.with(|s| s.set(true));
        let old = project_from_json(&text);
        crate::model::SKIP_PROPS_STEP.with(|s| s.set(false));
        let old = old.unwrap();
        let files = |p: &Project| crate::codegen::all_files(p).into_iter().map(|c| (c.path, c.text)).collect::<Vec<_>>();
        assert!(files(&old) == files(&new), "{f:?}: the export changed");
        let (rt_old, rt_new) = (crate::canvas::editor_runtime(&old), crate::canvas::editor_runtime(&new));
        let common = |n: &Node| {
            let v = serde_json::to_value(&n.props).unwrap();
            super::COMMON_FIELDS.iter().map(|k| v.get(*k).cloned()).collect::<Vec<_>>()
        };
        fn pairs<'a>(a: &'a Node, b: &'a Node, out: &mut Vec<(&'a Node, &'a Node)>) {
            assert_eq!((a.id, a.kind, a.children.len()), (b.id, b.kind, b.children.len()));
            out.push((a, b));
            a.children.iter().zip(&b.children).for_each(|(x, y)| pairs(x, y, out));
        }
        let mut all = vec![];
        for (a, b) in old.pages.iter().map(|p| &p.root).chain(old.components.iter().map(|c| &c.root))
            .zip(new.pages.iter().map(|p| &p.root).chain(new.components.iter().map(|c| &c.root))) {
            pairs(a, b, &mut all);
        }
        for (a, b) in all {
            assert!(common(a) == common(b), "{f:?}: {:?} #{} changed its common fields", a.kind, a.id);
            // A widget alone (its children are compared on their own), so that a big tree is laid out once.
            let (mut a1, mut b1) = (a.clone(), b.clone());
            a1.children.clear();
            b1.children.clear();
            assert!(signature(&old, &rt_old, &ctx, &a1) == signature(&new, &rt_new, &ctx, &b1), "{f:?}: {:?} #{} changed", a.kind, a.id);
        }
        let saved = crate::model::project_to_json(&new);
        let back = project_from_json(&saved).unwrap();
        assert!(back == new, "{f:?}: changed after saving in format {}", crate::model::PROJECT_FORMAT);
        assert!(crate::model::project_to_json(&back) == saved, "{f:?}: saving twice gave different files");
    }
}

/// The test projects saved in format 3 by an earlier build (golden/format3/) and in format 4 (golden/format4/: the
/// format-3 file of a project without a PaginatedDataTable, the only widget format 4 changed, with its number) open as
/// the format-1 files they were saved from.
#[test]
fn format_3_and_4_files_open_as_the_files_they_were_saved_from() {
    for (format, name) in [(3, "travel_app"), (3, "rendez_vous"), (4, "travel_app")] {
        let old = project_from_json(&std::fs::read_to_string(format!("golden/projects/{name}.json")).unwrap()).unwrap();
        let text = std::fs::read_to_string(format!("golden/format{format}/{name}.json")).unwrap();
        assert!(text.contains(&format!("\"format_version\": {format}")), "{name}");
        assert!(project_from_json(&text).unwrap() == old, "{name}: the format-{format} file opens as another project");
    }
}
