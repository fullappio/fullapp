pub use fullapp_build_core::*;
use egui::{FontData, FontDefinitions, FontFamily};
use fullapp_theme::Role;
use std::sync::Arc;

use fullapp_platform::native_window::{self, DEFAULT_INTERFACE_SCALE};

mod verified {
#[cfg(target_os = "macos")]
    pub const SYNTHETIC_PASTE_INTERVAL: f64 = 0.3;
    pub const STORYBOARD_ZOOM_MIN: f32 = 0.05;
    pub const STORYBOARD_ARROW_HALF_WIDTH: f32 = 5.4;
    pub const PALETTE_TILE_ASPECT: f32 = 1.15;
}

pub(crate) static LOCALE: fullapp_i18n::Catalog = fullapp_i18n::Catalog::new(
    "build",
    [include_str!(concat!(env!("OUT_DIR"), "/locale/en.ftl")), include_str!(concat!(env!("OUT_DIR"), "/locale/fr.ftl"))],
);

pub(crate) fn interface_scale(value: Option<&str>) -> f32 {
    let requested = value.and_then(|v| v.parse::<f64>().ok())
        .unwrap_or(DEFAULT_INTERFACE_SCALE);
    let scale = native_window::interface_scale_update(DEFAULT_INTERFACE_SCALE, requested)
        .unwrap_or(DEFAULT_INTERFACE_SCALE);
    let scale = if scale.is_finite() { scale } else { DEFAULT_INTERFACE_SCALE };
    let renderer_scale = scale as f32;
    if renderer_scale.is_finite() && renderer_scale > 0.0 {
        renderer_scale
    } else {
        DEFAULT_INTERFACE_SCALE as f32
    }
}

pub fn setup_style(ctx: &egui::Context) {
    setup_style_at(ctx, interface_scale(None), true);
}

pub(crate) fn setup_style_at(ctx: &egui::Context, scale: f32, studio_fonts: bool) {
    ctx.set_zoom_factor(scale);
    let mut fonts = FontDefinitions::default();
    let try_font = |paths: &[&str]| paths.iter().find_map(|p| std::fs::read(p).ok());
    let symbols = try_font(&["/System/Library/Fonts/Supplemental/Arial Unicode.ttf"]);
    if let Some(s) = symbols {
        fonts.font_data.insert("symbols".into(), Arc::new(FontData::from_owned(s)));
        fonts.families.get_mut(&FontFamily::Proportional).unwrap().push("symbols".into());
    }
    fullapp_ui::register_fonts(&mut fonts);
    fonts.font_data.insert("inter-tight".into(), Arc::new(FontData::from_static(include_bytes!("../../../asset/InterTight-Regular.ttf"))));
    fonts.families.insert(FontFamily::Name("inter-tight".into()), vec!["inter-tight".into()]);
    fonts.font_data.insert("navigation-material".into(), Arc::new(FontData::from_static(crate::render::nav_icons::FONT_BYTES)));
    fonts.families.insert(FontFamily::Name("navigation-material".into()), vec!["navigation-material".into()]);
    fonts.font_data.insert("flutterflow-icons".into(), Arc::new(FontData::from_static(include_bytes!("../../../asset/NewFFIcons.ttf"))));
    fonts.families.insert(FontFamily::Name("flutterflow-icons".into()), vec!["flutterflow-icons".into()]);
    fonts.font_data.insert("legacy-widget-icons".into(), Arc::new(FontData::from_static(include_bytes!("../../../asset/FFIcons.ttf"))));
    fonts.families.insert(FontFamily::Name("legacy-widget-icons".into()), vec!["legacy-widget-icons".into()]);
    fonts.font_data.insert("widget-tree-icons".into(), Arc::new(FontData::from_static(include_bytes!("../../../asset/WidgetTreeIcons.ttf"))));
    fonts.families.insert(FontFamily::Name("widget-tree-icons".into()), vec!["widget-tree-icons".into()]);
    crate::render::widget_icons::register_fonts(&mut fonts);
    crate::editor::property::icon_picker::register_fonts(&mut fonts);
    if studio_fonts {
        crate::studio::window::studio_fonts(&mut fonts);
    }
    ctx.set_fonts(fonts);

    let dark = fullapp_theme::dark();
    let mut style = (*ctx.style()).clone();
    let v = &mut style.visuals;
    *v = egui::Visuals::dark();
    v.panel_fill = dark.get(Role::BgWindow);
    v.window_fill = dark.get(Role::SurfacePanel);
    v.extreme_bg_color = dark.get(Role::SurfaceRaised);
    v.faint_bg_color = dark.get(Role::SurfaceRaised);
    v.window_stroke = egui::Stroke::new(1.0, dark.get(Role::Line));
    v.override_text_color = Some(dark.get(Role::Text));
    v.selection.bg_fill = dark.get(Role::Accent);
    v.hyperlink_color = dark.get(Role::AccentHover);
    v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, dark.get(Role::Line));
    v.widgets.inactive.weak_bg_fill = dark.get(Role::SurfaceRaised);
    v.widgets.inactive.bg_fill = dark.get(Role::SurfaceRaised);
    v.widgets.inactive.corner_radius = egui::CornerRadius::same(6);
    v.widgets.hovered.weak_bg_fill = dark.get(Role::Hover);
    v.widgets.hovered.corner_radius = egui::CornerRadius::same(6);
    v.widgets.active.weak_bg_fill = dark.get(Role::Accent);
    v.widgets.active.corner_radius = egui::CornerRadius::same(6);
    v.widgets.open.corner_radius = egui::CornerRadius::same(6);
    v.window_corner_radius = egui::CornerRadius::same(12);
    v.menu_corner_radius = egui::CornerRadius::same(8);
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(8.0, 4.0);
    style.spacing.interact_size.y = 24.0;
    for (text_style, font) in [
        (egui::TextStyle::Body, egui::FontId::proportional(12.0)),
        (egui::TextStyle::Button, egui::FontId::proportional(12.0)),
        (egui::TextStyle::Heading, egui::FontId::new(15.0, crate::render::bold_family())),
        (egui::TextStyle::Monospace, egui::FontId::monospace(11.5)),
        (egui::TextStyle::Small, egui::FontId::proportional(10.5)),
    ] {
        style.text_styles.insert(text_style, font);
    }
    let mut light_style = style.clone();
    light_style.visuals = crate::editor::tone::light_visuals(&style.visuals);
    ctx.set_theme(egui::ThemePreference::Dark);
    ctx.set_style_of(egui::Theme::Dark, style);
    ctx.set_style_of(egui::Theme::Light, light_style);
}

#[cfg(test)]
mod interface_scale_tests {
#[test]
    fn accepts_scale_and_defaults_missing_or_invalid_values() {
        assert_eq!(super::interface_scale(Some("1.25")), 1.25);
        for value in [None, Some("bad"), Some("NaN"), Some("inf"), Some("0"), Some("-1"), Some("1e100"), Some("1e-100")] {
            assert_eq!(super::interface_scale(value), 1.0);
        }
    }
}

pub fn native_options(args: &crate::cli::Args) -> eframe::NativeOptions {
    let screenshot = args.path("--screenshot");
    let test_live = crate::marketplace::test_live::request();
    let mut viewport = native_window::viewport(crate::brand::NAME, crate::brand::WINDOW_ICON);
    if let Some(request) = test_live {
        let name = crate::marketplace::template_page::listing_name(&request.root, &request.id).unwrap_or_else(|| request.id.clone());
        viewport = viewport.with_title(format!("Test Live — {name}")).with_inner_size([1360.0, 900.0]);
    }
    if let Some((w, h)) = args.value("--window-size").and_then(|s| s.split_once('x')).and_then(|(w, h)| Some((w.parse::<f32>().ok()?, h.parse::<f32>().ok()?))) {
        viewport = viewport.with_inner_size([w, h]).with_min_inner_size([w, h]).with_max_inner_size([w, h]);
    }
    eframe::NativeOptions {
        viewport,
        persist_window: screenshot.is_none() && test_live.is_none(),
        persistence_path: test_live.map(|_| crate::marketplace::test_live::window_state_path()),
        ..Default::default()
    }
}

pub mod action;
pub mod ai;
pub mod brand;
pub mod cli;
pub mod cloud;
pub mod core;
pub mod dashboard;
pub mod design;
pub mod editor;
pub mod export;
pub mod fullrevenue;
pub mod gate;
pub mod import;
pub mod localization;
pub mod marketplace;
pub mod render;
pub mod run;
pub mod screen;
pub mod setting;
pub mod studio;
pub mod widget;
