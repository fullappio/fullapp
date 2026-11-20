use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, TryRecvError};

use egui::Context;

use crate::app::{Action, App};
use fullapp_kit::ui as kit;
use crate::{model::Design, storage};

pub struct LegacyImport {
    path: PathBuf,
    designs: Vec<Design>,
    pub(crate) selected: usize,
}

impl App {
    pub fn choose_legacy(&mut self) {
        let original = storage::legacy_directory().join("designs.json");
        if self.import_path.is_empty() && original.is_file() {
            self.import_path = original.to_string_lossy().into_owned();
        }
        self.show_import = true;
    }

    fn browse_legacy(&mut self) {
        if self.import_rx.is_some() {
            return;
        }
        self.import_error = None;
        let (tx, rx) = mpsc::channel();
        self.import_rx = Some(rx);
        std::thread::spawn(move || {
            let path = rfd::FileDialog::new()
                .set_title("Open legacy designs.json")
                .set_directory(storage::legacy_directory())
                .add_filter("Designs", &["json"])
                .pick_file();
            let _ = tx.send(path);
        });
    }

    pub fn read_legacy(&mut self, path: &Path) -> Result<(), String> {
        self.show_import = true;
        match storage::read_legacy(path) {
            Ok(designs) => {
                self.import = Some(LegacyImport {
                    path: path.to_owned(),
                    designs,
                    selected: 0,
                });
                self.import_error = None;
                Ok(())
            }
            Err(error) => {
                self.import = None;
                self.import_error = Some(error.clone());
                Err(error)
            }
        }
    }

    pub fn poll_import(&mut self, ctx: &Context) {
        let Some(rx) = &self.import_rx else { return };
        match rx.try_recv() {
            Ok(path) => {
                self.import_rx = None;
                if let Some(path) = path {
                    self.import_path = path.to_string_lossy().into_owned();
                    let _ = self.read_legacy(&path);
                }
            }
            Err(TryRecvError::Disconnected) => {
                self.import_rx = None;
                self.import_error = Some("The file chooser closed unexpectedly.".into());
            }
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(100));
            }
        }
    }

    pub(crate) fn confirm_import(&mut self) -> Result<(), String> {
        let Some(import) = &self.import else {
            return Err("Choose a design to import.".into());
        };
        let mut design = import.designs[import.selected].clone();
        storage::prepare_design(&mut design);
        self.import_design(design)?;
        self.want.push(Action::FitAll);
        self.show_import = false;
        self.import = None;
        Ok(())
    }

    pub fn import_ui(&mut self, ctx: &Context) {
        if !self.show_import || self.import_rx.is_some() {
            return;
        }
        let mut browse = false;
        let mut read = false;
        let mut confirm = false;
        let mut cancel = false;
        let style = self.ui_style();
        let frame = egui::Frame::window(&style).inner_margin(20);
        let modal = egui::Modal::new(egui::Id::new("design_import")).frame(frame).show(ctx, |ui| {
            ui.set_style(style);
            ui.set_width(380.0);
            ui.spacing_mut().item_spacing.y = 8.0;
            kit::heading(ui, "Import Design");
            kit::field_label(ui, "Choose a legacy designs.json file.");
            ui.horizontal(|ui| {
                let field = ui.available_width() - 2.0 * (84.0 + ui.spacing().item_spacing.x);
                let edit = ui.add_sized(
                    [field, 30.0],
                    egui::TextEdit::singleline(&mut self.import_path)
                        .hint_text("File path")
                        .vertical_align(egui::Align::Center),
                );
                if edit.changed() {
                    self.import = None;
                    self.import_error = None;
                }
                read = ui
                    .add_enabled_ui(!self.import_path.trim().is_empty(), |ui| {
                        ui.allocate_ui(egui::vec2(84.0, 34.0), |ui| kit::outline_button(ui, None, "Open")).inner
                    })
                    .inner
                    .clicked();
                browse = ui.allocate_ui(egui::vec2(84.0, 34.0), |ui| kit::outline_button(ui, None, "Browse…")).inner.clicked();
            });
            if let Some(error) = &self.import_error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            if let Some(import) = &mut self.import {
                ui.label(egui::RichText::new(import.path.display().to_string()).size(kit::SMALL_SIZE).color(kit::tone(ui, fullapp_kit::chrome::MUTED)));
                let current = import.designs[import.selected].name.clone();
                kit::dropdown(ui, &current, |ui| {
                    for (index, design) in import.designs.iter().enumerate() {
                        ui.selectable_value(
                            &mut import.selected,
                            index,
                            format!("{} · {} frames", design.name, design.frames.len()),
                        );
                    }
                });
                kit::field_label(ui, "The selected design will replace this project's Design.");
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let half = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
                cancel = ui.allocate_ui(egui::vec2(half, 34.0), |ui| kit::outline_button(ui, None, "Cancel")).inner.clicked();
                confirm = ui
                    .add_enabled_ui(self.import.is_some(), |ui| {
                        ui.allocate_ui(egui::vec2(half, 34.0), |ui| kit::accent_button(ui, None, "Import copy")).inner
                    })
                    .inner
                    .clicked();
            });
        });
        if browse {
            self.browse_legacy();
        } else if read {
            let path = PathBuf::from(self.import_path.trim());
            let _ = self.read_legacy(&path);
        } else if confirm {
            match self.confirm_import() {
                Ok(()) => self.notify(ctx, "Design imported"),
                Err(error) => self.import_error = Some(error),
            }
        } else if cancel || modal.should_close() {
            self.show_import = false;
            self.import = None;
            self.import_error = None;
        }
    }

    pub fn recovery_ui(&mut self, ctx: &Context) {
        let Some(message) = &self.recovery else {
            return;
        };
        let mut dismissed = false;
        egui::TopBottomPanel::top("design_recovery").show(ctx, |ui| {
            ui.set_style(self.ui_style());
            ui.horizontal(|ui| {
                dismissed = ui.allocate_ui(egui::vec2(90.0, 34.0), |ui| kit::outline_button(ui, None, "Dismiss")).inner.clicked();
                ui.label(message);
            });
        });
        if dismissed {
            self.recovery = None;
        }
    }
}
