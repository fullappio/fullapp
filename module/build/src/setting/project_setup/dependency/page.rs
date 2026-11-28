use crate::studio::FlowApp;
use crate::setting::project_setup::dependency::dialogs as dialogs;
use crate::setting::project_setup::dependency::model as model;
use fullapp_ui::control::*;
use egui::{pos2, vec2, Align2, Color32, Id, Rect, Sense, Stroke, StrokeKind, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};

pub const TAB_KEYS: [&str; 4] = ["build-setting-dependency-tab-libraries", "build-setting-dependency-tab-custom-pub", "build-setting-dependency-tab-class-sources", "build-setting-dependency-tab-used-pub"];

pub const TEAL: Role = Role::BuildSettingDependencyTeal;
pub const CHIP_FILL: Role = Role::BuildSettingDependencyChipFill;
pub const CHIP_EDGE: Role = Role::FormChipEdge;
pub const TABLE_RULE: Role = Role::FormRule;
pub const DANGER: Role = Role::IconDanger;

pub const LUCIDE_PLUS: char = '\u{e13d}';
pub const LUCIDE_INFO: char = '\u{e0f9}';
pub const LUCIDE_SEARCH: char = '\u{e151}';
pub const LUCIDE_ARROW_LEFT: char = '\u{e048}';
pub const LUCIDE_FILES: char = '\u{e0cf}';
pub const LUCIDE_TEXT_QUOTE: char = '\u{e49e}';
pub const LUCIDE_FILE_CODE: char = '\u{e0c3}';
pub const LUCIDE_PANEL_BOTTOM: char = '\u{e42c}';

const ROW_W: f32 = 1152.0;
const LIB_VERSION_X: f32 = 768.0;
const PUB_VERSION_X: f32 = 584.0;

#[derive(Clone, Default)]
pub struct Ui_ {
    pub adding: bool,
    pub query: String,
    pub versions: Option<usize>,
    pub version_query: String,
    pub version_focus: bool,
}
pub fn state(ctx: &egui::Context) -> Ui_ { ctx.data(|d| d.get_temp::<Ui_>(Id::new("deps-page"))).unwrap_or_default() }
pub fn set_state(ctx: &egui::Context, s: Ui_) { ctx.data_mut(|d| d.insert_temp(Id::new("deps-page"), s)); }

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    fullapp_ui::control::page(ui, "dependencies-scroll", |ui, card, x| content(app, ui, card, x));
    dialogs::show(app, &ctx);
    draw_error_toast(&ctx);
    fullapp_ui::control::draw_page_toast(&ctx);
}

fn content(app: &mut FlowApp, ui: &mut Ui, card: Rect, x: f32) {
    let top = ui.cursor().min.y;
    header(ui, x, &t!("build-setting-dependency-title"), None, &t!("build-setting-dependency-subtitle"));
    status(app, ui, card.right() - INSET, top + 60.0);
    let tab = app.schema.settings_tabs.get("Project Dependencies").copied().unwrap_or(0).min(3);
    let count = model::library_deps(&app.project).len();
    if let Some(t) = tabs(ui, x, tab, count) {
        app.schema.settings_tabs.insert("Project Dependencies".into(), t);
        let mut s = state(ui.ctx());
        s.adding = false;
        s.versions = None;
        set_state(ui.ctx(), s);
    }
    match tab {
        0 => libraries(app, ui, x),
        1 => pub_dependencies(app, ui, x),
        2 => class_sources(app, ui, x),
        _ => used_packages(app, ui, x),
    }
    space(ui, 24.0);
}

fn status(app: &mut FlowApp, ui: &mut Ui, right: f32, cy: f32) {
    if model::up_to_date(&app.project) {
        let t = text(ui, pos2(right, cy), Align2::RIGHT_CENTER, &t!("build-setting-dependency-up-to-date"), regular(BODY), color(ui, Role::FormTextMuted));
        text(ui, pos2(t.left() - 10.5, cy), Align2::CENTER_CENTER, &crate::studio::LUCIDE_CIRCLE_CHECK.to_string(), lucide(12.5), color(ui, TEAL));
        return;
    }
    let galley = ui.painter().layout_no_wrap(t!("build-setting-dependency-update"), regular(BODY), color(ui, Role::FormText));
    let rect = Rect::from_min_max(pos2(right - galley.size().x - 54.0, cy - 16.0), pos2(right, cy + 16.0));
    let id = Id::new("deps-update");
    let resp = ui.interact(rect, id, Sense::click());
    let p = ui.painter();
    p.rect(rect, 6, if resp.hovered() { color(ui, Role::FormHover) } else { Color32::TRANSPARENT }, Stroke::new(1.0, color(ui, Role::FormFieldEdge)), StrokeKind::Inside);
    p.text(pos2(rect.left() + 23.0, cy), Align2::CENTER_CENTER, fullapp_ui::control::icon::REFRESH_CW.to_string(), lucide(12.5), color(ui, Role::FormText));
    p.galley(pos2(rect.left() + 38.0, cy - galley.size().y / 2.0), galley, color(ui, Role::FormText));
    tip_below(ui, id, rect, &t!("build-setting-dependency-update-tip"));
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if resp.clicked() { update_dependencies(app); }
}

pub fn update_dependencies(app: &mut FlowApp) {
    if !model::offline() { app.reload_projects(); }
    let libraries: Vec<crate::core::model::Project> = model::catalog(&app.projects, &app.project).into_iter().map(|e| e.project.clone()).collect();
    for lib in &libraries { model::refresh_library(app.project.scope(), lib); }
    for dep in model::pub_deps(&app.project) { if dep.source.is_empty() { let _ = model::versions(None, &dep.name); } }
    model::mark_resolved(app.project.scope());
}

fn tabs(ui: &mut Ui, x: f32, current: usize, libraries: usize) -> Option<usize> {
    space(ui, 14.0);
    let r = row(ui, 48.0);
    let cy = r.top() + 22.0;
    let mut tx = x + 12.0;
    let mut clicked = None;
    for (i, key) in TAB_KEYS.iter().enumerate() {
        let name = fullapp_i18n::tr(&crate::LOCALE, key);
        let on = i == current;
        let font = if on { semibold(BODY) } else { regular(BODY) };
        let galley = ui.painter().layout_no_wrap(name, font, if on { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) });
        let mut w = galley.size().x;
        let id = Id::new(("deps-tab", i));
        let mut hit = Rect::from_min_size(pos2(tx, r.top()), vec2(w, r.height()));
        if i == 0 && libraries > 0 {
            let c = ui.painter().layout_no_wrap(libraries.to_string(), regular(NOTE), color(ui, Role::FormTextMuted));
            let cw = c.size().x;
            ui.painter().galley(pos2(tx + w + 7.5, cy - c.size().y / 2.0), c, color(ui, Role::FormTextMuted));
            w += 7.5 + cw;
            hit = Rect::from_min_size(pos2(tx, r.top()), vec2(w, r.height()));
        }
        let resp = ui.interact(hit, id, Sense::click());
        let ink = if on || resp.hovered() { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) };
        ui.painter().galley_with_override_text_color(pos2(tx, cy - galley.size().y / 2.0), galley, ink);
        if on { ui.painter().rect_filled(Rect::from_min_max(pos2(tx, r.bottom() - 3.0), pos2(tx + w, r.bottom() - 1.0)), 1, color(ui, Role::FormAccent)); }
        if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        if resp.clicked() && !on { clicked = Some(i); }
        tx += w + 24.0;
    }
    clicked
}

pub fn text_button(ui: &mut Ui, rect: Rect, label_text: &str, id: Id, primary: bool) -> bool {
    let look = if primary { ButtonLook::project_setup_filled() } else { ButtonLook::outlined() };
    button_look(ui, rect, '\0', label_text, id, true, semibold(BODY), look).clicked()
}

fn add_button(ui: &mut Ui, x: f32, label_text: &str, id: Id) -> bool {
    let white = color(ui, Role::AccentText);
    let galley = ui.painter().layout_no_wrap(label_text.to_string(), regular(BODY), white);
    let r = row(ui, 32.0);
    let rect = Rect::from_min_size(pos2(x, r.top()), vec2(galley.size().x + 52.0, 32.0));
    let resp = ui.interact(rect, id, Sense::click());
    let p = ui.painter();
    p.rect_filled(rect, 6, if resp.hovered() { color(ui, Role::FormAccent).gamma_multiply(0.9) } else { color(ui, Role::FormAccent) });
    p.text(pos2(rect.left() + 22.0, rect.center().y), Align2::CENTER_CENTER, LUCIDE_PLUS.to_string(), lucide(13.0), white);
    p.galley(pos2(rect.left() + 37.0, rect.center().y - galley.size().y / 2.0), galley, white);
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp.clicked()
}

fn table(ui: &mut Ui, x: f32, second: (f32, &str), rows: usize, h: f32) -> Vec<Rect> {
    let name = t!("build-setting-dependency-name");
    let r = row(ui, 36.0 + rows as f32 * h);
    let rect = Rect::from_min_max(pos2(x, r.top()), pos2(x + ROW_W, r.bottom()));
    let p = ui.painter();
    p.rect_stroke(rect, 8, Stroke::new(1.0, color(ui, Role::FormCardEdge)), StrokeKind::Inside);
    let head = r.top() + 18.0;
    p.text(pos2(x + 16.0, head), Align2::LEFT_CENTER, name, regular(NOTE), color(ui, Role::FormTextMuted));
    p.text(pos2(x + second.0, head), Align2::LEFT_CENTER, second.1, regular(NOTE), color(ui, Role::FormTextMuted));
    let mut out = vec![];
    for i in 0..rows {
        let top = r.top() + 36.0 + i as f32 * h;
        p.hline((x + 1.0)..=(x + ROW_W - 1.0), top - 0.5, Stroke::new(1.0, color(ui, TABLE_RULE)));
        out.push(Rect::from_min_max(pos2(x, top), pos2(x + ROW_W, top + h)));
    }
    out
}

pub fn row_icon(ui: &mut Ui, center: egui::Pos2, glyph: char, id: Id, tooltip: &str, danger: bool) -> bool {
    let resp = icon_box(ui, center, glyph, id, IconLook::DEPENDENCIES, danger);
    tip_below(ui, id, Rect::from_center_size(center, vec2(28.0, 28.0)), tooltip);
    resp.clicked()
}

fn count_chip(ui: &mut Ui, x: f32, cy: f32, label_text: &str, count: usize, id: Id, clip: Rect) -> (Rect, bool) {
    let l = ui.painter().layout_no_wrap(label_text.to_string(), regular(NOTE), color(ui, Role::FormTextMuted));
    let c = ui.painter().layout_no_wrap(count.to_string(), semibold(NOTE), color(ui, Role::FormText));
    let w = l.size().x + 4.5 + c.size().x + 18.0;
    let rect = Rect::from_min_size(pos2(x, cy - 10.0), vec2(w, 20.0));
    let resp = ui.interact(rect.intersect(clip), id, Sense::click());
    let p = ui.painter().with_clip_rect(clip);
    p.rect(rect, 10, if resp.hovered() { color(ui, Role::FormHover) } else { color(ui, CHIP_FILL) }, Stroke::new(1.0, color(ui, CHIP_EDGE)), StrokeKind::Inside);
    let lw = l.size().x;
    p.galley(pos2(rect.left() + 9.0, cy - l.size().y / 2.0), l, color(ui, Role::FormTextMuted));
    p.galley(pos2(rect.left() + 9.0 + lw + 4.5, cy - c.size().y / 2.0), c, color(ui, Role::FormText));
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    (rect, resp.clicked())
}

fn fade(ui: &Ui, right: f32, top: f32, bottom: f32) {
    let mut mesh = egui::Mesh::default();
    let bg = color(ui, Role::FormSurface);
    let clear = Color32::from_rgba_unmultiplied(bg.r(), bg.g(), bg.b(), 0);
    let l = right - 22.0;
    mesh.colored_vertex(pos2(l, top), clear);
    mesh.colored_vertex(pos2(right, top), bg);
    mesh.colored_vertex(pos2(right, bottom), bg);
    mesh.colored_vertex(pos2(l, bottom), clear);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(egui::Shape::mesh(mesh));
}

fn libraries(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    let deps = model::library_deps(&app.project);
    let mut s = state(ui.ctx());
    if deps.is_empty() {
        space(ui, 27.5);
    } else {
        space(ui, 16.0);
        let rows = table(ui, x, (LIB_VERSION_X, t!("build-setting-dependency-version").as_str()), deps.len(), 44.0);
        let mut remove = None;
        for (i, (dep, r)) in deps.iter().zip(rows).enumerate() {
            if library_row(app, ui, x, i, dep, r, &mut s) { remove = Some(i); }
        }
        if let Some(i) = remove {
            model::remove_library(app.project.scope(), i);
            s.versions = None;
        }
        space(ui, 13.0);
    }
    if s.adding {
        add_library_picker(app, ui, x, &mut s);
    } else if add_button(ui, x, &t!("build-setting-dependency-add-library"), Id::new("deps-add-library")) {
        s.adding = true;
        s.query.clear();
        ui.memory_mut(|m| m.request_focus(Id::new("deps-add-library-field")));
        if !model::offline() { app.reload_projects(); }
    }
    set_state(ui.ctx(), s);
}

fn library_row(app: &mut FlowApp, ui: &mut Ui, x: f32, i: usize, dep: &model::LibraryDep, r: Rect, s: &mut Ui_) -> bool {
    let cy = r.center().y;
    let content = model::vendored(&app.project, &dep.id).unwrap_or_default();
    let name = text(ui, pos2(x + 20.0, cy), Align2::LEFT_CENTER, &dep.name, semibold(BODY), color(ui, Role::FormText));
    let link = Rect::from_center_size(pos2(name.right() + 9.5, cy), vec2(16.0, 16.0));
    let lid = Id::new(("deps-lib-open", i));
    let lresp = ui.interact(link, lid, Sense::click());
    ui.painter().text(link.center(), Align2::CENTER_CENTER, crate::studio::LUCIDE_EXTERNAL_LINK.to_string(), lucide(11.0), if lresp.hovered() { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) });
    tip_below(ui, lid, link, &t!("build-setting-dependency-open-library"));
    if lresp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if lresp.clicked() { open_project(app, ui.ctx(), &dep.id); }
    let details = t!("build-setting-dependency-view-details");
    let vd = ui.painter().layout_no_wrap(details.clone(), semibold(BODY), color(ui, Role::FormText));
    let button = Rect::from_min_size(pos2(name.right() + 25.0, cy - 15.0), vec2(vd.size().x + 30.0, 30.0));
    if text_button(ui, button, &details, Id::new(("deps-lib-details", i)), false) {
        dialogs::open_details(ui.ctx(), &dep.id, true, None);
    }
    let version_x = x + LIB_VERSION_X;
    let clip = Rect::from_min_max(pos2(button.right(), r.top()), pos2(version_x - 15.0, r.bottom()));
    let mut cx = button.right() + 9.0;
    let counts = [(t!("build-setting-dependency-pages"), content.pages.len()), (t!("build-setting-dependency-custom-widgets"), content.widgets().len()), (t!("build-setting-dependency-custom-actions"), content.actions().len()),
        (t!("build-setting-dependency-snippets"), content.snippets.len())];
    for (k, (label_text, count)) in counts.into_iter().enumerate() {
        let (cr, clicked) = count_chip(ui, cx, cy, &label_text, count, Id::new(("deps-lib-chip", i, k)), clip);
        if clicked { dialogs::open_details(ui.ctx(), &dep.id, true, Some(k)); }
        cx = cr.right() + 6.0;
    }
    if cx > clip.right() { fade(ui, clip.right(), r.top() + 1.0, r.bottom() - 1.0); }
    let shown = if dep.version.is_empty() { model::CURRENT.to_string() } else { dep.version.clone() };
    let g = ui.painter().layout_no_wrap(shown.clone(), regular(BODY), color(ui, Role::FormText));
    let vbox = Rect::from_min_size(pos2(version_x, cy - 13.0), vec2(g.size().x + 37.0, 26.0));
    let vid = Id::new(("deps-lib-version", i));
    let vresp = ui.interact(vbox, vid, Sense::click());
    let open = s.versions == Some(i);
    ui.painter().rect(vbox, 6, if vresp.hovered() || open { color(ui, Role::FormHover) } else { Color32::TRANSPARENT }, Stroke::new(1.0, color(ui, Role::FormFieldEdge)), StrokeKind::Inside);
    ui.painter().galley(pos2(vbox.left() + 7.0, cy - g.size().y / 2.0), g, color(ui, Role::FormText));
    ui.painter().text(pos2(vbox.right() - 13.0, cy + 0.5), Align2::CENTER_CENTER, crate::studio::LUCIDE_CHEVRON_DOWN.to_string(), lucide(11.5), color(ui, Role::FormText));
    if vresp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if vresp.clicked() {
        s.versions = if open { None } else { Some(i) };
        s.version_query.clear();
        s.version_focus = !open;
    }
    if s.version_focus && !ui.input(|i| i.pointer.any_down() || i.pointer.any_released()) {
        s.version_focus = false;
        ui.memory_mut(|m| m.request_focus(Id::new("deps-version-search")));
    }
    if s.versions == Some(i) { version_list(app, ui, i, dep, vbox, s); }
    row_icon(ui, pos2(r.right() - 30.0, cy), crate::studio::LUCIDE_TRASH, Id::new(("deps-lib-remove", i)), &t!("build-setting-dependency-remove-library"), true)
}

pub fn open_project(app: &mut FlowApp, ctx: &egui::Context, id: &str) {
    if !model::offline() { app.reload_projects(); }
    let found = model::catalog(&app.projects, &app.project).into_iter().find(|e| model::project_id(&e.project).as_deref() == Some(id)).map(|e| (e.project.clone(), e.path.clone()));
    match found {
        Some((project, path)) => app.open_project(project, Some(path)),
        None => show_error(ctx, &t!("build-setting-dependency-library-missing")),
    }
}

fn version_list(app: &mut FlowApp, ui: &mut Ui, i: usize, dep: &model::LibraryDep, anchor: Rect, s: &mut Ui_) {
    let library = model::catalog(&app.projects, &app.project).into_iter().find(|e| model::project_id(&e.project).as_deref() == Some(dep.id.as_str())).map(|e| e.project.clone());
    let mut versions: Vec<String> = library.as_ref().map(model::published_versions).unwrap_or_default();
    if !versions.contains(&dep.version) && dep.version != model::CURRENT && !dep.version.is_empty() { versions.insert(0, dep.version.clone()); }
    let q = s.version_query.trim().to_string();
    let mut items: Vec<String> = vec![];
    if q.is_empty() || model::CURRENT.contains(q.as_str()) { items.push(model::CURRENT.into()); }
    if q.is_empty() {
        items.extend(versions.iter().cloned());
    } else {
        let common = |v: &str| v.chars().zip(q.chars()).take_while(|(a, b)| a == b).count();
        let mut sorted: Vec<(usize, usize, String)> = versions.iter().enumerate().map(|(k, v)| (common(v), k, v.clone())).collect();
        sorted.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        items.extend(sorted.into_iter().map(|t| t.2));
    }
    let rows_shown = items.len().clamp(1, 4) as f32;
    let menu = Rect::from_min_size(pos2(anchor.left() + 1.0, anchor.bottom() + 10.0), vec2(198.0, 46.0 + rows_shown * 32.0 + 2.0));
    let mut picked = None;
    let mut close = false;
    let area = egui::Area::new(Id::new("deps-version-menu")).order(egui::Order::Foreground).fixed_pos(menu.min).show(ui.ctx(), |ui| {
        let (m, _) = ui.allocate_exact_size(menu.size(), Sense::click());
        let p = ui.painter();
        p.add(egui::epaint::Shadow { offset: [0, 4], blur: 12, spread: 0, color: color(ui, Role::BuildSettingDependencyShadow) }.as_shape(m, 8));
        p.rect(m, 8, color(ui, Role::FormSurface), Stroke::new(1.0, color(ui, Role::FormFieldEdge)), StrokeKind::Inside);
        let search = Rect::from_min_size(m.min + vec2(4.0, 4.0), vec2(m.width() - 8.0, 31.0));
        let sid = Id::new("deps-version-search");
        let focused = ui.memory(|mem| mem.has_focus(sid));
        field_frame(ui, search, focused, Border::Normal);
        ui.painter().text(pos2(search.left() + 15.5, search.center().y), Align2::CENTER_CENTER, LUCIDE_SEARCH.to_string(), lucide(12.0), color(ui, Role::FormTextMuted));
        let te = egui::TextEdit::singleline(&mut s.version_query).id(sid).frame(false).font(regular(BODY)).text_color(color(ui, Role::FormText))
            .margin(egui::Margin { left: 30, right: 26, top: 0, bottom: 0 }).vertical_align(egui::Align::Center)
            .hint_text(egui::RichText::new(t!("build-setting-dependency-search-versions")).color(color(ui, Role::FormTextMuted)).font(regular(BODY)));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(search));
        child.add_sized(search.size(), te);
        if !s.version_query.is_empty() {
            let x = Rect::from_center_size(pos2(search.right() - 20.0, search.center().y), vec2(18.0, 18.0));
            ui.painter().text(x.center(), Align2::CENTER_CENTER, crate::studio::LUCIDE_X.to_string(), lucide(12.0), color(ui, Role::FormTextMuted));
            if ui.interact(x, Id::new("deps-version-clear"), Sense::click()).clicked() { s.version_query.clear(); }
        }
        let list = Rect::from_min_max(pos2(m.left() + 4.0, search.bottom() + 6.0), pos2(m.right() - 4.0, m.bottom() - 4.0));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(list));
        egui::ScrollArea::vertical().id_salt("deps-version-scroll").max_height(list.height()).show(&mut child, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            for (k, v) in items.iter().enumerate() {
                let (r, resp) = ui.allocate_exact_size(vec2(list.width(), 32.0), Sense::click());
                if resp.hovered() { ui.painter().rect_filled(r.shrink2(vec2(0.0, 1.0)), 4, color(ui, Role::FormHover)); }
                let t = ui.painter().text(pos2(r.left() + 7.0, r.center().y), Align2::LEFT_CENTER, v, regular(BODY), color(ui, Role::FormText));
                if v == model::CURRENT {
                    let c = ui.painter().text(pos2(t.right() + 10.5, r.center().y), Align2::CENTER_CENTER, LUCIDE_INFO.to_string(), lucide(12.0), color(ui, Role::FormText));
                    tip_right(ui, Id::new("deps-version-current-tip"), c.expand(3.0), &format!("{}\n\n{}", t!("build-setting-dependency-current-tip-1"), t!("build-setting-dependency-current-tip-2")));
                }
                if *v == dep.version || (dep.version.is_empty() && v == model::CURRENT) {
                    ui.painter().text(pos2(r.right() - 14.0, r.center().y), Align2::CENTER_CENTER, icon::CHECK.to_string(), lucide(13.0), color(ui, Role::FormText));
                }
                if resp.clicked() { picked = Some(k); }
            }
        });
    });
    let pointer = ui.input(|inp| inp.pointer.interact_pos());
    let outside = ui.input(|inp| inp.pointer.any_click()) && pointer.is_some_and(|p| !area.response.rect.contains(p) && !anchor.contains(p));
    if outside || ui.input(|inp| inp.key_pressed(egui::Key::Escape)) { close = true; }
    if let Some(k) = picked {
        let version = items[k].clone();
        close = true;
        match library {
            Some(lib) => if let Err(e) = model::set_library_version(app.project.scope(), i, &lib, &version) { show_error(ui.ctx(), &e); },
            None => show_error(ui.ctx(), &t!("build-setting-dependency-library-versions-missing")),
        }
    }
    if close { s.versions = None; }
}

fn add_library_picker(app: &mut FlowApp, ui: &mut Ui, x: f32, s: &mut Ui_) {
    let r = row(ui, 32.0);
    let field = Rect::from_min_max(pos2(x, r.top()), pos2(x + ROW_W - 150.0, r.bottom()));
    let add = Rect::from_min_size(pos2(field.right() + 9.0, r.top()), vec2(56.0, 32.0));
    let cancel = Rect::from_min_max(pos2(add.right() + 9.0, r.top()), pos2(x + ROW_W, r.bottom()));
    let fid = Id::new("deps-add-library-field");
    let focused = ui.memory(|m| m.has_focus(fid));
    dialogs::frame(ui, field, focused, Border::Normal, color(ui, Role::BuildSettingDependencyPickerFill));
    let te = egui::TextEdit::singleline(&mut s.query).id(fid).frame(false).font(regular(BODY)).text_color(color(ui, Role::FormText))
        .margin(egui::Margin { left: 9, right: 36, top: 0, bottom: 0 }).vertical_align(egui::Align::Center)
        .hint_text(egui::RichText::new(t!("build-setting-dependency-add-library-hint")).color(color(ui, Role::FormText)).font(regular(BODY)));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(field));
    let resp = child.add_sized(field.size(), te);
    let icon = if s.query.is_empty() { crate::studio::LUCIDE_CHEVRON_DOWN } else { crate::studio::LUCIDE_X };
    let ic = Rect::from_center_size(pos2(field.right() - 14.0, field.center().y), vec2(18.0, 18.0));
    ui.painter().text(ic.center(), Align2::CENTER_CENTER, icon.to_string(), lucide(12.5), color(ui, Role::FormTextMuted));
    if !s.query.is_empty() && ui.interact(ic, Id::new("deps-add-library-clear"), Sense::click()).clicked() { s.query.clear(); }
    let entries: Vec<(String, String, usize)> = model::catalog(&app.projects, &app.project).into_iter().enumerate()
        .map(|(k, e)| (e.project.name.clone(), model::project_id(&e.project).unwrap_or_default(), k)).collect();
    let q = s.query.trim().to_lowercase();
    let shown: Vec<&(String, String, usize)> = entries.iter().filter(|(n, id, _)| q.is_empty() || n.to_lowercase().contains(&q) || id.to_lowercase().contains(&q)).collect();
    let mut chosen: Option<usize> = None;
    let open_list = focused || resp.has_focus();
    if open_list && !shown.is_empty() {
        let list = Rect::from_min_size(pos2(field.left() + 1.0, field.bottom() + 5.5), vec2(field.width() - 1.0, shown.len() as f32 * 30.0 + 7.0));
        egui::Area::new(Id::new("deps-add-library-list")).order(egui::Order::Foreground).fixed_pos(list.min).show(ui.ctx(), |ui| {
            let (m, _) = ui.allocate_exact_size(list.size(), Sense::hover());
            ui.painter().rect(m, 8, color(ui, Role::FormSurface), Stroke::new(1.0, color(ui, Role::FormCardEdge)), StrokeKind::Inside);
            for (k, (name, id, index)) in shown.iter().enumerate() {
                let item = Rect::from_min_size(pos2(m.left() + 4.0, m.top() + 3.5 + k as f32 * 30.0), vec2(m.width() - 8.0, 30.0));
                let r = ui.interact(item, Id::new(("deps-add-library-item", k)), Sense::click());
                if r.hovered() { ui.painter().rect_filled(item, 4, color(ui, Role::FormHover)); ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
                ui.painter().text(pos2(item.left() + 12.0, item.center().y), Align2::LEFT_CENTER, name, regular(BODY), color(ui, Role::FormText));
                ui.painter().text(pos2(item.right() - 20.0, item.center().y), Align2::RIGHT_CENTER, id, regular(14.0), color(ui, Role::FormTextMuted));
                if r.is_pointer_button_down_on() || r.clicked() { chosen = Some(*index); }
            }
        });
    }
    if text_button(ui, add, &t!("add"), Id::new("deps-add-library-add"), true) || (resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) {
        let typed = s.query.trim().to_string();
        let found = entries.iter().find(|(n, id, _)| !typed.is_empty() && (id == &typed || n == &typed)).map(|e| e.2);
        match found {
            Some(index) => chosen = Some(index),
            None => show_error(ui.ctx(), model::LIBRARY_FAILED),
        }
    }
    if text_button(ui, cancel, &t!("cancel"), Id::new("deps-add-library-cancel"), false) || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        s.adding = false;
        s.query.clear();
    }
    if let Some(index) = chosen {
        let library = model::catalog(&app.projects, &app.project)[index].project.clone();
        match model::add_library(app.project.scope(), &library) {
            Ok(_) => {
                s.adding = false;
                s.query.clear();
                ui.memory_mut(|m| m.surrender_focus(fid));
                dialogs::open_details_later(ui.ctx(), &model::project_id(&library).unwrap_or_default());
            }
            Err(e) => show_error(ui.ctx(), &e),
        }
    }
}

fn pub_dependencies(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    let deps = model::pub_deps(&app.project);
    if deps.is_empty() {
        space(ui, 27.5);
    } else {
        space(ui, 16.0);
        let rows = table(ui, x, (PUB_VERSION_X, t!("build-setting-dependency-version").as_str()), deps.len(), 44.0);
        let mut remove = None;
        for (i, (dep, r)) in deps.iter().zip(rows).enumerate() {
            let cy = r.center().y;
            text(ui, pos2(x + 21.0, cy), Align2::LEFT_CENTER, &dep.name, semibold(BODY), color(ui, Role::FormText));
            text(ui, pos2(x + PUB_VERSION_X + 3.0, cy), Align2::LEFT_CENTER, &dep.version_label(), regular(BODY), color(ui, Role::FormTextMuted));
            if row_icon(ui, pos2(r.right() - 58.0, cy), crate::studio::LUCIDE_PENCIL, Id::new(("deps-pub-edit", i)), &t!("build-setting-dependency-edit-dependency"), false) {
                dialogs::open_pub(ui.ctx(), Some((i, dep.clone())));
            }
            if row_icon(ui, pos2(r.right() - 30.0, cy), crate::studio::LUCIDE_TRASH, Id::new(("deps-pub-remove", i)), &t!("build-setting-dependency-remove-dependency"), true) { remove = Some(i); }
        }
        if let Some(i) = remove {
            let mut deps = deps;
            deps.remove(i);
            model::set_pub_deps(app.project.scope(), &deps);
        }
        space(ui, 13.0);
    }
    if add_button(ui, x, &t!("build-setting-dependency-add-pub"), Id::new("deps-add-pub")) { dialogs::open_pub(ui.ctx(), None); }
}

fn class_sources(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    let sources = model::class_sources(&app.project);
    space(ui, 24.0);
    let mut remove = None;
    for (i, uri) in sources.iter().enumerate() {
        let r = row(ui, 31.5);
        let id = Id::new(("deps-class", i));
        let shown = draft(ui, id, uri);
        let error = (shown != *uri).then(|| model::class_source_error(&app.project, &shown, Some(i))).flatten();
        let e = edit_draft(ui, Rect::from_min_size(pos2(x, r.top()), vec2(600.0, 31.5)), id, uri, "", any, if error.is_some() { Border::Error } else { Border::Normal });
        let left = e.left || (!e.focused && e.text != *uri);
        if left || e.enter {
            if model::class_source_error(&app.project, &e.text, Some(i)).is_none() && e.text.trim() != uri {
                let mut all = sources.clone();
                all[i] = e.text.trim().to_string();
                model::set_class_sources(app.project.scope(), &all);
            } else if let Some(err) = model::class_source_error(&app.project, &e.text, Some(i)).filter(|_| e.text.trim() != uri) {
                show_error(ui.ctx(), &t!("build-setting-dependency-not-saved", text = e.text.trim(), error = err.to_string()));
            }
            if e.enter { ui.memory_mut(|m| m.surrender_focus(id)); }
            ui.ctx().data_mut(|d| d.remove::<String>(id.with("draft")));
        }
        let error = error.filter(|_| !left);
        if row_icon(ui, pos2(x + ROW_W - 26.0, r.center().y + 3.0), crate::studio::LUCIDE_TRASH, Id::new(("deps-class-remove", i)), &t!("build-setting-dependency-remove-class"), true) { remove = Some(i); }
        if let Some(err) = &error {
            let r = row(ui, 20.0);
            text(ui, pos2(x + 10.0, r.center().y), Align2::LEFT_CENTER, err, regular(NOTE), color(ui, Role::ErrorText));
        }
        space(ui, 22.0);
    }
    if let Some(i) = remove {
        let mut all = sources;
        all.remove(i);
        model::set_class_sources(app.project.scope(), &all);
    }
    if add_button(ui, x, &t!("build-setting-dependency-add-class"), Id::new("deps-add-class")) { dialogs::open_class(ui.ctx()); }
}

fn used_packages(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    let used = model::used_packages(&app.project);
    space(ui, 16.0);
    let rows = table(ui, x, (PUB_VERSION_X, t!("build-setting-dependency-version").as_str()), used.len(), 45.0);
    for (i, ((name, version), r)) in used.iter().zip(rows).enumerate() {
        let cy = r.center().y;
        let t = text(ui, pos2(x + 20.0, cy), Align2::LEFT_CENTER, name, semibold(BODY), color(ui, Role::FormText));
        let bundled = version == "Bundled" || version == "Git" || version == "SDK";
        if !bundled {
            let link = Rect::from_center_size(pos2(t.right() + 9.5, cy), vec2(16.0, 16.0));
            let id = Id::new(("deps-used-link", i));
            let resp = ui.interact(link, id, Sense::click());
            ui.painter().text(link.center(), Align2::CENTER_CENTER, crate::studio::LUCIDE_EXTERNAL_LINK.to_string(), lucide(11.0), if resp.hovered() { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) });
            if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
            if resp.clicked() { ui.ctx().open_url(egui::OpenUrl::new_tab(format!("https://pub.dev/packages/{name}"))); }
        }
        text(ui, pos2(x + PUB_VERSION_X + 2.0, cy), Align2::LEFT_CENTER, version, regular(BODY), if bundled { color(ui, Role::FormTextMuted) } else { color(ui, Role::FormText) });
    }
}

pub fn tip_below(ui: &Ui, id: Id, target: Rect, tip_text: &str) {
    tip_below_at(ui, id, target, tip_text, target.center().y + 24.0);
}
pub fn tip_below_at(ui: &Ui, id: Id, target: Rect, tip_text: &str, top: f32) {
    tip_with(ui, id, target, tip_text, TipStyle::DEPENDENCIES.at(TipPlace::Top(top)));
}
pub fn tip_right(ui: &Ui, id: Id, target: Rect, tip_text: &str) {
    tip_with(ui, id, target, tip_text, TipStyle::DEPENDENCIES.at(TipPlace::RightAt(target.center().y - 36.0)));
}

pub fn show_error(ctx: &egui::Context, message: &str) {
    let now = ctx.input(|i| i.time);
    ctx.data_mut(|d| d.insert_temp(Id::new("deps-error-toast"), (message.to_string(), now)));
}
fn draw_error_toast(ctx: &egui::Context) {
    let Some((message, since)) = ctx.data(|d| d.get_temp::<(String, f64)>(Id::new("deps-error-toast"))) else { return };
    let now = ctx.input(|i| i.time);
    if now - since > 4.0 { ctx.data_mut(|d| d.remove::<(String, f64)>(Id::new("deps-error-toast"))); return; }
    ctx.request_repaint();
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, Id::new("deps-error-toast-layer")));
    let mut job = egui::text::LayoutJob::simple(message, regular(BODY), color(ctx, Role::FormText), 290.0);
    for s in &mut job.sections { s.format.line_height = Some(19.0); }
    let galley = ctx.fonts_mut(|f| f.layout_job(job));
    let screen = ctx.content_rect();
    let size = vec2(358.0, galley.size().y + 22.0);
    let rect = Rect::from_min_size(pos2(screen.right() - size.x - 17.0, screen.bottom() - 45.0 - size.y), size);
    painter.add(egui::epaint::Shadow { offset: [0, 4], blur: 12, spread: 0, color: color(ctx, Role::BuildSettingDependencyToastShadow) }.as_shape(rect, 8));
    painter.rect(rect, 8, color(ctx, Role::FormSurface), Stroke::new(1.0, color(ctx, Role::BuildSettingDependencyToastEdge)), StrokeKind::Inside);
    painter.text(pos2(rect.left() + 19.5, rect.top() + 21.0), Align2::CENTER_CENTER, crate::studio::LUCIDE_CIRCLE_ALERT.to_string(), lucide(14.0), color(ctx, DANGER));
    painter.galley(pos2(rect.left() + 37.0, rect.top() + 11.5), galley, color(ctx, Role::FormText));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gate::audit::ui_test::{click, frame};

    fn app(ctx: &egui::Context) -> FlowApp {
        let mut app = FlowApp::for_test_sample(ctx);
        app.open_project(crate::core::model::project_from_template("Blank", "mytesta"), None);
        app.left = crate::studio::LeftTab::Settings;
        app.schema.settings_sel = crate::setting::SECTIONS.iter().position(|s| s.name == "Project Dependencies").unwrap();
        app
    }

    #[test]
    fn the_page_adds_and_removes_libraries_pub_dependencies_and_class_sources() {
        let ctx = egui::Context::default();
        let mut app = app(&ctx);
        let size = [1600.0, 1000.0];
        let mut lib = crate::setting::project_setup::dependency::model::tests_support::library();
        crate::setting::project_setup::dependency::model::publish(&mut lib, "0.1.0", "").unwrap();
        app.projects.push(crate::studio::ProjectEntry { path: "lib.json".into(), project: lib });
        click(&ctx, &mut app, size, "Add Library");
        frame(&ctx, &mut app, size, vec![]);
        click(&ctx, &mut app, size, "Audio Waveform Display");
        assert_eq!(model::library_deps(&app.project).len(), 1);
        for _ in 0..40 { frame(&ctx, &mut app, size, vec![]); }
        assert!(dialogs::details_open(&ctx));
        dialogs::close_all(&ctx);
        frame(&ctx, &mut app, size, vec![]);
        assert!(!model::up_to_date(&app.project));
        click(&ctx, &mut app, size, "Update Dependencies");
        assert!(model::up_to_date(&app.project));
        click(&ctx, &mut app, size, &crate::studio::LUCIDE_TRASH.to_string());
        assert!(model::library_deps(&app.project).is_empty(), "the bin removes the library");
        click(&ctx, &mut app, size, "Custom Class Sources");
        click(&ctx, &mut app, size, "Add Custom Class Source");
        dialogs::set_class_text(&ctx, "package:intl/locale.dart");
        frame(&ctx, &mut app, size, vec![]);
        click(&ctx, &mut app, size, "Add");
        assert_eq!(model::class_sources(&app.project), vec!["package:intl/locale.dart".to_string()]);
        click(&ctx, &mut app, size, &crate::studio::LUCIDE_TRASH.to_string());
        assert!(model::class_sources(&app.project).is_empty(), "the bin removes the class source");
    }
}
