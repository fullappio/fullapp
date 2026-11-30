use crate::core::model::{Page, Project};
use crate::editor::canvas::screen::{Device, ScreenArgs, ScreenChrome};
use egui::{pos2, vec2, ColorImage, Rect, TextureId};
use fullapp_module::Screenshot;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, TryRecvError};

pub(crate) struct Capture<'a> {
    pub device: &'a Device,
    pub size: [f32; 2],
    pub scale: f32,
    pub safe_area: bool,
    pub dark: bool,
}

pub(crate) fn render(
    project: &Project,
    page: &Page,
    capture: &Capture<'_>,
) -> Result<image::RgbaImage, String> {
    let Capture {
        device,
        size,
        scale,
        safe_area,
        dark,
    } = *capture;
    let width = (size[0] * scale).round();
    let height = (size[1] * scale).round();
    if !scale.is_finite()
        || scale <= 0.0
        || !size.iter().all(|side| side.is_finite() && *side > 0.0)
        || width < 1.0
        || height < 1.0
        || width * height > 64_000_000.0
    {
        return Err(fullapp_i18n::t!("build-canvas-invalid-capture-dimensions"));
    }

    let ctx = egui::Context::default();
    crate::setup_style_at(&ctx, 1.0, false);
    ctx.data_mut(|data| data.insert_temp(egui::Id::new("offscreen-page-capture"), true));
    let viewport = vec2(size[0], size[1]);
    let screen = Rect::from_min_size(pos2(0.0, 0.0), viewport);
    let mut runtime = crate::editor::canvas::editor_runtime(project);
    runtime.text_scale = Some(1.0);
    let mut textures = HashMap::new();
    let mut last = None;

    for _ in 0..3 {
        let mut input = egui::RawInput {
            screen_rect: Some(screen),
            ..Default::default()
        };
        input
            .viewports
            .entry(egui::ViewportId::ROOT)
            .or_default()
            .native_pixels_per_point = Some(scale);
        let output = ctx.run(input, |ctx| {
            let painter = ctx.layer_painter(egui::LayerId::background());
            crate::editor::canvas::screen::draw_screen(
                &painter,
                screen,
                &ScreenArgs {
                    chrome: Some(ScreenChrome {
                        frame: false,
                        status_bar: false,
                        safe_area,
                    }),
                    project,
                    root: &page.root,
                    page: Some(page),
                    rt: &runtime,
                    dark,
                    preview: true,
                    time: 0.0,
                    anim_t0: 0.0,
                    s: 1.0,
                    viewport,
                    scroll: 0.0,
                    can_go_back: false,
                    device,
                },
            );
        });
        apply_texture_updates(&mut textures, &output.textures_delta)?;
        last = Some(output);
    }

    let output = last.expect("ran the capture passes");
    let mut jobs = ctx.tessellate(output.shapes, output.pixels_per_point);
    for job in &mut jobs {
        job.clip_rect = Rect::from_min_max(job.clip_rect.min * scale, job.clip_rect.max * scale);
        if let egui::epaint::Primitive::Mesh(mesh) = &mut job.primitive {
            for vertex in &mut mesh.vertices {
                vertex.pos = pos2(vertex.pos.x * scale, vertex.pos.y * scale);
            }
        }
    }
    crate::gate::audit::rasterize(&jobs, &textures, width as u32, height as u32)
        .map_err(|error| fullapp_i18n::t!("build-canvas-could-not-render-png", error = error.to_string()))
}

#[derive(Default)]
pub(crate) struct State {
    dialog: Option<Settings>,
    job: Option<Receiver<Result<Screenshot, String>>>,
}

struct Settings {
    device: Device,
    landscape: bool,
    scale: u8,
    safe_area: bool,
    dark: bool,
    language: String,
}

impl State {
    pub(crate) fn busy(&self) -> bool {
        self.job.is_some()
    }

    pub(crate) fn open(
        &mut self,
        device: Device,
        landscape: bool,
        safe_area: bool,
        dark: bool,
        language: String,
    ) {
        self.dialog = Some(Settings {
            device,
            landscape,
            safe_area,
            dark,
            language,
            scale: 2,
        });
    }

    pub(crate) fn ui(
        &mut self,
        ctx: &egui::Context,
        source: Option<(&Project, &Page)>,
        path: Option<PathBuf>,
    ) {
        let Some(settings) = &mut self.dialog else {
            return;
        };
        let Some((project, page)) = source else {
            self.dialog = None;
            return;
        };
        let modal = egui::Modal::new(egui::Id::new("build-screen-capture")).show(ctx, |ui| {
            ui.set_min_width(320.0);
            ui.heading(fullapp_i18n::t!("build-canvas-send-page-to-screen"));
            ui.label(&page.name);
            egui::ComboBox::from_id_salt("capture-device")
                .selected_text(settings.device.name)
                .show_ui(ui, |ui| {
                    for device in crate::editor::canvas::screen::DEVICES {
                        if ui
                            .selectable_label(device.name == settings.device.name, device.name)
                            .clicked()
                        {
                            settings.device = *device;
                        }
                    }
                });
            egui::ComboBox::from_id_salt("capture-language")
                .selected_text(&settings.language)
                .show_ui(ui, |ui| {
                    for language in crate::localization::codes(project) {
                        ui.selectable_value(&mut settings.language, language.clone(), language);
                    }
                });
            ui.horizontal(|ui| {
                ui.label(fullapp_i18n::t!("build-canvas-pixel-scale"));
                for scale in [1, 2, 3] {
                    ui.selectable_value(&mut settings.scale, scale, format!("{scale}×"));
                }
            });
            ui.horizontal(|ui| {
                ui.checkbox(&mut settings.landscape, fullapp_i18n::t!("build-canvas-landscape"));
                ui.checkbox(&mut settings.safe_area, fullapp_i18n::t!("build-canvas-safe-area"));
                ui.checkbox(&mut settings.dark, fullapp_i18n::t!("build-canvas-dark"));
            });
            ui.horizontal(|ui| {
                (
                    ui.button(fullapp_i18n::t!("cancel")).clicked(),
                    ui.button(fullapp_i18n::t!("build-canvas-send-to-screen")).clicked(),
                )
            })
            .inner
        });
        let (cancel, send) = modal.inner;
        if send {
            let settings = self.dialog.take().expect("open dialog");
            let ctx = ctx.clone();
            let project = project.clone();
            let page_id = page.id;
            let (tx, rx) = std::sync::mpsc::channel();
            self.job = Some(rx);
            std::thread::spawn(move || {
                let result = crate::render::media::with_project_file(path, || {
                    render_screenshot(&project, page_id, &settings)
                });
                let _ = tx.send(result);
                ctx.request_repaint();
            });
        } else if cancel || modal.should_close() {
            self.dialog = None;
        }
    }

    pub(crate) fn result(&mut self) -> Option<Result<Screenshot, String>> {
        let result = match self.job.as_ref()?.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => {
                Err(fullapp_i18n::t!("build-canvas-capture-stopped"))
            }
        };
        self.job = None;
        Some(result)
    }
}

fn render_screenshot(
    project: &Project,
    page_id: u64,
    settings: &Settings,
) -> Result<Screenshot, String> {
    let page = project
        .page(page_id)
        .ok_or_else(|| fullapp_i18n::t!("build-canvas-page-no-longer-available"))?;
    let size = crate::editor::canvas::screen::device_size(&settings.device, settings.landscape);
    let image = crate::localization::with_running_language(settings.language.clone(), || {
        render(
            project,
            page,
            &Capture {
                device: &settings.device,
                size: [size.x, size.y],
                scale: settings.scale.into(),
                safe_area: settings.safe_area,
                dark: settings.dark,
            },
        )
    })?;
    let size = [image.width(), image.height()];
    let mut encoded = std::io::Cursor::new(Vec::new());
    image
        .write_to(&mut encoded, image::ImageFormat::Png)
        .map_err(|error| error.to_string())?;
    Ok(Screenshot {
        name: format!("{} · {}", page.name, settings.device.name),
        image_png: encoded.into_inner(),
        size,
        language: Some(settings.language.clone()),
    })
}

fn apply_texture_updates(
    textures: &mut HashMap<TextureId, ColorImage>,
    delta: &egui::TexturesDelta,
) -> Result<(), String> {
    for (id, change) in &delta.set {
        let egui::ImageData::Color(source) = &change.image;
        if let Some([x, y]) = change.pos {
            let target = textures
                .get_mut(id)
                .ok_or("Capture texture updated before initialization.")?;
            if x + source.size[0] > target.size[0] || y + source.size[1] > target.size[1] {
                return Err("Capture texture update overflowed its atlas.".into());
            }
            for row in 0..source.size[1] {
                let start = (y + row) * target.size[0] + x;
                target.pixels[start..start + source.size[0]].copy_from_slice(
                    &source.pixels[row * source.size[0]..(row + 1) * source.size[0]],
                );
            }
        } else {
            textures.insert(*id, (**source).clone());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exports_the_requested_device_language_and_scale_without_replacing_the_running_locale() {
        let project = Project::blank("Capture fixture");
        let settings = Settings {
            device: Device {
                name: "Test device",
                w: 48.0,
                h: 72.0,
                kind: crate::editor::canvas::screen::DeviceKind::Phone,
                island: false,
                foldable: false,
            },
            landscape: true,
            scale: 2,
            safe_area: false,
            dark: false,
            language: "fr".into(),
        };
        crate::localization::with_running_language("en".into(), || {
            let shot = render_screenshot(&project, project.initial_page, &settings).unwrap();
            assert_eq!(shot.language.as_deref(), Some("fr"));
            assert_eq!(shot.size, [144, 96]);
            let png = image::load_from_memory_with_format(&shot.image_png, image::ImageFormat::Png)
                .unwrap();
            assert_eq!([png.width(), png.height()], shot.size);
            assert_eq!(crate::localization::shown_language(&project), "en");
        });
    }
}
