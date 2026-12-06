use fullapp_i18n::t;
use super::preview::spawn_renderer;
use super::{AssetTarget, Event, RenderRequest, Studio};
use crate::screen::{model::*, render, services, storage};
use anyhow::Result;
use egui::TextureOptions;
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
                Ok(Event::Imported(assets, target)) => match target {
                    AssetTarget::Screenshots(project_id) => {
                        self.import_queue
                            .extend(assets.into_iter().map(|asset| (project_id.clone(), asset)));
                        self.process_imports()
                    }
                    AssetTarget::Background(id) => {
                        if let Some(s) = self
                            .document
                            .project
                            .screenshots
                            .iter_mut()
                            .find(|s| s.id == id)
                        {
                            if let Some(a) = assets.first() {
                                s.background.image_src = Some(a.src.clone());
                                s.background.kind = "image".into();
                                self.changed(true)
                            }
                        }
                    }
                    AssetTarget::Graphic(id) => {
                        if let Some(s) = self
                            .document
                            .project
                            .screenshots
                            .iter_mut()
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
                            .document
                            .project
                            .screenshots
                            .iter_mut()
                            .find(|s| s.id == id)
                        {
                            if let Some(a) = assets.into_iter().next() {
                                s.localized_images.insert(lang, a);
                                self.changed(true)
                            }
                        }
                    }
                },
                Ok(Event::Projects(projects)) => self.offer_backup(projects),
                Ok(Event::Done(message)) => self.message(message, false),
                Ok(Event::Ai(project, rev, patches)) => {
                    self.ai_running = false;
                    let patches = match patches {
                        Ok(p) => p,
                        Err(e) => {
                            let msg = format!("{e:#}");
                            self.provider_log.push((true, msg.clone()));
                            self.message(msg, true);
                            continue;
                        }
                    };
                    if rev != self.revision {
                        let msg = t!("screen-project-changed-during-generation-ai-result");
                        self.provider_log.push((true, msg.clone()));
                        self.message(msg, true)
                    } else if self.project().id == project {
                        let count = patches.len();
                        services::apply_patches(&mut self.document.project, patches);
                        self.changed(true);
                        let msg = t!("screen-ai-text-applied-undo-is-available");
                        self.provider_log.push((false, format!("{msg} ({count})")));
                        self.message(msg, false)
                    }
                }
                Ok(Event::Translation(patches)) => match patches {
                    Ok(patches) => self.receive_translations(patches),
                    Err(e) => self.message(format!("{e:#}"), true),
                },
                Ok(Event::Catalog(fonts)) => {
                    self.font_catalog = fonts;
                    self.message(&t!("screen-font-catalog-ready"), false)
                }
                Ok(Event::Font(family)) => {
                    self.local_fonts = render::text::Typography::default().families();
                    self.font_previewer = None;
                    self.font_previews.clear();
                    self.font_search = family.clone();
                    self.restart_renderer(ctx);
                    self.message(t!("screen-font-installed", family = family.as_str()), false)
                }
                Ok(Event::PickerIcons(icons)) => {
                    self.cache_picker_icons(ctx, icons);
                }
                Ok(Event::Icon(screen, id, src)) => {
                    if let Some(s) = self
                        .document
                        .project
                        .screenshots
                        .iter_mut()
                        .find(|s| s.id == screen)
                    {
                        if let Some(e) = s.elements.iter_mut().find(|e| e.id == id) {
                            e.src = Some(src);
                            self.changed(true)
                        }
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
                    let project = &self.document.project;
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
                    self.message(t!("screen-preview-failed", error = format!("{e:#}")), true)
                }
            }
        }
    }
    pub(super) fn restart_renderer(&mut self, ctx: &egui::Context) {
        let (tx, rx) = spawn_renderer(ctx.clone());
        self.preview_tx = Some(tx);
        self.preview_rx = rx;
        self.preview_busy = false;
        self.rendered_revision = u64::MAX;
    }
    pub(super) fn schedule_preview(&mut self, ctx: &egui::Context) {
        if self.preview_is_ready() || self.preview_busy {
            return;
        }
        let delay = Duration::from_millis(130);
        if let Some(remaining) = delay.checked_sub(self.last_render.elapsed()) {
            ctx.request_repaint_after(remaining);
            return;
        }
        if self.preview_tx.is_none() {
            self.restart_renderer(ctx);
        }
        let request = RenderRequest {
            revision: self.revision,
            project: self.document.project.clone(),
        };
        if let Some(tx) = &self.preview_tx {
            if tx.send(request).is_ok() {
                self.preview_busy = true;
                self.last_render = Instant::now();
            }
        }
    }

    pub(super) fn autosave(&mut self, ctx: &egui::Context) {
        if let Some(worker) = &self.save_thread {
            if !worker.is_finished() {
                ctx.request_repaint_after(Duration::from_millis(80));
                return;
            }
            match self.save_thread.take().unwrap().join() {
                Ok((revision, Ok(()))) => {
                    if revision == self.revision {
                        self.dirty = false;
                    }
                }
                Ok((_, Err(error))) => {
                    self.last_edit = Instant::now();
                    self.message(t!("screen-autosave-failed", error = format!("{error:#}")), true);
                }
                Err(_) => {
                    self.last_edit = Instant::now();
                    self.message(&t!("screen-screens-autosave-stopped-unexpectedly"), true);
                }
            }
        }
        let Some(directory) = &self.directory else {
            return;
        };
        if !self.dirty {
            return;
        }
        let delay = Duration::from_millis(800);
        if let Some(remaining) = delay.checked_sub(self.last_edit.elapsed()) {
            ctx.request_repaint_after(remaining);
            return;
        }
        let directory = directory.clone();
        let document = self.document.clone();
        let revision = self.revision;
        let ctx = ctx.clone();
        self.save_thread = Some(thread::spawn(move || {
            let result = storage::save_document(&directory, &document);
            ctx.request_repaint();
            (revision, result)
        }));
    }
}
