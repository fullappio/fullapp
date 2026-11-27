//! Custom code checked by Dart's own analyzer (PLAN_CODE_PROPRE.md, phase 3): a custom action, function or widget is
//! checked when it is saved, not minutes later when Local Run builds the app.
//!
//! The project's Dart (`codegen::all_files`: lib/, pubspec.yaml, analysis_options.yaml) is written to a work folder of
//! the project, kept from one check to the next (`work_dir`); `flutter pub get --offline` runs when pubspec.yaml
//! changed, then `dart analyze`, which ends with the check: nothing stays in memory. Only the errors in lib/custom_code/
//! are kept, and those the custom code makes elsewhere (a line that names one of its actions, functions or widgets).
//! A check whose fingerprint (the generated code but the pages and components, and the SDK) is the one of the last
//! check isn't run again: its errors are read back from the work folder (`.fullapp/check.json`).
//!
//! The errors known for a project's custom code (`known_errors`) join the project's diagnostics
//! (`diagnostics::of_project`), the custom code editor shows them at their line, Local Run stops on them, and the
//! agent's check (`ai_builder::check_report`, the MCP tool get_diagnostics) lists them; clicked in the status bar, one
//! opens its custom code at its line (`file_editor::open_at`). The SDK is the one chosen for Local Run, else the one
//! found on this computer (`sdk`). Without a Flutter SDK, only `custom::syntax_error` checks the code (`NO_SDK_NOTE`
//! says so).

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

/// What is said where the full check can't run.
pub const NO_SDK_NOTE: &str = "No Flutter SDK found: custom code is only checked for brackets, strings and stray characters. \
The full check (types, names, imports) needs Flutter: set it up in Local Run › Setup.";

/// An error of Dart's analyzer that the custom code makes.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CodeError {
    /// The file of the app, as exported: lib/custom_code/actions/my_action.dart, or another file the custom code broke.
    pub path: String,
    /// The custom code file (its name) the error is in; `line` is then the line of its source, as the editor shows it.
    pub source: Option<String>,
    pub line: usize,
    pub column: usize,
    /// The analyzer's message.
    pub message: String,
    /// The analyzer's code, lower case (undefined_identifier).
    pub code: String,
}

impl CodeError {
    /// "lib/custom_code/actions/my_action.dart:12:5: Undefined name 'x'. (undefined_identifier)"
    pub fn describe(&self) -> String {
        format!("{}:{}:{}: {} ({})", self.path, self.line, self.column, self.message, self.code)
    }
}

/// What a check found.
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    /// `skipped`: nothing changed since the last check, whose errors these are.
    Checked { errors: Vec<CodeError>, skipped: bool },
    /// No Flutter SDK: `custom::syntax_error` is the only check.
    NoSdk,
    /// A newer check replaced this one.
    Cancelled,
    /// The check couldn't run (pub get failed…): said, never taken for "no error".
    Failed(String),
}

/// The custom code that is Dart: actions, functions and widgets (not Cloud or Edge Functions), not excluded.
fn dart_files(p: &Project) -> impl Iterator<Item = &SourceFile> {
    p.custom_code.iter().filter(|f| !f.exclude && !crate::editor::data::sources::is_server(f))
}

pub fn has_dart_code(p: &Project) -> bool {
    dart_files(p).next().is_some()
}

/// Identifies a project's custom code (the errors known for it are looked up by it): cheap enough for every frame.
fn code_key(p: &Project) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    p.package_name.hash(&mut h);
    for f in dart_files(p) {
        (&f.category, &f.name, &f.source).hash(&mut h);
    }
    h.finish()
}

/// The errors of the last check of each custom code (by `code_key`), for the diagnostics. A few projects at most.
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

/// The errors the analyzer found in this custom code at its last check (none when it wasn't checked as it is now).
pub fn known_errors(p: &Project) -> Vec<CodeError> {
    if !has_dart_code(p) {
        return vec![];
    }
    let key = code_key(p);
    KNOWN.lock().unwrap().iter().find(|(k, _)| *k == key).map(|(_, e)| e.clone()).unwrap_or_default()
}


/// Where the work folders of the checks are kept, next to the projects of the editor.
fn root() -> PathBuf {
    crate::studio::projects_dir().parent().map(|d| d.join("analysis")).unwrap_or_else(|| std::env::temp_dir().join("fullapp-analysis"))
}

/// The work folder of a project, kept from one check to the next. `owner` tells two projects of one package name apart:
/// the project file's name, as Local Run's folder records it (`localrun::project_folder`).
pub fn work_dir(p: &Project, owner: &str) -> PathBuf {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    owner.hash(&mut h);
    let name: String = p.package_name.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
    root().join(format!("{}-{:08x}", if name.is_empty() { "app" } else { &name }, h.finish() as u32))
}

/// The owner of the editor's project (as `localrun::project_folder` names it).
pub fn owner_of(project: &Project, path: Option<&Path>) -> String {
    path.and_then(|p| p.file_stem()).map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| project.package_name.clone())
}

/// The owner of the project in an agent's folder (`<folder>/fullapp/project.json`): the one Local Run recorded.
pub fn owner_of_agent_file(project: &Project, file: &Path) -> String {
    file.parent().and_then(Path::parent).and_then(|d| std::fs::read_to_string(d.join(".fullapp/owner")).ok())
        .map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).unwrap_or_else(|| project.package_name.clone())
}

/// The Flutter SDK a check uses: the one the person chose for Local Run (`LocalRun::chosen_sdk`), else the one found
/// on this computer. The unit tests find none, so that they never start Flutter (the tests that do give the SDK).
pub fn sdk(chosen: Option<&Path>) -> Option<PathBuf> {
    sdk_or(chosen, || if cfg!(test) { None } else { crate::ai::builder::detected_flutter().map(|(p, _)| p) })
}

fn sdk_or(chosen: Option<&Path>, found: impl FnOnce() -> Option<PathBuf>) -> Option<PathBuf> {
    chosen.map(Path::to_path_buf).or_else(found)
}

/// Where the agent's folder records the SDK chosen for Local Run: the check of `--check-project` and get_diagnostics
/// runs in the agent's processes, which don't see the editor's choice.
const AGENT_SDK: &str = ".fullapp/flutter-sdk";

/// Record in the agent's folder `dir` the SDK chosen for Local Run (`None`: nothing chosen, the record goes).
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

/// The SDK recorded for the project in an agent's folder (`<folder>/fullapp/project.json`), when it is still one.
fn agent_sdk(file: &Path) -> Option<PathBuf> {
    let recorded = std::fs::read_to_string(file.parent()?.parent()?.join(AGENT_SDK)).ok()?;
    let sdk = PathBuf::from(recorded.trim());
    (!recorded.trim().is_empty() && sdk.join("bin/flutter").exists()).then_some(sdk)
}

/// One check at a time in this process (the editor's, Local Run's and the agent's share a work folder).
static RUNNING: Mutex<()> = Mutex::new(());

#[derive(Default, Serialize, Deserialize)]
struct Saved {
    fingerprint: String,
    errors: Vec<CodeError>,
}

/// Check the project's custom code with Dart's analyzer, in `dir` (kept from one check to the next). `force` runs it
/// even when nothing changed. Blocks until done: the editor calls it from its own thread (`Checker`).
pub fn check(project: &Project, sdk: Option<&Path>, dir: &Path, cancel: &AtomicBool, force: bool) -> Outcome {
    if !has_dart_code(project) {
        remember(project, &[]);
        return Outcome::Checked { errors: vec![], skipped: true };
    }
    let Some(sdk) = sdk else { return Outcome::NoSdk };
    let _one = RUNNING.lock().unwrap_or_else(|e| e.into_inner());
    if cancel.load(Ordering::Relaxed) {
        return Outcome::Cancelled;
    }
    let files: Vec<crate::export::codegen::CodeFile> = crate::export::codegen::all_files(project).into_iter()
        .filter(|f| f.path.starts_with("lib/") || f.path == "pubspec.yaml" || f.path == "analysis_options.yaml").collect();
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
            // A check that didn't end leaves no fingerprint: the next one runs.
            let _ = std::fs::remove_file(&saved_path);
            Outcome::Failed(e)
        }
    }
}

/// What the custom code depends on: the generated code but the pages and components (which use it, the other way
/// round), and the SDK. Any change of it runs the check again.
fn fingerprint(files: &[crate::export::codegen::CodeFile], sdk: &Path) -> String {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    sdk.hash(&mut h);
    crate::run::localrun::REQUIRED_FLUTTER.hash(&mut h);
    for f in files.iter().filter(|f| !f.path.starts_with("lib/pages/") && !f.path.starts_with("lib/components/")) {
        (&f.path, &f.text).hash(&mut h);
    }
    format!("{:016x}", h.finish())
}

/// Write the files, fetch the packages if needed and run `dart analyze`; the errors the custom code makes.
fn analyze(project: &Project, files: &[crate::export::codegen::CodeFile], sdk: &Path, dir: &Path, cancel: &AtomicBool) -> Result<Vec<CodeError>, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("can't create {}: {e}", dir.display()))?;
    touch_and_tidy(dir);
    let pubspec_changed = std::fs::read_to_string(dir.join("pubspec.yaml")).ok().as_deref() != files.iter().find(|f| f.path == "pubspec.yaml").map(|f| f.text.as_str());
    // Only what changed is written; a file the generator no longer writes (a renamed action) goes.
    for f in files {
        let path = dir.join(&f.path);
        if std::fs::read_to_string(&path).ok().as_deref() != Some(f.text.as_str()) {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            std::fs::write(&path, &f.text).map_err(|e| format!("can't write {}: {e}", path.display()))?;
        }
    }
    let wanted: std::collections::HashSet<PathBuf> = files.iter().map(|f| dir.join(&f.path)).collect();
    remove_others(&dir.join("lib"), &wanted);
    if pubspec_changed || !dir.join(".dart_tool/package_config.json").exists() {
        // The shared cache first (offline), pub.dev only when a package isn't in it.
        if run(sdk, "flutter", &["pub", "get", "--offline"], dir, cancel, Duration::from_secs(300)).is_err() {
            if cancel.load(Ordering::Relaxed) {
                return Err("cancelled".into());
            }
            run(sdk, "flutter", &["pub", "get"], dir, cancel, Duration::from_secs(300))
                .map_err(|e| format!("flutter pub get failed: {}", last_lines(&e)))?;
        }
    }
    // Its exit code says whether it found something: the output decides.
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

/// Mark the folder used now, and remove the work folders not used for 30 days.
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

/// The errors of `dart analyze --format=machine` (SEVERITY|TYPE|CODE|FILE|LINE|COLUMN|LENGTH|MESSAGE) that the custom
/// code makes: those of lib/custom_code/, at their line in the editor, and those of another file on a line that names
/// one of its actions, functions or widgets.
fn errors_of(project: &Project, files: &[crate::export::codegen::CodeFile], dir: &Path, out: &str) -> Vec<CodeError> {
    let sources: HashMap<String, &SourceFile> = dart_files(project).map(|f| (crate::editor::data::sources::source_path(f), f)).collect();
    let names: Vec<String> = dart_files(project).map(|f| if f.category == "Widgets" { crate::export::codegen::pascal(&f.name) } else { f.name.clone() }).collect();
    let texts: HashMap<&str, &str> = files.iter().map(|f| (f.path.as_str(), f.text.as_str())).collect();
    let dir = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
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
        let (source, shown) = match sources.get(&path) {
            // The editor's line: the export leaves out or adds some imports (`sources::line_origins`).
            Some(f) => {
                let code = crate::editor::data::sources::exported_custom_code(project, &f.source);
                let origins = match texts.get(path.as_str()) {
                    Some(exported) => crate::editor::data::sources::line_origins(&code, exported),
                    None => crate::editor::data::sources::exported_lines(&crate::export::codegen::Names::STANDARD, &code),
                };
                (Some(f.name.clone()), origins.get(line.wrapping_sub(1)).copied().unwrap_or(line))
            }
            None if path.starts_with("lib/custom_code/") => (None, line),
            None => {
                let text = texts.get(path.as_str()).and_then(|t| t.lines().nth(line.wrapping_sub(1))).unwrap_or("");
                if !names.iter().any(|n| names_word(text, n)) {
                    continue;
                }
                (None, line)
            }
        };
        let error = CodeError { path, source, line: shown, column, message: fields[7].clone(), code: fields[2].to_lowercase() };
        if !errors.contains(&error) {
            errors.push(error);
        }
    }
    errors
}

/// Whether `text` has `name` as a whole word.
fn names_word(text: &str, name: &str) -> bool {
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '$';
    text.match_indices(name).any(|(i, _)| {
        !text[..i].chars().next_back().is_some_and(word) && !text[i + name.len()..].chars().next().is_some_and(word)
    })
}

/// A line of the machine format, its `\|` and `\\` read back.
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

/// Run a tool of the SDK in `dir`; its output (stdout then stderr), Err when it failed, was cancelled or took too long.
/// Its whole process group is ended on cancel (the analyzer starts a server of its own).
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

// ---------------------------------------------------------------- the editor's checks, off the interface's thread

/// Where the editor's check is.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum State {
    #[default]
    Idle,
    Running,
    Done { errors: usize, seconds: f32, skipped: bool },
    NoSdk,
    Failed(String),
}

/// The editor's checks: one at a time, each in its own thread; a new one cancels the one running.
#[derive(Default)]
pub struct Checker {
    state: Arc<Mutex<(u64, State)>>,
    cancel: Arc<AtomicBool>,
}

impl Checker {
    pub fn state(&self) -> State {
        self.state.lock().unwrap().1.clone()
    }

    /// Check `project` in the background (`ctx`: repainted when done).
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

    /// Wait for the check running (tests).
    pub fn wait(&self, limit: Duration) -> State {
        let began = Instant::now();
        while self.state() == State::Running && began.elapsed() < limit {
            std::thread::sleep(Duration::from_millis(20));
        }
        self.state()
    }
}

/// Check the editor's project after its custom code was saved (`force`: the analyzer's restart button).
pub fn request_for_app(local: &mut LocalRun, code_check: &mut Checker, editor: &mut Editor, force: bool, ctx: Option<egui::Context>) {
    let sdk = sdk(local.chosen_sdk().map(|s| s.path).as_deref());
    let dir = work_dir(&editor.project, &owner_of(&editor.project, editor.path.as_deref()));
    code_check.request(&editor.project, sdk, dir, force, ctx);
}

/// The check of the agent's turn (`ai_builder::check_report`, get_diagnostics), blocking: the errors join the
/// project's diagnostics (`known_errors`). A note when the check couldn't be complete.
pub fn check_for_agent(project: &Project, file: &Path) -> Option<String> {
    if !has_dart_code(project) {
        return None;
    }
    let sdk = sdk(agent_sdk(file).as_deref());
    let dir = work_dir(project, &owner_of_agent_file(project, file));
    match check(project, sdk.as_deref(), &dir, &AtomicBool::new(false), false) {
        Outcome::Checked { .. } | Outcome::Cancelled => None,
        Outcome::NoSdk => Some(format!("Note: {NO_SDK_NOTE}")),
        Outcome::Failed(e) => Some(format!("Note: the custom code couldn't be checked by Dart's analyzer ({e}); only brackets and strings were checked.")),
    }
}

/// The errors known for one custom code file, by line (the editor).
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
        // A String given to an int, and a name that doesn't exist: errors only the analyzer sees.
        action.source = action.source.replace("return message.toUpperCase();", "int count = message;\n  return mesage.toUpperCase();");
        assert!(crate::editor::code::custom::syntax_error(&action.source).is_none());
        p
    }

    /// Without a Flutter SDK the check says so, and the syntax check still runs (the export refuses a stray line).
    #[test]
    fn without_flutter_only_the_syntax_is_checked_and_it_says_so() {
        let p = sample_with_a_type_error();
        let dir = std::env::temp_dir().join(format!("fullapp-check-nosdk-{}", std::process::id()));
        assert_eq!(check(&p, None, &dir, &AtomicBool::new(false), false), Outcome::NoSdk);
        assert!(!dir.exists(), "nothing is written without an SDK");
        // The agent's check gives the note (the unit tests never find an SDK: `sdk`).
        let file = dir.join("fullapp/project.json");
        let note = check_for_agent(&p, &file).unwrap();
        assert!(note.contains("No Flutter SDK found") && note.contains("needs Flutter"), "{note}");
        // A project without Dart custom code has nothing to check, and no note.
        assert!(check_for_agent(&crate::core::model::Project::blank("Plain"), &file).is_none());
        // The syntax check is still there, in the diagnostics and the export.
        let mut broken = p.clone();
        broken.custom_code[1].source.push_str("\nè¨olpèok\n");
        assert!(crate::core::diagnostics::export_groups(&broken).iter().flatten().any(|e| e.starts_with("uppercaseMessage: line ") && e.contains("isn't Dart")));
        // The editor's checker says it too.
        let mut checker = Checker::default();
        checker.request(&p, None, dir.clone(), false, None);
        assert_eq!(checker.wait(Duration::from_secs(10)), State::NoSdk);
    }

    #[test]
    fn the_analyzer_output_is_read_and_kept_to_the_custom_code() {
        let p = sample_with_a_type_error();
        let files = crate::export::codegen::all_files(&p);
        let dir = std::env::temp_dir().join(format!("fullapp-check-parse-{}", std::process::id()));
        let at = |f: &str| format!("{}/{f}", dir.display());
        let out = [
            format!("ERROR|COMPILE_TIME_ERROR|UNDEFINED_IDENTIFIER|{}|6|10|6|Undefined name 'mesage'.", at("lib/custom_code/actions/uppercase_message.dart")),
            format!("WARNING|STATIC_WARNING|UNUSED_IMPORT|{}|1|8|31|Unused import: 'package:flutter/material.dart'.", at("lib/main.dart")),
            format!("ERROR|COMPILE_TIME_ERROR|SOMETHING|{}|1|1|1|An error of the generator, not of the custom code.", at("lib/main.dart")),
            format!("ERROR|COMPILE_TIME_ERROR|X|{}|2|1|1|A message with a \\| in it.", at("lib/custom_code/actions/index.dart")),
        ].join("\n");
        let errors = errors_of(&p, &files, &dir, &out);
        assert_eq!(errors.len(), 2, "{errors:?}");
        assert_eq!(errors[0].source.as_deref(), Some("uppercaseMessage"));
        assert_eq!(errors[0].describe(), "lib/custom_code/actions/uppercase_message.dart:6:10: Undefined name 'mesage'. (undefined_identifier)");
        assert_eq!(errors[1].message, "A message with a | in it.");
        assert!(names_word("await actions.uppercaseMessage(context)", "uppercaseMessage"));
        assert!(!names_word("uppercaseMessages", "uppercaseMessage"));
    }

    /// Imports the export leaves out move the lines: an error is shown at its line in the editor.
    #[test]
    fn an_error_is_shown_at_its_line_in_the_editor() {
        let source = "import '/backend/backend.dart';\nimport 'package:flutter/material.dart';\n\nvoid f() {\n  x;\n}\n";
        let exported = crate::editor::data::sources::exported_source(&crate::export::codegen::Names::STANDARD, source);
        assert_eq!(exported.lines().nth(3), Some("  x;"));
        assert_eq!(crate::editor::data::sources::exported_lines(&crate::export::codegen::Names::STANDARD, source)[3], 5);
        assert_eq!(crate::editor::data::sources::line_origins(source, &exported)[3], 5);
        // The standard style removes an unused import, adds one and says a line another way (codegen::standard).
        let code = "import '/core/util.dart';\nimport '/core/app_theme.dart';\nimport 'package:flutter/material.dart';\n\nvoid f(BuildContext context) {\n  final s = AppState();\n  x;\n}\n";
        let exported = "import 'package:flutter/material.dart';\nimport '/core/dates.dart';\n\nvoid f(BuildContext context) {\n  final s = AppState.instance;\n  x;\n}\n";
        assert_eq!(crate::editor::data::sources::line_origins(code, exported), vec![3, 3, 4, 5, 6, 7, 8]);
    }

    /// The texts the editor drew in a frame.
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

    /// The editor of custom_sample's action uppercaseMessage, open on `p`, and what it draws after a few frames.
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

    /// Without Flutter the editor says that the check is only partial, and shows the syntax error at its line.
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
        // The status bar's analyzer state: not supported here.
        assert!(texts.iter().any(|t| t == "Code Analyzer Not Supported"), "{texts:?}");
    }

    /// An error of Dart's analyzer clicked in the status bar's list opens its custom code's editor, at its line, as
    /// the other diagnostics open their widget.
    #[test]
    fn clicking_an_analyzer_error_opens_the_custom_code_at_its_line() {
        let mut p = crate::editor::code::custom::sample_project();
        p.package_name = "click_to_line".into();
        let action = p.custom_code.iter().find(|f| f.name == "uppercaseMessage").unwrap();
        let path = crate::editor::data::sources::source_path(action);
        let line = action.source.lines().position(|l| l.contains("toUpperCase")).unwrap() + 1;
        assert!(line > 1);
        let error = CodeError { path: path.clone(), source: Some("uppercaseMessage".into()), line, column: 10, message: "Undefined name 'mesage'.".into(), code: "undefined_identifier".into() };
        let ctx = egui::Context::default();
        let mut app = crate::studio::FlowApp::for_test(&ctx, p);
        app.no_save = true;
        remember(&app.project, std::slice::from_ref(&error));
        assert!(!crate::editor::code::file_editor::active(&app));
        let size = [1600.0, 1000.0];
        let errors = crate::core::diagnostics::of_project(&app.project).iter().filter(|d| d.severity == crate::core::diagnostics::Severity::Error).count();
        crate::gate::audit::ui_test::click(&ctx, &mut app, size, &crate::editor::bottom_bar::count(errors, "Error", "Errors"));
        // The Issues panel: the file in bold, the message under it (crate::core::diagnostics::entry).
        crate::gate::audit::ui_test::click(&ctx, &mut app, size, &format!("{} ({})", error.message, error.code));
        assert!(crate::editor::code::file_editor::active(&app));
        assert_eq!(app.file_editor.path.as_deref(), Some(path.as_str()));
        for _ in 0..3 { crate::gate::audit::ui_test::frame(&ctx, &mut app, size, vec![]); }
        assert!(app.file_editor.goto_line.is_none(), "the line was shown");
        // The cursor is at the start of that line, in the code shown.
        let source = &app.project.custom_code.iter().find(|f| f.name == "uppercaseMessage").unwrap().source;
        let state = egui::TextEdit::load_state(&ctx, egui::Id::new(("ce-source", path.as_str()))).expect("the code editor is drawn");
        let at = state.cursor.char_range().expect("a cursor").primary.index;
        assert_eq!(at, crate::editor::code::custom_editor::line_start(source, line));
        assert_eq!(source.chars().take(at).filter(|c| *c == '\n').count() + 1, line);
        // An error of another file (the custom code broke a page) opens no editor.
        assert!(!crate::editor::code::file_editor::open_at(&mut app.schema, &mut app.editor, "lib/pages/home_page.dart", 3));
    }

    /// A fake Flutter SDK (`bin/flutter` and `bin/dart` that log their call, its `dart analyze` an error of its own),
    /// version 3.0.0: not the one Local Run prefers when it finds an SDK by itself.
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

    /// The check takes the SDK chosen for Local Run (a custom folder) — the editor's and the agent's (get_diagnostics,
    /// --check-project, in other processes) — and only otherwise the one found on this computer. No real SDK: a fake
    /// one, whose analyzer gives an error only it gives.
    #[cfg(unix)]
    #[test]
    fn the_check_uses_the_sdk_chosen_for_local_run() {
        let base = std::env::temp_dir().join(format!("fullapp-check-chosen-sdk-{}", std::process::id()));
        let sdk = fake_sdk(&base.join("my flutter"));
        let calls = || std::fs::read_to_string(sdk.join("calls.log")).unwrap_or_default();
        let from_fake = |p: &Project| known_errors(p).iter().any(|e| e.message == "Undefined name 'fromTheFakeSdk'." && e.source.as_deref() == Some("uppercaseMessage"));
        // The choice first; the SDK found only without one.
        let found = PathBuf::from("/found/flutter");
        assert_eq!(sdk_or(Some(&sdk), || Some(found.clone())), Some(sdk.clone()));
        assert_eq!(sdk_or(None, || Some(found.clone())), Some(found.clone()));
        // Local Run's choice: the custom folder, and still it once the SDKs are detected (a real 3.47.8 may be found).
        let mut local = crate::run::localrun::LocalRun { custom_sdk: sdk.display().to_string(), ..Default::default() };
        assert_eq!(local.chosen_sdk().map(|s| s.path), Some(sdk.clone()));
        local.refresh_detection();
        assert_eq!(local.chosen_sdk().map(|s| (s.path, s.version)), Some((sdk.clone(), "3.0.0".into())));
        assert_eq!(local.current_sdk().map(|s| s.path.clone()), Some(sdk.clone()), "Local Run builds with it");
        // A folder that isn't an SDK: none chosen.
        let none = crate::run::localrun::LocalRun { custom_sdk: base.join("missing").display().to_string(), ..Default::default() };
        assert!(none.chosen_sdk().is_none());

        let mut p = crate::editor::code::custom::sample_project();
        p.package_name = "chosen_sdk_check".into();
        let work = work_dir(&p, &owner_of(&p, None));
        let _ = std::fs::remove_dir_all(&work);
        // The agent's folder, written before any check (its known-issues.txt: the errors already there).
        let folder = base.join("agent");
        assert!(crate::ai::builder::write_project_file(&folder, &p).is_some());
        let file = folder.join(crate::ai::builder::PROJECT_FILE);
        // The editor's check, after a save.
        let (_ctx, mut app) = editor_on(p.clone());
        app.local.custom_sdk = sdk.display().to_string();
        app.local.refresh_detection();
        request_for_app(&mut app.local, &mut app.code_check, &mut app.editor, false, None);
        let state = app.code_check.wait(Duration::from_secs(60));
        assert!(matches!(state, State::Done { errors: 1, skipped: false, .. }), "{state:?}");
        assert!(from_fake(&app.project), "{:?}", known_errors(&app.project));
        assert!(calls().contains("dart analyze --format=machine ."), "{}", calls());
        // The agent's check, in the agent's folder, which records the choice.
        let _ = std::fs::remove_dir_all(&work);
        std::fs::write(sdk.join("calls.log"), "").unwrap();
        crate::editor::code::check::record_agent_sdk(&folder, Some(&sdk));
        let (ok, report) = crate::ai::builder::check_report(&file);
        assert!(!ok && report.contains("Undefined name 'fromTheFakeSdk'."), "{report}");
        assert!(calls().contains("dart analyze"), "{}", calls());
        // Nothing chosen: the one found on this computer (none in the unit tests).
        crate::editor::code::check::record_agent_sdk(&folder, None);
        assert!(agent_sdk(&file).is_none());
        let (_, report) = crate::ai::builder::check_report(&file);
        assert!(report.contains(NO_SDK_NOTE), "{report}");
        let _ = std::fs::remove_dir_all(&work);
        let _ = std::fs::remove_dir_all(&base);
    }

    /// The phase's goal (PLAN_CODE_PROPRE.md, phase 3): a type error in a custom action of custom_sample is found
    /// without Run, by Dart's analyzer, at its line; the second check of the same code isn't run again; the editor's
    /// checker does it off the interface's thread; and the diagnostics, Local Run and the agent see the errors.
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
        // At its line in the editor's source.
        let action = p.custom_code.iter().find(|f| f.name == "uppercaseMessage").unwrap();
        let line = action.source.lines().position(|l| l.contains("mesage")).unwrap() + 1;
        assert!(errors.iter().any(|e| e.line == line && e.code == "undefined_identifier"), "{found:?} (line {line})");
        // Only the custom code's errors: none of the generator's warnings.
        assert!(errors.iter().all(|e| e.path.starts_with("lib/custom_code/")), "{found:?}");
        // In the project's diagnostics, with the file and the line.
        let d = crate::core::diagnostics::of_project(&p);
        assert!(d.iter().any(|d| d.severity == crate::core::diagnostics::Severity::Error && d.file == Some(("lib/custom_code/actions/uppercase_message.dart".into(), line))), "{d:?}");
        // The same code again: not run again.
        let began = Instant::now();
        let again = check(&p, Some(&sdk), &dir, &AtomicBool::new(false), false);
        assert_eq!(again, Outcome::Checked { errors: errors.clone(), skipped: true });
        assert!(began.elapsed() < Duration::from_secs(2), "{:?}", began.elapsed());
        // Forced (the analyzer's restart button): run again, warm.
        let began = Instant::now();
        let Outcome::Checked { skipped: false, .. } = check(&p, Some(&sdk), &dir, &AtomicBool::new(false), true) else { panic!("not run again") };
        let warm = began.elapsed();
        // Fixed: no error left.
        let fixed = crate::editor::code::custom::sample_project();
        assert_eq!(check(&fixed, Some(&sdk), &dir, &AtomicBool::new(false), false), Outcome::Checked { errors: vec![], skipped: false });
        assert!(crate::core::diagnostics::of_project(&fixed).iter().all(|d| d.file.is_none()));
        // The editor's checker: off the thread, and a new request cancels the one running.
        let mut checker = Checker::default();
        checker.request(&fixed, Some(sdk.clone()), dir.clone(), true, None);
        checker.request(&p, Some(sdk.clone()), dir.clone(), false, None);
        assert_eq!(checker.state(), State::Running);
        let State::Done { errors: n, .. } = checker.wait(Duration::from_secs(300)) else { panic!("{:?}", checker.state()) };
        assert_eq!(n, errors.len());
        // The editor shows them at their line, after a save, with no Run.
        let (ctx, mut app) = editor_on(p.clone());
        app.local.sdks = vec![crate::run::localrun::Sdk { path: sdk.clone(), version: crate::run::localrun::REQUIRED_FLUTTER.into(), source: "test".into() }];
        app.local.sdk = 0;
        crate::editor::code::check::request_for_app(&mut app.local, &mut app.code_check, &mut app.editor, false, None);
        let state = app.code_check.wait(Duration::from_secs(300));
        assert!(matches!(state, State::Done { errors: 2.., .. }), "{state:?}");
        let texts = draw(&ctx, &mut app);
        assert!(texts.iter().any(|t| t.starts_with(&format!("Line {line}: Undefined name 'mesage'."))), "{texts:?}");
        // Local Run stops at once, before any Flutter command.
        crate::run::localrun::start_export_for_test(&mut app.local, &mut app.editor, &ctx);
        let task = app.local.export_task.lock().unwrap().clone();
        assert_eq!(task.code, Some(1));
        assert!(!task.running && task.lines.iter().any(|l| l.contains("Undefined name 'mesage'")) && task.lines.last().map(String::as_str) == Some(crate::run::localrun::CUSTOM_CODE_ERRORS), "{:?}", task.lines);
        // Code not checked yet: Local Run checks it first, and stops before any Flutter command of the build.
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
