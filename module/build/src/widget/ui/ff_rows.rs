use crate::core::bindings::{Bindings, Choice};
use crate::core::model::{ColorRef, Kind, VarType};
use crate::editor::property::widget_specs as ws;
use crate::editor::property::widget_specs::{F, R};
use crate::widget::ui::panel::PanelCtx;
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use crate::editor::tone::ff;
use egui::{Align2, Color32, CornerRadius, FontId, Id, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
pub use crate::widget::code::{corners, decimal};

pub const HALF: f32 = 132.0;
pub const GAP: f32 = 12.0;
pub const FIELD: f32 = 32.0;
const INK: f32 = 3.0;
const LIST_MAX: f32 = 258.0;
pub fn font(size: f32) -> FontId { FontId::proportional(size) }
pub fn lucide(size: f32) -> FontId { fullapp_ui::lucide(size) }
pub struct Form {
    pub x: f32,
    pub w: f32,
    top: f32,
    pub end: f32,
    tail: f32,
}
impl Form {
    pub fn begin(ui: &mut Ui) -> Form {
        ui.spacing_mut().item_spacing.y = 0.0;
        let top = ui.cursor().top();
        Form { x: ui.max_rect().left(), w: ui.available_width(), top, end: top - 5.0, tail: 10.0 }
    }

    pub fn finish(&self, ui: &mut Ui) {
        let h = (self.end + self.tail - self.top).max(0.0);
        ui.allocate_rect(Rect::from_min_size(pos2(self.x, self.top), vec2(self.w, h)), Sense::hover());
    }

    pub fn line(&mut self) -> f32 { self.custom(12.0, 19.0 + FIELD, 10.0) }
    pub fn line_of(&mut self, below: f32, h: f32) -> f32 { self.custom(12.0, below + h, 10.0) }
    pub fn switch(&mut self) -> f32 { self.custom(19.0, 21.0, 9.0) }
    pub fn custom(&mut self, gap: f32, h: f32, tail: f32) -> f32 {
        let cap = self.end + gap;
        self.end = cap + h;
        self.tail = tail;
        cap
    }
    pub fn space(&mut self, h: f32) { self.end += h; }

    pub fn full(&self, top: f32) -> Rect { Rect::from_min_size(pos2(self.x, top), vec2(self.w, FIELD)) }
    pub fn left(&self, top: f32) -> Rect { Rect::from_min_size(pos2(self.x, top), vec2(HALF, FIELD)) }
    pub fn right(&self, top: f32) -> Rect { Rect::from_min_size(pos2(self.x + self.w - HALF, top), vec2(HALF, FIELD)) }
    pub fn right_x(&self) -> f32 { self.x + self.w - HALF }
}
pub fn label(ui: &Ui, x: f32, cap: f32, text: &str, color: Color32) -> Rect {
    ui.painter().text(pos2(x, cap - INK), Align2::LEFT_TOP, text, font(13.0), color)
}
#[allow(clippy::too_many_arguments)]
pub fn label_var(ui: &mut Ui, x: f32, cap: f32, text: &str, bind: Option<(&'static str, VarType)>, node: u64, bindings: &mut Bindings, choices: &[Choice]) -> Rect {
    let r = label(ui, x, cap, text, color(ui, Role::FormTextMuted));
    if let Some((key, ty)) = bind {
        let button = Rect::from_center_size(pos2(r.right() + 13.0, cap + 5.5), vec2(20.0, 20.0));
        crate::core::bindings::variable_button_at(ui, button, text, node, key, ty, bindings, choices);
    }
    r
}
#[allow(clippy::too_many_arguments)]
pub fn switch_label(ui: &mut Ui, x: f32, cap: f32, text: &str, bind: Option<(&'static str, VarType)>, node: u64, bindings: &mut Bindings, choices: &[Choice]) -> Rect {
    let r = label(ui, x, cap, text, color(ui, Role::FormTextMuted));
    if let Some((key, ty)) = bind {
        let button = Rect::from_center_size(pos2(r.right() + 17.0, cap + 5.5), vec2(20.0, 20.0));
        crate::core::bindings::variable_button_at(ui, button, text, node, key, ty, bindings, choices);
    }
    r
}
pub fn bound_chip(ui: &mut Ui, rect: Rect, key: &str, ty: VarType, bindings: &mut Bindings) -> bool {
    let Some(binding) = bindings.get(key).cloned() else { return false };
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    let chip = crate::core::bindings::chip(&mut child, key, crate::core::bindings::type_glyph(binding.ty.unwrap_or(ty), false), &crate::core::bindings::describe(&binding), false);
    if chip.removed { bindings.remove(key); }
    true
}
pub fn frame(ui: &Ui, r: Rect, fill: Color32, focused: bool) {
    ui.painter().rect(r, 8, fill, Stroke::new(1.0, if focused { color(ui, Role::BuildPanelFocus) } else { color(ui, Role::BuildPanelEdge) }), StrokeKind::Inside);
    if focused { ui.painter().rect_stroke(r.shrink(1.0), 7, Stroke::new(1.0, color(ui, Role::BuildPanelFocusInner)), StrokeKind::Inside); }
}
pub fn text_field(ui: &mut Ui, r: Rect, id: Id, text: &mut String, hint: &str, right: f32) -> egui::Response {
    let focused = ui.memory(|m| m.has_focus(id));
    frame(ui, r, Color32::TRANSPARENT, focused);
    let inner = Rect::from_min_max(pos2(r.left() + 10.0, r.top() + 1.0), pos2(r.right() - 8.0 - right, r.bottom() - 1.0));
    let center = ui.data(|d| d.get_temp::<bool>(Id::new("ff_center_text"))).unwrap_or(false);
    let align = if center { egui::Align::Center } else { egui::Align::Min };
    ui.put(inner, egui::TextEdit::singleline(text).id(id).frame(false).font(font(13.0)).text_color(color(ui, Role::FormText)).margin(egui::Margin::ZERO).horizontal_align(align)
        .vertical_align(egui::Align::Center).hint_text(egui::RichText::new(hint).font(font(13.0)).color(color(ui, Role::FormTextMuted))))
}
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
pub fn switch(ui: &mut Ui, id: Id, right: f32, cy: f32, on: &mut bool) -> egui::Response {
    switch_look(ui, id, right, cy, on, false)
}
pub fn switch_look(ui: &mut Ui, id: Id, right: f32, cy: f32, on: &mut bool, dim: bool) -> egui::Response {
    let track = Rect::from_min_max(pos2(right - 30.0, cy - 9.0), pos2(right, cy + 9.0));
    let mut response = ui.interact(track.expand(2.0), id, Sense::click());
    if response.clicked() { *on = !*on; response.mark_changed(); }
    let p = ui.painter();
    let fill = match (*on, dim) { (true, false) => color(ui, Role::FormAccent), (true, true) => color(ui, Role::BuildPanelSwitchDim), _ => color(ui, Role::FormSwitchOff) };
    p.rect_filled(track, CornerRadius::same(9), fill);
    let x = if *on { track.right() - 9.0 } else { track.left() + 9.0 };
    p.circle_filled(pos2(x, cy), 7.0, if dim { color(ui, Role::BuildPanelKnobDim) } else { color(ui, Role::Knob) });
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, *on, ""));
    response
}
pub fn checkbox(ui: &mut Ui, id: Id, x: f32, top: f32, on: bool, text: &str) -> Option<bool> {
    let square = Rect::from_min_size(pos2(x, top), vec2(16.0, 16.0));
    let label = ui.painter().text(pos2(x + 22.0, square.center().y), Align2::LEFT_CENTER, text, font(13.0), color(ui, Role::FormText));
    let response = ui.interact(square.union(label).expand(2.0), id, Sense::click());
    let p = ui.painter();
    if on {
        p.rect_filled(square, 3, color(ui, Role::FormAccent));
        p.text(square.center(), Align2::CENTER_CENTER, fullapp_ui::control::icon::CHECK, lucide(12.0), color(ui, Role::AccentText));
    } else {
        p.rect_stroke(square, 3, Stroke::new(1.0, if response.hovered() { color(ui, Role::FormTextMuted) } else { color(ui, Role::BuildPanelCheckboxEdge) }), StrokeKind::Inside);
    }
    response.clicked().then_some(!on)
}
pub fn dropdown_named(ui: &mut Ui, id: Id, rect: Rect, options: &[&str], selected: usize) -> Option<usize> {
    let names: Vec<String> = options.iter().map(|o| ff(o)).collect();
    let shown: Vec<&str> = names.iter().map(String::as_str).collect();
    dropdown(ui, id, rect, &shown, selected)
}
pub fn dropdown(ui: &mut Ui, id: Id, rect: Rect, options: &[&str], selected: usize) -> Option<usize> {
    dropdown_shown(ui, id, rect, options, selected, None)
}
pub fn dropdown_shown(ui: &mut Ui, id: Id, rect: Rect, options: &[&str], selected: usize, shown: Option<&str>) -> Option<usize> {
    let open_id = id.with("open");
    let text_id = id.with("text");
    let open = ui.data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));
    let current = shown.unwrap_or_else(|| options.get(selected).copied().unwrap_or_default());
    let painter = ui.painter().clone();
    if !open {
        let response = ui.interact(rect, id, Sense::click());
        painter.rect(rect, CornerRadius::same(8), color(ui, Role::BuildPanelListFill), Stroke::new(1.0, color(ui, Role::BuildPanelEdge)), StrokeKind::Inside);
        painter.with_clip_rect(rect.shrink2(vec2(10.0, 0.0))).text(pos2(rect.left() + 10.0, rect.center().y - 1.0), Align2::LEFT_CENTER, current, font(13.0), color(ui, Role::FormText));
        painter.text(pos2(rect.right() - 15.0, rect.center().y), Align2::CENTER_CENTER, fullapp_ui::control::icon::CHEVRON_DOWN.to_string(), lucide(14.0), color(ui, Role::FormTextMuted));
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::ComboBox, true, current));
        if response.clicked() {
            ui.data_mut(|d| { d.insert_temp(open_id, true); d.insert_temp(text_id, current.to_string()); d.insert_temp(id.with("focus"), true); });
        }
        return None;
    }
    painter.rect(rect, CornerRadius::same(8), color(ui, Role::BuildPanelOpenFill), Stroke::new(1.5, color(ui, Role::BuildPanelFocus)), StrokeKind::Inside);
    let mut text: String = ui.data(|d| d.get_temp(text_id)).unwrap_or_else(|| current.to_string());
    let edit_rect = Rect::from_min_max(pos2(rect.left() + 10.0, rect.top() + 1.0), pos2(rect.right() - 30.0, rect.bottom() - 1.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(edit_rect));
    let edit = child.add_sized(edit_rect.size(), egui::TextEdit::singleline(&mut text).id(id.with("edit")).frame(false).font(font(13.0)).text_color(color(ui, Role::FormText))
        .vertical_align(egui::Align::Center).margin(vec2(0.0, 0.0)));
    if ui.data(|d| d.get_temp::<bool>(id.with("focus")).unwrap_or(false)) && !ui.input(|i| i.pointer.any_click() || i.pointer.any_released()) {
        edit.request_focus();
        ui.data_mut(|d| d.remove::<bool>(id.with("focus")));
    }
    let clear = Rect::from_center_size(pos2(rect.right() - 15.0, rect.center().y), vec2(20.0, 20.0));
    let clear_response = ui.interact(clear, id.with("clear"), Sense::click());
    painter.text(clear.center(), Align2::CENTER_CENTER, fullapp_ui::control::icon::X.to_string(), lucide(14.0), if clear_response.hovered() { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) });
    if clear_response.clicked() { text.clear(); ui.memory_mut(|m| m.request_focus(id.with("edit"))); }
    let query = text.trim().to_lowercase();
    let shown: Vec<usize> = (0..options.len()).filter(|i| text == current || query.is_empty() || options[*i].to_lowercase().contains(&query)).collect();
    let h = (shown.len() as f32 * 30.0 + 8.0).min(LIST_MAX);
    let screen = ui.ctx().content_rect();
    let below = rect.bottom() + 5.0 + LIST_MAX <= screen.bottom() + 8.0;
    let top = if below { rect.bottom() + 5.0 } else { rect.top() - 5.0 - h };
    let list = Rect::from_min_size(pos2(rect.left(), top), vec2(rect.width(), h));
    let mut picked = None;
    let area = egui::Area::new(id.with("list")).order(egui::Order::Foreground).fixed_pos(list.min).show(ui.ctx(), |ui| {
        let p = ui.painter();
        p.add(egui::epaint::Shadow { offset: [0, 4], blur: 12, spread: 0, color: color(ui, Role::Shadow) }.as_shape(list, 8));
        p.rect(list, CornerRadius::same(8), color(ui, Role::FormSurface), Stroke::new(1.0, color(ui, Role::BuildPanelPopupEdge)), StrokeKind::Inside);
        let (inner, _) = ui.allocate_exact_size(list.size(), Sense::hover());
        let inner = inner.shrink2(vec2(4.0, 4.0));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner));
        child.set_clip_rect(inner);
        egui::ScrollArea::vertical().id_salt(id.with("scroll")).max_height(inner.height()).auto_shrink([false, false])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).show(&mut child, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for &i in &shown {
                let (row, response) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
                if response.hovered() { ui.painter().rect_filled(row, CornerRadius::same(6), color(ui, Role::FormHover)); }
                ui.painter().text(pos2(row.left() + 12.0, row.center().y), Align2::LEFT_CENTER, options[i], font(13.0), color(ui, Role::FormText));
                if i == selected && shown_is_value(options, selected, current) {
                    ui.painter().text(pos2(row.right() - 15.0, row.center().y), Align2::CENTER_CENTER, fullapp_ui::control::icon::CHECK.to_string(), lucide(14.0), color(ui, Role::FormText));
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
pub fn unset_box(ui: &Ui, r: Rect) {
    ui.painter().rect_stroke(r, 8, Stroke::new(1.0, color(ui, Role::BuildPanelVariableEdge)), StrokeKind::Inside);
    ui.painter().text(pos2(r.left() + 11.0, r.center().y - 1.0), Align2::LEFT_CENTER, ff("Unset"), font(13.0), color(ui, Role::BuildPanelUnset));
}
pub fn units(ui: &mut Ui, id: Id, right: f32, cap: f32, percent: &mut bool) -> bool {
    let well = Rect::from_min_size(pos2(right - 50.0, cap - 6.0), vec2(50.0, 20.0));
    ui.painter().rect_filled(well, 5, color(ui, Role::BuildPanelWell));
    let mut changed = false;
    for (i, (text, pct)) in [("PX", false), ("%", true)].into_iter().enumerate() {
        let r = Rect::from_min_size(pos2(well.left() + 2.0 + 24.0 * i as f32, well.top() + 2.0), vec2(24.0, 16.0));
        let on = *percent == pct;
        if on { ui.painter().rect_filled(r, 4, color(ui, Role::FormSurface)); }
        ui.painter().text(r.center(), Align2::CENTER_CENTER, text, FontId::new(10.0, crate::render::bold_family()), if on { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) });
        if ui.interact(r, id.with(i), Sense::click()).clicked() && !on { *percent = pct; changed = true; }
    }
    changed
}
pub fn size_field(ui: &mut Ui, r: Rect, id: Id, value: Option<f32>, infinity: bool, tip: &str) -> Option<Option<f32>> {
    let shown = match value { Some(v) if v.is_infinite() => "inf".to_string(), Some(v) => decimal(v as f64), None => String::new() };
    let mut out = number_field(ui, r, id, &shown, if infinity { 22.0 } else { 0.0 }).map(|t| t.parse::<f32>().ok());
    if infinity {
        let c = pos2(r.right() - 14.5, r.center().y);
        let hit = Rect::from_center_size(c, vec2(20.0, 20.0));
        let response = ui.interact(hit, id.with("inf"), Sense::click()).on_hover_text(tip);
        let lit = value.is_some_and(|v| v.is_infinite()) || response.hovered();
        ui.painter().text(c, Align2::CENTER_CENTER, '\u{e1e7}'.to_string(), fullapp_ui::control::lucide(13.0), if lit { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) });
        if response.clicked() { out = Some(if value.is_some_and(|v| v.is_infinite()) { None } else { Some(f32::INFINITY) }); }
    }
    out
}
pub fn fit_bar(ui: &mut Ui, id: Id, x: f32, top: f32, selected: usize) -> Option<usize> {
    let well = Rect::from_min_size(pos2(x, top), vec2(214.0, 30.0));
    ui.painter().rect_filled(well, 8, color(ui, Role::BuildPanelWell));
    let mut picked = None;
    for (i, (glyph, name)) in ws::FIT_ICONS.iter().enumerate() {
        let cell = Rect::from_min_size(pos2(x + 2.0 + 30.0 * i as f32, top), vec2(30.0, 30.0));
        let response = ui.interact(cell, id.with(i), Sense::click()).on_hover_text(ff(name));
        let on = i == selected;
        if on { ui.painter().rect_filled(cell.shrink2(vec2(0.0, 2.0)), 6, color(ui, Role::FormSurface)); }
        ui.painter().text(cell.center(), Align2::CENTER_CENTER, glyph.to_string(), lucide(14.0), if on || response.hovered() { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) });
        if response.clicked() && !on { picked = Some(i); }
    }
    picked
}
pub fn slider(ui: &mut Ui, id: Id, x: f32, w: f32, cy: f32, value: f32, range: std::ops::RangeInclusive<f32>) -> Option<f32> {
    slider_look(ui, id, x, w, cy, value, range, true)
}
#[allow(clippy::too_many_arguments)]
pub fn slider_look(ui: &mut Ui, id: Id, x: f32, w: f32, cy: f32, value: f32, range: std::ops::RangeInclusive<f32>, set: bool) -> Option<f32> {
    let track = Rect::from_min_max(pos2(x, cy - 1.5), pos2(x + w, cy + 1.5));
    let response = ui.interact(track.expand2(vec2(8.0, 9.0)), id, Sense::click_and_drag());
    let (lo, hi) = (*range.start(), *range.end());
    let t = if hi > lo { ((value - lo) / (hi - lo)).clamp(0.0, 1.0) } else { 0.0 };
    let knob = x + t * w;
    ui.painter().rect_filled(track, 1, color(ui, Role::BuildPanelEdge));
    ui.painter().rect_filled(Rect::from_min_max(track.min, pos2(knob, track.max.y)), 1, if set { color(ui, Role::FormAccent) } else { color(ui, Role::BuildPanelSliderUnset) });
    ui.painter().circle_filled(pos2(knob, cy), 7.0, color(ui, Role::Knob));
    if response.dragged() || response.clicked() {
        if let Some(p) = response.interact_pointer_pos() {
            let t = ((p.x - x) / w).clamp(0.0, 1.0);
            return Some(lo + t * (hi - lo));
        }
    }
    None
}
pub fn head(ui: &mut Ui, f: &mut Form, node: u64, title: &str) -> bool {
    let rule = f.end + f.tail;
    ui.painter().hline((f.x - 12.0)..=(f.x + f.w + 12.0), rule + 0.5, Stroke::new(1.0, color(ui, Role::BuildPanelSectionRule)));
    let head = Rect::from_min_size(pos2(f.x, rule + 15.0), vec2(f.w, 24.0));
    let id = Id::new(("ff-head", node, title));
    let mut open = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(true);
    let response = ui.interact(head, id.with("click"), Sense::click());
    if response.clicked() { open = !open; ui.data_mut(|d| d.insert_temp(id, open)); }
    ui.painter().text(head.left_center(), Align2::LEFT_CENTER, title, FontId::new(crate::editor::property::SECTION_TITLE, crate::render::bold_family()), color(ui, Role::FormText));
    let chevron = if open { fullapp_ui::control::icon::CHEVRON_DOWN } else { fullapp_ui::control::icon::CHEVRON_RIGHT };
    ui.painter().text(head.right_center() - vec2(8.0, 0.0), Align2::CENTER_CENTER, chevron.to_string(), FontId::new(15.0, egui::FontFamily::Name("lucide-light".into())), if response.hovered() { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) });
    f.end = head.bottom() + 6.0 - 5.0;
    f.tail = 10.0;
    if !open { f.end = head.bottom() + 15.0 - f.tail; }
    open
}
fn binding(kind: Kind, row: &R) -> Option<(&'static str, VarType)> {
    if !ws::bindable(kind, row) { return None; }
    if (kind, row.key) == (Kind::PdfViewer, "proxy_url") { return None; }
    let ty = match row.f { F::Int(_) => VarType::Integer, F::Color(_) => VarType::Color, F::Text(_) | F::Long(_) | F::Path(_) | F::Icon(_) => VarType::String,
        F::Switch(_) | F::Check(_) => VarType::Boolean, _ => VarType::Double };
    Some((row.key, ty))
}
pub fn hint(kind: Kind, key: &str) -> String {
    match (kind, key) {
        (Kind::StaticMap, "key") => t!("build-panel-ff-rows-get-it-from-mapbox"),
        (Kind::StaticMap, "marker_url") => t!("build-panel-ff-rows-marker-not-resized"),
        (Kind::WebView, "html") => t!("build-panel-ff-rows-your-html-string"),
        _ => String::new(),
    }
}
fn choice_alias(kind: Kind, key: &str, value: &str) -> String {
    match (kind, key, value) {
        (Kind::GoogleMap, "marker_icon", "Asset") => "Image".into(),
        _ => value.to_string(),
    }
}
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
pub fn draw(ui: &mut Ui, ctx: &mut PanelCtx) {
    let rows = ws::rows(ctx.kind);
    let mut f = Form::begin(ui);
    let mut open = true;
    let mut i = 0;
    while i < rows.len() {
        let row = &rows[i];
        if matches!(row.f, F::Head) {
            open = head(ui, &mut f, ctx.id, &ff(row.label));
            i += 1;
            continue;
        }
        let next = rows[i..].iter().position(|r| matches!(r.f, F::Head)).map_or(rows.len(), |p| i + p);
        if open { rows_in(ui, ctx, &mut f, &rows[i..next]); }
        i = next;
    }
    f.finish(ui);
}
pub fn rows_in(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut Form, rows: &[R]) {
    let k = ctx.kind;
    let mut i = 0;
    while i < rows.len() {
        let row = &rows[i];
        if !ws::visible(ctx.props, k, row) { i += 1; continue; }
        if row.half && row.cols == 3 {
            let run: Vec<&R> = rows[i..].iter().take_while(|r| r.half && r.cols == 3).collect();
            let cap = f.line();
            for (c, r) in run.iter().enumerate() {
                let x = f.x + [0.0, 95.0, 175.0].get(c).copied().unwrap_or(175.0 + 80.0 * (c as f32 - 2.0));
                label_var(ui, x, cap, &ff(r.label), binding(k, r), ctx.id, ctx.bindings, ctx.choices);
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
            for (c, r) in run.iter().enumerate() {
                let x = if c == 0 { f.x } else { f.right_x() };
                let top = if size { cap + 20.0 } else { cap + 19.0 };
                let cell = Rect::from_min_size(pos2(x, top), vec2(HALF, FIELD));
                if size {
                    size_cell(ui, ctx, f, x, cap, r);
                    continue;
                }
                if !r.label.trim().is_empty() { label_var(ui, x, cap, &ff(r.label), binding(k, r), ctx.id, ctx.bindings, ctx.choices); }
                value_control(ui, ctx, r, cell);
            }
            i += run.len();
            continue;
        }
        one_row(ui, ctx, f, row);
        i += 1;
    }
}
fn size_cell(ui: &mut Ui, ctx: &mut PanelCtx, f: &Form, x: f32, cap: f32, r: &R) {
    let k = ctx.kind;
    label_var(ui, x, cap, &ff(r.label), binding(k, r), ctx.id, ctx.bindings, ctx.choices);
    let unit_key = format!("{}_unit", r.key);
    let mut percent = ctx.props.spec.get(&unit_key).is_some_and(|u| u == "%");
    if units(ui, Id::new(("ff-units", ctx.id, r.key)), x + HALF, cap, &mut percent) {
        if percent { ctx.props.spec.insert(unit_key.clone(), "%".into()); } else { ctx.props.spec.remove(&unit_key); }
    }
    let cell = Rect::from_min_size(pos2(x, cap + 20.0), vec2(HALF, FIELD));
    if bound_chip(ui, cell, r.key, VarType::Double, ctx.bindings) { return; }
    let raw = ws::raw(ctx.props, k, r.key);
    let value = if raw.trim() == "inf" { Some(f32::INFINITY) } else { raw.trim().parse::<f32>().ok() };
    let tip = if r.label == "Width" { t!("build-panel-ff-rows-infinity-width") } else { t!("build-panel-ff-rows-infinity-height") };
    let infinity = !matches!(k, Kind::LottieAnimation | Kind::WebView);
    if let Some(v) = size_field(ui, cell, Id::new(("ff-size", ctx.id, r.key)), value, infinity, &tip) {
        ctx.props.spec.insert(r.key.into(), match v { Some(v) if v.is_infinite() => "inf".into(), Some(v) => v.to_string(), None => String::new() });
    }
    let _ = f;
}
pub fn stored_size(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut Form, labels: bool) {
    use crate::core::model::SizeMode;
    let cap = f.line_of(20.0, FIELD);
    for (c, (label_text, key)) in [("Width", "width"), ("Height", "height")].into_iter().enumerate() {
        let x = if c == 0 { f.x } else { f.right_x() };
        let bind = if labels { crate::core::bindings::field(ctx.kind, label_text).map(|(k, t)| (k, t)) } else { None };
        label_var(ui, x, cap, &ff(label_text), bind, ctx.id, ctx.bindings, ctx.choices);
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
        let tip = if c == 0 { t!("build-panel-ff-rows-infinity-width") } else { t!("build-panel-ff-rows-infinity-height") };
        let infinity = ctx.kind != crate::core::model::Kind::WebView;
        if let Some(new) = size_field(ui, cell, Id::new(("ff-stored-size", ctx.id, key)), value, infinity, &tip) {
            let (m, val) = match new { None => (SizeMode::Auto, v), Some(x) if x.is_infinite() => (SizeMode::Fill, v), Some(x) => (SizeMode::Fixed, x) };
            if c == 0 { p.width_mode = m; p.width = val; } else { p.height_mode = m; p.height = val; }
        }
    }
}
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
            if let Some(i) = dropdown_named(ui, id, cell, options, at) { ctx.props.spec.insert(r.key.into(), options[i].to_string()); }
        }
        F::Color(_) => {
            let mut c = ws::color(ctx.props, k, r.key);
            let before = c.clone();
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(cell).layout(egui::Layout::top_down(egui::Align::Min)));
            crate::editor::property::color_chip(&mut child, ("ff-color", ctx.id, r.key), &mut c, ctx.theme, ColorRef::None);
            if c != before { ctx.props.spec.insert(r.key.into(), ws::encode_color(&c)); }
        }
        F::Text(_) => {
            let mut s = ws::text(ctx.props, k, r.key);
            if text_field(ui, cell, id, &mut s, &hint(k, r.key), 0.0).changed() { ctx.props.spec.insert(r.key.into(), s); }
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
fn one_row(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut Form, row: &R) {
    let k = ctx.kind;
    let id = Id::new(("ff-row", ctx.id, row.key));
    match row.f {
        F::Head => {}
        F::Switch(_) => {
            let cap = f.switch();
            let name = ff(row.label);
            let l = label(ui, f.x, cap, &name, color(ui, Role::FormTextMuted));
            if let Some((key, ty)) = binding(k, row) {
                let button = Rect::from_center_size(pos2(l.right() + 17.0, cap + 5.5), vec2(20.0, 20.0));
                crate::core::bindings::variable_button_at(ui, button, &name, ctx.id, key, ty, ctx.bindings, ctx.choices);
            }
            if ctx.bindings.contains_key(row.key) {
                let chip = Rect::from_min_size(pos2(f.x + f.w - HALF, cap - 11.0), vec2(HALF, FIELD));
                bound_chip(ui, chip, row.key, VarType::Boolean, ctx.bindings);
                return;
            }
            let mut v = ws::on(ctx.props, k, row.key);
            if (k, row.key) == (Kind::PdfViewer, "custom_proxy") && !ws::on(ctx.props, k, "proxy") {
                let track = Rect::from_min_max(pos2(f.x + f.w - 30.0, cap + 4.5 - 9.0), pos2(f.x + f.w, cap + 4.5 + 9.0));
                ui.painter().rect_filled(track, 9, color(ui, Role::BuildPanelWell));
                ui.painter().circle_filled(pos2(if v { track.right() - 9.0 } else { track.left() + 9.0 }, track.center().y), 7.0, color(ui, Role::BuildPanelKnobOff));
                return;
            }
            if switch(ui, id, f.x + f.w, cap + 4.5, &mut v).changed() { ctx.props.spec.insert(row.key.into(), v.to_string()); }
        }
        F::Check(_) => {
            let cap = f.custom(12.0, 26.0 + 25.0, 9.0);
            let name = ff(row.label);
            label_var(ui, f.x, cap, &name, binding(k, row), ctx.id, ctx.bindings, ctx.choices);
            let on = ws::on(ctx.props, k, row.key);
            if let Some(v) = checkbox(ui, id, f.x, cap + 26.0, on, &name) { ctx.props.spec.insert(row.key.into(), v.to_string()); }
        }
        F::Fit(_) => {
            let cap = f.custom(12.0, 24.0 + 30.0, 11.0);
            label(ui, f.x, cap, &ff(row.label), color(ui, Role::FormTextMuted));
            let current = ws::text(ctx.props, k, row.key);
            let at = ws::FIT_ICONS.iter().position(|(_, l)| *l == current).unwrap_or(2);
            if let Some(i) = fit_bar(ui, id, f.x, cap + 24.0, at) { ctx.props.spec.insert(row.key.into(), ws::FIT_ICONS[i].1.to_string()); }
        }
        F::Path(_) => {
            let text = ws::text(ctx.props, k, row.key);
            let galley = fullapp_ui::control::flutter_wrapped(ui, &text, font(13.0), color(ui, Role::FormText), f.w - 20.0);
            let lines = galley.rows.len().max(1) as f32;
            let h = (8.0 + 16.0 * lines).max(FIELD);
            let cap = f.line_of(19.0, h);
            label_var(ui, f.x, cap, &ff(row.label), binding(k, row), ctx.id, ctx.bindings, ctx.choices);
            let field = Rect::from_min_size(pos2(f.x, cap + 19.0), vec2(f.w, h));
            if let Some((key, ty)) = binding(k, row) { if bound_chip(ui, Rect::from_min_size(field.min, vec2(f.w, FIELD)), key, ty, ctx.bindings) { return; } }
            let focused = ui.memory(|m| m.has_focus(id));
            frame(ui, field, Color32::TRANSPARENT, focused);
            let mut s = text;
            let pad = (h - 16.0 * lines) / 2.0;
            let inner = Rect::from_min_max(pos2(field.left() + 10.0, field.top() + pad), pos2(field.right() - 10.0, field.bottom() - pad));
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner));
            let mut layouter = |ui: &Ui, buf: &dyn egui::TextBuffer, wrap: f32| fullapp_ui::control::flutter_wrapped(ui, buf.as_str(), font(13.0), color(ui, Role::FormText), wrap);
            let response = child.add_sized(inner.size(), egui::TextEdit::multiline(&mut s).id(id).frame(false).margin(egui::Margin::ZERO).desired_rows(1).layouter(&mut layouter));
            if response.changed() { ctx.props.spec.insert(row.key.into(), s.replace(['\n', '\r'], "")); }
        }
        F::Long(_) if k == Kind::GoogleMap => {
            let cap = f.line();
            label_var(ui, f.x, cap, &ff(row.label), None, ctx.id, ctx.bindings, ctx.choices);
            let cell = f.full(cap + 19.0);
            if bound_chip(ui, cell, row.key, VarType::String, ctx.bindings) { return; }
            unset_box(ui, cell);
            let response = ui.interact(cell, Id::new(("ff-variable-box", ctx.id, row.key)), Sense::click());
            crate::core::bindings::variable_popup(ui, &response, ctx.id, row.key, VarType::String, ctx.bindings, ctx.choices);
        }
        F::Note => {
            let cap = f.custom(4.0, 12.0, 10.0);
            ui.painter().text(pos2(f.x, cap - INK), Align2::LEFT_TOP, ff(row.label), font(12.0), color(ui, Role::FormTextMuted));
        }
        F::Size => stored_size(ui, ctx, f, true),
        F::RiveArtboard(_) => {
            let cap = f.line();
            label(ui, f.x, cap, &ff(row.label), color(ui, Role::FormTextMuted));
            let current = ws::text(ctx.props, k, row.key);
            let state = crate::render::rive::file::contents(ui.ctx(), &ws::text(ctx.props, k, "path"));
            let names: Vec<String> = match &state { crate::render::rive::file::State::Ready(boards) => boards.iter().map(|b| b.name.clone()).collect(), _ => vec![current.clone()] };
            let options: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
            let at = options.iter().position(|o| *o == current).unwrap_or(0);
            if let Some(i) = dropdown_shown(ui, id, f.full(cap + 19.0), &options, at, Some(&current)) { ctx.props.spec.insert(row.key.into(), options[i].to_string()); }
        }
        F::RiveAnimations(_) => rive_animations(ui, ctx, f, row),
        _ => {
            let cap = f.line();
            if !row.label.trim().is_empty() { label_var(ui, f.x, cap, &ff(row.label), binding(k, row), ctx.id, ctx.bindings, ctx.choices); }
            let half = ws::plain_half(k, row.key);
            let cell = if half { f.left(cap + 19.0) } else { f.full(cap + 19.0) };
            value_control(ui, ctx, row, cell);
        }
    }
}
pub fn sub_title(ui: &mut Ui, f: &mut Form, node: u64, title: &str, gap: f32, fold: bool) -> (bool, f32) {
    let cap = f.end + gap;
    let row = Rect::from_min_max(pos2(f.x, cap - 6.0), pos2(f.x + f.w, cap + 16.0));
    let id = Id::new(("ff-sub", node, title));
    let mut open = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(true);
    let response = ui.interact(row, id.with("click"), if fold { Sense::click() } else { Sense::hover() });
    if fold && response.clicked() { open = !open; ui.data_mut(|d| d.insert_temp(id, open)); }
    ui.painter().text(pos2(f.x, cap - INK), Align2::LEFT_TOP, title, FontId::new(crate::editor::property::SECTION_TITLE, crate::render::bold_family()), color(ui, Role::FormText));
    if fold {
        let chevron = if open { fullapp_ui::control::icon::CHEVRON_DOWN } else { fullapp_ui::control::icon::CHEVRON_RIGHT };
        ui.painter().text(pos2(f.x + f.w - 8.0, cap + 5.0), Align2::CENTER_CENTER, chevron.to_string(), FontId::new(15.0, egui::FontFamily::Name("lucide-light".into())), if response.hovered() { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) });
    }
    f.end = cap + 10.0;
    f.tail = 10.0;
    (open, cap)
}
fn rive_animations(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut Form, row: &R) {
    let k = ctx.kind;
    let (open, title) = sub_title(ui, f, ctx.id, &ff(row.label), 18.0, true);
    if !open { return; }
    let state = crate::render::rive::file::contents(ui.ctx(), &ws::text(ctx.props, k, "path"));
    let mut chosen: Vec<String> = ws::text(ctx.props, k, row.key).split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
    let names = match &state {
        crate::render::rive::file::State::Ready(boards) => {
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
    ui.painter().rect_filled(button, 8, if response.hovered() { color(ui, Role::BuildPanelButtonHover) } else { color(ui, Role::BuildPanelButton) });
    ui.painter().text(button.center(), Align2::CENTER_CENTER, ff("Preview Animations"), FontId::new(13.0, crate::render::bold_family()), color(ui, Role::AccentText));
    if response.clicked() {
        let on = ws::on(ctx.props, k, "preview");
        ctx.props.spec.insert("preview".into(), (!on).to_string());
    }
    f.end = button.bottom();
    f.tail = 10.0;
}
#[allow(clippy::too_many_arguments)]
pub fn border_radius(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut Form, key: &'static str, locked_default: bool, copy: bool) {
    use fullapp_ui::control::icon;
    let node = ctx.id;
    let lock_id = Id::new(("ff-radius-locked", node, key));
    let mut locked = ui.data(|d| d.get_temp::<bool>(lock_id)).unwrap_or(locked_default);
    let cap = if locked { f.custom(14.0, 53.0, 10.0) } else { f.custom(14.0, 94.0, 10.0) };
    let radius_name = ff("Border Radius");
    label(ui, f.x, cap, &radius_name, color(ui, Role::FormTextMuted));
    let narrow = if ctx.kind == crate::core::model::Kind::Button { 12.0 } else { 0.0 };
    let right = f.x + f.w - narrow;
    let icons: Vec<(char, String)> = if copy { vec![(icon::COPY, t!("copy")), ('\u{e0f3}', t!("build-panel-ff-rows-radius-token")), ('\u{e148}', t!("build-panel-ff-rows-reset-border-radius"))] }
        else { vec![('\u{e0f3}', t!("build-panel-ff-rows-radius-token")), ('\u{e148}', t!("build-panel-ff-rows-reset-border-radius"))] };
    let n = icons.len();
    let mut reset = false;
    for (i, (glyph, tip)) in icons.iter().enumerate() {
        let c = pos2(right - 15.0 - 30.0 * (n - 1 - i) as f32, cap + 5.5);
        let response = ui.interact(Rect::from_center_size(c, vec2(22.0, 22.0)), Id::new(("ff-radius-icon", node, key, i)), Sense::click()).on_hover_text(tip.as_str());
        ui.painter().text(c, Align2::CENTER_CENTER, glyph.to_string(), fullapp_ui::control::lucide(14.0), if response.hovered() { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) });
        if i + 1 == n && response.clicked() { reset = true; }
    }
    let well = if copy { Rect::from_min_size(pos2(f.x + 111.0 - narrow, cap - 6.0), vec2(78.0, 23.0)) } else { Rect::from_min_size(pos2(f.x + 132.0, cap - 6.0), vec2(80.0, 23.0)) };
    ui.painter().rect_filled(well, 7, color(ui, Role::BuildPanelFineWell));
    for (i, (glyph, value, tip)) in [(icon::LOCK_OPEN, false, t!("build-panel-ff-rows-each-corner")), (icon::LOCK, true, t!("build-panel-ff-rows-all-corners"))].into_iter().enumerate() {
        let cell = Rect::from_min_size(pos2(well.left() + 1.0 + (well.width() - 2.0) / 2.0 * i as f32, well.top() + 1.0), vec2((well.width() - 2.0) / 2.0, well.height() - 2.0));
        let on = locked == value;
        let response = ui.interact(cell, Id::new(("ff-radius-lock", node, key, i)), Sense::click()).on_hover_text(tip.as_str());
        if on { ui.painter().rect_filled(cell, 6, color(ui, Role::FormSurface)); }
        ui.painter().text(cell.center(), Align2::CENTER_CENTER, glyph.to_string(), fullapp_ui::control::lucide(14.0), if on || response.hovered() { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) });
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
            crate::core::bindings::variable_button_at(ui, button, &radius_name, node, key, VarType::Double, ctx.bindings, ctx.choices);
        }
    } else {
        let mark = Rect::from_min_size(pos2(f.x + 113.0, cap + 33.0), vec2(49.0, 49.0));
        let s = Stroke::new(2.0, color(ui, Role::BuildPanelCornerMark));
        for (corner, dx, dy) in [(mark.left_top(), 1.0, 1.0), (mark.right_top(), -1.0, 1.0), (mark.left_bottom(), 1.0, -1.0), (mark.right_bottom(), -1.0, -1.0)] {
            ui.painter().line_segment([corner, corner + vec2(19.0 * dx, 0.0)], s);
            ui.painter().line_segment([corner, corner + vec2(0.0, 19.0 * dy)], s);
        }
        let mut changed = false;
        for (slot, (cx, cy)) in [(0usize, (0.0, 0.0)), (1, (1.0, 0.0)), (2, (0.0, 1.0)), (3, (1.0, 1.0))] {
            let cell = Rect::from_min_size(pos2(f.x + cx * 170.0, cap + 22.0 + cy * 40.0), vec2(106.0, FIELD));
            let bkey = crate::widget::RADIUS_KEYS[slot];
            if bound_chip(ui, cell, bkey, VarType::Double, ctx.bindings) { continue; }
            let shown = values[slot].map(|v| decimal(v as f64)).unwrap_or_default();
            if let Some(t) = number_field(ui, cell, Id::new(("ff-radius-corner", node, key, slot)), &shown, 26.0) {
                values[slot] = t.parse().ok();
                changed = true;
            }
            let button = Rect::from_center_size(pos2(cell.right() - 20.0, cell.center().y), vec2(20.0, 20.0));
            crate::core::bindings::variable_button_at(ui, button, &radius_name, node, bkey, VarType::Double, ctx.bindings, ctx.choices);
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
pub fn color_cell(ui: &mut Ui, cell: Rect, salt: impl std::hash::Hash, c: &ColorRef, theme: &crate::core::model::Theme, default: ColorRef, lower: bool) -> Option<ColorRef> {
    let mut v = c.clone();
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(cell.translate(vec2(0.0, 1.0))).layout(egui::Layout::top_down(egui::Align::Min)));
    if lower { child.data_mut(|d| d.insert_temp(Id::new("color_chip_lower"), true)); }
    crate::editor::property::color_chip(&mut child, salt, &mut v, theme, default);
    if lower { child.data_mut(|d| d.remove::<bool>(Id::new("color_chip_lower"))); }
    (v != *c).then_some(v)
}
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
pub fn bold_switch(ui: &mut Ui, f: &mut Form, id: Id, title: &str, on: bool, chevron: bool) -> Option<bool> {
    let cap = f.switch();
    ui.painter().text(pos2(f.x, cap - INK), Align2::LEFT_TOP, title, FontId::new(crate::editor::property::SECTION_TITLE, crate::render::bold_family()), color(ui, Role::FormText));
    let right = if chevron { f.x + f.w - 22.0 } else { f.x + f.w };
    let mut v = on;
    let changed = switch(ui, id, right, cap + 4.5, &mut v).changed();
    if chevron {
        let chevron = if v { fullapp_ui::control::icon::CHEVRON_DOWN } else { fullapp_ui::control::icon::CHEVRON_RIGHT };
        ui.painter().text(pos2(f.x + f.w - 8.0, cap + 5.0), Align2::CENTER_CENTER, chevron.to_string(), FontId::new(15.0, egui::FontFamily::Name("lucide-light".into())), color(ui, Role::FormTextMuted));
    }
    changed.then_some(v)
}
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
        let g = crate::render::text_engine::fonts::google_family(family)?;
        let file = g.files.iter().find(|f| f.weight == 400 && !f.italic).or(g.files.first())?;
        crate::render::text_engine::fonts::FontStore::default().bytes(file).ok()
    }).clone()?;
    ctx.add_font(egui::epaint::text::FontInsert::new(&name, egui::FontData::from_owned(bytes),
        vec![egui::epaint::text::InsertFontFamily { family: egui::FontFamily::Name(name.clone().into()), priority: egui::epaint::text::FontPriority::Highest }]));
    ctx.data_mut(|d| d.insert_temp(key, pass));
    None
}
