use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct KeyValue {
    pub key: String,
    pub value: String,
}

pub(crate) fn kv(k: &str, v: &str) -> KeyValue {
    KeyValue { key: k.into(), value: v.into() }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ApiVariable {
    pub name: String,
    pub ty: VarType,
    pub is_list: bool,
    pub default: String,
    /// Value used by "Test API Call".
    pub test: String,
}

impl Default for ApiVariable {
    fn default() -> Self {
        ApiVariable { name: String::new(), ty: VarType::String, is_list: false, default: String::new(), test: String::new() }
    }
}

pub const API_METHODS: [&str; 6] = ["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD"];
pub const BODY_TYPES: [&str; 5] = ["JSON", "Text", "X-WWW-FORM-URL-ENCODED", "Multipart", "None"];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ApiCall {
    pub name: String,
    /// API group name; empty when the call is on its own.
    pub group: String,
    pub method: String,
    pub url: String,
    pub headers: Vec<KeyValue>,
    pub query: Vec<KeyValue>,
    pub body_type: String,
    pub body: String,
    pub variables: Vec<ApiVariable>,
    /// Named JSON paths of the response ("Selected").
    pub json_paths: Vec<KeyValue>,
    pub private: bool,
    pub cache: bool,
    pub decode_json: bool,
    pub escape: bool,
    /// "Process Streaming Response" (Advanced Settings; strings 0x1f698, help 0x4add): the endpoint answers with a
    /// stream of Server-Sent Events, which the API Call action processes with its Streaming Response Actions.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub streaming: bool,
    /// The Data Type its response is parsed into (Settings › Best practices › Typed data): the export writes
    /// `<Name>Call.dataType(response)`; empty: the response is only read through its JSON paths.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub response_data_type: String,
}

impl Default for ApiCall {
    fn default() -> Self {
        ApiCall {
            name: String::new(),
            group: String::new(),
            method: "GET".into(),
            url: String::new(),
            headers: vec![],
            query: vec![],
            body_type: "JSON".into(),
            body: String::new(),
            variables: vec![],
            json_paths: vec![],
            private: false,
            cache: false,
            decode_json: true,
            escape: true,
            streaming: false,
            response_data_type: String::new(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ApiGroup {
    pub name: String,
    pub base_url: String,
    pub headers: Vec<KeyValue>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppEvent {
    pub name: String,
    /// "LOCAL" (pages and components listen) or "GLOBAL" (one handler for the whole app).
    pub scope: String,
    pub description: String,
    /// Data type sent with the event; empty for none.
    pub data_type: String,
    pub nullable: bool,
    /// GLOBAL: the action block that handles it.
    pub handler: String,
    /// GLOBAL: wait for the handler before the next event.
    pub wait: bool,
}

impl Default for AppEvent {
    fn default() -> Self {
        AppEvent { name: String::new(), scope: "LOCAL".into(), description: String::new(), data_type: String::new(), nullable: true, handler: String::new(), wait: true }
    }
}

pub const PROVIDERS: [&str; 3] = ["OPENAI", "ANTHROPIC", "GOOGLE"];
pub const RESPONSE_TYPES: [&str; 3] = ["TEXT", "MARKDOWN", "JSON"];

pub fn provider_label(p: &str) -> &'static str {
    match p {
        "ANTHROPIC" => "Anthropic",
        "GOOGLE" => "Google",
        _ => "OpenAI",
    }
}

/// Models offered per provider (ids from the original's text where it names them).
pub fn provider_models(p: &str) -> &'static [&'static str] {
    match p {
        "ANTHROPIC" => &["claude-opus-4-20250514", "claude-sonnet-4-20250514", "claude-3-5-haiku-latest"],
        "GOOGLE" => &["gemini-2.5-flash", "gemini-2.5-flash-lite", "gemini-3.1-pro"],
        _ => &["gpt-4.1", "gpt-4.1-mini", "gpt-5.4-nano"],
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AiAgent {
    pub name: String,
    pub description: String,
    pub provider: String,
    pub model: String,
    pub system_message: String,
    /// Preloaded Messages: key is the role (user or assistant).
    pub preloaded: Vec<KeyValue>,
    pub temperature: f32,
    pub top_p: f32,
    pub max_tokens: u32,
    pub response_type: String,
    pub image: bool,
    pub audio: bool,
    pub video: bool,
    pub pdf: bool,
}

impl Default for AiAgent {
    fn default() -> Self {
        AiAgent {
            name: String::new(),
            description: String::new(),
            provider: "OPENAI".into(),
            model: "gpt-4.1".into(),
            system_message: "You are a helpful assistant.".into(),
            preloaded: vec![],
            temperature: 1.0,
            top_p: 1.0,
            max_tokens: 4096,
            response_type: "TEXT".into(),
            image: false,
            audio: false,
            video: false,
            pdf: false,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EnumDef {
    pub name: String,
    pub values: Vec<String>,
    /// Data Schema folder; empty for none.
    pub folder: String,
}

pub const ENVIRONMENTS: [&str; 2] = ["Production", "Development"];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EnvValue {
    pub name: String,
    pub ty: VarType,
    pub private: bool,
    /// One value per environment, in the order of ENVIRONMENTS.
    pub values: Vec<String>,
}

impl Default for EnvValue {
    fn default() -> Self {
        EnvValue { name: String::new(), ty: VarType::String, private: false, values: vec![String::new(); ENVIRONMENTS.len()] }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PilotTest {
    pub name: String,
    /// What to test, in plain words; parameters are used as {{name}}.
    pub description: String,
    pub params: Vec<KeyValue>,
    pub disabled: bool,
    /// Page id, or None for the project's default route.
    pub entry_page: Option<u64>,
    pub expected_outcome: String,
    pub restart_before_test: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TestGroup {
    pub name: String,
    pub description: String,
    pub tests: Vec<PilotTest>,
}
