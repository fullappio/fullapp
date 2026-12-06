use crate::cli::Cli;
use crate::run::{run, ChildSlot, Options};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

pub struct Question<'a> {
    pub model: &'a str,
    pub effort: Option<&'a str>,
    pub system: &'a str,
    pub user: &'a str,
    pub refs: &'a [PathBuf],
    pub refs_note: &'a str,
    pub dir: &'a Path,
    pub timeout: Duration,
    pub slot: &'a ChildSlot,
}

fn first_line(s: &str) -> &str {
    s.lines().map(|l| l.trim()).find(|l| !l.is_empty()).unwrap_or("")
}

fn last_line(s: &str) -> &str {
    s.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).last().unwrap_or("")
}

pub fn ask(cli: Cli, bin: &Path, q: &Question) -> Result<String, String> {
    let _ = std::fs::create_dir_all(q.dir);
    let provider = crate::provider::ProviderId::from_cli(cli);
    let extra_env = crate::provider::load_config().provider(provider).extra_env(provider);
    let apply_env = |cmd: &mut Command| {
        for (k, v) in &extra_env {
            cmd.env(k, v);
        }
    };
    static SEQ: AtomicU64 = AtomicU64::new(0);
    match cli {
        Cli::Claude => {
            let mut copies = Vec::new();
            for (i, r) in q.refs.iter().enumerate() {
                let n = SEQ.fetch_add(1, Ordering::Relaxed);
                let ext = r.extension().and_then(|e| e.to_str()).unwrap_or("png").to_lowercase();
                let name = format!("ref-{}-{n}-{i}.{ext}", std::process::id());
                if std::fs::copy(r, q.dir.join(&name)).is_ok() {
                    copies.push(name);
                }
            }
            let tools = if copies.is_empty() { "" } else { "Read" };
            let mut c = Command::new(bin);
            apply_env(&mut c);
            c.current_dir(q.dir).args(["-p", "--output-format", "json", "--tools", tools, "--strict-mcp-config", "--no-session-persistence", "--setting-sources", "", "--system-prompt", q.system]);
            if !copies.is_empty() {
                c.args(["--allowedTools", "Read"]);
            }
            if !q.model.is_empty() {
                c.args(["--model", q.model]);
            }
            if let Some(e) = q.effort {
                if !crate::turn::model_embeds_effort(q.model) {
                    c.args(["--effort", e]);
                }
            }
            let user = if copies.is_empty() {
                q.user.to_string()
            } else {
                format!("{}\n\nReference pictures from the person: {}. Open each with the Read tool first, then {}", q.user, copies.iter().map(|c| format!("./{c}")).collect::<Vec<_>>().join(", "), q.refs_note)
            };
            let res = run(c, Options { stdin: Some(&user), timeout: q.timeout, slot: Some(q.slot) });
            for c in &copies {
                let _ = std::fs::remove_file(q.dir.join(c));
            }
            let o = res?;
            let v: serde_json::Value = o.stdout.find('{').and_then(|i| serde_json::from_str(&o.stdout[i..]).ok()).unwrap_or_default();
            if v["is_error"].as_bool().unwrap_or(false) || !o.success() {
                let msg = v["result"].as_str().map(|s| s.to_string()).unwrap_or_else(|| first_line(&o.stderr).to_string());
                return Err(format!("Claude: {}", if msg.is_empty() { "no answer".into() } else { msg }));
            }
            v["result"].as_str().map(|s| s.to_string()).ok_or_else(|| "Claude gave no text".to_string())
        }
        Cli::Codex => {
            let n = SEQ.fetch_add(1, Ordering::Relaxed);
            let out_file = q.dir.join(format!("codex-{}-{n}.txt", std::process::id()));
            let _ = std::fs::remove_file(&out_file);
            let mut c = Command::new(bin);
            apply_env(&mut c);
            c.current_dir(q.dir).args(["exec", "--skip-git-repo-check", "--ephemeral", "--sandbox", "read-only", "-C"]);
            c.arg(q.dir);
            c.arg("-o").arg(&out_file);
            if !q.model.is_empty() {
                c.args(["-m", q.model]);
            }
            if let Some(e) = q.effort {
                c.arg("-c").arg(format!("model_reasoning_effort={e}"));
            }
            for r in q.refs {
                c.arg(format!("--image={}", r.display()));
            }
            c.arg("-");
            let pictures = if q.refs.is_empty() { String::new() } else { format!("\n\nThe attached pictures are references from the person: {}", q.refs_note) };
            let prompt = format!("{}\n\n{}{pictures}", q.system, q.user);
            let o = run(c, Options { stdin: Some(&prompt), timeout: q.timeout, slot: Some(q.slot) })?;
            let text = std::fs::read_to_string(&out_file).unwrap_or_default();
            let _ = std::fs::remove_file(&out_file);
            if text.trim().is_empty() {
                return Err(format!("Codex: {}", if o.success() { "no answer".to_string() } else { last_line(&o.stderr).to_string() }));
            }
            Ok(text)
        }
        Cli::Gemini => {
            let pictures = if q.refs.is_empty() {
                String::new()
            } else {
                let list = q.refs.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(", ");
                format!("\n\nReference image files: {list}. {}", q.refs_note)
            };
            let prompt = if q.system.trim().is_empty() {
                format!("{}{pictures}", q.user)
            } else {
                format!("{}\n\n{}{pictures}", q.system, q.user)
            };
            let mut c = Command::new(bin);
            apply_env(&mut c);
            c.current_dir(q.dir).args(["-p", &prompt, "--approval-mode", "plan", "--output-format", "json"]);
            if !q.model.is_empty() {
                c.args(["-m", q.model]);
            }
            let o = run(c, Options { stdin: None, timeout: q.timeout, slot: Some(q.slot) })?;
            let v: serde_json::Value = o.stdout.find('{').and_then(|i| serde_json::from_str(&o.stdout[i..]).ok()).unwrap_or_default();
            if !o.success() {
                let msg = v["error"]["message"].as_str().or_else(|| v["result"].as_str()).map(|s| s.to_string()).unwrap_or_else(|| first_line(&o.stderr).to_string());
                return Err(format!("Gemini: {}", if msg.is_empty() { "no answer".into() } else { msg }));
            }
            v["response"].as_str().or_else(|| v["result"].as_str()).map(|s| s.to_string()).filter(|s| !s.trim().is_empty()).or_else(|| {
                let t = o.stdout.trim();
                (!t.is_empty()).then(|| t.to_string())
            }).ok_or_else(|| "Gemini gave no text".to_string())
        }
        Cli::Antigravity => {
            let pictures = if q.refs.is_empty() {
                String::new()
            } else {
                let list = q.refs.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(", ");
                format!("\n\nReference image files: {list}. {}", q.refs_note)
            };
            let prompt = if q.system.trim().is_empty() {
                format!("{}{pictures}", q.user)
            } else {
                format!("{}\n\n{}{pictures}", q.system, q.user)
            };
            let mut c = Command::new(bin);
            apply_env(&mut c);
            c.current_dir(q.dir).args(["-p", &prompt, "--mode", "plan", "--output-format", "json", "--disable-slash-commands"]);
            if !q.model.is_empty() {
                c.args(["--model", q.model]);
            }
            if let Some(e) = q.effort {
                if !crate::turn::model_embeds_effort(q.model) {
                    c.args(["--effort", e]);
                }
            }
            let o = run(c, Options { stdin: None, timeout: q.timeout, slot: Some(q.slot) })?;
            let v: serde_json::Value = o.stdout.find('{').and_then(|i| serde_json::from_str(&o.stdout[i..]).ok()).unwrap_or_default();
            if !o.success() {
                let msg = v["result"].as_str().map(|s| s.to_string()).unwrap_or_else(|| first_line(&o.stderr).to_string());
                return Err(format!("Antigravity: {}", if msg.is_empty() { "no answer".into() } else { msg }));
            }
            v["result"].as_str().or_else(|| v["response"].as_str()).map(|s| s.to_string()).filter(|s| !s.trim().is_empty()).or_else(|| {
                let t = o.stdout.trim();
                (!t.is_empty()).then(|| t.to_string())
            }).ok_or_else(|| "Antigravity gave no text".to_string())
        }
    }
}
