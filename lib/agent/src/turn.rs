use crate::cli::Cli;
use crate::rules::{to_claude, to_gemini};
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Plan,
    Edit,
    Full,
}

impl Mode {
    pub fn from_setting(mode: &str) -> Mode {
        match mode {
            "plan" => Mode::Plan,
            "full" => Mode::Full,
            _ => Mode::Edit,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct McpServer {
    pub name: String,
    pub command: String,
    pub args: Vec<String>,
}

impl McpServer {
    pub fn claude_config(&self) -> String {
        let mut servers = serde_json::Map::new();
        servers.insert(self.name.clone(), serde_json::json!({ "command": self.command, "args": self.args }));
        serde_json::json!({ "mcpServers": servers }).to_string()
    }
}

pub struct Turn<'a> {
    pub prompt: &'a str,
    pub dir: &'a Path,
    pub model: &'a str,
    pub mode: Mode,
    pub cont: bool,
    pub allow: &'a [String],
    pub deny: &'a [String],
    pub claude_tools: &'a [&'a str],
    pub mcp: Option<&'a McpServer>,
    pub effort: Option<&'a str>,
    pub extra_args: &'a [String],
}

pub(crate) fn model_embeds_effort(model: &str) -> bool {
    let lower = model.trim().to_ascii_lowercase();
    ["-low", "-medium", "-high", "-xhigh", "-max", "-minimal", "-ultrathink"]
        .iter()
        .any(|suffix| lower.ends_with(suffix))
}

pub fn args(cli: Cli, turn: &Turn) -> Vec<String> {
    let edit = turn.mode != Mode::Plan;
    let full = turn.mode == Mode::Full;
    let (prompt, model) = (turn.prompt, turn.model);
    let resolved_effort = turn
        .effort
        .filter(|e| !e.trim().is_empty())
        .unwrap_or(if edit { "medium" } else { "low" });
    let mut v: Vec<String> = vec![];
    let s = |x: &str| x.to_string();
    match cli {
        Cli::Claude => {
            v.extend([s("-p"), s(prompt), s("--output-format"), s("stream-json"), s("--verbose")]);
            if let Some(server) = turn.mcp {
                v.extend([s("--mcp-config"), server.claude_config()]);
            }
            if full {
                v.push(s("--dangerously-skip-permissions"));
            } else {
                v.extend([s("--permission-mode"), s(if edit { "acceptEdits" } else { "plan" })]);
                if edit {
                    v.push(s("--allowedTools"));
                    v.extend(turn.claude_tools.iter().map(|t| s(t)));
                    v.extend(turn.allow.iter().filter_map(|r| to_claude(r)));
                }
            }
            let d: Vec<String> = turn.deny.iter().filter_map(|r| to_claude(r)).collect();
            if !d.is_empty() {
                v.push(s("--disallowedTools"));
                v.extend(d);
            }
            if turn.cont {
                v.push(s("--continue"));
            }
            if !model.is_empty() {
                v.extend([s("--model"), s(model)]);
            }
            v.extend([s("--effort"), s(resolved_effort)]);
            v.extend(turn.extra_args.iter().cloned());
        }
        Cli::Codex => {
            v.extend([s("exec"), s("--json"), s("--skip-git-repo-check")]);
            if full {
                v.push(s("--dangerously-bypass-approvals-and-sandbox"));
            } else {
                v.extend([s("-s"), s(if edit { "workspace-write" } else { "read-only" })]);
                if edit {
                    v.extend([s("-c"), s("sandbox_workspace_write.network_access=true")]);
                }
            }
            v.extend([s("-C"), turn.dir.display().to_string()]);
            if let Some(server) = turn.mcp {
                v.extend([s("-c"), format!("mcp_servers.{}.command={}", server.name, serde_json::json!(server.command))]);
                v.extend([s("-c"), format!("mcp_servers.{}.args={}", server.name, serde_json::json!(server.args))]);
                let approval = if edit { "approve" } else { "auto" };
                v.extend([s("-c"), format!("mcp_servers.{}.default_tools_approval_mode={}", server.name, serde_json::json!(approval))]);
            }
            if !model.is_empty() {
                v.extend([s("-m"), s(model)]);
            }
            v.extend([s("-c"), format!("model_reasoning_effort={}", serde_json::json!(resolved_effort))]);
            v.extend(turn.extra_args.iter().cloned());
            v.push(s(prompt));
        }
        Cli::Gemini => {
            v.extend([s("-p"), s(prompt), s("--approval-mode"), s(if full { "yolo" } else if edit { "auto_edit" } else { "plan" })]);
            v.extend([s("--output-format"), s("stream-json")]);
            if let Some(server) = turn.mcp {
                v.push(format!("--allowed-mcp-server-names={}", server.name));
            }
            if edit && !full {
                for t in turn.allow.iter().filter_map(|r| to_gemini(r)) {
                    v.push(format!("--allowed-tools={t}"));
                }
            }
            if !model.is_empty() {
                v.extend([s("-m"), s(model)]);
            }
            v.extend(turn.extra_args.iter().cloned());
        }
        Cli::Antigravity => {
            v.extend([s("-p"), s(prompt), s("--output-format"), s("stream-json")]);
            if full {
                v.push(s("--dangerously-skip-permissions"));
            } else {
                v.extend([s("--mode"), s(if edit { "auto" } else { "plan" })]);
            }
            if turn.cont {
                v.push(s("--continue"));
            }
            if !model.is_empty() {
                v.extend([s("--model"), s(model)]);
            }
            let extra_has_effort = turn
                .extra_args
                .iter()
                .any(|a| a == "--effort" || a.starts_with("--effort="));
            if !model_embeds_effort(model) && !extra_has_effort {
                v.extend([s("--effort"), s(resolved_effort)]);
            }
            v.extend(turn.extra_args.iter().cloned());
        }
    }
    v
}
