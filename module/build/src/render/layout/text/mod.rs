pub mod app;
pub mod fixed;

use super::geom::{Rect, TextBaseline};
use std::any::Any;
use std::sync::Arc;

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

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub enum FontStyle {
    #[default]
    Normal,
    Italic,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub enum LeadingDistribution {
    #[default]
    Proportional,
    Even,
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct TextDecoration {
    pub underline: bool,
    pub overline: bool,
    pub line_through: bool,
    pub color: Option<u32>,
    pub style: DecorationStyle,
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

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct TextShadow {
    pub color: u32,
    pub dx: f64,
    pub dy: f64,
    pub blur_radius: f64,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Span {
    pub text: String,
    pub font_family: String,
    pub font_family_fallback: Vec<String>,
    pub font_size: f64,
    pub font_weight: u16,
    pub font_style: FontStyle,
    pub letter_spacing: Option<f64>,
    pub word_spacing: Option<f64>,
    pub height: Option<f64>,
    pub leading_distribution: Option<LeadingDistribution>,
    pub color: Option<u32>,
    pub gradient: Option<Vec<u32>>,
    pub decoration: TextDecoration,
    pub shadows: Vec<TextShadow>,
}

impl Default for Span {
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

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Strut {
    pub font_family: Option<String>,
    pub font_size: Option<f64>,
    pub height: Option<f64>,
    pub leading: Option<f64>,
    pub font_weight: Option<u16>,
    pub font_style: Option<FontStyle>,
    pub force_strut_height: bool,
    pub leading_distribution: Option<LeadingDistribution>,
}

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

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Placeholder {
    pub index: usize,
    pub width: f64,
    pub height: f64,
    pub alignment: PlaceholderAlignment,
    pub baseline: TextBaseline,
    pub baseline_offset: Option<f64>,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct ParagraphSpec {
    pub spans: Vec<Span>,
    pub align: TextAlign,
    pub max_lines: Option<u32>,
    pub ellipsis: Option<String>,
    pub text_scale: f64,
    pub strut: Option<Strut>,
    pub height_behavior: TextHeightBehavior,
    pub placeholders: Vec<Placeholder>,
    pub root: Option<Span>,
}

impl ParagraphSpec {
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

pub trait TextEngine {
    fn shape(&self, spec: &ParagraphSpec) -> Arc<dyn ShapedText>;
}

pub trait ShapedText {
    fn layout(&self, width: f64) -> Arc<dyn TextLines>;
    fn min_intrinsic_width(&self) -> f64;
    fn max_intrinsic_width(&self) -> f64;
    fn as_any(&self) -> &dyn Any;
}

pub trait TextLines {
    fn width(&self) -> f64;
    fn height(&self) -> f64;
    fn longest_line(&self) -> f64;
    fn max_intrinsic_line_extent(&self) -> f64;
    fn alphabetic_baseline(&self) -> f64;
    fn ideographic_baseline(&self) -> f64;
    fn did_exceed_max_lines(&self) -> bool;
    fn lines(&self) -> &[LineMetrics];
    fn placeholder_boxes(&self) -> &[Rect];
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
