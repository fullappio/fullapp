pub use fullapp_build_core::setting::integration::appwrite::*;
use crate::studio::FlowApp;
use crate::core::model::DataType;
use crate::core::project_setting::appwrite;
use crate::setting::control::labeled_field;
use fullapp_ui::control::{self as kit, icon, regular, space, FieldOptions, BODY};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use egui::{pos2, vec2, Id, Rect, Ui};
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
struct CollectionsView { fetching: Option<Arc<Mutex<Option<Result<Vec<DataType>, String>>>>> }

const COLLECTIONS_VIEW: &str = "appwrite-collections-view";

fn fetch_collections(app: &mut FlowApp, ui: &mut Ui, x: f32, view: &mut CollectionsView) {
    let ctx = ui.ctx().clone();
    if let Some(job) = view.fetching.clone() {
        let done = job.lock().ok().and_then(|mut job| job.take());
        if let Some(result) = done {
            view.fetching = None;
            match result {
                Ok(tables) => {
                    let count = crate::setting::integration::appwrite::apply_tables(app.project.scope(), tables);
                    fullapp_ui::control::show_toast(&ctx, &t!("build-setting-appwrite-schema-fetched", count = count));
                }
                Err(error) => fullapp_ui::control::show_toast_kind(&ctx, &t!("build-setting-appwrite-schema-failed", error = error), true),
            }
        } else {
            ctx.request_repaint();
        }
    }
    let p = app.project.scope();
    let list: Vec<DataType> = crate::setting::integration::appwrite::collections(p).cloned().collect();
    let (endpoint, project, database, key) = (endpoint(p), project_id(p), database_id(p), crate::setting::app_setting::admin_access::load(p, crate::setting::app_setting::admin_access::Slot::AppwriteApiKey));
    let configured = configured(p);
    let right = ui.max_rect().right().min(x + fullapp_ui::control::WIDE);
    kit::fold_card(ui, Id::new("appwrite-collections"), x, right, &t!("build-setting-appwrite-collections"), Some(t!("build-setting-appwrite-collections-help").as_str()), |ui, top| {
        let mut y = top + 82.0;
        if list.is_empty() {
            let note = if key.is_some() { t!("build-setting-appwrite-no-collections") } else { t!("build-setting-appwrite-add-key") };
            let r = kit::paragraph(ui, pos2(x + 24.0, y), &note, regular(BODY), color(ui, Role::FormTextMuted), right - x - 48.0, 18.0);
            y = r.bottom() + 16.0;
        } else {
            for table in &list {
                kit::text_at(ui, x + 24.0, y + 9.0, &table.name, kit::semibold(BODY), color(ui, Role::FormText));
                let fields: Vec<String> = table.fields.iter().map(|f| format!("{} ({}{})", f.name, f.ty.label(), if f.is_list { "[]" } else { "" })).collect();
                let h = kit::paragraph(ui, pos2(x + 200.0, y), &fields.join(", "), regular(BODY), color(ui, Role::FormTextMuted), right - x - 224.0, 18.0).height();
                y += h.max(18.0) + 14.0;
            }
        }
        let label = if view.fetching.is_some() { t!("build-setting-appwrite-getting-schema") } else { t!("build-setting-appwrite-get-schema") };
        let r = Rect::from_min_size(pos2(x + 24.0, y), vec2(150.0, 32.0));
        let fetch = kit::accent_button(ui, r, icon::DOWNLOAD, &label, Id::new("appwrite-get-schema"), configured && view.fetching.is_none(), regular(BODY));
        if fetch.clicked() {
            match key.clone() {
                Some(key) if configured => {
                    let job: Arc<Mutex<Option<Result<Vec<DataType>, String>>>> = Arc::new(Mutex::new(None));
                    let slot = job.clone();
                    view.fetching = Some(job);
                    std::thread::spawn(move || {
                        let result = fetch_schema(&endpoint, &project, &key, &database).map(|schema| schema_tables(&schema));
                        if let Ok(mut job) = slot.lock() { *job = Some(result); }
                    });
                }
                _ => fullapp_ui::control::show_toast_kind(&ctx, &t!("build-setting-appwrite-add-key"), true),
            }
        }
        let clear = Rect::from_min_size(pos2(x + 186.0, y), vec2(96.0, 32.0));
        if kit::button(ui, clear, icon::TRASH, &t!("build-setting-appwrite-clear-schema"), Id::new("appwrite-clear-schema")) {
            app.project.scope().data_types.retain(|t| t.folder != "Appwrite");
            appwrite::COLLECTIONS_JSON.clear(app.project.scope());
        }
        kit::goto(ui, y + 56.0);
    });
    fullapp_ui::control::set(&ctx, COLLECTIONS_VIEW, view.clone());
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
            appwrite::ENABLED.set(p, nv);
        }
        if !on { kit::goto(ui, o + 175.0); return; }
        open_auth = body_at(app, ui, x, o);
    });
    if open_auth { crate::setting::control::open_section(app, "Authentication"); }
}

pub fn body(app: &mut FlowApp, ui: &mut Ui, x: f32) -> bool {
    let o = ui.cursor().top() - 172.5;
    body_at(app, ui, x, o)
}

fn body_at(app: &mut FlowApp, ui: &mut Ui, x: f32, o: f32) -> bool {
    let mut open_auth = false;
    let p = app.project.scope();
    let mut top = o + 175.5;
    if !auth(p) {
        kit::goto(ui, o + 172.5);
        if kit::banner(ui, x, &t!("build-setting-appwrite-auth-off"), &t!("build-setting-appwrite-open-authentication"), Id::new("appwrite-open-auth")).clicked() { open_auth = true; }
        top = o + 236.5;
    }
    kit::goto(ui, top);
    let right = ui.max_rect().right().min(x + fullapp_ui::control::WIDE);
    let left = x + 24.0;
    let half = (right - 40.0 - left - 16.0) / 2.0;
    kit::fold_card(ui, Id::new("appwrite-connection"), x, right, &t!("build-setting-appwrite-connection"), Some(t!("build-setting-appwrite-connection-help").as_str()), |ui, top| {
        let (tip_endpoint, tip_project, tip_database, tip_bucket, tip_redirect) = (t!("build-setting-appwrite-tip-endpoint"), t!("build-setting-appwrite-tip-project"), t!("build-setting-appwrite-tip-database"), t!("build-setting-appwrite-tip-bucket"), t!("build-setting-appwrite-tip-redirect"));
        labeled_field(p, ui, left, top + 89.5, top + 102.0, half, &appwrite::ENDPOINT, &t!("build-setting-appwrite-endpoint"), Some(tip_endpoint.as_str()), true, FieldOptions { clear: true, ..Default::default() });
        labeled_field(p, ui, left + half + 16.0, top + 89.5, top + 102.0, half, &appwrite::PROJECT_ID, &t!("build-setting-appwrite-project-id"), Some(tip_project.as_str()), true, FieldOptions { clear: true, ..Default::default() });
        labeled_field(p, ui, left, top + 155.5, top + 168.0, half, &appwrite::DATABASE_ID, &t!("build-setting-appwrite-database-id"), Some(tip_database.as_str()), true, FieldOptions { clear: true, ..Default::default() });
        labeled_field(p, ui, left + half + 16.0, top + 155.5, top + 168.0, half, &appwrite::BUCKET, &t!("build-setting-appwrite-bucket"), Some(tip_bucket.as_str()), true, FieldOptions { clear: true, ..Default::default() });
        labeled_field(p, ui, left, top + 221.5, top + 234.0, half, &appwrite::REDIRECT_URL, &t!("build-setting-appwrite-redirect"), Some(tip_redirect.as_str()), true, FieldOptions { clear: true, ..Default::default() });
        let width = right - 24.0 - left;
        let note = kit::paragraph(ui, pos2(left, top + 286.0), &t!("build-setting-appwrite-no-api-key"), regular(BODY), color(ui, Role::FormTextMuted), width, 18.0);
        let package = crate::setting::general::app_details::android_package(p);
        let platform = kit::paragraph(ui, pos2(left, note.bottom() + 10.0), &t!("build-setting-appwrite-platform", package = package), regular(BODY), color(ui, Role::FormTextMuted), width, 18.0);
        kit::goto(ui, platform.bottom() + 24.0);
    });
    space(ui, 30.0);
    let mut view: CollectionsView = fullapp_ui::control::get(ui.ctx(), COLLECTIONS_VIEW);
    fetch_collections(app, ui, x, &mut view);
    space(ui, 30.0);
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
    fn the_switch_shows_the_connection_and_never_an_api_key() {
        let t = texts("appwrite", serde_json::json!({"capture": "appwrite-off", "section": "Appwrite"}));
        assert!(has(&t, "Enable Appwrite") && !has(&t, "API Endpoint"), "{t}");
        let t = texts("appwrite", serde_json::json!({"capture": "appwrite-on", "section": "Appwrite", "steps": [{"click": "Enable Appwrite"}]}));
        for s in ["API Endpoint", "Project ID", "Database ID", "Storage bucket", "Redirect URL", "Connection", "Open Authentication", "Collections", "Get Schema"] { assert!(has(&t, s), "{s}: {t}"); }
        assert!(!t.contains("Secret") && !has(&t, "API Key"), "{t}");
        let t = texts("appwrite", serde_json::json!({"capture": "appwrite-auth", "section": "Appwrite", "settings": {"appwrite.enabled": "true", "auth.enabled": "true", "auth.type": "Appwrite", "appwrite.endpoint": "https://appwrite.example.com/v1", "appwrite.project_id": "demo"}}));
        assert!(!has(&t, "Open Authentication") && has(&t, "https://appwrite.example.com/v1") && has(&t, "demo"), "{t}");
    }

    #[test]
    fn the_switch_turns_appwrite_on_with_its_problems() {
        let ctx = egui::Context::default();
        let mut app = crate::studio::FlowApp::for_test_sample(&ctx);
        app.left = crate::studio::LeftTab::Settings;
        app.schema.settings_sel = crate::setting::index_of("Appwrite").unwrap();
        crate::gate::audit::ui_test::click(&ctx, &mut app, [1600.0, 1400.0], "Enable Appwrite");
        assert!(super::enabled(&app.project));
        assert!(super::issues(&app.project).iter().any(|(_, m)| m == super::ERROR_ENDPOINT));
    }
}
