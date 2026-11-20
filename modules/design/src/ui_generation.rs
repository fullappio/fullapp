//! App generation and image references within the current Design.

use std::path::PathBuf;
use std::sync::mpsc::{self, TryRecvError};

use egui::{Context, TextureHandle};
use fullapp_kit::storage::atomic_write;

use crate::app::App;

impl App {
    pub fn generation_ui(&mut self, ctx: &Context) {
        if !self.show_generation {
            return;
        }
        let style = self.ui_style();
        let mut generate = false;
        let mut cancel = false;
        let modal = egui::Modal::new(egui::Id::new("design_generation")).show(ctx, |ui| {
            ui.set_style(style);
            ui.set_width(420.0);
            ui.heading("Generate an app");
            ui.add(
                egui::TextEdit::multiline(&mut self.generation_prompt)
                    .desired_width(f32::INFINITY)
                    .desired_rows(3)
                    .hint_text("Describe the app and the screens you want to add…"),
            );
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.generation_desktop, false, "Mobile");
                ui.selectable_value(&mut self.generation_desktop, true, "Desktop");
                ui.separator();
                let enabled = self.ai_enabled();
                ui.add_enabled_ui(enabled, |ui| {
                    ui.selectable_value(&mut self.generation_mode, 0, "Explore Styles");
                    ui.selectable_value(&mut self.generation_mode, 1, "Instant Generation");
                });
            });
            if self.design().is_some_and(|design| design.frames.is_empty()) {
                let presets = crate::theme::presets();
                egui::ComboBox::from_label("Starting theme")
                    .selected_text(&presets[self.generation_theme].name)
                    .show_ui(ui, |ui| {
                        for (index, preset) in presets.iter().enumerate() {
                            ui.selectable_value(&mut self.generation_theme, index, &preset.name);
                        }
                    });
            }
            ui.horizontal_wrapped(|ui| {
                let paths = self.generation_attachments.clone();
                for relative in paths {
                    if let Some(thumb) = self.thumb(ctx, &relative) {
                        ui.image((thumb.id(), egui::vec2(36.0, 36.0)));
                    }
                    let name = relative
                        .file_name()
                        .and_then(|name| name.to_str())
                        .unwrap_or("image");
                    if ui
                        .small_button("×")
                        .on_hover_text(format!("Remove {name}"))
                        .clicked()
                    {
                        self.generation_attachments.retain(|path| path != &relative);
                    }
                }
            });
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(self.attach_rx.is_none(), egui::Button::new("Attach image…"))
                    .clicked()
                {
                    self.choose_attachments();
                }
                self.agent_chip(ui);
            });
            ui.horizontal(|ui| {
                cancel = ui.button("Cancel").clicked();
                generate = ui
                    .add_enabled(
                        !self.generation_prompt.trim().is_empty(),
                        egui::Button::new("Generate"),
                    )
                    .clicked();
            });
        });
        if generate {
            self.show_generation = false;
            self.generate_app(ctx);
        } else if cancel || modal.should_close() {
            self.show_generation = false;
        }
    }

    fn choose_attachments(&mut self) {
        let (tx, rx) = mpsc::channel();
        self.attach_rx = Some(rx);
        std::thread::spawn(move || {
            let paths = rfd::FileDialog::new()
                .set_title("Attach images")
                .add_filter("Images", &["png", "jpg", "jpeg", "gif", "webp"])
                .pick_files()
                .unwrap_or_default();
            let _ = tx.send(paths);
        });
    }

    pub fn poll_attachments(&mut self, ctx: &Context) {
        let Some(rx) = &self.attach_rx else { return };
        match rx.try_recv() {
            Ok(paths) => {
                self.attach_rx = None;
                if let Err(error) = self.add_attachments(paths) {
                    self.notify(ctx, error);
                }
            }
            Err(TryRecvError::Disconnected) => self.attach_rx = None,
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(100))
            }
        }
    }

    fn add_attachments(&mut self, paths: Vec<PathBuf>) -> Result<(), String> {
        if paths.is_empty() {
            return Ok(());
        }
        let dir = self.asset_dir()?;
        for path in paths {
            if self.generation_attachments.len() >= 6 {
                break;
            }
            if crate::ai::media_type(&path).is_none() {
                return Err(format!(
                    "{}: choose a PNG, JPEG, GIF or WebP image.",
                    path.display()
                ));
            }
            let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("picture.png");
            let hash = bytes.iter().fold(14695981039346656037u64, |h, b| {
                (h ^ u64::from(*b)).wrapping_mul(1099511628211)
            });
            let relative = PathBuf::from("images")
                .join("references")
                .join(format!("{hash:016x}-{name}"));
            if !self.generation_attachments.contains(&relative) {
                atomic_write(&dir.join(&relative), &bytes)
                    .map_err(|e| format!("{}: {e}", relative.display()))?;
                self.generation_attachments.push(relative);
            }
        }
        Ok(())
    }

    pub fn take_attachments(&mut self) -> Vec<PathBuf> {
        let paths = std::mem::take(&mut self.generation_attachments);
        if paths.is_empty() {
            return paths;
        }
        self.asset_dir()
            .map(|dir| paths.into_iter().map(|path| dir.join(path)).collect())
            .unwrap_or_default()
    }

    fn thumb(&mut self, ctx: &Context, relative: &std::path::Path) -> Option<TextureHandle> {
        if let Some(tex) = self.thumbs.get(relative) {
            return Some(tex.clone());
        }
        let path = self.asset_dir().ok()?.join(relative);
        let image = image::open(path).ok()?.thumbnail(160, 160).to_rgba8();
        let (w, h) = image.dimensions();
        let tex = ctx.load_texture(
            format!("design:reference:{}", relative.display()),
            egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], image.as_raw()),
            egui::TextureOptions::LINEAR,
        );
        self.thumbs.insert(relative.to_owned(), tex.clone());
        Some(tex)
    }
}
