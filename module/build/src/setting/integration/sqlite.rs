//! INTEGRATIONS › SQLite as FlutterFlow Studio 7.2.44 draws it, measured on its captures
//! (evidence/settings-parite-20261121/flutterflow/06-integrations/02-sqlite, 1600×1000): « Enable SQLite », the three
//! tabs (Configuration, Read Queries, Update Queries), the folding « Database » card (Database Name, filtered as it is
//! typed; Database File (.db), an asset of the project, and Upload asset), the query lists and the « New SQLite
//! query » dialog (Query name, the SQL editor with its line numbers and keywords, Variables and Output columns: name,
//! one of the nine types, List, Nullable — List hides Nullable — the filter, the row that folds) and « Discard new
//! query? » when there is something to lose.
//!
//! The settings are the project's: `sqlite.enabled`, `sqlite.name`, `sqlite.database` (the asset's source),
//! `sqlite.read_queries` and `sqlite.update_queries` (JSON, `SqlQuery`). Turning SQLite off keeps them, as the
//! original. The exported app opens the database from its asset under the name given, and has a function per query
//! (`export_files`: lib/backend/sqlite/, sqflite and path in pubspec.yaml, SQLiteManager.initialize() in main.dart).
use crate::studio::FlowApp;
use crate::core::model::Project;
use crate::core::project_setting as setting;
use fullapp_ui::control::{self as kit, regular, icon, lucide, semibold, space, text, Border, FieldOptions, BODY, ERROR_TEXT, MENU_HIGHLIGHT, MUTED, NOTE, PANEL, RULE,
    TEXT, TIP_BORDER};
use egui::{pos2, vec2, Align2, Color32, Id, Key, Rect, Sense, Stroke, StrokeKind, Ui};

pub const DOCS: &str = "https://docs.flutterflow.io/integrations/database/sqlite/";
pub const SUBTITLE: &str = "Store data on the device so your app works offline.";
pub const TIP_NAME: &str = "Renaming re-initializes the database on the user's device.";
pub const TIP_FILE: &str = "A pre-populated database to start from.";
pub const TIP_VARIABLES: &str = "Values you pass in, used in the query as ${variableName}.";
pub const TIP_COLUMNS: &str = "Names must match the columns your query returns. Order does not matter.";
pub const TABS: [&str; 3] = ["Configuration", "Read Queries", "Update Queries"];

/// The nine types a variable or a column may have (the original's _kAllowedSQLiteParameterTypes, in its order),
/// with their glyph.
pub const TYPES: [(&str, char); 9] = [
    ("Integer", '\u{e0ef}'), ("Double", '\u{e132}'), ("String", '\u{e198}'), ("ImagePath", '\u{e0f6}'),
    ("VideoPath", '\u{e1a5}'), ("AudioPath", '\u{e122}'), ("Boolean", '\u{e18b}'), ("DateTime", '\u{e087}'), ("JSON", '\u{e36a}'),
];

// ------------------------------------------------------------------------------------------------ the rules

/// Database Name and a query's name keep letters, digits and spaces (the original drops the rest as it is typed).
pub fn name_char(c: char) -> bool { c.is_ascii_alphanumeric() || c == ' ' }
/// A variable's or a column's name: letters, digits and « _ » (it is a Dart and SQL identifier).
pub fn ident_char(c: char) -> bool { c.is_ascii_alphanumeric() || c == '_' }

/// The Issues panel's « SQLite Configuration » errors.
pub fn issues(p: &Project) -> Vec<(u8, String)> {
    let mut v = vec![];
    if !setting::sqlite::ENABLED.on(p) { return v; }
    let name = setting::sqlite::NAME.str(p).trim();
    if name.is_empty() { v.push((2, "SQLite Configuration: SQLite database name is empty.".to_string())); }
    if name.chars().count() < 4 { v.push((2, "SQLite Configuration: SQLite database name must have 4 or more characters.".to_string())); }
    if setting::sqlite::DATABASE.is_blank(p) {
        v.push((2, "SQLite Configuration: SQLite initialization database file or SQL script must be provided.".to_string()));
    }
    v
}

/// The variables a query's SQL names: `${name}` (the original's) and FullApp's older `[name]`.
pub fn sql_variables(sql: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let mut rest = sql;
    while let Some(i) = rest.find("${") {
        let after = &rest[i + 2..];
        let Some(end) = after.find('}') else { break };
        let name = after[..end].trim().to_string();
        if !name.is_empty() && !out.contains(&name) { out.push(name); }
        rest = &after[end + 1..];
    }
    out
}

const STATEMENTS: [&str; 14] = ["SELECT", "WITH", "INSERT", "UPDATE", "DELETE", "REPLACE", "CREATE", "DROP", "ALTER", "PRAGMA", "VALUES", "EXPLAIN", "BEGIN", "UPSERT"];

/// Why a query can't be added (the original's toast), or None: its name, its SQL, its variables and columns.
pub fn query_error(q: &SqlQuery, read: bool, others: &[SqlQuery]) -> Option<String> {
    if q.name.trim().is_empty() { return Some("SQLite query has no name.".into()); }
    let first = q.sql.trim_start().split(|c: char| !c.is_ascii_alphabetic()).next().unwrap_or("").to_ascii_uppercase();
    if q.sql.trim().is_empty() { return Some("SQLite query is invalid.".into()); }
    if q.variables.iter().any(|v| v.first().is_none_or(|n| n.trim().is_empty())) { return Some("One of the query variables has no name.".into()); }
    for name in sql_variables(&q.sql) {
        if !q.variables.iter().any(|v| v.first().is_some_and(|n| *n == name)) {
            return Some(format!("Variable \"{name}\" present in the query is not defined as a variable."));
        }
    }
    if read && q.columns.iter().any(|v| v.first().is_none_or(|n| n.trim().is_empty())) { return Some("One of the output columns has no name.".into()); }
    // A statement SQLite can't start with, or quotes and brackets left open (the original lets them through to the
    // app, where the query fails).
    if !STATEMENTS.contains(&first.as_str()) || !balanced(&q.sql) { return Some("SQLite query is invalid.".into()); }
    if others.iter().any(|o| o.name.trim() == q.name.trim()) { return Some(format!("A query named \"{}\" already exists.", q.name.trim())); }
    None
}

/// Quotes and brackets that close.
fn balanced(sql: &str) -> bool {
    let (mut depth, mut quote) = (0i32, None::<char>);
    for c in sql.chars() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '\'' | '"' | '`') => quote = Some(c),
            (None, '(') => depth += 1,
            (None, ')') => { depth -= 1; if depth < 0 { return false; } }
            _ => {}
        }
    }
    depth == 0 && quote.is_none()
}

/// A field (variable or column): [name, type, list, nullable]; older rows have only the first two.
fn row_of(r: &[String]) -> (String, String, bool, bool) {
    let get = |i: usize| r.get(i).cloned().unwrap_or_default();
    let ty = if get(1).is_empty() { "String".to_string() } else { get(1) };
    (get(0), ty, get(2) == "true", get(3) != "false")
}

fn queries_key(read: bool) -> setting::Json { if read { setting::sqlite::READ_QUERIES } else { setting::sqlite::UPDATE_QUERIES } }

// ------------------------------------------------------------------------------------------------ the state

#[derive(Clone, Default)]
struct View {
    tab: usize,
    asset_list: bool,
    dialog: Option<Dialog>,
}

#[derive(Clone, Default)]
struct Dialog {
    read: bool,
    /// The query edited (its index), or a new one.
    index: Option<usize>,
    query: SqlQuery,
    /// What it was when the dialog opened (nothing lost: no confirmation).
    before: SqlQuery,
    /// 0: Variables, 1: Output columns.
    side: usize,
    open_row: Option<usize>,
    filter: String,
    type_list: Option<usize>,
    confirm: bool,
    /// The row just added: its name field takes the focus.
    focus_new: bool,
}

const VIEW: &str = "sqlite-view";

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let mut v: View = fullapp_ui::control::get(&ctx, VIEW);
    kit::page(ui, "sqlite-scroll", |ui, card, x| content(app, ui, &mut v, card, x));
    if v.dialog.is_some() { dialog(app.project.scope(), &ctx, &mut v); }
    fullapp_ui::control::toasts(&ctx);
    fullapp_ui::control::set(&ctx, VIEW, v);
}

/// The SQLite logo before the title: a page of blue with its dark fold.
fn logo(ui: &Ui, at: egui::Pos2) {
    let r = Rect::from_min_size(at, vec2(10.0, 17.0));
    let mut mesh = egui::Mesh::default();
    let (top, bottom) = (Color32::from_rgb(0x8D, 0xC7, 0xED), Color32::from_rgb(0x2F, 0x72, 0xC1));
    mesh.colored_vertex(r.left_top(), top);
    mesh.colored_vertex(r.right_top(), top);
    mesh.colored_vertex(r.right_bottom(), bottom);
    mesh.colored_vertex(r.left_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(egui::Shape::mesh(mesh));
    ui.painter().add(egui::Shape::convex_polygon(vec![pos2(r.right() - 0.5, r.top()), pos2(r.right() + 7.5, r.top()), pos2(r.right() + 1.0, r.top() + 10.0), pos2(r.right() - 0.5, r.bottom())], Color32::from_rgb(0x13, 0x30, 0x48), Stroke::NONE));
}

fn content(app: &mut FlowApp, ui: &mut Ui, v: &mut View, _card: Rect, x: f32) {
    let origin = ui.cursor().top();
    let top = ui.cursor().top();
    kit::header_chips(ui, x + 28.0, "SQLite", &[(icon::BOOK_OPEN, "Docs", DOCS)], &[]);
    logo(ui, pos2(x + 1.0, top + 30.5));
    // The subtitle under the logo, at the page's edge.
    text(ui, pos2(x, top + 66.0), Align2::LEFT_CENTER, SUBTITLE, regular(fullapp_ui::control::SUBTITLE), MUTED);
    let p = app.project.scope();
    let on = setting::sqlite::ENABLED.on(p);
    if let (_, Some(nv)) = kit::switch_label(ui, x, origin + 101.5, Id::new("sqlite-enable"), "Enable SQLite", on, 42.0) {
        setting::sqlite::ENABLED.set(p, nv);
    }
    if !on { kit::goto(ui, origin + 130.0); return; }
    if let Some(t) = kit::tabs(ui, origin + 158.0, Id::new("sqlite-tabs"), &[(x + 11.0, TABS[0]), (x + 119.5, TABS[1]), (x + 226.5, TABS[2])], v.tab) {
        v.tab = t;
        v.asset_list = false;
    }
    let right = x + fullapp_ui::control::WIDE;
    match v.tab {
        0 => {
            kit::goto(ui, origin + 207.0);
            kit::fold_card(ui, Id::new("sqlite-database"), x, right, "Database", Some("Name your local database and seed it from a file."), |ui, top| {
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
    let l = text(ui, pos2(x, top + 87.0), Align2::LEFT_CENTER, "Database Name", regular(BODY), MUTED);
    fullapp_ui::control::tip(ui, Id::new("sqlite-name-tip"), l, TIP_NAME);
    let f = Rect::from_min_size(pos2(x, top + 102.0), vec2(half, 31.0));
    crate::setting::control::setting_field(p, ui, f, &setting::sqlite::NAME, "", name_char, FieldOptions::default());
    let fx = x + half + 16.0;
    let l = text(ui, pos2(fx, top + 87.0), Align2::LEFT_CENTER, "Database File (.db)", regular(BODY), MUTED);
    fullapp_ui::control::tip(ui, Id::new("sqlite-file-tip"), l, TIP_FILE);
    let select = Rect::from_min_max(pos2(fx, top + 102.0), pos2(right - 37.0, top + 133.0));
    let source = setting::sqlite::DATABASE.get(p);
    let resp = ui.interact(select, Id::new("sqlite-select-asset"), Sense::click());
    kit::field_frame(ui, select, false, Border::Normal);
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    text(ui, pos2(select.left() + 17.0, select.center().y), Align2::CENTER_CENTER, &icon::DATABASE.to_string(), lucide(12.5), TEXT);
    let shown = if source.is_empty() { "Select asset".to_string() } else { crate::render::media::name(&source) };
    ui.painter().with_clip_rect(select.shrink(1.0)).text(pos2(select.left() + 30.0, select.center().y), Align2::LEFT_CENTER, &shown, regular(BODY), TEXT);
    text(ui, pos2(select.right() - 16.5, select.center().y + 0.5), Align2::CENTER_CENTER, &icon::CHEVRON_DOWN.to_string(), lucide(13.0), MUTED);
    if resp.clicked() { v.asset_list = !v.asset_list; }
    // Upload asset: a .db file of the computer becomes an asset of the project, and the database.
    let up = pos2(right - 17.0, select.center().y);
    let ur = Rect::from_center_size(up, vec2(26.0, 26.0));
    let uresp = ui.interact(ur, Id::new("sqlite-upload"), Sense::click());
    if uresp.hovered() { ui.painter().rect_filled(ur, 6, MENU_HIGHLIGHT); ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    text(ui, up, Align2::CENTER_CENTER, &icon::UPLOAD.to_string(), lucide(13.0), TEXT);
    kit::tip_below(ui, Id::new("sqlite-upload-tip"), ur, "Upload asset");
    if uresp.clicked() { upload(app); }
    if v.asset_list { asset_list(app, ui.ctx(), v, select); }
    kit::goto(ui, top + 157.0);
}

/// The database files of the project (.db, .sqlite, .sqlite3).
fn db_assets(p: &Project) -> Vec<String> {
    p.assets.iter().filter(|a| { let l = a.to_ascii_lowercase(); l.ends_with(".db") || l.ends_with(".sqlite") || l.ends_with(".sqlite3") }).cloned().collect()
}

fn upload(app: &mut FlowApp) {
    let Some(file) = crate::studio::file_dialog::FileDialog::new().add_filter("SQLite database", &["db", "sqlite", "sqlite3"]).pick_file() else { return };
    match crate::render::media::import_file(&file, &crate::render::media::storage_dir(app.path.as_deref())) {
        Ok(source) => {
            if !app.project.assets.contains(&source) { app.project.scope().assets.push(source.clone()); }
            setting::sqlite::DATABASE.set(app.project.scope(), source);
        }
        Err(e) => app.toast(e),
    }
}

/// The list under Select asset: the project's database files, or « No assets yet » and its Upload asset.
fn asset_list(app: &mut FlowApp, ctx: &egui::Context, v: &mut View, anchor: Rect) {
    let files = db_assets(&app.project);
    let h = if files.is_empty() { 166.0 } else { files.len().min(8) as f32 * 32.0 + 10.0 };
    let rect = Rect::from_min_size(pos2(anchor.left(), anchor.bottom() + 4.5), vec2(anchor.width(), h));
    let current = setting::sqlite::DATABASE.get(&app.project);
    let mut pick = None;
    let mut up = false;
    egui::Area::new(Id::new("sqlite-asset-list")).order(egui::Order::Foreground).fixed_pos(rect.min).show(ctx, |ui| {
        ui.allocate_rect(rect, Sense::click());
        ui.painter().rect(rect, 8, PANEL, Stroke::new(1.0, TIP_BORDER), StrokeKind::Inside);
        if files.is_empty() {
            let cx = rect.center().x;
            text(ui, pos2(cx, rect.top() + 43.5), Align2::CENTER_CENTER, &icon::DATABASE.to_string(), lucide(14.0), MUTED);
            text(ui, pos2(cx, rect.top() + 65.5), Align2::CENTER_CENTER, "No assets yet", semibold(BODY), TEXT);
            text(ui, pos2(cx, rect.top() + 88.0), Align2::CENTER_CENTER, "Upload a file to use it here.", regular(NOTE), MUTED);
            let b = Rect::from_center_size(pos2(cx, rect.top() + 121.5), vec2(118.0, 26.0));
            if kit::button(ui, b, icon::UPLOAD, "Upload asset", Id::new("sqlite-list-upload")) { up = true; }
        } else {
            for (i, f) in files.iter().enumerate() {
                let r = Rect::from_min_size(pos2(rect.left() + 5.0, rect.top() + 5.0 + i as f32 * 32.0), vec2(rect.width() - 10.0, 32.0));
                let resp = ui.interact(r, Id::new(("sqlite-asset", i)), Sense::click());
                if resp.hovered() || *f == current { ui.painter().rect_filled(r.shrink2(vec2(0.0, 1.0)), 4, MENU_HIGHLIGHT); }
                text(ui, pos2(r.left() + 12.0, r.center().y), Align2::CENTER_CENTER, &icon::DATABASE.to_string(), lucide(12.5), MUTED);
                text(ui, pos2(r.left() + 26.0, r.center().y), Align2::LEFT_CENTER, &crate::render::media::name(f), regular(BODY), TEXT);
                if *f == current { text(ui, pos2(r.right() - 14.5, r.center().y), Align2::CENTER_CENTER, &icon::CHECK.to_string(), lucide(13.0), TEXT); }
                if resp.clicked() { pick = Some(f.clone()); }
            }
        }
    });
    if let Some(f) = pick { setting::sqlite::DATABASE.set(app.project.scope(), f); v.asset_list = false; }
    if up { v.asset_list = false; upload(app); return; }
    let outside = ctx.input(|i| i.pointer.any_pressed()) && !ctx.input(|i| i.pointer.interact_pos()).is_some_and(|p| rect.contains(p) || anchor.contains(p));
    if outside || ctx.input(|i| i.key_pressed(Key::Escape)) { v.asset_list = false; }
}

/// Read Queries / Update Queries: the line that says what they are, Add Query, and the list (or its empty card).
fn queries_tab(p: &mut Project, ui: &mut Ui, v: &mut View, x: f32, right: f32, origin: f32, read: bool) {
    let key = queries_key(read);
    let line = if read { "Queries that read rows from your database." } else { "Queries that insert, update or delete rows." };
    text(ui, pos2(x, origin + 223.0), Align2::LEFT_CENTER, line, regular(BODY), MUTED);
    let add = Rect::from_min_max(pos2(right - 113.0, origin + 211.5), pos2(right, origin + 238.5));
    if kit::button(ui, add, icon::PLUS, "Add Query", Id::new(("sqlite-add-query", read))) {
        v.dialog = Some(Dialog { read, side: if read { 0 } else { 0 }, ..Default::default() });
    }
    kit::goto(ui, origin + 251.0);
    let list: Vec<SqlQuery> = key.load(p);
    if list.is_empty() {
        let r = kit::row(ui, 84.0);
        let rect = Rect::from_min_max(pos2(x, r.top()), pos2(right, r.bottom()));
        kit::card_frame(ui, rect);
        text(ui, rect.center(), Align2::CENTER_CENTER, if read { "No read queries yet." } else { "No update queries yet." }, regular(BODY), MUTED);
        return;
    }
    let h = list.len() as f32 * 52.0;
    let r = kit::row(ui, h);
    let rect = Rect::from_min_max(pos2(x, r.top()), pos2(right, r.bottom()));
    kit::card_frame(ui, rect);
    let mut remove = None;
    for (i, q) in list.iter().enumerate() {
        let row = Rect::from_min_size(pos2(rect.left(), rect.top() + i as f32 * 52.0), vec2(rect.width(), 52.0));
        if i > 0 { ui.painter().hline(row.x_range(), row.top(), Stroke::new(1.0, RULE)); }
        let resp = ui.interact(row.shrink(1.0), Id::new(("sqlite-query-row", read, i)), Sense::click());
        if resp.hovered() { ui.painter().rect_filled(row.shrink(2.0), 8, MENU_HIGHLIGHT); ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        text(ui, pos2(row.left() + 24.0, row.center().y - 8.0), Align2::LEFT_CENTER, &q.name, semibold(BODY), TEXT);
        let sql: String = q.sql.split_whitespace().collect::<Vec<_>>().join(" ");
        ui.painter().with_clip_rect(Rect::from_min_max(row.min, pos2(row.right() - 60.0, row.bottom()))).text(pos2(row.left() + 24.0, row.center().y + 10.0), Align2::LEFT_CENTER, &sql, egui::FontId::monospace(11.5), MUTED);
        let trash = pos2(row.right() - 30.0, row.center().y);
        let tr = Rect::from_center_size(trash, vec2(22.0, 22.0));
        let tresp = ui.interact(tr, Id::new(("sqlite-query-delete", read, i)), Sense::click());
        text(ui, trash, Align2::CENTER_CENTER, &icon::TRASH.to_string(), lucide(13.0), if tresp.hovered() { ERROR_TEXT } else { MUTED });
        kit::tip_below(ui, Id::new(("sqlite-query-delete-tip", read, i)), tr, "Delete query");
        if tresp.clicked() { remove = Some(i); }
        else if resp.clicked() { v.dialog = Some(Dialog { read, index: Some(i), query: q.clone(), before: q.clone(), ..Default::default() }); }
    }
    if let Some(i) = remove { let mut list = list; list.remove(i); key.store(p, &list); }
}

// ------------------------------------------------------------------------------------------------ the dialog

/// The SQL editor's colours: keywords, the rest, the line numbers.
const KEYWORD: Color32 = Color32::from_rgb(0xE0, 0x8E, 0x56);
const CODE: Color32 = Color32::from_rgb(0xD6, 0xDA, 0xDF);
const KEYWORDS: &[&str] = &["SELECT", "FROM", "WHERE", "AND", "OR", "NOT", "INSERT", "INTO", "VALUES", "UPDATE", "SET", "DELETE", "JOIN", "LEFT", "RIGHT", "INNER", "OUTER", "ON", "AS", "ORDER", "BY", "GROUP", "HAVING", "LIMIT", "OFFSET", "DISTINCT", "NULL", "IS", "IN", "LIKE", "BETWEEN", "CREATE", "TABLE", "DROP", "ALTER", "WITH", "UNION", "ALL", "ASC", "DESC", "CASE", "WHEN", "THEN", "ELSE", "END", "EXISTS", "REPLACE", "COUNT", "PRAGMA"];

fn sql_layout(ui: &Ui, s: &str, wrap: f32) -> std::sync::Arc<egui::Galley> {
    let font = egui::FontId::monospace(12.6);
    let mut job = egui::text::LayoutJob::default();
    let mut word = String::new();
    let flush = |job: &mut egui::text::LayoutJob, w: &mut String| {
        if w.is_empty() { return; }
        let color = if KEYWORDS.contains(&w.to_ascii_uppercase().as_str()) { KEYWORD } else { CODE };
        job.append(w, 0.0, egui::TextFormat { font_id: egui::FontId::monospace(12.6), color, line_height: Some(18.0), ..Default::default() });
        w.clear();
    };
    for c in s.chars() {
        if c.is_ascii_alphanumeric() || c == '_' { word.push(c); continue; }
        flush(&mut job, &mut word);
        job.append(&c.to_string(), 0.0, egui::TextFormat { font_id: font.clone(), color: CODE, line_height: Some(18.0), ..Default::default() });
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
        pt.add(egui::epaint::Shadow { offset: [0, 8], blur: 24, spread: 0, color: Color32::from_black_alpha(120) }.as_shape(rect, 12));
        pt.rect(rect, 12, PANEL, Stroke::new(1.0, TIP_BORDER), StrokeKind::Inside);
        let title = if d.index.is_some() { "Edit SQLite query" } else { "New SQLite query" };
        text(ui, pos2(l + 29.0, t + 43.0), Align2::LEFT_CENTER, title, semibold(19.0), TEXT);
        let xr = Rect::from_center_size(pos2(l + 1048.0, t + 43.5), vec2(22.0, 22.0));
        let xresp = ui.interact(xr, Id::new("sqlite-dialog-close"), Sense::click());
        if xresp.hovered() { ui.painter().rect_filled(xr, 4, MENU_HIGHLIGHT); }
        text(ui, xr.center(), Align2::CENTER_CENTER, &icon::X.to_string(), lucide(13.0), if xresp.hovered() { TEXT } else { MUTED });
        kit::tip_below(ui, Id::new("sqlite-dialog-close-tip"), xr, "Close");
        if xresp.clicked() { close_asked = true; }
        // Query name and the SQL.
        text(ui, pos2(l + 29.0, t + 84.0), Align2::LEFT_CENTER, "Query name", regular(BODY), MUTED);
        let nf = Rect::from_min_max(pos2(l + 29.0, t + 98.5), pos2(l + 586.0, t + 129.5));
        let e = kit::field_with(ui, nf, Id::new("sqlite-query-name"), &d.query.name, "", name_char, Border::Normal, FieldOptions::default());
        if e.changed { d.query.name = e.text; }
        text(ui, pos2(l + 29.0, t + 151.0), Align2::LEFT_CENTER, "SQLite query", regular(BODY), MUTED);
        let ed = Rect::from_min_max(pos2(l + 29.0, t + 165.0), pos2(l + 586.0, t + 823.0));
        sql_editor(ui, ed, &mut d.query.sql);
        // Variables / Output columns.
        side(ui, &mut d, l, t);
        let cancel = Rect::from_min_max(pos2(l + 887.0, t + 849.0), pos2(l + 961.0, t + 880.0));
        if fullapp_ui::control::secondary(ui, cancel, "Cancel", "sqlite-dialog-cancel").clicked() { close_asked = true; }
        let addr = Rect::from_min_max(pos2(l + 971.0, t + 849.0), pos2(l + 1066.0, t + 880.0));
        let label = if d.index.is_some() { "Save query" } else { "Add query" };
        if kit::accent_button(ui, addr, '\0', label, Id::new("sqlite-dialog-add"), true, regular(BODY)).clicked() { save = true; }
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
            Some(e) => fullapp_ui::control::show_toast_kind(ctx, &e, true),
            None => {
                match d.index { Some(i) if i < all.len() => all[i] = q, _ => all.push(q) }
                key.store(p, &all);
                return;
            }
        }
    }
    if close_asked {
        // Nothing typed (or nothing changed): it closes; else the original's « Discard new query? ».
        if d.query.name == d.before.name && d.query.sql == d.before.sql && d.query.variables == d.before.variables && d.query.columns == d.before.columns { return; }
        d.confirm = true;
    }
    if d.confirm {
        match discard(ctx) { Some(true) => return, Some(false) => d.confirm = false, None => {} }
    }
    v.dialog = Some(d);
}

/// « Discard new query? »: Yes (red) discards, No goes back. None while it waits.
fn discard(ctx: &egui::Context) -> Option<bool> {
    let _ = kit::dim(ctx, "sqlite-discard-dim");
    let screen = ctx.content_rect();
    let rect = Rect::from_min_size(pos2((screen.center().x - 199.0).round(), 440.5), vec2(398.0, 120.0));
    let mut out = None;
    egui::Area::new(Id::new("sqlite-discard")).order(egui::Order::Foreground).fixed_pos(rect.min).show(ctx, |ui| {
        ui.allocate_rect(rect, Sense::click());
        ui.painter().rect(rect, 12, PANEL, Stroke::new(1.0, TIP_BORDER), StrokeKind::Inside);
        text(ui, pos2(rect.left() + 24.0, rect.top() + 38.5), Align2::LEFT_CENTER, "Discard new query?", semibold(14.0), TEXT);
        let no = Rect::from_min_size(pos2(rect.right() - 137.0, rect.top() + 64.0), vec2(52.0, 31.0));
        if fullapp_ui::control::secondary(ui, no, "No", "sqlite-discard-no").clicked() { out = Some(false); }
        let yes = Rect::from_min_size(pos2(rect.right() - 77.0, rect.top() + 64.0), vec2(54.0, 31.0));
        let resp = ui.interact(yes, Id::new("sqlite-discard-yes"), Sense::click());
        ui.painter().rect_filled(yes, 6, if resp.hovered() { Color32::from_rgb(0xD6, 0x55, 0x45) } else { Color32::from_rgb(0xC9, 0x4B, 0x3B) });
        text(ui, yes.center(), Align2::CENTER_CENTER, "Yes", regular(BODY), Color32::WHITE);
        if resp.clicked() { out = Some(true); }
    });
    if ctx.input(|i| i.key_pressed(Key::Escape)) { out = Some(false); }
    out
}

/// The SQL editor: its line numbers, the keywords in colour, the text scrolling sideways (no wrapping).
fn sql_editor(ui: &mut Ui, rect: Rect, sql: &mut String) {
    let id = Id::new("sqlite-query-sql");
    let focused = ui.memory(|m| m.has_focus(id));
    kit::field_frame(ui, rect, focused, Border::Normal);
    let lines = sql.split('\n').count().max(1);
    for i in 0..lines {
        text(ui, pos2(rect.left() + 32.0, rect.top() + 22.5 + i as f32 * 18.0), Align2::RIGHT_CENTER, &(i + 1).to_string(), egui::FontId::monospace(12.6), MUTED);
    }
    let area = Rect::from_min_max(pos2(rect.left() + 40.0, rect.top() + 1.0), pos2(rect.right() - 2.0, rect.bottom() - 2.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area).layout(egui::Layout::top_down(egui::Align::Min)));
    egui::ScrollArea::both().id_salt("sqlite-sql-scroll").auto_shrink([false, false]).show(&mut child, |ui| {
        let mut layouter = |ui: &Ui, s: &dyn egui::TextBuffer, _w: f32| sql_layout(ui, s.as_str(), f32::INFINITY);
        ui.add(egui::TextEdit::multiline(sql).id(id).frame(false).code_editor().desired_width(f32::INFINITY)
            .min_size(vec2(area.width(), area.height() - 4.0)).margin(egui::Margin { left: 2, right: 8, top: 13, bottom: 8 }).layouter(&mut layouter));
    });
}

/// The right side: the Variables / Output columns switch (an update query has Variables only), the filter and Add,
/// the table (or its empty state).
fn side(ui: &mut Ui, d: &mut Dialog, l: f32, t: f32) {
    let left = l + 613.0;
    let right = l + 1066.0;
    let fields_len = |d: &Dialog, i: usize| if i == 0 { d.query.variables.len() } else { d.query.columns.len() };
    let unnamed = |rows: &Vec<Vec<String>>| rows.iter().any(|r| r.first().is_none_or(|n| n.trim().is_empty()));
    if d.read {
        let seg = Rect::from_min_max(pos2(left, t + 75.0), pos2(left + 278.0, t + 106.0));
        ui.painter().rect_filled(seg, 8, Color32::from_rgb(0x1E, 0x21, 0x25));
        let mut x = seg.left() + 3.0;
        for (i, name) in ["Variables", "Output columns"].iter().enumerate() {
            let error = unnamed(if i == 0 { &d.query.variables } else { &d.query.columns });
            let count = match (d.side == i && !d.filter.trim().is_empty(), i) {
                (true, _) => format!("{} of {}", filtered(d, i).len(), fields_len(d, i)),
                _ => fields_len(d, i).to_string(),
            };
            let nw = ui.fonts_mut(|f| f.layout_no_wrap(name.to_string(), semibold(BODY), TEXT)).size().x;
            let cw = ui.fonts_mut(|f| f.layout_no_wrap(count.clone(), regular(NOTE), TEXT)).size().x;
            let w = if i == 0 { 135.0 } else { 137.0 };
            let r = Rect::from_min_size(pos2(x, seg.top() + 3.0), vec2(w, seg.height() - 6.0));
            let inner = nw + 7.0 + cw + if error { 18.0 } else { 0.0 };
            let resp = ui.interact(r, Id::new(("sqlite-side", i)), Sense::click());
            if d.side == i { ui.painter().rect(r, 6, Color32::from_rgb(0x13, 0x15, 0x17), Stroke::new(1.0, TIP_BORDER), StrokeKind::Inside); }
            let mut tx = r.center().x - inner / 2.0;
            if error {
                let g = text(ui, pos2(tx + 6.0, r.center().y), Align2::CENTER_CENTER, &icon::CIRCLE_ALERT.to_string(), lucide(12.0), ERROR_TEXT);
                kit::tip_below(ui, Id::new(("sqlite-side-error", i)), g.expand(3.0), if i == 0 { "Some variables have no name" } else { "Some columns have no name" });
                tx += 18.0;
            }
            let color = if d.side == i || resp.hovered() { TEXT } else { MUTED };
            let n = text(ui, pos2(tx, r.center().y), Align2::LEFT_CENTER, name, semibold(BODY), color);
            text(ui, pos2(n.right() + 7.0, r.center().y), Align2::LEFT_CENTER, &count, regular(NOTE), MUTED);
            if resp.clicked() && d.side != i { d.side = i; d.open_row = None; d.filter.clear(); d.type_list = None; }
            x = r.right();
        }
        let info = pos2(seg.right() + 14.0, seg.center().y);
        text(ui, info, Align2::CENTER_CENTER, &icon::INFO.to_string(), lucide(12.5), MUTED);
        kit::tip_below_wrap(ui, Id::new("sqlite-side-info"), Rect::from_center_size(info, vec2(16.0, 16.0)), if d.side == 0 { TIP_VARIABLES } else { TIP_COLUMNS }, 340.0);
    } else {
        d.side = 0;
        let n = text(ui, pos2(left, t + 90.5), Align2::LEFT_CENTER, "Variables", semibold(BODY), TEXT);
        let c = text(ui, pos2(n.right() + 7.0, t + 90.5), Align2::LEFT_CENTER, &d.query.variables.len().to_string(), regular(NOTE), MUTED);
        let info = pos2(c.right() + 14.0, t + 91.0);
        text(ui, info, Align2::CENTER_CENTER, &icon::INFO.to_string(), lucide(12.5), MUTED);
        kit::tip_below_wrap(ui, Id::new("sqlite-side-info"), Rect::from_center_size(info, vec2(16.0, 16.0)), TIP_VARIABLES, 340.0);
    }
    let body_top = t + 120.0;
    let body_rect = Rect::from_min_max(pos2(left, body_top), pos2(right, t + 823.0));
    let (singular, add_label, empty_title, empty_text) = if d.side == 0 {
        ("variable", "Add variable", "No variables", "Pass values into the query with ${name}.")
    } else {
        ("column", "Add column", "No output columns", "Add one for each column your query returns.")
    };
    let rows_len = fields_len(d, d.side);
    if rows_len == 0 {
        kit::card_frame(ui, body_rect);
        let cx = body_rect.center().x;
        let cy = t + 423.0;
        let g = if d.side == 0 { icon::VARIABLE } else { '\u{e099}' };
        text(ui, pos2(cx, cy), Align2::CENTER_CENTER, &g.to_string(), lucide(15.0), TEXT);
        text(ui, pos2(cx, cy + 31.0), Align2::CENTER_CENTER, empty_title, semibold(BODY), TEXT);
        text(ui, pos2(cx, cy + 53.0), Align2::CENTER_CENTER, empty_text, regular(NOTE), MUTED);
        let b = Rect::from_center_size(pos2(cx, cy + 92.5), vec2(if d.side == 0 { 128.0 } else { 122.0 }, 31.0));
        if kit::button(ui, b, icon::PLUS, add_label, Id::new(("sqlite-empty-add", d.side))) { add_row(d); }
        return;
    }
    // The filter and Add.
    let ff = Rect::from_min_max(pos2(left, body_top), pos2(right - 140.0, body_top + 31.0));
    let hint = if d.side == 0 { "Filter variables" } else { "Filter columns" };
    let focused = ui.memory(|m| m.has_focus(Id::new("sqlite-filter")));
    kit::field_frame(ui, ff, focused, Border::Normal);
    text(ui, pos2(ff.left() + 15.0, ff.center().y), Align2::CENTER_CENTER, &icon::SEARCH.to_string(), lucide(12.5), MUTED);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(pos2(ff.left() + 28.0, ff.top()), ff.max)).layout(egui::Layout::left_to_right(egui::Align::Center)));
    child.add_sized(vec2(ff.width() - 30.0, ff.height()), egui::TextEdit::singleline(&mut d.filter).id(Id::new("sqlite-filter")).frame(false).vertical_align(egui::Align::Center)
        .font(regular(BODY)).text_color(TEXT).hint_text(egui::RichText::new(hint).color(MUTED).font(regular(BODY))));
    let ab = Rect::from_min_max(pos2(right - 131.0, body_top), pos2(right, body_top + 31.0));
    if kit::button(ui, ab, icon::PLUS, add_label, Id::new(("sqlite-add-row", d.side))) { add_row(d); }
    // The table.
    let table = Rect::from_min_max(pos2(left, t + 165.0), pos2(right, t + 823.0));
    ui.painter().rect(table, 8, Color32::TRANSPARENT, Stroke::new(1.0, TIP_BORDER), StrokeKind::Inside);
    let head = Rect::from_min_max(table.min, pos2(table.right(), table.top() + 30.0));
    ui.painter().rect_filled(head.shrink(1.0), egui::CornerRadius { nw: 7, ne: 7, sw: 0, se: 0 }, Color32::from_rgb(0x1A, 0x1D, 0x20));
    text(ui, pos2(left + 11.0, head.center().y), Align2::LEFT_CENTER, "Name", regular(NOTE), TEXT);
    text(ui, pos2(left + 243.0, head.center().y), Align2::LEFT_CENTER, "Type", regular(NOTE), TEXT);
    ui.painter().hline(table.x_range(), head.bottom(), Stroke::new(1.0, TIP_BORDER));
    let shown = filtered(d, d.side);
    let mut y = head.bottom();
    let mut delete = None;
    let mut toggle = None;
    if shown.is_empty() {
        text(ui, pos2(table.center().x, y + 32.0), Align2::CENTER_CENTER, &format!("No {singular}s match."), regular(BODY), MUTED);
    }
    for i in shown {
        let rows = if d.side == 0 { &mut d.query.variables } else { &mut d.query.columns };
        let (name, ty, list, nullable) = row_of(&rows[i]);
        let open = d.open_row == Some(i);
        let row_h = 36.0;
        let full_h = if open { 211.0 } else { row_h };
        let rr = Rect::from_min_max(pos2(table.left() + 1.0, y), pos2(table.right() - 1.0, y + full_h));
        if open { ui.painter().rect_filled(rr, 0, Color32::from_rgb(0x1B, 0x1E, 0x22)); }
        let head_r = Rect::from_min_size(rr.min, vec2(rr.width(), row_h));
        let hresp = ui.interact(head_r, Id::new(("sqlite-row", d.side, i)), Sense::click());
        if hresp.hovered() && !open { ui.painter().rect_filled(head_r, 0, MENU_HIGHLIGHT); }
        let (shown_name, color) = if name.trim().is_empty() { ("Name unset".to_string(), ERROR_TEXT) } else { (name.clone(), TEXT) };
        text(ui, pos2(left + 11.0, head_r.center().y), Align2::LEFT_CENTER, &shown_name, regular(BODY), color);
        let ty_shown = if list { format!("List<{ty}>") } else { ty.clone() };
        text(ui, pos2(left + 243.0, head_r.center().y), Align2::LEFT_CENTER, &ty_shown, regular(BODY), MUTED);
        let trash = pos2(right - 37.0, head_r.center().y);
        let tr = Rect::from_center_size(trash, vec2(20.0, 20.0));
        let tresp = ui.interact(tr, Id::new(("sqlite-row-delete", d.side, i)), Sense::click());
        text(ui, trash, Align2::CENTER_CENTER, &icon::TRASH.to_string(), lucide(12.5), if tresp.hovered() { ERROR_TEXT } else { MUTED });
        kit::tip_below(ui, Id::new(("sqlite-row-delete-tip", d.side, i)), tr, &format!("Delete {singular}"));
        let chevron = if open { icon::CHEVRON_DOWN } else { icon::CHEVRON_RIGHT };
        text(ui, pos2(right - 13.0, head_r.center().y), Align2::CENTER_CENTER, &chevron.to_string(), lucide(13.0), TEXT);
        if tresp.clicked() { delete = Some(i); } else if hresp.clicked() { toggle = Some(i); }
        if open {
            let fx = left + 11.0;
            let fr = right - 13.0;
            text(ui, pos2(fx, y + 51.5), Align2::LEFT_CENTER, "Name", regular(BODY), MUTED);
            let nf = Rect::from_min_max(pos2(fx, y + 66.0), pos2(fr, y + 96.0));
            let nid = Id::new(("sqlite-row-name", d.side, i));
            if d.focus_new { ui.memory_mut(|m| m.request_focus(nid)); d.focus_new = false; }
            let e = kit::field_with(ui, nf, nid, &name, "", ident_char, Border::Normal, FieldOptions::default());
            if e.changed { rows[i].resize(4, String::new()); rows[i][0] = e.text; }
            text(ui, pos2(fx, y + 119.5), Align2::LEFT_CENTER, "Type", regular(BODY), MUTED);
            let sr = Rect::from_min_max(pos2(fx, y + 133.0), pos2(fr, y + 163.0));
            let sresp = ui.interact(sr, Id::new(("sqlite-row-type", d.side, i)), Sense::click());
            kit::field_frame(ui, sr, false, Border::Normal);
            let g = TYPES.iter().find(|(n, _)| *n == ty).map_or(icon::TYPE, |(_, g)| *g);
            text(ui, pos2(sr.left() + 15.0, sr.center().y), Align2::CENTER_CENTER, &g.to_string(), lucide(12.5), TEXT);
            text(ui, pos2(sr.left() + 30.0, sr.center().y), Align2::LEFT_CENTER, &ty, regular(BODY), TEXT);
            text(ui, pos2(sr.right() - 14.5, sr.center().y + 0.5), Align2::CENTER_CENTER, &icon::CHEVRON_DOWN.to_string(), lucide(13.0), MUTED);
            if sresp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
            if sresp.clicked() { d_type_toggle(&mut d.type_list, i, sr, ui.ctx()); }
            // List, and Nullable unless it is a list.
            let cy = y + 183.5;
            if let (_, Some(nv)) = kit::checkbox(ui, fx, cy, Id::new(("sqlite-row-list", d.side, i)), "List", regular(BODY), TEXT, list) {
                rows[i].resize(4, String::new()); rows[i][2] = nv.to_string();
                if rows[i][1].is_empty() { rows[i][1] = "String".into(); }
                if rows[i][3].is_empty() { rows[i][3] = "true".into(); }
            }
            if !list {
                if let (_, Some(nv)) = kit::checkbox(ui, fx + 59.0, cy, Id::new(("sqlite-row-nullable", d.side, i)), "Nullable", regular(BODY), TEXT, nullable) {
                    rows[i].resize(4, String::new()); rows[i][3] = nv.to_string();
                    if rows[i][1].is_empty() { rows[i][1] = "String".into(); }
                }
            }
        }
        ui.painter().hline(table.x_range(), y + full_h, Stroke::new(1.0, TIP_BORDER));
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

/// The rows the filter keeps (all of them when it's empty).
fn filtered(d: &Dialog, side: usize) -> Vec<usize> {
    let rows = if side == 0 { &d.query.variables } else { &d.query.columns };
    let q = d.filter.trim().to_lowercase();
    (0..rows.len()).filter(|i| q.is_empty() || rows[*i].first().is_some_and(|n| n.to_lowercase().contains(&q))).collect()
}

/// A new row: unnamed, String, not a list, nullable; open.
fn add_row(d: &mut Dialog) {
    let rows = if d.side == 0 { &mut d.query.variables } else { &mut d.query.columns };
    rows.push(vec![String::new(), "String".into(), "false".into(), "true".into()]);
    d.open_row = Some(rows.len() - 1);
    d.focus_new = true;
    d.filter.clear();
    d.type_list = None;
}

/// The nine types under the row's Type.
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
        ui.painter().rect(rect, 8, PANEL, Stroke::new(1.0, TIP_BORDER), StrokeKind::Inside);
        let hovered_any = ui.rect_contains_pointer(rect);
        for (k, (name, g)) in TYPES.iter().enumerate() {
            let r = Rect::from_min_size(pos2(rect.left() + 5.0, rect.top() + 5.0 + k as f32 * 32.0), vec2(rect.width() - 10.0, 32.0));
            let resp = ui.interact(r, Id::new(("sqlite-type", k)), Sense::click());
            let lit = if hovered_any { resp.hovered() } else { *name == current };
            if lit { ui.painter().rect_filled(r.shrink2(vec2(0.0, 1.0)), 4, MENU_HIGHLIGHT); }
            text(ui, pos2(r.left() + 13.0, r.center().y), Align2::CENTER_CENTER, &g.to_string(), lucide(13.0), TEXT);
            text(ui, pos2(r.left() + 30.0, r.center().y), Align2::LEFT_CENTER, name, regular(BODY), TEXT);
            if *name == current { text(ui, pos2(r.right() - 14.5, r.center().y), Align2::CENTER_CENTER, &icon::CHECK.to_string(), lucide(13.0), TEXT); }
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

// ------------------------------------------------------------------------------------------------ the export

/// Whether the exported app has the database: SQLite on, a name of 4 or more, its file.
pub fn exported(p: &Project) -> bool {
    setting::sqlite::ENABLED.on(p) && issues(p).is_empty()
}

fn dart_type(ty: &str) -> &'static str {
    match ty { "Integer" => "int", "Double" => "double", "Boolean" => "bool", "DateTime" => "DateTime", "JSON" => "dynamic", _ => "String" }
}

/// A variable's or a column's Dart type: `List<T>`, `T?` when nullable.
fn field_type(r: &[String]) -> String {
    let (_, ty, list, nullable) = row_of(r);
    let base = dart_type(&ty);
    if list { format!("List<{base}>") } else if base == "dynamic" || !nullable { base.to_string() } else { format!("{base}?") }
}

/// The query's SQL with its `${name}` as `?`, and the variables in the order they come.
fn bound(sql: &str) -> (String, Vec<String>) {
    let mut out = String::new();
    let mut names = vec![];
    let mut rest = sql;
    while let Some(i) = rest.find("${") {
        out.push_str(&rest[..i]);
        let after = &rest[i + 2..];
        let Some(end) = after.find('}') else { out.push_str(&rest[i..]); rest = ""; break };
        names.push(after[..end].trim().to_string());
        out.push('?');
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    (out, names)
}

/// A query's Dart name: perform + its name in PascalCase.
fn function_name(name: &str) -> String { format!("perform{}", crate::export::codegen::pascal(name)) }

/// The value a variable gives the query (a DateTime as milliseconds, a list as JSON, a bool as 0/1).
fn arg(r: &[String]) -> String {
    let (name, ty, list, nullable) = row_of(r);
    let v = crate::action::ident(&name);
    let q = if nullable && !list { "?" } else { "" };
    if list { return format!("jsonEncode({v})"); }
    match ty.as_str() {
        "DateTime" => format!("{v}{q}.millisecondsSinceEpoch"),
        "Boolean" => if q.is_empty() { format!("({v} ? 1 : 0)") } else { format!("({v} == null ? null : ({v} ? 1 : 0))") },
        "JSON" => format!("jsonEncode({v})"),
        _ => v,
    }
}

/// The files of lib/backend/sqlite/: the manager that opens the database, the read and update queries.
pub fn export_files(p: &Project) -> Vec<crate::export::codegen::CodeFile> {
    if !exported(p) { return vec![]; }
    let name = setting::sqlite::NAME.str(p).trim().to_string();
    let reads: Vec<SqlQuery> = setting::sqlite::READ_QUERIES.load(p);
    let updates: Vec<SqlQuery> = setting::sqlite::UPDATE_QUERIES.load(p);
    let lit = |s: &str| crate::export::codegen::dart_str(s);
    let params = |q: &SqlQuery| -> String {
        let list: Vec<String> = q.variables.iter().filter(|r| !row_of(r).0.trim().is_empty()).map(|r| {
            let (n, _, _, nullable) = row_of(r);
            let ty = field_type(r);
            let required = if nullable && !row_of(r).2 { "" } else { "required " };
            format!("{required}{ty} {}", crate::action::ident(&n))
        }).collect();
        if list.is_empty() { String::new() } else { format!(", {{{}}}", list.join(", ")) }
    };
    let args = |q: &SqlQuery| -> String {
        let (_, names) = bound(&q.sql);
        names.iter().map(|n| q.variables.iter().find(|r| row_of(r).0 == *n).map(|r| arg(r)).unwrap_or_else(|| "null".into())).collect::<Vec<_>>().join(", ")
    };
    let call_args = |q: &SqlQuery| -> String {
        q.variables.iter().filter(|r| !row_of(r).0.trim().is_empty()).map(|r| { let n = crate::action::ident(&row_of(r).0); format!(", {n}: {n}") }).collect()
    };
    let uses_json = reads.iter().chain(&updates).any(|q| q.variables.iter().any(|r| { let (_, ty, list, _) = row_of(r); list || ty == "JSON" }))
        || reads.iter().any(|q| q.columns.iter().any(|r| { let (_, ty, list, _) = row_of(r); list || ty == "JSON" }));
    // The manager.
    let mut m = String::from("import 'dart:io';\n\nimport 'package:flutter/foundation.dart';\nimport 'package:flutter/services.dart';\nimport 'package:path/path.dart' as p;\nimport 'package:sqflite/sqflite.dart';\n\n");
    if !reads.is_empty() { m.push_str("import 'queries/read.dart';\n"); }
    if !updates.is_empty() { m.push_str("import 'queries/update.dart';\n"); }
    if !reads.is_empty() { m.push_str("export 'queries/read.dart';\n"); }
    if !updates.is_empty() { m.push_str("export 'queries/update.dart';\n"); }
    m.push_str(&format!("\n/// The app's SQLite database (Settings › SQLite), copied from its asset on first launch.\nclass SQLiteManager {{\n  SQLiteManager._();\n\n  static SQLiteManager? _instance;\n  static SQLiteManager get instance => _instance ??= SQLiteManager._();\n\n  static const String databaseName = {};\n  static Database? _database;\n  Database get database => _database!;\n\n  static Future<void> initialize() async {{\n    if (kIsWeb) return;\n    _database = await initializeDatabaseFromDbFile(databaseName, '$databaseName.db');\n  }}\n", lit(&name)));
    for q in &reads {
        let row = format!("{}Row", crate::export::codegen::pascal(&q.name));
        m.push_str(&format!("\n  Future<List<{row}>> {}({}) => {}(database{});\n", crate::action::ident(&q.name), params(q).trim_start_matches(", "), function_name(&q.name), call_args(q)));
    }
    for q in &updates {
        m.push_str(&format!("\n  Future<void> {}({}) => {}(database{});\n", crate::action::ident(&q.name), params(q).trim_start_matches(", "), function_name(&q.name), call_args(q)));
    }
    m.push_str("}\n\n/// Opens the database `dbFileName` of the device, made from assets/database.db the first time.\nFuture<Database> initializeDatabaseFromDbFile(String dbName, String dbFileName) async {\n  final path = p.join(await getDatabasesPath(), dbFileName);\n  if (!await databaseExists(path)) {\n    await Directory(p.dirname(path)).create(recursive: true);\n    final data = await rootBundle.load('assets/database.db');\n    final bytes = data.buffer.asUint8List(data.offsetInBytes, data.lengthInBytes);\n    await File(path).writeAsBytes(bytes, flush: true);\n  }\n  return openDatabase(path);\n}\n");
    let mut files = vec![crate::export::codegen::CodeFile { path: "lib/backend/sqlite/sqlite_manager.dart".into(), text: m }];
    if !reads.is_empty() {
        let mut r = String::new();
        if uses_json { r.push_str("import 'dart:convert';\n\n"); }
        r.push_str("import 'package:sqflite/sqflite.dart';\n\n/// A row a read query returns.\nclass SqliteRow {\n  SqliteRow(this.data);\n\n  final Map<String, dynamic> data;\n\n  T? getField<T>(String name) {\n    final value = data[name];\n    if (value == null) return null;\n    if (T == DateTime && value is int) return DateTime.fromMillisecondsSinceEpoch(value) as T;\n    if (T == DateTime && value is String) return DateTime.tryParse(value) as T?;\n    if (T == bool && value is int) return (value != 0) as T;\n    if (T == double && value is int) return value.toDouble() as T;\n    return value is T ? value : null;\n  }\n}\n");
        for q in &reads {
            let row = format!("{}Row", crate::export::codegen::pascal(&q.name));
            let (sql, _) = bound(&q.sql);
            r.push_str(&format!("\n/// {}\nFuture<List<{row}>> {}(Database database{}) async {{\n  final rows = await database.rawQuery({}, [{}]);\n  return rows.map((e) => {row}(e)).toList();\n}}\n\nclass {row} extends SqliteRow {{\n  {row}(super.data);\n", q.name, function_name(&q.name), params(q), lit(&sql), args(q)));
            for c in &q.columns {
                let (n, ty, list, nullable) = row_of(c);
                if n.trim().is_empty() { continue; }
                let getter = crate::action::ident(&n);
                if list || ty == "JSON" {
                    let t = if list { format!("List<{}>", dart_type(&ty)) } else { "dynamic".into() };
                    let cast = if list { format!("(jsonDecode(raw) as List).cast<{}>()", dart_type(&ty)) } else { "jsonDecode(raw)".into() };
                    r.push_str(&format!("\n  {t}{} get {getter} {{\n    final raw = getField<String>({});\n    return raw == null ? {} : {cast};\n  }}\n", if list && nullable { "?" } else { "" }, lit(&n), if list && !nullable { "const []" } else { "null" }));
                } else {
                    let base = dart_type(&ty);
                    if nullable { r.push_str(&format!("\n  {base}? get {getter} => getField<{base}>({});\n", lit(&n))); }
                    else { r.push_str(&format!("\n  {base} get {getter} => getField<{base}>({})!;\n", lit(&n))); }
                }
            }
            r.push_str("}\n");
        }
        files.push(crate::export::codegen::CodeFile { path: "lib/backend/sqlite/queries/read.dart".into(), text: r });
    }
    if !updates.is_empty() {
        let mut u = String::new();
        if updates.iter().any(|q| q.variables.iter().any(|r| { let (_, ty, list, _) = row_of(r); list || ty == "JSON" })) { u.push_str("import 'dart:convert';\n\n"); }
        u.push_str("import 'package:sqflite/sqflite.dart';\n");
        for q in &updates {
            let (sql, _) = bound(&q.sql);
            u.push_str(&format!("\n/// {}\nFuture<void> {}(Database database{}) async {{\n  await database.rawQuery({}, [{}]);\n}}\n", q.name, function_name(&q.name), params(q), lit(&sql), args(q)));
        }
        files.push(crate::export::codegen::CodeFile { path: "lib/backend/sqlite/queries/update.dart".into(), text: u });
    }
    files
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q(name: &str, sql: &str, vars: &[&[&str]], cols: &[&[&str]]) -> SqlQuery {
        let rows = |r: &[&[&str]]| r.iter().map(|x| x.iter().map(|s| s.to_string()).collect()).collect();
        SqlQuery { name: name.into(), sql: sql.into(), variables: rows(vars), columns: rows(cols) }
    }

    #[test]
    fn names_are_filtered_as_the_original() {
        let f = |s: &str, ok: fn(char) -> bool| s.chars().filter(|c| ok(*c)).collect::<String>();
        assert_eq!(f("cd-é 1.db", name_char), "cd 1db");
        assert_eq!(f("mon nom-requête 1!", name_char), "mon nomrequte 1");
        assert_eq!(f("nom colonne-1", ident_char), "nomcolonne1");
        assert_eq!(f("col2_b", ident_char), "col2_b");
    }

    #[test]
    fn the_dialog_refuses_what_the_original_refuses() {
        assert_eq!(query_error(&q("", "", &[], &[]), true, &[]).unwrap(), "SQLite query has no name.");
        assert_eq!(query_error(&q("testRead", "", &[], &[]), true, &[]).unwrap(), "SQLite query is invalid.");
        let sql = "SELECT nomcolonne FROM items WHERE id = ${userId} AND x = ${inconnu}";
        assert_eq!(query_error(&q("testRead", sql, &[&["userId", "String"]], &[]), true, &[]).unwrap(), "Variable \"inconnu\" present in the query is not defined as a variable.");
        assert_eq!(query_error(&q("u", "UPDATE items SET a = 1", &[&["", "String"]], &[]), false, &[]).unwrap(), "One of the query variables has no name.");
        assert!(query_error(&q("ok", "SELECT a FROM t WHERE id = ${id}", &[&["id", "Integer", "false", "false"]], &[&["a", "String"]]), true, &[]).is_none());
    }

    #[test]
    fn issues_follow_the_original() {
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        assert!(issues(&p).is_empty());
        setting::sqlite::ENABLED.set(&mut p, true);
        assert_eq!(issues(&p).len(), 3);
        setting::sqlite::NAME.set(&mut p, "ab");
        assert_eq!(issues(&p).len(), 2);
        setting::sqlite::NAME.set(&mut p, "abcd");
        assert_eq!(issues(&p).len(), 1);
        setting::sqlite::DATABASE.set(&mut p, crate::repo::root().join("golden/sqlite/online_actions.db").display().to_string());
        assert!(issues(&p).is_empty());
    }

    #[test]
    fn the_export_has_the_manager_and_the_queries() {
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        setting::sqlite::ENABLED.set(&mut p, true);
        setting::sqlite::NAME.set(&mut p, "shop data");
        setting::sqlite::DATABASE.set(&mut p, crate::repo::root().join("golden/sqlite/online_actions.db").display().to_string());
        let reads = vec![q("Get Items", "SELECT id, name FROM items WHERE price > ${minPrice}", &[&["minPrice", "Double", "false", "false"]], &[&["id", "Integer", "false", "false"], &["name", "String", "false", "true"]])];
        let updates = vec![q("Rename", "UPDATE items SET name = ${name} WHERE id = ${id}", &[&["name", "String", "false", "true"], &["id", "Integer", "false", "false"]], &[])];
        setting::sqlite::READ_QUERIES.store(&mut p, &reads);
        setting::sqlite::UPDATE_QUERIES.store(&mut p, &updates);
        let files = export_files(&p);
        let get = |path: &str| files.iter().find(|f| f.path == path).map(|f| f.text.clone()).unwrap();
        let m = get("lib/backend/sqlite/sqlite_manager.dart");
        assert!(m.contains("static const String databaseName = 'shop data';"));
        let r = get("lib/backend/sqlite/queries/read.dart");
        assert!(r.contains("Future<List<GetItemsRow>> performGetItems(Database database, {required double minPrice})"));
        assert!(r.contains("'SELECT id, name FROM items WHERE price > ?', [minPrice]"));
        assert!(r.contains("int get id => getField<int>('id')!;"));
        assert!(r.contains("String? get name => getField<String>('name');"));
        let u = get("lib/backend/sqlite/queries/update.dart");
        assert!(u.contains("Future<void> performRename(Database database, {String? name, required int id})"));
        setting::sqlite::ENABLED.set(&mut p, false);
        assert!(export_files(&p).is_empty());
    }
}

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct SqlQuery {
    pub name: String,
    pub sql: String,
    pub variables: Vec<Vec<String>>,
    pub columns: Vec<Vec<String>>,
}

pub(crate) fn migrate_sqlite(p: &mut Project) {
    if setting::sqlite::QUERIES_MIGRATED.on(p) { return; }
    let old = setting::sqlite::QUERIES.rows(p);
    if old.is_empty() { return; }
    for (key, read) in [(setting::sqlite::READ_QUERIES, true), (setting::sqlite::UPDATE_QUERIES, false)] {
        let mut entries: Vec<SqlQuery> = key.load(p);
        for row in &old {
            let sql = row.get(1).cloned().unwrap_or_default();
            let first = sql.split_whitespace().next().unwrap_or("").to_ascii_uppercase();
            let is_read = matches!(first.as_str(), "SELECT" | "WITH" | "PRAGMA" | "EXPLAIN");
            let name = row.first().cloned().unwrap_or_default();
            if is_read == read && !entries.iter().any(|q| q.name == name && q.sql == sql) {
                entries.push(SqlQuery { name, sql, ..Default::default() });
            }
        }
        if !entries.is_empty() { key.store(p, &entries); }
    }
    setting::sqlite::QUERIES_MIGRATED.set(p, true);
}


#[cfg(test)]
mod migration_tests {
    use super::*;

    #[test]
    fn sqlite_legacy_queries_remain_available_after_upgrade() {
        let mut p = Project::blank("SQLite");
        setting::sqlite::QUERIES.set_rows(&mut p, &[vec!["GetNotes".into(), "SELECT * FROM Notes".into()], vec!["AddNote".into(), "INSERT INTO Notes VALUES (1)".into()]]);
        migrate_sqlite(&mut p); migrate_sqlite(&mut p);
        let n = |k: setting::Json| k.load::<Vec<SqlQuery>>(&p).len();
        assert_eq!(n(setting::sqlite::READ_QUERIES), 1);
        assert_eq!(n(setting::sqlite::UPDATE_QUERIES), 1);
        assert_eq!(setting::sqlite::QUERIES.rows(&p).len(), 2);
    }
}
