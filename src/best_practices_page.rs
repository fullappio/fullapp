//! PROJECT SETUP › Best practices as FlutterFlow Studio 7.2.44 draws it (evidence/settings-parite-20261121/flutterflow/02-project-setup/08-best-practices).
use crate::app::FlowApp;
use egui::Ui;

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    let _ = app;
    crate::page_kit::page(ui, "best-practices", |ui, _card, x| {
        crate::page_kit::header(ui, x, "Best practices", None, "");
    });
}
