//! « Update marketplace » on the Templates page: the marketplace folder brought up to date in the background
//! (crate::marketplace::import::update), its progress and a Stop button while it runs, then its report; the page's
//! catalogue is read again once it is done.

use super::*;
use crate::marketplace::import::update as sync;
use egui::{Color32, RichText};

/// An update running.
pub(super) struct Job {
    progress: Arc<sync::Progress>,
    handle: JoinHandle<Result<sync::Report, String>>,
    root: PathBuf,
}

/// Starts updating `root` (created when missing), unless an update runs already.
pub(super) fn start(state: &mut State, root: PathBuf) {
    if state.update.is_some() {
        return;
    }
    let progress = Arc::new(sync::Progress::default());
    let (shared, folder) = (progress.clone(), root.clone());
    match std::thread::Builder::new()
        .name("marketplace-update".into())
        .spawn(move || sync::update(&folder, &sync::Options::default(), &shared))
    {
        Ok(handle) => {
            state.update = Some(Job { progress, handle, root });
            state.update_result = None;
        }
        Err(e) => state.update_result = Some(Err(e.to_string())),
    }
}

/// Once the update is done: its report kept, and the catalogue read again (the template shown kept by its id).
pub(super) fn poll(state: &mut State) {
    if !state.update.as_ref().is_some_and(|job| job.handle.is_finished()) {
        return;
    }
    let job = state.update.take().unwrap();
    let result = job
        .handle
        .join()
        .unwrap_or_else(|_| Err("The marketplace update stopped.".into()));
    state.update_result = Some(result.map(|report| report.summary()));
    let shown = match (&state.catalog, state.selected) {
        (Some(Ok(catalog)), Some(i)) => catalog.listings.get(i).map(|l| l.id.clone()),
        _ => None,
    };
    // A stopped or failed update may have fetched sources too: the folder is read again whatever happened.
    if !job.root.join("catalog.json").is_file() {
        return;
    }
    let fresh = Catalog::read(&job.root).map(Arc::new);
    state.selected = shown.and_then(|id| fresh.as_ref().ok()?.listings.iter().position(|l| l.id == id));
    state.catalog = Some(fresh);
}

/// The update's row: its button (when `root` is given), else its progress and Stop; then its last report.
pub(super) fn bar(state: &mut State, ui: &mut Ui, p: Palette, root: Option<&Path>, label: &str) {
    ui.horizontal_wrapped(|ui| {
        let running = state.update.as_ref().map(|job| job.progress.clone());
        match running {
            Some(progress) => {
                let step = progress.step();
                ui.add(egui::Spinner::new().size(14.0));
                let fraction = if step.total > 0 { step.done as f32 / step.total as f32 } else { 0.0 };
                let counts = if step.total > 0 { format!(" {} / {}", step.done, step.total) } else { String::new() };
                ui.add(
                    egui::ProgressBar::new(fraction)
                        .desired_width(260.0)
                        .text(format!("{}{counts}", if step.phase.is_empty() { "Starting" } else { step.phase })),
                );
                if step.failed > 0 {
                    ui.label(RichText::new(format!("{} failed", step.failed)).size(12.0).color(p.muted));
                }
                if progress.stopped() {
                    ui.label(RichText::new("Stopping…").size(12.0).color(p.muted));
                } else if ui.small_button("Stop").on_hover_text("Stop the update; it goes on where it stopped next time").clicked() {
                    progress.stop.store(true, std::sync::atomic::Ordering::Relaxed);
                }
                ui.ctx().request_repaint_after(Duration::from_millis(250));
            }
            None => {
                if let Some(root) = root {
                    let button = ui
                        .button(label)
                        .on_hover_text("Fetch the new and changed templates, prices and reviews from the FlutterFlow marketplace");
                    if button.clicked() {
                        start(state, root.to_path_buf());
                    }
                }
            }
        }
        match &state.update_result {
            Some(Ok(summary)) => {
                ui.label(RichText::new(summary).size(12.0).color(p.muted));
            }
            Some(Err(e)) => {
                ui.label(RichText::new(e).size(12.0).color(Color32::from_rgb(214, 69, 65)));
            }
            None => {}
        }
    });
}
