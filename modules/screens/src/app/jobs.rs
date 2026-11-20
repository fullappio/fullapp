//! Background results, autosave and render scheduling.
use super::preview::spawn_renderer;
use super::{AssetTarget, Event, RenderRequest, Studio};
use crate::{model::*, render, services, storage};
use anyhow::Result;
use eframe::egui::{self, TextureOptions};
use std::{
    collections::HashSet,
    thread,
    time::{Duration, Instant},
};

impl Studio {
    pub(super) fn job(
        &mut self,
        ctx: &egui::Context,
        message: &str,
        f: impl FnOnce() -> Result<Event> + Send + 'static,
    ) {
        self.jobs += 1;
        self.message(message, false);
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        thread::spawn(move || {
            let result = f();
            let _ = tx.send(result);
            ctx.request_repaint();
        });
    }
    pub(super) fn events(&mut self, ctx: &egui::Context) {
        while let Ok(event) = self.rx.try_recv() {
            self.jobs = self.jobs.saturating_sub(1);
            match event {
                Err(e) => {
                    self.font_catalog_requested = false;
                    self.message(format!("{e:#}"), true)
                }
                Ok(Event::Saved(rev, error)) => {
                    self.save_running = false;
                    if let Some(error) = error {
                        self.last_edit = Instant::now();
                        self.message(error, true);
                        continue;
                    }
                    if rev == self.revision {
                        self.dirty = false
                    }
                }
                Ok(Event::Imported(assets, target)) => match target {
                    AssetTarget::Screenshots(project_id) => {
                        self.import_queue
                            .extend(assets.into_iter().map(|a| (project_id.clone(), a)));
                        self.process_imports()
                    }
                    AssetTarget::Background(id) => {
                        if let Some(s) = self
                            .workspace
                            .projects
                            .iter_mut()
                            .flat_map(|p| p.screenshots.iter_mut())
                            .find(|s| s.id == id)
                            && let Some(a) = assets.first()
                        {
                            s.background.image_src = Some(a.src.clone());
                            s.background.kind = "image".into();
                            self.changed(true)
                        }
                    }
                    AssetTarget::Graphic(id) => {
                        if let Some(s) = self
                            .workspace
                            .projects
                            .iter_mut()
                            .flat_map(|p| p.screenshots.iter_mut())
                            .find(|s| s.id == id)
                        {
                            for a in assets {
                                let e = Element {
                                    kind: "graphic".into(),
                                    name: a.name,
                                    src: Some(a.src),
                                    width: 20.,
                                    ..Default::default()
                                };
                                self.selected_element = Some(e.id.clone());
                                s.elements.push(e)
                            }
                            self.changed(true)
                        }
                    }
                    AssetTarget::Localized(id, lang) => {
                        if let Some(s) = self
                            .workspace
                            .projects
                            .iter_mut()
                            .flat_map(|p| p.screenshots.iter_mut())
                            .find(|s| s.id == id)
                            && let Some(a) = assets.into_iter().next()
                        {
                            s.localized_images.insert(lang, a);
                            self.changed(true)
                        }
                    }
                },
                Ok(Event::Projects(projects)) => {
                    self.workspace.projects.extend(projects);
                    self.workspace.selected = self.workspace.projects.len() - 1;
                    self.reset_history();
                    self.changed(false);
                    self.message("Projects imported", false)
                }
                Ok(Event::Done(message)) => self.message(message, false),
                Ok(Event::Ai(project, rev, patches)) => {
                    self.ai_running = false;
                    let patches = match patches {
                        Ok(p) => p,
                        Err(e) => {
                            self.message(format!("{e:#}"), true);
                            continue;
                        }
                    };
                    if rev != self.revision {
                        self.message("Project changed during generation. AI result was discarded to preserve your edits.",true)
                    } else if let Some(p) =
                        self.workspace.projects.iter_mut().find(|p| p.id == project)
                    {
                        services::apply_patches(p, patches);
                        self.changed(true);
                        self.message("AI text applied — Undo is available", false)
                    }
                }
                Ok(Event::Translation(patches)) => match patches {
                    Ok(patches) => self.receive_translations(patches),
                    Err(e) => self.message(format!("{e:#}"), true),
                },
                Ok(Event::Catalog(fonts)) => {
                    self.font_catalog = fonts;
                    self.message("Font catalog ready", false)
                }
                Ok(Event::Font(family)) => {
                    self.local_fonts = render::text::Typography::default().families();
                    self.font_previewer = None;
                    self.font_previews.clear();
                    self.font_search = family.clone();
                    self.restart_renderer(ctx);
                    self.message(format!("Font installed: {family}"), false)
                }
                Ok(Event::PickerIcons(icons)) => {
                    self.cache_picker_icons(ctx, icons);
                }
                Ok(Event::Icon(screen, id, src)) => {
                    if let Some(s) = self
                        .workspace
                        .projects
                        .iter_mut()
                        .flat_map(|p| p.screenshots.iter_mut())
                        .find(|s| s.id == screen)
                        && let Some(e) = s.elements.iter_mut().find(|e| e.id == id)
                    {
                        e.src = Some(src);
                        self.changed(true)
                    }
                }
            }
        }
        while let Ok(preview_result) = self.preview_rx.try_recv() {
            self.preview_busy = false;
            if preview_result.revision != self.revision {
                continue;
            }
            match preview_result.result {
                Ok(preview) => {
                    let project = self.workspace.project();
                    if preview.project_id == project.id
                        && preview.language == project.current_language
                        && project.current().map_or("", |s| s.id.as_str()) == preview.screenshot_id
                    {
                        self.rendered_revision = preview_result.revision;
                        let mut valid = HashSet::from([String::from("empty")]);
                        for screen in &project.screenshots {
                            valid.extend([screen.id.clone(), format!("thumb:{}", screen.id)]);
                            if screen.background.image_src.is_some() {
                                valid.insert(format!("bg:{}", screen.id));
                            }
                            valid.extend(
                                screen
                                    .elements
                                    .iter()
                                    .map(|e| format!("element-thumb:{}", e.id)),
                            );
                        }
                        self.textures.retain(|id, _| valid.contains(id));
                        for (id, img) in preview.images {
                            self.textures.insert(
                                id.clone(),
                                ctx.load_texture(id, img, TextureOptions::LINEAR),
                            );
                        }
                        self.source = preview
                            .source
                            .map(|img| ctx.load_texture("source", img, TextureOptions::LINEAR));
                    }
                }
                Err(e) => {
                    self.rendered_revision = self.revision;
                    self.message(format!("Preview: {e:#}"), true)
                }
            }
        }
    }
    pub(super) fn restart_renderer(&mut self, ctx: &egui::Context) {
        let (tx, rx) = spawn_renderer(ctx.clone());
        self.preview_tx = tx;
        self.preview_rx = rx;
        self.preview_busy = false;
        self.rendered_revision = u64::MAX;
    }
    pub(super) fn timers(&mut self, ctx: &egui::Context) {
        if self.rendered_revision != self.revision
            && !self.preview_busy
            && self.last_render.elapsed() > Duration::from_millis(130)
            && self
                .preview_tx
                .send(RenderRequest {
                    revision: self.revision,
                    project: self.workspace.project().clone(),
                })
                .is_ok()
        {
            self.preview_busy = true;
            self.last_render = Instant::now();
        }
        if self.dirty
            && !self.save_running
            && !self.save_blocked
            && self.last_edit.elapsed() > Duration::from_millis(800)
        {
            if let Some(handle) = self.save_thread.take() {
                let _ = handle.join();
            }
            let w = self.workspace.clone();
            let rev = self.revision;
            let tx = self.tx.clone();
            let ctx = ctx.clone();
            self.save_running = true;
            self.jobs += 1;
            self.save_thread = Some(thread::spawn(move || {
                let _ = tx.send(Ok(Event::Saved(
                    rev,
                    storage::save_workspace(&w)
                        .err()
                        .map(|e| format!("Autosave failed: {e:#}")),
                )));
                ctx.request_repaint();
            }));
        }
        if self.dirty
            || self.preview_busy
            || self.jobs > 0
            || self.rendered_revision != self.revision
        {
            ctx.request_repaint_after(Duration::from_millis(80))
        }
    }
}
