//! FullApp: an offline visual builder for Flutter apps.
//! Run with `--screenshot <file.png>` to draw about 120 frames, save the window and quit.

pub mod brand;
pub mod shortcuts;
pub mod common_props;
pub mod status_rules;
pub mod code_expr;
pub mod code_check;
pub mod project_yaml_read;
pub mod light_editor;
pub mod shader_canvas;
pub mod pdf_page;
pub mod audit;
pub mod panel_parity;
pub mod settings_parity;
pub mod app_details;
pub mod app_bar_title;
pub mod text_panel;
pub mod form_kit;
pub mod form_validation;
pub mod page_tabs;
pub mod app_bar;
pub mod setting_control;
pub mod payments;
pub mod payments_page;
pub mod dynamic_links_page;
pub mod collab_page;
pub mod firebase_export;
pub mod local_backend;
pub mod ff_import_query_lists;
pub mod ff_import_values;
pub mod firebase_page;
pub mod languages_page;
pub mod platforms_page;
pub mod integrations;
pub mod supabase_page;
pub mod sqlite_page;
pub mod github_page;
pub mod algolia_page;
pub mod analytics_page;
pub mod maps_page;
pub mod admob_page;
pub mod mux_page;
pub mod onesignal_page;
pub mod permissions_page;
pub mod dependencies_page;
pub mod environments_page;
pub mod best_practices_page;
pub mod bottom_bar;
pub mod best_practices_rules;
pub mod dependencies_model;
pub mod dependencies_dialogs;
pub mod app_assets;
pub mod nav_bar_settings;
pub mod walkthroughs;
pub mod audit_browser;
pub mod variable_icons;
pub mod actions;
pub mod online_actions;
pub mod action_exports;
pub mod ai_builder;
pub mod cli;
pub mod ai_tool_groups;
pub mod home_ai;
pub mod home_ai_progress;
pub mod dashboard;
pub mod desktop_theme;
pub mod agent_window;
pub mod mcp;
pub mod app;
pub mod canvas;
pub mod bindings;
pub mod variable_sources;
pub mod codegen;
pub mod dialogs;
pub mod left;
pub mod page_overview;
pub mod page_capture;
pub mod design_import;
pub mod palette_view;
pub mod palette_search;
pub mod palette;
pub mod palette_templates;
pub mod page_elements;
pub mod localrun;
pub mod model;
pub mod storage;
pub mod dsl;
pub mod shaders;
pub mod icon_picker;
pub mod fa_renamed;
pub mod widget_specs;
pub mod rive_file;
pub mod rive_paint;
pub mod lottie;
pub mod video;
pub mod gen_cache;
pub mod widget_templates;
pub mod marketplace;
pub mod ff_import;
pub mod marketplace_pages_bench;
pub mod ff_import_actions;
pub mod ff_import_data;
pub mod marketplace_bench;
pub mod marketplace_import;
pub mod marketplace_compile;
pub mod conformity;
pub mod panel_dump;
pub mod custom_classes;
pub mod document_names;
pub mod widget_icons;
pub mod render;
pub mod responsive;
pub mod media;
pub mod right;
pub mod page_panel;
pub mod inspector;
pub mod animations_ui;
pub mod custom_editor;
pub mod render_check;
pub mod canvas_t6;
pub mod pages_bench;
pub mod yaml_edit;
pub mod refactor;
pub mod inspector_export;
pub mod schema;
pub mod screen;
pub mod opacity;
pub mod settings;
pub mod settings_nav;
pub mod skills;
pub mod settings_visual;
pub mod nav_icons;
pub mod languages;
pub mod localization;
pub mod translation_editor;
pub mod permission;
pub mod nav_bar_component;
pub mod deployment_hash;
pub mod branch;
pub mod dev_environment;
pub mod supabase_backend;
pub mod service_request;
pub mod project_setting;
pub mod project_yaml;
pub mod platform_settings;
pub mod storyboard;
pub mod workspace;
pub mod column_props;
pub mod layout_props;
pub mod column_tabs;
pub mod values;
pub mod diagnostics;
pub mod commands;
pub mod edit;
pub mod editor;
pub mod dart;
pub mod widgets;
pub mod window;
pub mod repo;
// Phase 5 layout engine (docs/phase5/conception_mise_en_page.md): the canvas (step 8). Some of Flutter's API it ports is
// not used yet.
#[allow(dead_code, unused_imports)]
pub mod layout;
pub mod panel_fingerprint;
#[cfg(test)]
mod canvas_sweep;
#[cfg(test)]
mod preview_sweep;
pub mod preview;
#[cfg(test)]
mod baseline;
pub mod theme;
pub mod theme_presets;
pub mod text_engine;
pub mod theme_widgets;
pub mod file_dialog;
pub mod platform_scaffold;
pub mod platform_scaffold_files;
pub mod test_pilot;
pub mod test_live;
#[cfg(test)]
mod fuzz_tests;
#[cfg(test)]
mod panel_monkey_tests;
#[cfg(test)]
mod edit_tests;
pub mod versions;
pub mod sources;
pub mod custom;
pub mod file_editor;
pub mod dart_preview;
pub mod app_settings_pages;
pub mod auth_page;
pub mod push_page;
pub mod live_activities;
pub mod mobile_deployment;
pub mod web_deployment;
pub mod library_page;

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
    fonts.font_data.insert("navigation-material".into(), Arc::new(FontData::from_static(nav_icons::FONT_BYTES)));
    fonts.families.insert(FontFamily::Name("navigation-material".into()), vec!["navigation-material".into()]);
    fonts.font_data.insert("flutterflow-icons".into(), Arc::new(FontData::from_static(include_bytes!("../../../assets/NewFFIcons.ttf"))));
    fonts.families.insert(FontFamily::Name("flutterflow-icons".into()), vec!["flutterflow-icons".into()]);
    fonts.font_data.insert("legacy-widget-icons".into(), Arc::new(FontData::from_static(include_bytes!("../../../assets/FFIcons.ttf"))));
    fonts.families.insert(FontFamily::Name("legacy-widget-icons".into()), vec!["legacy-widget-icons".into()]);
    fonts.font_data.insert("widget-tree-icons".into(), Arc::new(FontData::from_static(include_bytes!("../../../assets/WidgetTreeIcons.ttf"))));
    fonts.families.insert(FontFamily::Name("widget-tree-icons".into()), vec!["widget-tree-icons".into()]);
    widget_icons::register_fonts(&mut fonts);
    icon_picker::register_fonts(&mut fonts);
    if studio_fonts {
        crate::window::studio_fonts(&mut fonts);
    }
    ctx.set_fonts(fonts);

    let mut style = (*ctx.style()).clone();
    let v = &mut style.visuals;
    *v = egui::Visuals::dark();
    v.panel_fill = app::BG;
    v.window_fill = app::PANEL;
    v.extreme_bg_color = app::PANEL2;
    v.faint_bg_color = app::PANEL2;
    v.window_stroke = egui::Stroke::new(1.0, app::BORDER);
    v.override_text_color = Some(app::TEXT);
    v.selection.bg_fill = app::ACCENT;
    v.hyperlink_color = app::ACCENT_HI;
    v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, app::BORDER);
    v.widgets.inactive.weak_bg_fill = app::PANEL2;
    v.widgets.inactive.bg_fill = app::PANEL2;
    v.widgets.inactive.corner_radius = egui::CornerRadius::same(6);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x2A, 0x2C, 0x33);
    v.widgets.hovered.corner_radius = egui::CornerRadius::same(6);
    v.widgets.active.weak_bg_fill = app::ACCENT;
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

pub fn native_options(args: &cli::Args) -> eframe::NativeOptions {
    let screenshot = args.path("--screenshot");
    let test_live = test_live::request();
    let mut viewport = native_window::viewport(brand::NAME, brand::WINDOW_ICON);
    if let Some(request) = test_live {
        let name = crate::dashboard::local_marketplace::listing_name(&request.root, &request.id).unwrap_or_else(|| request.id.clone());
        viewport = viewport.with_title(format!("Test Live — {name}")).with_inner_size([1360.0, 900.0]);
    }
    if let Some((w, h)) = args.value("--window-size").and_then(|s| s.split_once('x')).and_then(|(w, h)| Some((w.parse::<f32>().ok()?, h.parse::<f32>().ok()?))) {
        viewport = viewport.with_inner_size([w, h]).with_min_inner_size([w, h]).with_max_inner_size([w, h]);
    }
    eframe::NativeOptions {
        viewport,
        persist_window: screenshot.is_none() && test_live.is_none(),
        persistence_path: test_live.map(|_| test_live::window_state_path()),
        ..Default::default()
    }
}
