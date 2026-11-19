//! AI Builder: build and edit the exported Flutter project by chatting with a coding agent the person already
//! uses (Claude Code, Codex, Gemini CLI or Antigravity), as the original's agent_chat does ("Build and edit this
//! project by chatting with a coding agent, powered by your own Claude or Codex.", 0x3dfcd50).
//!
//! Each message runs the agent's own command line once, non-interactively, in the project folder; its output is
//! read line by line (JSON events where the agent offers them). Nothing is sent anywhere else: the agent uses its
//! own sign-in and plan. See MECHANICS.md, "AI Builder".

use crate::app::*;
use egui::{vec2, Color32, RichText, Stroke, Ui};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

type Shared<T> = Arc<Mutex<T>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Agent {
    Claude,
    Codex,
    Gemini,
    Antigravity,
}

pub const AGENTS: [Agent; 4] = [Agent::Claude, Agent::Codex, Agent::Gemini, Agent::Antigravity];

impl Agent {
    pub fn name(self) -> &'static str {
        match self {
            Agent::Claude => "Claude Code",
            Agent::Codex => "Codex",
            Agent::Gemini => "Gemini CLI",
            Agent::Antigravity => "Antigravity",
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Agent::Claude => "claude",
            Agent::Codex => "codex",
            Agent::Gemini => "gemini",
            Agent::Antigravity => "antigravity",
        }
    }
    /// The command-line program.
    pub fn bin(self) -> &'static str {
        match self {
            Agent::Claude => "claude",
            Agent::Codex => "codex",
            Agent::Gemini => "gemini",
            Agent::Antigravity => "agy",
        }
    }
    /// Install commands: Codex, Gemini and Antigravity are the original's (0x4242350, 0x3d8dd70, 0x3df2ee0);
    /// Claude Code's is Anthropic's published npm package (estimated).
    pub fn install(self) -> &'static str {
        match self {
            // the original's installer for Claude Code (0x42059b0); npm/@openai/codex (0x4242350),
            // npm/@google/gemini-cli (0x3d8dd70), antigravity install.sh (0x3df2ee0)
            Agent::Claude => "curl -fsSL https://claude.ai/install.sh | bash",
            Agent::Codex => "npm install -g @openai/codex",
            Agent::Gemini => "npm install -g @google/gemini-cli",
            Agent::Antigravity => "curl -fsSL https://antigravity.google/cli/install.sh | bash",
        }
    }
    /// Documentation links as the original gives them (0x3e56090, 0x3c6fc10, 0x3d30630, 0x423b3d0).
    pub fn docs(self) -> &'static str {
        match self {
            Agent::Claude => "https://docs.claude.com/en/docs/claude-code",
            Agent::Codex => "https://developers.openai.com/codex/cli",
            Agent::Gemini => "https://github.com/google-gemini/gemini-cli",
            Agent::Antigravity => "https://antigravity.google/product/antigravity-cli",
        }
    }
    /// What to run in Terminal to sign in, and what to do there.
    pub fn sign_in(self) -> (&'static str, &'static str) {
        match self {
            // "Claude authentication is required." (0x3e91a40), "Please run /login" (0x3e14f90),
            // "Sign in with your ChatGPT account to access Codex." (0x3f9a510)
            Agent::Claude => ("claude", "Claude authentication is required. Please run /login in the terminal, then choose \"Log in with Claude\"."),
            Agent::Codex => ("codex login", "Sign in with your ChatGPT account to access Codex."),
            Agent::Gemini => ("gemini", "Type /auth in the terminal below, then pick \"Login with Google\" (or paste a Gemini API key)."),
            Agent::Antigravity => ("agy", "Sign in with your Google account when Antigravity asks."),
        }
    }
    /// Whether the agent can continue the previous conversation from its command line.
    pub fn can_continue(self) -> bool {
        matches!(self, Agent::Claude | Agent::Antigravity)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Status {
    pub path: Option<PathBuf>,
    pub version: String,
    /// Some(true) signed in, Some(false) not, None can't tell without a test.
    pub signed_in: Option<bool>,
    /// Result of "Test connection": (worked, what it said).
    pub test: Option<(bool, String)>,
    pub testing: bool,
    /// Models the agent accepts, from its own list where it has one.
    pub models: Vec<String>,
    /// This agent has been looked for (until then the card says "Checking…", not "Not installed").
    pub looked: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    User,
    Agent,
    /// A piece of the agent's answer arriving bit by bit (Antigravity): added to the answer in progress.
    Delta,
    /// Something the agent wanted to do and wasn't allowed to (its text is the permission rule, e.g. `Bash(npm:*)`).
    Blocked,
    Tool,
    Info,
    Error,
}

#[derive(Clone, Debug)]
pub struct Line {
    pub role: Role,
    pub text: String,
    pub tool: Option<ToolCall>,
}

pub(crate) fn line(role: Role, text: impl Into<String>) -> Line {
    Line { role, text: text.into(), tool: None }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolState { Running, Complete, Failed }

#[derive(Clone, Debug)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub shell: bool,
    pub input: String,
    pub output: String,
    pub state: ToolState,
}

fn tool_line(id: &str, name: &str, input: &serde_json::Value, output: String, state: ToolState) -> Line {
    let shell = matches!(name, "Bash" | "bash" | "run_shell_command" | "shell_command" | "command_execution" | "exec_command" | "shell");
    let detail = input.as_str().map(String::from).unwrap_or_else(|| serde_json::to_string_pretty(input).unwrap_or_default());
    let what = ["command", "file_path", "path", "name", "page", "widget_id", "pattern", "url"]
        .iter().find_map(|key| input.get(*key).and_then(|v| v.as_str())).unwrap_or_else(|| input.as_str().unwrap_or(""));
    let title = flutterflow_tool(name).map(|t| format!("✦ {t}")).unwrap_or_else(|| name.to_string());
    Line { role: Role::Tool, text: format!("{title} {}", short(what, 120)).trim_end().to_string(),
        tool: Some(ToolCall { id: id.into(), name: name.into(), shell, input: detail, output, state }) }
}

/// Start/update/result events refer to the same call. Keep its original place
/// in the conversation and retain all details behind the collapsed row.
pub(crate) fn append_lines(chat: &mut Vec<Line>, lines: Vec<Line>, plain: bool) {
    for incoming in lines {
        if let Some(tool) = &incoming.tool {
            if !tool.id.is_empty() {
                let previous = chat.iter_mut().rev().take_while(|l| l.role != Role::User)
                    .find(|l| l.tool.as_ref().is_some_and(|t| t.id == tool.id));
                if let Some(previous) = previous {
                    let old = previous.tool.as_mut().unwrap();
                    if !tool.name.is_empty() {
                        old.name = tool.name.clone(); old.shell = tool.shell;
                        old.input = tool.input.clone(); previous.text = incoming.text;
                    }
                    old.state = tool.state;
                    if !tool.output.is_empty() { old.output = tool.output.clone(); }
                    continue;
                }
            }
        }
        match chat.last_mut() {
            Some(last) if incoming.role == Role::Delta && last.role == Role::Agent => last.text.push_str(&incoming.text),
            _ if incoming.role == Role::Delta => chat.push(line(Role::Agent, incoming.text)),
            Some(last) if plain && last.role == Role::Agent && incoming.role == Role::Agent => {
                last.text.push('\n'); last.text.push_str(&incoming.text);
            }
            _ => chat.push(incoming),
        }
    }
}

pub struct AiBuilder {
    pub sel: usize,
    pub status: Shared<Vec<Status>>,
    pub checking: Shared<bool>,
    pub checked: bool,
    pub prompt: String,
    #[cfg(target_os = "macos")]
    last_synthetic_paste: Option<Instant>,
    pub chat: Shared<Vec<Line>>,
    pub(crate) expanded_tools: std::collections::HashSet<usize>,
    pub running: Shared<bool>,
    /// Last output or valid project update, used for visible stalled-request feedback.
    pub activity: Shared<Option<Instant>>,
    child: Shared<Option<Child>>,
    stop_requested: Shared<bool>,
    pub started: Option<Instant>,
    /// Turns sent in this conversation (to continue it).
    pub turns: usize,
    /// Generated files someone changed, kept at the last sync (they no longer follow the builder until locked).
    pub kept: Vec<String>,
    /// The project.json written for the agent this turn (its hash) and, after the turn, what the agent left there.
    pub project_hash: Shared<String>,
    pub pending_project: Shared<Option<String>>,
    /// What the agent's project.json was based on: the project when the turn started, then the agent's last import.
    /// Changes the person made meanwhile are merged with the agent's instead of being overwritten.
    pub agent_base: Option<crate::model::Project>,
    /// The project the conversation belongs to: another project starts a new conversation.
    pub for_project: String,
    /// The AI Agent panel is open ("Open AI Agent Panel" / "Close AI Agent Panel", 0x4183890 / 0x3e6a240).
    pub open: bool,
    /// Docked on the left instead of the right (agent_chat_dock_left_aligned, 0x3c75a90).
    pub left: bool,
    /// Undocked into its own window ("Dock into editor" brings it back, 0x3ec82f0).
    pub window: bool,
    pub window_geometry: crate::agent_window::Geometry,
    /// Showing the agent set-up ("Set up your AI agent", 0x3d2ef40) instead of the chat.
    pub setup: bool,
}

impl Default for AiBuilder {
    fn default() -> Self {
        AiBuilder {
            sel: 0,
            status: Arc::new(Mutex::new(vec![Status::default(); AGENTS.len()])),
            checking: Default::default(),
            checked: false,
            prompt: String::new(),
            #[cfg(target_os = "macos")]
            last_synthetic_paste: None,
            open: false,
            left: false,
            window: false,
            window_geometry: Default::default(),
            setup: false,
            chat: Default::default(),
            expanded_tools: Default::default(),
            running: Default::default(),
            activity: Default::default(),
            child: Default::default(),
            stop_requested: Default::default(),
            started: None,
            turns: 0,
            kept: vec![],
            project_hash: Default::default(),
            pending_project: Default::default(),
            agent_base: None,
            for_project: String::new(),
        }
    }
}

impl AiBuilder {
    /// Stop a running agent (Stop button, closing the app).
    pub fn stop(&mut self) {
        *self.stop_requested.lock().unwrap() = true;
        // Also terminate synchronously when the desktop app is closing: its
        // worker may not get another scheduling turn before process exit.
        if let Some(child) = self.child.lock().unwrap().as_mut() { terminate_agent(child); }
    }
}

/// Each turn owns a process group, including its MCP server and shell commands.
/// Killing only the CLI leaves inherited output pipes open and strands Stop.
fn terminate_agent(child: &mut Child) {
    #[cfg(unix)]
    {
        let _ = Command::new("/bin/kill").args(["-KILL", "--", &format!("-{}", child.id())])
            .stdout(Stdio::null()).stderr(Stdio::null()).status();
    }
    #[cfg(windows)]
    {
        let _ = Command::new("taskkill").args(["/PID", &child.id().to_string(), "/T", "/F"])
            .stdout(Stdio::null()).stderr(Stdio::null()).status();
    }
    let _ = child.kill();
}

// ---------------------------------------------------------------- finding and checking the agents

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_default())
}

/// Folders agents are installed in besides PATH (an app opened from the Finder has a short PATH).
fn extra_dirs() -> Vec<PathBuf> {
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
fn run_for(cmd: &mut Command, secs: u64) -> Option<(i32, String)> {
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

fn env_set(k: &str) -> bool {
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
        // a rule saved with the server's earlier name allows the server of today (mcp::OLD_SERVER)
        "mcp" => format!("mcp__{}", mcp_alias(target.trim_end_matches("/*")).replace('/', "__")),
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

/// An MCP rule's target with the server's earlier name (`flutterflow_ai`, `flutterflow_ai/add_page`) said with
/// today's (`fullapp`…); any other target as it is.
pub fn mcp_alias(target: &str) -> String {
    match target.strip_prefix(crate::mcp::OLD_SERVER) {
        Some(rest) if rest.is_empty() || rest.starts_with('/') => format!("{}{rest}", crate::mcp::SERVER),
        _ => target.to_string(),
    }
}

/// The project tool behind an agent's tool name, as the original reads it:
/// `^(?:mcp_+)?flutterflow_ai_+([A-Za-z0-9_.-]+)$` (0x3fcf5d0), with this server's name, `fullapp`, or its earlier
/// one. `mcp__fullapp__add_page` → `add_page`.
pub fn flutterflow_tool(name: &str) -> Option<String> {
    let rest = name.trim_start_matches("mcp").trim_start_matches('_');
    let rest = if name.starts_with("mcp_") { rest } else { name };
    let tail = rest.strip_prefix(crate::mcp::SERVER).or_else(|| rest.strip_prefix(crate::mcp::OLD_SERVER))?;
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

fn short(s: &str, n: usize) -> String {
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

fn value_text(value: &serde_json::Value) -> String {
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

// ---------------------------------------------------------------- the project the agent works in

pub fn project_dir(app: &FlowApp) -> PathBuf {
    if app.local.export_dir.is_empty() {
        crate::localrun::project_folder(&app.project, app.path.as_deref())
    } else {
        PathBuf::from(&app.local.export_dir)
    }
}

/// The builder's project as the agent edits it: fullapp/project.json in the code folder. FlutterFlow's agent edits
/// the project through FlutterFlow's own tools ("Chat with a coding agent that edits this FlutterFlow Studio project
/// through the FlutterFlow MCP tools.", 0x3f75360), so what it builds shows up in the editor; here the agent edits
/// the same project as a file, and FullApp loads it back after each turn.
pub const PROJECT_FILE: &str = "fullapp/project.json";

pub fn write_project_file(dir: &Path, p: &crate::model::Project) -> Option<String> {
    let text = crate::model::project_to_json(p);
    let path = dir.join(PROJECT_FILE);
    std::fs::create_dir_all(path.parent()?).ok()?;
    std::fs::write(&path, &text).ok()?;
    // The problems the project has before the agent starts: --check-project tells them apart from new ones.
    std::fs::write(path.with_file_name(KNOWN_ISSUES_FILE), known_issues_text(p)).ok()?;
    record_media_project(&path);
    std::fs::write(dir.join("fullapp/README.md"), PROJECT_README).ok()?;
    // Its pages and components as Dart files (fullapp/dsl/), which the agent edits and applies with --apply-dart.
    crate::dsl::workspace::write_files(dir, p).ok()?;
    Some(crate::localrun::podfile_hash(text.as_bytes()))
}

const PROJECT_README: &str = "# project.json\n\n\
This is the FullApp builder's project: every page, component, widget, app state value, data type and setting the\n\
person sees in the builder. Edit it to build what they ask, then FullApp loads it back into the builder and\n\
regenerates the Flutter code under lib/ from it.\n\n\
- `pages[]`: `id`, `name`, `route` (\"/myPage\"), `root` (the page's widget tree). `initial_page` is the start page id.\n\
- A widget: `{ \"id\": 0, \"kind\": \"Column\", \"name\": \"\", \"props\": { ... }, \"children\": [ ... ] }`. `kind` is a\n\
  widget name as used in the file (Column, Row, Container, Card, Stack, ListView, GridView, Text, Image, Icon, Button,\n\
  IconButton, TextField, Checkbox, Switch, DropDown, ChoiceChips, Calendar, ListTile, Divider, Spacer…). Copy the\n\
  shape of an existing widget of the same kind; props you leave out get their defaults. Each widget in the file lists\n\
  only what differs from a new widget of its kind (and always its `id`, `kind` and `children`).\n\
- Use `\"id\": 0` for new pages and widgets: FullApp gives them unique ids.\n\
- Colours: `{\"Theme\": \"Primary\"}` (a theme colour name from `theme`), `{\"Custom\": [r, g, b, a]}` or `{\"Hex\": \"#FF5722\"}`.\n\
  In the props of a Text (and the kinds get_schema describes), a colour is simply \"Primary\" or \"#FF5722\".\n\
- `custom_code[]`: the custom actions, functions and widgets (`name`, `category`, `source`: Dart). Their code is\n\
  standard Flutter, as the exported app is: `AppState.instance.value`, `context.appColors.primary`,\n\
  `context.appTextStyles.bodyMedium`, `AppLocalizations.of(context)!.name`, `ElevatedButton`, imports from '/core/'.\n\
  Never FlutterFlow's names (FFAppState, FlutterFlowTheme, FFButtonWidget, '/flutter_flow/'): the diagnostics list them.\n\
- Keep what is there: change or add, don't rebuild the project from scratch.\n\
- Check the file with the command in AGENTS.md before you finish.\n";

use crate::storage::fill_missing;

/// A widget tree as the agent reads it: only what differs from a new widget of the same kind, as a project file saves
/// it (crate::storage), with the props of the registry under their names. Reading it back (`fix_node`) gives the
/// same widgets: on travel_app, a widget goes from ≈ 10 KB to a few hundred bytes.
pub fn compact_node(n: &crate::model::Node) -> serde_json::Value {
    compact_node_with(n, &crate::storage::template_value(n.kind), &crate::widgets::template(n.kind), &compact_node)
}

/// `compact_node` for the Dart view (crate::dsl): each widget compared with a new one as Flutter has it
/// (`dsl::dart_template`: a Container without colour and the size of its child…). Read back by `fix_tree` (dart).
pub fn compact_node_dart(n: &crate::model::Node) -> serde_json::Value {
    let fresh = crate::dsl::dart_template(n.kind);
    let template = serde_json::to_value(&fresh).unwrap_or_default();
    compact_node_with(n, &template, &fresh, &compact_node_dart)
}

/// `compact_page_root` for the Dart view: the root as `compact_page_root`, its children as `compact_node_dart`.
pub fn compact_page_root_dart(n: &crate::model::Node) -> serde_json::Value {
    compact_node_with(n, &crate::storage::page_root_template(n.kind), &crate::widgets::template(n.kind), &compact_node_dart)
}

/// A page's root as the agent reads it: compared with a new page's root (`storage::page_root_template`), so that
/// every page doesn't show `height_mode: 'Fill', width_mode: 'Fill'`. Read back by `fix_page_root`. Only the agent's
/// views: project files compare the root with a new widget of its kind.
pub fn compact_page_root(n: &crate::model::Node) -> serde_json::Value {
    compact_node_with(n, &crate::storage::page_root_template(n.kind), &crate::widgets::template(n.kind), &compact_node)
}

/// `compact_node`, the widget itself (not its children) compared with `template`.
/// `fresh` is the new widget its registry props are compared with; `child` writes its children.
fn compact_node_with(n: &crate::model::Node, template: &serde_json::Value, fresh: &crate::model::Node, child: &dyn Fn(&crate::model::Node) -> serde_json::Value) -> serde_json::Value {
    let mut v = serde_json::to_value(n).unwrap_or_default();
    crate::storage::compact_own_with(&mut v, template);
    // A widget in the registry shows its props under their names (fontSize, textAlign…).
    if crate::widgets::spec(n.kind).is_some() {
        let mut props = v.get("props").and_then(|p| p.as_object()).cloned().unwrap_or_default();
        crate::widgets::agent_props_with(n, fresh, &mut props);
        match props.is_empty() {
            true => { v.as_object_mut().map(|o| o.remove("props")); }
            false => v["props"] = serde_json::Value::Object(props),
        }
    }
    // No children left: said so when a new widget of the kind comes with some (StaggeredView's photos), or reading
    // it back gave them again.
    let template_children = crate::storage::template_value(n.kind).get("children").and_then(|c| c.as_array()).is_some_and(|c| !c.is_empty());
    match n.children.is_empty() {
        true if template_children => v["children"] = serde_json::json!([]),
        true => {}
        false => v["children"] = serde_json::Value::Array(n.children.iter().map(child).collect()),
    }
    v
}

/// Complete a widget tree the agent wrote: defaults for missing fields, unique ids for 0, missing or repeated ones. A
/// binding under a key its widget doesn't have (`widgets::binding_problem`) is refused: it would do nothing.
pub(crate) fn fix_node(v: &mut serde_json::Value, seen: &mut std::collections::HashSet<u64>) -> Result<(), String> {
    fix_tree(v, seen, false, false, &KeptBindings::new())
}

/// `fix_node` for a page's root as `compact_page_root` gives it: completed from a new page's root.
pub(crate) fn fix_page_root(v: &mut serde_json::Value, seen: &mut std::collections::HashSet<u64>) -> Result<(), String> {
    fix_tree(v, seen, true, false, &KeptBindings::new())
}

/// The bindings under a key their widget doesn't have that a project already holds, by widget id: an old project
/// keeps them (the project's diagnostics say each one, `binding_issues`); only one the agent adds is refused.
pub(crate) type KeptBindings = std::collections::HashSet<(u64, String)>;

/// A project's bindings under a key their widget doesn't have, as `KeptBindings`.
pub(crate) fn kept_bindings(p: &crate::model::Project) -> KeptBindings {
    let mut kept = KeptBindings::new();
    for (owner, _, n, key, _) in binding_issues(p) {
        kept.insert((if n == 0 { owner } else { n }, key));
    }
    kept
}

/// Each binding of a project under a key its widget (or page) doesn't have: the page or component, its name, the
/// widget (0: the page itself), the key and what is wrong (`widgets::binding_problem`).
pub(crate) fn binding_issues(p: &crate::model::Project) -> Vec<(u64, String, u64, String, String)> {
    let mut out = vec![];
    for pg in &p.pages {
        for key in pg.bindings.keys().filter(|k| *k != PAGE_BINDING) {
            out.push((pg.id, pg.name.clone(), 0, key.clone(), page_binding_problem(key)));
        }
    }
    let roots = p.pages.iter().map(|pg| (pg.id, &pg.name, &pg.root)).chain(p.components.iter().map(|c| (c.id, &c.name, &c.root)));
    for (owner, name, root) in roots {
        root.walk(&mut |n| {
            for key in n.props.bindings.keys() {
                if let Some(problem) = crate::widgets::binding_problem(n.kind, key) {
                    out.push((owner, name.clone(), n.id, key.clone(), problem));
                }
            }
        });
    }
    out
}

/// The one binding a page has: its background colour (`codegen::page`).
pub(crate) const PAGE_BINDING: &str = "background";

/// What is wrong with a page's binding under another key than `PAGE_BINDING`.
pub(crate) fn page_binding_problem(key: &str) -> String {
    format!("bindings: a page has no binding '{key}', it would do nothing; a page binds only '{PAGE_BINDING}' (its background colour), a widget's binding is on the widget")
}

/// `fix_node` or `fix_page_root` (`page_root`), from a new widget as the Dart view has it (`dart`: as Flutter makes
/// it, `compact_node_dart`) or the builder's, keeping the bindings `kept` (an old
/// project's, by widget id) whose key their widget doesn't have.
pub(crate) fn fix_tree(v: &mut serde_json::Value, seen: &mut std::collections::HashSet<u64>, page_root: bool, dart: bool, kept: &KeptBindings) -> Result<(), String> {
    let root = |kind| match page_root {
        true => crate::storage::page_root_template(kind),
        false => widget_template(kind, dart),
    };
    fix_node_with(v, seen, &root, dart, kept)
}

/// A new widget of the kind as the agent's views compare with: as Flutter has it (`dart`) or the builder's.
fn widget_template(kind: crate::model::Kind, dart: bool) -> serde_json::Value {
    match dart {
        true => serde_json::to_value(crate::dsl::dart_template(kind)).unwrap_or_default(),
        false => serde_json::to_value(crate::widgets::template(kind)).unwrap_or_default(),
    }
}

/// `fix_node`, the widget itself (not its children) completed from `template(kind)`.
fn fix_node_with(v: &mut serde_json::Value, seen: &mut std::collections::HashSet<u64>, template: &dyn Fn(crate::model::Kind) -> serde_json::Value, dart: bool, kept: &KeptBindings) -> Result<(), String> {
    let kind_v = v.get("kind").cloned().ok_or("a widget has no \"kind\"")?;
    let kind: crate::model::Kind = serde_json::from_value(kind_v.clone()).map_err(|_| format!("unknown widget kind {kind_v}"))?;
    let given = v.get("id").and_then(|x| x.as_u64()).unwrap_or(0);
    if let Some(bindings) = v.pointer("/props/bindings").and_then(|b| b.as_object()) {
        for key in bindings.keys().filter(|k| given == 0 || !kept.contains(&(given, k.to_string()))) {
            if let Some(problem) = crate::widgets::binding_problem(kind, key) {
                let label = if given == 0 { format!("{kind:?} (new)") } else { format!("{kind:?} #{given}") };
                return Err(format!("{label}: {problem}"));
            }
        }
    }
    let template = template(kind);
    // Props under the registry's names (crate::widgets: fontSize, textAlign…) are set through it once the rest is
    // complete; stored names are read as they are.
    let names = crate::widgets::agent_names(kind);
    let named: serde_json::Map<String, serde_json::Value> = match v.get_mut("props").and_then(|p| p.as_object_mut()) {
        Some(props) => names.iter().filter_map(|n| props.remove(n).map(|value| (n.clone(), value))).collect(),
        None => Default::default(),
    };
    fill_missing(v, &template);
    if !named.is_empty() {
        set_named_props(kind, v, named)?;
    }
    let id = v.get("id").and_then(|x| x.as_u64()).unwrap_or(0);
    if id == 0 || !seen.insert(id) {
        let n = crate::model::new_id();
        seen.insert(n);
        v["id"] = serde_json::json!(n);
    }
    if let Some(children) = v.get_mut("children").and_then(|c| c.as_array_mut()) {
        for c in children {
            fix_node_with(c, seen, &|kind| widget_template(kind, dart), dart, kept)?;
        }
    }
    Ok(())
}

/// Set props given under the registry's names on a widget's JSON, writing back only the fields those props are
/// stored in (anything else, even a misspelt field, stays for the unknown-field check).
fn set_named_props(kind: crate::model::Kind, v: &mut serde_json::Value, mut named: serde_json::Map<String, serde_json::Value>) -> Result<(), String> {
    let mut props: crate::model::WidgetProps = serde_json::from_value(v["props"].clone()).map_err(|e| format!("{kind:?}: {e}"))?;
    crate::widgets::set_agent_props(kind, &mut props, &mut named).map_err(|e| format!("{kind:?}: {e}"))?;
    let stored = serde_json::to_value(&props).map_err(|e| e.to_string())?;
    for field in crate::widgets::spec(kind).map(|s| s.props).unwrap_or_default().iter().flat_map(|p| p.fields) {
        // Numbered spec entries ("spec.color@*": a Chart's series 2, 3…): those stored replace the widget's.
        if field.starts_with("spec.") && field.ends_with("@*") {
            let numbered = |k: &str| crate::widgets::field_covers(field, &format!("spec.{k}"));
            if let Some(o) = v["props"].get_mut("spec").and_then(|s| s.as_object_mut()) {
                o.retain(|k, _| !numbered(k));
            }
            for (k, value) in stored.get("spec").and_then(|s| s.as_object()).into_iter().flatten().filter(|(k, _)| numbered(k)) {
                v["props"]["spec"][k] = value.clone();
            }
            continue;
        }
        // A spec entry's key may hold dots itself (a RadioButton's "selected.size").
        let path: Vec<&str> = match field.strip_prefix("spec.") { Some(key) => vec!["spec", key], None => field.split('.').collect() };
        let value = path.iter().try_fold(&stored, |at, k| at.get(k)).cloned();
        let (last, parents) = path.split_last().expect("a field has a name");
        match value {
            Some(value) => {
                let mut at = &mut v["props"];
                for k in parents {
                    at = &mut at[*k];
                }
                at[*last] = value;
            }
            // An entry of a map (spec "radii") the props left unset is taken out, not written as null.
            None => {
                if let Some(o) = parents.iter().try_fold(&mut v["props"], |at, k| at.get_mut(*k)).and_then(|at| at.as_object_mut()) {
                    o.remove(*last);
                }
            }
        }
    }
    Ok(())
}

/// Read the project the agent edited, completing what it left out; the person's own settings stay as they were.
pub fn load_agent_project(text: &str, current: &crate::model::Project) -> Result<crate::model::Project, String> {
    load_agent_project_checked(text, current).map(|(p, _)| p)
}

pub const KNOWN_ISSUES_FILE: &str = "known-issues.txt";

/// Beside the agent's project.json: the builder's own project file, which its media are found from
/// (`media::local_path`: `medica.media/x.jpg` is beside it). The agent's checks run in other processes
/// (`--check-dart`, `--check-project`, the MCP server), which otherwise look for them from the agent's folder and
/// call every image of such a project missing.
const MEDIA_PROJECT_FILE: &str = ".project-file";

fn record_media_project(agent_file: &Path) {
    let file = agent_file.with_file_name(MEDIA_PROJECT_FILE);
    match crate::media::project_file().and_then(|f| std::fs::canonicalize(f).ok()) {
        Some(project) => { let _ = std::fs::write(file, project.display().to_string()); }
        None => { let _ = std::fs::remove_file(file); }
    }
}

/// The media of the agent's project (`known_issues` is beside its project.json) are those of the builder's project.
fn use_media_project(known_issues: &Path) {
    if let Ok(recorded) = std::fs::read_to_string(known_issues.with_file_name(MEDIA_PROJECT_FILE)) {
        let project = PathBuf::from(recorded.trim());
        if project.exists() {
            crate::media::set_project_file(Some(&project));
        }
    }
}

/// The custom code's errors from before the turn are the person's: Dart's analyzer checks it first (not again when
/// nothing changed since the last check) and they join known-issues.txt, so the turn's check tells them apart from the
/// agent's. (Also `--prepare-agent`, for the T7 bench: without it, tasks' typo blocked every apply of the agent.)
pub fn note_custom_code_errors(dir: &Path, base_project: &crate::model::Project) {
    if crate::code_check::has_dart_code(base_project) {
        let file = dir.join(PROJECT_FILE);
        if crate::code_check::check_for_agent(base_project, &file).is_none() && !crate::code_check::known_errors(base_project).is_empty() {
            let _ = std::fs::write(file.with_file_name(KNOWN_ISSUES_FILE), known_issues_text(base_project));
        }
    }
}

/// A warning's line in known-issues.txt (after the errors).
const KNOWN_WARNING: &str = "(warning) ";

/// known-issues.txt: the project's errors before the agent starts, then its warnings (each after `KNOWN_WARNING`),
/// which the check says apart from the agent's own.
fn known_issues_text(p: &crate::model::Project) -> String {
    let (errors, warnings) = check_problems(p);
    errors.into_iter().chain(warnings.into_iter().map(|w| format!("{KNOWN_WARNING}{w}"))).collect::<Vec<_>>().join("\n")
}

/// Errors and warnings of a project (crate::diagnostics), each said with where it is.
fn check_problems(p: &crate::model::Project) -> (Vec<String>, Vec<String>) {
    let (mut errors, mut warnings) = (vec![], vec![]);
    for d in crate::diagnostics::of_project(p) {
        match d.severity {
            crate::diagnostics::Severity::Error => errors.push(crate::diagnostics::describe(p, &d)),
            crate::diagnostics::Severity::Warning => warnings.push(crate::diagnostics::describe(p, &d)),
            crate::diagnostics::Severity::Suggestion => {}
        }
    }
    (errors, warnings)
}

/// What `--check-project` prints for the agent, and whether the project can be used: "OK: …" or every problem to
/// fix. Problems listed in known-issues.txt next to the file were there before the agent started: they are shown
/// apart and don't fail the check.
pub fn check_report(file: &Path) -> (bool, String) {
    // A file that can't be read was read as "" and said "project.json isn't valid JSON".
    let text = match std::fs::read_to_string(file) {
        Ok(text) => text,
        Err(e) => return (false, format!("ERROR: can't read {}: {e}", file.display())),
    };
    // The file's own settings stay (data sources, SQLite queries…): problems depend on them.
    let base = crate::model::project_from_json(&text).unwrap_or_else(|_| crate::model::Project::blank("Check"));
    let (p, unknown) = match load_agent_project_checked(&text, &base) {
        Ok(loaded) => loaded,
        Err(e) => return (false, format!("ERROR: {e}")),
    };
    // The custom code checked by Dart's analyzer (crate::code_check): its errors join the diagnostics. Not run again
    // when the custom code and what it uses didn't change since the last check.
    let note = crate::code_check::check_for_agent(&p, file);
    let (ok, mut report) = project_report(&p, unknown, &file.with_file_name(KNOWN_ISSUES_FILE));
    if let Some(note) = note {
        report.push_str(&format!("\n{note}"));
    }
    (ok, report)
}

/// The report of `check_report` for a project read (`unknown`: the fields it had that don't exist), the problems
/// listed in `known_issues` set apart (also what `--check-dart` says of the project the Dart files make).
pub fn project_report(p: &crate::model::Project, unknown: Vec<String>, known_issues: &Path) -> (bool, String) {
    let known: std::collections::HashSet<String> = std::fs::read_to_string(known_issues).unwrap_or_default().lines().map(str::to_string).collect();
    use_media_project(known_issues);
    let (errors, warnings) = check_problems(p);
    let (before, errors): (Vec<String>, Vec<String>) = errors.into_iter().partition(|e| known.contains(e));
    // The warnings already there aren't listed again: only their number (the agent read them in known-issues.txt).
    let (warned_before, warnings): (Vec<String>, Vec<String>) = warnings.into_iter().partition(|w| known.contains(&format!("{KNOWN_WARNING}{w}")));
    // A binding under a key its widget doesn't have is a warning of an old project (it opens and previews); one the
    // agent added is refused, as the readers refuse it.
    let dead: std::collections::HashSet<String> = binding_issues(p).into_iter().map(|(owner, _, node, _, message)| {
        crate::diagnostics::describe(p, &crate::diagnostics::Diagnostic { severity: crate::diagnostics::Severity::Warning, message, at: Some((owner, node)), blocks_export: false, file: None })
    }).collect();
    let (added, warnings): (Vec<String>, Vec<String>) = warnings.into_iter().partition(|w| dead.contains(w));
    let errors: Vec<String> = unknown.into_iter().chain(added).chain(errors).collect();
    let widgets: usize = p.pages.iter().map(|pg| { let mut n = 0; pg.root.walk(&mut |_| n += 1); n }).sum();
    let mut out = if errors.is_empty() {
        format!("OK: {} pages, {} widgets, {} generated files", p.pages.len(), widgets, crate::codegen::all_files(p).len())
    } else {
        format!("ERROR: {} problem{} to fix:\n{}", errors.len(), if errors.len() == 1 { "" } else { "s" }, errors.iter().map(|e| format!("- {e}")).collect::<Vec<_>>().join("\n"))
    };
    if !warnings.is_empty() {
        out.push_str(&format!("\nWarnings (not blocking):\n{}", warnings.iter().map(|w| format!("- {w}")).collect::<Vec<_>>().join("\n")));
    }
    if !warned_before.is_empty() {
        let n = warned_before.len();
        out.push_str(&format!("\n{n} warning{} already there before this change, not listed (fullapp/known-issues.txt)", if n == 1 { "" } else { "s" }));
    }
    if !before.is_empty() {
        out.push_str(&format!("\nAlready there before this change (leave them unless the person asks):\n{}", before.iter().map(|b| format!("- {b}")).collect::<Vec<_>>().join("\n")));
    }
    (errors.is_empty(), out)
}

/// Complete a page the agent wrote (not its widget tree: `fix_node`): what it left out from a new page, a unique id
/// for 0, a missing or repeated one (`page_ids` holds those already taken), a route from its name when it has none.
pub(crate) fn complete_page(item: &mut serde_json::Value, name: &str, page_ids: &mut std::collections::HashSet<u64>) {
    let mut template = serde_json::to_value(crate::model::Page::new(name)).unwrap_or_default();
    // The root is never completed from a new page's Column: a saved root (it has its id) leaves out what a new widget
    // of its kind has (crate::storage), fix_node completes it from that template; a new root (id 0 or none) is a new
    // page's root of its own kind (fix_page_root), as the Dart reader reads it. Only a page without a root gets the
    // new page's.
    if item.get("root").is_some_and(|r| r.is_object()) {
        template.as_object_mut().map(|o| o.remove("root"));
    }
    fill_missing(item, &template);
    let id = item.get("id").and_then(|x| x.as_u64()).unwrap_or(0);
    if id == 0 || !page_ids.insert(id) {
        let n = crate::model::new_id();
        page_ids.insert(n);
        item["id"] = serde_json::json!(n);
    }
    if item.get("route").and_then(|x| x.as_str()).unwrap_or("").is_empty() {
        let mut r = name.replace(' ', "");
        if let Some(f) = r.get(..1) {
            r = f.to_lowercase() + &r[1..];
        }
        item["route"] = serde_json::json!(format!("/{r}"));
    }
}

/// `load_agent_project`, also saying which fields the agent wrote that don't exist (they were dropped).
pub fn load_agent_project_checked(text: &str, current: &crate::model::Project) -> Result<(crate::model::Project, Vec<String>), String> {
    let mut v: serde_json::Value = serde_json::from_str(text).map_err(|e| format!("project.json isn't valid JSON: {e}"))?;
    crate::widgets::normalize_hex_colors(&mut v);
    // Widgets are saved compact (crate::storage): fix_node completes them from the same templates.
    crate::model::upgrade_keeping_trees(&mut v)?;
    let cur = serde_json::to_value(current).map_err(|e| e.to_string())?;
    fill_missing(&mut v, &cur);
    let mut seen = std::collections::HashSet::new();
    let mut page_ids = std::collections::HashSet::new();
    // The bindings the project already had under a key their widget doesn't have stay (its diagnostics say them);
    // one the agent adds is refused.
    let kept = kept_bindings(current);
    for list in ["pages", "components"] {
        if let Some(items) = v.get_mut(list).and_then(|x| x.as_array_mut()) {
            for item in items.iter_mut() {
                let name = item.get("name").and_then(|x| x.as_str()).unwrap_or("Page").to_string();
                // A page's new root (id 0 or none) is completed as a new page's root of its kind.
                let new_root = list == "pages" && item.pointer("/root/id").and_then(|id| id.as_u64()).unwrap_or(0) == 0;
                if list == "pages" {
                    complete_page(item, &name, &mut page_ids);
                } else if item.get("id").and_then(|x| x.as_u64()).unwrap_or(0) == 0 {
                    item["id"] = serde_json::json!(crate::model::new_id());
                }
                let id = item.get("id").and_then(|x| x.as_u64()).unwrap_or(0);
                let page_bindings = item.get("bindings").and_then(|b| b.as_object()).filter(|_| list == "pages");
                if let Some(key) = page_bindings.into_iter().flat_map(|b| b.keys()).find(|k| *k != PAGE_BINDING && !kept.contains(&(id, k.to_string()))) {
                    return Err(format!("{name}: {}", page_binding_problem(key)));
                }
                let root = item.get_mut("root").ok_or_else(|| format!("{name} has no \"root\" widget"))?;
                fix_tree(root, &mut seen, new_root, false, &kept).map_err(|e| format!("{name}: {e}"))?;
            }
        }
    }
    let (mut p, unknown) = crate::model::project_from_full_value_listing_unknown(v).map_err(|e| format!("project.json doesn't match the builder's format: {e}"))?;
    if p.pages.is_empty() {
        return Err("project.json has no pages left".into());
    }
    if !p.pages.iter().any(|pg| pg.id == p.initial_page) {
        p.initial_page = if p.pages.iter().any(|pg| pg.id == current.initial_page) { current.initial_page } else { p.pages[0].id };
    }
    p.settings = current.settings.clone();
    p.package_name = current.package_name.clone();
    let unknown = unknown.iter().map(|path| unknown_field_message(&p, path)).collect();
    Ok((p, unknown))
}

/// A dropped field, said where it was and with the field it was probably meant to be:
/// `pages.0.root.children.2.props.fontsize` → `HomePage › Text #12: "fontsize" doesn't exist and was ignored; did
/// you mean "font_size"?`.
fn unknown_field_message(p: &crate::model::Project, path: &str) -> String {
    let parts: Vec<&str> = path.split('.').collect();
    let field = parts.last().copied().unwrap_or(path);
    let root = match (parts.first().copied(), parts.get(1).and_then(|i| i.parse::<usize>().ok())) {
        (Some("pages"), Some(i)) => p.pages.get(i).map(|pg| (pg.name.as_str(), &pg.root)),
        (Some("components"), Some(i)) => p.components.get(i).map(|c| (c.name.as_str(), &c.root)),
        _ => None,
    };
    let Some((owner, mut node)) = root.filter(|_| parts.get(2) == Some(&"root")) else {
        return format!("\"{path}\" doesn't exist in the project format and was ignored.");
    };
    // Follow root.children.<i>.children.<j>… down to the widget the field belongs to.
    let mut rest = &parts[3..];
    while let ["children", i, tail @ ..] = rest {
        match i.parse::<usize>().ok().and_then(|i| node.children.get(i)) {
            Some(child) => { node = child; rest = tail; }
            None => break,
        }
    }
    let known: Vec<String> = match rest.first() {
        Some(&"props") => serde_json::to_value(&node.props).ok().and_then(|v| v.as_object().map(|o| o.keys().cloned().collect())).unwrap_or_default(),
        _ => serde_json::to_value(node).ok().and_then(|v| v.as_object().map(|o| o.keys().cloned().collect())).unwrap_or_default(),
    };
    let suggestion = closest(field, &known).map(|k| format!("; did you mean \"{k}\"?")).unwrap_or_else(|| ".".into());
    format!("{owner} › {:?} #{}: \"{field}\" doesn't exist and was ignored{suggestion}", node.kind, node.id)
}

/// The known name nearest to `name`, when it is close enough to be a typo.
pub(crate) fn closest<'a>(name: &str, known: &'a [String]) -> Option<&'a String> {
    fn plain(s: &str) -> String { s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect() }
    fn distance(a: &str, b: &str) -> usize {
        let b: Vec<char> = b.chars().collect();
        let mut row: Vec<usize> = (0..=b.len()).collect();
        for (i, ca) in a.chars().enumerate() {
            let mut prev = row[0];
            row[0] = i + 1;
            for j in 0..b.len() {
                let cur = row[j + 1];
                row[j + 1] = (prev + usize::from(ca != b[j])).min(row[j] + 1).min(cur + 1);
                prev = cur;
            }
        }
        row[b.len()]
    }
    let name = plain(name);
    known.iter().map(|k| (distance(&name, &plain(k)), k)).filter(|(d, _)| *d <= 2.max(name.len() / 4)).min_by_key(|(d, _)| *d).map(|(_, k)| k)
}

/// What changed between two projects, in a line.
pub fn project_diff(a: &crate::model::Project, b: &crate::model::Project) -> String {
    let added: Vec<&str> = b.pages.iter().filter(|p| !a.pages.iter().any(|q| q.id == p.id)).map(|p| p.name.as_str()).collect();
    let removed: Vec<&str> = a.pages.iter().filter(|p| !b.pages.iter().any(|q| q.id == p.id)).map(|p| p.name.as_str()).collect();
    let changed: Vec<&str> = b.pages.iter().filter(|p| a.pages.iter().any(|q| q.id == p.id && q != *p)).map(|p| p.name.as_str()).collect();
    let mut parts = vec![];
    if !added.is_empty() {
        parts.push(format!("added {}", added.join(", ")));
    }
    if !changed.is_empty() {
        parts.push(format!("changed {}", changed.join(", ")));
    }
    if !removed.is_empty() {
        parts.push(format!("removed {}", removed.join(", ")));
    }
    if a.app_state != b.app_state {
        parts.push("app state".into());
    }
    if a.components != b.components {
        parts.push("components".into());
    }
    if a.data_types != b.data_types {
        parts.push("data types".into());
    }
    // The project's own settings, each by name (`show_nav_bar: false → true`), not only "settings".
    let (va, vb) = (serde_json::to_value(a).unwrap_or_default(), serde_json::to_value(b).unwrap_or_default());
    let empty = serde_json::Map::new();
    let (oa, ob) = (va.as_object().unwrap_or(&empty), vb.as_object().unwrap_or(&empty));
    let mut keys: Vec<&String> = oa.keys().chain(ob.keys()).filter(|k| !["pages", "components", "app_state", "data_types"].contains(&k.as_str())).collect();
    keys.sort();
    keys.dedup();
    for k in keys {
        let (x, y) = (oa.get(k), ob.get(k));
        if x == y {
            continue;
        }
        let scalar = |v: Option<&serde_json::Value>| v.filter(|v| !v.is_object() && !v.is_array()).map(|v| v.as_str().map(str::to_string).unwrap_or_else(|| v.to_string()));
        match (scalar(x), scalar(y)) {
            (Some(x), Some(y)) if x.chars().count() + y.chars().count() < 60 => parts.push(format!("{k}: {x} → {y}")),
            _ => parts.push(k.clone()),
        }
    }
    if parts.is_empty() { "settings".into() } else { parts.join("; ") }
}

/// Instructions for the agents, written next to the code once: AGENTS.md for every agent and, for Claude Code,
/// CLAUDE.md plus a check after each edit ("Made for Claude Code; other agents get the same files and AGENTS.md,
/// without the automatic check after each edit.", 0x3dd9650).
pub fn write_agent_files(dir: &Path, names: &crate::codegen::Names, project_name: &str) -> Vec<String> {
    write_agent_files_for(dir, names, project_name, None)
}

/// The instructions as written before pages and components were Dart files: a file still holding them (with the
/// person's own lines after them, maybe) is ours to update. They name the product as it was then (FlowCraft
/// Studio): the text is only compared with an earlier file, never written.
fn agents_before_dart(project_name: &str, exe: &str, sdk: &str, described: &str) -> String {
    format!(
        "# {project_name}\n\nThis Flutter app is built in FlowCraft Studio, a visual builder like FlutterFlow. The person works on it in\n\
the builder, so build what they ask *in the builder's project*:\n\n\
- **Use the `flutterflow_ai` MCP tools**: get_project, get_page, add_page, insert_widget, replace_widget,\n\
  set_props, delete_widget, move_widget, delete_page, update_app_state, create_data_type, get_diagnostics,\n\
  get_widget_code, get_schema. Start with get_project. get_schema tells a kind's props (named as in\n\
  Flutter: fontSize, textAlign, mainAxisAlignment…) for {described}; use those names. Your pages then appear in the builder like pages\n\
  the person made, and\n\
  lib/ is regenerated from them. get_page lists only what differs from a new widget; to change a few props use\n\
  set_props rather than replace_widget. A prop that doesn't exist is refused.\n\
- The person may keep editing while you work: their changes and yours are merged. If you both changed the same\n\
  value, theirs is kept and yours is saved in Versions.\n\
- Without those tools, edit `flowcraft/project.json` (the same project as a file; see flowcraft/README.md).\n\
- Add to the existing project; never replace or remove what's there unless asked.\n\
- Check it before you finish: `\"{exe}\" --check-project flowcraft/project.json` (or get_diagnostics). It prints OK or each\n\
  problem with its page and widget; fix yours, and leave those listed as already there unless asked.\n\
- Don't write screens in Dart and don't edit generated files (lib/main.dart, lib/pages/, lib/app_state.dart,\n\
  lib/flutter_flow/, pubspec.yaml): they're rewritten from project.json. Only logic the builder can't express goes in\n\
  new files under lib/custom_code/; say so to the person.\n\n{sdk}\
- The code is refreshed from the builder before each message, so it matches what the person sees there.\n\
- Run commands directly in this folder (it is already the working directory): no `cd`, no absolute paths.\n\
- Apply a first useful change to the builder early, then refine it; changes appear live while you work.\n\
- For builder-only edits, use the project check above. Flutter dependency installation, analysis and builds are\n  unnecessary. If you change custom Dart code or dependencies, run `flutter pub get` and `flutter analyze` once\n  at the end and fix errors. Editing files and running these finite checks in this folder is allowed.\n\
- FlowCraft writes the files under lib/ and pubspec.yaml when the project is exported again. A generated file changed\n  since it last wrote it (it remembers what it wrote in .flowcraft/generated.json) is kept but reported as an\n  error and no longer follows the builder: never edit generated files, put custom code in lib/custom_code/.\n\
- Never start `flutter run`, a server, a watcher or another persistent command in an AI turn. The person uses\n  Preview or Local Run in FlowCraft when ready. Finish after applying and checking the project.\n"
    )
}

/// The lines around FullApp's part of AGENTS.md / CLAUDE.md / GEMINI.md.
const AGENTS_START: &str = "<!-- FullApp writes this part before each message; add your own notes after its end line -->";
const AGENTS_END: &str = "<!-- end of FullApp's part -->";
/// The same lines as written under the product's earlier name: a file of an earlier version has its part found again.
const OLD_AGENTS_LINES: (&str, &str) = ("<!-- FlowCraft writes this part before each message; add your own notes after its end line -->", "<!-- end of FlowCraft's part -->");

/// `old` with FullApp's part replaced by `block`, when it has one (or the part of the earlier name).
fn replace_block(old: &str, block: &str) -> Option<String> {
    [(AGENTS_START, AGENTS_END), OLD_AGENTS_LINES].into_iter().find_map(|(first, last)| {
        let start = old.find(first)?;
        let end = old[start..].find(last)? + start + last.len();
        let end = if old[end..].starts_with('\n') { end + 1 } else { end };
        Some(format!("{}{block}{}", &old[..start], &old[end..]))
    })
}

/// `flutter`: the SDK Local Run uses (root, version), named in the instructions so the agent never looks for another.
pub fn write_agent_files_for(dir: &Path, names: &crate::codegen::Names, project_name: &str, flutter: Option<(&Path, &str)>) -> Vec<String> {
    let mut written = vec![];
    let sdk = match flutter {
        Some((root, v)) => format!("- Use Flutter {v}, the SDK FullApp's Local Run uses: {}/bin/flutter. It is first on PATH here, so plain\n  `flutter` and `dart` are that one. Don't look for or use another Flutter.\n", root.display()),
        None => String::new(),
    };
    let exe = std::env::current_exe().map(|p| p.display().to_string()).unwrap_or_else(|_| "fullapp".into());
    let described = crate::widgets::described_kinds();
    let deprecated = crate::mcp::DEPRECATED.join(", ");
    let agents = format!(
        "# {project_name}\n\nThis Flutter app is built in FullApp, a visual builder like FlutterFlow. The person works on it in\n\
the builder, so build what they ask *in the builder's project*:\n\n\
- **Pages and components are Dart files** in `fullapp/dsl/`: `pages/<page>.dart` and `components/<component>.dart`.\n\
  Write them as ordinary Flutter: `final loginPage = Page(name: 'LoginPage', route: '/login', root: Scaffold(appBar:\n\
  AppBar(title: Text('Log in')), body: Column(children: [TextField(…), FilledButton(onPressed: () =>\n\
  context.pushNamed('HomePage'), child: Text('Go'))])));`. FullApp reads the tree back into the builder;\n\
  fullapp/dsl/README.md says the few differences from Flutter (read it once). The builder's widgets also have\n\
  props of their own: get_schema <Kind> lists them for {described}.\n\
  Keep the `id` of every widget you keep; a new widget has none. A new page is a new file in pages/.\n\
- **Check, then apply** what you edited: `\"{exe}\" --check-dart fullapp/dsl` reads every file and prints each\n\
  problem with its file:line:column, widget and fix, then the project's diagnostics; it writes nothing.\n\
  `\"{exe}\" --apply-dart fullapp/dsl` does the same checks and, when nothing is wrong, puts the pages into the\n\
  builder (one file works too). Nothing is applied while a problem remains: a mistake in a file, or an error the\n\
  change leaves in the project (those listed as already there don't count). The files applied are rewritten with\n\
  the ids FullApp gave new widgets.\n\
- With the `fullapp` MCP tools it is the same: get_page_dart gives a page or component as Dart,\n\
  apply_page_dart replaces it with your edited text in one step, after the same checks as --apply-dart (or refuses\n\
  it and changes nothing, saying every problem); check_page_dart checks a text the same way and writes nothing.\n\
  On a big page, read and send only what you change: get_page_dart with outline: true lists the widgets and their\n\
  ids, with widget: <id> it gives that widget and its children, and apply_page_dart with the same widget puts it back.\n\
- **Test before you apply, never in the project**: to try a form you aren't sure of, check a scratch file\n\
  (`\"{exe}\" --check-dart scratch/try.dart` takes a file anywhere, checked against this project) or use\n\
  check_page_dart. Never add test or probe pages to the person's project.\n\
- **Actions** are callbacks of ordinary calls (`onPressed: () => context.pushNamed('Details')`, a SnackBar,\n\
  `context.read<AppState>().count++`, `http.get(…)`, `actions.myAction()`…: the list is in dsl/README.md). Only the\n\
  builder's other actions, conditions, lists built from data, animations, page params/state and component\n\
  parameters need fullapp/dsl/FORMATS.md; read just the part you need (MCP: get_formats with its topic). An\n\
  action reads a widget's value (a TextField's text, a Switch's state…) as `{{{{widget:<its name>}}}}`.\n\
- App state, data types, the theme and the settings are not Dart: use the MCP tools (get_project, update_app_state,\n\
  create_data_type) or edit `{PROJECT_FILE}` (see fullapp/README.md). The JSON tools for pages ({deprecated})\n\
  are deprecated: use the Dart.\n\
- Deleting a file doesn't delete its page: use delete_page. The files are written again from the builder before each\n\
  message: apply your edits before you finish.\n\
- The person may keep editing while you work: their changes and yours are merged. If you both changed the same\n\
  value, theirs is kept and yours is saved in Versions.\n\
- Add to the existing project; never replace or remove what's there unless asked.\n\
- Check it before you finish: `\"{exe}\" --check-project {PROJECT_FILE}` (or get_diagnostics). It prints OK or each\n\
  problem with its page and widget; fix yours, and leave those listed as already there unless asked.\n\
- Don't write screens as Flutter code under lib/ and don't edit generated files (lib/main.dart, lib/pages/,\n\
  lib/app_state.dart, lib/{support_dir}/, pubspec.yaml): they're rewritten from the builder's project. Only logic the\n\
  builder can't express goes in new files under lib/custom_code/; say so to the person.\n\n{sdk}\
- The code is refreshed from the builder before each message, so it matches what the person sees there.\n\
- Run commands directly in this folder (it is already the working directory): no `cd`, no absolute paths.\n\
- Apply a first useful change to the builder early, then refine it; changes appear live while you work.\n\
- For builder-only edits, use the checks above. Flutter dependency installation, analysis and builds are\n  unnecessary. If you change custom Dart code or dependencies, run `flutter pub get` and `flutter analyze` once\n  at the end and fix errors. Editing files and running these finite checks in this folder is allowed.\n\
- FullApp writes the files under lib/ and pubspec.yaml when the project is exported again. A generated file changed\n  since it last wrote it (it remembers what it wrote in .fullapp/generated.json) is kept but reported as an\n  error and no longer follows the builder: never edit generated files, put custom code in lib/custom_code/.\n\
- Never start `flutter run`, a server, a watcher or another persistent command in an AI turn. The person uses\n  Preview or Local Run in FullApp when ready. Finish after applying and checking the project.\n",
        support_dir = names.support_dir,
    );
    // FullApp's part of the file, between two lines it finds again: rewritten before each message, the person's
    // own lines around it kept.
    let block = format!("{AGENTS_START}\n{agents}{AGENTS_END}\n");
    let previous = agents_before_dart(project_name, &exe, &sdk, &described);
    let files = [
        ("AGENTS.md", block.clone()),
        ("CLAUDE.md", format!("{block}\nSee also AGENTS.md.\n")),
        // the original writes GEMINI.md too (0x3fe0000): Gemini CLI reads that file, not AGENTS.md
        ("GEMINI.md", format!("{block}\nSee also AGENTS.md.\n")),
        (".claude/settings.json", claude_settings()),
        // Gemini CLI reads MCP servers from the project's .gemini/settings.json; `trust` skips its confirmations
        (".gemini/settings.json", serde_json::to_string_pretty(&serde_json::json!({ "mcpServers": { crate::mcp::SERVER: {
            "command": std::env::current_exe().map(|p| p.display().to_string()).unwrap_or_default(),
            "args": ["--mcp-server", dir.display().to_string()], "trust": true } } })).unwrap_or_default() + "\n"),
    ];
    for (name, text) in files {
        let p = dir.join(name);
        // earlier versions ran `flutter analyze` after every single edit (slow) and told the agent to: update them
        let old = std::fs::read_to_string(&p).unwrap_or_default();
        let stale = old.contains("flutter analyze --no-pub lib 2>&1 | tail -n 20") || old.contains("then `flutter analyze` after every change");
        // our own files (not edited by the person) follow the current instructions and SDK
        // (the earlier versions' texts say the product's earlier name; an agent's settings file names our MCP server)
        let ours = old.contains("This Flutter app was generated by FlowCraft Studio") || old.contains("\"Bash(flutter:*)\"") || old.contains("\"--mcp-server\"");
        // Migrate only the obsolete paragraphs in our earlier instruction files,
        // retaining any project-specific instructions the person added.
        let legacy = old.contains("This Flutter app is built in FlowCraft Studio") && old.contains("- Run the app with `flutter run`.");
        let text = if legacy {
            old.replace("- Run `flutter pub get` once. When you have finished your changes, run `flutter analyze` once and fix what it\n  reports. Don't ask for permission: editing files and running flutter/dart commands in this folder is allowed.",
                "- For builder-only edits, validate with --check-project above; skip Flutter installs and builds. Only run flutter pub get and flutter analyze once if custom Dart code or dependencies changed. Apply a first useful builder change early, then refine it.")
                .replace("- Run the app with `flutter run`.", "- Never start flutter run, a server, a watcher or another persistent command in an AI turn. Use Preview or Local Run in FullApp after generation. Finish after applying and checking the project.")
        } else if let Some(updated) = replace_block(&old, &block) {
            updated
        } else if let Some(rest) = old.strip_prefix(&previous) {
            format!("{block}{rest}")
        } else { text };
        let current = old.contains(AGENTS_START) || old.contains(OLD_AGENTS_LINES.0) || old.starts_with(&previous);
        if !p.exists() || stale || legacy || ((ours || current) && old != text) {
            if let Some(parent) = p.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if std::fs::write(&p, text).is_ok() {
                written.push(name.to_string());
            }
        }
    }
    written
}

/// The Flutter SDK the agent uses: the one Local Run uses (`LocalRun::chosen_sdk`: the person's choice), else the
/// one found on this computer, as (root, version).
pub fn agent_flutter(app: &FlowApp) -> Option<(PathBuf, String)> {
    if let Some(s) = app.local.chosen_sdk() {
        return Some((s.path, s.version));
    }
    detected_flutter()
}

/// The Flutter SDK found on this computer, the version Local Run needs first (when the person chose none:
/// `LocalRun::chosen_sdk`).
pub fn detected_flutter() -> Option<(PathBuf, String)> {
    let sdks = crate::localrun::detect_sdks("");
    let pick = sdks.iter().find(|s| s.version == crate::localrun::REQUIRED_FLUTTER).or_else(|| sdks.first())?;
    Some((pick.path.clone(), pick.version.clone()))
}

/// Claude Code's project settings: the same allow list as DEV_TOOLS, so an interactive `claude` in the folder
/// doesn't ask either.
fn claude_settings() -> String {
    let allow: Vec<serde_json::Value> = DEV_TOOLS.iter().map(|t| serde_json::Value::String(t.to_string())).collect();
    serde_json::to_string_pretty(&serde_json::json!({ "permissions": { "allow": allow } })).unwrap_or_default() + "\n"
}

/// Hash of every file under lib/ and pubspec.yaml, to tell what the agent changed.
fn snapshot(dir: &Path) -> std::collections::BTreeMap<String, String> {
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
fn publish_project(dir: &Path, base: &crate::model::Project, observed: &mut String,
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
        "Apply requested changes directly to the editable builder project: edit the page and component Dart files of fullapp/dsl/ and apply them with --apply-dart (see AGENTS.md), or use the flutterflow_ai tools or fullapp/project.json. Publish a first useful page/widget change early, then refine it; changes appear live in the builder. Keep UI in the builder project. Validate with --check-dart and --check-project from AGENTS.md. For builder-only edits, skip Flutter dependency installs, analysis and builds. Preview and Local Run are available to the person after generation; finish this turn after applying and checking the changes. Never start flutter run, a server, a watcher or another persistent command during this turn."
    };
    let skill_context = crate::skills::agent_context(project)?;
    let note = export_note.map(|n| format!("{n}\n")).unwrap_or_default();
    Ok(format!("{contract}\n{note}{skill_context}\nUser request\n\n{prompt}"))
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
    crate::brand::migrate_folder(dir);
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

fn send_turn(app: &mut FlowApp, ctx: &egui::Context, once: &[String], require_changes: bool) {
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
fn test(app: &mut FlowApp, i: usize, ctx: &egui::Context) {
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
fn in_terminal(dir: &Path, command: &str) {
    let _ = std::fs::create_dir_all(dir);
    let script = format!("cd {} && {}", shell_quote(&dir.display().to_string()), command);
    let osa = format!("tell application \"Terminal\"\nactivate\ndo script \"{}\"\nend tell", script.replace('\\', "\\\\").replace('"', "\\\""));
    let _ = Command::new("/usr/bin/osascript").arg("-e").arg(osa).spawn();
}

fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

// ---------------------------------------------------------------- the page

pub fn agents_panel(app: &mut FlowApp, ui: &mut Ui) {
    agents_panel_for(app, ui, true);
}

pub fn home_agents_panel(app: &mut FlowApp, ui: &mut Ui) {
    agents_panel_for(app, ui, false);
}

fn agents_panel_for(app: &mut FlowApp, ui: &mut Ui, project_context: bool) {
    let ctx = ui.ctx().clone();
    if !app.ai.checked {
        check_all(&mut app.ai, &ctx);
    }
    ui.label(RichText::new("Set up your AI agent").strong().size(15.0));
    ui.label(RichText::new("Build and edit this project by chatting with a coding agent, powered by your own Claude, Codex, Gemini or Antigravity. It signs in with your own account and runs on your existing plan and limits.").color(MUTED).size(12.0));
    ui.horizontal(|ui| {
        let checking = *app.ai.checking.lock().unwrap();
        if ui.add_enabled(!checking, egui::Button::new("⟳ Check again")).clicked() {
            check_all(&mut app.ai, &ctx);
        }
        if checking {
            ui.spinner();
        }
    });
    ui.add_space(6.0);
    let statuses = app.ai.status.lock().unwrap().clone();
    let dir = project_dir(app);
    let mut do_test = None;
    for (i, a) in AGENTS.iter().enumerate() {
        let s = &statuses[i];
        let on = app.ai.sel == i;
        let r = egui::Frame::new()
            .fill(if on { Color32::from_rgb(0x22, 0x20, 0x3A) } else { PANEL2 })
            .stroke(Stroke::new(1.0, if on { ACCENT_HI } else { BORDER }))
            .corner_radius(8)
            .inner_margin(egui::Margin::same(10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new(a.name()).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (t, c) = match (&s.path, s.signed_in) {
                            (None, _) if !s.looked => ("Checking…", MUTED),
                            (None, _) => ("Not installed", MUTED),
                            (_, Some(true)) => ("Signed in", GREEN),
                            (_, Some(false)) => ("Not signed in", YELLOW),
                            (_, None) => ("Sign-in unknown", MUTED),
                        };
                        ui.label(RichText::new(t).color(c).size(11.5));
                    });
                });
                ui.label(RichText::new(if !s.looked { "Looking for it on this Mac…".to_string() } else if s.path.is_some() { if s.version.is_empty() { "Installed".to_string() } else { format!("Installed · {}", short(&s.version, 40)) } } else { a.install().to_string() }).color(MUTED).size(11.0).monospace());
                ui.horizontal_wrapped(|ui| {
                    if !s.looked {
                        ui.add(egui::Spinner::new().size(12.0));
                    } else if s.path.is_none() {
                        if ui.small_button("Install in Terminal").clicked() {
                            in_terminal(&dir, a.install());
                        }
                        if ui.small_button("Copy command").clicked() {
                            ui.ctx().copy_text(a.install().to_string());
                        }
                    } else {
                        if s.signed_in != Some(true) && ui.small_button(format!("Sign in to {}", a.name())).on_hover_text(a.sign_in().1).clicked() {
                            in_terminal(&dir, a.sign_in().0);
                        }
                        if ui.add_enabled(!s.testing, egui::Button::new("Test connection").small()).on_hover_text("Sends one tiny read-only message that must answer OK.").clicked() {
                            do_test = Some(i);
                        }
                        if s.testing {
                            ui.add(egui::Spinner::new().size(12.0));
                        }
                    }
                    if ui.small_button("Docs").clicked() {
                        ui.ctx().open_url(egui::OpenUrl::new_tab(a.docs()));
                    }
                });
                if let Some((ok, msg)) = &s.test {
                    ui.label(RichText::new(if *ok { format!("✔ {msg}") } else { format!("✗ {msg}") }).color(if *ok { GREEN } else { YELLOW }).size(11.5));
                }
            });
        if r.response.interact(egui::Sense::click()).clicked() {
            app.ai.sel = i;
        }
        ui.add_space(6.0);
    }
    if let Some(i) = do_test {
        test(app, i, &ctx);
    }
    // settings of the selected agent
    let a = AGENTS[app.ai.sel];
    ui.separator();
    ui.label(RichText::new(format!("{} settings", a.name())).strong());
    let key = format!("ai.{}.model", a.key());
    let mut model = setting(&app.project, &key, "");
    let options = app.ai.status.lock().unwrap()[app.ai.sel].models.clone();
    ui.label(RichText::new("Model").color(MUTED).size(12.0));
    ui.horizontal(|ui| {
        egui::ComboBox::from_id_salt(("ai_model", a.key())).width(170.0).selected_text(if model.is_empty() { "Default".to_string() } else { model.clone() }).show_ui(ui, |ui| {
            ui.selectable_value(&mut model, String::new(), "Default (the agent's own)");
            for m in &options {
                ui.selectable_value(&mut model, m.clone(), m);
            }
        });
        ui.add(egui::TextEdit::singleline(&mut model).hint_text("or type a model").desired_width(ui.available_width()));
    });
    if model.trim() != setting(&app.project, &key, "") {
        app.project.settings.insert(key, model.trim().to_string());
    }
    if a == Agent::Gemini && project_context {
        let dir = project_dir(app);
        if gemini_trusts(&dir) {
            ui.label(RichText::new("✔ Gemini trusts the project folder").color(GREEN).size(12.0));
        } else if ui.button("Trust this folder for Gemini").on_hover_text("Gemini CLI only edits files in trusted folders. Adds the project folder to ~/.gemini/trustedFolders.json.").clicked() {
            let msg = match trust_for_gemini(&dir) {
                Ok(()) => line(Role::Info, format!("Gemini now trusts {}", dir.display())),
                Err(e) => line(Role::Error, format!("Couldn't update Gemini's trusted folders: {e}")),
            };
            app.ai.chat.lock().unwrap().push(msg);
        }
    }
    let mut mode = setting(&app.project, "ai.mode", "edit");
    ui.label(RichText::new("Permissions").color(MUTED).size(12.0));
    ui.radio_value(&mut mode, "edit".to_string(), "Accept edits").on_hover_text("Edits files and runs flutter, dart and other development commands in the project without asking. Anything else stops and asks you once.");
    ui.radio_value(&mut mode, "full".to_string(), "Full access").on_hover_text("Never asks: the agent may run any command on this Mac. Fastest, use it on projects you trust.");
    ui.radio_value(&mut mode, "plan".to_string(), "Ask Agent").on_hover_text("Read-only: the agent answers and plans, changes nothing.");
    ui.add_space(4.0);
    egui::CollapsingHeader::new(RichText::new("Permission Rules").strong()).id_salt("ai_rules").show(ui, |ui| {
        ui.label(RichText::new(RULES_HELP).color(MUTED).size(11.5));
        for (list, title) in [("allow", "Allow"), ("ask", "Ask"), ("deny", "Deny")] {
            ui.label(RichText::new(title).size(12.5).strong());
            let mut text = rules(&app.project, list).join("\n");
            let hint = match list {
                "allow" => "command(flutter)",
                "ask" => "command(git push)",
                _ => "command(rm)",
            };
            if ui.add(egui::TextEdit::multiline(&mut text).hint_text(hint).desired_rows(if list == "allow" { 4 } else { 2 }).desired_width(f32::INFINITY).font(egui::TextStyle::Monospace)).changed() {
                app.project.settings.insert(format!("ai.rules.{list}"), text);
            }
            let bad: Vec<String> = rules(&app.project, list).into_iter().filter(|r| split_rule(r).is_none() && r.contains(' ')).collect();
            if !bad.is_empty() {
                ui.label(RichText::new(format!("Not a rule (write action(target)): {}", bad.join(", "))).color(YELLOW).size(11.5));
            }
        }
        if ui.small_button("Reset to the defaults").clicked() {
            for l in ["allow", "ask", "deny"] {
                app.project.settings.remove(&format!("ai.rules.{l}"));
            }
            app.project.settings.remove("ai.allowed");
        }
    });
    if mode != setting(&app.project, "ai.mode", "edit") {
        app.project.settings.insert("ai.mode".into(), mode);
    }
    let mut chime = setting(&app.project, "ai.chime", "false") == "true";
    if ui.checkbox(&mut chime, "Play a chime when the agent finishes").changed() {
        app.project.settings.insert("ai.chime".into(), chime.to_string());
    }
    #[cfg(target_os = "macos")]
    if chime {
        let mut name = setting(&app.project, "ai.chime.name", crate::sound::DEFAULT_SOUND);
        ui.horizontal(|ui| {
            ui.label("Completion sound");
            if ui.add(egui::TextEdit::singleline(&mut name).desired_width(140.0))
                .on_hover_text("A macOS sound name, such as Glass or Ping. If unavailable, Ping plays.").changed() {
                app.project.settings.insert("ai.chime.name".into(), name);
            }
        });
    }
    let mut cont = setting(&app.project, "ai.continue", "true") == "true";
    ui.add_enabled_ui(a.can_continue(), |ui| {
        if ui.checkbox(&mut cont, "Continue the conversation").on_disabled_hover_text("This agent starts each message fresh; it reads AGENTS.md every time.").changed() {
            app.project.settings.insert("ai.continue".into(), cont.to_string());
        }
    });
}

pub(crate) fn is_shell(line: &Line) -> bool {
    line.role == Role::Tool && line.tool.as_ref().map(|t| t.shell).unwrap_or_else(||
        ["run ", "Bash ", "shell_command ", "run_shell_command "].iter().any(|p| line.text.starts_with(p)))
}

fn tool_title(line: &Line) -> String {
    let Some(tool) = &line.tool else { return line.text.clone() };
    if tool.shell { return "Shell command".into(); }
    fn words(name: &str) -> String {
        name.split('_').filter(|s| !s.is_empty()).map(|s| {
            let mut chars = s.chars();
            chars.next().map(|c| c.to_uppercase().collect::<String>() + chars.as_str()).unwrap_or_default()
        }).collect::<Vec<_>>().join(" ")
    }
    if let Some(name) = flutterflow_tool(&tool.name) {
        let argument = line.text.strip_prefix(&format!("✦ {name}")).unwrap_or("").trim();
        return format!("{} · {} {}", crate::brand::NAME, words(&name), argument).trim_end().into();
    }
    if let Some(name) = tool.name.strip_prefix("mcp__") {
        if let Some((server, name)) = name.split_once("__") {
            let argument = line.text.strip_prefix(&tool.name).unwrap_or("").trim();
            let server = if server.eq_ignore_ascii_case("flutterflow") { "FlutterFlow".into() } else { words(server) };
            return format!("{} · {} {}", server, words(name), argument).trim_end().into();
        }
    }
    if tool.name.is_empty() { "Tool result".into() } else { line.text.clone() }
}

fn tool_group(ui: &mut Ui, chat: &[Line], group: &crate::ai_tool_groups::Group, expanded: &mut std::collections::HashSet<usize>, running: bool) {
    let start = group.indices[0];
    let calls: Vec<_> = group.indices.iter().map(|i| &chat[*i]).collect();
    let active = running && calls.iter().any(|l| l.tool.as_ref().is_some_and(|t| t.state == ToolState::Running));
    let failed = calls.iter().any(|l| l.tool.as_ref().is_some_and(|t| t.state == ToolState::Failed));
    let title = crate::ai_tool_groups::summary(group, chat).unwrap_or_else(|| tool_title(&chat[start]));
    let mut open = expanded.contains(&start);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 33.0), egui::Sense::hover());
    let response = ui.interact(rect, ui.id().with(("tool_group", start)), egui::Sense::click());
    ui.painter().rect(rect, 9, Color32::from_rgb(0x20, 0x25, 0x2A),
        Stroke::new(1.0, if failed { RED } else { Color32::from_rgb(0x2B, 0x32, 0x3A) }), egui::StrokeKind::Inside);
    let icon = if active { "hourglass_top" } else if is_shell(&chat[start]) { "build" } else { "grid_view" };
    ui.painter().text(egui::pos2(rect.left() + 16.0, rect.center().y), egui::Align2::CENTER_CENTER,
        crate::left::material_icon(icon).unwrap(), egui::FontId::new(14.0, egui::FontFamily::Name("material".into())), MUTED);
    let fg = if failed { RED } else { MUTED };
    let mut job = egui::text::LayoutJob::simple(title.clone(), egui::FontId::proportional(12.0), fg, (rect.width() - 58.0).max(1.0));
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    job.wrap.overflow_character = Some('…');
    let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
    ui.painter().galley(egui::pos2(rect.left() + 30.0, rect.center().y - galley.size().y / 2.0), galley, fg);
    ui.painter().text(egui::pos2(rect.right() - 16.0, rect.center().y), egui::Align2::CENTER_CENTER,
        if open { "⌄" } else { "›" }, egui::FontId::proportional(16.0), MUTED);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &title));
    if response.on_hover_text(&title).clicked() {
        open = !open;
        if open { expanded.insert(start); } else { expanded.remove(&start); }
    }
    if open {
        egui::Frame::new().inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt(("tool_group_details", start)).max_height(320.0).show(ui, |ui| {
            for (index, call) in calls.iter().enumerate() {
                if index > 0 { ui.separator(); }
                ui.label(RichText::new(tool_title(call)).size(12.0).color(TEXT));
                if let Some(tool) = &call.tool {
                    if tool.state == ToolState::Failed { ui.label(RichText::new("Failed").size(12.0).color(RED)); }
                        for text in [&tool.input, &tool.output] {
                            if !text.is_empty() && text != "null" {
                                ui.add(egui::Label::new(RichText::new(text).monospace().size(11.5).color(MUTED)).wrap());
                            }
                        }
                } else {
                    ui.add(egui::Label::new(RichText::new(&call.text).monospace().size(11.5).color(MUTED)).wrap());
                }
            }
            });
        });
    }
}

pub fn chat_panel(app: &mut FlowApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let a = AGENTS[app.ai.sel];
    let dir = project_dir(app);
    let running = *app.ai.running.lock().unwrap();
    let installed = app.ai.status.lock().unwrap()[app.ai.sel].path.is_some();
    ui.label(RichText::new(format!("{} · {}", a.name(), short(&dir.display().to_string(), 60))).color(MUTED).size(11.0)).on_hover_text(dir.display().to_string());
    let chat = app.ai.chat.lock().unwrap().clone();
    let h = (ui.available_height() - 120.0).max(160.0);
    egui::ScrollArea::vertical().id_salt("ai_chat").max_height(h).stick_to_bottom(app.ai.expanded_tools.is_empty()).auto_shrink([false, false]).show(ui, |ui| {
        if chat.is_empty() {
            ui.add_space(20.0);
            ui.label(RichText::new("Build with the AI agent").strong().size(15.0));
            ui.label(RichText::new("Describe a page, a flow or a fix, and the agent builds it in your project while you watch.").color(MUTED));
            ui.label(RichText::new("It works on the exported Flutter code of this project. Right-click a widget to attach it to the chat. Type a message below to begin.").color(MUTED).size(12.0));
            ui.add_space(6.0);
            for s in ["Explain how this project is organised", "Add a dark mode switch to the settings page", "Run flutter analyze and fix the errors"] {
                if ui.button(s).clicked() {
                    app.ai.prompt = s.to_string();
                }
            }
        }
        let mut index = 0;
        while index < chat.len() {
            let l = &chat[index];
            if l.role == Role::Tool {
                let end = index + chat[index..].iter().take_while(|l| l.role == Role::Tool).count();
                for group in crate::ai_tool_groups::group_burst(&chat, index, end) {
                    let grouped = group.indices.len() >= 2;
                    let rules = crate::ai_tool_groups::rules();
                    egui::Frame::new().inner_margin(egui::Margin {
                        left: if grouped { rules.tile_left_padding } else { 0 },
                        top: if grouped { rules.tile_top_padding } else { 0 }, right: 0, bottom: 0,
                    }).show(ui, |ui| tool_group(ui, &chat, &group, &mut app.ai.expanded_tools, running));
                }
                index = end;
                continue;
            }
            let (bg, fg, mono) = match l.role {
                Role::User => (Color32::from_rgb(0x2A, 0x26, 0x55), Color32::WHITE, false),
                Role::Agent | Role::Delta => (Color32::TRANSPARENT, TEXT, false),
                Role::Tool => (Color32::TRANSPARENT, MUTED, true),
                Role::Info => (Color32::TRANSPARENT, MUTED, false),
                Role::Error => (Color32::from_rgb(0x3A, 0x18, 0x1C), RED, false),
                Role::Blocked => (Color32::from_rgb(0x3A, 0x30, 0x14), YELLOW, true),
            };
            let text = match l.role {
                Role::Tool => format!("⚙ {}", l.text),
                Role::Blocked => format!("⛔ Needs permission: {}", l.text),
                _ => l.text.clone(),
            };
            egui::Frame::new().fill(bg).corner_radius(8).inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
                ui.set_max_width(ui.available_width());
                let rt = RichText::new(text).color(fg).size(if mono { 11.5 } else { 13.0 });
                ui.label(if mono { rt.monospace() } else { rt });
            });
            ui.add_space(4.0);
            index += 1;
        }
        if running {
            ui.horizontal(|ui| {
                ui.spinner();
                let secs = app.ai.started.map(|s| s.elapsed().as_secs()).unwrap_or(0);
                ui.label(RichText::new(format!("{} is working… {}:{:02}", a.name(), secs / 60, secs % 60)).color(MUTED));
                ui.ctx().request_repaint_after(Duration::from_secs(1));
            });
        }
    });
    // generated files changed by hand or by the agent: each can be locked back to the builder's version
    if !running && !app.ai.kept.is_empty() {
        let mut lock: Option<String> = None;
        egui::CollapsingHeader::new(RichText::new(format!("{} edited file{} no longer follow the builder", app.ai.kept.len(), if app.ai.kept.len() == 1 { "" } else { "s" })).color(MUTED).size(12.0)).id_salt("ai_kept").show(ui, |ui| {
            for f in &app.ai.kept {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(f).monospace().size(11.5));
                    if ui.small_button("Lock").on_hover_text("Locking will overwrite the file with the version generated by FullApp.").clicked() {
                        lock = Some(f.clone());
                    }
                });
            }
        });
        if let Some(f) = lock {
            let msg = match crate::codegen::lock_file(&app.project, &dir, &f) {
                Ok(()) => {
                    app.ai.kept.retain(|k| k != &f);
                    line(Role::Info, format!("Locked {f}: it has the builder's version again and follows the builder."))
                }
                Err(e) => line(Role::Error, format!("Couldn't lock {f}: {e}")),
            };
            app.ai.chat.lock().unwrap().push(msg);
        }
    }
    // the agent stopped to ask: allow it in one click and carry on
    if !running {
        let last_turn: Vec<Line> = chat.iter().rev().take_while(|l| l.role != Role::User).cloned().collect();
        let blocked: Vec<String> = last_turn.iter().filter(|l| l.role == Role::Blocked).map(|l| l.text.clone()).collect();
        let asked = blocked.is_empty() && last_turn.iter().find(|l| l.role == Role::Agent).map(|l| asks_permission(&l.text)).unwrap_or(false);
        if !blocked.is_empty() || asked {
            let mut go: Option<&str> = None;
            egui::Frame::new().fill(Color32::from_rgb(0x2E, 0x28, 0x12)).stroke(Stroke::new(1.0, YELLOW)).corner_radius(8).inner_margin(egui::Margin::same(8)).show(ui, |ui| {
                ui.label(RichText::new(if blocked.is_empty() { format!("{} is asking for permission to continue.", a.name()) } else { format!("{} needs permission for: {}", a.name(), blocked.join(", ")) }).color(YELLOW));
                ui.horizontal_wrapped(|ui| {
                    // "Always allow" (0x41cac00), "Allow once" (0x3e227a0), "Reject" (0x3d6a460)
                    if !blocked.is_empty() && ui.add(egui::Button::new(RichText::new("Always allow").color(Color32::WHITE)).fill(ACCENT)).on_hover_text("Adds it to this project's Allow rules, then the agent carries on.").clicked() {
                        go = Some("allow");
                    }
                    if !blocked.is_empty() && ui.button("Allow once").on_hover_text("Only for the next turn.").clicked() {
                        go = Some("once");
                    }
                    if !blocked.is_empty() && ui.button("Reject").on_hover_text("The agent carries on without it.").clicked() {
                        go = Some("reject");
                    }
                    if blocked.is_empty() && ui.add(egui::Button::new(RichText::new("Yes, continue").color(Color32::WHITE)).fill(ACCENT)).clicked() {
                        go = Some("yes");
                    }
                    if setting(&app.project, "ai.mode", "edit") != "full" && ui.button("Use Full access and continue").on_hover_text("The agent won't ask again in this project.").clicked() {
                        go = Some("full");
                    }
                });
            });
            if let Some(g) = go {
                let mut once = vec![];
                if g == "allow" {
                    let mut list = rules(&app.project, "allow");
                    let ask = rules(&app.project, "ask");
                    let deny = rules(&app.project, "deny");
                    for b in &blocked {
                        if !list.contains(b) {
                            list.push(b.clone());
                        }
                    }
                    app.project.settings.insert("ai.rules.allow".into(), list.join("\n"));
                    // allowing it always takes it off the ask and deny lists, which would otherwise win
                    app.project.settings.insert("ai.rules.ask".into(), ask.into_iter().filter(|r| !blocked.contains(r)).collect::<Vec<_>>().join("\n"));
                    app.project.settings.insert("ai.rules.deny".into(), deny.into_iter().filter(|r| !blocked.contains(r)).collect::<Vec<_>>().join("\n"));
                }
                if g == "once" {
                    once = blocked.clone();
                }
                if g == "full" {
                    app.project.settings.insert("ai.mode".into(), "full".into());
                }
                app.ai.prompt = if g == "reject" {
                    format!("Permission rejected for: {}. Don't use it; find another way and continue.", blocked.join(", "))
                } else if a.can_continue() || app.ai.turns == 0 {
                    "Yes, go ahead: you have permission now. Continue where you stopped.".into()
                } else {
                    "Yes, go ahead: you have permission now. Do what you proposed in your last answer and continue.".into()
                };
                send_with(app, &ctx, &once);
            }
        }
    }
    ui.separator();
    let composer_id = ui.make_persistent_id("ai_composer");
    #[cfg(target_os = "macos")]
    {
        let paste = ui.memory(|memory| memory.has_focus(composer_id))
            && ui.input(|input| app.ai.composer_paste_requested(input, Instant::now()));
        if paste && paste_image(app) {
            // Image paste replaces a simultaneous textual clipboard representation.
            ui.input_mut(|input| input.events.retain(|event| !matches!(event, egui::Event::Paste(_))));
        }
    }
    let send_now = ui.input(|i| i.key_pressed(egui::Key::Enter) && i.modifiers.command);
    ui.add(egui::TextEdit::multiline(&mut app.ai.prompt).id(composer_id).hint_text(if installed { "Ask the agent to build or edit this project (⌘ Enter to send)" } else { "Set up the agent first (⚙ above)." }).desired_rows(3).desired_width(f32::INFINITY));
    ui.horizontal(|ui| {
        #[cfg(target_os = "macos")]
        if ui.button("Paste image").on_hover_text("Attach a copied image or image file to this message.").clicked() {
            if !paste_image(app) {
                app.toast("No supported image on the clipboard");
            }
        }
        if running {
            if ui.add(egui::Button::new(RichText::new("■ Stop").color(Color32::WHITE)).fill(RED)).clicked() {
                app.ai.stop();
            }
        } else if ui.add_enabled(installed && !app.ai.prompt.trim().is_empty(), egui::Button::new(RichText::new("Send ▶").color(Color32::WHITE)).fill(ACCENT).min_size(vec2(90.0, 30.0))).clicked() || (send_now && installed) {
            send(app, &ctx);
        }
        let mode = mode_label(&setting(&app.project, "ai.mode", "edit"));
        ui.label(RichText::new(format!("{} · {mode}", a.name())).color(MUTED).size(12.0));
    });
}

#[cfg(target_os = "macos")]
fn paste_image(app: &mut FlowApp) -> bool {
    use crate::clipboard::read_clipboard_image;
    let Some(image) = read_clipboard_image() else { return false };
    match crate::clipboard::attachment(image, &project_dir(app).join(".fullapp/attachments")) {
        Ok(path) => app.ai.attach(format!("[Attached image at {}]", serde_json::json!(path.to_string_lossy())), false),
        Err(error) => {
            app.ai.chat.lock().unwrap().push(line(Role::Error, format!("Couldn't attach clipboard image: {error}")));
        }
    }
    true
}

impl AiBuilder {
    #[cfg(target_os = "macos")]
    pub(crate) fn composer_paste_requested(&mut self, input: &egui::InputState, now: Instant) -> bool {
        // Original 0x100007214 calls the debounced 0x100003fd0 only for
        // Command-V with a nonzero CGEvent source PID. Delivered egui pastes
        // are the normal platform path and must not advance that timer.
        if input.events.iter().any(|event| matches!(event, egui::Event::Paste(_))) {
            return true;
        }
        // Egui does not expose that native PID. A key-only Command-V is our
        // fallback for image-only clipboards, not an exact provenance test.
        input.modifiers.command && input.key_pressed(egui::Key::V)
            && self.accept_synthetic_paste(now)
    }

    #[cfg(target_os = "macos")]
    pub(crate) fn accept_synthetic_paste(&mut self, now: Instant) -> bool {
        // Original 0x100003fd0 updates its timestamp only when elapsed > 0.3 s.
        if self.last_synthetic_paste.is_some_and(|last| now.duration_since(last) <= Duration::from_secs_f64(crate::verified::SYNTHETIC_PASTE_INTERVAL)) {
            return false;
        }
        self.last_synthetic_paste = Some(now);
        true
    }

    /// "Attach this widget to the current AI Agent chat" (0x429a050) / "Start a new AI Agent chat about this
    /// widget" (0x3e0ada0): the widget goes into the message as context and the panel opens.
    pub fn attach(&mut self, context: String, new_chat: bool) {
        if new_chat && !*self.running.lock().unwrap() {
            self.chat.lock().unwrap().clear();
            self.expanded_tools.clear();
            self.turns = 0;
            self.prompt.clear();
        }
        if !self.prompt.is_empty() && !self.prompt.ends_with('\n') {
            self.prompt.push('\n');
        }
        self.prompt.push_str(&context);
        self.prompt.push('\n');
        self.open = true;
        self.setup = false;
        self.chat.lock().unwrap().push(line(Role::Info, "Context added to your message."));
    }
}

/// The ready state of the selected agent: installed and not known to be signed out.
fn ready(app: &FlowApp) -> bool {
    let s = &app.ai.status.lock().unwrap()[app.ai.sel];
    s.path.is_some() && s.signed_in != Some(false)
}

/// The panel's header: agent picker, New chat, set-up, dock side, undock, close.
fn dock_header(app: &mut FlowApp, ui: &mut Ui, in_window: bool) {
    let running = *app.ai.running.lock().unwrap();
    ui.horizontal(|ui| {
        ui.label(RichText::new(crate::left::material_icon("auto_awesome").map(String::from).unwrap_or_default()).family(egui::FontFamily::Name("material".into())).size(18.0).color(ACCENT_HI));
        ui.label(RichText::new("AI Agent").strong().size(14.0));
        let statuses = app.ai.status.lock().unwrap().clone();
        let cur = AGENTS[app.ai.sel];
        egui::ComboBox::from_id_salt("ai_dock_agent").width(130.0).selected_text(cur.name()).show_ui(ui, |ui| {
            for (i, a) in AGENTS.iter().enumerate() {
                let s = &statuses[i];
                let tag = match (&s.path, s.signed_in) {
                    (None, _) if !s.looked => "",
                    (None, _) => " · not installed",
                    (_, Some(false)) => " · not signed in",
                    _ => "",
                };
                if ui.add_enabled(!running, egui::Button::selectable(app.ai.sel == i, format!("{}{tag}", a.name()))).clicked() {
                    if app.ai.sel != i {
                        app.ai.sel = i;
                        app.ai.turns = 0;
                    }
                    ui.close();
                }
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let icon = |ui: &mut Ui, name: &str, tip: &str| -> bool {
                let ch = crate::left::material_icon(name).map(String::from).unwrap_or_else(|| "?".into());
                ui.add(egui::Button::new(RichText::new(ch).family(egui::FontFamily::Name("material".into())).size(17.0).color(TEXT)).frame(false)).on_hover_text(tip).clicked()
            };
            if in_window {
                if ui.add_enabled(!running, egui::Button::new("Dock into editor")).on_disabled_hover_text("Finish the current turn to dock").clicked() {
                    app.ai.window = false;
                }
            } else {
                if icon(ui, "close", "Close AI Agent Panel") {
                    app.ai.open = false;
                }
                if icon(ui, "open_in_new", "Open the panel in its own window") {
                    app.ai.window = true;
                }
                let (name, tip) = if app.ai.left { ("dock_right", "Dock the panel on the right") } else { ("dock_left", "Dock the panel on the left") };
                if icon(ui, name, tip) {
                    app.ai.left = !app.ai.left;
                }
            }
            if icon(ui, "settings", if app.ai.setup { "Back to the chat" } else { "Set up your AI agent" }) {
                app.ai.setup = !app.ai.setup;
            }
            if ui.add_enabled(!running, egui::Button::new(RichText::new(crate::left::material_icon("add").map(String::from).unwrap_or_default()).family(egui::FontFamily::Name("material".into())).size(17.0)).frame(false)).on_hover_text("New chat").clicked() {
                app.ai.chat.lock().unwrap().clear();
                app.ai.expanded_tools.clear();
                app.ai.turns = 0;
                app.ai.setup = false;
            }
        });
    });
    ui.separator();
}

fn dock_body(app: &mut FlowApp, ui: &mut Ui, in_window: bool) {
    let ctx = ui.ctx().clone();
    if !app.ai.checked {
        check_all(&mut app.ai, &ctx);
    }
    dock_header(app, ui, in_window);
    let looked = app.ai.status.lock().unwrap()[app.ai.sel].looked;
    if app.ai.setup || (looked && !ready(app) && app.ai.chat.lock().unwrap().is_empty()) {
        egui::ScrollArea::vertical().id_salt("ai_setup").auto_shrink([false, false]).show(ui, |ui| {
            agents_panel(app, ui);
            if !app.ai.setup && ready(app) {
                app.ai.setup = false;
            }
            ui.add_space(8.0);
            if ui.add_enabled(ready(app), egui::Button::new("Start chatting ▶")).clicked() {
                app.ai.setup = false;
            }
        });
    } else {
        chat_panel(app, ui);
    }
}

/// The AI Agent panel, docked beside the editor (right by default) or in its own window. Opened from the top bar.
/// Load what the agent did to the project into the builder (undo brings the previous version back).
/// The agent's project combined with the person's: when the person changed nothing since `base`, the agent's
/// project as is; otherwise a three-way merge, so both keep their changes. A value both changed differently is a
/// conflict (its place is returned). The bool says whether a merge was needed.
pub fn merge_agent(base: Option<&crate::model::Project>, current: &crate::model::Project, incoming: &crate::model::Project) -> Result<(crate::model::Project, bool), String> {
    let Some(base) = base.filter(|base| *base != current) else { return Ok((incoming.clone(), false)) };
    let value = |p: &crate::model::Project| serde_json::to_value(p).map_err(|e| e.to_string());
    let merged = crate::project_settings::merge_json(&value(base)?, &value(current)?, &value(incoming)?, "")
        .map_err(|path| path.replace('"', ""))?;
    crate::model::project_from_full_value(merged).map(|p| (p, true))
}

pub fn apply_pending(app: &mut FlowApp) -> bool {
    let pending = app.ai.pending_project.lock().unwrap().take();
    let Some(text) = pending else { return false };
    let dir = project_dir(app);
    let mut changed = false;
    let msg = match load_agent_project(&text, &app.project) {
        Ok(p) if p == app.project => { app.ai.agent_base = Some(p); None }
        Ok(incoming) => match merge_agent(app.ai.agent_base.as_ref(), &app.project, &incoming) {
            Ok((p, merged)) => {
                changed = true;
                let what = project_diff(&app.project, &p);
                app.ai.agent_base = Some(incoming);
                // Ids the agent's run gave new widgets are taken: the builder's next ones go above them.
                crate::model::bump_ids(&p);
                let code_changed = app.project.custom_code != p.custom_code;
                app.project = p;
                app.fix_editing();
                let _ = crate::codegen::export_report(&app.project, &dir);
                // Custom code the agent wrote is checked as if the person saved it (crate::code_check).
                if code_changed {
                    crate::code_check::request_for_app(app, false, None);
                }
                let kept = if merged { " Your own changes made meanwhile are kept." } else { "" };
                Some(line(Role::Info, format!("✦ Applied to the builder: {what}.{kept} Undo (⌘Z) brings the previous version back.")))
            }
            Err(at) => {
                // Keep the person's version; the agent's is saved, and its later changes merge on top of it.
                let saved = app.path.as_ref().map(|path| crate::versions::capture(path, &incoming, "AI version (not applied: conflict)", false).is_ok()).unwrap_or(false);
                app.ai.agent_base = Some(incoming);
                Some(line(Role::Error, format!("You and the agent changed the same thing ({at}) while it worked: your version is kept{}.", if saved { "; the agent's is in Versions" } else { "" })))
            }
        },
        Err(e) => Some(line(Role::Error, format!("The agent's changes to the project couldn't be loaded, nothing was changed: {e}"))),
    };
    if let Some(m) = msg {
        app.ai.chat.lock().unwrap().push(m);
    }
    changed
}

pub fn dock(app: &mut FlowApp, ctx: &egui::Context) {
    if !app.ai.window || !app.ai.open { app.ai.window_geometry.closed(); }
    let key = app.path.as_ref().map(|p| p.display().to_string()).unwrap_or_default();
    if app.ai.for_project != key && !*app.ai.running.lock().unwrap() {
        if !app.ai.for_project.is_empty() {
            app.ai.chat.lock().unwrap().clear();
            app.ai.expanded_tools.clear();
            app.ai.turns = 0;
            app.ai.kept.clear();
        }
        app.ai.for_project = key;
        crate::localrun::ensure_folder(app);
    }
    if !app.ai.open {
        return;
    }
    // Four side-by-side panes leave no canvas on smaller displays. Keep the
    // assistant movable there instead of letting the side panels consume it.
    if !app.ai.window && ctx.content_rect().width() < 1450.0 {
        let mut open = true;
        egui::Window::new("AI Agent")
            .id(egui::Id::new("ai_agent_compact"))
            .open(&mut open)
            .default_pos(egui::pos2(ctx.content_rect().right() - 420.0, 60.0))
            .default_size(egui::vec2(390.0, (ctx.content_rect().height() - 120.0).max(420.0)))
            .min_size(egui::vec2(320.0, 420.0))
            .show(ctx, |ui| dock_body(app, ui, false));
        app.ai.open &= open;
        return;
    }
    if app.ai.window {
        let builder = app.ai.window_geometry.builder(ctx);
        ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("ai_agent_window"), builder, |vctx, class| {
            if class == egui::ViewportClass::Embedded {
                app.ai.window = false;
                app.ai.window_geometry.closed();
            } else {
                vctx.input(|i| app.ai.window_geometry.observe(i.viewport(), vctx.zoom_factor()));
                crate::agent_window::header(vctx);
                egui::CentralPanel::default().frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin::same(12))).show(vctx, |ui| dock_body(app, ui, true));
                if vctx.input(|i| i.viewport().close_requested()) {
                    // closing the window docks it back into the editor
                    app.ai.window = false;
                }
            }
        });
        if app.ai.window {
            return;
        }
    }
    let frame = egui::Frame::new().fill(BG).stroke(Stroke::new(1.0, BORDER)).inner_margin(egui::Margin::same(10));
    let panel = if app.ai.left { egui::SidePanel::left("ai_agent_dock") } else { egui::SidePanel::right("ai_agent_dock") };
    panel.default_width(400.0).width_range(320.0..=640.0).frame(frame).show(ctx, |ui| dock_body(app, ui, false));
}

#[cfg(test)]
mod tests {
    #[test]
    fn structured_tool_lifecycles_keep_outputs_in_one_collapsed_call() {
        let mut chat = vec![line(Role::User, "Inspect the project")];
        for (agent, event) in [
            (Agent::Codex, r#"{"type":"item.started","item":{"id":"cmd-1","type":"command_execution","command":"printf secret-command","status":"in_progress"}}"#),
            (Agent::Codex, r#"{"type":"item.updated","item":{"id":"cmd-1","type":"command_execution","command":"printf secret-command","aggregated_output":"private-result","status":"in_progress"}}"#),
            (Agent::Codex, r#"{"type":"item.completed","item":{"id":"cmd-1","type":"command_execution","command":"printf secret-command","aggregated_output":"private-result","exit_code":0,"status":"completed"}}"#),
            (Agent::Codex, r#"{"type":"item.started","item":{"id":"mcp-1","type":"mcp_tool_call","server":"flutterflow_ai","tool":"get_project","arguments":{}}}"#),
            (Agent::Codex, r#"{"type":"item.completed","item":{"id":"mcp-1","type":"mcp_tool_call","server":"flutterflow_ai","tool":"get_project","arguments":{},"result":{"content":[{"type":"text","text":"private-project"}]},"status":"completed"}}"#),
            (Agent::Claude, r#"{"type":"assistant","message":{"content":[{"type":"tool_use","id":"claude-1","name":"Bash","input":{"command":"false"}}]}}"#),
            (Agent::Claude, r#"{"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"claude-1","content":"private-error","is_error":true}]}}"#),
            (Agent::Gemini, r#"{"type":"tool_use","tool_id":"gemini-1","tool_name":"run_shell_command","parameters":{"command":"pwd"}}"#),
            (Agent::Gemini, r#"{"type":"tool_result","tool_id":"gemini-1","status":"success","output":"private-folder"}"#),
        ] { append_lines(&mut chat, parse(agent, event), false); }
        assert_eq!(chat.len(), 5, "Updates/results must not create more rows");
        assert_eq!(chat[1].tool.as_ref().unwrap().output, "private-result");
        assert_eq!(chat[1].tool.as_ref().unwrap().state, ToolState::Complete);
        assert!(chat[2].tool.as_ref().unwrap().output.contains("private-project"));
        assert_eq!(chat[3].tool.as_ref().unwrap().state, ToolState::Failed);
        assert_eq!(chat[4].tool.as_ref().unwrap().output, "private-folder");
        assert!(is_shell(&chat[4]));
        let groups = crate::ai_tool_groups::group_burst(&chat, 1, 5);
        assert_eq!(groups[0].indices, vec![1, 3, 4], "Shell calls share a subject inside a tool burst");
        assert_eq!(groups[1].indices, vec![2]);
        // IDs can restart in another turn and must not rewrite the previous one.
        append_lines(&mut chat, vec![line(Role::User, "Again")], false);
        append_lines(&mut chat, parse(Agent::Gemini, r#"{"type":"tool_use","tool_id":"gemini-1","tool_name":"run_shell_command","parameters":{"command":"ls"}}"#), false);
        assert_eq!(chat.len(), 7);
        assert_eq!(chat[4].tool.as_ref().unwrap().output, "private-folder");
        let mut answer = Vec::new();
        for event in [r#"{"type":"init","session_id":"s"}"#,
            r#"{"type":"message","role":"assistant","content":"Hello ","delta":true}"#,
            r#"{"type":"message","role":"assistant","content":"world","delta":true}"#] {
            append_lines(&mut answer, parse(Agent::Gemini, event), false);
        }
        assert_eq!(answer.len(), 1);
        assert_eq!(answer[0].text, "Hello world");
    }

    #[test]
    fn shell_commands_are_collapsed_in_the_real_chat_panel() {
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.ai.chat.lock().unwrap().extend([
            line(Role::User, "Connect the app state"),
            line(Role::Agent, "I will check the project."),
            line(Role::Tool, "run first-private-command"),
            line(Role::Tool, "run second-private-command"),
            line(Role::Agent, "The project is ready."),
        ]);
        let mut labels = Vec::new();
        for _ in 0..4 {
            let output = ctx.run(egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(433.0, 900.0))),
                ..Default::default()
            }, |ctx| { egui::CentralPanel::default().show(ctx, |ui| chat_panel(&mut app, ui)); });
            labels = output.shapes.iter().filter_map(|s| match &s.shape {
                egui::Shape::Text(t) => Some(t.galley.job.text.clone()), _ => None
            }).collect();
        }
        assert!(labels.iter().any(|s| s == "Ran 2 shell commands"), "Missing compact group: {labels:?}");
        assert!(!labels.iter().any(|s| s.contains("private-command")), "Commands must start collapsed");
        assert!(labels.iter().any(|s| s == "The project is ready."));
        fn frame(ctx: &egui::Context, app: &mut FlowApp, events: Vec<egui::Event>) -> egui::FullOutput {
            ctx.run(egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(433.0, 900.0))),
                events, ..Default::default()
            }, |ctx| { egui::CentralPanel::default().show(ctx, |ui| chat_panel(app, ui)); })
        }
        for opening in [true, false] {
            let output = frame(&ctx, &mut app, vec![]);
            let pos = output.shapes.iter().find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.job.text == "Ran 2 shell commands" => Some(t.pos + t.galley.size() / 2.0), _ => None
            }).unwrap();
            for pressed in [true, false] {
                frame(&ctx, &mut app, vec![egui::Event::PointerMoved(pos), egui::Event::PointerButton {
                    pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE,
                }]);
            }
            let output = frame(&ctx, &mut app, vec![]);
            let visible = output.shapes.iter().any(|s| match &s.shape {
                egui::Shape::Text(t) => t.galley.job.text.contains("first-private-command"), _ => false
            });
            assert_eq!(visible, opening, "Click must toggle the real command details");
        }
    }
    #[test]
    fn expanded_large_group_keeps_its_header_visible_at_1100_by_700() {
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        let mut chat = vec![line(Role::User, "Inspect the project"), line(Role::Agent, "I will inspect the files.")];
        chat.extend((0..20).map(|i| line(Role::Tool, format!("run private-command-{i}"))));
        chat.extend((0..3).map(|i| line(Role::Tool, format!("other-tool-{i}"))));
        chat.push(line(Role::Agent, "Now I will check the models."));
        chat.extend((0..14).map(|i| line(Role::Tool, format!("run model-{i}"))));
        *app.ai.chat.lock().unwrap() = chat;
        app.ai.expanded_tools.insert(2);
        let mut visible = false;
        for _ in 0..120 {
            let output = ctx.run(egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1100.0, 700.0))),
                ..Default::default()
            }, |ctx| { egui::CentralPanel::default().show(ctx, |ui| chat_panel(&mut app, ui)); });
            visible = output.shapes.iter().any(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.job.text == "Ran 20 shell commands" =>
                    shape.clip_rect.contains_rect(egui::Rect::from_min_size(text.pos, text.galley.size())),
                _ => false,
            });
        }
        assert!(visible, "Opening details must leave the collapse control visible");
    }
    #[cfg(target_os = "macos")]
    #[test]
    fn delivered_pastes_bypass_the_synthetic_timer_in_the_real_egui_input_path() {
        let mut builder = super::AiBuilder::default();
        let ctx = egui::Context::default();
        let start = std::time::Instant::now();
        let command = egui::Modifiers { mac_cmd: true, command: true, ..Default::default() };
        let command_v = || egui::Event::Key {
            key: egui::Key::V, physical_key: Some(egui::Key::V), pressed: true,
            repeat: false, modifiers: command,
        };
        let mut request = |events: Vec<egui::Event>, ms| {
            let mut requested = false;
            let _ = ctx.run(egui::RawInput { events, modifiers: command, ..Default::default() }, |ctx| {
                requested = ctx.input(|input| builder.composer_paste_requested(input,
                    start + std::time::Duration::from_millis(ms)));
            });
            requested
        };
        assert!(request(vec![egui::Event::Paste("first".into())], 0));
        assert!(request(vec![egui::Event::Paste("second".into())], 50));
        // Normal delivery does not delay the first key-only fallback.
        assert!(request(vec![command_v()], 60));
        assert!(!request(vec![command_v()], 100));
        // Delivery remains valid even while a synthetic request is throttled.
        assert!(request(vec![command_v(), egui::Event::Paste("third".into())], 120));
        assert!(!request(vec![command_v()], 360));
        assert!(request(vec![command_v()], 361));
        assert!(!request(vec![], 700));
        assert!(!request(vec![egui::Event::Text("v".into())], 701));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn synthetic_paste_requires_more_than_point_three_seconds() {
        let mut builder = super::AiBuilder::default();
        let start = std::time::Instant::now();
        assert!(builder.accept_synthetic_paste(start));
        assert!(!builder.accept_synthetic_paste(start + std::time::Duration::from_millis(299)));
        assert!(!builder.accept_synthetic_paste(start + std::time::Duration::from_millis(300)));
        // Rejected duplicate events do not push the next eligible time back.
        assert!(builder.accept_synthetic_paste(start + std::time::Duration::from_millis(301)));
    }
    use super::*;

    #[test]
    fn commands_and_events() {
        let d = Path::new("/tmp/p");
        let c = args(Agent::Claude, "hi", d, "", true, true);
        assert_eq!(c[..2], ["-p", "hi"]);
        assert!(c.contains(&"stream-json".to_string()) && c.contains(&"--verbose".to_string()) && c.contains(&"acceptEdits".to_string()) && c.contains(&"--continue".to_string()));
        let x = args(Agent::Codex, "hi", d, "gpt-5", false, true);
        assert_eq!(x[0], "exec");
        assert!(x.contains(&"--skip-git-repo-check".to_string()) && x.contains(&"read-only".to_string()) && x.last() == Some(&"hi".to_string()));
        assert!(!x.contains(&"--continue".to_string()));
        let g = args(Agent::Gemini, "hi", d, "", true, false);
        assert!(g.contains(&"auto_edit".to_string()));
        let a = args(Agent::Antigravity, "hi", d, "", true, false);
        assert!(a.contains(&"auto".to_string()));
        // Claude stream-json
        let l = parse(Agent::Claude, r#"{"type":"assistant","message":{"content":[{"type":"text","text":"Hello"},{"type":"tool_use","name":"Edit","input":{"file_path":"lib/main.dart"}}]}}"#);
        assert_eq!(l.len(), 2);
        assert_eq!(l[0].role, Role::Agent);
        assert!(l[1].text.contains("lib/main.dart"));
        assert!(parse(Agent::Claude, r#"{"type":"result","result":"x","total_cost_usd":0.01,"duration_ms":2000}"#)[0].text.starts_with("Done"));
        // Codex exec --json
        assert_eq!(parse(Agent::Codex, r#"{"type":"item.completed","item":{"type":"agent_message","text":"Done it"}}"#)[0].text, "Done it");
        assert_eq!(parse(Agent::Codex, r#"{"type":"turn.failed","error":{"message":"boom"}}"#)[0].role, Role::Error);
        // plain text
        assert_eq!(parse(Agent::Gemini, "Sure, here it is")[0].role, Role::Agent);
        assert!(needs_sign_in("Error: Not logged in. Please run /login"));
        assert!(needs_sign_in("Please set an Auth method in your settings.json"));
        // Antigravity stream-json, as agy prints it
        assert_eq!(parse(Agent::Antigravity, r#"{"event":"step_update","step_update":{"step_type":"agent_response","state":"ACTIVE","text_delta":"OK"}}"#)[0].role, Role::Delta);
        assert!(parse(Agent::Antigravity, r#"{"event":"result","result":{"status":"SUCCESS","response":"OK\n","duration_seconds":10.8}}"#)[0].text.starts_with("Done"));
        assert!(parse(Agent::Antigravity, r#"{"event":"step_update","step_update":{"step_type":"user_input","state":"DONE"}}"#).is_empty());
        // Codex warnings are not failures
        assert_eq!(parse(Agent::Codex, r#"{"type":"item.completed","item":{"type":"error","message":"Model metadata not found"}}"#)[0].role, Role::Info);
        assert!(model_refused("The 'gpt-6-astra' model is not supported when using Codex with a ChatGPT account."));
        // permissions: development commands go through, refusals become one-click rules
        let c = args_for(Agent::Claude, "hi", d, "", "edit", false, &["Bash(npm:*)".to_string()]);
        assert!(c.contains(&"--allowedTools".to_string()) && c.contains(&"Bash(flutter:*)".to_string()) && c.contains(&"Bash(npm:*)".to_string()));
        assert!(args_for(Agent::Claude, "hi", d, "", "full", false, &[]).contains(&"--dangerously-skip-permissions".to_string()));
        assert!(args_for(Agent::Gemini, "hi", d, "", "full", false, &[]).contains(&"yolo".to_string()));
        assert!(args_for(Agent::Codex, "hi", d, "", "edit", false, &[]).contains(&"sandbox_workspace_write.network_access=true".to_string()));
        assert!(args_for(Agent::Antigravity, "hi", d, "", "edit", false, &[]).contains(&"auto".to_string()));
        let r = parse(Agent::Claude, r#"{"type":"result","result":"I need permission","permission_denials":[{"tool_name":"Bash","tool_input":{"command":"npm install"}},{"tool_name":"Bash","tool_input":{"command":"npm test"}}]}"#);
        assert_eq!(r.iter().filter(|l| l.role == Role::Blocked).count(), 1);
        assert_eq!(r[0].text, "command(npm)");
        // the original's rule syntax, translated for each agent; deny wins over ask, ask over allow
        assert_eq!(to_claude("command(git)").as_deref(), Some("Bash(git:*)"));
        assert_eq!(to_claude("write_file(src/)").as_deref(), Some("Edit(src/**)"));
        assert_eq!(to_claude("read_url(google.com)").as_deref(), Some("WebFetch(domain:google.com)"));
        assert_eq!(to_claude("mcp(fullapp/*)").as_deref(), Some("mcp__fullapp"));
        // a rule saved with the server's earlier name allows today's server (alias until the next version)
        assert_eq!(to_claude("mcp(flutterflow_ai/*)").as_deref(), Some("mcp__fullapp"));
        assert_eq!(to_claude("mcp(flutterflow_ai/add_page)").as_deref(), Some("mcp__fullapp__add_page"));
        assert_eq!(to_claude("mcp(flutterflow_aix/*)").as_deref(), Some("mcp__flutterflow_aix"));
        assert_eq!(to_gemini("command(flutterflow)").as_deref(), Some("run_shell_command(flutterflow)"));
        let mut proj = crate::model::Project::blank("Demo");
        proj.settings.insert("ai.rules.allow".into(), "command(git)\ncommand(npm)\ncommand(flutter)".into());
        proj.settings.insert("ai.rules.ask".into(), "command(npm)".into());
        proj.settings.insert("ai.rules.deny".into(), "command(git)".into());
        let (allow, deny) = effective_rules(&proj, &["command(curl)".to_string()]);
        assert!(allow.contains(&"command(flutter)".to_string()) && allow.contains(&"command(curl)".to_string()));
        assert!(!allow.contains(&"command(npm)".to_string()) && !allow.contains(&"command(git)".to_string()));
        assert_eq!(deny, vec!["command(git)".to_string()]);
        let c = args_rules(Agent::Claude, "hi", d, "", "edit", false, &allow, &deny);
        assert!(c.contains(&"Bash(curl:*)".to_string()) && c.contains(&"--disallowedTools".to_string()) && !c.contains(&"Bash(npm:*)".to_string()));
        // defaults when nothing is set, and rules allowed before the lists existed carry over
        let mut old = crate::model::Project::blank("Demo");
        old.settings.insert("ai.allowed".into(), "Bash(npm:*)".into());
        let r = rules(&old, "allow");
        // the defaults always apply (cd and the person's command proxy included), deny still wins
        let (a2, _) = effective_rules(&old, &[]);
        assert!(a2.contains(&"command(cd)".to_string()) && a2.contains(&"command(rtk)".to_string()));
        assert!(r.contains(&"command(flutter)".to_string()) && r.contains(&"command(npm)".to_string()));
        assert!(asks_permission("Could you approve running flutter pub get?"));
        // tool names as the agents report them (Claude, Gemini) all read back to the project operation
        assert_eq!(flutterflow_tool("mcp__fullapp__add_page").as_deref(), Some("add_page"));
        assert_eq!(flutterflow_tool("mcp__flutterflow_ai__add_page").as_deref(), Some("add_page"));
        assert_eq!(flutterflow_tool("flutterflow_ai__insert_widget").as_deref(), Some("insert_widget"));
        assert_eq!(flutterflow_tool("mcp_flutterflow_ai_get_project").as_deref(), Some("get_project"));
        assert!(flutterflow_tool("Bash").is_none() && flutterflow_tool("flutterflow_aix").is_none());
        let l = parse(Agent::Claude, r#"{"type":"assistant","message":{"content":[{"type":"tool_use","name":"mcp__flutterflow_ai__add_page","input":{"name":"Booking"}}]}}"#);
        assert_eq!(l[0].text, "✦ add_page Booking");
    }

    #[test]
    fn agent_edits_the_builder_project() {
        let cur = crate::codegen::kitchen_sink();
        let mut v = serde_json::to_value(&cur).unwrap();
        // the agent adds a page with a minimal widget tree and id 0, as the README says
        v["pages"].as_array_mut().unwrap().push(serde_json::json!({
            "id": 0, "name": "Booking",
            "root": { "id": 0, "kind": "Column", "children": [ { "id": 0, "kind": "Text", "props": { "text": "Book an appointment" } }, { "id": 0, "kind": "Button" } ] }
        }));
        let p = load_agent_project(&v.to_string(), &cur).unwrap();
        assert_eq!(p.pages.len(), cur.pages.len() + 1);
        let pg = p.pages.last().unwrap();
        assert!(pg.id != 0 && pg.route == "/booking" && pg.root.children.len() == 2 && pg.root.children[0].props.text() == "Book an appointment");
        assert!(project_diff(&cur, &p).contains("added Booking"));
        // A project setting is said by name (T7 bench, 9: the bottom bar switched on was only "settings").
        let mut nav = cur.clone();
        nav.show_nav_bar = !cur.show_nav_bar;
        assert_eq!(project_diff(&cur, &nav), format!("show_nav_bar: {} → {}", cur.show_nav_bar, nav.show_nav_bar));
        nav.name = format!("{} 2", cur.name);
        let said = project_diff(&cur, &nav);
        assert!(said.starts_with(&format!("name: {} → {} 2; ", cur.name, cur.name)) && said.contains("show_nav_bar: "), "{said}");
        assert!(crate::codegen::all_files(&p).iter().any(|f| f.path.contains("booking")));
        // unknown widgets are refused with a clear reason, and the project stays as it was
        let mut bad = serde_json::to_value(&cur).unwrap();
        bad["pages"][0]["root"]["kind"] = serde_json::json!("Spaceship");
        assert!(load_agent_project(&bad.to_string(), &cur).unwrap_err().contains("Spaceship"));
    }

    #[test]
    fn live_import_waits_for_a_complete_valid_project() {
        let dir = std::env::temp_dir().join(format!("fullapp-partial-project-{}", crate::model::new_id()));
        let project = crate::model::Project::blank("Partial edit");
        let mut observed = write_project_file(&dir, &project).unwrap();
        let pending = Shared::default();
        std::fs::write(dir.join(PROJECT_FILE), "{\"pages\":[").unwrap();
        assert!(!publish_project(&dir, &project, &mut observed, &pending, false));
        assert!(pending.lock().unwrap().is_none());
        let mut generated = project.clone();
        generated.pages[0].root.children.push(crate::model::Node::new(crate::model::Kind::Text));
        std::fs::write(dir.join(PROJECT_FILE), serde_json::to_string(&generated).unwrap()).unwrap();
        assert!(publish_project(&dir, &project, &mut observed, &pending, false));
        assert_eq!(load_agent_project(pending.lock().unwrap().as_ref().unwrap(), &project).unwrap().pages, generated.pages);
        assert!(!publish_project(&dir, &project, &mut observed, &pending, false));
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// The files of an agent's folder written under the product's earlier name: AGENTS.md has its part found again
    /// by its earlier lines and rewritten (the person's notes kept), Gemini's settings name the server of today.
    #[test]
    fn agent_files_of_the_earlier_name_are_rewritten() {
        let dir = std::env::temp_dir().join(format!("fullapp-earlier-agent-files-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(".gemini")).unwrap();
        std::fs::write(dir.join("AGENTS.md"), format!("Notes before.\n{}\nold text: flowcraft/dsl\n{}\nKeep French labels.\n", OLD_AGENTS_LINES.0, OLD_AGENTS_LINES.1)).unwrap();
        std::fs::write(dir.join(".gemini/settings.json"), r#"{"mcpServers":{"flutterflow_ai":{"command":"/x/flowcraft-studio","args":["--mcp-server","/d"],"trust":true}}}"#).unwrap();
        write_agent_files(&dir, &crate::codegen::Names::STANDARD, "Demo");
        let agents = std::fs::read_to_string(dir.join("AGENTS.md")).unwrap();
        assert!(agents.starts_with(&format!("Notes before.\n{AGENTS_START}\n")) && agents.ends_with(&format!("{AGENTS_END}\nKeep French labels.\n")), "{agents}");
        assert!(!agents.to_lowercase().contains("flowcraft") && agents.contains("fullapp/dsl"), "{agents}");
        let gemini = std::fs::read_to_string(dir.join(".gemini/settings.json")).unwrap();
        assert!(gemini.contains("\"fullapp\"") && !gemini.contains("flutterflow_ai") && !gemini.contains("flowcraft"), "{gemini}");
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// AGENTS.md / CLAUDE.md written before pages were Dart files get the new instructions, the person's notes kept;
    /// FullApp's part, found again by its lines, follows FullApp and nothing else changes.
    #[test]
    fn instructions_follow_fullapp_and_keep_the_persons_notes() {
        let dir = std::env::temp_dir().join(format!("fullapp-instructions-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let exe = std::env::current_exe().unwrap().display().to_string();
        let previous = agents_before_dart("Demo", &exe, "", &crate::widgets::described_kinds());
        std::fs::write(dir.join("AGENTS.md"), format!("{previous}\nKeep French labels.\n")).unwrap();
        std::fs::write(dir.join("CLAUDE.md"), format!("{previous}\nSee also AGENTS.md.\n")).unwrap();
        let written = write_agent_files(&dir, &crate::codegen::Names::STANDARD, "Demo");
        assert!(written.contains(&"AGENTS.md".to_string()) && written.contains(&"CLAUDE.md".to_string()), "{written:?}");
        let agents = std::fs::read_to_string(dir.join("AGENTS.md")).unwrap();
        assert!(agents.starts_with(AGENTS_START) && agents.ends_with(&format!("{AGENTS_END}\n\nKeep French labels.\n")), "{agents}");
        assert!(agents.contains("**Pages and components are Dart files** in `fullapp/dsl/`") && agents.contains("--check-dart fullapp/dsl") && agents.contains("--apply-dart fullapp/dsl") && agents.contains("get_page_dart"));
        assert!(!agents.contains("**Use the `flutterflow_ai` MCP tools**"));
        let block = &agents[..agents.find("\nKeep French labels.").unwrap()];
        for name in ["CLAUDE.md", "GEMINI.md"] {
            assert_eq!(std::fs::read_to_string(dir.join(name)).unwrap(), format!("{block}\nSee also AGENTS.md.\n"), "{name}");
        }
        assert!(write_agent_files(&dir, &crate::codegen::Names::STANDARD, "Demo").is_empty());
        // Notes before FullApp's part stay too when the part is rewritten.
        std::fs::write(dir.join("AGENTS.md"), format!("My notes first.\n{}", agents.replace("apply your edits before you finish", "old words"))).unwrap();
        assert_eq!(write_agent_files(&dir, &crate::codegen::Names::STANDARD, "Demo"), ["AGENTS.md"]);
        assert_eq!(std::fs::read_to_string(dir.join("AGENTS.md")).unwrap(), format!("My notes first.\n{agents}"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn agent_files_written_once() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/test-scratch/ai");
        std::fs::create_dir_all(&dir).unwrap();
        for f in ["AGENTS.md", "CLAUDE.md", ".claude/settings.json"] {
            let p = dir.join(f);
            if p.exists() {
                std::fs::write(&p, "kept").unwrap();
            }
        }
        let _ = std::fs::remove_file(dir.join("GEMINI.md"));
        let first = write_agent_files(&dir, &crate::codegen::Names::STANDARD, "Demo");
        assert!(dir.join("GEMINI.md").exists());
        let again = write_agent_files(&dir, &crate::codegen::Names::STANDARD, "Demo");
        assert!(again.is_empty());
        assert!(first.len() <= 5);
        let settings = std::fs::read_to_string(dir.join(".claude/settings.json")).unwrap();
        assert!(settings == "kept" || serde_json::from_str::<serde_json::Value>(&settings).is_ok());
        // the old slow hook is replaced by the allow list
        std::fs::write(dir.join(".claude/settings.json"), "flutter analyze --no-pub lib 2>&1 | tail -n 20").unwrap();
        write_agent_files(&dir, &crate::codegen::Names::STANDARD, "Demo");
        assert!(std::fs::read_to_string(dir.join(".claude/settings.json")).unwrap().contains("Bash(flutter:*)"));
        let legacy = "# Demo\nThis Flutter app is built in FlowCraft Studio\n- Run the app with `flutter run`.\nProject-specific requirement: keep French labels.\n";
        std::fs::write(dir.join("AGENTS.md"), legacy).unwrap();
        write_agent_files(&dir, &crate::codegen::Names::STANDARD, "Demo");
        let migrated = std::fs::read_to_string(dir.join("AGENTS.md")).unwrap();
        assert!(migrated.contains("keep French labels"));
        assert!(!migrated.contains("- Run the app with `flutter run`."));
        assert!(write_agent_files(&dir, &crate::codegen::Names::STANDARD, "Demo").is_empty());
    }
}

#[cfg(test)]
mod check_tests {
    use super::*;

    fn agent_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("fullapp-check-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn a_misspelt_prop_fails_the_check_and_names_the_right_one() {
        let dir = agent_dir("typo");
        let p = crate::model::Project::blank("Typo");
        write_project_file(&dir, &p).unwrap();
        let file = dir.join(PROJECT_FILE);
        let mut v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        v["pages"][0]["root"]["children"] = serde_json::json!([{ "kind": "Text", "props": { "text": "Hi", "fontsize": 28 } }]);
        std::fs::write(&file, v.to_string()).unwrap();
        let (ok, report) = check_report(&file);
        assert!(!ok, "{report}");
        assert!(report.contains("HomePage › Text #") && report.contains("\"fontsize\" doesn't exist and was ignored; did you mean \"font_size\"?"), "{report}");
    }

    /// The agent's fullapp/project.json is saved in format 2 (compact widgets) and loads back as the same project,
    /// for every test project.
    #[test]
    fn the_agent_project_file_loads_back_the_same() {
        let dir = agent_dir("format2");
        let mut projects = vec![crate::codegen::kitchen_sink()];
        for name in ["tasks", "travel_app"] {
            projects.push(crate::model::project_from_json(&std::fs::read_to_string(format!("golden/projects/{name}.json")).unwrap()).unwrap());
        }
        for p in projects {
            // The project as format 5 keeps it: the kitchen sink is built in memory, with fields of other kinds.
            let p = crate::widgets::own_only_project(&p);
            write_project_file(&dir, &p).unwrap();
            let text = std::fs::read_to_string(dir.join(PROJECT_FILE)).unwrap();
            assert!(text.contains(&format!("\"format_version\": {}", crate::model::PROJECT_FORMAT)) && text == crate::model::project_to_json(&p), "{}", p.name);
            assert!(load_agent_project(&text, &p).unwrap() == p, "{} changed", p.name);
            assert!(crate::model::project_from_json(&text).unwrap() == p, "{} changed", p.name);
            // The check reads it too: nothing new, no field dropped.
            let (ok, report) = check_report(&dir.join(PROJECT_FILE));
            assert!(ok && report.starts_with("OK:"), "{report}");
        }
    }

    /// A turn on a project that can't be exported (here: a data source that no longer exists, as in 5 of the 7
    /// test projects) still prepares the agent's folder: before, the turn stopped at "Couldn't export", so the agent
    /// could never be asked to fix those errors.
    #[test]
    fn a_project_that_cannot_be_exported_still_gets_its_turn() {
        let dir = agent_dir("no-export");
        let p = crate::model::project_from_json(&std::fs::read_to_string("golden/projects/ai_small.json").unwrap()).unwrap();
        let prepared = prepare_turn(&dir, &p, None).unwrap();
        // The turn's message says that lib/ is missing or stale, and why (T7 bench: the agent searched lib/).
        let note = export_note(&prepared.export).expect("a note");
        let prompt = turn_prompt(&p, "Fix the errors", "edit", Some(&note)).unwrap();
        assert!(note.starts_with("Note: FullApp couldn't export the code at the start of this turn (") && note.contains("lib/ and pubspec.yaml are missing or out of date"), "{note}");
        assert!(prompt.contains(&note) && prompt.ends_with("User request\n\nFix the errors"), "{prompt}");
        assert!(!turn_prompt(&p, "x", "edit", None).unwrap().contains("Note: FullApp"));
        let e = prepared.export.err().expect("ai_small doesn't export");
        assert!(e.contains("Collection not set in backend query for Column"), "{e}");
        let text = std::fs::read_to_string(dir.join(PROJECT_FILE)).unwrap();
        assert!(load_agent_project(&text, &p).unwrap() == p);
        let known = std::fs::read_to_string(dir.join(PROJECT_FILE).with_file_name(KNOWN_ISSUES_FILE)).unwrap();
        assert!(known.contains("Collection not set in backend query for Column"), "{known}");
        assert!(dir.join(crate::dsl::workspace::DIR).join("pages").read_dir().unwrap().count() == p.pages.len());
        for f in ["AGENTS.md", "CLAUDE.md", ".claude/settings.json"] {
            assert!(prepared.written.iter().any(|w| w == f) && dir.join(f).exists(), "{f}");
        }
        // The errors are the person's: the check passes, listing them apart.
        let (ok, report) = check_report(&dir.join(PROJECT_FILE));
        assert!(ok && report.contains("Already there before this change"), "{report}");
        // A project that exports gets its code too.
        let dir = agent_dir("export");
        // (online_actions: tasks no longer exports, its customAction1 isn't Dart; nor tiny, whose Conditional has an
        // unset check and whose Navigate To goes nowhere, which FlutterFlow can't generate.)
        let tasks = crate::model::project_from_json(&std::fs::read_to_string("golden/projects/online_actions.json").unwrap()).unwrap();
        let export = prepare_turn(&dir, &tasks, None).unwrap().export;
        assert!(export_note(&export).is_none());
        let export = export.unwrap();
        assert!(export.first && export.files > 0 && dir.join("pubspec.yaml").exists() && dir.join("lib/main.dart").exists());
        assert!(!prepare_turn(&dir, &tasks, None).unwrap().export.unwrap().first);
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(agent_dir("no-export"));
    }

    #[test]
    fn problems_from_before_the_agent_do_not_fail_the_check() {
        let dir = agent_dir("known");
        let mut p = crate::model::Project::blank("Known");
        // An error the person already had: Navigate To without a page.
        p.pages[0].on_load = vec![crate::model::Action::NavigateTo { page: 999 }];
        write_project_file(&dir, &p).unwrap();
        let file = dir.join(PROJECT_FILE);
        let (ok, report) = check_report(&file);
        assert!(ok, "{report}");
        assert!(report.starts_with("OK:") && report.contains("Already there before this change") && report.contains("Navigate action for HomePage set to page that doesn't exist."), "{report}");
        // The same error made by the agent on another page is new: it fails.
        p.pages.push(crate::model::Page::new("Second"));
        p.pages[1].on_load = vec![crate::model::Action::NavigateTo { page: 999 }];
        std::fs::write(&file, crate::model::project_to_json(&p)).unwrap();
        let (ok, report) = check_report(&file);
        assert!(!ok, "{report}");
        assert!(report.contains("- Second: Navigate action for Second set to page that doesn't exist."), "{report}");
    }

    /// The agent's project.json: an old binding under a key its widget doesn't have is a warning from before (the
    /// check passes); one the agent adds is an error of the check.
    #[test]
    fn a_binding_the_widget_lacks_fails_the_check_only_when_added() {
        use crate::bindings::{Binding, Source};
        let dir = agent_dir("binding-keys");
        let mut p = crate::model::Project::blank("Keys");
        p.app_state.push(crate::model::Variable::new("userName", crate::model::VarType::String, "Ann"));
        let mut tile = crate::model::Node::new(crate::model::Kind::ListTile);
        tile.props.bindings.insert("title".into(), Binding::new(Source::AppState, "userName"));
        p.pages[0].root.children.push(tile);
        write_project_file(&dir, &p).unwrap();
        let file = dir.join(PROJECT_FILE);
        let (ok, report) = check_report(&file);
        assert!(ok && report.contains("1 warning already there before this change"), "{report}");
        let mut text = crate::model::Node::new(crate::model::Kind::Text);
        text.props.bindings.insert("title".into(), Binding::new(Source::AppState, "userName"));
        let id = text.id;
        p.pages[0].root.children.push(text);
        std::fs::write(&file, crate::model::project_to_json(&p)).unwrap();
        let (ok, report) = check_report(&file);
        assert!(!ok && report.contains(&format!("- HomePage › Text #{id}: bindings: a Text has no binding 'title', it would do nothing;")), "{report}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A project file that isn't there was said "project.json isn't valid JSON".
    #[test]
    fn a_missing_project_file_is_said_missing() {
        let file = std::env::temp_dir().join(format!("fullapp-missing-{}/nope.json", std::process::id()));
        let (ok, report) = check_report(&file);
        assert!(!ok && report.starts_with("ERROR: can't read ") && report.contains("nope.json"), "{report}");
    }
}

#[cfg(test)]
mod compact_tests {
    use super::*;

    /// A stored photo with the seed a new widget would get, and a StaggeredView with no children left, read back as
    /// they were (the seed was left out and came back as another photo; the children came back as the 6 defaults).
    #[test]
    fn seeded_photos_and_emptied_children_read_back_the_same() {
        use crate::model::{Kind, Node};
        let read_back = |n: &Node| {
            let mut v = compact_node(n);
            fix_node(&mut v, &mut Default::default()).unwrap();
            serde_json::from_value::<Node>(v).unwrap()
        };
        let mut image = Node::new(Kind::Image);
        // The seed a new photo gets comes from the next ids (model::default_photo), and compact_node / fix_node make
        // new widgets to compare with: a photo with one of the next few seeds used to come back as another one.
        for offset in 1..=8 {
            for _ in 0..10 {
                *image.props.image_path_mut() = format!("https://picsum.photos/seed/{}/600", (crate::model::new_id() + offset) % 1000);
                assert!(read_back(&image) == image, "the photo changed (seed offset {offset})");
            }
        }
        let mut empty = Node::new(Kind::StaggeredView);
        empty.children.clear();
        assert!(read_back(&empty) == empty, "the emptied StaggeredView got children back");
    }

    /// A page's root as the agent's views show it, against a new page's root, reads back the same (fix_page_root) for
    /// every page of every test project; a new page's root shows nothing but its id and kind.
    #[test]
    fn page_roots_read_back_the_same_against_a_new_pages_root() {
        let mut projects = vec![crate::codegen::kitchen_sink()];
        for f in std::fs::read_dir("golden/projects").unwrap().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "json")) {
            projects.push(crate::model::project_from_json(&std::fs::read_to_string(f.path()).unwrap()).unwrap());
        }
        let (mut pages, mut quieter) = (0, 0);
        for p in &projects {
            for pg in &p.pages {
                let mut v = compact_page_root(&pg.root);
                if compact_node(&pg.root).pointer("/props/width_mode").is_some() && v.pointer("/props/width_mode").is_none() {
                    quieter += 1;
                }
                fix_page_root(&mut v, &mut Default::default()).unwrap();
                let back: crate::model::Node = serde_json::from_value(v).unwrap();
                assert!(back == pg.root, "{} › {}: the root changed", p.name, pg.name);
                pages += 1;
            }
        }
        assert!(pages >= 47 && quieter >= 40, "{pages} pages, {quieter} without Fill / Fill");
        let fresh = crate::model::Page::new("New");
        let v = compact_page_root(&fresh.root);
        assert_eq!(v.as_object().unwrap().keys().collect::<Vec<_>>(), ["id", "kind"], "{v}");
    }

    /// A new page the agent writes in project.json has a root of its own kind, completed as a new page's root of that
    /// kind (as the Dart reader and add_page do), never from a new page's Column; a page without a root gets the new
    /// page's.
    #[test]
    fn a_new_page_root_is_completed_from_its_own_kind() {
        let base = crate::codegen::kitchen_sink();
        let mut v = serde_json::to_value(&base).unwrap();
        v["pages"].as_array_mut().unwrap().push(serde_json::json!({ "name": "Stacked", "root": { "kind": "Stack", "children": [{ "kind": "Text" }] } }));
        v["pages"].as_array_mut().unwrap().push(serde_json::json!({ "name": "Rootless" }));
        let p = load_agent_project(&v.to_string(), &base).unwrap();
        let stacked = p.pages.iter().find(|pg| pg.name == "Stacked").unwrap();
        let expected: crate::model::Node = serde_json::from_value(crate::storage::page_root_template(crate::model::Kind::Stack)).unwrap();
        assert!(stacked.root.props == expected.props, "{}", compact_node(&stacked.root));
        assert!(stacked.root.children[0].props == crate::widgets::template(crate::model::Kind::Text).props);
        let rootless = p.pages.iter().find(|pg| pg.name == "Rootless").unwrap();
        assert!(rootless.root.kind == crate::model::Kind::Column && rootless.root.props == crate::model::Page::new("Rootless").root.props);
    }

    /// Every widget of every test project comes back the same after compact_node → fix_node.
    #[test]
    fn compact_widgets_read_back_the_same() {
        let mut projects = vec![crate::codegen::kitchen_sink()];
        for f in std::fs::read_dir("golden/projects").unwrap().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "json")) {
            projects.push(crate::model::project_from_json(&std::fs::read_to_string(f.path()).unwrap()).unwrap());
        }
        let (mut full, mut short) = (0, 0);
        for p in &projects {
            for root in p.pages.iter().map(|pg| &pg.root).chain(p.components.iter().map(|c| &c.root)) {
                let mut v = compact_node(root);
                short += v.to_string().len();
                full += serde_json::to_string(root).unwrap().len();
                fix_node(&mut v, &mut Default::default()).unwrap();
                let back: crate::model::Node = serde_json::from_value(v).unwrap();
                assert!(back == *root, "{}: {:?} #{} changed", p.name, root.kind, root.id);
            }
        }
        // The point of it: far less to read.
        assert!(short * 10 < full, "{short} vs {full}");
    }

    /// Icon, IconButton, ToggleIcon and Badge with their registry props changed (a % size, an off icon left empty,
    /// a hidden badge at the start…) come back the same.
    #[test]
    fn icon_widgets_with_their_props_read_back_the_same() {
        use crate::model::{ColorRef, Kind, Node};
        let mut icon = Node::new(Kind::Icon);
        *icon.props.icon_mut() = "fa:house".into();
        *icon.props.color_mut() = ColorRef::None;
        let mut button = Node::new(Kind::IconButton);
        button.props.width = 20.0;
        button.props.spec.insert("width_unit".into(), "%".into());
        button.props.spec.insert("other".into(), "kept".into());
        button.props.button_mut().hover_style = true;
        button.props.button_mut().hover_text_color = ColorRef::Custom([1, 2, 3, 4]);
        button.props.button_mut().font_weight = 700;
        let mut toggle = Node::new(Kind::ToggleIcon);
        toggle.props.form_mut().off_icon = String::new();
        toggle.props.form_mut().off_icon_size = Some(18.5);
        *toggle.props.checked_mut() = true;
        let mut badge = Node::new(Kind::Badge);
        badge.props.form_mut().show_badge = false;
        badge.props.form_mut().badge_start = true;
        badge.props.form_mut().badge_padding = [4.0, 2.0, 4.0, 2.0];
        *badge.props.text_overflow_mut() = Some(crate::model::TextOverflowMode::Fade);
        badge.children.push(Node::new(Kind::Text));
        for n in [icon, button, toggle, badge] {
            let mut v = compact_node(&n);
            fix_node(&mut v, &mut Default::default()).unwrap();
            let back: crate::model::Node = serde_json::from_value(v).unwrap();
            assert!(back == crate::widgets::own_only(&n), "{:?} changed:
{}", n.kind, crate::widgets::node_diff(&back, &crate::widgets::own_only(&n)));
        }
    }

    /// Checkbox, CheckboxListTile, Switch and SwitchListTile with their registry props changed (a density, the
    /// disabled colours, an unset inactive colour, each corner or all of them, no padding, the title and subtitle
    /// looks, the platform) and other fields of the same stored structs come back the same.
    #[test]
    fn form_toggles_with_their_props_read_back_the_same() {
        use crate::model::{ColorRef, Kind, Node, TextAlignment, TextOverflowMode};
        let bind = |n: &mut Node, key: &str, ty: &str| {
            n.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": ty })).unwrap());
        };
        let mut check = Node::new(Kind::Checkbox);
        *check.props.checked_mut() = false;
        *check.props.color_mut() = ColorRef::Custom([1, 2, 3, 4]);
        check.props.form_mut().check_radius = 6.5;
        check.props.form_mut().circular_check = true;
        check.props.form_mut().density = "Standard".into();
        check.props.form_mut().disable_options = true;
        check.props.form_mut().disable_preview = true;
        check.props.form_mut().disabled_colors[0] = ColorRef::theme("Alternate");
        check.props.form_mut().step = Some(2.0);
        bind(&mut check, "disabled", "Boolean");
        bind(&mut check, "radius", "Double");
        let mut tile = Node::new(Kind::CheckboxListTile);
        tile.props.label_mut().clear();
        *tile.props.fill_mut() = ColorRef::None;
        tile.props.list_tile_mut().radius = Some([4.0, 8.0, 12.0, 16.0]);
        tile.props.list_tile_mut().content_padding = None;
        tile.props.list_tile_mut().leading = true;
        tile.props.list_tile_mut().dense = true;
        tile.props.list_tile_mut().title.align = TextAlignment::Justify;
        tile.props.list_tile_mut().title.overflow = Some(TextOverflowMode::Visible);
        tile.props.list_tile_mut().title.shadows = vec![[1.0, 2.0, 3.5]];
        tile.props.list_tile_mut().subtitle.color = ColorRef::None;
        tile.props.list_tile_mut().subtitle.weight = 300;
        tile.props.form_mut().check_border_color = ColorRef::None;
        bind(&mut tile, "title_text_color", "Color");
        let mut switch = Node::new(Kind::Switch);
        switch.props.form_mut().platform_android = true;
        switch.props.form_mut().inactive_thumb_color = ColorRef::None;
        switch.props.form_mut().disable_options = true;
        switch.props.form_mut().disabled_colors = [ColorRef::theme("Alternate"), ColorRef::None, ColorRef::Custom([4, 5, 6, 255]), ColorRef::theme("Primary")];
        let mut switch_tile = Node::new(Kind::SwitchListTile);
        *switch_tile.props.checked_mut() = false;
        switch_tile.props.list_tile_mut().radius = Some([12.0; 4]);
        switch_tile.props.list_tile_mut().content_padding = Some([16.0, 0.0, 16.0, 0.0]);
        switch_tile.props.list_tile_mut().subtitle.italic = true;
        switch_tile.props.list_tile_mut().subtitle.style = "Body Small".into();
        switch_tile.props.form_mut().inactive_track_color = ColorRef::theme("Alternate");
        switch_tile.props.form_mut().disabled_colors[3] = ColorRef::theme("Secondary Text");
        let mut zero = Node::new(Kind::SwitchListTile);
        zero.props.list_tile_mut().radius = Some([0.0; 4]);
        for n in [check, tile, switch, switch_tile, zero] {
            let mut v = compact_node(&n);
            fix_node(&mut v, &mut Default::default()).unwrap();
            let back: crate::model::Node = serde_json::from_value(v).unwrap();
            assert!(back == crate::widgets::own_only(&n), "{:?} changed:
{}", n.kind, crate::widgets::node_diff(&back, &crate::widgets::own_only(&n)));
        }
    }

    /// ListTile, SlidableListTile and SlidableActionWidget with their registry props changed (Border Radius apart from
    /// the corners, corners never set or all the same, no padding, an empty leading icon, no trailing icon or colour,
    /// a ListTile made slidable keeping its own props, an action without icon or colour) come back the same.
    #[test]
    fn list_tiles_with_their_props_read_back_the_same() {
        use crate::model::{ColorRef, Kind, Node, TextAlignment};
        let bind = |n: &mut Node, key: &str, ty: &str| {
            n.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": ty })).unwrap());
        };
        let mut tile = Node::new(Kind::ListTile);
        *tile.props.radius_mut() = 5.0;
        tile.props.list_tile_mut().radius = Some([4.0, 8.0, 12.0, 16.0]);
        tile.props.list_tile_mut().content_padding = Some([16.0, 4.0, 8.0, 2.0]);
        tile.props.list_tile_mut().dense = true;
        tile.props.list_tile_mut().leading = true;
        tile.props.list_tile_mut().title.align = TextAlignment::End;
        tile.props.spec.insert("leading_icon".into(), "home".into());
        *tile.props.icon_size_mut() = 0.0;
        *tile.props.color_mut() = ColorRef::None;
        *tile.props.fill_mut() = ColorRef::Custom([1, 2, 3, 4]);
        bind(&mut tile, "leading_icon", "String");
        bind(&mut tile, "radius_tl", "Double");
        let mut same = Node::new(Kind::ListTile);
        same.props.list_tile_mut().radius = Some([8.0; 4]);
        same.props.icon_mut().clear();
        same.props.label_mut().clear();
        same.props.spec.insert("leading_icon".into(), String::new());
        let mut slidable = Node::new(Kind::SlidableListTile);
        slidable.props.list_tile_mut().title.style = "Headline Small".into();
        slidable.props.list_tile_mut().subtitle.style = "Body Small".into();
        slidable.props.list_tile_mut().dense = true;
        *slidable.props.icon_mut() = "arrow_forward_ios".into();
        *slidable.props.fill_mut() = ColorRef::None;
        *slidable.props.radius_mut() = 12.0;
        slidable.children[0].props.icon_mut().clear();
        *slidable.children[0].props.color_mut() = ColorRef::None;
        *slidable.children[0].props.text_mut() = "Archive".into();
        let mut made = Node::new(Kind::ListTile);
        made.kind = Kind::SlidableListTile;
        made.children = vec![Node::new(Kind::SlidableActionWidget)];
        made.props.list_tile_mut().content_padding = Some([1.0; 4]);
        for n in [tile, same, slidable, made] {
            let mut v = compact_node(&n);
            fix_node(&mut v, &mut Default::default()).unwrap();
            let back: crate::model::Node = serde_json::from_value(v).unwrap();
            assert!(back == crate::widgets::own_only(&n), "{:?} changed:
{}", n.kind, crate::widgets::node_diff(&back, &crate::widgets::own_only(&n)));
        }
    }

    /// ListViews with their registry props changed (a component separator with one size, no spacing, Start / End
    /// Spacing, a custom drag handle, Start at End, the Empty List Widget unset, a component or an image, sizes and
    /// centre), their Additional Properties fields and a variable on the spacing, come back the same.
    #[test]
    fn list_views_with_their_props_read_back_the_same() {
        use crate::model::{DragHandle, Kind, Node, SeparatorType, VarType};
        let mut separated = Node::new(Kind::ListView);
        separated.props.list_view_mut().separator = SeparatorType::Component;
        separated.props.list_view_mut().separator_component = 77;
        separated.props.list_view_mut().separator_height = Some(12.0);
        separated.props.list_view_mut().apply_to_start_end = true;
        *separated.props.spacing_mut() = 0.0;
        separated.children.push(Node::new(Kind::Text));
        let mut reorderable = Node::new(Kind::ListView);
        reorderable.props.list_view_mut().reorderable = true;
        reorderable.props.list_view_mut().drag_handle = DragHandle::Custom;
        reorderable.props.list_view_mut().drag_component = 78;
        reorderable.props.list_view_mut().start_at_end = true;
        reorderable.props.list_view_mut().start_spacing = Some(4.5);
        reorderable.props.list_view_mut().end_spacing = Some(0.0);
        reorderable.inspector.widget_fields.insert("scrollDirection".into(), crate::bindings::Input::literal(VarType::String, "horizontal"));
        reorderable.inspector.widget_fields.insert("shrinkWrap".into(), crate::bindings::Input::literal(VarType::Boolean, "false"));
        reorderable.props.bindings.insert("spacing".into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": "Double" })).unwrap());
        let mut component = Node::new(Kind::ListView);
        component.props.list_view_mut().show_empty = true;
        component.props.list_view_mut().empty_kind = "Component".into();
        component.props.list_view_mut().empty_component = 79;
        component.props.list_view_mut().empty_width = Some(200.0);
        component.props.list_view_mut().empty_center = true;
        let mut image = Node::new(Kind::ListView);
        image.props.list_view_mut().show_empty = true;
        image.props.list_view_mut().empty_kind = "Image".into();
        image.props.list_view_mut().empty_image = "assets/images/empty.png".into();
        image.props.list_view_mut().empty_view_in_builder = true;
        image.props.list_view_mut().empty_height = Some(80.0);
        let mut unset = Node::new(Kind::ListView);
        unset.props.list_view_mut().show_empty = true;
        unset.props.list_view_mut().separator = SeparatorType::Component;
        for n in [separated, reorderable, component, image, unset] {
            let mut v = compact_node(&n);
            fix_node(&mut v, &mut Default::default()).unwrap();
            let back: crate::model::Node = serde_json::from_value(v).unwrap();
            assert!(back == crate::widgets::own_only(&n), "{:?} changed:
{}", n.kind, crate::widgets::node_diff(&back, &crate::widgets::own_only(&n)));
        }
    }

    /// GridViews and StaggeredViews with their registry props changed (columns, spacings, aspect ratio, Start / End
    /// Spacing, a column count of 0 as an agent may write it), a GridView's Additional Properties fields and variables
    /// on its numbers, a StaggeredView's spec entries in every form the panel writes (on, off, back to the default)
    /// next to another spec entry, come back the same.
    #[test]
    fn grids_with_their_props_read_back_the_same() {
        use crate::model::{Kind, Node, VarType};
        let bind = |n: &mut Node, key: &str, ty: &str| { n.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": ty })).unwrap()); };
        let mut grid = Node::new(Kind::GridView);
        *grid.props.columns_mut() = 3;
        *grid.props.spacing_mut() = 4.5;
        grid.props.form_mut().main_spacing = Some(6.0);
        *grid.props.aspect_mut() = 1.25;
        grid.props.list_view_mut().start_spacing = Some(16.0);
        grid.props.list_view_mut().end_spacing = Some(0.0);
        grid.inspector.widget_fields.insert("scrollDirection".into(), crate::bindings::Input::literal(VarType::String, "horizontal"));
        grid.inspector.widget_fields.insert("shrinkWrap".into(), crate::bindings::Input::literal(VarType::Boolean, "false"));
        grid.inspector.widget_fields.insert("physics".into(), crate::bindings::Input::literal(VarType::String, "BouncingScrollPhysics"));
        grid.children.push(Node::new(Kind::Text));
        let mut bound = Node::new(Kind::GridView);
        bind(&mut bound, "columns", "Integer");
        bind(&mut bound, "aspect", "Double");
        bind(&mut bound, "scroll_horizontal", "Boolean");
        *bound.props.columns_mut() = 0;
        bound.props.form_mut().main_spacing = Some(0.0);
        let mut staggered = Node::new(Kind::StaggeredView);
        crate::extra::defaults(Kind::StaggeredView, &mut staggered.props);
        *staggered.props.columns_mut() = 4;
        *staggered.props.spacing_mut() = 0.0;
        staggered.props.list_view_mut().end_spacing = Some(12.5);
        staggered.props.spec.insert("shrink_wrap".into(), "true".into());
        staggered.props.spec.insert("scrollable".into(), "false".into());
        staggered.props.spec.insert("active_page".into(), "1".into());
        let mut written_back = Node::new(Kind::StaggeredView);
        written_back.props.spec.insert("shrink_wrap".into(), "false".into());
        written_back.props.spec.insert("scrollable".into(), "true".into());
        bind(&mut written_back, "cross_axis_spacing", "Double");
        bind(&mut written_back, "main_axis_spacing", "Double");
        let mut unset = Node::new(Kind::StaggeredView);
        unset.props.form_mut().main_spacing = None;
        unset.props.list_view_mut().start_spacing = Some(3.0);
        for n in [grid, bound, staggered, written_back, unset] {
            let mut v = compact_node(&n);
            fix_node(&mut v, &mut Default::default()).unwrap();
            let back: crate::model::Node = serde_json::from_value(v).unwrap();
            assert!(back == crate::widgets::own_only(&n), "{:?} changed:
{}", n.kind, crate::widgets::node_diff(&back, &crate::widgets::own_only(&n)));
        }
    }

    /// PaginatedDataTable, DataTableHeader and DataTable with their registry props changed (every setting of the
    /// table, each size form with its unit: px, %, ∞, ∞ in %, the PX | % switch on an unset size; a header with a
    /// width kept while auto, fixed, fill; labels and a row count), their children and another spec entry, come back
    /// the same.
    #[test]
    fn data_tables_with_their_props_read_back_the_same() {
        use crate::model::{ColorRef, Kind, Node, SizeMode};
        let bind = |n: &mut Node, key: &str, ty: &str| { n.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": ty })).unwrap()); };
        let mut table = Node::new(Kind::PaginatedDataTable);
        {
            let t = table.props.data_table_mut();
            t.num_rows = Some(30);
            t.builder_rows = 7;
            t.builder_columns = Some(2);
            t.paginated = false;
            t.selectable = true;
            t.rebuild_on_select = true;
            t.hide_paginator = true;
            t.show_first_last = true;
            t.table_width = Some(640.5);
            t.table_height = Some(40.0);
            t.min_width = Some(f32::INFINITY);
            t.heading_row_height = 0.1;
            t.data_row_height = 52.0;
            t.column_spacing = 0.0;
            t.heading_row_color = ColorRef::None;
            t.row_color = ColorRef::Custom([1, 2, 3, 4]);
            t.alternate_row_color = ColorRef::Custom([10, 20, 30, 255]);
            t.sort_icon_color = ColorRef::theme("Error");
            t.border_radius = 3.5;
            t.add_horizontal_dividers = false;
            t.horizontal_divider_color = ColorRef::None;
            t.horizontal_divider_thickness = 0.25;
            t.add_bottom_divider = true;
            t.hide_default_dividers = false;
            t.add_vertical_dividers = true;
            t.vertical_divider_color = ColorRef::theme("Alternate");
            t.vertical_divider_thickness = 3.0;
            t.checkbox_selected_fill = ColorRef::theme("Primary");
            t.checkbox_unselected_fill = ColorRef::None;
            t.checkbox_unselected_border = ColorRef::Custom([0, 0, 0, 0]);
            t.checkbox_selected_border = ColorRef::Custom([255, 255, 255, 255]);
            t.checkbox_check = ColorRef::theme("Info");
        }
        table.props.spec.insert("table_height_unit".into(), "%".into());
        table.props.spec.insert("other".into(), "kept".into());
        bind(&mut table, "num_columns", "Integer");
        *table.children[0].props.sortable_mut() = true;
        table.children[1].props.width_mode = SizeMode::Fixed;
        table.children[1].props.width = 88.5;
        table.children[2].props.width = 140.0;
        let mut odd_sizes = Node::new(Kind::PaginatedDataTable);
        odd_sizes.props.data_table_mut().table_width = Some(f32::INFINITY);
        odd_sizes.props.spec.insert("table_width_unit".into(), "%".into());
        odd_sizes.props.spec.insert("min_width_unit".into(), "%".into());
        odd_sizes.props.data_table_mut().table_height = Some(f32::INFINITY);
        let mut fill_header = Node::new(Kind::DataTableHeader);
        fill_header.props.width_mode = SizeMode::Fill;
        let mut data_table = Node::new(Kind::DataTable);
        *data_table.props.options_mut() = vec!["A".into(), String::new()];
        *data_table.props.columns_mut() = 0;
        bind(&mut data_table, "columns", "Integer");
        let mut bare = Node::new(Kind::DataTable);
        bare.props.options_mut().clear();
        for n in [table, odd_sizes, fill_header, data_table, bare] {
            let mut v = compact_node(&n);
            fix_node(&mut v, &mut Default::default()).unwrap();
            let back: crate::model::Node = serde_json::from_value(v).unwrap();
            assert!(back == crate::widgets::own_only(&n), "{:?} changed:
{}", n.kind, crate::widgets::node_diff(&back, &crate::widgets::own_only(&n)));
        }
    }

    /// TabBar and Tab with their registry props changed (every bar setting, both label styles with what the panel
    /// doesn't show, the button styles, variables on the ⚙ rows, the editor's active tab left out; a tab's icon,
    /// colour, Align Horizontally and margin), and a bar of other button settings and a tab without an icon, come back
    /// the same.
    #[test]
    fn tab_bars_with_their_props_read_back_the_same() {
        use crate::model::{ColorRef, Kind, Node, TabBarStyle, TextAlignment, TextOverflowMode};
        let bind = |n: &mut Node, key: &str, ty: &str| { n.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": ty })).unwrap()); };
        let mut bar = Node::new(Kind::TabBar);
        {
            let p = &mut bar.props;
            *p.color_mut() = ColorRef::Custom([1, 2, 3, 4]);
            *p.style_mut() = "Body Large".into();
            p.button_mut().font_family = "Inter".into();
            p.button_mut().font_weight = 0;
            *p.bold_mut() = true;
            *p.font_size_mut() = 17.5;
            p.button_mut().line_height = 1.25;
            p.button_mut().letter_spacing = -0.5;
            *p.text_align_mut() = TextAlignment::Justify;
            p.button_mut().text_shadows = vec![[1.0, -2.0, 0.5]];
            *p.text_overflow_mut() = Some(TextOverflowMode::Visible);
            *p.italic_mut() = true;
            *p.underline_mut() = true;
            p.button_mut().strikethrough = true;
            p.button_mut().hover_style = true;
            let t = p.tab_bar_mut();
            t.style = TabBarStyle::ToggleButton;
            t.unselected_label_color = ColorRef::None;
            t.custom_unselected_style = false;
            t.unselected_style = String::new();
            t.unselected_family = "Roboto".into();
            t.unselected_weight = 900;
            t.unselected_size = 0.5;
            t.unselected_line_height = 2.0;
            t.unselected_letter_spacing = 0.125;
            t.unselected_align = TextAlignment::Center;
            t.unselected_shadows = vec![[0.0, 0.0, 0.0], [3.0, 3.0, 9.0]];
            t.unselected_overflow = Some(TextOverflowMode::Clip);
            t.label_padding = Some([0.0, 1.5, 0.0, 1.5]);
            t.indicator_color = ColorRef::theme("Error");
            t.indicator_weight = 0.75;
            t.fill_color = ColorRef::None;
            t.idle_fill_color = ColorRef::Custom([0, 0, 0, 0]);
            t.border_color = ColorRef::theme("Info");
            t.idle_border_color = ColorRef::Custom([255, 255, 255, 255]);
            t.border_width = 0.0;
            t.border_radius = 99.5;
            t.elevation = 4.0;
            t.button_margin = [0.0; 4];
            t.padding = [1.0, 2.0, 3.0, 4.0];
            t.initial_index = 5;
            t.at_bottom = true;
            t.scrollable = true;
            t.alignment = -1.0;
            t.prevent_swipe = true;
            t.keep_alive = true;
        }
        bar.props.spec.insert("other".into(), "kept".into());
        for (key, ty) in [("color", "Color"), ("unselected_size", "Double"), ("initial_tab_index", "Integer"), ("prevent_swipe", "Boolean")] {
            bind(&mut bar, key, ty);
        }
        *bar.children[0].props.icon_mut() = "home".into();
        *bar.children[0].props.icon_size_mut() = 30.5;
        *bar.children[0].props.color_mut() = ColorRef::theme("Primary");
        *bar.children[0].props.icon_inline_mut() = true;
        bar.children[0].props.padding = [0.0, 0.0, 8.0, 0.0];
        bind(&mut bar.children[0], "text", "String");
        bar.children[2].props.text_mut().clear();
        let mut button = Node::new(Kind::TabBar);
        button.props.tab_bar_mut().style = TabBarStyle::Button;
        button.props.tab_bar_mut().alignment = 0.5;
        button.props.tab_bar_mut().label_padding = Some([0.0; 4]);
        let mut tab = Node::new(Kind::Tab);
        *tab.props.icon_size_mut() = 0.0;
        *tab.props.color_mut() = ColorRef::Custom([9, 8, 7, 6]);
        for n in [bar, button, tab] {
            let mut v = compact_node(&n);
            fix_node(&mut v, &mut Default::default()).unwrap();
            let back: crate::model::Node = serde_json::from_value(v).unwrap();
            assert!(back == crate::widgets::own_only(&n), "{:?} changed:
{}", n.kind, crate::widgets::node_diff(&back, &crate::widgets::own_only(&n)));
        }
        // The editor's active tab isn't saved, and isn't the agent's either.
        let mut active = Node::new(Kind::TabBar);
        active.props.tab_bar_mut().active = 2;
        assert!(!compact_node(&active)["props"].as_object().is_some_and(|o| o.contains_key("tab_bar")));
    }

    /// PageView, Carousel, Expandable and StickyHeader with their registry props changed (an indicator off the grid,
    /// an active page, the negated switches), their spec entries in every form the panel writes (switched off, emptied,
    /// "Unset" colours, typed "20.0") with another spec entry and their variables, come back the same.
    #[test]
    fn navigation_widgets_with_their_props_read_back_the_same() {
        use crate::model::{ColorRef, Kind, Node, SizeMode};
        let bind = |n: &mut Node, key: &str, ty: &str| { n.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": ty })).unwrap()); };
        let mut view = Node::new(Kind::PageView);
        {
            let v = view.props.page_view_mut();
            v.vertical = true;
            v.allow_swipe = false;
            v.keep_alive = true;
            v.update_on_swipe = true;
            v.margin = [0.0; 4];
            v.initial_index = 4;
            v.show_indicator = false;
            v.indicator_x = 0.5;
            v.indicator_y = -0.25;
            v.indicator_padding = [1.5, 0.0, 0.0, 2.0];
            v.active_color = ColorRef::None;
            v.inactive_color = ColorRef::Custom([1, 2, 3, 4]);
            v.dot_width = 0.1;
            v.dot_height = 16.0;
            v.expansion_factor = 2.5;
            v.spacing = 0.0;
            v.radius = 99.0;
            v.outline = true;
        }
        view.props.width_mode = SizeMode::Fixed;
        view.props.spec.insert("width_unit".into(), "%".into());
        view.props.spec.insert("active_page".into(), "2".into());
        view.props.spec.insert("other".into(), "kept".into());
        for (key, ty) in [("initial_page_index", "Integer"), ("indicator_active", "Color"), ("dot_radius", "Double"), ("width", "Double")] {
            bind(&mut view, key, ty);
        }
        let mut grid_view = Node::new(Kind::PageView);
        grid_view.props.page_view_mut().indicator_x = 1.0;
        grid_view.props.page_view_mut().indicator_y = 0.0;
        grid_view.props.spec.insert("active_page".into(), "".into());
        let mut carousel = Node::new(Kind::Carousel);
        {
            let c = carousel.props.carousel_mut();
            c.vertical = true;
            c.initial_index = 0;
            c.loop_items = false;
            c.center_items = true;
            c.viewport_fraction = 1.0;
            c.shrink_factor = 0.0;
            c.auto_play = true;
            c.auto_play_duration_ms = 0;
            c.auto_play_delay_ms = 12345;
            c.replay = true;
        }
        carousel.props.spec.insert("active_page".into(), "1".into());
        for (key, ty) in [("center_items", "Boolean"), ("auto_play_delay", "Integer")] {
            bind(&mut carousel, key, ty);
        }
        let mut expandable = Node::new(Kind::Expandable);
        *expandable.props.text_mut() = String::new();
        for (key, value) in [("view", "Expanded"), ("initial", "true"), ("tap_header", "false"), ("tap_expand", "true"), ("tap_collapse", "false"), ("background", ""),
            ("header_align", "End"), ("has_icon", "false"), ("collapsed_icon", "add"), ("expanded_icon", ""), ("icon_size", "20.0"), ("icon_color", "Primary"), ("other", "kept")] {
            expandable.props.spec.insert(key.into(), value.into());
        }
        for (key, ty) in [("text", "String"), ("initial", "Boolean"), ("icon_color", "Color")] {
            bind(&mut expandable, key, ty);
        }
        let mut odd = Node::new(Kind::Expandable);
        odd.props.spec.insert("header_align".into(), "Center".into());
        odd.props.spec.insert("icon_color".into(), "#e53935ff".into());
        let mut sticky = Node::new(Kind::StickyHeader);
        sticky.props.spec.insert("overlap".into(), "true".into());
        bind(&mut sticky, "overlap", "Boolean");
        let mut off = Node::new(Kind::StickyHeader);
        off.props.spec.insert("overlap".into(), "false".into());
        for n in [view, grid_view, carousel, expandable, odd, sticky, off] {
            let mut v = compact_node(&n);
            fix_node(&mut v, &mut Default::default()).unwrap();
            let back: crate::model::Node = serde_json::from_value(v).unwrap();
            assert!(back == crate::widgets::own_only(&n), "{:?} changed:
{}", n.kind, crate::widgets::node_diff(&back, &crate::widgets::own_only(&n)));
        }
    }

    /// ProgressBar, Timer, Tooltip, AspectRatio, Blur and Transform with their registry props changed (a diameter in %,
    /// odd times in seconds, spec entries in every form the panel writes, an old Scale value) and
    /// another spec entry, come back the same.
    #[test]
    fn specialised_a_widgets_with_their_props_read_back_the_same() {
        use crate::model::{ColorRef, Kind, Node, SizeMode};
        let bind = |n: &mut Node, key: &str, ty: &str| { n.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": ty })).unwrap()); };
        let mut nodes = vec![];
        let mut bar = Node::new(Kind::ProgressBar);
        *bar.props.value_mut() = 0.123;
        *bar.props.circular_mut() = false;
        bar.props.form_mut().diameter = 33.3;
        bar.props.spec.insert("diameter_unit".into(), "%".into());
        bar.props.spec.insert("other".into(), "kept".into());
        bar.props.height = 0.0;
        bar.props.form_mut().start_angle = Some(-45.5);
        bar.props.form_mut().animate = false;
        *bar.props.color_mut() = ColorRef::None;
        *bar.props.fill_mut() = ColorRef::Custom([1, 2, 3, 4]);
        bar.props.text_mut().clear();
        bar.props.style_mut().clear();
        bar.props.button_mut().font_weight = 900;
        *bar.props.italic_mut() = true;
        bar.props.width_mode = SizeMode::Fixed;
        bar.props.width = 180.0;
        for (key, ty) in [("value", "Double"), ("diameter", "Double"), ("color", "Color"), ("animate", "Boolean")] {
            bind(&mut bar, key, ty);
        }
        nodes.push(bar);
        let mut circular = Node::new(Kind::ProgressBar);
        circular.props.form_mut().diameter = 0.0;
        circular.props.form_mut().start_angle = Some(0.0);
        nodes.push(circular);
        for seconds in [0.1f32, 1.2345, 90.5, 0.0, 33.333] {
            let mut timer = Node::new(Kind::Timer);
            *timer.props.value_mut() = seconds;
            timer.props.form_mut().count_up = true;
            timer.props.form_mut().timer_format = "hh:mm".into();
            timer.props.form_mut().update_interval_ms = 12.5;
            *timer.props.font_size_mut() = 21.0;
            timer.props.button_mut().text_shadows = vec![[1.0, 2.0, 3.0]];
            nodes.push(timer);
        }
        let mut tooltip = Node::new(Kind::Tooltip);
        *tooltip.props.text_mut() = String::new();
        tooltip.props.form_mut().tooltip_trigger = "Manual".into();
        tooltip.props.form_mut().prefer_above = true;
        for (key, value) in [("focus", "false"), ("tail_w", "30.0"), ("tail_l", ""), ("background", ""), ("offset", "6"), ("radius", "4.5"), ("elevation", "2"), ("wait", ""),
            ("show", "3000"), ("other", "kept")] {
            tooltip.props.spec.insert(key.into(), value.into());
        }
        for (key, ty) in [("text", "String"), ("background", "Color"), ("wait", "Double")] {
            bind(&mut tooltip, key, ty);
        }
        nodes.push(tooltip);
        let mut long_press = Node::new(Kind::Tooltip);
        long_press.props.form_mut().tooltip_trigger = "Long Press".into();
        long_press.props.spec.insert("background".into(), "#e53935ff".into());
        nodes.push(long_press);
        let mut ratio = Node::new(Kind::AspectRatio);
        *ratio.props.aspect_mut() = 16.0 / 9.0;
        ratio.props.spec.insert("ratio".into(), "16:9".into());
        bind(&mut ratio, "aspect", "Double");
        nodes.push(ratio);
        let mut blur = Node::new(Kind::Blur);
        *blur.props.value_mut() = 0.0;
        blur.props.form_mut().sigma_y = Some(7.5);
        blur.props.form_mut().apply_blur = false;
        blur.props.form_mut().backdrop = true;
        *blur.props.radius_mut() = 0.0;
        *blur.props.fill_mut() = ColorRef::None;
        nodes.push(blur);
        let mut transform = Node::new(Kind::Transform);
        *transform.props.value_mut() = 2.0;
        for (key, value) in [("type", "Translate"), ("rotate", "45"), ("scale", ""), ("dx", "12.0"), ("dy", "-4"), ("origin", "Top Left"), ("animate", "true"), ("other", "kept")] {
            transform.props.spec.insert(key.into(), value.into());
        }
        bind(&mut transform, "dx", "Double");
        nodes.push(transform);
        let mut odd = Node::new(Kind::Transform);
        *odd.props.value_mut() = 0.0;
        odd.props.spec.insert("type".into(), "Scale".into());
        odd.props.spec.insert("origin".into(), "Center".into());
        odd.props.spec.insert("animate".into(), "false".into());
        nodes.push(odd);
        for n in nodes {
            let mut v = compact_node(&n);
            fix_node(&mut v, &mut Default::default()).unwrap();
            let back: crate::model::Node = serde_json::from_value(v).unwrap();
            assert!(back == crate::widgets::own_only(&n), "{:?} changed:
{}", n.kind, crate::widgets::node_diff(&back, &crate::widgets::own_only(&n)));
        }
    }

    /// Charts with their registry props changed (spec entries in every form the panel writes: switched off, emptied, typed
    /// "40.0", "Unset" colours, sizes in % and ∞, series 2 and 3 with some entries, a gap and stale entries, numbered keys
    /// that aren't series), an old chart's hint and options, the stored fields no row shows,
    /// bindings (a Data Source list, a series' colour) and another spec entry, come back the same.
    #[test]
    fn charts_with_their_props_read_back_the_same() {
        use crate::model::{ColorRef, Kind, Node};
        let bind = |n: &mut Node, key: &str, ty: &str| { n.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": ty })).unwrap()); };
        let with = |entries: &[(&str, &str)]| {
            let mut n = Node::new(Kind::Chart);
            for (key, value) in entries { n.props.spec.insert((*key).into(), (*value).into()); }
            n
        };
        let mut nodes = vec![];
        nodes.push(with(&[("type", "Bar"), ("values", "3, 7, 4"), ("legend", "It's"), ("color", "#123456ff"), ("thickness", "3.0"), ("curved", "false"),
            ("overshoot", "true"), ("dashed", "true"), ("dots", "true"), ("fill_below", "false"), ("fill", "Tertiary"), ("series", "3"), ("values@1", "1, 2"),
            ("legend@1", "B"), ("color@1", "Secondary"), ("thickness@1", "4"), ("curved@1", "false"), ("overshoot@1", "true"), ("dashed@1", "true"), ("dots@1", "true"),
            ("fill_below@1", "false"), ("fill@1", ""), ("color@2", "#00ff00ff"), ("w", "80"), ("w_unit", "%"), ("h", "inf"), ("legend_on", "true"),
            ("background", ""), ("grid", "true"), ("border", "true"), ("tooltip", "true"), ("min_x", "0"), ("min_y", ""), ("max_x", "10.0"), ("max_y", "-1.5"),
            ("other", "kept")]));
        let axes: Vec<(String, String)> = ["x", "y"].iter().flat_map(|a| [("title", "Month"), ("title_style", "Title Small"), ("title_family", "Primary Family"),
            ("title_weight", "700 - Bold"), ("title_size", "16.0"), ("title_color", "Primary"), ("title_align", "Right"), ("title_shadows", "2,2,4;1,1,0"),
            ("title_overflow", "Ellipsis"), ("labels", "true"), ("interval", ""), ("reserved", "40"), ("label_style", "Label Small"), ("label_family", "Secondary Family"),
            ("label_weight", "300 - Light"), ("label_size", "10"), ("label_color", ""), ("label_align", "Justify"), ("label_shadows", "1,1,2"), ("label_overflow", "Clip")]
            .map(|(k, v)| (format!("{a}_{k}"), v.to_string()))).collect();
        let mut chart = with(&[("type", "Pie"), ("series", "1"), ("values@3", "9"), ("values@01", "kept"), ("values@0", "kept"), ("color@x", "kept"), ("h", "50"), ("h_unit", "%")]);
        for (k, v) in &axes { chart.props.spec.insert(k.clone(), v.clone()); }
        nodes.push(chart);
        let mut old = with(&[]);
        *old.props.hint_mut() = "Bar".into();
        *old.props.options_mut() = vec!["1".into(), "x".into()];
        *old.props.color_mut() = ColorRef::theme("Secondary");
        *old.props.fill_mut() = ColorRef::None;
        *old.props.radius_mut() = 4.0;
        old.props.width = 200.0;
        bind(&mut old, "values", "Double");
        bind(&mut old, "color@1", "Color");
        bind(&mut old, "w", "Double");
        nodes.push(old);
        let mut old = with(&[("series", "2"), ("values@1", "")]);
        *old.props.hint_mut() = "Area".into();
        nodes.push(old);
        for n in nodes {
            let mut v = compact_node(&n);
            fix_node(&mut v, &mut Default::default()).unwrap();
            let back: crate::model::Node = serde_json::from_value(v).unwrap();
            assert!(back == crate::widgets::own_only(&n), "{:?} changed:
{}", n.kind, crate::widgets::node_diff(&back, &crate::widgets::own_only(&n)));
        }
    }

    /// MuxBroadcast, AdBanner, ChatPage, GenUIChat and ChatPreview with their props changed (hints and colours emptied or
    /// custom, a name with a quote, no tile colour), the stored size and fields no row shows (a broadcast's label), bindings
    /// and a spec entry, come back the same.
    #[test]
    fn specialised_g_widgets_with_their_props_read_back_the_same() {
        use crate::model::{ColorRef, Kind, Node, SizeMode};
        let bind = |n: &mut Node, key: &str, ty: &str| { n.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": ty })).unwrap()); };
        let mut nodes = vec![];
        let mut mux = Node::new(Kind::MuxBroadcast);
        mux.props.height = 320.5;
        *mux.props.label_mut() = "https://stream.example.com/live".into();
        mux.props.spec.insert("other".into(), "kept".into());
        bind(&mut mux, "height", "Double");
        nodes.push(mux);
        let mut ad = Node::new(Kind::AdBanner);
        ad.props.width_mode = SizeMode::Fixed;
        ad.props.width = 320.0;
        ad.props.height = 90.0;
        nodes.push(ad);
        let mut chat = Node::new(Kind::ChatPage);
        *chat.props.hint_mut() = "Say \"hi\"".into();
        *chat.props.fill_mut() = ColorRef::Custom([0x12, 0x34, 0x56, 0xFF]);
        bind(&mut chat, "hint", "String");
        bind(&mut chat, "fill", "Color");
        nodes.push(chat);
        let mut chat = Node::new(Kind::ChatPage);
        chat.props.hint_mut().clear();
        *chat.props.fill_mut() = ColorRef::None;
        nodes.push(chat);
        let mut genui = Node::new(Kind::GenUIChat);
        *genui.props.hint_mut() = "Type message here".into();
        *genui.props.fill_mut() = ColorRef::theme("Tertiary");
        genui.props.height_mode = SizeMode::Fill;
        nodes.push(genui);
        let mut preview = Node::new(Kind::ChatPreview);
        *preview.props.text_mut() = "Élise O'Neil".into();
        preview.props.label_mut().clear();
        *preview.props.fill_mut() = ColorRef::None;
        bind(&mut preview, "text", "String");
        bind(&mut preview, "label", "String");
        bind(&mut preview, "fill", "Color");
        nodes.push(preview);
        let mut preview = Node::new(Kind::ChatPreview);
        preview.props.text_mut().clear();
        *preview.props.label_mut() = "Hi {{name}}".into();
        *preview.props.fill_mut() = ColorRef::Custom([0xAB, 0xCD, 0xEF, 0x80]);
        nodes.push(preview);
        for n in nodes {
            let mut v = compact_node(&n);
            fix_node(&mut v, &mut Default::default()).unwrap();
            let back: crate::model::Node = serde_json::from_value(v).unwrap();
            assert!(back == crate::widgets::own_only(&n), "{:?} changed:
{}", n.kind, crate::widgets::node_diff(&back, &crate::widgets::own_only(&n)));
        }
    }

    /// Custom Widgets (a name, parameter values of every form the panel writes: emptied, a variable, a list, a callback's
    /// trigger; Enforce Width and Height off, sizes), component instances (a component, values from an import and from
    /// the panel's inputs, filled and empty slots), ChildSlots (a name, a preview size) and PlaceholderWidgets (a colour,
    /// none, from a variable, a child), with bindings and a spec entry, come back the same.
    #[test]
    fn components_with_their_props_read_back_the_same() {
        use crate::model::{ColorRef, Kind, Node, SizeMode};
        let bind = |n: &mut Node, key: &str, ty: &str| { n.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": ty })).unwrap()); };
        let mut nodes = vec![];
        let mut w = Node::new(Kind::CustomWidget);
        *w.props.custom_name_mut() = "RatingCard".into();
        for (k, v) in [("caption", "Rate \"us\""), ("stars", "{{count}}"), ("note", ""), ("labels", "[\"a\",\"b\"]"), ("onRate", "On Tap")] {
            w.props.custom_args_mut().insert(k.into(), v.into());
        }
        w.props.width_mode = SizeMode::Fixed;
        w.props.width = 50.0;
        w.props.spec.insert("width_unit".into(), "%".into());
        bind(&mut w, "height", "Double");
        nodes.push(w);
        let mut w = Node::new(Kind::CustomWidget);
        *w.props.enforce_custom_widget_dimensions_mut() = false;
        w.props.spec.insert("other".into(), "kept".into());
        nodes.push(w);
        let mut i = Node::new(Kind::ComponentRef);
        *i.props.component_mut() = 9700;
        i.props.custom_args_mut().insert("featured".into(), "true".into());
        i.inspector.component_arguments.insert("title".into(), crate::bindings::Input::literal(crate::model::VarType::String, "Lamp"));
        let mut slot = Node::new(Kind::PlaceholderWidget);
        slot.name = "content".into();
        slot.children.push(Node::new(Kind::Text));
        i.children = vec![slot, Node::new(Kind::PlaceholderWidget)];
        nodes.push(i);
        let mut i = Node::new(Kind::ComponentRef);
        *i.props.component_mut() = 0;
        i.props.custom_args_mut().insert("".into(), "".into());
        nodes.push(i);
        let mut slot = Node::new(Kind::ChildSlot);
        *slot.props.label_mut() = "old footer".into();
        slot.props.width = 240.5;
        slot.props.height = 64.0;
        nodes.push(slot);
        let mut slot = Node::new(Kind::ChildSlot);
        slot.props.width_mode = SizeMode::Auto;
        bind(&mut slot, "width", "Double");
        nodes.push(slot);
        for color in [ColorRef::None, ColorRef::Custom([1, 2, 3, 4]), ColorRef::theme("Primary")] {
            let mut slot = Node::new(Kind::PlaceholderWidget);
            *slot.props.color_mut() = color;
            nodes.push(slot);
        }
        let mut slot = Node::new(Kind::PlaceholderWidget);
        slot.children.push(Node::new(Kind::Column));
        bind(&mut slot, "color", "Color");
        slot.props.width_mode = SizeMode::Fixed;
        nodes.push(slot);
        for n in nodes {
            let mut v = compact_node(&n);
            fix_node(&mut v, &mut Default::default()).unwrap();
            let back: crate::model::Node = serde_json::from_value(v).unwrap();
            assert!(back == crate::widgets::own_only(&n), "{:?} changed:
{}", n.kind, crate::widgets::node_diff(&back, &crate::widgets::own_only(&n)));
        }
    }

    /// ShaderWrapper and ShaderFill with their settings changed (presets of each kind with their parameters, a preset set
    /// without its parameters, parameters and colours changed, emptied or added, colours none and translucent, Implicit and
    /// Explicit, every tap setting, Cache, custom shaders with uniforms, an unknown preset), the stored size, bindings and a
    /// spec entry, come back the same.
    #[test]
    fn shaders_with_their_props_read_back_the_same() {
        use crate::model::{ColorRef, Kind, Node, SizeMode};
        use crate::shaders::{set_preset, AnimationMode, TapAnimation};
        let bind = |n: &mut Node, key: &str, ty: &str| { n.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": ty })).unwrap()); };
        let mut nodes = vec![];
        let mut w = Node::new(Kind::ShaderWrapper);
        set_preset(w.props.shader_mut(), "CLICKABLE_RIPPLE");
        w.props.shader_mut().values[0].1 = 0.125;
        w.props.shader_mut().colors[0].1 = ColorRef::theme("Primary");
        w.props.shader_mut().animation_mode = AnimationMode::Explicit;
        w.props.shader_mut().curve = Some("Bounce Out".into());
        w.props.shader_mut().duration_ms = Some(1500.0);
        w.props.shader_mut().delay_ms = Some(0.0);
        w.props.shader_mut().looping = true;
        w.props.shader_mut().invert = true;
        w.props.shader_mut().range_start = Some(0.1);
        w.props.shader_mut().range_end = Some(0.8);
        w.props.shader_mut().cache = Some(false);
        w.props.shader_mut().interactive = Some(false);
        w.props.shader_mut().persist_taps = Some(true);
        w.props.shader_mut().tap = TapAnimation { curve: Some("Ease In".into()), duration_ms: Some(800.0), delay_ms: Some(120.5), reverse: Some(false), invert: Some(true),
            range_start: Some(0.2), range_end: None };
        w.children.push(Node::new(Kind::Text));
        bind(&mut w, "width", "Double");
        w.props.spec.insert("other".into(), "kept".into());
        nodes.push(w);
        // A preset set without its parameters (the wrapper's Ripple ones kept), Implicit.
        let mut w = Node::new(Kind::ShaderWrapper);
        w.props.shader_mut().preset = "TAPPABLE_BURN".into();
        w.props.shader_mut().animation_mode = AnimationMode::Implicit;
        w.props.shader_mut().time = 0.3;
        nodes.push(w);
        // Parameters emptied, one added, a colour none and one translucent; an unknown preset; a fill's preset.
        let mut w = Node::new(Kind::ShaderWrapper);
        set_preset(w.props.shader_mut(), "BURN");
        w.props.shader_mut().values.clear();
        w.props.shader_mut().values.push(("extra".into(), 2.0));
        w.props.shader_mut().colors.push(("glow".into(), ColorRef::None));
        w.props.shader_mut().colors[0].1 = ColorRef::Custom([1, 2, 3, 4]);
        nodes.push(w);
        let mut w = Node::new(Kind::ShaderWrapper);
        set_preset(w.props.shader_mut(), "");
        nodes.push(w);
        let mut w = Node::new(Kind::ShaderWrapper);
        set_preset(w.props.shader_mut(), "GRITTY_GRADIENT");
        nodes.push(w);
        // Custom shaders.
        let mut w = Node::new(Kind::ShaderWrapper);
        w.props.shader_mut().custom = true;
        w.props.shader_mut().asset = "/tmp/glow.frag".into();
        w.props.shader_mut().uniforms = vec![0.5, 2.0];
        nodes.push(w);
        let mut f = Node::new(Kind::ShaderFill);
        f.props.shader_mut().custom = true;
        f.props.shader_mut().uniforms = vec![1.25];
        f.props.shader_mut().cache = None;
        f.props.width_mode = SizeMode::Fixed;
        f.props.width = 320.5;
        f.props.height_mode = SizeMode::Fill;
        nodes.push(f);
        // Fills: Fur with its tap settings; Metal Smoke with colours changed, Explicit unset; Ripple's preset.
        let mut f = Node::new(Kind::ShaderFill);
        set_preset(f.props.shader_mut(), "FUR_PLANAR");
        f.props.shader_mut().interactive = Some(true);
        f.props.shader_mut().tap.range_end = Some(0.5);
        f.props.shader_mut().cache = Some(false);
        bind(&mut f, "height", "Double");
        nodes.push(f);
        let mut f = Node::new(Kind::ShaderFill);
        set_preset(f.props.shader_mut(), "METAL_SMOKE");
        f.props.shader_mut().colors[0].1 = ColorRef::None;
        f.props.shader_mut().colors[1].1 = ColorRef::Custom([0x12, 0x34, 0x56, 0x80]);
        f.props.shader_mut().animation_mode = AnimationMode::Explicit;
        nodes.push(f);
        let mut f = Node::new(Kind::ShaderFill);
        set_preset(f.props.shader_mut(), "RIPPLE");
        f.props.shader_mut().preset = "PERLIN_GRADIENT".into();
        nodes.push(f);
        for n in nodes {
            let mut v = compact_node(&n);
            fix_node(&mut v, &mut Default::default()).unwrap();
            let back: crate::model::Node = serde_json::from_value(v).unwrap();
            assert!(back == crate::widgets::own_only(&n), "{:?} changed:
{}", n.kind, crate::widgets::node_diff(&back, &crate::widgets::own_only(&n)));
        }
    }

    /// GoogleMap, StaticMap, PlacePicker, LanguageSelector and Calendar with their registry props changed (spec entries in
    /// every form the panel writes: switched off, emptied, typed "40.0", coordinates with all their digits or a trailing
    /// zero, "Unset" colours, sizes in % and ∞, a selection of another form), the text block, the stored size and the stored
    /// fields no row shows (a selector's languages, a calendar's colour), bindings and another spec entry, come back the
    /// same.
    #[test]
    fn specialised_e_widgets_with_their_props_read_back_the_same() {
        use crate::model::{ColorRef, Kind, Node, SizeMode};
        let bind = |n: &mut Node, key: &str, ty: &str| { n.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": ty })).unwrap()); };
        let with = |kind: Kind, entries: &[(&str, &str)]| {
            let mut n = Node::new(kind);
            for (key, value) in entries { n.props.spec.insert((*key).into(), (*value).into()); }
            n
        };
        let mut nodes = vec![];
        nodes.push(with(Kind::GoogleMap, &[("markers", "Multiple"), ("marker_type", "LatLng"), ("marker_latlngs", "13.1, -59.6\nbad"), ("marker_icon", "Asset"),
            ("marker_color", "Azure"), ("map_type", "Hybrid"), ("map_style", "Night"), ("lat", "48.856613"), ("lng", "2.35220"), ("zoom", "11.0"), ("interact", "false"),
            ("zooming", "false"), ("zoom_buttons", "false"), ("gestures", "true"), ("user_location", "true"), ("compass", "true"), ("toolbar", "true"), ("traffic", "true"),
            ("center_tap", "false"), ("update_move", "true"), ("other", "kept")]));
        let mut map = with(Kind::GoogleMap, &[("markers", "Single"), ("marker_type", "Data Type"), ("marker_data", "place"), ("marker_document", "a"), ("lat", ""), ("lng", "-59.6131580"),
            ("zoom", "")]);
        map.props.width_mode = SizeMode::Fixed;
        map.props.width = 320.0;
        bind(&mut map, "compass", "Boolean");
        bind(&mut map, "marker_data", "String");
        nodes.push(map);
        let mut map = with(Kind::StaticMap, &[("key", " pk.test "), ("lat", "48.8566"), ("lng", "-0.12"), ("style", "Dark"), ("zoom", "14"), ("tilt", "30.0"), ("rotation", "45"),
            ("marker_color", "#ff0000ff"), ("marker_url", "https://example.com/pin.png"), ("radius", "12"), ("cached", "true"), ("fit", "Contain"), ("other", "kept")]);
        map.props.height_mode = SizeMode::Fill;
        map.props.spec.insert("width_unit".into(), "%".into());
        nodes.push(map);
        let mut map = with(Kind::StaticMap, &[("marker_color", ""), ("radius", ""), ("zoom", "")]);
        bind(&mut map, "zoom", "Integer");
        nodes.push(map);
        let mut picker = with(Kind::PlacePicker, &[("w", "50"), ("w_unit", "%"), ("h", "inf"), ("fill", "Secondary"), ("elevation", "2.0"), ("border", ""), ("border_w", "2"),
            ("radius", "12"), ("max_lines", "2"), ("icon", "map"), ("icon_size", "20"), ("icon_color", "#00ff0080"), ("btn_pad", "4,0,8,0"), ("other", "kept")]);
        *picker.props.text_mut() = "It's here".into();
        *picker.props.style_mut() = "Body Medium".into();
        *picker.props.italic_mut() = true;
        picker.props.button_mut().text_shadows = vec![[2.0, 2.0, 4.0]];
        picker.props.width = 120.0;
        bind(&mut picker, "icon", "String");
        bind(&mut picker, "max_lines", "Integer");
        nodes.push(picker);
        let mut picker = with(Kind::PlacePicker, &[("w", ""), ("h", "30"), ("h_unit", "%"), ("icon", ""), ("max_lines", "")]);
        picker.props.style_mut().clear();
        nodes.push(picker);
        let mut selector = with(Kind::LanguageSelector, &[("background", "#123456ff"), ("radius", "12"), ("border", "Primary"), ("items", ""), ("icon", "Tertiary"), ("flag", "28"),
            ("gap", "6"), ("hide_flags", "false"), ("other", "kept")]);
        *selector.props.options_mut() = vec!["English".into(), "Kiswahili".into()];
        *selector.props.font_size_mut() = 13.0;
        selector.props.button_mut().font_weight = 700;
        selector.props.spec.insert("height_unit".into(), "%".into());
        bind(&mut selector, "gap", "Double");
        nodes.push(selector);
        let mut selector = with(Kind::LanguageSelector, &[("gap", ""), ("flag", ""), ("hide_flags", "true")]);
        selector.props.width_mode = SizeMode::Auto;
        *selector.props.fill_mut() = ColorRef::None;
        nodes.push(selector);
        nodes.push(with(Kind::Calendar, &[("style", "Classic"), ("selection", "Date Range"), ("initial", "  2026-11-13  "), ("color", "#123456ff"), ("icon_color", "Tertiary"),
            ("week", "true"), ("monday", "true"), ("row_h", "48.0"), ("header", "Hidden"), ("months", "2"), ("cell_radius", "4.5"), ("outside", "false"), ("fixed", "true"),
            ("week_numbers", "true"), ("nav", "false"), ("booked", "2026-11-20, 2026-11-21"), ("title_style", "Headline Small"), ("dow_style", "Label Small"),
            ("date_style", "Body Large"), ("selected_style", "Title Large"), ("today_style", "Body Small"), ("booked_style", "Label Large"), ("inactive_style", "Body Small"),
            ("other", "kept")]));
        let mut calendar = with(Kind::Calendar, &[("selection", "Sometimes"), ("header", "Label"), ("color", ""), ("months", ""), ("initial", "")]);
        *calendar.props.color_mut() = ColorRef::theme("Secondary");
        *calendar.props.radius_mut() = 4.0;
        bind(&mut calendar, "booked", "String");
        bind(&mut calendar, "week", "Boolean");
        nodes.push(calendar);
        for n in nodes {
            let mut v = compact_node(&n);
            fix_node(&mut v, &mut Default::default()).unwrap();
            let back: crate::model::Node = serde_json::from_value(v).unwrap();
            assert!(back == crate::widgets::own_only(&n), "{:?} changed:
{}", n.kind, crate::widgets::node_diff(&back, &crate::widgets::own_only(&n)));
        }
    }

    /// VideoPlayer, AudioPlayer, YoutubePlayer, MediaDisplay, WebView and PdfViewer with their registry props changed
    /// (spec entries in every form the panel writes: switched off, emptied, typed "40.0", "Unset" colours, a source of
    /// another form), their stored size (fixed, ∞, in %), the text block, the stored fields no row shows (an old
    /// player's label, a photo seed) and another spec entry, come back the same.
    #[test]
    fn specialised_d_widgets_with_their_props_read_back_the_same() {
        use crate::model::{Kind, Node, SizeMode};
        let bind = |n: &mut Node, key: &str, ty: &str| { n.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": ty })).unwrap()); };
        let with = |kind: Kind, entries: &[(&str, &str)]| {
            let mut n = Node::new(kind);
            for (key, value) in entries { n.props.spec.insert((*key).into(), (*value).into()); }
            n
        };
        let mut nodes = vec![];
        let mut video = with(Kind::VideoPlayer, &[("aspect", "1.78"), ("source", "Asset"), ("path", "assets/a.mp4"), ("autoplay", "true"), ("loop", "false"), ("controls", "false"),
            ("fullscreen", "false"), ("speed", "true"), ("preload", "false"), ("pause_nav", "false"), ("other", "kept")]);
        video.props.width_mode = SizeMode::Fixed;
        video.props.width = 80.0;
        video.props.height_mode = SizeMode::Fill;
        video.props.spec.insert("width_unit".into(), "%".into());
        nodes.push(video);
        let mut video = with(Kind::VideoPlayer, &[("aspect", ""), ("source", "Somewhere"), ("path", ""), ("loop", "true")]);
        *video.props.label_mut() = "https://example.com/old.mp4".into();
        for key in ["width", "height", "path", "autoplay", "loop"] { bind(&mut video, key, if key.len() > 6 { "Double" } else { "Boolean" }); }
        nodes.push(video);
        let mut audio = with(Kind::AudioPlayer, &[("title", "It's on"), ("source", "Asset"), ("path", "assets/a.mp3"), ("pause_nav", "false"), ("background", "Enabled"),
            ("fill", "#123456ff"), ("button", ""), ("active", "Tertiary"), ("inactive", ""), ("elevation", "4.0"), ("duration.style", "Body Small"), ("duration.size", ""),
            ("duration.color", "Primary"), ("other", "kept")]);
        *audio.props.style_mut() = "Title Medium".into();
        *audio.props.font_size_mut() = 18.0;
        audio.props.button_mut().font_weight = 700;
        *audio.props.italic_mut() = true;
        audio.props.button_mut().text_shadows = vec![[2.0, 2.0, 4.0]];
        *audio.props.text_mut() = "Old title".into();
        bind(&mut audio, "title", "String");
        bind(&mut audio, "duration.color", "Color");
        nodes.push(audio);
        let mut audio = with(Kind::AudioPlayer, &[("background", "Disabled"), ("duration.size", "13")]);
        audio.props.style_mut().clear();
        nodes.push(audio);
        nodes.push(with(Kind::YoutubePlayer, &[("url", "https://youtu.be/x"), ("mute", "true"), ("controls", "false"), ("fullscreen", "false"), ("pause_nav", "false"),
            ("strict", "false"), ("other", "kept")]));
        let mut youtube = with(Kind::YoutubePlayer, &[("url", "")]);
        bind(&mut youtube, "fullscreen", "Boolean");
        nodes.push(youtube);
        let mut media = with(Kind::MediaDisplay, &[("path", "https://example.com/a.mp4"), ("view", "Video"), ("radius", "12.0"), ("fit", "Fit Width"), ("cached", "true"),
            ("aspect", "2"), ("autoplay", "true"), ("loop", "false"), ("controls", "false"), ("fullscreen", "false"), ("speed", "true"), ("pause_nav", "false"), ("other", "kept")]);
        *media.props.image_seed_mut() = 42;
        media.props.width = 120.0;
        media.props.spec.insert("height_unit".into(), "%".into());
        nodes.push(media);
        let mut media = with(Kind::MediaDisplay, &[("radius", ""), ("fit", "Fill"), ("view", "Image")]);
        *media.props.label_mut() = "https://picsum.photos/seed/123/600".into();
        bind(&mut media, "radius", "Double");
        nodes.push(media);
        nodes.push(with(Kind::WebView, &[("url", "https://example.com"), ("html_on", "true"), ("html", "<p>It's\nhere</p>"), ("bypass", "true"), ("vertical", "true"),
            ("horizontal", "true"), ("other", "kept")]));
        let mut web = with(Kind::WebView, &[("html_on", "false"), ("html", ""), ("url", "")]);
        web.props.height_mode = SizeMode::Auto;
        bind(&mut web, "html", "String");
        nodes.push(web);
        nodes.push(with(Kind::PdfViewer, &[("source", "Asset"), ("path", "assets/a.pdf"), ("horizontal", "true"), ("proxy", "false"), ("custom_proxy", "true"),
            ("proxy_url", "  https://proxy.example/?url=  "), ("other", "kept")]));
        let mut pdf = with(Kind::PdfViewer, &[("source", "Network"), ("path", ""), ("custom_proxy", "false"), ("proxy_url", "")]);
        bind(&mut pdf, "proxy_url", "String");
        nodes.push(pdf);
        for n in nodes {
            let mut v = compact_node(&n);
            fix_node(&mut v, &mut Default::default()).unwrap();
            let back: crate::model::Node = serde_json::from_value(v).unwrap();
            assert!(back == crate::widgets::own_only(&n), "{:?} changed:
{}", n.kind, crate::widgets::node_diff(&back, &crate::widgets::own_only(&n)));
        }
    }

    /// Markdown, HtmlView, Barcode, LottieAnimation and RiveAnimation with their registry props changed (spec entries in
    /// every form the panel writes: switched off, emptied, typed "40.0", sizes in % and ∞, "Unset" colours, animations
    /// without the panel's spaces, an Animation Type of another form), the stored fields the export still reads (an old
    /// project's path, a Barcode's text) and another spec entry, come back the same.
    #[test]
    fn specialised_c_widgets_with_their_props_read_back_the_same() {
        use crate::model::{Kind, Node};
        let bind = |n: &mut Node, key: &str, ty: &str| { n.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": ty })).unwrap()); };
        let with = |kind: Kind, entries: &[(&str, &str)]| {
            let mut n = Node::new(kind);
            for (key, value) in entries { n.props.spec.insert((*key).into(), (*value).into()); }
            n
        };
        let mut nodes = vec![];
        let mut md = Node::new(Kind::Markdown);
        *md.props.text_mut() = "It's *here*\n- one".into();
        md.props.form_mut().selectable = false;
        bind(&mut md, "text", "String");
        bind(&mut md, "selectable", "Boolean");
        nodes.push(md);
        let mut md = Node::new(Kind::Markdown);
        md.props.text_mut().clear();
        nodes.push(md);
        let mut html = Node::new(Kind::HtmlView);
        *html.props.text_mut() = "<p>Hi</p>".into();
        bind(&mut html, "text", "String");
        nodes.push(html);
        nodes.push(with(Kind::Barcode, &[("dims", "1D Barcode"), ("type", "Aztec"), ("type1", "UPC-A"), ("value", ""), ("w", "40.0"), ("h", "inf"), ("fg", ""), ("bg", "#123456ff"),
            ("show_text", "false"), ("other", "kept")]));
        let mut bc = with(Kind::Barcode, &[("dims", "2D Barcode"), ("type", "PDF417"), ("w", "50"), ("w_unit", "%"), ("h", ""), ("h_unit", "%"), ("fg", "Primary"), ("bg", "")]);
        bc.props.text_mut().clear();
        bind(&mut bc, "value", "String");
        bind(&mut bc, "w", "Double");
        bind(&mut bc, "fg", "Color");
        bind(&mut bc, "show_text", "Boolean");
        nodes.push(bc);
        let mut bc = with(Kind::Barcode, &[("w", "")]);
        *bc.props.text_mut() = "legacy".into();
        bind(&mut bc, "text", "String");
        nodes.push(bc);
        nodes.push(with(Kind::LottieAnimation, &[("source", "Asset"), ("path", "assets/a.json"), ("auto", "false"), ("type", "Once"), ("frame_rate", "30.0"), ("w", "25"), ("w_unit", "%"),
            ("h", "inf"), ("fit", "Fit Height"), ("other", "kept")]));
        nodes.push(with(Kind::LottieAnimation, &[("type", "Sometimes"), ("frame_rate", ""), ("path", ""), ("fit", "Fill")]));
        let mut lottie = with(Kind::LottieAnimation, &[("type", "Loop"), ("source", "Network")]);
        *lottie.props.label_mut() = "https://example.com/old.json".into();
        bind(&mut lottie, "auto", "Boolean");
        bind(&mut lottie, "path", "String");
        nodes.push(lottie);
        nodes.push(with(Kind::RiveAnimation, &[("source", "Asset"), ("path", "assets/a.riv"), ("artboard", "  Board 2 "), ("animations", "Intro,Idle"), ("type", "Loop"), ("auto", "false"),
            ("preview", "true"), ("w", "300.0"), ("h", "60"), ("h_unit", "%"), ("fit", "None"), ("other", "kept")]));
        nodes.push(with(Kind::RiveAnimation, &[("animations", ""), ("artboard", ""), ("preview", "false"), ("type", "Once")]));
        nodes.push(with(Kind::RiveAnimation, &[("animations", "Intro, Main Loop")]));
        let mut rive = Node::new(Kind::RiveAnimation);
        *rive.props.label_mut() = "https://example.com/old.riv".into();
        bind(&mut rive, "h", "Double");
        nodes.push(rive);
        for n in nodes {
            let mut v = compact_node(&n);
            fix_node(&mut v, &mut Default::default()).unwrap();
            let back: crate::model::Node = serde_json::from_value(v).unwrap();
            assert!(back == crate::widgets::own_only(&n), "{:?} changed:
{}", n.kind, crate::widgets::node_diff(&back, &crate::widgets::own_only(&n)));
        }
    }

    /// Form, ConditionalBuilder, MouseRegion, Draggable, DragTarget, SwipeableStack and FlippableCard with their registry
    /// props changed (spec entries in every form the panel writes: switched off, emptied, typed "40.0", a padding, the
    /// panel's bookkeeping of a builder's branches) and another spec entry, come back the same.
    #[test]
    fn specialised_b_widgets_with_their_props_read_back_the_same() {
        use crate::model::{ColorRef, Kind, Node};
        let bind = |n: &mut Node, key: &str, ty: &str| { n.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": ty })).unwrap()); };
        let with = |kind: Kind, entries: &[(&str, &str)]| {
            let mut n = Node::new(kind);
            for (key, value) in entries { n.props.spec.insert((*key).into(), (*value).into()); }
            n
        };
        let mut nodes = vec![];
        let mut form = Node::new(Kind::Form);
        *form.props.spacing_mut() = 0.25;
        bind(&mut form, "spacing", "Double");
        nodes.push(form);
        let mut builder = with(Kind::ConditionalBuilder, &[("else_if", "ready\n\nflag"), ("cb_branches", "4"), ("cb_show", "3"), ("other", "kept")]);
        *builder.props.label_mut() = "flag".into();
        nodes.push(builder);
        nodes.push(with(Kind::ConditionalBuilder, &[("else_if", ""), ("cb_show", "0")]));
        nodes.push(with(Kind::MouseRegion, &[("opaque", "false"), ("cursor", "Grabbing"), ("other", "kept")]));
        let mut mouse = with(Kind::MouseRegion, &[("cursor", "Automatic")]);
        bind(&mut mouse, "opaque", "Boolean");
        nodes.push(mouse);
        nodes.push(with(Kind::Draggable, &[("type", "Double"), ("value", "2.50"), ("child_when_dragging", "false"), ("custom_feedback", "true"), ("other", "kept")]));
        nodes.push(with(Kind::Draggable, &[("type", "Boolean"), ("value", "")]));
        let mut target = Node::new(Kind::DragTarget);
        *target.props.border_color_mut() = ColorRef::None;
        *target.props.radius_mut() = 0.5;
        nodes.push(target);
        let mut tinted = Node::new(Kind::DragTarget);
        *tinted.props.border_color_mut() = ColorRef::Custom([1, 2, 3, 4]);
        bind(&mut tinted, "border_color", "Color");
        nodes.push(tinted);
        nodes.push(with(Kind::SwipeableStack, &[("loop", "true"), ("direction", "Horizontal"), ("count", "4.0"), ("scale", "0.75"), ("threshold", ""), ("max_angle", "12.5"),
            ("offset_x", "-3"), ("offset_y", ""), ("card_pad", "1,2,3,4"), ("active_page", "2"), ("other", "kept")]));
        nodes.push(with(Kind::SwipeableStack, &[("loop", "false"), ("card_pad", "0,0,0,0"), ("count", "")]));
        nodes.push(with(Kind::FlippableCard, &[("back", "true"), ("flip_tap", "false"), ("direction", "Vertical"), ("duration", "750"), ("other", "kept")]));
        nodes.push(with(Kind::FlippableCard, &[("back", "false"), ("direction", "Horizontal"), ("duration", "400.0")]));
        for n in nodes {
            let mut v = compact_node(&n);
            fix_node(&mut v, &mut Default::default()).unwrap();
            let back: crate::model::Node = serde_json::from_value(v).unwrap();
            assert!(back == crate::widgets::own_only(&n), "{:?} changed:
{}", n.kind, crate::widgets::node_diff(&back, &crate::widgets::own_only(&n)));
        }
    }

    /// DropDown, RadioButton, ChoiceChips and CheckboxGroup with their registry props changed, their spec entries
    /// stored in every form the panel writes (switched off, emptied, typed "40.0", "Unset" colours, keys with dots)
    /// and another spec entry, come back the same.
    #[test]
    fn form_options_with_their_props_read_back_the_same() {
        use crate::model::{ColorRef, Kind, Node, TextAlignment};
        let spec = |n: &mut Node, entries: &[(&str, &str)]| {
            for (key, value) in entries { n.props.spec.insert((*key).into(), (*value).into()); }
        };
        let mut drop = Node::new(Kind::DropDown);
        *drop.props.options_mut() = vec!["A".into(), "It's".into()];
        drop.props.form_mut().initial_option = "A".into();
        drop.props.hint_mut().clear();
        drop.props.form_mut().disabled = true;
        *drop.props.border_width_mut() = 3.0;
        drop.props.bindings.insert("options".into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "names", "ty": "String" })).unwrap());
        spec(&mut drop, &[("option_labels", "false"), ("option_label_list", ""), ("multi", "true"), ("search_hint", ""), ("max_h", ""), ("max_h_unit", "%"), ("fill", ""),
            ("elevation", "6.50"), ("margin", "4,2,4,2"), ("focus_border", "#e53935ff"), ("offset_x", "4.0"), ("icon", ""), ("icon_color", "Primary"), ("other", "kept")]);
        let mut wide = Node::new(Kind::DropDown);
        spec(&mut wide, &[("max_h", "inf"), ("border_w", "1.5"), ("hides_underline", "false"), ("fill", "#ff5722ff")]);
        let mut radio = Node::new(Kind::RadioButton);
        *radio.props.text_align_mut() = TextAlignment::End;
        spec(&mut radio, &[("selected.custom", "false"), ("selected.size", "17"), ("selected.color", ""), ("height", "40.0"), ("width", "120"), ("axis", "Horizontal"), ("align", "End"),
            ("position", "Right"), ("unselected_color", "#11223380"), ("margin", "8,4,8,4"), ("allow_unselected", "true")]);
        let mut chips = Node::new(Kind::ChoiceChips);
        spec(&mut chips, &[("option_icons", "star\n\nfavorite")]);
        chips.props.chips_mut().row_spacing = None;
        chips.props.chips_mut().alignment = "Space Evenly".into();
        chips.props.chips_mut().selected.text.weight = 600;
        chips.props.chips_mut().selected.color = ColorRef::theme("Accent 1");
        chips.props.chips_mut().unselected.color = ColorRef::None;
        chips.props.chips_mut().unselected.icon_size = Some(14.5);
        *chips.props.fill_mut() = ColorRef::Custom([1, 2, 3, 4]);
        let mut group = Node::new(Kind::CheckboxGroup);
        spec(&mut group, &[("initial", "Option 1\n\nIt's"), ("disabled", "true"), ("item_pad", "4,0,4,0"), ("check", ""), ("unchecked.style", "Label Large"), ("unchecked.size", "")]);
        *group.props.style_mut() = "Body Large".into();
        for n in [drop, wide, radio, chips, group] {
            let mut v = compact_node(&n);
            fix_node(&mut v, &mut Default::default()).unwrap();
            let back: crate::model::Node = serde_json::from_value(v).unwrap();
            assert!(back == crate::widgets::own_only(&n), "{:?} changed:
{}", n.kind, crate::widgets::node_diff(&back, &crate::widgets::own_only(&n)));
        }
        // A colour written by hand in another form than the panel's keeps its colour, in the panel's form.
        let mut hand = Node::new(Kind::DropDown);
        spec(&mut hand, &[("fill", "#FF5722"), ("icon_color", "#E53935FF")]);
        let mut v = compact_node(&hand);
        assert_eq!((&v["props"]["fillColor"], &v["props"]["iconColor"]), (&serde_json::json!("#FF5722"), &serde_json::json!("#E53935")));
        fix_node(&mut v, &mut Default::default()).unwrap();
        let back: crate::model::Node = serde_json::from_value(v).unwrap();
        assert_eq!((back.props.spec["fill"].as_str(), back.props.spec["icon_color"].as_str()), ("#ff5722ff", "#e53935ff"));
    }

    /// Slider, RatingBar and CountController with their registry props changed (a step, unset colours, rounding off, a
    /// half icon count, no icon, the older projects' limits beside Minimum / Maximum, the text block, a variable) and
    /// other fields of the same stored structs, then new ones, come back the same.
    #[test]
    fn form_values_with_their_props_read_back_the_same() {
        use crate::model::{ColorRef, Kind, Node, TextOverflowMode};
        let bind = |n: &mut Node, key: &str, ty: &str| {
            n.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": ty })).unwrap());
        };
        let mut slider = Node::new(Kind::Slider);
        let p = &mut slider.props;
        *p.value_mut() = 2.5;
        *p.min_mut() = -5.0;
        p.form_mut().step = Some(0.25);
        *p.color_mut() = ColorRef::None;
        p.form_mut().inactive_color = ColorRef::Custom([1, 2, 3, 4]);
        p.form_mut().show_value = true;
        p.form_mut().round_value = false;
        p.form_mut().decimals = 0;
        p.form_mut().disabled = true;
        p.form_mut().platform_android = false;
        *p.step_mut() = 3.0;
        bind(&mut slider, "max", "Double");
        let mut rating = Node::new(Kind::RatingBar);
        let p = &mut rating.props;
        *p.max_mut() = 7.5;
        p.icon_mut().clear();
        p.form_mut().interactive = false;
        p.form_mut().icon_padding = [4.0, 0.5, 4.0, 0.0];
        p.form_mut().vertical = true;
        p.form_mut().unrated_color = ColorRef::None;
        p.form_mut().count_min = Some(2.0);
        let mut counter = Node::new(Kind::CountController);
        let p = &mut counter.props;
        *p.value_mut() = 3.0;
        *p.step_mut() = 0.0;
        *p.limit_mut() = true;
        *p.min_mut() = 2.0;
        *p.max_mut() = 8.0;
        p.form_mut().count_max = Some(9.0);
        p.form_mut().increment_icon.clear();
        p.form_mut().disabled_icon_color = ColorRef::None;
        p.form_mut().content_padding = [8.0, 2.0, 8.0, 2.5];
        p.style_mut().clear();
        p.button_mut().font_weight = 400;
        *p.bold_mut() = true;
        *p.text_overflow_mut() = Some(TextOverflowMode::Clip);
        *p.fill_mut() = ColorRef::None;
        *p.radius_mut() = 0.0;
        *p.elevation_mut() = 1.5;
        p.form_mut().vertical = true;
        bind(&mut counter, "decrement_icon", "String");
        // The agent reads them under their Flutter names.
        let (s, r, c) = (compact_node(&slider), compact_node(&rating), compact_node(&counter));
        assert_eq!((&s["props"]["stepSize"], &s["props"]["platformType"], &r["props"]["itemCount"], &r["props"]["ignoreGestures"]), (&serde_json::json!(0.25), &serde_json::json!("adaptive"), &serde_json::json!(7.5), &serde_json::json!(true)));
        assert_eq!((&c["props"]["stepSize"], &c["props"]["maximum"], &c["props"]["limit"], &c["props"]["min"]), (&serde_json::json!(0), &serde_json::json!(9.0), &serde_json::json!(true), &serde_json::json!(2.0)));
        for n in [slider, rating, counter, Node::new(Kind::Slider), Node::new(Kind::RatingBar), Node::new(Kind::CountController)] {
            let mut v = compact_node(&n);
            fix_node(&mut v, &mut Default::default()).unwrap();
            let back: crate::model::Node = serde_json::from_value(v).unwrap();
            assert!(back == crate::widgets::own_only(&n), "{:?} changed:
{}", n.kind, crate::widgets::node_diff(&back, &crate::widgets::own_only(&n)));
        }
    }

    /// PinCode, CreditCardForm and Signature with their registry props changed (spec rows as the panel stores them, an
    /// explicit "Unset" curve, an emptied duration, a hand-written colour, the text block, unset colours, a pen width of
    /// 0) and other stored fields and spec entries come back the same.
    #[test]
    fn form_specialised_widgets_with_their_props_read_back_the_same() {
        use crate::model::{ColorRef, Kind, Node, TextOverflowMode};
        let spec = |n: &mut Node, entries: &[(&str, &str)]| for (key, value) in entries { n.props.spec.insert((*key).into(), (*value).into()); };
        let mut pin = Node::new(Kind::PinCode);
        *pin.props.columns_mut() = 4;
        spec(&mut pin, &[("keyboard", "Email"), ("curve", "Unset"), ("duration", ""), ("obscuring", "•"), ("hint", "false"), ("align", "Space Between"), ("shape", "Circle"),
            ("field_h", "56.0"), ("radius", "8"), ("active", "#e53935ff"), ("selected", ""), ("error_w", "3"), ("cursor_color", "Primary"), ("other", "kept")]);
        *pin.props.font_size_mut() = 18.0;
        *pin.props.text_overflow_mut() = Some(TextOverflowMode::Fade);
        *pin.props.border_color_mut() = ColorRef::None;
        let mut card = Node::new(Kind::CreditCardForm);
        spec(&mut card, &[("obscure_number", "false"), ("spacing", "16"), ("border_type", "None"), ("fill", ""), ("content_pad", "8,4,8,4"), ("dense", "true")]);
        card.props.style_mut().clear();
        *card.props.italic_mut() = true;
        *card.props.spacing_mut() = 3.0;
        *card.props.gradient_to_mut() = ColorRef::None;
        let mut signature = Node::new(Kind::Signature);
        *signature.props.color_mut() = ColorRef::Custom([1, 2, 3, 4]);
        *signature.props.fill_mut() = ColorRef::None;
        *signature.props.pen_stroke_width_mut() = 0.0;
        *signature.props.export_background_mut() = ColorRef::theme("Primary");
        signature.props.width = 50.0;
        signature.props.spec.insert("width_unit".into(), "%".into());
        let (pv, cv, sv) = (compact_node(&pin), compact_node(&card), compact_node(&signature));
        assert_eq!((&pv["props"]["length"], &pv["props"]["animationCurve"], &pv["props"]["animationDuration"], &pv["props"]["mainAxisAlignment"]), (&serde_json::json!(4), &serde_json::json!("unset"), &serde_json::json!(""), &serde_json::json!("spaceBetween")));
        // `spacing` (a stored field of other kinds) isn't the card's: format 5 leaves it out.
        assert_eq!((&cv["props"]["borderType"], &cv["props"]["lineSpacing"], &cv["props"]["spacing"]), (&serde_json::json!("none"), &serde_json::json!(16), &serde_json::Value::Null));
        assert_eq!((&sv["props"]["penColor"], &sv["props"]["penStrokeWidth"]), (&serde_json::json!("#04010203"), &serde_json::json!(0.0)));
        for n in [pin, card, signature, Node::new(Kind::PinCode), Node::new(Kind::CreditCardForm), Node::new(Kind::Signature)] {
            let mut v = compact_node(&n);
            fix_node(&mut v, &mut Default::default()).unwrap();
            let back: crate::model::Node = serde_json::from_value(v).unwrap();
            assert!(back == crate::widgets::own_only(&n), "{:?} changed:
{}", n.kind, crate::widgets::node_diff(&back, &crate::widgets::own_only(&n)));
        }
    }

    /// TextFields with every registry prop changed (decoration, custom styles in each form the panel stores, password,
    /// text block, each border type as stored), Additional Properties fields and another spec entry, come back the same.
    #[test]
    fn text_fields_with_their_props_read_back_the_same() {
        use crate::model::{ColorRef, Kind, Node, TextAlignment, TextOverflowMode};
        let spec = |n: &mut Node, entries: &[(&str, &str)]| {
            for (key, value) in entries { n.props.spec.insert((*key).into(), (*value).into()); }
        };
        let mut full = Node::new(Kind::TextField);
        let p = &mut full.props;
        *p.text_field_mut() = crate::model::TextFieldExtras { initial_value: "It's".into(), align_label_with_hint: true, border_type: "Underline".into(), not_filled: true,
            focus_border_color: ColorRef::theme("Secondary"), error_border_color: ColorRef::Custom([1, 2, 3, 4]), hover_color: ColorRef::theme("Accent 1"),
            content_padding: [8.5, 4.0, 8.0, 0.1], dense: true };
        p.label_mut().clear();
        *p.hint_mut() = "Hint".into();
        *p.icon_mut() = "email".into();
        *p.obscure_mut() = true;
        *p.password_toggle_mut() = true;
        *p.password_icon_traversal_mut() = false;
        *p.border_color_mut() = ColorRef::None;
        *p.fill_mut() = ColorRef::Custom([0x11, 0x22, 0x33, 0x80]);
        *p.border_width_mut() = 1.5;
        *p.radius_mut() = 0.0;
        *p.style_mut() = "Title Small".into();
        p.button_mut().font_family = "Inter".into();
        p.button_mut().font_weight = 700;
        *p.bold_mut() = true;
        *p.italic_mut() = true;
        p.button_mut().strikethrough = true;
        *p.font_size_mut() = 15.5;
        *p.color_mut() = ColorRef::None;
        p.button_mut().line_height = 1.4;
        p.button_mut().letter_spacing = 0.5;
        *p.text_align_mut() = TextAlignment::Justify;
        *p.text_overflow_mut() = Some(TextOverflowMode::Fade);
        p.button_mut().text_shadows = vec![[1.0, 2.0, 3.0]];
        p.bindings.insert("label".into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "name", "ty": "String" })).unwrap());
        spec(&mut full, &[("label.custom", "true"), ("label.style", "Title Small"), ("label.size", "12.0"), ("label.color", "Primary"), ("hint.custom", "false"), ("hint.size", ""),
            ("hint.color", ""), ("error.custom", "true"), ("error.color", "#e53935ff"), ("other", "kept")]);
        full.inspector.widget_fields.insert("maxLength".into(), crate::bindings::Input::literal(crate::model::VarType::Integer, "20"));
        let mut outline = Node::new(Kind::TextField);
        outline.props.text_field_mut().border_type = "Outline".into();
        outline.props.icon_mut().clear();
        let mut none = Node::new(Kind::TextField);
        none.props.text_field_mut().border_type = "None".into();
        none.props.style_mut().clear();
        for n in [full, outline, none] {
            let mut v = compact_node(&n);
            fix_node(&mut v, &mut Default::default()).unwrap();
            let back: crate::model::Node = serde_json::from_value(v).unwrap();
            assert!(back == crate::widgets::own_only(&n), "{:?} changed:
{}", n.kind, crate::widgets::node_diff(&back, &crate::widgets::own_only(&n)));
        }
    }
}

#[cfg(test)]
mod merge_tests {
    use super::*;

    #[test]
    fn the_persons_changes_during_a_turn_are_kept() {
        let base = crate::codegen::kitchen_sink();
        let mut person = base.clone();
        person.pages[0].name = "Renamed by the person".into();
        let mut agent = base.clone();
        agent.pages.push(crate::model::Page::new("AddedByAgent"));
        let (merged, was_merged) = merge_agent(Some(&base), &person, &agent).unwrap();
        assert!(was_merged);
        assert_eq!(merged.pages[0].name, "Renamed by the person");
        assert!(merged.pages.iter().any(|p| p.name == "AddedByAgent"));
    }

    #[test]
    fn the_same_value_changed_by_both_is_a_conflict() {
        let base = crate::codegen::kitchen_sink();
        let mut person = base.clone();
        person.pages[0].name = "Person".into();
        let mut agent = base.clone();
        agent.pages[0].name = "Agent".into();
        let at = merge_agent(Some(&base), &person, &agent).unwrap_err();
        assert!(at.contains("name"), "{at}");
    }

    #[test]
    fn without_changes_from_the_person_the_agents_project_is_taken() {
        let base = crate::codegen::kitchen_sink();
        let mut agent = base.clone();
        agent.pages[0].name = "Agent".into();
        let (merged, was_merged) = merge_agent(Some(&base), &base, &agent).unwrap();
        assert!(!was_merged);
        assert_eq!(merged, agent);
    }
}
