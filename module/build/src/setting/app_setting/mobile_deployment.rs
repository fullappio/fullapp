pub use fullapp_build_core::setting::app_setting::mobile_deployment::*;
use crate::studio::FlowApp;
use fullapp_ui::control::{self as kit, bold, regular, icon, lucide, row, space, text, Border, BODY, SECTION};
use crate::core::model::Project;
use crate::core::project_setting as setting;
use egui::{pos2, vec2, Align2, Id, Key, Rect, Sense, Stroke, StrokeKind, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};

const TEXT: Role = Role::FormText;
const MUTED: Role = Role::FormTextMuted;
const LINK_ROLE: Role = Role::NoticeAccentText;
const HINT_ROLE: Role = Role::BuildSettingMobileHint;
const ORANGE_ROLE: Role = Role::BuildSettingMobileOrange;
const GREEN_ROLE: Role = Role::BuildSettingMobileGreen;
const CARD_EDGE_ROLE: Role = Role::BuildSettingMobileCardEdge;
const BRANDS: &str = "font-awesome-brands";

fn brands(size: f32) -> egui::FontId { egui::FontId::new(size, egui::FontFamily::Name(BRANDS.into())) }

fn info(ui: &Ui, x: f32, cy: f32, id: Id, tooltip: &str) -> Rect {
    let r = Rect::from_center_size(pos2(x + 6.5, cy), vec2(13.0, 13.0));
    let hovered = ui.rect_contains_pointer(r.expand(2.0));
    text(ui, r.center(), Align2::CENTER_CENTER, &icon::INFO.to_string(), lucide(13.0), if hovered { color(ui, TEXT) } else { color(ui, MUTED) });
    kit::tip_with(ui, id, r.expand(2.0), tooltip, kit::TipStyle::MOBILE_DEPLOYMENT);
    r
}

fn label_tip(ui: &Ui, x: f32, cy: f32, s: &str, id: Id, tooltip: &str) -> Rect {
    let r = kit::label(ui, x, cy, s, false);
    kit::tip(ui, id, r, tooltip);
    r
}

fn link(ui: &mut Ui, x: f32, cy: f32, s: &str, id: Id) -> (Rect, bool) {
    let link = color(ui, LINK_ROLE);
    let galley = ui.painter().layout_no_wrap(s.to_string(), regular(BODY), link);
    let r = Rect::from_min_size(pos2(x, cy - galley.size().y / 2.0), galley.size());
    let resp = ui.interact(r.expand(2.0), id, Sense::click());
    ui.painter().galley(r.min, galley, link);
    if resp.hovered() {
        ui.painter().hline(r.x_range(), r.bottom() - 1.5, Stroke::new(1.0, link));
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    (r, resp.clicked())
}

fn fold_title(ui: &mut Ui, x: f32, cy: f32, title: &str, size: f32, gap: f32, id: Id, open_default: bool) -> (bool, Rect) {
    let mut open = ui.ctx().data(|d| d.get_temp::<bool>(id).unwrap_or(open_default));
    let t = text(ui, pos2(x, cy), Align2::LEFT_CENTER, title, bold(size), color(ui, TEXT));
    let c = text(ui, pos2(t.right() + gap, cy + 0.5), Align2::CENTER_CENTER,
        &(if open { icon::CHEVRON_DOWN } else { icon::CHEVRON_RIGHT }).to_string(), lucide(13.0), color(ui, MUTED));
    let resp = ui.interact(t.union(c).expand(3.0), id.with("fold"), Sense::click());
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if resp.clicked() { open = !open; ui.ctx().data_mut(|d| d.insert_temp(id, open)); }
    (open, t.union(c))
}

#[allow(clippy::too_many_arguments)]
fn field(ui: &mut Ui, rect: Rect, id: Id, saved: &str, hint: &str, hint_color: Role, allow: fn(char) -> bool, border: Border, clear: bool) -> kit::Edit {
    let draft_id = id.with("draft");
    let mut text_now = ui.ctx().data(|d| d.get_temp::<String>(draft_id)).unwrap_or_else(|| saved.to_string());
    let focused_before = ui.memory(|m| m.has_focus(id));
    kit::field_frame(ui, rect, focused_before && border == Border::Normal, border);
    let x_rect = Rect::from_center_size(pos2(rect.right() - 17.0, rect.center().y), vec2(18.0, 18.0));
    let show_x = clear && focused_before && !text_now.is_empty();
    let right = if clear { 30 } else { 10 };
    let te = egui::TextEdit::singleline(&mut text_now).id(id).frame(false)
        .margin(egui::Margin { left: 10, right, top: 0, bottom: 0 })
        .vertical_align(egui::Align::Center).font(regular(BODY)).text_color(color(ui, TEXT))
        .hint_text(egui::RichText::new(hint).color(color(ui, hint_color)).font(regular(BODY)))
        .return_key(None);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let resp = child.add_sized(rect.size(), te);
    let mut changed = false;
    if resp.changed() {
        text_now = text_now.chars().filter(|c| allow(*c)).collect();
        changed = true;
    }
    if show_x {
        let xr = ui.interact(x_rect, id.with("clear"), Sense::click());
        ui.painter().text(x_rect.center(), Align2::CENTER_CENTER, icon::X.to_string(), lucide(13.0), if xr.hovered() { color(ui, TEXT) } else { color(ui, MUTED) });
        if xr.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        if xr.clicked() {
            text_now.clear();
            changed = true;
            ui.memory_mut(|m| m.request_focus(id));
        }
    }
    let focused = resp.has_focus() || (show_x && ui.memory(|m| m.has_focus(id)));
    let enter = focused && ui.input(|i| i.key_pressed(Key::Enter));
    let had_draft = ui.ctx().data(|d| d.get_temp::<String>(draft_id).is_some());
    let left = resp.lost_focus() || (!focused && had_draft);
    if focused { ui.ctx().data_mut(|d| d.insert_temp(draft_id, text_now.clone())); } else { ui.ctx().data_mut(|d| d.remove::<String>(draft_id)); }
    kit::Edit { text: text_now, changed, left, enter, focused }
}

fn switch_at(ui: &mut Ui, x: f32, cy: f32, id: Id, label_text: &str, value: bool, tooltip: &str) -> Option<bool> {
    let (l, clicked) = kit::switch_label(ui, x, cy, id, label_text, value, 42.0);
    info(ui, l.right() + 8.0, cy, id.with("info"), tooltip);
    clicked
}

fn upload(ui: &mut Ui, p: &mut Project, rect: Rect, field: &setting::Key, label: &str, filter: &str, extensions: &[&str]) {
    let id = Id::new(("mobile-deployment-upload", field.name()));
    let path = value(p, field);
    if path.is_empty() {
        if kit::button_response(ui, rect, icon::UPLOAD, label, id).clicked() {
            if let Some(file) = crate::studio::file_dialog::FileDialog::new().add_filter(filter, extensions).pick_file() {
                put(p, field, file.display().to_string());
            }
        }
        return;
    }
    let name = std::path::Path::new(&path).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or(path.clone());
    if kit::button_response(ui, rect, icon::CHECK, &name, id).clicked() {
        if let Some(file) = crate::studio::file_dialog::FileDialog::new().add_filter(filter, extensions).pick_file() {
            put(p, field, file.display().to_string());
        }
    }
    let forget = kit::glyph_button(ui, pos2(rect.right() - 17.0, rect.center().y), icon::X, 13.0, id.with("forget"), Some(t!("build-setting-mobile-remove-file").as_str()));
    if forget.clicked() { put(p, field, ""); }
}

fn track_label(track: &str) -> String {
    match track {
        "Internal" => t!("build-setting-mobile-track-internal"),
        "Alpha" => t!("build-setting-mobile-track-alpha"),
        "Beta" => t!("build-setting-mobile-track-beta"),
        "Production" => t!("build-setting-mobile-track-production"),
        other => other.to_string(),
    }
}

fn api_label(id: &str, label: &str) -> String {
    match id {
        "file_timestamp" => t!("build-setting-mobile-api-file-timestamp"),
        "boot_time" => t!("build-setting-mobile-api-boot-time"),
        "disk_space" => t!("build-setting-mobile-api-disk-space"),
        "active_keyboard" => t!("build-setting-mobile-api-active-keyboard"),
        "user_defaults" => t!("build-setting-mobile-api-user-defaults"),
        _ => label.to_string(),
    }
}

fn status(ui: &Ui, right: f32, cy: f32, s: Setup) {
    let (glyph, gc, label, tc) = match s {
        Setup::NotSetUp => (CIRCLE_DASHED, MUTED, t!("build-setting-mobile-not-set-up"), MUTED),
        Setup::Incomplete => (CIRCLE_ALERT, ORANGE_ROLE, t!("build-setting-mobile-incomplete"), TEXT),
        Setup::Ready => (CIRCLE_CHECK, GREEN_ROLE, t!("build-setting-mobile-ready"), TEXT),
    };
    let t = text(ui, pos2(right, cy), Align2::RIGHT_CENTER, &label, regular(BODY), color(ui, tc));
    text(ui, pos2(t.left() - 13.0, cy), Align2::CENTER_CENTER, &glyph.to_string(), lucide(12.0), color(ui, gc));
}

#[allow(clippy::too_many_arguments)]
fn card(ui: &mut Ui, x: f32, id: &str, glyph: char, title: &str, help: &str, open_default: bool,
    right: impl FnOnce(&mut Ui, f32, f32), pad: f32, content: impl FnOnce(&mut Ui, f32, f32)) {
    let top = ui.cursor().top();
    let edge = ui.painter().add(egui::Shape::Noop);
    space(ui, 16.0);
    let r = row(ui, 20.0);
    let cy = r.center().y;
    text(ui, pos2(x + 31.5, cy + 1.0), Align2::CENTER_CENTER, &glyph.to_string(), lucide(16.0), color(ui, MUTED));
    let (open, _) = fold_title(ui, x + 48.0, cy, title, CARD_TITLE, 13.0, Id::new(("mobile-deployment-card", id)), open_default);
    right(ui, x + kit::WIDE - 17.0, cy);
    if open {
        if !help.is_empty() {
            space(ui, 5.5);
            let r = row(ui, 17.0);
            text(ui, pos2(x + 48.0, r.center().y), Align2::LEFT_CENTER, help, regular(BODY), color(ui, MUTED));
        }
        content(ui, x + 24.0, top);
        space(ui, pad);
    } else {
        space(ui, 16.0);
    }
    let rect = Rect::from_min_max(pos2(x, top), pos2(x + kit::WIDE, ui.cursor().top()));
    ui.painter().set(edge, egui::Shape::rect_stroke(rect, 10, Stroke::new(1.0, color(ui, CARD_EDGE_ROLE)), StrokeKind::Inside));
}

fn store(app: &mut FlowApp, ui: &mut Ui, x: f32, logo: char, title: &str, tutorial: &str, docs: &str, deploy: &str, how: &str) -> bool {
    let r = row(ui, 32.0);
    let cy = r.center().y;
    text(ui, pos2(x + 10.0, cy), Align2::CENTER_CENTER, &logo.to_string(), brands(20.5), color(ui, TEXT));
    let (open, t) = fold_title(ui, x + 30.0, cy, title, STORE_TITLE, 13.0, Id::new(("mobile-deployment-store", title)), true);
    let (tr, clicked) = kit::chip(ui, t.right() + 12.0, cy, icon::PLAY, &t!("build-setting-mobile-tutorial"), Id::new(("mobile-deployment-tutorial", title)));
    if clicked { ui.ctx().open_url(egui::OpenUrl::new_tab(tutorial)); }
    let (_, clicked) = kit::chip(ui, tr.right() + 11.0, cy, icon::BOOK_OPEN, &t!("build-setting-mobile-docs"), Id::new(("mobile-deployment-docs", title)));
    if clicked { ui.ctx().open_url(egui::OpenUrl::new_tab(docs)); }
    let galley_w = ui.painter().layout_no_wrap(deploy.to_string(), regular(BODY), color(ui, TEXT)).size().x;
    let w = (galley_w + 22.0 + 30.0).round();
    let b = Rect::from_min_max(pos2(x + kit::WIDE - w, r.top()), pos2(x + kit::WIDE, r.bottom()));
    if kit::primary_button(ui, b, icon::ROCKET, deploy, Id::new(("mobile-deployment-deploy", title)), true).clicked() {
        app.toast(how.to_string());
    }
    space(ui, 8.5);
    let r = row(ui, 17.0);
    text(ui, pos2(x + 30.0, r.center().y), Align2::LEFT_CENTER, &t!("build-setting-mobile-not-deployed-yet"), regular(BODY), color(ui, MUTED));
    open
}

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    let pass = ui.ctx().cumulative_pass_nr();
    let last_id = Id::new("mobile-deployment-last-pass");
    let last = ui.ctx().data(|d| d.get_temp::<u64>(last_id));
    if last.is_none_or(|l| pass > l + 1) { ui.ctx().data_mut(|d| d.remove::<bool>(Id::new("mobile-deployment-source"))); }
    ui.ctx().data_mut(|d| d.insert_temp(last_id, pass));
    kit::page(ui, "mobile-deployment-scroll", |ui, card, x| content(app, ui, card, x));
}

fn content(app: &mut FlowApp, ui: &mut Ui, card: Rect, x: f32) {
    kit::app_header(ui, x, &t!("build-setting-mobile-title"), &[], &t!("build-setting-mobile-subtitle"));
    space(ui, 17.5);
    let r = row(ui, 18.0);
    let (open, _) = fold_title(ui, x, r.center().y, &t!("build-setting-mobile-deployment-source"), SECTION, 14.0, Id::new("mobile-deployment-source"), false);
    if open {
        space(ui, 7.0);
        let r = row(ui, 17.0);
        text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, &t!("build-setting-mobile-source-help"), regular(BODY), color(ui, MUTED));
        space(ui, 14.0);
        if kit::notice(ui, x, kit::NoticeStyle::MOBILE_DEPLOYMENT, &t!("build-setting-mobile-source-banner"), &t!("build-setting-mobile-open-github"), Id::new("mobile-deployment-open-github")).1 { crate::setting::control::open_section(app, "GitHub"); }
        space(ui, 21.0);
    } else {
        space(ui, 11.0);
    }
    kit::rule(ui, card);
    version(app, ui, x);
    kit::rule(ui, card);
    space(ui, 12.5);
    let how = t!("build-setting-mobile-how-app-store");
    if store(app, ui, x, APPLE, &t!("build-setting-mobile-app-store"), APP_STORE_TUTORIAL, APP_STORE_DOCS, &t!("build-setting-mobile-deploy-app-store"), &how) {
        space(ui, 17.5);
        app_store_connect(app, ui, x);
        space(ui, 12.0);
        one_click_setup(app, ui, x);
        space(ui, 12.0);
        privacy(app, ui, x);
        space(ui, 16.0);
        history(ui, x, "app-store");
        space(ui, 20.0);
    } else {
        space(ui, 13.0);
    }
    kit::rule(ui, card);
    space(ui, 12.0);
    let how = t!("build-setting-mobile-how-play-store");
    if store(app, ui, x, GOOGLE_PLAY, &t!("build-setting-mobile-play-store"), PLAY_STORE_TUTORIAL, PLAY_STORE_DOCS, &t!("build-setting-mobile-deploy-play-store"), &how) {
        space(ui, 17.5);
        kit::notice(ui, x, kit::NoticeStyle::MOBILE_DEPLOYMENT, &t!("build-setting-mobile-package-banner"), "", Id::new("mobile-deployment-package"));
        space(ui, 16.0);
        play_console(app, ui, x);
        space(ui, 16.0);
        advanced(app, ui, x);
        space(ui, 16.0);
        history(ui, x, "play-store");
    }
    space(ui, 38.0);
}

fn version(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    space(ui, 11.5);
    let r = row(ui, 18.0);
    let t = text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, &t!("build-setting-mobile-version"), bold(SECTION), color(ui, TEXT));
    let tip_version = [t!("build-setting-mobile-tip-version-1"), t!("build-setting-mobile-tip-version-2"), String::new(), t!("build-setting-mobile-tip-version-3"), t!("build-setting-mobile-tip-version-4"), t!("build-setting-mobile-tip-version-5")].join("\n");
    info(ui, t.right() + 8.0, r.center().y, Id::new("mobile-deployment-version-info"), &tip_version);
    space(ui, 3.5);
    let r = row(ui, 17.0);
    text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, &t!("build-setting-mobile-version-help"), regular(BODY), color(ui, MUTED));
    space(ui, 14.5);
    let r = row(ui, LABEL_ROW);
    kit::label(ui, x, r.center().y, &t!("build-setting-mobile-app-version"), false);
    kit::label(ui, x + 264.0, r.center().y, &t!("build-setting-mobile-build-number"), false);
    space(ui, 6.0);
    let r = row(ui, FIELD);
    let p = app.project.scope();
    let id = Id::new("mobile-deployment-version");
    let saved = value(p, &setting::deploy::VERSION);
    let shown = kit::draft(ui, id, &saved);
    let border = if shown.is_empty() || version_valid(&shown) { Border::Normal } else { Border::Error };
    let e = field(ui, Rect::from_min_size(pos2(x, r.top()), vec2(248.0, FIELD)), id, &saved, "1.0.0", HINT_ROLE, kit::any, border, true);
    if e.changed && (e.text.is_empty() || version_valid(&e.text)) { put(p, &setting::deploy::VERSION, e.text.clone()); }
    let saved = value(p, &setting::deploy::BUILD);
    let e = field(ui, Rect::from_min_size(pos2(x + 264.0, r.top()), vec2(248.0, FIELD)), Id::new("mobile-deployment-build"), &saved, "", HINT_ROLE, kit::digits, Border::Normal, true);
    if e.changed { put(p, &setting::deploy::BUILD, e.text); }
    space(ui, 19.5);
}

fn app_store_connect(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    let setup = app_store_setup(&app.project);
    card(ui, x, "app-store-connect", KEY_ROUND, "App Store Connect", &t!("build-setting-mobile-asc-help"), true, |ui, right, cy| status(ui, right, cy, setup), 16.0, |ui, cx, _| {
        let p = app.project.scope();
        space(ui, 22.0);
        let r = row(ui, LABEL_ROW);
        label_tip(ui, cx, r.center().y, &t!("build-setting-mobile-issuer-id"), Id::new("mobile-deployment-tip-issuer"), &t!("build-setting-mobile-tip-issuer"));
        label_tip(ui, cx + HALF + 16.0, r.center().y, &t!("build-setting-mobile-private-key"), Id::new("mobile-deployment-tip-private-key"), &t!("build-setting-mobile-tip-private-key"));
        space(ui, 6.0);
        let r = row(ui, FIELD);
        text_field(ui, p, Rect::from_min_size(pos2(cx, r.top()), vec2(HALF, FIELD)), &setting::deploy::ASC_ISSUER);
        upload(ui, p, Rect::from_min_size(pos2(cx + HALF + 16.0, r.top()), vec2(HALF, FIELD)), &setting::deploy::ASC_PRIVATE_KEY, &t!("build-setting-mobile-upload-private-key"), &t!("build-setting-mobile-private-key"), &["p8"]);
        space(ui, 17.0);
        let r = row(ui, LABEL_ROW);
        label_tip(ui, cx, r.center().y, &t!("build-setting-mobile-key-id"), Id::new("mobile-deployment-tip-key-id"), &t!("build-setting-mobile-tip-key-id"));
        label_tip(ui, cx + HALF + 16.0, r.center().y, &t!("build-setting-mobile-app-id"), Id::new("mobile-deployment-tip-app-id"), &t!("build-setting-mobile-tip-app-id"));
        space(ui, 6.0);
        let r = row(ui, FIELD);
        text_field(ui, p, Rect::from_min_size(pos2(cx, r.top()), vec2(HALF, FIELD)), &setting::deploy::ASC_KEY_ID);
        let id = Id::new("mobile-deployment-app-id");
        let saved = value(p, &setting::deploy::APP_ID);
        let shown = kit::draft(ui, id, &saved);
        let border = if app_id_valid(&shown) { Border::Normal } else { Border::Error };
        let e = field(ui, Rect::from_min_size(pos2(cx + HALF + 16.0, r.top()), vec2(HALF, FIELD)), id, &saved, "", HINT_ROLE, kit::any, border, false);
        if e.changed && app_id_valid(&e.text) { put(p, &setting::deploy::APP_ID, e.text); }

        space(ui, 12.0);
        let r = row(ui, LABEL_ROW);
        label_tip(ui, cx, r.center().y, &t!("build-setting-mobile-team-id"), Id::new("mobile-deployment-tip-team-id"), &t!("build-setting-mobile-tip-team-id"));
        label_tip(ui, cx + HALF + 16.0, r.center().y, &t!("build-setting-mobile-google-ios-client-id"), Id::new("mobile-deployment-tip-google-ios"), &t!("build-setting-mobile-tip-google-ios"));
        space(ui, 5.0);
        let r = row(ui, FIELD);
        let tid_id = Id::new("mobile-deployment-team-id");
        let saved_tid = value(p, &setting::deploy::TEAM_ID);
        let shown_tid = kit::draft(ui, tid_id, &saved_tid);
        let tid_border = if shown_tid.trim().is_empty() || team_id_valid(&shown_tid.to_ascii_uppercase()) { Border::Normal } else { Border::Error };
        let e = field(ui, Rect::from_min_size(pos2(cx, r.top()), vec2(HALF, FIELD)), tid_id, &saved_tid, &t!("build-setting-mobile-team-id-hint"), HINT_ROLE, |c| c.is_ascii_alphanumeric(), tid_border, false);
        if e.changed { put(p, &setting::deploy::TEAM_ID, e.text.to_ascii_uppercase()); }
        let saved_google = value(p, &setting::deploy::GOOGLE_IOS_CLIENT_ID);
        let e = field(ui, Rect::from_min_size(pos2(cx + HALF + 16.0, r.top()), vec2(HALF, FIELD)), Id::new("mobile-deployment-google-ios-client-id"), &saved_google, &t!("build-setting-mobile-google-ios-hint"), HINT_ROLE, kit::any, Border::Normal, false);
        if e.changed { put(p, &setting::deploy::GOOGLE_IOS_CLIENT_ID, e.text.trim().to_string()); }

        space(ui, 12.0);
        let r = row(ui, LABEL_ROW);
        label_tip(ui, cx, r.center().y, &t!("build-setting-mobile-apns-key-id"), Id::new("mobile-deployment-tip-apns-key-id"), &t!("build-setting-mobile-tip-apns-key-id"));
        label_tip(ui, cx + HALF + 16.0, r.center().y, &t!("build-setting-mobile-apns-private-key"), Id::new("mobile-deployment-tip-apns-private-key"), &t!("build-setting-mobile-tip-apns-private-key"));
        space(ui, 5.0);
        let r = row(ui, FIELD);
        let saved_apns_key = value(p, &setting::deploy::APNS_KEY_ID);
        let e = field(ui, Rect::from_min_size(pos2(cx, r.top()), vec2(HALF, FIELD)), Id::new("mobile-deployment-apns-key-id"), &saved_apns_key, &t!("build-setting-mobile-apns-key-hint"), HINT_ROLE, kit::any, Border::Normal, false);
        if e.changed { put(p, &setting::deploy::APNS_KEY_ID, e.text.trim().to_string()); }
        upload(ui, p, Rect::from_min_size(pos2(cx + HALF + 16.0, r.top()), vec2(HALF, FIELD)), &setting::deploy::APNS_PRIVATE_KEY, &t!("build-setting-mobile-upload-apns-key"), &t!("build-setting-mobile-apns-private-key"), &["p8"]);

        space(ui, 8.0);
        let r = row(ui, 26.0);
        if let Some(v) = switch_at(ui, cx, r.center().y, Id::new("mobile-deployment-apns-sandbox"), &t!("build-setting-mobile-apns-sandbox"), apns_sandbox(p), &t!("build-setting-mobile-tip-apns-sandbox")) {
            put(p, &setting::deploy::APNS_SANDBOX, if v { "true" } else { "" });
        }
    });
}

fn readiness_item(ui: &Ui, x: f32, cy: f32, label_text: &str, ready: bool) {
    let (glyph, gc, tc) = if ready {
        (CIRCLE_CHECK, GREEN_ROLE, TEXT)
    } else {
        (CIRCLE_DASHED, MUTED, MUTED)
    };
    text(ui, pos2(x + 6.0, cy), Align2::CENTER_CENTER, &glyph.to_string(), lucide(12.0), color(ui, gc));
    text(ui, pos2(x + 17.0, cy), Align2::LEFT_CENTER, label_text, regular(BODY), color(ui, tc));
}

fn one_click_setup(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    let top = ui.cursor().top();
    let edge = ui.painter().add(egui::Shape::Noop);
    space(ui, 12.0);
    let r = row(ui, 30.0);
    let cy = r.center().y;
    text(ui, pos2(x + 31.5, cy), Align2::CENTER_CENTER, &icon::WAND_SPARKLES.to_string(), lucide(16.0), color(ui, LINK_ROLE));
    text(ui, pos2(x + 48.0, cy), Align2::LEFT_CENTER, &t!("build-setting-mobile-one-click-title"), bold(CARD_TITLE), color(ui, TEXT));
    let btn_label = t!("build-setting-mobile-one-click-btn");
    let bw = (ui.painter().layout_no_wrap(btn_label.clone(), regular(BODY), color(ui, TEXT)).size().x + 22.0 + 28.0).round();
    let btn = Rect::from_min_max(pos2(x + kit::WIDE - 18.0 - bw, r.top()), pos2(x + kit::WIDE - 18.0, r.bottom()));
    if kit::primary_button(ui, btn, icon::WAND_SPARKLES, &btn_label, Id::new("mobile-deployment-one-click"), true).clicked() {
        let report = sync_all_environments(app.project.scope());
        let count = report.applied.len().to_string();
        let msg = if let Some(warning) = report.warnings.first() {
            t!("build-setting-mobile-sync-warn", count = count.as_str(), warning = warning.as_str())
        } else {
            t!("build-setting-mobile-sync-ok", count = count.as_str())
        };
        app.toast(msg);
    }
    space(ui, 4.0);
    let r = row(ui, 16.0);
    text(ui, pos2(x + 48.0, r.center().y), Align2::LEFT_CENTER, &t!("build-setting-mobile-one-click-help"), regular(BODY), color(ui, MUTED));
    space(ui, 10.0);
    let r = row(ui, 22.0);
    let cy = r.center().y;
    let p = &app.project;
    let checks = [
        (t!("build-setting-mobile-check-asc"), app_store_setup(p) == Setup::Ready),
        (t!("build-setting-mobile-check-team"), team_id_valid(&team_id(p))),
        (t!("build-setting-mobile-check-apns"), apns_ready(p)),
        (t!("build-setting-mobile-check-google"), reversed_google_client_id(p).is_some()),
        (t!("build-setting-mobile-check-play"), play_setup(p) == Setup::Ready),
    ];
    let col_w = (kit::WIDE - 72.0) / checks.len() as f32;
    for (i, (label_text, ok)) in checks.iter().enumerate() {
        readiness_item(ui, x + 48.0 + i as f32 * col_w, cy, label_text, *ok);
    }
    space(ui, 12.0);
    let rect = Rect::from_min_max(pos2(x, top), pos2(x + kit::WIDE, ui.cursor().top()));
    ui.painter().set(edge, egui::Shape::rect_stroke(rect, 10, Stroke::new(1.0, color(ui, CARD_EDGE_ROLE)), StrokeKind::Inside));
}

fn text_field(ui: &mut Ui, p: &mut Project, rect: Rect, field_key: &setting::Key) {
    let saved = value(p, field_key);
    let e = field(ui, rect, Id::new(("mobile-deployment-field", field_key.name())), &saved, "", HINT_ROLE, kit::any, Border::Normal, false);
    if e.changed { put(p, field_key, e.text); }
}

fn privacy(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    let n = declared(&app.project);
    let count = t!("build-setting-mobile-apis-declared", count = n as u64);
    card(ui, x, "privacy-manifest", SHIELD_CHECK, &t!("build-setting-mobile-privacy-manifest"), &t!("build-setting-mobile-privacy-help"), false,
        |ui, right, cy| { text(ui, pos2(right, cy), Align2::RIGHT_CENTER, &count, regular(BODY), color(ui, MUTED)); }, 25.0, |ui, cx, _| {
        let p = app.project.scope();
        space(ui, 20.5);
        for (i, api) in APIS.iter().enumerate() {
            if i > 0 { space(ui, 8.0); }
            let r = row(ui, 32.0);
            let cy = r.center().y;
            let on = api_on(p, api);
            if let Some(v) = switch_at(ui, cx, cy, Id::new(("mobile-deployment-api", api.id)), &api_label(api.id, api.label), on, &t!("build-setting-mobile-api-tooltip", category = api.category)) {
                api.key().set(p, v);
            }
            if on {
                let current = api.reasons.iter().position(|r| *r == api_reason(p, api));
                let rect = Rect::from_min_size(pos2(cx + 292.0, r.top()), vec2(140.0, FIELD));
                if let Some(i) = kit::select_with(ui, rect, Id::new(("mobile-deployment-reason", api.id)), current, api.reasons, &t!("build-setting-mobile-reason"), kit::SelectStyle::MOBILE_DEPLOYMENT) {
                    api.reason_key().set(p, api.reasons[i]);
                }
            }
        }
        space(ui, 17.5);
        let r = row(ui, 17.0);
        let (_, clicked) = link(ui, cx, r.center().y, &t!("build-setting-mobile-about-reason-apis"), Id::new("mobile-deployment-reason-docs"));
        if clicked { ui.ctx().open_url(egui::OpenUrl::new_tab(REASON_DOCS)); }
    });
}

fn history(ui: &mut Ui, x: f32, id: &str) {
    card(ui, x, &format!("{id}-history"), HISTORY, &t!("build-setting-mobile-deployment-history"), "", false, |_, _, _| {}, 24.0, |ui, cx, _| {
        space(ui, 22.0);
        let r = row(ui, 17.0);
        text(ui, pos2(cx, r.center().y), Align2::LEFT_CENTER, &t!("build-setting-mobile-no-deployments"), regular(BODY), color(ui, MUTED));
    });
}

fn play_console(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    let setup = play_setup(&app.project);
    card(ui, x, "google-play-console", KEY_ROUND, "Google Play Console", &t!("build-setting-mobile-gpc-help"), true, |ui, right, cy| status(ui, right, cy, setup), 24.0, |ui, cx, _| {
        let p = app.project.scope();
        space(ui, 22.0);
        let r = row(ui, LABEL_ROW);
        label_tip(ui, cx, r.center().y, &t!("build-setting-mobile-play-track"), Id::new("mobile-deployment-tip-track"), &t!("build-setting-mobile-tip-track"));
        let l = label_tip(ui, cx + HALF + 16.0, r.center().y, &t!("build-setting-mobile-service-account"), Id::new("mobile-deployment-tip-service"), &t!("build-setting-mobile-tip-service-account"));
        let (_, clicked) = link(ui, l.right() + 8.0, r.center().y, &t!("build-setting-mobile-instructions"), Id::new("mobile-deployment-instructions"));
        if clicked { ui.ctx().open_url(egui::OpenUrl::new_tab(SERVICE_ACCOUNT_DOCS)); }
        space(ui, 6.0);
        let r = row(ui, FIELD);
        let track = value(p, &setting::deploy::TRACK);
        let current = TRACKS.iter().position(|t| t.eq_ignore_ascii_case(&track));
        let tracks: Vec<String> = TRACKS.iter().map(|t| track_label(t)).collect();
        let tracks: Vec<&str> = tracks.iter().map(String::as_str).collect();
        if let Some(i) = kit::select_with(ui, Rect::from_min_size(pos2(cx, r.top()), vec2(HALF, FIELD)), Id::new("mobile-deployment-track"), current, &tracks, &t!("build-setting-mobile-unset"), kit::SelectStyle::MOBILE_DEPLOYMENT) {
            put(p, &setting::deploy::TRACK, TRACKS[i].to_lowercase());
        }
        upload(ui, p, Rect::from_min_size(pos2(cx + HALF + 16.0, r.top()), vec2(HALF, FIELD)), &setting::deploy::PLAY_SERVICE_ACCOUNT, &t!("build-setting-mobile-upload-credentials"), &t!("build-setting-mobile-service-account"), &["json"]);
    });
}

fn advanced(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    card(ui, x, "play-advanced", SLIDERS, &t!("build-setting-mobile-advanced-settings"), "", false, |_, _, _| {}, 18.0, |ui, cx, _| {
        let p = app.project.scope();
        space(ui, 15.0);
        let r = row(ui, 30.0);
        let on = flag(p, &setting::deploy::UPLOAD_KEYSTORE);
        if let Some(v) = switch_at(ui, cx, r.center().y, Id::new("mobile-deployment-upload-keystore"), &t!("build-setting-mobile-upload-keystore"), on, &t!("build-setting-mobile-tip-upload-keystore")) {
            put(p, &setting::deploy::UPLOAD_KEYSTORE, if v { "true" } else { "" });
        }
        if on {
            space(ui, 12.0);
            let r = row(ui, LABEL_ROW);
            label_tip(ui, cx, r.center().y, &t!("build-setting-mobile-keystore-file"), Id::new("mobile-deployment-tip-keystore-file"), &t!("build-setting-mobile-tip-keystore-file"));
            label_tip(ui, cx + HALF + 16.0, r.center().y, &t!("build-setting-mobile-keystore-alias"), Id::new("mobile-deployment-tip-keystore-alias"), &t!("build-setting-mobile-tip-keystore-alias"));
            space(ui, 6.0);
            let r = row(ui, FIELD);
            upload(ui, p, Rect::from_min_size(pos2(cx, r.top()), vec2(HALF, FIELD)), &setting::deploy::KEYSTORE, &t!("build-setting-mobile-upload-keystore"), &t!("build-setting-mobile-keystore"), &["jks", "keystore"]);
            let k = key(p, &setting::deploy::KEYSTORE_ALIAS);
            let saved = k.or(p, "mykey");
            let e = field(ui, Rect::from_min_size(pos2(cx + HALF + 16.0, r.top()), vec2(HALF, FIELD)), Id::new("mobile-deployment-alias"), &saved, "", HINT_ROLE, kit::any, Border::Normal, false);
            if e.changed { k.set(p, e.text); }
            space(ui, 14.0);
        } else {
            space(ui, 2.0);
        }
        for (i, (field_key, name, tooltip)) in [(setting::deploy::CHANGES_NOT_SENT, t!("build-setting-mobile-changes-not-sent"), t!("build-setting-mobile-tip-changes-not-sent")), (setting::deploy::SUBMIT_DRAFT, t!("build-setting-mobile-submit-draft"), t!("build-setting-mobile-tip-submit-draft"))].into_iter().enumerate() {
            if i > 0 { space(ui, 1.0); }
            let r = row(ui, 30.0);
            if let Some(v) = switch_at(ui, cx, r.center().y, Id::new(("mobile-deployment-switch", field_key.name())), &name, flag(p, &field_key), &tooltip) {
                put(p, &field_key, if v { "true" } else { "" });
            }
        }
    });
}

#[cfg(test)]
mod ui_tests {
    use crate::gate::settings_parity::{parse_state, render};

    fn texts(state: serde_json::Value) -> String {
        let dir = crate::repo::root().join("target/test-scratch/mobile-deployment");
        let mut state = state;
        state["section"] = "Mobile Deployment".into();
        let state = parse_state(&state).unwrap();
        let file = render(&state, &dir).unwrap();
        std::fs::read_to_string(file.with_extension("txt")).unwrap()
    }

    #[test]
    fn the_page_shows_the_originals_parts() {
        let t = texts(serde_json::json!({"capture": "top"}));
        for s in ["\tMobile Deployment App Store", "\tDeployment Source", "\tVersion", "\tApp Store", "\tDeploy to App Store", "\tApp Store Connect", "\tApple Team ID", "\tAPNs Push Key ID", "\tOne-Click Environment Configuration", "\tConfigure All Environments", "\tNot set up", "\tPrivacy Manifest", "\tNo APIs declared"] {
            assert!(t.contains(s), "{s}: {t}");
        }
        let t = texts(serde_json::json!({"capture": "bottom", "steps": [{"scroll": -2000}, {"click": "Advanced Settings"}, {"scroll": -2000}, {"click": "Upload Keystore"}]}));
        assert!(t.contains("\tGoogle Play Store") && t.contains("\tKeystore Alias") && t.contains("\tmykey") && t.contains("\tUnset"), "{t}");
    }

    #[test]
    fn app_version_drops_an_invalid_value_and_takes_1_0_3_plus_2() {
        let t = texts(serde_json::json!({"capture": "v1", "steps": [{"click_at": [533, 272]}, {"type": "abc"}, {"blur": true}]}));
        assert!(!t.lines().any(|l| l.ends_with("\tabc")), "{t}");
        let t = texts(serde_json::json!({"capture": "v2", "steps": [{"click_at": [533, 272]}, {"type": "1.0.3+2"}, {"blur": true}]}));
        assert!(t.lines().any(|l| l.ends_with("\t1.0.3+2")), "{t}");
        let t = texts(serde_json::json!({"capture": "b", "steps": [{"click_at": [797, 272]}, {"type": "-1a"}, {"blur": true}]}));
        assert!(t.lines().any(|l| l.ends_with("\t1")), "{t}");
    }

    #[test]
    fn app_id_can_be_emptied_and_sets_the_status() {
        let t = texts(serde_json::json!({"capture": "a1", "settings": {"deploy.app_id": "0000000000"}, "steps": [{"click_at": [1169, 586]}, {"key": "End"}, {"key": "Backspace", "times": 10}, {"blur": true}]}));
        assert!(!t.contains("0000000000") && t.contains("\tNot set up"), "{t}");
        let t = texts(serde_json::json!({"capture": "a2", "steps": [{"click_at": [1169, 586]}, {"type": "123"}, {"blur": true}]}));
        assert!(!t.lines().any(|l| l.ends_with("\t123")) && t.contains("\tNot set up"), "{t}");
        let t = texts(serde_json::json!({"capture": "a3", "steps": [{"click_at": [673, 515]}, {"type": "abc"}, {"blur": true}]}));
        assert!(t.contains("\tIncomplete"), "{t}");
    }

    #[test]
    fn a_reason_is_kept_when_its_api_is_turned_off_and_on() {
        let t = texts(serde_json::json!({"capture": "r", "settings": {"privacy.api.file_timestamp": "true", "privacy.api.file_timestamp.reason": "DDA9.1"},
            "steps": [{"click": "Privacy Manifest"}, {"scroll": -201}, {"click": "File timestamp APIs"}, {"click": "File timestamp APIs"}]}));
        assert!(t.contains("\tDDA9.1") && t.contains("\t1 API declared"), "{t}");
    }
}
