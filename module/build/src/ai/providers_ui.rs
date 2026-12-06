use crate::ai::builder::{
    check_all, gemini_trusts, in_terminal, line, project_dir, rules, rules_key, short, split_rule,
    test_provider, trust_for_gemini, AddProviderWizard, Agent, AiBuilder, Role, Status, RULES_HELP,
};
use crate::editor::Editor;
use crate::run::localrun::LocalRun;
use egui::{pos2, vec2, Align2, Color32, CornerRadius, Id, Rect, Sense, Stroke, StrokeKind, Ui};
use fullapp_agent::provider::{
    clear_api_key, env_api_key, save_api_key, FollowUpMode, PromptsConfig, ProviderId,
    ReasoningEffort, RuntimeConfig, SendShortcut, ToolCallsDisplay, Transport, ALL_PROVIDERS,
};
use fullapp_i18n::t;
use fullapp_theme::{color, Role as Tone};
use fullapp_ui::control as kit;
use std::path::Path;

const LIST_WIDTH: f32 = 276.0;
const LIST_ROW: f32 = 68.0;
const LOGO: f32 = 18.0;

const ACCENT_PALETTE: [&str; 5] = ["#D97706", "#10A37F", "#3B82F6", "#8B5CF6", "#E11D48"];

pub fn parse_hex_color(hex: &str, fallback: Color32) -> Color32 {
    let h = hex.trim().trim_start_matches('#');
    if h.len() != 6 {
        return fallback;
    }
    match (
        u8::from_str_radix(&h[0..2], 16).ok(),
        u8::from_str_radix(&h[2..4], 16).ok(),
        u8::from_str_radix(&h[4..6], 16).ok(),
    ) {
        (Some(r), Some(g), Some(b)) => Color32::from_rgb(r, g, b),
        _ => fallback,
    }
}

fn logo_svg(provider: ProviderId) -> &'static [u8] {
    match provider {
        ProviderId::Claude => include_bytes!("../../../../asset/ai/claude.svg"),
        ProviderId::Codex => include_bytes!("../../../../asset/ai/codex.svg"),
        ProviderId::Gemini => include_bytes!("../../../../asset/ai/gemini.svg"),
        ProviderId::Antigravity => include_bytes!("../../../../asset/ai/antigravity.svg"),
    }
}

pub fn logo(ui: &Ui, provider: ProviderId, rect: Rect) {
    let id = Id::new(("ai-provider-logo", provider.key()));
    let texture = ui
        .ctx()
        .data_mut(|d| d.get_temp::<egui::TextureHandle>(id))
        .unwrap_or_else(|| {
            let size = 96;
            let tree = resvg::usvg::Tree::from_data(logo_svg(provider), &resvg::usvg::Options::default()).unwrap();
            let mut pixmap = resvg::tiny_skia::Pixmap::new(size, size).unwrap();
            resvg::render(
                &tree,
                resvg::tiny_skia::Transform::from_scale(
                    size as f32 / tree.size().width(),
                    size as f32 / tree.size().height(),
                ),
                &mut pixmap.as_mut(),
            );
            let image = egui::ColorImage::from_rgba_premultiplied([size as usize, size as usize], pixmap.data());
            let texture = ui
                .ctx()
                .load_texture(format!("ai-logo-{}", provider.key()), image, egui::TextureOptions::LINEAR);
            ui.ctx().data_mut(|d| d.insert_temp(id, texture.clone()));
            texture
        });
    ui.painter()
        .image(texture.id(), rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
}

fn compact_version(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    for token in trimmed.split_whitespace() {
        let cleaned = token.trim_matches(|c: char| c == '(' || c == ')' || c == ',');
        let digits = cleaned.trim_start_matches('v');
        if digits.chars().next().is_some_and(|c| c.is_ascii_digit()) && digits.contains('.') {
            return format!("v{digits}");
        }
    }
    short(trimmed, 16)
}

fn has_fast_mode_badge(slug: &str) -> bool {
    let lower = slug.to_ascii_lowercase();
    lower.contains("opus-5-5")
        || lower.contains("fable-5-2")
        || lower
            .split(['-', '_', '/', '.', ' '])
            .any(|tok| matches!(tok, "mini" | "flash" | "haiku" | "sol" | "fast"))
}

fn custom_model_example(provider: ProviderId) -> &'static str {
    match provider {
        ProviderId::Claude => "claude-opus-5-5",
        ProviderId::Codex => "gpt-6.2-sol",
        ProviderId::Gemini => "gemini-2.5-pro",
        ProviderId::Antigravity => "gemini-4-neon",
    }
}

fn provider_is_ready(ai: &AiBuilder, provider: ProviderId, status: &Status) -> bool {
    let i = provider.index();
    let has_key = ai.api_key_stored[i] || (ai.config_loaded && env_api_key(provider).is_some());
    (status.path.is_some() && status.signed_in != Some(false)) || has_key
}

fn provider_status_subtitle(ai: &AiBuilder, provider: ProviderId, status: &Status, ui: &Ui) -> (String, Color32) {
    let i = provider.index();
    let has_key = ai.api_key_stored[i] || (ai.config_loaded && env_api_key(provider).is_some());
    if !status.looked && !has_key {
        (t!("build-ai-badge-checking"), color(ui, Tone::FormTextMuted))
    } else if status.path.is_some() && status.signed_in == Some(true) {
        let text = if !status.plan.is_empty() {
            t!("build-ai-authenticated-plan", plan = status.plan.as_str())
        } else if has_key {
            t!("build-ai-badge-cli-api-ready")
        } else {
            t!("build-ai-badge-cli-signed-in")
        };
        (text, color(ui, Tone::Success))
    } else if has_key {
        (t!("build-ai-badge-api-ready"), color(ui, Tone::Success))
    } else if status.path.is_some() && status.signed_in == Some(false) {
        (t!("build-ai-badge-sign-in-needed"), color(ui, Tone::BuildStudioYellow))
    } else if status.path.is_some() {
        (t!("build-ai-badge-cli-installed"), color(ui, Tone::FormTextMuted))
    } else {
        (t!("build-ai-badge-not-set-up"), color(ui, Tone::FormTextMuted))
    }
}

/// Full-height native FullApp Settings page renderer (matches `Backend` and `In App Purchases` pixel for pixel).
pub fn settings_page(
    local: &mut LocalRun,
    ai: &mut AiBuilder,
    editor: &mut Editor,
    ui: &mut Ui,
    inner: Rect,
    x: f32,
    right: f32,
) {
    ensure_ready(ai, ui, true);

    kit::header(
        ui,
        x,
        &t!("build-setting-page-providers"),
        None,
        &t!("build-ai-providers-subtitle"),
    );
    kit::space(ui, 14.0);

    // FullApp-styled segmented tabs bar + right-aligned refresh pill
    draw_tab_bar(ai, ui, x, right, true);
    kit::space(ui, 14.0);

    let top = ui.cursor().top();
    let bottom = (inner.bottom() - 16.0).max(top + 240.0);
    let block = Rect::from_min_max(pos2(x, top), pos2(right, bottom));

    match ai.settings_tab {
        0 => {
            if block.width() >= 580.0 {
                providers_split_card(local, ai, editor, ui, block, true);
            } else {
                scroll_card_area(ui, block, "agents-providers-stacked-scroll", |ui, cx, cw| {
                    providers_stacked(local, ai, editor, ui, cx, cw, true);
                });
            }
        }
        1 => scroll_card_area(ui, block, "agents-chat-scroll", |ui, cx, cw| {
            chat_settings_body(ai, ui, cx, cw);
        }),
        2 => scroll_card_area(ui, block, "agents-prompts-scroll", |ui, cx, cw| {
            prompts_settings_body(ai, ui, cx, cw);
        }),
        3 => scroll_card_area(ui, block, "agents-advanced-scroll", |ui, cx, cw| {
            advanced_settings_body(ai, ui, cx, cw);
        }),
        _ => scroll_card_area(ui, block, "agents-perms-scroll", |ui, cx, cw| {
            permissions_body(ai, editor, ui, cx, cw);
        }),
    }

    add_provider_wizard_modal(ai, ui.ctx());
}

/// Embedded panel used inside `Preferences › Agents`, Home AI Setup modal, and `Pane::Provider` setup.
pub fn panel(
    local: &mut LocalRun,
    ai: &mut AiBuilder,
    editor: &mut Editor,
    ui: &mut Ui,
    project_context: bool,
) {
    ensure_ready(ai, ui, project_context);
    let left = ui.cursor().left();
    let width = ui.available_width().max(320.0);
    let right = left + width;

    draw_tab_bar(ai, ui, left, right, project_context);
    kit::space(ui, 12.0);

    let top = ui.cursor().top();
    let avail_h = ui.available_height().max(420.0);

    match ai.settings_tab {
        0 => {
            if width >= 540.0 {
                let card_h = avail_h.clamp(460.0, 620.0);
                let split = Rect::from_min_max(pos2(left, top), pos2(right, top + card_h));
                ui.allocate_rect(split, Sense::hover());
                providers_split_card(local, ai, editor, ui, split, project_context);
            } else {
                providers_stacked(local, ai, editor, ui, left, width, project_context);
            }
        }
        1 => {
            chat_settings_body(ai, ui, left, width);
        }
        2 => {
            prompts_settings_body(ai, ui, left, width);
        }
        3 => {
            advanced_settings_body(ai, ui, left, width);
        }
        _ => {
            permissions_body(ai, editor, ui, left, width);
        }
    }

    add_provider_wizard_modal(ai, ui.ctx());
}

fn ensure_ready(ai: &mut AiBuilder, ui: &Ui, project_context: bool) {
    let ctx = ui.ctx().clone();
    if !ai.checked {
        check_all(ai, &ctx);
    }
    for provider in ALL_PROVIDERS {
        ai.ensure_api_key_loaded(provider);
    }
    if ai.inspect_provider >= ALL_PROVIDERS.len() {
        ai.inspect_provider = ai.sel.min(ALL_PROVIDERS.len() - 1);
    }
    if !project_context && ai.settings_tab > 3 {
        ai.settings_tab = 0;
    }
}

fn draw_tab_bar(ai: &mut AiBuilder, ui: &mut Ui, x: f32, right: f32, project_context: bool) {
    let ctx = ui.ctx().clone();
    let avail_w = (right - x).max(220.0);
    let row = kit::row(ui, 32.0);
    let tabs: &[(&str, usize)] = if project_context {
        &[
            ("build-ai-tab-providers", 0),
            ("build-ai-tab-chat", 1),
            ("build-ai-tab-prompts", 2),
            ("build-ai-tab-advanced", 3),
            ("build-ai-tab-permissions", 4),
        ]
    } else {
        &[
            ("build-ai-tab-providers", 0),
            ("build-ai-tab-chat", 1),
            ("build-ai-tab-prompts", 2),
            ("build-ai-tab-advanced", 3),
        ]
    };

    // Segmented pill strip in FullApp FormSurface / FormFieldEdge tokens
    let mut tab_widths = Vec::with_capacity(tabs.len());
    let mut total_w = 6.0;
    for &(key, _) in tabs {
        let lbl = fullapp_i18n::tr(&crate::LOCALE, key);
        let w = kit::width(ui, &lbl, kit::semibold(12.0)) + 24.0;
        tab_widths.push((lbl, w));
        total_w += w + 2.0;
    }
    if total_w > avail_w {
        let overhead = 6.0 + tabs.len() as f32 * 2.0;
        let inner_avail = (avail_w - overhead).max(120.0);
        let sum_w: f32 = tab_widths.iter().map(|(_, w)| *w).sum::<f32>().max(1.0);
        let scale = inner_avail / sum_w;
        total_w = 6.0;
        for (_, w) in &mut tab_widths {
            *w = (*w * scale).max(40.0);
            total_w += *w + 2.0;
        }
        total_w = total_w.min(avail_w);
    }
    let pill_rect = Rect::from_min_size(pos2(x, row.top()), vec2(total_w, 30.0));
    ui.painter().rect(
        pill_rect,
        7,
        color(ui, Tone::FormSurface),
        Stroke::new(1.0, color(ui, Tone::FormFieldEdge)),
        StrokeKind::Inside,
    );
    let mut tx = pill_rect.left() + 3.0;
    for (i, (lbl, w)) in tab_widths.into_iter().enumerate() {
        let tab_idx = tabs[i].1;
        let active = ai.settings_tab == tab_idx;
        let r = Rect::from_min_size(pos2(tx, pill_rect.top() + 3.0), vec2(w, 24.0));
        let resp = ui.interact(r, Id::new(("ai-settings-tab", tab_idx)), Sense::click());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if active {
            ui.painter().rect_filled(r, 5, color(ui, Tone::FormHover));
            ui.painter().rect_stroke(r, 5, Stroke::new(1.0, color(ui, Tone::FormChipEdge)), StrokeKind::Inside);
        } else if resp.hovered() {
            ui.painter()
                .rect_filled(r, 5, color(ui, Tone::FormHover).gamma_multiply(0.55));
        }
        let ink = color(ui, if active { Tone::FormText } else { Tone::FormTextMuted });
        let font = if active { kit::semibold(12.0) } else { kit::regular(12.0) };
        let clip = ui.clip_rect().intersect(r.shrink2(vec2(3.0, 0.0)));
        if clip.is_positive() {
            let g = ui.painter().layout_no_wrap(lbl, font, ink);
            let pos = pos2(
                (r.center().x - g.size().x / 2.0).max(r.left() + 4.0),
                r.center().y - g.size().y / 2.0,
            );
            ui.painter().with_clip_rect(clip).galley(pos, g, ink);
        }
        if resp.clicked() {
            ai.settings_tab = tab_idx;
        }
        tx += w + 2.0;
    }

    // Right-aligned refresh status chip (wraps cleanly to a second row on narrow panels)
    let checking = *ai.checking.lock().unwrap();
    let checked_label = if checking {
        t!("build-ai-checking")
    } else if let Some(at) = *ai.checked_at.lock().unwrap() {
        let secs = at.elapsed().as_secs();
        if secs < 10 {
            t!("build-ai-checked-now")
        } else if secs < 60 {
            t!("build-ai-checked-secs", secs = secs)
        } else {
            t!("build-ai-checked-mins", mins = secs / 60)
        }
    } else {
        t!("build-ai-check-again")
    };
    let chip_w = (kit::width(ui, &checked_label, kit::regular(11.5)) + 34.0).min(avail_w);
    let chip_rect = if pill_rect.right() + 10.0 + chip_w <= right {
        Rect::from_min_size(pos2(right - chip_w, row.top() + 2.0), vec2(chip_w, 26.0))
    } else {
        kit::space(ui, 6.0);
        let row2 = kit::row(ui, 26.0);
        Rect::from_min_size(pos2(x, row2.top()), vec2(chip_w, 26.0))
    };
    let refresh_resp = kit::button_look(
        ui,
        chip_rect,
        kit::icon::REFRESH_CW,
        &checked_label,
        Id::new("ai-refresh-providers"),
        !checking,
        kit::regular(11.5),
        kit::ButtonLook::outlined(),
    );
    if refresh_resp.clicked() {
        check_all(ai, &ctx);
    }
}

fn scroll_card_area(ui: &mut Ui, area: Rect, salt: &str, body: impl FnOnce(&mut Ui, f32, f32)) {
    let clip = ui.clip_rect().intersect(area);
    if !clip.is_positive() {
        return;
    }
    ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
        ui.set_clip_rect(clip);
        egui::ScrollArea::vertical()
            .id_salt(salt)
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                let w = (area.width() - 16.0).max(280.0);
                ui.set_width(w);
                body(ui, area.left(), w);
                kit::space(ui, 20.0);
            });
    });
}

fn providers_split_card(
    local: &mut LocalRun,
    ai: &mut AiBuilder,
    editor: &mut Editor,
    ui: &mut Ui,
    block: Rect,
    project_context: bool,
) {
    let ctx = ui.ctx().clone();
    let statuses = ai.status.lock().unwrap().clone();
    let dir = project_dir(local, editor);
    let mut do_test: Option<ProviderId> = None;

    // Exact same outer card & vertical divider as `Backend` and `In App Purchases`
    kit::filled_card(ui, block);
    let list_width = LIST_WIDTH.min((block.width() * 0.36).max(216.0));
    let divider = block.left() + list_width;
    ui.painter()
        .vline(divider, block.y_range(), Stroke::new(1.0, color(ui, Tone::FormCardEdge)));

    let list_rect = Rect::from_min_max(pos2(block.left() + 1.0, block.top() + 1.0), pos2(divider - 1.0, block.bottom() - 1.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(list_rect), |ui| {
        ui.set_clip_rect(ui.clip_rect().intersect(list_rect));
        egui::ScrollArea::vertical()
            .id_salt("ai-provider-list-scroll")
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                ui.set_width(list_rect.width());
                provider_list(ai, &statuses, ui, list_rect.left(), list_rect.width());
            });
    });

    let detail_x = divider + 20.0;
    let detail_right = block.right() - 12.0;
    let detail_rect = Rect::from_min_max(pos2(detail_x, block.top() + 1.0), pos2(detail_right, block.bottom() - 1.0));
    let visible = ai.config.visible_providers();
    let inspected_opt = {
        let cur = ProviderId::from_index(ai.inspect_provider);
        if visible.contains(&cur) {
            Some(cur)
        } else if let Some(&first) = visible.first() {
            ai.inspect_provider = first.index();
            Some(first)
        } else {
            None
        }
    };
    ui.scope_builder(egui::UiBuilder::new().max_rect(detail_rect), |ui| {
        ui.set_clip_rect(ui.clip_rect().intersect(detail_rect));
        if let Some(inspected) = inspected_opt {
            egui::ScrollArea::vertical()
                .id_salt(("ai-provider-detail", inspected.key()))
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                    let w = (detail_rect.width() - 16.0).max(220.0);
                    ui.set_width(w);
                    kit::space(ui, 18.0);
                    provider_detail(
                        ai,
                        &statuses[inspected.index()],
                        inspected,
                        &dir,
                        project_context,
                        detail_x,
                        detail_x + w,
                        &mut do_test,
                        ui,
                    );
                    kit::space(ui, 36.0);
                });
        } else {
            let msg = t!("build-ai-no-visible-providers");
            kit::paragraph(
                ui,
                pos2(detail_x, detail_rect.top() + 28.0),
                &msg,
                kit::regular(12.5),
                color(ui, Tone::FormTextMuted),
                (detail_rect.width() - 16.0).max(160.0),
                18.0,
            );
        }
    });

    if let Some(provider) = do_test {
        test_provider(ai, provider, &ctx);
    }
}

fn providers_stacked(
    local: &mut LocalRun,
    ai: &mut AiBuilder,
    editor: &mut Editor,
    ui: &mut Ui,
    x: f32,
    width: f32,
    project_context: bool,
) {
    let ctx = ui.ctx().clone();
    let statuses = ai.status.lock().unwrap().clone();
    let dir = project_dir(local, editor);
    let mut do_test: Option<ProviderId> = None;

    let visible = ai.config.visible_providers();
    let list_h = visible.len().max(1) as f32 * LIST_ROW + 62.0;
    let list_r = kit::row(ui, list_h);
    let list_rect = Rect::from_min_size(pos2(x, list_r.top()), vec2(width, list_h));
    kit::filled_card(ui, list_rect);
    ui.scope_builder(egui::UiBuilder::new().max_rect(list_rect), |ui| {
        ui.set_clip_rect(ui.clip_rect().intersect(list_rect));
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        provider_list(ai, &statuses, ui, list_rect.left(), list_rect.width());
    });
    kit::space(ui, 14.0);
    let cur = ProviderId::from_index(ai.inspect_provider);
    let inspected_opt = if visible.contains(&cur) {
        Some(cur)
    } else if let Some(&first) = visible.first() {
        ai.inspect_provider = first.index();
        Some(first)
    } else {
        None
    };
    if let Some(inspected) = inspected_opt {
        provider_detail(
            ai,
            &statuses[inspected.index()],
            inspected,
            &dir,
            project_context,
            x,
            x + width,
            &mut do_test,
            ui,
        );
    }
    if let Some(provider) = do_test {
        test_provider(ai, provider, &ctx);
    }
}

fn provider_list(ai: &mut AiBuilder, statuses: &[Status], ui: &mut Ui, left: f32, width: f32) {
    let visible = ai.config.visible_providers();
    kit::space(ui, 8.0);
    if visible.is_empty() {
        let msg = t!("build-ai-no-visible-providers");
        let h = kit::paragraph_height(ui, &msg, kit::regular(11.5), (width - 28.0).max(100.0), 16.0).max(20.0);
        let r = kit::row(ui, h + 16.0);
        kit::paragraph(
            ui,
            pos2(left + 14.0, r.top() + 8.0),
            &msg,
            kit::regular(11.5),
            color(ui, Tone::FormTextMuted),
            (width - 28.0).max(100.0),
            16.0,
        );
    }
    for (row_idx, provider) in visible.iter().copied().enumerate() {
        let i = provider.index();
        let pcfg = ai.config.provider(provider);
        let enabled = pcfg.enabled;
        let is_active = ai.sel == i;
        let is_inspected = ai.inspect_provider == i;
        let (subtitle, sub_color) = provider_status_subtitle(ai, provider, &statuses[i], ui);
        let ver = compact_version(&statuses[i].version);

        let slot = kit::row(ui, LIST_ROW);
        let rect = Rect::from_min_size(pos2(left + 10.0, slot.top()), vec2((width - 20.0).max(120.0), LIST_ROW));
        let track = Rect::from_min_size(pos2(rect.right() - 10.0 - 30.0, rect.center().y - 8.5), vec2(30.0, 17.0));
        // Non-overlapping hit rects: row click never intercepts the enable switch.
        let row_hit = Rect::from_min_max(rect.left_top(), pos2((track.left() - 6.0).max(rect.left() + 40.0), rect.bottom()));
        let row = ui.interact(row_hit, Id::new(("ai-provider-row", provider.key())), Sense::click());
        let switch = ui.interact(track.expand(3.0), Id::new(("ai-provider-enable", provider.key())), Sense::click());

        if switch.clicked() {
            let next = !enabled;
            ai.config.set_enabled(provider, next);
            if !next && ai.sel == i {
                if let Some(other) = ai
                    .config
                    .enabled_providers()
                    .into_iter()
                    .find(|&p| p != provider)
                {
                    ai.select_provider(other);
                } else {
                    ai.save_config();
                }
            } else if next && !ai.config.enabled_providers().iter().any(|&p| p != provider) {
                ai.select_provider(provider);
            } else {
                ai.save_config();
            }
            ai.inspect_provider = i;
        } else if row.clicked() {
            ai.inspect_provider = i;
        }
        if switch.hovered() || row.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }

        if is_inspected || row.hovered() {
            let bg = Rect::from_min_max(pos2(rect.left(), rect.top() + 2.0), pos2(rect.right(), rect.bottom() - 2.0));
            let tint = if is_inspected {
                color(ui, Tone::FormHover)
            } else {
                color(ui, Tone::FormHover).gamma_multiply(0.55)
            };
            ui.painter().rect_filled(bg, 7, tint);
        }
        if row_idx > 0 {
            ui.painter().hline(
                (rect.left() + 8.0)..=(rect.right() - 8.0),
                rect.top(),
                Stroke::new(1.0, color(ui, Tone::FormRule)),
            );
        }

        // Crisp 18x18 brand SVG logo (same position/scale as Backend & In App Purchases)
        let logo_rect = Rect::from_center_size(pos2(rect.left() + 18.0 + LOGO / 2.0, rect.top() + 21.0), vec2(LOGO, LOGO));
        logo(ui, provider, logo_rect);
        if is_active {
            let dot_col = parse_hex_color(&pcfg.resolved_accent_hex(provider), color(ui, Tone::FormAccent));
            ui.painter().circle_filled(
                pos2(rect.left() + 9.0, rect.top() + 21.0),
                3.0,
                dot_col,
            );
        }

        let tx = logo_rect.right() + 10.0;
        let text_right = (track.left() - 10.0).max(tx + 50.0);
        let text_width = (text_right - tx).max(50.0);
        let name = pcfg.resolved_short_name(provider);
        let name_col = color(ui, if enabled { Tone::FormText } else { Tone::FormTextMuted });
        let name_clip = ui.clip_rect().intersect(Rect::from_min_max(pos2(tx, rect.top() + 6.0), pos2(text_right, rect.top() + 34.0)));
        if name_clip.is_positive() {
            let name_g = ui.painter().layout_no_wrap(name, kit::semibold(12.5), name_col);
            let name_right = tx + name_g.size().x;
            ui.painter().with_clip_rect(name_clip).galley(pos2(tx, rect.top() + 21.0 - name_g.size().y / 2.0), name_g, name_col);
            if !ver.is_empty() && name_right + 42.0 < text_right {
                let ver_col = color(ui, Tone::FormTextMuted);
                let ver_g = ui.painter().layout_no_wrap(ver, kit::regular(10.5), ver_col);
                ui.painter().with_clip_rect(name_clip).galley(pos2(name_right + 6.0, rect.top() + 21.0 - ver_g.size().y / 2.0), ver_g, ver_col);
            }
        }
        let sub_col = if enabled { sub_color } else { color(ui, Tone::FormTextMuted) };
        let sub = kit::wrapped(ui, &subtitle, kit::regular(11.0), sub_col, text_width);
        let sub_clip = ui.clip_rect().intersect(Rect::from_min_size(pos2(tx, rect.top() + 33.0), vec2(text_width, 30.0)));
        if sub_clip.is_positive() {
            ui.painter()
                .with_clip_rect(sub_clip)
                .galley(pos2(tx, rect.top() + 33.0), sub, sub_col);
        }

        kit::switch(ui, track, enabled);
    }

    // "+ Add provider" button below the 4 rows (exact same horizontal bounds as provider rows)
    kit::space(ui, 6.0);
    let rule_r = kit::row(ui, 1.0);
    ui.painter().hline(
        (left + 18.0)..=(left + width - 18.0),
        rule_r.center().y,
        Stroke::new(1.0, color(ui, Tone::FormRule)),
    );
    kit::space(ui, 8.0);
    let add_slot = kit::row(ui, 32.0);
    let add_rect = Rect::from_min_size(pos2(left + 10.0, add_slot.top()), vec2((width - 20.0).max(100.0), 32.0));
    if kit::button_look(
        ui,
        add_rect,
        kit::icon::PLUS,
        &t!("build-ai-add-provider"),
        Id::new("ai-add-provider-btn"),
        true,
        kit::regular(12.0),
        kit::ButtonLook::outlined(),
    )
    .clicked()
    {
        let initial = ALL_PROVIDERS
            .iter()
            .copied()
            .find(|&p| ai.config.is_removed(p))
            .unwrap_or_else(|| ProviderId::from_index(ai.inspect_provider));
        ai.add_wizard = Some(AddProviderWizard::open_for(initial, &ai.config));
    }
    kit::space(ui, 10.0);
}

fn section_rule(ui: &mut Ui, x: f32, right: f32) {
    kit::space(ui, 16.0);
    let r = kit::row(ui, 1.0);
    ui.painter()
        .hline(x..=right, r.center().y, Stroke::new(1.0, color(ui, Tone::FormRule)));
    kit::space(ui, 16.0);
}

fn section_title(ui: &mut Ui, x: f32, title: &str, subtitle: Option<&str>, width: f32) {
    let r = kit::row(ui, 20.0);
    kit::text_at(ui, x, r.center().y, title, kit::semibold(13.5), color(ui, Tone::FormText));
    if let Some(sub) = subtitle {
        kit::space(ui, 3.0);
        let h = kit::paragraph_height(ui, sub, kit::regular(11.5), width, 16.0).max(16.0);
        let sr = kit::row(ui, h);
        kit::paragraph(ui, pos2(x, sr.top()), sub, kit::regular(11.5), color(ui, Tone::FormTextMuted), width, 16.0);
    }
    kit::space(ui, 10.0);
}

#[allow(clippy::too_many_arguments)]
fn setting_field_row(
    ui: &mut Ui,
    x: f32,
    right: f32,
    id: Id,
    label: &str,
    desc: &str,
    value: &mut String,
    hint: &str,
    password: bool,
) -> bool {
    let total_w = (right - x).max(220.0);
    let field_w = (total_w * 0.44).clamp(140.0, 260.0);
    let left_w = (total_w - field_w - 16.0).max(96.0);
    let label_h = kit::paragraph_height(ui, label, kit::semibold(12.0), left_w, 16.0).max(16.0);
    let desc_h = kit::paragraph_height(ui, desc, kit::regular(11.0), left_w, 15.0).max(15.0);
    let row_h = (label_h + 3.0 + desc_h).max(kit::FIELD + 4.0);
    let r = kit::row(ui, row_h);
    kit::paragraph(
        ui,
        pos2(x, r.top() + 1.0),
        label,
        kit::semibold(12.0),
        color(ui, Tone::FormText),
        left_w,
        16.0,
    );
    kit::paragraph(
        ui,
        pos2(x, r.top() + label_h + 4.0),
        desc,
        kit::regular(11.0),
        color(ui, Tone::FormTextMuted),
        left_w,
        15.0,
    );
    let field_rect = Rect::from_min_size(pos2(right - field_w, r.center().y - kit::FIELD / 2.0), vec2(field_w, kit::FIELD));
    let focused = ui.memory(|m| m.has_focus(id));
    kit::field_frame(ui, field_rect, focused, kit::Border::Normal);
    let resp = kit::line_edit(ui, field_rect, id, value, Some(hint), (10, 10), password);
    kit::space(ui, 10.0);
    resp.changed()
}

#[allow(clippy::too_many_arguments)]
fn setting_select_row(
    ui: &mut Ui,
    x: f32,
    right: f32,
    id: Id,
    label: &str,
    desc: &str,
    current: usize,
    options: &[&str],
) -> Option<usize> {
    let total_w = (right - x).max(220.0);
    let field_w = (total_w * 0.44).clamp(140.0, 260.0);
    let left_w = (total_w - field_w - 16.0).max(96.0);
    let label_h = kit::paragraph_height(ui, label, kit::semibold(12.5), left_w, 16.0).max(16.0);
    let desc_h = kit::paragraph_height(ui, desc, kit::regular(11.0), left_w, 15.0).max(15.0);
    let row_h = (label_h + 3.0 + desc_h).max(kit::FIELD + 4.0);
    let r = kit::row(ui, row_h);
    kit::paragraph(
        ui,
        pos2(x, r.top() + 1.0),
        label,
        kit::semibold(12.5),
        color(ui, Tone::FormText),
        left_w,
        16.0,
    );
    kit::paragraph(
        ui,
        pos2(x, r.top() + label_h + 4.0),
        desc,
        kit::regular(11.0),
        color(ui, Tone::FormTextMuted),
        left_w,
        15.0,
    );
    let box_rect = Rect::from_min_size(pos2(right - field_w, r.center().y - kit::FIELD / 2.0), vec2(field_w, kit::FIELD));
    let picked = kit::select_with(ui, box_rect, id, Some(current), options, "", kit::SelectStyle::APP_SETTINGS);
    kit::space(ui, 8.0);
    picked
}

#[allow(clippy::too_many_arguments)]
fn provider_detail(
    ai: &mut AiBuilder,
    status: &Status,
    provider: ProviderId,
    dir: &Path,
    project_context: bool,
    x: f32,
    right: f32,
    do_test: &mut Option<ProviderId>,
    ui: &mut Ui,
) {
    let i = provider.index();
    let cli = provider.cli();
    let is_active = ai.sel == i;
    let w = (right - x).max(240.0);
    let mut cfg_changed = false;

    // 1. Header row: Logo + Name + Version + Active pill / Set as active button
    let head = kit::row(ui, 32.0);
    let logo_r = Rect::from_center_size(pos2(x + 11.0, head.center().y), vec2(22.0, 22.0));
    logo(ui, provider, logo_r);
    let action_w = if is_active {
        kit::width(ui, &t!("build-ai-active"), kit::semibold(11.0)) + 20.0
    } else {
        kit::width(ui, &t!("build-ai-set-active-provider"), kit::semibold(12.0)) + 24.0
    };
    let title_x = logo_r.right() + 10.0;
    let title_right = (right - action_w - 10.0).max(title_x + 60.0);
    let title_clip = ui.clip_rect().intersect(Rect::from_min_max(pos2(title_x, head.top()), pos2(title_right, head.bottom())));
    let name = ai.config.provider(provider).resolved_display_name(provider);
    let ver = compact_version(&status.version);
    if title_clip.is_positive() {
        let name_col = color(ui, Tone::FormText);
        let name_g = ui.painter().layout_no_wrap(name, kit::bold(15.5), name_col);
        let name_right = title_x + name_g.size().x;
        ui.painter().with_clip_rect(title_clip).galley(pos2(title_x, head.center().y - name_g.size().y / 2.0), name_g, name_col);
        if !ver.is_empty() && name_right + 16.0 < title_right {
            let ver_col = color(ui, Tone::FormTextMuted);
            let ver_g = ui.painter().layout_no_wrap(ver, kit::regular(11.5), ver_col);
            ui.painter().with_clip_rect(title_clip).galley(pos2(name_right + 8.0, head.center().y + 0.5 - ver_g.size().y / 2.0), ver_g, ver_col);
        }
    }
    if is_active {
        let lbl = t!("build-ai-active");
        let pr = Rect::from_min_size(pos2(right - action_w, head.center().y - 12.0), vec2(action_w, 24.0));
        let pill_col = color(
            ui,
            if provider_is_ready(ai, provider, status) {
                Tone::Success
            } else {
                Tone::BuildStudioYellow
            },
        );
        ui.painter().rect(
            pr,
            12,
            pill_col.gamma_multiply(0.14),
            Stroke::new(1.0, pill_col.gamma_multiply(0.45)),
            StrokeKind::Inside,
        );
        kit::text(ui, pr.center(), Align2::CENTER_CENTER, &lbl, kit::semibold(11.0), pill_col);
    } else {
        let lbl = t!("build-ai-set-active-provider");
        let br = Rect::from_min_size(pos2(right - action_w, head.center().y - 15.0), vec2(action_w, 30.0));
        if kit::primary_button(ui, br, '\0', &lbl, Id::new(("ai-set-active", i)), true).clicked() {
            ai.config.set_enabled(provider, true);
            ai.select_provider(provider);
        }
    }

    kit::space(ui, 8.0);

    // Status line (wraps cleanly if long)
    let (status_line, status_col) = provider_status_subtitle(ai, provider, status, ui);
    let st_lbl = format!("{}:", t!("build-ai-status-heading"));
    let st_w = kit::width(ui, &st_lbl, kit::semibold(11.5));
    let val_x = x + st_w + 6.0;
    let val_w = (right - val_x).max(110.0);
    let st_h = kit::paragraph_height(ui, &status_line, kit::regular(12.0), val_w, 16.0).max(18.0);
    let sr = kit::row(ui, st_h);
    kit::text_at(ui, x, sr.top() + 9.0, &st_lbl, kit::semibold(11.5), color(ui, Tone::FormTextMuted));
    kit::paragraph(ui, pos2(val_x, sr.top() + 1.0), &status_line, kit::regular(12.0), status_col, val_w, 16.0);

    kit::space(ui, 10.0);

    // Action buttons row (wraps onto a second line cleanly when narrow)
    let mut act_row = kit::row(ui, 30.0);
    let mut bx = x;
    let place_btn = |ui: &mut Ui, act_row: &mut Rect, bx: &mut f32, bw: f32| -> Rect {
        let bw = bw.min(w);
        if *bx > x && *bx + bw > right {
            kit::space(ui, 6.0);
            *act_row = kit::row(ui, 30.0);
            *bx = x;
        }
        let r = Rect::from_min_size(pos2(*bx, act_row.top()), vec2(bw, 30.0));
        *bx = r.right() + 6.0;
        r
    };

    let test_lbl = if status.testing { t!("build-ai-testing") } else { t!("build-ai-test-connection") };
    let test_w = kit::width(ui, &test_lbl, kit::regular(12.0)) + 20.0;
    let test_r = place_btn(ui, &mut act_row, &mut bx, test_w);
    if kit::button_look(
        ui,
        test_r,
        '\0',
        &test_lbl,
        Id::new(("ai-test-conn", i)),
        !status.testing,
        kit::regular(12.0),
        kit::ButtonLook::outlined(),
    )
    .clicked()
    {
        *do_test = Some(provider);
    }

    if status.path.is_none() {
        let inst_lbl = t!("build-ai-install-cli", agent = cli.name());
        let iw = kit::width(ui, &inst_lbl, kit::regular(12.0)) + 18.0;
        let ir = place_btn(ui, &mut act_row, &mut bx, iw);
        if kit::button_look(ui, ir, '\0', &inst_lbl, Id::new(("ai-install", i)), true, kit::regular(12.0), kit::ButtonLook::outlined()).clicked() {
            in_terminal(dir, cli.install());
        }
    } else {
        let (cmd, _) = cli.sign_in();
        let sign_lbl = t!("build-ai-sign-in-to", agent = cli.name());
        let sw = kit::width(ui, &sign_lbl, kit::regular(12.0)) + 18.0;
        let sr_btn = place_btn(ui, &mut act_row, &mut bx, sw);
        if kit::button_look(ui, sr_btn, '\0', &sign_lbl, Id::new(("ai-signin", i)), true, kit::regular(12.0), kit::ButtonLook::outlined()).clicked() {
            in_terminal(dir, cmd);
        }
    }

    let web_lbl = t!("build-ai-open-website");
    let ww = kit::width(ui, &web_lbl, kit::regular(12.0)) + 18.0;
    let wr = place_btn(ui, &mut act_row, &mut bx, ww);
    if kit::button_look(ui, wr, '\0', &web_lbl, Id::new(("ai-web", i)), true, kit::regular(12.0), kit::ButtonLook::outlined()).clicked() {
        ui.ctx().open_url(egui::OpenUrl::new_tab(cli.docs()));
    }

    let rm_lbl = t!("build-ai-remove-provider");
    let rm_w = kit::width(ui, &rm_lbl, kit::regular(12.0)) + 40.0;
    let rm_r = place_btn(ui, &mut act_row, &mut bx, rm_w);
    if kit::button_look(
        ui,
        rm_r,
        kit::icon::TRASH,
        &rm_lbl,
        Id::new(("ai-remove-provider", i)),
        true,
        kit::regular(12.0),
        kit::ButtonLook::outlined(),
    )
    .clicked()
    {
        clear_api_key(provider);
        ai.api_key_drafts[i].clear();
        ai.api_key_stored[i] = false;
        ai.api_key_feedback[i] = None;
        ai.status.lock().unwrap()[i].api_key = None;
        ai.config.remove_provider(provider);
        ai.sel = ai.config.active.index();
        if let Some(first) = ai.config.visible_providers().into_iter().next() {
            ai.inspect_provider = first.index();
        }
        ai.save_config();
        return;
    }

    if provider == ProviderId::Gemini && project_context && status.path.is_some() {
        if gemini_trusts(dir) {
            let lbl = t!("build-ai-folder-trusted");
            let tw = kit::width(ui, &lbl, kit::regular(11.5)) + 8.0;
            let tr = place_btn(ui, &mut act_row, &mut bx, tw);
            kit::text_at(ui, tr.left() + 4.0, tr.center().y, &lbl, kit::regular(11.5), color(ui, Tone::Success));
        } else {
            let tr_lbl = t!("build-ai-trust-this-folder");
            let tw = kit::width(ui, &tr_lbl, kit::regular(12.0)) + 18.0;
            let tr = place_btn(ui, &mut act_row, &mut bx, tw);
            if kit::button_look(ui, tr, '\0', &tr_lbl, Id::new("ai-trust-gemini"), true, kit::regular(12.0), kit::ButtonLook::outlined()).clicked() {
                let msg = match trust_for_gemini(dir) {
                    Ok(()) => t!("build-ai-gemini-trusted-this-project-folder"),
                    Err(e) => t!("build-ai-couldnt-trust-folder", error = e.to_string()),
                };
                ai.chat.lock().unwrap().push(line(Role::Info, msg));
            }
        }
    }

    if let Some((passed, msg)) = &status.test {
        kit::space(ui, 8.0);
        let col = if *passed { color(ui, Tone::Success) } else { color(ui, Tone::Error) };
        let full = format!("{} {msg}", if *passed { "✔" } else { "✗" });
        let h = kit::paragraph_height(ui, &full, kit::regular(11.5), w, 16.0).max(16.0);
        let tr = kit::row(ui, h);
        kit::paragraph(ui, pos2(x, tr.top()), &full, kit::regular(11.5), col, w, 16.0);
    }

    section_rule(ui, x, right);

    // 2. Identity: Display name + Accent color
    {
        let pcfg = ai.config.provider_mut(provider);
        if setting_field_row(
            ui,
            x,
            right,
            Id::new(("ai-display-name", i)),
            &t!("build-ai-display-name"),
            &t!("build-ai-wizard-label-desc"),
            &mut pcfg.display_name,
            provider.label(),
            false,
        ) {
            cfg_changed = true;
        }
        let ar = kit::row(ui, 28.0);
        kit::text_at(ui, x, ar.center().y, &t!("build-ai-accent-color"), kit::semibold(12.0), color(ui, Tone::FormText));
        let mut sx = right - 10.0;
        for &hex in ACCENT_PALETTE.iter().rev() {
            let col = parse_hex_color(hex, color(ui, Tone::FormAccent));
            let selected = pcfg.resolved_accent_hex(provider).eq_ignore_ascii_case(hex);
            let sw = Rect::from_center_size(pos2(sx, ar.center().y), vec2(20.0, 20.0));
            let resp = ui.interact(sw, Id::new(("ai-accent-swatch", i, hex)), Sense::click());
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if selected {
                ui.painter().circle_stroke(sw.center(), 9.0, Stroke::new(1.5, color(ui, Tone::FormText)));
            }
            ui.painter().circle_filled(sw.center(), 6.5, col);
            if resp.clicked() {
                pcfg.accent_color = Some(hex.to_string());
                cfg_changed = true;
            }
            sx -= 24.0;
        }
    }

    section_rule(ui, x, right);

    // 3. Runtime (Transport, Binary path, Config dir, Launch arguments)
    section_title(ui, x, &t!("build-ai-runtime-heading"), None, w);
    let tr_labels = [
        t!("build-ai-transport-auto"),
        t!("build-ai-transport-cli"),
        t!("build-ai-transport-api"),
    ];
    let tr_refs: Vec<&str> = tr_labels.iter().map(String::as_str).collect();
    let cur_tr = match ai.config.transport_for(provider) {
        Transport::Auto => 0,
        Transport::Cli => 1,
        Transport::Api => 2,
    };
    if let Some(picked) = setting_select_row(
        ui,
        x,
        right,
        Id::new(("ai-transport", i)),
        &t!("build-ai-transport"),
        &t!("build-ai-wizard-transport-desc"),
        cur_tr,
        &tr_refs,
    ) {
        ai.config.set_transport(provider, Transport::ALL[picked]);
        cfg_changed = true;
    }

    {
        let pcfg = ai.config.provider_mut(provider);
        let (cfg_env_name, cfg_dir_hint) = provider.config_dir_env();
        if setting_field_row(
            ui,
            x,
            right,
            Id::new(("ai-binary-path", i)),
            &t!("build-ai-binary-path"),
            &t!("build-ai-binary-path-desc"),
            &mut pcfg.binary_path,
            cli.bin(),
            false,
        ) {
            cfg_changed = true;
        }
        if setting_field_row(
            ui,
            x,
            right,
            Id::new(("ai-config-dir", i)),
            &t!("build-ai-config-dir-path", var = cfg_env_name),
            &t!("build-ai-config-dir-desc"),
            &mut pcfg.config_dir,
            cfg_dir_hint,
            false,
        ) {
            cfg_changed = true;
        }
        if setting_field_row(
            ui,
            x,
            right,
            Id::new(("ai-launch-args", i)),
            &t!("build-ai-launch-args"),
            &t!("build-ai-launch-args-desc"),
            &mut pcfg.launch_args,
            "--flag value",
            false,
        ) {
            cfg_changed = true;
        }
    }

    section_rule(ui, x, right);

    // 4. Environment (Keychain API Key + Custom Env Variables)
    let env_sub = t!("build-ai-api-key-help", env = provider.api_env_var());
    section_title(ui, x, &t!("build-ai-environment-heading"), Some(&env_sub), w);

    let key_lbl_row = kit::row(ui, 18.0);
    kit::text_at(ui, x, key_lbl_row.center().y, &t!("build-ai-api-key"), kit::semibold(12.0), color(ui, Tone::FormText));
    kit::space(ui, 5.0);

    let show_id = Id::new(("ai-api-key-show", i));
    let mut show_key = ui.ctx().data(|d| d.get_temp::<bool>(show_id)).unwrap_or(false);
    let show_lbl = if show_key { t!("build-ai-hide") } else { t!("build-ai-show") };
    let save_lbl = t!("build-ai-save-key");
    let clear_lbl = t!("build-ai-clear-key");
    let show_w = kit::width(ui, &show_lbl, kit::regular(12.0)) + 20.0;
    let save_w = kit::width(ui, &save_lbl, kit::semibold(12.0)) + 22.0;
    let clear_w = kit::width(ui, &clear_lbl, kit::regular(12.0)) + 20.0;
    let btns_total = show_w + 6.0 + save_w + if ai.api_key_stored[i] { 6.0 + clear_w } else { 0.0 };
    let single_row_key = w - btns_total - 8.0 >= 130.0;

    let key_row = kit::row(ui, kit::FIELD);
    let key_w = if single_row_key { w - btns_total - 6.0 } else { w };
    let key_rect = Rect::from_min_size(pos2(x, key_row.top()), vec2(key_w, kit::FIELD));
    let key_id = Id::new(("ai-api-key-input", i));
    kit::field_frame(ui, key_rect, ui.memory(|m| m.has_focus(key_id)), kit::Border::Normal);
    kit::line_edit(ui, key_rect, key_id, &mut ai.api_key_drafts[i], Some(provider.api_key_hint()), (10, 10), !show_key);

    let (btn_y, btn_x0) = if single_row_key {
        (key_row.top(), key_rect.right() + 6.0)
    } else {
        kit::space(ui, 6.0);
        let row2 = kit::row(ui, kit::FIELD);
        (row2.top(), x)
    };

    let show_rect = Rect::from_min_size(pos2(btn_x0, btn_y), vec2(show_w, kit::FIELD));
    if kit::button_look(ui, show_rect, '\0', &show_lbl, Id::new(("ai-key-vis", i)), true, kit::regular(12.0), kit::ButtonLook::outlined()).clicked() {
        show_key = !show_key;
        ui.ctx().data_mut(|d| d.insert_temp(show_id, show_key));
    }

    let can_save_key = !ai.api_key_drafts[i].trim().is_empty();
    let save_rect = Rect::from_min_size(pos2(show_rect.right() + 6.0, btn_y), vec2(save_w, kit::FIELD));
    if kit::primary_button(ui, save_rect, '\0', &save_lbl, Id::new(("ai-key-save", i)), can_save_key).clicked() {
        let draft = ai.api_key_drafts[i].trim().to_string();
        match save_api_key(provider, &draft) {
            Ok(()) => {
                ai.api_key_stored[i] = !draft.is_empty();
                ai.status.lock().unwrap()[i].api_key = (!draft.is_empty()).then_some(draft);
                ai.api_key_feedback[i] = Some((
                    true,
                    if ai.api_key_stored[i] {
                        t!("build-ai-api-key-saved")
                    } else {
                        t!("build-ai-api-key-cleared")
                    },
                ));
            }
            Err(err) => {
                ai.api_key_feedback[i] = Some((false, err));
            }
        }
    }

    if ai.api_key_stored[i] {
        let clr_rect = Rect::from_min_size(pos2(save_rect.right() + 6.0, btn_y), vec2(clear_w, kit::FIELD));
        if kit::button_look(ui, clr_rect, '\0', &clear_lbl, Id::new(("ai-key-clear", i)), true, kit::regular(12.0), kit::ButtonLook::outlined()).clicked() {
            clear_api_key(provider);
            ai.api_key_drafts[i].clear();
            ai.api_key_stored[i] = false;
            ai.status.lock().unwrap()[i].api_key = None;
            ai.api_key_feedback[i] = Some((true, t!("build-ai-api-key-cleared")));
        }
    }

    let env_present = ai.config_loaded && env_api_key(provider).is_some();
    if let Some((passed, msg)) = &ai.api_key_feedback[i] {
        kit::space(ui, 5.0);
        let fh = kit::paragraph_height(ui, msg, kit::regular(11.0), w, 15.0).max(16.0);
        let fr = kit::row(ui, fh);
        kit::paragraph(ui, pos2(x, fr.top()), msg, kit::regular(11.0), color(ui, if *passed { Tone::Success } else { Tone::BuildStudioYellow }), w, 15.0);
    } else if ai.api_key_stored[i] {
        kit::space(ui, 5.0);
        let msg = t!("build-ai-api-key-in-keychain");
        let fh = kit::paragraph_height(ui, &msg, kit::regular(11.0), w, 15.0).max(16.0);
        let fr = kit::row(ui, fh);
        kit::paragraph(ui, pos2(x, fr.top()), &msg, kit::regular(11.0), color(ui, Tone::Success), w, 15.0);
    } else if env_present {
        kit::space(ui, 5.0);
        let msg = t!("build-ai-api-key-from-env", env = provider.api_env_var());
        let fh = kit::paragraph_height(ui, &msg, kit::regular(11.0), w, 15.0).max(16.0);
        let fr = kit::row(ui, fh);
        kit::paragraph(ui, pos2(x, fr.top()), &msg, kit::regular(11.0), color(ui, Tone::Success), w, 15.0);
    }

    kit::space(ui, 12.0);
    // Custom environment variables
    {
        let pcfg = ai.config.provider_mut(provider);
        let add_lbl = t!("build-ai-add-variable");
        let aw = kit::width(ui, &add_lbl, kit::regular(11.5)) + 42.0;
        let desc = t!("build-ai-variables-desc");
        let left_w = (w - aw - 12.0).max(110.0);
        let desc_h = kit::paragraph_height(ui, &desc, kit::regular(11.0), left_w, 15.0).max(15.0);
        let vr = kit::row(ui, (18.0 + 3.0 + desc_h).max(30.0));
        kit::text_at(ui, x, vr.top() + 8.0, &t!("build-ai-variables"), kit::semibold(12.0), color(ui, Tone::FormText));
        kit::paragraph(ui, pos2(x, vr.top() + 20.0), &desc, kit::regular(11.0), color(ui, Tone::FormTextMuted), left_w, 15.0);
        let ar = Rect::from_min_size(pos2(right - aw, vr.center().y - 14.0), vec2(aw, 28.0));
        if kit::button_look(ui, ar, kit::icon::PLUS, &add_lbl, Id::new(("ai-add-var", i)), true, kit::regular(11.5), kit::ButtonLook::outlined()).clicked() {
            pcfg.env_vars.push((String::new(), String::new()));
            cfg_changed = true;
        }
        let mut remove_var = None;
        for (idx, (k, v)) in pcfg.env_vars.iter_mut().enumerate() {
            kit::space(ui, 6.0);
            let er = kit::row(ui, kit::FIELD);
            let kw = (w * 0.36).clamp(110.0, 170.0);
            let kr = Rect::from_min_size(pos2(x, er.top()), vec2(kw, kit::FIELD));
            let kid = Id::new(("ai-env-k", i, idx));
            kit::field_frame(ui, kr, ui.memory(|m| m.has_focus(kid)), kit::Border::Normal);
            if kit::line_edit(ui, kr, kid, k, Some("KEY"), (10, 8), false).changed() {
                cfg_changed = true;
            }
            kit::text(ui, pos2(kr.right() + 9.0, er.center().y), Align2::CENTER_CENTER, "=", kit::regular(12.0), color(ui, Tone::FormTextMuted));
            let vw = (right - (kr.right() + 18.0) - 34.0).max(80.0);
            let vr_in = Rect::from_min_size(pos2(kr.right() + 18.0, er.top()), vec2(vw, kit::FIELD));
            let vid = Id::new(("ai-env-v", i, idx));
            kit::field_frame(ui, vr_in, ui.memory(|m| m.has_focus(vid)), kit::Border::Normal);
            if kit::line_edit(ui, vr_in, vid, v, Some("value"), (10, 8), false).changed() {
                cfg_changed = true;
            }
            let dr = Rect::from_min_size(pos2(right - 28.0, er.top() + 2.0), vec2(28.0, 28.0));
            if kit::button_look(ui, dr, '\0', "×", Id::new(("ai-env-rm", i, idx)), true, kit::regular(13.0), kit::ButtonLook::outlined()).clicked() {
                remove_var = Some(idx);
            }
        }
        if let Some(idx) = remove_var {
            pcfg.env_vars.remove(idx);
            cfg_changed = true;
        }
    }

    section_rule(ui, x, right);

    // 5. Models section (T3 Code structure in FullApp native FormSurface / FormFieldEdge / kit::switch)
    section_title(ui, x, &t!("build-ai-models-heading"), Some(&t!("build-ai-models-desc")), w);

    let ordered = ai.config.provider(provider).ordered_models(provider, &status.models);
    let hidden_count = ordered.iter().filter(|m| ai.config.provider(provider).is_hidden(m)).count();
    let total_count = ordered.len();
    let all_hidden = total_count > 0 && hidden_count == total_count;

    // Filter + Disable all + Count row (wraps cleanly onto 2 rows when narrow)
    let count_lbl = t!("build-ai-models-count", total = total_count, hidden = hidden_count);
    let count_w = kit::width(ui, &count_lbl, kit::regular(11.5));
    let bulk_lbl = if all_hidden { t!("build-ai-enable-all") } else { t!("build-ai-disable-all") };
    let bulk_w = kit::width(ui, &bulk_lbl, kit::semibold(11.5)) + 16.0;
    let right_controls_w = bulk_w + 10.0 + count_w;
    let single_line_filter = w - right_controls_w - 12.0 >= 135.0;

    let frow = kit::row(ui, kit::FIELD);
    let filter_w = if single_line_filter {
        (w - right_controls_w - 12.0).min(240.0)
    } else {
        w
    };
    let filter_r = Rect::from_min_size(pos2(x, frow.top()), vec2(filter_w, kit::FIELD));
    let fid = Id::new(("ai-model-filter", i));
    kit::field_frame(ui, filter_r, ui.memory(|m| m.has_focus(fid)), kit::Border::Normal);
    kit::line_edit(ui, filter_r, fid, &mut ai.model_filter, Some(&t!("build-ai-filter-models")), (10, 10), false);

    let (bulk_r, count_x, count_y) = if single_line_filter {
        (
            Rect::from_min_size(pos2(right - count_w - bulk_w - 10.0, frow.center().y - 12.0), vec2(bulk_w, 24.0)),
            right - count_w,
            frow.center().y,
        )
    } else {
        kit::space(ui, 6.0);
        let row2 = kit::row(ui, 26.0);
        (
            Rect::from_min_size(pos2(x, row2.center().y - 12.0), vec2(bulk_w, 24.0)),
            (right - count_w).max(x + bulk_w + 8.0),
            row2.center().y,
        )
    };
    kit::text_at(ui, count_x, count_y, &count_lbl, kit::regular(11.5), color(ui, Tone::FormTextMuted));
    if kit::button_look(ui, bulk_r, '\0', &bulk_lbl, Id::new(("ai-bulk-models", i)), true, kit::regular(11.5), kit::ButtonLook::outlined()).clicked() {
        let pcfg = ai.config.provider_mut(provider);
        for slug in &ordered {
            pcfg.set_hidden(slug, !all_hidden);
        }
        cfg_changed = true;
    }

    kit::space(ui, 8.0);
    // Add custom model row
    let add_cm_lbl = t!("build-ai-add-custom-model");
    let add_cm_w = kit::width(ui, &add_cm_lbl, kit::regular(12.0)) + 44.0;
    let single_line_cm = w - add_cm_w - 8.0 >= 120.0;
    let cm_row = kit::row(ui, kit::FIELD);
    let cm_field_w = if single_line_cm { w - add_cm_w - 8.0 } else { w };
    let cm_rect = Rect::from_min_size(pos2(x, cm_row.top()), vec2(cm_field_w, kit::FIELD));
    let cm_id = Id::new(("ai-custom-model", i));
    kit::field_frame(ui, cm_rect, ui.memory(|m| m.has_focus(cm_id)), kit::Border::Normal);
    let cm_hint = t!("build-ai-custom-model-placeholder", example = custom_model_example(provider));
    let cm_resp = kit::line_edit(ui, cm_rect, cm_id, &mut ai.custom_model_draft, Some(&cm_hint), (10, 10), false);
    let cm_enter = cm_resp.lost_focus() && ui.input(|inp| inp.key_pressed(egui::Key::Enter));
    let add_cm_rect = if single_line_cm {
        Rect::from_min_size(pos2(right - add_cm_w, cm_row.top()), vec2(add_cm_w, kit::FIELD))
    } else {
        kit::space(ui, 6.0);
        let row2 = kit::row(ui, kit::FIELD);
        Rect::from_min_size(pos2(x, row2.top()), vec2(add_cm_w.min(w), kit::FIELD))
    };
    let add_cm_clicked = kit::button_look(
        ui,
        add_cm_rect,
        kit::icon::PLUS,
        &add_cm_lbl,
        Id::new(("ai-add-custom-model-btn", i)),
        !ai.custom_model_draft.trim().is_empty(),
        kit::regular(12.0),
        kit::ButtonLook::outlined(),
    )
    .clicked();
    if (add_cm_clicked || cm_enter) && !ai.custom_model_draft.trim().is_empty() {
        let slug = ai.custom_model_draft.trim().to_string();
        if ai.config.provider_mut(provider).add_custom_model(&slug) {
            ai.config.set_model(provider, &slug);
            ai.custom_model_draft.clear();
            cfg_changed = true;
        }
    }

    kit::space(ui, 10.0);

    // Default model row + visible models list inside a crisp FullApp surface frame
    let q = ai.model_filter.trim().to_ascii_lowercase();
    let current_model = ai.config.model_for(provider);
    let visible_models: Vec<String> = ordered
        .iter()
        .filter(|m| !ai.config.provider(provider).is_hidden(m))
        .filter(|m| q.is_empty() || m.to_ascii_lowercase().contains(&q))
        .cloned()
        .collect();
    let hidden_models: Vec<String> = ordered
        .iter()
        .filter(|m| ai.config.provider(provider).is_hidden(m))
        .filter(|m| q.is_empty() || m.to_ascii_lowercase().contains(&q))
        .cloned()
        .collect();

    // Default model pill
    let def_row = kit::row(ui, 30.0);
    let is_default = current_model.is_empty();
    let def_lbl = t!("build-ai-model-default");
    let def_w = kit::width(ui, &def_lbl, kit::semibold(11.5)) + 20.0;
    let def_r = Rect::from_min_size(pos2(x, def_row.top() + 2.0), vec2(def_w, 26.0));
    let def_resp = ui.interact(def_r, Id::new(("ai-default-model", i)), Sense::click());
    if def_resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    ui.painter().rect(
        def_r,
        6,
        if is_default { color(ui, Tone::FormAccent).gamma_multiply(0.14) } else if def_resp.hovered() { color(ui, Tone::FormHover) } else { color(ui, Tone::FormSurface) },
        Stroke::new(1.0, color(ui, if is_default { Tone::FormAccent } else { Tone::FormFieldEdge })),
        StrokeKind::Inside,
    );
    kit::text(
        ui,
        def_r.center(),
        Align2::CENTER_CENTER,
        &def_lbl,
        if is_default { kit::semibold(11.5) } else { kit::regular(11.5) },
        color(ui, if is_default { Tone::FormAccent } else { Tone::FormText }),
    );
    if def_resp.clicked() && !is_default {
        ai.config.set_model(provider, "");
        cfg_changed = true;
    }
    if !current_model.is_empty() {
        let act_lbl = t!("build-ai-model-active", model = current_model.as_str());
        let act_x = def_r.right() + 10.0;
        let act_clip = ui.clip_rect().intersect(Rect::from_min_max(pos2(act_x, def_row.top()), pos2(right, def_row.bottom())));
        if act_clip.is_positive() {
            let col = color(ui, Tone::FormAccent);
            let g = ui.painter().layout_no_wrap(act_lbl, kit::regular(11.5), col);
            ui.painter().with_clip_rect(act_clip).galley(pos2(act_x, def_row.center().y - g.size().y / 2.0), g, col);
        }
    }

    kit::space(ui, 6.0);

    // Visible models rows
    let vis_len = visible_models.len();
    for (idx, slug) in visible_models.iter().enumerate() {
        let is_fav = ai.config.provider(provider).is_favorite(slug);
        let is_custom = ai.config.provider(provider).is_custom(slug);
        let is_selected = current_model == *slug;
        let mr = kit::row(ui, 36.0);
        let row_rect = Rect::from_min_max(pos2(x, mr.top()), pos2(right, mr.bottom()));

        // Precompute non-overlapping control rects so row click never steals star / reorder / switch clicks.
        let star_r = Rect::from_center_size(pos2(x + 14.0, mr.center().y), vec2(22.0, 22.0));
        let sw_rect = Rect::from_min_size(pos2(right - 36.0, mr.center().y - 8.5), vec2(30.0, 17.0));
        let mut rx = sw_rect.left() - 8.0;
        let del_r = if is_custom {
            let r = Rect::from_center_size(pos2(rx - 10.0, mr.center().y), vec2(20.0, 20.0));
            rx -= 24.0;
            Some(r)
        } else {
            None
        };
        let down_r = Rect::from_center_size(pos2(rx - 10.0, mr.center().y), vec2(20.0, 20.0));
        rx -= 22.0;
        let up_r = Rect::from_center_size(pos2(rx - 10.0, mr.center().y), vec2(20.0, 20.0));
        let controls_left = (up_r.left() - 6.0).max(x + 64.0);

        let row_hit = Rect::from_min_max(pos2(star_r.right() + 2.0, mr.top()), pos2(controls_left, mr.bottom()));
        let row_resp = ui.interact(row_hit, Id::new(("ai-model-row", i, slug)), Sense::click());
        let star_resp = ui.interact(star_r, Id::new(("ai-model-star", i, slug)), Sense::click());
        let sw_resp = ui.interact(sw_rect.expand(3.0), Id::new(("ai-model-vis-sw", i, slug)), Sense::click());
        let del_resp = del_r.map(|r| ui.interact(r, Id::new(("ai-model-del", i, slug)), Sense::click()));
        let down = ui.interact(down_r, Id::new(("ai-model-dn", i, slug)), if idx + 1 < vis_len { Sense::click() } else { Sense::hover() });
        let up = ui.interact(up_r, Id::new(("ai-model-up", i, slug)), if idx > 0 { Sense::click() } else { Sense::hover() });

        let any_hover = row_resp.hovered()
            || star_resp.hovered()
            || sw_resp.hovered()
            || del_resp.as_ref().is_some_and(|d| d.hovered())
            || (idx + 1 < vis_len && down.hovered())
            || (idx > 0 && up.hovered());
        if any_hover {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }

        if is_selected || row_resp.hovered() {
            ui.painter().rect_filled(
                row_rect.shrink2(vec2(2.0, 2.0)),
                6,
                if is_selected { color(ui, Tone::FormHover) } else { color(ui, Tone::FormHover).gamma_multiply(0.55) },
            );
        }
        if idx > 0 {
            ui.painter().hline((x + 6.0)..=(right - 6.0), mr.top(), Stroke::new(1.0, color(ui, Tone::FormRule)));
        }

        // Star button
        kit::text(
            ui,
            star_r.center(),
            Align2::CENTER_CENTER,
            if is_fav { "★" } else { "☆" },
            kit::regular(13.5),
            color(ui, if is_fav { Tone::BuildStudioYellow } else { Tone::FormTextMuted }),
        );

        // Model name + optional fast-mode badge clipped strictly before controls_left
        let name_x = x + 32.0;
        let name_clip = ui.clip_rect().intersect(Rect::from_min_max(pos2(name_x, mr.top()), pos2(controls_left, mr.bottom())));
        if name_clip.is_positive() {
            let ink = color(ui, if is_selected { Tone::FormAccent } else { Tone::FormText });
            let font = if is_selected { kit::semibold(12.0) } else { kit::regular(12.0) };
            let g = ui.painter().layout_no_wrap(slug.clone(), font, ink);
            let name_right = name_x + g.size().x;
            ui.painter().with_clip_rect(name_clip).galley(pos2(name_x, mr.center().y - g.size().y / 2.0), g, ink);

            if has_fast_mode_badge(slug) {
                let f_lbl = t!("build-ai-fast-mode");
                let fw = kit::width(ui, &f_lbl, kit::regular(10.0)) + 12.0;
                if name_right + 8.0 + fw <= controls_left {
                    let fr = Rect::from_min_size(pos2(name_right + 8.0, mr.center().y - 9.0), vec2(fw, 18.0));
                    let acc = color(ui, Tone::FormAccent);
                    ui.painter().rect_filled(fr, 4, acc.gamma_multiply(0.14));
                    kit::text(ui, fr.center(), Align2::CENTER_CENTER, &f_lbl, kit::regular(10.0), acc);
                }
            }
        }

        // Right controls: Switch + Custom Delete + Down + Up
        kit::switch(ui, sw_rect, true);
        if let (Some(r), Some(del)) = (del_r, del_resp.as_ref()) {
            kit::text(ui, r.center(), Align2::CENTER_CENTER, "×", kit::regular(13.0), color(ui, if del.hovered() { Tone::Error } else { Tone::FormTextMuted }));
        }
        kit::text(ui, down_r.center(), Align2::CENTER_CENTER, "↓", kit::regular(11.5), color(ui, Tone::FormTextMuted).gamma_multiply(if idx + 1 < vis_len { 1.0 } else { 0.35 }));
        kit::text(ui, up_r.center(), Align2::CENTER_CENTER, "↑", kit::regular(11.5), color(ui, Tone::FormTextMuted).gamma_multiply(if idx > 0 { 1.0 } else { 0.35 }));

        if star_resp.clicked() {
            ai.config.provider_mut(provider).toggle_favorite(slug);
            cfg_changed = true;
        } else if sw_resp.clicked() {
            ai.config.provider_mut(provider).set_hidden(slug, true);
            cfg_changed = true;
        } else if del_resp.is_some_and(|d| d.clicked()) {
            ai.config.provider_mut(provider).remove_custom_model(slug);
            cfg_changed = true;
        } else if idx + 1 < vis_len && down.clicked() {
            ai.config.provider_mut(provider).move_model(provider, &status.models, slug, false);
            cfg_changed = true;
        } else if idx > 0 && up.clicked() {
            ai.config.provider_mut(provider).move_model(provider, &status.models, slug, true);
            cfg_changed = true;
        } else if row_resp.clicked() {
            ai.config.set_model(provider, slug);
            cfg_changed = true;
        }
    }

    if !hidden_models.is_empty() {
        kit::space(ui, 12.0);
        let hr = kit::row(ui, 18.0);
        kit::text_at(ui, x, hr.center().y, &t!("build-ai-hidden-from-picker"), kit::semibold(11.0), color(ui, Tone::FormTextMuted));
        kit::space(ui, 4.0);
        for slug in &hidden_models {
            let mr = kit::row(ui, 34.0);
            let sw_rect = Rect::from_min_size(pos2(right - 36.0, mr.center().y - 8.5), vec2(30.0, 17.0));
            kit::text(ui, pos2(x + 14.0, mr.center().y), Align2::CENTER_CENTER, "☆", kit::regular(12.5), color(ui, Tone::FormTextMuted).gamma_multiply(0.55));
            let hid_clip = ui.clip_rect().intersect(Rect::from_min_max(pos2(x + 32.0, mr.top()), pos2((sw_rect.left() - 8.0).max(x + 60.0), mr.bottom())));
            if hid_clip.is_positive() {
                let col = color(ui, Tone::FormTextMuted);
                let g = ui.painter().layout_no_wrap(slug.clone(), kit::regular(12.0), col);
                ui.painter().with_clip_rect(hid_clip).galley(pos2(x + 32.0, mr.center().y - g.size().y / 2.0), g, col);
            }
            let sw_resp = ui.interact(sw_rect.expand(3.0), Id::new(("ai-model-hid-sw", i, slug)), Sense::click());
            kit::switch(ui, sw_rect, false);
            if sw_resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if sw_resp.clicked() {
                ai.config.provider_mut(provider).set_hidden(slug, false);
                cfg_changed = true;
            }
        }
    }

    kit::space(ui, 12.0);
    if cfg_changed {
        ai.save_config();
    }
}

fn chat_settings_body(ai: &mut AiBuilder, ui: &mut Ui, x: f32, width: f32) {
    let right = x + width;
    let mut changed = false;

    // 1. Composer Card (FullApp FormCard)
    let card_top = ui.cursor().top();
    let card_shape = ui.painter().add(egui::Shape::Noop);
    kit::space(ui, 18.0);
    let ix = x + 20.0;
    let iright = right - 20.0;
    let iw = (iright - ix).max(220.0);
    section_title(ui, ix, &t!("build-ai-chat-composer-heading"), None, iw);

    let sc_opts = [t!("build-ai-shortcut-enter"), t!("build-ai-shortcut-cmd-enter")];
    let sc_refs: Vec<&str> = sc_opts.iter().map(String::as_str).collect();
    let cur_sc = match ai.config.chat.send_shortcut {
        SendShortcut::Enter => 0,
        SendShortcut::CmdEnter => 1,
    };
    if let Some(p) = setting_select_row(
        ui,
        ix,
        iright,
        Id::new("ai-chat-send-shortcut"),
        &t!("build-ai-chat-send-shortcut"),
        &t!("build-ai-chat-send-shortcut-desc"),
        cur_sc,
        &sc_refs,
    ) {
        ai.config.chat.send_shortcut = SendShortcut::ALL[p];
        changed = true;
    }

    section_rule(ui, ix, iright);

    let ef_opts = [
        t!("build-ai-effort-auto"),
        t!("build-ai-effort-low"),
        t!("build-ai-effort-medium"),
        t!("build-ai-effort-high"),
    ];
    let ef_refs: Vec<&str> = ef_opts.iter().map(String::as_str).collect();
    let cur_ef = match ai.config.chat.default_effort {
        ReasoningEffort::Auto => 0,
        ReasoningEffort::Low => 1,
        ReasoningEffort::Medium => 2,
        ReasoningEffort::High => 3,
    };
    if let Some(p) = setting_select_row(
        ui,
        ix,
        iright,
        Id::new("ai-chat-effort"),
        &t!("build-ai-chat-effort"),
        &t!("build-ai-chat-effort-desc"),
        cur_ef,
        &ef_refs,
    ) {
        ai.config.chat.default_effort = ReasoningEffort::ALL[p];
        changed = true;
    }
    kit::space(ui, 12.0);
    let card_rect = Rect::from_min_max(pos2(x, card_top), pos2(right, ui.cursor().top()));
    ui.painter().set(
        card_shape,
        egui::epaint::RectShape::new(
            card_rect,
            CornerRadius::same(10),
            color(ui, Tone::FormCard),
            Stroke::new(1.0, color(ui, Tone::FormChipEdge)),
            StrokeKind::Inside,
        ),
    );

    kit::space(ui, 14.0);

    // 2. Follow-ups Card
    let f_top = ui.cursor().top();
    let f_shape = ui.painter().add(egui::Shape::Noop);
    kit::space(ui, 18.0);
    section_title(ui, ix, &t!("build-ai-chat-followups-heading"), None, iw);
    let fu_opts = [t!("build-ai-followup-steer"), t!("build-ai-followup-queue")];
    let fu_refs: Vec<&str> = fu_opts.iter().map(String::as_str).collect();
    let cur_fu = match ai.config.chat.follow_up {
        FollowUpMode::Steer => 0,
        FollowUpMode::Queue => 1,
    };
    if let Some(p) = setting_select_row(
        ui,
        ix,
        iright,
        Id::new("ai-chat-followup"),
        &t!("build-ai-chat-followup-behavior"),
        &t!("build-ai-chat-followup-desc"),
        cur_fu,
        &fu_refs,
    ) {
        ai.config.chat.follow_up = FollowUpMode::ALL[p];
        changed = true;
    }
    kit::space(ui, 12.0);
    let f_rect = Rect::from_min_max(pos2(x, f_top), pos2(right, ui.cursor().top()));
    ui.painter().set(
        f_shape,
        egui::epaint::RectShape::new(
            f_rect,
            CornerRadius::same(10),
            color(ui, Tone::FormCard),
            Stroke::new(1.0, color(ui, Tone::FormChipEdge)),
            StrokeKind::Inside,
        ),
    );

    kit::space(ui, 14.0);

    // 3. Activity Card
    let a_top = ui.cursor().top();
    let a_shape = ui.painter().add(egui::Shape::Noop);
    kit::space(ui, 18.0);
    section_title(ui, ix, &t!("build-ai-chat-activity-heading"), None, iw);
    let tc_opts = [
        t!("build-ai-tools-show-all"),
        t!("build-ai-tools-hide-successful"),
        t!("build-ai-tools-zen"),
    ];
    let tc_refs: Vec<&str> = tc_opts.iter().map(String::as_str).collect();
    let cur_tc = match ai.config.chat.tool_calls {
        ToolCallsDisplay::ShowAll => 0,
        ToolCallsDisplay::HideSuccessful => 1,
        ToolCallsDisplay::Zen => 2,
    };
    if let Some(p) = setting_select_row(
        ui,
        ix,
        iright,
        Id::new("ai-chat-tool-calls"),
        &t!("build-ai-chat-tool-calls"),
        &t!("build-ai-chat-tool-calls-desc"),
        cur_tc,
        &tc_refs,
    ) {
        ai.config.chat.tool_calls = ToolCallsDisplay::ALL[p];
        changed = true;
    }
    kit::space(ui, 12.0);
    let a_rect = Rect::from_min_max(pos2(x, a_top), pos2(right, ui.cursor().top()));
    ui.painter().set(
        a_shape,
        egui::epaint::RectShape::new(
            a_rect,
            CornerRadius::same(10),
            color(ui, Tone::FormCard),
            Stroke::new(1.0, color(ui, Tone::FormChipEdge)),
            StrokeKind::Inside,
        ),
    );

    if changed {
        ai.save_config();
    }
}

fn form_card(ui: &mut Ui, x: f32, width: f32, body: impl FnOnce(&mut Ui, f32, f32, f32)) {
    let right = x + width;
    let card_top = ui.cursor().top();
    let card_shape = ui.painter().add(egui::Shape::Noop);
    kit::space(ui, 18.0);
    let ix = x + 20.0;
    let iright = right - 20.0;
    let iw = (iright - ix).max(220.0);
    body(ui, ix, iright, iw);
    kit::space(ui, 14.0);
    let card_rect = Rect::from_min_max(pos2(x, card_top), pos2(right, ui.cursor().top()));
    ui.painter().set(
        card_shape,
        egui::epaint::RectShape::new(
            card_rect,
            CornerRadius::same(10),
            color(ui, Tone::FormCard),
            Stroke::new(1.0, color(ui, Tone::FormChipEdge)),
            StrokeKind::Inside,
        ),
    );
}

#[allow(clippy::too_many_arguments)]
fn prompt_editor_row(
    ui: &mut Ui,
    x: f32,
    right: f32,
    id: Id,
    title: &str,
    desc: &str,
    value: &mut String,
    default_text: &str,
    hint: &str,
    box_h: f32,
) -> bool {
    let w = (right - x).max(220.0);
    let is_modified = !value.trim().is_empty();
    let mut changed = false;

    let hr = kit::row(ui, 24.0);
    let tr = kit::text_at(ui, x, hr.center().y, title, kit::semibold(12.5), color(ui, Tone::FormText));
    if is_modified {
        let m_lbl = t!("build-ai-prompt-modified");
        let mw = kit::width(ui, &m_lbl, kit::semibold(10.0)) + 14.0;
        let mr = Rect::from_min_size(pos2(tr.right() + 8.0, hr.center().y - 9.0), vec2(mw, 18.0));
        let acc = color(ui, Tone::FormAccent);
        ui.painter().rect_filled(mr, 9, acc.gamma_multiply(0.14));
        kit::text(ui, mr.center(), Align2::CENTER_CENTER, &m_lbl, kit::semibold(10.0), acc);

        let r_lbl = t!("build-ai-prompt-reset");
        let rw = kit::width(ui, &r_lbl, kit::regular(11.0)) + 18.0;
        let rr = Rect::from_min_size(pos2(right - rw, hr.center().y - 11.0), vec2(rw, 22.0));
        if kit::button_look(
            ui,
            rr,
            '\0',
            &r_lbl,
            id.with("reset"),
            true,
            kit::regular(11.0),
            kit::ButtonLook::outlined(),
        )
        .clicked()
        {
            value.clear();
            changed = true;
        }
    }

    kit::space(ui, 2.0);
    let dh = kit::paragraph_height(ui, desc, kit::regular(11.0), w, 15.0).max(15.0);
    let dr = kit::row(ui, dh);
    kit::paragraph(ui, pos2(x, dr.top()), desc, kit::regular(11.0), color(ui, Tone::FormTextMuted), w, 15.0);
    kit::space(ui, 6.0);

    let br = kit::row(ui, box_h);
    let box_rect = Rect::from_min_size(pos2(x, br.top()), vec2(w, box_h));
    let focused = ui.memory(|m| m.has_focus(id));
    kit::field_frame(ui, box_rect, focused, kit::Border::Normal);

    let inner = box_rect.shrink2(vec2(8.0, 6.0));
    let mut buf = if default_text.is_empty() {
        value.clone()
    } else if value.trim().is_empty() {
        default_text.to_string()
    } else {
        value.clone()
    };

    let ink = color(ui, Tone::FormText);
    let muted = color(ui, Tone::FormTextMuted);
    let mut edited = false;
    let clip = ui.clip_rect().intersect(inner);
    if clip.is_positive() {
        ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
            ui.set_clip_rect(clip);
            egui::ScrollArea::vertical()
                .id_salt((id, "scroll"))
                .scroll_source(if focused {
                    egui::scroll_area::ScrollSource::ALL
                } else {
                    egui::scroll_area::ScrollSource::NONE
                })
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let mut te = egui::TextEdit::multiline(&mut buf)
                        .id(id)
                        .frame(false)
                        .font(kit::regular(11.5))
                        .text_color(ink)
                        .desired_width((inner.width() - 8.0).max(120.0));
                    if !hint.is_empty() {
                        te = te.hint_text(egui::RichText::new(hint).color(muted).font(kit::regular(11.5)));
                    }
                    if ui.add(te).changed() {
                        edited = true;
                    }
                });
        });
    }

    if edited {
        if default_text.is_empty() {
            *value = buf;
        } else if buf.trim().is_empty() || buf.trim() == default_text.trim() {
            value.clear();
        } else {
            *value = buf;
        }
        changed = true;
    }

    kit::space(ui, 10.0);
    changed
}

fn prompts_settings_body(ai: &mut AiBuilder, ui: &mut Ui, x: f32, width: f32) {
    let right = x + width;
    let mut changed = false;

    // Header bar with summary + Reset all button
    let customized = ai.config.prompts.customized_count();
    let summary = if customized == 0 {
        t!("build-ai-prompts-summary-default")
    } else {
        t!("build-ai-prompts-summary-custom", count = customized)
    };
    let reset_lbl = t!("build-ai-prompts-reset-all");
    let rw = kit::width(ui, &reset_lbl, kit::regular(12.0)) + 24.0;
    let sum_w = (width - rw - 14.0).max(120.0);
    let sum_h = kit::paragraph_height(ui, &summary, kit::regular(12.0), sum_w, 16.0).max(18.0);
    let top_row = kit::row(ui, sum_h.max(30.0));
    kit::paragraph(ui, pos2(x, top_row.top() + (top_row.height() - sum_h).max(0.0) * 0.5), &summary, kit::regular(12.0), color(ui, Tone::FormTextMuted), sum_w, 16.0);
    let rr = Rect::from_min_size(pos2(right - rw, top_row.center().y - 14.0), vec2(rw, 28.0));
    if kit::button_look(
        ui,
        rr,
        '\0',
        &reset_lbl,
        Id::new("ai-prompts-reset-all"),
        customized > 0,
        kit::regular(12.0),
        kit::ButtonLook::outlined(),
    )
    .clicked()
    {
        ai.config.prompts = PromptsConfig::default();
        changed = true;
    }
    kit::space(ui, 10.0);

    // 1. Global Instructions card
    form_card(ui, x, width, |ui, ix, iright, iw| {
        section_title(ui, ix, &t!("build-ai-prompts-global-heading"), Some(&t!("build-ai-prompts-global-desc")), iw);
        if prompt_editor_row(
            ui,
            ix,
            iright,
            Id::new("ai-prompt-global"),
            &t!("build-ai-prompt-global-label"),
            &t!("build-ai-prompt-global-help"),
            &mut ai.config.prompts.global_instructions,
            "",
            &t!("build-ai-prompt-global-hint"),
            82.0,
        ) {
            changed = true;
        }
    });
    kit::space(ui, 14.0);

    // 2. Build Agent Prompts card
    form_card(ui, x, width, |ui, ix, iright, iw| {
        section_title(ui, ix, &t!("build-ai-prompts-build-heading"), None, iw);
        if prompt_editor_row(
            ui,
            ix,
            iright,
            Id::new("ai-prompt-build-edit"),
            &t!("build-ai-prompt-build-edit"),
            &t!("build-ai-prompt-build-edit-desc"),
            &mut ai.config.prompts.build_edit_prompt,
            crate::ai::builder::DEFAULT_BUILD_EDIT_PROMPT,
            "",
            116.0,
        ) {
            changed = true;
        }
        section_rule(ui, ix, iright);
        if prompt_editor_row(
            ui,
            ix,
            iright,
            Id::new("ai-prompt-build-plan"),
            &t!("build-ai-prompt-build-plan"),
            &t!("build-ai-prompt-build-plan-desc"),
            &mut ai.config.prompts.build_plan_prompt,
            crate::ai::builder::DEFAULT_BUILD_PLAN_PROMPT,
            "",
            82.0,
        ) {
            changed = true;
        }
    });
    kit::space(ui, 14.0);

    // 3. Home AI Generation Prompts card
    form_card(ui, x, width, |ui, ix, iright, iw| {
        section_title(ui, ix, &t!("build-ai-prompts-home-heading"), None, iw);
        if prompt_editor_row(
            ui,
            ix,
            iright,
            Id::new("ai-prompt-home-app"),
            &t!("build-ai-prompt-home-app"),
            &t!("build-ai-prompt-home-app-desc"),
            &mut ai.config.prompts.home_app_prompt,
            crate::ai::home::DEFAULT_HOME_APP_PROMPT,
            "",
            86.0,
        ) {
            changed = true;
        }
        section_rule(ui, ix, iright);
        if prompt_editor_row(
            ui,
            ix,
            iright,
            Id::new("ai-prompt-home-page"),
            &t!("build-ai-prompt-home-page"),
            &t!("build-ai-prompt-home-page-desc"),
            &mut ai.config.prompts.home_page_prompt,
            crate::ai::home::DEFAULT_HOME_PAGE_PROMPT,
            "",
            76.0,
        ) {
            changed = true;
        }
        section_rule(ui, ix, iright);
        if prompt_editor_row(
            ui,
            ix,
            iright,
            Id::new("ai-prompt-home-component"),
            &t!("build-ai-prompt-home-component"),
            &t!("build-ai-prompt-home-component-desc"),
            &mut ai.config.prompts.home_component_prompt,
            crate::ai::home::DEFAULT_HOME_COMPONENT_PROMPT,
            "",
            76.0,
        ) {
            changed = true;
        }
        section_rule(ui, ix, iright);
        if prompt_editor_row(
            ui,
            ix,
            iright,
            Id::new("ai-prompt-home-content"),
            &t!("build-ai-prompt-home-content"),
            &t!("build-ai-prompt-home-content-desc"),
            &mut ai.config.prompts.home_content_prompt,
            crate::ai::home::DEFAULT_HOME_CONTENT_PROMPT,
            "",
            76.0,
        ) {
            changed = true;
        }
    });
    kit::space(ui, 14.0);

    // 4. Design Studio Prompts card
    form_card(ui, x, width, |ui, ix, iright, iw| {
        section_title(ui, ix, &t!("build-ai-prompts-design-heading"), Some(&t!("build-ai-prompts-design-desc")), iw);
        if prompt_editor_row(
            ui,
            ix,
            iright,
            Id::new("ai-prompt-design-plan"),
            &t!("build-ai-prompt-design-plan"),
            &t!("build-ai-prompt-design-plan-desc"),
            &mut ai.config.prompts.design_plan_prompt,
            crate::design::prompts::PLAN,
            "",
            116.0,
        ) {
            changed = true;
        }
        section_rule(ui, ix, iright);
        if prompt_editor_row(
            ui,
            ix,
            iright,
            Id::new("ai-prompt-design-screen"),
            &t!("build-ai-prompt-design-screen"),
            &t!("build-ai-prompt-design-screen-desc"),
            &mut ai.config.prompts.design_screen_prompt,
            crate::design::prompts::DEFAULT_SCREEN_PROMPT,
            "",
            78.0,
        ) {
            changed = true;
        }
        section_rule(ui, ix, iright);
        if prompt_editor_row(
            ui,
            ix,
            iright,
            Id::new("ai-prompt-design-variant"),
            &t!("build-ai-prompt-design-variant"),
            &t!("build-ai-prompt-design-variant-desc"),
            &mut ai.config.prompts.design_variant_prompt,
            crate::design::prompts::DEFAULT_VARIANT_PROMPT,
            "",
            86.0,
        ) {
            changed = true;
        }
        section_rule(ui, ix, iright);
        if prompt_editor_row(
            ui,
            ix,
            iright,
            Id::new("ai-prompt-design-node"),
            &t!("build-ai-prompt-design-node"),
            &t!("build-ai-prompt-design-node-desc"),
            &mut ai.config.prompts.design_node_edit_prompt,
            crate::design::prompts::DEFAULT_NODE_EDIT_PROMPT,
            "",
            78.0,
        ) {
            changed = true;
        }
    });
    kit::space(ui, 14.0);

    // 5. Screens Studio Prompts card
    form_card(ui, x, width, |ui, ix, iright, iw| {
        section_title(ui, ix, &t!("build-ai-prompts-screens-heading"), None, iw);
        if prompt_editor_row(
            ui,
            ix,
            iright,
            Id::new("ai-prompt-screens-titles"),
            &t!("build-ai-prompt-screens-titles"),
            &t!("build-ai-prompt-screens-titles-desc"),
            &mut ai.config.prompts.screens_titles_prompt,
            crate::screen::services::DEFAULT_SCREENS_TITLES_PROMPT,
            "",
            86.0,
        ) {
            changed = true;
        }
        section_rule(ui, ix, iright);
        if prompt_editor_row(
            ui,
            ix,
            iright,
            Id::new("ai-prompt-screens-translate"),
            &t!("build-ai-prompt-screens-translate"),
            &t!("build-ai-prompt-screens-translate-desc"),
            &mut ai.config.prompts.screens_translate_prompt,
            crate::screen::services::DEFAULT_SCREENS_TRANSLATE_PROMPT,
            "",
            86.0,
        ) {
            changed = true;
        }
    });

    if changed {
        ai.save_config();
    }
}

#[allow(clippy::too_many_arguments)]
fn setting_number_row(
    ui: &mut Ui,
    x: f32,
    right: f32,
    id: Id,
    label: &str,
    desc: &str,
    value: &mut u64,
    min: u64,
    max: u64,
    default_val: u64,
) -> bool {
    let total_w = (right - x).max(220.0);
    let field_w = (total_w * 0.44).clamp(140.0, 260.0);
    let left_w = (total_w - field_w - 16.0).max(96.0);
    let label_h = kit::paragraph_height(ui, label, kit::semibold(12.0), left_w, 16.0).max(16.0);
    let desc_h = kit::paragraph_height(ui, desc, kit::regular(11.0), left_w, 15.0).max(15.0);
    let row_h = (label_h + 3.0 + desc_h).max(kit::FIELD + 4.0);
    let r = kit::row(ui, row_h);
    kit::paragraph(
        ui,
        pos2(x, r.top() + 1.0),
        label,
        kit::semibold(12.0),
        color(ui, Tone::FormText),
        left_w,
        16.0,
    );
    kit::paragraph(
        ui,
        pos2(x, r.top() + label_h + 4.0),
        desc,
        kit::regular(11.0),
        color(ui, Tone::FormTextMuted),
        left_w,
        15.0,
    );
    let field_rect = Rect::from_min_size(pos2(right - field_w, r.center().y - kit::FIELD / 2.0), vec2(field_w, kit::FIELD));
    let draft_id = id.with("num-draft");
    let focused_before = ui.memory(|m| m.has_focus(id));
    let mut draft = if focused_before {
        ui.ctx().data(|d| d.get_temp::<String>(draft_id)).unwrap_or_else(|| value.to_string())
    } else {
        value.to_string()
    };
    kit::field_frame(ui, field_rect, focused_before, kit::Border::Normal);
    let hint = default_val.to_string();
    let resp = kit::line_edit(ui, field_rect, id, &mut draft, Some(&hint), (10, 10), false);
    let mut changed = false;
    if resp.changed() {
        draft.retain(|c| c.is_ascii_digit());
        if let Ok(parsed) = draft.parse::<u64>() {
            if parsed >= min && parsed <= max && *value != parsed {
                *value = parsed;
                changed = true;
            }
        }
    }
    let enter = resp.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    if resp.lost_focus() || enter {
        if let Ok(parsed) = draft.parse::<u64>() {
            let clamped = parsed.clamp(min, max);
            if *value != clamped {
                *value = clamped;
                changed = true;
            }
        }
        ui.ctx().data_mut(|d| d.remove::<String>(draft_id));
    } else if resp.has_focus() {
        ui.ctx().data_mut(|d| d.insert_temp(draft_id, draft));
    }
    kit::space(ui, 10.0);
    changed
}

fn setting_switch_row(
    ui: &mut Ui,
    x: f32,
    right: f32,
    id: Id,
    label: &str,
    desc: &str,
    value: &mut bool,
) -> bool {
    let total_w = (right - x).max(220.0);
    let left_w = (total_w - 48.0).max(120.0);
    let label_h = kit::paragraph_height(ui, label, kit::semibold(12.0), left_w, 16.0).max(16.0);
    let desc_h = kit::paragraph_height(ui, desc, kit::regular(11.0), left_w, 15.0).max(15.0);
    let row_h = (label_h + 3.0 + desc_h).max(36.0);
    let r = kit::row(ui, row_h);
    kit::paragraph(
        ui,
        pos2(x, r.top() + 1.0),
        label,
        kit::semibold(12.0),
        color(ui, Tone::FormText),
        left_w,
        16.0,
    );
    kit::paragraph(
        ui,
        pos2(x, r.top() + label_h + 4.0),
        desc,
        kit::regular(11.0),
        color(ui, Tone::FormTextMuted),
        left_w,
        15.0,
    );
    let track = Rect::from_min_size(pos2(right - 30.0, r.center().y - 8.5), vec2(30.0, 17.0));
    let sw = ui.interact(track.expand(3.0), id, Sense::click());
    if sw.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    kit::switch(ui, track, *value);
    kit::space(ui, 8.0);
    if sw.clicked() {
        *value = !*value;
        true
    } else {
        false
    }
}

fn advanced_settings_body(ai: &mut AiBuilder, ui: &mut Ui, x: f32, width: f32) {
    let right = x + width;
    let mut changed = false;
    let defaults = RuntimeConfig::default();
    let is_custom = ai.config.runtime != defaults;

    let reset_lbl = t!("build-ai-advanced-reset");
    let rw = kit::width(ui, &reset_lbl, kit::regular(12.0)) + 24.0;
    let sum_txt = t!("build-ai-advanced-summary");
    let sum_w = (width - rw - 14.0).max(120.0);
    let sum_h = kit::paragraph_height(ui, &sum_txt, kit::regular(12.0), sum_w, 16.0).max(18.0);
    let top_row = kit::row(ui, sum_h.max(30.0));
    kit::paragraph(
        ui,
        pos2(x, top_row.top() + (top_row.height() - sum_h).max(0.0) * 0.5),
        &sum_txt,
        kit::regular(12.0),
        color(ui, Tone::FormTextMuted),
        sum_w,
        16.0,
    );
    let rr = Rect::from_min_size(pos2(right - rw, top_row.center().y - 14.0), vec2(rw, 28.0));
    if kit::button_look(
        ui,
        rr,
        '\0',
        &reset_lbl,
        Id::new("ai-advanced-reset"),
        is_custom,
        kit::regular(12.0),
        kit::ButtonLook::outlined(),
    )
    .clicked()
    {
        ai.config.runtime = RuntimeConfig::default();
        changed = true;
    }
    kit::space(ui, 10.0);

    // 1. Timeouts & Output Limits card
    form_card(ui, x, width, |ui, ix, iright, iw| {
        section_title(ui, ix, &t!("build-ai-advanced-timeouts-heading"), None, iw);
        if setting_number_row(
            ui,
            ix,
            iright,
            Id::new("ai-adv-idle-timeout"),
            &t!("build-ai-adv-idle-timeout"),
            &t!("build-ai-adv-idle-timeout-desc"),
            &mut ai.config.runtime.idle_timeout_secs,
            30,
            3600,
            defaults.idle_timeout_secs,
        ) {
            changed = true;
        }
        section_rule(ui, ix, iright);
        if setting_number_row(
            ui,
            ix,
            iright,
            Id::new("ai-adv-max-turn"),
            &t!("build-ai-adv-max-turn"),
            &t!("build-ai-adv-max-turn-desc"),
            &mut ai.config.runtime.max_turn_timeout_secs,
            60,
            7200,
            defaults.max_turn_timeout_secs,
        ) {
            changed = true;
        }
        section_rule(ui, ix, iright);
        if setting_number_row(
            ui,
            ix,
            iright,
            Id::new("ai-adv-completion-timeout"),
            &t!("build-ai-adv-completion-timeout"),
            &t!("build-ai-adv-completion-timeout-desc"),
            &mut ai.config.runtime.completion_timeout_secs,
            15,
            3600,
            defaults.completion_timeout_secs,
        ) {
            changed = true;
        }
        section_rule(ui, ix, iright);
        if setting_number_row(
            ui,
            ix,
            iright,
            Id::new("ai-adv-test-timeout"),
            &t!("build-ai-adv-test-timeout"),
            &t!("build-ai-adv-test-timeout-desc"),
            &mut ai.config.runtime.test_timeout_secs,
            5,
            300,
            defaults.test_timeout_secs,
        ) {
            changed = true;
        }
        section_rule(ui, ix, iright);
        let mut max_tokens = ai.config.runtime.max_tokens as u64;
        if setting_number_row(
            ui,
            ix,
            iright,
            Id::new("ai-adv-max-tokens"),
            &t!("build-ai-adv-max-tokens"),
            &t!("build-ai-adv-max-tokens-desc"),
            &mut max_tokens,
            512,
            65536,
            defaults.max_tokens as u64,
        ) {
            ai.config.runtime.max_tokens = max_tokens as u32;
            changed = true;
        }
    });
    kit::space(ui, 14.0);

    // 2. Studio Runtime & Sync card
    form_card(ui, x, width, |ui, ix, iright, iw| {
        section_title(ui, ix, &t!("build-ai-advanced-runtime-heading"), None, iw);
        let mut parallel = ai.config.runtime.design_parallel as u64;
        if setting_number_row(
            ui,
            ix,
            iright,
            Id::new("ai-adv-design-parallel"),
            &t!("build-ai-adv-design-parallel"),
            &t!("build-ai-adv-design-parallel-desc"),
            &mut parallel,
            1,
            16,
            defaults.design_parallel as u64,
        ) {
            ai.config.runtime.design_parallel = parallel as usize;
            changed = true;
        }
        section_rule(ui, ix, iright);
        if setting_number_row(
            ui,
            ix,
            iright,
            Id::new("ai-adv-live-scan"),
            &t!("build-ai-adv-live-scan"),
            &t!("build-ai-adv-live-scan-desc"),
            &mut ai.config.runtime.live_scan_ms,
            100,
            5000,
            defaults.live_scan_ms,
        ) {
            changed = true;
        }
        section_rule(ui, ix, iright);
        if setting_number_row(
            ui,
            ix,
            iright,
            Id::new("ai-adv-health-interval"),
            &t!("build-ai-adv-health-interval"),
            &t!("build-ai-adv-health-interval-desc"),
            &mut ai.config.runtime.health_check_interval_secs,
            0,
            86400,
            defaults.health_check_interval_secs,
        ) {
            changed = true;
        }
        section_rule(ui, ix, iright);
        if setting_switch_row(
            ui,
            ix,
            iright,
            Id::new("ai-adv-auto-checkpoint"),
            &t!("build-ai-adv-auto-checkpoint"),
            &t!("build-ai-adv-auto-checkpoint-desc"),
            &mut ai.config.runtime.auto_checkpoint,
        ) {
            changed = true;
        }
    });

    if changed {
        ai.save_config();
    }
}

fn permissions_body(ai: &mut AiBuilder, editor: &mut Editor, ui: &mut Ui, x: f32, width: f32) {
    let right = x + width;
    let a = Agent::from(ProviderId::from_index(ai.sel).cli());

    let card_top = ui.cursor().top();
    let card_shape = ui.painter().add(egui::Shape::Noop);
    kit::space(ui, 18.0);
    let ix = x + 20.0;
    let iright = right - 20.0;
    let iw = (iright - ix).max(220.0);

    section_title(ui, ix, &t!("build-ai-mode"), None, iw);
    let mode = crate::core::project_setting::ai::MODE.get(&editor.project);
    for (k, label, note) in [
        ("plan", t!("build-ai-mode-plan"), t!("build-ai-mode-plan-desc")),
        ("edit", t!("build-ai-mode-edit"), t!("build-ai-mode-edit-desc")),
        ("full", t!("build-ai-mode-full"), t!("build-ai-mode-full-desc")),
    ] {
        let selected = mode == k;
        let desc_h = kit::paragraph_height(ui, &note, kit::regular(11.0), iw - 36.0, 15.0).max(15.0);
        let rh = 18.0 + 4.0 + desc_h + 14.0;
        let r = kit::row(ui, rh);
        let box_r = Rect::from_min_max(pos2(ix, r.top()), pos2(iright, r.bottom() - 6.0));
        let resp = ui.interact(box_r, Id::new(("ai-perm-mode", k)), Sense::click());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        ui.painter().rect(
            box_r,
            8,
            if selected {
                color(ui, Tone::FormAccent).gamma_multiply(0.10)
            } else if resp.hovered() {
                color(ui, Tone::FormHover)
            } else {
                color(ui, Tone::FormSurface)
            },
            Stroke::new(if selected { 1.5 } else { 1.0 }, color(ui, if selected { Tone::FormAccent } else { Tone::FormFieldEdge })),
            StrokeKind::Inside,
        );
        let dot_c = pos2(box_r.left() + 16.0, box_r.top() + 16.0);
        ui.painter().circle_stroke(dot_c, 6.0, Stroke::new(1.5, color(ui, if selected { Tone::FormAccent } else { Tone::FormFieldEdge })));
        if selected {
            ui.painter().circle_filled(dot_c, 3.2, color(ui, Tone::FormAccent));
        }
        kit::text_at(ui, box_r.left() + 30.0, box_r.top() + 16.0, &label, kit::semibold(12.5), color(ui, Tone::FormText));
        kit::paragraph(ui, pos2(box_r.left() + 30.0, box_r.top() + 27.0), &note, kit::regular(11.0), color(ui, Tone::FormTextMuted), iw - 40.0, 15.0);
        if resp.clicked() && !selected {
            crate::core::project_setting::ai::MODE.set(editor.project.scope(), k.to_string());
        }
    }

    if mode == "full" {
        kit::space(ui, 4.0);
        let warn = t!("build-ai-full-access-runs-without-confirmation");
        let wh = kit::paragraph_height(ui, &warn, kit::regular(11.5), iw, 15.0).max(18.0);
        let wr = kit::row(ui, wh);
        kit::paragraph(ui, pos2(ix, wr.top()), &warn, kit::regular(11.5), color(ui, Tone::BuildStudioYellow), iw, 15.0);
    }

    section_rule(ui, ix, iright);

    let sw_text_w = (iw - 46.0).max(120.0);
    if a.can_continue() {
        let mut cont = crate::core::project_setting::ai::CONTINUE.on(&editor.project);
        let lbl = t!("build-ai-continue-the-conversation-between-messages");
        let lh = kit::paragraph_height(ui, &lbl, kit::regular(12.5), sw_text_w, 16.0).max(18.0);
        let r = kit::row(ui, lh.max(30.0));
        kit::paragraph(ui, pos2(ix, r.top() + (r.height() - lh).max(0.0) * 0.5), &lbl, kit::regular(12.5), color(ui, Tone::FormText), sw_text_w, 16.0);
        let track = Rect::from_min_size(pos2(iright - 30.0, r.center().y - 8.5), vec2(30.0, 17.0));
        let sw = ui.interact(track.expand(3.0), Id::new("ai-continue-sw"), Sense::click());
        if sw.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        kit::switch(ui, track, cont);
        if sw.clicked() {
            cont = !cont;
            crate::core::project_setting::ai::CONTINUE.set(editor.project.scope(), cont);
        }
        kit::space(ui, 6.0);
    }

    let mut chime = crate::core::project_setting::ai::CHIME.on(&editor.project);
    let chime_lbl = t!("build-ai-play-a-chime");
    let ch_h = kit::paragraph_height(ui, &chime_lbl, kit::regular(12.5), sw_text_w, 16.0).max(18.0);
    let cr = kit::row(ui, ch_h.max(30.0));
    kit::paragraph(ui, pos2(ix, cr.top() + (cr.height() - ch_h).max(0.0) * 0.5), &chime_lbl, kit::regular(12.5), color(ui, Tone::FormText), sw_text_w, 16.0);
    let track = Rect::from_min_size(pos2(iright - 30.0, cr.center().y - 8.5), vec2(30.0, 17.0));
    let sw = ui.interact(track.expand(3.0), Id::new("ai-chime-sw"), Sense::click());
    if sw.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    kit::switch(ui, track, chime);
    if sw.clicked() {
        chime = !chime;
        crate::core::project_setting::ai::CHIME.set(editor.project.scope(), chime);
    }

    if chime {
        kit::space(ui, 8.0);
        let names = ["Glass", "Ping", "Pop", "Hero", "Purr", "Submarine", "Tink"];
        let chosen = crate::core::project_setting::ai::CHIME_NAME
            .raw(&editor.project)
            .cloned()
            .filter(|n| names.contains(&n.as_str()))
            .unwrap_or_else(|| fullapp_platform::sound::DEFAULT_SOUND.to_string());
        let cur = names.iter().position(|&n| n == chosen).unwrap_or(0);
        let sr = kit::row(ui, kit::FIELD);
        let sound_lbl = t!("build-ai-sound");
        let sound_w = kit::width(ui, &sound_lbl, kit::regular(12.0));
        kit::text_at(ui, ix, sr.center().y, &sound_lbl, kit::regular(12.0), color(ui, Tone::FormTextMuted));
        let prev_lbl = t!("build-ai-preview-sound");
        let prev_w = kit::width(ui, &prev_lbl, kit::regular(12.0)) + 22.0;
        let sel_w = (iright - prev_w - 8.0 - (ix + sound_w + 10.0)).clamp(92.0, 140.0);
        let sel_r = Rect::from_min_size(pos2(iright - prev_w - 8.0 - sel_w, sr.top()), vec2(sel_w, kit::FIELD));
        if let Some(p) = kit::select_with(ui, sel_r, Id::new("ai-chime-sel"), Some(cur), &names, "", kit::SelectStyle::APP_SETTINGS) {
            let pick = names[p].to_string();
            crate::core::project_setting::ai::CHIME_NAME.set(editor.project.scope(), pick.clone());
            fullapp_platform::sound::request_named_turn_chime(ui.ctx(), Some(pick));
        }
        let prev_r = Rect::from_min_size(pos2(iright - prev_w, sr.top()), vec2(prev_w, kit::FIELD));
        if kit::button_look(ui, prev_r, '\0', &prev_lbl, Id::new("ai-chime-prev"), true, kit::regular(12.0), kit::ButtonLook::outlined()).clicked() {
            fullapp_platform::sound::request_named_turn_chime(ui.ctx(), Some(chosen));
        }
    }

    if mode == "edit" {
        section_rule(ui, ix, iright);
        section_title(ui, ix, &t!("build-ai-permission-rules"), Some(&t!("build-ai-permission-rules-desc")), iw);
        for (list, title, hint) in [
            ("allow", t!("build-ai-rules-allow"), "command(npm), write_file(lib/)"),
            ("ask", t!("build-ai-rules-ask"), "command(git push)"),
            ("deny", t!("build-ai-rules-deny"), "command(rm), read_file(.env)"),
        ] {
            rule_editor(editor, list, &title, hint, ix, iright, ui);
        }
        kit::space(ui, 6.0);
        let help_h = kit::paragraph_height(ui, RULES_HELP, kit::regular(11.0), iw, 15.0);
        let hr = kit::row(ui, help_h);
        kit::paragraph(ui, pos2(ix, hr.top()), RULES_HELP, kit::regular(11.0), color(ui, Tone::FormTextMuted), iw, 15.0);
    }

    kit::space(ui, 16.0);
    let card_rect = Rect::from_min_max(pos2(x, card_top), pos2(right, ui.cursor().top()));
    ui.painter().set(
        card_shape,
        egui::epaint::RectShape::new(
            card_rect,
            CornerRadius::same(10),
            color(ui, Tone::FormCard),
            Stroke::new(1.0, color(ui, Tone::FormChipEdge)),
            StrokeKind::Inside,
        ),
    );
}

fn rule_editor(editor: &mut Editor, list: &str, title: &str, hint: &str, x: f32, right: f32, ui: &mut Ui) {
    let mut current = rules(&editor.project, list);
    let mut changed = false;
    let draft_id = Id::new(("ai-rule-draft", list));
    let mut draft: String = ui.ctx().data(|d| d.get_temp(draft_id)).unwrap_or_default();

    let tr = kit::row(ui, 20.0);
    kit::text_at(ui, x, tr.center().y, title, kit::semibold(12.0), color(ui, Tone::FormText));
    kit::space(ui, 4.0);

    // Chip wrap row for existing rules
    let mut remove = None;
    if !current.is_empty() {
        let mut cx = x;
        let mut cy = ui.cursor().top() + 12.0;
        let start_y = ui.cursor().top();
        for (i, r) in current.iter().enumerate() {
            let label = match split_rule(r) {
                Some((kind, target)) if !target.is_empty() => format!("{kind}({target}) ×"),
                _ => format!("{r} ×"),
            };
            let cw = kit::width(ui, &label, kit::regular(11.0)) + 16.0;
            if cx + cw > right && cx > x {
                cx = x;
                cy += 26.0;
            }
            let chip_r = Rect::from_min_size(pos2(cx, cy - 11.0), vec2(cw, 22.0));
            let resp = ui.interact(chip_r, Id::new(("ai-rule-chip", list, i)), Sense::click());
            ui.painter().rect(
                chip_r,
                11,
                if resp.hovered() { color(ui, Tone::FormHover) } else { color(ui, Tone::FormSurface) },
                Stroke::new(1.0, color(ui, Tone::FormFieldEdge)),
                StrokeKind::Inside,
            );
            kit::text(ui, chip_r.center(), Align2::CENTER_CENTER, &label, kit::regular(11.0), color(ui, Tone::FormText));
            if resp.clicked() {
                remove = Some(i);
            }
            cx += cw + 6.0;
        }
        kit::space(ui, (cy + 14.0 - start_y).max(26.0));
    }
    if let Some(i) = remove {
        current.remove(i);
        changed = true;
    }

    let add_row = kit::row(ui, kit::FIELD);
    let add_lbl = t!("add");
    let add_w = kit::width(ui, &add_lbl, kit::regular(12.0)) + 24.0;
    let field_w = (right - x - add_w - 8.0).max(120.0);
    let fr = Rect::from_min_size(pos2(x, add_row.top()), vec2(field_w, kit::FIELD));
    let fid = Id::new(("ai-rule-input", list));
    kit::field_frame(ui, fr, ui.memory(|m| m.has_focus(fid)), kit::Border::Normal);
    let resp = kit::line_edit(ui, fr, fid, &mut draft, Some(hint), (10, 10), false);
    let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    let ar = Rect::from_min_size(pos2(right - add_w, add_row.top()), vec2(add_w, kit::FIELD));
    if (kit::button_look(ui, ar, '\0', &add_lbl, Id::new(("ai-rule-add", list)), !draft.trim().is_empty(), kit::regular(12.0), kit::ButtonLook::outlined()).clicked() || enter)
        && !draft.trim().is_empty()
    {
        let r = draft.trim().to_string();
        if !current.contains(&r) {
            current.push(r);
            changed = true;
        }
        draft.clear();
    }
    kit::space(ui, 12.0);
    ui.ctx().data_mut(|d| d.insert_temp(draft_id, draft));
    if changed {
        rules_key(list).set(editor.project.scope(), current.join("\n"));
    }
}

fn add_provider_wizard_modal(ai: &mut AiBuilder, ctx: &egui::Context) {
    let Some(mut wiz) = ai.add_wizard.take() else {
        return;
    };
    let mut keep_open = true;
    let mut finish = false;

    let frame = egui::Frame::new()
        .fill(color(ctx, Tone::FormCard))
        .stroke(Stroke::new(1.0, color(ctx, Tone::FormCardEdge)))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::same(22));

    egui::Modal::new(Id::new("fullapp-add-provider-wizard"))
        .frame(frame)
        .show(ctx, |ui| {
            let width = 540.0;
            ui.set_width(width);
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            let x = ui.cursor().left();
            let right = x + width;

            // Title + Close X
            let hr = kit::row(ui, 26.0);
            kit::text_at(ui, x, hr.center().y, &t!("build-ai-add-provider"), kit::bold(16.0), color(ui, Tone::FormText));
            let close_r = Rect::from_center_size(pos2(right - 12.0, hr.center().y), vec2(24.0, 24.0));
            let close = ui.interact(close_r, Id::new("ai-wiz-close"), Sense::click());
            kit::text(ui, close_r.center(), Align2::CENTER_CENTER, "×", kit::regular(16.0), color(ui, if close.hovered() { Tone::FormText } else { Tone::FormTextMuted }));
            if close.clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                keep_open = false;
            }
            kit::space(ui, 4.0);
            let sr = kit::row(ui, 18.0);
            kit::text_at(ui, x, sr.center().y, &t!("build-ai-wizard-subtitle"), kit::regular(12.0), color(ui, Tone::FormTextMuted));
            kit::space(ui, 14.0);

            // 3-step segmented indicator bar
            let step_row = kit::row(ui, 36.0);
            let bar = Rect::from_min_max(pos2(x, step_row.top()), pos2(right, step_row.bottom()));
            ui.painter().rect(bar, 8, color(ui, Tone::FormSurface), Stroke::new(1.0, color(ui, Tone::FormFieldEdge)), StrokeKind::Inside);
            let sw = (width - 8.0) / 3.0;
            for (idx, (step_num, key)) in [
                (1u8, "build-ai-wizard-step-provider"),
                (2u8, "build-ai-wizard-step-identity"),
                (3u8, "build-ai-wizard-step-config"),
            ]
            .into_iter()
            .enumerate()
            {
                let active = wiz.step == step_num;
                let done = wiz.step > step_num;
                let cell = Rect::from_min_size(pos2(bar.left() + 4.0 + idx as f32 * sw, bar.top() + 4.0), vec2(sw, 28.0));
                let resp = ui.interact(cell, Id::new(("ai-wiz-step", step_num)), Sense::click());
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if active {
                    ui.painter().rect(cell, 6, color(ui, Tone::FormCard), Stroke::new(1.5, color(ui, Tone::FormAccent)), StrokeKind::Inside);
                }
                let lbl = format!(
                    "{}  {}",
                    if done { "✓".to_string() } else { step_num.to_string() },
                    fullapp_i18n::tr(&crate::LOCALE, key)
                );
                kit::text(
                    ui,
                    cell.center(),
                    Align2::CENTER_CENTER,
                    &lbl,
                    if active { kit::semibold(12.0) } else { kit::regular(12.0) },
                    color(ui, if active || done { Tone::FormText } else { Tone::FormTextMuted }),
                );
                if resp.clicked() {
                    wiz.step = step_num;
                }
            }

            kit::space(ui, 18.0);

            match wiz.step {
                1 => {
                    let lr = kit::row(ui, 20.0);
                    kit::text_at(ui, x, lr.center().y, &t!("build-ai-wizard-step-provider"), kit::semibold(12.5), color(ui, Tone::FormText));
                    kit::space(ui, 8.0);
                    let card_w = (width - 10.0) / 2.0;
                    for pair in ALL_PROVIDERS.chunks(2) {
                        let r = kit::row(ui, 48.0);
                        for (col_idx, &p) in pair.iter().enumerate() {
                            let selected = wiz.provider == p;
                            let cr = Rect::from_min_size(pos2(x + col_idx as f32 * (card_w + 10.0), r.top()), vec2(card_w, 44.0));
                            let resp = ui.interact(cr, Id::new(("ai-wiz-p", p.key())), Sense::click());
                            if resp.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            ui.painter().rect(
                                cr,
                                8,
                                if selected {
                                    color(ui, Tone::FormAccent).gamma_multiply(0.10)
                                } else if resp.hovered() {
                                    color(ui, Tone::FormHover)
                                } else {
                                    color(ui, Tone::FormSurface)
                                },
                                Stroke::new(if selected { 1.5 } else { 1.0 }, color(ui, if selected { Tone::FormAccent } else { Tone::FormFieldEdge })),
                                StrokeKind::Inside,
                            );
                            let lr_icon = Rect::from_center_size(pos2(cr.left() + 20.0, cr.center().y), vec2(18.0, 18.0));
                            logo(ui, p, lr_icon);
                            kit::text_at(ui, lr_icon.right() + 10.0, cr.center().y, p.label(), kit::semibold(12.5), color(ui, Tone::FormText));
                            if selected {
                                ui.painter().circle_filled(pos2(cr.right() - 16.0, cr.center().y), 7.5, color(ui, Tone::FormAccent));
                                kit::text(ui, pos2(cr.right() - 16.0, cr.center().y), Align2::CENTER_CENTER, "✓", kit::bold(10.0), color(ui, Tone::AccentText));
                            }
                            if resp.clicked() {
                                wiz.provider = p;
                                let existing = ai.config.provider(p);
                                wiz.display_name = existing.resolved_display_name(p);
                                wiz.accent_color = existing.accent_color;
                                wiz.transport = existing.transport;
                                wiz.binary_path = existing.binary_path;
                            }
                        }
                        kit::space(ui, 6.0);
                    }
                }
                2 => {
                    setting_field_row(
                        ui,
                        x,
                        right,
                        Id::new("ai-wiz-display-name"),
                        &t!("build-ai-display-name"),
                        &t!("build-ai-wizard-label-desc"),
                        &mut wiz.display_name,
                        wiz.provider.label(),
                        false,
                    );
                    let acc_desc = t!("build-ai-wizard-accent-desc");
                    let acc_w = (width - 150.0).max(160.0);
                    let acc_h = kit::paragraph_height(ui, &acc_desc, kit::regular(11.0), acc_w, 15.0).max(15.0);
                    let ar = kit::row(ui, (18.0 + 3.0 + acc_h).max(36.0));
                    kit::text_at(ui, x, ar.top() + 8.0, &t!("build-ai-accent-color"), kit::semibold(12.0), color(ui, Tone::FormText));
                    kit::paragraph(ui, pos2(x, ar.top() + 20.0), &acc_desc, kit::regular(11.0), color(ui, Tone::FormTextMuted), acc_w, 15.0);
                    let mut sx = right - 10.0;
                    for &hex in ACCENT_PALETTE.iter().rev() {
                        let col = parse_hex_color(hex, color(ui, Tone::FormAccent));
                        let selected = wiz
                            .accent_color
                            .as_deref()
                            .unwrap_or(wiz.provider.default_accent_hex())
                            .eq_ignore_ascii_case(hex);
                        let sw_r = Rect::from_center_size(pos2(sx, ar.center().y), vec2(22.0, 22.0));
                        let resp = ui.interact(sw_r, Id::new(("ai-wiz-accent", hex)), Sense::click());
                        if resp.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if selected {
                            ui.painter().circle_stroke(sw_r.center(), 9.5, Stroke::new(1.5, color(ui, Tone::FormText)));
                        }
                        ui.painter().circle_filled(sw_r.center(), 6.5, col);
                        if resp.clicked() {
                            wiz.accent_color = Some(hex.to_string());
                        }
                        sx -= 26.0;
                    }
                }
                _ => {
                    let tr_opts = [
                        t!("build-ai-transport-auto"),
                        t!("build-ai-transport-cli"),
                        t!("build-ai-transport-api"),
                    ];
                    let tr_refs: Vec<&str> = tr_opts.iter().map(String::as_str).collect();
                    let cur = match wiz.transport {
                        Transport::Auto => 0,
                        Transport::Cli => 1,
                        Transport::Api => 2,
                    };
                    if let Some(p) = setting_select_row(
                        ui,
                        x,
                        right,
                        Id::new("ai-wiz-transport"),
                        &t!("build-ai-transport"),
                        &t!("build-ai-wizard-transport-desc"),
                        cur,
                        &tr_refs,
                    ) {
                        wiz.transport = Transport::ALL[p];
                    }
                    setting_field_row(
                        ui,
                        x,
                        right,
                        Id::new("ai-wiz-bin"),
                        &t!("build-ai-binary-path"),
                        &t!("build-ai-binary-path-desc"),
                        &mut wiz.binary_path,
                        &t!("build-ai-wizard-automatic"),
                        false,
                    );
                    setting_field_row(
                        ui,
                        x,
                        right,
                        Id::new("ai-wiz-key"),
                        &t!("build-ai-api-key"),
                        &t!("build-ai-api-key-help", env = wiz.provider.api_env_var()),
                        &mut wiz.api_key,
                        wiz.provider.api_key_hint(),
                        true,
                    );
                }
            }

            section_rule(ui, x, right);

            // Footer buttons
            let fr = kit::row(ui, 32.0);
            let next_lbl = if wiz.step < 3 { t!("build-ai-wizard-next") } else { t!("build-ai-wizard-save") };
            let next_w = kit::width(ui, &next_lbl, kit::semibold(12.0)) + 28.0;
            let next_r = Rect::from_min_size(pos2(right - next_w, fr.top()), vec2(next_w, 32.0));
            if kit::primary_button(ui, next_r, '\0', &next_lbl, Id::new("ai-wiz-next"), true).clicked() {
                if wiz.step < 3 {
                    wiz.step += 1;
                } else {
                    finish = true;
                    keep_open = false;
                }
            }
            let back_lbl = if wiz.step > 1 { t!("build-ai-wizard-back") } else { t!("cancel") };
            let back_w = kit::width(ui, &back_lbl, kit::regular(12.0)) + 24.0;
            let back_r = Rect::from_min_size(pos2(next_r.left() - 8.0 - back_w, fr.top()), vec2(back_w, 32.0));
            if kit::button_look(ui, back_r, '\0', &back_lbl, Id::new("ai-wiz-back"), true, kit::regular(12.0), kit::ButtonLook::outlined()).clicked() {
                if wiz.step > 1 {
                    wiz.step -= 1;
                } else {
                    keep_open = false;
                }
            }
        });

    if finish {
        let p = wiz.provider;
        let idx = p.index();
        {
            let pcfg = ai.config.provider_mut(p);
            pcfg.removed = false;
            pcfg.enabled = true;
            pcfg.display_name = wiz.display_name.trim().to_string();
            pcfg.accent_color = wiz.accent_color;
            pcfg.transport = wiz.transport;
            pcfg.binary_path = wiz.binary_path.trim().to_string();
        }
        if !wiz.api_key.trim().is_empty() && save_api_key(p, wiz.api_key.trim()).is_ok() {
            ai.api_key_drafts[idx] = wiz.api_key.trim().to_string();
            ai.api_key_stored[idx] = true;
            ai.status.lock().unwrap()[idx].api_key = Some(wiz.api_key.trim().to_string());
        }
        ai.select_provider(p);
        ai.inspect_provider = idx;
        check_all(ai, ctx);
    } else if keep_open {
        ai.add_wizard = Some(wiz);
    }
}
