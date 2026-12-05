pub use fullapp_build_core::setting::project_setup::dynamic_links::*;
use crate::core::model::Project;
use crate::core::project_setting::{dl, Key};
use fullapp_ui::control::{self as k, icon};
use egui::{pos2, vec2, Align2, Id, Rect, Sense, Stroke, StrokeKind, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};

pub fn open_dialog(ctx: &egui::Context) {
    let mut v: View = k::get(ctx, "dynamic-links-view");
    v.dialog = Some(Draft::default());
    k::set(ctx, "dynamic-links-view", v);
}

pub const UNIFIED_NAME: &str = "Dynamic Links";

const UNIFIED_TAB_ID: &str = "dl-unified-tab";
const UNIFIED_BAR_HEIGHT: f32 = 56.0;
const UNIFIED_PILL_HEIGHT: f32 = 32.0;
const UNIFIED_PILL_GAP: f32 = 8.0;

fn tab_for_name(name: &str) -> Option<usize> {
    let trimmed = name.trim();
    let sub = match trimmed.split_once('>') {
        Some((group, rest)) if group.trim().eq_ignore_ascii_case("DYNAMIC LINKS") => rest.trim(),
        Some(_) => return None,
        None => trimmed,
    };
    if sub.eq_ignore_ascii_case("Setup") {
        Some(0)
    } else if sub.eq_ignore_ascii_case("Links") {
        Some(1)
    } else if sub.eq_ignore_ascii_case("Analytics") {
        Some(2)
    } else {
        None
    }
}

pub fn shown_in(name: &str) -> &str {
    if tab_for_name(name).is_some() { UNIFIED_NAME } else { name }
}

pub fn unified_page(app: &mut crate::studio::FlowApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let tab_id = Id::new(UNIFIED_TAB_ID);
    let mut selected = ctx.data(|d| d.get_temp::<usize>(tab_id)).unwrap_or(0).min(2);
    if let Some(focus) = app.schema.settings_focus.take() {
        if let Some(index) = tab_for_name(&focus) {
            selected = index;
        }
    }

    let card_id = Id::new("settings_card_rect");
    let prev_card = ctx.data(|d| d.get_temp::<Rect>(card_id));
    let card = prev_card.unwrap_or_else(|| ui.max_rect());
    let bar_bottom = (card.top() + UNIFIED_BAR_HEIGHT).min(card.bottom());
    let bar_rect = Rect::from_min_max(card.min, pos2(card.right(), bar_bottom));

    let tabs = [
        ('\u{e154}', t!("build-setting-page-setup"), "setup"),
        ('\u{e102}', t!("build-setting-page-links"), "links"),
        ('\u{e2a5}', t!("build-setting-page-analytics"), "analytics"),
    ];

    ui.scope_builder(egui::UiBuilder::new().max_rect(bar_rect), |ui| {
        ui.set_clip_rect(bar_rect);
        let cy = bar_rect.center().y;
        let mut tx = card.left() + 1.0 + k::INSET;

        for (index, (glyph, label, key)) in tabs.iter().enumerate() {
            let active = index == selected;
            let font = if active { k::semibold(k::BODY) } else { k::regular(k::BODY) };
            let text_w = k::width(ui, label, font.clone());
            let pill_w = 12.0 + 15.0 + 7.0 + text_w + 12.0;
            let pill = Rect::from_min_size(pos2(tx, cy - UNIFIED_PILL_HEIGHT / 2.0), vec2(pill_w, UNIFIED_PILL_HEIGHT));
            let resp = ui.interact(pill, Id::new(("dl-unified-tab-btn", *key)), Sense::click());
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if resp.clicked() {
                selected = index;
            }
            if active {
                ui.painter().rect(
                    pill,
                    8,
                    color(ui, Role::FormHover),
                    Stroke::new(1.0, color(ui, Role::FormAccent)),
                    StrokeKind::Inside,
                );
            } else if resp.hovered() {
                ui.painter().rect_filled(pill, 8, color(ui, Role::FormHover).gamma_multiply(0.55));
            }
            let ink = color(ui, if active || resp.hovered() { Role::FormText } else { Role::FormTextMuted });
            k::glyph(ui, pos2(pill.left() + 19.5, cy), *glyph, 14.0, ink);
            k::text_at(ui, pill.left() + 34.0, cy, label, font, ink);
            tx = pill.right() + UNIFIED_PILL_GAP;
        }

        ui.painter().hline((card.left() + 1.0)..=(card.right() - 1.0), bar_bottom - 0.5, Stroke::new(1.0, color(ui, Role::FormRule)));
    });

    ctx.data_mut(|d| d.insert_temp(tab_id, selected));

    let detail_rect = Rect::from_min_max(pos2(card.left(), bar_bottom), card.max);
    ctx.data_mut(|d| d.insert_temp(card_id, detail_rect));
    match selected {
        0 => setup_page(app, ui),
        1 => links_section(app, ui),
        _ => analytics_section(app, ui),
    }
    ctx.data_mut(|d| match prev_card {
        Some(rect) => d.insert_temp(card_id, rect),
        None => d.remove::<Rect>(card_id),
    });
}

pub fn setup_page(app: &mut crate::studio::FlowApp, ui: &mut Ui) { page(app, ui, "Setup") }
pub fn links_section(app: &mut crate::studio::FlowApp, ui: &mut Ui) { page(app, ui, "Links") }
pub fn analytics_section(app: &mut crate::studio::FlowApp, ui: &mut Ui) { page(app, ui, "Analytics") }

fn page(app: &mut crate::studio::FlowApp, ui: &mut Ui, name: &str) {
    let ctx = ui.ctx().clone();
    let mut v: View = k::get(&ctx, "dynamic-links-view");
    let mut go_setup = false;
    match name {
        "Setup" => k::titled_page(ui, "dl-setup", &t!("build-setting-dynamic-links-setup"), &t!("build-setting-dynamic-links-setup-subtitle"), &[(icon::BOOK_OPEN, &t!("build-setting-dynamic-links-docs"), DOCS)], |ui, card, x| setup(app.project.scope(), ui, card, x)),
        "Links" => title_only(ui, "dl-links", &t!("build-setting-dynamic-links-links"), |ui, x| go_setup = links_page(app.project.scope(), ui, &mut v, x)),
        _ => k::titled_page(ui, "dl-analytics", &t!("build-setting-dynamic-links-analytics"), &t!("build-setting-dynamic-links-analytics-subtitle"), &[(icon::BOOK_OPEN, &t!("build-setting-dynamic-links-docs"), DOCS)], |ui, _, x| go_setup = analytics_page(&app.project, ui, x)),
    }
    if v.dialog.is_some() { dialog(app.project.scope(), &ctx, &mut v); }
    if go_setup {
        if crate::setting::SECTIONS.get(app.schema.settings_sel).is_some_and(|s| s.name == UNIFIED_NAME) {
            ctx.data_mut(|d| d.insert_temp(Id::new(UNIFIED_TAB_ID), 0usize));
        } else if let Some(i) = crate::setting::SECTIONS.iter().position(|s| s.group == "DYNAMIC LINKS" && s.name == "Setup") {
            app.schema.settings_sel = i;
        }
    }
    k::toasts(&ctx);
    k::set(&ctx, "dynamic-links-view", v);
}

fn title_only(ui: &mut Ui, id: &str, title: &str, content: impl FnOnce(&mut Ui, f32)) {
    let card = ui.ctx().data(|d| d.get_temp::<Rect>(Id::new("settings_card_rect"))).unwrap_or_else(|| ui.max_rect());
    let inner = card.shrink(1.0);
    ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
        ui.set_clip_rect(inner);
        egui::ScrollArea::vertical().id_salt((id, "scroll")).auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            ui.set_width(inner.width());
            let x = inner.left() + fullapp_ui::control::INSET;
            ui.add_space(28.5);
            let (r, _) = ui.allocate_exact_size(vec2(inner.width(), 25.0), Sense::hover());
            let t = k::text_at(ui, x, r.center().y, title, k::bold(fullapp_ui::control::TITLE), color(ui, Role::FormText));
            let (_, clicked) = k::chip(ui, t.right() + 10.5, r.center().y, icon::BOOK_OPEN, &t!("build-setting-dynamic-links-docs"), ui.id().with(("chip", (id, "docs"))));
            if clicked { ui.ctx().open_url(egui::OpenUrl::new_tab(DOCS)); }
            ui.set_width(inner.right() - 20.0 - x);
            content(ui, x);
        });
    });
}

fn badge(ui: &mut Ui, x: f32, cy: f32) {
    let font = k::regular(k::BODY);
    let addon = t!("build-setting-dynamic-links-add-on");
    let w = k::width(ui, &addon, font.clone()) + 34.0;
    let rect = Rect::from_min_size(pos2(x, cy - 12.0), vec2(w, 24.0));
    let response = ui.interact(rect, ui.id().with("dl-addon"), Sense::hover());
    let lit = response.hovered();
    ui.painter().rect(rect, 12, color(ui, if lit { Role::BuildSettingDynamicLinksBadgeFillHover } else { Role::BuildSettingDynamicLinksBadgeFill }), Stroke::new(1.0, color(ui, if lit { Role::BuildSettingDynamicLinksBadgeEdgeHover } else { Role::BuildSettingDynamicLinksBadgeEdge })), StrokeKind::Inside);
    k::glyph(ui, pos2(rect.left() + 15.5, cy), CROWN, 12.0, color(ui, Role::FormAccent));
    k::text_at(ui, rect.left() + 25.0, cy, &addon, font, color(ui, Role::FormAccent));
    if response.hovered() { k::hover_tip_rich(ui, &response, &[(t!("build-setting-dynamic-links-paid").as_str(), color(ui, Role::FormText))], 250.0); }
}

fn setup(p: &mut Project, ui: &mut Ui, _card: Rect, x: f32) {
    let top = ui.cursor().min.y;
    let cy = top + 27.5;
    let (on, label) = crate::setting::control::flag_switch(p, ui, x, cy, &dl::ENABLED, &t!("build-setting-dynamic-links-enable-fullapp-dynamic-links"));
    badge(ui, label.right() + 12.0, cy);
    k::text_at(ui, x + 42.0, cy + 25.0, &t!("build-setting-dynamic-links-paid"), k::regular(fullapp_ui::control::NOTE), color(ui, Role::FormTextMuted));
    let mut bottom = cy + 34.0;
    if on {
        let mut y = cy + 59.0;
        y = card(ui, x, y, &t!("build-setting-dynamic-links-link-domain"), &t!("build-setting-dynamic-links-link-domain-help"), |ui, first| {
            let error = (!dl::DOMAIN.is_blank(p) && domain(p).is_none()).then(|| t!("build-setting-dynamic-links-enter-a-domain"));
            setting(p, ui, x + 24.0, first, &dl::DOMAIN, &t!("build-setting-dynamic-links-domain"), "links.example.com", error.as_deref())
        }) + 17.0;
        y = card(ui, x, y, "Android", &t!("build-setting-dynamic-links-app-links-help"), |ui, first| {
            k::text_at(ui, x + 24.0, first, &t!("build-setting-dynamic-links-package-name"), k::regular(k::BODY), color(ui, Role::FormTextMuted));
            k::text_at(ui, x + 24.0, first + 22.0, &crate::setting::general::app_details::android_package(p), k::regular(k::BODY), color(ui, Role::FormText));
            let value = dl::ANDROID_SHA256.get(p);
            let bad = value.split([',', '\n']).map(str::trim).find(|s| !s.is_empty() && fingerprint_error(s).is_some()).and_then(fingerprint_error);
            setting(p, ui, x + 24.0, first + 57.0, &dl::ANDROID_SHA256, &t!("build-setting-dynamic-links-sha-256-certificate-fingerprint"), "AB:CD:…", bad.as_deref())
        }) + 17.0;
        y = card(ui, x, y, "iOS", &t!("build-setting-dynamic-links-universal-links-help"), |ui, first| {
            k::text_at(ui, x + 24.0, first, &t!("build-setting-dynamic-links-bundle-id"), k::regular(k::BODY), color(ui, Role::FormTextMuted));
            k::text_at(ui, x + 24.0, first + 22.0, &crate::setting::general::app_details::ios_bundle(p), k::regular(k::BODY), color(ui, Role::FormText));
            let team = dl::TEAM_ID.get(p);
            let error = (!team.trim().is_empty() && !team_valid(team.trim())).then(|| t!("build-setting-dynamic-links-enter-your-apple-team-id"));
            setting(p, ui, x + 24.0, first + 57.0, &dl::TEAM_ID, &t!("build-setting-dynamic-links-apple-team-id"), "ABCDE12345", error.as_deref())
        });
        bottom = y;
    }
    let used = bottom + 37.0 - ui.cursor().min.y;
    ui.allocate_space(vec2(1.0, used.max(0.0)));
}

fn card(ui: &mut Ui, x: f32, top: f32, title: &str, help: &str, body: impl FnOnce(&mut Ui, f32) -> f32) -> f32 {
    k::text_at(ui, x + 24.0, top + 26.0, title, k::semibold(14.5), color(ui, Role::FormText));
    k::text_at(ui, x + 24.0, top + 49.0, help, k::regular(k::BODY), color(ui, Role::FormTextMuted));
    let bottom = body(ui, top + 88.0) + 24.0;
    ui.painter().rect_stroke(Rect::from_min_max(pos2(x, top), pos2(x + 1040.0, bottom)), 10, Stroke::new(1.0, color(ui, Role::BuildSettingDynamicLinksCardEdge)), StrokeKind::Inside);
    bottom
}

#[allow(clippy::too_many_arguments)]
fn setting(p: &mut Project, ui: &mut Ui, x: f32, cy: f32, key: &Key, label: &str, hint: &str, error: Option<&str>) -> f32 {
    k::label(ui, x, cy, label, false);
    let rect = Rect::from_min_size(pos2(x, cy + 14.0), vec2(480.0, 32.0));
    let id = Id::new(("dl-field", key.name()));
    let focused = ui.memory(|m| m.has_focus(id));
    k::field_frame(ui, rect, focused, error.is_some());
    let mut value = key.get(p);
    if k::line_edit(ui, rect, id, &mut value, Some(hint), (8, 8), false).changed() { key.set(p, value); }
    match error {
        Some(e) => { k::field_message(ui, rect, 11.0, e); rect.bottom() + 16.0 }
        None => rect.bottom(),
    }
}

fn empty_card(ui: &mut Ui, x: f32, top: f32, glyph: char, title: &str, line: &str, button: &str, id: &str) -> (bool, f32) {
    let right = x + 1152.0;
    let rect = Rect::from_min_max(pos2(x, top), pos2(right, top + 233.0));
    ui.painter().rect_stroke(rect, 10, Stroke::new(1.0, color(ui, Role::BuildSettingDynamicLinksEmptyEdge)), StrokeKind::Inside);
    let cx = rect.center().x;
    k::glyph(ui, pos2(cx, top + 64.5), glyph, 28.0, color(ui, Role::FormTextMuted));
    ui.painter().text(pos2(cx, top + 103.0), Align2::CENTER_CENTER, title, k::semibold(16.0), color(ui, Role::FormText));
    ui.painter().text(pos2(cx, top + 129.5), Align2::CENTER_CENTER, line, k::regular(14.0), color(ui, Role::FormTextMuted));
    let font = k::regular(k::BODY);
    let w = k::width(ui, button, font.clone()) + 30.0;
    let b = Rect::from_center_size(pos2(cx, top + 170.0), vec2(w, 32.0));
    let clicked = k::primary_font(ui, b, None, button, true, id, font).clicked();
    (clicked, rect.bottom())
}

fn links_page(p: &mut Project, ui: &mut Ui, v: &mut View, x: f32) -> bool {
    let top = ui.cursor().min.y + 22.0;
    if !enabled(p) {
        let (clicked, bottom) = empty_card(ui, x, top, UNLINK, &t!("build-setting-dynamic-links-turn-on-to-start-creating-links"), &t!("build-setting-dynamic-links-a-link-opens-a-specific-page"), &t!("build-setting-dynamic-links-go-to-setup"), "dl-links-setup");
        ui.allocate_space(vec2(1.0, bottom + 37.0 - ui.cursor().min.y));
        return clicked;
    }
    if domain(p).is_none() {
        let (clicked, bottom) = empty_card(ui, x, top, UNLINK, &t!("build-setting-dynamic-links-add-the-domain-your-links-are-on"), &t!("build-setting-dynamic-links-links-are-made-on-your-own-domain"), &t!("build-setting-dynamic-links-go-to-setup"), "dl-links-setup");
        ui.allocate_space(vec2(1.0, bottom + 37.0 - ui.cursor().min.y));
        return clicked;
    }
    let all = links(p);
    let right = ui.max_rect().right();
    let create_label = t!("build-setting-dynamic-links-create-a-link");
    let create = Rect::from_min_size(pos2(x, top), vec2(k::width(ui, &create_label, k::semibold(k::BODY)) + 42.0, 32.0));
    if k::primary(ui, create, Some(icon::PLUS), &create_label, true, "dl-create").clicked() { v.dialog = Some(Draft::default()); }
    let mut y = create.bottom() + 20.0;
    if all.is_empty() {
        k::text_at(ui, x, y + 8.0, &t!("build-setting-dynamic-links-no-links-yet"), k::regular(k::BODY), color(ui, Role::FormTextMuted));
        y += 24.0;
    } else {
        let cols = [x + 16.0, x + 236.0, x + 436.0];
        let head = Rect::from_min_max(pos2(x, y), pos2(right, y + 36.0));
        for (c, title) in cols.iter().zip([t!("build-setting-dynamic-links-name"), t!("build-setting-dynamic-links-page"), t!("build-setting-dynamic-links-link")]) { k::text_at(ui, *c, head.center().y, &title, k::semibold(12.5), color(ui, Role::FormTextMuted)); }
        y = head.bottom();
        for link in &all {
            let row = Rect::from_min_max(pos2(x, y), pos2(right, y + 44.0));
            ui.painter().hline(row.x_range(), row.top(), Stroke::new(1.0, color(ui, Role::FormRule)));
            k::text_at(ui, cols[0], row.center().y, &link.name, k::regular(k::BODY), color(ui, Role::FormText));
            k::text_at(ui, cols[1], row.center().y, &link.page, k::regular(k::BODY), color(ui, Role::FormTextMuted));
            let url = link_url(p, link).unwrap_or_else(|| t!("build-setting-dynamic-links-the-page-no-longer-exists"));
            ui.painter().with_clip_rect(Rect::from_min_max(pos2(cols[2], row.top()), pos2(right - 80.0, row.bottom()))).text(pos2(cols[2], row.center().y), Align2::LEFT_CENTER, &url, k::regular(k::BODY), color(ui, Role::FormLink));
            let copy = Rect::from_center_size(pos2(right - 52.0, row.center().y), vec2(24.0, 24.0));
            let r = ui.interact(copy, ui.id().with(("dl-copy", &link.name)), Sense::click());
            if r.hovered() { ui.painter().rect_filled(copy, 4, color(ui, Role::FormHover)); }
            k::glyph(ui, copy.center(), icon::COPY, 13.0, color(ui, Role::FormText));
            k::hover_tip(ui, &r, &t!("copy"));
            if r.clicked() { ui.ctx().copy_text(url.clone()); k::show_toast(ui.ctx(), &t!("build-setting-dynamic-links-link-copied")); }
            let del = Rect::from_center_size(pos2(right - 22.0, row.center().y), vec2(24.0, 24.0));
            let r = ui.interact(del, ui.id().with(("dl-delete", &link.name)), Sense::click());
            if r.hovered() { ui.painter().rect_filled(del, 4, color(ui, Role::FormHover)); }
            k::glyph(ui, del.center(), icon::TRASH, 13.0, color(ui, Role::FormText));
            k::hover_tip(ui, &r, &t!("delete"));
            if r.clicked() { remove_link(p, &link.name); }
            y = row.bottom();
        }
    }
    ui.allocate_space(vec2(1.0, (y + 37.0 - ui.cursor().min.y).max(0.0)));
    false
}

fn analytics_page(p: &Project, ui: &mut Ui, x: f32) -> bool {
    let top = ui.cursor().min.y + 18.0;
    let (clicked, bottom) = if !enabled(p) {
        empty_card(ui, x, top, CHART_LINE, &t!("build-setting-dynamic-links-turn-on-to-see-analytics"), &t!("build-setting-dynamic-links-clicks-show-up-here"), &t!("build-setting-dynamic-links-go-to-setup"), "dl-analytics-setup")
    } else {
        empty_card(ui, x, top, CHART_LINE, &t!("build-setting-dynamic-links-clicks-are-counted-by-the-server"), &t!("build-setting-dynamic-links-fullapp-does-not-host-your-links"), &t!("build-setting-dynamic-links-go-to-setup"), "dl-analytics-setup")
    };
    ui.allocate_space(vec2(1.0, bottom + 37.0 - ui.cursor().min.y));
    clicked
}

fn dialog(p: &mut Project, ctx: &egui::Context, v: &mut View) {
    let Some(mut d) = v.dialog.take() else { return };
    let pages: Vec<String> = p.pages.iter().map(|pg| pg.name.clone()).collect();
    if pages.is_empty() { return; }
    d.page = d.page.min(pages.len() - 1);
    let params: Vec<String> = p.pages[d.page].params.iter().map(|v| v.name.clone()).collect();
    d.params.resize(params.len(), String::new());
    let screen = ctx.content_rect();
    let h = 252.0 + params.len() as f32 * 66.0;
    let rect = Rect::from_center_size(screen.center(), vec2(440.0, h));
    let mut close = ctx.input(|i| i.key_pressed(egui::Key::Escape)) && !d.list;
    let name_error = d.tried && d.name.trim().is_empty();
    let taken = links(p).iter().any(|l| l.name.trim().eq_ignore_ascii_case(d.name.trim()));
    k::dim_alpha(ctx, "dl-dialog-shade", 110);
    let mut create = false;
    egui::Area::new(Id::new("dl-dialog")).order(egui::Order::Foreground).fixed_pos(rect.min).show(ctx, |ui| {
        ui.painter().rect(rect, 10, color(ui, Role::FormSurface), Stroke::new(1.0, color(ui, Role::FormSwitchOff)), StrokeKind::Inside);
        ui.allocate_rect(rect, Sense::click());
        let x = rect.left() + 24.0;
        k::text_at(ui, x, rect.top() + 30.0, &t!("build-setting-dynamic-links-create-a-link"), k::semibold(16.0), color(ui, Role::FormText));
        k::text_at(ui, x, rect.top() + 66.0, &t!("build-setting-dynamic-links-name"), k::regular(k::BODY), color(ui, Role::FormTextMuted));
        let f = Rect::from_min_size(pos2(x, rect.top() + 80.0), vec2(rect.width() - 48.0, 32.0));
        let id = Id::new("dl-dialog-name");
        k::field_frame(ui, f, ui.memory(|m| m.has_focus(id)), name_error || taken);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(f).layout(egui::Layout::left_to_right(egui::Align::Center)));
        child.add_sized(f.size(), egui::TextEdit::singleline(&mut d.name).id(id).frame(false).margin(egui::Margin { left: 8, right: 8, top: 0, bottom: 0 }).vertical_align(egui::Align::Center).font(k::regular(k::BODY)).text_color(color(ui, Role::FormText)));
        if name_error { k::text_at(ui, x + 2.0, f.bottom() + 11.0, &t!("build-setting-dynamic-links-name-cannot-be-empty"), k::regular(12.0), color(ui, Role::ErrorText)); }
        else if taken { k::text_at(ui, x + 2.0, f.bottom() + 11.0, &t!("build-setting-dynamic-links-a-link-has-this-name-already"), k::regular(12.0), color(ui, Role::ErrorText)); }
        k::text_at(ui, x, rect.top() + 140.0, &t!("build-setting-dynamic-links-page"), k::regular(k::BODY), color(ui, Role::FormTextMuted));
        let s = Rect::from_min_size(pos2(x, rect.top() + 154.0), vec2(rect.width() - 48.0, 32.0));
        if k::select_box(ui, s, "dl-dialog-page", &pages[d.page]).clicked() { d.list = !d.list; }
        let mut y = s.bottom() + 26.0;
        for (i, name) in params.iter().enumerate() {
            k::text_at(ui, x, y, name, k::regular(k::BODY), color(ui, Role::FormTextMuted));
            let f = Rect::from_min_size(pos2(x, y + 14.0), vec2(rect.width() - 48.0, 32.0));
            let id = Id::new(("dl-dialog-param", i));
            k::field_frame(ui, f, ui.memory(|m| m.has_focus(id)), false);
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(f).layout(egui::Layout::left_to_right(egui::Align::Center)));
            child.add_sized(f.size(), egui::TextEdit::singleline(&mut d.params[i]).id(id).frame(false).margin(egui::Margin { left: 8, right: 8, top: 0, bottom: 0 }).vertical_align(egui::Align::Center).font(k::regular(k::BODY)).text_color(color(ui, Role::FormText)));
            y += 66.0;
        }
        let cancel = Rect::from_min_size(pos2(rect.right() - 24.0 - 80.0 - 8.0 - 76.0, rect.bottom() - 56.0), vec2(76.0, 32.0));
        if k::secondary(ui, cancel, &t!("cancel"), "dl-dialog-cancel").clicked() { close = true; }
        let ok = Rect::from_min_size(pos2(rect.right() - 24.0 - 80.0, rect.bottom() - 56.0), vec2(80.0, 32.0));
        if k::primary(ui, ok, None, &t!("build-setting-dynamic-links-create"), true, "dl-dialog-create").clicked() { create = true; }
        if d.list {
            match k::list_popup_plain(ctx, Id::new("dl-dialog-pages"), s, &pages, Some(d.page), &t!("build-setting-dynamic-links-no-pages")) {
                k::ListResult::Picked(i) => { d.page = i; d.list = false; d.params.clear(); }
                k::ListResult::Closed => d.list = false,
                k::ListResult::Open => {}
            }
        }
    });
    if create {
        d.tried = true;
        if !d.name.trim().is_empty() && !taken {
            let link = Link { name: d.name.trim().to_string(), page: pages[d.page].clone(), params: params.iter().cloned().zip(d.params.iter().map(|v| v.trim().to_string())).filter(|(_, v)| !v.is_empty()).collect() };
            add_link(p, &link);
            close = true;
        }
    }
    if !close { v.dialog = Some(d); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gate::audit::ui_test::{click, frame};

    fn project(settings: &[(&Key, &str)]) -> Project {
        let mut p = crate::gate::settings_parity::start_project("mytesta");
        for (k, v) in settings { k.set(&mut p, *v); }
        p
    }

    #[test]
    fn the_switch_works_and_go_to_setup_opens_setup() {
        let ctx = egui::Context::default();
        let mut a = crate::studio::FlowApp::for_test(&ctx, project(&[]));
        a.view = crate::studio::View::Editor;
        a.left = crate::studio::LeftTab::Settings;
        a.schema.settings_sel = crate::gate::settings_parity::section_index("DYNAMIC LINKS > Links").unwrap();
        click(&ctx, &mut a, [1600.0, 1000.0], "Go to Setup");
        frame(&ctx, &mut a, [1600.0, 1000.0], vec![]);
        assert_eq!(crate::setting::SECTIONS[a.schema.settings_sel].name, "Setup");
        click(&ctx, &mut a, [1600.0, 1000.0], "Enable FullApp Dynamic Links");
        assert!(enabled(&a.project));
        click(&ctx, &mut a, [1600.0, 1000.0], "Enable FullApp Dynamic Links");
        assert!(!enabled(&a.project));
    }

    #[test]
    fn links_and_their_export() {
        let mut p = project(&[(&dl::ENABLED, "true"), (&dl::DOMAIN, "https://Links.Example.com/"), (&dl::TEAM_ID, "ABCDE12345"), (&dl::ANDROID_SHA256, &vec!["ab"; 32].join(":"))]);
        assert_eq!(domain(&p).as_deref(), Some("links.example.com"));
        let page = p.pages[0].name.clone();
        p.pages[0].params.push(crate::core::model::Variable::new("code", crate::core::model::VarType::String, ""));
        p.pages[0].params.push(crate::core::model::Variable::new("count", crate::core::model::VarType::Integer, "0"));
        add_link(&mut p, &Link { name: "Promo".into(), page: page.clone(), params: vec![("code".into(), "a b&c".into()), ("count".into(), "3".into()), ("gone".into(), "x".into())] });
        let saved = links(&p);
        assert_eq!(saved.len(), 1);
        assert_eq!(saved[0].params.len(), 3);
        assert_eq!(link_url(&p, &saved[0]).unwrap(), "https://links.example.com/HomePage?code=a%20b%26c&count=3");
        assert!(android_intent(&p).contains("android:host=\"links.example.com\""));
        assert!(ios_entitlements(&p).contains("applinks:links.example.com"));
        let written = files(&p);
        assert!(written[0].text.contains("\"com.mycompany.mytesta\"") && written[0].text.contains(&vec!["AB"; 32].join(":")));
        assert!(written[1].text.contains("ABCDE12345.com.mycompany.mytesta"));
        assert!(issues(&p).is_empty());
        let pbx = xcode_entitlements(&p, "\t\t\t\tPRODUCT_BUNDLE_IDENTIFIER = com.mycompany.mytesta;\n\t\t\t\tPRODUCT_BUNDLE_IDENTIFIER = com.mycompany.mytesta.RunnerTests;\n");
        assert_eq!(pbx.matches("CODE_SIGN_ENTITLEMENTS").count(), 1);
        remove_link(&mut p, "Promo");
        assert!(links(&p).is_empty());
        dl::ENABLED.set(&mut p, false);
        assert!(android_intent(&p).is_empty() && files(&p).is_empty());
        assert_eq!(dl::TEAM_ID.or(&p, ""), "ABCDE12345");
        let p = project(&[(&dl::ENABLED, "true")]);
        assert_eq!(issues(&p), ["Dynamic Links needs the domain that hosts the links."]);
    }

    #[test]
    fn shown_in_routes_dynamic_links_subpages() {
        for name in [
            "Setup",
            "Links",
            "Analytics",
            "DYNAMIC LINKS > Setup",
            "DYNAMIC LINKS > Links",
            "DYNAMIC LINKS > Analytics",
            " dynamic links > links ",
        ] {
            assert_eq!(shown_in(name), UNIFIED_NAME, "{name}");
        }
        for other in ["Dynamic Links", "Google Analytics", "Backend", "Integrations"] {
            assert_eq!(shown_in(other), other, "{other}");
        }
    }

    #[test]
    fn unified_page_switches_tabs_and_go_to_setup_stays_on_unified_page() {
        let ctx = egui::Context::default();
        let mut a = crate::studio::FlowApp::for_test(&ctx, project(&[]));
        a.view = crate::studio::View::Editor;
        a.left = crate::studio::LeftTab::Settings;
        a.schema.settings_sel = crate::setting::index_of(UNIFIED_NAME).unwrap();

        click(&ctx, &mut a, [1600.0, 1000.0], "Links");
        let output = frame(&ctx, &mut a, [1600.0, 1000.0], vec![]);
        let texts = crate::gate::settings_parity::texts(&output.shapes);
        assert!(texts.iter().any(|(_, t)| t == "Go to Setup"), "{texts:?}");

        click(&ctx, &mut a, [1600.0, 1000.0], "Analytics");
        let output = frame(&ctx, &mut a, [1600.0, 1000.0], vec![]);
        let texts = crate::gate::settings_parity::texts(&output.shapes);
        assert!(texts.iter().any(|(_, t)| t == "Go to Setup"), "{texts:?}");

        click(&ctx, &mut a, [1600.0, 1000.0], "Go to Setup");
        for _ in 0..2 { frame(&ctx, &mut a, [1600.0, 1000.0], vec![]); }
        let output = frame(&ctx, &mut a, [1600.0, 1000.0], vec![]);
        let texts = crate::gate::settings_parity::texts(&output.shapes);
        assert_eq!(crate::setting::SECTIONS[a.schema.settings_sel].name, UNIFIED_NAME);
        assert!(texts.iter().any(|(_, t)| t == "Enable FullApp Dynamic Links"), "{texts:?}");
    }
}
