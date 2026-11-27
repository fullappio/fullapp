//! Device frames and a whole app screen: status bar, app bar, body, nav bar and floating button.

use crate::core::model::*;
use crate::core::project_setting as setting;
use crate::render::{bold_family, icon_glyph, Placed, Renderer, Runtime};
use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontId, Painter, Rect, Stroke, Vec2};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DeviceKind {
    Phone,
    Tablet,
    Desktop,
}

#[derive(Clone, Copy)]
pub struct Device {
    pub name: &'static str,
    pub w: f32,
    pub h: f32,
    pub kind: DeviceKind,
    pub island: bool,
}

/// Device names as the original's device menu lists them (theme/20-devices.png and
/// theme/devices/d-*.png). The first nine keep their places so saved selections stay put.
/// Logical sizes as the original shows them in "Custom size (px)" once the device is picked
/// (round14/device_logical_sizes.json, 14/11/2026), read for all 60; Macbook Pro 16" (2019) and
/// iMac 27" are half their menu pixels like the other Macs (the reading was unclear).
pub const DEVICES: &[Device] = &[
    Device { name: "iPhone 18 Pro", w: 402.0, h: 874.0, kind: DeviceKind::Phone, island: true },
    Device { name: "iPhone 17 Pro Max", w: 440.0, h: 956.0, kind: DeviceKind::Phone, island: true },
    Device { name: "iPhone 13", w: 390.0, h: 844.0, kind: DeviceKind::Phone, island: false },
    Device { name: "Pixel 10", w: 411.0, h: 923.0, kind: DeviceKind::Phone, island: false },
    Device { name: "Pixel 11 Pro", w: 427.0, h: 952.0, kind: DeviceKind::Phone, island: false },
    Device { name: "Galaxy S25", w: 360.0, h: 780.0, kind: DeviceKind::Phone, island: false },
    Device { name: "iPad Air (4th gen)", w: 820.0, h: 1180.0, kind: DeviceKind::Tablet, island: false },
    Device { name: "Galaxy Tab S11", w: 800.0, h: 1280.0, kind: DeviceKind::Tablet, island: false },
    Device { name: "Macbook Pro/Air 13\"", w: 1280.0, h: 800.0, kind: DeviceKind::Desktop, island: false },
    Device { name: "iPhone 17e", w: 390.0, h: 844.0, kind: DeviceKind::Phone, island: false },
    Device { name: "iPhone 18 Pro Max", w: 440.0, h: 956.0, kind: DeviceKind::Phone, island: true },
    Device { name: "Pixel 11", w: 411.0, h: 923.0, kind: DeviceKind::Phone, island: false },
    Device { name: "Pixel 11 Pro XL", w: 448.0, h: 997.0, kind: DeviceKind::Phone, island: false },
    Device { name: "iPhone 17", w: 402.0, h: 874.0, kind: DeviceKind::Phone, island: true },
    Device { name: "iPhone 17 Pro", w: 402.0, h: 874.0, kind: DeviceKind::Phone, island: true },
    Device { name: "iPhone Air", w: 420.0, h: 912.0, kind: DeviceKind::Phone, island: true },
    Device { name: "iPhone 16", w: 393.0, h: 852.0, kind: DeviceKind::Phone, island: true },
    Device { name: "iPhone 16 Plus", w: 430.0, h: 932.0, kind: DeviceKind::Phone, island: true },
    Device { name: "iPhone 16 Pro", w: 402.0, h: 874.0, kind: DeviceKind::Phone, island: true },
    Device { name: "iPhone 16 Pro Max", w: 440.0, h: 956.0, kind: DeviceKind::Phone, island: true },
    Device { name: "Pixel 9", w: 411.0, h: 923.0, kind: DeviceKind::Phone, island: false },
    Device { name: "Pixel 9 Pro XL", w: 448.0, h: 997.0, kind: DeviceKind::Phone, island: false },
    Device { name: "Galaxy S24", w: 360.0, h: 780.0, kind: DeviceKind::Phone, island: false },
    Device { name: "iPhone 15 Pro", w: 393.0, h: 852.0, kind: DeviceKind::Phone, island: true },
    Device { name: "iPhone 15 Pro Max", w: 430.0, h: 932.0, kind: DeviceKind::Phone, island: true },
    Device { name: "iPhone 14 Pro", w: 393.0, h: 852.0, kind: DeviceKind::Phone, island: true },
    Device { name: "iPhone 14 Pro Max", w: 430.0, h: 932.0, kind: DeviceKind::Phone, island: true },
    Device { name: "iPhone SE (3rd gen)", w: 375.0, h: 667.0, kind: DeviceKind::Phone, island: false },
    Device { name: "iPhone Duo", w: 951.0, h: 699.0, kind: DeviceKind::Phone, island: false },
    Device { name: "Pixel 11 Pro Fold", w: 852.0, h: 883.0, kind: DeviceKind::Phone, island: false },
    Device { name: "Galaxy Z Flip8", w: 360.0, h: 840.0, kind: DeviceKind::Phone, island: false },
    Device { name: "Galaxy Z Fold8", w: 739.0, h: 979.0, kind: DeviceKind::Phone, island: false },
    Device { name: "Galaxy Z Fold8 Ultra", w: 859.0, h: 954.0, kind: DeviceKind::Phone, island: false },
    Device { name: "Pixel 10 Pro Fold", w: 852.0, h: 883.0, kind: DeviceKind::Phone, island: false },
    Device { name: "iPad Air 11\" (M4)", w: 820.0, h: 1180.0, kind: DeviceKind::Tablet, island: false },
    Device { name: "iPad Air 13\" (M4)", w: 1024.0, h: 1366.0, kind: DeviceKind::Tablet, island: false },
    Device { name: "iPad (A16)", w: 820.0, h: 1180.0, kind: DeviceKind::Tablet, island: false },
    Device { name: "iPad Pro 11\" (M5)", w: 834.0, h: 1210.0, kind: DeviceKind::Tablet, island: false },
    Device { name: "iPad Pro 13\" (M5)", w: 1032.0, h: 1376.0, kind: DeviceKind::Tablet, island: false },
    Device { name: "iPad Air 11\" (M2)", w: 820.0, h: 1180.0, kind: DeviceKind::Tablet, island: false },
    Device { name: "iPad Air 13\" (M2)", w: 1024.0, h: 1366.0, kind: DeviceKind::Tablet, island: false },
    Device { name: "iPad mini (A17 Pro)", w: 744.0, h: 1133.0, kind: DeviceKind::Tablet, island: false },
    Device { name: "iPad Pro 11\" (M4)", w: 834.0, h: 1210.0, kind: DeviceKind::Tablet, island: false },
    Device { name: "iPad Pro 13\" (M4)", w: 1032.0, h: 1376.0, kind: DeviceKind::Tablet, island: false },
    Device { name: "Galaxy Tab S10+", w: 876.0, h: 1400.0, kind: DeviceKind::Tablet, island: false },
    Device { name: "iPad (10th gen)", w: 820.0, h: 1180.0, kind: DeviceKind::Tablet, island: false },
    Device { name: "iPad Pro 11\" (M2)", w: 834.0, h: 1194.0, kind: DeviceKind::Tablet, island: false },
    Device { name: "iPad (9th gen)", w: 810.0, h: 1080.0, kind: DeviceKind::Tablet, island: false },
    Device { name: "iPad Pro 12.9\" (4th gen)", w: 1024.0, h: 1366.0, kind: DeviceKind::Tablet, island: false },
    Device { name: "iPad Pro 12.9\" (2nd gen)", w: 1024.0, h: 1366.0, kind: DeviceKind::Tablet, island: false },
    Device { name: "Macbook Pro 14\"", w: 1512.0, h: 982.0, kind: DeviceKind::Desktop, island: false },
    Device { name: "Macbook Pro 15\"", w: 1440.0, h: 900.0, kind: DeviceKind::Desktop, island: false },
    Device { name: "Macbook Pro 16\" (2019)", w: 1536.0, h: 960.0, kind: DeviceKind::Desktop, island: false },
    Device { name: "Macbook Pro 16\" (2021)", w: 1728.0, h: 1117.0, kind: DeviceKind::Desktop, island: false },
    Device { name: "iMac 24\"", w: 2240.0, h: 1260.0, kind: DeviceKind::Desktop, island: false },
    Device { name: "iMac 27\"", w: 2560.0, h: 1440.0, kind: DeviceKind::Desktop, island: false },
    Device { name: "FHD (1080p) Monitor", w: 1920.0, h: 1080.0, kind: DeviceKind::Desktop, island: false },
    Device { name: "QHD (2k) Monitor", w: 2560.0, h: 1440.0, kind: DeviceKind::Desktop, island: false },
    Device { name: "WQHD (2k) Monitor", w: 3440.0, h: 1440.0, kind: DeviceKind::Desktop, island: false },
    Device { name: "UHD (4k) Monitor", w: 3840.0, h: 2160.0, kind: DeviceKind::Desktop, island: false },
];

/// The menu's groups in the original's order, each device with the year and physical pixels the
/// menu prints under its name.
pub const DEVICE_MENU: &[(&str, &[(&str, u16, u16, u16)])] = &[
    ("Phones", &[
        ("iPhone 17e", 2026, 1170, 2532), ("iPhone 18 Pro", 2026, 1206, 2622), ("iPhone 18 Pro Max", 2026, 1320, 2868),
        ("Pixel 11", 2026, 1080, 2424), ("Pixel 11 Pro", 2026, 1280, 2856), ("Pixel 11 Pro XL", 2026, 1344, 2992),
        ("iPhone 17", 2025, 1206, 2622), ("iPhone 17 Pro", 2025, 1206, 2622), ("iPhone 17 Pro Max", 2025, 1320, 2868),
        ("iPhone Air", 2025, 1260, 2736), ("Pixel 10", 2025, 1080, 2424), ("Galaxy S25", 2025, 1080, 2340),
        ("iPhone 16", 2024, 1179, 2556), ("iPhone 16 Plus", 2024, 1290, 2796), ("iPhone 16 Pro", 2024, 1206, 2622),
        ("iPhone 16 Pro Max", 2024, 1320, 2868), ("Pixel 9", 2024, 1080, 2424), ("Pixel 9 Pro XL", 2024, 1344, 2992),
        ("Galaxy S24", 2024, 1080, 2340), ("iPhone 15 Pro", 2023, 1179, 2556), ("iPhone 15 Pro Max", 2023, 1290, 2796),
        ("iPhone 14 Pro", 2022, 1179, 2556), ("iPhone 14 Pro Max", 2022, 1290, 2796), ("iPhone SE (3rd gen)", 2022, 750, 1334),
        ("iPhone 13", 2021, 1170, 2532),
    ]),
    ("Foldables", &[
        ("iPhone Duo", 2026, 1878, 2670), ("Pixel 11 Pro Fold", 2026, 2076, 2152), ("Galaxy Z Flip8", 2026, 1080, 2520),
        ("Galaxy Z Fold8", 2026, 1848, 2448), ("Galaxy Z Fold8 Ultra", 2026, 2256, 2504), ("Pixel 10 Pro Fold", 2025, 2076, 2152),
    ]),
    ("Tablets", &[
        ("iPad Air 11\" (M4)", 2026, 1640, 2360), ("iPad Air 13\" (M4)", 2026, 2048, 2732), ("iPad (A16)", 2025, 1640, 2360),
        ("iPad Pro 11\" (M5)", 2025, 1668, 2420), ("iPad Pro 13\" (M5)", 2025, 2064, 2752), ("Galaxy Tab S11", 2025, 1600, 2560),
        ("iPad Air 11\" (M2)", 2024, 1640, 2360), ("iPad Air 13\" (M2)", 2024, 2048, 2732), ("iPad mini (A17 Pro)", 2024, 1488, 2266),
        ("iPad Pro 11\" (M4)", 2024, 1668, 2420), ("iPad Pro 13\" (M4)", 2024, 2064, 2752), ("Galaxy Tab S10+", 2024, 1752, 2800),
        ("iPad (10th gen)", 2022, 1640, 2360), ("iPad Pro 11\" (M2)", 2022, 1668, 2388), ("iPad (9th gen)", 2021, 1620, 2160),
        ("iPad Air (4th gen)", 2020, 1640, 2360), ("iPad Pro 12.9\" (4th gen)", 2020, 2048, 2732), ("iPad Pro 12.9\" (2nd gen)", 2017, 2048, 2732),
    ]),
    ("Desktop", &[
        ("Macbook Pro/Air 13\"", 0, 2560, 1600), ("Macbook Pro 14\"", 0, 3024, 1964), ("Macbook Pro 15\"", 0, 2880, 1800),
        ("Macbook Pro 16\" (2019)", 0, 3072, 1920), ("Macbook Pro 16\" (2021)", 0, 3456, 2234), ("iMac 24\"", 0, 4480, 2520),
        ("iMac 27\"", 0, 5120, 2880), ("FHD (1080p) Monitor", 0, 1920, 1080), ("QHD (2k) Monitor", 0, 3840, 2160),
        ("WQHD (2k) Monitor", 0, 5160, 2160), ("UHD (4k) Monitor", 0, 7680, 4320),
    ]),
];

pub fn device_index(name: &str) -> Option<usize> { DEVICES.iter().position(|d| d.name == name) }

/// Portrait safe-area insets (top, bottom) of the original's device presets (DevicePreset,
/// package:device_preview/presets.dart, object pool around pp+0x23ef8 in
/// evidence/scaffold-deep/snapshot/text/pp.txt). The canvas applies them while its safe area
/// is on, with or without the device frame.
pub fn safe_insets(d: &Device) -> Option<(f32, f32)> {
    Some(match d.name {
        "Pixel 9" | "Pixel 9 Pro XL" => (54.0, 24.0),
        "iPhone 16 Pro" | "iPhone 16 Pro Max" => (62.0, 34.0),
        "iPhone 16" | "iPhone 15 Pro" | "iPhone 15 Pro Max" | "iPhone 14 Pro" | "iPhone 14 Pro Max" => (59.0, 34.0),
        "iPhone 13" => (47.0, 34.0),
        "iPhone SE (3rd gen)" => (20.0, 0.0),
        "iPad Pro 11\" (M4)" | "iPad Pro 13\" (M4)" | "iPad Pro 11\" (M2)" | "iPad Air (4th gen)" | "iPad Pro 12.9\" (4th gen)" => (32.0, 25.0),
        "iPad (9th gen)" | "iPad Pro 12.9\" (2nd gen)" => (32.0, 0.0),
        _ => return None,
    })
}

/// The system's top and bottom insets on a device as the canvas shows them (dp): the preset's safe area in portrait
/// ([`safe_insets`]), else the older estimates (54 under a Dynamic Island, 32 on another phone, 24 on a tablet; 20 at
/// the bottom of a phone). The page bench gives Flutter the same (`MediaQuery.padding`, golden/page/).
pub fn system_insets(d: &Device, portrait: bool) -> (f32, f32) {
    let phone = d.kind == DeviceKind::Phone;
    let preset = safe_insets(d).filter(|_| portrait);
    let top = preset.map(|p| p.0).unwrap_or(if phone { if d.island { 54.0 } else { 32.0 } } else if d.kind == DeviceKind::Tablet { 24.0 } else { 0.0 });
    let bottom = if phone { preset.map(|p| p.1).unwrap_or(20.0) } else { 0.0 };
    (top, bottom)
}

pub fn device_size(d: &Device, landscape: bool) -> Vec2 {
    if landscape && d.kind != DeviceKind::Desktop {
        vec2(d.h, d.w)
    } else {
        vec2(d.w, d.h)
    }
}

/// Paint the device body around a screen of `screen` size; returns the screen rect.
pub fn draw_frame(painter: &Painter, center: egui::Pos2, screen: Vec2, d: &Device, s: f32) -> Rect {
    let bezel = match d.kind {
        DeviceKind::Phone => 12.0,
        DeviceKind::Tablet => 18.0,
        DeviceKind::Desktop => 0.0,
    } * s;
    let screen_r = Rect::from_center_size(center, screen);
    if d.kind == DeviceKind::Desktop {
        painter.rect_filled(screen_r.expand(1.0), CornerRadius::same(8), Color32::from_gray(40));
        return screen_r;
    }
    let outer = screen_r.expand(bezel);
    let rad = if d.kind == DeviceKind::Phone { 56.0 * s } else { 36.0 * s };
    painter.rect_filled(outer.expand(2.0 * s), CornerRadius::same((rad + 2.0 * s).min(255.0) as u8), Color32::from_gray(70));
    painter.rect_filled(outer, CornerRadius::same(rad.min(255.0) as u8), Color32::from_gray(8));
    // side buttons
    if d.kind == DeviceKind::Phone {
        let side = Color32::from_gray(50);
        for (y, h) in [(0.17, 0.035), (0.24, 0.07), (0.33, 0.07)] {
            painter.rect_filled(
                Rect::from_min_size(pos2(outer.left() - 5.0 * s, outer.top() + outer.height() * y), vec2(4.0 * s, outer.height() * h)),
                CornerRadius::same(2),
                side,
            );
        }
        painter.rect_filled(
            Rect::from_min_size(pos2(outer.right() + 1.0 * s, outer.top() + outer.height() * 0.27), vec2(4.0 * s, outer.height() * 0.1)),
            CornerRadius::same(2),
            side,
        );
    }
    screen_r
}

pub fn screen_radius(d: &Device, s: f32) -> f32 {
    match d.kind {
        DeviceKind::Phone => 44.0 * s,
        DeviceKind::Tablet => 20.0 * s,
        DeviceKind::Desktop => 6.0 * s,
    }
}

pub struct ScreenOut {
    pub placed: Vec<Placed>,
    pub body: Rect,
    pub content_h: f32,
    pub back_button: Option<Rect>,
    pub nav: Vec<(u64, Rect)>,
    pub fab: Option<Rect>,
    pub app_bar: Option<Rect>,
    pub drawer_button: Option<Rect>,
    pub end_drawer_button: Option<Rect>,
    /// The T6 rows of the body's boxes (crate::render::layout::dump) and Flutter's constraint errors met laying it out.
    pub rows: Vec<crate::render::layout::dump::Row>,
    pub errors: Vec<crate::render::layout::LayoutError>,
    /// Flutter's overflow reports for the body (`layout::dump::overflows`).
    pub overflows: Vec<String>,
    /// The parts a tap of the preview acts on (`RootOut::hits`: a calendar's days, a paginated table's page buttons).
    pub hits: Vec<(u64, i64, Rect)>,
    /// The boxes of the widgets of the page's slots drawn on the screen (`Page::slots`: the AppBar's Leading, Actions,
    /// title, Bottom), outside the body: the canvas selects them, the preview runs their actions.
    pub slots: Vec<Placed>,
}

/// What laying out a slot's widget needs (`draw_slot`).
pub struct SlotCx<'a> {
    pub project: &'a Project,
    pub rt: &'a Runtime,
    pub painter: Painter,
    pub dark: bool,
    pub s: f32,
    pub preview: bool,
    pub time: f64,
    pub viewport: Vec2,
    pub device: &'a Device,
}

/// A widget of one of the page's slots (`Page::slots`) laid out by the exact engine in `constraints` (dp) with its top
/// left at `origin`, painted or only measured: its size (dp) and its boxes.
pub fn draw_slot(cx: &SlotCx, node: &Node, constraints: crate::render::layout::Constraints, origin: egui::Pos2, paint: bool) -> (crate::render::layout::Size, Vec<Placed>) {
    let mut r = Renderer::new(cx.project, cx.rt, cx.painter.clone(), cx.dark, cx.s, cx.preview, cx.time);
    r.viewport = cx.viewport;
    let out = crate::render::layout::canvas::draw_root(&mut r, node, &crate::render::layout::canvas::RootArgs {
        constraints,
        media: crate::render::layout::Media { size: crate::render::layout::Size::new(cx.viewport.x as f64, cx.viewport.y as f64), padding: crate::render::layout::Edges::ZERO, text_scale: cx.rt.text_scale.unwrap_or(1.0) as f64 },
        platform: crate::render::layout::Platform::of_device(cx.device.name),
        mode: if cx.preview { crate::render::layout::Mode::Exact } else { crate::render::layout::Mode::Builder },
        depth: 1,
        origin,
        screen: origin,
        paint,
    });
    (out.size, out.placed)
}

/// A drawer's content (`DrawerOptions::child`) in the drawer's `panel`, as tall as the screen: its boxes.
pub fn draw_drawer_child(cx: &SlotCx, child: &Node, panel: Rect) -> Vec<Placed> {
    use crate::render::layout::Constraints;
    let dp = |v: f32| v as f64 / cx.s as f64;
    // Drawer: its child gets the drawer's width and the screen's height (Drawer › ConstrainedBox › child).
    let constraints = Constraints::new(dp(panel.width()), dp(panel.width()), 0.0, dp(panel.height()));
    let clip = cx.painter.with_clip_rect(panel.intersect(cx.painter.clip_rect()));
    let cx = SlotCx { painter: clip, ..*cx };
    draw_slot(&cx, child, constraints, panel.min, true).1
}

#[derive(Clone, Copy)]
pub struct ScreenChrome {
    pub frame: bool,
    pub status_bar: bool,
    /// PreviewQuickToggles "safe_area" (0x2808cc0): off draws the page without its safe area.
    pub safe_area: bool,
}

pub struct ScreenArgs<'a> {
    /// Editor-only visual controls; None retains the running app's settings.
    pub chrome: Option<ScreenChrome>,
    pub project: &'a Project,
    pub root: &'a Node,
    pub page: Option<&'a Page>,
    pub rt: &'a Runtime,
    pub dark: bool,
    pub preview: bool,
    pub time: f64,
    pub anim_t0: f64,
    pub s: f32,
    pub viewport: Vec2,
    pub scroll: f32,
    pub can_go_back: bool,
    pub device: &'a Device,
}

/// Paint one app screen (a page, or a component on its own) into `screen`.
pub fn draw_screen(painter: &Painter, screen: Rect, a: &ScreenArgs) -> ScreenOut {
    let s = a.s;
    let mut out = ScreenOut { placed: vec![], body: Rect::NOTHING, content_h: 0.0, back_button: None, nav: vec![], fab: None, app_bar: None, drawer_button: None, end_drawer_button: None, rows: vec![], errors: vec![], overflows: vec![], hits: vec![], slots: vec![] };
    let theme_color = |n: &str| crate::render::c32(a.project.theme.color(n, a.dark));
    let resolve = |c: &ColorRef| match c {
        ColorRef::Theme(n) => theme_color(n),
        ColorRef::Custom(v) => crate::render::c32(*v),
        ColorRef::None => Color32::TRANSPARENT,
    };
    let framed = a.chrome.is_none_or(|chrome| chrome.frame);
    // Without the frame the original's canvas still rounds the screen: about 8 dp measured on
    // its Pixel 9 captures (rubriques20261114/orig/09-finish/19-open-homepage-b-after.png,
    // original-screens20261113/right/calendar/calendar-0.png).
    let rad = if framed { screen_radius(a.device, s) } else if a.device.kind == DeviceKind::Phone { 8.0 * s } else { 0.0 };
    // A component on the editor's canvas keeps the canvas behind it, as in the original.
    let bg = a.page.map(|p| resolve(&p.background)).unwrap_or(if a.chrome.is_some() { Color32::TRANSPARENT } else { theme_color("Primary Background") });
    let mut content_painter = painter.clone();
    if let Some(page) = a.page {
        let opacity = crate::editor::property::opacity::native(&page.opacity, painter.ctx(), egui::Id::new(("page-opacity", page.id)), a.project, a.rt, a.viewport, a.dark, a.preview, a.time);
        content_painter.multiply_opacity(opacity);
    }
    let system_clip = painter.with_clip_rect(screen.intersect(painter.clip_rect()));
    let painter = &content_painter;
    painter.rect_filled(screen, CornerRadius::same(rad.min(255.0) as u8), bg);
    let clip = painter.with_clip_rect(screen.intersect(painter.clip_rect()));

    let phone = a.device.kind == DeviceKind::Phone;
    // PreviewQuickToggles.build (0x28090cc) only offers "system UI" while the device frame is on,
    // and the original's frameless captures show no status bar (its inset follows the safe area).
    let show_status = a.chrome.map(|chrome| chrome.status_bar && chrome.frame)
        .unwrap_or_else(|| setting::display::STATUS_BAR.on(a.project));
    // The top system region: the preset's safe area in portrait (safe_insets), else the older
    // estimates. Its safe-area toggle keeps it without the frame: rubriques capture
    // calendar-0.png (frame off, safe area on) shows a 110 dp app bar = 54 + 56.
    let portrait = a.viewport.y >= a.viewport.x;
    let (system_top, system_bottom) = system_insets(a.device, portrait);
    let keeps_inset = show_status || a.chrome.is_some_and(|chrome| chrome.safe_area);
    let status_h = if keeps_inset { system_top } else { 0.0 } * s;
    let safe_edges = if a.chrome.is_some_and(|chrome| !chrome.safe_area) { SafeAreaEdges::all(false) }
        else { a.page.map(|page| page.effective_safe_area_edges()).unwrap_or(SafeAreaEdges::all(false)) };
    let mut top = screen.top() + if safe_edges.top || a.page.is_some_and(|page| page.app_bar.is_some()) { status_h } else { 0.0 };
    let mut status_on_dark = false;

    // App bar
    if let Some(page) = a.page {
        if let Some(ab) = &page.app_bar {
            // The bar's own Toolbar Height (or AppBar Height) when set — 0 leaves only the status
            // bar in its colour — else the App Bar settings' height.
            // Its bottom section and a collapsible bar's expanded height too (crate::editor::property::app_bar::canvas_heights).
            let (h, bottom_h) = crate::editor::property::app_bar::canvas_heights(ab, crate::setting::visual::number(a.project, &setting::appbar::HEIGHT, 56.0, 40.0, 120.0), a.viewport.y);
            let (h, bottom_h) = (h * s, bottom_h * s);
            let bar = Rect::from_min_max(screen.min, pos2(screen.right(), screen.top() + status_h + h + bottom_h));
            let fill = resolve(&ab.fill);
            let mut r = CornerRadius::ZERO;
            r.nw = rad.min(255.0) as u8;
            r.ne = rad.min(255.0) as u8;
            if ab.elevation > 0.0 {
                let sh = egui::epaint::Shadow { offset: [0, (ab.elevation * s) as i8], blur: (ab.elevation * 3.0 * s) as u8, spread: 0, color: Color32::from_black_alpha(40) };
                clip.add(sh.as_shape(bar, r));
            }
            clip.rect_filled(bar, r, fill);
            // Add Background Widget: its Image behind the toolbar (30-background-widget-on).
            crate::editor::property::app_bar::paint_background(&clip, ab, bar, r);
            status_on_dark = fill.r() as u32 + fill.g() as u32 + fill.b() as u32 <= 3 * 160;
            let tc = resolve(&ab.text_color);
            let row = Rect::from_min_max(pos2(screen.left(), bar.top() + status_h), pos2(screen.right(), bar.top() + status_h + h));
            // Edit in UI Builder: the background alone.
            let toolbar = !ab.options.edit_background || ab.options.background.is_none();
            let mut x = row.left() + 16.0 * s;
            let back_style = setting::appbar::BACK.get(a.project);
            // A Leading widget takes the default button's place (Flutter's AppBar: `leading` before
            // `automaticallyImplyLeading`).
            let own_leading = ab.leading.is_some() && toolbar;
            let show_back = toolbar && !own_leading && back_style != "Hidden" && (ab.back_button || (a.preview && a.can_go_back));
            let slot_cx = SlotCx { project: a.project, rt: a.rt, painter: clip.clone(), dark: a.dark, s, preview: a.preview, time: a.time, viewport: a.viewport, device: a.device };
            let row_dp = row.height() as f64 / s as f64;
            if let Some(leading) = ab.leading.as_deref().filter(|_| toolbar) {
                // NavigationToolbar: the leading 56 wide (leadingWidth), as tall as the toolbar.
                let c = crate::render::layout::Constraints::new(56.0, 56.0, row_dp, row_dp);
                out.slots.extend(draw_slot(&slot_cx, leading, c, row.left_top(), true).1);
                x += 56.0 * s;
            }
            // The Actions at the toolbar's end, side by side, each as tall as the toolbar (a Row, stretched).
            let mut actions_left = row.right();
            if toolbar && !ab.actions.is_empty() {
                let c = crate::render::layout::Constraints::new(0.0, f64::INFINITY, row_dp, row_dp);
                let widths: Vec<f32> = ab.actions.iter().map(|n| draw_slot(&slot_cx, n, c, row.left_top(), false).0.w as f32 * s).collect();
                actions_left = row.right() - widths.iter().sum::<f32>();
                let mut at = actions_left;
                for (n, w) in ab.actions.iter().zip(&widths) {
                    out.slots.extend(draw_slot(&slot_cx, n, c, pos2(at, row.top()), true).1);
                    at += w;
                }
            }
            // The Drawer's menu button only with Show Default Button (the original writes automaticallyImplyLeading:
            // false without it: 67-drawer/03-hide-drawer); the EndDrawer's always (68-enddrawer/02-hide-drawer).
            if page.drawer && !show_back && !own_leading && toolbar && ab.back_button {
                let b = Rect::from_center_size(pos2(x + 12.0 * s, row.center().y), Vec2::splat(40.0 * s));
                clip.text(b.center(), Align2::CENTER_CENTER, icon_glyph("menu"), crate::editor::property::icon_picker::font("menu", 24.0 * s), tc);
                out.drawer_button = Some(b);
                x += 56.0 * s;
            }
            if page.end_drawer && ab.actions.is_empty() {
                let b = Rect::from_center_size(pos2(row.right() - 28.0 * s, row.center().y), Vec2::splat(40.0 * s));
                clip.text(b.center(), Align2::CENTER_CENTER, icon_glyph("menu"), crate::editor::property::icon_picker::font("menu", 24.0 * s), Color32::WHITE);
                out.end_drawer_button = Some(b);
            }
            if show_back {
                let b = Rect::from_center_size(pos2(x + 12.0 * s, row.center().y), Vec2::splat(40.0 * s));
                // Default Button Color first (AppointmentDetailPage: Primary Text).
                let icon_color = if ab.button_color != ColorRef::None { resolve(&ab.button_color) }
                    else if setting::appbar::ICON_COLOR.is_set(a.project) { crate::setting::visual::color(a.project, &setting::appbar::ICON_COLOR, "#FFFFFF") } else { tc };
                // The default back button as the original's builder draws it on this Mac: the
                // 24 dp "arrow_back_ios_new" chevron, centred 28 dp in (AppointmentDetailPage and
                // BookingPage captures, 2026-11-15).
                if back_style == "Chevron" {
                    clip.text(b.center(), Align2::CENTER_CENTER, "‹", FontId::proportional(24.0 * s), icon_color);
                } else {
                    clip.text(b.center(), Align2::CENTER_CENTER, icon_glyph("arrow_back_ios_new"), crate::editor::property::icon_picker::font("arrow_back_ios_new", 24.0 * s), icon_color);
                }
                out.back_button = Some(b);
                // Flutter's toolbar: a 56 dp leading slot, then 16 dp before the title — the
                // original's title starts 72 dp in (AppointmentDetailPage capture, 2026-11-15).
                x += 56.0 * s;
            }
            // Centred, after the leading button, or in its flexible space (crate::editor::property::app_bar::title_anchor).
            let (at, align) = crate::editor::property::app_bar::title_anchor(ab, row, bar, x, s);
            let other_title = ab.title_widget.as_deref().filter(|t| t.kind != Kind::Text);
            if let (true, Some(title)) = (toolbar, other_title) {
                // A title that isn't a Text (a Row with a logo and a name, a Column): laid out as the toolbar's middle,
                // between the leading and the actions, in its own size.
                let room = if ab.center_title { (row.width() - 2.0 * (x - row.left()).max(row.right() - actions_left)).max(0.0) } else { (actions_left - x - 16.0 * s).max(0.0) };
                let c = crate::render::layout::Constraints::new(0.0, room as f64 / s as f64, 0.0, row_dp);
                let size = draw_slot(&slot_cx, title, c, row.left_top(), false).0;
                let size = vec2(size.w as f32 * s, size.h as f32 * s);
                let origin = align.anchor_size(at, size).min;
                out.slots.extend(draw_slot(&slot_cx, title, c, origin, true).1);
                clip.ctx().data_mut(|d| d.insert_temp(egui::Id::new(("app_bar_title_rect", page.id)), Rect::NOTHING));
            } else if toolbar {
                // The title is a Text widget (crate::editor::property::app_bar_title): its own style, colour, shadows…; « [Text Widget] »
                // while empty. Its box is kept for the canvas to select it.
                let drawn = crate::editor::property::app_bar_title::paint(&clip, a.project, ab, at, align, s, a.dark, tc);
                clip.ctx().data_mut(|d| d.insert_temp(egui::Id::new(("app_bar_title_rect", page.id)), drawn.unwrap_or(Rect::NOTHING)));
            }
            // The Bottom slot's widget under the toolbar, in its Bottom Height.
            if let Some(bottom) = ab.bottom.as_deref().filter(|_| bottom_h > 0.0) {
                let area = Rect::from_min_max(pos2(screen.left(), row.bottom()), pos2(screen.right(), row.bottom() + bottom_h));
                let c = crate::render::layout::Constraints::new(area.width() as f64 / s as f64, area.width() as f64 / s as f64, 0.0, area.height() as f64 / s as f64);
                out.slots.extend(draw_slot(&slot_cx, bottom, c, area.min, true).1);
            }
            out.app_bar = Some(bar);
            top = bar.bottom();
        }
    }

    // Status bar
    if a.page.is_some() && show_status && status_h > 0.0 {
        let clip = &system_clip;
        let sc = if status_on_dark || (a.dark && a.page.map(|p| p.app_bar.is_none()).unwrap_or(false)) { Color32::WHITE } else { Color32::from_gray(20) };
        let sy = screen.top() + status_h * 0.55;
        let sf = FontId::new(15.0 * s, bold_family());
        // The original's mock status bar always reads 5:13 with a 76 % battery
        // (builder tour videos and capture 250, two different projects).
        clip.text(pos2(screen.left() + 34.0 * s, sy), Align2::LEFT_CENTER, "5:13", sf, sc);
        // signal, wifi, battery
        let bx = screen.right() - 32.0 * s;
        let bat = Rect::from_center_size(pos2(bx, sy), vec2(25.0 * s, 13.0 * s));
        let level = 0.76;
        clip.rect_filled(bat, CornerRadius::same((4.0 * s) as u8), sc.gamma_multiply(0.4));
        clip.rect_filled(Rect::from_min_size(bat.min, vec2(bat.width() * level, bat.height())), CornerRadius { nw: (4.0 * s) as u8, sw: (4.0 * s) as u8, ne: 0, se: 0 }, sc);
        clip.rect_filled(Rect::from_center_size(pos2(bat.right() + 2.0 * s, sy), vec2(2.0 * s, 5.0 * s)), CornerRadius::same(1), sc.gamma_multiply(0.4));
        let digits = if sc == Color32::WHITE { Color32::from_gray(20) } else { Color32::WHITE };
        clip.text(bat.center(), Align2::CENTER_CENTER, "76", FontId::new(10.0 * s, bold_family()), digits);
        for i in 0..4 {
            let h = (4.0 + i as f32 * 2.5) * s;
            clip.rect_filled(
                Rect::from_min_size(pos2(bx - 50.0 * s + i as f32 * 4.5 * s, sy + 5.0 * s - h), vec2(3.0 * s, h)),
                CornerRadius::same(1),
                sc,
            );
        }
        clip.text(pos2(bx - 22.0 * s, sy), Align2::CENTER_CENTER, crate::render::nav_icons::glyph("wifi").to_string(), crate::render::nav_icons::font(15.0 * s), sc);
    }

    // Bottom nav bar
    let mut bottom = screen.bottom();
    let nav_pages: Vec<&Page> = if a.project.show_nav_bar
        && crate::setting::general::nav_bar_settings::nav_visibility(a.project).allows(a.project.theme.breakpoints, a.viewport.x)
        && a.page.map(|p| p.nav_item.is_some()).unwrap_or(false) {
        crate::setting::visual::nav_pages(a.project)
    } else {
        vec![]
    };
    let nav_component = if nav_pages.len() >= 2 { crate::setting::general::nav_bar_component::nav_bar_component(a.project) } else { None };
    if let Some(component) = nav_component {
        // Custom Nav Bar Component: the component in the nav bar colour, selectedIndex = this page.
        let inset = if phone { 20.0 } else { 4.0 };
        let index = nav_pages.iter().position(|p| Some(p.id) == a.page.map(|pg| pg.id)).unwrap_or(0);
        let mut runtime = a.rt.clone();
        runtime.constants.insert(format!("component.{}.parameter.selectedIndex", component.id), index.to_string());
        let mut r = Renderer::new(a.project, &runtime, clip.clone(), a.dark, s, a.preview, a.time);
        r.viewport = a.viewport;
        // Laid out by the exact engine at the screen's width, at most 240 high, then drawn at that size.
        use crate::render::layout::{Constraints, Size};
        let dp = |v: f32| v as f64 / s as f64;
        let root_args = |constraints: Constraints, origin: egui::Pos2, paint: bool| crate::render::layout::canvas::RootArgs {
            constraints,
            media: crate::render::layout::Media { size: Size::new(a.viewport.x as f64, a.viewport.y as f64), padding: crate::render::layout::Edges::ZERO, text_scale: runtime.text_scale.unwrap_or(1.0) as f64 },
            platform: crate::render::layout::Platform::of_device(a.device.name),
            mode: if a.preview { crate::render::layout::Mode::Exact } else { crate::render::layout::Mode::Builder },
            depth: 0,
            origin,
            screen: screen.min,
            paint,
        };
        let measured = crate::render::layout::canvas::draw_root(&mut r, &component.root, &root_args(Constraints::loose(Size::new(dp(screen.width()), 240.0)), screen.min, false)).size;
        let size = vec2(measured.w as f32 * s, measured.h as f32 * s);
        let h = size.y + inset * s;
        let bar = Rect::from_min_max(pos2(screen.left(), screen.bottom() - h), screen.max);
        let mut corners = CornerRadius::ZERO;
        corners.sw = rad.min(255.0) as u8;
        corners.se = rad.min(255.0) as u8;
        if !setting::navbar::COMPONENT_BACKGROUND.is_blank(a.project) {
            clip.rect_filled(bar, corners, crate::setting::visual::color(a.project, &setting::navbar::COMPONENT_BACKGROUND, ""));
        }
        let content = Rect::from_min_size(bar.min, vec2(screen.width(), size.y));
        crate::render::layout::canvas::draw_root(&mut r, &component.root, &root_args(Constraints::tight(Size::new(dp(content.width()), measured.h)), content.min, true));
        let cell = content.width() / nav_pages.len() as f32;
        out.nav = nav_pages.iter().enumerate()
            .map(|(i, p)| (p.id, Rect::from_min_size(pos2(content.left() + i as f32 * cell, content.top()), vec2(cell, content.height()))))
            .collect();
        bottom = bar.top();
    } else if nav_pages.len() >= 2 {
        // The bottom inset only with the safe area (the original's canvas with it off, VocoStar
        // UserVocals capture: the bar reaches the bottom edge).
        let inset = if !safe_edges.bottom { 0.0 } else if phone { system_bottom } else { 4.0 };
        let h = (crate::setting::visual::nav_bar_height(a.project) + inset) * s;
        let bar = Rect::from_min_max(pos2(screen.left(), screen.bottom() - h), screen.max);
        let mut r = CornerRadius::ZERO;
        r.sw = rad.min(255.0) as u8;
        r.se = rad.min(255.0) as u8;
        clip.rect_filled(bar, r, theme_color("Secondary Background"));
        clip.line_segment([bar.left_top(), bar.right_top()], Stroke::new(1.0, theme_color("Alternate")));
        let nav_rect = Rect::from_min_max(bar.min, bar.max - vec2(0.0, inset*s));
        out.nav = crate::setting::visual::paint_nav(&clip, nav_rect, a.project, a.page.map(|pg| pg.id).unwrap_or(0), s);
        bottom = bar.top();
    }
    if phone && safe_edges.bottom && nav_pages.len() < 2 {
        // The preset's bottom inset: 24 dp on the Pixel 9, where calendar-0.png (safe area on)
        // stops the page 24 dp above the bottom edge.
        bottom -= system_bottom * s;
    }

    // Body
    let body = Rect::from_min_max(pos2(screen.left(), top), pos2(screen.right(), bottom.max(top)));
    out.body = body;
    let body_painter = clip.with_clip_rect(body.intersect(clip.clip_rect()));
    let mut runtime = a.rt.clone();
    if let Some(page) = a.page {
        for value in &page.state { runtime.page_state.entry(value.name.clone()).or_insert_with(|| value.default.clone()); }
        for value in &page.params { runtime.constants.entry(format!("parameter.{}", value.name)).or_insert_with(|| value.default.clone()); }
    }
    let mut r = Renderer::new(a.project, &runtime, body_painter, a.dark, s, a.preview, a.time);
    r.viewport = a.viewport;
    r.backdrop = Some(bg);
    r.anim_t0 = a.anim_t0;
    {
        // The exact engine (doc/phase5/conception_mise_en_page.md § 3.8): a page's body gets the Scaffold's loose
        // constraints and never scrolls (what doesn't fit overflows, as in the app); a component on its own gets the
        // device's width and an unbounded height, its frame scrolling when taller than the window.
        use crate::render::layout::{Constraints, Edges, Size};
        let dp = |v: f32| v as f64 / s as f64;
        let (constraints, origin) = if a.page.is_some() {
            (Constraints::loose(Size::new(dp(body.width()), dp(body.height()))), body.min)
        } else {
            (Constraints::new(0.0, dp(body.width()), 0.0, f64::INFINITY), body.min - vec2(0.0, a.scroll))
        };
        // MediaQuery.padding: what the page's SafeArea doesn't take.
        let unsafe_top = if a.page.is_some_and(|p| p.app_bar.is_none()) && !safe_edges.top { dp(status_h) } else { 0.0 };
        let media = crate::render::layout::Media {
            size: Size::new(a.viewport.x as f64, a.viewport.y as f64),
            padding: Edges::ltrb(0.0, unsafe_top, 0.0, 0.0),
            text_scale: runtime.text_scale.unwrap_or(1.0) as f64,
        };
        let root_out = crate::render::layout::canvas::draw_root(&mut r, a.root, &crate::render::layout::canvas::RootArgs {
            constraints,
            media,
            platform: crate::render::layout::Platform::of_device(a.device.name),
            mode: if a.preview { crate::render::layout::Mode::Exact } else { crate::render::layout::Mode::Builder },
            depth: 0,
            origin,
            screen: screen.min,
            paint: true,
        });
        out.content_h = if a.page.is_some() { body.height() } else { root_out.size.h as f32 * s };
        out.placed = root_out.placed;
        out.rows = root_out.rows;
        out.errors = root_out.errors;
        out.overflows = root_out.overflows;
        out.hits = root_out.hits;
    }

    // Home indicator and dynamic island
    if framed && phone && a.page.is_some() {
        let ind = Rect::from_center_size(pos2(screen.center().x, screen.bottom() - 9.0 * s), vec2(130.0 * s, 5.0 * s));
        system_clip.rect_filled(ind, CornerRadius::same(3), if a.dark { Color32::from_gray(220) } else { Color32::from_gray(25) });
    }
    if framed && a.device.island && phone {
        let isl = Rect::from_center_size(pos2(screen.center().x, screen.top() + 22.0 * s), vec2(118.0 * s, 34.0 * s));
        system_clip.rect_filled(isl, CornerRadius::same((17.0 * s) as u8), Color32::BLACK);
    }

    // Floating action button
    if let Some(page) = a.page {
        // Round, in its colour, its Icon centred (crate::editor::left::page_elements, 66-fab/01-ajout).
        if let Some(f) = crate::editor::left::page_elements::paint_fab(&clip, body, s, page, a.project, a.dark) { out.fab = Some(f); }
    }
    out
}

#[cfg(test)]
mod scaffold_tests {
    use super::*;

    fn body(project: &Project) -> Rect {
        let ctx = egui::Context::default();
        crate::setup_style(&ctx);
        let mut body = Rect::NOTHING;
        let _ = ctx.run(egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(402.0, 874.0))), ..Default::default() }, |ctx| {
            let page = &project.pages[0];
            body = draw_screen(&ctx.layer_painter(egui::LayerId::background()), Rect::from_min_size(egui::Pos2::ZERO, vec2(402.0, 874.0)), &ScreenArgs {
                chrome: None,
                project, root: &page.root, page: Some(page), rt: &Runtime::default(), dark: false,
                s: 1.0, scroll: 0.0, preview: true, time: 0.0, anim_t0: 0.0,
                viewport: vec2(402.0, 874.0), can_go_back: false, device: &DEVICES[0],
            }).body;
        });
        body
    }

    #[test]
    fn safe_area_affects_canvas_and_keeps_appbar_insets() {
        let mut project = Project::blank("Safe Area");
        project.pages[0].app_bar = None;
        let safe = body(&project);
        project.pages[0].safe_area = false;
        let edge = body(&project);
        assert!(edge.top() < safe.top(), "Safe Area switch does not change the body top");
        assert!(edge.bottom() > safe.bottom(), "Safe Area switch does not change the body bottom");
        assert_eq!(edge, Rect::from_min_size(egui::Pos2::ZERO, vec2(402.0, 874.0)));
        project.pages[0].app_bar = Some(AppBar::default());
        let appbar_edge = body(&project);
        project.pages[0].safe_area = true;
        let appbar_safe = body(&project);
        assert_eq!(appbar_edge.top(), appbar_safe.top(), "AppBar still consumes its own system inset");
        assert!(appbar_edge.bottom() > appbar_safe.bottom());
    }

    #[test]
    fn independent_top_and_bottom_control_canvas_insets_and_override_uniform_flag() {
        let mut project = Project::blank("Independent Safe Area");
        project.pages[0].app_bar = None;
        project.pages[0].safe_area = false;
        project.pages[0].safe_area_edges = Some(SafeAreaEdges::all(true));
        let safe = body(&project);
        project.pages[0].safe_area_edges.as_mut().unwrap().top = false;
        let no_top = body(&project);
        assert_eq!(no_top.top(), 0.0);
        assert_eq!(no_top.bottom(), safe.bottom());
        project.pages[0].safe_area_edges.as_mut().unwrap().bottom = false;
        assert_eq!(body(&project), Rect::from_min_size(egui::Pos2::ZERO, vec2(402.0, 874.0)));
    }
}
