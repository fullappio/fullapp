//! The pieces of a settings page drawn at the pixel after FlutterFlow Studio 7.2.44, shared by the PROJECT SETUP
//! pages Platforms, Permissions, Project Dependencies, Dev Environments and Best practices
//! (evidence/settings-parite-20261121/flutterflow/02-project-setup/04…08). They are app_details.rs's own (its
//! measures and colours, `crate::app_details::*`), opened to these pages: rows allocated in a page whose item
//! spacing is zero, texts painted at a point, fields that keep their draft while focused, the 30×17 switch, chips,
//! outlined buttons, drop-downs, the label tooltip, plus the page frame (the card under « settings_card_rect », the
//! title with its Docs chip and the subtitle), bordered cards, check boxes and the toast.
pub use crate::app_details::{
    tip, BODY, CARD_BORDER, CHIP_BORDER, ERROR, ERROR_TEXT, FIELD_BORDER, FOCUS, GAP, INSET, LUCIDE_BOOK_OPEN, LUCIDE_CHECK,
    MENU_HIGHLIGHT, MUTED, NOTE, PANEL, RULE, SECTION, SUBTITLE, SWITCH_OFF, SWITCH_ON, TEXT, TIP, TIP_BORDER, TITLE, COLUMN, WIDE,
};
use egui::{pos2, vec2, Align2, Color32, FontFamily, FontId, Id, Key, Rect, Sense, Stroke, StrokeKind, Ui};

/// A label row (16 high), the gap to its field, a field's height (app_details).
pub const LABEL_ROW: f32 = 16.0;
pub const LABEL_GAP: f32 = 5.5;
pub const FIELD: f32 = 32.0;
/// The accent of a filled button (« Add », « Off » chosen) and of a link (« Upgrade »).
pub const ACCENT: Color32 = Color32::from_rgb(0x41, 0x36, 0xE6);
pub const LINK: Color32 = Color32::from_rgb(0xAE, 0xA5, 0xFB);
pub const ORANGE: Color32 = Color32::from_rgb(0xF8, 0x79, 0x39);

/// Lucide as the original draws its widget icons (regular stroke), and its lighter cut.
pub fn lucide(size: f32) -> FontId { FontId::new(size, FontFamily::Name("widget-lucide".into())) }
pub fn lucide_light(size: f32) -> FontId { FontId::new(size, FontFamily::Name("lucide-light".into())) }
pub fn body(size: f32) -> FontId { FontId::proportional(size) }
pub fn bold(size: f32) -> FontId { FontId::new(size, crate::render::bold_family()) }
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

/// A muted label (with the red asterisk of a required field), its centre `cy`; its rect.
pub fn label(ui: &Ui, x: f32, cy: f32, s: &str, required: bool) -> Rect {
    let r = text(ui, pos2(x, cy), Align2::LEFT_CENTER, s, body(BODY), MUTED);
    if required {
        let a = text(ui, pos2(r.right() + 5.0, cy), Align2::LEFT_CENTER, "*", body(BODY), ERROR_TEXT);
        return r.union(a);
    }
    r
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
pub struct Edit { pub text: String, pub changed: bool, pub left: bool, pub enter: bool, pub focused: bool, pub rect: Rect }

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
    Edit { text, changed, left, enter, focused, rect }
}
/// The height a multi-line field takes for `s` in a field `width` wide (8 above and under, 32 at least).
pub fn edit_height(ui: &Ui, s: &str, width: f32) -> f32 {
    let h = ui.fonts_mut(|f| f.layout(s.to_string(), body(BODY), TEXT, width - 20.0)).size().y;
    (h + 16.0).max(FIELD)
}

pub fn any(_: char) -> bool { true }
pub fn digits(c: char) -> bool { c.is_ascii_digit() }
pub fn decimal(c: char) -> bool { c.is_ascii_digit() || c == '.' }
pub fn identifier(c: char) -> bool { c.is_ascii_alphanumeric() || c == '_' }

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

/// A switch left of its label (38 from the switch's left edge), in a `h`-high row; the new value when clicked.
pub fn switch_row_h(ui: &mut Ui, x: f32, h: f32, id: Id, label_text: &str, color: Color32, value: bool, tooltip: Option<&str>) -> Option<bool> {
    let r = row(ui, h);
    let track = Rect::from_min_size(pos2(x, r.center().y - 8.5), vec2(30.0, 17.0));
    switch(ui, track, value);
    let l = text(ui, pos2(x + 38.0, r.center().y), Align2::LEFT_CENTER, label_text, body(BODY), color);
    let hit = track.union(l).expand2(vec2(2.0, 4.0));
    let resp = ui.interact(hit, id, Sense::click());
    if let Some(t) = tooltip { tip(ui, id, l, t); }
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp.clicked().then_some(!value)
}
/// app_details' switch row: 30 high, a muted label.
pub fn switch_row(ui: &mut Ui, x: f32, id: Id, label_text: &str, value: bool, tooltip: Option<&str>) -> Option<bool> {
    switch_row_h(ui, x, 30.0, id, label_text, MUTED, value, tooltip)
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

/// An « ⓘ » (Lucide info, muted) centred at `center`, with its tooltip; its rect.
pub fn info(ui: &Ui, center: egui::Pos2, size: f32, id: Id, tooltip: &str) -> Rect {
    let r = text(ui, center, Align2::CENTER_CENTER, &'\u{e0f9}'.to_string(), lucide(size), MUTED);
    tip(ui, id, r.expand(2.0), tooltip);
    r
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

/// A card whose height is its content's: `content` draws inside (`ui` starting at the card's top), then the frame is
/// drawn around what it took, `bottom` added under it. Its rect.
pub fn card_around(ui: &mut Ui, left: f32, right: f32, bottom: f32, content: impl FnOnce(&mut Ui)) -> Rect {
    let top = ui.cursor().min.y;
    content(ui);
    space(ui, bottom);
    let rect = Rect::from_min_max(pos2(left, top), pos2(right, ui.cursor().min.y));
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
