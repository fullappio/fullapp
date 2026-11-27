//! Step 7 of the phase 5 (conception § 3.5 last row, § 3.11, § 3.18): the widgets of packages and of the generated
//! helpers (maps, media, web, PDF, charts, animations, calendar, chat, shaders, custom widgets…) get their exact outer
//! box from the exported code — the `SizedBox`, `Container`, `AspectRatio` or the package's own default it writes —
//! and their content is built by the new engine: the package's composition (boxes, paragraphs), what it paints
//! (`layout::sketch`), or, for what only the running app has (a video, a web page, a map), the widget's own `paint`
//! (`widgets::platform_paint`). The helpers here are what those widgets' `build` share.

use super::build::{BuildCx, Special};
use super::compose;
use super::geom::{Constraints, Size};
use super::prim::{CustomBox, Intrinsic, LeafRule, Prim};
use super::tree::BoxId;
use crate::core::model::{Kind, Node, WidgetProps};
use std::rc::Rc;

/// The node as its widget's `paint` reads it in the box the new engine placed: its padding, opacity and page-load
/// animations are already the wrappers' (`layout::wrap`), so they are left out here.
fn content_node(n: &Node) -> Node {
    let mut c = n.clone();
    c.props.padding = [0.0; 4];
    c.props.opacity = Default::default();
    c.animations.clear();
    c.props.spec.remove("align_self");
    c
}

/// `b` painted by its widget's `paint` (`widgets::ui::paint_part`, part `part`) with the node `build` received (conception
/// § 3.18: what only the running app has, and the editor's placeholders).
pub fn painted(cx: &mut BuildCx, n: &Node, b: BoxId, part: u8) -> BoxId {
    cx.special.insert(b, Special::Paint(Rc::new(content_node(n)), part));
    let o = &mut cx.tree.node_mut(b).origin;
    if o.flutter.is_empty() || o.flutter == "RenderBox" {
        o.flutter = n.kind.label();
    }
    b
}

/// A painted leaf with a layout rule of its own.
pub fn painted_leaf(cx: &mut BuildCx, n: &Node, rule: LeafRule) -> BoxId {
    let b = compose::leaf(&mut cx.tree, rule);
    painted(cx, n, b, 0)
}

/// `SizedBox(width:, height:)` around a painted leaf taking `inner`.
pub fn painted_sized(cx: &mut BuildCx, n: &Node, w: Option<f64>, h: Option<f64>, inner: LeafRule) -> BoxId {
    let l = painted_leaf(cx, n, inner);
    compose::sized_box(&mut cx.tree, w, h, Some(l))
}

/// The single child of a wrapper (`Gen::child_of`: `[child][0]`), or `const SizedBox()` without one (no size of its
/// own: the smallest its constraints allow).
pub fn one_child(cx: &mut BuildCx, n: &Node) -> BoxId {
    match n.children.first() {
        Some(c) => {
            let c = c.clone();
            cx.child(&c)
        }
        None => compose::sized_box(&mut cx.tree, None, None, None),
    }
}

/// `Gen::one`: a child as one expression, or the fallback built by `fallback`.
pub fn one_or(cx: &mut BuildCx, child: Option<&Node>, fallback: impl FnOnce(&mut BuildCx) -> BoxId) -> BoxId {
    match child {
        Some(c) => {
            let c = c.clone();
            cx.child(&c)
        }
        None => fallback(cx),
    }
}

/// A size of a widget's own sheet (`widget_specs::dim`, Chart / Barcode / Lottie / Rive / Place Picker «w», «h»): the
/// number, `double.infinity` for ∞, or a share of the screen (`MediaQuery.sizeOf(context).width * 0.50`). `None`
/// when the field is emptied (`widget_specs::bound_dim` leaves the argument out).
pub fn sheet_dim(cx: &BuildCx, p: &WidgetProps, kind: Kind, key: &str) -> Option<f64> {
    use crate::editor::property::widget_specs as ws;
    if ws::raw(p, kind, key).trim().is_empty() {
        return None;
    }
    Some(sheet_value(cx, p, kind, key))
}

/// `place_picker::spec_dim`: the sheet's size, its default when emptied.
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
        // `* {:.2}` of the share.
        return screen * ((v / 100.0) * 100.0).round() / 100.0;
    }
    // `{v:.1}`.
    (v * 10.0).round() / 10.0
}

/// The panel's Width / Height (`Gen::dimension`), `None` when automatic.
pub fn dims(cx: &BuildCx, p: &WidgetProps) -> (Option<f64>, Option<f64>) {
    (cx.dimension(p, "width", p.width_mode, p.width), cx.dimension(p, "height", p.height_mode, p.height))
}

/// `ClipRRect(borderRadius:) › Image.network(url, width:, height:, fit:)` (a Media Display's picture, a Static Map):
/// the picture's size comes from the media cache when a side is free; the picture is the engine's `RenderImage`
/// (`Special::Image`, the media cache's texture, clipped to the radius).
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

/// What an `Image` whose picture failed to load builds in the app (`_ImageState.build`), in the preview and T6 (the
/// app in debug): with an `errorBuilder` (`broken_icon`: an Image's Show Error Image, `Center(child:
/// Icon(Icons.broken_image_outlined))`), else `_debugBuildErrorWidget`: `Stack(alignment: center)` of
/// `Positioned.fill(Placeholder(color: Color(0xCF8D021F)))` and `Padding(4) › FittedBox › Text('$error', textAlign:
/// center, style: TextStyle(shadows: [Shadow(blurRadius: 1)]))`. Not sized like the picture: the `Image`'s width and
/// height are the `RawImage`'s, which isn't built. `None` while the picture loads or once it has, and in the editor.
pub fn image_error(cx: &mut BuildCx, source: &str, broken_icon: bool) -> Option<BoxId> {
    if !cx.preview() || source.is_empty() {
        return None;
    }
    let crate::render::media::ImageState::Error(error) = crate::render::media::load(&cx.ctx, source) else { return None };
    if broken_icon {
        // `ThemeData.iconTheme` of a light theme: `kDefaultIconDarkColor`.
        let icon = crate::widget::ui::icon::icon_box(cx, "broken_image_outlined", 24.0, 0xDD00_0000);
        return Some(compose::center(&mut cx.tree, Some(icon)));
    }
    Some(error_box(cx, crate::render::media::error_text(source, &error)))
}

/// Flutter's debug image error (`Image._debugBuildErrorWidget`): a red-crossed placeholder of at most 400 × 400 under
/// the error's text, fitted, in a Stack.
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

/// `RenderErrorBox.paint` in debug (an `ErrorWidget`, a package's error): dark red, the message in bold yellow
/// `monospace` 14, padded (64, 96, 64, 12) once the box has the room.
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

/// One axis of a [`RuleBox`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Dim {
    /// The most the constraints allow (an unbounded axis is a constraint error: `prim::layout`'s fallback).
    Max,
    /// This length, constrained.
    Fixed(f64),
    /// The least the constraints allow.
    Min,
}

/// A leaf whose width and height each follow a rule of the package it stands for (`sizedByParent` boxes: a platform
/// view, a chart, a `Center` in bounded room…).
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

/// The paragraph spec of a text in a theme style with a widget's text settings (`style::span`), as `Text(…)` lays
/// it out.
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

/// `Text(text, style: …)`: a paragraph box (painted by the new engine).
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

/// A paragraph of one span, `Text(…)` as a package or a helper writes it (`textAlign`, `maxLines`, overflow clip).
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

/// The props of a theme style alone (`FlutterFlowTheme.of(context).titleMedium`, no override).
pub fn style_props(style: &str) -> WidgetProps {
    let mut p = WidgetProps::default();
    *p.style_mut() = style.into();
    p
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project, SizeMode};

    /// The outer box `[x, y, w, h]` of each node of a page, laid out by the exact engine on a frameless screen.
    fn boxes(children: Vec<Node>, size: [f32; 2]) -> Vec<(u64, [f64; 4])> {
        let mut p = Project::blank("Step7");
        let mut root = Node::new(Kind::Column);
        root.children = children;
        p.pages[0].root = root;
        p.pages[0].app_bar = None;
        p.pages[0].safe_area = false;
        let device = crate::editor::canvas::screen::Device { name: "Step7", w: size[0], h: size[1], kind: crate::editor::canvas::screen::DeviceKind::Desktop, island: false };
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

    /// The helpers' `SizedBox(width:, height:)` around a platform view or a player that takes the room it is given
    /// (packages that don't render under `flutter test`: their rule is read in the package's source).
    #[test]
    fn package_views_take_their_sized_box() {
        let web = sized(Kind::WebView, Some(200.0), None);
        let map = sized(Kind::GoogleMap, None, Some(100.0));
        let pdf = sized(Kind::PdfViewer, Some(120.0), Some(90.0));
        let video = sized(Kind::VideoPlayer, Some(160.0), Some(90.0));
        let ids = [web.id, map.id, pdf.id, video.id];
        let rows = boxes(vec![web, map, pdf, video], [240.0, 1000.0]);
        // WebView: 500 high when unset; its width set. Column children at its start (the new page's Column).
        assert_eq!(rect(&rows, ids[0]), [0.0, 0.0, 200.0, 500.0]);
        // GoogleMap without width: the Column's width (loose, the platform view takes it all).
        assert_eq!(rect(&rows, ids[1]), [0.0, 500.0, 240.0, 100.0]);
        assert_eq!(rect(&rows, ids[2]), [0.0, 600.0, 120.0, 90.0]);
        assert_eq!(rect(&rows, ids[3]), [0.0, 690.0, 160.0, 90.0]);
    }

    /// youtube_player_iframe: `AspectRatio(16 / 9)` in portrait room (here the Column's unbounded height).
    #[test]
    fn a_youtube_player_keeps_16_9_in_portrait_room() {
        let yt = sized(Kind::YoutubePlayer, Some(160.0), None);
        let id = yt.id;
        let rows = boxes(vec![yt], [240.0, 400.0]);
        assert_eq!(rect(&rows, id), [0.0, 0.0, 160.0, 90.0]);
    }

    /// FullAudioPlayer without a title: 64 high (widgets/flutterflow/36-audioplayer), the room's width; a ChatPreview's two-line ListTile with
    /// short texts: 72 (longer ones wrap and make it taller, T6 `chat/preview_wraps`).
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

    /// A Static Map and a Media Display's picture: `Image.network(width:, height:)`, tight.
    #[test]
    fn pictures_take_their_width_and_height() {
        let map = sized(Kind::StaticMap, Some(200.0), Some(120.0));
        let media = sized(Kind::MediaDisplay, Some(100.0), Some(50.0));
        let ids = [map.id, media.id];
        let rows = boxes(vec![map, media], [240.0, 400.0]);
        assert_eq!(rect(&rows, ids[0]), [0.0, 0.0, 200.0, 120.0]);
        assert_eq!(rect(&rows, ids[1]), [0.0, 120.0, 100.0, 50.0]);
    }

    /// `Container(width: 150, height: 130) › RiveAnimation` and a ShaderFill without size in unbounded height: the
    /// Container's size; the `LayoutBuilder`'s width and 200 (material_palette's `CustomPaint(size:)`).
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

    /// Every widget is built by the new engine (there is no other since step 8), but the
    /// three that only exist inside their parent, which builds them: a RichText's spans, a TabBar's tabs, a
    /// SlidableListTile's actions (conception § 3.18).
    #[test]
    fn every_widget_has_its_lowering() {
        let mut unbuilt: Vec<String> = crate::widget::ALL.iter().filter(|s| crate::widget::ui::ui(s.kind).build.is_none()).map(|s| format!("{:?}", s.kind)).collect();
        unbuilt.sort();
        assert_eq!(unbuilt, ["RichTextSpan", "SlidableActionWidget", "Tab"]);
    }
}
