use crate::core::model::Project;
use crate::editor::canvas::screen::{
    draw_frame_on, draw_phone_overlay, draw_status_bar, screen_radius, system_insets, Device,
    DeviceKind, DEVICES,
};
use egui::{
    pos2, vec2, Color32, CornerRadius, Id, Layout, Margin, Rect, RichText, ScrollArea, Stroke, Ui,
    UiBuilder,
};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};

/// Design tokens extracted automatically from the active FullApp project's `project.theme`.
#[derive(Clone, Debug, PartialEq)]
pub struct AppDesignTokens {
    pub primary: Color32,
    pub secondary: Color32,
    pub tertiary: Color32,
    pub primary_background: Color32,
    pub secondary_background: Color32,
    pub primary_text: Color32,
    pub secondary_text: Color32,
    pub heading_font: String,
    pub body_font: String,
    pub corner_radius: f32,
    pub dark: bool,
    pub app_name: String,
}

impl AppDesignTokens {
    pub fn from_project(p: &Project, dark: bool) -> Self {
        let pick = |name: &str| {
            let [r, g, b, a] = p.theme.color(name, dark);
            Color32::from_rgba_unmultiplied(r, g, b, a)
        };
        let app_name = if p.name.trim().is_empty() {
            "My App".to_string()
        } else {
            p.name.trim().to_string()
        };
        let heading_font = if p.theme.heading_font.trim().is_empty() {
            "Inter".to_string()
        } else {
            p.theme.heading_font.trim().to_string()
        };
        let body_font = if p.theme.body_font.trim().is_empty() {
            heading_font.clone()
        } else {
            p.theme.body_font.trim().to_string()
        };
        Self {
            primary: pick("Primary"),
            secondary: pick("Secondary"),
            tertiary: pick("Tertiary"),
            primary_background: pick("Primary Background"),
            secondary_background: pick("Secondary Background"),
            primary_text: pick("Primary Text"),
            secondary_text: pick("Secondary Text"),
            heading_font,
            body_font,
            corner_radius: 14.0,
            dark,
            app_name,
        }
    }

    pub fn primary_hex(&self) -> String {
        hex_of(self.primary)
    }
    pub fn secondary_hex(&self) -> String {
        hex_of(self.secondary)
    }
    pub fn background_hex(&self) -> String {
        hex_of(self.primary_background)
    }
    pub fn surface_hex(&self) -> String {
        hex_of(self.secondary_background)
    }
    pub fn text_hex(&self) -> String {
        hex_of(self.primary_text)
    }
    pub fn muted_text_hex(&self) -> String {
        hex_of(self.secondary_text)
    }
}

pub fn hex_of(c: Color32) -> String {
    format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b())
}

pub fn is_dark_color(c: Color32) -> bool {
    let luma = 0.299 * c.r() as f32 + 0.587 * c.g() as f32 + 0.114 * c.b() as f32;
    luma < 142.0
}

pub fn contrast_ink(bg: Color32) -> Color32 {
    if is_dark_color(bg) {
        Color32::WHITE
    } else {
        Color32::from_rgb(15, 23, 42)
    }
}

/// Interactive color swatch + hex input row for Theme / Design inspectors.
pub fn color_picker_row(ui: &mut Ui, id_salt: &str, label: &str, hex: &mut String, fallback: Color32) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(11.5).color(color(ui, Role::FormTextMuted)));
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            let te = ui.add_sized(
                [84.0, 24.0],
                egui::TextEdit::singleline(hex)
                    .id_salt((id_salt, "hex"))
                    .hint_text("#4B39EF"),
            );
            if te.changed() {
                changed = true;
            }
            let mut c = super::parse_hex_color(hex, fallback);
            if ui.color_edit_button_srgba(&mut c).changed() {
                *hex = hex_of(c);
                changed = true;
            }
        });
    });
    changed
}

#[derive(Clone, Debug)]
pub struct StudioPhoneConfig {
    pub device_idx: usize,
    pub zoom: f32,
    pub dark: bool,
    pub auto_theme: bool,
}

impl Default for StudioPhoneConfig {
    fn default() -> Self {
        Self {
            device_idx: 0,
            zoom: 1.0,
            dark: false,
            auto_theme: true,
        }
    }
}

pub fn phone_devices() -> Vec<(usize, &'static Device)> {
    DEVICES
        .iter()
        .enumerate()
        .filter(|(_, d)| d.kind == DeviceKind::Phone)
        .collect()
}

pub fn active_device(cfg: &StudioPhoneConfig) -> &'static Device {
    DEVICES
        .get(cfg.device_idx)
        .filter(|d| d.kind == DeviceKind::Phone)
        .unwrap_or(&DEVICES[0])
}

pub struct DeviceToolbarOut {
    pub sync_app_theme: bool,
    pub theme_mode_changed: bool,
}

/// Renders FullApp-style device, zoom, Light/Dark, and Auto-Theme controls.
pub fn draw_device_toolbar(ui: &mut Ui, id_prefix: &str, cfg: &mut StudioPhoneConfig) -> DeviceToolbarOut {
    let mut out = DeviceToolbarOut {
        sync_app_theme: false,
        theme_mode_changed: false,
    };
    let dev = active_device(cfg);
    ui.horizontal_wrapped(|ui| {
        egui::ComboBox::from_id_salt((id_prefix, "device-select"))
            .selected_text(RichText::new(dev.name).size(11.5))
            .width(128.0)
            .show_ui(ui, |ui| {
                for (idx, d) in phone_devices() {
                    let lbl = format!("{} ({}×{})", d.name, d.w as u32, d.h as u32);
                    ui.selectable_value(&mut cfg.device_idx, idx, lbl);
                }
            });

        if ui
            .add(egui::Button::new(RichText::new("−").size(12.0)).min_size(vec2(22.0, 24.0)))
            .clicked()
        {
            cfg.zoom = (cfg.zoom - 0.1).clamp(0.65, 1.35);
        }
        let pct = format!("{}%", (cfg.zoom * 100.0).round() as i32);
        if ui
            .add(egui::Button::new(RichText::new(pct).size(11.0)).min_size(vec2(44.0, 24.0)))
            .on_hover_text(t!("build-fullrevenue-zoom-reset"))
            .clicked()
        {
            cfg.zoom = 1.0;
        }
        if ui
            .add(egui::Button::new(RichText::new("+").size(12.0)).min_size(vec2(22.0, 24.0)))
            .clicked()
        {
            cfg.zoom = (cfg.zoom + 0.1).clamp(0.65, 1.35);
        }

        let mode_lbl = if cfg.dark {
            t!("build-fullrevenue-mode-dark")
        } else {
            t!("build-fullrevenue-mode-light")
        };
        if ui
            .add(
                egui::Button::new(RichText::new(mode_lbl).size(11.5))
                    .fill(if cfg.dark {
                        color(ui, Role::FormAccent).gamma_multiply(0.20)
                    } else {
                        color(ui, Role::FormHover)
                    })
                    .min_size(vec2(64.0, 24.0)),
            )
            .clicked()
        {
            cfg.dark = !cfg.dark;
            out.theme_mode_changed = true;
        }

        let auto_btn = ui.add(
            egui::Button::new(
                RichText::new(t!("build-fullrevenue-auto-theme-pill"))
                    .size(11.5)
                    .strong()
                    .color(if cfg.auto_theme {
                        color(ui, Role::FormAccent)
                    } else {
                        color(ui, Role::FormTextMuted)
                    }),
            )
            .fill(if cfg.auto_theme {
                color(ui, Role::FormAccent).gamma_multiply(0.16)
            } else {
                color(ui, Role::FormHover)
            })
            .stroke(Stroke::new(
                1.0,
                if cfg.auto_theme {
                    color(ui, Role::FormAccent)
                } else {
                    color(ui, Role::FormCardEdge)
                },
            ))
            .min_size(vec2(96.0, 24.0)),
        );
        if auto_btn.clicked() {
            cfg.auto_theme = !cfg.auto_theme;
            if cfg.auto_theme {
                out.sync_app_theme = true;
            }
        }
    });
    out
}

pub struct StudioPhoneOut {
    pub screen_rect: Rect,
    pub content_rect: Rect,
    pub scale: f32,
}

/// Renders the exact FullApp phone canvas bezel (`editor::canvas::screen::draw_frame_on`),
/// status bar (`9:41`, signal, wifi, battery), Dynamic Island, home indicator, and
/// hosts an interactive clipped `egui::Ui` inside the device safe area.
pub fn draw_studio_phone(
    ui: &mut Ui,
    cfg: &StudioPhoneConfig,
    screen_bg: Color32,
    id_salt: &str,
    avail_size: egui::Vec2,
    content: impl FnOnce(&mut Ui, f32),
) -> StudioPhoneOut {
    let device = active_device(cfg);
    let pad = 28.0;
    let fit_w = ((avail_size.x - pad * 2.0).max(200.0)) / (device.w + 34.0);
    let fit_h = ((avail_size.y - pad * 2.0).max(320.0)) / (device.h + 34.0);
    let base_s = fit_w.min(fit_h).clamp(0.45, 0.92);
    let s = (base_s * cfg.zoom).clamp(0.45, 1.05);

    let screen_w = device.w * s;
    let screen_h = device.h * s;
    let frame_w = screen_w + 36.0 * s;
    let frame_h = screen_h + 36.0 * s;

    let canvas_w = avail_size.x.max(frame_w + 16.0);
    let canvas_h = avail_size.y.max(frame_h + 16.0);

    let (canvas_rect, _) = ui.allocate_exact_size(vec2(canvas_w, canvas_h), egui::Sense::hover());

    // Canvas backdrop matching FullApp's real editor canvas
    let painter = ui.painter_at(canvas_rect);
    painter.rect_filled(canvas_rect, CornerRadius::same(12), color(ui, Role::BuildCanvasPreviewBg));
    painter.rect_stroke(
        canvas_rect,
        CornerRadius::same(12),
        Stroke::new(1.0, color(ui, Role::FormCardEdge)),
        egui::StrokeKind::Inside,
    );

    let center = canvas_rect.center();
    let screen = Rect::from_center_size(center, vec2(screen_w, screen_h));

    // Exact FullApp hardware bezel (titanium edge, shadow, side buttons, earpiece)
    draw_frame_on(&painter, ui, center, screen.size(), device, s);

    // Clipped rounded screen background
    let rad = screen_radius(device, s);
    painter.rect_filled(screen, CornerRadius::same(rad.min(255.0) as u8), screen_bg);

    let (sys_top, sys_bottom) = system_insets(device, true);
    let status_h = sys_top * s;
    let bottom_h = sys_bottom * s;
    let content_rect = Rect::from_min_max(
        pos2(screen.left() + 2.0, screen.top() + status_h),
        pos2(screen.right() - 2.0, (screen.bottom() - bottom_h).max(screen.top() + status_h + 40.0)),
    );

    // Interactive screen content hosted inside the real phone screen
    ui.scope_builder(
        UiBuilder::new()
            .id_salt(Id::new((id_salt, "phone-content")))
            .max_rect(content_rect)
            .layout(Layout::top_down(egui::Align::Min)),
        |ui| {
            ui.set_clip_rect(content_rect.intersect(canvas_rect));
            ScrollArea::vertical()
                .id_salt((id_salt, "phone-scroll"))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    egui::Frame::new()
                        .inner_margin(Margin::symmetric((14.0 * s).round() as i8, (6.0 * s).round() as i8))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            content(ui, s);
                        });
                });
        },
    );

    // Paint status bar, Dynamic Island, and home indicator on a foreground layer over the screen
    let fg_layer = egui::LayerId::new(ui.layer_id().order, Id::new((id_salt, "phone-chrome-overlay")));
    let fg_painter = ui.ctx().layer_painter(fg_layer).with_clip_rect(screen.intersect(canvas_rect));
    let on_dark = is_dark_color(screen_bg);
    draw_status_bar(&fg_painter, screen, status_h, s, on_dark, "9:41");
    draw_phone_overlay(&fg_painter, screen, device, s, on_dark);

    StudioPhoneOut {
        screen_rect: screen,
        content_rect,
        scale: s,
    }
}
