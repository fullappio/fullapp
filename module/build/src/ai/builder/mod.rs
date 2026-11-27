//! AI Builder: build and edit the exported Flutter project by chatting with a coding agent the person already
//! uses (Claude Code, Codex, Gemini CLI or Antigravity), as the original's agent_chat does ("Build and edit this
//! project by chatting with a coding agent, powered by your own Claude or Codex.", 0x3dfcd50).
//!
//! Each message runs the agent's own command line once, non-interactively, in the project folder; its output is
//! read line by line (JSON events where the agent offers them). Nothing is sent anywhere else: the agent uses its
//! own sign-in and plan. See MECHANICS.md, "AI Builder".

use crate::studio::*;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Instant;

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

pub use agents::{check_all, gemini_trusts, path_env, trust_for_gemini};
pub(crate) use agents::rules_key;
pub use agents::DEV_TOOLS;
pub use agents::mode_label;
pub use agents::RULES_HELP;
pub use agents::rules;
pub use agents::effective_rules;
pub use agents::flutterflow_tool;
pub use agents::args;
#[cfg(test)]
pub use agents::args_for;
pub use agents::args_rules;
pub use agents::parse;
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
#[cfg(test)]
pub use instructions::write_agent_files;
#[cfg(test)]
pub(crate) use instructions::AGENTS_START;
#[cfg(test)]
pub(crate) use instructions::AGENTS_END;
pub use instructions::write_agent_files_for;
pub use instructions::agent_flutter;
pub use instructions::detected_flutter;
#[cfg(test)]
pub(crate) use turn::publish_project;
pub use turn::send;
pub use turn::send_with;
pub use turn::send_generation;
pub use turn::turn_prompt;
pub use turn::export_note;
pub use turn::prepare_turn;
pub(crate) use turn::test;
pub use ui::agents_panel;
pub use ui::home_agents_panel;
pub(crate) use ui::is_shell;
pub use ui::chat_panel;
pub use ui::dock;
pub use merge::merge_agent;
pub use merge::apply_pending;

type Shared<T> = Arc<Mutex<T>>;

pub use fullapp_agent::{Cli as Agent, ALL as AGENTS};
pub use fullapp_agent::output::{append_lines, asks_permission, line, model_refused, needs_sign_in, Line, Role, ToolState};
#[cfg(test)]
pub use fullapp_agent::output::ToolCall;
pub use fullapp_agent::rules::split_rule;
#[cfg(test)]
pub use fullapp_agent::rules::{to_claude, to_gemini};
pub(crate) use fullapp_agent::output::short;
pub(crate) use turn::in_terminal;
pub(crate) use project::MEDIA_PROJECT_FILE;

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
    child: fullapp_agent::run::ChildSlot,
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
    pub agent_base: Option<crate::core::model::Project>,
    /// The project the conversation belongs to: another project starts a new conversation.
    pub for_project: String,
    /// The AI Agent panel is open ("Open AI Agent Panel" / "Close AI Agent Panel", 0x4183890 / 0x3e6a240).
    pub open: bool,
    /// Docked on the left instead of the right (agent_chat_dock_left_aligned, 0x3c75a90).
    pub left: bool,
    /// Undocked into its own window ("Dock into editor" brings it back, 0x3ec82f0).
    pub window: bool,
    pub window_geometry: crate::ai::window::Geometry,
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
        if let Some(child) = self.child.lock().unwrap().as_mut() { fullapp_agent::run::terminate(child); }
    }
}
