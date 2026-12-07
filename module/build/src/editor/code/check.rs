use crate::core::model::Project;
use crate::editor::data::sources::SourceFile;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::hash::{Hash, Hasher};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use crate::editor::Editor;
use crate::run::localrun::LocalRun;

pub const NO_SDK_NOTE: &str = "No Flutter SDK found: custom code is only checked for brackets, strings and stray characters. \
The full check (types, names, imports) needs Flutter: set it up in Local Run › Setup.";

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CodeError {
    pub path: String,
    pub source: Option<String>,
    pub line: usize,
    pub column: usize,
    pub message: String,
    pub code: String,
    #[serde(default)]
    pub origin: Option<crate::export::codegen::source_map::CodeOrigin>,
}

impl CodeError {
    pub fn describe(&self) -> String {
        format!("{}:{}:{}: {} ({})", self.path, self.line, self.column, self.message, self.code)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    Checked { errors: Vec<CodeError>, skipped: bool },
    NoSdk,
    Cancelled,
    Failed(String),
}

fn dart_files(p: &Project) -> impl Iterator<Item = &SourceFile> {
    p.custom_code.iter().filter(|f| !f.exclude && !crate::editor::data::sources::is_server(f))
}

pub fn has_dart_code(p: &Project) -> bool {
    dart_files(p).next().is_some()
}

fn code_key(p: &Project) -> u64 {
    let fp = crate::export::gen_cache::project_fingerprint(p);
    (fp as u64) ^ ((fp >> 64) as u64)
}

static KNOWN: Mutex<Vec<(u64, Vec<CodeError>)>> = Mutex::new(Vec::new());
static GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub fn generation() -> u64 {
    GENERATION.load(std::sync::atomic::Ordering::Relaxed)
}

fn remember(p: &Project, errors: &[CodeError]) {
    let key = code_key(p);
    GENERATION.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let mut known = KNOWN.lock().unwrap();
    known.retain(|(k, _)| *k != key);
    known.push((key, errors.to_vec()));
    if known.len() > 16 {
        known.remove(0);
    }
}

pub fn known_errors(p: &Project) -> Vec<CodeError> {
    let key = code_key(p);
    KNOWN.lock().unwrap().iter().find(|(k, _)| *k == key).map(|(_, e)| e.clone()).unwrap_or_default()
}

pub fn known_error_at(p: &Project, path: &str, line: usize) -> Option<CodeError> {
    known_errors(p).into_iter().find(|e| e.path == path && e.line == line)
}

fn root() -> PathBuf {
    crate::studio::projects_dir().parent().map(|d| d.join("analysis")).unwrap_or_else(|| std::env::temp_dir().join("fullapp-analysis"))
}

pub fn work_dir(p: &Project, owner: &str) -> PathBuf {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    owner.hash(&mut h);
    let name: String = p.package_name.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
    root().join(format!("{}-{:08x}", if name.is_empty() { "app" } else { &name }, h.finish() as u32))
}

pub fn owner_of(project: &Project, path: Option<&Path>) -> String {
    path.and_then(|p| p.file_stem()).map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| project.package_name.clone())
}

pub fn owner_of_agent_file(project: &Project, file: &Path) -> String {
    file.parent().and_then(Path::parent).and_then(|d| std::fs::read_to_string(d.join(".fullapp/owner")).ok())
        .map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).unwrap_or_else(|| project.package_name.clone())
}

pub fn sdk(chosen: Option<&Path>) -> Option<PathBuf> {
    sdk_or(chosen, || if cfg!(test) { None } else { crate::ai::builder::detected_flutter().map(|(p, _)| p) })
}

fn sdk_or(chosen: Option<&Path>, found: impl FnOnce() -> Option<PathBuf>) -> Option<PathBuf> {
    chosen.map(Path::to_path_buf).or_else(found)
}

const AGENT_SDK: &str = ".fullapp/flutter-sdk";

pub fn record_agent_sdk(dir: &Path, chosen: Option<&Path>) {
    let file = dir.join(AGENT_SDK);
    match chosen {
        Some(sdk) => {
            let _ = std::fs::create_dir_all(dir.join(".fullapp"));
            let _ = std::fs::write(&file, sdk.display().to_string());
        }
        None => {
            let _ = std::fs::remove_file(&file);
        }
    }
}

fn agent_sdk(file: &Path) -> Option<PathBuf> {
    let recorded = std::fs::read_to_string(file.parent()?.parent()?.join(AGENT_SDK)).ok()?;
    let sdk = PathBuf::from(recorded.trim());
    (!recorded.trim().is_empty() && sdk.join("bin/flutter").exists()).then_some(sdk)
}

static RUNNING: Mutex<()> = Mutex::new(());

#[derive(Default, Serialize, Deserialize)]
struct Saved {
    fingerprint: String,
    errors: Vec<CodeError>,
}

pub fn check(project: &Project, sdk: Option<&Path>, dir: &Path, cancel: &AtomicBool, force: bool) -> Outcome {
    let Some(sdk) = sdk else { return Outcome::NoSdk };
    let _one = RUNNING.lock().unwrap_or_else(|e| e.into_inner());
    if cancel.load(Ordering::Relaxed) {
        return Outcome::Cancelled;
    }
    let files: Vec<crate::export::codegen::CodeFile> = crate::export::codegen::all_files(project).into_iter()
        .filter(|f| f.path.starts_with("lib/") || f.path == "pubspec.yaml" || f.path == "analysis_options.yaml" || f.path == "l10n.yaml").collect();
    let fingerprint = fingerprint(&files, sdk);
    let saved_path = dir.join(".fullapp/check.json");
    let saved: Saved = std::fs::read_to_string(&saved_path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    if !force && saved.fingerprint == fingerprint {
        remember(project, &saved.errors);
        return Outcome::Checked { errors: saved.errors, skipped: true };
    }
    match analyze(project, &files, sdk, dir, cancel) {
        Ok(errors) => {
            let _ = std::fs::create_dir_all(dir.join(".fullapp"));
            let _ = std::fs::write(&saved_path, serde_json::to_string_pretty(&Saved { fingerprint, errors: errors.clone() }).unwrap_or_default());
            remember(project, &errors);
            Outcome::Checked { errors, skipped: false }
        }
        Err(_) if cancel.load(Ordering::Relaxed) => Outcome::Cancelled,
        Err(e) => {
            let _ = std::fs::remove_file(&saved_path);
            Outcome::Failed(e)
        }
    }
}

fn fingerprint(files: &[crate::export::codegen::CodeFile], sdk: &Path) -> String {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    sdk.hash(&mut h);
    crate::run::localrun::REQUIRED_FLUTTER.hash(&mut h);
    for f in files {
        (&f.path, &f.text).hash(&mut h);
    }
    format!("{:016x}", h.finish())
}

fn analyze(project: &Project, files: &[crate::export::codegen::CodeFile], sdk: &Path, dir: &Path, cancel: &AtomicBool) -> Result<Vec<CodeError>, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("can't create {}: {e}", dir.display()))?;
    touch_and_tidy(dir);
    let pubspec_changed = std::fs::read_to_string(dir.join("pubspec.yaml")).ok().as_deref() != files.iter().find(|f| f.path == "pubspec.yaml").map(|f| f.text.as_str());
    let has_l10n = files.iter().any(|f| f.path == "l10n.yaml");
    let l10n_changed = has_l10n && files.iter()
        .filter(|f| f.path == "l10n.yaml" || (f.path.starts_with("lib/l10n/") && f.path.ends_with(".arb")))
        .any(|f| std::fs::read_to_string(dir.join(&f.path)).ok().as_deref() != Some(f.text.as_str()));
    for f in files {
        let path = dir.join(&f.path);
        if std::fs::read_to_string(&path).ok().as_deref() != Some(f.text.as_str()) {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            std::fs::write(&path, &f.text).map_err(|e| format!("can't write {}: {e}", path.display()))?;
        }
    }
    if !has_l10n {
        let _ = std::fs::remove_file(dir.join("l10n.yaml"));
    }
    let mut wanted: std::collections::HashSet<PathBuf> = files.iter().map(|f| dir.join(&f.path)).collect();
    let stale_arb = has_l10n && std::fs::read_dir(dir.join("lib/l10n")).ok().into_iter().flatten().flatten()
        .map(|e| e.path())
        .any(|p| p.extension().is_some_and(|ext| ext == "arb") && !wanted.contains(&p));
    let needs_l10n = has_l10n && (l10n_changed || stale_arb || pubspec_changed || !dir.join("lib/l10n/app_localizations.dart").exists());
    if has_l10n && !needs_l10n {
        if let Ok(entries) = std::fs::read_dir(dir.join("lib/l10n")) {
            for p in entries.flatten().map(|e| e.path()) {
                if p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("app_localizations") && n.ends_with(".dart")) {
                    wanted.insert(p);
                }
            }
        }
    }
    remove_others(&dir.join("lib"), &wanted);
    if pubspec_changed || !dir.join(".dart_tool/package_config.json").exists() {
        if run(sdk, "flutter", &["pub", "get", "--offline"], dir, cancel, Duration::from_secs(300)).is_err() {
            if cancel.load(Ordering::Relaxed) {
                return Err("cancelled".into());
            }
            if let Err(e) = run(sdk, "flutter", &["pub", "get"], dir, cancel, Duration::from_secs(300)) {
                let relaxed = std::fs::read_to_string(dir.join("pubspec.yaml")).ok().and_then(|t| crate::export::codegen::relaxed_pubspec(&t, project));
                let retried = match relaxed {
                    Some(text) => {
                        let _ = std::fs::write(dir.join("pubspec.yaml"), text);
                        run(sdk, "flutter", &["pub", "get"], dir, cancel, Duration::from_secs(300)).is_ok()
                    }
                    None => false,
                };
                if !retried {
                    return Ok(vec![CodeError {
                        path: "pubspec.yaml".into(),
                        source: None,
                        line: 1,
                        column: 1,
                        message: format!("Package resolution failed (flutter pub get): {}", last_lines(&e)),
                        code: "pub_get_failed".into(),
                        origin: Some(crate::export::codegen::source_map::CodeOrigin::Dependencies),
                    }]);
                }
            }
        }
    }
    if needs_l10n && (l10n_changed || stale_arb || !dir.join("lib/l10n/app_localizations.dart").exists()) {
        if let Err(e) = run(sdk, "flutter", &["gen-l10n"], dir, cancel, Duration::from_secs(120)) {
            if cancel.load(Ordering::Relaxed) {
                return Err("cancelled".into());
            }
            return Ok(vec![CodeError {
                path: "l10n.yaml".into(),
                source: None,
                line: 1,
                column: 1,
                message: format!("Localization generation failed (flutter gen-l10n): {}", last_lines(&e)),
                code: "gen_l10n_failed".into(),
                origin: Some(crate::export::codegen::source_map::CodeOrigin::Languages),
            }]);
        }
    }
    let out = match run(sdk, "dart", &["analyze", "--format=machine", "."], dir, cancel, Duration::from_secs(300)) {
        Ok(out) => out,
        Err(out) if !cancel.load(Ordering::Relaxed) && out.contains('|') => out,
        Err(e) => return Err(format!("dart analyze failed: {}", last_lines(&e))),
    };
    Ok(errors_of(project, files, dir, &out))
}

fn last_lines(out: &str) -> String {
    let lines: Vec<&str> = out.lines().filter(|l| !l.trim().is_empty()).collect();
    lines[lines.len().saturating_sub(4)..].join(" / ")
}

fn touch_and_tidy(dir: &Path) {
    let _ = std::fs::create_dir_all(dir.join(".fullapp"));
    let _ = std::fs::write(dir.join(".fullapp/used"), crate::studio::now_secs_pub().to_string());
    let Ok(entries) = std::fs::read_dir(root()) else { return };
    let now = crate::studio::now_secs_pub();
    for e in entries.flatten() {
        let used = std::fs::read_to_string(e.path().join(".fullapp/used")).ok().and_then(|t| t.trim().parse::<u64>().ok());
        if used.is_some_and(|t| now.saturating_sub(t) > 30 * 24 * 3600) {
            let _ = std::fs::remove_dir_all(e.path());
        }
    }
}

fn remove_others(dir: &Path, wanted: &std::collections::HashSet<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let path = e.path();
        if path.is_dir() {
            remove_others(&path, wanted);
            let _ = std::fs::remove_dir(&path);
        } else if !wanted.contains(&path) {
            let _ = std::fs::remove_file(&path);
        }
    }
}

fn errors_of(project: &Project, files: &[crate::export::codegen::CodeFile], dir: &Path, out: &str) -> Vec<CodeError> {
    use crate::export::codegen::source_map::{CodeOrigin, ProjectMap};
    let sources: HashMap<String, &SourceFile> = dart_files(project).map(|f| (crate::editor::data::sources::source_path(f), f)).collect();
    let texts: HashMap<&str, &str> = files.iter().map(|f| (f.path.as_str(), f.text.as_str())).collect();
    let dir = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    let mut source_map: Option<ProjectMap> = None;
    let mut errors = vec![];
    for line in out.lines() {
        let fields = split_machine(line);
        if fields.len() < 8 || fields[0] != "ERROR" {
            continue;
        }
        let file = Path::new(&fields[3]);
        let file = std::fs::canonicalize(file).unwrap_or_else(|_| file.to_path_buf());
        let Ok(relative) = file.strip_prefix(&dir) else { continue };
        let path = relative.to_string_lossy().replace('\\', "/");
        let (Ok(line), Ok(column)) = (fields[4].parse::<usize>(), fields[5].parse::<usize>()) else { continue };
        let (source, shown, origin) = match sources.get(&path) {
            Some(f) => {
                let code = crate::editor::data::sources::exported_custom_code(project, &f.source);
                let origins = match texts.get(path.as_str()) {
                    Some(exported) => crate::editor::data::sources::line_origins(&code, exported),
                    None => crate::editor::data::sources::exported_lines(&crate::export::codegen::Names::STANDARD, &code),
                };
                let shown = origins.get(line.wrapping_sub(1)).copied().unwrap_or(line);
                (Some(f.name.clone()), shown, Some(CodeOrigin::CustomCode { name: f.name.clone() }))
            }
            None => {
                let map = source_map.get_or_insert_with(|| ProjectMap::build(project));
                let origin = map.locate(project, &path, line);
                (None, line, Some(origin))
            }
        };
        let error = CodeError { path, source, line: shown, column, message: fields[7].clone(), code: fields[2].to_lowercase(), origin };
        if !errors.contains(&error) {
            errors.push(error);
        }
    }
    errors
}

#[cfg(test)]
fn names_word(text: &str, name: &str) -> bool {
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '$';
    text.match_indices(name).any(|(i, _)| {
        !text[..i].chars().next_back().is_some_and(word) && !text[i + name.len()..].chars().next().is_some_and(word)
    })
}

fn split_machine(line: &str) -> Vec<String> {
    let mut fields = vec![String::new()];
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => if let Some(n) = chars.next() { fields.last_mut().unwrap().push(n) },
            '|' if fields.len() < 8 => fields.push(String::new()),
            c => fields.last_mut().unwrap().push(c),
        }
    }
    fields
}

fn run(sdk: &Path, tool: &str, args: &[&str], dir: &Path, cancel: &AtomicBool, limit: Duration) -> Result<String, String> {
    let program = sdk.join("bin").join(if cfg!(windows) { format!("{tool}.bat") } else { tool.to_string() });
    let mut cmd = Command::new(&program);
    if tool == "flutter" {
        cmd.arg("--suppress-analytics");
    }
    cmd.args(args).current_dir(dir).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .env("FLUTTER_SUPPRESS_ANALYTICS", "true").env("CI", "true")
        .env("PATH", format!("{}{}{}", sdk.join("bin").display(), if cfg!(windows) { ";" } else { ":" }, std::env::var("PATH").unwrap_or_default()));
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    let mut child = cmd.spawn().map_err(|e| format!("can't start {}: {e}", program.display()))?;
    let out: Arc<Mutex<String>> = Default::default();
    let readers: Vec<_> = [child.stdout.take().map(|s| Box::new(s) as Box<dyn Read + Send>), child.stderr.take().map(|s| Box::new(s) as Box<dyn Read + Send>)]
        .into_iter().flatten().map(|stream| {
            let out = out.clone();
            std::thread::spawn(move || {
                for line in BufReader::new(stream).lines().map_while(Result::ok) {
                    let mut o = out.lock().unwrap();
                    o.push_str(&line);
                    o.push('\n');
                }
            })
        }).collect();
    let began = Instant::now();
    let status = loop {
        if cancel.load(Ordering::Relaxed) || began.elapsed() > limit {
            end_group(&mut child);
            let _ = child.wait();
            for r in readers { let _ = r.join(); }
            return Err(if cancel.load(Ordering::Relaxed) { "cancelled".into() } else { format!("{tool} {} took more than {} s", args.join(" "), limit.as_secs()) });
        }
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => std::thread::sleep(Duration::from_millis(20)),
            Err(e) => {
                end_group(&mut child);
                return Err(e.to_string());
            }
        }
    };
    for r in readers {
        let _ = r.join();
    }
    let out = std::mem::take(&mut *out.lock().unwrap());
    if status.success() { Ok(out) } else { Err(out) }
}

fn end_group(child: &mut std::process::Child) {
    #[cfg(unix)]
    {
        let _ = Command::new("/bin/kill").args(["-KILL", "--", &format!("-{}", child.id())]).stdout(Stdio::null()).stderr(Stdio::null()).status();
    }
    let _ = child.kill();
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum State {
    #[default]
    Idle,
    Running,
    Done { errors: usize, seconds: f32, skipped: bool },
    NoSdk,
    Failed(String),
}

#[derive(Default)]
pub struct Checker {
    state: Arc<Mutex<(u64, State)>>,
    cancel: Arc<AtomicBool>,
}

impl Checker {
    pub fn state(&self) -> State {
        self.state.lock().unwrap().1.clone()
    }

    pub fn request(&mut self, project: &Project, sdk: Option<PathBuf>, dir: PathBuf, force: bool, ctx: Option<egui::Context>) {
        self.cancel.store(true, Ordering::Relaxed);
        self.cancel = Arc::new(AtomicBool::new(false));
        let generation = {
            let mut s = self.state.lock().unwrap();
            s.0 += 1;
            s.1 = State::Running;
            s.0
        };
        let (state, cancel, project) = (self.state.clone(), self.cancel.clone(), project.clone());
        std::thread::spawn(move || {
            let began = Instant::now();
            let outcome = check(&project, sdk.as_deref(), &dir, &cancel, force);
            let mut s = state.lock().unwrap();
            if s.0 != generation {
                return;
            }
            s.1 = match outcome {
                Outcome::Checked { errors, skipped } => State::Done { errors: errors.len(), seconds: began.elapsed().as_secs_f32(), skipped },
                Outcome::NoSdk => State::NoSdk,
                Outcome::Cancelled => return,
                Outcome::Failed(e) => State::Failed(e),
            };
            drop(s);
            if let Some(ctx) = ctx {
                ctx.request_repaint();
            }
        });
    }

    pub fn wait(&self, limit: Duration) -> State {
        let began = Instant::now();
        while self.state() == State::Running && began.elapsed() < limit {
            std::thread::sleep(Duration::from_millis(20));
        }
        self.state()
    }
}

pub fn request_for_app(local: &mut LocalRun, code_check: &mut Checker, editor: &mut Editor, force: bool, ctx: Option<egui::Context>) {
    let sdk = sdk(local.chosen_sdk().map(|s| s.path).as_deref());
    let dir = work_dir(&editor.project, &owner_of(&editor.project, editor.path.as_deref()));
    code_check.request(&editor.project, sdk, dir, force, ctx);
}

pub fn check_for_agent(project: &Project, file: &Path) -> Option<String> {
    let sdk = sdk(agent_sdk(file).as_deref());
    if sdk.is_none() && !has_dart_code(project) {
        return None;
    }
    let dir = work_dir(project, &owner_of_agent_file(project, file));
    match check(project, sdk.as_deref(), &dir, &AtomicBool::new(false), false) {
        Outcome::Checked { .. } | Outcome::Cancelled => None,
        Outcome::NoSdk => Some(format!("Note: {NO_SDK_NOTE}")),
        Outcome::Failed(e) => Some(format!("Note: the project couldn't be checked by Dart's analyzer ({e}); only static checks ran.")),
    }
}

pub fn errors_in(project: &Project, name: &str) -> BTreeMap<usize, Vec<CodeError>> {
    let mut by_line: BTreeMap<usize, Vec<CodeError>> = BTreeMap::new();
    for e in known_errors(project).into_iter().filter(|e| e.source.as_deref() == Some(name)) {
        by_line.entry(e.line).or_default().push(e);
    }
    by_line
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_with_a_type_error() -> Project {
        let mut p = crate::editor::code::custom::sample_project();
        let action = p.custom_code.iter_mut().find(|f| f.name == "uppercaseMessage").unwrap();
        action.source = action.source.replace("return message.toUpperCase();", "int count = message;\n  return mesage.toUpperCase();");
        assert!(crate::editor::code::custom::syntax_error(&action.source).is_none());
        p
    }

    #[test]
    fn without_flutter_only_the_syntax_is_checked_and_it_says_so() {
        let p = sample_with_a_type_error();
        let dir = std::env::temp_dir().join(format!("fullapp-check-nosdk-{}", std::process::id()));
        assert_eq!(check(&p, None, &dir, &AtomicBool::new(false), false), Outcome::NoSdk);
        assert!(!dir.exists(), "nothing is written without an SDK");
        let file = dir.join("fullapp/project.json");
        let note = check_for_agent(&p, &file).unwrap();
        assert!(note.contains("No Flutter SDK found") && note.contains("needs Flutter"), "{note}");
        assert!(check_for_agent(&crate::core::model::Project::blank("Plain"), &file).is_none());
        let mut broken = p.clone();
        broken.custom_code[1].source.push_str("\nè¨olpèok\n");
        assert!(crate::core::diagnostics::export_groups(&broken).iter().flatten().any(|e| e.starts_with("uppercaseMessage: line ") && e.contains("isn't Dart")));
        let mut checker = Checker::default();
        checker.request(&p, None, dir.clone(), false, None);
        assert_eq!(checker.wait(Duration::from_secs(10)), State::NoSdk);
    }

    #[test]
    fn the_analyzer_output_is_read_for_the_whole_project() {
        let p = sample_with_a_type_error();
        let files = crate::export::codegen::all_files(&p);
        let dir = std::env::temp_dir().join(format!("fullapp-check-parse-{}", std::process::id()));
        let at = |f: &str| format!("{}/{f}", dir.display());
        let out = [
            format!("ERROR|COMPILE_TIME_ERROR|UNDEFINED_IDENTIFIER|{}|6|10|6|Undefined name 'mesage'.", at("lib/custom_code/actions/uppercase_message.dart")),
            format!("WARNING|STATIC_WARNING|UNUSED_IMPORT|{}|1|8|31|Unused import: 'package:flutter/material.dart'.", at("lib/main.dart")),
            format!("ERROR|COMPILE_TIME_ERROR|SOMETHING|{}|1|1|1|An error in generated main.dart.", at("lib/main.dart")),
            format!("ERROR|COMPILE_TIME_ERROR|X|{}|2|1|1|A message with a \\| in it.", at("lib/custom_code/actions/index.dart")),
        ].join("\n");
        let errors = errors_of(&p, &files, &dir, &out);
        assert_eq!(errors.len(), 3, "{errors:?}");
        assert_eq!(errors[0].source.as_deref(), Some("uppercaseMessage"));
        assert_eq!(errors[0].describe(), "lib/custom_code/actions/uppercase_message.dart:6:10: Undefined name 'mesage'. (undefined_identifier)");
        assert_eq!(errors[1].path, "lib/main.dart");
        assert_eq!(errors[2].message, "A message with a | in it.");
        assert!(names_word("await actions.uppercaseMessage(context)", "uppercaseMessage"));
        assert!(!names_word("uppercaseMessages", "uppercaseMessage"));
    }

    #[test]
    fn an_error_is_shown_at_its_line_in_the_editor() {
        let source = "import '/backend/backend.dart';\nimport 'package:flutter/material.dart';\n\nvoid f() {\n  x;\n}\n";
        let exported = crate::editor::data::sources::exported_source(&crate::export::codegen::Names::STANDARD, source);
        assert_eq!(exported.lines().nth(3), Some("  x;"));
        assert_eq!(crate::editor::data::sources::exported_lines(&crate::export::codegen::Names::STANDARD, source)[3], 5);
        assert_eq!(crate::editor::data::sources::line_origins(source, &exported)[3], 5);
        let code = "import '/core/util.dart';\nimport '/core/app_theme.dart';\nimport 'package:flutter/material.dart';\n\nvoid f(BuildContext context) {\n  final s = AppState();\n  x;\n}\n";
        let exported = "import 'package:flutter/material.dart';\nimport '/core/dates.dart';\n\nvoid f(BuildContext context) {\n  final s = AppState.instance;\n  x;\n}\n";
        assert_eq!(crate::editor::data::sources::line_origins(code, exported), vec![3, 3, 4, 5, 6, 7, 8]);
    }

    fn visible_texts(out: &egui::FullOutput) -> Vec<String> {
        fn walk(shape: &egui::Shape, out: &mut Vec<String>) {
            match shape {
                egui::Shape::Text(t) => out.push(t.galley.job.text.clone()),
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| walk(s, out)),
                _ => {}
            }
        }
        let mut texts = vec![];
        out.shapes.iter().for_each(|s| walk(&s.shape, &mut texts));
        texts
    }

    fn editor_on(p: Project) -> (egui::Context, crate::studio::FlowApp) {
        let ctx = egui::Context::default();
        let mut app = crate::studio::FlowApp::for_test(&ctx, p);
        app.no_save = true;
        crate::editor::code::file_editor::open(&mut app.schema, &mut app.editor, "lib/custom_code/actions/uppercase_message.dart");
        (ctx, app)
    }

    fn draw(ctx: &egui::Context, app: &mut crate::studio::FlowApp) -> Vec<String> {
        for _ in 0..3 { crate::gate::audit::ui_test::frame(ctx, app, [1600.0, 1000.0], vec![]); }
        visible_texts(&crate::gate::audit::ui_test::frame(ctx, app, [1600.0, 1000.0], vec![]))
    }

    #[test]
    fn without_flutter_the_editor_says_so_and_shows_the_syntax_error() {
        let mut p = sample_with_a_type_error();
        let action = p.custom_code.iter_mut().find(|f| f.name == "uppercaseMessage").unwrap();
        action.source.push_str("\nè\n");
        let line = action.source.lines().count();
        let (ctx, mut app) = editor_on(p);
        request_for_app(&mut app.local, &mut app.code_check, &mut app.editor, false, None);
        assert_eq!(app.code_check.wait(Duration::from_secs(10)), State::NoSdk);
        let texts = draw(&ctx, &mut app);
        assert!(texts.iter().any(|t| t == NO_SDK_NOTE), "{texts:?}");
        assert!(texts.iter().any(|t| *t == format!("Line {line}: « è » isn't Dart outside a string or a comment")), "{texts:?}");
    }

    #[test]
    fn opening_a_custom_code_line_puts_the_cursor_on_it() {
        let mut p = crate::editor::code::custom::sample_project();
        p.package_name = "open_line".into();
        let action = p.custom_code.iter().find(|f| f.name == "uppercaseMessage").unwrap();
        let path = crate::editor::data::sources::source_path(action);
        let line = action.source.lines().position(|l| l.contains("toUpperCase")).unwrap() + 1;
        assert!(line > 1);
        let ctx = egui::Context::default();
        let mut app = crate::studio::FlowApp::for_test(&ctx, p);
        app.no_save = true;
        assert!(crate::editor::code::file_editor::open_at(&mut app.schema, &mut app.editor, &path, line));
        assert!(crate::editor::code::file_editor::active(&app));
        assert_eq!(app.file_editor.path.as_deref(), Some(path.as_str()));
        for _ in 0..3 { crate::gate::audit::ui_test::frame(&ctx, &mut app, [1600.0, 1000.0], vec![]); }
        assert!(app.file_editor.goto_line.is_none(), "the line was shown");
        let source = &app.project.custom_code.iter().find(|f| f.name == "uppercaseMessage").unwrap().source;
        let state = egui::TextEdit::load_state(&ctx, egui::Id::new(("ce-source", path.as_str()))).expect("the code editor is drawn");
        let at = state.cursor.char_range().expect("a cursor").primary.index;
        assert_eq!(at, crate::editor::code::custom_editor::line_start(source, line));
        assert_eq!(source.chars().take(at).filter(|c| *c == '\n').count() + 1, line);
        assert!(!crate::editor::code::file_editor::open_at(&mut app.schema, &mut app.editor, "lib/pages/home_page.dart", 3));
    }

    #[cfg(unix)]
    fn fake_sdk(root: &Path) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::remove_dir_all(root);
        std::fs::create_dir_all(root.join("bin")).unwrap();
        std::fs::write(root.join("version"), "3.0.0\n").unwrap();
        let log = root.join("calls.log");
        let flutter = format!("#!/bin/sh\necho \"flutter $*\" >> '{}'\nexit 0\n", log.display());
        let dart = format!("#!/bin/sh\necho \"dart $*\" >> '{}'\necho \"ERROR|COMPILE_TIME_ERROR|UNDEFINED_IDENTIFIER|$(pwd -P)/lib/custom_code/actions/uppercase_message.dart|3|5|6|Undefined name 'fromTheFakeSdk'.\"\nexit 3\n", log.display());
        for (name, text) in [("flutter", flutter), ("dart", dart)] {
            std::fs::write(root.join("bin").join(name), text).unwrap();
            std::fs::set_permissions(root.join("bin").join(name), std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        root.to_path_buf()
    }

    #[cfg(unix)]
    #[test]
    fn the_check_uses_the_sdk_chosen_for_local_run() {
        let base = std::env::temp_dir().join(format!("fullapp-check-chosen-sdk-{}", std::process::id()));
        let sdk = fake_sdk(&base.join("my flutter"));
        let calls = || std::fs::read_to_string(sdk.join("calls.log")).unwrap_or_default();
        let from_fake = |p: &Project| known_errors(p).iter().any(|e| e.message == "Undefined name 'fromTheFakeSdk'." && e.source.as_deref() == Some("uppercaseMessage"));
        let found = PathBuf::from("/found/flutter");
        assert_eq!(sdk_or(Some(&sdk), || Some(found.clone())), Some(sdk.clone()));
        assert_eq!(sdk_or(None, || Some(found.clone())), Some(found.clone()));
        let mut local = crate::run::localrun::LocalRun { custom_sdk: sdk.display().to_string(), ..Default::default() };
        assert_eq!(local.chosen_sdk().map(|s| s.path), Some(sdk.clone()));
        local.refresh_detection();
        assert_eq!(local.chosen_sdk().map(|s| (s.path, s.version)), Some((sdk.clone(), "3.0.0".into())));
        assert_eq!(local.current_sdk().map(|s| s.path.clone()), Some(sdk.clone()), "Local Run builds with it");
        let none = crate::run::localrun::LocalRun { custom_sdk: base.join("missing").display().to_string(), ..Default::default() };
        assert!(none.chosen_sdk().is_none());

        let mut p = crate::editor::code::custom::sample_project();
        p.package_name = "chosen_sdk_check".into();
        let work = work_dir(&p, &owner_of(&p, None));
        let _ = std::fs::remove_dir_all(&work);
        let folder = base.join("agent");
        assert!(crate::ai::builder::write_project_file(&folder, &p).is_some());
        let file = folder.join(crate::ai::builder::PROJECT_FILE);
        let (_ctx, mut app) = editor_on(p.clone());
        app.local.custom_sdk = sdk.display().to_string();
        app.local.refresh_detection();
        request_for_app(&mut app.local, &mut app.code_check, &mut app.editor, false, None);
        let state = app.code_check.wait(Duration::from_secs(60));
        assert!(matches!(state, State::Done { errors: 1, skipped: false, .. }), "{state:?}");
        assert!(from_fake(&app.project), "{:?}", known_errors(&app.project));
        assert!(calls().contains("dart analyze --format=machine ."), "{}", calls());
        let _ = std::fs::remove_dir_all(&work);
        std::fs::write(sdk.join("calls.log"), "").unwrap();
        crate::editor::code::check::record_agent_sdk(&folder, Some(&sdk));
        let (ok, report) = crate::ai::builder::check_report(&file);
        assert!(!ok && report.contains("Undefined name 'fromTheFakeSdk'."), "{report}");
        assert!(calls().contains("dart analyze"), "{}", calls());
        crate::editor::code::check::record_agent_sdk(&folder, None);
        assert!(agent_sdk(&file).is_none());
        let (_, report) = crate::ai::builder::check_report(&file);
        assert!(report.contains(NO_SDK_NOTE), "{report}");
        let _ = std::fs::remove_dir_all(&work);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[cfg(unix)]
    #[test]
    fn localized_projects_keep_l10n_yaml_and_generated_localizations() {
        use std::os::unix::fs::PermissionsExt;
        let base = std::env::temp_dir().join(format!("fullapp-check-l10n-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let sdk = base.join("sdk");
        let work = base.join("work");
        std::fs::create_dir_all(sdk.join("bin")).unwrap();
        let log = sdk.join("calls.log");
        let flutter = format!(
            "#!/bin/sh\necho \"flutter $*\" >> '{}'\ncase \"$*\" in\n  *\"pub get\"*) mkdir -p .dart_tool && echo '{{}}' > .dart_tool/package_config.json ;;\n  *\"gen-l10n\"*) mkdir -p lib/l10n && echo '// generated' > lib/l10n/app_localizations.dart ;;\nesac\nexit 0\n",
            log.display()
        );
        let dart = format!(
            "#!/bin/sh\necho \"dart $*\" >> '{}'\ntest -f l10n.yaml || {{ echo 'missing l10n.yaml' >&2; exit 2; }}\ntest -f lib/l10n/app_localizations.dart || {{ echo 'missing app_localizations.dart' >&2; exit 2; }}\nexit 0\n",
            log.display()
        );
        for (name, text) in [("flutter", flutter), ("dart", dart)] {
            std::fs::write(sdk.join("bin").join(name), text).unwrap();
            std::fs::set_permissions(sdk.join("bin").join(name), std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        use crate::core::model::{Kind, Node};
        let mut p = Project::blank("MultiLang");
        crate::core::project_setting::lang::LIST.set_rows(&mut p, &[vec!["en".into()], vec!["fr".into()]]);
        p.pages[0].root.children.push(Node::new(Kind::Text).with(|pr| *pr.text_mut() = "Hello".into()));
        let Outcome::Checked { errors, skipped } = check(&p, Some(&sdk), &work, &AtomicBool::new(false), false) else {
            panic!("first check failed");
        };
        assert!(!skipped && errors.is_empty(), "{errors:?}");
        assert!(work.join("l10n.yaml").is_file(), "l10n.yaml doit être copié");
        assert!(work.join("lib/l10n/app_localizations.dart").is_file(), "app_localizations.dart doit être généré");
        let calls = std::fs::read_to_string(&log).unwrap();
        assert!(calls.contains("gen-l10n"), "{calls}");

        // Second check after editing a page widget (without changing .arb or pubspec):
        // generated app_localizations.dart must be preserved and gen-l10n should not need to re-run.
        std::fs::write(&log, "").unwrap();
        p.pages[0].root.children.push(Node::new(Kind::Spacer));
        let Outcome::Checked { errors, skipped } = check(&p, Some(&sdk), &work, &AtomicBool::new(false), false) else {
            panic!("second check failed");
        };
        assert!(!skipped && errors.is_empty(), "{errors:?}");
        assert!(work.join("lib/l10n/app_localizations.dart").is_file(), "app_localizations.dart doit être conservé");
        let calls2 = std::fs::read_to_string(&log).unwrap();
        assert!(!calls2.contains("gen-l10n"), "gen-l10n ne doit pas tourner inutilement: {calls2}");

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn check_report_resolves_sibling_media_folder_for_standalone_project() {
        let base = std::env::temp_dir().join(format!("fullapp-check-media-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("app.media")).unwrap();
        std::fs::write(base.join("app.media/logo.png"), b"\x89PNG\r\n\x1a\n").unwrap();
        let mut p = Project::blank("MediaCheck");
        p.assets.push("app.media/logo.png".into());
        let file = base.join("app.json");
        std::fs::write(&file, crate::core::model::project_to_json(&p)).unwrap();
        let (_, report) = crate::ai::builder::check_report(&file);
        assert!(!report.contains("Image unavailable"), "{report}");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    #[ignore = "needs a Flutter SDK (runs flutter pub get and dart analyze, seconds)"]
    fn a_type_error_in_a_custom_action_is_found_without_run() {
        let sdks = crate::run::localrun::detect_sdks("");
        let sdk = sdks.iter().find(|s| s.version == crate::run::localrun::REQUIRED_FLUTTER).or(sdks.first()).expect("no Flutter SDK found").path.clone();
        let dir = std::env::temp_dir().join(format!("fullapp-check-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let p = sample_with_a_type_error();
        let began = Instant::now();
        let Outcome::Checked { errors, skipped } = check(&p, Some(&sdk), &dir, &AtomicBool::new(false), false) else { panic!("not checked") };
        let cold = began.elapsed();
        assert!(!skipped);
        let found: Vec<String> = errors.iter().map(CodeError::describe).collect();
        assert!(errors.iter().any(|e| e.code == "invalid_assignment" && e.source.as_deref() == Some("uppercaseMessage")), "{found:?}");
        assert!(errors.iter().any(|e| e.code == "undefined_identifier" && e.message.contains("mesage")), "{found:?}");
        let action = p.custom_code.iter().find(|f| f.name == "uppercaseMessage").unwrap();
        let line = action.source.lines().position(|l| l.contains("mesage")).unwrap() + 1;
        assert!(errors.iter().any(|e| e.line == line && e.code == "undefined_identifier"), "{found:?} (line {line})");
        assert!(errors.iter().all(|e| e.path.starts_with("lib/custom_code/")), "{found:?}");
        let d = crate::core::diagnostics::of_project(&p);
        assert!(d.iter().any(|d| d.severity == crate::core::diagnostics::Severity::Error && d.file == Some(("lib/custom_code/actions/uppercase_message.dart".into(), line))), "{d:?}");
        let began = Instant::now();
        let again = check(&p, Some(&sdk), &dir, &AtomicBool::new(false), false);
        assert_eq!(again, Outcome::Checked { errors: errors.clone(), skipped: true });
        assert!(began.elapsed() < Duration::from_secs(2), "{:?}", began.elapsed());
        let began = Instant::now();
        let Outcome::Checked { skipped: false, .. } = check(&p, Some(&sdk), &dir, &AtomicBool::new(false), true) else { panic!("not run again") };
        let warm = began.elapsed();
        let fixed = crate::editor::code::custom::sample_project();
        assert_eq!(check(&fixed, Some(&sdk), &dir, &AtomicBool::new(false), false), Outcome::Checked { errors: vec![], skipped: false });
        assert!(crate::core::diagnostics::of_project(&fixed).iter().all(|d| d.file.is_none()));
        let mut checker = Checker::default();
        checker.request(&fixed, Some(sdk.clone()), dir.clone(), true, None);
        checker.request(&p, Some(sdk.clone()), dir.clone(), false, None);
        assert_eq!(checker.state(), State::Running);
        let State::Done { errors: n, .. } = checker.wait(Duration::from_secs(300)) else { panic!("{:?}", checker.state()) };
        assert_eq!(n, errors.len());
        let (ctx, mut app) = editor_on(p.clone());
        app.local.sdks = vec![crate::run::localrun::Sdk { path: sdk.clone(), version: crate::run::localrun::REQUIRED_FLUTTER.into(), source: "test".into() }];
        app.local.sdk = 0;
        crate::editor::code::check::request_for_app(&mut app.local, &mut app.code_check, &mut app.editor, false, None);
        let state = app.code_check.wait(Duration::from_secs(300));
        assert!(matches!(state, State::Done { errors: 2.., .. }), "{state:?}");
        let texts = draw(&ctx, &mut app);
        assert!(texts.iter().any(|t| t.starts_with(&format!("Line {line}: Undefined name 'mesage'."))), "{texts:?}");
        crate::run::localrun::start_export_for_test(&mut app.local, &mut app.editor, &ctx);
        let task = app.local.export_task.lock().unwrap().clone();
        assert_eq!(task.code, Some(1));
        assert!(!task.running && task.lines.iter().any(|l| l.contains("Undefined name 'mesage'")) && task.lines.last().map(String::as_str) == Some(crate::run::localrun::CUSTOM_CODE_ERRORS), "{:?}", task.lines);
        let export_dir = std::env::temp_dir().join(format!("fullapp-check-run-{}", std::process::id()));
        app.local.export_dir = export_dir.display().to_string();
        app.project.setup().custom_code[1].source.push_str("\n// changed\n");
        assert!(known_errors(&app.project).is_empty());
        crate::run::localrun::start_export_for_test(&mut app.local, &mut app.editor, &ctx);
        let began = Instant::now();
        while app.local.export_task.lock().unwrap().running {
            assert!(began.elapsed() < Duration::from_secs(300), "Local Run's check didn't end");
            std::thread::sleep(Duration::from_millis(50));
        }
        let task = app.local.export_task.lock().unwrap().clone();
        assert_eq!(task.code, Some(1), "{:?}", task.lines);
        assert!(task.lines.iter().any(|l| l == "[CLI INFO] Checking custom code...") && task.lines.iter().any(|l| l.contains("Undefined name 'mesage'"))
            && task.lines.iter().any(|l| l == crate::run::localrun::CUSTOM_CODE_ERRORS) && !task.lines.iter().any(|l| l.starts_with("$ ")) && !export_dir.exists(), "{:?}", task.lines);
        let _ = std::fs::remove_dir_all(work_dir(&app.project, &owner_of(&app.project, None)));
        eprintln!("custom_sample: cold {:.1} s, warm {:.1} s", cold.as_secs_f32(), warm.as_secs_f32());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
