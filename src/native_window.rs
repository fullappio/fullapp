//! Native-window rules from main executable 0x100009f10 and 0x100006f64.
//! The optional unified title bar adapts these rules to eframe (see MECHANICS.md).

// Original main handler 0x100005c78, missing/failed Double cast at
// 0x100006590; the scale closure at 0x100007194 ignores non-positive values.
pub const DEFAULT_INTERFACE_SCALE: f64 = f64::from_bits(0x3ff0000000000000);

/// Original scale application closure 0x100007194. A rejected request leaves
/// the previous native scale intact; only the method handler's failed Double
/// cast supplies the 1.0 default. Renderer-specific finite checks live in main.
pub fn interface_scale_update(current: f64, requested: f64) -> Option<f64> {
    (requested > 0.0 && requested != current).then_some(requested)
}
// Original detached-window setup 0x100008b3c, fallback at 0x100008c68.
// Share this recovered value with both native header adapters.
#[cfg(any(target_os = "macos", test))]
pub const DEFAULT_HEADER_HEIGHT: f64 = f64::from_bits(0x4048000000000000);

/// Main startup 0x1000047e8, setFrame:display: at 0x100004928.
/// Width/height Double bits are 0x4096800000000000 / 0x408c200000000000.
pub const DEFAULT_WINDOW_SIZE: [f32; 2] = [
    f64::from_bits(0x4096800000000000) as f32,
    f64::from_bits(0x408c200000000000) as f32,
];

/// Installed App 0x2d87f2c loads Size at PP+0x34d10, then sends
/// setWindowMinimumSize via flutter/windowsize. Native plugin 0x1758
/// calls NSWindow.setMinSize: at 0x1b38: these are frame points, unscaled.
pub const MIN_WINDOW_SIZE: [f64; 2] = [
    1000.0,
    f64::from_bits(0x4084d55555555555), // 666.6666666666666
];

pub fn viewport() -> egui::ViewportBuilder {
    let viewport = egui::ViewportBuilder::default()
        .with_inner_size(DEFAULT_WINDOW_SIZE)
        .with_title(crate::brand::NAME)
        // the name the taskbar groups the window under (Linux: the .desktop file's StartupWMClass)
        .with_app_id("fullapp");
    // macOS receives the exact frame constraint in update(). An inner-size
    // constraint would add native title-bar height when unified chrome is off.
    // The taskbar's icon on Linux and Windows (on a Mac, the Dock's follows the appearance: desktop_theme).
    #[cfg(not(target_os = "macos"))]
    let viewport = viewport.with_icon(std::sync::Arc::new(eframe::icon_data::from_png_bytes(crate::brand::WINDOW_ICON).unwrap_or_default()));
    #[cfg(not(target_os = "macos"))]
    let viewport = viewport.with_min_inner_size([
        MIN_WINDOW_SIZE[0] as f32, MIN_WINDOW_SIZE[1] as f32,
    ]);
    // Startup 0x100005568..0x1000055b4 enables unified chrome outside
    // the auth pages. This reconstruction starts directly in the workspace.
    #[cfg(target_os = "macos")]
    let viewport = viewport.with_title_shown(false)
        .with_titlebar_shown(false)
        .with_fullsize_content_view(true);
    viewport
}

#[cfg(target_os = "macos")]
fn enabled(ctx: &egui::Context) -> bool {
    ctx.data_mut(|data| *data.get_temp_mut_or_insert_with(
        egui::Id::new("unified_title_bar"),
        || true,
    ))
}

/// Session preference for the native window; it does not alter a builder project.
pub fn appearance_menu(ui: &mut egui::Ui) {
    #[cfg(target_os = "macos")]
    {
        let mut unified = enabled(ui.ctx());
        if ui.checkbox(&mut unified, "Unified title bar").changed() {
            ui.ctx().data_mut(|data| data.insert_temp(egui::Id::new("unified_title_bar"), unified));
            ui.ctx().request_repaint();
        }
    }
    #[cfg(not(target_os = "macos"))]
    let _ = ui;
}

#[cfg(any(target_os = "macos", test))]
pub fn title_band_height(scale: f64) -> f64 {
    DEFAULT_HEADER_HEIGHT * scale.min(DEFAULT_INTERFACE_SCALE)
}

// Original main executable 0x100006f64; exact, case-sensitive preferences.
#[cfg(any(target_os = "macos", test))]
#[derive(Debug, PartialEq)]
enum DoubleClickAction { Minimize, None, Zoom }

#[cfg(any(target_os = "macos", test))]
fn double_click_action(preference: Option<&str>) -> DoubleClickAction {
    match preference {
        Some("Minimize") => DoubleClickAction::Minimize,
        Some("None") => DoubleClickAction::None,
        _ => DoubleClickAction::Zoom,
    }
}

// Original 0x100006f64, 0x100006f8c..0x10000701c: a supplied top-origin
// content-view y must reach the native content/layout height difference.
// A missing y bypasses the hit test; equality is accepted.
#[cfg(any(target_os = "macos", test))]
fn accepts_double_click(y: Option<f64>, content_height: f64, layout_height: f64) -> bool {
    !y.is_some_and(|y| y < content_height - layout_height)
}

#[cfg(test)]
fn button_origin(first_x: f64, first_height: f64, x: f64, height: f64,
                 parent_height: f64, flipped: bool, scale: f64) -> (f64, f64) {
    header_button_origin(first_x, first_height, x, height, parent_height, flipped, title_band_height(scale))
}

// Original detached-window helper 0x100009ae8 takes a header height directly;
// unlike the main-window helper it does not cap or scale that height.
#[cfg(any(target_os = "macos", test))]
fn header_button_origin(first_x: f64, first_height: f64, x: f64, height: f64,
                        parent_height: f64, flipped: bool, band: f64) -> (f64, f64) {
    let dx = (band - first_height) * 0.5 - first_x;
    let y = (band - height) * 0.5;
    (x + dx, if flipped { y } else { parent_height - band + y })
}

#[cfg(target_os = "macos")]
pub(crate) fn center_buttons(window: &objc2_app_kit::NSWindow, band: f64) {
    use objc2_app_kit::{NSWindowButton, NSWindowStyleMask};
    use objc2_foundation::NSPoint;
    if window.styleMask().contains(NSWindowStyleMask::FullScreen) { return; }
    let buttons: Vec<_> = [NSWindowButton::CloseButton, NSWindowButton::MiniaturizeButton,
        NSWindowButton::ZoomButton].into_iter().filter_map(|kind| window.standardWindowButton(kind)).collect();
    let Some(first) = buttons.first() else { return };
    let Some(parent) = (unsafe { first.superview() }) else { return };
    let first_frame = first.frame();
    for button in &buttons {
        let rect = button.frame();
        let (x, y) = header_button_origin(first_frame.origin.x, first_frame.size.height,
            rect.origin.x, rect.size.height, parent.bounds().size.height, parent.isFlipped(), band);
        button.setFrameOrigin(NSPoint::new(x, y));
    }
}

/// Eframe drag-band adapter; double clicks follow the recovered macOS preference.
#[cfg(target_os = "macos")]
pub(crate) fn drag_band(ctx: &egui::Context, window: &objc2_app_kit::NSWindow, height: f64) {
    use objc2_foundation::{NSUserDefaults, ns_string};
    egui::TopBottomPanel::top("native_title_band")
        .exact_height((height / ctx.zoom_factor() as f64) as f32)
        .show(ctx, |ui| {
            let response = ui.interact(ui.max_rect(), ui.id().with("drag"), egui::Sense::click_and_drag());
            if response.double_clicked() {
                // Egui positions are divided by UI zoom; AppKit sizes are in
                // native logical points. Use the original dynamic inset, not
                // the separate 48-point button-positioning band.
                let y = response.interact_pointer_pos()
                    .map(|point| point.y as f64 * ctx.zoom_factor() as f64);
                let content_height = window.contentView().map(|view| view.bounds().size.height).unwrap_or(0.0);
                if !accepts_double_click(y, content_height, window.contentLayoutRect().size.height) {
                    return;
                }
                let preference = NSUserDefaults::standardUserDefaults()
                    .stringForKey(ns_string!("AppleActionOnDoubleClick"))
                    .map(|value| value.to_string());
                match double_click_action(preference.as_deref()) {
                    DoubleClickAction::Minimize => window.performMiniaturize(None),
                    DoubleClickAction::None => {},
                    DoubleClickAction::Zoom => window.performZoom(None),
                }
            } else if response.drag_started() {
                ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
        });
}

/// Where the editor's top bar starts, after the window buttons (egui points; 0 without them).
pub fn title_bar_inset(ctx: &egui::Context) -> f32 {
    ctx.data(|data| data.get_temp::<f32>(egui::Id::new("title_bar_inset"))).unwrap_or(0.0)
}

/// A double click on the integrated title bar, as AppleActionOnDoubleClick asks (0x100006f64).
#[cfg(target_os = "macos")]
pub fn title_double_click(ctx: &egui::Context) {
    use objc2_foundation::{NSUserDefaults, ns_string};
    let preference = NSUserDefaults::standardUserDefaults()
        .stringForKey(ns_string!("AppleActionOnDoubleClick"))
        .map(|value| value.to_string());
    match double_click_action(preference.as_deref()) {
        DoubleClickAction::Minimize => ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true)),
        DoubleClickAction::None => {}
        DoubleClickAction::Zoom => {
            let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
        }
    }
}

#[cfg(not(target_os = "macos"))]
pub fn title_double_click(_: &egui::Context) {}

/// `integrated`: the window buttons sit in the editor's top bar instead of a band of their own.
#[cfg(target_os = "macos")]
pub fn update(frame: &eframe::Frame, ctx: &egui::Context, integrated: bool) {
    use objc2_app_kit::{NSView, NSWindowStyleMask, NSWindowTitleVisibility};
    use objc2_foundation::NSSize;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let Ok(handle) = frame.window_handle() else { return };
    let RawWindowHandle::AppKit(handle) = handle.as_raw() else { return };
    // Frame's borrowed NSView stays live for this call, on eframe's main thread.
    let view = unsafe { &*handle.ns_view.as_ptr().cast::<NSView>() };
    let Some(window) = view.window() else { return };
    let unified = enabled(ctx);
    let applied_key = egui::Id::new(("native_title_bar_applied", handle.ns_view.as_ptr() as usize));
    let applied = ctx.data(|data| data.get_temp::<bool>(applied_key));
    // Ghidra 0x100006e38 changes appearance only on a preference transition.
    // Disabling clears only FullSizeContentView (0x8000), preserving other flags.
    if applied != Some(unified) && (unified || applied == Some(true)) {
        window.setTitleVisibility(if unified { NSWindowTitleVisibility::Hidden } else { NSWindowTitleVisibility::Visible });
        window.setTitlebarAppearsTransparent(unified);
        let mask = window.styleMask();
        window.setStyleMask(if unified {
            mask | NSWindowStyleMask::FullSizeContentView
        } else {
            mask & !NSWindowStyleMask::FullSizeContentView
        });
    }
    ctx.data_mut(|data| data.insert_temp(applied_key, unified));
    let minimum = NSSize::new(MIN_WINDOW_SIZE[0], MIN_WINDOW_SIZE[1]);
    if window.minSize() != minimum {
        window.setMinSize(minimum);
    }
    // Keep the method-channel update rule in the live native path too. Egui
    // zoom is the adapter's request source, rather than a Flutter channel.
    let requested = ctx.zoom_factor() as f64;
    let scale = ctx.data_mut(|data| {
        let current = data.get_temp_mut_or_insert_with(
            egui::Id::new(("native_interface_scale", handle.ns_view.as_ptr() as usize)),
            || DEFAULT_INTERFACE_SCALE,
        );
        if let Some(next) = interface_scale_update(*current, requested) {
            *current = next;
        }
        *current
    });
    // 0x100007194 retains an accepted scale in every window state. Only
    // positioning (0x100009f10) is gated by unified/fullscreen state.
    ctx.data_mut(|data| data.insert_temp(egui::Id::new("title_bar_inset"), 0.0f32));
    if !unified || window.styleMask().contains(NSWindowStyleMask::FullScreen) { return; }
    center_buttons(&window, title_band_height(scale));
    if integrated {
        // The top bar (48 points, the band's height) holds the buttons; it starts after the
        // last one with the gap the buttons keep from the window's edge.
        use objc2_app_kit::NSWindowButton;
        let close = window.standardWindowButton(NSWindowButton::CloseButton).map(|b| b.frame());
        let zoom = window.standardWindowButton(NSWindowButton::ZoomButton).map(|b| b.frame());
        if let (Some(close), Some(zoom)) = (close, zoom) {
            let inset = ((zoom.origin.x + zoom.size.width + close.origin.x) / ctx.zoom_factor() as f64) as f32;
            ctx.data_mut(|data| data.insert_temp(egui::Id::new("title_bar_inset"), inset));
        }
        return;
    }
    // eframe adapter: reserve a separate draggable band above the existing UI.
    drag_band(ctx, &window, title_band_height(scale));
}

#[cfg(not(target_os = "macos"))]
pub fn update(_: &eframe::Frame, _: &egui::Context, _: bool) {}

#[cfg(test)]
mod tests {
    #[test]
    fn rejected_scale_requests_preserve_the_last_native_scale() {
        let mut current = 0.75;
        for request in [0.0, -1.0, f64::NEG_INFINITY, f64::NAN, 0.75] {
            if let Some(next) = super::interface_scale_update(current, request) {
                current = next;
            }
            assert_eq!(current, 0.75);
        }
        assert_eq!(super::title_band_height(current), 36.0);
        current = super::interface_scale_update(current, 1.25).unwrap();
        assert_eq!(super::title_band_height(current), 48.0);
        assert_eq!(super::interface_scale_update(current, current), None);
        // The original native comparison does not add a finite-value guard.
        // main.rs separately protects egui's f32 renderer from this value.
        assert_eq!(super::interface_scale_update(current, f64::INFINITY), Some(f64::INFINITY));
    }

    #[test]
    fn startup_viewport_uses_recovered_size_and_workspace_chrome() {
        let viewport = super::viewport();
        assert_eq!(viewport.inner_size, Some(egui::vec2(1440.0, 900.0)));
        #[cfg(not(target_os = "macos"))]
        assert_eq!(viewport.min_inner_size, Some(egui::vec2(1000.0, 666.6667)));
        #[cfg(target_os = "macos")]
        {
            assert_eq!(viewport.min_inner_size, None);
            assert_eq!(viewport.title_shown, Some(false));
            assert_eq!(viewport.titlebar_shown, Some(false));
            assert_eq!(viewport.fullsize_content_view, Some(true));
            let ctx = egui::Context::default();
            assert!(super::enabled(&ctx));
            ctx.data_mut(|data| data.insert_temp(egui::Id::new("unified_title_bar"), false));
            assert!(!super::enabled(&ctx));
        }
    }

    #[test]
    fn title_bar_hit_test_uses_native_layout_inset_and_accepts_the_boundary() {
        use super::accepts_double_click as accepts;
        assert!(!accepts(Some(27.999), 1000.0, 972.0));
        assert!(accepts(Some(28.0), 1000.0, 972.0));
        assert!(accepts(Some(40.0), 1000.0, 972.0));
        // Different native chrome changes the cutoff; no 28/48 constant.
        assert!(!accepts(Some(40.0), 1000.0, 952.0));
        assert!(accepts(Some(48.0), 1000.0, 952.0));
        assert!(accepts(Some(0.0), 1000.0, 1000.0));
        assert!(accepts(None, 1000.0, 952.0));
        assert!(accepts(Some(0.0), 0.0, 0.0));
    }

    #[test]
    fn detached_header_uses_supplied_height_without_main_window_scale_cap() {
        assert_eq!(super::header_button_origin(8.0, 14.0, 8.0, 14.0, 100.0, true, 64.0), (25.0, 25.0));
        assert_eq!(super::header_button_origin(8.0, 14.0, 28.0, 14.0, 100.0, false, 64.0), (45.0, 61.0));
        let first = super::header_button_origin(8.0, 14.0, 8.0, 14.0, 100.0, false, 48.0);
        // Applying the formula again must not drift the group horizontally.
        assert_eq!(super::header_button_origin(first.0, 14.0, first.0, 14.0, 100.0, false, 48.0), first);
    }
    #[test]
    fn title_bar_double_click_uses_original_preference_branches() {
        use super::{double_click_action as action, DoubleClickAction::*};
        assert_eq!(action(Some("Minimize")), Minimize);
        assert_eq!(action(Some("None")), None);
        assert_eq!(action(Option::None), Zoom);
        assert_eq!(action(Some("Maximize")), Zoom);
        assert_eq!(action(Some("minimize")), Zoom);
    }

    #[test]
    fn native_buttons_keep_spacing_and_center_in_both_coordinate_systems() {
        // Original cap: growing the interface above 100% leaves a 48-point band.
        assert_eq!(super::title_band_height(1.5), 48.0);
        assert_eq!(super::title_band_height(0.75), 36.0);
        let a = super::button_origin(8.0, 14.0, 8.0, 14.0, 100.0, false, 1.0);
        let b = super::button_origin(8.0, 14.0, 28.0, 14.0, 100.0, false, 1.0);
        assert_eq!(a, (17.0, 69.0));
        assert_eq!(b.0 - a.0, 20.0);
        assert_eq!(super::button_origin(8.0, 14.0, 8.0, 14.0, 100.0, true, 0.75), (11.0, 11.0));
    }
}
