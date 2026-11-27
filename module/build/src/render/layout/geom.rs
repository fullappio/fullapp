//! Geometry of the layout engine, in logical pixels (dp), `f64` like Flutter's `double`.
//! Port of `dart:ui` `Size` / `Offset` / `Rect`, `painting/edge_insets.dart`, `painting/alignment.dart` and
//! `rendering/box.dart` `BoxConstraints` (Flutter 3.38.9, framework 67323de285).

/// `foundation/constants.dart` `precisionErrorTolerance`.
pub const PRECISION_ERROR_TOLERANCE: f64 = 1e-10;

/// `foundation/math.dart` `clampDouble`: unlike `f64::clamp`, never panics when `min > max` (the lower bound wins
/// first, as in Dart) and maps NaN to `max`.
pub fn clamp_double(x: f64, min: f64, max: f64) -> f64 {
    if x < min {
        min
    } else if x > max {
        max
    } else if x.is_nan() {
        max
    } else {
        x
    }
}

/// `ui.lerpDouble` for non-null values.
pub fn lerp_double(a: f64, b: f64, t: f64) -> f64 {
    a * (1.0 - t) + b * t
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Size {
    pub w: f64,
    pub h: f64,
}

impl Size {
    pub const ZERO: Size = Size { w: 0.0, h: 0.0 };
    pub const INFINITE: Size = Size { w: f64::INFINITY, h: f64::INFINITY };

    pub const fn new(w: f64, h: f64) -> Size {
        Size { w, h }
    }
    pub const fn square(d: f64) -> Size {
        Size { w: d, h: d }
    }
    pub fn is_finite(self) -> bool {
        self.w.is_finite() && self.h.is_finite()
    }
    /// `Size.isEmpty`: no area.
    pub fn is_empty(self) -> bool {
        self.w <= 0.0 || self.h <= 0.0
    }
    pub fn flipped(self) -> Size {
        Size { w: self.h, h: self.w }
    }
    /// `size - other as Offset`.
    pub fn minus(self, other: Size) -> Offset {
        Offset { x: self.w - other.w, y: self.h - other.h }
    }
    /// Main / cross extents for a flex or wrap direction (`_AxisSize.fromSize`).
    pub fn main(self, axis: Axis) -> f64 {
        match axis {
            Axis::Horizontal => self.w,
            Axis::Vertical => self.h,
        }
    }
    pub fn cross(self, axis: Axis) -> f64 {
        match axis {
            Axis::Horizontal => self.h,
            Axis::Vertical => self.w,
        }
    }
    /// Builds a size from main / cross extents (`_AxisSize.toSize`).
    pub fn from_axis(axis: Axis, main: f64, cross: f64) -> Size {
        match axis {
            Axis::Horizontal => Size { w: main, h: cross },
            Axis::Vertical => Size { w: cross, h: main },
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Offset {
    pub x: f64,
    pub y: f64,
}

impl Offset {
    pub const ZERO: Offset = Offset { x: 0.0, y: 0.0 };
    pub const fn new(x: f64, y: f64) -> Offset {
        Offset { x, y }
    }
    pub fn plus(self, o: Offset) -> Offset {
        Offset { x: self.x + o.x, y: self.y + o.y }
    }
    pub fn from_axis(axis: Axis, main: f64, cross: f64) -> Offset {
        match axis {
            Axis::Horizontal => Offset { x: main, y: cross },
            Axis::Vertical => Offset { x: cross, y: main },
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub const fn new(x: f64, y: f64, w: f64, h: f64) -> Rect {
        Rect { x, y, w, h }
    }
    pub fn from_origin_size(o: Offset, s: Size) -> Rect {
        Rect { x: o.x, y: o.y, w: s.w, h: s.h }
    }
    pub fn right(self) -> f64 {
        self.x + self.w
    }
    pub fn bottom(self) -> f64 {
        self.y + self.h
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub enum Axis {
    #[default]
    Horizontal,
    Vertical,
}

impl Axis {
    pub fn flip(self) -> Axis {
        match self {
            Axis::Horizontal => Axis::Vertical,
            Axis::Vertical => Axis::Horizontal,
        }
    }
}

/// `ui.TextDirection`. The export always writes LTR; RTL is kept because the Flutter tests use it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TextDirection {
    #[default]
    Ltr,
    Rtl,
}

/// `painting/basic_types.dart` `VerticalDirection`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum VerticalDirection {
    #[default]
    Down,
    Up,
}

/// `ui.TextBaseline`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Default)]
pub enum TextBaseline {
    #[default]
    Alphabetic,
    Ideographic,
}

/// `EdgeInsets` (already resolved: the export only writes LTR insets).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Edges {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
}

impl Edges {
    pub const ZERO: Edges = Edges { left: 0.0, top: 0.0, right: 0.0, bottom: 0.0 };
    pub const fn ltrb(left: f64, top: f64, right: f64, bottom: f64) -> Edges {
        Edges { left, top, right, bottom }
    }
    pub const fn all(v: f64) -> Edges {
        Edges { left: v, top: v, right: v, bottom: v }
    }
    pub const fn symmetric(horizontal: f64, vertical: f64) -> Edges {
        Edges { left: horizontal, top: vertical, right: horizontal, bottom: vertical }
    }
    pub fn horizontal(self) -> f64 {
        self.left + self.right
    }
    pub fn vertical(self) -> f64 {
        self.top + self.bottom
    }
    pub fn add(self, o: Edges) -> Edges {
        Edges {
            left: self.left + o.left,
            top: self.top + o.top,
            right: self.right + o.right,
            bottom: self.bottom + o.bottom,
        }
    }
    pub fn is_non_negative(self) -> bool {
        self.left >= 0.0 && self.top >= 0.0 && self.right >= 0.0 && self.bottom >= 0.0
    }
}

/// `painting/alignment.dart` `Alignment`, resolved for LTR (`AlignmentDirectional.topStart` = `TOP_LEFT`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Alignment {
    pub x: f64,
    pub y: f64,
}

impl Default for Alignment {
    fn default() -> Self {
        Alignment::CENTER
    }
}

impl Alignment {
    pub const TOP_LEFT: Alignment = Alignment { x: -1.0, y: -1.0 };
    pub const TOP_CENTER: Alignment = Alignment { x: 0.0, y: -1.0 };
    pub const TOP_RIGHT: Alignment = Alignment { x: 1.0, y: -1.0 };
    pub const CENTER_LEFT: Alignment = Alignment { x: -1.0, y: 0.0 };
    pub const CENTER: Alignment = Alignment { x: 0.0, y: 0.0 };
    pub const CENTER_RIGHT: Alignment = Alignment { x: 1.0, y: 0.0 };
    pub const BOTTOM_LEFT: Alignment = Alignment { x: -1.0, y: 1.0 };
    pub const BOTTOM_CENTER: Alignment = Alignment { x: 0.0, y: 1.0 };
    pub const BOTTOM_RIGHT: Alignment = Alignment { x: 1.0, y: 1.0 };

    pub const fn new(x: f64, y: f64) -> Alignment {
        Alignment { x, y }
    }
    /// `Alignment.alongOffset`: the offset of a child in the free space `other` (parent size − child size).
    pub fn along_offset(self, other: Offset) -> Offset {
        let cx = other.x / 2.0;
        let cy = other.y / 2.0;
        Offset { x: cx + self.x * cx, y: cy + self.y * cy }
    }
    /// `AlignmentDirectional.resolve`: `start` is left in LTR, right in RTL.
    pub fn resolve_directional(start: f64, y: f64, dir: TextDirection) -> Alignment {
        match dir {
            TextDirection::Ltr => Alignment { x: start, y },
            TextDirection::Rtl => Alignment { x: -start, y },
        }
    }
}

/// `rendering/box.dart` `BoxConstraints`. Every operation keeps the arithmetic (and the clamping order) of Flutter.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Constraints {
    pub min_w: f64,
    pub max_w: f64,
    pub min_h: f64,
    pub max_h: f64,
}

impl Default for Constraints {
    /// `const BoxConstraints()`: unconstrained.
    fn default() -> Self {
        Constraints::UNCONSTRAINED
    }
}

impl Constraints {
    pub const UNCONSTRAINED: Constraints =
        Constraints { min_w: 0.0, max_w: f64::INFINITY, min_h: 0.0, max_h: f64::INFINITY };

    pub const fn new(min_w: f64, max_w: f64, min_h: f64, max_h: f64) -> Constraints {
        Constraints { min_w, max_w, min_h, max_h }
    }
    /// `BoxConstraints(maxWidth:, maxHeight:)` with zero minimums.
    pub const fn max(max_w: f64, max_h: f64) -> Constraints {
        Constraints { min_w: 0.0, max_w, min_h: 0.0, max_h }
    }
    pub fn tight(s: Size) -> Constraints {
        Constraints { min_w: s.w, max_w: s.w, min_h: s.h, max_h: s.h }
    }
    pub fn tight_for(w: Option<f64>, h: Option<f64>) -> Constraints {
        Constraints {
            min_w: w.unwrap_or(0.0),
            max_w: w.unwrap_or(f64::INFINITY),
            min_h: h.unwrap_or(0.0),
            max_h: h.unwrap_or(f64::INFINITY),
        }
    }
    /// `BoxConstraints.tightForFinite`: tight on the finite axes only.
    pub fn tight_for_finite(w: f64, h: f64) -> Constraints {
        Constraints {
            min_w: if w != f64::INFINITY { w } else { 0.0 },
            max_w: if w != f64::INFINITY { w } else { f64::INFINITY },
            min_h: if h != f64::INFINITY { h } else { 0.0 },
            max_h: if h != f64::INFINITY { h } else { f64::INFINITY },
        }
    }
    pub fn loose(s: Size) -> Constraints {
        Constraints { min_w: 0.0, max_w: s.w, min_h: 0.0, max_h: s.h }
    }
    /// `const BoxConstraints.expand()`.
    pub const fn expand() -> Constraints {
        Constraints { min_w: f64::INFINITY, max_w: f64::INFINITY, min_h: f64::INFINITY, max_h: f64::INFINITY }
    }
    /// `BoxConstraints.expand(width:, height:)`.
    pub fn expand_to(w: Option<f64>, h: Option<f64>) -> Constraints {
        Constraints {
            min_w: w.unwrap_or(f64::INFINITY),
            max_w: w.unwrap_or(f64::INFINITY),
            min_h: h.unwrap_or(f64::INFINITY),
            max_h: h.unwrap_or(f64::INFINITY),
        }
    }

    pub fn deflate(self, e: Edges) -> Constraints {
        let horizontal = e.horizontal();
        let vertical = e.vertical();
        let min_w = (self.min_w - horizontal).max(0.0);
        let min_h = (self.min_h - vertical).max(0.0);
        Constraints {
            min_w,
            max_w: min_w.max(self.max_w - horizontal),
            min_h,
            max_h: min_h.max(self.max_h - vertical),
        }
    }
    pub fn loosen(self) -> Constraints {
        Constraints { min_w: 0.0, max_w: self.max_w, min_h: 0.0, max_h: self.max_h }
    }
    /// box.dart:222 — each bound of `self` clamped into `[outer.min, outer.max]`.
    pub fn enforce(self, outer: Constraints) -> Constraints {
        Constraints {
            min_w: clamp_double(self.min_w, outer.min_w, outer.max_w),
            max_w: clamp_double(self.max_w, outer.min_w, outer.max_w),
            min_h: clamp_double(self.min_h, outer.min_h, outer.max_h),
            max_h: clamp_double(self.max_h, outer.min_h, outer.max_h),
        }
    }
    pub fn tighten(self, w: Option<f64>, h: Option<f64>) -> Constraints {
        Constraints {
            min_w: w.map_or(self.min_w, |w| clamp_double(w, self.min_w, self.max_w)),
            max_w: w.map_or(self.max_w, |w| clamp_double(w, self.min_w, self.max_w)),
            min_h: h.map_or(self.min_h, |h| clamp_double(h, self.min_h, self.max_h)),
            max_h: h.map_or(self.max_h, |h| clamp_double(h, self.min_h, self.max_h)),
        }
    }
    pub fn flipped(self) -> Constraints {
        Constraints { min_w: self.min_h, max_w: self.max_h, min_h: self.min_w, max_h: self.max_w }
    }
    pub fn width_constraints(self) -> Constraints {
        Constraints { min_w: self.min_w, max_w: self.max_w, min_h: 0.0, max_h: f64::INFINITY }
    }
    pub fn height_constraints(self) -> Constraints {
        Constraints { min_w: 0.0, max_w: f64::INFINITY, min_h: self.min_h, max_h: self.max_h }
    }
    pub fn constrain_width(self, w: f64) -> f64 {
        clamp_double(w, self.min_w, self.max_w)
    }
    pub fn constrain_height(self, h: f64) -> f64 {
        clamp_double(h, self.min_h, self.max_h)
    }
    pub fn constrain(self, s: Size) -> Size {
        Size { w: self.constrain_width(s.w), h: self.constrain_height(s.h) }
    }
    pub fn constrain_dimensions(self, w: f64, h: f64) -> Size {
        Size { w: self.constrain_width(w), h: self.constrain_height(h) }
    }
    /// `constrainSizeAndAttemptToPreserveAspectRatio` (images).
    pub fn constrain_size_and_attempt_to_preserve_aspect_ratio(self, s: Size) -> Size {
        if self.is_tight() {
            return self.smallest();
        }
        if s.is_empty() {
            return self.constrain(s);
        }
        let mut w = s.w;
        let mut h = s.h;
        let ratio = w / h;
        if w > self.max_w {
            w = self.max_w;
            h = w / ratio;
        }
        if h > self.max_h {
            h = self.max_h;
            w = h * ratio;
        }
        if w < self.min_w {
            w = self.min_w;
            h = w / ratio;
        }
        if h < self.min_h {
            h = self.min_h;
            w = h * ratio;
        }
        Size { w: self.constrain_width(w), h: self.constrain_height(h) }
    }
    pub fn biggest(self) -> Size {
        Size { w: self.constrain_width(f64::INFINITY), h: self.constrain_height(f64::INFINITY) }
    }
    pub fn smallest(self) -> Size {
        Size { w: self.constrain_width(0.0), h: self.constrain_height(0.0) }
    }
    pub fn has_tight_width(self) -> bool {
        self.min_w >= self.max_w
    }
    pub fn has_tight_height(self) -> bool {
        self.min_h >= self.max_h
    }
    pub fn is_tight(self) -> bool {
        self.has_tight_width() && self.has_tight_height()
    }
    pub fn has_bounded_width(self) -> bool {
        self.max_w < f64::INFINITY
    }
    pub fn has_bounded_height(self) -> bool {
        self.max_h < f64::INFINITY
    }
    pub fn has_infinite_width(self) -> bool {
        self.min_w >= f64::INFINITY
    }
    pub fn has_infinite_height(self) -> bool {
        self.min_h >= f64::INFINITY
    }
    pub fn is_satisfied_by(self, s: Size) -> bool {
        self.min_w <= s.w && s.w <= self.max_w && self.min_h <= s.h && s.h <= self.max_h
    }
    pub fn is_normalized(self) -> bool {
        self.min_w >= 0.0 && self.min_w <= self.max_w && self.min_h >= 0.0 && self.min_h <= self.max_h
    }
    pub fn normalize(self) -> Constraints {
        if self.is_normalized() {
            return self;
        }
        let min_w = if self.min_w >= 0.0 { self.min_w } else { 0.0 };
        let min_h = if self.min_h >= 0.0 { self.min_h } else { 0.0 };
        Constraints {
            min_w,
            max_w: if min_w > self.max_w { min_w } else { self.max_w },
            min_h,
            max_h: if min_h > self.max_h { min_h } else { self.max_h },
        }
    }
    /// `operator *`.
    pub fn scale(self, f: f64) -> Constraints {
        Constraints { min_w: self.min_w * f, max_w: self.max_w * f, min_h: self.min_h * f, max_h: self.max_h * f }
    }
    /// `operator /`.
    pub fn div(self, f: f64) -> Constraints {
        Constraints { min_w: self.min_w / f, max_w: self.max_w / f, min_h: self.min_h / f, max_h: self.max_h / f }
    }
    /// `operator ~/` (truncating division).
    pub fn trunc_div(self, f: f64) -> Constraints {
        Constraints {
            min_w: (self.min_w / f).trunc(),
            max_w: (self.max_w / f).trunc(),
            min_h: (self.min_h / f).trunc(),
            max_h: (self.max_h / f).trunc(),
        }
    }
    /// `operator %` (Dart's `%` is the Euclidean remainder).
    pub fn rem(self, f: f64) -> Constraints {
        Constraints {
            min_w: self.min_w.rem_euclid(f),
            max_w: self.max_w.rem_euclid(f),
            min_h: self.min_h.rem_euclid(f),
            max_h: self.max_h.rem_euclid(f),
        }
    }
    /// `BoxConstraints.lerp`. `Err` where Flutter asserts (finite bounds interpolated with infinite ones).
    pub fn lerp(a: Option<Constraints>, b: Option<Constraints>, t: f64) -> Result<Option<Constraints>, &'static str> {
        match (a, b) {
            (None, None) => Ok(None),
            (Some(a), Some(b)) if a == b => Ok(Some(a)),
            (None, Some(b)) => Ok(Some(b.scale(t))),
            (Some(a), None) => Ok(Some(a.scale(1.0 - t))),
            (Some(a), Some(b)) => {
                let pairs = [(a.min_w, b.min_w), (a.max_w, b.max_w), (a.min_h, b.min_h), (a.max_h, b.max_h)];
                for (x, y) in pairs {
                    let ok = (x.is_finite() && y.is_finite()) || (x == f64::INFINITY && y == f64::INFINITY);
                    if !ok {
                        return Err("Cannot interpolate between finite constraints and unbounded constraints.");
                    }
                }
                let l = |x: f64, y: f64| if x.is_finite() { lerp_double(x, y, t) } else { f64::INFINITY };
                Ok(Some(Constraints {
                    min_w: l(a.min_w, b.min_w),
                    max_w: l(a.max_w, b.max_w),
                    min_h: l(a.min_h, b.min_h),
                    max_h: l(a.max_h, b.max_h),
                }))
            }
        }
    }
    /// Main-axis maximum for a flex direction.
    pub fn max_main(self, axis: Axis) -> f64 {
        match axis {
            Axis::Horizontal => self.max_w,
            Axis::Vertical => self.max_h,
        }
    }
    /// Bit pattern used as a cache key.
    pub fn key(self) -> [u64; 4] {
        [self.min_w.to_bits(), self.max_w.to_bits(), self.min_h.to_bits(), self.max_h.to_bits()]
    }
}

impl std::fmt::Display for Constraints {
    /// `BoxConstraints.toString`, used in the error messages.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let annotation = if self.is_normalized() { "" } else { "; NOT NORMALIZED" };
        if self.min_w == f64::INFINITY && self.min_h == f64::INFINITY {
            return write!(f, "BoxConstraints(biggest{annotation})");
        }
        if self.min_w == 0.0 && self.max_w == f64::INFINITY && self.min_h == 0.0 && self.max_h == f64::INFINITY {
            return write!(f, "BoxConstraints(unconstrained{annotation})");
        }
        fn fixed(v: f64) -> String {
            if v.is_infinite() {
                "Infinity".to_string()
            } else {
                format!("{v:.1}")
            }
        }
        let describe = |min: f64, max: f64, dim: &str| {
            if min == max {
                format!("{dim}={}", fixed(min))
            } else {
                format!("{}<={dim}<={}", fixed(min), fixed(max))
            }
        };
        write!(f, "BoxConstraints({}, {}{annotation})", describe(self.min_w, self.max_w, "w"), describe(self.min_h, self.max_h, "h"))
    }
}
