use super::{card_frame, connection_creds, draw_header, parse_hex_color, status_pill};
use crate::core::model::{Kind, Node};
use crate::setting::integration::payment::fullrevenue as fr;
use crate::studio::FlowApp;
use egui::{vec2, Color32, CornerRadius, Id, Margin, RichText, ScrollArea, Stroke, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug)]
enum PaywallJob {
    Synced(fr::ProjectManifest),
    AutoCreated(fr::AutoPaywallResult),
    Mutated { action: String, manifest: fr::ProjectManifest },
}

type JobSlot = Arc<Mutex<Option<Result<PaywallJob, String>>>>;

#[derive(Clone)]
struct PaywallState {
    selected_paywall_id: Option<String>,
    selected_template_id: String,
    name: String,
    offering_key: String,
    entitlement_key: String,
    app_name: String,
    accent_color: String,
    background_color: String,
    text_color: String,
    terms_url: String,
    privacy_url: String,
    locale: String,
    publish: bool,
    replace_existing: bool,
    job: Option<JobSlot>,
    status_ok: Option<String>,
    status_err: Option<String>,
}

impl Default for PaywallState {
    fn default() -> Self {
        Self {
            selected_paywall_id: None,
            selected_template_id: "trial_timeline".into(),
            name: String::new(),
            offering_key: "default".into(),
            entitlement_key: "pro".into(),
            app_name: String::new(),
            accent_color: "#4B39EF".into(),
            background_color: "#FFFFFF".into(),
            text_color: "#0F172A".into(),
            terms_url: String::new(),
            privacy_url: String::new(),
            locale: "en_US".into(),
            publish: true,
            replace_existing: true,
            job: None,
            status_ok: None,
            status_err: None,
        }
    }
}

const STATE_ID: &str = "fullrevenue-paywall-workspace-state";

fn spawn(ctx: &egui::Context, st: &mut PaywallState, f: impl FnOnce() -> Result<PaywallJob, String> + Send + 'static) {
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

fn poll(app: &mut FlowApp, ctx: &egui::Context, st: &mut PaywallState) {
    let Some(slot) = st.job.clone() else { return };
    let done = slot.lock().ok().and_then(|mut g| g.take());
    match done {
        Some(Ok(PaywallJob::Synced(manifest))) => {
            st.job = None;
            st.status_err = None;
            let summary = fr::apply_manifest(app.project.scope(), &manifest);
            st.status_ok = Some(t!(
                "build-fullrevenue-pw-synced",
                paywalls = summary.paywalls,
                offerings = summary.offerings
            ));
            ctx.request_repaint();
        }
        Some(Ok(PaywallJob::AutoCreated(res))) => {
            st.job = None;
            st.status_err = None;
            if let Some(manifest) = &res.manifest {
                fr::apply_manifest(app.project.scope(), manifest);
            }
            if let Some(pw) = &res.paywall {
                st.selected_paywall_id = Some(pw.id.clone());
            }
            st.status_ok = Some(t!(
                "build-fullrevenue-pw-autocreated",
                template = res.template_id.as_str(),
                packages = res.packages_created
            ));
            ctx.request_repaint();
        }
        Some(Ok(PaywallJob::Mutated { action, manifest })) => {
            st.job = None;
            st.status_err = None;
            fr::apply_manifest(app.project.scope(), &manifest);
            st.status_ok = Some(t!("build-fullrevenue-pw-mutated", action = action.as_str()));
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

fn insert_native_paywall_widget(app: &mut FlowApp, offering_lookup: &str) -> String {
    let page_idx = super::current_page_index(app);
    let mut node = Node::new(Kind::NativePaywall);
    if !offering_lookup.trim().is_empty() {
        node.props.spec.insert("offering".into(), offering_lookup.trim().to_string());
    }
    node.props.spec.insert("display_close_button".into(), "true".into());
    let id = node.id;
    let page_name = app.project.pages[page_idx].name.clone();
    app.project.edit(|p| {
        if let Some(page) = p.pages.get_mut(page_idx) {
            page.root.children.push(node);
        }
    });
    app.editor.selected = Some(id);
    page_name
}

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let mut st: PaywallState = ctx
        .data_mut(|d| d.get_temp::<PaywallState>(Id::new(STATE_ID)))
        .unwrap_or_default();
    if st.app_name.is_empty() {
        st.app_name = app.project.name.clone();
    }
    poll(app, &ctx, &mut st);

    let busy = st.job.is_some();

    egui::Frame::new()
        .fill(color(ui, Role::BgWindow))
        .inner_margin(Margin::same(16))
        .show(ui, |ui| {
            let hdr = draw_header(
                app,
                ui,
                &t!("build-fullrevenue-pw-title"),
                &t!("build-fullrevenue-pw-subtitle"),
                busy,
            );
            if hdr.refresh {
                match connection_creds(app) {
                    Ok((base, pid, sk)) => spawn(&ctx, &mut st, move || {
                        let m = fr::fetch_manifest(&base, &pid, &sk)?;
                        Ok(PaywallJob::Synced(m))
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

            let paywalls = fr::stored_paywalls(&app.project);
            let offerings = fr::stored_offerings(&app.project);
            let entitlements = fr::stored_entitlements(&app.project);
            let templates = fr::stored_paywall_templates(&app.project);

            if st.selected_paywall_id.is_none() {
                st.selected_paywall_id = paywalls.first().map(|p| p.id.clone());
            }
            let selected_pw = st
                .selected_paywall_id
                .as_deref()
                .and_then(|id| paywalls.iter().find(|p| p.id == id))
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
                // LEFT COLUMN: Live Paywalls + Offerings / Entitlements summary
                ui.allocate_ui_with_layout(
                    vec2(left_w, total_h),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ScrollArea::vertical().id_salt("fr-pw-left").show(ui, |ui| {
                            card_frame(ui).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(
                                    RichText::new(t!("build-fullrevenue-pw-live-list", count = paywalls.len()))
                                        .size(13.5)
                                        .strong()
                                        .color(color(ui, Role::FormText)),
                                );
                                ui.add_space(8.0);
                                if paywalls.is_empty() {
                                    ui.label(
                                        RichText::new(t!("build-fullrevenue-pw-empty"))
                                            .size(12.0)
                                            .color(color(ui, Role::FormTextMuted)),
                                    );
                                } else {
                                    for pw in &paywalls {
                                        let is_sel = st.selected_paywall_id.as_deref() == Some(pw.id.as_str());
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
                                                    let display = if pw.name.is_empty() { pw.id.as_str() } else { pw.name.as_str() };
                                                    ui.label(RichText::new(display).size(13.0).strong().color(color(ui, Role::FormText)));
                                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                        let badge = if pw.is_published() {
                                                            t!("build-fullrevenue-published")
                                                        } else {
                                                            t!("build-fullrevenue-draft")
                                                        };
                                                        status_pill(ui, &badge, pw.is_published());
                                                    });
                                                });
                                                let meta = format!(
                                                    "v{} · {}",
                                                    pw.revision.max(1),
                                                    pw.offering_id.as_deref().unwrap_or("default")
                                                );
                                                ui.label(RichText::new(meta).size(11.0).color(color(ui, Role::FormTextMuted)));
                                            })
                                            .response
                                            .interact(egui::Sense::click());
                                        if resp.clicked() {
                                            st.selected_paywall_id = Some(pw.id.clone());
                                        }
                                        ui.add_space(6.0);
                                    }
                                }

                                if let Some(pw) = &selected_pw {
                                    ui.add_space(6.0);
                                    ui.separator();
                                    ui.add_space(6.0);
                                    ui.horizontal_wrapped(|ui| {
                                        let run_action = |act: &'static str, st: &mut PaywallState| {
                                            match connection_creds(app) {
                                                Ok((base, pid, sk)) => {
                                                    let pwid = pw.id.clone();
                                                    spawn(&ctx, st, move || {
                                                        if act == "delete" {
                                                            fr::delete_paywall(&base, &pid, &pwid, &sk)?;
                                                        } else {
                                                            fr::paywall_action(&base, &pid, &pwid, &sk, act)?;
                                                        }
                                                        let m = fr::fetch_manifest(&base, &pid, &sk)?;
                                                        Ok(PaywallJob::Mutated { action: act.into(), manifest: m })
                                                    });
                                                }
                                                Err(e) => st.status_err = Some(e),
                                            }
                                        };
                                        if ui.add_enabled(!busy, egui::Button::new(t!("build-fullrevenue-btn-publish"))).clicked() {
                                            run_action("publish", &mut st);
                                        }
                                        if ui.add_enabled(!busy, egui::Button::new(t!("build-fullrevenue-btn-unpublish"))).clicked() {
                                            run_action("unpublish", &mut st);
                                        }
                                        if ui.add_enabled(!busy, egui::Button::new(t!("build-fullrevenue-btn-duplicate"))).clicked() {
                                            run_action("duplicate", &mut st);
                                        }
                                        if ui.add_enabled(!busy, egui::Button::new(t!("build-fullrevenue-btn-delete"))).clicked() {
                                            run_action("delete", &mut st);
                                        }
                                    });
                                }
                            });

                            ui.add_space(12.0);
                            card_frame(ui).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(
                                    RichText::new(t!("build-fullrevenue-pw-catalog-summary"))
                                        .size(13.0)
                                        .strong()
                                        .color(color(ui, Role::FormText)),
                                );
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new(t!(
                                        "build-fullrevenue-pw-counts",
                                        offerings = offerings.len(),
                                        entitlements = entitlements.len()
                                    ))
                                    .size(12.0)
                                    .color(color(ui, Role::FormTextMuted)),
                                );
                                for off in &offerings {
                                    let pkgs = off
                                        .packages
                                        .iter()
                                        .map(|p| p.lookup_key.as_str())
                                        .collect::<Vec<_>>()
                                        .join(", ");
                                    let line = if pkgs.is_empty() {
                                        format!("• {} ({})", off.lookup_key, off.id)
                                    } else {
                                        format!("• {} — {}", off.lookup_key, pkgs)
                                    };
                                    ui.label(RichText::new(line).size(11.5).color(color(ui, Role::FormText)));
                                }
                                for ent in &entitlements {
                                    ui.label(
                                        RichText::new(format!("• {} ({})", ent.lookup_key, ent.display_name))
                                            .size(11.5)
                                            .color(color(ui, Role::FormTextMuted)),
                                    );
                                }
                            });
                        });
                    },
                );

                ui.add_space(12.0);

                // CENTER COLUMN: Interactive Phone Preview + Insert NativePaywall button
                ui.allocate_ui_with_layout(
                    vec2(center_w, total_h),
                    egui::Layout::top_down(egui::Align::Center),
                    |ui| {
                        ScrollArea::vertical().id_salt("fr-pw-center").show(ui, |ui| {
                            ui.vertical_centered(|ui| {
                                let accent = parse_hex_color(&st.accent_color, color(ui, Role::FormAccent));
                                let bg = parse_hex_color(&st.background_color, color(ui, Role::FormCard));
                                let ink = parse_hex_color(&st.text_color, color(ui, Role::FormText));

                                let phone_w = (center_w - 24.0).clamp(250.0, 320.0);
                                egui::Frame::new()
                                    .fill(bg)
                                    .stroke(Stroke::new(3.0, color(ui, Role::FormCardEdge)))
                                    .corner_radius(CornerRadius::same(28))
                                    .inner_margin(Margin::same(18))
                                    .show(ui, |ui| {
                                        ui.set_width(phone_w);
                                        ui.vertical_centered(|ui| {
                                            let badge = selected_pw
                                                .as_ref()
                                                .map(|p| {
                                                    if p.is_published() {
                                                        t!("build-fullrevenue-published")
                                                    } else {
                                                        t!("build-fullrevenue-draft")
                                                    }
                                                })
                                                .unwrap_or_else(|| t!("build-fullrevenue-preview-badge"));
                                            egui::Frame::new()
                                                .fill(accent.gamma_multiply(0.16))
                                                .corner_radius(CornerRadius::same(99))
                                                .inner_margin(Margin::symmetric(10, 4))
                                                .show(ui, |ui| {
                                                    ui.label(RichText::new(badge).size(10.5).strong().color(accent));
                                                });

                                            ui.add_space(10.0);
                                            let heading = selected_pw
                                                .as_ref()
                                                .filter(|p| !p.name.is_empty())
                                                .map(|p| p.name.clone())
                                                .or_else(|| selected_tpl.as_ref().map(|t| t.name.clone()))
                                                .unwrap_or_else(|| t!("build-fullrevenue-pw-preview-heading"));
                                            ui.label(RichText::new(heading).size(19.0).strong().color(ink));

                                            if let Some(tpl) = &selected_tpl {
                                                ui.add_space(4.0);
                                                ui.label(
                                                    RichText::new(&tpl.description)
                                                        .size(12.0)
                                                        .color(ink.gamma_multiply(0.7)),
                                                );
                                            }

                                            ui.add_space(14.0);
                                            for (idx, (plan, price, sub)) in [
                                                ("$rc_annual", "$49.99 / yr", "Best value · Save 40%"),
                                                ("$rc_monthly", "$6.99 / mo", "Flexible monthly"),
                                            ]
                                            .iter()
                                            .enumerate()
                                            {
                                                let highlight = idx == 0;
                                                egui::Frame::new()
                                                    .fill(if highlight { accent.gamma_multiply(0.12) } else { ink.gamma_multiply(0.05) })
                                                    .stroke(Stroke::new(if highlight { 1.5 } else { 1.0 }, if highlight { accent } else { ink.gamma_multiply(0.15) }))
                                                    .corner_radius(CornerRadius::same(12))
                                                    .inner_margin(Margin::symmetric(12, 10))
                                                    .show(ui, |ui| {
                                                        ui.set_width(ui.available_width());
                                                        ui.horizontal(|ui| {
                                                            ui.vertical(|ui| {
                                                                ui.label(RichText::new(*plan).size(13.0).strong().color(ink));
                                                                ui.label(RichText::new(*sub).size(11.0).color(ink.gamma_multiply(0.65)));
                                                            });
                                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                                ui.label(RichText::new(*price).size(13.5).strong().color(if highlight { accent } else { ink }));
                                                            });
                                                        });
                                                    });
                                                ui.add_space(8.0);
                                            }

                                            ui.add_space(6.0);
                                            egui::Frame::new()
                                                .fill(accent)
                                                .corner_radius(CornerRadius::same(12))
                                                .inner_margin(Margin::symmetric(16, 11))
                                                .show(ui, |ui| {
                                                    ui.set_width(ui.available_width());
                                                    ui.vertical_centered(|ui| {
                                                        ui.label(
                                                            RichText::new(t!("build-fullrevenue-pw-preview-cta"))
                                                                .size(14.0)
                                                                .strong()
                                                                .color(Color32::WHITE),
                                                        );
                                                    });
                                                });

                                            ui.add_space(8.0);
                                            ui.label(
                                                RichText::new(t!("build-fullrevenue-pw-preview-footer"))
                                                    .size(10.5)
                                                    .color(ink.gamma_multiply(0.6)),
                                            );
                                        });
                                    });

                                ui.add_space(14.0);
                                let offering_for_widget = selected_pw
                                    .as_ref()
                                    .and_then(|pw| {
                                        pw.offering_id.as_deref().and_then(|oid| {
                                            offerings
                                                .iter()
                                                .find(|o| o.id == oid || o.lookup_key == oid)
                                                .map(|o| o.lookup_key.clone())
                                        })
                                    })
                                    .unwrap_or_else(|| st.offering_key.clone());

                                if ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new(t!("build-fullrevenue-pw-add-widget"))
                                                .size(13.0)
                                                .strong()
                                                .color(color(ui, Role::BgWindow)),
                                        )
                                        .fill(color(ui, Role::FormAccent))
                                        .corner_radius(CornerRadius::same(8))
                                        .min_size(vec2(phone_w, 34.0)),
                                    )
                                    .clicked()
                                {
                                    let page_name = insert_native_paywall_widget(app, &offering_for_widget);
                                    st.status_err = None;
                                    st.status_ok = Some(t!(
                                        "build-fullrevenue-pw-widget-added",
                                        page = page_name.as_str(),
                                        offering = offering_for_widget.as_str()
                                    ));
                                }
                            });
                        });
                    },
                );

                ui.add_space(12.0);

                // RIGHT COLUMN: Auto-Create Paywall (1-Click)
                ui.allocate_ui_with_layout(
                    vec2(right_w, total_h),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ScrollArea::vertical().id_salt("fr-pw-right").show(ui, |ui| {
                            card_frame(ui).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(
                                    RichText::new(t!("build-fullrevenue-pw-autocreate-title"))
                                        .size(14.0)
                                        .strong()
                                        .color(color(ui, Role::FormText)),
                                );
                                ui.label(
                                    RichText::new(t!("build-fullrevenue-pw-autocreate-help"))
                                        .size(11.5)
                                        .color(color(ui, Role::FormTextMuted)),
                                );
                                ui.add_space(10.0);

                                // Template picker (10 templates)
                                ui.label(RichText::new(t!("build-fullrevenue-pw-template")).size(12.0).strong().color(color(ui, Role::FormText)));
                                ui.add_space(4.0);
                                let sel_name = selected_tpl.as_ref().map(|x| x.name.as_str()).unwrap_or(&st.selected_template_id);
                                egui::ComboBox::from_id_salt("fr-pw-template-select")
                                    .selected_text(sel_name)
                                    .width(ui.available_width())
                                    .show_ui(ui, |ui| {
                                        for tpl in &templates {
                                            ui.selectable_value(&mut st.selected_template_id, tpl.id.clone(), &tpl.name);
                                        }
                                    });
                                if let Some(tpl) = &selected_tpl {
                                    ui.add_space(4.0);
                                    ui.label(RichText::new(&tpl.description).size(11.5).color(color(ui, Role::FormTextMuted)));
                                    if let Some(ev) = &tpl.evidence {
                                        ui.label(RichText::new(ev).size(11.0).strong().color(color(ui, Role::SuccessMuted)));
                                    }
                                }

                                ui.add_space(10.0);
                                let field = |ui: &mut Ui, label: String, val: &mut String, hint: String| {
                                    ui.label(RichText::new(label).size(11.5).color(color(ui, Role::FormTextMuted)));
                                    ui.add_sized(
                                        [ui.available_width(), 28.0],
                                        egui::TextEdit::singleline(val).hint_text(hint),
                                    );
                                    ui.add_space(6.0);
                                };

                                field(ui, t!("build-fullrevenue-pw-field-name"), &mut st.name, t!("build-fullrevenue-pw-field-name-hint"));
                                field(ui, t!("build-fullrevenue-pw-field-offering"), &mut st.offering_key, t!("build-fullrevenue-pw-field-offering-hint"));
                                field(ui, t!("build-fullrevenue-pw-field-entitlement"), &mut st.entitlement_key, t!("build-fullrevenue-pw-field-entitlement-hint"));
                                field(ui, t!("build-fullrevenue-pw-field-app-name"), &mut st.app_name, t!("build-fullrevenue-pw-field-app-name-hint"));
                                field(ui, t!("build-fullrevenue-pw-field-accent"), &mut st.accent_color, t!("build-fullrevenue-color-hint"));
                                field(ui, t!("build-fullrevenue-pw-field-bg"), &mut st.background_color, t!("build-fullrevenue-color-hint"));
                                field(ui, t!("build-fullrevenue-pw-field-text"), &mut st.text_color, t!("build-fullrevenue-color-hint"));
                                field(ui, t!("build-fullrevenue-pw-field-locale"), &mut st.locale, t!("build-fullrevenue-pw-field-locale-hint"));
                                field(ui, t!("build-fullrevenue-pw-field-terms"), &mut st.terms_url, t!("build-fullrevenue-url-hint"));
                                field(ui, t!("build-fullrevenue-pw-field-privacy"), &mut st.privacy_url, t!("build-fullrevenue-url-hint"));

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
                                            RichText::new(t!("build-fullrevenue-pw-btn-autocreate"))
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
                                            let req = fr::AutoPaywallRequest {
                                                template_id: opt(&st.selected_template_id),
                                                name: opt(&st.name),
                                                offering_lookup_key: opt(&st.offering_key),
                                                entitlement_lookup_key: opt(&st.entitlement_key),
                                                app_name: opt(&st.app_name),
                                                accent_color: opt(&st.accent_color),
                                                background_color: opt(&st.background_color),
                                                text_color: opt(&st.text_color),
                                                terms_url: opt(&st.terms_url),
                                                privacy_url: opt(&st.privacy_url),
                                                locale: opt(&st.locale),
                                                publish: st.publish,
                                                replace_existing: st.replace_existing,
                                            };
                                            spawn(&ctx, &mut st, move || {
                                                let res = fr::auto_create_paywall(&base, &pid, &sk, &req)?;
                                                Ok(PaywallJob::AutoCreated(res))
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
