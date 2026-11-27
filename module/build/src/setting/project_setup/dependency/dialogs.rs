//! The dialogs of PROJECT SETUP › Project Dependencies as FlutterFlow Studio 7.2.44 draws them
//! (evidence/settings-parite-20261121/flutterflow/02-project-setup/06-project-dependencies): a library's details
//! (Library Pages with their Path and Nav bar, Custom Widgets, Custom Actions, Configuration File Snippets, Collapse
//! all / Expand all), « Nav Bar Settings for <page> » and its icon picker, « Add Custom Pub Dependency » / « Edit
//! Dependency » (pub.dev suggestions, the package's versions, `^`, a custom git or path source) and « Add Custom Class
//! Source » (the libraries of the dependencies). Each is centred in the window over a dimmed editor; what they save
//! is in dependencies_model.rs.
use crate::studio::FlowApp;
use crate::setting::project_setup::dependency::model as model;
use crate::setting::project_setup::dependency::page::{show_error, tip_below, tip_below_at, LUCIDE_ARROW_LEFT, LUCIDE_FILES, LUCIDE_FILE_CODE, LUCIDE_INFO, LUCIDE_PANEL_BOTTOM, LUCIDE_SEARCH, LUCIDE_TEXT_QUOTE};
use fullapp_ui::control::*;
use egui::{pos2, vec2, Align2, Color32, Id, Order, Rect, Sense, Stroke, StrokeKind, Ui};

pub const DETAILS_TEXT: &str = "The following are imported from the library project and are available for use in this project.";
pub const TIP_VARIABLE: &str = "Set from variable";
pub const TIP_NAV_BAR: &str = "Nav bar settings";
pub const TIP_COPY: &str = "Copy to clipboard";
pub const TIP_ITEM_PROPERTIES: &str = "Properties of the Nav Bar item for this page.";
pub const TIP_ACTIVE_ICON: &str = "The icon shown while this page is the one open.";
pub const NAV_OFF: &str = "Nav Bar is currently off in app settings";
pub const PUB_TEXT: &str = "Provide the name and potential version constraint for this dependency. If you are trying to depend on a Github repository, see the format specified here.";
pub const PUB_SWITCH: &str = "Use a custom source (git or local path) instead of pub.dev";
pub const PUB_HINT: &str = "Search pub.dev, or enter [package name]:[version constraint]";
pub const PUB_HELP: &str = "Format: package_name: ^1.2.3 \u{2014} also accepts 1.2.3 (exact), >=1.2.3 <2.0.0 (range), or any";
pub const EDIT_HELP: &str = "Version format: ^1.2.3 (compatible with), 1.2.3 (exact), >=1.2.3 <2.0.0 (range), or any";
pub const CARET: &str = "Use ^ (compatible with, instead of an exact version)";
pub const GIT_FORMAT_DOCS: &str = "https://dart.dev/tools/pub/dependencies#git-packages";
pub const CLASS_TEXT: &str = "Provide the URI of the custom class source to add. Usually it is in the format of package:[package name]/[package name].dart";
pub const CLASS_HINT: &str = "package:[package name]/[file name].dart";

/// The editor dimmed under a dialog (sampled: #16181B → #0C0E0F).
const DIM: Color32 = Color32::from_rgba_premultiplied(0, 0, 0, 115);
const EDGE: Color32 = Color32::from_rgb(0x23, 0x27, 0x2C);
const CODE_BAR: Color32 = Color32::from_rgb(0x23, 0x27, 0x2D);
const COPY_BOX: Color32 = Color32::from_rgb(0x1B, 0x1E, 0x22);
const LINK_TEAL: Color32 = Color32::from_rgb(0x50, 0xB2, 0xA5);
const PILL: Color32 = Color32::from_rgb(0xEC, 0x8B, 0x23);
const SEPARATOR: Color32 = Color32::from_rgb(0x23, 0x27, 0x2C);

// ------------------------------------------------------------------------------------------------ state

#[derive(Clone, Debug)]
struct Details { id: String, link: bool, open: [bool; 4] }
#[derive(Clone, Debug, Default)]
struct NavBar { id: String, page: String, closed: bool, icon_closed: bool, active_closed: bool, picker: Option<bool>, picker_tab: usize, picker_query: String }
#[derive(Clone, Debug, Default)]
pub struct PubDialog {
    /// The row edited (Edit Dependency), else a new one.
    pub edit: Option<usize>,
    pub text: String,
    pub custom: bool,
    /// The field was typed in or Add pressed: its message shows.
    pub touched: bool,
    /// The package chosen in the suggestions (the package view: ← name, Version, ^).
    pub package: Option<String>,
    pub caret: bool,
    pub results: Vec<String>,
    pub searched: String,
    pub submit_error: Option<String>,
    /// The field takes the focus once the click that opened the dialog is over.
    pub focus: bool,
    pub version_open: bool,
    pub version_query: String,
    /// The tallest the dialog has been (it doesn't shrink back, as the original's).
    pub height: f32,
}
#[derive(Clone, Debug, Default)]
pub struct ClassDialog { pub text: String, pub touched: bool, pub list: bool }

fn get<T: Clone + Send + Sync + 'static>(ctx: &egui::Context, key: &str) -> Option<T> { ctx.data(|d| d.get_temp::<T>(Id::new(key))) }
fn put<T: Clone + Send + Sync + 'static>(ctx: &egui::Context, key: &str, value: Option<T>) {
    ctx.data_mut(|d| match value { Some(v) => d.insert_temp(Id::new(key), v), None => d.remove::<T>(Id::new(key)) });
}

/// Open a library's details (`link`: with the ↗ to its project, as View Details shows it; `section`: only that one
/// unfolded, as a chip of the row opens it).
pub fn open_details(ctx: &egui::Context, id: &str, link: bool, section: Option<usize>) {
    let open = match section { Some(k) => { let mut o = [false; 4]; o[k] = true; o } None => [true; 4] };
    put(ctx, "deps-details", Some(Details { id: id.to_string(), link, open }));
    put::<NavBar>(ctx, "deps-navbar", None);
}
/// Open a library's details half a second from now (after it was added: the original's open once it has loaded).
pub fn open_details_later(ctx: &egui::Context, id: &str) {
    let now = ctx.input(|i| i.time);
    put(ctx, "deps-details-later", Some((id.to_string(), now + 0.5)));
}
#[cfg(test)]
pub fn details_open(ctx: &egui::Context) -> bool { get::<Details>(ctx, "deps-details").is_some() }
#[cfg(test)]
pub fn close_all(ctx: &egui::Context) {
    put::<Details>(ctx, "deps-details", None);
    put::<NavBar>(ctx, "deps-navbar", None);
    put::<PubDialog>(ctx, "deps-pub", None);
    put::<ClassDialog>(ctx, "deps-class", None);
}
/// Open « Add Custom Pub Dependency », or « Edit Dependency » on a row.
pub fn open_pub(ctx: &egui::Context, edit: Option<(usize, model::PubDep)>) {
    let mut d = PubDialog { caret: true, focus: true, ..Default::default() };
    if let Some((i, dep)) = edit {
        d.edit = Some(i);
        d.custom = !dep.source.trim().is_empty();
        d.text = dep.text();
        if !d.custom {
            d.package = Some(dep.name.clone());
            d.caret = dep.constraint.starts_with('^');
        }
    }
    put(ctx, "deps-pub", Some(d));
}
pub fn open_class(ctx: &egui::Context) {
    put(ctx, "deps-class", Some(ClassDialog::default()));
}
#[cfg(test)]
pub fn pub_state(ctx: &egui::Context) -> Option<PubDialog> { get(ctx, "deps-pub") }
#[cfg(test)]
pub fn set_pub_text(ctx: &egui::Context, text: &str) {
    if let Some(mut d) = pub_state(ctx) { d.text = text.into(); d.touched = true; put(ctx, "deps-pub", Some(d)); }
}
#[cfg(test)]
pub fn set_class_text(ctx: &egui::Context, text: &str) {
    if let Some(mut d) = get::<ClassDialog>(ctx, "deps-class") { d.text = text.into(); put(ctx, "deps-class", Some(d)); }
}

pub fn show(app: &mut FlowApp, ctx: &egui::Context) {
    if let Some((id, at)) = get::<(String, f64)>(ctx, "deps-details-later") {
        if ctx.input(|i| i.time) >= at {
            put::<(String, f64)>(ctx, "deps-details-later", None);
            open_details(ctx, &id, false, None);
        } else {
            ctx.request_repaint();
        }
    }
    details(app, ctx);
    nav_bar(app, ctx);
    pub_dialog(app, ctx);
    class_dialog(app, ctx);
}

// ------------------------------------------------------------------------------------------------ pieces

/// A dialog `width` wide centred in the window over the dimmed editor, as tall as its content was last frame;
/// `content` gets the dialog's rect and returns its content's bottom. Whether the dim was clicked.
fn modal(ctx: &egui::Context, key: &str, order: Order, width: f32, min_height: f32, content: impl FnOnce(&mut Ui, Rect) -> f32) -> bool {
    let h_id = Id::new(key).with("height");
    let h = ctx.data(|d| d.get_temp::<f32>(h_id)).unwrap_or(min_height).max(min_height);
    let screen = ctx.content_rect();
    let top = (screen.center().y - h / 2.0).round();
    let rect = Rect::from_min_size(pos2((screen.center().x - width / 2.0).round(), top), vec2(width, h));
    let mut dimmed = false;
    egui::Area::new(Id::new(key)).order(order).fixed_pos(screen.min).show(ctx, |ui| {
        let (full, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
        ui.painter().rect_filled(full, 0, DIM);
        ui.painter().add(egui::epaint::Shadow { offset: [0, 8], blur: 24, spread: 0, color: Color32::from_black_alpha(100) }.as_shape(rect, 12));
        ui.painter().rect(rect, 12, PANEL, Stroke::new(1.0, EDGE), StrokeKind::Inside);
        // The dialog takes the pointer: nothing under it reacts.
        let _ = ui.interact(rect, Id::new(key).with("body"), Sense::click());
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::top_down(egui::Align::Min)));
        child.spacing_mut().item_spacing = vec2(0.0, 0.0);
        let bottom = content(&mut child, rect);
        let new_h = (bottom - rect.top()).max(min_height);
        if (new_h - h).abs() > 0.5 { ui.ctx().data_mut(|d| d.insert_temp(h_id, new_h)); ui.ctx().request_repaint(); }
        let pointer = ui.input(|i| i.pointer.interact_pos());
        dimmed = resp.clicked() && pointer.is_some_and(|p| !rect.contains(p));
    });
    dimmed
}
fn forget_height(ctx: &egui::Context, key: &str) { ctx.data_mut(|d| d.remove::<f32>(Id::new(key).with("height"))); }

/// A text field bound to `value` in `rect` (the original's frame); its response.
fn field(ui: &mut Ui, rect: Rect, id: Id, value: &mut String, hint: &str, hint_color: Color32, border: Border, multiline: bool, margin_left: i8, margin_right: i8) -> egui::Response {
    let focused = ui.memory(|m| m.has_focus(id));
    frame(ui, rect, focused, border, FIELD_FILL);
    let te = if multiline {
        egui::TextEdit::multiline(value).desired_rows(1).margin(egui::Margin { left: 10, right: 10, top: 8, bottom: 8 })
    } else {
        egui::TextEdit::singleline(value).margin(egui::Margin { left: margin_left, right: margin_right, top: 0, bottom: 0 }).vertical_align(egui::Align::Center)
    };
    let te = te.id(id).frame(false).font(regular(BODY)).text_color(TEXT).hint_text(egui::RichText::new(hint).color(hint_color).font(regular(BODY)));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::left_to_right(egui::Align::Min)));
    child.add_sized(rect.size(), te)
}

/// The fill of a dialog's fields, and the line round the one with the focus (sampled on the captures).
pub const FIELD_FILL: Color32 = Color32::from_rgb(0x11, 0x13, 0x15);
pub const FOCUS_LINE: Color32 = Color32::from_rgb(0x60, 0x55, 0xF0);

/// A field's frame as the original's dialogs draw it: `fill`, a 1-point edge (light accent with the focus, red with an
/// error).
pub fn frame(ui: &Ui, rect: Rect, focused: bool, border: Border, fill: Color32) {
    let edge = match (border, focused) { (Border::Error, _) => ERROR, (_, true) => FOCUS_LINE, _ => FIELD_BORDER };
    ui.painter().rect(rect, 6, fill, Stroke::new(1.0, edge), StrokeKind::Inside);
}

fn close_button(ui: &mut Ui, center: egui::Pos2, id: Id) -> bool {
    icon_box(ui, center, crate::studio::LUCIDE_X, id, IconLook { size: 24.0, radius: 6, glyph: 17.0, color: TEXT.into(), ..IconLook::SETTINGS }, false).clicked()
}

/// A paragraph wrapped at `width`, lines `line` apart, from `top`; its bottom.
fn para(ui: &Ui, x: f32, top: f32, s: &str, size: f32, color: Color32, width: f32, line: f32) -> f32 {
    paragraph(ui, pos2(x, top), s, regular(size), color, width, line).bottom()
}

/// Cancel and the filled button (Add, Save) at the right, their top at `top`; (cancel, confirm).
fn buttons(ui: &mut Ui, right: f32, top: f32, confirm: &str, key: &str) -> (bool, bool) {
    let cg = ui.painter().layout_no_wrap(confirm.to_string(), semibold(BODY), TEXT);
    let ok = Rect::from_min_size(pos2(right - cg.size().x - 30.0, top), vec2(cg.size().x + 30.0, 32.0));
    let cancel = Rect::from_min_size(pos2(ok.left() - 84.0, top), vec2(76.0, 32.0));
    let c = crate::setting::project_setup::dependency::page::text_button(ui, cancel, "Cancel", Id::new((key, "cancel")), false);
    let o = crate::setting::project_setup::dependency::page::text_button(ui, ok, confirm, Id::new((key, "ok")), true);
    (c, o)
}

// ------------------------------------------------------------------------------------------------ details

fn details(app: &mut FlowApp, ctx: &egui::Context) {
    let Some(mut d) = get::<Details>(ctx, "deps-details") else { return };
    let Some(dep) = model::library_deps(&app.project).into_iter().find(|l| l.id == d.id) else { put::<Details>(ctx, "deps-details", None); return };
    let content = model::vendored(&app.project, &d.id).unwrap_or_default();
    let nav_open = get::<NavBar>(ctx, "deps-navbar").is_some();
    let mut close = false;
    let mut open_nav: Option<String> = None;
    let dimmed = modal(ctx, "deps-details", Order::Middle, 700.0, 200.0, |ui, rect| {
        let x = rect.left() + 24.0;
        let th = if d.link { 32.0 } else { 16.0 };
        let tcy = rect.top() + 24.0 + th / 2.0;
        let t = text(ui, pos2(x, tcy), Align2::LEFT_CENTER, &dep.name, bold(14.5), TEXT);
        if d.link {
            let lid = Id::new("deps-details-open");
            let box_ = Rect::from_center_size(pos2(t.right() + 20.5, tcy), vec2(28.0, 28.0));
            let resp = ui.interact(box_, lid, Sense::click());
            if resp.hovered() { ui.painter().rect_filled(box_, 6, MENU_HIGHLIGHT); ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
            ui.painter().text(box_.center(), Align2::CENTER_CENTER, crate::studio::LUCIDE_EXTERNAL_LINK.to_string(), lucide(12.5), if resp.hovered() { TEXT } else { MUTED });
            tip_below(ui, lid, box_, crate::setting::project_setup::dependency::page::TIP_OPEN_LIBRARY);
            if resp.clicked() { open_nav = Some(String::from("\u{0}open")); }
        }
        if close_button(ui, pos2(rect.right() - 26.5, rect.top() + 26.0), Id::new("deps-details-close")) { close = true; }
        let sub = rect.top() + 24.0 + th + 19.0;
        text(ui, pos2(x, sub), Align2::LEFT_CENTER, DETAILS_TEXT, regular(SUBTITLE), MUTED);
        let all_open = d.open.iter().all(|o| *o);
        let collapse = sub + 33.0;
        let label = if all_open { "Collapse all" } else { "Expand all" };
        let cr = text(ui, pos2(rect.left() + 589.0, collapse), Align2::LEFT_CENTER, label, regular(BODY), TEXT);
        let cresp = ui.interact(cr.expand(4.0), Id::new("deps-details-collapse"), Sense::click());
        if cresp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        if cresp.clicked() { d.open = [!all_open; 4]; }
        let mut y = collapse + 25.0;
        let left = rect.left() + 25.0;
        let right = rect.right() - 25.0;
        let sections: [(char, &str, Option<usize>); 4] = [
            (LUCIDE_FILES, "Library Pages", None),
            (LUCIDE_TEXT_QUOTE, "Custom Widgets", Some(content.widgets().len())),
            (LUCIDE_TEXT_QUOTE, "Custom Actions", Some(content.actions().len())),
            (LUCIDE_FILE_CODE, "Configuration File Snippets", Some(content.snippets.len())),
        ];
        for (k, (glyph, title, count)) in sections.into_iter().enumerate() {
            let top = y;
            let hcy = top + 19.0;
            text(ui, pos2(left + 18.0, hcy), Align2::CENTER_CENTER, &glyph.to_string(), lucide(12.5), MUTED);
            let tr = text(ui, pos2(left + 34.0, hcy), Align2::LEFT_CENTER, title, semibold(BODY), TEXT);
            let mut end = tr.right();
            if let Some(n) = count { end = text(ui, pos2(end + 8.0, hcy), Align2::LEFT_CENTER, &n.to_string(), regular(NOTE), MUTED).right(); }
            let chevron = if d.open[k] { crate::studio::LUCIDE_CHEVRON_DOWN } else { crate::studio::LUCIDE_CHEVRON_RIGHT };
            let cv = text(ui, pos2(end + 12.0, hcy + 0.5), Align2::CENTER_CENTER, &chevron.to_string(), lucide(12.0), MUTED);
            let fold = ui.interact(Rect::from_min_max(pos2(left, top), pos2(cv.right() + 6.0, top + 38.0)), Id::new(("deps-details-fold", k)), Sense::click());
            if fold.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
            if fold.clicked() { d.open[k] = !d.open[k]; }
            let mut bottom = top + 38.0;
            if d.open[k] {
                bottom = match k {
                    0 => library_pages(app, ui, &dep.id, &content, left, right, top, &mut open_nav),
                    1 | 2 => {
                        let names = if k == 1 { content.widgets() } else { content.actions() };
                        let mut cy = top + 49.0;
                        for name in &names {
                            text(ui, pos2(left + 18.0, cy), Align2::CENTER_CENTER, &LUCIDE_TEXT_QUOTE.to_string(), lucide(12.5), MUTED);
                            text(ui, pos2(left + 34.0, cy), Align2::LEFT_CENTER, name, regular(BODY), MUTED);
                            cy += 27.0;
                        }
                        if names.is_empty() { top + 38.0 } else { cy - 27.0 + 21.0 }
                    }
                    _ => { let (b, open) = snippets(ui, &content, left, right, top); if open { open_nav = Some(String::from("\u{0}open")); } b }
                };
            }
            ui.painter().rect_stroke(Rect::from_min_max(pos2(left, top), pos2(right, bottom)), 10, Stroke::new(1.0, CARD_BORDER), StrokeKind::Inside);
            y = bottom + 10.0;
        }
        y - 10.0 + 37.0
    });
    if open_nav.as_deref() == Some("\u{0}open") {
        put::<Details>(ctx, "deps-details", None);
        forget_height(ctx, "deps-details");
        crate::setting::project_setup::dependency::page::open_project(app, ctx, &d.id);
        return;
    }
    if let Some(page) = open_nav {
        put(ctx, "deps-navbar", Some(NavBar { id: d.id.clone(), page, ..Default::default() }));
    }
    if close || ((dimmed || ctx.input(|i| i.key_pressed(egui::Key::Escape))) && !nav_open && !ctx.memory(|m| m.focused().is_some())) {
        put::<Details>(ctx, "deps-details", None);
        forget_height(ctx, "deps-details");
        return;
    }
    put(ctx, "deps-details", Some(d));
}

/// Library Pages unfolded: « Path » and its variable icon over the paths, then each page (its icon and name, its Path
/// field, the Nav bar button). A path is checked as it is typed; an invalid one says why under it and is not saved
/// (put back when the field is left, with a toast). The section's bottom.
#[allow(clippy::too_many_arguments)]
fn library_pages(app: &mut FlowApp, ui: &mut Ui, id: &str, content: &model::LibraryContent, left: f32, right: f32, top: f32, open_nav: &mut Option<String>) -> f32 {
    let path_x = left + 290.0;
    let l = text(ui, pos2(path_x - 1.0, top + 46.0), Align2::LEFT_CENTER, "Path", regular(BODY), MUTED);
    let vid = Id::new("deps-path-variable");
    let v = text(ui, pos2(l.right() + 13.5, top + 46.5), Align2::CENTER_CENTER, "\u{e986}", egui::FontId::new(13.0, egui::FontFamily::Name("flutterflow-icons".into())), Color32::from_rgb(0xF0, 0x9A, 0x6A));
    tip_below(ui, vid, v.expand(3.0), TIP_VARIABLE);
    let mut y = top + 61.0;
    for page in &content.pages {
        let settings = model::page_settings(&app.project, id, &page.name);
        let cy = y + 14.0;
        text(ui, pos2(left + 22.0, cy), Align2::CENTER_CENTER, &LUCIDE_FILES.to_string(), lucide(12.5), MUTED);
        text(ui, pos2(left + 38.0, cy), Align2::LEFT_CENTER, &page.name, regular(BODY), MUTED);
        let fid = Id::new(("deps-page-path", id, page.name.as_str()));
        let shown = draft(ui, fid, &settings.path);
        let error = model::path_error(&app.project, id, &page.name, &shown).filter(|_| shown != settings.path);
        let frect = Rect::from_min_size(pos2(path_x, y + 3.0), vec2(243.0, 31.5));
        let e = edit_draft(ui, frect, fid, &settings.path, "", any, if error.is_some() { Border::Error } else { Border::Normal });
        if e.changed && model::path_error(&app.project, id, &page.name, &e.text).is_none() {
            model::set_page_settings(app.project.scope(), id, &page.name, &model::PageSettings { path: e.text.trim().to_string(), ..settings.clone() });
        }
        // Left (or the focus taken away) with a path that isn't valid: the saved one comes back, and a toast says why.
        let left = e.left || (!e.focused && e.text != settings.path);
        if left {
            if let Some(err) = model::path_error(&app.project, id, &page.name, &e.text).filter(|_| e.text != settings.path) {
                show_error(ui.ctx(), &format!("Path \"{}\" was not saved: {err}", e.text));
            }
            ui.ctx().data_mut(|d| d.remove::<String>(fid.with("draft")));
        }
        let error = error.filter(|_| !left);
        let nav = Rect::from_min_max(pos2(right - 106.0, y), pos2(right - 3.0, y + 32.0));
        let nid = Id::new(("deps-page-nav", id, page.name.as_str()));
        if nav_button(ui, nav, nid) { *open_nav = Some(page.name.clone()); }
        tip_below_at(ui, nid, nav, TIP_NAV_BAR, nav.bottom() + 19.0);
        y += 34.0;
        if let Some(err) = error {
            text(ui, pos2(path_x + 10.0, y + 7.0), Align2::LEFT_CENTER, err, regular(NOTE), ERROR_TEXT);
            y += 18.0;
        }
        y += 8.0;
    }
    if content.pages.is_empty() { return top + 38.0; }
    y - 8.0 + 3.0
}

/// « ▭ Nav bar »: an outlined button; clicked.
fn nav_button(ui: &mut Ui, rect: Rect, id: Id) -> bool {
    let resp = ui.interact(rect, id, Sense::click());
    let p = ui.painter();
    p.rect(rect, 6, if resp.hovered() { MENU_HIGHLIGHT } else { Color32::TRANSPARENT }, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside);
    p.text(pos2(rect.left() + 23.0, rect.center().y), Align2::CENTER_CENTER, LUCIDE_PANEL_BOTTOM.to_string(), lucide(12.5), TEXT);
    p.text(pos2(rect.left() + 38.0, rect.center().y), Align2::LEFT_CENTER, "Nav bar", regular(BODY), TEXT);
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp.clicked()
}

/// Configuration File Snippets unfolded: each snippet's name, then its file (a link to the library project) and kind
/// over its code, numbered, with the copy button. The section's bottom, and whether the file's link was clicked.
fn snippets(ui: &mut Ui, content: &model::LibraryContent, left: f32, right: f32, top: f32) -> (f32, bool) {
    let mut y = top + 49.0;
    let mut bottom = top + 38.0;
    let mut open = false;
    for (k, s) in content.snippets.iter().enumerate() {
        text(ui, pos2(left + 18.0, y), Align2::CENTER_CENTER, &LUCIDE_FILE_CODE.to_string(), lucide(12.5), MUTED);
        text(ui, pos2(left + 34.0, y), Align2::LEFT_CENTER, &s.name, regular(BODY), MUTED);
        let block_top = y + 27.0;
        let lines: Vec<&str> = s.value.lines().collect();
        let n = lines.len().max(4);
        let block = Rect::from_min_max(pos2(left + 36.0, block_top), pos2(right - 12.0, block_top + 36.0 + (n + 2) as f32 * 21.0));
        let bar = Rect::from_min_max(block.min, pos2(block.right(), block.top() + 36.0));
        let p = ui.painter();
        p.rect_filled(block, 6, PANEL);
        p.rect_filled(bar, egui::CornerRadius { nw: 6, ne: 6, sw: 0, se: 0 }, CODE_BAR);
        let gutter = Rect::from_min_max(pos2(block.left(), bar.bottom()), pos2(block.left() + 42.0, block.bottom()));
        p.rect_filled(gutter, egui::CornerRadius { nw: 0, ne: 0, sw: 6, se: 0 }, CODE_BAR);
        p.rect_stroke(block, 6, Stroke::new(1.0, CODE_BAR), StrokeKind::Inside);
        let file = format!("{}:", s.file());
        let f = p.text(pos2(block.left() + 14.0, bar.center().y), Align2::LEFT_CENTER, &file, regular(BODY), LINK_TEAL);
        p.hline(f.x_range(), f.bottom() - 1.0, Stroke::new(1.0, LINK_TEAL));
        p.text(pos2(f.right() + 4.0, bar.center().y), Align2::LEFT_CENTER, s.kind_label(), regular(BODY), MUTED);
        // The file's name opens the library project (where its Configuration Files are edited).
        let link = ui.interact(f, Id::new(("deps-snippet-file", k)), Sense::click());
        if link.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        if link.clicked() { open = true; }
        for i in 0..n {
            let cy = bar.bottom() + 22.0 + i as f32 * 21.0;
            ui.painter().text(pos2(gutter.center().x, cy), Align2::CENTER_CENTER, (i + 1).to_string(), egui::FontId::monospace(12.0), MUTED);
            if let Some(line) = lines.get(i) {
                ui.painter().text(pos2(gutter.right() + 6.0, cy), Align2::LEFT_CENTER, line, egui::FontId::monospace(12.0), MUTED);
            }
        }
        let copy = Rect::from_center_size(pos2(block.right() - 21.0, bar.bottom() + 21.0), vec2(28.0, 28.0));
        let cid = Id::new(("deps-snippet-copy", k));
        let resp = ui.interact(copy, cid, Sense::click());
        ui.painter().rect_filled(copy, 6, if resp.hovered() { MENU_HIGHLIGHT } else { COPY_BOX });
        ui.painter().text(copy.center(), Align2::CENTER_CENTER, crate::studio::LUCIDE_COPY.to_string(), lucide(13.0), TEXT);
        tip_below(ui, cid, copy, TIP_COPY);
        if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        if resp.clicked() { ui.ctx().copy_text(s.value.clone()); fullapp_ui::control::show_page_toast(ui.ctx(), "Copied to clipboard"); }
        bottom = block.bottom() + 35.0;
        y = block.bottom() + 30.0;
    }
    (bottom, open)
}

// ------------------------------------------------------------------------------------------------ nav bar

fn nav_bar(app: &mut FlowApp, ctx: &egui::Context) {
    let Some(mut n) = get::<NavBar>(ctx, "deps-navbar") else { return };
    let mut s = model::page_settings(&app.project, &n.id, &n.page);
    let before = s.clone();
    let nav_on = app.project.show_nav_bar;
    let mut close = false;
    let custom = crate::editor::property::icon_picker::custom_icons(&app.project);
    let mut picker_anchor: Option<Rect> = None;
    let dimmed = modal(ctx, "deps-navbar", Order::Foreground, 538.0, 100.0, |ui, rect| {
        let x = rect.left() + 24.0;
        let right = rect.right() - 24.0;
        let over = ui.rect_contains_pointer(rect);
        text(ui, pos2(x, rect.top() + 35.0), Align2::LEFT_CENTER, &format!("Nav Bar Settings for {}", n.page), bold(13.5), TEXT);
        if close_button(ui, pos2(rect.right() - 26.5, rect.top() + 26.0), Id::new("deps-navbar-close")) { close = true; }
        let scy = rect.top() + 84.0;
        let st = text(ui, pos2(x, scy), Align2::LEFT_CENTER, "Nav Bar Item Properties", semibold(BODY), TEXT);
        if s.show && over && !n.closed { info_below(ui, pos2(st.right() + 10.5, scy), Id::new("deps-navbar-props-tip"), TIP_ITEM_PROPERTIES); }
        if section_header(ui, pos2(right - 8.0, scy), Rect::from_min_max(pos2(x, scy - 12.0), pos2(right, scy + 12.0)), !n.closed, Id::new("deps-navbar-props")) { n.closed = !n.closed; }
        if n.closed { return scy + 56.0; }
        let show_cy = scy + 37.0;
        text(ui, pos2(x, show_cy), Align2::LEFT_CENTER, "Show on Nav Bar", regular(BODY), MUTED);
        if let Some(v) = switch_at(ui, right - 30.0, show_cy, Id::new("deps-navbar-show"), s.show) { s.show = v; }
        if !s.show { return show_cy + 56.0; }
        let mut y = show_cy + 24.0;
        if !nav_on {
            let g = ui.painter().layout_no_wrap(NAV_OFF.to_string(), semibold(BODY), Color32::WHITE);
            let pill = Rect::from_min_size(pos2(x, y), vec2(g.size().x + 40.0, 31.0));
            ui.painter().rect_filled(pill, 6, PILL);
            ui.painter().galley(pos2(pill.left() + 20.0, pill.center().y - g.size().y / 2.0), g, Color32::WHITE);
            y = pill.bottom() + 18.0;
        } else {
            y += 18.0;
        }
        text(ui, pos2(x, y), Align2::LEFT_CENTER, "Label", regular(BODY), MUTED);
        let field_top = y + 13.0;
        let lid = Id::new(("deps-navbar-label", n.id.as_str(), n.page.as_str()));
        let e = edit_draft(ui, Rect::from_min_size(pos2(x, field_top), vec2(276.0, 32.0)), lid, &s.label, "", any, Border::Normal);
        if e.changed { s.label = e.text.clone(); }
        let icon_cy = field_top + 32.0 + 44.0;
        text(ui, pos2(x, icon_cy), Align2::LEFT_CENTER, "Nav Bar Icon", semibold(BODY), TEXT);
        if section_header(ui, pos2(right - 8.0, icon_cy), Rect::from_min_max(pos2(x, icon_cy - 12.0), pos2(right, icon_cy + 12.0)), !n.icon_closed, Id::new("deps-navbar-icon-fold")) { n.icon_closed = !n.icon_closed; }
        let mut y = icon_cy;
        if !n.icon_closed {
            let r = Rect::from_min_size(pos2(x, icon_cy + 20.0), vec2(276.0, 32.0));
            if icon_field(ui, r, &s.icon, Id::new("deps-navbar-icon")) { n.picker = Some(false); }
            if n.picker == Some(false) { picker_anchor = Some(r); }
            y = r.bottom();
        }
        let diff_cy = y + 25.0;
        text(ui, pos2(x, diff_cy), Align2::LEFT_CENTER, "Different Active Icon", regular(BODY), MUTED);
        if let Some(v) = switch_at(ui, right - 30.0, diff_cy, Id::new("deps-navbar-different"), s.different) { s.different = v; }
        if !s.different { return diff_cy + 56.0; }
        let act_cy = diff_cy + 59.0;
        let at = text(ui, pos2(x, act_cy), Align2::LEFT_CENTER, "Active Icon", semibold(BODY), TEXT);
        if over { info_below(ui, pos2(at.right() + 10.5, act_cy), Id::new("deps-navbar-active-tip"), TIP_ACTIVE_ICON); }
        if section_header(ui, pos2(right - 8.0, act_cy), Rect::from_min_max(pos2(x, act_cy - 12.0), pos2(right, act_cy + 12.0)), !n.active_closed, Id::new("deps-navbar-active-fold")) { n.active_closed = !n.active_closed; }
        if n.active_closed { return act_cy + 56.0; }
        let r = Rect::from_min_size(pos2(x, act_cy + 20.0), vec2(276.0, 32.0));
        if icon_field(ui, r, &s.active_icon, Id::new("deps-navbar-active-icon")) { n.picker = Some(true); }
        if n.picker == Some(true) { picker_anchor = Some(r); }
        r.bottom() + 41.0
    });
    if let (Some(active), Some(anchor)) = (n.picker, picker_anchor) {
        let dialog_right = ctx.content_rect().center().x + 269.0;
        match icon_picker(ctx, &mut n, anchor, dialog_right, &custom) {
            Some(Some(icon)) => { if active { s.active_icon = icon; } else { s.icon = icon; } n.picker = None; }
            Some(None) => n.picker = None,
            None => {}
        }
    } else if picker_anchor.is_none() {
        n.picker = None;
    }
    if s != before { model::set_page_settings(app.project.scope(), &n.id, &n.page, &s); }
    if close || ((dimmed || ctx.input(|i| i.key_pressed(egui::Key::Escape))) && n.picker.is_none()) {
        put::<NavBar>(ctx, "deps-navbar", None);
        forget_height(ctx, "deps-navbar");
        return;
    }
    put(ctx, "deps-navbar", Some(n));
}

/// An « ⓘ » (muted) with its tooltip under it.
fn info_below(ui: &Ui, center: egui::Pos2, id: Id, tooltip: &str) {
    let r = text(ui, center, Align2::CENTER_CENTER, &LUCIDE_INFO.to_string(), lucide(12.0), MUTED);
    tip_below_at(ui, id, r.expand(2.0), tooltip, center.y + 13.0);
}

/// A section's chevron at the right (down when open); whether its header row was clicked.
fn section_header(ui: &mut Ui, chevron: egui::Pos2, hit: Rect, open: bool, id: Id) -> bool {
    let glyph = if open { crate::studio::LUCIDE_CHEVRON_DOWN } else { crate::studio::LUCIDE_CHEVRON_RIGHT };
    text(ui, chevron, Align2::CENTER_CENTER, &glyph.to_string(), lucide(12.5), MUTED);
    let resp = ui.interact(hit, id, Sense::click());
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp.clicked()
}

/// An icon's field: the icon and its name, or « None »; clicked.
fn icon_field(ui: &mut Ui, rect: Rect, value: &str, id: Id) -> bool {
    let resp = ui.interact(rect, id, Sense::click());
    field_frame(ui, rect, false, Border::Normal);
    if value.is_empty() {
        ui.painter().text(pos2(rect.left() + 11.0, rect.center().y), Align2::LEFT_CENTER, "None", regular(BODY), MUTED);
    } else {
        ui.painter().text(pos2(rect.left() + 20.0, rect.center().y), Align2::CENTER_CENTER, crate::editor::property::icon_picker::glyph(value).to_string(), crate::editor::property::icon_picker::font(value, 16.0), TEXT);
        ui.painter().text(pos2(rect.left() + 36.0, rect.center().y), Align2::LEFT_CENTER, crate::editor::property::icon_picker::label(value), regular(BODY), TEXT);
    }
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp.clicked()
}

/// The icon picker right of the dialog (the original's: « Search icons », Material / Font Awesome / Custom, a grid of
/// 8 a row). `Some(Some(icon))` chosen, `Some(None)` closed, `None` still open.
fn icon_picker(ctx: &egui::Context, n: &mut NavBar, anchor: Rect, dialog_right: f32, custom: &[String]) -> Option<Option<String>> {
    let size = vec2(400.0, 440.0);
    let screen = ctx.content_rect();
    let at = pos2(dialog_right + 7.0, (anchor.top() - 11.0).min(screen.bottom() - size.y - 4.0).max(screen.top() + 4.0));
    let mut result = None;
    let area = egui::Area::new(Id::new("deps-icon-picker")).order(Order::Tooltip).fixed_pos(at).show(ctx, |ui| {
        let (m, _) = ui.allocate_exact_size(size, Sense::click());
        let p = ui.painter();
        p.add(egui::epaint::Shadow { offset: [0, 4], blur: 16, spread: 0, color: Color32::from_black_alpha(100) }.as_shape(m, 10));
        p.rect(m, 10, PANEL, Stroke::new(1.0, EDGE), StrokeKind::Inside);
        let search = Rect::from_min_size(m.min + vec2(12.0, 11.0), vec2(m.width() - 24.0, 32.0));
        let sid = Id::new("deps-icon-search");
        if !ui.memory(|mem| mem.has_focus(sid)) && n.picker_query.is_empty() && ui.ctx().data(|d| d.get_temp::<bool>(sid.with("focused")).is_none()) {
            ui.memory_mut(|mem| mem.request_focus(sid));
            ui.ctx().data_mut(|d| d.insert_temp(sid.with("focused"), true));
        }
        let mut q = n.picker_query.clone();
        field(ui, search, sid, &mut q, "Search icons", MUTED, Border::Normal, false, 34, 10);
        n.picker_query = q;
        ui.painter().text(pos2(search.left() + 19.0, search.center().y), Align2::CENTER_CENTER, LUCIDE_SEARCH.to_string(), lucide(12.5), MUTED);
        let bar = Rect::from_min_size(pos2(search.left(), search.bottom() + 9.0), vec2(search.width(), 30.0));
        ui.painter().rect_filled(bar, 8, Color32::from_rgb(0x1E, 0x21, 0x25));
        let tw = (bar.width() - 4.0) / 3.0;
        for (i, name) in ["Material", "Font Awesome", "Custom"].into_iter().enumerate() {
            let r = Rect::from_min_size(pos2(bar.left() + 2.0 + i as f32 * tw, bar.top() + 2.0), vec2(tw, 26.0));
            let resp = ui.interact(r, Id::new(("deps-icon-tab", i)), Sense::click());
            if resp.clicked() { n.picker_tab = i; }
            let on = n.picker_tab == i;
            if on { ui.painter().rect_filled(r, 6, PANEL); }
            ui.painter().text(r.center(), Align2::CENTER_CENTER, name, if on { semibold(BODY) } else { regular(BODY) }, if on || resp.hovered() { TEXT } else { MUTED });
        }
        let q = n.picker_query.trim().to_lowercase().replace(' ', "_");
        let cells: Vec<String> = match n.picker_tab {
            0 => crate::editor::property::icon_picker::material_names().iter().filter(|s| q.is_empty() || s.contains(&q)).take(400).cloned().collect(),
            1 => crate::editor::property::icon_picker::fa_icons().iter().map(|r| format!("fa:{}", r.0)).filter(|v| q.is_empty() || crate::editor::property::icon_picker::label(v).to_lowercase().replace(' ', "_").contains(&q)).take(400).collect(),
            _ => custom.iter().filter(|v| q.is_empty() || crate::editor::property::icon_picker::label(v).to_lowercase().replace(' ', "_").contains(&q)).cloned().collect(),
        };
        let grid = Rect::from_min_max(pos2(search.left(), bar.bottom() + 9.0), pos2(search.right(), m.bottom() - 4.0));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(grid));
        egui::ScrollArea::vertical().id_salt("deps-icon-grid").max_height(grid.height()).show(&mut child, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            for (r, chunk) in cells.chunks(8).enumerate() {
                let (row_rect, _) = ui.allocate_exact_size(vec2(grid.width(), 48.0), Sense::hover());
                for (k, v) in chunk.iter().enumerate() {
                    let cell = Rect::from_min_size(pos2(row_rect.left() + k as f32 * 48.0, row_rect.top()), vec2(40.0, 40.0));
                    let resp = ui.interact(cell, Id::new(("deps-icon-cell", n.picker_tab, r * 8 + k)), Sense::click());
                    ui.painter().rect(cell, 6, if resp.hovered() { MENU_HIGHLIGHT } else { Color32::TRANSPARENT }, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside);
                    ui.painter().text(cell.center(), Align2::CENTER_CENTER, crate::editor::property::icon_picker::glyph(v).to_string(), crate::editor::property::icon_picker::font(v, 20.0), TEXT);
                    if resp.clicked() { result = Some(Some(v.clone())); }
                }
            }
        });
    });
    let pointer = ctx.input(|i| i.pointer.interact_pos());
    if result.is_none() && ctx.input(|i| i.pointer.any_click()) && pointer.is_some_and(|p| !area.response.rect.contains(p) && !anchor.contains(p)) { result = Some(None); }
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) { result = Some(None); }
    if result.is_some() {
        ctx.data_mut(|d| d.remove::<bool>(Id::new("deps-icon-search").with("focused")));
        n.picker_query.clear();
    }
    result
}

// ------------------------------------------------------------------------------------------------ pub dependency

/// What the pub dialog's field says, live: the original's message for the text typed.
fn pub_error(d: &PubDialog) -> Option<String> {
    if d.custom { model::parse_custom(&d.text).err() } else { model::parse_hosted(&d.text).err() }
}

fn pub_dialog(app: &mut FlowApp, ctx: &egui::Context) {
    let Some(mut d) = get::<PubDialog>(ctx, "deps-pub") else { return };
    let mut close = false;
    let mut submit = false;
    let editing = d.edit;
    let title = if editing.is_some() { "Edit Dependency" } else { "Add Custom Pub Dependency" };
    let intro = match editing.and_then(|i| model::pub_deps(&app.project).into_iter().nth(i)) {
        Some(dep) => format!("Update the version constraint for \"{}\". If you are trying to depend on a Github repository, see the format specified here.", dep.name),
        None => PUB_TEXT.to_string(),
    };
    // pub.dev's suggestions for the name typed (asked when the typing changes it, kept when a suggestion fills it).
    if !d.custom && d.package.is_none() && !d.searched.is_empty() {
        d.results = model::search(Some(ctx), &d.searched);
    }
    if d.focus && !ctx.input(|i| i.pointer.any_down() || i.pointer.any_released()) {
        d.focus = false;
        ctx.memory_mut(|m| m.request_focus(Id::new("deps-pub-field")));
    }
    let min_h = d.height;
    let mut reset_height = false;
    let mut version_anchor: Option<Rect> = None;
    let mut versions_known: Vec<String> = vec![];
    let dimmed = modal(ctx, "deps-pub", Order::Middle, 538.0, min_h, |ui, rect| {
        let x = rect.left() + 24.0;
        let right = rect.right() - 24.0;
        let w = right - x;
        text(ui, pos2(x, rect.top() + 36.5), Align2::LEFT_CENTER, title, bold(14.0), TEXT);
        let pb = para(ui, x, rect.top() + 56.5, &intro, BODY, MUTED, w + 2.0, 19.0);
        // « here » links to the git format.
        let here = ui.interact(Rect::from_min_max(pos2(x, pb - 19.0), pos2(x + w, pb)), Id::new("deps-pub-here"), Sense::click());
        if here.clicked() { ui.ctx().open_url(egui::OpenUrl::new_tab(GIT_FORMAT_DOCS)); }
        let scy = pb + 23.5;
        text(ui, pos2(x, scy), Align2::LEFT_CENTER, PUB_SWITCH, regular(BODY), MUTED);
        if let Some(v) = switch_at(ui, right - 40.0, scy, Id::new("deps-pub-custom"), d.custom) {
            d.custom = v;
            // Another field: the dialog takes its own height again.
            d.height = 0.0;
            reset_height = true;
            d.submit_error = None;
            d.version_open = false;
            let name = model::typed_name(&d.text);
            // Editing, back on pub.dev: the package's view (its versions, or why they can't be read).
            d.package = (!v && editing.is_some() && model::name_error(&name).is_none()).then(|| name.clone());
            d.text = if v { if name.is_empty() { String::new() } else { format!("{name}:") } }
                else if name.is_empty() { String::new() } else { format!("{name}: ") };
        }
        let error = if d.touched || editing.is_some() && d.submit_error.is_some() { pub_error(&d) } else { None };
        let fid = Id::new("deps-pub-field");
        let mut y = scy + 34.0;
        let frect = if d.custom {
            let h = edit_height(ui, &d.text, w).max(96.0);
            Rect::from_min_size(pos2(x, y), vec2(w, h))
        } else {
            Rect::from_min_size(pos2(x, y), vec2(w, 32.0))
        };
        let mut t = d.text.clone();
        let resp = field(ui, frect, fid, &mut t, if d.custom { "" } else { PUB_HINT }, MUTED, if error.is_some() { Border::Error } else { Border::Normal }, d.custom, 10, 10);
        if resp.changed() {
            d.text = t;
            d.touched = true;
            d.submit_error = None;
            if !d.custom { d.package = None; d.searched = model::typed_name(&d.text); }
        }
        y = frect.bottom();
        if let Some(e) = &error {
            let mut job = egui::text::LayoutJob::simple(e.clone(), regular(NOTE), ERROR_TEXT, w - 20.0);
            for s in &mut job.sections { s.format.line_height = Some(16.0); }
            let g = ui.fonts_mut(|f| f.layout_job(job));
            let h = g.size().y;
            ui.painter().galley(pos2(x + 10.0, y + 7.5), g, ERROR_TEXT);
            y += 7.5 + h - 2.0;
        }
        if !d.custom {
            let help = if editing.is_some() { EDIT_HELP } else { PUB_HELP };
            text(ui, pos2(x, y + 14.0), Align2::LEFT_CENTER, help, regular(11.0), MUTED);
            y += 22.5;
            if let Some(name) = d.package.clone() {
                // The package view: ← name (back to the suggestions; not when editing), Version, ^.
                let ncy = y + 25.5;
                let back = editing.is_none();
                let mut nx = x;
                if back {
                    let br = Rect::from_center_size(pos2(x + 8.0, ncy), vec2(18.0, 18.0));
                    let bresp = ui.interact(br, Id::new("deps-pub-back"), Sense::click());
                    ui.painter().text(br.center(), Align2::CENTER_CENTER, LUCIDE_ARROW_LEFT.to_string(), lucide(13.0), if bresp.hovered() { TEXT } else { MUTED });
                    if bresp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
                    if bresp.clicked() { d.package = None; d.version_open = false; }
                    nx += 22.0;
                }
                text(ui, pos2(nx, ncy), Align2::LEFT_CENTER, &name, semibold(BODY), TEXT);
                y = ncy + 7.5;
                match model::versions(Some(ui.ctx()), &name) {
                    model::Versions::Known(list) if !list.is_empty() => {
                        versions_known = list.clone();
                        let current = current_version(&d.text).unwrap_or_else(|| model::latest(&list).unwrap_or_default());
                        text(ui, pos2(x, y + 18.0), Align2::LEFT_CENTER, "Version", regular(BODY), MUTED);
                        let vr = Rect::from_min_size(pos2(x, y + 31.5), vec2(w, 32.0));
                        let vid = Id::new("deps-pub-version");
                        if d.version_open {
                            let focused = ui.memory(|m| m.has_focus(vid));
                            if !focused && d.version_query.is_empty() { ui.memory_mut(|m| m.request_focus(vid)); }
                            let mut q = if d.version_query.is_empty() { current.clone() } else { d.version_query.clone() };
                            let r = field(ui, vr, vid, &mut q, "", MUTED, Border::Normal, false, 10, 30);
                            if r.changed() { d.version_query = q; }
                            let xr = Rect::from_center_size(pos2(vr.right() - 14.0, vr.center().y), vec2(18.0, 18.0));
                            ui.painter().text(xr.center(), Align2::CENTER_CENTER, crate::studio::LUCIDE_X.to_string(), lucide(12.5), TEXT);
                            if ui.interact(xr, Id::new("deps-pub-version-x"), Sense::click()).clicked() { d.version_open = false; d.version_query.clear(); }
                            version_anchor = Some(vr);
                        } else {
                            let resp = ui.interact(vr, Id::new("deps-pub-version-box"), Sense::click());
                            field_frame(ui, vr, false, Border::Normal);
                            ui.painter().text(pos2(vr.left() + 10.0, vr.center().y), Align2::LEFT_CENTER, &current, regular(BODY), TEXT);
                            ui.painter().text(pos2(vr.right() - 14.5, vr.center().y + 0.5), Align2::CENTER_CENTER, crate::studio::LUCIDE_CHEVRON_DOWN.to_string(), lucide(12.5), TEXT);
                            if resp.clicked() { d.version_open = true; d.version_query.clear(); }
                        }
                        let ccy = vr.bottom() + 25.5;
                        text(ui, pos2(x, ccy), Align2::LEFT_CENTER, CARET, regular(BODY), MUTED);
                        if let Some(v) = switch_at(ui, right - 40.0, ccy, Id::new("deps-pub-caret"), d.caret) {
                            d.caret = v;
                            d.text = format!("{name}: {}{current}", if v { "^" } else { "" });
                        }
                        y = ccy + 11.5;
                    }
                    model::Versions::Loading => {
                        text(ui, pos2(x, y + 18.0), Align2::LEFT_CENTER, "Loading versions\u{2026}", regular(BODY), MUTED);
                        y += 30.0;
                    }
                    _ => {
                        text(ui, pos2(x, y + 27.0), Align2::LEFT_CENTER, &model::failed_versions(&name), regular(BODY), ERROR_TEXT);
                        y += 42.5;
                    }
                }
            } else if !d.searched.is_empty() {
                if d.results.is_empty() {
                    text(ui, pos2(x, y + 26.0), Align2::LEFT_CENTER, model::NO_PACKAGES, regular(BODY), MUTED);
                    y += 40.5;
                } else {
                    // The suggestions, 45 apart, each with ↗ (its pub.dev page); the constraint typed beside its own.
                    let (sel_name, sel_c) = model::parse_hosted(&d.text).ok().unzip();
                    for (k, name) in d.results.clone().iter().enumerate() {
                        let item = Rect::from_min_size(pos2(x, y + 6.5 + k as f32 * 45.0), vec2(w, 45.0));
                        let resp = ui.interact(item, Id::new(("deps-pub-result", k)), Sense::click());
                        if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
                        if k + 1 < d.results.len() { ui.painter().hline(item.x_range(), item.bottom(), Stroke::new(1.0, SEPARATOR)); }
                        let t = text(ui, pos2(item.left() + 4.0, item.center().y), Align2::LEFT_CENTER, name, regular(BODY), TEXT);
                        let link = Rect::from_center_size(pos2(t.right() + 19.0, item.center().y), vec2(18.0, 18.0));
                        let lresp = ui.interact(link, Id::new(("deps-pub-result-link", k)), Sense::click());
                        ui.painter().text(link.center(), Align2::CENTER_CENTER, crate::studio::LUCIDE_EXTERNAL_LINK.to_string(), lucide(12.5), TEXT);
                        if lresp.clicked() { ui.ctx().open_url(egui::OpenUrl::new_tab(format!("https://pub.dev/packages/{name}"))); }
                        if sel_name.as_deref() == Some(name.as_str()) {
                            text(ui, pos2(item.right() - 4.0, item.center().y), Align2::RIGHT_CENTER, sel_c.as_deref().unwrap_or(""), regular(BODY), TEXT);
                        }
                        if resp.clicked() && !lresp.clicked() {
                            if let model::Versions::Known(list) = model::versions(Some(ui.ctx()), name) {
                                let latest = model::latest(&list).unwrap_or_default();
                                d.text = if latest.is_empty() { format!("{name}: any") } else { format!("{name}: {}{latest}", if d.caret { "^" } else { "" }) };
                            } else {
                                d.text = format!("{name}: any");
                            }
                            d.package = Some(name.clone());
                            d.submit_error = None;
                        }
                    }
                    y += 6.5 + d.results.len() as f32 * 45.0 - 11.0;
                }
            }
        }
        if let Some(e) = &d.submit_error {
            let b = para(ui, x, y + 11.0, e, BODY, ERROR_TEXT, w - 40.0, 19.0);
            y = b - 2.5;
        }
        let (c, o) = buttons(ui, right, y + 21.0, if editing.is_some() { "Save" } else { "Add" }, "deps-pub");
        if c { close = true; }
        if o { submit = true; }
        y + 21.0 + 32.0 + 25.0
    });
    // The version list under the Version field.
    if let Some(anchor) = version_anchor {
        let current = current_version(&d.text).unwrap_or_default();
        let q = d.version_query.trim().to_string();
        let items: Vec<String> = if q.is_empty() || q == current { versions_known.clone() } else { versions_known.iter().filter(|v| v.contains(&q)).cloned().collect() };
        let screen = ctx.content_rect();
        let h = (items.len() as f32 * 30.0 + 10.0).min(screen.bottom() - anchor.bottom() - 18.0).max(40.0);
        let list = Rect::from_min_size(pos2(anchor.left(), anchor.bottom() + 6.0), vec2(anchor.width(), h));
        let mut picked = None;
        let area = egui::Area::new(Id::new("deps-pub-versions")).order(Order::Tooltip).fixed_pos(list.min).show(ctx, |ui| {
            let (m, _) = ui.allocate_exact_size(list.size(), Sense::hover());
            ui.painter().rect(m, 8, PANEL, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside);
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(m.shrink2(vec2(5.0, 5.0))));
            egui::ScrollArea::vertical().id_salt("deps-pub-versions-scroll").max_height(m.height() - 10.0).show(&mut child, |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                for v in &items {
                    let (r, resp) = ui.allocate_exact_size(vec2(m.width() - 10.0, 30.0), Sense::click());
                    if resp.hovered() { ui.painter().rect_filled(r, 4, MENU_HIGHLIGHT); }
                    ui.painter().text(pos2(r.left() + 12.0, r.center().y), Align2::LEFT_CENTER, v, regular(BODY), TEXT);
                    if *v == current { ui.painter().text(pos2(r.right() - 19.0, r.center().y), Align2::CENTER_CENTER, icon::CHECK.to_string(), lucide(13.0), TEXT); }
                    if resp.clicked() { picked = Some(v.clone()); }
                }
            });
        });
        if let (Some(v), Some(name)) = (picked, d.package.clone()) {
            d.text = format!("{name}: {}{v}", if d.caret { "^" } else { "" });
            d.version_open = false;
            d.version_query.clear();
        } else if ctx.input(|i| i.pointer.any_click()) && ctx.input(|i| i.pointer.interact_pos()).is_some_and(|p| !area.response.rect.contains(p) && !anchor.contains(p)) {
            d.version_open = false;
            d.version_query.clear();
        }
    }
    if reset_height { forget_height(ctx, "deps-pub"); } else {
        d.height = d.height.max(ctx.data(|m| m.get_temp::<f32>(Id::new("deps-pub").with("height"))).unwrap_or(0.0));
    }
    if submit {
        d.touched = true;
        match submit_pub(app, ctx, &d) {
            Ok(()) => close = true,
            Err(e) => d.submit_error = e,
        }
    }
    if close || dimmed || ctx.input(|i| i.key_pressed(egui::Key::Escape)) && !d.version_open {
        put::<PubDialog>(ctx, "deps-pub", None);
        forget_height(ctx, "deps-pub");
        return;
    }
    put(ctx, "deps-pub", Some(d));
}

/// The version in `name: ^1.2.3` (without its `^`).
fn current_version(text: &str) -> Option<String> {
    let (_, c) = model::parse_hosted(text).ok()?;
    let v = c.trim_start_matches('^').to_string();
    model::version_valid(&v).then_some(v)
}

/// Add or Save: the dependency checked (its text, then pub.dev for a package of pub.dev) and saved. `Err(None)`: the
/// field's own message says why; `Err(Some(m))`: shown under the suggestions.
fn submit_pub(app: &mut FlowApp, ctx: &egui::Context, d: &PubDialog) -> Result<(), Option<String>> {
    let dep = if d.custom {
        let (name, source) = model::parse_custom(&d.text).map_err(|_| None)?;
        model::PubDep { name, constraint: String::new(), source }
    } else {
        let (name, constraint) = model::parse_hosted(&d.text).map_err(|_| None)?;
        match model::versions(Some(ctx), &name) {
            model::Versions::NotFound => return Err(Some(model::not_found(&name))),
            model::Versions::Loading => return Err(Some(format!("Checking \"{name}\" on pub.dev\u{2026}"))),
            model::Versions::Known(_) => {}
        }
        model::PubDep { name, constraint, source: String::new() }
    };
    let mut deps = model::pub_deps(&app.project);
    if deps.iter().enumerate().any(|(i, o)| o.name == dep.name && Some(i) != d.edit) { return Err(Some(model::duplicate(&dep.name))); }
    match d.edit { Some(i) if i < deps.len() => deps[i] = dep, _ => deps.push(dep) }
    model::set_pub_deps(app.project.scope(), &deps);
    Ok(())
}

// ------------------------------------------------------------------------------------------------ class source

fn class_dialog(app: &mut FlowApp, ctx: &egui::Context) {
    let Some(mut d) = get::<ClassDialog>(ctx, "deps-class") else { return };
    let mut close = false;
    let mut submit = false;
    let libraries = model::available_libraries(&app.project);
    let error = d.touched.then(|| model::class_source_error(&app.project, &d.text, None)).flatten();
    let mut list_anchor = None;
    let dimmed = modal(ctx, "deps-class", Order::Middle, 538.0, 100.0, |ui, rect| {
        let x = rect.left() + 24.0;
        let right = rect.right() - 24.0;
        let w = right - x;
        text(ui, pos2(x, rect.top() + 34.0), Align2::LEFT_CENTER, "Add Custom Class Source", bold(14.0), TEXT);
        let pb = para(ui, x, rect.top() + 55.5, CLASS_TEXT, SUBTITLE, MUTED, w - 20.0, 20.0);
        let frect = Rect::from_min_size(pos2(x, pb + 19.5), vec2(w, 32.0));
        let fid = Id::new("deps-class-field");
        let mut t = d.text.clone();
        let resp = field(ui, frect, fid, &mut t, CLASS_HINT, MUTED, if error.is_some() { Border::Error } else { Border::Normal }, false, 10, 34);
        if resp.changed() { d.text = t; d.touched = true; d.list = true; }
        if resp.gained_focus() || resp.clicked() { d.list = true; }
        let ic = Rect::from_center_size(pos2(frect.right() - 14.5, frect.center().y), vec2(18.0, 18.0));
        let icon = if d.text.is_empty() { crate::studio::LUCIDE_CHEVRON_DOWN } else { crate::studio::LUCIDE_X };
        ui.painter().text(ic.center(), Align2::CENTER_CENTER, icon.to_string(), lucide(12.5), TEXT);
        let ir = ui.interact(ic, Id::new("deps-class-icon"), Sense::click());
        if ir.clicked() { if d.text.is_empty() { d.list = !d.list; } else { d.text.clear(); d.list = true; } }
        let mut y = frect.bottom();
        if let Some(e) = &error {
            text(ui, pos2(x + 10.0, y + 16.0), Align2::LEFT_CENTER, e, regular(NOTE), ERROR_TEXT);
            y += 23.5;
        }
        if d.list { list_anchor = Some(Rect::from_min_max(pos2(frect.left(), y), pos2(frect.right(), y))); }
        let (c, o) = buttons(ui, right, y + 20.0, "Add", "deps-class");
        if c { close = true; }
        if o { submit = true; }
        y + 20.0 + 32.0 + 26.0
    });
    if let Some(anchor) = list_anchor {
        let q = d.text.trim().to_lowercase();
        let items: Vec<&String> = libraries.iter().filter(|l| q.is_empty() || l.to_lowercase().contains(&q) || q == "package:").collect();
        if !items.is_empty() {
            let screen = ctx.content_rect();
            let list = Rect::from_min_size(pos2(anchor.left(), anchor.top() + 4.0), vec2(anchor.width(), (items.len() as f32 * 30.0 + 8.0).min(screen.bottom() - anchor.top() - 196.0).max(68.0)));
            let mut picked = None;
            let area = egui::Area::new(Id::new("deps-class-list")).order(Order::Tooltip).fixed_pos(list.min).show(ctx, |ui| {
                let (m, _) = ui.allocate_exact_size(list.size(), Sense::hover());
                ui.painter().rect(m, 8, PANEL, Stroke::new(1.0, CARD_BORDER), StrokeKind::Inside);
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(m.shrink2(vec2(4.0, 4.0))));
                egui::ScrollArea::vertical().id_salt("deps-class-list-scroll").max_height(m.height() - 8.0).show(&mut child, |ui| {
                    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                    for (k, l) in items.iter().enumerate() {
                        let (r, resp) = ui.allocate_exact_size(vec2(m.width() - 8.0, 30.0), Sense::click());
                        if resp.hovered() || (k == 0 && !ui.rect_contains_pointer(m)) { ui.painter().rect_filled(r, 4, MENU_HIGHLIGHT); }
                        ui.painter().text(pos2(r.left() + 13.0, r.center().y), Align2::LEFT_CENTER, l.as_str(), regular(BODY), TEXT);
                        if resp.clicked() { picked = Some((*l).clone()); }
                    }
                });
            });
            if let Some(l) = picked {
                d.text = l;
                d.list = false;
                d.touched = false;
                ctx.memory_mut(|m| m.surrender_focus(Id::new("deps-class-field")));
            } else if ctx.input(|i| i.pointer.any_click()) && ctx.input(|i| i.pointer.interact_pos()).is_some_and(|p| !area.response.rect.contains(p) && !(anchor.top() - 40.0..=anchor.top()).contains(&p.y)) {
                d.list = false;
            }
        }
    }
    if submit {
        d.touched = true;
        d.list = false;
        if model::class_source_error(&app.project, &d.text, None).is_none() {
            let mut all = model::class_sources(&app.project);
            all.push(d.text.trim().to_string());
            model::set_class_sources(app.project.scope(), &all);
            close = true;
            // The new row's field has the focus, as the original's.
            let i = all.len() - 1;
            ctx.memory_mut(|m| m.request_focus(Id::new(("deps-class", i))));
        }
    }
    if close || dimmed || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        put::<ClassDialog>(ctx, "deps-class", None);
        forget_height(ctx, "deps-class");
        return;
    }
    put(ctx, "deps-class", Some(d));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pub_dialog_text_follows_the_switches() {
        assert_eq!(current_version("provider: ^6.1.5+1"), Some("6.1.5+1".into()));
        assert_eq!(current_version("provider: any"), None);
        let d = PubDialog { text: "prov".into(), touched: true, ..Default::default() };
        assert_eq!(pub_error(&d), Some(model::VERSION_EMPTY.into()));
        let d = PubDialog { text: "mon_paquet:\n  git:\n    url: pas-une-url".into(), custom: true, touched: true, ..Default::default() };
        assert_eq!(pub_error(&d), Some(model::invalid_git("pas-une-url")));
    }
}
