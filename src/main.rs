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
mod actions;
mod online_actions;
mod action_exports;
mod ai_builder;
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
mod extra;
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
mod nav_icons;
mod languages;
mod localization;
mod translation_editor;
mod permission;
mod nav_bar_component;
mod deployment_hash;
mod branch;
mod dev_environment;
mod supabase_backend;
mod service_request;
mod project_setting;
mod project_yaml;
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
use std::path::PathBuf;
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

fn interface_scale(value: Option<&str>) -> f32 {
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
    let args: Vec<String> = std::env::args().collect();
    let scale = args.iter().position(|v| v == "--interface-scale")
        .and_then(|i| args.get(i + 1)).map(String::as_str);
    // Reconstruction UI zoom. The original closure updates interfaceScale and
    // calls positionTrafficLights, so global egui zoom is a design choice.
    setup_style_at(ctx, interface_scale(scale), true);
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
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).is_some_and(|arg| arg == "screens") {
        fullapp_kit::storage::configure_preferences(crate::brand::data_dir().join("studio-preferences.json"));
        match args.as_slice() {
            [_, _, command, project, output, rest @ ..] if command == "export" && rest.len() <= 1 => {
                let language = rest.first().map(String::as_str);
                if let Err(error) = fullapp_screens::export(std::path::Path::new(project), std::path::Path::new(output), language) {
                    eprintln!("Screen export failed: {error}");
                    std::process::exit(1);
                }
            }
            [_, _, help] if help == "--help" || help == "-h" => {
                println!("Usage: fullapp screens export <project.json> <output.zip> [language|all]");
            }
            _ => {
                eprintln!("Usage: fullapp screens export <project.json> <output.zip> [language|all]");
                std::process::exit(2);
            }
        }
        return Ok(());
    }
    // The export has one code style since PLAN_CODE_PROPRE.md phase 6: an older script's `--code-style` is said wrong.
    if args.iter().any(|a| a == "--code-style") {
        eprintln!("--code-style is gone: the export has one code style (standard Flutter)");
        std::process::exit(2);
    }
    // A project read from a file (--project, --base, --layout-dump's): its media are found from it (media::local_path).
    for flag in ["--project", "--base", "--layout-dump"] {
        if let Some(f) = args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)) {
            media::set_project_file(Some(std::path::Path::new(f)));
        }
    }
    // --test-live <id>: a marketplace template run in a FullApp window of its own (the template page starts it).
    let test_live = match test_live::configure(&args) {
        Ok(request) => request,
        Err(error) => { eprintln!("{error}"); std::process::exit(2); }
    };
    // --marketplace-schema learn|check <marketplace-local>: the proto schema the templates are read with, learned from
    // their JSON, or checked against it (crate::marketplace_import::learn).
    if let Some(i) = args.iter().position(|a| a == "--marketplace-schema") {
        if let Err(e) = marketplace_import::learn::cli(&args[i + 1..]) { eprintln!("{e}"); std::process::exit(1); }
        return Ok(());
    }
    // --marketplace-assets <marketplace-local> [--workers N] [--refresh] [--retry-dead]: the media every template uses,
    // fetched into the cache clones read them from (crate::marketplace_import::assets).
    if let Some(i) = args.iter().position(|a| a == "--marketplace-assets") {
        if let Err(e) = marketplace_import::assets::cli(&args[i + 1..]) { eprintln!("{e}"); std::process::exit(1); }
        return Ok(());
    }
    // --marketplace-update [<marketplace-local>] [--workers N] [--rate R] [--refresh] [--no-media] [--json <report>]: the
    // marketplace folder brought up to date from the marketplace (crate::marketplace_import::update); a non-zero status
    // when a check fails.
    if let Some(i) = args.iter().position(|a| a == "--marketplace-update") {
        match marketplace_import::update::cli(&args[i + 1..], dashboard::local_marketplace::catalog_root()) {
            Ok(true) => return Ok(()),
            Ok(false) => std::process::exit(1),
            Err(e) => { eprintln!("{e}"); std::process::exit(2); }
        }
    }
    // --marketplace-parity <marketplace-local> <folder of archives>: the Rust import against archives made otherwise
    // (crate::marketplace_import::parity).
    if let Some(i) = args.iter().position(|a| a == "--marketplace-parity") {
        if let Err(e) = marketplace_import::parity::cli(&args[i + 1..]) { eprintln!("{e}"); std::process::exit(1); }
        return Ok(());
    }
    // --marketplace-bench <folder of zips>: every marketplace template imported as « Clone for Free » does, with its
    // actions left out and the problems panel's errors (crate::marketplace_bench).
    if args.iter().any(|a| a == "--marketplace-bench") {
        if let Err(e) = marketplace_bench::run(&args) { eprintln!("{e}"); std::process::exit(2); }
        return Ok(());
    }
    // --marketplace-compile <folder of zips>: every marketplace template exported and analysed by Dart (and some built
    // for the web), several at a time (crate::marketplace_compile); a non-zero status when any doesn't compile.
    if args.iter().any(|a| a == "--marketplace-compile") {
        match marketplace_compile::run(&args) {
            Ok(true) => return Ok(()),
            Ok(false) => std::process::exit(1),
            Err(e) => { eprintln!("{e}"); std::process::exit(2); }
        }
    }
    // --conformity <folder of zips>: every widget type, property, trigger, action and value source of the templates, and
    // whether FullApp reads, draws, shows and exports it, measured by changing it (crate::conformity).
    if args.iter().any(|a| a == "--conformity") {
        if let Err(e) = conformity::run(&args) { eprintln!("{e}"); std::process::exit(2); }
        return Ok(());
    }
    // Exercise the same compiler and local server used by the native preview.
    if let Some(dir) = args.iter().position(|a| a == "--audit-browser").and_then(|i| args.get(i + 1)) {
        audit_browser::run(std::path::Path::new(dir)).expect("browser validation adapter failed");
        return Ok(());
    }
    if let Some(dir) = args.iter().position(|a| a == "--build-dart-preview").and_then(|i| args.get(i + 1)) {
        let Some(sdk) = args.iter().position(|a| a == "--flutter-sdk").and_then(|i| args.get(i + 1))
            .map(PathBuf::from).or_else(|| crate::localrun::detect_sdks("").first().map(|s| s.path.clone())) else {
            eprintln!("Flutter SDK not found: install Flutter or give it with --flutter-sdk <folder>");
            std::process::exit(1);
        };
        // Read as every project file is (format steps, compact widget trees): a saved project read as raw JSON was
        // missing what its widgets left out, and a damaged file panicked ("Invalid project").
        let project = match args.iter().position(|a| a == "--project").and_then(|i| args.get(i + 1)) {
            Some(f) => match std::fs::read_to_string(f).map_err(|e| e.to_string()).and_then(|text| model::project_from_json(&text)) {
                Ok(p) => p,
                Err(e) => { eprintln!("can't read {f}: {e}"); std::process::exit(1); }
            },
            None => custom::sample_project(),
        };
        if let Err(error) = dart_preview::build(&project, &sdk, std::path::Path::new(dir), &std::sync::atomic::AtomicBool::new(false), &mut |line| println!("{line}")) {
            eprintln!("{error}"); std::process::exit(1);
        }
        return Ok(());
    }
    if let Some(dir) = args.iter().position(|a| a == "--serve-dart-preview").and_then(|i| args.get(i + 1)) {
        let server = match dart_preview::PreviewServer::start(std::path::Path::new(dir)) {
            Ok(server) => server,
            Err(e) => { eprintln!("Cannot serve the preview from {dir}: {e}"); std::process::exit(1); }
        };
        println!("{}", server.url);
        loop { std::thread::sleep(std::time::Duration::from_secs(1)); }
    }
    // --export-yamls <zip> [--project <project.json>]: the archive "Download Project YAMLs" writes.
    if let Some(out) = args.iter().position(|a| a == "--export-yamls").and_then(|i| args.get(i + 1)) {
        let project = match args.iter().position(|a| a == "--project").and_then(|i| args.get(i + 1)) {
            Some(f) => match std::fs::read_to_string(f).map_err(|e| e.to_string()).and_then(|text| model::project_from_json(&text)) {
                Ok(p) => p,
                Err(e) => { eprintln!("can't read {f}: {e}"); std::process::exit(1); }
            },
            None => model::project_from_template("Travel App", "My App"),
        };
        if let Err(e) = std::fs::write(out, project_yaml::zip(&project_yaml::files(&project))) { eprintln!("can't write {out}: {e}"); std::process::exit(1); }
        return Ok(());
    }
    // --local-backend status|install|start|stop: the local Firebase's tools and emulators (crate::local_backend).
    if let Some(i) = args.iter().position(|a| a == "--local-backend") {
        if let Err(e) = local_backend::cli(&args[i + 1..]) { eprintln!("{e}"); std::process::exit(1); }
        return Ok(());
    }
    // --marketplace-pages-bench <folder of template zips> [--assets <cache>] [--json <report>] [--only <id>]: every local
    // marketplace template imported as « Clone for Free » does, and what its pages gave or missed (marketplace_pages_bench).
    if let Some(dir) = args.iter().position(|a| a == "--marketplace-pages-bench").and_then(|i| args.get(i + 1)) {
        let opt = |flag: &str| args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)).map(std::path::PathBuf::from);
        let only = args.iter().position(|a| a == "--only").and_then(|i| args.get(i + 1)).cloned();
        if let Err(e) = marketplace_pages_bench::run(std::path::Path::new(dir), opt("--assets").as_deref(), opt("--json").as_deref(), only.as_deref()) { eprintln!("{e}"); std::process::exit(1); }
        return Ok(());
    }
    // --dump-flutterflow <archive> <page or component>: its imported widget tree, one widget a line.
    if let Some(i) = args.iter().position(|a| a == "--dump-flutterflow") {
        let (Some(path), Some(name)) = (args.get(i + 1), args.get(i + 2)) else { eprintln!("--dump-flutterflow <archive> <name>"); std::process::exit(2) };
        let path = std::path::Path::new(path);
        let (project, _) = ff_import::read_archive(path).and_then(|f| ff_import::project_from_at(&f, Some(path))).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(1) });
        fn dump(n: &model::Node, depth: usize) {
            let p = &n.props;
            println!("{}{:?} {:?} w={:?}:{} h={:?}:{} pad={:?} flex={} cross={:?} main={:?} align={:?} self={:?} fill={:?} text={:?} img={:?} icon={:?}/{} color={:?} visible={} bindings={:?}",
                "  ".repeat(depth), n.kind, n.name, p.width_mode, p.width, p.height_mode, p.height, p.padding, p.flex, p.cross_axis(), p.main_axis(), (p.align().x, p.align().y), p.spec.get("align_self"), p.fill(), p.text(), p.image_path(),
                p.icon(), p.icon_size(), p.color(), p.visible, p.bindings.keys().collect::<Vec<_>>());
            for c in &n.children { dump(c, depth + 1); }
        }
        for page in project.pages.iter().filter(|p| p.name == *name) { println!("page {} bar={:?}", page.name, page.app_bar.as_ref().map(|b| (&b.title, b.toolbar_height))); dump(&page.root, 1); }
        for c in project.components.iter().filter(|c| c.name == *name) { println!("component {}", c.name); dump(&c.root, 1); }
        for (k, v) in project.settings.iter().filter(|(k, _)| k.starts_with(crate::project_setting::theme::PREFIX) || k.starts_with(crate::project_setting::navbar::PREFIX)) { println!("setting {k} = {v}"); }
        return Ok(());
    }
    // --flutterflow-to-project <archive> <project.json>: the archive imported as an editor project file (what opening it
    // in the builder gives), to keep a test project (golden/projects) in step with the importer.
    if let Some(i) = args.iter().position(|a| a == "--flutterflow-to-project") {
        let (Some(archive), Some(out)) = (args.get(i + 1), args.get(i + 2)) else { eprintln!("--flutterflow-to-project <archive> <project.json>"); std::process::exit(2) };
        let archive = std::path::Path::new(archive);
        match ff_import::read_archive(archive).and_then(|f| ff_import::project_from_at(&f, Some(archive))) {
            Ok((mut project, r)) => {
                // Its media in the project's own folder beside it (« <project>.media/ »), named relative to it.
                let out_path = std::path::Path::new(out);
                let base = out_path.parent().filter(|p| !p.as_os_str().is_empty()).map(std::path::Path::to_path_buf).unwrap_or_else(|| std::path::PathBuf::from("."));
                let base = base.canonicalize().unwrap_or(base);
                let media = base.join(out_path.with_extension("media").file_name().unwrap_or_default());
                match ff_import_data::own_media(&mut project, &media, Some(&base)) {
                    Ok(n) if n > 0 => println!("  {n} media files copied into {}", media.display()),
                    Ok(_) => {}
                    Err(e) => eprintln!("  media: {e}"),
                }
                if let Err(e) = std::fs::write(out, model::project_to_json(&project)) { eprintln!("{out}: {e}"); std::process::exit(1); }
                println!("{out}: {} — {} pages, {} components, {} widgets, {} actions ({} left out, {} values unread)", r.app_name, r.pages, r.components, r.widgets, r.actions, r.actions_skipped, r.action_values_unread);
                print_action_audit(&r);
                for note in &r.action_notes { println!("  actions: {note}"); }
                for line in &r.data { println!("  {line}"); }
                if !r.unknown.is_empty() { println!("  kept as labelled boxes: {:?}", r.unknown); }
                for (name, changes) in &r.code_rewrites { println!("  custom code {name}: {}", changes.join(", ")); }
            }
            Err(e) => { eprintln!("{}: {e}", archive.display()); std::process::exit(1); }
        }
        return Ok(());
    }
    // --read-flutterflow <archive>: what a FlutterFlow "Download Project YAMLs" archive holds;
    // --import-flutterflow <archive>...: adds each to the local template marketplace.
    for (flag, save) in [("--read-flutterflow", false), ("--import-flutterflow", true)] {
        if let Some(i) = args.iter().position(|a| a == flag) {
            for path in args[i + 1..].iter().take_while(|a| !a.starts_with("--")) {
                let path = std::path::Path::new(path);
                let result = if save { marketplace::import_flutterflow(path).map(|i| (i.report, i.added)) }
                    else { ff_import::read_archive(path).and_then(|f| ff_import::project_from_at(&f, Some(path))).map(|(_, r)| (r, 0)) };
                match result {
                    Ok((r, added)) => {
                        println!("{}: {} — {} pages, {} components, {} widgets, {} values shown as [name], {} actions ({} left out){}", path.display(), r.app_name, r.pages, r.components, r.widgets, r.placeholders, r.actions, r.actions_skipped,
                            if save { format!(", {added} templates added") } else { String::new() });
                        if !r.unknown.is_empty() { println!("  kept as labelled boxes: {:?}", r.unknown); }
                        if r.action_values_unread > 0 { println!("  {} action values unread", r.action_values_unread); }
                        print_action_audit(&r);
                        for note in &r.action_notes { println!("  actions: {note}"); }
                        for line in &r.data { println!("  {line}"); }
                        for (name, changes) in &r.code_rewrites { println!("  custom code {name}: {}", changes.join(", ")); }
                    }
                    Err(e) => { eprintln!("{}: {e}", path.display()); std::process::exit(1); }
                }
            }
            return Ok(());
        }
    }
    // --vignettes <width>: stdin lines "source.png<TAB>vignette.jpg" made small JPEGs (scripts/parite_settings.py).
    if let Some(width) = args.iter().position(|a| a == "--vignettes").and_then(|i| args.get(i + 1)) {
        if let Err(e) = settings_parity::vignettes(width.parse().unwrap_or(800)) { eprintln!("{e}"); std::process::exit(1); }
        return Ok(());
    }
    if let Some(dir) = args.iter().position(|a| a == "--audit").and_then(|i| args.get(i + 1)) {
        // --settings-parity [--only <motif>]: the Settings states of golden/settings_parity/ (settings_parity.rs).
        if args.iter().any(|a| a == "--settings-parity") {
            let only = args.iter().position(|a| a == "--only").and_then(|i| args.get(i + 1)).map(String::as_str);
            if let Err(e) = settings_parity::run(std::path::Path::new(dir), only) { eprintln!("{e}"); std::process::exit(1); }
            return Ok(());
        }
        audit::run(std::path::Path::new(dir)).expect("visual audit failed");
        return Ok(());
    }
    let screenshot = args.iter().position(|a| a == "--screenshot").and_then(|i| args.get(i + 1)).map(PathBuf::from);
    // --mcp-server <folder>: the fullapp MCP server the coding agents edit the project with (stdio).
    if let Some(d) = args.iter().position(|a| a == "--mcp-server").and_then(|i| args.get(i + 1)) {
        mcp::serve(std::path::Path::new(d));
        return Ok(());
    }
    // --check-project <project.json>: what the AI agent runs to check the builder project it edited.
    if let Some(f) = args.iter().position(|a| a == "--check-project").and_then(|i| args.get(i + 1)) {
        let (ok, report) = ai_builder::check_report(std::path::Path::new(f));
        println!("{report}");
        if !ok { std::process::exit(1); }
        return Ok(());
    }
    // --check-custom-code <project.json | --custom-sample> <work folder>: the custom code checked by Dart's analyzer
    // (crate::code_check) in that folder, kept from one run to the next; prints the errors and the time (measures of
    // PLAN_CODE_PROPRE.md, phase 3). --force: even when nothing changed.
    if let Some(i) = args.iter().position(|a| a == "--check-custom-code") {
        let (Some(what), Some(dir)) = (args.get(i + 1), args.get(i + 2)) else { eprintln!("usage: --check-custom-code <project.json|--custom-sample> <work folder> [--force]"); std::process::exit(2) };
        let p = if what == "--custom-sample" { custom::sample_project() } else {
            match std::fs::read_to_string(what).map_err(|e| e.to_string()).and_then(|t| model::project_from_json(&t)) {
                Ok(p) => p,
                Err(e) => { eprintln!("can't read {what}: {e}"); std::process::exit(1); }
            }
        };
        let sdk = code_check::sdk(None);
        let began = std::time::Instant::now();
        let outcome = code_check::check(&p, sdk.as_deref(), std::path::Path::new(dir), &std::sync::atomic::AtomicBool::new(false), args.iter().any(|a| a == "--force"));
        let seconds = began.elapsed().as_secs_f32();
        match outcome {
            code_check::Outcome::Checked { errors, skipped } => {
                for e in &errors { println!("{}", e.describe()); }
                println!("{} error(s) in {seconds:.1} s{}", errors.len(), if skipped { " (unchanged since the last check: not run again)" } else { "" });
                if !errors.is_empty() { std::process::exit(1); }
            }
            code_check::Outcome::NoSdk => { println!("{}", code_check::NO_SDK_NOTE); std::process::exit(1); }
            code_check::Outcome::Cancelled => std::process::exit(1),
            code_check::Outcome::Failed(e) => { eprintln!("the check failed: {e}"); std::process::exit(1); }
        }
        return Ok(());
    }
    // --check-dart <file or folder>: the agent's Dart pages (fullapp/dsl/) read against the project.json next to
    // them, and the diagnostics of the project they make; nothing written. --apply-dart: the same, then written into
    // project.json, where FullApp picks it up (dsl::workspace::check).
    for (flag, apply) in [("--check-dart", false), ("--apply-dart", true)] {
        if let Some(f) = args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)) {
            let (ok, report) = dsl::workspace::check(std::path::Path::new(f), apply);
            println!("{report}");
            if !ok { std::process::exit(1); }
            return Ok(());
        }
    }
    // --prepare-agent <folder> --project <file.json> [--request <text>]: a new folder prepared exactly as an AI Builder
    // turn prepares it (ai_builder::prepare_turn: the code, fullapp/project.json, known-issues.txt, fullapp/dsl/,
    // AGENTS.md / CLAUDE.md, the agents' settings), for the T7 bench (golden/agent_bench/). Prints JSON: the folder,
    // the message the turn sends for --request (ai_builder::turn_prompt), Claude Code's MCP config, this program.
    // --collect-agent <folder> --base <file.json> [--out <file.json>]: the project the agent left there, read as the
    // builder reads it after a turn (load_agent_project_checked, then merge_agent onto the base as apply_pending
    // does), with its diagnostics (check_report) and what changed (project_diff); --out saves it (format 2).
    let value = |flag: &str| args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)).cloned();
    let read_project = |flag: &str| -> model::Project {
        let Some(f) = value(flag) else { eprintln!("{flag} <file.json> is missing"); std::process::exit(2) };
        match std::fs::read_to_string(&f).map_err(|e| e.to_string()).and_then(|t| model::project_from_json(&t)) {
            Ok(p) => p,
            Err(e) => { eprintln!("can't read {f}: {e}"); std::process::exit(1) }
        }
    };
    // --layout-dump <project.json> <page> --device <name> [--out <file>]: every widget's boxes as the exact canvas
    // lays the page out, in dp, for T6 (crate::layout::dump; docs/phase5/conception_mise_en_page.md § 3.10).
    if let Some(i) = args.iter().position(|a| a == "--layout-dump") {
        let (Some(file), Some(page)) = (args.get(i + 1), args.get(i + 2)) else {
            eprintln!("--layout-dump <project.json> <page> --device <name> [--out <file>]");
            std::process::exit(2)
        };
        let device = value("--device").unwrap_or_else(|| screen::DEVICES[0].name.to_string());
        let project = match std::fs::read_to_string(file).map_err(|e| e.to_string()).and_then(|t| model::project_from_json(&t)) {
            Ok(p) => p,
            Err(e) => { eprintln!("can't read {file}: {e}"); std::process::exit(1) }
        };
        match layout::dump::page(&project, page, &device) {
            Ok(rows) => {
                let text = layout::dump::to_json(&rows);
                match value("--out") {
                    Some(out) => std::fs::write(&out, text).unwrap_or_else(|e| { eprintln!("can't write {out}: {e}"); std::process::exit(1) }),
                    None => println!("{text}"),
                }
            }
            Err(e) => { eprintln!("{e}"); std::process::exit(1) }
        }
        return Ok(());
    }
    if let Some(d) = value("--prepare-agent") {
        let p = read_project("--project");
        let dir = std::path::Path::new(&d);
        if dir.read_dir().is_ok_and(|mut e| e.next().is_some()) {
            eprintln!("{d} isn't empty: prepare a new folder");
            std::process::exit(1);
        }
        let dir = std::fs::create_dir_all(dir).and_then(|_| std::fs::canonicalize(dir)).unwrap_or_else(|e| { eprintln!("{d}: {e}"); std::process::exit(1) });
        let flutter = ai_builder::detected_flutter();
        let prepared = ai_builder::prepare_turn(&dir, &p, flutter.as_ref().map(|(r, v)| (r.as_path(), v.as_str()))).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(1) });
        // As the turn does before the agent starts: the person's custom code errors are known ones.
        ai_builder::note_custom_code_errors(&dir, &p);
        let prompt = value("--request").map(|r| ai_builder::turn_prompt(&p, &r, "edit", ai_builder::export_note(&prepared.export).as_deref()).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(1) }));
        let exe = std::env::current_exe().unwrap_or_default();
        println!("{}", serde_json::to_string_pretty(&serde_json::json!({
            "dir": dir.display().to_string(),
            "prompt": prompt,
            "mcp_config": mcp::claude_config(&exe, &dir),
            "exe": exe.display().to_string(),
            "flutter": flutter.as_ref().map(|(r, v)| format!("{} ({v})", r.display())),
            "export": match &prepared.export { Ok(e) => format!("ok: {} files", e.files), Err(e) => format!("failed: {e}") },
            "written": prepared.written,
        })).unwrap_or_default());
        return Ok(());
    }
    if let Some(d) = value("--collect-agent") {
        let base = read_project("--base");
        let file = std::path::Path::new(&d).join(ai_builder::PROJECT_FILE);
        let text = std::fs::read_to_string(&file).unwrap_or_else(|e| { eprintln!("{}: {e}", file.display()); std::process::exit(1) });
        let (incoming, unknown) = ai_builder::load_agent_project_checked(&text, &base).unwrap_or_else(|e| {
            println!("{}", serde_json::json!({ "loaded": false, "error": e }));
            std::process::exit(1)
        });
        let (p, _) = ai_builder::merge_agent(Some(&base), &base, &incoming).unwrap_or((incoming, false));
        let (ok, report) = ai_builder::check_report(&file);
        if let Some(out) = value("--out") {
            if let Err(e) = std::fs::write(&out, model::project_to_json(&p)) { eprintln!("{out}: {e}"); std::process::exit(1) }
        }
        println!("{}", serde_json::to_string_pretty(&serde_json::json!({
            "loaded": true,
            "changed": p != base,
            "diff": if p == base { String::new() } else { ai_builder::project_diff(&base, &p) },
            "unknown_fields": unknown,
            "check_ok": ok,
            "check": report,
        })).unwrap_or_default());
        return Ok(());
    }
    // --export <folder>: write the sample project's Flutter code and quit (no window).
    // --generate <folder>: only what the code generator writes (codegen::all_files), without the export's checks,
    // media or platform files, so a project with errors still shows its code (golden/export.sh, gate T5).
    let generate = args.iter().position(|a| a == "--generate").and_then(|i| args.get(i + 1));
    if let Some(dir) = args.iter().position(|a| a == "--export").and_then(|i| args.get(i + 1)).or(generate) {
        // --project <file.json>: export a saved project instead of the sample; a file that can't be read is an error,
        // not the sample in its place
        let saved = match args.iter().position(|a| a == "--project").and_then(|i| args.get(i + 1)) {
            Some(f) => match std::fs::read_to_string(f).map_err(|e| e.to_string()).and_then(|t| model::project_from_json(&t)) {
                Ok(p) => Some(p),
                Err(e) => { eprintln!("can't read {f}: {e}"); std::process::exit(1); }
            },
            None => None,
        };
        // --flutterflow <archive>: a FlutterFlow "Download Project YAMLs" archive, imported.
        let imported = args.iter().position(|a| a == "--flutterflow").and_then(|i| args.get(i + 1)).and_then(|f| {
            let path = std::path::Path::new(f);
            // A template of the local marketplace: imported as Clone for Free and Test Live do (its cached media).
            let template = path.parent().and_then(|p| p.parent()).is_some_and(|root| root.join("catalog.json").is_file());
            let imported = if template { let root = path.parent().and_then(|p| p.parent()).unwrap_or(path); let id = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default(); dashboard::local_marketplace::import(root, &id) } else { ff_import::read_archive(path).and_then(|files| ff_import::project_from_at(&files, Some(path))) };
            imported.map(|(p, _)| p).map_err(|e| eprintln!("{e}")).ok()
        });
        let saved = saved.or(imported);
        let p = if let Some(p) = saved { p } else if args.iter().any(|a| a == "--custom-sample") { custom::sample_project() } else if args.iter().any(|a| a == "--all") { codegen::kitchen_sink() } else { model::project_from_template("Travel App", "My App") };
        if generate.is_some() {
            let files = codegen::all_files(&p);
            for f in &files {
                let path = std::path::Path::new(dir).join(&f.path);
                let written = path.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|_| std::fs::write(&path, &f.text));
                if let Err(e) = written { eprintln!("can't write {}: {e}", path.display()); std::process::exit(1); }
            }
            println!("generated {} files in {dir}", files.len());
            return Ok(());
        }
        match codegen::export_report(&p, std::path::Path::new(dir)) {
            Ok((n, kept)) => {
                println!("wrote {n} files to {dir}");
                // Generated files changed by hand are errors (kept, never overwritten); other kept files are notices.
                let errors = codegen::hand_edit_errors(&kept);
                for file in kept.iter().filter(|f| !codegen::is_generated_code(f)) { eprintln!("kept your changes in {file}"); }
                if !errors.is_empty() {
                    for e in &errors { eprintln!("error: {e}"); }
                    std::process::exit(1);
                }
            }
            Err(e) => { eprintln!("export failed: {e}"); std::process::exit(1); }
        }
        return Ok(());
    }
    // --window-size WxH: the inner size to draw at (for comparing with the original's captures).
    let mut viewport = native_window::viewport();
    if let Some(request) = test_live {
        let name = crate::dashboard::local_marketplace::listing_name(&request.root, &request.id).unwrap_or_else(|| request.id.clone());
        viewport = viewport.with_title(format!("Test Live — {name}")).with_inner_size([1360.0, 900.0]);
    }
    if let Some((w, h)) = args.iter().position(|a| a == "--window-size").and_then(|i| args.get(i + 1))
        .and_then(|s| s.split_once('x')).and_then(|(w, h)| Some((w.parse::<f32>().ok()?, h.parse::<f32>().ok()?))) {
        viewport = viewport.with_inner_size([w, h]).with_min_inner_size([w, h]).with_max_inner_size([w, h]);
    }
    let options = eframe::NativeOptions {
        viewport,
        persist_window: screenshot.is_none() && test_live.is_none(),
        // A Test Live window keeps its state apart: it would otherwise overwrite the main window's.
        persistence_path: test_live.map(|_| test_live::window_state_path()),
        ..Default::default()
    };
    eframe::run_native(brand::APP_ID, options, Box::new(move |cc| Ok(Box::new(app::FlowApp::new(cc, screenshot, args.iter().any(|a| a == "--preview"))))))
}

/// The import's action audit, after its line: the actions read in each kind of flow and of each action, then those left
/// out with the reason said (`ff_import_actions::Outcome`). A flow this build doesn't model, an action kind it doesn't
/// have or a widget the import didn't keep shows here by name and count, so none is dropped silently.
fn print_action_audit(r: &ff_import::Report) {
    fn counts(m: &std::collections::BTreeMap<String, usize>) -> String {
        let mut rows: Vec<(&String, usize)> = m.iter().map(|(k, n)| (k, *n)).collect();
        rows.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
        rows.iter().map(|(k, n)| format!("{k} {n}")).collect::<Vec<_>>().join(", ")
    }
    if !r.action_triggers.is_empty() { println!("  actions by trigger: {}", counts(&r.action_triggers)); }
    if !r.action_kinds.is_empty() { println!("  actions by type: {}", counts(&r.action_kinds)); }
    for (why, n) in &r.action_skips { println!("  actions left out by reason: {n} — {why}"); }
}
