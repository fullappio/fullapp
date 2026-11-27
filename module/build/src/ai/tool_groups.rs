//! FlutterFlow Studio 7.2.41 ARM64 rules. Addresses and adapter limits: MECHANICS.md.
use crate::ai::builder::{Line, ToolState};
use serde::Deserialize;
use serde_json::Value;
use std::{collections::HashSet, sync::OnceLock};

#[derive(Deserialize)]
pub(crate) struct Rules {
    minimum_group_size: usize,
    path_tail_segments: usize,
    pub tile_left_padding: i8,
    pub tile_top_padding: i8,
    commands: Vec<String>,
    exploration: Vec<String>,
    reads: Vec<String>,
    edits: Vec<String>,
    inspection: Vec<String>,
    screen_keys: Vec<String>,
    path_keys: Vec<String>,
    edit_kinds: std::collections::BTreeMap<String, String>,
}

pub(crate) fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| serde_json::from_str(include_str!("ai_chat_rules.json")).expect("verified chat rules"))
}

#[derive(Debug)]
pub(crate) struct Group {
    pub indices: Vec<usize>,
    pub subject: Option<String>,
}

fn name(line: &Line) -> &str {
    line.tool.as_ref().map(|t| if t.shell { "Bash" } else { &t.name })
        .unwrap_or_else(|| if crate::ai::builder::is_shell(line) { "Bash" } else { "" })
}

// _mcpTool 0x16fcc74: project_ prefix, or mcp__server__tool (keep embedded __).
fn mcp_name(name: &str) -> Option<String> {
    if let Some(tool) = name.strip_prefix("project_") { return Some(tool.into()); }
    let (_, tool) = name.strip_prefix("mcp__")?.split_once("__")?;
    Some(crate::ai::mcp_tools::unprefixed(tool).into())
}

fn inspection(name: &str) -> bool {
    name.starts_with("get_") || name.starts_with("list_") || rules().inspection.iter().any(|n| n == name)
}

fn lifecycle(name: &str) -> bool {
    name.starts_with("local_run_") || name.starts_with("lease_") || name.ends_with("_list_devices") || name.ends_with("_status")
}

fn input(line: &Line) -> Value {
    line.tool.as_ref().and_then(|t| serde_json::from_str(&t.input).ok()).unwrap_or(Value::Null)
}

fn trimmed(value: &Value, keys: &[String]) -> Option<String> {
    keys.iter().filter_map(|key| value.get(key)?.as_str()).map(str::trim)
        .find(|s| !s.is_empty()).map(String::from)
}

fn path(line: &Line) -> Option<String> { trimmed(&input(line), &rules().path_keys) }

fn screen(line: &Line) -> Option<String> {
    let tool = mcp_name(name(line))?;
    if tool == "open_screen" { return trimmed(&input(line), &rules().screen_keys); }
    if tool == "screenshot_canvas" {
        let result: Value = serde_json::from_str(&line.tool.as_ref()?.output).ok()?;
        return result.get("screen")?.as_str().map(str::trim).filter(|s| !s.is_empty()).map(String::from);
    }
    let data = input(line);
    let targets: HashSet<String> = data.get("edits")?.as_array()?.iter()
        .filter_map(|edit| edit.get("target")?.as_str()).map(str::trim)
        .filter(|s| !s.is_empty()).map(String::from).collect();
    (targets.len() == 1).then(|| targets.into_iter().next().unwrap())
}

fn can_fold(line: &Line) -> bool {
    if name(line) == "Agent" { return false; }
    // The local protocol adapter has no image list. Do not fold an unfinished empty call.
    line.tool.as_ref().is_none_or(|t| t.state != ToolState::Running || !t.output.is_empty())
}

// _subjectOf 0x16fc8f0, with the exact constant sets from its object-pool loads.
fn subject(line: &Line, edited_paths: &HashSet<String>, current_screen: Option<&str>) -> Option<String> {
    if !can_fold(line) { return None; }
    let tool = name(line);
    if let Some(mcp) = mcp_name(tool) {
        if lifecycle(&mcp) { return Some("#lifecycle".into()); }
        if inspection(&mcp) { return Some("#explore".into()); }
        return current_screen.map(|s| format!("#screen:{s}"));
    }
    if rules().commands.iter().any(|n| n == tool) { return Some("#command".into()); }
    if rules().exploration.iter().any(|n| n == tool) { return Some("#explore".into()); }
    if rules().reads.iter().chain(&rules().edits).any(|n| n == tool) {
        return path(line).map(|p| if edited_paths.contains(&p) { p } else { "#explore".into() });
    }
    None
}

// _groupBurst 0x16fc180: collect edited paths, then group by first-seen subject.
// Other message roles end the burst in groupTranscriptRows 0x16fbea4.
pub(crate) fn group_burst(chat: &[Line], start: usize, end: usize) -> Vec<Group> {
    let edited_paths = chat[start..end].iter().filter(|l| can_fold(l) && rules().edits.iter().any(|n| n == name(l)))
        .filter_map(path).collect();
    let mut groups: Vec<Group> = Vec::new();
    let mut current_screen = None;
    for (index, line) in chat.iter().enumerate().take(end).skip(start) {
        if let Some(s) = screen(line) { current_screen = Some(s); }
        let subject = subject(line, &edited_paths, current_screen.as_deref());
        if let Some(group) = subject.as_ref().and_then(|s| groups.iter_mut().find(|g| g.subject.as_ref() == Some(s))) {
            group.indices.push(index);
        } else { groups.push(Group { indices: vec![index], subject }); }
    }
    groups
}

fn count(n: usize, singular: &str, plural: &str) -> String {
    format!("{n} {}", if n == 1 { singular } else { plural })
}

fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map(|c| c.to_uppercase().collect::<String>() + chars.as_str()).unwrap_or_default()
}

fn short_path(path: &str) -> String {
    let parts: Vec<_> = path.split(['/', '\\']).filter(|p| !p.is_empty()).collect();
    if parts.is_empty() { return path.into(); }
    parts[parts.len().saturating_sub(rules().path_tail_segments)..].join("/")
}

pub(crate) fn summary(group: &Group, chat: &[Line]) -> Option<String> {
    if group.indices.len() < rules().minimum_group_size { return None; }
    let calls: Vec<_> = group.indices.iter().map(|i| &chat[*i]).collect();
    let text = match group.subject.as_deref()? {
        "#command" => format!("Ran {}", count(calls.len(), "shell command", "shell commands")),
        "#explore" => {
            let mut counts = [0usize; 7];
            for call in &calls {
                let n = name(call);
                let category = if mcp_name(n).is_some_and(|n| inspection(&n)) { 5 } else {
                    match n {
                        "Grep" | "Glob" | "Search" => 0,
                        "Read" | "Read file" => 1, "LS" => 2,
                        "WebFetch" | "WebSearch" | "Fetch" => 3,
                        "TodoWrite" | "Todowrite" | "todowrite" => 4, _ => 6,
                    }
                };
                counts[category] += 1;
            }
            let phrases = [format!("searched for {}", count(counts[0], "pattern", "patterns")),
                format!("read {}", count(counts[1], "file", "files")),
                format!("listed {}", count(counts[2], "directory", "directories")),
                format!("made {}", count(counts[3], "web request", "web requests")),
                "updated its todos".into(), format!("inspected the project {}", count(counts[5], "time", "times")),
                format!("ran {}", count(counts[6], "tool", "tools"))];
            capitalize(&phrases.into_iter().zip(counts).filter(|(_, n)| *n > 0).map(|(s, _)| s).collect::<Vec<_>>().join(", "))
        }
        "#lifecycle" => {
            let words: Vec<Vec<_>> = calls.iter().filter_map(|c| mcp_name(name(c)))
                .map(|n| n.split('_').filter(|s| !s.is_empty()).map(String::from).collect()).filter(|w: &Vec<String>| !w.is_empty()).collect();
            if words.is_empty() { format!("Ran {} tools", calls.len()) } else {
                let common = if words.len() < 2 { 0 } else {
                    (0..words[0].len().saturating_sub(1)).take_while(|i| words.iter().all(|w| w.get(*i) == words[0].get(*i))).count()
                };
                let mut counts: Vec<(String, usize)> = Vec::new();
                for word in &words {
                    let tail = word[common..].join(" ");
                    if let Some((_, n)) = counts.iter_mut().find(|(s, _)| s == &tail) { *n += 1; }
                    else { counts.push((tail, 1)); }
                }
                let details = counts.into_iter().map(|(s,n)| if n > 1 { format!("{s} ×{n}") } else { s }).collect::<Vec<_>>().join(", ");
                if common == 0 { capitalize(&details) } else { format!("{} — {details}", capitalize(&words[0][..common].join(" "))) }
            }
        }
        subject if subject.starts_with("#screen:") => {
            let mut counts: Vec<(String, usize)> = Vec::new();
            let mut screenshots = 0;
            for call in &calls {
                let mcp = mcp_name(name(call)).unwrap_or_default();
                if mcp == "screenshot_canvas" { screenshots += 1; continue; }
                let edits = input(call).get("edits").and_then(Value::as_array).map(Vec::len).unwrap_or(0).max(1);
                let kind = rules().edit_kinds.get(&mcp).cloned().unwrap_or_else(|| mcp.split('_').filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" "));
                if !kind.is_empty() {
                    if let Some((_, n)) = counts.iter_mut().find(|(s, _)| s == &kind) { *n += edits; }
                    else { counts.push((kind, edits)); }
                }
            }
            let mut parts = counts.into_iter().map(|(s,n)| format!("{n} {s} {}", if n == 1 { "edit" } else { "edits" })).collect::<Vec<_>>();
            if screenshots > 0 { parts.push(count(screenshots, "screenshot", "screenshots")); }
            let phrase = if parts.is_empty() { format!("Ran {} tools", calls.len()) } else { parts.join(", ") };
            format!("{} — {phrase}", &subject[8..])
        }
        path => {
            let edits = calls.iter().filter(|c| rules().edits.iter().any(|n| n == name(c))).count();
            let reads = calls.iter().filter(|c| rules().reads.iter().any(|n| n == name(c))).count();
            let mut parts = Vec::new();
            if edits > 0 { parts.push(count(edits,"edit","edits")); }
            if reads > 0 { parts.push(count(reads,"read","reads")); }
            format!("{} — {}", short_path(path), parts.join(", "))
        }
    };
    let failures = calls.iter().filter(|c| c.tool.as_ref().is_some_and(|t| t.state == ToolState::Failed)).count();
    Some(if failures == 0 { text } else { format!("{text} ({failures} failed)") })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::builder::{line, Role, ToolCall};

    fn call(id: &str, name: &str, input: Value, failed: bool) -> Line {
        Line { role: Role::Tool, text: name.into(), tool: Some(ToolCall {
            id: id.into(), name: name.into(), shell: name == "Bash", input: input.to_string(), output: "done".into(),
            state: if failed { ToolState::Failed } else { ToolState::Complete },
        }) }
    }

    #[test]
    fn original_burst_groups_subjects_at_first_occurrence_and_keeps_singletons() {
        let chat = vec![call("a", "Bash", Value::Null, false),
            call("b", "mcp__flutterflow__get_project", Value::Null, false),
            call("c", "Bash", Value::Null, true),
            call("d", "Read", serde_json::json!({"file_path":"lib/foo.dart"}), false),
            call("e", "Edit", serde_json::json!({"file_path":"lib/foo.dart"}), false),
            call("f", "mcp__flutterflow__list_pages", Value::Null, false),
            call("g", "Unknown", Value::Null, false)];
        let groups = group_burst(&chat, 0, chat.len());
        assert_eq!(groups.iter().map(|g| g.indices.clone()).collect::<Vec<_>>(), vec![vec![0,2],vec![1,5],vec![3,4],vec![6]]);
        assert_eq!(summary(&groups[0], &chat).as_deref(), Some("Ran 2 shell commands (1 failed)"));
        assert_eq!(summary(&groups[1], &chat).as_deref(), Some("Inspected the project 2 times"));
        assert_eq!(summary(&groups[2], &chat).as_deref(), Some("lib/foo.dart — 1 edit, 1 read"));
        assert!(summary(&groups[3], &chat).is_none());
        assert_eq!(short_path(r"C:\work\lib\foo.dart"), "lib/foo.dart");
    }

    #[test]
    fn original_categories_screen_targets_and_lifecycle_phrases() {
        let chat = vec![call("a", "project_open_screen", serde_json::json!({"screen":" Home "}), false),
            call("b", "project_edit_widgets", serde_json::json!({"edits":[{"target":"Home"},{"target":"Home"}]}), false),
            call("c", "project_screenshot_canvas", Value::Null, false)];
        let groups = group_burst(&chat,0,3);
        assert_eq!(summary(&groups[1], &chat).as_deref(), Some("Home — 2 widget edits, 1 screenshot"));
        let chat = vec![call("a", "project_local_run_start", Value::Null, false),call("b", "project_local_run_status", Value::Null, false),call("c", "project_local_run_status", Value::Null, false)];
        let groups = group_burst(&chat,0,3);
        assert_eq!(summary(&groups[0],&chat).as_deref(),Some("Local run — start, status ×2"));
        let chat = vec![call("a", "Read", serde_json::json!({"filePath":"   ","path":" a "}),false),call("b","Grep",Value::Null,false),call("c","Read file",serde_json::json!({"file":"b"}),false)];
        let groups=group_burst(&chat,0,3);
        assert_eq!(summary(&groups[0],&chat).as_deref(),Some("Searched for 1 pattern, read 2 files"));
    }

    #[test]
    fn running_empty_calls_and_agent_delegation_stay_separate() {
        let mut running=call("a","Bash",Value::Null,false);
        running.tool.as_mut().unwrap().state=ToolState::Running;
        running.tool.as_mut().unwrap().output.clear();
        let chat=vec![call("b","Bash",Value::Null,false),running,call("c","Bash",Value::Null,false),call("d","Agent",Value::Null,false),line(Role::Tool,"unknown")];
        let groups=group_burst(&chat,0,chat.len());
        assert_eq!(groups.iter().map(|g|g.indices.clone()).collect::<Vec<_>>(),vec![vec![0,2],vec![1],vec![3],vec![4]]);
    }
}
