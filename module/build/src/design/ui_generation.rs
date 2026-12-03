use fullapp_i18n::t;
use std::path::PathBuf;
use std::sync::mpsc::{self, TryRecvError};

use egui::{Context, TextureHandle};
use fullapp_store::atomic_write;

use crate::design::app::App;
use fullapp_ui as kit;

impl App {
    pub fn generation_ui(&mut self, ctx: &Context) {
        if !self.show_generation {
            return;
        }
        let style = self.ui_style();
        let mut generate = false;
        let mut cancel = false;
        let frame = egui::Frame::window(&style).inner_margin(20);
        let modal = egui::Modal::new(egui::Id::new("design_generation")).frame(frame).show(ctx, |ui| {
            ui.set_style(style);
            ui.set_width(420.0);
            ui.spacing_mut().item_spacing.y = 8.0;
            kit::heading(ui, &t!("design-generate-an-app-title"));
            ui.add(
                egui::TextEdit::multiline(&mut self.generation_prompt)
                    .desired_width(f32::INFINITY)
                    .desired_rows(3)
                    .hint_text(&t!("design-describe-the-app-and-the-screens")),
            );
            let device = kit::segmented(ui, "design_generation_device", &[(None, &t!("design-mobile")), (None, &t!("design-desktop"))], self.generation_desktop as usize);
            self.generation_desktop = device == 1;
            let enabled = self.ai_enabled();
            ui.add_enabled_ui(enabled, |ui| {
                let mode = self.generation_mode.min(1);
                let picked = kit::segmented(ui, "design_generation_mode", &[(None, &t!("design-explore-styles")), (None, &t!("design-instant-generation"))], mode);
                if picked != mode {
                    self.generation_mode = picked;
                }
            });
            if self.design().is_some_and(|design| design.frames.is_empty()) {
                let presets = crate::design::theme::presets();
                kit::field_label(ui, &t!("design-starting-theme"));
                kit::dropdown(ui, &presets[self.generation_theme].name, |ui| {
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
                    let x = crate::design::icons::lucide_char("x");
                    if kit::icon_button(ui, x, crate::design::ui_left::glyph_font(14.0), &t!("design-remove-name", name = name)).clicked() {
                        self.generation_attachments.retain(|path| path != &relative);
                    }
                }
            });
            ui.horizontal(|ui| {
                let attach = ui
                    .add_enabled_ui(self.attach_rx.is_none(), |ui| {
                        ui.allocate_ui(egui::vec2(140.0, 34.0), |ui| kit::outline_button(ui, None, &t!("design-attach-image"))).inner
                    })
                    .inner;
                if attach.clicked() {
                    self.choose_attachments();
                }
                self.agent_chip(ui);
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let half = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
                cancel = ui.allocate_ui(egui::vec2(half, 34.0), |ui| kit::outline_button(ui, None, &t!("cancel"))).inner.clicked();
                generate = ui
                    .add_enabled_ui(!self.generation_prompt.trim().is_empty(), |ui| {
                        ui.allocate_ui(egui::vec2(half, 34.0), |ui| kit::accent_button(ui, None, &t!("design-generate"))).inner
                    })
                    .inner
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

    pub(crate) fn choose_attachments(&mut self) {
        let (tx, rx) = mpsc::channel();
        self.attach_rx = Some(rx);
        std::thread::spawn(move || {
            let paths = rfd::FileDialog::new()
                .set_title(&t!("design-attach-images"))
                .add_filter(&t!("design-images"), &["png", "jpg", "jpeg", "gif", "webp"])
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

    pub(crate) fn add_attachments(&mut self, paths: Vec<PathBuf>) -> Result<(), String> {
        if paths.is_empty() {
            return Ok(());
        }
        let dir = self.asset_dir()?;
        for path in paths {
            if self.generation_attachments.len() >= 6 {
                break;
            }
            if crate::design::ai::media_type(&path).is_none() {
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

    pub(crate) fn thumb(&mut self, ctx: &Context, relative: &std::path::Path) -> Option<TextureHandle> {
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
