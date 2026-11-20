//! Undo checkpoints and bounded project history.
use super::Studio;
use crate::model::Project;
use std::time::{Duration, Instant};

impl Studio {
    pub(super) fn changed(&mut self, undo: bool) {
        if undo {
            if self.last_history.elapsed() > Duration::from_millis(700) || self.history.is_empty() {
                self.history.push(self.checkpoint.clone());
                while self.history.len() > 1
                    && (self.history.len() > 12
                        || self.history.iter().map(project_asset_bytes).sum::<usize>()
                            > 128 * 1024 * 1024)
                {
                    self.history.remove(0);
                }

                self.redo.clear()
            }
            self.last_history = Instant::now();
            self.checkpoint = self.workspace.project().clone();
        }
        self.revision += 1;
        self.dirty = true;
        self.last_edit = Instant::now();
    }
    pub(super) fn reset_history(&mut self) {
        self.history.clear();
        self.redo.clear();
        self.checkpoint = self.workspace.project().clone();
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
