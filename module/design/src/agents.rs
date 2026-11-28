use fullapp_i18n::t;
use fullapp_agent::run::ChildSlot;
use fullapp_agent::Cli;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, Default)]
pub enum Provider {
    #[default]
    Auto,
    Claude,
    Codex,
    ApiKey,
    Offline,
}

impl Provider {
    pub fn label(&self) -> String {
        match self {
            Provider::Auto => t!("design-automatic"),
            Provider::Claude => t!("design-claude"),
            Provider::Codex => t!("design-codex"),
            Provider::ApiKey => t!("design-api-key"),
            Provider::Offline => t!("design-provider-offline"),
        }
    }

    pub fn cli(&self) -> Option<Cli> {
        match self {
            Provider::Claude => Some(Cli::Claude),
            Provider::Codex => Some(Cli::Codex),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AgentStatus {
    pub checked: bool,
    pub installed: bool,
    pub logged_in: bool,
    pub plan: String,
    pub path: Option<PathBuf>,
    pub version: String,
    pub models: Vec<(String, String)>,
    pub note: String,
}

pub fn claude_models() -> Vec<(String, String)> {
    std::iter::once((String::new(), t!("design-default")))
        .chain(fullapp_agent::status::CLAUDE_MODELS.iter().map(|(a, b)| (a.to_string(), b.to_string())))
        .collect()
}

fn status_of(cli: Cli) -> AgentStatus {
    let s = fullapp_agent::status::check(cli);
    let models = if s.path.is_none() && cli == Cli::Claude {
        claude_models()
    } else {
        std::iter::once((String::new(), t!("design-default"))).chain(s.models.into_iter().map(|m| (m.id, m.label))).collect()
    };
    AgentStatus { checked: true, installed: s.path.is_some(), logged_in: s.signed_in == Some(true), plan: s.plan, path: s.path, version: s.version, models, note: s.note }
}

pub fn check_claude() -> AgentStatus {
    status_of(Cli::Claude)
}

pub fn check_codex() -> AgentStatus {
    status_of(Cli::Codex)
}

pub fn open_login(provider: Provider) -> Result<(), String> {
    match provider.cli() {
        Some(cli) => fullapp_agent::status::open_sign_in(cli, None),
        None => Ok(()),
    }
}

const PICTURES: &str = "follow their look, layout and content (colours still from the theme's tokens).";

#[allow(clippy::too_many_arguments)]
pub fn ask(provider: Provider, path: &Path, model: &str, effort: Option<&str>, system: &str, user: &str, refs: &[PathBuf], slot: &ChildSlot) -> Result<String, String> {
    let Some(cli) = provider.cli() else { return Err("not an agent".into()) };
    let system = match cli {
        Cli::Codex => format!("{system}\n\nAnswer with the JSON only. Do not run commands or edit files."),
        _ => system.to_string(),
    };
    let dir = std::env::temp_dir().join("screen-designer-agent");
    let question = fullapp_agent::ask::Question { model, effort, system: &system, user, refs, refs_note: PICTURES, dir: &dir, timeout: Duration::from_secs(600), slot };
    fullapp_agent::ask::ask(cli, path, &question)
}
