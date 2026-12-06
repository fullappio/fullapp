use crate::cli::Cli;
use crate::run::{run, Options};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Model {
    pub id: String,
    pub label: String,
}

impl Model {
    fn new(id: &str, label: &str) -> Model {
        Model { id: id.into(), label: label.into() }
    }
}

pub const CLAUDE_MODELS: &[(&str, &str)] = &[
    ("claude-opus-5-5", "Opus 5.5"),
    ("claude-sonnet-5-5", "Sonnet 5.5"),
    ("claude-haiku-5-5", "Haiku 5.5"),
    ("claude-fable-5-2", "Fable 5.2"),
];

pub const GEMINI_MODELS: &[&str] = &["gemini-2.5-pro", "gemini-2.5-flash"];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Login {
    pub signed_in: Option<bool>,
    pub plan: String,
    pub note: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Status {
    pub path: Option<PathBuf>,
    pub version: String,
    pub signed_in: Option<bool>,
    pub plan: String,
    pub note: String,
    pub models: Vec<Model>,
}

impl Status {
    pub fn installed(&self) -> bool {
        self.path.is_some()
    }
}

pub fn check(cli: Cli) -> Status {
    match cli.locate() {
        Some(path) => check_at(cli, &path),
        None => Status { note: format!("{} isn't installed on this computer.", cli.name()), ..Default::default() },
    }
}

pub fn check_at(cli: Cli, bin: &Path) -> Status {
    let login = login(cli, bin);
    Status { path: Some(bin.to_path_buf()), version: version(bin), signed_in: login.signed_in, plan: login.plan, note: login.note, models: models(cli, bin) }
}

pub fn version(bin: &Path) -> String {
    let mut c = Command::new(bin);
    c.arg("--version");
    run(c, Options::timeout(Duration::from_secs(15))).map(|o| o.stdout.lines().next().unwrap_or("").trim().to_string()).unwrap_or_default()
}

fn home() -> PathBuf {
    fullapp_platform::tools::home()
}

fn env_set(k: &str) -> bool {
    std::env::var(k).map(|v| !v.trim().is_empty()).unwrap_or(false)
}

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

pub fn login(cli: Cli, bin: &Path) -> Login {
    let not_signed_in = |signed_in: bool, plan: String| Login { signed_in: Some(signed_in), note: if signed_in { String::new() } else { "Not signed in.".into() }, plan };
    match cli {
        Cli::Claude => {
            let mut c = Command::new(bin);
            c.args(["auth", "status"]);
            let answer = run(c, Options::timeout(Duration::from_secs(20)));
            let json = answer.as_ref().ok().and_then(|o| o.stdout.find('{').and_then(|i| serde_json::from_str::<serde_json::Value>(&o.stdout[i..]).ok()));
            match json.as_ref().and_then(|v| v["loggedIn"].as_bool().map(|l| (l, v))) {
                Some((logged_in, v)) => {
                    let method = v["authMethod"].as_str().unwrap_or("");
                    let sub = v["subscriptionType"].as_str().unwrap_or("");
                    let plan = if !sub.is_empty() {
                        capitalize(sub)
                    } else if method.contains("console") || method.contains("api") {
                        "API key".into()
                    } else {
                        method.to_string()
                    };
                    not_signed_in(logged_in, plan)
                }
                None => {
                    let key = env_set("ANTHROPIC_API_KEY");
                    let stored = home().join(".claude/.credentials.json").exists()
                        || Command::new("/usr/bin/security").args(["find-generic-password", "-s", "Claude Code-credentials"]).stdout(Stdio::null()).stderr(Stdio::null()).status().map(|s| s.success()).unwrap_or(false);
                    let mut l = not_signed_in(key || stored, if key { "API key".into() } else { String::new() });
                    if let Err(e) = answer {
                        if !(key || stored) {
                            l.note = format!("Login check failed: {e}");
                        }
                    }
                    l
                }
            }
        }
        Cli::Codex => {
            let mut c = Command::new(bin);
            c.args(["login", "status"]);
            match run(c, Options::timeout(Duration::from_secs(20))) {
                Ok(o) => {
                    let low = o.text().to_lowercase();
                    let signed_in = o.success() && low.contains("logged in") && !low.contains("not logged in");
                    let plan = if low.contains("chatgpt") {
                        "ChatGPT".into()
                    } else if low.contains("api key") {
                        "API key".into()
                    } else {
                        String::new()
                    };
                    not_signed_in(signed_in, plan)
                }
                Err(e) => {
                    let key = env_set("CODEX_API_KEY") || env_set("OPENAI_API_KEY");
                    let mut l = not_signed_in(key, if key { "API key".into() } else { String::new() });
                    if !key {
                        l.note = format!("Login check failed: {e}");
                    }
                    l
                }
            }
        }
        Cli::Gemini => {
            let key = env_set("GEMINI_API_KEY") || env_set("GOOGLE_API_KEY");
            let google = home().join(".gemini/oauth_creds.json").exists();
            not_signed_in(key || google, if key { "API key".into() } else if google { "Google".into() } else { String::new() })
        }
        Cli::Antigravity => {
            if home().join(".gemini/jetski-standalone-oauth-token").exists()
                || home().join(".gemini/antigravity-cli/jetski_state.pbtxt").exists()
            {
                not_signed_in(true, "Google".into())
            } else {
                let mut c = Command::new(bin);
                c.arg("usage");
                match run(c, Options::timeout(Duration::from_secs(10))) {
                    Ok(o) if o.success() && !o.stdout.trim().is_empty() => not_signed_in(true, "Google".into()),
                    _ => Login::default(),
                }
            }
        }
    }
}

pub fn models(cli: Cli, bin: &Path) -> Vec<Model> {
    match cli {
        Cli::Claude => CLAUDE_MODELS.iter().map(|(id, label)| Model::new(id, label)).collect(),
        Cli::Gemini => GEMINI_MODELS.iter().map(|id| Model::new(id, id)).collect(),
        Cli::Codex => {
            let mut c = Command::new(bin);
            c.args(["debug", "models"]);
            let listed = run(c, Options::timeout(Duration::from_secs(20))).ok().filter(|o| o.success()).map(|o| codex_models(&o.stdout)).unwrap_or_default();
            if !listed.is_empty() {
                return listed;
            }
            std::fs::read_to_string(home().join(".codex/models_cache.json")).map(|t| codex_cache_models(&t)).unwrap_or_default()
        }
        Cli::Antigravity => {
            let mut c = Command::new(bin);
            c.arg("models");
            run(c, Options::timeout(Duration::from_secs(25))).map(|o| agy_models(&o.text())).unwrap_or_default()
        }
    }
}

fn push_dedup_model(out: &mut Vec<Model>, raw_id: &str, raw_label: &str) {
    let base_id = crate::provider::strip_effort_suffix(raw_id);
    if base_id.is_empty() || out.iter().any(|m| m.id.eq_ignore_ascii_case(base_id)) {
        return;
    }
    let label = if base_id.eq_ignore_ascii_case(raw_id.trim()) {
        raw_label.trim()
    } else {
        base_id
    };
    out.push(Model::new(base_id, if label.is_empty() { base_id } else { label }));
}

pub fn codex_models(text: &str) -> Vec<Model> {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(text.trim()) else { return vec![] };
    let list = v.as_array().cloned().or_else(|| v["models"].as_array().cloned()).unwrap_or_default();
    let mut out = Vec::new();
    for m in list
        .iter()
        .filter(|m| m["visibility"].as_str().map(|x| x == "list").unwrap_or(true))
    {
        if let Some(slug) = m["slug"].as_str() {
            let label = m["display_name"].as_str().unwrap_or(slug);
            push_dedup_model(&mut out, slug, label);
        }
    }
    out
}

pub fn codex_cache_models(text: &str) -> Vec<Model> {
    fn walk(v: &serde_json::Value, out: &mut Vec<Model>) {
        match v {
            serde_json::Value::Object(m) => {
                if let Some(s) = m.get("slug").and_then(|x| x.as_str()) {
                    if s.starts_with("gpt") {
                        push_dedup_model(out, s, s);
                    }
                }
                m.values().for_each(|x| walk(x, out));
            }
            serde_json::Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
            _ => {}
        }
    }
    let mut out = vec![];
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(text) {
        walk(&v, &mut out);
    }
    out
}

pub fn agy_models(text: &str) -> Vec<Model> {
    let mut out = Vec::new();
    for id in text
        .lines()
        .filter(|l| l.contains('\t'))
        .filter_map(|l| l.split('\t').next().map(str::trim))
        .filter(|x| !x.is_empty())
    {
        push_dedup_model(&mut out, id, id);
    }
    out
}

fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

pub fn open_in_terminal(dir: Option<&Path>, command: &str) -> Result<(), String> {
    let script = match dir {
        Some(dir) => {
            let _ = std::fs::create_dir_all(dir);
            format!("cd {} && {}", shell_quote(&dir.display().to_string()), command)
        }
        None => command.to_string(),
    };
    let osa = format!("tell application \"Terminal\"\nactivate\ndo script \"{}\"\nend tell", script.replace('\\', "\\\\").replace('"', "\\\""));
    Command::new("/usr/bin/osascript").arg("-e").arg(osa).spawn().map(|_| ()).map_err(|e| e.to_string())
}

pub fn open_sign_in(cli: Cli, dir: Option<&Path>) -> Result<(), String> {
    let path = cli.locate().ok_or_else(|| format!("{} isn't installed", cli.bin()))?;
    let (command, _) = cli.sign_in();
    let args = command.strip_prefix(cli.bin()).unwrap_or("");
    open_in_terminal(dir, &format!("{}{args}", shell_quote(&path.display().to_string())))
}
