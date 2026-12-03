use fullapp_i18n::t;
use super::{
    Command, FontTarget,
    theme::{self, glyph},
};
use crate::screen::model::*;
use egui::{Align2, Color32, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};
use fullapp_theme::{color, Role};
use fullapp_ui as kit;
use fullapp_ui::chrome as kit_chrome;
use std::sync::OnceLock;

fn range(
    ui: &mut Ui,
    label: &str,
    v: &mut f32,
    min: f32,
    max: f32,
    default: f32,
    suffix: &str,
) -> bool {
    theme::slider(ui, label, v, min, max, default, suffix)
}
fn shadow(ui: &mut Ui, id: &str, s: &mut Shadow, defaults: Shadow, max_y: f32) -> bool {
    let (mut changed, open) = theme::toggle(ui, id, &t!("screen-shadow"), &mut s.enabled, true);
    if open {
        changed |= theme::color_field(ui, &t!("screen-shadow-color"), &mut s.color);
        changed |= range(ui, &t!("screen-blur"), &mut s.blur, 0., 100., defaults.blur, "px");
        changed |= range(
            ui,
            &t!("screen-opacity"),
            &mut s.opacity,
            0.,
            100.,
            defaults.opacity,
            "%",
        );
        changed |= range(ui, &t!("screen-offset-y"), &mut s.y, -50., max_y, defaults.y, "px");
        changed |= range(ui, &t!("screen-offset-x"), &mut s.x, -50., 50., 0., "px");
    }
    theme::section_end(ui);
    changed
}
fn border(ui: &mut Ui, id: &str, b: &mut Border, min: f32, max: f32, default: f32) -> bool {
    let (mut changed, open) = theme::toggle(ui, id, &t!("screen-border"), &mut b.enabled, true);
    if open {
        changed |= theme::color_field(ui, &t!("screen-border-color"), &mut b.color);
        changed |= range(ui, &t!("screen-border-width"), &mut b.width, min, max, default, "px");
        changed |= range(ui, &t!("screen-border-opacity"), &mut b.opacity, 0., 100., 100., "%");
    }
    theme::section_end(ui);
    changed
}
fn outline(ui: &mut Ui, glyph: char, label: &str) -> egui::Response {
    kit::outline_button(ui, Some((glyph, kit::lucide_family())), label)
}
fn outline_pair(ui: &mut Ui, left: (char, &str), right: (char, &str)) -> (bool, bool) {
    ui.horizontal(|ui| {
        let half = (ui.available_width() - ui.spacing().item_spacing.x) / 2.;
        let a = ui
            .allocate_ui(Vec2::new(half, 34.), |ui| outline(ui, left.0, left.1))
            .inner
            .clicked();
        let b = ui
            .allocate_ui(Vec2::new(half, 34.), |ui| outline(ui, right.0, right.1))
            .inner
            .clicked();
        (a, b)
    })
    .inner
}
pub(super) fn background(
    ui: &mut Ui,
    b: &mut Background,
    commands: &mut Vec<Command>,
    preview: Option<&egui::TextureHandle>,
) -> bool {
    let mut changed = false;
    theme::group(ui, &t!("screen-fill"), true, |ui| {
        theme::label(ui, &t!("screen-background-type"));
        changed |= theme::segmented(
            ui,
            &mut b.kind,
            &[
                ("gradient", &t!("screen-gradient")),
                ("solid", &t!("screen-solid")),
                ("image", &t!("screen-image")),
            ],
        );
        match b.kind.as_str() {
            "gradient" => {
                theme::dropdown(ui, &t!("screen-gradient-presets"), |ui| {
                    static PRESETS: OnceLock<Vec<Gradient>> = OnceLock::new();
                    let presets = PRESETS.get_or_init(|| {
                        serde_json::from_str(include_str!("../asset/gradient-presets.json"))
                            .expect("bundled gradient presets")
                    });
                    let size = (ui.min_rect().width().max(200.) - 24.) / 5.;
                    egui::Grid::new("gradient-preset-grid")
                        .num_columns(5)
                        .spacing(Vec2::splat(6.))
                        .show(ui, |ui| {
                            for (i, g) in presets.iter().enumerate() {
                                let (rect, r) =
                                    ui.allocate_exact_size(Vec2::splat(size), Sense::click());
                                gradient_swatch(ui, rect, g);
                                if r.clicked() {
                                    b.gradient = g.clone();
                                    changed = true;
                                    ui.close();
                                }
                                if i % 5 == 4 {
                                    ui.end_row()
                                }
                            }
                        });
                });
                changed |= range(
                    ui,
                    &t!("screen-gradient-direction"),
                    &mut b.gradient.angle,
                    0.,
                    360.,
                    135.,
                    "°",
                );
                theme::label(ui, &t!("screen-colors"));
                let mut remove = None;
                let count = b.gradient.stops.len();
                for (i, stop) in b.gradient.stops.iter_mut().enumerate() {
                    ui.push_id(i, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.;
                            let width =
                                ui.available_width() - 64. - 8. - if count > 2 { 36. } else { 0. };
                            changed |= theme::color_box(ui, &mut stop.color, width.max(60.));
                            let position = ui.id().with("position");
                            changed |=
                                theme::number_box(ui, position, &mut stop.position, "%", |v| {
                                    v.clamp(0., 100.)
                                })
                                .0;
                            if count > 2
                                && theme::glyph_button(
                                    ui,
                                    glyph::X,
                                    14.,
                                    &t!("screen-remove-color-stop"),
                                    false,
                                )
                                .clicked()
                            {
                                remove = Some(i)
                            }
                        });
                    });
                }
                if let Some(i) = remove {
                    b.gradient.stops.remove(i);
                    changed = true
                }
                if outline(ui, glyph::PLUS, &t!("screen-add-color-stop")).clicked() {
                    b.gradient.stops.push(Stop::default());
                    changed = true
                }
            }
            "solid" => {
                changed |= theme::color_field(ui, &t!("screen-background-color"), &mut b.solid);
            }
            _ => {
                theme::label(ui, &t!("screen-background-image"));
                if outline(ui, glyph::UPLOAD, &t!("screen-click-to-upload-image")).clicked() {
                    commands.push(Command::ImportBackground);
                }
                if let Some(texture) = preview {
                    let (rect, _) = ui
                        .allocate_exact_size(Vec2::new(ui.available_width(), 80.), Sense::hover());
                    egui::Image::new((texture.id(), texture.size_vec2()))
                        .uv(theme::cover_uv(texture.size_vec2(), rect.size()))
                        .corner_radius(kit::FIELD_RADIUS)
                        .paint_at(ui, rect);
                }
                theme::label(ui, &t!("screen-image-fit"));
                changed |= theme::combo(
                    ui,
                    "image-fit",
                    &mut b.image_fit,
                    &[
                        ("cover", &t!("screen-cover")),
                        ("contain", &t!("screen-contain")),
                        ("stretch", &t!("screen-stretch")),
                    ],
                );
                changed |= range(ui, &t!("screen-blur"), &mut b.image_blur, 0., 50., 0., "px");
                changed |= theme::color_field(ui, &t!("screen-overlay-color"), &mut b.overlay_color);
                changed |= range(
                    ui,
                    &t!("screen-overlay-opacity"),
                    &mut b.overlay_opacity,
                    0.,
                    100.,
                    0.,
                    "%",
                );
            }
        }
    });
    let (c, open) = theme::toggle(ui, "noise", &t!("screen-noise"), &mut b.noise, true);
    changed |= c;
    if open {
        changed |= range(
            ui,
            &t!("screen-noise-intensity"),
            &mut b.noise_intensity,
            0.,
            100.,
            10.,
            "%",
        );
    }
    theme::section_end(ui);
    changed
}
fn gradient_swatch(ui: &Ui, rect: Rect, g: &Gradient) {
    let key = egui::Id::new(("gradient-preset", serde_json::to_string(g).unwrap()));
    let cached = ui.ctx().data(|d| d.get_temp::<egui::TextureHandle>(key));
    let texture = if let Some(t) = cached {
        t
    } else {
        let p = Project {
            output_device: "custom".into(),
            custom_width: 64,
            custom_height: 64,
            screenshots: vec![Screenshot {
                background: Background {
                    gradient: g.clone(),
                    ..Default::default()
                },
                ..Default::default()
            }],
            ..Default::default()
        };
        let Ok(image) = crate::screen::render::Renderer::default().render(&p, 0, "en", Some(64)) else {
            return;
        };
        let t = ui.ctx().load_texture(
            "gradient-swatch",
            super::image_data(&image),
            egui::TextureOptions::LINEAR,
        );
        ui.ctx().data_mut(|d| d.insert_temp(key, t.clone()));
        t
    };
    ui.painter().image(
        texture.id(),
        rect,
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
        Color32::WHITE,
    );
}
pub(super) fn device(ui: &mut Ui, s: &mut Device) -> bool {
    let mut changed = false;
    theme::group(ui, &t!("screen-type"), true, |ui| {
        theme::label(ui, &t!("screen-device-type"));
        let mut kind = if s.use_3d { "3d" } else { "2d" }.into();
        changed |= theme::segmented(ui, &mut kind, &[("2d", "2D"), ("3d", "3D")]);
        s.use_3d = kind == "3d";
        if s.use_3d {
            theme::label(ui, &t!("screen-device-model"));
            changed |= theme::segmented(
                ui,
                &mut s.device_3d,
                &[("iphone", "iPhone"), ("samsung", "Samsung")],
            );
            changed |= range(
                ui,
                &t!("screen-rotation-x-tilt"),
                &mut s.rotation_3d.x,
                -45.,
                45.,
                0.,
                "°",
            );
            changed |= range(
                ui,
                &t!("screen-rotation-y-turn"),
                &mut s.rotation_3d.y,
                -45.,
                45.,
                0.,
                "°",
            );
            changed |= range(
                ui,
                &t!("screen-rotation-z-roll"),
                &mut s.rotation_3d.z,
                -45.,
                45.,
                0.,
                "°",
            );
        } else {
            theme::dropdown(ui, &t!("screen-position-presets"), |ui| {
                ui.set_min_width(4. * 84. + 3. * 6.);
                egui::Grid::new("position-presets-grid")
                    .num_columns(4)
                    .spacing(Vec2::splat(6.))
                    .show(ui, |ui| {
                        for (i, (key, label)) in [
                            ("centered", &t!("screen-centered")),
                            ("bleed-bottom", &t!("screen-bleed-bottom")),
                            ("bleed-top", &t!("screen-bleed-top")),
                            ("float-center", &t!("screen-float-center")),
                            ("tilt-left", &t!("screen-tilt-left")),
                            ("tilt-right", &t!("screen-tilt-right")),
                            ("perspective", &t!("screen-perspective")),
                            ("float-bottom", &t!("screen-float-bottom")),
                        ]
                        .iter()
                        .enumerate()
                        {
                            let (rect, r) =
                                ui.allocate_exact_size(Vec2::new(84., 80.), Sense::click());
                            let p = fullapp_theme::of(ui.visuals().dark_mode);
                            ui.painter().rect(
                                rect,
                                kit::FIELD_RADIUS,
                                if r.hovered() {
                                    p.get(Role::SurfaceRaised)
                                } else {
                                    Color32::TRANSPARENT
                                },
                                Stroke::new(1., color(ui, Role::FieldEdge)),
                                StrokeKind::Inside,
                            );
                            theme::icon(
                                ui,
                                &format!("preset-{key}"),
                                Rect::from_center_size(
                                    rect.center() - Vec2::new(0., 8.),
                                    Vec2::new(28., 42.),
                                ),
                                p.get(Role::TextMuted),
                            );
                            theme::text(
                                ui,
                                rect.center_bottom() - Vec2::new(0., 6.),
                                Align2::CENTER_BOTTOM,
                                label,
                                kit::SMALL_SIZE,
                                p.get(Role::TextMuted),
                            );
                            if r.clicked() {
                                s.preset(key);
                                changed = true;
                                ui.close();
                            }
                            if i % 4 == 3 {
                                ui.end_row()
                            }
                        }
                    });
            });
        }
    });
    theme::group(ui, &t!("screen-position"), true, |ui| {
        changed |= range(ui, &t!("screen-screenshot-scale"), &mut s.scale, 30., 100., 70., "%");
        changed |= range(ui, &t!("screen-vertical-position"), &mut s.y, -80., 180., 55., "%");
        changed |= range(ui, &t!("screen-horizontal-position"), &mut s.x, -80., 180., 50., "%");
    });
    if s.use_3d {
        theme::group(ui, &t!("screen-frame"), true, |ui| {
            theme::label(ui, &t!("screen-frame-color"));
            let presets = crate::screen::render::phone::frame_presets(&s.device_3d);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.;
                for preset in presets {
                    let key = preset.id.as_str();
                    let name = preset.label.as_str();
                    let (rect, r) = ui.allocate_exact_size(Vec2::splat(28.), Sense::click());
                    let col = crate::screen::render::raster::color(&preset.swatch, 100.);
                    ui.painter().circle_filled(
                        rect.center(),
                        12.,
                        Color32::from_rgb(col[0], col[1], col[2]),
                    );
                    if s.frame_color_3d
                        .as_deref()
                        .unwrap_or(if s.device_3d == "samsung" {
                            "gray"
                        } else {
                            "natural"
                        })
                        == key
                    {
                        ui.painter().circle_stroke(
                            rect.center(),
                            13.,
                            Stroke::new(2., color(ui, Role::Knob)),
                        );
                        ui.painter().circle_stroke(
                            rect.center(),
                            15.,
                            Stroke::new(2., color(ui, Role::Accent)),
                        );
                    }
                    if r.on_hover_text(name).clicked() {
                        s.frame_color_3d = Some(key.into());
                        changed = true
                    }
                }
            });
            let p = fullapp_theme::of(ui.visuals().dark_mode);
            let (rect, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 54.), Sense::hover());
            ui.painter().rect_filled(rect, kit::FIELD_RADIUS, p.get(Role::SurfaceRaised));
            ui.painter().text(
                rect.min + Vec2::new(20., 18.),
                Align2::CENTER_CENTER,
                glyph::INFO.to_string(),
                theme::lucide(15.),
                p.get(Role::TextMuted),
            );
            theme::text(
                ui,
                rect.min + Vec2::new(36., 10.),
                Align2::LEFT_TOP,
                &t!("screen-interactive-controls"),
                kit::BODY_SIZE,
                p.get(Role::Text),
            );
            theme::text(
                ui,
                rect.min + Vec2::new(36., 29.),
                Align2::LEFT_TOP,
                &t!("screen-drag-on-preview-to-rotate-alt"),
                kit::SMALL_SIZE,
                p.get(Role::TextMuted),
            );
        });
    } else {
        theme::group(ui, &t!("screen-shape"), true, |ui| {
            changed |= range(
                ui,
                &t!("screen-corner-radius"),
                &mut s.corner_radius,
                0.,
                100.,
                24.,
                "px",
            );
            changed |= range(ui, &t!("screen-tilt-rotation"), &mut s.rotation, -45., 45., 0., "°");
        });
        changed |= shadow(ui, "device-shadow", &mut s.shadow, Shadow::default(), 100.);
        changed |= border(ui, "device-border", &mut s.frame, 1., 50., 12.)
    }
    changed
}
fn font_picker(
    ui: &mut Ui,
    label: &str,
    family: &str,
    target: FontTarget,
    commands: &mut Vec<Command>,
) {
    theme::label(ui, label);
    let name = if family.starts_with("-apple-system") {
        "SF Pro Display"
    } else {
        family
            .split(',')
            .next()
            .unwrap_or(family)
            .trim()
            .trim_matches(['\'', '"'])
    };
    let (rect, r) = kit::dropdown_button(ui, name);
    if r.clicked() {
        commands.push(Command::Fonts(target, rect))
    }
}
#[allow(clippy::too_many_arguments)]
fn style_bar(
    ui: &mut Ui,
    id: &str,
    size: &mut f32,
    color: &mut String,
    weight: &mut String,
    italic: &mut bool,
    underline: Option<&mut bool>,
    strike: Option<&mut bool>,
) -> bool {
    let mut changed = false;
    ui.push_id(id, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.;
            ui.spacing_mut().interact_size.y = 30.;
            changed |= ui
                .add_sized(
                    Vec2::new(52., 30.),
                    egui::DragValue::new(size).range(12.0..=300.0).speed(1.),
                )
                .on_hover_text(&t!("screen-font-size"))
                .changed();
            let (chip, _) = ui.allocate_exact_size(Vec2::splat(30.), Sense::hover());
            ui.painter().rect(
                chip,
                kit::FIELD_RADIUS,
                Color32::TRANSPARENT,
                Stroke::new(1., fullapp_theme::color(ui, Role::FieldEdge)),
                StrokeKind::Inside,
            );
            changed |= theme::swatch(
                ui,
                Rect::from_center_size(chip.center(), Vec2::splat(15.)),
                color,
            );
            let toggles = if underline.is_some() { 3. } else { 1. };
            let remaining = (ui.available_width() - toggles * 34.).max(70.);
            let shown = match weight.as_str() {
                "300" => t!("screen-light"),
                "400" => t!("screen-regular"),
                "500" => t!("screen-medium"),
                "600" => t!("screen-semibold"),
                "700" => t!("screen-bold"),
                "800" => t!("screen-heavy"),
                _ => t!("screen-black"),
            };
            ui.allocate_ui(Vec2::new(remaining, 32.), |ui| {
                theme::dropdown(ui, &shown, |ui| {
                    for (key, name) in [
                        ("300", &t!("screen-light")),
                        ("400", &t!("screen-regular")),
                        ("500", &t!("screen-medium")),
                        ("600", &t!("screen-semibold")),
                        ("700", &t!("screen-bold")),
                        ("800", &t!("screen-heavy")),
                        ("900", &t!("screen-black")),
                    ] {
                        if ui.selectable_label(weight.as_str() == key, name).clicked() {
                            changed |= weight.as_str() != key;
                            *weight = key.into();
                            ui.close();
                        }
                    }
                });
            });
            for (glyph, name, value) in [
                (glyph::ITALIC, &t!("screen-italic"), Some(italic)),
                (glyph::UNDERLINE, &t!("screen-underline"), underline),
                (glyph::STRIKETHROUGH, &t!("screen-strikethrough"), strike),
            ] {
                if let Some(value) = value {
                    if theme::glyph_button(ui, glyph, 15., name, *value).clicked() {
                        *value = !*value;
                        changed = true
                    }
                }
            }
        });
    });
    changed
}
fn translated_input(
    ui: &mut Ui,
    caption: &str,
    value: &mut String,
    hint: &str,
    target: FontTarget,
    commands: &mut Vec<Command>,
) -> bool {
    let top = ui.cursor().min;
    let width = ui.available_width();
    theme::label(ui, caption);
    let button = Rect::from_min_size(
        Pos2::new(top.x + width - 22., top.y - 2.),
        Vec2::new(22., 20.),
    );
    let r = ui.interact(
        button,
        ui.make_persistent_id(("translate", hint)),
        Sense::click(),
    );
    ui.painter().text(
        button.center(),
        Align2::CENTER_CENTER,
        '\u{e67b}'.to_string(),
        egui::FontId::new(15., egui::FontFamily::Name("material".into())),
        color(
            ui,
            if r.hovered() {
                Role::Text
            } else {
                Role::TextMuted
            },
        ),
    );
    r.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &t!("screen-translate-to-all-languages"))
    });
    if r.on_hover_text(&t!("screen-translate-to-all-languages")).clicked() {
        commands.push(Command::Translate(target))
    }
    ui.add_sized(
        Vec2::new(width, 52.),
        egui::TextEdit::multiline(value)
            .hint_text(hint)
            .desired_rows(2)
            .margin(Vec2::new(8., 6.)),
    )
    .changed()
}
pub(super) fn text(ui: &mut Ui, t: &mut Text, lang: &str, commands: &mut Vec<Command>) -> bool {
    let (mut changed, headline_open) =
        theme::toggle(ui, "headline", &t!("screen-headline"), &mut t.headline_enabled, true);
    let mut layout = t.layout(lang);
    if headline_open {
        changed |= translated_input(
            ui,
            &t!("screen-text"),
            t.headlines.entry(lang.into()).or_default(),
            &t!("screen-your-feature-headline"),
            FontTarget::Headline,
            commands,
        );
        font_picker(
            ui,
            &t!("screen-headline-font"),
            &t.headline_font,
            FontTarget::Headline,
            commands,
        );
        changed |= style_bar(
            ui,
            "headline-style",
            &mut layout.headline_size,
            &mut t.headline_color,
            &mut t.headline_weight,
            &mut t.headline_italic,
            Some(&mut t.headline_underline),
            Some(&mut t.headline_strikethrough),
        );
        let (c, _) = theme::toggle(
            ui,
            "per-language-layout",
            &t!("screen-per-language-layout"),
            &mut t.per_language_layout,
            false,
        );
        changed |= c;
        theme::label(ui, &t!("screen-text-position"));
        changed |= theme::segmented(
            ui,
            &mut layout.position,
            &[("top", &t!("screen-top")), ("bottom", &t!("screen-bottom"))],
        );
        changed |= range(
            ui,
            &t!("screen-text-vertical-offset"),
            &mut layout.offset_y,
            0.,
            100.,
            12.,
            "%",
        );
        changed |= range(
            ui,
            &t!("screen-line-height"),
            &mut layout.line_height,
            80.,
            250.,
            110.,
            "%",
        );
    }
    theme::section_end(ui);
    let (c, sub_open) = theme::toggle(
        ui,
        "subheadline",
        &t!("screen-subheadline"),
        &mut t.subheadline_enabled,
        true,
    );
    changed |= c;
    if sub_open {
        changed |= translated_input(
            ui,
            &t!("screen-text"),
            t.subheadlines.entry(lang.into()).or_default(),
            &t!("screen-additional-details"),
            FontTarget::Subheadline,
            commands,
        );
        font_picker(
            ui,
            &t!("screen-subheadline-font"),
            &t.subheadline_font,
            FontTarget::Subheadline,
            commands,
        );
        changed |= style_bar(
            ui,
            "subheadline-style",
            &mut layout.subheadline_size,
            &mut t.subheadline_color,
            &mut t.subheadline_weight,
            &mut t.subheadline_italic,
            Some(&mut t.subheadline_underline),
            Some(&mut t.subheadline_strikethrough),
        );
        changed |= range(
            ui,
            &t!("screen-subheadline-opacity"),
            &mut t.subheadline_opacity,
            0.,
            100.,
            70.,
            "%",
        );
    }
    theme::section_end(ui);
    if changed {
        if t.per_language_layout {
            t.language_settings.insert(lang.into(), layout);
        } else {
            t.headline_size = layout.headline_size;
            t.subheadline_size = layout.subheadline_size;
            t.position = layout.position;
            t.offset_y = layout.offset_y;
            t.line_height = layout.line_height;
        }
    }
    changed
}
fn empty_state(ui: &mut Ui, first: &str, second: &str) {
    let p = fullapp_theme::of(ui.visuals().dark_mode);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 60.), Sense::hover());
    theme::text(
        ui,
        rect.center() - Vec2::new(0., 9.),
        Align2::CENTER_CENTER,
        first,
        kit::BODY_SIZE,
        p.get(Role::TextMuted),
    );
    theme::text(
        ui,
        rect.center() + Vec2::new(0., 10.),
        Align2::CENTER_CENTER,
        second,
        kit::SMALL_SIZE,
        p.get(Role::TextMuted).gamma_multiply(0.7),
    );
}
pub(super) fn element_buttons(
    ui: &mut Ui,
    s: &mut Screenshot,
    selected: &mut Option<String>,
    commands: &mut Vec<Command>,
) -> bool {
    let mut changed = false;
    ui.add_space(6.);
    let (graphic, text) = outline_pair(ui, (glyph::IMAGE, &t!("screen-graphic")), (glyph::TYPE, &t!("screen-text")));
    if graphic {
        commands.push(Command::ImportGraphic)
    }
    if text {
        let e = Element::default();
        *selected = Some(e.id.clone());
        s.elements.push(e);
        changed = true
    }
    let (emoji, icon) = outline_pair(ui, (glyph::SMILE, &t!("screen-emoji")), (glyph::STAR, &t!("screen-icon")));
    if emoji {
        commands.push(Command::EmojiPicker)
    }
    if icon {
        commands.push(Command::IconPicker)
    }
    changed
}
pub(super) fn elements(
    ui: &mut Ui,
    s: &mut Screenshot,
    lang: &str,
    selected: &mut Option<String>,
    commands: &mut Vec<Command>,
    show_buttons: bool,
    textures: &std::collections::HashMap<String, egui::TextureHandle>,
) -> bool {
    let mut changed = false;
    if show_buttons {
        changed |= element_buttons(ui, s, selected, commands);
    }
    if s.elements.is_empty() {
        empty_state(ui, &t!("screen-no-elements-yet"), &t!("screen-add-graphics-text-emoji-or-icons"));
    }
    let mut remove = None;
    let mut swap = None;
    egui::ScrollArea::vertical()
        .id_salt("elements-list")
        .max_height(200.)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 2.;
            for (i, e) in s.elements.iter().enumerate() {
                let name = if e.kind == "text" {
                    if e.texts.is_empty() {
                        e.text.as_str()
                    } else {
                        localized(&e.texts, lang)
                    }
                } else {
                    &e.name
                };
                let layer = match e.layer.as_str() {
                    "behind-screenshot" => t!("screen-behind"),
                    "above-screenshot" => t!("screen-middle"),
                    _ => t!("screen-front"),
                };
                let (select, action) = layer_row(
                    ui,
                    &e.id,
                    name,
                    &layer,
                    Some(&e.id) == selected.as_ref(),
                    |ui, rect| {
                        if e.kind == "text" {
                            ui.painter().text(
                                rect.center(),
                                Align2::CENTER_CENTER,
                                glyph::TYPE.to_string(),
                                theme::lucide(15.),
                                color(ui, Role::TextMuted),
                            );
                        } else if let Some(t) = textures.get(&format!("element-thumb:{}", e.id)) {
                            ui.painter().image(
                                t.id(),
                                rect,
                                Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
                                egui::Color32::WHITE,
                            );
                        }
                    },
                );
                if select {
                    *selected = Some(e.id.clone());
                }
                match action {
                    Some(0) if i + 1 < s.elements.len() => swap = Some((i, i + 1)),
                    Some(1) if i > 0 => swap = Some((i, i - 1)),
                    Some(2) => remove = Some(i),
                    _ => {}
                }
            }
        });
    if let Some((a, b)) = swap {
        s.elements.swap(a, b);
        changed = true
    }
    if let Some(i) = remove {
        s.elements.remove(i);
        *selected = None;
        changed = true
    }
    if let Some(e) = s
        .elements
        .iter_mut()
        .find(|e| Some(&e.id) == selected.as_ref())
    {
        ui.add_space(2.);
        kit::separator(ui);
        let heading = match e.kind.as_str() {
            "text" => t!("screen-text-element"),
            "emoji" => t!("screen-emoji-element", emoji = e.emoji.as_str()),
            "icon" => t!("screen-icon-element", name = e.name.as_str()),
            _ => e.name.clone(),
        };
        theme::group(ui, &heading, true, |ui| {
            theme::label(ui, &t!("screen-layer"));
            changed |= theme::combo(
                ui,
                "element-layer",
                &mut e.layer,
                &[
                    ("behind-screenshot", &t!("screen-behind-screenshot")),
                    ("above-screenshot", &t!("screen-above-screenshot")),
                    ("above-text", &t!("screen-above-text")),
                ],
            );
            changed |= range(ui, &t!("screen-position-x"), &mut e.x, 0., 100., 50., "%");
            changed |= range(ui, &t!("screen-position-y"), &mut e.y, 0., 100., 50., "%");
            changed |= range(ui, &t!("screen-size"), &mut e.width, 2., 100., 20., "%");
            changed |= range(ui, &t!("screen-rotation"), &mut e.rotation, -180., 180., 0., "°");
            changed |= range(ui, &t!("screen-opacity"), &mut e.opacity, 0., 100., 100., "%");
        });
        if e.kind == "text" {
            theme::group(ui, &t!("screen-text"), true, |ui| {
                let initial = e.text.clone();
                changed |= translated_input(
                    ui,
                    &t!("screen-text"),
                    e.texts.entry(lang.into()).or_insert(initial),
                    &t!("screen-enter-text"),
                    FontTarget::Element(e.id.clone()),
                    commands,
                );
                font_picker(
                    ui,
                    &t!("screen-font"),
                    &e.font,
                    FontTarget::Element(e.id.clone()),
                    commands,
                );
                changed |= style_bar(
                    ui,
                    "element-style",
                    &mut e.font_size,
                    &mut e.font_color,
                    &mut e.font_weight,
                    &mut e.italic,
                    None,
                    None,
                );
                theme::label(ui, &t!("screen-frame"));
                changed |= theme::combo(
                    ui,
                    "text-frame",
                    &mut e.frame,
                    &[
                        ("none", &t!("screen-none")),
                        ("laurel-simple", &t!("screen-laurel-simple")),
                        ("laurel-simple-star", &t!("screen-laurel-simple-star")),
                        ("laurel-detailed", &t!("screen-laurel-detailed")),
                        ("laurel-detailed-star", &t!("screen-laurel-detailed-star")),
                        ("badge-circle", &t!("screen-circle-badge")),
                        ("badge-ribbon", &t!("screen-shield-badge")),
                    ],
                );
                if e.frame != "none" {
                    changed |= theme::color_field(ui, &t!("screen-frame-color"), &mut e.frame_color);
                    changed |= range(ui, &t!("screen-frame-scale"), &mut e.frame_scale, 50., 200., 100., "%");
                }
            });
        } else if e.kind == "icon" {
            theme::group(ui, &t!("screen-icon"), true, |ui| {
                changed |= theme::color_field(ui, &t!("screen-icon-color"), &mut e.icon_color);
                changed |= theme::slider_step(
                    ui,
                    &t!("screen-stroke-width"),
                    &mut e.icon_stroke_width,
                    0.5,
                    4.,
                    2.,
                    "",
                    0.25,
                );
            });
            changed |= shadow(ui, "icon-shadow", &mut e.icon_shadow, Shadow::icon(), 50.)
        }
    }
    changed
}
pub(super) fn popouts(
    ui: &mut Ui,
    s: &mut Screenshot,
    selected: &mut Option<String>,
    source: Option<&egui::TextureHandle>,
) -> bool {
    let mut changed = false;
    let can_add = !s.localized_images.is_empty();
    ui.add_space(6.);
    let add = ui
        .scope(|ui| {
            if !can_add {
                ui.disable();
                ui.multiply_opacity(0.4);
            }
            outline(ui, glyph::PLUS, &t!("screen-add-popout"))
        })
        .inner;
    if add.clicked() {
        let p = Popout::default();
        *selected = Some(p.id.clone());
        s.popouts.push(p);
        changed = true;
    }
    if s.popouts.is_empty() {
        empty_state(
            ui,
            &t!("screen-no-popouts-yet"),
            &t!("screen-crop-and-magnify-parts-of-your"),
        );
    }
    let mut remove = None;
    let mut swap = None;
    egui::ScrollArea::vertical()
        .id_salt("popouts-list")
        .max_height(200.)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 2.;
            for (i, p) in s.popouts.iter().enumerate() {
                let (select, action) = layer_row(
                    ui,
                    &p.id,
                    &t!("screen-popout-number", number = i + 1),
                    &format!("{}% × {}%", p.crop_width.round(), p.crop_height.round()),
                    Some(&p.id) == selected.as_ref(),
                    |ui, rect| {
                        if let Some(source) = source {
                            ui.painter().image(
                                source.id(),
                                rect,
                                Rect::from_min_max(
                                    Pos2::new(p.crop_x / 100., p.crop_y / 100.),
                                    Pos2::new(
                                        (p.crop_x + p.crop_width) / 100.,
                                        (p.crop_y + p.crop_height) / 100.,
                                    ),
                                ),
                                egui::Color32::WHITE,
                            );
                        }
                    },
                );
                if select {
                    *selected = Some(p.id.clone());
                }
                match action {
                    Some(0) if i + 1 < s.popouts.len() => swap = Some((i, i + 1)),
                    Some(1) if i > 0 => swap = Some((i, i - 1)),
                    Some(2) => remove = Some(i),
                    _ => {}
                }
            }
        });
    if let Some((a, b)) = swap {
        s.popouts.swap(a, b);
        changed = true
    }
    if let Some(i) = remove {
        s.popouts.remove(i);
        *selected = None;
        changed = true
    }
    if let Some(p) = s
        .popouts
        .iter_mut()
        .find(|p| Some(&p.id) == selected.as_ref())
    {
        ui.add_space(2.);
        kit::separator(ui);
        theme::group(ui, &t!("screen-source-region"), true, |ui| {
            if let Some(source) = source {
                changed |= crop_preview(ui, p, source);
            }
            changed |= range(ui, &t!("screen-crop-x"), &mut p.crop_x, 0., 90., 25., "%");
            changed |= range(ui, &t!("screen-crop-y"), &mut p.crop_y, 0., 90., 25., "%");
            changed |= range(ui, &t!("screen-crop-width"), &mut p.crop_width, 5., 100., 30., "%");
            changed |= range(ui, &t!("screen-crop-height"), &mut p.crop_height, 5., 100., 30., "%");
        });
        theme::group(ui, &t!("screen-display"), true, |ui| {
            changed |= range(ui, &t!("screen-position-x"), &mut p.x, 0., 100., 70., "%");
            changed |= range(ui, &t!("screen-position-y"), &mut p.y, 0., 100., 30., "%");
            changed |= range(ui, &t!("screen-size"), &mut p.width, 5., 130., 30., "%");
            changed |= range(ui, &t!("screen-rotation"), &mut p.rotation, -180., 180., 0., "°");
            changed |= range(ui, &t!("screen-opacity"), &mut p.opacity, 0., 100., 100., "%");
            changed |= range(
                ui,
                &t!("screen-corner-radius"),
                &mut p.corner_radius,
                0.,
                50.,
                12.,
                "px",
            );
        });
        changed |= shadow(ui, "popout-shadow", &mut p.shadow, Shadow::popout(), 50.);
        changed |= border(ui, "popout-border", &mut p.border, 0., 20., 3.);
    }
    changed
}

fn layer_row(
    ui: &mut Ui,
    id: &str,
    name: &str,
    subtitle: &str,
    selected: bool,
    thumbnail: impl FnOnce(&Ui, Rect),
) -> (bool, Option<usize>) {
    let p = fullapp_theme::of(ui.visuals().dark_mode);
    let (r, res) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 42.), Sense::click());
    let hovered = ui.rect_contains_pointer(r);
    if selected || hovered {
        ui.painter().rect_filled(
            r,
            kit_chrome::CONTROL_RADIUS,
            color(
                ui,
                if selected {
                    Role::Selection
                } else {
                    Role::SurfaceRaised
                },
            ),
        );
    }
    let thumb = Rect::from_center_size(r.left_center() + Vec2::new(21., 0.), Vec2::splat(28.));
    ui.painter().rect_filled(thumb, 4., p.get(Role::BgWindow));
    thumbnail(ui, thumb);
    let text = Rect::from_min_max(
        r.min + Vec2::new(43., 5.),
        Pos2::new(r.right() - if hovered { 80. } else { 8. }, r.bottom() - 5.),
    );
    let painter = ui.painter().with_clip_rect(text);
    painter.text(
        text.left_top(),
        Align2::LEFT_TOP,
        name.lines().next().unwrap_or(&t!("screen-text")),
        theme::sans(kit::BODY_SIZE),
        p.get(Role::Text),
    );
    painter.text(
        r.min + Vec2::new(43., 23.),
        Align2::LEFT_TOP,
        subtitle,
        theme::sans(kit::SMALL_SIZE),
        p.get(Role::TextMuted),
    );
    let mut action = None;
    if hovered {
        for (index, (label, glyph)) in [
            (&t!("screen-move-up"), glyph::CHEVRON_UP),
            (&t!("screen-move-down"), glyph::CHEVRON_DOWN),
            (&t!("delete"), glyph::X),
        ]
        .iter()
        .enumerate()
        {
            let b = Rect::from_center_size(
                r.right_center() - Vec2::new(64. - index as f32 * 24., 0.),
                Vec2::splat(22.),
            );
            let response = ui.interact(b, ui.make_persistent_id((id, index)), Sense::click());
            if response.hovered() {
                ui.painter().rect_filled(
                    b,
                    kit_chrome::CONTROL_RADIUS,
                    color(ui, Role::Hover),
                );
            }
            ui.painter().text(
                b.center(),
                Align2::CENTER_CENTER,
                glyph.to_string(),
                theme::lucide(14.),
                if response.hovered() { p.get(Role::Text) } else { p.get(Role::TextMuted) },
            );
            response
                .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, *label));
            if response.on_hover_text(*label).clicked() {
                action = Some(index);
            }
        }
    }
    (res.clicked() && action.is_none(), action)
}
fn crop_preview(ui: &mut Ui, p: &mut Popout, source: &egui::TextureHandle) -> bool {
    let aspect = source.size()[0] as f32 / source.size()[1] as f32;
    let width = ui.available_width();
    let (r, res) =
        ui.allocate_exact_size(Vec2::new(width, width / aspect), Sense::click_and_drag());
    ui.painter().image(
        source.id(),
        r,
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
        egui::Color32::WHITE,
    );
    let crop = Rect::from_min_size(
        r.min + Vec2::new(p.crop_x / 100. * r.width(), p.crop_y / 100. * r.height()),
        Vec2::new(
            p.crop_width / 100. * r.width(),
            p.crop_height / 100. * r.height(),
        ),
    );
    for outside in [
        Rect::from_min_max(r.min, Pos2::new(r.right(), crop.top())),
        Rect::from_min_max(Pos2::new(r.left(), crop.bottom()), r.max),
        Rect::from_min_max(Pos2::new(r.left(), crop.top()), crop.left_bottom()),
        Rect::from_min_max(crop.right_top(), Pos2::new(r.right(), crop.bottom())),
    ] {
        ui.painter()
            .rect_filled(outside, 0., color(ui, Role::ScreenCropShade));
    }
    let blue = color(ui, Role::ScreenCrop);
    ui.painter()
        .rect_stroke(crop, 0., Stroke::new(1., blue), StrokeKind::Inside);
    let handles = [
        crop.left_top(),
        crop.right_top(),
        crop.right_bottom(),
        crop.left_bottom(),
        crop.center_top(),
        crop.right_center(),
        crop.center_bottom(),
        crop.left_center(),
    ];
    for pos in handles {
        ui.painter().rect(
            Rect::from_center_size(pos, Vec2::splat(4.)),
            0.,
            color(ui, Role::Knob),
            Stroke::new(0.75, blue),
            StrokeKind::Inside,
        );
    }
    if res.drag_started() {
        if let Some(pos) = res.interact_pointer_pos() {
            let handle = handles
                .iter()
                .position(|p| p.distance(pos) < 8.)
                .unwrap_or(8);
            ui.data_mut(|d| d.insert_temp(res.id, handle));
        }
    }
    if res.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Move);
    }
    if res.dragged() {
        let handle = ui.data(|d| d.get_temp::<usize>(res.id)).unwrap_or(8);
        let delta = res.drag_delta() / r.size() * 100.;
        if handle == 8 {
            p.crop_x = (p.crop_x + delta.x).clamp(0., 100. - p.crop_width);
            p.crop_y = (p.crop_y + delta.y).clamp(0., 100. - p.crop_height);
        } else {
            let (mut left, mut top, mut right, mut bottom) = (
                p.crop_x,
                p.crop_y,
                p.crop_x + p.crop_width,
                p.crop_y + p.crop_height,
            );
            if [0, 3, 7].contains(&handle) {
                left = (left + delta.x).clamp(0., right - 5.);
            }
            if [1, 2, 5].contains(&handle) {
                right = (right + delta.x).clamp(left + 5., 100.);
            }
            if [0, 1, 4].contains(&handle) {
                top = (top + delta.y).clamp(0., bottom - 5.);
            }
            if [2, 3, 6].contains(&handle) {
                bottom = (bottom + delta.y).clamp(top + 5., 100.);
            }
            p.crop_x = left;
            p.crop_y = top;
            p.crop_width = right - left;
            p.crop_height = bottom - top;
        }
        return true;
    }
    false
}
