use crate::studio::*;
use crate::setting::app_setting::admin_access;
use crate::setting::integration::admin::{self, Conn, Item, Kind, Row, Section, Table};
use egui::{pos2, vec2, Align2, Color32, Id, Rect, Sense, Stroke, StrokeKind, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use fullapp_ui::control::{self as kit, icon};
use serde_json::{Map, Value};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

const NAV: f32 = 220.0;
const BAR: f32 = 48.0;
const KEY: &str = "backend-tab";
static GENERATION: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Default)]
struct View {
    kind: Option<Kind>,
    section: Section,
    table: Option<(String, String)>,
    edit: Option<Edit>,
    bucket: Option<String>,
    schema: bool,
    user: Option<(String, String)>,
    secret: Option<(String, String)>,
    confirm: Option<(Section, String, String)>,
}

#[derive(Clone, Default)]
struct Edit { id: Option<String>, fields: Vec<(String, String, Option<Value>)>, extra: String }

type Pending<T> = Arc<Mutex<Option<Result<T, String>>>>;

fn generation() -> u64 { GENERATION.load(Ordering::Relaxed) }

/// Reads every backend again (the tab's Refresh, a saved or removed admin secret, a moved secret). Changes of a
/// backend's settings, identity or admin access are also seen on their own: they change its `fingerprint`.
pub fn refresh() { GENERATION.fetch_add(1, Ordering::Relaxed); }

/// What the reads of a backend depend on: its settings (and the local backend's), its identity and its admin secrets.
pub fn fingerprint(p: &crate::core::model::Project, kind: Kind) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    let prefix = format!("{}.", kind.name().to_ascii_lowercase());
    for (k, v) in p.settings.iter().filter(|(k, _)| k.starts_with(&prefix) || k.starts_with("local.")) { k.hash(&mut h); v.hash(&mut h); }
    admin::identity(p, kind).hash(&mut h);
    for slot in admin_access::Slot::of(kind) { admin_access::load(p, *slot).hash(&mut h); }
    h.finish()
}

const STAMP: &str = "backend-tab-stamp";

fn fetch<T, F, J>(ctx: &egui::Context, key: String, make: F) -> Option<Result<T, String>>
where T: Clone + Send + Sync + 'static, F: FnOnce() -> J, J: FnOnce() -> Result<T, String> + Send + 'static {
    let stamp: u64 = ctx.data(|d| d.get_temp(Id::new(STAMP))).unwrap_or_default();
    let id = Id::new(("backend-data", key, generation(), stamp));
    let pending = match ctx.data(|d| d.get_temp::<Pending<T>>(id)) {
        Some(p) => p,
        None => {
            let p: Pending<T> = Arc::default();
            let (slot, c, job) = (p.clone(), ctx.clone(), make());
            std::thread::spawn(move || {
                let r = job();
                *slot.lock().unwrap() = Some(r);
                c.request_repaint();
            });
            ctx.data_mut(|d| d.insert_temp(id, p.clone()));
            p
        }
    };
    let r = pending.lock().unwrap().clone();
    r
}

fn act(app: &FlowApp, ctx: &egui::Context, kind: Kind, done: String, work: impl FnOnce(&Conn) -> Result<(), String> + Send + 'static) {
    let connect = admin_access::connector(&app.project, kind);
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        match connect().and_then(|c| work(&c)) {
            Ok(()) => kit::show_toast(&ctx, &done),
            Err(e) => kit::show_toast_kind(&ctx, &e, true),
        }
        refresh();
        ctx.request_repaint();
    });
}

pub fn enabled(app: &FlowApp) -> Vec<Kind> {
    crate::setting::app_setting::backend_order::enabled_ordered(&app.project, &app.backend_order)
}

pub fn section_name(kind: Kind, s: Section) -> String {
    match s {
        Section::Database => t!("build-backend-database"),
        Section::Storage => t!("build-backend-storage"),
        Section::Users => t!("build-backend-users"),
        Section::Secrets => t!("build-backend-secrets"),
        Section::Push => t!("build-backend-push"),
        Section::Functions => kind.functions().to_string(),
    }
}

fn section_glyph(s: Section) -> char {
    match s {
        Section::Database => icon::DATABASE,
        Section::Storage => '\u{e0f6}',
        Section::Users => '\u{e19f}',
        Section::Secrets => icon::LOCK,
        Section::Push => '\u{e1f1}',
        Section::Functions => icon::ZAP,
    }
}

pub fn open(app: &mut FlowApp, ctx: &egui::Context, kind: Kind, section: Section) {
    app.left = LeftTab::Backend;
    let mut v: View = kit::get(ctx, KEY);
    v = View { kind: Some(kind), section, ..v };
    v.table = None;
    v.edit = None;
    v.bucket = None;
    kit::set(ctx, KEY, v);
}

fn open_settings(app: &mut FlowApp, kind: Kind) {
    app.left = LeftTab::Settings;
    crate::setting::go_to(&mut app.schema, kind.name());
}

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let mut v: View = kit::get(&ctx, KEY);
    let area = ui.max_rect();
    let kinds = enabled(app);
    if kinds.is_empty() {
        empty(app, ui, area);
        return;
    }
    let kind = v.kind.filter(|k| kinds.contains(k)).unwrap_or(kinds[0]);
    if v.kind != Some(kind) { v = View { kind: Some(kind), ..View::default() }; }
    let scope = app.path.as_ref().map_or_else(|| app.project.name.clone(), |p| p.display().to_string());
    admin_access::track(&scope, &app.project);
    let stamp = fingerprint(&app.project, kind);
    ctx.data_mut(|d| d.insert_temp(Id::new(STAMP), stamp));
    let x = area.left() + 24.0;
    let right = area.right() - 24.0;
    let mut tx = x;
    let drag_id = Id::new("backend-kind-drag");
    let mut dragging: Option<Kind> = ui.ctx().data(|d| d.get_temp::<String>(drag_id)).and_then(|name| Kind::of(&name));
    let mut hovered: Option<Kind> = None;
    let mut reorder: Option<(Kind, Kind)> = None;
    for k in &kinds {
        let font = kit::regular(14.0);
        let w = ui.painter().layout_no_wrap(k.name().to_string(), font.clone(), Color32::WHITE).size().x;
        let r = Rect::from_min_size(pos2(tx, area.top() + 8.0), vec2(w, 30.0));
        let hit = ui.interact(r.expand2(vec2(8.0, 0.0)), Id::new(("backend-kind", k.name())), Sense::click_and_drag());
        let on = *k == kind;
        if hit.hovered() { hovered = Some(*k); }
        kit::text(ui, r.left_center(), Align2::LEFT_CENTER, k.name(), font, color(ui, if on || hit.hovered() { Role::FormText } else { Role::FormTextMuted }));
        if on { ui.painter().hline(r.x_range(), r.bottom() + 5.0, Stroke::new(2.0, color(ui, Role::Accent))); }
        if hit.drag_started() {
            dragging = Some(*k);
            ui.ctx().data_mut(|d| d.insert_temp(drag_id, k.name().to_string()));
        }
        if dragging.is_some() && dragging != Some(*k) && hit.hovered() {
            ui.painter().vline(r.left() - 14.0, r.y_range(), Stroke::new(2.0, color(ui, Role::Accent)));
        }
        if hit.clicked() && !on { v = View { kind: Some(*k), ..View::default() }; }
        tx = r.right() + 28.0;
    }
    if let Some(from) = dragging {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        if ui.input(|i| i.pointer.any_released()) {
            if let Some(to) = hovered.filter(|to| *to != from) { reorder = Some((from, to)); }
            ui.ctx().data_mut(|d| d.remove::<String>(drag_id));
        }
    }
    if let Some((from, to)) = reorder {
        let project = app.project.clone();
        app.backend_order.move_to(&project, from, to);
    }
    ui.painter().hline(area.left()..=area.right(), area.top() + 44.0, Stroke::new(1.0, color(ui, Role::FormRule)));
    let kind = v.kind.unwrap_or(kind);
    let hy = area.top() + 62.0;
    crate::setting::app_setting::backend::logo(ui, kind.name(), Rect::from_min_size(pos2(x, hy), vec2(28.0, 28.0)));
    let name = kit::text(ui, pos2(x + 38.0, hy + 14.0), Align2::LEFT_CENTER, kind.name(), kit::semibold(22.0), color(ui, Role::FormText));
    let lx = name.right() + 22.0;
    for (i, (label, value)) in identity_lines(app, kind).into_iter().enumerate() {
        let cy = hy + 6.0 + 16.0 * i as f32;
        let l = kit::text(ui, pos2(lx, cy), Align2::LEFT_CENTER, &label, kit::regular(10.0), color(ui, Role::FormTextMuted));
        let shown = if value.is_empty() { t!("build-backend-not-set") } else { value.clone() };
        let val = kit::text(ui, pos2(l.right() + 8.0, cy), Align2::LEFT_CENTER, &shown, egui::FontId::monospace(12.0), color(ui, Role::FormText));
        if !value.is_empty() {
            let copy = kit::glyph(ui, pos2(val.right() + 10.0, cy), icon::COPY, 11.0, color(ui, Role::FormTextMuted));
            if ui.interact(copy.expand(3.0), Id::new(("backend-copy", i)), Sense::click()).clicked() { ui.ctx().copy_text(value); kit::show_toast(&ctx, &t!("build-backend-copied")); }
        }
    }
    let settings = Rect::from_min_size(pos2(right - 150.0, hy - 2.0), vec2(150.0, 32.0));
    if kit::secondary(ui, settings, &t!("build-backend-settings"), "backend-open-settings").clicked() { open_settings(app, kind); }
    let ready = admin_access::ready(&app.project, kind);
    let status = if ready { t!("build-backend-admin-ready") } else { t!("build-backend-admin-missing") };
    let s = kit::text(ui, pos2(settings.left() - 16.0, settings.center().y), Align2::RIGHT_CENTER, &status, kit::regular(kit::NOTE), color(ui, if ready { Role::SuccessMuted } else { Role::Warning }));
    kit::glyph(ui, pos2(s.left() - 10.0, s.center().y), if ready { icon::CIRCLE_CHECK } else { icon::TRIANGLE_ALERT }, 12.0, color(ui, if ready { Role::SuccessMuted } else { Role::Warning }));
    let card = Rect::from_min_max(pos2(x, hy + 48.0), pos2(right, area.bottom() - 16.0));
    ui.painter().rect(card, 8, color(ui, Role::FormSurface), Stroke::new(1.0, color(ui, Role::FormFieldEdge)), StrokeKind::Inside);
    kit::text(ui, pos2(card.left() + 22.0, card.top() + 26.0), Align2::LEFT_CENTER, &t!("build-backend-manage"), kit::semibold(13.0), color(ui, Role::FormTextMuted));
    for (i, s) in Section::ALL.into_iter().enumerate() {
        let r = Rect::from_min_size(pos2(card.left() + 10.0, card.top() + 46.0 + 34.0 * i as f32), vec2(NAV - 20.0, 30.0));
        let hit = ui.interact(r, Id::new(("backend-section", i)), Sense::click());
        let on = v.section == s;
        if on { ui.painter().rect_filled(r, 6, color(ui, Role::Accent)); } else if hit.hovered() { ui.painter().rect_filled(r, 6, color(ui, Role::BuildLeftRowHovered)); }
        let ink = color(ui, if on { Role::AccentText } else { Role::FormText });
        kit::glyph(ui, pos2(r.left() + 16.0, r.center().y), section_glyph(s), 14.0, ink);
        kit::text(ui, pos2(r.left() + 34.0, r.center().y), Align2::LEFT_CENTER, &section_name(kind, s), kit::regular(kit::BODY), ink);
        if hit.clicked() { v = View { kind: Some(kind), section: s, ..View::default() }; }
    }
    ui.painter().vline(card.left() + NAV, card.y_range(), Stroke::new(1.0, color(ui, Role::FormFieldEdge)));
    let content = Rect::from_min_max(pos2(card.left() + NAV + 1.0, card.top() + 1.0), card.max - vec2(1.0, 1.0));
    ui.painter().hline(content.x_range(), content.top() + BAR, Stroke::new(1.0, color(ui, Role::FormFieldEdge)));
    let body = Rect::from_min_max(pos2(content.left() + 24.0, content.top() + BAR + 1.0), pos2(content.right() - 24.0, content.bottom()));
    bar(ui, &mut v, kind, content);
    if v.section == Section::Functions && kind == Kind::Firebase {
        let saved = app.left;
        app.left = LeftTab::CloudFunctions;
        crate::editor::canvas::workspace::two_columns(app, ui, body.expand2(vec2(12.0, 0.0)).shrink2(vec2(0.0, 10.0)), 300.0, crate::editor::data::sources::list, |app, ui| crate::editor::data::sources::editor(&mut app.local, &mut app.schema, &mut app.dart_preview, &mut app.editor, ui));
        app.left = saved;
    } else if v.section == Section::Push && kind == Kind::Firebase {
        ui.scope_builder(egui::UiBuilder::new().max_rect(body.expand2(vec2(24.0, 0.0))), |ui| crate::setting::app_setting::push::page(app, ui));
    } else {
        ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| {
            egui::ScrollArea::vertical().id_salt(("backend-body", kind.name(), v.section as u8)).auto_shrink([false, false]).show(ui, |ui| {
                ui.add_space(20.0);
                match v.section {
                    Section::Database => database(app, ui, &mut v, kind),
                    Section::Storage => storage(app, ui, &mut v, kind),
                    Section::Users => users(app, ui, &mut v, kind),
                    Section::Secrets => secrets(app, ui, &mut v, kind),
                    Section::Push => push(app, ui, kind),
                    Section::Functions => functions(app, ui, kind),
                }
                ui.add_space(24.0);
            });
        });
    }
    confirm(app, &ctx, &mut v, kind);
    if kind == Kind::Firebase { crate::editor::data::sources::create_collection_dialog(&mut app.schema, &mut app.editor, &ctx); }
    kit::set(&ctx, KEY, v);
}

fn identity_lines(app: &FlowApp, kind: Kind) -> Vec<(String, String)> {
    use crate::core::project_setting::{appwrite, firebase};
    let p = &app.project;
    match kind {
        Kind::Firebase => {
            let db = firebase::DATABASE_ID.or(p, "");
            vec![("PROJECT".into(), firebase::PROJECT_ID.or(p, "")), ("DATABASE".into(), if db.is_empty() { "(default)".into() } else { db })]
        }
        Kind::Supabase => {
            let url = crate::setting::integration::supabase::page::api_url(p);
            let mode = if crate::run::local_backend::supabase(p) { "Local" } else if admin::supabase_ref(&url).is_some() { "Hosted" } else if url.is_empty() { "" } else { "Self-hosted" };
            vec![("API URL".into(), url), ("MODE".into(), mode.into())]
        }
        Kind::Appwrite => vec![("ENDPOINT".into(), appwrite::ENDPOINT.or(p, "")), ("PROJECT".into(), appwrite::PROJECT_ID.or(p, ""))],
    }
}

fn bar(ui: &mut Ui, v: &mut View, kind: Kind, content: Rect) {
    let cy = content.top() + BAR / 2.0;
    let mut x = content.left() + 18.0;
    let deeper = v.table.is_some() || v.bucket.is_some();
    if deeper {
        let b = Rect::from_center_size(pos2(x + 12.0, cy), vec2(26.0, 26.0));
        let hit = ui.interact(b, Id::new("backend-back"), Sense::click());
        ui.painter().rect(b, 6, if hit.hovered() { color(ui, Role::BuildLeftRowHovered) } else { Color32::TRANSPARENT }, Stroke::new(1.0, color(ui, Role::FormFieldEdge)), StrokeKind::Inside);
        kit::text(ui, b.center(), Align2::CENTER_CENTER, "‹", kit::regular(16.0), color(ui, Role::FormText));
        if hit.clicked() {
            if v.edit.is_some() { v.edit = None; } else { v.table = None; v.bucket = None; v.schema = false; }
        }
        x = b.right() + 16.0;
    }
    let mut crumbs = vec![section_name(kind, v.section)];
    if let Some((_, name)) = &v.table { crumbs.push(name.clone()); }
    if let Some(b) = &v.bucket { crumbs.push(b.clone()); }
    if let Some(e) = &v.edit { crumbs.push(if e.id.is_some() { t!("build-backend-editing-row") } else { t!("build-backend-new-row") }); }
    let last = crumbs.len() - 1;
    for (i, c) in crumbs.iter().enumerate() {
        let r = kit::text(ui, pos2(x, cy), Align2::LEFT_CENTER, c, if i == last { kit::semibold(kit::BODY) } else { kit::regular(kit::BODY) }, color(ui, if i == last { Role::FormText } else { Role::FormTextMuted }));
        x = r.right() + 8.0;
        if i < last { let g = kit::glyph(ui, pos2(x + 4.0, cy), icon::CHEVRON_RIGHT, 12.0, color(ui, Role::FormTextMuted)); x = g.right() + 8.0; }
    }
    let r = Rect::from_min_size(pos2(content.right() - 112.0, cy - 15.0), vec2(96.0, 30.0));
    if kit::secondary(ui, r, &t!("build-backend-refresh"), "backend-refresh").clicked() { refresh(); }
}

fn empty(app: &mut FlowApp, ui: &mut Ui, area: Rect) {
    let c = area.center();
    for (i, k) in Kind::ALL.into_iter().enumerate() {
        crate::setting::app_setting::backend::logo(ui, k.name(), Rect::from_center_size(pos2(c.x - 60.0 + 60.0 * i as f32, c.y - 90.0), vec2(36.0, 36.0)));
    }
    kit::text(ui, pos2(c.x, c.y - 36.0), Align2::CENTER_CENTER, &t!("build-backend-empty-title"), kit::semibold(18.0), color(ui, Role::FormText));
    kit::text(ui, pos2(c.x, c.y - 10.0), Align2::CENTER_CENTER, &t!("build-backend-empty-text"), kit::regular(kit::BODY), color(ui, Role::FormTextMuted));
    let b = Rect::from_center_size(pos2(c.x, c.y + 32.0), vec2(200.0, 34.0));
    if kit::accent_button(ui, b, icon::SETTINGS, &t!("build-backend-open-settings"), Id::new("backend-empty-settings"), true, kit::regular(kit::BODY)).clicked() {
        app.left = LeftTab::Settings;
        crate::setting::go_to(&mut app.schema, "Backend");
    }
}

fn title(ui: &mut Ui, title: &str, subtitle: &str) -> Rect {
    let r = kit::row(ui, 46.0);
    kit::text(ui, pos2(r.left(), r.top() + 11.0), Align2::LEFT_CENTER, title, kit::semibold(20.0), color(ui, Role::FormText));
    kit::text(ui, pos2(r.left(), r.top() + 36.0), Align2::LEFT_CENTER, subtitle, kit::regular(kit::BODY), color(ui, Role::FormTextMuted));
    kit::space(ui, 16.0);
    r
}

fn tool(ui: &mut Ui, r: Rect, g: char, label: &str, id: &str) -> bool {
    let w = ui.painter().layout_no_wrap(label.to_string(), kit::regular(kit::BODY), Color32::WHITE).size().x + 44.0;
    let b = Rect::from_min_size(pos2(r.right() - w, r.top()), vec2(w, 32.0));
    let hit = ui.interact(b, Id::new(("backend-button", id)), Sense::click());
    kit::outlined(ui, b, hit.hovered(), color(ui, Role::FormFieldEdge));
    kit::glyph(ui, pos2(b.left() + 17.0, b.center().y), g, 13.0, color(ui, Role::FormText));
    kit::text(ui, pos2(b.left() + 31.0, b.center().y), Align2::LEFT_CENTER, label, kit::regular(kit::BODY), color(ui, Role::FormText));
    hit.clicked()
}

fn notice(app: &mut FlowApp, ui: &mut Ui, kind: Kind, message: &str) {
    let width = ui.available_width();
    let h = kit::paragraph_height(ui, message, kit::regular(kit::BODY), width - 200.0, 19.0) + 20.0;
    let r = kit::row(ui, h.max(44.0));
    ui.painter().rect(r, 6, color(ui, Role::WarningFill), Stroke::new(1.0, color(ui, Role::WarningEdge)), StrokeKind::Inside);
    kit::glyph(ui, pos2(r.left() + 18.0, r.top() + 21.0), icon::TRIANGLE_ALERT, 13.0, color(ui, Role::Warning));
    kit::paragraph(ui, pos2(r.left() + 36.0, r.top() + 12.0), message, kit::regular(kit::BODY), color(ui, Role::FormText), width - 200.0, 19.0);
    if message == admin::NO_ADMIN || message.contains("Project Settings") {
        let b = Rect::from_min_size(pos2(r.right() - 150.0, r.top() + 6.0), vec2(140.0, 32.0));
        if kit::secondary(ui, b, &t!("build-backend-settings"), ("backend-notice-settings", kind.name())).clicked() { open_settings(app, kind); }
    }
    kit::space(ui, 16.0);
}

fn loading(ui: &mut Ui) {
    let r = kit::row(ui, 30.0);
    kit::text(ui, pos2(r.left(), r.center().y), Align2::LEFT_CENTER, &t!("build-backend-loading"), kit::regular(kit::BODY), color(ui, Role::FormTextMuted));
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(150));
}

fn known_tables(app: &FlowApp, kind: Kind) -> Vec<String> {
    match kind {
        Kind::Firebase => app.project.collections.iter().map(|c| c.name.clone()).collect(),
        Kind::Supabase => crate::core::project_setting::supabase::SCHEMA_JSON.parse::<Value>(&app.project)
            .map(|s| crate::setting::integration::supabase::backend::schema_tables(&s).into_iter().map(|t| t.name).collect()).unwrap_or_default(),
        Kind::Appwrite => {
            let db = crate::setting::integration::appwrite::database_id(&app.project);
            crate::setting::integration::appwrite::collections(&app.project).map(|t| format!("{db}/{}", t.name)).collect()
        }
    }
}

fn database(app: &mut FlowApp, ui: &mut Ui, v: &mut View, kind: Kind) {
    if let Some((id, name)) = v.table.clone() {
        if v.edit.is_some() { return edit_row(app, ui, v, kind, &id, &name); }
        return records(app, ui, v, kind, &id, &name);
    }
    let r = title(ui, &t!("build-backend-database"), &t!("build-backend-database-help"));
    if kind == Kind::Firebase && tool(ui, Rect::from_min_size(pos2(r.right() - 200.0, r.top() + 4.0), vec2(200.0, 32.0)), icon::PLUS, &t!("build-data-create-collection"), "new-collection") {
        crate::editor::data::sources::open_create_collection(ui.ctx());
    }
    let known = known_tables(app, kind);
    let connect = || admin_access::connector(&app.project, kind);
    let k2 = known.clone();
    let result = fetch(ui.ctx(), format!("{}-tables", kind.name()), move || { let c = connect(); move || c()?.tables(&k2) });
    let tables: Vec<Table> = match result {
        None => { loading(ui); known.iter().map(|n| Table { id: n.clone(), name: n.clone(), count: None }).collect() }
        Some(Ok(t)) => t,
        Some(Err(e)) => { notice(app, ui, kind, &e); known.iter().map(|n| Table { id: n.clone(), name: n.clone(), count: None }).collect() }
    };
    if tables.is_empty() {
        let r = kit::row(ui, 40.0);
        kit::text(ui, pos2(r.left(), r.center().y), Align2::LEFT_CENTER, &t!("build-backend-no-tables"), kit::regular(kit::BODY), color(ui, Role::FormTextMuted));
        return;
    }
    let width = ui.available_width();
    let columns = if width > 900.0 { 3 } else if width > 560.0 { 2 } else { 1 };
    let w = (width - 12.0 * (columns as f32 - 1.0)) / columns as f32;
    for chunk in tables.chunks(columns) {
        let r = kit::row(ui, 40.0);
        for (i, t) in chunk.iter().enumerate() {
            let c = Rect::from_min_size(pos2(r.left() + (w + 12.0) * i as f32, r.top()), vec2(w, 40.0));
            let hit = ui.interact(c, Id::new(("backend-table", &t.id)), Sense::click());
            ui.painter().rect(c, 6, if hit.hovered() { color(ui, Role::BuildLeftRowHovered) } else { Color32::TRANSPARENT }, Stroke::new(1.0, color(ui, Role::FormFieldEdge)), StrokeKind::Inside);
            kit::glyph(ui, pos2(c.left() + 18.0, c.center().y), icon::DATABASE, 13.0, color(ui, Role::FormTextMuted));
            kit::text(ui, pos2(c.left() + 36.0, c.center().y), Align2::LEFT_CENTER, &t.name, egui::FontId::monospace(12.5), color(ui, Role::FormText));
            let count = t.count.map(|n| if n == 1 { t!("build-backend-row") } else { let n = n.to_string(); t!("build-backend-rows", count = n.as_str()) }).unwrap_or_else(|| "—".into());
            kit::text(ui, pos2(c.right() - 14.0, c.center().y), Align2::RIGHT_CENTER, &count, egui::FontId::monospace(11.5), color(ui, Role::FormTextMuted));
            if hit.clicked() { v.table = Some((t.id.clone(), t.name.clone())); v.schema = false; }
        }
        kit::space(ui, 10.0);
    }
}

fn columns(app: &FlowApp, kind: Kind, table: &str, rows: &[Row]) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    if kind == Kind::Firebase || kind == Kind::Appwrite { out.push("id".into()); }
    if kind == Kind::Firebase {
        if let Some(c) = app.project.collections.iter().find(|c| c.name == table) { out.extend(c.fields.iter().map(|f| f.name.clone())); }
    }
    for r in rows { for k in r.values.keys() { if !out.contains(k) { out.push(k.clone()); } } }
    out
}

fn cell(row: &Row, column: &str, kind: Kind) -> String {
    if column == "id" && kind != Kind::Supabase { return row.id.clone(); }
    row.values.get(column).map(admin::shown).unwrap_or_default()
}

fn records(app: &mut FlowApp, ui: &mut Ui, v: &mut View, kind: Kind, id: &str, name: &str) {
    let r = title(ui, &t!("build-backend-records", table = name), &t!("build-backend-records-help"));
    let add = Rect::from_min_size(pos2(r.right() - 120.0, r.top() + 4.0), vec2(120.0, 32.0));
    let connect = || admin_access::connector(&app.project, kind);
    let table = id.to_string();
    let result = fetch(ui.ctx(), format!("{}-rows-{id}", kind.name()), move || { let c = connect(); move || c()?.rows(&table) });
    let rows = match &result { Some(Ok(r)) => r.clone(), _ => vec![] };
    let cols = columns(app, kind, name, &rows);
    if tool(ui, add, icon::PLUS, &t!("build-backend-add-row"), "add-row") {
        v.edit = Some(Edit { id: None, fields: cols.iter().filter(|c| *c != "id").map(|c| (c.clone(), String::new(), None)).collect(), extra: String::new() });
    }
    if kind == Kind::Firebase && app.project.collections.iter().any(|c| c.name == name) {
        let label = if v.schema { t!("build-backend-hide-schema") } else { t!("build-backend-schema") };
        if tool(ui, Rect::from_min_size(pos2(add.left() - 140.0, add.top()), vec2(130.0, 32.0)), icon::SLIDERS, &label, "schema") { v.schema = !v.schema; }
        if v.schema {
            let i = app.project.collections.iter().position(|c| c.name == name).unwrap_or(0);
            let names = crate::editor::data::values::type_names(&app.project);
            let collection = &mut app.project.setup().collections[i];
            crate::editor::data::values::field_table(ui, &mut collection.fields, false, true, &names, &[], "");
            ui.add_space(8.0);
            if ui.button(t!("build-canvas-add-field")).clicked() {
                let n = (1..).map(|n| format!("field{n}")).find(|n| !collection.fields.iter().any(|f| &f.name == n)).unwrap();
                collection.fields.push(crate::core::model::Variable::new(&n, crate::core::model::VarType::String, ""));
            }
            kit::space(ui, 20.0);
        }
    }
    match result {
        None => return loading(ui),
        Some(Err(e)) => return notice(app, ui, kind, &e),
        Some(Ok(_)) => {}
    }
    if rows.is_empty() {
        let r = kit::row(ui, 40.0);
        kit::text(ui, pos2(r.left(), r.center().y), Align2::LEFT_CENTER, &t!("build-backend-no-rows"), kit::regular(kit::BODY), color(ui, Role::FormTextMuted));
        return;
    }
    let cw = 170.0;
    egui::ScrollArea::horizontal().id_salt(("backend-records", id)).show(ui, |ui| {
        let width = (cols.len() as f32 * cw).max(ui.available_width());
        let head = ui.allocate_exact_size(vec2(width, 36.0), Sense::hover()).0;
        for (i, c) in cols.iter().enumerate() {
            let x = head.left() + cw * i as f32;
            let clip = ui.painter().with_clip_rect(Rect::from_min_size(pos2(x, head.top()), vec2(cw - 12.0, 36.0)));
            clip.text(pos2(x, head.center().y), Align2::LEFT_CENTER, c, kit::semibold(12.5), color(ui, Role::FormTextMuted));
        }
        ui.painter().hline(head.left()..=head.left() + width, head.bottom(), Stroke::new(1.0, color(ui, Role::FormFieldEdge)));
        for row in rows.iter() {
            let (r, hit) = ui.allocate_exact_size(vec2(width, 34.0), Sense::click());
            if hit.hovered() { ui.painter().rect_filled(r, 0, color(ui, Role::BuildLeftRowHovered)); }
            for (i, c) in cols.iter().enumerate() {
                let x = r.left() + cw * i as f32;
                let clip = ui.painter().with_clip_rect(Rect::from_min_size(pos2(x, r.top()), vec2(cw - 12.0, 34.0)));
                clip.text(pos2(x, r.center().y), Align2::LEFT_CENTER, cell(row, c, kind), egui::FontId::monospace(11.5), color(ui, Role::FormText));
            }
            if hit.clicked() {
                let fields = cols.iter().filter(|c| !(*c == "id" && kind != Kind::Supabase)).map(|c| (c.clone(), row.values.get(c).map(admin::shown).unwrap_or_default(), row.values.get(c).cloned())).collect();
                v.edit = Some(Edit { id: Some(row.id.clone()), fields, extra: String::new() });
            }
        }
    });
}

fn type_of(v: Option<&Value>) -> &'static str {
    match v { Some(Value::Bool(_)) => "boolean", Some(Value::Number(_)) => "number", Some(Value::String(_)) => "string", Some(Value::Array(_)) => "array", Some(Value::Object(_)) => "map", Some(Value::Null) => "null", None => "new" }
}

fn edit_row(app: &mut FlowApp, ui: &mut Ui, v: &mut View, kind: Kind, id: &str, name: &str) {
    let Some(mut e) = v.edit.take() else { return };
    let heading = if e.id.is_some() { t!("build-backend-editing-in", table = name) } else { t!("build-backend-new-in", table = name) };
    title(ui, &heading, &e.id.clone().unwrap_or_default());
    let width = ui.available_width();
    let field_w = (width * 0.5).min(460.0);
    for (i, (key, text, before)) in e.fields.iter_mut().enumerate() {
        let r = kit::row(ui, 62.0);
        kit::text(ui, pos2(r.left(), r.top() + 18.0), Align2::LEFT_CENTER, key, kit::semibold(kit::BODY), color(ui, Role::FormText));
        kit::text(ui, pos2(r.left(), r.top() + 38.0), Align2::LEFT_CENTER, type_of(before.as_ref()), kit::regular(kit::NOTE), color(ui, Role::FormTextMuted));
        let f = Rect::from_min_size(pos2(r.right() - field_w, r.top() + 14.0), vec2(field_w, 32.0));
        let fid = Id::new(("backend-edit-field", i));
        kit::field_frame(ui, f, ui.memory(|m| m.has_focus(fid)), kit::Border::Normal);
        let readonly = kind == Kind::Supabase && key.as_str() == "id" && e.id.is_some();
        if readonly {
            kit::text(ui, pos2(f.left() + 10.0, f.center().y), Align2::LEFT_CENTER, text, kit::regular(kit::BODY), color(ui, Role::FormTextMuted));
        } else {
            kit::line_edit(ui, f, fid, text, Some(&t!("build-backend-enter-value", field = key.as_str())), (10, 10), false);
        }
        ui.painter().hline(r.left()..=r.right(), r.bottom(), Stroke::new(1.0, color(ui, Role::FormFieldEdge)));
    }
    if kind != Kind::Supabase {
        let r = kit::row(ui, 56.0);
        let f = Rect::from_min_size(pos2(r.left(), r.top() + 12.0), vec2(240.0, 32.0));
        let fid = Id::new("backend-edit-new-field");
        kit::field_frame(ui, f, ui.memory(|m| m.has_focus(fid)), kit::Border::Normal);
        kit::line_edit(ui, f, fid, &mut e.extra, Some(&t!("build-backend-new-field")), (10, 10), false);
        let add = Rect::from_min_size(pos2(f.right() + 10.0, f.top()), vec2(90.0, 32.0));
        if kit::secondary(ui, add, &t!("build-backend-add-field"), "backend-add-field").clicked() && !e.extra.trim().is_empty() && !e.fields.iter().any(|f| f.0 == e.extra.trim()) {
            e.fields.push((e.extra.trim().to_string(), String::new(), None));
            e.extra.clear();
        }
    }
    kit::space(ui, 18.0);
    let r = kit::row(ui, 34.0);
    let save = Rect::from_min_size(pos2(r.right() - 110.0, r.top()), vec2(110.0, 34.0));
    let cancel = Rect::from_min_size(pos2(save.left() - 96.0, r.top()), vec2(86.0, 34.0));
    if kit::primary(ui, save, None, &t!("build-backend-save"), true, "backend-save-row").clicked() {
        let values: Map<String, Value> = e.fields.iter()
            .filter(|(k, text, before)| !(kind == Kind::Supabase && k.as_str() == "id" && e.id.is_some()) && match before { Some(b) => admin::shown(b) != *text, None => !text.trim().is_empty() })
            .map(|(k, text, before)| (k.clone(), admin::typed(text, before.as_ref()))).collect();
        let (table, row) = (id.to_string(), e.id.clone());
        act(app, ui.ctx(), kind, t!("build-backend-saved"), move |c| c.save_row(&table, row.as_deref(), &values));
        return;
    }
    if kit::secondary(ui, cancel, &t!("cancel"), "backend-cancel-row").clicked() { return; }
    if let Some(row) = e.id.clone() {
        let delete = Rect::from_min_size(r.min, vec2(110.0, 34.0));
        let hit = ui.interact(delete, Id::new("backend-delete-row"), Sense::click());
        ui.painter().rect(delete, 6, if hit.hovered() { color(ui, Role::DangerSurface) } else { Color32::TRANSPARENT }, Stroke::new(1.0, color(ui, Role::DangerEdge)), StrokeKind::Inside);
        kit::text(ui, delete.center(), Align2::CENTER_CENTER, &t!("build-backend-delete-row"), kit::regular(kit::BODY), color(ui, Role::ErrorText));
        if hit.clicked() { v.confirm = Some((Section::Database, row, id.to_string())); }
    }
    v.edit = Some(e);
}

fn list(ui: &mut Ui, items: &[Item], id: &str, delete: bool) -> (Option<usize>, Option<usize>) {
    let (mut picked, mut removed) = (None, None);
    let width = ui.available_width();
    for (i, item) in items.iter().enumerate() {
        let (r, hit) = ui.allocate_exact_size(vec2(width, 40.0), Sense::click());
        if hit.hovered() { ui.painter().rect_filled(r, 4, color(ui, Role::BuildLeftRowHovered)); }
        kit::text(ui, pos2(r.left() + 12.0, r.center().y), Align2::LEFT_CENTER, if item.name.is_empty() { &item.id } else { &item.name }, kit::regular(kit::BODY), color(ui, Role::FormText));
        kit::text(ui, pos2(r.left() + width * 0.45, r.center().y), Align2::LEFT_CENTER, &item.id, egui::FontId::monospace(11.0), color(ui, Role::FormTextMuted));
        let dx = if delete { 44.0 } else { 12.0 };
        kit::text(ui, pos2(r.right() - dx, r.center().y), Align2::RIGHT_CENTER, &item.detail, kit::regular(kit::NOTE), color(ui, Role::FormTextMuted));
        if delete {
            let b = Rect::from_center_size(pos2(r.right() - 18.0, r.center().y), vec2(26.0, 26.0));
            let bin = ui.interact(b, Id::new(("backend-delete", id, i)), Sense::click());
            kit::glyph(ui, b.center(), icon::TRASH, 13.0, color(ui, if bin.hovered() { Role::ErrorText } else { Role::FormTextMuted }));
            if bin.clicked() { removed = Some(i); }
        }
        if hit.clicked() && removed.is_none() { picked = Some(i); }
        ui.painter().hline(r.left()..=r.right(), r.bottom(), Stroke::new(1.0, color(ui, Role::FormFieldEdge)));
    }
    (picked, removed)
}

fn listed<T: Clone + Send + Sync + 'static>(app: &mut FlowApp, ui: &mut Ui, kind: Kind, key: String, work: impl FnOnce(Conn) -> Result<T, String> + Send + 'static) -> Option<T> {
    let make = || admin_access::connector(&app.project, kind);
    match fetch(ui.ctx(), format!("{}-{key}", kind.name()), move || { let connect = make(); move || work(connect()?) }) {
        None => { loading(ui); None }
        Some(Err(e)) => { notice(app, ui, kind, &e); None }
        Some(Ok(t)) => Some(t),
    }
}

fn storage(app: &mut FlowApp, ui: &mut Ui, v: &mut View, kind: Kind) {
    if let Some(bucket) = v.bucket.clone() {
        title(ui, &bucket, &t!("build-backend-files-help"));
        let b = bucket.clone();
        if let Some(files) = listed(app, ui, kind, format!("files-{bucket}"), move |c| c.files(&b)) {
            if files.is_empty() { empty_line(ui, &t!("build-backend-no-files")); }
            list(ui, &files, "files", false);
        }
        return;
    }
    title(ui, &t!("build-backend-storage"), &t!("build-backend-storage-help"));
    if let Some(buckets) = listed(app, ui, kind, "buckets".into(), |c| c.buckets()) {
        if buckets.is_empty() { empty_line(ui, &t!("build-backend-no-buckets")); }
        if let (Some(i), _) = list(ui, &buckets, "buckets", false) { v.bucket = Some(buckets[i].id.clone()); }
    }
}

fn empty_line(ui: &mut Ui, s: &str) {
    let r = kit::row(ui, 36.0);
    kit::text(ui, pos2(r.left(), r.center().y), Align2::LEFT_CENTER, s, kit::regular(kit::BODY), color(ui, Role::FormTextMuted));
}

fn pair_form(ui: &mut Ui, v: &mut (String, String), labels: (&str, &str), password: bool, id: &str) -> Option<bool> {
    let r = kit::row(ui, 36.0);
    let w = ((r.width() - 220.0) / 2.0).min(280.0);
    let a = Rect::from_min_size(r.min, vec2(w, 32.0));
    let b = Rect::from_min_size(pos2(a.right() + 10.0, r.top()), vec2(w, 32.0));
    for (rect, value, hint, secret, n) in [(a, &mut v.0, labels.0, false, 0), (b, &mut v.1, labels.1, password, 1)] {
        let fid = Id::new(("backend-form", id, n));
        kit::field_frame(ui, rect, ui.memory(|m| m.has_focus(fid)), kit::Border::Normal);
        kit::line_edit(ui, rect, fid, value, Some(hint), (10, 10), secret);
    }
    let ok = Rect::from_min_size(pos2(b.right() + 10.0, r.top()), vec2(90.0, 32.0));
    let cancel = Rect::from_min_size(pos2(ok.right() + 8.0, r.top()), vec2(80.0, 32.0));
    let ready = !v.0.trim().is_empty() && !v.1.is_empty();
    let out = if kit::primary(ui, ok, None, &t!("build-backend-save"), ready, ("backend-form-ok", id)).clicked() && ready { Some(true) }
        else if kit::secondary(ui, cancel, &t!("cancel"), ("backend-form-cancel", id)).clicked() { Some(false) } else { None };
    kit::space(ui, 14.0);
    out
}

fn users(app: &mut FlowApp, ui: &mut Ui, v: &mut View, kind: Kind) {
    let r = title(ui, &t!("build-backend-users"), &t!("build-backend-users-help"));
    if v.user.is_none() && tool(ui, Rect::from_min_size(pos2(r.right() - 140.0, r.top() + 4.0), vec2(140.0, 32.0)), icon::USER_PLUS, &t!("build-backend-add-user"), "add-user") { v.user = Some(Default::default()); }
    let link = kit::row(ui, 20.0);
    let l = kit::text(ui, pos2(link.left(), link.center().y), Align2::LEFT_CENTER, &t!("build-backend-sign-in-methods"), kit::regular(kit::BODY), color(ui, Role::FormLink));
    if ui.interact(l.expand(2.0), Id::new("backend-auth-link"), Sense::click()).clicked() { app.left = LeftTab::Settings; crate::setting::go_to(&mut app.schema, "Authentication"); }
    kit::space(ui, 12.0);
    if let Some(mut form) = v.user.take() {
        match pair_form(ui, &mut form, ("email@example.com", &t!("build-backend-password")), true, "user") {
            Some(true) => { let (email, password) = form.clone(); act(app, ui.ctx(), kind, t!("build-backend-user-added"), move |c| c.add_user(email.trim(), &password)); }
            Some(false) => {}
            None => v.user = Some(form),
        }
    }
    if let Some(users) = listed(app, ui, kind, "users".into(), |c| c.users()) {
        if users.is_empty() { empty_line(ui, &t!("build-backend-no-users")); }
        if let (_, Some(i)) = list(ui, &users, "users", true) { v.confirm = Some((Section::Users, users[i].id.clone(), users[i].name.clone())); }
    }
}

fn secrets(app: &mut FlowApp, ui: &mut Ui, v: &mut View, kind: Kind) {
    let r = title(ui, &t!("build-backend-secrets"), &t!("build-backend-secrets-help"));
    if v.secret.is_none() && tool(ui, Rect::from_min_size(pos2(r.right() - 140.0, r.top() + 4.0), vec2(140.0, 32.0)), icon::PLUS, &t!("build-backend-add-secret"), "add-secret") { v.secret = Some(Default::default()); }
    if let Some(mut form) = v.secret.take() {
        match pair_form(ui, &mut form, ("NAME", &t!("build-backend-value")), true, "secret") {
            Some(true) => { let (name, value) = form.clone(); act(app, ui.ctx(), kind, t!("build-backend-secret-saved"), move |c| c.set_secret(name.trim(), &value)); }
            Some(false) => {}
            None => v.secret = Some(form),
        }
    }
    if let Some(items) = listed(app, ui, kind, "secrets".into(), |c| c.secrets()) {
        if items.is_empty() { empty_line(ui, &t!("build-backend-no-secrets")); }
        if let (_, Some(i)) = list(ui, &items, "secrets", true) { v.confirm = Some((Section::Secrets, items[i].id.clone(), items[i].name.clone())); }
    }
}

fn push(app: &mut FlowApp, ui: &mut Ui, kind: Kind) {
    title(ui, &t!("build-backend-push"), &t!("build-backend-push-help"));
    if kind == Kind::Supabase {
        let width = ui.available_width();
        let text = t!("build-backend-push-supabase");
        let h = kit::paragraph_height(ui, &text, kit::regular(kit::BODY), width, 19.0);
        let r = kit::row(ui, h);
        kit::paragraph(ui, r.min, &text, kit::regular(kit::BODY), color(ui, Role::FormText), width, 19.0);
        kit::space(ui, 14.0);
        let r = kit::row(ui, 32.0);
        if kit::secondary(ui, Rect::from_min_size(r.min, vec2(170.0, 32.0)), &t!("build-backend-push-use-firebase"), "backend-push-firebase").clicked() { open_settings(app, Kind::Firebase); }
        if kit::secondary(ui, Rect::from_min_size(pos2(r.left() + 180.0, r.top()), vec2(150.0, 32.0)), "OneSignal", "backend-push-onesignal").clicked() { app.left = LeftTab::Settings; crate::setting::go_to(&mut app.schema, "OneSignal"); }
        return;
    }
    if let Some(items) = listed(app, ui, kind, "push".into(), |c| c.push()) {
        if items.is_empty() { empty_line(ui, &t!("build-backend-no-push")); }
        list(ui, &items, "push", false);
    }
}

fn functions(app: &mut FlowApp, ui: &mut Ui, kind: Kind) {
    title(ui, kind.functions(), &t!("build-backend-functions-help"));
    if let Some(items) = listed(app, ui, kind, "functions".into(), |c| c.functions()) {
        if items.is_empty() { empty_line(ui, &t!("build-backend-no-functions")); }
        list(ui, &items, "functions", false);
    }
}

fn confirm(app: &mut FlowApp, ctx: &egui::Context, v: &mut View, kind: Kind) {
    let Some((section, id, name)) = v.confirm.clone() else { return };
    kit::dim_alpha(ctx, "backend-confirm-dim", 115);
    let rect = Rect::from_center_size(ctx.content_rect().center(), vec2(400.0, 130.0));
    let mut close = false;
    egui::Area::new(Id::new("backend-confirm")).order(egui::Order::Foreground).fixed_pos(rect.min).show(ctx, |ui| {
        ui.allocate_rect(rect, Sense::click());
        ui.painter().rect(rect, 12, color(ui, Role::FormSurface), Stroke::new(1.0, color(ui, Role::FormChipEdge)), StrokeKind::Inside);
        let shown = if name.is_empty() { id.clone() } else { name.clone() };
        kit::paragraph(ui, pos2(rect.left() + 24.0, rect.top() + 22.0), &t!("build-backend-delete-question", name = shown.as_str()), kit::semibold(14.0), color(ui, Role::BuildSettingBright), 352.0, 21.0);
        let delete = Rect::from_min_size(pos2(rect.right() - 96.0, rect.bottom() - 46.0), vec2(72.0, 32.0));
        let cancel = Rect::from_min_size(pos2(delete.left() - 84.0, delete.top()), vec2(76.0, 32.0));
        if kit::secondary(ui, cancel, &t!("cancel"), "backend-confirm-cancel").clicked() { close = true; }
        let hit = ui.interact(delete, Id::new("backend-confirm-delete"), Sense::click());
        ui.painter().rect_filled(delete, 6, color(ui, if hit.hovered() { Role::BuildSettingFirebaseDeleteHover } else { Role::BuildSettingFirebaseDelete }));
        ui.painter().text(delete.center(), Align2::CENTER_CENTER, t!("delete"), kit::regular(kit::BODY), color(ui, Role::AccentText));
        if hit.clicked() {
            close = true;
            let done = t!("build-backend-deleted");
            match section {
                Section::Users => act(app, ctx, kind, done, move |c| c.delete_user(&id)),
                Section::Secrets => act(app, ctx, kind, done, move |c| c.delete_secret(&id)),
                _ => {
                    let table = name.clone();
                    v.edit = None;
                    act(app, ctx, kind, done, move |c| c.delete_row(&table, &id));
                }
            }
        }
    });
    if close || ctx.input(|i| i.key_pressed(egui::Key::Escape)) { v.confirm = None; }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gate::audit::ui_test::{click, frame};

    const SIZE: [f32; 2] = [1600.0, 1000.0];

    fn texts(ctx: &egui::Context, app: &mut FlowApp) -> Vec<String> {
        for _ in 0..2 { frame(ctx, app, SIZE, vec![]); }
        let output = frame(ctx, app, SIZE, vec![]);
        crate::gate::settings_parity::texts(&output.shapes).into_iter().map(|(_, t)| t).collect()
    }

    fn backend_tab(ctx: &egui::Context) -> FlowApp {
        let mut app = FlowApp::for_test_sample(ctx);
        app.left = LeftTab::Backend;
        let p = app.project.setup();
        crate::setting::project_setup::firebase::export::disconnect(p);
        for flag in [crate::core::project_setting::firebase::ENABLED, crate::core::project_setting::supabase::ENABLED, crate::core::project_setting::appwrite::ENABLED] { flag.set(p, false); }
        crate::core::project_setting::local::SUPABASE.clear(p);
        app
    }

    #[test]
    fn saving_a_key_or_changing_the_settings_reads_the_backend_again() {
        use crate::core::project_setting::appwrite;
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        appwrite::ENABLED.set(&mut p, true);
        appwrite::ENDPOINT.set(&mut p, "https://cloud.appwrite.io/v1");
        appwrite::PROJECT_ID.set(&mut p, "backend-tab-stamp");
        let (before, generation_before) = (fingerprint(&p, Kind::Appwrite), generation());
        admin_access::store(&p, admin_access::Slot::AppwriteApiKey, "standard_stamp").unwrap();
        let saved = fingerprint(&p, Kind::Appwrite);
        assert!(saved != before && generation() > generation_before, "a saved key reads the backend again");
        appwrite::DATABASE_ID.set(&mut p, "shop");
        assert_ne!(fingerprint(&p, Kind::Appwrite), saved, "a changed setting reads it again");
        assert_eq!(fingerprint(&p, Kind::Supabase), fingerprint(&p, Kind::Supabase));
        admin_access::clear(&p, admin_access::Slot::AppwriteApiKey);
        p.data_types.push(crate::core::model::DataType { name: "todos".into(), fields: vec![], folder: "Appwrite".into() });
        let ctx = egui::Context::default();
        let mut app = backend_tab(&ctx);
        *app.project.setup() = p;
        assert_eq!(known_tables(&app, Kind::Appwrite), vec!["shop/todos".to_string()]);
    }

    #[test]
    fn the_rail_shows_backend_instead_of_firestore_and_cloud_functions() {
        let ctx = egui::Context::default();
        let mut app = backend_tab(&ctx);
        let shown = texts(&ctx, &mut app);
        assert!(shown.iter().any(|t| t == &t!("build-backend-empty-title")), "{shown:?}");
        click(&ctx, &mut app, SIZE, &t!("build-backend-open-settings"));
        assert_eq!(app.left, LeftTab::Settings);
        assert_eq!(crate::setting::SECTIONS[app.schema.settings_sel].name, "Backend");
    }

    #[test]
    fn each_enabled_backend_has_a_tab_and_the_same_six_sections() {
        let ctx = egui::Context::default();
        let mut app = backend_tab(&ctx);
        crate::core::project_setting::supabase::ENABLED.set(app.project.scope(), true);
        crate::core::project_setting::appwrite::ENABLED.set(app.project.scope(), true);
        crate::core::project_setting::firebase::ENABLED.set(app.project.scope(), true);
        let shown = texts(&ctx, &mut app);
        for s in ["Firebase", "Supabase", "Appwrite", "Database", "Storage", "Users", "Secrets", "Push Notifications", "Cloud Functions"] {
            assert!(shown.iter().any(|t| t == s), "{s}: {shown:?}");
        }
        click(&ctx, &mut app, SIZE, "Supabase");
        let shown = texts(&ctx, &mut app);
        assert!(shown.iter().any(|t| t == "Edge Functions") && !shown.iter().any(|t| t == "Cloud Functions"), "{shown:?}");
        click(&ctx, &mut app, SIZE, "Appwrite");
        let shown = texts(&ctx, &mut app);
        assert!(shown.iter().any(|t| t == "Functions") && !shown.iter().any(|t| t == "Edge Functions"), "{shown:?}");
        for _ in 0..40 {
            let shown = texts(&ctx, &mut app);
            if shown.iter().any(|t| t.starts_with("Set the Appwrite endpoint")) { return; }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        panic!("without an endpoint the Database section says what to set");
    }

    #[test]
    fn the_authentication_backend_tab_comes_first_until_the_user_reorders_it() {
        use crate::core::project_setting as setting;
        let ctx = egui::Context::default();
        let mut app = backend_tab(&ctx);
        for flag in [setting::firebase::ENABLED, setting::supabase::ENABLED, setting::appwrite::ENABLED] { flag.set(app.project.scope(), true); }
        setting::auth::ENABLED.set(app.project.scope(), true);
        setting::auth::TYPE.set(app.project.scope(), "Appwrite");
        assert_eq!(enabled(&app), [Kind::Appwrite, Kind::Firebase, Kind::Supabase]);
        let project = app.project.clone();
        app.backend_order.move_to(&project, Kind::Supabase, Kind::Appwrite);
        assert_eq!(enabled(&app), [Kind::Supabase, Kind::Appwrite, Kind::Firebase]);
    }

    #[test]
    fn firebase_collections_are_listed_and_open_their_records() {
        let ctx = egui::Context::default();
        let mut app = backend_tab(&ctx);
        crate::core::project_setting::firebase::ENABLED.set(app.project.scope(), true);
        crate::core::project_setting::firebase::PROJECT_ID.set(app.project.scope(), "demo-backend-tab");
        app.project.setup().collections = app.project.data_types.clone();
        let first = app.project.collections.first().map(|c| c.name.clone());
        let shown = texts(&ctx, &mut app);
        if let Some(name) = first {
            assert!(shown.iter().any(|t| *t == name), "{name}: {shown:?}");
            click(&ctx, &mut app, SIZE, &name);
            let shown = texts(&ctx, &mut app);
            assert!(shown.iter().any(|t| *t == t!("build-backend-records", table = name.as_str())), "{shown:?}");
            assert!(shown.iter().any(|t| *t == t!("build-backend-schema")));
        }
        assert!(shown.iter().any(|t| *t == t!("build-data-create-collection")));
    }
}

