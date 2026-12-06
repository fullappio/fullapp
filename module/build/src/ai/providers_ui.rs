use crate::ai::builder::{
    check_all, gemini_trusts, in_terminal, line, project_dir, rules, rules_key, short, split_rule,
    test_provider, trust_for_gemini, Agent, AiBuilder, Role, Status, RULES_HELP,
};
use crate::editor::Editor;
use crate::run::localrun::LocalRun;
use egui::{vec2, Color32, CornerRadius, RichText, Sense, Stroke, StrokeKind, Ui};
use fullapp_agent::provider::{
    clear_api_key, env_api_key, save_api_key, ProviderId, Transport, ALL_PROVIDERS,
};
use fullapp_i18n::t;
use fullapp_theme::{color as hue, Role as Tone};
use std::path::Path;

const MASTER_DETAIL_MIN_WIDTH: f32 = 440.0;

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

    ui.horizontal(|ui| {
        ui.label(RichText::new(t!("build-ai-providers-title")).strong().size(14.5));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let checking = *ai.checking.lock().unwrap();
            if checking {
                ui.spinner();
            }
            if ui
                .add_enabled(!checking, egui::Button::new(t!("build-ai-check-again")).small())
                .clicked()
            {
                check_all(ai, &ctx);
            }
        });
    });
    ui.label(
        RichText::new(t!("build-ai-providers-subtitle"))
            .color(hue(ui, Tone::TextMuted))
            .size(11.5),
    );
    ui.add_space(8.0);

    let statuses = ai.status.lock().unwrap().clone();
    let dir = project_dir(local, editor);
    let mut do_test: Option<ProviderId> = None;
    let avail_w = ui.available_width();
    let [card_fill, line_col] = fullapp_theme::colors(ui, [Tone::SurfaceRaised, Tone::Line]);

    if avail_w >= MASTER_DETAIL_MIN_WIDTH {
        let list_w = (avail_w * 0.34).clamp(158.0, 204.0);
        egui::Frame::new()
            .fill(card_fill)
            .stroke(Stroke::new(1.0, line_col))
            .corner_radius(CornerRadius::same(9))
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
                    let detail_w = (avail_w - list_w - 2.0).max(200.0);
                    let detail_resp = ui.allocate_ui_with_layout(
                        vec2(detail_w, 0.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            egui::Frame::new()
                                .inner_margin(egui::Margin::same(12))
                                .show(ui, |ui| {
                                    ui.set_width((detail_w - 24.0).max(160.0));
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
            .corner_radius(CornerRadius::same(8))
            .inner_margin(egui::Margin::same(8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                provider_list(ai, &statuses, ui);
                ui.add_space(6.0);
                ui.separator();
                ui.add_space(6.0);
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

    if project_context {
        ui.add_space(10.0);
        project_permissions(ai, editor, ui);
    }
}

fn provider_badge(ai: &AiBuilder, provider: ProviderId, status: &Status, ui: &Ui) -> (String, Color32) {
    let i = provider.index();
    let has_key = ai.api_key_stored[i] || (ai.config_loaded && env_api_key(provider).is_some());
    if !status.looked && !has_key {
        (t!("build-ai-badge-checking"), hue(ui, Tone::TextMuted))
    } else if status.path.is_some() && status.signed_in == Some(true) {
        if has_key {
            (t!("build-ai-badge-cli-api-ready"), hue(ui, Tone::Success))
        } else {
            (t!("build-ai-badge-cli-signed-in"), hue(ui, Tone::Success))
        }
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
    let [hover_col, sel_col, accent, text, muted, line] = fullapp_theme::colors(
        ui,
        [
            Tone::Hover,
            Tone::BuildStudioChipOn,
            Tone::Accent,
            Tone::Text,
            Tone::TextMuted,
            Tone::Line,
        ],
    );
    ui.spacing_mut().item_spacing.y = 4.0;
    for provider in ALL_PROVIDERS {
        let i = provider.index();
        let is_active = ai.sel == i;
        let is_inspected = ai.inspect_provider == i;
        let (badge, badge_color) = provider_badge(ai, provider, &statuses[i], ui);
        let row_w = ui.available_width();
        let (rect, row_resp) = ui.allocate_exact_size(vec2(row_w, 46.0), Sense::click());
        let radio_rect = egui::Rect::from_center_size(
            egui::pos2(rect.left() + 14.0, rect.center().y),
            vec2(18.0, 18.0),
        );
        let radio_resp = ui.interact(radio_rect, ui.id().with(("ai_prov_radio", i)), Sense::click());

        let fill = if is_inspected {
            sel_col
        } else if row_resp.hovered() || radio_resp.hovered() {
            hover_col
        } else {
            Color32::TRANSPARENT
        };
        let stroke = if is_inspected {
            Stroke::new(1.0, hue(ui, Tone::AccentHover))
        } else {
            Stroke::NONE
        };
        ui.painter().rect(
            rect,
            CornerRadius::same(7),
            fill,
            stroke,
            StrokeKind::Inside,
        );

        let radio_center = radio_rect.center();
        if is_active {
            ui.painter().circle_stroke(radio_center, 6.0, Stroke::new(1.5, accent));
            ui.painter().circle_filled(radio_center, 3.2, accent);
        } else {
            ui.painter().circle_stroke(radio_center, 6.0, Stroke::new(1.2, line));
        }

        let tx = rect.left() + 28.0;
        ui.painter().text(
            egui::pos2(tx, rect.top() + 15.0),
            egui::Align2::LEFT_CENTER,
            provider.label(),
            egui::FontId::proportional(12.5),
            if is_inspected || is_active { text } else { muted },
        );
        ui.painter().text(
            egui::pos2(tx, rect.top() + 31.0),
            egui::Align2::LEFT_CENTER,
            badge,
            egui::FontId::proportional(10.5),
            badge_color,
        );

        if radio_resp.hovered() || row_resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if radio_resp.on_hover_text(t!("build-ai-set-active-provider")).clicked() {
            ai.select_provider(provider);
            ai.inspect_provider = i;
        } else if row_resp.clicked() {
            ai.inspect_provider = i;
        }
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
    let [muted, ok, warn, accent, accent_text, border, bg] = fullapp_theme::colors(
        ui,
        [
            Tone::TextMuted,
            Tone::Success,
            Tone::BuildStudioYellow,
            Tone::Accent,
            Tone::AccentText,
            Tone::Line,
            Tone::SurfacePanel,
        ],
    );

    // Header + Active toggle
    ui.horizontal(|ui| {
        ui.label(RichText::new(provider.label()).strong().size(14.5));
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
                    egui::Button::new(RichText::new(t!("build-ai-set-active-provider")).size(11.5).color(accent_text))
                        .fill(accent)
                        .corner_radius(CornerRadius::same(6)),
                )
                .clicked()
            {
                ai.select_provider(provider);
            }
        });
    });

    ui.add_space(8.0);
    ui.separator();
    ui.add_space(8.0);

    // 1. Local CLI section
    ui.label(RichText::new(t!("build-ai-local-cli")).strong().size(12.0));
    ui.add_space(2.0);
    let cli_line = if !status.looked {
        t!("build-ai-looking-for-it-on-this").to_string()
    } else if status.path.is_some() {
        let ver = if status.version.is_empty() {
            t!("build-ai-installed").to_string()
        } else {
            t!("build-ai-installed-version", version = short(&status.version, 40))
        };
        let auth = match status.signed_in {
            Some(true) => t!("build-ai-signed-in"),
            Some(false) => t!("build-ai-not-signed-in"),
            None => t!("build-ai-sign-in-unknown"),
        };
        format!("{ver} · {auth}")
    } else {
        cli.install().to_string()
    };
    ui.label(RichText::new(cli_line).color(muted).size(11.0).monospace());
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        if !status.looked {
            ui.add(egui::Spinner::new().size(12.0));
        } else if status.path.is_none() {
            if ui.small_button(t!("build-ai-install-in-terminal")).clicked() {
                in_terminal(dir, cli.install());
            }
            if ui.small_button(t!("build-ai-copy-command")).clicked() {
                ui.ctx().copy_text(cli.install().to_string());
            }
        } else if status.signed_in != Some(true)
            && ui
                .small_button(t!("build-ai-sign-in-to", agent = cli.name()))
                .on_hover_text(cli.sign_in().1)
                .clicked()
        {
            in_terminal(dir, cli.sign_in().0);
        }
        if ui.small_button(t!("build-ai-docs")).clicked() {
            ui.ctx().open_url(egui::OpenUrl::new_tab(cli.docs()));
        }
    });
    if cli == Agent::Gemini && project_context {
        ui.add_space(4.0);
        if gemini_trusts(dir) {
            ui.label(
                RichText::new(t!("build-ai-gemini-trusts-the-project-folder"))
                    .color(ok)
                    .size(11.5),
            );
        } else if ui
            .small_button(t!("build-ai-trust-this-folder-for-gemini"))
            .on_hover_text(t!("build-ai-gemini-cli-only-edits-files"))
            .clicked()
        {
            let msg = match trust_for_gemini(dir) {
                Ok(()) => line(
                    Role::Info,
                    t!("build-ai-gemini-now-trusts", folder = dir.display().to_string()),
                ),
                Err(e) => line(
                    Role::Error,
                    t!("build-ai-gemini-trust-failed", error = e.to_string()),
                ),
            };
            ai.chat.lock().unwrap().push(msg);
        }
    }

    ui.add_space(10.0);
    ui.separator();
    ui.add_space(8.0);

    // 2. API key section (Vault-backed, never in project.json / preferences.json)
    ui.label(RichText::new(t!("build-ai-api-key")).strong().size(12.0));
    ui.label(
        RichText::new(t!("build-ai-api-key-help"))
            .color(muted)
            .size(11.0),
    );
    ui.add_space(4.0);
    let mut trigger_save = false;
    let mut trigger_clear = false;
    ui.horizontal(|ui| {
        let field_w = (ui.available_width() - 108.0).max(110.0);
        let resp = ui.add(
            egui::TextEdit::singleline(&mut ai.api_key_drafts[i])
                .id_salt(("ai_api_key", provider.key()))
                .password(true)
                .hint_text(provider.api_key_hint())
                .desired_width(field_w),
        );
        if resp.lost_focus() && ui.input(|inp| inp.key_pressed(egui::Key::Enter)) {
            trigger_save = true;
        }
        if ui.small_button(t!("save")).clicked() {
            trigger_save = true;
        }
        let can_clear = ai.api_key_stored[i] || !ai.api_key_drafts[i].is_empty();
        if ui.add_enabled(can_clear, egui::Button::new(t!("build-ai-clear")).small()).clicked() {
            trigger_clear = true;
        }
    });
    if trigger_save {
        let trimmed = ai.api_key_drafts[i].trim().to_string();
        ai.api_key_drafts[i] = trimmed.clone();
        if ai.config_loaded {
            match save_api_key(provider, &trimmed) {
                Ok(()) => {
                    ai.api_key_stored[i] = !trimmed.is_empty();
                    ai.status.lock().unwrap()[i].api_key = (!trimmed.is_empty()).then_some(trimmed.clone());
                    ai.api_key_feedback[i] = Some((
                        true,
                        if trimmed.is_empty() {
                            t!("build-ai-key-removed")
                        } else {
                            t!("build-ai-key-saved")
                        },
                    ));
                    ai.status.lock().unwrap()[i].test = None;
                }
                Err(err) => {
                    ai.api_key_feedback[i] = Some((false, t!("build-ai-key-save-failed", error = err.as_str())));
                }
            }
        } else {
            ai.api_key_stored[i] = !trimmed.is_empty();
            ai.status.lock().unwrap()[i].api_key = (!trimmed.is_empty()).then_some(trimmed.clone());
            ai.api_key_feedback[i] = Some((true, t!("build-ai-key-saved-session")));
        }
    } else if trigger_clear {
        if ai.config_loaded {
            clear_api_key(provider);
        }
        ai.api_key_drafts[i].clear();
        ai.api_key_stored[i] = false;
        ai.status.lock().unwrap()[i].api_key = None;
        ai.api_key_feedback[i] = None;
        ai.status.lock().unwrap()[i].test = None;
    }
    if ai.api_key_stored[i] {
        ui.label(RichText::new(t!("build-ai-key-stored")).color(ok).size(11.0));
    }
    if let Some((saved_ok, msg)) = &ai.api_key_feedback[i] {
        if !(*saved_ok && ai.api_key_stored[i]) {
            ui.label(
                RichText::new(msg)
                    .color(if *saved_ok { ok } else { warn })
                    .size(11.0),
            );
        }
    }
    if env_api_key(provider).is_some() {
        ui.label(
            RichText::new(t!("build-ai-env-var-set", var = provider.api_env_var()))
                .color(muted)
                .size(11.0),
        );
    }

    ui.add_space(10.0);
    ui.separator();
    ui.add_space(8.0);

    // 3. Transport selector
    ui.label(RichText::new(t!("build-ai-transport")).color(muted).size(11.5));
    ui.add_space(3.0);
    let current_transport = ai.config.transport_for(provider);
    let mut transport = current_transport;
    ui.horizontal(|ui| {
        for option in Transport::ALL {
            let selected = transport == option;
            let btn = egui::Button::new(
                RichText::new(option.label())
                    .size(11.5)
                    .color(if selected { accent_text } else { hue(ui, Tone::Text) }),
            )
            .fill(if selected { accent } else { bg })
            .stroke(Stroke::new(1.0, if selected { accent } else { border }))
            .corner_radius(CornerRadius::same(5));
            if ui.add(btn).clicked() {
                transport = option;
            }
        }
    });
    if transport != current_transport {
        ai.config.set_transport(provider, transport);
        ai.save_config();
    }

    ui.add_space(8.0);

    // 4. Model selector (detected CLI models + provider catalog + free-text)
    ui.label(RichText::new(t!("build-ai-model")).color(muted).size(11.5));
    ui.add_space(3.0);
    let current_model = ai.config.model_for(provider);
    let mut model = current_model.clone();
    let mut options: Vec<String> = Vec::new();
    for m in &status.models {
        if !m.trim().is_empty() && !options.iter().any(|existing| existing == m) {
            options.push(m.clone());
        }
    }
    for m in provider.catalog_models() {
        if !options.iter().any(|existing| existing == m) {
            options.push((*m).to_string());
        }
    }
    ui.horizontal(|ui| {
        let combo_w = (ui.available_width() * 0.5).clamp(130.0, 190.0);
        egui::ComboBox::from_id_salt(("ai_model", provider.key()))
            .width(combo_w)
            .selected_text(if model.is_empty() {
                t!("build-ai-default")
            } else {
                model.clone()
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut model, String::new(), t!("build-ai-default-the-agent-s-own"));
                for m in &options {
                    ui.selectable_value(&mut model, m.clone(), m);
                }
            });
        ui.add(
            egui::TextEdit::singleline(&mut model)
                .hint_text(t!("build-ai-or-type-a-model"))
                .desired_width(ui.available_width()),
        );
    });
    if model.trim() != current_model {
        ai.config.set_model(provider, model);
        ai.save_config();
    }

    ui.add_space(10.0);

    // 5. Test connection
    ui.horizontal(|ui| {
        if ui
            .add_enabled(
                !status.testing,
                egui::Button::new(t!("build-ai-test-connection")).small(),
            )
            .on_hover_text(t!("build-ai-sends-one-tiny-read-only"))
            .clicked()
        {
            *do_test = Some(provider);
        }
        if status.testing {
            ui.add(egui::Spinner::new().size(12.0));
        }
    });
    if let Some((passed, msg)) = &status.test {
        ui.add_space(4.0);
        ui.label(
            RichText::new(if *passed { format!("✔ {msg}") } else { format!("✗ {msg}") })
                .color(if *passed { ok } else { warn })
                .size(11.5),
        );
    }
}

fn project_permissions(ai: &AiBuilder, editor: &mut Editor, ui: &mut Ui) {
    let cli = ProviderId::from_index(ai.sel).cli();
    let muted = hue(ui, Tone::TextMuted);
    egui::CollapsingHeader::new(RichText::new(t!("build-ai-project-permissions")).strong().size(12.5))
        .id_salt("ai_project_permissions")
        .default_open(false)
        .show(ui, |ui| {
            let mut mode = crate::core::project_setting::ai::MODE.get(&editor.project);
            ui.label(RichText::new(t!("build-ai-permissions")).color(muted).size(12.0));
            ui.radio_value(&mut mode, "edit".to_string(), t!("build-ai-mode-edit"))
                .on_hover_text(t!("build-ai-edits-files-and-runs-flutter"));
            ui.radio_value(&mut mode, "full".to_string(), t!("build-ai-mode-full"))
                .on_hover_text(t!("build-ai-never-asks-the-agent-may"));
            ui.radio_value(&mut mode, "plan".to_string(), t!("build-ai-mode-plan"))
                .on_hover_text(t!("build-ai-read-only-the-agent-answers"));
            if mode != crate::core::project_setting::ai::MODE.str(&editor.project) {
                crate::core::project_setting::ai::MODE.set(editor.project.scope(), mode);
            }

            ui.add_space(4.0);
            egui::CollapsingHeader::new(RichText::new(t!("build-ai-permission-rules")).strong())
                .id_salt("ai_rules")
                .show(ui, |ui| {
                    let _ = RULES_HELP;
                    ui.label(RichText::new(t!("build-ai-rules-help")).color(muted).size(11.5));
                    for (list, title) in [
                        ("allow", "build-ai-rules-allow"),
                        ("ask", "build-ai-rules-ask"),
                        ("deny", "build-ai-rules-deny"),
                    ] {
                        ui.label(
                            RichText::new(fullapp_i18n::tr(&crate::LOCALE, title))
                                .size(12.5)
                                .strong(),
                        );
                        let mut text = rules(&editor.project, list).join("\n");
                        let hint = match list {
                            "allow" => "command(flutter)",
                            "ask" => "command(git push)",
                            _ => "command(rm)",
                        };
                        if ui
                            .add(
                                egui::TextEdit::multiline(&mut text)
                                    .hint_text(hint)
                                    .desired_rows(if list == "allow" { 4 } else { 2 })
                                    .desired_width(f32::INFINITY)
                                    .font(egui::TextStyle::Monospace),
                            )
                            .changed()
                        {
                            rules_key(list).set(editor.project.scope(), text);
                        }
                        let bad: Vec<String> = rules(&editor.project, list)
                            .into_iter()
                            .filter(|r| split_rule(r).is_none() && r.contains(' '))
                            .collect();
                        if !bad.is_empty() {
                            ui.label(
                                RichText::new(t!("build-ai-not-a-rule", rules = bad.join(", ")))
                                    .color(hue(ui, Tone::BuildStudioYellow))
                                    .size(11.5),
                            );
                        }
                    }
                    if ui.small_button(t!("build-ai-reset-to-the-defaults")).clicked() {
                        for l in ["allow", "ask", "deny"] {
                            rules_key(l).clear(editor.project.scope());
                        }
                        crate::core::project_setting::ai::ALLOWED.clear(editor.project.scope());
                    }
                });

            ui.add_space(4.0);
            let mut chime = crate::core::project_setting::ai::CHIME.on(&editor.project);
            if ui.checkbox(&mut chime, t!("build-ai-play-a-chime")).changed() {
                crate::core::project_setting::ai::CHIME.set(editor.project.scope(), chime);
            }
            #[cfg(target_os = "macos")]
            if chime {
                let mut name = crate::core::project_setting::ai::CHIME_NAME
                    .or(&editor.project, fullapp_platform::sound::DEFAULT_SOUND);
                ui.horizontal(|ui| {
                    ui.label(t!("build-ai-completion-sound"));
                    if ui
                        .add(egui::TextEdit::singleline(&mut name).desired_width(140.0))
                        .on_hover_text(t!("build-ai-a-macos-sound-name-such"))
                        .changed()
                    {
                        crate::core::project_setting::ai::CHIME_NAME
                            .set(editor.project.scope(), name);
                    }
                });
            }

            let mut cont = crate::core::project_setting::ai::CONTINUE.on(&editor.project);
            ui.add_enabled_ui(cli.can_continue(), |ui| {
                if ui
                    .checkbox(&mut cont, t!("build-ai-continue-the-conversation"))
                    .on_disabled_hover_text(t!("build-ai-starts-each-message-fresh"))
                    .changed()
                {
                    crate::core::project_setting::ai::CONTINUE.set(editor.project.scope(), cont);
                }
            });
        });
}
