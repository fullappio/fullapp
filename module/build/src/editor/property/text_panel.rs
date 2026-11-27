//! The Text widget's panel as FlutterFlow 7.2.44 draws it (evidence/parite/proprietes/flutterflow/05-text): the Text
//! field above Visibility, then Text Properties (Theme Text Style, Font Family, Font Weight | Styling, Font Size |
//! Text Color, Line Height | Letter Spacing, Text Align | Max Lines, Shadows, Auto Size, Text Overflow Replacement,
//! Selectable), Gradient and Animate Changes, with their lists. Measured on the captures (1600 × 1000): content
//! from x = 1301 to 1577, two columns of 132 twelve apart, fields 32 high.

use crate::core::bindings::{Bindings, Choice};
use crate::core::model::{ColorRef, Kind, TextAlignment, TextOverflowMode, Theme, VarType, WidgetProps};
use fullapp_ui::control::{icon, lucide, regular, semibold};
use egui::{pos2, vec2, Align2, Color32, FontId, Id, Pos2, Rect, Sense, Stroke, StrokeKind, Ui};

/// Labels and values (#919AA4 / #F3F5F7, 13).
const MUTED: Color32 = fullapp_ui::control::MUTED;
const TEXT: Color32 = fullapp_ui::control::TEXT;
/// A field's edge (#2E333A), a dropdown's darker fill (#121415), a segmented bar's fill (#1B1E22, #23282E).
const EDGE: Color32 = Color32::from_rgb(0x2E, 0x33, 0x3A);
pub(crate) const DARK: Color32 = Color32::from_rgb(0x12, 0x14, 0x15);
const BAR: Color32 = Color32::from_rgb(0x1B, 0x1E, 0x22);
const ALIGN_BAR: Color32 = Color32::from_rgb(0x23, 0x28, 0x2E);
const ALIGN_ON: Color32 = Color32::from_rgb(0x36, 0x3B, 0x42);
/// The focused field's two edges (#6054F0 outside, #3A367C inside).
const FOCUS: Color32 = Color32::from_rgb(0x60, 0x54, 0xF0);
const FOCUS_IN: Color32 = Color32::from_rgb(0x3A, 0x36, 0x7C);
/// Lists: the panel's fill, a thin edge, the current row lit.
const POPUP: Color32 = Color32::from_rgb(0x15, 0x18, 0x1A);
const POPUP_EDGE: Color32 = Color32::from_rgb(0x24, 0x27, 0x2C);
const LIT: Color32 = Color32::from_rgb(0x24, 0x28, 0x2D);
/// The section separators (#23272D).
const RULE: Color32 = Color32::from_rgb(0x23, 0x27, 0x2D);
/// The ⚙ « Set from Variable » orange.
const COLUMN: f32 = 132.0;
const GAP: f32 = 12.0;
pub(crate) const FIELD: f32 = 32.0;

fn font() -> FontId { regular(13.0) }

/// A label at `x`, its text's top at `top` (ink of the capitals 3 lower).
pub(crate) fn label(ui: &Ui, x: f32, top: f32, s: &str) -> Rect {
    ui.painter().text(pos2(x, top), Align2::LEFT_TOP, s, font(), MUTED)
}

/// A field's frame: its edge, the accent's two when focused; `fill` inside.
pub fn frame(ui: &Ui, r: Rect, fill: Color32, focused: bool) {
    let p = ui.painter();
    p.rect(r, 8, fill, Stroke::new(1.0, if focused { FOCUS } else { EDGE }), StrokeKind::Inside);
    if focused { p.rect_stroke(r.shrink(1.0), 7, Stroke::new(1.0, FOCUS_IN), StrokeKind::Inside); }
}

/// A one-line text field in `r` (10 in), its hint shown while empty; its response.
pub fn line(ui: &mut Ui, r: Rect, id: Id, text: &mut String, hint: &str) -> egui::Response {
    let focused = ui.memory(|m| m.has_focus(id));
    frame(ui, r, Color32::TRANSPARENT, focused);
    let inner = Rect::from_min_max(pos2(r.left() + 10.0, r.top() + 1.0), pos2(r.right() - 8.0, r.bottom() - 1.0));
    ui.put(inner, egui::TextEdit::singleline(text).id(id).frame(false).font(font()).text_color(TEXT).margin(egui::Margin::ZERO)
        .vertical_align(egui::Align::Center).hint_text(egui::RichText::new(hint).font(font()).color(MUTED)))
}

/// A number field: its text kept while typed, the value written when it parses (empty: None).
pub(crate) fn number(ui: &mut Ui, r: Rect, id: Id, value: Option<f32>) -> Option<Option<f32>> {
    let shown = value.map(crate::export::codegen::dart_f32).unwrap_or_default();
    let key = id.with("draft");
    let mut text = ui.data(|d| d.get_temp::<String>(key)).unwrap_or_else(|| shown.clone());
    let resp = line(ui, r, id, &mut text, "");
    let mut out = None;
    if resp.changed() {
        let t = text.trim();
        if t.is_empty() { out = Some(None); } else if let Ok(v) = t.parse::<f32>() { if v.is_finite() { out = Some(Some(v)); } }
    }
    if resp.has_focus() { ui.data_mut(|d| d.insert_temp(key, text)); } else { ui.data_mut(|d| d.remove::<String>(key)); }
    out
}

/// A dropdown's box: `shown`, the chevron; with the list open, its edge lit and the text editable (the list filters
/// on it) with × at the end, as the original's searchable dropdowns.
pub(crate) fn select(ui: &mut Ui, r: Rect, id: Id, fill: Color32, shown: &str) -> (egui::Response, bool) {
    let open = ui.data(|d| d.get_temp::<bool>(id.with("open"))).unwrap_or(false);
    let resp = ui.interact(r, id, Sense::click());
    frame(ui, r, fill, open);
    if open {
        // A list's text 1 above the box's middle (05-text/03: « 600 - Semi Bold »).
        ui.painter().text(pos2(r.left() + 10.0, r.center().y - 1.0), Align2::LEFT_CENTER, shown, font(), TEXT);
        // The caret at the end of the text, then × (35-overflow-liste: « Unspecified| ×»).
        let w = ui.painter().layout_no_wrap(shown.to_string(), font(), TEXT).size().x;
        ui.painter().vline(r.left() + 10.5 + w, (r.center().y - 9.0)..=(r.center().y + 7.0), Stroke::new(1.0, TEXT));
        ui.painter().text(pos2(r.right() - 14.0, r.center().y), Align2::CENTER_CENTER, icon::X.to_string(), lucide(13.0), MUTED);
    } else {
        ui.painter().with_clip_rect(r.shrink2(vec2(10.0, 0.0))).text(pos2(r.left() + 10.0, r.center().y - 1.0), Align2::LEFT_CENTER, shown, font(), TEXT);
        ui.painter().text(pos2(r.right() - 16.0, r.center().y + 0.5), Align2::CENTER_CENTER, icon::CHEVRON_DOWN.to_string(), lucide(13.0), MUTED);
    }
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if resp.clicked() { ui.data_mut(|d| d.insert_temp(id.with("open"), !open)); }
    let clicked = resp.clicked();
    (resp, open || clicked)
}

/// A list under (or, without room, over) its box: 30-high rows, the current one ticked; the row picked.
pub(crate) fn list(ui: &mut Ui, id: Id, anchor: Rect, width: f32, rows: &[String], current: Option<usize>, visible: usize) -> Option<usize> {
    let open_id = id.with("open");
    if !ui.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false) { return None; }
    let shown = rows.len().min(visible) as f32;
    // Longer than `visible`: half a row more shows (56-mouseregion/05: 8 rows and a half).
    let h = shown * 30.0 + 8.0 + if rows.len() > visible { 10.0 } else { 0.0 };
    let screen = ui.ctx().content_rect();
    // The room asked under the box (the form widgets' lists: 300, crate::editor::property::form_kit::select), else the list's own.
    let room = ui.data(|d| d.get_temp::<f32>(Id::new("list_room_under"))).unwrap_or(h);
    let below = anchor.bottom() + 4.0 + room < screen.bottom() - 30.0;
    // 4 under the box (55-timer/07, 58-tooltip/08), its rows where they were.
    let top = if below { anchor.bottom() + 4.0 } else { anchor.top() - 5.0 - h };
    let rect = Rect::from_min_size(pos2(anchor.left(), top), vec2(width, h));
    let mut picked = None;
    egui::Area::new(id.with("list")).order(egui::Order::Foreground).fixed_pos(rect.min).show(ui.ctx(), |ui| {
        ui.allocate_rect(rect, Sense::click());
        ui.painter().rect(rect, 8, POPUP, Stroke::new(1.0, POPUP_EDGE), StrokeKind::Inside);
        let inner = Rect::from_min_max(rect.min + vec2(1.0, if below { 5.0 } else { 4.0 }), rect.max - vec2(1.0, if below { 3.0 } else { 4.0 }));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::top_down(egui::Align::Min)));
        child.set_clip_rect(inner);
        egui::ScrollArea::vertical().id_salt(id.with("scroll")).max_height(inner.height()).auto_shrink([false, false]).show(&mut child, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            for (i, row) in rows.iter().enumerate() {
                let (r, resp) = ui.allocate_exact_size(vec2(inner.width(), 30.0), Sense::click());
                if resp.hovered() { ui.painter().rect_filled(r.shrink2(vec2(4.0, 0.0)), 6, LIT); }
                ui.painter().text(pos2(r.left() + 16.0, r.center().y), Align2::LEFT_CENTER, row, font(), TEXT);
                if Some(i) == current { ui.painter().text(pos2(r.right() - 23.0, r.center().y), Align2::CENTER_CENTER, icon::CHECK.to_string(), lucide(14.0), TEXT); }
                if resp.clicked() { picked = Some(i); }
            }
        });
    });
    let pointer = ui.input(|i| i.pointer.interact_pos());
    let outside = ui.input(|i| i.pointer.any_pressed()) && pointer.is_some_and(|p| !rect.contains(p) && !anchor.contains(p));
    if picked.is_some() || outside || ui.input(|i| i.key_pressed(egui::Key::Escape)) { ui.data_mut(|d| d.insert_temp(open_id, false)); }
    picked
}

/// A label's ⚙ « Set from Variable » just after it.
#[allow(clippy::too_many_arguments)]
pub(crate) fn variable(ui: &mut Ui, after: Rect, name: &str, id: u64, key: &'static str, ty: VarType, bindings: &mut Bindings, choices: &[Choice]) {
    let at = Rect::from_center_size(pos2(after.right() + 13.0, after.center().y), vec2(20.0, 20.0));
    crate::core::bindings::variable_button_at(ui, at, name, id, key, ty, bindings, choices);
}

/// The field shown instead of a value set from a variable: the variable's chip.
pub(crate) fn bound_chip(ui: &mut Ui, r: Rect, salt: (u64, &str), bindings: &mut Bindings, key: &str) -> bool {
    let Some(b) = bindings.get(key).cloned() else { return false };
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let chip = crate::core::bindings::chip(&mut child, salt, crate::core::bindings::type_glyph(b.ty.unwrap_or(VarType::String), false), &crate::core::bindings::describe(&b), false);
    if chip.removed { bindings.remove(key); }
    true
}

/// The Text field above Visibility (05-text/01: « Text ⚙ », a field 32 high, « Type something... » while empty):
/// its label 17 under the top, the field 34, the rule 11 under it.
pub fn text_row(ui: &mut Ui, id: u64, p: &mut WidgetProps, bindings: &mut Bindings, choices: &[Choice]) {
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(w, 60.0), Sense::hover());
    // Drawn in a child: a field put in it moves only its cursor.
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r));
    let ui = &mut child;
    let l = label(ui, r.left(), r.top() + 8.0, "Text");
    variable(ui, l, "Text", id, "text", VarType::String, bindings, choices);
    let field = Rect::from_min_size(pos2(r.left(), r.top() + 24.0), vec2(w, FIELD));
    if !bound_chip(ui, field, (id, "text"), bindings, "text") {
        if crate::editor::code::custom::decode(p.text()).is_some() {
            frame(ui, field, Color32::TRANSPARENT, false);
        } else {
            let mut text = p.text().clone();
            if line(ui, field, Id::new(("text-widget-text", id)), &mut text, "Type something...").changed() { *p.text_mut() = text; }
        }
    }
    ui.painter().hline(r.left() - 12.0..=r.right() + 12.0, r.bottom() - 0.5, Stroke::new(1.0, RULE));
}

/// The style's weight and size as the list says them: « Semi Bold, 28.0px ».
pub(crate) fn summary(theme: &Theme, name: &str) -> String {
    theme.styles.iter().find(|s| s.name == name).map(|s| format!("{}, {:.1}px", if s.bold { "Semi Bold" } else { "Normal" }, s.size)).unwrap_or_default()
}

/// The square of a style's colour (Label styles: Secondary Text).
pub(crate) fn swatch(theme: &Theme, name: &str) -> Color32 {
    // widgets/flutterflow/23-text/03: Body Medium's square is Primary Text (#14181B) as the titles'.
    let c = theme.color(if name.starts_with("Label") { "Secondary Text" } else { "Primary Text" }, false);
    crate::render::c32(c)
}

pub(crate) fn style_square(ui: &Ui, center: Pos2, color: Color32) {
    // 12 wide, its edge #2E333A (23-text/03: x 1312 to 1323).
    let r = Rect::from_min_size(pos2((center.x - 6.0).round(), (center.y - 6.0).round()), vec2(12.0, 12.0));
    ui.painter().rect(r, 2, color, Stroke::new(1.0, EDGE), StrokeKind::Inside);
}

/// Theme Text Style: the style's square, its name in bold, its weight and size; its list over the box, wider (19).
pub(crate) fn theme_style(ui: &mut Ui, r: Rect, id: u64, p: &mut WidgetProps, theme: &Theme) {
    let lid = Id::new(("text-theme-style", id));
    let open = ui.data(|d| d.get_temp::<bool>(lid.with("open"))).unwrap_or(false);
    let resp = ui.interact(r, lid, Sense::click());
    frame(ui, r, Color32::TRANSPARENT, false);
    let name = p.style().clone();
    style_square(ui, pos2(r.left() + 16.5, r.center().y), swatch(theme, &name));
    // The name in the style's own weight (widgets/flutterflow/23-text/03: « Body Medium » regular, « Title Small »
    // semibold).
    let heavy = theme.styles.iter().find(|s| s.name == name).is_none_or(|s| s.bold);
    ui.painter().text(pos2(r.left() + 30.0, r.center().y - 1.0), Align2::LEFT_CENTER, &name, if heavy { semibold(13.0) } else { regular(13.0) }, TEXT);
    ui.painter().text(pos2(r.right() - 30.0, r.center().y - 1.0), Align2::RIGHT_CENTER, summary(theme, &name), regular(12.0), MUTED);
    ui.painter().text(pos2(r.right() - 16.0, r.center().y + 0.5), Align2::CENTER_CENTER, icon::CHEVRON_DOWN.to_string(), lucide(13.0), MUTED);
    if resp.clicked() { ui.data_mut(|d| d.insert_temp(lid.with("open"), !open)); }
    if !(open || resp.clicked()) { return; }
    let rows = theme.styles.len().min(11) as f32;
    let h = rows * 32.0 + 10.0;
    let rect = Rect::from_min_size(pos2(r.left() - 23.0, r.top() - 10.0 - h), vec2(r.width() + 22.0, h));
    let mut picked = None;
    egui::Area::new(lid.with("list")).order(egui::Order::Foreground).fixed_pos(rect.min).show(ui.ctx(), |ui| {
        ui.allocate_rect(rect, Sense::click());
        ui.painter().rect(rect, 8, POPUP, Stroke::new(1.0, EDGE), StrokeKind::Inside);
        let inner = rect.shrink2(vec2(5.0, 5.0));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::top_down(egui::Align::Min)));
        child.set_clip_rect(inner);
        egui::ScrollArea::vertical().id_salt(lid.with("scroll")).max_height(inner.height()).auto_shrink([false, false]).show(&mut child, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            for s in &theme.styles {
                let (row, rr) = ui.allocate_exact_size(vec2(inner.width(), 32.0), Sense::click());
                let on = s.name == name;
                if on || rr.hovered() { ui.painter().rect_filled(row.shrink2(vec2(0.0, 1.0)), 6, LIT); }
                style_square(ui, pos2(row.left() + 15.5, row.center().y), swatch(theme, &s.name));
                ui.painter().text(pos2(row.left() + 33.0, row.center().y), Align2::LEFT_CENTER, &s.name, font(), TEXT);
                ui.painter().text(pos2(row.right() - if on { 29.0 } else { 8.0 }, row.center().y), Align2::RIGHT_CENTER, summary(theme, &s.name), regular(12.0), MUTED);
                if on { ui.painter().text(pos2(row.right() - 18.0, row.center().y), Align2::CENTER_CENTER, icon::CHECK.to_string(), lucide(14.0), TEXT); }
                if rr.clicked() { picked = Some(s.name.clone()); }
            }
        });
    });
    let pointer = ui.input(|i| i.pointer.interact_pos());
    let outside = ui.input(|i| i.pointer.any_pressed()) && pointer.is_some_and(|q| !rect.contains(q) && !r.contains(q));
    if let Some(s) = picked { *p.style_mut() = s; }
    if picked_or(outside, ui) { ui.data_mut(|d| d.insert_temp(lid.with("open"), false)); }
    if ui.data(|d| d.get_temp::<bool>(lid.with("open"))).unwrap_or(false) && p.style() != &name { ui.data_mut(|d| d.insert_temp(lid.with("open"), false)); }
}

pub(crate) fn picked_or(outside: bool, ui: &Ui) -> bool { outside || ui.input(|i| i.key_pressed(egui::Key::Escape)) }

/// Font Weight: « 600 - Semi Bold » (the style's weight while unset), its list of 100 to 900 (21).
const WEIGHTS: [(u16, &str); 9] = [(100, "Thin"), (200, "Extra Light"), (300, "Light"), (400, "Normal"), (500, "Medium"), (600, "Semi Bold"), (700, "Bold"), (800, "Extra Bold"), (900, "Black")];

pub(crate) fn weight_label(w: u16) -> String {
    WEIGHTS.iter().find(|(v, _)| *v == w).map(|(v, n)| format!("{v} - {n}")).unwrap_or_else(|| w.to_string())
}

pub(crate) fn font_weight(ui: &mut Ui, r: Rect, id: u64, p: &mut WidgetProps, theme: &Theme) {
    let theme_weight = if theme.styles.iter().find(|s| s.name == *p.style()).is_some_and(|s| s.bold) { 600 } else { 400 };
    let set = p.button().font_weight;
    let shown = if p.bold() { 600 } else if matches!(set, 0 | 400) { theme_weight } else { set };
    let lid = Id::new(("text-font-weight", id));
    select(ui, r, lid, DARK, &weight_label(shown));
    let rows: Vec<String> = WEIGHTS.iter().map(|(w, _)| weight_label(*w)).collect();
    if let Some(i) = list(ui, lid, r, r.width() + 2.0, &rows, WEIGHTS.iter().position(|(w, _)| *w == shown), 8) {
        let w = WEIGHTS[i].0;
        if w != shown {
            if p.bold() { *p.bold_mut() = false; }
            p.button_mut().font_weight = w;
        }
    }
}

/// Styling: italic, underline, strikethrough in a bar (22-24: « Italic », « Underline », « Strikethrough »).
pub(crate) fn styling(ui: &mut Ui, r: Rect, id: u64, p: &mut WidgetProps) {
    ui.painter().rect(r, 8, BAR, Stroke::NONE, StrokeKind::Inside);
    let (mut italic, mut underline, mut strike) = (p.italic(), p.underline(), p.button().strikethrough);
    let w = r.width() / 3.0;
    for (i, (glyph, tip, value)) in [('\u{e0fb}', "Italic", &mut italic), ('\u{e19a}', "Underline", &mut underline), ('\u{e177}', "Strikethrough", &mut strike)].into_iter().enumerate() {
        let cell = Rect::from_min_size(pos2(r.left() + w * i as f32, r.top()), vec2(w, r.height())).shrink(3.0);
        let resp = ui.interact(cell, Id::new(("text-styling", id, i)), Sense::click());
        if *value { ui.painter().rect_filled(cell, 6, ALIGN_ON); }
        ui.painter().text(cell.center(), Align2::CENTER_CENTER, glyph.to_string(), FontId::new(15.0, egui::FontFamily::Name("lucide-light".into())), if *value || resp.hovered() { TEXT } else { MUTED });
        if resp.hovered() { tip_under(ui, cell, tip); }
        if resp.clicked() { *value = !*value; }
    }
    if italic != p.italic() { *p.italic_mut() = italic; }
    if underline != p.underline() { *p.underline_mut() = underline; }
    if strike != p.button().strikethrough { p.button_mut().strikethrough = strike; }
}

/// A tooltip under a small control, centred on it (22: « Italic » under its icon).
pub(crate) fn tip_under(ui: &Ui, anchor: Rect, tip: &str) { tip_below(ui, anchor, tip, 6.0) }

/// The same `dy` under the control (the align bar's: 14, the gradient's icons: 16).
pub(crate) fn tip_below(ui: &Ui, anchor: Rect, tip: &str, dy: f32) {
    let hovered_for = ui.ctx().data_mut(|d| {
        let key = Id::new(("text-panel-tip", tip));
        let t = d.get_temp::<u32>(key).unwrap_or(0) + 1;
        d.insert_temp(key, t);
        t
    });
    if hovered_for < 20 { ui.ctx().request_repaint(); return; }
    fullapp_ui::control::tooltip_at(ui.ctx(), pos2(anchor.center().x, anchor.bottom() + dy), Align2::CENTER_TOP, ("text-panel-tip", tip), tip);
}

/// Text Align: left, centre, right, justify (26-29: « Align Left », « Align Center », « Align Right », « Justify »).
pub(crate) fn text_align(ui: &mut Ui, r: Rect, id: u64, p: &mut WidgetProps) {
    ui.painter().rect(r, 8, ALIGN_BAR, Stroke::NONE, StrokeKind::Inside);
    let w = r.width() / 4.0;
    for (i, (a, glyph, tip)) in [(TextAlignment::Start, '\u{e185}', "Align Left"), (TextAlignment::Center, '\u{e182}', "Align Center"), (TextAlignment::End, '\u{e183}', "Align Right"), (TextAlignment::Justify, '\u{e184}', "Justify")].into_iter().enumerate() {
        let cell = Rect::from_min_size(pos2(r.left() + w * i as f32, r.top()), vec2(w, r.height())).shrink(3.0);
        let resp = ui.interact(cell, Id::new(("text-align", id, i)), Sense::click());
        let on = p.text_align() == a && p.spec.contains_key("text_align_set");
        if on { ui.painter().rect_filled(cell, 6, ALIGN_ON); }
        ui.painter().text(cell.center(), Align2::CENTER_CENTER, glyph.to_string(), FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), if on || resp.hovered() { TEXT } else { MUTED });
        if resp.hovered() { tip_below(ui, cell, tip, 14.0); }
        if resp.clicked() {
            *p.text_align_mut() = a;
            p.spec.insert("text_align_set".into(), "true".into());
        }
    }
}

/// A switch row: its label at `x`, the 30 × 18 switch at the column's end; greyed and inert when `enabled` is false
/// (Animate Changes under a gradient or Auto Size, 32 and 36).
pub(crate) fn switch(ui: &mut Ui, r: Rect, salt: (u64, &str), name: &str, on: &mut bool, enabled: bool) -> bool {
    ui.painter().text(pos2(r.left(), r.center().y), Align2::LEFT_CENTER, name, font(), MUTED);
    let s = Rect::from_min_size(pos2(r.right() - 30.0, r.center().y - 9.0), vec2(30.0, 18.0));
    let resp = ui.interact(s.expand(3.0), Id::new(("text-switch", salt)), if enabled { Sense::click() } else { Sense::hover() });
    paint_switch(ui, s, *on, enabled);
    if enabled && resp.clicked() { *on = !*on; return true; }
    false
}

pub(crate) fn paint_switch(ui: &Ui, s: Rect, on: bool, enabled: bool) {
    let p = ui.painter();
    let track = if !enabled { Color32::from_rgb(0x2C, 0x30, 0x35) } else if on { Color32::from_rgb(0x4B, 0x39, 0xEF) } else { Color32::from_rgb(0x30, 0x34, 0x39) };
    p.rect_filled(s, 9, track);
    let knob = if on { pos2(s.right() - 9.0, s.center().y) } else { pos2(s.left() + 9.0, s.center().y) };
    p.circle_filled(knob, 7.0, if enabled { Color32::WHITE } else { Color32::from_rgb(0x6B, 0x70, 0x76) });
}

/// The heights the section takes: its rows depend on the switches (Auto Size, Gradient) and the shadows.
pub(crate) fn shadow_card_height() -> f32 { 191.0 }

/// Text Properties (03-panneau-milieu-2, 05-panneau-bas): the rows, their lists and the switches under them.
pub fn properties(ui: &mut Ui, ctx: &mut crate::widget::ui::panel::PanelCtx) {
    let (id, theme, choices) = (ctx.id, ctx.theme, ctx.choices);
    let bindings = &mut *ctx.bindings;
    let p = &mut *ctx.props;
    let gradient = p.text_gradient().is_some();
    let x = ui.max_rect().left();
    let w = ui.available_width();
    let right = x + COLUMN + GAP;
    let shadows = p.button().text_shadows.len() as f32;
    // From the first field's top: rows 63 or 64 apart (the captures' own rounding), the align row at 321, Shadows'
    // title at 371, its cards (191 each, 10 between) then Add Shadow, Auto Size 47 under the button.
    let start = ui.cursor().top();
    let t = start + 26.0;
    let shadows_top = t + 397.0;
    let add_top = shadows_top + shadows * (shadow_card_height() + 9.0);
    let mut y = add_top + FIELD;
    let auto = !gradient && p.auto_size();
    if !gradient { y += 15.0 + 18.0; }
    if auto { y += 63.0 + 1.0; }
    // Without Auto Size (under a gradient: 36) the label sits 7 closer.
    let overflow_label = y + if gradient { 12.0 } else { 19.0 };
    let overflow_field = overflow_label + 18.0;
    let selectable = overflow_field + FIELD + 18.0;
    let end = selectable + 18.0 + 11.0;
    let (area, _) = ui.allocate_exact_size(vec2(w, end - start), Sense::hover());
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area));
    let ui = &mut child;

    // Theme Text Style
    label(ui, x, t - 22.0, "Theme Text Style");
    theme_style(ui, Rect::from_min_size(pos2(x, t), vec2(w, FIELD)), id, p, theme);
    // Font Family
    let ff = t + 63.0;
    label(ui, x, ff - 22.0, "Font Family");
    font_family(ui, Rect::from_min_size(pos2(x, ff), vec2(w, FIELD)), id, p, theme);
    // Font Weight | Styling
    let fw = t + 127.0;
    label(ui, x, fw - 22.0, "Font Weight");
    label(ui, x + 168.0, fw - 21.0, "Styling");
    font_weight(ui, Rect::from_min_size(pos2(x, fw), vec2(154.0, FIELD)), id, p, theme);
    styling(ui, Rect::from_min_size(pos2(x + 168.0, fw), vec2(w - 168.0, FIELD)), id, p);
    // Font Size ⚙ | Text Color ⚙
    let fs = t + 191.0;
    let l = label(ui, x, fs - 22.0, "Font Size");
    variable(ui, l, "Font Size", id, "font_size", VarType::Double, bindings, choices);
    let l = label(ui, right, fs - 22.0, "Text Color");
    variable(ui, l, "Text Color", id, "color", VarType::Color, bindings, choices);
    let size_r = Rect::from_min_size(pos2(x, fs), vec2(COLUMN, FIELD));
    if !bound_chip(ui, size_r, (id, "font_size"), bindings, "font_size") {
        let style_size = theme.styles.iter().find(|s| s.name == *p.style()).map(|s| s.size).unwrap_or(14.0);
        let shown = if p.font_size() > 0.0 { p.font_size() } else { style_size };
        if let Some(v) = number(ui, size_r, Id::new(("text-font-size", id)), Some(shown)) {
            *p.font_size_mut() = v.filter(|v| *v > 0.0 && *v != style_size).unwrap_or(0.0);
        }
    }
    let color_r = Rect::from_min_size(pos2(right, fs), vec2(COLUMN, FIELD));
    if !bound_chip(ui, color_r, (id, "color"), bindings, "color") {
        let mut c = p.color().clone();
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(color_r).layout(egui::Layout::left_to_right(egui::Align::Center)));
        child.data_mut(|d| d.insert_temp(Id::new("color_chip_inherit"), true));
        crate::editor::property::color_chip(&mut child, ("tc", id), &mut c, theme, ColorRef::theme("Primary Text"));
        child.data_mut(|d| d.remove::<bool>(Id::new("color_chip_inherit")));
        if c != *p.color() { *p.color_mut() = c; }
    }
    // Line Height ⚙ | Letter Spacing ⚙
    let lh = t + 258.0;
    let l = label(ui, x, lh - 22.0, "Line Height");
    variable(ui, l, "Line Height", id, "line_height", VarType::Double, bindings, choices);
    let l = label(ui, right, lh - 22.0, "Letter Spacing");
    variable(ui, l, "Letter Spacing", id, "letter_spacing", VarType::Double, bindings, choices);
    let lr = Rect::from_min_size(pos2(x, lh), vec2(COLUMN, FIELD));
    if !bound_chip(ui, lr, (id, "line_height"), bindings, "line_height") {
        let v = p.button().line_height;
        if let Some(v) = number(ui, lr, Id::new(("text-line-height", id)), (v > 0.0).then_some(v)) { p.button_mut().line_height = v.unwrap_or(0.0).max(0.0); }
    }
    let sr = Rect::from_min_size(pos2(right, lh), vec2(COLUMN, FIELD));
    if !bound_chip(ui, sr, (id, "letter_spacing"), bindings, "letter_spacing") {
        let v = p.button().letter_spacing;
        if let Some(v) = number(ui, sr, Id::new(("text-letter-spacing", id)), (v != 0.0).then_some(v)) { p.button_mut().letter_spacing = v.unwrap_or(0.0); }
    }
    // Text Align | Max Lines ⚙ (a gradient doesn't allow Max Lines: 36)
    let ta = t + 321.0;
    label(ui, x, ta - 22.0, "Text Align");
    text_align(ui, Rect::from_min_size(pos2(x, ta), vec2(COLUMN, FIELD)), id, p);
    if !gradient {
        let l = label(ui, right, ta - 22.0, "Max Lines");
        variable(ui, l, "Max Lines", id, "max_lines", VarType::Integer, bindings, choices);
        let mr = Rect::from_min_size(pos2(right, ta), vec2(COLUMN, FIELD));
        if !bound_chip(ui, mr, (id, "max_lines"), bindings, "max_lines") {
            let v = p.max_lines();
            if let Some(v) = number(ui, mr, Id::new(("text-max-lines", id)), (v > 0).then_some(v as f32)) {
                *p.max_lines_mut() = v.map(|v| v.max(0.0).round() as _).unwrap_or(0);
            }
        }
    }
    // Shadows: one card each, then Add Shadow (38).
    ui.painter().text(pos2(x, shadows_top - 28.0), Align2::LEFT_TOP, "Shadows", semibold(13.0), TEXT);
    let mut remove = None;
    for i in 0..p.button().text_shadows.len() {
        let card = Rect::from_min_size(pos2(x, shadows_top + i as f32 * (shadow_card_height() + 9.0)), vec2(w, shadow_card_height()));
        if shadow_card(ui, card, id, i, p, theme) { remove = Some(i); }
    }
    if let Some(i) = remove {
        p.button_mut().text_shadows.remove(i);
        let colors = &mut p.button_mut().text_shadow_colors;
        if i < colors.len() { colors.remove(i); }
    }
    let add = Rect::from_min_size(pos2(x, add_top), vec2(COLUMN + 1.0, FIELD));
    if outlined(ui, add, Id::new(("text-add-shadow", id)), "Add Shadow").clicked() {
        let b = p.button_mut();
        // FlutterFlow's new shadow: Secondary Text, blur 2, offset 2 × 2.
        let n = b.text_shadows.len();
        b.text_shadow_colors.resize(n, ColorRef::None);
        b.text_shadows.push([2.0, 2.0, 2.0]);
        b.text_shadow_colors.push(ColorRef::theme("Secondary Text"));
    }
    // Auto Size (not with a gradient), then Min Font Size ⚙ (32).
    let mut y = add_top + FIELD + 15.0;
    if !gradient {
        let mut on = p.auto_size();
        if switch(ui, Rect::from_min_size(pos2(x, y), vec2(w, 18.0)), (id, "auto"), "Auto Size", &mut on, true) { *p.auto_size_mut() = on; }
        y += 18.0;
        if on {
            let l = label(ui, x, y + 16.0, "Min Font Size");
            variable(ui, l, "Min Font Size", id, "min_font_size", VarType::Double, bindings, choices);
            let r = Rect::from_min_size(pos2(x, y + 32.0), vec2(COLUMN + 1.0, FIELD));
            if let Some(v) = number(ui, r, Id::new(("text-min-font", id)), p.min_font_size()) { *p.min_font_size_mut() = v.filter(|v| *v > 0.0); }
            y += 64.0;
        }
    }
    let _ = y;
    // Text Overflow Replacement (35).
    label(ui, x, overflow_label - 3.0, "Text Overflow Replacement");
    let or = Rect::from_min_size(pos2(x, overflow_field), vec2(w, FIELD));
    let shown = p.text_overflow().map(|m| if m == TextOverflowMode::Ellipsis { "Ellipsis (...)" } else { m.label() }).unwrap_or("Unspecified");
    let oid = Id::new(("text-overflow", id));
    select(ui, or, oid, DARK, shown);
    let rows: Vec<String> = ["Unspecified", "Clip", "Ellipsis (...)", "Fade", "Visible"].iter().map(|s| s.to_string()).collect();
    let current = p.text_overflow().map(|m| 1 + TextOverflowMode::ALL.iter().position(|x| *x == m).unwrap_or(0)).unwrap_or(0);
    if let Some(i) = list(ui, oid, or, w, &rows, Some(current), 5) { *p.text_overflow_mut() = if i == 0 { None } else { Some(TextOverflowMode::ALL[i - 1]) }; }
    // Selectable.
    let mut on = p.selectable();
    if switch(ui, Rect::from_min_size(pos2(x, selectable), vec2(w, 18.0)), (id, "selectable"), "Selectable", &mut on, true) { *p.selectable_mut() = on; }
}

/// One shadow (38): « Shadow 1 » with its trash and chevron, Color ⚙ | Blur Radius ⚙, Offset X ⚙ | Offset Y ⚙.
/// True when its trash is clicked.
pub(crate) fn shadow_card(ui: &mut Ui, card: Rect, id: u64, i: usize, p: &mut WidgetProps, theme: &Theme) -> bool {
    let painter = ui.painter();
    painter.rect(card, 8, Color32::TRANSPARENT, Stroke::new(1.0, EDGE), StrokeKind::Inside);
    painter.text(pos2(card.left() + 13.0, card.top() + 19.0), Align2::LEFT_CENTER, format!("Shadow {}", i + 1), semibold(13.0), TEXT);
    painter.hline(card.left() + 1.0..=card.right() - 1.0, card.top() + 37.5, Stroke::new(1.0, RULE));
    let trash = Rect::from_center_size(pos2(card.right() - 47.0, card.top() + 19.0), vec2(22.0, 22.0));
    let tr = ui.interact(trash, Id::new(("text-shadow-trash", id, i)), Sense::click());
    ui.painter().text(trash.center(), Align2::CENTER_CENTER, icon::TRASH.to_string(), lucide(14.0), if tr.hovered() { TEXT } else { MUTED });
    ui.painter().text(pos2(card.right() - 18.0, card.top() + 19.0), Align2::CENTER_CENTER, icon::CHEVRON_DOWN.to_string(), lucide(13.0), MUTED);
    let (lx, rx) = (card.left() + 13.0, card.left() + 144.0);
    let cw = 119.0;
    let b = p.button_mut();
    let row1 = card.top() + 78.0;
    let row2 = card.top() + 146.0;
    for (x, top, name) in [(lx, row1 - 25.0, "Color"), (rx, row1 - 25.0, "Blur Radius"), (lx, row2 - 25.0, "Offset X"), (rx, row2 - 25.0, "Offset Y")] {
        let l = label(ui, x, top, name);
        ui.painter().text(pos2(l.right() + 13.0, l.center().y), Align2::CENTER_CENTER, "\u{e986}", FontId::new(15.0, egui::FontFamily::Name("flutterflow-icons".into())), Color32::from_rgb(221, 151, 109));
    }
    b.text_shadow_colors.resize(b.text_shadows.len(), ColorRef::None);
    let mut c = b.text_shadow_colors[i].clone();
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(pos2(lx, row1), vec2(cw, FIELD))).layout(egui::Layout::left_to_right(egui::Align::Center)));
    child.set_width(cw);
    wide_color(&mut child, ("text-shadow-color", id, i), &mut c, theme);
    let b = p.button_mut();
    if c != b.text_shadow_colors[i] { b.text_shadow_colors[i] = c; }
    for (k, x, top) in [(2usize, rx, row1), (0, lx, row2), (1, rx, row2)] {
        let r = Rect::from_min_size(pos2(x, top), vec2(cw, FIELD));
        let v = p.button().text_shadows[i][k];
        if let Some(v) = number(ui, r, Id::new(("text-shadow", id, i, k)), Some(v)) { p.button_mut().text_shadows[i][k] = v.unwrap_or(0.0); }
    }
    tr.clicked()
}

/// An outlined button with « + » before its label (Add Shadow, Add Color).
pub(crate) fn outlined(ui: &mut Ui, r: Rect, id: Id, name: &str) -> egui::Response {
    let resp = ui.interact(r, id, Sense::click());
    ui.painter().rect(r, 8, if resp.hovered() { BAR } else { Color32::TRANSPARENT }, Stroke::new(1.0, EDGE), StrokeKind::Inside);
    let tw = ui.painter().layout_no_wrap(name.to_string(), font(), TEXT).size().x;
    let left = r.center().x - (tw + 20.0) / 2.0;
    ui.painter().text(pos2(left + 5.0, r.center().y), Align2::CENTER_CENTER, icon::PLUS.to_string(), lucide(13.0), TEXT);
    ui.painter().text(pos2(left + 20.0, r.center().y), Align2::LEFT_CENTER, name, font(), TEXT);
    resp
}

/// Font Family: « Primary Family » (the theme's heading font), « Secondary Family » or a Google font; the
/// Google | Custom pop-up to the panel's left (20).
pub(crate) fn font_family(ui: &mut Ui, r: Rect, id: u64, p: &mut WidgetProps, theme: &Theme) {
    let family = p.button().font_family.clone();
    // Unset, the theme style's own family (23-text/02: Body Medium → « Secondary Family »).
    let heading = theme.styles.iter().find(|s| s.name == *p.style()).is_none_or(|s| s.heading_font);
    let shown = if family.is_empty() { if heading { "Primary Family" } else { "Secondary Family" }.to_string() }
        else if family == theme.heading_font { "Primary Family".to_string() } else if family == theme.body_font { "Secondary Family".to_string() } else { family.clone() };
    let lid = Id::new(("text-font-family", id));
    let resp = ui.interact(r, lid, Sense::click());
    frame(ui, r, Color32::TRANSPARENT, false);
    ui.painter().text(pos2(r.left() + 11.0, r.center().y - 1.0), Align2::LEFT_CENTER, &shown, font(), TEXT);
    ui.painter().text(pos2(r.right() - 16.0, r.center().y + 0.5), Align2::CENTER_CENTER, icon::CHEVRON_DOWN.to_string(), lucide(13.0), MUTED);
    let value = if family.is_empty() { shown.clone() } else { family };
    if let Some(picked) = crate::setting::general::nav_bar_settings::font_popup(ui, lid, r, resp.clicked(), &value, theme, true) {
        p.button_mut().font_family = match picked.as_str() {
            "Primary Family" => if heading { String::new() } else { theme.heading_font.clone() },
            "Secondary Family" => if heading { theme.body_font.clone() } else { String::new() },
            f => f.to_string(),
        };
    }
}

/// Gradient (36, 37): its title, Copy Style and the templates' icon, the switch; on: Type, Direction, the colours
/// and Add Color.
pub fn gradient(ui: &mut Ui, ctx: &mut crate::widget::ui::panel::PanelCtx) {
    let (id, theme) = (ctx.id, ctx.theme);
    let p = &mut *ctx.props;
    let x = ui.max_rect().left();
    let w = ui.available_width();
    let on = p.text_gradient().is_some();
    let colors = p.text_gradient().as_ref().map(|g| g.colors.len()).unwrap_or(0) as f32;
    let h = if on { 47.0 + 2.0 * 63.0 + colors * 63.0 + 12.0 + FIELD + 12.0 } else { 47.0 };
    let (r, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r));
    let ui = &mut child;
    ui.painter().hline(x - 12.0..=x + w + 12.0, r.top() + 0.5, Stroke::new(1.0, RULE));
    let head = r.top() + 26.0;
    let title = ui.painter().text(pos2(x, head), Align2::LEFT_CENTER, "Gradient", semibold(13.0), TEXT);
    let row = Rect::from_min_max(pos2(x, r.top() + 1.0), pos2(x + w, r.top() + 47.0));
    if ui.rect_contains_pointer(row) {
        crate::editor::property::title_info(ui, Rect::from_min_max(pos2(x, head - 10.0), pos2(x + w, head + 10.0)), true, title.width(), "Text gradient color properties.  Note: This disables text Auto Size and doesn't allow using Max Lines.");
    }
    let copy = Rect::from_center_size(pos2(x + w - 74.0, head), vec2(22.0, 22.0));
    let cr = ui.interact(copy, Id::new(("text-gradient-copy", id)), Sense::click());
    ui.painter().text(copy.center(), Align2::CENTER_CENTER, '\u{e09e}'.to_string(), FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), if cr.hovered() { TEXT } else { MUTED });
    if cr.hovered() { tip_below(ui, copy, "Copy Style", 16.0); }
    if cr.clicked() {
        if let Some(g) = p.text_gradient() { ui.ctx().copy_text(serde_json::to_string(g).unwrap_or_default()); }
    }
    let templates = Rect::from_center_size(pos2(x + w - 47.0, head), vec2(22.0, 22.0));
    let tr = ui.interact(templates, Id::new(("text-gradient-templates", id)), Sense::click());
    ui.painter().text(templates.center(), Align2::CENTER_CENTER, '\u{e1dd}'.to_string(), FontId::new(15.0, egui::FontFamily::Name("lucide-light".into())), if tr.hovered() { TEXT } else { MUTED });
    if tr.hovered() { tip_below(ui, templates, "Add gradients from templates.", 16.0); }
    let mut toggled = on;
    let s = Rect::from_min_size(pos2(x + w - 30.0, head - 9.0), vec2(30.0, 18.0));
    let sr = ui.interact(s.expand(3.0), Id::new(("text-gradient-switch", id)), Sense::click());
    paint_switch(ui, s, on, true);
    if sr.clicked() || tr.clicked() { toggled = if tr.clicked() { true } else { !on }; }
    if toggled != on { crate::core::model::set_text_gradient(p, toggled); }
    let Some(g) = p.text_gradient_mut().as_mut() else { return };
    if !on { return; }
    let mut y = r.top() + 47.0;
    label(ui, x, y, "Type");
    let tr = Rect::from_min_size(pos2(x, y + 22.0), vec2(w, FIELD));
    let tid = Id::new(("text-gradient-type", id));
    select(ui, tr, tid, DARK, if g.radial { "Radial" } else { "Linear" });
    if let Some(i) = list(ui, tid, tr, w, &["Linear".to_string(), "Radial".to_string()], Some(g.radial as usize), 2) { g.radial = i == 1; }
    y += 63.0;
    if g.radial {
        label(ui, x, y, "Radius");
        let rr = Rect::from_min_size(pos2(x, y + 22.0), vec2(w, FIELD));
        if let Some(v) = number(ui, rr, Id::new(("text-gradient-radius", id)), Some(g.radius)) { g.radius = v.unwrap_or(crate::core::model::TEXT_GRADIENT_RADIUS).max(0.0); }
    } else {
        label(ui, x, y, "Direction");
        let dr = Rect::from_min_size(pos2(x, y + 22.0), vec2(w, FIELD));
        let did = Id::new(("text-gradient-direction", id));
        let names = ["Right to Left", "Left to Right", "Top to Bottom", "Bottom to Top"];
        let current = crate::core::model::GradientDirection::ALL.iter().position(|d| *d == g.direction).unwrap_or(1);
        select(ui, dr, did, DARK, names[current]);
        let rows: Vec<String> = names.iter().map(|s| s.to_string()).collect();
        if let Some(i) = list(ui, did, dr, w, &rows, Some(current), 4) { g.direction = crate::core::model::GradientDirection::ALL[i]; }
    }
    y += 63.0;
    let mut remove = None;
    for (i, c) in g.colors.iter_mut().enumerate() {
        label(ui, x, y, &format!("Color {}", i + 1));
        let cr = Rect::from_min_size(pos2(x, y + 22.0), vec2(w - 27.0, FIELD));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(cr).layout(egui::Layout::left_to_right(egui::Align::Center)));
        child.set_width(cr.width());
        wide_color(&mut child, ("text-gradient-color", id, i), c, theme);
        let trash = Rect::from_center_size(pos2(x + w - 11.0, cr.center().y), vec2(20.0, 20.0));
        let t = ui.interact(trash, Id::new(("text-gradient-trash", id, i)), Sense::click());
        ui.painter().text(trash.center(), Align2::CENTER_CENTER, icon::TRASH.to_string(), lucide(14.0), if t.hovered() { TEXT } else { MUTED });
        if t.clicked() { remove = Some(i); }
        y += 63.0;
    }
    if let Some(i) = remove { g.colors.remove(i); }
    if outlined(ui, Rect::from_min_size(pos2(x, y + 12.0), vec2(116.0, FIELD)), Id::new(("text-gradient-add", id)), "Add Color").clicked() {
        g.colors.push(ColorRef::theme("Tertiary"));
    }
}

/// A colour chip the whole width of its cell (the gradient's colours).
pub(crate) fn wide_color(ui: &mut Ui, salt: impl std::hash::Hash, c: &mut ColorRef, theme: &Theme) {
    let shown = c.clone();
    ui.data_mut(|d| { d.insert_temp(Id::new("color_chip_wide"), true); d.insert_temp(Id::new("color_chip_inherit"), true); });
    crate::editor::property::color_chip(ui, salt, c, theme, shown);
    ui.data_mut(|d| { d.remove::<bool>(Id::new("color_chip_wide")); d.remove::<bool>(Id::new("color_chip_inherit")); });
}

/// Animate Changes (34): the switch, greyed while a gradient or Auto Size is on (32, 36); on: Animation Duration
/// (ms) ⚙ as a slider and its value, Animation Curve.
pub fn animation(ui: &mut Ui, ctx: &mut crate::widget::ui::panel::PanelCtx) {
    let (id, choices) = (ctx.id, ctx.choices);
    let bindings = &mut *ctx.bindings;
    let p = &mut *ctx.props;
    let x = ui.max_rect().left();
    let w = ui.available_width();
    let enabled = p.text_gradient().is_none() && !p.auto_size();
    let on = enabled && p.text_animation().is_some();
    let h = if on { 42.0 + 136.0 } else { 42.0 };
    let (r, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r));
    let ui = &mut child;
    ui.painter().hline(x - 12.0..=x + w + 12.0, r.top() + 0.5, Stroke::new(1.0, RULE));
    let mut value = on;
    let line_r = Rect::from_min_size(pos2(x, r.top() + 17.5), vec2(w, 18.0));
    if switch(ui, line_r, (id, "animate"), "Animate Changes", &mut value, enabled) {
        *p.text_animation_mut() = value.then(crate::core::model::TextAnimation::default);
    }
    if !on { return; }
    let Some(a) = p.text_animation_mut().as_mut() else { return };
    let top = r.top() + 52.0;
    let l = label(ui, x, top + 4.0, "Animation Duration (ms)");
    variable(ui, l, "Animation Duration (ms)", id, "animation_duration", VarType::Double, bindings, choices);
    // The slider (0 to 3000) and its value (34: « 600.0 »).
    let track = Rect::from_min_max(pos2(x + 10.0, top + 43.5), pos2(x + 161.0, top + 47.5));
    let knob_x = track.left() + track.width() * (a.duration_ms / 3000.0).clamp(0.0, 1.0);
    let sr = ui.interact(track.expand2(vec2(8.0, 10.0)), Id::new(("text-anim-slider", id)), Sense::click_and_drag());
    if let Some(pos) = sr.interact_pointer_pos().filter(|_| sr.dragged() || sr.clicked()) {
        a.duration_ms = (((pos.x - track.left()) / track.width()).clamp(0.0, 1.0) * 3000.0).round();
    }
    ui.painter().rect_filled(track, 2, Color32::from_rgb(0x30, 0x34, 0x39));
    ui.painter().rect_filled(Rect::from_min_max(track.min, pos2(knob_x, track.bottom())), 2, Color32::from_rgb(0x4B, 0x39, 0xEF));
    ui.painter().circle_filled(pos2(knob_x, track.center().y), 7.0, Color32::WHITE);
    let vr = Rect::from_min_size(pos2(x + 180.0, top + 29.5), vec2(w - 180.0, FIELD));
    if let Some(v) = number(ui, vr, Id::new(("text-anim-ms", id)), Some(a.duration_ms)) { a.duration_ms = v.unwrap_or(0.0).clamp(0.0, 3000.0); }
    label(ui, x, top + 72.5, "Animation Curve");
    let cr = Rect::from_min_size(pos2(x, top + 94.5), vec2(w, FIELD));
    let cid = Id::new(("text-anim-curve", id));
    // Unset reads as the original's first curve, Ease In.
    let shown = a.curve.clone().unwrap_or_else(|| "Ease In".into());
    select(ui, cr, cid, DARK, &shown);
    let rows: Vec<String> = crate::action::CURVE_CHOICES.iter().filter(|c| **c != "Unset").map(|c| c.to_string()).collect();
    let current = rows.iter().position(|c| *c == shown);
    if let Some(i) = list(ui, cid, cr, w, &rows, current, 8) { a.curve = Some(rows[i].clone()); }
}

/// Whether a kind's panel is this one.
pub fn is_text(kind: Kind) -> bool { kind == Kind::Text }

#[cfg(test)]
mod tests {
    use crate::core::model::{ColorRef, TextOverflowMode};

    const PROJECT: &str = r#""panel": "explorer", "project": {"pages": ["SecondPage"], "page_title": "Page Title", "page_title_color": "Primary Text", "folders": [{"name": "pages", "pages": ["HomePage"], "open": false}], "open": "SecondPage"}"#;

    /// The SecondPage's title Text after the gestures, and the texts drawn.
    fn play(steps: &str) -> (crate::core::model::Node, crate::core::model::AppBar, Vec<String>) {
        let json = format!(r#"{{"capture": "x/text-panel-test", "select": "Text", {PROJECT}, "steps": {steps}}}"#);
        let (app, shown) = crate::gate::settings_parity::play_json(&json);
        let page = app.project.pages.iter().find(|p| p.name == "SecondPage").unwrap();
        let bar = page.app_bar.clone().unwrap();
        let node = *bar.title_widget.clone().expect("the title is a Text once selected");
        (node, bar, shown.into_iter().map(|(_, t)| t).collect())
    }

    const BOTTOM: &str = r#"{"scroll": -2000, "at": [1440, 600]}"#;

    #[test]
    fn selecting_the_title_shows_the_text_panel() {
        let (node, bar, shown) = play("[]");
        assert_eq!(node.props.text(), "Page Title");
        assert_eq!(*node.props.color(), ColorRef::theme("Primary Text"));
        assert_eq!(bar.title, "Page Title");
        for label in ["Widget Styling", "Theme Style Unset", "Text", "Visibility"] { assert!(shown.iter().any(|t| t == label), "{label}: {shown:?}"); }
        assert!(!shown.iter().any(|t| t == "Title Properties"), "not the AppBar's panel");
    }

    #[test]
    fn typing_the_text_changes_the_title_and_empty_shows_its_hint() {
        let (node, bar, _) = play(r#"[{"click": "y>300,y<360:Page Title", "dx": 120}, {"type": " 2"}]"#);
        assert_eq!((node.props.text().as_str(), bar.title.as_str()), ("Page Title 2", "Page Title 2"));
        let (node, _, shown) = play(r#"[{"click": "y>300,y<360:Page Title", "dx": 120}, {"key": "Cmd+A"}, {"key": "Backspace"}, {"blur": true}]"#);
        assert!(node.props.text().is_empty());
        assert!(shown.iter().any(|t| t == "Type something..."), "{shown:?}");
        assert!(shown.iter().any(|t| t == crate::editor::property::app_bar_title::EMPTY_TEXT), "the canvas: {shown:?}");
    }

    #[test]
    fn auto_size_reveals_min_font_size_and_greys_animate_changes() {
        let (node, _, shown) = play(&format!(r#"[{BOTTOM}, {{"click": "Auto Size", "dx": 230}}]"#));
        assert!(node.props.auto_size());
        assert!(shown.iter().any(|t| t == "Min Font Size"), "{shown:?}");
        // Animate Changes stays, greyed: a click does nothing.
        let (node, _, _) = play(&format!(r#"[{BOTTOM}, {{"click": "Auto Size", "dx": 230}}, {{"click": "Animate Changes", "dx": 206}}]"#));
        assert!(node.props.text_animation().is_none());
    }

    #[test]
    fn the_gradient_hides_auto_size_and_max_lines() {
        let (node, _, shown) = play(&format!(r#"[{BOTTOM}, {{"click": "Gradient", "dx": 232}}]"#));
        let g = node.props.text_gradient().as_ref().expect("gradient on");
        assert_eq!(g.colors, vec![ColorRef::theme("Primary"), ColorRef::theme("Secondary")]);
        for label in ["Type", "Linear", "Direction", "Left to Right", "Color 1", "Color 2", "Add Color"] { assert!(shown.iter().any(|t| t == label), "{label}: {shown:?}"); }
        assert!(!shown.iter().any(|t| t == "Auto Size" || t == "Max Lines"), "{shown:?}");
    }

    #[test]
    fn add_shadow_adds_a_secondary_text_shadow() {
        let (node, _, shown) = play(&format!(r#"[{BOTTOM}, {{"click": "Add Shadow"}}]"#));
        let b = node.props.button();
        assert_eq!(b.text_shadows, vec![[2.0, 2.0, 2.0]]);
        assert_eq!(b.text_shadow_colors, vec![ColorRef::theme("Secondary Text")]);
        for label in ["Shadow 1", "Color", "Blur Radius", "Offset X", "Offset Y"] { assert!(shown.iter().any(|t| t == label), "{label}: {shown:?}"); }
    }

    #[test]
    fn overflow_selectable_and_animate_changes_are_kept() {
        let (node, _, shown) = play(&format!(r#"[{BOTTOM}, {{"click": "Unspecified"}}]"#));
        for label in ["Clip", "Ellipsis (...)", "Fade", "Visible"] { assert!(shown.iter().any(|t| t == label), "{label}: {shown:?}"); }
        assert!(node.props.text_overflow().is_none());
        let (node, _, _) = play(&format!(r#"[{BOTTOM}, {{"click": "Unspecified"}}, {{"click": "Clip"}}]"#));
        assert_eq!(node.props.text_overflow(), Some(TextOverflowMode::Clip));
        let (node, _, _) = play(&format!(r#"[{BOTTOM}, {{"click": "Selectable", "dx": 227}}]"#));
        assert!(node.props.selectable());
        let (node, _, shown) = play(&format!(r#"[{BOTTOM}, {{"click": "Animate Changes", "dx": 206}}]"#));
        assert_eq!(node.props.text_animation().as_ref().map(|a| a.duration_ms), Some(600.0));
        assert!(shown.iter().any(|t| t == "Ease In") && shown.iter().any(|t| t == "600.0"), "{shown:?}");
    }

    #[test]
    fn font_weight_lists_thin_to_black() {
        let (node, _, shown) = play(r#"[{"scroll": -480, "at": [1440, 600]}, {"click": "600 - Semi Bold"}]"#);
        for w in ["100 - Thin", "500 - Medium", "800 - Extra Bold"] { assert!(shown.iter().any(|t| t == w), "{w}: {shown:?}"); }
        assert_eq!(node.props.button().font_weight, 400, "unchanged until picked");
        let (node, _, _) = play(r#"[{"scroll": -480, "at": [1440, 600]}, {"click": "600 - Semi Bold"}, {"click": "300 - Light"}]"#);
        assert_eq!(node.props.button().font_weight, 300);
    }
}
