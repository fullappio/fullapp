//! Phase 5 · the exact layout engine (doc/phase5/conception_mise_en_page.md). Step 1, the core: geometry and
//! `BoxConstraints` (`geom`), the box tree (`tree`), the primitive render boxes ported from Flutter's framework
//! (`prim`), the text engine interface and its test double (`text`), and the compositions of Flutter's own widgets
//! (`compose`). Step 3, the canvas: the lowering of the registry's widgets (`build`, the common wrappers `wrap`, the
//! editor's substitutions `editor`, the widgets' `build` next to their `code()`), the paint step (`paint`), the
//! canvas's entry points (`canvas`), the T6 rows (`dump`). Since step 8 it is the canvas's only layout engine, and it
//! builds and draws the content of package widgets too (`reserved`, `markdown`, `html`, `sketch`).
//!
//! The protocol is Flutter's: a parent gives constraints to each child (`prim::layout`), the child picks a size that
//! satisfies them, the parent writes the child's offset. Logical pixels (dp), `f64`; the zoom only exists at paint.

pub mod anim;
pub mod build;
pub mod canvas;
pub mod compose;
pub mod dump;
pub mod editor;
pub mod forms;
pub mod geom;
pub mod hint;
pub mod html;
pub mod markdown;
pub mod paint;
pub mod paint_skia;
pub mod prim;
pub mod scrolling;
pub mod reserved;
pub mod sketch;
pub mod style;
pub mod text;
pub mod tree;
pub mod wrap;

#[cfg(test)]
mod test;

pub use build::{BuildCx, BuildFn, Media, Mode, Platform};
pub use geom::{Alignment, Axis, Constraints, Edges, Offset, Rect, Size};
pub use prim::{layout_root, Prim};
pub use tree::{BoxId, BoxTree, RBox};

/// A constraint error of Flutter met during layout (conception § 2.10, § 3.8): the message is Flutter's, the box
/// got a deterministic fallback size. The editor hatches it and `diagnostics.rs` reports it.
#[derive(Clone, PartialEq, Debug)]
pub struct LayoutError {
    pub box_id: BoxId,
    /// The project node the box was lowered from, when known.
    pub node: Option<u64>,
    pub message: String,
}

impl LayoutError {
    /// The first sentence of Flutter's message, for a diagnostic.
    pub fn summary(&self) -> String {
        let first = self.message.lines().next().unwrap_or_default();
        match first.find(". ") {
            Some(i) => first[..=i].to_string(),
            None => first.to_string(),
        }
    }
}

/// Every box takes the node of its nearest lowered ancestor (a box inside a widget's composition is that widget's),
/// so that an error deep in a composition names its widget.
pub fn fill_origins(t: &mut BoxTree, root: BoxId) {
    let mut stack = vec![(root, None)];
    while let Some((id, inherited)) = stack.pop() {
        let node = {
            let o = &mut t.node_mut(id).origin;
            if o.node.is_none() {
                o.node = inherited;
                o.role = tree::Role::Wrapper;
            }
            o.node
        };
        for c in t.children(id).to_vec() {
            stack.push((c, node));
        }
    }
}

/// The constraint errors of every page as the app would lay it out (Exact mode, a phone of the device menu, the
/// test text engine, pictures at the size they have when already loaded): (page id, node id, message) —
/// `diagnostics.rs`, which the status bar asks for on every frame. Kept until the project changes (its fingerprint),
/// laid out in a context of this thread that never loads a picture (`media::set_offline`: a fresh context would
/// download every remote picture of the project again, each time).
pub fn diagnose(project: &crate::core::model::Project) -> Vec<(u64, u64, String)> {
    diagnose_keyed(project, crate::export::gen_cache::project_fingerprint(project))
}

/// `diagnose` for a project whose fingerprint (`crate::export::gen_cache::project_fingerprint`) is `key`: the diagnostics
/// compute it once for their checks kept by it.
pub fn diagnose_keyed(project: &crate::core::model::Project, key: u128) -> Vec<(u64, u64, String)> {
    thread_local! {
        static CTX: egui::Context = {
            let ctx = egui::Context::default();
            crate::render::media::set_offline(&ctx);
            ctx
        };
        static LAST: std::cell::RefCell<Option<(u128, Vec<(u64, u64, String)>)>> = const { std::cell::RefCell::new(None) };
    }
    if let Some(found) = LAST.with(|l| l.borrow().as_ref().filter(|(k, _)| *k == key).map(|(_, v)| v.clone())) {
        return found;
    }
    let found = CTX.with(|ctx| diagnose_in(project, ctx));
    LAST.with(|l| *l.borrow_mut() = Some((key, found.clone())));
    found
}

fn diagnose_in(project: &crate::core::model::Project, ctx: &egui::Context) -> Vec<(u64, u64, String)> {
    let device = crate::editor::canvas::screen::DEVICES[0];
    let size = Size::new(device.w as f64, device.h as f64);
    let engine = text::fixed::FixedTextEngine;
    let rt = crate::editor::canvas::editor_runtime(project);
    let mut out = Vec::new();
    for page in &project.pages {
        let media = Media { size, padding: Edges::ZERO, text_scale: 1.0 };
        let mut cx = BuildCx::new(project, &rt, media, Platform::of_device(device.name), Mode::Exact, false, &engine, ctx.clone());
        let Some(root) = wrap::node(&mut cx, &page.root, false) else { continue };
        fill_origins(&mut cx.tree, root);
        // The Scaffold's body: under the status bar and an app bar, loose (`_BodyBoxConstraints`).
        let top = if page.app_bar.is_some() || page.safe_area { 54.0 + if page.app_bar.is_some() { 56.0 } else { 0.0 } } else { 0.0 };
        layout_root(&mut cx.tree, root, Constraints::loose(Size::new(size.w, (size.h - top).max(0.0))));
        for e in &cx.tree.errors {
            if let Some(node) = e.node {
                // The first error of a widget (a box of its composition given an infinite size is often followed by
                // its wrapper's): Flutter, too, reports the first one and paints the rest as it can.
                if !out.iter().any(|(p, n, _)| *p == page.id && *n == node) {
                    out.push((page.id, node, e.summary()));
                }
            }
        }
    }
    out
}

/// Tests: the first page of `project` built and laid out in `mode` (300 × 800, Android, the test font) with the
/// preview's values of `rt`: the text of its paragraphs and the icons it draws, in box order.
#[cfg(test)]
pub fn built_texts_and_icons(project: &crate::core::model::Project, rt: &crate::render::Runtime, mode: Mode) -> (Vec<String>, Vec<String>) {
    let (texts, icons, _) = built_in(&egui::Context::default(), project, rt, mode);
    (texts, icons)
}

/// Tests: [`built_texts_and_icons`] with the media cache of `ctx`, and the names (`origin.flutter`) of the boxes.
#[cfg(test)]
pub fn built_in(ctx: &egui::Context, project: &crate::core::model::Project, rt: &crate::render::Runtime, mode: Mode) -> (Vec<String>, Vec<String>, Vec<&'static str>) {
    let engine = text::fixed::FixedTextEngine;
    let media = Media { size: Size::new(300.0, 800.0), padding: Edges::ZERO, text_scale: 1.0 };
    let mut cx = BuildCx::new(project, rt, media, Platform::Android, mode, false, &engine, ctx.clone());
    let root = project.pages[0].root.clone();
    let top = wrap::node(&mut cx, &root, false).expect("a root is always lowered");
    layout_root(&mut cx.tree, top, Constraints::loose(Size::new(300.0, 800.0)));
    let mut glyphs: Vec<(BoxId, String)> = cx.special.iter().filter_map(|(b, s)| match s {
        build::Special::Glyph { icon, .. } => Some((*b, icon.clone())),
        _ => None,
    }).collect();
    glyphs.sort_by_key(|g| g.0.index());
    let names = cx.tree.nodes.iter().map(|b| b.origin.flutter).collect();
    (text::fixed::texts(&cx.tree), glyphs.into_iter().map(|g| g.1).collect(), names)
}
