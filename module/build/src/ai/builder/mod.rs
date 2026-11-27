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
    pub signed_in: Option<bool>,
    pub test: Option<(bool, String)>,
    pub testing: bool,
    pub models: Vec<String>,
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
    pub activity: Shared<Option<Instant>>,
    child: fullapp_agent::run::ChildSlot,
    stop_requested: Shared<bool>,
    pub started: Option<Instant>,
    pub turns: usize,
    pub kept: Vec<String>,
    pub project_hash: Shared<String>,
    pub pending_project: Shared<Option<String>>,
    pub agent_base: Option<crate::core::model::Project>,
    pub for_project: String,
    pub open: bool,
    pub left: bool,
    pub window: bool,
    pub window_geometry: crate::ai::window::Geometry,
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
    pub fn stop(&mut self) {
        *self.stop_requested.lock().unwrap() = true;
        if let Some(child) = self.child.lock().unwrap().as_mut() { fullapp_agent::run::terminate(child); }
    }
}
