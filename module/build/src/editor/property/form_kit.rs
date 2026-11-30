use crate::core::bindings::{Bindings, Choice};
use crate::core::model::{ColorRef, TextOverflowMode, Theme, VarType, WidgetProps};
use crate::editor::property::text_panel as tp;
pub use crate::editor::property::widget_specs::{prefixed, style_color, StyleKeys};
use crate::editor::tone::ff;
use egui::{pos2, vec2, Align2, Color32, FontId, Id, Rect, Sense, Stroke, StrokeKind, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color as paint, Role};

pub const FIELD: f32 = 32.0;
pub const HALF: f32 = 132.0;
pub const RIGHT: f32 = 144.0;
pub const UNDER: f32 = 19.0;
pub const PITCH: f32 = 63.0;
pub const SWITCH_PITCH: f32 = 40.0;
pub const FIRST: f32 = 7.0;
pub const END_FIELD: f32 = 9.0;
pub const END_SWITCH: f32 = 30.0;
const LUCIDE: &str = "lucide-light";

pub fn body(ui: &mut Ui, h: f32, add: impl FnOnce(&mut Ui, f32, f32, f32)) {
    ui.spacing_mut().item_spacing.y = 0.0;
    let w = ui.available_width();
    let top = ui.cursor().top();
    let (area, _) = ui.allocate_exact_size(vec2(w, h.max(0.0)), Sense::hover());
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area));
    add(&mut child, area.left(), w, top);
}

pub fn label(ui: &Ui, x: f32, ink: f32, s: &str) -> Rect { tp::label(ui, x, ink - 3.0, s) }

fn caption(ui: &Ui, x: f32, ink: f32, s: &str) -> Rect { label(ui, x, ink, s) }

pub fn title(ui: &Ui, x: f32, ink: f32, s: &str) -> Rect {
    ui.painter().text(pos2(x, ink - 2.0), Align2::LEFT_TOP, ff(s), FontId::new(13.0, crate::render::bold_family()), paint(ui, Role::FormText))
}

#[allow(clippy::too_many_arguments)]
pub fn gear(ui: &mut Ui, after: Rect, name: &str, id: u64, key: &'static str, ty: VarType, bindings: &mut Bindings, choices: &[Choice]) {
    tp::variable(ui, after, name, id, key, ty, bindings, choices);
}

pub fn field(x: f32, ink: f32, w: f32) -> Rect { Rect::from_min_size(pos2(x, ink + UNDER), vec2(w, FIELD)) }

#[allow(clippy::too_many_arguments)]
pub fn labelled(ui: &mut Ui, x: f32, ink: f32, name: &str, var: Option<(u64, &'static str, VarType)>, bindings: &mut Bindings, choices: &[Choice]) -> Rect {
    let l = label(ui, x, ink, name);
    if let Some((id, key, ty)) = var { gear(ui, l, name, id, key, ty, bindings, choices); }
    l
}

pub fn bound(ui: &mut Ui, r: Rect, id: u64, key: &str, bindings: &mut Bindings) -> bool { tp::bound_chip(ui, r, (id, key), bindings, key) }

pub fn text_field(ui: &mut Ui, r: Rect, id: Id, text: &mut String, hint: &str) -> bool { tp::line(ui, r, id, text, hint).changed() }

pub fn number(ui: &mut Ui, r: Rect, id: Id, value: Option<f32>) -> Option<Option<f32>> { tp::number(ui, r, id, value) }

pub fn number_in(ui: &mut Ui, r: Rect, frame: Rect, id: Id, value: Option<f32>, integer: bool) -> Option<Option<f32>> {
    let shown = value.map(|v| if integer { format!("{}", v.round() as i64) } else { crate::export::codegen::dart_f32(v) }).unwrap_or_default();
    let key = id.with("draft");
    let mut text = ui.data(|d| d.get_temp::<String>(key)).unwrap_or_else(|| shown.clone());
    let focused = ui.memory(|m| m.has_focus(id));
    tp::frame(ui, frame, Color32::TRANSPARENT, focused);
    let inner = Rect::from_min_max(pos2(r.left() + 10.0, r.top() + 1.0), pos2(r.right() - 8.0, r.bottom() - 1.0));
    let font = FontId::proportional(13.0);
    let resp = ui.put(inner, egui::TextEdit::singleline(&mut text).id(id).frame(false).font(font).text_color(paint(ui, Role::FormText)).margin(egui::Margin::ZERO).vertical_align(egui::Align::Center));
    if text == "inf" && resp.gained_focus() {
        if let Some(mut state) = egui::text_edit::TextEditState::load(ui.ctx(), id) {
            state.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(text.chars().count()))));
            state.store(ui.ctx(), id);
        }
    }
    let mut out = None;
    if resp.changed() {
        let t = text.trim();
        if t.is_empty() { out = Some(None); } else if let Ok(v) = t.parse::<f32>() { if v.is_finite() { out = Some(Some(if integer { v.round() } else { v })); } }
    }
    if resp.has_focus() { ui.data_mut(|d| d.insert_temp(key, text)); } else { ui.data_mut(|d| d.remove::<String>(key)); }
    out
}

pub fn integer(ui: &mut Ui, r: Rect, id: Id, value: Option<f32>) -> Option<Option<f32>> { number_in(ui, r, r, id, value, true) }

pub fn clear_button(ui: &mut Ui, r: Rect, id: Id) -> bool {
    let x = Rect::from_center_size(pos2(r.right() - 18.0, r.center().y), vec2(20.0, 20.0));
    let resp = ui.interact(x, id, Sense::click());
    ui.painter().text(x.center(), Align2::CENTER_CENTER, fullapp_ui::control::icon::X.to_string(), fullapp_ui::control::lucide(13.0), if resp.hovered() { paint(ui, Role::FormText) } else { paint(ui, Role::FormTextMuted) });
    resp.clicked()
}

pub fn number_clearable(ui: &mut Ui, r: Rect, id: Id, value: Option<f32>) -> Option<Option<f32>> {
    let inner = if value.is_some() { Rect::from_min_max(r.min, pos2(r.right() - 26.0, r.bottom())) } else { r };
    let mut out = number_in(ui, inner, r, id, value, true);
    if value.is_some() && clear_button(ui, r, id.with("clear")) { out = Some(None); }
    out
}

pub fn text_clearable(ui: &mut Ui, r: Rect, id: Id, text: &mut String) -> (bool, bool) {
    let focused = ui.memory(|m| m.has_focus(id));
    tp::frame(ui, r, Color32::TRANSPARENT, focused);
    let inner = Rect::from_min_max(pos2(r.left() + 10.0, r.top() + 1.0), pos2(r.right() - 34.0, r.bottom() - 1.0));
    let resp = ui.put(inner, egui::TextEdit::singleline(text).id(id).frame(false).font(FontId::proportional(13.0)).text_color(paint(ui, Role::FormText)).margin(egui::Margin::ZERO).vertical_align(egui::Align::Center));
    (resp.changed(), clear_button(ui, r, id.with("clear")))
}

#[allow(clippy::too_many_arguments)]
pub fn switch(ui: &mut Ui, x: f32, w: f32, ink: f32, salt: (u64, &str), name: &str, var: Option<(u64, &'static str, VarType)>, bindings: &mut Bindings, choices: &[Choice], on: &mut bool) -> bool {
    let l = label(ui, x, ink, name);
    if let Some((id, key, ty)) = var { gear(ui, l, name, id, key, ty, bindings, choices); }
    let s = Rect::from_min_size(pos2(x + w - 30.0, ink + 5.0 - 9.0), vec2(30.0, 18.0));
    let resp = ui.interact(s.expand(3.0), Id::new(("form-switch", salt)), Sense::click());
    tp::paint_switch(ui, s, *on, true);
    let shown = ff(name);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, *on, &shown));
    if resp.clicked() { *on = !*on; return true; }
    false
}

pub fn check(ui: &mut Ui, x: f32, ink: f32, salt: (u64, &str), name: &str, on: &mut bool) -> bool {
    let b = Rect::from_min_size(pos2(x, ink + 5.0 - 8.0), vec2(16.0, 16.0));
    let l = label(ui, x + 24.0, ink, name);
    let resp = ui.interact(b.union(l), Id::new(("form-check", salt)), Sense::click());
    if *on { fullapp_ui::control::paint_checkbox(ui, b, true); } else { ui.painter().rect(b, 3, Color32::TRANSPARENT, Stroke::new(1.0, paint(ui, Role::BuildPropsCheckboxEdge)), StrokeKind::Inside); }
    if resp.clicked() { *on = !*on; return true; }
    false
}

pub fn select(ui: &mut Ui, r: Rect, id: Id, shown: &str, rows: &[&str], current: Option<usize>, visible: usize) -> Option<usize> {
    tp::select(ui, r, id, paint(ui, Role::FieldFillDeep), shown);
    let rows: Vec<String> = rows.iter().map(|s| s.to_string()).collect();
    ui.data_mut(|d| d.insert_temp(Id::new("list_room_under"), 300.0f32));
    let picked = tp::list(ui, id, r, r.width(), &rows, current, visible);
    ui.data_mut(|d| d.remove::<f32>(Id::new("list_room_under")));
    picked
}

pub fn color(ui: &mut Ui, r: Rect, salt: impl std::hash::Hash, c: &mut ColorRef, theme: &Theme, default: ColorRef, inherited: bool) {
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r).layout(egui::Layout::left_to_right(egui::Align::Center)));
    if inherited { child.data_mut(|d| d.insert_temp(Id::new("color_chip_inherit"), true)); }
    crate::editor::property::color_chip(&mut child, salt, c, theme, default);
    if inherited { child.data_mut(|d| d.remove::<bool>(Id::new("color_chip_inherit"))); }
}

pub fn sub_head(ui: &mut Ui, x: f32, w: f32, ink: f32, id: Id, name: &str) -> (bool, Rect) {
    let open = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(true);
    let row = Rect::from_min_size(pos2(x, ink - 7.0), vec2(w, 24.0));
    let resp = ui.interact(row, id.with("head"), Sense::click());
    let t = title(ui, x, ink, name);
    let chevron = if open { fullapp_ui::control::icon::CHEVRON_DOWN } else { fullapp_ui::control::icon::CHEVRON_RIGHT };
    ui.painter().text(pos2(x + w - 8.0, ink + 5.0), Align2::CENTER_CENTER, chevron.to_string(), FontId::new(15.0, egui::FontFamily::Name(LUCIDE.into())), if resp.hovered() { paint(ui, Role::FormText) } else { paint(ui, Role::FormTextMuted) });
    if resp.clicked() { ui.data_mut(|d| d.insert_temp(id, !open)); return (!open, t); }
    (open, t)
}

pub fn link(ui: &mut Ui, x: f32, ink: f32, id: Id, name: &str) -> bool {
    let r = ui.painter().text(pos2(x, ink - 3.0), Align2::LEFT_TOP, ff(name), FontId::proportional(13.0), paint(ui, Role::BuildPropsLink));
    ui.interact(r.expand(3.0), id, Sense::click()).clicked()
}

#[allow(clippy::too_many_arguments)]
pub fn size(ui: &mut Ui, x: f32, ink: f32, id: u64, name: &str, key: &'static str, value: &mut Option<f32>, percent: &mut bool, bindings: &mut Bindings, choices: &[Choice]) -> bool {
    let l = label(ui, x, ink, name);
    gear(ui, l, name, id, key, VarType::Double, bindings, choices);
    let mut changed = false;
    let track = Rect::from_min_size(pos2(l.right() + 21.0, ink - 6.0), vec2(48.0, 22.0));
    ui.painter().rect_filled(track, 6, paint(ui, Role::BuildPropsTrack));
    for (i, (text, pct)) in [("PX", false), ("%", true)].into_iter().enumerate() {
        let r = Rect::from_min_size(track.min + vec2(2.0 + i as f32 * 23.0, 2.0), vec2(22.0, 18.0));
        let on = *percent == pct;
        if on { ui.painter().rect_filled(r, 5, paint(ui, Role::BuildPropsUnitChosen)); }
        ui.painter().text(r.center(), Align2::CENTER_CENTER, text, FontId::new(10.5, crate::render::bold_family()), if on { paint(ui, Role::FormText) } else { paint(ui, Role::FormTextMuted) });
        if ui.interact(r, Id::new(("form-size-unit", id, key, i)), Sense::click()).clicked() && *percent != pct { *percent = pct; changed = true; }
    }
    let r = field(x, ink, HALF);
    if bound(ui, r, id, key, bindings) { return changed; }
    let infinite = value.is_some_and(|v| v.is_infinite());
    let inner = Rect::from_min_max(r.min, pos2(r.right() - 24.0, r.bottom()));
    let fid = Id::new(("form-size", id, key));
    if let Some(v) = number_in(ui, inner, r, fid, *value, false) { *value = v; changed = true; }
    let inf = Rect::from_center_size(pos2(r.right() - 14.0, r.center().y), vec2(22.0, 22.0));
    let resp = ui.interact(inf, Id::new(("form-size-inf", id, key)), Sense::click());
    ui.painter().text(inf.center(), Align2::CENTER_CENTER, "∞", FontId::proportional(15.0), if infinite || resp.hovered() { paint(ui, Role::FormText) } else { paint(ui, Role::FormTextMuted) });
    let tip = if name == "Width" { t!("build-props-infinity-width") } else { t!("build-props-infinity-height") };
    fullapp_ui::control::hover_tip(ui, &resp, &tip);
    if resp.clicked() { *value = if infinite { None } else { Some(f32::INFINITY) }; changed = true; }
    changed
}

#[allow(clippy::too_many_arguments)]
pub fn radius(ui: &mut Ui, x: f32, w: f32, ink: f32, id: u64, key: &'static str, value: &mut f32, bindings: &mut Bindings, choices: &[Choice]) -> bool {
    caption(ui, x, ink, "Border Radius");
    let rid = Id::new(("form-radius", id, key));
    let cy = ink + 5.0;
    let mut changed = false;
    let track = Rect::from_min_size(pos2(x + w - 167.0, cy - 12.0), vec2(80.0, 24.0));
    ui.painter().rect_filled(track, 6, paint(ui, Role::BuildPropsTrack));
    let lit = Rect::from_min_size(track.min + vec2(42.0, 2.0), vec2(36.0, 20.0));
    ui.painter().rect_filled(lit, 5, paint(ui, Role::FormSurface));
    let lucide = |s: f32| FontId::new(s, egui::FontFamily::Name(LUCIDE.into()));
    ui.painter().text(pos2(track.left() + 20.0, cy), Align2::CENTER_CENTER, fullapp_ui::control::icon::LOCK_OPEN.to_string(), lucide(14.0), paint(ui, Role::FormTextMuted));
    ui.painter().text(lit.center(), Align2::CENTER_CENTER, fullapp_ui::control::icon::LOCK.to_string(), lucide(14.0), paint(ui, Role::FormText));
    crate::editor::property::common_props::icon_button(ui, pos2(x + w - 75.0, cy), fullapp_ui::control::icon::COPY, lucide(14.0), rid.with("copy"), &t!("copy"));
    crate::editor::property::common_props::icon_button(ui, pos2(x + w - 45.0, cy), '\u{e0f3}', lucide(14.0), rid.with("token"), &t!("build-props-set-from-radius-token"));
    if crate::editor::property::common_props::icon_button(ui, pos2(x + w - 15.0, cy), '\u{e148}', lucide(14.0), rid.with("reset"), &t!("build-props-reset")).clicked() { *value = 0.0; changed = true; }
    let row = Rect::from_min_size(pos2(x, ink + UNDER + 2.0), vec2(w, FIELD));
    let fr = Rect::from_min_max(pos2(row.right() - 96.0, row.top()), row.max);
    if !bound(ui, fr, id, key, bindings) {
        let rail = Rect::from_min_max(pos2(row.left() + 2.0, row.center().y - 10.0), pos2(fr.left() - 11.0, row.center().y + 10.0));
        let mut share = (*value / 24.0).clamp(0.0, 1.0) as f64;
        let before = share;
        let slider = ui.new_child(egui::UiBuilder::new().max_rect(rail)).scope(|ui| { ui.spacing_mut().slider_width = rail.width(); crate::editor::property::opacity::rail(ui, &mut share) }).inner;
        if slider.changed() && share != before { *value = (share as f32 * 24.0).round(); changed = true; }
        let shown = crate::render::shaders::dart_double(*value as f64);
        if let (_, Some(text)) = crate::editor::property::common_props::value_field(ui, fr, rid.with("field"), &shown, "", false) {
            if let Ok(v) = text.trim().parse::<f32>() { if v.is_finite() { *value = v.max(0.0); changed = true; } }
        }
        let at = Rect::from_center_size(pos2(fr.right() - 16.0, fr.center().y), vec2(20.0, 20.0));
        crate::core::bindings::variable_button_at(ui, at, &ff("Border Radius"), id, key, VarType::Double, bindings, choices);
    }
    changed
}

pub fn radius_unset(ui: &mut Ui, x: f32, w: f32, ink: f32, id: u64, bindings: &mut Bindings, choices: &[Choice]) -> Option<serde_json::Value> {
    caption(ui, x, ink, "Border Radius");
    let rid = Id::new(("form-radius-unset", id));
    let cy = ink + 5.0;
    let mut set = None;
    let lucide = |s: f32| FontId::new(s, egui::FontFamily::Name(LUCIDE.into()));
    let track = Rect::from_min_size(pos2(x + w - 143.0, cy - 12.0), vec2(80.0, 24.0));
    ui.painter().rect_filled(track, 6, paint(ui, Role::BuildPropsTrack));
    let lit = Rect::from_min_size(track.min + vec2(2.0, 2.0), vec2(36.0, 20.0));
    ui.painter().rect_filled(lit, 5, paint(ui, Role::FormSurface));
    ui.painter().text(lit.center(), Align2::CENTER_CENTER, fullapp_ui::control::icon::LOCK_OPEN.to_string(), lucide(14.0), paint(ui, Role::FormText));
    let all = Rect::from_min_size(track.min + vec2(42.0, 2.0), vec2(36.0, 20.0));
    let all_resp = ui.interact(all, rid.with("all"), Sense::click()).on_hover_text(t!("build-props-all-corners"));
    ui.painter().text(all.center(), Align2::CENTER_CENTER, fullapp_ui::control::icon::LOCK.to_string(), lucide(14.0), if all_resp.hovered() { paint(ui, Role::FormText) } else { paint(ui, Role::FormTextMuted) });
    if all_resp.clicked() { set = Some(serde_json::json!(0.0)); }
    crate::editor::property::common_props::icon_button(ui, pos2(x + w - 45.0, cy), '\u{e0f3}', lucide(14.0), rid.with("token"), &t!("build-props-set-from-radius-token"));
    crate::editor::property::common_props::icon_button(ui, pos2(x + w - 15.0, cy), '\u{e148}', lucide(14.0), rid.with("reset"), &t!("build-props-reset"));
    let names = ["topLeft", "topRight", "bottomLeft", "bottomRight"];
    for (slot, name) in names.iter().enumerate() {
        let left = if slot % 2 == 0 { x } else { x + w - 105.0 };
        let fr = Rect::from_min_size(pos2(left, ink + if slot < 2 { 23.0 } else { 63.0 }), vec2(105.0, 31.0));
        let key = crate::editor::property::RADIUS_KEYS[slot];
        if bound(ui, fr, id, key, bindings) { continue; }
        if let (_, Some(text)) = crate::editor::property::common_props::value_field(ui, fr, rid.with(slot), "", "", false) {
            if let Ok(v) = text.trim().parse::<f64>() {
                if v.is_finite() {
                    let mut corners = serde_json::Map::new();
                    for (i, n) in names.iter().enumerate() { corners.insert((*n).into(), serde_json::json!(if i == slot { v.max(0.0) } else { 0.0 })); }
                    set = Some(serde_json::Value::Object(corners));
                }
            }
        }
        let at = Rect::from_center_size(pos2(fr.right() - 16.0, fr.center().y), vec2(20.0, 20.0));
        crate::core::bindings::variable_button_at(ui, at, &format!("{} {name}", ff("Border Radius")), id, key, VarType::Double, bindings, choices);
    }
    let mark = Rect::from_min_size(pos2(x + 113.0, ink + 34.0), vec2(50.0, 50.0));
    let stroke = Stroke::new(1.5, paint(ui, Role::FormTextMuted));
    for (c, dx, dy) in [(mark.left_top(), 1.0, 1.0), (mark.right_top(), -1.0, 1.0), (mark.left_bottom(), 1.0, -1.0), (mark.right_bottom(), -1.0, -1.0)] {
        ui.painter().line_segment([c, c + vec2(14.0 * dx, 0.0)], stroke);
        ui.painter().line_segment([c, c + vec2(0.0, 14.0 * dy)], stroke);
    }
    set
}

pub fn style_group_height(shadows: usize, align: bool) -> f32 { style_group_height_with(shadows, align, true) }

pub fn style_group_height_with(shadows: usize, align: bool, styling: bool) -> f32 {
    let last = if align { 321.0 } else { 258.0 } + FIELD - if styling { 0.0 } else { 2.0 };
    let shadows_ink = last + if align { 18.0 } else { 26.0 };
    let add = shadows_ink + 26.0 + shadows as f32 * (tp::shadow_card_height() + 9.0);
    add + FIELD + 12.0 + UNDER + FIELD
}

#[allow(clippy::too_many_arguments)]
pub fn style_group(ui: &mut Ui, x: f32, w: f32, t: f32, id: u64, salt: u64, p: &mut WidgetProps, theme: &Theme, bindings: &mut Bindings, choices: &[Choice], keys: StyleKeys, align: bool) -> f32 {
    style_group_with(ui, x, w, t, id, salt, p, theme, bindings, choices, keys, align, true)
}

#[allow(clippy::too_many_arguments)]
pub fn style_group_with(ui: &mut Ui, x: f32, w: f32, t: f32, id: u64, salt: u64, p: &mut WidgetProps, theme: &Theme, bindings: &mut Bindings, choices: &[Choice], keys: StyleKeys, align: bool, styling: bool) -> f32 {
    let lift = if styling { 0.0 } else { 2.0 };
    let gid = id ^ salt;
    let right = x + RIGHT;
    caption(ui, x, t - UNDER, "Theme Text Style");
    tp::theme_style(ui, Rect::from_min_size(pos2(x, t), vec2(w, FIELD)), gid, p, theme);
    caption(ui, x, t + 63.0 - UNDER, "Font Family");
    let unset = p.button().font_family.is_empty();
    let heading = theme.style(p.style()).heading_font;
    if unset && !heading { p.button_mut().font_family = theme.body_font.clone(); }
    tp::font_family(ui, Rect::from_min_size(pos2(x, t + 63.0), vec2(w, FIELD)), gid, p, theme);
    if unset && !heading && p.button().font_family == theme.body_font { p.button_mut().font_family.clear(); }
    let fw = t + 127.0;
    caption(ui, x, fw - UNDER, "Font Weight");
    if styling {
        caption(ui, x + 168.0, fw - UNDER + 1.0, "Styling");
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
        caption(ui, x, ta - UNDER, "Text Align");
        tp::text_align(ui, Rect::from_min_size(pos2(x, ta), vec2(HALF, FIELD)), gid, p);
        last = ta + FIELD;
    }
    let shadows_ink = last + if align { 18.0 } else { 26.0 };
    ui.painter().text(pos2(x, shadows_ink - 3.0), Align2::LEFT_TOP, t!("build-props-shadows"), fullapp_ui::control::semibold(13.0), paint(ui, Role::FormText));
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
    let oi = add_top + FIELD + 12.0;
    caption(ui, x, oi, "Text Overflow Replacement");
    let or = field(x, oi, w);
    let shown = ff(p.text_overflow().map(|m| if m == TextOverflowMode::Ellipsis { "Ellipsis (...)" } else { m.label() }).unwrap_or("Unspecified"));
    let current = p.text_overflow().map(|m| 1 + TextOverflowMode::ALL.iter().position(|x| *x == m).unwrap_or(0)).unwrap_or(0);
    let names: Vec<String> = tp::OVERFLOW_NAMES.iter().map(|s| ff(s)).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    if let Some(i) = select(ui, or, Id::new(("form-overflow", gid)), &shown, &names, Some(current), 5) {
        *p.text_overflow_mut() = if i == 0 { None } else { Some(TextOverflowMode::ALL[i - 1]) };
    }
    or.bottom()
}

pub fn store_spec_style(p: &mut WidgetProps, prefix: &str, before: &WidgetProps, after: &WidgetProps) {
    if before == after { return; }
    let mut put = |s: &str, v: String, empty: bool| { let key = format!("{prefix}.{s}"); if empty { p.spec.remove(&key); } else { p.spec.insert(key, v); } };
    if before.style() != after.style() { put("style", after.style().clone(), false); }
    if before.font_size() != after.font_size() { put("size", crate::export::codegen::dart_f32(after.font_size()), after.font_size() <= 0.0); }
    if before.color() != after.color() { put("color", crate::editor::property::widget_specs::encode_color(after.color()), false); }
    let (a, b) = (after.button(), before.button());
    if a.font_family != b.font_family { put("family", a.font_family.clone(), a.font_family.is_empty()); }
    if a.font_weight != b.font_weight { put("weight", a.font_weight.to_string(), a.font_weight == 0); }
    if a.strikethrough != b.strikethrough { put("strike", "true".into(), !a.strikethrough); }
    if a.line_height != b.line_height { put("line_height", a.line_height.to_string(), a.line_height <= 0.0); }
    if a.letter_spacing != b.letter_spacing { put("letter_spacing", a.letter_spacing.to_string(), a.letter_spacing == 0.0); }
    if a.text_shadows != b.text_shadows || a.text_shadow_colors != b.text_shadow_colors {
        let list: Vec<(f32, f32, f32, String)> = a.text_shadows.iter().enumerate()
            .map(|(i, s)| (s[0], s[1], s[2], crate::editor::property::widget_specs::encode_color(a.text_shadow_colors.get(i).unwrap_or(&ColorRef::None)))).collect();
        put("shadows", serde_json::to_string(&list).unwrap_or_default(), list.is_empty());
    }
    if before.italic() != after.italic() { put("italic", "true".into(), !after.italic()); }
    if before.underline() != after.underline() { put("underline", "true".into(), !after.underline()); }
    if before.text_overflow() != after.text_overflow() { put("overflow", after.text_overflow().map(|m| m.label().to_string()).unwrap_or_default(), after.text_overflow().is_none()); }
}

pub fn clear_spec_style(p: &mut WidgetProps, prefix: &str) {
    p.spec.retain(|k, _| !(k.starts_with(prefix) && k[prefix.len()..].starts_with('.') && k != &format!("{prefix}.custom")));
    let keys = prefixed(prefix);
    for k in [keys.size, keys.color, keys.line_height, keys.letter_spacing] { p.bindings.remove(k); }
}

pub const OPTION_KEYS: [&str; 10] = ["option_0", "option_1", "option_2", "option_3", "option_4", "option_5", "option_6", "option_7", "option_8", "option_9"];

#[allow(clippy::too_many_arguments)]
pub fn options(ui: &mut Ui, x: f32, w: f32, ink: f32, id: u64, salt: &str, opts: &mut [String], labels: bool, bindings: &mut Bindings, choices: &[Choice]) -> (f32, Option<usize>) {
    let mut remove = None;
    let mut bottom = ink;
    for (i, opt) in opts.iter_mut().enumerate() {
        let key = OPTION_KEYS.get(i).copied().unwrap_or("option_n");
        let r = if labels {
            let li = ink + i as f32 * PITCH;
            let index = (i + 1).to_string();
            labelled(ui, x, li, &t!("build-props-option-n", number = index), Some((id, key, VarType::String)), bindings, choices);
            field(x, li, w)
        } else { Rect::from_min_size(pos2(x, ink + i as f32 * 40.0), vec2(w, FIELD)) };
        if !bound(ui, r, id, key, bindings) && text_clearable(ui, r, Id::new(("form-option", salt, id, i)), opt).1 { remove = Some(i); }
        bottom = r.bottom();
    }
    (bottom, remove)
}

pub fn head_icons(ui: &mut Ui, id: Id, glyphs: &[(char, &str, &str)]) -> Option<usize> {
    let (r, _) = ui.data(|d| d.get_temp::<(Rect, f32)>(Id::new("section_head")))?;
    let mut clicked = None;
    for (i, (glyph, font, tip)) in glyphs.iter().enumerate() {
        let c = pos2(r.right() - 40.0 - 28.0 * (glyphs.len() - 1 - i) as f32, r.center().y);
        let f = FontId::new(15.0, egui::FontFamily::Name((*font).into()));
        if crate::editor::property::common_props::icon_button(ui, c, *glyph, f, id.with(i), &ff(tip)).clicked() { clicked = Some(i); }
    }
    clicked
}

pub fn title_switch(ui: &mut Ui, x: f32, w: f32, ink: f32, salt: (u64, &str), name: &str, on: &mut bool) -> bool {
    let name = ff(name);
    ui.painter().text(pos2(x, ink - 2.0), Align2::LEFT_TOP, &name, fullapp_ui::control::semibold(13.0), paint(ui, Role::FormText));
    let s = Rect::from_min_size(pos2(x + w - 30.0, ink + 5.0 - 9.0), vec2(30.0, 18.0));
    let resp = ui.interact(s.expand(3.0), Id::new(("form-title-switch", salt)), Sense::click());
    tp::paint_switch(ui, s, *on, true);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, *on, &name));
    if resp.clicked() { *on = !*on; return true; }
    false
}

pub fn unset_box(ui: &mut Ui, r: Rect, id: Id) -> egui::Response {
    let resp = ui.interact(r, id, Sense::click());
    ui.painter().rect_stroke(r, 8, Stroke::new(1.0, paint(ui, Role::BuildPropsUnsetEdge)), StrokeKind::Inside);
    ui.painter().text(pos2(r.left() + 11.0, r.center().y), Align2::LEFT_CENTER, t!("build-props-unset"), FontId::proportional(13.0), paint(ui, Role::BuildPanelUnset));
    resp
}

#[allow(clippy::too_many_arguments)]
pub fn size_cell(ui: &mut Ui, x: f32, w: f32, ink: f32, id: u64, name: &str, key: &'static str, value: &mut Option<f32>, percent: &mut bool, infinity: bool, bindings: &mut Bindings, choices: &[Choice]) -> bool {
    labelled(ui, x, ink, name, Some((id, key, VarType::Double)), bindings, choices);
    let mut changed = false;
    let track = Rect::from_min_size(pos2(x + w - 48.0, ink - 6.0), vec2(48.0, 22.0));
    ui.painter().rect_filled(track, 6, paint(ui, Role::BuildPropsTrack));
    for (i, (text, pct)) in [("PX", false), ("%", true)].into_iter().enumerate() {
        let r = Rect::from_min_size(track.min + vec2(2.0 + i as f32 * 23.0, 2.0), vec2(22.0, 18.0));
        let on = *percent == pct;
        if on { ui.painter().rect_filled(r, 5, paint(ui, Role::BuildPropsUnitChosen)); }
        ui.painter().text(r.center(), Align2::CENTER_CENTER, text, FontId::new(10.5, crate::render::bold_family()), if on { paint(ui, Role::FormText) } else { paint(ui, Role::FormTextMuted) });
        if ui.interact(r, Id::new(("form-cell-unit", id, key, i)), Sense::click()).clicked() && *percent != pct { *percent = pct; changed = true; }
    }
    let r = field(x, ink, w);
    if bound(ui, r, id, key, bindings) { return changed; }
    let infinite = value.is_some_and(|v| v.is_infinite());
    let inner = Rect::from_min_max(r.min, pos2(r.right() - if infinity { 24.0 } else { 0.0 }, r.bottom()));
    let fid = Id::new(("form-cell", id, key));
    if infinite {
        tp::frame(ui, r, Color32::TRANSPARENT, false);
        ui.painter().text(pos2(r.left() + 10.0, r.center().y), Align2::LEFT_CENTER, t!("build-props-inf"), FontId::proportional(13.0), paint(ui, Role::FormText));
    } else if let Some(v) = number_in(ui, inner, r, fid, *value, false) { *value = v; changed = true; }
    if infinity {
        let inf = Rect::from_center_size(pos2(r.right() - 14.0, r.center().y), vec2(22.0, 22.0));
        let resp = ui.interact(inf, Id::new(("form-cell-inf", id, key)), Sense::click());
        ui.painter().text(inf.center(), Align2::CENTER_CENTER, "∞", FontId::proportional(15.0), if infinite || resp.hovered() { paint(ui, Role::FormText) } else { paint(ui, Role::FormTextMuted) });
        if resp.clicked() { *value = if infinite { None } else { Some(f32::INFINITY) }; changed = true; }
    }
    changed
}

pub fn icon_chip(ui: &mut Ui, r: Rect, salt: impl std::hash::Hash, icon: &mut String, custom: &[String]) -> bool {
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r).layout(egui::Layout::left_to_right(egui::Align::Center)));
    crate::editor::property::icon_picker::button_clearable(&mut child, salt, icon, custom)
}
