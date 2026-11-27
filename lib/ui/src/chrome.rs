//! FullApp editor colours and panel treatment shared by the three studios.

use egui::{vec2, Color32, Rect, Stroke, StrokeKind, Ui};

pub const BG: Color32 = Color32::from_rgb(0x13, 0x14, 0x16);
pub const PANEL: Color32 = Color32::from_rgb(0x17, 0x18, 0x1C);
pub const PANEL2: Color32 = Color32::from_rgb(0x1E, 0x20, 0x24);
pub const BORDER: Color32 = Color32::from_rgb(0x2A, 0x2C, 0x31);
pub const TEXT: Color32 = Color32::from_rgb(0xE6, 0xE7, 0xEA);
pub const MUTED: Color32 = Color32::from_rgb(0x96, 0x9A, 0xA1);
pub const ACCENT: Color32 = Color32::from_rgb(0x4B, 0x39, 0xEF);
pub const ACCENT_HI: Color32 = Color32::from_rgb(0x6A, 0x5C, 0xF5);

pub const ROW_SELECTED: Color32 = Color32::from_rgb(0x1E, 0x1E, 0x40);
pub const HOVER: Color32 = Color32::from_rgb(0x2A, 0x2C, 0x33);
pub const CONTROL_RADIUS: u8 = 6;
pub const PANEL_RADIUS: u8 = 12;
/// One text size for every label and button in the title bar, whichever studio is active.
pub const TITLE_TEXT_SIZE: f32 = 13.0;

pub fn color(dark_color: Color32, light: bool) -> Color32 {
    if light {
        recolour(dark_color)
    } else {
        dark_color
    }
}

/// Draw the inset panel surface and return its usable bounds.
pub fn side_card(ui: &Ui, light: bool) -> Rect {
    let area = ui.max_rect();
    let card = Rect::from_min_max(area.min + vec2(8.0, 1.0), area.max - vec2(8.0, 6.0));
    ui.painter().rect(
        card,
        PANEL_RADIUS,
        color(PANEL, light),
        Stroke::new(1.0, color(BORDER, light)),
        StrokeKind::Inside,
    );
    card.shrink(1.0)
}

/// Dark grey (channel mean) → light grey of the same place, from the rebuild's own palette (BG,
/// PANEL, PANEL2, BORDER, field edge, MUTED, TEXT) mapped onto the captured light values.
const GREYS: [(f32, f32); 13] = [
    (0x00 as f32, 0xEC as f32),
    (0x13 as f32, 0xF4 as f32),
    (0x17 as f32, 0xFF as f32),
    (0x1A as f32, 0xFF as f32),
    (0x21 as f32, 0xF8 as f32),
    (0x2B as f32, 0xEC as f32),
    (0x33 as f32, 0xE4 as f32),
    (0x45 as f32, 0xCF as f32),
    (0x7B as f32, 0x80 as f32),
    (0x98 as f32, 0x62 as f32),
    (0xC0 as f32, 0x34 as f32),
    (0xE7 as f32, 0x0E as f32),
    (0xF6 as f32, 0x0E as f32),
];

/// The light builder's colour for one of the dark builder's.
pub fn recolour(c: Color32) -> Color32 {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    if a == 0 {
        return c;
    }
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    // The selected row's dark violet (#1E1E40) and the red of errors have light counterparts.
    if (r, g, b) == (0x1E, 0x1E, 0x40) {
        return Color32::from_rgba_unmultiplied(0xEC, 0xEC, 0xFD, a);
    }
    if (r, g, b) == (0xD6, 0x62, 0x54) || (r, g, b) == (0xF0, 0x5A, 0x63) {
        return Color32::from_rgba_unmultiplied(0xD2, 0x30, 0x2E, a);
    }
    // Coloured values (accents, theme colours) and white keep their colour.
    if max - min > 26 || min >= 0xF8 {
        return c;
    }
    let mean = (r as f32 + g as f32 + b as f32) / 3.0;
    let grey = GREYS
        .windows(2)
        .find(|w| mean >= w[0].0 && mean <= w[1].0)
        .map(|w| w[0].1 + (mean - w[0].0) / (w[1].0 - w[0].0) * (w[1].1 - w[0].1))
        .unwrap_or(0x0C as f32);
    // Keep the slight blue of the greys (none on the white panels).
    let k = if grey >= 248.0 { 0.0 } else { 0.5 };
    let tint = |v: u8| (grey + (v as f32 - mean) * k).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgba_unmultiplied(tint(r), tint(g), tint(b), a)
}

pub fn title_bar(ctx: &egui::Context, fill: Color32, light: bool, show: impl FnOnce(&mut Ui)) {
    egui::TopBottomPanel::top("top")
        .exact_height(45.0)
        .show_separator_line(false)
        .frame(egui::Frame::new().fill(fill).inner_margin(egui::Margin {
            left: 0,
            right: 0,
            top: 2,
            bottom: 0,
        }))
        .show(ctx, |ui| {
            if light {
                ui.style_mut().visuals = egui::Visuals::light();
                ui.visuals_mut().selection.bg_fill = ACCENT;
            }
            for style in [egui::TextStyle::Body, egui::TextStyle::Button] {
                ui.style_mut()
                    .text_styles
                    .insert(style, egui::FontId::proportional(TITLE_TEXT_SIZE));
            }
            let title = ui.interact(
                ui.max_rect(),
                ui.id().with("title_bar_drag"),
                egui::Sense::click_and_drag(),
            );
            if title.double_clicked() {
                fullapp_platform::native_window::title_double_click(ui.ctx());
            } else if title.drag_started() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
            show(ui);
        });
}

pub fn sync_studio_visuals(ctx: &egui::Context, light: bool) {
    let key = egui::Id::new("fullapp_build_visuals");
    let current = ctx.style_of(egui::Theme::Dark).visuals.clone();
    if current.dark_mode != light {
        return;
    }
    if light {
        ctx.data_mut(|d| d.insert_temp(key, current));
        ctx.set_visuals_of(egui::Theme::Dark, crate::visuals(true));
    } else if let Some(build) = ctx.data(|d| d.get_temp::<egui::Visuals>(key)) {
        ctx.set_visuals_of(egui::Theme::Dark, build);
    }
}

pub fn toolbar_row(ui: &mut Ui, rect: Rect, right: bool, id: &'static str) -> Ui {
    let layout = if right {
        egui::Layout::right_to_left(egui::Align::Center)
    } else {
        egui::Layout::left_to_right(egui::Align::Center)
    };
    let mut row = ui.new_child(
        egui::UiBuilder::new()
            .id(("fullapp_title_bar", id))
            .max_rect(rect)
            .layout(layout),
    );
    row.set_clip_rect(rect.intersect(ui.clip_rect()));
    row
}
