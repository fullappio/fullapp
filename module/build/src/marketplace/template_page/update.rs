use super::*;
use crate::marketplace::import::update as sync;
use egui::RichText;
use fullapp_i18n::t;
use fullapp_theme::Role;

pub(super) struct Job {
    progress: Arc<sync::Progress>,
    handle: JoinHandle<Result<sync::Report, String>>,
    root: PathBuf,
}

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

pub(super) fn poll(state: &mut State) {
    if !state.update.as_ref().is_some_and(|job| job.handle.is_finished()) {
        return;
    }
    let job = state.update.take().unwrap();
    let result = job
        .handle
        .join()
        .unwrap_or_else(|_| Err(t!("build-marketplace-update-stopped")));
    state.update_result = Some(result.map(|report| report.summary()));
    let shown = match (&state.catalog, state.selected) {
        (Some(Ok(catalog)), Some(i)) => catalog.listings.get(i).map(|l| l.id.clone()),
        _ => None,
    };
    if !job.root.join("catalog.json").is_file() {
        return;
    }
    let fresh = Catalog::read(&job.root).map(Arc::new);
    state.selected = shown.and_then(|id| fresh.as_ref().ok()?.listings.iter().position(|l| l.id == id));
    state.catalog = Some(fresh);
}

pub(super) fn bar(state: &mut State, ui: &mut Ui, p: Palette, root: Option<&Path>, label: &str) {
    ui.horizontal_wrapped(|ui| {
        let running = state.update.as_ref().map(|job| job.progress.clone());
        match running {
            Some(progress) => {
                let step = progress.step();
                ui.add(egui::Spinner::new().size(14.0));
                let fraction = if step.total > 0 { step.done as f32 / step.total as f32 } else { 0.0 };
                let counts = if step.total > 0 { format!(" {} / {}", step.done, step.total) } else { String::new() };
                let phase = if step.phase.is_empty() { t!("build-marketplace-starting") } else { step.phase.to_string() };
                ui.add(
                    egui::ProgressBar::new(fraction)
                        .desired_width(260.0)
                        .text(format!("{phase}{counts}")),
                );
                if step.failed > 0 {
                    ui.label(RichText::new(t!("build-marketplace-n-failed", count = step.failed.to_string())).size(12.0).color(p.muted));
                }
                if progress.stopped() {
                    ui.label(RichText::new(t!("build-marketplace-stopping")).size(12.0).color(p.muted));
                } else if ui.small_button(t!("build-marketplace-stop")).on_hover_text(t!("build-marketplace-stop-tip")).clicked() {
                    progress.stop.store(true, std::sync::atomic::Ordering::Relaxed);
                }
                ui.ctx().request_repaint_after(Duration::from_millis(250));
            }
            None => {
                if let Some(root) = root {
                    let button = ui
                        .button(label)
                        .on_hover_text(t!("build-marketplace-update-tip"));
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
                ui.label(RichText::new(e).size(12.0).color(p.get(Role::BuildMarketplaceError)));
            }
            None => {}
        }
    });
}
