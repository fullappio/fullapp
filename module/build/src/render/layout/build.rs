//! The lowering's context (conception § 3.3 `BuildCx`): what a widget's `build` reads (the project, the runtime
//! values, the device's `MediaQuery`, the emulated platform, the mode) and what it writes (the box tree, and for
//! each project node the boxes the canvas needs: its outer box for T6, the one its `Placed` takes, its own).

use super::geom::{Edges, Size};
use super::text::TextEngine;
use super::tree::{BoxId, BoxTree};
use crate::core::model::{Kind, Node, Project};
use crate::render::Runtime;
use std::collections::HashMap;
use std::rc::Rc;

/// `Exact` lays out what the running app shows (preview, T6, the layout dump); `Builder` adds the editor's own
/// substitutions (hints in empty widgets, copies of a generated list, hidden widgets greyed) — decision 1 of 17/11,
/// conception § 3.8.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Exact,
    Builder,
}

/// The platform the canvas emulates (decision 2 of 17/11): an iPhone frame is iOS, every other device Android. It
/// selects the Material defaults that depend on the platform (density, tap target, scroll physics, font fallback);
/// family 1 reads none of them yet.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Platform {
    Android,
    Ios,
}

/// The spec mark of a resolved image whose path came from a variable (`BuildCx::resolved`, `widgets::image`).
pub const IMAGE_FROM_VARIABLE: &str = "__image_from_variable";

impl Platform {
    pub fn of_device(name: &str) -> Platform {
        if name.starts_with("iPhone") { Platform::Ios } else { Platform::Android }
    }
    /// `VisualDensity.baseSizeAdjustment` of `ThemeData.visualDensity` (`defaultDensityForPlatform`): standard
    /// (no adjustment) on Android and iOS, compact only on desktops, which the canvas never emulates.
    pub fn density_adjustment(self) -> super::geom::Offset {
        super::geom::Offset::ZERO
    }
    /// The `minSize` of a Material button's `_InputPadding`: `MaterialTapTargetSize.padded` on Android and iOS,
    /// `kMinInteractiveDimension` (48) plus the density adjustment.
    pub fn tap_target(self) -> Size {
        let d = self.density_adjustment();
        Size::new(48.0 + d.x, 48.0 + d.y)
    }
    /// `VisualDensity.effectiveConstraints` of a button's minimum size (unbounded maximum).
    pub fn button_constraints(self, min: Size) -> super::geom::Constraints {
        let d = self.density_adjustment();
        super::geom::Constraints { min_w: (min.w + d.x).max(0.0), max_w: f64::INFINITY, min_h: (min.h + d.y).max(0.0), max_h: f64::INFINITY }
    }
}

/// `MediaQuery` as the exported page reads it: the logical size of the device (the « % » sizes of
/// `Gen::dimension`), the insets not consumed by a SafeArea above, and the text scale.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Media {
    pub size: Size,
    pub padding: Edges,
    pub text_scale: f64,
}

/// What a box of the tree stands for besides its primitive, for the paint step.
#[derive(Clone)]
pub enum Special {
    /// The builder's hint in an empty widget (Builder mode only, § 3.8).
    Hint(Rc<Node>),
    /// The big « Drag Widgets Into … » hint over an empty page root (Builder mode only).
    EmptyRoot(Rc<Node>),
    /// A hidden widget the editor still shows: greyed over (Builder mode only).
    Dim,
    /// An icon's glyph (`Icon`'s `RichText`), centred in the box: the icon's name as the icon picker writes it, its
    /// size and colour (ARGB).
    Glyph { icon: String, size: f64, color: u32 },
    /// A picture (`RenderImage`): its source as `media::load` reads it, its fit, and the corner radius of the clip
    /// around it (`f64::INFINITY` for a circle).
    Image { source: String, fit: crate::core::model::ImageFit, radius: f64 },
    /// A part of a widget it draws itself (a Checkbox's box, a Switch, a star of a RatingBar…): `widgets::<w>::paint`
    /// with the box's rectangle (conception § 3.7). The `u8` says which part.
    Paint(Rc<Node>, u8),
    /// What a widget paints itself (a `CustomPainter`, a package's render object): its ops from the box's rectangle,
    /// at paint (`layout::sketch`).
    Sketch(super::sketch::SketchFn),
}

/// A component instance being lowered (`ComponentRef`): its component and the instance's filled slots
/// (`PlaceholderWidget` children, by name), for the `ChildSlot`s of the component's tree.
#[derive(Clone)]
pub struct ComponentScope {
    pub component: u64,
    pub slots: Vec<(String, Node)>,
}

/// The boxes of one project node (conception § 3.5).
#[derive(Clone, Debug)]
pub struct NodeBoxes {
    pub id: u64,
    pub kind: Kind,
    /// The outermost box of its chain: what `tester.getRect(find.byKey(…))` measures on the `KeyedSubtree` of the
    /// exported code (T6).
    pub outer: BoxId,
    /// The box just under its `Align` (its padding and the widget): the canvas's selection rectangle.
    pub placed: BoxId,
    /// The widget's own top box (inside its padding).
    pub own: BoxId,
    pub depth: usize,
    pub in_component: Option<u64>,
    /// The parts its `build` recorded (`BuildCx::part`).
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
    /// The editor's time (animated opacity, the preview's animations: 0 when no clock runs).
    pub time: f64,
    /// When the page appeared on the editor's clock (its page-load animations start then).
    pub anim_t0: f64,
    pub text: &'a dyn TextEngine,
    pub ctx: egui::Context,
    pub tree: BoxTree,
    pub nodes: Vec<NodeBoxes>,
    pub special: HashMap<BoxId, Special>,
    /// The scroll view of each scrollable node (its `Placed.scroll_extent`, the wheel): step 5.
    pub scrolls: HashMap<u64, BoxId>,
    /// The parts of a node the preview hits (a chip, a radio, a star…), in the order of their index: `part`.
    pub parts: Vec<(u64, BoxId)>,
    /// The parts of a widget a tap of the preview acts on, by value (a calendar's day, a table's page step): node id,
    /// value, box (`RootOut::hits`).
    pub hits: Vec<(u64, i64, BoxId)>,
    pub(crate) depth: usize,
    pub(crate) in_component: Option<u64>,
    /// The component instances being lowered, the innermost last (`widgets::component_ref`).
    pub(crate) components: Vec<ComponentScope>,
    /// What a `Text` of the project inherits from the `DefaultTextStyle` above it (`style::span`): Material 3's
    /// `bodyMedium` under the page's `Material`, another style inside a widget that sets its own (a data table's
    /// heading row: `titleSmall`).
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

    /// The viewport as the old renderer takes it (logical size of the device).
    pub fn viewport(&self) -> egui::Vec2 {
        egui::vec2(self.media.size.w as f32, self.media.size.h as f32)
    }

    /// A child node, lowered one level deeper (`Gen::node`: `Visibility` around a hidden widget).
    pub fn child(&mut self, n: &Node) -> BoxId {
        self.depth += 1;
        let b = super::wrap::node(self, n, false);
        self.depth -= 1;
        b.expect("a single child is always lowered")
    }

    /// The children of a multi-child widget (`Gen::collection_node`): a hidden one is left out of the list in
    /// Exact mode, like the `if (…)` of the exported list.
    pub fn children(&mut self, n: &Node) -> Vec<BoxId> {
        let n = super::editor::generated(self, n);
        self.depth += 1;
        let out = n.children.iter().filter_map(|c| super::wrap::node(self, c, true)).collect();
        self.depth -= 1;
        out
    }

    /// The node with its bound properties resolved, as the old renderer resolves them.
    pub fn resolved(&self, n: &Node) -> Node {
        if n.props.bindings.is_empty() {
            return n.clone();
        }
        let mut r = n.clone();
        // The UI Builder values an import gives bound fields (« builder_<field> ») stand in for an empty value in the
        // editor only: the app (and the canvas drawing it, Exact) shows the value the variable has.
        let mut props = n.props.clone();
        if self.preview() {
            props.spec.retain(|k, _| !k.starts_with("builder_"));
            // App state never set: the app's initial value (0 for a number: `render::initial_value`).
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
        // The resolved props lose their bindings: an image keeps that its path came from a variable (`widgets::image`).
        if n.props.bindings.contains_key("image_path") {
            r.props.spec.insert(IMAGE_FROM_VARIABLE.into(), "1".into());
        }
        r
    }

    /// Where the runtime has a node's scroll view (conception § 3.8): a Scroll To fraction of its furthest offset,
    /// else its offset in dp (the wheel), else `None` (the app's initial offset).
    pub fn scroll_offset(&self, id: u64) -> Option<super::prim::ScrollOffset> {
        use super::prim::ScrollOffset;
        let v = self.rt.vals.get(&id)?;
        Some(match v.scroll_fraction {
            Some(f) => ScrollOffset::Fraction(f as f64),
            None => ScrollOffset::Pixels(v.scroll as f64),
        })
    }

    /// Records `b` as the next part of node `id` the preview hits (`Placed::parts`: the i-th option of a
    /// ChoiceChips, a RadioButton or a CheckboxGroup, a star of a RatingBar, a button of a CountController…).
    pub fn part(&mut self, id: u64, b: BoxId) {
        self.parts.push((id, b));
    }

    /// Records the scroll view the wheel moves for a node.
    pub fn scrollable(&mut self, id: u64, b: BoxId) {
        self.scrolls.insert(id, b);
    }

    /// A colour of the theme or custom, ARGB.
    pub fn color(&self, c: &crate::core::model::ColorRef) -> u32 {
        let v = match c {
            crate::core::model::ColorRef::Theme(name) => self.project.theme.color(name, self.dark),
            crate::core::model::ColorRef::Custom(v) => *v,
            crate::core::model::ColorRef::None => [0, 0, 0, 0],
        };
        argb(v)
    }

    /// A theme colour by name, ARGB.
    pub fn theme_color(&self, name: &str) -> u32 {
        argb(self.project.theme.color(name, self.dark))
    }

    /// A length of the panel: fixed, a share of the screen (`MediaQuery.sizeOf(context).width * f`), Fill
    /// (`double.infinity`) or none (`Gen::dimension`).
    pub fn dimension(&self, p: &crate::core::model::WidgetProps, key: &str, mode: crate::core::model::SizeMode, value: f32) -> Option<f64> {
        use crate::core::model::SizeMode;
        match mode {
            SizeMode::Auto => None,
            SizeMode::Fill => Some(f64::INFINITY),
            SizeMode::Fixed if p.spec.get(&format!("{key}_unit")).is_some_and(|u| u == "%") => {
                let screen = if key == "width" { self.media.size.w } else { self.media.size.h };
                // `MediaQuery.sizeOf(context).width * 0.50`: the factor is written with two decimals.
                Some(screen * ((value as f64 / 100.0) * 100.0).round() / 100.0)
            }
            SizeMode::Fixed => Some(value as f64),
        }
    }
}

/// `[r, g, b, a]` to ARGB.
pub fn argb(v: [u8; 4]) -> u32 {
    (v[3] as u32) << 24 | (v[0] as u32) << 16 | (v[1] as u32) << 8 | v[2] as u32
}
