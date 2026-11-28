pub use fullapp_build_core::setting::integration::analytics::*;
use crate::studio::FlowApp;
use crate::core::project_setting::ga;
use fullapp_ui::control::{self as kit, regular, icon, space, text, BODY};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use egui::{pos2, vec2, Align2, Id, Rect, Ui};

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    kit::page(ui, "analytics-scroll", |ui, _card, x| {
        let o = ui.cursor().top() - 48.5;
        let (docs, subtitle) = (t!("build-setting-integration-docs"), t!("build-setting-analytics-track-user-events"));
        kit::header_chips(ui, x, "Google Analytics", &[(icon::BOOK_OPEN, docs.as_str(), DOCS)], &[(subtitle.as_str(), None)]);
        let p = app.project.scope();
        let enabled = on(p);
        if let (_, Some(nv)) = kit::switch_label(ui, x, o + 150.0, Id::new("ga-enable"), &t!("build-setting-analytics-enable-google-analytics"), enabled, 42.0) { ga::ENABLED.set(p, nv); }
        if !enabled { kit::goto(ui, o + 175.0); return; }
        kit::goto(ui, o + 183.5);
        let right = x + fullapp_ui::control::WIDE;
        kit::fold_card(ui, Id::new("ga-events"), x, right, &t!("build-setting-analytics-automatically-log-events"), Some(t!("build-setting-analytics-events-logged-without-adding").as_str()), |ui, top| {
            for (i, (key, label, tip)) in SWITCHES.iter().enumerate() {
                let cy = top + 88.0 + i as f32 * 31.0;
                let value = key.on(p);
                let (l, nv) = kit::switch_label(ui, x + 24.0, cy, Id::new(("ga-switch", key.name())), &shown(label), value, 41.0);
                if let Some(nv) = nv { key.set(p, nv); }
                let info = pos2(l.right() + 13.0, cy + 0.5);
                text(ui, info, Align2::CENTER_CENTER, &icon::INFO.to_string(), kit::lucide(12.5), color(ui, Role::FormTextMuted));
                kit::tip_below_wrap(ui, Id::new(("ga-tip", key.name())), Rect::from_center_size(info, vec2(14.0, 14.0)).translate(vec2(0.0, 2.0)), &shown(tip), 365.0);
            }
            kit::goto(ui, top + 211.5);
        });
        space(ui, 30.0);
    });
    let _ = regular(BODY);
}

fn shown(text: &str) -> String {
    match text {
        "On Page Load" => t!("build-setting-analytics-on-page-load"),
        "On Actions Start" => t!("build-setting-analytics-on-actions-start"),
        "On Each Individual Action" => t!("build-setting-analytics-on-each-individual-action"),
        "On Authentication" => t!("build-setting-analytics-on-authentication"),
        "Logs a \"screen_view\" event with the page name." => t!("build-setting-analytics-logs-a-screen-view-event"),
        "Logs \"{WIDGET_NAME}_{TRIGGER_TYPE}\" when a widget starts its actions, e.g. on tap." => t!("build-setting-analytics-logs-widget-trigger"),
        "Logs \"{WIDGET_NAME}_{ACTION_NAME}\" for every action a widget runs." => t!("build-setting-analytics-logs-widget-action"),
        "Logs sign up, login, logout and other auth events as \"{ACTION_TYPE}\"." => t!("build-setting-analytics-logs-sign-up-login"),
        other => other.to_string(),
    }
}
