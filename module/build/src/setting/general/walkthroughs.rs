pub use fullapp_build_core::setting::general::walkthroughs::*;
use crate::studio::{FlowApp, LeftTab};
use fullapp_ui::control::*;
use crate::setting::control::{color_field_at, color_of};
use crate::core::project_setting as setting;
use crate::setting::visual::{tours, Tour, TourStep};
use egui::{pos2, vec2, Align2, Color32, Id, Rect, Sense, Stroke, StrokeKind, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use std::collections::BTreeSet;

fn toast(ui: &Ui, msg: &str) { let t = ui.input(|i| i.time); ui.data_mut(|d| d.insert_temp(Id::new("walk-toast"), (msg.to_string(), t + 3.0))); }

fn draw_toast(ui: &Ui, inner: Rect) {
    let Some((msg, until)) = ui.data(|d| d.get_temp::<(String, f64)>(Id::new("walk-toast"))) else { return };
    if ui.input(|i| i.time) > until { ui.data_mut(|d| d.remove::<(String, f64)>(Id::new("walk-toast"))); return; }
    ui.ctx().request_repaint();
    let g = ui.fonts_mut(|f| f.layout_no_wrap(msg.clone(), regular(BODY), color(ui, Role::FormText)));
    let r = Rect::from_min_max(pos2(inner.right() + 8.0 - g.size().x - 58.0, inner.bottom() - 54.0), pos2(inner.right() + 8.0, inner.bottom() - 16.0));
    let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Foreground, Id::new("walk-toast-layer")));
    painter.add(egui::epaint::Shadow { offset: [0, 4], blur: 12, spread: 0, color: color(ui, Role::BuildSettingGeneralToastShadow) }.as_shape(r, 8));
    painter.rect(r, 8.0, color(ui, Role::FormSurface), Stroke::new(1.0, color(ui, Role::FormPopupEdge)), StrokeKind::Inside);
    painter.text(pos2(r.left() + 18.0, r.center().y), Align2::CENTER_CENTER, ALERT.to_string(), lucide(13.0), color(ui, Role::BuildSettingGeneralIssue));
    painter.galley(pos2(r.left() + 36.0, r.center().y - g.size().y / 2.0), g, color(ui, Role::FormText));
}

fn draft_id() -> Id { Id::new("walkthrough-editor") }

pub fn editing(ctx: &egui::Context) -> bool { ctx.data(|d| d.get_temp::<Draft>(draft_id()).is_some()) }

pub fn open(ctx: &egui::Context, tour: Tour, existing: bool) {
    ctx.data_mut(|d| d.insert_temp(draft_id(), Draft { tour, existing, picking: None, collapsed: BTreeSet::new(), checked: false, playing: None, landscape: false, dark: false, zoom: None, device: crate::editor::canvas::screen::DEVICES.iter().position(|d| d.name == "iPhone 17e").unwrap_or(0), custom: None }));
}

fn close(ctx: &egui::Context) { ctx.data_mut(|d| d.remove::<Draft>(draft_id())); }

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    let card = ui.ctx().data(|d| d.get_temp::<Rect>(Id::new("settings_card_rect"))).unwrap_or_else(|| ui.max_rect());
    let inner = card.shrink(1.0);
    ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
        ui.set_clip_rect(inner);
        if editing(ui.ctx()) { editor(app, ui, inner); } else { list(app, ui, inner); }
    });
}

#[allow(clippy::too_many_arguments)]
fn button(ui: &mut Ui, r: Rect, id: Id, glyph_char: Option<char>, label: &str, primary: bool, enabled: bool) -> bool {
    let look = if primary { ButtonLook::walkthroughs_filled() } else { ButtonLook::walkthroughs_outlined() };
    let resp = button_look(ui, r, glyph_char.unwrap_or('\0'), label, id, enabled, regular(BODY), look);
    enabled && resp.clicked()
}

fn new_tour(app: &FlowApp) -> Tour {
    Tour { name: String::new(), page: app.project.initial_page, ..Default::default() }
}

fn list(app: &mut FlowApp, ui: &mut Ui, inner: Rect) {
    let x = inner.left() + fullapp_ui::control::INSET;
    let right = inner.right() - 10.0;
    text(ui, pos2(x - 3.0, inner.top() + 42.0), Align2::LEFT_CENTER, &t!("build-setting-page-walkthroughs"), bold(TITLE), color(ui, Role::FormText));
    text(ui, pos2(x, inner.top() + 66.0), Align2::LEFT_CENTER, &t!("build-setting-walkthroughs-subtitle"), regular(SUBTITLE), color(ui, Role::FormTextMuted));
    let search = Rect::from_min_max(pos2(x, inner.top() + 92.0), pos2(right - 138.0, inner.top() + 124.0));
    let qid = Id::new("walkthrough-search");
    let mut query = ui.data(|d| d.get_temp::<String>(qid).unwrap_or_default());
    let focused = ui.memory(|m| m.has_focus(qid.with("edit")));
    frame(ui, search, focused, false);
    glyph(ui, pos2(search.left() + 16.0, search.center().y), icon::SEARCH, 13.0, color(ui, Role::FormTextMuted));
    let field = Rect::from_min_max(search.min + vec2(30.0, 1.0), search.max - vec2(8.0, 1.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(field).layout(egui::Layout::left_to_right(egui::Align::Center)));
    child.add_sized(field.size(), egui::TextEdit::singleline(&mut query).id(qid.with("edit")).frame(false).font(regular(BODY)).text_color(color(ui, Role::FormText))
        .hint_text(egui::RichText::new(t!("build-setting-search-walkthroughs")).font(regular(BODY)).color(color(ui, Role::FormTextMuted))).margin(egui::Margin::ZERO).vertical_align(egui::Align::Center));
    ui.data_mut(|d| d.insert_temp(qid, query.clone()));
    if button(ui, Rect::from_min_max(pos2(right - 126.0, search.top()), pos2(right, search.bottom())), Id::new("walk-create"), Some(icon::PLUS), &t!("build-setting-create-new"), true, true) {
        let t = new_tour(app);
        open(ui.ctx(), t, false);
    }
    let mut all = tours(&app.project);
    if all.is_empty() {
        let cx = (x + right) / 2.0;
        let pic = Rect::from_center_size(pos2(cx, inner.top() + 351.0), vec2(240.0, 158.0));
        ui.painter().rect_filled(pic, 8.0, color(ui, Role::FormSegmentEdge));
        ui.painter().rect_filled(Rect::from_min_size(pic.min + vec2(8.0, 8.0), vec2(22.0, 6.0)), 2.0, color(ui, Role::BuildSettingGeneralPreviewEdge));
        ui.painter().rect_filled(Rect::from_min_size(pos2(pic.right() - 38.0, pic.top() + 8.0), vec2(28.0, 6.0)), 2.0, color(ui, Role::Accent));
        for i in 0..14 { for c in 0..4 {
            let w = [42.0, 30.0, 30.0, 18.0][c];
            let r = Rect::from_min_size(pos2(pic.left() + 26.0 + [0.0, 64.0, 128.0, 190.0][c], pic.top() + 34.0 + 8.0 * i as f32), vec2(w, 3.0));
            ui.painter().rect_filled(r, 1.0, color(ui, Role::BuildSettingGeneralSketchLine));
        }}
        ui.painter().rect_filled(Rect::from_min_size(pic.min + vec2(30.0, 18.0), vec2(40.0, 14.0)), 2.0, color(ui, Role::BuildSettingGeneralSketchBlock));
        text(ui, pos2(cx, inner.top() + 455.0), Align2::CENTER_CENTER, &t!("build-setting-no-walkthroughs"), semibold(14.0), color(ui, Role::FormText));
        let mut job = egui::text::LayoutJob::simple(t!("build-setting-no-walkthroughs-yet"), regular(BODY), color(ui, Role::FormTextMuted), 240.0);
        job.halign = egui::Align::Center;
        let g = ui.fonts_mut(|f| f.layout_job(job));
        ui.painter().galley(pos2(cx, inner.top() + 470.0), g, color(ui, Role::FormTextMuted));
        if button(ui, Rect::from_center_size(pos2(cx, inner.top() + 500.0 + 30.0), vec2(126.0, 32.0)), Id::new("walk-create-empty"), Some(icon::PLUS), &t!("build-setting-create-new"), true, true) {
            let t = new_tour(app);
            open(ui.ctx(), t, false);
        }
        return;
    }
    let mut remove = None;
    let mut y = search.bottom() + 16.0;
    for (index, tour) in all.iter().enumerate().filter(|(_, t)| t.name.to_lowercase().contains(&query.to_lowercase())) {
        let r = Rect::from_min_max(pos2(x, y), pos2(right, y + 56.0));
        let resp = ui.interact(r, Id::new(("walk-row", tour.id)), Sense::click());
        ui.painter().rect(r, 8.0, if resp.hovered() { color(ui, Role::FormHover) } else { color(ui, Role::FormSurface) }, Stroke::new(1.0, color(ui, Role::FormCardEdge)), StrokeKind::Inside);
        glyph(ui, pos2(r.left() + 22.0, r.center().y), FOOTPRINTS, 14.0, color(ui, Role::FormTextMuted));
        text(ui, pos2(r.left() + 42.0, r.top() + 19.0), Align2::LEFT_CENTER, &tour.name, semibold(BODY), color(ui, Role::FormText));
        let page_name = app.project.page(tour.page).map(|p| p.name.clone()).unwrap_or_default();
        let detail = t!("build-setting-walkthrough-detail", page = page_name, count = tour.steps.len());
        text(ui, pos2(r.left() + 42.0, r.top() + 38.0), Align2::LEFT_CENTER, &if tour.description.is_empty() { detail } else { format!("{detail} · {}", tour.description) }, regular(12.0), color(ui, Role::FormTextMuted));
        let bin = tool_button(ui, pos2(r.right() - 24.0, r.center().y), icon::BIN, Id::new("walk-delete").with(tour.id), &t!("build-setting-delete-walkthrough"));
        if bin.clicked() { remove = Some(index); } else if resp.clicked() { open(ui.ctx(), tour.clone(), true); }
        y = r.bottom() + 8.0;
    }
    if let Some(index) = remove {
        all.remove(index);
        setting::walk::TOURS.store(app.project.scope(), &all);
    }
}

fn editor(app: &mut FlowApp, ui: &mut Ui, inner: Rect) {
    let Some(mut d) = ui.ctx().data(|data| data.get_temp::<Draft>(draft_id())) else { return };
    let x = inner.left() + fullapp_ui::control::INSET;
    let lx_end = inner.left() + 716.0;
    let px = inner.left() + 740.0;
    let issues = issues(&app.project, &d.tour);
    let top = inner.top();
    let crumb = Rect::from_min_size(pos2(x, top + 30.0), vec2(139.0, 30.0));
    let cr = ui.interact(crumb, Id::new("walk-crumb"), Sense::click());
    ui.painter().rect(crumb, 6.0, if cr.hovered() { color(ui, Role::FormHover) } else { color(ui, Role::FormSurface) }, Stroke::new(1.0, color(ui, Role::FormFieldEdge)), StrokeKind::Inside);
    glyph(ui, pos2(crumb.left() + 23.0, crumb.center().y), SWAP, 13.0, color(ui, Role::FormText));
    text(ui, pos2(crumb.left() + 38.0, crumb.center().y), Align2::LEFT_CENTER, &t!("build-setting-page-walkthroughs"), semibold(BODY), color(ui, Role::FormText));
    glyph(ui, pos2(crumb.right() + 15.0, crumb.center().y), icon::CHEVRON_RIGHT, 13.0, color(ui, Role::FormTextMuted));
    let name = if d.tour.name.is_empty() { t!("build-setting-walkthrough") } else { d.tour.name.clone() };
    let crumb_name = Rect::from_min_max(pos2(crumb.right() + 26.0, crumb.top()), pos2(inner.right() - 160.0, crumb.bottom()));
    let g = ui.fonts_mut(|f| f.layout_no_wrap(name.clone(), semibold(BODY), color(ui, Role::FormText)));
    let shown = if g.size().x > crumb_name.width() {
        let mut s = name.clone();
        while !s.is_empty() && ui.fonts_mut(|f| f.layout_no_wrap(format!("{s}..."), semibold(BODY), color(ui, Role::FormText))).size().x > crumb_name.width() { s.pop(); }
        format!("{s}...")
    } else { name.clone() };
    text(ui, pos2(crumb_name.left(), crumb.center().y), Align2::LEFT_CENTER, &shown, semibold(BODY), color(ui, Role::FormText));
    let ok = issues.is_empty() && !d.tour.steps.is_empty();
    let add_label = if d.existing { t!("build-setting-save-walkthrough") } else { t!("build-setting-add-walkthrough") };
    let add_r = Rect::from_min_max(pos2(inner.right() - 167.0, crumb.top()), pos2(inner.right() - 30.0, crumb.bottom()));
    let mut save = false;
    if button(ui, add_r, Id::new("walk-add"), None, &add_label, true, !d.tour.steps.is_empty()) {
        if ok { save = true; } else { d.checked = true; toast(ui, &t!("build-setting-walkthrough-has-errors")); }
    }
    if cr.clicked() { ui.data_mut(|data| data.insert_temp(Id::new("walk-leave"), true)); }
    text(ui, pos2(x, top + 89.0), Align2::LEFT_CENTER, &if d.existing { t!("build-setting-edit-walkthrough") } else { t!("build-setting-create-walkthrough") }, semibold(14.5), color(ui, Role::FormText));
    text(ui, pos2(x, top + 115.0), Align2::LEFT_CENTER, &t!("build-setting-add-the-walkthrough-name"), regular(BODY), color(ui, Role::FormTextMuted));
    let sp = Rect::from_min_max(pos2(lx_end - 137.0, top + 75.0), pos2(lx_end, top + 104.0));
    if button(ui, sp, Id::new("walk-start"), Some(PLAY), &t!("build-setting-start-preview"), false, true) {
        if ok { d.playing = Some(0); d.picking = None; } else { d.checked = true; toast(ui, &t!("build-setting-walkthrough-has-errors")); }
    }
    if !issues.is_empty() {
        let label = t!("build-setting-issue-count", count = issues.len());
        let w = ui.fonts_mut(|f| f.layout_no_wrap(label.clone(), regular(BODY), color(ui, Role::BuildSettingGeneralRed))).size().x + 42.0;
        let badge = Rect::from_min_max(pos2(sp.left() - 8.0 - w, sp.top()), pos2(sp.left() - 8.0, sp.bottom()));
        let br = ui.interact(badge, Id::new("walk-issues"), Sense::click());
        ui.painter().rect_filled(badge, 6.0, color(ui, Role::BuildSettingGeneralIssueFill));
        glyph(ui, pos2(badge.left() + 17.0, badge.center().y), ALERT, 13.0, color(ui, Role::BuildSettingGeneralIssue));
        text(ui, pos2(badge.left() + 31.0, badge.center().y), Align2::LEFT_CENTER, &label, regular(BODY), color(ui, Role::BuildSettingGeneralIssue));
        let pid = Id::new("walk-issues-open");
        if br.clicked() { ui.data_mut(|data| { let o = data.get_temp::<bool>(pid).unwrap_or(false); data.insert_temp(pid, !o); }); }
        if !ui.data(|data| data.get_temp::<bool>(pid).unwrap_or(false)) { pointer_tip(ui, &br, &issues[0]); }
        if ui.data(|data| data.get_temp::<bool>(pid).unwrap_or(false)) && !issues_popup(ui, badge, &issues) { ui.data_mut(|data| data.remove::<bool>(pid)); }
    }
    text(ui, pos2(x, top + 150.0), Align2::LEFT_CENTER, &t!("build-setting-name"), regular(BODY), color(ui, Role::FormTextMuted));
    let name_g = wrapped(ui, if d.tour.name.is_empty() { " " } else { &d.tour.name }, regular(BODY), color(ui, Role::FormText), 316.0);
    let name_h = (name_g.size().y + 14.0).max(30.0);
    let name_r = Rect::from_min_size(pos2(x, top + 164.0), vec2(336.0, name_h));
    multiline(ui, Id::new("walk-name"), name_r, &mut d.tour.name, &t!("build-setting-add-walkthrough-name"), false);
    let dx = x + 352.0;
    text(ui, pos2(dx, top + 150.0), Align2::LEFT_CENTER, &t!("build-setting-description"), regular(BODY), color(ui, Role::FormTextMuted));
    multiline(ui, Id::new("walk-description"), Rect::from_min_size(pos2(dx, top + 164.0), vec2(lx_end - dx, 91.0)), &mut d.tour.description, &t!("build-setting-add-walkthrough-description"), true);
    let py = name_r.bottom() + 16.0;
    text(ui, pos2(x, py), Align2::LEFT_CENTER, &t!("build-setting-page"), regular(BODY), color(ui, Role::FormTextMuted));
    let pages: Vec<String> = app.project.pages.iter().map(|p| p.name.clone()).collect();
    let page_name = app.project.page(d.tour.page).map(|p| p.name.clone()).unwrap_or_default();
    let pr = Rect::from_min_size(pos2(x, py + 14.0), vec2(336.0, 30.0));
    if let Some(chosen) = page_dropdown(ui, Id::new("walk-page"), pr, &page_name, &pages) {
        if let Some(p) = app.project.pages.iter().find(|p| p.name == chosen) {
            if p.id != d.tour.page { d.tour.page = p.id; for s in &mut d.tour.steps { s.target = 0; } d.picking = None; }
        }
    }
    let rule_y = (pr.bottom().max(top + 255.0)) + 14.0;
    ui.painter().hline(inner.left()..=lx_end + 12.0, rule_y, Stroke::new(1.0, color(ui, Role::BuildSettingGeneralRule)));
    let sy = rule_y + 28.0;
    text(ui, pos2(x, sy), Align2::LEFT_CENTER, &t!("build-setting-walkthrough-steps"), semibold(14.5), color(ui, Role::FormText));
    text(ui, pos2(x, sy + 26.0), Align2::LEFT_CENTER, &t!("build-setting-define-the-walkthrough-steps"), regular(BODY), color(ui, Role::FormTextMuted));
    if !d.tour.steps.is_empty() {
        let all_collapsed = d.tour.steps.iter().all(|s| d.collapsed.contains(&s.id));
        let label = if all_collapsed { t!("build-setting-expand-all") } else { t!("build-setting-collapse-all") };
        let tw = ui.fonts_mut(|f| f.layout_no_wrap(label.clone(), regular(BODY), color(ui, Role::FormText))).size().x;
        let r = Rect::from_min_max(pos2(lx_end - 30.0 - tw - 22.0, sy - 14.0), pos2(lx_end - 14.0, sy + 14.0));
        let resp = ui.interact(r, Id::new("walk-collapse"), Sense::click());
        if resp.hovered() { ui.painter().rect_filled(r, 6.0, color(ui, Role::FormHover)); }
        glyph(ui, pos2(r.left() + 12.0, sy), COLLAPSE, 13.0, color(ui, Role::FormText));
        text(ui, pos2(r.left() + 25.0, sy), Align2::LEFT_CENTER, &label, regular(BODY), color(ui, Role::FormText));
        if resp.clicked() {
            if all_collapsed { d.collapsed.clear(); } else { d.collapsed = d.tour.steps.iter().map(|s| s.id).collect(); }
        }
    }
    let list_top = sy + 53.0;
    let list_rect = Rect::from_min_max(pos2(inner.left(), list_top), pos2(lx_end + 12.0, inner.bottom()));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(list_rect).layout(egui::Layout::top_down(egui::Align::Min)));
    child.set_clip_rect(list_rect.intersect(inner));
    egui::ScrollArea::vertical().id_salt("walk-steps").auto_shrink([false, false]).show(&mut child, |ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        steps(app, ui, &mut d, x, lx_end);
    });
    preview(app, ui, &mut d, Rect::from_min_max(pos2(px, top), pos2(inner.right() - 29.0, inner.bottom())));
    draw_toast(ui, inner);
    if ui.data(|data| data.get_temp::<bool>(Id::new("walk-leave")).unwrap_or(false)) {
        match confirm(ui, Id::new("walk-leave-dialog"), &t!("build-setting-walkthrough-leave"), None) {
            Some(true) => { ui.data_mut(|data| data.remove::<bool>(Id::new("walk-leave"))); close(ui.ctx()); return; }
            Some(false) => ui.data_mut(|data| data.remove::<bool>(Id::new("walk-leave"))),
            None => {}
        }
    }
    if save {
        let mut all = tours(&app.project);
        match all.iter_mut().find(|t| t.id == d.tour.id) { Some(t) => *t = d.tour.clone(), None => all.push(d.tour.clone()) }
        setting::walk::TOURS.store(app.project.scope(), &all);
        close(ui.ctx());
        return;
    }
    ui.ctx().data_mut(|data| data.insert_temp(draft_id(), d));
}

fn multiline(ui: &mut Ui, id: Id, r: Rect, value: &mut String, hint: &str, area: bool) {
    let focused = ui.memory(|m| m.has_focus(id));
    frame(ui, r, focused, false);
    if focused { ui.painter().rect_stroke(r.shrink(1.0), 5.0, Stroke::new(1.0, color(ui, Role::FormAccent).gamma_multiply(0.45)), StrokeKind::Inside); }
    let inner = Rect::from_min_max(r.min + vec2(10.0, if area { 8.0 } else { 7.0 }), r.max - vec2(10.0, 6.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::top_down(egui::Align::Min)));
    child.add_sized(inner.size(), egui::TextEdit::multiline(value).id(id).frame(false).font(regular(BODY)).text_color(color(ui, Role::FormText))
        .hint_text(egui::RichText::new(hint).font(regular(BODY)).color(color(ui, Role::FormTextMuted))).margin(egui::Margin::ZERO).desired_rows(1));
    if !area { value.retain(|c| c != '\n'); }
}

fn page_dropdown(ui: &mut Ui, id: Id, r: Rect, value: &str, pages: &[String]) -> Option<String> {
    let picked = dropdown(ui, id, r, value, "", pages, Some((' ', color(ui, Role::FormTextMuted))));
    let cover = Rect::from_min_size(r.min + vec2(1.0, 1.0), vec2(30.0, r.height() - 2.0));
    let _ = cover;
    crate::setting::general::nav_bar_settings::page_glyph(ui, pos2(r.left() + 17.0, r.center().y), color(ui, Role::FormTextMuted));
    picked
}

fn issues_popup(ui: &mut Ui, badge: Rect, issues: &[String]) -> bool {
    let mut keep = true;
    let h = 116.0 + 52.0 * issues.len().saturating_sub(1) as f32 + 4.0;
    let pos = pos2(badge.left() - 314.0, badge.top() + 48.0);
    let area = egui::Area::new(Id::new("walk-issues-pop")).order(egui::Order::Foreground).fixed_pos(pos).show(ui.ctx(), |ui| {
        let (r, _) = ui.allocate_exact_size(vec2(398.0, h + 20.0), Sense::hover());
        ui.painter().rect(r, 8.0, color(ui, Role::FormSurface), Stroke::new(1.0, color(ui, Role::FormPopupEdge)), StrokeKind::Inside);
        let t = text(ui, pos2(r.left() + 16.0, r.top() + 23.0), Align2::LEFT_CENTER, &t!("build-setting-issues"), semibold(BODY), color(ui, Role::FormText));
        text(ui, pos2(t.right() + 8.0, r.top() + 23.0), Align2::LEFT_CENTER, &issues.len().to_string(), regular(12.0), color(ui, Role::FormTextMuted));
        if tool_button(ui, pos2(r.right() - 24.0, r.top() + 23.0), icon::X, Id::new("walk-issues-x"), "").clicked() { keep = false; }
        let tabs = Rect::from_min_size(r.min + vec2(16.0, 48.0), vec2(374.0, 32.0));
        ui.painter().rect_filled(tabs, 6.0, color(ui, Role::FormTrack));
        let half = Rect::from_min_size(pos2(tabs.center().x, tabs.top() + 2.0), vec2(tabs.width() / 2.0 - 2.0, 28.0));
        ui.painter().rect_filled(half, 5.0, color(ui, Role::FormSurface));
        text(ui, pos2(tabs.left() + tabs.width() / 4.0, tabs.center().y), Align2::CENTER_CENTER, &t!("build-setting-warnings-zero"), regular(BODY), color(ui, Role::FormTextMuted));
        text(ui, pos2(tabs.left() + tabs.width() * 0.75, tabs.center().y), Align2::CENTER_CENTER, &t!("build-setting-errors-count", count = issues.len()), regular(BODY), color(ui, Role::FormText));
        ui.painter().hline(r.x_range(), r.top() + 96.0, Stroke::new(1.0, color(ui, Role::FormPopupEdge)));
        for (i, e) in issues.iter().enumerate() {
            let y = r.top() + 115.0 + 52.0 * i as f32;
            glyph(ui, pos2(r.left() + 24.0, y), ALERT, 12.0, color(ui, Role::BuildSettingGeneralIssue));
            text(ui, pos2(r.left() + 38.0, y), Align2::LEFT_CENTER, &t!("build-setting-project-walkthroughs"), regular(BODY), color(ui, Role::FormText));
            text(ui, pos2(r.left() + 38.0, y + 20.0), Align2::LEFT_CENTER, e, regular(12.0), color(ui, Role::FormTextMuted));
        }
    });
    let pointer = ui.input(|i| i.pointer.interact_pos());
    if ui.input(|i| i.key_pressed(egui::Key::Escape)) || (ui.input(|i| i.pointer.any_pressed()) && pointer.is_some_and(|p| !area.response.rect.contains(p) && !badge.contains(p))) { keep = false; }
    keep
}

fn confirm(ui: &mut Ui, id: Id, message: &str, cancel: Option<&str>) -> Option<bool> {
    let screen = ui.ctx().content_rect();
    let mut answer = None;
    egui::Area::new(id.with("dim")).order(egui::Order::Tooltip).fixed_pos(screen.min).show(ui.ctx(), |ui| {
        let (r, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
        ui.painter().rect_filled(r, 0.0, color(ui, Role::BuildSettingGeneralDim));
        if resp.clicked() { answer = Some(false); }
    });
    egui::Area::new(id.with("box")).order(egui::Order::Debug).fixed_pos(pos2(screen.center().x - 200.0, screen.center().y - 73.0)).show(ui.ctx(), |ui| {
        let (r, _) = ui.allocate_exact_size(vec2(400.0, 144.0), Sense::click());
        ui.painter().rect(r, 10.0, color(ui, Role::FormSurface), Stroke::new(1.0, color(ui, Role::FormPopupEdge)), StrokeKind::Inside);
        let g = wrapped(ui, message, semibold(BODY), color(ui, Role::FormText), 345.0);
        ui.painter().galley(r.min + vec2(24.0, 22.0), g, color(ui, Role::FormText));
        let yes = Rect::from_min_size(pos2(r.right() - 64.0, r.bottom() - 48.0), vec2(52.0, 30.0));
        let no_w = if cancel.is_some() { 70.0 } else { 40.0 };
        let no = Rect::from_min_size(pos2(yes.left() - 8.0 - no_w, yes.top()), vec2(no_w, 30.0));
        let nr = ui.interact(no, id.with("no"), Sense::click());
        ui.painter().rect(no, 6.0, if nr.hovered() { color(ui, Role::FormHover) } else { color(ui, Role::FormSurface) }, Stroke::new(1.0, color(ui, Role::FormFieldEdge)), StrokeKind::Inside);
        text(ui, no.center(), Align2::CENTER_CENTER, &cancel.map(str::to_string).unwrap_or_else(|| t!("no")), regular(BODY), color(ui, Role::FormText));
        let yr = ui.interact(yes, id.with("yes"), Sense::click());
        ui.painter().rect_filled(yes, 6.0, color(ui, if yr.hovered() { Role::BuildSettingGeneralConfirmHover } else { Role::BuildSettingGeneralConfirm }));
        text(ui, yes.center(), Align2::CENTER_CENTER, &t!("yes"), semibold(BODY), color(ui, Role::AccentText));
        if nr.clicked() { answer = Some(false); }
        if yr.clicked() { answer = Some(true); }
    });
    if ui.input(|i| i.key_pressed(egui::Key::Escape)) { answer = Some(false); }
    answer
}

fn steps(app: &mut FlowApp, ui: &mut Ui, d: &mut Draft, x: f32, lx_end: f32) {
    let width = lx_end - x;
    let mut remove = None;
    let mut moved = None;
    let count = d.tour.steps.len();
    let components: Vec<(u64, String)> = app.project.components.iter().map(|c| (c.id, c.name.clone())).collect();
    let page = app.project.page(d.tour.page).cloned();
    for i in 0..count {
        let top = ui.cursor().top();
        let id = d.tour.steps[i].id;
        let collapsed = d.collapsed.contains(&id);
        let error = d.checked && step_error(&app.project, &d.tour, i);
        let header = Rect::from_min_size(pos2(x, top), vec2(width, 58.0));
        let grip = Rect::from_center_size(pos2(x + 19.0, header.center().y), vec2(12.0, 20.0));
        let gr = ui.interact(grip, Id::new(("walk-grip", id)), Sense::drag());
        glyph(ui, grip.center(), icon::GRIP_VERTICAL, 12.0, color(ui, Role::FormTextMuted));
        if gr.dragged() {
            if let Some(p) = ui.input(|inp| inp.pointer.interact_pos()) { if p.y < header.top() && i > 0 { moved = Some((i, i - 1)); } else if p.y > header.bottom() && i + 1 < count { moved = Some((i, i + 1)); } }
        }
        let step = &mut d.tour.steps[i];
        let label = if step.title.trim().is_empty() { t!("build-setting-step-number", number = i + 1) } else { step.title.clone() };
        let lw = ui.fonts_mut(|f| f.layout_no_wrap(label.clone(), semibold(BODY), color(ui, Role::FormText))).size().x;
        let chip = Rect::from_min_size(pos2(x + 35.0, header.top() + 12.0), vec2((lw + 47.0).max(107.0), 30.0));
        let chr = ui.interact(chip, Id::new(("walk-chip", id)), Sense::click());
        let (fill, fg) = if error { (color(ui, Role::BuildSettingGeneralIssueChip), color(ui, Role::BuildSettingGeneralIssue)) } else { (color(ui, Role::FormTrack), color(ui, Role::FormText)) };
        ui.painter().rect_filled(chip, 6.0, if chr.hovered() && !error { color(ui, Role::BuildSettingGeneralChipHover) } else { fill });
        glyph(ui, pos2(chip.left() + 18.0, chip.center().y), if error { fullapp_ui::control::icon::TRIANGLE_ALERT } else { FOOTPRINTS }, 13.0, fg);
        text(ui, pos2(chip.left() + 34.0, chip.center().y), Align2::LEFT_CENTER, &label, semibold(BODY), fg);
        if step.disabled { text(ui, pos2(chip.right() + 6.0, chip.top() - 2.0), Align2::LEFT_BOTTOM, "", regular(10.0), color(ui, Role::FormTextMuted)); }
        let pop = Id::new(("walk-step-pop", id));
        if chr.clicked() { ui.data_mut(|data| { let o = data.get_temp::<bool>(pop).unwrap_or(false); data.insert_temp(pop, !o); }); }
        let pop_open = ui.data(|data| data.get_temp::<bool>(pop).unwrap_or(false));
        if !pop_open { fullapp_ui::control::pointer_tip_at(ui, &chr, &t!("build-setting-tip-step-chip"), false); }
        let wf = Rect::from_min_size(pos2(x + 155.0, chip.top()), vec2(339.0, 30.0));
        let wr = ui.interact(wf, Id::new(("walk-widget", id)), Sense::click());
        frame(ui, wf, false, wr.hovered());
        let target = page.as_ref().and_then(|pg| target_name(pg, step.target).map(|n| (pg.name.clone(), n)));
        match &target {
            Some((pname, wname)) => {
                crate::setting::general::nav_bar_settings::page_glyph(ui, pos2(wf.left() + 17.0, wf.center().y), color(ui, Role::FormTextMuted));
                let t = text(ui, pos2(wf.left() + 31.0, wf.center().y), Align2::LEFT_CENTER, pname, regular(BODY), color(ui, Role::FormTextMuted));
                text(ui, pos2(t.right() + 6.0, wf.center().y), Align2::LEFT_CENTER, wname, semibold(BODY), color(ui, Role::FormText));
            }
            None => {
                let t = text(ui, pos2(wf.left() + 12.0, wf.center().y), Align2::LEFT_CENTER, &t!("build-setting-widget"), regular(BODY), color(ui, Role::FormTextMuted));
                text(ui, pos2(t.right() + 6.0, wf.center().y), Align2::LEFT_CENTER, &t!("build-setting-unset"), semibold(BODY), color(ui, Role::FormText));
            }
        }
        glyph(ui, pos2(wf.right() - 18.0, wf.center().y), TARGET, 13.0, color(ui, Role::FormTextMuted));
        if wr.clicked() { d.picking = Some((i, (step.target != 0).then_some(step.target))); d.playing = None; }
        let bin = tool_button(ui, pos2(header.right() - 51.0, header.center().y - 2.0), icon::BIN, Id::new("walk-bin").with(id), &t!("build-setting-delete-walkthrough-step"));
        if bin.clicked() { ui.data_mut(|data| data.insert_temp(Id::new("walk-delete-step"), id)); }
        let chev = Rect::from_center_size(pos2(header.right() - 23.0, header.center().y - 2.0), vec2(20.0, 20.0));
        let chev_r = ui.interact(chev, Id::new(("walk-chev", id)), Sense::click());
        glyph(ui, chev.center(), if collapsed { icon::CHEVRON_RIGHT } else { icon::CHEVRON_DOWN }, 13.0, color(ui, Role::FormTextMuted));
        if chev_r.clicked() { if collapsed { d.collapsed.remove(&id); } else { d.collapsed.insert(id); } }
        let mut bottom = header.bottom() - 4.0;
        if !collapsed {
            let cx = x + 35.0;
            let y0 = header.bottom();
            text(ui, pos2(cx, y0 + 7.0), Align2::LEFT_CENTER, &t!("build-setting-content"), regular(BODY), color(ui, Role::FormTextMuted));
            let names: Vec<String> = components.iter().map(|c| c.1.clone()).collect();
            let current = components.iter().find(|c| c.0 == step.content).map(|c| c.1.clone()).unwrap_or_default();
            let cf = Rect::from_min_size(pos2(cx, y0 + 20.0), vec2(257.0, 30.0));
            if let Some(n) = list_or_empty(ui, Id::new(("walk-content", id)), cf, &current, &t!("build-setting-select-a-component"), &names) {
                if let Some(c) = components.iter().find(|c| c.1 == n) { step.content = c.0; }
            }
            let gem = Rect::from_min_size(pos2(cf.right() + 15.0, cf.top()), vec2(32.0, 30.0));
            let gr = ui.interact(gem, Id::new(("walk-gem", id)), Sense::click());
            ui.painter().rect(gem, 6.0, if gr.hovered() { color(ui, Role::FormHover) } else { color(ui, Role::FormSurface) }, Stroke::new(1.0, color(ui, Role::FormFieldEdge)), StrokeKind::Inside);
            glyph(ui, gem.center(), GEM, 13.0, color(ui, Role::FormText));
            pointer_tip(ui, &gr, &t!("build-setting-create-new-component"));
            if gr.clicked() {
                app.left = LeftTab::Pages;
                app.new_page = Some(crate::studio::NewPageDialog { name: String::new(), template: 0, component: true, description: String::new(), templates: true, item: None });
            }
            text(ui, pos2(cx, y0 + 74.0), Align2::LEFT_CENTER, &t!("build-setting-content-alignment"), regular(BODY), color(ui, Role::FormTextMuted));
            let al: Vec<String> = CONTENT_ALIGNMENTS.iter().map(|s| s.to_string()).collect();
            let shown = step.placement.to_lowercase();
            if let Some(v) = dropdown(ui, Id::new(("walk-align", id)), Rect::from_min_size(pos2(cx, y0 + 87.0), vec2(257.0, 30.0)), &shown, &t!("build-setting-select-content-alignment"), &al, None) {
                let mut c = v.chars();
                step.placement = c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default();
            }
            let fx = cx + 272.0;
            text(ui, pos2(fx, y0 + 74.0), Align2::LEFT_CENTER, &t!("build-setting-focus-shape"), regular(BODY), color(ui, Role::FormTextMuted));
            let track = Rect::from_min_size(pos2(fx, y0 + 87.0), vec2(240.0, 30.0));
            ui.painter().rect_filled(track, 6.0, color(ui, Role::FormTrack));
            for (k, (shape, g)) in [("Circle", '\u{e07a}'), ("Rectangle", '\u{e167}')].into_iter().enumerate() {
                let cell = Rect::from_min_size(pos2(track.left() + 2.0 + 118.0 * k as f32, track.top() + 2.0), vec2(118.0, 26.0));
                let r = ui.interact(cell, Id::new(("walk-shape", id, k)), Sense::click());
                let on = step.shape == shape;
                if on { ui.painter().rect(cell, 5.0, color(ui, Role::FormSurface), Stroke::new(1.0, color(ui, Role::FormSegmentEdge)), StrokeKind::Inside); }
                let gc = if on { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) };
                let _ = g;
                if k == 0 { ui.painter().circle_stroke(pos2(cell.left() + 16.0, cell.center().y), 6.5, Stroke::new(1.4, gc)); }
                else { ui.painter().rect_stroke(Rect::from_center_size(pos2(cell.left() + 16.0, cell.center().y), vec2(15.0, 11.0)), 1.5, Stroke::new(1.4, gc), StrokeKind::Middle); }
                text(ui, pos2(cell.left() + 74.0, cell.center().y), Align2::CENTER_CENTER, &if k == 0 { t!("build-setting-circle") } else { t!("build-setting-rectangle") }, if on { semibold(BODY) } else { regular(BODY) }, if on { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) });
                if r.clicked() { step.shape = shape.into(); }
            }
            text(ui, pos2(cx, y0 + 141.0), Align2::LEFT_CENTER, &t!("build-setting-overlay-color"), regular(BODY), color(ui, Role::FormTextMuted));
            let key = setting::draft::walk_overlay(id);
            key.set(app.project.scope(), step.overlay.clone());
            color_field_at(app, ui, &key, Rect::from_min_size(pos2(cx, y0 + 154.0), vec2(131.0, 30.0)), "", &t!("build-setting-unset"), true, lx_end + 23.0 + 288.0);
            let step = &mut d.tour.steps[i];
            step.overlay = key.clear(app.project.scope()).unwrap_or_default();
            text(ui, pos2(cx + 144.0, y0 + 141.0), Align2::LEFT_CENTER, &t!("build-setting-skip-alignment"), regular(BODY), color(ui, Role::FormTextMuted));
            let skip: Vec<String> = SKIP_ALIGNMENTS.iter().map(|s| s.to_string()).collect();
            if let Some(v) = dropdown(ui, Id::new(("walk-skip", id)), Rect::from_min_size(pos2(cx + 144.0, y0 + 154.0), vec2(259.0, 30.0)), &step.skip_alignment, "", &skip, None) {
                step.skip_alignment = v;
            }
            bottom = y0 + 199.0;
        }
        let card = Rect::from_min_max(header.min, pos2(header.right(), bottom));
        ui.painter().rect_stroke(card, 8.0, Stroke::new(1.0, color(ui, Role::FormCardEdge)), StrokeKind::Inside);
        if pop_open {
            let keep = step_popup(ui, &mut d.tour.steps[i], chip);
            if !keep { ui.data_mut(|data| data.remove::<bool>(pop)); }
        }
        ui.allocate_rect(Rect::from_min_max(pos2(x, top), pos2(x + 10.0, card.bottom() + 16.0)), Sense::hover());
    }
    if let Some((from, to)) = moved { d.tour.steps.swap(from, to); d.picking = None; }
    if let Some(sid) = ui.data(|data| data.get_temp::<u64>(Id::new("walk-delete-step"))) {
        match confirm(ui, Id::new("walk-delete-dialog"), &t!("build-setting-walkthrough-delete-step"), Some(&t!("cancel"))) {
            Some(true) => { d.tour.steps.retain(|s| s.id != sid); d.picking = None; ui.data_mut(|data| data.remove::<u64>(Id::new("walk-delete-step"))); }
            Some(false) => ui.data_mut(|data| data.remove::<u64>(Id::new("walk-delete-step"))),
            None => {}
        }
    }
    let r = Rect::from_min_size(pos2(x, ui.cursor().top()), vec2(109.0, 30.0));
    if button(ui, r, Id::new("walk-add-step"), Some(icon::PLUS), &t!("build-setting-add-step"), false, true) {
        d.tour.steps.push(TourStep::default());
    }
    ui.allocate_rect(Rect::from_min_max(r.min, r.max + vec2(0.0, 24.0)), Sense::hover());
    remove = remove.or(None::<usize>);
    let _ = remove;
}

fn list_or_empty(ui: &mut Ui, id: Id, r: Rect, value: &str, hint: &str, items: &[String]) -> Option<String> {
    if !items.is_empty() { return dropdown(ui, id, r, value, hint, items, None); }
    let resp = ui.interact(r, id, Sense::click());
    let open_id = id.with("open");
    let mut open = ui.data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));
    frame(ui, r, false, resp.hovered() || open);
    text(ui, pos2(r.left() + 12.0, r.center().y), Align2::LEFT_CENTER, hint, regular(BODY), color(ui, Role::FormTextMuted));
    glyph(ui, pos2(r.right() - 16.0, r.center().y), icon::CHEVRON_DOWN, 13.0, color(ui, Role::FormTextMuted));
    if resp.clicked() { open = !open; }
    if open {
        let list = Rect::from_min_size(pos2(r.left(), r.bottom() + 4.0), vec2(r.width(), 40.0));
        egui::Area::new(id.with("list")).order(egui::Order::Foreground).fixed_pos(list.min).show(ui.ctx(), |ui| {
            let (lr, _) = ui.allocate_exact_size(list.size(), Sense::hover());
            ui.painter().rect(lr, 6.0, color(ui, Role::FormSurface), Stroke::new(1.0, color(ui, Role::FormPopupEdge)), StrokeKind::Inside);
            text(ui, pos2(lr.left() + 12.0, lr.center().y), Align2::LEFT_CENTER, &t!("build-setting-no-matches"), regular(BODY), color(ui, Role::FormTextMuted));
        });
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) || (ui.input(|i| i.pointer.any_pressed()) && !resp.hovered()) { open = false; }
    }
    ui.data_mut(|d| d.insert_temp(open_id, open));
    None
}

fn step_popup(ui: &mut Ui, step: &mut TourStep, chip: Rect) -> bool {
    let id = Id::new(("walk-step-popup", step.id));
    let pos = pos2(chip.left() + 3.0, chip.bottom() + 2.0);
    let mut keep = true;
    let area = egui::Area::new(id).order(egui::Order::Foreground).fixed_pos(pos).show(ui.ctx(), |ui| {
        let (r, _) = ui.allocate_exact_size(vec2(358.0, 266.0), Sense::click());
        ui.painter().rect(r, 8.0, color(ui, Role::FormSurface), Stroke::new(1.0, color(ui, Role::FormPopupEdge)), StrokeKind::Inside);
        text(ui, pos2(r.left() + 12.0, r.top() + 21.0), Align2::LEFT_CENTER, &t!("build-setting-step-name"), regular(BODY), color(ui, Role::FormTextMuted));
        let nf = Rect::from_min_size(r.min + vec2(12.0, 35.0), vec2(334.0, 30.0));
        let nid = id.with("name");
        frame(ui, nf, ui.memory(|m| m.has_focus(nid)), false);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(nf.shrink2(vec2(10.0, 1.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
        let resp = child.add_sized(nf.shrink2(vec2(10.0, 1.0)).size(), egui::TextEdit::singleline(&mut step.title).id(nid).frame(false).font(regular(BODY)).text_color(color(ui, Role::FormText)).margin(egui::Margin::ZERO).vertical_align(egui::Align::Center));
        let _ = resp;
        text(ui, pos2(r.left() + 12.0, r.top() + 88.0), Align2::LEFT_CENTER, &t!("build-setting-description"), regular(BODY), color(ui, Role::FormTextMuted));
        let df = Rect::from_min_size(r.min + vec2(12.0, 102.0), vec2(334.0, 107.0));
        frame(ui, df, false, false);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(df.shrink(8.0)).layout(egui::Layout::top_down(egui::Align::Min)));
        child.add_sized(df.shrink(8.0).size(), egui::TextEdit::multiline(&mut step.description).id(id.with("desc")).frame(false).font(regular(BODY)).text_color(color(ui, Role::FormText)).margin(egui::Margin::ZERO));
        text(ui, pos2(r.left() + 12.0, r.top() + 238.0), Align2::LEFT_CENTER, &t!("build-setting-disabled"), regular(BODY), color(ui, Role::FormTextMuted));
        if crate::setting::general::nav_bar_settings::switch(ui, id.with("disabled"), pos2(r.right() - 28.0, r.top() + 238.0), step.disabled) { step.disabled = !step.disabled; }
    });
    let pointer = ui.input(|i| i.pointer.interact_pos());
    if ui.input(|i| i.key_pressed(egui::Key::Escape)) || (ui.input(|i| i.pointer.any_pressed()) && pointer.is_some_and(|p| !area.response.rect.contains(p) && !chip.contains(p))) { keep = false; }
    if !keep { ui.data_mut(|d| d.remove::<bool>(id.with("first"))); }
    keep
}

fn preview(app: &mut FlowApp, ui: &mut Ui, d: &mut Draft, col: Rect) {
    let picking = d.picking.is_some();
    let title = if picking { t!("build-setting-selecting-target") } else { t!("build-setting-preview") };
    let t = text(ui, pos2(col.left() + 9.0, col.top() + 89.0), Align2::LEFT_CENTER, &title, semibold(14.5), color(ui, Role::FormText));
    let info = Rect::from_center_size(pos2(t.right() + 10.0, col.top() + 89.0), vec2(14.0, 14.0));
    glyph(ui, info.center(), icon::INFO, 12.0, color(ui, Role::FormTextMuted));
    let ir = ui.interact(info.expand(2.0), Id::new("walk-preview-info"), Sense::hover());
    pointer_tip(ui, &ir, &if picking { t!("build-setting-tip-selecting") } else { t!("build-setting-tip-preview") });
    let mut frame_top = col.top() + 110.0;
    if picking {
        let confirm_r = Rect::from_min_size(pos2(col.right() - 90.0, col.top() + 118.0), vec2(80.0, 30.0));
        let cancel_r = Rect::from_min_size(pos2(confirm_r.left() - 84.0, confirm_r.top()), vec2(75.0, 30.0));
        if button(ui, cancel_r, Id::new("walk-pick-cancel"), None, &t!("cancel"), false, true) { d.picking = None; }
        let target = d.picking.and_then(|p| p.1);
        if button(ui, confirm_r, Id::new("walk-pick-confirm"), None, &t!("build-setting-confirm"), true, true) {
            if let (Some((i, _)), Some(t)) = (d.picking, target) { if let Some(s) = d.tour.steps.get_mut(i) { s.target = t; } }
            d.picking = None;
        }
        frame_top = col.top() + 162.0;
    }
    let card = Rect::from_min_max(pos2(col.left() + 10.0, frame_top), pos2(col.right(), col.bottom() - 10.0));
    ui.painter().rect(card, 10.0, color(ui, Role::BuildSettingGeneralPreviewCard), Stroke::new(1.0, color(ui, Role::FormCardEdge)), StrokeKind::Inside);
    let ty = card.top() + 23.0;
    let zoom_pill = Rect::from_min_size(pos2(card.left() + 8.0, ty - 15.0), vec2(137.0, 30.0));
    ui.painter().rect(zoom_pill, 15.0, color(ui, Role::FormSurface), Stroke::new(1.0, color(ui, Role::FormCardEdge)), StrokeKind::Inside);
    let zoom = d.zoom;
    let mut set_zoom = None;
    for (k, (cx, label, tipname)) in [(16.0, "−".to_string(), t!("build-setting-zoom-out")), (51.0, t!("build-setting-fit"), t!("build-setting-fit-to-preview")), (88.0, "+".to_string(), t!("build-setting-zoom-in"))].into_iter().enumerate() {
        let r = Rect::from_center_size(pos2(zoom_pill.left() + cx, ty), vec2(30.0, 26.0));
        let resp = ui.interact(r, Id::new(("walk-zoom", k)), Sense::click());
        if resp.hovered() { ui.painter().rect_filled(r, 6.0, color(ui, Role::FormHover)); }
        if k == 0 { glyph(ui, r.center(), MINUS, 13.0, color(ui, Role::FormText)); } else if k == 2 { glyph(ui, r.center(), icon::PLUS, 13.0, color(ui, Role::FormText)); } else { text(ui, r.center(), Align2::CENTER_CENTER, &label, regular(BODY), color(ui, Role::FormText)); }
        pointer_tip(ui, &resp, &tipname);
        if resp.clicked() { set_zoom = Some(match k { 0 => Some((zoom.unwrap_or(1.0) - 0.1).max(0.2)), 2 => Some((zoom.unwrap_or(1.0) + 0.1).min(3.0)), _ => None }); }
    }
    let fit_r = Rect::from_center_size(pos2(zoom_pill.left() + 121.0, ty), vec2(30.0, 26.0));
    let fr = ui.interact(fit_r, Id::new("walk-zoom-follow"), Sense::click());
    glyph(ui, fit_r.center() - vec2(0.0, 2.0), FIT, 13.0, color(ui, Role::FormText));
    ui.painter().circle_filled(pos2(fit_r.center().x, fit_r.center().y + 8.0), 1.6, color(ui, Role::BuildSettingGeneralSelectedEdge));
    pointer_tip(ui, &fr, &t!("build-setting-zoom-follows-the-device"));
    if let Some(z) = set_zoom { d.zoom = z; }
    let rot = Rect::from_center_size(pos2(card.right() - 70.0, ty), vec2(32.0, 30.0));
    let dark = Rect::from_center_size(pos2(card.right() - 23.0, ty), vec2(32.0, 30.0));
    let device_pill = Rect::from_min_max(pos2(rot.left() - 132.0, ty - 15.0), pos2(rot.left(), ty + 15.0));
    ui.painter().rect(Rect::from_min_max(device_pill.min, rot.max), 15.0, color(ui, Role::FormSurface), Stroke::new(1.0, color(ui, Role::FormCardEdge)), StrokeKind::Inside);
    ui.painter().vline(rot.left(), (ty - 15.0)..=(ty + 15.0), Stroke::new(1.0, color(ui, Role::FormCardEdge)));
    let (saved_device, saved_custom) = (app.canvas.device, app.canvas.custom_device);
    app.canvas.device = d.device;
    app.canvas.custom_device = d.custom;
    let dev = app.canvas.current_device();
    let dr = ui.interact(device_pill, Id::new("walk-device"), Sense::click());
    glyph(ui, pos2(device_pill.left() + 19.0, ty), PHONE, 14.0, color(ui, Role::FormText));
    let dt = text(ui, pos2(device_pill.left() + 37.0, ty), Align2::LEFT_CENTER, dev.name, regular(BODY), color(ui, Role::FormText));
    glyph(ui, pos2(dt.right() + 10.0, ty), icon::CHEVRON_DOWN, 12.0, color(ui, Role::FormTextMuted));
    let toolbar_end = Rect::from_min_max(device_pill.min, pos2(dark.right(), device_pill.bottom()));
    egui::Popup::menu(&dr).anchor(egui::PopupAnchor::ParentRect(toolbar_end)).align(egui::RectAlign::BOTTOM_END).gap(6.0).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| crate::editor::canvas::device_menu(&mut app.canvas, ui));
    d.device = app.canvas.device;
    d.custom = app.canvas.custom_device;
    app.canvas.device = saved_device;
    app.canvas.custom_device = saved_custom;
    let dev = { let (a, b) = (app.canvas.device, app.canvas.custom_device); app.canvas.device = d.device; app.canvas.custom_device = d.custom; let x = app.canvas.current_device(); app.canvas.device = a; app.canvas.custom_device = b; x };
    let rr = ui.interact(rot, Id::new("walk-rotate"), Sense::click());
    glyph(ui, rot.center(), ROTATE, 14.0, color(ui, Role::FormText));
    pointer_tip(ui, &rr, &if d.landscape { t!("build-setting-rotate-to-portrait") } else { t!("build-setting-rotate-to-landscape") });
    if rr.clicked() { d.landscape = !d.landscape; }
    ui.painter().circle_stroke(dark.center(), 15.0, Stroke::new(1.0, color(ui, Role::FormCardEdge)));
    let dkr = ui.interact(dark, Id::new("walk-dark"), Sense::click());
    glyph(ui, dark.center(), if d.dark { SUN } else { MOON }, 14.0, color(ui, Role::FormText));
    pointer_tip(ui, &dkr, &if d.dark { t!("build-setting-switch-to-light-mode") } else { t!("build-setting-switch-to-dark-mode") });
    if dkr.clicked() { d.dark = !d.dark; }
    let Some(pg) = app.project.page(d.tour.page) else { return };
    let (mut w, mut h) = (dev.w, dev.h);
    if d.landscape { std::mem::swap(&mut w, &mut h); }
    let area = Rect::from_min_max(pos2(card.left() + 10.0, card.top() + 48.0), pos2(card.right() - 10.0, card.bottom() - 28.0));
    if area.width() <= 1.0 || area.height() <= 1.0 { return; }
    let fit = (area.width() / w).min(area.height() / h).max(0.05);
    let s = d.zoom.unwrap_or(1.0) * fit;
    let screen = if d.landscape { Rect::from_center_size(area.center(), vec2(w, h) * s) } else { Rect::from_min_size(pos2(area.center().x - w * s / 2.0, area.top()), vec2(w, h) * s) };
    let painter = ui.painter().with_clip_rect(area.intersect(screen));
    let runtime = crate::render::Runtime::default();
    painter.rect_filled(screen, 6.0, crate::render::c32(app.project.theme.color("Primary Background", d.dark)));
    let out = crate::editor::canvas::screen::draw_screen(&painter, screen, &crate::editor::canvas::screen::ScreenArgs {
        chrome: Some(crate::editor::canvas::screen::ScreenChrome { frame: false, status_bar: false, safe_area: false }), project: &app.project, root: &pg.root, page: Some(pg), rt: &runtime, dark: d.dark, preview: false,
        time: 0.0, anim_t0: 0.0, s, viewport: vec2(w, h), scroll: 0.0, can_go_back: false, device: &dev,
    });
    ui.painter().rect_stroke(screen, 6.0, Stroke::new(1.0, color(ui, Role::BuildSettingGeneralPreviewEdge)), StrokeKind::Outside);
    if pg.root.children.is_empty() {
        let c = out.body.center();
        let hint = color(ui, if d.dark { Role::BuildSettingGeneralEmptyHintDark } else { Role::BuildSettingGeneralEmptyHintLight });
        let box_r = Rect::from_center_size(c - vec2(0.0, 30.0 * s), vec2(50.0, 50.0) * s);
        painter.rect_stroke(box_r, 8.0 * s, Stroke::new(3.0 * s, hint), StrokeKind::Middle);
        painter.line_segment([box_r.center() - vec2(10.0 * s, 0.0), box_r.center() + vec2(10.0 * s, 0.0)], Stroke::new(3.0 * s, hint));
        painter.line_segment([box_r.center() - vec2(0.0, 10.0 * s), box_r.center() + vec2(0.0, 10.0 * s)], Stroke::new(3.0 * s, hint));
        let mut job = egui::text::LayoutJob::simple(t!("build-setting-drag-widgets-into-column"), regular(17.0 * s), hint, 150.0 * s);
        job.halign = egui::Align::Center;
        let g = ui.fonts_mut(|f| f.layout_job(job));
        painter.galley(pos2(c.x, c.y + 14.0 * s), g, hint);
    }
    let resp = ui.interact(screen, Id::new("walk-preview-screen"), Sense::click());
    let tag = |ui: &Ui, r: Rect, label: &str| {
        let green = color(ui, Role::BuildSettingGeneralTarget);
        let on_green = color(ui, Role::AccentText);
        ui.painter().rect_stroke(r, 2.0, Stroke::new(1.5, green), StrokeKind::Inside);
        let g = ui.fonts_mut(|f| f.layout_no_wrap(label.to_string(), semibold(12.0), on_green));
        let lr = Rect::from_min_size(r.min, g.size() + vec2(10.0, 3.0));
        ui.painter().rect_filled(lr, 2.0, green);
        ui.painter().galley(lr.min + vec2(5.0, 1.5), g, on_green);
    };
    if let Some((_, chosen)) = &mut d.picking {
        let pointer = resp.hover_pos();
        let title_rect = out.app_bar.map(|bar| {
            let g = ui.fonts_mut(|f| f.layout_no_wrap(pg.app_bar.as_ref().map(|b| b.title.clone()).unwrap_or_default(), semibold(22.0 * s), Color32::WHITE));
            let row = Rect::from_min_max(pos2(bar.left(), bar.bottom() - 56.0 * s), bar.max);
            Rect::from_min_size(pos2(row.left() + 16.0 * s, row.center().y - g.size().y / 2.0), g.size())
        });
        let title_id = app_bar_title_id(pg);
        let hovered: Option<(u64, Rect)> = pointer.and_then(|p| {
            if let Some(t) = title_rect.filter(|t| t.contains(p)) { return Some((title_id, t)); }
            out.placed.iter().rev().find(|n| n.rect.contains(p)).map(|n| (n.id, n.rect))
        });
        let rect_of = |id: u64| if id == title_id { title_rect } else { out.placed.iter().find(|n| n.id == id).map(|n| n.rect) };
        if let Some((nid, r)) = hovered {
            let label = if nid == pg.root.id { pg.name.clone() } else { target_name(pg, nid).unwrap_or_default() };
            tag(ui, r, &label);
            if resp.clicked() && nid != pg.root.id { *chosen = Some(nid); }
        }
        if let Some(c) = *chosen {
            if let Some(r) = rect_of(c) { tag(ui, r, &target_name(pg, c).unwrap_or_default()); }
        }
    } else if let Some(step) = d.playing.and_then(|i| d.tour.steps.get(i)) {
        let target = out.placed.iter().find(|n| n.id == step.target).map(|n| n.rect).or_else(|| (step.target == app_bar_title_id(pg)).then(|| out.app_bar).flatten()).unwrap_or(Rect::from_center_size(screen.center(), vec2(80.0, 40.0)));
        let overlay = color_of(&app.project, &step.overlay).unwrap_or(Color32::BLACK).gamma_multiply(0.8);
        let hole = target.expand(4.0);
        for shade in [Rect::from_min_max(screen.min, pos2(screen.right(), hole.top())), Rect::from_min_max(pos2(screen.left(), hole.bottom()), screen.max),
            Rect::from_min_max(pos2(screen.left(), hole.top()), hole.left_bottom()), Rect::from_min_max(hole.right_top(), pos2(screen.right(), hole.bottom()))] {
            painter.rect_filled(shade.intersect(screen), 0.0, overlay);
        }
        let content = components_name(&app.project, step.content);
        let cy = if step.placement == "Top" { hole.top() - 30.0 } else { hole.bottom() + 30.0 };
        painter.text(pos2(screen.center().x, cy), Align2::CENTER_CENTER, &content, semibold(13.0), Color32::WHITE);
        let skip = match step.skip_alignment.as_str() { "Top Left" => screen.left_top() + vec2(30.0, 30.0), "Top Center" => screen.center_top() + vec2(0.0, 30.0),
            "Top Right" => screen.right_top() + vec2(-30.0, 30.0), "Bottom Left" => screen.left_bottom() + vec2(30.0, -30.0), "Bottom Center" => screen.center_bottom() + vec2(0.0, -30.0), _ => screen.right_bottom() + vec2(-30.0, -30.0) };
        painter.text(skip, Align2::CENTER_CENTER, "SKIP", semibold(12.0), Color32::WHITE);
        if resp.clicked() {
            let next = d.playing.map(|i| i + 1).unwrap_or(0);
            d.playing = (next < d.tour.steps.len()).then_some(next);
        }
    }
}
