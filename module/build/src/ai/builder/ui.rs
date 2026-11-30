#![allow(unused_imports)]
use fullapp_theme::{color as hue, Role as Tone};
use fullapp_i18n::t;
use super::*;
use egui::{vec2, Color32, RichText, Stroke, Ui};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use crate::ai::builder::AiBuilder;
use crate::editor::Editor;
use crate::run::localrun::LocalRun;
use fullapp_build_core::ai::providers as providers_core;

const SPARKLE: &str = "auto_awesome";
const ADD_ICON: &str = "add";

pub fn agents_panel(local: &mut LocalRun, ai: &mut AiBuilder, editor: &mut Editor, ui: &mut Ui) {
    agents_panel_for(local, ai, editor, ui, true);
}

pub fn home_agents_panel(local: &mut LocalRun, ai: &mut AiBuilder, editor: &mut Editor, ui: &mut Ui) {
    agents_panel_for(local, ai, editor, ui, false);
}

pub(crate) fn agents_panel_for(local: &mut LocalRun, ai: &mut AiBuilder, editor: &mut Editor, ui: &mut Ui, project_context: bool) {
    let ctx = ui.ctx().clone();
    if !ai.checked {
        check_all(ai, &ctx);
    }
    ui.label(RichText::new(t!("build-ai-set-up-your-ai-agent")).strong().size(15.0));
    ui.label(RichText::new(t!("build-ai-build-and-edit-this-project")).color(hue(ui, Tone::TextMuted)).size(12.0));
    ui.horizontal(|ui| {
        let checking = *ai.checking.lock().unwrap();
        if ui.add_enabled(!checking, egui::Button::new(t!("build-ai-check-again"))).clicked() {
            check_all(ai, &ctx);
        }
        if checking {
            ui.spinner();
        }
    });
    ui.add_space(6.0);
    let statuses = ai.status.lock().unwrap().clone();
    let dir = project_dir(local, editor);
    let mut do_test = None;
    for (i, a) in AGENTS.iter().enumerate() {
        let s = &statuses[i];
        let on = ai.sel == i;
        let r = egui::Frame::new()
            .fill(if on { hue(ui, Tone::BuildStudioChipOn) } else { hue(ui, Tone::SurfaceRaised) })
            .stroke(Stroke::new(1.0, if on { hue(ui, Tone::AccentHover) } else { hue(ui, Tone::Line) }))
            .corner_radius(8)
            .inner_margin(egui::Margin::same(10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new(a.name()).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (t, c) = match (&s.path, s.signed_in) {
                            (None, _) if !s.looked => (t!("build-ai-checking"), hue(ui, Tone::TextMuted)),
                            (None, _) => (t!("build-ai-not-installed"), hue(ui, Tone::TextMuted)),
                            (_, Some(true)) => (t!("build-ai-signed-in"), hue(ui, Tone::Success)),
                            (_, Some(false)) => (t!("build-ai-not-signed-in"), hue(ui, Tone::BuildStudioYellow)),
                            (_, None) => (t!("build-ai-sign-in-unknown"), hue(ui, Tone::TextMuted)),
                        };
                        ui.label(RichText::new(t).color(c).size(11.5));
                    });
                });
                ui.label(RichText::new(if !s.looked { t!("build-ai-looking-for-it-on-this").to_string() } else if s.path.is_some() { if s.version.is_empty() { t!("build-ai-installed").to_string() } else { t!("build-ai-installed-version", version = short(&s.version, 40)) } } else { a.install().to_string() }).color(hue(ui, Tone::TextMuted)).size(11.0).monospace());
                ui.horizontal_wrapped(|ui| {
                    if !s.looked {
                        ui.add(egui::Spinner::new().size(12.0));
                    } else if s.path.is_none() {
                        if ui.small_button(t!("build-ai-install-in-terminal")).clicked() {
                            in_terminal(&dir, a.install());
                        }
                        if ui.small_button(t!("build-ai-copy-command")).clicked() {
                            ui.ctx().copy_text(a.install().to_string());
                        }
                    } else {
                        if s.signed_in != Some(true) && ui.small_button(t!("build-ai-sign-in-to", agent = a.name())).on_hover_text(a.sign_in().1).clicked() {
                            in_terminal(&dir, a.sign_in().0);
                        }
                        if ui.add_enabled(!s.testing, egui::Button::new(t!("build-ai-test-connection")).small()).on_hover_text(t!("build-ai-sends-one-tiny-read-only")).clicked() {
                            do_test = Some(i);
                        }
                        if s.testing {
                            ui.add(egui::Spinner::new().size(12.0));
                        }
                    }
                    if ui.small_button(t!("build-ai-docs")).clicked() {
                        ui.ctx().open_url(egui::OpenUrl::new_tab(a.docs()));
                    }
                });
                if let Some((ok, msg)) = &s.test {
                    ui.label(RichText::new(if *ok { format!("✔ {msg}") } else { format!("✗ {msg}") }).color(if *ok { hue(ui, Tone::Success) } else { hue(ui, Tone::BuildStudioYellow) }).size(11.5));
                }
            });
        if r.response.interact(egui::Sense::click()).clicked() {
            ai.sel = i;
        }
        ui.add_space(6.0);
    }
    if let Some(i) = do_test {
        test(local, ai, editor, i, &ctx);
    }
    let a = AGENTS[ai.sel];
    ui.separator();
    ui.label(RichText::new(t!("build-ai-agent-settings", agent = a.name())).strong());
    let key = crate::core::project_setting::ai::model(a.key());
    let mut model = key.get(&editor.project);
    let options = ai.status.lock().unwrap()[ai.sel].models.clone();
    ui.label(RichText::new(t!("build-ai-model")).color(hue(ui, Tone::TextMuted)).size(12.0));
    ui.horizontal(|ui| {
        egui::ComboBox::from_id_salt(("ai_model", a.key())).width(170.0).selected_text(if model.is_empty() { t!("build-ai-default") } else { model.clone() }).show_ui(ui, |ui| {
            ui.selectable_value(&mut model, String::new(), t!("build-ai-default-the-agent-s-own"));
            for m in &options {
                ui.selectable_value(&mut model, m.clone(), m);
            }
        });
        ui.add(egui::TextEdit::singleline(&mut model).hint_text(t!("build-ai-or-type-a-model")).desired_width(ui.available_width()));
    });
    if model.trim() != key.str(&editor.project) {
        key.set(editor.project.scope(), model.trim().to_string());
    }
    ui.label(RichText::new(t!("build-ai-providers")).color(hue(ui, Tone::TextMuted)).size(12.0));
    let current_provider = providers_core::selected(&editor.project, a.key());
    let mut chosen = current_provider.clone();
    ui.horizontal(|ui| {
        egui::ComboBox::from_id_salt(("ai_provider", a.key())).width(170.0)
            .selected_text(providers_core::find(&chosen).map(|p| p.label.to_string()).unwrap_or_else(|| chosen.clone()))
            .show_ui(ui, |ui| {
                for provider in providers_core::PROVIDERS {
                    ui.selectable_value(&mut chosen, provider.id.to_string(), provider.label);
                }
            });
        let mut typed = chosen.clone();
        if ui.add(egui::TextEdit::singleline(&mut typed).hint_text(t!("build-ai-provider-id")).desired_width(ui.available_width())).changed() {
            chosen = typed.trim().to_string();
        }
    });
    if chosen != current_provider && !chosen.is_empty() {
        if providers_core::find(&chosen).is_some() {
            providers_core::choose(editor.project.scope(), a.key(), &chosen);
        } else {
            crate::core::project_setting::ai::provider(a.key()).set(editor.project.scope(), chosen.clone());
        }
    }
    if let Some(provider) = providers_core::find(&providers_core::selected(&editor.project, a.key())) {
        ui.label(RichText::new(t!("build-ai-provider-default-model", model = provider.default_model)).color(hue(ui, Tone::TextMuted)).size(11.5));
        if ui.small_button(t!("build-ai-provider-docs")).clicked() {
            ui.ctx().open_url(egui::OpenUrl::new_tab(provider.docs));
        }
    }
    ui.label(RichText::new(t!("build-ai-provider-config")).color(hue(ui, Tone::TextMuted)).size(12.0));
    let config_key = crate::core::project_setting::ai::provider_config(a.key());
    let mut provider_config = config_key.get(&editor.project);
    if ui.add(egui::TextEdit::multiline(&mut provider_config).hint_text(t!("build-ai-provider-config-hint")).desired_rows(2).desired_width(f32::INFINITY).font(egui::TextStyle::Monospace)).changed() {
        config_key.set(editor.project.scope(), provider_config.trim().to_string());
    }
    if a == Agent::Gemini && project_context {
        let dir = project_dir(local, editor);
        if gemini_trusts(&dir) {
            ui.label(RichText::new(t!("build-ai-gemini-trusts-the-project-folder")).color(hue(ui, Tone::Success)).size(12.0));
        } else if ui.button(t!("build-ai-trust-this-folder-for-gemini")).on_hover_text(t!("build-ai-gemini-cli-only-edits-files")).clicked() {
            let msg = match trust_for_gemini(&dir) {
                Ok(()) => line(Role::Info, t!("build-ai-gemini-now-trusts", folder = dir.display().to_string())),
                Err(e) => line(Role::Error, t!("build-ai-gemini-trust-failed", error = e.to_string())),
            };
            ai.chat.lock().unwrap().push(msg);
        }
    }
    let mut mode = crate::core::project_setting::ai::MODE.get(&editor.project);
    ui.label(RichText::new(t!("build-ai-permissions")).color(hue(ui, Tone::TextMuted)).size(12.0));
    ui.radio_value(&mut mode, "edit".to_string(), t!("build-ai-mode-edit")).on_hover_text(t!("build-ai-edits-files-and-runs-flutter"));
    ui.radio_value(&mut mode, "full".to_string(), t!("build-ai-mode-full")).on_hover_text(t!("build-ai-never-asks-the-agent-may"));
    ui.radio_value(&mut mode, "plan".to_string(), t!("build-ai-mode-plan")).on_hover_text(t!("build-ai-read-only-the-agent-answers"));
    ui.add_space(4.0);
    egui::CollapsingHeader::new(RichText::new(t!("build-ai-permission-rules")).strong()).id_salt("ai_rules").show(ui, |ui| {
        let _ = RULES_HELP;
        ui.label(RichText::new(t!("build-ai-rules-help")).color(hue(ui, Tone::TextMuted)).size(11.5));
        for (list, title) in [("allow", "build-ai-rules-allow"), ("ask", "build-ai-rules-ask"), ("deny", "build-ai-rules-deny")] {
            ui.label(RichText::new(fullapp_i18n::tr(&crate::LOCALE, title)).size(12.5).strong());
            let mut text = rules(&editor.project, list).join("\n");
            let hint = match list {
                "allow" => "command(flutter)",
                "ask" => "command(git push)",
                _ => "command(rm)",
            };
            if ui.add(egui::TextEdit::multiline(&mut text).hint_text(hint).desired_rows(if list == "allow" { 4 } else { 2 }).desired_width(f32::INFINITY).font(egui::TextStyle::Monospace)).changed() {
                rules_key(list).set(editor.project.scope(), text);
            }
            let bad: Vec<String> = rules(&editor.project, list).into_iter().filter(|r| split_rule(r).is_none() && r.contains(' ')).collect();
            if !bad.is_empty() {
                ui.label(RichText::new(t!("build-ai-not-a-rule", rules = bad.join(", "))).color(hue(ui, Tone::BuildStudioYellow)).size(11.5));
            }
        }
        if ui.small_button(t!("build-ai-reset-to-the-defaults")).clicked() {
            for l in ["allow", "ask", "deny"] {
                rules_key(l).clear(editor.project.scope());
            }
            crate::core::project_setting::ai::ALLOWED.clear(editor.project.scope());
        }
    });
    if mode != crate::core::project_setting::ai::MODE.str(&editor.project) {
        crate::core::project_setting::ai::MODE.set(editor.project.scope(), mode);
    }
    let mut chime = crate::core::project_setting::ai::CHIME.on(&editor.project);
    if ui.checkbox(&mut chime, t!("build-ai-play-a-chime")).changed() {
        crate::core::project_setting::ai::CHIME.set(editor.project.scope(), chime);
    }
    #[cfg(target_os = "macos")]
    if chime {
        let mut name = crate::core::project_setting::ai::CHIME_NAME.or(&editor.project, fullapp_platform::sound::DEFAULT_SOUND);
        ui.horizontal(|ui| {
            ui.label(t!("build-ai-completion-sound"));
            if ui.add(egui::TextEdit::singleline(&mut name).desired_width(140.0))
                .on_hover_text(t!("build-ai-a-macos-sound-name-such")).changed() {
                crate::core::project_setting::ai::CHIME_NAME.set(editor.project.scope(), name);
            }
        });
    }
    let mut cont = crate::core::project_setting::ai::CONTINUE.on(&editor.project);
    ui.add_enabled_ui(a.can_continue(), |ui| {
        if ui.checkbox(&mut cont, t!("build-ai-continue-the-conversation")).on_disabled_hover_text(t!("build-ai-starts-each-message-fresh")).changed() {
            crate::core::project_setting::ai::CONTINUE.set(editor.project.scope(), cont);
        }
    });
}

pub(crate) fn is_shell(line: &Line) -> bool {
    line.role == Role::Tool && line.tool.as_ref().map(|t| t.shell).unwrap_or_else(||
        ["run ", "Bash ", "shell_command ", "run_shell_command "].iter().any(|p| line.text.starts_with(p)))
}

pub(crate) fn tool_title(line: &Line) -> String {
    let Some(tool) = &line.tool else { return line.text.clone() };
    if tool.shell { return t!("build-ai-shell-command"); }
    fn words(name: &str) -> String {
        name.split('_').filter(|s| !s.is_empty()).map(|s| {
            let mut chars = s.chars();
            chars.next().map(|c| c.to_uppercase().collect::<String>() + chars.as_str()).unwrap_or_default()
        }).collect::<Vec<_>>().join(" ")
    }
    if let Some(name) = flutterflow_tool(&tool.name) {
        let argument = line.text.strip_prefix(&format!("✦ {name}")).unwrap_or("").trim();
        return format!("{} · {} {}", crate::brand::NAME, words(&name), argument).trim_end().into();
    }
    if let Some(name) = tool.name.strip_prefix("mcp__") {
        if let Some((server, name)) = name.split_once("__") {
            let argument = line.text.strip_prefix(&tool.name).unwrap_or("").trim();
            let server = if server.eq_ignore_ascii_case("flutterflow") { "FlutterFlow".into() } else { words(server) };
            return format!("{} · {} {}", server, words(name), argument).trim_end().into();
        }
    }
    if tool.name.is_empty() { t!("build-ai-tool-result") } else { line.text.clone() }
}

pub(crate) fn tool_group(ui: &mut Ui, chat: &[Line], group: &crate::ai::tool_groups::Group, expanded: &mut std::collections::HashSet<usize>, running: bool) {
    let start = group.indices[0];
    let calls: Vec<_> = group.indices.iter().map(|i| &chat[*i]).collect();
    let active = running && calls.iter().any(|l| l.tool.as_ref().is_some_and(|t| t.state == ToolState::Running));
    let failed = calls.iter().any(|l| l.tool.as_ref().is_some_and(|t| t.state == ToolState::Failed));
    let title = crate::ai::tool_groups::summary(group, chat).unwrap_or_else(|| tool_title(&chat[start]));
    let mut open = expanded.contains(&start);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 33.0), egui::Sense::hover());
    let response = ui.interact(rect, ui.id().with(("tool_group", start)), egui::Sense::click());
    ui.painter().rect(rect, 9, hue(ui, Tone::BuildAiStatusFill),
        Stroke::new(1.0, if failed { hue(ui, Tone::BuildStudioRed) } else { hue(ui, Tone::BuildAiStatusEdge) }), egui::StrokeKind::Inside);
    let icon = if active { "hourglass_top" } else if is_shell(&chat[start]) { "build" } else { "grid_view" };
    ui.painter().text(egui::pos2(rect.left() + 16.0, rect.center().y), egui::Align2::CENTER_CENTER,
        crate::editor::left::material_icon(icon).unwrap(), egui::FontId::new(14.0, egui::FontFamily::Name("material".into())), hue(ui, Tone::TextMuted));
    let fg = if failed { hue(ui, Tone::BuildStudioRed) } else { hue(ui, Tone::TextMuted) };
    let mut job = egui::text::LayoutJob::simple(title.clone(), egui::FontId::proportional(12.0), fg, (rect.width() - 58.0).max(1.0));
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    job.wrap.overflow_character = Some('…');
    let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
    ui.painter().galley(egui::pos2(rect.left() + 30.0, rect.center().y - galley.size().y / 2.0), galley, fg);
    ui.painter().text(egui::pos2(rect.right() - 16.0, rect.center().y), egui::Align2::CENTER_CENTER,
        if open { "⌄" } else { "›" }, egui::FontId::proportional(16.0), hue(ui, Tone::TextMuted));
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &title));
    if response.on_hover_text(&title).clicked() {
        open = !open;
        if open { expanded.insert(start); } else { expanded.remove(&start); }
    }
    if open {
        egui::Frame::new().inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt(("tool_group_details", start)).max_height(320.0).show(ui, |ui| {
            for (index, call) in calls.iter().enumerate() {
                if index > 0 { ui.separator(); }
                ui.label(RichText::new(tool_title(call)).size(12.0).color(hue(ui, Tone::Text)));
                if let Some(tool) = &call.tool {
                    if tool.state == ToolState::Failed { ui.label(RichText::new(t!("build-ai-failed")).size(12.0).color(hue(ui, Tone::BuildStudioRed))); }
                        for text in [&tool.input, &tool.output] {
                            if !text.is_empty() && text != "null" {
                                ui.add(egui::Label::new(RichText::new(text).monospace().size(11.5).color(hue(ui, Tone::TextMuted))).wrap());
                            }
                        }
                } else {
                    ui.add(egui::Label::new(RichText::new(&call.text).monospace().size(11.5).color(hue(ui, Tone::TextMuted))).wrap());
                }
            }
            });
        });
    }
}

pub fn chat_panel(local: &mut LocalRun, ai: &mut AiBuilder, editor: &mut Editor, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let a = AGENTS[ai.sel];
    let dir = project_dir(local, editor);
    let running = *ai.running.lock().unwrap();
    let installed = ai.status.lock().unwrap()[ai.sel].path.is_some();
    ui.label(RichText::new(format!("{} · {}", a.name(), short(&dir.display().to_string(), 60))).color(hue(ui, Tone::TextMuted)).size(11.0)).on_hover_text(dir.display().to_string());
    let chat = ai.chat.lock().unwrap().clone();
    let h = (ui.available_height() - 120.0).max(160.0);
    egui::ScrollArea::vertical().id_salt("ai_chat").max_height(h).stick_to_bottom(ai.expanded_tools.is_empty()).auto_shrink([false, false]).show(ui, |ui| {
        if chat.is_empty() {
            ui.add_space(20.0);
            ui.label(RichText::new(t!("build-ai-build-with-the-ai-agent")).strong().size(15.0));
            ui.label(RichText::new(t!("build-ai-describe-a-page-a-flow")).color(hue(ui, Tone::TextMuted)));
            ui.label(RichText::new(t!("build-ai-it-works-on-the-exported")).color(hue(ui, Tone::TextMuted)).size(12.0));
            ui.add_space(6.0);
            for (key, s) in [("build-ai-suggest-explain", "Explain how this project is organised"), ("build-ai-suggest-dark-mode", "Add a dark mode switch to the settings page"), ("build-ai-suggest-analyze", "Run flutter analyze and fix the errors")] {
                if ui.button(fullapp_i18n::tr(&crate::LOCALE, key)).clicked() {
                    ai.prompt = s.to_string();
                }
            }
        }
        let mut index = 0;
        while index < chat.len() {
            let l = &chat[index];
            if l.role == Role::Tool {
                let end = index + chat[index..].iter().take_while(|l| l.role == Role::Tool).count();
                for group in crate::ai::tool_groups::group_burst(&chat, index, end) {
                    let grouped = group.indices.len() >= 2;
                    let rules = crate::ai::tool_groups::rules();
                    egui::Frame::new().inner_margin(egui::Margin {
                        left: if grouped { rules.tile_left_padding } else { 0 },
                        top: if grouped { rules.tile_top_padding } else { 0 }, right: 0, bottom: 0,
                    }).show(ui, |ui| tool_group(ui, &chat, &group, &mut ai.expanded_tools, running));
                }
                index = end;
                continue;
            }
            let (bg, fg, mono) = match l.role {
                Role::User => (hue(ui, Tone::BuildAiUser), hue(ui, Tone::AccentText), false),
                Role::Agent | Role::Delta => (Color32::TRANSPARENT, hue(ui, Tone::Text), false),
                Role::Tool => (Color32::TRANSPARENT, hue(ui, Tone::TextMuted), true),
                Role::Info => (Color32::TRANSPARENT, hue(ui, Tone::TextMuted), false),
                Role::Error => (hue(ui, Tone::BuildAiError), hue(ui, Tone::BuildStudioRed), false),
                Role::Blocked => (hue(ui, Tone::BuildAiBlocked), hue(ui, Tone::BuildStudioYellow), true),
            };
            let text = match l.role {
                Role::Tool => format!("⚙ {}", l.text),
                Role::Blocked => t!("build-ai-needs-permission", what = l.text.as_str()),
                _ => l.text.clone(),
            };
            egui::Frame::new().fill(bg).corner_radius(8).inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
                ui.set_max_width(ui.available_width());
                let rt = RichText::new(text).color(fg).size(if mono { 11.5 } else { 13.0 });
                ui.label(if mono { rt.monospace() } else { rt });
            });
            ui.add_space(4.0);
            index += 1;
        }
        if running {
            ui.horizontal(|ui| {
                ui.spinner();
                let secs = ai.started.map(|s| s.elapsed().as_secs()).unwrap_or(0);
                ui.label(RichText::new(t!("build-ai-working", agent = a.name(), time = format!("{}:{:02}", secs / 60, secs % 60))).color(hue(ui, Tone::TextMuted)));
                ui.ctx().request_repaint_after(Duration::from_secs(1));
            });
        }
    });
    if !running && !ai.kept.is_empty() {
        let mut lock: Option<String> = None;
        egui::CollapsingHeader::new(RichText::new(t!("build-ai-kept-files", count = ai.kept.len())).color(hue(ui, Tone::TextMuted)).size(12.0)).id_salt("ai_kept").show(ui, |ui| {
            for f in &ai.kept {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(f).monospace().size(11.5));
                    if ui.small_button(t!("build-ai-lock")).on_hover_text(t!("build-ai-locking-will-overwrite-the-file")).clicked() {
                        lock = Some(f.clone());
                    }
                });
            }
        });
        if let Some(f) = lock {
            let msg = match crate::export::codegen::lock_file(&editor.project, &dir, &f) {
                Ok(()) => {
                    ai.kept.retain(|k| k != &f);
                    line(Role::Info, t!("build-ai-locked-file", file = f.as_str()))
                }
                Err(e) => line(Role::Error, t!("build-ai-lock-failed", file = f.as_str(), error = e.to_string())),
            };
            ai.chat.lock().unwrap().push(msg);
        }
    }
    if !running {
        let last_turn: Vec<Line> = chat.iter().rev().take_while(|l| l.role != Role::User).cloned().collect();
        let blocked: Vec<String> = last_turn.iter().filter(|l| l.role == Role::Blocked).map(|l| l.text.clone()).collect();
        let asked = blocked.is_empty() && last_turn.iter().find(|l| l.role == Role::Agent).map(|l| asks_permission(&l.text)).unwrap_or(false);
        if !blocked.is_empty() || asked {
            let mut go: Option<&str> = None;
            egui::Frame::new().fill(hue(ui, Tone::BuildAiPermission)).stroke(Stroke::new(1.0, hue(ui, Tone::BuildStudioYellow))).corner_radius(8).inner_margin(egui::Margin::same(8)).show(ui, |ui| {
                ui.label(RichText::new(if blocked.is_empty() { t!("build-ai-asking-permission", agent = a.name()) } else { t!("build-ai-needs-permission-for", agent = a.name(), what = blocked.join(", ")) }).color(hue(ui, Tone::BuildStudioYellow)));
                ui.horizontal_wrapped(|ui| {
                    if !blocked.is_empty() && ui.add(egui::Button::new(RichText::new(t!("build-ai-always-allow")).color(hue(ui, Tone::AccentText))).fill(hue(ui, Tone::Accent))).on_hover_text(t!("build-ai-adds-it-to-this-project")).clicked() {
                        go = Some("allow");
                    }
                    if !blocked.is_empty() && ui.button(t!("build-ai-allow-once")).on_hover_text(t!("build-ai-only-for-the-next-turn")).clicked() {
                        go = Some("once");
                    }
                    if !blocked.is_empty() && ui.button(t!("build-ai-reject")).on_hover_text(t!("build-ai-the-agent-carries-on-without")).clicked() {
                        go = Some("reject");
                    }
                    if blocked.is_empty() && ui.add(egui::Button::new(RichText::new(t!("build-ai-yes-continue")).color(hue(ui, Tone::AccentText))).fill(hue(ui, Tone::Accent))).clicked() {
                        go = Some("yes");
                    }
                    if crate::core::project_setting::ai::MODE.str(&editor.project) != "full" && ui.button(t!("build-ai-use-full-access-and-continue")).on_hover_text(t!("build-ai-the-agent-won-t-ask")).clicked() {
                        go = Some("full");
                    }
                });
            });
            if let Some(g) = go {
                let mut once = vec![];
                if g == "allow" {
                    let mut list = rules(&editor.project, "allow");
                    let ask = rules(&editor.project, "ask");
                    let deny = rules(&editor.project, "deny");
                    for b in &blocked {
                        if !list.contains(b) {
                            list.push(b.clone());
                        }
                    }
                    crate::core::project_setting::ai::RULES_ALLOW.set(editor.project.scope(), list.join("\n"));
                    crate::core::project_setting::ai::RULES_ASK.set(editor.project.scope(), ask.into_iter().filter(|r| !blocked.contains(r)).collect::<Vec<_>>().join("\n"));
                    crate::core::project_setting::ai::RULES_DENY.set(editor.project.scope(), deny.into_iter().filter(|r| !blocked.contains(r)).collect::<Vec<_>>().join("\n"));
                }
                if g == "once" {
                    once = blocked.clone();
                }
                if g == "full" {
                    crate::core::project_setting::ai::MODE.set(editor.project.scope(), "full");
                }
                ai.prompt = if g == "reject" {
                    format!("Permission rejected for: {}. Don't use it; find another way and continue.", blocked.join(", "))
                } else if a.can_continue() || ai.turns == 0 {
                    "Yes, go ahead: you have permission now. Continue where you stopped.".into()
                } else {
                    "Yes, go ahead: you have permission now. Do what you proposed in your last answer and continue.".into()
                };
                send_with(local, ai, editor, &ctx, &once);
            }
        }
    }
    ui.separator();
    let composer_id = ui.make_persistent_id("ai_composer");
    #[cfg(target_os = "macos")]
    {
        let paste = ui.memory(|memory| memory.has_focus(composer_id))
            && ui.input(|input| ai.composer_paste_requested(input, Instant::now()));
        if paste && paste_image(local, ai, editor) {
            ui.input_mut(|input| input.events.retain(|event| !matches!(event, egui::Event::Paste(_))));
        }
    }
    let send_now = ui.input(|i| i.key_pressed(egui::Key::Enter) && i.modifiers.command);
    ui.add(egui::TextEdit::multiline(&mut ai.prompt).id(composer_id).hint_text(if installed { t!("build-ai-ask-the-agent-to-build") } else { t!("build-ai-set-up-the-agent-first") }).desired_rows(3).desired_width(f32::INFINITY));
    ui.horizontal(|ui| {
        #[cfg(target_os = "macos")]
        if ui.button(t!("build-ai-paste-image")).on_hover_text(t!("build-ai-attach-a-copied-image-or")).clicked() {
            if !paste_image(local, ai, editor) {
                editor.toast(t!("build-ai-no-supported-image-on-the"));
            }
        }
        if running {
            if ui.add(egui::Button::new(RichText::new(t!("build-ai-stop")).color(hue(ui, Tone::AccentText))).fill(hue(ui, Tone::BuildStudioRed))).clicked() {
                ai.stop();
            }
        } else if ui.add_enabled(installed && !ai.prompt.trim().is_empty(), egui::Button::new(RichText::new(t!("build-ai-send")).color(hue(ui, Tone::AccentText))).fill(hue(ui, Tone::Accent)).min_size(vec2(90.0, 30.0))).clicked() || (send_now && installed) {
            send(local, ai, editor, &ctx);
        }
        let mode = match crate::core::project_setting::ai::MODE.str(&editor.project) { "full" => t!("build-ai-mode-full"), "plan" => t!("build-ai-mode-plan"), _ => t!("build-ai-mode-edit") };
        let _ = mode_label;
        ui.label(RichText::new(t!("build-ai-agent-mode", agent = a.name(), mode = mode)).color(hue(ui, Tone::TextMuted)).size(12.0));
    });
}

#[cfg(target_os = "macos")]
pub(crate) fn paste_image(local: &mut LocalRun, ai: &mut AiBuilder, editor: &mut Editor) -> bool {
    use fullapp_platform::clipboard::read_clipboard_image;
    let Some(image) = read_clipboard_image() else { return false };
    match fullapp_platform::clipboard::attachment(image, &project_dir(local, editor).join(".fullapp/attachments")) {
        Ok(path) => ai.attach(format!("[Attached image at {}]", serde_json::json!(path.to_string_lossy())), false),
        Err(error) => {
            ai.chat.lock().unwrap().push(line(Role::Error, t!("build-ai-attach-failed", error = error.to_string())));
        }
    }
    true
}

impl AiBuilder {
    #[cfg(target_os = "macos")]
    pub(crate) fn composer_paste_requested(&mut self, input: &egui::InputState, now: Instant) -> bool {
        if input.events.iter().any(|event| matches!(event, egui::Event::Paste(_))) {
            return true;
        }
        input.modifiers.command && input.key_pressed(egui::Key::V)
            && self.accept_synthetic_paste(now)
    }

    #[cfg(target_os = "macos")]
    pub(crate) fn accept_synthetic_paste(&mut self, now: Instant) -> bool {
        if self.last_synthetic_paste.is_some_and(|last| now.duration_since(last) <= Duration::from_secs_f64(crate::verified::SYNTHETIC_PASTE_INTERVAL)) {
            return false;
        }
        self.last_synthetic_paste = Some(now);
        true
    }

    pub fn attach(&mut self, context: String, new_chat: bool) {
        if new_chat && !*self.running.lock().unwrap() {
            self.chat.lock().unwrap().clear();
            self.expanded_tools.clear();
            self.turns = 0;
            self.prompt.clear();
        }
        if !self.prompt.is_empty() && !self.prompt.ends_with('\n') {
            self.prompt.push('\n');
        }
        self.prompt.push_str(&context);
        self.prompt.push('\n');
        self.open = true;
        self.setup = false;
        self.chat.lock().unwrap().push(line(Role::Info, t!("build-ai-context-added")));
    }
}

pub(crate) fn ready(ai: &AiBuilder) -> bool {
    let s = &ai.status.lock().unwrap()[ai.sel];
    s.path.is_some() && s.signed_in != Some(false)
}

pub(crate) fn dock_header(app: &mut FlowApp, ui: &mut Ui, in_window: bool) {
    let running = *app.ai.running.lock().unwrap();
    ui.horizontal(|ui| {
        let sparkle = crate::editor::left::material_icon(SPARKLE).map(String::from).unwrap_or_default();
        ui.label(RichText::new(sparkle).family(egui::FontFamily::Name("material".into())).size(18.0).color(hue(ui, Tone::AccentHover)));
        ui.label(RichText::new(t!("build-ai-ai-agent")).strong().size(14.0));
        let statuses = app.ai.status.lock().unwrap().clone();
        let cur = AGENTS[app.ai.sel];
        egui::ComboBox::from_id_salt("ai_dock_agent").width(130.0).selected_text(cur.name()).show_ui(ui, |ui| {
            for (i, a) in AGENTS.iter().enumerate() {
                let s = &statuses[i];
                let tag = match (&s.path, s.signed_in) {
                    (None, _) if !s.looked => "",
                    (None, _) => "build-ai-tag-not-installed",
                    (_, Some(false)) => "build-ai-tag-not-signed-in",
                    _ => "",
                };
                let tag = if tag.is_empty() { String::new() } else { fullapp_i18n::tr(&crate::LOCALE, tag) };
                if ui.add_enabled(!running, egui::Button::selectable(app.ai.sel == i, format!("{}{tag}", a.name()))).clicked() {
                    if app.ai.sel != i {
                        app.ai.sel = i;
                        app.ai.turns = 0;
                    }
                    ui.close();
                }
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let icon = |ui: &mut Ui, name: &str, tip: &str| -> bool {
                let ch = crate::editor::left::material_icon(name).map(String::from).unwrap_or_else(|| "?".into());
                ui.add(egui::Button::new(RichText::new(ch).family(egui::FontFamily::Name("material".into())).size(17.0).color(hue(ui, Tone::Text))).frame(false)).on_hover_text(tip).clicked()
            };
            if in_window {
                if ui.add_enabled(!running, egui::Button::new(t!("build-ai-dock-into-editor"))).on_disabled_hover_text(t!("build-ai-finish-turn-to-dock")).clicked() {
                    app.ai.window = false;
                }
            } else {
                if icon(ui, "close", &t!("build-studio-close-ai-agent-panel")) {
                    app.ai.open = false;
                }
                if icon(ui, "open_in_new", &t!("build-ai-open-in-window")) {
                    app.ai.window = true;
                }
                let (name, tip) = if app.ai.left { ("dock_right", t!("build-ai-dock-right")) } else { ("dock_left", t!("build-ai-dock-left")) };
                if icon(ui, name, &tip) {
                    app.ai.left = !app.ai.left;
                }
            }
            if icon(ui, "settings", &t!("build-ai-set-up-your-ai-agent")) {
                app.agent_preferences = Some(fullapp_module::ModuleId::Build);
            }
            if ui.add_enabled(!running, egui::Button::new(RichText::new(crate::editor::left::material_icon(ADD_ICON).map(String::from).unwrap_or_default()).family(egui::FontFamily::Name("material".into())).size(17.0)).frame(false)).on_hover_text(t!("build-ai-new-chat")).clicked() {
                app.ai.chat.lock().unwrap().clear();
                app.ai.expanded_tools.clear();
                app.ai.turns = 0;
                app.ai.setup = false;
            }
        });
    });
    ui.separator();
}

pub(crate) fn dock_body(app: &mut FlowApp, ui: &mut Ui, in_window: bool) {
    let ctx = ui.ctx().clone();
    if !app.ai.checked {
        check_all(&mut app.ai, &ctx);
    }
    dock_header(app, ui, in_window);
    let looked = app.ai.status.lock().unwrap()[app.ai.sel].looked;
    if app.ai.setup || (looked && !ready(&app.ai) && app.ai.chat.lock().unwrap().is_empty()) {
        egui::ScrollArea::vertical().id_salt("ai_setup").auto_shrink([false, false]).show(ui, |ui| {
            agents_panel(&mut app.local, &mut app.ai, &mut app.editor, ui);
            if !app.ai.setup && ready(&app.ai) {
                app.ai.setup = false;
            }
            ui.add_space(8.0);
            if ui.add_enabled(ready(&app.ai), egui::Button::new(t!("build-ai-start-chatting"))).clicked() {
                app.ai.setup = false;
            }
        });
    } else {
        chat_panel(&mut app.local, &mut app.ai, &mut app.editor, ui);
    }
}

pub fn dock(app: &mut FlowApp, ctx: &egui::Context) {
    crate::studio::look::over(ctx, || dock_now(app, ctx));
}

fn dock_now(app: &mut FlowApp, ctx: &egui::Context) {
    if !app.ai.window || !app.ai.open { app.ai.window_geometry.closed(); }
    let key = app.path.as_ref().map(|p| p.display().to_string()).unwrap_or_default();
    if app.ai.for_project != key && !*app.ai.running.lock().unwrap() {
        if !app.ai.for_project.is_empty() {
            app.ai.chat.lock().unwrap().clear();
            app.ai.expanded_tools.clear();
            app.ai.turns = 0;
            app.ai.kept.clear();
        }
        app.ai.for_project = key;
        crate::run::localrun::ensure_folder(&mut app.local, &mut app.editor);
    }
    if !app.ai.open {
        return;
    }
    if !app.ai.window && ctx.content_rect().width() < 1450.0 {
        let mut open = true;
        egui::Window::new(t!("build-ai-ai-agent"))
            .id(egui::Id::new("ai_agent_compact"))
            .open(&mut open)
            .default_pos(egui::pos2(ctx.content_rect().right() - 420.0, 60.0))
            .default_size(egui::vec2(390.0, (ctx.content_rect().height() - 120.0).max(420.0)))
            .min_size(egui::vec2(320.0, 420.0))
            .show(ctx, |ui| dock_body(app, ui, false));
        app.ai.open &= open;
        return;
    }
    if app.ai.window {
        let builder = app.ai.window_geometry.builder(ctx);
        ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("ai_agent_window"), builder, |vctx, class| {
            if class == egui::ViewportClass::Embedded {
                app.ai.window = false;
                app.ai.window_geometry.closed();
            } else {
                vctx.input(|i| app.ai.window_geometry.observe(i.viewport(), vctx.zoom_factor()));
                crate::ai::window::header(vctx);
                egui::CentralPanel::default().frame(egui::Frame::new().fill(hue(vctx, Tone::BgWindow)).inner_margin(egui::Margin::same(12))).show(vctx, |ui| dock_body(app, ui, true));
                if vctx.input(|i| i.viewport().close_requested()) {
                    app.ai.window = false;
                }
            }
        });
        if app.ai.window {
            return;
        }
    }
    let frame = egui::Frame::new().fill(hue(ctx, Tone::BgWindow)).stroke(Stroke::new(1.0, hue(ctx, Tone::Line))).inner_margin(egui::Margin::same(10));
    let panel = if app.ai.left { egui::SidePanel::left("ai_agent_dock") } else { egui::SidePanel::right("ai_agent_dock") };
    panel.default_width(400.0).width_range(320.0..=640.0).frame(frame).show(ctx, |ui| dock_body(app, ui, false));
}
