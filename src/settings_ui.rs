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
/// Space between two cards (18 on the captures, less egui's 8 item spacing).
pub const BLOCK_GAP: f32 = 10.0;
/// Space between a page's subtitle and its first block (11, less the item spacing).
pub const HEADER_GAP: f32 = 11.0;

fn lucide(size: f32) -> FontId { FontId::new(size, FontFamily::Name("lucide-light".into())) }
pub fn bold(size: f32) -> FontId { FontId::new(size, crate::render::bold_family()) }

/// A settings page: no panel of its own (the settings card is the panel), the title at the
/// original's place (cap top 81, left 409 in a 1462-wide window).
pub fn page(ui: &mut Ui, id: impl std::hash::Hash, content: impl FnOnce(&mut Ui)) {
    egui::ScrollArea::vertical().id_salt(id).auto_shrink([false, false]).show(ui, |ui| {
        egui::Frame::new().inner_margin(egui::Margin { left: 20, right: 20, top: 9, bottom: 24 }).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().interact_size.y = 32.0;
            // Fields: a 1-point edge (0x22252a on the Permissions capture) over the field fill.
            let visuals = ui.visuals_mut();
            visuals.extreme_bg_color = CARD_FILL;
            visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, FIELD_BORDER);
            visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, CARD_BORDER.gamma_multiply(1.6));
            content(ui);
        });
    });
}

/// The page header (title, chips, subtitle) followed by the gap to the first block.
pub fn header(ui: &mut Ui, name: &str, group: &str) -> bool {
    let drawn = crate::settings_header::draw(ui, name, group);
    ui.add_space(HEADER_GAP);
    drawn
}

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

/// A switch left of its label: 8 apart with a 14 label (inside cards), or 12 apart with a muted
/// 13 label (a page's "Enable …" row).
pub fn switch_label(ui: &mut Ui, on: &mut bool, label: &str, enable_row: bool) -> bool {
    let before = *on;
    row(ui, 20.0, |ui| {
        ui.spacing_mut().item_spacing.x = if enable_row { 12.0 } else { 8.0 };
        ui.set_min_height(20.0);
        switch(ui, on, label);
        let text = if enable_row { RichText::new(label).size(13.0).color(MUTED) } else { RichText::new(label).size(14.0).color(TEXT) };
        if ui.add(egui::Label::new(text).sense(egui::Sense::click())).clicked() { *on = !*on; }
    });
    *on != before
}

/// A switch row bound to a project setting.
pub fn switch_setting(p: &mut crate::model::Project, ui: &mut Ui, key: &str, label: &str, default: bool, enable_row: bool) -> bool {
    let mut on = crate::settings::get(p, key, if default { "true" } else { "false" }) == "true";
    if switch_label(ui, &mut on, label, enable_row) { p.settings.insert(key.into(), on.to_string()); }
    on
}

/// A muted note, 13 high.
pub fn note(ui: &mut Ui, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).size(13.0).color(MUTED)).wrap());
}

/// "MOBILE", "WEB", "PAGES AND COMPONENTS": small bold muted caps.
pub fn caps(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).font(bold(12.0)).color(MUTED));
}

/// A label (13, muted, with a red asterisk when required) over a 30-high field.
pub fn field(ui: &mut Ui, width: f32, label: &str, required: bool, value: &mut String, hint: &str) -> bool {
    let mut changed = false;
    ui.vertical(|ui| {
        ui.set_width(width);
        ui.spacing_mut().item_spacing.y = 0.0;
        if !label.is_empty() {
            row(ui, 16.0, |ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                ui.label(RichText::new(label).size(13.0).color(MUTED));
                if required { ui.label(RichText::new("*").size(13.0).color(RED)); }
            });
            ui.add_space(6.0);
        }
        changed = ui.add_sized([width, 30.0], egui::TextEdit::singleline(value).hint_text(hint).vertical_align(egui::Align::Center)).changed();
    });
    changed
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

/// A card: "Title ⌄" (folds it when `fold` is Some) with an optional subtitle and a right-hand
/// area, then its content. Measured on Platforms: 24 inside, title cap 20 below the top,
/// subtitle 24 below the title, 18 between cards.
pub fn card(ui: &mut Ui, id: &str, title: &str, fold: Option<bool>, subtitle: &str, right: impl FnOnce(&mut Ui), content: impl FnOnce(&mut Ui)) {
    card_full(ui, id, None, title, "", fold, subtitle, right, content);
}

/// A card whose title has a leading glyph (App Store Connect's key); the subtitle lines up
/// with the title.
pub fn card_with(ui: &mut Ui, id: &str, glyph: Option<char>, title: &str, fold: Option<bool>, subtitle: &str, right: impl FnOnce(&mut Ui), content: impl FnOnce(&mut Ui)) {
    card_full(ui, id, glyph, title, "", fold, subtitle, right, content);
}

/// A card whose title is followed by a badge (Environment Values · Production).
pub fn card_badge(ui: &mut Ui, id: &str, title: &str, badge_text: &str, subtitle: &str, right: impl FnOnce(&mut Ui), content: impl FnOnce(&mut Ui)) {
    card_full(ui, id, None, title, badge_text, None, subtitle, right, content);
}

#[allow(clippy::too_many_arguments)]
fn card_full(ui: &mut Ui, id: &str, glyph: Option<char>, title: &str, badge_text: &str, fold: Option<bool>, subtitle: &str, right: impl FnOnce(&mut Ui), content: impl FnOnce(&mut Ui)) {
    let key = ui.make_persistent_id(("settings-card", id));
    let mut open = match fold { Some(default) => ui.data(|d| d.get_temp::<bool>(key).unwrap_or(default)), None => true };
    let indent = if glyph.is_some() { 24.0 } else { 0.0 };
    egui::Frame::new().fill(CARD_FILL).stroke(Stroke::new(1.0, CARD_BORDER)).corner_radius(12)
        .inner_margin(egui::Margin { left: 24, right: 24, top: 21, bottom: 18 }).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let spacing = ui.spacing().item_spacing.y;
            ui.spacing_mut().item_spacing.y = 0.0;
            row(ui, 20.0, |ui| {
                ui.set_min_height(20.0);
                ui.spacing_mut().item_spacing.x = 6.0;
                if let Some(glyph) = glyph {
                    let (rect, _) = ui.allocate_exact_size(vec2(18.0, 20.0), egui::Sense::hover());
                    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, glyph.to_string(), lucide(14.0), MUTED);
                }
                let title_resp = ui.add(egui::Label::new(RichText::new(title).font(bold(14.0)).color(TEXT)).sense(if fold.is_some() { egui::Sense::click() } else { egui::Sense::hover() }));
                if fold.is_some() {
                    let (rect, chevron) = ui.allocate_exact_size(vec2(12.0, 20.0), egui::Sense::click());
                    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, if open { LUCIDE_CHEVRON_DOWN } else { LUCIDE_CHEVRON_RIGHT }.to_string(), lucide(12.0), MUTED);
                    if title_resp.clicked() || chevron.clicked() {
                        open = !open;
                        ui.data_mut(|d| d.insert_temp(key, open));
                    }
                }
                if !badge_text.is_empty() {
                    ui.add_space(2.0);
                    badge(ui, badge_text);
                }
                let full = ui.max_rect();
                let band = egui::Rect::from_min_max(egui::pos2(full.left(), full.center().y - 16.0), egui::pos2(full.right(), full.center().y + 16.0));
                let mut side = ui.new_child(egui::UiBuilder::new().max_rect(band).layout(egui::Layout::right_to_left(egui::Align::Center)));
                right(&mut side);
            });
            if open && !subtitle.is_empty() {
                ui.add_space(6.0);
                row(ui, 16.0, |ui| {
                    ui.add_space(indent);
                    note(ui, subtitle);
                });
            }
            ui.spacing_mut().item_spacing.y = spacing;
            if open {
                ui.add_space(if subtitle.is_empty() { 8.0 } else { 17.0 });
                content(ui);
            }
        });
    ui.add_space(BLOCK_GAP);
}

/// A small grey badge ("Production", "Page", "Component").
pub fn badge(ui: &mut Ui, text: &str) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(text.to_string(), bold(11.5), MUTED);
    let (rect, response) = ui.allocate_exact_size(vec2(galley.size().x + 16.0, 20.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 10, PANEL2);
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, MUTED);
    response
}

/// "◌ Not set up": a dashed circle and a muted note (App Store Connect, Google Play Console).
pub fn not_set_up(ui: &mut Ui) {
    ui.label(RichText::new("Not set up").size(13.0).color(MUTED));
    let (rect, _) = ui.allocate_exact_size(vec2(14.0, 14.0), egui::Sense::hover());
    let center = rect.center();
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::TAU / 8.0;
        let b = a + std::f32::consts::TAU / 16.0;
        ui.painter().line_segment([center + vec2(a.cos(), a.sin()) * 5.5, center + vec2(b.cos(), b.sin()) * 5.5], Stroke::new(1.2, MUTED));
    }
}

/// A bordered choice with a radio dot (Dev Environments' "Production").
pub fn radio_card(ui: &mut Ui, selected: bool, label: &str) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(240.0, 36.0), egui::Sense::click());
    let edge = if selected { ACCENT } else { CARD_BORDER };
    ui.painter().rect(rect, 8, if selected { ACCENT.gamma_multiply(0.06) } else { Color32::TRANSPARENT }, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
    let dot = rect.left_center() + vec2(19.0, 0.0);
    ui.painter().circle_stroke(dot, 5.5, Stroke::new(1.5, if selected { ACCENT_HI } else { MUTED }));
    if selected { ui.painter().circle_filled(dot, 2.8, ACCENT_HI); }
    ui.painter().text(rect.left_center() + vec2(35.0, 0.0), egui::Align2::LEFT_CENTER, label, FontId::proportional(14.0), TEXT);
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, selected, label));
    response
}

/// A full-width outlined button with a centred glyph and label ("⇪ Upload Private Key").
pub fn wide_button(ui: &mut Ui, width: f32, glyph: Option<char>, label: &str) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(label.to_string(), bold(13.0), TEXT);
    let (rect, response) = ui.allocate_exact_size(vec2(width, 30.0), egui::Sense::click());
    ui.painter().rect(rect, 8, if response.hovered() { PANEL2 } else { Color32::TRANSPARENT }, Stroke::new(1.0, FIELD_BORDER), egui::StrokeKind::Inside);
    let icon = if glyph.is_some() { 20.0 } else { 0.0 };
    let left = rect.center().x - (galley.size().x + icon) / 2.0;
    if let Some(glyph) = glyph {
        ui.painter().text(egui::pos2(left + 6.0, rect.center().y), egui::Align2::CENTER_CENTER, glyph.to_string(), lucide(13.0), TEXT);
    }
    ui.painter().galley(egui::pos2(left + icon, rect.center().y - galley.size().y / 2.0), galley, TEXT);
    response
}

/// "Select asset ⌄" with an image glyph and an upload button beside it (Web Deployment's
/// Favicon and Social Share Image, App Assets).
pub fn asset_picker(p: &mut crate::model::Project, ui: &mut Ui, key: &str, label: &str, extensions: &[&str]) {
    ui.label(RichText::new(label).size(13.0).color(MUTED));
    ui.add_space(2.0);
    let current = crate::settings::get(p, key, "");
    let assets: Vec<String> = p.assets.clone();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        let width = (ui.available_width() - 30.0).max(80.0);
        let shown = if current.is_empty() { "Select asset".to_string() } else {
            std::path::Path::new(&current).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or(current.clone())
        };
        let mut chosen = current.clone();
        let picker = select_box(ui, width, Some('\u{e0f6}'), &shown, current.is_empty());
        egui::Popup::menu(&picker).show(|ui| {
            ui.set_min_width(width - 16.0);
            if assets.is_empty() { ui.label(RichText::new("No assets yet").color(MUTED)); }
            for name in &assets { ui.selectable_value(&mut chosen, name.clone(), name); }
            if !current.is_empty() && ui.selectable_label(false, "None").clicked() { chosen.clear(); }
        });
        if chosen != current {
            if chosen.is_empty() { p.settings.remove(key); } else { p.settings.insert(key.into(), chosen); }
        }
        let (rect, upload) = ui.allocate_exact_size(vec2(18.0, 30.0), egui::Sense::click());
        ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, '\u{e19e}'.to_string(), lucide(13.0), MUTED);
        if upload.on_hover_text("Upload").clicked() {
            if let Some(file) = crate::file_dialog::FileDialog::new().add_filter(label, extensions).pick_file() {
                p.settings.insert(key.into(), file.display().to_string());
            }
        }
    });
}

/// A colour field: swatch, hex value and a clear button (Web Deployment's Status Bar Color).
pub fn color_field(p: &mut crate::model::Project, ui: &mut Ui, key: &str, label: &str, default: &str) {
    ui.label(RichText::new(label).size(13.0).color(MUTED));
    ui.add_space(2.0);
    let mut value = crate::settings::get(p, key, default);
    let width = ui.available_width();
    let response = ui.add_sized([width, 30.0], egui::TextEdit::singleline(&mut value).vertical_align(egui::Align::Center)
        .margin(egui::Margin { left: 32, right: 28, top: 0, bottom: 0 }));
    if response.changed() { p.settings.insert(key.into(), value.clone()); }
    let swatch = egui::Rect::from_center_size(response.rect.left_center() + vec2(16.0, 0.0), vec2(14.0, 14.0));
    let color = crate::settings_visual::hex_color(&value, Color32::WHITE);
    ui.painter().rect(swatch, 3, color, Stroke::new(1.0, FIELD_BORDER), egui::StrokeKind::Inside);
    let clear = egui::Rect::from_center_size(response.rect.right_center() - vec2(15.0, 0.0), vec2(16.0, 16.0));
    ui.painter().text(clear.center(), egui::Align2::CENTER_CENTER, LUCIDE_X.to_string(), lucide(12.0), MUTED);
    if ui.interact(clear, ui.id().with(("clear-color", key)), egui::Sense::click()).clicked() { p.settings.insert(key.into(), default.into()); }
}

/// A card that only folds open: "Title ›" with an optional right-hand note ("No APIs declared").
pub fn folded_card(ui: &mut Ui, id: &str, glyph: Option<char>, title: &str, right_note: &str, content: impl FnOnce(&mut Ui)) {
    let key = ui.make_persistent_id(("settings-folded-card", id));
    let mut open = ui.data(|d| d.get_temp::<bool>(key).unwrap_or(false));
    egui::Frame::new().fill(CARD_FILL).stroke(Stroke::new(1.0, CARD_BORDER)).corner_radius(12)
        .inner_margin(egui::Margin { left: 24, right: 24, top: 21, bottom: 9 }).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let response = row(ui, 20.0, |ui| {
                ui.set_min_height(20.0);
                ui.spacing_mut().item_spacing.x = 6.0;
                if let Some(glyph) = glyph {
                    let (rect, _) = ui.allocate_exact_size(vec2(14.0, 20.0), egui::Sense::hover());
                    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, glyph.to_string(), lucide(13.0), MUTED);
                }
                ui.label(RichText::new(title).font(bold(14.0)).color(TEXT));
                let (rect, _) = ui.allocate_exact_size(vec2(12.0, 20.0), egui::Sense::hover());
                ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, if open { LUCIDE_CHEVRON_DOWN } else { LUCIDE_CHEVRON_RIGHT }.to_string(), lucide(12.0), MUTED);
                if !right_note.is_empty() {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { ui.label(RichText::new(right_note).size(13.0).color(MUTED)); });
                }
            }).response;
            if ui.interact(response.rect, key.with("row"), egui::Sense::click()).clicked() {
                open = !open;
                ui.data_mut(|d| d.insert_temp(key, open));
            }
            if open {
                ui.add_space(12.0);
                content(ui);
            }
        });
    ui.add_space(BLOCK_GAP);
}

/// A centred empty state inside a card: a Lucide glyph, a bold title, a note and an optional
/// outlined button (Algolia, Links, Library Values).
pub fn empty_card(ui: &mut Ui, glyph: char, title: &str, text: &str, button: Option<(Option<char>, &str)>) -> bool {
    let mut clicked = false;
    egui::Frame::new().fill(CARD_FILL).stroke(Stroke::new(1.0, CARD_BORDER)).corner_radius(12)
        .inner_margin(egui::Margin { left: 24, right: 24, top: 52, bottom: 44 }).show(ui, |ui| {
            ui.set_width(ui.available_width());
            empty_state(ui, glyph, title, text, button, &mut clicked);
        });
    ui.add_space(BLOCK_GAP);
    clicked
}

/// The empty state itself, for use inside an existing card.
pub fn empty_state(ui: &mut Ui, glyph: char, title: &str, text: &str, button: Option<(Option<char>, &str)>, clicked: &mut bool) {
    ui.vertical_centered(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let (rect, _) = ui.allocate_exact_size(vec2(30.0, 30.0), egui::Sense::hover());
        ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, glyph.to_string(), lucide(30.0), MUTED);
        ui.add_space(12.0);
        ui.label(RichText::new(title).font(bold(15.0)).color(TEXT));
        ui.add_space(10.0);
        ui.label(RichText::new(text).size(13.5).color(MUTED));
        if let Some((glyph, label)) = button {
            ui.add_space(18.0);
            if outlined(ui, glyph, label, 30.0).clicked() { *clicked = true; }
        }
    });
}

/// A row of a list with a Lucide glyph, bold title and "›", separated by rules (Firebase's
/// Advanced Settings, Remote Config, Crashlytics, App Check, Performance Monitoring).
pub fn link_row(ui: &mut Ui, glyph: char, title: &str, open: bool) -> egui::Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, 36.0), egui::Sense::click());
    let painter = ui.painter();
    painter.line_segment([rect.left_top() - vec2(0.0, 4.0), rect.right_top() - vec2(0.0, 4.0)], Stroke::new(1.0, CARD_BORDER));
    painter.text(rect.left_center() + vec2(8.0, 0.0), egui::Align2::CENTER_CENTER, glyph.to_string(), lucide(14.0), MUTED);
    let galley = painter.layout_no_wrap(title.to_string(), bold(15.0), TEXT);
    let x = rect.left() + 24.0;
    let w = galley.size().x;
    painter.galley(egui::pos2(x, rect.center().y - galley.size().y / 2.0), galley, TEXT);
    painter.text(egui::pos2(x + w + 10.0, rect.center().y), egui::Align2::CENTER_CENTER,
        if open { LUCIDE_CHEVRON_DOWN } else { LUCIDE_CHEVRON_RIGHT }.to_string(), lucide(12.0), MUTED);
    response
}

/// An info or warning banner (Dev Environments' plan line, Mobile Deployment's package note).
pub fn banner(ui: &mut Ui, glyph: char, color: Color32, text: &str, add: impl FnOnce(&mut Ui)) {
    egui::Frame::new().fill(color.gamma_multiply(0.08)).stroke(Stroke::new(1.0, color.gamma_multiply(0.35))).corner_radius(8)
        .inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.label(RichText::new(glyph.to_string()).font(lucide(13.0)).color(color));
                ui.label(RichText::new(text).size(13.0).color(TEXT));
                add(ui);
            });
        });
}

/// Underlined tabs ("FlutterFlow Libraries", "Project-level access", "Supabase OAuth").
pub fn tabs(ui: &mut Ui, selected: &mut usize, names: &[&str]) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 20.0;
        for (index, name) in names.iter().enumerate() {
            let on = *selected == index;
            let galley = ui.painter().layout_no_wrap(name.to_string(), if on { bold(13.0) } else { FontId::proportional(13.0) }, TEXT);
            let (rect, response) = ui.allocate_exact_size(vec2(galley.size().x, 39.0), egui::Sense::click());
            ui.painter().galley(egui::pos2(rect.left(), rect.top() + 15.0 - galley.size().y / 2.0), galley, if on { TEXT } else { MUTED });
            if on {
                ui.painter().line_segment([egui::pos2(rect.left(), rect.top() + 38.0), egui::pos2(rect.right(), rect.top() + 38.0)], Stroke::new(2.0, ACCENT));
            }
            if response.clicked() { *selected = index; }
        }
    });
}

/// Columns of a fixed width, `count` per row (Platforms, Google Maps keys, Web Deployment).
pub fn columns(ui: &mut Ui, count: usize, add: impl FnOnce(&mut [Ui])) {
    let gap = 16.0;
    let width = ((ui.available_width() - gap * (count as f32 - 1.0)) / count as f32).max(80.0);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        let top = ui.cursor().min;
        let mut uis: Vec<Ui> = (0..count).map(|i| ui.new_child(egui::UiBuilder::new()
            .max_rect(egui::Rect::from_min_size(top + vec2(i as f32 * (width + gap), 0.0), vec2(width, f32::INFINITY)))
            .layout(egui::Layout::top_down(egui::Align::Min)))).collect();
        add(&mut uis);
        let bottom = uis.iter().map(|u| u.min_rect().bottom()).fold(top.y, f32::max);
        ui.allocate_space(vec2(ui.available_width(), bottom - top.y));
    });
}

/// The info glyph after a label.
pub fn info(ui: &mut Ui, tip: &str) {
    ui.label(RichText::new('\u{e0f9}'.to_string()).font(lucide(12.0)).color(MUTED)).on_hover_text(tip);
}

/// A 32×32 outlined square holding one glyph ("Or use our setup wizard").
pub fn icon_button(ui: &mut Ui, glyph: char, tip: &str) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(32.0, 32.0), egui::Sense::click());
    ui.painter().rect(rect, 8, if response.hovered() { PANEL2 } else { Color32::TRANSPARENT }, Stroke::new(1.0, FIELD_BORDER), egui::StrokeKind::Inside);
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, glyph.to_string(), lucide(14.0), TEXT);
    response.on_hover_text(tip)
}

/// A rule across the content (the end of Firebase's list).
pub fn rule(ui: &mut Ui) {
    let r = ui.available_rect_before_wrap();
    ui.painter().line_segment([r.left_top(), egui::pos2(r.right(), r.top())], Stroke::new(1.0, CARD_BORDER));
    ui.add_space(1.0);
}

/// The accent "♛ Add-on" pill beside a paid add-on's switch (Dynamic Links Setup).
pub fn addon_badge(ui: &mut Ui) -> egui::Response {
    let galley = ui.painter().layout_no_wrap("Add-on".into(), bold(12.0), ACCENT_HI);
    let (rect, response) = ui.allocate_exact_size(vec2(galley.size().x + 36.0, 22.0), egui::Sense::hover());
    ui.painter().rect(rect, 11, ACCENT.gamma_multiply(0.12), Stroke::new(1.0, ACCENT.gamma_multiply(0.6)), egui::StrokeKind::Inside);
    ui.painter().text(rect.left_center() + vec2(14.0, 0.0), egui::Align2::CENTER_CENTER, '\u{e1d6}'.to_string(), lucide(12.0), ACCENT_HI);
    ui.painter().galley(rect.left_center() + vec2(24.0, -galley.size().y / 2.0), galley, ACCENT_HI);
    response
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

/// A full-width filled button ("+ Add Field", "Add Query" in the right panel).
pub fn primary_wide(ui: &mut Ui, glyph: Option<char>, label: &str) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(label.to_string(), bold(13.0), Color32::WHITE);
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), egui::Sense::click());
    ui.painter().rect_filled(rect, 8, if response.hovered() { ACCENT_HI } else { ACCENT });
    let icon = if glyph.is_some() { 20.0 } else { 0.0 };
    let left = rect.center().x - (galley.size().x + icon) / 2.0;
    if let Some(glyph) = glyph {
        ui.painter().text(egui::pos2(left + 6.0, rect.center().y), egui::Align2::CENTER_CENTER, glyph.to_string(), lucide(13.0), Color32::WHITE);
    }
    ui.painter().galley(egui::pos2(left + icon, rect.center().y - galley.size().y / 2.0), galley, Color32::WHITE);
    response
}
