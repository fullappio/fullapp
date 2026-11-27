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

use crate::storage::fill_missing;

mod agents;
mod instructions;
mod merge;
mod project;
mod turn;
mod ui;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod check_tests;
#[cfg(test)]
mod compact_tests;
#[cfg(test)]
mod merge_tests;

pub(crate) use agents::home;
pub use agents::path_env;
pub use agents::find_bin;
pub(crate) use agents::run_for;
pub use agents::signed_in;
pub use agents::models;
pub use agents::trust_for_gemini;
pub use agents::gemini_trusts;
pub use agents::check_all;
pub use agents::setting;
pub use agents::DEV_TOOLS;
pub use agents::mode_label;
pub use agents::RULES_HELP;
pub use agents::DEFAULT_ALLOW;
pub use agents::split_rule;
pub use agents::to_claude;
pub use agents::to_gemini;
pub use agents::rules;
pub use agents::effective_rules;
pub use agents::rule_for;
pub use agents::asks_permission;
pub use agents::flutterflow_tool;
pub use agents::args;
pub use agents::args_for;
pub use agents::args_rules;
pub(crate) use agents::short;
pub use agents::parse;
pub use agents::model_refused;
pub use agents::needs_sign_in;
pub use project::project_dir;
pub use project::PROJECT_FILE;
pub use project::write_project_file;
pub use project::compact_node;
pub use project::compact_node_dart;
pub use project::compact_page_root_dart;
pub use project::compact_page_root;
pub(crate) use project::fix_node;
pub(crate) use project::fix_page_root;
pub(crate) use project::KeptBindings;
pub(crate) use project::kept_bindings;
pub(crate) use project::binding_issues;
pub(crate) use project::PAGE_BINDING;
pub(crate) use project::page_binding_problem;
pub(crate) use project::fix_tree;
pub use project::load_agent_project;
pub use project::KNOWN_ISSUES_FILE;
pub use project::note_custom_code_errors;
pub use project::check_report;
pub use project::project_report;
pub(crate) use project::complete_page;
pub use project::load_agent_project_checked;
pub(crate) use project::closest;
pub use project::project_diff;
pub use instructions::write_agent_files;
pub(crate) use instructions::AGENTS_START;
pub(crate) use instructions::AGENTS_END;
pub use instructions::write_agent_files_for;
pub use instructions::agent_flutter;
pub use instructions::detected_flutter;
pub(crate) use turn::publish_project;
pub use turn::send;
pub use turn::send_with;
pub use turn::send_generation;
pub use turn::turn_prompt;
pub use turn::export_note;
pub use turn::TurnExport;
pub use turn::Prepared;
pub use turn::prepare_turn;
pub(crate) use turn::test;
pub(crate) use turn::in_terminal;
pub use ui::agents_panel;
pub use ui::home_agents_panel;
pub(crate) use ui::is_shell;
pub use ui::chat_panel;
pub(crate) use ui::ready;
pub use ui::dock;
pub use merge::merge_agent;
pub use merge::apply_pending;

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
