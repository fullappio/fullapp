//! The upstream anchored font picker, including real font previews.
use super::{
    Event, FontTarget, Studio,
    theme::{self, Palette},
};
use crate::{
    render::{self, text::TextSpec},
    services,
};
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use std::sync::OnceLock;
impl Studio {
    pub(super) fn font_dialog(&mut self, ctx: &egui::Context) {
        let Some(anchor) = self.font_anchor else {
            return;
        };
        let mut selected = None;
        let mut load_catalog = false;
        let mut category = self.font_category.clone();
        let current = self
            .workspace
            .project()
            .current()
            .map(|s| match &self.font_target {
                super::FontTarget::Headline => s.text.headline_font.clone(),
                super::FontTarget::Subheadline => s.text.subheadline_font.clone(),
                super::FontTarget::Element(id) => s
                    .elements
                    .iter()
                    .find(|e| &e.id == id)
                    .map_or(String::new(), |e| e.font.clone()),
            })
            .unwrap_or_default();
        let area = egui::Area::new(egui::Id::unique("font-picker-dropdown"))
            .order(egui::Order::Foreground)
            .fixed_pos(Pos2::new(anchor.left(), anchor.bottom() + 4.))
            .show(ctx, |ui| {
                let p = Palette::get(ui);
                egui::Frame::NONE
                    .fill(p.panel)
                    .stroke(Stroke::new(1., p.border))
                    .corner_radius(8)
                    .shadow(egui::epaint::Shadow {
                        offset: [0, 8],
                        blur: 32,
                        spread: 0,
                        color: Color32::from_black_alpha(100),
                    })
                    .show(ui, |ui| {
                        ui.set_width(anchor.width() - 2.);
                        let (search_rect, _) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 57.),
                            Sense::hover(),
                        );
                        let icon = Rect::from_center_size(
                            search_rect.left_center() + Vec2::new(20., 0.),
                            Vec2::splat(16.),
                        );
                        ui.painter().circle_stroke(
                            icon.center() - Vec2::splat(2.),
                            5.,
                            Stroke::new(1.4, p.muted),
                        );
                        ui.painter().line_segment(
                            [
                                icon.center() + Vec2::splat(2.),
                                icon.right_bottom() - Vec2::splat(1.),
                            ],
                            Stroke::new(1.4, p.muted),
                        );
                        let input = Rect::from_min_max(
                            search_rect.min + Vec2::new(36., 10.),
                            search_rect.max - Vec2::new(12., 11.),
                        );
                        let search_response = ui.put(
                            input,
                            egui::TextEdit::singleline(&mut self.font_search)
                                .hint_text("Search fonts...")
                                .font(FontId::proportional(14.))
                                .margin(Vec2::new(12., 10.))
                                .frame(
                                    egui::Frame::NONE
                                        .fill(p.panel)
                                        .stroke(Stroke::new(1., p.border))
                                        .inner_margin(egui::Margin::symmetric(11, 9))
                                        .corner_radius(8),
                                ),
                        );
                        if self.picker_focus {
                            search_response.request_focus();
                            self.picker_focus = false;
                        }
                        if search_response.has_focus() {
                            ui.painter().rect_stroke(
                                input.expand(1.),
                                9.,
                                Stroke::new(2., p.accent.gamma_multiply(0.2)),
                                egui::StrokeKind::Outside,
                            );
                        }
                        ui.advance_cursor_after_rect(search_rect);
                        ui.painter().line_segment(
                            [search_rect.left_bottom(), search_rect.right_bottom()],
                            Stroke::new(1., p.border),
                        );
                        let (categories_rect, _) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 45.),
                            Sense::hover(),
                        );
                        let mut x = categories_rect.left() + 12.;
                        for (key, label, w) in [
                            ("popular", "Popular", 67.),
                            ("system", "System", 68.),
                            ("all", "All", 40.),
                        ] {
                            let r = Rect::from_min_size(
                                Pos2::new(x, categories_rect.top() + 8.),
                                Vec2::new(w, 28.),
                            );
                            let response = ui.interact(
                                r,
                                ui.make_persistent_id(("font-category", key)),
                                Sense::click(),
                            );
                            let active = category == key;
                            ui.painter().rect(
                                r,
                                6.,
                                if active {
                                    p.accent
                                } else if response.hovered() {
                                    p.field
                                } else {
                                    p.panel
                                },
                                Stroke::new(1., if active { p.accent } else { p.border }),
                                egui::StrokeKind::Inside,
                            );
                            theme::text(
                                ui,
                                r.center(),
                                Align2::CENTER_CENTER,
                                label,
                                12.,
                                if active { Color32::WHITE } else { p.muted },
                            );
                            if response.clicked() {
                                category = key.into();
                                if key == "all" && !self.font_catalog_requested {
                                    load_catalog = true;
                                }
                            }
                            x += w + 4.;
                        }
                        ui.painter().line_segment(
                            [
                                categories_rect.left_bottom(),
                                categories_rect.right_bottom(),
                            ],
                            Stroke::new(1., p.border),
                        );
                        ui.add_space(4.);
                        let query = self.font_search.to_lowercase();
                        let names: Vec<String> = match category.as_str() {
                            "system" => [
                                "SF Pro Display",
                                "SF Pro Rounded",
                                "Helvetica Neue",
                                "Avenir Next",
                                "Georgia",
                                "Arial",
                                "Times New Roman",
                                "Courier New",
                                "Verdana",
                                "Trebuchet MS",
                            ]
                            .into_iter()
                            .map(str::to_owned)
                            .collect(),
                            "all" => {
                                if self.font_catalog.is_empty() {
                                    self.local_fonts.clone()
                                } else {
                                    self.font_catalog.clone()
                                }
                            }
                            _ => {
                                static POPULAR: OnceLock<Vec<String>> = OnceLock::new();
                                POPULAR
                                    .get_or_init(|| {
                                        serde_json::from_str(include_str!(
                                            "../../assets/popular-fonts.json"
                                        ))
                                        .expect("bundled popular fonts")
                                    })
                                    .clone()
                            }
                        };
                        let names: Vec<_> = names
                            .into_iter()
                            .filter(|n| n.to_lowercase().contains(&query))
                            .take(100)
                            .collect();
                        egui::ScrollArea::vertical()
                            .id_salt("font-picker-list")
                            .max_height(288.)
                            .show_rows(ui, 40., names.len(), |ui, rows| {
                                for name in &names[rows] {
                                    let (r, res) = ui.allocate_exact_size(
                                        Vec2::new(ui.available_width(), 40.),
                                        Sense::click(),
                                    );
                                    let active = current.contains(name);
                                    if active || res.hovered() {
                                        ui.painter().rect_filled(
                                            r,
                                            0.,
                                            if active {
                                                p.accent.gamma_multiply(0.2)
                                            } else {
                                                p.field
                                            },
                                        );
                                    }
                                    let system = category == "system";
                                    let loaded =
                                        system || self.local_fonts.iter().any(|n| n == name);
                                    if loaded {
                                        if !self.font_previews.contains_key(name) {
                                            let renderer = self.font_previewer.get_or_insert_with(
                                                render::text::Typography::default,
                                            );
                                            let img = renderer.render_left(&TextSpec {
                                                text: name,
                                                family: name,
                                                size: 14.,
                                                weight: "400",
                                                italic: false,
                                                color: image::Rgba([255; 4]),
                                                width: 220,
                                                line_height: 1.4,
                                                underline: false,
                                                strike: false,
                                            });
                                            let texture = ctx.load_texture(
                                                format!("font-preview-{name}"),
                                                super::image_data(&img),
                                                egui::TextureOptions::LINEAR,
                                            );
                                            self.font_previews.insert(name.clone(), texture);
                                        }
                                        let t = &self.font_previews[name];
                                        let rect = Rect::from_center_size(
                                            r.left_center() + Vec2::new(122., 0.),
                                            Vec2::new(220., t.size()[1] as f32),
                                        );
                                        ui.painter()
                                            .with_clip_rect(Rect::from_min_max(
                                                r.left_top(),
                                                r.right_bottom() - Vec2::new(58., 0.),
                                            ))
                                            .image(
                                                t.id(),
                                                rect,
                                                Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
                                                p.text,
                                            );
                                    } else {
                                        theme::text(
                                            ui,
                                            r.left_center() + Vec2::new(12., 0.),
                                            Align2::LEFT_CENTER,
                                            name,
                                            14.,
                                            p.text,
                                        );
                                    }
                                    theme::text(
                                        ui,
                                        r.right_center() - Vec2::new(12., 0.),
                                        Align2::RIGHT_CENTER,
                                        if system { "SYSTEM" } else { "GOOGLE" },
                                        11.,
                                        p.muted,
                                    );
                                    if res.clicked() {
                                        selected = Some((name.clone(), system || loaded));
                                    }
                                }
                            });
                        if names.is_empty() {
                            ui.add_space(12.);
                            ui.label("No fonts found");
                            ui.add_space(12.);
                        }
                        ui.add_space(4.);
                    });
            });
        self.font_category = category;
        if ctx.input(|i| i.key_pressed(egui::Key::Escape))
            || ctx.input(|i| i.pointer.any_pressed())
                && ctx
                    .pointer_latest_pos()
                    .is_some_and(|pos| !area.response.rect.contains(pos) && !anchor.contains(pos))
        {
            self.fonts_open = false;
        }
        if load_catalog {
            self.font_catalog_requested = true;
            self.job(ctx, "Loading fonts…", || {
                Ok(Event::Catalog(services::font_catalog()?))
            });
        }
        if let Some((name, loaded)) = selected {
            static SYSTEM: OnceLock<Vec<serde_json::Value>> = OnceLock::new();
            let values = SYSTEM.get_or_init(|| {
                serde_json::from_str(include_str!("../../assets/system-fonts.json"))
                    .expect("bundled system fonts")
            });
            let family = if self.font_category == "system" {
                values
                    .iter()
                    .find(|v| v["name"] == name)
                    .and_then(|v| v["value"].as_str())
                    .unwrap_or(&name)
                    .to_owned()
            } else {
                format!("'{name}', sans-serif")
            };
            self.apply_font(&family);
            self.fonts_open = false;
            if !loaded {
                self.job(ctx, "Loading font…", move || {
                    Ok(Event::Font(services::install_google_font(&name)?))
                });
            }
        }
    }
}

impl Studio {
    pub(super) fn apply_font(&mut self, family: &str) {
        if let Some(s) = self.workspace.project_mut().current_mut() {
            match &self.font_target {
                FontTarget::Headline => s.text.headline_font = family.into(),
                FontTarget::Subheadline => s.text.subheadline_font = family.into(),
                FontTarget::Element(id) => {
                    if let Some(e) = s.elements.iter_mut().find(|e| &e.id == id) {
                        e.font = family.into()
                    }
                }
            }
            self.changed(true)
        }
    }
}
