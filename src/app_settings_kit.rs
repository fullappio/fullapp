//! Pieces shared by the APP SETTINGS pages drawn after FlutterFlow Studio 7.2.44 (Authentication, Push Notifications,
//! Live Activities, Mobile Deployment, Web Deployment, Publish as Library; evidence/settings-parite-20261121/flutterflow/
//! 03-app-settings): App Details' measures (src/app_details.rs) and its controls made public, plus the bordered
//! cards, the warning and information banners and the filled buttons these pages show.
//!
//! Every piece paints at a given place (`x`, a row allocated by [`row`]) as App Details does, so that a page is laid
//! out by the numbers read on the captures.
pub use crate::app_details::{
    tip, BODY, CARD_BORDER, CHIP_BORDER, ERROR, ERROR_TEXT, FIELD_BORDER, FOCUS, GAP, INSET, MENU_HIGHLIGHT, MUTED, NOTE,
    PANEL, RULE, SECTION, SUBTITLE, SWITCH_OFF, SWITCH_ON, TEXT, TIP, TIP_BORDER, TITLE, WIDE, COLUMN,
};
use egui::{pos2, vec2, Align2, Color32, FontFamily, FontId, Id, Key, Rect, Response, Sense, Stroke, StrokeKind, Ui};

// Colours sampled on the APP SETTINGS captures (01-authentication/05-type-firebase, 02-push-notifications/09-scheduling-on).
/// A bordered card's edge (Initial Page, Sign In Providers).
pub const CARD_EDGE: Color32 = Color32::from_rgb(0x22, 0x27, 0x2D);
/// The warning banner: its fill, its edge, its icon and link.
pub const WARN_FILL: Color32 = Color32::from_rgb(0x21, 0x1E, 0x1A);
pub const WARN_EDGE: Color32 = Color32::from_rgb(0x46, 0x33, 0x19);
pub const WARN: Color32 = Color32::from_rgb(0xBF, 0x74, 0x1E);
/// The accent (a filled button, a switch on, a focused field).
pub const ACCENT: Color32 = SWITCH_ON;
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(0x36, 0x2C, 0xBE);
/// The red « Not deployed » pill: its fill and its text.
pub const DANGER_FILL: Color32 = Color32::from_rgb(0x24, 0x1E, 0x20);
pub const DANGER: Color32 = Color32::from_rgb(0xD5, 0x62, 0x53);

/// Lucide code points (the original's widget font, assets/WidgetLucide.ttf).
pub mod icon {
    pub const BOOK_OPEN: char = crate::app_details::LUCIDE_BOOK_OPEN;
    pub const PLAY: char = crate::app_details::LUCIDE_PLAY;
    pub const CHECK: char = crate::app_details::LUCIDE_CHECK;
    pub const LINK: char = crate::app_details::LUCIDE_LINK;
    pub const REFRESH_CW: char = crate::app_details::LUCIDE_REFRESH_CW;
    pub const CHEVRON_DOWN: char = crate::app::LUCIDE_CHEVRON_DOWN;
    pub const CHEVRON_RIGHT: char = crate::app::LUCIDE_CHEVRON_RIGHT;
    pub const TRIANGLE_ALERT: char = '\u{e193}';
    pub const INFO: char = '\u{e0f9}';
    pub const TRASH: char = '\u{e18e}';
    pub const PLUS: char = '\u{e13d}';
    pub const UPLOAD: char = '\u{e19e}';
    pub const COPY: char = '\u{e09e}';
    pub const X: char = '\u{e1b2}';
    pub const ROCKET: char = '\u{e286}';
}

pub fn body(size: f32) -> FontId { FontId::proportional(size) }
pub fn bold(size: f32) -> FontId { FontId::new(size, crate::render::bold_family()) }
pub fn semibold(size: f32) -> FontId { FontId::new(size, fullapp_kit::ui::semibold_family()) }
/// The original's own Lucide (its widget icons' font, the regular stroke).
pub fn lucide(size: f32) -> FontId { FontId::new(size, FontFamily::Name("widget-lucide".into())) }

pub fn on(p: &crate::model::Project, key: &str, default: bool) -> bool {
    crate::settings::get(p, key, if default { "true" } else { "false" }) == "true"
}
pub fn set(p: &mut crate::model::Project, key: &str, value: impl Into<String>) { p.settings.insert(key.into(), value.into()); }

// ------------------------------------------------------------------------------------------------ layout

/// A row the full width of the page, `h` high; its rect.
pub fn row(ui: &mut Ui, h: f32) -> Rect {
    let w = ui.available_width();
    ui.allocate_exact_size(vec2(w, h), Sense::hover()).0
}
pub fn space(ui: &mut Ui, h: f32) { ui.add_space(h); }
pub fn text(ui: &Ui, at: egui::Pos2, align: Align2, s: &str, font: FontId, color: Color32) -> Rect {
    ui.painter().text(at, align, s, font, color)
}
/// A paragraph wrapped at `width`, `line` between lines, its top-left at `at`; its rect.
pub fn paragraph(ui: &Ui, at: egui::Pos2, s: &str, font: FontId, color: Color32, width: f32, line: f32) -> Rect {
    let mut job = egui::text::LayoutJob::simple(s.to_string(), font, color, width);
    for section in &mut job.sections { section.format.line_height = Some(line); }
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let rect = Rect::from_min_size(at, galley.size());
    ui.painter().galley(at, galley, color);
    rect
}

/// The page inside the settings card (`settings_card_rect`), scrolled under the card's edge as the original does;
/// `content` gets the card's inside and the content's left edge (409 in a card from 380).
pub fn page(ui: &mut Ui, id: &str, content: impl FnOnce(&mut Ui, Rect, f32)) {
    let card = ui.ctx().data(|d| d.get_temp::<Rect>(Id::new("settings_card_rect"))).unwrap_or_else(|| ui.max_rect());
    let inner = card.shrink(1.0);
    ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
        ui.set_clip_rect(inner);
        egui::ScrollArea::vertical().id_salt(id).auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            ui.set_width(inner.width());
            let x = inner.left() + INSET;
            content(ui, inner, x);
        });
    });
}

/// The page's header as App Details': « Title » (bold 19.6, its centre 41.5 under the card's top) and its chips,
/// then the subtitle (14, muted) under it. The chips are (glyph, label, url); a click opens the url.
pub fn header(ui: &mut Ui, x: f32, title: &str, chips: &[(char, &str, &str)], subtitle: &str) {
    space(ui, 28.5);
    let r = row(ui, 25.0);
    let t = text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, title, bold(TITLE), TEXT);
    let mut cx = t.right() + 10.5;
    for (glyph, name, url) in chips {
        let (cr, clicked) = chip(ui, cx, r.center().y, *glyph, name, Id::new(("app-settings-header-chip", title, *name)));
        if clicked && !url.is_empty() { ui.ctx().open_url(egui::OpenUrl::new_tab(*url)); }
        cx = cr.right() + 8.0;
    }
    space(ui, 4.0);
    let r = row(ui, 17.0);
    text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, subtitle, body(SUBTITLE), MUTED);
}

/// A rule across the whole card at the cursor (the pages without cards separate their parts with them).
pub fn rule(ui: &mut Ui, card: Rect) {
    let r = row(ui, 1.0);
    ui.painter().with_clip_rect(card).hline(card.x_range(), r.center().y, Stroke::new(1.0, RULE));
}

// ------------------------------------------------------------------------------------------------ labels

/// A muted label (with the red asterisk of a required field), its centre `cy`; its rect.
pub fn label(ui: &Ui, x: f32, cy: f32, s: &str, required: bool) -> Rect {
    let r = text(ui, pos2(x, cy), Align2::LEFT_CENTER, s, body(BODY), MUTED);
    if required {
        let a = text(ui, pos2(r.right() + 5.0, cy), Align2::LEFT_CENTER, "*", body(BODY), ERROR_TEXT);
        return r.union(a);
    }
    r
}
/// The ⓘ after a label (Lucide info, 13, muted), its tooltip when hovered; its rect.
pub fn info(ui: &Ui, x: f32, cy: f32, id: Id, tooltip: &str) -> Rect {
    let r = text(ui, pos2(x, cy), Align2::LEFT_CENTER, &icon::INFO.to_string(), lucide(13.0), MUTED);
    tip(ui, id, r.expand(2.0), tooltip);
    r
}

// ------------------------------------------------------------------------------------------------ fields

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

/// The draft typed in a field while it has the focus, else `saved`.
pub fn draft(ui: &Ui, id: Id, saved: &str) -> String {
    ui.ctx().data(|d| d.get_temp::<String>(id.with("draft"))).unwrap_or_else(|| saved.to_string())
}

/// A one-line field in `rect`: its text is the draft typed while it has the focus (kept in the context's memory),
/// else `saved`; `allow` filters the characters typed. Leaving it drops the draft (the field shows the saved value).
pub fn edit(ui: &mut Ui, rect: Rect, id: Id, saved: &str, hint: &str, allow: fn(char) -> bool, border: Border) -> Edit {
    edit_with(ui, rect, id, saved, hint, allow, border, 10.0)
}
/// [`edit`] with the text `left` from the field's edge (a field with an icon or a swatch before its text).
#[allow(clippy::too_many_arguments)]
pub fn edit_with(ui: &mut Ui, rect: Rect, id: Id, saved: &str, hint: &str, allow: fn(char) -> bool, border: Border, left: f32) -> Edit {
    let draft_id = id.with("draft");
    let mut text = ui.ctx().data(|d| d.get_temp::<String>(draft_id)).unwrap_or_else(|| saved.to_string());
    let focused_before = ui.memory(|m| m.has_focus(id));
    field_frame(ui, rect, focused_before, border);
    let te = egui::TextEdit::singleline(&mut text).id(id).frame(false)
        .margin(egui::Margin { left: left as i8, right: 10, top: 0, bottom: 0 })
        .vertical_align(egui::Align::Center).font(body(BODY)).text_color(TEXT)
        .hint_text(egui::RichText::new(hint).color(MUTED).font(body(BODY)))
        .return_key(None);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let resp = child.add_sized(rect.size(), te);
    let mut changed = false;
    if resp.changed() {
        let filtered: String = text.chars().filter(|c| allow(*c)).collect();
        text = filtered;
        changed = true;
    }
    let focused = resp.has_focus();
    let enter = focused && ui.input(|i| i.key_pressed(Key::Enter));
    let had_draft = ui.ctx().data(|d| d.get_temp::<String>(draft_id).is_some());
    let left = resp.lost_focus() || (!focused && had_draft);
    if focused {
        ui.ctx().data_mut(|d| d.insert_temp(draft_id, text.clone()));
    } else {
        ui.ctx().data_mut(|d| d.remove::<String>(draft_id));
    }
    Edit { text, changed, left, enter, focused }
}
/// A field whose every keystroke is saved under `key` (no validation): the common case.
pub fn text_setting(ui: &mut Ui, p: &mut crate::model::Project, rect: Rect, key: &str, hint: &str) -> Edit {
    let saved = crate::settings::get(p, key, "");
    let e = edit(ui, rect, Id::new(("app-settings-field", key)), &saved, hint, any, Border::Normal);
    if e.changed { set(p, key, e.text.clone()); }
    e
}
/// A red message under a field, 10 from its left edge, its centre 16 under the field's bottom (App Details').
pub fn field_error(ui: &Ui, field: Rect, message: &str) {
    text(ui, pos2(field.left() + 10.0, field.bottom() + 16.0), Align2::LEFT_CENTER, message, body(NOTE), ERROR_TEXT);
}

pub fn any(_: char) -> bool { true }
pub fn digits(c: char) -> bool { c.is_ascii_digit() }
pub fn decimal(c: char) -> bool { c.is_ascii_digit() || c == '.' }

// ------------------------------------------------------------------------------------------------ switches

/// The original's switch: a 30×17 pill, its knob 14 across; `enabled` false greys it (a disabled switch).
pub fn switch(ui: &Ui, rect: Rect, on: bool, enabled: bool) {
    let p = ui.painter();
    let fill = if on { SWITCH_ON } else { SWITCH_OFF };
    let alpha = if enabled { 1.0 } else { 0.38 };
    p.rect_filled(rect, 8.5, fill.gamma_multiply(alpha));
    let x = if on { rect.right() - 8.5 } else { rect.left() + 8.5 };
    p.circle_filled(pos2(x, rect.center().y), 7.0, Color32::WHITE.gamma_multiply(alpha));
}

/// A switch left of its label in a 30-high row, an ⓘ with its tooltip after the label when `info_tip` is given; the
/// new value when clicked (never when `enabled` is false).
pub fn switch_row(ui: &mut Ui, x: f32, id: Id, label_text: &str, value: bool, enabled: bool, info_tip: Option<&str>) -> Option<bool> {
    let r = row(ui, 30.0);
    switch_at(ui, x, r.center().y, id, label_text, value, enabled, info_tip)
}
/// [`switch_row`] at a given centre line (a switch inside a card painted by hand).
#[allow(clippy::too_many_arguments)]
pub fn switch_at(ui: &mut Ui, x: f32, cy: f32, id: Id, label_text: &str, value: bool, enabled: bool, info_tip: Option<&str>) -> Option<bool> {
    let track = Rect::from_min_size(pos2(x, cy - 8.5), vec2(30.0, 17.0));
    switch(ui, track, value, enabled);
    let color = if enabled { MUTED } else { MUTED.gamma_multiply(0.5) };
    let l = text(ui, pos2(x + 38.0, cy), Align2::LEFT_CENTER, label_text, body(BODY), color);
    if let Some(t) = info_tip { info(ui, l.right() + 8.0, cy, id.with("info"), t); }
    let hit = track.union(l).expand2(vec2(2.0, 4.0));
    let resp = ui.interact(hit, id, if enabled { Sense::click() } else { Sense::hover() });
    if enabled && resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    (enabled && resp.clicked()).then_some(!value)
}

// ------------------------------------------------------------------------------------------------ buttons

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

/// An outlined button with a Lucide glyph (none: '\0'), the label centred; its response.
pub fn button(ui: &mut Ui, rect: Rect, glyph: char, label_text: &str, id: Id) -> Response {
    let resp = ui.interact(rect, id, Sense::click());
    let p = ui.painter();
    p.rect(rect, 6, if resp.hovered() { MENU_HIGHLIGHT } else { Color32::TRANSPARENT }, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside);
    glyph_label(ui, rect, glyph, label_text, TEXT);
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp
}
/// A filled accent button (Deploy, Connect); `enabled` false dims it. Its response.
pub fn primary(ui: &mut Ui, rect: Rect, glyph: char, label_text: &str, id: Id, enabled: bool) -> Response {
    let resp = ui.interact(rect, id, if enabled { Sense::click() } else { Sense::hover() });
    let fill = if !enabled { ACCENT.gamma_multiply(0.45) } else if resp.hovered() { ACCENT_HOVER } else { ACCENT };
    ui.painter().rect_filled(rect, 6, fill);
    glyph_label(ui, rect, glyph, label_text, if enabled { Color32::WHITE } else { Color32::WHITE.gamma_multiply(0.6) });
    if enabled && resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp
}
fn glyph_label(ui: &Ui, rect: Rect, glyph: char, label_text: &str, color: Color32) {
    let p = ui.painter();
    let galley = p.layout_no_wrap(label_text.to_string(), body(BODY), color);
    let gw = if glyph == '\0' { 0.0 } else { 14.0 + 8.0 };
    let x = rect.center().x - (gw + galley.size().x) / 2.0;
    if glyph != '\0' { p.text(pos2(x + 7.0, rect.center().y), Align2::CENTER_CENTER, glyph.to_string(), lucide(13.0), color); }
    p.galley(pos2(x + gw, rect.center().y - galley.size().y / 2.0), galley, color);
}
/// A Lucide glyph that acts as a button (a trash can, a copy icon); hovered, its tooltip.
pub fn icon_button(ui: &mut Ui, center: egui::Pos2, glyph: char, size: f32, id: Id, tooltip: Option<&str>) -> Response {
    let rect = Rect::from_center_size(center, vec2(size + 8.0, size + 8.0));
    let resp = ui.interact(rect, id, Sense::click());
    ui.painter().text(center, Align2::CENTER_CENTER, glyph.to_string(), lucide(size), if resp.hovered() { TEXT } else { MUTED });
    if let Some(t) = tooltip { tip(ui, id, rect, t); }
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp
}

// ------------------------------------------------------------------------------------------------ lists

/// A drop-down: the box (the choice, else `placeholder` muted, and a chevron) and, open, the list under it (the choice
/// ticked, the hovered or chosen row lit). The index clicked.
pub fn select(ui: &mut Ui, rect: Rect, id: Id, current: Option<usize>, options: &[&str], placeholder: &str) -> Option<usize> {
    let open_id = id.with("open");
    let mut open = ui.ctx().data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));
    let resp = ui.interact(rect, id, Sense::click());
    field_frame(ui, rect, false, Border::Normal);
    let (shown, color) = match current.and_then(|i| options.get(i)) { Some(o) => (*o, TEXT), None => (placeholder, TEXT) };
    let p = ui.painter();
    p.with_clip_rect(rect.shrink(1.0)).text(pos2(rect.left() + 11.0, rect.center().y), Align2::LEFT_CENTER, shown, body(BODY), color);
    p.text(pos2(rect.right() - 16.5, rect.center().y + 0.5), Align2::CENTER_CENTER, icon::CHEVRON_DOWN.to_string(), lucide(13.0), MUTED);
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if resp.clicked() { open = !open; }
    let mut picked = None;
    if open {
        let menu = Rect::from_min_size(pos2(rect.left(), rect.bottom() + 4.0), vec2(rect.width(), options.len().max(1) as f32 * 32.0 + 10.0));
        let area = egui::Area::new(id.with("menu")).order(egui::Order::Foreground).fixed_pos(menu.min).show(ui.ctx(), |ui| {
            let (m, _) = ui.allocate_exact_size(menu.size(), Sense::click());
            let p = ui.painter();
            p.add(egui::epaint::Shadow { offset: [0, 4], blur: 12, spread: 0, color: Color32::from_black_alpha(80) }.as_shape(m, 6));
            p.rect(m, 6, PANEL, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside);
            if options.is_empty() {
                p.text(pos2(m.left() + 13.0, m.top() + 21.0), Align2::LEFT_CENTER, "No matches", body(BODY), MUTED);
            }
            let item_rect = |i: usize| Rect::from_min_size(pos2(m.left() + 5.0, m.top() + 5.0 + i as f32 * 32.0), vec2(m.width() - 10.0, 32.0));
            let hovered_any = (0..options.len()).any(|i| ui.rect_contains_pointer(item_rect(i)));
            for (i, o) in options.iter().enumerate() {
                let item = item_rect(i);
                let r = ui.interact(item, id.with(("item", i)), Sense::click());
                let lit = if hovered_any { r.hovered() } else { Some(i) == current };
                if lit { ui.painter().rect_filled(item.shrink2(vec2(0.0, 1.0)), 4, MENU_HIGHLIGHT); }
                ui.painter().text(pos2(item.left() + 8.0, item.center().y), Align2::LEFT_CENTER, *o, body(BODY), TEXT);
                if Some(i) == current {
                    ui.painter().text(pos2(item.right() - 14.5, item.center().y), Align2::CENTER_CENTER, icon::CHECK.to_string(), lucide(13.0), TEXT);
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

// ------------------------------------------------------------------------------------------------ cards and banners

/// A bordered card from `x` to `x + width` (radius 10, the card edge) whose content starts 24 inside: « Title ⌄ »
/// (bold 14.9; a click folds it when `foldable`), `help` under it (13, muted) and, open, `content`. `right` paints
/// in the title's row (a badge, a trash can) and gets that row. The card's height follows its content; `pad` is the
/// space under the content. The card's rect.
#[allow(clippy::too_many_arguments)]
pub fn card(ui: &mut Ui, x: f32, width: f32, id: Id, title: &str, help: &str, foldable: bool, open_default: bool,
    right: impl FnOnce(&mut Ui, Rect), pad: f32, content: impl FnOnce(&mut Ui, f32)) -> Rect {
    let top = ui.cursor().top();
    let fold_id = id.with("open");
    let mut open = !foldable || ui.ctx().data(|d| d.get_temp::<bool>(fold_id).unwrap_or(open_default));
    // The edge is painted under the content once its height is known.
    let edge = ui.painter().add(egui::Shape::Noop);
    space(ui, 16.0);
    let r = row(ui, 20.0);
    let ix = x + 24.0;
    let t = text(ui, pos2(ix, r.center().y), Align2::LEFT_CENTER, title, bold(SECTION), TEXT);
    if foldable {
        let c = text(ui, pos2(t.right() + 13.0, r.center().y + 0.5), Align2::CENTER_CENTER,
            &(if open { icon::CHEVRON_DOWN } else { icon::CHEVRON_RIGHT }).to_string(), lucide(13.0), MUTED);
        let resp = ui.interact(t.union(c).expand(3.0), id.with("fold"), Sense::click());
        if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        if resp.clicked() { open = !open; ui.ctx().data_mut(|d| d.insert_temp(fold_id, open)); }
    }
    right(ui, Rect::from_min_max(pos2(ix, r.top()), pos2(x + width - 24.0, r.bottom())));
    if !help.is_empty() {
        space(ui, 6.0);
        let r = row(ui, 17.0);
        text(ui, pos2(ix, r.center().y), Align2::LEFT_CENTER, help, body(BODY), MUTED);
    }
    if open {
        content(ui, ix);
    }
    space(ui, if open { pad } else { 16.0 });
    let rect = Rect::from_min_max(pos2(x, top), pos2(x + width, ui.cursor().top()));
    ui.painter().set(edge, egui::Shape::rect_stroke(rect, 10, Stroke::new(1.0, CARD_EDGE), StrokeKind::Inside));
    rect
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Banner { Warning, Info }

/// A banner at `x` (its height 40, its width its text's): ⚠ (or ⓘ) then `message`, then a bold `link` in the
/// banner's colour (none: ""). Its rect and whether the link was clicked.
pub fn banner(ui: &mut Ui, x: f32, kind: Banner, message: &str, link: &str, id: Id) -> (Rect, bool) {
    let r = row(ui, 40.0);
    let (fill, edge, color, glyph) = match kind {
        Banner::Warning => (WARN_FILL, WARN_EDGE, WARN, icon::TRIANGLE_ALERT),
        Banner::Info => (Color32::from_rgb(0x1B, 0x1B, 0x2A), Color32::from_rgb(0x2F, 0x2C, 0x5C), Color32::from_rgb(0xAE, 0xA5, 0xFB), icon::INFO),
    };
    let msg = ui.painter().layout_no_wrap(message.to_string(), body(BODY), TEXT);
    let lk = (!link.is_empty()).then(|| ui.painter().layout_no_wrap(link.to_string(), bold(BODY), color));
    let w = 38.0 + msg.size().x + lk.as_ref().map(|g| g.size().x + 12.0).unwrap_or(0.0) + 12.0;
    let rect = Rect::from_min_size(pos2(x, r.top()), vec2(w, 40.0));
    let p = ui.painter();
    p.rect(rect, 6, fill, Stroke::new(1.0, edge), StrokeKind::Inside);
    p.text(pos2(x + 20.0, rect.center().y), Align2::CENTER_CENTER, glyph.to_string(), lucide(15.0), color);
    let my = rect.center().y - msg.size().y / 2.0;
    let mx = x + 38.0 + msg.size().x;
    p.galley(pos2(x + 38.0, my), msg, TEXT);
    let mut clicked = false;
    if let Some(g) = lk {
        let lr = Rect::from_min_size(pos2(mx + 12.0, rect.center().y - g.size().y / 2.0), g.size());
        p.galley(lr.min, g, color);
        let resp = ui.interact(lr.expand(3.0), id, Sense::click());
        if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        clicked = resp.clicked();
    }
    (rect, clicked)
}

/// Selects a settings page by its name (« Platforms », « Firebase »), as a link to another page does.
pub fn open_section(app: &mut crate::app::FlowApp, name: &str) {
    if let Some(i) = crate::settings::SECTIONS.iter().position(|s| s.name == name) { app.schema.settings_sel = i; }
}
