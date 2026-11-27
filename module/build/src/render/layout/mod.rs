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

#[derive(Clone, PartialEq, Debug)]
pub struct LayoutError {
    pub box_id: BoxId,
    pub node: Option<u64>,
    pub message: String,
}

impl LayoutError {
    pub fn summary(&self) -> String {
        let first = self.message.lines().next().unwrap_or_default();
        match first.find(". ") {
            Some(i) => first[..=i].to_string(),
            None => first.to_string(),
        }
    }
}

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

pub fn diagnose(project: &crate::core::model::Project) -> Vec<(u64, u64, String)> {
    diagnose_keyed(project, crate::export::gen_cache::project_fingerprint(project))
}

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
        let top = if page.app_bar.is_some() || page.safe_area { 54.0 + if page.app_bar.is_some() { 56.0 } else { 0.0 } } else { 0.0 };
        layout_root(&mut cx.tree, root, Constraints::loose(Size::new(size.w, (size.h - top).max(0.0))));
        for e in &cx.tree.errors {
            if let Some(node) = e.node {
                if !out.iter().any(|(p, n, _)| *p == page.id && *n == node) {
                    out.push((page.id, node, e.summary()));
                }
            }
        }
    }
    out
}

#[cfg(test)]
pub fn built_texts_and_icons(project: &crate::core::model::Project, rt: &crate::render::Runtime, mode: Mode) -> (Vec<String>, Vec<String>) {
    let (texts, icons, _) = built_in(&egui::Context::default(), project, rt, mode);
    (texts, icons)
}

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
