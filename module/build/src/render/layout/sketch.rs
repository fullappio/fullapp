//! What a widget paints itself with the new engine (conception § 3.18, contenu réservé) : the `paint` of a
//! `CustomPainter` or of a package's render object (a progress ring, a chart's lines, a barcode's modules), as
//! `ui.Path`s drawn with a `ui.Paint`, in the root's dp. A box carries its painter as `Special::Sketch`: a function of
//! the box's rectangle (after layout) that returns display-list ops, `Op::Path` for the shapes and any other op
//! (a paragraph laid out at paint, a picture). Paths are always drawn by Skia (`paint_skia`), the painter of Flutter's
//! engine: the same anti-aliasing, caps, joins and arcs as `Canvas.drawPath`.

use super::geom::{Offset, Rect};
use super::paint::Op;
use super::tree::ShaderGradient;
use std::rc::Rc;

/// One verb of a [`Path`] (`ui.Path`'s methods).
#[derive(Clone, Debug, PartialEq)]
pub enum Seg {
    MoveTo(Offset),
    LineTo(Offset),
    QuadTo(Offset, Offset),
    CubicTo(Offset, Offset, Offset),
    /// `Path.arcTo(oval, startAngle, sweepAngle, forceMoveTo)`, radians, clockwise from the positive x axis.
    ArcTo { oval: Rect, start: f64, sweep: f64, force_move: bool },
    /// `Path.addArc(oval, startAngle, sweepAngle)`.
    AddArc { oval: Rect, start: f64, sweep: f64 },
    AddRect(Rect),
    /// Radii top-left, top-right, bottom-right, bottom-left (circular).
    AddRRect(Rect, [f64; 4]),
    AddOval(Rect),
    Close,
}

/// `ui.Path`: verbs in the root's dp, filled by the non-zero rule unless `even_odd`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Path {
    pub segs: Vec<Seg>,
    pub even_odd: bool,
}

impl Path {
    pub fn new() -> Path {
        Path::default()
    }
    pub fn move_to(&mut self, x: f64, y: f64) -> &mut Path {
        self.segs.push(Seg::MoveTo(Offset::new(x, y)));
        self
    }
    pub fn line_to(&mut self, x: f64, y: f64) -> &mut Path {
        self.segs.push(Seg::LineTo(Offset::new(x, y)));
        self
    }
    pub fn quad_to(&mut self, x1: f64, y1: f64, x2: f64, y2: f64) -> &mut Path {
        self.segs.push(Seg::QuadTo(Offset::new(x1, y1), Offset::new(x2, y2)));
        self
    }
    pub fn cubic_to(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, x3: f64, y3: f64) -> &mut Path {
        self.segs.push(Seg::CubicTo(Offset::new(x1, y1), Offset::new(x2, y2), Offset::new(x3, y3)));
        self
    }
    pub fn arc_to(&mut self, oval: Rect, start: f64, sweep: f64, force_move: bool) -> &mut Path {
        self.segs.push(Seg::ArcTo { oval, start, sweep, force_move });
        self
    }
    pub fn add_arc(&mut self, oval: Rect, start: f64, sweep: f64) -> &mut Path {
        self.segs.push(Seg::AddArc { oval, start, sweep });
        self
    }
    pub fn add_rect(&mut self, r: Rect) -> &mut Path {
        self.segs.push(Seg::AddRect(r));
        self
    }
    pub fn add_rrect(&mut self, r: Rect, radius: [f64; 4]) -> &mut Path {
        self.segs.push(Seg::AddRRect(r, radius));
        self
    }
    pub fn add_oval(&mut self, r: Rect) -> &mut Path {
        self.segs.push(Seg::AddOval(r));
        self
    }
    pub fn add_circle(&mut self, c: Offset, radius: f64) -> &mut Path {
        self.add_oval(Rect::new(c.x - radius, c.y - radius, 2.0 * radius, 2.0 * radius))
    }
    pub fn close(&mut self) -> &mut Path {
        self.segs.push(Seg::Close);
        self
    }
    pub fn is_empty(&self) -> bool {
        self.segs.is_empty()
    }
    /// A rectangle (the path's own, before any stroke) around every point the verbs name.
    pub fn bounds(&self) -> Option<Rect> {
        let mut b: Option<(f64, f64, f64, f64)> = None;
        let mut add = |x: f64, y: f64| {
            b = Some(match b {
                None => (x, y, x, y),
                Some((x0, y0, x1, y1)) => (x0.min(x), y0.min(y), x1.max(x), y1.max(y)),
            });
        };
        for s in &self.segs {
            match s {
                Seg::MoveTo(p) | Seg::LineTo(p) => add(p.x, p.y),
                Seg::QuadTo(a, p) => {
                    add(a.x, a.y);
                    add(p.x, p.y);
                }
                Seg::CubicTo(a, c, p) => {
                    add(a.x, a.y);
                    add(c.x, c.y);
                    add(p.x, p.y);
                }
                Seg::ArcTo { oval: r, .. } | Seg::AddArc { oval: r, .. } | Seg::AddRect(r) | Seg::AddRRect(r, _) | Seg::AddOval(r) => {
                    add(r.x, r.y);
                    add(r.right(), r.bottom());
                }
                Seg::Close => {}
            }
        }
        b.map(|(x0, y0, x1, y1)| Rect::new(x0, y0, x1 - x0, y1 - y0))
    }
}

/// `StrokeCap`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Cap {
    #[default]
    Butt,
    Round,
    Square,
}

/// `StrokeJoin`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Join {
    #[default]
    Miter,
    Round,
    Bevel,
}

/// `PaintingStyle.stroke` with its width, cap and join.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stroke {
    pub width: f64,
    pub cap: Cap,
    pub join: Join,
}

/// `ui.Paint`: a colour (ARGB) or a gradient over a rectangle, filled or stroked.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchPaint {
    pub color: u32,
    pub stroke: Option<Stroke>,
    pub shader: Option<(ShaderGradient, Rect)>,
    pub anti_alias: bool,
    /// Dash intervals (on, off, …) along the path, from its start (`dashPath` / `DashPathEffect`).
    pub dash: Option<Vec<f64>>,
}

impl SketchPaint {
    pub fn fill(color: u32) -> SketchPaint {
        SketchPaint { color, stroke: None, shader: None, anti_alias: true, dash: None }
    }
    pub fn stroke(color: u32, width: f64, cap: Cap) -> SketchPaint {
        SketchPaint { color, stroke: Some(Stroke { width, cap, join: Join::Miter }), shader: None, anti_alias: true, dash: None }
    }
    pub fn with_join(mut self, join: Join) -> SketchPaint {
        if let Some(s) = &mut self.stroke {
            s.join = join;
        }
        self
    }
    pub fn with_dash(mut self, dash: Option<Vec<f64>>) -> SketchPaint {
        self.dash = dash.filter(|d| d.len() >= 2 && d.iter().any(|v| *v > 0.0));
        self
    }
    /// How far the paint reaches out of the path (half a stroke, more at a miter join).
    pub fn outset(&self) -> f64 {
        match self.stroke {
            Some(s) => s.width * if s.join == Join::Miter { 2.0 } else { 0.5 } + 1.0,
            None => 1.0,
        }
    }
}

/// A path op.
pub fn path(path: Path, paint: SketchPaint) -> Op {
    Op::Path { path: Rc::new(path), paint }
}

/// A filled rectangle op (`Canvas.drawRect`).
pub fn rect(r: Rect, color: u32) -> Op {
    Op::Fill { rect: r, radius: [0.0; 4], circle: false, color }
}

/// `Canvas.drawLine(p1, p2, paint)`.
pub fn line(a: Offset, b: Offset, paint: SketchPaint) -> Op {
    let mut p = Path::new();
    p.move_to(a.x, a.y).line_to(b.x, b.y);
    path(p, paint)
}

/// A painter: the ops of a box from its rectangle in the root's dp, at paint.
pub type SketchFn = Rc<dyn Fn(Rect) -> Vec<Op>>;
