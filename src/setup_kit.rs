//! Pieces shared by the PROJECT SETUP pages drawn after FlutterFlow Studio 7.2.44 (Collaboration, Firebase,
//! Languages; evidence/settings-parite-20261121/flutterflow/02-project-setup): the colours sampled on the captures,
//! the fonts (Inter, Inter SemiBold, Lucide), the tooltip under its anchor, the 30×18 switch, pills, outlined boxes,
//! checkboxes, popups and the toast in the bottom-right corner.
use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontFamily, FontId, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui};

/// Text, muted text and link colours sampled on the captures (01-collaboration/01-page-haut).
pub const TEXT: Color32 = Color32::from_rgb(0xF4, 0xF5, 0xF8);
pub const MUTED: Color32 = Color32::from_rgb(0x92, 0x9A, 0xA5);
pub const LINK: Color32 = Color32::from_rgb(0xAE, 0xA5, 0xFB);
/// The accent (buttons, the active tab's underline, a switch that is on).
pub const ACCENT: Color32 = Color32::from_rgb(0x42, 0x36, 0xE6);
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(0x4F, 0x44, 0xF0);
/// The page behind the cards, a card, its edge.
pub const PAGE: Color32 = Color32::from_rgb(0x16, 0x18, 0x1B);
pub const CARD: Color32 = Color32::from_rgb(0x15, 0x18, 0x1A);
pub const EDGE: Color32 = Color32::from_rgb(0x23, 0x27, 0x2C);
/// A field's or an outlined button's edge, a rule between rows, a pill's fill, a hovered row.
pub const FIELD_EDGE: Color32 = Color32::from_rgb(0x2D, 0x32, 0x39);
pub const RULE: Color32 = Color32::from_rgb(0x1B, 0x1E, 0x22);
pub const PILL: Color32 = Color32::from_rgb(0x22, 0x27, 0x2E);
pub const PILL_TEXT: Color32 = Color32::from_rgb(0x91, 0x9A, 0xA4);
pub const HOVER: Color32 = Color32::from_rgb(0x22, 0x26, 0x2C);
pub const SWITCH_OFF: Color32 = Color32::from_rgb(0x2D, 0x34, 0x3B);
pub const GREEN: Color32 = Color32::from_rgb(0x41, 0x91, 0x86);
pub const ORANGE: Color32 = Color32::from_rgb(0xF5, 0x9E, 0x0B);
pub const RED: Color32 = Color32::from_rgb(0xEF, 0x44, 0x44);
/// Popups and tooltips: a dark fill and a lighter edge.
pub const POPUP: Color32 = Color32::from_rgb(0x16, 0x18, 0x1B);
pub const POPUP_EDGE: Color32 = Color32::from_rgb(0x2E, 0x33, 0x3A);
pub const TIP: Color32 = Color32::from_rgb(0x0F, 0x10, 0x12);
pub const TIP_EDGE: Color32 = Color32::from_rgb(0x3A, 0x3E, 0x45);

/// Lucide 1.24 code points (the font in assets/Lucide300.ttf).
pub mod icon {
    pub const INFO: char = '\u{e0f9}';
    pub const COPY: char = '\u{e09e}';
    pub const USER_PLUS: char = '\u{e1a2}';
    pub const SEARCH: char = '\u{e151}';
    pub const SLIDERS: char = '\u{e29a}';
    pub const CHECK: char = '\u{e06c}';
    pub const X: char = '\u{e1b2}';
    pub const ARROW_UP_DOWN: char = '\u{e37d}';
    pub const ARROW_UP: char = '\u{e04a}';
    pub const ARROW_DOWN: char = '\u{e042}';
    pub const CHEVRON_DOWN: char = '\u{e06d}';
    pub const CHEVRON_RIGHT: char = '\u{e06f}';
    pub const CIRCLE_CHECK: char = '\u{e226}';
    pub const CIRCLE_ALERT: char = '\u{e077}';
    pub const LOCK: char = '\u{e10b}';
    pub const LOCK_OPEN: char = '\u{e10c}';
    pub const LANGUAGES: char = '\u{e0fe}';
    pub const GRIP_VERTICAL: char = '\u{e0eb}';
    pub const PLUS: char = '\u{e13d}';
    pub const HASH: char = '\u{e0ef}';
    pub const WAND_SPARKLES: char = '\u{e357}';
    pub const SETTINGS: char = '\u{e154}';
    pub const BUG: char = '\u{e20c}';
    pub const SHIELD_CHECK: char = '\u{e1ff}';
    pub const GAUGE: char = '\u{e1bf}';
    pub const SUN: char = '\u{e178}';
    pub const MOON: char = '\u{e11e}';
    pub const TRASH: char = '\u{e18e}';
    pub const BOOK_OPEN: char = '\u{e05f}';
    pub const PLAY: char = '\u{e13c}';
}

/// The size of the original's control texts (a select's value, a switch's label, a tab, a button): Inter at
/// 13.2 matches their widths ("Team Project" 83, "Give all FlutterFlow users Read-Only access" 274).
pub const CONTROL: f32 = 13.2;

pub fn regular(size: f32) -> FontId { FontId::proportional(size) }
pub fn semibold(size: f32) -> FontId { FontId::new(size, FontFamily::Name("storyboard-bold".into())) }
pub fn bold(size: f32) -> FontId { FontId::new(size, crate::render::bold_family()) }
pub fn lucide(size: f32) -> FontId { FontId::new(size, FontFamily::Name("lucide-light".into())) }

/// Text whose left edge is at `x` and whose line is centred on `y`; returns its rectangle.
pub fn text(ui: &Ui, x: f32, y: f32, s: &str, font: FontId, color: Color32) -> Rect {
    ui.painter().text(pos2(x, y), Align2::LEFT_CENTER, s, font, color)
}

pub fn glyph(ui: &Ui, center: Pos2, g: char, size: f32, color: Color32) -> Rect {
    ui.painter().text(center, Align2::CENTER_CENTER, g.to_string(), lucide(size), color)
}

/// Wrapped text from (x, top) in a column `width` wide, lines `line` apart; returns the bottom.
pub fn paragraph(ui: &Ui, x: f32, top: f32, width: f32, s: &str, size: f32, color: Color32, line: f32) -> f32 {
    let mut job = egui::text::LayoutJob::single_section(s.to_string(), egui::TextFormat { font_id: regular(size), color, line_height: Some(line), ..Default::default() });
    job.wrap.max_width = width;
    let galley = ui.painter().layout_job(job);
    let h = galley.size().y;
    ui.painter().galley(pos2(x, top), galley, color);
    top + h
}

/// Line count of a paragraph laid out like `paragraph`.
pub fn lines(ui: &Ui, width: f32, s: &str, size: f32) -> usize {
    let mut job = egui::text::LayoutJob::single_section(s.to_string(), egui::TextFormat { font_id: regular(size), ..Default::default() });
    job.wrap.max_width = width;
    ui.painter().layout_job(job).rows.len()
}

pub fn width(ui: &Ui, s: &str, font: FontId) -> f32 { ui.painter().layout_no_wrap(s.to_string(), font, TEXT).size().x }

/// A card: the darker fill, a 1-point edge, 10 round.
pub fn card(ui: &Ui, rect: Rect) {
    ui.painter().rect(rect, 10, CARD, Stroke::new(1.0, EDGE), StrokeKind::Inside);
}

/// The original's tooltip: centred under its anchor, 6 below it, text 13 high wrapped at 346.
pub fn tooltip_under(ui: &Ui, anchor: Rect, id: impl std::hash::Hash, tip: &str) {
    tooltip_at(ui.ctx(), pos2(anchor.center().x, anchor.bottom() + 6.0), Align2::CENTER_TOP, id, tip)
}

pub fn tooltip_at(ctx: &egui::Context, at: Pos2, align: Align2, id: impl std::hash::Hash, tip: &str) {
    let font = regular(12.5);
    let mut job = egui::text::LayoutJob::single_section(tip.to_string(), egui::TextFormat { font_id: font, color: TEXT, line_height: Some(16.0), ..Default::default() });
    job.wrap.max_width = 346.0;
    let galley = ctx.fonts_mut(|f| f.layout_job(job));
    let size = galley.size() + vec2(16.0, 12.0);
    let rect = align.anchor_size(at, size);
    let screen = ctx.content_rect();
    let rect = rect.translate(vec2((screen.right() - 6.0 - rect.right()).min(0.0) + (screen.left() + 6.0 - rect.left()).max(0.0), 0.0));
    egui::Area::new(egui::Id::new(("setup-tip", id))).order(egui::Order::Tooltip).fixed_pos(rect.min).interactable(false).show(ctx, |ui| {
        let painter = ui.painter();
        painter.rect(rect, 4, TIP, Stroke::new(1.0, TIP_EDGE), StrokeKind::Inside);
        painter.galley(rect.min + vec2(8.0, 6.0), galley, TEXT);
        ui.allocate_rect(rect, Sense::hover());
    });
}

/// A hover area that shows `tip` after the pointer rests on it.
pub fn hover_tip(ui: &Ui, response: &Response, tip: &str) {
    if response.hovered() && !tip.is_empty() { tooltip_under(ui, response.rect, response.id, tip); }
}

/// The ⓘ after a label: 13 wide, muted; its tooltip under it.
pub fn info(ui: &mut Ui, center: Pos2, id: impl std::hash::Hash, tip: &str) -> Response {
    let rect = Rect::from_center_size(center, vec2(16.0, 16.0));
    let response = ui.interact(rect, ui.id().with(("info", id)), Sense::hover());
    glyph(ui, center, icon::INFO, 13.0, MUTED);
    hover_tip(ui, &response, tip);
    response
}

/// The 30×18 switch, white knob; returns its response (clicked = toggled by the caller).
pub fn switch(ui: &mut Ui, rect: Rect, on: bool, id: impl std::hash::Hash) -> Response {
    let response = ui.interact(rect, ui.id().with(("switch", id)), Sense::click());
    paint_switch(ui, rect, on);
    response
}

pub fn paint_switch(ui: &Ui, rect: Rect, on: bool) {
    ui.painter().rect_filled(rect, rect.height() / 2.0, if on { ACCENT } else { SWITCH_OFF });
    let r = rect.height() / 2.0 - 1.5;
    let x = if on { rect.right() - rect.height() / 2.0 } else { rect.left() + rect.height() / 2.0 };
    ui.painter().circle_filled(pos2(x, rect.center().y), r, Color32::WHITE);
}

/// A switch and its label in one row (the label also toggles it); `y` is the row's centre.
pub fn switch_row(ui: &mut Ui, x: f32, y: f32, on: &mut bool, label: &str, size: f32, color: Color32) -> bool {
    let sw = Rect::from_min_size(pos2(x, y - 9.0), vec2(30.0, 18.0));
    let label_rect = text(ui, x + 40.0, y, label, regular(size), color);
    let row = sw.union(label_rect);
    let response = ui.interact(row, ui.id().with(("switch-row", label)), Sense::click());
    paint_switch(ui, sw, *on);
    if response.clicked() { *on = !*on; return true; }
    false
}

/// A rounded pill with its text centred: "Growth Plan", "Owner", the user count.
pub fn pill(ui: &Ui, center_or_left: Pos2, anchor_left: bool, s: &str, font: FontId, fill: Color32, color: Color32, height: f32, pad: f32) -> Rect {
    let galley = ui.painter().layout_no_wrap(s.to_string(), font, color);
    let size = vec2(galley.size().x + pad * 2.0, height);
    let rect = if anchor_left { Rect::from_min_size(pos2(center_or_left.x, center_or_left.y - height / 2.0), size) } else { Rect::from_center_size(center_or_left, size) };
    ui.painter().rect_filled(rect, height / 2.0, fill);
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, color);
    rect
}

/// An outlined box (a field, a select, an outlined button), 6 round.
pub fn outlined(ui: &Ui, rect: Rect, hovered: bool, edge: Color32) {
    ui.painter().rect(rect, 6, if hovered { HOVER } else { Color32::TRANSPARENT }, Stroke::new(1.0, edge), StrokeKind::Inside);
}

/// A filled accent button with an optional Lucide glyph before its label; `enabled` false dims it.
pub fn primary(ui: &mut Ui, rect: Rect, glyph_char: Option<char>, label: &str, enabled: bool, id: impl std::hash::Hash) -> Response {
    let response = ui.interact(rect, ui.id().with(("primary", id)), if enabled { Sense::click() } else { Sense::hover() });
    let fill = if !enabled { Color32::from_rgb(0x2A, 0x26, 0x79) } else if response.hovered() { ACCENT_HOVER } else { ACCENT };
    let color = if enabled { Color32::WHITE } else { Color32::from_rgb(0x8E, 0x8A, 0xC4) };
    ui.painter().rect_filled(rect, 6, fill);
    let font = semibold(CONTROL);
    let w = width(ui, label, font.clone()) + if glyph_char.is_some() { 21.0 } else { 0.0 };
    let mut x = rect.center().x - w / 2.0;
    if let Some(g) = glyph_char { glyph(ui, pos2(x + 7.0, rect.center().y), g, 13.0, color); x += 21.0; }
    text(ui, x, rect.center().y, label, font, color);
    response
}

/// An outlined button with its label centred ("Cancel").
pub fn secondary(ui: &mut Ui, rect: Rect, label: &str, id: impl std::hash::Hash) -> Response {
    let response = ui.interact(rect, ui.id().with(("secondary", id)), Sense::click());
    outlined(ui, rect, response.hovered(), FIELD_EDGE);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, semibold(CONTROL), TEXT);
    response
}

/// A 14×14 checkbox: an outlined square, or the accent with a white check.
pub fn checkbox(ui: &Ui, rect: Rect, on: bool) {
    if on {
        ui.painter().rect_filled(rect, 3, ACCENT);
        glyph(ui, rect.center(), icon::CHECK, 11.0, Color32::WHITE);
    } else {
        ui.painter().rect(rect, 3, Color32::TRANSPARENT, Stroke::new(1.0, Color32::from_rgb(0x4A, 0x50, 0x58)), StrokeKind::Inside);
    }
}

/// A popup at a fixed place above the page; `false` from `content` or a click outside closes it.
pub fn popup(ctx: &egui::Context, id: egui::Id, rect: Rect, content: impl FnOnce(&mut Ui, Rect)) -> bool {
    let mut inside = false;
    egui::Area::new(id).order(egui::Order::Foreground).fixed_pos(rect.min).show(ctx, |ui| {
        ui.set_min_size(rect.size());
        ui.painter().rect(rect, 8, POPUP, Stroke::new(1.0, POPUP_EDGE), StrokeKind::Inside);
        let response = ui.allocate_rect(rect, Sense::click());
        inside = response.hovered();
        content(ui, rect);
    });
    let clicked_elsewhere = ctx.input(|i| i.pointer.any_pressed()) && !inside;
    let escape = ctx.input(|i| i.key_pressed(egui::Key::Escape));
    !(clicked_elsewhere || escape)
}

/// A toast in the bottom-right corner of the window, a green check before its text, for three seconds.
pub fn show_toast(ctx: &egui::Context, message: &str) {
    let until = ctx.input(|i| i.time) + 3.0;
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("setup-toast"), (message.to_string(), until)));
}

pub fn toasts(ctx: &egui::Context) {
    let Some((message, until)) = ctx.data_mut(|d| d.get_temp::<(String, f64)>(egui::Id::new("setup-toast"))) else { return };
    let now = ctx.input(|i| i.time);
    if now > until { ctx.data_mut(|d| d.remove::<(String, f64)>(egui::Id::new("setup-toast"))); return; }
    ctx.request_repaint();
    let screen = ctx.content_rect();
    let rect = Rect::from_min_max(pos2(screen.right() - 376.0, screen.bottom() - 87.0), pos2(screen.right() - 17.0, screen.bottom() - 45.0));
    egui::Area::new(egui::Id::new("setup-toast-area")).order(egui::Order::Tooltip).fixed_pos(rect.min).interactable(false).show(ctx, |ui| {
        ui.painter().rect(rect, CornerRadius::same(8), POPUP, Stroke::new(1.0, Color32::from_rgb(0x3A, 0x3E, 0x45)), StrokeKind::Inside);
        glyph(ui, pos2(rect.left() + 20.0, rect.center().y), icon::CIRCLE_CHECK, 15.0, Color32::from_rgb(0x39, 0xD2, 0xC0));
        text(ui, rect.left() + 37.0, rect.center().y, &message, regular(14.0), TEXT);
        ui.allocate_rect(rect, Sense::hover());
    });
}

/// Temp data under a fixed id.
pub fn get<T: Clone + Default + Send + Sync + 'static>(ctx: &egui::Context, key: &str) -> T {
    ctx.data_mut(|d| d.get_temp::<T>(egui::Id::new(key)).unwrap_or_default())
}
pub fn set<T: Clone + Send + Sync + 'static>(ctx: &egui::Context, key: &str, value: T) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new(key), value));
}
