use super::{flutter_wrapped, icon, lucide, regular, text, BODY};
use egui::{pos2, vec2, Align2, Id, Key, Rect, Sense, Stroke, StrokeKind, Ui};
use fullapp_theme::{color, Paint, Role};

pub const FIELD: f32 = 32.0;

#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub enum Border { #[default] Normal, Error }

impl From<bool> for Border {
    fn from(error: bool) -> Self { if error { Border::Error } else { Border::Normal } }
}

pub fn field_frame(ui: &Ui, rect: Rect, focused: bool, border: impl Into<Border>) {
    let p = ui.painter();
    p.rect_filled(rect, 6, color(ui, Role::FormSurface));
    match (border.into(), focused) {
        (Border::Error, _) => { p.rect_stroke(rect, 6, Stroke::new(1.0, color(ui, Role::Error)), StrokeKind::Inside); }
        (_, true) => {
            p.rect_stroke(rect, 6, Stroke::new(1.0, color(ui, Role::FormAccent)), StrokeKind::Inside);
            p.rect_stroke(rect.shrink(1.0), 5, Stroke::new(1.0, Paint::Faded(Role::FormAccent, 0.45).on(ui)), StrokeKind::Inside);
        }
        _ => { p.rect_stroke(rect, 6, Stroke::new(1.0, color(ui, Role::FormFieldEdge)), StrokeKind::Inside); }
    }
}

pub fn frame(ui: &Ui, rect: Rect, focused: bool, hover: bool) {
    let fill = color(ui, if hover && !focused { Role::FormHover } else { Role::FormSurface });
    ui.painter().rect(rect, 6.0, fill, Stroke::new(1.0, color(ui, if focused { Role::FormAccent } else { Role::FormFieldEdge })), StrokeKind::Inside);
}

pub fn line_edit(ui: &mut Ui, rect: Rect, id: Id, value: &mut String, hint: Option<&str>, margin: (i8, i8), password: bool) -> egui::Response {
    let (ink, muted) = (color(ui, Role::FormText), color(ui, Role::FormTextMuted));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let mut te = egui::TextEdit::singleline(value).id(id).frame(false).margin(egui::Margin { left: margin.0, right: margin.1, top: 0, bottom: 0 })
        .vertical_align(egui::Align::Center).font(regular(BODY)).text_color(ink).password(password);
    if let Some(h) = hint { te = te.hint_text(egui::RichText::new(h).color(muted).font(regular(BODY))); }
    child.add_sized(rect.size(), te)
}

pub struct Edit { pub text: String, pub changed: bool, pub left: bool, pub enter: bool, pub focused: bool }

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct EditStyle { pub inset: f32, pub multiline: bool, pub keep_draft: bool }

impl EditStyle {
    pub const APP_DETAILS: Self = Self { inset: 10.0, multiline: false, keep_draft: false };
    pub const PROJECT_SETUP: Self = Self { inset: 10.0, multiline: false, keep_draft: true };
}

pub fn draft(ui: &Ui, id: Id, saved: &str) -> String {
    ui.ctx().data(|d| d.get_temp::<String>(id.with("draft"))).unwrap_or_else(|| saved.to_string())
}

#[allow(clippy::too_many_arguments)]
pub fn edit_with(ui: &mut Ui, rect: Rect, id: Id, saved: &str, hint: &str, allow: fn(char) -> bool, border: Border, style: EditStyle) -> Edit {
    let draft_id = id.with("draft");
    let mut text = ui.ctx().data(|d| d.get_temp::<String>(draft_id)).unwrap_or_else(|| saved.to_string());
    let focused_before = ui.memory(|m| m.has_focus(id));
    field_frame(ui, rect, focused_before, border);
    let inset = style.inset as i8;
    let te = if style.multiline {
        egui::TextEdit::multiline(&mut text).desired_rows(1).margin(egui::Margin { left: inset, right: 10, top: 8, bottom: 8 })
    } else {
        egui::TextEdit::singleline(&mut text).margin(egui::Margin { left: inset, right: 10, top: 0, bottom: 0 }).vertical_align(egui::Align::Center).return_key(None)
    };
    let te = te.id(id).frame(false).font(regular(BODY)).text_color(color(ui, Role::FormText)).hint_text(egui::RichText::new(hint).color(color(ui, Role::FormTextMuted)).font(regular(BODY)));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let resp = child.add_sized(rect.size(), te);
    let mut changed = false;
    if resp.changed() {
        let filtered: String = text.chars().filter(|c| allow(*c) || (style.multiline && *c == '\n')).collect();
        text = filtered;
        changed = true;
    }
    let focused = resp.has_focus();
    let enter = focused && ui.input(|i| i.key_pressed(Key::Enter));
    let left = if style.keep_draft {
        resp.lost_focus()
    } else {
        let had_draft = ui.ctx().data(|d| d.get_temp::<String>(draft_id).is_some());
        resp.lost_focus() || (!focused && had_draft)
    };
    if style.keep_draft {
        if left {
            ui.ctx().data_mut(|d| d.remove::<String>(draft_id));
        } else if focused || text != saved {
            ui.ctx().data_mut(|d| d.insert_temp(draft_id, text.clone()));
        }
    } else if focused {
        ui.ctx().data_mut(|d| d.insert_temp(draft_id, text.clone()));
    } else {
        ui.ctx().data_mut(|d| d.remove::<String>(draft_id));
    }
    Edit { text, changed, left, enter, focused }
}

pub fn edit(ui: &mut Ui, rect: Rect, id: Id, saved: &str, hint: &str, allow: fn(char) -> bool, border: Border) -> Edit {
    edit_with(ui, rect, id, saved, hint, allow, border, EditStyle::APP_DETAILS)
}

#[allow(clippy::too_many_arguments)]
pub fn edit_inset(ui: &mut Ui, rect: Rect, id: Id, saved: &str, hint: &str, allow: fn(char) -> bool, border: Border, left: f32) -> Edit {
    edit_with(ui, rect, id, saved, hint, allow, border, EditStyle { inset: left, ..EditStyle::APP_DETAILS })
}

pub fn edit_draft(ui: &mut Ui, rect: Rect, id: Id, saved: &str, hint: &str, allow: fn(char) -> bool, border: Border) -> Edit {
    edit_with(ui, rect, id, saved, hint, allow, border, EditStyle::PROJECT_SETUP)
}

#[allow(clippy::too_many_arguments)]
pub fn edit_draft_with(ui: &mut Ui, rect: Rect, id: Id, saved: &str, hint: &str, allow: fn(char) -> bool, border: Border, multiline: bool) -> Edit {
    edit_with(ui, rect, id, saved, hint, allow, border, EditStyle { multiline, ..EditStyle::PROJECT_SETUP })
}

pub fn edit_height(ui: &Ui, s: &str, width: f32) -> f32 {
    let ink = color(ui, Role::FormText);
    let h = ui.fonts_mut(|f| f.layout(s.to_string(), regular(BODY), ink, width - 20.0)).size().y;
    (h + 16.0).max(FIELD)
}

pub fn flutter_edit_height(ui: &Ui, s: &str, width: f32) -> f32 {
    (flutter_wrapped(ui, s, regular(BODY), color(ui, Role::FormText), width - 20.0).size().y + 16.0).max(FIELD)
}

#[derive(Clone, Copy, Default, PartialEq)]
pub struct FieldOptions { pub clear: bool, pub secret: bool, pub filled: bool, pub clear_always: bool, pub multiline: bool, pub secret_eye_always: bool }

pub struct FieldEdit { pub text: String, pub changed: bool, pub focused: bool, pub left: bool }

#[allow(clippy::too_many_arguments)]
pub fn field_with(ui: &mut Ui, rect: Rect, id: Id, saved: &str, hint: &str, allow: fn(char) -> bool, border: Border, opts: FieldOptions) -> FieldEdit {
    let draft_id = id.with("draft");
    let mut value = ui.ctx().data(|d| d.get_temp::<String>(draft_id)).unwrap_or_else(|| saved.to_string());
    let focused_before = ui.memory(|m| m.has_focus(id));
    field_frame(ui, rect, focused_before, border);
    if opts.filled { ui.painter().rect_filled(rect.shrink(1.0), 5, color(ui, Role::FieldFillDeep)); }
    let (ink, muted, hover) = (color(ui, Role::FormText), color(ui, Role::FormTextMuted), color(ui, Role::FormHover));
    let shown_id = id.with("shown");
    let mut shown = ui.ctx().data(|d| d.get_temp::<bool>(shown_id).unwrap_or(false));
    let mut right = rect.right();
    let mut cleared = false;
    if opts.secret && (opts.secret_eye_always || shown || !value.is_empty()) {
        let at = pos2(rect.right() - 17.5, rect.center().y);
        let r = Rect::from_center_size(at, vec2(20.0, 20.0));
        let resp = ui.interact(r, id.with("eye"), Sense::click());
        if resp.hovered() {
            ui.painter().rect_filled(r, 4, hover);
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let g = if shown { icon::EYE_OFF } else { icon::EYE };
        text(ui, at, Align2::CENTER_CENTER, &g.to_string(), lucide(12.5), if resp.hovered() { ink } else { muted });
        if resp.clicked() { shown = !shown; ui.ctx().data_mut(|d| d.insert_temp(shown_id, shown)); }
        right = rect.right() - 30.0;
    } else if opts.secret {
        right = rect.right() - 30.0;
    } else if opts.clear && (opts.clear_always || !value.is_empty()) {
        let at = pos2(rect.right() - 17.5, rect.center().y);
        let r = Rect::from_center_size(at, vec2(20.0, 20.0));
        let resp = ui.interact(r, id.with("clear"), Sense::click());
        if resp.hovered() {
            ui.painter().rect_filled(r, 4, hover);
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        text(ui, at, Align2::CENTER_CENTER, &icon::X.to_string(), lucide(12.5), if resp.hovered() { ink } else { muted });
        if resp.clicked() { value.clear(); cleared = true; }
        right = rect.right() - 30.0;
    }
    let edit_rect = Rect::from_min_max(rect.min, pos2(right, rect.bottom()));
    let mut flutter_layouter = |ui: &Ui, buf: &dyn egui::TextBuffer, wrap: f32| flutter_wrapped(ui, buf.as_str(), regular(BODY), ink, wrap);
    let te = if opts.multiline {
        egui::TextEdit::multiline(&mut value).desired_rows(1).desired_width(edit_rect.width() - 14.0)
            .margin(egui::Margin { left: 10, right: 4, top: 8, bottom: 8 })
            .layouter(&mut flutter_layouter)
    } else {
        egui::TextEdit::singleline(&mut value).margin(egui::Margin { left: if opts.filled { 13 } else { 10 }, right: 4, top: 0, bottom: 0 }).vertical_align(egui::Align::Center)
    };
    let te = te.id(id).frame(false).font(regular(BODY)).text_color(ink)
        .password(opts.secret && !shown)
        .hint_text(egui::RichText::new(hint).color(muted).font(regular(BODY)))
        .return_key(None);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(edit_rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let resp = child.add_sized(edit_rect.size(), te);
    let mut changed = cleared;
    if resp.changed() {
        value = value.chars().filter(|c| allow(*c) && *c != '\n').collect();
        changed = true;
    }
    let focused = resp.has_focus();
    let enter = focused && ui.input(|i| i.key_pressed(Key::Enter));
    let was_id = id.with("was-focused");
    let was = ui.ctx().data(|d| d.get_temp::<bool>(was_id).unwrap_or(false));
    let left = resp.lost_focus() || (was && !focused) || enter;
    if left {
        ui.ctx().data_mut(|d| d.remove::<String>(draft_id));
        if enter { ui.memory_mut(|m| m.surrender_focus(id)); }
    } else if focused {
        ui.ctx().data_mut(|d| d.insert_temp(draft_id, value.clone()));
    }
    ui.ctx().data_mut(|d| d.insert_temp(was_id, focused && !enter));
    FieldEdit { text: value, changed, focused, left }
}

#[derive(Clone, Copy)]
pub struct Digits { pub decimal: bool, pub max_digits: usize }

pub fn filter_number(s: &str, rule: Digits) -> String {
    let mut out = String::new();
    let mut point = false;
    for c in s.chars() {
        if c.is_ascii_digit() {
            if out.chars().filter(|c| c.is_ascii_digit()).count() < rule.max_digits { out.push(c); }
        } else if c == '.' && rule.decimal && !point { point = true; out.push(c); }
    }
    out
}

pub fn settle_number(s: &str, rule: Digits) -> String {
    let s = s.trim().trim_end_matches('.');
    if s.is_empty() || s == "inf" { return s.to_string(); }
    if rule.decimal {
        match s.parse::<f64>() { Ok(v) if v.is_finite() => { let t = format!("{v}"); if t.contains('.') || t.contains('e') { t } else { format!("{t}.0") } } _ => String::new() }
    } else {
        match s.parse::<i64>() { Ok(v) if v <= i32::MAX as i64 => v.to_string(), _ => String::new() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_filtered_and_settled_like_the_original() {
        let dec = Digits { decimal: true, max_digits: 18 };
        let int = Digits { decimal: false, max_digits: 18 };
        assert_eq!(filter_number("abc-1.5x", dec), "1.5");
        assert_eq!(filter_number("ab-12.5x", int), "125");
        assert_eq!(filter_number("1234567890123456789012", int), "123456789012345678");
        assert_eq!(settle_number("200", dec), "200.0");
        assert_eq!(settle_number("56.5", dec), "56.5");
        assert_eq!(settle_number("1500", int), "1500");
        assert_eq!(settle_number("123456789012345678", int), "");
        assert_eq!(settle_number("", int), "");
    }
}
