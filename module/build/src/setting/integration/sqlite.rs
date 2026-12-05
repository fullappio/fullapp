pub use fullapp_build_core::setting::integration::sqlite::*;
use crate::studio::FlowApp;
use crate::core::model::Project;
use crate::core::project_setting as setting;
use fullapp_ui::control::{self as kit, regular, icon, lucide, semibold, space, text, Border, FieldOptions, BODY, NOTE};
use egui::{pos2, vec2, Align2, Color32, Id, Key, Rect, Sense, Stroke, StrokeKind, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let mut v: View = fullapp_ui::control::get(&ctx, VIEW);
    kit::page(ui, "sqlite-scroll", |ui, card, x| content(app, ui, &mut v, card, x));
    fullapp_ui::control::set(&ctx, VIEW, v);
    overlays(app, &ctx);
    fullapp_ui::control::toasts(&ctx);
}

pub fn body(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    let ctx = ui.ctx().clone();
    let mut v: View = fullapp_ui::control::get(&ctx, VIEW);
    let right = ui.max_rect().right().min(x + fullapp_ui::control::WIDE);
    kit::fold_card(ui, Id::new("sqlite-database"), x, right, &t!("build-setting-sqlite-database"), Some(t!("build-setting-sqlite-name-your-local-database").as_str()), |ui, top| {
        database(app, ui, &mut v, x + 24.0, right - 40.0, top);
    });
    kit::space(ui, 14.0);
    let r = kit::row(ui, 24.0);
    let link = kit::text_at(ui, x, r.center().y, &t!("build-setting-sqlite-open-backend"), regular(BODY), color(ui, Role::FormLink));
    let hit = ui.interact(link.expand(3.0), Id::new("sqlite-open-backend"), Sense::click());
    if hit.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    space(ui, 30.0);
    fullapp_ui::control::set(&ctx, VIEW, v);
    if hit.clicked() {
        crate::editor::data::backend::open(app, &ctx, crate::setting::integration::admin::Kind::Sqlite, crate::setting::integration::admin::Section::Database);
    }
}

pub fn settings_view(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    let ctx = ui.ctx().clone();
    let mut v: View = fullapp_ui::control::get(&ctx, VIEW);
    let right = ui.max_rect().right().min(x + fullapp_ui::control::WIDE);
    kit::fold_card(ui, Id::new("sqlite-database"), x, right, &t!("build-setting-sqlite-database"), Some(t!("build-setting-sqlite-name-your-local-database").as_str()), |ui, top| {
        database(app, ui, &mut v, x + 24.0, right - 40.0, top);
    });
    space(ui, 30.0);
    fullapp_ui::control::set(&ctx, VIEW, v);
}

pub fn queries_view(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    let ctx = ui.ctx().clone();
    let mut v: View = fullapp_ui::control::get(&ctx, VIEW);
    let top = ui.cursor().top();
    let tabs = [t!("build-setting-sqlite-read-queries"), t!("build-setting-sqlite-update-queries")];
    let w0 = ui.fonts_mut(|f| f.layout_no_wrap(tabs[0].clone(), semibold(BODY), color(ui, Role::FormText))).size().x;
    let cy = top + 16.0;
    let chosen = if v.tab == 2 { 1 } else { 0 };
    if let Some(t) = kit::tabs(ui, cy, Id::new("sqlite-backend-tabs"), &[(x, tabs[0].as_str()), (x + w0 + 28.0, tabs[1].as_str())], chosen) {
        v.tab = if t == 1 { 2 } else { 1 };
    }
    let right = ui.max_rect().right().min(x + fullapp_ui::control::WIDE);
    let read = v.tab != 2;
    queries_tab(app.project.scope(), ui, &mut v, x, right, cy - 158.0, read);
    space(ui, 30.0);
    fullapp_ui::control::set(&ctx, VIEW, v);
}

pub fn overlays(app: &mut FlowApp, ctx: &egui::Context) {
    let mut v: View = fullapp_ui::control::get(ctx, VIEW);
    if v.dialog.is_some() { dialog(app.project.scope(), ctx, &mut v); }
    fullapp_ui::control::set(ctx, VIEW, v);
}

fn logo(ui: &Ui, at: egui::Pos2) {
    let r = Rect::from_min_size(at, vec2(10.0, 17.0));
    let mut mesh = egui::Mesh::default();
    let (top, bottom) = (color(ui, Role::BuildSettingSqliteLogoTop), color(ui, Role::BuildSettingSqliteLogoBottom));
    mesh.colored_vertex(r.left_top(), top);
    mesh.colored_vertex(r.right_top(), top);
    mesh.colored_vertex(r.right_bottom(), bottom);
    mesh.colored_vertex(r.left_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(egui::Shape::mesh(mesh));
    ui.painter().add(egui::Shape::convex_polygon(vec![pos2(r.right() - 0.5, r.top()), pos2(r.right() + 7.5, r.top()), pos2(r.right() + 1.0, r.top() + 10.0), pos2(r.right() - 0.5, r.bottom())], color(ui, Role::BuildSettingSqliteLogoFold), Stroke::NONE));
}

fn content(app: &mut FlowApp, ui: &mut Ui, v: &mut View, _card: Rect, x: f32) {
    let origin = ui.cursor().top();
    let top = ui.cursor().top();
    let docs = t!("build-setting-integration-docs");
    kit::header_chips(ui, x + 28.0, "SQLite", &[(icon::BOOK_OPEN, docs.as_str(), DOCS)], &[]);
    logo(ui, pos2(x + 1.0, top + 30.5));
    text(ui, pos2(x, top + 66.0), Align2::LEFT_CENTER, &t!("build-setting-sqlite-subtitle"), regular(fullapp_ui::control::SUBTITLE), color(ui, Role::FormTextMuted));
    let p = app.project.scope();
    let on = setting::sqlite::ENABLED.on(p);
    if let (_, Some(nv)) = kit::switch_label(ui, x, origin + 101.5, Id::new("sqlite-enable"), &t!("build-setting-sqlite-enable-sqlite"), on, 42.0) {
        turn_on(p, nv);
    }
    if !on { kit::goto(ui, origin + 130.0); return; }
    body_at(app, ui, v, x, origin);
}

fn body_at(app: &mut FlowApp, ui: &mut Ui, v: &mut View, x: f32, origin: f32) {
    let tabs = [t!("build-setting-sqlite-configuration"), t!("build-setting-sqlite-read-queries"), t!("build-setting-sqlite-update-queries")];
    if let Some(t) = kit::tabs(ui, origin + 158.0, Id::new("sqlite-tabs"), &[(x + 11.0, tabs[0].as_str()), (x + 119.5, tabs[1].as_str()), (x + 226.5, tabs[2].as_str())], v.tab) {
        v.tab = t;
        v.asset_list = false;
    }
    let right = ui.max_rect().right().min(x + fullapp_ui::control::WIDE);
    match v.tab {
        0 => {
            kit::goto(ui, origin + 207.0);
            kit::fold_card(ui, Id::new("sqlite-database"), x, right, &t!("build-setting-sqlite-database"), Some(t!("build-setting-sqlite-name-your-local-database").as_str()), |ui, top| {
                database(app, ui, v, x + 24.0, right - 40.0, top);
            });
        }
        t => queries_tab(app.project.scope(), ui, v, x, right, origin, t == 1),
    }
    space(ui, 30.0);
}

fn database(app: &mut FlowApp, ui: &mut Ui, v: &mut View, x: f32, right: f32, top: f32) {
    let half = (right - x - 16.0) / 2.0;
    let p = app.project.scope();
    let l = text(ui, pos2(x, top + 87.0), Align2::LEFT_CENTER, &t!("build-setting-sqlite-database-name"), regular(BODY), color(ui, Role::FormTextMuted));
    fullapp_ui::control::tip(ui, Id::new("sqlite-name-tip"), l, &t!("build-setting-sqlite-renaming-re-initializes"));
    let f = Rect::from_min_size(pos2(x, top + 102.0), vec2(half, 31.0));
    crate::setting::control::setting_field(p, ui, f, &setting::sqlite::NAME, "", name_char, FieldOptions::default());
    let fx = x + half + 16.0;
    let l = text(ui, pos2(fx, top + 87.0), Align2::LEFT_CENTER, &t!("build-setting-sqlite-database-file"), regular(BODY), color(ui, Role::FormTextMuted));
    fullapp_ui::control::tip(ui, Id::new("sqlite-file-tip"), l, &t!("build-setting-sqlite-a-pre-populated-database"));
    let select = Rect::from_min_max(pos2(fx, top + 102.0), pos2(right - 37.0, top + 133.0));
    let source = setting::sqlite::DATABASE.get(p);
    let resp = ui.interact(select, Id::new("sqlite-select-asset"), Sense::click());
    kit::field_frame(ui, select, false, Border::Normal);
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    text(ui, pos2(select.left() + 17.0, select.center().y), Align2::CENTER_CENTER, &icon::DATABASE.to_string(), lucide(12.5), color(ui, Role::FormText));
    let shown = if source.is_empty() { t!("build-setting-sqlite-select-asset") } else { crate::render::media::name(&source) };
    ui.painter().with_clip_rect(select.shrink(1.0)).text(pos2(select.left() + 30.0, select.center().y), Align2::LEFT_CENTER, &shown, regular(BODY), color(ui, Role::FormText));
    text(ui, pos2(select.right() - 16.5, select.center().y + 0.5), Align2::CENTER_CENTER, &icon::CHEVRON_DOWN.to_string(), lucide(13.0), color(ui, Role::FormTextMuted));
    if resp.clicked() { v.asset_list = !v.asset_list; }
    let up = pos2(right - 17.0, select.center().y);
    let ur = Rect::from_center_size(up, vec2(26.0, 26.0));
    let uresp = ui.interact(ur, Id::new("sqlite-upload"), Sense::click());
    if uresp.hovered() { ui.painter().rect_filled(ur, 6, color(ui, Role::FormHover)); ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    text(ui, up, Align2::CENTER_CENTER, &icon::UPLOAD.to_string(), lucide(13.0), color(ui, Role::FormText));
    kit::tip_below(ui, Id::new("sqlite-upload-tip"), ur, &t!("build-setting-sqlite-upload-asset"));
    if uresp.clicked() { upload(app); }
    if v.asset_list { asset_list(app, ui.ctx(), v, select); }
    kit::goto(ui, top + 157.0);
}

fn upload(app: &mut FlowApp) {
    let Some(file) = crate::studio::file_dialog::FileDialog::new().add_filter(&t!("build-setting-sqlite-sqlite-database"), &["db", "sqlite", "sqlite3"]).pick_file() else { return };
    match crate::render::media::import_file(&file, &crate::render::media::storage_dir(app.path.as_deref())) {
        Ok(source) => {
            if !app.project.assets.contains(&source) { app.project.scope().assets.push(source.clone()); }
            setting::sqlite::DATABASE.set(app.project.scope(), source);
        }
        Err(e) => app.toast(e),
    }
}

fn asset_list(app: &mut FlowApp, ctx: &egui::Context, v: &mut View, anchor: Rect) {
    let files = db_assets(&app.project);
    let h = if files.is_empty() { 166.0 } else { (files.len() + 1).min(9) as f32 * 32.0 + 10.0 };
    let rect = Rect::from_min_size(pos2(anchor.left(), anchor.bottom() + 4.5), vec2(anchor.width(), h));
    let current = setting::sqlite::DATABASE.get(&app.project);
    let mut pick = None;
    let mut up = false;
    egui::Area::new(Id::new("sqlite-asset-list")).order(egui::Order::Foreground).fixed_pos(rect.min).show(ctx, |ui| {
        ui.allocate_rect(rect, Sense::click());
        ui.painter().rect(rect, 8, color(ui, Role::FormSurface), Stroke::new(1.0, color(ui, Role::FormTipEdge)), StrokeKind::Inside);
        if files.is_empty() {
            let cx = rect.center().x;
            text(ui, pos2(cx, rect.top() + 43.5), Align2::CENTER_CENTER, &icon::DATABASE.to_string(), lucide(14.0), color(ui, Role::FormTextMuted));
            text(ui, pos2(cx, rect.top() + 65.5), Align2::CENTER_CENTER, &t!("build-setting-sqlite-no-assets-yet"), semibold(BODY), color(ui, Role::FormText));
            text(ui, pos2(cx, rect.top() + 88.0), Align2::CENTER_CENTER, &t!("build-setting-sqlite-upload-a-file-to-use-it-here"), regular(NOTE), color(ui, Role::FormTextMuted));
            let b = Rect::from_center_size(pos2(cx, rect.top() + 121.5), vec2(118.0, 26.0));
            if kit::button(ui, b, icon::UPLOAD, &t!("build-setting-sqlite-upload-asset"), Id::new("sqlite-list-upload")) { up = true; }
        } else {
            let none = Rect::from_min_size(pos2(rect.left() + 5.0, rect.top() + 5.0), vec2(rect.width() - 10.0, 32.0));
            let resp = ui.interact(none, Id::new("sqlite-asset-none"), Sense::click());
            if resp.hovered() || current.is_empty() { ui.painter().rect_filled(none.shrink2(vec2(0.0, 1.0)), 4, color(ui, Role::FormHover)); }
            text(ui, pos2(none.left() + 26.0, none.center().y), Align2::LEFT_CENTER, &t!("build-setting-sqlite-no-file"), regular(BODY), color(ui, Role::FormTextMuted));
            if resp.clicked() { pick = Some(String::new()); }
            for (i, f) in files.iter().enumerate() {
                let r = Rect::from_min_size(pos2(rect.left() + 5.0, rect.top() + 5.0 + (i + 1) as f32 * 32.0), vec2(rect.width() - 10.0, 32.0));
                let resp = ui.interact(r, Id::new(("sqlite-asset", i)), Sense::click());
                if resp.hovered() || *f == current { ui.painter().rect_filled(r.shrink2(vec2(0.0, 1.0)), 4, color(ui, Role::FormHover)); }
                text(ui, pos2(r.left() + 12.0, r.center().y), Align2::CENTER_CENTER, &icon::DATABASE.to_string(), lucide(12.5), color(ui, Role::FormTextMuted));
                text(ui, pos2(r.left() + 26.0, r.center().y), Align2::LEFT_CENTER, &crate::render::media::name(f), regular(BODY), color(ui, Role::FormText));
                if *f == current { text(ui, pos2(r.right() - 14.5, r.center().y), Align2::CENTER_CENTER, &icon::CHECK.to_string(), lucide(13.0), color(ui, Role::FormText)); }
                if resp.clicked() { pick = Some(f.clone()); }
            }
        }
    });
    if let Some(f) = pick { setting::sqlite::DATABASE.set(app.project.scope(), f); v.asset_list = false; }
    if up { v.asset_list = false; upload(app); return; }
    let outside = ctx.input(|i| i.pointer.any_pressed()) && !ctx.input(|i| i.pointer.interact_pos()).is_some_and(|p| rect.contains(p) || anchor.contains(p));
    if outside || ctx.input(|i| i.key_pressed(Key::Escape)) { v.asset_list = false; }
}

fn queries_tab(p: &mut Project, ui: &mut Ui, v: &mut View, x: f32, right: f32, origin: f32, read: bool) {
    let key = queries_key(read);
    let line = if read { t!("build-setting-sqlite-queries-that-read-rows") } else { t!("build-setting-sqlite-queries-that-insert-update") };
    text(ui, pos2(x, origin + 223.0), Align2::LEFT_CENTER, &line, regular(BODY), color(ui, Role::FormTextMuted));
    let add = Rect::from_min_max(pos2(right - 113.0, origin + 211.5), pos2(right, origin + 238.5));
    let add_id = Id::new(("sqlite-add-query", read));
    if kit::button(ui, add, icon::PLUS, &t!("build-setting-sqlite-add-query-title"), add_id) {
        v.dialog = Some(Dialog { read, side: if read { 0 } else { 0 }, ..Default::default() });
    }
    kit::goto(ui, origin + 251.0);
    let list: Vec<SqlQuery> = key.load(p);
    if list.is_empty() {
        let r = kit::row(ui, 84.0);
        let rect = Rect::from_min_max(pos2(x, r.top()), pos2(right, r.bottom()));
        kit::card_frame(ui, rect);
        text(ui, rect.center(), Align2::CENTER_CENTER, &if read { t!("build-setting-sqlite-no-read-queries-yet") } else { t!("build-setting-sqlite-no-update-queries-yet") }, regular(BODY), color(ui, Role::FormTextMuted));
        return;
    }
    let h = list.len() as f32 * 52.0;
    let r = kit::row(ui, h);
    let rect = Rect::from_min_max(pos2(x, r.top()), pos2(right, r.bottom()));
    kit::card_frame(ui, rect);
    let mut remove = None;
    for (i, q) in list.iter().enumerate() {
        let row = Rect::from_min_size(pos2(rect.left(), rect.top() + i as f32 * 52.0), vec2(rect.width(), 52.0));
        if i > 0 { ui.painter().hline(row.x_range(), row.top(), Stroke::new(1.0, color(ui, Role::FormRule))); }
        let resp = ui.interact(row.shrink(1.0), Id::new(("sqlite-query-row", read, i)), Sense::click());
        if resp.hovered() { ui.painter().rect_filled(row.shrink(2.0), 8, color(ui, Role::FormHover)); ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        text(ui, pos2(row.left() + 24.0, row.center().y - 8.0), Align2::LEFT_CENTER, &q.name, semibold(BODY), color(ui, Role::FormText));
        let sql: String = q.sql.split_whitespace().collect::<Vec<_>>().join(" ");
        ui.painter().with_clip_rect(Rect::from_min_max(row.min, pos2(row.right() - 60.0, row.bottom()))).text(pos2(row.left() + 24.0, row.center().y + 10.0), Align2::LEFT_CENTER, &sql, egui::FontId::monospace(11.5), color(ui, Role::FormTextMuted));
        let trash = pos2(row.right() - 30.0, row.center().y);
        let tr = Rect::from_center_size(trash, vec2(22.0, 22.0));
        let tresp = ui.interact(tr, Id::new(("sqlite-query-delete", read, i)), Sense::click());
        text(ui, trash, Align2::CENTER_CENTER, &icon::TRASH.to_string(), lucide(13.0), if tresp.hovered() { color(ui, Role::ErrorText) } else { color(ui, Role::FormTextMuted) });
        kit::tip_below(ui, Id::new(("sqlite-query-delete-tip", read, i)), tr, &t!("build-setting-sqlite-delete-query"));
        if tresp.clicked() { remove = Some(i); }
        else if resp.clicked() { v.dialog = Some(Dialog { read, index: Some(i), query: q.clone(), before: q.clone(), ..Default::default() }); }
    }
    if let Some(i) = remove { let mut list = list; list.remove(i); key.store(p, &list); }
}

fn sql_layout(ui: &Ui, s: &str, wrap: f32) -> std::sync::Arc<egui::Galley> {
    let font = egui::FontId::monospace(12.6);
    let (keyword, code) = (color(ui, Role::BuildSettingSqliteKeyword), color(ui, Role::BuildSettingSqliteCode));
    let mut job = egui::text::LayoutJob::default();
    let mut word = String::new();
    let flush = |job: &mut egui::text::LayoutJob, w: &mut String| {
        if w.is_empty() { return; }
        let ink = if KEYWORDS.contains(&w.to_ascii_uppercase().as_str()) { keyword } else { code };
        job.append(w, 0.0, egui::TextFormat { font_id: egui::FontId::monospace(12.6), color: ink, line_height: Some(18.0), ..Default::default() });
        w.clear();
    };
    for c in s.chars() {
        if c.is_ascii_alphanumeric() || c == '_' { word.push(c); continue; }
        flush(&mut job, &mut word);
        job.append(&c.to_string(), 0.0, egui::TextFormat { font_id: font.clone(), color: code, line_height: Some(18.0), ..Default::default() });
    }
    flush(&mut job, &mut word);
    job.wrap.max_width = wrap;
    ui.fonts_mut(|f| f.layout_job(job))
}

fn dialog(p: &mut Project, ctx: &egui::Context, v: &mut View) {
    let Some(mut d) = v.dialog.take() else { return };
    let key = queries_key(d.read);
    let dimmed = kit::dim(ctx, "sqlite-dialog-dim");
    let screen = ctx.content_rect();
    let rect = Rect::from_min_size(pos2((screen.center().x - 546.0).round(), (screen.center().y - 455.0).round() + 0.5), vec2(1098.0, 911.0));
    let (l, t) = (rect.left(), rect.top());
    let mut close_asked = dimmed && !d.confirm;
    let mut save = false;
    egui::Area::new(Id::new("sqlite-dialog")).order(egui::Order::Foreground).fixed_pos(rect.min).show(ctx, |ui| {
        ui.allocate_rect(rect, Sense::click());
        let pt = ui.painter();
        pt.add(egui::epaint::Shadow { offset: [0, 8], blur: 24, spread: 0, color: color(ui, Role::BuildSettingSqliteDialogShadow) }.as_shape(rect, 12));
        pt.rect(rect, 12, color(ui, Role::FormSurface), Stroke::new(1.0, color(ui, Role::FormTipEdge)), StrokeKind::Inside);
        let title = if d.index.is_some() { t!("build-setting-sqlite-edit-sqlite-query") } else { t!("build-setting-sqlite-new-sqlite-query") };
        text(ui, pos2(l + 29.0, t + 43.0), Align2::LEFT_CENTER, &title, semibold(15.0), color(ui, Role::FormText));
        let xr = Rect::from_center_size(pos2(l + 1048.0, t + 43.5), vec2(22.0, 22.0));
        let xresp = ui.interact(xr, Id::new("sqlite-dialog-close"), Sense::click());
        if xresp.hovered() { ui.painter().rect_filled(xr, 4, color(ui, Role::FormHover)); }
        text(ui, xr.center(), Align2::CENTER_CENTER, &icon::X.to_string(), lucide(13.0), if xresp.hovered() { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) });
        kit::tip_below(ui, Id::new("sqlite-dialog-close-tip"), xr, &t!("close"));
        if xresp.clicked() { close_asked = true; }
        text(ui, pos2(l + 29.0, t + 84.0), Align2::LEFT_CENTER, &t!("build-setting-sqlite-query-name"), regular(BODY), color(ui, Role::FormTextMuted));
        let nf = Rect::from_min_max(pos2(l + 29.0, t + 98.5), pos2(l + 586.0, t + 129.5));
        let e = kit::field_with(ui, nf, Id::new("sqlite-query-name"), &d.query.name, "", name_char, Border::Normal, FieldOptions::default());
        if e.changed { d.query.name = e.text; }
        text(ui, pos2(l + 29.0, t + 151.0), Align2::LEFT_CENTER, &t!("build-setting-sqlite-sqlite-query"), regular(BODY), color(ui, Role::FormTextMuted));
        let ed = Rect::from_min_max(pos2(l + 29.0, t + 165.0), pos2(l + 586.0, t + 823.0));
        sql_editor(ui, ed, &mut d.query.sql);
        side(ui, &mut d, l, t);
        let cancel = Rect::from_min_max(pos2(l + 887.0, t + 849.0), pos2(l + 961.0, t + 880.0));
        if fullapp_ui::control::secondary(ui, cancel, &t!("cancel"), "sqlite-dialog-cancel").clicked() { close_asked = true; }
        let addr = Rect::from_min_max(pos2(l + 971.0, t + 849.0), pos2(l + 1066.0, t + 880.0));
        let label = if d.index.is_some() { t!("build-setting-sqlite-save-query") } else { t!("build-setting-sqlite-add-query") };
        if kit::accent_button(ui, addr, '\0', &label, Id::new("sqlite-dialog-add"), true, regular(BODY)).clicked() { save = true; }
    });
    if d.type_list.is_some() { type_list(ctx, &mut d, rect); }
    if ctx.input(|i| i.key_pressed(Key::Escape)) && !d.confirm && d.type_list.is_none() { close_asked = true; }
    if save {
        let mut all: Vec<SqlQuery> = key.load(p);
        let others: Vec<SqlQuery> = all.iter().enumerate().filter(|(i, _)| Some(*i) != d.index).map(|(_, q)| q.clone()).collect();
        let mut q = d.query.clone();
        q.name = q.name.trim().to_string();
        if !d.read { q.columns.clear(); }
        match query_error(&q, d.read, &others) {
            Some(e) => fullapp_ui::control::show_toast_kind(ctx, &query_error_text(&e), true),
            None => {
                match d.index { Some(i) if i < all.len() => all[i] = q, _ => all.push(q) }
                key.store(p, &all);
                return;
            }
        }
    }
    if close_asked {
        if d.query.name == d.before.name && d.query.sql == d.before.sql && d.query.variables == d.before.variables && d.query.columns == d.before.columns { return; }
        d.confirm = true;
    }
    if d.confirm {
        match discard(ctx) { Some(true) => return, Some(false) => d.confirm = false, None => {} }
    }
    v.dialog = Some(d);
}

fn query_error_text(message: &str) -> String {
    if let Some(name) = message.strip_prefix("Variable \"").and_then(|rest| rest.strip_suffix("\" present in the query is not defined as a variable.")) {
        return t!("build-setting-sqlite-variable-not-defined", name = name);
    }
    if let Some(name) = message.strip_prefix("A query named \"").and_then(|rest| rest.strip_suffix("\" already exists.")) {
        return t!("build-setting-sqlite-query-already-exists", name = name);
    }
    match message {
        "SQLite query has no name." => t!("build-setting-sqlite-query-has-no-name"),
        "SQLite query is invalid." => t!("build-setting-sqlite-query-is-invalid"),
        "One of the query variables has no name." => t!("build-setting-sqlite-a-variable-has-no-name"),
        "One of the output columns has no name." => t!("build-setting-sqlite-a-column-has-no-name"),
        other => other.to_string(),
    }
}

fn discard(ctx: &egui::Context) -> Option<bool> {
    let _ = kit::dim(ctx, "sqlite-discard-dim");
    let screen = ctx.content_rect();
    let rect = Rect::from_min_size(pos2((screen.center().x - 199.0).round(), 440.5), vec2(398.0, 120.0));
    let mut out = None;
    egui::Area::new(Id::new("sqlite-discard")).order(egui::Order::Foreground).fixed_pos(rect.min).show(ctx, |ui| {
        ui.allocate_rect(rect, Sense::click());
        ui.painter().rect(rect, 12, color(ui, Role::FormSurface), Stroke::new(1.0, color(ui, Role::FormTipEdge)), StrokeKind::Inside);
        text(ui, pos2(rect.left() + 24.0, rect.top() + 38.5), Align2::LEFT_CENTER, &t!("build-setting-sqlite-discard-new-query"), semibold(14.0), color(ui, Role::FormText));
        let no = Rect::from_min_size(pos2(rect.right() - 137.0, rect.top() + 64.0), vec2(52.0, 31.0));
        if fullapp_ui::control::secondary(ui, no, &t!("no"), "sqlite-discard-no").clicked() { out = Some(false); }
        let yes = Rect::from_min_size(pos2(rect.right() - 77.0, rect.top() + 64.0), vec2(54.0, 31.0));
        let resp = ui.interact(yes, Id::new("sqlite-discard-yes"), Sense::click());
        ui.painter().rect_filled(yes, 6, color(ui, if resp.hovered() { Role::BuildSettingSqliteDiscardHover } else { Role::BuildSettingSqliteDiscard }));
        text(ui, yes.center(), Align2::CENTER_CENTER, &t!("yes"), regular(BODY), color(ui, Role::AccentText));
        if resp.clicked() { out = Some(true); }
    });
    if ctx.input(|i| i.key_pressed(Key::Escape)) { out = Some(false); }
    out
}

fn sql_editor(ui: &mut Ui, rect: Rect, sql: &mut String) {
    let id = Id::new("sqlite-query-sql");
    let focused = ui.memory(|m| m.has_focus(id));
    kit::field_frame(ui, rect, focused, Border::Normal);
    let lines = sql.split('\n').count().max(1);
    for i in 0..lines {
        text(ui, pos2(rect.left() + 32.0, rect.top() + 22.5 + i as f32 * 18.0), Align2::RIGHT_CENTER, &(i + 1).to_string(), egui::FontId::monospace(12.6), color(ui, Role::FormTextMuted));
    }
    let area = Rect::from_min_max(pos2(rect.left() + 40.0, rect.top() + 1.0), pos2(rect.right() - 2.0, rect.bottom() - 2.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area).layout(egui::Layout::top_down(egui::Align::Min)));
    egui::ScrollArea::both().id_salt("sqlite-sql-scroll").auto_shrink([false, false]).show(&mut child, |ui| {
        let mut layouter = |ui: &Ui, s: &dyn egui::TextBuffer, _w: f32| sql_layout(ui, s.as_str(), f32::INFINITY);
        ui.add(egui::TextEdit::multiline(sql).id(id).frame(false).code_editor().desired_width(f32::INFINITY)
            .min_size(vec2(area.width(), area.height() - 4.0)).margin(egui::Margin { left: 2, right: 8, top: 13, bottom: 8 }).layouter(&mut layouter));
    });
}

fn side(ui: &mut Ui, d: &mut Dialog, l: f32, t: f32) {
    let left = l + 613.0;
    let right = l + 1066.0;
    let fields_len = |d: &Dialog, i: usize| if i == 0 { d.query.variables.len() } else { d.query.columns.len() };
    let unnamed = |rows: &Vec<Vec<String>>| rows.iter().any(|r| r.first().is_none_or(|n| n.trim().is_empty()));
    if d.read {
        let seg = Rect::from_min_max(pos2(left, t + 75.0), pos2(left + 278.0, t + 106.0));
        ui.painter().rect_filled(seg, 8, color(ui, Role::BuildSettingSqliteSegmentWell));
        let mut x = seg.left() + 3.0;
        for i in 0..2 {
            let side_name = if i == 0 { t!("build-setting-sqlite-variables") } else { t!("build-setting-sqlite-output-columns") };
            let error = unnamed(if i == 0 { &d.query.variables } else { &d.query.columns });
            let count = match (d.side == i && !d.filter.trim().is_empty(), i) {
                (true, _) => t!("build-setting-sqlite-count-of-total", count = filtered(d, i).len().to_string(), total = fields_len(d, i).to_string()),
                _ => fields_len(d, i).to_string(),
            };
            let nw = ui.fonts_mut(|f| f.layout_no_wrap(side_name.clone(), semibold(BODY), color(ui, Role::FormText))).size().x;
            let cw = ui.fonts_mut(|f| f.layout_no_wrap(count.clone(), regular(NOTE), color(ui, Role::FormText))).size().x;
            let w = if i == 0 { 135.0 } else { 137.0 };
            let r = Rect::from_min_size(pos2(x, seg.top() + 3.0), vec2(w, seg.height() - 6.0));
            let inner = nw + 7.0 + cw + if error { 18.0 } else { 0.0 };
            let resp = ui.interact(r, Id::new(("sqlite-side", i)), Sense::click());
            if d.side == i { ui.painter().rect(r, 6, color(ui, Role::BuildSettingSqliteSegmentChip), Stroke::new(1.0, color(ui, Role::FormTipEdge)), StrokeKind::Inside); }
            let mut tx = r.center().x - inner / 2.0;
            if error {
                let g = text(ui, pos2(tx + 6.0, r.center().y), Align2::CENTER_CENTER, &icon::CIRCLE_ALERT.to_string(), lucide(12.0), color(ui, Role::ErrorText));
                kit::tip_below(ui, Id::new(("sqlite-side-error", i)), g.expand(3.0), &if i == 0 { t!("build-setting-sqlite-some-variables-have-no-name") } else { t!("build-setting-sqlite-some-columns-have-no-name") });
                tx += 18.0;
            }
            let ink = if d.side == i || resp.hovered() { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) };
            let n = text(ui, pos2(tx, r.center().y), Align2::LEFT_CENTER, &side_name, semibold(BODY), ink);
            text(ui, pos2(n.right() + 7.0, r.center().y), Align2::LEFT_CENTER, &count, regular(NOTE), color(ui, Role::FormTextMuted));
            if resp.clicked() && d.side != i { d.side = i; d.open_row = None; d.filter.clear(); d.type_list = None; }
            x = r.right();
        }
        let info = pos2(seg.right() + 14.0, seg.center().y);
        text(ui, info, Align2::CENTER_CENTER, &icon::INFO.to_string(), lucide(12.5), color(ui, Role::FormTextMuted));
        kit::tip_below_wrap(ui, Id::new("sqlite-side-info"), Rect::from_center_size(info, vec2(16.0, 16.0)), &if d.side == 0 { t!("build-setting-sqlite-tip-variables") } else { t!("build-setting-sqlite-tip-columns") }, 340.0);
    } else {
        d.side = 0;
        let n = text(ui, pos2(left, t + 90.5), Align2::LEFT_CENTER, &t!("build-setting-sqlite-variables"), semibold(BODY), color(ui, Role::FormText));
        let c = text(ui, pos2(n.right() + 7.0, t + 90.5), Align2::LEFT_CENTER, &d.query.variables.len().to_string(), regular(NOTE), color(ui, Role::FormTextMuted));
        let info = pos2(c.right() + 14.0, t + 91.0);
        text(ui, info, Align2::CENTER_CENTER, &icon::INFO.to_string(), lucide(12.5), color(ui, Role::FormTextMuted));
        kit::tip_below_wrap(ui, Id::new("sqlite-side-info"), Rect::from_center_size(info, vec2(16.0, 16.0)), &t!("build-setting-sqlite-tip-variables"), 340.0);
    }
    let body_top = t + 120.0;
    let body_rect = Rect::from_min_max(pos2(left, body_top), pos2(right, t + 823.0));
    let (add_label, empty_title, empty_text, no_match, delete_tip) = if d.side == 0 {
        (t!("build-setting-sqlite-add-variable"), t!("build-setting-sqlite-no-variables"), t!("build-setting-sqlite-pass-values-into-the-query"), t!("build-setting-sqlite-no-variables-match"), t!("build-setting-sqlite-delete-variable"))
    } else {
        (t!("build-setting-sqlite-add-column"), t!("build-setting-sqlite-no-output-columns"), t!("build-setting-sqlite-add-one-for-each-column"), t!("build-setting-sqlite-no-columns-match"), t!("build-setting-sqlite-delete-column"))
    };
    let rows_len = fields_len(d, d.side);
    if rows_len == 0 {
        kit::card_frame(ui, body_rect);
        let cx = body_rect.center().x;
        let cy = t + 423.0;
        let g = if d.side == 0 { icon::VARIABLE } else { '\u{e099}' };
        text(ui, pos2(cx, cy), Align2::CENTER_CENTER, &g.to_string(), lucide(15.0), color(ui, Role::FormText));
        text(ui, pos2(cx, cy + 31.0), Align2::CENTER_CENTER, &empty_title, semibold(BODY), color(ui, Role::FormText));
        text(ui, pos2(cx, cy + 53.0), Align2::CENTER_CENTER, &empty_text, regular(NOTE), color(ui, Role::FormTextMuted));
        let b = Rect::from_center_size(pos2(cx, cy + 92.5), vec2(if d.side == 0 { 128.0 } else { 122.0 }, 31.0));
        let add_id = Id::new(("sqlite-empty-add", d.side));
        if kit::button(ui, b, icon::PLUS, &add_label, add_id) { add_row(d); }
        return;
    }
    let ff = Rect::from_min_max(pos2(left, body_top), pos2(right - 140.0, body_top + 31.0));
    let hint = if d.side == 0 { t!("build-setting-sqlite-filter-variables") } else { t!("build-setting-sqlite-filter-columns") };
    let focused = ui.memory(|m| m.has_focus(Id::new("sqlite-filter")));
    kit::field_frame(ui, ff, focused, Border::Normal);
    text(ui, pos2(ff.left() + 15.0, ff.center().y), Align2::CENTER_CENTER, &icon::SEARCH.to_string(), lucide(12.5), color(ui, Role::FormTextMuted));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(pos2(ff.left() + 28.0, ff.top()), ff.max)).layout(egui::Layout::left_to_right(egui::Align::Center)));
    child.add_sized(vec2(ff.width() - 30.0, ff.height()), egui::TextEdit::singleline(&mut d.filter).id(Id::new("sqlite-filter")).frame(false).vertical_align(egui::Align::Center)
        .font(regular(BODY)).text_color(color(ui, Role::FormText)).hint_text(egui::RichText::new(hint).color(color(ui, Role::FormTextMuted)).font(regular(BODY))));
    let ab = Rect::from_min_max(pos2(right - 131.0, body_top), pos2(right, body_top + 31.0));
    let add_id = Id::new(("sqlite-add-row", d.side));
    if kit::button(ui, ab, icon::PLUS, &add_label, add_id) { add_row(d); }
    let table = Rect::from_min_max(pos2(left, t + 165.0), pos2(right, t + 823.0));
    ui.painter().rect(table, 8, Color32::TRANSPARENT, Stroke::new(1.0, color(ui, Role::FormTipEdge)), StrokeKind::Inside);
    let head = Rect::from_min_max(table.min, pos2(table.right(), table.top() + 30.0));
    ui.painter().rect_filled(head.shrink(1.0), egui::CornerRadius { nw: 7, ne: 7, sw: 0, se: 0 }, color(ui, Role::BuildSettingSqliteTableHead));
    text(ui, pos2(left + 11.0, head.center().y), Align2::LEFT_CENTER, &t!("build-setting-sqlite-name"), regular(NOTE), color(ui, Role::FormText));
    text(ui, pos2(left + 243.0, head.center().y), Align2::LEFT_CENTER, &t!("build-setting-sqlite-type"), regular(NOTE), color(ui, Role::FormText));
    ui.painter().hline(table.x_range(), head.bottom(), Stroke::new(1.0, color(ui, Role::FormTipEdge)));
    let shown = filtered(d, d.side);
    let mut y = head.bottom();
    let mut delete = None;
    let mut toggle = None;
    if shown.is_empty() {
        text(ui, pos2(table.center().x, y + 32.0), Align2::CENTER_CENTER, &no_match, regular(BODY), color(ui, Role::FormTextMuted));
    }
    for i in shown {
        let rows = if d.side == 0 { &mut d.query.variables } else { &mut d.query.columns };
        let (name, ty, list, nullable) = row_of(&rows[i]);
        let open = d.open_row == Some(i);
        let row_h = 36.0;
        let full_h = if open { 211.0 } else { row_h };
        let rr = Rect::from_min_max(pos2(table.left() + 1.0, y), pos2(table.right() - 1.0, y + full_h));
        if open { ui.painter().rect_filled(rr, 0, color(ui, Role::BuildSettingSqliteOpenRow)); }
        let head_r = Rect::from_min_size(rr.min, vec2(rr.width(), row_h));
        let hresp = ui.interact(head_r, Id::new(("sqlite-row", d.side, i)), Sense::click());
        if hresp.hovered() && !open { ui.painter().rect_filled(head_r, 0, color(ui, Role::FormHover)); }
        let (shown_name, ink) = if name.trim().is_empty() { (t!("build-setting-sqlite-name-unset"), color(ui, Role::ErrorText)) } else { (name.clone(), color(ui, Role::FormText)) };
        text(ui, pos2(left + 11.0, head_r.center().y), Align2::LEFT_CENTER, &shown_name, regular(BODY), ink);
        let ty_shown = if list { format!("List<{ty}>") } else { ty.clone() };
        text(ui, pos2(left + 243.0, head_r.center().y), Align2::LEFT_CENTER, &ty_shown, regular(BODY), color(ui, Role::FormTextMuted));
        let trash = pos2(right - 37.0, head_r.center().y);
        let tr = Rect::from_center_size(trash, vec2(20.0, 20.0));
        let tresp = ui.interact(tr, Id::new(("sqlite-row-delete", d.side, i)), Sense::click());
        text(ui, trash, Align2::CENTER_CENTER, &icon::TRASH.to_string(), lucide(12.5), if tresp.hovered() { color(ui, Role::ErrorText) } else { color(ui, Role::FormTextMuted) });
        kit::tip_below(ui, Id::new(("sqlite-row-delete-tip", d.side, i)), tr, &delete_tip);
        let chevron = if open { icon::CHEVRON_DOWN } else { icon::CHEVRON_RIGHT };
        text(ui, pos2(right - 13.0, head_r.center().y), Align2::CENTER_CENTER, &chevron.to_string(), lucide(13.0), color(ui, Role::FormText));
        if tresp.clicked() { delete = Some(i); } else if hresp.clicked() { toggle = Some(i); }
        if open {
            let fx = left + 11.0;
            let fr = right - 13.0;
            text(ui, pos2(fx, y + 51.5), Align2::LEFT_CENTER, &t!("build-setting-sqlite-name"), regular(BODY), color(ui, Role::FormTextMuted));
            let nf = Rect::from_min_max(pos2(fx, y + 66.0), pos2(fr, y + 96.0));
            let nid = Id::new(("sqlite-row-name", d.side, i));
            if d.focus_new { ui.memory_mut(|m| m.request_focus(nid)); d.focus_new = false; }
            let e = kit::field_with(ui, nf, nid, &name, "", ident_char, Border::Normal, FieldOptions::default());
            if e.changed { rows[i].resize(4, String::new()); rows[i][0] = e.text; }
            text(ui, pos2(fx, y + 119.5), Align2::LEFT_CENTER, &t!("build-setting-sqlite-type"), regular(BODY), color(ui, Role::FormTextMuted));
            let sr = Rect::from_min_max(pos2(fx, y + 133.0), pos2(fr, y + 163.0));
            let sresp = ui.interact(sr, Id::new(("sqlite-row-type", d.side, i)), Sense::click());
            kit::field_frame(ui, sr, false, Border::Normal);
            let g = TYPES.iter().find(|(n, _)| *n == ty).map_or(icon::TYPE, |(_, g)| *g);
            text(ui, pos2(sr.left() + 15.0, sr.center().y), Align2::CENTER_CENTER, &g.to_string(), lucide(12.5), color(ui, Role::FormText));
            text(ui, pos2(sr.left() + 30.0, sr.center().y), Align2::LEFT_CENTER, &ty, regular(BODY), color(ui, Role::FormText));
            text(ui, pos2(sr.right() - 14.5, sr.center().y + 0.5), Align2::CENTER_CENTER, &icon::CHEVRON_DOWN.to_string(), lucide(13.0), color(ui, Role::FormTextMuted));
            if sresp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
            if sresp.clicked() { d_type_toggle(&mut d.type_list, i, sr, ui.ctx()); }
            let cy = y + 183.5;
            let ink = color(ui, Role::FormText);
            if let (_, Some(nv)) = kit::checkbox(ui, fx, cy, Id::new(("sqlite-row-list", d.side, i)), &t!("build-setting-sqlite-list"), regular(BODY), ink, list) {
                rows[i].resize(4, String::new()); rows[i][2] = nv.to_string();
                if rows[i][1].is_empty() { rows[i][1] = "String".into(); }
                if rows[i][3].is_empty() { rows[i][3] = "true".into(); }
            }
            if !list {
                if let (_, Some(nv)) = kit::checkbox(ui, fx + 59.0, cy, Id::new(("sqlite-row-nullable", d.side, i)), &t!("build-setting-sqlite-nullable"), regular(BODY), ink, nullable) {
                    rows[i].resize(4, String::new()); rows[i][3] = nv.to_string();
                    if rows[i][1].is_empty() { rows[i][1] = "String".into(); }
                }
            }
        }
        ui.painter().hline(table.x_range(), y + full_h, Stroke::new(1.0, color(ui, Role::FormTipEdge)));
        y += full_h;
    }
    if let Some(i) = toggle { d.open_row = if d.open_row == Some(i) { None } else { Some(i) }; d.type_list = None; }
    if let Some(i) = delete {
        let rows = if d.side == 0 { &mut d.query.variables } else { &mut d.query.columns };
        rows.remove(i);
        d.open_row = match d.open_row { Some(o) if o == i => None, Some(o) if o > i => Some(o - 1), o => o };
        d.type_list = None;
    }
}

fn d_type_toggle(list: &mut Option<usize>, i: usize, anchor: Rect, ctx: &egui::Context) {
    *list = if *list == Some(i) { None } else { Some(i) };
    ctx.data_mut(|dd| dd.insert_temp(Id::new("sqlite-type-anchor"), anchor));
}

fn type_list(ctx: &egui::Context, d: &mut Dialog, _dialog: Rect) {
    let Some(i) = d.type_list else { return };
    let Some(anchor) = ctx.data(|dd| dd.get_temp::<Rect>(Id::new("sqlite-type-anchor"))) else { d.type_list = None; return };
    let rows = if d.side == 0 { &mut d.query.variables } else { &mut d.query.columns };
    if i >= rows.len() { d.type_list = None; return; }
    let current = row_of(&rows[i]).1;
    let rect = Rect::from_min_size(pos2(anchor.left(), anchor.bottom() + 4.0), vec2(anchor.width(), TYPES.len() as f32 * 32.0 + 10.0));
    let mut picked = None;
    egui::Area::new(Id::new("sqlite-type-list")).order(egui::Order::Tooltip).fixed_pos(rect.min).show(ctx, |ui| {
        ui.allocate_rect(rect, Sense::click());
        ui.painter().rect(rect, 8, color(ui, Role::FormSurface), Stroke::new(1.0, color(ui, Role::FormTipEdge)), StrokeKind::Inside);
        let hovered_any = ui.rect_contains_pointer(rect);
        for (k, (name, g)) in TYPES.iter().enumerate() {
            let r = Rect::from_min_size(pos2(rect.left() + 5.0, rect.top() + 5.0 + k as f32 * 32.0), vec2(rect.width() - 10.0, 32.0));
            let resp = ui.interact(r, Id::new(("sqlite-type", k)), Sense::click());
            let lit = if hovered_any { resp.hovered() } else { *name == current };
            if lit { ui.painter().rect_filled(r.shrink2(vec2(0.0, 1.0)), 4, color(ui, Role::FormHover)); }
            text(ui, pos2(r.left() + 13.0, r.center().y), Align2::CENTER_CENTER, &g.to_string(), lucide(13.0), color(ui, Role::FormText));
            text(ui, pos2(r.left() + 30.0, r.center().y), Align2::LEFT_CENTER, name, regular(BODY), color(ui, Role::FormText));
            if *name == current { text(ui, pos2(r.right() - 14.5, r.center().y), Align2::CENTER_CENTER, &icon::CHECK.to_string(), lucide(13.0), color(ui, Role::FormText)); }
            if resp.clicked() { picked = Some(*name); }
        }
    });
    if let Some(name) = picked {
        rows[i].resize(4, String::new());
        rows[i][1] = name.to_string();
        if rows[i][2].is_empty() { rows[i][2] = "false".into(); }
        if rows[i][3].is_empty() { rows[i][3] = "true".into(); }
        d.type_list = None;
        return;
    }
    let outside = ctx.input(|i| i.pointer.any_pressed()) && !ctx.input(|i| i.pointer.interact_pos()).is_some_and(|p| rect.contains(p) || anchor.contains(p));
    if outside || ctx.input(|i| i.key_pressed(Key::Escape)) { d.type_list = None; }
}
