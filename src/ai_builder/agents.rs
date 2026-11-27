#![allow(unused_imports)]
use super::*;
use egui::{vec2, Color32, RichText, Stroke, Ui};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

// ---------------------------------------------------------------- finding and checking the agents

pub(crate) fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_default())
}

/// Folders agents are installed in besides PATH (an app opened from the Finder has a short PATH).
pub(crate) fn extra_dirs() -> Vec<PathBuf> {
    let h = home();
    vec![
        PathBuf::from("/opt/homebrew/bin"),
        PathBuf::from("/usr/local/bin"),
        h.join(".local/bin"),
        h.join(".npm-global/bin"),
        h.join(".bun/bin"),
        h.join(".claude/local"),
        h.join(".antigravity/bin"),
    ]
}

pub fn path_env() -> String {
    let mut parts: Vec<String> = extra_dirs().iter().map(|p| p.display().to_string()).collect();
    parts.push(std::env::var("PATH").unwrap_or_default());
    parts.push("/usr/bin:/bin:/usr/sbin:/sbin".into());
    parts.join(":")
}

pub fn find_bin(name: &str) -> Option<PathBuf> {
    std::env::var("PATH").unwrap_or_default().split(':').map(PathBuf::from).chain(extra_dirs()).map(|d| d.join(name)).find(|p| p.is_file())
}

/// Run a command and wait at most `secs`; None when it can't start or takes too long.
pub(crate) fn run_for(cmd: &mut Command, secs: u64) -> Option<(i32, String)> {
    let mut child = cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).env("PATH", path_env()).spawn().ok()?;
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let mut out = String::new();
                if let Some(mut o) = child.stdout.take() {
                    let _ = std::io::Read::read_to_string(&mut o, &mut out);
                }
                if let Some(mut e) = child.stderr.take() {
                    let _ = std::io::Read::read_to_string(&mut e, &mut out);
                }
                return Some((status.code().unwrap_or(-1), out));
            }
            Ok(None) if start.elapsed().as_secs() < secs => std::thread::sleep(Duration::from_millis(100)),
            _ => {
                let _ = child.kill();
                return None;
            }
        }
    }
}

pub(crate) fn env_set(k: &str) -> bool {
    std::env::var(k).map(|v| !v.trim().is_empty()).unwrap_or(false)
}

/// Whether the agent is signed in, from what it keeps on this computer (nothing is sent anywhere).
pub fn signed_in(a: Agent, bin: &Path) -> Option<bool> {
    let h = home();
    match a {
        // the keychain item the original reads ("Claude Code-credentials", 0x4028890), or an API key
        Agent::Claude => Some(
            env_set("ANTHROPIC_API_KEY")
                || h.join(".claude/.credentials.json").exists()
                || Command::new("/usr/bin/security").args(["find-generic-password", "-s", "Claude Code-credentials"]).stdout(Stdio::null()).stderr(Stdio::null()).status().map(|s| s.success()).unwrap_or(false),
        ),
        // "CODEX_API_KEY or OPENAI_API_KEY is required for API-key login." (0x4137a60), or `codex login status`
        Agent::Codex => Some(env_set("CODEX_API_KEY") || env_set("OPENAI_API_KEY") || run_for(Command::new(bin).args(["login", "status"]), 15).map(|(c, o)| c == 0 && o.contains("Logged in")).unwrap_or(false)),
        // GEMINI_API_KEY (0x3d8fd10) or a Google sign-in
        Agent::Gemini => Some(env_set("GEMINI_API_KEY") || env_set("GOOGLE_API_KEY") || h.join(".gemini/oauth_creds.json").exists()),
        // Antigravity keeps its sign-in in its own keyring; its token file next to its CLI data is a good sign
        Agent::Antigravity => {
            if h.join(".gemini/jetski-standalone-oauth-token").exists() {
                Some(true)
            } else {
                None
            }
        }
    }
}

/// The models an agent accepts: Codex's own catalogue (~/.codex/models_cache.json), `agy models`, Claude Code's
/// aliases, Gemini's current models (estimated).
pub fn models(a: Agent, bin: &Path) -> Vec<String> {
    match a {
        Agent::Claude => vec!["sonnet".into(), "opus".into(), "haiku".into()],
        Agent::Gemini => vec!["gemini-2.5-pro".into(), "gemini-2.5-flash".into()],
        Agent::Codex => {
            let mut out = vec![];
            if let Some(v) = std::fs::read_to_string(home().join(".codex/models_cache.json")).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()) {
                fn walk(v: &serde_json::Value, out: &mut Vec<String>) {
                    match v {
                        serde_json::Value::Object(m) => {
                            if let Some(s) = m.get("slug").and_then(|x| x.as_str()) {
                                if s.starts_with("gpt") && !out.contains(&s.to_string()) {
                                    out.push(s.to_string());
                                }
                            }
                            m.values().for_each(|x| walk(x, out));
                        }
                        serde_json::Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
                        _ => {}
                    }
                }
                walk(&v, &mut out);
            }
            out
        }
        Agent::Antigravity => run_for(Command::new(bin).arg("models"), 25)
            .map(|(_, o)| o.lines().filter(|l| l.contains('\t')).filter_map(|l| l.split('\t').next().map(|x| x.trim().to_string())).filter(|x| !x.is_empty()).collect())
            .unwrap_or_default(),
    }
}

/// Gemini CLI only edits files in folders the person trusts ("Approval mode overridden to \"default\" because the
/// current folder is not trusted."): add the project folder to ~/.gemini/trustedFolders.json.
pub fn trust_for_gemini(dir: &Path) -> Result<(), String> {
    let path = home().join(".gemini/trustedFolders.json");
    let mut v: serde_json::Value = std::fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_else(|| serde_json::json!({}));
    let obj = v.as_object_mut().ok_or("trustedFolders.json isn't a JSON object")?;
    obj.insert(dir.display().to_string(), serde_json::Value::String("TRUST_FOLDER".into()));
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(&path, serde_json::to_string_pretty(&v).unwrap_or_default()).map_err(|e| e.to_string())
}

pub fn gemini_trusts(dir: &Path) -> bool {
    std::fs::read_to_string(home().join(".gemini/trustedFolders.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .map(|v| {
            v.as_object().map(|o| o.iter().any(|(k, val)| val.as_str() != Some("DO_NOT_TRUST") && dir.display().to_string().starts_with(k.as_str()))).unwrap_or(false)
        })
        .unwrap_or(false)
}

pub fn check_all(ai: &mut AiBuilder, ctx: &egui::Context) {
    if *ai.checking.lock().unwrap() {
        return;
    }
    *ai.checking.lock().unwrap() = true;
    ai.checked = true;
    let (status, checking, ctx) = (ai.status.clone(), ai.checking.clone(), ctx.clone());
    std::thread::spawn(move || {
        // each agent is looked for on its own thread: a slow one (`agy models`, `codex login status`) holds no other
        let handles: Vec<_> = AGENTS.iter().enumerate().map(|(i, a)| {
            let (status, ctx) = (status.clone(), ctx.clone());
            let a = *a;
            std::thread::spawn(move || {
            let mut s = Status { looked: true, ..Default::default() };
            if let Some(p) = find_bin(a.bin()) {
                s.version = run_for(Command::new(&p).arg("--version"), 15).map(|(_, o)| o.lines().next().unwrap_or("").trim().to_string()).unwrap_or_default();
                s.signed_in = signed_in(a, &p);
                s.models = models(a, &p);
                s.path = Some(p);
            }
            let old = status.lock().unwrap()[i].test.clone();
            s.test = old;
            status.lock().unwrap()[i] = s;
            ctx.request_repaint();
            })
        }).collect();
        for h in handles {
            let _ = h.join();
        }
        *checking.lock().unwrap() = false;
        ctx.request_repaint();
    });
}

// ---------------------------------------------------------------- the command for one message

pub fn setting(p: &crate::model::Project, key: &str, default: &str) -> String {
    p.settings.get(key).cloned().unwrap_or_else(|| default.to_string())
}

/// What "Accept edits" lets the agent do without asking: edit files, read the project and run the usual Flutter
/// development commands. Anything else stops the turn and the panel offers "Allow and continue".
pub const DEV_TOOLS: [&str; 23] = [
    "mcp__fullapp", "Read", "Edit", "MultiEdit", "Write", "Glob", "Grep", "LS", "TodoWrite", "NotebookEdit", "WebFetch", "WebSearch",
    "Bash(flutter:*)", "Bash(dart:*)", "Bash(ls:*)", "Bash(cat:*)", "Bash(grep:*)", "Bash(find:*)", "Bash(mkdir:*)",
    "Bash(head:*)", "Bash(tail:*)", "Bash(wc:*)", "Bash(pod:*)",
];

/// The modes, as the original names them (agent_chat_approval_policy_, 0x3ea34d0): "Accept edits" (0x3dc58f0),
/// "Full access" (0x4069350 "Full access to all features." is the nearest text; the name is the rebuild's) and
/// "Ask Agent" (0x3e0dbc0, read-only).
pub fn mode_label(mode: &str) -> &'static str {
    match mode {
        "full" => "Full access",
        "plan" => "Ask Agent",
        _ => "Accept edits",
    }
}

/// The original's Permission Rules (0x4113160, agent_permission_rules_io.dart 0x3d28a20): "Rules are action(target).
/// For example: command(git), command(npm run (build|lint|test)), write_file(src/), read_url(google.com),
/// mcp(fullapp/*). Deny wins over ask, and ask over allow. Anything unlisted defaults to ask, which a panel
/// turn cannot answer, so allow what the agent should be able to run." (0x3d48360)
pub const RULES_HELP: &str = "Rules are action(target).\n\nFor example: command(git), command(npm run (build|lint|test)), write_file(src/), read_url(google.com), mcp(fullapp/*).\n\nDeny wins over ask, and ask over allow. Anything unlisted defaults to ask, which a panel turn cannot answer, so allow what the agent should be able to run.";

/// Allowed by default: the Flutter development commands.
pub const DEFAULT_ALLOW: [&str; 28] = [
    // the original pre-approves its own MCP server for the workspace (0x3d3ff20, 0x4118ec0)
    "mcp(fullapp/*)",
    "command(flutter)", "command(dart)", "command(ls)", "command(cat)", "command(grep)", "command(find)", "command(mkdir)",
    "command(head)", "command(tail)", "command(wc)", "command(pod)", "command(cd)", "command(pwd)", "command(echo)",
    "command(sed)", "command(which)", "command(sort)", "command(uniq)", "command(diff)", "command(test)", "command(true)",
    "command(xargs)", "command(rtk)", "command(git status)", "command(git diff)", "command(git log)", "command(tree)",
];

/// One rule split into its action and target: `command(npm run build)` → ("command", "npm run build").
pub fn split_rule(rule: &str) -> Option<(String, String)> {
    let r = rule.trim();
    let open = r.find('(')?;
    if !r.ends_with(')') {
        return None;
    }
    let action = r[..open].trim().to_lowercase();
    let target = r[open + 1..r.len() - 1].trim().to_string();
    (!action.is_empty()).then_some((action, target))
}

/// A rule in Claude Code's own syntax (`--allowedTools` / `--disallowedTools`).
pub fn to_claude(rule: &str) -> Option<String> {
    let Some((action, target)) = split_rule(rule) else {
        // a tool name on its own (WebSearch, Edit…) passes through
        return (!rule.trim().is_empty() && !rule.contains(' ')).then(|| rule.trim().to_string());
    };
    Some(match action.as_str() {
        "command" if target.is_empty() || target == "*" => "Bash".into(),
        "command" => format!("Bash({target}:*)"),
        "write_file" => format!("Edit({}**)", target),
        "read_url" => format!("WebFetch(domain:{target})"),
        "mcp" => format!("mcp__{}", target.trim_end_matches("/*").replace('/', "__")),
        // already in Claude's syntax (Bash(npm:*), WebFetch(domain:x)…)
        _ => rule.trim().to_string(),
    })
}

/// A rule in Gemini CLI's syntax (`run_shell_command(flutterflow)`, 0x3f923f0).
pub fn to_gemini(rule: &str) -> Option<String> {
    let (action, target) = split_rule(rule)?;
    (action == "command" && !target.is_empty()).then(|| format!("run_shell_command({target})"))
}

/// The rules of one list ("allow", "ask" or "deny") kept with the project; allow starts with DEFAULT_ALLOW.
pub fn rules(p: &crate::model::Project, list: &str) -> Vec<String> {
    let key = format!("ai.rules.{list}");
    let text = match p.settings.get(&key) {
        Some(t) => t.clone(),
        None if list == "allow" => {
            // rules allowed before lists existed (Claude syntax) join the defaults
            let mut v: Vec<String> = DEFAULT_ALLOW.iter().map(|s| s.to_string()).collect();
            for old in setting(p, "ai.allowed", "").lines() {
                let r = old.trim().strip_prefix("Bash(").and_then(|x| x.strip_suffix(":*)")).map(|c| format!("command({c})")).unwrap_or_else(|| old.trim().to_string());
                if !r.is_empty() && !v.contains(&r) {
                    v.push(r);
                }
            }
            v.join("\n")
        }
        None => String::new(),
    };
    text.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect()
}

/// What the agent may run this turn: allow minus whatever ask or deny also names (deny wins over ask, ask over
/// allow), plus the rules allowed once; and what it must never run.
pub fn effective_rules(p: &crate::model::Project, once: &[String]) -> (Vec<String>, Vec<String>) {
    let deny = rules(p, "deny");
    let ask = rules(p, "ask");
    let mut allow: Vec<String> = vec![];
    for r in DEFAULT_ALLOW.iter().map(|s| s.to_string()).chain(rules(p, "allow")).chain(once.iter().cloned()) {
        if !deny.contains(&r) && !ask.contains(&r) && !allow.contains(&r) {
            allow.push(r);
        }
    }
    (allow, deny)
}

/// The permission rule for something Claude Code was refused (`permission_denials` in its result).
pub fn rule_for(tool: &str, input: &serde_json::Value) -> String {
    match tool {
        "Bash" => {
            let cmd = input.get("command").and_then(|x| x.as_str()).unwrap_or("").trim();
            let first = cmd.split_whitespace().next().unwrap_or("");
            let first = first.rsplit('/').next().unwrap_or(first);
            if first.is_empty() { "command(*)".into() } else { format!("command({first})") }
        }
        "Edit" | "Write" | "MultiEdit" | "NotebookEdit" => {
            let path = input.get("file_path").or_else(|| input.get("notebook_path")).and_then(|x| x.as_str()).unwrap_or("");
            let dir = Path::new(path).parent().map(|d| d.display().to_string()).unwrap_or_default();
            format!("write_file({}/)", dir.trim_end_matches('/'))
        }
        "WebFetch" => {
            let url = input.get("url").and_then(|x| x.as_str()).unwrap_or("");
            let host = url.split("://").nth(1).unwrap_or(url).split('/').next().unwrap_or("");
            format!("read_url({host})")
        }
        t if t.starts_with("mcp__") => format!("mcp({}/*)", t.trim_start_matches("mcp__").split("__").next().unwrap_or("")),
        t => t.to_string(),
    }
}

/// Whether an answer ends by asking the person for permission (agents that don't report refusals as data).
pub fn asks_permission(text: &str) -> bool {
    let t = text.to_lowercase();
    ["permission", "approve", "approval", "allow me", "grant", "authoriz", "autoris"].iter().any(|w| t.contains(w))
}

/// The project tool behind an agent's tool name, as the original reads it:
/// `^(?:mcp_+)?flutterflow_ai_+([A-Za-z0-9_.-]+)$` (0x3fcf5d0), with this server's name, `fullapp`.
/// `mcp__fullapp__add_page` → `add_page`.
pub fn flutterflow_tool(name: &str) -> Option<String> {
    let rest = name.trim_start_matches("mcp").trim_start_matches('_');
    let rest = if name.starts_with("mcp_") { rest } else { name };
    let tail = rest.strip_prefix(crate::mcp::SERVER)?;
    if !tail.starts_with('_') {
        return None;
    }
    let tool = tail.trim_start_matches('_');
    (!tool.is_empty() && tool.chars().all(|c| c.is_ascii_alphanumeric() || "_.-".contains(c))).then(|| tool.to_string())
}

/// Arguments for one message. `edit`: may change files (otherwise plan only); `cont`: continue the conversation.
pub fn args(a: Agent, prompt: &str, dir: &Path, model: &str, edit: bool, cont: bool) -> Vec<String> {
    args_for(a, prompt, dir, model, if edit { "edit" } else { "plan" }, cont, &[])
}

/// Arguments for one message in a mode (`edit`, `full` or `plan`), with the rules the person allowed on top of
/// DEV_TOOLS.
pub fn args_for(a: Agent, prompt: &str, dir: &Path, model: &str, mode: &str, cont: bool, allowed: &[String]) -> Vec<String> {
    let allow: Vec<String> = DEFAULT_ALLOW.iter().map(|s| s.to_string()).chain(allowed.iter().cloned()).collect();
    args_rules(a, prompt, dir, model, mode, cont, &allow, &[])
}

/// `allow` and `deny` are rules in the original's action(target) form (Claude-syntax rules pass through).
#[allow(clippy::too_many_arguments)]
pub fn args_rules(a: Agent, prompt: &str, dir: &Path, model: &str, mode: &str, cont: bool, allow: &[String], deny: &[String]) -> Vec<String> {
    let allowed = allow;
    let edit = mode != "plan";
    let full = mode == "full";
    let mut v: Vec<String> = vec![];
    let s = |x: &str| x.to_string();
    match a {
        Agent::Claude => {
            v.extend([s("-p"), s(prompt), s("--output-format"), s("stream-json"), s("--verbose")]);
            if let Ok(exe) = std::env::current_exe() {
                v.extend([s("--mcp-config"), crate::mcp::claude_config(&exe, dir)]);
            }
            if full {
                v.push(s("--dangerously-skip-permissions"));
            } else {
                v.extend([s("--permission-mode"), s(if edit { "acceptEdits" } else { "plan" })]);
                if edit {
                    v.push(s("--allowedTools"));
                    v.extend(DEV_TOOLS.iter().filter(|t| t.starts_with("Bash(") == false).map(|t| s(t)));
                    v.extend(allowed.iter().filter_map(|r| to_claude(r)));
                }
            }
            let d: Vec<String> = deny.iter().filter_map(|r| to_claude(r)).collect();
            if !d.is_empty() {
                v.push(s("--disallowedTools"));
                v.extend(d);
            }
            if cont {
                v.push(s("--continue"));
            }
            if !model.is_empty() {
                v.extend([s("--model"), s(model)]);
            }
        }
        Agent::Codex => {
            // `codex exec` refuses folders that aren't git repositories without --skip-git-repo-check
            v.extend([s("exec"), s("--json"), s("--skip-git-repo-check")]);
            if full {
                v.push(s("--dangerously-bypass-approvals-and-sandbox"));
            } else {
                v.extend([s("-s"), s(if edit { "workspace-write" } else { "read-only" })]);
                if edit {
                    // `flutter pub get` needs the network, which workspace-write blocks by default
                    v.extend([s("-c"), s("sandbox_workspace_write.network_access=true")]);
                }
            }
            v.extend([s("-C"), dir.display().to_string()]);
            if let Ok(exe) = std::env::current_exe() {
                v.extend([s("-c"), format!("mcp_servers.{}.command={}", crate::mcp::SERVER, serde_json::json!(exe.display().to_string()))]);
                v.extend([s("-c"), format!("mcp_servers.{}.args={}", crate::mcp::SERVER, serde_json::json!(["--mcp-server", dir.display().to_string()]))]);
            }
            if !model.is_empty() {
                v.extend([s("-m"), s(model)]);
            }
            v.push(s(prompt));
        }
        Agent::Gemini => {
            v.extend([s("-p"), s(prompt), s("--approval-mode"), s(if full { "yolo" } else if edit { "auto_edit" } else { "plan" })]);
            v.extend([s("--output-format"), s("stream-json")]);
            v.push(format!("--allowed-mcp-server-names={}", crate::mcp::SERVER));
            if edit && !full {
                // without this Gemini refuses every shell command in a non-interactive run
                for t in allowed.iter().filter_map(|r| to_gemini(r)) {
                    v.push(format!("--allowed-tools={t}"));
                }
            }
            if !model.is_empty() {
                v.extend([s("-m"), s(model)]);
            }
        }
        Agent::Antigravity => {
            v.extend([s("-p"), s(prompt), s("--output-format"), s("stream-json")]);
            if full {
                v.push(s("--dangerously-skip-permissions"));
            } else {
                // `auto` lets Antigravity run the commands it judges safe instead of stopping to ask
                v.extend([s("--mode"), s(if edit { "auto" } else { "plan" })]);
            }
            if cont {
                v.push(s("--continue"));
            }
            if !model.is_empty() {
                v.extend([s("--model"), s(model)]);
            }
        }
    }
    v
}

pub(crate) fn short(s: &str, n: usize) -> String {
    let t = s.trim();
    if t.chars().count() > n {
        format!("{}…", t.chars().take(n).collect::<String>())
    } else {
        t.to_string()
    }
}

/// What one line of the agent's output says (JSON events from Claude, Codex and Antigravity; plain text otherwise).
pub fn parse(a: Agent, raw: &str) -> Vec<Line> {
    let raw = raw.trim_end();
    if raw.trim().is_empty() {
        return vec![];
    }
    let Ok(v) = serde_json::from_str::<serde_json::Value>(raw) else {
        return vec![line(Role::Agent, raw)];
    };
    let t = v.get("type").and_then(|x| x.as_str()).unwrap_or("");
    let mut out = vec![];
    // Antigravity stream-json: {"event": "init" | "step_update" | "result" | "error", ...}
    if a == Agent::Antigravity { if let Some(ev) = v.get("event").and_then(|x| x.as_str()) {
        match ev {
            "init" => out.push(line(Role::Info, "Session started")),
            "step_update" => {
                let su = v.get("step_update").cloned().unwrap_or_default();
                let kind = su.get("step_type").and_then(|x| x.as_str()).unwrap_or("");
                let state = su.get("state").and_then(|x| x.as_str()).unwrap_or("");
                match kind {
                    "agent_response" => {
                        if let Some(d) = su.get("text_delta").and_then(|x| x.as_str()) {
                            if !d.is_empty() {
                                out.push(line(Role::Delta, d));
                            }
                        }
                    }
                    "user_input" | "" => {}
                    other if state == "ACTIVE" || state == "DONE" || state == "ERROR" => {
                        let name = su.get("tool_name").and_then(|x| x.as_str()).unwrap_or(other);
                        out.push(tool_line(su.get("id").and_then(|x| x.as_str()).unwrap_or(""), name,
                            su.get("input").unwrap_or(&su), su.get("output").map(value_text).unwrap_or_default(),
                            if state == "ACTIVE" { ToolState::Running } else if state == "ERROR" { ToolState::Failed } else { ToolState::Complete }));
                    }
                    _ => {}
                }
            }
            "result" => {
                let r = v.get("result").cloned().unwrap_or_default();
                let status = r.get("status").and_then(|x| x.as_str()).unwrap_or("");
                if status != "SUCCESS" && !status.is_empty() {
                    out.push(line(Role::Error, format!("Antigravity finished with status {status}")));
                }
                let secs = r.get("duration_seconds").and_then(|x| x.as_f64()).map(|d| format!(" · {d:.0} s")).unwrap_or_default();
                out.push(line(Role::Info, format!("Done{secs}")));
            }
            "error" => out.push(line(Role::Error, v.pointer("/error/message").or_else(|| v.get("message")).and_then(|x| x.as_str()).unwrap_or("Antigravity reported an error."))),
            _ => {}
        }
        out.retain(|l| !l.text.is_empty());
        return out;
    }}
    match (a, t) {
        (Agent::Gemini, "init") => {},
        (Agent::Gemini, "message") => {
            if v.get("role").and_then(|x| x.as_str()) == Some("assistant") {
                out.push(line(if v.get("delta").and_then(|x| x.as_bool()).unwrap_or(false) { Role::Delta } else { Role::Agent },
                    v.get("content").and_then(|x| x.as_str()).unwrap_or("")));
            }
        }
        (Agent::Gemini, "tool_use") => out.push(tool_line(
            v.get("tool_id").and_then(|x| x.as_str()).unwrap_or(""),
            v.get("tool_name").and_then(|x| x.as_str()).unwrap_or("tool"),
            v.get("parameters").unwrap_or(&serde_json::Value::Null), String::new(), ToolState::Running)),
        (Agent::Gemini, "tool_result") => out.push(tool_line(
            v.get("tool_id").and_then(|x| x.as_str()).unwrap_or(""), "", &serde_json::Value::Null,
            v.get("output").or_else(|| v.get("error")).map(value_text).unwrap_or_default(),
            if v.get("status").and_then(|x| x.as_str()) == Some("error") { ToolState::Failed } else { ToolState::Complete })),
        (Agent::Gemini, "result") => {
            if v.get("status").and_then(|x| x.as_str()) == Some("error") {
                out.push(line(Role::Error, v.pointer("/error/message").and_then(|x| x.as_str()).unwrap_or("Gemini reported an error.")));
            } else { out.push(line(Role::Info, "Done")); }
        }
        // Claude Code stream-json
        (_, "assistant") => {
            for c in v.pointer("/message/content").and_then(|x| x.as_array()).cloned().unwrap_or_default() {
                match c.get("type").and_then(|x| x.as_str()) {
                    Some("text") => out.push(line(Role::Agent, c.get("text").and_then(|x| x.as_str()).unwrap_or(""))),
                    Some("tool_use") => {
                        let raw = c.get("name").and_then(|x| x.as_str()).unwrap_or("tool");
                        let input = c.get("input").cloned().unwrap_or_default();
                        out.push(tool_line(c.get("id").and_then(|x| x.as_str()).unwrap_or(""), raw, &input, String::new(), ToolState::Running));
                    }
                    _ => {}
                }
            }
        }
        (_, "result") => {
            let cost = v.get("total_cost_usd").and_then(|x| x.as_f64()).map(|c| format!(" · ${c:.4}")).unwrap_or_default();
            let secs = v.get("duration_ms").and_then(|x| x.as_f64()).map(|d| format!(" · {:.0} s", d / 1000.0)).unwrap_or_default();
            let mut seen = vec![];
            for d in v.get("permission_denials").and_then(|x| x.as_array()).cloned().unwrap_or_default() {
                let rule = rule_for(d.get("tool_name").and_then(|x| x.as_str()).unwrap_or(""), &d.get("tool_input").cloned().unwrap_or_default());
                if !rule.is_empty() && !seen.contains(&rule) {
                    seen.push(rule.clone());
                    out.push(line(Role::Blocked, rule));
                }
            }
            if v.get("is_error").and_then(|x| x.as_bool()).unwrap_or(false) {
                out.push(line(Role::Error, v.get("result").and_then(|x| x.as_str()).unwrap_or("The agent stopped with an error.")));
            }
            out.push(line(Role::Info, format!("Done{secs}{cost}")));
        }
        (Agent::Claude, "system") => {
            if let Some(m) = v.get("model").and_then(|x| x.as_str()) {
                out.push(line(Role::Info, format!("Session started · {m}")));
            }
        }
        (_, "user") => {
            for c in v.pointer("/message/content").and_then(|x| x.as_array()).into_iter().flatten() {
                if c.get("type").and_then(|x| x.as_str()) == Some("tool_result") {
                    out.push(tool_line(c.get("tool_use_id").and_then(|x| x.as_str()).unwrap_or(""), "", &serde_json::Value::Null,
                        c.get("content").map(value_text).unwrap_or_default(),
                        if c.get("is_error").and_then(|x| x.as_bool()).unwrap_or(false) { ToolState::Failed } else { ToolState::Complete }));
                }
            }
        }
        // Codex `exec --json` events
        (_, "item.completed") | (_, "item.started") | (_, "item.updated") => {
            let item = v.get("item").cloned().unwrap_or_default();
            let done = t == "item.completed";
            match item.get("type").and_then(|x| x.as_str()) {
                Some("agent_message") if done => out.push(line(Role::Agent, item.get("text").and_then(|x| x.as_str()).unwrap_or(""))),
                // Codex reports warnings as error items; the turn goes on
                Some("error") if done => out.push(line(Role::Info, format!("Codex: {}", item.get("message").and_then(|x| x.as_str()).unwrap_or("")))),
                Some("command_execution") => out.push(tool_line(item.get("id").and_then(|x| x.as_str()).unwrap_or(""), "command_execution",
                    item.get("command").unwrap_or(&serde_json::Value::Null), item.get("aggregated_output").map(value_text).unwrap_or_default(),
                    if item.get("exit_code").and_then(|x| x.as_i64()).is_some_and(|c| c != 0) || item.get("status").and_then(|x| x.as_str()) == Some("failed") { ToolState::Failed }
                    else if done { ToolState::Complete } else { ToolState::Running })),
                Some("mcp_tool_call") => {
                    let server = item.get("server").and_then(|x| x.as_str()).unwrap_or("MCP");
                    let tool = item.get("tool").and_then(|x| x.as_str()).unwrap_or("tool");
                    out.push(tool_line(item.get("id").and_then(|x| x.as_str()).unwrap_or(""), &format!("mcp__{server}__{tool}"),
                        item.get("arguments").unwrap_or(&serde_json::Value::Null), item.get("result").or_else(|| item.get("error")).map(value_text).unwrap_or_default(),
                        if item.get("status").and_then(|x| x.as_str()) == Some("failed") || item.get("error").is_some_and(|v| !v.is_null()) { ToolState::Failed }
                        else if done { ToolState::Complete } else { ToolState::Running }));
                }
                Some("file_change") if done => {
                    let files: Vec<String> = item.get("changes").and_then(|x| x.as_array()).cloned().unwrap_or_default().iter().filter_map(|c| c.get("path").and_then(|x| x.as_str()).map(String::from)).collect();
                    out.push(line(Role::Tool, format!("edit {}", files.join(", "))));
                }
                _ => {}
            }
        }
        (_, "turn.completed") => out.push(line(Role::Info, "Done")),
        (_, "turn.failed") | (_, "error") => {
            let m = v.pointer("/error/message").or_else(|| v.get("message")).and_then(|x| x.as_str()).unwrap_or("The agent reported an error.");
            out.push(line(Role::Error, m));
        }
        (_, "thread.started") | (_, "turn.started") => {}
        // anything else: the text it carries, if any
        _ => {
            fn find(v: &serde_json::Value, depth: usize) -> Option<String> {
                if depth > 4 {
                    return None;
                }
                for k in ["text", "content", "message", "result"] {
                    if let Some(s) = v.get(k).and_then(|x| x.as_str()) {
                        if !s.trim().is_empty() {
                            return Some(s.to_string());
                        }
                    }
                }
                match v {
                    serde_json::Value::Object(m) => m.values().find_map(|x| find(x, depth + 1)),
                    serde_json::Value::Array(a) => a.iter().find_map(|x| find(x, depth + 1)),
                    _ => None,
                }
            }
            if let Some(s) = find(&v, 0) {
                out.push(line(Role::Agent, s));
            }
        }
    }
    out.retain(|l| l.tool.is_some() || !l.text.trim().is_empty());
    out
}

pub(crate) fn value_text(value: &serde_json::Value) -> String {
    value.as_str().map(String::from).unwrap_or_else(|| serde_json::to_string_pretty(value).unwrap_or_default())
}

/// A model the agent refuses ("The 'x' model is not supported when using Codex with a ChatGPT account.").
pub fn model_refused(text: &str) -> bool {
    let t = text.to_lowercase();
    t.contains("model") && (t.contains("not supported") || t.contains("not found") || t.contains("does not exist") || t.contains("invalid model"))
}

/// Words in an agent's errors that mean it needs signing in.
pub fn needs_sign_in(text: &str) -> bool {
    let t = text.to_lowercase();
    ["not logged in", "please log in", "please login", "/login", "authenticat", "unauthorized", "401", "invalid api key", "api key", "sign in", "credentials", "auth method"].iter().any(|w| t.contains(w))
}
