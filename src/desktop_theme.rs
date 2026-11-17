//! Desktop appearance from main-program functions 0x1000047e8, 0x100005ab0
//! and 0x10000cdc8. Eframe storage and embedded PNG lookup are adapters.

pub const PREFERENCE_KEY: &str = "flutter.__theme_mode__";

pub fn load_light(storage: &dyn eframe::Storage) -> bool {
    // Native startup uses boolForKey: absent/false is DarkAqua, true is Aqua.
    storage.get_string(PREFERENCE_KEY).and_then(|s| s.parse::<bool>().ok()).unwrap_or(false)
}

pub fn save_light(storage: &mut dyn eframe::Storage, light: bool) {
    storage.set_string(PREFERENCE_KEY, light.to_string());
}

#[cfg(any(target_os = "macos", test))]
fn dock_icon_name(bundle_icon: Option<&str>, dark: bool) -> &'static str {
    match (bundle_icon == Some("BetaAppIcon"), dark) {
        (false, false) => "DockIconLight",
        (false, true) => "DockIconDark",
        (true, false) => "BetaDockIconLight",
        (true, true) => "BetaDockIconDark",
    }
}

#[cfg(any(target_os = "macos", test))]
fn icon_bytes(name: &str) -> Option<&'static [u8]> {
    Some(match name {
        "DockIconLight" => include_bytes!("../assets/dock/DockIconLight.png"),
        "DockIconDark" => include_bytes!("../assets/dock/DockIconDark.png"),
        "BetaDockIconLight" => include_bytes!("../assets/dock/BetaDockIconLight.png"),
        "BetaDockIconDark" => include_bytes!("../assets/dock/BetaDockIconDark.png"),
        _ => return None,
    })
}

#[cfg(target_os = "macos")]
pub fn apply(frame: &eframe::Frame, ctx: &egui::Context, light: bool) {
    use objc2::{AnyThread, MainThreadMarker};
    use objc2_app_kit::{NSApplication, NSAppearance, NSAppearanceCustomization,
        NSAppearanceNameAqua, NSAppearanceNameDarkAqua, NSImage, NSView};
    use objc2_foundation::{NSBundle, NSData, NSString, ns_string};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    let Some(marker) = MainThreadMarker::new() else { return };
    let Ok(handle) = frame.window_handle() else { return };
    let RawWindowHandle::AppKit(handle) = handle.as_raw() else { return };
    // Eframe's view is borrowed for this call on the UI thread.
    let view = unsafe { &*handle.ns_view.as_ptr().cast::<NSView>() };
    let Some(window) = view.window() else { return };
    let key = egui::Id::new(("desktop_theme_applied", handle.ns_view.as_ptr() as usize));
    if ctx.data(|data| data.get_temp::<bool>(key)) == Some(light) { return; }

    // 0x100005ab0 selects the named native appearance, then updates the Dock.
    let name = unsafe { if light { NSAppearanceNameAqua } else { NSAppearanceNameDarkAqua } };
    window.setAppearance(NSAppearance::appearanceNamed(name).as_deref());
    let bundle_icon = NSBundle::mainBundle().objectForInfoDictionaryKey(ns_string!("CFBundleIconName"))
        .and_then(|value| value.downcast_ref::<NSString>().map(|s| s.to_string()));
    let name = dock_icon_name(bundle_icon.as_deref(), !light);
    if let Some(bytes) = icon_bytes(name) {
        if let Some(image) = NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(bytes)) {
            // Just like the original, leave the previous icon if lookup fails.
            unsafe { NSApplication::sharedApplication(marker).setApplicationIconImage(Some(&image)); }
        }
    }
    // Egui redraws continuously; apply native mutations only on a theme change.
    ctx.data_mut(|data| data.insert_temp(key, light));
}

#[cfg(not(target_os = "macos"))]
pub fn apply(_: &eframe::Frame, _: &egui::Context, _: bool) {}

#[cfg(test)]
mod tests {
    #[test]
    fn saving_from_the_editor_preserves_the_dashboard_theme_choice() {
        #[derive(Default)]
        struct Storage(std::collections::HashMap<String, String>);
        impl eframe::Storage for Storage {
            fn get_string(&self, key: &str) -> Option<String> { self.0.get(key).cloned() }
            fn set_string(&mut self, key: &str, value: String) { self.0.insert(key.into(), value); }
            fn flush(&mut self) {}
        }
        let mut storage = Storage::default();
        assert!(!super::load_light(&storage));
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        app.dashboard.light = true;
        app.view = crate::app::View::Editor;
        eframe::App::save(&mut app, &mut storage);
        assert!(super::load_light(&storage));
        assert_eq!(storage.0.get(super::PREFERENCE_KEY).map(String::as_str), Some("true"));
        app.dashboard.light = false;
        eframe::App::save(&mut app, &mut storage);
        assert!(!super::load_light(&storage));
    }

    #[test]
    fn all_selected_original_assets_decode_at_the_recorded_dimensions() {
        for bundle in [None, Some("AppIcon"), Some("BetaAppIcon"), Some("betaappicon")] {
            for dark in [false, true] {
                let name = super::dock_icon_name(bundle, dark);
                assert_eq!(name.starts_with("Beta"), bundle == Some("BetaAppIcon"));
                assert_eq!(name.ends_with("Dark"), dark);
                let image = image::load_from_memory(super::icon_bytes(name).unwrap()).unwrap();
                assert_eq!((image.width(), image.height()), (1024, 1024));
            }
        }
        assert!(super::icon_bytes("missing").is_none());
    }
}
