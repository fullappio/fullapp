pub mod onboarding;
pub mod paywall;
pub mod phone;

pub use onboarding::page as onboarding_page;
pub use paywall::page as paywall_page;
pub use phone::{
    color_picker_row, contrast_ink, draw_device_toolbar, draw_studio_phone, hex_of, is_dark_color,
    AppDesignTokens, StudioPhoneConfig,
};

use crate::core::project_setting::fullrevenue as fr_setting;
use crate::setting::integration::payment::fullrevenue as fr;
use crate::studio::{FlowApp, LeftTab};
use egui::{vec2, Color32, CornerRadius, Margin, RichText, Stroke, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};

/// Navigates to Project Settings › In App Purchases focused on FullRevenue.
pub fn open_fullrevenue_settings(app: &mut FlowApp) {
    app.editor.left = LeftTab::Settings;
    let _ = crate::setting::go_to(&mut app.schema, "FullRevenue");
}

pub fn current_page_index(app: &FlowApp) -> usize {
    if let crate::studio::Editing::Page(id) = app.editor.editing {
        if let Some(pos) = app.project.pages.iter().position(|p| p.id == id) {
            return pos;
        }
    }
    0
}

pub fn parse_hex_color(raw: &str, fallback: Color32) -> Color32 {
    let s = raw.trim().trim_start_matches('#');
    let parsed = match s.len() {
        6 => u32::from_str_radix(s, 16).ok().map(|v| ((v >> 16) as u8, ((v >> 8) & 0xff) as u8, (v & 0xff) as u8)),
        8 => u32::from_str_radix(s, 16).ok().map(|v| (((v >> 16) & 0xff) as u8, ((v >> 8) & 0xff) as u8, (v & 0xff) as u8)),
        _ => None,
    };
    match parsed {
        Some((r, g, b)) => Color32::from_rgb(r, g, b),
        None => fallback,
    }
}

pub fn status_pill(ui: &mut Ui, label: &str, active: bool) {
    let (fill, ink) = if active {
        (color(ui, Role::SuccessMuted).gamma_multiply(0.18), color(ui, Role::SuccessMuted))
    } else {
        (color(ui, Role::FormHover), color(ui, Role::FormTextMuted))
    };
    egui::Frame::new()
        .fill(fill)
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(label).size(11.0).strong().color(ink));
        });
}

pub fn card_frame(ui: &Ui) -> egui::Frame {
    egui::Frame::new()
        .fill(color(ui, Role::FormCard))
        .stroke(Stroke::new(1.0, color(ui, Role::FormCardEdge)))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(14))
}

pub struct HeaderAction {
    pub refresh: bool,
}

/// Top connection header bar shared by the Paywall and Onboarding FullRevenue workspaces.
pub fn draw_header(app: &mut FlowApp, ui: &mut Ui, title: &str, subtitle: &str, busy: bool) -> HeaderAction {
    let mut action = HeaderAction { refresh: false };
    let enabled = fr::active(&app.project);
    let url = fr::instance_url(&app.project);
    let pid = fr_setting::PROJECT_ID.get(&app.project);
    let pname = fr_setting::PROJECT_NAME.get(&app.project);
    let has_secret = fr::load_secret(&app.project).is_some();
    let connected = enabled && !url.is_empty() && !pid.is_empty();

    egui::Frame::new()
        .fill(color(ui, Role::FormCard))
        .stroke(Stroke::new(1.0, color(ui, Role::FormCardEdge)))
        .inner_margin(Margin::symmetric(20, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new(title).size(17.0).strong().color(color(ui, Role::FormText)));
                    ui.label(RichText::new(subtitle).size(12.0).color(color(ui, Role::FormTextMuted)));
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(t!("build-fullrevenue-configure"))
                                    .size(12.5)
                                    .color(color(ui, Role::FormText)),
                            )
                            .fill(color(ui, Role::FormHover))
                            .corner_radius(CornerRadius::same(7))
                            .min_size(vec2(140.0, 30.0)),
                        )
                        .clicked()
                    {
                        open_fullrevenue_settings(app);
                    }

                    ui.add_space(8.0);
                    let refresh_lbl = if busy {
                        t!("build-fullrevenue-syncing")
                    } else {
                        t!("build-fullrevenue-refresh-sync")
                    };
                    if ui
                        .add_enabled(
                            !busy && connected && has_secret,
                            egui::Button::new(
                                RichText::new(refresh_lbl)
                                    .size(12.5)
                                    .strong()
                                    .color(color(ui, Role::BgWindow)),
                            )
                            .fill(color(ui, Role::FormAccent))
                            .corner_radius(CornerRadius::same(7))
                            .min_size(vec2(118.0, 30.0)),
                        )
                        .clicked()
                    {
                        action.refresh = true;
                    }

                    ui.add_space(12.0);
                    if connected {
                        let label = if pname.is_empty() {
                            format!("{pid} · {url}")
                        } else {
                            format!("{pname} ({pid}) · {url}")
                        };
                        status_pill(ui, &label, true);
                    } else {
                        status_pill(ui, &t!("build-fullrevenue-not-connected"), false);
                    }
                });
            });
        });

    if !connected || !has_secret {
        ui.add_space(8.0);
        egui::Frame::new()
            .fill(color(ui, Role::Warning).gamma_multiply(0.12))
            .stroke(Stroke::new(1.0, color(ui, Role::Warning).gamma_multiply(0.45)))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let msg = if !enabled {
                        t!("build-fullrevenue-banner-enable")
                    } else if url.is_empty() || pid.is_empty() {
                        t!("build-fullrevenue-banner-project")
                    } else {
                        t!("build-fullrevenue-banner-secret")
                    };
                    ui.label(RichText::new(msg).size(12.5).color(color(ui, Role::FormText)));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .button(RichText::new(t!("build-fullrevenue-open-settings")).size(12.0).strong())
                            .clicked()
                        {
                            open_fullrevenue_settings(app);
                        }
                    });
                });
            });
    }

    action
}

pub fn connection_creds(app: &FlowApp) -> Result<(String, String, String), String> {
    let base = fr::instance_url(&app.project);
    let pid = fr_setting::PROJECT_ID.get(&app.project);
    let sk = fr::load_secret(&app.project).unwrap_or_default();
    if base.trim().is_empty() {
        return Err(t!("build-fullrevenue-err-no-instance"));
    }
    if pid.trim().is_empty() {
        return Err(t!("build-fullrevenue-err-no-project"));
    }
    if sk.trim().is_empty() {
        return Err(t!("build-fullrevenue-err-no-secret"));
    }
    Ok((base, pid, sk))
}

#[cfg(test)]
mod tests;
