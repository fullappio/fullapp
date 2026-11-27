//! Single-child and leaf boxes: `rendering/proxy_box.dart` (RenderConstrainedBox :211, RenderLimitedBox :341,
//! RenderAspectRatio :447, RenderIntrinsicWidth :621, RenderIntrinsicHeight :780, RenderProxyBoxMixin :64,
//! RenderOffstage :3759) and `rendering/shifted_box.dart` (RenderPadding :109, RenderPositionedBox :378,
//! RenderConstrainedOverflowBox :589).

use super::{dry_baseline, intrinsic, layout, report, Intrinsic, Prim};
use crate::render::layout::geom::{Alignment, Constraints, Offset, Size, TextBaseline};
use crate::render::layout::tree::{BoxId, BoxTree};

/// `OverflowBoxFit`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum OverflowFit {
    #[default]
    Max,
    DeferToChild,
}

/// `RenderConstrainedOverflowBox`: replaces the parent's bounds that are given.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct OverflowSpec {
    pub alignment: Alignment,
    pub min_w: Option<f64>,
    pub max_w: Option<f64>,
    pub min_h: Option<f64>,
    pub max_h: Option<f64>,
    pub fit: OverflowFit,
}

impl OverflowSpec {
    /// `_getInnerConstraints`.
    pub fn inner(&self, c: Constraints) -> Constraints {
        Constraints {
            min_w: self.min_w.unwrap_or(c.min_w),
            max_w: self.max_w.unwrap_or(c.max_w),
            min_h: self.min_h.unwrap_or(c.min_h),
            max_h: self.max_h.unwrap_or(c.max_h),
        }
    }
}

/// A leaf whose size follows a fixed rule (conception § 3.4 `Leaf`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum LeafRule {
    /// `constraints.constrain(size)`, intrinsics = the size (`RenderSizedBox` of Flutter's tests; fixed-size
    /// indicators such as CircularProgressIndicator 36×36).
    Fixed(Size),
    /// `constraints.smallest` (an empty proxy, `SizedBox.shrink`-like leaves).
    Smallest,
    /// `constraints.biggest` (an error when unbounded: the fallback applies).
    Biggest,
}

/// A childless render box with its own layout rule.
pub trait CustomBox {
    fn name(&self) -> &'static str {
        "RenderBox"
    }
    /// `computeDryLayout` = the size `performLayout` gives.
    fn dry_layout(&self, c: Constraints) -> Size;
    fn intrinsic(&self, _dim: Intrinsic, _extent: f64) -> f64 {
        0.0
    }
    /// The baseline for a box of this size (`computeDistanceToActualBaseline`; the dry baseline uses the dry size).
    fn baseline(&self, _size: Size, _which: TextBaseline) -> Option<f64> {
        None
    }
}

impl std::fmt::Debug for dyn CustomBox {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name())
    }
}

/// Dart's `double.toString` for the error messages (`1.0`, `0.5`).
pub(crate) fn dart_double(v: f64) -> String {
    if v.is_finite() && v.fract() == 0.0 {
        format!("{v:.1}")
    } else if v.is_infinite() {
        "Infinity".to_string()
    } else {
        format!("{v}")
    }
}

fn apply_step(input: f64, step: Option<f64>) -> f64 {
    match step {
        None => input,
        Some(s) => (input / s).ceil() * s,
    }
}

/// `RenderAspectRatio._applyAspectRatio` (proxy_box.dart:505).
pub(crate) fn apply_aspect_ratio(ratio: f64, c: Constraints) -> Size {
    if c.is_tight() {
        return c.smallest();
    }
    let mut w = c.max_w;
    let mut h;
    if w.is_finite() {
        h = w / ratio;
    } else {
        h = c.max_h;
        w = h * ratio;
    }
    if w > c.max_w {
        w = c.max_w;
        h = w / ratio;
    }
    if h > c.max_h {
        h = c.max_h;
        w = h * ratio;
    }
    if w < c.min_w {
        w = c.min_w;
        h = w / ratio;
    }
    if h < c.min_h {
        h = c.min_h;
        w = h * ratio;
    }
    c.constrain(Size::new(w, h))
}

/// `RenderIntrinsicWidth._childConstraints`.
fn intrinsic_width_constraints(
    t: &mut BoxTree,
    child: BoxId,
    c: Constraints,
    step_w: Option<f64>,
    step_h: Option<f64>,
) -> Constraints {
    let w = if c.has_tight_width() {
        None
    } else {
        Some(apply_step(intrinsic(t, child, Intrinsic::MaxWidth, c.max_h), step_w))
    };
    let h = step_h.map(|_| apply_step(intrinsic(t, child, Intrinsic::MaxHeight, c.max_w), step_h));
    c.tighten(w, h)
}

/// `RenderIntrinsicHeight._childConstraints`.
fn intrinsic_height_constraints(t: &mut BoxTree, child: BoxId, c: Constraints) -> Constraints {
    if c.has_tight_height() {
        c
    } else {
        c.tighten(None, Some(intrinsic(t, child, Intrinsic::MaxHeight, c.max_w)))
    }
}

fn set_offset(t: &mut BoxTree, child: BoxId, o: Offset, dry: bool) {
    if !dry {
        t.nodes[child.index()].offset = o;
    }
}

pub(super) fn perform(
    t: &mut BoxTree,
    id: BoxId,
    prim: &Prim,
    child: Option<BoxId>,
    c: Constraints,
    dry: bool,
) -> Size {
    match prim {
        Prim::ConstrainedBox(additional) => {
            let inner = additional.enforce(c);
            match child {
                Some(ch) => {
                    let s = layout(t, ch, inner, dry);
                    set_offset(t, ch, Offset::ZERO, dry);
                    s
                }
                None => inner.constrain(Size::ZERO),
            }
        }
        Prim::LimitedBox { max_w, max_h } => {
            // `_limitConstraints`.
            let limited = Constraints {
                min_w: c.min_w,
                max_w: if c.has_bounded_width() { c.max_w } else { c.constrain_width(*max_w) },
                min_h: c.min_h,
                max_h: if c.has_bounded_height() { c.max_h } else { c.constrain_height(*max_h) },
            };
            match child {
                Some(ch) => {
                    let s = layout(t, ch, limited, dry);
                    set_offset(t, ch, Offset::ZERO, dry);
                    c.constrain(s)
                }
                None => limited.constrain(Size::ZERO),
            }
        }
        Prim::Padding(p) => match child {
            None => c.constrain(Size::new(p.horizontal(), p.vertical())),
            Some(ch) => {
                let cs = layout(t, ch, c.deflate(*p), dry);
                set_offset(t, ch, Offset::new(p.left, p.top), dry);
                c.constrain(Size::new(p.horizontal() + cs.w, p.vertical() + cs.h))
            }
        },
        Prim::Align { alignment, width_factor, height_factor } => {
            let shrink_w = width_factor.is_some() || c.max_w == f64::INFINITY;
            let shrink_h = height_factor.is_some() || c.max_h == f64::INFINITY;
            match child {
                Some(ch) => {
                    let cs = layout(t, ch, c.loosen(), dry);
                    let size = c.constrain(Size::new(
                        if shrink_w { cs.w * width_factor.unwrap_or(1.0) } else { f64::INFINITY },
                        if shrink_h { cs.h * height_factor.unwrap_or(1.0) } else { f64::INFINITY },
                    ));
                    set_offset(t, ch, alignment.along_offset(size.minus(cs)), dry);
                    size
                }
                None => c.constrain(Size::new(
                    if shrink_w { 0.0 } else { f64::INFINITY },
                    if shrink_h { 0.0 } else { f64::INFINITY },
                )),
            }
        }
        Prim::OverflowBox(spec) => {
            if dry {
                return match spec.fit {
                    OverflowFit::Max => c.biggest(),
                    // Flutter passes the outer constraints here, not the inner ones (shifted_box.dart:694).
                    OverflowFit::DeferToChild => child.map_or(c.smallest(), |ch| layout(t, ch, c, true)),
                };
            }
            match child {
                Some(ch) => {
                    let cs = layout(t, ch, spec.inner(c), false);
                    let size = match spec.fit {
                        OverflowFit::Max => c.biggest(),
                        OverflowFit::DeferToChild => c.constrain(cs),
                    };
                    set_offset(t, ch, spec.alignment.along_offset(size.minus(cs)), false);
                    size
                }
                None => match spec.fit {
                    OverflowFit::Max => c.biggest(),
                    OverflowFit::DeferToChild => c.smallest(),
                },
            }
        }
        Prim::AspectRatio(ratio) => {
            if !dry && !c.has_bounded_width() && !c.has_bounded_height() {
                report(
                    t,
                    id,
                    format!(
                        "RenderAspectRatio has unbounded constraints.\nThis RenderAspectRatio was given an aspect \
                         ratio of {} but was given both unbounded width and unbounded height constraints. Because \
                         both constraints were unbounded, this render object doesn't know how much size to consume.",
                        dart_double(*ratio)
                    ),
                );
            }
            let size = apply_aspect_ratio(*ratio, c);
            if !dry {
                if let Some(ch) = child {
                    // The size is finite unless both axes were unbounded (an error): lay the child out in the
                    // fallback size then.
                    let fallback = Size::new(
                        if size.w.is_finite() { size.w } else { 0.0 },
                        if size.h.is_finite() { size.h } else { 0.0 },
                    );
                    layout(t, ch, Constraints::tight(fallback), false);
                    set_offset(t, ch, Offset::ZERO, false);
                }
            }
            size
        }
        Prim::IntrinsicWidth { step_width, step_height } => match child {
            None => c.smallest(),
            Some(ch) => {
                let cc = intrinsic_width_constraints(t, ch, c, *step_width, *step_height);
                let s = layout(t, ch, cc, dry);
                set_offset(t, ch, Offset::ZERO, dry);
                s
            }
        },
        Prim::IntrinsicHeight => match child {
            None => c.smallest(),
            Some(ch) => {
                let cc = intrinsic_height_constraints(t, ch, c);
                let s = layout(t, ch, cc, dry);
                set_offset(t, ch, Offset::ZERO, dry);
                s
            }
        },
        Prim::Offstage(true) => {
            // `sizedByParent`: the child is still laid out (to keep its state), but takes no room.
            if !dry {
                if let Some(ch) = child {
                    layout(t, ch, c, false);
                    set_offset(t, ch, Offset::ZERO, false);
                }
            }
            c.smallest()
        }
        Prim::Proxy | Prim::Offstage(false) => match child {
            Some(ch) => {
                let s = layout(t, ch, c, dry);
                set_offset(t, ch, Offset::ZERO, dry);
                s
            }
            None => c.smallest(),
        },
        Prim::Leaf(rule) => match rule {
            LeafRule::Fixed(s) => c.constrain(*s),
            LeafRule::Smallest => c.smallest(),
            LeafRule::Biggest => c.biggest(),
        },
        Prim::Custom(b) => b.dry_layout(c),
        Prim::InputPadding(min) => match child {
            // `_RenderInputPadding._computeSize` (button_style_button.dart:697) and `performLayout`.
            Some(ch) => {
                let cs = layout(t, ch, c, dry);
                let size = c.constrain(Size::new(cs.w.max(min.w), cs.h.max(min.h)));
                set_offset(t, ch, Alignment::CENTER.along_offset(size.minus(cs)), dry);
                size
            }
            None => Size::ZERO,
        },
        Prim::Flex(_)
        | Prim::Stack(_)
        | Prim::Wrap(_)
        | Prim::Paragraph(_)
        | Prim::ScrollView { .. }
        | Prim::Viewport(_)
        | Prim::ListTile(_)
        | Prim::InputDecorator(_)
        | Prim::Chip(_)
        | Prim::StickyHeader { .. }
        | Prim::Slidable(_)
        | Prim::RotatedBox { .. }
        | Prim::FittedBox
        | Prim::ConstrainedBy(_)
        | Prim::Table(_)
        | Prim::LayoutBuilder(_) => {
            unreachable!("multi-child primitives have their own module")
        }
    }
}

pub(super) fn intrinsic_size(t: &mut BoxTree, prim: &Prim, child: Option<BoxId>, dim: Intrinsic, extent: f64) -> f64 {
    let child_or_zero = |t: &mut BoxTree, d: Intrinsic, e: f64| child.map_or(0.0, |ch| intrinsic(t, ch, d, e));
    match prim {
        Prim::ConstrainedBox(a) => {
            // proxy_box.dart:235-290: a tight bounded axis answers directly, else the child's clamped value.
            let (bounded_tight, infinite) = if dim.is_width() {
                (a.has_bounded_width() && a.has_tight_width(), a.has_infinite_width())
            } else {
                (a.has_bounded_height() && a.has_tight_height(), a.has_infinite_height())
            };
            if bounded_tight {
                return if dim.is_width() { a.min_w } else { a.min_h };
            }
            let v = child_or_zero(t, dim, extent);
            if infinite {
                v
            } else if dim.is_width() {
                a.constrain_width(v)
            } else {
                a.constrain_height(v)
            }
        }
        Prim::Padding(p) => {
            // "Relies on double.infinity absorption" (shifted_box.dart:167).
            let (inner_extent, add) = if dim.is_width() {
                ((extent - p.vertical()).max(0.0), p.horizontal())
            } else {
                ((extent - p.horizontal()).max(0.0), p.vertical())
            };
            match child {
                Some(ch) => intrinsic(t, ch, dim, inner_extent) + add,
                None => add,
            }
        }
        Prim::Align { width_factor, height_factor, .. } => {
            let f = if dim.is_width() { width_factor } else { height_factor };
            child_or_zero(t, dim, extent) * f.unwrap_or(1.0)
        }
        Prim::AspectRatio(r) => {
            if extent.is_finite() {
                if dim.is_width() {
                    extent * r
                } else {
                    extent / r
                }
            } else {
                child_or_zero(t, dim, extent)
            }
        }
        Prim::IntrinsicWidth { step_width, step_height } => {
            let Some(ch) = child else { return 0.0 };
            match dim {
                // computeMinIntrinsicWidth = getMaxIntrinsicWidth.
                Intrinsic::MinWidth | Intrinsic::MaxWidth => {
                    apply_step(intrinsic(t, ch, Intrinsic::MaxWidth, extent), *step_width)
                }
                Intrinsic::MinHeight | Intrinsic::MaxHeight => {
                    let w = if extent.is_finite() {
                        extent
                    } else {
                        apply_step(intrinsic(t, ch, Intrinsic::MaxWidth, f64::INFINITY), *step_width)
                    };
                    apply_step(intrinsic(t, ch, dim, w), *step_height)
                }
            }
        }
        Prim::IntrinsicHeight => {
            let Some(ch) = child else { return 0.0 };
            match dim {
                Intrinsic::MinWidth | Intrinsic::MaxWidth => {
                    let h = if extent.is_finite() {
                        extent
                    } else {
                        intrinsic(t, ch, Intrinsic::MaxHeight, f64::INFINITY)
                    };
                    intrinsic(t, ch, dim, h)
                }
                // computeMinIntrinsicHeight = getMaxIntrinsicHeight.
                Intrinsic::MinHeight | Intrinsic::MaxHeight => intrinsic(t, ch, Intrinsic::MaxHeight, extent),
            }
        }
        Prim::Offstage(true) => 0.0,
        Prim::Leaf(LeafRule::Fixed(s)) => {
            if dim.is_width() {
                s.w
            } else {
                s.h
            }
        }
        Prim::Leaf(_) => 0.0,
        Prim::Custom(b) => b.intrinsic(dim, extent),
        Prim::InputPadding(min) => match child {
            Some(ch) => intrinsic(t, ch, dim, extent).max(if dim.is_width() { min.w } else { min.h }),
            None => 0.0,
        },
        // Proxies, LimitedBox, OverflowBox: the child's.
        _ => child_or_zero(t, dim, extent),
    }
}

pub(super) fn baseline_dry(
    t: &mut BoxTree,
    prim: &Prim,
    child: Option<BoxId>,
    c: Constraints,
    which: TextBaseline,
) -> Option<f64> {
    match prim {
        Prim::Leaf(_) => None,
        Prim::Custom(b) => b.baseline(b.dry_layout(c), which),
        Prim::Offstage(true) => None,
        // RenderPositionedBox does not implement computeDryBaseline: RenderBox's default answers null (and asserts
        // in debug).
        Prim::Align { .. } => None,
        _ => {
            let ch = child?;
            match prim {
                Prim::ConstrainedBox(a) => dry_baseline(t, ch, a.enforce(c), which),
                Prim::Padding(p) => dry_baseline(t, ch, c.deflate(*p), which).map(|b| b + p.top),
                Prim::AspectRatio(r) => {
                    let s = apply_aspect_ratio(*r, c);
                    dry_baseline(t, ch, Constraints::tight(s), which)
                }
                Prim::IntrinsicWidth { step_width, step_height } => {
                    let cc = intrinsic_width_constraints(t, ch, c, *step_width, *step_height);
                    dry_baseline(t, ch, cc, which)
                }
                Prim::IntrinsicHeight => {
                    let cc = intrinsic_height_constraints(t, ch, c);
                    dry_baseline(t, ch, cc, which)
                }
                Prim::InputPadding(min) => {
                    let b = dry_baseline(t, ch, c, which)?;
                    let cs = layout(t, ch, c, true);
                    let size = c.constrain(Size::new(cs.w.max(min.w), cs.h.max(min.h)));
                    Some(b + Alignment::CENTER.along_offset(size.minus(cs)).y)
                }
                Prim::OverflowBox(spec) => {
                    let inner = spec.inner(c);
                    let b = dry_baseline(t, ch, inner, which)?;
                    let cs = layout(t, ch, inner, true);
                    let size = match spec.fit {
                        OverflowFit::Max => c.biggest(),
                        OverflowFit::DeferToChild => layout(t, ch, c, true),
                    };
                    Some(b + spec.alignment.along_offset(size.minus(cs)).y)
                }
                // Proxies and LimitedBox (which inherits the proxy's: the outer constraints).
                _ => dry_baseline(t, ch, c, which),
            }
        }
    }
}
