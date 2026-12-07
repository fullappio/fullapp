use crate::cli::Cli;
use crate::rules::rule_for;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    User,
    Agent,
    Delta,
    Blocked,
    Tool,
    Info,
    Error,
}

#[derive(Clone, Debug)]
pub struct Line {
    pub role: Role,
    pub text: String,
    pub tool: Option<ToolCall>,
}

pub fn line(role: Role, text: impl Into<String>) -> Line {
    Line { role, text: text.into(), tool: None }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolState {
    Running,
    Complete,
    Failed,
}

#[derive(Clone, Debug)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub shell: bool,
    pub input: String,
    pub output: String,
    pub state: ToolState,
}

pub type ProjectTool<'a> = &'a dyn Fn(&str) -> Option<String>;

pub fn short(s: &str, n: usize) -> String {
    let t = s.trim();
    if t.chars().count() > n {
        format!("{}…", t.chars().take(n).collect::<String>())
    } else {
        t.to_string()
    }
}

pub fn value_text(value: &serde_json::Value) -> String {
    value.as_str().map(String::from).unwrap_or_else(|| serde_json::to_string_pretty(value).unwrap_or_default())
}

fn extract_what(input: &serde_json::Value) -> &str {
    const KEYS: &[&str] = &[
        "toolSummary",
        "summary",
        "title",
        "description",
        "command",
        "CommandLine",
        "command_line",
        "file_path",
        "filePath",
        "Path",
        "TargetFile",
        "AbsolutePath",
        "path",
        "file",
        "DirectoryPath",
        "query",
        "Query",
        "pattern",
        "Pattern",
        "name",
        "page",
        "widget_id",
        "url",
        "Url",
    ];
    if let Some(s) = input.as_str().map(str::trim).filter(|s| !s.is_empty()) {
        return s;
    }
    if let Some(found) = KEYS
        .iter()
        .find_map(|key| input.get(*key).and_then(|v| v.as_str()).map(str::trim).filter(|s| !s.is_empty()))
    {
        return found;
    }
    for nested in ["input", "arguments", "parameters", "args", "metadata"] {
        if let Some(sub) = input.get(nested) {
            let found = extract_what(sub);
            if !found.is_empty() {
                return found;
            }
        }
    }
    ""
}

fn step_id(su: &serde_json::Value) -> String {
    for key in ["id", "step_id", "call_id", "tool_call_id", "step_index", "index"] {
        if let Some(v) = su.get(key) {
            if let Some(s) = v.as_str().map(str::trim).filter(|s| !s.is_empty()) {
                return s.to_string();
            }
            if let Some(n) = v.as_u64() {
                return format!("step-{n}");
            }
            if let Some(n) = v.as_i64() {
                return format!("step-{n}");
            }
        }
    }
    String::new()
}

fn is_shell_tool_name(name: &str) -> bool {
    matches!(
        name,
        "Bash"
            | "bash"
            | "run_command"
            | "run_shell_command"
            | "shell_command"
            | "command_execution"
            | "exec_command"
            | "shell"
            | "Run command"
    )
}

fn tool_line(project_tool: ProjectTool, id: &str, name: &str, input: &serde_json::Value, output: String, state: ToolState) -> Line {
    let shell = is_shell_tool_name(name);
    let detail = input.as_str().map(String::from).unwrap_or_else(|| serde_json::to_string_pretty(input).unwrap_or_default());
    let what = extract_what(input);
    let title = project_tool(name).map(|t| format!("✦ {t}")).unwrap_or_else(|| name.to_string());
    Line { role: Role::Tool, text: format!("{title} {}", short(what, 120)).trim_end().to_string(),
        tool: Some(ToolCall { id: id.into(), name: name.into(), shell, input: detail, output, state }) }
}

pub fn finalize_running_tools(chat: &mut [Line], failed: bool) {
    let target = if failed { ToolState::Failed } else { ToolState::Complete };
    for l in chat.iter_mut().rev().take_while(|l| l.role != Role::User) {
        if let Some(tool) = l.tool.as_mut() {
            if tool.state == ToolState::Running {
                tool.state = target;
            }
        }
    }
}

pub fn append_lines(chat: &mut Vec<Line>, lines: Vec<Line>, plain: bool) {
    for incoming in lines {
        if let Some(tool) = &incoming.tool {
            let turn_start = chat
                .iter()
                .rposition(|l| l.role == Role::User)
                .map(|i| i + 1)
                .unwrap_or(0);
            let prev_idx = if !tool.id.is_empty() {
                chat[turn_start..]
                    .iter()
                    .rposition(|l| l.tool.as_ref().is_some_and(|t| t.id == tool.id))
                    .map(|off| turn_start + off)
            } else {
                None
            }
            .or_else(|| {
                // Fallback when a CLI omits step/call IDs (e.g. Antigravity ACTIVE -> DONE):
                // merge completion/update into the most recent still-running tool of the same name.
                if tool.state != ToolState::Running || tool.id.is_empty() {
                    chat[turn_start..]
                        .iter()
                        .rposition(|l| {
                            l.tool.as_ref().is_some_and(|t| {
                                t.state == ToolState::Running
                                    && (tool.name.is_empty() || t.name == tool.name)
                            })
                        })
                        .map(|off| turn_start + off)
                } else {
                    None
                }
            });
            if let Some(previous) = prev_idx.and_then(|idx| chat.get_mut(idx)) {
                let old = previous.tool.as_mut().unwrap();
                if !tool.id.is_empty() && old.id.is_empty() {
                    old.id = tool.id.clone();
                }
                if !tool.name.is_empty() {
                    old.name = tool.name.clone();
                    old.shell = tool.shell;
                    if !tool.input.is_empty() && tool.input != "null" && tool.input != "{}" {
                        old.input = tool.input.clone();
                    }
                    if incoming.text.len() >= previous.text.len() || previous.text == old.name {
                        previous.text = incoming.text;
                    }
                }
                old.state = tool.state;
                if !tool.output.is_empty() {
                    old.output = tool.output.clone();
                }
                continue;
            }
        }
        if matches!(incoming.role, Role::Agent | Role::Delta)
            || (incoming.role == Role::Info && (incoming.text == "Done" || incoming.text.starts_with("Done · ")))
        {
            finalize_running_tools(chat, false);
        }
        match chat.last_mut() {
            Some(last) if incoming.role == Role::Delta && last.role == Role::Agent => last.text.push_str(&incoming.text),
            _ if incoming.role == Role::Delta => chat.push(line(Role::Agent, incoming.text)),
            Some(last) if plain && last.role == Role::Agent && incoming.role == Role::Agent => {
                last.text.push('\n'); last.text.push_str(&incoming.text);
            }
            _ => chat.push(incoming),
        }
    }
}

pub fn parse(cli: Cli, raw: &str, project_tool: ProjectTool) -> Vec<Line> {
    let raw = raw.trim_end();
    if raw.trim().is_empty() {
        return vec![];
    }
    let Ok(v) = serde_json::from_str::<serde_json::Value>(raw) else {
        return vec![line(Role::Agent, raw)];
    };
    let tool_line = |id: &str, name: &str, input: &serde_json::Value, output: String, state: ToolState| tool_line(project_tool, id, name, input, output, state);
    let t = v.get("type").and_then(|x| x.as_str()).unwrap_or("");
    let mut out = vec![];
    if cli == Cli::Antigravity { if let Some(ev) = v.get("event").and_then(|x| x.as_str()) {
        match ev {
            "init" => {}
            "step_update" => {
                let su = v.get("step_update").cloned().unwrap_or_default();
                let kind = su.get("step_type").and_then(|x| x.as_str()).unwrap_or("");
                let state = su.get("state").and_then(|x| x.as_str()).unwrap_or("");
                match kind {
                    "agent_response" | "planner_response" => {
                        if let Some(d) = su.get("text_delta").and_then(|x| x.as_str()) {
                            if !d.is_empty() {
                                out.push(line(Role::Delta, d));
                            }
                        } else if state == "DONE" {
                            if let Some(txt) = su.get("text").or_else(|| su.get("content")).and_then(|x| x.as_str()) {
                                if !txt.trim().is_empty() {
                                    out.push(line(Role::Agent, txt));
                                }
                            }
                        }
                    }
                    "user_input" | "thinking" | "thought" | "status" | "checkpoint" | "metadata" | "" => {}
                    other if state == "ACTIVE" || state == "DONE" || state == "ERROR" => {
                        let name = su.get("tool_name").and_then(|x| x.as_str()).unwrap_or(other);
                        let sid = step_id(&su);
                        let input_val = su
                            .get("input")
                            .or_else(|| su.get("arguments"))
                            .or_else(|| su.get("parameters"))
                            .unwrap_or(&su);
                        let output_val = su
                            .get("output")
                            .or_else(|| su.get("result"))
                            .or_else(|| su.get("error"))
                            .map(value_text)
                            .unwrap_or_default();
                        out.push(tool_line(
                            &sid,
                            name,
                            input_val,
                            output_val,
                            if state == "ACTIVE" { ToolState::Running } else if state == "ERROR" { ToolState::Failed } else { ToolState::Complete },
                        ));
                    }
                    _ => {}
                }
            }
            "result" => {
                let r = v.get("result").cloned().unwrap_or_default();
                let status = r.get("status").and_then(|x| x.as_str()).unwrap_or("");
                if status != "SUCCESS" && !status.is_empty() {
                    out.push(line(Role::Error, format!("Antigravity finished with status {status}")));
                }
                let secs = r.get("duration_seconds").and_then(|x| x.as_f64()).map(|d| format!(" · {d:.0} s")).unwrap_or_default();
                out.push(line(Role::Info, format!("Done{secs}")));
            }
            "error" => out.push(line(Role::Error, v.pointer("/error/message").or_else(|| v.get("message")).and_then(|x| x.as_str()).unwrap_or("Antigravity reported an error."))),
            _ => {}
        }
        out.retain(|l| !l.text.is_empty());
        return out;
    }}
    match (cli, t) {
        (Cli::Gemini, "init") => {},
        (Cli::Gemini, "message") => {
            if v.get("role").and_then(|x| x.as_str()) == Some("assistant") {
                out.push(line(if v.get("delta").and_then(|x| x.as_bool()).unwrap_or(false) { Role::Delta } else { Role::Agent },
                    v.get("content").and_then(|x| x.as_str()).unwrap_or("")));
            }
        }
        (Cli::Gemini, "tool_use") => out.push(tool_line(
            v.get("tool_id").and_then(|x| x.as_str()).unwrap_or(""),
            v.get("tool_name").and_then(|x| x.as_str()).unwrap_or("tool"),
            v.get("parameters").unwrap_or(&serde_json::Value::Null), String::new(), ToolState::Running)),
        (Cli::Gemini, "tool_result") => out.push(tool_line(
            v.get("tool_id").and_then(|x| x.as_str()).unwrap_or(""), "", &serde_json::Value::Null,
            v.get("output").or_else(|| v.get("error")).map(value_text).unwrap_or_default(),
            if v.get("status").and_then(|x| x.as_str()) == Some("error") { ToolState::Failed } else { ToolState::Complete })),
        (Cli::Gemini, "result") => {
            if v.get("status").and_then(|x| x.as_str()) == Some("error") {
                out.push(line(Role::Error, v.pointer("/error/message").and_then(|x| x.as_str()).unwrap_or("Gemini reported an error.")));
            } else { out.push(line(Role::Info, "Done")); }
        }
        (_, "assistant") => {
            for c in v.pointer("/message/content").and_then(|x| x.as_array()).cloned().unwrap_or_default() {
                match c.get("type").and_then(|x| x.as_str()) {
                    Some("text") => out.push(line(Role::Agent, c.get("text").and_then(|x| x.as_str()).unwrap_or(""))),
                    Some("tool_use") => {
                        let raw = c.get("name").and_then(|x| x.as_str()).unwrap_or("tool");
                        let input = c.get("input").cloned().unwrap_or_default();
                        out.push(tool_line(c.get("id").and_then(|x| x.as_str()).unwrap_or(""), raw, &input, String::new(), ToolState::Running));
                    }
                    _ => {}
                }
            }
        }
        (_, "result") => {
            let cost = v.get("total_cost_usd").and_then(|x| x.as_f64()).map(|c| format!(" · ${c:.4}")).unwrap_or_default();
            let secs = v.get("duration_ms").and_then(|x| x.as_f64()).map(|d| format!(" · {:.0} s", d / 1000.0)).unwrap_or_default();
            let mut seen = vec![];
            for d in v.get("permission_denials").and_then(|x| x.as_array()).cloned().unwrap_or_default() {
                let rule = rule_for(d.get("tool_name").and_then(|x| x.as_str()).unwrap_or(""), &d.get("tool_input").cloned().unwrap_or_default());
                if !rule.is_empty() && !seen.contains(&rule) {
                    seen.push(rule.clone());
                    out.push(line(Role::Blocked, rule));
                }
            }
            if v.get("is_error").and_then(|x| x.as_bool()).unwrap_or(false) {
                out.push(line(Role::Error, v.get("result").and_then(|x| x.as_str()).unwrap_or("The agent stopped with an error.")));
            }
            out.push(line(Role::Info, format!("Done{secs}{cost}")));
        }
        (Cli::Claude, "system") => {
            if let Some(m) = v.get("model").and_then(|x| x.as_str()) {
                out.push(line(Role::Info, format!("Session started · {m}")));
            }
        }
        (_, "user") => {
            for c in v.pointer("/message/content").and_then(|x| x.as_array()).into_iter().flatten() {
                if c.get("type").and_then(|x| x.as_str()) == Some("tool_result") {
                    out.push(tool_line(c.get("tool_use_id").and_then(|x| x.as_str()).unwrap_or(""), "", &serde_json::Value::Null,
                        c.get("content").map(value_text).unwrap_or_default(),
                        if c.get("is_error").and_then(|x| x.as_bool()).unwrap_or(false) { ToolState::Failed } else { ToolState::Complete }));
                }
            }
        }
        (_, "item.completed") | (_, "item.started") | (_, "item.updated") => {
            let item = v.get("item").cloned().unwrap_or_default();
            let done = t == "item.completed";
            match item.get("type").and_then(|x| x.as_str()) {
                Some("agent_message") if done => out.push(line(Role::Agent, item.get("text").and_then(|x| x.as_str()).unwrap_or(""))),
                Some("error") if done => out.push(line(Role::Info, format!("Codex: {}", item.get("message").and_then(|x| x.as_str()).unwrap_or("")))),
                Some("command_execution") => out.push(tool_line(item.get("id").and_then(|x| x.as_str()).unwrap_or(""), "command_execution",
                    item.get("command").unwrap_or(&serde_json::Value::Null), item.get("aggregated_output").map(value_text).unwrap_or_default(),
                    if item.get("exit_code").and_then(|x| x.as_i64()).is_some_and(|c| c != 0) || item.get("status").and_then(|x| x.as_str()) == Some("failed") { ToolState::Failed }
                    else if done { ToolState::Complete } else { ToolState::Running })),
                Some("mcp_tool_call") => {
                    let server = item.get("server").and_then(|x| x.as_str()).unwrap_or("MCP");
                    let tool = item.get("tool").and_then(|x| x.as_str()).unwrap_or("tool");
                    let detail = item
                        .get("error")
                        .filter(|v| !v.is_null())
                        .or_else(|| item.get("result").filter(|v| !v.is_null()))
                        .map(value_text)
                        .unwrap_or_default();
                    out.push(tool_line(item.get("id").and_then(|x| x.as_str()).unwrap_or(""), &format!("mcp__{server}__{tool}"),
                        item.get("arguments").unwrap_or(&serde_json::Value::Null), detail,
                        if item.get("status").and_then(|x| x.as_str()) == Some("failed") || item.get("error").is_some_and(|v| !v.is_null()) { ToolState::Failed }
                        else if done { ToolState::Complete } else { ToolState::Running }));
                }
                Some("file_change") if done => {
                    let files: Vec<String> = item.get("changes").and_then(|x| x.as_array()).cloned().unwrap_or_default().iter().filter_map(|c| c.get("path").and_then(|x| x.as_str()).map(String::from)).collect();
                    out.push(line(Role::Tool, format!("edit {}", files.join(", "))));
                }
                _ => {}
            }
        }
        (_, "turn.completed") => out.push(line(Role::Info, "Done")),
        (_, "turn.failed") | (_, "error") => {
            let m = v.pointer("/error/message").or_else(|| v.get("message")).and_then(|x| x.as_str()).unwrap_or("The agent reported an error.");
            out.push(line(Role::Error, m));
        }
        (_, "thread.started") | (_, "turn.started") => {}
        _ => {
            fn find(v: &serde_json::Value, depth: usize) -> Option<String> {
                if depth > 4 {
                    return None;
                }
                for k in ["text", "content", "message", "result"] {
                    if let Some(s) = v.get(k).and_then(|x| x.as_str()) {
                        if !s.trim().is_empty() {
                            return Some(s.to_string());
                        }
                    }
                }
                match v {
                    serde_json::Value::Object(m) => m.values().find_map(|x| find(x, depth + 1)),
                    serde_json::Value::Array(a) => a.iter().find_map(|x| find(x, depth + 1)),
                    _ => None,
                }
            }
            if let Some(s) = find(&v, 0) {
                out.push(line(Role::Agent, s));
            }
        }
    }
    out.retain(|l| l.tool.is_some() || !l.text.trim().is_empty());
    out
}

pub fn model_refused(text: &str) -> bool {
    let t = text.to_lowercase();
    t.contains("model") && (t.contains("not supported") || t.contains("not found") || t.contains("does not exist") || t.contains("invalid model"))
}

pub fn needs_sign_in(text: &str) -> bool {
    let t = text.to_lowercase();
    ["not logged in", "please log in", "please login", "/login", "authenticat", "unauthorized", "401", "invalid api key", "api key", "sign in", "credentials", "auth method"].iter().any(|w| t.contains(w))
}

pub fn asks_permission(text: &str) -> bool {
    let t = text.to_lowercase();
    ["permission", "approve", "approval", "allow me", "grant", "authoriz", "autoris"].iter().any(|w| t.contains(w))
}

pub fn mcp_tool(name: &str, server: &str) -> Option<String> {
    let rest = name.trim_start_matches("mcp").trim_start_matches('_');
    let rest = if name.starts_with("mcp_") { rest } else { name };
    let tail = rest.strip_prefix(server)?;
    if !tail.starts_with('_') {
        return None;
    }
    let tool = tail.trim_start_matches('_');
    (!tool.is_empty() && tool.chars().all(|c| c.is_ascii_alphanumeric() || "_.-".contains(c))).then(|| tool.to_string())
}
