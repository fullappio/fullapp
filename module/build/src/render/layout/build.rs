use super::geom::{Edges, Size};
use super::text::TextEngine;
use super::tree::{BoxId, BoxTree};
use crate::core::model::{Kind, Node, Project};
use crate::render::Runtime;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Exact,
    Builder,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Platform {
    Android,
    Ios,
}

pub const IMAGE_FROM_VARIABLE: &str = "__image_from_variable";

impl Platform {
    pub fn of_device(name: &str) -> Platform {
        if name.starts_with("iPhone") { Platform::Ios } else { Platform::Android }
    }
    pub fn density_adjustment(self) -> super::geom::Offset {
        super::geom::Offset::ZERO
    }
    pub fn tap_target(self) -> Size {
        let d = self.density_adjustment();
        Size::new(48.0 + d.x, 48.0 + d.y)
    }
    pub fn button_constraints(self, min: Size) -> super::geom::Constraints {
        let d = self.density_adjustment();
        super::geom::Constraints { min_w: (min.w + d.x).max(0.0), max_w: f64::INFINITY, min_h: (min.h + d.y).max(0.0), max_h: f64::INFINITY }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Media {
    pub size: Size,
    pub padding: Edges,
    pub text_scale: f64,
}

#[derive(Clone)]
pub enum Special {
    Hint(Rc<Node>),
    EmptyRoot(Rc<Node>),
    Dim,
    Glyph { icon: String, size: f64, color: u32 },
    Image { source: String, fit: crate::core::model::ImageFit, radius: f64 },
    Paint(Rc<Node>, u8),
    Sketch(super::sketch::SketchFn),
}

#[derive(Clone)]
pub struct ComponentScope {
    pub component: u64,
    pub slots: Vec<(String, Node)>,
}

#[derive(Clone, Debug)]
pub struct NodeBoxes {
    pub id: u64,
    pub kind: Kind,
    pub outer: BoxId,
    pub placed: BoxId,
    pub own: BoxId,
    pub depth: usize,
    pub in_component: Option<u64>,
    pub parts: Vec<BoxId>,
}

pub type BuildFn = fn(&mut BuildCx, &Node) -> BoxId;

pub struct BuildCx<'a> {
    pub project: &'a Project,
    pub rt: &'a Runtime,
    pub media: Media,
    pub platform: Platform,
    pub mode: Mode,
    pub dark: bool,
    pub time: f64,
    pub anim_t0: f64,
    pub text: &'a dyn TextEngine,
    pub ctx: egui::Context,
    pub tree: BoxTree,
    pub nodes: Vec<NodeBoxes>,
    pub special: HashMap<BoxId, Special>,
    pub scrolls: HashMap<u64, BoxId>,
    pub parts: Vec<(u64, BoxId)>,
    pub hits: Vec<(u64, i64, BoxId)>,
    pub(crate) depth: usize,
    pub(crate) in_component: Option<u64>,
    pub(crate) components: Vec<ComponentScope>,
    pub text_inherit: super::style::Inherited,
}

impl<'a> BuildCx<'a> {
    #[allow(clippy::too_many_arguments)]
    pub fn new(project: &'a Project, rt: &'a Runtime, media: Media, platform: Platform, mode: Mode, dark: bool, text: &'a dyn TextEngine, ctx: egui::Context) -> BuildCx<'a> {
        BuildCx {
            project, rt, media, platform, mode, dark, time: 0.0, anim_t0: 0.0, text, ctx,
            tree: BoxTree::new(), nodes: Vec::new(), special: HashMap::new(), scrolls: HashMap::new(), parts: Vec::new(), hits: Vec::new(), depth: 0,
            in_component: None, components: Vec::new(), text_inherit: super::style::BODY_MEDIUM,
        }
    }

    pub fn preview(&self) -> bool {
        self.mode == Mode::Exact
    }

    pub fn viewport(&self) -> egui::Vec2 {
        egui::vec2(self.media.size.w as f32, self.media.size.h as f32)
    }

    pub fn child(&mut self, n: &Node) -> BoxId {
        self.depth += 1;
        let b = super::wrap::node(self, n, false);
        self.depth -= 1;
        b.expect("a single child is always lowered")
    }

    pub fn children(&mut self, n: &Node) -> Vec<BoxId> {
        let n = super::editor::generated(self, n);
        self.depth += 1;
        let out = n.children.iter().filter_map(|c| super::wrap::node(self, c, true)).collect();
        self.depth -= 1;
        out
    }

    pub fn resolved(&self, n: &Node) -> Node {
        if n.props.bindings.is_empty() {
            return n.clone();
        }
        let mut r = n.clone();
        let mut props = n.props.clone();
        if self.preview() {
            props.spec.retain(|k, _| !k.starts_with("builder_"));
            let unset: Vec<&crate::core::model::Variable> = props.bindings.values()
                .filter(|b| b.source == crate::core::bindings::Source::AppState)
                .filter_map(|b| self.project.app_state.iter().find(|v| v.name == b.name))
                .filter(|v| self.rt.app_state.get(&v.name).is_none_or(|x| x.trim().is_empty()) && crate::render::initial_value(v) != v.default)
                .collect();
            if !unset.is_empty() {
                let mut rt = self.rt.clone();
                for v in unset { rt.app_state.insert(v.name.clone(), crate::render::initial_value(v)); }
                r.props = crate::core::bindings::resolve_in(&props, Some(self.project), &rt, self.viewport(), self.dark);
                if n.props.bindings.contains_key("image_path") { r.props.spec.insert(IMAGE_FROM_VARIABLE.into(), "1".into()); }
                return r;
            }
        }
        r.props = crate::core::bindings::resolve_in(&props, Some(self.project), self.rt, self.viewport(), self.dark);
        if n.props.bindings.contains_key("image_path") {
            r.props.spec.insert(IMAGE_FROM_VARIABLE.into(), "1".into());
        }
        r
    }

    pub fn scroll_offset(&self, id: u64) -> Option<super::prim::ScrollOffset> {
        use super::prim::ScrollOffset;
        let v = self.rt.vals.get(&id)?;
        Some(match v.scroll_fraction {
            Some(f) => ScrollOffset::Fraction(f as f64),
            None => ScrollOffset::Pixels(v.scroll as f64),
        })
    }

    pub fn part(&mut self, id: u64, b: BoxId) {
        self.parts.push((id, b));
    }

    pub fn scrollable(&mut self, id: u64, b: BoxId) {
        self.scrolls.insert(id, b);
    }

    pub fn color(&self, c: &crate::core::model::ColorRef) -> u32 {
        let v = match c {
            crate::core::model::ColorRef::Theme(name) => self.project.theme.color(name, self.dark),
            crate::core::model::ColorRef::Custom(v) => *v,
            crate::core::model::ColorRef::None => [0, 0, 0, 0],
        };
        argb(v)
    }

    pub fn theme_color(&self, name: &str) -> u32 {
        argb(self.project.theme.color(name, self.dark))
    }

    pub fn dimension(&self, p: &crate::core::model::WidgetProps, key: &str, mode: crate::core::model::SizeMode, value: f32) -> Option<f64> {
        use crate::core::model::SizeMode;
        match mode {
            SizeMode::Auto => None,
            SizeMode::Fill => Some(f64::INFINITY),
            SizeMode::Fixed if p.spec.get(&format!("{key}_unit")).is_some_and(|u| u == "%") => {
                let screen = if key == "width" { self.media.size.w } else { self.media.size.h };
                Some(screen * ((value as f64 / 100.0) * 100.0).round() / 100.0)
            }
            SizeMode::Fixed => Some(value as f64),
        }
    }
}

pub fn argb(v: [u8; 4]) -> u32 {
    (v[3] as u32) << 24 | (v[0] as u32) << 16 | (v[1] as u32) << 8 | v[2] as u32
}
