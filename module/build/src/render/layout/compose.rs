use super::geom::{Alignment, Constraints, Edges};
use super::prim::{FlexSpec, LeafRule, ParagraphBox, Prim, StackSpec, WrapSpec};
use super::text::{ParagraphSpec, TextEngine};
use super::tree::{BoxId, BoxTree, Decoration, DecorationPosition, FlexFit, Origin, Paint, Positioned, RBox, Transform};
use std::rc::Rc;

pub fn single(t: &mut BoxTree, prim: Prim, child: Option<BoxId>, flutter: &'static str) -> BoxId {
    let mut b = RBox::new(prim);
    b.children = child.into_iter().collect();
    b.origin = Origin { flutter, ..Origin::default() };
    t.add(b)
}

pub fn multi(t: &mut BoxTree, prim: Prim, children: &[BoxId], flutter: &'static str) -> BoxId {
    let mut b = RBox::new(prim);
    b.children = children.to_vec();
    b.origin = Origin { flutter, ..Origin::default() };
    t.add(b)
}

pub fn proxy(t: &mut BoxTree, paint: Paint, child: Option<BoxId>, flutter: &'static str) -> BoxId {
    let id = single(t, Prim::Proxy, child, flutter);
    t.node_mut(id).paint = paint;
    id
}

pub fn constrained_box(t: &mut BoxTree, c: Constraints, child: Option<BoxId>) -> BoxId {
    single(t, Prim::ConstrainedBox(c), child, "ConstrainedBox")
}

pub fn sized_box(t: &mut BoxTree, w: Option<f64>, h: Option<f64>, child: Option<BoxId>) -> BoxId {
    single(t, Prim::ConstrainedBox(Constraints::tight_for(w, h)), child, "SizedBox")
}

pub fn sized_box_shrink(t: &mut BoxTree, child: Option<BoxId>) -> BoxId {
    sized_box(t, Some(0.0), Some(0.0), child)
}

pub fn sized_box_expand(t: &mut BoxTree, child: Option<BoxId>) -> BoxId {
    sized_box(t, Some(f64::INFINITY), Some(f64::INFINITY), child)
}

pub fn padding(t: &mut BoxTree, e: Edges, child: Option<BoxId>) -> BoxId {
    single(t, Prim::Padding(e), child, "Padding")
}

pub fn align(t: &mut BoxTree, alignment: Alignment, child: Option<BoxId>) -> BoxId {
    single(t, Prim::Align { alignment, width_factor: None, height_factor: None }, child, "Align")
}

pub fn align_factors(
    t: &mut BoxTree,
    alignment: Alignment,
    width_factor: Option<f64>,
    height_factor: Option<f64>,
    child: Option<BoxId>,
) -> BoxId {
    single(t, Prim::Align { alignment, width_factor, height_factor }, child, "Align")
}

pub fn center(t: &mut BoxTree, child: Option<BoxId>) -> BoxId {
    single(t, Prim::Align { alignment: Alignment::CENTER, width_factor: None, height_factor: None }, child, "Center")
}

pub fn limited_box(t: &mut BoxTree, max_w: f64, max_h: f64, child: Option<BoxId>) -> BoxId {
    single(t, Prim::LimitedBox { max_w, max_h }, child, "LimitedBox")
}

pub fn aspect_ratio(t: &mut BoxTree, ratio: f64, child: Option<BoxId>) -> BoxId {
    single(t, Prim::AspectRatio(ratio), child, "AspectRatio")
}

pub fn intrinsic_width(t: &mut BoxTree, child: Option<BoxId>) -> BoxId {
    single(t, Prim::IntrinsicWidth { step_width: None, step_height: None }, child, "IntrinsicWidth")
}

pub fn intrinsic_height(t: &mut BoxTree, child: Option<BoxId>) -> BoxId {
    single(t, Prim::IntrinsicHeight, child, "IntrinsicHeight")
}

pub fn decorated_box(t: &mut BoxTree, d: Decoration, child: Option<BoxId>) -> BoxId {
    proxy(t, Paint::Decoration(d, DecorationPosition::Background), child, "DecoratedBox")
}

pub fn colored_box(t: &mut BoxTree, color: u32, child: Option<BoxId>) -> BoxId {
    proxy(t, Paint::Color(color), child, "ColoredBox")
}

pub fn opacity(t: &mut BoxTree, opacity: f64, child: Option<BoxId>) -> BoxId {
    proxy(t, Paint::Opacity(opacity), child, "Opacity")
}

pub fn transform(t: &mut BoxTree, tr: Transform, child: Option<BoxId>) -> BoxId {
    proxy(t, Paint::Transform(tr), child, "Transform")
}

pub fn offstage(t: &mut BoxTree, offstage: bool, child: Option<BoxId>) -> BoxId {
    single(t, Prim::Offstage(offstage), child, "Offstage")
}

pub fn flex(t: &mut BoxTree, spec: FlexSpec, children: &[BoxId]) -> BoxId {
    let name = match spec.direction {
        super::geom::Axis::Horizontal => "Row",
        super::geom::Axis::Vertical => "Column",
    };
    multi(t, Prim::Flex(spec), children, name)
}

pub fn stack(t: &mut BoxTree, spec: StackSpec, children: &[BoxId]) -> BoxId {
    multi(t, Prim::Stack(spec), children, "Stack")
}

pub fn wrap(t: &mut BoxTree, spec: WrapSpec, children: &[BoxId]) -> BoxId {
    multi(t, Prim::Wrap(spec), children, "Wrap")
}

pub fn scroll_view(t: &mut BoxTree, axis: super::geom::Axis, offset: f64, child: Option<BoxId>) -> BoxId {
    scroll_view_at(t, axis, super::prim::ScrollOffset::Pixels(offset), child)
}

pub fn scroll_view_at(t: &mut BoxTree, axis: super::geom::Axis, offset: super::prim::ScrollOffset, child: Option<BoxId>) -> BoxId {
    single(t, Prim::ScrollView { axis, offset }, child, "SingleChildScrollView")
}

pub fn viewport(t: &mut BoxTree, spec: super::prim::ViewportSpec, children: &[BoxId], flutter: &'static str) -> BoxId {
    multi(t, Prim::Viewport(spec), children, flutter)
}

pub fn text(t: &mut BoxTree, engine: &dyn TextEngine, spec: ParagraphSpec) -> BoxId {
    single(t, Prim::Paragraph(Rc::new(ParagraphBox::text(engine, spec))), None, "RichText")
}

pub fn paragraph(t: &mut BoxTree, p: ParagraphBox) -> BoxId {
    single(t, Prim::Paragraph(Rc::new(p)), None, "RichText")
}

pub fn leaf(t: &mut BoxTree, rule: LeafRule) -> BoxId {
    single(t, Prim::Leaf(rule), None, "RenderBox")
}

pub fn expanded(t: &mut BoxTree, flex: u32, child: BoxId) -> BoxId {
    let n = t.node_mut(child);
    n.parent_data.flex = flex;
    n.parent_data.fit = FlexFit::Tight;
    child
}

pub fn flexible(t: &mut BoxTree, flex: u32, child: BoxId) -> BoxId {
    let n = t.node_mut(child);
    n.parent_data.flex = flex;
    n.parent_data.fit = FlexFit::Loose;
    child
}

pub fn spacer(t: &mut BoxTree, flex: u32) -> BoxId {
    let b = sized_box_shrink(t, None);
    t.node_mut(b).origin.flutter = "Spacer";
    expanded(t, flex, b)
}

pub fn positioned(t: &mut BoxTree, p: Positioned, child: BoxId) -> BoxId {
    t.node_mut(child).parent_data.positioned = p;
    child
}

#[derive(Clone, Default, Debug)]
pub struct ContainerSpec {
    pub alignment: Option<Alignment>,
    pub padding: Option<Edges>,
    pub color: Option<u32>,
    pub decoration: Option<Decoration>,
    pub foreground_decoration: Option<Decoration>,
    pub width: Option<f64>,
    pub height: Option<f64>,
    pub constraints: Option<Constraints>,
    pub margin: Option<Edges>,
    pub transform: Option<Transform>,
    pub clip: bool,
    pub child: Option<BoxId>,
}

pub fn container(t: &mut BoxTree, spec: ContainerSpec) -> BoxId {
    let constraints = if spec.width.is_some() || spec.height.is_some() {
        Some(match spec.constraints {
            Some(c) => c.tighten(spec.width, spec.height),
            None => Constraints::tight_for(spec.width, spec.height),
        })
    } else {
        spec.constraints
    };

    let mut current = spec.child;
    if spec.child.is_none() && constraints.is_none_or(|c| !c.is_tight()) {
        let expand = single(t, Prim::ConstrainedBox(Constraints::expand()), None, "ConstrainedBox");
        current = Some(single(t, Prim::LimitedBox { max_w: 0.0, max_h: 0.0 }, Some(expand), "LimitedBox"));
    } else if let Some(a) = spec.alignment {
        current = Some(align(t, a, current));
    }

    let effective_padding = match (spec.padding, spec.decoration.as_ref().map(|d| d.padding())) {
        (None, p) => p,
        (p, None) => p,
        (Some(p), Some(d)) => Some(p.add(d)),
    };
    if let Some(p) = effective_padding {
        current = Some(padding(t, p, current));
    }
    if let Some(color) = spec.color {
        current = Some(colored_box(t, color, current));
    }
    if spec.clip {
        let (radius, oval) = spec.decoration.as_ref().map_or((None, false), |d| {
            (d.border_radius, d.shape == super::tree::BoxShape::Circle)
        });
        current = Some(proxy(t, Paint::Clip { radius, oval }, current, "ClipPath"));
    }
    if let Some(d) = spec.decoration {
        current = Some(decorated_box(t, d, current));
    }
    if let Some(d) = spec.foreground_decoration {
        current = Some(proxy(t, Paint::Decoration(d, DecorationPosition::Foreground), current, "DecoratedBox"));
    }
    if let Some(c) = constraints {
        current = Some(constrained_box(t, c, current));
    }
    if let Some(m) = spec.margin {
        current = Some(padding(t, m, current));
    }
    if let Some(tr) = spec.transform {
        current = Some(transform(t, tr, current));
    }
    current.expect("a Container always builds a box")
}

#[derive(Clone, Copy, Default, Debug)]
pub struct MaterialSpec {
    pub color: u32,
    pub elevation: f64,
    pub radius: Option<[f64; 4]>,
    pub circle: bool,
    pub side: Option<super::tree::BorderSide>,
    pub clip: bool,
}

pub fn material(t: &mut BoxTree, spec: MaterialSpec, child: Option<BoxId>) -> BoxId {
    let mut current = child;
    if spec.clip {
        current = Some(proxy(t, Paint::Clip { radius: spec.radius, oval: spec.circle }, current, "ClipPath"));
    }
    if let Some(side) = spec.side.filter(|s| s.width > 0.0) {
        let d = Decoration {
            border: Some(super::tree::Border { left: side, top: side, right: side, bottom: side }),
            border_radius: spec.radius,
            shape: if spec.circle { super::tree::BoxShape::Circle } else { super::tree::BoxShape::Rectangle },
            ..Decoration::default()
        };
        current = Some(proxy(t, Paint::Decoration(d, DecorationPosition::Foreground), current, "ShapeBorderPaint"));
    }
    proxy(t, Paint::Material { color: spec.color, elevation: spec.elevation, radius: spec.radius, circle: spec.circle }, current, "Material")
}

pub fn input_padding(t: &mut BoxTree, min: super::geom::Size, child: Option<BoxId>) -> BoxId {
    single(t, Prim::InputPadding(min), child, "_InputPadding")
}

pub fn fitted_box(t: &mut BoxTree, child: Option<BoxId>) -> BoxId {
    single(t, Prim::FittedBox, child, "FittedBox")
}

pub fn rotated_box(t: &mut BoxTree, quarter_turns: u8, child: Option<BoxId>) -> BoxId {
    let b = single(t, Prim::RotatedBox { quarter_turns }, child, "RotatedBox");
    let angle = quarter_turns as f64 * std::f64::consts::FRAC_PI_2;
    t.node_mut(b).paint = Paint::Transform(Transform::rotate(angle, Alignment::CENTER));
    b
}
