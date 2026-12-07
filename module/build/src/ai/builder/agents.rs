#![allow(unused_imports)]
use super::*;
use fullapp_agent::turn::{McpServer, Mode, Turn};
use std::path::{Path, PathBuf};

pub fn path_env() -> String {
    fullapp_platform::tools::tool_path()
}

pub use fullapp_agent::gemini::{trust_folder as trust_for_gemini, trusts as gemini_trusts};

pub fn check_all(ai: &mut AiBuilder, ctx: &egui::Context) {
    if *ai.checking.lock().unwrap() {
        return;
    }
    *ai.checking.lock().unwrap() = true;
    ai.checked = true;
    let load_vault = ai.config_loaded;
    let custom_bins: [Option<PathBuf>; 4] = std::array::from_fn(|i| {
        let id = fullapp_agent::provider::ProviderId::from_index(i);
        let pcfg = ai.config.provider(id);
        (!pcfg.binary_path.trim().is_empty()).then(|| pcfg.resolved_binary(id)).flatten()
    });
    let (status, checking, checked_at, ctx) = (ai.status.clone(), ai.checking.clone(), ai.checked_at.clone(), ctx.clone());
    std::thread::spawn(move || {
        let handles: Vec<_> = AGENTS.iter().enumerate().map(|(i, a)| {
            let (status, ctx) = (status.clone(), ctx.clone());
            let a = *a;
            let custom_bin = custom_bins[i].clone();
            std::thread::spawn(move || {
                let found = match custom_bin.as_deref() {
                    Some(bin) if bin.is_file() => fullapp_agent::status::check_at(a, bin),
                    _ => fullapp_agent::status::check(a),
                };
                let api_key = if load_vault {
                    fullapp_agent::provider::load_api_key(fullapp_agent::provider::ProviderId::from_cli(a))
                } else {
                    None
                };
                let s = Status {
                    looked: true,
                    path: found.path,
                    version: found.version,
                    signed_in: found.signed_in,
                    plan: found.plan,
                    models: found.models.into_iter().map(|m| m.id).collect(),
                    test: status.lock().unwrap()[i].test.clone(),
                    testing: false,
                    api_key,
                };
                status.lock().unwrap()[i] = s;
                ctx.request_repaint();
            })
        }).collect();
        for h in handles {
            let _ = h.join();
        }
        *checked_at.lock().unwrap() = Some(std::time::Instant::now());
        *checking.lock().unwrap() = false;
        ctx.request_repaint();
    });
}

pub(crate) fn rules_key(list: &str) -> crate::core::project_setting::Text {
    match list {
        "allow" => crate::core::project_setting::ai::RULES_ALLOW,
        "ask" => crate::core::project_setting::ai::RULES_ASK,
        _ => crate::core::project_setting::ai::RULES_DENY,
    }
}

pub const DEV_TOOLS: [&str; 23] = [
    "mcp__fullapp", "Read", "Edit", "MultiEdit", "Write", "Glob", "Grep", "LS", "TodoWrite", "NotebookEdit", "WebFetch", "WebSearch",
    "Bash(flutter:*)", "Bash(dart:*)", "Bash(ls:*)", "Bash(cat:*)", "Bash(grep:*)", "Bash(find:*)", "Bash(mkdir:*)",
    "Bash(head:*)", "Bash(tail:*)", "Bash(wc:*)", "Bash(pod:*)",
];

pub fn mode_label(mode: &str) -> &'static str {
    match mode {
        "full" => "Full access",
        "plan" => "Ask Agent",
        _ => "Accept edits",
    }
}

pub const RULES_HELP: &str = "Rules are action(target).\n\nFor example: command(git), command(npm run (build|lint|test)), write_file(src/), read_url(google.com), mcp(fullapp/*).\n\nDeny wins over ask, and ask over allow. Anything unlisted defaults to ask, which a panel turn cannot answer, so allow what the agent should be able to run.";

pub const PROTECTED_DENY: [&str; 2] = [
    "write_file(lib/)",
    "write_file(pubspec.yaml)",
];

pub const DEFAULT_ALLOW: [&str; 28] = [
    "mcp(fullapp/*)",
    "command(flutter)", "command(dart)", "command(ls)", "command(cat)", "command(grep)", "command(find)", "command(mkdir)",
    "command(head)", "command(tail)", "command(wc)", "command(pod)", "command(cd)", "command(pwd)", "command(echo)",
    "command(sed)", "command(which)", "command(sort)", "command(uniq)", "command(diff)", "command(test)", "command(true)",
    "command(xargs)", "command(rtk)", "command(git status)", "command(git diff)", "command(git log)", "command(tree)",
];

pub fn rules(p: &crate::core::model::Project, list: &str) -> Vec<String> {
    let text = match rules_key(list).raw(p) {
        Some(t) => t.clone(),
        None if list == "allow" => {
            let mut v: Vec<String> = DEFAULT_ALLOW.iter().map(|s| s.to_string()).collect();
            for old in crate::core::project_setting::ai::ALLOWED.str(p).lines() {
                let r = old.trim().strip_prefix("Bash(").and_then(|x| x.strip_suffix(":*)")).map(|c| format!("command({c})")).unwrap_or_else(|| old.trim().to_string());
                if !r.is_empty() && !v.contains(&r) {
                    v.push(r);
                }
            }
            v.join("\n")
        }
        None => String::new(),
    };
    text.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect()
}

pub fn effective_rules(p: &crate::core::model::Project, once: &[String]) -> (Vec<String>, Vec<String>) {
    let deny = rules(p, "deny");
    let ask = rules(p, "ask");
    let mut allow: Vec<String> = vec![];
    for r in DEFAULT_ALLOW.iter().map(|s| s.to_string()).chain(rules(p, "allow")).chain(once.iter().cloned()) {
        if !deny.contains(&r) && !ask.contains(&r) && !allow.contains(&r) {
            allow.push(r);
        }
    }
    (allow, deny)
}

pub fn flutterflow_tool(name: &str) -> Option<String> {
    fullapp_agent::output::mcp_tool(name, crate::ai::mcp_tools::SERVER).map(|tool| crate::ai::mcp_tools::unprefixed(&tool).to_string())
}

pub fn mcp_server(dir: &Path) -> Option<McpServer> {
    std::env::current_exe().ok().map(|exe| crate::ai::mcp_tools::server_for(&exe, dir))
}

pub fn args(a: Agent, prompt: &str, dir: &Path, model: &str, edit: bool, cont: bool) -> Vec<String> {
    args_for(a, prompt, dir, model, if edit { "edit" } else { "plan" }, cont, &[])
}

pub fn args_for(a: Agent, prompt: &str, dir: &Path, model: &str, mode: &str, cont: bool, allowed: &[String]) -> Vec<String> {
    let allow: Vec<String> = DEFAULT_ALLOW.iter().map(|s| s.to_string()).chain(allowed.iter().cloned()).collect();
    args_rules(a, prompt, dir, model, mode, cont, &allow, &[])
}

#[allow(clippy::too_many_arguments)]
pub fn args_rules(a: Agent, prompt: &str, dir: &Path, model: &str, mode: &str, cont: bool, allow: &[String], deny: &[String]) -> Vec<String> {
    args_rules_with(a, prompt, dir, model, mode, cont, allow, deny, None, &[])
}

#[allow(clippy::too_many_arguments)]
pub fn args_rules_with(
    a: Agent,
    prompt: &str,
    dir: &Path,
    model: &str,
    mode: &str,
    cont: bool,
    allow: &[String],
    deny: &[String],
    effort: Option<&str>,
    extra_args: &[String],
) -> Vec<String> {
    let claude_tools: Vec<&str> = DEV_TOOLS.iter().copied().filter(|t| !t.starts_with("Bash(")).collect();
    let server = mcp_server(dir);
    let mut effective_deny: Vec<String> = deny.to_vec();
    for protected in PROTECTED_DENY {
        if !effective_deny.iter().any(|r| r == protected) {
            effective_deny.push(protected.to_string());
        }
    }
    fullapp_agent::turn::args(
        a,
        &Turn {
            prompt,
            dir,
            model,
            mode: Mode::from_setting(mode),
            cont,
            allow,
            deny: &effective_deny,
            claude_tools: &claude_tools,
            mcp: server.as_ref(),
            effort,
            extra_args,
        },
    )
}

pub fn parse(a: Agent, raw: &str) -> Vec<Line> {
    fullapp_agent::output::parse(a, raw, &flutterflow_tool)
}
