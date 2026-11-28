use egui::{pos2, vec2, Align2, FontFamily, FontId, Rect, Sense, Stroke, StrokeKind, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};

const UNIFORM_MAX: f32 = 24.0;

fn icons(size: f32) -> FontId { FontId::new(size, FontFamily::Name("flutterflow-icons".into())) }
fn lucide(size: f32) -> FontId { FontId::new(size, FontFamily::Name("lucide-light".into())) }

pub(crate) fn icon_button(ui: &mut Ui, center: egui::Pos2, glyph: char, font: FontId, id: egui::Id, tip: &str) -> egui::Response {
    let rect = Rect::from_center_size(center, vec2(28.0, 28.0));
    let response = ui.interact(rect, id, Sense::click());
    if response.hovered() { ui.painter().rect_filled(rect, 6, color(ui, Role::BuildPropsIconHover)); }
    ui.painter().text(center, Align2::CENTER_CENTER, glyph, font, if response.hovered() { color(ui, Role::Text) } else { color(ui, Role::TextMuted) });
    crate::editor::property::panel_tip(ui, &response, tip);
    response
}

pub(crate) fn value_field(ui: &mut Ui, rect: Rect, id: egui::Id, shown: &str, hint: &str, variable: bool) -> (egui::Response, Option<String>) {
    let edit_id = id.with("text");
    let focused = ui.memory(|m| m.has_focus(edit_id));
    ui.painter().rect_stroke(rect, 8, Stroke::new(1.0, if focused { color(ui, Role::Accent) } else { color(ui, Role::BuildPanelEdge) }), StrokeKind::Inside);
    let mut text: String = if focused { ui.data(|d| d.get_temp(id)).unwrap_or_else(|| shown.to_string()) } else { shown.to_string() };
    let inner = Rect::from_min_max(pos2(rect.left() + 11.0, rect.top()), pos2(rect.right() - if variable { 30.0 } else { 10.0 }, rect.bottom()));
    let response = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center))).scope(|ui| {
        ui.visuals_mut().override_text_color = Some(color(ui, Role::Text));
        ui.add(egui::TextEdit::singleline(&mut text).id(edit_id).frame(false).margin(egui::Margin::ZERO).font(FontId::proportional(13.0))
            .desired_width(inner.width()).hint_text(egui::RichText::new(hint).color(color(ui, Role::TextMuted)).size(13.0)))
    }).inner;
    if variable { ui.painter().text(pos2(rect.right() - 16.0, rect.center().y), Align2::CENTER_CENTER, '\u{e986}', icons(14.0), color(ui, Role::BuildPropsBindGlyph)); }
    let edited = response.changed().then(|| text.clone());
    if response.has_focus() { ui.data_mut(|d| d.insert_temp(id, text)); } else { ui.data_mut(|d| d.remove::<String>(id)); }
    (response, edited)
}

fn number(v: f32) -> String { crate::render::shaders::dart_double(v as f64) }

pub fn padding(ui: &mut Ui, salt: impl std::hash::Hash, p: &mut [f32; 4], tokens: &[(String, f32)]) {
    let id = ui.make_persistent_id(("common-padding", salt));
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
    let button = fullapp_ui::control::add_animated(ui, &t!("build-props-add-animated-padding"), false);
    crate::editor::property::panel_tip_wrapped(ui, button.id, button.rect, button.hovered(), &t!("build-props-only-variable-padding-animates"), 400.0, false);
    ui.add_space(9.0);
}

pub(crate) fn padding_bar(ui: &mut Ui, id: egui::Id, row: Rect, left: f32, p: &mut [f32; 4], tokens: &[(String, f32)]) -> bool {
    let mode_id = id.with("uniform");
    let mut uniform = ui.data(|d| d.get_temp::<bool>(mode_id)).unwrap_or(false);
    let track = Rect::from_min_size(pos2(left, row.top()), vec2(80.0, 24.0));
    ui.painter().rect_filled(track, 6, color(ui, Role::BuildPropsTrack));
    for (i, (glyph, tip, value)) in [('\u{e9df}', t!("build-props-independent-padding"), false), ('\u{e9dd}', t!("build-props-uniform-padding"), true)].into_iter().enumerate() {
        let cell = Rect::from_min_size(track.min + vec2(2.0 + 40.0 * i as f32, 2.0), vec2(36.0, 20.0));
        let response = ui.interact(cell, id.with(("mode", i)), Sense::click());
        let on = uniform == value;
        if on { ui.painter().rect_filled(cell, 5, color(ui, Role::FormSurface)); }
        ui.painter().text(cell.center(), Align2::CENTER_CENTER, glyph, icons(15.0), if on || response.hovered() { color(ui, Role::Text) } else { color(ui, Role::TextMuted) });
        if response.hovered() && ui.input(|i| i.pointer.time_since_last_movement()) >= 1.5 {
            crate::editor::property::panel_tip_wrapped(ui, response.id, cell, true, &tip, 270.0, true);
        } else if response.hovered() { ui.ctx().request_repaint_after(std::time::Duration::from_millis(100)); }
        if response.clicked() { uniform = value; }
    }
    if icon_button(ui, pos2(row.right() - 16.0, row.center().y), '\u{e148}', lucide(14.0), id.with("reset"), &t!("build-props-reset-padding")).clicked() {
        *p = [0.0; 4];
        ui.data_mut(|d| d.remove::<String>(id.with("uniform-field")));
    }
    let token = icon_button(ui, pos2(row.right() - 46.0, row.center().y), '\u{e0f3}', lucide(14.0), id.with("token"), &t!("build-props-set-from-spacing-token"));
    egui::Popup::menu(&token).show(|ui| {
        ui.label(egui::RichText::new(t!("build-props-spacing")).strong());
        for (name, value) in tokens {
            if ui.button(format!("{name} · {}", number(*value))).clicked() { *p = [*value; 4]; ui.close(); }
        }
    });
    if p.iter().any(|v| *v != 0.0) && icon_button(ui, pos2(row.right() - 76.0, row.center().y), '\u{e09e}', lucide(14.0), id.with("copy"), &t!("copy")).clicked() {
        ui.ctx().copy_text(format!("EdgeInsetsDirectional.fromSTEB({}, {}, {}, {})", number(p[0]), number(p[1]), number(p[2]), number(p[3])));
    }
    ui.data_mut(|d| d.insert_temp(mode_id, uniform));
    uniform
}

pub(crate) fn padding_uniform(ui: &mut Ui, id: egui::Id, row: Rect, p: &mut [f32; 4]) {
    {
        let field = Rect::from_min_max(pos2(row.right() - 96.0, row.top()), pos2(row.right(), row.bottom()));
        let track = Rect::from_min_max(pos2(row.left() + 9.0, row.center().y - 1.0), pos2(field.left() - 19.0, row.center().y + 1.0));
        let all = p[0];
        let slider = ui.interact(track.expand2(vec2(8.0, 10.0)), id.with("uniform-slider"), Sense::click_and_drag());
        if let Some(pos) = slider.interact_pointer_pos().filter(|_| slider.dragged() || slider.clicked()) {
            let v = (((pos.x - track.left()) / track.width()).clamp(0.0, 1.0) * UNIFORM_MAX).round();
            if v != all { *p = [v; 4]; }
        }
        let knob = track.left() + track.width() * (p[0] / UNIFORM_MAX).clamp(0.0, 1.0);
        ui.painter().rect_filled(track, 1, color(ui, Role::BuildPropsRail));
        ui.painter().rect_filled(Rect::from_min_max(pos2(track.left(), track.center().y - 2.0), pos2(knob, track.center().y + 2.0)), 2, color(ui, Role::Accent));
        ui.painter().circle_filled(pos2(knob, track.center().y), 7.0, color(ui, Role::Knob));
        slider.widget_info(|| egui::WidgetInfo::slider(true, p[0] as f64, "Uniform Padding"));
        let shown = if all == 0.0 { String::new() } else { number(all) };
        if let (_, Some(text)) = value_field(ui, field, id.with("uniform-field"), &shown, "", true) {
            let v = text.trim().parse::<f32>().ok().filter(|v| v.is_finite()).map(|v| v.clamp(0.0, 999.0)).unwrap_or(0.0);
            *p = [v; 4];
        }
    }
}

pub(crate) fn padding_frame(ui: &mut Ui, id: egui::Id, frame: Rect, p: &mut [f32; 4]) {
    {
        ui.painter().rect_stroke(frame, 8, Stroke::new(1.0, color(ui, Role::BuildPanelEdge)), StrokeKind::Inside);
        let handle = color(ui, Role::BuildPropsHandle);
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
                ui.visuals_mut().override_text_color = Some(color(ui, Role::Text));
                ui.add_sized(cell.size(), egui::TextEdit::singleline(&mut text).id(edit_id).frame(false).margin(egui::Margin::ZERO).horizontal_align(egui::Align::Center).vertical_align(egui::Align::Center)
                    .font(FontId::proportional(13.0)).hint_text(egui::RichText::new(hint).font(FontId::new(13.0, crate::render::bold_family())).color(color(ui, Role::BuildPropsSideHint))))
            }).inner;
            if response.changed() { *value = text.trim().parse::<f32>().ok().filter(|v| v.is_finite()).map(|v| v.clamp(0.0, 999.0)).unwrap_or(0.0); }
            if response.has_focus() { ui.data_mut(|d| d.insert_temp(cell_id, text)); } else { ui.data_mut(|d| d.remove::<String>(cell_id)); }
        }
    }
}

pub fn alignment(ui: &mut Ui, salt: impl std::hash::Hash, value: &mut Option<(f32, f32)>) {
    let id = ui.make_persistent_id(("common-alignment", salt));
    ui.add_space(-1.0);
    let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), 122.0), Sense::hover());
    alignment_area(ui, id, area, value);
    ui.add_space(8.0);
    let button = fullapp_ui::control::add_animated(ui, &t!("build-props-add-animated-alignment"), false);
    crate::editor::property::panel_tip_wrapped(ui, button.id, button.rect, button.hovered(), &t!("build-props-only-variable-alignment-animates"), 400.0, false);
    ui.add_space(9.0);
}

pub(crate) fn alignment_area(ui: &mut Ui, id: egui::Id, area: Rect, value: &mut Option<(f32, f32)>) {
    let top = area.top();
    let left = area.left();
    let field_w = 169.0;
    let grid = Rect::from_min_size(pos2(area.right() - 95.0, top + 27.0), vec2(95.0, 95.0));
    for (i, axis) in ["X", "Y"].into_iter().enumerate() {
        let label_y = top + 13.0 + 63.0 * i as f32;
        let text = ui.painter().text(pos2(left, label_y), Align2::LEFT_CENTER, axis, FontId::proportional(crate::editor::property::ROW_LABEL), color(ui, Role::TextMuted));
        ui.painter().text(pos2(text.right() + 9.0, label_y), Align2::CENTER_CENTER, '\u{e986}', icons(13.0), color(ui, Role::BuildPropsBindGlyph));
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
    if icon_button(ui, pos2(area.right() - 12.0, top + 16.0), '\u{e148}', lucide(14.0), id.with("reset"), &t!("build-props-reset-alignment")).clicked() {
        *value = None;
        ui.data_mut(|d| { d.remove::<String>(id.with("X")); d.remove::<String>(id.with("Y")); });
    }
    ui.painter().rect_filled(grid, 8, color(ui, Role::BuildPropsGrid));
    for dy in -1i8..=1 {
        for dx in -1i8..=1 {
            let c = grid.center() + vec2(dx as f32 * 29.0, dy as f32 * 29.0);
            let hit = Rect::from_center_size(c, vec2(26.0, 26.0));
            let response = ui.interact(hit, id.with(("point", dx, dy)), Sense::click());
            let on = *value == Some((dx as f32, dy as f32));
            if on {
                ui.painter().rect_filled(Rect::from_center_size(c, vec2(12.0, 4.0)), 2, color(ui, Role::Accent));
            } else if response.hovered() {
                ui.painter().rect_filled(hit.shrink(1.0), 5, color(ui, Role::FormSurface));
                ui.painter().circle_filled(c, 2.0, color(ui, Role::Text));
            } else {
                ui.painter().circle_filled(c, 1.5, color(ui, Role::TextMuted).gamma_multiply(0.6));
            }
            if response.clicked() { *value = Some((dx as f32, dy as f32)); }
        }
    }
}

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

pub fn value_key(ui: &mut Ui, salt: impl std::hash::Hash, key: &mut String) {
    let id = ui.make_persistent_id(("common-value-key", salt));
    ui.add_space(3.0);
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
    let field = Rect::from_min_max(row.min, pos2(row.right() - 29.0, row.bottom()));
    let shown = key.clone();
    if let (_, Some(text)) = value_field(ui, field, id, &shown, &t!("build-props-unset"), false) { *key = text; }
    ui.painter().text(pos2(row.right() - 11.0, row.center().y), Align2::CENTER_CENTER, '\u{e986}', icons(14.0), color(ui, Role::BuildPropsBindGlyph));
    ui.add_space(11.0);
}
