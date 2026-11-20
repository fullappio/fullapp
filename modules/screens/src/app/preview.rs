//! CPU composition worker for the active screen and neighboring previews.
use super::{Preview, PreviewResult, RenderRequest, image_data};
use crate::render::{self, Renderer};
use anyhow::Result;
use eframe::egui;
use std::{
    sync::mpsc::{self, Receiver, Sender},
    thread,
};

pub(super) fn spawn_renderer(
    ctx: egui::Context,
) -> (Sender<RenderRequest>, Receiver<PreviewResult>) {
    let (preview_tx, requests) = mpsc::channel::<RenderRequest>();
    let (results, preview_rx) = mpsc::channel();
    thread::spawn(move || {
        let mut renderer = Renderer::default();
        while let Ok(request) = requests.recv() {
            let result = (|| -> Result<Preview> {
                let mut p = request.project;
                let empty = p.current().is_none();
                if empty {
                    p.add_blank();
                    p.current_mut().unwrap().id = "empty".into();
                }
                let mut images = vec![];
                let selected = p.selected_index;
                for i in selected.saturating_sub(2)..=(selected + 2).min(p.screenshots.len() - 1) {
                    if let Some(s) = p.screenshots.get(i) {
                        let image = if i == selected {
                            renderer.render(&p, i, &p.current_language, Some(1100))?
                        } else {
                            renderer.render_secondary(&p, i, &p.current_language, Some(350))?
                        };
                        images.push((s.id.clone(), image_data(&image)));
                        if let Some(src) = &s.background.image_src {
                            let background = renderer.image(src)?;
                            let thumb = render::thumbnail(background.as_ref(), 900, 900);
                            images.push((format!("bg:{}", s.id), image_data(&thumb)));
                        }
                        for e in &s.elements {
                            if e.kind != "text" {
                                let thumb = renderer.element_thumbnail(e, &p.current_language)?;
                                images
                                    .push((format!("element-thumb:{}", e.id), image_data(&thumb)));
                            }
                        }
                        if let Some(a) = s.asset(&p.current_language, &p.project_languages) {
                            let asset = renderer.image(&a.src)?;
                            let thumb = render::thumbnail(asset.as_ref(), 48, 84);
                            images.push((format!("thumb:{}", s.id), image_data(&thumb)));
                        }
                    }
                }
                let source = if let Some(a) = p
                    .current()
                    .and_then(|s| s.asset(&p.current_language, &p.project_languages))
                {
                    let image = renderer.image(&a.src)?;
                    let thumb = render::thumbnail(image.as_ref(), 900, 700);
                    Some(image_data(&thumb))
                } else {
                    None
                };
                Ok(Preview {
                    images,
                    source,
                    project_id: p.id.clone(),
                    screenshot_id: if empty {
                        String::new()
                    } else {
                        p.current().map(|s| s.id.clone()).unwrap_or_default()
                    },
                    language: p.current_language.clone(),
                })
            })();
            if results
                .send(PreviewResult {
                    revision: request.revision,
                    result,
                })
                .is_err()
            {
                break;
            }
            ctx.request_repaint();
        }
    });

    (preview_tx, preview_rx)
}
