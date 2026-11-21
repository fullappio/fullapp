//! PROJECT SETUP › Permissions as FlutterFlow Studio 7.2.44 draws it (evidence/settings-parite-20261121/flutterflow/02-project-setup/05-permissions).
use crate::app::FlowApp;
use egui::Ui;

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    crate::setup_pages::old_page(app, ui, "Permissions");
}
