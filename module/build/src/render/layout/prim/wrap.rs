//! `rendering/wrap.dart` `RenderWrap`: `_computeRuns` (:734), `_positionChildren` (:772), `performLayout` (:708),
//! `_computeDryLayout` (:656), intrinsics (:511), `computeDryBaseline` (:617).

use super::{dry_baseline, intrinsic, layout, min_baseline, Intrinsic};
use crate::render::layout::geom::{Axis, Constraints, Offset, Size, TextBaseline, TextDirection, VerticalDirection, PRECISION_ERROR_TOLERANCE};
use crate::render::layout::tree::{BoxId, BoxTree, Overflow};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub enum WrapAlignment {
    #[default]
    Start,
    End,
    Center,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

impl WrapAlignment {
    /// `WrapAlignment._distributeSpace` (wrap.dart:95).
    pub fn distribute_space(self, free: f64, item_spacing: f64, count: usize, flipped: bool) -> (f64, f64) {
        use WrapAlignment::*;
        let n = count as f64;
        match self {
            Start => (if flipped { free } else { 0.0 }, item_spacing),
            End => Start.distribute_space(free, item_spacing, count, !flipped),
            SpaceBetween if count < 2 => Start.distribute_space(free, item_spacing, count, flipped),
            Center => (free / 2.0, item_spacing),
            SpaceBetween => (0.0, free / (n - 1.0) + item_spacing),
            SpaceAround => (free / n / 2.0, free / n + item_spacing),
            SpaceEvenly => (free / (n + 1.0), free / (n + 1.0) + item_spacing),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub enum WrapCrossAlignment {
    #[default]
    Start,
    End,
    Center,
}

impl WrapCrossAlignment {
    fn flipped(self) -> WrapCrossAlignment {
        match self {
            WrapCrossAlignment::Start => WrapCrossAlignment::End,
            WrapCrossAlignment::End => WrapCrossAlignment::Start,
            WrapCrossAlignment::Center => WrapCrossAlignment::Center,
        }
    }
    fn factor(self) -> f64 {
        match self {
            WrapCrossAlignment::Start => 0.0,
            WrapCrossAlignment::End => 1.0,
            WrapCrossAlignment::Center => 0.5,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct WrapSpec {
    pub direction: Axis,
    pub alignment: WrapAlignment,
    pub spacing: f64,
    pub run_alignment: WrapAlignment,
    pub run_spacing: f64,
    pub cross_axis_alignment: WrapCrossAlignment,
    pub text_direction: TextDirection,
    pub vertical_direction: VerticalDirection,
    /// `clipBehavior != Clip.none` (default none; paint only).
    pub clip: bool,
}

impl WrapSpec {
    /// `_areAxesFlipped`: (main, cross).
    fn axes_flipped(&self) -> (bool, bool) {
        let h = self.text_direction == TextDirection::Rtl;
        let v = self.vertical_direction == VerticalDirection::Up;
        match self.direction {
            Axis::Horizontal => (h, v),
            Axis::Vertical => (v, h),
        }
    }
    /// The children's constraints and the main-axis limit.
    fn child_constraints(&self, c: Constraints) -> (Constraints, f64) {
        match self.direction {
            Axis::Horizontal => (Constraints::max(c.max_w, f64::INFINITY), c.max_w),
            Axis::Vertical => (Constraints::max(f64::INFINITY, c.max_h), c.max_h),
        }
    }
}

/// `_RunMetrics`: main / cross extents, child count, leading child (index in the children).
#[derive(Clone, Copy, Debug)]
struct Run {
    main: f64,
    cross: f64,
    count: usize,
    leading: usize,
}

/// `_computeRuns`: (children main, children cross) and the runs.
fn compute_runs(t: &mut BoxTree, id: BoxId, spec: &WrapSpec, c: Constraints, dry: bool) -> ((f64, f64), Vec<Run>) {
    let children = t.nodes[id.index()].children.clone();
    let (cc, limit) = spec.child_constraints(c);
    let (flip_main, _) = spec.axes_flipped();
    let dir = spec.direction;
    let mut runs: Vec<Run> = Vec::new();
    // `childrenAxisSize` accumulates the runs flipped: (sum of run cross extents, max of run main extents).
    let (mut acc_sum, mut acc_max): (f64, f64) = (0.0, 0.0);
    for (i, &child) in children.iter().enumerate() {
        let s = layout(t, child, cc, dry);
        let (m, x) = (s.main(dir), s.cross(dir));
        let new_run = match runs.last_mut() {
            None => Some(Run { main: m, cross: x, count: 1, leading: i }),
            Some(run) => {
                // `_RunMetrics.tryAddingNewChild`.
                if run.main + m + spec.spacing - limit > PRECISION_ERROR_TOLERANCE {
                    Some(Run { main: m, cross: x, count: 1, leading: i })
                } else {
                    run.main += m + spec.spacing;
                    run.cross = run.cross.max(x);
                    run.count += 1;
                    if flip_main {
                        run.leading = i;
                    }
                    None
                }
            }
        };
        if let Some(r) = new_run {
            if let Some(cur) = runs.last() {
                acc_sum += cur.cross;
                acc_max = acc_max.max(cur.main);
            }
            runs.push(r);
        }
    }
    let total_run_spacing = spec.run_spacing * (runs.len() as f64 - 1.0);
    let last = runs.last().copied().expect("compute_runs needs a child");
    acc_sum += total_run_spacing + last.cross;
    acc_max = acc_max.max(last.main);
    ((acc_max, acc_sum), runs)
}

/// How `_positionChildren` reads sizes and what it does with each position.
enum Positioner<'a> {
    Real,
    /// `findHighestBaseline` of `computeDryBaseline`.
    DryBaseline { cc: Constraints, which: TextBaseline, result: &'a mut Option<f64> },
}

/// `_positionChildren` (wrap.dart:772).
fn position_children(
    t: &mut BoxTree,
    id: BoxId,
    spec: &WrapSpec,
    runs: &[Run],
    free: (f64, f64),
    container: (f64, f64),
    mut mode: Positioner,
) {
    let children = t.nodes[id.index()].children.clone();
    let dir = spec.direction;
    let cross_free = free.1.max(0.0);
    let (flip_main, flip_cross) = spec.axes_flipped();
    let cross_alignment = if flip_cross { spec.cross_axis_alignment.flipped() } else { spec.cross_axis_alignment };
    let (run_leading, run_between) = spec.run_alignment.distribute_space(cross_free, spec.run_spacing, runs.len(), flip_cross);
    let mut run_cross_offset = run_leading;
    let ordered: Vec<Run> = if flip_cross { runs.iter().rev().copied().collect() } else { runs.to_vec() };
    for run in ordered {
        let main_free = (container.0 - run.main).max(0.0);
        let (child_leading, child_between) = spec.alignment.distribute_space(main_free, spec.spacing, run.count, flip_main);
        let mut child_main = child_leading;
        let mut idx = run.leading as isize;
        for _ in 0..run.count {
            if idx < 0 || idx as usize >= children.len() {
                break;
            }
            let child = children[idx as usize];
            let s = match &mode {
                Positioner::Real => t.nodes[child.index()].size,
                Positioner::DryBaseline { cc, .. } => layout(t, child, *cc, true),
            };
            let child_cross_offset = cross_alignment.factor() * (run.cross - s.cross(dir));
            let o = Offset::from_axis(dir, child_main, run_cross_offset + child_cross_offset);
            match &mut mode {
                Positioner::Real => t.nodes[child.index()].offset = o,
                Positioner::DryBaseline { cc, which, result } => {
                    let b = dry_baseline(t, child, *cc, *which).map(|b| b + o.y);
                    **result = min_baseline(**result, b);
                }
            }
            child_main += s.main(dir) + child_between;
            idx += if flip_main { -1 } else { 1 };
        }
        run_cross_offset += run.cross + run_between;
    }
}

/// `_AxisSize.applyConstraints`.
fn apply_constraints(spec: &WrapSpec, c: Constraints, main: f64, cross: f64) -> (f64, f64) {
    let effective = match spec.direction {
        Axis::Horizontal => c,
        Axis::Vertical => c.flipped(),
    };
    let s = effective.constrain(Size::new(main, cross));
    (s.w, s.h)
}

/// `_computeDryLayout` (wrap.dart:656): a separate algorithm in Flutter (no precision tolerance).
fn dry_size(t: &mut BoxTree, id: BoxId, spec: &WrapSpec, c: Constraints) -> Size {
    let children = t.nodes[id.index()].children.clone();
    let (cc, limit) = spec.child_constraints(c);
    let dir = spec.direction;
    let (mut main, mut cross, mut run_main, mut run_cross) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    let mut count = 0;
    for child in children {
        let s = layout(t, child, cc, true);
        let (cm, cx) = (s.main(dir), s.cross(dir));
        if count > 0 && run_main + cm + spec.spacing > limit {
            main = main.max(run_main);
            cross += run_cross + spec.run_spacing;
            run_main = 0.0;
            run_cross = 0.0;
            count = 0;
        }
        run_main += cm;
        run_cross = run_cross.max(cx);
        if count > 0 {
            run_main += spec.spacing;
        }
        count += 1;
    }
    cross += run_cross;
    main = main.max(run_main);
    c.constrain(Size::from_axis(dir, main, cross))
}

pub(super) fn perform(t: &mut BoxTree, id: BoxId, spec: &WrapSpec, c: Constraints, dry: bool) -> Size {
    if dry {
        return dry_size(t, id, spec, c);
    }
    if t.nodes[id.index()].children.is_empty() {
        return c.smallest();
    }
    let (children_size, runs) = compute_runs(t, id, spec, c, false);
    let container = apply_constraints(spec, c, children_size.0, children_size.1);
    let free = (container.0 - children_size.0, container.1 - children_size.1);
    if free.0 < 0.0 || free.1 < 0.0 {
        t.nodes[id.index()].overflow = Some(Overflow::Visual);
    }
    position_children(t, id, spec, &runs, free, container, Positioner::Real);
    Size::from_axis(spec.direction, container.0, container.1)
}

pub(super) fn intrinsic_size(t: &mut BoxTree, id: BoxId, spec: &WrapSpec, dim: Intrinsic, extent: f64) -> f64 {
    let children = t.nodes[id.index()].children.clone();
    let horizontal = spec.direction == Axis::Horizontal;
    match (dim, horizontal) {
        (Intrinsic::MinWidth, true) => children.iter().fold(0.0, |w: f64, &c| w.max(intrinsic(t, c, dim, f64::INFINITY))),
        (Intrinsic::MaxWidth, true) => children.iter().fold(0.0, |w, &c| w + intrinsic(t, c, dim, f64::INFINITY)),
        (Intrinsic::MinWidth | Intrinsic::MaxWidth, false) => layout(t, id, Constraints::max(f64::INFINITY, extent), true).w,
        (Intrinsic::MinHeight | Intrinsic::MaxHeight, true) => layout(t, id, Constraints::max(extent, f64::INFINITY), true).h,
        (Intrinsic::MinHeight, false) => children.iter().fold(0.0, |h: f64, &c| h.max(intrinsic(t, c, dim, f64::INFINITY))),
        (Intrinsic::MaxHeight, false) => children.iter().fold(0.0, |h, &c| h + intrinsic(t, c, dim, f64::INFINITY)),
    }
}

pub(super) fn baseline_dry(t: &mut BoxTree, id: BoxId, spec: &WrapSpec, c: Constraints, which: TextBaseline) -> Option<f64> {
    if t.nodes[id.index()].children.is_empty() {
        return None;
    }
    let (cc, _) = spec.child_constraints(c);
    let (children_size, runs) = compute_runs(t, id, spec, c, true);
    let container = apply_constraints(spec, c, children_size.0, children_size.1);
    let mut result = None;
    // Flutter passes the children's size where `_positionChildren` expects the free space (wrap.dart:640).
    position_children(t, id, spec, &runs, children_size, container, Positioner::DryBaseline { cc, which, result: &mut result });
    result
}
