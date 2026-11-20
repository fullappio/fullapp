#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod agents;
mod ai;
mod app;
mod generator;
mod gfonts;
mod prompts;
mod icons;
mod images;
mod layout;
mod model;
mod render;
mod storage;
mod style;
mod theme;
mod ui_canvas;
mod ui_home;
mod ui_panels;
mod ui_left;
mod ui_toolbar;
mod ui_agents;
mod ui_theme;
mod ui_explorer;
#[cfg(test)]
mod tests;

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let shot = args
        .iter()
        .position(|a| a == "--screenshot")
        .and_then(|i| args.get(i + 1).cloned());

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Screen Designer")
        .with_inner_size([1440.0, 900.0])
        .with_min_inner_size([900.0, 600.0])
        // like the original: no title bar, the window buttons sit in the left panel
        .with_fullsize_content_view(true)
        .with_titlebar_shown(false)
        .with_title_shown(false)
        // the window buttons are drawn by the left panel at the original's place
        .with_titlebar_buttons_shown(false);
    if shot.is_some() {
        viewport = viewport.with_active(false);
        #[cfg(windows)]
        {
            viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
    }

    let mut options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    if shot.is_some() {
        options.run_and_return = false;
        #[cfg(target_os = "macos")]
        {
            options.event_loop_builder = Some(Box::new(|b| {
                use winit::platform::macos::EventLoopBuilderExtMacOS;
                b.with_activate_ignoring_other_apps(false);
            }));
        }
    }

    eframe::run_native(
        "Screen Designer",
        options,
        Box::new(move |cc| Ok(Box::new(app::App::new(cc, shot.clone())))),
    )
}
