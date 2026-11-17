//! The boxes of a page for T6 (conception § 3.10): `[{ id, kind, role, rect }]` in dp from the screen's top left,
//! one row per node and role — `outer`, the outermost box of its chain (what `tester.getRect(find.byKey(…))`
//! gives on the exported `KeyedSubtree`), and `own`, the widget's own top box (inside its padding and `Align`);
//! `rect` is `[x, y, w, h]` (golden/canvas/README.md « Boîtes »: per id, the comparator takes the largest box whose
//! role isn't `wrapper`, so the `outer` one). The command line writes it: `--layout-dump <project.json> <page> --device <name>
//! [--out <file>]`, with the exact canvas on and the page as the running app shows it (Exact mode).

use super::build::BuildCx;
use serde_json::{json, Value};

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub id: u64,
    pub kind: &'static str,
    pub role: &'static str,
    /// x, y, w, h in dp from the screen's top left.
    pub rect: [f64; 4],
}

impl Row {
    pub fn json(&self) -> Value {
        json!({ "id": self.id, "kind": self.kind, "role": self.role, "rect": self.rect })
    }
}

/// The rows of the nodes the new engine built, `offset` being the root's position on the screen (dp).
pub fn rows(cx: &BuildCx, offset: (f64, f64)) -> Vec<Row> {
    let mut out = Vec::new();
    for n in &cx.nodes {
        for (role, b) in [("outer", n.outer), ("own", n.own)] {
            let r = get_rect(cx, b);
            out.push(Row { id: n.id, kind: n.kind.label(), role, rect: [offset.0 + r.x, offset.1 + r.y, r.w, r.h] });
        }
    }
    out
}

/// `tester.getRect`: `Rect.fromPoints` of the box's top-left and bottom-right corners taken to the root
/// (`localToGlobal`), so through the transforms above it (only two corners: a turned box's rectangle is not its
/// bounding box).
pub fn get_rect(cx: &BuildCx, b: super::tree::BoxId) -> super::geom::Rect {
    let size = cx.tree.size(b);
    match cx.tree.transform_to_root(b) {
        None => super::geom::Rect::from_origin_size(cx.tree.global_offset(b), size),
        Some(m) => {
            let a = super::tree::apply(m, super::geom::Offset::ZERO);
            let c = super::tree::apply(m, super::geom::Offset::new(size.w, size.h));
            super::geom::Rect::new(a.x.min(c.x), a.y.min(c.y), (c.x - a.x).abs(), (c.y - a.y).abs())
        }
    }
}

pub fn to_json(rows: &[Row]) -> String {
    serde_json::to_string_pretty(&Value::Array(rows.iter().map(Row::json).collect())).unwrap_or_default()
}

/// `--layout-dump`: the page of the project drawn once off screen on the device, at zoom 1, in Exact mode.
pub fn page(project: &crate::model::Project, page: &str, device: &str) -> Result<Vec<Row>, String> {
    let page = project.pages.iter().find(|p| p.name == page || p.id.to_string() == page).ok_or_else(|| format!("no page « {page} »"))?;
    let device = *crate::screen::DEVICES.iter().find(|d| d.name == device).ok_or_else(|| format!("no device « {device} »"))?;
    page_on(project, page, &device)
}

/// The page's rows on a device (T6 gives its own, of the case's size).
pub fn page_on(project: &crate::model::Project, page: &crate::model::Page, device: &crate::screen::Device) -> Result<Vec<Row>, String> {
    use crate::screen::{ScreenArgs, ScreenChrome};
    let size = crate::screen::device_size(device, false);
    let ctx = egui::Context::default();
    crate::setup_style(&ctx);
    let mut rt = crate::canvas::editor_runtime(project);
    rt.text_scale = Some(1.0);
    rt.exact_canvas = true;
    // One pass, so fonts are downloaded on the spot rather than in the background.
    crate::text_engine::fonts::set_blocking(true);
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
    let mut rows = None;
    // Fonts set in one pass apply from the next.
    for _ in 0..3 {
        let mut input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
        input.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(1.0);
        let _ = ctx.run(input, |ctx| {
            let painter = ctx.layer_painter(egui::LayerId::background());
            let out = crate::screen::draw_screen(&painter, screen, &ScreenArgs {
                chrome: Some(ScreenChrome { frame: false, status_bar: false, safe_area: true }),
                project, root: &page.root, page: Some(page), rt: &rt, dark: false, preview: true, time: 0.0, anim_t0: 0.0,
                s: 1.0, viewport: size, scroll: 0.0, can_go_back: false, device,
            });
            rows = out.exact_rows;
        });
    }
    rows.ok_or_else(|| "the exact canvas drew nothing".to_string())
}
