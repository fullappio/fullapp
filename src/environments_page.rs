//! PROJECT SETUP › Dev Environments as FlutterFlow Studio 7.2.44 draws it, measured on its captures
//! (evidence/settings-parite-20261121/flutterflow/02-project-setup/07-dev-environments, 1600×1000): the environments
//! (Production, then the ones added, each renamed or deleted from its card), the environment chosen being the
//! project's active one, and the environment values (a name and a type shared by every environment, a value per
//! environment, private or not), each edited in place.
//!
//! The project keeps them where it always did: the environments after Production and Development in the rows of
//! `env.manage` (crate::dev_environment::environments), the active one in `Project::current_env`, the values in
//! `Project::env_values` (one per environment, in that order). The export writes the active environment's public
//! values (crate::schema::env_file, crate::schema::env_asset); the Issues panel says a value left empty in an
//! environment (`missing_values`, FlowApp::project_issues).
//!
//! Where the original falls short, FullApp does what it says: a value's trash deletes it, a name differing only by its
//! case is already used, a value's name has a limit, the reserved word message is whole. FullApp has no paid plan: no
//! limit on the number of environments, no « Upgrade ».
use crate::app::FlowApp;
use crate::model::{Project, VarType};
use crate::project_setting as setting;
use crate::setup_kit::flow::{self as kit, body, bold, Border, ACCENT, CARD_BORDER, ERROR_TEXT, FIELD, FIELD_BORDER, MENU_HIGHLIGHT, MUTED, NOTE, PANEL, RULE, TEXT};
use crate::schema::EnvValue;
use egui::{pos2, vec2, Align2, Color32, Id, Key, Rect, Sense, Stroke, StrokeKind, Ui};

pub const DOCS: &str = "https://docs.flutterflow.io/testing/dev-environments/";
pub const SUBTITLE: &str = "Configure development environments for your project.";
pub const ENVIRONMENTS_HELP: &str = "Environment-specific settings and values you edit apply to the selected environment.";
pub const VALUES_HELP: &str = "Names and types are shared by every environment; each environment sets its own value.";
pub const NO_VALUES: &str = "No environment values yet.";
pub const TIP_PRIVATE: &str = "Private values are excluded from the compiled application code and remain hidden from end users. However, if used in a private API call, the value may appear in the generated cloud function code. Ensure sensitive values are managed securely when exporting or pushing to GitHub.";
pub const DELETE_QUESTION: &str = "Are you sure you want to delete this environment?";
pub const DELETED: &str = "Environment deleted successfully!";

// The original's messages.
pub const NAME_EMPTY: &str = "Name must not be empty";
pub const NAME_USED: &str = "Name already used";
pub const NAME_LONG: &str = "Name must be less than 20 characters";
pub const VALUE_NAME_EMPTY: &str = "Name cannot be empty";
pub const VALUE_NAME_DIGIT: &str = "First character can't be number.";
/// A value's name is limited as an environment's is (the original takes any length: a 120-letter name went in).
pub const VALUE_NAME_MAX: usize = 64;
pub const VALUE_NAME_LONG: &str = "Name must be less than 64 characters";

/// The Data Type list, in the original's order.
pub const TYPES: [(&str, VarType); 4] = [("Integer", VarType::Integer), ("Double", VarType::Double), ("String", VarType::String), ("Boolean", VarType::Boolean)];

const LUCIDE_PLUS: char = '\u{e13d}';
const LUCIDE_INFO: char = '\u{e0f9}';

// Colours sampled on the captures.
/// The banner's fill and edge.
const BANNER_FILL: Color32 = Color32::from_rgb(0x1B, 0x1D, 0x27);
const BANNER_EDGE: Color32 = Color32::from_rgb(0x33, 0x33, 0x5A);
/// The environment's badge beside « Environment Values ».
const BADGE_FILL: Color32 = Color32::from_rgb(0x23, 0x27, 0x2D);
/// An unchosen radio's ring.
const RADIO_RING: Color32 = Color32::from_rgb(0x2A, 0x2F, 0x35);
/// The window under a dialog, darkened.
const SCRIM: Color32 = Color32::from_black_alpha(115);
const DELETE_FILL: Color32 = Color32::from_rgb(0xCA, 0x4C, 0x3A);

// ------------------------------------------------------------------------------------------------ the environments

/// The environments the page lists: Production, then those added (Development, the historical second column, only when
/// it is used: crate::dev_environment::visible_environments).
pub fn environments(p: &Project) -> Vec<String> {
    crate::dev_environment::visible_environments(p)
}

/// The project's active environment, the one the export and Local Run use.
pub fn active(p: &Project) -> String {
    let name = crate::schema::env_name(&p.current_env).to_string();
    if environments(p).contains(&name) { name } else { "Production".into() }
}

/// What can be typed in an environment's name: letters (the original drops spaces, digits and punctuation as typed).
pub fn env_name_char(c: char) -> bool { c.is_ascii_alphabetic() }

/// Why `name` can't name an environment (`except`: the one being renamed). Two names differing only by their case are
/// the same name here (the original let « production » in beside « Production »).
pub fn env_name_error(p: &Project, name: &str, except: Option<&str>) -> Option<&'static str> {
    let name = name.trim();
    if name.is_empty() {
        Some(NAME_EMPTY)
    } else if environments(p).iter().any(|n| n.eq_ignore_ascii_case(name) && except.is_none_or(|e| !e.eq_ignore_ascii_case(n))) {
        Some(NAME_USED)
    } else if name.chars().count() >= 20 {
        Some(NAME_LONG)
    } else {
        None
    }
}

/// Every value has one slot per environment (crate::dev_environment::environments' order).
fn fit_values(p: &mut Project) {
    let count = crate::dev_environment::environments(p).len();
    for value in &mut p.env_values {
        if value.values.len() < count { value.values.resize(count, String::new()); }
    }
}

/// Adds an environment and makes it the active one.
pub fn add_environment(p: &mut Project, name: &str) -> Result<(), &'static str> {
    if let Some(e) = env_name_error(p, name, None) { return Err(e); }
    let name = name.trim().to_string();
    let mut managed = setting::env::MANAGE.rows(p);
    managed.push(vec![name.clone(), String::new()]);
    setting::env::MANAGE.set_rows(p, &managed);
    fit_values(p);
    p.current_env = name;
    Ok(())
}

/// Renames an environment: its values, its settings (`environment.<name>.…`) and the active one follow. Development
/// keeps its column: renamed, its values move to a column of the new name.
pub fn rename_environment(p: &mut Project, old: &str, new: &str) -> Result<(), &'static str> {
    if old == "Production" { return Ok(()); }
    if let Some(e) = env_name_error(p, new, Some(old)) { return Err(e); }
    let new = new.trim().to_string();
    if new == old { return Ok(()); }
    let was_active = active(p) == old;
    let mut managed = setting::env::MANAGE.rows(p);
    if old == "Development" {
        managed.retain(|r| r.first().is_none_or(|n| n != old));
        managed.push(vec![new.clone(), String::new()]);
        setting::env::MANAGE.set_rows(p, &managed);
        fit_values(p);
        let index = crate::dev_environment::environments(p).iter().position(|n| *n == new).unwrap_or(0);
        for value in &mut p.env_values {
            let moved = std::mem::take(&mut value.values[1]);
            value.values[index] = moved;
        }
    } else {
        for row in &mut managed {
            if row.first().is_some_and(|n| n == old) { row[0] = new.clone(); }
        }
        setting::env::MANAGE.set_rows(p, &managed);
    }
    let prefix = setting::environment::prefix(old);
    let moved: Vec<(String, String)> = p.settings.iter().filter(|(k, _)| k.starts_with(&prefix)).map(|(k, v)| (k.clone(), v.clone())).collect();
    for (key, value) in moved {
        p.settings.remove(&key);
        p.settings.insert(format!("{}{}", setting::environment::prefix(&new), &key[prefix.len()..]), value);
    }
    if was_active { p.current_env = new; }
    Ok(())
}

/// Deletes an environment (never Production) with its values and settings; Production becomes the active one when it
/// was. Development, the historical second column, is emptied and so no longer listed.
pub fn delete_environment(p: &mut Project, name: &str) {
    if name == "Production" { return; }
    if name == "Development" {
        for value in &mut p.env_values {
            if let Some(v) = value.values.get_mut(1) { v.clear(); }
        }
        let mut managed = setting::env::MANAGE.rows(p);
        managed.retain(|r| r.first().is_none_or(|n| n != name));
        setting::env::MANAGE.set_rows(p, &managed);
        let prefix = setting::environment::prefix("Development");
        p.settings.retain(|k, _| !k.starts_with(&prefix));
        if p.current_env == name { p.current_env = "Production".into(); }
    } else {
        crate::dev_environment::remove_environment(p, name);
    }
    if !environments(p).contains(&crate::schema::env_name(&p.current_env).to_string()) { p.current_env = "Production".into(); }
}

// ------------------------------------------------------------------------------------------------ the values

/// What can be typed in a value's name: letters, digits and underscores (the original drops spaces and punctuation).
pub fn value_name_char(c: char) -> bool { c.is_ascii_alphanumeric() || c == '_' }

/// Why `name` can't name an environment value (`except`: the value being renamed), with the original's messages.
pub fn value_name_error(p: &Project, name: &str, except: Option<usize>) -> Option<String> {
    if name.is_empty() { return Some(VALUE_NAME_EMPTY.into()); }
    if name.starts_with(|c: char| c.is_ascii_digit()) { return Some(VALUE_NAME_DIGIT.into()); }
    if let Some(problem) = crate::diagnostics::variable_name_problem(name).filter(|m| m.contains("reserved keyword")) {
        // « « class »: Cannot use … » → the message alone, whole.
        return Some(problem.split_once(": ").map(|(_, m)| m.to_string()).unwrap_or(problem));
    }
    if name.chars().count() >= VALUE_NAME_MAX { return Some(VALUE_NAME_LONG.into()); }
    let dart = crate::codegen::camel(name);
    if p.env_values.iter().enumerate().any(|(i, v)| Some(i) != except && crate::codegen::camel(&v.name) == dart) {
        return Some(format!("Name \"{name}\" already in use."));
    }
    None
}

pub fn add_value(p: &mut Project, name: &str, ty: VarType, private: bool) -> Result<(), String> {
    if let Some(e) = value_name_error(p, name, None) { return Err(e); }
    let count = crate::dev_environment::environments(p).len();
    p.env_values.push(EnvValue { name: name.to_string(), ty, private, values: vec![String::new(); count] });
    Ok(())
}

/// The column of `env` in every value's list of values.
pub fn column(p: &Project, env: &str) -> usize {
    crate::dev_environment::environments(p).iter().position(|n| n == env).unwrap_or(0)
}

/// The value `i` has in `env`.
pub fn value_in(p: &Project, i: usize, env: &str) -> String {
    let k = column(p, env);
    p.env_values.get(i).and_then(|v| v.values.get(k)).cloned().unwrap_or_default()
}

pub fn set_value(p: &mut Project, i: usize, env: &str, text: &str) {
    fit_values(p);
    let k = column(p, env);
    if let Some(v) = p.env_values.get_mut(i).and_then(|v| v.values.get_mut(k)) { *v = text.to_string(); }
}

/// What can be typed in a value of type `ty`: an Integer takes digits and a minus, a Double a point too.
pub fn value_char(ty: VarType) -> fn(char) -> bool {
    match ty {
        VarType::Integer => |c: char| c.is_ascii_digit() || c == '-',
        VarType::Double => |c: char| c.is_ascii_digit() || c == '-' || c == '.',
        _ => kit::any,
    }
}

/// The values left empty in an environment, as (value, environment): the Issues panel's « Environment Values Config »
/// errors (FlutterFlow: « Value apiBaseUrl has no value set in environment Production. »).
pub fn missing_values(p: &Project) -> Vec<(String, String)> {
    // One per value, as the original: the first environment where it is empty.
    let envs = environments(p);
    p.env_values.iter().filter_map(|v| {
        let env = envs.iter().find(|env| v.values.get(column(p, env)).is_none_or(|s| s.trim().is_empty()))?;
        Some((v.name.clone(), env.clone()))
    }).collect()
}

/// The Issues panel's message for a value left empty in an environment.
pub fn missing_value_message(value: &str, env: &str) -> String {
    format!("Environment Values Config: Value {value} has no value set in environment {env}.")
}

// ------------------------------------------------------------------------------------------------ the dialogs

#[derive(Clone, Debug, PartialEq)]
enum Dialog {
    /// Add Environment; `tried`: Create was pressed once (the messages show from then on).
    Add { name: String, tried: bool },
    Rename { old: String, name: String, tried: bool },
    Delete { name: String },
    AddValue { name: String, ty: VarType, private: bool, tried: bool },
}

fn dialog_id() -> Id { Id::new("dev-environments-dialog") }
fn dialog(ui: &Ui) -> Option<Dialog> { ui.ctx().data(|d| d.get_temp::<Dialog>(dialog_id())) }
fn set_dialog(ctx: &egui::Context, d: Option<Dialog>) {
    ctx.data_mut(|data| match d {
        Some(d) => data.insert_temp(dialog_id(), d),
        None => data.remove::<Dialog>(dialog_id()),
    });
}

// ------------------------------------------------------------------------------------------------ the pieces

/// A tooltip under (or, without room, above) `target`, centred on it, `width` wide at most: the original's below its
/// icons and buttons (« Rename », « Delete », « Clear Default Value », the Private ⓘ).
pub fn tip_below(ui: &Ui, id: Id, target: Rect, tip_text: &str, width: f32, gap: f32) {
    let hovered = ui.rect_contains_pointer(target) && ui.ctx().dragged_id().is_none();
    let since_id = id.with("tip-since");
    let now = ui.input(|i| i.time);
    if !hovered { ui.ctx().data_mut(|d| d.remove::<f64>(since_id)); return; }
    let since = ui.ctx().data_mut(|d| *d.get_temp_mut_or_insert_with(since_id, || now));
    if now - since < 0.5 { ui.ctx().request_repaint(); return; }
    let mut job = egui::text::LayoutJob::simple(tip_text.to_string(), body(kit::TIP), TEXT, width);
    for s in &mut job.sections { s.format.line_height = Some(16.0); }
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let size = vec2(galley.size().x + 16.0, galley.size().y + 10.0);
    let screen = ui.ctx().content_rect();
    let x = (target.center().x - size.x / 2.0).clamp(screen.left() + 4.0, screen.right() - size.x - 10.0);
    let mut y = target.bottom() + gap;
    if y + size.y > screen.bottom() - 4.0 { y = target.top() - gap - size.y; }
    let rect = Rect::from_min_size(pos2(x.round(), y.round()), size);
    let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, id.with("tip")));
    painter.add(egui::epaint::Shadow { offset: [0, 2], blur: 8, spread: 0, color: Color32::from_black_alpha(90) }.as_shape(rect, 4));
    painter.rect(rect, 4, PANEL, Stroke::new(1.0, kit::TIP_BORDER), StrokeKind::Inside);
    painter.galley(rect.min + vec2(8.0, 5.0), galley, TEXT);
}

/// The original's toast: at the bottom right of the window, 358 wide at least, its check and message at the left.
fn draw_toast(ctx: &egui::Context) {
    let id = Id::new("dev-environments-toast");
    let Some((message, since)) = ctx.data(|d| d.get_temp::<(String, f64)>(id)) else { return };
    let now = ctx.input(|i| i.time);
    if now - since > 4.0 { ctx.data_mut(|d| d.remove::<(String, f64)>(id)); return; }
    ctx.request_repaint();
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, id.with("layer")));
    let galley = painter.layout_no_wrap(message, body(kit::BODY), TEXT);
    let screen = ctx.content_rect();
    let size = vec2((galley.size().x + 56.0).max(359.0), 43.0);
    let rect = Rect::from_min_size(pos2(screen.right() - 16.0 - size.x, screen.bottom() - 87.0), size);
    painter.add(egui::epaint::Shadow { offset: [0, 4], blur: 12, spread: 0, color: Color32::from_black_alpha(90) }.as_shape(rect, 8));
    painter.rect(rect, 8, PANEL, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside);
    painter.text(pos2(rect.left() + 19.5, rect.center().y), Align2::CENTER_CENTER, crate::app::LUCIDE_CIRCLE_CHECK.to_string(), kit::lucide(15.0), crate::app::GREEN);
    painter.galley(pos2(rect.left() + 37.0, rect.center().y - galley.size().y / 2.0), galley, TEXT);
}
fn show_toast(ctx: &egui::Context, message: &str) {
    let now = ctx.input(|i| i.time);
    ctx.data_mut(|d| d.insert_temp(Id::new("dev-environments-toast"), (message.to_string(), now)));
}

/// A button with a « + » (« Add Environment », « Add Value »), outlined, `rect`; clicked.
fn plus_button(ui: &mut Ui, rect: Rect, label_text: &str, id: Id) -> bool {
    let resp = ui.interact(rect, id, Sense::click());
    let p = ui.painter();
    p.rect(rect, 6, if resp.hovered() { MENU_HIGHLIGHT } else { Color32::TRANSPARENT }, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside);
    let galley = p.layout_no_wrap(label_text.to_string(), body(kit::BODY), TEXT);
    let x = rect.left() + 17.0;
    p.text(pos2(x + 6.5, rect.center().y), Align2::CENTER_CENTER, LUCIDE_PLUS.to_string(), kit::lucide(13.0), TEXT);
    p.galley(pos2(x + 20.5, rect.center().y - galley.size().y / 2.0), galley, TEXT);
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp.clicked()
}

/// A dialog's button: filled (accent, or red for Delete) or outlined, 32 high, its label centred.
fn dialog_button(ui: &mut Ui, rect: Rect, label_text: &str, id: Id, fill: Option<Color32>) -> bool {
    let resp = ui.interact(rect, id, Sense::click());
    let p = ui.painter();
    match fill {
        Some(c) => { p.rect_filled(rect, 6, if resp.hovered() { c.gamma_multiply(0.9) } else { c }); }
        None => { p.rect(rect, 6, if resp.hovered() { MENU_HIGHLIGHT } else { Color32::TRANSPARENT }, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside); }
    }
    p.text(rect.center(), Align2::CENTER_CENTER, label_text, body(kit::BODY), if fill.is_some() { Color32::WHITE } else { TEXT });
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp.clicked()
}

/// A radio's circle: chosen, a thick accent ring; else a thin dark one.
fn radio(ui: &Ui, center: egui::Pos2, on: bool) {
    let p = ui.painter();
    if on {
        p.circle_stroke(center, 4.6, Stroke::new(3.8, ACCENT));
    } else {
        p.circle_stroke(center, 6.2, Stroke::new(1.3, RADIO_RING));
    }
}

/// A small icon button (pencil, trash, ×): its glyph muted, lit with its square when hovered; clicked.
fn glyph_button(ui: &mut Ui, center: egui::Pos2, glyph: char, size: f32, id: Id, tooltip: Option<&str>) -> bool {
    let rect = Rect::from_center_size(center, vec2(26.0, 26.0));
    let resp = ui.interact(rect, id, Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, 5, MENU_HIGHLIGHT);
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    ui.painter().text(center, Align2::CENTER_CENTER, glyph.to_string(), kit::lucide(size), if resp.hovered() { TEXT } else { MUTED });
    if let Some(t) = tooltip { tip_below(ui, id, rect, t, 283.0, 12.5); }
    resp.clicked()
}

/// A drop-down whose list opens under it (setup_kit::flow's select, its own size), for the Data Type of a value.
fn type_select(ui: &mut Ui, rect: Rect, id: Id, ty: VarType) -> Option<VarType> {
    let names: Vec<&str> = TYPES.iter().map(|(n, _)| *n).collect();
    let current = TYPES.iter().position(|(_, t)| *t == ty).unwrap_or(2);
    kit::select(ui, rect, id, current, &names).map(|i| TYPES[i].1)
}

// ------------------------------------------------------------------------------------------------ the page

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    kit::page(ui, "dev-environments", |ui, card, x| content(app, ui, card, x));
    dialogs(app.project.scope(), ui);
    draw_toast(ui.ctx());
}

fn content(app: &mut FlowApp, ui: &mut Ui, card: Rect, x: f32) {
    // The page's cards reach further right than the other pages' (to 1561 in a window 1600 wide). The rows sit where
    // the original has them, from the card's top: the subtitle's centre 67.5 down, the banner 93, the cards 151.5
    // and 304.5 (with no value).
    let right = card.right() - 28.0;
    let top = card.top();
    kit::header(ui, x, "Dev Environments", Some(DOCS), "");
    kit::text(ui, pos2(x, top + 66.5), Align2::LEFT_CENTER, SUBTITLE, body(kit::SUBTITLE), MUTED);
    space_to(ui, top + 93.0);
    banner(&app.project, ui, x);
    space_to(ui, top + 150.0);
    environments_card(app.project.scope(), ui, x, right);
    space_to(ui, top + 303.0);
    values_card(app.project.scope(), ui, x, right);
    kit::space(ui, 24.0);
}

/// Moves the page's cursor down to `y`.
fn space_to(ui: &mut Ui, y: f32) {
    let d = y - ui.cursor().min.y;
    if d > 0.0 { kit::space(ui, d); }
}

/// The plan line of the original (« Your project has used 1 of 2 Development Environments. Upgrade »): FullApp has no
/// plan and no limit, so the same banner says how many environments the project has.
fn banner(p: &Project, ui: &mut Ui, x: f32) {
    let n = environments(p).len();
    let message = format!("Your project has {n} Development Environment{}.", if n == 1 { "" } else { "s" });
    let galley = ui.painter().layout_no_wrap(message, body(kit::BODY), TEXT);
    let r = kit::row(ui, 41.0);
    let rect = Rect::from_min_size(pos2(x, r.top()), vec2(galley.size().x + 66.0, 41.0));
    ui.painter().rect(rect, 6, BANNER_FILL, Stroke::new(1.0, BANNER_EDGE), StrokeKind::Inside);
    kit::text(ui, pos2(x + 21.0, rect.center().y), Align2::CENTER_CENTER, &LUCIDE_INFO.to_string(), kit::lucide(14.0), Color32::from_rgb(0x80, 0x74, 0xF9));
    ui.painter().galley(pos2(x + 39.0, rect.center().y - galley.size().y / 2.0), galley, TEXT);
}

/// A card's title and its help under it, from the card's top.
fn card_head(ui: &Ui, x: f32, top: f32, title: &str, help: &str) -> Rect {
    let t = kit::text(ui, pos2(x + 17.0, top + 32.5), Align2::LEFT_CENTER, title, bold(14.9), TEXT);
    kit::text(ui, pos2(x + 17.0, top + 62.0), Align2::LEFT_CENTER, help, body(kit::BODY), MUTED);
    t
}

fn environments_card(p: &mut Project, ui: &mut Ui, x: f32, right: f32) {
    let names = environments(p);
    let current = active(p);
    let rect = kit::card(ui, x, right, 137.0);
    let top = rect.top();
    card_head(ui, x, top, "Environments", ENVIRONMENTS_HELP);
    let button = Rect::from_min_max(pos2(right - 177.0, top + 16.5), pos2(right - 17.0, top + 48.5));
    if plus_button(ui, button, "Add Environment", Id::new("dev-env-add")) {
        set_dialog(ui.ctx(), Some(Dialog::Add { name: String::new(), tried: false }));
    }
    // One card per environment, 240 wide, 8 apart.
    for (i, name) in names.iter().enumerate() {
        let r = Rect::from_min_size(pos2(x + 17.0 + i as f32 * 248.0, top + 84.0), vec2(240.0, 36.0));
        let chosen = *name == current;
        let id = Id::new(("dev-env-card", name.as_str()));
        let resp = ui.interact(r, id, Sense::click());
        let painter = ui.painter();
        painter.rect(r, 6, if resp.hovered() && !chosen { MENU_HIGHLIGHT } else { Color32::TRANSPARENT },
            Stroke::new(1.0, if chosen { ACCENT } else { FIELD_BORDER }), StrokeKind::Inside);
        radio(ui, pos2(r.left() + 20.0, r.center().y), chosen);
        kit::text(ui, pos2(r.left() + 35.0, r.center().y), Align2::LEFT_CENTER, name, body(kit::BODY), TEXT);
        let mut on_icon = false;
        if name != "Production" {
            let pencil = pos2(r.right() - 53.5, r.center().y);
            let trash = pos2(r.right() - 21.0, r.center().y);
            on_icon = ui.rect_contains_pointer(Rect::from_center_size(pencil, vec2(26.0, 26.0))) || ui.rect_contains_pointer(Rect::from_center_size(trash, vec2(26.0, 26.0)));
            if glyph_button(ui, pencil, crate::app::LUCIDE_PENCIL, 13.0, id.with("rename"), Some("Rename")) {
                set_dialog(ui.ctx(), Some(Dialog::Rename { old: name.clone(), name: name.clone(), tried: false }));
            }
            if glyph_button(ui, trash, crate::app::LUCIDE_TRASH, 13.0, id.with("delete"), Some("Delete")) {
                set_dialog(ui.ctx(), Some(Dialog::Delete { name: name.clone() }));
            }
        }
        if resp.hovered() && !on_icon { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        if resp.clicked() && !on_icon && !chosen { p.current_env = name.clone(); }
    }
}

fn values_card(p: &mut Project, ui: &mut Ui, x: f32, right: f32) {
    let env = active(p);
    let top = ui.cursor().min.y;
    let rows = p.env_values.len();
    // Each row 32 high (more with a message under its name), 12 apart.
    let errors: Vec<Option<String>> = (0..rows).map(|i| row_name_error(ui, p, i)).collect();
    let rows_h: f32 = errors.iter().map(|e| if e.is_some() { 54.0 } else { 32.0 }).sum::<f32>() + 12.0 * rows.saturating_sub(1) as f32;
    let h = if rows == 0 { 136.0 } else { 118.0 + rows_h + 25.0 };
    let rect = kit::card(ui, x, right, h);
    let t = card_head(ui, x, top, "Environment Values", VALUES_HELP);
    kit::badge(ui, t.right() + 9.0, top + 32.5, &env, body(12.2), BADGE_FILL, MUTED, 20.0, 8.0);
    let button = Rect::from_min_max(pos2(right - 134.0, top + 16.5), pos2(right - 17.0, top + 48.5));
    if plus_button(ui, button, "Add Value", Id::new("dev-env-add-value")) {
        set_dialog(ui.ctx(), Some(Dialog::AddValue { name: String::new(), ty: VarType::String, private: false, tried: false }));
    }
    if rows == 0 {
        kit::text(ui, pos2(x + 17.0, top + 101.0), Align2::LEFT_CENTER, NO_VALUES, body(kit::BODY), MUTED);
        return;
    }
    let cols = Columns::new(x + 17.0, right - 17.0);
    let hy = top + 92.5;
    for (label, cx) in [("Name", cols.name), ("Data Type", cols.ty), ("Value", cols.value), ("Private", cols.private)] {
        let l = kit::text(ui, pos2(cx, hy), Align2::LEFT_CENTER, label, kit::semibold(12.4), MUTED);
        if label == "Private" {
            let r = kit::text(ui, pos2(l.right() + 11.5, hy), Align2::CENTER_CENTER, &LUCIDE_INFO.to_string(), kit::lucide(12.5), MUTED);
            tip_below(ui, Id::new("dev-env-private-column"), r.expand(3.0), TIP_PRIVATE, 283.0, 4.0);
        }
    }
    ui.painter().hline(cols.name..=right - 17.0, top + 109.0, Stroke::new(1.0, RULE));
    let mut y = top + 118.0;
    let mut remove = None;
    for (i, error) in errors.into_iter().enumerate() {
        let h = if error.is_some() { 54.0 } else { 32.0 };
        if value_row(p, ui, i, &env, &cols, y, error) { remove = Some(i); }
        y += h + 12.0;
    }
    if let Some(i) = remove { p.env_values.remove(i); }
    let _ = rect;
}

/// The table's columns: Name 260 wide, Data Type 195, Value to 117 short of the right edge, Private, the trash.
struct Columns { name: f32, ty: f32, value: f32, value_right: f32, private: f32, trash: f32 }
impl Columns {
    fn new(left: f32, right: f32) -> Self {
        Columns { name: left, ty: left + 273.0, value: left + 481.0, value_right: right - 117.0, private: right - 104.0, trash: right - 16.0 }
    }
}

/// The message under a row's name while its draft (the field focused) can't be a name.
fn row_name_error(ui: &Ui, p: &Project, i: usize) -> Option<String> {
    let id = Id::new(("dev-env-value-name", i));
    let draft = ui.ctx().data(|d| d.get_temp::<String>(id.with("draft")))?;
    if draft == p.env_values[i].name { return None; }
    value_name_error(p, &draft, Some(i))
}

/// One value: its name (kept while it is a valid name, the last valid one back when left), its type, its value in
/// the active environment (a switch for a Boolean), whether it is private, its trash. True: delete it.
fn value_row(p: &mut Project, ui: &mut Ui, i: usize, env: &str, cols: &Columns, top: f32, error: Option<String>) -> bool {
    let h = if error.is_some() { 54.0 } else { 32.0 };
    let cy = if error.is_some() { top + 27.0 } else { top + 16.0 };
    // The name.
    let id = Id::new(("dev-env-value-name", i));
    let name = p.env_values[i].name.clone();
    let field = Rect::from_min_size(pos2(cols.name, top), vec2(260.0, FIELD));
    let e = kit::edit(ui, field, id, &name, "Name", value_name_char, if error.is_some() { Border::Error } else { Border::Normal });
    if e.changed && value_name_error(p, &e.text, Some(i)).is_none() { p.env_values[i].name = e.text.clone(); }
    if let Some(error) = &error {
        kit::text(ui, pos2(cols.name + 10.0, top + 47.5), Align2::LEFT_CENTER, error, body(NOTE), ERROR_TEXT);
    }
    // The type.
    let ty = p.env_values[i].ty;
    let tr = Rect::from_min_size(pos2(cols.ty, cy - 16.0), vec2(195.0, FIELD));
    if let Some(t) = type_select(ui, tr, Id::new(("dev-env-value-type", i)), ty) { p.env_values[i].ty = t; }
    // The value in the active environment.
    let value = value_in(p, i, env);
    if ty == VarType::Boolean {
        if let Some(v) = kit::switch_at(ui, cols.value, cy, Id::new(("dev-env-value-bool", i, env)), value == "true") {
            set_value(p, i, env, &v.to_string());
        }
        if !value.is_empty() && glyph_button(ui, pos2(cols.value + 51.5, cy), crate::app::LUCIDE_X, 12.0, Id::new(("dev-env-value-clear", i, env)), Some("Clear Default Value")) {
            set_value(p, i, env, "");
        }
    } else {
        let vr = Rect::from_min_max(pos2(cols.value, cy - 16.0), pos2(cols.value_right, cy + 16.0));
        let vid = Id::new(("dev-env-value", i, env));
        // The field takes the whole cell, the × inside it at the right.
        let e = kit::edit(ui, vr, vid, &value, "", value_char(ty), Border::Normal);
        if e.changed { set_value(p, i, env, &e.text); }
        if glyph_button(ui, pos2(vr.right() - 17.0, cy), crate::app::LUCIDE_X, 13.5, Id::new(("dev-env-value-clear", i, env)), Some("Clear Default Value")) {
            set_value(p, i, env, "");
            ui.ctx().data_mut(|d| d.remove::<String>(vid.with("draft")));
        }
    }
    // Private, then the trash (the original's trash did nothing: FullApp's deletes the value).
    if let Some(v) = kit::switch_at(ui, cols.private, cy, Id::new(("dev-env-value-private", i)), p.env_values[i].private) {
        p.env_values[i].private = v;
    }
    let _ = h;
    glyph_button(ui, pos2(cols.trash, cy), crate::app::LUCIDE_TRASH, 13.0, Id::new(("dev-env-value-delete", i)), None)
}

// ------------------------------------------------------------------------------------------------ the dialogs drawn

/// The open dialog, centred in the window over the darkened editor.
fn dialogs(p: &mut Project, ui: &mut Ui) {
    let Some(d) = dialog(ui) else { return };
    let ctx = ui.ctx().clone();
    let screen = ctx.content_rect();
    // The scrim, under the dialog, takes the clicks around it: one closes the dialog, as the original's barrier.
    let barrier = egui::Area::new(Id::new("dev-env-scrim")).order(egui::Order::Middle).fixed_pos(screen.min).show(&ctx, |ui| {
        let (r, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
        ui.painter().rect_filled(r, 0, SCRIM);
        resp.clicked()
    }).inner;
    let (width, height) = dialog_size(p, &d, &ctx);
    let rect = Rect::from_center_size(screen.center(), vec2(width, height));
    let mut next = Some(d.clone());
    egui::Area::new(Id::new("dev-env-dialog-area")).order(egui::Order::Foreground).fixed_pos(rect.min).show(&ctx, |ui| {
        ui.set_min_size(rect.size());
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        ui.painter().rect(rect, 12, PANEL, Stroke::new(1.0, CARD_BORDER), StrokeKind::Inside);
        next = dialog_body(p, ui, rect, d);
    });
    if ctx.input(|i| i.key_pressed(Key::Escape)) || barrier { next = None; }
    if next.is_none() {
        for id in [Id::new(("dev-env-name-field", false)), Id::new(("dev-env-name-field", true)), Id::new("dev-env-new-value-name")] { forget_focus(&ctx, id); }
    }
    set_dialog(&ctx, next);
}

/// The dialog's size: 400 wide (440 for a value), as high as what it shows.
fn dialog_size(p: &Project, d: &Dialog, ctx: &egui::Context) -> (f32, f32) {
    match d {
        Dialog::Add { name, tried } | Dialog::Rename { name, tried, .. } => {
            let except = if let Dialog::Rename { old, .. } = d { Some(old.as_str()) } else { None };
            let error = *tried && env_name_error(p, name, except).is_some();
            (400.0, if error { 210.0 } else { 189.0 })
        }
        Dialog::Delete { .. } => (400.0, 121.0),
        Dialog::AddValue { name, tried, .. } => {
            let draft = ctx.data(|data| data.get_temp::<String>(Id::new("dev-env-new-value-name").with("draft"))).unwrap_or_else(|| name.clone());
            let lines = ctx.fonts_mut(|f| f.layout(draft.clone(), body(kit::BODY), TEXT, 370.0)).rows.len().max(1);
            let extra = 16.0 * (lines as f32 - 1.0);
            let error = value_error_shown(p, &draft, *tried);
            let error_h = match &error { Some(e) => 11.0 + 16.0 * ctx.fonts_mut(|f| f.layout(e.clone(), body(NOTE), TEXT, 370.0)).rows.len() as f32, None => 0.0 };
            (440.0, 306.0 + extra + error_h)
        }
    }
}

/// The message under a new value's name: as it is typed, but « cannot be empty » only once Create was pressed.
fn value_error_shown(p: &Project, name: &str, tried: bool) -> Option<String> {
    let e = value_name_error(p, name, None)?;
    if name.is_empty() && !tried { None } else { Some(e) }
}

/// The dialog's field takes the focus when the dialog opens (asked until it has it once).
fn focus_once(ui: &Ui, id: Id) {
    if !ui.ctx().data(|d| d.get_temp::<bool>(id.with("focus-asked")).unwrap_or(false)) {
        ui.ctx().memory_mut(|m| m.request_focus(id));
    }
}
fn focused_once(ui: &Ui, id: Id, focused: bool) {
    if focused { ui.ctx().data_mut(|d| d.insert_temp(id.with("focus-asked"), true)); }
}
fn forget_focus(ctx: &egui::Context, id: Id) {
    ctx.data_mut(|d| { d.remove::<bool>(id.with("focus-asked")); d.remove::<String>(id.with("draft")); });
}

fn dialog_body(p: &mut Project, ui: &mut Ui, rect: Rect, d: Dialog) -> Option<Dialog> {
    let x = rect.left() + 25.0;
    let w = rect.width() - 50.0;
    let enter = ui.input(|i| i.key_pressed(Key::Enter));
    let renaming = if let Dialog::Rename { old, .. } = &d { Some(old.clone()) } else { None };
    match d {
        Dialog::Add { mut name, mut tried } | Dialog::Rename { mut name, mut tried, .. } => {
            let title = if renaming.is_some() { "Rename Environment" } else { "Add Environment" };
            let error = env_name_error(p, &name, renaming.as_deref()).filter(|_| tried);
            let top = rect.top();
            kit::text(ui, pos2(x, top + 34.5), Align2::LEFT_CENTER, title, bold(14.0), TEXT);
            kit::text(ui, pos2(x, top + 63.5), Align2::LEFT_CENTER, "Name", body(12.2), TEXT);
            let field = Rect::from_min_size(pos2(x, top + 76.0), vec2(w, FIELD));
            let id = Id::new(("dev-env-name-field", renaming.is_some()));
            focus_once(ui, id);
            let e = kit::edit(ui, field, id, &name, "e.g. Staging", env_name_char, if error.is_some() { Border::Error } else { Border::Normal });
            focused_once(ui, id, e.focused);
            if e.changed { name = e.text.clone(); }
            if let Some(error) = error {
                kit::text(ui, pos2(x + 10.0, field.bottom() + 16.5), Align2::LEFT_CENTER, error, body(NOTE), ERROR_TEXT);
            }
            let by = rect.bottom() - 25.0 - 32.0;
            let (primary_w, label) = if renaming.is_some() { (62.0, "Save") } else { (73.0, "Create") };
            let primary = Rect::from_min_size(pos2(rect.right() - 25.0 - primary_w, by), vec2(primary_w, 32.0));
            let cancel = Rect::from_min_size(pos2(primary.left() - 8.0 - 76.0, by), vec2(76.0, 32.0));
            let close = |ctx: &egui::Context| forget_focus(ctx, id);
            if dialog_button(ui, cancel, "Cancel", id.with("cancel"), None) { close(ui.ctx()); return None; }
            if dialog_button(ui, primary, label, id.with("ok"), Some(ACCENT)) || enter {
                tried = true;
                let done = match &renaming {
                    Some(old) => rename_environment(p, old, &name),
                    None => add_environment(p, &name),
                };
                if done.is_ok() { close(ui.ctx()); return None; }
            }
            Some(match renaming { Some(old) => Dialog::Rename { old, name, tried }, None => Dialog::Add { name, tried } })
        }
        Dialog::Delete { name } => {
            let top = rect.top();
            kit::text(ui, pos2(x, top + 34.5), Align2::LEFT_CENTER, DELETE_QUESTION, bold(14.0), TEXT);
            let by = rect.bottom() - 25.0 - 32.0;
            let delete = Rect::from_min_size(pos2(rect.right() - 25.0 - 72.0, by), vec2(72.0, 32.0));
            let cancel = Rect::from_min_size(pos2(delete.left() - 8.0 - 76.0, by), vec2(76.0, 32.0));
            if dialog_button(ui, cancel, "Cancel", Id::new("dev-env-delete-cancel"), None) { return None; }
            if dialog_button(ui, delete, "Delete", Id::new("dev-env-delete-ok"), Some(DELETE_FILL)) || enter {
                delete_environment(p, &name);
                show_toast(ui.ctx(), DELETED);
                return None;
            }
            Some(Dialog::Delete { name })
        }
        Dialog::AddValue { mut name, mut ty, mut private, mut tried } => {
            let top = rect.top();
            let id = Id::new("dev-env-new-value-name");
            kit::text(ui, pos2(x, top + 34.5), Align2::LEFT_CENTER, "Add Environment Value", bold(14.0), TEXT);
            kit::text(ui, pos2(x, top + 64.0), Align2::LEFT_CENTER, "Name", body(12.2), TEXT);
            let draft = kit::draft(ui, id, &name);
            let error = value_error_shown(p, &draft, tried);
            let fh = kit::edit_height(ui, &draft, w).max(FIELD);
            let field = Rect::from_min_size(pos2(x, top + 76.0), vec2(w, fh));
            focus_once(ui, id);
            let e = kit::edit_with(ui, field, id, &name, "e.g. apiBaseUrl", value_name_char, if error.is_some() { Border::Error } else { Border::Normal }, fh > FIELD);
            focused_once(ui, id, e.focused);
            if e.changed { name = e.text.clone(); }
            let mut y = field.bottom();
            if let Some(error) = &error {
                let r = kit::paragraph(ui, pos2(x + 10.0, y + 9.0), error, body(NOTE), ERROR_TEXT, w - 20.0, 16.0);
                y = r.bottom() + 2.0;
            }
            kit::text(ui, pos2(x, y + 24.5), Align2::LEFT_CENTER, "Data Type", body(12.2), TEXT);
            if let Some(t) = type_select(ui, Rect::from_min_size(pos2(x, y + 37.0), vec2(w, FIELD)), Id::new("dev-env-new-value-type"), ty) { ty = t; }
            let sy = y + 101.0;
            if let Some(v) = kit::switch_at(ui, x, sy, Id::new("dev-env-new-value-private"), private) { private = v; }
            let l = kit::text(ui, pos2(x + 38.0, sy), Align2::LEFT_CENTER, "Private", body(kit::BODY), TEXT);
            if ui.interact(l.expand(3.0), Id::new("dev-env-new-value-private-label"), Sense::click()).clicked() { private = !private; }
            let info = kit::text(ui, pos2(l.right() + 11.5, sy), Align2::CENTER_CENTER, &LUCIDE_INFO.to_string(), kit::lucide(12.5), TEXT);
            tip_below(ui, Id::new("dev-env-new-value-private-tip"), info.expand(3.0), TIP_PRIVATE, 283.0, 4.0);
            let by = rect.bottom() - 25.0 - 32.0;
            let create = Rect::from_min_size(pos2(rect.right() - 25.0 - 73.0, by), vec2(73.0, 32.0));
            let cancel = Rect::from_min_size(pos2(create.left() - 8.0 - 76.0, by), vec2(76.0, 32.0));
            if dialog_button(ui, cancel, "Cancel", id.with("cancel"), None) { forget_focus(ui.ctx(), id); return None; }
            if dialog_button(ui, create, "Create", id.with("ok"), Some(ACCENT)) || (enter && !e.focused) {
                tried = true;
                if add_value(p, &name, ty, private).is_ok() { forget_focus(ui.ctx(), id); return None; }
            }
            Some(Dialog::AddValue { name, ty, private, tried })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reload(p: &Project) -> Project {
        crate::model::project_from_json(&crate::model::project_to_json(p)).unwrap()
    }

    #[test]
    fn environments_are_added_renamed_and_deleted_and_read_back() {
        let mut p = crate::model::Project::blank("mytesta");
        assert_eq!(environments(&p), ["Production"]);
        assert_eq!(active(&p), "Production");
        add_environment(&mut p, "Staging").unwrap();
        // The new environment is the active one, saved and read back.
        let p2 = reload(&p);
        assert_eq!(environments(&p2), ["Production", "Staging"]);
        assert_eq!(active(&p2), "Staging");
        rename_environment(&mut p, "Staging", "Preview").unwrap();
        assert_eq!(environments(&reload(&p)), ["Production", "Preview"]);
        assert_eq!(active(&p), "Preview");
        p.current_env = "Production".into();
        delete_environment(&mut p, "Preview");
        assert_eq!(environments(&reload(&p)), ["Production"]);
        // No limit: a third and fourth environment.
        for n in ["Staging", "Qa", "Beta"] { add_environment(&mut p, n).unwrap(); }
        assert_eq!(environments(&p).len(), 4);
        delete_environment(&mut p, "Production");
        assert!(environments(&p).contains(&"Production".to_string()));
    }

    #[test]
    fn environment_names_are_checked_like_the_original_and_case_blind() {
        let mut p = crate::model::Project::blank("mytesta");
        assert_eq!(env_name_error(&p, "", None), Some(NAME_EMPTY));
        assert_eq!(env_name_error(&p, "Production", None), Some(NAME_USED));
        // The original let « production » in: FullApp doesn't.
        assert_eq!(env_name_error(&p, "production", None), Some(NAME_USED));
        assert_eq!(env_name_error(&p, &"Staging".repeat(7), None), Some(NAME_LONG));
        assert_eq!(env_name_error(&p, "Staging", None), None);
        let typed: String = "Env 2_b-c!".chars().filter(|c| env_name_char(*c)).collect();
        assert_eq!(typed, "Envbc");
        add_environment(&mut p, "Staging").unwrap();
        assert_eq!(add_environment(&mut p, "STAGING"), Err(NAME_USED));
        assert_eq!(rename_environment(&mut p, "Staging", ""), Err(NAME_EMPTY));
        assert_eq!(rename_environment(&mut p, "Staging", "Production"), Err(NAME_USED));
        assert_eq!(rename_environment(&mut p, "Staging", "staging"), Ok(()));
        assert_eq!(environments(&p), ["Production", "staging"]);
    }

    #[test]
    fn values_are_kept_per_environment_and_read_back() {
        let mut p = crate::model::Project::blank("mytesta");
        add_environment(&mut p, "Staging").unwrap();
        add_value(&mut p, "apiBaseUrl", VarType::String, true).unwrap();
        set_value(&mut p, 0, "Staging", "https://staging.example.com");
        set_value(&mut p, 0, "Production", "https://example.com");
        let p2 = reload(&p);
        assert_eq!(value_in(&p2, 0, "Staging"), "https://staging.example.com");
        assert_eq!(value_in(&p2, 0, "Production"), "https://example.com");
        assert!(p2.env_values[0].private);
        // Renaming the environment keeps its values; deleting it keeps the others'.
        rename_environment(&mut p, "Staging", "Preview").unwrap();
        assert_eq!(value_in(&p, 0, "Preview"), "https://staging.example.com");
        delete_environment(&mut p, "Preview");
        assert_eq!(value_in(&p, 0, "Production"), "https://example.com");
        // A Development column of an older project, renamed, moves its values.
        let mut old = crate::model::Project::blank("old");
        old.env_values.push(EnvValue { name: "flag".into(), ty: VarType::Boolean, private: false, values: vec!["true".into(), "false".into()] });
        assert_eq!(environments(&old), ["Production", "Development"]);
        rename_environment(&mut old, "Development", "Staging").unwrap();
        assert_eq!(environments(&old), ["Production", "Staging"]);
        assert_eq!(value_in(&old, 0, "Staging"), "false");
        assert_eq!(old.env_values[0].values[1], "");
    }

    #[test]
    fn value_names_are_checked_with_whole_messages_and_a_limit() {
        let mut p = crate::model::Project::blank("mytesta");
        assert_eq!(value_name_error(&p, "", None).as_deref(), Some(VALUE_NAME_EMPTY));
        let typed: String = "1 bad name!".chars().filter(|c| value_name_char(*c)).collect();
        assert_eq!(typed, "1badname");
        assert_eq!(value_name_error(&p, &typed, None).as_deref(), Some(VALUE_NAME_DIGIT));
        assert_eq!(value_name_error(&p, "class", None).as_deref(), Some("Cannot use \"class\" as it is a reserved keyword in Dart or already used by an existing library."));
        assert_eq!(value_name_error(&p, &"a".repeat(120), None).as_deref(), Some(VALUE_NAME_LONG));
        add_value(&mut p, "apiBaseUrl", VarType::String, false).unwrap();
        assert!(value_name_error(&p, "apiBaseUrl", None).unwrap().contains("already in use"));
        assert_eq!(value_name_error(&p, "apiBaseUrl", Some(0)), None);
        // An Integer takes digits and a minus.
        let f = value_char(VarType::Integer);
        assert_eq!("abc-1".chars().filter(|c| f(*c)).collect::<String>(), "-1");
    }

    #[test]
    fn an_empty_value_is_an_issue_in_each_environment() {
        let mut p = crate::model::Project::blank("mytesta");
        add_environment(&mut p, "Staging").unwrap();
        add_value(&mut p, "apiBaseUrl", VarType::String, false).unwrap();
        assert_eq!(missing_values(&p), [("apiBaseUrl".to_string(), "Production".to_string())]);
        set_value(&mut p, 0, "Production", "https://example.com");
        assert_eq!(missing_values(&p), [("apiBaseUrl".to_string(), "Staging".to_string())]);
        set_value(&mut p, 0, "Production", "");
        set_value(&mut p, 0, "Staging", "https://staging.example.com");
        let issues = crate::app::FlowApp::project_issues(&p);
        assert!(issues.iter().any(|(s, m, _)| *s == 2 && m == &missing_value_message("apiBaseUrl", "Production")), "{issues:?}");
        set_value(&mut p, 0, "Production", "https://example.com");
        assert!(missing_values(&p).is_empty());
    }

    /// The project of the export check: two environments (Staging active), a public String used as the API's base
    /// URL, a private String and a Boolean; FULLAPP_ENV_FIXTURE=<file> writes it.
    fn fixture() -> Project {
        let mut p = crate::model::project_from_template("Blank", "envtest");
        add_environment(&mut p, "Staging").unwrap();
        add_value(&mut p, "apiBaseUrl", VarType::String, false).unwrap();
        add_value(&mut p, "apiSecret", VarType::String, true).unwrap();
        add_value(&mut p, "debugBanner", VarType::Boolean, false).unwrap();
        add_value(&mut p, "pageSize", VarType::Integer, false).unwrap();
        for (i, prod, staging) in [(0, "https://api.example.com", "https://staging.example.com"), (1, "prod-secret", "staging-secret"), (2, "false", "true"), (3, "20", "-1")] {
            set_value(&mut p, i, "Production", prod);
            set_value(&mut p, i, "Staging", staging);
        }
        p.api_groups.push(crate::schema::ApiGroup { name: "Main".into(), base_url: "{{env.apiBaseUrl}}".into(), headers: vec![] });
        p.data_types.push(crate::model::DataType { name: "User".into(), fields: vec![crate::model::Variable::new("name", VarType::String, "")], folder: String::new() });
        p.api_calls.push(crate::schema::ApiCall { name: "GetUser".into(), group: "Main".into(), url: "/user".into(), response_data_type: "User".into(), ..Default::default() });
        p.current_env = "Staging".into();
        p
    }

    #[test]
    fn the_export_takes_the_active_environment_and_leaves_private_values_out() {
        let p = reload(&fixture());
        if let Ok(path) = std::env::var("FULLAPP_ENV_FIXTURE") { std::fs::write(path, crate::model::project_to_json(&p)).unwrap(); }
        assert!(missing_values(&p).is_empty());
        let env = crate::schema::env_file(&p).unwrap().text;
        assert!(env.contains("currentEnvironment = 'Staging'"), "{env}");
        assert!(env.contains("'https://staging.example.com'") && !env.contains("https://api.example.com"), "{env}");
        assert!(!env.contains("secret"), "a private value stays out of the app: {env}");
        assert!(env.contains("final bool debugBanner = true;") && env.contains("final int pageSize = -1;"), "{env}");
        let api = crate::schema::api_file(&p).unwrap().text;
        assert!(api.contains("${EnvironmentValues().apiBaseUrl}/user"), "{api}");
        assert!(api.contains("import '/environment_values.dart';") && api.contains("import '/backend/schema/structs/user_struct.dart';"), "{api}");
        assert!(api.contains("static UserStruct? dataType(dynamic response)"), "{api}");
        // Production chosen: its values.
        let mut prod = p.clone();
        prod.current_env = "Production".into();
        assert!(crate::schema::env_file(&prod).unwrap().text.contains("'https://api.example.com'"));
        // The editor's API test reads the active environment's value.
        assert_eq!(crate::schema::env_text(&p, "{{env.apiBaseUrl}}/user"), "https://staging.example.com/user");
    }

}
