//! The Rust import against archives made otherwise (`fullapp --marketplace-parity <marketplace-local> <folder of
//! <id>.zip> [--only <id>,…]`): for each template, the files `files` writes must be those of its archive, text for
//! text, and the project imported from them the project imported from the archive (serialized, ids restarted).
//! This proved the port of the former Python chain on the 629 templates before it was removed.

use super::Sources;
use std::collections::BTreeMap;
use std::path::Path;

/// Files the Rust import writes that the former chain didn't (`files::files_of`): left out of the comparison.
pub const ADDED: &[&str] = &["custom-code-files/", "library-values.yaml", "folders.yaml", "gemini.yaml", "ai-agents.yaml", "supabase-edge-functions.yaml"];

fn added(path: &str) -> bool {
    ADDED.iter().any(|a| path.starts_with(a))
}

/// How long each template's Rust import took (source → project), with its identifier.
static TIMES: std::sync::Mutex<Vec<(f64, String)>> = std::sync::Mutex::new(Vec::new());

/// How one template compares: None when identical, else the first difference.
pub fn compare(sources: &Sources, id: &str, archive: &Path, cache: Option<&Path>) -> Result<Option<String>, String> {
    let started = std::time::Instant::now();
    let ours = sources.files(id)?;
    crate::model::restart_ids(1 << 40);
    let imported = crate::ff_import::marketplace_project_at(&ours, cache).map(|(p, _)| crate::model::project_to_json(&p));
    TIMES.lock().unwrap().push((started.elapsed().as_secs_f64(), id.to_string()));
    let theirs = crate::ff_import::read_archive(archive)?;
    // The project compared is the one the same files give: without the added ones.
    let ours: BTreeMap<String, String> = ours.into_iter().filter(|(p, _)| !added(p)).collect();
    if let Some(d) = first_file_difference(&ours, &theirs) {
        return Ok(Some(d));
    }
    let project = |files: &BTreeMap<String, String>| -> Result<String, String> {
        crate::model::restart_ids(1 << 40);
        let (project, _) = crate::ff_import::marketplace_project_at(files, cache)?;
        Ok(crate::model::project_to_json(&project))
    };
    let (a, b) = (imported?, project(&theirs)?);
    if a != b {
        let at = a.bytes().zip(b.bytes()).position(|(x, y)| x != y).unwrap_or(a.len().min(b.len()));
        let around = |s: &str| s.get(at.saturating_sub(80)..(at + 80).min(s.len())).unwrap_or("").to_string();
        return Ok(Some(format!("projects differ at {at}: {} / {}", around(&a), around(&b))));
    }
    Ok(None)
}

/// The first file that differs between two archives' files.
pub fn first_file_difference(ours: &BTreeMap<String, String>, theirs: &BTreeMap<String, String>) -> Option<String> {
    for (path, text) in ours.iter().filter(|(p, _)| !added(p)) {
        match theirs.get(path) {
            None => return Some(format!("{path}: only in the Rust files")),
            Some(t) if t != text => {
                let detail = match (super::json::loads(text), super::json::loads(t)) {
                    (Ok(a), Ok(b)) => super::learn::first_difference(&a, &b, String::new()).unwrap_or_else(|| "the same values, written otherwise".into()),
                    _ => format!("{} / {} bytes", text.len(), t.len()),
                };
                return Some(format!("{path}: {detail}"));
            }
            _ => {}
        }
    }
    theirs.keys().find(|p| !ours.contains_key(*p)).map(|p| format!("{p}: only in the archive"))
}

pub fn cli(args: &[String]) -> Result<(), String> {
    let (Some(root), Some(dir)) = (args.first(), args.get(1)) else {
        return Err("--marketplace-parity <marketplace-local> <folder of archives> [--only <id>,…]".into());
    };
    let root = Path::new(root);
    let only: Vec<String> = args.iter().position(|a| a == "--only").and_then(|i| args.get(i + 1)).map(|s| s.split(',').map(str::to_string).collect()).unwrap_or_default();
    let sources = Sources::of(root)?;
    let cache = super::assets::cache_dir(root).filter(|c| c.join("index.json").is_file());
    let (mut same, mut different) = (0, 0);
    let started = std::time::Instant::now();
    for id in sources.ids().iter().filter(|id| only.is_empty() || only.contains(id)) {
        let archive = Path::new(dir).join(format!("{id}.zip"));
        let outcome = std::panic::catch_unwind(|| compare(&sources, id, &archive, cache.as_deref())).unwrap_or_else(|_| Err("panicked".into()));
        match outcome {
            Ok(None) => same += 1,
            Ok(Some(d)) => {
                different += 1;
                println!("✗ {id}: {d}");
            }
            Err(e) => {
                different += 1;
                println!("✗ {id}: {e}");
            }
        }
    }
    println!("{same} / {} templates identical ({:.1} s)", same + different, started.elapsed().as_secs_f64());
    let mut times = TIMES.lock().unwrap().clone();
    times.sort_by(|a, b| a.0.total_cmp(&b.0));
    if let (Some(max), false) = (times.last(), times.is_empty()) {
        let mean = times.iter().map(|t| t.0).sum::<f64>() / times.len() as f64;
        println!("Rust import (source → project): mean {:.3} s, median {:.3} s, longest {:.3} s ({})", mean, times[times.len() / 2].0, max.0, max.1);
    }
    // The Templates page's listings against the archives' catalogue.
    if let Ok(text) = std::fs::read_to_string(Path::new(dir).join("catalog.json")) {
        let theirs: Vec<serde_json::Value> = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        let ours = super::catalog::listings(root)?;
        let differing = ours.iter().zip(&theirs).filter(|(a, b)| a != b).count() + ours.len().abs_diff(theirs.len());
        match ours.iter().zip(&theirs).find(|(a, b)| a != b) {
            Some((a, b)) => println!("✗ catalogue: {differing} listings differ, first {} / {}", a["id"], b["id"]),
            None if differing == 0 => println!("catalogue: {} / {} listings identical", ours.len(), theirs.len()),
            None => println!("✗ catalogue: {} listings / {}", ours.len(), theirs.len()),
        }
        if differing > 0 {
            different += 1;
        }
    }
    if different > 0 {
        return Err(format!("{different} templates differ"));
    }
    Ok(())
}
