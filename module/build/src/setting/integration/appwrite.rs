pub use fullapp_build_core::setting::integration::appwrite::*;
use crate::studio::FlowApp;
use crate::core::project_setting::appwrite;
use crate::setting::control::labeled_field;
use fullapp_ui::control::{self as kit, icon, regular, space, FieldOptions, BODY};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use egui::{pos2, Id, Ui};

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
    let right = x + fullapp_ui::control::WIDE;
    let left = x + 24.0;
    let half = (right - 40.0 - left - 16.0) / 2.0;
    kit::fold_card(ui, Id::new("appwrite-connection"), x, right, &t!("build-setting-appwrite-connection"), Some(t!("build-setting-appwrite-connection-help").as_str()), |ui, top| {
        let (tip_endpoint, tip_project, tip_redirect) = (t!("build-setting-appwrite-tip-endpoint"), t!("build-setting-appwrite-tip-project"), t!("build-setting-appwrite-tip-redirect"));
        labeled_field(p, ui, left, top + 89.5, top + 102.0, half, &appwrite::ENDPOINT, &t!("build-setting-appwrite-endpoint"), Some(tip_endpoint.as_str()), true, FieldOptions { clear: true, ..Default::default() });
        labeled_field(p, ui, left + half + 16.0, top + 89.5, top + 102.0, half, &appwrite::PROJECT_ID, &t!("build-setting-appwrite-project-id"), Some(tip_project.as_str()), true, FieldOptions { clear: true, ..Default::default() });
        labeled_field(p, ui, left, top + 155.5, top + 168.0, half, &appwrite::REDIRECT_URL, &t!("build-setting-appwrite-redirect"), Some(tip_redirect.as_str()), true, FieldOptions { clear: true, ..Default::default() });
        let width = right - 24.0 - left;
        let note = kit::paragraph(ui, pos2(left, top + 220.0), &t!("build-setting-appwrite-no-api-key"), regular(BODY), color(ui, Role::FormTextMuted), width, 18.0);
        let package = crate::setting::general::app_details::android_package(p);
        let platform = kit::paragraph(ui, pos2(left, note.bottom() + 10.0), &t!("build-setting-appwrite-platform", package = package), regular(BODY), color(ui, Role::FormTextMuted), width, 18.0);
        kit::goto(ui, platform.bottom() + 24.0);
    });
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
        for s in ["API Endpoint", "Project ID", "Redirect URL", "Connection", "Open Authentication"] { assert!(has(&t, s), "{s}: {t}"); }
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
