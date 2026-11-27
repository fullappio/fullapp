//! Detached-agent frame rules from original functions 0x100008b3c/0x100009960.
//! Coordinates use eframe's top-left origin; see MECHANICS.md for the adapter.

// String 0x1009991f0 -> setup 0x100008b3c -> save callback 0x100009960.
const FRAME_KEY: &str = "flutter.ff_agent_window_frame";
const DECORATIONS_KEY: &str = "fullapp.agent_window_decorations";
const WINDOW_TITLE: &str = "FullApp AI Agent";
// Original 0x100008b3c at 0x100008c68: Double bit pattern 0x4048000000000000.
#[cfg(target_os = "macos")]
pub const HEADER_HEIGHT: f64 = fullapp_platform::native_window::DEFAULT_HEADER_HEIGHT;

pub fn header(ctx: &egui::Context) {
    #[cfg(target_os = "macos")]
    {
        use objc2::MainThreadMarker;
        use objc2_app_kit::{NSApplication, NSWindowStyleMask};
        let Some(marker) = MainThreadMarker::new() else { return };
        // Child viewport callbacks do not expose a raw window handle. Match the
        // unique title among windows owned by this process, never another app.
        let windows = NSApplication::sharedApplication(marker).windows();
        let Some(window) = windows.iter().find(|w| w.title().to_string() == WINDOW_TITLE) else { return };
        if window.styleMask().contains(NSWindowStyleMask::FullScreen) { return; }
        fullapp_platform::native_window::center_buttons(&window, HEADER_HEIGHT);
        fullapp_platform::native_window::drag_band(ctx, &window, HEADER_HEIGHT);
    }
    #[cfg(not(target_os = "macos"))]
    let _ = ctx;
}

#[derive(Default)]
pub struct Geometry {
    frame: Option<[f64; 4]>,
    decorations: [f64; 2],
    active: bool,
    dirty: bool,
}

// The Swift code splits on commas, omits empty fields, compactMaps Double,
// then requires exactly four numbers (0x100008d30..0x100008e60).
fn parse_frame(text: &str) -> Option<[f64; 4]> {
    let numbers: Vec<f64> = text
        .split(',')
        .filter_map(|part| part.parse().ok())
        .collect();
    let frame: [f64; 4] = numbers.try_into().ok()?;
    // Renderer safeguards in addition to the recovered parsing behavior.
    (frame.iter().all(|v| v.is_finite()) && frame[2] > 0.0 && frame[3] > 0.0).then_some(frame)
}

fn intersects(a: [f64; 4], b: [f64; 4]) -> bool {
    a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]
}

impl Geometry {
    pub fn load(storage: &dyn eframe::Storage) -> Self {
        let frame = storage.get_string(FRAME_KEY).and_then(|s| parse_frame(&s));
        let decorations = storage
            .get_string(DECORATIONS_KEY)
            .and_then(|s| serde_json::from_str::<[f64; 2]>(&s).ok())
            .filter(|v| v.iter().all(|n| n.is_finite() && *n >= 0.0))
            .unwrap_or_default();
        Self {
            frame,
            decorations,
            ..Self::default()
        }
    }

    pub fn save(&self, storage: &mut dyn eframe::Storage) {
        if let Some([x, y, width, height]) = self.frame {
            storage.set_string(FRAME_KEY, format!("{x},{y},{width},{height}"));
            storage.set_string(
                DECORATIONS_KEY,
                serde_json::to_string(&self.decorations).unwrap(),
            );
        }
    }

    pub fn flush_changes(&mut self, storage: &mut dyn eframe::Storage) {
        if self.dirty {
            self.save(storage);
            storage.flush();
            self.dirty = false;
        }
    }

    pub fn closed(&mut self) {
        self.active = false;
    }

    pub fn builder(&mut self, ctx: &egui::Context) -> egui::ViewportBuilder {
        self.builder_for_screens(&visible_screens(ctx), ctx.zoom_factor() as f64)
    }

    fn builder_for_screens(&mut self, screens: &[[f64; 4]], zoom: f64) -> egui::ViewportBuilder {
        let builder = egui::ViewportBuilder::default()
            .with_title(WINDOW_TITLE)
            .with_min_inner_size([380.0, 420.0]);
        // Original 0x100008c7c/88/9c: hidden title, transparent title bar,
        // FullSizeContentView bit 0x8000; system buttons remain available.
        #[cfg(target_os = "macos")]
        let builder = builder.with_title_shown(false).with_titlebar_shown(false)
            .with_fullsize_content_view(true);
        if self.active {
            return builder;
        }
        self.active = true;
        // 0x100008ed8..0x100008f7c restores only on intersection with a visible
        // screen. A partly visible frame is kept as-is; there is no clamping.
        if let Some(frame) = self
            .frame
            .filter(|f| screens.iter().any(|s| intersects(*f, *s)))
        {
            let position = [(frame[0] / zoom) as f32, (frame[1] / zoom) as f32];
            let size = [
                ((frame[2] - self.decorations[0]) / zoom) as f32,
                ((frame[3] - self.decorations[1]) / zoom) as f32,
            ];
            if position.iter().chain(size.iter()).all(|v| v.is_finite())
                && size.iter().all(|v| *v > 0.0)
            {
                return builder.with_position(position).with_inner_size(size);
            }
        }
        // Existing reconstruction defaults; no original dimensions recovered.
        builder.with_inner_size([520.0, 820.0])
    }

    pub fn observe(&mut self, info: &egui::ViewportInfo, zoom: f32) {
        // Original save callback checks FullScreen style-mask bit 0x4000.
        // Minimized/unknown rectangles are additionally skipped by this adapter.
        if info.fullscreen == Some(true) || info.minimized == Some(true) {
            return;
        }
        let (Some(outer), Some(inner)) = (info.outer_rect, info.inner_rect) else {
            return;
        };
        let z = zoom as f64;
        let next = [
            outer.min.x as f64 * z,
            outer.min.y as f64 * z,
            outer.width() as f64 * z,
            outer.height() as f64 * z,
        ];
        let decorations = [
            (outer.width() - inner.width()) as f64 * z,
            (outer.height() - inner.height()) as f64 * z,
        ];
        if !next.iter().all(|v| v.is_finite())
            || next[2] <= 0.0
            || next[3] <= 0.0
            || !decorations.iter().all(|v| v.is_finite() && *v >= 0.0)
        {
            return;
        }
        if self.frame != Some(next) || self.decorations != decorations {
            self.frame = Some(next);
            self.decorations = decorations;
            self.dirty = true;
        }
    }
}

#[cfg(target_os = "macos")]
fn visible_screens(_: &egui::Context) -> Vec<[f64; 4]> {
    use objc2::MainThreadMarker;
    use objc2_app_kit::NSScreen;
    let Some(marker) = MainThreadMarker::new() else {
        return Vec::new();
    };
    let screens = NSScreen::screens(marker);
    let Some(primary) = screens.firstObject() else {
        return Vec::new();
    };
    let top = primary.frame().size.height;
    screens
        .iter()
        .map(|screen| {
            let frame = screen.visibleFrame();
            [
                frame.origin.x,
                top - frame.origin.y - frame.size.height,
                frame.size.width,
                frame.size.height,
            ]
        })
        .collect()
}

#[cfg(not(target_os = "macos"))]
fn visible_screens(ctx: &egui::Context) -> Vec<[f64; 4]> {
    // eframe exposes one monitor here; native macOS checks every visible screen.
    ctx.input(|i| i.viewport().monitor_size)
        .map(|size| {
            let z = ctx.zoom_factor() as f64;
            vec![[0.0, 0.0, size.x as f64 * z, size.y as f64 * z]]
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    #[derive(Default)]
    struct MemoryStorage(HashMap<String, String>);
    impl eframe::Storage for MemoryStorage {
        fn get_string(&self, key: &str) -> Option<String> {
            self.0.get(key).cloned()
        }
        fn set_string(&mut self, key: &str, value: String) {
            self.0.insert(key.into(), value);
        }
        fn flush(&mut self) {}
    }

    #[test]
    fn native_frame_parser_requires_four_successful_numbers() {
        assert_eq!(
            parse_frame("10,,bad,20,520,820"),
            Some([10.0, 20.0, 520.0, 820.0])
        );
        for text in [
            "10,20,520",
            "10,20,520,820,1",
            "NaN,20,520,820",
            "0,0,-2,820",
        ] {
            assert_eq!(parse_frame(text), None);
        }
    }

    #[test]
    fn restore_allows_partial_visibility_and_secondary_screens() {
        let screens = [[0.0, 25.0, 1440.0, 875.0], [-1280.0, 0.0, 1280.0, 1024.0]];
        for frame in [[-1300.0, 20.0, 520.0, 820.0], [1400.0, 50.0, 520.0, 820.0]] {
            assert!(screens.iter().any(|s| intersects(frame, *s)));
        }
        assert!(!screens
            .iter()
            .any(|s| intersects([1440.0, 50.0, 520.0, 820.0], *s)));
        assert!(!screens
            .iter()
            .any(|s| intersects([4000.0, 50.0, 520.0, 820.0], *s)));
        let mut geometry = Geometry {
            frame: Some([-1300.0, 20.0, 650.0, 1052.5]),
            decorations: [0.0, 27.5],
            ..Geometry::default()
        };
        let builder = geometry.builder_for_screens(&screens, 1.25);
        assert_eq!(builder.position, Some(egui::pos2(-1040.0, 16.0)));
        assert_eq!(builder.inner_size, Some(egui::vec2(520.0, 820.0)));
        assert!(geometry
            .builder_for_screens(&screens, 1.25)
            .position
            .is_none());
        geometry.closed();
        assert!(geometry
            .builder_for_screens(&screens, 1.25)
            .position
            .is_some());
        geometry.closed();
        let builder = geometry.builder_for_screens(&[[0.0, 0.0, 1440.0, 900.0]], 1.25);
        assert!(builder.position.is_none());
        assert_eq!(builder.inner_size, Some(egui::vec2(520.0, 820.0)));
    }

    #[test]
    fn moving_and_resizing_persist_but_fullscreen_keeps_normal_frame() {
        let mut geometry = Geometry::default();
        let mut info = egui::ViewportInfo::default();
        info.outer_rect = Some(egui::Rect::from_min_size(
            egui::pos2(30.0, 40.0),
            egui::vec2(520.0, 842.0),
        ));
        info.inner_rect = Some(egui::Rect::from_min_size(
            egui::pos2(30.0, 62.0),
            egui::vec2(520.0, 820.0),
        ));
        geometry.observe(&info, 1.25);
        let mut storage = MemoryStorage::default();
        geometry.flush_changes(&mut storage);
        let restored = Geometry::load(&storage);
        assert_eq!(restored.frame, Some([37.5, 50.0, 650.0, 1052.5]));
        assert_eq!(restored.decorations, [0.0, 27.5]);
        info.fullscreen = Some(true);
        info.outer_rect = Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1600.0, 1000.0),
        ));
        geometry.observe(&info, 1.0);
        geometry.flush_changes(&mut storage);
        assert_eq!(Geometry::load(&storage).frame, restored.frame);
        info.fullscreen = Some(false);
        info.minimized = Some(true);
        geometry.observe(&info, 1.0);
        assert!(!geometry.dirty);
    }
}
