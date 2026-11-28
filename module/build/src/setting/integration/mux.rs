pub use fullapp_build_core::setting::integration::mux::*;
use crate::studio::FlowApp;
use crate::core::project_setting::mux;
use fullapp_ui::control::{self as kit, icon, space, FieldOptions};
use fullapp_ui::control::deployment;
use crate::setting::control::labeled_field;
use fullapp_i18n::t;
use egui::{Id, Ui};

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    kit::page(ui, "mux-scroll", |ui, card, x| {
        let o = ui.cursor().top() - 48.5;
        let (tutorial, docs) = (t!("build-setting-integration-tutorial"), t!("build-setting-integration-docs"));
        let subtitle = t!("build-setting-mux-stream-live-video");
        kit::header_chips(ui, x, "Mux Livestream", &[(icon::PLAY, tutorial.as_str(), TUTORIAL), (icon::BOOK_OPEN, docs.as_str(), DOCS)], &[(subtitle.as_str(), None)]);
        let p = app.project.scope();
        let enabled = on(p);
        if let (_, Some(nv)) = kit::switch_label(ui, x, o + 150.0, Id::new("mux-enable"), &t!("build-setting-mux-enable-mux-broadcast"), enabled, 42.0) {
            mux::ENABLED.set(p, nv);
            if !nv { for k in [mux::TOKEN_ID, mux::TOKEN_SECRET] { k.clear(p); } }
        }
        if !enabled { kit::goto(ui, o + 175.0); return; }
        kit::goto(ui, o + 175.5);
        let right = x + fullapp_ui::control::WIDE;
        let left = x + 24.0;
        let half = (right - 40.0 - left - 16.0) / 2.0;
        kit::fold_card(ui, Id::new("mux-tokens"), x, right, &t!("build-setting-mux-mux-access-tokens"), Some(t!("build-setting-mux-create-a-token-pair").as_str()), |ui, top| {
            labeled_field(p, ui, left, top + 89.5, top + 102.0, half, &mux::TOKEN_ID, &t!("build-setting-mux-token-id"), None, false, FieldOptions { clear: true, ..Default::default() });
            labeled_field(p, ui, left + half + 16.0, top + 89.5, top + 102.0, half, &mux::TOKEN_SECRET, &t!("build-setting-mux-token-secret"), None, false, FieldOptions { secret: true, secret_eye_always: true, ..Default::default() });
            kit::goto(ui, top + 157.5);
        });
        space(ui, 12.5);
        let deployed = deployed(p);
        deployment(ui, card, x, right, Id::new("mux-deployment"), deployed);
        space(ui, 30.0);
    });
    fullapp_ui::control::toasts(ui.ctx());
}
