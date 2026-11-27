//! Shared pieces of the App Settings pages, measured on the original's captures
//! (evidence/original-screens20261113/settings): the page padding, cards with "Title ⌄",
//! switches left of their labels, labelled fields, caps labels, link rows and empty states.
use crate::app::*;
use egui::{vec2, Color32, FontFamily, FontId, RichText, Stroke, Ui};

/// Switch fills sampled on the Platforms capture, in sRGB (on is the accent 0x4b39ef, off
/// 0x333b44), 30×17.
pub const SWITCH_ON: Color32 = Color32::from_rgb(0x4b, 0x39, 0xef);
pub const SWITCH_OFF: Color32 = Color32::from_rgb(0x33, 0x3b, 0x44);
pub const SWITCH_SIZE: egui::Vec2 = egui::Vec2::new(30.0, 17.0);
/// Card edge and fill sampled on the Platforms and GitHub captures.
pub const CARD_BORDER: Color32 = Color32::from_rgb(0x26, 0x2b, 0x34);
pub const CARD_FILL: Color32 = Color32::from_rgb(0x16, 0x19, 0x1d);
pub const FIELD_BORDER: Color32 = Color32::from_rgb(0x25, 0x2a, 0x30);

fn lucide(size: f32) -> FontId { FontId::new(size, FontFamily::Name("lucide-light".into())) }
pub fn bold(size: f32) -> FontId { FontId::new(size, crate::render::bold_family()) }

/// A left-to-right row of a given height (egui's horizontal rows start at the 32-high interact
/// size the settings pages use for their fields).
pub fn row<R>(ui: &mut Ui, height: f32, add: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<R> {
    let before = ui.spacing().interact_size.y;
    ui.spacing_mut().interact_size.y = height;
    let response = ui.horizontal(|ui| {
        ui.spacing_mut().interact_size.y = before;
        add(ui)
    });
    ui.spacing_mut().interact_size.y = before;
    response
}

/// The original's switch: a 30×17 pill, white knob.
pub fn switch(ui: &mut Ui, on: &mut bool, label: &str) -> egui::Response {
    let (rect, mut response) = ui.allocate_exact_size(SWITCH_SIZE, egui::Sense::click());
    if response.clicked() { *on = !*on; response.mark_changed(); }
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, ui.is_enabled(), *on, label));
    let fill = if !ui.is_enabled() { SWITCH_OFF.gamma_multiply(0.6) } else if *on { SWITCH_ON } else { SWITCH_OFF };
    ui.painter().rect_filled(rect, 8.5, fill);
    let x = if *on { rect.right() - 8.5 } else { rect.left() + 8.5 };
    ui.painter().circle_filled(egui::pos2(x, rect.center().y), 6.5, if ui.is_enabled() { Color32::WHITE } else { Color32::from_gray(170) });
    response
}

/// A muted note, 13 high.
pub fn note(ui: &mut Ui, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).size(13.0).color(MUTED)).wrap());
}

/// An outlined chip button with a Lucide glyph ("Tutorial", "Docs", "Add Value").
pub fn outlined(ui: &mut Ui, glyph: Option<char>, label: &str, height: f32) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(label.to_string(), bold(13.0), TEXT);
    let icon = if glyph.is_some() { 18.0 } else { 0.0 };
    let (rect, response) = ui.allocate_exact_size(vec2(galley.size().x + icon + 24.0, height), egui::Sense::click());
    ui.painter().rect(rect, 8, if response.hovered() { PANEL2 } else { Color32::TRANSPARENT }, Stroke::new(1.0, CARD_BORDER), egui::StrokeKind::Inside);
    if let Some(glyph) = glyph {
        ui.painter().text(rect.left_center() + vec2(18.0, 0.0), egui::Align2::CENTER_CENTER, glyph.to_string(), lucide(13.0), TEXT);
    }
    ui.painter().galley(rect.left_center() + vec2(12.0 + icon, -galley.size().y / 2.0), galley, TEXT);
    response
}

/// "+ Add Animated …" under a value: outlined, regular weight, muted until it can be used.
pub fn add_animated(ui: &mut Ui, label: &str, enabled: bool) -> egui::Response {
    // « + Add Animated Opacity » (03-column/01-panneau-haut): 32 high, edged #212529, the plus centred 24 in, the label
    // 39 in, 21 after it; #7B7D80 while it can't be used.
    let colour = if enabled { TEXT } else { ADD_DISABLED };
    let galley = ui.painter().layout_no_wrap(label.to_string(), egui::FontId::proportional(13.0), colour);
    let (rect, response) = ui.allocate_exact_size(vec2((galley.size().x + 39.0 + 21.0).round(), 32.0), if enabled { egui::Sense::click() } else { egui::Sense::hover() });
    ui.painter().rect(rect, 8, if enabled && response.hovered() { PANEL2 } else { Color32::TRANSPARENT }, Stroke::new(1.0, ADD_EDGE), egui::StrokeKind::Inside);
    ui.painter().text(rect.left_center() + vec2(24.0, 0.0), egui::Align2::CENTER_CENTER, '\u{e13d}'.to_string(), lucide(13.0), colour);
    ui.painter().galley(rect.left_center() + vec2(39.0, -galley.size().y / 2.0), galley, colour);
    response
}
const ADD_DISABLED: Color32 = Color32::from_rgb(0x7B, 0x7D, 0x80);
const ADD_EDGE: Color32 = Color32::from_rgb(0x21, 0x25, 0x29);

/// A filled accent button ("Add Library", "Deploy to App Store").
pub fn primary(ui: &mut Ui, glyph: Option<char>, label: &str) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(label.to_string(), bold(13.0), Color32::WHITE);
    let icon = if glyph.is_some() { 18.0 } else { 0.0 };
    let (rect, response) = ui.allocate_exact_size(vec2(galley.size().x + icon + 24.0, 30.0), egui::Sense::click());
    let fill = if !ui.is_enabled() { ACCENT.gamma_multiply(0.5) } else if response.hovered() { ACCENT_HI } else { ACCENT };
    ui.painter().rect_filled(rect, 8, fill);
    if let Some(glyph) = glyph {
        ui.painter().text(rect.left_center() + vec2(18.0, 0.0), egui::Align2::CENTER_CENTER, glyph.to_string(), lucide(13.0), Color32::WHITE);
    }
    ui.painter().galley(rect.left_center() + vec2(12.0 + icon, -galley.size().y / 2.0), galley, Color32::WHITE);
    response
}

/// A 32×32 outlined square holding one glyph ("Or use our setup wizard").
pub fn icon_button(ui: &mut Ui, glyph: char, tip: &str) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(32.0, 32.0), egui::Sense::click());
    ui.painter().rect(rect, 8, if response.hovered() { PANEL2 } else { Color32::TRANSPARENT }, Stroke::new(1.0, FIELD_BORDER), egui::StrokeKind::Inside);
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, glyph.to_string(), lucide(14.0), TEXT);
    response.on_hover_text(tip)
}

/// A select box drawn like the original's "▣ Select asset ⌄": a Lucide glyph, the text and a
/// chevron in a 30-high outlined box. Pair it with `egui::Popup::menu` for the choices.
pub fn select_box(ui: &mut Ui, width: f32, glyph: Option<char>, text: &str, muted: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(width, 30.0), egui::Sense::click());
    ui.painter().rect(rect, 6, if response.hovered() { PANEL2 } else { Color32::TRANSPARENT }, Stroke::new(1.0, FIELD_BORDER), egui::StrokeKind::Inside);
    let mut x = rect.left() + 10.0;
    if let Some(glyph) = glyph {
        ui.painter().text(egui::pos2(x + 6.0, rect.center().y), egui::Align2::CENTER_CENTER, glyph.to_string(), lucide(13.0), MUTED);
        x += 22.0;
    }
    let clip = ui.painter().with_clip_rect(egui::Rect::from_min_max(rect.min, egui::pos2(rect.right() - 26.0, rect.bottom())));
    clip.text(egui::pos2(x, rect.center().y), egui::Align2::LEFT_CENTER, text, FontId::proportional(14.0), if muted { MUTED } else { TEXT });
    ui.painter().text(rect.right_center() - vec2(14.0, 0.0), egui::Align2::CENTER_CENTER, LUCIDE_CHEVRON_DOWN.to_string(), lucide(12.0), MUTED);
    response
}

/// The font picker's box: the chosen family's name in its own font when the editor has it (the capture's
/// "Inter Tight" is narrower than Inter), else in Inter. 13 points, as the Theme panel's.
pub fn font_box(ui: &mut Ui, width: f32, name: &str) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(width, 30.0), egui::Sense::click());
    ui.painter().rect(rect, 6, if response.hovered() { PANEL2 } else { Color32::TRANSPARENT }, Stroke::new(1.0, crate::setup_kit::FIELD_EDGE), egui::StrokeKind::Inside);
    let variant = if name.eq_ignore_ascii_case("Inter Tight") { crate::render::inter_tight_family() } else { egui::FontFamily::Proportional };
    ui.painter().text(rect.left_center() + vec2(7.0, 0.0), egui::Align2::LEFT_CENTER, name, FontId::new(13.0, variant), TEXT);
    ui.painter().text(rect.right_center() - vec2(16.0, 0.0), egui::Align2::CENTER_CENTER, LUCIDE_CHEVRON_DOWN.to_string(), crate::setup_kit::lucide(14.0), MUTED);
    response
}
