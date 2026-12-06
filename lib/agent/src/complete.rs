//! Unified single-request AI completion (text / vision / JSON) used by Design and Screens.
//!
//! Routes automatically to either:
//! - the active provider's direct HTTP API (Anthropic / OpenAI / Google Gemini), OR
//! - the active provider's local CLI (`ask::ask`),
//! respecting `ProviderConfig::transport` (`Auto`, `Cli`, `Api`).

use crate::ask::{self, Question};
use crate::provider::{effective_api_key, AiConfig, ProviderId, Transport};
use crate::run::ChildSlot;
use crate::status;
use base64::Engine as _;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Clone, Debug)]
pub enum ImageInput {
    /// A file path on disk (PNG / JPEG / GIF / WEBP).
    Path(PathBuf),
    /// A `data:image/...;base64,...` data URL.
    DataUrl(String),
}

#[derive(Clone, Debug)]
pub struct CompletionRequest {
    pub system: String,
    pub user: String,
    pub images: Vec<ImageInput>,
    pub images_note: String,
    pub json_only: bool,
    pub effort: Option<String>,
    pub max_tokens: u32,
    pub timeout: Duration,
}

impl Default for CompletionRequest {
    fn default() -> Self {
        Self {
            system: String::new(),
            user: String::new(),
            images: Vec::new(),
            images_note: String::new(),
            json_only: false,
            effort: None,
            max_tokens: 8192,
            timeout: Duration::from_secs(600),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResolvedRoute {
    Cli { provider: ProviderId, path: PathBuf, model: String },
    Api { provider: ProviderId, key: String, model: String },
}

impl ResolvedRoute {
    pub fn label(&self) -> String {
        match self {
            ResolvedRoute::Cli { provider, .. } => provider.short_label().to_string(),
            ResolvedRoute::Api { provider, .. } => format!("{} (API)", provider.short_label()),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProviderProbe {
    pub looked: bool,
    pub cli_path: Option<PathBuf>,
    pub cli_signed_in: Option<bool>,
    pub api_key: Option<String>,
}

/// Non-blocking route resolution using pre-probed CLI/API status (safe to call on the UI thread).
pub fn resolve_route_cached(
    cfg: &AiConfig,
    provider: ProviderId,
    probe: &ProviderProbe,
) -> Option<ResolvedRoute> {
    let model = cfg.model_for(provider);
    let transport = cfg.transport_for(provider);
    let cli_route = || {
        let pcfg = cfg.provider(provider);
        let path = if !pcfg.binary_path.trim().is_empty() {
            pcfg.resolved_binary(provider)?
        } else {
            probe.cli_path.clone().or_else(|| {
                (!probe.looked).then(|| provider.cli().locate()).flatten()
            })?
        };
        (probe.cli_signed_in != Some(false)).then(|| ResolvedRoute::Cli {
            provider,
            path,
            model: model.clone(),
        })
    };
    let api_route = || {
        probe
            .api_key
            .clone()
            .filter(|k| !k.trim().is_empty())
            .or_else(|| crate::provider::env_api_key(provider))
            .map(|key| ResolvedRoute::Api {
                provider,
                key,
                model: model.clone(),
            })
    };
    match transport {
        Transport::Cli => cli_route(),
        Transport::Api => api_route(),
        Transport::Auto => api_route().or_else(cli_route),
    }
}

/// Resolves whether a provider can answer a completion request right now (runs CLI login check; call off the UI thread).
pub fn resolve_route(cfg: &AiConfig, provider: ProviderId) -> Option<ResolvedRoute> {
    let model = cfg.model_for(provider);
    let transport = cfg.transport_for(provider);
    let cli_route = || {
        let cli = provider.cli();
        let path = cfg.provider(provider).resolved_binary(provider)?;
        let login = status::login(cli, &path);
        (login.signed_in != Some(false)).then(|| ResolvedRoute::Cli {
            provider,
            path,
            model: model.clone(),
        })
    };
    let api_route = || {
        effective_api_key(provider).map(|key| ResolvedRoute::Api {
            provider,
            key,
            model: model.clone(),
        })
    };
    match transport {
        Transport::Cli => cli_route(),
        Transport::Api => api_route(),
        Transport::Auto => api_route().or_else(cli_route),
    }
}

/// Checks if the active provider (or any fallback when `allow_fallback` is true) has a route.
pub fn resolve(cfg: &AiConfig, allow_fallback: bool) -> Option<ResolvedRoute> {
    if let Some(route) = resolve_route(cfg, cfg.active) {
        return Some(route);
    }
    if allow_fallback {
        for p in crate::provider::ALL_PROVIDERS {
            if p != cfg.active {
                if let Some(route) = resolve_route(cfg, p) {
                    return Some(route);
                }
            }
        }
    }
    None
}

/// Executes a completion request through the unified AI Provider.
pub fn complete(
    cfg: &AiConfig,
    req: &CompletionRequest,
    slot: Option<&ChildSlot>,
) -> Result<String, String> {
    let route = resolve(cfg, false).ok_or_else(|| {
        format!(
            "{} isn't configured yet. Sign in to its CLI or add an API key in Preferences › AI Providers (or set {}).",
            cfg.active.label(),
            cfg.active.api_env_var()
        )
    })?;
    let mut effective = req.clone();
    let global = cfg.prompts.global_instructions.trim();
    if !global.is_empty() {
        if effective.system.trim().is_empty() {
            effective.system = global.to_string();
        } else {
            effective.system = format!("{}\n\n{global}", effective.system);
        }
    }
    let defaults = CompletionRequest::default();
    if effective.max_tokens == defaults.max_tokens {
        effective.max_tokens = cfg.runtime.effective_max_tokens();
    }
    if effective.timeout == defaults.timeout {
        effective.timeout = cfg.runtime.effective_completion_timeout();
    }
    complete_with(&route, &effective, slot)
}

pub fn complete_with(
    route: &ResolvedRoute,
    req: &CompletionRequest,
    slot: Option<&ChildSlot>,
) -> Result<String, String> {
    match route {
        ResolvedRoute::Api { provider, key, model } => call_http(*provider, key, model, req),
        ResolvedRoute::Cli { provider, path, model } => call_cli(*provider, path, model, req, slot),
    }
}

pub fn complete_json(
    cfg: &AiConfig,
    req: &CompletionRequest,
    slot: Option<&ChildSlot>,
) -> Result<Value, String> {
    let text = complete(cfg, req, slot)?;
    extract_json(&text)
}

pub fn extract_json(text: &str) -> Result<Value, String> {
    let start = text.find('{').ok_or_else(|| "Provider returned no JSON object".to_string())?;
    let end = text.rfind('}').ok_or_else(|| "Incomplete JSON response".to_string())?;
    let slice = text.get(start..=end).ok_or_else(|| "Incomplete JSON response".to_string())?;
    serde_json::from_str(slice).map_err(|e| format!("Provider returned invalid JSON: {e}"))
}

pub fn test_provider(provider: ProviderId, cfg: &AiConfig) -> Result<String, String> {
    let route = resolve_route(cfg, provider).ok_or_else(|| {
        format!(
            "Not ready: sign in to {} or add an API key ({})",
            provider.cli().name(),
            provider.api_env_var()
        )
    })?;
    let req = CompletionRequest {
        system: "Reply with OK only.".into(),
        user: "Reply with the single word OK.".into(),
        effort: Some("low".into()),
        max_tokens: 32,
        timeout: cfg.runtime.effective_test_timeout(),
        ..Default::default()
    };
    let reply = complete_with(&route, &req, None)?;
    let trimmed = reply.trim();
    if trimmed.is_empty() {
        Err("Empty reply".into())
    } else {
        Ok(format!("Connected via {} ({})", route.label(), trimmed.lines().next().unwrap_or("OK")))
    }
}

fn call_cli(
    provider: ProviderId,
    path: &Path,
    model: &str,
    req: &CompletionRequest,
    slot: Option<&ChildSlot>,
) -> Result<String, String> {
    let dir = std::env::temp_dir().join("fullapp-ai-ask");
    let _ = std::fs::create_dir_all(&dir);
    let mut temp_files = Vec::new();
    let mut refs = Vec::new();
    for (i, img) in req.images.iter().enumerate() {
        match img {
            ImageInput::Path(p) if p.exists() => refs.push(p.clone()),
            ImageInput::DataUrl(url) => {
                if let Ok((mime, data)) = parse_data_url(url) {
                    if let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(data) {
                        let ext = mime.strip_prefix("image/").unwrap_or("png");
                        let tmp = dir.join(format!("img-{}-{i}.{ext}", std::process::id()));
                        if std::fs::write(&tmp, bytes).is_ok() {
                            refs.push(tmp.clone());
                            temp_files.push(tmp);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    let system = if req.json_only {
        if req.system.trim().is_empty() {
            "Answer with valid JSON only. Do not run commands or edit files.".to_string()
        } else {
            format!("{}\n\nAnswer with valid JSON only. Do not run commands or edit files.", req.system)
        }
    } else {
        req.system.clone()
    };
    let default_slot = ChildSlot::default();
    let slot = slot.unwrap_or(&default_slot);
    let question = Question {
        model,
        effort: req.effort.as_deref(),
        system: &system,
        user: &req.user,
        refs: &refs,
        refs_note: &req.images_note,
        dir: &dir,
        timeout: req.timeout,
        slot,
    };
    let res = ask::ask(provider.cli(), path, &question);
    for tmp in temp_files {
        let _ = std::fs::remove_file(tmp);
    }
    res
}

fn media_type_from_path(p: &Path) -> Option<&'static str> {
    match p.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "gif" => Some("image/gif"),
        "webp" => Some("image/webp"),
        _ => None,
    }
}

pub fn parse_data_url(src: &str) -> Result<(&str, &str), String> {
    let (prefix, data) = src.split_once(',').ok_or_else(|| "Invalid AI image".to_string())?;
    let mime = prefix
        .strip_prefix("data:")
        .and_then(|p| p.strip_suffix(";base64"))
        .filter(|m| m.starts_with("image/"))
        .ok_or_else(|| "Expected an embedded base64 image".to_string())?;
    Ok((mime, data))
}

fn encode_image(img: &ImageInput) -> Result<(String, String), String> {
    match img {
        ImageInput::DataUrl(url) => {
            let (mime, data) = parse_data_url(url)?;
            Ok((mime.to_string(), data.to_string()))
        }
        ImageInput::Path(path) => {
            let mime = media_type_from_path(path).ok_or_else(|| format!("Unsupported image: {}", path.display()))?;
            let bytes = std::fs::read(path).map_err(|e| format!("Could not read {}: {e}", path.display()))?;
            Ok((mime.to_string(), base64::engine::general_purpose::STANDARD.encode(bytes)))
        }
    }
}

fn response_json(response: fullapp_platform::http::Response) -> Result<Value, String> {
    let status = response.status();
    let body: Value = response
        .json()
        .map_err(|_| "Provider returned a non-JSON response".to_string())?;
    if !status.is_success() {
        let msg = body
            .pointer("/error/message")
            .and_then(Value::as_str)
            .unwrap_or("Request rejected");
        return Err(format!("Provider error {status}: {msg}"));
    }
    Ok(body)
}

fn call_http(
    provider: ProviderId,
    key: &str,
    model: &str,
    req: &CompletionRequest,
) -> Result<String, String> {
    let model = if model.trim().is_empty() {
        provider.default_api_model()
    } else {
        model.trim()
    };
    let client = fullapp_platform::http::client().map_err(|e| e.to_string())?;
    let user_text = if !req.images.is_empty() && !req.images_note.is_empty() {
        format!("{}\n\nThe pictures above are references from the person: {}", req.user, req.images_note)
    } else {
        req.user.clone()
    };
    let response = match provider {
        ProviderId::Claude => {
            let mut content = Vec::new();
            for img in &req.images {
                if let Ok((mime, data)) = encode_image(img) {
                    content.push(json!({
                        "type": "image",
                        "source": { "type": "base64", "media_type": mime, "data": data }
                    }));
                }
            }
            content.push(json!({ "type": "text", "text": user_text }));
            let mut body = json!({
                "model": model,
                "max_tokens": req.max_tokens.max(256),
                "messages": [{ "role": "user", "content": content }]
            });
            if !req.system.trim().is_empty() {
                body["system"] = json!(req.system);
            }
            client
                .post("https://api.anthropic.com/v1/messages")
                .header("x-api-key", key.trim())
                .header("anthropic-version", "2023-06-01")
                .timeout(req.timeout)
                .json(&body)
                .send()
        }
        ProviderId::Codex => {
            let mut content = vec![json!({ "type": "text", "text": user_text })];
            for img in &req.images {
                if let Ok((mime, data)) = encode_image(img) {
                    content.push(json!({
                        "type": "image_url",
                        "image_url": { "url": format!("data:{mime};base64,{data}") }
                    }));
                }
            }
            let mut messages = Vec::new();
            if !req.system.trim().is_empty() {
                messages.push(json!({ "role": "system", "content": req.system }));
            }
            messages.push(json!({ "role": "user", "content": content }));
            client
                .post("https://api.openai.com/v1/chat/completions")
                .bearer_auth(key.trim())
                .timeout(req.timeout)
                .json(&json!({
                    "model": model,
                    "max_completion_tokens": req.max_tokens.max(256),
                    "messages": messages
                }))
                .send()
        }
        ProviderId::Gemini | ProviderId::Antigravity => {
            if !model.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')) {
                return Err(format!("Invalid Gemini model ID: {model}"));
            }
            let mut parts = vec![json!({ "text": user_text })];
            for img in &req.images {
                if let Ok((mime, data)) = encode_image(img) {
                    parts.push(json!({ "inlineData": { "mimeType": mime, "data": data } }));
                }
            }
            let mut body = json!({
                "contents": [{ "parts": parts }]
            });
            if !req.system.trim().is_empty() {
                body["systemInstruction"] = json!({ "parts": [{ "text": req.system }] });
            }
            if req.json_only {
                body["generationConfig"] = json!({ "responseMimeType": "application/json" });
            }
            client
                .post(format!(
                    "https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent"
                ))
                .header("x-goog-api-key", key.trim())
                .timeout(req.timeout)
                .json(&body)
                .send()
        }
    }
    .map_err(|e| format!("Provider request failed: {}", e.without_url()))?;

    let body = response_json(response)?;
    let text = match provider {
        ProviderId::Claude => body.get("content").and_then(Value::as_array).map(|c| {
            c.iter()
                .filter_map(|x| x.get("text").and_then(Value::as_str))
                .collect::<Vec<_>>()
                .join("\n")
        }),
        ProviderId::Codex => body
            .pointer("/choices/0/message/content")
            .and_then(Value::as_str)
            .map(str::to_owned),
        ProviderId::Gemini | ProviderId::Antigravity => body
            .pointer("/candidates/0/content/parts")
            .and_then(Value::as_array)
            .map(|c| {
                c.iter()
                    .filter_map(|x| x.get("text").and_then(Value::as_str))
                    .collect::<Vec<_>>()
                    .join("\n")
            }),
    }
    .filter(|t| !t.trim().is_empty())
    .ok_or_else(|| "Provider returned no text".to_string())?;
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_json_handles_fences_and_rejects_broken_text() {
        assert_eq!(
            extract_json("```json\n{\"titles\":[]}\n```").unwrap(),
            json!({ "titles": [] })
        );
        for bad in ["no result", "} incomplete {", "{invalid}", "{"] {
            assert!(extract_json(bad).is_err(), "{bad}");
        }
        assert_eq!(parse_data_url("data:image/png;base64,AA==").unwrap(), ("image/png", "AA=="));
        assert!(parse_data_url("file:text/plain,AA==").is_err());
    }
}
