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

pub fn agents_panel(local: &mut LocalRun, ai: &mut AiBuilder, editor: &mut Editor, ui: &mut Ui) {
    crate::ai::providers_ui::panel(local, ai, editor, ui, true);
}

pub fn home_agents_panel(local: &mut LocalRun, ai: &mut AiBuilder, editor: &mut Editor, ui: &mut Ui) {
    crate::ai::providers_ui::panel(local, ai, editor, ui, false);
}

pub(crate) fn is_shell(line: &Line) -> bool {
    line.role == Role::Tool && line.tool.as_ref().map(|t| t.shell).unwrap_or_else(||
        ["run ", "Bash ", "run_command ", "shell_command ", "run_shell_command "].iter().any(|p| line.text.starts_with(p)))
}

fn short_tail_path(raw: &str) -> String {
    let trimmed = raw.trim().trim_matches('"').trim_matches('\'');
    let parts: Vec<&str> = trimmed.split(['/', '\\']).filter(|p| !p.is_empty()).collect();
    if parts.len() <= 2 {
        trimmed.to_string()
    } else {
        parts[parts.len() - 2..].join("/")
    }
}

pub(crate) fn tool_title(line: &Line) -> String {
    let Some(tool) = &line.tool else { return line.text.clone() };
    if tool.shell {
        let arg = line.text.strip_prefix(&tool.name).unwrap_or("").trim();
        return if arg.is_empty() {
            t!("build-ai-shell-command")
        } else {
            format!("{} · {}", t!("build-ai-shell-command"), short(arg, 72))
        };
    }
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
    if tool.name.is_empty() {
        return t!("build-ai-tool-result");
    }
    let arg = line.text.strip_prefix(&tool.name).unwrap_or("").trim();
    match tool.name.as_str() {
        "read_file" | "view_file" | "view_file_outline" | "view_code_item" | "Read" | "Read file" => {
            if arg.is_empty() { t!("build-ai-read-file") } else { format!("{} · {}", t!("build-ai-read-file"), short_tail_path(arg)) }
        }
        "edit_file" | "replace_file_content" | "multi_replace_file_content" | "Edit" | "Edit file" => {
            if arg.is_empty() { t!("build-ai-edit-file") } else { format!("{} · {}", t!("build-ai-edit-file"), short_tail_path(arg)) }
        }
        "write_file" | "write_to_file" | "Write" => {
            if arg.is_empty() { t!("build-ai-write-file") } else { format!("{} · {}", t!("build-ai-write-file"), short_tail_path(arg)) }
        }
        "grep_search" | "find_by_name" | "Grep" | "Glob" | "search_web" | "WebSearch" => {
            if arg.is_empty() { t!("build-ai-search-files") } else { format!("{} · {}", t!("build-ai-search-files"), short(arg, 64)) }
        }
        "list_dir" | "LS" => {
            if arg.is_empty() { t!("build-ai-list-dir") } else { format!("{} · {}", t!("build-ai-list-dir"), short_tail_path(arg)) }
        }
        _ => {
            if arg.is_empty() { words(&tool.name) } else { format!("{} · {}", words(&tool.name), short(arg, 72)) }
        }
    }
}

fn tool_icon_name(line: &Line, active: bool) -> &'static str {
    if active {
        return "hourglass_top";
    }
    if is_shell(line) {
        return "terminal";
    }
    match line.tool.as_ref().map(|t| t.name.as_str()).unwrap_or("") {
        "read_file" | "view_file" | "view_file_outline" | "view_code_item" | "Read" | "Read file" => "description",
        "edit_file" | "write_file" | "replace_file_content" | "multi_replace_file_content" | "write_to_file" | "Edit" | "Write" | "Edit file" => "edit",
        "grep_search" | "find_by_name" | "Grep" | "Glob" | "search_web" | "WebSearch" | "Search" => "search",
        "list_dir" | "LS" => "folder_open",
        _ => "build",
    }
}

/// T3 Code-style WorkLog row: lightweight, scannable inline row when collapsed;
/// clicking expands an indented detail panel with a subtle left guide line.
pub(crate) fn tool_group(ui: &mut Ui, chat: &[Line], group: &crate::ai::tool_groups::Group, expanded: &mut std::collections::HashSet<usize>, running: bool) {
    let start = group.indices[0];
    let calls: Vec<_> = group.indices.iter().map(|i| &chat[*i]).collect();
    let active = running && calls.iter().any(|l| l.tool.as_ref().is_some_and(|t| t.state == ToolState::Running));
    let failed = calls.iter().any(|l| l.tool.as_ref().is_some_and(|t| t.state == ToolState::Failed));
    let title = crate::ai::tool_groups::summary(group, chat).unwrap_or_else(|| tool_title(&chat[start]));
    let mut open = expanded.contains(&start);
    let [hover_bg, line_col, text_col, muted_col, faint_col, red_col, accent_col] = fullapp_theme::colors(
        ui,
        [
            Tone::Hover,
            Tone::Line,
            Tone::Text,
            Tone::TextMuted,
            Tone::TextFaint,
            Tone::BuildStudioRed,
            Tone::Accent,
        ],
    );

    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), egui::Sense::hover());
    let response = ui.interact(rect, ui.id().with(("tool_group", start)), egui::Sense::click());
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if open || response.hovered() || failed {
        let fill = if failed {
            red_col.gamma_multiply(0.10)
        } else if open {
            hover_bg.gamma_multiply(0.70)
        } else {
            hover_bg.gamma_multiply(0.50)
        };
        ui.painter().rect_filled(rect, 5, fill);
        if failed {
            ui.painter().rect_stroke(rect, 5, Stroke::new(1.0, red_col.gamma_multiply(0.4)), egui::StrokeKind::Inside);
        }
    }
    let icon = tool_icon_name(&chat[start], active);
    let glyph = crate::editor::left::material_icon(icon)
        .or_else(|| crate::editor::left::material_icon("build"))
        .unwrap_or('•');
    let icon_col = if failed { red_col } else if active { accent_col } else { faint_col };
    ui.painter().text(
        egui::pos2(rect.left() + 10.0, rect.center().y),
        egui::Align2::CENTER_CENTER,
        glyph,
        egui::FontId::new(12.5, egui::FontFamily::Name("material".into())),
        icon_col,
    );
    let fg = if failed { red_col } else if response.hovered() || open { text_col } else { muted_col };
    let mut job = egui::text::LayoutJob::simple(title.clone(), egui::FontId::proportional(11.5), fg, (rect.width() - 42.0).max(1.0));
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    job.wrap.overflow_character = Some('…');
    let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
    ui.painter().galley(egui::pos2(rect.left() + 24.0, rect.center().y - galley.size().y / 2.0), galley, fg);
    ui.painter().text(
        egui::pos2(rect.right() - 10.0, rect.center().y),
        egui::Align2::CENTER_CENTER,
        if open { "⌄" } else { "›" },
        egui::FontId::proportional(13.5),
        faint_col,
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &title));
    if response.on_hover_text(&title).clicked() {
        open = !open;
        if open { expanded.insert(start); } else { expanded.remove(&start); }
    }
    if open {
        let details = egui::Frame::new()
            .inner_margin(egui::Margin { left: 16, right: 6, top: 4, bottom: 6 })
            .show(ui, |ui| {
                egui::ScrollArea::vertical().id_salt(("tool_group_details", start)).max_height(320.0).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 5.0;
                    for (index, call) in calls.iter().enumerate() {
                        if index > 0 {
                            let (sep, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), egui::Sense::hover());
                            ui.painter().hline(sep.x_range(), sep.center().y, Stroke::new(1.0, line_col));
                        }
                        ui.add(egui::Label::new(RichText::new(tool_title(call)).size(11.5).strong().color(text_col)).wrap().selectable(true));
                        if let Some(tool) = &call.tool {
                            if tool.state == ToolState::Failed {
                                ui.label(RichText::new(t!("build-ai-failed")).size(11.5).color(red_col));
                            }
                            for text in [&tool.input, &tool.output] {
                                if !text.is_empty() && text != "null" {
                                    ui.add(egui::Label::new(RichText::new(text).monospace().size(11.0).color(muted_col)).wrap().selectable(true));
                                }
                            }
                        } else {
                            ui.add(egui::Label::new(RichText::new(&call.text).monospace().size(11.0).color(muted_col)).wrap().selectable(true));
                        }
                    }
                });
            });
        // Subtle T3 Code vertical work-log guide line along the expanded details
        let guide_x = rect.left() + 11.0;
        ui.painter().vline(
            guide_x,
            details.response.rect.y_range(),
            Stroke::new(1.5, if failed { red_col.gamma_multiply(0.45) } else { line_col }),
        );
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum StudioTarget {
    Build,
    Design,
    Screens,
}

enum ComposerAction {
    None,
    Send(String),
    Queue(String),
    Steer(String),
    Stop,
}

pub fn chat_panel(local: &mut LocalRun, ai: &mut AiBuilder, editor: &mut Editor, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    match chat_panel_with_context(local, ai, editor, ui, StudioTarget::Build, None, false) {
        ComposerAction::None => {}
        ComposerAction::Stop => ai.stop(),
        ComposerAction::Queue(prompt) => {
            ai.queued_prompts.push(prompt);
            ai.prompt.clear();
        }
        ComposerAction::Steer(prompt) => {
            ai.pending_steer = Some(prompt);
            ai.prompt.clear();
            ai.stop();
        }
        ComposerAction::Send(_) => {
            send(local, ai, editor, &ctx);
            ai.sync_active_thread();
        }
    }
}

fn chat_panel_with_context(
    local: &mut LocalRun,
    ai: &mut AiBuilder,
    editor: &mut Editor,
    ui: &mut Ui,
    target: StudioTarget,
    context_label: Option<&str>,
    external_running: bool,
) -> ComposerAction {
    let ctx = ui.ctx().clone();
    let a = AGENTS[ai.sel];
    let active_provider = fullapp_agent::provider::ProviderId::from_index(ai.sel);
    let dir = project_dir(local, editor);
    let build_running = *ai.running.lock().unwrap();
    let running = build_running || external_running;
    let status_snap = ai.status.lock().unwrap()[ai.sel].clone();
    let any_enabled = !ai.config.enabled_providers().is_empty();
    let is_ready = any_enabled && ready(ai);
    let installed = any_enabled && (status_snap.path.is_some() || !status_snap.looked || is_ready);
    let can_send_env = target != StudioTarget::Build || installed;
    let chat = ai.chat.lock().unwrap().clone();
    let [bg, surface, raised, border, text, muted, faint, ok] = fullapp_theme::colors(ui, [
        Tone::BgWindow, Tone::SurfacePanel, Tone::SurfaceRaised, Tone::Line, Tone::Text, Tone::TextMuted, Tone::TextFaint, Tone::Success,
    ]);
    let has_badge = context_label.is_some_and(|s| !s.trim().is_empty());
    let has_queue = !ai.queued_prompts.is_empty() || ai.pending_steer.is_some();
    let needs_provider_setup = target == StudioTarget::Build && (!any_enabled || (status_snap.looked && !is_ready));
    let composer_reserve = 116.0
        + if has_badge { 26.0 } else { 0.0 }
        + if has_queue { 28.0 } else { 0.0 }
        + if needs_provider_setup { 40.0 } else { 0.0 };
    let h = (ui.available_height() - composer_reserve).max(120.0);
    let mut action = ComposerAction::None;
    let tool_visibility = ai.config.chat.tool_calls;

    let content_max_w = 760.0_f32;
    egui::ScrollArea::vertical()
        .id_salt("ai_chat")
        .max_height(h)
        .stick_to_bottom(ai.expanded_tools.is_empty())
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let full_w = ui.available_width();
            let pad = ((full_w - content_max_w) * 0.5).max(12.0);
            let col_w = (full_w - pad * 2.0).max(180.0);
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.add_space(pad);
                ui.vertical(|ui| {
                    ui.set_width(col_w);
                    ui.set_max_width(col_w);
                    ui.spacing_mut().item_spacing.y = 8.0;
                if chat.is_empty() {
                    ui.add_space(28.0);
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new(t!("build-ai-thread-empty-title")).strong().size(12.5).color(text));
                        ui.add_space(4.0);
                        ui.label(RichText::new(t!("build-ai-thread-empty-body")).size(12.0).color(muted));
                        ui.add_space(12.0);
                        for (key, s) in [
                            ("build-ai-suggest-explain", "Explain how this project is organised"),
                            ("build-ai-suggest-dark-mode", "Add a dark mode switch to the settings page"),
                            ("build-ai-suggest-analyze", "Run flutter analyze and fix the errors"),
                        ] {
                            let label = fullapp_i18n::tr(&crate::LOCALE, key);
                            if ui.add(
                                egui::Button::new(RichText::new(label).size(12.0).color(muted))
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
                        let visible_groups: Vec<_> = crate::ai::tool_groups::group_burst(&chat, index, end)
                            .into_iter()
                            .filter(|group| match tool_visibility {
                                fullapp_agent::provider::ToolCallsDisplay::ShowAll => true,
                                fullapp_agent::provider::ToolCallsDisplay::HideSuccessful => group
                                    .indices
                                    .iter()
                                    .any(|&idx| chat[idx].tool.as_ref().is_some_and(|t| t.state != ToolState::Complete)),
                                fullapp_agent::provider::ToolCallsDisplay::Zen => group
                                    .indices
                                    .iter()
                                    .any(|&idx| chat[idx].tool.as_ref().is_some_and(|t| t.state == ToolState::Failed)),
                            })
                            .collect();
                        if !visible_groups.is_empty() {
                            // T3 Code WorkLog cap: show at most the last 6 work-log rows by default,
                            // collapsing earlier steps behind a single clean toggle.
                            const MAX_VISIBLE_WORK_LOG_ENTRIES: usize = 6;
                            let burst_expand_id = ui.id().with(("worklog_burst_expanded", index));
                            let burst_expanded = ui.ctx().data(|d| d.get_temp::<bool>(burst_expand_id)).unwrap_or(false);
                            let hidden_count = visible_groups.len().saturating_sub(MAX_VISIBLE_WORK_LOG_ENTRIES);
                            let any_early_expanded = hidden_count > 0
                                && visible_groups[..hidden_count]
                                    .iter()
                                    .any(|g| ai.expanded_tools.contains(&g.indices[0]));
                            let show_all = burst_expanded || any_early_expanded;
                            let start_slice = if show_all { 0 } else { hidden_count };
                            let worklog_frame = egui::Frame::new()
                                .inner_margin(egui::Margin { left: 8, right: 0, top: 2, bottom: 2 })
                                .show(ui, |ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    if hidden_count > 0 {
                                        let toggle_lbl = if show_all {
                                            t!("build-ai-hide-earlier-steps")
                                        } else {
                                            t!("build-ai-show-earlier-steps", count = hidden_count)
                                        };
                                        let btn = ui.add(
                                            egui::Button::new(RichText::new(toggle_lbl).size(11.0).color(faint)).frame(false),
                                        );
                                        if btn.hovered() {
                                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                        }
                                        if btn.clicked() {
                                            ui.ctx().data_mut(|d| d.insert_temp(burst_expand_id, !show_all));
                                        }
                                    }
                                    for group in &visible_groups[start_slice..] {
                                        tool_group(ui, &chat, group, &mut ai.expanded_tools, running);
                                    }
                                });
                            // Subtle T3 Code left hairline grouping the WorkLog burst
                            ui.painter().vline(
                                worklog_frame.response.rect.left() + 1.0,
                                worklog_frame.response.rect.y_range().shrink(2.0),
                                Stroke::new(1.5, border),
                            );
                        }
                        index = end;
                        continue;
                    }
                    match l.role {
                        Role::User => {
                            if index > 0 {
                                ui.add_space(6.0);
                            }
                            let msg_text = l.text.clone();
                            let bubble_max = (ui.available_width() * 0.84).clamp(160.0, 560.0);
                            let line_count = msg_text.lines().count();
                            let can_collapse = line_count > 8 || msg_text.chars().count() > 480;
                            let expand_id = ui.id().with(("user_msg_expanded", index));
                            let mut expanded = !can_collapse || ui.ctx().data(|d| d.get_temp::<bool>(expand_id)).unwrap_or(false);
                            let shown_text = if expanded {
                                msg_text.clone()
                            } else {
                                let preview: String = msg_text.lines().take(6).collect::<Vec<_>>().join("\n");
                                let mut trimmed: String = preview.chars().take(360).collect();
                                trimmed.push('…');
                                trimmed
                            };
                            let copy_id = ui.id().with(("user_msg_copied", index));
                            let copied = ui.input(|inp| inp.time) < ui.ctx().data(|d| d.get_temp::<f64>(copy_id)).unwrap_or(0.0);

                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                                let bubble = egui::Frame::new()
                                    .fill(raised)
                                    .stroke(Stroke::new(1.0, border))
                                    .corner_radius(egui::CornerRadius::same(14))
                                    .inner_margin(egui::Margin::symmetric(13, 9))
                                    .show(ui, |ui| {
                                        ui.set_max_width(bubble_max);
                                        ui.add(egui::Label::new(RichText::new(&shown_text).size(13.0).color(text)).wrap().selectable(true));
                                        if can_collapse {
                                            ui.add_space(4.0);
                                            let toggle_lbl = if expanded { t!("build-ai-show-less") } else { t!("build-ai-show-full-message") };
                                            if ui
                                                .add(egui::Button::new(RichText::new(toggle_lbl).size(11.0).color(muted)).frame(false))
                                                .clicked()
                                            {
                                                expanded = !expanded;
                                                ui.ctx().data_mut(|d| d.insert_temp(expand_id, expanded));
                                            }
                                        }
                                    });
                                let _ = bubble;
                            });
                            // Subtle T3 Code user message action row (Copy + Checkpoint restore)
                            ui.horizontal(|ui| {
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.spacing_mut().item_spacing.x = 8.0;
                                    let copy_lbl = if copied { t!("build-ai-copied") } else { t!("build-ai-copy") };
                                    let copy_btn = ui
                                        .add(
                                            egui::Button::new(
                                                RichText::new(copy_lbl)
                                                    .size(10.5)
                                                    .color(if copied { ok } else { faint }),
                                            )
                                            .frame(false),
                                        )
                                        .on_hover_text(t!("build-ai-copy-message"));
                                    if copy_btn.hovered() {
                                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                    }
                                    if copy_btn.clicked() {
                                        ui.ctx().copy_text(msg_text.clone());
                                        let until = ui.input(|inp| inp.time) + 1.8;
                                        ui.ctx().data_mut(|d| d.insert_temp(copy_id, until));
                                    }
                                    if editor.project.can_undo() {
                                        if ui
                                            .add(egui::Button::new(RichText::new(t!("build-ai-checkpoint-restore")).size(10.5).color(faint)).frame(false))
                                            .clicked()
                                        {
                                            editor.do_undo();
                                        }
                                        ui.label(RichText::new(t!("build-ai-checkpoint-saved")).size(10.5).color(faint));
                                    }
                                });
                            });
                        }
                        Role::Agent | Role::Delta => {
                            egui::Frame::new().inner_margin(egui::Margin::symmetric(2, 2)).show(ui, |ui| {
                                ui.set_max_width(ui.available_width());
                                crate::ai::builder::markdown::render(ui, &l.text, ("ai_md", index));
                            });
                            let turn_done = !running
                                && chat[index + 1..]
                                    .iter()
                                    .take_while(|next| next.role != Role::User)
                                    .all(|next| next.role == Role::Info);
                            if turn_done && l.role == Role::Agent {
                                let copy_id = ui.id().with(("agent_msg_copied", index));
                                let copied = ui.input(|inp| inp.time) < ui.ctx().data(|d| d.get_temp::<f64>(copy_id)).unwrap_or(0.0);
                                let prov_name = ai.config.provider(active_provider).resolved_short_name(active_provider);
                                let model_slug = ai.config.model_for(active_provider);
                                ui.add_space(4.0);
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    let (lr, _) = ui.allocate_exact_size(vec2(13.0, 13.0), egui::Sense::hover());
                                    crate::ai::providers_ui::logo(ui, active_provider, lr);
                                    let meta = if model_slug.is_empty() {
                                        format!("{} · {}", prov_name, t!("build-ai-completed"))
                                    } else {
                                        format!("{} · {}", model_slug, t!("build-ai-completed"))
                                    };
                                    ui.label(RichText::new(meta).size(11.0).color(faint));
                                    let copy_lbl = if copied { t!("build-ai-copied") } else { t!("build-ai-copy") };
                                    let copy_btn = ui
                                        .add(
                                            egui::Button::new(
                                                RichText::new(copy_lbl)
                                                    .size(11.0)
                                                    .color(if copied { ok } else { muted }),
                                            )
                                            .frame(false),
                                        )
                                        .on_hover_text(t!("build-ai-copy-message"));
                                    if copy_btn.hovered() {
                                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                    }
                                    if copy_btn.clicked() {
                                        ui.ctx().copy_text(l.text.clone());
                                        let until = ui.input(|inp| inp.time) + 1.8;
                                        ui.ctx().data_mut(|d| d.insert_temp(copy_id, until));
                                    }
                                });
                            }
                        }
                        Role::Info => {
                            let is_noise = l.text == "Session started"
                                || l.text.starts_with("Session started · ")
                                || l.text.starts_with("Wrote ") && l.text.ends_with(" for the agent")
                                || l.text.starts_with("Registering the MCP server ")
                                || l.text.starts_with("Exported the project (")
                                || l.text.starts_with("Updated ") && l.text.ends_with(" from the builder")
                                || ((l.text == "Done" || l.text.starts_with("Done · "))
                                    && index > 0
                                    && chat[index - 1].role == Role::Agent);
                            if !is_noise {
                                ui.add(egui::Label::new(RichText::new(&l.text).size(11.5).color(faint)).wrap().selectable(true));
                            }
                        }
                        Role::Error => {
                            let err_col = hue(ui, Tone::BuildStudioRed);
                            egui::Frame::new()
                                .fill(hue(ui, Tone::BuildAiError))
                                .stroke(Stroke::new(1.0, err_col.gamma_multiply(0.35)))
                                .corner_radius(8)
                                .inner_margin(egui::Margin::symmetric(11, 8))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.add(egui::Label::new(RichText::new(&l.text).size(12.0).color(err_col)).wrap().selectable(true));
                                });
                        }
                        Role::Blocked => {
                            let warn_col = hue(ui, Tone::BuildStudioYellow);
                            egui::Frame::new()
                                .fill(hue(ui, Tone::BuildAiBlocked))
                                .stroke(Stroke::new(1.0, warn_col.gamma_multiply(0.35)))
                                .corner_radius(8)
                                .inner_margin(egui::Margin::symmetric(11, 8))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.add(egui::Label::new(RichText::new(t!("build-ai-needs-permission", what = l.text.as_str())).monospace().size(11.5).color(warn_col)).wrap().selectable(true));
                                });
                        }
                        Role::Tool => {}
                    }
                    index += 1;
                }
                if running {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        if build_running {
                            let secs = ai.started.map(|s| s.elapsed().as_secs()).unwrap_or(0);
                            ui.label(RichText::new(t!("build-ai-working", agent = a.name(), time = format!("{}:{:02}", secs / 60, secs % 60))).size(11.5).color(muted));
                            ui.ctx().request_repaint_after(Duration::from_secs(1));
                        } else {
                            ui.label(RichText::new(t!("build-ai-provider-working", agent = active_provider.short_label())).size(11.5).color(muted));
                            ui.ctx().request_repaint_after(Duration::from_millis(200));
                        }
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
            ui.add_space(10.0);
        });

    // Bottom framed composer box (Dreamflow / v13 style)
    let composer_id = ui.make_persistent_id("ai_composer");
    if std::mem::take(&mut ai.focus_composer) {
        ui.memory_mut(|m| m.request_focus(composer_id));
    }
    #[cfg(target_os = "macos")]
    {
        let paste = ui.memory(|memory| memory.has_focus(composer_id))
            && ui.input(|input| ai.composer_paste_requested(input, Instant::now()));
        if paste && paste_image(local, ai, editor) {
            ui.input_mut(|input| input.events.retain(|event| !matches!(event, egui::Event::Paste(_))));
        }
    }
    let has_focus = ui.memory(|m| m.has_focus(composer_id));
    let send_shortcut = ai.config.chat.send_shortcut;
    let (enter_plain, enter_cmd) = ui.input(|i| {
        let enter = i.key_pressed(egui::Key::Enter);
        (enter && !i.modifiers.shift && !i.modifiers.command, enter && i.modifiers.command)
    });
    let send_now = has_focus
        && match send_shortcut {
            fullapp_agent::provider::SendShortcut::Enter => enter_plain || enter_cmd,
            fullapp_agent::provider::SendShortcut::CmdEnter => enter_cmd,
        };
    let flip_followup = has_focus && enter_cmd && send_shortcut == fullapp_agent::provider::SendShortcut::Enter;
    if send_now && can_send_env && !ai.prompt.trim().is_empty() {
        ui.input_mut(|i| i.events.retain(|e| !matches!(e, egui::Event::Text(t) if t == "\n" || t == "\r")));
    }

    let hint_text = match target {
        StudioTarget::Design => t!("build-ai-design-composer-hint"),
        StudioTarget::Screens => t!("build-ai-screens-composer-hint"),
        StudioTarget::Build => {
            if installed {
                t!("build-ai-composer-hint")
            } else {
                t!("build-ai-set-up-the-agent-first")
            }
        }
    };

    let composer_full_w = ui.available_width();
    let composer_pad = ((composer_full_w - content_max_w) * 0.5).max(8.0);
    let composer_col_w = (composer_full_w - composer_pad * 2.0).max(180.0);
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.add_space(composer_pad);
        ui.vertical(|ui| {
            ui.set_width(composer_col_w);
            ui.set_max_width(composer_col_w);
        if let Some(label) = context_label.filter(|s| !s.trim().is_empty()) {
            let accent = hue(ui, Tone::Accent);
            egui::Frame::new()
                .fill(raised)
                .stroke(Stroke::new(1.0, border))
                .corner_radius(6)
                .inner_margin(egui::Margin::symmetric(8, 3))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let (dot, _) = ui.allocate_exact_size(vec2(6.0, 6.0), egui::Sense::hover());
                        ui.painter().circle_filled(dot.center(), 3.0, accent);
                        ui.add(egui::Label::new(RichText::new(label).size(11.0).color(muted)).truncate());
                    });
                });
            ui.add_space(4.0);
        }
        if !ai.queued_prompts.is_empty() || ai.pending_steer.is_some() {
            let accent = hue(ui, Tone::Accent);
            egui::Frame::new()
                .fill(accent.gamma_multiply(0.10))
                .stroke(Stroke::new(1.0, accent.gamma_multiply(0.45)))
                .corner_radius(6)
                .inner_margin(egui::Margin::symmetric(8, 3))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        if let Some(steer) = &ai.pending_steer {
                            ui.add(egui::Label::new(RichText::new(format!("{} {}", t!("build-ai-steering-status"), short(steer, 36))).size(10.5).color(text)).truncate());
                        } else if let Some(first) = ai.queued_prompts.first() {
                            ui.add(egui::Label::new(RichText::new(t!("build-ai-queued-banner", count = ai.queued_prompts.len(), text = short(first, 32))).size(10.5).color(text)).truncate());
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.add(egui::Button::new(RichText::new("×").size(11.0).color(muted)).frame(false)).clicked() {
                                    ai.queued_prompts.remove(0);
                                }
                            });
                        }
                    });
                });
            ui.add_space(4.0);
        }
        if needs_provider_setup {
            let warn = hue(ui, Tone::BuildStudioYellow);
            let prov_name = ai.config.provider(active_provider).resolved_short_name(active_provider);
            let msg = if !any_enabled {
                t!("build-ai-no-providers-yet")
            } else if status_snap.path.is_some() && status_snap.signed_in == Some(false) {
                t!("build-ai-provider-sign-in-needed", provider = prov_name.as_str())
            } else {
                t!("build-ai-provider-needs-setup", provider = prov_name.as_str())
            };
            let btn_lbl = t!("build-ai-open-provider-settings");
            egui::Frame::new()
                .fill(warn.gamma_multiply(0.10))
                .stroke(Stroke::new(1.0, warn.gamma_multiply(0.45)))
                .corner_radius(6)
                .inner_margin(egui::Margin::symmetric(8, 4))
                .show(ui, |ui| {
                    let row_w = ui.available_width().max(120.0);
                    let (row_r, _) = ui.allocate_exact_size(vec2(row_w, 22.0), egui::Sense::hover());
                    let btn_font = egui::FontId::proportional(10.5);
                    let btn_tw = ui.painter().layout_no_wrap(btn_lbl.clone(), btn_font.clone(), text).size().x;
                    let btn_w = (btn_tw + 14.0).min((row_w * 0.55).max(80.0));
                    let btn_r = egui::Rect::from_min_size(
                        egui::pos2(row_r.right() - btn_w, row_r.center().y - 10.0),
                        vec2(btn_w, 20.0),
                    );
                    let btn_resp = ui.interact(btn_r, ui.id().with("ai_open_provider_settings_btn"), egui::Sense::click());
                    if btn_resp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    ui.painter().rect(
                        btn_r,
                        5,
                        if btn_resp.hovered() { bg } else { raised },
                        Stroke::new(1.0, border),
                        egui::StrokeKind::Inside,
                    );
                    let btn_clip = ui.clip_rect().intersect(btn_r.shrink2(vec2(4.0, 0.0)));
                    if btn_clip.is_positive() {
                        let g = ui.painter().layout_no_wrap(btn_lbl, btn_font, text);
                        let pos = egui::pos2(
                            (btn_r.center().x - g.size().x / 2.0).max(btn_r.left() + 4.0),
                            btn_r.center().y - g.size().y / 2.0,
                        );
                        ui.painter().with_clip_rect(btn_clip).galley(pos, g, text);
                    }
                    if btn_resp.clicked() {
                        ai.inspect_provider = ai.sel;
                        ai.settings_tab = 0;
                        ai.open_rules = true;
                    }
                    let text_right = (btn_r.left() - 6.0).max(row_r.left() + 40.0);
                    let text_clip = ui.clip_rect().intersect(egui::Rect::from_min_max(row_r.left_top(), egui::pos2(text_right, row_r.bottom())));
                    if text_clip.is_positive() {
                        let g = ui.painter().layout_no_wrap(msg, egui::FontId::proportional(11.0), warn);
                        ui.painter()
                            .with_clip_rect(text_clip)
                            .galley(egui::pos2(row_r.left(), row_r.center().y - g.size().y / 2.0), g, warn);
                    }
                });
            ui.add_space(4.0);
        }
        let composer_frame = egui::Frame::new()
            .fill(raised)
            .stroke(Stroke::new(
                1.0,
                if has_focus && !running {
                    hue(ui, Tone::Accent).gamma_multiply(0.55)
                } else {
                    border
                },
            ))
            .corner_radius(egui::CornerRadius::same(12))
            .inner_margin(egui::Margin { left: 10, right: 8, top: 8, bottom: 7 })
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add(
                    egui::TextEdit::multiline(&mut ai.prompt)
                        .id(composer_id)
                        .frame(false)
                        .hint_text(RichText::new(hint_text).color(faint))
                        .font(egui::FontId::proportional(13.0))
                        .desired_rows(2)
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(6.0);

                let picker_open_id = ui.id().with("t3_model_picker_open");
                let mut picker_open = ui.ctx().data(|d| d.get_temp::<bool>(picker_open_id)).unwrap_or(false);
                let mut pill_rect = egui::Rect::NOTHING;

                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    // Left icons: Attach image + Settings gear (opens AGENTS > Providers)
                    let (img_r, img_resp) = ui.allocate_exact_size(vec2(24.0, 24.0), egui::Sense::click());
                    if img_resp.hovered() {
                        ui.painter().rect_filled(img_r, egui::CornerRadius::same(6), bg);
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    ui.painter().text(
                        img_r.center(),
                        egui::Align2::CENTER_CENTER,
                        '\u{e0f6}'.to_string(),
                        egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())),
                        if img_resp.hovered() { text } else { muted },
                    );
                    if img_resp.on_hover_text(t!("build-ai-attach-image")).clicked() {
                        #[cfg(target_os = "macos")]
                        if !paste_image(local, ai, editor) {
                            editor.toast(t!("build-ai-no-supported-image-on-the"));
                        }
                    }

                    let (set_r, set_resp) = ui.allocate_exact_size(vec2(24.0, 24.0), egui::Sense::click());
                    if set_resp.hovered() {
                        ui.painter().rect_filled(set_r, egui::CornerRadius::same(6), bg);
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    ui.painter().text(
                        set_r.center(),
                        egui::Align2::CENTER_CENTER,
                        '\u{e154}'.to_string(),
                        egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())),
                        if set_resp.hovered() { text } else { muted },
                    );
                    if set_resp.on_hover_text(t!("build-ai-composer-settings-tip")).clicked() {
                        ai.inspect_provider = ai.sel;
                        ai.settings_tab = 0;
                        ai.open_rules = true;
                    }

                    // Right-aligned controls (T3 Code style): Circular Send/Stop + Sleek [Logo Model Effort] Pill
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let _ = surface;
                        let has_text = !ai.prompt.trim().is_empty();
                        if running {
                            let (sr, stop) = ui.allocate_exact_size(vec2(26.0, 26.0), egui::Sense::click());
                            ui.painter().circle_filled(sr.center(), 13.0, hue(ui, Tone::BuildStudioRed));
                            crate::studio::layout::paint_stop_icon(ui.painter(), sr.center(), hue(ui, Tone::AccentText));
                            if stop.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if stop.on_hover_text(t!("build-ai-stop")).clicked() {
                                action = ComposerAction::Stop;
                            }
                            if target == StudioTarget::Build && has_text && can_send_env {
                                let base_followup = ai.config.chat.follow_up;
                                let effective = if flip_followup {
                                    match base_followup {
                                        fullapp_agent::provider::FollowUpMode::Steer => fullapp_agent::provider::FollowUpMode::Queue,
                                        fullapp_agent::provider::FollowUpMode::Queue => fullapp_agent::provider::FollowUpMode::Steer,
                                    }
                                } else {
                                    base_followup
                                };
                                let tip = match effective {
                                    fullapp_agent::provider::FollowUpMode::Queue => t!("build-ai-composer-queue-tip"),
                                    fullapp_agent::provider::FollowUpMode::Steer => t!("build-ai-composer-steer-tip"),
                                };
                                let (qr, q_resp) = ui.allocate_exact_size(vec2(26.0, 26.0), egui::Sense::click());
                                ui.painter().circle_filled(qr.center(), 13.0, hue(ui, Tone::Accent));
                                paint_up_arrow(ui.painter(), qr.center(), hue(ui, Tone::AccentText));
                                if q_resp.on_hover_text(tip).clicked() || send_now {
                                    let txt = ai.prompt.trim().to_string();
                                    action = match effective {
                                        fullapp_agent::provider::FollowUpMode::Queue => ComposerAction::Queue(txt),
                                        fullapp_agent::provider::FollowUpMode::Steer => ComposerAction::Steer(txt),
                                    };
                                }
                            }
                        } else {
                            let can_send = can_send_env && has_text;
                            let (sr, send_resp) = ui.allocate_exact_size(vec2(26.0, 26.0), if can_send { egui::Sense::click() } else { egui::Sense::hover() });
                            if can_send {
                                ui.painter().circle_filled(sr.center(), 13.0, hue(ui, Tone::Accent));
                                if send_resp.hovered() {
                                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                }
                            } else {
                                ui.painter().circle_filled(sr.center(), 13.0, bg);
                                ui.painter().circle_stroke(sr.center(), 12.5, Stroke::new(1.0, border));
                            }
                            paint_up_arrow(ui.painter(), sr.center(), if can_send { hue(ui, Tone::AccentText) } else { faint });
                            if (can_send && send_resp.on_hover_text(t!("build-ai-send-tip")).clicked()) || (send_now && can_send) {
                                action = ComposerAction::Send(ai.prompt.trim().to_string());
                            }
                        }

                        // T3 Code-style single pill: [SVG Logo] Model · Effort (opens 3-column popover)
                        if !any_enabled {
                            let label = t!("build-ai-open-provider-settings");
                            let max_pill_w = (ui.available_width() - 8.0).clamp(80.0, 210.0);
                            let txt_w = ui
                                .painter()
                                .layout_no_wrap(label.clone(), egui::FontId::proportional(11.5), muted)
                                .size()
                                .x;
                            let pill_w = (txt_w + 20.0).min(max_pill_w);
                            let (pr, presp) = ui.allocate_exact_size(vec2(pill_w, 26.0), egui::Sense::click());
                            pill_rect = pr;
                            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("ai_model_pill_rect"), pr));
                            let p_fill = if presp.hovered() { bg } else { raised };
                            ui.painter().rect(
                                pr,
                                egui::CornerRadius::same(8),
                                p_fill,
                                Stroke::new(1.0, border),
                                egui::StrokeKind::Inside,
                            );
                            ui.painter().text(
                                pr.center(),
                                egui::Align2::CENTER_CENTER,
                                &label,
                                egui::FontId::proportional(11.5),
                                if presp.hovered() { text } else { muted },
                            );
                            if presp.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if presp.clicked() {
                                picker_open = false;
                                ai.setup = true;
                            }
                        } else {
                            let active_cfg = ai.config.provider(active_provider);
                            let active_name = active_cfg.resolved_short_name(active_provider);
                            let active_model = ai.config.model_for(active_provider);
                            let effort_str = ai.config.chat.default_effort.short_label();
                            let max_pill_w = (ui.available_width() - 8.0).clamp(80.0, 210.0);
                            let max_chars = ((max_pill_w - 58.0) / 6.2).floor().max(6.0) as usize;
                            let primary_txt = if active_model.is_empty() {
                                short(&active_name, max_chars)
                            } else {
                                short(&active_model, max_chars)
                            };
                            let pill_text_w = ui
                                .painter()
                                .layout_no_wrap(primary_txt.clone(), egui::FontId::proportional(11.5), text)
                                .size()
                                .x;
                            let eff_w = ui
                                .painter()
                                .layout_no_wrap(effort_str.to_string(), egui::FontId::proportional(11.0), muted)
                                .size()
                                .x;
                            let pill_w = (26.0 + pill_text_w + 8.0 + eff_w + 10.0).min(max_pill_w);
                            let (pr, presp) = ui.allocate_exact_size(vec2(pill_w, 26.0), if running { egui::Sense::hover() } else { egui::Sense::click() });
                            pill_rect = pr;
                            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("ai_model_pill_rect"), pr));
                            let p_fill = if picker_open || (!running && presp.hovered()) { bg } else { raised };
                            ui.painter().rect(
                                pr,
                                egui::CornerRadius::same(8),
                                p_fill,
                                Stroke::new(1.0, if picker_open { hue(ui, Tone::Accent) } else { border }),
                                egui::StrokeKind::Inside,
                            );
                            let logo_r = egui::Rect::from_center_size(egui::pos2(pr.left() + 13.0, pr.center().y), vec2(14.0, 14.0));
                            crate::ai::providers_ui::logo(ui, active_provider, logo_r);
                            ui.painter().text(
                                egui::pos2(logo_r.right() + 6.0, pr.center().y),
                                egui::Align2::LEFT_CENTER,
                                &primary_txt,
                                egui::FontId::proportional(11.5),
                                text,
                            );
                            ui.painter().text(
                                egui::pos2(pr.right() - 8.0, pr.center().y),
                                egui::Align2::RIGHT_CENTER,
                                effort_str,
                                egui::FontId::proportional(11.0),
                                muted,
                            );
                            if !running && presp.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if !running && presp.on_hover_text(t!("build-ai-switch-provider")).clicked() {
                                picker_open = !picker_open;
                            }
                        }
                    });
                });

                // Exact T3 Code 3-Column Floating Model / Thinking Level / Permissions Popover above composer
                if picker_open && !running {
                    let close = t3_model_picker_popover(
                        ai,
                        editor,
                        ui.ctx(),
                        pill_rect,
                        target == StudioTarget::Build,
                    );
                    if close {
                        picker_open = false;
                    }
                }
                ui.ctx().data_mut(|d| d.insert_temp(picker_open_id, picker_open));
            });
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("ai_composer_rect"), composer_frame.response.rect));
        });
    });
    ui.add_space(6.0);
    let _ = mode_label;
    action
}

/// Renders the T3 Code 3-column floating popover directly above the composer pill:
/// Left rail (★ Favorites + provider logos) | Middle (Search + models list) | Right (Thinking Level) + Bottom (Permissions).
fn t3_model_picker_popover(
    ai: &mut AiBuilder,
    editor: &mut Editor,
    ctx: &egui::Context,
    anchor: egui::Rect,
    show_permissions: bool,
) -> bool {
    use fullapp_agent::provider::{ProviderId, ReasoningEffort, ALL_PROVIDERS};
    let tab_id = egui::Id::new("t3_picker_rail_tab");
    let search_id = egui::Id::new("t3_picker_search");
    let mut rail_tab: usize = ctx
        .data(|d| d.get_temp::<usize>(tab_id))
        .unwrap_or(ai.sel + 1); // 0 = Favorites, 1..=4 = Provider index + 1
    let mut query: String = ctx.data(|d| d.get_temp::<String>(search_id)).unwrap_or_default();

    let pop_w = 372.0;
    let pop_h = if show_permissions { 296.0 } else { 260.0 };
    let vp = ctx.content_rect();
    let x = anchor.left().min(vp.right() - pop_w - 8.0).max(vp.left() + 8.0);
    let y = (anchor.top() - pop_h - 8.0).clamp(vp.top() + 8.0, (vp.bottom() - pop_h - 8.0).max(vp.top() + 8.0));
    let statuses = ai.status.lock().unwrap().clone();
    let mut close = false;

    let enabled_providers = ai.config.enabled_providers();
    if rail_tab != 0 {
        let selected_enabled = ALL_PROVIDERS
            .get(rail_tab - 1)
            .is_some_and(|p| enabled_providers.contains(p));
        if !selected_enabled {
            let active_p = ProviderId::from_index(ai.sel);
            rail_tab = if enabled_providers.contains(&active_p) {
                active_p.index() + 1
            } else if let Some(&first) = enabled_providers.first() {
                first.index() + 1
            } else {
                0
            };
        }
    }

    let area = egui::Area::new(egui::Id::new("t3_model_picker_area"))
        .order(egui::Order::Foreground)
        .fixed_pos(egui::pos2(x, y))
        .show(ctx, |ui| {
            let [card_bg, surface_bg, hover_bg, border, text, muted, faint, accent, warn] =
                fullapp_theme::colors(
                    ui,
                    [
                        Tone::FormCard,
                        Tone::FormSurface,
                        Tone::FormHover,
                        Tone::FormFieldEdge,
                        Tone::FormText,
                        Tone::FormTextMuted,
                        Tone::TextFaint,
                        Tone::FormAccent,
                        Tone::BuildStudioYellow,
                    ],
                );
            let frame = egui::Frame::new()
                .fill(card_bg)
                .stroke(Stroke::new(1.0, border))
                .corner_radius(egui::CornerRadius::same(12))
                .shadow(egui::epaint::Shadow {
                    offset: [0, 8],
                    blur: 24,
                    spread: 0,
                    color: Color32::from_black_alpha(90),
                })
                .inner_margin(egui::Margin::same(0));
            frame.show(ui, |ui| {
                ui.set_width(pop_w);
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);

                let body_h = if show_permissions { pop_h - 36.0 } else { pop_h };
                let rail_w = 40.0;
                let right_w = 112.0;
                let mid_w = pop_w - rail_w - right_w;

                let (full_rect, _) = ui.allocate_exact_size(vec2(pop_w, pop_h), egui::Sense::hover());
                let body_rect = egui::Rect::from_min_size(full_rect.left_top(), vec2(pop_w, body_h));
                let rail_rect = egui::Rect::from_min_size(body_rect.left_top(), vec2(rail_w, body_h));
                let mid_rect = egui::Rect::from_min_size(egui::pos2(rail_rect.right(), body_rect.top()), vec2(mid_w, body_h));
                let right_rect = egui::Rect::from_min_size(egui::pos2(mid_rect.right(), body_rect.top()), vec2(right_w, body_h));

                ui.painter().vline(rail_rect.right(), body_rect.y_range(), Stroke::new(1.0, border));
                ui.painter().vline(mid_rect.right(), body_rect.y_range(), Stroke::new(1.0, border));

                // 1. Left icon rail (★ Favorites + enabled providers only + Settings shortcut)
                ui.scope_builder(egui::UiBuilder::new().max_rect(rail_rect), |ui| {
                    ui.add_space(6.0);
                    // Slot 0: Favorites
                    {
                        let active = rail_tab == 0;
                        let (r, resp) = ui.allocate_exact_size(vec2(rail_w, 34.0), egui::Sense::click());
                        if resp.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            if !active {
                                ui.painter().rect_filled(r.shrink(4.0), 6, hover_bg.gamma_multiply(0.6));
                            }
                        }
                        if active {
                            ui.painter().rect_filled(r.shrink(4.0), 6, hover_bg);
                            ui.painter().rect_filled(
                                egui::Rect::from_min_size(egui::pos2(r.left() + 1.0, r.top() + 7.0), vec2(2.5, 20.0)),
                                1.5,
                                accent,
                            );
                        }
                        ui.painter().text(
                            r.center(),
                            egui::Align2::CENTER_CENTER,
                            "★",
                            egui::FontId::proportional(14.5),
                            if active { text } else { muted },
                        );
                        if resp.on_hover_text(t!("build-ai-picker-favorites")).clicked() {
                            rail_tab = 0;
                        }
                    }
                    // Enabled providers only (disabled providers are hidden from the chat picker)
                    for &p in &enabled_providers {
                        let slot = p.index() + 1;
                        let active = rail_tab == slot;
                        let (r, resp) = ui.allocate_exact_size(vec2(rail_w, 34.0), egui::Sense::click());
                        if resp.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            if !active {
                                ui.painter().rect_filled(r.shrink(4.0), 6, hover_bg.gamma_multiply(0.6));
                            }
                        }
                        if active {
                            ui.painter().rect_filled(r.shrink(4.0), 6, hover_bg);
                            ui.painter().rect_filled(
                                egui::Rect::from_min_size(egui::pos2(r.left() + 1.0, r.top() + 7.0), vec2(2.5, 20.0)),
                                1.5,
                                accent,
                            );
                        }
                        let icon_r = egui::Rect::from_center_size(r.center(), vec2(17.0, 17.0));
                        crate::ai::providers_ui::logo(ui, p, icon_r);
                        if resp.on_hover_text(ai.config.provider(p).resolved_short_name(p)).clicked() {
                            rail_tab = slot;
                        }
                    }
                    // Bottom shortcut to Settings › AGENTS › Providers (to enable/configure providers)
                    let gear_r = egui::Rect::from_center_size(
                        egui::pos2(rail_rect.center().x, rail_rect.bottom() - 20.0),
                        vec2(28.0, 28.0),
                    );
                    let gear_resp = ui.interact(gear_r, ui.id().with("t3_picker_open_settings"), egui::Sense::click());
                    if gear_resp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        ui.painter().rect_filled(gear_r, 6, hover_bg.gamma_multiply(0.6));
                    }
                    ui.painter().text(
                        gear_r.center(),
                        egui::Align2::CENTER_CENTER,
                        '\u{e154}'.to_string(),
                        egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())),
                        if gear_resp.hovered() { text } else { muted },
                    );
                    if gear_resp.on_hover_text(t!("build-ai-open-provider-settings")).clicked() {
                        ai.inspect_provider = ai.sel;
                        ai.settings_tab = 0;
                        ai.open_rules = true;
                        close = true;
                    }
                });

                // 2. Middle column: Search box + Models list
                ui.scope_builder(egui::UiBuilder::new().max_rect(mid_rect), |ui| {
                    ui.set_clip_rect(mid_rect);
                    let search_r = egui::Rect::from_min_size(egui::pos2(mid_rect.left() + 8.0, mid_rect.top() + 8.0), vec2(mid_w - 16.0, 28.0));
                    ui.painter().rect(search_r, 6, surface_bg, Stroke::new(1.0, border), egui::StrokeKind::Inside);
                    let mut search_ui = ui.new_child(egui::UiBuilder::new().max_rect(search_r.shrink2(vec2(8.0, 2.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
                    search_ui.add(
                        egui::TextEdit::singleline(&mut query)
                            .id(search_id)
                            .frame(false)
                            .hint_text(RichText::new(t!("build-ai-picker-search")).size(11.5).color(muted))
                            .font(egui::FontId::proportional(11.5))
                            .desired_width(f32::INFINITY),
                    );
                    ui.painter().hline(mid_rect.x_range(), search_r.bottom() + 7.0, Stroke::new(1.0, border));

                    let list_rect = egui::Rect::from_min_max(egui::pos2(mid_rect.left() + 4.0, search_r.bottom() + 10.0), egui::pos2(mid_rect.right() - 4.0, mid_rect.bottom() - 4.0));
                    ui.scope_builder(egui::UiBuilder::new().max_rect(list_rect), |ui| {
                        egui::ScrollArea::vertical().id_salt("t3_picker_models_scroll").auto_shrink([false, false]).show(ui, |ui| {
                            let q = query.trim().to_ascii_lowercase();
                            let mut entries: Vec<(ProviderId, String, bool)> = Vec::new();
                            if enabled_providers.is_empty() {
                                egui::Frame::new().inner_margin(egui::Margin::same(10)).show(ui, |ui| {
                                    ui.add(egui::Label::new(RichText::new(t!("build-ai-no-providers-yet")).size(11.0).color(muted)).wrap());
                                    ui.add_space(6.0);
                                    if ui
                                        .add(
                                            egui::Button::new(RichText::new(t!("build-ai-open-provider-settings")).size(11.0).color(text))
                                                .fill(surface_bg)
                                                .stroke(Stroke::new(1.0, border))
                                                .corner_radius(6),
                                        )
                                        .clicked()
                                    {
                                        ai.inspect_provider = ai.sel;
                                        ai.settings_tab = 0;
                                        ai.open_rules = true;
                                        close = true;
                                    }
                                });
                            } else if rail_tab == 0 {
                                for &p in &enabled_providers {
                                    let pcfg = ai.config.provider(p);
                                    for m in &pcfg.favorite_models {
                                        if q.is_empty() || m.to_ascii_lowercase().contains(&q) || p.short_label().to_ascii_lowercase().contains(&q) {
                                            entries.push((p, m.clone(), true));
                                        }
                                    }
                                }
                            } else if let Some(&p) = ALL_PROVIDERS.get(rail_tab - 1).filter(|p| enabled_providers.contains(p)) {
                                let pcfg = ai.config.provider(p);
                                if q.is_empty() || "default".contains(&q) {
                                    entries.push((p, String::new(), false));
                                }
                                for m in pcfg.picker_models(p, &statuses[p.index()].models) {
                                    if q.is_empty() || m.to_ascii_lowercase().contains(&q) {
                                        let fav = pcfg.is_favorite(&m);
                                        entries.push((p, m, fav));
                                    }
                                }
                            }
                            if entries.is_empty() && !enabled_providers.is_empty() && rail_tab == 0 {
                                egui::Frame::new().inner_margin(egui::Margin::same(10)).show(ui, |ui| {
                                    ui.add(egui::Label::new(RichText::new(t!("build-ai-picker-no-favorites")).size(11.0).color(muted)).wrap());
                                });
                            }
                            for (p, slug, is_fav) in entries {
                                let is_cur = ai.sel == p.index() && ai.config.model_for(p) == slug;
                                let (rr, _) = ui.allocate_exact_size(vec2(list_rect.width() - 4.0, 28.0), egui::Sense::hover());
                                let star_r = egui::Rect::from_center_size(egui::pos2(rr.right() - 12.0, rr.center().y), vec2(18.0, 18.0));
                                let click_r = if slug.is_empty() {
                                    rr
                                } else {
                                    egui::Rect::from_min_max(rr.left_top(), egui::pos2(star_r.left() - 2.0, rr.bottom()))
                                };
                                let rresp = ui.interact(click_r, ui.id().with(("t3_model_row", p.key(), &slug)), egui::Sense::click());
                                let star_resp = (!slug.is_empty()).then(|| ui.interact(star_r, ui.id().with(("t3_star", p.key(), &slug)), egui::Sense::click()));
                                let row_hovered = rresp.hovered() || star_resp.as_ref().is_some_and(|s| s.hovered());
                                if is_cur || row_hovered {
                                    ui.painter().rect_filled(rr, 6, if is_cur { hover_bg } else { hover_bg.gamma_multiply(0.55) });
                                }
                                if row_hovered {
                                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                }
                                let ir = egui::Rect::from_center_size(egui::pos2(rr.left() + 13.0, rr.center().y), vec2(13.0, 13.0));
                                crate::ai::providers_ui::logo(ui, p, ir);
                                let disp = if slug.is_empty() {
                                    format!("{} ({})", ai.config.provider(p).resolved_short_name(p), t!("build-ai-model-default"))
                                } else {
                                    short(&slug, 20)
                                };
                                ui.painter().text(
                                    egui::pos2(ir.right() + 7.0, rr.center().y),
                                    egui::Align2::LEFT_CENTER,
                                    &disp,
                                    egui::FontId::proportional(11.5),
                                    if is_cur { accent } else { text },
                                );
                                if let Some(star_resp) = star_resp {
                                    if is_fav || row_hovered {
                                        ui.painter().text(
                                            star_r.center(),
                                            egui::Align2::CENTER_CENTER,
                                            if is_fav { "★" } else { "☆" },
                                            egui::FontId::proportional(11.5),
                                            if is_fav { warn } else { faint },
                                        );
                                    }
                                    if star_resp.clicked() {
                                        ai.config.provider_mut(p).toggle_favorite(&slug);
                                        ai.save_config();
                                        continue;
                                    }
                                }
                                if rresp.clicked() {
                                    ai.select_provider(p);
                                    ai.config.set_model(p, &slug);
                                    ai.save_config();
                                    ai.inspect_provider = p.index();
                                    if !ready(ai) {
                                        ai.settings_tab = 0;
                                        ai.open_rules = true;
                                    }
                                    close = true;
                                }
                            }
                        });
                    });
                });

                // 3. Right column: Thinking Level (Auto / Low / Medium / High)
                ui.scope_builder(egui::UiBuilder::new().max_rect(right_rect), |ui| {
                    ui.set_clip_rect(right_rect);
                    let hdr = egui::Rect::from_min_size(egui::pos2(right_rect.left() + 10.0, right_rect.top() + 8.0), vec2(right_w - 16.0, 26.0));
                    ui.painter().text(
                        egui::pos2(hdr.left(), hdr.center().y),
                        egui::Align2::LEFT_CENTER,
                        t!("build-ai-picker-thinking"),
                        egui::FontId::proportional(11.0),
                        muted,
                    );
                    let cur_eff = ai.config.chat.default_effort;
                    let mut oy = hdr.bottom() + 6.0;
                    for (val, label) in [
                        (ReasoningEffort::Auto, t!("build-ai-effort-auto")),
                        (ReasoningEffort::Low, "Low".to_string()),
                        (ReasoningEffort::Medium, "Medium".to_string()),
                        (ReasoningEffort::High, "High".to_string()),
                    ] {
                        let or = egui::Rect::from_min_size(egui::pos2(right_rect.left() + 6.0, oy), vec2(right_w - 12.0, 28.0));
                        let oresp = ui.interact(or, ui.id().with(("t3_eff", label.as_str())), egui::Sense::click());
                        let on = cur_eff == val;
                        if on || oresp.hovered() {
                            ui.painter().rect_filled(or, 6, if on { hover_bg } else { hover_bg.gamma_multiply(0.55) });
                        }
                        if oresp.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        ui.painter().text(
                            egui::pos2(or.left() + 8.0, or.center().y),
                            egui::Align2::LEFT_CENTER,
                            short(&label, 12),
                            egui::FontId::proportional(11.5),
                            if on { text } else { muted },
                        );
                        if on {
                            ui.painter().text(
                                egui::pos2(or.right() - 10.0, or.center().y),
                                egui::Align2::CENTER_CENTER,
                                "✓",
                                egui::FontId::proportional(11.5),
                                accent,
                            );
                        }
                        if oresp.clicked() {
                            ai.config.chat.default_effort = val;
                            ai.save_config();
                        }
                        oy += 30.0;
                    }
                });

                // 4. Bottom permissions bar (explicitly placed at bottom of full_rect — zero collision with body!)
                if show_permissions {
                    let foot_r = egui::Rect::from_min_max(
                        egui::pos2(full_rect.left(), body_rect.bottom()),
                        full_rect.right_bottom(),
                    );
                    ui.painter().hline(foot_r.x_range(), foot_r.top(), Stroke::new(1.0, border));
                    let cur_mode = crate::core::project_setting::ai::MODE.get(&editor.project);
                    let modes = [
                        ("plan", t!("build-ai-mode-plan")),
                        ("edit", t!("build-ai-mode-edit")),
                        ("full", t!("build-ai-mode-full")),
                    ];
                    let seg_w = (pop_w - 20.0) / 3.0;
                    for (idx, (val, lbl)) in modes.into_iter().enumerate() {
                        let sr = egui::Rect::from_min_size(
                            egui::pos2(foot_r.left() + 10.0 + idx as f32 * seg_w, foot_r.top() + 5.0),
                            vec2(seg_w - 4.0, 26.0),
                        );
                        let sresp = ui.interact(sr, ui.id().with(("t3_perm_seg", val)), egui::Sense::click());
                        let on = cur_mode == val;
                        if on || sresp.hovered() {
                            ui.painter().rect_filled(sr, 6, if on { hover_bg } else { hover_bg.gamma_multiply(0.5) });
                        }
                        if sresp.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        let col = if on {
                            if val == "full" { warn } else { accent }
                        } else {
                            muted
                        };
                        ui.painter().text(
                            sr.center(),
                            egui::Align2::CENTER_CENTER,
                            short(&lbl, 15),
                            egui::FontId::proportional(11.0),
                            col,
                        );
                        if sresp.clicked() {
                            crate::core::project_setting::ai::MODE.set(editor.project.scope(), val.to_string());
                        }
                    }
                }
            });
        });

    let pointer = ctx.input(|i| i.pointer.interact_pos());
    let clicked_outside = ctx.input(|i| i.pointer.any_click())
        && pointer.is_some_and(|p| !area.response.rect.contains(p) && !anchor.contains(p));
    if clicked_outside || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        close = true;
    }
    ctx.data_mut(|d| {
        d.insert_temp(tab_id, rail_tab);
        d.insert_temp(search_id, query);
    });
    close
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
    let provider = fullapp_agent::provider::ProviderId::from_index(ai.sel);
    let has_key = ai.api_key_stored[ai.sel]
        || (ai.config_loaded && fullapp_agent::provider::env_api_key(provider).is_some());
    (s.path.is_some() && s.signed_in != Some(false)) || has_key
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
    let (title_r, _) = row.allocate_exact_size(vec2(title_w, 24.0), egui::Sense::hover());
    let title_clip = row.clip_rect().intersect(title_r);
    if title_clip.is_positive() {
        let g = row.painter().layout_no_wrap(display_title, egui::FontId::proportional(12.0), muted);
        row.painter()
            .with_clip_rect(title_clip)
            .galley(egui::pos2(title_r.left(), title_r.center().y - g.size().y / 2.0), g, muted);
    }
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
                .font(egui::FontId::proportional(12.0)),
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
                            let edit = ui.add_sized([ui.available_width(), 24.0], egui::TextEdit::singleline(draft).font(egui::FontId::proportional(12.0)));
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
                let mut job = egui::text::LayoutJob::simple(combined, egui::FontId::proportional(12.0), if i == active { text } else { muted }, max_w);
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
    let (target, context_label, external_running) = match app.editor.left {
        LeftTab::Design => (
            StudioTarget::Design,
            Some(app.design.provider_context_label()),
            app.design.is_ai_running(),
        ),
        LeftTab::Screens => (
            StudioTarget::Screens,
            Some(app.screens.provider_context_label()),
            app.screens.is_ai_running(),
        ),
        _ => (StudioTarget::Build, None, false),
    };
    let cur_provider = fullapp_agent::provider::ProviderId::from_index(app.ai.sel);
    if !app.ai.config.is_enabled(cur_provider) {
        if let Some(first_enabled) = app.ai.config.enabled_providers().into_iter().next() {
            app.ai.select_provider(first_enabled);
        }
    }
    app.ai.ensure_api_key_loaded(fullapp_agent::provider::ProviderId::from_index(app.ai.sel));
    if std::mem::take(&mut app.ai.setup) {
        app.ai.inspect_provider = app.ai.sel;
        app.ai.settings_tab = 0;
        app.ai.open_rules = true;
    }
    let action = chat_panel_with_context(
        &mut app.local,
        &mut app.ai,
        &mut app.editor,
        ui,
        target,
        context_label.as_deref(),
        external_running,
    );
    match action {
        ComposerAction::None => {}
        ComposerAction::Stop => {
            app.ai.pending_steer = None;
            if *app.ai.running.lock().unwrap() {
                app.ai.stop();
            }
            if target == StudioTarget::Design && app.design.is_ai_running() {
                app.design.stop_ai();
            }
        }
        ComposerAction::Queue(prompt) => {
            app.ai.queued_prompts.push(prompt);
            app.ai.prompt.clear();
        }
        ComposerAction::Steer(prompt) => {
            app.ai.pending_steer = Some(prompt);
            app.ai.prompt.clear();
            if *app.ai.running.lock().unwrap() {
                app.ai.stop();
            }
        }
        ComposerAction::Send(prompt) => match target {
            StudioTarget::Build => {
                send(&mut app.local, &mut app.ai, &mut app.editor, &ctx);
                app.ai.sync_active_thread();
            }
            StudioTarget::Design => {
                app.sync_ai_config();
                app.ai.chat.lock().unwrap().push(line(Role::User, prompt.clone()));
                let status = app.design.submit_external_prompt(&ctx, &prompt);
                if !status.trim().is_empty() {
                    app.ai.chat.lock().unwrap().push(line(Role::Info, status));
                }
                app.ai.prompt.clear();
                app.ai.sync_active_thread();
            }
            StudioTarget::Screens => {
                app.sync_ai_config();
                app.ai.chat.lock().unwrap().push(line(Role::User, prompt.clone()));
                match app.screens.submit_external_prompt(&ctx, &prompt) {
                    Ok(status) => {
                        if !status.trim().is_empty() {
                            app.ai.chat.lock().unwrap().push(line(Role::Info, status));
                        }
                    }
                    Err(err) => {
                        app.ai.chat.lock().unwrap().push(line(Role::Error, err));
                    }
                }
                app.ai.prompt.clear();
                app.ai.sync_active_thread();
            }
        },
    }
    // Auto-dispatch pending steer or queued follow-up once Build turn finishes
    if !*app.ai.running.lock().unwrap() {
        let next = app
            .ai
            .pending_steer
            .take()
            .or_else(|| (!app.ai.queued_prompts.is_empty()).then(|| app.ai.queued_prompts.remove(0)));
        if let Some(next_prompt) = next {
            app.ai.prompt = next_prompt;
            send(&mut app.local, &mut app.ai, &mut app.editor, &ctx);
            app.ai.sync_active_thread();
        }
    }
    if std::mem::take(&mut app.ai.open_rules) {
        app.editor.left = LeftTab::Settings;
        crate::setting::go_to(&mut app.schema, crate::setting::app_setting::agents_providers::NAME);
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
    let max_provider_w = crate::studio::layout::provider_max_width(viewport_w);
    let clamped_w = app.layout.provider_width.clamp(crate::studio::layout::PROVIDER_MIN, max_provider_w);
    app.layout.provider_width = clamped_w;
    let frame = egui::Frame::new().fill(hue(ctx, Tone::SurfacePanel)).inner_margin(egui::Margin::ZERO);
    let mut dock_rect = egui::Rect::NOTHING;
    let _ = egui::SidePanel::left("ai_agent_dock")
        .exact_width(clamped_w)
        .resizable(false)
        .show_separator_line(false)
        .frame(frame)
        .show(ctx, |ui| {
            dock_rect = ui.max_rect();
            dock_body(app, ui, false);
        });
    if dock_rect.is_positive() {
        ctx.data_mut(|d| d.insert_temp(egui::Id::new("ai_agent_dock_rect"), dock_rect));
        // Dedicated edge resize handle in its own layer so ScrollArea/Frames inside the chat
        // never intercept pointer drags — allows widening freely up to viewport - 220px.
        let handle_x = dock_rect.right() - 4.0;
        let handle_size = vec2(8.0, dock_rect.height());
        egui::Area::new(egui::Id::new("ai_agent_dock_resize_area"))
            .order(egui::Order::Foreground)
            .fixed_pos(egui::pos2(handle_x, dock_rect.top()))
            .show(ctx, |ui| {
                let (rect, drag) = ui.allocate_exact_size(handle_size, egui::Sense::click_and_drag());
                if drag.hovered() || drag.dragged() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                }
                let line_col = if drag.dragged() || drag.hovered() {
                    hue(ui, Tone::Accent)
                } else {
                    hue(ui, Tone::Line)
                };
                let stroke_w = if drag.dragged() || drag.hovered() { 2.0 } else { 1.0 };
                ui.painter().vline(rect.center().x, rect.y_range(), Stroke::new(stroke_w, line_col));
                if drag.dragged() {
                    if let Some(pos) = ui.ctx().input(|i| i.pointer.interact_pos()) {
                        app.layout.provider_width = (pos.x - dock_rect.left())
                            .clamp(crate::studio::layout::PROVIDER_MIN, max_provider_w);
                    }
                }
            });
    }
}
