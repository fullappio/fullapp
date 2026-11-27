//! Starting measurements of PLAN_MIGRATION.md (phase 0): how long the generator takes and how much an agent has to
//! read, on the test projects of golden/projects and the kitchen sink.
//!
//!     cargo test --release baseline -- --ignored --nocapture

use crate::core::model::{Node, Project};
use std::time::{Duration, Instant};

fn projects() -> Vec<(String, Project)> {
    let mut v = vec![("kitchen_sink".to_string(), crate::export::codegen::kitchen_sink())];
    let mut files: Vec<_> = std::fs::read_dir(crate::repo::root().join("golden/projects")).unwrap().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "json")).map(|e| e.path()).collect();
    files.sort();
    for f in files {
        let p = crate::core::model::project_from_json(&std::fs::read_to_string(&f).unwrap()).unwrap();
        v.push((f.file_stem().unwrap().to_string_lossy().into_owned(), p));
    }
    v
}

fn widgets(n: &Node) -> usize {
    1 + n.children.iter().map(widgets).sum::<usize>()
}

/// Median of `runs` timings of `f`.
fn median(runs: usize, mut f: impl FnMut()) -> Duration {
    let mut times: Vec<Duration> = (0..runs).map(|_| { let t = Instant::now(); f(); t.elapsed() }).collect();
    times.sort();
    times[runs / 2]
}

/// What every frame of the editor does to notice a change (FlowApp::draw_ui and track_changes): clone the project,
/// then compare it with the clone.
#[test]
#[ignore = "measurement for PLAN_MIGRATION.md, phase 0 (--release --nocapture)"]
fn baseline_frame_tracking() {
    println!("| projet | copie + comparaison du projet, par image | erreurs de la barre d'état (×2 par image) |");
    println!("|---|---|---|");
    for (name, p) in projects() {
        let t = median(7, || { let start = p.clone(); std::hint::black_box(start != p); });
        let issues = median(7, || { std::hint::black_box(crate::studio::FlowApp::project_issues(&p)); });
        println!("| {name} | {:.1} ms | {:.1} ms |", t.as_secs_f64() * 1e3, issues.as_secs_f64() * 1e3);
    }
}

#[test]
#[ignore = "measurement for PLAN_MIGRATION.md, phase 0 (--release --nocapture)"]
fn baseline() {
    let dir = std::env::temp_dir().join(format!("fullapp-baseline-{}", std::process::id()));
    println!("| projet | pages | widgets | all_files (onglet Code, par image) | page_file la plus lente | project.json | get_page le plus gros |");
    println!("|---|---|---|---|---|---|---|");
    for (name, p) in projects() {
        let count: usize = p.pages.iter().map(|pg| widgets(&pg.root)).sum::<usize>() + p.components.iter().map(|c| widgets(&c.root)).sum::<usize>();
        let all = median(7, || { std::hint::black_box(crate::export::codegen::all_files(&p)); });
        let page = p.pages.iter().map(|pg| median(7, || { std::hint::black_box(crate::export::codegen::page_file(&p, pg)); })).max().unwrap_or_default();
        crate::ai::builder::write_project_file(&dir, &p).unwrap();
        let json = std::fs::metadata(dir.join(crate::ai::builder::PROJECT_FILE)).unwrap().len() as usize;
        let get_page = p.pages.iter().map(|pg| crate::ai::mcp_tools::call(&dir, "get_page", &serde_json::json!({ "page": pg.name })).map(|t| t.len()).unwrap_or(0)).max().unwrap_or(0);
        // ≈ 4 characters per token: an estimate, enough to compare before and after.
        println!(
            "| {name} | {} | {count} | {:.1} ms | {:.2} ms | {} Ko (≈ {} k tokens) | {} Ko (≈ {} k tokens) |",
            p.pages.len(), all.as_secs_f64() * 1e3, page.as_secs_f64() * 1e3, json / 1024, json / 4000, get_page / 1024, get_page / 4000
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Bytes allocated by this thread (tests run in parallel: a global count would add the other tests'). Counted by the
/// test build's allocator, the system's; the measurement below reads it.
#[cfg(test)]
mod counting {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::cell::Cell;

    thread_local! { static ALLOCATED: Cell<usize> = const { Cell::new(0) }; }

    pub struct Counting;

    unsafe impl GlobalAlloc for Counting {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            let _ = ALLOCATED.try_with(|a| a.set(a.get() + layout.size()));
            unsafe { System.alloc(layout) }
        }
        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
            unsafe { System.dealloc(ptr, layout) }
        }
        unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
            let _ = ALLOCATED.try_with(|a| a.set(a.get() + new_size.saturating_sub(layout.size())));
            unsafe { System.realloc(ptr, layout, new_size) }
        }
    }

    #[global_allocator]
    static COUNTING: Counting = Counting;

    pub fn allocated() -> usize {
        ALLOCATED.with(|a| a.get())
    }
}

/// What one widget weighs in memory (its `Node`, its props and everything they hold) and in the saved file (its part of
/// the compact widget trees), on average per test project: PLAN_MIGRATION.md, phase 4 (props by kind).
///
///     cargo test widget_weight -- --ignored --nocapture
#[test]
#[ignore = "measurement for PLAN_MIGRATION.md, phase 4 (--nocapture)"]
fn widget_weight() {
    use crate::core::model::*;
    use std::mem::size_of;
    println!("size_of::<Node>() = {} o, size_of::<WidgetProps>() = {} o", size_of::<Node>(), size_of::<WidgetProps>());
    println!("groupes : button {} o, container {}, tab_bar {}, data_table {}, shader {}, page_view {}, carousel {}, scroll {}, list_view {}, text_field {}, chips {}, form {}, list_tile {}, opacity {}, responsive_visibility {}",
        size_of::<ButtonExtras>(), size_of::<ContainerExtras>(), size_of::<TabBarSettings>(), size_of::<DataTableSettings>(), size_of::<crate::render::shaders::ShaderSettings>(),
        size_of::<PageViewSettings>(), size_of::<CarouselSettings>(), size_of::<ScrollSettings>(), size_of::<ListViewSettings>(), size_of::<TextFieldExtras>(),
        size_of::<ChipsExtras>(), size_of::<FormExtras>(), size_of::<ListTileExtras>(), size_of::<crate::editor::property::opacity::Opacity>(), size_of::<crate::export::responsive::Visibility>());
    println!("| projet | widgets | mémoire par widget | fichier par widget |");
    println!("|---|---|---|---|");
    for (name, p) in projects() {
        let roots: Vec<&Node> = p.roots().into_iter().collect();
        let count: usize = roots.iter().map(|r| widgets(r)).sum();
        let before = counting::allocated();
        let copy: Vec<Node> = roots.iter().map(|r| (*r).clone()).collect();
        let memory = counting::allocated() - before + roots.len() * std::mem::size_of::<Node>();
        drop(copy);
        let saved = crate::core::model::project_to_value(&p);
        let file: usize = ["pages", "components"].iter().flat_map(|list| saved[list].as_array().cloned().unwrap_or_default())
            .map(|item| serde_json::to_string_pretty(&item["root"]).unwrap().len()).sum();
        println!("| {name} | {count} | {} o | {} o |", memory / count.max(1), file / count.max(1));
    }
}

/// The stored fields of `WidgetProps` by widget kind, for the props by kind (PLAN_MIGRATION.md, phase 4): the fields its
/// registry props are stored in (`PropSpec::fields`), its spec rows (`WidgetSpec::rows`), and the fields the test
/// projects and a new widget of the kind set (different from `WidgetProps::default`) that no registry prop covers.
///
///     cargo test props_inventory -- --ignored --nocapture
#[test]
#[ignore = "measurement for PLAN_MIGRATION.md, phase 4 (--nocapture)"]
fn props_inventory() {
    use serde_json::Value;
    use std::collections::BTreeSet;
    // Leaves of a props JSON that differ from `base` ("button.font_weight", "spec.w"…); colours and lists whole.
    fn diff(cur: &Value, base: &Value, path: &str, out: &mut BTreeSet<String>) {
        match (cur, base) {
            (Value::Object(c), Value::Object(b)) if !crate::core::storage::WHOLE_FIELDS.contains(&path) && (path.is_empty() || !path.contains('.') && path != "bindings" && path != "custom_args") => {
                for (k, v) in c {
                    let p = if path.is_empty() { k.clone() } else { format!("{path}.{k}") };
                    diff(v, b.get(k).unwrap_or(&Value::Null), &p, out);
                }
            }
            _ if cur != base => { out.insert(path.to_string()); }
            _ => {}
        }
    }
    let default = serde_json::to_value(crate::core::model::WidgetProps::default()).unwrap();
    let mut seen: std::collections::HashMap<crate::core::model::Kind, BTreeSet<String>> = Default::default();
    for spec in crate::widget::ALL.iter() {
        let mut s = BTreeSet::new();
        diff(&serde_json::to_value(&crate::widget::template(spec.kind).props).unwrap(), &default, "", &mut s);
        seen.entry(spec.kind).or_default().extend(s);
    }
    for (_, p) in projects() {
        let mut walk = |n: &Node| {
            let mut s = BTreeSet::new();
            diff(&serde_json::to_value(&n.props).unwrap(), &default, "", &mut s);
            seen.entry(n.kind).or_default().extend(s);
        };
        for root in p.roots().into_iter() {
            fn each(n: &Node, f: &mut impl FnMut(&Node)) { f(n); n.children.iter().for_each(|c| each(c, f)); }
            each(root, &mut walk);
        }
    }
    println!("| widget | champs des props du registre | lignes de spec | autres champs posés (projets de test, widget neuf) |");
    println!("|---|---|---|---|");
    for spec in crate::widget::ALL.iter() {
        let registry: BTreeSet<&str> = spec.props.iter().flat_map(|p| p.fields.iter().copied()).collect();
        let rows: Vec<&str> = spec.rows.iter().map(|r| r.key).filter(|k| !k.is_empty()).collect();
        let covered = |f: &str| registry.iter().any(|r| *r == f || f.starts_with(&format!("{r}.")) || crate::widget::field_covers(r, f))
            || f.strip_prefix("spec.").is_some_and(|k| rows.contains(&k.split('@').next().unwrap_or(k)));
        let other: Vec<&str> = seen.get(&spec.kind).into_iter().flatten().map(|s| s.as_str()).filter(|f| !covered(f)).collect();
        println!("| {:?} | {} | {} | {} |", spec.kind, registry.len(), rows.len(), other.join(", "));
    }
}
