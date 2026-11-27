#[test]
fn structured_tool_lifecycles_keep_outputs_in_one_collapsed_call() {
    let mut chat = vec![line(Role::User, "Inspect the project")];
    for (agent, event) in [
        (Agent::Codex, r#"{"type":"item.started","item":{"id":"cmd-1","type":"command_execution","command":"printf secret-command","status":"in_progress"}}"#),
        (Agent::Codex, r#"{"type":"item.updated","item":{"id":"cmd-1","type":"command_execution","command":"printf secret-command","aggregated_output":"private-result","status":"in_progress"}}"#),
        (Agent::Codex, r#"{"type":"item.completed","item":{"id":"cmd-1","type":"command_execution","command":"printf secret-command","aggregated_output":"private-result","exit_code":0,"status":"completed"}}"#),
        (Agent::Codex, r#"{"type":"item.started","item":{"id":"mcp-1","type":"mcp_tool_call","server":"fullapp","tool":"get_project","arguments":{}}}"#),
        (Agent::Codex, r#"{"type":"item.completed","item":{"id":"mcp-1","type":"mcp_tool_call","server":"fullapp","tool":"get_project","arguments":{},"result":{"content":[{"type":"text","text":"private-project"}]},"status":"completed"}}"#),
        (Agent::Claude, r#"{"type":"assistant","message":{"content":[{"type":"tool_use","id":"claude-1","name":"Bash","input":{"command":"false"}}]}}"#),
        (Agent::Claude, r#"{"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"claude-1","content":"private-error","is_error":true}]}}"#),
        (Agent::Gemini, r#"{"type":"tool_use","tool_id":"gemini-1","tool_name":"run_shell_command","parameters":{"command":"pwd"}}"#),
        (Agent::Gemini, r#"{"type":"tool_result","tool_id":"gemini-1","status":"success","output":"private-folder"}"#),
    ] { append_lines(&mut chat, parse(agent, event), false); }
    assert_eq!(chat.len(), 5, "Updates/results must not create more rows");
    assert_eq!(chat[1].tool.as_ref().unwrap().output, "private-result");
    assert_eq!(chat[1].tool.as_ref().unwrap().state, ToolState::Complete);
    assert!(chat[2].tool.as_ref().unwrap().output.contains("private-project"));
    assert_eq!(chat[3].tool.as_ref().unwrap().state, ToolState::Failed);
    assert_eq!(chat[4].tool.as_ref().unwrap().output, "private-folder");
    assert!(is_shell(&chat[4]));
    let groups = crate::ai::tool_groups::group_burst(&chat, 1, 5);
    assert_eq!(groups[0].indices, vec![1, 3, 4], "Shell calls share a subject inside a tool burst");
    assert_eq!(groups[1].indices, vec![2]);
    // IDs can restart in another turn and must not rewrite the previous one.
    append_lines(&mut chat, vec![line(Role::User, "Again")], false);
    append_lines(&mut chat, parse(Agent::Gemini, r#"{"type":"tool_use","tool_id":"gemini-1","tool_name":"run_shell_command","parameters":{"command":"ls"}}"#), false);
    assert_eq!(chat.len(), 7);
    assert_eq!(chat[4].tool.as_ref().unwrap().output, "private-folder");
    let mut answer = Vec::new();
    for event in [r#"{"type":"init","session_id":"s"}"#,
        r#"{"type":"message","role":"assistant","content":"Hello ","delta":true}"#,
        r#"{"type":"message","role":"assistant","content":"world","delta":true}"#] {
        append_lines(&mut answer, parse(Agent::Gemini, event), false);
    }
    assert_eq!(answer.len(), 1);
    assert_eq!(answer[0].text, "Hello world");
}

#[test]
fn shell_commands_are_collapsed_in_the_real_chat_panel() {
    let ctx = egui::Context::default();
    let mut app = FlowApp::for_test_sample(&ctx);
    app.ai.chat.lock().unwrap().extend([
        line(Role::User, "Connect the app state"),
        line(Role::Agent, "I will check the project."),
        line(Role::Tool, "run first-private-command"),
        line(Role::Tool, "run second-private-command"),
        line(Role::Agent, "The project is ready."),
    ]);
    let mut labels = Vec::new();
    for _ in 0..4 {
        let output = ctx.run(egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(433.0, 900.0))),
            ..Default::default()
        }, |ctx| { egui::CentralPanel::default().show(ctx, |ui| chat_panel(&mut app.local, &mut app.ai, &mut app.editor, ui)); });
        labels = output.shapes.iter().filter_map(|s| match &s.shape {
            egui::Shape::Text(t) => Some(t.galley.job.text.clone()), _ => None
        }).collect();
    }
    assert!(labels.iter().any(|s| s == "Ran 2 shell commands"), "Missing compact group: {labels:?}");
    assert!(!labels.iter().any(|s| s.contains("private-command")), "Commands must start collapsed");
    assert!(labels.iter().any(|s| s == "The project is ready."));
    fn frame(ctx: &egui::Context, app: &mut FlowApp, events: Vec<egui::Event>) -> egui::FullOutput {
        ctx.run(egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(433.0, 900.0))),
            events, ..Default::default()
        }, |ctx| { egui::CentralPanel::default().show(ctx, |ui| chat_panel(&mut app.local, &mut app.ai, &mut app.editor, ui)); })
    }
    for opening in [true, false] {
        let output = frame(&ctx, &mut app, vec![]);
        let pos = output.shapes.iter().find_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.job.text == "Ran 2 shell commands" => Some(t.pos + t.galley.size() / 2.0), _ => None
        }).unwrap();
        for pressed in [true, false] {
            frame(&ctx, &mut app, vec![egui::Event::PointerMoved(pos), egui::Event::PointerButton {
                pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE,
            }]);
        }
        let output = frame(&ctx, &mut app, vec![]);
        let visible = output.shapes.iter().any(|s| match &s.shape {
            egui::Shape::Text(t) => t.galley.job.text.contains("first-private-command"), _ => false
        });
        assert_eq!(visible, opening, "Click must toggle the real command details");
    }
}
#[test]
fn expanded_large_group_keeps_its_header_visible_at_1100_by_700() {
    let ctx = egui::Context::default();
    let mut app = FlowApp::for_test_sample(&ctx);
    let mut chat = vec![line(Role::User, "Inspect the project"), line(Role::Agent, "I will inspect the files.")];
    chat.extend((0..20).map(|i| line(Role::Tool, format!("run private-command-{i}"))));
    chat.extend((0..3).map(|i| line(Role::Tool, format!("other-tool-{i}"))));
    chat.push(line(Role::Agent, "Now I will check the models."));
    chat.extend((0..14).map(|i| line(Role::Tool, format!("run model-{i}"))));
    *app.ai.chat.lock().unwrap() = chat;
    app.ai.expanded_tools.insert(2);
    let mut visible = false;
    for _ in 0..120 {
        let output = ctx.run(egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1100.0, 700.0))),
            ..Default::default()
        }, |ctx| { egui::CentralPanel::default().show(ctx, |ui| chat_panel(&mut app.local, &mut app.ai, &mut app.editor, ui)); });
        visible = output.shapes.iter().any(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.job.text == "Ran 20 shell commands" =>
                shape.clip_rect.contains_rect(egui::Rect::from_min_size(text.pos, text.galley.size())),
            _ => false,
        });
    }
    assert!(visible, "Opening details must leave the collapse control visible");
}
#[cfg(target_os = "macos")]
#[test]
fn delivered_pastes_bypass_the_synthetic_timer_in_the_real_egui_input_path() {
    let mut builder = super::AiBuilder::default();
    let ctx = egui::Context::default();
    let start = std::time::Instant::now();
    let command = egui::Modifiers { mac_cmd: true, command: true, ..Default::default() };
    let command_v = || egui::Event::Key {
        key: egui::Key::V, physical_key: Some(egui::Key::V), pressed: true,
        repeat: false, modifiers: command,
    };
    let mut request = |events: Vec<egui::Event>, ms| {
        let mut requested = false;
        let _ = ctx.run(egui::RawInput { events, modifiers: command, ..Default::default() }, |ctx| {
            requested = ctx.input(|input| builder.composer_paste_requested(input,
                start + std::time::Duration::from_millis(ms)));
        });
        requested
    };
    assert!(request(vec![egui::Event::Paste("first".into())], 0));
    assert!(request(vec![egui::Event::Paste("second".into())], 50));
    // Normal delivery does not delay the first key-only fallback.
    assert!(request(vec![command_v()], 60));
    assert!(!request(vec![command_v()], 100));
    // Delivery remains valid even while a synthetic request is throttled.
    assert!(request(vec![command_v(), egui::Event::Paste("third".into())], 120));
    assert!(!request(vec![command_v()], 360));
    assert!(request(vec![command_v()], 361));
    assert!(!request(vec![], 700));
    assert!(!request(vec![egui::Event::Text("v".into())], 701));
}

#[cfg(target_os = "macos")]
#[test]
fn synthetic_paste_requires_more_than_point_three_seconds() {
    let mut builder = super::AiBuilder::default();
    let start = std::time::Instant::now();
    assert!(builder.accept_synthetic_paste(start));
    assert!(!builder.accept_synthetic_paste(start + std::time::Duration::from_millis(299)));
    assert!(!builder.accept_synthetic_paste(start + std::time::Duration::from_millis(300)));
    // Rejected duplicate events do not push the next eligible time back.
    assert!(builder.accept_synthetic_paste(start + std::time::Duration::from_millis(301)));
}
use super::*;
use egui::vec2;
use std::path::Path;

#[test]
fn commands_and_events() {
    let d = Path::new("/tmp/p");
    let c = args(Agent::Claude, "hi", d, "", true, true);
    assert_eq!(c[..2], ["-p", "hi"]);
    assert!(c.contains(&"stream-json".to_string()) && c.contains(&"--verbose".to_string()) && c.contains(&"acceptEdits".to_string()) && c.contains(&"--continue".to_string()));
    let x = args(Agent::Codex, "hi", d, "gpt-5", false, true);
    assert_eq!(x[0], "exec");
    assert!(x.contains(&"--skip-git-repo-check".to_string()) && x.contains(&"read-only".to_string()) && x.last() == Some(&"hi".to_string()));
    assert!(!x.contains(&"--continue".to_string()));
    let g = args(Agent::Gemini, "hi", d, "", true, false);
    assert!(g.contains(&"auto_edit".to_string()));
    let a = args(Agent::Antigravity, "hi", d, "", true, false);
    assert!(a.contains(&"auto".to_string()));
    // Claude stream-json
    let l = parse(Agent::Claude, r#"{"type":"assistant","message":{"content":[{"type":"text","text":"Hello"},{"type":"tool_use","name":"Edit","input":{"file_path":"lib/main.dart"}}]}}"#);
    assert_eq!(l.len(), 2);
    assert_eq!(l[0].role, Role::Agent);
    assert!(l[1].text.contains("lib/main.dart"));
    assert!(parse(Agent::Claude, r#"{"type":"result","result":"x","total_cost_usd":0.01,"duration_ms":2000}"#)[0].text.starts_with("Done"));
    // Codex exec --json
    assert_eq!(parse(Agent::Codex, r#"{"type":"item.completed","item":{"type":"agent_message","text":"Done it"}}"#)[0].text, "Done it");
    assert_eq!(parse(Agent::Codex, r#"{"type":"turn.failed","error":{"message":"boom"}}"#)[0].role, Role::Error);
    // plain text
    assert_eq!(parse(Agent::Gemini, "Sure, here it is")[0].role, Role::Agent);
    assert!(needs_sign_in("Error: Not logged in. Please run /login"));
    assert!(needs_sign_in("Please set an Auth method in your settings.json"));
    // Antigravity stream-json, as agy prints it
    assert_eq!(parse(Agent::Antigravity, r#"{"event":"step_update","step_update":{"step_type":"agent_response","state":"ACTIVE","text_delta":"OK"}}"#)[0].role, Role::Delta);
    assert!(parse(Agent::Antigravity, r#"{"event":"result","result":{"status":"SUCCESS","response":"OK\n","duration_seconds":10.8}}"#)[0].text.starts_with("Done"));
    assert!(parse(Agent::Antigravity, r#"{"event":"step_update","step_update":{"step_type":"user_input","state":"DONE"}}"#).is_empty());
    // Codex warnings are not failures
    assert_eq!(parse(Agent::Codex, r#"{"type":"item.completed","item":{"type":"error","message":"Model metadata not found"}}"#)[0].role, Role::Info);
    assert!(model_refused("The 'gpt-6-astra' model is not supported when using Codex with a ChatGPT account."));
    // permissions: development commands go through, refusals become one-click rules
    let c = args_for(Agent::Claude, "hi", d, "", "edit", false, &["Bash(npm:*)".to_string()]);
    assert!(c.contains(&"--allowedTools".to_string()) && c.contains(&"Bash(flutter:*)".to_string()) && c.contains(&"Bash(npm:*)".to_string()));
    assert!(args_for(Agent::Claude, "hi", d, "", "full", false, &[]).contains(&"--dangerously-skip-permissions".to_string()));
    assert!(args_for(Agent::Gemini, "hi", d, "", "full", false, &[]).contains(&"yolo".to_string()));
    assert!(args_for(Agent::Codex, "hi", d, "", "edit", false, &[]).contains(&"sandbox_workspace_write.network_access=true".to_string()));
    assert!(args_for(Agent::Antigravity, "hi", d, "", "edit", false, &[]).contains(&"auto".to_string()));
    let r = parse(Agent::Claude, r#"{"type":"result","result":"I need permission","permission_denials":[{"tool_name":"Bash","tool_input":{"command":"npm install"}},{"tool_name":"Bash","tool_input":{"command":"npm test"}}]}"#);
    assert_eq!(r.iter().filter(|l| l.role == Role::Blocked).count(), 1);
    assert_eq!(r[0].text, "command(npm)");
    // the original's rule syntax, translated for each agent; deny wins over ask, ask over allow
    assert_eq!(to_claude("command(git)").as_deref(), Some("Bash(git:*)"));
    assert_eq!(to_claude("write_file(src/)").as_deref(), Some("Edit(src/**)"));
    assert_eq!(to_claude("read_url(google.com)").as_deref(), Some("WebFetch(domain:google.com)"));
    assert_eq!(to_claude("mcp(fullapp/*)").as_deref(), Some("mcp__fullapp"));
    assert_eq!(to_claude("mcp(fullapp/add_page)").as_deref(), Some("mcp__fullapp__add_page"));
    assert_eq!(to_gemini("command(flutterflow)").as_deref(), Some("run_shell_command(flutterflow)"));
    let mut proj = crate::core::model::Project::blank("Demo");
    crate::core::project_setting::ai::RULES_ALLOW.set(&mut proj, "command(git)\ncommand(npm)\ncommand(flutter)");
    crate::core::project_setting::ai::RULES_ASK.set(&mut proj, "command(npm)");
    crate::core::project_setting::ai::RULES_DENY.set(&mut proj, "command(git)");
    let (allow, deny) = effective_rules(&proj, &["command(curl)".to_string()]);
    assert!(allow.contains(&"command(flutter)".to_string()) && allow.contains(&"command(curl)".to_string()));
    assert!(!allow.contains(&"command(npm)".to_string()) && !allow.contains(&"command(git)".to_string()));
    assert_eq!(deny, vec!["command(git)".to_string()]);
    let c = args_rules(Agent::Claude, "hi", d, "", "edit", false, &allow, &deny);
    assert!(c.contains(&"Bash(curl:*)".to_string()) && c.contains(&"--disallowedTools".to_string()) && !c.contains(&"Bash(npm:*)".to_string()));
    // defaults when nothing is set, and rules allowed before the lists existed carry over
    let mut old = crate::core::model::Project::blank("Demo");
    crate::core::project_setting::ai::ALLOWED.set(&mut old, "Bash(npm:*)");
    let r = rules(&old, "allow");
    // the defaults always apply (cd and the person's command proxy included), deny still wins
    let (a2, _) = effective_rules(&old, &[]);
    assert!(a2.contains(&"command(cd)".to_string()) && a2.contains(&"command(rtk)".to_string()));
    assert!(r.contains(&"command(flutter)".to_string()) && r.contains(&"command(npm)".to_string()));
    assert!(asks_permission("Could you approve running flutter pub get?"));
    // tool names as the agents report them (Claude, Gemini) all read back to the project operation
    assert_eq!(flutterflow_tool("mcp__fullapp__add_page").as_deref(), Some("add_page"));
    assert_eq!(flutterflow_tool("fullapp__insert_widget").as_deref(), Some("insert_widget"));
    assert_eq!(flutterflow_tool("mcp_fullapp_get_project").as_deref(), Some("get_project"));
    assert!(flutterflow_tool("Bash").is_none() && flutterflow_tool("fullappx").is_none() && flutterflow_tool("mcp__flutterflow_ai__add_page").is_none());
    let l = parse(Agent::Claude, r#"{"type":"assistant","message":{"content":[{"type":"tool_use","name":"mcp__fullapp__add_page","input":{"name":"Booking"}}]}}"#);
    assert_eq!(l[0].text, "✦ add_page Booking");
}

#[test]
fn agent_edits_the_builder_project() {
    let cur = crate::export::codegen::kitchen_sink();
    let mut v = serde_json::to_value(&cur).unwrap();
    // the agent adds a page with a minimal widget tree and id 0, as the README says
    v["pages"].as_array_mut().unwrap().push(serde_json::json!({
        "id": 0, "name": "Booking",
        "root": { "id": 0, "kind": "Column", "children": [ { "id": 0, "kind": "Text", "props": { "text": "Book an appointment" } }, { "id": 0, "kind": "Button" } ] }
    }));
    let p = load_agent_project(&v.to_string(), &cur).unwrap();
    assert_eq!(p.pages.len(), cur.pages.len() + 1);
    let pg = p.pages.last().unwrap();
    assert!(pg.id != 0 && pg.route == "/booking" && pg.root.children.len() == 2 && pg.root.children[0].props.text() == "Book an appointment");
    assert!(project_diff(&cur, &p).contains("added Booking"));
    // A project setting is said by name (T7 bench, 9: the bottom bar switched on was only "settings").
    let mut nav = cur.clone();
    nav.show_nav_bar = !cur.show_nav_bar;
    assert_eq!(project_diff(&cur, &nav), format!("show_nav_bar: {} → {}", cur.show_nav_bar, nav.show_nav_bar));
    nav.name = format!("{} 2", cur.name);
    let said = project_diff(&cur, &nav);
    assert!(said.starts_with(&format!("name: {} → {} 2; ", cur.name, cur.name)) && said.contains("show_nav_bar: "), "{said}");
    assert!(crate::export::codegen::all_files(&p).iter().any(|f| f.path.contains("booking")));
    // unknown widgets are refused with a clear reason, and the project stays as it was
    let mut bad = serde_json::to_value(&cur).unwrap();
    bad["pages"][0]["root"]["kind"] = serde_json::json!("Spaceship");
    assert!(load_agent_project(&bad.to_string(), &cur).unwrap_err().contains("Spaceship"));
}

#[test]
fn live_import_waits_for_a_complete_valid_project() {
    let dir = std::env::temp_dir().join(format!("fullapp-partial-project-{}", crate::core::model::new_id()));
    let project = crate::core::model::Project::blank("Partial edit");
    let mut observed = write_project_file(&dir, &project).unwrap();
    let pending = Shared::default();
    std::fs::write(dir.join(PROJECT_FILE), "{\"pages\":[").unwrap();
    assert!(!publish_project(&dir, &project, &mut observed, &pending, false));
    assert!(pending.lock().unwrap().is_none());
    let mut generated = project.clone();
    generated.pages[0].root.children.push(crate::core::model::Node::new(crate::core::model::Kind::Text));
    std::fs::write(dir.join(PROJECT_FILE), serde_json::to_string(&generated).unwrap()).unwrap();
    assert!(publish_project(&dir, &project, &mut observed, &pending, false));
    assert_eq!(load_agent_project(pending.lock().unwrap().as_ref().unwrap(), &project).unwrap().pages, generated.pages);
    assert!(!publish_project(&dir, &project, &mut observed, &pending, false));
    std::fs::remove_dir_all(dir).unwrap();
}

/// AGENTS.md / CLAUDE.md with an older FullApp part get the new instructions, the person's notes kept;
/// FullApp's part, found again by its lines, follows FullApp and nothing else changes.
#[test]
fn instructions_follow_fullapp_and_keep_the_persons_notes() {
    let dir = std::env::temp_dir().join(format!("fullapp-instructions-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let previous = format!("{AGENTS_START}\nold instructions\n{AGENTS_END}\n");
    std::fs::write(dir.join("AGENTS.md"), format!("{previous}\nKeep French labels.\n")).unwrap();
    std::fs::write(dir.join("CLAUDE.md"), format!("{previous}\nSee also AGENTS.md.\n")).unwrap();
    let written = write_agent_files(&dir, &crate::export::codegen::Names::STANDARD, "Demo");
    assert!(written.contains(&"AGENTS.md".to_string()) && written.contains(&"CLAUDE.md".to_string()), "{written:?}");
    let agents = std::fs::read_to_string(dir.join("AGENTS.md")).unwrap();
    assert!(agents.starts_with(AGENTS_START) && agents.ends_with(&format!("{AGENTS_END}\n\nKeep French labels.\n")), "{agents}");
    assert!(agents.contains("**Pages and components are Dart files** in `fullapp/dsl/`") && agents.contains("--check-dart fullapp/dsl") && agents.contains("--apply-dart fullapp/dsl") && agents.contains("get_page_dart"));
    assert!(!agents.contains("old instructions"));
    let block = &agents[..agents.find("\nKeep French labels.").unwrap()];
    for name in ["CLAUDE.md", "GEMINI.md"] {
        assert_eq!(std::fs::read_to_string(dir.join(name)).unwrap(), format!("{block}\nSee also AGENTS.md.\n"), "{name}");
    }
    assert!(write_agent_files(&dir, &crate::export::codegen::Names::STANDARD, "Demo").is_empty());
    // Notes before FullApp's part stay too when the part is rewritten.
    std::fs::write(dir.join("AGENTS.md"), format!("My notes first.\n{}", agents.replace("apply your edits before you finish", "old words"))).unwrap();
    assert_eq!(write_agent_files(&dir, &crate::export::codegen::Names::STANDARD, "Demo"), ["AGENTS.md"]);
    assert_eq!(std::fs::read_to_string(dir.join("AGENTS.md")).unwrap(), format!("My notes first.\n{agents}"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn agent_files_written_once() {
    let dir = crate::repo::root().join("target/test-scratch/ai");
    std::fs::create_dir_all(&dir).unwrap();
    for f in ["AGENTS.md", "CLAUDE.md", ".claude/settings.json"] {
        let p = dir.join(f);
        if p.exists() {
            std::fs::write(&p, "kept").unwrap();
        }
    }
    let _ = std::fs::remove_file(dir.join("GEMINI.md"));
    let first = write_agent_files(&dir, &crate::export::codegen::Names::STANDARD, "Demo");
    assert!(dir.join("GEMINI.md").exists());
    let again = write_agent_files(&dir, &crate::export::codegen::Names::STANDARD, "Demo");
    assert!(again.is_empty());
    assert!(first.len() <= 5);
    let settings = std::fs::read_to_string(dir.join(".claude/settings.json")).unwrap();
    assert!(settings == "kept" || serde_json::from_str::<serde_json::Value>(&settings).is_ok());
}
