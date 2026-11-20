fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).is_some_and(|s| s == "--help" || s == "-h") {
        println!(
            "AppScreen — native screenshot studio\n\nUsage: appscreen [export <project.json> <output.zip> [language|all]]\n\nWithout arguments, opens the native egui editor. Export does not require a display."
        );
        return Ok(());
    }
    if args.get(1).is_some_and(|s| s == "--version" || s == "-V") {
        println!("AppScreen {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    anyhow::ensure!(
        args.len() == 1 || args[1] == "export",
        "Unknown command. Use --help for usage."
    );
    if args.get(1).is_some_and(|s| s == "export") {
        anyhow::ensure!(
            (4..=5).contains(&args.len()),
            "Usage: appscreen export <project.json> <output.zip> [language|all]"
        );
        let mut projects = appscreen::storage::import_projects(std::path::Path::new(&args[2]))?;
        let project = projects.remove(0);
        let language = args.get(4).map(String::as_str).filter(|s| *s != "all");
        appscreen::render::export_zip(&project, std::path::Path::new(&args[3]), language, |_| {})?;
        return Ok(());
    }
    let icon = image::load_from_memory(include_bytes!("../assets/app-icon.png"))?.into_rgba8();
    let icon = eframe::egui::IconData {
        width: icon.width(),
        height: icon.height(),
        rgba: icon.into_raw(),
    };
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([900.0, 600.0])
            .with_icon(icon),
        ..Default::default()
    };
    eframe::run_native(
        "AppScreen",
        options,
        Box::new(|cc| Ok(Box::new(appscreen::app::Studio::new(cc)))),
    )
    .map_err(|e| anyhow::anyhow!("{e}"))
}
