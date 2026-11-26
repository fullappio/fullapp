//! Pieces shared by the PROJECT SETUP pages drawn after FlutterFlow Studio 7.2.44 (Collaboration, Firebase,
//! Languages; evidence/settings-parite-20261121/flutterflow/02-project-setup): the colours sampled on the captures,
//! the fonts (Inter, Inter SemiBold, Lucide), the tooltip under its anchor, the 30×18 switch, pills, outlined boxes,
//! checkboxes, popups and the toast in the bottom-right corner.
use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontFamily, FontId, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui};

/// Text, muted text, panel, field edge, switch and tooltip colours: App Details' (src/app_details.rs), sampled on
/// the same captures; the link and the accent as the Collaboration captures show them.
pub const TEXT: Color32 = crate::app_details::TEXT;
pub const MUTED: Color32 = crate::app_details::MUTED;
pub const LINK: Color32 = Color32::from_rgb(0xAE, 0xA5, 0xFB);
pub const ACCENT: Color32 = crate::app_details::SWITCH_ON;
/// A filled button under the pointer darkens (Translate All, 16-hover-translate-all).
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(0x36, 0x2C, 0xBE);
/// The page behind the cards, a card, its edge.
pub const PAGE: Color32 = crate::app_details::PANEL;
pub const CARD: Color32 = Color32::from_rgb(0x15, 0x18, 0x1A);
pub const EDGE: Color32 = crate::app_details::CHIP_BORDER;
/// A field's or an outlined button's edge, a rule between rows, a pill's fill, a hovered row.
pub const FIELD_EDGE: Color32 = crate::app_details::FIELD_BORDER;
pub const RULE: Color32 = crate::app_details::RULE;
pub const PILL: Color32 = Color32::from_rgb(0x22, 0x27, 0x2E);
pub const PILL_TEXT: Color32 = crate::app_details::MUTED;
pub const HOVER: Color32 = crate::app_details::MENU_HIGHLIGHT;
pub const SWITCH_OFF: Color32 = crate::app_details::SWITCH_OFF;
pub const GREEN: Color32 = Color32::from_rgb(0x41, 0x91, 0x86);
pub const ORANGE: Color32 = Color32::from_rgb(0xF5, 0x9E, 0x0B);
pub const RED: Color32 = crate::app_details::ERROR_TEXT;
/// Popups and tooltips: the panel's fill and a lighter edge.
pub const POPUP: Color32 = crate::app_details::PANEL;
pub const POPUP_EDGE: Color32 = Color32::from_rgb(0x2E, 0x33, 0x3A);
pub const TIP: Color32 = crate::app_details::PANEL;
pub const TIP_EDGE: Color32 = crate::app_details::TIP_BORDER;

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

/// The original's body text (a select's value, a switch's label, a tab, a button), 13 as App Details measured it.
pub const CONTROL: f32 = crate::app_details::BODY;

pub fn regular(size: f32) -> FontId { FontId::proportional(size) }
pub fn semibold(size: f32) -> FontId { FontId::new(size, FontFamily::Name("storyboard-bold".into())) }
pub fn bold(size: f32) -> FontId { FontId::new(size, crate::render::bold_family()) }
/// The original's own Lucide (regular stroke), as App Details draws it.
pub fn lucide(size: f32) -> FontId { FontId::new(size, FontFamily::Name("widget-lucide".into())) }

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

/// The original's tooltip: centred under its anchor, 6 below it, its text wrapped at 365.
pub fn tooltip_under(ui: &Ui, anchor: Rect, id: impl std::hash::Hash, tip: &str) {
    tooltip_at(ui.ctx(), pos2(anchor.center().x, anchor.bottom() + 6.0), Align2::CENTER_TOP, id, tip)
}

pub fn tooltip_at(ctx: &egui::Context, at: Pos2, align: Align2, id: impl std::hash::Hash, tip: &str) {
    tooltip_rich(ctx, at, align, id, &[(tip, TEXT)], 365.0)
}

/// A tooltip whose text has coloured parts (its links), wrapped at `wrap`.
pub fn tooltip_rich(ctx: &egui::Context, at: Pos2, align: Align2, id: impl std::hash::Hash, parts: &[(&str, Color32)], wrap: f32) {
    let font = regular(crate::app_details::TIP);
    let mut job = egui::text::LayoutJob::default();
    for (s, c) in parts { job.append(s, 0.0, egui::TextFormat { font_id: font.clone(), color: *c, line_height: Some(16.0), ..Default::default() }); }
    job.wrap.max_width = wrap;
    let galley = ctx.fonts_mut(|f| f.layout_job(job));
    let size = galley.size() + vec2(14.0, 10.0);
    let rect = align.anchor_size(at, size);
    let screen = ctx.content_rect();
    let rect = rect.translate(vec2((screen.right() - 6.0 - rect.right()).min(0.0) + (screen.left() + 6.0 - rect.left()).max(0.0), 0.0));
    egui::Area::new(egui::Id::new(("setup-tip", id))).order(egui::Order::Tooltip).fixed_pos(rect.min).interactable(false).show(ctx, |ui| {
        let painter = ui.painter();
        painter.add(egui::epaint::Shadow { offset: [0, 2], blur: 8, spread: 0, color: Color32::from_black_alpha(90) }.as_shape(rect, 4));
        painter.rect(rect, 4, TIP, Stroke::new(1.0, TIP_EDGE), StrokeKind::Inside);
        painter.galley(rect.min + vec2(7.0, 5.0), galley, TEXT);
        ui.allocate_rect(rect, Sense::hover());
    });
}

/// A hover area that shows `tip` after the pointer rests on it.
pub fn hover_tip(ui: &Ui, response: &Response, tip: &str) {
    let since_id = response.id.with("tip-since");
    if !response.hovered() || tip.is_empty() { ui.ctx().data_mut(|d| d.remove::<f64>(since_id)); return; }
    let now = ui.input(|i| i.time);
    let since = ui.ctx().data_mut(|d| *d.get_temp_mut_or_insert_with(since_id, || now));
    if now - since < 0.5 { ui.ctx().request_repaint(); return; }
    tooltip_under(ui, response.rect, response.id, tip);
}

/// A hover area's rich tooltip at a fixed place (the run menu's info button), after the pointer rests on it.
pub fn hover_tip_at(ui: &Ui, response: &Response, at: Pos2, align: Align2, parts: &[(&str, Color32)], wrap: f32) {
    let since_id = response.id.with("tip-since");
    if !response.hovered() { ui.ctx().data_mut(|d| d.remove::<f64>(since_id)); return; }
    let now = ui.input(|i| i.time);
    let since = ui.ctx().data_mut(|d| *d.get_temp_mut_or_insert_with(since_id, || now));
    if now - since < 0.5 { ui.ctx().request_repaint(); return; }
    tooltip_rich(ui.ctx(), at, align, response.id, parts, wrap);
}

/// A hover area's rich tooltip, centred under it, after the pointer rests on it.
pub fn hover_tip_rich(ui: &Ui, response: &Response, parts: &[(&str, Color32)], wrap: f32) {
    let since_id = response.id.with("tip-since");
    if !response.hovered() { ui.ctx().data_mut(|d| d.remove::<f64>(since_id)); return; }
    let now = ui.input(|i| i.time);
    let since = ui.ctx().data_mut(|d| *d.get_temp_mut_or_insert_with(since_id, || now));
    if now - since < 0.5 { ui.ctx().request_repaint(); return; }
    tooltip_rich(ui.ctx(), pos2(response.rect.center().x, response.rect.bottom() + 6.0), Align2::CENTER_TOP, response.id, parts, wrap);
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
    switch_row_gap(ui, x, y, on, label, size, color, 40.0)
}

/// `switch_row` with the label `gap` right of the switch's left edge (42 on the Firebase page).
#[allow(clippy::too_many_arguments)]
pub fn switch_row_gap(ui: &mut Ui, x: f32, y: f32, on: &mut bool, label: &str, size: f32, color: Color32, gap: f32) -> bool {
    let sw = Rect::from_min_size(pos2(x, y - 9.0), vec2(30.0, 18.0));
    let label_rect = text(ui, x + gap, y, label, regular(size), color);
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
    primary_font(ui, rect, glyph_char, label, enabled, id, semibold(CONTROL))
}

/// `primary` with its label in another font (the Languages page's buttons are in the regular weight).
pub fn primary_font(ui: &mut Ui, rect: Rect, glyph_char: Option<char>, label: &str, enabled: bool, id: impl std::hash::Hash, font: FontId) -> Response {
    let response = ui.interact(rect, ui.id().with(("primary", id)), if enabled { Sense::click() } else { Sense::hover() });
    let fill = if !enabled { Color32::from_rgb(0x2A, 0x26, 0x79) } else if response.hovered() { ACCENT_HOVER } else { ACCENT };
    let color = if enabled { Color32::WHITE } else { Color32::from_rgb(0x8E, 0x8A, 0xC4) };
    ui.painter().rect_filled(rect, 6, fill);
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
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, regular(CONTROL), TEXT);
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
        ui.allocate_rect(rect, Sense::click());
        content(ui, rect);
    });
    inside |= ctx.input(|i| i.pointer.interact_pos()).is_some_and(|p| rect.contains(p));
    let clicked_elsewhere = ctx.input(|i| i.pointer.any_pressed()) && !inside;
    let escape = ctx.input(|i| i.key_pressed(egui::Key::Escape));
    !(clicked_elsewhere || escape)
}

/// A toast in the bottom-right corner of the window, a green check before its text, for three seconds.
pub fn show_toast(ctx: &egui::Context, message: &str) { show_toast_kind(ctx, message, false) }

/// A toast; an error's has a red ⓘ instead of the green check.
pub fn show_toast_kind(ctx: &egui::Context, message: &str, error: bool) {
    let until = ctx.input(|i| i.time) + 3.0;
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("setup-toast"), (message.to_string(), until, error)));
}

pub fn toasts(ctx: &egui::Context) {
    let Some((message, until, error)) = ctx.data_mut(|d| d.get_temp::<(String, f64, bool)>(egui::Id::new("setup-toast"))) else { return };
    let now = ctx.input(|i| i.time);
    if now > until { ctx.data_mut(|d| d.remove::<(String, f64, bool)>(egui::Id::new("setup-toast"))); return; }
    ctx.request_repaint();
    let screen = ctx.content_rect();
    // A message longer than the toast wraps (Supabase's « This instance could not be reached… », 19 between lines),
    // the toast growing upwards with its glyph on the first line.
    let one_line = ctx.fonts_mut(|f| f.layout_no_wrap(message.clone(), regular(14.0), TEXT)).size().x <= 300.0;
    let mut job = egui::text::LayoutJob::single_section(message.clone(), egui::TextFormat { font_id: regular(if one_line { 14.0 } else { 13.2 }), color: TEXT, line_height: Some(18.5), ..Default::default() });
    job.wrap.max_width = if one_line { 300.0 } else { 278.0 };
    let galley = ctx.fonts_mut(|f| f.layout_job(job));
    let lines = galley.rows.len().max(1);
    let height = if lines == 1 { 42.0 } else { galley.size().y + 30.0 };
    let rect = Rect::from_min_max(pos2(screen.right() - 376.0, screen.bottom() - 45.0 - height), pos2(screen.right() - 17.0, screen.bottom() - 45.0));
    egui::Area::new(egui::Id::new("setup-toast-area")).order(egui::Order::Tooltip).fixed_pos(rect.min).interactable(false).show(ctx, |ui| {
        ui.painter().rect(rect, CornerRadius::same(8), POPUP, Stroke::new(1.0, Color32::from_rgb(0x3A, 0x3E, 0x45)), StrokeKind::Inside);
        let first = if lines == 1 { rect.center().y } else { rect.top() + 15.0 + 9.5 };
        if error { glyph(ui, pos2(rect.left() + 20.0, first), icon::CIRCLE_ALERT, 15.0, crate::app_details::ERROR_TEXT); }
        else { glyph(ui, pos2(rect.left() + 20.0, first), icon::CIRCLE_CHECK, 15.0, Color32::from_rgb(0x39, 0xD2, 0xC0)); }
        if lines == 1 { text(ui, rect.left() + 37.0, rect.center().y, &message, regular(14.0), TEXT); }
        else { ui.painter().galley(pos2(rect.left() + 37.0, rect.top() + 15.0), galley, TEXT); }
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

/// An outlined chip ("Docs", "Tutorial") left at `x`, centred on `cy`, as App Details draws it; its rect, clicked.
pub fn chip(ui: &mut Ui, x: f32, cy: f32, glyph_char: char, label: &str, id: impl std::hash::Hash) -> (Rect, bool) {
    let galley = ui.painter().layout_no_wrap(label.to_string(), bold(11.6), TEXT);
    let rect = Rect::from_min_size(pos2(x, cy - 12.0), vec2(galley.size().x + 34.0, 24.0));
    let response = ui.interact(rect, ui.id().with(("chip", id)), Sense::click());
    ui.painter().rect(rect, 12, if response.hovered() { HOVER } else { Color32::TRANSPARENT }, Stroke::new(1.0, EDGE), StrokeKind::Inside);
    ui.painter().text(pos2(rect.left() + 14.0, cy), Align2::CENTER_CENTER, glyph_char.to_string(), lucide(11.5), TEXT);
    ui.painter().galley(pos2(rect.left() + 24.0, cy - galley.size().y / 2.0), galley, TEXT);
    if response.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    (rect, response.clicked())
}

/// A PROJECT SETUP page in the settings card, as App Details lays its own out: the card's inside scrolls, the content
/// starts 28 inside it; the title (bold 19.6) with its chips (a glyph, a label, the page they open), the subtitle under
/// it. `content` gets the card and the content's left edge, its cursor under the subtitle.
pub fn page(ui: &mut Ui, id: &str, title: &str, subtitle: &str, chips: &[(char, &str, &str)], content: impl FnOnce(&mut Ui, Rect, f32)) {
    let card = ui.ctx().data(|d| d.get_temp::<Rect>(egui::Id::new("settings_card_rect"))).unwrap_or_else(|| ui.max_rect());
    let inner = card.shrink(1.0);
    ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
        ui.set_clip_rect(inner);
        egui::ScrollArea::vertical().id_salt((id, "scroll")).auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            ui.set_width(inner.width());
            let x = inner.left() + crate::app_details::INSET;
            ui.add_space(28.5);
            let (r, _) = ui.allocate_exact_size(vec2(inner.width(), 25.0), Sense::hover());
            let t = text(ui, x, r.center().y, title, bold(crate::app_details::TITLE), TEXT);
            let mut cx = t.right() + 10.5;
            for (i, (g, label, url)) in chips.iter().enumerate() {
                let (rect, clicked) = chip(ui, cx, r.center().y, *g, label, (id, i));
                if clicked { ui.ctx().open_url(egui::OpenUrl::new_tab(*url)); }
                cx = rect.right() + 10.0;
            }
            ui.add_space(4.0);
            let (r, _) = ui.allocate_exact_size(vec2(inner.width(), 17.0), Sense::hover());
            text(ui, x, r.center().y, subtitle, regular(crate::app_details::SUBTITLE), MUTED);
            ui.set_width(inner.right() - 20.0 - x);
            content(ui, inner, x);
        });
    });
}

/// A field's frame as App Details draws it: the panel's fill, a 1-point edge; the accent (doubled inside) with the
/// focus; red with an error.
pub fn field_frame(ui: &Ui, rect: Rect, focused: bool, error: bool) {
    let p = ui.painter();
    p.rect_filled(rect, 6, PAGE);
    if error { p.rect_stroke(rect, 6, Stroke::new(1.0, crate::app_details::ERROR), StrokeKind::Inside); }
    else if focused {
        p.rect_stroke(rect, 6, Stroke::new(1.0, crate::app_details::FOCUS), StrokeKind::Inside);
        p.rect_stroke(rect.shrink(1.0), 5, Stroke::new(1.0, crate::app_details::FOCUS.gamma_multiply(0.45)), StrokeKind::Inside);
    } else { p.rect_stroke(rect, 6, Stroke::new(1.0, FIELD_EDGE), StrokeKind::Inside); }
}

/// A select's box: the value shown and a chevron; its response.
pub fn select_box(ui: &mut Ui, rect: Rect, id: impl std::hash::Hash, shown: &str) -> Response {
    let response = ui.interact(rect, ui.id().with(("select", id)), Sense::click());
    field_frame(ui, rect, false, false);
    ui.painter().with_clip_rect(rect.shrink(1.0)).text(pos2(rect.left() + 11.0, rect.center().y), Align2::LEFT_CENTER, shown, regular(CONTROL), TEXT);
    glyph(ui, pos2(rect.right() - 16.5, rect.center().y + 0.5), icon::CHEVRON_DOWN, 13.0, MUTED);
    if response.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    response
}

pub enum ListResult { Open, Picked(usize), Closed }

/// A select's list under its box: an optional search field (focused, « No matches » when nothing holds the text),
/// 32-high rows (the current one ticked, the hovered or current one lit), ten at most before it scrolls. A click
/// outside the list and its box, or Escape, closes it.
pub fn list_popup(ctx: &egui::Context, id: egui::Id, anchor: Rect, options: &[String], current: usize, query: Option<&mut String>) -> ListResult {
    list_popup_with(ctx, id, anchor, options, Some(current), query, "No matches")
}

/// A list without its own search (the box is the search, or there's none), `empty` shown when it has no row.
pub fn list_popup_plain(ctx: &egui::Context, id: egui::Id, anchor: Rect, options: &[String], current: Option<usize>, empty: &str) -> ListResult {
    list_popup_with(ctx, id, anchor, options, current, None, empty)
}

/// The list of a box whose text searches it (Add a language): the letters found in bold, the first row lit and taken
/// by Enter.
pub fn list_popup_search(ctx: &egui::Context, id: egui::Id, anchor: Rect, options: &[String], query: &str, empty: &str) -> ListResult {
    ctx.data_mut(|d| d.insert_temp(id.with("highlight"), query.trim().to_lowercase()));
    if !query.trim().is_empty() && !options.is_empty() && ctx.input(|i| i.key_pressed(egui::Key::Enter)) { return ListResult::Picked(0); }
    list_popup_with(ctx, id, anchor, options, if query.trim().is_empty() { None } else { Some(0) }, None, empty)
}

fn list_popup_with(ctx: &egui::Context, id: egui::Id, anchor: Rect, options: &[String], current: Option<usize>, query: Option<&mut String>, empty: &str) -> ListResult {
    let searching = query.is_some();
    let q = query.as_ref().map(|q| q.trim().to_lowercase()).unwrap_or_default();
    let shown: Vec<usize> = (0..options.len()).filter(|i| q.is_empty() || options[*i].to_lowercase().contains(&q)).collect();
    let rows = shown.len().clamp(1, 10) as f32;
    let head = if searching { 40.0 } else { 0.0 };
    let rect = Rect::from_min_size(pos2(anchor.left(), anchor.bottom() + 4.0), vec2(anchor.width(), head + rows * 32.0 + 10.0));
    let mut result = ListResult::Open;
    let mut query = query;
    egui::Area::new(id).order(egui::Order::Foreground).fixed_pos(rect.min).show(ctx, |ui| {
        ui.allocate_rect(rect, Sense::click());
        let p = ui.painter();
        p.add(egui::epaint::Shadow { offset: [0, 4], blur: 12, spread: 0, color: Color32::from_black_alpha(80) }.as_shape(rect, 6));
        p.rect(rect, 6, PAGE, Stroke::new(1.0, FIELD_EDGE), StrokeKind::Inside);
        if let Some(q) = query.as_deref_mut() {
            let f = Rect::from_min_size(pos2(rect.left() + 5.0, rect.top() + 5.0), vec2(rect.width() - 10.0, 32.0));
            field_frame(ui, f, true, false);
            glyph(ui, pos2(f.left() + 15.0, f.center().y), icon::SEARCH, 13.0, MUTED);
            let fid = id.with("search");
            ui.put(Rect::from_min_max(pos2(f.left() + 31.0, f.top() + 1.0), pos2(f.right() - 6.0, f.bottom() - 1.0)), egui::TextEdit::singleline(q).id(fid).frame(false)
                .vertical_align(egui::Align::Center).font(regular(CONTROL)).text_color(TEXT).hint_text(egui::RichText::new("Search").color(MUTED).font(regular(CONTROL))));
            ui.memory_mut(|m| m.request_focus(fid));
        }
        let list = Rect::from_min_max(pos2(rect.left() + 5.0, rect.top() + 5.0 + head), pos2(rect.right() - 5.0, rect.bottom() - 5.0));
        if shown.is_empty() {
            text(ui, list.left() + 8.0, list.top() + 16.0, empty, regular(CONTROL), MUTED);
            return;
        }
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(list).layout(egui::Layout::top_down(egui::Align::Min)));
        egui::ScrollArea::vertical().id_salt(id.with("scroll")).max_height(list.height()).auto_shrink([false, false]).show(&mut child, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            let hovered_any = ui.rect_contains_pointer(list);
            for i in &shown {
                let (item, r) = ui.allocate_exact_size(vec2(list.width(), 32.0), Sense::click());
                let lit = if hovered_any { r.hovered() } else { Some(*i) == current };
                if lit { ui.painter().rect_filled(item.shrink2(vec2(0.0, 1.0)), 4, HOVER); }
                let found = ui.ctx().data(|d| d.get_temp::<String>(id.with("highlight"))).filter(|q| !q.is_empty());
                match found.as_ref().and_then(|q| options[*i].to_lowercase().find(q.as_str()).map(|at| (at, q.len()))) {
                    Some((at, len)) if options[*i].is_char_boundary(at) && options[*i].is_char_boundary(at + len) => {
                        let o = &options[*i];
                        let mut job = egui::text::LayoutJob::default();
                        let fmt = |f: FontId, c: Color32| egui::TextFormat { font_id: f, color: c, ..Default::default() };
                        job.append(&o[..at], 0.0, fmt(regular(CONTROL), MUTED));
                        job.append(&o[at..at + len], 0.0, fmt(semibold(CONTROL), TEXT));
                        job.append(&o[at + len..], 0.0, fmt(regular(CONTROL), MUTED));
                        let g = ui.painter().layout_job(job);
                        ui.painter().galley(pos2(item.left() + 8.0, item.center().y - g.size().y / 2.0), g, TEXT);
                    }
                    _ => { ui.painter().text(pos2(item.left() + 8.0, item.center().y), Align2::LEFT_CENTER, &options[*i], regular(CONTROL), TEXT); }
                }
                if found.is_none() && Some(*i) == current { ui.painter().text(pos2(item.right() - 14.5, item.center().y), Align2::CENTER_CENTER, icon::CHECK.to_string(), lucide(13.0), TEXT); }
                if r.clicked() { result = ListResult::Picked(*i); }
            }
        });
    });
    if !matches!(result, ListResult::Picked(_)) {
        let pointer = ctx.input(|i| i.pointer.interact_pos());
        let outside = ctx.input(|i| i.pointer.any_pressed()) && !pointer.is_some_and(|p| rect.contains(p) || anchor.contains(p));
        if outside || ctx.input(|i| i.key_pressed(egui::Key::Escape)) { result = ListResult::Closed; }
    }
    result
}

/// A Google font for egui (the theme cards draw each theme's fonts): its family once registered from the font cache
/// (`text_engine::fonts`, downloaded in the background when missing); `None` until then.
pub fn google_font(ctx: &egui::Context, family: &str, weight: u16) -> Option<FontFamily> {
    use std::sync::{Mutex, OnceLock};
    static STATE: OnceLock<Mutex<std::collections::HashMap<String, Option<Vec<u8>>>>> = OnceLock::new();
    let name = format!("gf-{family}-{weight}");
    let registered = egui::Id::new(("setup-google-font", &name));
    // A font added now is bound from the next pass on.
    let now = ctx.cumulative_pass_nr();
    if let Some(pass) = ctx.data(|d| d.get_temp::<u64>(registered)) { return (now > pass).then(|| FontFamily::Name(name.into())); }
    let file = crate::text_engine::fonts::closest_file(crate::text_engine::fonts::google_family(family)?, weight, false);
    let state = STATE.get_or_init(Default::default);
    let mut map = state.lock().ok()?;
    let bytes = match map.get(&name) {
        Some(Some(b)) => Some(b.clone()),
        Some(None) => None,
        None => {
            let store = crate::text_engine::fonts::FontStore::default();
            match store.local_bytes(file) {
                Some(b) => { map.insert(name.clone(), Some(b.clone())); Some(b) }
                None => {
                    map.insert(name.clone(), None);
                    let (n, ctx2) = (name.clone(), ctx.clone());
                    std::thread::spawn(move || {
                        if let Ok(b) = store.bytes(file) {
                            if let Some(m) = STATE.get() { if let Ok(mut m) = m.lock() { m.insert(n, Some(b)); } }
                            ctx2.request_repaint();
                        }
                    });
                    None
                }
            }
        }
    }?;
    ctx.add_font(egui::epaint::text::FontInsert::new(&name, egui::FontData::from_owned(bytes),
        vec![egui::epaint::text::InsertFontFamily { family: FontFamily::Name(name.clone().into()), priority: egui::epaint::text::FontPriority::Highest }]));
    ctx.data_mut(|d| d.insert_temp(registered, now));
    ctx.request_repaint();
    None
}

pub mod app;

/// The PROJECT SETUP pages laid out as rows, the way app_details.rs draws App Details: Platforms, Permissions,
/// Project Dependencies, Dev Environments and Best practices (evidence/settings-parite-20261121/flutterflow/
/// 02-project-setup/04…08). App Details' own pieces and measures (`crate::app_details::*`), opened to these pages: rows
/// allocated in a page whose item spacing is zero, texts painted at a point, fields that keep their draft while focused,
/// the 30×17 switch, chips, outlined buttons, drop-downs, the label tooltip, plus the page frame (the card under
/// « settings_card_rect », the title with its Docs chip and the subtitle), bordered cards, check boxes and the toast.
pub mod flow {
    pub use crate::app_details::{
        tip, BODY, CARD_BORDER, CHIP_BORDER, ERROR, ERROR_TEXT, FIELD_BORDER, FOCUS, INSET, LUCIDE_BOOK_OPEN, LUCIDE_CHECK,
        MENU_HIGHLIGHT, MUTED, NOTE, PANEL, RULE, SUBTITLE, SWITCH_OFF, SWITCH_ON, TEXT, TIP, TIP_BORDER, TITLE, WIDE,
    };
    use egui::{pos2, vec2, Align2, Color32, FontId, Id, Key, Rect, Sense, Stroke, StrokeKind, Ui};

    /// A field's height (app_details).
    pub const FIELD: f32 = 32.0;
    /// The accent of a filled button (« Add », « Off » chosen).
    pub const ACCENT: Color32 = Color32::from_rgb(0x41, 0x36, 0xE6);
    pub const ORANGE: Color32 = Color32::from_rgb(0xF8, 0x79, 0x39);

    /// Lucide as the original draws its widget icons (regular stroke), the bold Inter: setup_kit's own.
    pub use super::{bold, lucide};
    pub fn body(size: f32) -> FontId { FontId::proportional(size) }
    pub fn semibold(size: f32) -> FontId { FontId::new(size, fullapp_kit::ui::semibold_family()) }

    pub fn on(p: &crate::model::Project, key: &str, default: bool) -> bool {
        crate::settings::get(p, key, if default { "true" } else { "false" }) == "true"
    }
    pub fn set(p: &mut crate::model::Project, key: &str, value: impl Into<String>) { p.settings.insert(key.into(), value.into()); }

    /// A row the full width of the page, `h` high; its rect.
    pub fn row(ui: &mut Ui, h: f32) -> Rect {
        let w = ui.available_width();
        ui.allocate_exact_size(vec2(w, h), Sense::hover()).0
    }
    pub fn space(ui: &mut Ui, h: f32) { ui.add_space(h); }

    pub fn text(ui: &Ui, at: egui::Pos2, align: Align2, s: &str, font: FontId, color: Color32) -> Rect {
        ui.painter().text(at, align, s, font, color)
    }
    /// A paragraph wrapped at `width`, its lines `line_height` apart, painted from `at`; its rect.
    pub fn paragraph(ui: &Ui, at: egui::Pos2, s: &str, font: FontId, color: Color32, width: f32, line_height: f32) -> Rect {
        let mut job = egui::text::LayoutJob::simple(s.to_string(), font, color, width);
        for section in &mut job.sections { section.format.line_height = Some(line_height); }
        let galley = ui.fonts_mut(|f| f.layout_job(job));
        let rect = Rect::from_min_size(at, galley.size());
        ui.painter().galley(at, galley, color);
        rect
    }
    /// The height a paragraph takes.
    pub fn paragraph_height(ui: &Ui, s: &str, font: FontId, width: f32, line_height: f32) -> f32 {
        let mut job = egui::text::LayoutJob::simple(s.to_string(), font, TEXT, width);
        for section in &mut job.sections { section.format.line_height = Some(line_height); }
        ui.fonts_mut(|f| f.layout_job(job)).size().y
    }

    #[derive(Default, Clone, Copy, PartialEq, Debug)]
    pub enum Border { #[default] Normal, Error }

    /// A field's frame: a 1-point edge, the accent edge (doubled inside) with the focus, red with an error.
    pub fn field_frame(ui: &Ui, rect: Rect, focused: bool, border: Border) {
        let p = ui.painter();
        p.rect_filled(rect, 6, PANEL);
        match (border, focused) {
            (Border::Error, _) => { p.rect_stroke(rect, 6, Stroke::new(1.0, ERROR), StrokeKind::Inside); }
            (_, true) => {
                p.rect_stroke(rect, 6, Stroke::new(1.0, FOCUS), StrokeKind::Inside);
                p.rect_stroke(rect.shrink(1.0), 5, Stroke::new(1.0, FOCUS.gamma_multiply(0.45)), StrokeKind::Inside);
            }
            _ => { p.rect_stroke(rect, 6, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside); }
        }
    }

    /// What a field's text edit did this frame.
    pub struct Edit { pub text: String, pub changed: bool, pub left: bool, pub enter: bool, pub focused: bool }

    /// The draft of a field while it has the focus (or still differs from its saved value), else `saved`.
    pub fn draft(ui: &Ui, id: Id, saved: &str) -> String {
        ui.ctx().data(|d| d.get_temp::<String>(id.with("draft"))).unwrap_or_else(|| saved.to_string())
    }

    /// A one-line field in `rect`: its text is the draft typed while it has the focus (kept in the context's memory),
    /// else `saved`; `allow` filters the characters typed. Leaving it drops the draft (the field shows the saved value).
    pub fn edit(ui: &mut Ui, rect: Rect, id: Id, saved: &str, hint: &str, allow: fn(char) -> bool, border: Border) -> Edit {
        edit_with(ui, rect, id, saved, hint, allow, border, false)
    }

    /// `edit`, multi-line when `multiline` (the field grows with its text: give it the rect `edit_height` asks for).
    #[allow(clippy::too_many_arguments)]
    pub fn edit_with(ui: &mut Ui, rect: Rect, id: Id, saved: &str, hint: &str, allow: fn(char) -> bool, border: Border, multiline: bool) -> Edit {
        let draft_id = id.with("draft");
        let mut text = ui.ctx().data(|d| d.get_temp::<String>(draft_id)).unwrap_or_else(|| saved.to_string());
        let focused_before = ui.memory(|m| m.has_focus(id));
        field_frame(ui, rect, focused_before, border);
        let te = if multiline {
            egui::TextEdit::multiline(&mut text).desired_rows(1).margin(egui::Margin { left: 10, right: 10, top: 8, bottom: 8 })
        } else {
            egui::TextEdit::singleline(&mut text).margin(egui::Margin { left: 10, right: 10, top: 0, bottom: 0 }).vertical_align(egui::Align::Center).return_key(None)
        };
        let te = te.id(id).frame(false).font(body(BODY)).text_color(TEXT).hint_text(egui::RichText::new(hint).color(MUTED).font(body(BODY)));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
        let resp = child.add_sized(rect.size(), te);
        let mut changed = false;
        if resp.changed() {
            let filtered: String = text.chars().filter(|c| allow(*c) || (multiline && *c == '\n')).collect();
            text = filtered;
            changed = true;
        }
        let focused = resp.has_focus();
        let enter = focused && ui.input(|i| i.key_pressed(Key::Enter));
        let left = resp.lost_focus();
        if left {
            ui.ctx().data_mut(|d| d.remove::<String>(draft_id));
        } else if focused || text != saved {
            ui.ctx().data_mut(|d| d.insert_temp(draft_id, text.clone()));
        }
        Edit { text, changed, left, enter, focused }
    }
    /// The height a multi-line field takes for `s` in a field `width` wide (8 above and under, 32 at least).
    pub fn edit_height(ui: &Ui, s: &str, width: f32) -> f32 {
        let h = ui.fonts_mut(|f| f.layout(s.to_string(), body(BODY), TEXT, width - 20.0)).size().y;
        (h + 16.0).max(FIELD)
    }

    /// The height of a multi-line field that wraps as Flutter does (`flutter_wrapped`), as `edit_height`.
    pub fn flutter_edit_height(ui: &Ui, s: &str, width: f32) -> f32 {
        (flutter_wrapped(ui, s, body(BODY), TEXT, width - 20.0).size().y + 16.0).max(FIELD)
    }

    /// `text` wrapped at `wrap` as Flutter wraps it (ICU, Unicode's line breaking UAX #14): a line ends only where the
    /// rules allow it — after a space, after « - » unless a digit follows (« champ-0123456789- » stays whole), after
    /// « / »… — at the last one that fits, and a word too long for a line is cut between its characters. egui would
    /// also cut before a digit and prefer a dash to a later punctuation. Each line is laid out on its own and the lines
    /// put one under the other, the text and its cursor positions unchanged (no character is added).
    pub fn flutter_wrapped(ui: &Ui, text: &str, font: FontId, color: Color32, wrap: f32) -> std::sync::Arc<egui::Galley> {
        let job = egui::text::LayoutJob::simple(text.to_string(), font.clone(), color, wrap);
        let full = ui.fonts_mut(|f| f.layout_no_wrap(text.to_string(), font.clone(), color));
        let chars: Vec<(usize, char)> = text.char_indices().collect();
        let n = chars.len();
        let glyphs = full.rows.first().map(|r| r.glyphs.as_slice()).unwrap_or_default();
        // A line break typed in the text, or a glyph that isn't one character: egui's own wrapping.
        if n == 0 || text.contains('\n') || glyphs.len() != n || !wrap.is_finite() {
            return ui.fonts_mut(|f| f.layout_job(job));
        }
        let index_of = |byte: usize| chars.partition_point(|(b, _)| *b < byte);
        let mut breaks: Vec<usize> = unicode_linebreak::linebreaks(text).map(|(b, _)| index_of(b)).filter(|&i| i > 0 && i < n).collect();
        // ICU's LB25 keeps « / » to a digit only inside a number (« 529/529 »); « videos/529 » breaks after the « / »
        // (32-videoplayer/03: « https://assets.mixkit.co/videos/ » on the first line).
        for i in 2..n {
            if chars[i - 1].1 == '/' && chars[i].1.is_ascii_digit() && !chars[i - 2].1.is_ascii_digit() && !breaks.contains(&i) { breaks.push(i); }
        }
        breaks.sort_unstable();
        // Whether the characters start..end fit (a line's trailing spaces don't count).
        let fits = |start: usize, end: usize| {
            let mut e = end;
            while e > start + 1 && chars[e - 1].1.is_whitespace() { e -= 1; }
            glyphs[e - 1].max_x() - glyphs[start].pos.x <= wrap
        };
        let mut lines = vec![];
        let mut start = 0;
        while start < n {
            if fits(start, n) { lines.push((start, n)); break; }
            let end = breaks.iter().copied().filter(|&b| b > start && fits(start, b)).last().unwrap_or_else(|| {
                let mut e = start + 1;
                while e < n && fits(start, e + 1) { e += 1; }
                e
            });
            lines.push((start, end));
            start = end;
        }
        if lines.len() == 1 { return full_with_job(&full, job); }
        let byte = |i: usize| chars.get(i).map_or(text.len(), |(b, _)| *b);
        let parts: Vec<_> = lines.iter().map(|&(s, e)| ui.fonts_mut(|f| f.layout_no_wrap(text[byte(s)..byte(e)].to_string(), font.clone(), color))).collect();
        let mut galley = egui::Galley::concat(std::sync::Arc::new(job), &parts, full.pixels_per_point);
        // The lines follow each other without a « \n » between them.
        for row in &mut galley.rows { std::sync::Arc::make_mut(&mut row.row).ends_with_newline = false; }
        std::sync::Arc::new(galley)
    }

    /// One line: the unwrapped galley under the job that asked for it.
    fn full_with_job(full: &std::sync::Arc<egui::Galley>, job: egui::text::LayoutJob) -> std::sync::Arc<egui::Galley> {
        let mut g = (**full).clone();
        g.job = std::sync::Arc::new(job);
        std::sync::Arc::new(g)
    }

    pub fn any(_: char) -> bool { true }

    /// The original's switch: a 30×17 pill, its knob 14 across.
    pub fn switch(ui: &Ui, rect: Rect, on: bool) {
        let p = ui.painter();
        p.rect_filled(rect, 8.5, if on { SWITCH_ON } else { SWITCH_OFF });
        let x = if on { rect.right() - 8.5 } else { rect.left() + 8.5 };
        p.circle_filled(pos2(x, rect.center().y), 7.0, Color32::WHITE);
    }
    /// A switch alone, its left edge at `x`, centred on `cy`; the new value when clicked.
    pub fn switch_at(ui: &mut Ui, x: f32, cy: f32, id: Id, value: bool) -> Option<bool> {
        let track = Rect::from_min_size(pos2(x, cy - 8.5), vec2(30.0, 17.0));
        switch(ui, track, value);
        let resp = ui.interact(track.expand(3.0), id, Sense::click());
        if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        resp.clicked().then_some(!value)
    }

    /// A 14×14 check box (rounded 3) at `x`, centred on `cy`, and its label 6 right of it; the new value when clicked.
    pub fn checkbox(ui: &mut Ui, x: f32, cy: f32, id: Id, label_text: &str, font: FontId, color: Color32, value: bool) -> (Rect, Option<bool>) {
        let b = Rect::from_center_size(pos2(x + 6.5, cy), vec2(13.0, 13.0));
        let p = ui.painter();
        if value {
            p.rect_filled(b, 3, ACCENT);
            p.text(b.center(), Align2::CENTER_CENTER, LUCIDE_CHECK.to_string(), lucide(10.0), Color32::WHITE);
        } else {
            p.rect_stroke(b, 3, Stroke::new(1.0, MUTED), StrokeKind::Inside);
        }
        let l = text(ui, pos2(b.right() + 6.5, cy), Align2::LEFT_CENTER, label_text, font, color);
        let hit = b.union(l).expand(2.0);
        let resp = ui.interact(hit, id, Sense::click());
        if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        (l, resp.clicked().then_some(!value))
    }

    /// An outlined chip ("Docs", "Tutorial") left at `x`, centred on `cy`; its rect and whether it was clicked.
    pub fn chip(ui: &mut Ui, x: f32, cy: f32, glyph: char, label_text: &str, id: Id) -> (Rect, bool) {
        let galley = ui.painter().layout_no_wrap(label_text.to_string(), bold(11.6), TEXT);
        let rect = Rect::from_min_size(pos2(x, cy - 12.0), vec2(galley.size().x + 34.0, 24.0));
        let resp = ui.interact(rect, id, Sense::click());
        let p = ui.painter();
        p.rect(rect, 12, if resp.hovered() { MENU_HIGHLIGHT } else { Color32::TRANSPARENT }, Stroke::new(1.0, CHIP_BORDER), StrokeKind::Inside);
        p.text(pos2(rect.left() + 14.0, cy), Align2::CENTER_CENTER, glyph.to_string(), lucide(11.5), TEXT);
        p.galley(pos2(rect.left() + 24.0, cy - galley.size().y / 2.0), galley, TEXT);
        if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        (rect, resp.clicked())
    }

    /// A pill badge (« FlutterFlow », « Staging »): muted text on a light fill, `h` high, left at `x`, centred on `cy`.
    pub fn badge(ui: &Ui, x: f32, cy: f32, label_text: &str, font: FontId, fill: Color32, color: Color32, h: f32, pad: f32) -> Rect {
        let galley = ui.painter().layout_no_wrap(label_text.to_string(), font, color);
        let rect = Rect::from_min_size(pos2(x, cy - h / 2.0), vec2(galley.size().x + 2.0 * pad, h));
        ui.painter().rect_filled(rect, h / 2.0, fill);
        ui.painter().galley(pos2(rect.left() + pad, cy - galley.size().y / 2.0), galley, color);
        rect
    }

    /// An outlined button with a Lucide glyph (none when `glyph` is '\0'), `rect`; clicked.
    pub fn button(ui: &mut Ui, rect: Rect, glyph: char, label_text: &str, id: Id) -> bool {
        button_styled(ui, rect, glyph, label_text, id, false, true)
    }
    /// A button: filled with the accent when `primary`, else outlined; dimmed and inert when not `enabled`.
    pub fn button_styled(ui: &mut Ui, rect: Rect, glyph: char, label_text: &str, id: Id, primary: bool, enabled: bool) -> bool {
        let resp = ui.interact(rect, id, if enabled { Sense::click() } else { Sense::hover() });
        let p = ui.painter();
        let hovered = enabled && resp.hovered();
        if primary {
            p.rect_filled(rect, 6, if hovered { ACCENT.gamma_multiply(0.9) } else { ACCENT });
        } else {
            p.rect(rect, 6, if hovered { MENU_HIGHLIGHT } else { Color32::TRANSPARENT }, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside);
        }
        let color = if !enabled { MUTED.gamma_multiply(0.6) } else if primary { Color32::WHITE } else { TEXT };
        let galley = p.layout_no_wrap(label_text.to_string(), body(BODY), color);
        let gw = if glyph == '\0' { 0.0 } else { 22.0 };
        let w = gw + galley.size().x;
        let x = rect.center().x - w / 2.0;
        if glyph != '\0' { p.text(pos2(x + 7.0, rect.center().y), Align2::CENTER_CENTER, glyph.to_string(), lucide(13.0), color); }
        p.galley(pos2(x + gw, rect.center().y - galley.size().y / 2.0), galley, color);
        if hovered { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        enabled && resp.clicked()
    }
    /// An icon button (a Lucide glyph in a `size` square, lit when hovered); clicked.
    pub fn icon_button(ui: &mut Ui, center: egui::Pos2, size: f32, glyph: char, glyph_size: f32, id: Id, tooltip: Option<&str>) -> bool {
        let rect = Rect::from_center_size(center, vec2(size, size));
        let resp = ui.interact(rect, id, Sense::click());
        if resp.hovered() {
            ui.painter().rect_filled(rect, 4, MENU_HIGHLIGHT);
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        ui.painter().text(center, Align2::CENTER_CENTER, glyph.to_string(), lucide(glyph_size), if resp.hovered() { TEXT } else { MUTED });
        if let Some(t) = tooltip { tip(ui, id, rect, t); }
        resp.clicked()
    }

    /// A drop-down: the box (the choice and a chevron) and, open, the list under it (the choice ticked, the hovered or
    /// chosen row lit). The index clicked.
    pub fn select(ui: &mut Ui, rect: Rect, id: Id, current: usize, options: &[&str]) -> Option<usize> {
        let open_id = id.with("open");
        let mut open = ui.ctx().data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));
        let resp = ui.interact(rect, id, Sense::click());
        field_frame(ui, rect, false, Border::Normal);
        let shown = options.get(current).copied().unwrap_or("");
        let p = ui.painter();
        p.with_clip_rect(rect.shrink(1.0)).text(pos2(rect.left() + 11.0, rect.center().y), Align2::LEFT_CENTER, shown, body(BODY), TEXT);
        p.text(pos2(rect.right() - 16.5, rect.center().y + 0.5), Align2::CENTER_CENTER, crate::app::LUCIDE_CHEVRON_DOWN.to_string(), lucide(13.0), MUTED);
        if resp.clicked() { open = !open; }
        let mut picked = None;
        if open {
            let menu = Rect::from_min_size(pos2(rect.left(), rect.bottom() + 4.0), vec2(rect.width(), options.len() as f32 * 32.0 + 10.0));
            let area = egui::Area::new(id.with("menu")).order(egui::Order::Foreground).fixed_pos(menu.min).show(ui.ctx(), |ui| {
                let (m, _) = ui.allocate_exact_size(menu.size(), Sense::click());
                let p = ui.painter();
                p.add(egui::epaint::Shadow { offset: [0, 4], blur: 12, spread: 0, color: Color32::from_black_alpha(80) }.as_shape(m, 6));
                p.rect(m, 6, PANEL, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside);
                let item_at = |i: usize| Rect::from_min_size(pos2(m.left() + 5.0, m.top() + 5.0 + i as f32 * 32.0), vec2(m.width() - 10.0, 32.0));
                let hovered_any = (0..options.len()).any(|i| ui.rect_contains_pointer(item_at(i)));
                for (i, o) in options.iter().enumerate() {
                    let item = item_at(i);
                    let r = ui.interact(item, id.with(("item", i)), Sense::click());
                    let lit = if hovered_any { r.hovered() } else { i == current };
                    if lit { ui.painter().rect_filled(item.shrink2(vec2(0.0, 1.0)), 4, MENU_HIGHLIGHT); }
                    ui.painter().text(pos2(item.left() + 8.0, item.center().y), Align2::LEFT_CENTER, *o, body(BODY), TEXT);
                    if i == current {
                        ui.painter().text(pos2(item.right() - 14.5, item.center().y), Align2::CENTER_CENTER, LUCIDE_CHECK.to_string(), lucide(13.0), TEXT);
                    }
                    if r.clicked() { picked = Some(i); }
                }
            });
            let outside = ui.input(|i| i.pointer.any_click()) && !resp.clicked() && !area.response.rect.contains(ui.input(|i| i.pointer.interact_pos().unwrap_or_default()));
            if picked.is_some() || outside || ui.input(|i| i.key_pressed(Key::Escape)) { open = false; }
        }
        ui.ctx().data_mut(|d| d.insert_temp(open_id, open));
        picked
    }

    /// A bordered card (the original's: 1-point edge, corners 10) from `top` down `h`, between `left` and `right`.
    pub fn card_frame(ui: &Ui, rect: Rect) {
        ui.painter().rect(rect, 10, Color32::TRANSPARENT, Stroke::new(1.0, CARD_BORDER), StrokeKind::Inside);
    }

    /// Allocates a card `h` high (a row of the page from `left` to `right`) and draws its frame; its rect.
    pub fn card(ui: &mut Ui, left: f32, right: f32, h: f32) -> Rect {
        let r = row(ui, h);
        let rect = Rect::from_min_max(pos2(left, r.top()), pos2(right, r.bottom()));
        card_frame(ui, rect);
        rect
    }

    /// The page: a scroll area in the card stored under `settings_card_rect` (the right panel), its content laid out
    /// with no item spacing; `content` gets the card's inner rect and the content's left edge (409).
    pub fn page(ui: &mut Ui, salt: &str, content: impl FnOnce(&mut Ui, Rect, f32)) {
        let card = ui.ctx().data(|d| d.get_temp::<Rect>(Id::new("settings_card_rect"))).unwrap_or_else(|| ui.max_rect());
        let inner = card.shrink(1.0);
        ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
            ui.set_clip_rect(inner);
            egui::ScrollArea::vertical().id_salt(salt).auto_shrink([false, false]).show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                ui.set_width(inner.width());
                let x = inner.left() + INSET;
                content(ui, inner, x);
            });
        });
    }

    /// The header: the title (bold 19.6) and its Docs chip when `docs` is set, centred 41.5 under the card's top, the
    /// subtitle (14, muted, wrapped at the widest row) under it. Leaves the cursor 19.5 under the subtitle's row.
    pub fn header(ui: &mut Ui, x: f32, title: &str, docs: Option<&str>, subtitle: &str) {
        space(ui, 28.5);
        let r = row(ui, 25.0);
        let t = text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, title, bold(TITLE), TEXT);
        if let Some(url) = docs {
            let (_, clicked) = chip(ui, t.right() + 10.5, r.center().y, LUCIDE_BOOK_OPEN, "Docs", Id::new(("page-docs", title)));
            if clicked { ui.ctx().open_url(egui::OpenUrl::new_tab(url)); }
        }
        space(ui, 4.0);
        let h = paragraph_height(ui, subtitle, body(SUBTITLE), WIDE, 20.0).max(17.0);
        let r = row(ui, h);
        if h > 17.0 {
            paragraph(ui, pos2(x, r.top() - 1.5), subtitle, body(SUBTITLE), MUTED, WIDE, 20.0);
        } else {
            text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, subtitle, body(SUBTITLE), MUTED);
        }
    }

    /// A toast at the bottom right of the window (the original's: dark, a 1-point edge, a check), shown 3 seconds after
    /// `show_toast`.
    pub fn show_toast(ctx: &egui::Context, message: &str) {
        let now = ctx.input(|i| i.time);
        ctx.data_mut(|d| d.insert_temp(Id::new("page-kit-toast"), (message.to_string(), now)));
    }
    pub fn draw_toast(ctx: &egui::Context) {
        let Some((message, since)) = ctx.data(|d| d.get_temp::<(String, f64)>(Id::new("page-kit-toast"))) else { return };
        let now = ctx.input(|i| i.time);
        if now - since > 3.0 { ctx.data_mut(|d| d.remove::<(String, f64)>(Id::new("page-kit-toast"))); return; }
        ctx.request_repaint();
        let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, Id::new("page-kit-toast-layer")));
        let galley = painter.layout_no_wrap(message, body(BODY), TEXT);
        let screen = ctx.content_rect();
        let size = vec2(galley.size().x + 52.0, 44.0);
        let rect = Rect::from_min_size(pos2(screen.right() - size.x - 24.0, screen.bottom() - size.y - 44.0), size);
        painter.add(egui::epaint::Shadow { offset: [0, 4], blur: 12, spread: 0, color: Color32::from_black_alpha(90) }.as_shape(rect, 8));
        painter.rect(rect, 8, PANEL, Stroke::new(1.0, TIP_BORDER), StrokeKind::Inside);
        painter.text(pos2(rect.left() + 20.0, rect.center().y), Align2::CENTER_CENTER, crate::app::LUCIDE_CIRCLE_CHECK.to_string(), lucide(14.0), crate::app::GREEN);
        painter.galley(pos2(rect.left() + 36.0, rect.center().y - galley.size().y / 2.0), galley, TEXT);
    }

    // -------------------------------------------------------------------------------------------- INTEGRATIONS
    // The pieces of the INTEGRATIONS pages (evidence/settings-parite-20261121/flutterflow/06-integrations): the
    // header with its Tutorial and Docs chips, the « Enable … » switch, the folding cards, the tabs, the fields with
    // their « × » and eye, the tooltip under its target, the warning banner, the status pill and the dialog frame.

    /// Lucide 1.24 glyphs these pages draw.
    pub mod glyph {
        pub const EYE: char = '\u{e0ba}';
        pub const EYE_OFF: char = '\u{e0bb}';
        pub const DOWNLOAD: char = '\u{e0b2}';
        pub const UPLOAD: char = '\u{e19e}';
        pub const INFO: char = '\u{e0f9}';
        pub const TYPE: char = '\u{e198}';
        pub const LOCK: char = '\u{e10b}';
        pub const CIRCLE_HELP: char = '\u{e082}';
        pub const PERCENT: char = '\u{e132}';
        pub const TOGGLE_LEFT: char = '\u{e18b}';
        pub const GRIP_VERTICAL: char = '\u{e0eb}';
        pub const PLUS: char = '\u{e13d}';
        pub const PENCIL: char = '\u{e1f9}';
        pub const ELLIPSIS_VERTICAL: char = '\u{e0b7}';
        pub const TRASH: char = '\u{e18e}';
        pub const TRIANGLE_ALERT: char = '\u{e193}';
        pub const CIRCLE_ALERT: char = '\u{e077}';
        pub const ROCKET: char = '\u{e286}';
        pub const DATABASE: char = '\u{e0ad}';
        pub const PLAY: char = '\u{e13c}';
        pub const BOOK_OPEN: char = '\u{e05f}';
        pub const X: char = '\u{e1b2}';
        pub const ZAP: char = '\u{e1b4}';
        pub const COPY: char = '\u{e09e}';
        pub const SEARCH: char = '\u{e151}';
        pub const CHEVRON_DOWN: char = '\u{e06d}';
        pub const CHEVRON_RIGHT: char = '\u{e06f}';
        pub const LOADER: char = '\u{e10a}';
        pub const CHECK: char = '\u{e06c}';
        pub const VARIABLE: char = '\u{e473}';
    }

    /// The orange of the « Set from variable » button and of a value bound to a variable (sampled #DD976D).
    pub const VARIABLE_ORANGE: Color32 = Color32::from_rgb(0xDD, 0x97, 0x6D);
    /// A disabled filled button (« Get schema », « Connect » with nothing to connect): its fill and its text.
    pub const ACCENT_DISABLED: Color32 = Color32::from_rgb(0x2A, 0x26, 0x78);
    pub const ACCENT_DISABLED_TEXT: Color32 = Color32::from_rgb(0x80, 0x81, 0x84);
    /// The warning banner's amber (its edge, glyph and link) and fill; the error box's red edge and fill.
    pub const AMBER: Color32 = Color32::from_rgb(0xF5, 0x9E, 0x0B);
    pub const AMBER_FILL: Color32 = Color32::from_rgb(0x21, 0x1E, 0x1A);
    pub const AMBER_EDGE: Color32 = Color32::from_rgb(0x52, 0x39, 0x17);
    pub const RED_FILL: Color32 = Color32::from_rgb(0x24, 0x1D, 0x20);
    pub const RED_EDGE: Color32 = Color32::from_rgb(0x4B, 0x2C, 0x2C);

    /// The tooltip under its target, centred on it, 8 under it, its text wrapped at 279 (the integrations' ⓘ and
    /// buttons). Shown once the pointer rests half a second.
    pub fn tip_below(ui: &Ui, id: Id, target: Rect, tip_text: &str) {
        tip_below_wrap(ui, id, target, tip_text, 279.0)
    }

    pub fn tip_below_wrap(ui: &Ui, id: Id, target: Rect, tip_text: &str, wrap: f32) {
        let hovered = ui.rect_contains_pointer(target) && ui.ctx().dragged_id().is_none();
        let since_id = id.with("tip-since");
        let now = ui.input(|i| i.time);
        if !hovered || tip_text.is_empty() { ui.ctx().data_mut(|d| d.remove::<f64>(since_id)); return; }
        let since = ui.ctx().data_mut(|d| *d.get_temp_mut_or_insert_with(since_id, || now));
        if now - since < 0.5 { ui.ctx().request_repaint(); return; }
        let mut job = egui::text::LayoutJob::simple(tip_text.to_string(), body(TIP), TEXT, wrap);
        for s in &mut job.sections { s.format.line_height = Some(16.0); }
        let galley = ui.fonts_mut(|f| f.layout_job(job));
        let size = vec2(galley.size().x + 14.0, galley.size().y + 10.0);
        let screen = ui.ctx().content_rect();
        let x = (target.center().x - size.x / 2.0).clamp(screen.left() + 4.0, screen.right() - size.x - 4.0);
        let mut y = target.bottom() + 8.0;
        if y + size.y > screen.bottom() - 4.0 { y = target.top() - 8.0 - size.y; }
        let rect = Rect::from_min_size(pos2(x.round(), y.round()), size);
        let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, id.with("tip")));
        painter.add(egui::epaint::Shadow { offset: [0, 2], blur: 8, spread: 0, color: Color32::from_black_alpha(90) }.as_shape(rect, 4));
        painter.rect(rect, 4, PANEL, Stroke::new(1.0, TIP_BORDER), StrokeKind::Inside);
        painter.galley(rect.min + vec2(7.0, 5.0), galley, TEXT);
    }

    /// The header of an integration: the title (bold 19.6) and its chips (« Tutorial », « Docs »: a glyph, a label,
    /// the page they open), the subtitle under it (14, muted; a part given as a link is drawn in the link colour and
    /// opens its page). Leaves the cursor under the subtitle's row (the page's y 124).
    pub fn header_chips(ui: &mut Ui, x: f32, title: &str, chips: &[(char, &str, &str)], subtitle: &[(&str, Option<&str>)]) {
        space(ui, 28.5);
        let r = row(ui, 25.0);
        let t = text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, title, bold(TITLE), TEXT);
        let mut cx = t.right() + 10.5;
        for (g, label_text, url) in chips {
            let (rect, clicked) = chip(ui, cx, r.center().y, *g, label_text, Id::new(("integration-chip", title, *label_text)));
            if clicked { ui.ctx().open_url(egui::OpenUrl::new_tab(*url)); }
            cx = rect.right() + 10.0;
        }
        space(ui, 4.0);
        let r = row(ui, 17.0);
        let mut at = x;
        for (part, link) in subtitle {
            let color = if link.is_some() { super::LINK_BLUE } else { MUTED };
            let rect = text(ui, pos2(at, r.center().y), Align2::LEFT_CENTER, part, body(SUBTITLE), color);
            if let Some(url) = link {
                let resp = ui.interact(rect, Id::new(("integration-subtitle-link", *part)), Sense::click());
                if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
                if resp.clicked() { ui.ctx().open_url(egui::OpenUrl::new_tab(*url)); }
            }
            at = rect.right();
        }
    }

    /// A switch and its label (`gap` right of the switch's left edge, 13 muted), centred on `cy`; the new value when
    /// the switch or its label is clicked. The row's rect.
    pub fn switch_label(ui: &mut Ui, x: f32, cy: f32, id: Id, label_text: &str, value: bool, gap: f32) -> (Rect, Option<bool>) {
        let track = Rect::from_min_size(pos2(x, cy - 8.5), vec2(30.0, 17.0));
        switch(ui, track, value);
        let l = text(ui, pos2(x + gap, cy), Align2::LEFT_CENTER, label_text, body(BODY), MUTED);
        let hit = track.union(l).expand2(vec2(2.0, 4.0));
        let resp = ui.interact(hit, id, Sense::click());
        if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        (l, resp.clicked().then_some(!value))
    }

    /// Brings the cursor down to `y`.
    pub fn goto(ui: &mut Ui, y: f32) {
        let c = ui.cursor().top();
        if y > c { ui.add_space(y - c); }
    }

    /// A card that folds (its open state kept in memory under `id`, open by default): its frame from the cursor
    /// (1-point edge, corners 10) between `x` and `right`, its bold 13.6 title 24 inside centred 26.5 under the top
    /// with the chevron after it (white while hovered; a click on either folds the card), its description (13,
    /// muted) centred 50 under the top. Open, `content` gets the card's top and leaves the cursor at its bottom;
    /// folded, the card is 51 high. Whether it is open.
    pub fn fold_card(ui: &mut Ui, id: Id, x: f32, right: f32, title: &str, description: Option<&str>, content: impl FnOnce(&mut Ui, f32)) -> bool {
        let mut open = ui.ctx().data(|d| d.get_temp::<bool>(id).unwrap_or(true));
        let top = ui.cursor().top();
        let cy = top + 26.5;
        let t = text(ui, pos2(x + 24.0, cy), Align2::LEFT_CENTER, title, bold(13.6), TEXT);
        let chevron_at = pos2(t.right() + 13.5, cy + 0.5);
        let hit = Rect::from_min_max(t.min, pos2(chevron_at.x + 7.0, t.max.y)).expand(3.0);
        let resp = ui.interact(hit, id.with("fold"), Sense::click());
        let g = if open { glyph::CHEVRON_DOWN } else { glyph::CHEVRON_RIGHT };
        text(ui, chevron_at, Align2::CENTER_CENTER, &g.to_string(), lucide(13.0), if resp.hovered() { TEXT } else { MUTED });
        if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        if resp.clicked() { open = !open; ui.ctx().data_mut(|d| d.insert_temp(id, open)); }
        if open {
            if let Some(d) = description { text(ui, pos2(x + 24.0, top + 50.0), Align2::LEFT_CENTER, d, body(BODY), MUTED); }
            content(ui, top);
        } else {
            goto(ui, top + 51.0);
        }
        let bottom = ui.cursor().top();
        ui.painter().rect_stroke(Rect::from_min_max(pos2(x, top), pos2(right, bottom)), 10, Stroke::new(1.0, CARD_BORDER), StrokeKind::Inside);
        open
    }

    /// A section that folds without a frame (« Deployment Status »): a rule across the page's card at the cursor,
    /// the bold 14.9 title at `x`, centred 22 under the rule, and its chevron. Whether it is open.
    pub fn fold_section(ui: &mut Ui, id: Id, card: Rect, x: f32, title: &str) -> (bool, f32) {
        let mut open = ui.ctx().data(|d| d.get_temp::<bool>(id).unwrap_or(true));
        let top = ui.cursor().top();
        ui.painter().with_clip_rect(card).hline(card.x_range(), top, Stroke::new(1.0, RULE));
        let cy = top + 22.5;
        let t = text(ui, pos2(x, cy), Align2::LEFT_CENTER, title, bold(14.2), TEXT);
        let chevron_at = pos2(t.right() + 13.0, cy + 0.5);
        let hit = Rect::from_min_max(t.min, pos2(chevron_at.x + 7.0, t.max.y)).expand(3.0);
        let resp = ui.interact(hit, id.with("fold"), Sense::click());
        let g = if open { glyph::CHEVRON_DOWN } else { glyph::CHEVRON_RIGHT };
        text(ui, chevron_at, Align2::CENTER_CENTER, &g.to_string(), lucide(13.0), if resp.hovered() { TEXT } else { MUTED });
        if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        if resp.clicked() { open = !open; ui.ctx().data_mut(|d| d.insert_temp(id, open)); }
        (open, top)
    }

    /// Tabs on one row centred on `cy`, each left at its own x: the chosen one in white semibold underlined (2
    /// points of the accent, its text's width, 24 under the row's centre), the others muted (white while hovered).
    /// The tab clicked.
    pub fn tabs(ui: &mut Ui, cy: f32, id: Id, labels: &[(f32, &str)], chosen: usize) -> Option<usize> {
        let mut clicked = None;
        for (i, (at, l)) in labels.iter().enumerate() {
            let at = *at;
            let font = if i == chosen { semibold(BODY) } else { body(BODY) };
            let w = ui.fonts_mut(|f| f.layout_no_wrap(l.to_string(), font.clone(), TEXT)).size().x;
            let hit = Rect::from_min_max(pos2(at - 6.0, cy - 16.0), pos2(at + w + 6.0, cy + 24.0));
            let resp = ui.interact(hit, id.with(i), Sense::click());
            let color = if i == chosen || resp.hovered() { TEXT } else { MUTED };
            text(ui, pos2(at, cy), Align2::LEFT_CENTER, l, font, color);
            if i == chosen { ui.painter().rect_filled(Rect::from_min_max(pos2(at - 0.5, cy + 23.0), pos2(at + w + 0.5, cy + 25.0)), 1, SWITCH_ON); }
            if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
            if resp.clicked() && i != chosen { clicked = Some(i); }
        }
        clicked
    }

    /// A field's buttons on its right: « × » that empties it while it holds text, the eye of a secret.
    #[derive(Clone, Copy, Default, PartialEq)]
    pub struct FieldOptions { pub clear: bool, pub secret: bool, pub filled: bool, pub clear_always: bool, pub multiline: bool, pub secret_eye_always: bool }

    /// What a field did this frame.
    pub struct FieldEdit { pub text: String, pub changed: bool, pub focused: bool, pub left: bool }

    /// A one-line field: the draft typed while it has the focus (else `saved`), the hint (muted) when empty, the
    /// « × » that empties it (a click there doesn't focus it), a secret's dots and its eye (shown: the eye struck
    /// through; the choice kept under the field's id). `allow` filters the characters typed.
    #[allow(clippy::too_many_arguments)]
    pub fn field_with(ui: &mut Ui, rect: Rect, id: Id, saved: &str, hint: &str, allow: fn(char) -> bool, border: Border, opts: FieldOptions) -> FieldEdit {
        let draft_id = id.with("draft");
        let mut value = ui.ctx().data(|d| d.get_temp::<String>(draft_id)).unwrap_or_else(|| saved.to_string());
        let focused_before = ui.memory(|m| m.has_focus(id));
        field_frame(ui, rect, focused_before, border);
        if opts.filled { ui.painter().rect_filled(rect.shrink(1.0), 5, Color32::from_rgb(0x12, 0x14, 0x15)); }
        let shown_id = id.with("shown");
        let mut shown = ui.ctx().data(|d| d.get_temp::<bool>(shown_id).unwrap_or(false));
        let mut right = rect.right();
        let mut cleared = false;
        if opts.secret && (opts.secret_eye_always || shown || !value.is_empty()) {
            let at = pos2(rect.right() - 17.5, rect.center().y);
            let r = Rect::from_center_size(at, vec2(20.0, 20.0));
            let resp = ui.interact(r, id.with("eye"), Sense::click());
            if resp.hovered() {
                ui.painter().rect_filled(r, 4, MENU_HIGHLIGHT);
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let g = if shown { glyph::EYE_OFF } else { glyph::EYE };
            text(ui, at, Align2::CENTER_CENTER, &g.to_string(), lucide(12.5), if resp.hovered() { TEXT } else { MUTED });
            if resp.clicked() { shown = !shown; ui.ctx().data_mut(|d| d.insert_temp(shown_id, shown)); }
            right = rect.right() - 30.0;
        } else if opts.secret {
            right = rect.right() - 30.0;
        } else if opts.clear && (opts.clear_always || !value.is_empty()) {
            let at = pos2(rect.right() - 17.5, rect.center().y);
            let r = Rect::from_center_size(at, vec2(20.0, 20.0));
            let resp = ui.interact(r, id.with("clear"), Sense::click());
            if resp.hovered() {
                ui.painter().rect_filled(r, 4, MENU_HIGHLIGHT);
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            text(ui, at, Align2::CENTER_CENTER, &glyph::X.to_string(), lucide(12.5), if resp.hovered() { TEXT } else { MUTED });
            if resp.clicked() { value.clear(); cleared = true; }
            right = rect.right() - 30.0;
        }
        let edit_rect = Rect::from_min_max(rect.min, pos2(right, rect.bottom()));
        // A long value wraps as Flutter wraps it (Google Maps' keys: `flutter_wrapped`).
        let mut flutter_layouter = |ui: &Ui, buf: &dyn egui::TextBuffer, wrap: f32| flutter_wrapped(ui, buf.as_str(), body(BODY), TEXT, wrap);
        // A long value wraps (Google Maps' keys): the field is as high as the caller made it (`edit_height`).
        let te = if opts.multiline {
            egui::TextEdit::multiline(&mut value).desired_rows(1).desired_width(edit_rect.width() - 14.0)
                .margin(egui::Margin { left: 10, right: 4, top: 8, bottom: 8 })
                .layouter(&mut flutter_layouter)
        } else {
            // A filled field (GitHub's) sets its text 3 further in.
            egui::TextEdit::singleline(&mut value).margin(egui::Margin { left: if opts.filled { 13 } else { 10 }, right: 4, top: 0, bottom: 0 }).vertical_align(egui::Align::Center)
        };
        let te = te.id(id).frame(false).font(body(BODY)).text_color(TEXT)
            .password(opts.secret && !shown)
            .hint_text(egui::RichText::new(hint).color(MUTED).font(body(BODY)))
            .return_key(None);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(edit_rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
        let resp = child.add_sized(edit_rect.size(), te);
        let mut changed = cleared;
        if resp.changed() {
            value = value.chars().filter(|c| allow(*c) && *c != '\n').collect();
            changed = true;
        }
        let focused = resp.has_focus();
        let enter = focused && ui.input(|i| i.key_pressed(Key::Enter));
        let was_id = id.with("was-focused");
        let was = ui.ctx().data(|d| d.get_temp::<bool>(was_id).unwrap_or(false));
        let left = resp.lost_focus() || (was && !focused) || enter;
        if left {
            ui.ctx().data_mut(|d| d.remove::<String>(draft_id));
            if enter { ui.memory_mut(|m| m.surrender_focus(id)); }
        } else if focused {
            ui.ctx().data_mut(|d| d.insert_temp(draft_id, value.clone()));
        }
        ui.ctx().data_mut(|d| d.insert_temp(was_id, focused && !enter));
        FieldEdit { text: value, changed, focused, left }
    }

    /// A setting kept in a field (saved as it is typed; `allow` filters the characters typed).
    pub fn setting_field(p: &mut crate::model::Project, ui: &mut Ui, rect: Rect, key: &str, hint: &str, allow: fn(char) -> bool, opts: FieldOptions) -> FieldEdit {
        let saved = crate::settings::get(p, key, "");
        let e = field_with(ui, rect, Id::new(("integration-field", key)), &saved, hint, allow, Border::Normal, opts);
        if e.changed { set(p, key, e.text.clone()); }
        e
    }

    /// A muted label over a field, centred on `cy`, its ⓘ (13, its tooltip under it) `info_gap` after it; the
    /// label's rect and the ⓘ's.
    pub fn label_info(ui: &Ui, x: f32, cy: f32, s: &str, tooltip: Option<&str>) -> (Rect, Option<Rect>) {
        let l = text(ui, pos2(x, cy), Align2::LEFT_CENTER, s, body(BODY), MUTED);
        let Some(t) = tooltip else { return (l, None) };
        let at = pos2(l.right() + 13.0, cy + 0.5);
        let r = Rect::from_center_size(at, vec2(14.0, 14.0));
        text(ui, at, Align2::CENTER_CENTER, &glyph::INFO.to_string(), lucide(12.5), MUTED);
        tip_below(ui, Id::new(("integration-info", s)), r, t);
        (l, Some(r))
    }

    /// A filled button (the accent, white text) with a Lucide glyph before its label, `rect`; dimmed and inert when
    /// not `enabled` (its tooltip, if any, still shows). Clicked.
    pub fn accent_button(ui: &mut Ui, rect: Rect, g: char, label_text: &str, id: Id, enabled: bool, font: FontId) -> egui::Response {
        let resp = ui.interact(rect, id, if enabled { Sense::click() } else { Sense::hover() });
        let p = ui.painter();
        let fill = if !enabled { ACCENT_DISABLED } else if resp.hovered() { super::ACCENT_HOVER } else { ACCENT };
        let color = if enabled { Color32::WHITE } else { ACCENT_DISABLED_TEXT };
        p.rect_filled(rect, 6, fill);
        let galley = p.layout_no_wrap(label_text.to_string(), font, color);
        let gw = if g == '\0' { 0.0 } else { 20.0 };
        let x = rect.center().x - (gw + galley.size().x) / 2.0;
        if g != '\0' { p.text(pos2(x + 6.5, rect.center().y), Align2::CENTER_CENTER, g.to_string(), lucide(12.5), color); }
        p.galley(pos2(x + gw, rect.center().y - galley.size().y / 2.0), galley, color);
        if enabled && resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        resp
    }

    /// The amber banner (« OneSignal needs Firebase Authentication. ») from `x` at the cursor: its glyph, its text,
    /// its link; the link's response.
    pub fn banner(ui: &mut Ui, x: f32, text_s: &str, link: &str, id: Id) -> egui::Response {
        let r = row(ui, 38.0);
        let tw = ui.fonts_mut(|f| f.layout_no_wrap(text_s.to_string(), body(BODY), TEXT)).size().x;
        let lw = ui.fonts_mut(|f| f.layout_no_wrap(link.to_string(), semibold(BODY), AMBER)).size().x;
        let rect = Rect::from_min_max(pos2(x, r.top()), pos2(x + 38.0 + tw + 12.0 + lw + 10.0, r.bottom()));
        ui.painter().rect(rect, 6, AMBER_FILL, Stroke::new(1.0, AMBER_EDGE), StrokeKind::Inside);
        text(ui, pos2(x + 19.5, rect.center().y), Align2::CENTER_CENTER, &glyph::TRIANGLE_ALERT.to_string(), lucide(13.0), AMBER);
        text(ui, pos2(x + 38.0, rect.center().y), Align2::LEFT_CENTER, text_s, body(BODY), TEXT);
        let l = text(ui, pos2(x + 38.0 + tw + 12.0, rect.center().y), Align2::LEFT_CENTER, link, semibold(BODY), AMBER);
        let resp = ui.interact(l.expand(2.0), id, Sense::click());
        if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        resp
    }

    /// The red pill « • Not deployed » left at `x`, centred on `cy`; its rect.
    pub fn status_pill(ui: &Ui, x: f32, cy: f32, label_text: &str, color: Color32) -> Rect {
        let galley = ui.painter().layout_no_wrap(label_text.to_string(), body(NOTE), color);
        let rect = Rect::from_min_size(pos2(x, cy - 10.0), vec2(galley.size().x + 28.0, 20.0));
        ui.painter().rect(rect, 10, color.gamma_multiply(0.12), Stroke::new(1.0, color.gamma_multiply(0.35)), StrokeKind::Inside);
        ui.painter().circle_filled(pos2(rect.left() + 10.5, cy), 2.5, color);
        ui.painter().galley(pos2(rect.left() + 19.0, cy - galley.size().y / 2.0), galley, color);
        rect
    }

    /// The page behind a dialog, darkened; a click on it is reported.
    pub fn dim(ctx: &egui::Context, id: &str) -> bool {
        let screen = ctx.content_rect();
        let mut clicked = false;
        egui::Area::new(Id::new(id)).order(egui::Order::Foreground).fixed_pos(screen.min).interactable(true).show(ctx, |ui| {
            clicked = ui.allocate_rect(screen, Sense::click()).clicked();
            ui.painter().rect_filled(screen, 0, Color32::from_black_alpha(140));
        });
        clicked
    }
}

/// The subtitle's link colour (« FlutterFlow GitHub App »).
pub const LINK_BLUE: Color32 = Color32::from_rgb(0x55, 0x4B, 0xF5);

/// More pieces of the INTEGRATIONS pages, laid out like `flow`'s: a labelled field, the Deployment Status section.
pub mod integration {
    use super::flow::{self as kit, body, glyph, text, FieldOptions, BODY, MUTED};
    use egui::{pos2, vec2, Align2, Color32, Id, Rect, Ui};

    /// A label (13, muted; its tooltip above it, or ⓘ after it with its tooltip under it) centred on `label_cy`, and
    /// the setting's field under it from `field_top`, 31 high, `width` wide.
    #[allow(clippy::too_many_arguments)]
    pub fn labeled_field(p: &mut crate::model::Project, ui: &mut Ui, x: f32, label_cy: f32, field_top: f32, width: f32, key: &str, label: &str, tooltip: Option<&str>, info: bool, opts: FieldOptions) -> kit::FieldEdit {
        if info {
            kit::label_info(ui, x, label_cy, label, tooltip);
        } else {
            let l = text(ui, pos2(x, label_cy), Align2::LEFT_CENTER, label, body(BODY), MUTED);
            if let Some(t) = tooltip { kit::tip(ui, Id::new(("integration-label-tip", key)), l, t); }
        }
        let rect = Rect::from_min_size(pos2(x, field_top), vec2(width, 31.0));
        kit::setting_field(p, ui, rect, key, "", kit::any, opts)
    }

    /// The red of « Not deployed », the green of « Deployed ».
    pub const NOT_DEPLOYED: Color32 = Color32::from_rgb(0xE0, 0x5A, 0x48);
    pub const DEPLOYED: Color32 = Color32::from_rgb(0x39, 0xC5, 0xB0);

    /// « Deployment Status » (Mux, OneSignal): a rule across the page's card at the cursor, the folding title, the
    /// pill and Deploy at the right. Deploying the Cloud Functions needs the person's Firebase account: `firebase
    /// deploy` in the downloaded code (said in a toast). Leaves the cursor under it.
    pub fn deployment(ui: &mut Ui, card: Rect, x: f32, right: f32, id: Id, deployed: bool) {
        let (open, top) = kit::fold_section(ui, id, card, x, "Deployment Status");
        if !open { kit::goto(ui, top + 45.0); return; }
        let cy = top + 58.5;
        let (label, color) = if deployed { ("Deployed", DEPLOYED) } else { ("Not deployed", NOT_DEPLOYED) };
        kit::status_pill(ui, x, cy, label, color);
        let b = Rect::from_min_max(pos2(right - 95.0, cy - 15.5), pos2(right, cy + 15.5));
        if kit::accent_button(ui, b, glyph::ROCKET, "Deploy", id.with("deploy"), true, body(BODY)).clicked() {
            super::show_toast_kind(ui.ctx(), "Deploy with firebase deploy in the downloaded code.", true);
        }
        kit::goto(ui, top + 90.0);
    }
}
