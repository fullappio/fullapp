#![allow(unused_imports)]
use super::*;
use egui::{vec2, Color32, RichText, Stroke, Ui};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use crate::ai::builder::AiBuilder;
use crate::editor::Editor;
use crate::run::localrun::LocalRun;

pub(crate) fn snapshot(dir: &Path) -> std::collections::BTreeMap<String, String> {
    let mut out = std::collections::BTreeMap::new();
    fn walk(base: &Path, d: &Path, out: &mut std::collections::BTreeMap<String, String>) {
        if let Ok(rd) = std::fs::read_dir(d) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(base, &p, out);
                } else if let Ok(b) = std::fs::read(&p) {
                    out.insert(p.strip_prefix(base).unwrap_or(&p).display().to_string(), crate::run::localrun::podfile_hash(&b));
                }
            }
        }
    }
    walk(dir, &dir.join("lib"), &mut out);
    if let Ok(b) = std::fs::read(dir.join("pubspec.yaml")) {
        out.insert("pubspec.yaml".into(), crate::run::localrun::podfile_hash(&b));
    }
    out
}

pub(crate) fn publish_project(dir: &Path, base: &crate::core::model::Project, observed: &mut String,
    pending: &Shared<Option<String>>, final_scan: bool) -> bool {
    let Ok(text) = std::fs::read_to_string(dir.join(PROJECT_FILE)) else { return false };
    let hash = crate::run::localrun::podfile_hash(text.as_bytes());
    if hash == *observed || (!final_scan && load_agent_project(&text, base).is_err()) { return false; }
    *observed = hash;
    *pending.lock().unwrap() = Some(text);
    true
}

pub fn send(local: &mut LocalRun, ai: &mut AiBuilder, editor: &mut Editor, ctx: &egui::Context) {
    send_with(local, ai, editor, ctx, &[]);
}

pub fn send_with(local: &mut LocalRun, ai: &mut AiBuilder, editor: &mut Editor, ctx: &egui::Context, once: &[String]) {
    send_turn(local, ai, editor, ctx, once, false);
}

pub fn send_generation(local: &mut LocalRun, ai: &mut AiBuilder, editor: &mut Editor, ctx: &egui::Context) {
    send_turn(local, ai, editor, ctx, &[], true);
}

pub const DEFAULT_BUILD_PLAN_PROMPT: &str = "Inspect the editable builder project with read-only tools (prefer fullapp MCP get_page_dart/get_project directly when available) and explain your proposed changes concisely. Keep the project unchanged during this planning turn.";

pub const DEFAULT_BUILD_EDIT_PROMPT: &str = "Apply requested changes directly and concisely to the editable builder project. When fullapp MCP tools are available, prefer get_page_dart and apply_page_dart directly (apply_page_dart validates and applies atomically in one step without shell commands); otherwise edit fullapp/dsl/ and run --apply-dart (see AGENTS.md) or edit fullapp/project.json (including custom_code[] for custom Dart actions/functions/widgets). NEVER edit, create, or delete ANY file under lib/ or pubspec.yaml — they are locked read-only generated output owned by FullApp and any direct edit is blocked and reverted. Match the requested scope without over-engineering unrequested pages, avoid redundant check/read calls once apply succeeds, and finish promptly as soon as changes are applied and clean. Keep UI in the builder project. For builder-only edits, skip Flutter dependency installs, analysis and builds. Never start flutter run, a server, a watcher or another persistent command during this turn.";

pub fn turn_prompt(project: &crate::core::model::Project, prompt: &str, mode: &str, export_note: Option<&str>) -> Result<String, String> {
    turn_prompt_with(project, prompt, mode, export_note, &fullapp_agent::provider::PromptsConfig::default())
}

pub fn turn_prompt_with(
    project: &crate::core::model::Project,
    prompt: &str,
    mode: &str,
    export_note: Option<&str>,
    prompts: &fullapp_agent::provider::PromptsConfig,
) -> Result<String, String> {
    let contract = if mode == "plan" {
        fullapp_agent::provider::PromptsConfig::resolve(&prompts.build_plan_prompt, DEFAULT_BUILD_PLAN_PROMPT)
    } else {
        fullapp_agent::provider::PromptsConfig::resolve(&prompts.build_edit_prompt, DEFAULT_BUILD_EDIT_PROMPT)
    };
    let global = prompts.global_instructions.trim();
    let global_block = if global.is_empty() {
        String::new()
    } else {
        format!("\nGlobal instructions:\n{global}\n")
    };
    let skill_context = crate::ai::skills::agent_context(project)?;
    let practices = crate::setting::project_setup::best_practice::rules::agent_context(project, &crate::setting::project_setup::best_practice::rules::personal());
    let note = export_note.map(|n| format!("{n}\n")).unwrap_or_default();
    Ok(format!("{contract}{global_block}\n{note}{skill_context}{practices}\nUser request\n\n{prompt}"))
}

pub fn export_note(export: &Result<TurnExport, String>) -> Option<String> {
    let e = export.as_ref().err()?;
    let first: String = e.lines().find(|l| !l.trim().is_empty()).unwrap_or("").chars().take(300).collect();
    Some(format!("Note: FullApp couldn't export the code at the start of this turn ({first}), so lib/ and pubspec.yaml are missing or out of date: don't read or search them. Work on the builder's project (fullapp/dsl/, fullapp/project.json, the MCP tools); its problems, already there before your turn, are in fullapp/known-issues.txt."))
}

pub struct TurnExport {
    pub files: usize,
    pub kept: Vec<String>,
    pub changed: usize,
    pub first: bool,
}

pub struct Prepared {
    pub export: Result<TurnExport, String>,
    pub project_hash: String,
    pub written: Vec<String>,
}

pub fn prepare_turn(dir: &Path, project: &crate::core::model::Project, flutter: Option<(&Path, &str)>) -> Result<Prepared, String> {
    let first = !dir.join("pubspec.yaml").exists();
    let before = snapshot(dir);
    let export = crate::export::codegen::export_report(project, dir).map_err(|e| e.to_string()).map(|(files, kept)| {
        let after = snapshot(dir);
        let changed = after.iter().filter(|(k, v)| before.get(*k) != Some(*v)).count();
        TurnExport { files, kept, changed, first }
    });
    let project_hash = write_project_file(dir, project).ok_or(format!("Couldn't write {PROJECT_FILE} for the agent"))?;
    let written = write_agent_files_for(dir, &crate::export::codegen::Names::STANDARD, &project.name, flutter);
    Ok(Prepared { export, project_hash, written })
}

pub(crate) fn send_turn(local: &mut LocalRun, ai: &mut AiBuilder, editor: &mut Editor, ctx: &egui::Context, once: &[String], require_changes: bool) {
    let prompt = ai.prompt.trim().to_string();
    if prompt.is_empty() || *ai.running.lock().unwrap() {
        return;
    }
    let a = AGENTS[ai.sel];
    let provider = fullapp_agent::provider::ProviderId::from_cli(a);
    let provider_cfg = ai.config.provider(provider);
    let bin = if !provider_cfg.binary_path.trim().is_empty() {
        provider_cfg.resolved_binary(provider)
    } else {
        let mut guard = ai.status.lock().unwrap();
        let st = &mut guard[ai.sel];
        if st.path.is_none() && !st.looked {
            st.path = a.locate();
        }
        st.path.clone()
    };
    let Some(bin) = bin else {
        ai.chat.lock().unwrap().push(line(Role::Error, format!("{} isn't installed. Install it first: {}", a.name(), a.install())));
        return;
    };
    let dir = project_dir(local, editor);
    let flutter = agent_flutter(local);
    crate::editor::code::check::record_agent_sdk(&dir, local.chosen_sdk().map(|s| s.path).as_deref());
    let mut chat = ai.chat.lock().unwrap();
    chat.push(line(Role::User, prompt.clone()));
    let prepared = match prepare_turn(&dir, &editor.project, flutter.as_ref().map(|(r, v)| (r.as_path(), v.as_str()))) {
        Ok(prepared) => prepared,
        Err(e) => {
            chat.push(line(Role::Error, e));
            return;
        }
    };
    match &prepared.export {
        Ok(export) => {
            if export.first {
                chat.push(line(Role::Info, format!("Exported the project ({} files) to {}", export.files, dir.display())));
            } else if export.changed > 0 {
                chat.push(line(Role::Info, format!("Updated {} file{} from the builder", export.changed, if export.changed == 1 { "" } else { "s" })));
            }
            ai.kept = export.kept.clone();
            if !export.kept.is_empty() && ai.turns == 0 {
                let others: Vec<&str> = export.kept.iter().filter(|k| !crate::export::codegen::is_generated_code(k)).map(String::as_str).collect();
                if !others.is_empty() {
                    chat.push(line(Role::Info, format!("Kept your changes in {} (they no longer follow the builder)", others.join(", "))));
                }
                for e in crate::export::codegen::hand_edit_errors(&export.kept) {
                    chat.push(line(Role::Error, e));
                }
            }
        }
        Err(e) => chat.push(line(Role::Info, format!("The code in {} wasn't updated, the project can't be exported yet: {e}\nThe agent works on the builder's project.", dir.display()))),
    }
    *ai.project_hash.lock().unwrap() = prepared.project_hash;
    if flutter.is_none() && ai.turns == 0 {
        chat.push(line(Role::Info, "No Flutter SDK found: set one up in Local Run so the agent can check and build the app."));
    }
    drop(chat);
    let model = {
        let unified = ai.config.model_for(provider);
        if unified.is_empty() {
            crate::core::project_setting::ai::model(a.key()).get(&editor.project)
        } else {
            unified
        }
    };
    let mode = crate::core::project_setting::ai::MODE.get(&editor.project);
    let cont = a.can_continue() && ai.turns > 0 && crate::core::project_setting::ai::CONTINUE.on(&editor.project);
    let (mut allow, deny) = effective_rules(&editor.project, once);
    if let Ok(exe) = std::env::current_exe() {
        allow.push(format!("command({})", exe.display()));
        allow.push(format!("command(\"{}\")", exe.display()));
    }
    if let Some((root, _)) = &flutter {
        for b in ["flutter", "dart"] {
            allow.push(format!("command({}/bin/{b})", root.display()));
        }
    }
    let path = match &flutter {
        Some((root, _)) => fullapp_platform::tools::path_with(&[root.join("bin")], &[]).to_string_lossy().into_owned(),
        None => path_env(),
    };
    let flutter_root = flutter.as_ref().map(|(r, _)| r.display().to_string()).unwrap_or_default();
    let context_prompt = match turn_prompt_with(&editor.project, &prompt, &mode, export_note(&prepared.export).as_deref(), &ai.config.prompts) {
        Ok(text) => text,
        Err(error) => { ai.chat.lock().unwrap().push(line(Role::Error,error)); return; },
    };
    let effort = ai.config.chat.default_effort.as_cli_value();
    let extra_args = provider_cfg.parsed_launch_args();
    let extra_env = provider_cfg.extra_env(provider);
    let runtime = ai.config.runtime.clone();
    let idle_timeout = runtime.effective_idle_timeout();
    let max_turn_timeout = runtime.effective_max_turn_timeout();
    let live_scan = runtime.effective_live_scan();
    let argv = agents::args_rules_with(a, &context_prompt, &dir, &model, &mode, cont, &allow, &deny, effort, &extra_args);
    let chime = crate::core::project_setting::ai::CHIME.on(&editor.project);
    let chime_name = crate::core::project_setting::ai::CHIME_NAME.raw(&editor.project).cloned();
    ai.prompt.clear();
    ai.turns += 1;
    ai.started = Some(Instant::now());
    *ai.stop_requested.lock().unwrap() = false;
    *ai.running.lock().unwrap() = true;
    *ai.activity.lock().unwrap() = Some(Instant::now());
    let (chat, running, child_slot, ctx) = (ai.chat.clone(), ai.running.clone(), ai.child.clone(), ctx.clone());
    let (written_hash, pending) = (ai.project_hash.lock().unwrap().clone(), ai.pending_project.clone());
    let stop_requested = ai.stop_requested.clone();
    let activity = ai.activity.clone();
    let base_project = editor.project.clone();
    ai.agent_base = Some(base_project.clone());
    if runtime.auto_checkpoint {
        if let Some(path) = &editor.path {
            let label = format!("Before AI: {}", prompt.chars().take(60).collect::<String>());
            if let Err(e) = crate::editor::versions::capture(path, &base_project, &label, true) {
                chat.lock().unwrap().push(line(Role::Error, format!("Couldn't save a version before the agent's turn: {e}")));
            }
        }
    }
    std::thread::spawn(move || {
        note_custom_code_errors(&dir, &base_project);
        let before_generated = crate::export::codegen::snapshot_generated_bytes(&dir);
        crate::export::codegen::set_generated_readonly(&dir, true);
        let mut cmd = Command::new(&bin);
        cmd.args(&argv).current_dir(&dir).env("PATH", &path).env("NO_COLOR", "1");
        for (k, v) in &extra_env {
            cmd.env(k, v);
        }
        if !flutter_root.is_empty() {
            cmd.env("FLUTTER_ROOT", &flutter_root);
        }
        let errs: Shared<Vec<String>> = Default::default();
        let (e2, c2, a2) = (errs.clone(), ctx.clone(), activity.clone());
        let on_err = move |l: String| {
            *a2.lock().unwrap() = Some(Instant::now());
            let mut errors = e2.lock().unwrap();
            if errors.len() == 64 { errors.remove(0); }
            errors.push(l);
            c2.request_repaint();
        };
        let (output_chat, output_ctx, output_activity) = (chat.clone(), ctx.clone(), activity.clone());
        let on_out = move |l: String| {
            *output_activity.lock().unwrap() = Some(Instant::now());
            let lines = parse(a, &l);
            let mut c = output_chat.lock().unwrap();
            append_lines(&mut c, lines, !l.trim_start().starts_with('{'));
            output_ctx.request_repaint();
        };
        let streaming = match fullapp_agent::run::stream(cmd, &child_slot, on_out, on_err) {
            Ok(s) => s,
            Err(e) => {
                crate::export::codegen::set_generated_readonly(&dir, false);
                chat.lock().unwrap().push(line(Role::Error, format!("Failed to start {}: {e}", a.name())));
                *running.lock().unwrap() = false;
                ctx.request_repaint();
                return;
            }
        };
        let start = Instant::now();
        let mut observed_hash = written_hash.clone();
        let mut last_scan = Instant::now() - Duration::from_secs(1);
        let mut cancelled = false;
        let mut timeout = false;
        let code = streaming.wait(|| {
            if last_scan.elapsed() >= live_scan {
                if publish_project(&dir, &base_project, &mut observed_hash, &pending, false) {
                    *activity.lock().unwrap() = Some(Instant::now());
                    ctx.request_repaint();
                }
                last_scan = Instant::now();
            }
            cancelled |= *stop_requested.lock().unwrap();
            let idle = activity.lock().unwrap().map(|t| t.elapsed()).unwrap_or_default();
            timeout |= idle >= idle_timeout || start.elapsed() >= max_turn_timeout;
            !(cancelled || timeout)
        });
        publish_project(&dir, &base_project, &mut observed_hash, &pending, true);
        let errs = errs.lock().unwrap().clone();
        let mut c = chat.lock().unwrap();
        fullapp_agent::output::finalize_running_tools(&mut c, cancelled || timeout || code.is_some_and(|n| n != 0));
        let reported: Vec<String> = errs.iter().cloned().chain(c.iter().rev().take(20).filter(|l| l.role == Role::Error).map(|l| l.text.clone())).collect();
        if a == Agent::Gemini && reported.iter().any(|e| e.contains("not trusted")) {
            c.push(line(Role::Info, "Gemini only edits files in folders you trust: use \"Trust this folder\" in ⚙ Set up your AI agent."));
        }
        if reported.iter().any(|e| model_refused(e)) {
            c.push(line(Role::Info, format!("{} refused the model: choose another one in ⚙ Set up your AI agent (its own list is there).", a.name())));
        }
        if timeout {
            c.push(line(Role::Error, format!("Generation timed out (idle {}s / max {}s). Changes already applied in the builder are kept; you can retry from the description.", idle_timeout.as_secs(), max_turn_timeout.as_secs())));
        } else if cancelled {
            c.push(line(Role::Info, "Stopped."));
        } else { match code {
            Some(0) => {}
            Some(n) => {
                c.push(line(Role::Error, format!("{} exited unsuccessfully (exit code {n})", a.name())));
                for e in errs.iter().rev().take(6).rev() {
                    c.push(line(Role::Error, e.clone()));
                }
                if reported.iter().any(|e| needs_sign_in(e)) {
                    c.push(line(Role::Info, format!("{} needs you to sign in: use Sign in to {} in ⚙ Set up your AI agent.", a.name(), a.name())));
                }
            }
            None => c.push(line(Role::Info, "Stopped.")),
        } }
        if c.iter().rev().take_while(|l| l.role != Role::User).any(|l| l.role == Role::Blocked) {
            c.push(line(Role::Info, format!("{} needed your permission to continue.", a.name())));
        }
        let reverted = crate::export::codegen::restore_unauthorized_generated_edits(&dir, &before_generated);
        if !reverted.is_empty() {
            let preview = if reverted.len() <= 5 {
                reverted.join(", ")
            } else {
                format!("{} (+{} more)", reverted[..5].join(", "), reverted.len() - 5)
            };
            c.push(line(
                Role::Info,
                format!(
                    "Blocked direct edit to {} generated file{} ({}) and restored from the builder project. Providers must only edit fullapp/dsl/ or fullapp/project.json.",
                    reverted.len(),
                    if reverted.len() == 1 { "" } else { "s" },
                    preview
                ),
            ));
        }
        if require_changes && code == Some(0) && !cancelled && !timeout && observed_hash == written_hash {
            c.push(line(Role::Error, format!("The agent finished without applying changes to the editable builder project. Ask it to use the fullapp tools or {PROJECT_FILE}; Dart-only files do not create pages in the builder.")));
        }
        *running.lock().unwrap() = false;
        if chime {
            if chime_name.is_some() {
                fullapp_platform::sound::request_named_turn_chime(&ctx, chime_name);
            } else {
                fullapp_platform::sound::request_turn_chime(&ctx);
            }
        }
        ctx.request_repaint();
    });
}

pub(crate) fn test_provider(ai: &mut AiBuilder, provider: fullapp_agent::provider::ProviderId, ctx: &egui::Context) {
    let i = provider.index();
    ai.status.lock().unwrap()[i].testing = true;
    let cfg = ai.config.clone();
    let (status, ctx) = (ai.status.clone(), ctx.clone());
    std::thread::spawn(move || {
        let result = match fullapp_agent::complete::test_provider(provider, &cfg) {
            Ok(msg) => (true, msg),
            Err(err) => (false, err),
        };
        let mut s = status.lock().unwrap();
        s[i].testing = false;
        if result.0 && !result.1.contains("(API)") {
            s[i].signed_in = Some(true);
        }
        s[i].test = Some(result);
        ctx.request_repaint();
    });
}

pub(crate) fn in_terminal(dir: &Path, command: &str) {
    let _ = fullapp_agent::status::open_in_terminal(Some(dir), command);
}
