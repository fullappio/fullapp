//! The rows of the form widgets' panels as FlutterFlow Studio 7.2.44 draws them (evidence/parite/widgets, captures
//! 69-textfield and the form widgets after it): each row is placed by the ink top of its label (`ink`, the top of
//! the capitals), measured at the pixel on the captures, in a 1600-wide window (content from x = 1301 to 1577).
//!
//! - a label at `ink`, its ⚙ « Set from Variable » just after it (`gear`);
//! - its field 19 under the label's ink, 32 high (`FIELD`); two halves of 132, 12 apart (`HALF`, `RIGHT`);
//! - a switch row: the label at `ink`, the 30 × 18 switch at the content's end, centred 5 under the ink;
//! - the text style group of a text (Theme Text Style … Text Overflow Replacement) over any props (`style_group`):
//!   the widget's own, or a copy made from a custom style kept in the spec (`spec_style`, `store_spec_style`);
//! - a dropdown with its list (`select`), a colour chip (`color`), a number or text field, a sub-section head.
//!
//! Section bodies drawn with this kit set the item spacing to 0 and allocate their whole height (`body`), the rule
//! 9 under their last field (crate::right::section then puts the next title 22 under the rule).

use crate::bindings::{Bindings, Choice};
use crate::model::{ColorRef, Kind, TextOverflowMode, Theme, VarType, WidgetProps};
use crate::text_panel as tp;
use egui::{pos2, vec2, Align2, Color32, FontId, Id, Rect, Sense, Stroke, StrokeKind, Ui};

pub const FIELD: f32 = 32.0;
pub const HALF: f32 = 132.0;
/// The second column's x from the first's.
pub const RIGHT: f32 = 144.0;
/// From a label's ink to its field's top.
pub const UNDER: f32 = 19.0;
/// From one row of fields' label to the next one's.
pub const PITCH: f32 = 63.0;
/// From one switch row's ink to the next one's.
pub const SWITCH_PITCH: f32 = 40.0;
/// From a section's body start to its first label's ink (the title's ink + 30).
pub const FIRST: f32 = 7.0;
/// From the last field's bottom to the end of the body (the rule).
pub const END_FIELD: f32 = 9.0;
/// From the last switch's ink to the end of the body.
pub const END_SWITCH: f32 = 30.0;
const TEXT: Color32 = crate::app_details::TEXT;
const MUTED: Color32 = crate::app_details::MUTED;
const ORANGE: Color32 = Color32::from_rgb(0xDD, 0x97, 0x6D);

/// A body of `h` from the cursor, drawn in a child: the spacing is set to 0 (the section adds nothing under it).
pub fn body(ui: &mut Ui, h: f32, add: impl FnOnce(&mut Ui, f32, f32, f32)) {
    ui.spacing_mut().item_spacing.y = 0.0;
    let w = ui.available_width();
    let top = ui.cursor().top();
    let (area, _) = ui.allocate_exact_size(vec2(w, h.max(0.0)), Sense::hover());
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area));
    add(&mut child, area.left(), w, top);
}

/// A 13 label whose capitals' ink starts at `ink`; its rect.
pub fn label(ui: &Ui, x: f32, ink: f32, s: &str) -> Rect { tp::label(ui, x, ink - 3.0, s) }

/// A bold 13 title (a sub-section's), its ink at `ink`.
pub fn title(ui: &Ui, x: f32, ink: f32, s: &str) -> Rect {
    ui.painter().text(pos2(x, ink - 2.0), Align2::LEFT_TOP, s, FontId::new(13.0, crate::render::bold_family()), TEXT)
}

/// The ⚙ after a label.
#[allow(clippy::too_many_arguments)]
pub fn gear(ui: &mut Ui, after: Rect, name: &str, id: u64, key: &'static str, ty: VarType, bindings: &mut Bindings, choices: &[Choice]) {
    tp::variable(ui, after, name, id, key, ty, bindings, choices);
}

/// The field under a label at `ink`.
pub fn field(x: f32, ink: f32, w: f32) -> Rect { Rect::from_min_size(pos2(x, ink + UNDER), vec2(w, FIELD)) }

/// A label and, when `key` is set, its ⚙; with a variable set on it, the variable's chip in `r` instead of the field
/// (true then).
#[allow(clippy::too_many_arguments)]
pub fn labelled(ui: &mut Ui, x: f32, ink: f32, name: &str, var: Option<(u64, &'static str, VarType)>, bindings: &mut Bindings, choices: &[Choice]) -> Rect {
    let l = label(ui, x, ink, name);
    if let Some((id, key, ty)) = var { gear(ui, l, name, id, key, ty, bindings, choices); }
    l
}

/// The variable's chip in `r` when `key` is bound (true then).
pub fn bound(ui: &mut Ui, r: Rect, id: u64, key: &str, bindings: &mut Bindings) -> bool { tp::bound_chip(ui, r, (id, key), bindings, key) }

/// A one-line text field.
pub fn text_field(ui: &mut Ui, r: Rect, id: Id, text: &mut String, hint: &str) -> bool { tp::line(ui, r, id, text, hint).changed() }

/// A number field (empty: None); the value typed, when it parses.
pub fn number(ui: &mut Ui, r: Rect, id: Id, value: Option<f32>) -> Option<Option<f32>> { tp::number(ui, r, id, value) }

/// A number field typed in `r` (its frame drawn over `frame`, the room after the text kept for an icon): the text
/// kept while typed, the value written when it parses (empty: None); integers without « .0 » when `integer`.
pub fn number_in(ui: &mut Ui, r: Rect, frame: Rect, id: Id, value: Option<f32>, integer: bool) -> Option<Option<f32>> {
    let shown = value.map(|v| if integer { format!("{}", v.round() as i64) } else { crate::codegen::dart_f32(v) }).unwrap_or_default();
    let key = id.with("draft");
    let mut text = ui.data(|d| d.get_temp::<String>(key)).unwrap_or_else(|| shown.clone());
    let focused = ui.memory(|m| m.has_focus(id));
    tp::frame(ui, frame, Color32::TRANSPARENT, focused);
    let inner = Rect::from_min_max(pos2(r.left() + 10.0, r.top() + 1.0), pos2(r.right() - 8.0, r.bottom() - 1.0));
    let font = FontId::proportional(13.0);
    let resp = ui.put(inner, egui::TextEdit::singleline(&mut text).id(id).frame(false).font(font).text_color(TEXT).margin(egui::Margin::ZERO).vertical_align(egui::Align::Center));
    let mut out = None;
    if resp.changed() {
        let t = text.trim();
        if t.is_empty() { out = Some(None); } else if let Ok(v) = t.parse::<f32>() { if v.is_finite() { out = Some(Some(if integer { v.round() } else { v })); } }
    }
    if resp.has_focus() { ui.data_mut(|d| d.insert_temp(key, text)); } else { ui.data_mut(|d| d.remove::<String>(key)); }
    out
}

/// An integer field (Min Lines, Max Length).
pub fn integer(ui: &mut Ui, r: Rect, id: Id, value: Option<f32>) -> Option<Option<f32>> { number_in(ui, r, r, id, value, true) }

/// « × » at the end of a field, `r` the field; clicked or not.
pub fn clear_button(ui: &mut Ui, r: Rect, id: Id) -> bool {
    let x = Rect::from_center_size(pos2(r.right() - 18.0, r.center().y), vec2(20.0, 20.0));
    let resp = ui.interact(x, id, Sense::click());
    ui.painter().text(x.center(), Align2::CENTER_CENTER, crate::setup_kit::icon::X.to_string(), crate::setup_kit::lucide(13.0), if resp.hovered() { TEXT } else { MUTED });
    resp.clicked()
}

/// An integer field with « × » at its end while it holds a value (Max Lines: 69-textfield/02); the value typed or
/// cleared.
pub fn number_clearable(ui: &mut Ui, r: Rect, id: Id, value: Option<f32>) -> Option<Option<f32>> {
    let inner = if value.is_some() { Rect::from_min_max(r.min, pos2(r.right() - 26.0, r.bottom())) } else { r };
    let mut out = number_in(ui, inner, r, id, value, true);
    if value.is_some() && clear_button(ui, r, id.with("clear")) { out = Some(None); }
    out
}

/// A text field with « × » at its end (an autocomplete option: 69-textfield/24); edited, cleared.
pub fn text_clearable(ui: &mut Ui, r: Rect, id: Id, text: &mut String) -> (bool, bool) {
    let focused = ui.memory(|m| m.has_focus(id));
    tp::frame(ui, r, Color32::TRANSPARENT, focused);
    let inner = Rect::from_min_max(pos2(r.left() + 10.0, r.top() + 1.0), pos2(r.right() - 34.0, r.bottom() - 1.0));
    let resp = ui.put(inner, egui::TextEdit::singleline(text).id(id).frame(false).font(FontId::proportional(13.0)).text_color(TEXT).margin(egui::Margin::ZERO).vertical_align(egui::Align::Center));
    (resp.changed(), clear_button(ui, r, id.with("clear")))
}

/// A switch row: the label at `ink` (its ⚙ when `var`), the switch at `x + w`; true when clicked.
#[allow(clippy::too_many_arguments)]
pub fn switch(ui: &mut Ui, x: f32, w: f32, ink: f32, salt: (u64, &str), name: &str, var: Option<(u64, &'static str, VarType)>, bindings: &mut Bindings, choices: &[Choice], on: &mut bool) -> bool {
    let l = label(ui, x, ink, name);
    if let Some((id, key, ty)) = var { gear(ui, l, name, id, key, ty, bindings, choices); }
    let s = Rect::from_min_size(pos2(x + w - 30.0, ink + 5.0 - 9.0), vec2(30.0, 18.0));
    let resp = ui.interact(s.expand(3.0), Id::new(("form-switch", salt)), Sense::click());
    tp::paint_switch(ui, s, *on, true);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, *on, name));
    if resp.clicked() { *on = !*on; return true; }
    false
}

/// A checkbox and its text (Read Only: 69-textfield/10), the text's ink at `ink`; true when clicked.
pub fn check(ui: &mut Ui, x: f32, ink: f32, salt: (u64, &str), name: &str, on: &mut bool) -> bool {
    let b = Rect::from_min_size(pos2(x, ink + 5.0 - 8.0), vec2(16.0, 16.0));
    let l = label(ui, x + 24.0, ink, name);
    let resp = ui.interact(b.union(l), Id::new(("form-check", salt)), Sense::click());
    if *on { crate::setup_kit::checkbox(ui, b, true); } else { ui.painter().rect(b, 3, Color32::TRANSPARENT, Stroke::new(1.0, Color32::from_rgb(0x5A, 0x60, 0x68)), StrokeKind::Inside); }
    if resp.clicked() { *on = !*on; return true; }
    false
}

/// A dropdown with its list: `shown` in the box, the row picked from `rows` (`current` ticked, `visible` rows).
/// The list opens under its box only with 300 of room under it, as the original's (69-textfield/29…35).
pub fn select(ui: &mut Ui, r: Rect, id: Id, shown: &str, rows: &[&str], current: Option<usize>, visible: usize) -> Option<usize> {
    tp::select(ui, r, id, tp::DARK, shown);
    let rows: Vec<String> = rows.iter().map(|s| s.to_string()).collect();
    ui.data_mut(|d| d.insert_temp(Id::new("list_room_under"), 300.0f32));
    let picked = tp::list(ui, id, r, r.width(), &rows, current, visible);
    ui.data_mut(|d| d.remove::<f32>(Id::new("list_room_under")));
    picked
}

/// A colour chip in `r` (its × sets `default`); a chip equal to `inherited` reads without ×.
pub fn color(ui: &mut Ui, r: Rect, salt: impl std::hash::Hash, c: &mut ColorRef, theme: &Theme, default: ColorRef, inherited: bool) {
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r).layout(egui::Layout::left_to_right(egui::Align::Center)));
    if inherited { child.data_mut(|d| d.insert_temp(Id::new("color_chip_inherit"), true)); }
    crate::right::color_chip(&mut child, salt, c, theme, default);
    if inherited { child.data_mut(|d| d.remove::<bool>(Id::new("color_chip_inherit"))); }
}

/// A sub-section's head (Toggle Hide Password Icon, Clear Field Icon, Autocomplete Options…): its bold title at
/// `ink`, the chevron at the end; open or not (kept under `id`), and the title's rect.
pub fn sub_head(ui: &mut Ui, x: f32, w: f32, ink: f32, id: Id, name: &str) -> (bool, Rect) {
    let open = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(true);
    let row = Rect::from_min_size(pos2(x, ink - 7.0), vec2(w, 24.0));
    let resp = ui.interact(row, id.with("head"), Sense::click());
    let t = title(ui, x, ink, name);
    let chevron = if open { crate::setup_kit::icon::CHEVRON_DOWN } else { crate::setup_kit::icon::CHEVRON_RIGHT };
    ui.painter().text(pos2(x + w - 8.0, ink + 5.0), Align2::CENTER_CENTER, chevron.to_string(), FontId::new(15.0, egui::FontFamily::Name("lucide-light".into())), if resp.hovered() { TEXT } else { MUTED });
    if resp.clicked() { ui.data_mut(|d| d.insert_temp(id, !open)); return (!open, t); }
    (open, t)
}

/// An orange link (« Add Option »), its ink at `ink`; clicked or not.
pub fn link(ui: &mut Ui, x: f32, ink: f32, id: Id, name: &str) -> bool {
    let r = ui.painter().text(pos2(x, ink - 3.0), Align2::LEFT_TOP, name, FontId::proportional(13.0), ORANGE);
    ui.interact(r.expand(3.0), id, Sense::click()).clicked()
}

/// Width (or Height) ⚙ with PX | % after it and its 132 field with ∞ (69-textfield/02): the label at `ink`. The
/// size in pixels or percent, `None` for unset, infinity for ∞; true when changed.
#[allow(clippy::too_many_arguments)]
pub fn size(ui: &mut Ui, x: f32, ink: f32, id: u64, name: &str, key: &'static str, value: &mut Option<f32>, percent: &mut bool, bindings: &mut Bindings, choices: &[Choice]) -> bool {
    let l = label(ui, x, ink, name);
    gear(ui, l, name, id, key, VarType::Double, bindings, choices);
    let mut changed = false;
    // PX | % on a 48 × 22 track 8 after the ⚙.
    let track = Rect::from_min_size(pos2(l.right() + 21.0, ink - 6.0), vec2(48.0, 22.0));
    ui.painter().rect_filled(track, 6, Color32::from_rgb(0x1B, 0x1E, 0x22));
    for (i, (text, pct)) in [("PX", false), ("%", true)].into_iter().enumerate() {
        let r = Rect::from_min_size(track.min + vec2(2.0 + i as f32 * 23.0, 2.0), vec2(22.0, 18.0));
        let on = *percent == pct;
        if on { ui.painter().rect_filled(r, 5, Color32::from_rgb(0x0F, 0x11, 0x13)); }
        ui.painter().text(r.center(), Align2::CENTER_CENTER, text, FontId::new(10.5, crate::render::bold_family()), if on { TEXT } else { MUTED });
        if ui.interact(r, Id::new(("form-size-unit", id, key, i)), Sense::click()).clicked() && *percent != pct { *percent = pct; changed = true; }
    }
    let r = field(x, ink, HALF);
    if bound(ui, r, id, key, bindings) { return changed; }
    let infinite = value.is_some_and(|v| v.is_infinite());
    let inner = Rect::from_min_max(r.min, pos2(r.right() - 24.0, r.bottom()));
    let fid = Id::new(("form-size", id, key));
    if infinite {
        tp::frame(ui, r, Color32::TRANSPARENT, false);
        ui.painter().text(pos2(r.left() + 10.0, r.center().y), Align2::LEFT_CENTER, "inf", FontId::proportional(13.0), TEXT);
    } else if let Some(v) = number_in(ui, inner, r, fid, *value, false) { *value = v; changed = true; }
    let inf = Rect::from_center_size(pos2(r.right() - 14.0, r.center().y), vec2(22.0, 22.0));
    let resp = ui.interact(inf, Id::new(("form-size-inf", id, key)), Sense::click());
    ui.painter().text(inf.center(), Align2::CENTER_CENTER, "∞", FontId::proportional(15.0), if infinite || resp.hovered() { TEXT } else { MUTED });
    crate::setup_kit::hover_tip(ui, &resp, if name == "Width" { "Set to infinity (fill the available width)" } else { "Set to infinity (fill the available height)" });
    if resp.clicked() { *value = if infinite { None } else { Some(f32::INFINITY) }; changed = true; }
    changed
}

/// Border Radius (69-textfield/08): the label at `ink`, on its row the corners' locks, copy, design token and reset;
/// under it the rail to 24 and the 96 field with its ⚙. The radius typed or slid.
#[allow(clippy::too_many_arguments)]
pub fn radius(ui: &mut Ui, x: f32, w: f32, ink: f32, id: u64, key: &'static str, value: &mut f32, bindings: &mut Bindings, choices: &[Choice]) -> bool {
    label(ui, x, ink, "Border Radius");
    let rid = Id::new(("form-radius", id, key));
    let cy = ink + 5.0;
    let mut changed = false;
    // The locks on a 80 × 24 track (all corners locked: the second lit).
    let track = Rect::from_min_size(pos2(x + w - 167.0, cy - 12.0), vec2(80.0, 24.0));
    ui.painter().rect_filled(track, 6, Color32::from_rgb(0x1B, 0x1E, 0x22));
    let lit = Rect::from_min_size(track.min + vec2(42.0, 2.0), vec2(36.0, 20.0));
    ui.painter().rect_filled(lit, 5, crate::left::CARD_FILL);
    let lucide = |s: f32| FontId::new(s, egui::FontFamily::Name("lucide-light".into()));
    ui.painter().text(pos2(track.left() + 20.0, cy), Align2::CENTER_CENTER, crate::setup_kit::icon::LOCK_OPEN.to_string(), lucide(14.0), MUTED);
    ui.painter().text(lit.center(), Align2::CENTER_CENTER, crate::setup_kit::icon::LOCK.to_string(), lucide(14.0), TEXT);
    crate::common_props::icon_button(ui, pos2(x + w - 75.0, cy), crate::setup_kit::icon::COPY, lucide(14.0), rid.with("copy"), "Copy");
    crate::common_props::icon_button(ui, pos2(x + w - 45.0, cy), '\u{e0f3}', lucide(14.0), rid.with("token"), "Set from radius design token");
    if crate::common_props::icon_button(ui, pos2(x + w - 15.0, cy), '\u{e148}', lucide(14.0), rid.with("reset"), "Reset").clicked() { *value = 0.0; changed = true; }
    let row = Rect::from_min_size(pos2(x, ink + UNDER + 2.0), vec2(w, FIELD));
    let fr = Rect::from_min_max(pos2(row.right() - 96.0, row.top()), row.max);
    if !bound(ui, fr, id, key, bindings) {
        let rail = Rect::from_min_max(pos2(row.left() + 2.0, row.center().y - 10.0), pos2(fr.left() - 11.0, row.center().y + 10.0));
        let mut share = (*value / 24.0).clamp(0.0, 1.0) as f64;
        let before = share;
        let slider = ui.new_child(egui::UiBuilder::new().max_rect(rail)).scope(|ui| { ui.spacing_mut().slider_width = rail.width(); crate::opacity::rail(ui, &mut share) }).inner;
        if slider.changed() && share != before { *value = (share as f32 * 24.0).round(); changed = true; }
        let shown = crate::shaders::dart_double(*value as f64);
        if let (_, Some(text)) = crate::common_props::value_field(ui, fr, rid.with("field"), &shown, "", false) {
            if let Ok(v) = text.trim().parse::<f32>() { if v.is_finite() { *value = v.max(0.0); changed = true; } }
        }
        let at = Rect::from_center_size(pos2(fr.right() - 16.0, fr.center().y), vec2(20.0, 20.0));
        crate::bindings::variable_button_at(ui, at, "Border Radius", id, key, VarType::Double, bindings, choices);
    }
    changed
}

/// Border Radius never set (74-switchlisttile/03): « Each corner » lit on the 80 × 24 track, token and reset (no
/// Copy), the four corners' fields (105 wide, 23 and 63 under the label's ink, each with its ⚙) around the corners'
/// mark (50 square, 113 in). The value to set: every corner (the lock clicked) or the corner typed.
pub fn radius_unset(ui: &mut Ui, x: f32, w: f32, ink: f32, id: u64, bindings: &mut Bindings, choices: &[Choice]) -> Option<serde_json::Value> {
    label(ui, x, ink, "Border Radius");
    let rid = Id::new(("form-radius-unset", id));
    let cy = ink + 5.0;
    let mut set = None;
    let lucide = |s: f32| FontId::new(s, egui::FontFamily::Name("lucide-light".into()));
    let track = Rect::from_min_size(pos2(x + w - 143.0, cy - 12.0), vec2(80.0, 24.0));
    ui.painter().rect_filled(track, 6, Color32::from_rgb(0x1B, 0x1E, 0x22));
    let lit = Rect::from_min_size(track.min + vec2(2.0, 2.0), vec2(36.0, 20.0));
    ui.painter().rect_filled(lit, 5, crate::left::CARD_FILL);
    ui.painter().text(lit.center(), Align2::CENTER_CENTER, crate::setup_kit::icon::LOCK_OPEN.to_string(), lucide(14.0), TEXT);
    let all = Rect::from_min_size(track.min + vec2(42.0, 2.0), vec2(36.0, 20.0));
    let all_resp = ui.interact(all, rid.with("all"), Sense::click()).on_hover_text("All corners");
    ui.painter().text(all.center(), Align2::CENTER_CENTER, crate::setup_kit::icon::LOCK.to_string(), lucide(14.0), if all_resp.hovered() { TEXT } else { MUTED });
    if all_resp.clicked() { set = Some(serde_json::json!(0.0)); }
    crate::common_props::icon_button(ui, pos2(x + w - 45.0, cy), '\u{e0f3}', lucide(14.0), rid.with("token"), "Set from radius design token");
    crate::common_props::icon_button(ui, pos2(x + w - 15.0, cy), '\u{e148}', lucide(14.0), rid.with("reset"), "Reset");
    let names = ["topLeft", "topRight", "bottomLeft", "bottomRight"];
    for (slot, name) in names.iter().enumerate() {
        let left = if slot % 2 == 0 { x } else { x + w - 105.0 };
        let fr = Rect::from_min_size(pos2(left, ink + if slot < 2 { 23.0 } else { 63.0 }), vec2(105.0, 31.0));
        let key = crate::right::RADIUS_KEYS[slot];
        if bound(ui, fr, id, key, bindings) { continue; }
        if let (_, Some(text)) = crate::common_props::value_field(ui, fr, rid.with(slot), "", "", false) {
            if let Ok(v) = text.trim().parse::<f64>() {
                if v.is_finite() {
                    let mut corners = serde_json::Map::new();
                    for (i, n) in names.iter().enumerate() { corners.insert((*n).into(), serde_json::json!(if i == slot { v.max(0.0) } else { 0.0 })); }
                    set = Some(serde_json::Value::Object(corners));
                }
            }
        }
        let at = Rect::from_center_size(pos2(fr.right() - 16.0, fr.center().y), vec2(20.0, 20.0));
        crate::bindings::variable_button_at(ui, at, &format!("Border Radius {name}"), id, key, VarType::Double, bindings, choices);
    }
    // The corners' mark: brackets of 14 at the four corners of a 50 square.
    let mark = Rect::from_min_size(pos2(x + 113.0, ink + 34.0), vec2(50.0, 50.0));
    let stroke = Stroke::new(1.5, MUTED);
    for (c, dx, dy) in [(mark.left_top(), 1.0, 1.0), (mark.right_top(), -1.0, 1.0), (mark.left_bottom(), 1.0, -1.0), (mark.right_bottom(), -1.0, -1.0)] {
        ui.painter().line_segment([c, c + vec2(14.0 * dx, 0.0)], stroke);
        ui.painter().line_segment([c, c + vec2(0.0, 14.0 * dy)], stroke);
    }
    set
}

/// The binding keys of a text style group: Font Size, Text Color, Line Height, Letter Spacing.
#[derive(Clone, Copy)]
pub struct StyleKeys { pub size: &'static str, pub color: &'static str, pub line_height: &'static str, pub letter_spacing: &'static str }
/// A widget's own text (its props' style).
pub const OWN: StyleKeys = StyleKeys { size: "font_size", color: "color", line_height: "line_height", letter_spacing: "letter_spacing" };

/// The keys of a custom style kept under `prefix` in the spec (« label », « hint », « error »…).
pub fn prefixed(prefix: &str) -> StyleKeys {
    // The keys are static: the known prefixes.
    macro_rules! k { ($p:literal) => { StyleKeys { size: concat!($p, ".size"), color: concat!($p, ".color"), line_height: concat!($p, ".line_height"), letter_spacing: concat!($p, ".letter_spacing") } }; }
    match prefix {
        "label" => k!("label"), "hint" => k!("hint"), "error" => k!("error"), "selected" => k!("selected"), "unselected" => k!("unselected"),
        "checked" => k!("checked"), "unchecked" => k!("unchecked"), "title" => k!("title"), "subtitle" => k!("subtitle"), "option" => k!("option"),
        "substring" => k!("substring"),
        _ => k!("text"),
    }
}

/// The colour a theme style has by itself: the Label styles Secondary Text, the others Primary Text.
pub fn style_color(style: &str) -> ColorRef { ColorRef::theme(if style.starts_with("Label") { "Secondary Text" } else { "Primary Text" }) }

/// The heights of the group from its Theme Text Style field's top `t` to the bottom of its Text Overflow
/// Replacement field: the rows, Text Align when `align`, the shadows' cards.
pub fn style_group_height(shadows: usize, align: bool) -> f32 { style_group_height_with(shadows, align, true) }

/// `style_group_height` with or without Styling beside Font Weight (a DropDown's has none: its rows 2 higher).
pub fn style_group_height_with(shadows: usize, align: bool, styling: bool) -> f32 {
    let last = if align { 321.0 } else { 258.0 } + FIELD - if styling { 0.0 } else { 2.0 };
    let shadows_ink = last + if align { 18.0 } else { 26.0 };
    let add = shadows_ink + 26.0 + shadows as f32 * (tp::shadow_card_height() + 9.0);
    add + FIELD + 12.0 + UNDER + FIELD
}

/// The text style group (69-textfield/03…05): Theme Text Style (field top `t`), Font Family, Font Weight | Styling,
/// Font Size ⚙ | Text Color ⚙, Line Height ⚙ | Letter Spacing ⚙, Text Align (`align`), Shadows and Add Shadow, Text
/// Overflow Replacement. `salt` keeps the lists of two groups apart. The bottom of the last field.
#[allow(clippy::too_many_arguments)]
pub fn style_group(ui: &mut Ui, x: f32, w: f32, t: f32, id: u64, salt: u64, p: &mut WidgetProps, theme: &Theme, bindings: &mut Bindings, choices: &[Choice], keys: StyleKeys, align: bool) -> f32 {
    style_group_with(ui, x, w, t, id, salt, p, theme, bindings, choices, keys, align, true)
}

/// `style_group` with or without Styling beside Font Weight (a DropDown's: Font Weight across, 70-dropdown/05).
#[allow(clippy::too_many_arguments)]
pub fn style_group_with(ui: &mut Ui, x: f32, w: f32, t: f32, id: u64, salt: u64, p: &mut WidgetProps, theme: &Theme, bindings: &mut Bindings, choices: &[Choice], keys: StyleKeys, align: bool, styling: bool) -> f32 {
    let lift = if styling { 0.0 } else { 2.0 };
    let gid = id ^ salt;
    let right = x + RIGHT;
    label(ui, x, t - UNDER, "Theme Text Style");
    tp::theme_style(ui, Rect::from_min_size(pos2(x, t), vec2(w, FIELD)), gid, p, theme);
    // Font Family: the style's own family while none is chosen (Body styles: « Secondary Family »).
    label(ui, x, t + 63.0 - UNDER, "Font Family");
    let unset = p.button().font_family.is_empty();
    let heading = theme.style(p.style()).heading_font;
    if unset && !heading { p.button_mut().font_family = theme.body_font.clone(); }
    tp::font_family(ui, Rect::from_min_size(pos2(x, t + 63.0), vec2(w, FIELD)), gid, p, theme);
    if unset && !heading && p.button().font_family == theme.body_font { p.button_mut().font_family.clear(); }
    let fw = t + 127.0;
    label(ui, x, fw - UNDER, "Font Weight");
    if styling {
        label(ui, x + 168.0, fw - UNDER + 1.0, "Styling");
        tp::font_weight(ui, Rect::from_min_size(pos2(x, fw), vec2(154.0, FIELD)), gid, p, theme);
        tp::styling(ui, Rect::from_min_size(pos2(x + 168.0, fw), vec2(w - 168.0, FIELD)), gid, p);
    } else {
        tp::font_weight(ui, Rect::from_min_size(pos2(x, fw - 1.0), vec2(w, FIELD)), gid, p, theme);
    }
    let fs = t + 191.0 - lift;
    labelled(ui, x, fs - UNDER, "Font Size", Some((id, keys.size, VarType::Double)), bindings, choices);
    labelled(ui, right, fs - UNDER, "Text Color", Some((id, keys.color, VarType::Color)), bindings, choices);
    let size_r = Rect::from_min_size(pos2(x, fs), vec2(HALF, FIELD));
    if !bound(ui, size_r, id, keys.size, bindings) {
        let style_size = theme.style(p.style()).size;
        let shown = if p.font_size() > 0.0 { p.font_size() } else { style_size };
        if let Some(v) = number(ui, size_r, Id::new(("form-font-size", gid)), Some(shown)) {
            *p.font_size_mut() = v.filter(|v| *v > 0.0 && *v != style_size).unwrap_or(0.0);
        }
    }
    let color_r = Rect::from_min_size(pos2(right, fs), vec2(HALF, FIELD));
    if !bound(ui, color_r, id, keys.color, bindings) {
        let own = style_color(p.style());
        let mut c = if *p.color() == ColorRef::None { own.clone() } else { p.color().clone() };
        let before = c.clone();
        color(ui, color_r, ("form-tc", gid), &mut c, theme, own.clone(), true);
        if c != before { *p.color_mut() = c; }
    }
    let lh = t + 258.0 - lift;
    labelled(ui, x, lh - UNDER, "Line Height", Some((id, keys.line_height, VarType::Double)), bindings, choices);
    labelled(ui, right, lh - UNDER, "Letter Spacing", Some((id, keys.letter_spacing, VarType::Double)), bindings, choices);
    let lr = Rect::from_min_size(pos2(x, lh), vec2(HALF, FIELD));
    if !bound(ui, lr, id, keys.line_height, bindings) {
        let v = p.button().line_height;
        if let Some(v) = number(ui, lr, Id::new(("form-line-height", gid)), (v > 0.0).then_some(v)) { p.button_mut().line_height = v.unwrap_or(0.0).max(0.0); }
    }
    let sr = Rect::from_min_size(pos2(right, lh), vec2(HALF, FIELD));
    if !bound(ui, sr, id, keys.letter_spacing, bindings) {
        let v = p.button().letter_spacing;
        if let Some(v) = number(ui, sr, Id::new(("form-letter-spacing", gid)), (v != 0.0).then_some(v)) { p.button_mut().letter_spacing = v.unwrap_or(0.0); }
    }
    let mut last = lh + FIELD;
    if align {
        let ta = t + 321.0;
        label(ui, x, ta - UNDER, "Text Align");
        tp::text_align(ui, Rect::from_min_size(pos2(x, ta), vec2(HALF, FIELD)), gid, p);
        last = ta + FIELD;
    }
    // Shadows: its title, a card each, Add Shadow.
    let shadows_ink = last + if align { 18.0 } else { 26.0 };
    ui.painter().text(pos2(x, shadows_ink - 3.0), Align2::LEFT_TOP, "Shadows", crate::setup_kit::semibold(13.0), TEXT);
    let top = shadows_ink + 26.0;
    let mut remove = None;
    for i in 0..p.button().text_shadows.len() {
        let card = Rect::from_min_size(pos2(x, top + i as f32 * (tp::shadow_card_height() + 9.0)), vec2(w, tp::shadow_card_height()));
        if tp::shadow_card(ui, card, gid, i, p, theme) { remove = Some(i); }
    }
    if let Some(i) = remove {
        p.button_mut().text_shadows.remove(i);
        let colors = &mut p.button_mut().text_shadow_colors;
        if i < colors.len() { colors.remove(i); }
    }
    let add_top = top + p.button().text_shadows.len() as f32 * (tp::shadow_card_height() + 9.0);
    if tp::outlined(ui, Rect::from_min_size(pos2(x, add_top), vec2(HALF + 1.0, FIELD)), Id::new(("form-add-shadow", gid)), "Add Shadow").clicked() {
        let b = p.button_mut();
        let n = b.text_shadows.len();
        b.text_shadow_colors.resize(n, ColorRef::None);
        b.text_shadows.push([2.0, 2.0, 2.0]);
        b.text_shadow_colors.push(ColorRef::theme("Secondary Text"));
    }
    // Text Overflow Replacement.
    let oi = add_top + FIELD + 12.0;
    label(ui, x, oi, "Text Overflow Replacement");
    let or = field(x, oi, w);
    let shown = p.text_overflow().map(|m| if m == TextOverflowMode::Ellipsis { "Ellipsis (...)" } else { m.label() }).unwrap_or("Unspecified");
    let current = p.text_overflow().map(|m| 1 + TextOverflowMode::ALL.iter().position(|x| *x == m).unwrap_or(0)).unwrap_or(0);
    if let Some(i) = select(ui, or, Id::new(("form-overflow", gid)), shown, &["Unspecified", "Clip", "Ellipsis (...)", "Fade", "Visible"], Some(current), 5) {
        *p.text_overflow_mut() = if i == 0 { None } else { Some(TextOverflowMode::ALL[i - 1]) };
    }
    or.bottom()
}

/// A custom text style kept under `prefix` in the spec, as props the group edits and the code writes: the theme
/// style (`prefix.style`), size, colour, family, weight, styling, line height, letter spacing, shadows, overflow; its
/// variables under the plain names.
pub fn spec_style(p: &WidgetProps, kind: Kind, prefix: &str) -> WidgetProps {
    use crate::widget_specs as ws;
    let k = |s: &str| format!("{prefix}.{s}");
    let get = |s: &str| p.spec.get(&k(s)).cloned().unwrap_or_default();
    let mut s = WidgetProps::default();
    *s.style_mut() = ws::text(p, kind, &k("style"));
    *s.font_size_mut() = ws::opt(p, kind, &k("size")).unwrap_or(0.0);
    *s.color_mut() = ws::color(p, kind, &k("color"));
    let b = s.button_mut();
    b.font_family = get("family");
    b.font_weight = get("weight").parse().unwrap_or(0);
    b.strikethrough = get("strike") == "true";
    b.line_height = get("line_height").parse().unwrap_or(0.0);
    b.letter_spacing = get("letter_spacing").parse().unwrap_or(0.0);
    if let Ok(list) = serde_json::from_str::<Vec<(f32, f32, f32, String)>>(&get("shadows")) {
        for (x, y, blur, c) in list { b.text_shadows.push([x, y, blur]); b.text_shadow_colors.push(ws::decode_color(&c)); }
    }
    *s.italic_mut() = get("italic") == "true";
    *s.underline_mut() = get("underline") == "true";
    *s.text_overflow_mut() = TextOverflowMode::ALL.iter().copied().find(|m| m.label() == get("overflow"));
    let keys = prefixed(prefix);
    for (from, to) in [(keys.size, "font_size"), (keys.color, "color"), (keys.line_height, "line_height"), (keys.letter_spacing, "letter_spacing")] {
        if let Some(b) = p.bindings.get(from) { s.bindings.insert(to.into(), b.clone()); }
    }
    s
}

/// Writes back what the group changed in a custom style (`spec_style`): only the keys that changed.
pub fn store_spec_style(p: &mut WidgetProps, prefix: &str, before: &WidgetProps, after: &WidgetProps) {
    if before == after { return; }
    let mut put = |s: &str, v: String, empty: bool| { let key = format!("{prefix}.{s}"); if empty { p.spec.remove(&key); } else { p.spec.insert(key, v); } };
    if before.style() != after.style() { put("style", after.style().clone(), false); }
    if before.font_size() != after.font_size() { put("size", crate::codegen::dart_f32(after.font_size()), after.font_size() <= 0.0); }
    if before.color() != after.color() { put("color", crate::widget_specs::encode_color(after.color()), false); }
    let (a, b) = (after.button(), before.button());
    if a.font_family != b.font_family { put("family", a.font_family.clone(), a.font_family.is_empty()); }
    if a.font_weight != b.font_weight { put("weight", a.font_weight.to_string(), a.font_weight == 0); }
    if a.strikethrough != b.strikethrough { put("strike", "true".into(), !a.strikethrough); }
    if a.line_height != b.line_height { put("line_height", a.line_height.to_string(), a.line_height <= 0.0); }
    if a.letter_spacing != b.letter_spacing { put("letter_spacing", a.letter_spacing.to_string(), a.letter_spacing == 0.0); }
    if a.text_shadows != b.text_shadows || a.text_shadow_colors != b.text_shadow_colors {
        let list: Vec<(f32, f32, f32, String)> = a.text_shadows.iter().enumerate()
            .map(|(i, s)| (s[0], s[1], s[2], crate::widget_specs::encode_color(a.text_shadow_colors.get(i).unwrap_or(&ColorRef::None)))).collect();
        put("shadows", serde_json::to_string(&list).unwrap_or_default(), list.is_empty());
    }
    if before.italic() != after.italic() { put("italic", "true".into(), !after.italic()); }
    if before.underline() != after.underline() { put("underline", "true".into(), !after.underline()); }
    if before.text_overflow() != after.text_overflow() { put("overflow", after.text_overflow().map(|m| m.label().to_string()).unwrap_or_default(), after.text_overflow().is_none()); }
}

/// The custom style's keys (cleared when the style is switched off, so that it starts again from Body Medium).
pub fn clear_spec_style(p: &mut WidgetProps, prefix: &str) {
    p.spec.retain(|k, _| !(k.starts_with(prefix) && k[prefix.len()..].starts_with('.') && k != &format!("{prefix}.custom")));
    let keys = prefixed(prefix);
    for k in [keys.size, keys.color, keys.line_height, keys.letter_spacing] { p.bindings.remove(k); }
}


/// The ⚙ keys of the written options (« Option N ⚙ »).
pub const OPTION_KEYS: [&str; 10] = ["option_0", "option_1", "option_2", "option_3", "option_4", "option_5", "option_6", "option_7", "option_8", "option_9"];

/// Written options (70-dropdown/03): with `labels`, « Option N ⚙ » over each field (63 apart), else the fields 40
/// apart; each field with × . From the first label's (or field's) ink `ink`; the bottom of the last field and the
/// option removed.
#[allow(clippy::too_many_arguments)]
pub fn options(ui: &mut Ui, x: f32, w: f32, ink: f32, id: u64, salt: &str, opts: &mut [String], labels: bool, bindings: &mut Bindings, choices: &[Choice]) -> (f32, Option<usize>) {
    let mut remove = None;
    let mut bottom = ink;
    for (i, opt) in opts.iter_mut().enumerate() {
        let key = OPTION_KEYS.get(i).copied().unwrap_or("option_n");
        let r = if labels {
            let li = ink + i as f32 * PITCH;
            labelled(ui, x, li, &format!("Option {}", i + 1), Some((id, key, VarType::String)), bindings, choices);
            field(x, li, w)
        } else { Rect::from_min_size(pos2(x, ink + i as f32 * 40.0), vec2(w, FIELD)) };
        if !bound(ui, r, id, key, bindings) && text_clearable(ui, r, Id::new(("form-option", salt, id, i)), opt).1 { remove = Some(i); }
        bottom = r.bottom();
    }
    (bottom, remove)
}

/// The icons at the end of a section's head (Define Options' reset and its options from a data type: 70-dropdown/03),
/// left of the chevron; the one clicked.
pub fn head_icons(ui: &mut Ui, id: Id, glyphs: &[(char, &str, &str)]) -> Option<usize> {
    let (r, _) = ui.data(|d| d.get_temp::<(Rect, f32)>(Id::new("section_head")))?;
    let mut clicked = None;
    for (i, (glyph, font, tip)) in glyphs.iter().enumerate() {
        let c = pos2(r.right() - 40.0 - 28.0 * (glyphs.len() - 1 - i) as f32, r.center().y);
        let f = FontId::new(15.0, egui::FontFamily::Name((*font).into()));
        if crate::common_props::icon_button(ui, c, *glyph, f, id.with(i), tip).clicked() { clicked = Some(i); }
    }
    clicked
}

/// A section's head drawn in a body (Disable Dropdown: 70-dropdown/04): the bold title at `ink`, its switch at the
/// end; true when clicked.
pub fn title_switch(ui: &mut Ui, x: f32, w: f32, ink: f32, salt: (u64, &str), name: &str, on: &mut bool) -> bool {
    // Lighter than a section's title: Inter SemiBold (70-dropdown/04 « Disable Dropdown », 71-checkbox/06).
    ui.painter().text(pos2(x, ink - 2.0), Align2::LEFT_TOP, name, crate::setup_kit::semibold(13.0), TEXT);
    let s = Rect::from_min_size(pos2(x + w - 30.0, ink + 5.0 - 9.0), vec2(30.0, 18.0));
    let resp = ui.interact(s.expand(3.0), Id::new(("form-title-switch", salt)), Sense::click());
    tp::paint_switch(ui, s, *on, true);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, *on, name));
    if resp.clicked() { *on = !*on; return true; }
    false
}

/// A red « Unset » box (a value to set from a variable: Disable Dropdown's condition, 70-dropdown/10); clicked.
pub fn unset_box(ui: &mut Ui, r: Rect, id: Id) -> egui::Response {
    let resp = ui.interact(r, id, Sense::click());
    ui.painter().rect_stroke(r, 8, Stroke::new(1.0, Color32::from_rgb(0x22, 0x26, 0x2B)), StrokeKind::Inside);
    ui.painter().text(pos2(r.left() + 11.0, r.center().y), Align2::LEFT_CENTER, "Unset", FontId::proportional(13.0), crate::right::UNSET_RED);
    resp
}

/// A size with PX | % at the end of its label row (a DropDown's Width, Height, Max Height: 70-dropdown/05), in a
/// column `w` wide; true when changed.
#[allow(clippy::too_many_arguments)]
pub fn size_cell(ui: &mut Ui, x: f32, w: f32, ink: f32, id: u64, name: &str, key: &'static str, value: &mut Option<f32>, percent: &mut bool, infinity: bool, bindings: &mut Bindings, choices: &[Choice]) -> bool {
    labelled(ui, x, ink, name, Some((id, key, VarType::Double)), bindings, choices);
    let mut changed = false;
    let track = Rect::from_min_size(pos2(x + w - 48.0, ink - 6.0), vec2(48.0, 22.0));
    ui.painter().rect_filled(track, 6, Color32::from_rgb(0x1B, 0x1E, 0x22));
    for (i, (text, pct)) in [("PX", false), ("%", true)].into_iter().enumerate() {
        let r = Rect::from_min_size(track.min + vec2(2.0 + i as f32 * 23.0, 2.0), vec2(22.0, 18.0));
        let on = *percent == pct;
        if on { ui.painter().rect_filled(r, 5, Color32::from_rgb(0x0F, 0x11, 0x13)); }
        ui.painter().text(r.center(), Align2::CENTER_CENTER, text, FontId::new(10.5, crate::render::bold_family()), if on { TEXT } else { MUTED });
        if ui.interact(r, Id::new(("form-cell-unit", id, key, i)), Sense::click()).clicked() && *percent != pct { *percent = pct; changed = true; }
    }
    let r = field(x, ink, w);
    if bound(ui, r, id, key, bindings) { return changed; }
    let infinite = value.is_some_and(|v| v.is_infinite());
    let inner = Rect::from_min_max(r.min, pos2(r.right() - if infinity { 24.0 } else { 0.0 }, r.bottom()));
    let fid = Id::new(("form-cell", id, key));
    if infinite {
        tp::frame(ui, r, Color32::TRANSPARENT, false);
        ui.painter().text(pos2(r.left() + 10.0, r.center().y), Align2::LEFT_CENTER, "inf", FontId::proportional(13.0), TEXT);
    } else if let Some(v) = number_in(ui, inner, r, fid, *value, false) { *value = v; changed = true; }
    if infinity {
        let inf = Rect::from_center_size(pos2(r.right() - 14.0, r.center().y), vec2(22.0, 22.0));
        let resp = ui.interact(inf, Id::new(("form-cell-inf", id, key)), Sense::click());
        ui.painter().text(inf.center(), Align2::CENTER_CENTER, "∞", FontId::proportional(15.0), if infinite || resp.hovered() { TEXT } else { MUTED });
        if resp.clicked() { *value = if infinite { None } else { Some(f32::INFINITY) }; changed = true; }
    }
    changed
}

/// An icon chip (the icon picker in a 132 cell, its × to clear: 70-dropdown/08).
pub fn icon_chip(ui: &mut Ui, r: Rect, salt: impl std::hash::Hash, icon: &mut String, custom: &[String]) -> bool {
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r).layout(egui::Layout::left_to_right(egui::Align::Center)));
    crate::icon_picker::button_clearable(&mut child, salt, icon, custom)
}
