//! Native framebuffer capture for visual comparison; uses an isolated APPSCREEN_DATA_DIR.
use eframe::egui;
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
struct Capture {
    app: appscreen::app::Studio,
    path: PathBuf,
    started: Instant,
    requested: bool,
    finished: Arc<AtomicBool>,
}
impl eframe::App for Capture {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        self.app.ui(ui, frame);
        if self.finished.load(Ordering::SeqCst) {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        if !self.requested
            && self.started.elapsed() > Duration::from_secs(2)
            && (self.app.visual_is_ready() || self.started.elapsed() > Duration::from_secs(45))
        {
            self.requested = true;
            let path = self.path.clone();
            let done = self.finished.clone();
            let ctx = ui.ctx().clone();
            ui.ctx().request_screenshot(move |image| {
                let bytes: Vec<_> = image.pixels.iter().flat_map(|p| p.to_array()).collect();
                let bitmap =
                    image::RgbaImage::from_raw(image.width() as u32, image.height() as u32, bytes)
                        .expect("framebuffer dimensions");
                bitmap.save(&path).expect("save framebuffer");
                done.store(true, Ordering::SeqCst);
                ctx.request_repaint();
            });
        }
        ui.ctx().request_repaint_after(Duration::from_millis(40));
    }
    fn on_exit(&mut self, gl: Option<&eframe::glow::Context>) {
        self.app.on_exit(gl)
    }
}
fn main() -> anyhow::Result<()> {
    anyhow::ensure!(
        std::env::var_os("APPSCREEN_DATA_DIR").is_some(),
        "Set an isolated APPSCREEN_DATA_DIR before taking a reference capture"
    );
    let path = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .ok_or_else(|| anyhow::anyhow!("Usage: capture_native output.png"))?;
    if let Some(p) = path.parent() {
        std::fs::create_dir_all(p)?;
    }
    let storage = tempfile::tempdir()?;
    let options = eframe::NativeOptions {
        persistence_path: Some(storage.path().to_path_buf()),
        persist_window: false,
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1440., 900.])
            .with_decorations(false),
        ..Default::default()
    };
    eframe::run_native(
        "AppScreen visual comparison",
        options,
        Box::new(move |cc| {
            cc.egui_ctx.set_pixels_per_point(1.);
            Ok(Box::new(Capture {
                app: appscreen::app::Studio::new(cc),
                path,
                started: Instant::now(),
                requested: false,
                finished: Default::default(),
            }))
        }),
    )
    .map_err(|e| anyhow::anyhow!("{e}"))
}
