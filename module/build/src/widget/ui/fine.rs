use crate::core::model::{ColorRef, Kind, SizeMode, Theme, VarType, WidgetProps};
use fullapp_ui::control::{icon, lucide, regular, semibold};
use crate::editor::property::text_panel as tp;
use crate::widget::ui::panel::PanelCtx;
use egui::{Align2, Color32, FontId, Id, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use crate::editor::tone::ff;
use fullapp_i18n::t;
use fullapp_theme::Role;

fn c(ui: &Ui, role: Role) -> Color32 { fullapp_theme::color(ui, role) }
pub const FIELD: f32 = 32.0;
pub const HALF: f32 = 132.0;
pub const GAP: f32 = 12.0;
pub const AFTER: f32 = 9.0;
pub const UNDER: f32 = 22.0;
pub const ROW: f32 = UNDER + FIELD;
pub const SWITCH_ROW: f32 = 31.0;
const FIRST: f32 = 4.0;
fn font() -> FontId { regular(13.0) }
pub struct Lay {
    pub x: f32,
    pub w: f32,
    pub y: f32,
    pub start: f32,
    pub first: bool,
    pub trim: f32,
}
impl Lay {
    pub fn new(ui: &Ui) -> Lay {
        let top = ui.cursor().top();
        Lay { x: ui.max_rect().left(), w: ui.available_width(), y: top + FIRST, start: top, first: true, trim: 0.0 }
    }
    pub fn half(&self) -> f32 { ((self.w - GAP) / 2.0).floor() }
    pub fn col(&self, col: usize) -> f32 { self.x + col as f32 * (self.half() + GAP) }
    pub fn next(&mut self, h: f32) { self.y += h + AFTER; self.first = false; self.trim = 0.0; }
    pub fn space(&mut self, h: f32) { self.y += h; }
    pub fn end(&self) -> f32 { if self.first { self.start } else { self.y - AFTER - self.trim } }
}
pub fn body(ui: &mut Ui, add: impl FnOnce(&mut Ui, &mut Lay)) {
    let top = ui.cursor().top();
    let rect = Rect::from_min_size(pos2(ui.max_rect().left(), top), vec2(ui.available_width(), 20000.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::top_down(egui::Align::Min)));
    let mut lay = Lay::new(&child);
    add(&mut child, &mut lay);
    let end = lay.end();
    ui.allocate_exact_size(vec2(rect.width(), (end - top).max(0.0)), Sense::hover());
}
pub fn label(ui: &mut Ui, ctx: &mut PanelCtx, x: f32, y: f32, text: &str, var: Option<(&'static str, VarType)>) -> Rect {
    let r = tp::label(ui, x, y, text);
    if let Some((key, ty)) = var { tp::variable(ui, r, text, ctx.id, key, ty, ctx.bindings, ctx.choices); }
    r
}
pub fn text_field(ui: &mut Ui, r: Rect, id: Id, value: &str, hint: &str) -> Option<String> {
    let mut text = value.to_string();
    tp::line(ui, r, id, &mut text, hint).changed().then_some(text)
}
pub fn number_field(ui: &mut Ui, r: Rect, id: Id, shown: &str) -> Option<Option<f32>> { number_in(ui, r, id, shown, true) }
pub fn bare_line(ui: &mut Ui, r: Rect, id: Id, text: &mut String, hint: &str) -> egui::Response {
    let inner = Rect::from_min_max(pos2(r.left() + 10.0, r.top() + 1.0), pos2(r.right() - 8.0, r.bottom() - 1.0));
    let (ink, muted) = (c(ui, Role::FormText), c(ui, Role::FormTextMuted));
    ui.put(inner, egui::TextEdit::singleline(text).id(id).frame(false).font(font()).text_color(ink).margin(egui::Margin::ZERO)
        .vertical_align(egui::Align::Center).hint_text(egui::RichText::new(hint).font(font()).color(muted)))
}
pub fn number_in(ui: &mut Ui, r: Rect, id: Id, shown: &str, framed: bool) -> Option<Option<f32>> {
    let key = id.with("draft");
    let mut text = ui.data(|d| d.get_temp::<String>(key)).unwrap_or_else(|| shown.to_string());
    let resp = if framed { tp::line(ui, r, id, &mut text, "") } else { bare_line(ui, r, id, &mut text, "") };
    let mut out = None;
    if resp.changed() {
        let t = text.trim();
        if t.is_empty() { out = Some(None); } else if let Ok(v) = t.parse::<f32>() { if v.is_finite() { out = Some(Some(v)); } }
    }
    if resp.has_focus() { ui.data_mut(|d| d.insert_temp(key, text)); } else { ui.data_mut(|d| d.remove::<String>(key)); }
    out
}
pub fn decimal(v: f32) -> String { crate::export::codegen::dart_f32(v) }
pub fn select(ui: &mut Ui, r: Rect, id: Id, shown: &str, options: &[&str]) -> Option<usize> {
    let fill = c(ui, Role::FieldFillDeep);
    tp::select(ui, r, id, fill, &ff(shown));
    let rows: Vec<String> = options.iter().map(|s| ff(s)).collect();
    let current = options.iter().position(|o| *o == shown);
    tp::list(ui, id, r, r.width(), &rows, current, 8)
}
pub fn select_marked(ui: &mut Ui, r: Rect, id: Id, shown: &str, options: &[&str]) -> Option<usize> {
    let open = ui.data(|d| d.get_temp::<bool>(id.with("open"))).unwrap_or(false);
    let resp = ui.interact(r, id, Sense::click());
    tp::frame(ui, r, c(ui, Role::FieldFillDeep), open);
    let square = Rect::from_center_size(pos2(r.left() + 16.5, r.center().y), vec2(11.0, 11.0));
    ui.painter().rect(square, 2, Color32::TRANSPARENT, Stroke::new(1.0, c(ui, Role::BuildPanelFineSwatchEdge)), StrokeKind::Inside);
    ui.painter().text(pos2(r.left() + 30.0, r.center().y - 1.0), Align2::LEFT_CENTER, shown, font(), c(ui, Role::FormText));
    ui.painter().text(pos2(r.right() - 16.0, r.center().y + 0.5), Align2::CENTER_CENTER, icon::CHEVRON_DOWN.to_string(), lucide(13.0), c(ui, Role::FormTextMuted));
    if resp.clicked() { ui.data_mut(|d| d.insert_temp(id.with("open"), !open)); }
    let rows: Vec<String> = options.iter().map(|s| s.to_string()).collect();
    tp::list(ui, id, r, r.width(), &rows, options.iter().position(|o| *o == shown), 8)
}
pub fn color_name(c: &ColorRef) -> String {
    match c {
        ColorRef::Theme(n) => n.clone(),
        ColorRef::Custom([255, 255, 255, 255]) => "White".into(),
        ColorRef::Custom([0, 0, 0, 255]) => "Black".into(),
        ColorRef::Custom([_, _, _, 0]) => "Transparent".into(),
        ColorRef::Custom(RED) => "Red".into(),
        ColorRef::Custom(v) => format!("#{:02x}{:02x}{:02x}", v[0], v[1], v[2]),
        ColorRef::None => "Unset".into(),
    }
}
pub fn color_label(c: &ColorRef) -> String {
    match c {
        ColorRef::Theme(n) => n.clone(),
        _ => ff(&color_name(c)),
    }
}
pub fn color(ui: &mut Ui, r: Rect, id: Id, c: &mut ColorRef, theme: &Theme, default: ColorRef, clear: bool) -> bool {
    let unset = *c == ColorRef::None;
    let clear = clear && !unset;
    let resp = ui.interact(r, id, Sense::click());
    tp::frame(ui, r, Color32::TRANSPARENT, false);
    let swatch = match c {
        ColorRef::Theme(n) => crate::render::c32(theme.color(n, false)),
        ColorRef::Custom(v) => crate::render::c32(*v),
        ColorRef::None => Color32::TRANSPARENT,
    };
    let sw = Rect::from_center_size(pos2(r.left() + 17.0, r.center().y), vec2(15.0, 15.0));
    ui.painter().rect(sw, 4, swatch, Stroke::new(1.0, fullapp_theme::color(ui, Role::BuildPanelFineSwatchEdge)), StrokeKind::Inside);
    let shown = color_label(c);
    let room = r.width() - 33.0 - if clear { 23.5 } else { 8.0 };
    let mut name = shown.clone();
    if fullapp_ui::control::width(ui, &name, font()) > room {
        while name.chars().count() > 1 && fullapp_ui::control::width(ui, &format!("{name}…"), font()) > room { name.pop(); }
    }
    if name != shown { name = format!("{}…", name.trim_end()); }
    let (ink, muted) = (fullapp_theme::color(ui, Role::FormText), fullapp_theme::color(ui, Role::FormTextMuted));
    ui.painter().text(pos2(r.left() + 33.0, r.center().y), Align2::LEFT_CENTER, &name, font(), if unset { muted } else { ink });
    let x = Rect::from_center_size(pos2(r.right() - 15.0, r.center().y), vec2(20.0, 20.0));
    if clear { ui.painter().text(x.center(), Align2::CENTER_CENTER, icon::X.to_string(), lucide(13.0), muted); }
    let before = c.clone();
    let on_x = clear && ui.input(|i| i.pointer.interact_pos()).is_some_and(|p| x.contains(p));
    let popup = id.with("colors");
    if resp.clicked() && on_x { *c = default; } else if resp.clicked() { egui::Popup::toggle_id(ui.ctx(), popup); }
    egui::Popup::from_response(&resp).id(popup).open_memory(None).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        ui.set_min_width(220.0);
        for tc in &theme.colors {
            ui.horizontal(|ui| {
                let (sr, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                ui.painter().rect_filled(sr, 3, crate::render::c32(tc.light));
                if ui.selectable_label(*c == ColorRef::Theme(tc.name.clone()), &tc.name).clicked() { *c = ColorRef::Theme(tc.name.clone()); }
            });
        }
        ui.separator();
        let mut col = swatch;
        if egui::color_picker::color_edit_button_srgba(ui, &mut col, egui::color_picker::Alpha::OnlyBlend).on_hover_text(t!("build-panel-fine-custom-color")).changed() {
            *c = ColorRef::Custom(col.to_srgba_unmultiplied());
        }
    });
    *c != before
}
pub fn switch(ui: &mut Ui, id: Id, right: f32, top: f32, on: &mut bool, enabled: bool) -> bool {
    let s = Rect::from_min_size(pos2(right - 30.0, top), vec2(30.0, 18.0));
    let resp = ui.interact(s.expand(3.0), id, if enabled { Sense::click() } else { Sense::hover() });
    if !enabled && *on {
        ui.painter().rect_filled(s, 9, c(ui, Role::BuildPanelFineSwitchLocked));
        ui.painter().circle_filled(pos2(s.right() - 9.0, s.center().y), 7.0, c(ui, Role::BuildPanelFineKnobLocked));
    } else {
        tp::paint_switch(ui, s, *on, enabled);
    }
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, enabled, *on, ""));
    if enabled && resp.clicked() { *on = !*on; return true; }
    false
}
pub fn switch_row(ui: &mut Ui, lay: &mut Lay, ctx: &mut PanelCtx, text: &str, var: Option<(&'static str, VarType)>, on: &mut bool, enabled: bool) -> bool {
    if lay.first { lay.y -= if matches!(ctx.kind, Kind::MouseRegion | Kind::StickyHeader | Kind::Draggable | Kind::MuxBroadcast) { 1.0 } else { 5.0 }; }
    let top = lay.y + 7.0;
    let r = tp::label(ui, lay.x, top + 1.0, text);
    let bound = var.is_some_and(|(key, _)| ctx.bindings.contains_key(key));
    let var = var.filter(|_| enabled || bound);
    if let Some((key, ty)) = var.filter(|_| enabled) { tp::variable(ui, r, text, ctx.id, key, ty, ctx.bindings, ctx.choices); }
    let changed = !bound && switch(ui, ui.id().with(("fine-switch", ctx.id, text)), lay.x + lay.w, top, on, enabled);
    if bound {
        let chip = Rect::from_min_max(pos2(lay.x + lay.w - 150.0, top - 7.0), pos2(lay.x + lay.w, top + 25.0));
        if let Some((key, _)) = var { tp::bound_chip(ui, chip, (ctx.id, key), ctx.bindings, key); }
    }
    lay.next(SWITCH_ROW);
    if var.is_none() && !matches!(ctx.kind, Kind::Barcode | Kind::Draggable | Kind::Chart) { lay.trim = 12.0; }
    changed
}
pub fn check_row(ui: &mut Ui, lay: &mut Lay, ctx: &mut PanelCtx, text: &str, var: Option<(&'static str, VarType)>, on: &mut bool) -> bool {
    label(ui, ctx, lay.x, lay.y, text, var);
    let top = lay.y + UNDER;
    let bound = var.is_some_and(|(key, _)| ctx.bindings.contains_key(key));
    let mut changed = false;
    if bound {
        if let Some((key, _)) = var { tp::bound_chip(ui, Rect::from_min_size(pos2(lay.x, top), vec2(lay.w, FIELD)), (ctx.id, key), ctx.bindings, key); }
    } else {
        let row = Rect::from_min_size(pos2(lay.x, top), vec2(lay.w, FIELD));
        let boxr = Rect::from_center_size(pos2(lay.x + 8.0, row.center().y), vec2(16.0, 16.0));
        let t = ui.painter().text(pos2(lay.x + 24.0, row.center().y), Align2::LEFT_CENTER, text, font(), c(ui, Role::FormText));
        let resp = ui.interact(boxr.union(t), Id::new(("fine-check", ctx.id, text)), Sense::click());
        if *on {
            ui.painter().rect_filled(boxr, 3, c(ui, Role::Accent));
            ui.painter().text(boxr.center(), Align2::CENTER_CENTER, icon::CHECK.to_string(), lucide(12.0), c(ui, Role::AccentText));
        } else {
            ui.painter().rect(boxr, 3, Color32::TRANSPARENT, Stroke::new(1.0, c(ui, Role::BuildPanelFineCheckEdge)), StrokeKind::Inside);
        }
        if resp.clicked() { *on = !*on; changed = true; }
    }
    lay.next(ROW);
    changed
}
pub fn sub_head(ui: &mut Ui, lay: &mut Lay, id: Id, title: &str, color: Color32, open_default: bool) -> bool {
    let open_id = id.with("open");
    let mut open = ui.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(open_default);
    let top = lay.y + 7.0;
    let r = Rect::from_min_size(pos2(lay.x, top - 4.0), vec2(lay.w, 24.0));
    ui.painter().text(pos2(lay.x, top), Align2::LEFT_TOP, title, semibold(13.0), color);
    ui.painter().text(pos2(lay.x + lay.w - 7.0, top + 8.0), Align2::CENTER_CENTER, if open { icon::CHEVRON_DOWN } else { icon::CHEVRON_RIGHT }.to_string(), lucide(13.0), c(ui, Role::FormTextMuted));
    if ui.interact(r, id, Sense::click()).clicked() { open = !open; ui.data_mut(|d| d.insert_temp(open_id, open)); }
    lay.next(28.0);
    open
}
pub fn title(ui: &mut Ui, lay: &mut Lay, text: &str) {
    ui.painter().text(pos2(lay.x, lay.y), Align2::LEFT_TOP, text, semibold(13.0), c(ui, Role::FormText));
    lay.next(17.0);
}
pub fn note(ui: &mut Ui, lay: &mut Lay, text: &str) {
    let bottom = fullapp_ui::control::text_block(ui, lay.x, lay.y, lay.w, text, 12.0, c(ui, Role::FormTextMuted), 14.0);
    let h = bottom - lay.y;
    lay.next(h);
}
pub fn icon_bar(ui: &mut Ui, r: Rect, id: Id, glyphs: &[(char, &str)], selected: usize) -> Option<usize> {
    ui.painter().rect_filled(r, 8, c(ui, Role::BuildPanelSegmentWell));
    let w = (r.width() - 4.0) / glyphs.len().max(1) as f32;
    let mut picked = None;
    for (i, (glyph, tip)) in glyphs.iter().enumerate() {
        let cell = Rect::from_min_size(pos2(r.left() + 2.0 + w * i as f32, r.top() + 2.0), vec2(w, r.height() - 4.0));
        let resp = ui.interact(cell, id.with(i), Sense::click());
        if i == selected { ui.painter().rect_filled(cell, 6, c(ui, Role::BuildPanelSegmentChosen)); }
        let ink = c(ui, if i == selected || resp.hovered() { Role::FormText } else { Role::FormTextMuted });
        ui.painter().text(cell.center(), Align2::CENTER_CENTER, glyph.to_string(), FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), ink);
        if resp.hovered() { tp::tip_under(ui, cell, tip); }
        if resp.clicked() && i != selected { picked = Some(i); }
    }
    picked
}
pub fn padding_row(ui: &mut Ui, lay: &mut Lay, ctx: &mut PanelCtx, text: &str, salt: &str, p: &mut [f32; 4], uniform_first: bool) {
    let id = Id::new(("fine-padding", ctx.id, salt));
    if uniform_first && ui.data(|d| d.get_temp::<bool>(id.with("uniform")).is_none()) { ui.data_mut(|d| d.insert_temp(id.with("uniform"), true)); }
    let row = Rect::from_min_size(pos2(lay.x, lay.y + 1.0), vec2(lay.w, 24.0));
    ui.painter().text(pos2(lay.x, row.center().y), Align2::LEFT_CENTER, text, font(), c(ui, Role::FormTextMuted));
    let uniform = crate::editor::property::common_props::padding_bar(ui, id, row, lay.x + 70.0, p, ctx.spacing_tokens);
    let h = if uniform { FIELD } else { 128.0 };
    let r = Rect::from_min_size(pos2(lay.x, lay.y + 30.0), vec2(lay.w, h));
    if uniform { crate::editor::property::common_props::padding_uniform(ui, id, r, p); } else { crate::editor::property::common_props::padding_frame(ui, id, r, p); }
    lay.next(30.0 + h);
}
fn units(ui: &mut Ui, id: Id, right: f32, top: f32, percent: bool) -> Option<bool> {
    let seg = Rect::from_min_size(pos2(right - 52.0, top), vec2(52.0, 20.0));
    ui.painter().rect_filled(seg, 6, c(ui, Role::BuildPanelSegmentWell));
    let mut picked = None;
    for (i, (text, pct)) in [("PX", false), ("%", true)].into_iter().enumerate() {
        let r = Rect::from_min_size(seg.min + vec2(3.0 + i as f32 * 24.0, 3.0), vec2(21.0, 14.0));
        let on = percent == pct;
        if on { ui.painter().rect_filled(r, 4, c(ui, Role::BuildPanelSegmentChosen)); }
        ui.painter().text(r.center(), Align2::CENTER_CENTER, text, fullapp_ui::control::bold(10.5), c(ui, if on { Role::FormText } else { Role::FormTextMuted }));
        if ui.interact(r, id.with(("unit", i)), Sense::click()).clicked() && !on { picked = Some(pct); }
    }
    picked
}
#[allow(clippy::too_many_arguments)]
pub fn size_cell(ui: &mut Ui, ctx: &mut PanelCtx, x: f32, w: f32, y: f32, text: &str, var: Option<(&'static str, VarType)>, value: &mut Option<f32>, percent: &mut bool, infinity: bool) -> bool {
    size_cell_at(ui, ctx, x, w, y, text, var, value, percent, infinity, false)
}
#[allow(clippy::too_many_arguments)]
pub fn size_cell_at(ui: &mut Ui, ctx: &mut PanelCtx, x: f32, w: f32, y: f32, text: &str, var: Option<(&'static str, VarType)>, value: &mut Option<f32>, percent: &mut bool, infinity: bool, inline: bool) -> bool {
    let id = Id::new(("fine-size", ctx.id, text, x as i32, var.map(|v| v.0)));
    let l = label(ui, ctx, x, y, text, var);
    let mut changed = false;
    let right = if inline { l.right() + if var.is_some() { 18.0 } else { 4.0 } + 52.0 } else { x + w };
    if let Some(p) = units(ui, id, right, y - 2.0, *percent) { *percent = p; changed = true; }
    let field = Rect::from_min_size(pos2(x, y + UNDER), vec2(w, FIELD));
    if var.is_some_and(|(key, _)| tp::bound_chip(ui, field, (ctx.id, key), ctx.bindings, key)) { return changed; }
    let shown = match value { Some(v) if v.is_infinite() => "inf".to_string(), Some(v) => decimal(*v), None => String::new() };
    let text_r = if infinity { Rect::from_min_max(field.min, pos2(field.right() - 22.0, field.bottom())) } else { field };
    let focused = ui.memory(|m| m.has_focus(id.with("value")));
    tp::frame(ui, field, Color32::TRANSPARENT, focused);
    if let Some(v) = number_in(ui, text_r, id.with("value"), &shown, false) { *value = v; changed = true; }
    if infinity {
        let inf = Rect::from_center_size(pos2(field.right() - 14.0, field.center().y), vec2(20.0, 20.0));
        let infinite = value.is_some_and(|v| v.is_infinite());
        ui.painter().text(inf.center(), Align2::CENTER_CENTER, "∞", regular(15.0), c(ui, if infinite { Role::FormText } else { Role::FormTextMuted }));
        if ui.interact(inf, id.with("inf"), Sense::click()).clicked() { *value = if infinite { None } else { Some(f32::INFINITY) }; changed = true; }
    }
    changed
}
pub fn size_pair(ui: &mut Ui, lay: &mut Lay, ctx: &mut PanelCtx, infinity: bool) {
    let k = ctx.kind;
    for (col, (text, key)) in [("Width", "width"), ("Height", "height")].into_iter().enumerate() {
        let p = &*ctx.props;
        let (mode, v) = if col == 0 { (p.width_mode, p.width) } else { (p.height_mode, p.height) };
        let mut value = match mode { SizeMode::Auto => None, SizeMode::Fixed => Some(v), SizeMode::Fill => Some(f32::INFINITY) };
        let unit_key = format!("{key}_unit");
        let mut percent = p.spec.get(&unit_key).is_some_and(|u| u == "%");
        let var = crate::core::bindings::field(k, text);
        if size_cell(ui, ctx, lay.col(col), HALF, lay.y, &ff(text), var, &mut value, &mut percent, infinity) {
            let p = &mut *ctx.props;
            let (m, val) = match value { None => (SizeMode::Auto, v), Some(x) if x.is_infinite() => (SizeMode::Fill, v), Some(x) => (SizeMode::Fixed, x) };
            if col == 0 { p.width_mode = m; p.width = val; } else { p.height_mode = m; p.height = val; }
            if percent { p.spec.insert(unit_key, "%".into()); } else { p.spec.remove(&unit_key); }
        }
    }
    lay.next(ROW);
}
pub struct TextBlock {
    pub styling: bool,
    pub color: &'static str,
}
pub fn text_block(ui: &mut Ui, lay: &mut Lay, ctx: &mut PanelCtx, opts: TextBlock) {
    let (id, theme) = (ctx.id, ctx.theme);
    let (x, w) = (lay.x, lay.w);
    let right = x + HALF + GAP;
    let t = lay.y + UNDER;
    tp::label(ui, x, t - 22.0, &ff("Theme Text Style"));
    tp::theme_style(ui, Rect::from_min_size(pos2(x, t), vec2(w, FIELD)), id, ctx.props, theme);
    let ff_top = t + 63.0;
    tp::label(ui, x, ff_top - 22.0, &ff("Font Family"));
    font_family(ui, Rect::from_min_size(pos2(x, ff_top), vec2(w, FIELD)), id, ctx.props, theme);
    let mine = matches!(ctx.kind, Kind::LanguageSelector | Kind::Badge | Kind::Timer | Kind::Tooltip);
    let (fw, fs, lh, ta) = if mine && !opts.styling { (t + 126.0, t + 189.0, t + 256.0, t + 319.0) } else { (t + 127.0, t + 191.0, t + 258.0, t + 321.0) };
    tp::label(ui, x, fw - 22.0, &ff("Font Weight"));
    if opts.styling {
        tp::label(ui, x + 168.0, fw - 21.0, &ff("Styling"));
        tp::font_weight(ui, Rect::from_min_size(pos2(x, fw), vec2(154.0, FIELD)), id, ctx.props, theme);
        tp::styling(ui, Rect::from_min_size(pos2(x + 168.0, fw), vec2(w - 168.0, FIELD)), id, ctx.props);
    } else {
        tp::font_weight(ui, Rect::from_min_size(pos2(x, fw), vec2(w, FIELD)), id, ctx.props, theme);
    }
    label(ui, ctx, x, fs - 22.0, &ff("Font Size"), Some(("font_size", VarType::Double)));
    label(ui, ctx, right, fs - 22.0, &ff("Text Color"), Some(("color", VarType::Color)));
    let size_r = Rect::from_min_size(pos2(x, fs), vec2(HALF, FIELD));
    if !tp::bound_chip(ui, size_r, (id, "font_size"), ctx.bindings, "font_size") {
        let p = &mut *ctx.props;
        let style_size = theme.styles.iter().find(|s| s.name == *p.style()).map(|s| s.size).unwrap_or(14.0);
        let shown = if p.font_size() > 0.0 { p.font_size() } else { style_size };
        if let Some(v) = tp::number(ui, size_r, Id::new(("text-font-size", id)), Some(shown)) {
            *p.font_size_mut() = v.filter(|v| *v > 0.0 && *v != style_size).unwrap_or(0.0);
        }
    }
    let color_r = Rect::from_min_size(pos2(right, fs), vec2(HALF, FIELD));
    if !tp::bound_chip(ui, color_r, (id, "color"), ctx.bindings, "color") {
        let default = ColorRef::theme(opts.color);
        let p = &mut *ctx.props;
        let mut c = if *p.color() == ColorRef::None { default.clone() } else { p.color().clone() };
        let clear = color_name(&c) != opts.color;
        if color(ui, color_r, Id::new(("fine-text-color", id)), &mut c, theme, default.clone(), clear) {
            *p.color_mut() = if c == default { ColorRef::None } else { c };
        }
    }
    label(ui, ctx, x, lh - 22.0, &ff("Line Height"), Some(("line_height", VarType::Double)));
    label(ui, ctx, right, lh - 22.0, &ff("Letter Spacing"), Some(("letter_spacing", VarType::Double)));
    let lr = Rect::from_min_size(pos2(x, lh), vec2(HALF, FIELD));
    if !tp::bound_chip(ui, lr, (id, "line_height"), ctx.bindings, "line_height") {
        let v = ctx.props.button().line_height;
        if let Some(v) = tp::number(ui, lr, Id::new(("text-line-height", id)), (v > 0.0).then_some(v)) { ctx.props.button_mut().line_height = v.unwrap_or(0.0).max(0.0); }
    }
    let sr = Rect::from_min_size(pos2(right, lh), vec2(HALF, FIELD));
    if !tp::bound_chip(ui, sr, (id, "letter_spacing"), ctx.bindings, "letter_spacing") {
        let v = ctx.props.button().letter_spacing;
        if let Some(v) = tp::number(ui, sr, Id::new(("text-letter-spacing", id)), (v != 0.0).then_some(v)) { ctx.props.button_mut().letter_spacing = v.unwrap_or(0.0); }
    }
    tp::label(ui, x, ta - 22.0, &ff("Text Align"));
    tp::text_align(ui, Rect::from_min_size(pos2(x, ta), vec2(HALF, FIELD)), id, ctx.props);
    let shadows_top = if mine { ta + 75.0 } else { t + 397.0 };
    ui.painter().text(pos2(x, shadows_top - 28.0), Align2::LEFT_TOP, ff("Shadows"), semibold(13.0), c(ui, Role::FormText));
    let mut remove = None;
    let count = ctx.props.button().text_shadows.len();
    for i in 0..count {
        let card = Rect::from_min_size(pos2(x, shadows_top + i as f32 * (tp::shadow_card_height() + 9.0)), vec2(w, tp::shadow_card_height()));
        if tp::shadow_card(ui, card, id, i, ctx.props, theme) { remove = Some(i); }
    }
    if let Some(i) = remove {
        ctx.props.button_mut().text_shadows.remove(i);
        let colors = &mut ctx.props.button_mut().text_shadow_colors;
        if i < colors.len() { colors.remove(i); }
    }
    let add_top = shadows_top + count as f32 * (tp::shadow_card_height() + 9.0);
    if tp::outlined(ui, Rect::from_min_size(pos2(x, add_top), vec2(HALF + 1.0, FIELD)), Id::new(("text-add-shadow", id)), &ff("Add Shadow")).clicked() {
        let b = ctx.props.button_mut();
        let n = b.text_shadows.len();
        b.text_shadow_colors.resize(n, ColorRef::None);
        b.text_shadows.push([2.0, 2.0, 2.0]);
        b.text_shadow_colors.push(ColorRef::theme("Secondary Text"));
    }
    let overflow_label = add_top + if mine { 42.0 } else { 41.0 };
    tp::label(ui, x, overflow_label, &ff("Text Overflow Replacement"));
    let or = Rect::from_min_size(pos2(x, overflow_label + UNDER - if mine { 1.0 } else { 0.0 }), vec2(w, FIELD));
    let p = &mut *ctx.props;
    let shown = p.text_overflow().map(|m| if m == crate::core::model::TextOverflowMode::Ellipsis { "Ellipsis (...)" } else { m.label() }).unwrap_or("Unspecified");
    let options = ["Unspecified", "Clip", "Ellipsis (...)", "Fade", "Visible"];
    if let Some(i) = select(ui, or, Id::new(("text-overflow", id)), shown, &options) {
        *p.text_overflow_mut() = if i == 0 { None } else { Some(crate::core::model::TextOverflowMode::ALL[i - 1]) };
    }
    lay.y = or.bottom() + AFTER;
    lay.first = false;
}
pub fn font_family(ui: &mut Ui, r: Rect, id: u64, p: &mut WidgetProps, theme: &Theme) {
    let family = p.button().font_family.clone();
    let heading = theme.styles.iter().find(|s| s.name == *p.style()).is_none_or(|s| s.heading_font);
    let shown = if family.is_empty() { if heading { "Primary Family" } else { "Secondary Family" }.to_string() }
        else if family == theme.heading_font { "Primary Family".to_string() } else if family == theme.body_font { "Secondary Family".to_string() } else { family.clone() };
    let lid = Id::new(("text-font-family", id));
    let resp = ui.interact(r, lid, Sense::click());
    tp::frame(ui, r, Color32::TRANSPARENT, false);
    ui.painter().text(pos2(r.left() + 11.0, r.center().y - 1.0), Align2::LEFT_CENTER, ff(&shown), font(), c(ui, Role::FormText));
    ui.painter().text(pos2(r.right() - 16.0, r.center().y + 0.5), Align2::CENTER_CENTER, icon::CHEVRON_DOWN.to_string(), lucide(13.0), c(ui, Role::FormTextMuted));
    if let Some(picked) = crate::setting::general::nav_bar_settings::font_popup(ui, lid, r, resp.clicked(), &shown, theme, true) {
        p.button_mut().font_family = match picked.as_str() { "Primary Family" => theme.heading_font.clone(), "Secondary Family" => theme.body_font.clone(), f => f.to_string() };
    }
}
pub fn spec(ui: &mut Ui, ctx: &mut PanelCtx, rows: &[crate::editor::property::widget_specs::R]) {
    body(ui, |ui, lay| spec_rows(ui, lay, ctx, rows));
}
fn spec_number(raw: &str, decimal_row: bool) -> String {
    let raw = raw.trim();
    if raw.is_empty() || !decimal_row || raw.contains(['.', 'e', 'E']) { raw.to_string() } else { format!("{raw}.0") }
}
pub fn spec_rows(ui: &mut Ui, lay: &mut Lay, ctx: &mut PanelCtx, rows: &[crate::editor::property::widget_specs::R]) {
    use crate::editor::property::widget_specs::{self as ws, F};
    let k = ctx.kind;
    let mut i = 0;
    let mut folded = false;
    while i < rows.len() {
        let row = &rows[i];
        if let F::Head = row.f {
            let ink = c(ui, Role::FormText);
            folded = !sub_head(ui, lay, Id::new(("fine-head", ctx.id, row.label)), &ff(row.label), ink, true);
            i += 1;
            continue;
        }
        if folded && k == Kind::Chart && row.key.ends_with("_labels") { folded = false; lay.y += 2.0; }
        if folded || !ws::visible(ctx.props, k, row) { i += 1; continue; }
        if row.half && row.cols == 4 {
            let run: Vec<&crate::editor::property::widget_specs::R> = rows[i..].iter().take_while(|n| n.half && n.cols == 4).take(4).collect();
            for (c, r) in run.iter().enumerate() {
                let x = lay.x + c as f32 * 72.0;
                tp::label(ui, x, lay.y, &ff(r.label));
                let field = Rect::from_min_size(pos2(x, lay.y + UNDER), vec2(60.0, FIELD));
                let shown = spec_number(&ws::raw(ctx.props, k, r.key), false);
                if let Some(v) = number_field(ui, field, Id::new(("fine-quarter", ctx.id, r.key)), &shown) { ctx.props.spec.insert(r.key.into(), v.map(|v| v.to_string()).unwrap_or_default()); }
            }
            lay.next(UNDER + FIELD);
            i += run.len().max(1);
            continue;
        }
        if row.half {
            let next = rows.get(i + 1).filter(|n| n.half && n.cols == row.cols && row.cols == 2 && ws::visible(ctx.props, k, n));
            let half = lay.half();
            let left = spec_cell(ui, lay, ctx, row, lay.col(0), half);
            if let Some(n) = next { spec_cell(ui, lay, ctx, n, lay.col(1).max(left + GAP), half); }
            lay.next(ROW);
            i += if next.is_some() { 2 } else { 1 };
            continue;
        }
        match row.f {
            F::Switch(_) => {
                let mut v = ws::on(ctx.props, k, row.key);
                let var = (ws::bindable(k, row) || ctx.bindings.contains_key(row.key)).then_some((row.key, VarType::Boolean));
                let enabled = !(k == Kind::Barcode && row.key == "show_text" && ws::text(ctx.props, k, "dims") == "2D Barcode");
                if switch_row(ui, lay, ctx, &ff(row.label), var, &mut v, enabled) { ctx.props.spec.insert(row.key.into(), v.to_string()); }
                if k == Kind::Chart && row.key == "legend_on" { lay.trim = 12.0; }
            }
            F::Check(_) => {
                let mut v = ws::on(ctx.props, k, row.key);
                let var = ws::bindable(k, row).then_some((row.key, VarType::Boolean));
                if check_row(ui, lay, ctx, &ff(row.label), var, &mut v) { ctx.props.spec.insert(row.key.into(), v.to_string()); }
            }
            F::Size => size_pair(ui, lay, ctx, true),
            F::Note => { tp::label(ui, lay.x, lay.y, &ff(row.label)); lay.next(14.0); }
            F::Pad(..) => {
                let mut v = ws::pad(ctx.props, k, row.key);
                let before = v;
                padding_row(ui, lay, ctx, &ff(row.label), row.key, &mut v, false);
                if v != before { ctx.props.spec.insert(row.key.into(), format!("{},{},{},{}", v[0], v[1], v[2], v[3])); }
            }
            F::Shadows => {
                ui.painter().text(pos2(lay.x, lay.y), Align2::LEFT_TOP, ff("Shadows"), semibold(13.0), c(ui, Role::FormText));
                let add = Rect::from_min_size(pos2(lay.x, lay.y + 28.0), vec2(HALF + 1.0, FIELD));
                if tp::outlined(ui, add, Id::new(("fine-shadow", ctx.id, row.key)), &ff("Add Shadow")).clicked() {
                    let mut v = ws::text(ctx.props, k, row.key);
                    if !v.is_empty() { v.push(';'); }
                    v.push_str("2,2,4");
                    ctx.props.spec.insert(row.key.into(), v);
                }
                lay.next(28.0 + FIELD);
            }
            F::TextBlock => text_block(ui, lay, ctx, TextBlock { styling: false, color: "Primary Text" }),
            _ => { spec_cell(ui, lay, ctx, row, lay.x, lay.w); lay.next(ROW); }
        }
        i += 1;
    }
}
fn spec_cell(ui: &mut Ui, lay: &mut Lay, ctx: &mut PanelCtx, row: &crate::editor::property::widget_specs::R, x: f32, w: f32) -> f32 {
    use crate::editor::property::widget_specs::{self as ws, F};
    let (k, key) = (ctx.kind, row.key);
    let expected = match row.f { F::Int(_) => VarType::Integer, F::Color(_) => VarType::Color, F::Text(_) | F::Long(_) | F::Path(_) | F::Icon(_) => VarType::String, F::Switch(_) | F::Check(_) => VarType::Boolean, _ => VarType::Double };
    let var = ws::bindable(k, row).then_some((key, expected));
    let l = label(ui, ctx, x, lay.y, &ff(row.label), var);
    let right = l.right() + if var.is_some() { 16.0 } else { 0.0 };
    let drop = if k == Kind::Draggable && key == "value" { 3.0 } else { 0.0 };
    let field = Rect::from_min_size(pos2(x, lay.y + UNDER + drop), vec2(w, FIELD));
    if var.is_some_and(|(key, _)| tp::bound_chip(ui, field, (ctx.id, key), ctx.bindings, key)) { return right; }
    let id = Id::new(("fine-spec", ctx.id, key));
    if matches!(row.f, F::Num(_)) && matches!(row.label, "Width" | "Height") {
        let raw = ws::raw(ctx.props, k, key);
        let mut value = if raw.trim() == "inf" { Some(f32::INFINITY) } else { raw.trim().parse::<f32>().ok() };
        let unit_key = format!("{key}_unit");
        let mut percent = ctx.props.spec.get(&unit_key).is_some_and(|u| u == "%");
        if size_cell_at(ui, ctx, x, w, lay.y, &ff(row.label), var, &mut value, &mut percent, true, k == Kind::Barcode) {
            ctx.props.spec.insert(key.into(), match value { Some(v) if v.is_infinite() => "inf".into(), Some(v) => v.to_string(), None => String::new() });
            if percent { ctx.props.spec.insert(unit_key, "%".into()); } else { ctx.props.spec.remove(&unit_key); }
        }
        return right;
    }
    match row.f {
        F::Num(_) | F::Int(_) | F::Dec(_) | F::Opt => {
            let shown = spec_number(&ws::raw(ctx.props, k, key), matches!(row.f, F::Num(_)));
            if let Some(v) = number_field(ui, field, id, &shown) {
                let v = v.map(|v| if matches!(row.f, F::Int(_)) { (v.round() as i64).to_string() } else { v.to_string() }).unwrap_or_default();
                ctx.props.spec.insert(key.into(), v);
            }
        }
        F::Text(_) | F::Path(_) | F::Long(_) => {
            let unset_hint = k == Kind::GenUIChat && matches!(key, "welcome_title" | "welcome_subtitle") && !ctx.props.spec.contains_key(key);
            let hint = if k == Kind::Draggable && key == "value" { ff("Unset") } else if unset_hint { ws::text(ctx.props, k, key) } else { String::new() };
            let value = if unset_hint { String::new() } else { ws::text(ctx.props, k, key) };
            if let Some(s) = text_field(ui, field, id, &value, &hint) { ctx.props.spec.insert(key.into(), s); }
        }
        F::Choice(options, _) => {
            let current = if k == Kind::Chart && key.ends_with("_family") && !ctx.props.spec.contains_key(key) { String::new() } else { ws::text(ctx.props, k, key) };
            if let Some(i) = select(ui, field, id, &current, options) { ctx.props.spec.insert(key.into(), options[i].to_string()); }
        }
        F::Color(default) => {
            let mut c = ws::color(ctx.props, k, key);
            let default = ws::decode_color(default);
            let clear = !(k == Kind::Chart && key == "background" && c == default);
            if color(ui, field, id, &mut c, ctx.theme, default, clear) { ctx.props.spec.insert(key.into(), ws::encode_color(&c)); }
        }
        F::Style(_) => {
            let shown = ctx.props.spec.get(key).cloned().unwrap_or_else(|| ff("Custom"));
            let mut names: Vec<String> = vec![ff("Custom")];
            names.extend(ctx.theme.styles.iter().map(|s| s.name.clone()));
            let labels: Vec<&str> = names.iter().map(String::as_str).collect();
            if let Some(i) = select_marked(ui, field, id, &shown, &labels) {
                if i == 0 { ctx.props.spec.remove(key); } else { ctx.props.spec.insert(key.into(), names[i].clone()); }
            }
        }
        F::Seg(options, _) => {
            let current = ws::text(ctx.props, k, key);
            let at = options.iter().position(|(_, l)| *l == current).unwrap_or(0);
            let tips: Vec<String> = options.iter().map(|(_, l)| ff(l)).collect();
            let shown: Vec<(char, &str)> = options.iter().zip(&tips).map(|((g, _), t)| (*g, t.as_str())).collect();
            if let Some(i) = icon_bar(ui, field, id, &shown, at) { ctx.props.spec.insert(key.into(), options[i].1.to_string()); }
        }
        _ => {}
    }
    right
}
pub const DATA_TYPES: [(&str, VarType); 19] = [("Integer", VarType::Integer), ("Double", VarType::Double), ("Boolean", VarType::Boolean),
    ("String", VarType::String), ("ImagePath", VarType::ImagePath), ("VideoPath", VarType::VideoPath), ("AudioPath", VarType::AudioPath),
    ("Color", VarType::Color), ("DocumentReference", VarType::DocumentReference), ("Document", VarType::Document), ("JSON", VarType::Json),
    ("DateTime", VarType::DateTime), ("TimestampRange", VarType::TimestampRange), ("LatLng", VarType::LatLng), ("GooglePlace", VarType::GooglePlace),
    ("Data Type", VarType::DataType), ("Enum", VarType::Enum), ("SQLiteRow", VarType::SqliteRow), ("UploadedFile", VarType::UploadedFile)];
pub fn type_select(ui: &mut Ui, r: Rect, id: Id, current: &str) -> Option<usize> {
    let glyph = |label: &str| DATA_TYPES.iter().find(|(l, _)| *l == label).map_or('\u{e198}', |(_, t)| crate::core::bindings::type_glyph(*t, false));
    let lucide14 = FontId::new(14.0, egui::FontFamily::Name("lucide-light".into()));
    let open_id = id.with("open");
    let open = ui.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false);
    let resp = ui.interact(r, id, Sense::click());
    tp::frame(ui, r, c(ui, Role::FieldFillDeep), open);
    let (ink, muted) = (c(ui, Role::FormText), c(ui, Role::FormTextMuted));
    let current_shown = ff(current);
    ui.painter().text(pos2(r.left() + 17.0, r.center().y), Align2::CENTER_CENTER, glyph(current).to_string(), lucide14.clone(), ink);
    ui.painter().text(pos2(r.left() + 32.0, r.center().y - 1.0), Align2::LEFT_CENTER, &current_shown, font(), ink);
    if open {
        let w = fullapp_ui::control::width(ui, &current_shown, font());
        ui.painter().vline(r.left() + 32.5 + w, (r.center().y - 8.0)..=(r.center().y + 8.0), Stroke::new(1.0, ink));
        ui.painter().text(pos2(r.right() - 14.0, r.center().y), Align2::CENTER_CENTER, icon::X.to_string(), lucide(13.0), muted);
    } else {
        ui.painter().text(pos2(r.right() - 16.0, r.center().y + 0.5), Align2::CENTER_CENTER, icon::CHEVRON_DOWN.to_string(), lucide(13.0), muted);
    }
    if resp.clicked() { ui.data_mut(|d| d.insert_temp(open_id, !open)); }
    if !(open || resp.clicked()) { return None; }
    let rows = DATA_TYPES.len() as f32;
    let rect = Rect::from_min_size(pos2(r.left(), r.bottom() + 5.0), vec2(r.width(), rows * 30.0 + 8.0));
    let mut picked = None;
    egui::Area::new(id.with("list")).order(egui::Order::Foreground).fixed_pos(rect.min).show(ui.ctx(), |ui| {
        ui.allocate_rect(rect, Sense::click());
        ui.painter().rect(rect, 8, c(ui, Role::FormCard), Stroke::new(1.0, c(ui, Role::BuildPanelFineListEdge)), StrokeKind::Inside);
        let inner = rect.shrink2(vec2(1.0, 4.0));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::top_down(egui::Align::Min)));
        child.set_clip_rect(inner);
        egui::ScrollArea::vertical().id_salt(id.with("scroll")).max_height(inner.height()).auto_shrink([false, false]).show(&mut child, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            let (ink, muted, hover) = (c(ui, Role::FormText), c(ui, Role::FormTextMuted), c(ui, Role::BuildPanelFineListHover));
            for (i, (label, ty)) in DATA_TYPES.iter().enumerate() {
                let (row, rr) = ui.allocate_exact_size(vec2(inner.width(), 30.0), Sense::click());
                if rr.hovered() { ui.painter().rect_filled(row.shrink2(vec2(4.0, 0.0)), 6, hover); }
                ui.painter().text(pos2(row.left() + 24.0, row.center().y), Align2::CENTER_CENTER, crate::core::bindings::type_glyph(*ty, false).to_string(), lucide14.clone(), muted);
                ui.painter().text(pos2(row.left() + 42.0, row.center().y), Align2::LEFT_CENTER, ff(label), font(), ink);
                if *label == current { ui.painter().text(pos2(row.right() - 23.0, row.center().y), Align2::CENTER_CENTER, icon::CHECK.to_string(), lucide(14.0), ink); }
                if rr.clicked() { picked = Some(i); }
            }
        });
    });
    let pointer = ui.input(|i| i.pointer.interact_pos());
    let outside = ui.input(|i| i.pointer.any_pressed()) && pointer.is_some_and(|p| !rect.contains(p) && !r.contains(p));
    if picked.is_some() || outside || ui.input(|i| i.key_pressed(egui::Key::Escape)) { ui.data_mut(|d| d.insert_temp(open_id, false)); }
    picked
}
pub const RED: [u8; 4] = [0xE1, 0x53, 0x34, 0xFF];
pub fn radius_row(ui: &mut Ui, lay: &mut Lay, ctx: &mut PanelCtx, key: &'static str, value: Option<f32>, right: f32) -> Option<Option<f32>> {
    let (x, id) = (lay.x, ctx.id);
    let top = lay.y + 3.0;
    tp::label(ui, x, top, &ff("Border Radius"));
    let rid = Id::new(("fine-radius", id, key));
    let cy = top + 8.0;
    let mut out = None;
    let set = value.is_some_and(|v| v > 0.0);
    let track = Rect::from_min_size(pos2(right - if set { 167.0 } else { 145.0 }, cy - 12.0), vec2(80.0, 24.0));
    ui.painter().rect_filled(track, 6, c(ui, Role::BuildPanelFineWell));
    let lit = Rect::from_min_size(track.min + vec2(42.0, 2.0), vec2(36.0, 20.0));
    ui.painter().rect_filled(lit, 5, c(ui, Role::FormSurface));
    ui.painter().text(pos2(track.left() + 20.0, cy), Align2::CENTER_CENTER, icon::LOCK_OPEN.to_string(), lucide(14.0), c(ui, Role::FormTextMuted));
    ui.painter().text(lit.center(), Align2::CENTER_CENTER, icon::LOCK.to_string(), lucide(14.0), c(ui, Role::FormText));
    if set {
        let copy = crate::editor::property::common_props::icon_button(ui, pos2(right - 75.0, cy), icon::COPY, lucide(14.0), rid.with("copy"), &t!("build-panel-fine-copy-style"));
        if copy.clicked() { ui.ctx().copy_text(format!("BorderRadius.circular({})", decimal(value.unwrap_or(0.0)))); }
    }
    crate::editor::property::common_props::icon_button(ui, pos2(right - 46.0, cy), '\u{e0f3}', lucide(14.0), rid.with("token"), &t!("build-panel-fine-radius-token"));
    if crate::editor::property::common_props::icon_button(ui, pos2(right - 15.0, cy), '\u{e148}', lucide(14.0), rid.with("reset"), &t!("build-panel-fine-reset")).clicked() { out = Some(None); }
    let row = Rect::from_min_max(pos2(x, top + UNDER + 3.0), pos2(right, top + UNDER + 3.0 + FIELD));
    let fr = Rect::from_min_max(pos2(row.right() - 96.0, row.top()), row.max);
    if !tp::bound_chip(ui, fr, (id, key), ctx.bindings, key) {
        let rail = Rect::from_min_max(pos2(row.left() + 2.0, row.center().y - 10.0), pos2(fr.left() - 11.0, row.center().y + 10.0));
        let v = value.unwrap_or(0.0);
        let mut share = (v / 24.0).clamp(0.0, 1.0) as f64;
        let before = share;
        let slider = ui.new_child(egui::UiBuilder::new().max_rect(rail)).scope(|ui| { ui.spacing_mut().slider_width = rail.width(); crate::editor::property::opacity::rail(ui, &mut share) }).inner;
        if slider.changed() && share != before { out = Some(Some((share as f32 * 24.0).round())); }
        let shown = value.map(decimal).unwrap_or_default();
        if let (_, Some(text)) = crate::editor::property::common_props::value_field(ui, fr, rid.with("field"), &shown, "", false) {
            let t = text.trim();
            if t.is_empty() { out = Some(None); } else if let Ok(v) = t.parse::<f32>() { if v.is_finite() { out = Some(Some(v.max(0.0))); } }
        }
        let at = Rect::from_center_size(pos2(fr.right() - 16.0, fr.center().y), vec2(20.0, 20.0));
        crate::core::bindings::variable_button_at(ui, at, "Border Radius", id, key, VarType::Double, ctx.bindings, ctx.choices);
    }
    lay.y = row.bottom() + AFTER - 3.0;
    lay.first = false;
    out
}
pub fn icon_chip(ui: &mut Ui, ctx: &mut PanelCtx, x: f32, top: f32, salt: &str, value: &str) -> Option<String> {
    let r = Rect::from_min_size(pos2(x, top), vec2(HALF, FIELD));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r).layout(egui::Layout::top_down(egui::Align::Min)));
    let mut v = value.to_string();
    crate::editor::property::icon_picker::button_clearable(&mut child, ("fine-icon", ctx.id, salt), &mut v, ctx.custom_icons).then_some(v)
}
pub fn text_box(ui: &mut Ui, r: Rect, id: Id, value: &str, hint: &str) -> Option<String> {
    let focused = ui.memory(|m| m.has_focus(id));
    tp::frame(ui, r, Color32::TRANSPARENT, focused);
    let inner = Rect::from_min_max(pos2(r.left() + 10.0, r.top() + 8.0), pos2(r.right() - 8.0, r.bottom() - 6.0));
    let mut text = value.to_string();
    let (ink, muted) = (c(ui, Role::FormText), c(ui, Role::FormTextMuted));
    let resp = ui.put(inner, egui::TextEdit::multiline(&mut text).id(id).frame(false).font(font()).text_color(ink).margin(egui::Margin::ZERO)
        .desired_width(inner.width()).hint_text(egui::RichText::new(hint).font(font()).color(muted)));
    resp.changed().then_some(text)
}
pub fn plain_select(ui: &mut Ui, r: Rect, id: Id, shown: &str, options: &[&str]) -> Option<usize> { let ink = c(ui, Role::FormText); plain_select_in(ui, r, id, shown, options, ink) }
pub fn plain_select_in(ui: &mut Ui, r: Rect, id: Id, shown: &str, options: &[&str], color: Color32) -> Option<usize> {
    let open = ui.data(|d| d.get_temp::<bool>(id.with("open"))).unwrap_or(false);
    let resp = ui.interact(r, id, Sense::click());
    tp::frame(ui, r, Color32::TRANSPARENT, open);
    ui.painter().with_clip_rect(r.shrink2(vec2(10.0, 0.0))).text(pos2(r.left() + 11.0, r.center().y - 1.0), Align2::LEFT_CENTER, shown, font(), color);
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if resp.clicked() { ui.data_mut(|d| d.insert_temp(id.with("open"), !open)); }
    let rows: Vec<String> = options.iter().map(|s| s.to_string()).collect();
    tp::list(ui, id, r, r.width(), &rows, options.iter().position(|o| *o == shown), 8)
}
