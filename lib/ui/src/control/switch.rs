use super::{glyph, icon, lucide, regular, row, text, text_at, tip, width, BODY};
use egui::{pos2, vec2, Align2, Color32, FontId, Id, Rect, Response, Sense, Stroke, StrokeKind, Ui};
use fullapp_theme::{color, Paint, Role};

pub fn toggle(ui: &mut Ui, on: &mut bool, label: &str) -> Response {
    let (rect, mut response) = ui.allocate_exact_size(vec2(30.0, 17.0), Sense::click());
    if response.clicked() { *on = !*on; response.mark_changed(); }
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, ui.is_enabled(), *on, label));
    let fill = if !ui.is_enabled() { Paint::Faded(Role::PanelSwitchOff, 0.6) } else if *on { Paint::Role(Role::Accent) } else { Paint::Role(Role::PanelSwitchOff) }.on(ui);
    ui.painter().rect_filled(rect, 8.5, fill);
    let x = if *on { rect.right() - 8.5 } else { rect.left() + 8.5 };
    ui.painter().circle_filled(pos2(x, rect.center().y), 6.5, color(ui, if ui.is_enabled() { Role::Knob } else { Role::SwitchKnobDisabled }));
    response
}

fn track(ui: &Ui, rect: Rect, on: bool, enabled: bool, half: f32) {
    let alpha = if enabled { 1.0 } else { 0.38 };
    let p = ui.painter();
    p.rect_filled(rect, half, color(ui, if on { Role::FormAccent } else { Role::FormSwitchOff }).gamma_multiply(alpha));
    let x = if on { rect.right() - half } else { rect.left() + half };
    p.circle_filled(pos2(x, rect.center().y), half - 1.5, color(ui, Role::Knob).gamma_multiply(alpha));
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
    let muted = color(ui, Role::FormTextMuted);
    let toggled = switch_row_gap(ui, x, cy, on, label, BODY, muted, 42.0);
    (toggled, Rect::from_min_size(pos2(x + 42.0, cy - 8.0), vec2(width(ui, label, regular(BODY)), 16.0)))
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SwitchState { Enabled, Locked, Disabled }

#[allow(clippy::too_many_arguments)]
pub fn switch_label_with(ui: &mut Ui, x: f32, cy: f32, id: Id, label_text: &str, value: bool, gap: f32, state: SwitchState) -> (Rect, Option<bool>) {
    let track = Rect::from_min_size(pos2(x, cy - 8.5), vec2(30.0, 17.0));
    if state == SwitchState::Disabled {
        let p = ui.painter();
        p.rect_filled(track, 8.5, color(ui, if value { Role::SwitchOnLocked } else { Role::FormSwitchOff }));
        let kx = if value { track.right() - 8.5 } else { track.left() + 8.5 };
        p.circle_filled(pos2(kx, cy), 7.0, color(ui, Role::SwitchKnobLocked));
    } else {
        switch(ui, track, value);
    }
    let l = text(ui, pos2(x + gap, cy), Align2::LEFT_CENTER, label_text, regular(BODY), color(ui, Role::FormTextMuted));
    let enabled = state == SwitchState::Enabled;
    let hit = track.union(l).expand2(vec2(2.0, 4.0));
    let resp = ui.interact(hit, id, if enabled { Sense::click() } else { Sense::hover() });
    if enabled && resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    (l, (enabled && resp.clicked()).then_some(!value))
}

pub fn switch_label(ui: &mut Ui, x: f32, cy: f32, id: Id, label_text: &str, value: bool, gap: f32) -> (Rect, Option<bool>) {
    switch_label_with(ui, x, cy, id, label_text, value, gap, SwitchState::Enabled)
}

pub fn switch_label_right(ui: &mut Ui, x: f32, right: f32, cy: f32, id: Id, label_text: &str, value: bool) -> (Rect, Option<bool>) {
    let track = Rect::from_min_size(pos2(right - 30.0, cy - 8.5), vec2(30.0, 17.0));
    switch(ui, track, value);
    let l = text(ui, pos2(x, cy), Align2::LEFT_CENTER, label_text, regular(BODY), color(ui, Role::FormTextMuted));
    let resp = ui.interact(track.union(l).expand2(vec2(2.0, 4.0)), id, Sense::click());
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    (l, resp.clicked().then_some(!value))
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
pub fn checkbox(ui: &mut Ui, x: f32, cy: f32, id: Id, label_text: &str, font: FontId, ink: Color32, value: bool) -> (Rect, Option<bool>) {
    let b = Rect::from_center_size(pos2(x + 6.5, cy), vec2(13.0, 13.0));
    let p = ui.painter();
    if value {
        p.rect_filled(b, 3, color(ui, Role::FormAccent));
        p.text(b.center(), Align2::CENTER_CENTER, icon::CHECK.to_string(), lucide(10.0), color(ui, Role::AccentText));
    } else {
        p.rect_stroke(b, 3, Stroke::new(1.0, color(ui, Role::FormTextMuted)), StrokeKind::Inside);
    }
    let l = text(ui, pos2(b.right() + 6.5, cy), Align2::LEFT_CENTER, label_text, font, ink);
    let hit = b.union(l).expand(2.0);
    let resp = ui.interact(hit, id, Sense::click());
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    (l, resp.clicked().then_some(!value))
}

pub fn paint_checkbox(ui: &Ui, rect: Rect, on: bool) {
    if on {
        ui.painter().rect_filled(rect, 3, color(ui, Role::FormAccent));
        glyph(ui, rect.center(), icon::CHECK, 11.0, color(ui, Role::AccentText));
    } else {
        ui.painter().rect(rect, 3, Color32::TRANSPARENT, Stroke::new(1.0, color(ui, Role::CheckboxEdge)), StrokeKind::Inside);
    }
}
