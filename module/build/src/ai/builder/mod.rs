use crate::studio::*;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Instant;

mod agents;
mod instructions;
pub(crate) mod markdown;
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
pub(crate) use project::binding_issues;
pub use project::load_agent_project;
pub use project::KNOWN_ISSUES_FILE;
pub use project::note_custom_code_errors;
pub use project::check_report;
pub use project::project_report;
pub use project::load_agent_project_checked;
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
pub use turn::turn_prompt_with;
pub use turn::DEFAULT_BUILD_EDIT_PROMPT;
pub use turn::DEFAULT_BUILD_PLAN_PROMPT;
pub use turn::export_note;
pub use turn::prepare_turn;
pub(crate) use turn::test_provider;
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
    pub plan: String,
    pub test: Option<(bool, String)>,
    pub testing: bool,
    pub models: Vec<String>,
    pub looked: bool,
    pub api_key: Option<String>,
}

#[derive(Clone, Debug)]
pub struct AddProviderWizard {
    pub step: u8,
    pub provider: fullapp_agent::provider::ProviderId,
    pub display_name: String,
    pub accent_color: Option<String>,
    pub transport: fullapp_agent::provider::Transport,
    pub binary_path: String,
    pub api_key: String,
}

impl AddProviderWizard {
    pub fn open_for(provider: fullapp_agent::provider::ProviderId, cfg: &fullapp_agent::provider::AiConfig) -> Self {
        let p = cfg.provider(provider);
        Self {
            step: 1,
            provider,
            display_name: p.resolved_display_name(provider),
            accent_color: p.accent_color,
            transport: p.transport,
            binary_path: p.binary_path,
            api_key: String::new(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Thread {
    pub id: u64,
    pub title: String,
    pub updated_secs: u64,
    pub chat: Vec<Line>,
    pub turns: usize,
}

impl Thread {
    pub fn empty(id: u64) -> Self {
        Self {
            id,
            title: String::new(),
            updated_secs: crate::studio::now_secs_pub(),
            chat: Vec::new(),
            turns: 0,
        }
    }
}

pub struct AiBuilder {
    pub sel: usize,
    pub config: fullapp_agent::provider::AiConfig,
    pub config_loaded: bool,
    pub api_key_drafts: [String; 4],
    pub api_key_loaded: [bool; 4],
    pub api_key_stored: [bool; 4],
    pub api_key_feedback: [Option<(bool, String)>; 4],
    pub inspect_provider: usize,
    pub settings_tab: usize,
    pub model_filter: String,
    pub custom_model_draft: String,
    pub add_wizard: Option<AddProviderWizard>,
    pub focus_composer: bool,
    pub status: Shared<Vec<Status>>,
    pub checking: Shared<bool>,
    pub checked_at: Shared<Option<Instant>>,
    pub checked: bool,
    pub prompt: String,
    pub queued_prompts: Vec<String>,
    pub pending_steer: Option<String>,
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
    pub threads: Vec<Thread>,
    pub active_thread: usize,
    pub next_thread_id: u64,
    pub thread_list_open: bool,
    pub thread_query: String,
    pub renaming_thread: Option<(usize, String)>,
    pub open_rules: bool,
}

impl Default for AiBuilder {
    fn default() -> Self {
        AiBuilder {
            sel: 0,
            config: fullapp_agent::provider::AiConfig::default(),
            config_loaded: false,
            api_key_drafts: std::array::from_fn(|_| String::new()),
            api_key_loaded: [false; 4],
            api_key_stored: [false; 4],
            api_key_feedback: std::array::from_fn(|_| None),
            inspect_provider: 0,
            settings_tab: 0,
            model_filter: String::new(),
            custom_model_draft: String::new(),
            add_wizard: None,
            focus_composer: false,
            status: Arc::new(Mutex::new(vec![Status::default(); AGENTS.len()])),
            checking: Default::default(),
            checked_at: Default::default(),
            checked: false,
            prompt: String::new(),
            queued_prompts: Vec::new(),
            pending_steer: None,
            #[cfg(target_os = "macos")]
            last_synthetic_paste: None,
            open: true,
            left: true,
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
            threads: vec![Thread::empty(1)],
            active_thread: 0,
            next_thread_id: 2,
            thread_list_open: false,
            thread_query: String::new(),
            renaming_thread: None,
            open_rules: false,
        }
    }
}

impl AiBuilder {
    pub fn load_config(&mut self) {
        self.config = fullapp_agent::provider::load_config();
        self.config_loaded = true;
        self.sel = self.config.active.index();
        self.reconcile_active_inner(false);
        let visible = self.config.visible_providers();
        if visible.contains(&self.config.active) {
            self.inspect_provider = self.config.active.index();
        } else if let Some(&first) = visible.first() {
            self.inspect_provider = first.index();
        } else {
            self.inspect_provider = self.sel;
        }
    }

    pub fn save_config(&self) {
        if self.config_loaded {
            let _ = fullapp_agent::provider::save_config(&self.config);
        }
    }

    /// Keeps `self.sel` and `self.config.active` canonically aligned with enabled providers:
    /// if the active provider was disabled or removed, switches to the first remaining enabled
    /// provider so stale/disabled provider state never lingers in the chat dock or model picker.
    pub fn reconcile_active(&mut self) {
        self.reconcile_active_inner(true);
    }

    fn reconcile_active_inner(&mut self, persist: bool) {
        let enabled = self.config.enabled_providers();
        let current = fullapp_agent::provider::ProviderId::from_index(self.sel);
        let target = if enabled.contains(&self.config.active) {
            self.config.active
        } else if enabled.contains(&current) {
            current
        } else if let Some(&first) = enabled.first() {
            first
        } else {
            self.config.active
        };
        let changed = self.config.active != target || self.sel != target.index();
        if self.sel != target.index() {
            self.turns = 0;
        }
        self.config.active = target;
        self.sel = target.index();
        if changed && persist {
            self.save_config();
        }
    }

    pub fn select_provider(&mut self, id: fullapp_agent::provider::ProviderId) {
        let idx = id.index();
        if self.sel != idx {
            self.turns = 0;
        }
        self.config.set_enabled(id, true);
        self.config.active = id;
        self.sel = idx;
        self.save_config();
    }

    pub fn ensure_api_key_loaded(&mut self, id: fullapp_agent::provider::ProviderId) {
        let i = id.index();
        if self.api_key_loaded[i] {
            return;
        }
        let status = self.status.lock().unwrap()[i].clone();
        if !status.looked {
            return;
        }
        self.api_key_loaded[i] = true;
        if let Some(key) = status.api_key.filter(|k| !k.trim().is_empty()) {
            self.api_key_drafts[i] = key;
            self.api_key_stored[i] = true;
        } else {
            self.api_key_stored[i] = false;
        }
    }

    pub fn probes(&self) -> [fullapp_agent::complete::ProviderProbe; 4] {
        let statuses = self.status.lock().unwrap();
        std::array::from_fn(|i| {
            let s = &statuses[i];
            let api_key = if self.api_key_loaded[i] {
                self.api_key_stored[i]
                    .then(|| self.api_key_drafts[i].trim().to_string())
                    .filter(|k| !k.is_empty())
            } else {
                s.api_key.clone()
            };
            fullapp_agent::complete::ProviderProbe {
                looked: s.looked,
                cli_path: s.path.clone(),
                cli_signed_in: s.signed_in,
                api_key,
            }
        })
    }

    pub fn stop(&mut self) {
        *self.stop_requested.lock().unwrap() = true;
        if let Some(child) = self.child.lock().unwrap().as_mut() { fullapp_agent::run::terminate(child); }
    }

    pub fn sync_active_thread(&mut self) {
        if self.threads.is_empty() {
            self.threads.push(Thread::empty(self.next_thread_id));
            self.next_thread_id += 1;
            self.active_thread = 0;
        }
        let idx = self.active_thread.min(self.threads.len() - 1);
        self.active_thread = idx;
        let current_chat = self.chat.lock().unwrap().clone();
        let thread = &mut self.threads[idx];
        if thread.title.is_empty() {
            if let Some(first_user) = current_chat.iter().find(|l| l.role == Role::User) {
                let trimmed = first_user.text.trim();
                let mut title: String = trimmed.chars().take(38).collect();
                if trimmed.chars().count() > 38 {
                    title.push('…');
                }
                thread.title = title;
            }
        }
        if thread.chat.len() != current_chat.len() {
            thread.updated_secs = crate::studio::now_secs_pub();
        }
        thread.chat = current_chat;
        thread.turns = self.turns;
    }

    pub fn select_thread(&mut self, index: usize) {
        if *self.running.lock().unwrap() {
            return;
        }
        self.sync_active_thread();
        if index >= self.threads.len() {
            return;
        }
        self.active_thread = index;
        let thread = &self.threads[index];
        *self.chat.lock().unwrap() = thread.chat.clone();
        self.turns = thread.turns;
        self.expanded_tools.clear();
        self.thread_list_open = false;
        self.renaming_thread = None;
    }

    pub fn new_thread(&mut self) {
        if *self.running.lock().unwrap() {
            return;
        }
        self.sync_active_thread();
        if self.threads.get(self.active_thread).is_some_and(|t| t.chat.is_empty()) {
            self.thread_list_open = false;
            self.setup = false;
            return;
        }
        let id = self.next_thread_id;
        self.next_thread_id += 1;
        self.threads.push(Thread::empty(id));
        self.active_thread = self.threads.len() - 1;
        self.chat.lock().unwrap().clear();
        self.expanded_tools.clear();
        self.turns = 0;
        self.setup = false;
        self.thread_list_open = false;
        self.renaming_thread = None;
    }

    pub fn delete_thread(&mut self, index: usize) {
        if *self.running.lock().unwrap() || index >= self.threads.len() {
            return;
        }
        self.sync_active_thread();
        if self.threads.len() == 1 {
            self.threads[0] = Thread::empty(self.threads[0].id);
            self.chat.lock().unwrap().clear();
            self.expanded_tools.clear();
            self.turns = 0;
            self.renaming_thread = None;
            return;
        }
        self.threads.remove(index);
        if self.active_thread >= self.threads.len() {
            self.active_thread = self.threads.len() - 1;
        } else if index < self.active_thread {
            self.active_thread -= 1;
        }
        let thread = &self.threads[self.active_thread];
        *self.chat.lock().unwrap() = thread.chat.clone();
        self.turns = thread.turns;
        self.expanded_tools.clear();
        self.renaming_thread = None;
    }

    pub fn reset_threads(&mut self) {
        self.chat.lock().unwrap().clear();
        self.expanded_tools.clear();
        self.turns = 0;
        self.kept.clear();
        let id = self.next_thread_id;
        self.next_thread_id += 1;
        self.threads = vec![Thread::empty(id)];
        self.active_thread = 0;
        self.thread_list_open = false;
        self.thread_query.clear();
        self.renaming_thread = None;
    }
}
