//! Every setting of every widget of the registry (the rows of the properties panel, `PropSpec`): set to a value other
//! than the widget's, it reads back the same, survives saving and opening the project, and changes the generated code
//! of a widget of the kind (a new one, or one of the test projects, where the settings it depends on are set).

use super::*;
use crate::core::model::{Node, Project};

/// A value of the prop's type other than `now`; None for an object (its shape is the prop's own).
fn another(ty: PropType, now: &Value) -> Option<Value> {
    Some(match ty {
        PropType::Text => json!(if now.as_str() == Some("Zq7 text") { "Other text" } else { "Zq7 text" }),
        PropType::Number => json!(now.as_f64().map_or(13.0, |x| x + 7.0)),
        PropType::Integer => json!(now.as_i64().map_or(3, |x| x + 3)),
        PropType::Bool => json!(!now.as_bool().unwrap_or(false)),
        PropType::Color => json!(if now.as_str() == Some("#123456") { "#654321" } else { "#123456" }),
        PropType::Choice(c) => json!(c.iter().find(|x| now.as_str() != Some(**x))?),
        PropType::Object => return None,
    })
}

/// Every value of the prop's type other than `now` worth trying: both booleans and every choice (an unset one, null,
/// stands for one of them), else `another`.
fn others(ty: PropType, now: &Value) -> Vec<Value> {
    match ty {
        PropType::Bool => [true, false].into_iter().map(|b| json!(b)).filter(|v| v != now).collect(),
        // A long list (icons, fonts: thousands) by a few of its values: the first ones and the last.
        PropType::Choice(c) => {
            let some: Vec<&&str> = if c.len() > 8 { c.iter().take(4).chain(c.iter().rev().take(2)).collect() } else { c.iter().collect() };
            some.into_iter().map(|x| json!(x)).filter(|v| v != now).collect()
        }
        ty => another(ty, now).into_iter().collect(),
    }
}

/// The same value, however written: 13 and 13.0.
fn same(a: &Value, b: &Value) -> bool {
    a == b || a.as_f64().is_some_and(|x| b.as_f64() == Some(x))
}

/// The projects a kind's widgets are taken from: a new one in a blank project, then those of kitchen_sink and of
/// golden/project/ (their own settings set), at most `per_kind` of each kind.
fn instances(kind: Kind, seeds: &[Project], per_kind: usize) -> Vec<(Project, u64)> {
    let mut out = vec![];
    let mut blank = Project::blank("Props");
    let fresh = template(kind);
    let id = fresh.id;
    blank.pages[0].root.children.push(fresh);
    out.push((blank, id));
    for p in seeds {
        let mut ids = vec![];
        for root in p.pages.iter().map(|pg| &pg.root).chain(p.components.iter().map(|c| &c.root)) {
            root.walk(&mut |n| if n.kind == kind { ids.push(n.id) });
        }
        for id in ids.into_iter().take(per_kind) {
            out.push((p.clone(), id));
        }
    }
    out
}

fn node_mut(p: &mut Project, id: u64) -> Option<&mut Node> {
    p.pages.iter_mut().map(|pg| &mut pg.root).chain(p.components.iter_mut().map(|c| &mut c.root)).find_map(|r| r.find_mut(id))
}

/// The code of the page or component holding widget `id` (a Tab, a span or a table header is written by its parent).
fn owner_code(p: &Project, id: u64) -> String {
    p.pages.iter().find(|pg| pg.root.find(id).is_some()).map(|pg| crate::export::codegen::widgets_page_file(p, pg).text)
        .or_else(|| p.components.iter().find(|c| c.root.find(id).is_some()).map(|c| crate::export::codegen::widgets_component_file(p, c).text))
        .unwrap_or_default()
}

/// What goes wrong, one line each: refused, read back otherwise, lost when saved, or never in the code.
pub(super) fn report() -> Vec<String> {
    let seeds: Vec<Project> = {
        let dir = crate::repo::root().join("golden/project");
        let mut files: Vec<_> = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).collect();
        files.sort();
        std::iter::once(crate::export::codegen::kitchen_sink())
            .chain(files.iter().filter_map(|f| crate::core::model::project_from_json(&std::fs::read_to_string(f).ok()?).ok()))
            .collect()
    };
    let mut out = vec![];
    let only = std::env::var("FULLAPP_PROP_KINDS").unwrap_or_default();
    for spec in ALL.iter().filter(|s| only.is_empty() || only.split(',').any(|k| k == format!("{:?}", s.kind))) {
        let all = instances(spec.kind, &seeds, 2);
        let base: Vec<String> = all.iter().map(|(p, id)| owner_code(p, *id)).collect();
        for prop in spec.props {
            let mut in_code = false;
            let mut tried = None;
            for ((p, id), base) in all.iter().zip(&base) {
                let mut q = p.clone();
                let Some(n) = node_mut(&mut q, *id) else { continue };
                let now = (prop.get)(&n.props);
                let values = others(prop.ty, &now);
                if values.is_empty() { break }
                for value in values.iter().skip(1) {
                    let mut r = p.clone();
                    let Some(m) = node_mut(&mut r, *id) else { continue };
                    if (prop.set)(&mut m.props, value.clone()).is_ok() && owner_code(&r, *id) != *base {
                        in_code = true;
                    }
                }
                let value = values[0].clone();
                if let Err(e) = (prop.set)(&mut n.props, value.clone()) {
                    tried.get_or_insert(format!("{:?}.{}: refuses {value}: {e}", spec.kind, prop.name));
                    continue;
                }
                let read = (prop.get)(&n.props);
                if !same(&read, &value) {
                    out.push(format!("{:?}.{}: set {value}, reads {read}", spec.kind, prop.name));
                }
                match crate::core::model::project_from_json(&crate::core::model::project_to_json(&q)) {
                    Err(e) => out.push(format!("{:?}.{}: saved with {value}, doesn't open: {e}", spec.kind, prop.name)),
                    Ok(opened) => {
                        let back = opened.pages.iter().map(|pg| &pg.root).chain(opened.components.iter().map(|c| &c.root)).find_map(|r| r.find(*id)).map(|n| (prop.get)(&n.props));
                        if !back.as_ref().is_some_and(|b| same(b, &read)) {
                            out.push(format!("{:?}.{}: saved {read}, opens as {back:?}", spec.kind, prop.name));
                        }
                    }
                }
                tried = Some(String::new());
                if owner_code(&q, *id) != *base {
                    in_code = true;
                    break;
                }
            }
            // A setting that only counts with another one (a hover colour with Hover Style, a separator's size with
            // its type): with each other setting of the kind set (each choice of a choice), does it change the code?
            if tried.as_deref() == Some("") && !in_code {
                'pairs: for (p, id) in &all {
                    for other in spec.props.iter().filter(|o| o.name != prop.name) {
                        let mut q = p.clone();
                        let Some(n) = node_mut(&mut q, *id) else { continue };
                        let values: Vec<Value> = match other.ty {
                            PropType::Choice(c) => c.iter().map(|x| json!(x)).collect(),
                            ty => another(ty, &(other.get)(&n.props)).into_iter().collect(),
                        };
                        for v in values {
                            let mut with_other = q.clone();
                            let Some(n) = node_mut(&mut with_other, *id) else { continue };
                            if (other.set)(&mut n.props, v).is_err() { continue }
                            let now = (prop.get)(&n.props);
                            let before = owner_code(&with_other, *id);
                            for value in others(prop.ty, &now) {
                                let mut both = with_other.clone();
                                let Some(n) = node_mut(&mut both, *id) else { continue };
                                if (prop.set)(&mut n.props, value).is_err() { continue }
                                if owner_code(&both, *id) != before {
                                    in_code = true;
                                    break 'pairs;
                                }
                            }
                        }
                    }
                }
            }
            match tried {
                Some(t) if !t.is_empty() => out.push(t),
                Some(_) if !in_code => out.push(format!("{:?}.{}: changes nothing in the code of {} widgets, with any other setting", spec.kind, prop.name, all.len())),
                _ => {}
            }
        }
    }
    out
}

#[test]
#[ignore = "exploration (--nocapture)"]
fn print_prop_roundtrip() {
    for line in report() { println!("{line}"); }
}

/// Every setting of every widget, set to each other value worth trying on a new widget and on those of kitchen_sink,
/// reads back as set, and the widget saved with it (as a project file saves it) opens with it (a hex colour where the new widget has a theme
/// colour made ~30 of them unreadable: crate::core::storage::taken_whole).
#[test]
fn every_setting_reads_back_and_survives_saving() {
    // Each widget alone in a small project (re-saving kitchen_sink for each value took minutes).
    let seeds: Vec<Project> = {
        let sink = crate::export::codegen::kitchen_sink();
        let mut out: Vec<(Kind, Node)> = vec![];
        for root in sink.pages.iter().map(|pg| &pg.root).chain(sink.components.iter().map(|c| &c.root)) {
            root.walk(&mut |n| if !out.iter().any(|(k, _)| *k == n.kind) { out.push((n.kind, n.clone())) });
        }
        out.into_iter().map(|(_, n)| {
            let mut p = Project::blank("Setting");
            p.pages[0].root.children.push(n);
            p
        }).collect()
    };
    let mut problems = vec![];
    for spec in ALL {
        // A new one and the first set up one.
        for (p, id) in instances(spec.kind, &seeds, 1).into_iter().take(2) {
            for prop in spec.props {
                let Some(now) = p.pages.iter().map(|pg| &pg.root).chain(p.components.iter().map(|c| &c.root)).find_map(|r| r.find(id)).map(|n| (prop.get)(&n.props)) else { continue };
                for value in others(prop.ty, &now) {
                    let mut q = p.clone();
                    let Some(n) = node_mut(&mut q, id) else { continue };
                    if (prop.set)(&mut n.props, value.clone()).is_err() { continue }
                    let read = (prop.get)(&n.props);
                    if !same(&read, &value) {
                        problems.push(format!("{:?}.{}: set {value}, reads {read}", spec.kind, prop.name));
                        continue;
                    }
                    // The widget as a file saves it (compact, against a new widget of its kind) and opens it.
                    let mut saved = crate::core::storage::compact_node(n);
                    let opened = crate::core::storage::expand_tree(&mut saved).and_then(|_| serde_json::from_value::<Node>(saved).map_err(|e| e.to_string()));
                    match opened {
                        Err(e) => problems.push(format!("{:?}.{}: saved with {value}, doesn't open: {e}", spec.kind, prop.name)),
                        Ok(back) if same(&(prop.get)(&back.props), &read) => {}
                        Ok(back) => problems.push(format!("{:?}.{}: saved {read}, opens as {}", spec.kind, prop.name, (prop.get)(&back.props))),
                    }
                }
            }
        }
    }
    assert!(problems.is_empty(), "{} problems:\n{}", problems.len(), problems.join("\n"));
}

#[test]
#[ignore = "exploration (--nocapture)"]
fn print_prop_help() {
    let wanted = std::env::var("FULLAPP_PROPS").unwrap_or_default();
    for spec in ALL {
        for prop in spec.props {
            let key = format!("{:?}.{}", spec.kind, prop.name);
            if wanted.split(',').any(|w| w == key) { println!("{key} | {} | {}", prop.label, prop.help); }
        }
    }
}
