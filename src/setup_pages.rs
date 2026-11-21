//! PROJECT SETUP pages redrawn after FlutterFlow Studio 7.2.44, each in its own file, and two pieces other settings
//! pages still use.
use crate::{app::*, model::*};
use egui::Ui;

/// The original's 30×17 switch (settings_ui).
pub(crate) fn switch(ui: &mut Ui, on: &mut bool, label: &str) -> egui::Response {
    crate::settings_ui::switch(ui, on, label)
}
/// A switch left of its label, 36 apart as the Platforms capture.
pub(crate) fn toggle(p: &mut Project, ui: &mut Ui, key: &str, label: &str, default: bool) {
    crate::settings_ui::switch_setting(p, ui, key, label, default, false);
    ui.add_space(8.0);
}

pub fn page(app: &mut FlowApp, ui: &mut Ui, section: &str) -> bool {
    match section {
        "Platforms" => crate::platforms_page::page(app, ui),
        "Permissions" => crate::permissions_page::page(app, ui),
        "Project Dependencies" => crate::dependencies_page::page(app, ui),
        "Dev Environments" => crate::environments_page::page(app, ui),
        "Best practices" => crate::best_practices_page::page(app, ui),
        _ => return false,
    }
    true
}
