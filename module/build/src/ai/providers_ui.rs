use crate::ai::builder::{
    check_all, gemini_trusts, in_terminal, line, project_dir, rules, rules_key, short, split_rule,
    test_provider, trust_for_gemini, AddProviderWizard, Agent, AiBuilder, Role, Status, RULES_HELP,
};
use crate::editor::Editor;
use crate::run::localrun::LocalRun;
use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontId, Rect, RichText, Sense, Stroke, StrokeKind, Ui};
use fullapp_agent::provider::{
    clear_api_key, env_api_key, save_api_key, FollowUpMode, ProviderId, ReasoningEffort,
    SendShortcut, ToolCallsDisplay, Transport, ALL_PROVIDERS,
};
use fullapp_i18n::t;
use fullapp_theme::{color as hue, Role as Tone};
use std::path::Path;

const MASTER_DETAIL_MIN_WIDTH: f32 = 480.0;

const ACCENT_PALETTE: [(&str, &str); 5] = [
    ("Amber", "#D97706"),
    ("Emerald", "#10A37F"),
    ("Blue", "#3B82F6"),
    ("Violet", "#8B5CF6"),
    ("Rose", "#E11D48"),
];

pub fn parse_hex_color(hex: &str, fallback: Color32) -> Color32 {
    let h = hex.trim().trim_start_matches('#');
    if h.len() != 6 {
        return fallback;
    }
    let r = u8::from_str_radix(&h[0..2], 16).ok();
    let g = u8::from_str_radix(&h[2..4], 16).ok();
    let b = u8::from_str_radix(&h[4..6], 16).ok();
    match (r, g, b) {
        (Some(r), Some(g), Some(b)) => Color32::from_rgb(r, g, b),
        _ => fallback,
    }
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
        || lower.contains("sol")
        || lower.contains("flash")
        || lower.contains("mini")
        || lower.contains("haiku")
}

fn draw_toggle_switch(ui: &mut Ui, id: impl std::hash::Hash, on: bool) -> egui::Response {
    ui.push_id(id, |ui| {
        let (rect, resp) = ui.allocate_exact_size(vec2(32.0, 18.0), Sense::click());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let fill = if on {
            hue(ui, Tone::Accent)
        } else {
            hue(ui, Tone::Line)
        };
        ui.painter().rect_filled(rect, 9.0, fill);
        let knob_x = if on { rect.right() - 9.0 } else { rect.left() + 9.0 };
        ui.painter()
            .circle_filled(pos2(knob_x, rect.center().y), 6.5, Color32::WHITE);
        resp
    })
    .inner
}

pub fn panel(
    local: &mut LocalRun,
    ai: &mut AiBuilder,
    editor: &mut Editor,
    ui: &mut Ui,
    project_context: bool,
) {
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
    if !project_context && ai.settings_tab > 1 {
        ai.settings_tab = 0;
    }

    let [muted, raised, line_col, accent, text] = fullapp_theme::colors(
        ui,
        [
            Tone::TextMuted,
            Tone::SurfaceRaised,
            Tone::Line,
            Tone::Accent,
            Tone::Text,
        ],
    );

    // Top bar: T3 Code-style segmented tabs + refresh status
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let tabs: &[(&str, usize)] = if project_context {
            &[
                ("build-ai-tab-providers", 0),
                ("build-ai-tab-chat", 1),
                ("build-ai-tab-permissions", 2),
            ]
        } else {
            &[("build-ai-tab-providers", 0), ("build-ai-tab-chat", 1)]
        };
        egui::Frame::new()
            .fill(raised)
            .stroke(Stroke::new(1.0, line_col))
            .corner_radius(CornerRadius::same(7))
            .inner_margin(egui::Margin::same(3))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    for &(key, idx) in tabs {
                        let active = ai.settings_tab == idx;
                        let label = fullapp_i18n::tr(&crate::LOCALE, key);
                        let btn = egui::Button::new(
                            RichText::new(label)
                                .size(12.0)
                                .color(if active { hue(ui, Tone::AccentText) } else { muted }),
                        )
                        .fill(if active { accent } else { Color32::TRANSPARENT })
                        .stroke(Stroke::NONE)
                        .corner_radius(CornerRadius::same(5))
                        .min_size(vec2(0.0, 24.0));
                        if ui.add(btn).clicked() {
                            ai.settings_tab = idx;
                        }
                    }
                });
            });

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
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
            if checking {
                ui.spinner();
            }
            if ui
                .add_enabled(
                    !checking,
                    egui::Button::new(
                        RichText::new(format!("↻ {checked_label}"))
                            .size(11.5)
                            .color(muted),
                    )
                    .fill(Color32::TRANSPARENT)
                    .stroke(Stroke::new(1.0, line_col))
                    .corner_radius(CornerRadius::same(6)),
                )
                .on_hover_text(t!("build-ai-check-again"))
                .clicked()
            {
                check_all(ai, &ctx);
            }
        });
    });

    ui.add_space(6.0);
    ui.label(RichText::new(t!("build-ai-providers-subtitle")).color(muted).size(11.5));
    ui.add_space(10.0);

    match ai.settings_tab {
        0 => providers_tab(local, ai, editor, ui, project_context),
        1 => chat_settings_tab(ai, ui),
        _ => permissions_tab(ai, editor, ui),
    }

    // 3-step T3 Code Add Provider Wizard modal
    add_provider_wizard_modal(ai, &ctx, text, muted, line_col, accent);
}

fn providers_tab(
    local: &mut LocalRun,
    ai: &mut AiBuilder,
    editor: &mut Editor,
    ui: &mut Ui,
    project_context: bool,
) {
    let ctx = ui.ctx().clone();
    let statuses = ai.status.lock().unwrap().clone();
    let dir = project_dir(local, editor);
    let mut do_test: Option<ProviderId> = None;
    let avail_w = ui.available_width();
    let [card_fill, line_col] = fullapp_theme::colors(ui, [Tone::SurfaceRaised, Tone::Line]);

    ui.horizontal(|ui| {
        ui.label(RichText::new(t!("build-ai-providers-title")).strong().size(13.5));
        if ui
            .add(
                egui::Button::new(RichText::new("+").size(13.0).strong())
                    .fill(Color32::TRANSPARENT)
                    .stroke(Stroke::new(1.0, line_col))
                    .corner_radius(CornerRadius::same(5))
                    .min_size(vec2(22.0, 22.0)),
            )
            .on_hover_text(t!("build-ai-add-provider"))
            .clicked()
        {
            let active = ProviderId::from_index(ai.inspect_provider);
            ai.add_wizard = Some(AddProviderWizard::open_for(active, &ai.config));
        }
    });
    ui.add_space(6.0);

    if avail_w >= MASTER_DETAIL_MIN_WIDTH {
        let list_w = (avail_w * 0.34).clamp(196.0, 260.0);
        egui::Frame::new()
            .fill(card_fill)
            .stroke(Stroke::new(1.0, line_col))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(egui::Margin::same(0))
            .show(ui, |ui| {
                ui.set_width(avail_w);
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    let list_resp = ui.allocate_ui_with_layout(
                        vec2(list_w, 0.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            egui::Frame::new()
                                .inner_margin(egui::Margin::same(8))
                                .show(ui, |ui| {
                                    provider_list(ai, &statuses, ui);
                                });
                        },
                    );
                    let divider_x = list_resp.response.rect.right();
                    let detail_w = (avail_w - list_w - 2.0).max(240.0);
                    let detail_resp = ui.allocate_ui_with_layout(
                        vec2(detail_w, 0.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            egui::Frame::new()
                                .inner_margin(egui::Margin::same(14))
                                .show(ui, |ui| {
                                    ui.set_width((detail_w - 28.0).max(200.0));
                                    let inspected = ProviderId::from_index(ai.inspect_provider);
                                    provider_detail(
                                        ai,
                                        &statuses[inspected.index()],
                                        inspected,
                                        &dir,
                                        project_context,
                                        &mut do_test,
                                        ui,
                                    );
                                });
                        },
                    );
                    let top = list_resp.response.rect.top().min(detail_resp.response.rect.top());
                    let bottom = list_resp
                        .response
                        .rect
                        .bottom()
                        .max(detail_resp.response.rect.bottom());
                    ui.painter()
                        .vline(divider_x, top..=bottom, Stroke::new(1.0, line_col));
                });
            });
    } else {
        egui::Frame::new()
            .fill(card_fill)
            .stroke(Stroke::new(1.0, line_col))
            .corner_radius(CornerRadius::same(9))
            .inner_margin(egui::Margin::same(10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                provider_list(ai, &statuses, ui);
                ui.add_space(8.0);
                ui.separator();
                ui.add_space(8.0);
                let inspected = ProviderId::from_index(ai.inspect_provider);
                provider_detail(
                    ai,
                    &statuses[inspected.index()],
                    inspected,
                    &dir,
                    project_context,
                    &mut do_test,
                    ui,
                );
            });
    }

    if let Some(provider) = do_test {
        test_provider(ai, provider, &ctx);
    }
}

fn provider_status_subtitle(ai: &AiBuilder, provider: ProviderId, status: &Status, ui: &Ui) -> (String, Color32) {
    let i = provider.index();
    let has_key = ai.api_key_stored[i] || (ai.config_loaded && env_api_key(provider).is_some());
    if !status.looked && !has_key {
        (t!("build-ai-badge-checking"), hue(ui, Tone::TextMuted))
    } else if status.path.is_some() && status.signed_in == Some(true) {
        let text = if !status.plan.is_empty() {
            t!("build-ai-authenticated-plan", plan = status.plan.as_str())
        } else if has_key {
            t!("build-ai-badge-cli-api-ready")
        } else {
            t!("build-ai-badge-cli-signed-in")
        };
        (text, hue(ui, Tone::Success))
    } else if has_key {
        (t!("build-ai-badge-api-ready"), hue(ui, Tone::Success))
    } else if status.path.is_some() && status.signed_in == Some(false) {
        (t!("build-ai-badge-sign-in-needed"), hue(ui, Tone::BuildStudioYellow))
    } else if status.path.is_some() {
        (t!("build-ai-badge-cli-installed"), hue(ui, Tone::TextMuted))
    } else {
        (t!("build-ai-badge-not-set-up"), hue(ui, Tone::TextMuted))
    }
}

fn provider_list(ai: &mut AiBuilder, statuses: &[Status], ui: &mut Ui) {
    let [hover_col, sel_col, accent, text, muted, faint, line] = fullapp_theme::colors(
        ui,
        [
            Tone::Hover,
            Tone::BuildStudioChipOn,
            Tone::Accent,
            Tone::Text,
            Tone::TextMuted,
            Tone::TextFaint,
            Tone::Line,
        ],
    );
    ui.spacing_mut().item_spacing.y = 4.0;
    for provider in ALL_PROVIDERS {
        let i = provider.index();
        let pcfg = ai.config.provider(provider);
        let is_active = ai.sel == i;
        let is_inspected = ai.inspect_provider == i;
        let enabled = pcfg.enabled;
        let (subtitle, sub_color) = provider_status_subtitle(ai, provider, &statuses[i], ui);
        let ver = compact_version(&statuses[i].version);
        let accent_dot = parse_hex_color(pcfg.resolved_accent_hex(provider), accent);

        let row_w = ui.available_width();
        let (rect, row_resp) = ui.allocate_exact_size(vec2(row_w, 56.0), Sense::click());
        let switch_rect = Rect::from_center_size(
            pos2(rect.right() - 22.0, rect.center().y),
            vec2(32.0, 18.0),
        );
        let switch_resp = ui.interact(switch_rect.expand(3.0), ui.id().with(("ai_prov_sw", i)), Sense::click());

        let fill = if is_inspected {
            sel_col
        } else if row_resp.hovered() || switch_resp.hovered() {
            hover_col
        } else {
            Color32::TRANSPARENT
        };
        let stroke = if is_inspected {
            Stroke::new(1.5, accent)
        } else {
            Stroke::NONE
        };
        ui.painter()
            .rect(rect, CornerRadius::same(8), fill, stroke, StrokeKind::Inside);

        // Provider icon badge with accent tint
        let badge_rect = Rect::from_center_size(pos2(rect.left() + 18.0, rect.top() + 20.0), vec2(20.0, 20.0));
        ui.painter()
            .rect_filled(badge_rect, CornerRadius::same(5), accent_dot.gamma_multiply(0.18));
        let glyph = match provider {
            ProviderId::Claude => "C",
            ProviderId::Codex => "O",
            ProviderId::Gemini => "G",
            ProviderId::Antigravity => "A",
        };
        ui.painter().text(
            badge_rect.center(),
            Align2::CENTER_CENTER,
            glyph,
            FontId::new(11.0, crate::render::bold_family()),
            accent_dot,
        );

        let tx = rect.left() + 34.0;
        let max_text_w = (switch_rect.left() - 8.0 - tx).max(60.0);
        let title_str = pcfg.resolved_short_name(provider);
        let title_galley = ui.painter().layout_no_wrap(
            title_str.clone(),
            FontId::new(12.5, crate::render::bold_family()),
            if enabled { text } else { muted },
        );
        let title_w = title_galley.size().x;
        ui.painter()
            .galley(pos2(tx, rect.top() + 10.0), title_galley, text);

        if !ver.is_empty() && title_w + 46.0 < max_text_w {
            ui.painter().text(
                pos2(tx + title_w + 6.0, rect.top() + 17.5),
                Align2::LEFT_CENTER,
                &ver,
                FontId::proportional(10.5),
                faint,
            );
        }
        if is_active {
            ui.painter()
                .circle_filled(pos2(rect.left() + 8.0, rect.top() + 10.0), 3.0, accent);
        }

        let mut sub_job = egui::text::LayoutJob::simple(
            subtitle,
            FontId::proportional(10.5),
            if enabled { sub_color } else { faint },
            max_text_w,
        );
        sub_job.wrap.max_rows = 2;
        let sub_galley = ui.painter().layout_job(sub_job);
        ui.painter()
            .galley(pos2(tx, rect.top() + 27.0), sub_galley, sub_color);

        // Toggle switch
        let sw_fill = if enabled { accent } else { line };
        ui.painter().rect_filled(switch_rect, 9.0, sw_fill);
        let knob_x = if enabled {
            switch_rect.right() - 9.0
        } else {
            switch_rect.left() + 9.0
        };
        ui.painter()
            .circle_filled(pos2(knob_x, switch_rect.center().y), 6.5, Color32::WHITE);

        if switch_resp.hovered() || row_resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if switch_resp.clicked() {
            ai.config.set_enabled(provider, !enabled);
            ai.save_config();
            ai.inspect_provider = i;
        } else if row_resp.clicked() {
            ai.inspect_provider = i;
        }
    }

    ui.add_space(6.0);
    ui.separator();
    ui.add_space(6.0);
    if ui
        .add_sized(
            [ui.available_width(), 30.0],
            egui::Button::new(RichText::new(format!("+  {}", t!("build-ai-add-provider"))).size(12.0).color(muted))
                .fill(Color32::TRANSPARENT)
                .stroke(Stroke::NONE),
        )
        .clicked()
    {
        let active = ProviderId::from_index(ai.inspect_provider);
        ai.add_wizard = Some(AddProviderWizard::open_for(active, &ai.config));
    }
}

fn provider_detail(
    ai: &mut AiBuilder,
    status: &Status,
    provider: ProviderId,
    dir: &Path,
    project_context: bool,
    do_test: &mut Option<ProviderId>,
    ui: &mut Ui,
) {
    let i = provider.index();
    let cli = provider.cli();
    let is_active = ai.sel == i;
    let [text, muted, faint, ok, warn, accent, accent_text, border, bg] = fullapp_theme::colors(
        ui,
        [
            Tone::Text,
            Tone::TextMuted,
            Tone::TextFaint,
            Tone::Success,
            Tone::BuildStudioYellow,
            Tone::Accent,
            Tone::AccentText,
            Tone::Line,
            Tone::SurfacePanel,
        ],
    );

    // 1. Status Header (T3 Code style)
    ui.horizontal(|ui| {
        let name = ai.config.provider(provider).resolved_display_name(provider);
        ui.label(RichText::new(name).strong().size(14.5).color(text));
        let ver = compact_version(&status.version);
        if !ver.is_empty() {
            ui.label(RichText::new(ver).size(11.5).color(faint));
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if is_active {
                egui::Frame::new()
                    .fill(ok.gamma_multiply(0.16))
                    .stroke(Stroke::new(1.0, ok.gamma_multiply(0.5)))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(egui::Margin::symmetric(8, 2))
                    .show(ui, |ui| {
                        ui.label(RichText::new(t!("build-ai-active")).size(11.0).strong().color(ok));
                    });
            } else if ui
                .add(
                    egui::Button::new(
                        RichText::new(t!("build-ai-set-active-provider"))
                            .size(11.5)
                            .color(accent_text),
                    )
                    .fill(accent)
                    .corner_radius(CornerRadius::same(6)),
                )
                .clicked()
            {
                ai.config.set_enabled(provider, true);
                ai.select_provider(provider);
            }
        });
    });

    ui.add_space(6.0);
    let (status_line, status_col) = provider_status_subtitle(ai, provider, status, ui);
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(t!("build-ai-status-heading")).size(11.5).strong().color(muted));
        ui.label(RichText::new(status_line).size(11.5).color(status_col));
    });
    ui.add_space(6.0);

    // Action row: Test connection / Sign in / Install / Docs
    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(
                !status.testing,
                egui::Button::new(
                    RichText::new(if status.testing {
                        t!("build-ai-testing")
                    } else {
                        t!("build-ai-test-connection")
                    })
                    .size(11.5),
                )
                .corner_radius(CornerRadius::same(6)),
            )
            .clicked()
        {
            *do_test = Some(provider);
        }
        if status.testing {
            ui.spinner();
        }
        if status.path.is_none() {
            if ui
                .button(RichText::new(t!("build-ai-install-cli", agent = cli.name())).size(11.5))
                .clicked()
            {
                in_terminal(dir, cli.install());
            }
            if ui
                .button(RichText::new(t!("build-ai-copy-install")).size(11.5))
                .clicked()
            {
                ui.ctx().copy_text(cli.install().into());
            }
        } else {
            let (cmd, _) = cli.sign_in();
            if ui
                .button(RichText::new(t!("build-ai-sign-in-to", agent = cli.name())).size(11.5))
                .clicked()
            {
                in_terminal(dir, cmd);
            }
        }
        if ui
            .button(RichText::new(t!("build-ai-open-website")).size(11.5))
            .clicked()
        {
            ui.ctx().open_url(egui::OpenUrl::new_tab(cli.docs()));
        }
        if provider == ProviderId::Gemini && project_context && status.path.is_some() {
            if gemini_trusts(dir) {
                ui.label(RichText::new(t!("build-ai-folder-trusted")).color(ok).size(11.0));
            } else if ui
                .button(RichText::new(t!("build-ai-trust-this-folder")).size(11.5))
                .clicked()
            {
                let msg = match trust_for_gemini(dir) {
                    Ok(()) => t!("build-ai-gemini-trusted-this-project-folder"),
                    Err(e) => t!("build-ai-couldnt-trust-folder", error = e.to_string()),
                };
                ai.chat.lock().unwrap().push(line(Role::Info, msg));
            }
        }
    });

    if let Some((passed, msg)) = &status.test {
        ui.add_space(4.0);
        let col = if *passed { ok } else { hue(ui, Tone::BuildStudioRed) };
        let icon = if *passed { "✔" } else { "✗" };
        ui.label(RichText::new(format!("{icon} {msg}")).color(col).size(11.5));
    }

    ui.add_space(10.0);
    ui.separator();
    ui.add_space(8.0);

    // 2. Identity: Display name + Accent color
    let mut cfg_changed = false;
    {
        let pcfg = ai.config.provider_mut(provider);
        ui.horizontal(|ui| {
            ui.label(RichText::new(t!("build-ai-display-name")).size(12.0).color(text));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add(
                        egui::TextEdit::singleline(&mut pcfg.display_name)
                            .hint_text(provider.label())
                            .desired_width(200.0),
                    )
                    .changed()
                {
                    cfg_changed = true;
                }
            });
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(t!("build-ai-accent-color")).size(12.0).color(text));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                for &(_label, hex) in ACCENT_PALETTE.iter().rev() {
                    let col = parse_hex_color(hex, accent);
                    let selected = pcfg.resolved_accent_hex(provider).eq_ignore_ascii_case(hex);
                    let (r, resp) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::click());
                    if selected {
                        ui.painter().circle_stroke(r.center(), 8.5, Stroke::new(1.5, text));
                    }
                    ui.painter().circle_filled(r.center(), 6.0, col);
                    if resp.clicked() {
                        pcfg.accent_color = Some(hex.to_string());
                        cfg_changed = true;
                    }
                }
            });
        });
    }

    ui.add_space(10.0);
    ui.separator();
    ui.add_space(8.0);

    // 3. Runtime section (T3 Code style: Transport, Binary path, Config dir, Launch args)
    ui.label(RichText::new(t!("build-ai-runtime-heading")).strong().size(12.5).color(text));
    ui.add_space(6.0);

    // Transport segmented toggle
    ui.horizontal(|ui| {
        ui.label(RichText::new(t!("build-ai-transport")).size(12.0).color(muted));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let mut transport = ai.config.transport_for(provider);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for option in Transport::ALL {
                    let selected = transport == option;
                    let label = match option {
                        Transport::Auto => t!("build-ai-transport-auto"),
                        Transport::Cli => t!("build-ai-transport-cli"),
                        Transport::Api => t!("build-ai-transport-api"),
                    };
                    let btn = egui::Button::new(
                        RichText::new(label)
                            .size(11.5)
                            .color(if selected { accent_text } else { muted }),
                    )
                    .fill(if selected { accent } else { bg })
                    .stroke(Stroke::new(1.0, if selected { accent } else { border }))
                    .corner_radius(CornerRadius::same(6));
                    if ui.add(btn).clicked() && !selected {
                        transport = option;
                        ai.config.set_transport(provider, transport);
                        cfg_changed = true;
                    }
                }
            });
        });
    });

    ui.add_space(6.0);
    {
        let pcfg = ai.config.provider_mut(provider);
        let (cfg_env_name, cfg_dir_hint) = provider.config_dir_env();
        let field_w = 210.0;

        // Binary path
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new(t!("build-ai-binary-path")).size(12.0).color(text));
                ui.label(RichText::new(t!("build-ai-binary-path-desc")).size(10.5).color(faint));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add(
                        egui::TextEdit::singleline(&mut pcfg.binary_path)
                            .hint_text(cli.bin())
                            .desired_width(field_w),
                    )
                    .changed()
                {
                    cfg_changed = true;
                }
            });
        });
        ui.add_space(6.0);

        // Config dir (CODEX_HOME / CLAUDE_CONFIG_DIR / etc.)
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(t!("build-ai-config-dir-path", var = cfg_env_name))
                        .size(12.0)
                        .color(text),
                );
                ui.label(RichText::new(t!("build-ai-config-dir-desc")).size(10.5).color(faint));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add(
                        egui::TextEdit::singleline(&mut pcfg.config_dir)
                            .hint_text(cfg_dir_hint)
                            .desired_width(field_w),
                    )
                    .changed()
                {
                    cfg_changed = true;
                }
            });
        });
        ui.add_space(6.0);

        // Launch arguments
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new(t!("build-ai-launch-args")).size(12.0).color(text));
                ui.label(RichText::new(t!("build-ai-launch-args-desc")).size(10.5).color(faint));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add(
                        egui::TextEdit::singleline(&mut pcfg.launch_args)
                            .hint_text("--flag value")
                            .desired_width(field_w),
                    )
                    .changed()
                {
                    cfg_changed = true;
                }
            });
        });
    }

    ui.add_space(10.0);
    ui.separator();
    ui.add_space(8.0);

    // 4. Environment: API key (Keychain) + Custom Variables
    ui.label(RichText::new(t!("build-ai-environment-heading")).strong().size(12.5).color(text));
    ui.add_space(4.0);
    let env_present = ai.config_loaded && env_api_key(provider).is_some();
    ui.label(
        RichText::new(t!("build-ai-api-key-help", env = provider.api_env_var()))
            .color(faint)
            .size(11.0),
    );
    ui.add_space(4.0);
    let show_id = ui.id().with(("ai_api_key_show", i));
    let mut show_key = ui.ctx().data(|d| d.get_temp::<bool>(show_id)).unwrap_or(false);
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut ai.api_key_drafts[i])
                .password(!show_key)
                .hint_text(provider.api_key_hint())
                .desired_width((ui.available_width() - 160.0).clamp(110.0, 260.0)),
        );
        if ui
            .small_button(if show_key { t!("build-ai-hide") } else { t!("build-ai-show") })
            .clicked()
        {
            show_key = !show_key;
            ui.ctx().data_mut(|d| d.insert_temp(show_id, show_key));
        }
        if ui.button(t!("build-ai-save-key")).clicked() {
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
        if ai.api_key_stored[i] && ui.small_button(t!("build-ai-clear-key")).clicked() {
            clear_api_key(provider);
            ai.api_key_drafts[i].clear();
            ai.api_key_stored[i] = false;
            ai.status.lock().unwrap()[i].api_key = None;
            ai.api_key_feedback[i] = Some((true, t!("build-ai-api-key-cleared")));
        }
    });
    if let Some((passed, msg)) = &ai.api_key_feedback[i] {
        ui.label(
            RichText::new(msg)
                .color(if *passed { ok } else { warn })
                .size(11.0),
        );
    } else if ai.api_key_stored[i] {
        ui.label(RichText::new(t!("build-ai-api-key-in-keychain")).color(ok).size(11.0));
    } else if env_present {
        ui.label(
            RichText::new(t!("build-ai-api-key-from-env", env = provider.api_env_var()))
                .color(ok)
                .size(11.0),
        );
    }

    // Custom environment variables (T3 Code style)
    ui.add_space(8.0);
    {
        let pcfg = ai.config.provider_mut(provider);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new(t!("build-ai-variables")).size(12.0).color(text));
                ui.label(RichText::new(t!("build-ai-variables-desc")).size(10.5).color(faint));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add(
                        egui::Button::new(RichText::new(format!("+ {}", t!("build-ai-add-variable"))).size(11.5))
                            .corner_radius(CornerRadius::same(6)),
                    )
                    .clicked()
                {
                    pcfg.env_vars.push((String::new(), String::new()));
                    cfg_changed = true;
                }
            });
        });
        let mut remove_var: Option<usize> = None;
        for (idx, (k, v)) in pcfg.env_vars.iter_mut().enumerate() {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui
                    .add(egui::TextEdit::singleline(k).hint_text("KEY").desired_width(130.0))
                    .changed()
                {
                    cfg_changed = true;
                }
                ui.label(RichText::new("=").color(faint));
                if ui
                    .add(
                        egui::TextEdit::singleline(v)
                            .hint_text("value")
                            .desired_width((ui.available_width() - 32.0).max(90.0)),
                    )
                    .changed()
                {
                    cfg_changed = true;
                }
                if ui.small_button("×").clicked() {
                    remove_var = Some(idx);
                }
            });
        }
        if let Some(idx) = remove_var {
            pcfg.env_vars.remove(idx);
            cfg_changed = true;
        }
    }

    ui.add_space(10.0);
    ui.separator();
    ui.add_space(8.0);

    // 5. Models section (T3 Code Screenshot 5: filter, disable all, count, add custom, stars, reorder, toggles, hidden from picker)
    ui.label(RichText::new(t!("build-ai-models-heading")).strong().size(12.5).color(text));
    ui.label(RichText::new(t!("build-ai-models-desc")).size(10.5).color(faint));
    ui.add_space(6.0);

    let ordered = ai.config.provider(provider).ordered_models(provider, &status.models);
    let hidden_count = ordered
        .iter()
        .filter(|m| ai.config.provider(provider).is_hidden(m))
        .count();
    let total_count = ordered.len();
    let all_hidden = total_count > 0 && hidden_count == total_count;

    // Filter + bulk toggle + count
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut ai.model_filter)
                .hint_text(t!("build-ai-filter-models"))
                .desired_width(160.0),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(t!(
                    "build-ai-models-count",
                    total = total_count,
                    hidden = hidden_count
                ))
                .size(11.0)
                .color(faint),
            );
            let bulk_label = if all_hidden {
                t!("build-ai-enable-all")
            } else {
                t!("build-ai-disable-all")
            };
            if ui
                .add(egui::Button::new(RichText::new(bulk_label).size(11.0).color(muted)).frame(false))
                .clicked()
            {
                let pcfg = ai.config.provider_mut(provider);
                for slug in &ordered {
                    pcfg.set_hidden(slug, !all_hidden);
                }
                cfg_changed = true;
            }
        });
    });

    ui.add_space(6.0);
    // Add custom model row
    ui.horizontal(|ui| {
        let enter = ui
            .add(
                egui::TextEdit::singleline(&mut ai.custom_model_draft)
                    .hint_text(t!("build-ai-custom-model-hint"))
                    .desired_width((ui.available_width() - 130.0).max(120.0)),
            )
            .lost_focus()
            && ui.input(|inp| inp.key_pressed(egui::Key::Enter));
        let add_clicked = ui
            .add_enabled(
                !ai.custom_model_draft.trim().is_empty(),
                egui::Button::new(RichText::new(format!("+ {}", t!("build-ai-add-custom-model"))).size(11.0))
                    .corner_radius(CornerRadius::same(6)),
            )
            .clicked();
        if (add_clicked || enter) && !ai.custom_model_draft.trim().is_empty() {
            let slug = ai.custom_model_draft.trim().to_string();
            if ai.config.provider_mut(provider).add_custom_model(&slug) {
                ai.config.set_model(provider, &slug);
                ai.custom_model_draft.clear();
                cfg_changed = true;
            }
        }
    });

    ui.add_space(6.0);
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

    // Active / Default model shortcut row
    ui.horizontal(|ui| {
        let is_default = current_model.is_empty();
        if ui
            .selectable_label(is_default, RichText::new(t!("build-ai-model-default")).size(11.5))
            .clicked()
            && !is_default
        {
            ai.config.set_model(provider, "");
            cfg_changed = true;
        }
        if !current_model.is_empty() {
            ui.label(
                RichText::new(format!("· {current_model}"))
                    .size(11.0)
                    .color(accent),
            );
        }
    });
    ui.add_space(4.0);

    // Visible models list
    let vis_len = visible_models.len();
    for (idx, slug) in visible_models.iter().enumerate() {
        let is_fav = ai.config.provider(provider).is_favorite(slug);
        let is_custom = ai.config.provider(provider).is_custom(slug);
        let is_selected = current_model == *slug;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            // Star favorite
            let star_txt = if is_fav { "★" } else { "☆" };
            if ui
                .add(
                    egui::Button::new(
                        RichText::new(star_txt)
                            .size(13.0)
                            .color(if is_fav { warn } else { faint }),
                    )
                    .frame(false),
                )
                .on_hover_text(t!("build-ai-star-model"))
                .clicked()
            {
                ai.config.provider_mut(provider).toggle_favorite(slug);
                cfg_changed = true;
            }
            // Click model name to select as active model
            let name_resp = ui.add(
                egui::Button::new(
                    RichText::new(slug)
                        .size(12.0)
                        .color(if is_selected { accent } else { text }),
                )
                .frame(false),
            );
            if name_resp.clicked() {
                ai.config.set_model(provider, slug);
                cfg_changed = true;
            }
            if has_fast_mode_badge(slug) {
                egui::Frame::new()
                    .fill(accent.gamma_multiply(0.12))
                    .corner_radius(CornerRadius::same(4))
                    .inner_margin(egui::Margin::symmetric(5, 1))
                    .show(ui, |ui| {
                        ui.label(RichText::new(t!("build-ai-fast-mode")).size(10.0).color(accent));
                    });
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                if draw_toggle_switch(ui, ("mdl_vis", i, slug), true).clicked() {
                    ai.config.provider_mut(provider).set_hidden(slug, true);
                    cfg_changed = true;
                }
                if is_custom
                    && ui
                        .add(egui::Button::new(RichText::new("×").size(12.0).color(muted)).frame(false))
                        .clicked()
                {
                    ai.config.provider_mut(provider).remove_custom_model(slug);
                    cfg_changed = true;
                }
                if ui
                    .add_enabled(
                        idx + 1 < vis_len,
                        egui::Button::new(RichText::new("↓").size(11.0).color(faint)).frame(false),
                    )
                    .clicked()
                {
                    ai.config.provider_mut(provider).move_model(provider, &status.models, slug, false);
                    cfg_changed = true;
                }
                if ui
                    .add_enabled(
                        idx > 0,
                        egui::Button::new(RichText::new("↑").size(11.0).color(faint)).frame(false),
                    )
                    .clicked()
                {
                    ai.config.provider_mut(provider).move_model(provider, &status.models, slug, true);
                    cfg_changed = true;
                }
            });
        });
    }

    if !hidden_models.is_empty() {
        ui.add_space(8.0);
        ui.label(RichText::new(t!("build-ai-hidden-from-picker")).size(11.0).color(faint));
        ui.add_space(4.0);
        for slug in &hidden_models {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.label(RichText::new("☆").size(12.5).color(faint));
                ui.label(RichText::new(slug).size(11.5).color(faint));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if draw_toggle_switch(ui, ("mdl_hid", i, slug), false).clicked() {
                        ai.config.provider_mut(provider).set_hidden(slug, false);
                        cfg_changed = true;
                    }
                });
            });
        }
    }

    if cfg_changed {
        ai.save_config();
    }
}

fn chat_settings_tab(ai: &mut AiBuilder, ui: &mut Ui) {
    let [card_fill, line_col, text, muted, faint] = fullapp_theme::colors(
        ui,
        [
            Tone::SurfaceRaised,
            Tone::Line,
            Tone::Text,
            Tone::TextMuted,
            Tone::TextFaint,
        ],
    );
    let mut changed = false;

    // 1. Composer card (T3 Code Screenshot 7)
    ui.label(RichText::new(t!("build-ai-chat-composer-heading")).strong().size(13.0).color(text));
    ui.add_space(6.0);
    egui::Frame::new()
        .fill(card_fill)
        .stroke(Stroke::new(1.0, line_col))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            // Send shortcut
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new(t!("build-ai-chat-send-shortcut")).size(12.5).color(text));
                    ui.label(RichText::new(t!("build-ai-chat-send-shortcut-desc")).size(11.0).color(faint));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let cur = ai.config.chat.send_shortcut;
                    let label = match cur {
                        SendShortcut::Enter => t!("build-ai-shortcut-enter"),
                        SendShortcut::CmdEnter => t!("build-ai-shortcut-cmd-enter"),
                    };
                    egui::ComboBox::from_id_salt("ai_chat_send_shortcut")
                        .width(150.0)
                        .selected_text(label)
                        .show_ui(ui, |ui| {
                            if ui
                                .selectable_value(&mut ai.config.chat.send_shortcut, SendShortcut::Enter, t!("build-ai-shortcut-enter"))
                                .changed()
                            {
                                changed = true;
                            }
                            if ui
                                .selectable_value(&mut ai.config.chat.send_shortcut, SendShortcut::CmdEnter, t!("build-ai-shortcut-cmd-enter"))
                                .changed()
                            {
                                changed = true;
                            }
                        });
                });
            });

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(10.0);

            // Default reasoning effort
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new(t!("build-ai-chat-effort")).size(12.5).color(text));
                    ui.label(RichText::new(t!("build-ai-chat-effort-desc")).size(11.0).color(faint));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let label = match ai.config.chat.default_effort {
                        ReasoningEffort::Auto => t!("build-ai-effort-auto"),
                        ReasoningEffort::Low => t!("build-ai-effort-low"),
                        ReasoningEffort::Medium => t!("build-ai-effort-medium"),
                        ReasoningEffort::High => t!("build-ai-effort-high"),
                    };
                    egui::ComboBox::from_id_salt("ai_chat_effort")
                        .width(150.0)
                        .selected_text(label)
                        .show_ui(ui, |ui| {
                            for (val, key) in [
                                (ReasoningEffort::Auto, "build-ai-effort-auto"),
                                (ReasoningEffort::Low, "build-ai-effort-low"),
                                (ReasoningEffort::Medium, "build-ai-effort-medium"),
                                (ReasoningEffort::High, "build-ai-effort-high"),
                            ] {
                                if ui
                                    .selectable_value(
                                        &mut ai.config.chat.default_effort,
                                        val,
                                        fullapp_i18n::tr(&crate::LOCALE, key),
                                    )
                                    .changed()
                                {
                                    changed = true;
                                }
                            }
                        });
                });
            });
        });

    ui.add_space(14.0);

    // 2. Follow-ups card (T3 Code Screenshot 7)
    ui.label(RichText::new(t!("build-ai-chat-followups-heading")).strong().size(13.0).color(text));
    ui.add_space(6.0);
    egui::Frame::new()
        .fill(card_fill)
        .stroke(Stroke::new(1.0, line_col))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new(t!("build-ai-chat-followup-behavior")).size(12.5).color(text));
                    ui.label(RichText::new(t!("build-ai-chat-followup-desc")).size(11.0).color(faint));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let label = match ai.config.chat.follow_up {
                        FollowUpMode::Steer => t!("build-ai-followup-steer"),
                        FollowUpMode::Queue => t!("build-ai-followup-queue"),
                    };
                    egui::ComboBox::from_id_salt("ai_chat_followup")
                        .width(150.0)
                        .selected_text(label)
                        .show_ui(ui, |ui| {
                            if ui
                                .selectable_value(&mut ai.config.chat.follow_up, FollowUpMode::Steer, t!("build-ai-followup-steer"))
                                .changed()
                            {
                                changed = true;
                            }
                            if ui
                                .selectable_value(&mut ai.config.chat.follow_up, FollowUpMode::Queue, t!("build-ai-followup-queue"))
                                .changed()
                            {
                                changed = true;
                            }
                        });
                });
            });
        });

    ui.add_space(14.0);

    // 3. Activity card (T3 Code Screenshot 7: Tool calls in chat)
    ui.label(RichText::new(t!("build-ai-chat-activity-heading")).strong().size(13.0).color(text));
    ui.add_space(6.0);
    egui::Frame::new()
        .fill(card_fill)
        .stroke(Stroke::new(1.0, line_col))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new(t!("build-ai-chat-tool-calls")).size(12.5).color(text));
                    ui.label(RichText::new(t!("build-ai-chat-tool-calls-desc")).size(11.0).color(faint));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let label = match ai.config.chat.tool_calls {
                        ToolCallsDisplay::ShowAll => t!("build-ai-tools-show-all"),
                        ToolCallsDisplay::HideSuccessful => t!("build-ai-tools-hide-successful"),
                        ToolCallsDisplay::Zen => t!("build-ai-tools-zen"),
                    };
                    egui::ComboBox::from_id_salt("ai_chat_tool_calls")
                        .width(160.0)
                        .selected_text(label)
                        .show_ui(ui, |ui| {
                            for (val, key) in [
                                (ToolCallsDisplay::ShowAll, "build-ai-tools-show-all"),
                                (ToolCallsDisplay::HideSuccessful, "build-ai-tools-hide-successful"),
                                (ToolCallsDisplay::Zen, "build-ai-tools-zen"),
                            ] {
                                if ui
                                    .selectable_value(
                                        &mut ai.config.chat.tool_calls,
                                        val,
                                        fullapp_i18n::tr(&crate::LOCALE, key),
                                    )
                                    .changed()
                                {
                                    changed = true;
                                }
                            }
                        });
                });
            });
        });

    let _ = muted;
    if changed {
        ai.save_config();
    }
}

fn permissions_tab(ai: &mut AiBuilder, editor: &mut Editor, ui: &mut Ui) {
    let [card_fill, line_col] = fullapp_theme::colors(ui, [Tone::SurfaceRaised, Tone::Line]);
    let a = Agent::from(fullapp_agent::provider::ProviderId::from_index(ai.sel).cli());
    egui::Frame::new()
        .fill(card_fill)
        .stroke(Stroke::new(1.0, line_col))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(t!("build-ai-mode")).strong());
            let mut mode = crate::core::project_setting::ai::MODE.get(&editor.project);
            for (k, label, note) in [
                ("plan", t!("build-ai-mode-plan"), t!("build-ai-mode-plan-desc")),
                ("edit", t!("build-ai-mode-edit"), t!("build-ai-mode-edit-desc")),
                ("full", t!("build-ai-mode-full"), t!("build-ai-mode-full-desc")),
            ] {
                if ui.radio_value(&mut mode, k.into(), label).on_hover_text(note).changed() {
                    crate::core::project_setting::ai::MODE.set(editor.project.scope(), mode.clone());
                }
            }
            if mode == "full" {
                ui.label(
                    RichText::new(t!("build-ai-full-access-runs-without-confirmation"))
                        .color(hue(ui, Tone::BuildStudioYellow))
                        .size(11.0),
                );
            }
            if a.can_continue() {
                ui.add_space(6.0);
                let mut cont = crate::core::project_setting::ai::CONTINUE.on(&editor.project);
                if ui
                    .checkbox(&mut cont, t!("build-ai-continue-the-conversation-between-messages"))
                    .changed()
                {
                    crate::core::project_setting::ai::CONTINUE.set(editor.project.scope(), cont);
                }
            }
            ui.add_space(6.0);
            let mut chime = crate::core::project_setting::ai::CHIME.on(&editor.project);
            if ui
                .checkbox(&mut chime, t!("build-ai-play-a-chime-when-the"))
                .changed()
            {
                crate::core::project_setting::ai::CHIME.set(editor.project.scope(), chime);
            }
            if chime {
                let names: Vec<String> = ["Glass", "Ping", "Pop", "Hero", "Purr", "Submarine", "Tink"]
                    .into_iter()
                    .map(String::from)
                    .collect();
                let mut chosen = crate::core::project_setting::ai::CHIME_NAME
                    .raw(&editor.project)
                    .cloned()
                    .filter(|name| names.contains(name))
                    .unwrap_or_else(|| fullapp_platform::sound::DEFAULT_SOUND.to_string());
                ui.horizontal(|ui| {
                    ui.label(t!("build-ai-sound"));
                    egui::ComboBox::from_id_salt("ai_chime_name")
                        .selected_text(&chosen)
                        .show_ui(ui, |ui| {
                            for name in &names {
                                if ui.selectable_value(&mut chosen, name.clone(), name).changed() {
                                    crate::core::project_setting::ai::CHIME_NAME
                                        .set(editor.project.scope(), chosen.clone());
                                    fullapp_platform::sound::request_named_turn_chime(
                                        ui.ctx(),
                                        Some(chosen.clone()),
                                    );
                                }
                            }
                        });
                    if ui.small_button(t!("build-ai-preview-sound")).clicked() {
                        fullapp_platform::sound::request_named_turn_chime(ui.ctx(), Some(chosen));
                    }
                });
            }
            if mode == "edit" {
                ui.add_space(8.0);
                ui.separator();
                ui.add_space(6.0);
                ui.label(RichText::new(t!("build-ai-permission-rules")).strong());
                ui.label(
                    RichText::new(t!("build-ai-permission-rules-desc"))
                        .color(hue(ui, Tone::TextMuted))
                        .size(11.0),
                );
                for (list, title, hint) in [
                    ("allow", t!("build-ai-rules-allow"), "command(npm), write_file(lib/)"),
                    ("ask", t!("build-ai-rules-ask"), "command(git push)"),
                    ("deny", t!("build-ai-rules-deny"), "command(rm), read_file(.env)"),
                ] {
                    rule_editor(editor, list, &title, hint, ui);
                }
                ui.collapsing(t!("build-ai-rule-syntax"), |ui| {
                    ui.label(RichText::new(RULES_HELP).size(11.0));
                });
            }
        });
}

fn add_provider_wizard_modal(
    ai: &mut AiBuilder,
    ctx: &egui::Context,
    text: Color32,
    muted: Color32,
    line_col: Color32,
    accent: Color32,
) {
    let Some(mut wiz) = ai.add_wizard.take() else {
        return;
    };
    let mut keep_open = true;
    let mut finish = false;

    egui::Modal::new(egui::Id::new("fullapp-add-provider-wizard")).show(ctx, |ui| {
        ui.set_width(520.0);
        // Header
        ui.horizontal(|ui| {
            ui.label(RichText::new(t!("build-ai-add-provider")).strong().size(16.0).color(text));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new("×").frame(false)).clicked() {
                    keep_open = false;
                }
            });
        });
        ui.label(RichText::new(t!("build-ai-wizard-subtitle")).size(12.0).color(muted));
        ui.add_space(10.0);

        // 3-step indicator pill bar (T3 Code Screenshots 2, 3, 4)
        egui::Frame::new()
            .stroke(Stroke::new(1.0, line_col))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(egui::Margin::same(4))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.columns(3, |cols| {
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
                        let label = format!(
                            "{}  {}",
                            if done { "✓".to_string() } else { step_num.to_string() },
                            fullapp_i18n::tr(&crate::LOCALE, key)
                        );
                        let resp = cols[idx].add_sized(
                            [cols[idx].available_width(), 28.0],
                            egui::Button::new(
                                RichText::new(label)
                                    .size(12.0)
                                    .color(if active || done { text } else { muted }),
                            )
                            .fill(Color32::TRANSPARENT)
                            .stroke(if active { Stroke::new(1.5, accent) } else { Stroke::NONE })
                            .corner_radius(CornerRadius::same(6)),
                        );
                        if resp.clicked() {
                            wiz.step = step_num;
                        }
                    }
                });
            });

        ui.add_space(14.0);

        match wiz.step {
            1 => {
                ui.label(RichText::new(t!("build-ai-wizard-step-provider")).strong().size(12.5));
                ui.add_space(6.0);
                egui::Grid::new("wizard_provider_grid")
                    .num_columns(2)
                    .spacing([10.0, 10.0])
                    .show(ui, |ui| {
                        for (idx, p) in ALL_PROVIDERS.iter().enumerate() {
                            let selected = wiz.provider == *p;
                            let btn = egui::Button::new(
                                RichText::new(p.label())
                                    .size(13.0)
                                    .color(if selected { text } else { muted }),
                            )
                            .fill(if selected { accent.gamma_multiply(0.10) } else { Color32::TRANSPARENT })
                            .stroke(Stroke::new(if selected { 1.5 } else { 1.0 }, if selected { accent } else { line_col }))
                            .corner_radius(CornerRadius::same(8))
                            .min_size(vec2(246.0, 42.0));
                            if ui.add(btn).clicked() {
                                wiz.provider = *p;
                                let existing = ai.config.provider(*p);
                                wiz.display_name = existing.resolved_display_name(*p);
                                wiz.accent_color = existing.accent_color;
                                wiz.transport = existing.transport;
                                wiz.binary_path = existing.binary_path;
                            }
                            if idx % 2 == 1 {
                                ui.end_row();
                            }
                        }
                    });
            }
            2 => {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(t!("build-ai-display-name")).strong().size(12.5));
                        ui.label(RichText::new(t!("build-ai-wizard-label-desc")).size(11.0).color(muted));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add(egui::TextEdit::singleline(&mut wiz.display_name).desired_width(220.0));
                    });
                });
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(t!("build-ai-accent-color")).strong().size(12.5));
                        ui.label(RichText::new(t!("build-ai-wizard-accent-desc")).size(11.0).color(muted));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        for &(_name, hex) in ACCENT_PALETTE.iter().rev() {
                            let col = parse_hex_color(hex, accent);
                            let selected = wiz
                                .accent_color
                                .as_deref()
                                .unwrap_or(wiz.provider.default_accent_hex())
                                .eq_ignore_ascii_case(hex);
                            let (r, resp) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::click());
                            if selected {
                                ui.painter().circle_stroke(r.center(), 9.0, Stroke::new(1.5, text));
                            }
                            ui.painter().circle_filled(r.center(), 6.5, col);
                            if resp.clicked() {
                                wiz.accent_color = Some(hex.to_string());
                            }
                        }
                    });
                });
            }
            _ => {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(t!("build-ai-transport")).strong().size(12.5));
                        ui.label(RichText::new(t!("build-ai-wizard-transport-desc")).size(11.0).color(muted));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let lbl = wiz.transport.label();
                        egui::ComboBox::from_id_salt("wizard_transport")
                            .width(200.0)
                            .selected_text(lbl)
                            .show_ui(ui, |ui| {
                                for tr in Transport::ALL {
                                    ui.selectable_value(&mut wiz.transport, tr, tr.label());
                                }
                            });
                    });
                });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(t!("build-ai-binary-path")).strong().size(12.5));
                        ui.label(RichText::new(t!("build-ai-binary-path-desc")).size(11.0).color(muted));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut wiz.binary_path)
                                .hint_text(t!("build-ai-wizard-automatic"))
                                .desired_width(200.0),
                        );
                    });
                });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(t!("build-ai-api-key")).strong().size(12.5));
                        ui.label(
                            RichText::new(t!("build-ai-api-key-help", env = wiz.provider.api_env_var()))
                                .size(11.0)
                                .color(muted),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut wiz.api_key)
                                .password(true)
                                .hint_text(wiz.provider.api_key_hint())
                                .desired_width(200.0),
                        );
                    });
                });
            }
        }

        ui.add_space(16.0);
        ui.separator();
        ui.add_space(8.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if wiz.step < 3 {
                if ui
                    .add(
                        egui::Button::new(RichText::new(t!("build-ai-wizard-next")).color(hue(ui, Tone::AccentText)))
                            .fill(accent)
                            .corner_radius(CornerRadius::same(6)),
                    )
                    .clicked()
                {
                    wiz.step += 1;
                }
            } else if ui
                .add(
                    egui::Button::new(RichText::new(t!("build-ai-wizard-save")).color(hue(ui, Tone::AccentText)))
                        .fill(accent)
                        .corner_radius(CornerRadius::same(6)),
                )
                .clicked()
            {
                finish = true;
                keep_open = false;
            }
            if wiz.step > 1 {
                if ui.button(t!("build-ai-wizard-back")).clicked() {
                    wiz.step -= 1;
                }
            } else if ui.button(t!("cancel")).clicked() {
                keep_open = false;
            }
        });
    });

    if finish {
        let p = wiz.provider;
        let idx = p.index();
        {
            let pcfg = ai.config.provider_mut(p);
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

fn rule_editor(editor: &mut Editor, list: &str, title: &str, hint: &str, ui: &mut Ui) {
    let mut current = rules(&editor.project, list);
    let mut changed = false;
    let draft_id = ui.id().with(("rule_draft", list));
    let mut draft: String = ui.ctx().data(|d| d.get_temp(draft_id)).unwrap_or_default();
    ui.add_space(4.0);
    ui.label(RichText::new(title).size(12.0).strong());
    let mut remove = None;
    ui.horizontal_wrapped(|ui| {
        for (i, r) in current.iter().enumerate() {
            let label = match split_rule(r) {
                Some((kind, target)) if !target.is_empty() => format!("{kind}({target})"),
                _ => r.clone(),
            };
            if ui
                .small_button(format!("{label} ×"))
                .on_hover_text(t!("build-ai-remove-this-rule"))
                .clicked()
            {
                remove = Some(i);
            }
        }
    });
    if let Some(i) = remove {
        current.remove(i);
        changed = true;
    }
    ui.horizontal(|ui| {
        let enter = ui
            .add(
                egui::TextEdit::singleline(&mut draft)
                    .hint_text(hint)
                    .desired_width(240.0),
            )
            .lost_focus()
            && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if (ui.small_button(t!("add")).clicked() || enter) && !draft.trim().is_empty() {
            let r = draft.trim().to_string();
            if !current.contains(&r) {
                current.push(r);
                changed = true;
            }
            draft.clear();
        }
    });
    ui.ctx().data_mut(|d| d.insert_temp(draft_id, draft));
    if changed {
        rules_key(list).set(editor.project.scope(), current.join("\n"));
    }
}
