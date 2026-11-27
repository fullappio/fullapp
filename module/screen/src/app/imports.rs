//! Native file selection, localized images and captures sent by other FullApp modules.
use super::{AssetTarget, Event, PendingImport, Studio};
use crate::{model::*, storage};
use anyhow::{Result, ensure};

impl Studio {
    pub(super) fn pick_images(&mut self, ctx: &egui::Context, target: AssetTarget) {
        if let Some(paths) = rfd::FileDialog::new()
            .add_filter(
                "Images",
                &["png", "jpg", "jpeg", "webp", "gif", "bmp", "tiff", "svg"],
            )
            .pick_files()
        {
            self.job(ctx, "Importing images…", move || {
                let assets = paths
                    .iter()
                    .map(|p| storage::read_asset(p))
                    .collect::<Result<Vec<_>>>()?;
                Ok(Event::Imported(assets, target))
            });
        }
    }

    pub(super) fn process_imports(&mut self) {
        if self.pending_import.is_some() {
            return;
        }
        while let Some((project_id, asset)) = self.import_queue.pop_front() {
            if project_id != self.project().id {
                continue;
            }
            let (base, lang) = filename_language(&asset.name);
            let project = &mut self.document.project;
            if !project.project_languages.contains(&lang) {
                project.project_languages.push(lang.clone());
            }
            let target = project.screenshots.iter_mut().find(|s| {
                s.localized_images
                    .values()
                    .any(|a| filename_language(&a.name).0 == base)
            });
            if let Some(target) = target {
                if target.localized_images.contains_key(&lang) {
                    self.pending_import = Some(PendingImport {
                        asset,
                        target: target.id.clone(),
                        lang,
                    });
                    return;
                }
                target.localized_images.insert(lang, asset);
                self.changed(true);
            } else {
                self.add_asset(asset, lang);
            }
        }
        self.message("Images imported", false);
    }

    pub(super) fn add_asset(&mut self, asset: Asset, lang: String) {
        let name = filename_language(&asset.name).0;
        let device_type = storage::asset_device_type(&asset);
        self.insert_screen(name, device_type, asset, lang);
    }

    pub(super) fn add_capture(&mut self, capture: fullapp_module::Screenshot) -> Result<()> {
        let fullapp_module::Screenshot {
            name,
            image_png,
            size,
            language,
        } = capture;
        ensure!(
            image_png.len() <= 100 * 1024 * 1024,
            "Screenshot exceeds 100 MB"
        );
        ensure!(
            image::guess_format(&image_png)? == image::ImageFormat::Png,
            "Screens expects a PNG capture"
        );
        let image = storage::decode_image(&image_png)?;
        ensure!(
            [image.width(), image.height()] == size,
            "Unexpected screenshot dimensions"
        );
        let lang = language.unwrap_or_else(|| self.project().current_language.clone());
        ensure!(valid_language(&lang), "Invalid screenshot language {lang}");

        let base = name.trim();
        let base = if base.is_empty() { "Screenshot" } else { base };
        let mut name = base.to_owned();
        let mut suffix = 2;
        while self
            .project()
            .screenshots
            .iter()
            .any(|screen| screen.name == name)
        {
            name = format!("{base} {suffix}");
            suffix += 1;
        }
        let asset = Asset {
            name: format!("{}.png", storage::safe_name(&name)),
            src: storage::data_url(&image_png, "image/png"),
        };
        let device_type = if size[0] as f32 / size[1] as f32 > 0.6 {
            "iPad"
        } else {
            "iPhone"
        };
        self.begin_edit();
        let project = &mut self.document.project;
        if !project.project_languages.contains(&lang) {
            project.project_languages.push(lang.clone());
        }
        project.current_language = lang.clone();
        self.insert_screen(name, device_type.into(), asset, lang);
        Ok(())
    }

    fn insert_screen(&mut self, name: String, device_type: String, asset: Asset, lang: String) {
        let project = &mut self.document.project;
        project.add_blank();
        let screen = project.current_mut().unwrap();
        screen.name = name;
        screen.device_type = device_type;
        screen.localized_images.insert(lang, asset);
        self.selected_element = None;
        self.selected_popout = None;
        self.changed(true);
    }
}
