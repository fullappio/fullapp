//! Starting measurements of PLAN_MIGRATION.md (phase 0): how long the generator takes and how much an agent has to
//! read, on the test projects of golden/projects and the kitchen sink.
//!
//!     cargo test --release baseline -- --ignored --nocapture

use crate::model::{Node, Project};
use std::time::{Duration, Instant};

fn projects() -> Vec<(String, Project)> {
    let mut v = vec![("kitchen_sink".to_string(), crate::codegen::kitchen_sink())];
    let mut files: Vec<_> = std::fs::read_dir("golden/projects").unwrap().flatten().map(|e| e.path()).collect();
    files.sort();
    for f in files {
        let p = crate::model::project_from_json(&std::fs::read_to_string(&f).unwrap()).unwrap();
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
        let issues = median(7, || { std::hint::black_box(crate::app::FlowApp::project_issues(&p)); });
        println!("| {name} | {:.1} ms | {:.1} ms |", t.as_secs_f64() * 1e3, issues.as_secs_f64() * 1e3);
    }
}

#[test]
#[ignore = "measurement for PLAN_MIGRATION.md, phase 0 (--release --nocapture)"]
fn baseline() {
    let dir = std::env::temp_dir().join(format!("flowcraft-baseline-{}", std::process::id()));
    println!("| projet | pages | widgets | all_files (onglet Code, par image) | page_file la plus lente | project.json | get_page le plus gros |");
    println!("|---|---|---|---|---|---|---|");
    for (name, p) in projects() {
        let count: usize = p.pages.iter().map(|pg| widgets(&pg.root)).sum::<usize>() + p.components.iter().map(|c| widgets(&c.root)).sum::<usize>();
        let all = median(7, || { std::hint::black_box(crate::codegen::all_files(&p)); });
        let page = p.pages.iter().map(|pg| median(7, || { std::hint::black_box(crate::codegen::page_file(&p, pg)); })).max().unwrap_or_default();
        crate::ai_builder::write_project_file(&dir, &p).unwrap();
        let json = std::fs::metadata(dir.join(crate::ai_builder::PROJECT_FILE)).unwrap().len() as usize;
        let get_page = p.pages.iter().map(|pg| crate::mcp::call(&dir, "get_page", &serde_json::json!({ "page": pg.name })).map(|t| t.len()).unwrap_or(0)).max().unwrap_or(0);
        // ≈ 4 characters per token: an estimate, enough to compare before and after.
        println!(
            "| {name} | {} | {count} | {:.1} ms | {:.2} ms | {} Ko (≈ {} k tokens) | {} Ko (≈ {} k tokens) |",
            p.pages.len(), all.as_secs_f64() * 1e3, page.as_secs_f64() * 1e3, json / 1024, json / 4000, get_page / 1024, get_page / 4000
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}
