use crate::core::bindings::{Bindings, Choice};
use crate::editor::property::column_props::{label_at, switch, tip};
use crate::core::model::{ColorRef, SizeMode, Theme, VarType, WidgetProps};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use crate::editor::tone::ff;
use egui::{Align2, Color32, CornerRadius, FontId, Id, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

pub const HALF: f32 = 132.0;
pub const GAP: f32 = 12.0;
pub const GEAR: f32 = 12.0;
pub const SWITCH_GEAR: f32 = 16.0;
pub const FIELD: f32 = 20.0;
pub const LIST: f32 = 19.0;
pub struct Strip<'b> {
    pub x: f32,
    pub w: f32,
    pub top: f32,
    pub ink: f32,
    pub node: u64,
    pub bindings: &'b mut Bindings,
    pub choices: &'b [Choice],
}
impl<'b> Strip<'b> {
    pub fn new(ui: &mut Ui, node: u64, bindings: &'b mut Bindings, choices: &'b [Choice], first: f32) -> Self {
        ui.spacing_mut().item_spacing.y = 0.0;
        let top = ui.cursor().top();
        Strip { x: ui.max_rect().left(), w: ui.available_width(), top, ink: top + first, node, bindings, choices }
    }

    pub fn right(&self) -> f32 { self.x + HALF + GAP }

    pub fn finish(&self, ui: &mut Ui, below: f32) {
        let h = self.ink + below - self.top;
        let (_, _) = ui.allocate_exact_size(vec2(self.w, h.max(0.0)), Sense::hover());
    }

    pub fn label(&mut self, ui: &mut Ui, x: f32, text: &str, binding: Option<(&'static str, VarType)>, tip_text: &str) -> Rect {
        label_line(ui, self.ink, x, text, binding, tip_text, self.node, self.bindings, self.choices, GEAR)
    }

    pub fn field_rect(&self, x: f32, w: f32) -> Rect { Rect::from_min_size(pos2(x, self.ink + FIELD), vec2(w, 32.0)) }

    pub fn list_rect(&self) -> Rect { Rect::from_min_size(pos2(self.x, self.ink + LIST), vec2(self.w, 32.0)) }

    pub fn bound(&mut self, ui: &mut Ui, rect: Rect, key: &str) -> bool { bound_chip(ui, rect, key, self.bindings) }

    pub fn switch(&mut self, ui: &mut Ui, text: &str, binding: Option<(&'static str, VarType)>, tip_text: &str, on: &mut bool) -> bool {
        label_line(ui, self.ink, self.x, text, binding, tip_text, self.node, self.bindings, self.choices, SWITCH_GEAR);
        let id = Id::new(("strip-switch", self.node, text));
        switch(ui, id, self.x + self.w, self.ink + 5.0, on).changed()
    }

    pub fn double(&mut self, ui: &mut Ui, x: f32, w: f32, key: Option<&str>, salt: &str, value: &mut f32) -> bool {
        let rect = self.field_rect(x, w);
        if key.is_some_and(|k| self.bound(ui, rect, k)) { return false; }
        double_field(ui, rect, Id::new(("strip-double", self.node, salt)), value)
    }

    pub fn integer(&mut self, ui: &mut Ui, x: f32, w: f32, key: Option<&str>, salt: &str, value: &mut u32) -> bool {
        let rect = self.field_rect(x, w);
        if key.is_some_and(|k| self.bound(ui, rect, k)) { return false; }
        integer_field(ui, rect, Id::new(("strip-int", self.node, salt)), value)
    }

    pub fn optional(&mut self, ui: &mut Ui, x: f32, w: f32, key: Option<&str>, salt: &str, hint: &str, value: &mut Option<f32>) -> bool {
        let rect = self.field_rect(x, w);
        if key.is_some_and(|k| self.bound(ui, rect, k)) { return false; }
        optional_field(ui, rect, Id::new(("strip-opt", self.node, salt)), hint, value)
    }

    pub fn select(&mut self, ui: &mut Ui, salt: &str, options: &[&str], selected: usize) -> Option<usize> {
        list(ui, Id::new(("strip-select", self.node, salt)), self.list_rect(), options, selected)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn color(&mut self, ui: &mut Ui, x: f32, key: Option<&str>, salt: &str, c: &mut ColorRef, theme: &Theme, cleared: ColorRef, clear: bool) -> bool {
        let rect = Rect::from_min_size(pos2(x, self.ink + 19.0), vec2(HALF, 32.0));
        if key.is_some_and(|k| self.bound(ui, rect, k)) { return false; }
        color_field(ui, rect, Id::new(("strip-color", self.node, salt)), c, theme, cleared, clear)
    }

    pub fn size(&mut self, ui: &mut Ui, x: f32, w: f32, label: &str, key: &'static str, p: &mut WidgetProps, binding: bool) -> bool {
        let ty = VarType::Double;
        self.label(ui, x, label, binding.then_some((key, ty)), "");
        let unit_key = format!("{key}_unit");
        let mut percent = p.spec.get(&unit_key).is_some_and(|u| u == "%");
        let mut changed = false;
        if let Some(pct) = units(ui, Id::new(("strip-units", self.node, key)), x + w, self.ink, percent) { percent = pct; changed = true; }
        let rect = self.field_rect(x, w);
        let (mode, v) = if key == "width" { (p.width_mode, p.width) } else { (p.height_mode, p.height) };
        if !(binding && self.bound(ui, rect, key)) {
            let mut value = match mode { SizeMode::Auto => None, SizeMode::Fixed => Some(v), SizeMode::Fill => Some(f32::INFINITY) };
            if size_field(ui, rect, Id::new(("strip-size", self.node, key)), label, &mut value) {
                let (m, val) = match value { None => (SizeMode::Auto, v), Some(x) if x.is_infinite() => (SizeMode::Fill, v), Some(x) => (SizeMode::Fixed, x) };
                if key == "width" { p.width_mode = m; p.width = val; } else { p.height_mode = m; p.height = val; }
                changed = true;
            }
        }
        if changed { if percent { p.spec.insert(unit_key, "%".into()); } else { p.spec.remove(&unit_key); } }
        changed
    }

    pub fn size_pair(&mut self, ui: &mut Ui, p: &mut WidgetProps, binding: bool) -> bool {
        let a = self.size(ui, self.x, HALF, &ff("Width"), "width", p, binding);
        let right = self.right();
        let b = self.size(ui, right, HALF, &ff("Height"), "height", p, binding);
        a || b
    }

    pub fn head(&mut self, ui: &mut Ui, text: &str) -> Rect {
        ui.painter().text(pos2(self.x, self.ink - 3.0), Align2::LEFT_TOP, text, FontId::new(12.5, crate::render::bold_family()), color(ui, Role::FormText))
    }

    pub fn padding(&mut self, ui: &mut Ui, lines: &[&str], salt: &str, bar_x: f32, frame_gap: f32, value: &mut [f32; 4], tokens: &[(String, f32)]) -> f32 {
        for (i, line) in lines.iter().enumerate() { label_at(ui, self.x, self.ink + 19.0 * i as f32, line, color(ui, Role::FormTextMuted)); }
        let id = Id::new(("strip-padding", self.node, salt));
        let mid = self.ink + 5.0 + 9.5 * (lines.len().max(1) - 1) as f32;
        let row = Rect::from_min_size(pos2(self.x, mid - 12.0), vec2(self.w, 24.0));
        let uniform = crate::editor::property::common_props::padding_bar(ui, id, row, bar_x, value, tokens);
        if uniform {
            let r = Rect::from_min_size(pos2(self.x, self.ink + frame_gap), vec2(self.w, 32.0));
            crate::editor::property::common_props::padding_uniform(ui, id, r, value);
            r.bottom()
        } else {
            let r = Rect::from_min_size(pos2(self.x, self.ink + frame_gap), vec2(self.w, 130.0));
            crate::editor::property::common_props::padding_frame(ui, id, r, value);
            r.bottom()
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn label_line(ui: &mut Ui, ink: f32, x: f32, label: &str, binding: Option<(&'static str, VarType)>, tip_text: &str, node: u64, bindings: &mut Bindings, choices: &[Choice], gear: f32) -> Rect {
    let r = label_at(ui, x, ink, label, color(ui, Role::FormTextMuted));
    if let Some((key, ty)) = binding {
        let button = Rect::from_center_size(pos2(r.right() + gear, ink + 6.0), vec2(20.0, 21.0));
        crate::core::bindings::variable_button_at(ui, button, label, node, key, ty, bindings, choices);
    }
    let hover = ui.interact(r, Id::new(("strip-label", node, label, x as i32)), Sense::hover());
    if !tip_text.is_empty() { tip(ui, hover.id, r, r, tip_text, 279.0, false); }
    r
}

pub fn bound_chip(ui: &mut Ui, rect: Rect, key: &str, bindings: &mut Bindings) -> bool {
    let Some(binding) = bindings.get(key).cloned() else { return false };
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    let chip = crate::core::bindings::chip(&mut child, key, crate::core::bindings::type_glyph(binding.ty.unwrap_or(VarType::String), false), &crate::core::bindings::describe(&binding), false);
    if chip.removed { bindings.remove(key); }
    true
}

fn text_field(ui: &mut Ui, rect: Rect, id: Id, shown: &str, hint: &str, end: f32, lift: f32) -> Option<String> {
    let edit_id = id.with("text");
    let focused = ui.memory(|m| m.has_focus(edit_id));
    if (hint == "Unset" || hint == ff("Unset")) && shown.is_empty() && !focused { ui.painter().rect_filled(rect, 8, color(ui, Role::BuildPanelFineWell)); }
    ui.painter().rect_stroke(rect, 8, Stroke::new(1.0, if focused { color(ui, Role::Accent) } else { color(ui, Role::BuildPanelEdge) }), StrokeKind::Inside);
    let mut text: String = if focused { ui.data(|d| d.get_temp(id)).unwrap_or_else(|| shown.to_string()) } else { shown.to_string() };
    let inner = Rect::from_min_max(pos2(rect.left() + 11.0, rect.top() - lift), pos2(rect.right() - end, rect.bottom() - lift));
    let response = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center))).scope(|ui| {
        ui.visuals_mut().override_text_color = Some(color(ui, Role::FormText));
        ui.add(egui::TextEdit::singleline(&mut text).id(edit_id).frame(false).margin(egui::Margin::ZERO).font(FontId::proportional(13.0))
            .desired_width(inner.width()).hint_text(egui::RichText::new(hint).color(color(ui, Role::FormTextMuted)).size(13.0)))
    }).inner;
    let edited = response.changed().then(|| text.clone());
    if response.has_focus() { ui.data_mut(|d| d.insert_temp(id, text)); } else { ui.data_mut(|d| d.remove::<String>(id)); }
    edited
}

fn shown_f32(v: f32) -> String { crate::render::shaders::dart_double(v.to_string().parse::<f64>().unwrap_or(v as f64)) }

pub fn double_field(ui: &mut Ui, rect: Rect, id: Id, value: &mut f32) -> bool {
    let shown = shown_f32(*value);
    match text_field(ui, rect, id, &shown, "", 10.0, 1.0) {
        Some(t) => match crate::editor::property::number_text(&t).trim().parse::<f32>() { Ok(v) if v.is_finite() => { *value = v; true } _ => false },
        None => false,
    }
}

pub fn integer_field(ui: &mut Ui, rect: Rect, id: Id, value: &mut u32) -> bool {
    match text_field(ui, rect, id, &value.to_string(), "", 10.0, 1.0) {
        Some(t) => match t.trim().parse::<f64>() { Ok(v) if v.is_finite() && v >= 0.0 => { *value = v.round().min(u32::MAX as f64) as u32; true } _ => false },
        None => false,
    }
}

pub fn optional_field(ui: &mut Ui, rect: Rect, id: Id, hint: &str, value: &mut Option<f32>) -> bool {
    let shown = value.map(shown_f32).unwrap_or_default();
    match text_field(ui, rect, id, &shown, hint, 10.0, 1.0) {
        Some(t) if t.trim().is_empty() => { *value = None; true }
        Some(t) => match crate::editor::property::number_text(&t).trim().parse::<f32>() { Ok(v) if v.is_finite() && v >= 0.0 => { *value = Some(v); true } _ => false },
        None => false,
    }
}

pub fn units(ui: &mut Ui, id: Id, right: f32, ink: f32, percent: bool) -> Option<bool> {
    let well = Rect::from_min_size(pos2(right - 50.0, ink - 4.0), vec2(50.0, 20.0));
    ui.painter().rect_filled(well, 5, color(ui, Role::BuildPanelStripWell));
    let mut picked = None;
    for (i, (text, pct)) in [("PX", false), ("%", true)].into_iter().enumerate() {
        let cell = Rect::from_min_size(pos2(well.left() + 2.0 + 24.0 * i as f32, well.top() + 3.0), vec2(24.0, 14.0));
        let response = ui.interact(cell, id.with(i), Sense::click());
        let on = percent == pct;
        if on { ui.painter().rect_filled(cell, 3, color(ui, Role::FormSurface)); }
        ui.painter().text(cell.center() - vec2(0.0, 1.0), Align2::CENTER_CENTER, text, FontId::new(10.0, crate::render::bold_family()), if on { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) });
        if response.clicked() && !on { picked = Some(pct); }
    }
    picked
}

pub fn size_field(ui: &mut Ui, rect: Rect, id: Id, label: &str, value: &mut Option<f32>) -> bool {
    let shown = match value { Some(v) if v.is_infinite() => "inf".to_string(), Some(v) => shown_f32(*v), None => String::new() };
    let mut changed = false;
    if let Some(t) = text_field(ui, rect, id, &shown, "", 30.0, 0.0) {
        let t = t.trim();
        if t.is_empty() { *value = None; changed = true; }
        else if t == "inf" { *value = Some(f32::INFINITY); changed = true; }
        else if let Ok(v) = crate::editor::property::number_text(t).parse::<f32>() { if v.is_finite() { *value = Some(v); changed = true; } }
    }
    let infinite = value.is_some_and(|v| v.is_infinite());
    let button = Rect::from_center_size(pos2(rect.right() - 14.0, rect.center().y), vec2(22.0, 22.0));
    let response = ui.interact(button, id.with("inf"), Sense::click());
    ui.painter().text(button.center(), Align2::CENTER_CENTER, "∞", FontId::proportional(15.0), if response.hovered() { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) });
    let tip_text = if label == "Width" || label == ff("Width") { t!("build-panel-ff-rows-infinity-width") } else { t!("build-panel-ff-rows-infinity-height") };
    tip(ui, response.id, button, button, &tip_text, 279.0, false);
    if response.clicked() { *value = if infinite { None } else { Some(f32::INFINITY) }; changed = true; }
    changed
}

pub fn color_field(ui: &mut Ui, rect: Rect, id: Id, c: &mut ColorRef, theme: &Theme, cleared: ColorRef, clear: bool) -> bool {
    let shown = match c {
        ColorRef::Theme(n) => n.clone(),
        ColorRef::Custom([255, 255, 255, 255]) => ff("White"),
        ColorRef::Custom([0, 0, 0, 255]) => ff("Black"),
        ColorRef::Custom([_, _, _, 0]) => ff("Transparent"),
        ColorRef::Custom(v) => format!("#{:02X}{:02X}{:02X}", v[0], v[1], v[2]),
        ColorRef::None => ff("Unset"),
    };
    let unset = *c == ColorRef::None;
    let swatch = match c {
        ColorRef::Theme(n) => crate::render::c32(theme.color(n, false)),
        ColorRef::Custom(v) => crate::render::c32(*v),
        ColorRef::None => Color32::TRANSPARENT,
    };
    let response = ui.interact(rect, id, Sense::click());
    let painter = ui.painter();
    painter.rect_stroke(rect, 8, Stroke::new(1.0, color(ui, Role::BuildPanelEdge)), StrokeKind::Inside);
    let sw = Rect::from_min_size(pos2(rect.left() + 9.0, rect.center().y - 8.0), vec2(16.0, 16.0));
    if unset { painter.rect_stroke(sw, 4, Stroke::new(1.0, color(ui, Role::BuildPanelEdge)), StrokeKind::Inside); } else { painter.rect(sw, 4, swatch, Stroke::new(1.0, color(ui, Role::BuildPanelSwatchEdge)), StrokeKind::Inside); }
    let has_x = clear && !unset;
    let room = rect.width() - 33.0 - if has_x { 26.0 } else { 8.0 };
    let font = FontId::proportional(13.0);
    let mut label = shown.clone();
    while label.chars().count() > 1 && painter.layout_no_wrap(format!("{label}..."), font.clone(), color(ui, Role::FormText)).size().x > room { label.pop(); }
    if label != shown { label = format!("{}...", label.trim_end()); }
    painter.text(pos2(rect.left() + 33.0, rect.center().y - 1.0), Align2::LEFT_CENTER, &label, font, if unset { color(ui, Role::FormTextMuted) } else { color(ui, Role::FormText) });
    let x = Rect::from_center_size(pos2(rect.right() - 16.0, rect.center().y), vec2(20.0, 20.0));
    if has_x { painter.text(x.center(), Align2::CENTER_CENTER, fullapp_ui::control::icon::X.to_string(), fullapp_ui::lucide(14.0), color(ui, Role::FormTextMuted)); }
    let on_x = has_x && ui.input(|i| i.pointer.interact_pos()).is_some_and(|p| x.contains(p));
    let popup = id.with("popup");
    let mut changed = false;
    if response.clicked() && on_x { *c = cleared; changed = true; } else if response.clicked() { egui::Popup::toggle_id(ui.ctx(), popup); }
    egui::Popup::from_response(&response).id(popup).open_memory(None).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        ui.set_min_width(220.0);
        for tc in &theme.colors {
            ui.horizontal(|ui| {
                let (sr, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                ui.painter().rect_filled(sr, CornerRadius::same(3), crate::render::c32(tc.light));
                if ui.selectable_label(*c == ColorRef::Theme(tc.name.clone()), &tc.name).clicked() { *c = ColorRef::Theme(tc.name.clone()); changed = true; }
            });
        }
    });
    changed
}

pub fn icon_bar(ui: &mut Ui, id: Id, rect: Rect, glyphs: &[char], tips: &[&str], selected: usize, turned: bool) -> Option<usize> {
    let painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::same(8), color(ui, Role::BuildPanelStripWell));
    let n = glyphs.len().max(1) as f32;
    let w = (rect.width() - 4.0) / n;
    let mut picked = None;
    for (i, glyph) in glyphs.iter().enumerate() {
        let cell = Rect::from_min_size(pos2(rect.left() + 2.0 + w * i as f32, rect.top() + 2.0), vec2(w, rect.height() - 4.0));
        let response = ui.interact(cell, id.with(i), Sense::click());
        let on = i == selected;
        if on { painter.rect_filled(cell, CornerRadius::same(6), color(ui, Role::FormSurface)); }
        let tint = if on || response.hovered() { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) };
        let galley = painter.layout_no_wrap(glyph.to_string(), fullapp_ui::lucide(14.0), tint);
        let size = galley.size();
        let c = cell.center();
        if turned {
            painter.add(egui::epaint::TextShape::new(pos2(c.x + size.y / 2.0, c.y - size.x / 2.0), galley, tint).with_angle(std::f32::consts::FRAC_PI_2));
        } else {
            painter.galley(c - size / 2.0, galley, tint);
        }
        response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, on, tips.get(i).copied().unwrap_or_default()));
        tip(ui, id.with(("tip", i)), cell, Rect::from_x_y_ranges(cell.x_range(), rect.y_range()), tips.get(i).copied().unwrap_or_default(), 350.0, true);
        if response.clicked() && !on { picked = Some(i); }
    }
    picked
}

pub fn checkbox(ui: &mut Ui, id: Id, x: f32, cy: f32, text: &str, on: &mut bool) -> bool {
    let b = Rect::from_min_size(pos2(x, cy - 8.0), vec2(16.0, 16.0));
    let label = ui.painter().text(pos2(b.right() + 8.0, cy), Align2::LEFT_CENTER, text, FontId::proportional(13.0), color(ui, Role::FormTextMuted));
    let response = ui.interact(b.union(label).expand(2.0), id, Sense::click());
    if *on {
        ui.painter().rect_filled(b, 4, color(ui, Role::FormAccent));
        let pts = [pos2(b.left() + 3.5, b.center().y), pos2(b.left() + 6.5, b.bottom() - 4.0), pos2(b.right() - 3.5, b.top() + 4.0)];
        ui.painter().line(pts.to_vec(), Stroke::new(1.6, color(ui, Role::AccentText)));
    } else {
        ui.painter().rect_stroke(b, 4, Stroke::new(1.0, color(ui, Role::TextFaint)), StrokeKind::Inside);
    }
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, *on, text));
    if response.clicked() { *on = !*on; return true; }
    false
}

pub fn reset(ui: &mut Ui, id: Id, center: egui::Pos2, tip_text: &str) -> bool {
    crate::editor::property::common_props::icon_button(ui, center, '\u{e148}', fullapp_ui::lucide(14.0), id, tip_text).clicked()
}

pub fn list(ui: &mut Ui, id: Id, rect: Rect, options: &[&str], selected: usize) -> Option<usize> {
    let open_id = id.with("open");
    let text_id = id.with("text");
    let open = ui.data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));
    let current = options.get(selected).copied().unwrap_or_default();
    let painter = ui.painter().clone();
    let mut picked = None;
    let mid = rect.center().y - 1.0;
    if !open {
        let response = ui.interact(rect, id, Sense::click());
        painter.rect(rect, CornerRadius::same(8), color(ui, Role::BuildPanelStripBoxFill), Stroke::new(1.0, color(ui, Role::BuildPanelEdge)), StrokeKind::Inside);
        painter.text(pos2(rect.left() + 11.0, mid), Align2::LEFT_CENTER, current, FontId::proportional(13.0), color(ui, Role::FormText));
        painter.text(pos2(rect.right() - 14.5, rect.center().y), Align2::CENTER_CENTER, fullapp_ui::control::icon::CHEVRON_DOWN.to_string(), fullapp_ui::lucide(14.0), color(ui, Role::FormTextMuted));
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::ComboBox, true, current));
        if !response.clicked() { return None; }
        ui.data_mut(|d| { d.insert_temp(open_id, true); d.insert_temp(text_id, current.to_string()); d.insert_temp(id.with("focus"), true); });
    }
    painter.rect(rect, CornerRadius::same(8), color(ui, Role::BuildPanelOpenFill), Stroke::new(1.5, color(ui, Role::BuildPanelFocus)), StrokeKind::Inside);
    let mut text: String = ui.data(|d| d.get_temp(text_id)).unwrap_or_else(|| current.to_string());
    let edit_rect = Rect::from_min_max(pos2(rect.left() + 10.0, rect.top()), pos2(rect.right() - 30.0, rect.bottom() - 2.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(edit_rect).layout(egui::Layout::top_down(egui::Align::Min)));
    let edit = child.add(egui::TextEdit::singleline(&mut text).id(id.with("edit")).frame(false).font(FontId::proportional(13.0)).text_color(color(ui, Role::FormText)).vertical_align(egui::Align::Center)
        .margin(vec2(0.0, 0.0)).desired_width(edit_rect.width()).min_size(edit_rect.size()));
    if ui.data(|d| d.get_temp::<bool>(id.with("focus")).unwrap_or(false)) && !ui.input(|i| i.pointer.any_click() || i.pointer.any_released()) {
        edit.request_focus();
        ui.data_mut(|d| d.remove::<bool>(id.with("focus")));
    }
    let clear = Rect::from_center_size(pos2(rect.right() - 15.0, rect.center().y), vec2(20.0, 20.0));
    let clear_response = ui.interact(clear, id.with("clear"), Sense::click());
    painter.text(clear.center(), Align2::CENTER_CENTER, fullapp_ui::control::icon::X.to_string(), fullapp_ui::lucide(14.0), if clear_response.hovered() { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) });
    if clear_response.clicked() { text.clear(); ui.memory_mut(|m| m.request_focus(id.with("edit"))); }
    let query = text.trim().to_lowercase();
    let shown: Vec<usize> = (0..options.len()).filter(|i| text == current || query.is_empty() || options[*i].to_lowercase().contains(&query)).collect();
    let visible = shown.len().min(8) as f32;
    let area_rect = Rect::from_min_size(pos2(rect.left(), rect.bottom() + 4.0), vec2(rect.width(), visible * 30.0 + 7.0));
    let area = egui::Area::new(id.with("list")).order(egui::Order::Foreground).fixed_pos(area_rect.min).show(ui.ctx(), |ui| {
        let p = ui.painter();
        p.add(egui::epaint::Shadow { offset: [0, 4], blur: 12, spread: 0, color: color(ui, Role::Shadow) }.as_shape(area_rect, 8));
        p.rect(area_rect, CornerRadius::same(8), color(ui, Role::FormSurface), Stroke::new(1.0, color(ui, Role::BuildPanelPopupEdge)), StrokeKind::Inside);
        let (inner, _) = ui.allocate_exact_size(area_rect.size(), Sense::hover());
        let rows = Rect::from_min_size(inner.min + vec2(4.0, 5.0), vec2(inner.width() - 8.0, visible * 30.0));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rows));
        egui::ScrollArea::vertical().id_salt(id.with("scroll")).max_height(visible * 30.0).show(&mut child, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for &i in &shown {
                let (row, response) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
                if response.hovered() { ui.painter().rect_filled(row, CornerRadius::same(6), color(ui, Role::FormHover)); }
                ui.painter().text(pos2(row.left() + 13.0, row.center().y), Align2::LEFT_CENTER, options[i], FontId::proportional(13.0), color(ui, Role::FormText));
                if i == selected {
                    ui.painter().text(pos2(row.right() - 18.0, row.center().y), Align2::CENTER_CENTER, fullapp_ui::control::icon::CHECK.to_string(), fullapp_ui::lucide(14.0), color(ui, Role::FormText));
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
    picked.filter(|i| *i != selected)
}

#[cfg(test)]
mod tests {
    use crate::studio::{FlowApp, LeftTab, RightTab};
    use crate::gate::audit::ui_test::{click_at, frame};
    use crate::core::model::{Kind, Node, Project};
    use egui::{pos2, Context, Pos2};

    const INK_TOP: f32 = 3.0;
    const SIZE: [f32; 2] = [1600.0, 4000.0];

    fn open(node: Node) -> (Context, FlowApp, u64) {
        let ctx = Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        let mut project = Project::blank("Layout");
        let id = node.id;
        let mut column = Node::new(Kind::Column);
        column.children.push(node);
        project.pages[0].root.children.push(column);
        app.open_project(project, None);
        app.left = LeftTab::Pages;
        app.selected = Some(id);
        app.right = RightTab::Properties;
        for _ in 0..4 { frame(&ctx, &mut app, SIZE, vec![]); }
        (ctx, app, id)
    }

    fn text_at(ctx: &Context, app: &mut FlowApp, label: &str) -> Option<Pos2> {
        let output = frame(ctx, app, SIZE, vec![]);
        fn find(shape: &egui::Shape, label: &str) -> Option<Pos2> {
            match shape {
                egui::Shape::Text(t) if t.galley.job.text == label && t.pos.x > 1280.0 => Some(t.pos),
                egui::Shape::Vec(v) => v.iter().find_map(|s| find(s, label)),
                _ => None,
            }
        }
        output.shapes.iter().find_map(|s| find(&s.shape, label))
    }

    fn switch(ctx: &Context, app: &mut FlowApp, label: &str) {
        let at = text_at(ctx, app, label).unwrap_or_else(|| panic!("no {label}"));
        click_at(ctx, app, SIZE, pos2(1562.0, at.y + INK_TOP + 5.0));
    }

    fn pick(ctx: &Context, app: &mut FlowApp, shown: &str, option: &str) {
        let at = text_at(ctx, app, shown).unwrap_or_else(|| panic!("no {shown}"));
        click_at(ctx, app, SIZE, at + egui::vec2(10.0, 6.0));
        frame(ctx, app, SIZE, vec![]);
        let all: Vec<Pos2> = {
            let output = frame(ctx, app, SIZE, vec![]);
            let mut v = vec![];
            fn walk(shape: &egui::Shape, label: &str, v: &mut Vec<Pos2>) {
                match shape {
                    egui::Shape::Text(t) if t.galley.job.text == label && t.pos.x > 1280.0 => v.push(t.pos),
                    egui::Shape::Vec(s) => s.iter().for_each(|s| walk(s, label, v)),
                    _ => {}
                }
            }
            for s in &output.shapes { walk(&s.shape, option, &mut v); }
            v
        };
        let row = *all.iter().max_by(|a, b| a.y.total_cmp(&b.y)).unwrap_or_else(|| panic!("no {option} in the list"));
        click_at(ctx, app, SIZE, row + egui::vec2(10.0, 6.0));
        frame(ctx, app, SIZE, vec![]);
    }

    fn node(app: &FlowApp, id: u64) -> Node { app.project.pages[0].root.find(id).unwrap().clone() }

    fn code(app: &FlowApp) -> String { crate::export::codegen::widgets_page_file(&app.project, &app.project.pages[0]).text }

    fn reload(app: &FlowApp, id: u64) -> Node {
        let json = serde_json::to_string(&app.project).unwrap();
        let back: Project = serde_json::from_str(&json).unwrap();
        back.pages[0].root.find(id).unwrap().clone()
    }

    #[test]
    fn page_view_indicator_rows_and_axis() {
        let (ctx, mut app, id) = open(Node::new(Kind::PageView));
        let (active, inactive) = (text_at(&ctx, &mut app, "Active Color").unwrap(), text_at(&ctx, &mut app, "Inactive Color").unwrap());
        assert!(active.x < inactive.x && active.y == inactive.y);
        assert!(text_at(&ctx, &mut app, "Expansion Factor").unwrap().x < text_at(&ctx, &mut app, "Spacing").unwrap().x);
        pick(&ctx, &mut app, "Horizontal", "Vertical");
        assert!(node(&app, id).props.page_view().vertical);
        assert!(code(&app).contains("scrollDirection: Axis.vertical"));
        switch(&ctx, &mut app, "Show Indicator");
        assert!(!node(&app, id).props.page_view().show_indicator);
        assert!(text_at(&ctx, &mut app, "Dot Width").is_none() && text_at(&ctx, &mut app, "Outline").is_none());
        assert!(!code(&app).contains("SmoothPageIndicator"));
        let back = reload(&app, id);
        assert!(back.props.page_view().vertical && !back.props.page_view().show_indicator);
    }

    #[test]
    fn page_view_slots_read_as_pages_in_the_tree() {
        let n = Node::new(Kind::PageView);
        assert_eq!(n.children.len(), 3);
        assert!(n.children.iter().all(|c| c.kind == Kind::PlaceholderWidget && c.children[0].kind == Kind::Column));
    }

    #[test]
    fn carousel_replay_shows_once_it_does_not_loop() {
        let (ctx, mut app, id) = open(Node::new(Kind::Carousel));
        assert!(text_at(&ctx, &mut app, "Replay after last item").is_none());
        switch(&ctx, &mut app, "Loop carousel contents");
        assert!(!node(&app, id).props.carousel().loop_items);
        switch(&ctx, &mut app, "Replay after last item");
        assert!(node(&app, id).props.carousel().replay);
        let at = text_at(&ctx, &mut app, "Animation Settings").unwrap();
        click_at(&ctx, &mut app, SIZE, pos2(at.x + 8.0, at.y - 25.0));
        assert!(node(&app, id).props.carousel().auto_play);
        assert!(code(&app).contains("pauseAutoPlayInFiniteScroll: false"));
        assert!(reload(&app, id).props.carousel().replay);
    }

    #[test]
    fn carousel_initial_index_takes_a_variable() {
        let mut p = Project::blank("Carousel");
        p.app_state.push(crate::core::model::Variable::new("start", crate::core::model::VarType::Integer, "2"));
        let mut c = Node::new(Kind::Carousel);
        c.props.bindings.insert("initial_index".into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "start", "ty": "Integer" })).unwrap());
        p.pages[0].root.children.push(c);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("initialPage: (start).toInt().clamp(0, 2),"), "{code}");
    }

    #[test]
    fn expandable_has_its_three_slots_and_exports_them() {
        let n = Node::new(Kind::Expandable);
        let names: Vec<&str> = n.children.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["Header", "Collapsed View", "Expanded View"]);
        assert_eq!((n.props.width_mode, n.props.height), (crate::core::model::SizeMode::Fill, 200.0));
        let (ctx, mut app, id) = open(n);
        let code = code(&app);
        for line in ["header:", "Text('Header'", "collapsed:", "'Collapsed body text'", "expanded:", "'Expanded body text'"] {
            assert!(code.contains(line), "{line}\n{code}");
        }
        assert!(!code.contains("expandIcon") && !code.contains("collapseIcon"), "{code}");
        pick(&ctx, &mut app, "Collapsed", "Expanded");
        assert_eq!(node(&app, id).props.spec.get("view").map(String::as_str), Some("Expanded"));
        assert!(text_at(&ctx, &mut app, "Collapsed Icon").is_some());
        switch(&ctx, &mut app, "Has Icon");
        assert!(text_at(&ctx, &mut app, "Collapsed Icon").is_none() && text_at(&ctx, &mut app, "Icon Size").is_none());
        assert!(crate::export::codegen::widgets_page_file(&app.project, &app.project.pages[0]).text.contains("hasIcon: false,"));
        assert_eq!(reload(&app, id).props.spec.get("has_icon").map(String::as_str), Some("false"));
    }

    #[test]
    fn expandable_icon_padding_is_exported() {
        let mut p = Project::blank("Expandable");
        let mut n = Node::new(Kind::Expandable);
        n.props.spec.insert("icon_padding".into(), "4,0,4,0".into());
        p.pages[0].root.children.push(n);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("iconPadding: EdgeInsets.fromLTRB(4.0, 0.0, 4.0, 0.0),"), "{code}");
    }

    #[test]
    fn wrap_lists_in_the_original_order() {
        let n = Node::new(Kind::Wrap);
        assert_eq!(n.props.spacing(), 0.0);
        let (ctx, mut app, id) = open(n);
        pick(&ctx, &mut app, "No clip", "Clip content");
        assert_eq!(node(&app, id).props.form().clip, "Clip content");
        assert!(code(&app).contains("clipBehavior: Clip.hardEdge"));
        pick(&ctx, &mut app, "Down", "Up");
        assert!(node(&app, id).props.form().vertical_up);
        assert_eq!(reload(&app, id).props.form().clip, "Clip content");
    }

    #[test]
    fn form_validates_automatically_and_takes_a_width() {
        let n = Node::new(Kind::Form);
        assert!(n.children.is_empty());
        assert_eq!(n.display_name(), "Form");
        let (ctx, mut app, id) = open(n);
        assert!(code(&app).contains("autovalidateMode: AutovalidateMode.disabled"));
        switch(&ctx, &mut app, "Automatically Validate");
        assert!(code(&app).contains("autovalidateMode: AutovalidateMode.always"), "{}", code(&app));
        app.project.setup().pages[0].root.find_mut(id).unwrap().children.push(Node::new(Kind::TextField));
        app.project.setup().pages[0].root.find_mut(id).unwrap().props.width_mode = crate::core::model::SizeMode::Fixed;
        app.project.setup().pages[0].root.find_mut(id).unwrap().props.width = 300.0;
        let code = code(&app);
        assert!(code.contains("width: 300.0,") && code.contains("child: Form(") && !code.contains("crossAxisAlignment: CrossAxisAlignment.stretch"), "{code}");
        assert_eq!(reload(&app, id).props.spec.get("auto_validate").map(String::as_str), Some("true"));
    }

    #[test]
    fn staggered_view_starts_empty_and_stops_scrolling() {
        let n = Node::new(Kind::StaggeredView);
        assert!(n.children.is_empty());
        let (ctx, mut app, id) = open(n);
        let at = text_at(&ctx, &mut app, "Scrollable").unwrap();
        click_at(&ctx, &mut app, SIZE, pos2(1370.0, at.y + INK_TOP + 39.0));
        assert_eq!(node(&app, id).props.spec.get("scrollable").map(String::as_str), Some("false"));
        assert!(code(&app).contains("NeverScrollableScrollPhysics"));
    }

    #[test]
    fn flippable_card_faces_are_slots() {
        let n = Node::new(Kind::FlippableCard);
        let names: Vec<&str> = n.children.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["Card Front", "Card Back"]);
        let (ctx, mut app, id) = open(n);
        switch(&ctx, &mut app, "Edit Back of Card");
        assert_eq!(node(&app, id).props.spec.get("back").map(String::as_str), Some("true"));
        pick(&ctx, &mut app, "Horizontal", "Vertical");
        assert!(code(&app).contains("direction: FlipDirection.VERTICAL"));
    }

    #[test]
    fn swipeable_stack_directions() {
        let n = Node::new(Kind::SwipeableStack);
        assert_eq!(n.children.len(), 4);
        assert!(n.children.iter().all(|c| c.kind == Kind::PlaceholderWidget && c.children[0].kind == Kind::Image));
        let (ctx, mut app, id) = open(n);
        pick(&ctx, &mut app, "All", "Left");
        assert_eq!(node(&app, id).props.spec.get("direction").map(String::as_str), Some("Left"));
        assert!(code(&app).contains("direction: 'Left'"));
        assert_eq!(crate::widget::swipeable_stack::allowed_drag("Left", 12.0, 5.0), (0.0, 0.0));
        assert_eq!(crate::widget::swipeable_stack::allowed_drag("Left", -12.0, 5.0), (-12.0, 0.0));
        assert_eq!(crate::widget::swipeable_stack::allowed_drag("Down", 3.0, 7.0), (0.0, 7.0));
    }

    #[test]
    fn data_table_rows_follow_its_switches() {
        let n = Node::new(Kind::PaginatedDataTable);
        assert_eq!(n.display_name(), "DataTable");
        let (ctx, mut app, id) = open(n);
        assert!(text_at(&ctx, &mut app, "Rebuild Page on Select").is_none());
        switch(&ctx, &mut app, "Selectable");
        assert!(text_at(&ctx, &mut app, "Rebuild Page on Select").is_some());
        switch(&ctx, &mut app, "Paginated");
        assert!(text_at(&ctx, &mut app, "Hide Paginator").is_none());
        assert!(text_at(&ctx, &mut app, "Thickness").is_some());
        switch(&ctx, &mut app, "Add Horizontal Dividers");
        assert!(text_at(&ctx, &mut app, "Thickness").is_none());
        let t = node(&app, id).props.data_table().clone();
        assert!(t.selectable && !t.paginated && !t.add_horizontal_dividers);
        let code = code(&app);
        assert!(code.contains("paginated: false,") && code.contains("addHorizontalDivider: false,"), "{code}");
        assert!(reload(&app, id).props.data_table().selectable);
    }

    #[test]
    fn data_table_settings_take_variables_and_corners() {
        let mut p = Project::blank("Table");
        p.app_state.push(crate::core::model::Variable::new("flag", crate::core::model::VarType::Boolean, "true"));
        let mut t = Node::new(Kind::PaginatedDataTable);
        t.props.bindings.insert("hide_paginator".into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "flag", "ty": "Boolean" })).unwrap());
        t.props.spec.insert("radii".into(), "1,2,3,4".into());
        p.pages[0].root.children.push(t);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("hidePaginator: flag,"), "{code}");
        assert!(code.contains("borderRadius: BorderRadius.only(topLeft: Radius.circular(1.0), topRight: Radius.circular(2.0), bottomLeft: Radius.circular(3.0), bottomRight: Radius.circular(4.0)),"), "{code}");
    }

    #[test]
    fn flex_centres_across_and_turns_horizontal() {
        let n = Node::new(Kind::Flex);
        assert_eq!(n.props.cross_axis(), crate::core::model::CrossAxis::Center);
        let (ctx, mut app, id) = open(n);
        switch(&ctx, &mut app, "Is Horizontal");
        assert!(node(&app, id).props.flex_horizontal());
        assert!(code(&app).contains("Axis.horizontal"));
        assert!(text_at(&ctx, &mut app, "Start Spacing").is_some());
        switch(&ctx, &mut app, "Apply to Start & End");
        assert!(text_at(&ctx, &mut app, "Start Spacing").is_none());
    }
}
