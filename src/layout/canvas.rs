//! The exact engine in the canvas (conception § 3.8, § 3.19): a page body or a component laid out and drawn with it
//! (`draw_root`), and any node outside a page (`measure`, `draw_in`, `component_size`: a component edited on its own,
//! the thumbnails and previews that draw a widget, the children a reserved content draws in its cells).

use super::build::{BuildCx, Media, Mode, Platform};
use super::geom::{Constraints, Edges, Size};
use super::legacy::Measurer;
use super::LayoutError;
use crate::model::Node;
use crate::render::{Placed, Renderer};

/// The renderer of the frame as the measurer of what the old canvas still measures: the builder's hints and the
/// reserved content whose size is the old canvas' (`layout::legacy`), its zoom `s` divided out.
struct RendererMeasurer<'r, 'a> {
    r: &'r mut Renderer<'a>,
}

impl Measurer for RendererMeasurer<'_, '_> {
    fn legacy_size(&mut self, node: &Node, max_w: f64, max_h: f64) -> Size {
        let s = self.r.s;
        let v = super::legacy::measure::size(self.r, node, (max_w * s as f64) as f32, (max_h * s as f64) as f32);
        Size::new(v.x as f64 / s as f64, v.y as f64 / s as f64)
    }
    fn hint_size(&mut self, node: &Node, max_w: f64) -> Option<Size> {
        let s = self.r.s;
        self.r.hint_size(node, (max_w * s as f64) as f32).map(|v| Size::new(v.x as f64 / s as f64, v.y as f64 / s as f64))
    }
}

/// What a root drawn by the new engine leaves: its size (dp), the `Placed` of its nodes, the T6 rows and the
/// constraint errors.
pub struct RootOut {
    pub size: Size,
    pub placed: Vec<Placed>,
    pub rows: Vec<super::dump::Row>,
    pub errors: Vec<LayoutError>,
    /// The tap regions of the preview (`BuildCx::hits`) on the screen, cut to the scroll views around them.
    pub hits: Vec<(u64, i64, egui::Rect)>,
}

/// Where and how a root is laid out.
pub struct RootArgs {
    pub constraints: Constraints,
    pub media: Media,
    pub platform: Platform,
    pub mode: Mode,
    pub depth: usize,
    /// The root's top left on the screen (points).
    pub origin: egui::Pos2,
    /// The screen's top left (points), for the T6 rows.
    pub screen: egui::Pos2,
    /// Lay out only (a size asked for), nothing drawn.
    pub paint: bool,
}

/// Builds, lays out and (unless `paint` is off) draws `root` with the renderer's painter and zoom.
pub fn draw_root(r: &mut Renderer, root: &Node, a: &RootArgs) -> RootOut {
    let project = r.project;
    let rt = r.rt;
    let engine = super::text::app::engine();
    watch_fonts(r.painter.ctx());
    let mut cx = BuildCx::new(project, rt, a.media, a.platform, a.mode, r.dark, &*engine, r.painter.ctx().clone());
    cx.time = r.time;
    cx.anim_t0 = r.anim_t0;
    let top = super::wrap::node(&mut cx, root, false).expect("a root is always lowered");
    super::fill_origins(&mut cx.tree, top);
    let size = {
        let mut m = RendererMeasurer { r: &mut *r };
        super::legacy::with_measurer(&mut m, || super::layout_root(&mut cx.tree, top, a.constraints))
    };
    let s = r.s;
    let mut placed = super::paint::placed(&cx, a.origin, s, a.depth);
    if a.paint {
        let list = super::paint::display_list(&cx, top);
        // What a reserved content draws through the engine again (a table's cells) comes after.
        let before = r.out.len();
        super::paint::paint_egui(&list, r, a.origin);
        placed.extend(r.out.drain(before..));
    }
    let offset = egui::vec2((a.origin.x - a.screen.x) / s, (a.origin.y - a.screen.y) / s);
    let rows = super::dump::rows(&cx, (offset.x as f64, offset.y as f64));
    let hits = cx.hits.iter().map(|(node, value, b)| {
        let mut r = cx.tree.global_rect(*b);
        if let Some(c) = super::paint::scroll_clip(&cx, *b) {
            let (x0, y0) = (r.x.max(c.x), r.y.max(c.y));
            r = super::geom::Rect::new(x0, y0, (r.right().min(c.right()) - x0).max(0.0), (r.bottom().min(c.bottom()) - y0).max(0.0));
        }
        let rect = egui::Rect::from_min_size(a.origin + egui::vec2(r.x as f32 * s, r.y as f32 * s), egui::vec2(r.w as f32 * s, r.h as f32 * s));
        (*node, *value, rect)
    }).collect();
    RootOut { size, placed, rows, errors: cx.tree.errors.clone(), hits }
}

/// A font downloaded in the background asks this context for a frame when it lands (`text_engine::fonts`).
fn watch_fonts(ctx: &egui::Context) {
    static CTX: std::sync::Mutex<Option<egui::Context>> = std::sync::Mutex::new(None);
    static HOOK: std::sync::Once = std::sync::Once::new();
    HOOK.call_once(|| {
        crate::text_engine::fonts::on_ready(|| {
            if let Some(c) = CTX.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
                c.request_repaint();
            }
        })
    });
    *CTX.lock().unwrap_or_else(|e| e.into_inner()) = Some(ctx.clone());
}

/// The media of a node drawn outside a page: the renderer's viewport, no system padding.
fn media(r: &Renderer) -> Media {
    Media {
        size: Size::new(r.viewport.x as f64, r.viewport.y as f64),
        padding: Edges::ZERO,
        text_scale: r.rt.text_scale.unwrap_or(1.0) as f64,
    }
}

fn mode(r: &Renderer) -> Mode {
    if r.preview {
        Mode::Exact
    } else {
        Mode::Builder
    }
}

/// `n` laid out in loose room of `max_w` × `max_h` points (`Renderer::size`): its size in points.
pub fn measure(r: &mut Renderer, n: &Node, max_w: f32, max_h: f32) -> egui::Vec2 {
    let s = r.s;
    let args = RootArgs {
        constraints: Constraints::loose(Size::new(max_w as f64 / s as f64, max_h as f64 / s as f64)),
        media: media(r),
        platform: Platform::Android,
        mode: mode(r),
        depth: 0,
        origin: egui::Pos2::ZERO,
        screen: egui::Pos2::ZERO,
        paint: false,
    };
    let out = draw_root(r, n, &args);
    egui::vec2(out.size.w as f32 * s, out.size.h as f32 * s)
}

/// `n` laid out at the size of `rect` (tight: the caller decided it) and drawn there (`Renderer::draw`), its
/// `Placed` added to the renderer's.
pub fn draw_in(r: &mut Renderer, n: &Node, rect: egui::Rect, depth: usize) {
    let s = r.s;
    let args = RootArgs {
        constraints: Constraints::tight(Size::new(rect.width() as f64 / s as f64, rect.height() as f64 / s as f64)),
        media: media(r),
        platform: Platform::Android,
        mode: mode(r),
        depth,
        origin: rect.min,
        screen: rect.min,
        paint: true,
    };
    let out = draw_root(r, n, &args);
    r.out.extend(out.placed);
}

/// A component edited on its own: its size at the device's width, unbounded in height (conception § 3.8).
pub fn component_size(r: &mut Renderer, root: &Node, device: egui::Vec2, platform: Platform) -> egui::Vec2 {
    let s = r.s;
    let args = RootArgs {
        constraints: Constraints::new(0.0, device.x as f64, 0.0, f64::INFINITY),
        media: media(r),
        platform,
        mode: mode(r),
        depth: 0,
        origin: egui::Pos2::ZERO,
        screen: egui::Pos2::ZERO,
        paint: false,
    };
    let out = draw_root(r, root, &args);
    egui::vec2(out.size.w as f32 * s, out.size.h as f32 * s)
}

/// Runs `f` (the old canvas measuring a reserved content, `layout::reserved`). Since step 8 nothing is routed
/// between two engines any more: kept so `layout::reserved` stays as the reserved-content work left it.
pub fn unrouted<R>(_id: u64, f: impl FnOnce() -> R) -> R {
    f()
}
