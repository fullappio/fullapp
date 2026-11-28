pub use fullapp_build_core::setting::app_setting::live_activity::*;
use crate::studio::FlowApp;
use crate::core::project_setting as setting;
use fullapp_ui::control::{self as kit, regular, bold, icon, lucide, semibold};
use egui::{pos2, vec2, Align2, Color32, FontId, Id, Rect, Sense, Stroke, StrokeKind, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color as tone, Role};

const TEXT: Role = Role::FormText;
const MUTED: Role = Role::FormTextMuted;
const PANEL: Role = Role::FormSurface;
const CARD_EDGE: Role = Role::FormCardLine;
const MENU_HIGHLIGHT: Role = Role::FormHover;
const BANNER_FILL_ROLE: Role = Role::NoticeAccentFill;
const BANNER_EDGE_ROLE: Role = Role::BuildSettingLiveActivityBannerEdge;
const LAVENDER_ROLE: Role = Role::BuildSettingLiveActivityLavender;
const BADGE_ROLE: Role = Role::FormHover;
const TIP_FILL_ROLE: Role = Role::BuildSettingLiveActivityTipFill;
const TIP_EDGE_ROLE: Role = Role::BuildSettingLiveActivityTipEdge;
const DANGER_BUTTON_ROLE: Role = Role::BuildSettingLiveActivityDangerButton;
fn preview_text() -> Color32 { fullapp_theme::dark().get(Role::FormText) }
fn preview_muted() -> Color32 { fullapp_theme::dark().get(Role::FormTextMuted) }
mod picker;

fn template_name(t: Template) -> String {
    match t {
        Template::Progress => t!("build-setting-live-activity-template-progress"),
        Template::Countdown => t!("build-setting-live-activity-template-countdown"),
        Template::Score => t!("build-setting-live-activity-template-score"),
        Template::Queue => t!("build-setting-live-activity-template-queue"),
    }
}

fn help_of(a: &LiveActivity) -> String {
    if !a.description.trim().is_empty() { return a.description.clone(); }
    match a.template {
        Template::Progress => t!("build-setting-live-activity-help-progress"),
        Template::Countdown => t!("build-setting-live-activity-help-countdown"),
        Template::Score => t!("build-setting-live-activity-help-score"),
        Template::Queue => t!("build-setting-live-activity-help-queue"),
    }
}

fn delete_id() -> Id { Id::new("live-activities-delete") }

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    kit::page(ui, "live-activities-scroll", |ui, card, x| content(app, ui, card, x));
    picker::show(app, ui);
    delete_dialog(app, ui);
}

fn content(app: &mut FlowApp, ui: &mut Ui, _card: Rect, x: f32) {
    kit::app_header(ui, x, &t!("build-setting-live-activity-title"), &[], &t!("build-setting-live-activity-subtitle"));
    kit::space(ui, 11.5);
    let on = enabled(&app.project);
    if let Some(v) = kit::switch_row_at(ui, x, Id::new("live-activities-enable"), &t!("build-setting-live-activity-enable"), on, None, 42.0) {
        if v { setting::live_activities::ENABLED.set(app.project.scope(), true); } else { reset(app.project.scope()); }
    }
    if !enabled(&app.project) { kit::space(ui, 24.0); return; }
    kit::space(ui, 6.0);
    need_banner(ui, x);
    kit::space(ui, 24.0);
    let mut list = stored(&app.project);
    let before = list.clone();
    let width = kit::WIDE;
    if list.is_empty() {
        if empty_card(ui, x, width) { list.push(LiveActivity::default()); }
    } else {
        let dups: Vec<String> = duplicates(&list).into_iter().map(|(n, _)| n).collect();
        let mut icon_pick = None;
        for i in 0..list.len() {
            if i > 0 {
                let folded = !ui.ctx().data(|d| d.get_temp::<bool>(Id::new(("live-activity", i - 1)).with("open")).unwrap_or(true));
                kit::space(ui, if folded { 13.0 } else { 12.0 });
            }
            let dup = dups.contains(&list[i].name);
            let accent = accent_rgba(&app.project, &list[i].accent);
            if activity_card(ui, x, width, i, &mut list[i], dup, accent) { icon_pick = Some(i); }
        }
        kit::space(ui, 12.0);
        let r = kit::row(ui, 32.0);
        let add = Rect::from_min_size(pos2(x, r.top()), vec2(157.0, 32.0));
        if kit::button_response(ui, add, icon::PLUS, &t!("build-setting-live-activity-add"), Id::new("live-activities-add")).clicked() { list.push(LiveActivity::default()); }
        if let Some(i) = icon_pick { upload_icon(app, &mut list[i]); }
    }
    kit::space(ui, 24.0);
    if list != before { store(app.project.scope(), &list); }
}

fn need_banner(ui: &mut Ui, x: f32) {
    let r = kit::row(ui, 82.0);
    let rect = Rect::from_min_size(pos2(x, r.top()), vec2(kit::WIDE, 82.0));
    let p = ui.painter();
    p.rect(rect, 8, tone(ui, BANNER_FILL_ROLE), Stroke::new(1.0, tone(ui, BANNER_EDGE_ROLE)), StrokeKind::Inside);
    p.text(pos2(x + 21.0, r.top() + 21.0), Align2::CENTER_CENTER, icon::INFO.to_string(), lucide(13.0), tone(ui, LAVENDER_ROLE));
    kit::text(ui, pos2(x + 39.0, r.top() + 21.0), Align2::LEFT_CENTER, &t!("build-setting-live-activity-need-title"), bold(kit::BODY), tone(ui, TEXT));
    kit::paragraph(ui, pos2(x + 39.0, r.top() + 33.5), &t!("build-setting-live-activity-need-text"), regular(kit::BODY), tone(ui, MUTED), kit::WIDE - 39.0 - 4.0, 19.0);
}

fn empty_card(ui: &mut Ui, x: f32, width: f32) -> bool {
    let r = kit::row(ui, 90.0);
    let rect = Rect::from_min_size(pos2(x, r.top()), vec2(width, 90.0));
    ui.painter().rect_stroke(rect, 10, Stroke::new(1.0, tone(ui, CARD_EDGE)), StrokeKind::Inside);
    kit::text(ui, pos2(x + 24.0, r.top() + 34.0), Align2::LEFT_CENTER, &t!("build-setting-live-activity-empty-title"), semibold(14.0), tone(ui, TEXT));
    kit::text(ui, pos2(x + 24.0, r.top() + 57.0), Align2::LEFT_CENTER, &t!("build-setting-live-activity-empty-text"), regular(kit::BODY), tone(ui, MUTED));
    let button = Rect::from_min_size(pos2(rect.right() - 24.0 - 156.0, r.top() + 29.0), vec2(156.0, 32.0));
    kit::primary_button(ui, button, icon::PLUS, &t!("build-setting-live-activity-add"), Id::new("live-activities-add-first"), true).clicked()
}

fn tip_below(ui: &Ui, id: Id, target: Rect, tip_text: &str) { tip_below_at(ui, id, target, tip_text, 10.0) }
fn tip_below_at(ui: &Ui, id: Id, target: Rect, tip_text: &str, gap: f32) {
    let hovered = ui.rect_contains_pointer(target);
    let since_id = id.with("tip-since");
    let now = ui.input(|i| i.time);
    if !hovered { ui.ctx().data_mut(|d| d.remove::<f64>(since_id)); return; }
    let since = ui.ctx().data_mut(|d| *d.get_temp_mut_or_insert_with(since_id, || now));
    if now - since < 0.5 { ui.ctx().request_repaint(); return; }
    let galley = ui.painter().layout_no_wrap(tip_text.to_string(), regular(12.2), tone(ui, TEXT));
    let size = vec2(galley.size().x + 20.0, 26.0);
    let screen = ui.ctx().content_rect();
    let x = (target.center().x - size.x / 2.0).clamp(screen.left() + 4.0, screen.right() - size.x - 4.0);
    let rect = Rect::from_min_size(pos2(x.round(), (target.bottom() + gap).round()), size);
    let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, id.with("tip")));
    painter.add(egui::epaint::Shadow { offset: [0, 2], blur: 8, spread: 0, color: tone(ui, Role::BuildSettingLiveActivityTipShadow) }.as_shape(rect, 5));
    painter.rect(rect, 5, tone(ui, TIP_FILL_ROLE), Stroke::new(1.0, tone(ui, TIP_EDGE_ROLE)), StrokeKind::Inside);
    painter.galley(pos2(rect.left() + 10.0, rect.center().y - galley.size().y / 2.0), galley, tone(ui, TEXT));
}

fn square_icon(ui: &mut Ui, center: egui::Pos2, glyph: char, id: Id, tooltip: &str) -> egui::Response {
    let resp = kit::icon_box(ui, center, glyph, id, kit::IconLook::LIVE_ACTIVITIES, false);
    tip_below(ui, id, Rect::from_center_size(center, vec2(30.0, 30.0)), tooltip);
    resp
}

fn elide(ui: &Ui, s: &str, font: FontId, width: f32) -> String {
    let w = |t: &str| ui.painter().layout_no_wrap(t.to_string(), font.clone(), tone(ui, TEXT)).size().x;
    if w(s) <= width { return s.to_string(); }
    let chars: Vec<char> = s.chars().collect();
    let (mut lo, mut hi) = (0usize, chars.len());
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        let t: String = chars[..mid].iter().collect::<String>() + "...";
        if w(&t) <= width { lo = mid; } else { hi = mid - 1; }
    }
    chars[..lo].iter().collect::<String>() + "..."
}

fn activity_card(ui: &mut Ui, x: f32, width: f32, i: usize, a: &mut LiveActivity, dup: bool, accent: Option<[u8; 4]>) -> bool {
    let id = Id::new(("live-activity", i));
    let top = ui.cursor().top();
    let open_id = id.with("open");
    let mut open = ui.ctx().data(|d| d.get_temp::<bool>(open_id).unwrap_or(true));
    let ix = x + 24.0;
    let right = x + width - 24.0;
    let cy = top + 32.0;
    let trash = square_icon(ui, pos2(x + width - 32.0, cy), icon::TRASH, id.with("trash"), &t!("delete"));
    if trash.clicked() { ui.ctx().data_mut(|d| d.insert_temp(delete_id(), i)); }
    let badge_text = ui.painter().layout_no_wrap(template_name(a.template), regular(12.0), tone(ui, MUTED));
    let badge = Rect::from_min_max(pos2(x + width - 52.5 - badge_text.size().x - 18.0, cy - 12.0), pos2(x + width - 52.5, cy + 11.0));
    ui.painter().rect_filled(badge, 11.5, tone(ui, BADGE_ROLE));
    ui.painter().galley(pos2(badge.left() + 9.0, badge.center().y - badge_text.size().y / 2.0), badge_text, tone(ui, MUTED));
    let title_room = right - 145.0 - ix;
    let full = ui.painter().layout_no_wrap(a.name.clone(), semibold(15.2), tone(ui, TEXT)).size().x;
    let size = if full > title_room && full * 0.9 <= title_room { 15.2 * title_room / full } else { 15.2 };
    let title = elide(ui, &a.name, semibold(size), title_room);
    let t = kit::text(ui, pos2(ix, cy + 0.5), Align2::LEFT_CENTER, &title, semibold(size), tone(ui, TEXT));
    let c = kit::text(ui, pos2(t.right() + 13.0, cy + 0.5), Align2::CENTER_CENTER,
        &(if open { icon::CHEVRON_DOWN } else { icon::CHEVRON_RIGHT }).to_string(), lucide(13.0), tone(ui, MUTED));
    let fold = ui.interact(t.union(c).expand(3.0), id.with("fold"), Sense::click());
    if fold.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if fold.clicked() { open = !open; ui.ctx().data_mut(|d| d.insert_temp(open_id, open)); }
    let mut upload = false;
    let bottom = if !open { top + 63.0 } else {
        let help = elide(ui, &help_of(a), regular(kit::BODY), right - ix);
        kit::text(ui, pos2(ix, top + 61.0), Align2::LEFT_CENTER, &help, regular(kit::BODY), tone(ui, MUTED));
        kit::caps(ui, ix, top + 99.0, &t!("build-setting-live-activity-template-caps"), kit::CapsStyle::LIVE_ACTIVITIES);
        let accent_rgba_raw = accent;
        let accent = color(accent.unwrap_or(DEFAULT_ACCENT));
        for (k, t) in Template::ALL.into_iter().enumerate() {
            let r = Rect::from_min_size(pos2(ix + k as f32 * 252.0, top + 119.0), vec2(236.0, 119.0));
            if template_card(ui, r, id.with(("template", k)), t, a.template == t, accent) { a.template = t; }
        }
        kit::caps(ui, ix, top + 270.0, &t!("build-setting-live-activity-details-caps"), kit::CapsStyle::LIVE_ACTIVITIES);
        upload = details(ui, ix, top, i, a, accent_rgba_raw);
        if dup {
            let b = Rect::from_min_size(pos2(ix, top + 500.0), vec2(right - ix, 40.0));
            let p = ui.painter();
            p.rect(b, 6, tone(ui, Role::WarningFill), Stroke::new(1.0, tone(ui, Role::WarningLine)), StrokeKind::Inside);
            p.text(pos2(b.left() + 20.0, b.center().y), Align2::CENTER_CENTER, icon::TRIANGLE_ALERT.to_string(), lucide(15.0), tone(ui, Role::WarningText));
            kit::text(ui, pos2(b.left() + 39.0, b.center().y), Align2::LEFT_CENTER, &t!("build-setting-live-activity-duplicate-warning"), regular(kit::BODY), tone(ui, TEXT));
            top + 565.0
        } else { top + 512.0 }
    };
    let rect = Rect::from_min_max(pos2(x, top), pos2(x + width, bottom));
    ui.painter().rect_stroke(rect, 10, Stroke::new(1.0, tone(ui, CARD_EDGE)), StrokeKind::Inside);
    ui.allocate_exact_size(vec2(ui.available_width(), bottom - top), Sense::hover());
    upload
}

fn template_card(ui: &mut Ui, r: Rect, id: Id, t: Template, chosen: bool, accent: Color32) -> bool {
    let resp = ui.interact(r, id, Sense::click());
    let p = ui.painter();
    if resp.hovered() {
        p.rect_filled(r, 8, tone(ui, MENU_HIGHLIGHT));
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if chosen {
        p.rect_stroke(r, 8, Stroke::new(1.0, tone(ui, LAVENDER_ROLE)), StrokeKind::Inside);
        p.rect_stroke(r.shrink(1.0), 7, Stroke::new(1.0, tone(ui, LAVENDER_ROLE).gamma_multiply(0.45)), StrokeKind::Inside);
        p.text(pos2(r.right() - 18.0, r.top() + 18.0), Align2::CENTER_CENTER, icon::CHECK.to_string(), lucide(13.0), tone(ui, LAVENDER_ROLE));
    } else {
        p.rect_stroke(r, 8, Stroke::new(1.0, tone(ui, CARD_EDGE)), StrokeKind::Inside);
    }
    kit::text(ui, pos2(r.left() + 11.0, r.top() + 18.5), Align2::LEFT_CENTER, &template_name(t), regular(12.0), if chosen { tone(ui, TEXT) } else { tone(ui, MUTED) });
    let pv = Rect::from_min_max(pos2(r.left() + 11.0, r.top() + 32.0), pos2(r.right() - 11.0, r.top() + 107.0));
    preview(ui, pv, t, accent);
    resp.clicked()
}

pub fn preview(ui: &Ui, pv: Rect, t: Template, accent: Color32) {
    let p = ui.painter();
    p.rect(pv, 14, PREVIEW_FILL, Stroke::new(1.0, PREVIEW_EDGE), StrokeKind::Inside);
    let tint = |a: f32| Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), (a * 255.0) as u8);
    match t {
        Template::Progress => {
            p.rect_filled(Rect::from_min_size(pos2(pv.left() + 14.0, pv.top() + 21.0), vec2(20.0, 20.0)), 5, accent);
            kit::text(ui, pos2(pv.left() + 41.0, pv.top() + 25.5), Align2::LEFT_CENTER, &t!("build-setting-live-activity-sample-order"), bold(11.6), preview_text());
            kit::text(ui, pos2(pv.left() + 40.0, pv.top() + 38.5), Align2::LEFT_CENTER, &t!("build-setting-live-activity-sample-delivery"), regular(10.0), preview_muted());
            let track = Rect::from_min_max(pos2(pv.left() + 14.0, pv.top() + 53.0), pos2(pv.right() - 14.0, pv.top() + 59.0));
            p.rect_filled(track, 3, TRACK);
            p.rect_filled(Rect::from_min_max(track.min, pos2(track.left() + track.width() * 0.645, track.bottom())), 3, accent);
        }
        Template::Countdown => {
            p.rect_filled(Rect::from_center_size(pos2(pv.left() + 23.5, pv.center().y), vec2(20.0, 20.0)), 5, accent);
            kit::text(ui, pos2(pv.left() + 41.0, pv.center().y - 6.0), Align2::LEFT_CENTER, &t!("build-setting-live-activity-sample-pizza"), bold(11.6), preview_text());
            kit::text(ui, pos2(pv.left() + 40.0, pv.center().y + 7.0), Align2::LEFT_CENTER, &t!("build-setting-live-activity-sample-oven"), regular(10.0), preview_muted());
            kit::text(ui, pos2(pv.right() - 14.0, pv.center().y), Align2::RIGHT_CENTER, "12:45", bold(22.0), accent);
        }
        Template::Score => {
            kit::text(ui, pos2(pv.left() + 13.0, pv.center().y - 11.5), Align2::LEFT_CENTER, &t!("build-setting-live-activity-sample-lions"), regular(9.5), preview_muted());
            kit::text(ui, pos2(pv.left() + 13.0, pv.center().y + 6.0), Align2::LEFT_CENTER, "2", bold(20.0), preview_text());
            kit::text(ui, pos2(pv.right() - 15.0, pv.center().y - 11.5), Align2::RIGHT_CENTER, &t!("build-setting-live-activity-sample-hawks"), regular(9.5), preview_muted());
            kit::text(ui, pos2(pv.right() - 15.5, pv.center().y + 6.0), Align2::RIGHT_CENTER, "1", bold(20.0), preview_text());
            let g = p.layout_no_wrap(t!("build-setting-live-activity-sample-half"), bold(10.0), accent);
            let pill = Rect::from_center_size(pv.center() - vec2(3.0, 0.0), vec2(g.size().x + 16.0, 16.0));
            p.rect_filled(pill, 8, tint(0.25));
            p.galley(pos2(pill.center().x - g.size().x / 2.0, pill.center().y - g.size().y / 2.0), g, accent);
        }
        Template::Queue => {
            let sq = Rect::from_min_size(pos2(pv.left() + 13.0, pv.center().y - 21.0), vec2(42.0, 42.0));
            p.rect_filled(sq, 9, tint(0.2));
            kit::text(ui, sq.center(), Align2::CENTER_CENTER, "4", bold(20.0), accent);
            kit::text(ui, pos2(pv.left() + 65.0, pv.center().y - 6.0), Align2::LEFT_CENTER, &t!("build-setting-live-activity-sample-place"), bold(11.6), preview_text());
            kit::text(ui, pos2(pv.left() + 65.0, pv.center().y + 7.0), Align2::LEFT_CENTER, &t!("build-setting-live-activity-sample-wait"), regular(10.0), preview_muted());
        }
    }
}

fn clear_button(ui: &mut Ui, field: Rect, id: Id) -> bool {
    let c = pos2(field.right() - 18.0, field.center().y);
    let r = Rect::from_center_size(c, vec2(18.0, 18.0));
    let resp = ui.interact(r, id, Sense::click());
    ui.painter().text(c, Align2::CENTER_CENTER, icon::X.to_string(), lucide(13.0), if resp.hovered() { tone(ui, TEXT) } else { tone(ui, MUTED) });
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp.clicked()
}

fn keep_end(ui: &Ui, rect: Rect, id: Id, e: &kit::Edit, saved: &str) {
    let flag = id.with("keep-end");
    if e.left {
        let at_end = egui::text_edit::TextEditState::load(ui.ctx(), id).and_then(|s| s.cursor.char_range())
            .is_some_and(|r| r.primary.index >= e.text.chars().count());
        ui.ctx().data_mut(|d| if at_end { d.insert_temp(flag, saved.to_string()) } else { d.remove::<String>(flag) });
    }
    if e.focused { return; }
    if ui.ctx().data(|d| d.get_temp::<String>(flag)).as_deref() != Some(saved) { return; }
    let galley = ui.painter().layout_no_wrap(saved.to_string(), regular(kit::BODY), tone(ui, TEXT));
    let inner = rect.shrink2(vec2(10.0, 0.0));
    if galley.size().x <= inner.width() { return; }
    kit::field_frame(ui, rect, false, kit::Border::Normal);
    ui.painter().with_clip_rect(inner).galley(pos2(inner.right() - galley.size().x, rect.center().y - galley.size().y / 2.0), galley, tone(ui, TEXT));
}

fn details(ui: &mut Ui, ix: f32, top: f32, i: usize, a: &mut LiveActivity, rgba: Option<[u8; 4]>) -> bool {
    let col = 480.0;
    let ix2 = ix + col + 16.0;
    kit::label(ui, ix, top + 300.0, &t!("build-setting-live-activity-name"), true);
    kit::label(ui, ix2, top + 300.0, &t!("build-setting-live-activity-channel"), false);
    let name_rect = Rect::from_min_size(pos2(ix, top + 314.0), vec2(col, 32.0));
    let name_id = Id::new(("live-activity-name", i));
    let e = kit::edit(ui, name_rect, name_id, &a.name, "", kit::any, kit::Border::Normal);
    keep_end(ui, name_rect, name_id, &e, &a.name);
    if e.changed { a.name = if e.text.trim().is_empty() { DEFAULT_NAME.into() } else { e.text.clone() }; }
    let channel_rect = Rect::from_min_size(pos2(ix2, top + 314.0), vec2(col, 32.0));
    let hint = elide(ui, &a.name, regular(kit::BODY), col - 20.0);
    let channel_id = Id::new(("live-activity-channel", i));
    let e = kit::edit(ui, channel_rect, channel_id, &a.channel, &hint, kit::any, kit::Border::Normal);
    if e.changed { a.channel = e.text.clone(); }
    if !kit::draft(ui, channel_id, &a.channel).is_empty() && clear_button(ui, channel_rect, channel_id.with("clear")) {
        a.channel.clear();
        ui.ctx().data_mut(|d| d.remove::<String>(channel_id.with("draft")));
    }
    kit::label(ui, ix, top + 371.0, &t!("build-setting-live-activity-description"), false);
    let desc_rect = Rect::from_min_size(pos2(ix, top + 385.0), vec2(col * 2.0 + 16.0, 32.0));
    let desc_id = Id::new(("live-activity-description", i));
    let e = kit::edit(ui, desc_rect, desc_id, &a.description, &t!("build-setting-live-activity-description-hint"), kit::any, kit::Border::Normal);
    if e.changed { a.description = e.text.clone(); }
    if !kit::draft(ui, desc_id, &a.description).is_empty() && clear_button(ui, desc_rect, desc_id.with("clear")) {
        a.description.clear();
        ui.ctx().data_mut(|d| d.remove::<String>(desc_id.with("draft")));
    }
    kit::label(ui, ix, top + 442.0, &t!("build-setting-live-activity-accent"), false);
    kit::label(ui, ix2, top + 442.0, &t!("build-setting-live-activity-icon"), false);
    let accent_rect = Rect::from_min_size(pos2(ix, top + 456.0), vec2(col, 32.0));
    picker::field(ui, accent_rect, i, a, rgba);
    let up = Rect::from_min_size(pos2(ix2, top + 456.0), vec2(139.0, 32.0));
    let mut upload = kit::button_response(ui, up, icon::UPLOAD, &t!("build-setting-live-activity-upload-image"), Id::new(("live-activity-upload", i))).clicked();
    if !a.icon.is_empty() {
        let name = elide(ui, &crate::render::media::name(&a.icon), regular(kit::BODY), col - 139.0 - 80.0);
        kit::text(ui, pos2(up.right() + 12.0, up.center().y), Align2::LEFT_CENTER, &name, regular(kit::BODY), tone(ui, MUTED));
        if clear_button(ui, Rect::from_min_max(pos2(ix2, up.top()), pos2(ix2 + col - 30.0, up.bottom())), Id::new(("live-activity-icon-clear", i))) { a.icon.clear(); }
    }
    let center = pos2(ix2 + col - 16.0, up.center().y);
    if square_icon(ui, center, icon::UPLOAD, Id::new(("live-activity-upload-icon", i)), &t!("build-setting-live-activity-upload-asset")).clicked() { upload = true; }
    upload
}

fn upload_icon(app: &mut FlowApp, a: &mut LiveActivity) {
    let Some(path) = crate::studio::file_dialog::FileDialog::new().add_filter(t!("build-setting-live-activity-images"), &["png", "jpg", "jpeg"]).pick_file() else { return };
    match crate::render::media::import_file(&path, &crate::render::media::storage_dir(app.path.as_deref())) {
        Ok(source) => {
            if !app.project.assets.contains(&source) { app.project.scope().assets.push(source.clone()); }
            a.icon = source;
        }
        Err(error) => app.toast(error),
    }
}

fn delete_dialog(app: &mut FlowApp, ui: &mut Ui) {
    let Some(i) = ui.ctx().data(|d| d.get_temp::<usize>(delete_id())) else { return };
    let mut list = stored(&app.project);
    let Some(a) = list.get(i).cloned() else { ui.ctx().data_mut(|d| d.remove::<usize>(delete_id())); return };
    let ctx = ui.ctx().clone();
    let screen = ctx.content_rect();
    let mut close = ctx.input(|inp| inp.key_pressed(egui::Key::Escape));
    let mut delete = false;
    egui::Area::new(Id::new("live-activities-delete-veil")).order(egui::Order::Foreground).fixed_pos(screen.min).show(&ctx, |ui| {
        let (veil, _) = ui.allocate_exact_size(screen.size(), Sense::click());
        ui.painter().rect_filled(veil, 0, tone(ui, Role::BuildSettingLiveActivityVeil));
        let width = 438.0;
        let mut job = egui::text::LayoutJob::default();
        job.append(&t!("build-setting-live-activity-delete-title", name = a.name.as_str()), 0.0, egui::TextFormat { font_id: bold(20.0), color: tone(ui, TEXT), line_height: Some(23.0), extra_letter_spacing: -0.45, ..Default::default() });
        job.wrap.max_width = width - 64.0;
        job.wrap.break_anywhere = true;
        let title = ui.fonts_mut(|f| f.layout_job(job));
        let height = 32.0 + title.size().y + 24.0 + 51.0 + 47.0;
        let rect = Rect::from_center_size(screen.center(), vec2(width, height.round()));
        let p = ui.painter();
        p.add(egui::epaint::Shadow { offset: [0, 8], blur: 24, spread: 0, color: tone(ui, Role::BuildSettingLiveActivityDialogShadow) }.as_shape(rect, 12));
        p.rect(rect, 12, tone(ui, PANEL), Stroke::new(1.0, tone(ui, Role::BuildSettingLiveActivityDialogEdge)), StrokeKind::Inside);
        let title_h = title.size().y;
        p.galley(pos2(rect.left() + 32.0, rect.top() + 32.0), title, tone(ui, TEXT));
        let text_y = rect.top() + 32.0 + title_h + 24.0;
        p.text(pos2(rect.left() + 32.0, text_y), Align2::LEFT_CENTER, t!("build-setting-live-activity-delete-text"), regular(14.0), tone(ui, MUTED));
        let by = text_y + 51.0;
        let del = Rect::from_center_size(pos2(rect.right() - 32.0 - 36.0, by), vec2(72.0, 31.0));
        let cancel = Rect::from_center_size(pos2(del.left() - 13.0 - 32.0, by), vec2(64.0, 31.0));
        let dr = ui.interact(del, Id::new("live-activities-delete-yes"), Sense::click());
        let cr = ui.interact(cancel, Id::new("live-activities-delete-no"), Sense::click());
        let p = ui.painter();
        p.rect_filled(del, 6, if dr.hovered() { tone(ui, DANGER_BUTTON_ROLE).gamma_multiply(0.85) } else { tone(ui, DANGER_BUTTON_ROLE) });
        p.text(del.center(), Align2::CENTER_CENTER, t!("delete"), regular(14.0), tone(ui, Role::AccentText));
        if cr.hovered() { p.rect_filled(cancel, 6, tone(ui, MENU_HIGHLIGHT)); }
        p.text(cancel.center(), Align2::CENTER_CENTER, t!("cancel"), regular(14.0), tone(ui, TEXT));
        if dr.hovered() || cr.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        delete = dr.clicked();
        close |= cr.clicked();
    });
    if delete {
        list.remove(i);
        store(app.project.scope(), &list);
        for k in i..list.len() {
            let next = ctx.data(|d| d.get_temp::<bool>(Id::new(("live-activity", k + 1)).with("open")));
            ctx.data_mut(|d| match next { Some(v) => d.insert_temp(Id::new(("live-activity", k)).with("open"), v), None => d.remove::<bool>(Id::new(("live-activity", k)).with("open")) });
        }
    }
    if delete || close { ctx.data_mut(|d| d.remove::<usize>(delete_id())); }
}

#[cfg(test)]
mod ui_tests {
    use crate::gate::settings_parity::{parse_state, render};

    fn texts(state: serde_json::Value) -> String {
        let dir = crate::repo::root().join("target/test-scratch/live-activities");
        let state = parse_state(&state).unwrap();
        let file = render(&state, &dir).unwrap();
        std::fs::read_to_string(file.with_extension("txt")).unwrap()
    }
    fn has(t: &str, s: &str) -> bool { t.lines().any(|l| l.ends_with(&format!("\t{s}"))) }

    #[test]
    fn the_switch_reveals_the_page_and_add_makes_a_card() {
        let t = texts(serde_json::json!({"capture": "off", "section": "Live Activities"}));
        assert!(has(&t, "Enable Live Activities") && !t.contains(super::NEED_TITLE), "{t}");
        let t = texts(serde_json::json!({"capture": "on", "section": "Live Activities", "steps": [{"click": "Enable Live Activities"}]}));
        assert!(has(&t, super::NEED_TITLE) && has(&t, super::EMPTY_TITLE), "{t}");
        let t = texts(serde_json::json!({"capture": "added", "section": "Live Activities", "settings": {"live_activities.enabled": "true"}, "steps": [{"click": "Add Live Activity"}]}));
        assert!(has(&t, "Live Activity") && has(&t, "TEMPLATE") && has(&t, "Unset") && has(&t, super::Template::Progress.description()), "{t}");
    }

    #[test]
    fn the_hex_field_takes_what_is_typed() {
        let list = serde_json::to_string(&[super::LiveActivity::default()]).unwrap();
        let t = texts(serde_json::json!({"capture": "hex", "section": "Live Activities", "settings": {"live_activities.enabled": "true", "live_activities.list": list},
            "steps": [{"click": "Unset"}, {"type": "FF0000"}, {"blur": true}]}));
        assert!(has(&t, "#FF0000") && !has(&t, "Unset"), "{t}");
        let t = texts(serde_json::json!({"capture": "hex-bad", "section": "Live Activities", "settings": {"live_activities.enabled": "true", "live_activities.list": list},
            "steps": [{"click": "Unset"}, {"type": "zzz"}, {"blur": true}]}));
        assert!(has(&t, "Unset"), "{t}");
    }

    #[test]
    fn a_duplicate_name_warns_on_the_card_and_delete_asks_first() {
        let list = serde_json::to_string(&[super::LiveActivity::default(), super::LiveActivity::default()]).unwrap();
        let t = texts(serde_json::json!({"capture": "dup", "section": "Live Activities", "settings": {"live_activities.enabled": "true", "live_activities.list": list}, "steps": [{"scroll": -2000}]}));
        assert!(has(&t, super::DUPLICATE_WARNING), "{t}");
        let one = serde_json::to_string(&[super::LiveActivity::default()]).unwrap();
        let t = texts(serde_json::json!({"capture": "delete", "section": "Live Activities", "settings": {"live_activities.enabled": "true", "live_activities.list": one},
            "steps": [{"click_at": [1417, 308]}]}));
        assert!(has(&t, "No action uses it.") && has(&t, "Cancel"), "{t}");
        let t = texts(serde_json::json!({"capture": "deleted", "section": "Live Activities", "settings": {"live_activities.enabled": "true", "live_activities.list": one},
            "steps": [{"click_at": [1417, 308]}, {"click": "y>540:Delete"}]}));
        assert!(has(&t, super::EMPTY_TITLE), "{t}");
    }

    #[test]
    fn upload_image_opens_the_file_dialog_and_a_cancel_changes_nothing() {
        let one = serde_json::to_string(&[super::LiveActivity::default()]).unwrap();
        let _ = crate::studio::file_dialog::asked();
        let t = texts(serde_json::json!({"capture": "upload", "section": "Live Activities", "settings": {"live_activities.enabled": "true", "live_activities.list": one},
            "steps": [{"click": "Upload image"}]}));
        assert_eq!(crate::studio::file_dialog::asked().len(), 1, "one dialog opened");
        assert!(has(&t, "Upload image") && has(&t, "Unset"), "{t}");
    }

    #[test]
    fn switching_off_resets_the_page() {
        let one = serde_json::to_string(&[super::LiveActivity::default()]).unwrap();
        let t = texts(serde_json::json!({"capture": "off-again", "section": "Live Activities", "settings": {"live_activities.enabled": "true", "live_activities.list": one},
            "steps": [{"click": "Enable Live Activities"}, {"click": "Enable Live Activities"}]}));
        assert!(has(&t, super::EMPTY_TITLE), "the list was emptied: {t}");
    }
}
