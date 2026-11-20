//! Inspector content follows the order and grouping in upstream index.html.
use super::{
    Command, FontTarget,
    theme::{self, Palette},
};
use crate::model::*;
use egui::{Align2, Color32, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};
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
    let (mut changed, open) = theme::toggle(ui, id, "Shadow", &mut s.enabled, true);
    ui.add_space(20.);
    if open {
        changed |= theme::color_field(ui, "Shadow Color", &mut s.color);
        changed |= range(ui, "Blur", &mut s.blur, 0., 100., defaults.blur, "px");
        changed |= range(
            ui,
            "Opacity",
            &mut s.opacity,
            0.,
            100.,
            defaults.opacity,
            "%",
        );
        changed |= range(ui, "Offset Y", &mut s.y, -50., max_y, defaults.y, "px");
        changed |= range(ui, "Offset X", &mut s.x, -50., 50., 0., "px");
    }
    changed
}
fn border(ui: &mut Ui, id: &str, b: &mut Border, min: f32, max: f32, default: f32) -> bool {
    let (mut changed, open) = theme::toggle(ui, id, "Border", &mut b.enabled, true);
    ui.add_space(20.);
    if open {
        changed |= theme::color_field(ui, "Border Color", &mut b.color);
        changed |= range(ui, "Border Width", &mut b.width, min, max, default, "px");
        changed |= range(ui, "Border Opacity", &mut b.opacity, 0., 100., 100., "%");
    }
    changed
}
pub(super) fn background(
    ui: &mut Ui,
    b: &mut Background,
    commands: &mut Vec<Command>,
    preview: Option<&egui::TextureHandle>,
) -> bool {
    theme::label(ui, "Background Type");
    let mut changed = theme::segmented(
        ui,
        &mut b.kind,
        &[
            ("gradient", "Gradient"),
            ("solid", "Solid"),
            ("image", "Image"),
        ],
    );
    ui.add_space(20.);
    match b.kind.as_str() {
        "gradient" => {
            if theme::disclosure(ui, "gradient-presets", "Gradient Presets", false) {
                ui.add_space(8.);
                static PRESETS: OnceLock<Vec<Gradient>> = OnceLock::new();
                let presets = PRESETS.get_or_init(|| {
                    serde_json::from_str(include_str!("../../assets/gradient-presets.json"))
                        .expect("bundled gradient presets")
                });
                let size = (ui.available_width() - 24.) / 5.;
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
                                changed = true
                            }
                            if i % 5 == 4 {
                                ui.end_row()
                            }
                        }
                    });
            }
            ui.add_space(20.);
            changed |= range(
                ui,
                "Gradient Direction",
                &mut b.gradient.angle,
                0.,
                360.,
                135.,
                "°",
            );
            theme::label(ui, "Colors");
            let mut remove = None;
            let count = b.gradient.stops.len();
            for (i, stop) in b.gradient.stops.iter_mut().enumerate() {
                ui.push_id(i, |ui| {
                    egui::Frame::NONE
                        .fill(Palette::get(ui).field)
                        .corner_radius(8)
                        .inner_margin(8)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                changed |= theme::color_swatch(ui, &mut stop.color, 40.);
                                let mut value = format!("{:.0}", stop.position);
                                let width =
                                    (ui.available_width() - 20. - if count > 2 { 24. } else { 0. })
                                        .max(20.);
                                let r = ui.add_sized(
                                    Vec2::new(width, 38.),
                                    egui::TextEdit::singleline(&mut value)
                                        .margin(Vec2::new(12., 10.)),
                                );
                                if r.changed()
                                    && let Ok(n) = value.parse::<f32>()
                                {
                                    stop.position = n.clamp(0., 100.);
                                    changed = true
                                }
                                ui.label(
                                    egui::RichText::new("%")
                                        .size(13.)
                                        .color(Palette::get(ui).muted),
                                );
                                if count > 2 && ui.small_button("×").clicked() {
                                    remove = Some(i)
                                }
                            });
                        });
                });
                if i + 1 < count {
                    ui.add_space(8.);
                }
            }
            if let Some(i) = remove {
                b.gradient.stops.remove(i);
                changed = true
            }
            ui.add_space(4.);
            if theme::button(
                ui,
                "+ Add Color Stop",
                None,
                Vec2::new(121., 38.),
                false,
                true,
            )
            .clicked()
            {
                b.gradient.stops.push(Stop::default());
                changed = true
            }
        }
        "solid" => {
            changed |= theme::color_field(ui, "Background Color", &mut b.solid);
        }
        _ => {
            theme::label(ui, "Background Image");
            let upload = theme::button(
                ui,
                "",
                None,
                Vec2::new(ui.available_width(), 54.),
                false,
                true,
            );
            theme::text(
                ui,
                upload.rect.center(),
                Align2::CENTER_CENTER,
                "Click to upload image",
                16.,
                Palette::get(ui).text,
            );
            if upload.clicked() {
                commands.push(Command::ImportBackground);
            }
            if let Some(texture) = preview {
                ui.add_space(8.);
                let (rect, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 80.), Sense::hover());
                egui::Image::new((texture.id(), texture.size_vec2()))
                    .uv(theme::cover_uv(texture.size_vec2(), rect.size()))
                    .corner_radius(6)
                    .paint_at(ui, rect);
            }
            ui.add_space(20.);
            theme::label(ui, "Image Fit");
            changed |= theme::combo(
                ui,
                "image-fit",
                &mut b.image_fit,
                &[
                    ("cover", "Cover"),
                    ("contain", "Contain"),
                    ("stretch", "Stretch"),
                ],
            );
            ui.add_space(20.);
            changed |= range(ui, "Blur", &mut b.image_blur, 0., 50., 0., "px");
            changed |= theme::color_field(ui, "Overlay Color", &mut b.overlay_color);
            changed |= range(
                ui,
                "Overlay Opacity",
                &mut b.overlay_opacity,
                0.,
                100.,
                0.,
                "%",
            );
        }
    }
    if b.kind != "gradient" {
        ui.add_space(-20.);
    }
    theme::divider(ui);
    let (c, open) = theme::toggle(ui, "noise", "Noise", &mut b.noise, true);
    changed |= c;
    if open {
        ui.add_space(20.);
        changed |= range(
            ui,
            "Noise Intensity",
            &mut b.noise_intensity,
            0.,
            100.,
            10.,
            "%",
        );
    }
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
        let Ok(image) = crate::render::Renderer::default().render(&p, 0, "en", Some(64)) else {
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
    theme::label(ui, "Device Type");
    let mut kind = if s.use_3d { "3d" } else { "2d" }.into();
    let mut changed = theme::segmented(ui, &mut kind, &[("2d", "2D"), ("3d", "3D")]);
    s.use_3d = kind == "3d";
    ui.add_space(20.);
    if s.use_3d {
        theme::label(ui, "Device Model");
        changed |= theme::segmented(
            ui,
            &mut s.device_3d,
            &[("iphone", "iPhone"), ("samsung", "Samsung")],
        );
        ui.add_space(20.);
        changed |= range(
            ui,
            "Rotation X (Tilt)",
            &mut s.rotation_3d.x,
            -45.,
            45.,
            0.,
            "°",
        );
        changed |= range(
            ui,
            "Rotation Y (Turn)",
            &mut s.rotation_3d.y,
            -45.,
            45.,
            0.,
            "°",
        );
        changed |= range(
            ui,
            "Rotation Z (Roll)",
            &mut s.rotation_3d.z,
            -45.,
            45.,
            0.,
            "°",
        );
    } else if theme::disclosure(ui, "position-presets", "Position Presets", false) {
        ui.add_space(8.);
        egui::Grid::new("position-presets-grid")
            .num_columns(4)
            .spacing(Vec2::splat(6.))
            .show(ui, |ui| {
                for (i, (key, label)) in [
                    ("centered", "Centered"),
                    ("bleed-bottom", "Bleed Bottom"),
                    ("bleed-top", "Bleed Top"),
                    ("float-center", "Float Center"),
                    ("tilt-left", "Tilt Left"),
                    ("tilt-right", "Tilt Right"),
                    ("perspective", "Perspective"),
                    ("float-bottom", "Float Bottom"),
                ]
                .iter()
                .enumerate()
                {
                    let width = (ui.available_width() / ((4 - i % 4) as f32) - 6.).max(55.);
                    let (rect, r) = ui.allocate_exact_size(Vec2::new(width, 80.), Sense::click());
                    ui.painter().rect(
                        rect,
                        6.,
                        Palette::get(ui).field,
                        Stroke::new(1., Palette::get(ui).border),
                        StrokeKind::Inside,
                    );
                    theme::icon(
                        ui,
                        &format!("preset-{key}"),
                        Rect::from_center_size(
                            rect.center() - Vec2::new(0., 8.),
                            Vec2::new(28., 42.),
                        ),
                        Palette::get(ui).muted,
                    );
                    theme::text(
                        ui,
                        rect.center_bottom() - Vec2::new(0., 5.),
                        Align2::CENTER_BOTTOM,
                        label,
                        9.,
                        Palette::get(ui).muted,
                    );
                    if r.clicked() {
                        s.preset(key);
                        changed = true
                    }
                    if i % 4 == 3 {
                        ui.end_row()
                    }
                }
            });
    }
    if s.use_3d {
        ui.add_space(-20.);
    }
    theme::divider(ui);
    changed |= range(ui, "Screenshot Scale", &mut s.scale, 30., 100., 70., "%");
    changed |= range(ui, "Vertical Position", &mut s.y, -80., 180., 55., "%");
    changed |= range(ui, "Horizontal Position", &mut s.x, -80., 180., 50., "%");
    if s.use_3d {
        theme::label(ui, "Frame Color");
        let presets = crate::render::phone::frame_presets(&s.device_3d);
        let previous_row_height = ui.spacing().interact_size.y;
        ui.spacing_mut().interact_size.y = 28.;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.;
            for preset in presets {
                let key = preset.id.as_str();
                let name = preset.label.as_str();
                let (rect, r) = ui.allocate_exact_size(Vec2::splat(28.), Sense::click());
                let col = crate::render::raster::color(&preset.swatch, 100.);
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
                    ui.painter()
                        .circle_stroke(rect.center(), 13., Stroke::new(2., Color32::WHITE));
                    ui.painter().circle_stroke(
                        rect.center(),
                        15.,
                        Stroke::new(2., Palette::get(ui).accent),
                    );
                }
                if r.on_hover_text(name).clicked() {
                    s.frame_color_3d = Some(key.into());
                    changed = true
                }
            }
        });
        ui.spacing_mut().interact_size.y = previous_row_height;
        ui.add_space(20.);
        let p = Palette::get(ui);
        let (rect, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 60.), Sense::hover());
        ui.painter().rect_filled(rect, 8., p.field);
        theme::icon(
            ui,
            "info",
            Rect::from_min_size(rect.min + Vec2::new(12., 14.), Vec2::splat(16.)),
            p.muted.gamma_multiply(0.5),
        );
        theme::text(
            ui,
            rect.min + Vec2::new(38., 12.),
            Align2::LEFT_TOP,
            "Interactive Controls",
            12.,
            p.text,
        );
        theme::text(
            ui,
            rect.min + Vec2::new(38., 31.),
            Align2::LEFT_TOP,
            "Drag on preview to rotate • Alt+drag to move",
            12.,
            p.muted.gamma_multiply(0.8),
        );
    } else {
        ui.add_space(-20.);
        theme::divider(ui);
        changed |= range(
            ui,
            "Corner Radius",
            &mut s.corner_radius,
            0.,
            100.,
            24.,
            "px",
        );
        changed |= range(ui, "Tilt / Rotation", &mut s.rotation, -45., 45., 0., "°");
    }
    if !s.use_3d {
        ui.add_space(-20.);
        theme::divider(ui);
        changed |= shadow(ui, "device-shadow", &mut s.shadow, Shadow::default(), 100.);
        theme::divider(ui);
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
    let p = Palette::get(ui);
    let (rect, r) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 38.), Sense::click());
    ui.painter().rect(
        rect,
        8.,
        p.field,
        Stroke::new(1., p.border),
        StrokeKind::Inside,
    );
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
    theme::text(
        ui,
        rect.left_center() + Vec2::new(12., 0.),
        Align2::LEFT_CENTER,
        name,
        14.,
        p.text,
    );
    theme::chevron(ui, rect.right_center() - Vec2::new(16., 0.), true, p.muted);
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
    let p = Palette::get(ui);
    let mut changed = false;
    ui.add_space(8.);
    egui::Frame::NONE
        .fill(p.field)
        .corner_radius(8)
        .inner_margin(4)
        .show(ui, |ui| {
            ui.spacing_mut().interact_size.y = 32.;
            ui.push_id(id, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.;
                    ui.spacing_mut().interact_size.y = 32.;
                    ui.spacing_mut().button_padding = Vec2::new(6., 6.);
                    changed |= ui
                        .add_sized(
                            Vec2::new(52., 32.),
                            egui::DragValue::new(size).range(12.0..=300.0).speed(1.),
                        )
                        .changed();
                    changed |= theme::color_swatch(ui, color, 32.);
                    let remaining = (ui.available_width()
                        - if underline.is_some() { 96. } else { 32. })
                    .max(70.);
                    egui::ComboBox::from_id_salt("weight")
                        .popup_style(theme::popup_style(ui))
                        .width(remaining)
                        .selected_text(match weight.as_str() {
                            "300" => "Light",
                            "400" => "Regular",
                            "500" => "Medium",
                            "600" => "Semibold",
                            "700" => "Bold",
                            "800" => "Heavy",
                            _ => "Black",
                        })
                        .show_ui(ui, |ui| {
                            for (key, name) in [
                                ("300", "Light"),
                                ("400", "Regular"),
                                ("500", "Medium"),
                                ("600", "Semibold"),
                                ("700", "Bold"),
                                ("800", "Heavy"),
                                ("900", "Black"),
                            ] {
                                changed |= ui.selectable_value(weight, key.into(), name).changed();
                            }
                        });
                    for (key, name, value) in [
                        ("style-italic", "Italic", Some(italic)),
                        ("style-underline", "Underline", underline),
                        ("style-strikethrough", "Strikethrough", strike),
                    ] {
                        if let Some(value) = value {
                            let r = theme::icon_button(ui, key, name, Vec2::splat(28.), *value);
                            if r.clicked() {
                                *value = !*value;
                                changed = true
                            }
                        }
                    }
                });
            });
        });
    ui.add_space(20.);
    changed
}
fn translated_input(
    ui: &mut Ui,
    value: &mut String,
    hint: &str,
    target: FontTarget,
    commands: &mut Vec<Command>,
) -> bool {
    let mut changed = false;
    let width = ui.available_width();
    let response = ui.horizontal(|ui| {
        let edit = egui::TextEdit::multiline(value)
            .hint_text(hint)
            .desired_rows(2)
            .margin(Vec2::new(12., 10.))
            .font(theme::mono(14.));
        let response = ui.add_sized(Vec2::new(width, 55.), edit);
        changed |= response.changed();
        response.rect
    });
    let rect = response.inner;
    let button = Rect::from_min_size(
        Pos2::new(rect.right() - 30., rect.top() + 6.),
        Vec2::splat(24.),
    );
    let r = ui.interact(button, ui.auto_id_with("translate"), Sense::click());
    ui.painter()
        .rect_filled(button, 4., egui::Color32::from_rgb(118, 75, 162));
    theme::icon(
        ui,
        "translate-headline-btn",
        button.shrink(5.),
        egui::Color32::WHITE,
    );
    if r.on_hover_text("Translate to all languages").clicked() {
        commands.push(Command::Translate(target))
    }
    ui.add_space(24.);
    changed
}
pub(super) fn text(ui: &mut Ui, t: &mut Text, lang: &str, commands: &mut Vec<Command>) -> bool {
    let (mut changed, headline_open) =
        theme::toggle(ui, "headline", "Headline", &mut t.headline_enabled, true);
    ui.add_space(20.);
    let mut layout = t.layout(lang);
    if headline_open {
        changed |= translated_input(
            ui,
            t.headlines.entry(lang.into()).or_default(),
            "Your feature headline",
            FontTarget::Headline,
            commands,
        );
        font_picker(
            ui,
            "Headline Font",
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
            "Per-language layout",
            &mut t.per_language_layout,
            false,
        );
        changed |= c;
        ui.add_space(20.);
        theme::label(ui, "Text Position");
        changed |= theme::segmented(
            ui,
            &mut layout.position,
            &[("top", "Top"), ("bottom", "Bottom")],
        );
        ui.add_space(20.);
        changed |= range(
            ui,
            "Text Vertical Offset",
            &mut layout.offset_y,
            0.,
            100.,
            12.,
            "%",
        );
        changed |= range(
            ui,
            "Line Height",
            &mut layout.line_height,
            80.,
            250.,
            110.,
            "%",
        );
    }
    divider_after_control(ui);
    let (c, sub_open) = theme::toggle(
        ui,
        "subheadline",
        "Subheadline",
        &mut t.subheadline_enabled,
        true,
    );
    changed |= c;
    ui.add_space(20.);
    if sub_open {
        changed |= translated_input(
            ui,
            t.subheadlines.entry(lang.into()).or_default(),
            "Additional details",
            FontTarget::Subheadline,
            commands,
        );
        font_picker(
            ui,
            "Subheadline Font",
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
            "Subheadline Opacity",
            &mut t.subheadline_opacity,
            0.,
            100.,
            70.,
            "%",
        );
    }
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
    let p = Palette::get(ui);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 72.5), Sense::hover());
    theme::text(
        ui,
        rect.center() - Vec2::new(0., 9.),
        Align2::CENTER_CENTER,
        first,
        13.,
        p.muted,
    );
    theme::text(
        ui,
        rect.center() + Vec2::new(0., 13.),
        Align2::CENTER_CENTER,
        second,
        11.,
        p.muted.gamma_multiply(0.7),
    );
}
pub(super) fn element_buttons(
    ui: &mut Ui,
    s: &mut Screenshot,
    selected: &mut Option<String>,
    commands: &mut Vec<Command>,
) -> bool {
    let mut changed = false;
    let width = (ui.available_width() - 8.) / 2.;
    let previous = ui.spacing().interact_size;
    ui.spacing_mut().interact_size.y = 34.;
    egui::Grid::new("element-add-buttons")
        .num_columns(2)
        .spacing(Vec2::splat(8.))
        .show(ui, |ui| {
            if theme::button(
                ui,
                "Graphic",
                Some("add-graphic-btn"),
                Vec2::new(width, 34.),
                false,
                false,
            )
            .clicked()
            {
                commands.push(Command::ImportGraphic)
            }
            if theme::button(
                ui,
                "Text",
                Some("add-text-element-btn"),
                Vec2::new(width, 34.),
                false,
                false,
            )
            .clicked()
            {
                let e = Element::default();
                *selected = Some(e.id.clone());
                s.elements.push(e);
                changed = true
            }
            ui.end_row();
            if theme::button(ui, "Emoji", None, Vec2::new(width, 34.), false, false).clicked() {
                commands.push(Command::EmojiPicker)
            }
            if theme::button(
                ui,
                "Icon",
                Some("add-icon-btn"),
                Vec2::new(width, 34.),
                false,
                false,
            )
            .clicked()
            {
                commands.push(Command::IconPicker)
            }
        });
    ui.spacing_mut().interact_size = previous;
    ui.add_space(12.);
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
        empty_state(ui, "No elements yet", "Add graphics, text, emoji, or icons");
    }
    let mut remove = None;
    let mut swap = None;
    egui::ScrollArea::vertical()
        .id_salt("elements-list")
        .max_height(200.)
        .show(ui, |ui| {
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
                    "behind-screenshot" => "Behind",
                    "above-screenshot" => "Middle",
                    _ => "Front",
                };
                let (select, action) = layer_row(
                    ui,
                    &e.id,
                    name,
                    layer,
                    Some(&e.id) == selected.as_ref(),
                    |ui, rect| {
                        if e.kind == "text" {
                            theme::text(
                                ui,
                                rect.center(),
                                Align2::CENTER_CENTER,
                                "T",
                                14.,
                                Palette::get(ui).muted,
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
                if i + 1 < s.elements.len() {
                    ui.add_space(4.);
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
        theme::divider(ui);
        let heading = match e.kind.as_str() {
            "text" => "TEXT ELEMENT".into(),
            "emoji" => format!("{} EMOJI", e.emoji),
            "icon" => format!("ICON: {}", e.name.to_uppercase()),
            _ => e.name.to_uppercase(),
        };
        property_title(ui, &heading);
        theme::label(ui, "Layer");
        changed |= theme::combo(
            ui,
            "element-layer",
            &mut e.layer,
            &[
                ("behind-screenshot", "Behind Screenshot"),
                ("above-screenshot", "Above Screenshot"),
                ("above-text", "Above Text"),
            ],
        );
        ui.add_space(20.);
        changed |= range(ui, "Position X", &mut e.x, 0., 100., 50., "%");
        changed |= range(ui, "Position Y", &mut e.y, 0., 100., 50., "%");
        changed |= range(ui, "Size", &mut e.width, 2., 100., 20., "%");
        changed |= range(ui, "Rotation", &mut e.rotation, -180., 180., 0., "°");
        changed |= range(ui, "Opacity", &mut e.opacity, 0., 100., 100., "%");
        if e.kind == "text" {
            ui.add_space(-20.);
            theme::divider(ui);
            theme::label(ui, "Text");
            let initial = e.text.clone();
            changed |= translated_input(
                ui,
                e.texts.entry(lang.into()).or_insert(initial),
                "Enter text",
                FontTarget::Element(e.id.clone()),
                commands,
            );
            font_picker(
                ui,
                "Font",
                &e.font,
                FontTarget::Element(e.id.clone()),
                commands,
            );
            ui.add_space(20.);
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
            theme::label(ui, "Frame");
            changed |= theme::combo(
                ui,
                "text-frame",
                &mut e.frame,
                &[
                    ("none", "None"),
                    ("laurel-simple", "Laurel Simple"),
                    ("laurel-simple-star", "Laurel Simple + Star"),
                    ("laurel-detailed", "Laurel Detailed"),
                    ("laurel-detailed-star", "Laurel Detailed + Star"),
                    ("badge-circle", "Circle Badge"),
                    ("badge-ribbon", "Shield Badge"),
                ],
            );
            ui.add_space(20.);
            if e.frame != "none" {
                changed |= theme::color_field(ui, "Frame Color", &mut e.frame_color);
                changed |= range(ui, "Frame Scale", &mut e.frame_scale, 50., 200., 100., "%");
            }
        } else if e.kind == "icon" {
            ui.add_space(-20.);
            theme::divider(ui);
            changed |= theme::color_field(ui, "Icon Color", &mut e.icon_color);
            changed |= theme::slider_step(
                ui,
                "Stroke Width",
                &mut e.icon_stroke_width,
                0.5,
                4.,
                2.,
                "",
                0.25,
            );
            ui.add_space(-20.);
            theme::divider(ui);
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
    let add = ui
        .scope(|ui| {
            if !can_add {
                ui.disable();
                ui.multiply_opacity(0.4);
            }
            theme::button(
                ui,
                "Add Popout",
                Some("add-popout-btn"),
                Vec2::new(ui.available_width(), 34.),
                false,
                false,
            )
        })
        .inner;
    if add.clicked() {
        let p = Popout::default();
        *selected = Some(p.id.clone());
        s.popouts.push(p);
        changed = true;
    }
    ui.add_space(12.);
    if s.popouts.is_empty() {
        empty_state(
            ui,
            "No popouts yet",
            "Crop and magnify parts of your screenshot",
        );
    }
    let mut remove = None;
    let mut swap = None;
    egui::ScrollArea::vertical()
        .id_salt("popouts-list")
        .max_height(200.)
        .show(ui, |ui| {
            for (i, p) in s.popouts.iter().enumerate() {
                let (select, action) = layer_row(
                    ui,
                    &p.id,
                    &format!("Popout {}", i + 1),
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
                if i + 1 < s.popouts.len() {
                    ui.add_space(4.);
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
        theme::divider(ui);
        property_title(ui, "SOURCE REGION");
        if let Some(source) = source {
            changed |= crop_preview(ui, p, source);
        }
        ui.add_space(20.);
        changed |= range(ui, "Crop X", &mut p.crop_x, 0., 90., 25., "%");
        changed |= range(ui, "Crop Y", &mut p.crop_y, 0., 90., 25., "%");
        changed |= range(ui, "Crop Width", &mut p.crop_width, 5., 100., 30., "%");
        changed |= range(ui, "Crop Height", &mut p.crop_height, 5., 100., 30., "%");
        ui.add_space(-20.);
        theme::divider(ui);
        property_title(ui, "DISPLAY");
        changed |= range(ui, "Position X", &mut p.x, 0., 100., 70., "%");
        changed |= range(ui, "Position Y", &mut p.y, 0., 100., 30., "%");
        changed |= range(ui, "Size", &mut p.width, 5., 130., 30., "%");
        changed |= range(ui, "Rotation", &mut p.rotation, -180., 180., 0., "°");
        changed |= range(ui, "Opacity", &mut p.opacity, 0., 100., 100., "%");
        changed |= range(
            ui,
            "Corner Radius",
            &mut p.corner_radius,
            0.,
            50.,
            12.,
            "px",
        );
        theme::divider(ui);
        changed |= shadow(ui, "popout-shadow", &mut p.shadow, Shadow::popout(), 50.);
        theme::divider(ui);
        changed |= border(ui, "popout-border", &mut p.border, 0., 20., 3.);
    }
    changed
}

fn property_title(ui: &mut Ui, title: &str) {
    let p = Palette::get(ui);
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 17.), Sense::hover());
    theme::bold(ui, r.left_center(), Align2::LEFT_CENTER, title, 15., p.text);
    ui.add_space(12.);
}
fn layer_row(
    ui: &mut Ui,
    id: &str,
    name: &str,
    subtitle: &str,
    selected: bool,
    thumbnail: impl FnOnce(&Ui, Rect),
) -> (bool, Option<usize>) {
    let p = Palette::get(ui);
    let (r, res) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 42.), Sense::click());
    ui.painter().rect(
        r,
        6.,
        if selected {
            p.accent.gamma_multiply(0.1)
        } else {
            p.field
        },
        Stroke::new(
            1.,
            if selected {
                p.accent
            } else if res.hovered() {
                p.border
            } else {
                egui::Color32::TRANSPARENT
            },
        ),
        StrokeKind::Inside,
    );
    let thumb = Rect::from_center_size(r.left_center() + Vec2::new(23., 0.), Vec2::splat(28.));
    ui.painter().rect_filled(thumb, 4., p.panel);
    thumbnail(ui, thumb);
    let text = Rect::from_min_max(
        r.min + Vec2::new(45., 7.),
        Pos2::new(
            r.right() - if res.hovered() { 80. } else { 8. },
            r.bottom() - 7.,
        ),
    );
    let painter = ui.painter().with_clip_rect(text);
    painter.text(
        text.left_top(),
        Align2::LEFT_TOP,
        name.lines().next().unwrap_or("Text"),
        theme::sans(12.),
        p.text,
    );
    theme::text(
        ui,
        r.min + Vec2::new(45., 23.),
        Align2::LEFT_TOP,
        subtitle,
        10.,
        p.muted,
    );
    let mut action = None;
    if res.hovered() {
        for (index, label) in ["Move up", "Move down", "Delete"].iter().enumerate() {
            let b = Rect::from_center_size(
                r.right_center() - Vec2::new(65. - index as f32 * 24., 0.),
                Vec2::splat(22.),
            );
            let response = ui.interact(b, ui.make_persistent_id((id, index)), Sense::click());
            if response.hovered() {
                ui.painter().rect_filled(b, 4., p.panel);
            }
            if index == 2 {
                theme::icon(ui, "languages-modal-close", b.shrink(5.), p.muted);
            } else {
                let c = b.center();
                let d = if index == 0 { -1. } else { 1. };
                ui.painter().add(egui::Shape::line(
                    vec![
                        c + Vec2::new(-3., -1.5 * d),
                        c + Vec2::new(0., 1.5 * d),
                        c + Vec2::new(3., -1.5 * d),
                    ],
                    Stroke::new(1., p.muted),
                ));
            }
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
            .rect_filled(outside, 0., egui::Color32::from_black_alpha(140));
    }
    let blue = egui::Color32::from_rgb(10, 132, 255);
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
            egui::Color32::WHITE,
            Stroke::new(0.75, blue),
            StrokeKind::Inside,
        );
    }
    if res.drag_started()
        && let Some(pos) = res.interact_pointer_pos()
    {
        let handle = handles
            .iter()
            .position(|p| p.distance(pos) < 8.)
            .unwrap_or(8);
        ui.data_mut(|d| d.insert_temp(res.id, handle));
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

fn divider_after_control(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.), Sense::hover());
    ui.painter().line_segment(
        [r.left_top(), r.right_top()],
        Stroke::new(1., Palette::get(ui).border),
    );
    ui.add_space(20.);
}
