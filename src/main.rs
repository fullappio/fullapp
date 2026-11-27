//! FullApp: an offline visual builder for Flutter apps.
//! Run with `--screenshot <file.png>` to draw about 120 frames, save the window and quit.

mod brand;
mod shortcuts;
mod common_props;
mod status_rules;
mod code_expr;
mod code_check;
mod project_yaml_read;
mod light_editor;
mod shader_canvas;
mod pdf_page;
mod audit;
mod panel_parity;
mod settings_parity;
mod app_details;
mod app_bar_title;
mod text_panel;
mod form_kit;
mod form_validation;
mod page_tabs;
mod app_bar;
mod setup_kit;
mod payments;
mod payments_page;
mod dynamic_links_page;
mod collab_page;
mod firebase_export;
mod local_backend;
mod ff_import_query_lists;
mod ff_import_values;
mod firebase_page;
mod languages_page;
mod platforms_page;
mod integrations;
mod supabase_page;
mod sqlite_page;
mod github_page;
mod algolia_page;
mod analytics_page;
mod maps_page;
mod admob_page;
mod mux_page;
mod onesignal_page;
mod permissions_page;
mod dependencies_page;
mod environments_page;
mod best_practices_page;
mod backdrop;
mod bottom_bar;
mod best_practices_rules;
mod dependencies_model;
mod dependencies_dialogs;
mod app_assets;
mod nav_bar_settings;
mod walkthroughs;
mod general_controls;
mod audit_browser;
mod variable_icons;
mod integration_pages;
mod provider_pages;
mod actions;
mod online_actions;
mod action_exports;
mod ai_builder;
mod cli;
mod ai_tool_groups;
mod home_ai;
mod home_ai_progress;
mod dashboard;
mod desktop_theme;
mod agent_window;
mod mcp;
mod app;
mod shell;
mod canvas;
mod bindings;
mod variable_sources;
mod codegen;
mod dialogs;
mod left;
mod page_overview;
mod page_capture;
mod design_import;
mod palette_view;
mod palette_search;
mod palette;
mod palette_templates;
mod page_elements;
mod localrun;
mod model;
mod storage;
mod dsl;
mod shaders;
mod settings_header;
mod settings_ui;
mod icon_picker;
mod fa_renamed;
mod widget_specs;
mod rive_file;
mod rive_paint;
mod lottie;
mod video;
mod gen_cache;
mod widget_templates;
mod marketplace;
mod ff_import;
mod marketplace_pages_bench;
mod ff_import_actions;
mod ff_import_data;
mod marketplace_bench;
mod marketplace_import;
mod marketplace_compile;
mod conformity;
mod panel_dump;
mod custom_classes;
mod document_names;
mod widget_icons;
mod render;
mod responsive;
mod media;
mod right;
mod page_panel;
mod inspector;
mod animations_ui;
mod custom_editor;
mod render_check;
mod canvas_t6;
mod pages_bench;
mod yaml_edit;
mod refactor;
mod inspector_export;
mod schema;
mod screen;
mod opacity;
mod settings;
mod settings_nav;
mod skills;
mod settings_visual;
mod general_settings;
mod nav_icons;
mod languages;
mod localization;
mod translation_editor;
mod project_settings;
mod project_yaml;
mod setup_pages;
mod deployment_pages;
mod platform_settings;
mod storyboard;
mod workspace;
mod native_window;
mod sound;
mod color_sampler;
mod column_props;
mod layout_props;
mod column_tabs;
#[cfg(target_os = "macos")]
mod clipboard;
mod values;
mod diagnostics;
mod commands;
mod edit;
mod editor;
mod dart;
mod widgets;
// Phase 5 layout engine (docs/phase5/conception_mise_en_page.md): the canvas (step 8). Some of Flutter's API it ports is
// not used yet.
#[allow(dead_code, unused_imports)]
mod layout;
mod panel_fingerprint;
#[cfg(test)]
mod canvas_sweep;
#[cfg(test)]
mod preview_sweep;
mod preview;
#[cfg(test)]
mod baseline;
mod theme;
mod theme_presets;
mod text_engine;
mod theme_widgets;
mod file_dialog;
mod open_with;
mod platform_scaffold;
mod platform_scaffold_files;
mod test_pilot;
mod test_live;
#[cfg(test)]
mod fuzz_tests;
#[cfg(test)]
mod panel_monkey_tests;
#[cfg(test)]
mod edit_tests;
mod versions;
mod sources;
mod custom;
mod file_editor;
mod dart_preview;
mod app_settings_pages;
mod auth_page;
mod push_page;
mod live_activities;
mod mobile_deployment;
mod web_deployment;
mod library_page;

use egui::{Color32, FontData, FontDefinitions, FontFamily};
use std::sync::Arc;

// Installed main (edca4544...) handler 0x100005cb8 defaults a missing/failed
// Double cast to 1.0 at 0x1000065d0. Fresh reads: evidence/palette-view-deep20261111.
use native_window::DEFAULT_INTERFACE_SCALE;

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
    fullapp_kit::ui::register_fonts(&mut fonts);
    fonts.font_data.insert("inter-tight".into(), Arc::new(FontData::from_static(include_bytes!("../assets/InterTight-Regular.ttf"))));
    fonts.families.insert(FontFamily::Name("inter-tight".into()), vec!["inter-tight".into()]);
    fonts.font_data.insert("navigation-material".into(), Arc::new(FontData::from_static(nav_icons::FONT_BYTES)));
    fonts.families.insert(FontFamily::Name("navigation-material".into()), vec!["navigation-material".into()]);
    fonts.font_data.insert("flutterflow-icons".into(), Arc::new(FontData::from_static(include_bytes!("../assets/NewFFIcons.ttf"))));
    fonts.families.insert(FontFamily::Name("flutterflow-icons".into()), vec!["flutterflow-icons".into()]);
    fonts.font_data.insert("legacy-widget-icons".into(), Arc::new(FontData::from_static(include_bytes!("../assets/FFIcons.ttf"))));
    fonts.families.insert(FontFamily::Name("legacy-widget-icons".into()), vec!["legacy-widget-icons".into()]);
    fonts.font_data.insert("widget-tree-icons".into(), Arc::new(FontData::from_static(include_bytes!("../assets/WidgetTreeIcons.ttf"))));
    fonts.families.insert(FontFamily::Name("widget-tree-icons".into()), vec!["widget-tree-icons".into()]);
    widget_icons::register_fonts(&mut fonts);
    icon_picker::register_fonts(&mut fonts);
    if studio_fonts {
        fullapp_design::register_fonts(&mut fonts);
        fullapp_screens::register_fonts(&mut fonts);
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

fn main() -> eframe::Result<()> {
    let args = cli::Args::from_env();
    if let Some(code) = cli::dispatch(&args) {
        if code != 0 {
            std::process::exit(code);
        }
        return Ok(());
    }
    let screenshot = args.path("--screenshot");
    let test_live = test_live::request();
    let mut viewport = native_window::viewport();
    if let Some(request) = test_live {
        let name = crate::dashboard::local_marketplace::listing_name(&request.root, &request.id).unwrap_or_else(|| request.id.clone());
        viewport = viewport.with_title(format!("Test Live — {name}")).with_inner_size([1360.0, 900.0]);
    }
    if let Some((w, h)) = args.value("--window-size").and_then(|s| s.split_once('x')).and_then(|(w, h)| Some((w.parse::<f32>().ok()?, h.parse::<f32>().ok()?))) {
        viewport = viewport.with_inner_size([w, h]).with_min_inner_size([w, h]).with_max_inner_size([w, h]);
    }
    let options = eframe::NativeOptions {
        viewport,
        persist_window: screenshot.is_none() && test_live.is_none(),
        persistence_path: test_live.map(|_| test_live::window_state_path()),
        ..Default::default()
    };
    let preview = args.has("--preview");
    eframe::run_native(brand::APP_ID, options, Box::new(move |cc| Ok(Box::new(app::FlowApp::new(cc, screenshot, preview, &args)))))
}
