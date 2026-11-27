//! `rendering/paragraph.dart` `RenderParagraph` (performLayout :905, intrinsics :737-793, baselines :876-901) and
//! the width rules of `painting/text_painter.dart` `TextPainter.layout` (:1221) / `_contentWidthFor` (:414) /
//! `paintOffset` (:452), on top of the `TextEngine` interface. Inline children (`WidgetSpan`) come with RichText
//! (step 4): their placeholders are already part of `ParagraphSpec`.

use super::Intrinsic;
use crate::render::layout::geom::{Constraints, Offset, Size, TextDirection};
use crate::render::layout::text::{ParagraphSpec, ShapedText, TextAlign, TextEngine, TextLines};
use crate::render::layout::tree::{BoxId, BoxTree, Overflow, TextLayout};
use std::rc::Rc;
use std::sync::Arc;

/// `TextOverflow`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub enum TextOverflow {
    #[default]
    Clip,
    Fade,
    Ellipsis,
    Visible,
}

/// `TextWidthBasis`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub enum TextWidthBasis {
    /// The width of the box is the max intrinsic width clamped by the constraints: a wrapped text takes the whole
    /// width offered.
    #[default]
    Parent,
    LongestLine,
}

/// The input of a `Paragraph` box: the shaped text (style, spans, `maxLines`, ellipsis, scale) and the properties
/// of `RenderParagraph` that are not the engine's.
#[derive(Clone)]
pub struct ParagraphBox {
    pub shaped: Arc<dyn ShapedText>,
    pub align: TextAlign,
    pub text_direction: TextDirection,
    pub soft_wrap: bool,
    pub overflow: TextOverflow,
    pub width_basis: TextWidthBasis,
    /// `AutoSizeText`: the box is a `LayoutBuilder` that picks the text's size from its constraints (`shaped` is
    /// then the text at its own size, unused by layout).
    pub auto: Option<Rc<AutoSize>>,
}

/// auto_size_text 3.0.0's `_AutoSizeTextState` (no group, no preset sizes, `wrapWords: true`, the export's only
/// setting being `minFontSize`): its `LayoutBuilder` finds the largest multiple of `stepGranularity` between
/// `minFontSize` and the style's size whose text fits the constraints (`_calculateFontSize`, a binary search over
/// `_checkTextFits`), then builds `Text(style: style.copyWith(fontSize:), textScaleFactor: 1)`. The text is shaped
/// for every candidate size at build (the engine caches them), since the constraints only come at layout.
pub struct AutoSize {
    /// The `TextPainter` of `_checkTextFits` at the default size (the style's, clamped) and the `Text` built at it.
    pub default: (Arc<dyn ShapedText>, Arc<dyn ShapedText>),
    /// The candidates from `floor(minFontSize / stepGranularity)` to `ceil(default / stepGranularity)`: the check's
    /// painter and the `Text`.
    pub candidates: Vec<(Arc<dyn ShapedText>, Arc<dyn ShapedText>)>,
    /// `textAlign ?? TextAlign.left`: the check's alignment.
    pub check_align: TextAlign,
}

impl AutoSize {
    /// The shaped text the `Text` gets for these constraints (`_calculateFontSize` then `_buildText`).
    pub fn pick(&self, c: Constraints) -> Arc<dyn ShapedText> {
        let fits = |shaped: &Arc<dyn ShapedText>| {
            let check = ParagraphBox::text_with(shaped.clone(), self.check_align);
            let pl = text_painter_layout(&check, 0.0, c.max_w);
            !(pl.lines.did_exceed_max_lines() || pl.lines.height() > c.max_h || pl.content_width > c.max_w)
        };
        if fits(&self.default.0) {
            return self.default.1.clone();
        }
        let (mut left, mut right) = (0i64, self.candidates.len() as i64 - 1);
        let mut last_fits = false;
        while left <= right {
            let mid = left + (right - left) / 2;
            if fits(&self.candidates[mid as usize].0) {
                left = mid + 1;
                last_fits = true;
            } else {
                right = mid - 1;
            }
        }
        if !last_fits {
            right += 1;
        }
        let k = right.clamp(0, self.candidates.len() as i64 - 1) as usize;
        self.candidates[k].1.clone()
    }
}

impl std::fmt::Debug for ParagraphBox {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ParagraphBox")
            .field("align", &self.align)
            .field("soft_wrap", &self.soft_wrap)
            .field("overflow", &self.overflow)
            .field("width_basis", &self.width_basis)
            .field("auto", &self.auto.is_some())
            .finish()
    }
}

impl ParagraphBox {
    /// Shapes the text like `RenderParagraph` configures its `TextPainter`: `ellipsis` comes from `overflow`.
    pub fn new(
        engine: &dyn TextEngine,
        mut spec: ParagraphSpec,
        soft_wrap: bool,
        overflow: TextOverflow,
        width_basis: TextWidthBasis,
    ) -> ParagraphBox {
        spec.ellipsis = (overflow == TextOverflow::Ellipsis).then(|| "\u{2026}".to_string());
        let align = spec.align;
        ParagraphBox {
            shaped: engine.shape(&spec),
            align,
            text_direction: TextDirection::Ltr,
            soft_wrap,
            overflow,
            width_basis,
            auto: None,
        }
    }
    /// A `TextPainter` of default settings over shaped text (soft wrap, clip, parent width basis).
    fn text_with(shaped: Arc<dyn ShapedText>, align: TextAlign) -> ParagraphBox {
        ParagraphBox {
            shaped,
            align,
            text_direction: TextDirection::Ltr,
            soft_wrap: true,
            overflow: TextOverflow::Clip,
            width_basis: TextWidthBasis::Parent,
            auto: None,
        }
    }
    /// `AutoSizeText(data, style:, minFontSize:, maxFontSize:, stepGranularity:, maxLines:, textAlign:, overflow:)`
    /// with `spec`'s single span as the merged style (its size the style's, `text_scale` the user's
    /// `MediaQuery.textScaleFactor`).
    #[allow(clippy::too_many_arguments)]
    pub fn auto_size(
        engine: &dyn TextEngine,
        spec: ParagraphSpec,
        min_font_size: f64,
        max_font_size: f64,
        step: f64,
        overflow: TextOverflow,
    ) -> ParagraphBox {
        let user_scale = spec.text_scale;
        let style_size = spec.spans.first().map_or(14.0, |s| s.font_size);
        let check_align = match spec.align {
            TextAlign::Start => TextAlign::Left,
            a => a,
        };
        // `_checkTextFits`' TextPainter: the style at `textScaleFactor: scale`, no ellipsis.
        let check = |scale: f64| {
            let mut s = spec.clone();
            s.text_scale = scale;
            s.ellipsis = None;
            engine.shape(&s)
        };
        // `_buildText`: the style at the font size found, `textScaleFactor: 1`.
        let text = |font_size: f64| {
            let mut s = spec.clone();
            for span in &mut s.spans {
                span.font_size = font_size;
            }
            s.text_scale = 1.0;
            ParagraphBox::new(engine, s, true, overflow, TextWidthBasis::Parent).shaped
        };
        let default_size = style_size.clamp(min_font_size, max_font_size);
        let default = (check(default_size * user_scale / style_size), text(default_size * user_scale));
        let left = (min_font_size / step).floor() as i64;
        let right = (default_size / step).ceil() as i64;
        let candidates = (left..=right.max(left))
            .map(|k| (check(k as f64 * user_scale * step / style_size), text(k as f64 * user_scale * step)))
            .collect();
        let mut b = ParagraphBox::new(engine, spec, true, overflow, TextWidthBasis::Parent);
        b.auto = Some(Rc::new(AutoSize { default, candidates, check_align }));
        b
    }
    /// `Text` defaults: soft wrap, clip, parent width basis.
    pub fn text(engine: &dyn TextEngine, spec: ParagraphSpec) -> ParagraphBox {
        ParagraphBox::new(engine, spec, true, TextOverflow::Clip, TextWidthBasis::Parent)
    }
    /// `RenderParagraph._adjustMaxWidth`.
    fn adjust_max_width(&self, max_w: f64) -> f64 {
        if self.soft_wrap || self.overflow == TextOverflow::Ellipsis {
            max_w
        } else {
            f64::INFINITY
        }
    }
}

/// `TextPainter._computePaintOffsetFraction`.
fn paint_offset_fraction(align: TextAlign, dir: TextDirection) -> f64 {
    match (align, dir) {
        (TextAlign::Left, _) => 0.0,
        (TextAlign::Right, _) => 1.0,
        (TextAlign::Center, _) => 0.5,
        (TextAlign::Start | TextAlign::Justify, TextDirection::Ltr) => 0.0,
        (TextAlign::Start | TextAlign::Justify, TextDirection::Rtl) => 1.0,
        (TextAlign::End, TextDirection::Ltr) => 1.0,
        (TextAlign::End, TextDirection::Rtl) => 0.0,
    }
}

/// The result of `TextPainter.layout(minWidth:, maxWidth:)`.
pub struct PainterLayout {
    pub lines: Arc<dyn TextLines>,
    /// `TextPainter.width`.
    pub content_width: f64,
    /// `paintOffset.dx` (infinite when the text cannot be placed: Flutter then paints nothing).
    pub paint_offset_x: f64,
}

impl PainterLayout {
    pub fn size(&self) -> Size {
        Size::new(self.content_width, self.lines.height())
    }
}

/// `TextPainter.layout` without its cache (the cache only avoids line breaking, with the same result).
pub fn text_painter_layout(p: &ParagraphBox, min_w: f64, max_w: f64) -> PainterLayout {
    let fraction = paint_offset_fraction(p.align, p.text_direction);
    // A text that is not left-aligned is not left at an infinite width: it is laid out again at its max intrinsic
    // width (text_painter.dart:1251, 1273).
    let adjust = !max_w.is_finite() && fraction != 0.0;
    let mut lines = p.shaped.layout(max_w);
    let content_width = match p.width_basis {
        TextWidthBasis::LongestLine => crate::render::layout::geom::clamp_double(lines.longest_line(), min_w, max_w),
        TextWidthBasis::Parent => crate::render::layout::geom::clamp_double(lines.max_intrinsic_line_extent(), min_w, max_w),
    };
    if adjust && min_w.is_finite() {
        let w = lines.max_intrinsic_line_extent();
        lines = p.shaped.layout(w);
    }
    let paint_offset_x = if fraction == 0.0 {
        0.0
    } else if !lines.width().is_finite() {
        f64::INFINITY
    } else {
        fraction * (content_width - lines.width())
    };
    PainterLayout { lines, content_width, paint_offset_x }
}

pub(super) fn perform(t: &mut BoxTree, id: BoxId, p: &ParagraphBox, c: Constraints, dry: bool) -> Size {
    if let Some(auto) = &p.auto {
        // `RenderLayoutBuilder`: no dry layout (`Size.zero`); the text it builds laid out with its constraints.
        if dry {
            return Size::ZERO;
        }
        let text = ParagraphBox { shaped: auto.pick(c), auto: None, ..p.clone() };
        return perform(t, id, &text, c, dry);
    }
    let pl = text_painter_layout(p, c.min_w, p.adjust_max_width(c.max_w));
    let text_size = pl.size();
    let size = c.constrain(text_size);
    if dry {
        return size;
    }
    let overflow_h = size.h < text_size.h || pl.lines.did_exceed_max_lines();
    let overflow_w = size.w < text_size.w;
    let n = &mut t.nodes[id.index()];
    n.overflow = if overflow_h || overflow_w {
        match p.overflow {
            TextOverflow::Visible => None,
            TextOverflow::Clip | TextOverflow::Ellipsis => Some(Overflow::Text { fade: false }),
            TextOverflow::Fade => Some(Overflow::Text { fade: true }),
        }
    } else {
        None
    };
    n.text = Some(TextLayout { lines: pl.lines, paint_offset: Offset::new(pl.paint_offset_x, 0.0) });
    size
}

pub(super) fn intrinsic_size(p: &ParagraphBox, dim: Intrinsic, extent: f64) -> f64 {
    if p.auto.is_some() {
        // `RenderLayoutBuilder` can't compute intrinsics (0 in release).
        return 0.0;
    }
    match dim {
        Intrinsic::MinWidth => p.shaped.min_intrinsic_width(),
        Intrinsic::MaxWidth => p.shaped.max_intrinsic_width(),
        // `_computeIntrinsicHeight`.
        Intrinsic::MinHeight | Intrinsic::MaxHeight => text_painter_layout(p, extent, p.adjust_max_width(extent)).lines.height(),
    }
}

/// RenderParagraph always answers with the alphabetic baseline (paragraph.dart:901).
pub(super) fn baseline_dry(p: &ParagraphBox, c: Constraints) -> Option<f64> {
    if p.auto.is_some() {
        return None;
    }
    Some(text_painter_layout(p, c.min_w, p.adjust_max_width(c.max_w)).lines.alphabetic_baseline())
}
