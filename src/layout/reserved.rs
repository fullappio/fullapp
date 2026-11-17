//! Step 7 of the phase 5 (conception § 3.5 last row, § 3.11): the widgets of packages and of the generated helpers
//! (maps, media, web, PDF, charts, animations, calendar, chat, shaders, custom widgets…) get their **exact outer box**
//! from the exported code — the `SizedBox`, `Container`, `AspectRatio` or the package's own default it writes — and
//! their content is a reserved place: what the old renderer draws for them, in that box (`Special::Reserved`, drawn by
//! `Renderer::draw_reserved`). The helpers here are what those widgets' `build` share.

use super::build::{BuildCx, Special};
use super::compose;
use super::geom::{Constraints, Size};
use super::prim::{CustomBox, Intrinsic, LeafRule, Prim};
use super::tree::BoxId;
use crate::model::{Kind, Node, Props};
use std::rc::Rc;

/// The node as the old renderer draws its content in a box the new engine placed: its padding, opacity and
/// page-load animations are already the wrappers' (`layout::wrap`), so they are left out here.
fn content_node(n: &Node) -> Node {
    let mut c = n.clone();
    c.props.padding = [0.0; 4];
    c.props.opacity = Default::default();
    c.animations.clear();
    c.props.spec.remove("align_self");
    c
}

/// Marks `b` as the reserved place of `n`'s content (drawn by the old renderer in `b`'s rectangle).
pub fn content(cx: &mut BuildCx, n: &Node, b: BoxId) -> BoxId {
    cx.special.insert(b, Special::Reserved(Rc::new(content_node(n)), cx.depth));
    let o = &mut cx.tree.node_mut(b).origin;
    if o.flutter.is_empty() || o.flutter == "RenderBox" {
        o.flutter = n.kind.label();
    }
    b
}

/// A reserved leaf with a layout rule of its own.
pub fn leaf(cx: &mut BuildCx, n: &Node, rule: LeafRule) -> BoxId {
    let b = compose::leaf(&mut cx.tree, rule);
    content(cx, n, b)
}

/// `SizedBox(width:, height:)` around a reserved leaf: the helpers' `SizedBox(width: widget.width, height:
/// widget.height, child: <package widget>)`, the package widget taking `inner` (a platform view or a `Center` takes
/// the room it is given: `Biggest`).
pub fn sized(cx: &mut BuildCx, n: &Node, w: Option<f64>, h: Option<f64>, inner: LeafRule) -> BoxId {
    let l = leaf(cx, n, inner);
    compose::sized_box(&mut cx.tree, w, h, Some(l))
}

/// A reserved leaf as big as the old renderer measures the widget (a package laying out text or data the canvas
/// doesn't lay out itself: Markdown, HTML…): its natural size, constrained.
pub fn measured(cx: &mut BuildCx, n: &Node) -> BoxId {
    let b = compose::single(&mut cx.tree, Prim::Custom(Rc::new(MeasuredBox { id: n.id, legacy: super::legacy::LegacyBox::new(&content_node(n)) })), None, "RenderBox");
    content(cx, n, b)
}

/// The old renderer's measure of a node, without the new engine (its kind is migrated: `canvas::unrouted`).
struct MeasuredBox {
    id: u64,
    legacy: super::legacy::LegacyBox,
}

impl CustomBox for MeasuredBox {
    fn name(&self) -> &'static str {
        "Reserved"
    }
    fn dry_layout(&self, c: Constraints) -> Size {
        super::canvas::unrouted(self.id, || self.legacy.dry_layout(c))
    }
    fn intrinsic(&self, dim: Intrinsic, extent: f64) -> f64 {
        super::canvas::unrouted(self.id, || self.legacy.intrinsic(dim, extent))
    }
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
pub fn sheet_dim(cx: &BuildCx, p: &Props, kind: Kind, key: &str) -> Option<f64> {
    use crate::widget_specs as ws;
    if ws::raw(p, kind, key).trim().is_empty() {
        return None;
    }
    Some(sheet_value(cx, p, kind, key))
}

/// `place_picker::spec_dim`: the sheet's size, its default when emptied.
pub fn sheet_dim_or_default(cx: &BuildCx, p: &Props, kind: Kind, key: &str) -> f64 {
    use crate::widget_specs as ws;
    if ws::raw(p, kind, key).trim().is_empty() {
        let mut unset = p.clone();
        unset.spec.remove(key);
        return sheet_value(cx, &unset, kind, key);
    }
    sheet_value(cx, p, kind, key)
}

fn sheet_value(cx: &BuildCx, p: &Props, kind: Kind, key: &str) -> f64 {
    use crate::widget_specs as ws;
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
pub fn dims(cx: &BuildCx, p: &Props) -> (Option<f64>, Option<f64>) {
    (cx.dimension(p, "width", p.width_mode, p.width), cx.dimension(p, "height", p.height_mode, p.height))
}

/// `RenderImage._sizeForConstraints` (rendering/image.dart): `tightFor(width, height).enforce(constraints)`, then
/// the picture's size kept in proportion within it, or the smallest size before it has loaded.
pub struct ImageBox {
    pub w: Option<f64>,
    pub h: Option<f64>,
    pub natural: Option<Size>,
}

impl CustomBox for ImageBox {
    fn name(&self) -> &'static str {
        "RenderImage"
    }
    fn dry_layout(&self, c: Constraints) -> Size {
        let c = Constraints::tight_for(self.w, self.h).enforce(c);
        match self.natural {
            Some(s) => c.constrain_size_and_attempt_to_preserve_aspect_ratio(s),
            None => c.smallest(),
        }
    }
}

/// `ClipRRect › Image.network(url, width:, height:, fit:)` (a Media Display's picture, a Static Map): the picture's
/// size comes from the media cache when a side is free.
pub fn image(cx: &mut BuildCx, n: &Node, url: &str, w: Option<f64>, h: Option<f64>) -> BoxId {
    let natural = if w.is_some() && h.is_some() {
        None
    } else {
        match crate::media::load(&cx.ctx, cx.rt.resolve(url).trim()) {
            crate::media::ImageState::Ready(_, [iw, ih]) if iw > 0 && ih > 0 => Some(Size::new(iw as f64, ih as f64)),
            _ => None,
        }
    };
    let b = compose::single(&mut cx.tree, Prim::Custom(Rc::new(ImageBox { w, h, natural })), None, "RenderImage");
    let b = content(cx, n, b);
    compose::proxy(&mut cx.tree, super::tree::Paint::None, Some(b), "ClipRRect")
}

/// `RenderAspectRatio._applyAspectRatio` (rendering/proxy_box.dart).
pub fn aspect_ratio_size(c: Constraints, ratio: f64) -> Size {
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
        "Reserved"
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

/// A reserved leaf following `w` and `h`.
pub fn rule(cx: &mut BuildCx, n: &Node, w: Dim, h: Dim) -> BoxId {
    let b = compose::single(&mut cx.tree, Prim::Custom(Rc::new(RuleBox { w, h })), None, "RenderBox");
    content(cx, n, b)
}

/// The paragraph spec of a text in a theme style with a widget's text settings (`style::span`), as `Text(…)` lays
/// it out.
pub fn paragraph_spec(cx: &BuildCx, p: &Props, text: String) -> super::text::ParagraphSpec {
    use super::text::{ParagraphSpec, TextAlign};
    let mut spec = ParagraphSpec::new(vec![super::style::span(cx, p, text)]);
    spec.align = match p.text_align {
        crate::model::TextAlignment::Start => TextAlign::Start,
        crate::model::TextAlignment::Center => TextAlign::Center,
        crate::model::TextAlignment::End => TextAlign::End,
        crate::model::TextAlignment::Justify => TextAlign::Justify,
    };
    spec.text_scale = cx.media.text_scale;
    spec
}

/// `Text(text, style: …)`: a paragraph box (painted by the new engine).
pub fn text(cx: &mut BuildCx, p: &Props, text: String) -> BoxId {
    use super::prim::{ParagraphBox, TextOverflow, TextWidthBasis};
    let spec = paragraph_spec(cx, p, text);
    let overflow = match p.text_overflow {
        None | Some(crate::model::TextOverflowMode::Clip) => TextOverflow::Clip,
        Some(crate::model::TextOverflowMode::Ellipsis) => TextOverflow::Ellipsis,
        Some(crate::model::TextOverflowMode::Fade) => TextOverflow::Fade,
        Some(crate::model::TextOverflowMode::Visible) => TextOverflow::Visible,
    };
    let paragraph = ParagraphBox::new(cx.text, spec, true, overflow, TextWidthBasis::Parent);
    let b = compose::paragraph(&mut cx.tree, paragraph);
    cx.tree.node_mut(b).origin.flutter = "Text";
    b
}

/// The height of a one-style text laid out at `width` (a text the canvas doesn't place itself but whose height
/// sizes a package's box: a calendar's rows, a player's title).
pub fn text_height(cx: &BuildCx, p: &Props, text: String, width: f64) -> f64 {
    let spec = paragraph_spec(cx, p, text);
    cx.text.shape(&spec).layout(width).height()
}

/// The props of a theme style alone (`FlutterFlowTheme.of(context).titleMedium`, no override).
pub fn style_props(style: &str) -> Props {
    Props { style: style.into(), ..Props::default() }
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project, SizeMode};

    /// The outer box `[x, y, w, h]` of each node of a page, laid out by the exact engine on a frameless screen.
    fn boxes(children: Vec<Node>, size: [f32; 2]) -> Vec<(u64, [f64; 4])> {
        let mut p = Project::blank("Step7");
        let mut root = Node::new(Kind::Column);
        root.children = children;
        p.pages[0].root = root;
        p.pages[0].app_bar = None;
        p.pages[0].safe_area = false;
        let device = crate::screen::Device { name: "Step7", w: size[0], h: size[1], kind: crate::screen::DeviceKind::Desktop, island: false };
        let rows = crate::layout::dump::page_on(&p, &p.pages[0], &device).expect("laid out");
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

    /// FFAudioPlayer without a title: 12 + 56 + 12 high, the room's width; a ChatPreview's two-line ListTile: 72.
    #[test]
    fn audio_player_and_chat_preview_heights() {
        let mut audio = sized(Kind::AudioPlayer, None, None);
        audio.props.spec.insert("title".into(), String::new());
        let preview = sized(Kind::ChatPreview, None, None);
        let ids = [audio.id, preview.id];
        let rows = boxes(vec![audio, preview], [240.0, 400.0]);
        assert_eq!(rect(&rows, ids[0]), [0.0, 0.0, 240.0, 80.0]);
        assert_eq!(rect(&rows, ids[1]), [0.0, 80.0, 240.0, 72.0]);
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

    /// Step 7's kinds all have their lowering (none goes through the old renderer's bridge any more).
    #[test]
    fn step7_kinds_are_built_by_the_new_engine() {
        use Kind::*;
        for kind in [
            Signature, ProgressBar, Timer, Markdown, HtmlView, Barcode, LottieAnimation, RiveAnimation, VideoPlayer, MediaDisplay, YoutubePlayer,
            WebView, PdfViewer, GoogleMap, StaticMap, PlacePicker, LanguageSelector, Calendar, Chart, MuxBroadcast, AdBanner, ChatPage, GenUIChat,
            ChatPreview, AudioPlayer, ShaderWrapper, ShaderFill, Form, ConditionalBuilder, MouseRegion, Draggable, DragTarget, FlippableCard,
            StickyHeader, Expandable, SwipeableStack, PaginatedDataTable, DataTableHeader, DataTable, ComponentRef, ChildSlot, PlaceholderWidget,
            CustomWidget,
        ] {
            assert!(crate::widgets::spec(kind).and_then(|s| s.build).is_some(), "{kind:?}");
        }
    }
}
