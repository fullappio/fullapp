//! The text engine interface (conception § 3.6). The engine only does what `ui.Paragraph` does (shaping, line
//! breaking, metrics); the rules of `TextPainter` / `RenderParagraph` (width basis, alignment offset, ellipsis,
//! `maxLines`, soft wrap) are ported once in `prim/paragraph.rs`, independent of the engine.
//!
//! Implementations: `fixed.rs` (a deterministic test double with the metrics of Flutter's test font, used by the
//! ported Flutter tests and the diagnostics), SkParagraph (`crate::render::text_engine::skia`, decision 3 of 17/11), which
//! the canvas uses with the app's fonts through `app.rs`.

pub mod app;
pub mod fixed;

use super::geom::{Rect, TextBaseline};
use std::any::Any;
use std::sync::Arc;

/// `ui.TextAlign`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub enum TextAlign {
    Left,
    Right,
    Center,
    Justify,
    #[default]
    Start,
    End,
}

/// `ui.FontStyle`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub enum FontStyle {
    #[default]
    Normal,
    Italic,
}

/// `ui.TextLeadingDistribution`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub enum LeadingDistribution {
    #[default]
    Proportional,
    Even,
}

/// `ui.TextDecoration` (flags) and its style.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct TextDecoration {
    pub underline: bool,
    pub overline: bool,
    pub line_through: bool,
    /// ARGB; `None` = the text color.
    pub color: Option<u32>,
    pub style: DecorationStyle,
    /// Multiplier of the font's default thickness.
    pub thickness: Option<f64>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub enum DecorationStyle {
    #[default]
    Solid,
    Double,
    Dotted,
    Dashed,
    Wavy,
}

/// `ui.Shadow` of a text style.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct TextShadow {
    pub color: u32,
    pub dx: f64,
    pub dy: f64,
    pub blur_radius: f64,
}

/// One run of text with its resolved `TextStyle` (the theme is resolved by `build`, conception § 3.6).
#[derive(Clone, PartialEq, Debug)]
pub struct Span {
    pub text: String,
    /// Family as registered with the engine (the export's font files), then the fallbacks.
    pub font_family: String,
    pub font_family_fallback: Vec<String>,
    /// Logical size before `ParagraphSpec::text_scale`.
    pub font_size: f64,
    /// 100..900.
    pub font_weight: u16,
    pub font_style: FontStyle,
    pub letter_spacing: Option<f64>,
    pub word_spacing: Option<f64>,
    /// `TextStyle.height` (multiple of the font size); `None` = the font's own metrics.
    pub height: Option<f64>,
    pub leading_distribution: Option<LeadingDistribution>,
    /// ARGB; `None` when the paint comes from a gradient (`foreground` shader) — see `gradient`.
    pub color: Option<u32>,
    /// Linear gradient of the GradientText helper: ARGB stops, painted over the span's box.
    pub gradient: Option<Vec<u32>>,
    pub decoration: TextDecoration,
    pub shadows: Vec<TextShadow>,
}

impl Default for Span {
    /// `TextStyle()` as `flutter test` resolves it: 14 logical pixels, regular weight, black.
    fn default() -> Self {
        Span {
            text: String::new(),
            font_family: String::new(),
            font_family_fallback: Vec::new(),
            font_size: 14.0,
            font_weight: 400,
            font_style: FontStyle::Normal,
            letter_spacing: None,
            word_spacing: None,
            height: None,
            leading_distribution: None,
            color: Some(0xFF00_0000),
            gradient: None,
            decoration: TextDecoration::default(),
            shadows: Vec::new(),
        }
    }
}

impl Span {
    pub fn new(text: &str, font_size: f64) -> Span {
        Span { text: text.to_string(), font_size, ..Span::default() }
    }
}

/// `ui.StrutStyle`.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Strut {
    pub font_family: Option<String>,
    pub font_size: Option<f64>,
    pub height: Option<f64>,
    pub leading: Option<f64>,
    pub font_weight: Option<u16>,
    pub font_style: Option<FontStyle>,
    pub force_strut_height: bool,
    /// `StrutStyle.leadingDistribution`; `None`: the paragraph's (`TextHeightBehavior.leadingDistribution`), as
    /// `dart:ui`'s `ParagraphBuilder` encodes it.
    pub leading_distribution: Option<LeadingDistribution>,
}

/// `ui.TextHeightBehavior`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct TextHeightBehavior {
    pub apply_height_to_first_ascent: bool,
    pub apply_height_to_last_descent: bool,
    pub leading_distribution: LeadingDistribution,
}

impl Default for TextHeightBehavior {
    fn default() -> Self {
        TextHeightBehavior {
            apply_height_to_first_ascent: true,
            apply_height_to_last_descent: true,
            leading_distribution: LeadingDistribution::Proportional,
        }
    }
}

/// `ui.PlaceholderAlignment`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub enum PlaceholderAlignment {
    #[default]
    Baseline,
    AboveBaseline,
    BelowBaseline,
    Top,
    Bottom,
    Middle,
}

/// An inline box reserved for a `WidgetSpan` (`ui.ParagraphBuilder.addPlaceholder`). `index` is its position in
/// the text (in `char`s of the concatenated spans).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Placeholder {
    pub index: usize,
    pub width: f64,
    pub height: f64,
    pub alignment: PlaceholderAlignment,
    pub baseline: TextBaseline,
    pub baseline_offset: Option<f64>,
}

/// `ui.ParagraphStyle` + the spans (`TextStyle`s) + the placeholders: everything `ui.Paragraph` needs.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct ParagraphSpec {
    pub spans: Vec<Span>,
    pub align: TextAlign,
    pub max_lines: Option<u32>,
    /// `Some("\u{2026}")` when `overflow: TextOverflow.ellipsis` (`RenderParagraph` sets it, not the widget).
    pub ellipsis: Option<String>,
    /// `TextScaler.linear` factor (`MediaQuery.textScaler`); multiplies every font size.
    pub text_scale: f64,
    pub strut: Option<Strut>,
    pub height_behavior: TextHeightBehavior,
    pub placeholders: Vec<Placeholder>,
    /// The root `TextSpan`'s style when it isn't a span of its own (RichText's `text: TextSpan(style:, children:)`):
    /// what `TextPainter` makes the `ParagraphStyle` of (`TextStyle.getParagraphStyle`: the paragraph's font, size,
    /// height, weight, which spans without a family inherit and which an empty line takes). `None`: the first span's
    /// style, as for a `Text` (its text is the root span). Its `text` is ignored.
    pub root: Option<Span>,
}

impl ParagraphSpec {
    /// The style the paragraph is built from (`root`, else the first span's).
    pub fn root_style(&self) -> Option<&Span> {
        self.root.as_ref().or(self.spans.first())
    }
    pub fn new(spans: Vec<Span>) -> ParagraphSpec {
        ParagraphSpec { spans, text_scale: 1.0, ..ParagraphSpec::default() }
    }
    pub fn plain(text: &str, font_size: f64) -> ParagraphSpec {
        ParagraphSpec::new(vec![Span::new(text, font_size)])
    }
    pub fn text(&self) -> String {
        self.spans.iter().map(|s| s.text.as_str()).collect()
    }
}

/// `ui.LineMetrics`.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct LineMetrics {
    pub hard_break: bool,
    pub ascent: f64,
    pub descent: f64,
    pub unscaled_ascent: f64,
    pub height: f64,
    pub width: f64,
    pub left: f64,
    pub baseline: f64,
    pub line_number: usize,
}

/// The engine: builds a shaped paragraph (`ui.ParagraphBuilder.build`). Implementations cache by the spec's
/// fingerprint.
pub trait TextEngine {
    fn shape(&self, spec: &ParagraphSpec) -> Arc<dyn ShapedText>;
}

/// A built `ui.Paragraph` before line breaking.
pub trait ShapedText {
    /// `ui.Paragraph.layout(ParagraphConstraints(width: width))`; `width` may be infinite. Cached by width.
    fn layout(&self, width: f64) -> Arc<dyn TextLines>;
    /// `ui.Paragraph.minIntrinsicWidth` (the widest unbreakable run).
    fn min_intrinsic_width(&self) -> f64;
    /// `ui.Paragraph.maxIntrinsicWidth` (the text without soft line breaks).
    fn max_intrinsic_width(&self) -> f64;
    /// The engine's own object (tests read the text the test engine shaped).
    fn as_any(&self) -> &dyn Any;
}

/// A laid-out `ui.Paragraph` (the result of `layout(width)`), in logical pixels.
pub trait TextLines {
    /// `ui.Paragraph.width`: the input width (infinite when laid out without a bound).
    fn width(&self) -> f64;
    fn height(&self) -> f64;
    fn longest_line(&self) -> f64;
    fn max_intrinsic_line_extent(&self) -> f64;
    fn alphabetic_baseline(&self) -> f64;
    fn ideographic_baseline(&self) -> f64;
    fn did_exceed_max_lines(&self) -> bool;
    fn lines(&self) -> &[LineMetrics];
    /// `ui.Paragraph.getBoxesForPlaceholders`, in paragraph coordinates.
    fn placeholder_boxes(&self) -> &[Rect];
    /// The paint handle: the engine's own object, downcast by the matching paint backend (step 3: the display
    /// list; conception § 3.6 had `paint(&self, out: &mut DisplayList, origin)`, which needs the display list).
    fn as_any(&self) -> &dyn Any;
}

impl dyn TextLines {
    pub fn baseline(&self, which: TextBaseline) -> f64 {
        match which {
            TextBaseline::Alphabetic => self.alphabetic_baseline(),
            TextBaseline::Ideographic => self.ideographic_baseline(),
        }
    }
}
