use super::Studio;
use crate::screen::model::Project;
use fullapp_store::History;
use std::time::{Duration, Instant};

const STEPS: usize = 12;
const MEMORY: usize = 128 * 1024 * 1024;
const GROUP: Duration = Duration::from_millis(700);

pub(super) fn new() -> History<Project> {
    History::new(STEPS).with_memory(MEMORY, project_asset_bytes)
}

impl Studio {
    pub(super) fn begin_edit(&mut self) {
        self.checkpoint = self.project().clone();
        self.history.break_group();
    }

    pub(super) fn undo_edit(&mut self) {
        if self.history.undo(&mut self.document.project) {
            self.restore_edit();
        }
    }

    pub(super) fn redo_edit(&mut self) {
        if self.history.redo(&mut self.document.project) {
            self.restore_edit();
        }
    }

    fn restore_edit(&mut self) {
        self.selected_element = None;
        self.selected_popout = None;
        self.canvas_drag = None;
        self.transfer_target = None;
        self.begin_edit();
        self.changed(false);
    }

    pub(super) fn changed(&mut self, undo: bool) {
        if undo {
            let checkpoint = &self.checkpoint;
            self.history.record_within(|| checkpoint.clone(), Instant::now(), GROUP);
            self.checkpoint = self.project().clone();
        }
        self.revision += 1;
        self.dirty = true;
        self.last_edit = Instant::now();
    }
    pub(super) fn reset_history(&mut self) {
        self.history.clear();
        self.checkpoint = self.project().clone();
        self.textures.clear();
        self.source = None;
        self.transfer_target = None;
        self.canvas_drag = None;
        self.selected_element = None;
        self.selected_popout = None;
    }
}

fn project_asset_bytes(project: &Project) -> usize {
    project
        .screenshots
        .iter()
        .map(|s| {
            s.localized_images
                .values()
                .map(|a| a.src.len())
                .sum::<usize>()
                + s.background.image_src.as_ref().map_or(0, String::len)
                + s.elements
                    .iter()
                    .map(|e| e.src.as_ref().map_or(0, String::len))
                    .sum::<usize>()
        })
        .sum()
}
