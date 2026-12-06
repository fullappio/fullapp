use fullapp_i18n::t;
use std::path::PathBuf;
use std::sync::mpsc::{self, TryRecvError};

use egui::{Context, TextureHandle};
use fullapp_store::atomic_write;

use crate::design::app::App;

impl App {
    #[allow(dead_code)]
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

    #[allow(dead_code)]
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
