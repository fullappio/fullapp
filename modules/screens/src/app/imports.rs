//! Native image selection, import conflicts and localized assets.
use super::{AssetTarget, Event, PendingImport, Studio};
use crate::{model::*, storage};
use anyhow::Result;
use eframe::egui;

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
        while let Some((project_id, asset)) = self.import_queue.pop_front() {
            let Some(project) = self
                .workspace
                .projects
                .iter_mut()
                .find(|p| p.id == project_id)
            else {
                continue;
            };
            let (base, lang) = filename_language(&asset.name);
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
                        project_id,
                        lang,
                    });
                    return;
                }
                target.localized_images.insert(lang, asset);
                self.changed(project_id == self.workspace.project().id);
            } else {
                self.add_asset(&project_id, asset, lang);
            }
        }
        self.message("Images imported", false);
    }
    pub(super) fn add_asset(&mut self, project_id: &str, asset: Asset, lang: String) {
        if let Some(p) = self
            .workspace
            .projects
            .iter_mut()
            .find(|p| p.id == project_id)
        {
            let name = filename_language(&asset.name).0;
            p.add_blank();
            let s = p.current_mut().unwrap();
            s.name = name;
            s.device_type = storage::asset_device_type(&asset);
            s.localized_images.insert(lang, asset);
            self.changed(project_id == self.workspace.project().id);
        }
    }
}
