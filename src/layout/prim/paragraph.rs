//! `rendering/paragraph.dart` `RenderParagraph` (performLayout :905, intrinsics :737-793, baselines :876-901) and
//! the width rules of `painting/text_painter.dart` `TextPainter.layout` (:1221) / `_contentWidthFor` (:414) /
//! `paintOffset` (:452), on top of the `TextEngine` interface. Inline children (`WidgetSpan`) come with RichText
//! (step 4): their placeholders are already part of `ParagraphSpec`.

use super::Intrinsic;
use crate::layout::geom::{Constraints, Offset, Size, TextDirection};
use crate::layout::text::{ParagraphSpec, ShapedText, TextAlign, TextEngine, TextLines};
use crate::layout::tree::{BoxId, BoxTree, Overflow, TextLayout};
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
pub struct ParagraphBox {
    pub shaped: Arc<dyn ShapedText>,
    pub align: TextAlign,
    pub text_direction: TextDirection,
    pub soft_wrap: bool,
    pub overflow: TextOverflow,
    pub width_basis: TextWidthBasis,
}

impl std::fmt::Debug for ParagraphBox {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ParagraphBox")
            .field("align", &self.align)
            .field("soft_wrap", &self.soft_wrap)
            .field("overflow", &self.overflow)
            .field("width_basis", &self.width_basis)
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
        }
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
        TextWidthBasis::LongestLine => crate::layout::geom::clamp_double(lines.longest_line(), min_w, max_w),
        TextWidthBasis::Parent => crate::layout::geom::clamp_double(lines.max_intrinsic_line_extent(), min_w, max_w),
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
    match dim {
        Intrinsic::MinWidth => p.shaped.min_intrinsic_width(),
        Intrinsic::MaxWidth => p.shaped.max_intrinsic_width(),
        // `_computeIntrinsicHeight`.
        Intrinsic::MinHeight | Intrinsic::MaxHeight => text_painter_layout(p, extent, p.adjust_max_width(extent)).lines.height(),
    }
}

/// RenderParagraph always answers with the alphabetic baseline (paragraph.dart:901).
pub(super) fn baseline_dry(p: &ParagraphBox, c: Constraints) -> Option<f64> {
    Some(text_painter_layout(p, c.min_w, p.adjust_max_width(c.max_w)).lines.alphabetic_baseline())
}
