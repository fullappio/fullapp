//! PROJECT SETUP › Dev Environments as FlutterFlow Studio 7.2.44 draws it (evidence/settings-parite-20261121/flutterflow/02-project-setup/07-dev-environments).
use crate::app::FlowApp;
use egui::Ui;

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    crate::deployment_pages::page(app, ui, "Dev Environments");
}
