use super::{AssetTarget, Event, FontTarget, Studio};
use crate::screen::{model::*, render, storage};
use fullapp_i18n::t;

pub(super) enum Command {
    Import,
    Translate(FontTarget),
    ImportBackground,
    ImportGraphic,
    Fonts(FontTarget, egui::Rect),
    IconPicker,
    EmojiPicker,
    Blank,
    DuplicateScreenshot(usize),
    DeleteScreenshot(usize),
    MoveScreenshot(usize, usize),
    Select(usize),
    TransferStyle(usize, usize),
    ApplyStyleAll,
    ImportBackup,
    ExportBackup,
    ExportPng,
    ExportZip(bool),
    Replace(String),
    RemoveLocalized(String),
    Undo,
    Redo,
}
impl Studio {
    pub(super) fn run_command(&mut self, ctx: &egui::Context, c: Command) {
        match c {
            Command::TransferStyle(from, to) => {
                let project = &mut self.document.project;
                if let Some(style) = project.screenshots.get(from).map(Screenshot::style) {
                    if let Some(target) = project.screenshots.get_mut(to) {
                        target.apply_style(&style);
                        self.changed(true);
                    }
                }
                self.transfer_target = None;
            }
            Command::Translate(target) => self.open_translation(target),
            Command::Import => {
                self.pick_images(ctx, AssetTarget::Screenshots(self.project().id.clone()))
            }
            Command::ImportBackground => {
                if let Some(s) = self.project().current() {
                    self.pick_images(ctx, AssetTarget::Background(s.id.clone()))
                }
            }
            Command::ImportGraphic => {
                if let Some(s) = self.project().current() {
                    self.pick_images(ctx, AssetTarget::Graphic(s.id.clone()))
                }
            }
            Command::Replace(lang) => {
                if let Some(s) = self.project().current() {
                    self.pick_images(ctx, AssetTarget::Localized(s.id.clone(), lang))
                }
            }
            Command::RemoveLocalized(lang) => {
                if let Some(s) = self.document.project.current_mut() {
                    s.localized_images.remove(&lang);
                    self.changed(true)
                }
            }
            Command::Fonts(target, anchor) => {
                self.font_anchor = Some(anchor);
                self.font_category = "popular".into();
                self.font_target = target;
                self.fonts_open = true;
                self.picker_focus = true;
                self.font_search.clear()
            }
            Command::IconPicker => {
                self.icons_open = !self.icons_open;
                self.picker_requested.clear();
                self.picker_focus = self.icons_open;
                self.emoji_open = false;
                self.picker_category = "popular".into();
                self.picker_search.clear()
            }
            Command::EmojiPicker => {
                self.emoji_open = !self.emoji_open;
                self.picker_focus = self.emoji_open;
                self.icons_open = false;
                self.picker_category = "popular".into();
                self.picker_search.clear()
            }
            Command::Blank => {
                self.document.project.add_blank();
                self.changed(true)
            }
            Command::DuplicateScreenshot(i) => {
                if let Some(mut s) = self.project().screenshots.get(i).cloned() {
                    s = s.duplicate();
                    s.name = format!("{} copy", s.name);
                    self.document.project.screenshots.insert(i + 1, s);
                    self.document.project.selected_index = i + 1;
                    self.changed(true)
                }
            }
            Command::DeleteScreenshot(i) => {
                let p = &mut self.document.project;
                if i < p.screenshots.len() {
                    p.screenshots.remove(i);
                    p.normalize();
                    self.selected_element = None;
                    self.selected_popout = None;
                    self.changed(true)
                }
            }
            Command::MoveScreenshot(a, b) => {
                let p = &mut self.document.project;
                if a < p.screenshots.len() && b < p.screenshots.len() {
                    let id = p.current().map(|s| s.id.clone());
                    let item = p.screenshots.remove(a);
                    p.screenshots.insert(b, item);
                    p.selected_index = id
                        .and_then(|id| p.screenshots.iter().position(|s| s.id == id))
                        .unwrap_or(0);
                    self.changed(true)
                }
            }
            Command::Select(i) => {
                if i < self.project().screenshots.len() {
                    self.document.project.selected_index = i;
                    self.selected_element = None;
                    self.selected_popout = None;
                    self.checkpoint = self.project().clone();
                    self.changed(false)
                }
            }
            Command::ApplyStyleAll => {
                if let Some(source) = self.project().current() {
                    let style = source.style();
                    let source = source.id.clone();
                    for s in &mut self.document.project.screenshots {
                        if s.id != source {
                            s.apply_style(&style)
                        }
                    }
                    self.changed(true)
                }
            }
            Command::ImportBackup => {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter(&t!("screen-appscreen-project"), &["json"])
                    .pick_file()
                {
                    self.job(ctx, &t!("screen-importing-projects"), move || {
                        Ok(Event::Projects(storage::import_projects(&path)?))
                    })
                }
            }
            Command::ExportBackup => {
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name("appscreen-projects.json")
                    .add_filter("JSON", &["json"])
                    .save_file()
                {
                    let projects = vec![self.project().clone()];
                    self.job(ctx, &t!("screen-saving-project-backup"), move || {
                        storage::export_projects(&path, &projects)?;
                        Ok(Event::Done(t!(
                            "screen-backup-saved",
                            path = path.display().to_string()
                        )))
                    })
                }
            }
            Command::ExportPng => {
                if let Some(s) = self.project().current() {
                    if let Some(path) = rfd::FileDialog::new()
                        .set_file_name(format!("{}.png", storage::safe_name(&s.name)))
                        .add_filter("PNG", &["png"])
                        .save_file()
                    {
                        let p = self.project().clone();
                        self.job(
                            ctx,
                            &t!("screen-exporting-full-resolution-png"),
                            move || {
                                render::export_png(&p, &path)?;
                                Ok(Event::Done(t!(
                                    "screen-exported-path",
                                    path = path.display().to_string()
                                )))
                            },
                        )
                    }
                }
            }
            Command::ExportZip(all) => {
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name("appscreen-screenshots.zip")
                    .add_filter("ZIP", &["zip"])
                    .save_file()
                {
                    let p = self.project().clone();
                    let progress = self.export_progress.clone();
                    progress.store(0, std::sync::atomic::Ordering::Relaxed);
                    self.job(ctx, &t!("screen-exporting-screenshots"), move || {
                        let lang = if all {
                            None
                        } else {
                            Some(p.current_language.as_str())
                        };
                        render::export_zip(&p, &path, lang, |p| {
                            progress.store((p * 100.) as u32, std::sync::atomic::Ordering::Relaxed)
                        })?;
                        Ok(Event::Done(t!(
                            "screen-exported-path",
                            path = path.display().to_string()
                        )))
                    })
                }
            }
            Command::Undo => self.undo_edit(),
            Command::Redo => self.redo_edit(),
        }
    }

    pub(super) fn offer_backup(&mut self, mut projects: Vec<Project>) {
        if projects.len() == 1 && self.project().screenshots.is_empty() {
            self.import_backup(projects.remove(0));
        } else {
            self.backup_projects = projects;
        }
    }

    pub(super) fn import_backup(&mut self, project: Project) {
        self.begin_edit();
        self.document.project = project;
        self.textures.clear();
        self.source = None;
        self.selected_element = None;
        self.selected_popout = None;
        self.transfer_target = None;
        self.canvas_drag = None;
        self.pending_import = None;
        self.import_queue.clear();
        self.changed(true);
        self.message(&t!("screen-appscreen-project-imported"), false);
    }
}
