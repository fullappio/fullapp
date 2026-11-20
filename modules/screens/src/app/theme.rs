//! The Screen studio's look: Build's fonts, style and controls from [`fullapp_kit::ui`], with the
//! studio's own SVG icons and colour emoji.
use egui::{Align2, Color32, FontId, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2};
use fullapp_kit::{chrome, ui as kit};
use std::{collections::BTreeMap, sync::OnceLock};

/// Lucide glyphs of the studio's controls (`Lucide300.ttf`, as Build).
pub(super) mod glyph {
    pub(in crate::app) const CHEVRON_UP: char = '\u{e070}';
    pub(in crate::app) const CHEVRON_DOWN: char = '\u{e06d}';
    pub(in crate::app) const DOWNLOAD: char = '\u{e0b2}';
    pub(in crate::app) const EYE: char = '\u{e0ba}';
    pub(in crate::app) const ELLIPSIS_VERTICAL: char = '\u{e0b7}';
    pub(in crate::app) const FOLDER_OPEN: char = '\u{e247}';
    pub(in crate::app) const GRIP_VERTICAL: char = '\u{e0eb}';
    pub(in crate::app) const IMAGE: char = '\u{e0f6}';
    pub(in crate::app) const IMAGE_PLUS: char = '\u{e1f7}';
    pub(in crate::app) const INFO: char = '\u{e0f9}';
    pub(in crate::app) const ITALIC: char = '\u{e0fb}';
    pub(in crate::app) const LAYOUT_GRID: char = '\u{e0ff}';
    pub(in crate::app) const PALETTE: char = '\u{e1dd}';
    pub(in crate::app) const PLUS: char = '\u{e13d}';
    pub(in crate::app) const ROTATE_CCW: char = '\u{e148}';
    pub(in crate::app) const SCAN: char = '\u{e257}';
    pub(in crate::app) const SETTINGS: char = '\u{e154}';
    pub(in crate::app) const SMARTPHONE: char = '\u{e163}';
    pub(in crate::app) const SMILE: char = '\u{e164}';
    pub(in crate::app) const SPARKLES: char = '\u{e412}';
    pub(in crate::app) const SQUARE_PLUS: char = '\u{e173}';
    pub(in crate::app) const STAR: char = '\u{e176}';
    pub(in crate::app) const STRIKETHROUGH: char = '\u{e177}';
    pub(in crate::app) const TYPE: char = '\u{e198}';
    pub(in crate::app) const UNDERLINE: char = '\u{e19a}';
    pub(in crate::app) const UPLOAD: char = '\u{e19e}';
    pub(in crate::app) const X: char = '\u{e1b2}';
    pub(in crate::app) const ZOOM_IN: char = '\u{e1b6}';
}

/// A field's fill in Build's properties panel (`src/right.rs`), behind the kit's field edge.
const FIELD_FILL: Color32 = Color32::from_rgb(0x16, 0x19, 0x1D);
/// The number box beside a slider.
const VALUE_WIDTH: f32 = 64.;
/// The reset glyph at its end.
const RESET_WIDTH: f32 = 18.;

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
        let color = |value| chrome::color(value, !dark);
        Self {
            canvas: color(chrome::BG),
            panel: color(chrome::PANEL),
            field: color(chrome::PANEL2),
            border: color(chrome::BORDER),
            text: color(chrome::TEXT),
            muted: color(chrome::MUTED),
            accent: chrome::ACCENT,
        }
    }
}

/// Inter, the text of the whole studio.
pub(in crate::app) fn sans(size: f32) -> FontId {
    kit::body(size)
}

/// A Lucide glyph.
pub(in crate::app) fn lucide(size: f32) -> FontId {
    kit::lucide(size)
}

/// The studio's interface fonts are Build's (Inter, Lucide, Material); the fonts users pick for
/// their screenshots are rendered by [`crate::render::text`].
pub(crate) fn register_fonts(fonts: &mut egui::FontDefinitions) {
    kit::register_fonts(fonts);
}

pub(super) fn popup_style(ui: &Ui) -> egui::style::StyleModifier {
    let mut style = ui.style().as_ref().clone();
    egui::containers::menu::menu_style(&mut style);
    style.into()
}

/// Build's style, with Build's properties-panel fields.
pub(super) fn apply(ui: &mut Ui, light: bool) {
    let mut style = kit::style(light);
    let tone = |dark| chrome::color(dark, light);
    let v = &mut style.visuals;
    // egui panels inside the studio take the card's colour.
    v.panel_fill = tone(chrome::PANEL);
    v.extreme_bg_color = tone(FIELD_FILL);
    v.widgets.inactive.bg_stroke = Stroke::new(1., tone(kit::FIELD_EDGE));
    for w in [
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
    ] {
        w.corner_radius = kit::FIELD_RADIUS.into();
    }
    ui.set_style(style);
}

pub(super) fn text(ui: &Ui, pos: Pos2, align: Align2, label: &str, size: f32, color: Color32) {
    ui.painter().text(pos, align, label, sans(size), color);
}
pub(super) fn bold(ui: &Ui, pos: Pos2, align: Align2, label: &str, size: f32, color: Color32) {
    ui.painter().text(pos, align, label, kit::bold(size), color);
}

/// Build's frameless icon button with a Lucide glyph; `on` keeps the hover chip (a style that
/// is set, as Build's canvas toggles).
pub(super) fn glyph_button(ui: &mut Ui, glyph: char, size: f32, tip: &str, on: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(28.), Sense::click());
    let enabled = ui.is_enabled();
    if on || (response.hovered() && enabled) {
        ui.painter()
            .rect_filled(rect, chrome::CONTROL_RADIUS, kit::tone(ui, chrome::PANEL2));
    }
    let colour = kit::tone(
        ui,
        if on || (response.hovered() && enabled) {
            chrome::TEXT
        } else {
            chrome::MUTED
        },
    );
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        glyph.to_string(),
        lucide(size),
        colour,
    );
    response.widget_info(|| {
        if on {
            egui::WidgetInfo::selected(egui::WidgetType::Checkbox, enabled, true, tip)
        } else {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, tip)
        }
    });
    response.on_hover_text(tip)
}

/// The muted caption above a field.
pub(super) fn label(ui: &mut Ui, label: &str) {
    kit::field_label(ui, label);
}

/// The end of a group: Build's section rule.
pub(super) fn section_end(ui: &mut Ui) {
    ui.add_space(2.);
    kit::separator(ui);
}

/// Text choices in Build's well. Returns whether `value` changed.
pub(super) fn segmented(ui: &mut Ui, value: &mut String, choices: &[(&str, &str)]) -> bool {
    let labels: Vec<_> = choices.iter().map(|(_, label)| (None, *label)).collect();
    let selected = choices
        .iter()
        .position(|(key, _)| value == key)
        .unwrap_or(usize::MAX);
    let id = ("fullapp-screens-segmented", choices.first().map(|c| c.0));
    let chosen = kit::segmented(ui, id, &labels, selected);
    if chosen == selected {
        return false;
    }
    *value = choices[chosen].0.into();
    true
}

/// A section whose head carries a switch, as Build's section heads: bold title, the switch, the
/// chevron. The switch turns the value on or off (and opens the section when it turns on); the
/// rest of the head folds it. Returns whether the value changed and whether the body shows. The
/// caller ends the section with [`section_end`].
pub(super) fn toggle(
    ui: &mut Ui,
    id: &str,
    label: &str,
    value: &mut bool,
    collapsible: bool,
) -> (bool, bool) {
    if !collapsible {
        let changed = kit::switch_line(ui, label, false, value).changed();
        return (changed, *value);
    }
    ui.add_space(6.);
    let key = ui.make_persistent_id(("fullapp-screens-switch-section", id));
    let default_open = label == "Headline" || id == "device-shadow";
    let mut open = ui.data(|d| d.get_temp::<bool>(key)).unwrap_or(default_open);
    let (head, rect, _) = kit::section_head(ui, label, open);
    let switch = Rect::from_center_size(
        Pos2::new(rect.right() - 41., rect.center().y),
        Vec2::new(34., 20.),
    );
    let flipped = kit::toggle(
        &mut ui.new_child(
            egui::UiBuilder::new()
                .max_rect(switch)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        ),
        value,
    )
    .changed();
    if flipped && *value {
        open = true;
    }
    if head.clicked() {
        open = !open;
    }
    ui.data_mut(|d| d.insert_temp(key, open));
    (flipped, open && *value)
}

/// A caption, Build's slider and its value in a number box; a double click on the rail or the ↺
/// after the box puts the default back.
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
    kit::field_label(ui, label_text);
    let snap = |v: f32| (((v - min) / step).round() * step + min).clamp(min, max);
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.;
        let width = (ui.available_width() - VALUE_WIDTH - 8.).max(40.);
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(width, 20.), Sense::click_and_drag());
        let (left, right) = (rect.left() + 8., rect.right() - 8.);
        if (response.clicked() || response.dragged())
            && let Some(pos) = response.interact_pointer_pos()
        {
            let next = snap(min + (max - min) * ((pos.x - left) / (right - left)).clamp(0., 1.));
            if *value != next {
                *value = next;
                changed = true
            }
        }
        if response.double_clicked() {
            *value = reset;
            changed = true
        }
        let share = ((*value - min) / (max - min).max(0.001)).clamp(0., 1.);
        kit::paint_slider(ui, rect, share);
        if !ui.visuals().dark_mode {
            // The white knob keeps an edge on the light card.
            ui.painter().circle_stroke(
                Pos2::new(left + (right - left) * share, rect.center().y),
                7.,
                Stroke::new(1., kit::tone(ui, kit::FIELD_EDGE_HOVER)),
            );
        }
        response.widget_info(|| egui::WidgetInfo::slider(true, *value as f64, label_text));
        let (edited, field) = number_box(ui, response.id.with("value"), value, suffix, snap);
        changed |= edited;
        // The reset glyph shows at the end of the box while the row is hovered.
        let reset_rect = Rect::from_center_size(
            field.right_center() - Vec2::new(RESET_WIDTH / 2. + 3., 0.),
            Vec2::splat(RESET_WIDTH),
        );
        let reset_response = ui
            .interact(reset_rect, response.id.with("reset"), Sense::click())
            .on_hover_text("Reset to default");
        if ui.ui_contains_pointer() {
            ui.painter().text(
                reset_rect.center(),
                Align2::CENTER_CENTER,
                glyph::ROTATE_CCW.to_string(),
                lucide(13.),
                kit::tone(
                    ui,
                    if reset_response.hovered() {
                        chrome::TEXT
                    } else {
                        chrome::MUTED
                    },
                ),
            );
        }
        reset_response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Reset to default")
        });
        if reset_response.clicked() {
            *value = reset;
            changed = true
        }
    });
    changed
}

/// The value as the slider shows it: whole numbers without decimals.
fn shown(value: f32, suffix: &str) -> String {
    if value.fract().abs() < 0.01 {
        format!("{value:.0}{suffix}")
    } else {
        let digits = format!("{value:.2}");
        format!(
            "{}{suffix}",
            digits.trim_end_matches('0').trim_end_matches('.')
        )
    }
}

/// Build's 30-high number box. The typed text is kept while the box has the focus; a number in it
/// goes through `accept` (clamping, steps).
pub(super) fn number_box(
    ui: &mut Ui,
    id: egui::Id,
    value: &mut f32,
    suffix: &str,
    accept: impl FnOnce(f32) -> f32,
) -> (bool, Rect) {
    let mut text: String = ui
        .data(|d| d.get_temp(id))
        .unwrap_or_else(|| shown(*value, suffix));
    let response = ui.add_sized(
        Vec2::new(VALUE_WIDTH, 30.),
        egui::TextEdit::singleline(&mut text)
            .id(id.with("edit"))
            .vertical_align(egui::Align::Center),
    );
    let mut changed = false;
    if response.changed() {
        let number: String = text
            .trim()
            .chars()
            .take_while(|c| c.is_ascii_digit() || matches!(c, '-' | '.'))
            .collect();
        if let Ok(v) = number.parse::<f32>()
            && v.is_finite()
        {
            let next = accept(v);
            if next != *value {
                *value = next;
                changed = true;
            }
        }
    }
    if response.has_focus() {
        ui.data_mut(|d| d.insert_temp(id, text));
    } else {
        ui.data_mut(|d| d.remove::<String>(id));
    }
    (changed, response.rect)
}

/// The colour of a `#rrggbb` value.
fn colour_of(value: &str) -> Color32 {
    let c = crate::render::raster::color(value, 100.);
    Color32::from_rgb(c[0], c[1], c[2])
}

/// A colour swatch as Build draws it (15 × 15, rounded, outlined) that opens egui's colour picker.
pub(super) fn swatch(ui: &mut Ui, rect: Rect, value: &mut String) -> bool {
    let response = ui.interact(rect.expand(4.), ui.auto_id_with("swatch"), Sense::click());
    let mut c = colour_of(value);
    ui.painter().rect(
        rect,
        4,
        c,
        Stroke::new(1., kit::tone(ui, chrome::BORDER)),
        StrokeKind::Inside,
    );
    let popup = response.id.with("picker");
    if response.clicked() {
        egui::Popup::toggle_id(ui.ctx(), popup);
    }
    let mut changed = false;
    egui::Popup::from_response(&response)
        .id(popup)
        .style(popup_style(ui))
        .open_memory(None)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            changed = egui::color_picker::color_picker_color32(
                ui,
                &mut c,
                egui::color_picker::Alpha::Opaque,
            );
        });
    response.on_hover_text("Pick a colour").widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::ColorButton, true, value.as_str())
    });
    if changed {
        *value = format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b())
    }
    changed
}

/// A 30-high outlined box of `width` (Build's colour chip) holding the swatch and the hex value.
pub(super) fn color_box(ui: &mut Ui, value: &mut String, width: f32) -> bool {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 30.), Sense::hover());
    ui.painter().rect(
        rect,
        kit::FIELD_RADIUS,
        Color32::TRANSPARENT,
        Stroke::new(1., kit::tone(ui, kit::FIELD_EDGE)),
        StrokeKind::Inside,
    );
    let mut changed = swatch(
        ui,
        Rect::from_center_size(rect.left_center() + Vec2::new(17., 0.), Vec2::splat(15.)),
        value,
    );
    let field = Rect::from_min_max(
        Pos2::new(rect.left() + 29., rect.top() + 1.),
        Pos2::new(rect.right() - 6., rect.bottom() - 1.),
    );
    // A child keeps the row's cursor where the box ends.
    let mut inside = ui.new_child(egui::UiBuilder::new().max_rect(field).layout(
        egui::Layout::centered_and_justified(egui::Direction::TopDown),
    ));
    changed |= inside
        .add(
            egui::TextEdit::singleline(value)
                .frame(false)
                .vertical_align(egui::Align::Center)
                .desired_width(field.width()),
        )
        .changed();
    changed
}

pub(super) fn color_field(ui: &mut Ui, name: &str, value: &mut String) -> bool {
    kit::field_label(ui, name);
    color_box(ui, value, ui.available_width())
}

/// Build's dropdown ([`kit::dropdown`]) whose menu takes the studio's style, light or dark (egui's
/// popups otherwise take the host's).
pub(super) fn dropdown<R>(ui: &mut Ui, text: &str, add: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    let (rect, response) = kit::dropdown_button(ui, text);
    egui::Popup::menu(&response)
        .style(popup_style(ui))
        .show(|ui| {
            ui.set_min_width(rect.width() - 12.);
            add(ui)
        })
        .map(|r| r.inner)
}

/// Build's dropdown over `(value, label)` choices.
pub(super) fn combo(ui: &mut Ui, id: &str, value: &mut String, choices: &[(&str, &str)]) -> bool {
    let mut changed = false;
    let shown = choices
        .iter()
        .find(|(v, _)| value == *v)
        .map_or(value.clone(), |(_, l)| (*l).to_owned());
    ui.push_id(id, |ui| {
        dropdown(ui, &shown, |ui| {
            for (key, label) in choices {
                if ui.selectable_label(value == key, *label).clicked() {
                    changed |= value.as_str() != *key;
                    *value = (*key).into();
                    ui.close();
                }
            }
        });
    });
    changed
}

pub(super) fn icon(ui: &Ui, name: &str, rect: Rect, color: Color32) {
    static ICONS: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    let icons = ICONS.get_or_init(|| {
        serde_json::from_str(include_str!("../../assets/ui-icons.json"))
            .expect("upstream SVG catalog")
    });
    let Some(svg) = icons.get(name) else { return };
    let key = egui::Id::new(("fullapp-screens-svg", name, color.to_array()));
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
pub(super) fn emoji(ui: &Ui, value: &str, rect: Rect) {
    type Typography = std::sync::Arc<std::sync::Mutex<crate::render::text::Typography>>;
    let id = egui::Id::new(("fullapp-screens-color-emoji", value));
    let existing = ui.ctx().data(|d| d.get_temp::<egui::TextureHandle>(id));
    let texture = existing.unwrap_or_else(|| {
        let renderer_id = egui::Id::new("fullapp-screens-ui-emoji-renderer");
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
    let (r, response) = ui.allocate_exact_size(Vec2::new(210., 30.), Sense::click());
    if response.hovered() {
        ui.painter().rect_filled(r, chrome::CONTROL_RADIUS, p.field);
    }
    let color = if label == "Remove" {
        Color32::from_rgb(255, 69, 58)
    } else {
        p.text
    };
    icon(
        ui,
        icon_name,
        Rect::from_center_size(r.left_center() + Vec2::new(17., 0.), Vec2::splat(14.)),
        color,
    );
    text(
        ui,
        r.left_center() + Vec2::new(32., 0.),
        Align2::LEFT_CENTER,
        label,
        kit::BODY_SIZE,
        color,
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    response
}

pub(super) fn cover_uv(source: Vec2, target: Vec2) -> Rect {
    let scale = (target.x / source.x).max(target.y / source.y);
    let displayed = source * scale;
    let uv = target / displayed;
    Rect::from_center_size(Pos2::new(0.5, 0.5), uv)
}
