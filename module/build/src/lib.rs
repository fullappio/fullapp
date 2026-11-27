//! FullApp: an offline visual builder for Flutter apps.
//! Run with `--screenshot <file.png>` to draw about 120 frames, save the window and quit.


use egui::{Color32, FontData, FontDefinitions, FontFamily};
use std::sync::Arc;

// Installed main (edca4544...) handler 0x100005cb8 defaults a missing/failed
// Double cast to 1.0 at 0x1000065d0. Fresh reads: evidence/palette-view-deep20261111.
use fullapp_platform::native_window::{self, DEFAULT_INTERFACE_SCALE};

/// Original scalar rules shared by the native renderer and generated code.
/// Function/byte provenance remains in mechanics.json and MECHANICS.md.
mod verified {
    // Main 0x100003fd0, Double bits 0x3fd3333333333333 at
    // 0x10000409c..0x1000040a8; accepted only when elapsed > interval.
#[cfg(target_os = "macos")]
    pub const SYNTHETIC_PASTE_INTERVAL: f64 = 0.3;
    pub const RADIANS_PER_DEGREE: f64 = 0.017453292519943295;
    pub const STORYBOARD_ZOOM_MIN: f32 = 0.05;
    pub const STORYBOARD_ARROW_HALF_WIDTH: f32 = 5.4;
    pub const PALETTE_TILE_ASPECT: f32 = 1.15;
}

pub(crate) fn interface_scale(value: Option<&str>) -> f32 {
    // The original method-channel handler casts to Swift Double (64-bit).
    let requested = value.and_then(|v| v.parse::<f64>().ok())
        .unwrap_or(DEFAULT_INTERFACE_SCALE);
    let scale = native_window::interface_scale_update(DEFAULT_INTERFACE_SCALE, requested)
        .unwrap_or(DEFAULT_INTERFACE_SCALE);
    // This finite guard belongs to the egui renderer adapter. The original
    // native closure only compares requested > 0 and requested != current.
    let scale = if scale.is_finite() { scale } else { DEFAULT_INTERFACE_SCALE };
    // egui consumes f32; reject overflow/underflow introduced by that conversion.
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
    // Installed 7.2.41 ModernDarkModeTheme.primaryFontFamily at 0x296acd8
    // returns Inter (PP+0x20538). Both faces are byte-identical to the bundle;
    // see evidence/mission-parity-20261111/fonts.json.
    // Inter ("ui", "storyboard", "storyboard-bold", "bold"), Lucide and the Material icons
    // (Apache-2.0, the icon font the original ships in flutter_assets/fonts), shared with the studios.
    fullapp_ui::register_fonts(&mut fonts);
    fonts.font_data.insert("inter-tight".into(), Arc::new(FontData::from_static(include_bytes!("../../../assets/InterTight-Regular.ttf"))));
    fonts.families.insert(FontFamily::Name("inter-tight".into()), vec!["inter-tight".into()]);
    fonts.font_data.insert("navigation-material".into(), Arc::new(FontData::from_static(crate::render::nav_icons::FONT_BYTES)));
    fonts.families.insert(FontFamily::Name("navigation-material".into()), vec!["navigation-material".into()]);
    fonts.font_data.insert("flutterflow-icons".into(), Arc::new(FontData::from_static(include_bytes!("../../../assets/NewFFIcons.ttf"))));
    fonts.families.insert(FontFamily::Name("flutterflow-icons".into()), vec!["flutterflow-icons".into()]);
    fonts.font_data.insert("legacy-widget-icons".into(), Arc::new(FontData::from_static(include_bytes!("../../../assets/FFIcons.ttf"))));
    fonts.families.insert(FontFamily::Name("legacy-widget-icons".into()), vec!["legacy-widget-icons".into()]);
    fonts.font_data.insert("widget-tree-icons".into(), Arc::new(FontData::from_static(include_bytes!("../../../assets/WidgetTreeIcons.ttf"))));
    fonts.families.insert(FontFamily::Name("widget-tree-icons".into()), vec!["widget-tree-icons".into()]);
    crate::render::widget_icons::register_fonts(&mut fonts);
    crate::editor::property::icon_picker::register_fonts(&mut fonts);
    if studio_fonts {
        crate::studio::window::studio_fonts(&mut fonts);
    }
    ctx.set_fonts(fonts);

    let mut style = (*ctx.style()).clone();
    let v = &mut style.visuals;
    *v = egui::Visuals::dark();
    v.panel_fill = crate::studio::BG;
    v.window_fill = crate::studio::PANEL;
    v.extreme_bg_color = crate::studio::PANEL2;
    v.faint_bg_color = crate::studio::PANEL2;
    v.window_stroke = egui::Stroke::new(1.0, crate::studio::BORDER);
    v.override_text_color = Some(crate::studio::TEXT);
    v.selection.bg_fill = crate::studio::ACCENT;
    v.hyperlink_color = crate::studio::ACCENT_HI;
    v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, crate::studio::BORDER);
    v.widgets.inactive.weak_bg_fill = crate::studio::PANEL2;
    v.widgets.inactive.bg_fill = crate::studio::PANEL2;
    v.widgets.inactive.corner_radius = egui::CornerRadius::same(6);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x2A, 0x2C, 0x33);
    v.widgets.hovered.corner_radius = egui::CornerRadius::same(6);
    v.widgets.active.weak_bg_fill = crate::studio::ACCENT;
    v.widgets.active.corner_radius = egui::CornerRadius::same(6);
    v.widgets.open.corner_radius = egui::CornerRadius::same(6);
    v.window_corner_radius = egui::CornerRadius::same(12);
    v.menu_corner_radius = egui::CornerRadius::same(8);
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(8.0, 4.0);
    style.spacing.interact_size.y = 24.0;
    ctx.set_theme(egui::ThemePreference::Dark);
    ctx.set_style_of(egui::Theme::Dark, style);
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
pub mod core;
pub mod dashboard;
pub mod editor;
pub mod export;
pub mod gate;
pub mod import;
pub mod localization;
pub mod marketplace;
pub mod render;
pub mod repo;
pub mod run;
pub mod setting;
pub mod studio;
pub mod widget;
