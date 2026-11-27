use super::{bold, glyph, goto, icon, lucide, regular, row, semibold, text, wrapped, BODY, NOTE, SECTION};
use egui::{pos2, vec2, Align2, Color32, FontId, Id, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui};
use fullapp_theme::{color, Paint, Role};

pub fn filled_card(ui: &Ui, rect: Rect) {
    ui.painter().rect(rect, 10, color(ui, Role::FormCard), Stroke::new(1.0, color(ui, Role::FormChipEdge)), StrokeKind::Inside);
}

pub fn card_frame(ui: &Ui, rect: Rect) {
    ui.painter().rect(rect, 10, Color32::TRANSPARENT, Stroke::new(1.0, color(ui, Role::FormCardEdge)), StrokeKind::Inside);
}

pub fn card(ui: &mut Ui, left: f32, right: f32, h: f32) -> Rect {
    let r = row(ui, h);
    let rect = Rect::from_min_max(pos2(left, r.top()), pos2(right, r.bottom()));
    card_frame(ui, rect);
    rect
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct FoldCardStyle { pub title_cy: f32, pub folded: f32 }

impl FoldCardStyle {
    pub const INTEGRATIONS: Self = Self { title_cy: 26.5, folded: 51.0 };
    pub const PLATFORMS: Self = Self { title_cy: 27.0, folded: 52.0 };
}

pub fn fold_card(ui: &mut Ui, id: Id, x: f32, right: f32, title: &str, description: Option<&str>, content: impl FnOnce(&mut Ui, f32)) -> bool {
    fold_card_with(ui, id, x, right, title, description, true, FoldCardStyle::INTEGRATIONS, content)
}

#[allow(clippy::too_many_arguments)]
pub fn fold_card_with(ui: &mut Ui, id: Id, x: f32, right: f32, title: &str, description: Option<&str>, open_default: bool, style: FoldCardStyle, content: impl FnOnce(&mut Ui, f32)) -> bool {
    let mut open = ui.ctx().data(|d| d.get_temp::<bool>(id).unwrap_or(open_default));
    let top = ui.cursor().top();
    let cy = top + style.title_cy;
    let t = text(ui, pos2(x + 24.0, cy), Align2::LEFT_CENTER, title, bold(13.6), color(ui, Role::FormText));
    let chevron_at = pos2(t.right() + 13.5, cy + 0.5);
    let hit = Rect::from_min_max(t.min, pos2(chevron_at.x + 7.0, t.max.y)).expand(3.0);
    let resp = ui.interact(hit, id.with("fold"), Sense::click());
    let g = if open { icon::CHEVRON_DOWN } else { icon::CHEVRON_RIGHT };
    text(ui, chevron_at, Align2::CENTER_CENTER, &g.to_string(), lucide(13.0), color(ui, if resp.hovered() { Role::FormText } else { Role::FormTextMuted }));
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if resp.clicked() { open = !open; ui.ctx().data_mut(|d| d.insert_temp(id, open)); }
    if open {
        if let Some(d) = description { text(ui, pos2(x + 24.0, top + 50.0), Align2::LEFT_CENTER, d, regular(BODY), color(ui, Role::FormTextMuted)); }
        content(ui, top);
    } else {
        goto(ui, top + style.folded);
    }
    let bottom = ui.cursor().top();
    ui.painter().rect_stroke(Rect::from_min_max(pos2(x, top), pos2(right, bottom)), 10, Stroke::new(1.0, color(ui, Role::FormCardEdge)), StrokeKind::Inside);
    open
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct FoldingCard {
    pub head: f32,
    pub bold: bool,
    pub title_size: f32,
    pub spacing: f32,
    pub title_dy: f32,
    pub chevron_dy: f32,
    pub after_title: f32,
    pub help_gap: f32,
    pub folded_pad: f32,
}

impl FoldingCard {
    pub const AUTHENTICATION: Self = Self { head: 17.0, bold: false, title_size: SECTION, spacing: -0.55, title_dy: 0.0, chevron_dy: 0.5, after_title: 0.0, help_gap: 3.5, folded_pad: 14.0 };
    pub const LIBRARY: Self = Self { head: 16.0, bold: false, title_size: 14.0, spacing: 0.0, title_dy: 1.5, chevron_dy: 1.5, after_title: 0.0, help_gap: 6.0, folded_pad: 16.0 };
    pub const WEB_DEPLOYMENT: Self = Self { head: 16.5, bold: true, title_size: SECTION, spacing: 0.0, title_dy: 0.0, chevron_dy: 0.5, after_title: -0.5, help_gap: 5.0, folded_pad: 16.0 };
}

#[allow(clippy::too_many_arguments)]
pub fn folding_card(ui: &mut Ui, x: f32, width: f32, id: Id, title: &str, help: &str, open_default: bool, pad: f32, style: FoldingCard, content: impl FnOnce(&mut Ui, f32)) -> Rect {
    let top = ui.cursor().top();
    let fold_id = id.with("open");
    let mut open = ui.ctx().data(|d| d.get_temp::<bool>(fold_id).unwrap_or(open_default));
    let edge = ui.painter().add(egui::Shape::Noop);
    ui.add_space(style.head);
    let r = row(ui, 20.0);
    let ix = x + 24.0;
    let cy = r.center().y + style.title_dy;
    let font = if style.bold { bold(style.title_size) } else { semibold(style.title_size) };
    let ink = color(ui, Role::FormText);
    let muted = color(ui, Role::FormTextMuted);
    let t = if style.spacing == 0.0 {
        text(ui, pos2(ix, cy), Align2::LEFT_CENTER, title, font, ink)
    } else {
        let mut job = egui::text::LayoutJob::default();
        job.append(title, 0.0, egui::TextFormat { font_id: font, color: ink, extra_letter_spacing: style.spacing, ..Default::default() });
        let galley = ui.fonts_mut(|f| f.layout_job(job));
        let t = Rect::from_min_size(pos2(ix, cy - galley.size().y / 2.0), galley.size());
        ui.painter().galley(t.min, galley, ink);
        t
    };
    let c = text(ui, pos2(t.right() + 13.0, r.center().y + style.chevron_dy), Align2::CENTER_CENTER,
        &(if open { icon::CHEVRON_DOWN } else { icon::CHEVRON_RIGHT }).to_string(), lucide(13.0), muted);
    let resp = ui.interact(t.union(c).expand(3.0), id.with("fold"), Sense::click());
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if resp.clicked() { open = !open; ui.ctx().data_mut(|d| d.insert_temp(fold_id, open)); }
    if style.after_title != 0.0 { ui.add_space(style.after_title); }
    if open {
        if !help.is_empty() {
            ui.add_space(style.help_gap);
            let r = row(ui, 17.0);
            text(ui, pos2(ix, r.center().y), Align2::LEFT_CENTER, help, regular(BODY), muted);
        }
        content(ui, ix);
    }
    ui.add_space(if open { pad } else { style.folded_pad });
    let rect = Rect::from_min_max(pos2(x, top), pos2(x + width, ui.cursor().top()));
    ui.painter().set(edge, egui::Shape::rect_stroke(rect, 10, Stroke::new(1.0, color(ui, Role::FormCardLine)), StrokeKind::Inside));
    rect
}

pub fn fold_section(ui: &mut Ui, id: Id, card: Rect, x: f32, title: &str) -> (bool, f32) {
    let mut open = ui.ctx().data(|d| d.get_temp::<bool>(id).unwrap_or(true));
    let top = ui.cursor().top();
    ui.painter().with_clip_rect(card).hline(card.x_range(), top, Stroke::new(1.0, color(ui, Role::FormRule)));
    let cy = top + 22.5;
    let t = text(ui, pos2(x, cy), Align2::LEFT_CENTER, title, bold(14.2), color(ui, Role::FormText));
    let chevron_at = pos2(t.right() + 13.0, cy + 0.5);
    let hit = Rect::from_min_max(t.min, pos2(chevron_at.x + 7.0, t.max.y)).expand(3.0);
    let resp = ui.interact(hit, id.with("fold"), Sense::click());
    let g = if open { icon::CHEVRON_DOWN } else { icon::CHEVRON_RIGHT };
    text(ui, chevron_at, Align2::CENTER_CENTER, &g.to_string(), lucide(13.0), color(ui, if resp.hovered() { Role::FormText } else { Role::FormTextMuted }));
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if resp.clicked() { open = !open; ui.ctx().data_mut(|d| d.insert_temp(id, open)); }
    (open, top)
}

pub fn general_card(ui: &mut Ui, id: &str, title: &str, help: &str, content: impl FnOnce(&mut Ui)) -> bool {
    let fold = Id::new(("ff_card", id));
    let open = !ui.ctx().data_mut(|d| d.get_persisted::<bool>(fold).unwrap_or(false));
    let width = ui.available_width();
    let top = ui.cursor().top();
    let left = ui.cursor().left();
    let muted = color(ui, Role::FormTextMuted);
    let title_rect = text(ui, pos2(left + 24.0, top + 26.0), Align2::LEFT_CENTER, title, semibold(14.5), color(ui, Role::FormText));
    glyph(ui, pos2(title_rect.right() + 13.0, top + 26.5), if open { icon::CHEVRON_DOWN } else { icon::CHEVRON_RIGHT }, 13.0, muted);
    let header = ui.interact(Rect::from_min_max(pos2(left + 20.0, top + 14.0), pos2(title_rect.right() + 22.0, top + 38.0)), fold.with("h"), Sense::click());
    if header.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if header.clicked() { ui.ctx().data_mut(|d| d.insert_persisted(fold, open)); }
    let mut bottom = top + 52.0;
    if open {
        let mut inner_top = top + 59.5;
        if !help.is_empty() {
            let galley = wrapped(ui, help, regular(12.95), muted, width - 48.0);
            let line = galley.rows.first().map(|r| r.height()).unwrap_or(16.0);
            let h = galley.size().y;
            ui.painter().galley(pos2(left + 24.0, top + 50.0 - line / 2.0), galley, muted);
            inner_top = top + 50.0 - line / 2.0 + h + 32.0 - line / 2.0;
        }
        let body_rect = Rect::from_min_max(pos2(left + 24.0, inner_top), pos2(left + width - 24.0, f32::INFINITY));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(body_rect).layout(egui::Layout::top_down(egui::Align::Min)));
        child.spacing_mut().item_spacing = vec2(0.0, 0.0);
        content(&mut child);
        bottom = child.min_rect().bottom().max(inner_top) + 24.0;
    }
    let card = Rect::from_min_max(pos2(left, top), pos2(left + width, bottom));
    ui.painter().rect_stroke(card, 10.0, Stroke::new(1.0, color(ui, Role::FormCardEdge)), StrokeKind::Inside);
    ui.allocate_rect(card, Sense::hover());
    open
}

#[allow(clippy::too_many_arguments)]
pub fn pill(ui: &Ui, center_or_left: Pos2, anchor_left: bool, s: &str, font: FontId, fill: Color32, color: Color32, height: f32, pad: f32) -> Rect {
    let galley = ui.painter().layout_no_wrap(s.to_string(), font, color);
    let size = vec2(galley.size().x + pad * 2.0, height);
    let rect = if anchor_left { Rect::from_min_size(pos2(center_or_left.x, center_or_left.y - height / 2.0), size) } else { Rect::from_center_size(center_or_left, size) };
    ui.painter().rect_filled(rect, height / 2.0, fill);
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, color);
    rect
}

#[allow(clippy::too_many_arguments)]
pub fn badge(ui: &Ui, x: f32, cy: f32, label_text: &str, font: FontId, fill: Color32, color: Color32, h: f32, pad: f32) -> Rect {
    let galley = ui.painter().layout_no_wrap(label_text.to_string(), font, color);
    let rect = Rect::from_min_size(pos2(x, cy - h / 2.0), vec2(galley.size().x + 2.0 * pad, h));
    ui.painter().rect_filled(rect, h / 2.0, fill);
    ui.painter().galley(pos2(rect.left() + pad, cy - galley.size().y / 2.0), galley, color);
    rect
}

pub fn status_pill(ui: &Ui, x: f32, cy: f32, label_text: &str, color: Color32) -> Rect {
    let galley = ui.painter().layout_no_wrap(label_text.to_string(), regular(NOTE), color);
    let rect = Rect::from_min_size(pos2(x, cy - 10.0), vec2(galley.size().x + 28.0, 20.0));
    ui.painter().rect(rect, 10, color.gamma_multiply(0.12), Stroke::new(1.0, color.gamma_multiply(0.35)), StrokeKind::Inside);
    ui.painter().circle_filled(pos2(rect.left() + 10.5, cy), 2.5, color);
    ui.painter().galley(pos2(rect.left() + 19.0, cy - galley.size().y / 2.0), galley, color);
    rect
}

pub fn banner(ui: &mut Ui, x: f32, text_s: &str, link: &str, id: Id) -> Response {
    let r = row(ui, 38.0);
    let ink = color(ui, Role::FormText);
    let amber = color(ui, Role::Warning);
    let tw = ui.fonts_mut(|f| f.layout_no_wrap(text_s.to_string(), regular(BODY), ink)).size().x;
    let lw = ui.fonts_mut(|f| f.layout_no_wrap(link.to_string(), semibold(BODY), amber)).size().x;
    let rect = Rect::from_min_max(pos2(x, r.top()), pos2(x + 38.0 + tw + 12.0 + lw + 10.0, r.bottom()));
    ui.painter().rect(rect, 6, color(ui, Role::WarningFill), Stroke::new(1.0, color(ui, Role::WarningEdge)), StrokeKind::Inside);
    text(ui, pos2(x + 19.5, rect.center().y), Align2::CENTER_CENTER, &icon::TRIANGLE_ALERT.to_string(), lucide(13.0), amber);
    text(ui, pos2(x + 38.0, rect.center().y), Align2::LEFT_CENTER, text_s, regular(BODY), ink);
    let l = text(ui, pos2(x + 38.0 + tw + 12.0, rect.center().y), Align2::LEFT_CENTER, link, semibold(BODY), amber);
    let resp = ui.interact(l.expand(2.0), id, Sense::click());
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct NoticeStyle {
    pub fill: Paint,
    pub edge: Paint,
    pub color: Paint,
    pub glyph: char,
    pub glyph_x: f32,
    pub glyph_size: f32,
    pub text_x: f32,
    pub end: f32,
    pub height: f32,
    pub round: bool,
    pub semibold_link: bool,
    pub underline: bool,
}

impl NoticeStyle {
    pub const WARNING: Self = Self { fill: Paint::Role(Role::WarningFill), edge: Paint::Role(Role::WarningLine), color: Paint::Role(Role::WarningText), glyph: icon::TRIANGLE_ALERT, glyph_x: 20.0, glyph_size: 15.0, text_x: 38.0,
        end: 12.0, height: 40.0, round: false, semibold_link: false, underline: false };
    pub const INFO: Self = Self { fill: Paint::Role(Role::NoticeInfoFill), edge: Paint::Role(Role::NoticeInfoEdge), color: Paint::Role(Role::FormLink), glyph: icon::INFO, ..Self::WARNING };
    pub const MOBILE_DEPLOYMENT: Self = Self { fill: Paint::Role(Role::NoticeAccentFill), edge: Paint::Role(Role::NoticeAccentEdge), color: Paint::Role(Role::NoticeAccentText),
        glyph: icon::INFO, glyph_x: 21.0, glyph_size: 16.5, text_x: 39.0, end: 11.0, height: 40.0, round: true, semibold_link: true, underline: true };
    pub const ENVIRONMENTS: Self = Self { fill: Paint::Role(Role::NoticeAccentFill), edge: Paint::Role(Role::NoticeAccentEdgeStrong), color: Paint::Role(Role::NoticeAccentTextAlt),
        glyph: icon::INFO, glyph_x: 21.0, glyph_size: 14.0, text_x: 39.0, end: 27.0, height: 41.0, round: false, semibold_link: false, underline: false };
}

pub fn notice(ui: &mut Ui, x: f32, style: NoticeStyle, message: &str, link: &str, id: Id) -> (Rect, bool) {
    let r = row(ui, style.height);
    let ink = color(ui, Role::FormText);
    let (fill, edge) = (style.fill.on(ui), style.edge.on(ui));
    let color = style.color.on(ui);
    let link_font = if style.semibold_link { semibold(BODY) } else { bold(BODY) };
    let msg = ui.painter().layout_no_wrap(message.to_string(), regular(BODY), ink);
    let lk = (!link.is_empty()).then(|| ui.painter().layout_no_wrap(link.to_string(), link_font, color));
    let w = style.text_x + msg.size().x + lk.as_ref().map(|g| g.size().x + 12.0).unwrap_or(0.0) + style.end;
    let rect = Rect::from_min_size(pos2(x, r.top()), vec2(if style.round { w.round() } else { w }, style.height));
    let p = ui.painter();
    p.rect(rect, 6, fill, Stroke::new(1.0, edge), StrokeKind::Inside);
    p.text(pos2(x + style.glyph_x, rect.center().y), Align2::CENTER_CENTER, style.glyph.to_string(), lucide(style.glyph_size), color);
    let my = rect.center().y - msg.size().y / 2.0;
    let mx = x + style.text_x + msg.size().x;
    p.galley(pos2(x + style.text_x, my), msg, ink);
    let mut clicked = false;
    if let Some(g) = lk {
        let lr = Rect::from_min_size(pos2(mx + 12.0, rect.center().y - g.size().y / 2.0), g.size());
        p.galley(lr.min, g, color);
        let resp = ui.interact(lr.expand(3.0), id, Sense::click());
        if resp.hovered() {
            if style.underline { ui.painter().hline(lr.x_range(), lr.bottom() - 1.5, Stroke::new(1.0, color)); }
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        clicked = resp.clicked();
    }
    (rect, clicked)
}
