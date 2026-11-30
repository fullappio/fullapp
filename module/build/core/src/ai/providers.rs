//! AI providers and their default models.
//!
//! The provider ids, labels, default models and environment variables follow T3 Code
//! (https://github.com/pingdotgg/t3code, MIT License, Copyright (c) 2026 T3 Tools Inc.).
//! Only factual identifiers are adapted here; no T3 Code source is copied.

use crate::core::model::Project;
use crate::core::project_setting::ai;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnvironmentField {
    pub name: &'static str,
    pub label: &'static str,
    pub sensitive: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Provider {
    pub id: &'static str,
    pub label: &'static str,
    pub default_model: &'static str,
    pub models: &'static [&'static str],
    pub environment: &'static [EnvironmentField],
    pub docs: &'static str,
    pub featured: bool,
}

const fn field(name: &'static str, label: &'static str, sensitive: bool) -> EnvironmentField {
    EnvironmentField { name, label, sensitive }
}

pub const PROVIDERS: &[Provider] = &[
    Provider {
        id: "codex",
        label: "Codex",
        default_model: "gpt-6-astra",
        models: &["gpt-6-astra", "gpt-6.1-sol", "gpt-6-luna", "gpt-5.6-sol", "gpt-5.6-terra"],
        environment: &[field("OPENAI_API_KEY", "OpenAI API key", true)],
        docs: "https://developers.openai.com/codex/cli",
        featured: true,
    },
    Provider {
        id: "claudeAgent",
        label: "Claude",
        default_model: "claude-opus-5-5",
        models: &["claude-opus-5-5", "claude-sonnet-5-5", "claude-haiku-5-5", "claude-fable-5-2", "claude-opus-4-6", "claude-sonnet-4-6"],
        environment: &[field("ANTHROPIC_API_KEY", "Anthropic API key", true)],
        docs: "https://docs.claude.com/en/docs/claude-code",
        featured: true,
    },
    Provider {
        id: "antigravity",
        label: "Antigravity",
        default_model: "gemini-3.8-flash-high",
        models: &["gemini-3.8-flash-high", "gemini-3.8-flash", "gemini-3.8-flash-medium", "gemini-3.8-flash-low", "gemini-4-carbon", "gemini-4-argon"],
        environment: &[field("GEMINI_API_KEY", "Gemini API key", true)],
        docs: "https://antigravity.google/product/antigravity-cli",
        featured: true,
    },
    Provider {
        id: "gemini",
        label: "Gemini CLI",
        default_model: "gemini-3.8-flash-high",
        models: &["gemini-3.8-flash-high", "gemini-3.8-flash", "gemini-3.8-flash-medium", "gemini-3.8-flash-low", "gemini-3.1-pro-high", "gemini-3.1-pro-low"],
        environment: &[field("GEMINI_API_KEY", "Gemini API key", true)],
        docs: "https://github.com/google-gemini/gemini-cli",
        featured: true,
    },
    Provider {
        id: "cursor",
        label: "Cursor",
        default_model: "auto",
        models: &["auto", "composer-2", "composer-1.5", "claude-opus-4-6", "claude-sonnet-4-6"],
        environment: &[field("CURSOR_API_KEY", "Cursor API key", true)],
        docs: "https://cursor.com/docs",
        featured: true,
    },
    Provider {
        id: "grok",
        label: "Grok",
        default_model: "grok-build",
        models: &["grok-build", "grok-4", "grok-4-fast"],
        environment: &[field("XAI_API_KEY", "xAI API key", true)],
        docs: "https://docs.x.ai",
        featured: true,
    },
    Provider {
        id: "kiro",
        label: "Kiro",
        default_model: "default",
        models: &["default"],
        environment: &[field("KIRO_API_KEY", "Kiro API key", true)],
        docs: "https://kiro.dev/docs",
        featured: false,
    },
    Provider {
        id: "muse",
        label: "Muse Code",
        default_model: "default",
        models: &["default"],
        environment: &[],
        docs: "https://muse.dev",
        featured: false,
    },
    Provider {
        id: "pi",
        label: "Pi",
        default_model: "default",
        models: &["default"],
        environment: &[],
        docs: "https://pi.dev",
        featured: false,
    },
    Provider {
        id: "opencode",
        label: "OpenCode",
        default_model: "openai/gpt-5",
        models: &["openai/gpt-5", "opencode/big-pickle"],
        environment: &[],
        docs: "https://opencode.ai/docs",
        featured: false,
    },
    Provider {
        id: "acpRegistry",
        label: "ACP Registry",
        default_model: "default",
        models: &["default"],
        environment: &[],
        docs: "https://agentclientprotocol.com",
        featured: false,
    },
    Provider {
        id: "fx",
        label: "fx",
        default_model: "default",
        models: &["default"],
        environment: &[],
        docs: "https://fx.sh",
        featured: false,
    },
];

pub fn find(id: &str) -> Option<&'static Provider> {
    let id = id.trim();
    PROVIDERS.iter().find(|provider| provider.id.eq_ignore_ascii_case(id) || provider.label.eq_ignore_ascii_case(id))
}

/// The provider FullApp uses when the agent's own provider has not been chosen.
pub fn for_agent(agent: &str) -> &'static Provider {
    match agent {
        "claude" => find("claudeAgent"),
        "codex" => find("codex"),
        "gemini" => find("gemini"),
        "antigravity" => find("antigravity"),
        _ => find(agent),
    }
    .unwrap_or(&PROVIDERS[0])
}

pub fn selected(p: &Project, agent: &str) -> String {
    let chosen = ai::provider(agent).str(p).trim().to_string();
    if chosen.is_empty() { for_agent(agent).id.to_string() } else { chosen }
}

pub fn default_model(p: &Project, agent: &str) -> String {
    find(&selected(p, agent)).map(|provider| provider.default_model.to_string()).unwrap_or_default()
}

/// Chooses a provider for one agent. An empty model takes the provider's default model.
pub fn choose(p: &mut Project, agent: &str, provider: &str) {
    let Some(found) = find(provider) else { return };
    ai::provider(agent).set(p, found.id);
    if ai::model(agent).str(p).trim().is_empty() {
        ai::model(agent).set(p, found.default_model);
    }
}

pub fn config(p: &Project, agent: &str) -> String {
    ai::provider_config(agent).str(p).to_string()
}

pub fn set_config(p: &mut Project, agent: &str, text: &str) {
    ai::provider_config(agent).set(p, text.trim().to_string());
}

/// The providers written in the Providers field: one provider id per line, optionally followed by
/// its model (`codex gpt-6-astra`). Unknown ids are kept so a newer provider can be written by hand.
pub fn listed(p: &Project) -> Vec<(String, String)> {
    ai::PROVIDERS.str(p).lines().filter_map(|line| {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') { return None; }
        let mut parts = line.splitn(2, [' ', '\t']);
        let id = parts.next().unwrap_or_default().trim().to_string();
        let model = parts.next().unwrap_or_default().trim().to_string();
        let model = if model.is_empty() { find(&id).map(|p| p.default_model.to_string()).unwrap_or_default() } else { model };
        (!id.is_empty()).then_some((id, model))
    }).collect()
}

pub fn set_listed(p: &mut Project, providers: &[(String, String)]) {
    let text = providers.iter().map(|(id, model)| if model.is_empty() { id.clone() } else { format!("{id} {model}") }).collect::<Vec<_>>().join("\n");
    ai::PROVIDERS.set(p, text);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_fullapp_agent_has_a_catalogued_default_provider() {
        for agent in ["claude", "codex", "gemini", "antigravity"] {
            let provider = for_agent(agent);
            assert!(PROVIDERS.iter().any(|p| p.id == provider.id), "{agent}");
            assert!(!provider.default_model.is_empty(), "{agent}");
        }
        assert_eq!(for_agent("claude").id, "claudeAgent");
        assert_eq!(for_agent("codex").default_model, "gpt-6-astra");
        assert_eq!(find("Claude").map(|p| p.id), Some("claudeAgent"));
        assert!(find("Claude").unwrap().models.contains(&"claude-opus-5-5"));
    }

    #[test]
    fn choosing_a_provider_fills_an_empty_model_and_the_list_field_round_trips() {
        let mut p = Project::blank("Providers");
        assert_eq!(selected(&p, "claude"), "claudeAgent");
        choose(&mut p, "claude", "cursor");
        assert_eq!(selected(&p, "claude"), "cursor");
        assert_eq!(ai::model("claude").str(&p), "auto");
        choose(&mut p, "claude", "grok");
        assert_eq!(ai::model("claude").str(&p), "auto", "an existing model is kept");
        set_config(&mut p, "claude", "CURSOR_API_KEY=abc");
        assert_eq!(config(&p, "claude"), "CURSOR_API_KEY=abc");
        set_listed(&mut p, &[("codex".into(), "gpt-6-luna".into()), ("custom".into(), String::new())]);
        assert_eq!(listed(&p), vec![("codex".into(), "gpt-6-luna".into()), ("custom".into(), String::new())]);
        assert!(ai::PROVIDERS.str(&p).contains("codex gpt-6-luna"));
    }
}