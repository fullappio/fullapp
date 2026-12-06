//! Unified studio AI Provider registry, configuration and keychain secrets.
//!
//! FullApp uses a single studio-wide AI configuration shared by Build, Design and Screens
//! (separate from the Flutter app's exported `Project.ai_agents`).
//!
//! Exactly 4 providers are managed, each unifying its local CLI and its HTTP API:
//! - `Claude` (Anthropic)
//! - `Codex` (OpenAI)
//! - `Gemini` (Google)
//! - `Antigravity`

use crate::cli::Cli;
use fullapp_account::Vault;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const PREF_KEY: &str = "ai";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProviderId {
    #[default]
    Claude,
    Codex,
    Gemini,
    Antigravity,
}

/// Strips redundant reasoning-effort suffixes (`-low`, `-medium`, `-high`, `-xhigh`, `-max`,
/// `-minimal`, `-ultrathink`) so every CLI exposes one clean base model and lets the shared
/// Effort / Thinking Level selector control `--effort`.
pub fn strip_effort_suffix(model: &str) -> &str {
    let trimmed = model.trim();
    let lower = trimmed.to_ascii_lowercase();
    for suffix in [
        "-ultrathink",
        "-minimal",
        "-medium",
        "-xhigh",
        "-high",
        "-low",
        "-max",
    ] {
        if lower.ends_with(suffix) && trimmed.len() > suffix.len() {
            return &trimmed[..trimmed.len() - suffix.len()];
        }
    }
    trimmed
}

pub const ALL_PROVIDERS: [ProviderId; 4] = [
    ProviderId::Claude,
    ProviderId::Codex,
    ProviderId::Gemini,
    ProviderId::Antigravity,
];

impl ProviderId {
    pub fn key(self) -> &'static str {
        match self {
            ProviderId::Claude => "claude",
            ProviderId::Codex => "codex",
            ProviderId::Gemini => "gemini",
            ProviderId::Antigravity => "antigravity",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ProviderId::Claude => "Claude",
            ProviderId::Codex => "Codex (OpenAI)",
            ProviderId::Gemini => "Gemini (Google)",
            ProviderId::Antigravity => "Antigravity",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            ProviderId::Claude => "Claude",
            ProviderId::Codex => "Codex",
            ProviderId::Gemini => "Gemini",
            ProviderId::Antigravity => "Antigravity",
        }
    }

    pub fn cli(self) -> Cli {
        match self {
            ProviderId::Claude => Cli::Claude,
            ProviderId::Codex => Cli::Codex,
            ProviderId::Gemini => Cli::Gemini,
            ProviderId::Antigravity => Cli::Antigravity,
        }
    }

    pub fn from_cli(cli: Cli) -> Self {
        match cli {
            Cli::Claude => ProviderId::Claude,
            Cli::Codex => ProviderId::Codex,
            Cli::Gemini => ProviderId::Gemini,
            Cli::Antigravity => ProviderId::Antigravity,
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key.trim().to_ascii_lowercase().as_str() {
            "claude" | "anthropic" | "claudeagent" => Some(ProviderId::Claude),
            "codex" | "openai" => Some(ProviderId::Codex),
            "gemini" | "google" => Some(ProviderId::Gemini),
            "antigravity" | "agy" => Some(ProviderId::Antigravity),
            _ => None,
        }
    }

    pub fn index(self) -> usize {
        ALL_PROVIDERS.iter().position(|p| *p == self).unwrap_or(0)
    }

    pub fn from_index(idx: usize) -> Self {
        ALL_PROVIDERS.get(idx).copied().unwrap_or(ProviderId::Claude)
    }

    pub fn api_env_var(self) -> &'static str {
        match self {
            ProviderId::Claude => "ANTHROPIC_API_KEY",
            ProviderId::Codex => "OPENAI_API_KEY",
            ProviderId::Gemini | ProviderId::Antigravity => "GEMINI_API_KEY",
        }
    }

    pub fn api_key_hint(self) -> &'static str {
        match self {
            ProviderId::Claude => "sk-ant-...",
            ProviderId::Codex => "sk-...",
            ProviderId::Gemini | ProviderId::Antigravity => "AIza...",
        }
    }

    pub fn config_dir_env(self) -> (&'static str, &'static str) {
        match self {
            ProviderId::Claude => ("CLAUDE_CONFIG_DIR", "~/.claude"),
            ProviderId::Codex => ("CODEX_HOME", "~/.codex"),
            ProviderId::Gemini => ("GEMINI_CLI_HOME", "~/.gemini"),
            ProviderId::Antigravity => ("ANTIGRAVITY_HOME", "~/.gemini/antigravity-cli"),
        }
    }

    pub fn default_accent_hex(self) -> &'static str {
        match self {
            ProviderId::Claude => "#D97706",
            ProviderId::Codex => "#10A37F",
            ProviderId::Gemini => "#3B82F6",
            ProviderId::Antigravity => "#8B5CF6",
        }
    }

    pub fn default_api_model(self) -> &'static str {
        match self {
            ProviderId::Claude => "claude-sonnet-4-5-20250929",
            ProviderId::Codex => "gpt-5-mini",
            ProviderId::Gemini | ProviderId::Antigravity => "gemini-2.5-flash",
        }
    }

    pub fn catalog_models(self) -> &'static [&'static str] {
        match self {
            ProviderId::Claude => &[
                "claude-opus-5-5",
                "claude-sonnet-5-5",
                "claude-haiku-5-5",
                "claude-fable-5-2",
            ],
            ProviderId::Codex => &[
                "gpt-6.2-sol",
                "gpt-6.2-astra",
                "gpt-6.1-terra",
                "gpt-6.1-sol",
            ],
            ProviderId::Gemini => &[
                "gemini-2.5-pro",
                "gemini-2.5-flash",
                "gemini-2.5-flash-lite",
                "gemini-3-pro-preview",
                "gemini-3-flash-preview",
            ],
            ProviderId::Antigravity => &[
                "gemini-4-neon",
                "gemini-4-carbon",
                "gemini-4-hydrogen",
                "claude-opus-5-5",
                "claude-sonnet-5-5",
            ],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Transport {
    /// Use connected CLI first for agent tasks; for single completions prefer CLI if signed in, else API key (or vice versa when only one is configured).
    #[default]
    Auto,
    Cli,
    Api,
}

impl Transport {
    pub const ALL: [Transport; 3] = [Transport::Auto, Transport::Cli, Transport::Api];

    pub fn label(self) -> &'static str {
        match self {
            Transport::Auto => "Auto",
            Transport::Cli => "CLI",
            Transport::Api => "API key",
        }
    }
}

fn default_true() -> bool {
    true
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SendShortcut {
    #[default]
    Enter,
    CmdEnter,
}

impl SendShortcut {
    pub const ALL: [SendShortcut; 2] = [SendShortcut::Enter, SendShortcut::CmdEnter];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FollowUpMode {
    #[default]
    Steer,
    Queue,
}

impl FollowUpMode {
    pub const ALL: [FollowUpMode; 2] = [FollowUpMode::Steer, FollowUpMode::Queue];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolCallsDisplay {
    #[default]
    ShowAll,
    HideSuccessful,
    Zen,
}

impl ToolCallsDisplay {
    pub const ALL: [ToolCallsDisplay; 3] = [
        ToolCallsDisplay::ShowAll,
        ToolCallsDisplay::HideSuccessful,
        ToolCallsDisplay::Zen,
    ];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReasoningEffort {
    #[default]
    Auto,
    Low,
    Medium,
    High,
}

impl ReasoningEffort {
    pub const ALL: [ReasoningEffort; 4] = [
        ReasoningEffort::Auto,
        ReasoningEffort::Low,
        ReasoningEffort::Medium,
        ReasoningEffort::High,
    ];

    pub fn as_cli_value(self) -> Option<&'static str> {
        match self {
            ReasoningEffort::Auto => None,
            ReasoningEffort::Low => Some("low"),
            ReasoningEffort::Medium => Some("medium"),
            ReasoningEffort::High => Some("high"),
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            ReasoningEffort::Auto => "Auto",
            ReasoningEffort::Low => "Low",
            ReasoningEffort::Medium => "Med",
            ReasoningEffort::High => "High",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChatConfig {
    pub send_shortcut: SendShortcut,
    pub follow_up: FollowUpMode,
    pub tool_calls: ToolCallsDisplay,
    pub default_effort: ReasoningEffort,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProviderConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub removed: bool,
    pub display_name: String,
    pub accent_color: Option<String>,
    pub model: String,
    pub transport: Transport,
    pub binary_path: String,
    pub config_dir: String,
    pub launch_args: String,
    pub env_vars: Vec<(String, String)>,
    pub favorite_models: Vec<String>,
    pub hidden_models: Vec<String>,
    pub custom_models: Vec<String>,
    pub model_order: Vec<String>,
}

impl Default for ProviderConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            removed: false,
            display_name: String::new(),
            accent_color: None,
            model: String::new(),
            transport: Transport::Auto,
            binary_path: String::new(),
            config_dir: String::new(),
            launch_args: String::new(),
            env_vars: Vec::new(),
            favorite_models: Vec::new(),
            hidden_models: Vec::new(),
            custom_models: Vec::new(),
            model_order: Vec::new(),
        }
    }
}

impl ProviderConfig {
    pub fn resolved_display_name(&self, id: ProviderId) -> String {
        let trimmed = self.display_name.trim();
        if trimmed.is_empty() {
            id.label().to_string()
        } else {
            trimmed.to_string()
        }
    }

    pub fn resolved_short_name(&self, id: ProviderId) -> String {
        let trimmed = self.display_name.trim();
        if trimmed.is_empty() {
            id.short_label().to_string()
        } else {
            trimmed.to_string()
        }
    }

    pub fn resolved_accent_hex(&self, id: ProviderId) -> &str {
        self.accent_color
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| id.default_accent_hex())
    }

    pub fn resolved_binary(&self, id: ProviderId) -> Option<PathBuf> {
        let custom = self.binary_path.trim();
        if !custom.is_empty() {
            let expanded = expand_tilde(custom);
            if expanded.is_file() {
                return Some(expanded);
            }
            if let Some(found) = fullapp_platform::tools::find_tool(custom) {
                return Some(found);
            }
            return Some(expanded);
        }
        id.cli().locate()
    }

    pub fn parsed_launch_args(&self) -> Vec<String> {
        split_launch_args(&self.launch_args)
    }

    pub fn extra_env(&self, id: ProviderId) -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = cli_env_for(id)
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect();
        let dir = self.config_dir.trim();
        if !dir.is_empty() {
            let (var, _) = id.config_dir_env();
            out.push((var.to_string(), expand_tilde(dir).display().to_string()));
        }
        for (k, v) in &self.env_vars {
            let key = k.trim();
            if !key.is_empty() {
                out.retain(|(ek, _)| ek != key);
                out.push((key.to_string(), v.clone()));
            }
        }
        out
    }

    /// Returns all known models in T3 Code display order:
    /// favorites first, then visible enabled models (honoring `model_order`), then hidden models.
    /// Uses live CLI-discovered models when available (falling back to catalog only when empty),
    /// stripping redundant effort suffixes (`-low`/`-medium`/`-high`/`-xhigh`) so there are no duplicates.
    pub fn ordered_models(&self, id: ProviderId, discovered: &[String]) -> Vec<String> {
        let mut pool: Vec<String> = Vec::new();
        let push_unique = |pool: &mut Vec<String>, slug: &str| {
            let trimmed = slug.trim();
            if !trimmed.is_empty() && !pool.iter().any(|x| x.eq_ignore_ascii_case(trimmed)) {
                pool.push(trimmed.to_string());
            }
        };
        if !discovered.is_empty() {
            for m in discovered {
                push_unique(&mut pool, strip_effort_suffix(m));
            }
        } else {
            for &m in id.catalog_models() {
                push_unique(&mut pool, strip_effort_suffix(m));
            }
        }
        for m in &self.custom_models {
            push_unique(&mut pool, m);
        }
        let mut ordered = Vec::with_capacity(pool.len());
        for m in &self.model_order {
            let norm = if self.is_custom(m) { m.as_str() } else { strip_effort_suffix(m) };
            if let Some(pos) = pool.iter().position(|x| x.eq_ignore_ascii_case(norm)) {
                ordered.push(pool.remove(pos));
            }
        }
        ordered.extend(pool);
        let mut favs = Vec::new();
        let mut visible = Vec::new();
        let mut hidden = Vec::new();
        for m in ordered {
            if self.is_favorite(&m) {
                favs.push(m);
            } else if self.is_hidden(&m) {
                hidden.push(m);
            } else {
                visible.push(m);
            }
        }
        favs.extend(visible);
        favs.extend(hidden);
        favs
    }

    /// Models shown in the chat composer picker (favorites + visible, excluding hidden).
    pub fn picker_models(&self, id: ProviderId, discovered: &[String]) -> Vec<String> {
        self.ordered_models(id, discovered)
            .into_iter()
            .filter(|m| self.is_favorite(m) || !self.is_hidden(m))
            .collect()
    }

    pub fn is_favorite(&self, slug: &str) -> bool {
        self.favorite_models.iter().any(|m| m == slug)
    }

    pub fn is_hidden(&self, slug: &str) -> bool {
        self.hidden_models.iter().any(|m| m == slug)
    }

    pub fn is_custom(&self, slug: &str) -> bool {
        self.custom_models.iter().any(|m| m == slug)
    }

    pub fn toggle_favorite(&mut self, slug: &str) {
        if let Some(pos) = self.favorite_models.iter().position(|m| m == slug) {
            self.favorite_models.remove(pos);
        } else {
            self.favorite_models.push(slug.to_string());
            self.hidden_models.retain(|m| m != slug);
        }
    }

    pub fn set_hidden(&mut self, slug: &str, hidden: bool) {
        if hidden {
            if !self.is_hidden(slug) {
                self.hidden_models.push(slug.to_string());
            }
            self.favorite_models.retain(|m| !m.eq_ignore_ascii_case(slug));
            if self.model.trim().eq_ignore_ascii_case(slug.trim()) {
                self.model.clear();
            }
        } else {
            self.hidden_models.retain(|m| !m.eq_ignore_ascii_case(slug));
        }
    }

    pub fn add_custom_model(&mut self, slug: &str) -> bool {
        let trimmed = slug.trim();
        if trimmed.is_empty() {
            return false;
        }
        if !self.custom_models.iter().any(|m| m == trimmed) {
            self.custom_models.push(trimmed.to_string());
        }
        self.hidden_models.retain(|m| m != trimmed);
        true
    }

    pub fn remove_custom_model(&mut self, slug: &str) {
        self.custom_models.retain(|m| !m.eq_ignore_ascii_case(slug));
        self.favorite_models.retain(|m| !m.eq_ignore_ascii_case(slug));
        self.hidden_models.retain(|m| !m.eq_ignore_ascii_case(slug));
        self.model_order.retain(|m| !m.eq_ignore_ascii_case(slug));
        if self.model.trim().eq_ignore_ascii_case(slug.trim()) {
            self.model.clear();
        }
    }

    pub fn move_model(&mut self, id: ProviderId, discovered: &[String], slug: &str, up: bool) {
        let mut visible: Vec<String> = self.picker_models(id, discovered);
        let Some(pos) = visible.iter().position(|m| m == slug) else {
            return;
        };
        if up && pos > 0 {
            visible.swap(pos, pos - 1);
        } else if !up && pos + 1 < visible.len() {
            visible.swap(pos, pos + 1);
        } else {
            return;
        }
        self.model_order = visible;
    }
}

fn expand_tilde(raw: &str) -> PathBuf {
    if let Some(rest) = raw.strip_prefix("~/") {
        fullapp_platform::tools::home().join(rest)
    } else if raw == "~" {
        fullapp_platform::tools::home()
    } else {
        PathBuf::from(raw)
    }
}

fn split_launch_args(raw: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    for ch in raw.chars() {
        match quote {
            Some(q) if ch == q => quote = None,
            Some(_) => cur.push(ch),
            None if ch == '\'' || ch == '"' => quote = Some(ch),
            None if ch.is_whitespace() => {
                if !cur.is_empty() {
                    args.push(std::mem::take(&mut cur));
                }
            }
            None => cur.push(ch),
        }
    }
    if !cur.is_empty() {
        args.push(cur);
    }
    args
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PromptsConfig {
    /// Optional instructions appended to Build, Home AI, Design, and Screens system prompts.
    pub global_instructions: String,
    pub build_edit_prompt: String,
    pub build_plan_prompt: String,
    pub home_app_prompt: String,
    pub home_page_prompt: String,
    pub home_component_prompt: String,
    pub home_content_prompt: String,
    pub design_plan_prompt: String,
    pub design_screen_prompt: String,
    pub design_variant_prompt: String,
    pub design_node_edit_prompt: String,
    pub screens_titles_prompt: String,
    pub screens_translate_prompt: String,
}

impl PromptsConfig {
    pub fn resolve<'a>(custom: &'a str, default: &'a str) -> &'a str {
        let trimmed = custom.trim();
        if trimmed.is_empty() {
            default
        } else {
            trimmed
        }
    }

    pub fn customized_count(&self) -> usize {
        [
            &self.global_instructions,
            &self.build_edit_prompt,
            &self.build_plan_prompt,
            &self.home_app_prompt,
            &self.home_page_prompt,
            &self.home_component_prompt,
            &self.home_content_prompt,
            &self.design_plan_prompt,
            &self.design_screen_prompt,
            &self.design_variant_prompt,
            &self.design_node_edit_prompt,
            &self.screens_titles_prompt,
            &self.screens_translate_prompt,
        ]
        .iter()
        .filter(|s| !s.trim().is_empty())
        .count()
    }
}

fn default_idle_timeout_secs() -> u64 {
    180
}
fn default_max_turn_timeout_secs() -> u64 {
    900
}
fn default_completion_timeout_secs() -> u64 {
    600
}
fn default_test_timeout_secs() -> u64 {
    30
}
fn default_max_tokens() -> u32 {
    8192
}
fn default_design_parallel() -> usize {
    8
}
fn default_live_scan_ms() -> u64 {
    300
}
fn default_health_check_interval_secs() -> u64 {
    300
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RuntimeConfig {
    #[serde(default = "default_idle_timeout_secs")]
    pub idle_timeout_secs: u64,
    #[serde(default = "default_max_turn_timeout_secs")]
    pub max_turn_timeout_secs: u64,
    #[serde(default = "default_completion_timeout_secs")]
    pub completion_timeout_secs: u64,
    #[serde(default = "default_test_timeout_secs")]
    pub test_timeout_secs: u64,
    #[serde(default = "default_max_tokens")]
    pub max_tokens: u32,
    #[serde(default = "default_design_parallel")]
    pub design_parallel: usize,
    #[serde(default = "default_live_scan_ms")]
    pub live_scan_ms: u64,
    #[serde(default = "default_health_check_interval_secs")]
    pub health_check_interval_secs: u64,
    #[serde(default = "default_true")]
    pub auto_checkpoint: bool,
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            idle_timeout_secs: default_idle_timeout_secs(),
            max_turn_timeout_secs: default_max_turn_timeout_secs(),
            completion_timeout_secs: default_completion_timeout_secs(),
            test_timeout_secs: default_test_timeout_secs(),
            max_tokens: default_max_tokens(),
            design_parallel: default_design_parallel(),
            live_scan_ms: default_live_scan_ms(),
            health_check_interval_secs: default_health_check_interval_secs(),
            auto_checkpoint: true,
        }
    }
}

impl RuntimeConfig {
    pub fn effective_idle_timeout(&self) -> std::time::Duration {
        std::time::Duration::from_secs(self.idle_timeout_secs.clamp(30, 3600))
    }

    pub fn effective_max_turn_timeout(&self) -> std::time::Duration {
        std::time::Duration::from_secs(self.max_turn_timeout_secs.clamp(60, 7200))
    }

    pub fn effective_completion_timeout(&self) -> std::time::Duration {
        std::time::Duration::from_secs(self.completion_timeout_secs.clamp(15, 3600))
    }

    pub fn effective_test_timeout(&self) -> std::time::Duration {
        std::time::Duration::from_secs(self.test_timeout_secs.clamp(5, 300))
    }

    pub fn effective_max_tokens(&self) -> u32 {
        self.max_tokens.clamp(512, 65536)
    }

    pub fn effective_design_parallel(&self) -> usize {
        self.design_parallel.clamp(1, 16)
    }

    pub fn effective_live_scan(&self) -> std::time::Duration {
        std::time::Duration::from_millis(self.live_scan_ms.clamp(100, 5000))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AiConfig {
    pub active: ProviderId,
    pub providers: BTreeMap<String, ProviderConfig>,
    pub chat: ChatConfig,
    pub prompts: PromptsConfig,
    pub runtime: RuntimeConfig,
    pub chime: bool,
    pub chime_name: String,
}

impl Default for AiConfig {
    fn default() -> Self {
        Self {
            active: ProviderId::Claude,
            providers: BTreeMap::new(),
            chat: ChatConfig::default(),
            prompts: PromptsConfig::default(),
            runtime: RuntimeConfig::default(),
            chime: false,
            chime_name: String::new(),
        }
    }
}

impl AiConfig {
    pub fn provider(&self, id: ProviderId) -> ProviderConfig {
        self.providers.get(id.key()).cloned().unwrap_or_default()
    }

    pub fn provider_mut(&mut self, id: ProviderId) -> &mut ProviderConfig {
        self.providers.entry(id.key().to_string()).or_default()
    }

    pub fn model_for(&self, id: ProviderId) -> String {
        let p = self.provider(id);
        let trimmed = p.model.trim();
        if trimmed.is_empty() || p.is_custom(trimmed) {
            trimmed.to_string()
        } else {
            strip_effort_suffix(trimmed).to_string()
        }
    }

    pub fn set_model(&mut self, id: ProviderId, model: impl Into<String>) {
        let raw = model.into();
        let trimmed = raw.trim();
        let p = self.provider_mut(id);
        p.model = if trimmed.is_empty() || p.is_custom(trimmed) {
            trimmed.to_string()
        } else {
            strip_effort_suffix(trimmed).to_string()
        };
    }

    pub fn transport_for(&self, id: ProviderId) -> Transport {
        self.provider(id).transport
    }

    pub fn set_transport(&mut self, id: ProviderId, transport: Transport) {
        self.provider_mut(id).transport = transport;
    }

    pub fn is_enabled(&self, id: ProviderId) -> bool {
        let p = self.provider(id);
        p.enabled && !p.removed
    }

    pub fn set_enabled(&mut self, id: ProviderId, enabled: bool) {
        let p = self.provider_mut(id);
        p.enabled = enabled;
        if enabled {
            p.removed = false;
        } else if self.active == id {
            if let Some(next) = self.enabled_providers().into_iter().next() {
                self.active = next;
            }
        }
    }

    pub fn is_removed(&self, id: ProviderId) -> bool {
        self.provider(id).removed
    }

    pub fn visible_providers(&self) -> Vec<ProviderId> {
        ALL_PROVIDERS
            .iter()
            .copied()
            .filter(|&p| !self.is_removed(p))
            .collect()
    }

    pub fn enabled_providers(&self) -> Vec<ProviderId> {
        ALL_PROVIDERS
            .iter()
            .copied()
            .filter(|&p| self.is_enabled(p))
            .collect()
    }

    pub fn remove_provider(&mut self, id: ProviderId) {
        let mut p = ProviderConfig::default();
        p.enabled = false;
        p.removed = true;
        self.providers.insert(id.key().to_string(), p);
        if self.active == id {
            if let Some(next) = self
                .enabled_providers()
                .into_iter()
                .next()
                .or_else(|| self.visible_providers().into_iter().next())
            {
                self.active = next;
            }
        }
    }

    pub fn active_model(&self) -> String {
        self.model_for(self.active)
    }

    pub fn active_label(&self) -> String {
        let name = self.provider(self.active).resolved_short_name(self.active);
        let model = self.active_model();
        if model.is_empty() {
            name
        } else {
            format!("{name} · {model}")
        }
    }
}

pub fn vault_dir() -> PathBuf {
    if let Some(dir) = fullapp_store::preference::preferences_directory() {
        return dir.to_path_buf();
    }
    let home = fullapp_platform::tools::home();
    if cfg!(target_os = "macos") {
        home.join("Library/Application Support/FullApp")
    } else {
        home.join(".fullapp")
    }
}

fn secret_name(id: ProviderId) -> String {
    format!("ai:{}", id.key())
}

pub fn load_api_key_at(id: ProviderId, dir: &Path) -> Option<String> {
    Vault::secret(&secret_name(id), dir)
        .load()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

pub fn load_api_key(id: ProviderId) -> Option<String> {
    load_api_key_at(id, &vault_dir())
}

pub fn save_api_key_at(id: ProviderId, key: &str, dir: &Path) -> Result<(), String> {
    let trimmed = key.trim();
    let vault = Vault::secret(&secret_name(id), dir);
    if trimmed.is_empty() {
        vault.clear();
        Ok(())
    } else {
        vault.store(trimmed).map(|_| ()).map_err(|e| e.to_string())
    }
}

pub fn save_api_key(id: ProviderId, key: &str) -> Result<(), String> {
    save_api_key_at(id, key, &vault_dir())
}

pub fn clear_api_key(id: ProviderId) {
    Vault::secret(&secret_name(id), &vault_dir()).clear();
}

pub fn has_stored_api_key(id: ProviderId) -> bool {
    load_api_key(id).is_some()
}

pub fn env_api_key(id: ProviderId) -> Option<String> {
    let vars: &[&str] = match id {
        ProviderId::Claude => &["ANTHROPIC_API_KEY"],
        ProviderId::Codex => &["OPENAI_API_KEY", "CODEX_API_KEY"],
        ProviderId::Gemini | ProviderId::Antigravity => &["GEMINI_API_KEY", "GOOGLE_API_KEY"],
    };
    vars.iter().find_map(|k| {
        std::env::var(k)
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
    })
}

pub fn effective_api_key(id: ProviderId) -> Option<String> {
    load_api_key(id).or_else(|| env_api_key(id))
}

/// Environment variables to pass when spawning a CLI process if the user saved an API key in Vault.
pub fn cli_env_for(id: ProviderId) -> Vec<(&'static str, String)> {
    let Some(key) = load_api_key(id) else {
        return Vec::new();
    };
    vec![(id.api_env_var(), key)]
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct LegacyDesignSettings {
    ai_key: String,
    ai_model: String,
    provider: String,
    claude_model: String,
    codex_model: String,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct LegacyScreenSettings {
    provider: String,
    api_key: String,
    model: String,
    provider_keys: BTreeMap<String, String>,
    provider_models: BTreeMap<String, String>,
}

/// Loads the single studio-wide `AiConfig`, migrating any legacy `design` / `screen` preferences once.
pub fn load_config() -> AiConfig {
    if let Ok(Some(cfg)) = fullapp_store::preference::read_preferences::<AiConfig>(PREF_KEY) {
        return cfg;
    }
    let migrated = migrate_legacy(&vault_dir());
    if let Some(cfg) = migrated {
        let _ = save_config(&cfg);
        return cfg;
    }
    AiConfig::default()
}

pub fn save_config(cfg: &AiConfig) -> Result<(), String> {
    fullapp_store::preference::write_preferences(PREF_KEY, cfg).map_err(|e| e.to_string())
}

fn migrate_legacy(dir: &Path) -> Option<AiConfig> {
    let design = fullapp_store::preference::read_preferences::<LegacyDesignSettings>("design")
        .ok()
        .flatten();
    let screen = fullapp_store::preference::read_preferences::<LegacyScreenSettings>("screen")
        .ok()
        .flatten();
    if design.is_none() && screen.is_none() {
        return None;
    }
    let mut cfg = AiConfig::default();
    if let Some(d) = design {
        if !d.claude_model.trim().is_empty() {
            cfg.set_model(ProviderId::Claude, d.claude_model);
        } else if !d.ai_model.trim().is_empty() {
            cfg.set_model(ProviderId::Claude, d.ai_model);
        }
        if !d.codex_model.trim().is_empty() {
            cfg.set_model(ProviderId::Codex, d.codex_model);
        }
        if !d.ai_key.trim().is_empty() && load_api_key_at(ProviderId::Claude, dir).is_none() {
            let _ = save_api_key_at(ProviderId::Claude, &d.ai_key, dir);
        }
        if let Some(id) = ProviderId::from_key(&d.provider) {
            cfg.active = id;
        }
    }
    if let Some(s) = screen {
        for (k, v) in &s.provider_keys {
            if let Some(id) = ProviderId::from_key(k) {
                if !v.trim().is_empty() && load_api_key_at(id, dir).is_none() {
                    let _ = save_api_key_at(id, v, dir);
                }
            }
        }
        for (k, v) in &s.provider_models {
            if let Some(id) = ProviderId::from_key(k) {
                if !v.trim().is_empty() && cfg.model_for(id).is_empty() {
                    cfg.set_model(id, v);
                }
            }
        }
        if let Some(id) = ProviderId::from_key(&s.provider) {
            if !s.api_key.trim().is_empty() && load_api_key_at(id, dir).is_none() {
                let _ = save_api_key_at(id, &s.api_key, dir);
            }
            if !s.model.trim().is_empty() && cfg.model_for(id).is_empty() {
                cfg.set_model(id, s.model);
            }
        }
    }
    Some(cfg)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_providers_round_trip_and_map_legacy_ids() {
        assert_eq!(ALL_PROVIDERS.len(), 4);
        assert_eq!(ProviderId::from_key("anthropic"), Some(ProviderId::Claude));
        assert_eq!(ProviderId::from_key("openai"), Some(ProviderId::Codex));
        assert_eq!(ProviderId::from_key("google"), Some(ProviderId::Gemini));
        assert_eq!(ProviderId::from_key("agy"), Some(ProviderId::Antigravity));
        let mut cfg = AiConfig::default();
        cfg.active = ProviderId::Gemini;
        cfg.set_model(ProviderId::Gemini, "gemini-2.5-pro");
        cfg.set_transport(ProviderId::Gemini, Transport::Api);
        let json = serde_json::to_string(&cfg).unwrap();
        let back: AiConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(back, cfg);
        assert_eq!(back.active_label(), "Gemini · gemini-2.5-pro");
    }

    #[test]
    fn prompts_and_runtime_config_round_trip_with_defaults_and_clamps() {
        let mut cfg = AiConfig::default();
        assert_eq!(cfg.prompts.customized_count(), 0);
        assert_eq!(cfg.runtime.idle_timeout_secs, 180);
        assert_eq!(cfg.runtime.design_parallel, 8);
        assert!(cfg.runtime.auto_checkpoint);

        cfg.prompts.global_instructions = "Always reply concisely.".into();
        cfg.prompts.build_plan_prompt = "Custom plan prompt".into();
        cfg.runtime.idle_timeout_secs = 240;
        cfg.runtime.design_parallel = 4;
        cfg.runtime.auto_checkpoint = false;

        let json = serde_json::to_string(&cfg).unwrap();
        let back: AiConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(back.prompts, cfg.prompts);
        assert_eq!(back.runtime, cfg.runtime);
        assert_eq!(back.prompts.customized_count(), 2);
        assert_eq!(PromptsConfig::resolve("", "fallback"), "fallback");
        assert_eq!(PromptsConfig::resolve("custom", "fallback"), "custom");

        // Clamping safety
        let mut extreme = RuntimeConfig::default();
        extreme.idle_timeout_secs = 1;
        extreme.design_parallel = 99;
        extreme.max_tokens = 10;
        assert_eq!(extreme.effective_idle_timeout(), std::time::Duration::from_secs(30));
        assert_eq!(extreme.effective_design_parallel(), 16);
        assert_eq!(extreme.effective_max_tokens(), 512);
    }

    #[test]
    fn vault_api_key_round_trips_in_temp_dir() {
        let dir = std::env::temp_dir().join(format!("fullapp-ai-vault-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::env::set_var(fullapp_account::NO_KEYCHAIN_VAR, "1");
        assert_eq!(load_api_key_at(ProviderId::Claude, &dir), None);
        save_api_key_at(ProviderId::Claude, "sk-ant-test", &dir).unwrap();
        assert_eq!(load_api_key_at(ProviderId::Claude, &dir).as_deref(), Some("sk-ant-test"));
        save_api_key_at(ProviderId::Claude, "", &dir).unwrap();
        assert_eq!(load_api_key_at(ProviderId::Claude, &dir), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn t3_style_provider_and_chat_settings_round_trip() {
        let mut cfg = AiConfig::default();
        cfg.chat.send_shortcut = SendShortcut::CmdEnter;
        cfg.chat.follow_up = FollowUpMode::Queue;
        cfg.chat.tool_calls = ToolCallsDisplay::HideSuccessful;
        cfg.chat.default_effort = ReasoningEffort::Low;
        let p = cfg.provider_mut(ProviderId::Codex);
        p.enabled = true;
        p.display_name = "Work Codex".into();
        p.accent_color = Some("#10A37F".into());
        p.binary_path = "/usr/local/bin/codex".into();
        p.config_dir = "~/.codex-work".into();
        p.launch_args = "--flag 'quoted arg'".into();
        p.env_vars = vec![("OPENAI_BASE_URL".into(), "https://api.example.com/v1".into())];
        p.add_custom_model("gpt-6.2-sol");
        p.toggle_favorite("gpt-6.2-sol");
        p.set_hidden("gpt-6.1-sol", true);
        let picker = p.picker_models(
            ProviderId::Codex,
            &["gpt-6.1-sol".into(), "gpt-6.2-sol-high".into(), "gpt-6.2-sol-low".into()],
        );
        assert_eq!(picker, vec!["gpt-6.2-sol".to_string()]);
        assert_eq!(p.parsed_launch_args(), vec!["--flag", "quoted arg"]);

        let json = serde_json::to_string(&cfg).unwrap();
        let back: AiConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(back, cfg);
    }
}
