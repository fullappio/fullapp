use super::build::{BuildCx, Special};
use super::compose;
use super::geom::{Constraints, Size};
use super::prim::{CustomBox, Intrinsic, LeafRule, Prim};
use super::tree::BoxId;
use crate::core::model::{Kind, Node, WidgetProps};
use std::rc::Rc;

fn content_node(n: &Node) -> Node {
    let mut c = n.clone();
    c.props.padding = [0.0; 4];
    c.props.opacity = Default::default();
    c.animations.clear();
    c.props.spec.remove("align_self");
    c
}

pub fn painted(cx: &mut BuildCx, n: &Node, b: BoxId, part: u8) -> BoxId {
    cx.special.insert(b, Special::Paint(Rc::new(content_node(n)), part));
    let o = &mut cx.tree.node_mut(b).origin;
    if o.flutter.is_empty() || o.flutter == "RenderBox" {
        o.flutter = n.kind.label();
    }
    b
}

pub fn painted_leaf(cx: &mut BuildCx, n: &Node, rule: LeafRule) -> BoxId {
    let b = compose::leaf(&mut cx.tree, rule);
    painted(cx, n, b, 0)
}

pub fn painted_sized(cx: &mut BuildCx, n: &Node, w: Option<f64>, h: Option<f64>, inner: LeafRule) -> BoxId {
    let l = painted_leaf(cx, n, inner);
    compose::sized_box(&mut cx.tree, w, h, Some(l))
}

pub fn one_child(cx: &mut BuildCx, n: &Node) -> BoxId {
    match n.children.first() {
        Some(c) => {
            let c = c.clone();
            cx.child(&c)
        }
        None => compose::sized_box(&mut cx.tree, None, None, None),
    }
}

pub fn one_or(cx: &mut BuildCx, child: Option<&Node>, fallback: impl FnOnce(&mut BuildCx) -> BoxId) -> BoxId {
    match child {
        Some(c) => {
            let c = c.clone();
            cx.child(&c)
        }
        None => fallback(cx),
    }
}

pub fn sheet_dim(cx: &BuildCx, p: &WidgetProps, kind: Kind, key: &str) -> Option<f64> {
    use crate::editor::property::widget_specs as ws;
    if ws::raw(p, kind, key).trim().is_empty() {
        return None;
    }
    Some(sheet_value(cx, p, kind, key))
}

pub fn sheet_dim_or_default(cx: &BuildCx, p: &WidgetProps, kind: Kind, key: &str) -> f64 {
    use crate::editor::property::widget_specs as ws;
    if ws::raw(p, kind, key).trim().is_empty() {
        let mut unset = p.clone();
        unset.spec.remove(key);
        return sheet_value(cx, &unset, kind, key);
    }
    sheet_value(cx, p, kind, key)
}

fn sheet_value(cx: &BuildCx, p: &WidgetProps, kind: Kind, key: &str) -> f64 {
    use crate::editor::property::widget_specs as ws;
    let v = ws::num(p, kind, key) as f64;
    if v.is_infinite() {
        return f64::INFINITY;
    }
    if p.spec.get(&format!("{key}_unit")).is_some_and(|u| u == "%") {
        let screen = if key.starts_with('w') { cx.media.size.w } else { cx.media.size.h };
        return screen * ((v / 100.0) * 100.0).round() / 100.0;
    }
    (v * 10.0).round() / 10.0
}

pub fn dims(cx: &BuildCx, p: &WidgetProps) -> (Option<f64>, Option<f64>) {
    (cx.dimension(p, "width", p.width_mode, p.width), cx.dimension(p, "height", p.height_mode, p.height))
}

pub fn image(cx: &mut BuildCx, url: &str, w: Option<f64>, h: Option<f64>, fit: crate::core::model::ImageFit, radius: f64) -> BoxId {
    let source = cx.rt.resolve(url).trim().to_string();
    let clip = |cx: &mut BuildCx, b: BoxId| compose::proxy(&mut cx.tree, super::tree::Paint::Clip { radius: (radius > 0.0).then_some([radius; 4]), oval: false }, Some(b), "ClipRRect");
    if let Some(error) = image_error(cx, &source, false) {
        return clip(cx, error);
    }
    let natural = if w.is_some() && h.is_some() {
        None
    } else {
        match crate::render::media::load(&cx.ctx, &source) {
            crate::render::media::ImageState::Ready(_, [iw, ih]) if iw > 0 && ih > 0 => Some(Size::new(iw as f64, ih as f64)),
            _ => None,
        }
    };
    let b = compose::single(&mut cx.tree, Prim::Custom(Rc::new(crate::widget::ui::image::ImageBox { width: w, height: h, natural })), None, "RenderImage");
    cx.special.insert(b, Special::Image { source, fit, radius });
    clip(cx, b)
}

pub fn image_error(cx: &mut BuildCx, source: &str, broken_icon: bool) -> Option<BoxId> {
    if !cx.preview() || source.is_empty() {
        return None;
    }
    let crate::render::media::ImageState::Error(error) = crate::render::media::load(&cx.ctx, source) else { return None };
    if broken_icon {
        let icon = crate::widget::ui::icon::icon_box(cx, "broken_image_outlined", 24.0, 0xDD00_0000);
        return Some(compose::center(&mut cx.tree, Some(icon)));
    }
    Some(error_box(cx, crate::render::media::error_text(source, &error)))
}

pub fn error_box(cx: &mut BuildCx, message: String) -> BoxId {
    use super::prim::{LeafRule, StackSpec};
    use super::sketch::{Cap, Path, SketchPaint};
    use super::tree::Positioned;
    let placeholder = compose::leaf(&mut cx.tree, LeafRule::Biggest);
    cx.tree.node_mut(placeholder).origin.flutter = "Placeholder";
    let cross: super::sketch::SketchFn = Rc::new(|r: super::geom::Rect| {
        let mut path = Path::new();
        path.add_rect(r).move_to(r.right(), r.y).line_to(r.x, r.bottom()).move_to(r.x, r.y).line_to(r.right(), r.bottom());
        vec![super::sketch::path(path, SketchPaint::stroke(0xCF8D_021F, 2.0, Cap::Butt))]
    });
    cx.special.insert(placeholder, Special::Sketch(cross));
    let placeholder = compose::limited_box(&mut cx.tree, 400.0, 400.0, Some(placeholder));
    let placeholder = compose::positioned(&mut cx.tree, Positioned::FILL, placeholder);
    let mut span = super::style::material_span(message, cx.text_inherit, None, 400, None);
    span.shadows = vec![super::text::TextShadow { color: 0xFF00_0000, dx: 0.0, dy: 0.0, blur_radius: 1.0 }];
    let text = span_text(cx, span, super::text::TextAlign::Center, None);
    let fitted = compose::fitted_box(&mut cx.tree, Some(text));
    let padded = compose::padding(&mut cx.tree, super::geom::Edges::all(4.0), Some(fitted));
    compose::stack(&mut cx.tree, StackSpec { alignment: super::geom::Alignment::CENTER, ..StackSpec::default() }, &[placeholder, padded])
}

pub fn error_painter(cx: &BuildCx, message: String) -> super::sketch::SketchFn {
    use super::geom::{Offset, Rect};
    use super::text::{ParagraphSpec, Span, TextAlign};
    let span = Span { text: message, font_family: "monospace".into(), font_size: 14.0, font_weight: 700, color: Some(0xFFFF_FF66), ..Span::default() };
    let mut spec = ParagraphSpec::new(vec![span]);
    spec.align = TextAlign::Left;
    spec.text_scale = cx.media.text_scale;
    let shaped = cx.text.shape(&spec);
    Rc::new(move |rect: Rect| {
        let (mut width, mut left, mut top) = (rect.w, 0.0, 0.0);
        if width > 64.0 + 200.0 + 64.0 {
            width -= 128.0;
            left += 64.0;
        }
        let lines = shaped.layout(width);
        if rect.h > 96.0 + lines.height() + 12.0 {
            top += 96.0;
        }
        vec![super::sketch::rect(rect, 0xF090_0000), super::paint::Op::Text { origin: Offset::new(rect.x + left, rect.y + top), lines }]
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Dim {
    Max,
    Fixed(f64),
    Min,
}

pub struct RuleBox {
    pub w: Dim,
    pub h: Dim,
}

fn axis(d: Dim, min: f64, max: f64) -> f64 {
    match d {
        Dim::Max => max,
        Dim::Fixed(v) => v.clamp(min, max.max(min)),
        Dim::Min => min,
    }
}

impl CustomBox for RuleBox {
    fn name(&self) -> &'static str {
        "RenderBox"
    }
    fn dry_layout(&self, c: Constraints) -> Size {
        Size::new(axis(self.w, c.min_w, c.max_w), axis(self.h, c.min_h, c.max_h))
    }
    fn intrinsic(&self, dim: Intrinsic, _extent: f64) -> f64 {
        let d = if matches!(dim, Intrinsic::MinWidth | Intrinsic::MaxWidth) { self.w } else { self.h };
        match d {
            Dim::Fixed(v) => v,
            _ => 0.0,
        }
    }
}

pub fn paragraph_spec(cx: &BuildCx, p: &WidgetProps, text: String) -> super::text::ParagraphSpec {
    use super::text::{ParagraphSpec, TextAlign};
    let mut spec = ParagraphSpec::new(vec![super::style::span(cx, p, text)]);
    spec.align = match p.text_align() {
        crate::core::model::TextAlignment::Start => TextAlign::Start,
        crate::core::model::TextAlignment::Center => TextAlign::Center,
        crate::core::model::TextAlignment::End => TextAlign::End,
        crate::core::model::TextAlignment::Justify => TextAlign::Justify,
    };
    spec.text_scale = cx.media.text_scale;
    spec
}

pub fn text(cx: &mut BuildCx, p: &WidgetProps, text: String) -> BoxId {
    use super::prim::{ParagraphBox, TextOverflow, TextWidthBasis};
    let spec = paragraph_spec(cx, p, text);
    let overflow = match p.text_overflow() {
        None | Some(crate::core::model::TextOverflowMode::Clip) => TextOverflow::Clip,
        Some(crate::core::model::TextOverflowMode::Ellipsis) => TextOverflow::Ellipsis,
        Some(crate::core::model::TextOverflowMode::Fade) => TextOverflow::Fade,
        Some(crate::core::model::TextOverflowMode::Visible) => TextOverflow::Visible,
    };
    let paragraph = ParagraphBox::new(cx.text, spec, true, overflow, TextWidthBasis::Parent);
    let b = compose::paragraph(&mut cx.tree, paragraph);
    cx.tree.node_mut(b).origin.flutter = "Text";
    b
}

pub fn span_text(cx: &mut BuildCx, span: super::text::Span, align: super::text::TextAlign, max_lines: Option<u32>) -> BoxId {
    use super::prim::{ParagraphBox, TextOverflow, TextWidthBasis};
    use super::text::ParagraphSpec;
    let mut spec = ParagraphSpec::new(vec![span]);
    spec.align = align;
    spec.max_lines = max_lines;
    spec.text_scale = cx.media.text_scale;
    let paragraph = ParagraphBox::new(cx.text, spec, true, TextOverflow::Clip, TextWidthBasis::Parent);
    let b = compose::paragraph(&mut cx.tree, paragraph);
    cx.tree.node_mut(b).origin.flutter = "Text";
    b
}

pub fn style_props(style: &str) -> WidgetProps {
    let mut p = WidgetProps::default();
    *p.style_mut() = style.into();
    p
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project, SizeMode};

    fn boxes(children: Vec<Node>, size: [f32; 2]) -> Vec<(u64, [f64; 4])> {
        let mut p = Project::blank("Step7");
        let mut root = Node::new(Kind::Column);
        root.children = children;
        p.pages[0].root = root;
        p.pages[0].app_bar = None;
        p.pages[0].safe_area = false;
        let device = crate::editor::canvas::screen::Device { name: "Step7", w: size[0], h: size[1], kind: crate::editor::canvas::screen::DeviceKind::Desktop, island: false, foldable: false };
        let rows = crate::render::layout::dump::page_on(&p, &p.pages[0], &device).expect("laid out");
        rows.into_iter().filter(|r| r.role == "outer").map(|r| (r.id, r.rect)).collect()
    }

    fn sized(kind: Kind, w: Option<f32>, h: Option<f32>) -> Node {
        let mut n = Node::new(kind);
        n.children.clear();
        n.props.flex = 0;
        n.props.padding = [0.0; 4];
        let set = |mode: &mut SizeMode, v: &mut f32, x: Option<f32>| match x {
            Some(x) => {
                *mode = SizeMode::Fixed;
                *v = x;
            }
            None => *mode = SizeMode::Auto,
        };
        set(&mut n.props.width_mode, &mut n.props.width, w);
        set(&mut n.props.height_mode, &mut n.props.height, h);
        n
    }

    fn rect(rows: &[(u64, [f64; 4])], id: u64) -> [f64; 4] {
        rows.iter().find(|r| r.0 == id).map(|r| r.1).unwrap_or_else(|| panic!("no box for {id}"))
    }

    #[test]
    fn package_views_take_their_sized_box() {
        let web = sized(Kind::WebView, Some(200.0), None);
        let map = sized(Kind::GoogleMap, None, Some(100.0));
        let pdf = sized(Kind::PdfViewer, Some(120.0), Some(90.0));
        let video = sized(Kind::VideoPlayer, Some(160.0), Some(90.0));
        let ids = [web.id, map.id, pdf.id, video.id];
        let rows = boxes(vec![web, map, pdf, video], [240.0, 1000.0]);
        assert_eq!(rect(&rows, ids[0]), [0.0, 0.0, 200.0, 500.0]);
        assert_eq!(rect(&rows, ids[1]), [0.0, 500.0, 240.0, 100.0]);
        assert_eq!(rect(&rows, ids[2]), [0.0, 600.0, 120.0, 90.0]);
        assert_eq!(rect(&rows, ids[3]), [0.0, 690.0, 160.0, 90.0]);
    }

    #[test]
    fn a_youtube_player_keeps_16_9_in_portrait_room() {
        let yt = sized(Kind::YoutubePlayer, Some(160.0), None);
        let id = yt.id;
        let rows = boxes(vec![yt], [240.0, 400.0]);
        assert_eq!(rect(&rows, id), [0.0, 0.0, 160.0, 90.0]);
    }

    #[test]
    fn audio_player_and_chat_preview_heights() {
        let mut audio = sized(Kind::AudioPlayer, None, None);
        audio.props.spec.insert("title".into(), String::new());
        let mut preview = sized(Kind::ChatPreview, None, None);
        *preview.props.text_mut() = "Ann".into();
        *preview.props.label_mut() = "Hi".into();
        let ids = [audio.id, preview.id];
        let rows = boxes(vec![audio, preview], [240.0, 400.0]);
        assert_eq!(rect(&rows, ids[0]), [0.0, 0.0, 240.0, 64.0]);
        assert_eq!(rect(&rows, ids[1]), [0.0, 64.0, 240.0, 72.0]);
    }

    #[test]
    fn pictures_take_their_width_and_height() {
        let map = sized(Kind::StaticMap, Some(200.0), Some(120.0));
        let media = sized(Kind::MediaDisplay, Some(100.0), Some(50.0));
        let ids = [map.id, media.id];
        let rows = boxes(vec![map, media], [240.0, 400.0]);
        assert_eq!(rect(&rows, ids[0]), [0.0, 0.0, 200.0, 120.0]);
        assert_eq!(rect(&rows, ids[1]), [0.0, 120.0, 100.0, 50.0]);
    }

    #[test]
    fn rive_and_shader_fill_boxes() {
        let mut rive = sized(Kind::RiveAnimation, None, None);
        rive.props.spec.insert("w".into(), "150".into());
        rive.props.spec.insert("h".into(), "130".into());
        let mut fill = sized(Kind::ShaderFill, None, None);
        fill.props.width_mode = SizeMode::Fill;
        let ids = [rive.id, fill.id];
        let rows = boxes(vec![rive, fill], [240.0, 600.0]);
        assert_eq!(rect(&rows, ids[0]), [0.0, 0.0, 150.0, 130.0]);
        assert_eq!(rect(&rows, ids[1]), [0.0, 130.0, 240.0, 200.0]);
    }

    #[test]
    fn every_widget_has_its_lowering() {
        let mut unbuilt: Vec<String> = crate::widget::ALL.iter().filter(|s| crate::widget::ui::ui(s.kind).build.is_none()).map(|s| format!("{:?}", s.kind)).collect();
        unbuilt.sort();
        assert_eq!(unbuilt, ["RichTextSpan", "SlidableActionWidget", "Tab"]);
    }
}
