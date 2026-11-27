//! A deterministic text engine with the metrics of Flutter's test font (Ahem / FlutterTest): every glyph is a square
//! of the font size, the line height is the font size (times `TextStyle.height`), ascent 0.8 em, descent 0.2 em.
//! Line breaks after spaces and U+200B, hard breaks on `\n`, a word wider than the line is broken between glyphs.
//! It is the test double of the ported Flutter tests (their numbers assume this font) and of the layout tests; the
//! real engine (SkParagraph) implements the same traits.

use super::{LineMetrics, ParagraphSpec, ShapedText, TextEngine, TextLines};
use crate::render::layout::geom::{Rect, PRECISION_ERROR_TOLERANCE};
use std::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

const ASCENT: f64 = 0.8;

#[derive(Default)]
pub struct FixedTextEngine;

impl TextEngine for FixedTextEngine {
    fn shape(&self, spec: &ParagraphSpec) -> Arc<dyn ShapedText> {
        Arc::new(FixedShaped::new(spec))
    }
}

#[derive(Clone, Copy, Debug)]
struct Glyph {
    ch: char,
    advance: f64,
    /// Font size after the text scale.
    size: f64,
    /// Line height contributed by this glyph.
    line_height: f64,
}

impl Glyph {
    fn is_break(self) -> bool {
        self.ch == ' ' || self.ch == '\u{200B}'
    }
}

pub struct FixedShaped {
    /// Hard lines (split on `\n`), each a list of words; a word keeps its trailing break characters.
    hard_lines: Vec<Vec<Vec<Glyph>>>,
    /// Size of an empty line (the first span's style, or the strut).
    empty_line_height: f64,
    strut_height: Option<f64>,
    max_lines: Option<u32>,
    cache: RefCell<HashMap<u64, Arc<FixedLines>>>,
}

fn visible_width(word: &[Glyph]) -> f64 {
    let end = word.iter().rposition(|g| !g.is_break()).map_or(0, |i| i + 1);
    word[..end].iter().map(|g| g.advance).sum()
}

fn full_width(word: &[Glyph]) -> f64 {
    word.iter().map(|g| g.advance).sum()
}

impl FixedShaped {
    pub fn new(spec: &ParagraphSpec) -> FixedShaped {
        let scale = if spec.text_scale > 0.0 { spec.text_scale } else { 1.0 };
        let mut hard_lines: Vec<Vec<Vec<Glyph>>> = vec![Vec::new()];
        let mut word: Vec<Glyph> = Vec::new();
        for span in &spec.spans {
            let size = span.font_size * scale;
            let line_height = size * span.height.unwrap_or(1.0);
            for ch in span.text.chars() {
                if ch == '\n' {
                    let line = hard_lines.last_mut().unwrap();
                    if !word.is_empty() {
                        line.push(std::mem::take(&mut word));
                    }
                    hard_lines.push(Vec::new());
                    continue;
                }
                let advance = if ch == '\u{200B}' { 0.0 } else { size + span.letter_spacing.unwrap_or(0.0) };
                let g = Glyph { ch, advance, size, line_height };
                if !g.is_break() && word.last().is_some_and(|l| l.is_break()) {
                    hard_lines.last_mut().unwrap().push(std::mem::take(&mut word));
                }
                word.push(g);
            }
        }
        if !word.is_empty() {
            hard_lines.last_mut().unwrap().push(word);
        }
        let first = spec.root_style();
        let empty_size = first.map_or(14.0, |s| s.font_size) * scale;
        let empty_line_height = empty_size * first.and_then(|s| s.height).unwrap_or(1.0);
        let strut_height = spec.strut.as_ref().filter(|s| s.force_strut_height).map(|s| {
            s.font_size.unwrap_or(14.0) * scale * s.height.unwrap_or(1.0)
        });
        FixedShaped { hard_lines, empty_line_height, strut_height, max_lines: spec.max_lines, cache: RefCell::default() }
    }

    fn break_lines(&self, width: f64) -> FixedLines {
        // Each output line: (glyphs, hard_break).
        let mut out: Vec<(Vec<Glyph>, bool)> = Vec::new();
        for (i, words) in self.hard_lines.iter().enumerate() {
            let hard = i + 1 < self.hard_lines.len();
            let mut line: Vec<Glyph> = Vec::new();
            for w in words {
                let mut word: &[Glyph] = w;
                if !line.is_empty() && full_width(&line) + visible_width(word) - width > PRECISION_ERROR_TOLERANCE {
                    out.push((std::mem::take(&mut line), false));
                }
                // A word wider than the line is broken between glyphs (at least one glyph per line).
                while line.is_empty() && visible_width(word) - width > PRECISION_ERROR_TOLERANCE && word.len() > 1 {
                    let mut n = 1;
                    let mut acc = word[0].advance;
                    while n < word.len() && acc + word[n].advance - width <= PRECISION_ERROR_TOLERANCE {
                        acc += word[n].advance;
                        n += 1;
                    }
                    if n >= word.len() {
                        break;
                    }
                    out.push((word[..n].to_vec(), false));
                    word = &word[n..];
                }
                line.extend_from_slice(word);
            }
            out.push((line, hard));
        }
        let total = out.len();
        let exceeded = self.max_lines.is_some_and(|m| total > m as usize);
        if let Some(m) = self.max_lines {
            out.truncate(m.max(1) as usize);
        }
        let mut lines = Vec::with_capacity(out.len());
        let mut top = 0.0;
        for (n, (glyphs, hard)) in out.iter().enumerate() {
            let height = match self.strut_height {
                Some(h) => h,
                None => glyphs.iter().map(|g| g.line_height).fold(None, |m: Option<f64>, h| Some(m.map_or(h, |m| m.max(h))))
                    .unwrap_or(self.empty_line_height),
            };
            let ascent = height * ASCENT;
            lines.push(LineMetrics {
                hard_break: *hard,
                ascent,
                descent: height - ascent,
                unscaled_ascent: ascent,
                height,
                width: visible_width(glyphs),
                left: 0.0,
                baseline: top + ascent,
                line_number: n,
            });
            top += height;
        }
        let max_intrinsic = self.max_intrinsic_width();
        FixedLines {
            width,
            height: top,
            longest_line: lines.iter().map(|l| l.width).fold(0.0, f64::max),
            max_intrinsic,
            exceeded,
            lines,
        }
    }
}

impl ShapedText for FixedShaped {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn layout(&self, width: f64) -> Arc<dyn TextLines> {
        let key = width.to_bits();
        if let Some(l) = self.cache.borrow().get(&key) {
            return l.clone();
        }
        let l = Arc::new(self.break_lines(width));
        self.cache.borrow_mut().insert(key, l.clone());
        l
    }
    fn min_intrinsic_width(&self) -> f64 {
        self.hard_lines.iter().flatten().map(|w| visible_width(w)).fold(0.0, f64::max)
    }
    fn max_intrinsic_width(&self) -> f64 {
        self.hard_lines
            .iter()
            .map(|words| {
                let all: Vec<Glyph> = words.iter().flatten().copied().collect();
                visible_width(&all)
            })
            .fold(0.0, f64::max)
    }
}

pub struct FixedLines {
    width: f64,
    height: f64,
    longest_line: f64,
    max_intrinsic: f64,
    exceeded: bool,
    lines: Vec<LineMetrics>,
}

impl TextLines for FixedLines {
    fn width(&self) -> f64 {
        self.width
    }
    fn height(&self) -> f64 {
        self.height
    }
    fn longest_line(&self) -> f64 {
        self.longest_line
    }
    fn max_intrinsic_line_extent(&self) -> f64 {
        self.max_intrinsic
    }
    fn alphabetic_baseline(&self) -> f64 {
        self.lines.first().map_or(0.0, |l| l.ascent)
    }
    fn ideographic_baseline(&self) -> f64 {
        self.lines.first().map_or(0.0, |l| l.ascent + l.descent)
    }
    fn did_exceed_max_lines(&self) -> bool {
        self.exceeded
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

impl FixedShaped {
    /// The text shaped (tests).
    pub fn text(&self) -> String {
        let lines: Vec<String> = self.hard_lines.iter().map(|words| words.iter().flatten().map(|g| g.ch).collect()).collect();
        lines.join("\n")
    }
}

/// The text of every paragraph of `tree` shaped by this engine, in box order (tests).
#[cfg(test)]
pub fn texts(tree: &crate::render::layout::tree::BoxTree) -> Vec<String> {
    tree.nodes.iter().filter_map(|b| match &b.prim {
        crate::render::layout::prim::Prim::Paragraph(p) => p.shaped.as_any().downcast_ref::<FixedShaped>().map(FixedShaped::text),
        _ => None,
    }).collect()
}
