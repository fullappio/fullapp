pub(crate) use crate::widget::container::*;
use crate::core::model::Node;
use super::panel::{Editor, Row};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::Container, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(crate::editor::property::layout_props::container))];
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::compose::{self, ContainerSpec};
    use crate::render::layout::geom::{Alignment, Constraints, Edges};
    use crate::render::layout::tree::{Border, BorderSide, BoxShadow, BoxShape, Decoration};
    let p = &n.props;
    let x = p.container();
    let child = n.children.first().map(|c| cx.child(c));
    let limit = |key: &str| -> Option<f64> {
        let v = limit(p, key);
        if v == 0.0 {
            return None;
        }
        if v.is_infinite() {
            return Some(f64::INFINITY);
        }
        if p.spec.get(&format!("{key}_unit")).is_some_and(|u| u == "%") {
            let screen = if key.ends_with("width") { cx.media.size.w } else { cx.media.size.h };
            return Some(screen * ((v as f64 / 100.0) * 100.0).round() / 100.0);
        }
        Some(v as f64)
    };
    let (min_w, min_h, max_w, max_h) = (limit("min_width"), limit("min_height"), limit("max_width"), limit("max_height"));
    let constraints = (min_w.is_some() || min_h.is_some() || max_w.is_some() || max_h.is_some()).then(|| Constraints {
        min_w: min_w.unwrap_or(0.0),
        max_w: max_w.unwrap_or(f64::INFINITY),
        min_h: min_h.unwrap_or(0.0),
        max_h: max_h.unwrap_or(f64::INFINITY),
    });
    let rounded = p.radius() > 0.0 || p.spec.contains_key("radii");
    let radius = (!p.circular() && rounded).then(|| match corners(p) {
        Some(v) => [v[0] as f64, v[1] as f64, v[3] as f64, v[2] as f64],
        None => [p.radius() as f64; 4],
    });
    let border = drawn_border_width(p).map(|w| {
        let side = BorderSide::solid(w as f64, cx.color(p.border_color()));
        let on = |i: usize| if x.border_sides[i] { side } else { BorderSide::default() };
        Border { top: on(0), right: on(1), bottom: on(2), left: on(3) }
    });
    let shadows = if x.box_shadow {
        let (c, blur, spread, dx, dy) = shadow_values(p);
        let c = cx.color(&c);
        vec![BoxShadow { color: c, dx: dx as f64, dy: dy as f64, blur_radius: blur as f64, spread_radius: spread.unwrap_or(0.0) as f64 }]
    } else if p.elevation() > 0.0 {
        let elevation = p.elevation() as f64;
        vec![BoxShadow { color: 0x3300_0000, dx: 0.0, dy: elevation, blur_radius: elevation * 3.0, spread_radius: 0.0 }]
    } else {
        vec![]
    };
    let picture = !x.background_image.is_empty();
    let fill_under = (picture && !p.gradient()).then(|| cx.color(p.fill()));
    let decoration = Decoration {
        color: (!p.gradient() && !picture).then(|| cx.color(p.fill())),
        border,
        border_radius: radius,
        shape: if p.circular() { BoxShape::Circle } else { BoxShape::Rectangle },
        shadows,
        gradient: p.gradient().then(|| crate::editor::property::widget_specs::gradient_colors(p).iter().map(|c| cx.color(c)).collect()),
    };
    let (width, height) = (cx.dimension(p, "width", p.width_mode, p.width), cx.dimension(p, "height", p.height_mode, p.height));
    let mut b = compose::container(&mut cx.tree, ContainerSpec {
        alignment: child.is_some().then(|| Alignment::new(p.align().x as f64, p.align().y as f64)),
        padding: (p.padding != [0.0; 4]).then(|| crate::render::layout::wrap::edges(p.padding)),
        decoration: Some(decoration),
        width,
        height,
        constraints,
        clip: x.clip,
        child,
        ..ContainerSpec::default()
    });
    cx.tree.node_mut(b).origin.flutter = if x.implicit_animated { "AnimatedContainer" } else { "Container" };
    if picture {
        use crate::render::layout::prim::StackSpec;
        use crate::render::layout::tree::Positioned;
        let corner = radius.map(|r| r[0]).unwrap_or(if p.circular() { 9999.0 } else { 0.0 });
        let fit = match p.spec.get("bg_fit").map(String::as_str) {
            Some("contain") => crate::core::model::ImageFit::Contain, Some("fill") => crate::core::model::ImageFit::Fill, _ => crate::core::model::ImageFit::Cover,
        };
        let mut layers = vec![];
        if let Some(color) = fill_under {
            let under = compose::container(&mut cx.tree, ContainerSpec {
                decoration: Some(Decoration { color: Some(color), border_radius: radius, shape: if p.circular() { BoxShape::Circle } else { BoxShape::Rectangle }, ..Decoration::default() }),
                ..ContainerSpec::default()
            });
            layers.push(compose::positioned(&mut cx.tree, Positioned::FILL, under));
        }
        let shown = background_dark(p).filter(|_| cx.dark).map(str::to_string).unwrap_or_else(|| x.background_image.clone());
        let image = crate::render::layout::reserved::image(cx, &shown, None, None, fit, corner);
        layers.push(compose::positioned(&mut cx.tree, Positioned::FILL, image));
        layers.push(b);
        b = compose::stack(&mut cx.tree, StackSpec::default(), &layers);
    }
    if x.safe_area {
        let on: Vec<bool> = p.spec.get("safe_edges").map(|e| e.split(',').map(|v| v.trim() == "1").collect()).unwrap_or_default();
        let at = |i: usize| on.get(i).copied().unwrap_or(true);
        let m = cx.media.padding;
        let insets = Edges::ltrb(if at(1) { m.left } else { 0.0 }, if at(0) { m.top } else { 0.0 }, if at(2) { m.right } else { 0.0 }, if at(3) { m.bottom } else { 0.0 });
        b = compose::padding(&mut cx.tree, insets, Some(b));
        cx.tree.node_mut(b).origin.flutter = "SafeArea";
    }
    b
}
