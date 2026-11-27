//! `rendering/flex.dart` `RenderFlex` (Row, Column, Flex): `_computeSizes` (:1129), `performLayout` (:1244),
//! `_getIntrinsicSize` (:711), `computeDryBaseline` (:936), `_debugCheckConstraints` (:1026).

use super::{distance_to_baseline, dry_baseline as child_dry_baseline, intrinsic, layout, min_baseline, report, Intrinsic};
use crate::render::layout::geom::{Axis, Constraints, Offset, Size, TextBaseline, TextDirection, VerticalDirection, PRECISION_ERROR_TOLERANCE};
use crate::render::layout::tree::{BoxId, BoxTree, FlexFit, Overflow};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub enum MainAxisSize {
    Min,
    #[default]
    Max,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub enum MainAxisAlignment {
    #[default]
    Start,
    End,
    Center,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

impl MainAxisAlignment {
    /// `MainAxisAlignment._distributeSpace` (flex.dart:228): (leading space, space between children).
    pub fn distribute_space(self, free: f64, count: usize, flipped: bool, spacing: f64) -> (f64, f64) {
        use MainAxisAlignment::*;
        let n = count as f64;
        match self {
            Start => {
                if flipped {
                    (free, spacing)
                } else {
                    (0.0, spacing)
                }
            }
            End => Start.distribute_space(free, count, !flipped, spacing),
            SpaceBetween if count < 2 => Start.distribute_space(free, count, flipped, spacing),
            SpaceAround if count == 0 => Start.distribute_space(free, count, flipped, spacing),
            Center => (free / 2.0, spacing),
            SpaceBetween => (0.0, free / (n - 1.0) + spacing),
            SpaceAround => (free / n / 2.0, free / n + spacing),
            SpaceEvenly => (free / (n + 1.0), free / (n + 1.0) + spacing),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub enum CrossAxisAlignment {
    Start,
    End,
    #[default]
    Center,
    Stretch,
    Baseline,
}

impl CrossAxisAlignment {
    /// `CrossAxisAlignment._getChildCrossAxisOffset` (flex.dart:351).
    pub fn child_offset(self, free: f64, flipped: bool) -> f64 {
        use CrossAxisAlignment::*;
        match self {
            Stretch | Baseline => 0.0,
            Start => {
                if flipped {
                    free
                } else {
                    0.0
                }
            }
            Center => free / 2.0,
            End => Start.child_offset(free, !flipped),
        }
    }
}

/// The properties of `RenderFlex` (defaults of its constructor).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct FlexSpec {
    pub direction: Axis,
    pub main_axis_size: MainAxisSize,
    pub main_axis_alignment: MainAxisAlignment,
    pub cross_axis_alignment: CrossAxisAlignment,
    pub text_direction: TextDirection,
    pub vertical_direction: VerticalDirection,
    /// Required by `CrossAxisAlignment.baseline` (Flutter throws without it; alphabetic is used here).
    pub text_baseline: Option<TextBaseline>,
    /// `Flex.spacing` (the export writes `SizedBox` children instead, conception § 2.2).
    pub spacing: f64,
    /// `clipBehavior != Clip.none` (paint only).
    pub clip: bool,
}

impl Default for FlexSpec {
    fn default() -> Self {
        FlexSpec {
            direction: Axis::Horizontal,
            main_axis_size: MainAxisSize::Max,
            main_axis_alignment: MainAxisAlignment::Start,
            cross_axis_alignment: CrossAxisAlignment::Center,
            text_direction: TextDirection::Ltr,
            vertical_direction: VerticalDirection::Down,
            text_baseline: None,
            spacing: 0.0,
            clip: false,
        }
    }
}

impl FlexSpec {
    pub fn row() -> FlexSpec {
        FlexSpec::default()
    }
    pub fn column() -> FlexSpec {
        FlexSpec { direction: Axis::Vertical, ..FlexSpec::default() }
    }
    fn is_baseline_aligned(&self) -> bool {
        self.cross_axis_alignment == CrossAxisAlignment::Baseline && self.direction == Axis::Horizontal
    }
    fn baseline(&self) -> Option<TextBaseline> {
        self.is_baseline_aligned().then(|| self.text_baseline.unwrap_or(TextBaseline::Alphabetic))
    }
    fn flip_main(&self, has_children: bool) -> bool {
        has_children
            && match self.direction {
                Axis::Horizontal => self.text_direction == TextDirection::Rtl,
                Axis::Vertical => self.vertical_direction == VerticalDirection::Up,
            }
    }
    fn flip_cross(&self, has_children: bool) -> bool {
        has_children
            && match self.direction {
                Axis::Vertical => self.text_direction == TextDirection::Rtl,
                Axis::Horizontal => self.vertical_direction == VerticalDirection::Up,
            }
    }
    /// `_constraintsForNonFlexChild` (flex.dart:881): the main axis is unbounded.
    fn non_flex_constraints(&self, c: Constraints) -> Constraints {
        let fill = self.cross_axis_alignment == CrossAxisAlignment::Stretch;
        match (self.direction, fill) {
            (Axis::Horizontal, true) => Constraints::tight_for(None, Some(c.max_h)),
            (Axis::Horizontal, false) => Constraints::max(f64::INFINITY, c.max_h),
            (Axis::Vertical, true) => Constraints::tight_for(Some(c.max_w), None),
            (Axis::Vertical, false) => Constraints::max(c.max_w, f64::INFINITY),
        }
    }
    /// `_constraintsForFlexChild` (flex.dart:901).
    fn flex_constraints(&self, fit: FlexFit, c: Constraints, max_extent: f64) -> Constraints {
        let min_extent = match fit {
            FlexFit::Tight => max_extent,
            FlexFit::Loose => 0.0,
        };
        let fill = self.cross_axis_alignment == CrossAxisAlignment::Stretch;
        match self.direction {
            Axis::Horizontal => Constraints {
                min_w: min_extent,
                max_w: max_extent,
                min_h: if fill { c.max_h } else { 0.0 },
                max_h: c.max_h,
            },
            Axis::Vertical => Constraints {
                min_w: if fill { c.max_w } else { 0.0 },
                max_w: c.max_w,
                min_h: min_extent,
                max_h: max_extent,
            },
        }
    }
}

/// `ChildLayouter` / `ChildBaselineGetter` of `_computeSizes`.
#[derive(Clone, Copy)]
enum Sizer {
    Real,
    Dry,
    /// The cross-axis intrinsic of `_getIntrinsicSize`: children "laid out" with their intrinsic `dim`.
    Intrinsic(Intrinsic),
}

struct LayoutSizes {
    main: f64,
    cross: f64,
    main_free: f64,
    baseline_offset: Option<f64>,
    space_per_flex: Option<f64>,
}

fn flex_of(t: &BoxTree, id: BoxId) -> (u32, FlexFit) {
    let pd = &t.nodes[id.index()].parent_data;
    (pd.flex, pd.fit)
}

fn layout_child(t: &mut BoxTree, spec: &FlexSpec, child: BoxId, c: Constraints, sizer: Sizer) -> Size {
    match sizer {
        Sizer::Real => layout(t, child, c, false),
        Sizer::Dry => layout(t, child, c, true),
        Sizer::Intrinsic(dim) => {
            let horizontal = spec.direction == Axis::Horizontal;
            let from_c = if horizontal { c.max_w } else { c.max_h };
            let max_main = if from_c.is_finite() {
                from_c
            } else {
                let d = if horizontal { Intrinsic::MaxWidth } else { Intrinsic::MaxHeight };
                intrinsic(t, child, d, f64::INFINITY)
            };
            let cross = intrinsic(t, child, dim, max_main);
            Size::from_axis(spec.direction, max_main, cross)
        }
    }
}

fn child_baseline(t: &mut BoxTree, child: BoxId, c: Constraints, which: TextBaseline, sizer: Sizer) -> Option<f64> {
    match sizer {
        // ChildLayoutHelper.getBaseline: the real baseline only.
        Sizer::Real => distance_to_baseline(t, child, which, true),
        Sizer::Dry | Sizer::Intrinsic(_) => child_dry_baseline(t, child, c, which),
    }
}

fn add_ascent_descent(acc: Option<(f64, f64)>, v: Option<(f64, f64)>) -> Option<(f64, f64)> {
    match (acc, v) {
        (None, v) | (v, None) => v,
        (Some((a1, d1)), Some((a2, d2))) => Some((a1.max(a2), d1.max(d2))),
    }
}

/// `_computeSizes` (flex.dart:1129).
fn compute_sizes(t: &mut BoxTree, id: BoxId, spec: &FlexSpec, c: Constraints, sizer: Sizer) -> LayoutSizes {
    let children = t.nodes[id.index()].children.clone();
    let dir = spec.direction;
    let max_main = c.biggest().main(dir);
    let can_flex = max_main.is_finite();
    let non_flex_c = spec.non_flex_constraints(c);
    let text_baseline = spec.baseline();

    let mut total_flex: u32 = 0;
    let mut first_flex: Option<usize> = None;
    let mut ascent_descent: Option<(f64, f64)> = None;
    let mut acc_main = spec.spacing * (children.len() as f64 - 1.0);
    let mut acc_cross: f64 = 0.0;
    for (i, &child) in children.iter().enumerate() {
        let (flex, _) = flex_of(t, child);
        if can_flex && flex > 0 {
            total_flex += flex;
            first_flex.get_or_insert(i);
        } else {
            let s = layout_child(t, spec, child, non_flex_c, sizer);
            acc_main += s.main(dir);
            acc_cross = acc_cross.max(s.cross(dir));
            if let Some(tb) = text_baseline {
                let b = child_baseline(t, child, non_flex_c, tb, sizer);
                ascent_descent = add_ascent_descent(ascent_descent, b.map(|b| (b, s.cross(dir) - b)));
            }
        }
    }

    let flex_space = (max_main - acc_main).max(0.0);
    let space_per_flex = flex_space / total_flex as f64;
    if let Some(start) = first_flex {
        for &child in &children[start..] {
            if total_flex == 0 {
                break;
            }
            let (flex, fit) = flex_of(t, child);
            if flex == 0 {
                continue;
            }
            total_flex -= flex;
            let max_extent = space_per_flex * flex as f64;
            let cc = spec.flex_constraints(fit, c, max_extent);
            let s = layout_child(t, spec, child, cc, sizer);
            acc_main += s.main(dir);
            acc_cross = acc_cross.max(s.cross(dir));
            if let Some(tb) = text_baseline {
                let b = child_baseline(t, child, cc, tb, sizer);
                ascent_descent = add_ascent_descent(ascent_descent, b.map(|b| (b, s.cross(dir) - b)));
            }
        }
    }

    // The overall height of baseline-aligned children contributes to the cross axis extent.
    if let Some((a, d)) = ascent_descent {
        acc_cross = acc_cross.max(a + d);
    }
    let ideal_main = if spec.main_axis_size == MainAxisSize::Max && max_main.is_finite() { max_main } else { acc_main };
    // `_AxisSize.applyConstraints`: the parent's minimums win on both axes.
    let effective = match dir {
        Axis::Horizontal => c,
        Axis::Vertical => c.flipped(),
    };
    let constrained = effective.constrain(Size::new(ideal_main, acc_cross));
    LayoutSizes {
        main: constrained.w,
        cross: constrained.h,
        main_free: constrained.w - acc_main,
        baseline_offset: ascent_descent.map(|(a, _)| a),
        space_per_flex: first_flex.map(|_| space_per_flex),
    }
}

/// `_debugCheckConstraints` (flex.dart:1026): flex children in an unbounded main axis.
fn check_constraints(t: &mut BoxTree, id: BoxId, spec: &FlexSpec, c: Constraints) {
    let max_main = c.max_main(spec.direction);
    if max_main < f64::INFINITY {
        return;
    }
    let children = t.nodes[id.index()].children.clone();
    for child in children {
        let (flex, fit) = flex_of(t, child);
        if flex > 0 {
            if spec.main_axis_size == MainAxisSize::Max || fit == FlexFit::Tight {
                let (identity, axis, dimension) = match spec.direction {
                    Axis::Horizontal => ("row", "horizontal", "width"),
                    Axis::Vertical => ("column", "vertical", "height"),
                };
                report(
                    t,
                    id,
                    format!(
                        "RenderFlex children have non-zero flex but incoming {dimension} constraints are unbounded.\n\
                         When a {identity} is in a parent that does not provide a finite {dimension} constraint, for \
                         example if it is in a {axis} scrollable, it will try to shrink-wrap its children along the \
                         {axis} axis. Setting a flex on a child (e.g. using Expanded) indicates that the child is to \
                         expand to fill the remaining space in the {axis} direction."
                    ),
                );
            }
            // Flutter stops at the first flexible child.
            return;
        }
    }
}

pub(super) fn perform(t: &mut BoxTree, id: BoxId, spec: &FlexSpec, c: Constraints, dry: bool) -> Size {
    if dry {
        // Flutter answers Size.zero to a dry layout with a constraint error (debug only); the engine keeps the
        // release behaviour so that dry and real layouts agree (flex children laid out like the others).
        let s = compute_sizes(t, id, spec, c, Sizer::Dry);
        return Size::from_axis(spec.direction, s.main, s.cross);
    }
    check_constraints(t, id, spec, c);
    let sizes = compute_sizes(t, id, spec, c, Sizer::Real);
    let dir = spec.direction;
    let size = Size::from_axis(dir, sizes.main, sizes.cross);
    let overflow = (-sizes.main_free).max(0.0);
    if overflow > PRECISION_ERROR_TOLERANCE {
        t.nodes[id.index()].overflow = Some(Overflow::Flex { axis: dir, amount: overflow });
    }

    let children = t.nodes[id.index()].children.clone();
    let remaining = sizes.main_free.max(0.0);
    let flip_main = spec.flip_main(!children.is_empty());
    let flip_cross = spec.flip_cross(!children.is_empty());
    let (leading, between) = spec.main_axis_alignment.distribute_space(remaining, children.len(), flip_main, spec.spacing);
    let order: Vec<BoxId> = if flip_main { children.iter().rev().copied().collect() } else { children };
    let tb = spec.baseline();
    let mut pos = leading;
    for child in order {
        let child_size = t.nodes[child.index()].size;
        let mut cross = None;
        if let (Some(bo), Some(tb)) = (sizes.baseline_offset, tb) {
            if let Some(cb) = distance_to_baseline(t, child, tb, true) {
                cross = Some(bo - cb);
            }
        }
        let cross = cross.unwrap_or_else(|| {
            spec.cross_axis_alignment.child_offset(sizes.cross - child_size.cross(dir), flip_cross)
        });
        t.nodes[child.index()].offset = Offset::from_axis(dir, pos, cross);
        pos += child_size.main(dir) + between;
    }
    size
}

pub(super) fn intrinsic_size(t: &mut BoxTree, id: BoxId, spec: &FlexSpec, dim: Intrinsic, extent: f64) -> f64 {
    let horizontal = spec.direction == Axis::Horizontal;
    if dim.is_width() == horizontal {
        // Intrinsic main size: the smallest size keeping the min/max-content contributions of the flex items.
        let children = t.nodes[id.index()].children.clone();
        let mut total_flex = 0.0;
        let mut inflexible = spec.spacing * (children.len() as f64 - 1.0);
        let mut max_fraction: f64 = 0.0;
        for child in children {
            let (flex, _) = flex_of(t, child);
            total_flex += flex as f64;
            if flex > 0 {
                max_fraction = max_fraction.max(intrinsic(t, child, dim, extent) / flex as f64);
            } else {
                inflexible += intrinsic(t, child, dim, extent);
            }
        }
        max_fraction * total_flex + inflexible
    } else {
        // Intrinsic cross size: flexible children fitted into the available space, sized by their max intrinsics.
        let c = if horizontal { Constraints::max(extent, f64::INFINITY) } else { Constraints::max(f64::INFINITY, extent) };
        compute_sizes(t, id, spec, c, Sizer::Intrinsic(dim)).cross
    }
}

/// `computeDryBaseline` (flex.dart:936).
pub(super) fn baseline_dry(t: &mut BoxTree, id: BoxId, spec: &FlexSpec, c: Constraints, which: TextBaseline) -> Option<f64> {
    let sizes = compute_sizes(t, id, spec, c, Sizer::Dry);
    if spec.is_baseline_aligned() {
        return sizes.baseline_offset;
    }
    let non_flex_c = spec.non_flex_constraints(c);
    let children = t.nodes[id.index()].children.clone();
    let constraints_for = |t: &BoxTree, child: BoxId| -> Constraints {
        let (flex, fit) = flex_of(t, child);
        match sizes.space_per_flex {
            Some(spf) if flex > 0 => spec.flex_constraints(fit, c, flex as f64 * spf),
            _ => non_flex_c,
        }
    };
    let mut result: Option<f64> = None;
    match spec.direction {
        Axis::Vertical => {
            let free = sizes.main_free.max(0.0);
            let flip = spec.flip_main(!children.is_empty());
            let (leading, between) = spec.main_axis_alignment.distribute_space(free, children.len(), flip, spec.spacing);
            let mut y = if flip {
                leading + (children.len() as f64 - 1.0) * between + (sizes.main - sizes.main_free)
            } else {
                leading
            };
            let unit = if flip { -1.0 } else { 1.0 };
            for child in children {
                if result.is_some() {
                    break;
                }
                let cc = constraints_for(t, child);
                let cs = layout(t, child, cc, true);
                let cb = child_dry_baseline(t, child, cc, which);
                let additional = if flip { -cs.h } else { 0.0 };
                result = cb.map(|b| b + y + additional);
                y += unit * (between + cs.h);
            }
        }
        Axis::Horizontal => {
            let flip_cross = spec.flip_cross(!children.is_empty());
            for child in children {
                let cc = constraints_for(t, child);
                let distance = child_dry_baseline(t, child, cc, which);
                let free_cross = sizes.cross - layout(t, child, cc, true).h;
                let b = distance.map(|d| d + spec.cross_axis_alignment.child_offset(free_cross, flip_cross));
                result = min_baseline(result, b);
            }
        }
    }
    result
}
