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
                "claude-sonnet-4-5-20250929",
                "claude-opus-4-5-20251101",
                "claude-haiku-4-5-20251001",
            ],
            ProviderId::Codex => &[
                "gpt-5.4",
                "gpt-5-mini",
                "gpt-5-nano",
                "gpt-5.1-2025-11-13",
            ],
            ProviderId::Gemini => &[
                "gemini-2.5-pro",
                "gemini-2.5-flash",
                "gemini-2.5-flash-lite",
                "gemini-3-flash-preview",
                "gemini-3-pro-preview",
            ],
            ProviderId::Antigravity => &[
                "gemini-3.8-flash-high",
                "gemini-3.8-flash",
                "gemini-2.5-pro",
                "gemini-2.5-flash",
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

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProviderConfig {
    pub model: String,
    pub transport: Transport,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AiConfig {
    pub active: ProviderId,
    pub providers: BTreeMap<String, ProviderConfig>,
    pub chime: bool,
    pub chime_name: String,
}

impl Default for AiConfig {
    fn default() -> Self {
        Self {
            active: ProviderId::Claude,
            providers: BTreeMap::new(),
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
        self.provider(id).model.trim().to_string()
    }

    pub fn set_model(&mut self, id: ProviderId, model: impl Into<String>) {
        self.provider_mut(id).model = model.into().trim().to_string();
    }

    pub fn transport_for(&self, id: ProviderId) -> Transport {
        self.provider(id).transport
    }

    pub fn set_transport(&mut self, id: ProviderId, transport: Transport) {
        self.provider_mut(id).transport = transport;
    }

    pub fn active_model(&self) -> String {
        self.model_for(self.active)
    }

    pub fn active_label(&self) -> String {
        let model = self.active_model();
        if model.is_empty() {
            self.active.short_label().to_string()
        } else {
            format!("{} · {model}", self.active.short_label())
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
}
