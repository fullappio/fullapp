pub mod basic;
pub mod flex;
pub mod forms;
pub mod paragraph;
pub mod scroll;
pub mod slidable;
mod sticky;
pub mod stack;
pub mod table;
pub mod viewport;
pub mod wrap;

pub use basic::{CustomBox, LeafRule, OverflowFit, OverflowSpec};
pub use flex::{CrossAxisAlignment, FlexSpec, MainAxisAlignment, MainAxisSize};
pub use paragraph::{ParagraphBox, TextOverflow, TextWidthBasis};
pub use scroll::ScrollOffset;
pub use stack::{StackFit, StackSpec};
pub use table::{CellAlign, ColumnWidth, LayoutHook, TableGeometry, TableSpec};
pub use viewport::{SliverLayout, ViewportSpec};
pub use wrap::{WrapAlignment, WrapCrossAlignment, WrapSpec};

use super::geom::{Alignment, Axis, Constraints, Edges, Size, TextBaseline};
use super::tree::{BoxId, BoxTree};
use super::LayoutError;
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Intrinsic {
    MinWidth,
    MaxWidth,
    MinHeight,
    MaxHeight,
}

impl Intrinsic {
    pub fn is_width(self) -> bool {
        matches!(self, Intrinsic::MinWidth | Intrinsic::MaxWidth)
    }
}

#[derive(Clone)]
pub struct ConstraintsRule(pub Rc<dyn Fn(Constraints) -> Constraints>);

impl std::fmt::Debug for ConstraintsRule {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ConstraintsRule")
    }
}

#[derive(Clone, Debug)]
pub enum Prim {
    ConstrainedBox(Constraints),
    LimitedBox { max_w: f64, max_h: f64 },
    Padding(Edges),
    Align { alignment: Alignment, width_factor: Option<f64>, height_factor: Option<f64> },
    OverflowBox(OverflowSpec),
    Flex(FlexSpec),
    Stack(StackSpec),
    Wrap(WrapSpec),
    AspectRatio(f64),
    IntrinsicWidth { step_width: Option<f64>, step_height: Option<f64> },
    IntrinsicHeight,
    Proxy,
    Offstage(bool),
    Paragraph(Rc<ParagraphBox>),
    ScrollView { axis: Axis, offset: ScrollOffset },
    Viewport(ViewportSpec),
    Leaf(LeafRule),
    Custom(Rc<dyn CustomBox>),
    InputPadding(Size),
    ListTile(forms::ListTileSpec),
    InputDecorator(forms::DecoratorSpec),
    Chip(forms::ChipSpec),
    StickyHeader { overlap: bool },
    Slidable(slidable::SlidableSpec),
    RotatedBox { quarter_turns: u8 },
    FittedBox,
    ConstrainedBy(ConstraintsRule),
    Table(Rc<table::TableSpec>),
    LayoutBuilder(Rc<dyn table::LayoutHook>),
}

impl Prim {
    pub fn flutter_name(&self) -> &'static str {
        match self {
            Prim::ConstrainedBox(_) => "RenderConstrainedBox",
            Prim::LimitedBox { .. } => "RenderLimitedBox",
            Prim::Padding(_) => "RenderPadding",
            Prim::Align { .. } => "RenderPositionedBox",
            Prim::OverflowBox(_) => "RenderConstrainedOverflowBox",
            Prim::Flex(_) => "RenderFlex",
            Prim::Stack(_) => "RenderStack",
            Prim::Wrap(_) => "RenderWrap",
            Prim::AspectRatio(_) => "RenderAspectRatio",
            Prim::IntrinsicWidth { .. } => "RenderIntrinsicWidth",
            Prim::IntrinsicHeight => "RenderIntrinsicHeight",
            Prim::Proxy => "RenderProxyBox",
            Prim::Offstage(_) => "RenderOffstage",
            Prim::Paragraph(_) => "RenderParagraph",
            Prim::ScrollView { .. } => "_RenderSingleChildViewport",
            Prim::Viewport(v) => v.flutter_name(),
            Prim::Leaf(_) => "RenderBox",
            Prim::Custom(c) => c.name(),
            Prim::InputPadding(_) => "_RenderInputPadding",
            Prim::ListTile(_) => "_RenderListTile",
            Prim::InputDecorator(_) => "_RenderDecoration",
            Prim::Chip(_) => "_RenderChip",
            Prim::StickyHeader { .. } => "RenderStickyHeader",
            Prim::Slidable(_) => "RenderStack",
            Prim::RotatedBox { .. } => "RenderRotatedBox",
            Prim::FittedBox => "RenderFittedBox",
            Prim::ConstrainedBy(_) => "RenderConstrainedBox",
            Prim::Table(_) => "RenderTable",
            Prim::LayoutBuilder(h) => h.name(),
        }
    }
}

pub fn layout(t: &mut BoxTree, id: BoxId, c: Constraints, dry: bool) -> Size {
    if dry {
        return dry_layout(t, id, c);
    }
    {
        let n = &mut t.nodes[id.index()];
        n.overflow = None;
        n.text = None;
        n.scroll_extent = 0.0;
    }
    let forcing = c.min_w.is_infinite() || c.min_h.is_infinite();
    if forcing && t.forcing_infinite == 0 {
        let axis = if c.min_w.is_infinite() { "width" } else { "height" };
        report(t, id, format!("BoxConstraints forces an infinite {axis}.\nThese invalid constraints were provided to {}'s layout() function by the following function, which probably computed the invalid constraints in question: {c}",
            t.nodes[id.index()].prim.flutter_name()));
    }
    t.forcing_infinite += forcing as usize;
    let size = perform(t, id, c, false);
    t.forcing_infinite -= forcing as usize;
    let size = finish(t, id, c, size, true);
    let n = &mut t.nodes[id.index()];
    n.constraints = Some(c);
    n.size = size;
    size
}

pub fn dry_layout(t: &mut BoxTree, id: BoxId, c: Constraints) -> Size {
    let key = (id, c.key());
    if let Some(s) = t.caches.dry.get(&key) {
        return *s;
    }
    let size = perform(t, id, c, true);
    let size = finish(t, id, c, size, false);
    t.caches.dry.insert(key, size);
    size
}

pub fn intrinsic(t: &mut BoxTree, id: BoxId, dim: Intrinsic, extent: f64) -> f64 {
    let key = (id, dim, extent.to_bits());
    if let Some(v) = t.caches.intrinsics.get(&key) {
        return *v;
    }
    let v = compute_intrinsic(t, id, dim, extent);
    t.caches.intrinsics.insert(key, v);
    v
}

pub fn dry_baseline(t: &mut BoxTree, id: BoxId, c: Constraints, which: TextBaseline) -> Option<f64> {
    let key = (id, c.key(), which == TextBaseline::Alphabetic);
    if let Some(v) = t.caches.dry_baseline.get(&key) {
        return *v;
    }
    let v = compute_dry_baseline(t, id, c, which);
    t.caches.dry_baseline.insert(key, v);
    v
}

pub fn actual_baseline(t: &mut BoxTree, id: BoxId, which: TextBaseline) -> Option<f64> {
    compute_actual_baseline(t, id, which)
}

pub fn distance_to_baseline(t: &mut BoxTree, id: BoxId, which: TextBaseline, only_real: bool) -> Option<f64> {
    let b = actual_baseline(t, id, which);
    if b.is_some() || only_real {
        b
    } else {
        Some(t.nodes[id.index()].size.h)
    }
}

pub(crate) fn report(t: &mut BoxTree, id: BoxId, message: String) {
    let node = t.nodes[id.index()].origin.node;
    if !t.errors.iter().any(|e| e.box_id == id && e.message == message) {
        t.errors.push(LayoutError { box_id: id, node, message });
    }
}

fn finish(t: &mut BoxTree, id: BoxId, c: Constraints, s: Size, real: bool) -> Size {
    if s.w.is_finite() && s.h.is_finite() {
        return s;
    }
    if real {
        let name = t.nodes[id.index()].prim.flutter_name();
        report(
            t,
            id,
            format!(
                "{name} object was given an infinite size during layout. This probably means that it is a render \
                 object that tries to be as big as possible, but it was put inside another render object that \
                 allows its children to pick their own size. The constraints that applied to the {name} were: {c}"
            ),
        );
    }
    let fallback = |v: f64, min: f64| if v.is_finite() { v } else if min.is_finite() { min } else { 0.0 };
    Size::new(fallback(s.w, c.min_w), fallback(s.h, c.min_h))
}

fn first_child(t: &BoxTree, id: BoxId) -> Option<BoxId> {
    t.nodes[id.index()].children.first().copied()
}

fn perform(t: &mut BoxTree, id: BoxId, c: Constraints, dry: bool) -> Size {
    let prim = t.nodes[id.index()].prim.clone();
    match prim {
        Prim::Flex(spec) => flex::perform(t, id, &spec, c, dry),
        Prim::Stack(spec) => stack::perform(t, id, &spec, c, dry),
        Prim::Wrap(spec) => wrap::perform(t, id, &spec, c, dry),
        Prim::Paragraph(p) => paragraph::perform(t, id, &p, c, dry),
        Prim::ScrollView { axis, offset } => scroll::perform(t, id, axis, offset, c, dry),
        Prim::Viewport(spec) => viewport::perform(t, id, &spec, c, dry),
        Prim::ListTile(s) => forms::list_tile_perform(t, id, &s, c, dry),
        Prim::InputDecorator(s) => forms::decorator_perform(t, id, &s, c, dry),
        Prim::Chip(s) => forms::chip_perform(t, id, &s, c, dry),
        Prim::StickyHeader { overlap } => sticky::perform(t, id, overlap, c, dry),
        Prim::Slidable(s) => slidable::perform(t, id, &s, c, dry),
        Prim::RotatedBox { quarter_turns } => {
            let odd = quarter_turns % 2 == 1;
            let Some(child) = first_child(t, id) else { return c.smallest() };
            let cc = if odd { Constraints { min_w: c.min_h, max_w: c.max_h, min_h: c.min_w, max_h: c.max_w } } else { c };
            let cs = layout(t, child, cc, dry);
            let size = if odd { Size::new(cs.h, cs.w) } else { cs };
            if !dry {
                t.nodes[child.index()].offset = crate::render::layout::geom::Offset::new((size.w - cs.w) / 2.0, (size.h - cs.h) / 2.0);
            }
            size
        }
        Prim::FittedBox => {
            let Some(child) = first_child(t, id) else { return c.smallest() };
            let cs = layout(t, child, Constraints::default(), dry);
            let size = c.constrain_size_and_attempt_to_preserve_aspect_ratio(cs);
            if !dry {
                let scale = if cs.w > 0.0 && cs.h > 0.0 && size.w > 0.0 && size.h > 0.0 { (size.w / cs.w).min(size.h / cs.h) } else { 0.0 };
                let (dx, dy) = ((size.w - cs.w * scale) / 2.0, (size.h - cs.h * scale) / 2.0);
                t.nodes[child.index()].offset = crate::render::layout::geom::Offset::ZERO;
                t.nodes[id.index()].paint = crate::render::layout::tree::Paint::Transform(crate::render::layout::tree::Transform {
                    matrix: [scale, 0.0, 0.0, scale, dx, dy],
                    origin: crate::render::layout::geom::Offset::ZERO,
                    alignment: None,
                    perspective: [0.0; 2],
                });
            }
            size
        }
        Prim::ConstrainedBy(rule) => basic::perform(t, id, &Prim::ConstrainedBox((rule.0)(c)), first_child(t, id), c, dry),
        Prim::Table(s) => table::perform(t, id, &s, c, dry),
        Prim::LayoutBuilder(h) => table::layout_builder(t, id, &h, c, dry),
        other => basic::perform(t, id, &other, first_child(t, id), c, dry),
    }
}

fn compute_intrinsic(t: &mut BoxTree, id: BoxId, dim: Intrinsic, extent: f64) -> f64 {
    let prim = t.nodes[id.index()].prim.clone();
    match prim {
        Prim::Flex(spec) => flex::intrinsic_size(t, id, &spec, dim, extent),
        Prim::Stack(_) => stack::intrinsic_size(t, id, dim, extent),
        Prim::Wrap(spec) => wrap::intrinsic_size(t, id, &spec, dim, extent),
        Prim::Paragraph(p) => paragraph::intrinsic_size(&p, dim, extent),
        Prim::ScrollView { .. } => first_child(t, id).map_or(0.0, |c| intrinsic(t, c, dim, extent)),
        Prim::Viewport(_) => 0.0,
        Prim::ListTile(s) => forms::list_tile_intrinsic(t, id, &s, dim, extent),
        Prim::InputDecorator(s) => forms::decorator_intrinsic(t, id, &s, dim, extent),
        Prim::Chip(s) => forms::chip_intrinsic(t, id, &s, dim, extent),
        Prim::StickyHeader { overlap } => sticky::intrinsic_size(t, id, overlap, dim, extent),
        Prim::Slidable(_) => slidable::intrinsic_size(t, id, dim, extent),
        Prim::RotatedBox { quarter_turns } => {
            let turned = if quarter_turns % 2 == 1 {
                match dim {
                    Intrinsic::MinWidth => Intrinsic::MinHeight,
                    Intrinsic::MaxWidth => Intrinsic::MaxHeight,
                    Intrinsic::MinHeight => Intrinsic::MinWidth,
                    Intrinsic::MaxHeight => Intrinsic::MaxWidth,
                }
            } else {
                dim
            };
            first_child(t, id).map_or(0.0, |c| intrinsic(t, c, turned, extent))
        }
        Prim::FittedBox => first_child(t, id).map_or(0.0, |c| intrinsic(t, c, dim, extent)),
        Prim::ConstrainedBy(rule) => basic::intrinsic_size(t, &Prim::ConstrainedBox((rule.0)(Constraints::default())), first_child(t, id), dim, extent),
        Prim::Table(s) => table::intrinsic_size(t, id, &s, dim, extent),
        Prim::LayoutBuilder(_) => 0.0,
        other => basic::intrinsic_size(t, &other, first_child(t, id), dim, extent),
    }
}

fn compute_dry_baseline(t: &mut BoxTree, id: BoxId, c: Constraints, which: TextBaseline) -> Option<f64> {
    let prim = t.nodes[id.index()].prim.clone();
    match prim {
        Prim::Flex(spec) => flex::baseline_dry(t, id, &spec, c, which),
        Prim::Stack(spec) => stack::baseline_dry(t, id, &spec, c, which),
        Prim::Wrap(spec) => wrap::baseline_dry(t, id, &spec, c, which),
        Prim::Paragraph(p) => paragraph::baseline_dry(&p, c),
        Prim::ScrollView { .. } | Prim::Viewport(_) => None,
        Prim::ListTile(_) | Prim::InputDecorator(_) | Prim::Chip(_) => None,
        Prim::StickyHeader { .. } | Prim::Slidable(_) | Prim::RotatedBox { .. } | Prim::FittedBox => None,
        Prim::ConstrainedBy(rule) => basic::baseline_dry(t, &Prim::ConstrainedBox((rule.0)(c)), first_child(t, id), c, which),
        Prim::Table(_) | Prim::LayoutBuilder(_) => None,
        other => basic::baseline_dry(t, &other, first_child(t, id), c, which),
    }
}

fn compute_actual_baseline(t: &mut BoxTree, id: BoxId, which: TextBaseline) -> Option<f64> {
    let prim = t.nodes[id.index()].prim.clone();
    match prim {
        Prim::Flex(spec) => match spec.direction {
            Axis::Horizontal => highest_baseline(t, id, which),
            Axis::Vertical => first_baseline(t, id, which),
        },
        Prim::Stack(_) | Prim::Wrap(_) => highest_baseline(t, id, which),
        Prim::Paragraph(_) => {
            t.nodes[id.index()].text.as_ref().map(|l| l.lines.alphabetic_baseline())
        }
        Prim::ScrollView { .. } | Prim::Viewport(_) => None,
        Prim::ListTile(s) => forms::list_tile_baseline(t, id, &s, which),
        Prim::InputDecorator(s) => forms::decorator_baseline(t, id, &s, which),
        Prim::Chip(_) => first_baseline(t, id, which),
        Prim::StickyHeader { .. } | Prim::Slidable(_) | Prim::RotatedBox { .. } | Prim::FittedBox => None,
        Prim::Table(_) => None,
        Prim::Leaf(_) => None,
        Prim::Custom(c) => c.baseline(t.nodes[id.index()].size, which),
        Prim::Offstage(true) => None,
        Prim::Padding(_) | Prim::Align { .. } | Prim::OverflowBox(_) | Prim::InputPadding(_) => {
            let child = first_child(t, id)?;
            actual_baseline(t, child, which).map(|b| b + t.nodes[child.index()].offset.y)
        }
        _ => {
            let child = first_child(t, id)?;
            actual_baseline(t, child, which)
        }
    }
}

fn first_baseline(t: &mut BoxTree, id: BoxId, which: TextBaseline) -> Option<f64> {
    let children = t.nodes[id.index()].children.clone();
    for c in children {
        if let Some(b) = actual_baseline(t, c, which) {
            return Some(b + t.nodes[c.index()].offset.y);
        }
    }
    None
}

fn highest_baseline(t: &mut BoxTree, id: BoxId, which: TextBaseline) -> Option<f64> {
    let children = t.nodes[id.index()].children.clone();
    let mut min: Option<f64> = None;
    for c in children {
        if let Some(b) = actual_baseline(t, c, which) {
            let b = b + t.nodes[c.index()].offset.y;
            min = Some(min.map_or(b, |m| m.min(b)));
        }
    }
    min
}

pub(crate) fn min_baseline(a: Option<f64>, b: Option<f64>) -> Option<f64> {
    match (a, b) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, None) => a,
        (None, b) => b,
    }
}

pub fn layout_root(t: &mut BoxTree, root: BoxId, c: Constraints) -> Size {
    t.nodes[root.index()].offset = super::geom::Offset::ZERO;
    layout(t, root, c, false)
}
