//! Styles and SVG assets transcribed from upstream styles.css/index.html (27c7667).
use eframe::egui::{
    self, Align2, Color32, FontFamily, FontId, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui,
    Vec2,
};
use std::{collections::BTreeMap, sync::OnceLock};
#[derive(Clone, Copy)]
pub(super) struct Palette {
    pub(super) canvas: Color32,
    pub(super) panel: Color32,
    pub(super) field: Color32,
    pub(super) border: Color32,
    pub(super) text: Color32,
    pub(super) muted: Color32,
    pub(super) accent: Color32,
}
impl Palette {
    pub(super) fn get(ui: &Ui) -> Self {
        Self::for_dark(ui.visuals().dark_mode)
    }
    pub(super) fn for_dark(dark: bool) -> Self {
        if dark {
            Self {
                canvas: rgb(10, 10, 11),
                panel: rgb(20, 20, 22),
                field: rgb(28, 28, 31),
                border: rgb(42, 42, 46),
                text: Color32::WHITE,
                muted: rgb(161, 161, 166),
                accent: rgb(10, 132, 255),
            }
        } else {
            Self {
                canvas: rgb(245, 245, 247),
                panel: Color32::WHITE,
                field: rgb(232, 232, 237),
                border: rgb(210, 210, 215),
                text: rgb(29, 29, 31),
                muted: rgb(110, 110, 115),
                accent: rgb(0, 122, 255),
            }
        }
    }
}
const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}
pub(super) fn setup(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "upstream-sans".into(),
        egui::FontData::from_static(include_bytes!(
            "../../assets/fonts/LiberationSans-Regular.ttf"
        ))
        .into(),
    );
    fonts.font_data.insert(
        "upstream-semibold".into(),
        egui::FontData::from_static(include_bytes!("../../assets/fonts/LiberationSans-Bold.ttf"))
            .into(),
    );
    fonts
        .families
        .get_mut(&FontFamily::Proportional)
        .unwrap()
        .insert(0, "upstream-sans".into());
    fonts.font_data.insert(
        "upstream-mono".into(),
        egui::FontData::from_static(include_bytes!(
            "../../assets/fonts/LiberationMono-Regular.ttf"
        ))
        .into(),
    );
    fonts
        .families
        .get_mut(&FontFamily::Monospace)
        .unwrap()
        .insert(0, "upstream-mono".into());
    fonts.families.insert(
        FontFamily::Name("semibold".into()),
        vec!["upstream-semibold".into()],
    );
    // Follow the original CSS system-font stack on each desktop platform.
    for (weight, key) in [(400, "upstream-sans"), (600, "upstream-semibold")] {
        if let Some(font) = system_ui_font(weight) {
            fonts.font_data.insert(key.into(), font.into());
        }
    }
    ctx.set_fonts(fonts);
    for dark in [true, false] {
        let p = Palette::for_dark(dark);
        let mut style = egui::Style {
            visuals: if dark {
                egui::Visuals::dark()
            } else {
                egui::Visuals::light()
            },
            ..Default::default()
        };
        style.visuals.panel_fill = p.panel;
        style.visuals.window_fill = p.panel;
        style.visuals.extreme_bg_color = p.field;
        style.visuals.faint_bg_color = p.field;
        style.visuals.override_text_color = Some(p.text);
        style.visuals.selection.bg_fill = p.accent;
        style.visuals.selection.stroke = Stroke::new(1., p.accent);
        style.visuals.window_stroke = Stroke::new(1., p.border);
        style.visuals.window_corner_radius = 12.into();
        for w in [
            &mut style.visuals.widgets.inactive,
            &mut style.visuals.widgets.noninteractive,
            &mut style.visuals.widgets.hovered,
            &mut style.visuals.widgets.active,
        ] {
            w.bg_fill = p.field;
            w.weak_bg_fill = p.field;
            w.bg_stroke = Stroke::new(1., p.border);
            w.fg_stroke = Stroke::new(1., p.text);
            w.corner_radius = 8.into();
        }
        style.visuals.widgets.hovered.bg_stroke = Stroke::new(1., p.muted);
        style.visuals.widgets.active.bg_stroke = Stroke::new(1., p.accent);
        style.spacing.item_spacing = Vec2::new(8., 0.);
        style.spacing.button_padding = Vec2::new(12., 10.);
        style.spacing.interact_size = Vec2::new(36., 38.);
        style.spacing.slider_width = 220.;
        style.spacing.scroll.bar_width = 5.;
        style
            .text_styles
            .insert(egui::TextStyle::Body, FontId::proportional(14.));
        style
            .text_styles
            .insert(egui::TextStyle::Button, FontId::proportional(13.));
        style
            .text_styles
            .insert(egui::TextStyle::Small, FontId::proportional(11.));
        style.text_styles.insert(
            egui::TextStyle::Heading,
            FontId::new(15., FontFamily::Name("semibold".into())),
        );
        ctx.set_style_of(
            if dark {
                egui::Theme::Dark
            } else {
                egui::Theme::Light
            },
            style,
        );
    }
}
fn system_ui_font(weight: u16) -> Option<egui::FontData> {
    use cosmic_text::fontdb;
    let fonts = cosmic_text::FontSystem::new();
    let names = if cfg!(target_os = "macos") {
        vec![
            "SF Pro Display",
            "SF Pro Text",
            ".SF NS",
            ".SFNSDisplay",
            "Helvetica Neue",
        ]
    } else {
        vec!["Segoe UI", "Roboto"]
    };
    for name in names {
        let family = [fontdb::Family::Name(name)];
        if let Some(id) = fonts.db().query(&fontdb::Query {
            families: &family,
            weight: fontdb::Weight(weight),
            ..Default::default()
        }) {
            return fonts.db().with_face_data(id, |bytes, index| {
                let mut data = egui::FontData::from_owned(bytes.to_vec());
                data.index = index;
                data
            });
        }
    }
    None
}
pub(super) fn text(ui: &Ui, pos: Pos2, align: Align2, label: &str, size: f32, color: Color32) {
    ui.painter()
        .text(pos, align, label, FontId::proportional(size), color);
}
pub(super) fn bold(ui: &Ui, pos: Pos2, align: Align2, label: &str, size: f32, color: Color32) {
    ui.painter().text(
        pos,
        align,
        label,
        FontId::new(size, FontFamily::Name("semibold".into())),
        color,
    );
}
pub(super) fn icon(ui: &Ui, name: &str, rect: Rect, color: Color32) {
    static ICONS: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    let icons = ICONS.get_or_init(|| {
        serde_json::from_str(include_str!("../../assets/ui-icons.json"))
            .expect("upstream SVG catalog")
    });
    let Some(svg) = icons.get(name) else { return };
    let key = egui::Id::unique(("upstream-svg", name, color.to_array()));
    let cached = ui.ctx().data(|d| d.get_temp::<egui::TextureHandle>(key));
    let texture = if let Some(t) = cached {
        t
    } else {
        let rgba = color.to_srgba_unmultiplied();
        let col = format!("#{:02x}{:02x}{:02x}", rgba[0], rgba[1], rgba[2]);
        let mut svg = svg.replace("currentColor", &col);
        if name == "info" {
            svg = svg
                .replace("#000000", &col)
                .replace("#000", &col)
                .replace("black", &col);
        }
        let Ok(bitmap) = crate::render::svg(svg.as_bytes(), 160) else {
            return;
        };
        let image = egui::ColorImage::from_rgba_unmultiplied(
            [bitmap.width() as usize, bitmap.height() as usize],
            bitmap.as_raw(),
        );
        let t = ui
            .ctx()
            .load_texture(format!("{name}-{col}"), image, egui::TextureOptions::LINEAR);
        ui.ctx().data_mut(|d| d.insert_temp(key, t.clone()));
        t
    };
    ui.painter().image(
        texture.id(),
        rect,
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
        Color32::from_white_alpha(color.a()),
    );
}
pub(super) fn chevron(ui: &Ui, center: Pos2, down: bool, color: Color32) {
    let points = if down {
        vec![
            center + Vec2::new(-3., -1.5),
            center + Vec2::new(0., 1.5),
            center + Vec2::new(3., -1.5),
        ]
    } else {
        vec![
            center + Vec2::new(-1.5, -3.),
            center + Vec2::new(1.5, 0.),
            center + Vec2::new(-1.5, 3.),
        ]
    };
    ui.painter()
        .add(egui::Shape::line(points, Stroke::new(1.4, color)));
}
pub(super) fn icon_button(
    ui: &mut Ui,
    key: &str,
    title: &str,
    size: Vec2,
    filled: bool,
) -> Response {
    let p = Palette::get(ui);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, title));
    if filled || response.hovered() {
        ui.painter().rect(
            rect,
            6.,
            if response.hovered() {
                p.canvas
            } else {
                p.field
            },
            if filled {
                Stroke::new(1., p.border)
            } else {
                Stroke::NONE
            },
            StrokeKind::Inside,
        );
    }
    icon(
        ui,
        key,
        Rect::from_center_size(
            rect.center(),
            Vec2::splat(if size.y > 34. { 16. } else { 18. }),
        ),
        p.muted,
    );
    response.on_hover_text(title)
}
pub(super) fn button(
    ui: &mut Ui,
    label: &str,
    key: Option<&str>,
    size: Vec2,
    primary: bool,
    dashed: bool,
) -> Response {
    let p = Palette::get(ui);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    let bg = if primary {
        p.accent
    } else if !dashed || response.hovered() {
        p.field
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect(
        rect,
        8.,
        bg,
        if dashed {
            Stroke::NONE
        } else if !primary {
            Stroke::new(1., p.border)
        } else {
            Stroke::NONE
        },
        StrokeKind::Inside,
    );
    if dashed {
        for (a, b) in [
            (
                rect.left_top() + Vec2::new(6., 0.),
                rect.right_top() - Vec2::new(6., 0.),
            ),
            (
                rect.left_bottom() + Vec2::new(6., 0.),
                rect.right_bottom() - Vec2::new(6., 0.),
            ),
            (
                rect.left_top() + Vec2::new(0., 6.),
                rect.left_bottom() - Vec2::new(0., 6.),
            ),
            (
                rect.right_top() + Vec2::new(0., 6.),
                rect.right_bottom() - Vec2::new(0., 6.),
            ),
        ] {
            let len = a.distance(b);
            let dir = (b - a) / len;
            let mut x = 0.;
            while x < len {
                ui.painter().line_segment(
                    [a + dir * x, a + dir * (x + 3.).min(len)],
                    Stroke::new(1., p.border),
                );
                x += 6.;
            }
        }
    }
    let col = if primary {
        Color32::WHITE
    } else if dashed {
        p.muted
    } else {
        p.text
    };
    if size.y >= 60. && size.x < 100. {
        if let Some(key) = key {
            icon(
                ui,
                key,
                Rect::from_center_size(rect.center_top() + Vec2::new(0., 22.), Vec2::splat(16.)),
                col,
            );
        } else if label == "Emoji" {
            text(
                ui,
                rect.center_top() + Vec2::new(0., 22.),
                Align2::CENTER_CENTER,
                "😀",
                16.,
                col,
            );
        }
        text(
            ui,
            rect.center_bottom() - Vec2::new(0., 14.),
            Align2::CENTER_CENTER,
            label,
            12.,
            col,
        );
        return response;
    }
    if label == "Emoji" {
        let x = rect.center().x - 28.;
        emoji(
            ui,
            "😀",
            Rect::from_center_size(Pos2::new(x + 8., rect.center().y), Vec2::splat(20.)),
        );
        text(
            ui,
            Pos2::new(x + 22., rect.center().y),
            Align2::LEFT_CENTER,
            label,
            12.,
            col,
        );
        return response;
    }
    if label == "Add Screenshots" {
        icon(
            ui,
            key.unwrap_or("add-screenshot-btn"),
            Rect::from_center_size(rect.left_center() + Vec2::new(15., 0.), Vec2::splat(16.)),
            col,
        );
        for (i, line) in ["Add", "Screenshots"].iter().enumerate() {
            text(
                ui,
                rect.center() + Vec2::new(10., (i as f32 - 0.5) * 14.),
                Align2::CENTER_CENTER,
                line,
                12.,
                col,
            );
        }
        return response;
    }
    let text_width = ui
        .painter()
        .layout_no_wrap(
            label.into(),
            FontId::proportional(if primary { 13. } else { 12. }),
            col,
        )
        .size()
        .x;
    if let Some(key) = key {
        let x = rect.center().x - (text_width + 22.) / 2.;
        icon(
            ui,
            key,
            Rect::from_center_size(Pos2::new(x + 8., rect.center().y), Vec2::splat(16.)),
            col,
        );
        text(
            ui,
            Pos2::new(x + 22., rect.center().y),
            Align2::LEFT_CENTER,
            label,
            if primary { 13. } else { 12. },
            col,
        );
    } else {
        text(ui, rect.center(), Align2::CENTER_CENTER, label, 13., col)
    }
    response
}
pub(super) fn label(ui: &mut Ui, label: &str) {
    let p = Palette::get(ui);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 14.), Sense::hover());
    text(ui, rect.left_top(), Align2::LEFT_TOP, label, 12., p.muted);
    ui.add_space(8.);
}
pub(super) fn divider(ui: &mut Ui) {
    ui.add_space(20.);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.), Sense::hover());
    ui.painter().line_segment(
        [rect.left_top(), rect.right_top()],
        Stroke::new(1., Palette::get(ui).border),
    );
    ui.add_space(20.);
}
pub(super) fn segmented(ui: &mut Ui, value: &mut String, choices: &[(&str, &str)]) -> bool {
    let p = Palette::get(ui);
    let (rect, base) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 38.), Sense::hover());
    ui.painter().rect_filled(rect, 8., p.field);
    let mut changed = false;
    let width = (rect.width() - 6.) / choices.len() as f32;
    for (i, (key, label)) in choices.iter().enumerate() {
        let r = Rect::from_min_size(
            rect.min + Vec2::new(3. + i as f32 * width, 3.),
            Vec2::new(width, 32.),
        );
        let response = ui.interact(r, base.id.with(i), Sense::click());
        if response.clicked() {
            *value = (*key).into();
            changed = true
        }
        let selected = value == key;
        if selected {
            ui.painter().rect_filled(r, 6., p.canvas);
        }
        text(
            ui,
            r.center(),
            Align2::CENTER_CENTER,
            label,
            13.,
            if selected { p.text } else { p.muted },
        );
    }
    changed
}
pub(super) fn disclosure(ui: &mut Ui, id: &str, label: &str, default_open: bool) -> bool {
    let key = ui.make_persistent_id(id);
    let mut open = ui.ctx().data_mut(|d| *d.get_temp_mut_or(key, default_open));
    let p = Palette::get(ui);
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.), Sense::click());
    if response.clicked() {
        open = !open;
        ui.ctx().data_mut(|d| d.insert_temp(key, open));
    }
    ui.painter().rect_filled(rect, 6., p.field);
    text(
        ui,
        rect.left_center() + Vec2::new(12., 0.),
        Align2::LEFT_CENTER,
        label,
        12.,
        p.text,
    );
    let center = rect.right_center() - Vec2::new(16., 0.);
    let direction = if open { -1. } else { 1. };
    ui.painter().add(egui::Shape::line(
        vec![
            center + Vec2::new(-3., -1.5 * direction),
            center + Vec2::new(0., 1.5 * direction),
            center + Vec2::new(3., -1.5 * direction),
        ],
        Stroke::new(1.4, p.muted),
    ));
    open
}
pub(super) fn toggle(
    ui: &mut Ui,
    id: &str,
    label: &str,
    value: &mut bool,
    collapsible: bool,
) -> (bool, bool) {
    let key = ui.make_persistent_id(id);
    let mut open = ui
        .ctx()
        .data_mut(|d| *d.get_temp_mut_or(key, label == "Headline" || id == "device-shadow"));
    let p = Palette::get(ui);
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 40.), Sense::click());
    let switch = Rect::from_center_size(
        rect.right_center() - Vec2::new(22., 0.),
        Vec2::new(44., 24.),
    );
    let mut changed = false;
    if response.clicked() {
        if response
            .interact_pointer_pos()
            .is_some_and(|p| p.x >= switch.left())
        {
            *value = !*value;
            changed = true;
            if *value {
                open = true
            }
        } else if collapsible {
            open = !open
        } else {
            *value = !*value;
            changed = true
        }
        ui.ctx().data_mut(|d| d.insert_temp(key, open));
    }
    if collapsible {
        chevron(
            ui,
            rect.left_center() + Vec2::new(6., 0.),
            open,
            p.muted.gamma_multiply(0.5),
        );
    }
    text(
        ui,
        rect.left_center() + Vec2::new(if collapsible { 18. } else { 0. }, 0.),
        Align2::LEFT_CENTER,
        label,
        14.,
        p.text,
    );
    ui.painter()
        .rect_filled(switch, 12., if *value { p.accent } else { p.field });
    let x = if *value {
        switch.right() - 12.
    } else {
        switch.left() + 12.
    };
    ui.painter()
        .circle_filled(Pos2::new(x, switch.center().y), 10., Color32::WHITE);
    (changed, open && *value)
}
pub(super) fn slider(
    ui: &mut Ui,
    label_text: &str,
    value: &mut f32,
    min: f32,
    max: f32,
    reset: f32,
    suffix: &str,
) -> bool {
    slider_step(ui, label_text, value, min, max, reset, suffix, 1.)
}
#[allow(clippy::too_many_arguments)]
pub(super) fn slider_step(
    ui: &mut Ui,
    label_text: &str,
    value: &mut f32,
    min: f32,
    max: f32,
    reset: f32,
    suffix: &str,
    step: f32,
) -> bool {
    label(ui, label_text);
    let p = Palette::get(ui);
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 18.), Sense::hover());
    let track = Rect::from_min_size(
        rect.left_center() - Vec2::new(0., 2.),
        Vec2::new((rect.width() - 87.).max(20.), 4.),
    );
    let hit = Rect::from_min_max(
        Pos2::new(track.left() - 8., rect.top()),
        Pos2::new(track.right() + 8., rect.bottom()),
    );
    let drag = ui.interact(hit, response.id.with("range"), Sense::click_and_drag());
    let mut changed = false;
    if (drag.clicked() || drag.dragged())
        && let Some(pos) = drag.interact_pointer_pos()
    {
        let next =
            min + (max - min) * ((pos.x - track.left() - 8.) / (track.width() - 16.)).clamp(0., 1.);
        let next = ((next - min) / step).round() * step + min;
        if *value != next {
            *value = next;
            changed = true
        }
    }
    if drag.double_clicked() {
        *value = reset;
        changed = true
    }
    ui.painter().rect_filled(track, 2., p.field);
    let t = (*value - min) / (max - min).max(0.001);
    ui.painter().circle_filled(
        Pos2::new(
            track.left() + 8. + t.clamp(0., 1.) * (track.width() - 16.),
            track.center().y,
        ),
        8.,
        p.accent,
    );
    let display = if value.fract().abs() < 0.01 {
        format!("{:.0}{suffix}", *value)
    } else {
        format!(
            "{}{suffix}",
            format!("{:.2}", *value)
                .trim_end_matches('0')
                .trim_end_matches('.')
        )
    };
    text(
        ui,
        rect.right_center() - Vec2::new(30., 0.),
        Align2::RIGHT_CENTER,
        &display,
        13.,
        p.muted,
    );
    let reset_rect =
        Rect::from_center_size(rect.right_center() - Vec2::new(9., 0.), Vec2::splat(18.));
    let reset_response = ui
        .interact(reset_rect, response.id.with("reset"), Sense::click())
        .on_hover_text("Reset to default");
    if reset_response.clicked() {
        *value = reset;
        changed = true
    }
    if response.hovered() || drag.hovered() || reset_response.hovered() {
        text(
            ui,
            reset_rect.center(),
            Align2::CENTER_CENTER,
            "↶",
            15.,
            p.muted,
        )
    }
    ui.add_space(20.);
    changed
}
pub(super) fn color_swatch(ui: &mut Ui, value: &mut String, size: f32) -> bool {
    let c = crate::render::raster::color(value, 100.);
    let mut c = Color32::from_rgb(c[0], c[1], c[2]);
    let mut response = None;
    ui.scope(|ui| {
        ui.spacing_mut().interact_size = Vec2::splat(size);
        response = Some(ui.color_edit_button_srgba(&mut c));
    });
    if let Some(r) = response.as_ref() {
        let p = Palette::get(ui);
        ui.painter().rect_filled(r.rect, 0., p.field);
        let rect = Rect::from_center_size(
            r.rect.center(),
            Vec2::new((size - 4.).max(1.), (size - 8.).max(1.)),
        );
        ui.painter().rect(
            rect,
            0.,
            c,
            Stroke::new(1., p.muted.gamma_multiply(0.5)),
            StrokeKind::Inside,
        );
    }
    let changed = response.is_some_and(|r| r.changed());
    if changed {
        *value = format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b())
    }
    changed
}
pub(super) fn color_field(ui: &mut Ui, name: &str, value: &mut String) -> bool {
    label(ui, name);
    let mut changed = false;
    ui.horizontal(|ui| {
        changed |= color_swatch(ui, value, 40.);
        changed |= ui
            .add_sized(
                Vec2::new((ui.available_width()).max(20.), 40.),
                egui::TextEdit::singleline(value)
                    .font(egui::TextStyle::Monospace)
                    .margin(Vec2::new(12., 10.)),
            )
            .changed();
    });
    ui.add_space(20.);
    changed
}
pub(super) fn combo(ui: &mut Ui, id: &str, value: &mut String, choices: &[(&str, &str)]) -> bool {
    let mut changed = false;
    egui::ComboBox::from_id_salt(id)
        .width(ui.available_width())
        .icon(|ui, rect, visuals, _| {
            chevron(ui, rect.center(), true, visuals.fg_stroke.color);
        })
        .selected_text(
            choices
                .iter()
                .find(|(v, _)| value == *v)
                .map_or(value.as_str(), |(_, l)| *l),
        )
        .show_ui(ui, |ui| {
            for (key, label) in choices {
                changed |= ui.selectable_value(value, (*key).into(), *label).changed();
            }
        });
    changed
}

pub(super) fn emoji(ui: &Ui, value: &str, rect: Rect) {
    type Typography = std::sync::Arc<std::sync::Mutex<crate::render::text::Typography>>;
    let id = egui::Id::unique(("color-emoji", value));
    let existing = ui.ctx().data(|d| d.get_temp::<egui::TextureHandle>(id));
    let texture = existing.unwrap_or_else(|| {
        let renderer_id = egui::Id::unique("ui-emoji-renderer");
        let renderer = ui.ctx().data_mut(|d| {
            d.get_temp_mut_or_insert_with::<Typography>(renderer_id, || {
                std::sync::Arc::new(std::sync::Mutex::new(Default::default()))
            })
            .clone()
        });
        let image = renderer
            .lock()
            .unwrap()
            .render(&crate::render::text::TextSpec {
                text: value,
                family: "\"Apple Color Emoji\", \"Segoe UI Emoji\", \"Noto Color Emoji\", sans-serif",
                size: 48.,
                weight: "400",
                italic: false,
                color: image::Rgba([255; 4]),
                width: 64,
                line_height: 1.2,
                underline: false,
                strike: false,
            });
        let texture = ui.ctx().load_texture(
            value,
            super::image_data(&image),
            egui::TextureOptions::LINEAR,
        );
        ui.ctx().data_mut(|d| d.insert_temp(id, texture.clone()));
        texture
    });
    ui.painter().image(
        texture.id(),
        rect,
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
        Color32::WHITE,
    );
}
pub(super) fn menu_item(ui: &mut Ui, label: &str, icon_name: &str) -> Response {
    let p = Palette::get(ui);
    let (r, response) = ui.allocate_exact_size(Vec2::new(210., 33.), Sense::click());
    if response.hovered() {
        ui.painter().rect_filled(r, 4., p.field);
    }
    let color = if label == "Remove" {
        Color32::from_rgb(255, 69, 58)
    } else {
        p.text
    };
    icon(
        ui,
        icon_name,
        Rect::from_center_size(r.left_center() + Vec2::new(19., 0.), Vec2::splat(14.)),
        color,
    );
    text(
        ui,
        r.left_center() + Vec2::new(34., 0.),
        Align2::LEFT_CENTER,
        label,
        12.,
        color,
    );
    response
}

pub(super) fn cover_uv(source: Vec2, target: Vec2) -> Rect {
    let scale = (target.x / source.x).max(target.y / source.y);
    let displayed = source * scale;
    let uv = target / displayed;
    Rect::from_center_size(Pos2::new(0.5, 0.5), uv)
}
