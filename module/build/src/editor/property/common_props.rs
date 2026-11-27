//! The sections every widget's panel shares, drawn as FlutterFlow 7.2.44 draws them (evidence/parite/proprietes,
//! 03-column): Padding (Independent / Uniform, spacing token, reset, the T / L / R / B frame or the uniform slider) and
//! Alignment (X, Y, reset, the 3 × 3 grid). Measures in a 1600-wide window, the content from 1301 to 1577.

use crate::studio::{ACCENT, MUTED, TEXT};
use egui::{pos2, vec2, Align2, Color32, FontFamily, FontId, Rect, Sense, Stroke, StrokeKind, Ui};

/// The segmented switch's track and the open cell (the card's colour).
const TRACK: Color32 = Color32::from_rgb(0x1B, 0x1E, 0x22);
const EDGE: Color32 = Color32::from_rgb(0x2E, 0x33, 0x3A);
const GRID: Color32 = Color32::from_rgb(0x22, 0x27, 0x2C);
const HOVER: Color32 = Color32::from_rgb(0x1B, 0x1E, 0x22);
const VARIABLE: Color32 = Color32::from_rgb(0xF0, 0x9A, 0x6A);
/// The uniform slider runs to 24 (03-column/76-padding-uniforme-16: 16 two thirds along).
const UNIFORM_MAX: f32 = 24.0;

fn ff(size: f32) -> FontId { FontId::new(size, FontFamily::Name("flutterflow-icons".into())) }
fn lucide(size: f32) -> FontId { FontId::new(size, FontFamily::Name("lucide-light".into())) }

/// A 30 × 30 icon button centred at `center`, its hover behind it, its tooltip under it.
pub(crate) fn icon_button(ui: &mut Ui, center: egui::Pos2, glyph: char, font: FontId, id: egui::Id, tip: &str) -> egui::Response {
    let rect = Rect::from_center_size(center, vec2(28.0, 28.0));
    let response = ui.interact(rect, id, Sense::click());
    if response.hovered() { ui.painter().rect_filled(rect, 6, HOVER); }
    ui.painter().text(center, Align2::CENTER_CENTER, glyph, font, if response.hovered() { TEXT } else { MUTED });
    crate::editor::property::panel_tip(ui, &response, tip);
    response
}

/// The text field of the panel: 32 high, edged #2E333A, its text 11 in; `hint` while empty. Returns the text when it
/// was edited (the value is written as it is typed, an unreadable text leaves it).
pub(crate) fn value_field(ui: &mut Ui, rect: Rect, id: egui::Id, shown: &str, hint: &str, variable: bool) -> (egui::Response, Option<String>) {
    let edit_id = id.with("text");
    let focused = ui.memory(|m| m.has_focus(edit_id));
    ui.painter().rect_stroke(rect, 8, Stroke::new(1.0, if focused { ACCENT } else { EDGE }), StrokeKind::Inside);
    let mut text: String = if focused { ui.data(|d| d.get_temp(id)).unwrap_or_else(|| shown.to_string()) } else { shown.to_string() };
    let inner = Rect::from_min_max(pos2(rect.left() + 11.0, rect.top()), pos2(rect.right() - if variable { 30.0 } else { 10.0 }, rect.bottom()));
    let response = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center))).scope(|ui| {
        ui.visuals_mut().override_text_color = Some(TEXT);
        ui.add(egui::TextEdit::singleline(&mut text).id(edit_id).frame(false).margin(egui::Margin::ZERO).font(FontId::proportional(13.0))
            .desired_width(inner.width()).hint_text(egui::RichText::new(hint).color(MUTED).size(13.0)))
    }).inner;
    if variable { ui.painter().text(pos2(rect.right() - 16.0, rect.center().y), Align2::CENTER_CENTER, '\u{e986}', ff(14.0), VARIABLE); }
    let edited = response.changed().then(|| text.clone());
    if response.has_focus() { ui.data_mut(|d| d.insert_temp(id, text)); } else { ui.data_mut(|d| d.remove::<String>(id)); }
    (response, edited)
}

fn number(v: f32) -> String { crate::render::shaders::dart_double(v as f64) }

/// The Padding section's body (03-column/01-panneau-haut, 74…78): Independent / Uniform on a 80 × 24 track 9 under
/// the head, the copy button (once a side is set), the spacing token and the reset on the right; then the 130-high
/// frame with T / L / R / B and their handles, or the uniform slider and its field; « + Add Animated Padding » 8 under.
pub fn padding(ui: &mut Ui, salt: impl std::hash::Hash, p: &mut [f32; 4], tokens: &[(String, f32)]) {
    let id = ui.make_persistent_id(("common-padding", salt));
    // 9 under the head, 6 of them the section's.
    ui.add_space(3.0);
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::hover());
    let uniform = padding_bar(ui, id, row, row.left(), p, tokens);
    ui.add_space(4.0);
    if uniform {
        let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
        padding_uniform(ui, id, row, p);
    } else {
        let (frame, _) = ui.allocate_exact_size(vec2(ui.available_width(), 130.0), Sense::hover());
        padding_frame(ui, id, frame, p);
    }
    ui.add_space(8.0);
    // Its tooltip centred under it (03-column/62-hover-animated-padding).
    let button = fullapp_ui::control::add_animated(ui, "Add Animated Padding", false);
    crate::editor::property::panel_tip_wrapped(ui, button.id, button.rect, button.hovered(), "Only padding values set from variables can be animated", 400.0, false);
    ui.add_space(9.0);
}

/// The padding's bar on `row` (24 high): Independent / Uniform from `left`, the copy button (once a side is set), the
/// spacing token and the reset at the row's right. Whether Uniform is chosen (kept under `id`). A TextField's Content
/// Padding has it beside its label (69-textfield/08).
pub(crate) fn padding_bar(ui: &mut Ui, id: egui::Id, row: Rect, left: f32, p: &mut [f32; 4], tokens: &[(String, f32)]) -> bool {
    let mode_id = id.with("uniform");
    // A padding set the same on every side opens Uniform once it was chosen; Independent by default.
    let mut uniform = ui.data(|d| d.get_temp::<bool>(mode_id)).unwrap_or(false);
    let track = Rect::from_min_size(pos2(left, row.top()), vec2(80.0, 24.0));
    ui.painter().rect_filled(track, 6, TRACK);
    for (i, (glyph, tip, value)) in [('\u{e9df}', "Independent Padding", false), ('\u{e9dd}', "Uniform Padding", true)].into_iter().enumerate() {
        let cell = Rect::from_min_size(track.min + vec2(2.0 + 40.0 * i as f32, 2.0), vec2(36.0, 20.0));
        let response = ui.interact(cell, id.with(("mode", i)), Sense::click());
        let on = uniform == value;
        if on { ui.painter().rect_filled(cell, 5, crate::editor::left::CARD_FILL); }
        ui.painter().text(cell.center(), Align2::CENTER_CENTER, glyph, ff(15.0), if on || response.hovered() { TEXT } else { MUTED });
        // Its tooltip above it, once the pointer has rested 1.5 s (03-column/56, 57: none yet; 74: after the click).
        if response.hovered() && ui.input(|i| i.pointer.time_since_last_movement()) >= 1.5 {
            crate::editor::property::panel_tip_wrapped(ui, response.id, cell, true, tip, 270.0, true);
        } else if response.hovered() { ui.ctx().request_repaint_after(std::time::Duration::from_millis(100)); }
        if response.clicked() { uniform = value; }
    }
    if icon_button(ui, pos2(row.right() - 16.0, row.center().y), '\u{e148}', lucide(14.0), id.with("reset"), "Reset Padding").clicked() {
        *p = [0.0; 4];
        ui.data_mut(|d| d.remove::<String>(id.with("uniform-field")));
    }
    let token = icon_button(ui, pos2(row.right() - 46.0, row.center().y), '\u{e0f3}', lucide(14.0), id.with("token"), "Set from spacing design token");
    egui::Popup::menu(&token).show(|ui| {
        ui.label(egui::RichText::new("Spacing").strong());
        for (name, value) in tokens {
            if ui.button(format!("{name} · {}", number(*value))).clicked() { *p = [*value; 4]; ui.close(); }
        }
    });
    if p.iter().any(|v| *v != 0.0) && icon_button(ui, pos2(row.right() - 76.0, row.center().y), '\u{e09e}', lucide(14.0), id.with("copy"), "Copy").clicked() {
        ui.ctx().copy_text(format!("EdgeInsetsDirectional.fromSTEB({}, {}, {}, {})", number(p[0]), number(p[1]), number(p[2]), number(p[3])));
    }
    ui.data_mut(|d| d.insert_temp(mode_id, uniform));
    uniform
}

/// Uniform: the rail from 10 in to 13 before the 96-wide field (the Opacity's), grey until the value, on `row`.
pub(crate) fn padding_uniform(ui: &mut Ui, id: egui::Id, row: Rect, p: &mut [f32; 4]) {
    {
        let field = Rect::from_min_max(pos2(row.right() - 96.0, row.top()), pos2(row.right(), row.bottom()));
        // The rail from 9 in to 19 before the field, 2 high (#2F343B), the part done 4 high (03-column/76-padding-uniforme-16,
        // widgets/flutterflow/12-tabbar/08: 1310–1462, the knob at 1411 for 16).
        let track = Rect::from_min_max(pos2(row.left() + 9.0, row.center().y - 1.0), pos2(field.left() - 19.0, row.center().y + 1.0));
        let all = p[0];
        let slider = ui.interact(track.expand2(vec2(8.0, 10.0)), id.with("uniform-slider"), Sense::click_and_drag());
        if let Some(pos) = slider.interact_pointer_pos().filter(|_| slider.dragged() || slider.clicked()) {
            let v = (((pos.x - track.left()) / track.width()).clamp(0.0, 1.0) * UNIFORM_MAX).round();
            if v != all { *p = [v; 4]; }
        }
        let knob = track.left() + track.width() * (p[0] / UNIFORM_MAX).clamp(0.0, 1.0);
        ui.painter().rect_filled(track, 1, Color32::from_rgb(0x2F, 0x34, 0x3B));
        ui.painter().rect_filled(Rect::from_min_max(pos2(track.left(), track.center().y - 2.0), pos2(knob, track.center().y + 2.0)), 2, ACCENT);
        ui.painter().circle_filled(pos2(knob, track.center().y), 7.0, Color32::WHITE);
        slider.widget_info(|| egui::WidgetInfo::slider(true, p[0] as f64, "Uniform Padding"));
        let shown = if all == 0.0 { String::new() } else { number(all) };
        if let (_, Some(text)) = value_field(ui, field, id.with("uniform-field"), &shown, "", true) {
            let v = text.trim().parse::<f32>().ok().filter(|v| v.is_finite()).map(|v| v.clamp(0.0, 999.0)).unwrap_or(0.0);
            *p = [v; 4];
        }
    }
}

/// Independent: the 130-high `frame` with T / L / R / B and their handles.
pub(crate) fn padding_frame(ui: &mut Ui, id: egui::Id, frame: Rect, p: &mut [f32; 4]) {
    {
        ui.painter().rect_stroke(frame, 8, Stroke::new(1.0, EDGE), StrokeKind::Inside);
        // The handles: a double line on each edge.
        let handle = Color32::from_rgb(0x90, 0x99, 0xA3);
        for (c, horizontal) in [(frame.center_top() + vec2(0.0, 7.0), true), (frame.center_bottom() - vec2(0.0, 7.0), true), (frame.left_center() + vec2(7.0, 0.0), false), (frame.right_center() - vec2(7.0, 0.0), false)] {
            for d in [-1.5f32, 1.5] {
                let (a, b) = if horizontal { (c + vec2(-6.0, d), c + vec2(6.0, d)) } else { (c + vec2(d, -6.0), c + vec2(d, 6.0)) };
                ui.painter().line_segment([a, b], Stroke::new(1.0, handle.gamma_multiply(if d < 0.0 { 1.0 } else { 0.6 })));
            }
        }
        let [l, t, r, b] = p;
        for (center, value, hint) in [(frame.center_top() + vec2(0.0, 33.0), t, "T"), (frame.left_center() + vec2(41.0, 0.0), l, "L"),
            (frame.right_center() - vec2(41.0, 0.0), r, "R"), (frame.center_bottom() - vec2(0.0, 32.0), b, "B")] {
            let cell = Rect::from_center_size(center, vec2(56.0, 24.0));
            let cell_id = id.with(("side", hint));
            let edit_id = cell_id.with("text");
            let focused = ui.memory(|m| m.has_focus(edit_id));
            let mut text: String = if focused { ui.data(|d| d.get_temp(cell_id)).unwrap_or_default() } else if *value == 0.0 { String::new() } else { number(*value) };
            let response = ui.new_child(egui::UiBuilder::new().max_rect(cell)).scope(|ui| {
                ui.visuals_mut().override_text_color = Some(TEXT);
                ui.add_sized(cell.size(), egui::TextEdit::singleline(&mut text).id(edit_id).frame(false).margin(egui::Margin::ZERO).horizontal_align(egui::Align::Center).vertical_align(egui::Align::Center)
                    .font(FontId::proportional(13.0)).hint_text(egui::RichText::new(hint).font(FontId::new(13.0, crate::render::bold_family())).color(Color32::from_rgb(0x8A, 0x94, 0x9C))))
            }).inner;
            if response.changed() { *value = text.trim().parse::<f32>().ok().filter(|v| v.is_finite()).map(|v| v.clamp(0.0, 999.0)).unwrap_or(0.0); }
            if response.has_focus() { ui.data_mut(|d| d.insert_temp(cell_id, text)); } else { ui.data_mut(|d| d.remove::<String>(cell_id)); }
        }
    }
}

/// The Alignment section's body (03-column/01-panneau-haut, 79…81): « X ⚙ » 13 under the head, its field 169 × 32,
/// « Y ⚙ » and its field; the reset on the X row's right; the 95 × 95 grid of 9 points beside the fields; « + Add
/// Animated Alignment » 8 under. Unset, the fields are empty; a point sets both (top left: -1.0, -1.0).
pub fn alignment(ui: &mut Ui, salt: impl std::hash::Hash, value: &mut Option<(f32, f32)>) {
    let id = ui.make_persistent_id(("common-alignment", salt));
    ui.add_space(-1.0);
    let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), 122.0), Sense::hover());
    alignment_area(ui, id, area, value);
    ui.add_space(8.0);
    // Its tooltip centred under it (03-column/62-hover-animated-padding).
    let button = fullapp_ui::control::add_animated(ui, "Add Animated Alignment", false);
    crate::editor::property::panel_tip_wrapped(ui, button.id, button.rect, button.hovered(), "Only alignment values set from variables can be animated", 400.0, false);
    ui.add_space(9.0);
}

/// The X / Y fields, the reset and the grid of an alignment in `area` (122 high: X's line 13 under its top, the
/// fields and the grid 27 under it), as the Alignment section draws them; a Container's Child Alignment and a Stack's
/// Default Child Alignment too (crate::editor::property::layout_props).
pub(crate) fn alignment_area(ui: &mut Ui, id: egui::Id, area: Rect, value: &mut Option<(f32, f32)>) {
    let top = area.top();
    let left = area.left();
    let field_w = 169.0;
    let grid = Rect::from_min_size(pos2(area.right() - 95.0, top + 27.0), vec2(95.0, 95.0));
    // X / Y rows: the label (13) and its ⚙, then the field.
    for (i, axis) in ["X", "Y"].into_iter().enumerate() {
        let label_y = top + 13.0 + 63.0 * i as f32;
        let text = ui.painter().text(pos2(left, label_y), Align2::LEFT_CENTER, axis, FontId::proportional(crate::editor::property::ROW_LABEL), MUTED);
        ui.painter().text(pos2(text.right() + 9.0, label_y), Align2::CENTER_CENTER, '\u{e986}', ff(13.0), VARIABLE);
        let field = Rect::from_min_size(pos2(left, top + 27.0 + 63.0 * i as f32), vec2(field_w, 32.0));
        let shown = value.map(|(x, y)| format!("{:.1}", if i == 0 { x } else { y })).unwrap_or_default();
        if let (_, Some(text)) = value_field(ui, field, id.with(axis), &shown, "", false) {
            match text.trim().parse::<f32>() {
                Ok(v) if v.is_finite() => {
                    let (mut x, mut y) = value.unwrap_or((0.0, 0.0));
                    if i == 0 { x = v.clamp(-1.0, 1.0) } else { y = v.clamp(-1.0, 1.0) }
                    *value = Some((x, y));
                }
                _ if text.trim().is_empty() => *value = None,
                _ => {}
            }
        }
    }
    if icon_button(ui, pos2(area.right() - 12.0, top + 16.0), '\u{e148}', lucide(14.0), id.with("reset"), "Reset Alignment").clicked() {
        *value = None;
        ui.data_mut(|d| { d.remove::<String>(id.with("X")); d.remove::<String>(id.with("Y")); });
    }
    ui.painter().rect_filled(grid, 8, GRID);
    for dy in -1i8..=1 {
        for dx in -1i8..=1 {
            let c = grid.center() + vec2(dx as f32 * 29.0, dy as f32 * 29.0);
            let hit = Rect::from_center_size(c, vec2(26.0, 26.0));
            let response = ui.interact(hit, id.with(("point", dx, dy)), Sense::click());
            let on = *value == Some((dx as f32, dy as f32));
            // The chosen point: an accent bar 12 × 4 (79-alignement-haut-gauche); hovered: a dark square and a white
            // point (64-hover-alignment-grille).
            if on {
                ui.painter().rect_filled(Rect::from_center_size(c, vec2(12.0, 4.0)), 2, ACCENT);
            } else if response.hovered() {
                ui.painter().rect_filled(hit.shrink(1.0), 5, crate::editor::left::CARD_FILL);
                ui.painter().circle_filled(c, 2.0, TEXT);
            } else {
                ui.painter().circle_filled(c, 1.5, MUTED.gamma_multiply(0.6));
            }
            if response.clicked() { *value = Some((dx as f32, dy as f32)); }
        }
    }
}

/// A widget's alignment in its spec (`align_self`: "x,y"); None while unset.
pub fn align_self(p: &crate::core::model::WidgetProps) -> Option<(f32, f32)> {
    p.spec.get("align_self").and_then(|v| v.split_once(',')).and_then(|(x, y)| Some((x.trim().parse().ok()?, y.trim().parse().ok()?)))
}

pub fn set_align_self(p: &mut crate::core::model::WidgetProps, value: Option<(f32, f32)>) {
    if align_self(p) == value && value.is_some() == p.spec.contains_key("align_self") { return; }
    match value {
        Some((x, y)) => { p.spec.insert("align_self".into(), format!("{x},{y}")); }
        None => { p.spec.remove("align_self"); }
    }
}

/// The Value Key section's body (03-column/82-value-key-ouvert): a field 9 under the head ending 29 before the
/// content's edge, « Unset » while empty, its ⚙ beside it.
pub fn value_key(ui: &mut Ui, salt: impl std::hash::Hash, key: &mut String) {
    let id = ui.make_persistent_id(("common-value-key", salt));
    ui.add_space(3.0);
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
    let field = Rect::from_min_max(row.min, pos2(row.right() - 29.0, row.bottom()));
    let shown = key.clone();
    if let (_, Some(text)) = value_field(ui, field, id, &shown, "Unset", false) { *key = text; }
    ui.painter().text(pos2(row.right() - 11.0, row.center().y), Align2::CENTER_CENTER, '\u{e986}', ff(14.0), VARIABLE);
    ui.add_space(11.0);
}
