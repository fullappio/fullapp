//! Generation with the person's own coding agents, through their subscriptions:
//! Claude Code (`claude`) and Codex (`codex`), found on this computer, checked for a login
//! automatically, and run without tools to answer one design request at a time.
//!
//! Nothing here stores or shows credentials: the login check reads only "logged in / plan"
//! from each tool's own status command.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, Default)]
pub enum Provider {
    /// Claude Code if it is connected, else Codex, else the API key, else offline templates.
    #[default]
    Auto,
    Claude,
    Codex,
    ApiKey,
    Offline,
}

impl Provider {
    pub fn label(&self) -> &'static str {
        match self {
            Provider::Auto => "Automatic",
            Provider::Claude => "Claude",
            Provider::Codex => "Codex",
            Provider::ApiKey => "API key",
            Provider::Offline => "Offline templates",
        }
    }
}

/// What the login check found for one agent.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AgentStatus {
    pub checked: bool,
    pub installed: bool,
    pub logged_in: bool,
    /// "Max", "Pro", "ChatGPT", "API key"…
    pub plan: String,
    pub path: Option<PathBuf>,
    pub version: String,
    /// (model id, label); an empty id means the agent's own default model
    pub models: Vec<(String, String)>,
    pub note: String,
}

/// Models offered for Claude Code (its own aliases are accepted too).
pub const CLAUDE_MODELS: &[(&str, &str)] = &[
    ("", "Default"),
    ("claude-opus-5-5", "Opus 5.5"),
    ("claude-sonnet-5-5", "Sonnet 5.5"),
    ("claude-haiku-5-5", "Haiku 5.5"),
    ("claude-fable-5-2", "Fable 5.2"),
];

/// Where command-line tools usually live; an app started from the Dock doesn't get the
/// shell's PATH, so these are searched as well.
fn candidate_dirs() -> Vec<PathBuf> {
    let home = std::env::var("HOME").unwrap_or_default();
    let mut v: Vec<PathBuf> = std::env::var("PATH")
        .unwrap_or_default()
        .split(':')
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .collect();
    for d in [
        "/opt/homebrew/bin",
        "/usr/local/bin",
        "/usr/bin",
        &format!("{home}/.local/bin"),
        &format!("{home}/.claude/local"),
        &format!("{home}/.npm-global/bin"),
        &format!("{home}/.bun/bin"),
        &format!("{home}/.volta/bin"),
        &format!("{home}/bin"),
    ] {
        v.push(PathBuf::from(d));
    }
    v
}

pub fn find_cli(name: &str) -> Option<PathBuf> {
    for d in candidate_dirs() {
        let p = d.join(name);
        if p.is_file() {
            return Some(p);
        }
    }
    // last resort: ask a login shell
    let out = Command::new("/bin/zsh").args(["-lc", &format!("command -v {name}")]).output().ok()?;
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!s.is_empty() && Path::new(&s).is_file()).then(|| PathBuf::from(s))
}

/// PATH for the tools we start (they start helpers such as node themselves).
fn child_path() -> String {
    candidate_dirs().iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(":")
}

/// Run a command with a time limit; returns (exit ok, stdout, stderr).
fn run_limited(mut cmd: Command, stdin: Option<&str>, limit: Duration, slot: Option<&Arc<Mutex<Option<Child>>>>) -> Result<(bool, String, String), String> {
    cmd.env("PATH", child_path());
    cmd.stdin(if stdin.is_some() { Stdio::piped() } else { Stdio::null() });
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| format!("could not start: {e}"))?;
    if let (Some(text), Some(mut si)) = (stdin, child.stdin.take()) {
        let t = text.to_string();
        std::thread::spawn(move || {
            let _ = si.write_all(t.as_bytes());
        });
    }
    let mut out = child.stdout.take();
    let mut err = child.stderr.take();
    let ho = std::thread::spawn(move || {
        let mut s = String::new();
        if let Some(o) = out.as_mut() {
            let _ = o.read_to_string(&mut s);
        }
        s
    });
    let he = std::thread::spawn(move || {
        let mut s = String::new();
        if let Some(e) = err.as_mut() {
            let _ = e.read_to_string(&mut s);
        }
        s
    });
    // keep the child where a "Stop" button can reach it
    let shared = slot.cloned().unwrap_or_else(|| Arc::new(Mutex::new(None)));
    *shared.lock().unwrap() = Some(child);
    let start = Instant::now();
    let status = loop {
        let mut g = shared.lock().unwrap();
        let Some(c) = g.as_mut() else { return Err("stopped".into()) };
        match c.try_wait() {
            Ok(Some(st)) => {
                *g = None;
                break st;
            }
            Ok(None) => {}
            Err(e) => return Err(e.to_string()),
        }
        if start.elapsed() > limit {
            let _ = c.kill();
            *g = None;
            return Err(format!("no answer after {} s", limit.as_secs()));
        }
        drop(g);
        std::thread::sleep(Duration::from_millis(50));
    };
    let o = ho.join().unwrap_or_default();
    let e = he.join().unwrap_or_default();
    Ok((status.success(), o, e))
}

fn version_of(path: &Path) -> String {
    let mut c = Command::new(path);
    c.arg("--version");
    run_limited(c, None, Duration::from_secs(15), None)
        .map(|(_, o, _)| o.lines().next().unwrap_or("").trim().to_string())
        .unwrap_or_default()
}

/// Claude Code: `claude auth status` prints JSON with loggedIn, authMethod, subscriptionType.
pub fn check_claude() -> AgentStatus {
    let mut s = AgentStatus { checked: true, models: CLAUDE_MODELS.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect(), ..Default::default() };
    let Some(path) = find_cli("claude") else {
        s.note = "Claude Code isn't installed on this computer.".into();
        return s;
    };
    s.installed = true;
    s.version = version_of(&path);
    let mut c = Command::new(&path);
    c.args(["auth", "status"]);
    match run_limited(c, None, Duration::from_secs(20), None) {
        Ok((_, out, _)) => {
            let v: serde_json::Value = out.find('{').and_then(|i| serde_json::from_str(&out[i..]).ok()).unwrap_or_default();
            s.logged_in = v["loggedIn"].as_bool().unwrap_or(false);
            let method = v["authMethod"].as_str().unwrap_or("");
            let sub = v["subscriptionType"].as_str().unwrap_or("");
            s.plan = if !sub.is_empty() {
                capitalize(sub)
            } else if method.contains("console") || method.contains("api") {
                "API key".into()
            } else {
                method.to_string()
            };
            if !s.logged_in {
                s.note = "Not signed in.".into();
            }
        }
        Err(e) => s.note = format!("Login check failed: {e}"),
    }
    s.path = Some(path);
    s
}

/// Codex: `codex login status` says "Logged in using ChatGPT" (subscription) or "…an API
/// key"; `codex debug models` lists the models it offers.
pub fn check_codex() -> AgentStatus {
    let mut s = AgentStatus { checked: true, ..Default::default() };
    let Some(path) = find_cli("codex") else {
        s.note = "Codex isn't installed on this computer.".into();
        return s;
    };
    s.installed = true;
    s.version = version_of(&path);
    let mut c = Command::new(&path);
    c.args(["login", "status"]);
    match run_limited(c, None, Duration::from_secs(20), None) {
        Ok((ok, out, err)) => {
            let text = format!("{out}\n{err}");
            let low = text.to_lowercase();
            s.logged_in = ok && low.contains("logged in") && !low.contains("not logged in");
            s.plan = if low.contains("chatgpt") {
                "ChatGPT".into()
            } else if low.contains("api key") {
                "API key".into()
            } else {
                String::new()
            };
            if !s.logged_in {
                s.note = "Not signed in.".into();
            }
        }
        Err(e) => s.note = format!("Login check failed: {e}"),
    }
    let mut models = vec![(String::new(), "Default".to_string())];
    let mut c = Command::new(&path);
    c.args(["debug", "models"]);
    if let Ok((true, out, _)) = run_limited(c, None, Duration::from_secs(20), None) {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(out.trim()) {
            let list = v.as_array().cloned().or_else(|| v["models"].as_array().cloned()).unwrap_or_default();
            for m in list {
                if m["visibility"].as_str().map(|x| x == "list").unwrap_or(true) {
                    if let Some(slug) = m["slug"].as_str() {
                        let label = m["display_name"].as_str().unwrap_or(slug).to_string();
                        models.push((slug.to_string(), label));
                    }
                }
            }
        }
    }
    s.models = models;
    s.path = Some(path);
    s
}

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

/// Open a Terminal window running the agent's own sign-in (it opens the browser).
pub fn open_login(provider: Provider) -> Result<(), String> {
    let (name, args) = match provider {
        Provider::Claude => ("claude", "auth login"),
        Provider::Codex => ("codex", "login"),
        _ => return Ok(()),
    };
    let path = find_cli(name).ok_or_else(|| format!("{name} isn't installed"))?;
    let cmd = format!("'{}' {}", path.display(), args);
    let script = format!("tell application \"Terminal\"\nactivate\ndo script \"{}\"\nend tell", cmd.replace('"', "\\\""));
    Command::new("/usr/bin/osascript").args(["-e", &script]).spawn().map_err(|e| e.to_string())?;
    Ok(())
}

/// Ask an agent for one answer: `system` rules plus the `user` request; returns its text.
/// The agent gets no tools and runs in an empty scratch folder.
/// `effort` lowers the model's thinking for quick tasks (proposals, plans, pages): Claude
/// Code's --effort, Codex's model_reasoning_effort.
/// `refs` are pictures the person attached (home page "+"): Codex gets them attached to the
/// prompt; Claude Code gets copies in its scratch folder and only the Read tool, to look at them.
#[allow(clippy::too_many_arguments)]
pub fn ask(provider: Provider, path: &Path, model: &str, effort: Option<&str>, system: &str, user: &str, refs: &[std::path::PathBuf], slot: &Arc<Mutex<Option<Child>>>) -> Result<String, String> {
    let dir = std::env::temp_dir().join("screen-designer-agent");
    let _ = std::fs::create_dir_all(&dir);
    let limit = Duration::from_secs(600);
    static REF_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    match provider {
        Provider::Claude => {
            // the pictures, copied where Claude may read them
            let mut copies = Vec::new();
            for (i, r) in refs.iter().enumerate() {
                let n = REF_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let ext = r.extension().and_then(|e| e.to_str()).unwrap_or("png").to_lowercase();
                let name = format!("ref-{}-{n}-{i}.{ext}", std::process::id());
                if std::fs::copy(r, dir.join(&name)).is_ok() {
                    copies.push(name);
                }
            }
            let tools = if copies.is_empty() { "" } else { "Read" };
            let mut c = Command::new(path);
            c.current_dir(&dir).args([
                "-p",
                "--output-format",
                "json",
                "--tools",
                tools,
                "--strict-mcp-config",
                "--no-session-persistence",
                "--setting-sources",
                "",
                "--system-prompt",
                system,
            ]);
            if !copies.is_empty() {
                c.args(["--allowedTools", "Read"]);
            }
            if !model.is_empty() {
                c.args(["--model", model]);
            }
            if let Some(e) = effort {
                c.args(["--effort", e]);
            }
            let user = if copies.is_empty() {
                user.to_string()
            } else {
                format!(
                    "{user}\n\nReference pictures from the person: {}. Open each with the Read tool first, then follow their look, layout and content (colours still from the theme's tokens).",
                    copies.iter().map(|c| format!("./{c}")).collect::<Vec<_>>().join(", ")
                )
            };
            let res = run_limited(c, Some(&user), limit, Some(slot));
            for c in &copies {
                let _ = std::fs::remove_file(dir.join(c));
            }
            let (ok, out, err) = res?;
            let v: serde_json::Value = out.find('{').and_then(|i| serde_json::from_str(&out[i..]).ok()).unwrap_or_default();
            if v["is_error"].as_bool().unwrap_or(false) || !ok {
                let msg = v["result"].as_str().map(|s| s.to_string()).unwrap_or_else(|| first_line(&err).to_string());
                return Err(format!("Claude: {}", if msg.is_empty() { "no answer".into() } else { msg }));
            }
            v["result"].as_str().map(|s| s.to_string()).ok_or_else(|| "Claude gave no text".to_string())
        }
        Provider::Codex => {
            // one file per request: several run side by side (pages of a new app, proposals)
            static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let out_file = dir.join(format!("codex-{}-{n}.txt", std::process::id()));
            let _ = std::fs::remove_file(&out_file);
            let mut c = Command::new(path);
            c.current_dir(&dir).args(["exec", "--skip-git-repo-check", "--ephemeral", "--sandbox", "read-only", "-C"]);
            c.arg(&dir);
            c.arg("-o").arg(&out_file);
            if !model.is_empty() {
                c.args(["-m", model]);
            }
            if let Some(e) = effort {
                c.arg("-c").arg(format!("model_reasoning_effort={e}"));
            }
            // the pictures attached to the prompt (one value each, so "-" stays the prompt)
            for r in refs {
                c.arg(format!("--image={}", r.display()));
            }
            c.arg("-");
            let pictures = if refs.is_empty() { String::new() } else { "\n\nThe attached pictures are references from the person: follow their look, layout and content (colours still from the theme's tokens).".to_string() };
            let prompt = format!("{system}\n\nAnswer with the JSON only. Do not run commands or edit files.\n\n{user}{pictures}");
            let (ok, _out, err) = run_limited(c, Some(&prompt), limit, Some(slot))?;
            let text = std::fs::read_to_string(&out_file).unwrap_or_default();
            let _ = std::fs::remove_file(&out_file);
            if text.trim().is_empty() {
                return Err(format!("Codex: {}", if ok { "no answer".to_string() } else { last_line(&err).to_string() }));
            }
            Ok(text)
        }
        _ => Err("not an agent".into()),
    }
}

fn first_line(s: &str) -> &str {
    s.lines().map(|l| l.trim()).find(|l| !l.is_empty()).unwrap_or("")
}

fn last_line(s: &str) -> &str {
    s.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).last().unwrap_or("")
}
