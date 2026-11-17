//! A provisional text engine on egui's text layout, behind the `TextEngine` traits, until SkParagraph (decision 3
//! of 17/11) lands in its place: egui lays out the paragraph at its logical size, the paint step lays it out again at
//! the zoom. Known limits (docs/phase5/essai_texte.md): egui's line breaks, advances and line heights are not
//! SkParagraph's; nothing here is meant to last.

use super::{FontStyle, LineMetrics, ParagraphSpec, ShapedText, Span, TextEngine, TextLines};
use crate::layout::geom::Rect;
use egui::text::{LayoutJob, LayoutSection, TextFormat};
use egui::{Color32, FontFamily, FontId, Stroke};
use std::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

pub struct EguiTextEngine {
    pub ctx: egui::Context,
}

impl TextEngine for EguiTextEngine {
    fn shape(&self, spec: &ParagraphSpec) -> Arc<dyn ShapedText> {
        Arc::new(EguiShaped::new(&self.ctx, spec))
    }
}

/// The egui family of a span: the project's own font when loaded, else the editor's Inter at the nearest weight.
fn family(span: &Span) -> FontFamily {
    let bold = span.font_weight >= 600;
    if let Some(f) = crate::icon_picker::text_family(&span.font_family, bold) {
        return f;
    }
    match span.font_weight {
        700.. => crate::render::bold_family(),
        600.. => FontFamily::Name("storyboard-bold".into()),
        _ => FontFamily::Proportional,
    }
}

fn argb(c: u32) -> Color32 {
    Color32::from_rgba_unmultiplied((c >> 16) as u8, (c >> 8) as u8, c as u8, (c >> 24) as u8)
}

/// The paragraph as an egui job at the scale `k` (1 = logical pixels).
fn job(spec: &ParagraphSpec, k: f32) -> LayoutJob {
    let scale = if spec.text_scale > 0.0 { spec.text_scale as f32 } else { 1.0 };
    let mut job = LayoutJob::default();
    for span in &spec.spans {
        let size = (span.font_size as f32 * scale * k).max(0.1);
        let color = span.color.or_else(|| span.gradient.as_ref().and_then(|g| g.first().copied())).map(argb).unwrap_or(Color32::BLACK);
        let mut f = TextFormat::simple(FontId::new(size, family(span)), color);
        f.italics = span.font_style == FontStyle::Italic;
        f.extra_letter_spacing = span.letter_spacing.unwrap_or(0.0) as f32 * scale * k;
        f.line_height = span.height.map(|h| size * h as f32);
        let stroke = Stroke::new((size / 14.0).max(k), span.decoration.color.map(argb).unwrap_or(color));
        if span.decoration.underline {
            f.underline = stroke;
        }
        if span.decoration.line_through {
            f.strikethrough = stroke;
        }
        let start = job.text.len();
        job.text.push_str(&span.text);
        job.sections.push(LayoutSection { leading_space: 0.0, byte_range: start..job.text.len(), format: f });
    }
    job.halign = egui::Align::LEFT;
    if let Some(max) = spec.max_lines {
        job.wrap.max_rows = max as usize;
    }
    job.wrap.overflow_character = spec.ellipsis.as_ref().and_then(|e| e.chars().next());
    job
}

pub struct EguiShaped {
    ctx: egui::Context,
    spec: ParagraphSpec,
    cache: RefCell<HashMap<u64, Arc<EguiLines>>>,
    intrinsics: RefCell<Option<(f64, f64)>>,
}

impl EguiShaped {
    fn new(ctx: &egui::Context, spec: &ParagraphSpec) -> EguiShaped {
        EguiShaped { ctx: ctx.clone(), spec: spec.clone(), cache: RefCell::new(HashMap::new()), intrinsics: RefCell::new(None) }
    }
    fn galley(&self, width: f32, k: f32) -> Arc<egui::Galley> {
        let mut j = job(&self.spec, k);
        j.wrap.max_width = width;
        self.ctx.fonts_mut(|f| f.layout_job(j))
    }
    fn intrinsics(&self) -> (f64, f64) {
        if let Some(v) = *self.intrinsics.borrow() {
            return v;
        }
        let max = self.galley(f32::INFINITY, 1.0).rows.iter().map(|r| r.rect().width()).fold(0.0f32, f32::max) as f64;
        // The widest word: each run between spaces laid out alone.
        let mut min = 0.0f64;
        let mut one = self.spec.clone();
        for (i, span) in self.spec.spans.iter().enumerate() {
            for word in span.text.split([' ', '\n', '\u{200B}']).filter(|w| !w.is_empty()) {
                one.spans = vec![Span { text: word.to_string(), ..self.spec.spans[i].clone() }];
                one.max_lines = None;
                let mut j = job(&one, 1.0);
                j.wrap.max_width = f32::INFINITY;
                let g = self.ctx.fonts_mut(|f| f.layout_job(j));
                min = min.max(g.size().x as f64);
            }
        }
        *self.intrinsics.borrow_mut() = Some((min, max));
        (min, max)
    }
}

impl ShapedText for EguiShaped {
    fn layout(&self, width: f64) -> Arc<dyn TextLines> {
        let key = width.to_bits();
        if let Some(l) = self.cache.borrow().get(&key) {
            return l.clone();
        }
        // egui wraps a line wider than the width by a rounding error: a hair of room, as the old canvas gave.
        let w = if width.is_finite() { width as f32 + 0.01 } else { f32::INFINITY };
        let galley = self.galley(w, 1.0);
        let lines: Vec<LineMetrics> = galley
            .rows
            .iter()
            .enumerate()
            .map(|(i, r)| {
                let rect = r.rect();
                let ascent = r.row.glyphs.first().map_or(rect.height() * 0.8, |g| g.font_ascent) as f64;
                LineMetrics {
                    hard_break: r.row.ends_with_newline,
                    ascent,
                    descent: rect.height() as f64 - ascent,
                    unscaled_ascent: ascent,
                    height: rect.height() as f64,
                    width: rect.width() as f64,
                    left: rect.left() as f64,
                    baseline: rect.top() as f64 + ascent,
                    line_number: i,
                }
            })
            .collect();
        let l = Arc::new(EguiLines { spec: self.spec.clone(), width, galley, lines });
        self.cache.borrow_mut().insert(key, l.clone());
        l
    }
    fn min_intrinsic_width(&self) -> f64 {
        self.intrinsics().0
    }
    fn max_intrinsic_width(&self) -> f64 {
        self.intrinsics().1
    }
}

pub struct EguiLines {
    spec: ParagraphSpec,
    width: f64,
    galley: Arc<egui::Galley>,
    lines: Vec<LineMetrics>,
}

impl TextLines for EguiLines {
    fn width(&self) -> f64 {
        self.width
    }
    fn height(&self) -> f64 {
        self.galley.size().y as f64
    }
    fn longest_line(&self) -> f64 {
        self.lines.iter().map(|l| l.width).fold(0.0, f64::max)
    }
    fn max_intrinsic_line_extent(&self) -> f64 {
        self.longest_line()
    }
    fn alphabetic_baseline(&self) -> f64 {
        self.lines.first().map_or(0.0, |l| l.baseline)
    }
    fn ideographic_baseline(&self) -> f64 {
        self.lines.first().map_or(0.0, |l| l.baseline + l.descent)
    }
    fn did_exceed_max_lines(&self) -> bool {
        self.galley.elided
    }
    fn lines(&self) -> &[LineMetrics] {
        &self.lines
    }
    fn placeholder_boxes(&self) -> &[Rect] {
        &[]
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl EguiLines {
    /// The paragraph laid out again at the zoom `s` for painting at `pos` (screen points); `opacity` multiplies.
    pub fn paint(&self, painter: &egui::Painter, pos: egui::Pos2, s: f32) {
        let galley = if s == 1.0 {
            self.galley.clone()
        } else {
            let mut j = job(&self.spec, s);
            j.wrap.max_width = if self.width.is_finite() { (self.width as f32 + 0.01) * s } else { f32::INFINITY };
            painter.layout_job(j)
        };
        painter.galley(pos, galley, Color32::BLACK);
    }
}
