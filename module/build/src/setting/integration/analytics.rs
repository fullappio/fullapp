//! INTEGRATIONS › Google Analytics as FlutterFlow Studio 7.2.44 draws it (evidence/settings-parite-20261121/
//! flutterflow/06-integrations/05-google-analytics): « Enable Google Analytics », then the folding « Automatically
//! Log Events » card and its four switches, each with its ⓘ.
//!
//! The settings are `ga.enabled`, `ga.page_view`, `ga.action_start`, `ga.actions` and `ga.auth`; turning Analytics off
//! keeps the four, as the original. The exported app logs with firebase_analytics (`export_*`): a screen_view per
//! page shown (the navigator's observer), « WIDGET_TRIGGER » when a widget's actions start, « WIDGET_ACTION » for each
//! action, the authentication events.
pub use fullapp_build_core::setting::integration::analytics::*;
use crate::studio::FlowApp;
use crate::core::project_setting::ga;
use fullapp_ui::control::{self as kit, regular, icon, space, text, BODY, MUTED};
use egui::{pos2, vec2, Align2, Id, Rect, Ui};

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    kit::page(ui, "analytics-scroll", |ui, _card, x| {
        let o = ui.cursor().top() - 48.5;
        kit::header_chips(ui, x, "Google Analytics", &[(icon::BOOK_OPEN, "Docs", DOCS)], &[("Track user events. Turn on Analytics in Firebase first.", None)]);
        let p = app.project.scope();
        let enabled = on(p);
        if let (_, Some(nv)) = kit::switch_label(ui, x, o + 150.0, Id::new("ga-enable"), "Enable Google Analytics", enabled, 42.0) { ga::ENABLED.set(p, nv); }
        if !enabled { kit::goto(ui, o + 175.0); return; }
        kit::goto(ui, o + 183.5);
        let right = x + fullapp_ui::control::WIDE;
        kit::fold_card(ui, Id::new("ga-events"), x, right, "Automatically Log Events", Some("Events logged without adding any actions."), |ui, top| {
            for (i, (key, label, tip)) in SWITCHES.iter().enumerate() {
                let cy = top + 88.0 + i as f32 * 31.0;
                let value = key.on(p);
                let (l, nv) = kit::switch_label(ui, x + 24.0, cy, Id::new(("ga-switch", key.name())), label, value, 41.0);
                if let Some(nv) = nv { key.set(p, nv); }
                let info = pos2(l.right() + 13.0, cy + 0.5);
                text(ui, info, Align2::CENTER_CENTER, &icon::INFO.to_string(), kit::lucide(12.5), MUTED);
                kit::tip_below_wrap(ui, Id::new(("ga-tip", key.name())), Rect::from_center_size(info, vec2(14.0, 14.0)).translate(vec2(0.0, 2.0)), tip, 365.0);
            }
            kit::goto(ui, top + 211.5);
        });
        space(ui, 30.0);
    });
    let _ = regular(BODY);
}
