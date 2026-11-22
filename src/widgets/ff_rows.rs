//! The property rows of FlutterFlow Studio 7.2.44's widget panels at the pixel (evidence/parite/widgets, captures
//! 38-staticmap … 50-progressbar), as the Column's section draws its own (crate::column_props): each row is placed
//! from the end of the one above it, its label's capitals at a fixed distance, its control under them. Measured in a
//! 1600-wide window, the content from x = 1301 to 1577 (276), two columns of 132 twelve apart:
//!
//! - a label then a 32-high control (a field, a list, a colour): the capitals 12 under the row's start, the control
//!   19 under them; the next row starts under the control;
//! - a switch row: the capitals 19 under the row's start, the 30 × 18 switch centred 4.5 under them, 40 a row;
//! - Width | Height (PX | % on the label's line, ∞ in the field): the field 20 under the capitals;
//! - Box Fit: the bar of seven icons 24 under the capitals, 30 high and 214 wide;
//! - a checkbox under its label (Auto Animate): the box 26 under the capitals;
//! - a path wrapping on lines of 16 (Lottie, Rive);
//! - the body ends 10 under its last control (9 under a switch, 11 under the Box Fit bar), where the section's rule is.
//!
//! `draw` lays out a widget's spec rows (crate::widget_specs) this way, a `Head` row starting the next section of the
//! widget (`group` draws the rows of one section, for `WidgetSpec::sections`).

use crate::bindings::{Bindings, Choice};
use crate::model::{ColorRef, Kind, VarType, WidgetProps};
use crate::widget_specs::{self as ws, F, R};
use crate::widgets::panel::PanelCtx;
use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontId, Id, Rect, Sense, Stroke, StrokeKind, Ui};

pub const TEXT: Color32 = crate::app_details::TEXT;
pub const MUTED: Color32 = crate::app_details::MUTED;
/// A field's edge (#2E333A), a closed list's fill (#111315), the wells of the bars (#23272E).
pub const EDGE: Color32 = Color32::from_rgb(0x2E, 0x33, 0x3A);
pub const LIST_FILL: Color32 = Color32::from_rgb(0x11, 0x13, 0x15);
pub const WELL: Color32 = Color32::from_rgb(0x23, 0x27, 0x2E);
pub const PANEL: Color32 = crate::app_details::PANEL;
pub const FOCUS: Color32 = Color32::from_rgb(0x60, 0x54, 0xEF);
pub const OPEN_FILL: Color32 = Color32::from_rgb(0x19, 0x1A, 0x1C);
pub const SWITCH_ON: Color32 = Color32::from_rgb(0x41, 0x36, 0xE6);
pub const SWITCH_OFF: Color32 = Color32::from_rgb(0x2E, 0x33, 0x3A);
/// « Unset » of a value that must be set from a variable (Marker Documents, Media Path).
pub const UNSET_RED: Color32 = crate::right::UNSET_RED;
/// The edge of a box only a variable fills (#23272D: 39-googlemap/18).
pub const VARIABLE_EDGE: Color32 = Color32::from_rgb(0x23, 0x27, 0x2D);
pub const HALF: f32 = 132.0;
pub const GAP: f32 = 12.0;
pub const FIELD: f32 = 32.0;
/// Where a 13-point label's galley starts above its capitals.
const INK: f32 = 3.0;
/// The longest list: eight rows and a half, then it scrolls.
const LIST_MAX: f32 = 258.0;

pub fn font(size: f32) -> FontId { FontId::proportional(size) }
pub fn lucide(size: f32) -> FontId { fullapp_kit::ui::lucide(size) }

/// The rows' cursor: `end` is where the next row starts (the end of the one above), `tail` what follows the last row
/// down to the section's rule.
pub struct Form {
    pub x: f32,
    pub w: f32,
    top: f32,
    pub end: f32,
    tail: f32,
}

impl Form {
    /// Rows from the cursor of a section's body (the original's first label 30 under the title's capitals).
    pub fn begin(ui: &mut Ui) -> Form {
        ui.spacing_mut().item_spacing.y = 0.0;
        let top = ui.cursor().top();
        Form { x: ui.max_rect().left(), w: ui.available_width(), top, end: top - 5.0, tail: 10.0 }
    }

    /// The body's height taken, down to the rule under the last row.
    pub fn finish(&self, ui: &mut Ui) {
        let h = (self.end + self.tail - self.top).max(0.0);
        // At the rows' own place: a field put in the body (`Ui::put`) has moved the cursor under it.
        ui.allocate_rect(Rect::from_min_size(pos2(self.x, self.top), vec2(self.w, h)), Sense::hover());
    }

    /// A label over a 32-high control: the capitals' top.
    pub fn line(&mut self) -> f32 { self.custom(12.0, 19.0 + FIELD, 10.0) }
    /// A label over a control `h` high, `below` under the capitals.
    pub fn line_of(&mut self, below: f32, h: f32) -> f32 { self.custom(12.0, below + h, 10.0) }
    /// A switch row: the capitals' top (the switch centred 4.5 under it).
    pub fn switch(&mut self) -> f32 { self.custom(19.0, 21.0, 9.0) }
    /// A row of `h` after `gap`: the capitals' top; `tail` under it when it is the last.
    pub fn custom(&mut self, gap: f32, h: f32, tail: f32) -> f32 {
        let cap = self.end + gap;
        self.end = cap + h;
        self.tail = tail;
        cap
    }
    /// Space taken under the last row.
    pub fn space(&mut self, h: f32) { self.end += h; }

    pub fn full(&self, top: f32) -> Rect { Rect::from_min_size(pos2(self.x, top), vec2(self.w, FIELD)) }
    pub fn left(&self, top: f32) -> Rect { Rect::from_min_size(pos2(self.x, top), vec2(HALF, FIELD)) }
    pub fn right(&self, top: f32) -> Rect { Rect::from_min_size(pos2(self.x + self.w - HALF, top), vec2(HALF, FIELD)) }
    pub fn right_x(&self) -> f32 { self.x + self.w - HALF }
}

/// A label whose capitals start at `cap`; its rect.
pub fn label(ui: &Ui, x: f32, cap: f32, text: &str, color: Color32) -> Rect {
    ui.painter().text(pos2(x, cap - INK), Align2::LEFT_TOP, text, font(13.0), color)
}

/// A label and its ⚙ « Set from Variable » just after it when `bind` names its key; the label's rect.
#[allow(clippy::too_many_arguments)]
pub fn label_var(ui: &mut Ui, x: f32, cap: f32, text: &str, bind: Option<(&'static str, VarType)>, node: u64, bindings: &mut Bindings, choices: &[Choice]) -> Rect {
    let r = label(ui, x, cap, text, MUTED);
    if let Some((key, ty)) = bind {
        let button = Rect::from_center_size(pos2(r.right() + 13.0, cap + 5.5), vec2(20.0, 20.0));
        crate::bindings::variable_button_at(ui, button, text, node, key, ty, bindings, choices);
    }
    r
}

/// A switch row's label and its ⚙, 4 further from the label than a field's (39-googlemap/05, 42-blur/03).
#[allow(clippy::too_many_arguments)]
pub fn switch_label(ui: &mut Ui, x: f32, cap: f32, text: &str, bind: Option<(&'static str, VarType)>, node: u64, bindings: &mut Bindings, choices: &[Choice]) -> Rect {
    let r = label(ui, x, cap, text, MUTED);
    if let Some((key, ty)) = bind {
        let button = Rect::from_center_size(pos2(r.right() + 17.0, cap + 5.5), vec2(20.0, 20.0));
        crate::bindings::variable_button_at(ui, button, text, node, key, ty, bindings, choices);
    }
    r
}

/// The chip of a value set from a variable in the control's place; true when the value is bound.
pub fn bound_chip(ui: &mut Ui, rect: Rect, key: &str, ty: VarType, bindings: &mut Bindings) -> bool {
    let Some(binding) = bindings.get(key).cloned() else { return false };
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    let chip = crate::bindings::chip(&mut child, key, crate::bindings::type_glyph(binding.ty.unwrap_or(ty), false), &crate::bindings::describe(&binding), false);
    if chip.removed { bindings.remove(key); }
    true
}

/// A field's frame (8 round, #2E333A, the accent while focused) and `fill` inside.
pub fn frame(ui: &Ui, r: Rect, fill: Color32, focused: bool) {
    ui.painter().rect(r, 8, fill, Stroke::new(1.0, if focused { FOCUS } else { EDGE }), StrokeKind::Inside);
    if focused { ui.painter().rect_stroke(r.shrink(1.0), 7, Stroke::new(1.0, Color32::from_rgb(0x3A, 0x36, 0x7C)), StrokeKind::Inside); }
}

/// A one-line text field (11 in, its hint grey while empty, `right` kept free at its end); its response.
pub fn text_field(ui: &mut Ui, r: Rect, id: Id, text: &mut String, hint: &str, right: f32) -> egui::Response {
    let focused = ui.memory(|m| m.has_focus(id));
    frame(ui, r, Color32::TRANSPARENT, focused);
    let inner = Rect::from_min_max(pos2(r.left() + 10.0, r.top() + 1.0), pos2(r.right() - 8.0 - right, r.bottom() - 1.0));
    // A narrow field centres its value (Map Zoom | Map Tilt | Map Rotation).
    let center = ui.data(|d| d.get_temp::<bool>(Id::new("ff_center_text"))).unwrap_or(false);
    let align = if center { egui::Align::Center } else { egui::Align::Min };
    ui.put(inner, egui::TextEdit::singleline(text).id(id).frame(false).font(font(13.0)).text_color(TEXT).margin(egui::Margin::ZERO).horizontal_align(align)
        .vertical_align(egui::Align::Center).hint_text(egui::RichText::new(hint).font(font(13.0)).color(MUTED)))
}

/// A field editing `value` as text (kept while typed); the new text once it parses as a number or is emptied.
pub fn number_field(ui: &mut Ui, r: Rect, id: Id, value: &str, right: f32) -> Option<String> {
    let key = id.with("draft");
    let mut text = ui.data(|d| d.get_temp::<String>(key)).unwrap_or_else(|| value.to_string());
    let resp = text_field(ui, r, id, &mut text, "", right);
    let mut out = None;
    if resp.changed() {
        let t = text.trim();
        if t.is_empty() || t.parse::<f64>().is_ok_and(|v| v.is_finite()) { out = Some(t.to_string()); }
    }
    if resp.has_focus() { ui.data_mut(|d| d.insert_temp(key, text)); } else { ui.data_mut(|d| d.remove::<String>(key)); }
    out
}

/// A number as the original writes it in a field: « 300.0 », « 0.65 ».
pub fn decimal(v: f64) -> String { crate::shaders::dart_double(v) }

/// The original's switch: a 30 × 18 track, 9 round, a white knob of 7; centred on the line `cy`, ending at `right`.
/// Greyed (`dim`): the track #2B2678 and the knob grey (Should Apply Blur on until set: 42-blur).
pub fn switch(ui: &mut Ui, id: Id, right: f32, cy: f32, on: &mut bool) -> egui::Response {
    switch_look(ui, id, right, cy, on, false)
}

pub fn switch_look(ui: &mut Ui, id: Id, right: f32, cy: f32, on: &mut bool, dim: bool) -> egui::Response {
    let track = Rect::from_min_max(pos2(right - 30.0, cy - 9.0), pos2(right, cy + 9.0));
    let mut response = ui.interact(track.expand(2.0), id, Sense::click());
    if response.clicked() { *on = !*on; response.mark_changed(); }
    let p = ui.painter();
    let fill = match (*on, dim) { (true, false) => SWITCH_ON, (true, true) => Color32::from_rgb(0x2B, 0x26, 0x78), _ => SWITCH_OFF };
    p.rect_filled(track, CornerRadius::same(9), fill);
    let x = if *on { track.right() - 9.0 } else { track.left() + 9.0 };
    p.circle_filled(pos2(x, cy), 7.0, if dim { Color32::from_rgb(0x80, 0x82, 0x83) } else { Color32::WHITE });
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, *on, ""));
    response
}

/// The original's checkbox (16, 3 round): the accent with a white ✓ when ticked, a grey edge otherwise; its text 7
/// after it. The new value when clicked.
pub fn checkbox(ui: &mut Ui, id: Id, x: f32, top: f32, on: bool, text: &str) -> Option<bool> {
    let square = Rect::from_min_size(pos2(x, top), vec2(16.0, 16.0));
    let label = ui.painter().text(pos2(x + 22.0, square.center().y), Align2::LEFT_CENTER, text, font(13.0), TEXT);
    let response = ui.interact(square.union(label).expand(2.0), id, Sense::click());
    let p = ui.painter();
    if on {
        p.rect_filled(square, 3, SWITCH_ON);
        p.text(square.center(), Align2::CENTER_CENTER, crate::setup_kit::icon::CHECK, lucide(12.0), Color32::WHITE);
    } else {
        p.rect_stroke(square, 3, Stroke::new(1.0, if response.hovered() { MUTED } else { Color32::from_rgb(0x4A, 0x4F, 0x57) }), StrokeKind::Inside);
    }
    response.clicked().then_some(!on)
}

/// FlutterFlow's searchable list: closed, the choice in a #111315 box with ⌄; clicked, the box edits its text (× clears
/// it) and the list opens 5 under it (over it when 8 rows and a half wouldn't fit under it in the window), 30 a
/// choice, the chosen one ✓, typing filtering it. The newly chosen index.
pub fn dropdown(ui: &mut Ui, id: Id, rect: Rect, options: &[&str], selected: usize) -> Option<usize> {
    dropdown_shown(ui, id, rect, options, selected, None)
}

/// `dropdown` showing `shown` in the closed box (a value outside the options).
pub fn dropdown_shown(ui: &mut Ui, id: Id, rect: Rect, options: &[&str], selected: usize, shown: Option<&str>) -> Option<usize> {
    let open_id = id.with("open");
    let text_id = id.with("text");
    let open = ui.data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));
    let current = shown.unwrap_or_else(|| options.get(selected).copied().unwrap_or_default());
    let painter = ui.painter().clone();
    if !open {
        let response = ui.interact(rect, id, Sense::click());
        painter.rect(rect, CornerRadius::same(8), LIST_FILL, Stroke::new(1.0, EDGE), StrokeKind::Inside);
        painter.with_clip_rect(rect.shrink2(vec2(10.0, 0.0))).text(pos2(rect.left() + 10.0, rect.center().y - 1.0), Align2::LEFT_CENTER, current, font(13.0), TEXT);
        painter.text(pos2(rect.right() - 15.0, rect.center().y), Align2::CENTER_CENTER, crate::setup_kit::icon::CHEVRON_DOWN.to_string(), lucide(14.0), MUTED);
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::ComboBox, true, current));
        if response.clicked() {
            ui.data_mut(|d| { d.insert_temp(open_id, true); d.insert_temp(text_id, current.to_string()); d.insert_temp(id.with("focus"), true); });
        }
        return None;
    }
    painter.rect(rect, CornerRadius::same(8), OPEN_FILL, Stroke::new(1.5, FOCUS), StrokeKind::Inside);
    let mut text: String = ui.data(|d| d.get_temp(text_id)).unwrap_or_else(|| current.to_string());
    let edit_rect = Rect::from_min_max(pos2(rect.left() + 10.0, rect.top() + 1.0), pos2(rect.right() - 30.0, rect.bottom() - 1.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(edit_rect));
    let edit = child.add_sized(edit_rect.size(), egui::TextEdit::singleline(&mut text).id(id.with("edit")).frame(false).font(font(13.0)).text_color(TEXT)
        .vertical_align(egui::Align::Center).margin(vec2(0.0, 0.0)));
    if ui.data(|d| d.get_temp::<bool>(id.with("focus")).unwrap_or(false)) && !ui.input(|i| i.pointer.any_click() || i.pointer.any_released()) {
        edit.request_focus();
        ui.data_mut(|d| d.remove::<bool>(id.with("focus")));
    }
    let clear = Rect::from_center_size(pos2(rect.right() - 15.0, rect.center().y), vec2(20.0, 20.0));
    let clear_response = ui.interact(clear, id.with("clear"), Sense::click());
    painter.text(clear.center(), Align2::CENTER_CENTER, crate::setup_kit::icon::X.to_string(), lucide(14.0), if clear_response.hovered() { TEXT } else { MUTED });
    if clear_response.clicked() { text.clear(); ui.memory_mut(|m| m.request_focus(id.with("edit"))); }
    let query = text.trim().to_lowercase();
    let shown: Vec<usize> = (0..options.len()).filter(|i| text == current || query.is_empty() || options[*i].to_lowercase().contains(&query)).collect();
    let h = (shown.len() as f32 * 30.0 + 8.0).min(LIST_MAX);
    let screen = ui.ctx().content_rect();
    // A few points of slack: a list that just reaches the window's bottom opens under its box (44-shaderwrapper/10).
    let below = rect.bottom() + 5.0 + LIST_MAX <= screen.bottom() + 8.0;
    let top = if below { rect.bottom() + 5.0 } else { rect.top() - 5.0 - h };
    let list = Rect::from_min_size(pos2(rect.left(), top), vec2(rect.width(), h));
    let mut picked = None;
    let area = egui::Area::new(id.with("list")).order(egui::Order::Foreground).fixed_pos(list.min).show(ui.ctx(), |ui| {
        let p = ui.painter();
        p.add(egui::epaint::Shadow { offset: [0, 4], blur: 12, spread: 0, color: Color32::from_black_alpha(80) }.as_shape(list, 8));
        p.rect(list, CornerRadius::same(8), PANEL, Stroke::new(1.0, Color32::from_rgb(0x23, 0x28, 0x2D)), StrokeKind::Inside);
        let (inner, _) = ui.allocate_exact_size(list.size(), Sense::hover());
        let inner = inner.shrink2(vec2(4.0, 4.0));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner));
        child.set_clip_rect(inner);
        egui::ScrollArea::vertical().id_salt(id.with("scroll")).max_height(inner.height()).auto_shrink([false, false])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).show(&mut child, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for &i in &shown {
                let (row, response) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
                if response.hovered() { ui.painter().rect_filled(row, CornerRadius::same(6), crate::app_details::MENU_HIGHLIGHT); }
                ui.painter().text(pos2(row.left() + 12.0, row.center().y), Align2::LEFT_CENTER, options[i], font(13.0), TEXT);
                if i == selected && shown_is_value(options, selected, current) {
                    ui.painter().text(pos2(row.right() - 15.0, row.center().y), Align2::CENTER_CENTER, crate::setup_kit::icon::CHECK.to_string(), lucide(14.0), TEXT);
                }
                response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, i == selected, options[i]));
                if response.clicked() { picked = Some(i); }
            }
        });
    });
    let outside = ui.input(|i| i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| !rect.contains(p) && !area.response.rect.contains(p)));
    let escape = edit.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape));
    if picked.is_some() || outside || escape {
        ui.data_mut(|d| { d.remove::<bool>(open_id); d.remove::<String>(text_id); });
        ui.memory_mut(|m| m.surrender_focus(id.with("edit")));
    } else {
        ui.data_mut(|d| d.insert_temp(text_id, text));
    }
    picked.filter(|i| *i != selected || !shown_is_value(options, selected, current))
}

fn shown_is_value(options: &[&str], selected: usize, current: &str) -> bool { options.get(selected).is_some_and(|o| *o == current) }

/// A box showing « Unset » in red: a value only a variable sets (Marker Documents, Media Path); its ⚙ is the label's.
pub fn unset_box(ui: &Ui, r: Rect) {
    ui.painter().rect_stroke(r, 8, Stroke::new(1.0, VARIABLE_EDGE), StrokeKind::Inside);
    ui.painter().text(pos2(r.left() + 11.0, r.center().y - 1.0), Align2::LEFT_CENTER, "Unset", font(13.0), UNSET_RED);
}

/// PX | % on a label's line, ending at `right`: a #23272E well 50 × 20, the chosen half dark; true when changed.
pub fn units(ui: &mut Ui, id: Id, right: f32, cap: f32, percent: &mut bool) -> bool {
    let well = Rect::from_min_size(pos2(right - 50.0, cap - 6.0), vec2(50.0, 20.0));
    ui.painter().rect_filled(well, 5, WELL);
    let mut changed = false;
    for (i, (text, pct)) in [("PX", false), ("%", true)].into_iter().enumerate() {
        let r = Rect::from_min_size(pos2(well.left() + 2.0 + 24.0 * i as f32, well.top() + 2.0), vec2(24.0, 16.0));
        let on = *percent == pct;
        if on { ui.painter().rect_filled(r, 4, PANEL); }
        ui.painter().text(r.center(), Align2::CENTER_CENTER, text, FontId::new(10.0, crate::render::bold_family()), if on { TEXT } else { MUTED });
        if ui.interact(r, id.with(i), Sense::click()).clicked() && !on { *percent = pct; changed = true; }
    }
    changed
}

/// A size field: the value (empty while unset, « inf » for ∞), ∞ at its end (lit when set to it) unless `infinity`
/// is false. The new value (None: emptied) when changed.
pub fn size_field(ui: &mut Ui, r: Rect, id: Id, value: Option<f32>, infinity: bool, tip: &str) -> Option<Option<f32>> {
    let shown = match value { Some(v) if v.is_infinite() => "inf".to_string(), Some(v) => decimal(v as f64), None => String::new() };
    let mut out = number_field(ui, r, id, &shown, if infinity { 22.0 } else { 0.0 }).map(|t| t.parse::<f32>().ok());
    if infinity {
        let c = pos2(r.right() - 14.5, r.center().y);
        let hit = Rect::from_center_size(c, vec2(20.0, 20.0));
        let response = ui.interact(hit, id.with("inf"), Sense::click()).on_hover_text(tip);
        let lit = value.is_some_and(|v| v.is_infinite()) || response.hovered();
        ui.painter().text(c, Align2::CENTER_CENTER, '\u{e1e7}'.to_string(), crate::setup_kit::lucide(13.0), if lit { TEXT } else { MUTED });
        if response.clicked() { out = Some(if value.is_some_and(|v| v.is_infinite()) { None } else { Some(f32::INFINITY) }); }
    }
    out
}

/// The Box Fit bar: seven icons in a #23272E well 214 × 30 (8 round), the chosen one on the panel's fill; each icon's
/// name as its tooltip. The index chosen.
pub fn fit_bar(ui: &mut Ui, id: Id, x: f32, top: f32, selected: usize) -> Option<usize> {
    let well = Rect::from_min_size(pos2(x, top), vec2(214.0, 30.0));
    ui.painter().rect_filled(well, 8, WELL);
    let mut picked = None;
    for (i, (glyph, name)) in ws::FIT_ICONS.iter().enumerate() {
        let cell = Rect::from_min_size(pos2(x + 2.0 + 30.0 * i as f32, top), vec2(30.0, 30.0));
        let response = ui.interact(cell, id.with(i), Sense::click()).on_hover_text(*name);
        let on = i == selected;
        if on { ui.painter().rect_filled(cell.shrink2(vec2(0.0, 2.0)), 6, PANEL); }
        ui.painter().text(cell.center(), Align2::CENTER_CENTER, glyph.to_string(), lucide(14.0), if on || response.hovered() { TEXT } else { MUTED });
        if response.clicked() && !on { picked = Some(i); }
    }
    picked
}

/// A slider of the original: a 2-high track from `x` to `x + w` (#2E333A, the accent up to the knob), a white knob
/// of 7 at the value's place in `range`. The new value while dragged.
pub fn slider(ui: &mut Ui, id: Id, x: f32, w: f32, cy: f32, value: f32, range: std::ops::RangeInclusive<f32>) -> Option<f32> {
    slider_look(ui, id, x, w, cy, value, range, true)
}

/// `slider`; unset (`set` false), its track grey up to the knob (#444B4F: 46-transform/05).
#[allow(clippy::too_many_arguments)]
pub fn slider_look(ui: &mut Ui, id: Id, x: f32, w: f32, cy: f32, value: f32, range: std::ops::RangeInclusive<f32>, set: bool) -> Option<f32> {
    let track = Rect::from_min_max(pos2(x, cy - 1.5), pos2(x + w, cy + 1.5));
    let response = ui.interact(track.expand2(vec2(8.0, 9.0)), id, Sense::click_and_drag());
    let (lo, hi) = (*range.start(), *range.end());
    let t = if hi > lo { ((value - lo) / (hi - lo)).clamp(0.0, 1.0) } else { 0.0 };
    let knob = x + t * w;
    ui.painter().rect_filled(track, 1, EDGE);
    ui.painter().rect_filled(Rect::from_min_max(track.min, pos2(knob, track.max.y)), 1, if set { SWITCH_ON } else { Color32::from_rgb(0x44, 0x4B, 0x4F) });
    ui.painter().circle_filled(pos2(knob, cy), 7.0, Color32::WHITE);
    if response.dragged() || response.clicked() {
        if let Some(p) = response.interact_pointer_pos() {
            let t = ((p.x - x) / w).clamp(0.0, 1.0);
            return Some(lo + t * (hi - lo));
        }
    }
    None
}

/// A section head inside a section's body (crate::right::section's frame): the rule `tail` under the last row, the
/// title 14 under it (Inter Bold 13 on a 24-high line, ⌄ / › at the end), the next rows 6 under the head. Whether the
/// section is open (a click on the head folds it).
pub fn head(ui: &mut Ui, f: &mut Form, node: u64, title: &str) -> bool {
    let rule = f.end + f.tail;
    ui.painter().hline((f.x - 12.0)..=(f.x + f.w + 12.0), rule + 0.5, Stroke::new(1.0, crate::right::SECTION_RULE));
    let head = Rect::from_min_size(pos2(f.x, rule + 15.0), vec2(f.w, 24.0));
    let id = Id::new(("ff-head", node, title));
    let mut open = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(true);
    let response = ui.interact(head, id.with("click"), Sense::click());
    if response.clicked() { open = !open; ui.data_mut(|d| d.insert_temp(id, open)); }
    ui.painter().text(head.left_center(), Align2::LEFT_CENTER, title, FontId::new(crate::right::SECTION_TITLE, crate::render::bold_family()), TEXT);
    let chevron = if open { crate::setup_kit::icon::CHEVRON_DOWN } else { crate::setup_kit::icon::CHEVRON_RIGHT };
    ui.painter().text(head.right_center() - vec2(8.0, 0.0), Align2::CENTER_CENTER, chevron.to_string(), FontId::new(15.0, egui::FontFamily::Name("lucide-light".into())), if response.hovered() { TEXT } else { MUTED });
    f.end = head.bottom() + 6.0 - 5.0;
    f.tail = 10.0;
    if !open { f.end = head.bottom() + 15.0 - f.tail; }
    open
}

// ---------------------------------------------------------------------------------------------- spec rows

/// A spec row's ⚙: its key and the type of the variable it takes, when the original shows one.
fn binding(kind: Kind, row: &R) -> Option<(&'static str, VarType)> {
    if !ws::bindable(kind, row) { return None; }
    // Proxy Prefix URL has no ⚙ (49-pdfviewer/06); its variable, set by the agent, is still read.
    if (kind, row.key) == (Kind::PdfViewer, "proxy_url") { return None; }
    let ty = match row.f { F::Int(_) => VarType::Integer, F::Color(_) => VarType::Color, F::Text(_) | F::Long(_) | F::Path(_) | F::Icon(_) => VarType::String,
        F::Switch(_) | F::Check(_) => VarType::Boolean, _ => VarType::Double };
    Some((row.key, ty))
}

/// The hint of a text row while it is empty (the original's placeholders).
pub fn hint(kind: Kind, key: &str) -> &'static str {
    match (kind, key) {
        (Kind::StaticMap, "key") => "Get it from mapbox.com",
        (Kind::StaticMap, "marker_url") => "Marker will not be resized from URL",
        (Kind::WebView, "html") => "Your HTML string",
        _ => "",
    }
}

/// The text a choice row shows for a stored value (an older name).
fn choice_alias(kind: Kind, key: &str, value: &str) -> String {
    match (kind, key, value) {
        (Kind::GoogleMap, "marker_icon", "Asset") => "Image".into(),
        _ => value.to_string(),
    }
}

/// The rows of section `n` of the widget (sections are started by its `Head` rows; 0: the widget's own section).
pub fn group(ui: &mut Ui, ctx: &mut PanelCtx, n: usize) {
    let rows = ws::rows(ctx.kind);
    let mut at = 0;
    let mut start = 0;
    for (i, row) in rows.iter().enumerate() {
        if matches!(row.f, F::Head) { if at == n { break; } at += 1; start = i + 1; }
    }
    let end = rows[start..].iter().position(|r| matches!(r.f, F::Head)).map_or(rows.len(), |p| start + p);
    let mut f = Form::begin(ui);
    rows_in(ui, ctx, &mut f, &rows[start..end]);
    f.finish(ui);
}

/// All the widget's rows, its `Head` rows starting sections inside the widget's own (a sub-section's frame).
pub fn draw(ui: &mut Ui, ctx: &mut PanelCtx) {
    let rows = ws::rows(ctx.kind);
    let mut f = Form::begin(ui);
    let mut open = true;
    let mut i = 0;
    while i < rows.len() {
        let row = &rows[i];
        if matches!(row.f, F::Head) {
            open = head(ui, &mut f, ctx.id, row.label);
            i += 1;
            continue;
        }
        let next = rows[i..].iter().position(|r| matches!(r.f, F::Head)).map_or(rows.len(), |p| i + p);
        if open { rows_in(ui, ctx, &mut f, &rows[i..next]); }
        i = next;
    }
    f.finish(ui);
}

/// Spec rows laid out from the form's cursor.
pub fn rows_in(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut Form, rows: &[R]) {
    let k = ctx.kind;
    let mut i = 0;
    while i < rows.len() {
        let row = &rows[i];
        if !ws::visible(ctx.props, k, row) { i += 1; continue; }
        if row.half && row.cols == 3 {
            // Cells side by side after their labels (Map Zoom | Map Tilt | Map Rotation: 60-wide fields at 0, 95
            // and 175, their values centred: 38-staticmap/03).
            let run: Vec<&R> = rows[i..].iter().take_while(|r| r.half && r.cols == 3).collect();
            let cap = f.line();
            for (c, r) in run.iter().enumerate() {
                let x = f.x + [0.0, 95.0, 175.0].get(c).copied().unwrap_or(175.0 + 80.0 * (c as f32 - 2.0));
                label_var(ui, x, cap, r.label, binding(k, r), ctx.id, ctx.bindings, ctx.choices);
                let cell = Rect::from_min_size(pos2(x, cap + 19.0), vec2(60.0, FIELD));
                ui.data_mut(|d| d.insert_temp(Id::new("ff_center_text"), true));
                value_control(ui, ctx, r, cell);
                ui.data_mut(|d| d.remove::<bool>(Id::new("ff_center_text")));
            }
            i += run.len();
            continue;
        }
        if row.half {
            let mut run = vec![row];
            if let Some(n) = rows.get(i + 1).filter(|n| n.half && n.cols == row.cols && ws::visible(ctx.props, k, n)) { run.push(n); }
            let size = matches!(row.label, "Width" | "Height") && matches!(row.f, F::Num(_) | F::Opt);
            let cap = if size { f.line_of(20.0, FIELD) } else { f.line() };
            // « Location (Lat, Lng) ⚙ » over two fields: the second cell has no label of its own.
            for (c, r) in run.iter().enumerate() {
                let x = if c == 0 { f.x } else { f.right_x() };
                let top = if size { cap + 20.0 } else { cap + 19.0 };
                let cell = Rect::from_min_size(pos2(x, top), vec2(HALF, FIELD));
                if size {
                    size_cell(ui, ctx, f, x, cap, r);
                    continue;
                }
                if !r.label.trim().is_empty() { label_var(ui, x, cap, r.label, binding(k, r), ctx.id, ctx.bindings, ctx.choices); }
                value_control(ui, ctx, r, cell);
            }
            i += run.len();
            continue;
        }
        one_row(ui, ctx, f, row);
        i += 1;
    }
}

/// A Width or Height cell (« Width ⚙ » and PX | % over the field with ∞) of a spec size (key w / h).
fn size_cell(ui: &mut Ui, ctx: &mut PanelCtx, f: &Form, x: f32, cap: f32, r: &R) {
    let k = ctx.kind;
    label_var(ui, x, cap, r.label, binding(k, r), ctx.id, ctx.bindings, ctx.choices);
    let unit_key = format!("{}_unit", r.key);
    let mut percent = ctx.props.spec.get(&unit_key).is_some_and(|u| u == "%");
    if units(ui, Id::new(("ff-units", ctx.id, r.key)), x + HALF, cap, &mut percent) {
        if percent { ctx.props.spec.insert(unit_key.clone(), "%".into()); } else { ctx.props.spec.remove(&unit_key); }
    }
    let cell = Rect::from_min_size(pos2(x, cap + 20.0), vec2(HALF, FIELD));
    if bound_chip(ui, cell, r.key, VarType::Double, ctx.bindings) { return; }
    let raw = ws::raw(ctx.props, k, r.key);
    let value = if raw.trim() == "inf" { Some(f32::INFINITY) } else { raw.trim().parse::<f32>().ok() };
    let tip = if r.label == "Width" { "Set to infinity (fill the available width)" } else { "Set to infinity (fill the available height)" };
    // No ∞ on a Lottie's nor a WebView's size (37-webview/03).
    let infinity = !matches!(k, Kind::LottieAnimation | Kind::WebView);
    if let Some(v) = size_field(ui, cell, Id::new(("ff-size", ctx.id, r.key)), value, infinity, tip) {
        ctx.props.spec.insert(r.key.into(), match v { Some(v) if v.is_infinite() => "inf".into(), Some(v) => v.to_string(), None => String::new() });
    }
    let _ = f;
}

/// The widget's own Width | Height (its stored size: Auto, fixed, ∞) as the original's pair.
pub fn stored_size(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut Form, labels: bool) {
    use crate::model::SizeMode;
    let cap = f.line_of(20.0, FIELD);
    for (c, (label_text, key)) in [("Width", "width"), ("Height", "height")].into_iter().enumerate() {
        let x = if c == 0 { f.x } else { f.right_x() };
        let bind = if labels { crate::bindings::field(ctx.kind, label_text).map(|(k, t)| (k, t)) } else { None };
        label_var(ui, x, cap, label_text, bind, ctx.id, ctx.bindings, ctx.choices);
        let unit_key = format!("{key}_unit");
        let mut percent = ctx.props.spec.get(&unit_key).is_some_and(|u| u == "%");
        if units(ui, Id::new(("ff-units", ctx.id, key)), x + HALF, cap, &mut percent) {
            if percent { ctx.props.spec.insert(unit_key.clone(), "%".into()); } else { ctx.props.spec.remove(&unit_key); }
        }
        let cell = Rect::from_min_size(pos2(x, cap + 20.0), vec2(HALF, FIELD));
        if let Some((bkey, ty)) = bind { if bound_chip(ui, cell, bkey, ty, ctx.bindings) { continue; } }
        let p = &mut *ctx.props;
        let (mode, v) = if c == 0 { (p.width_mode, p.width) } else { (p.height_mode, p.height) };
        let value = match mode { SizeMode::Auto => None, SizeMode::Fixed => Some(v), SizeMode::Fill => Some(f32::INFINITY) };
        let tip = if c == 0 { "Set to infinity (fill the available width)" } else { "Set to infinity (fill the available height)" };
        // A WebView's sizes have no ∞ (37-webview/03-panneau-bas).
        let infinity = ctx.kind != crate::model::Kind::WebView;
        if let Some(new) = size_field(ui, cell, Id::new(("ff-stored-size", ctx.id, key)), value, infinity, tip) {
            let (m, val) = match new { None => (SizeMode::Auto, v), Some(x) if x.is_infinite() => (SizeMode::Fill, v), Some(x) => (SizeMode::Fixed, x) };
            if c == 0 { p.width_mode = m; p.width = val; } else { p.height_mode = m; p.height = val; }
        }
    }
}

/// The control of a value row in `cell` (a field, a list, a colour).
fn value_control(ui: &mut Ui, ctx: &mut PanelCtx, r: &R, cell: Rect) {
    let k = ctx.kind;
    let id = Id::new(("ff-row", ctx.id, r.key));
    if let Some((key, ty)) = binding(k, r) {
        if bound_chip(ui, cell, key, ty, ctx.bindings) { return; }
    }
    match r.f {
        F::Choice(options, _) => {
            let current = choice_alias(k, r.key, &ws::text(ctx.props, k, r.key));
            let at = options.iter().position(|o| *o == current).unwrap_or(0);
            if let Some(i) = dropdown(ui, id, cell, options, at) { ctx.props.spec.insert(r.key.into(), options[i].to_string()); }
        }
        F::Color(_) => {
            let mut c = ws::color(ctx.props, k, r.key);
            let before = c.clone();
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(cell).layout(egui::Layout::top_down(egui::Align::Min)));
            crate::right::color_chip(&mut child, ("ff-color", ctx.id, r.key), &mut c, ctx.theme, ColorRef::None);
            if c != before { ctx.props.spec.insert(r.key.into(), ws::encode_color(&c)); }
        }
        F::Text(_) => {
            let mut s = ws::text(ctx.props, k, r.key);
            if text_field(ui, cell, id, &mut s, hint(k, r.key), 0.0).changed() { ctx.props.spec.insert(r.key.into(), s); }
        }
        F::Num(_) | F::Int(_) | F::Dec(_) | F::Opt => {
            let raw = ws::raw(ctx.props, k, r.key);
            let shown = match r.f {
                F::Num(_) if !raw.trim().is_empty() && !raw.contains(['.', 'e', 'E']) && raw.trim() != "inf" => format!("{}.0", raw.trim()),
                _ => raw.clone(),
            };
            if let Some(t) = number_field(ui, cell, id, &shown, 0.0) { ctx.props.spec.insert(r.key.into(), t); }
        }
        _ => {}
    }
}

/// One spec row that isn't side by side.
fn one_row(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut Form, row: &R) {
    let k = ctx.kind;
    let id = Id::new(("ff-row", ctx.id, row.key));
    match row.f {
        F::Head => {}
        F::Switch(_) => {
            let cap = f.switch();
            // A switch's ⚙ sits 4 further from its label than a field's (39-googlemap/05).
            let l = label(ui, f.x, cap, row.label, MUTED);
            if let Some((key, ty)) = binding(k, row) {
                let button = Rect::from_center_size(pos2(l.right() + 17.0, cap + 5.5), vec2(20.0, 20.0));
                crate::bindings::variable_button_at(ui, button, row.label, ctx.id, key, ty, ctx.bindings, ctx.choices);
            }
            if ctx.bindings.contains_key(row.key) {
                // A switch set from a variable shows the variable's chip on its line (without ⚙ in the original, a
                // variable an older project set: its chip, to remove it).
                let chip = Rect::from_min_size(pos2(f.x + f.w - HALF, cap - 11.0), vec2(HALF, FIELD));
                bound_chip(ui, chip, row.key, VarType::Boolean, ctx.bindings);
                return;
            }
            let mut v = ws::on(ctx.props, k, row.key);
            // Use Custom Proxy URL greyed and inert while Use Proxy is off (49-pdfviewer/05).
            if (k, row.key) == (Kind::PdfViewer, "custom_proxy") && !ws::on(ctx.props, k, "proxy") {
                let track = Rect::from_min_max(pos2(f.x + f.w - 30.0, cap + 4.5 - 9.0), pos2(f.x + f.w, cap + 4.5 + 9.0));
                ui.painter().rect_filled(track, 9, Color32::from_rgb(0x23, 0x27, 0x2E));
                ui.painter().circle_filled(pos2(if v { track.right() - 9.0 } else { track.left() + 9.0 }, track.center().y), 7.0, Color32::from_rgb(0x5E, 0x63, 0x6A));
                return;
            }
            if switch(ui, id, f.x + f.w, cap + 4.5, &mut v).changed() { ctx.props.spec.insert(row.key.into(), v.to_string()); }
        }
        F::Check(_) => {
            let cap = f.custom(12.0, 26.0 + 25.0, 9.0);
            label_var(ui, f.x, cap, row.label, binding(k, row), ctx.id, ctx.bindings, ctx.choices);
            let on = ws::on(ctx.props, k, row.key);
            if let Some(v) = checkbox(ui, id, f.x, cap + 26.0, on, row.label) { ctx.props.spec.insert(row.key.into(), v.to_string()); }
        }
        F::Fit(_) => {
            let cap = f.custom(12.0, 24.0 + 30.0, 11.0);
            label(ui, f.x, cap, row.label, MUTED);
            let current = ws::text(ctx.props, k, row.key);
            let at = ws::FIT_ICONS.iter().position(|(_, l)| *l == current).unwrap_or(2);
            if let Some(i) = fit_bar(ui, id, f.x, cap + 24.0, at) { ctx.props.spec.insert(row.key.into(), ws::FIT_ICONS[i].1.to_string()); }
        }
        F::Path(_) => {
            // The path wraps on lines of 16 in a field as wide as the panel, where Flutter wraps it (UAX #14: after
            // « / », after « - » unless a digit follows: 41-lottieanimation/03, 48-riveanimation/03).
            let text = ws::text(ctx.props, k, row.key);
            let galley = crate::setup_kit::flow::flutter_wrapped(ui, &text, font(13.0), TEXT, f.w - 20.0);
            let lines = galley.rows.len().max(1) as f32;
            let h = (8.0 + 16.0 * lines).max(FIELD);
            let cap = f.line_of(19.0, h);
            label_var(ui, f.x, cap, row.label, binding(k, row), ctx.id, ctx.bindings, ctx.choices);
            let field = Rect::from_min_size(pos2(f.x, cap + 19.0), vec2(f.w, h));
            if let Some((key, ty)) = binding(k, row) { if bound_chip(ui, Rect::from_min_size(field.min, vec2(f.w, FIELD)), key, ty, ctx.bindings) { return; } }
            let focused = ui.memory(|m| m.has_focus(id));
            frame(ui, field, Color32::TRANSPARENT, focused);
            let mut s = text;
            let pad = (h - 16.0 * lines) / 2.0;
            let inner = Rect::from_min_max(pos2(field.left() + 10.0, field.top() + pad), pos2(field.right() - 10.0, field.bottom() - pad));
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner));
            let mut layouter = |ui: &Ui, buf: &dyn egui::TextBuffer, wrap: f32| crate::setup_kit::flow::flutter_wrapped(ui, buf.as_str(), font(13.0), TEXT, wrap);
            let response = child.add_sized(inner.size(), egui::TextEdit::multiline(&mut s).id(id).frame(false).margin(egui::Margin::ZERO).desired_rows(1).layouter(&mut layouter));
            if response.changed() { ctx.props.spec.insert(row.key.into(), s.replace(['\n', '\r'], "")); }
        }
        F::Long(_) if k == Kind::GoogleMap => {
            // Marker Documents: a variable only, « Unset » in red until set.
            let cap = f.line();
            label_var(ui, f.x, cap, row.label, None, ctx.id, ctx.bindings, ctx.choices);
            let cell = f.full(cap + 19.0);
            if bound_chip(ui, cell, row.key, VarType::String, ctx.bindings) { return; }
            unset_box(ui, cell);
            let response = ui.interact(cell, Id::new(("ff-variable-box", ctx.id, row.key)), Sense::click());
            crate::bindings::variable_popup(ui, &response, ctx.id, row.key, VarType::String, ctx.bindings, ctx.choices);
        }
        F::Note => {
            let cap = f.custom(4.0, 12.0, 10.0);
            ui.painter().text(pos2(f.x, cap - INK), Align2::LEFT_TOP, row.label, font(12.0), MUTED);
        }
        F::Size => stored_size(ui, ctx, f, true),
        F::RiveArtboard(_) => {
            let cap = f.line();
            label(ui, f.x, cap, row.label, MUTED);
            let current = ws::text(ctx.props, k, row.key);
            let state = crate::rive_file::contents(ui.ctx(), &ws::text(ctx.props, k, "path"));
            let names: Vec<String> = match &state { crate::rive_file::State::Ready(boards) => boards.iter().map(|b| b.name.clone()).collect(), _ => vec![current.clone()] };
            let options: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
            let at = options.iter().position(|o| *o == current).unwrap_or(0);
            if let Some(i) = dropdown_shown(ui, id, f.full(cap + 19.0), &options, at, Some(&current)) { ctx.props.spec.insert(row.key.into(), options[i].to_string()); }
        }
        F::RiveAnimations(_) => rive_animations(ui, ctx, f, row),
        _ => {
            let cap = f.line();
            if !row.label.trim().is_empty() { label_var(ui, f.x, cap, row.label, binding(k, row), ctx.id, ctx.bindings, ctx.choices); }
            let half = ws::plain_half(k, row.key);
            let cell = if half { f.left(cap + 19.0) } else { f.full(cap + 19.0) };
            value_control(ui, ctx, row, cell);
        }
    }
}

/// A bold title inside a section (no rule above it: Animations, Transform Origin and Alignment, Implicit Animated),
/// its capitals `gap` under the row above, ⌄ / › at the end when `fold` (a click folds what follows); whether open,
/// and the title's capitals.
pub fn sub_title(ui: &mut Ui, f: &mut Form, node: u64, title: &str, gap: f32, fold: bool) -> (bool, f32) {
    let cap = f.end + gap;
    let row = Rect::from_min_max(pos2(f.x, cap - 6.0), pos2(f.x + f.w, cap + 16.0));
    let id = Id::new(("ff-sub", node, title));
    let mut open = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(true);
    let response = ui.interact(row, id.with("click"), if fold { Sense::click() } else { Sense::hover() });
    if fold && response.clicked() { open = !open; ui.data_mut(|d| d.insert_temp(id, open)); }
    ui.painter().text(pos2(f.x, cap - INK), Align2::LEFT_TOP, title, FontId::new(crate::right::SECTION_TITLE, crate::render::bold_family()), TEXT);
    if fold {
        let chevron = if open { crate::setup_kit::icon::CHEVRON_DOWN } else { crate::setup_kit::icon::CHEVRON_RIGHT };
        ui.painter().text(pos2(f.x + f.w - 8.0, cap + 5.0), Align2::CENTER_CENTER, chevron.to_string(), FontId::new(15.0, egui::FontFamily::Name("lucide-light".into())), if response.hovered() { TEXT } else { MUTED });
    }
    f.end = cap + 10.0;
    f.tail = 10.0;
    (open, cap)
}

/// The Rive file's animations (48-riveanimation/03): « Animations » (a title with ⌄, 18 under the Artboard), a checkbox
/// per animation of the artboard (the first 36 under the title, 32 apart), then « Preview Animations » (a #4136E5
/// button the panel's width, 36 high, 29 under the last one's capitals) which plays them on the canvas.
fn rive_animations(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut Form, row: &R) {
    let k = ctx.kind;
    let (open, title) = sub_title(ui, f, ctx.id, row.label, 18.0, true);
    if !open { return; }
    let state = crate::rive_file::contents(ui.ctx(), &ws::text(ctx.props, k, "path"));
    let mut chosen: Vec<String> = ws::text(ctx.props, k, row.key).split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
    let names = match &state {
        crate::rive_file::State::Ready(boards) => {
            let board = ws::text(ctx.props, k, "artboard");
            boards.iter().find(|b| b.name == board).or(boards.first()).map(|b| b.animations.clone()).unwrap_or_default()
        }
        _ => vec![],
    };
    let mut changed = false;
    let mut last = title + 4.0;
    for (i, name) in names.iter().enumerate() {
        let cap = title + 36.0 + 32.0 * i as f32;
        last = cap;
        let on = chosen.contains(name);
        if let Some(v) = checkbox(ui, Id::new(("ff-rive-anim", ctx.id, name.as_str())), f.x, cap - 3.0, on, name) {
            if v { chosen.push(name.clone()); } else { chosen.retain(|n| n != name); }
            changed = true;
        }
    }
    if changed { ctx.props.spec.insert(row.key.into(), chosen.join(",")); }
    let button = Rect::from_min_size(pos2(f.x, last + 29.0), vec2(f.w, 36.0));
    let response = ui.interact(button, Id::new(("ff-rive-preview", ctx.id)), Sense::click());
    ui.painter().rect_filled(button, 8, if response.hovered() { Color32::from_rgb(0x55, 0x4A, 0xF0) } else { Color32::from_rgb(0x41, 0x36, 0xE5) });
    ui.painter().text(button.center(), Align2::CENTER_CENTER, "Preview Animations", FontId::new(13.0, crate::render::bold_family()), Color32::WHITE);
    if response.clicked() {
        let on = ws::on(ctx.props, k, "preview");
        ctx.props.spec.insert("preview".into(), (!on).to_string());
    }
    f.end = button.bottom();
    f.tail = 10.0;
}

// ---------------------------------------------------------------------------------------------- Border Radius

/// The corners of a Border Radius as stored in the spec: `key` (all corners), « radii » (top left, top right, bottom
/// left, bottom right) once they differ.
pub fn corners(p: &WidgetProps, kind: Kind, key: &str) -> [Option<f32>; 4] {
    if let Some(v) = p.spec.get("radii") {
        let v: Vec<Option<f32>> = v.split(',').map(|s| s.trim().parse().ok()).collect();
        if v.len() == 4 { return [v[0], v[1], v[2], v[3]]; }
    }
    let all = ws::opt(p, kind, key);
    [all; 4]
}

/// Border Radius as the original draws it: « Border Radius », then the each-corner | all-corners pair (🔓 🔒 in a
/// well 80 × 23), Copy (`copy`), the radius token's hexagon and the reset at the content's end. Each corner: four
/// boxes (106 × 32, a ⚙ in each) around the corners' mark; all corners: a slider (0 … 24) and the value's box with
/// its ⚙. The values written to `key` (all) and « radii » (each, once they differ).
#[allow(clippy::too_many_arguments)]
pub fn border_radius(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut Form, key: &'static str, locked_default: bool, copy: bool) {
    use crate::setup_kit::icon;
    let node = ctx.id;
    let lock_id = Id::new(("ff-radius-locked", node, key));
    let mut locked = ui.data(|d| d.get_temp::<bool>(lock_id)).unwrap_or(locked_default);
    let cap = if locked { f.custom(14.0, 53.0, 10.0) } else { f.custom(14.0, 94.0, 10.0) };
    label(ui, f.x, cap, "Border Radius", MUTED);
    // A Button's row stops 12 short of the panel's edge (28-button/04-panneau-defile: the box ends at 335).
    let narrow = if ctx.kind == crate::model::Kind::Button { 12.0 } else { 0.0 };
    // The pair, the icons from the end.
    let right = f.x + f.w - narrow;
    let icons: Vec<(char, &str)> = if copy { vec![(icon::COPY, "Copy"), ('\u{e0f3}', "Set from radius design token"), ('\u{e148}', "Reset Border Radius")] }
        else { vec![('\u{e0f3}', "Set from radius design token"), ('\u{e148}', "Reset Border Radius")] };
    let n = icons.len();
    let mut reset = false;
    for (i, (glyph, tip)) in icons.iter().enumerate() {
        let c = pos2(right - 15.0 - 30.0 * (n - 1 - i) as f32, cap + 5.5);
        let response = ui.interact(Rect::from_center_size(c, vec2(22.0, 22.0)), Id::new(("ff-radius-icon", node, key, i)), Sense::click()).on_hover_text(*tip);
        ui.painter().text(c, Align2::CENTER_CENTER, glyph.to_string(), crate::setup_kit::lucide(14.0), if response.hovered() { TEXT } else { MUTED });
        if *tip == "Reset Border Radius" && response.clicked() { reset = true; }
    }
    let well = if copy { Rect::from_min_size(pos2(f.x + 111.0 - narrow, cap - 6.0), vec2(78.0, 23.0)) } else { Rect::from_min_size(pos2(f.x + 132.0, cap - 6.0), vec2(80.0, 23.0)) };
    ui.painter().rect_filled(well, 7, Color32::from_rgb(0x1B, 0x1E, 0x22));
    for (i, (glyph, value, tip)) in [(icon::LOCK_OPEN, false, "Each corner"), (icon::LOCK, true, "All corners")].into_iter().enumerate() {
        let cell = Rect::from_min_size(pos2(well.left() + 1.0 + (well.width() - 2.0) / 2.0 * i as f32, well.top() + 1.0), vec2((well.width() - 2.0) / 2.0, well.height() - 2.0));
        let on = locked == value;
        let response = ui.interact(cell, Id::new(("ff-radius-lock", node, key, i)), Sense::click()).on_hover_text(tip);
        if on { ui.painter().rect_filled(cell, 6, PANEL); }
        ui.painter().text(cell.center(), Align2::CENTER_CENTER, glyph.to_string(), crate::setup_kit::lucide(14.0), if on || response.hovered() { TEXT } else { MUTED });
        if response.clicked() { locked = value; }
    }
    ui.data_mut(|d| d.insert_temp(lock_id, locked));
    let k = ctx.kind;
    if reset { ctx.props.spec.remove(key); ctx.props.spec.remove("radii"); }
    let mut values = corners(ctx.props, k, key);
    if locked {
        let all = values.iter().flatten().copied().fold(None, |m: Option<f32>, v| Some(m.map_or(v, |m| m.max(v))));
        if let Some(v) = slider(ui, Id::new(("ff-radius-slider", node, key)), f.x + 9.0, 152.0 - if narrow > 0.0 { 11.0 } else { 0.0 }, cap + 37.0, all.unwrap_or(0.0), 0.0..=24.0) {
            ctx.props.spec.insert(key.into(), decimal(v.round() as f64));
            ctx.props.spec.remove("radii");
        }
        let cell = Rect::from_min_size(pos2(f.x + f.w - 95.0 - narrow, cap + 22.0), vec2(95.0, 31.0));
        if !bound_chip(ui, cell, key, VarType::Double, ctx.bindings) {
            let shown = all.map(|v| decimal(v as f64)).unwrap_or_default();
            if let Some(t) = number_field(ui, cell, Id::new(("ff-radius-all", node, key)), &shown, 24.0) {
                if t.is_empty() { ctx.props.spec.remove(key); } else { ctx.props.spec.insert(key.into(), t); }
                ctx.props.spec.remove("radii");
            }
            let button = Rect::from_center_size(pos2(cell.right() - 17.0, cell.center().y), vec2(20.0, 20.0));
            crate::bindings::variable_button_at(ui, button, "Border Radius", node, key, VarType::Double, ctx.bindings, ctx.choices);
        }
    } else {
        // The corners' mark: brackets of 14 at the four corners of a 49 × 49 square between the boxes.
        let mark = Rect::from_min_size(pos2(f.x + 113.0, cap + 33.0), vec2(49.0, 49.0));
        let s = Stroke::new(2.0, Color32::from_rgb(0x8A, 0x90, 0x98));
        for (corner, dx, dy) in [(mark.left_top(), 1.0, 1.0), (mark.right_top(), -1.0, 1.0), (mark.left_bottom(), 1.0, -1.0), (mark.right_bottom(), -1.0, -1.0)] {
            ui.painter().line_segment([corner, corner + vec2(19.0 * dx, 0.0)], s);
            ui.painter().line_segment([corner, corner + vec2(0.0, 19.0 * dy)], s);
        }
        let mut changed = false;
        for (slot, (cx, cy)) in [(0usize, (0.0, 0.0)), (1, (1.0, 0.0)), (2, (0.0, 1.0)), (3, (1.0, 1.0))] {
            let cell = Rect::from_min_size(pos2(f.x + cx * 170.0, cap + 22.0 + cy * 40.0), vec2(106.0, FIELD));
            let bkey = crate::right::RADIUS_KEYS[slot];
            if bound_chip(ui, cell, bkey, VarType::Double, ctx.bindings) { continue; }
            let shown = values[slot].map(|v| decimal(v as f64)).unwrap_or_default();
            if let Some(t) = number_field(ui, cell, Id::new(("ff-radius-corner", node, key, slot)), &shown, 26.0) {
                values[slot] = t.parse().ok();
                changed = true;
            }
            let button = Rect::from_center_size(pos2(cell.right() - 20.0, cell.center().y), vec2(20.0, 20.0));
            crate::bindings::variable_button_at(ui, button, "Border Radius", node, bkey, VarType::Double, ctx.bindings, ctx.choices);
        }
        if changed {
            if values.iter().all(|v| *v == values[0]) {
                match values[0] { Some(v) => { ctx.props.spec.insert(key.into(), decimal(v as f64)); } None => { ctx.props.spec.remove(key); } }
                ctx.props.spec.remove("radii");
            } else {
                let text = |v: Option<f32>| v.map(|v| decimal(v as f64)).unwrap_or_default();
                ctx.props.spec.insert("radii".into(), values.iter().map(|v| text(*v)).collect::<Vec<_>>().join(","));
                let max = values.iter().flatten().copied().fold(0.0, f32::max);
                ctx.props.spec.insert(key.into(), decimal(max as f64));
            }
        }
    }
}

/// The Dart of a Border Radius kept by `border_radius`: BorderRadius.only of the corners once they differ, else
/// BorderRadius.circular of `all` (its variable or its number).
pub fn radius_dart(g: &crate::codegen::Gen, p: &WidgetProps, kind: Kind, key: &str, all: &str) -> String {
    let keys = crate::right::RADIUS_KEYS;
    if p.spec.contains_key("radii") || keys.iter().any(|k| p.bindings.contains_key(*k)) {
        let c = corners(p, kind, key);
        // Each corner, or the variable set on it (its ⚙).
        let v = |i: usize| match crate::bindings::dart_value(g.project, p, keys[i]) {
            Some(var) => format!("({var}).toDouble()"),
            None => decimal(c[i].unwrap_or(0.0) as f64),
        };
        return format!("BorderRadius.only(topLeft: Radius.circular({}), topRight: Radius.circular({}), bottomLeft: Radius.circular({}), bottomRight: Radius.circular({}))", v(0), v(1), v(2), v(3));
    }
    format!("BorderRadius.circular({all})")
}

// ---------------------------------------------------------------------------------------------- composite rows

/// A colour chip (132 wide) in `cell`; the new colour when changed. `lower`: the hex in lower case (a shader's).
pub fn color_cell(ui: &mut Ui, cell: Rect, salt: impl std::hash::Hash, c: &ColorRef, theme: &crate::model::Theme, default: ColorRef, lower: bool) -> Option<ColorRef> {
    let mut v = c.clone();
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(cell.translate(vec2(0.0, 1.0))).layout(egui::Layout::top_down(egui::Align::Min)));
    if lower { child.data_mut(|d| d.insert_temp(Id::new("color_chip_lower"), true)); }
    crate::right::color_chip(&mut child, salt, &mut v, theme, default);
    if lower { child.data_mut(|d| d.remove::<bool>(Id::new("color_chip_lower"))); }
    (v != *c).then_some(v)
}

/// A slider row (44-shaderwrapper/03): « Label ⚙ », the slider from 9 in (152 wide) on a line 34 under the capitals,
/// the value's field (96 wide, at the content's end) 19 under them. The new value (None: the field emptied).
#[allow(clippy::too_many_arguments)]
pub fn slider_row(ui: &mut Ui, f: &mut Form, node: u64, salt: &str, label_text: &str, bind: Option<(&'static str, VarType)>, value: Option<f64>,
    range: std::ops::RangeInclusive<f64>, bindings: &mut Bindings, choices: &[Choice]) -> Option<Option<f64>> {
    let cap = f.line();
    label_var(ui, f.x, cap, label_text, bind, node, bindings, choices);
    let field = Rect::from_min_size(pos2(f.x + f.w - 96.0, cap + 19.0), vec2(96.0, FIELD));
    if let Some((key, ty)) = bind { if bound_chip(ui, Rect::from_min_size(pos2(f.x, cap + 19.0), vec2(f.w, FIELD)), key, ty, bindings) { return None; } }
    let (lo, hi) = (*range.start() as f32, *range.end() as f32);
    let mut out = None;
    if let Some(v) = slider_look(ui, Id::new(("ff-slider", node, salt)), f.x + 9.0, 152.0, cap + 34.5, value.unwrap_or(if lo < 0.0 && hi > 0.0 { 0.0 } else { lo as f64 }) as f32, lo..=hi, value.is_some()) {
        let step = if hi - lo > 50.0 { 1.0 } else { 0.01 };
        out = Some(Some(((v / step).round() * step) as f64));
    }
    let shown = value.map(decimal).unwrap_or_default();
    if let Some(t) = number_field(ui, field, Id::new(("ff-slider-value", node, salt)), &shown, 0.0) { out = Some(t.parse().ok()); }
    out
}

/// A bold title with its switch at the end (Implicit Animated, Implicit Animation: the switch 22 before the end and ›
/// after it when `chevron`), its capitals 19 under the row above; the new value when clicked.
pub fn bold_switch(ui: &mut Ui, f: &mut Form, id: Id, title: &str, on: bool, chevron: bool) -> Option<bool> {
    let cap = f.switch();
    ui.painter().text(pos2(f.x, cap - INK), Align2::LEFT_TOP, title, FontId::new(crate::right::SECTION_TITLE, crate::render::bold_family()), TEXT);
    let right = if chevron { f.x + f.w - 22.0 } else { f.x + f.w };
    let mut v = on;
    let changed = switch(ui, id, right, cap + 4.5, &mut v).changed();
    if chevron {
        // ⌄ while on (its rows open under it), › off (44-shaderwrapper/05, 06).
        let chevron = if v { crate::setup_kit::icon::CHEVRON_DOWN } else { crate::setup_kit::icon::CHEVRON_RIGHT };
        ui.painter().text(pos2(f.x + f.w - 8.0, cap + 5.0), Align2::CENTER_CENTER, chevron.to_string(), FontId::new(15.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
    }
    changed.then_some(v)
}

/// A Google family as egui draws it (the theme's own font, as the original writes a Font Family's name in it:
/// « Primary Family » in Inter Tight, 50-progressbar/03): added to the context's fonts once from the files the text
/// engine keeps (bundled, cached, else downloaded), usable from the next frame on; None until then or when it can't be
/// read.
pub fn family_font(ctx: &egui::Context, family: &str, size: f32) -> Option<FontId> {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    static BYTES: OnceLock<Mutex<HashMap<String, Option<Vec<u8>>>>> = OnceLock::new();
    let name = format!("google-{family}");
    let key = Id::new(("ff-family-font", &name));
    let pass = ctx.cumulative_pass_nr();
    if let Some(added) = ctx.data(|d| d.get_temp::<u64>(key)) {
        return (pass > added).then(|| FontId::new(size, egui::FontFamily::Name(name.into())));
    }
    let bytes = BYTES.get_or_init(Default::default).lock().ok()?.entry(name.clone()).or_insert_with(|| {
        let g = crate::text_engine::fonts::google_family(family)?;
        let file = g.files.iter().find(|f| f.weight == 400 && !f.italic).or(g.files.first())?;
        crate::text_engine::fonts::FontStore::default().bytes(file).ok()
    }).clone()?;
    ctx.add_font(egui::epaint::text::FontInsert::new(&name, egui::FontData::from_owned(bytes),
        vec![egui::epaint::text::InsertFontFamily { family: egui::FontFamily::Name(name.clone().into()), priority: egui::epaint::text::FontPriority::Highest }]));
    ctx.data_mut(|d| d.insert_temp(key, pass));
    None
}
