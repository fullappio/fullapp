use super::{card_frame, connection_creds, draw_header, parse_hex_color, status_pill};
use crate::core::model::Action;
use crate::setting::integration::payment::fullrevenue as fr;
use crate::studio::FlowApp;
use egui::{vec2, Color32, CornerRadius, Id, Margin, RichText, ScrollArea, Stroke, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use serde_json::Value;
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug)]
enum OnboardingJob {
    Synced(fr::ProjectManifest),
    AutoCreated(fr::AutoOnboardingResult),
    Loaded { detail: fr::OnboardingDetail, analytics: Option<fr::OnboardingAnalytics> },
    Saved { detail: fr::OnboardingDetail, manifest: fr::ProjectManifest },
    Mutated { action: String, manifest: fr::ProjectManifest },
}

type JobSlot = Arc<Mutex<Option<Result<OnboardingJob, String>>>>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum CenterTab {
    Preview,
    Edit,
    Analytics,
}

#[derive(Clone)]
struct OnboardingState {
    selected_id: Option<String>,
    loaded_id: Option<String>,
    center_tab: CenterTab,
    screen_index: usize,
    detail: Option<fr::OnboardingDetail>,
    analytics: Option<fr::OnboardingAnalytics>,
    edit_name: String,
    edit_placement: String,
    edit_doc_json: String,

    selected_template_id: String,
    new_name: String,
    new_placement: String,
    exit_offering_id: String,
    accent_color: String,
    background_color: String,
    publish: bool,
    replace_existing: bool,

    job: Option<JobSlot>,
    status_ok: Option<String>,
    status_err: Option<String>,
}

impl Default for OnboardingState {
    fn default() -> Self {
        Self {
            selected_id: None,
            loaded_id: None,
            center_tab: CenterTab::Preview,
            screen_index: 0,
            detail: None,
            analytics: None,
            edit_name: String::new(),
            edit_placement: "app_launch".into(),
            edit_doc_json: String::new(),
            selected_template_id: "fitness_quiz".into(),
            new_name: String::new(),
            new_placement: "app_launch".into(),
            exit_offering_id: String::new(),
            accent_color: "#4B39EF".into(),
            background_color: "#FFFFFF".into(),
            publish: true,
            replace_existing: true,
            job: None,
            status_ok: None,
            status_err: None,
        }
    }
}

const STATE_ID: &str = "fullrevenue-onboarding-workspace-state";

fn spawn(ctx: &egui::Context, st: &mut OnboardingState, f: impl FnOnce() -> Result<OnboardingJob, String> + Send + 'static) {
    let slot: JobSlot = Arc::default();
    let slot_bg = slot.clone();
    let ctx_bg = ctx.clone();
    std::thread::spawn(move || {
        let res = f();
        if let Ok(mut g) = slot_bg.lock() {
            *g = Some(res);
        }
        ctx_bg.request_repaint();
    });
    st.job = Some(slot);
    st.status_ok = None;
    st.status_err = None;
}

fn load_detail_into_editor(st: &mut OnboardingState, detail: fr::OnboardingDetail) {
    st.loaded_id = Some(detail.id.clone());
    st.edit_name = detail.name.clone();
    st.edit_placement = detail.placement.clone().unwrap_or_else(|| "app_launch".into());
    st.edit_doc_json = serde_json::to_string_pretty(&detail.document).unwrap_or_else(|_| "{}".into());
    st.screen_index = 0;
    st.detail = Some(detail);
}

fn poll(app: &mut FlowApp, ctx: &egui::Context, st: &mut OnboardingState) {
    let Some(slot) = st.job.clone() else { return };
    let done = slot.lock().ok().and_then(|mut g| g.take());
    match done {
        Some(Ok(OnboardingJob::Synced(manifest))) => {
            st.job = None;
            st.status_err = None;
            let summary = fr::apply_manifest(app.project.scope(), &manifest);
            st.status_ok = Some(t!("build-fullrevenue-onb-synced", count = summary.onboardings));
            ctx.request_repaint();
        }
        Some(Ok(OnboardingJob::AutoCreated(res))) => {
            st.job = None;
            st.status_err = None;
            if let Some(manifest) = &res.manifest {
                fr::apply_manifest(app.project.scope(), manifest);
            }
            if let Some(onb) = &res.onboarding {
                st.selected_id = Some(onb.id.clone());
                st.loaded_id = None;
            }
            st.status_ok = Some(t!("build-fullrevenue-onb-autocreated", template = res.template_id.as_str()));
            ctx.request_repaint();
        }
        Some(Ok(OnboardingJob::Loaded { detail, analytics })) => {
            st.job = None;
            st.status_err = None;
            load_detail_into_editor(st, detail);
            st.analytics = analytics;
            ctx.request_repaint();
        }
        Some(Ok(OnboardingJob::Saved { detail, manifest })) => {
            st.job = None;
            st.status_err = None;
            fr::apply_manifest(app.project.scope(), &manifest);
            load_detail_into_editor(st, detail);
            st.status_ok = Some(t!("build-fullrevenue-onb-saved"));
            ctx.request_repaint();
        }
        Some(Ok(OnboardingJob::Mutated { action, manifest })) => {
            st.job = None;
            st.status_err = None;
            fr::apply_manifest(app.project.scope(), &manifest);
            st.status_ok = Some(t!("build-fullrevenue-onb-mutated", action = action.as_str()));
            ctx.request_repaint();
        }
        Some(Err(err)) => {
            st.job = None;
            st.status_ok = None;
            st.status_err = Some(err);
            ctx.request_repaint();
        }
        None => {
            ctx.request_repaint_after(std::time::Duration::from_millis(120));
        }
    }
}

fn extract_screens(doc: &Value) -> Vec<(String, String, Vec<String>, String)> {
    let arr = doc
        .get("screens")
        .and_then(|v| v.as_array())
        .or_else(|| doc.as_array());
    let Some(items) = arr else { return vec![] };
    items
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let title = s
                .get("title")
                .or_else(|| s.get("heading"))
                .or_else(|| s.get("name"))
                .and_then(|v| v.as_str())
                .map(str::to_string)
                .unwrap_or_else(|| format!("Screen {}", i + 1));
            let subtitle = s
                .get("subtitle")
                .or_else(|| s.get("description"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let mut blocks = vec![];
            if let Some(opts) = s.get("options").or_else(|| s.get("choices")).or_else(|| s.get("blocks")).and_then(|v| v.as_array()) {
                for b in opts.iter().take(5) {
                    if let Some(text) = b
                        .as_str()
                        .or_else(|| b.get("label").and_then(|v| v.as_str()))
                        .or_else(|| b.get("title").and_then(|v| v.as_str()))
                        .or_else(|| b.get("text").and_then(|v| v.as_str()))
                    {
                        blocks.push(text.to_string());
                    }
                }
            }
            let cta = s
                .get("cta_text")
                .or_else(|| s.get("cta"))
                .or_else(|| s.get("button_label"))
                .and_then(|v| v.as_str())
                .unwrap_or("Continue")
                .to_string();
            (title, subtitle, blocks, cta)
        })
        .collect()
}

fn fallback_screens(tpl: Option<&fr::OnboardingTemplate>) -> Vec<(String, String, Vec<String>, String)> {
    let count = tpl.map(|t| t.screen_count.clamp(1, 6)).unwrap_or(3) as usize;
    let name = tpl.map(|t| t.name.as_str()).unwrap_or("Onboarding");
    (0..count)
        .map(|i| {
            let title = if i == 0 {
                format!("{name} · Welcome")
            } else if i + 1 == count {
                "Your Personalized Plan".into()
            } else {
                format!("Step {} of {count}", i + 1)
            };
            let blocks = if i + 1 < count {
                vec!["Option A — Fast start".into(), "Option B — Guided".into(), "Option C — Custom".into()]
            } else {
                vec!["Tailored recommendations ready".into(), "Seamless paywall handoff".into()]
            };
            let cta = if i + 1 == count { "Unlock Pro".into() } else { "Continue".into() };
            (title, tpl.map(|t| t.description.clone()).unwrap_or_default(), blocks, cta)
        })
        .collect()
}

fn wire_present_onboarding_on_page(app: &mut FlowApp, placement: &str) -> String {
    let page_idx = super::current_page_index(app);
    let mut call = crate::action::new_call(crate::action::def("fullrevenue_present_onboarding").unwrap());
    let pl = if placement.trim().is_empty() { "app_launch" } else { placement.trim() };
    call.params.insert("placement".into(), pl.to_string());
    call.params.insert("auto_present_paywall".into(), "true".into());
    let page_name = app.project.pages[page_idx].name.clone();
    app.project.edit(|p| {
        if let Some(page) = p.pages.get_mut(page_idx) {
            page.on_load.push(Action::Do(call));
        }
    });
    page_name
}

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let mut st: OnboardingState = ctx
        .data_mut(|d| d.get_temp::<OnboardingState>(Id::new(STATE_ID)))
        .unwrap_or_default();
    poll(app, &ctx, &mut st);

    let busy = st.job.is_some();

    egui::Frame::new()
        .fill(color(ui, Role::BgWindow))
        .inner_margin(Margin::same(16))
        .show(ui, |ui| {
            let hdr = draw_header(
                app,
                ui,
                &t!("build-fullrevenue-onb-title"),
                &t!("build-fullrevenue-onb-subtitle"),
                busy,
            );
            if hdr.refresh {
                match connection_creds(app) {
                    Ok((base, pid, sk)) => spawn(&ctx, &mut st, move || {
                        let m = fr::fetch_manifest(&base, &pid, &sk)?;
                        Ok(OnboardingJob::Synced(m))
                    }),
                    Err(e) => st.status_err = Some(e),
                }
            }

            if let Some(err) = &st.status_err {
                ui.add_space(6.0);
                ui.label(RichText::new(err).size(12.5).color(color(ui, Role::ErrorText)));
            } else if let Some(ok) = &st.status_ok {
                ui.add_space(6.0);
                ui.label(RichText::new(ok).size(12.5).color(color(ui, Role::SuccessMuted)));
            }

            ui.add_space(12.0);

            let onboardings = fr::stored_onboardings(&app.project);
            let offerings = fr::stored_offerings(&app.project);
            let templates = fr::stored_onboarding_templates(&app.project);

            if st.selected_id.is_none() {
                st.selected_id = onboardings.first().map(|o| o.id.clone());
            }
            if st.exit_offering_id.is_empty() {
                if let Some(off) = offerings.first() {
                    st.exit_offering_id = off.id.clone();
                }
            }
            let selected_onb = st
                .selected_id
                .as_deref()
                .and_then(|id| onboardings.iter().find(|o| o.id == id))
                .cloned();
            let selected_tpl = templates
                .iter()
                .find(|tpl| tpl.id == st.selected_template_id)
                .or_else(|| templates.first())
                .cloned();

            let total_w = ui.available_width();
            let total_h = ui.available_height().max(420.0);
            let left_w = (total_w * 0.25).clamp(250.0, 320.0);
            let right_w = (total_w * 0.34).clamp(320.0, 440.0);
            let center_w = (total_w - left_w - right_w - 24.0).max(260.0);

            ui.horizontal_top(|ui| {
                // LEFT COLUMN: Live Onboardings list & actions
                ui.allocate_ui_with_layout(
                    vec2(left_w, total_h),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ScrollArea::vertical().id_salt("fr-onb-left").show(ui, |ui| {
                            card_frame(ui).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(
                                    RichText::new(t!("build-fullrevenue-onb-live-list", count = onboardings.len()))
                                        .size(13.5)
                                        .strong()
                                        .color(color(ui, Role::FormText)),
                                );
                                ui.add_space(8.0);
                                if onboardings.is_empty() {
                                    ui.label(
                                        RichText::new(t!("build-fullrevenue-onb-empty"))
                                            .size(12.0)
                                            .color(color(ui, Role::FormTextMuted)),
                                    );
                                } else {
                                    for onb in &onboardings {
                                        let is_sel = st.selected_id.as_deref() == Some(onb.id.as_str());
                                        let fill = if is_sel {
                                            color(ui, Role::FormAccent).gamma_multiply(0.16)
                                        } else {
                                            color(ui, Role::BgWindow)
                                        };
                                        let edge = if is_sel {
                                            color(ui, Role::FormAccent)
                                        } else {
                                            color(ui, Role::FormCardEdge)
                                        };
                                        let resp = egui::Frame::new()
                                            .fill(fill)
                                            .stroke(Stroke::new(1.0, edge))
                                            .corner_radius(CornerRadius::same(8))
                                            .inner_margin(Margin::same(10))
                                            .show(ui, |ui| {
                                                ui.set_width(ui.available_width());
                                                ui.horizontal(|ui| {
                                                    let display = if onb.name.is_empty() { onb.identifier.as_str() } else { onb.name.as_str() };
                                                    ui.label(RichText::new(display).size(13.0).strong().color(color(ui, Role::FormText)));
                                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                        let badge = if onb.is_published() {
                                                            t!("build-fullrevenue-published")
                                                        } else {
                                                            t!("build-fullrevenue-draft")
                                                        };
                                                        status_pill(ui, &badge, onb.is_published());
                                                    });
                                                });
                                                let meta = format!(
                                                    "{} · v{}",
                                                    onb.placement.as_deref().unwrap_or("app_launch"),
                                                    onb.revision.max(1)
                                                );
                                                ui.label(RichText::new(meta).size(11.0).color(color(ui, Role::FormTextMuted)));
                                            })
                                            .response
                                            .interact(egui::Sense::click());
                                        if resp.clicked() {
                                            st.selected_id = Some(onb.id.clone());
                                            if let Ok((base, pid, sk)) = connection_creds(app) {
                                                let oid = onb.id.clone();
                                                spawn(&ctx, &mut st, move || {
                                                    let detail = fr::get_onboarding(&base, &pid, &oid, &sk)?;
                                                    let analytics = fr::get_onboarding_analytics(&base, &pid, &oid, &sk).ok();
                                                    Ok(OnboardingJob::Loaded { detail, analytics })
                                                });
                                            }
                                        }
                                        ui.add_space(6.0);
                                    }
                                }

                                if let Some(onb) = &selected_onb {
                                    ui.add_space(6.0);
                                    ui.separator();
                                    ui.add_space(6.0);
                                    ui.horizontal_wrapped(|ui| {
                                        if ui.add_enabled(!busy, egui::Button::new(t!("build-fullrevenue-onb-load"))).clicked() {
                                            match connection_creds(app) {
                                                Ok((base, pid, sk)) => {
                                                    let oid = onb.id.clone();
                                                    spawn(&ctx, &mut st, move || {
                                                        let detail = fr::get_onboarding(&base, &pid, &oid, &sk)?;
                                                        let analytics = fr::get_onboarding_analytics(&base, &pid, &oid, &sk).ok();
                                                        Ok(OnboardingJob::Loaded { detail, analytics })
                                                    });
                                                }
                                                Err(e) => st.status_err = Some(e),
                                            }
                                        }
                                        let run_act = |act: &'static str, st: &mut OnboardingState| {
                                            match connection_creds(app) {
                                                Ok((base, pid, sk)) => {
                                                    let oid = onb.id.clone();
                                                    spawn(&ctx, st, move || {
                                                        if act == "delete" {
                                                            fr::delete_onboarding(&base, &pid, &oid, &sk)?;
                                                        } else {
                                                            fr::onboarding_action(&base, &pid, &oid, &sk, act)?;
                                                        }
                                                        let m = fr::fetch_manifest(&base, &pid, &sk)?;
                                                        Ok(OnboardingJob::Mutated { action: act.into(), manifest: m })
                                                    });
                                                }
                                                Err(e) => st.status_err = Some(e),
                                            }
                                        };
                                        if ui.add_enabled(!busy, egui::Button::new(t!("build-fullrevenue-btn-publish"))).clicked() {
                                            run_act("publish", &mut st);
                                        }
                                        if ui.add_enabled(!busy, egui::Button::new(t!("build-fullrevenue-btn-unpublish"))).clicked() {
                                            run_act("unpublish", &mut st);
                                        }
                                        if ui.add_enabled(!busy, egui::Button::new(t!("build-fullrevenue-btn-delete"))).clicked() {
                                            run_act("delete", &mut st);
                                        }
                                    });
                                }
                            });
                        });
                    },
                );

                ui.add_space(12.0);

                // CENTER COLUMN: Preview (screen-by-screen) | Edit | Analytics + Wire Action button
                ui.allocate_ui_with_layout(
                    vec2(center_w, total_h),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.horizontal(|ui| {
                            for (tab, label) in [
                                (CenterTab::Preview, t!("build-fullrevenue-onb-tab-preview")),
                                (CenterTab::Edit, t!("build-fullrevenue-onb-tab-edit")),
                                (CenterTab::Analytics, t!("build-fullrevenue-onb-tab-analytics")),
                            ] {
                                let active_tab = st.center_tab == tab;
                                if ui.selectable_label(active_tab, RichText::new(label).size(12.5).strong()).clicked() {
                                    st.center_tab = tab;
                                }
                            }
                        });
                        ui.add_space(8.0);

                        ScrollArea::vertical().id_salt("fr-onb-center").show(ui, |ui| {
                            match st.center_tab {
                                CenterTab::Preview => {
                                    let doc_screens = st
                                        .detail
                                        .as_ref()
                                        .map(|d| extract_screens(&d.document))
                                        .unwrap_or_default();
                                    let screens = if doc_screens.is_empty() {
                                        fallback_screens(selected_tpl.as_ref())
                                    } else {
                                        doc_screens
                                    };
                                    let count = screens.len().max(1);
                                    if st.screen_index >= count {
                                        st.screen_index = 0;
                                    }
                                    let (title, subtitle, blocks, cta) = &screens[st.screen_index];

                                    ui.vertical_centered(|ui| {
                                        let accent = parse_hex_color(&st.accent_color, color(ui, Role::FormAccent));
                                        let bg = parse_hex_color(&st.background_color, color(ui, Role::FormCard));
                                        let ink = color(ui, Role::FormText);
                                        let phone_w = (center_w - 24.0).clamp(250.0, 320.0);

                                        egui::Frame::new()
                                            .fill(bg)
                                            .stroke(Stroke::new(3.0, color(ui, Role::FormCardEdge)))
                                            .corner_radius(CornerRadius::same(28))
                                            .inner_margin(Margin::same(18))
                                            .show(ui, |ui| {
                                                ui.set_width(phone_w);
                                                ui.vertical_centered(|ui| {
                                                    let step_lbl = t!(
                                                        "build-fullrevenue-onb-screen-step",
                                                        current = st.screen_index + 1,
                                                        total = count
                                                    );
                                                    ui.label(RichText::new(step_lbl).size(11.0).strong().color(accent));
                                                    ui.add_space(8.0);
                                                    ui.label(RichText::new(title).size(18.0).strong().color(ink));
                                                    if !subtitle.is_empty() {
                                                        ui.add_space(4.0);
                                                        ui.label(RichText::new(subtitle).size(12.0).color(ink.gamma_multiply(0.7)));
                                                    }
                                                    ui.add_space(12.0);
                                                    for b in blocks {
                                                        egui::Frame::new()
                                                            .fill(accent.gamma_multiply(0.10))
                                                            .stroke(Stroke::new(1.0, accent.gamma_multiply(0.35)))
                                                            .corner_radius(CornerRadius::same(10))
                                                            .inner_margin(Margin::symmetric(12, 9))
                                                            .show(ui, |ui| {
                                                                ui.set_width(ui.available_width());
                                                                ui.label(RichText::new(b).size(12.5).color(ink));
                                                            });
                                                        ui.add_space(6.0);
                                                    }
                                                    ui.add_space(10.0);
                                                    egui::Frame::new()
                                                        .fill(accent)
                                                        .corner_radius(CornerRadius::same(12))
                                                        .inner_margin(Margin::symmetric(16, 10))
                                                        .show(ui, |ui| {
                                                            ui.set_width(ui.available_width());
                                                            ui.vertical_centered(|ui| {
                                                                ui.label(RichText::new(cta).size(13.5).strong().color(Color32::WHITE));
                                                            });
                                                        });
                                                });
                                            });

                                        ui.add_space(10.0);
                                        ui.horizontal(|ui| {
                                            if ui
                                                .add_enabled(st.screen_index > 0, egui::Button::new(t!("build-fullrevenue-onb-prev")))
                                                .clicked()
                                            {
                                                st.screen_index -= 1;
                                            }
                                            ui.label(format!("{} / {count}", st.screen_index + 1));
                                            if ui
                                                .add_enabled(st.screen_index + 1 < count, egui::Button::new(t!("build-fullrevenue-onb-next")))
                                                .clicked()
                                            {
                                                st.screen_index += 1;
                                            }
                                        });
                                    });
                                }
                                CenterTab::Edit => {
                                    card_frame(ui).show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.label(RichText::new(t!("build-fullrevenue-onb-edit-name")).size(11.5).color(color(ui, Role::FormTextMuted)));
                                        ui.add_sized([ui.available_width(), 28.0], egui::TextEdit::singleline(&mut st.edit_name));
                                        ui.add_space(6.0);
                                        ui.label(RichText::new(t!("build-fullrevenue-onb-field-placement")).size(11.5).color(color(ui, Role::FormTextMuted)));
                                        ui.add_sized([ui.available_width(), 28.0], egui::TextEdit::singleline(&mut st.edit_placement));
                                        ui.add_space(6.0);
                                        ui.label(RichText::new(t!("build-fullrevenue-onb-edit-json")).size(11.5).color(color(ui, Role::FormTextMuted)));
                                        ui.add_sized(
                                            [ui.available_width(), 220.0],
                                            egui::TextEdit::multiline(&mut st.edit_doc_json).code_editor(),
                                        );
                                        ui.add_space(8.0);
                                        if ui
                                            .add_enabled(
                                                !busy && selected_onb.is_some(),
                                                egui::Button::new(
                                                    RichText::new(t!("build-fullrevenue-onb-save"))
                                                        .size(12.5)
                                                        .strong()
                                                        .color(color(ui, Role::BgWindow)),
                                                )
                                                .fill(color(ui, Role::FormAccent)),
                                            )
                                            .clicked()
                                        {
                                            let parsed: Result<Value, _> = if st.edit_doc_json.trim().is_empty() {
                                                Ok(Value::Null)
                                            } else {
                                                serde_json::from_str(&st.edit_doc_json)
                                            };
                                            match (parsed, connection_creds(app), selected_onb.as_ref()) {
                                                (Ok(doc), Ok((base, pid, sk)), Some(onb)) => {
                                                    let oid = onb.id.clone();
                                                    let mut patch = serde_json::json!({
                                                        "name": st.edit_name.trim(),
                                                        "placement": st.edit_placement.trim(),
                                                    });
                                                    if !doc.is_null() {
                                                        patch["document"] = doc;
                                                    }
                                                    spawn(&ctx, &mut st, move || {
                                                        let detail = fr::patch_onboarding(&base, &pid, &oid, &sk, patch)?;
                                                        let manifest = fr::fetch_manifest(&base, &pid, &sk)?;
                                                        Ok(OnboardingJob::Saved { detail, manifest })
                                                    });
                                                }
                                                (Err(e), _, _) => st.status_err = Some(e.to_string()),
                                                (_, Err(e), _) => st.status_err = Some(e),
                                                _ => {}
                                            }
                                        }
                                    });
                                }
                                CenterTab::Analytics => {
                                    card_frame(ui).show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.label(
                                            RichText::new(t!("build-fullrevenue-onb-analytics-title"))
                                                .size(13.5)
                                                .strong()
                                                .color(color(ui, Role::FormText)),
                                        );
                                        ui.add_space(8.0);
                                        let an = st.analytics.clone().unwrap_or_default();
                                        ui.horizontal_wrapped(|ui| {
                                            for (lbl, val) in [
                                                (t!("build-fullrevenue-onb-kpi-started"), an.started),
                                                (t!("build-fullrevenue-onb-kpi-completed"), an.completed),
                                                (t!("build-fullrevenue-onb-kpi-paywall"), an.paywall_shown),
                                                (t!("build-fullrevenue-onb-kpi-converted"), an.converted),
                                            ] {
                                                egui::Frame::new()
                                                    .fill(color(ui, Role::BgWindow))
                                                    .stroke(Stroke::new(1.0, color(ui, Role::FormCardEdge)))
                                                    .corner_radius(CornerRadius::same(8))
                                                    .inner_margin(Margin::symmetric(12, 8))
                                                    .show(ui, |ui| {
                                                        ui.label(RichText::new(lbl).size(11.0).color(color(ui, Role::FormTextMuted)));
                                                        ui.label(RichText::new(val.to_string()).size(18.0).strong().color(color(ui, Role::FormText)));
                                                    });
                                            }
                                        });
                                        if !an.screens.is_empty() {
                                            ui.add_space(10.0);
                                            for sc in &an.screens {
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{} — {} / {} (-{}%)",
                                                        sc.title, sc.completions, sc.views, sc.drop_off_pct
                                                    ))
                                                    .size(12.0)
                                                    .color(color(ui, Role::FormText)),
                                                );
                                            }
                                        }
                                    });
                                }
                            }

                            ui.add_space(14.0);
                            let placement_to_wire = selected_onb
                                .as_ref()
                                .and_then(|o| o.placement.clone())
                                .filter(|s| !s.trim().is_empty())
                                .unwrap_or_else(|| st.new_placement.clone());
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(t!("build-fullrevenue-onb-add-action"))
                                            .size(13.0)
                                            .strong()
                                            .color(color(ui, Role::BgWindow)),
                                    )
                                    .fill(color(ui, Role::FormAccent))
                                    .corner_radius(CornerRadius::same(8))
                                    .min_size(vec2(ui.available_width(), 34.0)),
                                )
                                .clicked()
                            {
                                let page_name = wire_present_onboarding_on_page(app, &placement_to_wire);
                                st.status_err = None;
                                st.status_ok = Some(t!(
                                    "build-fullrevenue-onb-action-added",
                                    page = page_name.as_str(),
                                    placement = placement_to_wire.as_str()
                                ));
                            }
                        });
                    },
                );

                ui.add_space(12.0);

                // RIGHT COLUMN: Auto-Create Onboarding (1-Click)
                ui.allocate_ui_with_layout(
                    vec2(right_w, total_h),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ScrollArea::vertical().id_salt("fr-onb-right").show(ui, |ui| {
                            card_frame(ui).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(
                                    RichText::new(t!("build-fullrevenue-onb-autocreate-title"))
                                        .size(14.0)
                                        .strong()
                                        .color(color(ui, Role::FormText)),
                                );
                                ui.label(
                                    RichText::new(t!("build-fullrevenue-onb-autocreate-help"))
                                        .size(11.5)
                                        .color(color(ui, Role::FormTextMuted)),
                                );
                                ui.add_space(10.0);

                                ui.label(RichText::new(t!("build-fullrevenue-onb-template")).size(12.0).strong().color(color(ui, Role::FormText)));
                                ui.add_space(4.0);
                                let sel_name = selected_tpl.as_ref().map(|x| x.name.as_str()).unwrap_or(&st.selected_template_id);
                                egui::ComboBox::from_id_salt("fr-onb-template-select")
                                    .selected_text(sel_name)
                                    .width(ui.available_width())
                                    .show_ui(ui, |ui| {
                                        for tpl in &templates {
                                            ui.selectable_value(&mut st.selected_template_id, tpl.id.clone(), &tpl.name);
                                        }
                                    });
                                if let Some(tpl) = &selected_tpl {
                                    ui.add_space(4.0);
                                    ui.label(
                                        RichText::new(format!("{} · {}", tpl.category, t!("build-fullrevenue-onb-screens-count", count = tpl.screen_count)))
                                            .size(11.0)
                                            .strong()
                                            .color(color(ui, Role::FormAccent)),
                                    );
                                    ui.label(RichText::new(&tpl.description).size(11.5).color(color(ui, Role::FormTextMuted)));
                                }

                                ui.add_space(10.0);
                                ui.label(RichText::new(t!("build-fullrevenue-onb-field-name")).size(11.5).color(color(ui, Role::FormTextMuted)));
                                ui.add_sized([ui.available_width(), 28.0], egui::TextEdit::singleline(&mut st.new_name).hint_text(t!("build-fullrevenue-onb-field-name-hint")));
                                ui.add_space(6.0);

                                ui.label(RichText::new(t!("build-fullrevenue-onb-field-placement")).size(11.5).color(color(ui, Role::FormTextMuted)));
                                ui.add_sized([ui.available_width(), 28.0], egui::TextEdit::singleline(&mut st.new_placement));
                                ui.horizontal_wrapped(|ui| {
                                    for preset in ["app_launch", "post_signup", "feature_gate"] {
                                        if ui.selectable_label(st.new_placement == preset, preset).clicked() {
                                            st.new_placement = preset.into();
                                        }
                                    }
                                });
                                ui.add_space(6.0);

                                ui.label(RichText::new(t!("build-fullrevenue-onb-field-exit-offering")).size(11.5).color(color(ui, Role::FormTextMuted)));
                                if offerings.is_empty() {
                                    ui.add_sized([ui.available_width(), 28.0], egui::TextEdit::singleline(&mut st.exit_offering_id).hint_text(t!("build-fullrevenue-pw-field-offering-hint")));
                                } else {
                                    let current_off = offerings
                                        .iter()
                                        .find(|o| o.id == st.exit_offering_id)
                                        .map(|o| format!("{} ({})", o.lookup_key, o.id))
                                        .unwrap_or_else(|| st.exit_offering_id.clone());
                                    egui::ComboBox::from_id_salt("fr-onb-exit-offering")
                                        .selected_text(current_off)
                                        .width(ui.available_width())
                                        .show_ui(ui, |ui| {
                                            for off in &offerings {
                                                ui.selectable_value(
                                                    &mut st.exit_offering_id,
                                                    off.id.clone(),
                                                    format!("{} ({})", off.lookup_key, off.id),
                                                );
                                            }
                                        });
                                }
                                ui.add_space(6.0);

                                ui.label(RichText::new(t!("build-fullrevenue-pw-field-accent")).size(11.5).color(color(ui, Role::FormTextMuted)));
                                ui.add_sized([ui.available_width(), 28.0], egui::TextEdit::singleline(&mut st.accent_color));
                                ui.add_space(6.0);

                                ui.label(RichText::new(t!("build-fullrevenue-pw-field-bg")).size(11.5).color(color(ui, Role::FormTextMuted)));
                                ui.add_sized([ui.available_width(), 28.0], egui::TextEdit::singleline(&mut st.background_color));
                                ui.add_space(6.0);

                                ui.checkbox(&mut st.publish, t!("build-fullrevenue-publish-now"));
                                ui.checkbox(&mut st.replace_existing, t!("build-fullrevenue-replace-existing"));
                                ui.add_space(10.0);

                                let opt = |s: &str| {
                                    let t = s.trim();
                                    (!t.is_empty()).then(|| t.to_string())
                                };
                                if ui
                                    .add_enabled(
                                        !busy,
                                        egui::Button::new(
                                            RichText::new(t!("build-fullrevenue-onb-btn-autocreate"))
                                                .size(13.0)
                                                .strong()
                                                .color(color(ui, Role::BgWindow)),
                                        )
                                        .fill(color(ui, Role::FormAccent))
                                        .corner_radius(CornerRadius::same(8))
                                        .min_size(vec2(ui.available_width(), 34.0)),
                                    )
                                    .clicked()
                                {
                                    match connection_creds(app) {
                                        Ok((base, pid, sk)) => {
                                            let req = fr::AutoOnboardingRequest {
                                                template_id: opt(&st.selected_template_id),
                                                name: opt(&st.new_name),
                                                identifier: None,
                                                placement: opt(&st.new_placement),
                                                exit_offering_id: opt(&st.exit_offering_id),
                                                accent_color: opt(&st.accent_color),
                                                background_color: opt(&st.background_color),
                                                publish: st.publish,
                                                replace_existing: st.replace_existing,
                                            };
                                            spawn(&ctx, &mut st, move || {
                                                let res = fr::auto_create_onboarding(&base, &pid, &sk, &req)?;
                                                Ok(OnboardingJob::AutoCreated(res))
                                            });
                                        }
                                        Err(e) => st.status_err = Some(e),
                                    }
                                }
                            });
                        });
                    },
                );
            });
        });

    ctx.data_mut(|d| d.insert_temp(Id::new(STATE_ID), st));
}
