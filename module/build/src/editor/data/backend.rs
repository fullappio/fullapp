use crate::editor::data::backend_panels;
use crate::setting::app_setting::admin_access;
use crate::setting::integration::admin::{self, Conn, Item, Kind, Section};
use crate::studio::*;
use egui::{pos2, vec2, Align2, Color32, Id, Rect, Sense, Stroke, StrokeKind, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use fullapp_ui::control::{self as kit, icon};
use serde_json::Value;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

const NAV: f32 = 200.0;
const BAR: f32 = 38.0;
const KEY: &str = "backend-tab";
const STAMP: &str = "backend-tab-stamp";
static GENERATION: AtomicU64 = AtomicU64::new(0);

pub(crate) const COL_TYPES: [&str; 6] = ["string", "integer", "double", "boolean", "datetime", "json"];
pub(crate) const APPWRITE_RUNTIMES: [&str; 3] = ["node-22", "python-3.11", "dart-3.5"];
pub(crate) const FIREBASE_RUNTIMES: [&str; 2] = ["nodejs20", "nodejs18"];

#[derive(Clone, Default)]
pub(crate) struct View {
    pub kind: Option<Kind>,
    pub section: Section,
    pub table: Option<(String, String)>,
    pub edit: Option<Edit>,
    pub bucket: Option<String>,
    pub schema: bool,
    pub user: Option<(String, String)>,
    pub secret: Option<(String, String)>,
    pub confirm: Option<ConfirmTarget>,
    pub create_table: Option<CreateTableDraft>,
    pub alter_col: ColumnDraft,
    pub sql_open: bool,
    pub sql_query: String,
    pub rules_open: bool,
    pub rules_draft: String,
    pub rules_loaded_gen: u64,
    pub new_bucket: Option<NewBucketDraft>,
    pub live_functions: bool,
    pub func_editor: Option<FuncEditorState>,
    pub func_invoke: Option<FuncInvokeState>,
    pub push_open: bool,
    pub push_send: PushSendState,
}

#[derive(Clone, Default)]
pub(crate) struct Edit {
    pub id: Option<String>,
    pub fields: Vec<(String, String, Option<Value>)>,
    pub extra: String,
}

#[derive(Clone, Debug)]
pub(crate) enum ConfirmTarget {
    Row { table: String, id: String },
    Table { id: String, name: String },
    Bucket { id: String, name: String },
    File { bucket: String, id: String, name: String },
    User { id: String, name: String },
    Secret { id: String, name: String },
    Function { id: String, name: String },
}

impl ConfirmTarget {
    fn label(&self) -> &str {
        match self {
            ConfirmTarget::Row { id, .. } => id,
            ConfirmTarget::Table { id, name }
            | ConfirmTarget::Bucket { id, name }
            | ConfirmTarget::File { id, name, .. }
            | ConfirmTarget::User { id, name }
            | ConfirmTarget::Secret { id, name }
            | ConfirmTarget::Function { id, name } => if name.is_empty() { id } else { name },
        }
    }
}

#[derive(Clone, Default)]
pub(crate) struct ColumnDraft {
    pub name: String,
    pub ty_idx: usize,
    pub required: bool,
}

#[derive(Clone, Default)]
pub(crate) struct CreateTableDraft {
    pub name: String,
    pub columns: Vec<ColumnDraft>,
}

#[derive(Clone, Default)]
pub(crate) struct NewBucketDraft {
    pub name: String,
    pub public: bool,
}

#[derive(Clone, Default)]
pub(crate) struct FuncEditorState {
    pub editing: bool,
    pub id: String,
    pub name: String,
    pub runtime_idx: usize,
    pub verify_jwt: bool,
    pub code: String,
}

#[derive(Clone, Default)]
pub(crate) struct FuncInvokeState {
    pub id: String,
    pub name: String,
    pub payload: String,
}

#[derive(Clone, Default)]
pub(crate) struct PushSendState {
    pub title: String,
    pub body: String,
    pub target: String,
}

pub(crate) type Pending<T> = Arc<Mutex<Option<Result<T, String>>>>;

#[derive(Clone, Default)]
pub(crate) struct AsyncJob<T> {
    pub slot: Pending<T>,
    pub running: bool,
    pub output: Option<Result<T, String>>,
}

pub(crate) fn generation() -> u64 { GENERATION.load(Ordering::Relaxed) }

/// Reads every backend again (the tab's Refresh, a saved or removed admin secret, a moved secret). Changes of a
/// backend's settings, identity or admin access are also seen on their own: they change its `fingerprint`.
pub fn refresh() { GENERATION.fetch_add(1, Ordering::Relaxed); }

/// What the reads of a backend depend on: its settings (and the local backend's), its identity and its admin secrets.
pub fn fingerprint(p: &crate::core::model::Project, kind: Kind) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    let prefix = format!("{}.", kind.name().to_ascii_lowercase());
    for (k, v) in p.settings.iter().filter(|(k, _)| k.starts_with(&prefix) || k.starts_with("local.")) {
        k.hash(&mut h);
        v.hash(&mut h);
    }
    admin::identity(p, kind).hash(&mut h);
    for slot in admin_access::Slot::of(kind) {
        admin_access::load(p, *slot).hash(&mut h);
    }
    h.finish()
}

pub(crate) fn connect_of(app: &FlowApp, kind: Kind) -> impl FnOnce() -> Result<Conn, String> + Send + 'static {
    admin_access::connector_in(&app.project, kind, app.path.as_deref().and_then(|p| p.parent()))
}

pub(crate) fn fetch<T, F, J>(ctx: &egui::Context, key: String, make: F) -> Option<Result<T, String>>
where
    T: Clone + Send + Sync + 'static,
    F: FnOnce() -> J,
    J: FnOnce() -> Result<T, String> + Send + 'static,
{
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

pub(crate) fn act(
    app: &FlowApp,
    ctx: &egui::Context,
    kind: Kind,
    done: String,
    work: impl FnOnce(&Conn) -> Result<(), String> + Send + 'static,
) {
    let connect = connect_of(app, kind);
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

pub(crate) fn act_msg(
    app: &FlowApp,
    ctx: &egui::Context,
    kind: Kind,
    fallback: String,
    work: impl FnOnce(&Conn) -> Result<String, String> + Send + 'static,
) {
    let connect = connect_of(app, kind);
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        match connect().and_then(|c| work(&c)) {
            Ok(msg) => {
                let shown = if msg.trim().is_empty() { fallback } else { msg };
                kit::show_toast(&ctx, &shown);
            }
            Err(e) => kit::show_toast_kind(&ctx, &e, true),
        }
        refresh();
        ctx.request_repaint();
    });
}

pub(crate) fn listed<T: Clone + Send + Sync + 'static>(
    app: &mut FlowApp,
    ui: &mut Ui,
    kind: Kind,
    key: String,
    work: impl FnOnce(Conn) -> Result<T, String> + Send + 'static,
) -> Option<T> {
    let make = || connect_of(app, kind);
    match fetch(ui.ctx(), format!("{}-{key}", kind.name()), move || {
        let connect = make();
        move || work(connect()?)
    }) {
        None => { loading(ui); None }
        Some(Err(e)) => { notice(app, ui, kind, &e); None }
        Some(Ok(t)) => Some(t),
    }
}

pub(crate) fn db_scope(p: &crate::core::model::Project, kind: Kind) -> Option<String> {
    match kind {
        Kind::Appwrite => {
            let db = crate::setting::integration::appwrite::database_id(p);
            (!db.trim().is_empty()).then_some(db)
        }
        Kind::Supabase => {
            let s = crate::core::project_setting::supabase::SCHEMA.or(p, "public");
            (!s.trim().is_empty()).then_some(s)
        }
        Kind::Firebase | Kind::Sqlite => None,
    }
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
        Section::Settings => t!("build-backend-section-settings"),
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
        Section::Settings => icon::SETTINGS,
    }
}

pub fn open(app: &mut FlowApp, ctx: &egui::Context, kind: Kind, section: Section) {
    app.left = LeftTab::Backend;
    let mut v: View = kit::get(ctx, KEY);
    let section = if kind.sections().contains(&section) { section } else { Section::Database };
    v = View { kind: Some(kind), section, ..v };
    v.table = None;
    v.edit = None;
    v.bucket = None;
    kit::set(ctx, KEY, v);
}

pub(crate) fn open_settings(app: &mut FlowApp, kind: Kind) {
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
    let x = area.left() + 20.0;
    let right = area.right() - 20.0;
    let mut tx = x;
    let drag_id = Id::new("backend-kind-drag");
    let mut dragging: Option<Kind> = ui.ctx().data(|d| d.get_temp::<String>(drag_id)).and_then(|name| Kind::of(&name));
    let mut hovered: Option<Kind> = None;
    let mut reorder: Option<(Kind, Kind)> = None;
    for k in &kinds {
        let font = kit::regular(12.5);
        let w = ui.painter().layout_no_wrap(k.name().to_string(), font.clone(), Color32::WHITE).size().x;
        let r = Rect::from_min_size(pos2(tx, area.top() + 4.0), vec2(w, 28.0));
        let hit = ui.interact(r.expand2(vec2(8.0, 0.0)), Id::new(("backend-kind", k.name())), Sense::click_and_drag());
        let on = *k == kind;
        if hit.hovered() { hovered = Some(*k); }
        kit::text(ui, r.left_center(), Align2::LEFT_CENTER, k.name(), if on { kit::semibold(12.5) } else { font }, color(ui, if on || hit.hovered() { Role::FormText } else { Role::FormTextMuted }));
        if on { ui.painter().hline(r.x_range(), area.top() + 35.0, Stroke::new(2.0, color(ui, Role::Accent))); }
        if hit.drag_started() {
            dragging = Some(*k);
            ui.ctx().data_mut(|d| d.insert_temp(drag_id, k.name().to_string()));
        }
        if dragging.is_some() && dragging != Some(*k) && hit.hovered() {
            ui.painter().vline(r.left() - 12.0, r.y_range(), Stroke::new(2.0, color(ui, Role::Accent)));
        }
        if hit.clicked() && !on { v = View { kind: Some(*k), ..View::default() }; }
        tx = r.right() + 22.0;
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
    ui.painter().hline(area.left()..=area.right(), area.top() + 36.0, Stroke::new(1.0, color(ui, Role::Line)));
    let kind = v.kind.unwrap_or(kind);
    let sections = kind.sections();
    if !sections.contains(&v.section) {
        v.section = Section::Database;
    }
    let hy = area.top() + 48.0;
    crate::setting::app_setting::backend::logo(ui, kind.name(), Rect::from_min_size(pos2(x, hy + 4.0), vec2(20.0, 20.0)));
    let name = kit::text(ui, pos2(x + 28.0, hy + 14.0), Align2::LEFT_CENTER, kind.name(), kit::semibold(15.0), color(ui, Role::FormText));
    let lx = name.right() + 20.0;
    for (i, (label, value)) in identity_lines(app, kind).into_iter().enumerate() {
        let cy = hy + 6.0 + 15.0 * i as f32;
        let l = kit::text(ui, pos2(lx, cy), Align2::LEFT_CENTER, &label, kit::regular(9.5), color(ui, Role::FormTextMuted));
        let shown = if value.is_empty() { t!("build-backend-not-set") } else { value.clone() };
        let val = kit::text(ui, pos2(l.right() + 8.0, cy), Align2::LEFT_CENTER, &shown, egui::FontId::monospace(11.5), color(ui, Role::FormText));
        if !value.is_empty() {
            let copy = kit::glyph(ui, pos2(val.right() + 10.0, cy), icon::COPY, 11.0, color(ui, Role::FormTextMuted));
            if ui.interact(copy.expand(3.0), Id::new(("backend-copy", i)), Sense::click()).clicked() {
                ui.ctx().copy_text(value);
                kit::show_toast(&ctx, &t!("build-backend-copied"));
            }
        }
    }
    let settings = Rect::from_min_size(pos2(right - 136.0, hy), vec2(136.0, 28.0));
    if kit::secondary(ui, settings, &t!("build-backend-settings"), "backend-open-settings").clicked() { open_settings(app, kind); }
    let ready = admin_access::ready(&app.project, kind);
    let status = if ready { t!("build-backend-admin-ready") } else { t!("build-backend-admin-missing") };
    let s = kit::text(ui, pos2(settings.left() - 14.0, settings.center().y), Align2::RIGHT_CENTER, &status, kit::regular(kit::NOTE), color(ui, if ready { Role::SuccessMuted } else { Role::Warning }));
    kit::glyph(ui, pos2(s.left() - 10.0, s.center().y), if ready { icon::CIRCLE_CHECK } else { icon::TRIANGLE_ALERT }, 11.5, color(ui, if ready { Role::SuccessMuted } else { Role::Warning }));
    let card = Rect::from_min_max(pos2(area.left(), hy + 38.0), area.max);
    ui.painter().rect_filled(card, egui::CornerRadius::ZERO, color(ui, Role::FormSurface));
    ui.painter().hline(card.x_range(), card.top() + 0.5, Stroke::new(1.0, color(ui, Role::Line)));
    kit::text(ui, pos2(card.left() + 18.0, card.top() + 22.0), Align2::LEFT_CENTER, &t!("build-backend-manage").to_uppercase(), kit::semibold(10.0), color(ui, Role::FormTextMuted));
    for (i, s) in sections.iter().copied().enumerate() {
        let r = Rect::from_min_size(pos2(card.left() + 8.0, card.top() + 38.0 + 30.0 * i as f32), vec2(NAV - 16.0, 28.0));
        let hit = ui.interact(r, Id::new(("backend-section", kind.name(), i)), Sense::click());
        let on = v.section == s;
        if on { ui.painter().rect_filled(r, 6, color(ui, Role::SurfaceRaised)); } else if hit.hovered() { ui.painter().rect_filled(r, 6, color(ui, Role::BuildLeftRowHovered)); }
        let ink = color(ui, if on { Role::FormText } else { Role::FormTextMuted });
        kit::glyph(ui, pos2(r.left() + 14.0, r.center().y), section_glyph(s), 13.0, ink);
        kit::text(ui, pos2(r.left() + 30.0, r.center().y), Align2::LEFT_CENTER, &section_name(kind, s), if on { kit::semibold(kit::BODY) } else { kit::regular(kit::BODY) }, ink);
        if hit.clicked() { v = View { kind: Some(kind), section: s, ..View::default() }; }
    }
    ui.painter().vline(card.left() + NAV, card.y_range(), Stroke::new(1.0, color(ui, Role::Line)));
    let content = Rect::from_min_max(pos2(card.left() + NAV + 1.0, card.top() + 1.0), card.max);
    ui.painter().hline(content.x_range(), content.top() + BAR, Stroke::new(1.0, color(ui, Role::Line)));
    let body = Rect::from_min_max(pos2(content.left() + 24.0, content.top() + BAR + 1.0), pos2(content.right() - 24.0, content.bottom()));
    bar(ui, &mut v, kind, content);

    if v.section == Section::Functions && kind == Kind::Firebase {
        let bar_rect = Rect::from_min_max(pos2(body.left(), body.top() + 8.0), pos2(body.right(), body.top() + 44.0));
        let below = Rect::from_min_max(pos2(body.left(), bar_rect.bottom() + 4.0), body.max);
        ui.scope_builder(egui::UiBuilder::new().max_rect(bar_rect), |ui| {
            backend_panels::firebase_functions_bar(app, ui, &mut v);
        });
        if v.live_functions {
            ui.scope_builder(egui::UiBuilder::new().max_rect(below), |ui| {
                egui::ScrollArea::vertical().id_salt("backend-firebase-live-fn").auto_shrink([false, false]).show(ui, |ui| {
                    ui.add_space(12.0);
                    backend_panels::functions(app, ui, &mut v, kind);
                    ui.add_space(24.0);
                });
            });
        } else {
            let saved = app.left;
            app.left = LeftTab::CloudFunctions;
            crate::editor::canvas::workspace::two_columns(
                app,
                ui,
                below.expand2(vec2(12.0, 0.0)).shrink2(vec2(0.0, 6.0)),
                300.0,
                crate::editor::data::sources::list,
                |app, ui| crate::editor::data::sources::editor(&mut app.local, &mut app.schema, &mut app.dart_preview, &mut app.editor, ui),
            );
            app.left = saved;
        }
    } else if v.section == Section::Push && kind == Kind::Firebase {
        let top_h = if v.push_open { 164.0 } else { 68.0 };
        let top_rect = Rect::from_min_max(pos2(body.left(), body.top() + 8.0), pos2(body.right(), (body.top() + 8.0 + top_h).min(body.bottom())));
        ui.scope_builder(egui::UiBuilder::new().max_rect(top_rect), |ui| {
            backend_panels::send_push_bar(app, ui, &mut v, kind);
        });
        let bottom = Rect::from_min_max(pos2(body.left() - 24.0, top_rect.bottom() + 4.0), pos2(body.right() + 24.0, body.bottom()));
        ui.scope_builder(egui::UiBuilder::new().max_rect(bottom), |ui| crate::setting::app_setting::push::page(app, ui));
    } else if v.section == Section::Settings {
        let settings_rect = Rect::from_min_max(pos2(content.left(), content.top() + BAR + 1.0), content.max);
        ui.scope_builder(egui::UiBuilder::new().max_rect(settings_rect), |ui| {
            egui::ScrollArea::vertical().id_salt(("backend-settings", kind.name())).auto_shrink([false, false]).show(ui, |ui| {
                ui.add_space(20.0);
                backend_panels::settings(app, ui, content, kind);
                ui.add_space(24.0);
            });
        });
    } else {
        ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| {
            egui::ScrollArea::vertical().id_salt(("backend-body", kind.name(), v.section as u8)).auto_shrink([false, false]).show(ui, |ui| {
                ui.add_space(20.0);
                match v.section {
                    Section::Database => backend_panels::database(app, ui, &mut v, kind),
                    Section::Storage => backend_panels::storage(app, ui, &mut v, kind),
                    Section::Users => backend_panels::users(app, ui, &mut v, kind),
                    Section::Secrets => backend_panels::secrets(app, ui, &mut v, kind),
                    Section::Push => backend_panels::push(app, ui, &mut v, kind),
                    Section::Functions if kind == Kind::Sqlite => {
                        crate::setting::integration::sqlite::queries_view(app, ui, body.left());
                    }
                    Section::Functions => backend_panels::functions(app, ui, &mut v, kind),
                    Section::Settings => {}
                }
                ui.add_space(24.0);
            });
        });
    }

    confirm(app, &ctx, &mut v, kind);
    if kind == Kind::Firebase {
        crate::editor::data::sources::create_collection_dialog(&mut app.schema, &mut app.editor, &ctx);
    }
    crate::setting::project_setup::firebase::page::overlays(app, &ctx);
    crate::setting::integration::supabase::page::overlays(app, &ctx);
    crate::setting::integration::sqlite::overlays(app, &ctx);
    kit::set(&ctx, KEY, v);
}

fn identity_lines(app: &FlowApp, kind: Kind) -> Vec<(String, String)> {
    use crate::core::project_setting::{appwrite, firebase, sqlite as sqlite_setting};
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
        Kind::Sqlite => {
            let db = crate::setting::integration::sqlite::database_name(p);
            let file = sqlite_setting::DATABASE.or(p, "Auto");
            vec![("DATABASE".into(), db), ("FILE".into(), if file.trim().is_empty() { "Auto".into() } else { file })]
        }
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
    let count = Kind::ALL.len() as f32;
    let start = c.x - (count - 1.0) * 26.0;
    for (i, k) in Kind::ALL.into_iter().enumerate() {
        crate::setting::app_setting::backend::logo(ui, k.name(), Rect::from_center_size(pos2(start + 52.0 * i as f32, c.y - 78.0), vec2(28.0, 28.0)));
    }
    kit::text(ui, pos2(c.x, c.y - 32.0), Align2::CENTER_CENTER, &t!("build-backend-empty-title"), kit::semibold(15.0), color(ui, Role::FormText));
    kit::text(ui, pos2(c.x, c.y - 10.0), Align2::CENTER_CENTER, &t!("build-backend-empty-text"), kit::regular(kit::BODY), color(ui, Role::FormTextMuted));
    let b = Rect::from_center_size(pos2(c.x, c.y + 28.0), vec2(190.0, 32.0));
    if kit::accent_button(ui, b, icon::SETTINGS, &t!("build-backend-open-settings"), Id::new("backend-empty-settings"), true, kit::regular(kit::BODY)).clicked() {
        app.left = LeftTab::Settings;
        crate::setting::go_to(&mut app.schema, "Backend");
    }
}

pub(crate) fn title(ui: &mut Ui, title: &str, subtitle: &str) -> Rect {
    let r = kit::row(ui, 38.0);
    kit::text(ui, pos2(r.left(), r.top() + 9.0), Align2::LEFT_CENTER, title, kit::semibold(15.0), color(ui, Role::FormText));
    kit::text(ui, pos2(r.left(), r.top() + 30.0), Align2::LEFT_CENTER, subtitle, kit::regular(kit::BODY), color(ui, Role::FormTextMuted));
    kit::space(ui, 12.0);
    r
}

pub(crate) fn tool_width(ui: &Ui, label: &str) -> f32 {
    ui.painter().layout_no_wrap(label.to_string(), kit::regular(kit::BODY), Color32::WHITE).size().x + 44.0
}

pub(crate) fn tool_btn(ui: &mut Ui, right_x: &mut f32, top: f32, g: char, label: &str, id: &str, active: bool) -> bool {
    let w = tool_width(ui, label);
    let b = Rect::from_min_size(pos2(*right_x - w, top), vec2(w, 32.0));
    *right_x = b.left() - 8.0;
    let hit = ui.interact(b, Id::new(("backend-button", id)), Sense::click());
    if active {
        ui.painter().rect(b, 6, color(ui, Role::Accent), Stroke::new(1.0, color(ui, Role::Accent)), StrokeKind::Inside);
        let ink = color(ui, Role::AccentText);
        kit::glyph(ui, pos2(b.left() + 17.0, b.center().y), g, 13.0, ink);
        kit::text(ui, pos2(b.left() + 31.0, b.center().y), Align2::LEFT_CENTER, label, kit::regular(kit::BODY), ink);
    } else {
        kit::outlined(ui, b, hit.hovered(), color(ui, Role::FormFieldEdge));
        kit::glyph(ui, pos2(b.left() + 17.0, b.center().y), g, 13.0, color(ui, Role::FormText));
        kit::text(ui, pos2(b.left() + 31.0, b.center().y), Align2::LEFT_CENTER, label, kit::regular(kit::BODY), color(ui, Role::FormText));
    }
    hit.clicked()
}

pub(crate) fn danger_tool_btn(ui: &mut Ui, right_x: &mut f32, top: f32, g: char, label: &str, id: &str) -> bool {
    let w = tool_width(ui, label);
    let b = Rect::from_min_size(pos2(*right_x - w, top), vec2(w, 32.0));
    *right_x = b.left() - 8.0;
    let hit = ui.interact(b, Id::new(("backend-danger-btn", id)), Sense::click());
    ui.painter().rect(
        b,
        6,
        if hit.hovered() { color(ui, Role::DangerSurface) } else { Color32::TRANSPARENT },
        Stroke::new(1.0, color(ui, Role::DangerEdge)),
        StrokeKind::Inside,
    );
    let ink = color(ui, Role::ErrorText);
    kit::glyph(ui, pos2(b.left() + 17.0, b.center().y), g, 13.0, ink);
    kit::text(ui, pos2(b.left() + 31.0, b.center().y), Align2::LEFT_CENTER, label, kit::regular(kit::BODY), ink);
    hit.clicked()
}

pub(crate) fn notice(app: &mut FlowApp, ui: &mut Ui, kind: Kind, message: &str) {
    let width = ui.available_width();
    let h = kit::paragraph_height(ui, message, kit::regular(kit::BODY), (width - 200.0).max(160.0), 19.0) + 20.0;
    let r = kit::row(ui, h.max(44.0));
    ui.painter().rect(r, 6, color(ui, Role::WarningFill), Stroke::new(1.0, color(ui, Role::WarningEdge)), StrokeKind::Inside);
    kit::glyph(ui, pos2(r.left() + 18.0, r.top() + 21.0), icon::TRIANGLE_ALERT, 13.0, color(ui, Role::Warning));
    kit::paragraph(ui, pos2(r.left() + 36.0, r.top() + 12.0), message, kit::regular(kit::BODY), color(ui, Role::FormText), (width - 200.0).max(160.0), 19.0);
    if message == admin::NO_ADMIN || message.contains("Project Settings") {
        let b = Rect::from_min_size(pos2(r.right() - 150.0, r.top() + 6.0), vec2(140.0, 32.0));
        if kit::secondary(ui, b, &t!("build-backend-settings"), ("backend-notice-settings", kind.name())).clicked() { open_settings(app, kind); }
    }
    kit::space(ui, 16.0);
}

pub(crate) fn error_box(ui: &mut Ui, message: &str) {
    let width = ui.available_width();
    let wrap = (width - 48.0).max(160.0);
    let h = kit::paragraph_height(ui, message, kit::regular(kit::BODY), wrap, 19.0) + 20.0;
    let r = kit::row(ui, h.max(40.0));
    ui.painter().rect(r, 6, color(ui, Role::DangerSurface), Stroke::new(1.0, color(ui, Role::DangerEdge)), StrokeKind::Inside);
    kit::glyph(ui, pos2(r.left() + 18.0, r.top() + 20.0), icon::TRIANGLE_ALERT, 13.0, color(ui, Role::ErrorText));
    kit::paragraph(ui, pos2(r.left() + 36.0, r.top() + 11.0), message, kit::regular(kit::BODY), color(ui, Role::ErrorText), wrap, 19.0);
    kit::space(ui, 12.0);
}

pub(crate) fn loading(ui: &mut Ui) {
    let r = kit::row(ui, 30.0);
    kit::text(ui, pos2(r.left(), r.center().y), Align2::LEFT_CENTER, &t!("build-backend-loading"), kit::regular(kit::BODY), color(ui, Role::FormTextMuted));
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(150));
}

pub(crate) fn empty_line(ui: &mut Ui, s: &str) {
    let r = kit::row(ui, 36.0);
    kit::text(ui, pos2(r.left(), r.center().y), Align2::LEFT_CENTER, s, kit::regular(kit::BODY), color(ui, Role::FormTextMuted));
}

pub(crate) fn list(ui: &mut Ui, items: &[Item], id: &str, delete: bool) -> (Option<usize>, Option<usize>) {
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

pub(crate) fn pair_form(ui: &mut Ui, v: &mut (String, String), labels: (&str, &str), password: bool, id: &str) -> Option<bool> {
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

pub(crate) fn code_box(ui: &mut Ui, id: Id, text: &mut String, hint: &str, height: f32) {
    let width = ui.available_width();
    let rect = kit::row(ui, height);
    let focused = ui.memory(|m| m.has_focus(id));
    kit::field_frame(ui, rect, focused, kit::Border::Normal);
    let inner = rect.shrink2(vec2(8.0, 6.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
        egui::ScrollArea::vertical().id_salt(id.with("scroll")).max_height(inner.height()).auto_shrink([false, false]).show(ui, |ui| {
            ui.add_sized(
                vec2((width - 20.0).max(120.0), inner.height()),
                egui::TextEdit::multiline(text)
                    .id(id)
                    .frame(false)
                    .code_editor()
                    .font(egui::FontId::monospace(12.5))
                    .text_color(color(ui, Role::FormText))
                    .hint_text(egui::RichText::new(hint).color(color(ui, Role::FormTextMuted)).font(egui::FontId::monospace(12.5))),
            );
        });
    });
}

pub(crate) fn json_output_box(ui: &mut Ui, id: Id, text: &str, height: f32) {
    let width = ui.available_width();
    let rect = kit::row(ui, height);
    ui.painter().rect(rect, 6, color(ui, Role::FormCard), Stroke::new(1.0, color(ui, Role::FormFieldEdge)), StrokeKind::Inside);
    let inner = rect.shrink2(vec2(10.0, 8.0));
    let mut copy_text = text.to_string();
    ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
        egui::ScrollArea::both().id_salt(id.with("out-scroll")).max_height(inner.height()).auto_shrink([false, false]).show(ui, |ui| {
            ui.add_sized(
                vec2((width - 24.0).max(120.0), inner.height()),
                egui::TextEdit::multiline(&mut copy_text)
                    .id(id.with("out"))
                    .frame(false)
                    .interactive(true)
                    .code_editor()
                    .font(egui::FontId::monospace(12.0))
                    .text_color(color(ui, Role::FormText)),
            );
        });
    });
}

pub(crate) fn column_to_var(col: &admin::Column) -> crate::core::model::Variable {
    use crate::core::model::{VarType, Variable};
    let ty = match col.ty.to_ascii_lowercase().as_str() {
        "integer" | "int" | "bigint" => VarType::Integer,
        "double" | "float" | "real" | "numeric" | "number" => VarType::Double,
        "boolean" | "bool" => VarType::Boolean,
        "datetime" | "timestamp" | "timestamptz" | "date" => VarType::DateTime,
        "json" | "jsonb" => VarType::Json,
        _ => VarType::String,
    };
    let mut v = Variable::new(&col.name, ty, col.default.as_deref().unwrap_or(""));
    v.required = col.required;
    v.is_list = col.is_list;
    v
}

pub(crate) fn infer_mime(path: &std::path::Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase().as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "ico" => "image/x-icon",
        "pdf" => "application/pdf",
        "json" => "application/json",
        "txt" | "log" | "md" => "text/plain",
        "csv" => "text/csv",
        "html" | "htm" => "text/html",
        "css" => "text/css",
        "js" | "mjs" => "application/javascript",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "zip" => "application/zip",
        "wasm" => "application/wasm",
        "db" | "sqlite" | "sqlite3" => "application/x-sqlite3",
        _ => "application/octet-stream",
    }
}

pub(crate) fn known_tables(app: &FlowApp, kind: Kind) -> Vec<String> {
    match kind {
        Kind::Firebase => app.project.collections.iter().map(|c| c.name.clone()).collect(),
        Kind::Supabase => {
            let mut out: Vec<String> = crate::core::project_setting::supabase::SCHEMA_JSON.parse::<Value>(&app.project)
                .map(|s| crate::setting::integration::supabase::backend::schema_tables(&s).into_iter().map(|t| t.name).collect())
                .unwrap_or_default();
            for dt in app.project.data_types.iter().filter(|d| d.folder == "Supabase") {
                if !out.contains(&dt.name) { out.push(dt.name.clone()); }
            }
            out
        }
        Kind::Appwrite => {
            let db = crate::setting::integration::appwrite::database_id(&app.project);
            crate::setting::integration::appwrite::collections(&app.project)
                .map(|t| if db.is_empty() { t.name.clone() } else { format!("{db}/{}", t.name) })
                .collect()
        }
        Kind::Sqlite => vec![],
    }
}

fn confirm(app: &mut FlowApp, ctx: &egui::Context, v: &mut View, kind: Kind) {
    let Some(target) = v.confirm.clone() else { return };
    kit::dim_alpha(ctx, "backend-confirm-dim", 115);
    let rect = Rect::from_center_size(ctx.content_rect().center(), vec2(400.0, 130.0));
    let mut close = false;
    egui::Area::new(Id::new("backend-confirm")).order(egui::Order::Foreground).fixed_pos(rect.min).show(ctx, |ui| {
        ui.allocate_rect(rect, Sense::click());
        ui.painter().rect(rect, 12, color(ui, Role::FormSurface), Stroke::new(1.0, color(ui, Role::FormChipEdge)), StrokeKind::Inside);
        let shown = target.label();
        kit::paragraph(ui, pos2(rect.left() + 24.0, rect.top() + 22.0), &t!("build-backend-delete-question", name = shown), kit::semibold(14.0), color(ui, Role::BuildSettingBright), 352.0, 21.0);
        let delete = Rect::from_min_size(pos2(rect.right() - 96.0, rect.bottom() - 46.0), vec2(72.0, 32.0));
        let cancel = Rect::from_min_size(pos2(delete.left() - 84.0, delete.top()), vec2(76.0, 32.0));
        if kit::secondary(ui, cancel, &t!("cancel"), "backend-confirm-cancel").clicked() { close = true; }
        let hit = ui.interact(delete, Id::new("backend-confirm-delete"), Sense::click());
        ui.painter().rect_filled(delete, 6, color(ui, if hit.hovered() { Role::BuildSettingFirebaseDeleteHover } else { Role::BuildSettingFirebaseDelete }));
        ui.painter().text(delete.center(), Align2::CENTER_CENTER, t!("delete"), kit::regular(kit::BODY), color(ui, Role::AccentText));
        if hit.clicked() {
            close = true;
            let done = t!("build-backend-deleted");
            match target.clone() {
                ConfirmTarget::Row { table, id } => {
                    v.edit = None;
                    act(app, ctx, kind, done, move |c| c.delete_row(&table, &id).map(|_| ()));
                }
                ConfirmTarget::Table { id, name } => {
                    match kind {
                        Kind::Firebase => app.project.setup().collections.retain(|c| c.name != name && c.name != id),
                        Kind::Supabase => app.project.setup().data_types.retain(|d| !(d.folder == "Supabase" && (d.name == name || d.name == id))),
                        Kind::Appwrite => {
                            let short = name.rsplit('/').next().unwrap_or(&name);
                            app.project.setup().data_types.retain(|d| !(d.folder == "Appwrite" && (d.name == name || d.name == short)));
                        }
                        Kind::Sqlite => {}
                    }
                    v.table = None;
                    v.edit = None;
                    v.schema = false;
                    act(app, ctx, kind, done, move |c| c.delete_table(&id).map(|_| ()));
                }
                ConfirmTarget::Bucket { id, .. } => {
                    if v.bucket.as_deref() == Some(id.as_str()) { v.bucket = None; }
                    act(app, ctx, kind, done, move |c| c.delete_bucket(&id).map(|_| ()));
                }
                ConfirmTarget::File { bucket, id, .. } => {
                    act(app, ctx, kind, done, move |c| c.delete_file(&bucket, &id).map(|_| ()));
                }
                ConfirmTarget::User { id, .. } => {
                    act(app, ctx, kind, done, move |c| c.delete_user(&id).map(|_| ()));
                }
                ConfirmTarget::Secret { id, .. } => {
                    act(app, ctx, kind, done, move |c| c.delete_secret(&id).map(|_| ()));
                }
                ConfirmTarget::Function { id, .. } => {
                    if v.func_invoke.as_ref().is_some_and(|f| f.id == id) { v.func_invoke = None; }
                    act(app, ctx, kind, done, move |c| c.delete_function(&id).map(|_| ()));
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
        for flag in [
            crate::core::project_setting::firebase::ENABLED,
            crate::core::project_setting::supabase::ENABLED,
            crate::core::project_setting::appwrite::ENABLED,
            crate::core::project_setting::sqlite::ENABLED,
        ] { flag.set(p, false); }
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
        for s in ["Firebase", "Supabase", "Appwrite", "Database", "Storage", "Users", "Secrets", "Push Notifications", "Cloud Functions", "Settings"] {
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
    fn sqlite_tab_appears_when_enabled_with_its_sections() {
        let ctx = egui::Context::default();
        let mut app = backend_tab(&ctx);
        crate::core::project_setting::sqlite::ENABLED.set(app.project.scope(), true);
        assert_eq!(enabled(&app), [Kind::Sqlite]);
        let shown = texts(&ctx, &mut app);
        assert!(shown.iter().any(|t| t == "SQLite"), "{shown:?}");
        assert!(shown.iter().any(|t| t == &t!("build-backend-database")), "{shown:?}");
        assert!(shown.iter().any(|t| t == Kind::Sqlite.functions()), "{shown:?}");
        assert!(shown.iter().any(|t| t == &t!("build-backend-section-settings")), "{shown:?}");
        assert!(!shown.iter().any(|t| t == &t!("build-backend-storage")), "{shown:?}");
    }

    #[test]
    fn all_four_backends_include_settings_section() {
        for kind in Kind::ALL {
            assert!(kind.sections().contains(&Section::Database), "{kind:?} missing Database");
            assert!(kind.sections().contains(&Section::Settings), "{kind:?} missing Settings");
            assert_eq!(section_name(kind, Section::Settings), t!("build-backend-section-settings"));
        }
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
