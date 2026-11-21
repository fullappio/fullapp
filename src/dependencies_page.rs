//! PROJECT SETUP › Project Dependencies as FlutterFlow Studio 7.2.44 draws it (evidence/settings-parite-20261121/flutterflow/02-project-setup/06-project-dependencies).
use crate::app::FlowApp;
use egui::Ui;

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    crate::setup_pages::old_page(app, ui, "Project Dependencies");
}
