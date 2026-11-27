//! GENERAL › Walkthroughs as FlutterFlow Studio 7.2.44 draws it (evidence/settings-parite-20261121/flutterflow/
//! 01-general/04-walkthroughs): the list (search, « Create New », the empty state or one row per walkthrough) and the
//! walkthrough editor inside the page's card: the breadcrumb, « Create walkthrough » with its issues badge and Start
//! preview, Name / Description / Page, the steps (name and description pop-up, Disabled, the target widget picked
//! in the preview, the content component, alignments, focus shape, overlay colour), and the Preview with its zoom,
//! device, rotation and dark-mode controls.
//!
//! Walkthroughs are kept in `project.settings["walk.tours"]` (settings_visual::Tour); their exported code is
//! action_exports_files::walkthroughs_file (tutorial_coach_mark), started by the Start Walkthrough action.
use crate::app::{FlowApp, LeftTab};
use crate::general_controls::*;
use crate::settings_visual::{tour_errors, tours, Tour, TourStep};
use egui::{pos2, vec2, Align2, Color32, Id, Rect, Sense, Stroke, StrokeKind, Ui};
use std::collections::BTreeSet;

pub const TIP_PREVIEW: &str = "Click Start preview to play the walkthrough on this page.";
pub const TIP_SELECTING: &str = "Highlight a widget below, then click Confirm to select it as the target.";
pub const TIP_STEP_CHIP: &str = "Click to add name and description";
pub const LEAVE: &str = "Are you sure you want to leave the walkthrough creating page? Any unsaved changes will be lost.";
pub const DELETE_STEP: &str = "Are you sure you want to delete this walkthrough step?";
pub const HAS_ERRORS: &str = "Walkthrough contains one or more errors.";

/// The editor's toast at the preview's bottom right (the original's place for it), for 3 seconds.
fn toast(ui: &Ui, msg: &str) { let t = ui.input(|i| i.time); ui.data_mut(|d| d.insert_temp(Id::new("walk-toast"), (msg.to_string(), t + 3.0))); }

fn draw_toast(ui: &Ui, inner: Rect) {
    let Some((msg, until)) = ui.data(|d| d.get_temp::<(String, f64)>(Id::new("walk-toast"))) else { return };
    if ui.input(|i| i.time) > until { ui.data_mut(|d| d.remove::<(String, f64)>(Id::new("walk-toast"))); return; }
    ui.ctx().request_repaint();
    let g = ui.fonts_mut(|f| f.layout_no_wrap(msg.clone(), regular(BODY), BRIGHT));
    let r = Rect::from_min_max(pos2(inner.right() + 8.0 - g.size().x - 58.0, inner.bottom() - 54.0), pos2(inner.right() + 8.0, inner.bottom() - 16.0));
    let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Foreground, Id::new("walk-toast-layer")));
    painter.add(egui::epaint::Shadow { offset: [0, 4], blur: 12, spread: 0, color: Color32::from_black_alpha(90) }.as_shape(r, 8));
    painter.rect(r, 8.0, POPUP, Stroke::new(1.0, POPUP_BORDER), StrokeKind::Inside);
    painter.text(pos2(r.left() + 18.0, r.center().y), Align2::CENTER_CENTER, ALERT.to_string(), lucide(13.0), Color32::from_rgb(0xE3, 0x5D, 0x4F));
    painter.galley(pos2(r.left() + 36.0, r.center().y - g.size().y / 2.0), g, BRIGHT);
}
pub const CONTENT_ALIGNMENTS: [&str; 4] = ["top", "bottom", "left", "right"];
pub const SKIP_ALIGNMENTS: [&str; 6] = ["Top Left", "Top Center", "Top Right", "Bottom Left", "Bottom Center", "Bottom Right"];

const FOOTPRINTS: char = '\u{e3b9}';
const TARGET: char = '\u{e202}';
const GEM: char = '\u{e242}';
const SWAP: char = '\u{e146}';
const PLAY: char = '\u{e13c}';
const ALERT: char = '\u{e077}';
const COLLAPSE: char = '\u{e228}';
const MINUS: char = '\u{e11c}';
const FIT: char = '\u{e257}';
const PHONE: char = '\u{e377}';
const ROTATE: char = '\u{e448}';
const MOON: char = '\u{e11e}';
const SUN: char = '\u{e178}';

/// The App Bar's title as a walkthrough target (the original's « HomePage Text »): the bar is the page's own part,
/// not a node of its tree, so it has this id, derived from the page's.
pub fn app_bar_title_id(page: &crate::model::Page) -> u64 { page.id.rotate_left(17) ^ 0x7A11_BA27 }

/// A target's name in the step's Widget field: the node's, « Text » for the App Bar's title.
pub fn target_name(page: &crate::model::Page, id: u64) -> Option<String> {
    if id == 0 { return None; }
    if page.app_bar.is_some() && id == app_bar_title_id(page) { return Some("Text".into()); }
    page.root.find(id).map(|n| n.display_name())
}

/// The editor's state while a walkthrough is being written (not saved until « Add walkthrough »).
#[derive(Clone)]
pub struct Draft {
    pub tour: Tour,
    pub existing: bool,
    /// The step whose target is being picked in the preview, and the widget highlighted.
    pub picking: Option<(usize, Option<u64>)>,
    pub collapsed: BTreeSet<u64>,
    /// After Start preview or Add walkthrough with errors: the steps in error turn red.
    pub checked: bool,
    pub playing: Option<usize>,
    pub landscape: bool,
    pub dark: bool,
    pub zoom: Option<f32>,
    /// The preview's device (the original's walkthrough preview opens on the iPhone 17e).
    pub device: usize,
    pub custom: Option<[f32; 2]>,
}

fn draft_id() -> Id { Id::new("walkthrough-editor") }

pub fn editing(ctx: &egui::Context) -> bool { ctx.data(|d| d.get_temp::<Draft>(draft_id()).is_some()) }

pub fn open(ctx: &egui::Context, tour: Tour, existing: bool) {
    ctx.data_mut(|d| d.insert_temp(draft_id(), Draft { tour, existing, picking: None, collapsed: BTreeSet::new(), checked: false, playing: None, landscape: false, dark: false, zoom: None, device: crate::screen::DEVICES.iter().position(|d| d.name == "iPhone 17e").unwrap_or(0), custom: None }));
}

fn close(ctx: &egui::Context) { ctx.data_mut(|d| d.remove::<Draft>(draft_id())); }

/// The steps' errors, one per step at most (the original's validator reports the first problem of each step), the
/// name's first.
pub fn issues(p: &crate::model::Project, tour: &Tour) -> Vec<String> {
    tour_errors(p, tour)
}

/// A step's error, if any.
fn step_error(p: &crate::model::Project, tour: &Tour, index: usize) -> bool {
    let prefix = format!("Project walkthrough step {} ", index + 1);
    issues(p, tour).iter().any(|e| e.starts_with(&prefix))
}

// ------------------------------------------------------------------------------------------------ the page

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    let card = ui.ctx().data(|d| d.get_temp::<Rect>(Id::new("settings_card_rect"))).unwrap_or_else(|| ui.max_rect());
    let inner = card.shrink(1.0);
    ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
        ui.set_clip_rect(inner);
        if editing(ui.ctx()) { editor(app, ui, inner); } else { list(app, ui, inner); }
    });
}

fn button(ui: &mut Ui, r: Rect, id: Id, glyph_char: Option<char>, label: &str, primary: bool, enabled: bool) -> bool {
    let resp = ui.interact(r, id, if enabled { Sense::click() } else { Sense::hover() });
    let (fill, fg) = if primary {
        if enabled { (if resp.hovered() { Color32::from_rgb(0x55, 0x45, 0xF0) } else { crate::app_details::SWITCH_ON }, Color32::WHITE) }
        else { (Color32::from_rgb(0x2B, 0x26, 0x6E), Color32::from_rgb(0x8C, 0x88, 0xB5)) }
    } else { (if resp.hovered() && enabled { HOVER } else { PAGE }, if enabled { BRIGHT } else { Color32::from_rgb(0x5C, 0x63, 0x6B) }) };
    if primary { ui.painter().rect_filled(r, 6.0, fill); } else { ui.painter().rect(r, 6.0, fill, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside); }
    let g = ui.fonts_mut(|f| f.layout_no_wrap(label.to_string(), regular(BODY), fg));
    let w = g.size().x + if glyph_char.is_some() { 20.0 } else { 0.0 };
    let x = r.center().x - w / 2.0;
    if let Some(ch) = glyph_char { glyph(ui, pos2(x + 6.0, r.center().y), ch, 13.0, fg); }
    ui.painter().galley(pos2(x + if glyph_char.is_some() { 20.0 } else { 0.0 }, r.center().y - g.size().y / 2.0), g, fg);
    enabled && resp.clicked()
}

fn new_tour(app: &FlowApp) -> Tour {
    Tour { name: String::new(), page: app.project.initial_page, ..Default::default() }
}

fn list(app: &mut FlowApp, ui: &mut Ui, inner: Rect) {
    let x = inner.left() + crate::app_details::INSET;
    let right = inner.right() - 10.0;
    text(ui, pos2(x - 3.0, inner.top() + 42.0), Align2::LEFT_CENTER, "Walkthroughs", bold(TITLE), BRIGHT);
    text(ui, pos2(x, inner.top() + 66.0), Align2::LEFT_CENTER, "Guide your users by creating app walkthroughs.", regular(SUBTITLE), MUTED);
    // Search and Create New.
    let search = Rect::from_min_max(pos2(x, inner.top() + 92.0), pos2(right - 138.0, inner.top() + 124.0));
    let qid = Id::new("walkthrough-search");
    let mut query = ui.data(|d| d.get_temp::<String>(qid).unwrap_or_default());
    let focused = ui.memory(|m| m.has_focus(qid.with("edit")));
    frame(ui, search, focused, false);
    glyph(ui, pos2(search.left() + 16.0, search.center().y), SEARCH, 13.0, MUTED);
    let field = Rect::from_min_max(search.min + vec2(30.0, 1.0), search.max - vec2(8.0, 1.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(field).layout(egui::Layout::left_to_right(egui::Align::Center)));
    child.add_sized(field.size(), egui::TextEdit::singleline(&mut query).id(qid.with("edit")).frame(false).font(regular(BODY)).text_color(BRIGHT)
        .hint_text(egui::RichText::new("Search walkthroughs...").font(regular(BODY)).color(MUTED)).margin(egui::Margin::ZERO).vertical_align(egui::Align::Center));
    ui.data_mut(|d| d.insert_temp(qid, query.clone()));
    if button(ui, Rect::from_min_max(pos2(right - 126.0, search.top()), pos2(right, search.bottom())), Id::new("walk-create"), Some(PLUS), "Create New", true, true) {
        let t = new_tour(app);
        open(ui.ctx(), t, false);
    }
    let mut all = tours(&app.project);
    if all.is_empty() {
        // The empty state: a small picture of the editor, its title, its line and Create New.
        let cx = (x + right) / 2.0;
        let pic = Rect::from_center_size(pos2(cx, inner.top() + 351.0), vec2(240.0, 158.0));
        ui.painter().rect_filled(pic, 8.0, Color32::from_rgb(0x1C, 0x1F, 0x24));
        ui.painter().rect_filled(Rect::from_min_size(pic.min + vec2(8.0, 8.0), vec2(22.0, 6.0)), 2.0, Color32::from_rgb(0x3A, 0x3F, 0x46));
        ui.painter().rect_filled(Rect::from_min_size(pos2(pic.right() - 38.0, pic.top() + 8.0), vec2(28.0, 6.0)), 2.0, ACCENT);
        for i in 0..14 { for c in 0..4 {
            let w = [42.0, 30.0, 30.0, 18.0][c];
            let r = Rect::from_min_size(pos2(pic.left() + 26.0 + [0.0, 64.0, 128.0, 190.0][c], pic.top() + 34.0 + 8.0 * i as f32), vec2(w, 3.0));
            ui.painter().rect_filled(r, 1.0, Color32::from_rgb(0x2A, 0x2E, 0x34));
        }}
        ui.painter().rect_filled(Rect::from_min_size(pic.min + vec2(30.0, 18.0), vec2(40.0, 14.0)), 2.0, Color32::from_rgb(0x30, 0x34, 0x3A));
        text(ui, pos2(cx, inner.top() + 455.0), Align2::CENTER_CENTER, "No Walkthroughs", semibold(14.0), BRIGHT);
        let mut job = egui::text::LayoutJob::simple("You haven't created any walkthroughs for your app yet.".into(), regular(BODY), MUTED, 240.0);
        job.halign = egui::Align::Center;
        let g = ui.fonts_mut(|f| f.layout_job(job));
        ui.painter().galley(pos2(cx, inner.top() + 470.0), g, MUTED);
        if button(ui, Rect::from_center_size(pos2(cx, inner.top() + 500.0 + 30.0), vec2(126.0, 32.0)), Id::new("walk-create-empty"), Some(PLUS), "Create New", true, true) {
            let t = new_tour(app);
            open(ui.ctx(), t, false);
        }
        return;
    }
    // One row per walkthrough: its name, page and steps; Edit opens it, the bin deletes it.
    let mut remove = None;
    let mut y = search.bottom() + 16.0;
    for (index, tour) in all.iter().enumerate().filter(|(_, t)| t.name.to_lowercase().contains(&query.to_lowercase())) {
        let r = Rect::from_min_max(pos2(x, y), pos2(right, y + 56.0));
        let resp = ui.interact(r, Id::new(("walk-row", tour.id)), Sense::click());
        ui.painter().rect(r, 8.0, if resp.hovered() { HOVER } else { PAGE }, Stroke::new(1.0, CARD_BORDER), StrokeKind::Inside);
        glyph(ui, pos2(r.left() + 22.0, r.center().y), FOOTPRINTS, 14.0, MUTED);
        text(ui, pos2(r.left() + 42.0, r.top() + 19.0), Align2::LEFT_CENTER, &tour.name, semibold(BODY), BRIGHT);
        let page_name = app.project.page(tour.page).map(|p| p.name.clone()).unwrap_or_default();
        let detail = format!("{page_name} · {} step{}", tour.steps.len(), if tour.steps.len() == 1 { "" } else { "s" });
        text(ui, pos2(r.left() + 42.0, r.top() + 38.0), Align2::LEFT_CENTER, &if tour.description.is_empty() { detail } else { format!("{detail} · {}", tour.description) }, regular(12.0), MUTED);
        let bin = icon_button(ui, pos2(r.right() - 24.0, r.center().y), TRASH, Id::new(("walk-delete", tour.id)), "Delete walkthrough");
        if bin.clicked() { remove = Some(index); } else if resp.clicked() { open(ui.ctx(), tour.clone(), true); }
        y = r.bottom() + 8.0;
    }
    if let Some(index) = remove {
        all.remove(index);
        app.project.scope().settings.insert("walk.tours".into(), serde_json::to_string(&all).unwrap());
    }
}

// ------------------------------------------------------------------------------------------------ the editor

fn editor(app: &mut FlowApp, ui: &mut Ui, inner: Rect) {
    let Some(mut d) = ui.ctx().data(|data| data.get_temp::<Draft>(draft_id())) else { return };
    let x = inner.left() + crate::app_details::INSET;
    let lx_end = inner.left() + 716.0;
    let px = inner.left() + 740.0;
    let issues = issues(&app.project, &d.tour);
    let top = inner.top();
    // Breadcrumb: « ⇄ Walkthroughs › Name » and Add walkthrough.
    let crumb = Rect::from_min_size(pos2(x, top + 30.0), vec2(139.0, 30.0));
    let cr = ui.interact(crumb, Id::new("walk-crumb"), Sense::click());
    ui.painter().rect(crumb, 6.0, if cr.hovered() { HOVER } else { PAGE }, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside);
    glyph(ui, pos2(crumb.left() + 23.0, crumb.center().y), SWAP, 13.0, BRIGHT);
    text(ui, pos2(crumb.left() + 38.0, crumb.center().y), Align2::LEFT_CENTER, "Walkthroughs", semibold(BODY), BRIGHT);
    glyph(ui, pos2(crumb.right() + 15.0, crumb.center().y), CHEVRON_RIGHT, 13.0, MUTED);
    let name = if d.tour.name.is_empty() { "Walkthrough".to_string() } else { d.tour.name.clone() };
    let crumb_name = Rect::from_min_max(pos2(crumb.right() + 26.0, crumb.top()), pos2(inner.right() - 160.0, crumb.bottom()));
    let g = ui.fonts_mut(|f| f.layout_no_wrap(name.clone(), semibold(BODY), BRIGHT));
    let shown = if g.size().x > crumb_name.width() {
        let mut s = name.clone();
        while !s.is_empty() && ui.fonts_mut(|f| f.layout_no_wrap(format!("{s}..."), semibold(BODY), BRIGHT)).size().x > crumb_name.width() { s.pop(); }
        format!("{s}...")
    } else { name.clone() };
    text(ui, pos2(crumb_name.left(), crumb.center().y), Align2::LEFT_CENTER, &shown, semibold(BODY), BRIGHT);
    let ok = issues.is_empty() && !d.tour.steps.is_empty();
    let add_label = if d.existing { "Save walkthrough" } else { "Add walkthrough" };
    let add_r = Rect::from_min_max(pos2(inner.right() - 167.0, crumb.top()), pos2(inner.right() - 30.0, crumb.bottom()));
    let mut save = false;
    if button(ui, add_r, Id::new("walk-add"), None, add_label, true, !d.tour.steps.is_empty()) {
        if ok { save = true; } else { d.checked = true; toast(ui, HAS_ERRORS); }
    }
    if cr.clicked() { ui.data_mut(|data| data.insert_temp(Id::new("walk-leave"), true)); }
    // Create walkthrough, the issues badge and Start preview.
    text(ui, pos2(x, top + 89.0), Align2::LEFT_CENTER, if d.existing { "Edit walkthrough" } else { "Create walkthrough" }, semibold(14.5), BRIGHT);
    text(ui, pos2(x, top + 115.0), Align2::LEFT_CENTER, "Add the walkthrough name, description, and steps below.", regular(BODY), MUTED);
    let sp = Rect::from_min_max(pos2(lx_end - 137.0, top + 75.0), pos2(lx_end, top + 104.0));
    if button(ui, sp, Id::new("walk-start"), Some(PLAY), "Start preview", false, true) {
        if ok { d.playing = Some(0); d.picking = None; } else { d.checked = true; toast(ui, HAS_ERRORS); }
    }
    if !issues.is_empty() {
        let label = format!("{} issue{}", issues.len(), if issues.len() == 1 { "" } else { "s" });
        let w = ui.fonts_mut(|f| f.layout_no_wrap(label.clone(), regular(BODY), RED)).size().x + 42.0;
        let badge = Rect::from_min_max(pos2(sp.left() - 8.0 - w, sp.top()), pos2(sp.left() - 8.0, sp.bottom()));
        let br = ui.interact(badge, Id::new("walk-issues"), Sense::click());
        ui.painter().rect_filled(badge, 6.0, Color32::from_rgb(0x2E, 0x1E, 0x1F));
        glyph(ui, pos2(badge.left() + 17.0, badge.center().y), ALERT, 13.0, Color32::from_rgb(0xE3, 0x5D, 0x4F));
        text(ui, pos2(badge.left() + 31.0, badge.center().y), Align2::LEFT_CENTER, &label, regular(BODY), Color32::from_rgb(0xE3, 0x5D, 0x4F));
        let pid = Id::new("walk-issues-open");
        if br.clicked() { ui.data_mut(|data| { let o = data.get_temp::<bool>(pid).unwrap_or(false); data.insert_temp(pid, !o); }); }
        if !ui.data(|data| data.get_temp::<bool>(pid).unwrap_or(false)) { tip(ui, &br, &issues[0]); }
        if ui.data(|data| data.get_temp::<bool>(pid).unwrap_or(false)) && !issues_popup(ui, badge, &issues) { ui.data_mut(|data| data.remove::<bool>(pid)); }
    }
    // Name, Description, Page.
    text(ui, pos2(x, top + 150.0), Align2::LEFT_CENTER, "Name", regular(BODY), MUTED);
    let name_g = wrapped(ui, if d.tour.name.is_empty() { " " } else { &d.tour.name }, regular(BODY), BRIGHT, 316.0);
    let name_h = (name_g.size().y + 14.0).max(30.0);
    let name_r = Rect::from_min_size(pos2(x, top + 164.0), vec2(336.0, name_h));
    multiline(ui, Id::new("walk-name"), name_r, &mut d.tour.name, "Add walkthrough name...", false);
    let dx = x + 352.0;
    text(ui, pos2(dx, top + 150.0), Align2::LEFT_CENTER, "Description", regular(BODY), MUTED);
    multiline(ui, Id::new("walk-description"), Rect::from_min_size(pos2(dx, top + 164.0), vec2(lx_end - dx, 91.0)), &mut d.tour.description, "Add walkthrough description...", true);
    let py = name_r.bottom() + 16.0;
    text(ui, pos2(x, py), Align2::LEFT_CENTER, "Page", regular(BODY), MUTED);
    let pages: Vec<String> = app.project.pages.iter().map(|p| p.name.clone()).collect();
    let page_name = app.project.page(d.tour.page).map(|p| p.name.clone()).unwrap_or_default();
    let pr = Rect::from_min_size(pos2(x, py + 14.0), vec2(336.0, 30.0));
    if let Some(chosen) = page_dropdown(ui, Id::new("walk-page"), pr, &page_name, &pages) {
        if let Some(p) = app.project.pages.iter().find(|p| p.name == chosen) {
            if p.id != d.tour.page { d.tour.page = p.id; for s in &mut d.tour.steps { s.target = 0; } d.picking = None; }
        }
    }
    // The rule, then Walkthrough steps.
    let rule_y = (pr.bottom().max(top + 255.0)) + 14.0;
    ui.painter().hline(inner.left()..=lx_end + 12.0, rule_y, Stroke::new(1.0, Color32::from_rgb(0x1B, 0x1E, 0x22)));
    let sy = rule_y + 28.0;
    text(ui, pos2(x, sy), Align2::LEFT_CENTER, "Walkthrough steps", semibold(14.5), BRIGHT);
    text(ui, pos2(x, sy + 26.0), Align2::LEFT_CENTER, "Define the walkthrough steps to show on the current page.", regular(BODY), MUTED);
    if !d.tour.steps.is_empty() {
        let all_collapsed = d.tour.steps.iter().all(|s| d.collapsed.contains(&s.id));
        let label = if all_collapsed { "Expand all" } else { "Collapse all" };
        let tw = ui.fonts_mut(|f| f.layout_no_wrap(label.into(), regular(BODY), BRIGHT)).size().x;
        let r = Rect::from_min_max(pos2(lx_end - 30.0 - tw - 22.0, sy - 14.0), pos2(lx_end - 14.0, sy + 14.0));
        let resp = ui.interact(r, Id::new("walk-collapse"), Sense::click());
        if resp.hovered() { ui.painter().rect_filled(r, 6.0, HOVER); }
        glyph(ui, pos2(r.left() + 12.0, sy), COLLAPSE, 13.0, BRIGHT);
        text(ui, pos2(r.left() + 25.0, sy), Align2::LEFT_CENTER, label, regular(BODY), BRIGHT);
        if resp.clicked() {
            if all_collapsed { d.collapsed.clear(); } else { d.collapsed = d.tour.steps.iter().map(|s| s.id).collect(); }
        }
    }
    // The steps, in a list that scrolls under the header.
    let list_top = sy + 53.0;
    let list_rect = Rect::from_min_max(pos2(inner.left(), list_top), pos2(lx_end + 12.0, inner.bottom()));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(list_rect).layout(egui::Layout::top_down(egui::Align::Min)));
    child.set_clip_rect(list_rect.intersect(inner));
    egui::ScrollArea::vertical().id_salt("walk-steps").auto_shrink([false, false]).show(&mut child, |ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        steps(app, ui, &mut d, x, lx_end);
    });
    // The preview column.
    preview(app, ui, &mut d, Rect::from_min_max(pos2(px, top), pos2(inner.right() - 29.0, inner.bottom())));
    draw_toast(ui, inner);
    // Leaving: the confirmation.
    if ui.data(|data| data.get_temp::<bool>(Id::new("walk-leave")).unwrap_or(false)) {
        match confirm(ui, Id::new("walk-leave-dialog"), LEAVE, None) {
            Some(true) => { ui.data_mut(|data| data.remove::<bool>(Id::new("walk-leave"))); close(ui.ctx()); return; }
            Some(false) => ui.data_mut(|data| data.remove::<bool>(Id::new("walk-leave"))),
            None => {}
        }
    }
    if save {
        let mut all = tours(&app.project);
        match all.iter_mut().find(|t| t.id == d.tour.id) { Some(t) => *t = d.tour.clone(), None => all.push(d.tour.clone()) }
        app.project.scope().settings.insert("walk.tours".into(), serde_json::to_string(&all).unwrap());
        close(ui.ctx());
        return;
    }
    ui.ctx().data_mut(|data| data.insert_temp(draft_id(), d));
}

/// A text field that grows with its lines (Name) or a fixed text area (Description).
fn multiline(ui: &mut Ui, id: Id, r: Rect, value: &mut String, hint: &str, area: bool) {
    let focused = ui.memory(|m| m.has_focus(id));
    frame(ui, r, focused, false);
    if focused { ui.painter().rect_stroke(r.shrink(1.0), 5.0, Stroke::new(1.0, FOCUS.gamma_multiply(0.45)), StrokeKind::Inside); }
    let inner = Rect::from_min_max(r.min + vec2(10.0, if area { 8.0 } else { 7.0 }), r.max - vec2(10.0, 6.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::top_down(egui::Align::Min)));
    child.add_sized(inner.size(), egui::TextEdit::multiline(value).id(id).frame(false).font(regular(BODY)).text_color(BRIGHT)
        .hint_text(egui::RichText::new(hint).font(regular(BODY)).color(MUTED)).margin(egui::Margin::ZERO).desired_rows(1));
    if !area { value.retain(|c| c != '\n'); }
}

/// The page list (with the page glyph).
fn page_dropdown(ui: &mut Ui, id: Id, r: Rect, value: &str, pages: &[String]) -> Option<String> {
    let picked = dropdown(ui, id, r, value, "", pages, Some((' ', MUTED)));
    // The page glyph over the dropdown's text start.
    let cover = Rect::from_min_size(r.min + vec2(1.0, 1.0), vec2(30.0, r.height() - 2.0));
    let _ = cover;
    crate::nav_bar_settings::page_glyph(ui, pos2(r.left() + 17.0, r.center().y), MUTED);
    picked
}

/// The Issues pop-up under the badge: « Issues N », Warnings / Errors and the errors. Returns whether it stays open.
fn issues_popup(ui: &mut Ui, badge: Rect, issues: &[String]) -> bool {
    let mut keep = true;
    let h = 116.0 + 52.0 * issues.len().saturating_sub(1) as f32 + 4.0;
    let pos = pos2(badge.left() - 314.0, badge.top() + 48.0);
    let area = egui::Area::new(Id::new("walk-issues-pop")).order(egui::Order::Foreground).fixed_pos(pos).show(ui.ctx(), |ui| {
        let (r, _) = ui.allocate_exact_size(vec2(398.0, h + 20.0), Sense::hover());
        ui.painter().rect(r, 8.0, POPUP, Stroke::new(1.0, POPUP_BORDER), StrokeKind::Inside);
        let t = text(ui, pos2(r.left() + 16.0, r.top() + 23.0), Align2::LEFT_CENTER, "Issues", semibold(BODY), BRIGHT);
        text(ui, pos2(t.right() + 8.0, r.top() + 23.0), Align2::LEFT_CENTER, &issues.len().to_string(), regular(12.0), MUTED);
        if icon_button(ui, pos2(r.right() - 24.0, r.top() + 23.0), CLOSE, Id::new("walk-issues-x"), "").clicked() { keep = false; }
        let tabs = Rect::from_min_size(r.min + vec2(16.0, 48.0), vec2(374.0, 32.0));
        ui.painter().rect_filled(tabs, 6.0, TRACK);
        let half = Rect::from_min_size(pos2(tabs.center().x, tabs.top() + 2.0), vec2(tabs.width() / 2.0 - 2.0, 28.0));
        ui.painter().rect_filled(half, 5.0, PAGE);
        text(ui, pos2(tabs.left() + tabs.width() / 4.0, tabs.center().y), Align2::CENTER_CENTER, "Warnings  0", regular(BODY), MUTED);
        text(ui, pos2(tabs.left() + tabs.width() * 0.75, tabs.center().y), Align2::CENTER_CENTER, &format!("Errors  {}", issues.len()), regular(BODY), BRIGHT);
        ui.painter().hline(r.x_range(), r.top() + 96.0, Stroke::new(1.0, POPUP_BORDER));
        for (i, e) in issues.iter().enumerate() {
            let y = r.top() + 115.0 + 52.0 * i as f32;
            glyph(ui, pos2(r.left() + 24.0, y), ALERT, 12.0, Color32::from_rgb(0xE3, 0x5D, 0x4F));
            text(ui, pos2(r.left() + 38.0, y), Align2::LEFT_CENTER, "Project Walkthroughs", regular(BODY), BRIGHT);
            text(ui, pos2(r.left() + 38.0, y + 20.0), Align2::LEFT_CENTER, e, regular(12.0), MUTED);
        }
    });
    let pointer = ui.input(|i| i.pointer.interact_pos());
    if ui.input(|i| i.key_pressed(egui::Key::Escape)) || (ui.input(|i| i.pointer.any_pressed()) && pointer.is_some_and(|p| !area.response.rect.contains(p) && !badge.contains(p))) { keep = false; }
    keep
}

/// A centred confirmation with No / Yes (or Cancel / Yes): Some(true) for Yes.
fn confirm(ui: &mut Ui, id: Id, message: &str, cancel: Option<&str>) -> Option<bool> {
    let screen = ui.ctx().content_rect();
    let mut answer = None;
    egui::Area::new(id.with("dim")).order(egui::Order::Tooltip).fixed_pos(screen.min).show(ui.ctx(), |ui| {
        let (r, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
        ui.painter().rect_filled(r, 0.0, Color32::from_black_alpha(150));
        if resp.clicked() { answer = Some(false); }
    });
    egui::Area::new(id.with("box")).order(egui::Order::Debug).fixed_pos(pos2(screen.center().x - 200.0, screen.center().y - 73.0)).show(ui.ctx(), |ui| {
        let (r, _) = ui.allocate_exact_size(vec2(400.0, 144.0), Sense::click());
        ui.painter().rect(r, 10.0, POPUP, Stroke::new(1.0, POPUP_BORDER), StrokeKind::Inside);
        let g = wrapped(ui, message, semibold(BODY), BRIGHT, 345.0);
        ui.painter().galley(r.min + vec2(24.0, 22.0), g, BRIGHT);
        let yes = Rect::from_min_size(pos2(r.right() - 64.0, r.bottom() - 48.0), vec2(52.0, 30.0));
        let no_w = if cancel.is_some() { 70.0 } else { 40.0 };
        let no = Rect::from_min_size(pos2(yes.left() - 8.0 - no_w, yes.top()), vec2(no_w, 30.0));
        let nr = ui.interact(no, id.with("no"), Sense::click());
        ui.painter().rect(no, 6.0, if nr.hovered() { HOVER } else { POPUP }, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside);
        text(ui, no.center(), Align2::CENTER_CENTER, cancel.unwrap_or("No"), regular(BODY), BRIGHT);
        let yr = ui.interact(yes, id.with("yes"), Sense::click());
        ui.painter().rect_filled(yes, 6.0, if yr.hovered() { Color32::from_rgb(0xE0, 0x4E, 0x3A) } else { Color32::from_rgb(0xCF, 0x45, 0x33) });
        text(ui, yes.center(), Align2::CENTER_CENTER, "Yes", semibold(BODY), Color32::WHITE);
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
        // The grip.
        let grip = Rect::from_center_size(pos2(x + 19.0, header.center().y), vec2(12.0, 20.0));
        let gr = ui.interact(grip, Id::new(("walk-grip", id)), Sense::drag());
        glyph(ui, grip.center(), GRIP, 12.0, MUTED);
        if gr.dragged() {
            if let Some(p) = ui.input(|inp| inp.pointer.interact_pos()) { if p.y < header.top() && i > 0 { moved = Some((i, i - 1)); } else if p.y > header.bottom() && i + 1 < count { moved = Some((i, i + 1)); } }
        }
        // The step chip: its name (or « Step N »), red with ⚠ when in error.
        let step = &mut d.tour.steps[i];
        let label = if step.title.trim().is_empty() { format!("Step {}", i + 1) } else { step.title.clone() };
        let lw = ui.fonts_mut(|f| f.layout_no_wrap(label.clone(), semibold(BODY), BRIGHT)).size().x;
        let chip = Rect::from_min_size(pos2(x + 35.0, header.top() + 12.0), vec2((lw + 47.0).max(107.0), 30.0));
        let chr = ui.interact(chip, Id::new(("walk-chip", id)), Sense::click());
        let (fill, fg) = if error { (Color32::from_rgb(0x3A, 0x1F, 0x1F), Color32::from_rgb(0xE3, 0x5D, 0x4F)) } else { (Color32::from_rgb(0x23, 0x27, 0x2E), BRIGHT) };
        ui.painter().rect_filled(chip, 6.0, if chr.hovered() && !error { Color32::from_rgb(0x2A, 0x2F, 0x36) } else { fill });
        glyph(ui, pos2(chip.left() + 18.0, chip.center().y), if error { crate::general_controls::WARNING } else { FOOTPRINTS }, 13.0, fg);
        text(ui, pos2(chip.left() + 34.0, chip.center().y), Align2::LEFT_CENTER, &label, semibold(BODY), fg);
        if step.disabled { text(ui, pos2(chip.right() + 6.0, chip.top() - 2.0), Align2::LEFT_BOTTOM, "", regular(10.0), MUTED); }
        let pop = Id::new(("walk-step-pop", id));
        if chr.clicked() { ui.data_mut(|data| { let o = data.get_temp::<bool>(pop).unwrap_or(false); data.insert_temp(pop, !o); }); }
        let pop_open = ui.data(|data| data.get_temp::<bool>(pop).unwrap_or(false));
        if !pop_open { crate::general_controls::tip_at(ui, &chr, TIP_STEP_CHIP, false); }
        // The target widget.
        let wf = Rect::from_min_size(pos2(x + 155.0, chip.top()), vec2(339.0, 30.0));
        let wr = ui.interact(wf, Id::new(("walk-widget", id)), Sense::click());
        frame(ui, wf, false, wr.hovered());
        let target = page.as_ref().and_then(|pg| target_name(pg, step.target).map(|n| (pg.name.clone(), n)));
        match &target {
            Some((pname, wname)) => {
                crate::nav_bar_settings::page_glyph(ui, pos2(wf.left() + 17.0, wf.center().y), MUTED);
                let t = text(ui, pos2(wf.left() + 31.0, wf.center().y), Align2::LEFT_CENTER, pname, regular(BODY), MUTED);
                text(ui, pos2(t.right() + 6.0, wf.center().y), Align2::LEFT_CENTER, wname, semibold(BODY), BRIGHT);
            }
            None => {
                let t = text(ui, pos2(wf.left() + 12.0, wf.center().y), Align2::LEFT_CENTER, "Widget", regular(BODY), MUTED);
                text(ui, pos2(t.right() + 6.0, wf.center().y), Align2::LEFT_CENTER, "Unset", semibold(BODY), BRIGHT);
            }
        }
        glyph(ui, pos2(wf.right() - 18.0, wf.center().y), TARGET, 13.0, MUTED);
        if wr.clicked() { d.picking = Some((i, (step.target != 0).then_some(step.target))); d.playing = None; }
        // The bin and the chevron.
        let bin = icon_button(ui, pos2(header.right() - 51.0, header.center().y - 2.0), TRASH, Id::new(("walk-bin", id)), "Delete walkthrough step");
        if bin.clicked() { ui.data_mut(|data| data.insert_temp(Id::new("walk-delete-step"), id)); }
        let chev = Rect::from_center_size(pos2(header.right() - 23.0, header.center().y - 2.0), vec2(20.0, 20.0));
        let chev_r = ui.interact(chev, Id::new(("walk-chev", id)), Sense::click());
        glyph(ui, chev.center(), if collapsed { CHEVRON_RIGHT } else { CHEVRON_DOWN }, 13.0, MUTED);
        if chev_r.clicked() { if collapsed { d.collapsed.remove(&id); } else { d.collapsed.insert(id); } }
        let mut bottom = header.bottom() - 4.0;
        if !collapsed {
            let cx = x + 35.0;
            let y0 = header.bottom();
            text(ui, pos2(cx, y0 + 7.0), Align2::LEFT_CENTER, "Content", regular(BODY), MUTED);
            let names: Vec<String> = components.iter().map(|c| c.1.clone()).collect();
            let current = components.iter().find(|c| c.0 == step.content).map(|c| c.1.clone()).unwrap_or_default();
            let cf = Rect::from_min_size(pos2(cx, y0 + 20.0), vec2(257.0, 30.0));
            if let Some(n) = list_or_empty(ui, Id::new(("walk-content", id)), cf, &current, "Select a component", &names) {
                if let Some(c) = components.iter().find(|c| c.1 == n) { step.content = c.0; }
            }
            let gem = Rect::from_min_size(pos2(cf.right() + 15.0, cf.top()), vec2(32.0, 30.0));
            let gr = ui.interact(gem, Id::new(("walk-gem", id)), Sense::click());
            ui.painter().rect(gem, 6.0, if gr.hovered() { HOVER } else { PAGE }, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside);
            glyph(ui, gem.center(), GEM, 13.0, BRIGHT);
            tip(ui, &gr, "Create new component");
            if gr.clicked() {
                // Leaves the settings for the page editor's New Component dialog; the draft stays.
                app.left = LeftTab::Pages;
                // The template gallery on its Component tab (New Page / New Component / Flows).
                app.new_page = Some(crate::app::NewPageDialog { name: String::new(), template: 0, component: true, description: String::new(), templates: true, item: None });
            }
            text(ui, pos2(cx, y0 + 74.0), Align2::LEFT_CENTER, "Content Alignment", regular(BODY), MUTED);
            let al: Vec<String> = CONTENT_ALIGNMENTS.iter().map(|s| s.to_string()).collect();
            let shown = step.placement.to_lowercase();
            if let Some(v) = dropdown(ui, Id::new(("walk-align", id)), Rect::from_min_size(pos2(cx, y0 + 87.0), vec2(257.0, 30.0)), &shown, "Select content alignment", &al, None) {
                let mut c = v.chars();
                step.placement = c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default();
            }
            let fx = cx + 272.0;
            text(ui, pos2(fx, y0 + 74.0), Align2::LEFT_CENTER, "Focus Shape", regular(BODY), MUTED);
            let track = Rect::from_min_size(pos2(fx, y0 + 87.0), vec2(240.0, 30.0));
            ui.painter().rect_filled(track, 6.0, TRACK);
            for (k, (shape, g)) in [("Circle", '\u{e07a}'), ("Rectangle", '\u{e167}')].into_iter().enumerate() {
                let cell = Rect::from_min_size(pos2(track.left() + 2.0 + 118.0 * k as f32, track.top() + 2.0), vec2(118.0, 26.0));
                let r = ui.interact(cell, Id::new(("walk-shape", id, k)), Sense::click());
                let on = step.shape == shape;
                if on { ui.painter().rect(cell, 5.0, PAGE, Stroke::new(1.0, Color32::from_rgb(0x1C, 0x1F, 0x24)), StrokeKind::Inside); }
                let gc = if on { BRIGHT } else { MUTED };
                let _ = g;
                if k == 0 { ui.painter().circle_stroke(pos2(cell.left() + 16.0, cell.center().y), 6.5, Stroke::new(1.4, gc)); }
                else { ui.painter().rect_stroke(Rect::from_center_size(pos2(cell.left() + 16.0, cell.center().y), vec2(15.0, 11.0)), 1.5, Stroke::new(1.4, gc), StrokeKind::Middle); }
                text(ui, pos2(cell.left() + 74.0, cell.center().y), Align2::CENTER_CENTER, shape, if on { semibold(BODY) } else { regular(BODY) }, if on { BRIGHT } else { MUTED });
                if r.clicked() { step.shape = shape.into(); }
            }
            text(ui, pos2(cx, y0 + 141.0), Align2::LEFT_CENTER, "Overlay Color", regular(BODY), MUTED);
            let key = format!("walk.draft.overlay.{id}");
            app.project.scope().settings.insert(key.clone(), step.overlay.clone());
            // The pop-up opens right of the steps (the original's place for it here).
            color_field_at(app, ui, &key, Rect::from_min_size(pos2(cx, y0 + 154.0), vec2(131.0, 30.0)), "", "Unset", true, lx_end + 23.0 + 288.0);
            let step = &mut d.tour.steps[i];
            step.overlay = app.project.scope().settings.remove(&key).unwrap_or_default();
            text(ui, pos2(cx + 144.0, y0 + 141.0), Align2::LEFT_CENTER, "Skip Alignment", regular(BODY), MUTED);
            let skip: Vec<String> = SKIP_ALIGNMENTS.iter().map(|s| s.to_string()).collect();
            if let Some(v) = dropdown(ui, Id::new(("walk-skip", id)), Rect::from_min_size(pos2(cx + 144.0, y0 + 154.0), vec2(259.0, 30.0)), &step.skip_alignment, "", &skip, None) {
                step.skip_alignment = v;
            }
            bottom = y0 + 199.0;
        }
        let card = Rect::from_min_max(header.min, pos2(header.right(), bottom));
        ui.painter().rect_stroke(card, 8.0, Stroke::new(1.0, CARD_BORDER), StrokeKind::Inside);
        // The name and description pop-up under the chip.
        if pop_open {
            let keep = step_popup(ui, &mut d.tour.steps[i], chip);
            if !keep { ui.data_mut(|data| data.remove::<bool>(pop)); }
        }
        ui.allocate_rect(Rect::from_min_max(pos2(x, top), pos2(x + 10.0, card.bottom() + 16.0)), Sense::hover());
    }
    if let Some((from, to)) = moved { d.tour.steps.swap(from, to); d.picking = None; }
    // Delete a step: its confirmation.
    if let Some(sid) = ui.data(|data| data.get_temp::<u64>(Id::new("walk-delete-step"))) {
        match confirm(ui, Id::new("walk-delete-dialog"), DELETE_STEP, Some("Cancel")) {
            Some(true) => { d.tour.steps.retain(|s| s.id != sid); d.picking = None; ui.data_mut(|data| data.remove::<u64>(Id::new("walk-delete-step"))); }
            Some(false) => ui.data_mut(|data| data.remove::<u64>(Id::new("walk-delete-step"))),
            None => {}
        }
    }
    let r = Rect::from_min_size(pos2(x, ui.cursor().top()), vec2(109.0, 30.0));
    if button(ui, r, Id::new("walk-add-step"), Some(PLUS), "Add step", false, true) {
        d.tour.steps.push(TourStep::default());
    }
    ui.allocate_rect(Rect::from_min_max(r.min, r.max + vec2(0.0, 24.0)), Sense::hover());
    remove = remove.or(None::<usize>);
    let _ = remove;
}

/// A component list: the components, or « No matches » when there are none.
fn list_or_empty(ui: &mut Ui, id: Id, r: Rect, value: &str, hint: &str, items: &[String]) -> Option<String> {
    if !items.is_empty() { return dropdown(ui, id, r, value, hint, items, None); }
    let resp = ui.interact(r, id, Sense::click());
    let open_id = id.with("open");
    let mut open = ui.data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));
    frame(ui, r, false, resp.hovered() || open);
    text(ui, pos2(r.left() + 12.0, r.center().y), Align2::LEFT_CENTER, hint, regular(BODY), MUTED);
    glyph(ui, pos2(r.right() - 16.0, r.center().y), CHEVRON_DOWN, 13.0, MUTED);
    if resp.clicked() { open = !open; }
    if open {
        let list = Rect::from_min_size(pos2(r.left(), r.bottom() + 4.0), vec2(r.width(), 40.0));
        egui::Area::new(id.with("list")).order(egui::Order::Foreground).fixed_pos(list.min).show(ui.ctx(), |ui| {
            let (lr, _) = ui.allocate_exact_size(list.size(), Sense::hover());
            ui.painter().rect(lr, 6.0, POPUP, Stroke::new(1.0, POPUP_BORDER), StrokeKind::Inside);
            text(ui, pos2(lr.left() + 12.0, lr.center().y), Align2::LEFT_CENTER, "No matches", regular(BODY), MUTED);
        });
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) || (ui.input(|i| i.pointer.any_pressed()) && !resp.hovered()) { open = false; }
    }
    ui.data_mut(|d| d.insert_temp(open_id, open));
    None
}

/// Step Name, Description and Disabled, under the step's chip. Returns whether it stays open.
fn step_popup(ui: &mut Ui, step: &mut TourStep, chip: Rect) -> bool {
    let id = Id::new(("walk-step-popup", step.id));
    let pos = pos2(chip.left() + 3.0, chip.bottom() + 2.0);
    let mut keep = true;
    let area = egui::Area::new(id).order(egui::Order::Foreground).fixed_pos(pos).show(ui.ctx(), |ui| {
        let (r, _) = ui.allocate_exact_size(vec2(358.0, 266.0), Sense::click());
        ui.painter().rect(r, 8.0, POPUP, Stroke::new(1.0, POPUP_BORDER), StrokeKind::Inside);
        text(ui, pos2(r.left() + 12.0, r.top() + 21.0), Align2::LEFT_CENTER, "Step Name", regular(BODY), MUTED);
        let nf = Rect::from_min_size(r.min + vec2(12.0, 35.0), vec2(334.0, 30.0));
        let nid = id.with("name");
        frame(ui, nf, ui.memory(|m| m.has_focus(nid)), false);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(nf.shrink2(vec2(10.0, 1.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
        let resp = child.add_sized(nf.shrink2(vec2(10.0, 1.0)).size(), egui::TextEdit::singleline(&mut step.title).id(nid).frame(false).font(regular(BODY)).text_color(BRIGHT).margin(egui::Margin::ZERO).vertical_align(egui::Align::Center));
        let _ = resp;
        text(ui, pos2(r.left() + 12.0, r.top() + 88.0), Align2::LEFT_CENTER, "Description", regular(BODY), MUTED);
        let df = Rect::from_min_size(r.min + vec2(12.0, 102.0), vec2(334.0, 107.0));
        frame(ui, df, false, false);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(df.shrink(8.0)).layout(egui::Layout::top_down(egui::Align::Min)));
        child.add_sized(df.shrink(8.0).size(), egui::TextEdit::multiline(&mut step.description).id(id.with("desc")).frame(false).font(regular(BODY)).text_color(BRIGHT).margin(egui::Margin::ZERO));
        text(ui, pos2(r.left() + 12.0, r.top() + 238.0), Align2::LEFT_CENTER, "Disabled", regular(BODY), MUTED);
        if crate::nav_bar_settings::switch(ui, id.with("disabled"), pos2(r.right() - 28.0, r.top() + 238.0), step.disabled) { step.disabled = !step.disabled; }
    });
    let pointer = ui.input(|i| i.pointer.interact_pos());
    if ui.input(|i| i.key_pressed(egui::Key::Escape)) || (ui.input(|i| i.pointer.any_pressed()) && pointer.is_some_and(|p| !area.response.rect.contains(p) && !chip.contains(p))) { keep = false; }
    if !keep { ui.data_mut(|d| d.remove::<bool>(id.with("first"))); }
    keep
}

// ------------------------------------------------------------------------------------------------ the preview

fn preview(app: &mut FlowApp, ui: &mut Ui, d: &mut Draft, col: Rect) {
    let picking = d.picking.is_some();
    let title = if picking { "Selecting target" } else { "Preview" };
    let t = text(ui, pos2(col.left() + 9.0, col.top() + 89.0), Align2::LEFT_CENTER, title, semibold(14.5), BRIGHT);
    let info = Rect::from_center_size(pos2(t.right() + 10.0, col.top() + 89.0), vec2(14.0, 14.0));
    glyph(ui, info.center(), INFO, 12.0, MUTED);
    let ir = ui.interact(info.expand(2.0), Id::new("walk-preview-info"), Sense::hover());
    tip(ui, &ir, if picking { TIP_SELECTING } else { TIP_PREVIEW });
    let mut frame_top = col.top() + 110.0;
    if picking {
        let confirm_r = Rect::from_min_size(pos2(col.right() - 90.0, col.top() + 118.0), vec2(80.0, 30.0));
        let cancel_r = Rect::from_min_size(pos2(confirm_r.left() - 84.0, confirm_r.top()), vec2(75.0, 30.0));
        if button(ui, cancel_r, Id::new("walk-pick-cancel"), None, "Cancel", false, true) { d.picking = None; }
        let target = d.picking.and_then(|p| p.1);
        if button(ui, confirm_r, Id::new("walk-pick-confirm"), None, "Confirm", true, true) {
            if let (Some((i, _)), Some(t)) = (d.picking, target) { if let Some(s) = d.tour.steps.get_mut(i) { s.target = t; } }
            d.picking = None;
        }
        frame_top = col.top() + 162.0;
    }
    let card = Rect::from_min_max(pos2(col.left() + 10.0, frame_top), pos2(col.right(), col.bottom() - 10.0));
    ui.painter().rect(card, 10.0, Color32::from_rgb(0x13, 0x15, 0x17), Stroke::new(1.0, CARD_BORDER), StrokeKind::Inside);
    // The toolbar: zoom, device, rotation, dark mode.
    let ty = card.top() + 23.0;
    let zoom_pill = Rect::from_min_size(pos2(card.left() + 8.0, ty - 15.0), vec2(137.0, 30.0));
    ui.painter().rect(zoom_pill, 15.0, PAGE, Stroke::new(1.0, CARD_BORDER), StrokeKind::Inside);
    let zoom = d.zoom;
    let mut set_zoom = None;
    for (k, (cx, label, tipname)) in [(16.0, "−", "Zoom out"), (51.0, "Fit", "Fit to preview"), (88.0, "+", "Zoom in")].into_iter().enumerate() {
        let r = Rect::from_center_size(pos2(zoom_pill.left() + cx, ty), vec2(30.0, 26.0));
        let resp = ui.interact(r, Id::new(("walk-zoom", k)), Sense::click());
        if resp.hovered() { ui.painter().rect_filled(r, 6.0, HOVER); }
        if k == 0 { glyph(ui, r.center(), MINUS, 13.0, BRIGHT); } else if k == 2 { glyph(ui, r.center(), PLUS, 13.0, BRIGHT); } else { text(ui, r.center(), Align2::CENTER_CENTER, label, regular(BODY), BRIGHT); }
        tip(ui, &resp, tipname);
        if resp.clicked() { set_zoom = Some(match k { 0 => Some((zoom.unwrap_or(1.0) - 0.1).max(0.2)), 2 => Some((zoom.unwrap_or(1.0) + 0.1).min(3.0)), _ => None }); }
    }
    let fit_r = Rect::from_center_size(pos2(zoom_pill.left() + 121.0, ty), vec2(30.0, 26.0));
    let fr = ui.interact(fit_r, Id::new("walk-zoom-follow"), Sense::click());
    glyph(ui, fit_r.center() - vec2(0.0, 2.0), FIT, 13.0, BRIGHT);
    ui.painter().circle_filled(pos2(fit_r.center().x, fit_r.center().y + 8.0), 1.6, Color32::from_rgb(0xAD, 0xA5, 0xFB));
    tip(ui, &fr, "Zoom follows the device. Click to stop.");
    if let Some(z) = set_zoom { d.zoom = z; }
    let rot = Rect::from_center_size(pos2(card.right() - 70.0, ty), vec2(32.0, 30.0));
    let dark = Rect::from_center_size(pos2(card.right() - 23.0, ty), vec2(32.0, 30.0));
    let device_pill = Rect::from_min_max(pos2(rot.left() - 132.0, ty - 15.0), pos2(rot.left(), ty + 15.0));
    ui.painter().rect(Rect::from_min_max(device_pill.min, rot.max), 15.0, PAGE, Stroke::new(1.0, CARD_BORDER), StrokeKind::Inside);
    ui.painter().vline(rot.left(), (ty - 15.0)..=(ty + 15.0), Stroke::new(1.0, CARD_BORDER));
    let (saved_device, saved_custom) = (app.canvas.device, app.canvas.custom_device);
    app.canvas.device = d.device;
    app.canvas.custom_device = d.custom;
    let dev = app.canvas.current_device();
    let dr = ui.interact(device_pill, Id::new("walk-device"), Sense::click());
    glyph(ui, pos2(device_pill.left() + 19.0, ty), PHONE, 14.0, BRIGHT);
    let dt = text(ui, pos2(device_pill.left() + 37.0, ty), Align2::LEFT_CENTER, dev.name, regular(BODY), BRIGHT);
    glyph(ui, pos2(dt.right() + 10.0, ty), CHEVRON_DOWN, 12.0, MUTED);
    let toolbar_end = Rect::from_min_max(device_pill.min, pos2(dark.right(), device_pill.bottom()));
    egui::Popup::menu(&dr).anchor(egui::PopupAnchor::ParentRect(toolbar_end)).align(egui::RectAlign::BOTTOM_END).gap(6.0).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| crate::canvas::device_menu(&mut app.canvas, ui));
    // The menu chose for this preview only: the canvas keeps its own device.
    d.device = app.canvas.device;
    d.custom = app.canvas.custom_device;
    app.canvas.device = saved_device;
    app.canvas.custom_device = saved_custom;
    let dev = { let (a, b) = (app.canvas.device, app.canvas.custom_device); app.canvas.device = d.device; app.canvas.custom_device = d.custom; let x = app.canvas.current_device(); app.canvas.device = a; app.canvas.custom_device = b; x };
    let rr = ui.interact(rot, Id::new("walk-rotate"), Sense::click());
    glyph(ui, rot.center(), ROTATE, 14.0, BRIGHT);
    tip(ui, &rr, if d.landscape { "Rotate to portrait" } else { "Rotate to landscape" });
    if rr.clicked() { d.landscape = !d.landscape; }
    ui.painter().circle_stroke(dark.center(), 15.0, Stroke::new(1.0, CARD_BORDER));
    let dkr = ui.interact(dark, Id::new("walk-dark"), Sense::click());
    glyph(ui, dark.center(), if d.dark { SUN } else { MOON }, 14.0, BRIGHT);
    tip(ui, &dkr, if d.dark { "Switch to light mode" } else { "Switch to dark mode" });
    if dkr.clicked() { d.dark = !d.dark; }
    // The page.
    let Some(pg) = app.project.page(d.tour.page) else { return };
    let (mut w, mut h) = (dev.w, dev.h);
    if d.landscape { std::mem::swap(&mut w, &mut h); }
    let area = Rect::from_min_max(pos2(card.left() + 10.0, card.top() + 48.0), pos2(card.right() - 10.0, card.bottom() - 28.0));
    let fit = (area.width() / w).min(area.height() / h);
    let s = d.zoom.unwrap_or(1.0) * fit;
    let screen = if d.landscape { Rect::from_center_size(area.center(), vec2(w, h) * s) } else { Rect::from_min_size(pos2(area.center().x - w * s / 2.0, area.top()), vec2(w, h) * s) };
    let painter = ui.painter().with_clip_rect(area.intersect(screen));
    let runtime = crate::render::Runtime::default();
    painter.rect_filled(screen, 6.0, crate::render::c32(app.project.theme.color("Primary Background", d.dark)));
    let out = crate::screen::draw_screen(&painter, screen, &crate::screen::ScreenArgs {
        chrome: Some(crate::screen::ScreenChrome { frame: false, status_bar: false, safe_area: false }), project: &app.project, root: &pg.root, page: Some(pg), rt: &runtime, dark: d.dark, preview: false,
        time: 0.0, anim_t0: 0.0, s, viewport: vec2(w, h), scroll: 0.0, can_go_back: false, device: &dev,
    });
    ui.painter().rect_stroke(screen, 6.0, Stroke::new(1.0, Color32::from_rgb(0x3A, 0x3F, 0x46)), StrokeKind::Outside);
    // An empty page: the editor's hint in its column.
    if pg.root.children.is_empty() {
        let c = out.body.center();
        let hint = if d.dark { Color32::from_rgb(0x4A, 0x51, 0x58) } else { Color32::from_rgb(0x57, 0x5E, 0x66) };
        let box_r = Rect::from_center_size(c - vec2(0.0, 30.0 * s), vec2(50.0, 50.0) * s);
        painter.rect_stroke(box_r, 8.0 * s, Stroke::new(3.0 * s, hint), StrokeKind::Middle);
        painter.line_segment([box_r.center() - vec2(10.0 * s, 0.0), box_r.center() + vec2(10.0 * s, 0.0)], Stroke::new(3.0 * s, hint));
        painter.line_segment([box_r.center() - vec2(0.0, 10.0 * s), box_r.center() + vec2(0.0, 10.0 * s)], Stroke::new(3.0 * s, hint));
        let mut job = egui::text::LayoutJob::simple("Drag Widgets Into Column".into(), regular(17.0 * s), hint, 150.0 * s);
        job.halign = egui::Align::Center;
        let g = ui.fonts_mut(|f| f.layout_job(job));
        painter.galley(pos2(c.x, c.y + 14.0 * s), g, hint);
    }
    let resp = ui.interact(screen, Id::new("walk-preview-screen"), Sense::click());
    let tag = |ui: &Ui, r: Rect, label: &str| {
        let green = Color32::from_rgb(0x2F, 0x86, 0x6E);
        ui.painter().rect_stroke(r, 2.0, Stroke::new(1.5, green), StrokeKind::Inside);
        let g = ui.fonts_mut(|f| f.layout_no_wrap(label.to_string(), semibold(12.0), Color32::WHITE));
        let lr = Rect::from_min_size(r.min, g.size() + vec2(10.0, 3.0));
        ui.painter().rect_filled(lr, 2.0, green);
        ui.painter().galley(lr.min + vec2(5.0, 1.5), g, Color32::WHITE);
    };
    if let Some((_, chosen)) = &mut d.picking {
        // Hovering a widget outlines it with its name; a click chooses it.
        let pointer = resp.hover_pos();
        // The App Bar's title: the box of its text.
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
        // Playing: the overlay with the target's hole, the content's place, Skip at its corner.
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

fn components_name(p: &crate::model::Project, id: u64) -> String {
    p.components.iter().find(|c| c.id == id).map(|c| c.name.clone()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_step_is_the_originals() {
        let s = TourStep::default();
        assert_eq!((s.title.as_str(), s.placement.as_str(), s.shape.as_str(), s.skip_alignment.as_str(), s.overlay.as_str(), s.disabled), ("", "", "Circle", "Bottom Right", "#000000", false));
    }

    #[test]
    fn the_issues_name_the_first_problem_of_each_step() {
        let mut p = crate::model::project_from_template("Blank", "mytesta");
        let mut tour = Tour { name: String::new(), page: p.initial_page, ..Default::default() };
        assert_eq!(issues(&p, &tour), vec!["Walkthrough name cannot be empty.".to_string()]);
        tour.steps.push(TourStep::default());
        assert_eq!(issues(&p, &tour)[1], "Project walkthrough step 1 has invalid widget selected.");
        let target = p.pages[0].root.children.first().map(|n| n.id).unwrap_or(p.pages[0].root.id);
        let mut text = crate::model::Node::new(crate::model::Kind::Text);
        let tid = text.id;
        if target == p.pages[0].root.id { p.pages[0].root.children.push(std::mem::replace(&mut text, crate::model::Node::new(crate::model::Kind::Text))); }
        tour.steps[0].target = if target == p.pages[0].root.id { tid } else { target };
        tour.name = "Welcome".into();
        assert_eq!(issues(&p, &tour), vec!["Project walkthrough step 1 has no component selected.".to_string()]);
    }
}

/// A project that uses every setting of App Assets, Nav Bar & App Bar and Walkthroughs, for the export checks and
/// `flutter analyze` (FULLAPP_GENERAL_SAMPLE=<file.json> writes it).
#[cfg(test)]
pub fn general_sample(media: &std::path::Path) -> crate::model::Project {
    use crate::model::*;
    let mut p = project_from_template("Blank", "mytesta");
    std::fs::create_dir_all(media).unwrap();
    let image = media.join("test_asset.png");
    image::RgbaImage::from_pixel(64, 64, image::Rgba([0x36, 0x6A, 0xD2, 0xFF])).save(&image).unwrap();
    let source = image.to_string_lossy().into_owned();
    p.assets.push(source.clone());
    for (k, v) in [
        ("assets.splash_image", source.as_str()), ("assets.splash_fit", "Contain"), ("assets.splash_width", "200.0"), ("assets.splash_height_unit", "%"),
        ("assets.splash_height_pct", "40"), ("assets.splash_duration", "1500"), ("assets.splash_color", "Primary"), ("assets.preloading_color", "#FF14181B"),
        ("assets.launcher_icon", source.as_str()), ("assets.adaptive_icon", source.as_str()), ("assets.adaptive_background_type", "Color"),
        ("assets.adaptive_background", "#FFFFFFFF"), ("assets.error_image", source.as_str()),
        ("navbar.style", "Google Nav Bar"), ("navbar.button_margin", "4,2,4,2"), ("navbar.button_padding", "8"), ("navbar.alignment", "Space Evenly"),
        ("navbar.safe_area", "false"), ("navbar.visibility", r#"{"mobile":true,"tablet":true,"tablet_landscape":false,"desktop":false}"#),
        ("appbar.type", "Back Button \u{2192} Left Title"), ("appbar.back_icon", "chevron_left_rounded"), ("appbar.icon_size", "26.0"),
        ("appbar.font_family", "Secondary Family"), ("appbar.title_size", "20.0"), ("appbar.text_style", "Title Large"),
    ] { p.settings.insert(k.into(), v.into()); }
    // Two pages on the nav bar, the second with its own icon size and a different active icon.
    p.show_nav_bar = true;
    let mut second = page_from_template("Blank", "SecondPage");
    crate::settings_visual::apply_app_bar_default(&p, &mut second);
    second.nav_item = Some(crate::nav_bar_settings::new_item());
    second.nav_style.icon_size = Some(26.0);
    second.nav_style.different_active_icon = true;
    second.nav_style.active_icon = "home".into();
    p.pages[0].nav_item = Some(NavItem { label: "Home".into(), icon: "home_outlined".into() });
    let order = vec![p.pages[0].id, second.id];
    p.pages.push(second);
    p.settings.insert("navbar.order".into(), serde_json::to_string(&order).unwrap());
    // A walkthrough on the home page's App Bar title, its content a component, started by a button.
    let component = Component { id: new_id(), name: "TourContent".into(), root: { let mut n = Node::new(Kind::Text); *n.props.text_mut() = "Hello".into(); n } };
    let content = component.id;
    p.components.push(component);
    let mut call = crate::actions::new_call(crate::actions::def("walkthrough").unwrap());
    call.params.insert("action".into(), "Start".into());
    let mut b = Node::new(Kind::Button);
    *b.props.text_mut() = "Tour".into();
    b.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::Do(call)] });
    let button = b.id;
    p.pages[0].root.children.push(b);
    let title = app_bar_title_id(&p.pages[0]);
    let tour = Tour { name: "Welcome Tour".into(), page: p.pages[0].id, steps: vec![
        TourStep { target: title, content, placement: "Bottom".into(), overlay: "#CC000000".into(), skip_alignment: "Top Right".into(), ..Default::default() },
        TourStep { target: button, content, placement: "Top".into(), shape: "Rectangle".into(), disabled: true, ..Default::default() },
    ], ..Default::default() };
    p.settings.insert("walk.tours".into(), serde_json::to_string(&vec![tour]).unwrap());
    p
}

#[cfg(test)]
mod export_tests {
    use super::*;

    #[test]
    fn the_general_settings_reach_the_exported_code() {
        let dir = std::env::temp_dir().join(format!("fullapp-general-sample-{}", std::process::id()));
        let p = general_sample(&dir);
        assert!(issues(&p, &tours(&p)[0]).is_empty(), "{:?}", issues(&p, &tours(&p)[0]));
        let files = crate::codegen::all_files(&p);
        let file = |path: &str| files.iter().find(|f| f.path == path).map(|f| f.text.clone()).unwrap_or_else(|| panic!("{path}"));
        let main = file("lib/main.dart");
        assert!(main.contains("builder: (context, child) => SplashScreen(child: child!),"), "{main}");
        assert!(main.contains("Duration(milliseconds: 1500)") && main.contains("fit: BoxFit.contain"), "{main}");
        assert!(main.contains("MainAxisAlignment.spaceEvenly") && main.contains("EdgeInsets.fromLTRB(4.0, 2.0, 4.0, 2.0)") && main.contains("EdgeInsets.all(8.0)"), "{main}");
        assert!(main.contains("responsiveVisibility(context: context, phone: true, tablet: true, tabletLandscape: false, desktop: false)"), "{main}");
        assert!(!main.contains("SafeArea(top: false, child: Container("), "{main}");
        let home = files.iter().find(|f| f.path.ends_with("home_page.dart") || f.path.contains("home_page/")).map(|f| f.text.clone()).unwrap();
        // The home page existed before: its bar keeps its own back button (none); the new page's follows the App Bar.
        let second = files.iter().find(|f| f.path.contains("second_page")).map(|f| f.text.clone()).unwrap();
        assert!(second.contains("Icons.chevron_left_rounded, size: 26.0") && second.contains("automaticallyImplyLeading: true"), "{second}");
        assert!(home.contains("titleLarge.override(color: const Color(0xFFFFFFFF), fontSize: 20.0, fontFamily: 'Inter')"), "{home}");
        assert!(home.contains(&format!("('{}'), child: Text(", app_bar_title_id(&p.pages[0]))), "{home}");
        let tours_file = file("lib/walkthroughs/walkthroughs.dart");
        assert!(tours_file.contains("TourContent()") && tours_file.contains("alignSkip: Alignment.topRight") && tours_file.contains("color: const Color(0xCC000000)"), "{tours_file}");
        // The disabled step is left out.
        assert_eq!(tours_file.matches("TargetFocus(").count(), 1, "{tours_file}");
        let pubspec = file("pubspec.yaml");
        assert!(pubspec.contains("flutter_launcher_icons:") && pubspec.contains("adaptive_icon_background: \"#FFFFFF\""), "{pubspec}");
        if let Ok(out) = std::env::var("FULLAPP_GENERAL_SAMPLE") { std::fs::write(out, crate::model::project_to_json(&p)).unwrap(); }
    }

    #[test]
    fn a_saved_walkthrough_reads_back() {
        let mut p = crate::model::project_from_template("Blank", "mytesta");
        let tour = Tour { name: "Abcd".into(), page: p.initial_page, steps: vec![TourStep { title: "Etape".into(), disabled: true, shape: "Rectangle".into(), ..Default::default() }], ..Default::default() };
        p.settings.insert("walk.tours".into(), serde_json::to_string(&vec![tour.clone()]).unwrap());
        let back = crate::model::project_from_json(&crate::model::project_to_json(&p)).unwrap();
        assert_eq!(tours(&back), vec![tour]);
    }
}
