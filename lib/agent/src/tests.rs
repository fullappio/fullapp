#![cfg(unix)]

use crate::cli::Cli;
use crate::output::{append_lines, line, parse, Role, ToolState};
use crate::run::{run, stop, stream, ChildSlot, Options, RunError};
use crate::status::{login, models, version};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("fullapp-agent-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn script(dir: &Path, name: &str, body: &str) -> PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path
}

fn no_tools(_: &str) -> Option<String> {
    None
}

#[test]
fn a_fake_cli_is_found_and_says_its_version() {
    let dir = scratch("find");
    let claude = script(&dir, "claude", "echo 'claude 9.9.9 (Claude Code)'\necho second line");
    assert_eq!(fullapp_platform::tools::find_in("claude", &[dir.join("none"), dir.clone()]), Some(claude.clone()));
    assert_eq!(fullapp_platform::tools::find_in("codex", std::slice::from_ref(&dir)), None);
    assert_eq!(version(&claude), "claude 9.9.9 (Claude Code)");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn sign_in_is_read_from_each_agents_own_status() {
    let dir = scratch("login");
    let max = script(&dir, "claude-max", r#"echo '{"loggedIn": true, "authMethod": "claude.ai", "subscriptionType": "max"}'"#);
    let l = login(Cli::Claude, &max);
    assert_eq!((l.signed_in, l.plan.as_str(), l.note.as_str()), (Some(true), "Max", ""));
    let api = script(&dir, "claude-api", r#"echo 'note' ; echo '{"loggedIn": true, "authMethod": "console_api_key"}'"#);
    assert_eq!(login(Cli::Claude, &api).plan, "API key");
    let out = script(&dir, "claude-out", "echo '{\"loggedIn\": false}'\nexit 1");
    let l = login(Cli::Claude, &out);
    assert_eq!((l.signed_in, l.note.as_str()), (Some(false), "Not signed in."));
    let chatgpt = script(&dir, "codex-in", "echo 'Logged in using ChatGPT'");
    let l = login(Cli::Codex, &chatgpt);
    assert_eq!((l.signed_in, l.plan.as_str()), (Some(true), "ChatGPT"));
    let not = script(&dir, "codex-out", "echo 'Not logged in' >&2\nexit 1");
    assert_eq!(login(Cli::Codex, &not).signed_in, Some(false));
    let listed = script(&dir, "codex-models", r#"echo '{"models": [{"slug": "gpt-9", "display_name": "GPT-9"}, {"slug": "gpt-x", "visibility": "hide"}]}'"#);
    let m = models(Cli::Codex, &listed);
    assert_eq!(m.iter().map(|m| (m.id.as_str(), m.label.as_str())).collect::<Vec<_>>(), [("gpt-9", "GPT-9")]);
    let agy = script(&dir, "agy", "printf 'gemini-3-pro\\tGemini 3 Pro\\nheader line\\n'");
    assert_eq!(models(Cli::Antigravity, &agy).iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), ["gemini-3-pro"]);
    assert_eq!(models(Cli::Claude, &max).first().map(|m| m.id.as_str()), Some("claude-opus-5-5"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_run_gets_its_input_and_a_silent_one_times_out() {
    let dir = scratch("timeout");
    let echo = script(&dir, "echo-agent", "cat\necho err >&2\nexit 3");
    let o = run(Command::new(&echo), Options { stdin: Some("the request"), timeout: Duration::from_secs(10), slot: None }).unwrap();
    assert_eq!((o.code, o.stdout.as_str(), o.stderr.as_str()), (Some(3), "the request", "err\n"));
    assert!(!o.success());
    let slow = script(&dir, "slow-agent", "sleep 30");
    let started = Instant::now();
    let e = run(Command::new(&slow), Options::timeout(Duration::from_millis(300))).unwrap_err();
    assert_eq!(e, RunError::TimedOut(0));
    assert!(started.elapsed() < Duration::from_secs(10));
    assert_eq!(e.to_string(), "no answer after 0 s");
    assert!(matches!(run(Command::new(dir.join("missing")), Options::timeout(Duration::from_secs(1))), Err(RunError::Start(_))));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn stop_ends_the_agent_and_what_it_started() {
    let dir = scratch("stop");
    let agent = script(&dir, "busy-agent", &format!("sleep 60 &\nprintf '%s' $! > {}\nwait", dir.join("child.pid").display()));
    let slot: ChildSlot = Arc::new(Mutex::new(None));
    let s2 = slot.clone();
    let handle = std::thread::spawn(move || run(Command::new(&agent), Options { stdin: None, timeout: Duration::from_secs(60), slot: Some(&s2) }));
    let deadline = Instant::now() + Duration::from_secs(10);
    while !dir.join("child.pid").exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    let started = Instant::now();
    stop(&slot);
    assert_eq!(handle.join().unwrap().unwrap_err(), RunError::Stopped);
    assert!(started.elapsed() < Duration::from_secs(10));
    let pid = std::fs::read_to_string(dir.join("child.pid")).unwrap();
    let alive = Command::new("/bin/kill").args(["-0", pid.trim()]).stderr(std::process::Stdio::null()).status().unwrap().success();
    assert!(!alive, "the agent's own child must be stopped too");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_streamed_turn_is_read_line_by_line_and_can_be_cancelled() {
    let dir = scratch("stream");
    let agent = script(&dir, "codex", r#"echo '{"type":"item.completed","item":{"type":"agent_message","text":"Done it"}}'
echo 'warning on stderr' >&2
echo '{"type":"turn.completed"}'"#);
    let chat = Arc::new(Mutex::new(vec![line(Role::User, "Go")]));
    let errors = Arc::new(Mutex::new(vec![]));
    let (c2, e2) = (chat.clone(), errors.clone());
    let slot: ChildSlot = Default::default();
    let s = stream(Command::new(&agent), &slot, move |l| {
        let lines = parse(Cli::Codex, &l, &no_tools);
        append_lines(&mut c2.lock().unwrap(), lines, !l.starts_with('{'));
    }, move |l| e2.lock().unwrap().push(l)).unwrap();
    assert_eq!(s.wait(|| true), Some(0));
    let chat = chat.lock().unwrap();
    assert_eq!(chat.iter().map(|l| (l.role, l.text.as_str())).collect::<Vec<_>>(), [(Role::User, "Go"), (Role::Agent, "Done it"), (Role::Info, "Done")]);
    assert_eq!(*errors.lock().unwrap(), ["warning on stderr"]);
    let silent = script(&dir, "silent", "sleep 60");
    let s = stream(Command::new(&silent), &slot, |_| {}, |_| {}).unwrap();
    let started = Instant::now();
    let mut asked = 0;
    let code = s.wait(|| {
        asked += 1;
        asked < 3
    });
    assert_eq!(code, None);
    assert!(started.elapsed() < Duration::from_secs(10));
    assert!(slot.lock().unwrap().is_none());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn each_agents_events_are_read_as_chat_lines() {
    let project = |name: &str| crate::output::mcp_tool(name, "fullapp");
    let l = parse(Cli::Claude, r#"{"type":"assistant","message":{"content":[{"type":"text","text":"Hello"},{"type":"tool_use","id":"t1","name":"mcp__fullapp__add_page","input":{"name":"Booking"}}]}}"#, &project);
    assert_eq!(l.len(), 2);
    assert_eq!((l[0].role, l[0].text.as_str()), (Role::Agent, "Hello"));
    assert_eq!(l[1].text, "✦ add_page Booking");
    let r = parse(Cli::Claude, r#"{"type":"result","result":"x","permission_denials":[{"tool_name":"Bash","tool_input":{"command":"npm test"}}],"total_cost_usd":0.01,"duration_ms":2000}"#, &no_tools);
    assert_eq!((r[0].role, r[0].text.as_str()), (Role::Blocked, "command(npm)"));
    assert_eq!(r[1].text, "Done · 2 s · $0.0100");
    let g = parse(Cli::Gemini, r#"{"type":"tool_result","tool_id":"g1","status":"error","output":"boom"}"#, &no_tools);
    assert_eq!(g[0].tool.as_ref().unwrap().state, ToolState::Failed);
    assert_eq!(parse(Cli::Antigravity, r#"{"event":"step_update","step_update":{"step_type":"agent_response","state":"ACTIVE","text_delta":"OK"}}"#, &no_tools)[0].role, Role::Delta);
    assert_eq!(parse(Cli::Gemini, "plain words", &no_tools)[0].role, Role::Agent);
    let cx_err = parse(Cli::Codex, r#"{"type":"item.completed","item":{"id":"m1","type":"mcp_tool_call","server":"fullapp","tool":"build_get_schema","arguments":{"kind":"Container"},"result":null,"error":{"message":"approval denied"},"status":"failed"}}"#, &project);
    assert_eq!(cx_err[0].tool.as_ref().unwrap().state, ToolState::Failed);
    assert!(cx_err[0].tool.as_ref().unwrap().output.contains("approval denied"));
    assert!(crate::output::needs_sign_in("Error: Not logged in. Please run /login"));
    assert!(crate::output::model_refused("The 'gpt-6' model is not supported when using Codex with a ChatGPT account."));
}

#[test]
fn rules_and_command_lines_follow_each_agent() {
    use crate::rules::{to_claude, to_gemini};
    use crate::turn::{args, McpServer, Mode, Turn};
    assert_eq!(to_claude("command(git)").as_deref(), Some("Bash(git:*)"));
    assert_eq!(to_claude("mcp(fullapp/*)").as_deref(), Some("mcp__fullapp"));
    assert_eq!(to_gemini("command(flutter)").as_deref(), Some("run_shell_command(flutter)"));
    let server = McpServer { name: "fullapp".into(), command: "/bin/fullapp".into(), args: vec!["--mcp-server".into(), "/p".into()] };
    assert_eq!(server.claude_config(), r#"{"mcpServers":{"fullapp":{"args":["--mcp-server","/p"],"command":"/bin/fullapp"}}}"#);
    let allow = vec!["command(flutter)".to_string()];
    let turn = |mode| Turn { prompt: "hi", dir: Path::new("/p"), model: "", mode, cont: true, allow: &allow, deny: &[], claude_tools: &["Read"], mcp: Some(&server), effort: None, extra_args: &[] };
    let c = args(Cli::Claude, &turn(Mode::Edit));
    assert_eq!(c[..2], ["-p", "hi"]);
    assert!(c.contains(&"Bash(flutter:*)".into()) && c.contains(&"Read".into()) && c.contains(&"--continue".into()) && c.contains(&"--mcp-config".into()));
    let x = args(Cli::Codex, &turn(Mode::Plan));
    assert!(x.contains(&"read-only".into()) && x.last() == Some(&"hi".to_string()) && !x.contains(&"--continue".into()));
    assert!(x.contains(&r#"mcp_servers.fullapp.command="/bin/fullapp""#.to_string()));
    assert!(x.contains(&r#"mcp_servers.fullapp.default_tools_approval_mode="auto""#.to_string()));
    assert!(x.contains(&r#"model_reasoning_effort="low""#.to_string()));
    let xe = args(Cli::Codex, &turn(Mode::Edit));
    assert!(xe.contains(&r#"mcp_servers.fullapp.default_tools_approval_mode="approve""#.to_string()));
    assert!(xe.contains(&r#"model_reasoning_effort="medium""#.to_string()));
    assert!(c.windows(2).any(|w| w == ["--effort", "medium"]));
    assert!(args(Cli::Claude, &turn(Mode::Plan)).windows(2).any(|w| w == ["--effort", "low"]));
    assert!(args(Cli::Gemini, &turn(Mode::Full)).contains(&"yolo".into()));
    assert!(args(Cli::Gemini, &turn(Mode::Edit)).contains(&"--allowed-tools=run_shell_command(flutter)".into()));
    let ae = args(Cli::Antigravity, &turn(Mode::Edit));
    assert!(ae.contains(&"auto".into()) && ae.windows(2).any(|w| w == ["--effort", "medium"]));
    assert!(args(Cli::Antigravity, &turn(Mode::Plan)).windows(2).any(|w| w == ["--effort", "low"]));
    let agy_with_effort_model = Turn { model: "gemini-4-neon-high", ..turn(Mode::Edit) };
    let agy_args = args(Cli::Antigravity, &agy_with_effort_model);
    assert!(
        agy_args.windows(2).any(|w| w == ["--model", "gemini-4-neon"]),
        "Antigravity must normalize model to base slug without effort suffix: {agy_args:?}"
    );
    assert!(
        agy_args.windows(2).any(|w| w == ["--effort", "medium"]),
        "Antigravity must pass chosen --effort alongside base model: {agy_args:?}"
    );
    let agy_list = crate::status::agy_models(
        "gemini-4-neon-low\tGemini 4 Neon Low\ngemini-4-neon-medium\tGemini 4 Neon Med\ngemini-4-neon-high\tGemini 4 Neon High\ngemini-4-neon-xhigh\tGemini 4 Neon XHigh\nclaude-opus-5-5-high\tClaude Opus 5.5\n",
    );
    assert_eq!(
        agy_list.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(),
        vec!["gemini-4-neon", "claude-opus-5-5"]
    );
    let custom_extra = vec!["--verbose-flag".to_string()];
    let custom_turn = Turn { effort: Some("high"), extra_args: &custom_extra, ..turn(Mode::Edit) };
    let cx_custom = args(Cli::Codex, &custom_turn);
    assert!(cx_custom.contains(&r#"model_reasoning_effort="high""#.to_string()));
    assert!(cx_custom.contains(&"--verbose-flag".to_string()));
}

#[test]
fn a_single_request_gets_the_agents_answer() {
    let dir = scratch("ask");
    let claude = script(&dir, "claude", r#"read -r request
printf '{"type":"result","is_error":false,"result":"answer to %s"}' "$request""#);
    let slot: ChildSlot = Default::default();
    let q = crate::ask::Question { model: "", effort: Some("low"), system: "rules", user: "the request", refs: &[], refs_note: "", dir: &dir.join("work"), timeout: Duration::from_secs(20), slot: &slot };
    assert_eq!(crate::ask::ask(Cli::Claude, &claude, &q).unwrap(), "answer to the request");
    let failing = script(&dir, "claude-error", r#"echo '{"is_error":true,"result":"Credit balance is too low"}'; exit 1"#);
    assert_eq!(crate::ask::ask(Cli::Claude, &failing, &q).unwrap_err(), "Claude: Credit balance is too low");
    let codex = script(&dir, "codex", r#"while [ "$1" != "-o" ]; do shift; done; cat > /dev/null; echo '{"ok":1}' > "$2""#);
    assert_eq!(crate::ask::ask(Cli::Codex, &codex, &q).unwrap().trim(), r#"{"ok":1}"#);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_mcp_server_answers_json_rpc_line_by_line() {
    use crate::mcp::{serve, ServerInfo, Tool, Tools};
    struct Echo;
    impl Tools for Echo {
        fn list(&self) -> Vec<Tool> {
            vec![Tool { name: "echo".into(), description: "Says it back".into(), input_schema: serde_json::json!({ "type": "object" }) }]
        }
        fn call(&self, name: &str, a: &serde_json::Value) -> Result<String, String> {
            match name {
                "echo" => Ok(a["text"].as_str().unwrap_or("").to_string()),
                other => Err(format!("unknown tool {other}")),
            }
        }
    }
    let input = [
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}"#,
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        "not json",
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"echo","arguments":{"text":"hi"}}}"#,
        r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"nope"}}"#,
        r#"{"jsonrpc":"2.0","id":5,"method":"resources/list"}"#,
    ].join("\n");
    let mut out = Vec::new();
    serve(&ServerInfo { name: "fullapp".into(), version: "1.2.3".into() }, &Echo, input.as_bytes(), &mut out);
    let replies: Vec<serde_json::Value> = String::from_utf8(out).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert_eq!(replies.len(), 5, "notifications and lines that aren't JSON get no answer");
    assert_eq!(replies[0]["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(replies[0]["result"]["serverInfo"]["version"], "1.2.3");
    assert_eq!(replies[1]["result"]["tools"][0]["inputSchema"]["type"], "object");
    assert_eq!(replies[2]["result"]["content"][0]["text"], "hi");
    assert_eq!(replies[3]["result"]["isError"], true);
    assert_eq!(replies[4]["error"]["code"], -32601);
}

#[test]
fn resolve_route_cached_respects_transport_and_probe() {
    use crate::complete::{resolve_route_cached, ProviderProbe, ResolvedRoute};
    use crate::provider::{AiConfig, ProviderId, Transport};
    let mut cfg = AiConfig::default();
    let probe = ProviderProbe {
        looked: true,
        cli_path: Some(PathBuf::from("/usr/local/bin/codex")),
        cli_signed_in: Some(true),
        api_key: Some("sk-test".into()),
    };
    cfg.set_transport(ProviderId::Codex, Transport::Auto);
    assert!(matches!(resolve_route_cached(&cfg, ProviderId::Codex, &probe), Some(ResolvedRoute::Api { .. })));
    cfg.set_transport(ProviderId::Codex, Transport::Cli);
    assert!(matches!(resolve_route_cached(&cfg, ProviderId::Codex, &probe), Some(ResolvedRoute::Cli { .. })));
    cfg.set_transport(ProviderId::Codex, Transport::Api);
    assert!(matches!(resolve_route_cached(&cfg, ProviderId::Codex, &probe), Some(ResolvedRoute::Api { .. })));
    let signed_out = ProviderProbe { cli_signed_in: Some(false), api_key: None, ..probe };
    cfg.set_transport(ProviderId::Codex, Transport::Cli);
    assert!(resolve_route_cached(&cfg, ProviderId::Codex, &signed_out).is_none());
}

#[test]
fn speed_mcp_roundtrip_and_cached_route_stay_within_budget() {
    use crate::complete::{resolve_route_cached, ProviderProbe};
    use crate::mcp::{serve, ServerInfo, Tool, Tools};
    use crate::provider::{AiConfig, ProviderId, Transport};

    struct FastTools;
    impl Tools for FastTools {
        fn list(&self) -> Vec<Tool> {
            vec![Tool { name: "build_get_project".into(), description: "Read project".into(), input_schema: serde_json::json!({ "type": "object" }) }]
        }
        fn call(&self, name: &str, _a: &serde_json::Value) -> Result<String, String> {
            Ok(format!(r#"{{"tool":"{name}","ok":true}}"#))
        }
    }

    let req = [
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"build_get_project","arguments":{}}}"#,
    ].join("\n");
    let t0 = Instant::now();
    let mut out = Vec::new();
    serve(&ServerInfo { name: "fullapp".into(), version: "0.0.10".into() }, &FastTools, req.as_bytes(), &mut out);
    let mcp_elapsed = t0.elapsed();
    assert!(mcp_elapsed < Duration::from_millis(50), "MCP roundtrip too slow: {mcp_elapsed:?}");
    let replies: Vec<serde_json::Value> = String::from_utf8(out).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert_eq!(replies.len(), 3);
    assert_eq!(replies[1]["result"]["tools"][0]["annotations"]["readOnlyHint"], true);

    let mut cfg = AiConfig::default();
    cfg.set_transport(ProviderId::Codex, Transport::Auto);
    let probe = ProviderProbe {
        looked: true,
        cli_path: Some(PathBuf::from("/usr/local/bin/codex")),
        cli_signed_in: Some(true),
        api_key: None,
    };
    let t1 = Instant::now();
    for _ in 0..1000 {
        assert!(resolve_route_cached(&cfg, ProviderId::Codex, &probe).is_some());
    }
    let route_elapsed = t1.elapsed();
    assert!(route_elapsed < Duration::from_millis(50), "1000 cached route lookups too slow: {route_elapsed:?}");

    let dir = scratch("ask-agy-effort");
    let agy = script(&dir, "agy", r#"printf '{"status":"SUCCESS","response":"%s"}' "$*""#);
    let slot: ChildSlot = Default::default();
    let q = crate::ask::Question { model: "", effort: Some("low"), system: "s", user: "u", refs: &[], refs_note: "", dir: &dir, timeout: Duration::from_secs(10), slot: &slot };
    let resp = crate::ask::ask(Cli::Antigravity, &agy, &q).unwrap();
    assert!(resp.contains("--effort low") && resp.contains("--disable-slash-commands"), "got {resp}");
    let _ = std::fs::remove_dir_all(dir);
}
