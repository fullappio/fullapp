use std::path::Path;

pub fn split_rule(rule: &str) -> Option<(String, String)> {
    let r = rule.trim();
    let open = r.find('(')?;
    if !r.ends_with(')') {
        return None;
    }
    let action = r[..open].trim().to_lowercase();
    let target = r[open + 1..r.len() - 1].trim().to_string();
    (!action.is_empty()).then_some((action, target))
}

pub fn to_claude(rule: &str) -> Option<String> {
    let Some((action, target)) = split_rule(rule) else {
        return (!rule.trim().is_empty() && !rule.contains(' ')).then(|| rule.trim().to_string());
    };
    Some(match action.as_str() {
        "command" if target.is_empty() || target == "*" => "Bash".into(),
        "command" => format!("Bash({target}:*)"),
        "write_file" => format!("Edit({}**)", target),
        "read_url" => format!("WebFetch(domain:{target})"),
        "mcp" => format!("mcp__{}", target.trim_end_matches("/*").replace('/', "__")),
        _ => rule.trim().to_string(),
    })
}

/// Expands a deny rule into Claude `--disallowedTools` patterns.
/// For `write_file(...)`, blocks BOTH `Edit(...)` and `Write(...)` so generated files cannot be overwritten.
pub fn to_claude_deny(rule: &str) -> Vec<String> {
    if let Some((action, target)) = split_rule(rule) {
        if action == "write_file" && !target.is_empty() {
            let glob = if target.ends_with('/') {
                format!("{target}**")
            } else {
                target
            };
            return vec![format!("Edit({glob})"), format!("Write({glob})")];
        }
    }
    to_claude(rule).into_iter().collect()
}

pub fn to_gemini(rule: &str) -> Option<String> {
    let (action, target) = split_rule(rule)?;
    (action == "command" && !target.is_empty()).then(|| format!("run_shell_command({target})"))
}

pub fn rule_for(tool: &str, input: &serde_json::Value) -> String {
    match tool {
        "Bash" => {
            let cmd = input.get("command").and_then(|x| x.as_str()).unwrap_or("").trim();
            let first = cmd.split_whitespace().next().unwrap_or("");
            let first = first.rsplit('/').next().unwrap_or(first);
            if first.is_empty() { "command(*)".into() } else { format!("command({first})") }
        }
        "Edit" | "Write" | "MultiEdit" | "NotebookEdit" => {
            let path = input.get("file_path").or_else(|| input.get("notebook_path")).and_then(|x| x.as_str()).unwrap_or("");
            let dir = Path::new(path).parent().map(|d| d.display().to_string()).unwrap_or_default();
            format!("write_file({}/)", dir.trim_end_matches('/'))
        }
        "WebFetch" => {
            let url = input.get("url").and_then(|x| x.as_str()).unwrap_or("");
            let host = url.split("://").nth(1).unwrap_or(url).split('/').next().unwrap_or("");
            format!("read_url({host})")
        }
        t if t.starts_with("mcp__") => format!("mcp({}/*)", t.trim_start_matches("mcp__").split("__").next().unwrap_or("")),
        t => t.to_string(),
    }
}
