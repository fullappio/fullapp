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

fn paint_up_arrow(painter: &egui::Painter, c: egui::Pos2, color: Color32) {
    let s = Stroke::new(1.5, color);
    painter.line_segment([egui::pos2(c.x, c.y + 4.5), egui::pos2(c.x, c.y - 4.5)], s);
    painter.line_segment([egui::pos2(c.x - 4.0, c.y - 0.5), egui::pos2(c.x, c.y - 4.5)], s);
    painter.line_segment([egui::pos2(c.x + 4.0, c.y - 0.5), egui::pos2(c.x, c.y - 4.5)], s);
}

fn paint_chevron_up(painter: &egui::Painter, c: egui::Pos2, color: Color32) {
    let s = Stroke::new(1.4, color);
    painter.line_segment([egui::pos2(c.x - 3.5, c.y + 1.8), egui::pos2(c.x, c.y - 1.8)], s);
    painter.line_segment([egui::pos2(c.x, c.y - 1.8), egui::pos2(c.x + 3.5, c.y + 1.8)], s);
}

fn paint_chevron_down(painter: &egui::Painter, c: egui::Pos2, color: Color32) {
    let s = Stroke::new(1.4, color);
    painter.line_segment([egui::pos2(c.x - 3.5, c.y - 1.8), egui::pos2(c.x, c.y + 1.8)], s);
    painter.line_segment([egui::pos2(c.x, c.y + 1.8), egui::pos2(c.x + 3.5, c.y - 1.8)], s);
}

fn small_icon_btn(ui: &mut Ui, id: &str, enabled: bool, tip: &str, paint: impl FnOnce(&egui::Painter, egui::Pos2, Color32)) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(22.0, 22.0), if enabled { egui::Sense::click() } else { egui::Sense::hover() });
    let [hover, text, muted, faint] = fullapp_theme::colors(ui, [Tone::Hover, Tone::Text, Tone::TextMuted, Tone::TextFaint]);
    if enabled && resp.hovered() {
        ui.painter().rect_filled(rect, egui::CornerRadius::same(5), hover);
    }
    let col = if !enabled { faint } else if resp.hovered() { text } else { muted };
    paint(ui.painter(), rect.center(), col);
    let _ = id;
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, tip));
    resp.on_hover_text(tip)
}

pub fn chat_panel(local: &mut LocalRun, ai: &mut AiBuilder, editor: &mut Editor, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let a = AGENTS[ai.sel];
    let dir = project_dir(local, editor);
    let running = *ai.running.lock().unwrap();
    let installed = ai.status.lock().unwrap()[ai.sel].path.is_some();
    let chat = ai.chat.lock().unwrap().clone();
    let [bg, surface, raised, border, text, muted, faint, ok] = fullapp_theme::colors(ui, [
        Tone::BgWindow, Tone::SurfacePanel, Tone::SurfaceRaised, Tone::Line, Tone::Text, Tone::TextMuted, Tone::TextFaint, Tone::Success,
    ]);
    let composer_reserve = 104.0;
    let h = (ui.available_height() - composer_reserve).max(140.0);

    egui::ScrollArea::vertical()
        .id_salt("ai_chat")
        .max_height(h)
        .stick_to_bottom(ai.expanded_tools.is_empty())
        .auto_shrink([false, false])
        .show(ui, |ui| {
            egui::Frame::new().inner_margin(egui::Margin::symmetric(10, 8)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 6.0;
                if chat.is_empty() {
                    ui.add_space(28.0);
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new(t!("build-ai-thread-empty-title")).strong().size(13.0).color(text));
                        ui.add_space(4.0);
                        ui.label(RichText::new(t!("build-ai-thread-empty-body")).size(11.5).color(muted));
                        ui.add_space(12.0);
                        for (key, s) in [
                            ("build-ai-suggest-explain", "Explain how this project is organised"),
                            ("build-ai-suggest-dark-mode", "Add a dark mode switch to the settings page"),
                            ("build-ai-suggest-analyze", "Run flutter analyze and fix the errors"),
                        ] {
                            let label = fullapp_i18n::tr(&crate::LOCALE, key);
                            if ui.add(
                                egui::Button::new(RichText::new(label).size(11.5).color(muted))
                                    .fill(raised)
                                    .stroke(Stroke::new(1.0, border))
                                    .corner_radius(6),
                            ).clicked() {
                                ai.prompt = s.to_string();
                            }
                        }
                    });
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
                                top: if grouped { rules.tile_top_padding } else { 0 },
                                right: 0,
                                bottom: 0,
                            }).show(ui, |ui| tool_group(ui, &chat, &group, &mut ai.expanded_tools, running));
                        }
                        index = end;
                        continue;
                    }
                    match l.role {
                        Role::User => {
                            let msg_text = l.text.clone();
                            egui::Frame::new()
                                .fill(raised)
                                .stroke(Stroke::new(1.0, border))
                                .corner_radius(8)
                                .inner_margin(egui::Margin::symmetric(9, 7))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        let (dot, _) = ui.allocate_exact_size(vec2(14.0, 14.0), egui::Sense::hover());
                                        ui.painter().circle_filled(dot.center(), 6.5, hue(ui, Tone::BuildDashboardUserAvatar));
                                        ui.label(RichText::new(crate::dashboard::user_name()).size(11.0).color(muted));
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            let copy_btn = ui.add(
                                                egui::Button::new(crate::studio::lucide(crate::studio::LUCIDE_COPY, 11.5).color(faint)).frame(false),
                                            ).on_hover_text(t!("build-ai-copy-message"));
                                            if copy_btn.clicked() {
                                                ui.ctx().copy_text(msg_text.clone());
                                            }
                                        });
                                    });
                                    ui.add_space(2.0);
                                    ui.label(RichText::new(&msg_text).size(11.5).strong().color(text));
                                });
                            if editor.project.can_undo() {
                                ui.horizontal(|ui| {
                                    ui.add_space(2.0);
                                    ui.label(RichText::new('\u{e06c}'.to_string()).font(egui::FontId::new(11.0, egui::FontFamily::Name("lucide-light".into()))).color(faint));
                                    ui.label(RichText::new(t!("build-ai-checkpoint-saved")).size(10.5).color(faint));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if ui.add(egui::Button::new(RichText::new(t!("build-ai-checkpoint-restore")).size(10.5).color(faint)).frame(false)).clicked() {
                                            editor.do_undo();
                                        }
                                    });
                                });
                            }
                        }
                        Role::Agent | Role::Delta => {
                            egui::Frame::new().inner_margin(egui::Margin::symmetric(3, 2)).show(ui, |ui| {
                                ui.set_max_width(ui.available_width());
                                ui.label(RichText::new(&l.text).size(11.5).color(text));
                            });
                            let turn_done = !running
                                && chat.get(index + 1).is_none_or(|next| next.role == Role::User);
                            if turn_done && l.role == Role::Agent {
                                egui::Frame::new()
                                    .fill(Color32::TRANSPARENT)
                                    .stroke(Stroke::new(1.0, border))
                                    .corner_radius(7)
                                    .inner_margin(egui::Margin::symmetric(9, 4))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.horizontal(|ui| {
                                            ui.label(RichText::new('\u{e06c}'.to_string()).font(egui::FontId::new(11.5, egui::FontFamily::Name("lucide-light".into()))).color(ok));
                                            ui.label(RichText::new(t!("build-ai-completed")).size(11.0).color(muted));
                                            ui.label(RichText::new(a.name()).size(10.5).color(faint));
                                        });
                                    });
                            }
                        }
                        Role::Info => {
                            ui.label(RichText::new(&l.text).size(11.0).color(faint));
                        }
                        Role::Error => {
                            egui::Frame::new().fill(hue(ui, Tone::BuildAiError)).corner_radius(7).inner_margin(egui::Margin::symmetric(9, 6)).show(ui, |ui| {
                                ui.set_max_width(ui.available_width());
                                ui.label(RichText::new(&l.text).size(11.5).color(hue(ui, Tone::BuildStudioRed)));
                            });
                        }
                        Role::Blocked => {
                            egui::Frame::new().fill(hue(ui, Tone::BuildAiBlocked)).corner_radius(7).inner_margin(egui::Margin::symmetric(9, 6)).show(ui, |ui| {
                                ui.set_max_width(ui.available_width());
                                ui.label(RichText::new(t!("build-ai-needs-permission", what = l.text.as_str())).monospace().size(11.0).color(hue(ui, Tone::BuildStudioYellow)));
                            });
                        }
                        Role::Tool => {}
                    }
                    index += 1;
                }
                if running {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        let secs = ai.started.map(|s| s.elapsed().as_secs()).unwrap_or(0);
                        ui.label(RichText::new(t!("build-ai-working", agent = a.name(), time = format!("{}:{:02}", secs / 60, secs % 60))).size(11.5).color(muted));
                        ui.ctx().request_repaint_after(Duration::from_secs(1));
                    });
                }
                if !running && !ai.kept.is_empty() {
                    let mut lock: Option<String> = None;
                    egui::CollapsingHeader::new(RichText::new(t!("build-ai-kept-files", count = ai.kept.len())).color(muted).size(11.5)).id_salt("ai_kept").show(ui, |ui| {
                        for f in &ai.kept {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(f).monospace().size(11.0));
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
            });
        });

    // Bottom framed composer box (Dreamflow / v13 style)
    let composer_id = ui.make_persistent_id("ai_composer");
    #[cfg(target_os = "macos")]
    {
        let paste = ui.memory(|memory| memory.has_focus(composer_id))
            && ui.input(|input| ai.composer_paste_requested(input, Instant::now()));
        if paste && paste_image(local, ai, editor) {
            ui.input_mut(|input| input.events.retain(|event| !matches!(event, egui::Event::Paste(_))));
        }
    }
    let has_focus = ui.memory(|m| m.has_focus(composer_id));
    let send_now = has_focus
        && ui.input(|i| i.key_pressed(egui::Key::Enter) && (i.modifiers.command || !i.modifiers.shift));
    if send_now && installed && !running && !ai.prompt.trim().is_empty() {
        ui.input_mut(|i| i.events.retain(|e| !matches!(e, egui::Event::Text(t) if t == "\n" || t == "\r")));
    }

    egui::Frame::new().inner_margin(egui::Margin::same(6)).show(ui, |ui| {
        egui::Frame::new()
            .fill(raised)
            .stroke(Stroke::new(1.0, if has_focus { muted } else { border }))
            .corner_radius(8)
            .inner_margin(egui::Margin { left: 8, right: 8, top: 7, bottom: 6 })
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add(
                    egui::TextEdit::multiline(&mut ai.prompt)
                        .id(composer_id)
                        .frame(false)
                        .hint_text(if installed { t!("build-ai-composer-hint") } else { t!("build-ai-set-up-the-agent-first") })
                        .font(egui::FontId::proportional(11.5))
                        .desired_rows(2)
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    // Attach image button
                    let (img_r, img_resp) = ui.allocate_exact_size(vec2(24.0, 22.0), egui::Sense::click());
                    ui.painter().rect(img_r, egui::CornerRadius::same(5), bg, Stroke::new(1.0, border), egui::StrokeKind::Inside);
                    ui.painter().text(
                        img_r.center(),
                        egui::Align2::CENTER_CENTER,
                        '\u{e0f6}'.to_string(),
                        egui::FontId::new(12.5, egui::FontFamily::Name("lucide-light".into())),
                        if img_resp.hovered() { text } else { muted },
                    );
                    if img_resp.on_hover_text(t!("build-ai-attach-image")).clicked() {
                        #[cfg(target_os = "macos")]
                        if !paste_image(local, ai, editor) {
                            editor.toast(t!("build-ai-no-supported-image-on-the"));
                        }
                    }

                    // Provider switcher pill
                    let statuses = ai.status.lock().unwrap().clone();
                    let cur = AGENTS[ai.sel];
                    let prov_resp = ui.add_enabled(
                        !running,
                        egui::Button::new((
                            RichText::new(cur.name()).size(11.0).color(muted),
                            crate::studio::lucide(crate::studio::LUCIDE_CHEVRON_DOWN, 11.0).color(faint),
                        ))
                        .fill(bg)
                        .stroke(Stroke::new(1.0, border))
                        .corner_radius(5)
                        .min_size(vec2(0.0, 22.0)),
                    ).on_hover_text(t!("build-ai-switch-provider"));
                    egui::Popup::menu(&prov_resp).show(|ui| {
                        for (i, ag) in AGENTS.iter().enumerate() {
                            let s = &statuses[i];
                            let tag = match (&s.path, s.signed_in) {
                                (None, _) if !s.looked => "",
                                (None, _) => "build-ai-tag-not-installed",
                                (_, Some(false)) => "build-ai-tag-not-signed-in",
                                _ => "",
                            };
                            let tag = if tag.is_empty() { String::new() } else { fullapp_i18n::tr(&crate::LOCALE, tag) };
                            if ui.add_enabled(!running, egui::Button::selectable(ai.sel == i, format!("{}{tag}", ag.name()))).clicked() {
                                if ai.sel != i {
                                    ai.sel = i;
                                    ai.turns = 0;
                                }
                                ui.close();
                            }
                        }
                    });

                    // Rules pill
                    let rules_btn = ui.add(
                        egui::Button::new((
                            crate::studio::lucide('\u{e05f}', 11.5).color(muted),
                            RichText::new(t!("build-ai-rules")).size(11.0).color(muted),
                        ))
                        .fill(bg)
                        .stroke(Stroke::new(1.0, border))
                        .corner_radius(5)
                        .min_size(vec2(0.0, 22.0)),
                    ).on_hover_text(t!("build-ai-set-up-your-ai-agent"));
                    if rules_btn.clicked() {
                        ai.open_rules = true;
                    }

                    // Right-aligned send / stop button
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let _ = surface;
                        if running {
                            let (sr, stop) = ui.allocate_exact_size(vec2(22.0, 22.0), egui::Sense::click());
                            ui.painter().rect_filled(sr, egui::CornerRadius::same(5), hue(ui, Tone::BuildStudioRed));
                            crate::studio::layout::paint_stop_icon(ui.painter(), sr.center(), hue(ui, Tone::AccentText));
                            if stop.on_hover_text(t!("build-ai-stop")).clicked() {
                                ai.stop();
                            }
                        } else {
                            let can_send = installed && !ai.prompt.trim().is_empty();
                            let (sr, send_resp) = ui.allocate_exact_size(vec2(22.0, 22.0), if can_send { egui::Sense::click() } else { egui::Sense::hover() });
                            ui.painter().rect(
                                sr,
                                egui::CornerRadius::same(5),
                                bg,
                                Stroke::new(1.0, if can_send && send_resp.hovered() { muted } else { border }),
                                egui::StrokeKind::Inside,
                            );
                            paint_up_arrow(ui.painter(), sr.center(), if can_send { text } else { faint });
                            if (can_send && send_resp.on_hover_text(t!("build-ai-send-tip")).clicked()) || (send_now && can_send) {
                                send(local, ai, editor, &ctx);
                                ai.sync_active_thread();
                            }
                        }
                    });
                });
            });
    });
    let _ = mode_label;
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
            self.new_thread();
            self.prompt.clear();
        }
        if !self.prompt.is_empty() && !self.prompt.ends_with('\n') {
            self.prompt.push('\n');
        }
        self.prompt.push_str(&context);
        self.prompt.push('\n');
        self.open = true;
        self.setup = false;
        self.thread_list_open = false;
        self.chat.lock().unwrap().push(line(Role::Info, t!("build-ai-context-added")));
    }
}

pub(crate) fn ready(ai: &AiBuilder) -> bool {
    let s = &ai.status.lock().unwrap()[ai.sel];
    s.path.is_some() && s.signed_in != Some(false)
}

pub(crate) fn dock_header(app: &mut FlowApp, ui: &mut Ui, in_window: bool) {
    let viewport_w = ui.ctx().content_rect().width();
    if in_window {
        let running = *app.ai.running.lock().unwrap();
        ui.horizontal(|ui| {
            ui.label(RichText::new(t!("build-studio-provider")).strong().size(12.5));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add_enabled(!running, egui::Button::new(t!("build-ai-dock-into-editor"))).on_disabled_hover_text(t!("build-ai-finish-turn-to-dock")).clicked() {
                    app.ai.window = false;
                }
            });
        });
        ui.separator();
    } else if crate::studio::layout::panel_header(ui, "provider", &t!("build-studio-provider"), Some(crate::studio::layout::Pane::Provider)) {
        app.layout.set_open(crate::studio::layout::Pane::Provider, &mut app.ai.open, false, viewport_w);
    }
}

fn thread_bar(app: &mut FlowApp, ui: &mut Ui) {
    app.ai.sync_active_thread();
    let running = *app.ai.running.lock().unwrap();
    let total = app.ai.threads.len().max(1);
    let idx = app.ai.active_thread.min(total - 1);
    let title = app.ai.threads.get(idx).map(|th| th.title.as_str()).unwrap_or("");
    let display_title = if title.is_empty() { t!("build-ai-new-thread") } else { title.to_string() };

    let [bg, line, muted, faint] = fullapp_theme::colors(ui, [Tone::SurfacePanel, Tone::Line, Tone::TextMuted, Tone::TextFaint]);
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(w, 28.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, egui::CornerRadius::ZERO, bg);
    ui.painter().hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0, line));

    let inner = rect.shrink2(vec2(8.0, 0.0));
    let mut row = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)));
    row.spacing_mut().item_spacing.x = 2.0;

    if app.ai.thread_list_open {
        row.label(RichText::new(t!("build-ai-your-threads")).size(11.5).color(muted));
        row.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            if small_icon_btn(ui, "th_new_l", !running, &t!("build-ai-new-thread"), |p, c, col| {
                p.text(c, egui::Align2::CENTER_CENTER, crate::dashboard::glyph::PLUS.to_string(), egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), col);
            }).clicked() {
                app.ai.new_thread();
            }
            if small_icon_btn(ui, "th_back", true, &t!("build-ai-back-to-thread"), |p, c, col| {
                p.text(c, egui::Align2::CENTER_CENTER, '\u{e117}'.to_string(), egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), col);
            }).clicked() {
                app.ai.thread_list_open = false;
            }
        });
        return;
    }

    let controls_w = 136.0;
    let title_w = (inner.width() - controls_w).max(40.0);
    row.add_sized([title_w, 24.0], egui::Label::new(RichText::new(display_title).size(11.5).color(muted)).truncate());
    row.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        if small_icon_btn(ui, "th_new", !running, &t!("build-ai-new-thread"), |p, c, col| {
            p.text(c, egui::Align2::CENTER_CENTER, crate::dashboard::glyph::PLUS.to_string(), egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), col);
        }).clicked() {
            app.ai.new_thread();
        }
        if small_icon_btn(ui, "th_list", !running, &t!("build-ai-all-threads"), |p, c, col| {
            p.text(c, egui::Align2::CENTER_CENTER, crate::dashboard::glyph::LIST.to_string(), egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), col);
        }).clicked() {
            app.ai.thread_list_open = true;
        }
        let (sep, _) = ui.allocate_exact_size(vec2(5.0, 14.0), egui::Sense::hover());
        ui.painter().vline(sep.center().x, sep.y_range(), Stroke::new(1.0, line));
        if small_icon_btn(ui, "th_next", !running && idx + 1 < total, &t!("build-ai-next-thread"), paint_chevron_down).clicked() {
            app.ai.select_thread(idx + 1);
        }
        ui.label(RichText::new(t!("build-ai-thread-index", current = idx + 1, total = total)).size(10.5).color(faint));
        if small_icon_btn(ui, "th_prev", !running && idx > 0, &t!("build-ai-prev-thread"), paint_chevron_up).clicked() {
            app.ai.select_thread(idx - 1);
        }
    });
}

fn thread_list_view(app: &mut FlowApp, ui: &mut Ui) {
    let [raised, hover, line, text, muted, faint] = fullapp_theme::colors(ui, [
        Tone::SurfaceRaised, Tone::Hover, Tone::Line, Tone::Text, Tone::TextMuted, Tone::TextFaint,
    ]);
    egui::Frame::new().inner_margin(egui::Margin::symmetric(8, 6)).show(ui, |ui| {
        ui.add_sized(
            [ui.available_width(), 25.0],
            egui::TextEdit::singleline(&mut app.ai.thread_query)
                .hint_text(t!("build-ai-search-threads"))
                .font(egui::FontId::proportional(11.0)),
        );
    });
    let query = app.ai.thread_query.trim().to_lowercase();
    let now = crate::studio::now_secs_pub();
    let active = app.ai.active_thread;
    let mut select_idx: Option<usize> = None;
    let mut delete_idx: Option<usize> = None;
    let mut start_rename: Option<(usize, String)> = None;
    let mut commit_rename: Option<(usize, String)> = None;
    let mut cancel_rename = false;

    let snapshot: Vec<(usize, String, u64)> = app.ai.threads.iter().enumerate()
        .map(|(i, th)| {
            let label = if th.title.is_empty() { t!("build-ai-new-thread") } else { th.title.clone() };
            (i, label, th.updated_secs)
        })
        .filter(|(_, label, _)| query.is_empty() || label.to_lowercase().contains(&query))
        .collect();

    let today: Vec<_> = snapshot.iter().filter(|(_, _, ts)| now.saturating_sub(*ts) < 86_400).rev().collect();
    let older: Vec<_> = snapshot.iter().filter(|(_, _, ts)| now.saturating_sub(*ts) >= 86_400).rev().collect();

    egui::ScrollArea::vertical().id_salt("ai_thread_list").auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        let groups = [
            (t!("build-ai-thread-today"), today),
            (t!("build-ai-thread-older"), older),
        ];
        for (heading, items) in groups {
            if items.is_empty() {
                continue;
            }
            egui::Frame::new().inner_margin(egui::Margin { left: 10, right: 8, top: 6, bottom: 2 }).show(ui, |ui| {
                ui.label(RichText::new(heading).size(10.0).strong().color(faint));
            });
            for &&(i, ref label, ts) in &items {
                let is_renaming = app.ai.renaming_thread.as_ref().is_some_and(|(ri, _)| *ri == i);
                if is_renaming {
                    if let Some((_, draft)) = app.ai.renaming_thread.as_mut() {
                        egui::Frame::new().inner_margin(egui::Margin::symmetric(8, 2)).show(ui, |ui| {
                            let edit = ui.add_sized([ui.available_width(), 24.0], egui::TextEdit::singleline(draft).font(egui::FontId::proportional(11.5)));
                            if ui.input(|inp| inp.key_pressed(egui::Key::Enter)) {
                                commit_rename = Some((i, draft.clone()));
                            } else if ui.input(|inp| inp.key_pressed(egui::Key::Escape)) || edit.lost_focus() {
                                cancel_rename = true;
                            }
                        });
                    }
                    continue;
                }
                let age = if now.saturating_sub(ts) < 60 {
                    t!("build-ai-time-now")
                } else {
                    crate::studio::format_relative_timestamp(now.saturating_sub(ts))
                };
                let row_w = (ui.available_width() - 12.0).max(40.0);
                let (outer, _) = ui.allocate_exact_size(vec2(ui.available_width(), 27.0), egui::Sense::hover());
                let rect = egui::Rect::from_center_size(outer.center(), vec2(row_w, 25.0));
                let del_r = egui::Rect::from_center_size(egui::pos2(rect.right() - 13.0, rect.center().y), vec2(20.0, 20.0));
                let ren_r = egui::Rect::from_center_size(egui::pos2(rect.right() - 35.0, rect.center().y), vec2(20.0, 20.0));
                let resp = ui.interact(rect, ui.id().with(("thr_row", i)), egui::Sense::click());
                let row_hovered = resp.hovered() || ui.rect_contains_pointer(rect);
                if i == active {
                    ui.painter().rect_filled(rect, egui::CornerRadius::same(5), raised);
                } else if row_hovered {
                    ui.painter().rect_filled(rect, egui::CornerRadius::same(5), hover);
                }
                let text_right = if row_hovered { ren_r.left() - 4.0 } else { rect.right() - 8.0 };
                let max_w = (text_right - (rect.left() + 8.0)).max(20.0);
                let combined = format!("{label} · {age}");
                let mut job = egui::text::LayoutJob::simple(combined, egui::FontId::proportional(11.5), if i == active { text } else { muted }, max_w);
                job.wrap.max_rows = 1;
                job.wrap.break_anywhere = true;
                let g = ui.painter().layout_job(job);
                ui.painter().galley(egui::pos2(rect.left() + 8.0, rect.center().y - g.size().y / 2.0), g, text);

                if row_hovered {
                    let ren = ui.interact(ren_r, ui.id().with(("thr_ren", i)), egui::Sense::click());
                    let del = ui.interact(del_r, ui.id().with(("thr_del", i)), egui::Sense::click());
                    ui.painter().text(ren_r.center(), egui::Align2::CENTER_CENTER, crate::studio::LUCIDE_PENCIL.to_string(), egui::FontId::new(11.0, egui::FontFamily::Name("lucide-light".into())), if ren.hovered() { text } else { faint });
                    ui.painter().text(del_r.center(), egui::Align2::CENTER_CENTER, crate::studio::LUCIDE_TRASH.to_string(), egui::FontId::new(11.0, egui::FontFamily::Name("lucide-light".into())), if del.hovered() { hue(ui, Tone::BuildStudioRed) } else { faint });
                    if ren.on_hover_text(t!("build-ai-rename-thread")).clicked() {
                        start_rename = Some((i, label.clone()));
                    } else if del.on_hover_text(t!("build-ai-delete-thread")).clicked() {
                        delete_idx = Some(i);
                    } else if resp.clicked() {
                        select_idx = Some(i);
                    }
                } else if resp.clicked() {
                    select_idx = Some(i);
                }
            }
        }
        let _ = line;
    });

    if let Some((i, new_title)) = commit_rename {
        if let Some(th) = app.ai.threads.get_mut(i) {
            let trimmed = new_title.trim();
            if !trimmed.is_empty() {
                th.title = trimmed.to_string();
            }
        }
        app.ai.renaming_thread = None;
    } else if cancel_rename {
        app.ai.renaming_thread = None;
    }
    if let Some((i, cur)) = start_rename {
        app.ai.renaming_thread = Some((i, cur));
    }
    if let Some(i) = delete_idx {
        app.ai.delete_thread(i);
    } else if let Some(i) = select_idx {
        app.ai.select_thread(i);
    }
}

pub(crate) fn dock_body(app: &mut FlowApp, ui: &mut Ui, in_window: bool) {
    let ctx = ui.ctx().clone();
    if !app.ai.checked && !app.offline {
        check_all(&mut app.ai, &ctx);
    }
    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
    dock_header(app, ui, in_window);
    thread_bar(app, ui);
    if app.ai.thread_list_open {
        thread_list_view(app, ui);
        return;
    }
    let looked = app.ai.status.lock().unwrap()[app.ai.sel].looked;
    if app.ai.setup || (looked && !ready(&app.ai) && app.ai.chat.lock().unwrap().is_empty()) {
        egui::ScrollArea::vertical().id_salt("ai_setup").auto_shrink([false, false]).show(ui, |ui| {
            egui::Frame::new().inner_margin(egui::Margin::same(10)).show(ui, |ui| {
                agents_panel(&mut app.local, &mut app.ai, &mut app.editor, ui);
                if !app.ai.setup && ready(&app.ai) {
                    app.ai.setup = false;
                }
                ui.add_space(8.0);
                if ui.add_enabled(ready(&app.ai), egui::Button::new(t!("build-ai-start-chatting"))).clicked() {
                    app.ai.setup = false;
                }
            });
        });
    } else {
        chat_panel(&mut app.local, &mut app.ai, &mut app.editor, ui);
    }
    if std::mem::take(&mut app.ai.open_rules) {
        app.agent_preferences = Some(fullapp_module::ModuleId::Build);
    }
}

pub fn dock(app: &mut FlowApp, ctx: &egui::Context) {
    crate::studio::look::over(ctx, || dock_now(app, ctx));
}

fn dock_now(app: &mut FlowApp, ctx: &egui::Context) {
    let viewport_w = ctx.content_rect().width();
    let shown = app.layout.is_open(crate::studio::layout::Pane::Provider, app.ai.open, viewport_w);
    if !app.ai.window || !shown { app.ai.window_geometry.closed(); }
    let key = app.path.as_ref().map(|p| p.display().to_string()).unwrap_or_default();
    if app.ai.for_project != key && !*app.ai.running.lock().unwrap() {
        if !app.ai.for_project.is_empty() {
            app.ai.reset_threads();
        }
        app.ai.for_project = key;
        crate::run::localrun::ensure_folder(&mut app.local, &mut app.editor);
    }
    if app.ai.window && app.ai.open {
        let builder = app.ai.window_geometry.builder(ctx);
        ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("ai_agent_window"), builder, |vctx, class| {
            if class == egui::ViewportClass::Embedded {
                app.ai.window = false;
                app.ai.window_geometry.closed();
            } else {
                vctx.input(|i| app.ai.window_geometry.observe(i.viewport(), vctx.zoom_factor()));
                crate::ai::window::header(vctx);
                egui::CentralPanel::default().frame(egui::Frame::new().fill(hue(vctx, Tone::SurfacePanel)).inner_margin(egui::Margin::ZERO)).show(vctx, |ui| dock_body(app, ui, true));
                if vctx.input(|i| i.viewport().close_requested()) {
                    app.ai.window = false;
                }
            }
        });
        if app.ai.window {
            return;
        }
    }
    if !shown {
        let out = crate::studio::layout::retracted_strip_panel(
            ctx,
            "provider_strip",
            false,
            crate::studio::layout::Pane::Provider,
            &t!("build-studio-provider"),
            None,
        );
        if out.opened {
            app.layout.set_open(crate::studio::layout::Pane::Provider, &mut app.ai.open, true, viewport_w);
        }
        return;
    }
    let frame = egui::Frame::new().fill(hue(ctx, Tone::SurfacePanel)).inner_margin(egui::Margin::ZERO);
    let resp = egui::SidePanel::left("ai_agent_dock")
        .default_width(app.layout.provider_width)
        .width_range(crate::studio::layout::PROVIDER_MIN..=crate::studio::layout::PROVIDER_MAX)
        .show_separator_line(false)
        .frame(frame)
        .show(ctx, |ui| {
            let full = ui.max_rect();
            dock_body(app, ui, false);
            ui.painter().vline(full.right() - 0.5, full.y_range(), Stroke::new(1.0, hue(ui, Tone::Line)));
        });
    app.layout.provider_width = resp.response.rect.width().clamp(crate::studio::layout::PROVIDER_MIN, crate::studio::layout::PROVIDER_MAX);
}
