#![allow(unused_imports)]
use super::*;
use egui::{vec2, Color32, RichText, Stroke, Ui};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Hash of every file under lib/ and pubspec.yaml, to tell what the agent changed.
pub(crate) fn snapshot(dir: &Path) -> std::collections::BTreeMap<String, String> {
    let mut out = std::collections::BTreeMap::new();
    fn walk(base: &Path, d: &Path, out: &mut std::collections::BTreeMap<String, String>) {
        if let Ok(rd) = std::fs::read_dir(d) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(base, &p, out);
                } else if let Ok(b) = std::fs::read(&p) {
                    out.insert(p.strip_prefix(base).unwrap_or(&p).display().to_string(), crate::localrun::podfile_hash(&b));
                }
            }
        }
    }
    walk(dir, &dir.join("lib"), &mut out);
    if let Ok(b) = std::fs::read(dir.join("pubspec.yaml")) {
        out.insert("pubspec.yaml".into(), crate::localrun::podfile_hash(&b));
    }
    out
}

/// Ignore a partially-written/invalid draft until it is complete. At the end,
/// forward invalid edits too so apply_pending can report the actual error.
pub(crate) fn publish_project(dir: &Path, base: &crate::model::Project, observed: &mut String,
    pending: &Shared<Option<String>>, final_scan: bool) -> bool {
    let Ok(text) = std::fs::read_to_string(dir.join(PROJECT_FILE)) else { return false };
    let hash = crate::localrun::podfile_hash(text.as_bytes());
    if hash == *observed || (!final_scan && load_agent_project(&text, base).is_err()) { return false; }
    *observed = hash;
    *pending.lock().unwrap() = Some(text);
    true
}

/// Send one message to the selected agent.
pub fn send(app: &mut FlowApp, ctx: &egui::Context) {
    send_with(app, ctx, &[]);
}

/// Send, with `once`: rules allowed for this turn only ("Allow once", 0x3e227a0).
pub fn send_with(app: &mut FlowApp, ctx: &egui::Context, once: &[String]) {
    send_turn(app, ctx, once, false);
}

pub fn send_generation(app: &mut FlowApp, ctx: &egui::Context) {
    send_turn(app, ctx, &[], true);
}

/// What the agent is sent for one message: the turn's rules for `mode` (`plan`, or editing), the project's skills,
/// then the person's request. Err: a project skill is invalid.
/// `export_note`: what the message says when the code couldn't be exported at the start of the turn.
pub fn turn_prompt(project: &crate::model::Project, prompt: &str, mode: &str, export_note: Option<&str>) -> Result<String, String> {
    let contract = if mode == "plan" {
        "Inspect the editable builder project with read-only tools and explain your proposed changes. Keep the project unchanged during this planning turn."
    } else {
        "Apply requested changes directly to the editable builder project: edit the page and component Dart files of fullapp/dsl/ and apply them with --apply-dart (see AGENTS.md), or use the fullapp MCP tools or fullapp/project.json. Publish a first useful page/widget change early, then refine it; changes appear live in the builder. Keep UI in the builder project. Validate with --check-dart and --check-project from AGENTS.md. For builder-only edits, skip Flutter dependency installs, analysis and builds. Preview and Local Run are available to the person after generation; finish this turn after applying and checking the changes. Never start flutter run, a server, a watcher or another persistent command during this turn."
    };
    let skill_context = crate::skills::agent_context(project)?;
    // The best practices at Guide or more for this person, and a reminder (Settings › Best practices).
    let practices = crate::best_practices_rules::agent_context(project, &crate::best_practices_rules::personal());
    let note = export_note.map(|n| format!("{n}\n")).unwrap_or_default();
    Ok(format!("{contract}\n{note}{skill_context}{practices}\nUser request\n\n{prompt}"))
}

/// The turn's word on a project that couldn't be exported at its start (`prepare_turn`): lib/ is missing or stale,
/// and why (T7 bench: the agent searched lib/ and pubspec.yaml that weren't there). None when the export went well.
pub fn export_note(export: &Result<TurnExport, String>) -> Option<String> {
    let e = export.as_ref().err()?;
    let first: String = e.lines().find(|l| !l.trim().is_empty()).unwrap_or("").chars().take(300).collect();
    Some(format!("Note: FullApp couldn't export the code at the start of this turn ({first}), so lib/ and pubspec.yaml are missing or out of date: don't read or search them. Work on the builder's project (fullapp/dsl/, fullapp/project.json, the MCP tools); its problems, already there before your turn, are in fullapp/known-issues.txt."))
}

/// The code exported for a turn (`prepare_turn`).
pub struct TurnExport {
    pub files: usize,
    /// Files someone changed, kept as they are.
    pub kept: Vec<String>,
    /// Files under lib/ and pubspec.yaml that changed.
    pub changed: usize,
    /// The first export into this folder.
    pub first: bool,
}

/// What `prepare_turn` did.
pub struct Prepared {
    /// The code exported, or why the project can't be exported.
    pub export: Result<TurnExport, String>,
    /// The hash of fullapp/project.json as written (the watcher compares the agent's file with it).
    pub project_hash: String,
    /// The instruction and settings files written (AGENTS.md…).
    pub written: Vec<String>,
}

/// The agent's folder `dir` for one turn on `project`, as every turn prepares it: the code brought up to date with
/// the builder (files someone changed are kept), fullapp/project.json with known-issues.txt and the Dart files of
/// fullapp/dsl/, then AGENTS.md / CLAUDE.md / GEMINI.md and the agents' settings (`flutter`: the SDK named in
/// them). A project that can't be exported (errors that block the export) still gets its turn: the agent works on
/// the builder's project, not on the code, and may be asked to fix exactly those errors. Err: project.json can't
/// be written.
pub fn prepare_turn(dir: &Path, project: &crate::model::Project, flutter: Option<(&Path, &str)>) -> Result<Prepared, String> {
    let first = !dir.join("pubspec.yaml").exists();
    let before = snapshot(dir);
    let export = crate::codegen::export_report(project, dir).map_err(|e| e.to_string()).map(|(files, kept)| {
        let after = snapshot(dir);
        let changed = after.iter().filter(|(k, v)| before.get(*k) != Some(*v)).count();
        TurnExport { files, kept, changed, first }
    });
    let project_hash = write_project_file(dir, project).ok_or(format!("Couldn't write {PROJECT_FILE} for the agent"))?;
    let written = write_agent_files_for(dir, &crate::codegen::Names::STANDARD, &project.name, flutter);
    Ok(Prepared { export, project_hash, written })
}

pub(crate) fn send_turn(app: &mut FlowApp, ctx: &egui::Context, once: &[String], require_changes: bool) {
    let prompt = app.ai.prompt.trim().to_string();
    if prompt.is_empty() || *app.ai.running.lock().unwrap() {
        return;
    }
    let a = AGENTS[app.ai.sel];
    let Some(bin) = app.ai.status.lock().unwrap()[app.ai.sel].path.clone() else {
        app.ai.chat.lock().unwrap().push(line(Role::Error, format!("{} isn't installed. Install it first: {}", a.name(), a.install())));
        return;
    };
    let dir = project_dir(app);
    let flutter = agent_flutter(app);
    // The custom code's check of the turn (get_diagnostics, --check-project: other processes) takes Local Run's SDK.
    crate::code_check::record_agent_sdk(&dir, app.local.chosen_sdk().map(|s| s.path).as_deref());
    let mut chat = app.ai.chat.lock().unwrap();
    chat.push(line(Role::User, prompt.clone()));
    let prepared = match prepare_turn(&dir, &app.project, flutter.as_ref().map(|(r, v)| (r.as_path(), v.as_str()))) {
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
            app.ai.kept = export.kept.clone();
            if !export.kept.is_empty() && app.ai.turns == 0 {
                // Generated code changed by hand: an error each (crate::codegen::hand_edit_errors); the rest a notice.
                let others: Vec<&str> = export.kept.iter().filter(|k| !crate::codegen::is_generated_code(k)).map(String::as_str).collect();
                if !others.is_empty() {
                    chat.push(line(Role::Info, format!("Kept your changes in {} (they no longer follow the builder)", others.join(", "))));
                }
                for e in crate::codegen::hand_edit_errors(&export.kept) {
                    chat.push(line(Role::Error, e));
                }
            }
        }
        // The agent still works on the builder's project (fullapp/): it may well be asked to fix these errors.
        Err(e) => chat.push(line(Role::Info, format!("The code in {} wasn't updated, the project can't be exported yet: {e}\nThe agent works on the builder's project.", dir.display()))),
    }
    if app.ai.turns == 0 {
        // "Registering the MCP server" (0x3d560c0)
        chat.push(line(Role::Info, format!("Registering the MCP server ({})", crate::mcp::SERVER)));
    }
    *app.ai.project_hash.lock().unwrap() = prepared.project_hash;
    if flutter.is_none() && app.ai.turns == 0 {
        chat.push(line(Role::Info, "No Flutter SDK found: set one up in Local Run so the agent can check and build the app."));
    }
    if !prepared.written.is_empty() {
        chat.push(line(Role::Info, format!("Wrote {} for the agent", prepared.written.join(", "))));
    }
    drop(chat);
    let model = setting(&app.project, &format!("ai.{}.model", a.key()), "");
    let mode = setting(&app.project, "ai.mode", "edit");
    let cont = a.can_continue() && app.ai.turns > 0 && setting(&app.project, "ai.continue", "true") == "true";
    let (mut allow, deny) = effective_rules(&app.project, once);
    if let Ok(exe) = std::env::current_exe() {
        allow.push(format!("command({})", exe.display()));
        allow.push(format!("command(\"{}\")", exe.display()));
    }
    if let Some((root, _)) = &flutter {
        // the SDK's own path, in case the agent calls it by its full name
        for b in ["flutter", "dart"] {
            allow.push(format!("command({}/bin/{b})", root.display()));
        }
    }
    let path = match &flutter {
        Some((root, _)) => format!("{}:{}", root.join("bin").display(), path_env()),
        None => path_env(),
    };
    let flutter_root = flutter.as_ref().map(|(r, _)| r.display().to_string()).unwrap_or_default();
    let context_prompt = match turn_prompt(&app.project, &prompt, &mode, export_note(&prepared.export).as_deref()) {
        Ok(text) => text,
        Err(error) => { app.ai.chat.lock().unwrap().push(line(Role::Error,error)); return; },
    };
    let argv = args_rules(a, &context_prompt, &dir, &model, &mode, cont, &allow, &deny);
    let chime = setting(&app.project, "ai.chime", "false") == "true";
    // Original native handler 0x10001bd5c: absent name -> Glass; a supplied
    // String is forwarded verbatim. This project preference is our UI adapter.
    let chime_name = app.project.settings.get("ai.chime.name").cloned();
    app.ai.prompt.clear();
    app.ai.turns += 1;
    app.ai.started = Some(Instant::now());
    *app.ai.stop_requested.lock().unwrap() = false;
    *app.ai.running.lock().unwrap() = true;
    *app.ai.activity.lock().unwrap() = Some(Instant::now());
    let (chat, running, child_slot, ctx) = (app.ai.chat.clone(), app.ai.running.clone(), app.ai.child.clone(), ctx.clone());
    let (written_hash, pending) = (app.ai.project_hash.lock().unwrap().clone(), app.ai.pending_project.clone());
    let stop_requested = app.ai.stop_requested.clone();
    let activity = app.ai.activity.clone();
    let base_project = app.project.clone();
    app.ai.agent_base = Some(base_project.clone());
    // A version to go back to, whatever the agent does.
    if let Some(path) = &app.path {
        let label = format!("Before AI: {}", prompt.chars().take(60).collect::<String>());
        if let Err(e) = crate::versions::capture(path, &base_project, &label, true) {
            chat.lock().unwrap().push(line(Role::Error, format!("Couldn't save a version before the agent's turn: {e}")));
        }
    }
    std::thread::spawn(move || {
        note_custom_code_errors(&dir, &base_project);
        let before = snapshot(&dir);
        let mut cmd = Command::new(&bin);
        cmd.args(&argv).current_dir(&dir).env("PATH", &path).env("NO_COLOR", "1").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            cmd.process_group(0);
        }
        if !flutter_root.is_empty() {
            cmd.env("FLUTTER_ROOT", &flutter_root);
        }
        let spawned = cmd.spawn();
        let mut child = match spawned {
            Ok(c) => c,
            Err(e) => {
                chat.lock().unwrap().push(line(Role::Error, format!("Failed to start {}: {e}", a.name())));
                *running.lock().unwrap() = false;
                ctx.request_repaint();
                return;
            }
        };
        let out = child.stdout.take();
        let err = child.stderr.take();
        *child_slot.lock().unwrap() = Some(child);
        let errs: Shared<Vec<String>> = Default::default();
        let (e2, c2, a2) = (errs.clone(), ctx.clone(), activity.clone());
        let eh = std::thread::spawn(move || {
            if let Some(e) = err {
                for l in BufReader::new(e).lines().map_while(Result::ok) {
                    *a2.lock().unwrap() = Some(Instant::now());
                    let mut errors = e2.lock().unwrap();
                    if errors.len() == 64 { errors.remove(0); }
                    errors.push(l);
                    c2.request_repaint();
                }
            }
        });
        let (output_chat, output_ctx, output_activity) = (chat.clone(), ctx.clone(), activity.clone());
        let oh = std::thread::spawn(move || {
        if let Some(o) = out {
            for l in BufReader::new(o).lines().map_while(Result::ok) {
                *output_activity.lock().unwrap() = Some(Instant::now());
                let lines = parse(a, &l);
                let mut c = output_chat.lock().unwrap();
                append_lines(&mut c, lines, !l.trim_start().starts_with('{'));
                output_ctx.request_repaint();
            }
        }
        });
        let start = Instant::now();
        let mut observed_hash = written_hash.clone();
        let mut last_scan = Instant::now() - Duration::from_secs(1);
        let mut cancelled = false;
        let mut timeout = false;
        let code = loop {
            // Poll independently of stdout: MCP can save a page without producing an agent event.
            if last_scan.elapsed() >= Duration::from_millis(300) {
                if publish_project(&dir, &base_project, &mut observed_hash, &pending, false) {
                    *activity.lock().unwrap() = Some(Instant::now());
                    ctx.request_repaint();
                }
                last_scan = Instant::now();
            }
            cancelled |= *stop_requested.lock().unwrap();
            let idle = activity.lock().unwrap().map(|t| t.elapsed()).unwrap_or_default();
            timeout |= idle >= Duration::from_secs(180) || start.elapsed() >= Duration::from_secs(900);
            let mut slot = child_slot.lock().unwrap();
            let Some(child) = slot.as_mut() else { break None };
            if cancelled || timeout { terminate_agent(child); }
            match child.try_wait() {
                Ok(Some(status)) => {
                    // Also release pipes inherited by background commands after a normal CLI exit.
                    terminate_agent(child);
                    slot.take();
                    break status.code();
                }
                Err(_) => {
                    terminate_agent(child);
                    let _ = child.wait();
                    slot.take();
                    break None;
                }
                Ok(None) => {}
            }
            drop(slot);
            std::thread::sleep(Duration::from_millis(50));
        };
        // Never wait forever for a detached descendant that deliberately changed its process group.
        let drain = Instant::now();
        while (!eh.is_finished() || !oh.is_finished()) && drain.elapsed() < Duration::from_millis(500) {
            std::thread::sleep(Duration::from_millis(10));
        }
        if eh.is_finished() { let _ = eh.join(); }
        if oh.is_finished() { let _ = oh.join(); }
        publish_project(&dir, &base_project, &mut observed_hash, &pending, true);
        let errs = errs.lock().unwrap().clone();
        let mut c = chat.lock().unwrap();
        let reported: Vec<String> = errs.iter().cloned().chain(c.iter().rev().take(20).filter(|l| l.role == Role::Error).map(|l| l.text.clone())).collect();
        if a == Agent::Gemini && reported.iter().any(|e| e.contains("not trusted")) {
            c.push(line(Role::Info, "Gemini only edits files in folders you trust: use \"Trust this folder\" in ⚙ Set up your AI agent."));
        }
        if reported.iter().any(|e| model_refused(e)) {
            c.push(line(Role::Info, format!("{} refused the model: choose another one in ⚙ Set up your AI agent (its own list is there).", a.name())));
        }
        if timeout {
            c.push(line(Role::Error, "Generation timed out. The agent stopped responding or exceeded 15 minutes. Changes already applied in the builder are kept; you can retry from the description."));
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
        let after = snapshot(&dir);
        let changed: Vec<String> = after.iter().filter(|(k, v)| before.get(*k) != Some(*v)).map(|(k, _)| k.clone()).chain(before.keys().filter(|k| !after.contains_key(*k)).cloned()).collect();
        if !changed.is_empty() {
            c.push(line(Role::Info, format!("Changed {} file{}: {}. Run it with Local Run to try it.", changed.len(), if changed.len() == 1 { "" } else { "s" }, changed.join(", "))));
        }
        if require_changes && code == Some(0) && !cancelled && !timeout && observed_hash == written_hash {
            c.push(line(Role::Error, format!("The agent finished without applying changes to the editable builder project. Ask it to use the fullapp tools or {PROJECT_FILE}; Dart-only files do not create pages in the builder.")));
        }
        *running.lock().unwrap() = false;
        if chime {
            if chime_name.is_some() {
                crate::sound::request_named_turn_chime(&ctx, chime_name);
            } else {
                crate::sound::request_turn_chime(&ctx);
            }
        }
        ctx.request_repaint();
    });
}

/// "Test connection": one tiny message, read-only, that must answer OK.
pub(crate) fn test(app: &mut FlowApp, i: usize, ctx: &egui::Context) {
    let a = AGENTS[i];
    let Some(bin) = app.ai.status.lock().unwrap()[i].path.clone() else { return };
    let dir = project_dir(app);
    let _ = std::fs::create_dir_all(&dir);
    let model = setting(&app.project, &format!("ai.{}.model", a.key()), "");
    let argv = args(a, "Reply with the single word OK and nothing else.", &dir, &model, false, false);
    app.ai.status.lock().unwrap()[i].testing = true;
    let (status, ctx) = (app.ai.status.clone(), ctx.clone());
    std::thread::spawn(move || {
        let res = run_for(Command::new(&bin).args(&argv).current_dir(&dir).env("NO_COLOR", "1"), 180);
        let r = match res {
            None => (false, "No answer within 3 minutes.".to_string()),
            Some((code, out)) => {
                let text: String = out.lines().flat_map(|l| parse(a, l)).filter(|l| matches!(l.role, Role::Agent | Role::Delta)).map(|l| l.text).collect::<Vec<_>>().join(" ");
                if code == 0 && text.to_uppercase().contains("OK") {
                    (true, "Connected: the agent answered.".to_string())
                } else if model_refused(&out) {
                    (false, "Signed in, but the model was refused: choose another model below.".to_string())
                } else if needs_sign_in(&out) {
                    (false, "Not signed in.".to_string())
                } else {
                    (false, short(out.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("No answer."), 200))
                }
            }
        };
        let mut s = status.lock().unwrap();
        s[i].testing = false;
        if r.0 {
            s[i].signed_in = Some(true);
        }
        s[i].test = Some(r);
        ctx.request_repaint();
    });
}

/// Open Terminal in the project folder running a command (installing or signing in needs the person).
pub(crate) fn in_terminal(dir: &Path, command: &str) {
    let _ = std::fs::create_dir_all(dir);
    let script = format!("cd {} && {}", shell_quote(&dir.display().to_string()), command);
    let osa = format!("tell application \"Terminal\"\nactivate\ndo script \"{}\"\nend tell", script.replace('\\', "\\\\").replace('"', "\\\""));
    let _ = Command::new("/usr/bin/osascript").arg("-e").arg(osa).spawn();
}

pub(crate) fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}
