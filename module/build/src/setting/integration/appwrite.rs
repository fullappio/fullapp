pub use fullapp_build_core::setting::integration::appwrite::*;
use crate::studio::FlowApp;
use crate::core::model::Project;
use crate::core::project_setting::appwrite;
use crate::setting::app_setting::admin_access::{self, Slot};
use crate::setting::control::labeled_field;
use crate::setting::integration::admin::Kind;
use fullapp_ui::control::{self as kit, icon, regular, space, FieldOptions, BODY};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use egui::{pos2, vec2, Id, Rect, Ui};
use std::sync::{Arc, Mutex};

type Job = Arc<Mutex<Option<Result<Discovery, String>>>>;

/// The connection read in the background: as soon as the endpoint, the project ID and the API key are there, FullApp
/// checks them and reads every database with its collections and every bucket, then imports the collections of the
/// chosen database. A new endpoint, project or key reads again; « Reimport the schema » too.
#[derive(Clone, Default)]
struct View {
    job: Option<(u64, Job)>,
    found: Option<(u64, Discovery)>,
    error: Option<(u64, String)>,
    note: Option<(String, bool)>,
}

const VIEW: &str = "appwrite-connection-view";

fn connection_stamp(p: &Project, key: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (endpoint(p), project_id(p), key).hash(&mut h);
    h.finish()
}

fn applied_note(applied: &Applied, database: &str) -> (String, bool) {
    let mut s = t!("build-setting-appwrite-imported", count = applied.count, database = database);
    if !applied.removed.is_empty() { s.push(' '); s.push_str(&t!("build-setting-appwrite-removed", names = applied.removed.join(", "))); }
    if !applied.skipped.is_empty() { s.push(' '); s.push_str(&t!("build-setting-appwrite-skipped", names = applied.skipped.join(", "))); }
    (s, !applied.skipped.is_empty())
}

/// Runs the connection check when it is due and applies what it read. Returns the key, if any.
fn connect(p: &mut Project, ctx: &egui::Context, view: &mut View) -> Option<String> {
    let key = admin_access::load(p, Slot::AppwriteApiKey);
    let Some(key) = key.filter(|_| missing(p, true).is_none()) else { return admin_access::load(p, Slot::AppwriteApiKey) };
    let stamp = connection_stamp(p, &key);
    if let Some((for_stamp, job)) = view.job.clone() {
        let done = job.lock().ok().and_then(|mut j| j.take());
        match done {
            Some(Ok(found)) => {
                view.job = None;
                view.error = None;
                view.note = match apply_discovery(p, &found) {
                    Ok(Some(applied)) => Some(applied_note(&applied, &database_id(p))),
                    Ok(None) => None,
                    Err(e) => Some((e, true)),
                };
                view.found = Some((for_stamp, found));
                crate::editor::data::backend::refresh();
            }
            Some(Err(e)) => { view.job = None; view.found = None; view.error = Some((for_stamp, e)); }
            None => ctx.request_repaint_after(std::time::Duration::from_millis(120)),
        }
    }
    let due = view.job.is_none() && view.found.as_ref().is_none_or(|f| f.0 != stamp) && view.error.as_ref().is_none_or(|e| e.0 != stamp);
    if due {
        let job: Job = Arc::default();
        let (slot, c) = (job.clone(), ctx.clone());
        let (url, project, k) = (endpoint(p), project_id(p), key.clone());
        std::thread::spawn(move || {
            let result = discover(&url, &project, &k);
            if let Ok(mut j) = slot.lock() { *j = Some(result); }
            c.request_repaint();
        });
        view.job = Some((stamp, job));
        view.note = None;
    }
    Some(key)
}

fn status_line(ui: &mut Ui, x: f32, width: f32, text: &str, state: Role) {
    let h = kit::paragraph_height(ui, text, regular(BODY), width - 22.0, 18.0).max(18.0);
    let r = kit::row(ui, h + 4.0);
    let g = match state { Role::SuccessMuted => icon::CIRCLE_CHECK, Role::FormTextMuted => icon::LOADER, _ => icon::TRIANGLE_ALERT };
    kit::glyph(ui, pos2(x + 7.0, r.top() + 11.0), g, 13.0, color(ui, state));
    kit::paragraph(ui, pos2(x + 22.0, r.top() + 2.0), text, regular(BODY), color(ui, if state == Role::SuccessMuted { Role::FormText } else { state }), width - 22.0, 18.0);
}

fn connection_card(p: &mut Project, ui: &mut Ui, x: f32, right: f32, view: &mut View, compact: bool) -> bool {
    let ctx = ui.ctx().clone();
    let key = connect(p, &ctx, view);
    let left = x + 24.0;
    let width = right - 24.0 - left;
    let half = (width - 16.0) / 2.0;
    let help = (!compact).then(|| t!("build-setting-appwrite-connection-help"));
    let mut open_backend = false;
    kit::fold_card(ui, Id::new("appwrite-connection"), x, right, &t!("build-setting-appwrite-connection"), help.as_deref(), |ui, top| {
        let field_top = if compact { top + 58.0 } else { top + 89.5 };
        let (tip_endpoint, tip_project) = (t!("build-setting-appwrite-tip-endpoint"), t!("build-setting-appwrite-tip-project"));
        labeled_field(p, ui, left, field_top, field_top + 12.5, half, &appwrite::ENDPOINT, &t!("build-setting-appwrite-endpoint"), Some(tip_endpoint.as_str()), true, FieldOptions { clear: true, ..Default::default() });
        labeled_field(p, ui, left + half + 16.0, field_top, field_top + 12.5, half, &appwrite::PROJECT_ID, &t!("build-setting-appwrite-project-id"), Some(tip_project.as_str()), true, FieldOptions { clear: true, ..Default::default() });
        kit::goto(ui, field_top + 52.5);
        admin_access::fields(ui, p, left, width, Kind::Appwrite);
        kit::space(ui, 14.0);
        let running = view.job.is_some();
        let stamp = key.as_deref().map(|k| connection_stamp(p, k));
        let ready = missing(p, key.is_some()).is_none();
        if let Some(code) = missing(p, key.is_some()) {
            let text = match code {
                "endpoint" => t!("build-setting-appwrite-missing-endpoint"),
                "endpoint-url" => t!("build-setting-appwrite-missing-endpoint-url"),
                "project" => t!("build-setting-appwrite-missing-project"),
                _ => t!("build-setting-appwrite-missing-key"),
            };
            status_line(ui, left, width, &text, Role::Warning);
        } else if running {
            status_line(ui, left, width, &t!("build-setting-appwrite-connecting"), Role::FormTextMuted);
        } else if let Some((_, e)) = view.error.as_ref().filter(|e| Some(e.0) == stamp) {
            status_line(ui, left, width, &t!("build-setting-appwrite-failed", error = e.as_str()), Role::ErrorText);
        } else if let Some((_, found)) = view.found.clone().filter(|f| Some(f.0) == stamp) {
            let chosen = databases(p).into_iter().find(|(id, _)| appwrite::DATABASE_ID.raw(p).is_some_and(|d| d == id));
            match chosen {
                Some((_, name)) => status_line(ui, left, width, &t!("build-setting-appwrite-connected", database = if name.is_empty() { database_id(p) } else { name }, collections = collections(p).count(), buckets = found.buckets.len()), Role::SuccessMuted),
                None if found.databases.is_empty() => status_line(ui, left, width, &t!("build-setting-appwrite-no-database"), Role::Warning),
                None => status_line(ui, left, width, &t!("build-setting-appwrite-choose-database"), Role::Warning),
            }
            if found.databases.len() > 1 {
                kit::space(ui, 8.0);
                let r = kit::row(ui, 16.0);
                kit::label(ui, left, r.center().y, &t!("build-setting-appwrite-database"), false);
                kit::space(ui, 4.0);
                let r = kit::row(ui, 32.0);
                let choices: Vec<String> = found.databases.iter().map(|d| if d.name.is_empty() || d.name == d.id { d.id.clone() } else { format!("{} ({})", d.name, d.id) }).collect();
                let current = found.databases.iter().position(|d| appwrite::DATABASE_ID.raw(p).is_some_and(|x| *x == d.id)).map(|i| choices[i].clone()).unwrap_or_default();
                if let Some(pick) = kit::dropdown(ui, Id::new("appwrite-database"), Rect::from_min_size(pos2(left, r.top()), vec2(half, 32.0)), &current, &t!("build-setting-appwrite-choose"), &choices, Some((icon::DATABASE, color(ui, Role::FormTextMuted)))) {
                    if let Some(i) = choices.iter().position(|c| *c == pick) {
                        view.note = Some(match choose_database(p, &found, &found.databases[i].id) {
                            Ok(applied) => applied_note(&applied, &found.databases[i].id),
                            Err(e) => (e, true),
                        });
                        crate::editor::data::backend::refresh();
                    }
                }
            }
        }
        let known = buckets(p);
        if !compact && !known.is_empty() {
            kit::space(ui, 10.0);
            let r = kit::row(ui, 16.0);
            kit::label(ui, left, r.center().y, &t!("build-setting-appwrite-bucket"), false);
            kit::space(ui, 4.0);
            let r = kit::row(ui, 32.0);
            let choices: Vec<String> = known.iter().filter_map(|b| b["$id"].as_str().map(str::to_string)).collect();
            let current = appwrite::BUCKET.raw(p).cloned().unwrap_or_default();
            if let Some(pick) = kit::dropdown(ui, Id::new("appwrite-bucket"), Rect::from_min_size(pos2(left, r.top()), vec2(half, 32.0)), &current, &t!("build-setting-appwrite-choose"), &choices, None) {
                appwrite::BUCKET.set(p, pick);
            }
        }
        if let Some((note, error)) = view.note.clone() {
            kit::space(ui, 8.0);
            status_line(ui, left, width, &note, if error { Role::Warning } else { Role::SuccessMuted });
        }
        if compact && ready {
            kit::space(ui, 10.0);
            let r = kit::row(ui, 32.0);
            let label = if running { t!("build-setting-appwrite-getting-schema") } else { t!("build-setting-appwrite-reimport") };
            if kit::secondary(ui, Rect::from_min_size(pos2(left, r.top()), vec2(175.0, 32.0)), &label, "appwrite-reimport-quick").clicked() && !running {
                view.found = None;
                view.error = None;
            }
            kit::space(ui, 12.0);
            let r = kit::row(ui, 22.0);
            let link = kit::text_at(ui, left, r.center().y, &t!("build-setting-appwrite-open-backend"), regular(BODY), color(ui, Role::FormLink));
            let hit = ui.interact(link.expand(3.0), Id::new("appwrite-open-backend"), egui::Sense::click());
            if hit.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
            if hit.clicked() { open_backend = true; }
        }
        if !compact {
            kit::space(ui, 12.0);
            let y = ui.cursor().top();
            let tip_redirect = t!("build-setting-appwrite-tip-redirect");
            labeled_field(p, ui, left, y + 8.0, y + 20.5, half, &appwrite::REDIRECT_URL, &t!("build-setting-appwrite-redirect"), Some(tip_redirect.as_str()), true, FieldOptions { clear: true, ..Default::default() });
            let package = crate::setting::general::app_details::android_package(p);
            let note = kit::paragraph(ui, pos2(left, y + 66.0), &t!("build-setting-appwrite-key-note"), regular(BODY), color(ui, Role::FormTextMuted), width, 18.0);
            let platform = kit::paragraph(ui, pos2(left, note.bottom() + 8.0), &t!("build-setting-appwrite-platform", package = package), regular(BODY), color(ui, Role::FormTextMuted), width, 18.0);
            kit::goto(ui, platform.bottom() + 24.0);
        } else {
            kit::space(ui, 18.0);
        }
    });
    open_backend
}

fn collections_card(p: &mut Project, ui: &mut Ui, x: f32, right: f32, view: &mut View) {
    let list: Vec<crate::core::model::DataType> = collections(p).cloned().collect();
    let has_key = admin_access::load(p, Slot::AppwriteApiKey).is_some();
    let ready = missing(p, has_key).is_none();
    kit::fold_card(ui, Id::new("appwrite-collections"), x, right, &t!("build-setting-appwrite-collections"), Some(t!("build-setting-appwrite-collections-help").as_str()), |ui, top| {
        let mut y = top + 82.0;
        if list.is_empty() {
            let note = if ready { t!("build-setting-appwrite-no-collections") } else { t!("build-setting-appwrite-collections-after-connection") };
            let r = kit::paragraph(ui, pos2(x + 24.0, y), &note, regular(BODY), color(ui, Role::FormTextMuted), right - x - 48.0, 18.0);
            y = r.bottom() + 16.0;
        } else {
            for table in &list {
                kit::text_at(ui, x + 24.0, y + 9.0, &table.name, kit::semibold(BODY), color(ui, Role::FormText));
                let fields: Vec<String> = table.fields.iter().map(|f| format!("{} ({}{})", f.name, f.ty.label(), if f.is_list { "[]" } else { "" })).collect();
                let h = kit::paragraph(ui, pos2(x + 200.0, y), &fields.join(", "), regular(BODY), color(ui, Role::FormTextMuted), right - x - 224.0, 18.0).height();
                y += h.max(18.0) + 6.0;
                let denied = schema_collection(p, &table.name).map(|c| denied(&c, &["read", "create", "update", "delete"])).unwrap_or_default();
                if !denied.is_empty() {
                    let text = permission_message("collection", &table.name, &denied);
                    kit::glyph(ui, pos2(x + 207.0, y + 9.0), icon::TRIANGLE_ALERT, 12.0, color(ui, Role::Warning));
                    let h = kit::paragraph(ui, pos2(x + 222.0, y), &text, regular(kit::NOTE), color(ui, Role::Warning), right - x - 246.0, 17.0).height();
                    y += h.max(17.0) + 4.0;
                }
                y += 8.0;
            }
        }
        let r = Rect::from_min_size(pos2(x + 24.0, y), vec2(190.0, 32.0));
        let busy = view.job.is_some();
        let label = if busy { t!("build-setting-appwrite-getting-schema") } else { t!("build-setting-appwrite-reimport") };
        if kit::accent_button(ui, r, icon::DOWNLOAD, &label, Id::new("appwrite-get-schema"), ready && !busy, regular(BODY)).clicked() {
            view.found = None;
            view.error = None;
        }
        let clear = Rect::from_min_size(pos2(r.right() + 12.0, y), vec2(96.0, 32.0));
        if kit::button(ui, clear, icon::TRASH, &t!("build-setting-appwrite-clear-schema"), Id::new("appwrite-clear-schema")) {
            p.data_types.retain(|t| t.folder != "Appwrite");
            appwrite::COLLECTIONS_JSON.clear(p);
        }
        kit::goto(ui, y + 56.0);
    });
}

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    let mut open_auth = false;
    kit::page(ui, "appwrite-scroll", |ui, _card, x| {
        let o = ui.cursor().top() - 48.5;
        let (docs, subtitle) = (t!("build-setting-integration-docs"), t!("build-setting-appwrite-subtitle"));
        kit::header_chips(ui, x, "Appwrite", &[(icon::BOOK_OPEN, docs.as_str(), DOCS)], &[(subtitle.as_str(), None)]);
        let p = app.project.scope();
        let on = enabled(p);
        if let (_, Some(nv)) = kit::switch_label(ui, x, o + 150.0, Id::new("appwrite-enable"), &t!("build-setting-appwrite-enable"), on, 42.0) {
            turn_on(p, nv);
        }
        if !on { kit::goto(ui, o + 175.0); return; }
        open_auth = body_at(app, ui, x, o, false);
    });
    if open_auth { crate::setting::control::open_section(app, "Authentication"); }
}

pub fn body(app: &mut FlowApp, ui: &mut Ui, x: f32) -> bool {
    let o = ui.cursor().top() - 172.5;
    body_at(app, ui, x, o, true)
}

pub fn advanced_settings(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    let ctx = ui.ctx().clone();
    let p = app.project.scope();
    let mut view: View = kit::get(&ctx, VIEW);
    let key = connect(p, &ctx, &mut view);
    let stamp = key.as_deref().map(|k| connection_stamp(p, k));
    let right = ui.max_rect().right().min(x + fullapp_ui::control::WIDE);
    let width = (right - x).max(200.0);
    let half = ((width - 16.0) / 2.0).max(200.0);

    if let Some((_, found)) = view.found.clone().filter(|f| Some(f.0) == stamp) {
        if !found.databases.is_empty() {
            let r = kit::row(ui, 16.0);
            kit::label(ui, x, r.center().y, &t!("build-setting-appwrite-database"), false);
            kit::space(ui, 4.0);
            let r = kit::row(ui, 32.0);
            let choices: Vec<String> = found.databases.iter().map(|d| if d.name.is_empty() || d.name == d.id { d.id.clone() } else { format!("{} ({})", d.name, d.id) }).collect();
            let current = found.databases.iter().position(|d| appwrite::DATABASE_ID.raw(p).is_some_and(|id| *id == d.id)).map(|i| choices[i].clone()).unwrap_or_default();
            if let Some(pick) = kit::dropdown(ui, Id::new("appwrite-adv-database"), Rect::from_min_size(pos2(x, r.top()), vec2(half, 32.0)), &current, &t!("build-setting-appwrite-choose"), &choices, Some((icon::DATABASE, color(ui, Role::FormTextMuted)))) {
                if let Some(i) = choices.iter().position(|c| *c == pick) {
                    view.note = Some(match choose_database(p, &found, &found.databases[i].id) {
                        Ok(applied) => applied_note(&applied, &found.databases[i].id),
                        Err(e) => (e, true),
                    });
                    crate::editor::data::backend::refresh();
                }
            }
            kit::space(ui, 12.0);
        }
    } else {
        let dbs = databases(p);
        if !dbs.is_empty() {
            let r = kit::row(ui, 16.0);
            kit::label(ui, x, r.center().y, &t!("build-setting-appwrite-database"), false);
            kit::space(ui, 4.0);
            let r = kit::row(ui, 32.0);
            let choices: Vec<String> = dbs.iter().map(|(id, name)| if name.is_empty() || name == id { id.clone() } else { format!("{name} ({id})") }).collect();
            let current = dbs.iter().position(|(id, _)| appwrite::DATABASE_ID.raw(p).is_some_and(|v| v == id)).map(|i| choices[i].clone()).unwrap_or_default();
            if let Some(pick) = kit::dropdown(ui, Id::new("appwrite-adv-database"), Rect::from_min_size(pos2(x, r.top()), vec2(half, 32.0)), &current, &t!("build-setting-appwrite-choose"), &choices, Some((icon::DATABASE, color(ui, Role::FormTextMuted)))) {
                if let Some(i) = choices.iter().position(|c| *c == pick) {
                    appwrite::DATABASE_ID.set(p, dbs[i].0.clone());
                    view.found = None;
                    view.error = None;
                    crate::editor::data::backend::refresh();
                }
            }
            kit::space(ui, 12.0);
        }
    }

    let known = buckets(p);
    if !known.is_empty() {
        let r = kit::row(ui, 16.0);
        kit::label(ui, x, r.center().y, &t!("build-setting-appwrite-bucket"), false);
        kit::space(ui, 4.0);
        let r = kit::row(ui, 32.0);
        let choices: Vec<String> = known.iter().filter_map(|b| b["$id"].as_str().map(str::to_string)).collect();
        let current = appwrite::BUCKET.raw(p).cloned().unwrap_or_default();
        if let Some(pick) = kit::dropdown(ui, Id::new("appwrite-adv-bucket"), Rect::from_min_size(pos2(x, r.top()), vec2(half, 32.0)), &current, &t!("build-setting-appwrite-choose"), &choices, None) {
            appwrite::BUCKET.set(p, pick);
        }
        kit::space(ui, 12.0);
    }

    if let Some((note, error)) = view.note.clone() {
        status_line(ui, x, width, &note, if error { Role::Warning } else { Role::SuccessMuted });
        kit::space(ui, 10.0);
    }

    let y = ui.cursor().top();
    let tip_redirect = t!("build-setting-appwrite-tip-redirect");
    labeled_field(p, ui, x, y + 8.0, y + 20.5, half, &appwrite::REDIRECT_URL, &t!("build-setting-appwrite-redirect"), Some(tip_redirect.as_str()), true, FieldOptions { clear: true, ..Default::default() });
    let package = crate::setting::general::app_details::android_package(p);
    let note = kit::paragraph(ui, pos2(x, y + 66.0), &t!("build-setting-appwrite-key-note"), regular(BODY), color(ui, Role::FormTextMuted), width, 18.0);
    let platform = kit::paragraph(ui, pos2(x, note.bottom() + 8.0), &t!("build-setting-appwrite-platform", package = package), regular(BODY), color(ui, Role::FormTextMuted), width, 18.0);
    kit::goto(ui, platform.bottom() + 20.0);

    collections_card(p, ui, x, right, &mut view);
    space(ui, 30.0);
    kit::set(&ctx, VIEW, view);
}

fn body_at(app: &mut FlowApp, ui: &mut Ui, x: f32, o: f32, compact: bool) -> bool {
    let mut open_auth = false;
    let p = app.project.scope();
    let mut top = o + 175.5;
    let signs_in = crate::setting::app_setting::auth::enabled(p) && crate::setting::app_setting::auth::auth_type(p) == "Appwrite";
    if !compact && !signs_in {
        kit::goto(ui, o + 172.5);
        if kit::banner(ui, x, &t!("build-setting-appwrite-auth-off"), &t!("build-setting-appwrite-open-authentication"), Id::new("appwrite-open-auth")).clicked() { open_auth = true; }
        top = o + 236.5;
    }
    kit::goto(ui, top);
    let right = ui.max_rect().right().min(x + fullapp_ui::control::WIDE);
    let ctx = ui.ctx().clone();
    let mut view: View = kit::get(&ctx, VIEW);
    let open_backend = connection_card(p, ui, x, right, &mut view, compact);
    if !compact {
        space(ui, 20.0);
        collections_card(p, ui, x, right, &mut view);
    }
    space(ui, 30.0);
    kit::set(&ctx, VIEW, view);
    if open_backend {
        crate::editor::data::backend::open(app, &ctx, Kind::Appwrite, crate::setting::integration::admin::Section::Settings);
    }
    open_auth
}

#[cfg(test)]
mod tests {
    use crate::gate::settings_parity::{parse_state, render};

    fn texts(name: &str, state: serde_json::Value) -> String {
        let dir = crate::repo::root().join("target/test-scratch").join(name);
        let state = parse_state(&state).unwrap();
        let file = render(&state, &dir).unwrap();
        std::fs::read_to_string(file.with_extension("txt")).unwrap()
    }
    fn has(t: &str, s: &str) -> bool { t.lines().any(|l| l.ends_with(&format!("\t{s}"))) }

    #[test]
    fn one_card_asks_for_the_endpoint_the_project_and_the_key_in_this_order() {
        let t = texts("appwrite", serde_json::json!({"capture": "appwrite-off", "section": "Appwrite"}));
        assert!(has(&t, "Enable Appwrite") && !has(&t, "API Endpoint"), "{t}");
        let t = texts("appwrite", serde_json::json!({"capture": "appwrite-on", "section": "Appwrite", "steps": [{"click": "Enable Appwrite"}]}));
        for s in ["API Endpoint", "Project ID", "API key", "Redirect URL", "Connection", "Open Authentication", "Collections", "Reimport the schema", super::DEFAULT_ENDPOINT] { assert!(has(&t, s), "{s}: {t}"); }
        for s in ["Database ID", "Get Schema", "No API key here"] { assert!(!t.contains(s), "{s}: {t}"); }
        let at = |s: &str| t.lines().position(|l| l.ends_with(&format!("\t{s}"))).unwrap();
        assert!(at("API Endpoint") < at("API key") && at("Project ID") < at("API key"), "{t}");
        let t = texts("appwrite", serde_json::json!({"capture": "appwrite-auth", "section": "Appwrite", "settings": {"appwrite.enabled": "true", "auth.enabled": "true", "auth.type": "Appwrite", "appwrite.endpoint": "https://appwrite.example.com/v1", "appwrite.project_id": "demo"}}));
        assert!(!has(&t, "Open Authentication") && has(&t, "https://appwrite.example.com/v1") && has(&t, "demo"), "{t}");
    }

    #[test]
    fn the_switch_turns_appwrite_on_with_the_cloud_endpoint() {
        let ctx = egui::Context::default();
        let mut app = crate::studio::FlowApp::for_test_sample(&ctx);
        app.left = crate::studio::LeftTab::Settings;
        app.schema.settings_sel = crate::setting::index_of("Appwrite").unwrap();
        crate::gate::audit::ui_test::click(&ctx, &mut app, [1600.0, 1400.0], "Enable Appwrite");
        assert!(super::enabled(&app.project));
        assert_eq!(super::endpoint(&app.project), super::DEFAULT_ENDPOINT);
        assert!(super::issues(&app.project).iter().any(|(_, m)| m == super::ERROR_PROJECT_ID));
    }
}
