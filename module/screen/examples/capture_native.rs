//! Native framebuffer capture for visual comparison of the embedded Screens editor.
use eframe::egui;
use fullapp_module::{Module, ProjectDirs, Shell};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

struct Capture {
    module: Box<dyn Module>,
    path: PathBuf,
    started: Instant,
    requested: bool,
}

impl eframe::App for Capture {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut shell = Shell::new(false);
        self.module.tick(ctx, &mut shell);
        egui::TopBottomPanel::top("host-toolbar").show(ctx, |ui| {
            ui.horizontal(|ui| self.module.toolbar(ui, &mut shell));
        });
        self.module.ui(ctx, &mut shell);
        let bitmap = ctx.input(|input| {
            input.events.iter().find_map(|event| match event {
                egui::Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });
        if let Some(image) = bitmap {
            let bytes = image.pixels.iter().flat_map(|p| p.to_array()).collect();
            image::RgbaImage::from_raw(image.width() as u32, image.height() as u32, bytes)
                .expect("framebuffer dimensions")
                .save(&self.path)
                .expect("save framebuffer");
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else if !self.requested && self.started.elapsed() > Duration::from_secs(3) {
            self.requested = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
        }
        ctx.request_repaint_after(Duration::from_millis(40));
    }
}

fn main() -> anyhow::Result<()> {
    let fixture = std::env::var_os("APPSCREEN_DATA_DIR")
        .map(PathBuf::from)
        .ok_or_else(|| {
            anyhow::anyhow!("Set APPSCREEN_DATA_DIR to a generated fixture directory")
        })?;
    let path = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .ok_or_else(|| anyhow::anyhow!("Usage: capture_native output.png"))?;
    if let Some(p) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(p)?;
    }

    let mut module = fullapp_screen::module();
    module
        .open(&ProjectDirs::new(fixture.join("project.json")))
        .map_err(anyhow::Error::msg)?;
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1440., 900.])
            .with_decorations(false),
        ..Default::default()
    };
    eframe::run_native(
        "Screens visual comparison",
        options,
        Box::new(move |cc| {
            let mut fonts = egui::FontDefinitions::default();
            fullapp_screen::register_fonts(&mut fonts);
            cc.egui_ctx.set_fonts(fonts);
            cc.egui_ctx.set_pixels_per_point(1.);
            Ok(Box::new(Capture {
                module,
                path,
                started: Instant::now(),
                requested: false,
            }))
        }),
    )
    .map_err(|e| anyhow::anyhow!("{e}"))
}
