//! The marketplace compile check: every archive of the local marketplace imported as « Clone for Free » does, its
//! Flutter code exported as Test Live exports it (`codegen::export`), then its packages resolved from the pub cache
//! and the code analysed (`dart analyze`), several templates at a time; `--build-web` also compiles the web app of
//! some of them (`flutter build web`, as Test Live does). Each template's Flutter project is removed once measured
//! (the code of one that doesn't compile is kept, without its packages and build, to read its errors).
//!
//! `fullapp --marketplace-compile <folder of zips> [--only <id>,…] [--jobs <n>] [--build-web all|<every n>|<id>,…]
//!  [--work <folder>] [--json <report.json>] [--flutter-sdk <folder>] [--keep]`
//!
//! It ends with a non-zero status when any template has a Dart error (or didn't import, export, resolve or build).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

/// One error of `dart analyze` (its `--format=machine` line).
#[derive(Clone, serde::Serialize)]
pub struct Problem {
    pub code: String,
    pub file: String,
    pub line: u32,
    pub message: String,
}

/// What one template gave.
#[derive(Default, serde::Serialize)]
pub struct Outcome {
    pub id: String,
    pub name: String,
    /// The step that failed before the analysis (import, export, packages), with why.
    pub failed: Option<String>,
    pub errors: Vec<Problem>,
    pub warnings: usize,
    pub infos: usize,
    /// `flutter build web`: None when not asked, else whether it produced the web app (and why not).
    pub web: Option<Result<(), String>>,
    pub seconds: f32,
}

/// The `dart analyze --format=machine` lines of a project: its errors, and the number of warnings and infos.
pub fn analysis(output: &str) -> (Vec<Problem>, usize, usize) {
    let (mut errors, mut warnings, mut infos) = (vec![], 0, 0);
    for line in output.lines() {
        let f: Vec<&str> = line.splitn(8, '|').collect();
        if f.len() < 8 { continue }
        match f[0] {
            "ERROR" => errors.push(Problem {
                code: f[2].to_lowercase(),
                file: f[3].rsplit_once("/lib/").map(|(_, p)| format!("lib/{p}")).unwrap_or_else(|| f[3].to_string()),
                line: f[4].parse().unwrap_or(0),
                message: f[7].replace("\\|", "|"),
            }),
            "WARNING" => warnings += 1,
            "INFO" => infos += 1,
            _ => {}
        }
    }
    (errors, warnings, infos)
}

fn command(sdk: &Path, program: &str, args: &[&str], dir: &Path) -> Command {
    let mut c = Command::new(program);
    c.args(args).current_dir(dir)
        .env("FLUTTER_ROOT", sdk)
        .env("FLUTTER_SUPPRESS_ANALYTICS", "true")
        .env("CI", "true")
        .env("PUB_ENVIRONMENT", "fullapp:marketplace-compile")
        .env("PATH", format!("{}:{}", sdk.join("bin").display(), std::env::var("PATH").unwrap_or_default()))
        .stdin(Stdio::null());
    c
}

/// A command's exit and its output (stdout then stderr).
fn output(mut c: Command) -> Result<(bool, String), String> {
    let o = c.output().map_err(|e| e.to_string())?;
    Ok((o.status.success(), format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))))
}

fn tail(text: &str, lines: usize) -> String {
    let all: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    all[all.len().saturating_sub(lines)..].join(" / ")
}

fn copy_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() { copy_tree(&entry.path(), &target)? } else { std::fs::copy(entry.path(), target)?; }
    }
    Ok(())
}

struct Setup {
    sdk: PathBuf,
    dart: String,
    flutter: String,
    work: PathBuf,
    skeleton: PathBuf,
    keep: bool,
}

/// One template: imported, exported in a copy of the empty Flutter project, its packages resolved, analysed (and its
/// web app built when `web`).
fn check(setup: &Setup, path: &Path, web: bool) -> Outcome {
    let began = Instant::now();
    let id = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let mut out = Outcome { id: id.clone(), ..Default::default() };
    let imported = std::panic::catch_unwind(|| crate::marketplace_bench::measure_project(&crate::marketplace_bench::Source::Archive(path.to_path_buf())));
    let project = match imported {
        Ok((Some(p), e)) => { out.name = e.name; p }
        Ok((None, e)) => { out.failed = Some(format!("import: {}", e.failed.unwrap_or_default())); return out }
        Err(_) => { out.failed = Some("import: the import panicked".into()); return out }
    };
    let app = setup.work.join(&id);
    let _ = std::fs::remove_dir_all(&app);
    let step = (|| -> Result<(), String> {
        copy_tree(&setup.skeleton, &app).map_err(|e| format!("project: {e}"))?;
        let _ = std::fs::remove_dir_all(app.join("lib"));
        let exported = std::panic::catch_unwind(|| crate::dart_preview::validate(&project).and_then(|_| crate::codegen::export(&project, &app).map(|_| ()).map_err(|e| e.to_string())));
        match exported { Ok(r) => r.map_err(|e| format!("export: {e}"))?, Err(_) => return Err("export: the export panicked".into()) }
        let _ = std::fs::remove_file(app.join("test/widget_test.dart"));
        // `flutter pub get`, not Dart's: it also writes the localizations (`flutter gen-l10n`) as Test Live's does.
        let (ok, log) = output(command(&setup.sdk, &setup.flutter, &["--suppress-analytics", "pub", "get", "--offline"], &app))?;
        if !ok {
            // Packages the cache doesn't have: from pub.dev, as Test Live does.
            let (ok, log2) = output(command(&setup.sdk, &setup.flutter, &["--suppress-analytics", "pub", "get"], &app))?;
            if !ok {
                // The template's own dependencies at any version (`codegen::relaxed_pubspec`), as Test Live tries next.
                let relaxed = std::fs::read_to_string(app.join("pubspec.yaml")).ok().and_then(|t| crate::codegen::relaxed_pubspec(&t, &project));
                let retried = match relaxed {
                    Some(text) => {
                        std::fs::write(app.join("pubspec.yaml"), text).map_err(|e| e.to_string())?;
                        output(command(&setup.sdk, &setup.flutter, &["--suppress-analytics", "pub", "get"], &app))?.0
                    }
                    None => false,
                };
                if !retried { return Err(format!("packages: {}", tail(&format!("{log}\n{log2}"), 3))) }
            }
        }
        Ok(())
    })();
    if let Err(why) = step {
        out.failed = Some(why);
    } else {
        match output(command(&setup.sdk, &setup.dart, &["analyze", "--format=machine", "."], &app)) {
            Ok((_, text)) => {
                let (errors, warnings, infos) = analysis(&text);
                (out.errors, out.warnings, out.infos) = (errors, warnings, infos);
            }
            Err(e) => out.failed = Some(format!("analyze: {e}")),
        }
        if web && out.failed.is_none() {
            let built = output(command(&setup.sdk, &setup.flutter, &["--suppress-analytics", "build", "web", "--release", "--no-pub", "--no-web-resources-cdn", "--no-tree-shake-icons"], &app));
            out.web = Some(match built {
                Ok((true, _)) if app.join("build/web/main.dart.js").is_file() => Ok(()),
                Ok((_, log)) => Err(tail(&log, 6)),
                Err(e) => Err(e),
            });
        }
    }
    let broken = out.failed.is_some() || !out.errors.is_empty() || matches!(out.web, Some(Err(_)));
    if setup.keep || broken {
        // The code stays to read the errors; not its packages nor its build.
        for heavy in [".dart_tool", "build", "web", ".idea", "android", "ios"] { let _ = std::fs::remove_dir_all(app.join(heavy)); }
    } else {
        let _ = std::fs::remove_dir_all(&app);
    }
    out.seconds = began.elapsed().as_secs_f32();
    out
}

/// The kind of an error: its code and its message without what names its place (quoted names).
fn kind(p: &Problem) -> String {
    let message: String = p.message.replace("n't", "n’t").split('\'').enumerate().map(|(i, s)| if i % 2 == 1 { "…" } else { s }).collect::<Vec<_>>().join("'");
    format!("{}: {message}", p.code)
}

pub fn run(args: &[String]) -> Result<bool, String> {
    let value = |flag: &str| args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)).cloned();
    let dir = value("--marketplace-compile").ok_or("--marketplace-compile <folder of zips>")?;
    let only: Vec<String> = value("--only").map(|s| s.split(',').map(str::to_string).collect()).unwrap_or_default();
    let mut paths: Vec<_> = std::fs::read_dir(&dir).map_err(|e| format!("{dir}: {e}"))?.flatten().map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "zip"))
        .filter(|p| only.is_empty() || p.file_stem().is_some_and(|s| only.iter().any(|o| o == &*s.to_string_lossy())))
        .collect();
    paths.sort();
    let sdk = value("--flutter-sdk").map(PathBuf::from)
        .or_else(|| crate::localrun::detect_sdks("").first().map(|s| s.path.clone()))
        .ok_or("Flutter SDK not found: install Flutter or give it with --flutter-sdk <folder>")?;
    let dart = sdk.join("bin/cache/dart-sdk/bin/dart");
    let dart = if dart.is_file() { dart } else { sdk.join("bin/dart") };
    let jobs: usize = value("--jobs").and_then(|j| j.parse().ok())
        .unwrap_or_else(|| std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).saturating_sub(2).max(1));
    let work = value("--work").map(PathBuf::from).unwrap_or_else(|| std::env::temp_dir().join("fullapp-marketplace-compile"));
    std::fs::create_dir_all(&work).map_err(|e| format!("{}: {e}", work.display()))?;
    // Which templates also build their web app: all, one in n, or those named.
    let web_arg = value("--build-web");
    let builds = |i: usize, id: &str| match web_arg.as_deref() {
        None => false,
        Some("all") => true,
        Some(n) if n.parse::<usize>().is_ok() => i % n.parse::<usize>().unwrap().max(1) == 0,
        Some(list) => list.split(',').any(|x| x == id),
    };
    // The empty Flutter project each template's code goes into (`flutter create`, made once).
    let skeleton = work.join(".skeleton");
    if !skeleton.join("web/index.html").is_file() {
        let _ = std::fs::remove_dir_all(&skeleton);
        std::fs::create_dir_all(&skeleton).map_err(|e| e.to_string())?;
        let flutter = sdk.join("bin/flutter");
        let (ok, log) = output(command(&sdk, &flutter.to_string_lossy(), &["--suppress-analytics", "create", "--platforms=web", "--no-pub", "--empty", "--project-name", "skeleton", "."], &skeleton))?;
        if !ok { return Err(format!("flutter create: {}", tail(&log, 5))) }
    }
    let setup = Setup {
        dart: dart.to_string_lossy().to_string(),
        flutter: sdk.join("bin/flutter").to_string_lossy().to_string(),
        sdk, work, skeleton, keep: args.iter().any(|a| a == "--keep"),
    };
    println!("{} templates, {jobs} at a time, in {}", paths.len(), setup.work.display());
    let next = AtomicUsize::new(0);
    let results: Mutex<Vec<Outcome>> = Mutex::new(vec![]);
    let began = Instant::now();
    std::thread::scope(|s| {
        for _ in 0..jobs.min(paths.len().max(1)) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::SeqCst);
                let Some(path) = paths.get(i) else { break };
                let id = path.file_stem().unwrap_or_default().to_string_lossy().to_string();
                let o = check(&setup, path, builds(i, &id));
                let flag = if o.failed.is_none() && o.errors.is_empty() && !matches!(o.web, Some(Err(_))) { "✓" } else { "✗" };
                let web = match &o.web { None => String::new(), Some(Ok(())) => ", web built".into(), Some(Err(e)) => format!(", web FAILED: {e}") };
                println!("{flag} {} {} — {} errors, {} warnings{web}{} ({:.0} s)", o.id, o.name, o.errors.len(), o.warnings,
                    o.failed.as_ref().map(|f| format!(" — FAILED {f}")).unwrap_or_default(), o.seconds);
                results.lock().unwrap().push(o);
            });
        }
    });
    let mut results = results.into_inner().unwrap();
    results.sort_by(|a, b| a.id.cmp(&b.id));
    let failed = results.iter().filter(|o| o.failed.is_some()).count();
    let with_errors = results.iter().filter(|o| !o.errors.is_empty()).count();
    let errors: usize = results.iter().map(|o| o.errors.len()).sum();
    let built = results.iter().filter(|o| matches!(o.web, Some(Ok(())))).count();
    let web_failed = results.iter().filter(|o| matches!(o.web, Some(Err(_)))).count();
    let clean = results.iter().filter(|o| o.failed.is_none() && o.errors.is_empty() && !matches!(o.web, Some(Err(_)))).count();
    let mut kinds: BTreeMap<String, (usize, std::collections::BTreeSet<String>)> = BTreeMap::new();
    for o in &results {
        for p in &o.errors { let k = kinds.entry(kind(p)).or_default(); k.0 += 1; k.1.insert(o.id.clone()); }
    }
    let mut rows: Vec<_> = kinds.into_iter().collect();
    rows.sort_by(|a, b| b.1.0.cmp(&a.1.0));
    if !rows.is_empty() { println!("\nDart errors, by kind (errors, templates):"); }
    for (k, (n, ids)) in rows.iter().take(80) { println!("  {n:6} {:4}  {k}", ids.len()); }
    for o in results.iter().filter(|o| o.failed.is_some()) { println!("  failed {} {}: {}", o.id, o.name, o.failed.as_deref().unwrap_or_default()); }
    println!("\n{} templates in {:.0} s: {clean} compile, {with_errors} with Dart errors ({errors} errors), {failed} failed before the analysis; web: {built} built, {web_failed} failed",
        results.len(), began.elapsed().as_secs_f32());
    if let Some(out) = value("--json") {
        std::fs::write(&out, serde_json::to_string_pretty(&results).map_err(|e| e.to_string())?).map_err(|e| format!("{out}: {e}"))?;
    }
    Ok(clean == results.len())
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_machine_format_gives_errors_warnings_and_infos() {
        let text = "INFO|LINT|PREFER_CONST|/w/abc/lib/main.dart|3|1|5|Use const\n\
                    ERROR|COMPILE_TIME_ERROR|UNDEFINED_IDENTIFIER|/w/abc/lib/pages/home.dart|12|7|4|Undefined name 'meal'.\n\
                    WARNING|STATIC_WARNING|DEAD_CODE|/w/abc/lib/x.dart|1|1|1|Dead code\n\
                    Analyzing abc...";
        let (errors, warnings, infos) = super::analysis(text);
        assert_eq!((errors.len(), warnings, infos), (1, 1, 1));
        assert_eq!(errors[0].file, "lib/pages/home.dart");
        assert_eq!(errors[0].code, "undefined_identifier");
        assert_eq!(super::kind(&errors[0]), "undefined_identifier: Undefined name '…'.");
    }
}
