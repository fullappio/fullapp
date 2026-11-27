//! The panels of the layout widgets as FlutterFlow Studio 7.2.44 draws them (evidence/parite/widgets, captures
//! 02-container … 12-tabbar): Container (Container Properties, then its own sections Box Shadow, Gradient,
//! Background Image, Child, Implicit Animated and Safe Area), Stack, Card, ListView, GridView, Spacer, Divider and
//! VerticalDivider, TabBar. The Row's and the Column's are crate::column_props.
//!
//! Measured on the captures (window 1600 × 1000, content from x = 1301 to 1577): every row places its label's
//! capitals at the original's height from the top of the section's body (`top`, 24 under the title's capitals);
//! fields 32 high, two columns of 132 twelve apart; the sections after the widget's own open with a rule across the
//! card, their title's capitals 21 under it, 53 between two rules for a head alone.

use crate::bindings::{Bindings, Choice};
use crate::column_props::{bound_chip, icon_bar, label_at, label_line, search_dropdown, switch, tip};
use crate::model::{ColorRef, Theme, VarType, WidgetProps};
use crate::setup_kit::{bold, icon, lucide, regular};
use crate::widgets::panel::PanelCtx;
use egui::{pos2, vec2, Align2, Color32, FontId, Id, Rect, Sense, Stroke, StrokeKind, Ui};

pub const TEXT: Color32 = crate::app_details::TEXT;
pub const MUTED: Color32 = crate::app_details::MUTED;
/// A field's edge, a bar's well and its chosen segment (the panel's own fill).
const EDGE: Color32 = Color32::from_rgb(0x2E, 0x33, 0x3A);
const WELL: Color32 = Color32::from_rgb(0x23, 0x27, 0x2E);
/// The darker well of Border Radius' lock and of Border Sides (02-container/03, 06-card/03: #1B1E22).
const LOCK_WELL: Color32 = Color32::from_rgb(0x1B, 0x1E, 0x22);
const CHOSEN: Color32 = crate::app_details::PANEL;
const DARK: Color32 = crate::text_panel::DARK;
const VARIABLE: Color32 = Color32::from_rgb(0xF0, 0x9A, 0x6A);
pub const COLUMN: f32 = 132.0;
pub const GAP: f32 = 12.0;
pub const FIELD: f32 = 32.0;
/// The lucide infinity glyph of the size fields.
const INFINITY: char = crate::general_controls::INFINITY;

/// The kit's drawing context: the content's left and width, the widget's id (its variables' buttons).
#[derive(Clone, Copy)]
pub struct At {
    pub x: f32,
    pub w: f32,
    pub node: u64,
}

impl At {
    pub fn right(&self) -> f32 { self.x + self.w }
    /// The second column's left.
    pub fn half(&self) -> f32 { self.x + self.w - COLUMN }
    pub fn id(&self, salt: impl std::hash::Hash) -> Id { Id::new(("layout-props", self.node, salt)) }
}

/// A section's rule across the whole card (12 beyond the content on each side), its line at `y`.
pub fn rule(ui: &Ui, at: At, y: f32) {
    ui.painter().hline((at.x - 12.0)..=(at.right() + 12.0), y + 0.5, Stroke::new(1.0, crate::right::SECTION_RULE));
}

/// A bold title, its capitals' top at `ink`.
pub fn title(ui: &Ui, x: f32, ink: f32, text: &str) -> Rect {
    ui.painter().text(pos2(x, ink + 6.0), Align2::LEFT_CENTER, text, bold(13.0), TEXT)
}

/// A muted label, its capitals' top at `ink`, its ⚙ when it takes a variable.
#[allow(clippy::too_many_arguments)]
pub fn label(ui: &mut Ui, at: At, x: f32, ink: f32, text: &str, binding: Option<(&'static str, VarType)>, bindings: &mut Bindings, choices: &[Choice]) -> Rect {
    match binding {
        Some(b) => label_line(ui, ink, x, text, Some(b), "", at.node, bindings, choices),
        None => label_at(ui, x, ink, text, MUTED),
    }
}

/// A number field in `r` (empty while None); the new value when edited (Some(None) when emptied).
pub fn number(ui: &mut Ui, r: Rect, id: Id, value: Option<f32>) -> Option<Option<f32>> {
    crate::text_panel::number(ui, r, id, value)
}

/// A number edited left of a button inside its field (the corners' ⚙, the radius' value ⚙, ∞): the frame on the whole
/// field `r`, the text 10 in up to `inset` before its end.
pub fn number_inset(ui: &mut Ui, r: Rect, inset: f32, id: Id, value: Option<f32>) -> Option<Option<f32>> {
    let shown = value.map(crate::codegen::dart_f32).unwrap_or_default();
    let key = id.with("draft");
    let mut text = ui.data(|d| d.get_temp::<String>(key)).unwrap_or_else(|| shown.clone());
    let focused = ui.memory(|m| m.has_focus(id));
    crate::text_panel::frame(ui, r, Color32::TRANSPARENT, focused);
    let inner = Rect::from_min_max(pos2(r.left() + 10.0, r.top() + 1.0), pos2(r.right() - inset, r.bottom() - 1.0));
    let resp = ui.put(inner, egui::TextEdit::singleline(&mut text).id(id).frame(false).font(regular(13.0)).text_color(TEXT).margin(egui::Margin::ZERO).vertical_align(egui::Align::Center));
    let mut out = None;
    if resp.changed() {
        let t = text.trim();
        if t.is_empty() { out = Some(None); } else if let Ok(v) = t.parse::<f32>() { if v.is_finite() { out = Some(Some(v)); } }
    }
    if resp.has_focus() { ui.data_mut(|d| d.insert_temp(key, text)); } else { ui.data_mut(|d| d.remove::<String>(key)); }
    out
}

/// A whole number's field (« 3 », « 1 »): the new value when edited.
pub fn integer(ui: &mut Ui, r: Rect, id: Id, value: i64) -> Option<Option<i64>> {
    let key = id.with("draft");
    let mut text = ui.data(|d| d.get_temp::<String>(key)).unwrap_or_else(|| value.to_string());
    let resp = crate::text_panel::line(ui, r, id, &mut text, "");
    let mut out = None;
    if resp.changed() {
        let t = text.trim();
        if t.is_empty() { out = Some(None); } else if let Ok(v) = t.parse::<f64>() { if v.is_finite() { out = Some(Some(v.round() as i64)); } }
    }
    if resp.has_focus() { ui.data_mut(|d| d.insert_temp(key, text)); } else { ui.data_mut(|d| d.remove::<String>(key)); }
    out
}

/// An optional number written as it is stored (0 or less reads empty).
pub fn optional(ui: &mut Ui, r: Rect, id: Id, value: &mut f32) {
    if let Some(v) = number(ui, r, id, (*value > 0.0).then_some(*value)) { *value = v.unwrap_or(0.0).max(0.0); }
}

/// A number field with « ∞ » at its end: the value, ∞ when infinite; the new value when edited or ∞ clicked.
pub fn infinite_number(ui: &mut Ui, r: Rect, id: Id, value: Option<f32>, infinity_tip: &str) -> Option<Option<f32>> {
    let infinite = value.is_some_and(|v| v.is_infinite());
    let shown = if infinite { None } else { value };
    let field = Rect::from_min_max(r.min, pos2(r.right(), r.bottom()));
    let mut out = None;
    if infinite {
        crate::text_panel::frame(ui, field, Color32::TRANSPARENT, false);
        ui.painter().text(pos2(r.left() + 10.0, r.center().y), Align2::LEFT_CENTER, "inf", regular(13.0), TEXT);
    } else if let Some(v) = number_inset(ui, field, 28.0, id, shown) {
        out = Some(v);
    }
    let glyph = Rect::from_center_size(pos2(r.right() - 14.0, r.center().y), vec2(20.0, 20.0));
    let resp = ui.interact(glyph, id.with("infinity"), Sense::click());
    ui.painter().text(glyph.center(), Align2::CENTER_CENTER, INFINITY.to_string(), lucide(13.0), if infinite || resp.hovered() { TEXT } else { MUTED });
    if !infinity_tip.is_empty() { tip(ui, resp.id.with("tip"), glyph, glyph, infinity_tip, 279.0, false); }
    if resp.clicked() { out = Some(if infinite { None } else { Some(f32::INFINITY) }); }
    out
}

/// PX | % on a label's line, ending at `right` (02-container/03: a #23272E well 50 × 20, the chosen one dark).
pub fn units(ui: &mut Ui, id: Id, right: f32, top: f32, percent: &mut bool) -> bool {
    let well = Rect::from_min_size(pos2(right - 50.0, top), vec2(50.0, 20.0));
    ui.painter().rect_filled(well, 7, WELL);
    let mut changed = false;
    for (i, (text, pct)) in [("PX", false), ("%", true)].into_iter().enumerate() {
        let cell = Rect::from_min_size(pos2(well.left() + 2.0 + 24.0 * i as f32, top + 2.0), vec2(24.0, 16.0));
        let resp = ui.interact(cell, id.with(("unit", i)), Sense::click());
        let on = *percent == pct;
        if on { ui.painter().rect_filled(cell, 5, CHOSEN); }
        ui.painter().text(cell.center(), Align2::CENTER_CENTER, text, bold(10.0), if on || resp.hovered() { TEXT } else { MUTED });
        if resp.clicked() && !on { *percent = pct; changed = true; }
    }
    changed
}

/// A colour field in `r` (the theme's colours, ×); `default` is what × restores.
pub fn color(ui: &mut Ui, r: Rect, salt: impl std::hash::Hash, c: &mut ColorRef, theme: &Theme, default: ColorRef) {
    let cell = Rect::from_min_max(pos2(r.left(), r.top() + 1.0), pos2(r.right(), r.bottom() - 1.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(cell).layout(egui::Layout::left_to_right(egui::Align::Center)));
    child.set_width(cell.width());
    crate::right::color_chip(&mut child, salt, c, theme, default);
}

/// A bar of icons with its well (32 high) and tooltips; the newly chosen index.
pub fn bar(ui: &mut Ui, id: Id, r: Rect, glyphs: &[char], tips: &[&str], selected: usize) -> Option<usize> {
    icon_bar(ui, id, r, glyphs, tips, selected, false)
}

/// A 30 × 18 switch whose centre-right is (`right`, `cy`); true when it was clicked.
pub fn switch_at(ui: &mut Ui, id: Id, right: f32, cy: f32, on: &mut bool) -> bool {
    switch(ui, id, right, cy, on).changed()
}

/// A label line with its switch at the content's end (« Clip Content », « Shrink Wrap »), the label's tooltip above
/// it.
#[allow(clippy::too_many_arguments)]
pub fn switch_line(ui: &mut Ui, at: At, ink: f32, text: &str, binding: Option<(&'static str, VarType)>, tip_text: &str, on: &mut bool, bindings: &mut Bindings, choices: &[Choice]) -> bool {
    let r = match binding {
        Some(b) => label_line(ui, ink, at.x, text, Some(b), tip_text, at.node, bindings, choices),
        None => label_line(ui, ink, at.x, text, None, tip_text, at.node, bindings, choices),
    };
    let _ = r;
    switch_at(ui, at.id(("switch", text)), at.right(), ink + 5.0, on)
}

/// A small icon button (22 × 22) centred at `c`; its tooltip under it.
pub fn icon_button(ui: &mut Ui, id: Id, c: egui::Pos2, glyph: char, tip_text: &str) -> egui::Response {
    let r = Rect::from_center_size(c, vec2(24.0, 24.0));
    let resp = ui.interact(r, id, Sense::click());
    if resp.hovered() { ui.painter().rect_filled(r, 6, Color32::from_rgb(0x1B, 0x1E, 0x22)); }
    ui.painter().text(c, Align2::CENTER_CENTER, glyph.to_string(), lucide(14.0), if resp.hovered() { TEXT } else { MUTED });
    // 13 under the button (06-card/06-hover-rayon-copier).
    if resp.hovered() && !tip_text.is_empty() { crate::text_panel::tip_below(ui, r, tip_text, 13.0); }
    resp
}

/// The head of one of the sections after the widget's own: the rule at `y`, the title 21 under it, its switch at
/// the end (when `on` is given) or its chevron. The head's row (for the ⓘ and a click on the title).
pub fn head(ui: &mut Ui, at: At, y: f32, text: &str, on: Option<&mut bool>, open: bool) -> (Rect, bool) {
    rule(ui, at, y);
    let ink = y + 21.0;
    let t = title(ui, at.x, ink, text);
    let row = Rect::from_min_max(pos2(at.x, y + 1.0), pos2(at.right(), y + 53.0));
    let mut clicked = false;
    match on {
        Some(on) => { clicked = switch_at(ui, at.id(("head-switch", text)), at.right(), y + 26.5, on); }
        None => {
            let resp = ui.interact(Rect::from_min_max(pos2(at.x, y + 1.0), pos2(at.right(), y + 46.0)), at.id(("head", text)), Sense::click());
            let chevron = if open { icon::CHEVRON_DOWN } else { icon::CHEVRON_RIGHT };
            ui.painter().text(pos2(at.right() - 8.0, ink + 6.0), Align2::CENTER_CENTER, chevron.to_string(), lucide(14.0), if resp.hovered() { TEXT } else { MUTED });
            clicked = resp.clicked();
        }
    }
    let _ = t;
    (row, clicked)
}

/// The ⓘ after a title while its row is hovered, its description in a tooltip under it (11-hover-implicit-animated).
pub fn title_info(ui: &mut Ui, row: Rect, title: Rect, info: &str) {
    if !ui.rect_contains_pointer(row) { return; }
    let c = pos2(title.right() + 9.0, title.center().y);
    ui.painter().text(c, Align2::CENTER_CENTER, icon::INFO.to_string(), lucide(12.0), MUTED);
    let anchor = Rect::from_center_size(pos2(title.left() + 125.0, title.center().y), vec2(4.0, 16.0));
    tip(ui, Id::new(("layout-title-info", info.len(), row.top() as i32)), row, anchor, info, 279.0, true);
}

/// A spec value as a number.
pub fn spec_f32(p: &WidgetProps, key: &str) -> Option<f32> {
    p.spec.get(key).and_then(|v| v.trim().parse::<f32>().ok())
}

pub fn set_spec_f32(p: &mut WidgetProps, key: &str, v: Option<f32>) {
    match v {
        Some(v) => { p.spec.insert(key.into(), crate::codegen::dart_f32(v)); }
        None => { p.spec.remove(key); }
    }
}

/// A colour kept in the spec (« Primary », « #33000000 »).
pub fn spec_color(p: &WidgetProps, key: &str, default: ColorRef) -> ColorRef {
    match p.spec.get(key) {
        Some(s) if s.is_empty() => ColorRef::None,
        Some(s) => crate::widgets::color_from(key, serde_json::json!(s)).unwrap_or(default),
        None => default,
    }
}

pub fn set_spec_color(p: &mut WidgetProps, key: &str, c: &ColorRef) {
    let v = match crate::widgets::color_value(c) { serde_json::Value::String(s) => s, _ => String::new() };
    p.spec.insert(key.into(), v);
}

/// A widget alignment kept in the spec (« x,y »), None while unset.
pub fn spec_align(p: &WidgetProps, key: &str) -> Option<(f32, f32)> {
    p.spec.get(key).and_then(|v| v.split_once(',')).and_then(|(x, y)| Some((x.trim().parse().ok()?, y.trim().parse().ok()?)))
}

pub fn set_spec_align(p: &mut WidgetProps, key: &str, v: Option<(f32, f32)>) {
    match v {
        Some((x, y)) => { p.spec.insert(key.into(), format!("{x},{y}")); }
        None => { p.spec.remove(key); }
    }
}

/// The X / Y fields and the 3 × 3 grid of an alignment, from `top` (X's line 13 under it, the fields and the grid 27
/// under it): crate::common_props::alignment_area.
pub fn alignment(ui: &mut Ui, at: At, salt: &str, top: f32, value: &mut Option<(f32, f32)>) {
    let area = Rect::from_min_size(pos2(at.x, top), vec2(at.w, 122.0));
    crate::common_props::alignment_area(ui, at.id(("alignment", salt)), area, value);
}

/// The body's drawing area: `h` high from the cursor, drawn in a child (a field put in it moves only its cursor).
pub fn body(ui: &mut Ui, h: f32) -> (Ui, At, f32) {
    // The body places its rows itself: no spacing after it (crate::right::section).
    ui.spacing_mut().item_spacing.y = 0.0;
    let x = ui.max_rect().left();
    let w = ui.available_width();
    let top = ui.cursor().top();
    let (area, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    let child = ui.new_child(egui::UiBuilder::new().max_rect(area));
    (child, At { x, w, node: 0 }, top)
}

// ------------------------------------------------------------------------------------------------ Container

/// The original's tooltips of the shape bar (16-hover-forme-cercle: « Circular Shape »).
const SHAPE_TIPS: [&str; 2] = ["Rectangular Shape", "Circular Shape"];
const BORDER_STYLES: [&str; 4] = ["Solid", "Dotted", "Dashed", "Dashdotted"];
const SIDE_TIPS: [&str; 4] = ["Top", "Right", "Bottom", "Left"];
/// Box Fit's icons in the original's order (09-background-image-ouvert).
pub const FITS: [(&str, char, &str); 7] = [("fill", '\u{e121}', "Fill"), ("contain", '\u{e167}', "Contain"), ("cover", '\u{e257}', "Cover"),
    ("fitWidth", '\u{e1c6}', "Fit Width"), ("fitHeight", '\u{e1c7}', "Fit Height"), ("none", '\u{e1b2}', "None"), ("scaleDown", '\u{e220}', "Scale Down")];
pub const IMPLICIT_TIP: &str = "Control whether and how the container widget will animate when some of its properties changes when the app is running.";
/// The new gradient's colours (06-gradient-on: Primary, Secondary, at 0 and 1).
pub const GRADIENT_DEFAULT: [&str; 2] = ["Primary", "Secondary"];

/// The gradient's colours: the spec's list, or the fill and Gradient To of a gradient made before.
pub fn gradient_colors(p: &WidgetProps) -> Vec<ColorRef> {
    match p.spec.get("gradient_colors") {
        Some(list) => list.split(';').map(|c| if c.is_empty() { ColorRef::None } else { crate::widgets::color_from("gradient", serde_json::json!(c)).unwrap_or(ColorRef::None) }).collect(),
        None => vec![p.fill().clone(), p.gradient_to().clone()],
    }
}

pub fn set_gradient_colors(p: &mut WidgetProps, colors: &[ColorRef]) {
    let list: Vec<String> = colors.iter().map(|c| match crate::widgets::color_value(c) { serde_json::Value::String(s) => s, _ => String::new() }).collect();
    p.spec.insert("gradient_colors".into(), list.join(";"));
}

/// Each colour's Transition Point (spec "gradient_stops"; spread evenly while unset).
pub fn gradient_stops(p: &WidgetProps, n: usize) -> Vec<Option<f32>> {
    let set: Vec<Option<f32>> = p.spec.get("gradient_stops").map(|s| s.split(',').map(|v| v.trim().parse().ok()).collect()).unwrap_or_default();
    (0..n).map(|i| set.get(i).copied().flatten()).collect()
}

/// The Container's « Child Alignment »: unset until a point or a value is chosen (spec "child_align").
fn child_align(p: &WidgetProps) -> Option<(f32, f32)> {
    p.spec.contains_key("child_align").then(|| (p.align().x as f32, p.align().y as f32))
}

fn set_child_align(p: &mut WidgetProps, v: Option<(f32, f32)>) {
    match v {
        Some((x, y)) => {
            *p.align_mut() = crate::model::Align9 { x: x.round().clamp(-1.0, 1.0) as i8, y: y.round().clamp(-1.0, 1.0) as i8 };
            p.spec.insert("child_align".into(), "set".into());
        }
        None => {
            *p.align_mut() = crate::model::Align9::CENTER;
            p.spec.remove("child_align");
        }
    }
}

/// The heights of the Container's sections, as drawn (`container`).
fn container_heights(p: &WidgetProps, bg_open: bool) -> [f32; 7] {
    let props = if p.circular() { 337.0 } else { 613.0 };
    let shadow = if p.container().box_shadow { 238.0 } else { 53.0 };
    let colors = gradient_colors(p).len() as f32;
    // On: the rule 371 under the head's with two colours, 68 more for each other one.
    let gradient = if p.gradient() { 371.0 + 68.0 * (colors - 2.0) } else { 53.0 };
    let background = if bg_open { 391.0 + background_dark_height(p) } else { 53.0 };
    let animated = if p.container().implicit_animated { 193.0 } else { 53.0 };
    let edges = p.spec.contains_key("safe_edges") && p.container().safe_area;
    [props, shadow, gradient, background, 198.0, animated, if edges { 83.0 } else { 53.0 }]
}

/// The Container Properties section and the Container's own sections after it (02-container): shape, Width | Height
/// (or Diameter), Fill | Border Color, Border Radius, Border Width | Elevation, Border Style, Border Sides, Min / Max
/// W and H, Clip Content; Box Shadow, Gradient, Background Image, Child, Implicit Animated, Safe Area.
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

    // The shape: rectangle | circle (16, 17).
    let shape = Rect::from_min_size(pos2(x, top + 2.0), vec2(80.0, FIELD));
    if let Some(i) = bar(ui, at.id("shape"), shape, &[crate::app::LUCIDE_SQUARE, '\u{e076}'], &SHAPE_TIPS, usize::from(p.circular())) { *p.circular_mut() = i == 1; }
    let circle = p.circular();

    // Width | Height ⚙ with PX | % and ∞; a circle's Diameter across.
    let sizes: &[(&str, &'static str, f32, f32)] = if circle { &[("Diameter", "width", 0.0, 0.0)] } else { &[("Width", "width", 0.0, 0.0), ("Height", "height", 0.0, 0.0)] };
    for (i, (name, key, _, _)) in sizes.iter().enumerate() {
        let lx = if i == 0 { x } else { right };
        let cw = if circle { at.w } else { COLUMN };
        let binding_key = if i == 0 { "width" } else { "height" };
        label(ui, at, lx, top + 46.0, name, Some((binding_key, VarType::Double)), bindings, choices);
        let unit_key = format!("{key}_unit");
        let mut percent = p.spec.get(&unit_key).is_some_and(|u| u == "%");
        if units(ui, at.id(("units", *key)), lx + cw, top + 42.0, &mut percent) {
            if percent { p.spec.insert(unit_key.clone(), "%".into()); } else { p.spec.remove(&unit_key); }
            if circle { if percent { p.spec.insert("height_unit".into(), "%".into()); } else { p.spec.remove("height_unit"); } }
        }
        let field = Rect::from_min_size(pos2(lx, top + 66.0), vec2(cw, FIELD));
        if bound_chip(ui, field, binding_key, VarType::Double, bindings) { continue; }
        let (mode, v) = if i == 0 { (p.width_mode, p.width) } else { (p.height_mode, p.height) };
        let value = match mode { crate::model::SizeMode::Auto => None, crate::model::SizeMode::Fixed => Some(v), crate::model::SizeMode::Fill => Some(f32::INFINITY) };
        let tip_text = if i == 0 { "Set to infinity (fill the available width)" } else { "Set to infinity (fill the available height)" };
        if let Some(new) = infinite_number(ui, field, at.id(("size", *key)), value, tip_text) {
            let (m, val) = match new { None => (crate::model::SizeMode::Auto, v), Some(x) if x.is_infinite() => (crate::model::SizeMode::Fill, v), Some(x) => (crate::model::SizeMode::Fixed, x) };
            if i == 0 { p.width_mode = m; p.width = val; } else { p.height_mode = m; p.height = val; }
            // A circle's diameter is its width and its height.
            if circle { p.height_mode = m; p.height = val; }
        }
    }

    // Fill Color ⚙ | Border Color ⚙.
    label(ui, at, x, top + 110.0, "Fill Color", Some(("fill", VarType::Color)), bindings, choices);
    label(ui, at, right, top + 110.0, "Border Color", Some(("border_color", VarType::Color)), bindings, choices);
    let fill_r = Rect::from_min_size(pos2(x, top + 129.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, fill_r, "fill", VarType::Color, bindings) { color(ui, fill_r, ("container-fill", node), p.fill_mut(), theme, ColorRef::None); }
    let border_r = Rect::from_min_size(pos2(right, top + 129.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, border_r, "border_color", VarType::Color, bindings) { color(ui, border_r, ("container-border", node), p.border_color_mut(), theme, ColorRef::None); }

    // Border Radius (a rectangle's).
    let mut y = top + 173.0;
    if !circle {
        radius(ui, at, top + 175.0, p, bindings, choices, true);
        y = top + 281.0;
    }
    // Border Width ⚙ | Elevation ⚙.
    label(ui, at, x, y, "Border Width", Some(("border_width", VarType::Double)), bindings, choices);
    label(ui, at, right, y, "Elevation", Some(("elevation", VarType::Double)), bindings, choices);
    let bw = Rect::from_min_size(pos2(x, y + 19.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, bw, "border_width", VarType::Double, bindings) { optional(ui, bw, at.id("border-width"), p.border_width_mut()); }
    let el = Rect::from_min_size(pos2(right, y + 19.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, el, "elevation", VarType::Double, bindings) { optional(ui, el, at.id("elevation"), p.elevation_mut()); }
    // Border Style: a searchable list (15-border-style-liste).
    y += 63.0;
    label_at(ui, x, y, "Border Style", MUTED);
    let style_r = Rect::from_min_size(pos2(x, y + 19.0), vec2(at.w, FIELD));
    let current = BORDER_STYLES.iter().position(|s| *s == p.container().border_style).unwrap_or(0);
    if let Some(i) = search_dropdown(ui, at.id("border-style"), style_r, &BORDER_STYLES, current) { p.container_mut().border_style = BORDER_STYLES[i].into(); }
    if !circle {
        // Border Sides: top, right, bottom, left, each on or off.
        label_at(ui, x, top + 413.0, "Border Sides", MUTED);
        // A #1B1E22 well 136 × 32, its cells 30 wide, 4 apart (02-container/03-panneau-defile).
        let sides = Rect::from_min_max(pos2(at.right() - 137.0, top + 403.0), pos2(at.right() - 1.0, top + 435.0));
        ui.painter().rect_filled(sides, 8, LOCK_WELL);
        let c = p.container_mut();
        for (i, (glyph, tip_text)) in [('\u{e435}', SIDE_TIPS[0]), ('\u{e431}', SIDE_TIPS[1]), ('\u{e42c}', SIDE_TIPS[2]), ('\u{e12a}', SIDE_TIPS[3])].into_iter().enumerate() {
            let cell = Rect::from_min_size(pos2(sides.left() + 2.0 + 34.0 * i as f32, sides.top() + 2.0), vec2(30.0, 28.0));
            let resp = ui.interact(cell, at.id(("side", i)), Sense::click());
            let on = c.border_sides[i];
            if on { ui.painter().rect_filled(cell, 6, CHOSEN); }
            ui.painter().text(cell.center(), Align2::CENTER_CENTER, glyph.to_string(), lucide(14.0), if on || resp.hovered() { TEXT } else { MUTED });
            if resp.hovered() { crate::text_panel::tip_below(ui, cell, tip_text, 6.0); }
            if resp.clicked() { c.border_sides[i] = !on; }
        }
        // Min W | Min H, Max W | Max H ⚙ with PX | % and ∞.
        for (row, keys) in [(top + 447.0, [("Min W", "min_width"), ("Min H", "min_height")]), (top + 511.0, [("Max W", "max_width"), ("Max H", "max_height")])] {
            for (col, (name, key)) in keys.into_iter().enumerate() {
                let lx = if col == 0 { x } else { right };
                label(ui, at, lx, row, name, Some((key, VarType::Double)), bindings, choices);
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
    // Clip Content.
    let clip_ink = if circle { top + 306.0 } else { top + 582.0 };
    label_at(ui, x, clip_ink, "Clip Content", MUTED);
    switch_at(ui, at.id("clip"), at.right(), clip_ink + 4.5, &mut p.container_mut().clip);

    // The sections after Container Properties, each opening with its rule.
    let mut y = top + heights[0];
    container_box_shadow(ui, at, y, p, theme, bindings, choices);
    y += heights[1];
    container_gradient(ui, at, y, p, theme, bindings, choices);
    y += heights[2];
    container_background(ui, at, y, p, bg_id, bg_open, ctx.assets, bindings, choices);
    y += heights[3];
    // Child: « Child Alignment », its X / Y and grid.
    let (_, _) = head(ui, at, y, "Child", None, true);
    label_at(ui, x, y + 51.0, "Child Alignment", MUTED);
    let mut v = child_align(p);
    let before = v;
    alignment(ui, at, "child", y + 66.0, &mut v);
    if v != before { set_child_align(p, v); }
    y += heights[4];
    container_animated(ui, at, y, p, bindings, choices);
    y += heights[5];
    container_safe_area(ui, at, y, p);
}

/// Border Radius at `ink` (its label): unlocked / locked, Copy Style, the radius token, reset; unlocked, the four
/// corners around their frame (each with ⚙), locked the slider and its value ⚙ (06-card). `copy` shows Copy Style
/// while locked (the Card's; the Container's has none).
pub fn radius(ui: &mut Ui, at: At, ink: f32, p: &mut WidgetProps, bindings: &mut Bindings, choices: &[Choice], container: bool) -> bool {
    let x = at.x;
    label_at(ui, x, ink, "Border Radius", MUTED);
    let corners = crate::widgets::container::corners_of(p);
    let lock_id = at.id("radius-locked");
    // The Container opens on its corners, the Card on one radius (06-card/03).
    let mut locked = ui.data(|d| d.get_temp::<bool>(lock_id)).unwrap_or(!container && corners.is_none());
    // Before Copy Style (the Card's, one radius) or the token (06-card/03, 07; 02-container/03).
    // A #1B1E22 well 80 × 24, its cells 36 × 20 (06-card/03: 1411–1490 × 552–575; 02-container/03: from 1433).
    let well = Rect::from_min_size(pos2(x + if locked && !container { 110.0 } else { 132.0 }, ink - 6.0), vec2(80.0, 24.0));
    ui.painter().rect_filled(well, 7, LOCK_WELL);
    for (i, (glyph, tip_text, value)) in [(icon::LOCK_OPEN, "Independent Radius", false), (icon::LOCK, "Uniform Radius", true)].into_iter().enumerate() {
        let cell = Rect::from_min_size(pos2(well.left() + 2.0 + 40.0 * i as f32, well.top() + 2.0), vec2(36.0, 20.0));
        let resp = ui.interact(cell, at.id(("radius-mode", i)), Sense::click());
        let on = locked == value;
        if on { ui.painter().rect_filled(cell, 6, CHOSEN); }
        ui.painter().text(cell.center(), Align2::CENTER_CENTER, glyph.to_string(), lucide(14.0), if on || resp.hovered() { TEXT } else { MUTED });
        // Above the button (06-card/04, 05).
        tip(ui, resp.id.with("tip"), cell, Rect::from_x_y_ranges(cell.x_range(), well.y_range()), tip_text, 279.0, false);
        if resp.clicked() && !on { locked = value; }
    }
    ui.data_mut(|d| d.insert_temp(lock_id, locked));
    let cy = well.center().y;
    let mut next = at.right() - 15.0;
    if icon_button(ui, at.id("radius-reset"), pos2(next, cy), '\u{e148}', "Reset Border Radius").clicked() {
        *p.radius_mut() = 0.0;
        p.spec.remove("radii");
    }
    next -= 30.0;
    icon_button(ui, at.id("radius-token"), pos2(next, cy), '\u{e0f3}', "Set from radius design token");
    next -= 30.0;
    if locked && !container {
        if icon_button(ui, at.id("radius-copy"), pos2(next, cy), icon::COPY, "Copy Style").clicked() {
            ui.ctx().copy_text(format!("BorderRadius.circular({})", crate::codegen::dart_f32(p.radius())));
        }
    }
    let fields = ink + if container { 22.0 } else { 21.0 };
    if locked {
        // The slider (0 to 24) and the value ⚙ in a 96-wide field.
        let field = Rect::from_min_max(pos2(at.right() - 96.0, fields), pos2(at.right(), fields + FIELD));
        let track = Rect::from_min_max(pos2(x + 10.0, field.center().y - 2.0), pos2(field.left() - 19.0, field.center().y + 2.0));
        let all = corners.map(|c| c[0]).unwrap_or(p.radius());
        let knob = track.left() + track.width() * (all / 24.0).clamp(0.0, 1.0);
        let sr = ui.interact(track.expand2(vec2(8.0, 10.0)), at.id("radius-slider"), Sense::click_and_drag());
        if let Some(pos) = sr.interact_pointer_pos().filter(|_| sr.dragged() || sr.clicked()) {
            *p.radius_mut() = (((pos.x - track.left()) / track.width()).clamp(0.0, 1.0) * 24.0).round();
            p.spec.remove("radii");
        }
        ui.painter().rect_filled(track, 2, Color32::from_rgb(0x30, 0x34, 0x39));
        ui.painter().rect_filled(Rect::from_min_max(track.min, pos2(knob, track.bottom())), 2, Color32::from_rgb(0x4B, 0x39, 0xEF));
        ui.painter().circle_filled(pos2(knob, track.center().y), 7.0, Color32::WHITE);
        if !bound_chip(ui, field, "radius", VarType::Double, bindings) {
            if let Some(v) = number_inset(ui, field, 30.0, at.id("radius-all"), Some(all)) {
                *p.radius_mut() = v.unwrap_or(0.0).max(0.0);
                p.spec.remove("radii");
            }
            crate::bindings::variable_button_at(ui, Rect::from_center_size(pos2(field.right() - 16.0, field.center().y), vec2(20.0, 20.0)), "Border Radius", at.node, "radius", VarType::Double, bindings, choices);
        }
    } else {
        // The four corners: 113 wide, 9 between the rows, the frame between the columns.
        let w = 106.0;
        let mut r = corners.unwrap_or([p.radius(); 4]);
        let before = r;
        for (slot, (cx, row)) in [(0usize, (x, 0.0)), (1, (at.right() - w, 0.0)), (2, (x, 1.0)), (3, (at.right() - w, 1.0))] {
            let cell = Rect::from_min_size(pos2(cx, fields + 1.0 + row * 40.0), vec2(w, FIELD));
            let key = crate::right::RADIUS_KEYS[slot];
            if bound_chip(ui, cell, key, VarType::Double, bindings) { continue; }
            // One radius for every corner reads empty here (06-card/07-rayon-par-coin).
            let value = corners.and_then(|c| (c[slot] > 0.0).then_some(c[slot])).or_else(|| (container && r[slot] > 0.0).then_some(r[slot]));
            if let Some(v) = number_inset(ui, cell, 30.0, at.id(("radius-corner", slot)), value) { r[slot] = v.unwrap_or(0.0).max(0.0); }
            crate::bindings::variable_button_at(ui, Rect::from_center_size(pos2(cell.right() - 16.0, cell.center().y), vec2(20.0, 20.0)), "Border Radius", at.node, key, VarType::Double, bindings, choices);
        }
        // The corners' frame: 50 × 50 in the middle.
        let b = Rect::from_center_size(pos2(x + at.w / 2.0, fields + 1.0 + 36.0), vec2(48.0, 48.0));
        let stroke = Stroke::new(1.5, Color32::from_rgb(0x8A, 0x91, 0x99));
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

/// Box Shadow (14-box-shadow-on): Copy Style while on, the shadow token, the switch; on: Shadow Color ⚙, Blur ⚙ |
/// Spread ⚙, Offset X ⚙ | Offset Y ⚙.
fn container_box_shadow(ui: &mut Ui, at: At, y: f32, p: &mut WidgetProps, theme: &Theme, bindings: &mut Bindings, choices: &[Choice]) {
    let mut on = p.container().box_shadow;
    let (_, clicked) = head(ui, at, y, "Box Shadow", Some(&mut on), false);
    if clicked { p.container_mut().box_shadow = on; }
    let cy = y + 26.5;
    icon_button(ui, at.id("shadow-token"), pos2(at.right() - 50.0, cy), '\u{e0f3}', "Shadow design tokens");
    if !on { return; }
    if icon_button(ui, at.id("shadow-copy"), pos2(at.right() - 80.0, cy), icon::COPY, "Copy Style").clicked() {
        ui.ctx().copy_text(crate::widgets::container::shadow_code(p));
    }
    let x = at.x;
    let right = at.half();
    label(ui, at, x, y + 51.0, "Shadow Color", Some(("shadow_color", VarType::Color)), bindings, choices);
    let cr = Rect::from_min_size(pos2(x, y + 70.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, cr, "shadow_color", VarType::Color, bindings) {
        let mut c = spec_color(p, "shadow_color", ColorRef::Custom([0, 0, 0, 0x33]));
        let before = c.clone();
        // The default colour has no × (14).
        ui.data_mut(|d| d.insert_temp(Id::new("color_chip_inherit"), true));
        color(ui, cr, ("container-shadow-color", at.node), &mut c, theme, ColorRef::Custom([0, 0, 0, 0x33]));
        ui.data_mut(|d| d.remove::<bool>(Id::new("color_chip_inherit")));
        if c != before { set_spec_color(p, "shadow_color", &c); }
    }
    for (row, keys) in [(y + 114.0, [("Blur", "shadow_blur", 4.0f32), ("Spread", "shadow_spread", 0.0)]), (y + 177.0, [("Offset X", "shadow_dx", 0.0), ("Offset Y", "shadow_dy", 2.0)])] {
        for (col, (name, key, default)) in keys.into_iter().enumerate() {
            // The first row's two fields are 125 wide, 13 apart (14: « Blur », « Spread »).
            let (lx, cw) = if row == y + 114.0 { (x + col as f32 * 138.0, 125.0) } else { (if col == 0 { x } else { right }, COLUMN) };
            label(ui, at, lx, row, name, Some((key, VarType::Double)), bindings, choices);
            let r = Rect::from_min_size(pos2(lx, row + 19.0), vec2(cw, FIELD));
            if bound_chip(ui, r, key, VarType::Double, bindings) { continue; }
            let value = spec_f32(p, key).or((key != "shadow_spread").then_some(default));
            if let Some(v) = number(ui, r, at.id(key), value) { set_spec_f32(p, key, v); }
        }
    }
}

/// Gradient (06-gradient-on): Copy Style while on, the templates' icon, the switch; on: Type, Angle (Degrees) ⚙,
/// each colour ⚙ with its Transition Point ⚙ and trash, « + Add Color ».
pub(crate) fn container_gradient(ui: &mut Ui, at: At, y: f32, p: &mut WidgetProps, theme: &Theme, bindings: &mut Bindings, choices: &[Choice]) {
    let was = p.gradient();
    let mut on = was;
    let (_, clicked) = head(ui, at, y, "Gradient", Some(&mut on), false);
    let cy = y + 26.5;
    let templates = icon_button(ui, at.id("gradient-templates"), pos2(at.right() - 46.0, cy), ' ', "Add gradients from templates.");
    templates_icon(ui.painter(), pos2(at.right() - 46.0, cy), if templates.hovered() { TEXT } else { MUTED });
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
    if icon_button(ui, at.id("gradient-copy"), pos2(at.right() - 80.0, cy), icon::COPY, "Copy Style").clicked() {
        ui.ctx().copy_text(crate::widgets::container::gradient_code(&crate::codegen::Names::STANDARD, p));
    }
    let x = at.x;
    let right = at.half();
    label_at(ui, x, y + 51.0, "Type", MUTED);
    let types = ["Linear", "Radial"];
    let current = usize::from(p.spec.get("gradient_type").is_some_and(|t| t == "radial"));
    if let Some(i) = search_dropdown(ui, at.id("gradient-type"), Rect::from_min_size(pos2(x, y + 70.0), vec2(at.w, FIELD)), &types, current) {
        if i == 1 { p.spec.insert("gradient_type".into(), "radial".into()); } else { p.spec.remove("gradient_type"); }
    }
    let radial = p.spec.get("gradient_type").is_some_and(|t| t == "radial");
    let (name, key, default) = if radial { ("Radius", "gradient_radius", None) } else { ("Angle (Degrees)", "gradient_angle", Some(0.0)) };
    label(ui, at, x, y + 114.0, name, Some((key, VarType::Double)), bindings, choices);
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
        label(ui, at, x, row, &format!("Color {}", i + 1), None, bindings, choices);
        label(ui, at, right, row, "Transition Point", None, bindings, choices);
        // Their ⚙ (the colour's and the point's: the list's variables aren't kept apart here).
        let cr = Rect::from_min_size(pos2(x, row + 23.0), vec2(COLUMN, FIELD));
        let mut c = colors[i].clone();
        color(ui, cr, ("container-gradient-color", at.node, i), &mut c, theme, ColorRef::None);
        if c != colors[i] { colors[i] = c; changed = true; }
        let sr = Rect::from_min_size(pos2(right, row + 23.0), vec2(106.0, FIELD));
        let shown = stops[i].or(if colors.len() > 1 { Some(i as f32 / (colors.len() - 1) as f32) } else { Some(0.0) });
        if let Some(v) = number(ui, sr, at.id(("gradient-stop", i)), shown) { stops[i] = v.map(|v| v.clamp(0.0, 1.0)); changed = true; }
        let trash = icon_button(ui, at.id(("gradient-trash", i)), pos2(at.right() - 11.0, row + 39.0), icon::TRASH, "");
        if trash.clicked() { remove = Some(i); }
        for (lx, name) in [(x, format!("Color {}", i + 1)), (right, "Transition Point".to_string())] {
            let w = ui.painter().layout_no_wrap(name, regular(13.0), MUTED).size().x;
            ui.painter().text(pos2(lx + w + 13.0, row + 6.0), Align2::CENTER_CENTER, "\u{e986}", FontId::new(15.0, egui::FontFamily::Name("flutterflow-icons".into())), VARIABLE);
        }
    }
    if let Some(i) = remove {
        colors.remove(i);
        if i < stops.len() { stops.remove(i); }
        changed = true;
    }
    let add = Rect::from_min_size(pos2(x, y + 329.0 + 68.0 * (colors.len() as f32 - 2.0)), vec2(117.0, FIELD));
    if crate::text_panel::outlined(ui, add, at.id("gradient-add"), "Add Color").clicked() {
        colors.push(ColorRef::theme("Tertiary"));
        stops.push(None);
        changed = true;
    }
    if changed {
        set_gradient_colors(p, &colors);
        let list: Vec<String> = stops.iter().map(|s| s.map(crate::codegen::dart_f32).unwrap_or_default()).collect();
        p.spec.insert("gradient_stops".into(), list.join(","));
    }
}

/// Background Image (09-background-image-ouvert): folded; open, its reset and Image Type (Network, Asset) | Cached,
/// Path ⚙ and its search, Box Fit, Image Alignment.
#[allow(clippy::too_many_arguments)]
fn container_background(ui: &mut Ui, at: At, y: f32, p: &mut WidgetProps, open_id: Id, open: bool, assets: &[String], bindings: &mut Bindings, choices: &[Choice]) {
    let (_, clicked) = head(ui, at, y, "Background Image", None, open);
    if clicked { ui.data_mut(|d| d.insert_temp(open_id, !open)); }
    if !open { return; }
    let x = at.x;
    let right = at.half();
    if icon_button(ui, at.id("background-reset"), pos2(at.right() - 30.0, y + 27.0), '\u{e148}', "Reset Background Image").clicked() {
        p.container_mut().background_image.clear();
        for k in ["bg_type", "bg_cached", "bg_fit", "bg_align", "bg_dark"] { p.spec.remove(k); }
    }
    label_at(ui, x, y + 51.0, "Image Type", MUTED);
    label_at(ui, right, y + 51.0, "Cached", MUTED);
    let types = ["Network", "Asset"];
    let current = usize::from(p.spec.get("bg_type").is_some_and(|t| t == "asset"));
    if let Some(i) = search_dropdown(ui, at.id("background-type"), Rect::from_min_size(pos2(x, y + 70.0), vec2(COLUMN, FIELD)), &types, current) {
        if i == 1 { p.spec.insert("bg_type".into(), "asset".into()); } else { p.spec.remove("bg_type"); }
    }
    let mut cached = p.spec.get("bg_cached").is_some_and(|v| v == "true");
    if switch_at(ui, at.id("background-cached"), right + 30.0, y + 86.0, &mut cached) {
        if cached { p.spec.insert("bg_cached".into(), "true".into()); } else { p.spec.remove("bg_cached"); }
    }
    label(ui, at, x, y + 114.0, "Path", Some(("bg_path", VarType::ImagePath)), bindings, choices);
    let path_r = Rect::from_min_size(pos2(x, y + 132.0), vec2(at.w - 45.0, FIELD + 1.0));
    if !bound_chip(ui, path_r, "bg_path", VarType::ImagePath, bindings) {
        let mut path = p.container().background_image.clone();
        if crate::text_panel::line(ui, path_r, at.id("background-path"), &mut path, "").changed() { p.container_mut().background_image = path; }
    }
    let search = Rect::from_min_size(pos2(at.right() - 32.0, y + 133.0), vec2(32.0, 31.0));
    let sr = ui.interact(search, at.id("background-search"), Sense::click());
    ui.painter().rect(search, 8, Color32::TRANSPARENT, Stroke::new(1.0, Color32::from_rgb(0x23, 0x27, 0x2D)), StrokeKind::Inside);
    ui.painter().text(search.center(), Align2::CENTER_CENTER, icon::SEARCH.to_string(), lucide(14.0), if sr.hovered() { TEXT } else { MUTED });
    let list_id = at.id("background-assets");
    if sr.clicked() { ui.data_mut(|d| d.insert_temp(list_id.with("open"), true)); }
    let rows: Vec<String> = assets.iter().map(|a| crate::media::name(a)).collect();
    if let Some(i) = crate::text_panel::list(ui, list_id, path_r, at.w, &rows, None, 8) {
        p.container_mut().background_image = assets[i].clone();
        p.spec.insert("bg_type".into(), "asset".into());
    }
    label_at(ui, x, y + 177.0, "Box Fit", MUTED);
    let fit_bar = Rect::from_min_size(pos2(x, y + 200.0), vec2(214.0, FIELD));
    let fit = p.spec.get("bg_fit").cloned().unwrap_or_else(|| "cover".into());
    let at_fit = FITS.iter().position(|(n, _, _)| *n == fit).unwrap_or(2);
    let glyphs: Vec<char> = FITS.iter().map(|f| f.1).collect();
    let tips: Vec<&str> = FITS.iter().map(|f| f.2).collect();
    if let Some(i) = bar(ui, at.id("background-fit"), fit_bar, &glyphs, &tips, at_fit) {
        if FITS[i].0 == "cover" { p.spec.remove("bg_fit"); } else { p.spec.insert("bg_fit".into(), FITS[i].0.into()); }
    }
    label_at(ui, x, y + 244.0, "Image Alignment", MUTED);
    let mut v = spec_align(p, "bg_align");
    let before = v;
    alignment(ui, at, "background", y + 259.0, &mut v);
    if v != before { set_spec_align(p, "bg_align", v); }
    // An asset's Set Dark Mode and its « Dark Mode Image » (FlutterFlow's `hasDarkModeAsset`, `darkModePath`).
    if p.spec.get("bg_type").is_some_and(|t| t == "asset") {
        let cy = y + 391.0;
        label_at(ui, x, cy - 5.0, "Set Dark Mode", MUTED);
        // On while spec "bg_dark" is there: the picture's file (empty until one is chosen).
        let mut dark = p.spec.contains_key("bg_dark");
        if switch_at(ui, at.id("background-dark"), at.right(), cy, &mut dark) {
            if dark { p.spec.insert("bg_dark".into(), String::new()); } else { p.spec.remove("bg_dark"); }
        }
        if dark {
            label_at(ui, x, cy + 31.0, "Dark Mode Image", MUTED);
            let current = p.spec.get("bg_dark").cloned().unwrap_or_default();
            let mut choices: Vec<String> = assets.to_vec();
            if !current.is_empty() && !choices.contains(&current) { choices.push(current.clone()); }
            let names: Vec<String> = std::iter::once("None".to_string()).chain(choices.iter().map(|a| crate::media::name(a))).collect();
            let refs: Vec<&str> = names.iter().map(String::as_str).collect();
            let at_dark = choices.iter().position(|a| *a == current).map_or(0, |i| i + 1);
            if let Some(i) = search_dropdown(ui, at.id("background-dark-image"), Rect::from_min_size(pos2(x, cy + 50.0), vec2(at.w, FIELD)), &refs, at_dark) {
                p.spec.insert("bg_dark".into(), if i == 0 { String::new() } else { choices[i - 1].clone() });
            }
        }
    }
}

/// What an asset background's Set Dark Mode adds under Image Alignment: its switch row, and the picture's list while on.
fn background_dark_height(p: &WidgetProps) -> f32 {
    if !p.spec.get("bg_type").is_some_and(|t| t == "asset") { return 0.0; }
    if p.spec.contains_key("bg_dark") { 100.0 } else { 36.0 }
}

/// Implicit Animated (07, 11): its ⓘ while the head is hovered; on: Animation Curve, Duration (ms) ⚙ as a slider
/// and its value.
fn container_animated(ui: &mut Ui, at: At, y: f32, p: &mut WidgetProps, bindings: &mut Bindings, choices: &[Choice]) {
    let mut on = p.container().implicit_animated;
    let (row, clicked) = head(ui, at, y, "Implicit Animated", Some(&mut on), false);
    if clicked { p.container_mut().implicit_animated = on; }
    let t = ui.painter().layout_no_wrap("Implicit Animated".into(), bold(13.0), TEXT).rect.translate(vec2(at.x, y + 21.0 - 3.0));
    let head_row = Rect::from_min_max(row.min, pos2(row.right(), y + 53.0));
    title_info(ui, head_row, t, IMPLICIT_TIP);
    if !on { return; }
    let x = at.x;
    label_at(ui, x, y + 51.0, "Animation Curve", MUTED);
    let curves = crate::actions::CURVE_CHOICES;
    let shown = p.spec.get("anim_curve").cloned().unwrap_or_else(|| "Unset".into());
    let current = curves.iter().position(|c| *c == shown).unwrap_or(0);
    if let Some(i) = search_dropdown(ui, at.id("animation-curve"), Rect::from_min_size(pos2(x, y + 70.0), vec2(at.w, FIELD)), curves, current) {
        if i == 0 { p.spec.remove("anim_curve"); } else { p.spec.insert("anim_curve".into(), curves[i].into()); }
    }
    label(ui, at, x, y + 131.0, "Duration (ms)", Some(("anim_duration", VarType::Double)), bindings, choices);
    let field = Rect::from_min_max(pos2(at.right() - 96.0, y + 151.0), pos2(at.right(), y + 151.0 + FIELD));
    let ms = spec_f32(p, "anim_duration").unwrap_or(100.0);
    let track = Rect::from_min_max(pos2(x + 10.0, field.center().y - 2.0), pos2(field.left() - 19.0, field.center().y + 2.0));
    let knob = track.left() + track.width() * (ms / 3000.0).clamp(0.0, 1.0);
    let sr = ui.interact(track.expand2(vec2(8.0, 10.0)), at.id("animation-slider"), Sense::click_and_drag());
    if let Some(pos) = sr.interact_pointer_pos().filter(|_| sr.dragged() || sr.clicked()) {
        set_spec_f32(p, "anim_duration", Some((((pos.x - track.left()) / track.width()).clamp(0.0, 1.0) * 3000.0).round()));
    }
    ui.painter().rect_filled(track, 2, Color32::from_rgb(0x30, 0x34, 0x39));
    ui.painter().rect_filled(Rect::from_min_max(track.min, pos2(knob, track.bottom())), 2, Color32::from_rgb(0x4B, 0x39, 0xEF));
    ui.painter().circle_filled(pos2(knob, track.center().y), 7.0, Color32::WHITE);
    if let Some(v) = number(ui, field, at.id("animation-ms"), Some(ms)) { set_spec_f32(p, "anim_duration", Some(v.unwrap_or(100.0).clamp(0.0, 10000.0))); }
}

/// Safe Area (08): « Safe Area », Independent edges | All edges, the switch, each edge's box while independent.
fn container_safe_area(ui: &mut Ui, at: At, y: f32, p: &mut WidgetProps) {
    rule(ui, at, y);
    let cy = y + 27.0;
    label_at(ui, at.x, cy - 5.0, "Safe Area", MUTED);
    let mut each = p.spec.contains_key("safe_edges");
    let seg = Rect::from_min_max(pos2(at.right() - 103.0, y + 11.0), pos2(at.right() - 39.0, y + 43.0));
    ui.painter().rect_filled(seg, 8, WELL);
    for (i, (glyph, tip_text, value)) in [(crate::app::LUCIDE_SCAN, "Independent edges", true), (crate::app::LUCIDE_SQUARE, "All edges", false)].into_iter().enumerate() {
        let cell = Rect::from_min_size(pos2(seg.left() + 2.0 + 30.0 * i as f32, seg.top() + 2.0), vec2(30.0, 28.0));
        let resp = ui.interact(cell, at.id(("safe-mode", i)), Sense::click());
        let on = each == value;
        if on { ui.painter().rect(cell, 6, CHOSEN, Stroke::new(1.0, EDGE), StrokeKind::Inside); }
        ui.painter().text(cell.center(), Align2::CENTER_CENTER, glyph.to_string(), lucide(13.0), if on || resp.hovered() { TEXT } else { MUTED });
        if resp.hovered() { crate::text_panel::tip_below(ui, cell, tip_text, 6.0); }
        if resp.clicked() && !on { each = value; }
    }
    if each != p.spec.contains_key("safe_edges") {
        if each { p.spec.insert("safe_edges".into(), "1,1,1,1".into()); } else { p.spec.remove("safe_edges"); }
    }
    switch_at(ui, at.id("safe-area"), at.right(), cy, &mut p.container_mut().safe_area);
    // Independent: each edge's box (spec "safe_edges": top, left, right, bottom).
    if each && p.container().safe_area {
        let mut edges: Vec<bool> = p.spec.get("safe_edges").map(|s| s.split(',').map(|v| v.trim() == "1").collect()).unwrap_or_default();
        edges.resize(4, true);
        let before = edges.clone();
        for (i, name) in ["Top", "Left", "Right", "Bottom"].into_iter().enumerate() {
            let cell = Rect::from_min_size(pos2(at.x + 69.0 * i as f32, y + 50.0), vec2(66.0, 20.0));
            let resp = ui.interact(cell, at.id(("safe-edge", i)), Sense::click());
            let bx = Rect::from_min_size(pos2(cell.left(), cell.center().y - 7.0), vec2(14.0, 14.0));
            ui.painter().rect(bx, 3, if edges[i] { crate::setup_kit::ACCENT } else { Color32::TRANSPARENT }, Stroke::new(1.0, EDGE), StrokeKind::Inside);
            if edges[i] { ui.painter().text(bx.center(), Align2::CENTER_CENTER, icon::CHECK.to_string(), lucide(10.0), Color32::WHITE); }
            ui.painter().text(pos2(bx.right() + 6.0, cell.center().y), Align2::LEFT_CENTER, name, regular(13.0), MUTED);
            if resp.clicked() { edges[i] = !edges[i]; }
        }
        if edges != before { p.spec.insert("safe_edges".into(), edges.iter().map(|e| if *e { "1" } else { "0" }).collect::<Vec<_>>().join(",")); }
    }
}

/// The height the Container's sections take after Container Properties (the panel's search keeps them).
pub fn container_height_for_tests(p: &WidgetProps) -> f32 { container_heights(p, false).iter().sum() }

// ------------------------------------------------------------------------------------------------ Stack, Card, Spacer

/// Unset until chosen: the widget's « Default Child Alignment » / « Child Alignment » (spec "child_align"), or a value
/// other than `default` set before the flag existed.
fn align_or_unset(p: &WidgetProps, default: crate::model::Align9) -> Option<(f32, f32)> {
    (p.spec.contains_key("child_align") || p.align() != default).then(|| (p.align().x as f32, p.align().y as f32))
}

fn set_align_or_unset(p: &mut WidgetProps, v: Option<(f32, f32)>, default: crate::model::Align9) {
    match v {
        Some((x, y)) => {
            *p.align_mut() = crate::model::Align9 { x: x.round().clamp(-1.0, 1.0) as i8, y: y.round().clamp(-1.0, 1.0) as i8 };
            p.spec.insert("child_align".into(), "set".into());
        }
        None => { *p.align_mut() = default; p.spec.remove("child_align"); }
    }
}

/// Width | Height ⚙ with PX | % and ∞ at `ink` (their labels), the fields 20 under (05-stack, 02-container).
pub fn size_pair(ui: &mut Ui, at: At, ink: f32, p: &mut WidgetProps, bindings: &mut Bindings, choices: &[Choice]) {
    for (i, (name, key)) in [("Width", "width"), ("Height", "height")].into_iter().enumerate() {
        let lx = if i == 0 { at.x } else { at.half() };
        label(ui, at, lx, ink, name, Some((key, VarType::Double)), bindings, choices);
        let unit_key = format!("{key}_unit");
        let mut percent = p.spec.get(&unit_key).is_some_and(|u| u == "%");
        if units(ui, at.id(("units", key)), lx + COLUMN, ink - 4.0, &mut percent) {
            if percent { p.spec.insert(unit_key.clone(), "%".into()); } else { p.spec.remove(&unit_key); }
        }
        let field = Rect::from_min_size(pos2(lx, ink + 20.0), vec2(COLUMN, FIELD));
        if bound_chip(ui, field, key, VarType::Double, bindings) { continue; }
        let (mode, v) = if i == 0 { (p.width_mode, p.width) } else { (p.height_mode, p.height) };
        let value = match mode { crate::model::SizeMode::Auto => None, crate::model::SizeMode::Fixed => Some(v), crate::model::SizeMode::Fill => Some(f32::INFINITY) };
        let tip_text = if i == 0 { "Set to infinity (fill the available width)" } else { "Set to infinity (fill the available height)" };
        if let Some(new) = infinite_number(ui, field, at.id(("size", key)), value, tip_text) {
            let (m, val) = match new { None => (crate::model::SizeMode::Auto, v), Some(x) if x.is_infinite() => (crate::model::SizeMode::Fill, v), Some(x) => (crate::model::SizeMode::Fixed, x) };
            if i == 0 { p.width_mode = m; p.width = val; } else { p.height_mode = m; p.height = val; }
        }
    }
}

/// Stack Properties (05-stack): Width | Height ⚙, Default Child Alignment (unset: the fields empty).
pub fn stack(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (mut child, mut at, top) = body(ui, 217.0);
    at.node = ctx.id;
    let ui = &mut child;
    let p = &mut *ctx.props;
    size_pair(ui, at, top + 6.0, p, ctx.bindings, ctx.choices);
    label_at(ui, at.x, top + 70.0, "Default Child Alignment", MUTED);
    let mut v = align_or_unset(p, crate::model::Align9::TOP_LEFT);
    let before = v;
    alignment(ui, at, "stack", top + 86.0, &mut v);
    if v != before { set_align_or_unset(p, v, crate::model::Align9::TOP_LEFT); }
}

/// Card Properties (06-card): Color ⚙ | Elevation ⚙, Border Radius (one radius by default: its slider and value;
/// Independent Radius: the four corners).
pub fn card(ui: &mut Ui, ctx: &mut PanelCtx) {
    let lock_id = Id::new(("layout-props", ctx.id, "radius-locked"));
    let locked = ui.data(|d| d.get_temp::<bool>(lock_id)).unwrap_or(!ctx.props.spec.contains_key("radii"));
    let (mut child, mut at, top) = body(ui, if locked { 134.0 } else { 174.0 });
    at.node = ctx.id;
    let ui = &mut child;
    let (theme, choices) = (ctx.theme, ctx.choices);
    let bindings = &mut *ctx.bindings;
    let p = &mut *ctx.props;
    label(ui, at, at.x, top + 5.0, "Color", Some(("fill", VarType::Color)), bindings, choices);
    label(ui, at, at.half(), top + 5.0, "Elevation", Some(("elevation", VarType::Double)), bindings, choices);
    let cr = Rect::from_min_size(pos2(at.x, top + 24.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, cr, "fill", VarType::Color, bindings) { color(ui, cr, ("card-color", at.node), p.fill_mut(), theme, ColorRef::None); }
    let er = Rect::from_min_size(pos2(at.half(), top + 24.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, er, "elevation", VarType::Double, bindings) {
        if let Some(v) = number(ui, er, at.id("card-elevation"), Some(p.elevation())) { *p.elevation_mut() = v.unwrap_or(0.0).max(0.0); }
    }
    radius(ui, at, top + 71.0, p, bindings, choices, false);
}

/// Spacer Properties (09-spacer): Flex ⚙ in a 132-wide field, at least 1.
pub fn spacer(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (mut child, mut at, top) = body(ui, 67.0);
    at.node = ctx.id;
    let ui = &mut child;
    let p = &mut *ctx.props;
    label(ui, at, at.x, top + 6.0, "Flex", Some(("flex", VarType::Integer)), ctx.bindings, ctx.choices);
    let r = Rect::from_min_size(pos2(at.x, top + 25.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, r, "flex", VarType::Integer, ctx.bindings) {
        if let Some(Some(v)) = integer(ui, r, at.id("spacer-flex"), p.flex.max(1) as i64) { p.flex = v.clamp(1, 99) as _; }
    }
}

/// The Divider's and the VerticalDivider's Line Style as the original lists them (10-divider/03): the stored label
/// (« Dash Dotted » for the fourth) and the shown one.
const LINE_STYLES: [(&str, &str); 4] = [("Solid", "Solid"), ("Dotted", "Dotted"), ("Dashed", "Dashed"), ("Dash Dotted", "Dashdotted")];

/// Divider Properties / VerticalDivider Properties (10-divider, 11-verticaldivider): Line Style, Color ⚙ | Thickness
/// ⚙, Height ⚙ | Width (Optional) ⚙ (the vertical one: Width ⚙ | Height ⚙), Indent ⚙ | End-Indent ⚙.
pub fn divider(ui: &mut Ui, ctx: &mut PanelCtx) {
    let vertical = ctx.kind == crate::model::Kind::VerticalDivider;
    let (mut child, mut at, top) = body(ui, 256.0);
    at.node = ctx.id;
    let ui = &mut child;
    let (theme, choices) = (ctx.theme, ctx.choices);
    let bindings = &mut *ctx.bindings;
    let p = &mut *ctx.props;
    let (x, right) = (at.x, at.half());
    label_at(ui, x, top + 6.0, "Line Style", MUTED);
    let stored = p.spec.get("line_style").cloned().unwrap_or_else(|| "Solid".into());
    let current = LINE_STYLES.iter().position(|(s, _)| *s == stored).unwrap_or(0);
    let shown: Vec<&str> = LINE_STYLES.iter().map(|(_, l)| *l).collect();
    if let Some(i) = search_dropdown(ui, at.id("line-style"), Rect::from_min_size(pos2(x, top + 25.0), vec2(at.w, FIELD)), &shown, current) {
        if i == 0 { p.spec.remove("line_style"); } else { p.spec.insert("line_style".into(), LINE_STYLES[i].0.into()); }
    }
    // Color ⚙ | Thickness ⚙.
    label(ui, at, x, top + 68.0, "Color", Some(("color", VarType::Color)), bindings, choices);
    label(ui, at, right, top + 68.0, "Thickness", Some(("border_width", VarType::Double)), bindings, choices);
    let cr = Rect::from_min_size(pos2(x, top + 88.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, cr, "color", VarType::Color, bindings) { color(ui, cr, ("divider-color", at.node), p.color_mut(), theme, ColorRef::None); }
    let tr = Rect::from_min_size(pos2(right, top + 88.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, tr, "border_width", VarType::Double, bindings) {
        let unset_height = p.height == p.border_width() && !vertical;
        if let Some(v) = number(ui, tr, at.id("divider-thickness"), Some(p.border_width())) {
            *p.border_width_mut() = v.unwrap_or(0.0).max(0.0);
            // An unset Height follows the thickness (it reads unset as long as they are equal).
            if unset_height { p.height = p.border_width(); }
        }
    }
    // Height | Width (Optional), or the vertical one's Width | Height.
    let (height_x, width_x) = if vertical { (right, x) } else { (x, right) };
    label(ui, at, height_x, top + 131.0, "Height", Some(("height", VarType::Double)), bindings, choices);
    label(ui, at, width_x, top + 131.0, if vertical { "Width" } else { "Width (Optional)" }, Some(("line_width", VarType::Double)), bindings, choices);
    let hr = Rect::from_min_size(pos2(height_x, top + 151.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, hr, "height", VarType::Double, bindings) {
        // A Divider's Height reads empty while it is the thickness (Flutter's 16 then).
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
    // Indent ⚙ | End-Indent ⚙.
    label(ui, at, x, top + 194.0, "Indent", Some(("indent", VarType::Double)), bindings, choices);
    label(ui, at, right, top + 194.0, "End-Indent", Some(("end_indent", VarType::Double)), bindings, choices);
    for (lx, key) in [(x, "indent"), (right, "end_indent")] {
        let r = Rect::from_min_size(pos2(lx, top + 214.0), vec2(COLUMN, FIELD));
        if bound_chip(ui, r, key, VarType::Double, bindings) { continue; }
        let f = p.form_mut();
        let slot = if key == "indent" { &mut f.indent } else { &mut f.end_indent };
        if let Some(v) = number(ui, r, at.id(("divider", key)), *slot) { *slot = v.filter(|v| *v >= 0.0); }
    }
}

// ------------------------------------------------------------------------------------------------ ListView, GridView

/// Scroll Physics as the original lists them (03-row/06, 07-listview/10: Default, Bouncing, Clamping, Never
/// scrollable, Always scrollable), the Additional Properties field's values.
pub const FIELD_PHYSICS: [(&str, &str); 5] = [("Default", "Default"), ("BouncingScrollPhysics", "Bouncing"), ("ClampingScrollPhysics", "Clamping"),
    ("NeverScrollableScrollPhysics", "Never scrollable"), ("AlwaysScrollableScrollPhysics", "Always scrollable")];

type Fields = std::collections::BTreeMap<String, crate::bindings::Input>;

/// A switch on an Additional Properties field (`default` while unset); true when clicked.
fn field_switch(ui: &mut Ui, at: At, ink: f32, fields: &mut Fields, key: &str, name: &str, default: bool, tip_text: &str, variable: bool, choices: &[Choice]) -> bool {
    let mut on = fields.get(key).map(|i| i.value == "true").unwrap_or(default);
    // The field's own variable (GridView's ⚙), held as the Bindings the ⚙ button edits.
    let mut held: Bindings = fields.get(key).and_then(|i| i.variable.as_ref()).map(|b| [(key.to_string(), (**b).clone())].into_iter().collect()).unwrap_or_default();
    let key_static: &'static str = match key { "shrinkWrap" => "shrinkWrap", "primary" => "primary", "reverse" => "reverse", _ => "scrollDirection" };
    if variable {
        label_line(ui, ink, at.x, name, Some((key_static, VarType::Boolean)), tip_text, at.node, &mut held, choices);
    } else {
        label_line(ui, ink, at.x, name, None, tip_text, at.node, &mut held, choices);
    }
    let clicked = switch_at(ui, at.id(("field", key)), at.right(), ink + 4.5, &mut on);
    let variable_now = held.remove(key).map(Box::new);
    if clicked || fields.get(key).and_then(|i| i.variable.clone()) != variable_now {
        let mut input = crate::bindings::Input::literal(VarType::Boolean, if on { "true" } else { "false" });
        input.variable = variable_now;
        fields.insert(key.into(), input);
    }
    clicked
}

/// Scroll Physics' searchable list on the field "physics".
fn field_physics(ui: &mut Ui, at: At, ink: f32, fields: &mut Fields) {
    label_at(ui, at.x, ink, "Scroll Physics", MUTED);
    let current = fields.get("physics").map(|i| i.value.clone()).unwrap_or_else(|| "Default".into());
    let at_i = FIELD_PHYSICS.iter().position(|(v, _)| *v == current).unwrap_or(0);
    let names: Vec<&str> = FIELD_PHYSICS.iter().map(|(_, l)| *l).collect();
    if let Some(i) = search_dropdown(ui, at.id("physics"), Rect::from_min_size(pos2(at.x, ink + 19.0), vec2(at.w, FIELD)), &names, at_i) {
        fields.insert("physics".into(), crate::bindings::Input::literal(VarType::String, FIELD_PHYSICS[i].0));
    }
}

/// Start | End Spacing ⚙ at `ink` (the fields 19 under), each empty while unset.
fn ends(ui: &mut Ui, at: At, ink: f32, p: &mut WidgetProps, bindings: &mut Bindings, choices: &[Choice]) {
    label_line(ui, ink, at.x, "Start Spacing", Some(("start_spacing", VarType::Double)), crate::column_props::START_TIP, at.node, bindings, choices);
    label_line(ui, ink, at.half(), "End Spacing", Some(("end_spacing", VarType::Double)), crate::column_props::END_TIP, at.node, bindings, choices);
    for (key, lx) in [("start_spacing", at.x), ("end_spacing", at.half())] {
        let r = Rect::from_min_size(pos2(lx, ink + 19.0), vec2(COLUMN, FIELD));
        if bound_chip(ui, r, key, VarType::Double, bindings) { continue; }
        let lv = p.list_view_mut();
        let slot = if key == "start_spacing" { &mut lv.start_spacing } else { &mut lv.end_spacing };
        if let Some(v) = number(ui, r, at.id(key), *slot) { *slot = v.filter(|v| *v >= 0.0); }
    }
}

/// The ListView's heights: (body, the rows' offsets) for its switches and choices.
fn list_view_height(p: &WidgetProps) -> f32 {
    let lv = p.list_view();
    let component = lv.separator == crate::model::SeparatorType::Component && !lv.reorderable;
    // From the body's top: Axis, List Separator Type, then Items Spacing … or Select Component, Start | End Spacing,
    // the four switches 40 apart, Scroll Physics, Reorderable (and its Drag Handle), the rule 31 under its line.
    let spacing_rows = if component { 63.0 } else if lv.apply_to_start_end { 70.0 + 48.0 } else { 70.0 + 33.0 };
    let ends = if component || !lv.apply_to_start_end { 70.0 } else { 0.0 };
    let reorder = if lv.reorderable { 33.0 + 52.0 - 31.0 + 9.0 } else { 0.0 };
    132.0 + spacing_rows + ends + 120.0 + 33.0 + 70.0 + 31.0 + reorder
}

/// ListView Properties (07-listview): Axis, List Separator Type (Spacing: Items Spacing ⚙, Apply to Start & End;
/// Component: Select Component), Start | End Spacing ⚙, Shrink Wrap, Primary, Reverse, Start at End, Scroll Physics,
/// Reorderable (its Drag Handle). Axis horizontal or Shrink Wrap off in a Column would crash the layout: the change is
/// undone (`ctx.undone`, the toast and the page selected).
pub fn list_view(ui: &mut Ui, ctx: &mut PanelCtx) {
    let h = list_view_height(ctx.props);
    let (mut child, mut at, top) = body(ui, h);
    at.node = ctx.id;
    let ui = &mut child;
    let (choices, components) = (ctx.choices, ctx.components);
    // In a Column (or a Flex down), a horizontal axis or no shrink wrap would crash the layout (05, 14).
    let parent: String = ui.data(|d| d.get_temp(Id::new("right_panel_parent"))).unwrap_or_default();
    let in_column = matches!(parent.as_str(), "Column");
    let bindings = &mut *ctx.bindings;
    let fields = &mut *ctx.fields;
    let p = &mut *ctx.props;
    let x = at.x;
    // Axis.
    label_at(ui, x, top + 6.0, "Axis", MUTED);
    let horizontal = fields.get("scrollDirection").is_some_and(|i| i.value == "horizontal");
    if let Some(i) = search_dropdown(ui, at.id("axis"), Rect::from_min_size(pos2(x, top + 25.0), vec2(at.w, FIELD)), &["Vertical", "Horizontal"], usize::from(horizontal)) {
        if i == 1 && in_column { ctx.undone = true; }
        else { fields.insert("scrollDirection".into(), crate::bindings::Input::literal(VarType::String, if i == 1 { "horizontal" } else { "vertical" })); }
    }
    // List Separator Type.
    let r = label_at(ui, x, top + 69.0, "List Separator Type", MUTED);
    let lv_reorder = p.list_view().reorderable;
    let tip_text = if lv_reorder { "Not supported for reorderable lists." } else { "Whether to separate items with fixed spacing or with a custom component." };
    let hover = ui.interact(r, at.id("separator-label"), Sense::hover());
    tip(ui, hover.id, r, r, tip_text, 279.0, false);
    let separators = ["Spacing", "Component"];
    let current = usize::from(p.list_view().separator == crate::model::SeparatorType::Component);
    if let Some(i) = search_dropdown(ui, at.id("separator"), Rect::from_min_size(pos2(x, top + 88.0), vec2(at.w, FIELD)), &separators, current) {
        if !lv_reorder { p.list_view_mut().separator = if i == 1 { crate::model::SeparatorType::Component } else { crate::model::SeparatorType::Spacing }; }
    }
    let component = p.list_view().separator == crate::model::SeparatorType::Component && !lv_reorder;
    let mut y = top + 132.0;
    if component {
        // Select Component (13-separateur-component).
        label_at(ui, x, y, "Select Component", MUTED);
        let names: Vec<String> = components.iter().map(|(_, n)| n.clone()).collect();
        let current = components.iter().position(|(id, _)| *id == p.list_view().separator_component);
        let shown = current.map(|i| names[i].clone()).unwrap_or_else(|| "Select Component".into());
        let sr = Rect::from_min_size(pos2(x, y + 19.0), vec2(at.w, FIELD));
        let sid = at.id("separator-component");
        // The component's ◇ before its name (13-separateur-component).
        crate::text_panel::select(ui, sr, sid, DARK, &format!("     {shown}"));
        ui.painter().text(pos2(sr.left() + 17.0, sr.center().y), Align2::CENTER_CENTER, '\u{e915}'.to_string(), FontId::new(14.0, egui::FontFamily::Name("flutterflow-icons".into())), TEXT);
        if let Some(i) = crate::text_panel::list(ui, sid, sr, at.w, &names, current, 8) { p.list_view_mut().separator_component = components[i].0; }
        y += 63.0;
    } else {
        label_line(ui, y, x, "Items Spacing", Some(("spacing", VarType::Double)), crate::column_props::ITEMS_SPACING_TIP, at.node, bindings, choices);
        let r = Rect::from_min_size(pos2(x, y + 19.0), vec2(COLUMN, FIELD));
        if !bound_chip(ui, r, "spacing", VarType::Double, bindings) { optional(ui, r, at.id("spacing"), p.spacing_mut()); }
        y += 70.0;
        let mut apply = p.list_view().apply_to_start_end;
        label_line(ui, y, x, "Apply to Start & End", None, "Applies the same spacing to the start and end of the ListView.", at.node, bindings, choices);
        if switch_at(ui, at.id("apply"), at.right(), y + 4.5, &mut apply) { p.list_view_mut().apply_to_start_end = apply; }
        y += if apply { 48.0 } else { 33.0 };
    }
    if component || !p.list_view().apply_to_start_end {
        ends(ui, at, y, p, bindings, choices);
        y += 70.0;
    }
    // Shrink Wrap, Primary, Reverse, Start at End (40 apart).
    if field_switch(ui, at, y, fields, "shrinkWrap", "Shrink Wrap", true, "", false, choices) && in_column && fields.get("shrinkWrap").is_some_and(|i| i.value == "false") {
        // Off in a Column: the list would take an unbounded height.
        fields.insert("shrinkWrap".into(), crate::bindings::Input::literal(VarType::Boolean, "true"));
        ctx.undone = true;
    }
    field_switch(ui, at, y + 40.0, fields, "primary", "Primary", true, crate::column_props::PRIMARY_TIP, false, choices);
    field_switch(ui, at, y + 80.0, fields, "reverse", "Reverse", false, "", false, choices);
    let mut start_at_end = p.list_view().start_at_end;
    label_line(ui, y + 120.0, x, "Start at End", None, "", at.node, bindings, choices);
    if ctx.index_host.is_none() && switch_at(ui, at.id("start-at-end"), at.right(), y + 124.5, &mut start_at_end) { p.list_view_mut().start_at_end = start_at_end; }
    y += 153.0;
    field_physics(ui, at, y, fields);
    y += 70.0;
    // Reorderable, then its Drag Handle (09-reorderable-on).
    let mut reorderable = p.list_view().reorderable;
    let reorder_tip = if ctx.paginated { "Cannot enable reordering when infinite scrolling is enabled." } else { "Whether to allow reordering of items in the list." };
    label_line(ui, y, x, "Reorderable", None, reorder_tip, at.node, bindings, choices);
    if (!ctx.paginated || reorderable) && switch_at(ui, at.id("reorderable"), at.right(), y + 4.5, &mut reorderable) { p.list_view_mut().reorderable = reorderable; }
    if p.list_view().reorderable {
        label_at(ui, x, y + 33.0, "Drag Handle", MUTED);
        let handles: Vec<&str> = crate::model::DragHandle::ALL.iter().map(|h| h.label()).collect();
        let current = crate::model::DragHandle::ALL.iter().position(|h| *h == p.list_view().drag_handle).unwrap_or(0);
        if let Some(i) = search_dropdown(ui, at.id("drag-handle"), Rect::from_min_size(pos2(x, y + 52.0), vec2(at.w, FIELD)), &handles, current) {
            p.list_view_mut().drag_handle = crate::model::DragHandle::ALL[i];
        }
    }
}

/// GridView Properties (08-gridview): Is Horizontal ⚙, Cross Axis Count ⚙ | Cross Axis Spacing ⚙, Main Axis Spacing ⚙
/// | Child Aspect Ratio ⚙, Start | End Spacing ⚙, Shrink Wrap ⚙, Primary ⚙, Scroll Physics.
pub fn grid_view(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (mut child, mut at, top) = body(ui, 375.0);
    at.node = ctx.id;
    let ui = &mut child;
    let choices = ctx.choices;
    let bindings = &mut *ctx.bindings;
    let fields = &mut *ctx.fields;
    let p = &mut *ctx.props;
    let (x, right) = (at.x, at.half());
    // Is Horizontal ⚙ (the field "scrollDirection", its ⚙ the binding "scroll_horizontal").
    label_line(ui, top + 12.0, x, "Is Horizontal", Some(("scroll_horizontal", VarType::Boolean)), "", at.node, bindings, choices);
    let mut horizontal = fields.get("scrollDirection").is_some_and(|i| i.value == "horizontal");
    if switch_at(ui, at.id("horizontal"), at.right(), top + 16.5, &mut horizontal) {
        fields.insert("scrollDirection".into(), crate::bindings::Input::literal(VarType::String, if horizontal { "horizontal" } else { "vertical" }));
    }
    // Cross Axis Count ⚙ | Cross Axis Spacing ⚙.
    label(ui, at, x, top + 45.0, "Cross Axis Count", Some(("columns", VarType::Integer)), bindings, choices);
    label(ui, at, right, top + 45.0, "Cross Axis Spacing", Some(("spacing", VarType::Double)), bindings, choices);
    let cr = Rect::from_min_size(pos2(x, top + 64.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, cr, "columns", VarType::Integer, bindings) {
        if let Some(Some(v)) = integer(ui, cr, at.id("count"), p.columns() as i64) { *p.columns_mut() = v.max(1) as _; }
    }
    let sr = Rect::from_min_size(pos2(right, top + 64.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, sr, "spacing", VarType::Double, bindings) {
        if let Some(v) = number(ui, sr, at.id("cross-spacing"), Some(p.spacing())) { *p.spacing_mut() = v.unwrap_or(0.0).max(0.0); }
    }
    // Main Axis Spacing ⚙ | Child Aspect Ratio ⚙.
    label(ui, at, x, top + 108.0, "Main Axis Spacing", Some(("main_spacing", VarType::Double)), bindings, choices);
    label(ui, at, right, top + 108.0, "Child Aspect Ratio", Some(("aspect", VarType::Double)), bindings, choices);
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
    field_switch(ui, at, top + 241.0, fields, "shrinkWrap", "Shrink Wrap", true, "", true, choices);
    field_switch(ui, at, top + 281.0, fields, "primary", "Primary", false, crate::column_props::PRIMARY_TIP, true, choices);
    field_physics(ui, at, top + 314.0, fields);
}

/// The gradients' templates icon (02-container/05: a frame open at its top right, a dot there, two rings inside).
pub fn templates_icon(p: &egui::Painter, c: egui::Pos2, color: Color32) {
    let stroke = Stroke::new(1.3, color);
    let (l, r, t, b) = (c.x - 7.5, c.x + 7.5, c.y - 7.0, c.y + 7.0);
    p.add(egui::Shape::line(vec![pos2(c.x - 0.5, t), pos2(l + 2.0, t), pos2(l, t + 2.0), pos2(l, b - 2.0), pos2(l + 2.0, b), pos2(r - 2.0, b), pos2(r, b - 2.0), pos2(r, c.y)], stroke));
    p.circle_filled(pos2(c.x + 4.0, c.y - 4.3), 3.0, color);
    for dy in [-2.7, 2.75] { p.circle_stroke(pos2(c.x - 3.1, c.y + dy), 1.5, Stroke::new(1.1, color)); }
}

// ------------------------------------------------------------------------------------------------ TabBar

/// The two-line label beside a padding's bar (« Label\nPadding », « Tab Bar\nMargin », « Button\nMargin »), its lines
/// 19 apart, the first's capitals at `ink`.
fn two_lines(ui: &Ui, x: f32, ink: f32, text: &str) {
    for (i, line) in text.lines().enumerate() { label_at(ui, x, ink + 19.0 * i as f32, line, MUTED); }
}

/// A padding on the row at `top` (32 high): its two-line label, its bar (Independent / Uniform 69 in), copy, token
/// and reset; then 38 under the row's top the 130-high frame or the uniform slider and its value. Its height.
fn labelled_padding(ui: &mut Ui, at: At, salt: &str, top: f32, text: &str, p: &mut [f32; 4], uniform_first: bool) -> f32 {
    let id = at.id(("padding", salt));
    if uniform_first { ui.data_mut(|d| { d.get_temp_mut_or_insert_with(id.with("uniform"), || true); }); }
    two_lines(ui, at.x, top + 1.0, text);
    let bar_row = Rect::from_min_size(pos2(at.x, top + 4.0), vec2(at.w, 24.0));
    let uniform = crate::common_props::padding_bar(ui, id, bar_row, at.x + 69.0, p, &[]);
    let under = top + 38.0;
    if uniform {
        let row = Rect::from_min_size(pos2(at.x, under), vec2(at.w, FIELD));
        crate::common_props::padding_uniform(ui, id, row, p);
        // A margin of 0 reads « 0.0 » (12-tabbar/08: Tab Bar Margin).
        let editing = ui.memory(|m| m.has_focus(id.with("uniform-field").with("text")));
        if p[0] == 0.0 && !editing { ui.painter().text(pos2(row.right() - 96.0 + 11.0, row.center().y), Align2::LEFT_CENTER, "0.0", regular(13.0), TEXT); }
        38.0 + FIELD
    } else {
        crate::common_props::padding_frame(ui, id, Rect::from_min_size(pos2(at.x, under), vec2(at.w, 130.0)), p);
        38.0 + 130.0
    }
}

/// « Active Tab » above Visibility (12-tabbar/01, 17): its title, the searchable list of the tabs and « + Add Tab »,
/// the rule under it. The tab chosen, or the index of « + Add Tab ».
pub fn active_tab(ui: &mut Ui, labels: &[String], active: usize) -> Option<usize> {
    let w = ui.available_width();
    let x = ui.max_rect().left();
    let top = ui.cursor().top();
    // Its title's capitals 20 under the top, the list 46, the rule 88; the next section 21 under the rule.
    let spacing = ui.spacing().item_spacing.y;
    let (area, _) = ui.allocate_exact_size(vec2(w, 89.0 - spacing), Sense::hover());
    let area = Rect::from_min_size(area.min, vec2(w, 89.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area));
    let ui = &mut child;
    let t = title(ui, x, top + 20.0, "Active Tab");
    let hover = ui.interact(t, Id::new("active-tab-title"), Sense::hover());
    tip(ui, hover.id, t, t, "Choose which tab is currently active in the editor.", 279.0, false);
    let mut options: Vec<&str> = labels.iter().map(String::as_str).collect();
    options.push("+ Add Tab");
    let picked = search_dropdown(ui, Id::new("active-tab-list"), Rect::from_min_size(pos2(x, top + 46.0), vec2(w, FIELD)), &options, active.min(labels.len().saturating_sub(1)));
    ui.painter().hline((x - 12.0)..=(x + w + 12.0), top + 88.5, Stroke::new(1.0, crate::right::SECTION_RULE));
    picked
}

/// A label style's rows from `b` (its title's capitals): Theme Text Style, Font Family, Font Weight, Font Size ⚙, Line
/// Height ⚙ | Letter Spacing ⚙, Text Align, Shadows (« + Add Shadow »), Text Overflow Replacement, as a Text's
/// (crate::text_panel) on `p`; `keys` the variables of Font Size, Line Height and Letter Spacing. Its height from `b`
/// to the end of Text Overflow Replacement.
#[allow(clippy::too_many_arguments)]
fn label_style_rows(ui: &mut Ui, at: At, b: f32, id: u64, p: &mut WidgetProps, theme: &Theme, keys: [&'static str; 3], bindings: &mut Bindings, choices: &[Choice]) -> f32 {
    let (x, right) = (at.x, at.half());
    label_at(ui, x, b + 30.0, "Theme Text Style", MUTED);
    crate::text_panel::theme_style(ui, Rect::from_min_size(pos2(x, b + 49.0), vec2(at.w, FIELD)), id, p, theme);
    label_at(ui, x, b + 93.0, "Font Family", MUTED);
    crate::text_panel::font_family(ui, Rect::from_min_size(pos2(x, b + 112.0), vec2(at.w, FIELD)), id, p, theme);
    label_at(ui, x, b + 156.0, "Font Weight", MUTED);
    crate::text_panel::font_weight(ui, Rect::from_min_size(pos2(x, b + 175.0), vec2(at.w, FIELD)), id, p, theme);
    // Font Size ⚙ (the style's while unset).
    label_line(ui, b + 218.0, x, "Font Size", Some((keys[0], VarType::Double)), "", at.node, bindings, choices);
    let fs = Rect::from_min_size(pos2(x, b + 238.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, fs, keys[0], VarType::Double, bindings) {
        let style_size = theme.styles.iter().find(|s| s.name == *p.style()).map(|s| s.size).unwrap_or(14.0);
        let shown = if p.font_size() > 0.0 { p.font_size() } else { style_size };
        if let Some(v) = number(ui, fs, Id::new(("tab-font-size", id)), Some(shown)) { *p.font_size_mut() = v.filter(|v| *v > 0.0 && *v != style_size).unwrap_or(0.0); }
    }
    label_line(ui, b + 285.0, x, "Line Height", Some((keys[1], VarType::Double)), "", at.node, bindings, choices);
    label_line(ui, b + 285.0, right, "Letter Spacing", Some((keys[2], VarType::Double)), "", at.node, bindings, choices);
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
    label_at(ui, x, b + 349.0, "Text Align", MUTED);
    crate::text_panel::text_align(ui, Rect::from_min_size(pos2(x, b + 368.0), vec2(COLUMN, FIELD)), id, p);
    // Shadows: a card each, then « + Add Shadow ».
    ui.painter().text(pos2(x, b + 418.0 - 2.0), Align2::LEFT_TOP, "Shadows", crate::setup_kit::semibold(13.0), TEXT);
    let shadows = p.button().text_shadows.len() as f32;
    let card_h = crate::text_panel::shadow_card_height() + 9.0;
    let mut remove = None;
    for i in 0..p.button().text_shadows.len() {
        let card = Rect::from_min_size(pos2(x, b + 444.0 + i as f32 * card_h), vec2(at.w, crate::text_panel::shadow_card_height()));
        if crate::text_panel::shadow_card(ui, card, id, i, p, theme) { remove = Some(i); }
    }
    if let Some(i) = remove {
        p.button_mut().text_shadows.remove(i);
        let colors = &mut p.button_mut().text_shadow_colors;
        if i < colors.len() { colors.remove(i); }
    }
    let extra = shadows * card_h;
    let add = Rect::from_min_size(pos2(x, b + 444.0 + extra), vec2(COLUMN, FIELD));
    if crate::text_panel::outlined(ui, add, Id::new(("tab-add-shadow", id)), "Add Shadow").clicked() {
        let bt = p.button_mut();
        let n = bt.text_shadows.len();
        bt.text_shadow_colors.resize(n, ColorRef::None);
        bt.text_shadows.push([2.0, 2.0, 2.0]);
        bt.text_shadow_colors.push(ColorRef::theme("Secondary Text"));
    }
    // Text Overflow Replacement.
    label_at(ui, x, b + 488.0 + extra, "Text Overflow Replacement", MUTED);
    let or = Rect::from_min_size(pos2(x, b + 507.0 + extra), vec2(at.w, FIELD));
    let rows = ["Unspecified", "Clip", "Ellipsis (...)", "Fade", "Visible"];
    let current = p.text_overflow().map(|m| 1 + crate::model::TextOverflowMode::ALL.iter().position(|x| *x == m).unwrap_or(0)).unwrap_or(0);
    if let Some(i) = search_dropdown(ui, Id::new(("tab-overflow", id)), or, &rows, current) {
        *p.text_overflow_mut() = if i == 0 { None } else { Some(crate::model::TextOverflowMode::ALL[i - 1]) };
    }
    539.0 + extra
}

/// A sub-section's head inside a section (« Label Style », « Unselected Label Style »): its bold title, the chevron;
/// whether it is open (open at first).
fn sub_head(ui: &mut Ui, at: At, ink: f32, text: &str) -> bool {
    let id = at.id(("sub-head", text));
    let open = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(true);
    let row = Rect::from_min_max(pos2(at.x, ink - 6.0), pos2(at.right(), ink + 18.0));
    let resp = ui.interact(row, id.with("row"), Sense::click());
    title(ui, at.x, ink, text);
    let chevron = if open { icon::CHEVRON_DOWN } else { icon::CHEVRON_RIGHT };
    ui.painter().text(pos2(at.right() - 8.0, ink + 6.0), Align2::CENTER_CENTER, chevron.to_string(), lucide(14.0), if resp.hovered() { TEXT } else { MUTED });
    if resp.clicked() { ui.data_mut(|d| d.insert_temp(id, !open)); }
    open
}

/// The unselected label style as a Text's props (the rows of `label_style_rows`), and back.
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

/// Label Properties (12-tabbar/02…05, 18): Label Padding, Selected | Unselected Color ⚙, « Label Style » and its rows,
/// Custom Unselected Label Style, « Unselected Label Style » and its rows while on.
pub fn tab_label_properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    let p = &*ctx.props;
    let (open, unselected_open) = {
        let at = At { x: 0.0, w: 0.0, node: ctx.id };
        (ui.data(|d| d.get_temp::<bool>(at.id(("sub-head", "Label Style")))).unwrap_or(true),
         ui.data(|d| d.get_temp::<bool>(at.id(("sub-head", "Unselected Label Style")))).unwrap_or(true))
    };
    let card_h = crate::text_panel::shadow_card_height() + 9.0;
    let block = |n: usize| 539.0 + n as f32 * card_h;
    let custom = p.tab_bar().custom_unselected_style;
    // From the body's top: Label Style's title at 255, its rows (539 with no shadow), Custom Unselected Label Style 19
    // under them; the Unselected Label Style 39 under it and the rule 10 under its rows, or the rule 31 under the switch.
    let switch_ink = 255.0 + if open { block(p.button().text_shadows.len()) } else { 24.0 } + 19.0;
    let h = if custom { switch_ink + 39.0 + if unselected_open { block(p.tab_bar().unselected_shadows.len()) } else { 24.0 } + 10.0 } else { switch_ink + 31.0 };
    let (mut child, mut at, top) = body(ui, h);
    at.node = ctx.id;
    let ui = &mut child;
    let (theme, choices, id) = (ctx.theme, ctx.choices, ctx.id);
    let bindings = &mut *ctx.bindings;
    let p = &mut *ctx.props;
    let (x, right) = (at.x, at.half());
    // Label Padding: Independent (the frame) by default.
    let mut pad = p.tab_bar().label_padding.unwrap_or([0.0; 4]);
    let before = pad;
    labelled_padding(ui, at, "label-padding", top + 6.0, "Label\nPadding", &mut pad, false);
    if pad != before { p.tab_bar_mut().label_padding = Some(pad); }
    // Selected Color ⚙ | Unselected Color ⚙.
    label(ui, at, x, top + 185.0, "Selected Color", Some(("color", VarType::Color)), bindings, choices);
    label(ui, at, right, top + 185.0, "Unselected Color", Some(("unselected_color", VarType::Color)), bindings, choices);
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
    // « Label Style ».
    let mut y = top + 255.0;
    if sub_head(ui, at, y, "Label Style") {
        y += label_style_rows(ui, at, y, id, p, theme, ["font_size", "line_height", "letter_spacing"], bindings, choices);
    } else {
        y += 24.0;
    }
    // Custom Unselected Label Style.
    y += 19.0;
    let mut custom = p.tab_bar().custom_unselected_style;
    label_at(ui, x, y, "Custom Unselected Label Style", MUTED);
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

/// Tab Properties (12-tabbar/06, 13, 15, 16): Tab Bar Style; Indicator: Color ⚙ | Weight ⚙; Button and Toggle Button:
/// Fill Color ⚙ | Idle Fill Color ⚙, Border Color ⚙ | Idle (or Div) Border Color ⚙, Border Width ⚙ | Border Radius ⚙,
/// Elevation ⚙, and the button's Button Margin.
pub fn tab_properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    use crate::model::TabBarStyle;
    let style = ctx.props.tab_bar().style;
    let h = match style { TabBarStyle::Indicator => 130.0, TabBarStyle::Button => 498.0, TabBarStyle::ToggleButton => 318.0 };
    let (mut child, mut at, top) = body(ui, h);
    at.node = ctx.id;
    let ui = &mut child;
    let (theme, choices, id) = (ctx.theme, ctx.choices, ctx.id);
    let bindings = &mut *ctx.bindings;
    let (x, right) = (at.x, at.half());
    let r = label_at(ui, x, top + 6.0, "Tab Bar Style", MUTED);
    let hover = ui.interact(r, at.id("style-label"), Sense::hover());
    tip(ui, hover.id, r, r, "Appearance properties for the tabs that tells the user which tab is selected/unselected.", 279.0, false);
    let names: Vec<&str> = TabBarStyle::ALL.iter().map(|s| s.label()).collect();
    let current = TabBarStyle::ALL.iter().position(|s| *s == style).unwrap_or(0);
    if let Some(i) = search_dropdown(ui, at.id("tab-style"), Rect::from_min_size(pos2(x, top + 25.0), vec2(at.w, FIELD)), &names, current) {
        ctx.props.tab_bar_mut().style = TabBarStyle::ALL[i];
    }
    let t = ctx.props.tab_bar_mut();
    if style == TabBarStyle::Indicator {
        label(ui, at, x, top + 68.0, "Color", Some(("indicator_color", VarType::Color)), bindings, choices);
        label(ui, at, right, top + 68.0, "Weight", Some(("indicator_weight", VarType::Double)), bindings, choices);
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
            label(ui, at, lx, row, name, Some((key, VarType::Color)), bindings, choices);
            let r = Rect::from_min_size(pos2(lx, row + 19.0), vec2(COLUMN, FIELD));
            if bound_chip(ui, r, key, VarType::Color, bindings) { continue; }
            let slot = match key { "tab_fill_color" => &mut t.fill_color, "tab_idle_fill_color" => &mut t.idle_fill_color, "tab_border_color" => &mut t.border_color, _ => &mut t.idle_border_color };
            color(ui, r, ("tab-button-color", id, key), slot, theme, ColorRef::None);
        }
    }
    label(ui, at, x, top + 196.0, "Border Width", Some(("tab_border_width", VarType::Double)), bindings, choices);
    label(ui, at, right, top + 196.0, "Border Radius", Some(("tab_border_radius", VarType::Double)), bindings, choices);
    for (lx, key) in [(x, "tab_border_width"), (right, "tab_border_radius")] {
        let r = Rect::from_min_size(pos2(lx, top + 215.0), vec2(COLUMN, FIELD));
        if bound_chip(ui, r, key, VarType::Double, bindings) { continue; }
        let slot = if key == "tab_border_width" { &mut t.border_width } else { &mut t.border_radius };
        if let Some(v) = number(ui, r, at.id(key), Some(*slot)) { *slot = v.unwrap_or(0.0).max(0.0); }
    }
    label(ui, at, x, top + 259.0, "Elevation", Some(("tab_elevation", VarType::Double)), bindings, choices);
    let er = Rect::from_min_size(pos2(x, top + 278.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, er, "tab_elevation", VarType::Double, bindings) { optional(ui, er, at.id("tab-elevation"), &mut t.elevation); }
    if !toggle {
        let mut margin = t.button_margin;
        labelled_padding(ui, at, "button-margin", top + 320.0, "Button\nMargin", &mut margin, false);
        if margin != t.button_margin { t.button_margin = margin; }
    }
}

/// General Properties (12-tabbar/07…12): Initial Tab Index ⚙, Tab Bar Position, Tab Bar Scrollable (its Horizontal
/// Alignment while on), Tab Bar Margin (uniform), Prevent Swiping To Switch Tabs ⚙, Keep Tab State Alive.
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
    label(ui, at, x, top + 5.0, "Initial Tab Index", Some(("initial_tab_index", VarType::Integer)), bindings, choices);
    let ir = Rect::from_min_size(pos2(x, top + 24.0), vec2(COLUMN, FIELD));
    if !bound_chip(ui, ir, "initial_tab_index", VarType::Integer, bindings) {
        let shown = (t.initial_index > 0).then_some(t.initial_index as f32);
        if let Some(v) = number(ui, ir, at.id("initial-index"), shown) { t.initial_index = v.map(|v| v.round().max(0.0) as u32).unwrap_or(0); }
    }
    label_at(ui, x, top + 68.0, "Tab Bar Position", MUTED);
    if let Some(i) = search_dropdown(ui, at.id("position"), Rect::from_min_size(pos2(x, top + 87.0), vec2(at.w, FIELD)), &["Top", "Bottom"], usize::from(t.at_bottom)) { t.at_bottom = i == 1; }
    label_at(ui, x, top + 138.0, "Tab Bar Scrollable", MUTED);
    switch_at(ui, at.id("scrollable"), at.right(), top + 142.5, &mut t.scrollable);
    let mut y = top + 171.0;
    if t.scrollable {
        label_at(ui, x, y, "Tab Bar Horizontal Alignment", MUTED);
        let current = usize::from(t.alignment >= 0.0);
        if let Some(i) = search_dropdown(ui, at.id("alignment"), Rect::from_min_size(pos2(x, y + 19.0), vec2(at.w, FIELD)), &["Start", "Center"], current) {
            t.alignment = if i == 0 { -1.0 } else { 0.0 };
        }
        y += 63.0;
    }
    // Tab Bar Margin: one value for every side, its slider (08-panneau-bas).
    let mut margin = t.padding;
    labelled_padding(ui, at, "tab-bar-margin", y, "Tab Bar\nMargin", &mut margin, true);
    if margin != t.padding { t.padding = margin; }
    let mut prevent = t.prevent_swipe;
    label_line(ui, y + 89.0, x, "Prevent Swiping To Switch Tabs", Some(("prevent_swipe", VarType::Boolean)), "Whether to prevent switching tabs by swiping left or right on the content in the tab view.", at.node, bindings, choices);
    if switch_at(ui, at.id("prevent"), at.right(), y + 93.5, &mut prevent) { t.prevent_swipe = prevent; }
    label_line(ui, y + 129.0, x, "Keep Tab State Alive", None, "Whether to keep each tab's state alive when switching tabs instead of (possibly) re-generating the widget every time. This can be useful, for example, if there is an API call or Firestore Query in any of the tabs.", at.node, bindings, choices);
    switch_at(ui, at.id("keep-alive"), at.right(), y + 133.5, &mut t.keep_alive);
}

#[cfg(test)]
mod tests {
    //! The layout widgets' panels driven as the parity states drive them (widgets/flutterflow/02-container … 12-tabbar):
    //! their defaults, what their switches reveal, their values saved and read back, their effect on the export.
    use crate::model::{Kind, Node, Project};

    const PROJECT: &str = r#"{"pages":["SecondPage"],"page_title":"Page Title","folders":[{"name":"pages","pages":["HomePage"],"open":false}],"open":"SecondPage""#;

    /// The SecondPage's widget `kind` added from the palette after the gestures, and the texts drawn.
    fn play(add: &str, steps: &str) -> (crate::app::FlowApp, Vec<String>) {
        let json = format!(r#"{{"capture": "x/layout-props-test", "panel": "explorer", "project": {PROJECT}, "add": {add}}}, "steps": {steps}}}"#);
        let (app, shown) = crate::settings_parity::play_json(&json);
        (app, shown.into_iter().map(|(_, t)| t).collect())
    }

    fn added(app: &crate::app::FlowApp, kind: Kind) -> Node {
        let page = app.project.pages.iter().find(|p| p.name == "SecondPage").unwrap();
        let mut found = None;
        page.root.walk(&mut |n| if n.kind == kind && found.is_none() { found = Some(n.clone()); });
        found.unwrap_or_else(|| panic!("no {kind:?}"))
    }

    fn page_code(app: &crate::app::FlowApp) -> String {
        let page = app.project.pages.iter().find(|p| p.name == "SecondPage").unwrap();
        crate::codegen::widgets_page_file(&app.project, page).text
    }

    /// Container Properties then the Container's own sections, in the original's order; the circle trades Width and
    /// Height for Diameter and hides Border Radius, Border Sides and the limits.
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

    /// Box Shadow on reveals its colour, blur, spread and offsets, written as the original's BoxShadow; Gradient on
    /// reveals Type, Angle and the colours, written with their transition points; both saved and read back.
    #[test]
    fn box_shadow_and_gradient_reveal_their_rows_and_export() {
        let (mut app, shown) = play(r#""Container""#, r#"[{"scroll": -1179, "at": [1440, 600]}, {"click_at": [1562, 586]}]"#);
        for row in ["Shadow Color", "Blur", "Spread", "Offset X", "Offset Y", "#33000000"] { assert!(shown.iter().any(|s| s == row), "{row}: {shown:?}"); }
        let n = added(&app, Kind::Container);
        assert!(n.props.container().box_shadow);
        assert!(page_code(&app).contains("boxShadow: [BoxShadow(blurRadius: 4.0, color: Color(0x33000000), offset: Offset(0.0, 2.0))]"), "{}", page_code(&app));
        // The gradient: Primary at 0, Secondary at 1, an angle of 90.
        let id = n.id;
        let node = app.project.setup().pages.iter_mut().find(|p| p.name == "SecondPage").unwrap().root.find_mut(id).unwrap();
        *node.props.gradient_mut() = true;
        super::set_gradient_colors(&mut node.props, &super::GRADIENT_DEFAULT.map(crate::model::ColorRef::theme));
        node.props.spec.insert("gradient_stops".into(), "0,1".into());
        super::set_spec_f32(&mut node.props, "gradient_angle", Some(90.0));
        let code = page_code(&app);
        assert!(code.contains("gradient: LinearGradient(colors: [context.appColors.primary, context.appColors.secondary], stops: [0.0, 1.0], begin: AlignmentDirectional(-1.00, -0.00), end: AlignmentDirectional(1.00, 0.00))"), "{code}");
        let back: Project = serde_json::from_str(&serde_json::to_string(&app.project).unwrap()).unwrap();
        let page = back.pages.iter().find(|p| p.name == "SecondPage").unwrap();
        let p = &page.root.find(id).unwrap().props;
        assert_eq!(super::gradient_colors(p), vec![crate::model::ColorRef::theme("Primary"), crate::model::ColorRef::theme("Secondary")]);
        assert_eq!(super::spec_f32(p, "gradient_angle"), Some(90.0));
        assert!(p.container().box_shadow);
    }

    /// Implicit Animated reveals Animation Curve and Duration (ms); a network background image is cached when asked.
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

    /// A scrollable Row keeps Main Axis Size and shows Scroll Physics without Primary; its last row is Use Intrinsic
    /// Height.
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

    /// The palette's ListView: no Items Spacing, Shrink Wrap and Primary on; Shrink Wrap off in a Column would crash
    /// the layout: undone, the page selected, the warning shown.
    #[test]
    fn a_list_view_in_a_column_keeps_its_shrink_wrap() {
        let (app, _) = play(r#""ListView""#, "[]");
        let n = added(&app, Kind::ListView);
        assert_eq!(n.props.spacing(), 0.0);
        assert_eq!(n.inspector.widget_fields.get("primary").map(|i| i.value.as_str()), Some("true"));
        let (app, _) = play(r#""ListView""#, r#"[{"scroll": -3000, "at": [1440, 600]}, {"click_at": [1562, 373]}]"#);
        let n = added(&app, Kind::ListView);
        assert_ne!(n.inspector.widget_fields.get("shrinkWrap").map(|i| i.value.as_str()), Some("false"));
        assert!(app.selected.is_none(), "the page is selected");
        assert!(app.toasts.iter().any(|(t, _)| t.starts_with("Change undone") && t.ends_with("ListView could not be rendered.")), "{:?}", app.toasts);
    }

    /// The palette's GridView: 3 columns, Shrink Wrap off, Primary on, Expanded; written so.
    #[test]
    fn the_palette_grid_view_has_three_columns() {
        let (app, shown) = play(r#""GridView""#, r#"[{"scroll": -3000, "at": [1440, 600]}]"#);
        assert!(shown.iter().any(|s| s == "3"), "{shown:?}");
        let n = added(&app, Kind::GridView);
        assert_eq!((n.props.columns(), n.props.flex), (3, 1));
        let code = page_code(&app);
        assert!(code.contains("crossAxisCount: 3,") && code.contains("shrinkWrap: false,") && code.contains("primary: true,") && code.contains("Expanded("), "{code}");
    }

    /// A VerticalDivider goes in a Row only: in a Column it is refused with the original's message.
    #[test]
    fn a_vertical_divider_goes_in_a_row_only() {
        let column = Node::new(Kind::Column);
        assert_eq!(column.refusal(Kind::VerticalDivider).as_deref(), Some("VerticalDivider can only be added to Row"));
        assert_eq!(Node::new(Kind::Row).refusal(Kind::VerticalDivider), None);
        let (app, shown) = play(r#"["Row", "VerticalDivider"]"#, "[]");
        assert!(shown.iter().any(|s| s == "VerticalDivider Properties"), "{shown:?}");
        assert_eq!(added(&app, Kind::VerticalDivider).props.height, 100.0);
    }

    /// A Divider's Height reads empty while it is the thickness (Flutter's 16); Indent from a variable is written.
    #[test]
    fn the_divider_height_reads_empty_until_set() {
        let (app, shown) = play(r#""Divider""#, "[]");
        for row in ["Line Style", "Thickness", "Width (Optional)", "End-Indent", "2.0"] { assert!(shown.iter().any(|s| s == row), "{row}: {shown:?}"); }
        let n = added(&app, Kind::Divider);
        assert_eq!(n.props.height, n.props.border_width());
        assert!(!page_code(&app).contains("height:"), "{}", page_code(&app));
    }

    /// The Tab Bar's Active Tab, its sections and their rows, Custom Unselected Label Style hiding its section.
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
