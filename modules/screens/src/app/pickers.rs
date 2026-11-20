//! The original inline emoji/icon pickers, including their categories and search.
use super::{Command, Event, Studio, inspector, theme::Palette};
use crate::{
    model::*,
    render::{self, text::TextSpec},
    services, storage,
};
use eframe::egui::{
    self, Color32, Pos2, Rect, Sense, Stroke, StrokeKind, TextureOptions, Ui, Vec2,
};
use serde::Deserialize;
use std::{collections::BTreeMap, sync::OnceLock};
#[derive(Deserialize, Clone)]
struct Emoji {
    emoji: String,
    name: String,
    #[serde(default)]
    keywords: Vec<String>,
}
#[derive(Deserialize)]
struct Catalog {
    emoji: BTreeMap<String, Vec<Emoji>>,
    popular: Vec<String>,
    all: Vec<String>,
}
fn catalog() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(|| {
        serde_json::from_str(include_str!("../../assets/picker-catalog.json"))
            .expect("original picker catalog")
    })
}
impl Studio {
    pub(super) fn elements_panel(&mut self, ui: &mut Ui, commands: &mut Vec<Command>) -> bool {
        let mut changed = false;
        let lang = self.workspace.project().current_language.clone();
        if let Some(s) = self.workspace.project_mut().current_mut() {
            changed |= inspector::element_buttons(ui, s, &mut self.selected_element, commands);
        }
        if self.icons_open || self.emoji_open {
            changed |= self.inline_picker(ui);
        }
        if let Some(s) = self.workspace.project_mut().current_mut() {
            changed |= inspector::elements(
                ui,
                s,
                &lang,
                &mut self.selected_element,
                commands,
                false,
                &self.textures,
            );
        }
        changed
    }
    fn inline_picker(&mut self, ui: &mut Ui) -> bool {
        let icons = self.icons_open;
        let p = Palette::get(ui);
        let mut choice = None;
        let mut requests = vec![];
        egui::Frame::NONE
            .fill(p.panel)
            .stroke(Stroke::new(1., p.border))
            .corner_radius(8)
            .inner_margin(0)
            .show(ui, |ui| {
                let (search, _) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), 51.), Sense::hover());
                let center = search.left_center() + Vec2::new(16., 0.);
                ui.painter().circle_stroke(center - Vec2::splat(1.), 4., Stroke::new(1.2, p.muted));
                ui.painter().line_segment(
                    [center + Vec2::splat(2.), center + Vec2::splat(5.)], Stroke::new(1.2, p.muted));
                let input = Rect::from_min_max(
                    search.min + Vec2::new(30., 7.), search.max - Vec2::new(8., 8.));
                let response = ui.put(input,
                    egui::TextEdit::singleline(&mut self.picker_search)
                        .font(egui::FontId::proportional(12.))
                        .hint_text(if icons { "Search icons..." } else { "Search emoji..." })
                        .margin(Vec2::new(12., 10.))
                        .background_color(p.panel));
                if self.picker_focus {
                    response.request_focus();
                    self.picker_focus = false;
                }
                ui.advance_cursor_after_rect(search);
                ui.painter().line_segment(
                    [search.left_bottom(), search.right_bottom()], Stroke::new(1., p.border));
                let categories: &[(&str, &str)] = if icons {
                    &[("popular", "Popular"), ("all", "All")]
                } else {
                    &[("popular", "Popular"), ("smileys", "Smileys"), ("objects", "Objects"),
                      ("symbols", "Symbols"), ("animals", "Animals"), ("food", "Food"),
                      ("travel", "Travel"), ("flags", "Flags")]
                };
                let available = ui.available_width() - 12.;
                let mut cells = vec![];
                let (mut x, mut y) = (0., 0.);
                for &(key, label) in categories {
                    let width = ui.painter()
                        .layout_no_wrap(label.into(), egui::FontId::proportional(10.), p.text)
                        .size().x + 18.;
                    if x + width > available {
                        x = 0.;
                        y += 21.5;
                    }
                    cells.push((key, label, Vec2::new(x, y), width));
                    x += width + 2.;
                }
                let (area, _) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), y + 25.5), Sense::hover());
                for (key, label, offset, width) in cells {
                    let rect = Rect::from_min_size(
                        area.min + Vec2::new(6., 6.) + offset, Vec2::new(width, 19.5));
                    let response = ui.interact(rect,
                        ui.make_persistent_id(("picker-category", key)), Sense::click());
                    let active = self.picker_category == key;
                    ui.painter().rect(rect, 5.,
                        if active { p.accent } else { p.field },
                        Stroke::new(1., if active { p.accent } else { p.border }), StrokeKind::Inside);
                    super::theme::text(ui, rect.center(), egui::Align2::CENTER_CENTER, label, 10.,
                        if active { Color32::WHITE } else { p.muted });
                    if response.clicked() {
                        self.picker_category = key.into();
                    }
                }
                let query = self.picker_search.to_lowercase();
                let names: Vec<(String, String)> = if icons {
                    let items = if query.is_empty() && self.picker_category == "popular" {
                        &catalog().popular
                    } else {
                        &catalog().all
                    };
                    items
                        .iter()
                        .filter(|n| n.contains(&query))
                        .map(|n| (n.clone(), n.clone()))
                        .collect()
                } else {
                    let source: Vec<&Emoji> = if query.is_empty() {
                        catalog()
                            .emoji
                            .get(&self.picker_category)
                            .into_iter()
                            .flatten()
                            .collect()
                    } else {
                        catalog()
                            .emoji
                            .values()
                            .flatten()
                            .filter(|e| {
                                e.name.to_lowercase().contains(&query)
                                    || e.emoji.contains(&query)
                                    || e.keywords.iter().any(|k| k.contains(&query))
                            })
                            .collect()
                    };
                    let mut seen = std::collections::HashSet::new();
                    source
                        .into_iter()
                        .filter(|e| seen.insert(e.emoji.clone()))
                        .map(|e| (e.emoji.clone(), e.name.clone()))
                        .collect()
                };
                let cols = if icons { 6 } else { 8 };
                let size = (ui.available_width() - 12. - (cols - 1) as f32 * 2.) / cols as f32;
                egui::Frame::NONE.inner_margin(6).show(ui, |ui| {
                    ui.spacing_mut().interact_size=Vec2::ZERO;
                    ui.spacing_mut().item_spacing.y=2.;
                    egui::ScrollArea::vertical()
                        .id_salt("picker-grid")
                        .max_height(200.)
                        .show_rows(ui, size, names.len().div_ceil(cols), |ui, rows| {
                            for row in rows {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 2.;
                                    for (key, name) in names.iter().skip(row * cols).take(cols) {
                                        let (rect, response) = ui
                                            .allocate_exact_size(Vec2::splat(size), Sense::click());
                                        if response.hovered() {
                                            ui.painter().rect(
                                                rect,
                                                6.,
                                                p.field,
                                                Stroke::new(1., p.accent),
                                                StrokeKind::Inside,
                                            );
                                        }
                                        if icons {
                                            if let Some((_, texture)) = self.picker_icons.get(key) {
                                                ui.painter().image(
                                                    texture.id(),
                                                    Rect::from_center_size(
                                                        rect.center(),
                                                        Vec2::splat(20.),
                                                    ),
                                                    Rect::from_min_max(
                                                        Pos2::ZERO,
                                                        Pos2::new(1., 1.),
                                                    ),
                                                    p.muted,
                                                );
                                            } else if !self.picker_requested.contains(key) && ui.is_rect_visible(rect) {
                                                requests.push(key.clone());
                                            }
                                        } else {
                                            if !self.emoji_textures.contains_key(key) {
                                                let typography = self
                                                    .picker_typography
                                                    .get_or_insert_with(Default::default);
                                                let bitmap = typography.render(&TextSpec {
                                                    text: key,
                                                    family: "\"Apple Color Emoji\", \"Segoe UI Emoji\", \"Noto Color Emoji\", sans-serif",
                                                    size: 20.,
                                                    weight: "400",
                                                    italic: false,
                                                    color: image::Rgba([255; 4]),
                                                    width: 36,
                                                    line_height: 1.3,
                                                    underline: false,
                                                    strike: false,
                                                });
                                                self.emoji_textures.insert(
                                                    key.clone(),
                                                    ui.ctx().load_texture(
                                                        key,
                                                        super::image_data(&bitmap),
                                                        TextureOptions::LINEAR,
                                                    ),
                                                );
                                            }
                                            let texture = &self.emoji_textures[key];
                                            let natural = texture.size_vec2();
                                            let display =
                                                Vec2::new(size, size * natural.y / natural.x);
                                            ui.painter().image(
                                                texture.id(),
                                                Rect::from_center_size(rect.center(), display),
                                                Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
                                                Color32::WHITE,
                                            );
                                        }
                                        if response.on_hover_text(name).clicked() {
                                            choice = Some((key.clone(), name.clone()));
                                        }
                                    }
                                });
                            }
                        });
                });
            });
        ui.add_space(12.);
        if !requests.is_empty() {
            for name in &requests {
                self.picker_requested.insert(name.clone());
            }
            self.job(ui.ctx(), "Loading icons…", move || {
                let values = std::thread::scope(|scope| {
                    let handles: Vec<_> = requests
                        .chunks(12)
                        .map(|chunk| {
                            scope.spawn(move || {
                                chunk
                                    .iter()
                                    .filter_map(|name| {
                                        services::fetch_icon(name)
                                            .ok()
                                            .map(|src| (name.clone(), src))
                                    })
                                    .collect::<Vec<_>>()
                            })
                        })
                        .collect();
                    handles
                        .into_iter()
                        .flat_map(|handle| handle.join().unwrap_or_default())
                        .collect()
                });
                Ok(Event::PickerIcons(values))
            });
        }
        if let Some((value, name)) = choice {
            self.add_picker_element(ui.ctx(), value, name, icons);
            return true;
        }
        false
    }
    pub(super) fn cache_picker_icons(&mut self, ctx: &egui::Context, icons: Vec<(String, String)>) {
        for (name, src) in icons {
            if let Ok(bytes) = storage::decode_url(&src)
                && let Ok(svg) = String::from_utf8(bytes)
                && let Ok(bitmap) =
                    render::svg(svg.replace("currentColor", "#ffffff").as_bytes(), 80)
            {
                let texture = ctx.load_texture(
                    format!("picker-{name}"),
                    super::image_data(&bitmap),
                    TextureOptions::LINEAR,
                );
                self.picker_icons.insert(name, (src, texture));
            }
        }
    }
    fn add_picker_element(
        &mut self,
        ctx: &egui::Context,
        value: String,
        name: String,
        icons: bool,
    ) {
        let src = if icons {
            self.picker_icons.get(&value).map(|v| v.0.clone())
        } else {
            None
        };
        let mut request = None;
        if let Some(s) = self.workspace.project_mut().current_mut() {
            let e = Element {
                kind: if icons { "icon" } else { "emoji" }.into(),
                name,
                width: 15.,
                src: src.clone(),
                icon_name: if icons { value.clone() } else { String::new() },
                emoji: if icons { String::new() } else { value.clone() },
                ..Default::default()
            };
            self.selected_element = Some(e.id.clone());
            if icons && src.is_none() {
                request = Some((s.id.clone(), e.id.clone(), value))
            }
            s.elements.push(e);
        }
        self.icons_open = false;
        self.emoji_open = false;
        if let Some((screen, id, name)) = request {
            self.job(ctx, "Loading icon…", move || {
                Ok(Event::Icon(screen, id, services::fetch_icon(&name)?))
            });
        }
    }
}
