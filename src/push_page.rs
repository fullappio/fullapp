//! APP SETTINGS › Push Notifications as FlutterFlow Studio 7.2.44 draws it
//! (evidence/settings-parite-20261121/flutterflow/03-app-settings).
use crate::app::FlowApp;
use egui::Ui;

/// Draws the page; false while the older drawing (crate::deployment_pages) is kept.
pub fn page(_app: &mut FlowApp, _ui: &mut Ui) -> bool { false }

/// The problems this page's settings make (severity 2 error, 1 warning; message).
pub fn issues(_p: &crate::model::Project) -> Vec<(u8, String)> { vec![] }
