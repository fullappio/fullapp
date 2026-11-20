//! Editor commands invoked by native controls and keyboard shortcuts.
use super::{AssetTarget, Event, FontTarget, Studio};
use crate::{model::*, render, storage};
use eframe::egui;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ProjectDialog {
    New,
    Rename,
}

pub(super) enum Command {
    Import,
    Translate(FontTarget),
    ImportBackground,
    ImportGraphic,
    Fonts(FontTarget, egui::Rect),
    IconPicker,
    EmojiPicker,
    NewProject,
    RenameProject,
    DeleteProject,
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
                let project = self.workspace.project_mut();
                if let Some(style) = project.screenshots.get(from).map(Screenshot::style)
                    && let Some(target) = project.screenshots.get_mut(to)
                {
                    target.apply_style(&style);
                    self.changed(true);
                }
                self.transfer_target = None;
            }
            Command::Translate(target) => self.open_translation(target),
            Command::Import => self.pick_images(
                ctx,
                AssetTarget::Screenshots(self.workspace.project().id.clone()),
            ),
            Command::ImportBackground => {
                if let Some(s) = self.workspace.project().current() {
                    self.pick_images(ctx, AssetTarget::Background(s.id.clone()))
                }
            }
            Command::ImportGraphic => {
                if let Some(s) = self.workspace.project().current() {
                    self.pick_images(ctx, AssetTarget::Graphic(s.id.clone()))
                }
            }
            Command::Replace(lang) => {
                if let Some(s) = self.workspace.project().current() {
                    self.pick_images(ctx, AssetTarget::Localized(s.id.clone(), lang))
                }
            }
            Command::RemoveLocalized(lang) => {
                if let Some(s) = self.workspace.project_mut().current_mut() {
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
            Command::RenameProject => {
                self.project_name = self.workspace.project().name.clone();
                self.project_dialog = Some(ProjectDialog::Rename);
            }
            Command::NewProject => {
                self.project_name.clear();
                self.project_duplicate_from = None;
                self.project_dialog = Some(ProjectDialog::New)
            }
            Command::DeleteProject => self.delete_project = true,
            Command::Blank => {
                self.workspace.project_mut().add_blank();
                self.changed(true)
            }
            Command::DuplicateScreenshot(i) => {
                if let Some(mut s) = self.workspace.project().screenshots.get(i).cloned() {
                    s = s.duplicate();
                    s.name = format!("{} copy", s.name);
                    self.workspace.project_mut().screenshots.insert(i + 1, s);
                    self.workspace.project_mut().selected_index = i + 1;
                    self.changed(true)
                }
            }
            Command::DeleteScreenshot(i) => {
                let p = self.workspace.project_mut();
                if i < p.screenshots.len() {
                    p.screenshots.remove(i);
                    p.normalize();
                    self.selected_element = None;
                    self.selected_popout = None;
                    self.changed(true)
                }
            }
            Command::MoveScreenshot(a, b) => {
                let p = self.workspace.project_mut();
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
                if i < self.workspace.project().screenshots.len() {
                    self.workspace.project_mut().selected_index = i;
                    self.selected_element = None;
                    self.selected_popout = None;
                    self.checkpoint = self.workspace.project().clone();
                    self.changed(false)
                }
            }
            Command::ApplyStyleAll => {
                if let Some(source) = self.workspace.project().current() {
                    let style = source.style();
                    let source = source.id.clone();
                    for s in &mut self.workspace.project_mut().screenshots {
                        if s.id != source {
                            s.apply_style(&style)
                        }
                    }
                    self.changed(true)
                }
            }
            Command::ImportBackup => {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("AppScreen project", &["json"])
                    .pick_file()
                {
                    self.job(ctx, "Importing projects…", move || {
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
                    let projects = self.workspace.projects.clone();
                    self.job(ctx, "Saving project backup…", move || {
                        storage::export_projects(&path, &projects)?;
                        Ok(Event::Done(format!("Backup saved: {}", path.display())))
                    })
                }
            }
            Command::ExportPng => {
                if let Some(s) = self.workspace.project().current()
                    && let Some(path) = rfd::FileDialog::new()
                        .set_file_name(format!("{}.png", storage::safe_name(&s.name)))
                        .add_filter("PNG", &["png"])
                        .save_file()
                {
                    let p = self.workspace.project().clone();
                    self.job(ctx, "Exporting full-resolution PNG…", move || {
                        render::export_png(&p, &path)?;
                        Ok(Event::Done(format!("Exported {}", path.display())))
                    })
                }
            }
            Command::ExportZip(all) => {
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name("appscreen-screenshots.zip")
                    .add_filter("ZIP", &["zip"])
                    .save_file()
                {
                    let p = self.workspace.project().clone();
                    let progress = self.export_progress.clone();
                    progress.store(0, std::sync::atomic::Ordering::Relaxed);
                    self.job(ctx, "Exporting screenshots…", move || {
                        let lang = if all {
                            None
                        } else {
                            Some(p.current_language.as_str())
                        };
                        render::export_zip(&p, &path, lang, |p| {
                            progress.store((p * 100.) as u32, std::sync::atomic::Ordering::Relaxed)
                        })?;
                        Ok(Event::Done(format!("Exported {}", path.display())))
                    })
                }
            }
            Command::Undo => {
                if let Some(p) = self.history.pop() {
                    self.redo.push(self.workspace.project().clone());
                    *self.workspace.project_mut() = p;
                    self.checkpoint = self.workspace.project().clone();
                    self.changed(false)
                }
            }
            Command::Redo => {
                if let Some(p) = self.redo.pop() {
                    self.history.push(self.workspace.project().clone());
                    *self.workspace.project_mut() = p;
                    self.checkpoint = self.workspace.project().clone();
                    self.changed(false)
                }
            }
        }
    }

    pub(super) fn create_project(&mut self) {
        let name = self.project_name.trim();
        let project = self
            .project_duplicate_from
            .as_ref()
            .and_then(|id| self.workspace.projects.iter().find(|p| &p.id == id))
            .map(|p| p.duplicate(name))
            .unwrap_or_else(|| Project {
                name: name.into(),
                ..Default::default()
            });
        self.workspace.projects.push(project);
        self.workspace.selected = self.workspace.projects.len() - 1;
        self.reset_history();
        self.changed(false);
    }
}
