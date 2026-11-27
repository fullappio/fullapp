use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use skia_safe::textlayout::{
    self as skt, FontCollection, ParagraphBuilder, PlaceholderStyle, RectHeightStyle, RectWidthStyle, TextShadow,
    TypefaceFontProvider,
};
use skia_safe::{font_style, AlphaType, Color, ColorType, FontMgr, ImageInfo, Point};

use super::fonts::{google_fonts_families, FontStore};
use super::TextRaster;
use crate::render::layout::geom::{Rect, TextBaseline};
use crate::render::layout::text::{DecorationStyle, FontStyle, LeadingDistribution, LineMetrics, ParagraphSpec, Placeholder, PlaceholderAlignment, ShapedText, Span, TextAlign, TextEngine, TextLines};

#[derive(Clone, Debug)]
pub struct EngineConfig {
    pub fallback: bool,
    pub default_families: Vec<String>,
    pub emoji: Option<String>,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self { fallback: true, default_families: vec![default_family().into()], emoji: Some(default_emoji_family().into()) }
    }
}

pub fn default_family() -> &'static str {
    if cfg!(target_os = "macos") || cfg!(target_os = "ios") { ".AppleSystemUIFont" } else { "sans-serif" }
}

pub fn default_emoji_family() -> &'static str {
    if cfg!(target_os = "macos") || cfg!(target_os = "ios") { "Apple Color Emoji" } else { "Noto Color Emoji" }
}

pub fn has_emoji(text: &str) -> bool {
    text.chars().any(|c| {
        matches!(c as u32, 0x1F000..=0x1FAFF | 0x2600..=0x27BF | 0x2300..=0x23FF | 0x2B00..=0x2BFF | 0xFE0F | 0x20E3 | 0xE0020..=0xE007F
            | 0x3030 | 0x303D | 0x3297 | 0x3299)
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct FlutterSettings {
    pub hinting_off: bool,
    pub replace_tab_characters: bool,
    pub apply_rounding_hack: bool,
}

impl Default for FlutterSettings {
    fn default() -> Self {
        Self { hinting_off: true, replace_tab_characters: true, apply_rounding_hack: false }
    }
}

const CACHE_LIMIT: usize = 4096;
const LAYOUT_CACHE_LIMIT: usize = 16;
const RASTER_LIMIT: usize = 64 << 20;

#[derive(Clone, Debug, PartialEq)]
pub enum GoogleFont {
    Ready(String, Vec<String>),
    Pending,
    Missing(String),
}

pub struct SkiaTextEngine {
    config: EngineConfig,
    settings: FlutterSettings,
    mgr: FontMgr,
    dynamic: RefCell<TypefaceFontProvider>,
    asset: RefCell<TypefaceFontProvider>,
    registered: RefCell<HashSet<String>>,
    emoji: RefCell<Option<String>>,
    families: RefCell<HashMap<String, bool>>,
    collection: RefCell<FontCollection>,
    cache: RefCell<HashMap<u64, Vec<(ParagraphSpec, Arc<SkiaShaped>)>>>,
    cache_len: Cell<usize>,
}

impl SkiaTextEngine {
    pub fn new(config: EngineConfig) -> Self {
        let mgr = FontMgr::new();
        let dynamic = TypefaceFontProvider::new();
        let asset = TypefaceFontProvider::new();
        let mut collection = FontCollection::new();
        collection.set_default_font_manager_and_family_names(mgr.clone(), &config.default_families);
        collection.set_asset_font_manager(FontMgr::from(asset.clone()));
        collection.set_dynamic_font_manager(FontMgr::from(dynamic.clone()));
        if !config.fallback {
            collection.disable_font_fallback();
        }
        let emoji = config.emoji.clone().filter(|_| config.fallback);
        Self {
            config,
            settings: FlutterSettings::default(),
            mgr,
            dynamic: RefCell::new(dynamic),
            asset: RefCell::new(asset),
            registered: RefCell::new(HashSet::new()),
            emoji: RefCell::new(emoji),
            families: RefCell::new(HashMap::new()),
            collection: RefCell::new(collection),
            cache: RefCell::new(HashMap::new()),
            cache_len: Cell::new(0),
        }
    }

    pub fn config(&self) -> &EngineConfig {
        &self.config
    }

    pub fn register_font(&self, family: &str, bytes: &[u8]) -> Result<(), String> {
        let tf = self.mgr.new_from_data(bytes, None).ok_or_else(|| format!("{family}: not a font"))?;
        self.dynamic.borrow_mut().register_typeface(tf, Some(family));
        self.fonts_changed();
        Ok(())
    }

    pub fn register_asset_font(&self, family: &str, bytes: &[u8]) -> Result<(), String> {
        let tf = self.mgr.new_from_data(bytes, None).ok_or_else(|| format!("{family}: not a font"))?;
        self.asset.borrow_mut().register_typeface(tf, Some(family));
        self.fonts_changed();
        Ok(())
    }

    pub fn load_google_font(&self, store: &FontStore, family: &str, weight: u16, italic: bool) -> Result<(String, Vec<String>), String> {
        match self.google_font(store, family, weight, italic, true) {
            GoogleFont::Ready(first, fallback) => Ok((first, fallback)),
            GoogleFont::Pending => Err(format!("{family}: downloading")),
            GoogleFont::Missing(e) => Err(e),
        }
    }

    pub fn google_font(&self, store: &FontStore, family: &str, weight: u16, italic: bool, block: bool) -> GoogleFont {
        let Some((mut families, file)) = google_fonts_families(family, weight, italic) else {
            return GoogleFont::Missing(format!("{family} is not in the google_fonts table"));
        };
        if let Err(not_ready) = self.load_file(store, &families[0], file, block) {
            return not_ready;
        }
        let first = families.remove(0);
        GoogleFont::Ready(first, families)
    }

    pub fn pinned_font(&self, store: &FontStore, family: &str, file: &'static super::fonts::GoogleFile, block: bool) -> GoogleFont {
        match self.load_file(store, family, file, block) {
            Ok(()) => GoogleFont::Ready(family.to_string(), Vec::new()),
            Err(not_ready) => not_ready,
        }
    }

    fn load_file(&self, store: &FontStore, family: &str, file: &'static super::fonts::GoogleFile, block: bool) -> Result<(), GoogleFont> {
        if self.registered.borrow().contains(family) {
            return Ok(());
        }
        let bytes = match store.local_bytes(file) {
            Some(b) => b,
            None if block => store.bytes(file).map_err(GoogleFont::Missing)?,
            None if store.allow_download && super::fonts::fetch_in_background(store, file) => return Err(GoogleFont::Pending),
            None => return Err(GoogleFont::Missing(format!("{family}: no font file"))),
        };
        self.register_font(family, &bytes).map_err(GoogleFont::Missing)?;
        self.registered.borrow_mut().insert(family.to_string());
        Ok(())
    }

    pub fn emoji_family(&self) -> Option<String> {
        self.emoji.borrow().clone()
    }

    pub fn set_emoji_family(&self, family: Option<String>) {
        if *self.emoji.borrow() != family {
            *self.emoji.borrow_mut() = family;
            self.fonts_changed();
        }
    }

    pub fn has_family(&self, family: &str) -> bool {
        if family.is_empty() {
            return false;
        }
        if let Some(&known) = self.families.borrow().get(family) {
            return known;
        }
        let found = [FontMgr::from(self.dynamic.borrow().clone()), FontMgr::from(self.asset.borrow().clone()), self.mgr.clone()]
            .iter()
            .any(|m| m.match_family(family).count() > 0);
        self.families.borrow_mut().insert(family.to_string(), found);
        found
    }

    fn emoji_tail(&self, s: &Span, p: &TxtParagraph) -> Vec<String> {
        let Some(emoji) = self.emoji.borrow().clone() else { return Vec::new() };
        if !has_emoji(&s.text) {
            return Vec::new();
        }
        let mut tail = Vec::new();
        if !span_families(s, p).iter().any(|f| self.has_family(f)) {
            tail.extend(self.config.default_families.iter().cloned());
        }
        tail.push(emoji);
        tail
    }

    fn fonts_changed(&self) {
        self.families.borrow_mut().clear();
        self.collection.borrow_mut().clear_caches();
        self.cache.borrow_mut().clear();
        self.cache_len.set(0);
    }

    #[cfg(test)]
    pub(super) fn set_flutter_settings(&mut self, settings: FlutterSettings) {
        self.settings = settings;
        self.fonts_changed();
    }

    pub fn paragraph_style(&self, spec: &ParagraphSpec) -> skt::ParagraphStyle {
        paragraph_style(spec, &TxtParagraph::from_spec(spec), &self.settings)
    }

    pub fn build_paragraph(&self, spec: &ParagraphSpec) -> skt::Paragraph {
        let p = TxtParagraph::from_spec(spec);
        let tails: Vec<Vec<String>> = spec.spans.iter().map(|s| self.emoji_tail(s, &p)).collect();
        build(spec, &self.settings, &self.collection.borrow(), &tails)
    }
}

impl TextEngine for SkiaTextEngine {
    fn shape(&self, spec: &ParagraphSpec) -> Arc<dyn ShapedText> {
        let key = {
            let mut h = DefaultHasher::new();
            format!("{spec:?}").hash(&mut h);
            h.finish()
        };
        if let Some(v) = self.cache.borrow().get(&key) {
            if let Some((_, s)) = v.iter().find(|(s, _)| s == spec) {
                return s.clone();
            }
        }
        let para = self.build_paragraph(spec);
        let shaped = Arc::new(SkiaShaped::new(para, spec));
        if self.cache_len.get() >= CACHE_LIMIT {
            self.cache.borrow_mut().clear();
            self.cache_len.set(0);
        }
        self.cache.borrow_mut().entry(key).or_default().push((spec.clone(), shaped.clone()));
        self.cache_len.set(self.cache_len.get() + 1);
        shaped
    }
}

const DEFAULT_FONT_SIZE: f64 = 14.0;

struct TxtParagraph {
    weight: u16,
    italic: bool,
    font_family: String,
    size: f64,
    height: f64,
    height_override: bool,
}

impl TxtParagraph {
    fn from_spec(spec: &ParagraphSpec) -> Self {
        match spec.root_style() {
            Some(s) => Self {
                weight: s.font_weight,
                italic: s.font_style == FontStyle::Italic,
                font_family: s.font_family.clone(),
                size: spec.text_scale * s.font_size,
                height: s.height.unwrap_or(1.0),
                height_override: s.height.is_some(),
            },
            None => Self {
                weight: 400,
                italic: false,
                font_family: String::new(),
                size: spec.text_scale * DEFAULT_FONT_SIZE,
                height: 1.0,
                height_override: false,
            },
        }
    }
}

fn span_families<'a>(s: &'a Span, p: &'a TxtParagraph) -> Vec<&'a str> {
    if s.font_family.is_empty() && s.font_family_fallback.is_empty() {
        vec![p.font_family.as_str()]
    } else {
        std::iter::once(s.font_family.as_str()).chain(s.font_family_fallback.iter().map(|f| f.as_str())).collect()
    }
}

fn text_style(s: &Span, p: &TxtParagraph, text_scale: f64, tail: &[String]) -> skt::TextStyle {
    let mut t = skt::TextStyle::new();
    t.set_color(Color::new(s.color.or_else(|| s.gradient.as_ref().and_then(|g| g.first().copied())).unwrap_or(0xFF00_0000)));
    let d = &s.decoration;
    let mut deco = skt::TextDecoration::NO_DECORATION;
    if d.underline { deco |= skt::TextDecoration::UNDERLINE; }
    if d.overline { deco |= skt::TextDecoration::OVERLINE; }
    if d.line_through { deco |= skt::TextDecoration::LINE_THROUGH; }
    t.set_decoration_type(deco);
    t.set_decoration_color(Color::new(d.color.unwrap_or(0)));
    t.set_decoration_style(match d.style {
        DecorationStyle::Solid => skt::TextDecorationStyle::Solid,
        DecorationStyle::Double => skt::TextDecorationStyle::Double,
        DecorationStyle::Dotted => skt::TextDecorationStyle::Dotted,
        DecorationStyle::Dashed => skt::TextDecorationStyle::Dashed,
        DecorationStyle::Wavy => skt::TextDecorationStyle::Wavy,
    });
    t.set_decoration_thickness_multiplier(d.thickness.unwrap_or(1.0) as f32);
    t.set_font_style(sk_font_style(s.font_weight, s.font_style == FontStyle::Italic));
    t.set_text_baseline(skt::TextBaseline::Alphabetic);
    let mut families = span_families(s, p);
    families.extend(tail.iter().map(String::as_str));
    t.set_font_families(&families);
    t.set_font_size((text_scale * s.font_size) as f32);
    t.set_letter_spacing(s.letter_spacing.unwrap_or(0.0) as f32);
    t.set_word_spacing(s.word_spacing.unwrap_or(0.0) as f32);
    let height = s.height.unwrap_or(0.0);
    t.set_height(if s.height.is_some() { height as f32 } else { p.height as f32 });
    t.set_height_override(if s.height.is_some() { height != 0.0 } else { p.height_override });
    t.set_half_leading(s.leading_distribution == Some(LeadingDistribution::Even));
    t.set_locale("");
    t.reset_font_features();
    t.reset_shadows();
    for sh in &s.shadows {
        t.add_shadow(TextShadow::new(Color::new(sh.color), Point::new(sh.dx as f32, sh.dy as f32), radius_to_sigma(sh.blur_radius)));
    }
    t
}

fn radius_to_sigma(radius: f64) -> f64 {
    if radius > 0.0 { radius * 0.57735 + 0.5 } else { 0.0 }
}

fn sk_font_style(weight: u16, italic: bool) -> skia_safe::FontStyle {
    skia_safe::FontStyle::new(
        font_style::Weight::from(weight as i32),
        font_style::Width::NORMAL,
        if italic { font_style::Slant::Italic } else { font_style::Slant::Upright },
    )
}

fn paragraph_style(spec: &ParagraphSpec, p: &TxtParagraph, settings: &FlutterSettings) -> skt::ParagraphStyle {
    let mut skia = skt::ParagraphStyle::new();
    let mut ts = skt::TextStyle::new();
    ts.set_font_style(sk_font_style(p.weight, p.italic));
    ts.set_font_size(p.size as f32);
    ts.set_height(p.height as f32);
    ts.set_height_override(p.height_override);
    ts.set_font_families(&[p.font_family.as_str()]);
    ts.set_locale("");
    skia.set_text_style(&ts);

    let mut strut = skt::StrutStyle::new();
    let enabled = spec.strut.as_ref().is_some_and(|s| {
        !(s.font_family.is_none() && s.font_size.is_none() && s.height.is_none() && s.leading.is_none()
            && s.font_weight.is_none() && s.font_style.is_none() && !s.force_strut_height)
    });
    let s = if enabled { spec.strut.clone().unwrap_or_default() } else { Default::default() };
    strut.set_font_style(sk_font_style(s.font_weight.unwrap_or(400), s.font_style == Some(FontStyle::Italic)));
    strut.set_font_size(s.font_size.map(|v| (spec.text_scale * v) as f32).unwrap_or(14.0));
    strut.set_height(s.height.map(|v| v as f32).unwrap_or(1.0));
    strut.set_height_override(s.height.is_some());
    let distribution = s.leading_distribution.unwrap_or(spec.height_behavior.leading_distribution);
    strut.set_half_leading(enabled && distribution == LeadingDistribution::Even);
    if enabled {
        strut.set_font_families(&[s.font_family.as_deref().unwrap_or("")]);
    }
    strut.set_leading(s.leading.map(|v| v as f32).unwrap_or(-1.0));
    strut.set_force_strut_height(s.force_strut_height);
    strut.set_strut_enabled(enabled);
    skia.set_strut_style(strut);

    skia.set_text_align(match spec.align {
        TextAlign::Left => skt::TextAlign::Left,
        TextAlign::Right => skt::TextAlign::Right,
        TextAlign::Center => skt::TextAlign::Center,
        TextAlign::Justify => skt::TextAlign::Justify,
        TextAlign::Start => skt::TextAlign::Start,
        TextAlign::End => skt::TextAlign::End,
    });
    skia.set_text_direction(skt::TextDirection::LTR);
    skia.set_max_lines(spec.max_lines.map(|n| n as usize));
    if let Some(e) = &spec.ellipsis {
        skia.set_ellipsis(e);
    }
    let hb = spec.height_behavior;
    skia.set_text_height_behavior(match (hb.apply_height_to_first_ascent, hb.apply_height_to_last_descent) {
        (true, true) => skt::TextHeightBehavior::All,
        (false, true) => skt::TextHeightBehavior::DisableFirstAscent,
        (true, false) => skt::TextHeightBehavior::DisableLastDescent,
        (false, false) => skt::TextHeightBehavior::DisableAll,
    });

    if settings.hinting_off {
        skia.turn_hinting_off();
    }
    skia.set_replace_tab_characters(settings.replace_tab_characters);
    skia.set_apply_rounding_hack(settings.apply_rounding_hack);
    skia
}

fn placeholder_style(p: &Placeholder) -> PlaceholderStyle {
    PlaceholderStyle::new(
        p.width as f32,
        p.height as f32,
        match p.alignment {
            PlaceholderAlignment::Baseline => skt::PlaceholderAlignment::Baseline,
            PlaceholderAlignment::AboveBaseline => skt::PlaceholderAlignment::AboveBaseline,
            PlaceholderAlignment::BelowBaseline => skt::PlaceholderAlignment::BelowBaseline,
            PlaceholderAlignment::Top => skt::PlaceholderAlignment::Top,
            PlaceholderAlignment::Bottom => skt::PlaceholderAlignment::Bottom,
            PlaceholderAlignment::Middle => skt::PlaceholderAlignment::Middle,
        },
        match p.baseline {
            TextBaseline::Alphabetic => skt::TextBaseline::Alphabetic,
            TextBaseline::Ideographic => skt::TextBaseline::Ideographic,
        },
        p.baseline_offset.unwrap_or(p.height) as f32,
    )
}

fn build(spec: &ParagraphSpec, settings: &FlutterSettings, collection: &FontCollection, tails: &[Vec<String>]) -> skt::Paragraph {
    let p = TxtParagraph::from_spec(spec);
    let mut b = ParagraphBuilder::new(&paragraph_style(spec, &p, settings), collection.clone());
    let mut placeholders: Vec<&Placeholder> = spec.placeholders.iter().collect();
    placeholders.sort_by_key(|ph| ph.index);
    let mut next = placeholders.into_iter().peekable();
    let mut at = 0usize;
    for (i, span) in spec.spans.iter().enumerate() {
        b.push_style(&text_style(span, &p, spec.text_scale, tails.get(i).map(Vec::as_slice).unwrap_or(&[])));
        let mut run = String::new();
        for ch in span.text.chars() {
            while next.peek().is_some_and(|ph| ph.index <= at) {
                if !run.is_empty() {
                    b.add_text(&run);
                    run.clear();
                }
                b.add_placeholder(&placeholder_style(next.next().unwrap()));
            }
            run.push(ch);
            at += 1;
        }
        if !run.is_empty() {
            b.add_text(&run);
        }
        b.pop();
    }
    for ph in next {
        b.add_placeholder(&placeholder_style(ph));
    }
    b.build()
}

struct Inner {
    para: skt::Paragraph,
    laid_out: Option<u32>,
    text: Arc<str>,
}

impl Inner {
    fn ensure_layout(&mut self, width: f32) {
        if self.laid_out != Some(width.to_bits()) {
            self.para.layout(width);
            self.laid_out = Some(width.to_bits());
        }
    }
}

pub struct SkiaShaped {
    inner: Arc<RefCell<Inner>>,
    utf16_len: usize,
    paint_margin: f64,
    layouts: RefCell<HashMap<u32, Arc<SkiaLines>>>,
}

impl SkiaShaped {
    fn new(para: skt::Paragraph, spec: &ParagraphSpec) -> Self {
        let mut size: f64 = if spec.spans.is_empty() { DEFAULT_FONT_SIZE } else { 0.0 };
        let mut shadow: f64 = 0.0;
        for s in &spec.spans {
            size = size.max(s.font_size);
            for sh in &s.shadows {
                shadow = shadow.max(sh.dx.abs().max(sh.dy.abs()) + 3.0 * radius_to_sigma(sh.blur_radius));
            }
        }
        let paint_margin = (size * spec.text_scale * 0.5 + shadow).ceil();
        Self {
            inner: Arc::new(RefCell::new(Inner { para, laid_out: None, text: spec.text().into() })),
            utf16_len: spec.text().encode_utf16().count() + spec.placeholders.len(),
            paint_margin,
            layouts: RefCell::new(HashMap::new()),
        }
    }

    pub fn layout_lines(&self, width: f64) -> Arc<SkiaLines> {
        let w = width as f32;
        if let Some(l) = self.layouts.borrow().get(&w.to_bits()) {
            return l.clone();
        }
        let lines = Arc::new(SkiaLines::new(self.inner.clone(), w, self.utf16_len, self.paint_margin));
        let mut layouts = self.layouts.borrow_mut();
        if layouts.len() >= LAYOUT_CACHE_LIMIT {
            layouts.clear();
        }
        layouts.insert(w.to_bits(), lines.clone());
        lines
    }
}

impl ShapedText for SkiaShaped {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn layout(&self, width: f64) -> Arc<dyn TextLines> {
        self.layout_lines(width)
    }

    fn min_intrinsic_width(&self) -> f64 {
        self.layout_lines(f64::INFINITY).min_intrinsic_width
    }

    fn max_intrinsic_width(&self) -> f64 {
        self.layout_lines(f64::INFINITY).max_intrinsic_width
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextBox {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    pub rtl: bool,
}

pub struct SkiaLines {
    inner: Arc<RefCell<Inner>>,
    width: f32,
    height: f64,
    longest_line: f64,
    pub min_intrinsic_width: f64,
    pub max_intrinsic_width: f64,
    alphabetic_baseline: f64,
    ideographic_baseline: f64,
    did_exceed_max_lines: bool,
    lines: Vec<LineMetrics>,
    line_ranges: Vec<(usize, usize)>,
    placeholders: Vec<Rect>,
    paint_margin: f64,
    rasters: RefCell<HashMap<u64, Option<Arc<TextRaster>>>>,
}

fn text_box(b: &skt::TextBox) -> TextBox {
    TextBox {
        left: b.rect.left as f64,
        top: b.rect.top as f64,
        right: b.rect.right as f64,
        bottom: b.rect.bottom as f64,
        rtl: b.direct == skt::TextDirection::RTL,
    }
}

impl SkiaLines {
    fn new(inner: Arc<RefCell<Inner>>, width: f32, n16: usize, paint_margin: f64) -> Self {
        let mut g = inner.borrow_mut();
        g.ensure_layout(width);
        let p = &g.para;
        let metrics = p.get_line_metrics();
        let mut starts = vec![usize::MAX; metrics.len()];
        for i in 0..n16 {
            if let Some(n) = p.get_line_number_at_utf16_offset(i) {
                if n < starts.len() && starts[n] == usize::MAX {
                    starts[n] = i;
                }
            }
        }
        let mut prev = 0;
        for s in starts.iter_mut() {
            if *s == usize::MAX { *s = prev; } else { prev = *s; }
        }
        let line_ranges = (0..starts.len()).map(|i| (starts[i], starts.get(i + 1).copied().unwrap_or(n16))).collect();
        let lines = metrics
            .iter()
            .map(|m| LineMetrics {
                hard_break: m.hard_break,
                ascent: m.ascent,
                descent: m.descent,
                unscaled_ascent: m.unscaled_ascent,
                height: (m.ascent + m.descent).round(),
                width: m.width,
                left: m.left,
                baseline: m.baseline,
                line_number: m.line_number,
            })
            .collect();
        let placeholders = p
            .get_rects_for_placeholders()
            .iter()
            .map(|b| {
                let r = b.rect;
                Rect::new(r.left as f64, r.top as f64, (r.right - r.left) as f64, (r.bottom - r.top) as f64)
            })
            .collect();
        let s = Self {
            inner: inner.clone(),
            width,
            height: p.height() as f64,
            longest_line: p.longest_line() as f64,
            min_intrinsic_width: p.min_intrinsic_width() as f64,
            max_intrinsic_width: p.max_intrinsic_width() as f64,
            alphabetic_baseline: p.alphabetic_baseline() as f64,
            ideographic_baseline: p.ideographic_baseline() as f64,
            did_exceed_max_lines: p.did_exceed_max_lines(),
            lines,
            line_ranges,
            placeholders,
            paint_margin,
            rasters: RefCell::new(HashMap::new()),
        };
        drop(g);
        s
    }

    pub fn line_ranges_utf16(&self) -> &[(usize, usize)] {
        &self.line_ranges
    }

    pub fn boxes_for_range(&self, start_utf16: usize, end_utf16: usize) -> Vec<TextBox> {
        let mut g = self.inner.borrow_mut();
        g.ensure_layout(self.width);
        g.para.get_rects_for_range(start_utf16..end_utf16, RectHeightStyle::Tight, RectWidthStyle::Tight).iter().map(text_box).collect()
    }

    pub fn paint_on(&self, canvas: &skia_safe::Canvas, x: f64, y: f64) {
        let mut g = self.inner.borrow_mut();
        g.ensure_layout(self.width);
        g.para.paint(canvas, (x as f32, y as f32));
    }

    pub fn paint_bounds(&self) -> Option<[f64; 4]> {
        if self.lines.is_empty() {
            return None;
        }
        let mut x0: f64 = 0.0;
        let mut x1: f64 = if self.width.is_finite() { self.width as f64 } else { 0.0 };
        for l in &self.lines {
            if !l.left.is_finite() {
                return None;
            }
            x0 = x0.min(l.left);
            x1 = x1.max(l.left + l.width);
        }
        let m = self.paint_margin;
        Some([x0 - m, -m, x1 - x0 + 2.0 * m, self.height + 2.0 * m])
    }

    pub fn raster(&self, scale: f64) -> Option<Arc<TextRaster>> {
        let key = scale.to_bits();
        if let Some(r) = self.rasters.borrow().get(&key) {
            return r.clone();
        }
        let r = self.render(scale).map(Arc::new);
        self.rasters.borrow_mut().insert(key, r.clone());
        r
    }

    fn render(&self, scale: f64) -> Option<TextRaster> {
        if !(scale > 0.0) || self.lines.is_empty() {
            return None;
        }
        let mut x0: f64 = 0.0;
        let mut x1: f64 = if self.width.is_finite() { self.width as f64 } else { 0.0 };
        for l in &self.lines {
            if !l.left.is_finite() {
                return None;
            }
            x0 = x0.min(l.left);
            x1 = x1.max(l.left + l.width);
        }
        let m = self.paint_margin;
        let origin = (x0 - m, -m);
        let w = ((x1 - x0 + 2.0 * m) * scale).ceil().max(1.0) as usize;
        let h = ((self.height + 2.0 * m) * scale).ceil().max(1.0) as usize;
        if w.saturating_mul(h) > RASTER_LIMIT {
            return None;
        }
        let info = ImageInfo::new((w as i32, h as i32), ColorType::RGBA8888, AlphaType::Premul, None);
        let mut surface = skia_safe::surfaces::raster(&info, None, None)?;
        {
            let mut g = self.inner.borrow_mut();
            g.ensure_layout(self.width);
            let canvas = surface.canvas();
            canvas.clear(Color::TRANSPARENT);
            canvas.scale((scale as f32, scale as f32));
            canvas.translate((-origin.0 as f32, -origin.1 as f32));
            g.para.paint(canvas, (0.0, 0.0));
        }
        let mut rgba = vec![0u8; w * h * 4];
        if !surface.read_pixels(&info, &mut rgba, w * 4, (0, 0)) {
            return None;
        }
        Some(TextRaster { width: w, height: h, scale, origin, rgba_premultiplied: rgba })
    }
}

impl SkiaLines {
    pub fn text(&self) -> Arc<str> {
        self.inner.borrow().text.clone()
    }
}

impl TextLines for SkiaLines {
    fn width(&self) -> f64 { self.width as f64 }
    fn height(&self) -> f64 { self.height }
    fn longest_line(&self) -> f64 { self.longest_line }
    fn max_intrinsic_line_extent(&self) -> f64 { self.max_intrinsic_width }
    fn alphabetic_baseline(&self) -> f64 { self.alphabetic_baseline }
    fn ideographic_baseline(&self) -> f64 { self.ideographic_baseline }
    fn did_exceed_max_lines(&self) -> bool { self.did_exceed_max_lines }
    fn lines(&self) -> &[LineMetrics] { &self.lines }
    fn placeholder_boxes(&self) -> &[Rect] { &self.placeholders }
    fn as_any(&self) -> &dyn Any { self }
}
