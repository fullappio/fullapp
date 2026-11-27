//! The controls the GENERAL settings pages share (App Assets, Nav Bar & App Bar, Walkthroughs), drawn as FlutterFlow
//! Studio 7.2.44 draws them (evidence/settings-parite-20261121/flutterflow/01-general): folding cards, labels, the
//! 32-high fields with a 1-point edge, the « Select asset » picker with its upload and remove buttons, number fields
//! that filter what is typed, drop-down lists, segmented toggles, tooltips under their widget, and the colour field
//! with its Custom / Theme pop-up.
use crate::app::FlowApp;
use crate::settings::get;
use egui::{pos2, vec2, Align2, Color32, FontId, Id, Rect, Response, Sense, Stroke, StrokeKind, Ui};

/// Colours and sizes shared with App Details (src/app_details.rs), sampled on the captures.
pub use crate::app_details::{CARD_BORDER, FIELD_BORDER, FOCUS, MUTED, TEXT as BRIGHT, PANEL as PAGE, MENU_HIGHLIGHT as HOVER, TIP_BORDER,
    BODY, SUBTITLE, SECTION, TITLE, TIP};
pub const TRACK: Color32 = Color32::from_rgb(0x23, 0x27, 0x2E);
pub const POPUP: Color32 = Color32::from_rgb(0x16, 0x18, 0x1B);
pub const POPUP_BORDER: Color32 = Color32::from_rgb(0x1F, 0x23, 0x28);
pub const WARN_FILL: Color32 = Color32::from_rgb(0x24, 0x1F, 0x16);
pub const WARN_BORDER: Color32 = Color32::from_rgb(0x5A, 0x43, 0x1C);
pub const WARN: Color32 = Color32::from_rgb(0xF0, 0xA5, 0x3B);
pub const RED: Color32 = Color32::from_rgb(0xF0, 0x5A, 0x63);
pub const ACCENT: Color32 = Color32::from_rgb(0x4B, 0x39, 0xEF);

// Lucide300 glyphs.
pub const IMAGE: char = '\u{e0f6}';
pub const UPLOAD: char = '\u{e19e}';
pub const TRASH: char = '\u{e18d}';
pub const CHEVRON_DOWN: char = '\u{e06d}';
pub const CHEVRON_RIGHT: char = '\u{e06f}';
pub const CHECK: char = '\u{e06c}';
pub const SEARCH: char = '\u{e151}';
pub const CLOSE: char = '\u{e1b2}';
pub const INFINITY: char = '\u{e1e7}';
pub const WARNING: char = '\u{e193}';
pub const PIPETTE: char = '\u{e13b}';
pub const ERASER: char = '\u{e28f}';
pub const INFO: char = '\u{e0f9}';
pub const SEARCH_X: char = '\u{e4ad}';
pub const GRIP: char = '\u{e0eb}';
pub const PLUS: char = '\u{e13d}';

/// The fonts of the settings pages (setup_kit's, shared with App Details and PROJECT SETUP).
pub fn lucide(size: f32) -> FontId { crate::setup_kit::lucide(size) }
pub fn bold(size: f32) -> FontId { crate::setup_kit::bold(size) }
pub fn regular(size: f32) -> FontId { crate::setup_kit::regular(size) }
pub fn semibold(size: f32) -> FontId { crate::setup_kit::semibold(size) }

pub fn glyph(ui: &Ui, center: egui::Pos2, ch: char, size: f32, color: Color32) {
    ui.painter().text(center, Align2::CENTER_CENTER, ch.to_string(), lucide(size), color);
}

pub fn text(ui: &Ui, pos: egui::Pos2, align: Align2, s: &str, font: FontId, color: Color32) -> Rect {
    ui.painter().text(pos, align, s, font, color)
}

/// A rect of the given size at the cursor, the cursor moved past it (no item spacing).
pub fn space(ui: &mut Ui, w: f32, h: f32) -> Rect {
    let (r, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    r
}

/// A text wrapped to a width, as a galley.
pub fn wrapped(ui: &Ui, s: &str, font: FontId, color: Color32, width: f32) -> std::sync::Arc<egui::Galley> {
    ui.fonts_mut(|f| f.layout(s.to_string(), font, color, width))
}

/// The original's tooltips: white text on the page colour with a thin edge, under the widget, centred on it (or at
/// its left when `left`), wrapped at 260 points; shown once the pointer rests on the widget.
pub fn tip(ui: &Ui, response: &Response, s: &str) { tip_at(ui, response, s, false) }

pub fn tip_at(ui: &Ui, response: &Response, s: &str, left: bool) {
    if s.is_empty() || !response.hovered() { return; }
    let still = ui.input(|i| i.pointer.time_since_last_movement());
    if still < 0.35 { ui.ctx().request_repaint_after(std::time::Duration::from_millis(60)); return; }
    let mut job = egui::text::LayoutJob::simple(s.to_string(), regular(TIP), BRIGHT, 330.0);
    for sec in &mut job.sections { sec.format.line_height = Some(16.0); }
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let size = vec2(galley.size().x + 14.0, galley.size().y + 10.0);
    let screen = ui.ctx().content_rect();
    let x = if left { response.rect.left() } else { response.rect.center().x - size.x / 2.0 };
    let x = x.clamp(screen.left() + 4.0, screen.right() - size.x - 4.0);
    let mut y = response.rect.bottom() + 6.0;
    if y + size.y > screen.bottom() - 4.0 { y = response.rect.top() - 7.0 - size.y; }
    let rect = Rect::from_min_size(pos2(x.round(), y.round()), size);
    let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, response.id.with("ff_tip")));
    painter.add(egui::epaint::Shadow { offset: [0, 2], blur: 8, spread: 0, color: Color32::from_black_alpha(90) }.as_shape(rect, 4));
    painter.rect(rect, 4, PAGE, Stroke::new(1.0, TIP_BORDER), StrokeKind::Inside);
    painter.galley(rect.min + vec2(7.0, 5.0), galley, BRIGHT);
}

/// A label's tooltip: above it, centred (as App Details shows them).
pub fn label_tip(ui: &Ui, id: Id, label: Rect, s: &str) { crate::app_details::tip(ui, id, label, s) }

pub const DANGER: Color32 = Color32::from_rgb(0xD5, 0x62, 0x54);

/// A small icon button (the upload arrow, the bin…): 28 × 28, the hover fill behind the glyph (red for the bin).
pub fn icon_button(ui: &mut Ui, center: egui::Pos2, ch: char, id: Id, tooltip: &str) -> Response {
    let rect = Rect::from_center_size(center, vec2(28.0, 28.0));
    let response = ui.interact(rect, id, Sense::click());
    let danger = ch == TRASH;
    if response.hovered() { ui.painter().rect_filled(rect, 6.0, HOVER); }
    glyph(ui, center + vec2(0.0, 0.5), ch, 14.0, match (response.hovered(), danger) { (true, true) => DANGER, (true, false) => BRIGHT, _ => MUTED });
    tip(ui, &response, tooltip);
    response
}

/// A folding card: 1-point edge, « Title ⌄ » 26 below its top, an optional muted line of help under the title (shown
/// while open), the body 39 below the last of those, 24 under the body. Returns whether it is open.
pub fn card(ui: &mut Ui, id: &str, title: &str, help: &str, body: impl FnOnce(&mut Ui)) -> bool {
    let fold = Id::new(("ff_card", id));
    let open = !ui.ctx().data_mut(|d| d.get_persisted::<bool>(fold).unwrap_or(false));
    let width = ui.available_width();
    let top = ui.cursor().top();
    let left = ui.cursor().left();
    let title_rect = text(ui, pos2(left + 24.0, top + 26.0), Align2::LEFT_CENTER, title, semibold(14.5), BRIGHT);
    glyph(ui, pos2(title_rect.right() + 13.0, top + 26.5), if open { CHEVRON_DOWN } else { CHEVRON_RIGHT }, 13.0, MUTED);
    let header = ui.interact(Rect::from_min_max(pos2(left + 20.0, top + 14.0), pos2(title_rect.right() + 22.0, top + 38.0)), fold.with("h"), Sense::click());
    if header.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if header.clicked() { ui.ctx().data_mut(|d| d.insert_persisted(fold, open)); }
    let mut bottom = top + 52.0;
    if open {
        // The body 33.5 under the title's centre, or 32 under the help's.
        let mut inner_top = top + 59.5;
        if !help.is_empty() {
            let galley = wrapped(ui, help, regular(12.95), MUTED, width - 48.0);
            let line = galley.rows.first().map(|r| r.height()).unwrap_or(16.0);
            let h = galley.size().y;
            ui.painter().galley(pos2(left + 24.0, top + 50.0 - line / 2.0), galley, MUTED);
            inner_top = top + 50.0 - line / 2.0 + h + 32.0 - line / 2.0;
        }
        let body_rect = Rect::from_min_max(pos2(left + 24.0, inner_top), pos2(left + width - 24.0, f32::INFINITY));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(body_rect).layout(egui::Layout::top_down(egui::Align::Min)));
        child.spacing_mut().item_spacing = vec2(0.0, 0.0);
        body(&mut child);
        bottom = child.min_rect().bottom().max(inner_top) + 24.0;
    }
    let card = Rect::from_min_max(pos2(left, top), pos2(left + width, bottom));
    ui.painter().rect_stroke(card, 10.0, Stroke::new(1.0, CARD_BORDER), StrokeKind::Inside);
    ui.allocate_rect(card, Sense::hover());
    open
}

/// A field's frame: 32 high, 6 rounded, 1-point edge (the accent while focused), the hover fill when `hover`.
pub fn frame(ui: &Ui, rect: Rect, focused: bool, hover: bool) {
    let fill = if hover && !focused { HOVER } else { PAGE };
    ui.painter().rect(rect, 6.0, fill, Stroke::new(1.0, if focused { FOCUS } else { FIELD_BORDER }), StrokeKind::Inside);
}

/// What a number field lets through: digits, and a point when `decimal`; a minus never; at most `max_digits`.
#[derive(Clone, Copy)]
pub struct Digits { pub decimal: bool, pub max_digits: usize }

pub fn filter_number(s: &str, rule: Digits) -> String {
    let mut out = String::new();
    let mut point = false;
    for c in s.chars() {
        if c.is_ascii_digit() {
            if out.chars().filter(|c| c.is_ascii_digit()).count() < rule.max_digits { out.push(c); }
        } else if c == '.' && rule.decimal && !point { point = true; out.push(c); }
    }
    out
}

/// How a number shows once the field is left: « 200 » → « 200.0 » for decimals; an integer too large for the
/// generated code's int is cleared, as the original clears it.
pub fn settle_number(s: &str, rule: Digits) -> String {
    let s = s.trim().trim_end_matches('.');
    if s.is_empty() || s == "inf" { return s.to_string(); }
    if rule.decimal {
        match s.parse::<f64>() { Ok(v) if v.is_finite() => { let t = format!("{v}"); if t.contains('.') || t.contains('e') { t } else { format!("{t}.0") } } _ => String::new() }
    } else {
        match s.parse::<i64>() { Ok(v) if v <= i32::MAX as i64 => v.to_string(), _ => String::new() }
    }
}

/// A text or number field bound to a setting, in `rect`. The value is kept while typing and settled (and saved) when
/// the field is left or Enter is pressed. `suffix` draws a glyph button at the right (∞): its click returns true.
pub struct FieldOut { pub response: Response, pub suffix_clicked: bool, pub changed: bool }

pub fn number_field(ui: &mut Ui, project: &mut crate::model::Project, key: &str, rect: Rect, rule: Digits, hint: &str, suffix: Option<(char, &str)>) -> FieldOut {
    let id = Id::new(("ff_number", key));
    let edit_id = id.with("edit");
    let was_id = id.with("was");
    let saved = get(project, key, "");
    let was_focused = ui.data(|d| d.get_temp::<bool>(was_id).unwrap_or(false));
    let mut buffer = if was_focused { ui.data(|d| d.get_temp::<String>(id)).unwrap_or_else(|| saved.clone()) } else { saved.clone() };
    let focused_now = ui.memory(|m| m.has_focus(edit_id));
    frame(ui, rect, focused_now, false);
    if focused_now { ui.painter().rect_stroke(rect.shrink(1.0), 5.0, Stroke::new(1.0, FOCUS.gamma_multiply(0.45)), StrokeKind::Inside); }
    let inner = Rect::from_min_max(rect.min + vec2(12.0, 1.0), rect.max - vec2(if suffix.is_some() { 30.0 } else { 10.0 }, 1.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let edit = egui::TextEdit::singleline(&mut buffer).id(edit_id).frame(false).font(regular(13.0)).text_color(BRIGHT)
        .hint_text(egui::RichText::new(hint).font(regular(13.0)).color(MUTED)).margin(egui::Margin::ZERO).vertical_align(egui::Align::Center).desired_width(inner.width());
    let response = child.add_sized(inner.size(), edit);
    let mut changed = false;
    if response.changed() {
        buffer = filter_number(&buffer, rule);
        // The value applies while it is typed (the preview follows), as in the original.
        project.settings.insert(key.into(), buffer.clone());
        changed = true;
    }
    let focused = response.has_focus();
    let enter = focused && ui.input(|i| i.key_pressed(egui::Key::Enter));
    if focused && !enter {
        ui.data_mut(|d| { d.insert_temp(id, buffer.clone()); d.insert_temp(was_id, true); });
    } else if was_focused || enter {
        // Left (or Enter): the value settles (« 200 » → « 200.0 », an integer too large is cleared).
        let settled = settle_number(&buffer, rule);
        if settled != saved { project.settings.insert(key.into(), settled); changed = true; }
        ui.data_mut(|d| { d.remove::<String>(id); d.remove::<bool>(was_id); });
        if focused { ui.memory_mut(|m| m.surrender_focus(edit_id)); }
    }
    let mut suffix_clicked = false;
    if let Some((ch, tooltip)) = suffix {
        let c = pos2(rect.right() - 15.0, rect.center().y);
        let r = ui.interact(Rect::from_center_size(c, vec2(20.0, 20.0)), id.with("suffix"), Sense::click());
        glyph(ui, c + vec2(0.0, 1.5), ch, 11.5, if r.hovered() { BRIGHT } else { MUTED });
        tip(ui, &r, tooltip);
        if r.clicked() { suffix_clicked = true; }
    }
    FieldOut { response, suffix_clicked, changed }
}

/// A two-way toggle (« PX | % », « Circle | Rectangle »): a track with the chosen cell dark. Returns the clicked
/// choice.
pub fn segmented(ui: &mut Ui, id: Id, rect: Rect, choices: &[&str], chosen: usize, font: FontId) -> Option<usize> {
    ui.painter().rect_filled(rect, 4.0, TRACK);
    let w = rect.width() / choices.len() as f32;
    let mut out = None;
    for (i, c) in choices.iter().enumerate() {
        let cell = Rect::from_min_size(pos2(rect.left() + w * i as f32, rect.top()), vec2(w, rect.height())).shrink(2.0);
        let r = ui.interact(cell, id.with(i), Sense::click());
        if i == chosen { ui.painter().rect(cell, 3.0, PAGE, Stroke::new(1.0, Color32::from_rgb(0x1C, 0x1F, 0x24)), StrokeKind::Inside); }
        text(ui, cell.center(), Align2::CENTER_CENTER, c, font.clone(), if i == chosen { BRIGHT } else { MUTED });
        if r.clicked() && i != chosen { out = Some(i); }
    }
    out
}

/// A drop-down field: the value (or a muted hint), a chevron at the right; a click opens a list of the choices
/// under it. Returns the choice clicked.
pub fn dropdown(ui: &mut Ui, id: Id, rect: Rect, value: &str, hint: &str, choices: &[String], lead: Option<(char, Color32)>) -> Option<String> {
    let response = ui.interact(rect, id, Sense::click());
    let open_id = id.with("open");
    let mut open = ui.data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));
    frame(ui, rect, false, response.hovered() || open);
    let mut x = rect.left() + 12.0;
    if let Some((ch, color)) = lead { glyph(ui, pos2(rect.left() + 18.0, rect.center().y), ch, 14.0, color); x = rect.left() + 33.0; }
    let shown = if value.is_empty() { hint } else { value };
    let clip = ui.painter().with_clip_rect(Rect::from_min_max(rect.min, pos2(rect.right() - 30.0, rect.bottom())));
    clip.text(pos2(x, rect.center().y), Align2::LEFT_CENTER, shown, regular(13.0), if value.is_empty() { MUTED } else { BRIGHT });
    glyph(ui, pos2(rect.right() - 16.0, rect.center().y), CHEVRON_DOWN, 13.0, MUTED);
    if response.clicked() { open = !open; }
    let mut picked = None;
    if open {
        // A list wider than its field when asked (the panel's colour format: 01-page/74-couleur-format-liste).
        let list_w = ui.data(|d| d.get_temp::<f32>(Id::new("dropdown_list_width"))).unwrap_or(rect.width()).max(rect.width());
        let list = Rect::from_min_size(pos2(rect.left(), rect.bottom() + 4.0), vec2(list_w, 8.0 + 32.0 * choices.len() as f32));
        let area = egui::Area::new(id.with("list")).order(egui::Order::Foreground).fixed_pos(list.min).show(ui.ctx(), |ui| {
            let (r, _) = ui.allocate_exact_size(list.size(), Sense::hover());
            ui.painter().rect(r, 6.0, POPUP, Stroke::new(1.0, POPUP_BORDER), StrokeKind::Inside);
            let hovered_any = (0..choices.len()).any(|i| ui.rect_contains_pointer(Rect::from_min_size(pos2(r.left() + 4.0, r.top() + 4.0 + 32.0 * i as f32), vec2(r.width() - 8.0, 32.0))));
            for (i, c) in choices.iter().enumerate() {
                let row = Rect::from_min_size(pos2(r.left() + 4.0, r.top() + 4.0 + 32.0 * i as f32), vec2(r.width() - 8.0, 32.0));
                let rr = ui.interact(row, id.with(("item", i)), Sense::click());
                let lit = if hovered_any { rr.hovered() } else { c == value };
                if lit { ui.painter().rect_filled(row.shrink2(vec2(0.0, 1.0)), 4.0, HOVER); }
                text(ui, pos2(row.left() + 8.0, row.center().y), Align2::LEFT_CENTER, c, regular(13.0), BRIGHT);
                if c == value { glyph(ui, pos2(row.right() - 14.0, row.center().y), CHECK, 13.0, BRIGHT); }
                if rr.clicked() { picked = Some(c.clone()); }
            }
        });
        let outside = ui.input(|i| i.pointer.any_pressed()) && !response.hovered() && !area.response.rect.contains(ui.input(|i| i.pointer.interact_pos().unwrap_or_default()));
        if picked.is_some() || outside || ui.input(|i| i.key_pressed(egui::Key::Escape)) { open = false; }
    }
    ui.data_mut(|d| d.insert_temp(open_id, open));
    picked
}

// ---------------------------------------------------------------- assets

/// The « Select asset » picker bound to a setting (`width` wide, 32 high at `rect`): the image's thumbnail and name or
/// the image glyph and « Select asset »; a click lists the project's images (search, a grid of thumbnails with their
/// name and a check on the chosen one; « No assets yet » / « Upload asset » when there are none; « No matches » for a
/// search that finds nothing). Returns the source chosen.
pub fn asset_select(app: &mut FlowApp, ui: &mut Ui, key: &str, rect: Rect) -> Option<String> {
    let id = Id::new(("ff_asset", key));
    let current = get(&app.project, key, "");
    let response = ui.interact(rect, id, Sense::click());
    let open_id = id.with("open");
    let mut open = ui.data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));
    frame(ui, rect, false, response.hovered() && !open);
    if current.is_empty() {
        glyph(ui, pos2(rect.left() + 17.5, rect.center().y + 0.5), IMAGE, 14.0, MUTED);
        text(ui, pos2(rect.left() + 33.0, rect.center().y), Align2::LEFT_CENTER, "Select asset", regular(13.0), MUTED);
    } else {
        let thumb = Rect::from_center_size(pos2(rect.left() + 21.0, rect.center().y), vec2(18.0, 18.0));
        crate::media::paint(ui.painter(), &current, thumb, crate::model::ImageFit::Cover, 3.0);
        ui.painter().rect_stroke(thumb, 3.0, Stroke::new(1.0, Color32::from_rgb(0x34, 0x38, 0x3D)), StrokeKind::Outside);
        text(ui, pos2(rect.left() + 39.0, rect.center().y - 0.5), Align2::LEFT_CENTER, &crate::media::name(&current), regular(13.0), BRIGHT);
    }
    glyph(ui, pos2(rect.right() - 16.0, rect.center().y), CHEVRON_DOWN, 13.0, MUTED);
    if response.clicked() { open = !open; if open { ui.data_mut(|d| d.insert_temp(id.with("q"), String::new())); } }
    let mut picked = None;
    if open {
        let sources: Vec<String> = crate::media::sources(&app.project).into_iter()
            .filter(|s| matches!(crate::media::asset_kind(s), crate::media::AssetKind::Image)).collect();
        let mut query = ui.data(|d| d.get_temp::<String>(id.with("q")).unwrap_or_default());
        let pos = pos2(rect.left(), rect.bottom() + 5.0);
        let area = egui::Area::new(id.with("list")).order(egui::Order::Foreground).fixed_pos(pos).show(ui.ctx(), |ui| {
            if sources.is_empty() {
                let (r, _) = ui.allocate_exact_size(vec2(rect.width(), 165.0), Sense::hover());
                ui.painter().rect(r, 6.0, POPUP, Stroke::new(1.0, POPUP_BORDER), StrokeKind::Inside);
                glyph(ui, pos2(r.center().x, r.top() + 39.0), IMAGE, 15.0, MUTED);
                text(ui, pos2(r.center().x, r.top() + 64.0), Align2::CENTER_CENTER, "No assets yet", semibold(13.0), BRIGHT);
                text(ui, pos2(r.center().x, r.top() + 87.0), Align2::CENTER_CENTER, "Upload a file to use it here.", regular(12.0), MUTED);
                let b = Rect::from_center_size(pos2(r.center().x, r.top() + 120.0), vec2(127.0, 28.0));
                let br = ui.interact(b, id.with("upload_empty"), Sense::click());
                ui.painter().rect(b, 6.0, if br.hovered() { HOVER } else { POPUP }, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside);
                glyph(ui, pos2(b.left() + 19.0, b.center().y), UPLOAD, 13.0, BRIGHT);
                text(ui, pos2(b.left() + 34.0, b.center().y), Align2::LEFT_CENTER, "Upload asset", regular(13.0), BRIGHT);
                if br.clicked() { if let Some(s) = upload(app) { picked = Some(s); } }
                return;
            }
            let shown: Vec<&String> = sources.iter().filter(|s| crate::media::name(s).to_lowercase().contains(&query.to_lowercase())).collect();
            let h = if shown.is_empty() { 184.0 } else { 54.0 + 132.0 * shown.len().div_ceil(3) as f32 };
            let (r, _) = ui.allocate_exact_size(vec2(rect.width(), h), Sense::hover());
            ui.painter().rect(r, 6.0, POPUP, Stroke::new(1.0, POPUP_BORDER), StrokeKind::Inside);
            let search = Rect::from_min_size(r.min + vec2(9.0, 8.0), vec2(r.width() - 18.0, 32.0));
            let sid = id.with("search");
            frame(ui, search, true, false);
            glyph(ui, pos2(search.left() + 17.0, search.center().y), SEARCH, 14.0, MUTED);
            let inner = Rect::from_min_max(search.min + vec2(35.0, 1.0), search.max - vec2(8.0, 1.0));
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)));
            let edit = child.add_sized(inner.size(), egui::TextEdit::singleline(&mut query).id(sid).frame(false).font(regular(13.0)).text_color(BRIGHT)
                .hint_text(egui::RichText::new("Search assets").font(regular(14.5)).color(MUTED)).margin(egui::Margin::ZERO).vertical_align(egui::Align::Center));
            if !edit.has_focus() && !ui.data(|d| d.get_temp::<bool>(id.with("focused_once")).unwrap_or(false)) {
                edit.request_focus();
                ui.data_mut(|d| d.insert_temp(id.with("focused_once"), true));
            }
            if shown.is_empty() {
                glyph(ui, pos2(r.center().x, r.top() + 107.0), SEARCH_X, 15.0, MUTED);
                text(ui, pos2(r.center().x, r.top() + 134.0), Align2::CENTER_CENTER, "No matches", semibold(13.0), BRIGHT);
                text(ui, pos2(r.center().x, r.top() + 155.0), Align2::CENTER_CENTER, &format!("No file names match \"{query}\"."), regular(12.0), MUTED);
            }
            for (i, source) in shown.iter().enumerate() {
                let cell = Rect::from_min_size(pos2(r.left() + 7.0 + 104.0 * (i % 3) as f32, r.top() + 54.0 + 132.0 * (i / 3) as f32), vec2(100.0, 126.0));
                let cr = ui.interact(cell, id.with(("asset", i)), Sense::click());
                let on = **source == current;
                ui.painter().rect(cell, 6.0, if cr.hovered() || on { HOVER } else { POPUP }, Stroke::new(if on { 1.5 } else { 0.0 }, FOCUS), StrokeKind::Inside);
                // The thumbnail on a dark checkerboard.
                let thumb = Rect::from_min_size(cell.min + vec2(5.0, 5.0), vec2(cell.width() - 10.0, 91.0));
                ui.painter().rect_filled(thumb, 4.0, Color32::from_rgb(0x2A, 0x2D, 0x31));
                for k in 0..(thumb.width() / 6.0) as usize { for j in 0..(thumb.height() / 6.0) as usize { if (k + j) % 2 == 0 {
                    ui.painter().with_clip_rect(thumb).rect_filled(Rect::from_min_size(pos2(thumb.left() + 6.0 * k as f32, thumb.top() + 6.0 * j as f32), vec2(6.0, 6.0)), 0.0, Color32::from_rgb(0x22, 0x25, 0x29));
                }}}
                crate::media::paint(ui.painter(), source, thumb.shrink(5.0), crate::model::ImageFit::Contain, 2.0);
                if on {
                    let c = pos2(cell.right() - 17.0, cell.top() + 17.0);
                    ui.painter().circle_filled(c, 6.5, ACCENT);
                    glyph(ui, c, CHECK, 9.0, Color32::WHITE);
                }
                let clip = ui.painter().with_clip_rect(cell.shrink(4.0));
                clip.text(pos2(cell.center().x, cell.bottom() - 14.0), Align2::CENTER_CENTER, crate::media::name(source), regular(12.0), BRIGHT);
                if cr.clicked() { picked = Some((*source).clone()); }
            }
        });
        ui.data_mut(|d| d.insert_temp(id.with("q"), query));
        let pointer = ui.input(|i| i.pointer.interact_pos());
        let outside = ui.input(|i| i.pointer.any_pressed()) && !response.hovered() && pointer.is_some_and(|p| !area.response.rect.contains(p));
        if picked.is_some() || outside || ui.input(|i| i.key_pressed(egui::Key::Escape)) { open = false; }
    }
    if !open { ui.data_mut(|d| d.remove::<bool>(id.with("focused_once"))); }
    ui.data_mut(|d| d.insert_temp(open_id, open));
    if let Some(source) = &picked { app.project.scope().settings.insert(key.into(), source.clone()); }
    picked
}

/// The system's file dialog for an image; the file joins the project's media and comes back as its source.
pub fn upload(app: &mut FlowApp) -> Option<String> {
    let path = crate::file_dialog::FileDialog::new().add_filter("Images", &["png", "jpg", "jpeg", "webp", "gif", "svg", "bmp"]).pick_file()?;
    match crate::media::import_file(&path, &crate::media::storage_dir(app.path.as_deref())) {
        Ok(source) => {
            if !app.project.assets.contains(&source) { app.project.scope().assets.push(source.clone()); }
            Some(source)
        }
        Err(error) => { app.toast(error); None }
    }
}

/// The picker with its upload button at its right and, once an image is chosen, the bin above that button.
/// `label` is drawn 7 above the picker's top when given. Returns the picker's rect.
pub fn asset_row(app: &mut FlowApp, ui: &mut Ui, key: &str, label_text: &str, width: f32) -> Rect {
    let chosen = !get(&app.project, key, "").is_empty();
    let top = ui.cursor().top();
    let left = ui.cursor().left();
    let label_y = top + if chosen { 8.0 } else { 6.0 };
    text(ui, pos2(left, label_y), Align2::LEFT_CENTER, label_text, regular(13.0), MUTED);
    let field = Rect::from_min_size(pos2(left, top + if chosen { 25.0 } else { 19.0 }), vec2(width, 32.0));
    asset_select(app, ui, key, field);
    let up = icon_button(ui, pos2(field.right() + 20.0, field.center().y), UPLOAD, Id::new(("ff_upload", key)), "Upload asset");
    if up.clicked() { if let Some(source) = upload(app) { app.project.scope().settings.insert(key.into(), source); } }
    if chosen {
        let bin = icon_button(ui, pos2(field.right() + 22.0, top + 10.0), TRASH, Id::new(("ff_remove", key)), "Remove");
        if bin.clicked() { app.project.scope().settings.remove(key); }
    }
    ui.allocate_rect(Rect::from_min_max(pos2(left, top), pos2(field.right() + 36.0, field.bottom())), Sense::hover());
    field
}

// ---------------------------------------------------------------- colours

/// A colour setting's value: a theme colour's name, « #RRGGBB » / « #AARRGGBB », or empty (Unset).
pub fn color_of(p: &crate::model::Project, value: &str) -> Option<Color32> {
    let v = value.trim();
    if v.is_empty() { return None; }
    if v == "Transparent" { return Some(Color32::TRANSPARENT); }
    if let Some(c) = p.theme.colors.iter().find(|c| c.name == v) {
        return Some(Color32::from_rgba_unmultiplied(c.light[0], c.light[1], c.light[2], c.light[3]));
    }
    parse_hex(v)
}

/// « #RGB » is not a colour; « #RRGGBB » is opaque, « #AARRGGBB » carries its alpha first (Flutter's order).
pub fn parse_hex(v: &str) -> Option<Color32> {
    let h = v.trim().trim_start_matches('#');
    if !(h.len() == 6 || h.len() == 8) || !h.chars().all(|c| c.is_ascii_hexdigit()) { return None; }
    let n = u32::from_str_radix(h, 16).ok()?;
    let a = if h.len() == 8 { (n >> 24) as u8 } else { 255 };
    Some(Color32::from_rgba_unmultiplied((n >> 16) as u8, (n >> 8) as u8, n as u8, a))
}

pub fn hex8(c: Color32) -> String {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    format!("#{a:02X}{r:02X}{g:02X}{b:02X}")
}

/// The name a colour field shows: the theme colour's name, « Transparent », « White », « Black », or the hex.
pub fn color_name(p: &crate::model::Project, value: &str, unset: &str) -> String {
    let v = value.trim();
    if v.is_empty() { return unset.to_string(); }
    if p.theme.colors.iter().any(|c| c.name == v) { return v.to_string(); }
    match parse_hex(v).map(|c| c.to_srgba_unmultiplied()) {
        Some([_, _, _, 0]) => "Transparent".into(),
        Some([255, 255, 255, 255]) => "White".into(),
        Some([0, 0, 0, 255]) => "Black".into(),
        Some([r, g, b, 255]) => format!("#{r:02X}{g:02X}{b:02X}"),
        Some(c) => hex8(Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3])),
        None => v.to_string(),
    }
}

/// A checkerboard behind a translucent swatch.
pub fn swatch(ui: &Ui, rect: Rect, color: Option<Color32>, radius: f32) {
    let p = ui.painter();
    match color {
        Some(c) if c.a() == 255 => { p.rect_filled(rect, radius, c); }
        // Transparent in a field: the empty frame (the pop-up shows the checkerboard).
        Some(c) if c.a() == 0 && radius < 4.0 => {}
        Some(c) => {
            p.rect_filled(rect, radius, Color32::WHITE);
            let n = 4;
            let s = rect.width() / n as f32;
            for i in 0..n { for j in 0..n { if (i + j) % 2 == 1 {
                p.rect_filled(Rect::from_min_size(rect.min + vec2(s * i as f32, s * j as f32), vec2(s, s)), 0.0, Color32::from_gray(0xD6));
            }}}
            p.rect_filled(rect, radius, c);
        }
        None => {}
    }
    p.rect_stroke(rect, radius, Stroke::new(1.0, Color32::from_rgb(0x33, 0x38, 0x3E)), StrokeKind::Inside);
}

/// The 16 theme colours in the order the pop-up lists them.
pub fn project_colors(p: &crate::model::Project) -> Vec<(String, Color32)> {
    const ORDER: [&str; 16] = ["Primary", "Secondary", "Tertiary", "Alternate", "Primary Text", "Secondary Text", "Primary Background",
        "Secondary Background", "Accent 1", "Accent 2", "Accent 3", "Accent 4", "Success", "Warning", "Error", "Info"];
    let mut out: Vec<(String, Color32)> = ORDER.iter().filter_map(|n| p.theme.colors.iter().find(|c| c.name == *n))
        .map(|c| (c.name.clone(), Color32::from_rgba_unmultiplied(c.light[0], c.light[1], c.light[2], c.light[3]))).collect();
    let _ = &mut out;
    for c in &p.theme.colors { if !ORDER.contains(&c.name.as_str()) { out.push((c.name.clone(), Color32::from_rgba_unmultiplied(c.light[0], c.light[1], c.light[2], c.light[3]))); } }
    out
}

/// The colours last chosen in a colour pop-up (most recent first), kept with the project.
pub fn recent_colors(p: &crate::model::Project) -> Vec<Color32> {
    get(p, "colors.recent", "").split(',').filter_map(parse_hex).take(16).collect()
}

fn remember(p: &mut crate::model::Project, c: Color32) {
    let mut list: Vec<String> = get(p, "colors.recent", "").split(',').filter(|s| !s.is_empty()).map(str::to_string).collect();
    let h = hex8(c);
    list.retain(|x| *x != h);
    list.insert(0, h);
    list.truncate(16);
    p.settings.insert("colors.recent".into(), list.join(","));
}

/// A colour field bound to a setting in `rect`: the swatch (its value as a tooltip; a click opens the pop-up) and the
/// name (a click turns it into a hex field, « #AARRGGBB » selected, whose hex characters are applied on Enter or
/// when it is left). `unset` is what an empty value shows. `clear` adds a × that empties the value.
pub fn color_field(app: &mut FlowApp, ui: &mut Ui, key: &str, rect: Rect, default: &str, unset: &str, clear: bool) {
    color_field_at(app, ui, key, rect, default, unset, clear, rect.left() - 7.0)
}

/// The same with the pop-up's right edge at `popup_right` (the original opens it left of the row's first field).
#[allow(clippy::too_many_arguments)]
pub fn color_field_at(app: &mut FlowApp, ui: &mut Ui, key: &str, rect: Rect, default: &str, unset: &str, clear: bool, popup_right: f32) {
    let id = Id::new(("ff_color", key));
    let value = app.project.settings.get(key).cloned().unwrap_or_else(|| default.to_string());
    let color = color_of(&app.project, &value);
    let editing_id = id.with("editing");
    let editing = ui.data(|d| d.get_temp::<bool>(editing_id).unwrap_or(false));
    // The properties panel's colour field (crate::page_panel::color_row): hovered, its accent edge and the colour's
    // hex under it; its name ends in « ... » (01-page/31-hover-couleur).
    let panel = ui.data(|d| d.get_temp::<bool>(Id::new("color_field_panel"))).unwrap_or(false);
    let hovered = panel && ui.rect_contains_pointer(rect);
    frame(ui, rect, editing || hovered, false);
    if hovered && !editing {
        let hex = color.map(|c| { let [r, g, b, a] = c.to_srgba_unmultiplied(); if a == 255 { format!("#{r:02X}{g:02X}{b:02X}") } else { hex8(c) } }).unwrap_or_default();
        // Over the field's own name and buttons: no hover response of its own, the pointer's place is enough.
        if ui.input(|i| i.pointer.time_since_last_movement()) >= 0.35 && !hex.is_empty() {
            crate::setup_kit::tooltip_under(ui, rect.translate(vec2(0.0, 3.0)), id.with("panel-hover"), &hex);
        } else { ui.ctx().request_repaint_after(std::time::Duration::from_millis(60)); }
    }
    let sw = Rect::from_center_size(pos2(rect.left() + 17.0, rect.center().y), vec2(14.0, 14.0));
    swatch(ui, sw, color.or(Some(Color32::TRANSPARENT)).filter(|_| color.is_some()), 3.0);
    if color.is_none() { ui.painter().rect_stroke(sw, 3.0, Stroke::new(1.0, Color32::from_rgb(0x33, 0x38, 0x3E)), StrokeKind::Inside); }
    let swatch_response = ui.interact(sw.expand(4.0), id.with("swatch"), Sense::click());
    if !panel { tip(ui, &swatch_response, &color.map(hex8).unwrap_or_default()); }
    let name_rect = Rect::from_min_max(pos2(rect.left() + 32.0, rect.top() + 1.0), pos2(rect.right() - if clear { 28.0 } else { 8.0 }, rect.bottom() - 1.0));
    if editing {
        let buf_id = id.with("buffer");
        let mut buffer = ui.data(|d| d.get_temp::<String>(buf_id)).unwrap_or_default();
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(name_rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
        let out = egui::TextEdit::singleline(&mut buffer).id(id.with("hex")).frame(false).font(regular(13.0)).text_color(BRIGHT)
            .hint_text(egui::RichText::new("Hex value…").font(regular(13.0)).color(MUTED)).margin(egui::Margin::ZERO).vertical_align(egui::Align::Center)
            .desired_width(name_rect.width()).show(&mut child);
        let filtered: String = buffer.chars().filter(|c| c.is_ascii_hexdigit() || *c == '#').collect();
        let mut buffer = filtered;
        if !out.response.has_focus() && !ui.data(|d| d.get_temp::<bool>(id.with("focused")).unwrap_or(false)) {
            out.response.request_focus();
            let mut state = out.state.clone();
            state.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(buffer.chars().count()))));
            state.store(ui.ctx(), out.response.id);
            ui.data_mut(|d| d.insert_temp(id.with("focused"), true));
        } else if (out.response.lost_focus() || ui.input(|i| i.key_pressed(egui::Key::Enter))) && ui.data(|d| d.get_temp::<bool>(id.with("focused")).unwrap_or(false)) {
            let hex = buffer.trim_start_matches('#');
            if let Some(c) = parse_hex(hex) {
                app.project.scope().settings.insert(key.into(), hex8(c));
                remember(app.project.scope(), c);
            }
            ui.data_mut(|d| { d.remove::<bool>(editing_id); d.remove::<bool>(id.with("focused")); d.remove::<String>(buf_id); });
            ui.memory_mut(|m| m.surrender_focus(id.with("hex")));
            buffer.clear();
        }
        ui.data_mut(|d| d.insert_temp(buf_id, buffer));
    } else {
        let mut shown = color_name(&app.project, &value, unset);
        if panel && width(ui, &shown) > name_rect.width() {
            while shown.chars().count() > 1 && width(ui, &format!("{shown}...")) > name_rect.width() { shown.pop(); }
            shown = format!("{}...", shown.trim_end());
        }
        let clip = ui.painter().with_clip_rect(name_rect);
        clip.text(pos2(name_rect.left(), rect.center().y - 0.5), Align2::LEFT_CENTER, &shown, regular(13.0), if value.trim().is_empty() { MUTED } else { BRIGHT });
        let name_response = ui.interact(name_rect, id.with("name"), Sense::click());
        if name_response.clicked() {
            // The panel's shows an opaque colour as « #f1f4f8 » (01-page/67-couleur-selecteur).
            let start = match color.map(|c| c.to_srgba_unmultiplied()) {
                Some([r, g, b, 255]) if panel => format!("#{r:02x}{g:02x}{b:02x}"),
                _ => color.map(hex8).unwrap_or_else(|| "#00000000".into()),
            };
            ui.data_mut(|d| { d.insert_temp(editing_id, true); d.insert_temp(id.with("buffer"), start); d.remove::<bool>(id.with("focused")); });
        }
    }
    if clear && !value.trim().is_empty() {
        let x = icon_button(ui, pos2(rect.right() - 15.0, rect.center().y), CLOSE, id.with("clear"), "");
        if x.clicked() { app.project.scope().settings.insert(key.into(), String::new()); }
    }
    let popup_id = id.with("popup");
    if swatch_response.clicked() { ui.data_mut(|d| { let open = d.get_temp::<bool>(popup_id).unwrap_or(false); d.insert_temp(popup_id, !open); }); }
    if ui.data(|d| d.get_temp::<bool>(popup_id).unwrap_or(false)) {
        let open = color_popup(app, ui, key, popup_id, rect, &value, popup_right);
        if !open { ui.data_mut(|d| d.remove::<bool>(popup_id)); }
    }
}

fn width(ui: &Ui, s: &str) -> f32 { ui.painter().layout_no_wrap(s.to_string(), regular(13.0), BRIGHT).size().x }

/// The square's and the bars' colours: gamma-space HSV (what is shown is what is picked).
fn hue_color(h: f32, s: f32, v: f32) -> Color32 { hsv_color(h, s.min(1.0), v.min(1.0), 1.0) }

/// A colour of the square and bars: HSV over the sRGB channels, as Flutter's HSVColor (h, s, v in 0..1).
fn hsv_color(h: f32, s: f32, v: f32, a: f32) -> Color32 {
    let h6 = (h.rem_euclid(1.0)) * 6.0;
    let c = v * s;
    let x = c * (1.0 - ((h6 % 2.0) - 1.0).abs());
    let (r, g, b) = match h6 as u32 { 0 => (c, x, 0.0), 1 => (x, c, 0.0), 2 => (0.0, c, x), 3 => (0.0, x, c), 4 => (x, 0.0, c), _ => (c, 0.0, x) };
    let m = v - c;
    let q = |f: f32| ((f + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgba_unmultiplied(q(r), q(g), q(b), (a * 255.0).round().clamp(0.0, 255.0) as u8)
}

fn hsv_of(c: Color32) -> (f32, f32, f32) {
    let [r, g, b, _] = c.to_srgba_unmultiplied().map(|x| x as f32 / 255.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let d = max - min;
    let h = (if d == 0.0 { 0.0 } else if max == r { ((g - b) / d).rem_euclid(6.0) } else if max == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 }) / 6.0;
    (h, if max == 0.0 { 0.0 } else { d / max }, max)
}

/// The colour pop-up, left of the field: Custom (saturation/value square, hue and opacity bars, HEX/HSL/RGB, the
/// value and its opacity, Recent and Project colors) and Theme (search and the theme's colours). Returns whether it
/// stays open.
fn color_popup(app: &mut FlowApp, ui: &mut Ui, key: &str, id: Id, field: Rect, value: &str, popup_right: f32) -> bool {
    let tab_id = id.with("tab");
    // The properties panel's opens on Theme for a theme colour (01-page/68-couleur-palette).
    let panel = ui.data(|d| d.get_temp::<bool>(Id::new("color_field_panel"))).unwrap_or(false);
    let first = if panel && app.project.theme.colors.iter().any(|c| c.name == value) { 1 } else { 0 };
    let mut tab = ui.data(|d| d.get_temp::<usize>(tab_id).unwrap_or(first));
    let current = color_of(&app.project, value).unwrap_or(Color32::TRANSPARENT);
    let hsv_id = id.with("hsv");
    // An Unset colour opens on the last colour picked in a pop-up (the original's picker keeps it).
    let last_id = Id::new("ff_color_last");
    let start = if value.trim().is_empty() { ui.data(|d| d.get_temp::<Color32>(last_id)).unwrap_or(current) } else { current };
    let (mut h, mut s, mut v) = ui.data(|d| d.get_temp::<(f32, f32, f32)>(hsv_id)).unwrap_or_else(|| hsv_of(start));
    let mut alpha = current.a();
    // The panel's Theme list is as high as the colours the search keeps (72-couleur-recherche-sec).
    let theme_rows = if panel {
        let q = ui.data(|d| d.get_temp::<String>(id.with("theme_q"))).unwrap_or_default().to_lowercase();
        project_colors(&app.project).iter().filter(|(n, _)| n.to_lowercase().contains(&q)).count()
    } else { 16 };
    let size = if tab == 0 { vec2(288.0, 506.0) } else { vec2(288.0, (95.0 + 32.0 * theme_rows as f32).min(416.0)) };
    // Under the window's bottom bar the pop-up moves up (the original keeps it 58 above the window's edge).
    let screen = ui.ctx().content_rect();
    // Beside its field (a pop-up placed right of it), the original lifts it 55 above the field.
    let beside = popup_right > field.right();
    let top = if panel { (field.top() - 13.0).min(screen.bottom() - 10.0 - size.y) }
        else if beside { field.top() - 55.0 } else { (field.top() - 12.0).min(screen.bottom() - 58.0 - size.y) };
    let pos = pos2(popup_right - size.x, top);
    let mut keep = true;
    let mut chosen: Option<String> = None;
    let mut dragged = false;
    let area = egui::Area::new(id.with("area")).order(egui::Order::Foreground).fixed_pos(pos).show(ui.ctx(), |ui| {
        let (r, _) = ui.allocate_exact_size(size, Sense::hover());
        ui.painter().rect(r, 8.0, POPUP, Stroke::new(1.0, POPUP_BORDER), StrokeKind::Inside);
        let tabs = Rect::from_min_size(r.min + vec2(12.0, 10.0), vec2(150.0, 30.0));
        if let Some(t) = segmented(ui, id.with("tabs"), tabs, &["Custom", "Theme"], tab, semibold(13.0)) { tab = t; }
        if tab == 0 {
            let pip = icon_button(ui, pos2(r.left() + 234.0, r.top() + 25.0), PIPETTE, id.with("pipette"), "Pick from screen");
            if let Some(c) = crate::color_sampler::sample(ui, id.with("sample"), current.to_srgba_unmultiplied(), pip.clicked()) {
                chosen = Some(hex8(Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3])));
            }
        }
        // The panel's Theme tab: « Clear » unsets the colour (70-hover-pipette).
        if panel && tab == 1 && icon_button(ui, pos2(r.left() + 234.0, r.top() + 25.0), ERASER, id.with("clear"), "Clear").clicked() {
            chosen = Some(String::new());
        }
        if icon_button(ui, pos2(r.left() + 266.0, r.top() + 25.0), CLOSE, id.with("close"), "").clicked() { keep = false; }
        if tab == 0 {
            // Saturation / value.
            let sq = Rect::from_min_size(r.min + vec2(12.0, 48.0), vec2(264.0, 167.0));
            let mut mesh = egui::Mesh::default();
            let n = 16;
            for j in 0..=n { for i in 0..=n {
                let (fs, fv) = (i as f32 / n as f32, 1.0 - j as f32 / n as f32);
                let c = hue_color(h, fs, fv);
                mesh.colored_vertex(pos2(sq.left() + sq.width() * fs, sq.top() + sq.height() * (1.0 - fv)), c);
            }}
            for j in 0..n { for i in 0..n {
                let a = (j * (n + 1) + i) as u32;
                mesh.add_triangle(a, a + 1, a + n as u32 + 1);
                mesh.add_triangle(a + 1, a + n as u32 + 2, a + n as u32 + 1);
            }}
            ui.painter().add(egui::Shape::mesh(mesh));
            // Its rounded corners.
            ui.painter().rect_stroke(sq.expand(3.0), 9.0, Stroke::new(6.0, POPUP), StrokeKind::Middle);
            let sr = ui.interact(sq, id.with("sv"), Sense::click_and_drag());
            if let Some(p) = sr.interact_pointer_pos().filter(|_| sr.dragged() || sr.clicked()) {
                s = ((p.x - sq.left()) / sq.width()).clamp(0.0, 1.0);
                v = 1.0 - ((p.y - sq.top()) / sq.height()).clamp(0.0, 1.0);
                dragged = true;
                if alpha == 0 { alpha = 255; }
                chosen = Some(hex8(hsv_color(h, s, v, alpha as f32 / 255.0)));
            }
            let knob = pos2(sq.left() + sq.width() * s, sq.top() + sq.height() * (1.0 - v));
            ui.painter().with_clip_rect(sq).circle_stroke(knob, 7.0, Stroke::new(2.0, Color32::WHITE));
            // The colour itself, then the hue and opacity bars.
            let sw = Rect::from_min_size(r.min + vec2(13.0, 231.0), vec2(30.0, 30.0));
            swatch(ui, sw, Some(current), 5.0);
            let hue_bar = Rect::from_min_size(r.min + vec2(53.0, 229.0), vec2(223.0, 12.0));
            let mut mesh = egui::Mesh::default();
            for i in 0..=12 { let f = i as f32 / 12.0; let c = hue_color(f, 1.09, 1.1);
                mesh.colored_vertex(pos2(hue_bar.left() + hue_bar.width() * f, hue_bar.top()), c);
                mesh.colored_vertex(pos2(hue_bar.left() + hue_bar.width() * f, hue_bar.bottom()), c); }
            for i in 0..12u32 { mesh.add_triangle(2 * i, 2 * i + 1, 2 * i + 2); mesh.add_triangle(2 * i + 1, 2 * i + 3, 2 * i + 2); }
            ui.painter().add(egui::Shape::mesh(mesh));
            let hr = ui.interact(hue_bar.expand(4.0), id.with("hue"), Sense::click_and_drag());
            if let Some(p) = hr.interact_pointer_pos().filter(|_| hr.dragged() || hr.clicked()) {
                h = ((p.x - hue_bar.left()) / hue_bar.width()).clamp(0.0, 1.0);
                dragged = true;
                if alpha == 0 { alpha = 255; }
                chosen = Some(hex8(hsv_color(h, s, v, alpha as f32 / 255.0)));
            }
            ui.painter().circle(pos2(hue_bar.left() + hue_bar.width() * h, hue_bar.center().y), 6.0, hue_color(h, 1.09, 1.1), Stroke::new(2.0, Color32::WHITE));
            let op = Rect::from_min_size(r.min + vec2(53.0, 249.0), vec2(223.0, 12.0));
            ui.painter().rect_filled(op, 6.0, Color32::from_gray(0xB4));
            for k in 0..(op.width() / 6.0) as usize { for j in 0..2 { if (k + j) % 2 == 0 {
                ui.painter().with_clip_rect(op).rect_filled(Rect::from_min_size(pos2(op.left() + 6.0 * k as f32, op.top() + 6.0 * j as f32), vec2(6.0, 6.0)), 0.0, Color32::from_gray(0xA2));
            }}}
            let opaque = hsv_color(h, s, v, 1.0);
            let mut mesh = egui::Mesh::default();
            mesh.colored_vertex(op.left_top(), Color32::TRANSPARENT); mesh.colored_vertex(op.left_bottom(), Color32::TRANSPARENT);
            mesh.colored_vertex(op.right_top(), opaque); mesh.colored_vertex(op.right_bottom(), opaque);
            mesh.add_triangle(0, 1, 2); mesh.add_triangle(1, 3, 2);
            ui.painter().add(egui::Shape::mesh(mesh));
            let or = ui.interact(op.expand(4.0), id.with("opacity"), Sense::click_and_drag());
            if let Some(p) = or.interact_pointer_pos().filter(|_| or.dragged() || or.clicked()) {
                alpha = (((p.x - op.left()) / op.width()).clamp(0.0, 1.0) * 255.0).round() as u8;
                dragged = true;
                chosen = Some(hex8(Color32::from_rgba_unmultiplied(opaque.r(), opaque.g(), opaque.b(), alpha)));
            }
            ui.painter().circle(pos2(op.left() + op.width() * alpha as f32 / 255.0, op.center().y), 6.0, if alpha == 0 { Color32::from_gray(0xC8) } else { opaque }, Stroke::new(2.0, Color32::WHITE));
            // Format, value, opacity.
            let fmt_id = id.with("format");
            let format = ui.data(|d| d.get_temp::<String>(fmt_id)).unwrap_or_else(|| "HEX".into());
            let fr = Rect::from_min_size(r.min + vec2(12.0, 276.0), vec2(72.0, 30.0));
            if panel { ui.data_mut(|d| d.insert_temp(Id::new("dropdown_list_width"), 119.0_f32)); }
            if let Some(f) = dropdown(ui, id.with("fmt"), fr, &format, "", &["HEX".into(), "RGB".into(), "HSL".into()], None) { ui.data_mut(|d| d.insert_temp(fmt_id, f)); }
            ui.data_mut(|d| d.remove::<f32>(Id::new("dropdown_list_width")));
            let vr = Rect::from_min_size(r.min + vec2(91.0, 276.0), vec2(125.0, 30.0));
            frame(ui, vr, false, false);
            let [cr, cg, cb, _] = current.to_srgba_unmultiplied();
            let shown = match format.as_str() {
                "RGB" => format!("{cr}, {cg}, {cb}"),
                "HSL" => { let (hh, ss, ll) = hsl(current); format!("{hh}, {ss}%, {ll}%") }
                _ => format!("{cr:02X}{cg:02X}{cb:02X}"),
            };
            if format == "HEX" { text(ui, pos2(vr.left() + 10.0, vr.center().y), Align2::LEFT_CENTER, "#", regular(13.0), MUTED); }
            text(ui, pos2(vr.left() + if format == "HEX" { 19.0 } else { 10.0 }, vr.center().y), Align2::LEFT_CENTER, &shown, regular(13.0), BRIGHT);
            let pr = Rect::from_min_size(r.min + vec2(223.0, 276.0), vec2(53.0, 30.0));
            frame(ui, pr, false, false);
            text(ui, pos2(pr.left() + 9.0, pr.center().y), Align2::LEFT_CENTER, &format!("{}", (alpha as f32 / 255.0 * 100.0).round() as u32), regular(13.0), BRIGHT);
            text(ui, pos2(pr.right() - 13.0, pr.center().y), Align2::CENTER_CENTER, "%", regular(12.0), MUTED);
            // Recent and project colours.
            text(ui, pos2(r.left() + 12.0, r.top() + 326.0), Align2::LEFT_CENTER, "Recent", regular(12.0), MUTED);
            let recent = recent_colors(&app.project);
            for (i, c) in recent.iter().enumerate() {
                let cell = Rect::from_center_size(pos2(r.left() + 25.0 + 33.0 * (i % 8) as f32, r.top() + 353.0 + 33.0 * (i / 8) as f32), vec2(20.0, 20.0));
                let cr = ui.interact(cell.expand(3.0), id.with(("recent", i)), Sense::click());
                swatch(ui, cell, Some(*c), 4.0);
                if *c == current && value.starts_with('#') { ui.painter().rect_stroke(cell.expand(3.0), 6.0, Stroke::new(1.5, FOCUS), StrokeKind::Inside); }
                if cr.clicked() { chosen = Some(hex8(*c)); }
            }
            text(ui, pos2(r.left() + 12.0, r.top() + 421.0), Align2::LEFT_CENTER, "Project colors", regular(12.0), MUTED);
            for (i, (name, c)) in project_colors(&app.project).iter().take(16).enumerate() {
                let cell = Rect::from_center_size(pos2(r.left() + 25.0 + 33.0 * (i % 8) as f32, r.top() + 449.0 + 33.0 * (i / 8) as f32), vec2(20.0, 20.0));
                let cr = ui.interact(cell.expand(3.0), id.with(("project", i)), Sense::click());
                swatch(ui, cell, Some(*c), 4.0);
                if name == value { ui.painter().rect_stroke(cell.expand(3.0), 6.0, Stroke::new(1.5, FOCUS), StrokeKind::Inside); }
                tip(ui, &cr, name);
                if cr.clicked() { chosen = Some(name.clone()); }
            }
        } else {
            let qid = id.with("theme_q");
            let mut query = ui.data(|d| d.get_temp::<String>(qid)).unwrap_or_default();
            let sr = Rect::from_min_size(r.min + vec2(12.0, 48.0), vec2(264.0, 32.0));
            frame(ui, sr, true, false);
            glyph(ui, pos2(sr.left() + 18.0, sr.center().y), SEARCH, 13.0, MUTED);
            let inner = Rect::from_min_max(sr.min + vec2(36.0, 1.0), sr.max - vec2(8.0, 1.0));
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)));
            let edit = child.add_sized(inner.size(), egui::TextEdit::singleline(&mut query).id(id.with("theme_search")).frame(false).font(regular(13.0))
                .text_color(BRIGHT).hint_text(egui::RichText::new("Search theme colors").font(regular(13.0)).color(MUTED)).margin(egui::Margin::ZERO).vertical_align(egui::Align::Center));
            let focus_once = id.with("theme_focus");
            if !ui.data(|d| d.get_temp::<bool>(focus_once).unwrap_or(false)) { edit.request_focus(); ui.data_mut(|d| d.insert_temp(focus_once, true)); }
            ui.data_mut(|d| d.insert_temp(qid, query.clone()));
            let list = Rect::from_min_max(r.min + vec2(4.0, 86.0), r.max - vec2(4.0, 6.0));
            let colors: Vec<(String, Color32)> = project_colors(&app.project).into_iter().filter(|(n, _)| n.to_lowercase().contains(&query.to_lowercase())).collect();
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(list).layout(egui::Layout::top_down(egui::Align::Min)));
            child.set_clip_rect(list);
            egui::ScrollArea::vertical().id_salt(id.with("theme_list")).max_height(list.height()).auto_shrink([false, true]).show(&mut child, |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                for (i, (name, c)) in colors.into_iter().enumerate() {
                    let (row, rr) = ui.allocate_exact_size(vec2(list.width() - 8.0, 32.0), Sense::click());
                    // Searching, the first colour kept is the one Enter picks (72-couleur-recherche-sec).
                    let first = panel && i == 0 && !query.is_empty();
                    if rr.hovered() || name == value || first { ui.painter().rect_filled(row, 4.0, HOVER); }
                    if first && ui.input(|i| i.key_pressed(egui::Key::Enter)) { chosen = Some(name.clone()); }
                    swatch(ui, Rect::from_center_size(pos2(row.left() + 27.0, row.center().y), vec2(14.0, 14.0)), Some(c), 3.0);
                    text(ui, pos2(row.left() + 44.0, row.center().y), Align2::LEFT_CENTER, &name, regular(13.0), BRIGHT);
                    // The theme's own bytes (a translucent colour loses precision through Color32).
                    let [cr, cg, cb, _] = app.project.theme.colors.iter().find(|t| t.name == name).map(|t| t.light).unwrap_or_else(|| c.to_srgba_unmultiplied());
                    let picked = panel && name == value;
                    text(ui, pos2(row.right() - if picked { 25.0 } else { 7.0 }, row.center().y), Align2::RIGHT_CENTER, &format!("#{cr:02X}{cg:02X}{cb:02X}"), regular(12.0), MUTED);
                    if picked { glyph(ui, pos2(row.right() - 12.0, row.center().y), CHECK, 12.0, Color32::from_rgb(0x6A, 0x5F, 0xF0)); }
                    if rr.clicked() { chosen = Some(name.clone()); }
                }
            });
        }
    });
    ui.data_mut(|d| { d.insert_temp(tab_id, tab); d.insert_temp(hsv_id, (h, s, v)); });
    // A colour picked from a list (not dragged): the square and bars follow it.
    if chosen.is_some() && !dragged { ui.data_mut(|d| d.remove::<(f32, f32, f32)>(hsv_id)); }
    if let Some(c) = chosen {
        if let Some(col) = color_of(&app.project, &c) {
            if c.starts_with('#') { remember(app.project.scope(), col); }
            ui.data_mut(|d| d.insert_temp(last_id, col));
        }
        app.project.scope().settings.insert(key.into(), c);
    }
    let pointer = ui.input(|i| i.pointer.interact_pos());
    let pressed_outside = ui.input(|i| i.pointer.any_pressed()) && pointer.is_some_and(|p| !area.response.rect.contains(p) && !field.contains(p));
    if pressed_outside || ui.input(|i| i.key_pressed(egui::Key::Escape)) { keep = false; }
    if !keep { ui.data_mut(|d| { d.remove::<usize>(tab_id); d.remove::<(f32, f32, f32)>(hsv_id); d.remove::<bool>(id.with("theme_focus")); d.remove::<String>(id.with("theme_q")); }); }
    keep
}

fn hsl(c: Color32) -> (u32, u32, u32) {
    let [r, g, b, _] = c.to_srgba_unmultiplied().map(|x| x as f32 / 255.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let l = (max + min) / 2.0;
    let d = max - min;
    let s = if d == 0.0 { 0.0 } else { d / (1.0 - (2.0 * l - 1.0).abs()) };
    let h = if d == 0.0 { 0.0 } else if max == r { 60.0 * (((g - b) / d) % 6.0) } else if max == g { 60.0 * ((b - r) / d + 2.0) } else { 60.0 * ((r - g) / d + 4.0) };
    (((h + 360.0) % 360.0).round() as u32, (s * 100.0).round() as u32, (l * 100.0).round() as u32)
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_filtered_and_settled_like_the_original() {
        let dec = Digits { decimal: true, max_digits: 18 };
        let int = Digits { decimal: false, max_digits: 18 };
        assert_eq!(filter_number("abc-1.5x", dec), "1.5");
        assert_eq!(filter_number("ab-12.5x", int), "125");
        assert_eq!(filter_number("1234567890123456789012", int), "123456789012345678");
        assert_eq!(settle_number("200", dec), "200.0");
        assert_eq!(settle_number("56.5", dec), "56.5");
        assert_eq!(settle_number("1500", int), "1500");
        assert_eq!(settle_number("123456789012345678", int), "");
        assert_eq!(settle_number("", int), "");
    }

    #[test]
    fn colours_read_and_name_like_the_original() {
        let p = crate::model::project_from_template("Blank", "t");
        assert_eq!(color_name(&p, "#00000000", "Unset"), "Transparent");
        assert_eq!(color_name(&p, "", "Unset"), "Unset");
        assert_eq!(color_name(&p, "#FFFFFFFF", "Unset"), "White");
        assert_eq!(color_name(&p, "Primary", "Unset"), "Primary");
        assert_eq!(color_name(&p, "#FFFF0000", "Unset"), "#FF0000");
        assert_eq!(parse_hex("FF0000"), Some(Color32::from_rgb(255, 0, 0)));
        assert_eq!(parse_hex("12"), None);
        assert_eq!(hex8(Color32::from_rgb(255, 0, 0)), "#FFFF0000");
        for c in [Color32::from_rgb(0x4B, 0x39, 0xEF), Color32::from_rgb(0xE1, 0x3C, 0x13), Color32::WHITE, Color32::BLACK] {
            let (h, s, v) = hsv_of(c);
            assert_eq!(hsv_color(h, s, v, 1.0), c);
        }
        let order: Vec<String> = project_colors(&p).into_iter().map(|(n, _)| n).collect();
        assert_eq!(&order[12..16], ["Success", "Warning", "Error", "Info"]);
    }
}
