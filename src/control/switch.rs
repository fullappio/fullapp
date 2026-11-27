use super::{glyph, icon, lucide, regular, row, text, text_at, tip, width, ACCENT, BODY, EDITOR_SWITCH_OFF, MUTED, SWITCH_OFF};
use egui::{pos2, vec2, Align2, Color32, FontId, Id, Rect, Response, Sense, Stroke, StrokeKind, Ui};

pub fn toggle(ui: &mut Ui, on: &mut bool, label: &str) -> Response {
    let (rect, mut response) = ui.allocate_exact_size(vec2(30.0, 17.0), Sense::click());
    if response.clicked() { *on = !*on; response.mark_changed(); }
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, ui.is_enabled(), *on, label));
    let fill = if !ui.is_enabled() { EDITOR_SWITCH_OFF.gamma_multiply(0.6) } else if *on { fullapp_kit::chrome::ACCENT } else { EDITOR_SWITCH_OFF };
    ui.painter().rect_filled(rect, 8.5, fill);
    let x = if *on { rect.right() - 8.5 } else { rect.left() + 8.5 };
    ui.painter().circle_filled(pos2(x, rect.center().y), 6.5, if ui.is_enabled() { Color32::WHITE } else { Color32::from_gray(170) });
    response
}

fn track(ui: &Ui, rect: Rect, on: bool, enabled: bool, half: f32) {
    let alpha = if enabled { 1.0 } else { 0.38 };
    let p = ui.painter();
    p.rect_filled(rect, half, (if on { ACCENT } else { SWITCH_OFF }).gamma_multiply(alpha));
    let x = if on { rect.right() - half } else { rect.left() + half };
    p.circle_filled(pos2(x, rect.center().y), half - 1.5, Color32::WHITE.gamma_multiply(alpha));
}

pub fn switch(ui: &Ui, rect: Rect, on: bool) { track(ui, rect, on, true, 8.5) }

pub fn switch_state(ui: &Ui, rect: Rect, on: bool, enabled: bool) { track(ui, rect, on, enabled, 8.5) }

pub fn switch_fit(ui: &Ui, rect: Rect, on: bool) { track(ui, rect, on, true, rect.height() / 2.0) }

pub fn switch_button(ui: &mut Ui, rect: Rect, on: bool, id: impl std::hash::Hash) -> Response {
    let response = ui.interact(rect, ui.id().with(("switch", id)), Sense::click());
    switch_fit(ui, rect, on);
    response
}

#[allow(clippy::too_many_arguments)]
pub fn switch_row_gap(ui: &mut Ui, x: f32, y: f32, on: &mut bool, label: &str, size: f32, color: Color32, gap: f32) -> bool {
    let sw = Rect::from_min_size(pos2(x, y - 9.0), vec2(30.0, 18.0));
    let label_rect = text_at(ui, x + gap, y, label, regular(size), color);
    let row = sw.union(label_rect);
    let response = ui.interact(row, ui.id().with(("switch-row", label)), Sense::click());
    switch_fit(ui, sw, *on);
    if response.clicked() { *on = !*on; return true; }
    false
}

pub fn switch_at(ui: &mut Ui, x: f32, cy: f32, id: Id, value: bool) -> Option<bool> {
    let track = Rect::from_min_size(pos2(x, cy - 8.5), vec2(30.0, 17.0));
    switch(ui, track, value);
    let resp = ui.interact(track.expand(3.0), id, Sense::click());
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp.clicked().then_some(!value)
}

pub fn switch_toggle(ui: &mut Ui, x: f32, cy: f32, on: &mut bool, label: &str) -> (bool, Rect) {
    let toggled = switch_row_gap(ui, x, cy, on, label, BODY, MUTED, 42.0);
    (toggled, Rect::from_min_size(pos2(x + 42.0, cy - 8.0), vec2(width(ui, label, regular(BODY)), 16.0)))
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SwitchState { Enabled, Locked, Disabled }

#[allow(clippy::too_many_arguments)]
pub fn switch_label_with(ui: &mut Ui, x: f32, cy: f32, id: Id, label_text: &str, value: bool, gap: f32, state: SwitchState) -> (Rect, Option<bool>) {
    let track = Rect::from_min_size(pos2(x, cy - 8.5), vec2(30.0, 17.0));
    if state == SwitchState::Disabled {
        let p = ui.painter();
        p.rect_filled(track, 8.5, if value { Color32::from_rgb(0x2A, 0x26, 0x77) } else { SWITCH_OFF });
        let kx = if value { track.right() - 8.5 } else { track.left() + 8.5 };
        p.circle_filled(pos2(kx, cy), 7.0, Color32::from_rgb(0x80, 0x81, 0x83));
    } else {
        switch(ui, track, value);
    }
    let l = text(ui, pos2(x + gap, cy), Align2::LEFT_CENTER, label_text, regular(BODY), MUTED);
    let enabled = state == SwitchState::Enabled;
    let hit = track.union(l).expand2(vec2(2.0, 4.0));
    let resp = ui.interact(hit, id, if enabled { Sense::click() } else { Sense::hover() });
    if enabled && resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    (l, (enabled && resp.clicked()).then_some(!value))
}

pub fn switch_label(ui: &mut Ui, x: f32, cy: f32, id: Id, label_text: &str, value: bool, gap: f32) -> (Rect, Option<bool>) {
    switch_label_with(ui, x, cy, id, label_text, value, gap, SwitchState::Enabled)
}

pub fn switch_row(ui: &mut Ui, x: f32, id: Id, label_text: &str, value: bool, tooltip: Option<&str>) -> Option<bool> {
    switch_row_at(ui, x, id, label_text, value, tooltip, 38.0)
}

pub fn switch_row_at(ui: &mut Ui, x: f32, id: Id, label_text: &str, value: bool, tooltip: Option<&str>, gap: f32) -> Option<bool> {
    let r = row(ui, 30.0);
    let (l, clicked) = switch_label(ui, x, r.center().y, id, label_text, value, gap);
    if let Some(t) = tooltip { tip(ui, id, l, t); }
    clicked
}

#[allow(clippy::too_many_arguments)]
pub fn checkbox(ui: &mut Ui, x: f32, cy: f32, id: Id, label_text: &str, font: FontId, color: Color32, value: bool) -> (Rect, Option<bool>) {
    let b = Rect::from_center_size(pos2(x + 6.5, cy), vec2(13.0, 13.0));
    let p = ui.painter();
    if value {
        p.rect_filled(b, 3, ACCENT);
        p.text(b.center(), Align2::CENTER_CENTER, icon::CHECK.to_string(), lucide(10.0), Color32::WHITE);
    } else {
        p.rect_stroke(b, 3, Stroke::new(1.0, MUTED), StrokeKind::Inside);
    }
    let l = text(ui, pos2(b.right() + 6.5, cy), Align2::LEFT_CENTER, label_text, font, color);
    let hit = b.union(l).expand(2.0);
    let resp = ui.interact(hit, id, Sense::click());
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    (l, resp.clicked().then_some(!value))
}

pub fn paint_checkbox(ui: &Ui, rect: Rect, on: bool) {
    if on {
        ui.painter().rect_filled(rect, 3, ACCENT);
        glyph(ui, rect.center(), icon::CHECK, 11.0, Color32::WHITE);
    } else {
        ui.painter().rect(rect, 3, Color32::TRANSPARENT, Stroke::new(1.0, Color32::from_rgb(0x4A, 0x50, 0x58)), StrokeKind::Inside);
    }
}
