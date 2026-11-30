use crate::core::bindings::{Bindings, Choice};
use crate::editor::property::column_props::{bound_chip, icon_bar, label_at, label_line, search_dropdown, switch, tip};
use crate::core::model::{ColorRef, Theme, VarType, WidgetProps};
use fullapp_ui::control::{bold, icon, lucide, regular};
use crate::widget::ui::panel::PanelCtx;
pub use crate::editor::property::widget_specs::{gradient_colors, gradient_stops, set_gradient_colors, set_spec_align, set_spec_color, set_spec_f32, spec_align, spec_color, spec_f32};
use egui::{pos2, vec2, Align2, Color32, FontId, Id, Rect, Sense, Stroke, StrokeKind, Ui};

use crate::editor::tone::ff;
use fullapp_i18n::t;
use fullapp_theme::Role;
pub const COLUMN: f32 = 132.0;
pub const GAP: f32 = 12.0;
pub const FIELD: f32 = 32.0;
const INFINITY: char = fullapp_ui::control::icon::INFINITY;

#[derive(Clone, Copy)]
pub struct At {
    pub x: f32,
    pub w: f32,
    pub node: u64,
}

impl At {
    pub fn right(&self) -> f32 { self.x + self.w }
    pub fn half(&self) -> f32 { self.x + self.w - COLUMN }
    pub fn id(&self, salt: impl std::hash::Hash) -> Id { Id::new(("layout-props", self.node, salt)) }
}

pub fn rule(ui: &Ui, at: At, y: f32) {
    ui.painter().hline((at.x - 12.0)..=(at.right() + 12.0), y + 0.5, Stroke::new(1.0, fullapp_theme::color(ui, Role::BuildPropertySectionRule)));
}

pub fn title(ui: &Ui, x: f32, ink: f32, text: &str) -> Rect {
    ui.painter().text(pos2(x, ink + 6.0), Align2::LEFT_CENTER, ff(text), bold(13.0), fullapp_theme::color(ui, Role::FormText))
}

#[allow(clippy::too_many_arguments)]
pub fn prop_label(ui: &mut Ui, at: At, x: f32, ink: f32, text: &str, binding: Option<(&'static str, VarType)>, bindings: &mut Bindings, choices: &[Choice]) -> Rect {
    match binding {
        Some(b) => label_line(ui, ink, x, &ff(text), Some(b), "", at.node, bindings, choices),
        None => label_at(ui, x, ink, &ff(text), fullapp_theme::color(ui, Role::FormTextMuted)),
    }
}

pub fn number(ui: &mut Ui, r: Rect, id: Id, value: Option<f32>) -> Option<Option<f32>> {
    crate::editor::property::text_panel::number(ui, r, id, value)
}

pub fn number_inset(ui: &mut Ui, r: Rect, inset: f32, id: Id, value: Option<f32>) -> Option<Option<f32>> {
    let shown = value.map(crate::export::codegen::dart_f32).unwrap_or_default();
    let key = id.with("draft");
    let mut text = ui.data(|d| d.get_temp::<String>(key)).unwrap_or_else(|| shown.clone());
    let focused = ui.memory(|m| m.has_focus(id));
    crate::editor::property::text_panel::frame(ui, r, Color32::TRANSPARENT, focused);
    let inner = Rect::from_min_max(pos2(r.left() + 10.0, r.top() + 1.0), pos2(r.right() - inset, r.bottom() - 1.0));
    let resp = ui.put(inner, egui::TextEdit::singleline(&mut text).id(id).frame(false).font(regular(13.0)).text_color(fullapp_theme::color(ui, Role::FormText)).margin(egui::Margin::ZERO).vertical_align(egui::Align::Center));
    let mut out = None;
    if resp.changed() {
        let t = text.trim();
        if t.is_empty() { out = Some(None); } else if let Ok(v) = t.parse::<f32>() { if v.is_finite() { out = Some(Some(v)); } }
    }
    if resp.has_focus() { ui.data_mut(|d| d.insert_temp(key, text)); } else { ui.data_mut(|d| d.remove::<String>(key)); }
    out
}

pub fn integer(ui: &mut Ui, r: Rect, id: Id, value: i64) -> Option<Option<i64>> {
    let key = id.with("draft");
    let mut text = ui.data(|d| d.get_temp::<String>(key)).unwrap_or_else(|| value.to_string());
    let resp = crate::editor::property::text_panel::line(ui, r, id, &mut text, "");
    let mut out = None;
    if resp.changed() {
        let t = text.trim();
        if t.is_empty() { out = Some(None); } else if let Ok(v) = t.parse::<f64>() { if v.is_finite() { out = Some(Some(v.round() as i64)); } }
    }
    if resp.has_focus() { ui.data_mut(|d| d.insert_temp(key, text)); } else { ui.data_mut(|d| d.remove::<String>(key)); }
    out
}

pub fn optional(ui: &mut Ui, r: Rect, id: Id, value: &mut f32) {
    if let Some(v) = number(ui, r, id, (*value > 0.0).then_some(*value)) { *value = v.unwrap_or(0.0).max(0.0); }
}

pub fn infinite_number(ui: &mut Ui, r: Rect, id: Id, value: Option<f32>, infinity_tip: &str) -> Option<Option<f32>> {
    let infinite = value.is_some_and(|v| v.is_infinite());
    let key = id.with("draft");
    let shown = if infinite { "inf".to_string() } else { value.map(crate::export::codegen::dart_f32).unwrap_or_default() };
    let mut text = ui.data(|d| d.get_temp::<String>(key)).unwrap_or_else(|| shown.clone());
    let focused = ui.memory(|m| m.has_focus(id));
    crate::editor::property::text_panel::frame(ui, r, Color32::TRANSPARENT, focused);
    let inner = Rect::from_min_max(pos2(r.left() + 10.0, r.top() + 1.0), pos2(r.right() - 28.0, r.bottom() - 1.0));
    let resp = ui.put(inner, egui::TextEdit::singleline(&mut text).id(id).frame(false).font(regular(13.0)).text_color(fullapp_theme::color(ui, Role::FormText)).margin(egui::Margin::ZERO).vertical_align(egui::Align::Center));
    if infinite && resp.gained_focus() {
        if let Some(mut state) = egui::text_edit::TextEditState::load(ui.ctx(), id) {
            state.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(text.chars().count()))));
            state.store(ui.ctx(), id);
        }
    }
    let mut out = None;
    if resp.changed() {
        let t = text.trim();
        if t.is_empty() { out = Some(None); }
        else if t.eq_ignore_ascii_case("inf") { out = Some(Some(f32::INFINITY)); }
        else if let Ok(v) = t.parse::<f32>() { if v.is_finite() { out = Some(Some(v)); } }
    }
    if resp.has_focus() { ui.data_mut(|d| d.insert_temp(key, text)); } else { ui.data_mut(|d| d.remove::<String>(key)); }
    let glyph = Rect::from_center_size(pos2(r.right() - 14.0, r.center().y), vec2(20.0, 20.0));
    let resp = ui.interact(glyph, id.with("infinity"), Sense::click());
    ui.painter().text(glyph.center(), Align2::CENTER_CENTER, INFINITY.to_string(), lucide(13.0), if infinite || resp.hovered() { fullapp_theme::color(ui, Role::FormText) } else { fullapp_theme::color(ui, Role::FormTextMuted) });
    if !infinity_tip.is_empty() { tip(ui, resp.id.with("tip"), glyph, glyph, infinity_tip, 279.0, false); }
    if resp.clicked() { out = Some(if infinite { None } else { Some(f32::INFINITY) }); }
    out
}

pub fn units(ui: &mut Ui, id: Id, right: f32, top: f32, percent: &mut bool) -> bool {
    let well = Rect::from_min_size(pos2(right - 50.0, top), vec2(50.0, 20.0));
    ui.painter().rect_filled(well, 7, fullapp_theme::color(ui, Role::BuildPanelWell));
    let mut changed = false;
    for (i, (text, pct)) in [("PX", false), ("%", true)].into_iter().enumerate() {
        let cell = Rect::from_min_size(pos2(well.left() + 2.0 + 24.0 * i as f32, top + 2.0), vec2(24.0, 16.0));
        let resp = ui.interact(cell, id.with(("unit", i)), Sense::click());
        let on = *percent == pct;
        if on { ui.painter().rect_filled(cell, 5, fullapp_theme::color(ui, Role::FormSurface)); }
        ui.painter().text(cell.center(), Align2::CENTER_CENTER, text, bold(10.0), if on || resp.hovered() { fullapp_theme::color(ui, Role::FormText) } else { fullapp_theme::color(ui, Role::FormTextMuted) });
        if resp.clicked() && !on { *percent = pct; changed = true; }
    }
    changed
}

pub fn color(ui: &mut Ui, r: Rect, salt: impl std::hash::Hash, c: &mut ColorRef, theme: &Theme, default: ColorRef) {
    let cell = Rect::from_min_max(pos2(r.left(), r.top() + 1.0), pos2(r.right(), r.bottom() - 1.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(cell).layout(egui::Layout::left_to_right(egui::Align::Center)));
    child.set_width(cell.width());
    crate::editor::property::color_chip(&mut child, salt, c, theme, default);
}

pub fn bar(ui: &mut Ui, id: Id, r: Rect, glyphs: &[char], tips: &[&str], selected: usize) -> Option<usize> {
    icon_bar(ui, id, r, glyphs, tips, selected, false)
}

pub fn switch_at(ui: &mut Ui, id: Id, right: f32, cy: f32, on: &mut bool) -> bool {
    switch(ui, id, right, cy, on).changed()
}

#[allow(clippy::too_many_arguments)]
pub fn switch_line(ui: &mut Ui, at: At, ink: f32, text: &str, binding: Option<(&'static str, VarType)>, tip_text: &str, on: &mut bool, bindings: &mut Bindings, choices: &[Choice]) -> bool {
    let r = match binding {
        Some(b) => label_line(ui, ink, at.x, &ff(text), Some(b), tip_text, at.node, bindings, choices),
        None => label_line(ui, ink, at.x, &ff(text), None, tip_text, at.node, bindings, choices),
    };
    let _ = r;
    switch_at(ui, at.id(("switch", text)), at.right(), ink + 5.0, on)
}

pub fn icon_button(ui: &mut Ui, id: Id, c: egui::Pos2, glyph: char, tip_text: &str) -> egui::Response {
    let r = Rect::from_center_size(c, vec2(24.0, 24.0));
    let resp = ui.interact(r, id, Sense::click());
    if resp.hovered() { ui.painter().rect_filled(r, 6, fullapp_theme::color(ui, Role::BuildPropertyHeadHover)); }
    ui.painter().text(c, Align2::CENTER_CENTER, glyph.to_string(), lucide(14.0), if resp.hovered() { fullapp_theme::color(ui, Role::FormText) } else { fullapp_theme::color(ui, Role::FormTextMuted) });
    if resp.hovered() && !tip_text.is_empty() { crate::editor::property::text_panel::tip_below(ui, r, tip_text, 13.0); }
    resp
}

pub fn head(ui: &mut Ui, at: At, y: f32, text: &str, on: Option<&mut bool>, open: bool) -> (Rect, bool) {
    rule(ui, at, y);
    let ink = y + 21.0;
    let t = title(ui, at.x, ink, text);
    let row = Rect::from_min_max(pos2(at.x, y + 1.0), pos2(at.right(), y + 53.0));
    let clicked;
    match on {
        Some(on) => { clicked = switch_at(ui, at.id(("head-switch", text)), at.right(), y + 26.5, on); }
        None => {
            let resp = ui.interact(Rect::from_min_max(pos2(at.x, y + 1.0), pos2(at.right(), y + 46.0)), at.id(("head", text)), Sense::click());
            let chevron = if open { icon::CHEVRON_DOWN } else { icon::CHEVRON_RIGHT };
            ui.painter().text(pos2(at.right() - 8.0, ink + 6.0), Align2::CENTER_CENTER, chevron.to_string(), lucide(14.0), if resp.hovered() { fullapp_theme::color(ui, Role::FormText) } else { fullapp_theme::color(ui, Role::FormTextMuted) });
            clicked = resp.clicked();
        }
    }
    let _ = t;
    (row, clicked)
}

pub fn title_info(ui: &mut Ui, row: Rect, title: Rect, info: &str) {
    if !ui.rect_contains_pointer(row) { return; }
    let c = pos2(title.right() + 9.0, title.center().y);
    ui.painter().text(c, Align2::CENTER_CENTER, icon::INFO.to_string(), lucide(12.0), fullapp_theme::color(ui, Role::FormTextMuted));
    let anchor = Rect::from_center_size(pos2(title.left() + 125.0, title.center().y), vec2(4.0, 16.0));
    tip(ui, Id::new(("layout-title-info", info.len(), row.top() as i32)), row, anchor, info, 279.0, true);
}

pub fn alignment(ui: &mut Ui, at: At, salt: &str, top: f32, value: &mut Option<(f32, f32)>) {
    let area = Rect::from_min_size(pos2(at.x, top), vec2(at.w, 122.0));
    crate::editor::property::common_props::alignment_area(ui, at.id(("alignment", salt)), area, value);
}

fn pick(ui: &mut Ui, id: Id, rect: Rect, options: &[&str], selected: usize) -> Option<usize> {
    let names: Vec<String> = options.iter().map(|option| ff(option)).collect();
    let shown: Vec<&str> = names.iter().map(String::as_str).collect();
    search_dropdown(ui, id, rect, &shown, selected)
}

pub fn body(ui: &mut Ui, h: f32) -> (Ui, At, f32) {
    ui.spacing_mut().item_spacing.y = 0.0;
    let x = ui.max_rect().left();
    let w = ui.available_width();
    let top = ui.cursor().top();
    let (area, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    let child = ui.new_child(egui::UiBuilder::new().max_rect(area));
    (child, At { x, w, node: 0 }, top)
}

const SHAPE_TIPS: [&str; 2] = ["Rectangular Shape", "Circular Shape"];
const BORDER_STYLES: [&str; 4] = ["Solid", "Dotted", "Dashed", "Dashdotted"];
const SIDE_TIPS: [&str; 4] = ["Top", "Right", "Bottom", "Left"];
pub const FITS: [(&str, char, &str); 7] = [("fill", '\u{e121}', "Fill"), ("contain", '\u{e167}', "Contain"), ("cover", '\u{e257}', "Cover"),
    ("fitWidth", '\u{e1c6}', "Fit Width"), ("fitHeight", '\u{e1c7}', "Fit Height"), ("none", '\u{e1b2}', "None"), ("scaleDown", '\u{e220}', "Scale Down")];
pub const GRADIENT_DEFAULT: [&str; 2] = ["Primary", "Secondary"];

fn child_align(p: &WidgetProps) -> Option<(f32, f32)> {
    p.spec.contains_key("child_align").then(|| (p.align().x as f32, p.align().y as f32))
}

fn set_child_align(p: &mut WidgetProps, v: Option<(f32, f32)>) {
    match v {
        Some((x, y)) => {
            *p.align_mut() = crate::core::model::Align9 { x: x.round().clamp(-1.0, 1.0) as i8, y: y.round().clamp(-1.0, 1.0) as i8 };
            p.spec.insert("child_align".into(), "set".into());
        }
        None => {
            *p.align_mut() = crate::core::model::Align9::CENTER;
            p.spec.remove("child_align");
        }
    }
}

fn container_heights(p: &WidgetProps, bg_open: bool) -> [f32; 7] {
    let props = if p.circular() { 337.0 } else { 613.0 };
    let shadow = if p.container().box_shadow { 238.0 } else { 53.0 };
    let colors = gradient_colors(p).len() as f32;
    let gradient = if p.gradient() { 371.0 + 68.0 * (colors - 2.0) } else { 53.0 };
    let background = if bg_open { 391.0 + background_dark_height(p) } else { 53.0 };
    let animated = if p.container().implicit_animated { 193.0 } else { 53.0 };
    let edges = p.spec.contains_key("safe_edges") && p.container().safe_area;
    [props, shadow, gradient, background, 198.0, animated, if edges { 83.0 } else { 53.0 }]
}

pub fn container(ui: &mut Ui, ctx: &mut PanelCtx) {
    let node = ctx.id;
    let bg_id = Id::new(("container-background-open", node));
    let bg_open = ui.data(|d| d.get_temp::<bool>(bg_id)).unwrap_or(false);
    let heights = container_heights(ctx.props, bg_open);
    let total: f32 = heights.iter().sum();
    let (mut child, mut at, top) = body(ui, total);
    at.node = node;
    let ui = &mut child;
    let (theme, choices) = (ctx.theme, ctx.choices);
    let bindings = &mut *ctx.bindings;
    let p = &mut *ctx.props;
    let (x, right) = (at.x, at.half());

    let shape = Rect::from_min_size(pos2(x, top + 2.0), vec2(80.0, FIELD));
    if let Some(i) = bar(ui, at.id("shape"), shape, &[crate::studio::LUCIDE_SQUARE, '\u{e076}'], &SHAPE_TIPS, usize::from(p.circular())) { *p.circular_mut() = i == 1; }
    let circle = p.circular();

    let sizes: &[(&str, &'static str, f32, f32)] = if circle { &[("Diameter", "width", 0.0, 0.0)] } else { &[("Width", "width", 0.0, 0.0), ("Height", "height", 0.0, 0.0)] };
    for (i, (name, key, _, _)) in sizes.iter().enumerate() {
        let lx = if i == 0 { x } else { right };
        let cw = if circle { at.w } else { COLUMN };
        let binding_key = if i == 0 { "width" } else { "height" };
        prop_label(ui, at, lx, top + 46.0, name, Some((binding_key, VarType::Double)), bindings, choices);
        let unit_key = format!("{key}_unit");
        let mut percent = p.spec.get(&unit_key).is_some_and(|u| u == "%");
        if units(ui, at.id(("units", *key)), lx + cw, top + 42.0, &mut percent) {
            if percent { p.spec.insert(unit_key.clone(), "%".into()); } else { p.spec.remove(&unit_key); }
            if circle { if percent { p.spec.insert("height_unit".into(), "%".into()); } else { p.spec.remove("height_unit"); } }
        }
        let field = Rect::from_min_size(pos2(lx, top + 66.0), vec2(cw, FIELD));
        if bound_chip(ui, field, binding_key, VarType::Double, bindings) { continue; }
        let (mode, v) = if i == 0 { (p.width_mode, p.width) } else { (p.height_mode, p.height) };
        let value = match mode { crate::core::model::SizeMode::Auto => None, crate::core::model::SizeMode::Fixed => Some(v), crate::core::model::SizeMode::Fill => Some(f32::INFINITY) };
        let tip_text = if i == 0 { t!("build-property-set-to-infinity-fill-the-available-width") } else { t!("build-property-set-to-infinity-fill-the-available-height") };
        if let Some(new) = infinite_number(ui, field, at.id(("size", *key)), value, &tip_text) {
            let (m, val) = match new { None => (crate::core::model::SizeMode::Auto, v), Some(x) if x.is_infinite() => (crate::core::model::SizeMode::Fill, v), Some(x) => (crate::core::model::SizeMode::Fixed, x) };
            if i == 0 { p.width_mode = m; p.width = val; } else { p.height_mode = m; p.height = val; }
            if circle { p.height_mode = m; p.height = val; }
        }
    }

    prop_label(ui, at, x, top + 110.0, "Fill Color", Some(("fill", VarType::Color)), bindings, choices);
    prop_label(ui, at, right, top + 110.0, "Border Color", Some(("border_color", VarType::Color)), bindings, choices);
    let fill_r = Rect::from_min_size(pos2(x, top + 129.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, fill_r, "fill", VarType::Color, bindings) { color(ui, fill_r, ("container-fill", node), p.fill_mut(), theme, ColorRef::None); }
    let border_r = Rect::from_min_size(pos2(right, top + 129.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, border_r, "border_color", VarType::Color, bindings) { color(ui, border_r, ("container-border", node), p.border_color_mut(), theme, ColorRef::None); }

    let mut y = top + 173.0;
    if !circle {
        radius(ui, at, top + 175.0, p, bindings, choices, true);
        y = top + 281.0;
    }
    prop_label(ui, at, x, y, "Border Width", Some(("border_width", VarType::Double)), bindings, choices);
    prop_label(ui, at, right, y, "Elevation", Some(("elevation", VarType::Double)), bindings, choices);
    let bw = Rect::from_min_size(pos2(x, y + 19.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, bw, "border_width", VarType::Double, bindings) { optional(ui, bw, at.id("border-width"), p.border_width_mut()); }
    let el = Rect::from_min_size(pos2(right, y + 19.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, el, "elevation", VarType::Double, bindings) { optional(ui, el, at.id("elevation"), p.elevation_mut()); }
    y += 63.0;
    label_at(ui, x, y, &ff("Border Style"), fullapp_theme::color(ui, Role::FormTextMuted));
    let style_r = Rect::from_min_size(pos2(x, y + 19.0), vec2(at.w, FIELD));
    let current = BORDER_STYLES.iter().position(|s| *s == p.container().border_style).unwrap_or(0);
    if let Some(i) = pick(ui, at.id("border-style"), style_r, &BORDER_STYLES, current) { p.container_mut().border_style = BORDER_STYLES[i].into(); }
    if !circle {
        label_at(ui, x, top + 413.0, &ff("Border Sides"), fullapp_theme::color(ui, Role::FormTextMuted));
        let sides = Rect::from_min_max(pos2(at.right() - 137.0, top + 403.0), pos2(at.right() - 1.0, top + 435.0));
        ui.painter().rect_filled(sides, 8, fullapp_theme::color(ui, Role::BuildPanelFineWell));
        let c = p.container_mut();
        for (i, (glyph, tip_text)) in [('\u{e435}', SIDE_TIPS[0]), ('\u{e431}', SIDE_TIPS[1]), ('\u{e42c}', SIDE_TIPS[2]), ('\u{e12a}', SIDE_TIPS[3])].into_iter().enumerate() {
            let cell = Rect::from_min_size(pos2(sides.left() + 2.0 + 34.0 * i as f32, sides.top() + 2.0), vec2(30.0, 28.0));
            let resp = ui.interact(cell, at.id(("side", i)), Sense::click());
            let on = c.border_sides[i];
            if on { ui.painter().rect_filled(cell, 6, fullapp_theme::color(ui, Role::FormSurface)); }
            ui.painter().text(cell.center(), Align2::CENTER_CENTER, glyph.to_string(), lucide(14.0), if on || resp.hovered() { fullapp_theme::color(ui, Role::FormText) } else { fullapp_theme::color(ui, Role::FormTextMuted) });
            if resp.hovered() { crate::editor::property::text_panel::tip_below(ui, cell, &ff(tip_text), 6.0); }
            if resp.clicked() { c.border_sides[i] = !on; }
        }
        for (row, keys) in [(top + 447.0, [("Min W", "min_width"), ("Min H", "min_height")]), (top + 511.0, [("Max W", "max_width"), ("Max H", "max_height")])] {
            for (col, (name, key)) in keys.into_iter().enumerate() {
                let lx = if col == 0 { x } else { right };
                prop_label(ui, at, lx, row, name, Some((key, VarType::Double)), bindings, choices);
                let unit_key = format!("{key}_unit");
                let mut percent = p.spec.get(&unit_key).is_some_and(|u| u == "%");
                if units(ui, at.id(("units", key)), lx + COLUMN, row - 4.0, &mut percent) {
                    if percent { p.spec.insert(unit_key.clone(), "%".into()); } else { p.spec.remove(&unit_key); }
                }
                let field = Rect::from_min_size(pos2(lx, row + 20.0), vec2(COLUMN, FIELD));
                if bound_chip(ui, field, key, VarType::Double, bindings) { continue; }
                let c = p.container_mut();
                let slot = match key { "min_width" => &mut c.min_width, "min_height" => &mut c.min_height, "max_width" => &mut c.max_width, _ => &mut c.max_height };
                let value = (*slot != 0.0).then_some(*slot);
                if let Some(v) = infinite_number(ui, field, at.id(("limit", key)), value, "") { *slot = v.unwrap_or(0.0); }
            }
        }
    }
    let clip_ink = if circle { top + 306.0 } else { top + 582.0 };
    label_at(ui, x, clip_ink, &ff("Clip Content"), fullapp_theme::color(ui, Role::FormTextMuted));
    switch_at(ui, at.id("clip"), at.right(), clip_ink + 4.5, &mut p.container_mut().clip);

    let mut y = top + heights[0];
    container_box_shadow(ui, at, y, p, theme, bindings, choices);
    y += heights[1];
    container_gradient(ui, at, y, p, theme, bindings, choices);
    y += heights[2];
    container_background(ui, at, y, p, bg_id, bg_open, ctx.assets, bindings, choices);
    y += heights[3];
    let (_, _) = head(ui, at, y, "Child", None, true);
    label_at(ui, x, y + 51.0, &ff("Child Alignment"), fullapp_theme::color(ui, Role::FormTextMuted));
    let mut v = child_align(p);
    let before = v;
    alignment(ui, at, "child", y + 66.0, &mut v);
    if v != before { set_child_align(p, v); }
    y += heights[4];
    container_animated(ui, at, y, p, bindings, choices);
    y += heights[5];
    container_safe_area(ui, at, y, p);
}

pub fn radius(ui: &mut Ui, at: At, ink: f32, p: &mut WidgetProps, bindings: &mut Bindings, choices: &[Choice], container: bool) -> bool {
    let x = at.x;
    label_at(ui, x, ink, &ff("Border Radius"), fullapp_theme::color(ui, Role::FormTextMuted));
    let corners = crate::widget::container::corners_of(p);
    let lock_id = at.id("radius-locked");
    let mut locked = ui.data(|d| d.get_temp::<bool>(lock_id)).unwrap_or(!container && corners.is_none());
    let well = Rect::from_min_size(pos2(x + if locked && !container { 110.0 } else { 132.0 }, ink - 6.0), vec2(80.0, 24.0));
    ui.painter().rect_filled(well, 7, fullapp_theme::color(ui, Role::BuildPanelFineWell));
    for (i, (glyph, tip_text, value)) in [(icon::LOCK_OPEN, t!("build-property-independent-radius"), false), (icon::LOCK, t!("build-property-uniform-radius"), true)].into_iter().enumerate() {
        let cell = Rect::from_min_size(pos2(well.left() + 2.0 + 40.0 * i as f32, well.top() + 2.0), vec2(36.0, 20.0));
        let resp = ui.interact(cell, at.id(("radius-mode", i)), Sense::click());
        let on = locked == value;
        if on { ui.painter().rect_filled(cell, 6, fullapp_theme::color(ui, Role::FormSurface)); }
        ui.painter().text(cell.center(), Align2::CENTER_CENTER, glyph.to_string(), lucide(14.0), if on || resp.hovered() { fullapp_theme::color(ui, Role::FormText) } else { fullapp_theme::color(ui, Role::FormTextMuted) });
        tip(ui, resp.id.with("tip"), cell, Rect::from_x_y_ranges(cell.x_range(), well.y_range()), &tip_text, 279.0, false);
        if resp.clicked() && !on { locked = value; }
    }
    ui.data_mut(|d| d.insert_temp(lock_id, locked));
    let cy = well.center().y;
    let mut next = at.right() - 15.0;
    if icon_button(ui, at.id("radius-reset"), pos2(next, cy), '\u{e148}', &t!("build-property-reset-border-radius")).clicked() {
        *p.radius_mut() = 0.0;
        p.spec.remove("radii");
    }
    next -= 30.0;
    icon_button(ui, at.id("radius-token"), pos2(next, cy), '\u{e0f3}', &t!("build-property-set-from-radius-design-token"));
    next -= 30.0;
    if locked && !container {
        if icon_button(ui, at.id("radius-copy"), pos2(next, cy), icon::COPY, &t!("build-property-copy-style")).clicked() {
            ui.ctx().copy_text(format!("BorderRadius.circular({})", crate::export::codegen::dart_f32(p.radius())));
        }
    }
    let fields = ink + if container { 22.0 } else { 21.0 };
    if locked {
        let field = Rect::from_min_max(pos2(at.right() - 96.0, fields), pos2(at.right(), fields + FIELD));
        let track = Rect::from_min_max(pos2(x + 10.0, field.center().y - 2.0), pos2(field.left() - 19.0, field.center().y + 2.0));
        let all = corners.map(|c| c[0]).unwrap_or(p.radius());
        let knob = track.left() + track.width() * (all / 24.0).clamp(0.0, 1.0);
        let sr = ui.interact(track.expand2(vec2(8.0, 10.0)), at.id("radius-slider"), Sense::click_and_drag());
        if let Some(pos) = sr.interact_pointer_pos().filter(|_| sr.dragged() || sr.clicked()) {
            *p.radius_mut() = (((pos.x - track.left()) / track.width()).clamp(0.0, 1.0) * 24.0).round();
            p.spec.remove("radii");
        }
        ui.painter().rect_filled(track, 2, fullapp_theme::color(ui, Role::BuildPropertySliderTrack));
        ui.painter().rect_filled(Rect::from_min_max(track.min, pos2(knob, track.bottom())), 2, fullapp_theme::color(ui, Role::Accent));
        ui.painter().circle_filled(pos2(knob, track.center().y), 7.0, fullapp_theme::color(ui, Role::Knob));
        if !bound_chip(ui, field, "radius", VarType::Double, bindings) {
            if let Some(v) = number_inset(ui, field, 30.0, at.id("radius-all"), Some(all)) {
                *p.radius_mut() = v.unwrap_or(0.0).max(0.0);
                p.spec.remove("radii");
            }
            crate::core::bindings::variable_button_at(ui, Rect::from_center_size(pos2(field.right() - 16.0, field.center().y), vec2(20.0, 20.0)), "Border Radius", at.node, "radius", VarType::Double, bindings, choices);
        }
    } else {
        let w = 106.0;
        let mut r = corners.unwrap_or([p.radius(); 4]);
        let before = r;
        for (slot, (cx, row)) in [(0usize, (x, 0.0)), (1, (at.right() - w, 0.0)), (2, (x, 1.0)), (3, (at.right() - w, 1.0))] {
            let cell = Rect::from_min_size(pos2(cx, fields + 1.0 + row * 40.0), vec2(w, FIELD));
            let key = crate::editor::property::RADIUS_KEYS[slot];
            if bound_chip(ui, cell, key, VarType::Double, bindings) { continue; }
            let value = corners.and_then(|c| (c[slot] > 0.0).then_some(c[slot])).or_else(|| (container && r[slot] > 0.0).then_some(r[slot]));
            if let Some(v) = number_inset(ui, cell, 30.0, at.id(("radius-corner", slot)), value) { r[slot] = v.unwrap_or(0.0).max(0.0); }
            crate::core::bindings::variable_button_at(ui, Rect::from_center_size(pos2(cell.right() - 16.0, cell.center().y), vec2(20.0, 20.0)), "Border Radius", at.node, key, VarType::Double, bindings, choices);
        }
        let b = Rect::from_center_size(pos2(x + at.w / 2.0, fields + 1.0 + 36.0), vec2(48.0, 48.0));
        let stroke = Stroke::new(1.5, fullapp_theme::color(ui, Role::BuildPropertyCornerMark));
        for (corner, dx, dy) in [(b.left_top(), 1.0, 1.0), (b.right_top(), -1.0, 1.0), (b.left_bottom(), 1.0, -1.0), (b.right_bottom(), -1.0, -1.0)] {
            ui.painter().line_segment([corner, corner + vec2(20.0 * dx, 0.0)], stroke);
            ui.painter().line_segment([corner, corner + vec2(0.0, 20.0 * dy)], stroke);
        }
        if r != before {
            if r.iter().all(|v| *v == r[0]) { *p.radius_mut() = r[0]; p.spec.remove("radii"); }
            else { *p.radius_mut() = r.iter().copied().fold(0.0, f32::max); p.spec.insert("radii".into(), format!("{},{},{},{}", r[0], r[1], r[2], r[3])); }
        }
    }
    locked
}

fn container_box_shadow(ui: &mut Ui, at: At, y: f32, p: &mut WidgetProps, theme: &Theme, bindings: &mut Bindings, choices: &[Choice]) {
    let mut on = p.container().box_shadow;
    let (_, clicked) = head(ui, at, y, "Box Shadow", Some(&mut on), false);
    if clicked { p.container_mut().box_shadow = on; }
    let cy = y + 26.5;
    icon_button(ui, at.id("shadow-token"), pos2(at.right() - 50.0, cy), '\u{e0f3}', &t!("build-property-shadow-design-tokens"));
    if !on { return; }
    if icon_button(ui, at.id("shadow-copy"), pos2(at.right() - 80.0, cy), icon::COPY, &t!("build-property-copy-style")).clicked() {
        ui.ctx().copy_text(crate::widget::container::shadow_code(p));
    }
    let x = at.x;
    let right = at.half();
    prop_label(ui, at, x, y + 51.0, "Shadow Color", Some(("shadow_color", VarType::Color)), bindings, choices);
    let cr = Rect::from_min_size(pos2(x, y + 70.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, cr, "shadow_color", VarType::Color, bindings) {
        let mut c = spec_color(p, "shadow_color", ColorRef::Custom([0, 0, 0, 0x33]));
        let before = c.clone();
        ui.data_mut(|d| d.insert_temp(Id::new("color_chip_inherit"), true));
        color(ui, cr, ("container-shadow-color", at.node), &mut c, theme, ColorRef::Custom([0, 0, 0, 0x33]));
        ui.data_mut(|d| d.remove::<bool>(Id::new("color_chip_inherit")));
        if c != before { set_spec_color(p, "shadow_color", &c); }
    }
    for (row, keys) in [(y + 114.0, [("Blur", "shadow_blur", 4.0f32), ("Spread", "shadow_spread", 0.0)]), (y + 177.0, [("Offset X", "shadow_dx", 0.0), ("Offset Y", "shadow_dy", 2.0)])] {
        for (col, (name, key, default)) in keys.into_iter().enumerate() {
            let (lx, cw) = if row == y + 114.0 { (x + col as f32 * 138.0, 125.0) } else { (if col == 0 { x } else { right }, COLUMN) };
            prop_label(ui, at, lx, row, name, Some((key, VarType::Double)), bindings, choices);
            let r = Rect::from_min_size(pos2(lx, row + 19.0), vec2(cw, FIELD));
            if bound_chip(ui, r, key, VarType::Double, bindings) { continue; }
            let value = spec_f32(p, key).or((key != "shadow_spread").then_some(default));
            if let Some(v) = number(ui, r, at.id(key), value) { set_spec_f32(p, key, v); }
        }
    }
}

pub(crate) fn container_gradient(ui: &mut Ui, at: At, y: f32, p: &mut WidgetProps, theme: &Theme, bindings: &mut Bindings, choices: &[Choice]) {
    let was = p.gradient();
    let mut on = was;
    let (_, clicked) = head(ui, at, y, "Gradient", Some(&mut on), false);
    let cy = y + 26.5;
    let templates = icon_button(ui, at.id("gradient-templates"), pos2(at.right() - 46.0, cy), ' ', &t!("build-property-add-gradients-from-templates"));
    templates_icon(ui.painter(), pos2(at.right() - 46.0, cy), if templates.hovered() { fullapp_theme::color(ui, Role::FormText) } else { fullapp_theme::color(ui, Role::FormTextMuted) });
    if (clicked && on) || (templates.clicked() && !was) {
        *p.gradient_mut() = true;
        if !p.spec.contains_key("gradient_colors") {
            set_gradient_colors(p, &GRADIENT_DEFAULT.map(ColorRef::theme));
            p.spec.insert("gradient_stops".into(), "0,1".into());
        }
    } else if clicked {
        *p.gradient_mut() = false;
    }
    if !p.gradient() { return; }
    if icon_button(ui, at.id("gradient-copy"), pos2(at.right() - 80.0, cy), icon::COPY, &t!("build-property-copy-style")).clicked() {
        ui.ctx().copy_text(crate::widget::container::gradient_code(&crate::export::codegen::Names::STANDARD, p));
    }
    let x = at.x;
    let right = at.half();
    label_at(ui, x, y + 51.0, &ff("Type"), fullapp_theme::color(ui, Role::FormTextMuted));
    let types = ["Linear", "Radial"];
    let current = usize::from(p.spec.get("gradient_type").is_some_and(|t| t == "radial"));
    if let Some(i) = pick(ui, at.id("gradient-type"), Rect::from_min_size(pos2(x, y + 70.0), vec2(at.w, FIELD)), &types, current) {
        if i == 1 { p.spec.insert("gradient_type".into(), "radial".into()); } else { p.spec.remove("gradient_type"); }
    }
    let radial = p.spec.get("gradient_type").is_some_and(|t| t == "radial");
    let (name, key, default) = if radial { ("Radius", "gradient_radius", None) } else { ("Angle (Degrees)", "gradient_angle", Some(0.0)) };
    prop_label(ui, at, x, y + 114.0, name, Some((key, VarType::Double)), bindings, choices);
    let ar = Rect::from_min_size(pos2(x, y + 133.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, ar, key, VarType::Double, bindings) {
        if let Some(v) = number(ui, ar, at.id(key), spec_f32(p, key).or(default)) { set_spec_f32(p, key, v); }
    }
    let mut colors = gradient_colors(p);
    let mut stops = gradient_stops(p, colors.len());
    let mut remove = None;
    let mut changed = false;
    for i in 0..colors.len() {
        let row = y + 178.0 + 68.0 * i as f32;
        prop_label(ui, at, x, row, &t!("build-property-color-n", number = (i + 1).to_string()), None, bindings, choices);
        prop_label(ui, at, right, row, "Transition Point", None, bindings, choices);
        let cr = Rect::from_min_size(pos2(x, row + 23.0), vec2(COLUMN, FIELD));
        let mut c = colors[i].clone();
        color(ui, cr, ("container-gradient-color", at.node, i), &mut c, theme, ColorRef::None);
        if c != colors[i] { colors[i] = c; changed = true; }
        let sr = Rect::from_min_size(pos2(right, row + 23.0), vec2(106.0, FIELD));
        let shown = stops[i].or(if colors.len() > 1 { Some(i as f32 / (colors.len() - 1) as f32) } else { Some(0.0) });
        if let Some(v) = number(ui, sr, at.id(("gradient-stop", i)), shown) { stops[i] = v.map(|v| v.clamp(0.0, 1.0)); changed = true; }
        let trash = icon_button(ui, at.id(("gradient-trash", i)), pos2(at.right() - 11.0, row + 39.0), icon::TRASH, "");
        if trash.clicked() { remove = Some(i); }
        for (lx, name) in [(x, t!("build-property-color-n", number = (i + 1).to_string())), (right, ff("Transition Point"))] {
            let w = ui.painter().layout_no_wrap(name, regular(13.0), fullapp_theme::color(ui, Role::FormTextMuted)).size().x;
            ui.painter().text(pos2(lx + w + 13.0, row + 6.0), Align2::CENTER_CENTER, "\u{e986}", FontId::new(15.0, egui::FontFamily::Name("flutterflow-icons".into())), fullapp_theme::color(ui, Role::BuildPropertyVariableIcon));
        }
    }
    if let Some(i) = remove {
        colors.remove(i);
        if i < stops.len() { stops.remove(i); }
        changed = true;
    }
    let add = Rect::from_min_size(pos2(x, y + 329.0 + 68.0 * (colors.len() as f32 - 2.0)), vec2(117.0, FIELD));
    if crate::editor::property::text_panel::outlined(ui, add, at.id("gradient-add"), &t!("build-property-add-color")).clicked() {
        colors.push(ColorRef::theme("Tertiary"));
        stops.push(None);
        changed = true;
    }
    if changed {
        set_gradient_colors(p, &colors);
        let list: Vec<String> = stops.iter().map(|s| s.map(crate::export::codegen::dart_f32).unwrap_or_default()).collect();
        p.spec.insert("gradient_stops".into(), list.join(","));
    }
}

#[allow(clippy::too_many_arguments)]
fn container_background(ui: &mut Ui, at: At, y: f32, p: &mut WidgetProps, open_id: Id, open: bool, assets: &[String], bindings: &mut Bindings, choices: &[Choice]) {
    let (_, clicked) = head(ui, at, y, "Background Image", None, open);
    if clicked { ui.data_mut(|d| d.insert_temp(open_id, !open)); }
    if !open { return; }
    let x = at.x;
    let right = at.half();
    if icon_button(ui, at.id("background-reset"), pos2(at.right() - 30.0, y + 27.0), '\u{e148}', &t!("build-property-reset-background-image")).clicked() {
        p.container_mut().background_image.clear();
        for k in ["bg_type", "bg_cached", "bg_fit", "bg_align", "bg_dark"] { p.spec.remove(k); }
    }
    label_at(ui, x, y + 51.0, &ff("Image Type"), fullapp_theme::color(ui, Role::FormTextMuted));
    label_at(ui, right, y + 51.0, &ff("Cached"), fullapp_theme::color(ui, Role::FormTextMuted));
    let types = ["Network", "Asset"];
    let current = usize::from(p.spec.get("bg_type").is_some_and(|t| t == "asset"));
    if let Some(i) = pick(ui, at.id("background-type"), Rect::from_min_size(pos2(x, y + 70.0), vec2(COLUMN, FIELD)), &types, current) {
        if i == 1 { p.spec.insert("bg_type".into(), "asset".into()); } else { p.spec.remove("bg_type"); }
    }
    let mut cached = p.spec.get("bg_cached").is_some_and(|v| v == "true");
    if switch_at(ui, at.id("background-cached"), right + 30.0, y + 86.0, &mut cached) {
        if cached { p.spec.insert("bg_cached".into(), "true".into()); } else { p.spec.remove("bg_cached"); }
    }
    prop_label(ui, at, x, y + 114.0, "Path", Some(("bg_path", VarType::ImagePath)), bindings, choices);
    let path_r = Rect::from_min_size(pos2(x, y + 132.0), vec2(at.w - 45.0, FIELD + 1.0));
    if !bound_chip(ui, path_r, "bg_path", VarType::ImagePath, bindings) {
        let mut path = p.container().background_image.clone();
        if crate::editor::property::text_panel::line(ui, path_r, at.id("background-path"), &mut path, "").changed() { p.container_mut().background_image = path; }
    }
    let search = Rect::from_min_size(pos2(at.right() - 32.0, y + 133.0), vec2(32.0, 31.0));
    let sr = ui.interact(search, at.id("background-search"), Sense::click());
    ui.painter().rect(search, 8, Color32::TRANSPARENT, Stroke::new(1.0, fullapp_theme::color(ui, Role::BuildPropertySearchEdge)), StrokeKind::Inside);
    ui.painter().text(search.center(), Align2::CENTER_CENTER, icon::SEARCH.to_string(), lucide(14.0), if sr.hovered() { fullapp_theme::color(ui, Role::FormText) } else { fullapp_theme::color(ui, Role::FormTextMuted) });
    let list_id = at.id("background-assets");
    if sr.clicked() { ui.data_mut(|d| d.insert_temp(list_id.with("open"), true)); }
    let rows: Vec<String> = assets.iter().map(|a| crate::render::media::name(a)).collect();
    if let Some(i) = crate::editor::property::text_panel::list(ui, list_id, path_r, at.w, &rows, None, 8) {
        p.container_mut().background_image = assets[i].clone();
        p.spec.insert("bg_type".into(), "asset".into());
    }
    label_at(ui, x, y + 177.0, &ff("Box Fit"), fullapp_theme::color(ui, Role::FormTextMuted));
    let fit_bar = Rect::from_min_size(pos2(x, y + 200.0), vec2(214.0, FIELD));
    let fit = p.spec.get("bg_fit").cloned().unwrap_or_else(|| "cover".into());
    let at_fit = FITS.iter().position(|(n, _, _)| *n == fit).unwrap_or(2);
    let glyphs: Vec<char> = FITS.iter().map(|f| f.1).collect();
    let tips: Vec<&str> = FITS.iter().map(|f| f.2).collect();
    if let Some(i) = bar(ui, at.id("background-fit"), fit_bar, &glyphs, &tips, at_fit) {
        if FITS[i].0 == "cover" { p.spec.remove("bg_fit"); } else { p.spec.insert("bg_fit".into(), FITS[i].0.into()); }
    }
    label_at(ui, x, y + 244.0, &ff("Image Alignment"), fullapp_theme::color(ui, Role::FormTextMuted));
    let mut v = spec_align(p, "bg_align");
    let before = v;
    alignment(ui, at, "background", y + 259.0, &mut v);
    if v != before { set_spec_align(p, "bg_align", v); }
    if p.spec.get("bg_type").is_some_and(|t| t == "asset") {
        let cy = y + 391.0;
        label_at(ui, x, cy - 5.0, &ff("Set Dark Mode"), fullapp_theme::color(ui, Role::FormTextMuted));
        let mut dark = p.spec.contains_key("bg_dark");
        if switch_at(ui, at.id("background-dark"), at.right(), cy, &mut dark) {
            if dark { p.spec.insert("bg_dark".into(), String::new()); } else { p.spec.remove("bg_dark"); }
        }
        if dark {
            label_at(ui, x, cy + 31.0, &ff("Dark Mode Image"), fullapp_theme::color(ui, Role::FormTextMuted));
            let current = p.spec.get("bg_dark").cloned().unwrap_or_default();
            let mut choices: Vec<String> = assets.to_vec();
            if !current.is_empty() && !choices.contains(&current) { choices.push(current.clone()); }
            let names: Vec<String> = std::iter::once(ff("None")).chain(choices.iter().map(|a| crate::render::media::name(a))).collect();
            let refs: Vec<&str> = names.iter().map(String::as_str).collect();
            let at_dark = choices.iter().position(|a| *a == current).map_or(0, |i| i + 1);
            if let Some(i) = search_dropdown(ui, at.id("background-dark-image"), Rect::from_min_size(pos2(x, cy + 50.0), vec2(at.w, FIELD)), &refs, at_dark) {
                p.spec.insert("bg_dark".into(), if i == 0 { String::new() } else { choices[i - 1].clone() });
            }
        }
    }
}

fn background_dark_height(p: &WidgetProps) -> f32 {
    if !p.spec.get("bg_type").is_some_and(|t| t == "asset") { return 0.0; }
    if p.spec.contains_key("bg_dark") { 100.0 } else { 36.0 }
}

fn container_animated(ui: &mut Ui, at: At, y: f32, p: &mut WidgetProps, bindings: &mut Bindings, choices: &[Choice]) {
    let mut on = p.container().implicit_animated;
    let (row, clicked) = head(ui, at, y, "Implicit Animated", Some(&mut on), false);
    if clicked { p.container_mut().implicit_animated = on; }
    let t = ui.painter().layout_no_wrap(ff("Implicit Animated"), bold(13.0), fullapp_theme::color(ui, Role::FormText)).rect.translate(vec2(at.x, y + 21.0 - 3.0));
    let head_row = Rect::from_min_max(row.min, pos2(row.right(), y + 53.0));
    title_info(ui, head_row, t, &t!("build-property-implicit-animation-tip"));
    if !on { return; }
    let x = at.x;
    label_at(ui, x, y + 51.0, &ff("Animation Curve"), fullapp_theme::color(ui, Role::FormTextMuted));
    let curves = crate::action::CURVE_CHOICES;
    let shown = p.spec.get("anim_curve").cloned().unwrap_or_else(|| "Unset".into());
    let current = curves.iter().position(|c| *c == shown).unwrap_or(0);
    if let Some(i) = pick(ui, at.id("animation-curve"), Rect::from_min_size(pos2(x, y + 70.0), vec2(at.w, FIELD)), curves, current) {
        if i == 0 { p.spec.remove("anim_curve"); } else { p.spec.insert("anim_curve".into(), curves[i].into()); }
    }
    prop_label(ui, at, x, y + 131.0, "Duration (ms)", Some(("anim_duration", VarType::Double)), bindings, choices);
    let field = Rect::from_min_max(pos2(at.right() - 96.0, y + 151.0), pos2(at.right(), y + 151.0 + FIELD));
    let ms = spec_f32(p, "anim_duration").unwrap_or(100.0);
    let track = Rect::from_min_max(pos2(x + 10.0, field.center().y - 2.0), pos2(field.left() - 19.0, field.center().y + 2.0));
    let knob = track.left() + track.width() * (ms / 3000.0).clamp(0.0, 1.0);
    let sr = ui.interact(track.expand2(vec2(8.0, 10.0)), at.id("animation-slider"), Sense::click_and_drag());
    if let Some(pos) = sr.interact_pointer_pos().filter(|_| sr.dragged() || sr.clicked()) {
        set_spec_f32(p, "anim_duration", Some((((pos.x - track.left()) / track.width()).clamp(0.0, 1.0) * 3000.0).round()));
    }
    ui.painter().rect_filled(track, 2, fullapp_theme::color(ui, Role::BuildPropertySliderTrack));
    ui.painter().rect_filled(Rect::from_min_max(track.min, pos2(knob, track.bottom())), 2, fullapp_theme::color(ui, Role::Accent));
    ui.painter().circle_filled(pos2(knob, track.center().y), 7.0, fullapp_theme::color(ui, Role::Knob));
    if let Some(v) = number(ui, field, at.id("animation-ms"), Some(ms)) { set_spec_f32(p, "anim_duration", Some(v.unwrap_or(100.0).clamp(0.0, 10000.0))); }
}

fn container_safe_area(ui: &mut Ui, at: At, y: f32, p: &mut WidgetProps) {
    rule(ui, at, y);
    let cy = y + 27.0;
    label_at(ui, at.x, cy - 5.0, &ff("Safe Area"), fullapp_theme::color(ui, Role::FormTextMuted));
    let mut each = p.spec.contains_key("safe_edges");
    let seg = Rect::from_min_max(pos2(at.right() - 103.0, y + 11.0), pos2(at.right() - 39.0, y + 43.0));
    ui.painter().rect_filled(seg, 8, fullapp_theme::color(ui, Role::BuildPanelWell));
    for (i, (glyph, tip_text, value)) in [(crate::studio::LUCIDE_SCAN, t!("build-property-independent-edges"), true), (crate::studio::LUCIDE_SQUARE, t!("build-property-all-edges"), false)].into_iter().enumerate() {
        let cell = Rect::from_min_size(pos2(seg.left() + 2.0 + 30.0 * i as f32, seg.top() + 2.0), vec2(30.0, 28.0));
        let resp = ui.interact(cell, at.id(("safe-mode", i)), Sense::click());
        let on = each == value;
        if on { ui.painter().rect(cell, 6, fullapp_theme::color(ui, Role::FormSurface), Stroke::new(1.0, fullapp_theme::color(ui, Role::BuildPanelEdge)), StrokeKind::Inside); }
        ui.painter().text(cell.center(), Align2::CENTER_CENTER, glyph.to_string(), lucide(13.0), if on || resp.hovered() { fullapp_theme::color(ui, Role::FormText) } else { fullapp_theme::color(ui, Role::FormTextMuted) });
        if resp.hovered() { crate::editor::property::text_panel::tip_below(ui, cell, &tip_text, 6.0); }
        if resp.clicked() && !on { each = value; }
    }
    if each != p.spec.contains_key("safe_edges") {
        if each { p.spec.insert("safe_edges".into(), "1,1,1,1".into()); } else { p.spec.remove("safe_edges"); }
    }
    switch_at(ui, at.id("safe-area"), at.right(), cy, &mut p.container_mut().safe_area);
    if each && p.container().safe_area {
        let mut edges: Vec<bool> = p.spec.get("safe_edges").map(|s| s.split(',').map(|v| v.trim() == "1").collect()).unwrap_or_default();
        edges.resize(4, true);
        let before = edges.clone();
        for (i, name) in ["Top", "Left", "Right", "Bottom"].into_iter().enumerate() {
            let cell = Rect::from_min_size(pos2(at.x + 69.0 * i as f32, y + 50.0), vec2(66.0, 20.0));
            let resp = ui.interact(cell, at.id(("safe-edge", i)), Sense::click());
            let bx = Rect::from_min_size(pos2(cell.left(), cell.center().y - 7.0), vec2(14.0, 14.0));
            ui.painter().rect(bx, 3, if edges[i] { fullapp_theme::color(ui, Role::FormAccent) } else { Color32::TRANSPARENT }, Stroke::new(1.0, fullapp_theme::color(ui, Role::BuildPanelEdge)), StrokeKind::Inside);
            if edges[i] { ui.painter().text(bx.center(), Align2::CENTER_CENTER, icon::CHECK.to_string(), lucide(10.0), fullapp_theme::color(ui, Role::AccentText)); }
            ui.painter().text(pos2(bx.right() + 6.0, cell.center().y), Align2::LEFT_CENTER, ff(name), regular(13.0), fullapp_theme::color(ui, Role::FormTextMuted));
            if resp.clicked() { edges[i] = !edges[i]; }
        }
        if edges != before { p.spec.insert("safe_edges".into(), edges.iter().map(|e| if *e { "1" } else { "0" }).collect::<Vec<_>>().join(",")); }
    }
}

pub fn container_height_for_tests(p: &WidgetProps) -> f32 { container_heights(p, false).iter().sum() }

fn align_or_unset(p: &WidgetProps, default: crate::core::model::Align9) -> Option<(f32, f32)> {
    (p.spec.contains_key("child_align") || p.align() != default).then(|| (p.align().x as f32, p.align().y as f32))
}

fn set_align_or_unset(p: &mut WidgetProps, v: Option<(f32, f32)>, default: crate::core::model::Align9) {
    match v {
        Some((x, y)) => {
            *p.align_mut() = crate::core::model::Align9 { x: x.round().clamp(-1.0, 1.0) as i8, y: y.round().clamp(-1.0, 1.0) as i8 };
            p.spec.insert("child_align".into(), "set".into());
        }
        None => { *p.align_mut() = default; p.spec.remove("child_align"); }
    }
}

pub fn size_pair(ui: &mut Ui, at: At, ink: f32, p: &mut WidgetProps, bindings: &mut Bindings, choices: &[Choice]) {
    for (i, (name, key)) in [("Width", "width"), ("Height", "height")].into_iter().enumerate() {
        let lx = if i == 0 { at.x } else { at.half() };
        prop_label(ui, at, lx, ink, name, Some((key, VarType::Double)), bindings, choices);
        let unit_key = format!("{key}_unit");
        let mut percent = p.spec.get(&unit_key).is_some_and(|u| u == "%");
        if units(ui, at.id(("units", key)), lx + COLUMN, ink - 4.0, &mut percent) {
            if percent { p.spec.insert(unit_key.clone(), "%".into()); } else { p.spec.remove(&unit_key); }
        }
        let field = Rect::from_min_size(pos2(lx, ink + 20.0), vec2(COLUMN, FIELD));
        if bound_chip(ui, field, key, VarType::Double, bindings) { continue; }
        let (mode, v) = if i == 0 { (p.width_mode, p.width) } else { (p.height_mode, p.height) };
        let value = match mode { crate::core::model::SizeMode::Auto => None, crate::core::model::SizeMode::Fixed => Some(v), crate::core::model::SizeMode::Fill => Some(f32::INFINITY) };
        let tip_text = if i == 0 { t!("build-property-set-to-infinity-fill-the-available-width") } else { t!("build-property-set-to-infinity-fill-the-available-height") };
        if let Some(new) = infinite_number(ui, field, at.id(("size", key)), value, &tip_text) {
            let (m, val) = match new { None => (crate::core::model::SizeMode::Auto, v), Some(x) if x.is_infinite() => (crate::core::model::SizeMode::Fill, v), Some(x) => (crate::core::model::SizeMode::Fixed, x) };
            if i == 0 { p.width_mode = m; p.width = val; } else { p.height_mode = m; p.height = val; }
        }
    }
}

pub fn stack(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (mut child, mut at, top) = body(ui, 217.0);
    at.node = ctx.id;
    let ui = &mut child;
    let p = &mut *ctx.props;
    size_pair(ui, at, top + 6.0, p, ctx.bindings, ctx.choices);
    label_at(ui, at.x, top + 70.0, &ff("Default Child Alignment"), fullapp_theme::color(ui, Role::FormTextMuted));
    let mut v = align_or_unset(p, crate::core::model::Align9::TOP_LEFT);
    let before = v;
    alignment(ui, at, "stack", top + 86.0, &mut v);
    if v != before { set_align_or_unset(p, v, crate::core::model::Align9::TOP_LEFT); }
}

pub fn card(ui: &mut Ui, ctx: &mut PanelCtx) {
    let lock_id = Id::new(("layout-props", ctx.id, "radius-locked"));
    let locked = ui.data(|d| d.get_temp::<bool>(lock_id)).unwrap_or(!ctx.props.spec.contains_key("radii"));
    let (mut child, mut at, top) = body(ui, if locked { 134.0 } else { 174.0 });
    at.node = ctx.id;
    let ui = &mut child;
    let (theme, choices) = (ctx.theme, ctx.choices);
    let bindings = &mut *ctx.bindings;
    let p = &mut *ctx.props;
    prop_label(ui, at, at.x, top + 5.0, "Color", Some(("fill", VarType::Color)), bindings, choices);
    prop_label(ui, at, at.half(), top + 5.0, "Elevation", Some(("elevation", VarType::Double)), bindings, choices);
    let cr = Rect::from_min_size(pos2(at.x, top + 24.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, cr, "fill", VarType::Color, bindings) { color(ui, cr, ("card-color", at.node), p.fill_mut(), theme, ColorRef::None); }
    let er = Rect::from_min_size(pos2(at.half(), top + 24.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, er, "elevation", VarType::Double, bindings) {
        if let Some(v) = number(ui, er, at.id("card-elevation"), Some(p.elevation())) { *p.elevation_mut() = v.unwrap_or(0.0).max(0.0); }
    }
    radius(ui, at, top + 71.0, p, bindings, choices, false);
}

pub fn spacer(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (mut child, mut at, top) = body(ui, 67.0);
    at.node = ctx.id;
    let ui = &mut child;
    let p = &mut *ctx.props;
    prop_label(ui, at, at.x, top + 6.0, "Flex", Some(("flex", VarType::Integer)), ctx.bindings, ctx.choices);
    let r = Rect::from_min_size(pos2(at.x, top + 25.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, r, "flex", VarType::Integer, ctx.bindings) {
        if let Some(Some(v)) = integer(ui, r, at.id("spacer-flex"), p.flex.max(1) as i64) { p.flex = v.clamp(1, 99) as _; }
    }
}

const LINE_STYLES: [(&str, &str); 4] = [("Solid", "Solid"), ("Dotted", "Dotted"), ("Dashed", "Dashed"), ("Dash Dotted", "Dashdotted")];

pub fn divider(ui: &mut Ui, ctx: &mut PanelCtx) {
    let vertical = ctx.kind == crate::core::model::Kind::VerticalDivider;
    let (mut child, mut at, top) = body(ui, 256.0);
    at.node = ctx.id;
    let ui = &mut child;
    let (theme, choices) = (ctx.theme, ctx.choices);
    let bindings = &mut *ctx.bindings;
    let p = &mut *ctx.props;
    let (x, right) = (at.x, at.half());
    label_at(ui, x, top + 6.0, &ff("Line Style"), fullapp_theme::color(ui, Role::FormTextMuted));
    let stored = p.spec.get("line_style").cloned().unwrap_or_else(|| "Solid".into());
    let current = LINE_STYLES.iter().position(|(s, _)| *s == stored).unwrap_or(0);
    let shown: Vec<&str> = LINE_STYLES.iter().map(|(_, l)| *l).collect();
    if let Some(i) = pick(ui, at.id("line-style"), Rect::from_min_size(pos2(x, top + 25.0), vec2(at.w, FIELD)), &shown, current) {
        if i == 0 { p.spec.remove("line_style"); } else { p.spec.insert("line_style".into(), LINE_STYLES[i].0.into()); }
    }
    prop_label(ui, at, x, top + 68.0, "Color", Some(("color", VarType::Color)), bindings, choices);
    prop_label(ui, at, right, top + 68.0, "Thickness", Some(("border_width", VarType::Double)), bindings, choices);
    let cr = Rect::from_min_size(pos2(x, top + 88.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, cr, "color", VarType::Color, bindings) { color(ui, cr, ("divider-color", at.node), p.color_mut(), theme, ColorRef::None); }
    let tr = Rect::from_min_size(pos2(right, top + 88.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, tr, "border_width", VarType::Double, bindings) {
        let unset_height = p.height == p.border_width() && !vertical;
        if let Some(v) = number(ui, tr, at.id("divider-thickness"), Some(p.border_width())) {
            *p.border_width_mut() = v.unwrap_or(0.0).max(0.0);
            if unset_height { p.height = p.border_width(); }
        }
    }
    let (height_x, width_x) = if vertical { (right, x) } else { (x, right) };
    prop_label(ui, at, height_x, top + 131.0, "Height", Some(("height", VarType::Double)), bindings, choices);
    prop_label(ui, at, width_x, top + 131.0, if vertical { "Width" } else { "Width (Optional)" }, Some(("line_width", VarType::Double)), bindings, choices);
    let hr = Rect::from_min_size(pos2(height_x, top + 151.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, hr, "height", VarType::Double, bindings) {
        let shown = if vertical { Some(p.height) } else { (p.height != p.border_width()).then_some(p.height) };
        if let Some(v) = number(ui, hr, at.id("divider-height"), shown) {
            p.height = match v { Some(v) => v.max(0.0), None if vertical => 0.0, None => p.border_width() };
        }
    }
    let wr = Rect::from_min_size(pos2(width_x, top + 151.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, wr, "line_width", VarType::Double, bindings) {
        let f = p.form_mut();
        if let Some(v) = number(ui, wr, at.id("divider-width"), f.line_width) { f.line_width = v.filter(|v| *v >= 0.0); }
    }
    prop_label(ui, at, x, top + 194.0, "Indent", Some(("indent", VarType::Double)), bindings, choices);
    prop_label(ui, at, right, top + 194.0, "End-Indent", Some(("end_indent", VarType::Double)), bindings, choices);
    for (lx, key) in [(x, "indent"), (right, "end_indent")] {
        let r = Rect::from_min_size(pos2(lx, top + 214.0), vec2(COLUMN, FIELD));
        if bound_chip(ui, r, key, VarType::Double, bindings) { continue; }
        let f = p.form_mut();
        let slot = if key == "indent" { &mut f.indent } else { &mut f.end_indent };
        if let Some(v) = number(ui, r, at.id(("divider", key)), *slot) { *slot = v.filter(|v| *v >= 0.0); }
    }
}

pub const FIELD_PHYSICS: [(&str, &str); 5] = [("Default", "Default"), ("BouncingScrollPhysics", "Bouncing"), ("ClampingScrollPhysics", "Clamping"),
    ("NeverScrollableScrollPhysics", "Never scrollable"), ("AlwaysScrollableScrollPhysics", "Always scrollable")];

type Fields<'a> = crate::widget::field::FieldsMut<'a>;

fn field_switch(ui: &mut Ui, at: At, ink: f32, fields: &mut Fields<'_>, key: &str, name: &str, default: bool, tip_text: &str, variable: bool, choices: &[Choice]) -> bool {
    let mut on = fields.get(key).map(|i| i.value == "true").unwrap_or(default);
    let mut held: Bindings = fields.get(key).and_then(|i| i.variable).map(|b| [(key.to_string(), *b)].into_iter().collect()).unwrap_or_default();
    let key_static: &'static str = match key { "shrinkWrap" => "shrinkWrap", "primary" => "primary", "reverse" => "reverse", _ => "scrollDirection" };
    if variable {
        label_line(ui, ink, at.x, &ff(name), Some((key_static, VarType::Boolean)), tip_text, at.node, &mut held, choices);
    } else {
        label_line(ui, ink, at.x, &ff(name), None, tip_text, at.node, &mut held, choices);
    }
    let clicked = switch_at(ui, at.id(("field", key)), at.right(), ink + 4.5, &mut on);
    let variable_now = held.remove(key).map(Box::new);
    if clicked || fields.get(key).and_then(|i| i.variable.clone()) != variable_now {
        let mut input = crate::core::bindings::Input::literal(VarType::Boolean, if on { "true" } else { "false" });
        input.variable = variable_now;
        fields.insert(key, input);
    }
    clicked
}

fn field_physics(ui: &mut Ui, at: At, ink: f32, fields: &mut Fields<'_>) {
    label_at(ui, at.x, ink, &ff("Scroll Physics"), fullapp_theme::color(ui, Role::FormTextMuted));
    let current = fields.get("physics").map(|i| i.value.clone()).unwrap_or_else(|| "Default".into());
    let at_i = FIELD_PHYSICS.iter().position(|(v, _)| *v == current).unwrap_or(0);
    let names: Vec<&str> = FIELD_PHYSICS.iter().map(|(_, l)| *l).collect();
    if let Some(i) = pick(ui, at.id("physics"), Rect::from_min_size(pos2(at.x, ink + 19.0), vec2(at.w, FIELD)), &names, at_i) {
        fields.insert("physics", crate::core::bindings::Input::literal(VarType::String, FIELD_PHYSICS[i].0));
    }
}

fn ends(ui: &mut Ui, at: At, ink: f32, p: &mut WidgetProps, bindings: &mut Bindings, choices: &[Choice]) {
    label_line(ui, ink, at.x, &ff("Start Spacing"), Some(("start_spacing", VarType::Double)), crate::editor::property::column_props::START_TIP, at.node, bindings, choices);
    label_line(ui, ink, at.half(), &ff("End Spacing"), Some(("end_spacing", VarType::Double)), crate::editor::property::column_props::END_TIP, at.node, bindings, choices);
    for (key, lx) in [("start_spacing", at.x), ("end_spacing", at.half())] {
        let r = Rect::from_min_size(pos2(lx, ink + 19.0), vec2(COLUMN, FIELD));
        if bound_chip(ui, r, key, VarType::Double, bindings) { continue; }
        let lv = p.list_view_mut();
        let slot = if key == "start_spacing" { &mut lv.start_spacing } else { &mut lv.end_spacing };
        if let Some(v) = number(ui, r, at.id(key), *slot) { *slot = v.filter(|v| *v >= 0.0); }
    }
}

fn list_view_height(p: &WidgetProps) -> f32 {
    let lv = p.list_view();
    let component = lv.separator == crate::core::model::SeparatorType::Component && !lv.reorderable;
    let spacing_rows = if component { 63.0 } else if lv.apply_to_start_end { 70.0 + 48.0 } else { 70.0 + 33.0 };
    let ends = if component || !lv.apply_to_start_end { 70.0 } else { 0.0 };
    let reorder = if lv.reorderable { 33.0 + 52.0 - 31.0 + 9.0 } else { 0.0 };
    132.0 + spacing_rows + ends + 120.0 + 33.0 + 70.0 + 31.0 + reorder
}

pub fn list_view(ui: &mut Ui, ctx: &mut PanelCtx) {
    let h = list_view_height(ctx.props);
    let (mut child, mut at, top) = body(ui, h);
    at.node = ctx.id;
    let ui = &mut child;
    let (choices, components) = (ctx.choices, ctx.components);
    let parent: String = ui.data(|d| d.get_temp(Id::new("right_panel_parent"))).unwrap_or_default();
    let in_column = matches!(parent.as_str(), "Column");
    let kind = ctx.kind;
    let bindings = &mut *ctx.bindings;
    let p = &mut *ctx.props;
    macro_rules! fields { () => { crate::widget::field::FieldsMut { kind, spec: &mut p.spec, bindings: &mut *bindings } }; }
    let x = at.x;
    label_at(ui, x, top + 6.0, &ff("Axis"), fullapp_theme::color(ui, Role::FormTextMuted));
    let horizontal = fields!().get("scrollDirection").is_some_and(|i| i.value == "horizontal");
    if let Some(i) = pick(ui, at.id("axis"), Rect::from_min_size(pos2(x, top + 25.0), vec2(at.w, FIELD)), &["Vertical", "Horizontal"], usize::from(horizontal)) {
        if i == 1 && in_column { ctx.undone = true; }
        else { fields!().insert("scrollDirection", crate::core::bindings::Input::literal(VarType::String, if i == 1 { "horizontal" } else { "vertical" })); }
    }
    let r = label_at(ui, x, top + 69.0, &ff("List Separator Type"), fullapp_theme::color(ui, Role::FormTextMuted));
    let lv_reorder = p.list_view().reorderable;
    let tip_text = if lv_reorder { t!("build-property-not-supported-for-reorderable-lists") } else { t!("build-property-whether-to-separate-items-with-fixed-spacing-or-with-a-custo") };
    let hover = ui.interact(r, at.id("separator-label"), Sense::hover());
    tip(ui, hover.id, r, r, &tip_text, 279.0, false);
    let separators = ["Spacing", "Component"];
    let current = usize::from(p.list_view().separator == crate::core::model::SeparatorType::Component);
    if let Some(i) = pick(ui, at.id("separator"), Rect::from_min_size(pos2(x, top + 88.0), vec2(at.w, FIELD)), &separators, current) {
        if !lv_reorder { p.list_view_mut().separator = if i == 1 { crate::core::model::SeparatorType::Component } else { crate::core::model::SeparatorType::Spacing }; }
    }
    let component = p.list_view().separator == crate::core::model::SeparatorType::Component && !lv_reorder;
    let mut y = top + 132.0;
    if component {
        label_at(ui, x, y, &ff("Select Component"), fullapp_theme::color(ui, Role::FormTextMuted));
        let names: Vec<String> = components.iter().map(|(_, n)| n.clone()).collect();
        let current = components.iter().position(|(id, _)| *id == p.list_view().separator_component);
        let shown = current.map(|i| names[i].clone()).unwrap_or_else(|| ff("Select Component"));
        let sr = Rect::from_min_size(pos2(x, y + 19.0), vec2(at.w, FIELD));
        let sid = at.id("separator-component");
        let dark = fullapp_theme::color(ui, Role::FieldFillDeep);
        crate::editor::property::text_panel::select(ui, sr, sid, dark, &format!("     {shown}"));
        ui.painter().text(pos2(sr.left() + 17.0, sr.center().y), Align2::CENTER_CENTER, '\u{e915}'.to_string(), FontId::new(14.0, egui::FontFamily::Name("flutterflow-icons".into())), fullapp_theme::color(ui, Role::FormText));
        if let Some(i) = crate::editor::property::text_panel::list(ui, sid, sr, at.w, &names, current, 8) { p.list_view_mut().separator_component = components[i].0; }
        y += 63.0;
    } else {
        label_line(ui, y, x, &ff("Items Spacing"), Some(("spacing", VarType::Double)), crate::editor::property::column_props::ITEMS_SPACING_TIP, at.node, bindings, choices);
        let r = Rect::from_min_size(pos2(x, y + 19.0), vec2(COLUMN, FIELD));
        if !bound_chip(ui, r, "spacing", VarType::Double, bindings) { optional(ui, r, at.id("spacing"), p.spacing_mut()); }
        y += 70.0;
        let mut apply = p.list_view().apply_to_start_end;
        label_line(ui, y, x, &ff("Apply to Start & End"), None, &t!("build-property-applies-the-same-spacing-to-the-start-and-end-of-the-listvie"), at.node, bindings, choices);
        if switch_at(ui, at.id("apply"), at.right(), y + 4.5, &mut apply) { p.list_view_mut().apply_to_start_end = apply; }
        y += if apply { 48.0 } else { 33.0 };
    }
    if component || !p.list_view().apply_to_start_end {
        ends(ui, at, y, p, bindings, choices);
        y += 70.0;
    }
    if field_switch(ui, at, y, &mut fields!(), "shrinkWrap", "Shrink Wrap", true, "", false, choices) && in_column && fields!().get("shrinkWrap").is_some_and(|i| i.value == "false") {
        fields!().insert("shrinkWrap", crate::core::bindings::Input::literal(VarType::Boolean, "true"));
        ctx.undone = true;
    }
    field_switch(ui, at, y + 40.0, &mut fields!(), "primary", "Primary", true, crate::editor::property::column_props::PRIMARY_TIP, false, choices);
    field_switch(ui, at, y + 80.0, &mut fields!(), "reverse", "Reverse", false, "", false, choices);
    let mut start_at_end = p.list_view().start_at_end;
    label_line(ui, y + 120.0, x, &ff("Start at End"), None, "", at.node, bindings, choices);
    if ctx.index_host.is_none() && switch_at(ui, at.id("start-at-end"), at.right(), y + 124.5, &mut start_at_end) { p.list_view_mut().start_at_end = start_at_end; }
    y += 153.0;
    field_physics(ui, at, y, &mut fields!());
    y += 70.0;
    let mut reorderable = p.list_view().reorderable;
    let reorder_tip = if ctx.paginated { t!("build-property-cannot-enable-reordering-when-infinite-scrolling-is-enabled") } else { t!("build-property-whether-to-allow-reordering-of-items-in-the-list") };
    label_line(ui, y, x, &ff("Reorderable"), None, &reorder_tip, at.node, bindings, choices);
    if (!ctx.paginated || reorderable) && switch_at(ui, at.id("reorderable"), at.right(), y + 4.5, &mut reorderable) { p.list_view_mut().reorderable = reorderable; }
    if p.list_view().reorderable {
        label_at(ui, x, y + 33.0, &ff("Drag Handle"), fullapp_theme::color(ui, Role::FormTextMuted));
        let handles: Vec<&str> = crate::core::model::DragHandle::ALL.iter().map(|h| h.label()).collect();
        let current = crate::core::model::DragHandle::ALL.iter().position(|h| *h == p.list_view().drag_handle).unwrap_or(0);
        if let Some(i) = pick(ui, at.id("drag-handle"), Rect::from_min_size(pos2(x, y + 52.0), vec2(at.w, FIELD)), &handles, current) {
            p.list_view_mut().drag_handle = crate::core::model::DragHandle::ALL[i];
        }
    }
}

pub fn grid_view(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (mut child, mut at, top) = body(ui, 375.0);
    at.node = ctx.id;
    let ui = &mut child;
    let choices = ctx.choices;
    let kind = ctx.kind;
    let bindings = &mut *ctx.bindings;
    let p = &mut *ctx.props;
    macro_rules! fields { () => { crate::widget::field::FieldsMut { kind, spec: &mut p.spec, bindings: &mut *bindings } }; }
    let (x, right) = (at.x, at.half());
    label_line(ui, top + 12.0, x, &ff("Is Horizontal"), Some(("scroll_horizontal", VarType::Boolean)), "", at.node, bindings, choices);
    let mut horizontal = fields!().get("scrollDirection").is_some_and(|i| i.value == "horizontal");
    if switch_at(ui, at.id("horizontal"), at.right(), top + 16.5, &mut horizontal) {
        fields!().insert("scrollDirection", crate::core::bindings::Input::literal(VarType::String, if horizontal { "horizontal" } else { "vertical" }));
    }
    prop_label(ui, at, x, top + 45.0, "Cross Axis Count", Some(("columns", VarType::Integer)), bindings, choices);
    prop_label(ui, at, right, top + 45.0, "Cross Axis Spacing", Some(("spacing", VarType::Double)), bindings, choices);
    let cr = Rect::from_min_size(pos2(x, top + 64.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, cr, "columns", VarType::Integer, bindings) {
        if let Some(Some(v)) = integer(ui, cr, at.id("count"), p.columns() as i64) { *p.columns_mut() = v.max(1) as _; }
    }
    let sr = Rect::from_min_size(pos2(right, top + 64.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, sr, "spacing", VarType::Double, bindings) {
        if let Some(v) = number(ui, sr, at.id("cross-spacing"), Some(p.spacing())) { *p.spacing_mut() = v.unwrap_or(0.0).max(0.0); }
    }
    prop_label(ui, at, x, top + 108.0, "Main Axis Spacing", Some(("main_spacing", VarType::Double)), bindings, choices);
    prop_label(ui, at, right, top + 108.0, "Child Aspect Ratio", Some(("aspect", VarType::Double)), bindings, choices);
    let mr = Rect::from_min_size(pos2(x, top + 127.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, mr, "main_spacing", VarType::Double, bindings) {
        let shown = p.form().main_spacing.unwrap_or(p.spacing());
        if let Some(v) = number(ui, mr, at.id("main-spacing"), Some(shown)) { p.form_mut().main_spacing = v; }
    }
    let ar = Rect::from_min_size(pos2(right, top + 127.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, ar, "aspect", VarType::Double, bindings) {
        if let Some(Some(v)) = number(ui, ar, at.id("aspect"), Some(p.aspect())) { if v > 0.0 { *p.aspect_mut() = v; } }
    }
    ends(ui, at, top + 171.0, p, bindings, choices);
    field_switch(ui, at, top + 241.0, &mut fields!(), "shrinkWrap", "Shrink Wrap", true, "", true, choices);
    field_switch(ui, at, top + 281.0, &mut fields!(), "primary", "Primary", false, crate::editor::property::column_props::PRIMARY_TIP, true, choices);
    field_physics(ui, at, top + 314.0, &mut fields!());
}

pub fn templates_icon(p: &egui::Painter, c: egui::Pos2, color: Color32) {
    let stroke = Stroke::new(1.3, color);
    let (l, r, t, b) = (c.x - 7.5, c.x + 7.5, c.y - 7.0, c.y + 7.0);
    p.add(egui::Shape::line(vec![pos2(c.x - 0.5, t), pos2(l + 2.0, t), pos2(l, t + 2.0), pos2(l, b - 2.0), pos2(l + 2.0, b), pos2(r - 2.0, b), pos2(r, b - 2.0), pos2(r, c.y)], stroke));
    p.circle_filled(pos2(c.x + 4.0, c.y - 4.3), 3.0, color);
    for dy in [-2.7, 2.75] { p.circle_stroke(pos2(c.x - 3.1, c.y + dy), 1.5, Stroke::new(1.1, color)); }
}

fn two_lines(ui: &Ui, x: f32, ink: f32, text: &str) {
    for (i, line) in text.lines().enumerate() { label_at(ui, x, ink + 19.0 * i as f32, line, fullapp_theme::color(ui, Role::FormTextMuted)); }
}

fn labelled_padding(ui: &mut Ui, at: At, salt: &str, top: f32, text: &str, p: &mut [f32; 4], uniform_first: bool) -> f32 {
    let id = at.id(("padding", salt));
    if uniform_first { ui.data_mut(|d| { d.get_temp_mut_or_insert_with(id.with("uniform"), || true); }); }
    two_lines(ui, at.x, top + 1.0, text);
    let bar_row = Rect::from_min_size(pos2(at.x, top + 4.0), vec2(at.w, 24.0));
    let uniform = crate::editor::property::common_props::padding_bar(ui, id, bar_row, at.x + 69.0, p, &[]);
    let under = top + 38.0;
    if uniform {
        let row = Rect::from_min_size(pos2(at.x, under), vec2(at.w, FIELD));
        crate::editor::property::common_props::padding_uniform(ui, id, row, p);
        let editing = ui.memory(|m| m.has_focus(id.with("uniform-field").with("text")));
        if p[0] == 0.0 && !editing { ui.painter().text(pos2(row.right() - 96.0 + 11.0, row.center().y), Align2::LEFT_CENTER, "0.0", regular(13.0), fullapp_theme::color(ui, Role::FormText)); }
        38.0 + FIELD
    } else {
        crate::editor::property::common_props::padding_frame(ui, id, Rect::from_min_size(pos2(at.x, under), vec2(at.w, 130.0)), p);
        38.0 + 130.0
    }
}

pub fn active_tab(ui: &mut Ui, labels: &[String], active: usize) -> Option<usize> {
    let w = ui.available_width();
    let x = ui.max_rect().left();
    let top = ui.cursor().top();
    let spacing = ui.spacing().item_spacing.y;
    let (area, _) = ui.allocate_exact_size(vec2(w, 89.0 - spacing), Sense::hover());
    let area = Rect::from_min_size(area.min, vec2(w, 89.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area));
    let ui = &mut child;
    let t = title(ui, x, top + 20.0, "Active Tab");
    let hover = ui.interact(t, Id::new("active-tab-title"), Sense::hover());
    tip(ui, hover.id, t, t, &t!("build-property-choose-which-tab-is-currently-active-in-the-editor"), 279.0, false);
    let mut options: Vec<&str> = labels.iter().map(String::as_str).collect();
    let add_tab = t!("build-property-add-tab");
    options.push(&add_tab);
    let picked = search_dropdown(ui, Id::new("active-tab-list"), Rect::from_min_size(pos2(x, top + 46.0), vec2(w, FIELD)), &options, active.min(labels.len().saturating_sub(1)));
    ui.painter().hline((x - 12.0)..=(x + w + 12.0), top + 88.5, Stroke::new(1.0, fullapp_theme::color(ui, Role::BuildPropertySectionRule)));
    picked
}

#[allow(clippy::too_many_arguments)]
fn label_style_rows(ui: &mut Ui, at: At, b: f32, id: u64, p: &mut WidgetProps, theme: &Theme, keys: [&'static str; 3], bindings: &mut Bindings, choices: &[Choice]) -> f32 {
    let (x, right) = (at.x, at.half());
    label_at(ui, x, b + 30.0, &ff("Theme Text Style"), fullapp_theme::color(ui, Role::FormTextMuted));
    crate::editor::property::text_panel::theme_style(ui, Rect::from_min_size(pos2(x, b + 49.0), vec2(at.w, FIELD)), id, p, theme);
    label_at(ui, x, b + 93.0, &ff("Font Family"), fullapp_theme::color(ui, Role::FormTextMuted));
    crate::editor::property::text_panel::font_family(ui, Rect::from_min_size(pos2(x, b + 112.0), vec2(at.w, FIELD)), id, p, theme);
    label_at(ui, x, b + 156.0, &ff("Font Weight"), fullapp_theme::color(ui, Role::FormTextMuted));
    crate::editor::property::text_panel::font_weight(ui, Rect::from_min_size(pos2(x, b + 175.0), vec2(at.w, FIELD)), id, p, theme);
    label_line(ui, b + 218.0, x, &ff("Font Size"), Some((keys[0], VarType::Double)), "", at.node, bindings, choices);
    let fs = Rect::from_min_size(pos2(x, b + 238.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, fs, keys[0], VarType::Double, bindings) {
        let style_size = theme.styles.iter().find(|s| s.name == *p.style()).map(|s| s.size).unwrap_or(14.0);
        let shown = if p.font_size() > 0.0 { p.font_size() } else { style_size };
        if let Some(v) = number(ui, fs, Id::new(("tab-font-size", id)), Some(shown)) { *p.font_size_mut() = v.filter(|v| *v > 0.0 && *v != style_size).unwrap_or(0.0); }
    }
    label_line(ui, b + 285.0, x, &ff("Line Height"), Some((keys[1], VarType::Double)), "", at.node, bindings, choices);
    label_line(ui, b + 285.0, right, &ff("Letter Spacing"), Some((keys[2], VarType::Double)), "", at.node, bindings, choices);
    let lr = Rect::from_min_size(pos2(x, b + 305.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, lr, keys[1], VarType::Double, bindings) {
        let v = p.button().line_height;
        if let Some(v) = number(ui, lr, Id::new(("tab-line-height", id)), (v > 0.0).then_some(v)) { p.button_mut().line_height = v.unwrap_or(0.0).max(0.0); }
    }
    let sr = Rect::from_min_size(pos2(right, b + 305.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, sr, keys[2], VarType::Double, bindings) {
        let v = p.button().letter_spacing;
        if let Some(v) = number(ui, sr, Id::new(("tab-letter-spacing", id)), (v != 0.0).then_some(v)) { p.button_mut().letter_spacing = v.unwrap_or(0.0); }
    }
    label_at(ui, x, b + 349.0, &ff("Text Align"), fullapp_theme::color(ui, Role::FormTextMuted));
    crate::editor::property::text_panel::text_align(ui, Rect::from_min_size(pos2(x, b + 368.0), vec2(COLUMN, FIELD)), id, p);
    ui.painter().text(pos2(x, b + 418.0 - 2.0), Align2::LEFT_TOP, ff("Shadows"), fullapp_ui::control::semibold(13.0), fullapp_theme::color(ui, Role::FormText));
    let shadows = p.button().text_shadows.len() as f32;
    let card_h = crate::editor::property::text_panel::shadow_card_height() + 9.0;
    let mut remove = None;
    for i in 0..p.button().text_shadows.len() {
        let card = Rect::from_min_size(pos2(x, b + 444.0 + i as f32 * card_h), vec2(at.w, crate::editor::property::text_panel::shadow_card_height()));
        if crate::editor::property::text_panel::shadow_card(ui, card, id, i, p, theme) { remove = Some(i); }
    }
    if let Some(i) = remove {
        p.button_mut().text_shadows.remove(i);
        let colors = &mut p.button_mut().text_shadow_colors;
        if i < colors.len() { colors.remove(i); }
    }
    let extra = shadows * card_h;
    let add = Rect::from_min_size(pos2(x, b + 444.0 + extra), vec2(COLUMN, FIELD));
    if crate::editor::property::text_panel::outlined(ui, add, Id::new(("tab-add-shadow", id)), &t!("build-property-add-shadow")).clicked() {
        let bt = p.button_mut();
        let n = bt.text_shadows.len();
        bt.text_shadow_colors.resize(n, ColorRef::None);
        bt.text_shadows.push([2.0, 2.0, 2.0]);
        bt.text_shadow_colors.push(ColorRef::theme("Secondary Text"));
    }
    label_at(ui, x, b + 488.0 + extra, &ff("Text Overflow Replacement"), fullapp_theme::color(ui, Role::FormTextMuted));
    let or = Rect::from_min_size(pos2(x, b + 507.0 + extra), vec2(at.w, FIELD));
    let rows = ["Unspecified", "Clip", "Ellipsis (...)", "Fade", "Visible"];
    let current = p.text_overflow().map(|m| 1 + crate::core::model::TextOverflowMode::ALL.iter().position(|x| *x == m).unwrap_or(0)).unwrap_or(0);
    if let Some(i) = pick(ui, Id::new(("tab-overflow", id)), or, &rows, current) {
        *p.text_overflow_mut() = if i == 0 { None } else { Some(crate::core::model::TextOverflowMode::ALL[i - 1]) };
    }
    539.0 + extra
}

fn sub_head(ui: &mut Ui, at: At, ink: f32, text: &str) -> bool {
    let id = at.id(("sub-head", text));
    let open = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(true);
    let row = Rect::from_min_max(pos2(at.x, ink - 6.0), pos2(at.right(), ink + 18.0));
    let resp = ui.interact(row, id.with("row"), Sense::click());
    title(ui, at.x, ink, text);
    let chevron = if open { icon::CHEVRON_DOWN } else { icon::CHEVRON_RIGHT };
    ui.painter().text(pos2(at.right() - 8.0, ink + 6.0), Align2::CENTER_CENTER, chevron.to_string(), lucide(14.0), if resp.hovered() { fullapp_theme::color(ui, Role::FormText) } else { fullapp_theme::color(ui, Role::FormTextMuted) });
    if resp.clicked() { ui.data_mut(|d| d.insert_temp(id, !open)); }
    open
}

fn unselected_props(p: &WidgetProps) -> WidgetProps {
    let t = p.tab_bar();
    let mut u = WidgetProps::default();
    *u.style_mut() = t.unselected_style.clone();
    u.button_mut().font_family = t.unselected_family.clone();
    u.button_mut().font_weight = if t.unselected_weight == 0 { 400 } else { t.unselected_weight };
    *u.font_size_mut() = t.unselected_size;
    u.button_mut().line_height = t.unselected_line_height;
    u.button_mut().letter_spacing = t.unselected_letter_spacing;
    *u.text_align_mut() = t.unselected_align;
    u.button_mut().text_shadows = t.unselected_shadows.clone();
    *u.text_overflow_mut() = t.unselected_overflow;
    u
}

fn set_unselected(p: &mut WidgetProps, u: &WidgetProps) {
    let t = p.tab_bar_mut();
    t.unselected_style = u.style().clone();
    t.unselected_family = u.button().font_family.clone();
    t.unselected_weight = if u.button().font_weight == 400 { 0 } else { u.button().font_weight };
    t.unselected_size = u.font_size();
    t.unselected_line_height = u.button().line_height;
    t.unselected_letter_spacing = u.button().letter_spacing;
    t.unselected_align = u.text_align();
    t.unselected_shadows = u.button().text_shadows.clone();
    t.unselected_overflow = u.text_overflow();
}

pub fn tab_label_properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    let p = &*ctx.props;
    let (open, unselected_open) = {
        let at = At { x: 0.0, w: 0.0, node: ctx.id };
        (ui.data(|d| d.get_temp::<bool>(at.id(("sub-head", "Label Style")))).unwrap_or(true),
         ui.data(|d| d.get_temp::<bool>(at.id(("sub-head", "Unselected Label Style")))).unwrap_or(true))
    };
    let card_h = crate::editor::property::text_panel::shadow_card_height() + 9.0;
    let block = |n: usize| 539.0 + n as f32 * card_h;
    let custom = p.tab_bar().custom_unselected_style;
    let switch_ink = 255.0 + if open { block(p.button().text_shadows.len()) } else { 24.0 } + 19.0;
    let h = if custom { switch_ink + 39.0 + if unselected_open { block(p.tab_bar().unselected_shadows.len()) } else { 24.0 } + 10.0 } else { switch_ink + 31.0 };
    let (mut child, mut at, top) = body(ui, h);
    at.node = ctx.id;
    let ui = &mut child;
    let (theme, choices, id) = (ctx.theme, ctx.choices, ctx.id);
    let bindings = &mut *ctx.bindings;
    let p = &mut *ctx.props;
    let (x, right) = (at.x, at.half());
    let mut pad = p.tab_bar().label_padding.unwrap_or([0.0; 4]);
    let before = pad;
    labelled_padding(ui, at, "label-padding", top + 6.0, &t!("build-property-label-padding-two-lines"), &mut pad, false);
    if pad != before { p.tab_bar_mut().label_padding = Some(pad); }
    prop_label(ui, at, x, top + 185.0, "Selected Color", Some(("color", VarType::Color)), bindings, choices);
    prop_label(ui, at, right, top + 185.0, "Unselected Color", Some(("unselected_color", VarType::Color)), bindings, choices);
    let sr = Rect::from_min_size(pos2(x, top + 205.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, sr, "color", VarType::Color, bindings) {
        let mut c = p.color().clone();
        color(ui, sr, ("tab-selected", id), &mut c, theme, ColorRef::None);
        if c != *p.color() { *p.color_mut() = c; }
    }
    let ur = Rect::from_min_size(pos2(right, top + 205.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, ur, "unselected_color", VarType::Color, bindings) {
        let mut c = p.tab_bar().unselected_label_color.clone();
        color(ui, ur, ("tab-unselected", id), &mut c, theme, ColorRef::None);
        if c != p.tab_bar().unselected_label_color { p.tab_bar_mut().unselected_label_color = c; }
    }
    let mut y = top + 255.0;
    if sub_head(ui, at, y, "Label Style") {
        y += label_style_rows(ui, at, y, id, p, theme, ["font_size", "line_height", "letter_spacing"], bindings, choices);
    } else {
        y += 24.0;
    }
    y += 19.0;
    let mut custom = p.tab_bar().custom_unselected_style;
    label_at(ui, x, y, &ff("Custom Unselected Label Style"), fullapp_theme::color(ui, Role::FormTextMuted));
    if switch_at(ui, at.id("custom-unselected"), at.right(), y + 4.5, &mut custom) { p.tab_bar_mut().custom_unselected_style = custom; }
    if !custom { return; }
    y += 39.0;
    if sub_head(ui, at, y, "Unselected Label Style") {
        let mut u = unselected_props(p);
        let before = u.clone();
        label_style_rows(ui, at, y, id ^ 0x5EED_0001, &mut u, theme, ["unselected_size", "unselected_line_height", "unselected_letter_spacing"], bindings, choices);
        if u != before { set_unselected(p, &u); }
    }
}

pub fn tab_properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    use crate::core::model::TabBarStyle;
    let style = ctx.props.tab_bar().style;
    let h = match style { TabBarStyle::Indicator => 130.0, TabBarStyle::Button => 498.0, TabBarStyle::ToggleButton => 318.0 };
    let (mut child, mut at, top) = body(ui, h);
    at.node = ctx.id;
    let ui = &mut child;
    let (theme, choices, id) = (ctx.theme, ctx.choices, ctx.id);
    let bindings = &mut *ctx.bindings;
    let (x, right) = (at.x, at.half());
    let r = label_at(ui, x, top + 6.0, &ff("Tab Bar Style"), fullapp_theme::color(ui, Role::FormTextMuted));
    let hover = ui.interact(r, at.id("style-label"), Sense::hover());
    tip(ui, hover.id, r, r, &t!("build-property-appearance-properties-for-the-tabs-that-tells-the-user-which"), 279.0, false);
    let names: Vec<&str> = TabBarStyle::ALL.iter().map(|s| s.label()).collect();
    let current = TabBarStyle::ALL.iter().position(|s| *s == style).unwrap_or(0);
    if let Some(i) = pick(ui, at.id("tab-style"), Rect::from_min_size(pos2(x, top + 25.0), vec2(at.w, FIELD)), &names, current) {
        ctx.props.tab_bar_mut().style = TabBarStyle::ALL[i];
    }
    let t = ctx.props.tab_bar_mut();
    if style == TabBarStyle::Indicator {
        prop_label(ui, at, x, top + 68.0, "Color", Some(("indicator_color", VarType::Color)), bindings, choices);
        prop_label(ui, at, right, top + 68.0, "Weight", Some(("indicator_weight", VarType::Double)), bindings, choices);
        let cr = Rect::from_min_size(pos2(x, top + 88.0), vec2(COLUMN, FIELD));
        if !bound_chip(ui, cr, "indicator_color", VarType::Color, bindings) { color(ui, cr, ("tab-indicator", id), &mut t.indicator_color, theme, ColorRef::None); }
        let wr = Rect::from_min_size(pos2(right, top + 88.0), vec2(COLUMN, FIELD));
        if !bound_chip(ui, wr, "indicator_weight", VarType::Double, bindings) { optional(ui, wr, at.id("indicator-weight"), &mut t.indicator_weight); }
        return;
    }
    let toggle = style == TabBarStyle::ToggleButton;
    let rows: [(f32, [(&str, &'static str); 2]); 2] = [
        (top + 70.0, [("Fill Color", "tab_fill_color"), ("Idle Fill Color", "tab_idle_fill_color")]),
        (top + 133.0, [("Border Color", "tab_border_color"), (if toggle { "Div Border Color" } else { "Idle Border Color" }, "tab_idle_border_color")]),
    ];
    for (row, cells) in rows {
        for (col, (name, key)) in cells.into_iter().enumerate() {
            let lx = if col == 0 { x } else { right };
            prop_label(ui, at, lx, row, name, Some((key, VarType::Color)), bindings, choices);
            let r = Rect::from_min_size(pos2(lx, row + 19.0), vec2(COLUMN, FIELD));
            if bound_chip(ui, r, key, VarType::Color, bindings) { continue; }
            let slot = match key { "tab_fill_color" => &mut t.fill_color, "tab_idle_fill_color" => &mut t.idle_fill_color, "tab_border_color" => &mut t.border_color, _ => &mut t.idle_border_color };
            color(ui, r, ("tab-button-color", id, key), slot, theme, ColorRef::None);
        }
    }
    prop_label(ui, at, x, top + 196.0, "Border Width", Some(("tab_border_width", VarType::Double)), bindings, choices);
    prop_label(ui, at, right, top + 196.0, "Border Radius", Some(("tab_border_radius", VarType::Double)), bindings, choices);
    for (lx, key) in [(x, "tab_border_width"), (right, "tab_border_radius")] {
        let r = Rect::from_min_size(pos2(lx, top + 215.0), vec2(COLUMN, FIELD));
        if bound_chip(ui, r, key, VarType::Double, bindings) { continue; }
        let slot = if key == "tab_border_width" { &mut t.border_width } else { &mut t.border_radius };
        if let Some(v) = number(ui, r, at.id(key), Some(*slot)) { *slot = v.unwrap_or(0.0).max(0.0); }
    }
    prop_label(ui, at, x, top + 259.0, "Elevation", Some(("tab_elevation", VarType::Double)), bindings, choices);
    let er = Rect::from_min_size(pos2(x, top + 278.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, er, "tab_elevation", VarType::Double, bindings) { optional(ui, er, at.id("tab-elevation"), &mut t.elevation); }
    if !toggle {
        let mut margin = t.button_margin;
        labelled_padding(ui, at, "button-margin", top + 320.0, &t!("build-property-button-margin-two-lines"), &mut margin, false);
        if margin != t.button_margin { t.button_margin = margin; }
    }
}

pub fn tab_general_properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    let scrollable = ctx.props.tab_bar().scrollable;
    let h = if scrollable { 394.0 } else { 331.0 };
    let (mut child, mut at, top) = body(ui, h);
    at.node = ctx.id;
    let ui = &mut child;
    let choices = ctx.choices;
    let bindings = &mut *ctx.bindings;
    let x = at.x;
    let t = ctx.props.tab_bar_mut();
    prop_label(ui, at, x, top + 5.0, "Initial Tab Index", Some(("initial_tab_index", VarType::Integer)), bindings, choices);
    let ir = Rect::from_min_size(pos2(x, top + 24.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, ir, "initial_tab_index", VarType::Integer, bindings) {
        let shown = (t.initial_index > 0).then_some(t.initial_index as f32);
        if let Some(v) = number(ui, ir, at.id("initial-index"), shown) { t.initial_index = v.map(|v| v.round().max(0.0) as u32).unwrap_or(0); }
    }
    label_at(ui, x, top + 68.0, &ff("Tab Bar Position"), fullapp_theme::color(ui, Role::FormTextMuted));
    if let Some(i) = pick(ui, at.id("position"), Rect::from_min_size(pos2(x, top + 87.0), vec2(at.w, FIELD)), &["Top", "Bottom"], usize::from(t.at_bottom)) { t.at_bottom = i == 1; }
    label_at(ui, x, top + 138.0, &ff("Tab Bar Scrollable"), fullapp_theme::color(ui, Role::FormTextMuted));
    switch_at(ui, at.id("scrollable"), at.right(), top + 142.5, &mut t.scrollable);
    let mut y = top + 171.0;
    if t.scrollable {
        label_at(ui, x, y, &ff("Tab Bar Horizontal Alignment"), fullapp_theme::color(ui, Role::FormTextMuted));
        let current = usize::from(t.alignment >= 0.0);
        if let Some(i) = pick(ui, at.id("alignment"), Rect::from_min_size(pos2(x, y + 19.0), vec2(at.w, FIELD)), &["Start", "Center"], current) {
            t.alignment = if i == 0 { -1.0 } else { 0.0 };
        }
        y += 63.0;
    }
    let mut margin = t.padding;
    labelled_padding(ui, at, "tab-bar-margin", y, &t!("build-property-tab-bar-margin-two-lines"), &mut margin, true);
    if margin != t.padding { t.padding = margin; }
    let mut prevent = t.prevent_swipe;
    label_line(ui, y + 89.0, x, &ff("Prevent Swiping To Switch Tabs"), Some(("prevent_swipe", VarType::Boolean)), &t!("build-property-whether-to-prevent-switching-tabs-by-swiping-left-or-right-o"), at.node, bindings, choices);
    if switch_at(ui, at.id("prevent"), at.right(), y + 93.5, &mut prevent) { t.prevent_swipe = prevent; }
    label_line(ui, y + 129.0, x, &ff("Keep Tab State Alive"), None, &t!("build-property-keep-tab-state-alive-tip"), at.node, bindings, choices);
    switch_at(ui, at.id("keep-alive"), at.right(), y + 133.5, &mut t.keep_alive);
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};

    const PROJECT: &str = r#"{"pages":["SecondPage"],"page_title":"Page Title","folders":[{"name":"pages","pages":["HomePage"],"open":false}],"open":"SecondPage""#;

    fn play(add: &str, steps: &str) -> (Box<dyn crate::studio::window::Window>, Vec<String>) {
        let json = format!(r#"{{"capture": "x/layout-props-test", "panel": "explorer", "project": {PROJECT}, "add": {add}}}, "steps": {steps}}}"#);
        let (app, shown) = crate::gate::settings_parity::play_json(&json);
        (app, shown.into_iter().map(|(_, t)| t).collect())
    }

    fn added(app: &crate::studio::FlowApp, kind: Kind) -> Node {
        let page = app.project.pages.iter().find(|p| p.name == "SecondPage").unwrap();
        let mut found = None;
        page.root.walk(&mut |n| if n.kind == kind && found.is_none() { found = Some(n.clone()); });
        found.unwrap_or_else(|| panic!("no {kind:?}"))
    }

    fn page_code(app: &crate::studio::FlowApp) -> String {
        let page = app.project.pages.iter().find(|p| p.name == "SecondPage").unwrap();
        crate::export::codegen::widgets_page_file(&app.project, page).text
    }

    #[test]
    fn the_container_shows_its_sections_and_its_circle() {
        let (app, shown) = play(r#""Container""#, r#"[{"scroll": -3000, "at": [1440, 600]}]"#);
        let at = |t: &str| shown.iter().position(|s| s == t).unwrap_or_else(|| panic!("no {t}: {shown:?}"));
        assert!(at("Gradient") < at("Background Image") && at("Background Image") < at("Child") && at("Child") < at("Implicit Animated") && at("Implicit Animated") < at("Safe Area"));
        assert!(shown.iter().any(|s| s == "Child Alignment"));
        let n = added(&app, Kind::Container);
        assert!(!n.props.circular());
        let (_, shown) = play(r#""Container""#, r#"[{"scroll": -820, "at": [1440, 600]}, {"click_at": [1360, 324]}]"#);
        assert!(shown.iter().any(|s| s == "Diameter"), "{shown:?}");
        for gone in ["Width", "Border Radius", "Border Sides", "Min W"] { assert!(!shown.iter().any(|s| s == gone), "{gone}: {shown:?}"); }
    }

    #[test]
    fn box_shadow_and_gradient_reveal_their_rows_and_export() {
        let (mut app, shown) = play(r#""Container""#, r#"[{"scroll": -1179, "at": [1440, 600]}, {"click_at": [1562, 586]}]"#);
        for row in ["Shadow Color", "Blur", "Spread", "Offset X", "Offset Y", "#33000000"] { assert!(shown.iter().any(|s| s == row), "{row}: {shown:?}"); }
        let n = added(&app, Kind::Container);
        assert!(n.props.container().box_shadow);
        assert!(page_code(&app).contains("boxShadow: [BoxShadow(blurRadius: 4.0, color: Color(0x33000000), offset: Offset(0.0, 2.0))]"), "{}", page_code(&app));
        let id = n.id;
        let node = app.project.setup().pages.iter_mut().find(|p| p.name == "SecondPage").unwrap().root.find_mut(id).unwrap();
        *node.props.gradient_mut() = true;
        super::set_gradient_colors(&mut node.props, &super::GRADIENT_DEFAULT.map(crate::core::model::ColorRef::theme));
        node.props.spec.insert("gradient_stops".into(), "0,1".into());
        super::set_spec_f32(&mut node.props, "gradient_angle", Some(90.0));
        let code = page_code(&app);
        assert!(code.contains("gradient: LinearGradient(colors: [context.appColors.primary, context.appColors.secondary], stops: [0.0, 1.0], begin: AlignmentDirectional(-1.00, -0.00), end: AlignmentDirectional(1.00, 0.00))"), "{code}");
        let back: Project = serde_json::from_str(&serde_json::to_string(&app.project).unwrap()).unwrap();
        let page = back.pages.iter().find(|p| p.name == "SecondPage").unwrap();
        let p = &page.root.find(id).unwrap().props;
        assert_eq!(super::gradient_colors(p), vec![crate::core::model::ColorRef::theme("Primary"), crate::core::model::ColorRef::theme("Secondary")]);
        assert_eq!(super::spec_f32(p, "gradient_angle"), Some(90.0));
        assert!(p.container().box_shadow);
    }

    #[test]
    fn implicit_animation_and_background_image_export() {
        let (mut app, shown) = play(r#""Container""#, r#"[{"scroll": -3000, "at": [1440, 600]}, {"click_at": [1562, 544]}]"#);
        assert!(shown.iter().any(|s| s == "Animation Curve") && shown.iter().any(|s| s == "Duration (ms)"), "{shown:?}");
        let id = added(&app, Kind::Container).id;
        let node = app.project.setup().pages.iter_mut().find(|p| p.name == "SecondPage").unwrap().root.find_mut(id).unwrap();
        node.props.spec.insert("anim_curve".into(), "Linear".into());
        super::set_spec_f32(&mut node.props, "anim_duration", Some(250.0));
        node.props.container_mut().background_image = "https://example.com/a.png".into();
        node.props.spec.insert("bg_cached".into(), "true".into());
        node.props.spec.insert("bg_fit".into(), "contain".into());
        let code = page_code(&app);
        assert!(code.contains("AnimatedContainer(\n") && code.contains("duration: const Duration(milliseconds: 250),") && code.contains("curve: Curves.linear,"), "{code}");
        assert!(code.contains("image: DecorationImage(fit: BoxFit.contain, image: CachedNetworkImageProvider('https://example.com/a.png'))"), "{code}");
    }

    #[test]
    fn a_scrollable_row_shows_scroll_physics_without_primary() {
        let (_, shown) = play(r#""Row""#, r#"[{"scroll": -3000, "at": [1440, 600]}]"#);
        assert!(shown.iter().any(|s| s == "Use Intrinsic Height") && !shown.iter().any(|s| s == "Use Intrinsic Width"), "{shown:?}");
        let (app, shown) = play(r#""Row""#, r#"[{"scroll": -3000, "at": [1440, 600]}, {"click_at": [1507, 366]}]"#);
        assert!(added(&app, Kind::Row).props.scroll().scrollable);
        assert!(shown.iter().any(|s| s == "Scroll Physics") && !shown.iter().any(|s| s == "Primary"), "{shown:?}");
        let (_, shown) = play(r#""Row""#, r#"[{"scroll": -800, "at": [1440, 600]}]"#);
        assert!(shown.iter().any(|s| s == "Main Axis Size"), "{shown:?}");
    }

    #[test]
    fn a_list_view_in_a_column_keeps_its_shrink_wrap() {
        let (app, _) = play(r#""ListView""#, "[]");
        let n = added(&app, Kind::ListView);
        assert_eq!(n.props.spacing(), 0.0);
        assert_eq!(n.props.spec.get("primary").map(String::as_str), Some("true"));
        let (app, _) = play(r#""ListView""#, r#"[{"scroll": -3000, "at": [1440, 600]}, {"click_at": [1562, 373]}]"#);
        let n = added(&app, Kind::ListView);
        assert_ne!(n.props.spec.get("shrinkWrap").map(String::as_str), Some("false"));
        assert!(app.selected.is_none(), "the page is selected");
        assert!(app.toasts.iter().any(|(t, _)| t.starts_with("Change undone") && t.ends_with("ListView could not be rendered.")), "{:?}", app.toasts);
    }

    #[test]
    fn the_palette_grid_view_has_three_columns() {
        let (app, shown) = play(r#""GridView""#, r#"[{"scroll": -3000, "at": [1440, 600]}]"#);
        assert!(shown.iter().any(|s| s == "3"), "{shown:?}");
        let n = added(&app, Kind::GridView);
        assert_eq!((n.props.columns(), n.props.flex), (3, 1));
        let code = page_code(&app);
        assert!(code.contains("crossAxisCount: 3,") && code.contains("shrinkWrap: false,") && code.contains("primary: true,") && code.contains("Expanded("), "{code}");
    }

    #[test]
    fn a_vertical_divider_goes_in_a_row_only() {
        let column = Node::new(Kind::Column);
        assert_eq!(column.refusal(Kind::VerticalDivider).as_deref(), Some("VerticalDivider can only be added to Row"));
        assert_eq!(Node::new(Kind::Row).refusal(Kind::VerticalDivider), None);
        let (app, shown) = play(r#"["Row", "VerticalDivider"]"#, "[]");
        assert!(shown.iter().any(|s| s == "VerticalDivider Properties"), "{shown:?}");
        assert_eq!(added(&app, Kind::VerticalDivider).props.height, 100.0);
    }

    #[test]
    fn the_divider_height_reads_empty_until_set() {
        let (app, shown) = play(r#""Divider""#, "[]");
        for row in ["Line Style", "Thickness", "Width (Optional)", "End-Indent", "2.0"] { assert!(shown.iter().any(|s| s == row), "{row}: {shown:?}"); }
        let n = added(&app, Kind::Divider);
        assert_eq!(n.props.height, n.props.border_width());
        assert!(!page_code(&app).contains("height:"), "{}", page_code(&app));
    }

    #[test]
    fn the_tab_bar_shows_its_sections() {
        let (_, shown) = play(r#""TabBar""#, "[]");
        assert!(shown.iter().any(|s| s == "Active Tab") && shown.iter().any(|s| s == "Tab 1"), "{shown:?}");
        let (_, shown) = play(r#""TabBar""#, r#"[{"scroll": -4000, "at": [1440, 600]}]"#);
        for row in ["General Properties", "Initial Tab Index", "Tab Bar Position", "Tab Bar Scrollable", "Prevent Swiping To Switch Tabs", "Keep Tab State Alive"] {
            assert!(shown.iter().any(|s| s == row), "{row}: {shown:?}");
        }
        let (app, shown) = play(r#""TabBar""#, r#"[{"scroll": -1602, "at": [1440, 600]}, {"click_at": [1562, 350]}]"#);
        assert!(!added(&app, Kind::TabBar).props.tab_bar().custom_unselected_style);
        assert!(!shown.iter().any(|s| s == "Unselected Label Style"), "{shown:?}");
    }
}
