//! The canvas's text engine: SkParagraph (`crate::render::text_engine::skia`, decision 3 of 17/11) with the app's fonts.
//! A span names its family as the theme does (`Inter`); like `GoogleFonts.inter(fontWeight:)` in the app, the
//! closest variant is loaded and the span becomes `Inter_600` with `Inter` as fallback. A font not on disk yet never
//! blocks a frame: it is downloaded in the background and the span keeps its plain family meanwhile (the platform's
//! fallback font draws it); when the file lands (`fonts::generation` changes) the families are resolved again, which
//! registers the font and empties the shaped paragraphs (`SkiaTextEngine::fonts_changed`), so the next frame lays the
//! text out again with it. Painting rasterizes each laid-out paragraph at the screen's scale into an egui texture
//! (`paint`).

use super::{ParagraphSpec, ShapedText, TextEngine, TextLines};
use crate::render::text_engine::fonts::{self, FontStore};
use crate::render::text_engine::skia::{EngineConfig, GoogleFont, SkiaLines, SkiaTextEngine};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

pub struct AppTextEngine {
    skia: SkiaTextEngine,
    store: FontStore,
    /// (family, weight, italic) → the family and fallback google_fonts registers, or none (outside its table).
    families: RefCell<HashMap<(String, u16, bool), Option<(String, Vec<String>)>>>,
    /// The `fonts::generation` the families were resolved at.
    generation: Cell<u64>,
    /// `FlutterTest` is registered (`set_test_fonts`).
    #[cfg_attr(not(test), allow(dead_code))]
    test_font_registered: Cell<bool>,
    /// The `fonts::generation` the emoji family was settled at (`settle_emoji`); `u64::MAX`: not yet.
    emoji_generation: Cell<u64>,
    /// The T6 bench's emoji family (`fonts::TWEMOJI_COLR`, registered on the first emoji: `set_test_fonts`).
    test_emoji: RefCell<Option<String>>,
}

thread_local! {
    static ENGINE: Rc<AppTextEngine> = Rc::new(AppTextEngine {
        skia: SkiaTextEngine::new(EngineConfig::default()),
        store: FontStore::default(),
        families: RefCell::new(HashMap::new()),
        generation: Cell::new(0),
        test_font_registered: Cell::new(false),
        emoji_generation: Cell::new(u64::MAX),
        test_emoji: RefCell::new(None),
    });
}

/// The family the pinned emoji fonts are registered under (`fonts::NOTO_COLOR_EMOJI`, `fonts::TWEMOJI_COLR`).
const PINNED_EMOJI_FAMILY: &str = "FullApp Emoji";

/// The engine of this thread (it caches shaped paragraphs and fonts; SkParagraph objects stay on their thread).
pub fn engine() -> Rc<AppTextEngine> {
    ENGINE.with(|e| e.clone())
}

impl AppTextEngine {
    fn family(&self, family: &str, weight: u16, italic: bool) -> Option<(String, Vec<String>)> {
        let generation = fonts::generation();
        if self.generation.get() != generation {
            // A download landed: what fell back may now have its font.
            self.families.borrow_mut().clear();
            self.generation.set(generation);
        }
        let key = (family.to_string(), weight, italic);
        if let Some(v) = self.families.borrow().get(&key) {
            return v.clone();
        }
        let v = match self.skia.google_font(&self.store, family, weight, italic, fonts::blocking()) {
            GoogleFont::Ready(first, fallback) => Some((first, fallback)),
            GoogleFont::Pending | GoogleFont::Missing(_) => None,
        };
        self.families.borrow_mut().insert(key, v.clone());
        v
    }

    /// The emoji family, settled when the first paragraph with emoji comes (and again when a download lands): the
    /// platform's (`EngineConfig::emoji`: Apple Color Emoji on macOS, Noto Color Emoji elsewhere) when the system has
    /// it, else Noto Color Emoji 2.047 (`fonts::NOTO_COLOR_EMOJI`), downloaded once and checked against its length and
    /// SHA-256 like the app's Google fonts (in the background: the system fallback draws meanwhile). Nothing when it
    /// can't be had: the system fallback stays.
    fn settle_emoji(&self) {
        let generation = fonts::generation();
        if self.emoji_generation.get() == generation {
            return;
        }
        self.emoji_generation.set(generation);
        let Some(platform) = self.skia.config().emoji.clone().filter(|_| self.skia.config().fallback) else { return };
        if self.skia.has_family(&platform) {
            self.skia.set_emoji_family(Some(platform));
            return;
        }
        if let GoogleFont::Ready(family, _) = self.skia.pinned_font(&self.store, PINNED_EMOJI_FAMILY, &fonts::NOTO_COLOR_EMOJI, fonts::blocking()) {
            self.skia.set_emoji_family(Some(family));
        }
    }

    /// The T6 bench's emoji family, registered on first use (`set_test_fonts`).
    #[cfg(test)]
    fn test_emoji(&self) -> Option<String> {
        if self.test_emoji.borrow().is_none() {
            match self.skia.pinned_font(&self.store, PINNED_EMOJI_FAMILY, &fonts::TWEMOJI_COLR, true) {
                GoogleFont::Ready(family, _) => *self.test_emoji.borrow_mut() = Some(family),
                other => panic!("the T6 bench's emoji font (fonts::TWEMOJI_COLR): {other:?}"),
            }
        }
        self.test_emoji.borrow().clone()
    }

    #[cfg(not(test))]
    fn test_emoji(&self) -> Option<String> {
        None
    }
}

thread_local! {
    /// The T6 bench (`canvas_t6`): the fonts `flutter test` has (`set_test_fonts`).
    static TEST_FONTS: Cell<bool> = const { Cell::new(false) };
    /// The other families the bench's app has (the page bench copies a project's Google families into its
    /// test_fonts/: VocoStar's Rubik), kept by the canvas as the app keeps them (`set_test_families`).
    static TEST_EXTRA: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The families besides Inter and Inter Tight that the bench's app loads (`pages_bench::bench_families`): drawn with
/// their own files, not `FlutterTest`. Without them the canvas drew VocoStar's Rubik texts in FlutterTest, twice as
/// wide as the app's (« xffg » 129 dp against 67).
#[cfg(test)]
pub fn set_test_families(families: Vec<String>) {
    TEST_EXTRA.with(|t| *t.borrow_mut() = families);
}

/// The families the T6 bench's Flutter test loads (google_fonts from `golden/canvas/test_font/`).
const TEST_FAMILIES: [&str; 2] = ["Inter", "Inter Tight"];

/// The T6 bench draws text as `flutter test` does: a family the test doesn't load (Roboto, the Material default; a
/// platform font) is `FlutterTest`, the test font every unknown family resolves to (`txt::TestFontManager`), embedded
/// in the engine (`runtime/test_font_data.cc`, copied to `golden/canvas/FlutterTest.ttf`); no system fallback
/// (`FontCollection::DisableFontFallback`). The app keeps its fonts.
///
/// Emoji: `flutter test` has no fallback, so the bench's test (golden/canvas/test/canvas_test.dart) loads one emoji font
/// (`fonts::TWEMOJI_COLR`: COLRv0, drawn in colour by CoreText and FreeType alike) under the test families' fallback
/// names (`Inter`, `InterTight`: the `fontFamilyFallback` of `GoogleFonts.inter()`); the canvas names the same file
/// after those families, for a text with emoji, instead of the platform's emoji font.
#[cfg(test)]
pub fn set_test_fonts(on: bool) {
    TEST_FONTS.with(|t| t.set(on));
    if on {
        let e = engine();
        if !e.test_font_registered.get() {
            e.skia.register_font("FlutterTest", include_bytes!("../../../../../../golden/canvas/FlutterTest.ttf")).expect("the test font");
            e.test_font_registered.set(true);
        }
    }
}

impl TextEngine for AppTextEngine {
    fn shape(&self, spec: &ParagraphSpec) -> Arc<dyn ShapedText> {
        let mut spec = spec.clone();
        let test_fonts = TEST_FONTS.with(|t| t.get());
        if test_fonts {
            // The platform's emoji font stays out of the bench (`set_test_fonts`), settled again after it.
            self.skia.set_emoji_family(None);
            self.emoji_generation.set(u64::MAX);
        } else if spec.spans.iter().any(|s| crate::render::text_engine::skia::has_emoji(&s.text)) {
            self.settle_emoji();
        }
        for span in spec.spans.iter_mut().chain(spec.root.iter_mut()) {
            if test_fonts && !TEST_FAMILIES.contains(&span.font_family.as_str()) && !TEST_EXTRA.with(|t| t.borrow().iter().any(|f| *f == span.font_family)) {
                span.font_family = "FlutterTest".into();
                span.font_family_fallback.clear();
                continue;
            }
            let italic = span.font_style == super::FontStyle::Italic;
            if let Some((family, fallback)) = self.family(&span.font_family, span.font_weight, italic) {
                span.font_family = family;
                span.font_family_fallback = fallback;
            }
            if test_fonts && crate::render::text_engine::skia::has_emoji(&span.text) {
                span.font_family_fallback.extend(self.test_emoji());
            }
        }
        // A strut's family resolves like a span's (EditableText's strut is its style's: SelectableText, Markdown).
        if let Some(strut) = spec.strut.as_mut() {
            if let Some(family) = strut.font_family.as_mut() {
                if test_fonts && !TEST_FAMILIES.contains(&family.as_str()) {
                    *family = "FlutterTest".into();
                } else {
                    let italic = strut.font_style == Some(super::FontStyle::Italic);
                    if let Some((first, _)) = self.family(family, strut.font_weight.unwrap_or(400), italic) {
                        *family = first;
                    }
                }
            }
        }
        self.skia.shape(&spec)
    }
}

struct Cached {
    /// Keeps the paragraph (and so the key's address) alive while its texture is cached.
    _lines: Arc<dyn TextLines>,
    texture: egui::TextureHandle,
    used: u64,
}

thread_local! {
    /// Textures by (context, paragraph, scale).
    static TEXTURES: RefCell<HashMap<(u64, usize, u64), Cached>> = RefCell::new(HashMap::new());
    static NEXT_CONTEXT: std::cell::Cell<u64> = const { std::cell::Cell::new(1) };
}

/// A number for each egui context (textures belong to one).
pub(crate) fn context_token(ctx: &egui::Context) -> u64 {
    let id = egui::Id::new("layout-text-context-token");
    if let Some(t) = ctx.data(|d| d.get_temp::<u64>(id)) {
        return t;
    }
    let t = NEXT_CONTEXT.with(|n| {
        let t = n.get();
        n.set(t + 1);
        t
    });
    ctx.data_mut(|d| d.insert_temp(id, t));
    t
}

/// Draws a laid-out paragraph with its top left at `pos` (screen points) at the zoom `s`. False when the lines
/// are not SkParagraph's.
pub fn paint(lines: &Arc<dyn TextLines>, painter: &egui::Painter, pos: egui::Pos2, s: f32) -> bool {
    let Some(l) = lines.as_any().downcast_ref::<SkiaLines>() else { return false };
    let ctx = painter.ctx();
    let mut scale = (s * ctx.pixels_per_point()) as f64;
    let Some(mut raster) = l.raster(scale) else { return true };
    // A texture can't be larger than the GPU allows (egui panics): a paragraph that big on the screen (a long line
    // at a high zoom) is drawn at the largest scale that fits, stretched.
    let max_side = ctx.input(|i| i.max_texture_side).max(1);
    if raster.width.max(raster.height) > max_side {
        scale *= (max_side - 1) as f64 / raster.width.max(raster.height) as f64;
        match l.raster(scale) {
            Some(r) if r.width.max(r.height) <= max_side => raster = r,
            _ => return true,
        }
    }
    let token = context_token(ctx);
    let pass = ctx.cumulative_pass_nr();
    let key = (token, Arc::as_ptr(lines) as *const () as usize, scale.to_bits());
    let texture = TEXTURES.with(|t| {
        let mut t = t.borrow_mut();
        if let Some(c) = t.get_mut(&key) {
            c.used = pass;
            return c.texture.clone();
        }
        // Forget the textures of this context not drawn for a while.
        t.retain(|k, c| k.0 != token || c.used + 120 >= pass);
        let image = egui::ColorImage::from_rgba_premultiplied([raster.width, raster.height], &raster.rgba_premultiplied);
        let texture = ctx.load_texture(format!("text-{}-{}", key.1, key.2), image, egui::TextureOptions::LINEAR);
        t.insert(key, Cached { _lines: lines.clone(), texture: texture.clone(), used: pass });
        texture
    });
    let min = pos + egui::vec2(raster.origin.0 as f32 * s, raster.origin.1 as f32 * s);
    let size = egui::vec2(raster.width as f32, raster.height as f32) / scale as f32 * s;
    painter.image(texture.id(), egui::Rect::from_min_size(min, size), egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
    true
}
