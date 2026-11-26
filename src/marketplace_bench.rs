//! The marketplace import bench: every archive of the local marketplace (`marketplace-local/fullapp/<id>.zip`, the
//! « Download Project YAMLs » layout `scripts/marketplace/native.py` writes) imported as the « Clone for Free » button
//! does (`ff_import::marketplace_project`, then what opening the project does: `app::prepare_opened`), with what each
//! one gives: the actions read and left out (by kind and by reason), the values left unread, and the errors of the
//! problems panel (`diagnostics::of_project`).
//!
//! `fullapp --marketplace-bench <folder of zips> [--only <id>,<id>…] [--json <report.json>] [--verbose] [--export <folder>]`
//!
//! `--export <folder>`: each project's Flutter code written as Test Live writes it (`codegen::export`) in
//! `<folder>/<id>` (a Flutter project made beforehand, `flutter create --platforms=web --empty`, keeps its files),
//! for `flutter analyze` and `flutter build web`.

use std::collections::BTreeMap;
use std::path::Path;

/// What one archive gave.
#[derive(Default, serde::Serialize)]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub pages: usize,
    pub components: usize,
    pub actions: usize,
    pub skipped: usize,
    pub values_unread: usize,
    pub kinds: BTreeMap<String, usize>,
    pub skips: BTreeMap<String, usize>,
    pub notes: Vec<String>,
    pub errors: Vec<String>,
    pub warnings: usize,
    /// The page the project opens on (its name), and the one the archive names as initial.
    pub opens_on: String,
    pub failed: Option<String>,
}

/// One archive imported and checked.
pub fn measure(path: &Path) -> Entry {
    measure_project(path).1
}

/// One archive imported and checked, with the project it gives (none when the import failed).
pub fn measure_project(path: &Path) -> (Option<crate::model::Project>, Entry) {
    let id = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let mut e = Entry { id, ..Default::default() };
    // As « Clone for Free » imports it: with the templates' media cached beside the catalogue (`template-assets`), else
    // in $FULLAPP_TEMPLATE_ASSETS (a template's picture outside the cache is an error of its project).
    let result = crate::dashboard::local_marketplace::import(path);
    let (mut project, report) = match result {
        Ok(x) => x,
        Err(why) => { e.failed = Some(why); return (None, e) }
    };
    crate::app::prepare_opened(&mut project);
    e.name = report.app_name.clone();
    e.pages = report.pages;
    e.components = report.components;
    e.actions = report.actions;
    e.skipped = report.actions_skipped;
    e.values_unread = report.action_values_unread;
    e.kinds = report.action_kinds.clone();
    e.skips = report.action_skips.clone();
    e.notes = report.action_notes.clone();
    e.opens_on = project.page(project.initial_page).map(|p| p.name.clone()).unwrap_or_default();
    for d in crate::diagnostics::of_project(&project) {
        match d.severity {
            crate::diagnostics::Severity::Error => e.errors.push(d.message),
            crate::diagnostics::Severity::Warning => e.warnings += 1,
            _ => {}
        }
    }
    (Some(project), e)
}

pub fn run(args: &[String]) -> Result<(), String> {
    let value = |flag: &str| args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)).cloned();
    let dir = value("--marketplace-bench").ok_or("--marketplace-bench <folder of zips>")?;
    let only: Vec<String> = value("--only").map(|s| s.split(',').map(str::to_string).collect()).unwrap_or_default();
    let verbose = args.iter().any(|a| a == "--verbose");
    let mut paths: Vec<_> = std::fs::read_dir(&dir).map_err(|e| format!("{dir}: {e}"))?.flatten().map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "zip"))
        .filter(|p| only.is_empty() || p.file_stem().is_some_and(|s| only.iter().any(|o| o == &*s.to_string_lossy())))
        .collect();
    paths.sort();
    let export = value("--export").map(std::path::PathBuf::from);
    let entries: Vec<Entry> = paths.iter().map(|p| {
        // A panic in one import is that archive's failure, not the bench's.
        let (project, mut entry) = std::panic::catch_unwind(|| measure_project(p)).unwrap_or_else(|_| (None, Entry { id: p.file_stem().unwrap_or_default().to_string_lossy().to_string(), failed: Some("the import panicked".into()), ..Default::default() }));
        if let (Some(dir), Some(project)) = (&export, project) {
            let app = dir.join(&entry.id);
            let _ = std::fs::remove_dir_all(app.join("lib"));
            if let Err(why) = crate::dart_preview::validate(&project).and_then(|_| crate::codegen::export(&project, &app).map(|_| ()).map_err(|e| e.to_string())) {
                entry.notes.push(format!("export: {why}"));
                println!("  export of {} failed: {why}", entry.id);
            }
            let _ = std::fs::remove_file(app.join("test/widget_test.dart"));
        }
        entry
    }).collect();
    let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
    let mut skips: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut errors: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let (mut actions, mut skipped, mut unread, mut error_count) = (0, 0, 0, 0);
    for e in &entries {
        actions += e.actions;
        skipped += e.skipped;
        unread += e.values_unread;
        error_count += e.errors.len();
        for (k, n) in &e.kinds { *kinds.entry(k.clone()).or_default() += n; }
        for (k, n) in &e.skips { let s = skips.entry(k.clone()).or_default(); s.0 += n; s.1 += 1; }
        let mut seen = std::collections::BTreeSet::new();
        for m in &e.errors {
            // The message without what names its place (quoted names, numbers): the kind of error.
            let kind: String = m.split('"').enumerate().map(|(i, s)| if i % 2 == 1 { "…" } else { s }).collect::<Vec<_>>().join("\"");
            let s = errors.entry(kind.clone()).or_default();
            s.0 += 1;
            if seen.insert(kind) { s.1 += 1; }
        }
        let flag = if e.skipped > 0 || !e.errors.is_empty() || e.failed.is_some() { "✗" } else { "✓" };
        println!("{flag} {} {} — {} pages, {} components, {} actions, {} skipped, {} values unread, {} errors, opens on {}{}",
            e.id, e.name, e.pages, e.components, e.actions, e.skipped, e.values_unread, e.errors.len(), e.opens_on,
            e.failed.as_ref().map(|f| format!(" — FAILED: {f}")).unwrap_or_default());
        if verbose {
            for (k, n) in &e.skips { println!("    skipped {n}: {k}"); }
            for m in &e.errors { println!("    error: {m}"); }
            for n in &e.notes { println!("    note: {n}"); }
        }
    }
    let failed = entries.iter().filter(|e| e.failed.is_some()).count();
    let clean = entries.iter().filter(|e| e.skipped == 0 && e.errors.is_empty() && e.failed.is_none()).count();
    println!("\n{} archives: {clean} clean, {failed} failed; {actions} actions read, {skipped} skipped, {unread} values unread, {error_count} errors", entries.len());
    let mut rows: Vec<_> = skips.into_iter().collect();
    rows.sort_by(|a, b| b.1.0.cmp(&a.1.0));
    if !rows.is_empty() { println!("\nskipped, by reason (actions, archives):"); }
    for (why, (n, m)) in rows { println!("  {n:6} {m:4}  {why}"); }
    let mut rows: Vec<_> = errors.into_iter().collect();
    rows.sort_by(|a, b| b.1.0.cmp(&a.1.0));
    if !rows.is_empty() { println!("\nerrors, by kind (errors, archives):"); }
    for (why, (n, m)) in rows { println!("  {n:6} {m:4}  {why}"); }
    let mut rows: Vec<_> = kinds.into_iter().collect();
    rows.sort_by(|a, b| b.1.cmp(&a.1));
    println!("\nactions read, by kind:");
    for (k, n) in rows { println!("  {n:6}  {k}"); }
    if let Some(out) = value("--json") {
        std::fs::write(&out, serde_json::to_string_pretty(&entries).map_err(|e| e.to_string())?).map_err(|e| format!("{out}: {e}"))?;
    }
    Ok(())
}
