use serde::{Deserialize, Serialize};

pub const DEFAULT_ENDPOINT: &str = "https://api.fullapp.dev/v1";
pub const DEFAULT_PROJECT: &str = "6b0b73c70001e554e7e5";
pub const DEFAULT_RECOVERY_URL: &str = "https://fullapp.dev/account/recovery";
pub const ENDPOINT_VAR: &str = "FULLAPP_APPWRITE_ENDPOINT";
pub const PROJECT_VAR: &str = "FULLAPP_APPWRITE_PROJECT";
pub const RECOVERY_VAR: &str = "FULLAPP_ACCOUNT_RECOVERY_URL";
const KEY: &str = "account";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub endpoint: String,
    pub project: String,
    pub recovery_url: String,
}

impl Default for Config {
    fn default() -> Config {
        Config { endpoint: DEFAULT_ENDPOINT.into(), project: DEFAULT_PROJECT.into(), recovery_url: DEFAULT_RECOVERY_URL.into() }
    }
}

fn filled(value: Option<String>) -> Option<String> {
    value.map(|text| text.trim().to_string()).filter(|text| !text.is_empty())
}

impl Config {
    pub fn load() -> Config {
        Config::resolve(&Saved::load(), |name| std::env::var(name).ok())
    }

    pub fn resolve(saved: &Saved, env: impl Fn(&str) -> Option<String>) -> Config {
        let pick = |var: &str, saved: &Option<String>, default: &str| filled(env(var)).or_else(|| filled(saved.clone())).unwrap_or_else(|| default.to_string());
        Config {
            endpoint: pick(ENDPOINT_VAR, &saved.endpoint, DEFAULT_ENDPOINT).trim_end_matches('/').to_string(),
            project: pick(PROJECT_VAR, &saved.project, DEFAULT_PROJECT),
            recovery_url: pick(RECOVERY_VAR, &None, DEFAULT_RECOVERY_URL),
        }
    }

    pub fn host(&self) -> String {
        let rest = self.endpoint.split_once("://").map_or(self.endpoint.as_str(), |(_, rest)| rest);
        rest.split('/').next().unwrap_or(rest).to_string()
    }

    pub fn overridden(var: &str) -> bool {
        filled(std::env::var(var).ok()).is_some()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Saved {
    pub endpoint: Option<String>,
    pub project: Option<String>,
    pub local: bool,
}

impl Saved {
    pub fn load() -> Saved {
        fullapp_store::preference::read_preferences(KEY).ok().flatten().unwrap_or_default()
    }

    pub fn save(&self) -> std::io::Result<()> {
        fullapp_store::preference::write_preferences(KEY, self)
    }
}
