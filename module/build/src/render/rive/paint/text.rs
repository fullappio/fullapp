//! Rive text as rive 0.13.20 lays it out and draws it: the shaping of rive_common's native library (rive_text.cpp,
//! rive-cpp's font_hb.cpp, line_breaker.cpp and `Font::shapeText`) ported over HarfBuzz — the HarfBuzz Skia links,
//! called the way font_hb.cpp calls it (a face at scale 2048, `hb_ot_font_set_funcs`, `hb_shape` of each run with its
//! script and direction, the glyph outlines by `hb_font_draw_glyph`) — and rive's Text component (text.dart: the
//! styled runs, the lines, overflow, ellipsis, fit, vertical alignment, origin) drawn by its styles' fills and
//! strokes.
//!
//! Text is passed as UTF-16 code units (`text.codeUnits`), as the Dart side does. Bidirectional levels follow the
//! Unicode algorithm for the strong, number and neutral classes of the common scripts (SheenBidi there); explicit
//! embeddings and isolates aren't read. No fallback font is set (`setFallbackFonts` is never called by the runtime).

use super::*;
use std::os::raw::c_void;

#[allow(non_camel_case_types)]
mod hb {
    use std::os::raw::{c_char, c_uint, c_void};
    pub type hb_tag_t = u32;
    #[repr(C)]
    pub struct hb_font_extents_t {
        pub ascender: i32,
        pub descender: i32,
        pub line_gap: i32,
        pub reserved: [i32; 9],
    }
    #[repr(C)]
    pub struct hb_glyph_info_t {
        pub codepoint: u32,
        pub mask: u32,
        pub cluster: u32,
        pub var1: u32,
        pub var2: u32,
    }
    #[repr(C)]
    pub struct hb_glyph_position_t {
        pub x_advance: i32,
        pub y_advance: i32,
        pub x_offset: i32,
        pub y_offset: i32,
        pub var: u32,
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct hb_feature_t {
        pub tag: hb_tag_t,
        pub value: u32,
        pub start: c_uint,
        pub end: c_uint,
    }
    #[repr(C)]
    pub struct hb_ot_var_axis_info_t {
        pub axis_index: c_uint,
        pub tag: hb_tag_t,
        pub name_id: c_uint,
        pub flags: u32,
        pub min_value: f32,
        pub default_value: f32,
        pub max_value: f32,
        pub reserved: c_uint,
    }
    #[repr(C)]
    pub struct hb_variation_t {
        pub tag: hb_tag_t,
        pub value: f32,
    }
    pub type MoveTo = extern "C" fn(*mut c_void, *mut c_void, *mut c_void, f32, f32, *mut c_void);
    pub type QuadTo = extern "C" fn(*mut c_void, *mut c_void, *mut c_void, f32, f32, f32, f32, *mut c_void);
    pub type CubicTo = extern "C" fn(*mut c_void, *mut c_void, *mut c_void, f32, f32, f32, f32, f32, f32, *mut c_void);
    pub type Close = extern "C" fn(*mut c_void, *mut c_void, *mut c_void, *mut c_void);
    extern "C" {
        pub fn hb_blob_create_or_fail(data: *const c_char, length: c_uint, mode: u32, user_data: *mut c_void, destroy: *mut c_void) -> *mut c_void;
        pub fn hb_blob_destroy(blob: *mut c_void);
        pub fn hb_face_create(blob: *mut c_void, index: c_uint) -> *mut c_void;
        pub fn hb_face_destroy(face: *mut c_void);
        pub fn hb_font_create(face: *mut c_void) -> *mut c_void;
        pub fn hb_font_create_sub_font(parent: *mut c_void) -> *mut c_void;
        pub fn hb_font_destroy(font: *mut c_void);
        pub fn hb_ot_font_set_funcs(font: *mut c_void);
        pub fn hb_font_set_scale(font: *mut c_void, x: i32, y: i32);
        pub fn hb_font_get_h_extents(font: *mut c_void, extents: *mut hb_font_extents_t) -> i32;
        pub fn hb_font_set_variations(font: *mut c_void, variations: *const hb_variation_t, len: c_uint);
        pub fn hb_font_get_face(font: *mut c_void) -> *mut c_void;
        pub fn hb_ot_var_get_axis_count(face: *mut c_void) -> c_uint;
        pub fn hb_ot_var_get_axis_infos(face: *mut c_void, start: c_uint, count: *mut c_uint, infos: *mut hb_ot_var_axis_info_t) -> c_uint;
        pub fn hb_draw_funcs_create() -> *mut c_void;
        pub fn hb_draw_funcs_set_move_to_func(f: *mut c_void, func: MoveTo, user_data: *mut c_void, destroy: *mut c_void);
        pub fn hb_draw_funcs_set_line_to_func(f: *mut c_void, func: MoveTo, user_data: *mut c_void, destroy: *mut c_void);
        pub fn hb_draw_funcs_set_quadratic_to_func(f: *mut c_void, func: QuadTo, user_data: *mut c_void, destroy: *mut c_void);
        pub fn hb_draw_funcs_set_cubic_to_func(f: *mut c_void, func: CubicTo, user_data: *mut c_void, destroy: *mut c_void);
        pub fn hb_draw_funcs_set_close_path_func(f: *mut c_void, func: Close, user_data: *mut c_void, destroy: *mut c_void);
        pub fn hb_draw_funcs_make_immutable(f: *mut c_void);
        pub fn hb_font_draw_glyph(font: *mut c_void, glyph: u32, dfuncs: *mut c_void, draw_data: *mut c_void);
        pub fn hb_buffer_create() -> *mut c_void;
        pub fn hb_buffer_destroy(buf: *mut c_void);
        pub fn hb_buffer_add_utf32(buf: *mut c_void, text: *const u32, len: i32, offset: c_uint, item_length: i32);
        pub fn hb_buffer_set_direction(buf: *mut c_void, dir: u32);
        pub fn hb_buffer_set_script(buf: *mut c_void, script: u32);
        pub fn hb_buffer_set_language(buf: *mut c_void, language: *const c_void);
        pub fn hb_language_get_default() -> *const c_void;
        pub fn hb_shape(font: *mut c_void, buf: *mut c_void, features: *const hb_feature_t, n: c_uint);
        pub fn hb_buffer_get_glyph_infos(buf: *mut c_void, len: *mut c_uint) -> *const hb_glyph_info_t;
        pub fn hb_buffer_get_glyph_positions(buf: *mut c_void, len: *mut c_uint) -> *const hb_glyph_position_t;
        pub fn hb_unicode_funcs_get_default() -> *mut c_void;
        pub fn hb_unicode_script(ufuncs: *mut c_void, cp: u32) -> u32;
        pub fn hb_unicode_general_category(ufuncs: *mut c_void, cp: u32) -> u32;
    }
}

const STD_SCALE: i32 = 2048;
const INV_SCALE: f32 = 1.0 / STD_SCALE as f32;
const fn tag(s: &[u8; 4]) -> u32 {
    (s[0] as u32) << 24 | (s[1] as u32) << 16 | (s[2] as u32) << 8 | s[3] as u32
}
const SCRIPT_COMMON: u32 = tag(b"Zyyy");
const SCRIPT_INHERITED: u32 = tag(b"Zinh");
const NON_SPACING_MARK: u32 = 12;

/// A font (`HBFont`): its HarfBuzz font at scale 2048, line metrics in em, the features shaped with, its glyph paths.
pub struct HbFont {
    font: *mut c_void,
    draw: *mut c_void,
    pub(super) ascent: f32,
    pub(super) descent: f32,
    features: Vec<hb::hb_feature_t>,
    axis_values: Vec<(u32, f32)>,
    feature_values: Vec<(u32, u32)>,
    paths: Mutex<HashMap<u16, Path>>,
}

// HarfBuzz fonts are immutable once made: shaping and drawing read them from any thread.
unsafe impl Send for HbFont {}
unsafe impl Sync for HbFont {}

impl Drop for HbFont {
    fn drop(&mut self) {
        unsafe {
            hb::hb_font_destroy(self.font);
        }
    }
}

struct Draw(PathBuilder);

extern "C" fn move_to(_: *mut c_void, d: *mut c_void, _: *mut c_void, x: f32, y: f32, _: *mut c_void) {
    let b = unsafe { &mut *(d as *mut Draw) };
    b.0.move_to((x * INV_SCALE, -y * INV_SCALE));
}
extern "C" fn line_to(_: *mut c_void, d: *mut c_void, _: *mut c_void, x: f32, y: f32, _: *mut c_void) {
    let b = unsafe { &mut *(d as *mut Draw) };
    b.0.line_to((x * INV_SCALE, -y * INV_SCALE));
}
extern "C" fn quad_to(_: *mut c_void, d: *mut c_void, _: *mut c_void, x1: f32, y1: f32, x2: f32, y2: f32, _: *mut c_void) {
    let b = unsafe { &mut *(d as *mut Draw) };
    b.0.quad_to((x1 * INV_SCALE, -y1 * INV_SCALE), (x2 * INV_SCALE, -y2 * INV_SCALE));
}
extern "C" fn cubic_to(_: *mut c_void, d: *mut c_void, _: *mut c_void, x1: f32, y1: f32, x2: f32, y2: f32, x3: f32, y3: f32, _: *mut c_void) {
    let b = unsafe { &mut *(d as *mut Draw) };
    b.0.cubic_to((x1 * INV_SCALE, -y1 * INV_SCALE), (x2 * INV_SCALE, -y2 * INV_SCALE), (x3 * INV_SCALE, -y3 * INV_SCALE));
}
extern "C" fn close(_: *mut c_void, d: *mut c_void, _: *mut c_void, _: *mut c_void) {
    let b = unsafe { &mut *(d as *mut Draw) };
    b.0.close();
}

/// The draw functions (made once, immutable).
fn draw_funcs() -> *mut c_void {
    static FUNCS: OnceLock<usize> = OnceLock::new();
    *FUNCS.get_or_init(|| unsafe {
        let f = hb::hb_draw_funcs_create();
        let null = std::ptr::null_mut();
        hb::hb_draw_funcs_set_move_to_func(f, move_to, null, null);
        hb::hb_draw_funcs_set_line_to_func(f, line_to, null, null);
        hb::hb_draw_funcs_set_quadratic_to_func(f, quad_to, null, null);
        hb::hb_draw_funcs_set_cubic_to_func(f, cubic_to, null, null);
        hb::hb_draw_funcs_set_close_path_func(f, close, null, null);
        hb::hb_draw_funcs_make_immutable(f);
        f as usize
    }) as *mut c_void
}

impl HbFont {
    fn wrap(font: *mut c_void, axis_values: Vec<(u32, f32)>, feature_values: Vec<(u32, u32)>, features: Vec<hb::hb_feature_t>) -> Arc<HbFont> {
        // make_lmx.
        let mut e = hb::hb_font_extents_t { ascender: 0, descender: 0, line_gap: 0, reserved: [0; 9] };
        unsafe {
            hb::hb_ot_font_set_funcs(font);
            hb::hb_font_set_scale(font, STD_SCALE, STD_SCALE);
            hb::hb_font_get_h_extents(font, &mut e);
        }
        Arc::new(HbFont {
            font,
            draw: draw_funcs(),
            ascent: -(e.ascender as f32) * INV_SCALE,
            descent: -(e.descender as f32) * INV_SCALE,
            features,
            axis_values,
            feature_values,
            paths: Mutex::new(HashMap::new()),
        })
    }

    /// `HBFont::Decode`.
    pub(super) fn decode(bytes: &[u8]) -> Option<Arc<HbFont>> {
        unsafe {
            // HB_MEMORY_MODE_DUPLICATE.
            let blob = hb::hb_blob_create_or_fail(bytes.as_ptr() as *const _, bytes.len() as u32, 0, std::ptr::null_mut(), std::ptr::null_mut());
            if blob.is_null() {
                return None;
            }
            let face = hb::hb_face_create(blob, 0);
            hb::hb_blob_destroy(blob);
            if face.is_null() {
                return None;
            }
            let font = hb::hb_font_create(face);
            hb::hb_face_destroy(face);
            if font.is_null() {
                return None;
            }
            Some(Self::wrap(font, vec![], vec![], vec![]))
        }
    }

    /// `HBFont::withOptions`: a sub font with these axis values and features over its own.
    pub(super) fn with_options(&self, coords: &[(u32, f32)], features: &[(u32, u32)]) -> Arc<HbFont> {
        let mut axis = self.axis_values.clone();
        for &(t, v) in coords {
            match axis.iter_mut().find(|a| a.0 == t) {
                Some(a) => a.1 = v,
                None => axis.push((t, v)),
            }
        }
        let vars: Vec<hb::hb_variation_t> = axis.iter().map(|&(tag, value)| hb::hb_variation_t { tag, value }).collect();
        let mut fv = self.feature_values.clone();
        for &(t, v) in features {
            match fv.iter_mut().find(|a| a.0 == t) {
                Some(a) => a.1 = v,
                None => fv.push((t, v)),
            }
        }
        let feats = fv.iter().map(|&(tag, value)| hb::hb_feature_t { tag, value, start: 0, end: u32::MAX }).collect();
        unsafe {
            let font = hb::hb_font_create_sub_font(self.font);
            hb::hb_font_set_variations(font, vars.as_ptr(), vars.len() as u32);
            Self::wrap(font, axis, fv, feats)
        }
    }

    /// `getAxisValue`: the value set, else the face's default for the axis, else 0.
    pub(super) fn axis_value(&self, axis: u32) -> f32 {
        if let Some(v) = self.axis_values.iter().find(|a| a.0 == axis) {
            return v.1;
        }
        unsafe {
            let face = hb::hb_font_get_face(self.font);
            let count = hb::hb_ot_var_get_axis_count(face);
            for i in 0..count {
                let mut n = 1u32;
                let mut info = hb::hb_ot_var_axis_info_t { axis_index: 0, tag: 0, name_id: 0, flags: 0, min_value: 0.0, default_value: 0.0, max_value: 0.0, reserved: 0 };
                hb::hb_ot_var_get_axis_infos(face, i, &mut n, &mut info);
                if info.tag == axis {
                    return info.default_value;
                }
            }
        }
        0.0
    }

    /// `getPath` as `Font.getUiPath` keeps it: the outline in em units, y down.
    pub(super) fn glyph_path(&self, glyph: u16) -> Path {
        if let Some(p) = self.paths.lock().ok().and_then(|p| p.get(&glyph).cloned()) {
            return p;
        }
        let mut d = Draw(PathBuilder::new());
        unsafe {
            hb::hb_font_draw_glyph(self.font, glyph as u32, self.draw, &mut d as *mut Draw as *mut c_void);
        }
        let path = d.0.detach();
        if let Ok(mut p) = self.paths.lock() {
            p.insert(glyph, path.clone());
        }
        path
    }
}

/// A run of styled text to shape (`TextRun`).
#[derive(Clone)]
pub(super) struct TextRun {
    pub(super) font: Arc<HbFont>,
    pub(super) size: f32,
    pub(super) line_height: f32,
    pub(super) letter_spacing: f32,
    pub(super) count: u32,
    pub(super) script: u32,
    pub(super) style: u16,
    pub(super) level: u8,
}

/// `GlyphRun`.
#[derive(Clone)]
pub(super) struct GlyphRun {
    pub(super) font: Arc<HbFont>,
    pub(super) size: f32,
    pub(super) line_height: f32,
    pub(super) letter_spacing: f32,
    pub(super) style: u16,
    pub(super) level: u8,
    pub(super) glyphs: Vec<u16>,
    pub(super) text_indices: Vec<u32>,
    pub(super) advances: Vec<f32>,
    pub(super) xpos: Vec<f32>,
    pub(super) offsets: Vec<(f32, f32)>,
    breaks: Vec<u32>,
}

impl GlyphRun {
    pub(super) fn rtl(&self) -> bool {
        self.level & 1 != 0
    }
}

pub(super) struct Paragraph {
    pub(super) runs: Vec<GlyphRun>,
    pub(super) level: u8,
}

#[derive(Clone, Copy, Default, Debug)]
pub(super) struct GlyphLine {
    pub(super) start_run: u32,
    pub(super) start_index: u32,
    pub(super) end_run: u32,
    pub(super) end_index: u32,
    pub(super) start_x: f32,
    pub(super) top: f32,
    pub(super) baseline: f32,
    pub(super) bottom: f32,
}

impl GlyphLine {
    fn at(run: u32, index: u32) -> Self {
        GlyphLine { start_run: run, start_index: index, end_run: run, end_index: index, ..Default::default() }
    }
    fn empty(&self) -> bool {
        self.start_run == self.end_run && self.start_index == self.end_index
    }
    /// `GlyphLine.width(paragraph)`.
    pub(super) fn width(&self, p: &Paragraph) -> f64 {
        (p.runs[self.end_run as usize].xpos[self.end_index as usize] - p.runs[self.start_run as usize].xpos[self.start_index as usize]
            - p.runs[self.end_run as usize].letter_spacing) as f64
    }
}

/// `shape_run`.
fn shape_run(text: &[u32], tr: &TextRun, offset: u32) -> GlyphRun {
    unsafe {
        let buf = hb::hb_buffer_create();
        hb::hb_buffer_add_utf32(buf, text.as_ptr(), tr.count as i32, 0, tr.count as i32);
        hb::hb_buffer_set_direction(buf, if tr.level & 1 != 0 { 5 } else { 4 });
        hb::hb_buffer_set_script(buf, tr.script);
        hb::hb_buffer_set_language(buf, hb::hb_language_get_default());
        hb::hb_shape(tr.font.font, buf, tr.font.features.as_ptr(), tr.font.features.len() as u32);
        let mut n = 0u32;
        let infos = hb::hb_buffer_get_glyph_infos(buf, &mut n);
        let positions = hb::hb_buffer_get_glyph_positions(buf, &mut n);
        let n = n as usize;
        let infos = if n == 0 { &[][..] } else { std::slice::from_raw_parts(infos, n) };
        let positions = if n == 0 { &[][..] } else { std::slice::from_raw_parts(positions, n) };
        let scale = tr.size / STD_SCALE as f32;
        let mut gr = GlyphRun {
            font: tr.font.clone(),
            size: tr.size,
            line_height: tr.line_height,
            letter_spacing: tr.letter_spacing,
            style: tr.style,
            level: tr.level,
            glyphs: Vec::with_capacity(n),
            text_indices: Vec::with_capacity(n),
            advances: Vec::with_capacity(n),
            xpos: Vec::with_capacity(n + 1),
            offsets: Vec::with_capacity(n),
            breaks: vec![],
        };
        for i in 0..n {
            let index = if tr.level & 1 != 0 { n - 1 - i } else { i };
            gr.glyphs.push(infos[index].codepoint as u16);
            gr.text_indices.push(offset + infos[index].cluster);
            let advance = positions[index].x_advance as f32 * scale + tr.letter_spacing;
            gr.advances.push(advance);
            gr.xpos.push(advance);
            gr.offsets.push((positions[index].x_offset as f32 * scale, -(positions[index].y_offset as f32) * scale));
        }
        gr.xpos.push(0.0);
        hb::hb_buffer_destroy(buf);
        gr
    }
}

/// The bidi class of a code unit, for the classes the levels are resolved from.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Bidi {
    L,
    R,
    AL,
    EN,
    AN,
    ES,
    ET,
    CS,
    NSM,
    B,
    S,
    WS,
    ON,
}

fn bidi_class(c: u32) -> Bidi {
    match c {
        0x0A | 0x0D | 0x1C..=0x1E | 0x85 | 0x2029 => Bidi::B,
        0x09 | 0x0B | 0x1F => Bidi::S,
        0x0C | 0x20 | 0x1680 | 0x2000..=0x200A | 0x2028 | 0x205F | 0x3000 => Bidi::WS,
        0x30..=0x39 | 0xB2 | 0xB3 | 0xB9 | 0x6F0..=0x6F9 | 0x2070..=0x2079 | 0x2080..=0x2089 | 0xFF10..=0xFF19 => Bidi::EN,
        0x2B | 0x2D | 0x207A | 0x207B | 0x208A | 0x208B | 0x2212 | 0xFB29 | 0xFE62 | 0xFE63 | 0xFF0B | 0xFF0D => Bidi::ES,
        0x23..=0x25 | 0xA2..=0xA5 | 0xB0 | 0xB1 | 0x2030..=0x2034 | 0x20A0..=0x20CF | 0x2213 => Bidi::ET,
        0x2C | 0x2E | 0x2F | 0x3A | 0xA0 | 0x60C | 0x202F | 0x2044 | 0xFE50 | 0xFE52 | 0xFE55 | 0xFF0C | 0xFF0E | 0xFF0F | 0xFF1A => Bidi::CS,
        0x660..=0x669 | 0x66B | 0x66C | 0x600..=0x605 | 0x6DD | 0x8E2 => Bidi::AN,
        0x300..=0x36F | 0x483..=0x489 | 0x591..=0x5BD | 0x5BF | 0x5C1 | 0x5C2 | 0x5C4 | 0x5C5 | 0x5C7 | 0x610..=0x61A | 0x64B..=0x65F | 0x670
        | 0x6D6..=0x6DC | 0x6DF..=0x6E4 | 0x6E7 | 0x6E8 | 0x6EA..=0x6ED | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20F0 | 0xFE00..=0xFE0F
        | 0xFE20..=0xFE2F => Bidi::NSM,
        0x590..=0x5FF | 0x7C0..=0x85F | 0xFB1D..=0xFB4F | 0x10800..=0x10FFF => Bidi::R,
        0x600..=0x6FF | 0x700..=0x7BF | 0x860..=0x8FF | 0xFB50..=0xFDFF | 0xFE70..=0xFEFE => Bidi::AL,
        0xFEFF => Bidi::NSM,
        0x21 | 0x22 | 0x26..=0x2A | 0x3B..=0x40 | 0x5B..=0x60 | 0x7B..=0x7E | 0xA1 | 0xA6..=0xA9 | 0xAB | 0xAC | 0xAE | 0xAF | 0xB4 | 0xB6..=0xB8
        | 0xBB..=0xBF | 0xD7 | 0xF7 | 0x2010..=0x2027 | 0x2035..=0x2043 | 0x2045..=0x205E | 0x2100..=0x2BFF | 0x3001..=0x3004 | 0x3008..=0x3020
        | 0xFE30..=0xFE4F | 0xD800..=0xDFFF => Bidi::ON,
        0x00..=0x08 | 0x0E..=0x1B | 0x7F..=0x84 | 0x86..=0x9F | 0xAD | 0x200B..=0x200D | 0x2060..=0x2064 => Bidi::NSM,
        _ => Bidi::L,
    }
}

/// The paragraphs of the text (each ends after its separator) with their base level and each unit's level (UAX #9 for
/// the implicit classes: W1–W7, N1–N2, I1–I2, L1).
fn bidi_paragraphs(text: &[u32]) -> Vec<(usize, usize, u8, Vec<u8>)> {
    let mut out = vec![];
    let mut start = 0;
    while start < text.len() {
        let mut end = start;
        while end < text.len() {
            let c = text[end];
            end += 1;
            if bidi_class(c) == Bidi::B {
                if c == 0x0D && end < text.len() && text[end] == 0x0A {
                    end += 1;
                }
                break;
            }
        }
        let units = &text[start..end];
        let classes: Vec<Bidi> = units.iter().map(|c| bidi_class(*c)).collect();
        let base = classes.iter().find_map(|c| match c {
            Bidi::L => Some(0u8),
            Bidi::R | Bidi::AL => Some(1),
            _ => None,
        });
        let base = base.unwrap_or(0);
        let mut levels = vec![base; units.len()];
        if classes.iter().any(|c| matches!(c, Bidi::R | Bidi::AL | Bidi::AN)) || base == 1 {
            let sor = if base & 1 == 1 { Bidi::R } else { Bidi::L };
            let mut t = classes.clone();
            // W1: NSM takes the previous type.
            let mut prev = sor;
            for c in t.iter_mut() {
                if *c == Bidi::NSM {
                    *c = prev;
                }
                prev = *c;
            }
            // W2: EN after AL is AN. W3: AL is R.
            let mut last_strong = sor;
            for c in t.iter_mut() {
                match *c {
                    Bidi::L | Bidi::R | Bidi::AL => last_strong = *c,
                    Bidi::EN if last_strong == Bidi::AL => *c = Bidi::AN,
                    _ => {}
                }
            }
            for c in t.iter_mut() {
                if *c == Bidi::AL {
                    *c = Bidi::R;
                }
            }
            // W4: a single ES between ENs, a single CS between numbers of the same type.
            for i in 1..t.len().saturating_sub(1) {
                if t[i] == Bidi::ES && t[i - 1] == Bidi::EN && t[i + 1] == Bidi::EN {
                    t[i] = Bidi::EN;
                } else if t[i] == Bidi::CS && t[i - 1] == t[i + 1] && matches!(t[i - 1], Bidi::EN | Bidi::AN) {
                    t[i] = t[i - 1];
                }
            }
            // W5: ETs next to EN are EN.
            for i in 0..t.len() {
                if t[i] == Bidi::EN {
                    let mut j = i;
                    while j > 0 && t[j - 1] == Bidi::ET {
                        t[j - 1] = Bidi::EN;
                        j -= 1;
                    }
                    let mut j = i + 1;
                    while j < t.len() && t[j] == Bidi::ET {
                        t[j] = Bidi::EN;
                        j += 1;
                    }
                }
            }
            // W6: the remaining separators and terminators are ON.
            for c in t.iter_mut() {
                if matches!(*c, Bidi::ES | Bidi::ET | Bidi::CS) {
                    *c = Bidi::ON;
                }
            }
            // W7: EN after L (or sor L) is L.
            let mut last_strong = sor;
            for c in t.iter_mut() {
                match *c {
                    Bidi::L | Bidi::R => last_strong = *c,
                    Bidi::EN if last_strong == Bidi::L => *c = Bidi::L,
                    _ => {}
                }
            }
            // N1, N2: a sequence of neutrals takes the direction around it when both sides agree, else the embedding's.
            let strong = |c: Bidi| match c {
                Bidi::L => Some(Bidi::L),
                Bidi::R | Bidi::EN | Bidi::AN => Some(Bidi::R),
                _ => None,
            };
            let mut i = 0;
            while i < t.len() {
                if strong(t[i]).is_none() {
                    let s = i;
                    while i < t.len() && strong(t[i]).is_none() {
                        i += 1;
                    }
                    let before = if s == 0 { sor } else { strong(t[s - 1]).unwrap_or(sor) };
                    let after = if i == t.len() { sor } else { strong(t[i]).unwrap_or(sor) };
                    let v = if before == after { before } else { sor };
                    for c in &mut t[s..i] {
                        *c = v;
                    }
                } else {
                    i += 1;
                }
            }
            // I1, I2.
            for (l, c) in levels.iter_mut().zip(&t) {
                *l = match (base & 1, c) {
                    (0, Bidi::R) => base + 1,
                    (0, Bidi::AN | Bidi::EN) => base + 2,
                    (1, Bidi::L | Bidi::EN | Bidi::AN) => base + 1,
                    _ => base,
                };
            }
        }
        // L1: separators and the whitespace before them or at the end take the paragraph level.
        let mut trailing = true;
        for i in (0..units.len()).rev() {
            match classes[i] {
                Bidi::B | Bidi::S => {
                    levels[i] = base;
                    trailing = true;
                }
                Bidi::WS if trailing => levels[i] = base,
                _ => trailing = false,
            }
        }
        out.push((start, end - start, base, levels));
        start = end;
    }
    out
}

fn is_white_space(c: u32) -> bool {
    c <= ' ' as u32 || c == 0x2028
}

/// `Font::shapeText` (`onShapeText` then the word breaks).
pub(super) fn shape_text(text: &[u32], truns: &[TextRun]) -> Vec<Paragraph> {
    let mut paragraphs: Vec<Paragraph> = vec![];
    if truns.is_empty() || text.is_empty() {
        return paragraphs;
    }
    let ufuncs = unsafe { hb::hb_unicode_funcs_get_default() };
    let script_of = |c: u32| unsafe { hb::hb_unicode_script(ufuncs, c) };
    let (mut text_index, mut run_index, mut run_text_index, mut unichar_index) = (0usize, 0usize, 0u32, 0usize);
    let mut run_start_text_index;
    for (_, paragraph_length, paragraph_level, levels) in bidi_paragraphs(text) {
        let mut paragraph_text_index = 0usize;
        let mut bidi_runs: Vec<TextRun> = vec![];
        while run_index < truns.len() {
            let tr = &truns[run_index];
            let mut last_level = levels[paragraph_text_index];
            let mut last_script = script_of(text[text_index]);
            bidi_runs.push(TextRun { count: tr.count - run_text_index, script: last_script, level: last_level, ..tr.clone() });
            run_start_text_index = text_index;
            run_text_index += 1;
            text_index += 1;
            paragraph_text_index += 1;
            while run_text_index < tr.count && paragraph_text_index < paragraph_length {
                let point = text[text_index];
                let mut script = if unsafe { hb::hb_unicode_general_category(ufuncs, point) } == NON_SPACING_MARK { SCRIPT_INHERITED } else { script_of(point) };
                if script == SCRIPT_COMMON || script == SCRIPT_INHERITED {
                    script = last_script;
                }
                if levels[paragraph_text_index] != last_level || script != last_script {
                    last_script = script;
                    let back = bidi_runs.last_mut().expect("a run");
                    back.count = (text_index - run_start_text_index) as u32;
                    last_level = levels[paragraph_text_index];
                    let next = TextRun { count: tr.count - run_text_index, script, level: last_level, ..back.clone() };
                    run_start_text_index = text_index;
                    bidi_runs.push(next);
                }
                run_text_index += 1;
                text_index += 1;
                paragraph_text_index += 1;
            }
            if run_text_index == tr.count {
                run_index += 1;
                run_text_index = 0;
            }
            if paragraph_text_index == paragraph_length {
                let back = bidi_runs.last_mut().expect("a run");
                back.count = (text_index - run_start_text_index) as u32;
                break;
            }
        }
        let mut gruns = vec![];
        for tr in &bidi_runs {
            let end = (unichar_index + tr.count as usize).min(text.len());
            let gr = shape_run(&text[unichar_index..end], tr, unichar_index as u32);
            unichar_index += tr.count as usize;
            if !gr.glyphs.is_empty() {
                gruns.push(gr);
            }
        }
        let mut pos = 0.0f32;
        for gr in &mut gruns {
            for xp in gr.xpos.iter_mut() {
                let adv = *xp;
                *xp = pos;
                pos += adv;
            }
        }
        paragraphs.push(Paragraph { runs: gruns, level: paragraph_level });
    }
    // The breaks: each word's start and end glyph, a forced break twice at a newline.
    let mut want_white_space = false;
    let mut builder: Vec<u32> = vec![];
    let mut last: Option<(usize, usize)> = None;
    for pi in 0..paragraphs.len() {
        for ri in 0..paragraphs[pi].runs.len() {
            if let Some((lp, lr)) = last {
                paragraphs[lp].runs[lr].breaks = std::mem::take(&mut builder);
            }
            for (glyph_index, &offset) in paragraphs[pi].runs[ri].text_indices.iter().enumerate() {
                let unicode = text.get(offset as usize).copied().unwrap_or(0);
                if unicode == '\n' as u32 || unicode == 0x2028 {
                    builder.push(glyph_index as u32);
                    builder.push(glyph_index as u32);
                }
                if want_white_space == is_white_space(unicode) {
                    builder.push(glyph_index as u32);
                    want_white_space = !want_white_space;
                }
            }
            last = Some((pi, ri));
        }
    }
    if let Some((lp, lr)) = last {
        let n = paragraphs[lp].runs[lr].glyphs.len() as u32;
        if want_white_space {
            builder.push(n);
        } else {
            builder.push(builder.last().copied().unwrap_or(0));
            builder.push(n);
        }
        paragraphs[lp].runs[lr].breaks = builder;
    }
    paragraphs
}

/// `GlyphLine::BreakLines`.
fn break_lines(runs: &[GlyphRun], width: f32) -> Vec<GlyphLine> {
    let max_line_width = if width < 0.0 { f32::MAX } else { width };
    let mut lines = vec![];
    if runs.is_empty() {
        return lines;
    }
    // A word marker: (run, index into its breaks), advanced by 2.
    let next = |m: &mut (usize, i64)| -> bool {
        m.1 += 2;
        while m.1 >= runs[m.0].breaks.len() as i64 {
            m.1 -= runs[m.0].breaks.len() as i64;
            m.0 += 1;
            if m.0 == runs.len() {
                return false;
            }
        }
        true
    };
    let mut limit = max_line_width;
    let mut advance_word = false;
    let mut start = (0usize, -2i64);
    let mut end = (0usize, -1i64);
    if !next(&mut start) || !next(&mut end) {
        return lines;
    }
    let brk = |m: (usize, i64)| runs[m.0].breaks[m.1 as usize];
    let mut line = GlyphLine::default();
    let mut break_index = brk(end);
    let mut break_run = end.0;
    let mut last_end_glyph_index = end.1;
    let mut start_break_index = brk(start);
    let mut start_break_run = start.0;
    let mut x = runs[end.0].xpos[break_index as usize];
    loop {
        if advance_word {
            last_end_glyph_index = end.1;
            if !next(&mut start) || !next(&mut end) {
                break;
            }
            advance_word = false;
            break_index = brk(end);
            break_run = end.0;
            start_break_index = brk(start);
            start_break_run = start.0;
            x = runs[end.0].xpos[break_index as usize];
        }
        let forced = break_run == start_break_run && break_index == start_break_index;
        if !forced && x > limit {
            let start_run_index = start.0 as u32;
            if line.start_run == start_run_index && line.start_index == start_break_index {
                let mut can_break_more = true;
                while can_break_more && x > limit {
                    let line_start = (line.start_run as usize, line.start_index);
                    let mut line_end = (end.0, brk(end));
                    loop {
                        if !iter_back(runs, &mut line_end) {
                            can_break_more = false;
                            break;
                        } else if runs[line_end.0].xpos[line_end.1 as usize] <= limit {
                            if line_start == line_end && !iter_forward(runs, &mut line_end) {
                                can_break_more = false;
                            } else {
                                line.end_run = line_end.0 as u32;
                                line.end_index = line_end.1;
                            }
                            break;
                        }
                    }
                    if can_break_more {
                        limit = runs[line_end.0].xpos[line_end.1 as usize] + max_line_width;
                        if !line.empty() {
                            lines.push(line);
                        }
                        line = GlyphLine::at(line_end.0 as u32, line_end.1);
                    }
                }
            } else {
                let start_x = runs[start.0].xpos[brk(start) as usize];
                limit = start_x + max_line_width;
                if !line.empty() || start.1 - last_end_glyph_index > 1 {
                    lines.push(line);
                }
                line = GlyphLine::at(start_run_index, start_break_index);
            }
        } else {
            line.end_run = end.0 as u32;
            line.end_index = brk(end);
            advance_word = true;
            if forced {
                lines.push(line);
                let start_x = runs[start.0].xpos[brk(start) as usize + 1];
                limit = start_x + max_line_width;
                line = GlyphLine::at(start.0 as u32, start_break_index + 1);
            }
        }
    }
    if !line.empty() {
        lines.push(line);
    }
    lines
}

/// `RunIterator::back`.
fn iter_back(runs: &[GlyphRun], it: &mut (usize, u32)) -> bool {
    if it.1 == 0 {
        if it.0 == 0 {
            return false;
        }
        it.0 -= 1;
        if runs[it.0].glyphs.is_empty() {
            it.1 = 0;
            return iter_back(runs, it);
        }
        it.1 = runs[it.0].glyphs.len() as u32 - 1;
    } else {
        it.1 -= 1;
    }
    true
}

/// `RunIterator::forward`.
fn iter_forward(runs: &[GlyphRun], it: &mut (usize, u32)) -> bool {
    if it.1 as usize == runs[it.0].glyphs.len() {
        if it.0 + 1 >= runs.len() {
            return false;
        }
        it.0 += 1;
        it.1 = 0;
        if runs[it.0].glyphs.is_empty() {
            return iter_forward(runs, it);
        }
    } else {
        it.1 += 1;
    }
    true
}

fn compute_max_width(lines: &[GlyphLine], runs: &[GlyphRun]) -> f32 {
    let mut max = 0.0f32;
    for l in lines {
        max = max.max(runs[l.end_run as usize].xpos[l.end_index as usize] - runs[l.start_run as usize].xpos[l.start_index as usize] - runs[l.end_run as usize].letter_spacing);
    }
    max
}

/// `computeLineMetrics`.
fn line_metrics(font: &HbFont, custom: f32, size: f32) -> (f32, f32) {
    if custom < 0.0 {
        return (font.ascent * size, font.descent * size);
    }
    let baseline = -font.ascent;
    let height = baseline + font.descent;
    let factor = baseline / height;
    let ascent = -factor * custom;
    (ascent, custom + ascent)
}

/// `GlyphLine::ComputeLineSpacing`.
fn line_spacing(is_first: bool, lines: &mut [GlyphLine], runs: &[GlyphRun], width: f32, align: u8) {
    let mut first = is_first;
    let mut y = 0.0f32;
    for line in lines.iter_mut() {
        let (mut asc, mut real_ascent, mut des) = (0.0f32, 0.0f32, 0.0f32);
        for run in &runs[line.start_run as usize..=line.end_run as usize] {
            let m = line_metrics(&run.font, run.line_height, run.size);
            real_ascent = real_ascent.min(run.font.ascent * run.size);
            asc = asc.min(m.0);
            des = des.max(m.1);
        }
        line.top = y;
        if first {
            y = -real_ascent;
            first = false;
        } else {
            y -= asc;
        }
        line.baseline = y;
        y += des;
        line.bottom = y;
        let w = runs[line.end_run as usize].xpos[line.end_index as usize] - runs[line.start_run as usize].xpos[line.start_index as usize] - runs[line.end_run as usize].letter_spacing;
        line.start_x = match align {
            1 => width - w,
            2 => width / 2.0 - w / 2.0,
            _ => 0.0,
        };
    }
}

/// rive_text.cpp `breakLines`: each paragraph's lines (`-1` width: auto width) aligned in the widest line or `width`.
pub(super) fn break_paragraphs(paragraphs: &[Paragraph], width: f32, align: u8, wrap: u8) -> Vec<Vec<GlyphLine>> {
    let auto = width == -1.0;
    let mut paragraph_width = width;
    let mut out: Vec<Vec<GlyphLine>> = vec![];
    for p in paragraphs {
        let lines = break_lines(&p.runs, if auto || wrap == 1 { -1.0 } else { width });
        if auto {
            paragraph_width = paragraph_width.max(compute_max_width(&lines, &p.runs));
        }
        out.push(lines);
    }
    for (i, p) in paragraphs.iter().enumerate() {
        line_spacing(i == 0, &mut out[i], &p.runs, paragraph_width, align);
    }
    out
}

/// A glyph of a line (`LineRunGlyph`): its paragraph run and index.
#[derive(Clone, Copy)]
pub(super) struct LineGlyph<'a> {
    pub(super) run: &'a GlyphRun,
    pub(super) index: usize,
}

/// `Paragraph.orderVisually`.
fn order_visually<'a>(level: u8, runs: Vec<&'a GlyphRun>) -> Vec<&'a GlyphRun> {
    if level & 1 == 0 || runs.is_empty() {
        return runs;
    }
    let mut out: Vec<&GlyphRun> = vec![];
    let mut reversed = runs.iter().rev();
    let mut previous = *reversed.next().expect("a run");
    out.push(previous);
    let mut ltr_index = 0;
    for &run in reversed {
        if !run.rtl() && previous.rtl() == run.rtl() {
            out.insert(ltr_index, run);
        } else {
            if !run.rtl() {
                ltr_index = out.len();
            }
            out.push(run);
        }
        previous = run;
    }
    out
}

/// `GlyphLine.glyphs(paragraph)`: the glyphs of a line in visual order.
pub(super) fn line_glyphs<'a>(line: &GlyphLine, p: &'a Paragraph) -> Vec<LineGlyph<'a>> {
    let display: Vec<&GlyphRun> = p.runs[line.start_run as usize..=line.end_run as usize].iter().collect();
    let (first, last) = (display[0] as *const GlyphRun, display[display.len() - 1] as *const GlyphRun);
    let mut out = vec![];
    for run in order_visually(p.level, display) {
        let start = if std::ptr::eq(run, first) { line.start_index as usize } else { 0 };
        let end = if std::ptr::eq(run, last) { line.end_index as usize } else { run.glyphs.len() };
        push_glyphs(&mut out, run, start, end);
    }
    out
}

fn push_glyphs<'a>(out: &mut Vec<LineGlyph<'a>>, run: &'a GlyphRun, start: usize, end: usize) {
    if run.rtl() {
        let mut j = end as i64 - 1;
        while j != start as i64 - 1 {
            if j < 0 {
                break;
            }
            out.push(LineGlyph { run, index: j as usize });
            j -= 1;
        }
    } else {
        for j in start..end.max(start) {
            out.push(LineGlyph { run, index: j });
        }
    }
}

/// `GlyphLine.glyphsWithEllipsis`: the line cut where `...` (shaped in the run's font and size) still fits in `width`.
pub(super) fn line_glyphs_with_ellipsis<'a>(line: &GlyphLine, p: &'a Paragraph, width: f64, is_last: bool, ellipses: &'a mut Vec<Vec<Paragraph>>) -> Vec<LineGlyph<'a>> {
    let runs = &p.runs;
    let mut x = 0.0f64;
    let mut start_g = line.start_index as usize;
    if is_last {
        let mut fits = true;
        'measuring: for i in line.start_run as usize..=line.end_run as usize {
            let run = &runs[i];
            let end_g = if i == line.end_run as usize { line.end_index as usize } else { run.glyphs.len() };
            for j in start_g..end_g {
                x += run.advances[j] as f64;
                if x > width {
                    fits = false;
                    break 'measuring;
                }
            }
            start_g = 0;
        }
        if fits {
            return line_glyphs(line, p);
        }
    }
    // The ellipsis shapes, made first (they must outlive the glyphs borrowing them).
    let mut shapes: Vec<(usize, Vec<Paragraph>)> = vec![];
    let (mut font, mut size): (Option<*const HbFont>, f32) = (None, 0.0);
    for i in line.start_run as usize..=line.end_run as usize {
        let run = &runs[i];
        if Some(Arc::as_ptr(&run.font)) != font && run.size != size {
            font = Some(Arc::as_ptr(&run.font));
            size = run.size;
            let dots: Vec<u32> = vec![46, 46, 46];
            let tr = TextRun { font: run.font.clone(), size: run.size, line_height: -1.0, letter_spacing: 0.0, count: 3, script: 0, style: 0, level: 0 };
            shapes.push((i, shape_text(&dots, &[tr])));
        }
    }
    let base = ellipses.len();
    let starts: Vec<usize> = shapes.iter().map(|s| s.0).collect();
    for (_, s) in shapes {
        ellipses.push(s);
    }
    let ellipses: &'a Vec<Vec<Paragraph>> = ellipses;
    let mut x = 0.0f64;
    let mut ellipsis: Option<(&'a GlyphRun, f64)> = None;
    let mut display: Vec<&'a GlyphRun> = vec![];
    let mut end_ref: Option<*const GlyphRun> = None;
    let mut actual_end = line.end_index as usize;
    let mut added = false;
    let mut start_g = line.start_index as usize;
    for i in line.start_run as usize..=line.end_run as usize {
        let run = &runs[i];
        if let Some(k) = starts.iter().position(|s| *s == i) {
            if let Some(er) = ellipses[base + k].first().and_then(|p| p.runs.first()) {
                let w: f64 = er.advances.iter().map(|a| *a as f64).sum();
                if ellipsis.is_none() || x + w <= width {
                    ellipsis = Some((er, w));
                }
            }
        }
        let end_g = if i == line.end_run as usize { line.end_index as usize } else { run.glyphs.len() };
        let ew = ellipsis.map_or(0.0, |e| e.1);
        for j in start_g..end_g {
            let advance = run.advances[j] as f64;
            if x + advance + ew > width {
                actual_end = j;
                added = true;
                break;
            }
            x += advance;
        }
        end_ref = Some(run as *const GlyphRun);
        start_g = 0;
        display.push(run);
        if added {
            if let Some((er, _)) = ellipsis {
                display.push(er);
            }
            break;
        }
    }
    if !added {
        if let Some((er, _)) = ellipsis {
            display.push(er);
        }
    }
    let start_ref = if ellipsis.is_some_and(|e| std::ptr::eq(e.0, display[0])) { None } else { Some(display[0] as *const GlyphRun) };
    let mut out = vec![];
    for run in order_visually(p.level, display) {
        let s = if start_ref == Some(run as *const GlyphRun) { line.start_index as usize } else { 0 };
        let e = if end_ref == Some(run as *const GlyphRun) { actual_end } else { run.glyphs.len() };
        push_glyphs(&mut out, run, s, e);
    }
    out
}

const TEXT_VALUE_RUN: u64 = 135;
const TEXT_STYLE: u64 = 137;
const TEXT_STYLE_AXIS: u64 = 144;
const TEXT_STYLE_FEATURE: u64 = 164;

/// What `_buildRenderStyles` leaves for `Text.draw`: each style's glyph paths (in the order styles were first used),
/// with the paths of glyphs drawn at another opacity, the transform of the fit / alignment, the overflow's clip.
pub(super) struct TextRender {
    /// `localBounds`: (left, top, width, height).
    pub(super) local_bounds: (f64, f64, f64, f64),
    styles: Vec<(usize, Path, Vec<(f64, Path)>)>,
    transform: Mat,
    clip: Option<Rect>,
}

impl Scene<'_> {
    /// A font asset's font (`FontAsset.font`).
    fn asset_font(&self, asset_id: i64) -> Option<Arc<HbFont>> {
        let a = self.pose.board.assets.referenced(asset_id)?;
        (a.kind == images::FONT_ASSET).then(|| a.font()).flatten()
    }

    /// `TextStyle.font`: its font asset's, with its axes and features when it has any (`TextVariationHelper`).
    fn style_font(&self, style: usize) -> Option<Arc<HbFont>> {
        let font = self.asset_font(self.pose.uint(style, 279, -1))?;
        let axes: Vec<(u32, f32)> = self.children[style]
            .iter()
            .filter(|c| self.pose.kind(**c) == Some(TEXT_STYLE_AXIS))
            .map(|&c| (self.pose.uint(c, 289, 0) as u32, self.pose.num(c, 288, 0.0) as f32))
            .collect();
        let features: Vec<(u32, u32)> = self.children[style]
            .iter()
            .filter(|c| self.pose.kind(**c) == Some(TEXT_STYLE_FEATURE))
            .map(|&c| (self.pose.uint(c, 356, 0) as u32, self.pose.uint(c, 357, 1) as u32))
            .collect();
        if axes.is_empty() && features.is_empty() {
            Some(font)
        } else {
            Some(font.with_options(&axes, &features))
        }
    }

    /// A run's style (`context.resolve(styleId)` as a TextStyle).
    fn run_style(&self, run: usize) -> Option<usize> {
        usize::try_from(self.pose.uint(run, 272, -1)).ok().filter(|s| self.pose.kind(*s) == Some(TEXT_STYLE))
    }

    fn text_runs(&self, text: usize) -> Vec<usize> {
        self.children[text].iter().copied().filter(|c| self.pose.kind(*c) == Some(TEXT_VALUE_RUN)).collect()
    }

    /// `makeStyled`: the code units and runs to shape (no modifier changes them here), None without any font.
    fn styled(&self, text: usize) -> Option<(Vec<u32>, Vec<TextRun>)> {
        let runs = self.text_runs(text);
        // `_defaultFont`: the first font a run's style has.
        let default = runs.iter().find_map(|r| self.run_style(*r).and_then(|s| self.style_font(s)))?;
        let mut units: Vec<u32> = vec![];
        let mut text_runs = vec![];
        for (i, &r) in runs.iter().enumerate() {
            let s = match self.pose.vals.get(r).and_then(|p| p.get(&268)) {
                Some(Prop::Str(s)) => s.clone(),
                _ => String::new(),
            };
            if s.is_empty() {
                continue;
            }
            let u: Vec<u32> = s.encode_utf16().map(u32::from).collect();
            let style = self.run_style(r);
            text_runs.push(TextRun {
                font: style.and_then(|st| self.style_font(st)).unwrap_or_else(|| default.clone()),
                size: style.map_or(16.0, |st| self.pose.num(st, 274, 12.0)) as f32,
                line_height: style.map_or(-1.0, |st| self.pose.num(st, 370, -1.0)) as f32,
                letter_spacing: style.map_or(0.0, |st| self.pose.num(st, 390, 0.0)) as f32,
                count: u.len() as u32,
                script: 0,
                style: i as u16,
                level: 0,
            });
            units.extend(u);
        }
        Some((units, text_runs))
    }

    /// `computeShape` and `_buildRenderStyles` of a Text.
    pub(super) fn text_render(&self, id: usize) -> Option<TextRender> {
        let (units, runs) = self.styled(id)?;
        let p = &self.pose;
        let sizing = p.uint(id, 284, 0);
        let (width, height) = (p.num(id, 285, 0.0), p.num(id, 286, 0.0));
        let (width, height) = self.text_size_override(id).unwrap_or((width, height));
        let effective_sizing = if self.text_size_override(id).is_some() { 2 } else { sizing };
        let align = p.uint(id, 281, 0) as u8;
        let wrap = p.uint(id, 683, 0) as u8;
        let overflow = p.uint(id, 287, 0);
        let vertical = p.uint(id, 685, 0);
        let origin_baseline = p.uint(id, 377, 0) == 1;
        let paragraph_spacing = p.num(id, 371, 0.0);
        let (origin_x, origin_y) = (p.num(id, 366, 0.0), p.num(id, 367, 0.0));
        let break_width = if effective_sizing == 0 { -1.0 } else { width as f32 };
        // computeShape: with modifier groups, their coverage (from a first shape when a group needs one: shape
        // modifiers, ranges in lines), then the runs their shape modifiers change.
        let group_ids = self.modifier_groups(id);
        let precompute = group_ids.iter().any(|g| self.group_needs_shape(*g));
        let mut groups: Vec<Group> = vec![];
        let mut lookup = None;
        if precompute {
            let s0 = shape_text(&units, &runs);
            let l0 = break_paragraphs(&s0, break_width, align, wrap);
            let lk = GlyphLookup::from_shape(&s0, units.len());
            groups = group_ids.iter().map(|&g| Group { id: g, coverage: self.group_coverage(id, g, &units, &s0, &l0, &lk) }).collect();
            lookup = Some(lk);
        }
        let runs: Vec<TextRun> = if group_ids.is_empty() {
            runs
        } else {
            let mut r: Vec<(TextRun, Vec<(u32, f64)>)> = runs.into_iter().map(|r| (r, vec![])).collect();
            for g in &groups {
                r = self.apply_shape_modifiers(id, g, r);
            }
            r.into_iter().map(|x| x.0).collect()
        };
        let shape = shape_text(&units, &runs);
        let lines = break_paragraphs(&shape, break_width, align, wrap);
        if !precompute && !group_ids.is_empty() {
            let lk = GlyphLookup::from_shape(&shape, units.len());
            groups = group_ids.iter().map(|&g| Group { id: g, coverage: self.group_coverage(id, g, &units, &shape, &lines, &lk) }).collect();
            lookup = Some(lk);
        }
        // glyphCoverage: the mean coverage of the code units of a glyph.
        let glyph_coverage = |g: &Group, glyph: &LineGlyph| -> f64 {
            let index = glyph.run.text_indices[glyph.index] as usize;
            let count = lookup.as_ref().map_or(1, |l| l.count(index));
            let at = |i: usize| g.coverage.get(i.min(g.coverage.len().saturating_sub(1))).copied().unwrap_or(0.0) as f64;
            if count == 1 {
                return at(index);
            }
            let mut c = at(index);
            for i in 1..count {
                c += at(index + i);
            }
            c / count as f64
        };
        let mut y = 0.0f64;
        let mut min_y = 0.0f64;
        let mut ellipsis_line: i64 = -1;
        let mut max_width = 0.0f64;
        let first_baseline = lines.first().and_then(|l| l.first()).map(|l| l.baseline as f64);
        if origin_baseline {
            if let Some(b) = first_baseline {
                y -= b;
                min_y = y;
            }
        }
        let want_ellipsis = overflow == 3 && effective_sizing == 2 && vertical == 0;
        let mut last_line_index: i64 = -1;
        for (pi, pl) in lines.iter().enumerate() {
            for line in pl {
                max_width = max_width.max(line.width(&shape[pi]));
                last_line_index += 1;
                if want_ellipsis && y + line.bottom as f64 <= height {
                    ellipsis_line += 1;
                }
            }
            if let Some(l) = pl.last() {
                y += l.bottom as f64;
            }
            y += paragraph_spacing;
        }
        let total_height = y;
        if want_ellipsis && ellipsis_line == -1 {
            ellipsis_line = 0;
        }
        let is_ellipsis_last = last_line_index == ellipsis_line;
        let bounds = match effective_sizing {
            0 => (0.0, min_y, max_width, min_y.max(y - paragraph_spacing)),
            1 => (0.0, min_y, if width == 0.0 { max_width } else { width }, min_y.max(y - paragraph_spacing)),
            _ => (0.0, min_y, if width == 0.0 { max_width } else { width }, min_y + height),
        };
        let (bw, bh) = (bounds.2 - bounds.0, bounds.3 - bounds.1);
        let vertical_offset = match vertical {
            2 => (total_height - bh) / 2.0,
            1 => total_height - bh,
            _ => 0.0,
        };
        let clip = (overflow == 2).then(|| {
            // localBounds translated by (width × originX, verticalAlignOffset + height × originY).
            let (lx, ly) = (bounds.0 - bw * origin_x, bounds.1 - bh * origin_y);
            Rect::from_xywh((lx + bw * origin_x) as f32, (ly + vertical_offset + bh * origin_y) as f32, bw as f32, bh as f32)
        });
        let mut y = 0.0f64;
        if origin_baseline {
            if let Some(b) = first_baseline {
                y -= b;
            }
        }
        let mut styles: Vec<(usize, PathBuilder, Vec<(f64, PathBuilder)>)> = vec![];
        let text_runs = self.text_runs(id);
        let mut min_x = f64::MAX;
        let mut line_index: i64 = 0;
        'outer: for (pi, pl) in lines.iter().enumerate() {
            let paragraph = &shape[pi];
            for line in pl {
                let (top, bottom) = (line.top as f64, line.bottom as f64);
                let mut draw_line = true;
                if effective_sizing == 2 {
                    match (overflow, vertical) {
                        (1, 0) if y + bottom > height => break 'outer,
                        (1, 2) => {
                            if y + top < total_height / 2.0 - height / 2.0 {
                                draw_line = false;
                            }
                            if y + bottom > total_height / 2.0 + height / 2.0 {
                                break 'outer;
                            }
                        }
                        (1, 1) if y + top < total_height - height => continue,
                        (2, 0) if y + top > height => break 'outer,
                        (2, 2) => {
                            if y + bottom < total_height / 2.0 - height / 2.0 {
                                draw_line = false;
                            }
                            if y + top > total_height / 2.0 + height / 2.0 {
                                break 'outer;
                            }
                        }
                        (2, 1) if y + bottom < total_height - height => draw_line = false,
                        _ => {}
                    }
                }
                let mut x = line.start_x as f64;
                min_x = min_x.min(x);
                let mut scratch: Vec<Vec<Paragraph>> = vec![];
                let glyphs = if line_index == ellipsis_line {
                    line_glyphs_with_ellipsis(line, paragraph, width, is_ellipsis_last, &mut scratch)
                } else {
                    line_glyphs(line, paragraph)
                };
                for g in glyphs {
                    let run = g.run;
                    let glyph = run.font.glyph_path(run.glyphs[g.index]);
                    let (ox, oy) = run.offsets[g.index];
                    let scale = run.size;
                    let m = if groups.is_empty() {
                        Matrix::new_all(scale, 0.0, (x + ox as f64) as f32, 0.0, scale, (y + line.baseline as f64 + oy as f64) as f32, 0.0, 0.0, 1.0)
                    } else {
                        // Scaled about the glyph's centre, each group's transform by its coverage, then placed.
                        let center = run.advances[g.index] as f64 / 2.0;
                        let mut t = stm([scale as f64, 0.0, 0.0, scale as f64, -center, 0.0]);
                        for group in &groups {
                            t = self.group_transform(group.id, glyph_coverage(group, &g), t);
                        }
                        sk_matrix(stm(mul([1.0, 0.0, 0.0, 1.0, center + x + ox as f64, y + line.baseline as f64 + oy as f64], t)))
                    };
                    let render = glyph.with_transform(&m);
                    if let Some(style) = text_runs.get(run.style as usize).and_then(|r| self.run_style(*r)) {
                        let mut opacity = 1.0f64;
                        for group in &groups {
                            if self.pose.uint(group.id, 335, 0) & 32 != 0 {
                                opacity = self.group_opacity(group.id, opacity, glyph_coverage(group, &g));
                            }
                        }
                        if draw_line {
                            let at = match styles.iter().position(|s| s.0 == style) {
                                Some(i) => i,
                                None => {
                                    styles.push((style, PathBuilder::new(), vec![]));
                                    styles.len() - 1
                                }
                            };
                            if opacity == 1.0 {
                                styles[at].1.add_path(&render);
                            } else if opacity > 0.0 {
                                let o = &mut styles[at].2;
                                match o.iter_mut().find(|e| e.0 == opacity) {
                                    Some(e) => {
                                        e.1.add_path(&render);
                                    }
                                    None => o.push((opacity, PathBuilder::new_path(&render))),
                                }
                            }
                        }
                    }
                    x += run.advances[g.index] as f64;
                }
                drop(scratch);
                if line_index == ellipsis_line {
                    break 'outer;
                }
                line_index += 1;
            }
            if let Some(l) = pl.last() {
                y += l.bottom as f64;
            }
            y += paragraph_spacing;
        }
        let mut scale = 1.0f64;
        let mut x_offset = -bw * origin_x;
        let mut y_offset = -bh * origin_y;
        if overflow == 4 {
            let x_scale = if effective_sizing != 0 && max_width > bw { bw / max_width } else { 1.0 };
            let baseline = if p.flag(id, 703, true) { first_baseline.unwrap_or(0.0) } else { 0.0 };
            let y_scale = if effective_sizing == 2 && total_height > bh { (bh - baseline) / (total_height - baseline) } else { 1.0 };
            if x_scale != 1.0 || y_scale != 1.0 {
                scale = (if x_scale > y_scale { y_scale } else { x_scale }).max(0.0);
                y_offset += baseline * (1.0 - scale);
                match align {
                    2 => x_offset += (bw - max_width * scale) / 2.0 - min_x * scale,
                    1 => x_offset += bw - max_width * scale - min_x * scale,
                    _ => {}
                }
            }
        }
        if vertical != 0 && effective_sizing == 2 {
            y_offset = -bh * origin_y;
            if vertical == 2 {
                y_offset += (bh - total_height * scale) / 2.0;
            } else if vertical == 1 {
                y_offset += bh - total_height * scale;
            }
        }
        Some(TextRender {
            local_bounds: (bounds.0 - bw * origin_x, bounds.1 - bh * origin_y, bw, bh),
            styles: styles.into_iter().map(|(s, mut b, o)| (s, b.detach(), o.into_iter().map(|(op, mut b)| (op, b.detach())).collect())).collect(),
            transform: stm([scale, 0.0, 0.0, scale, x_offset, y_offset]),
            clip,
        })
    }

    /// `Text._measure(maxSize)`: the size the text takes laid out within `max` (its runs without modifiers).
    pub(super) fn text_measure(&self, id: usize, max: (f64, f64)) -> Option<(f64, f64)> {
        let (units, runs) = self.styled(id)?;
        let p = &self.pose;
        let sizing = p.uint(id, 284, 0);
        let (width, height) = (p.num(id, 285, 0.0), p.num(id, 286, 0.0));
        let shape = shape_text(&units, &runs);
        let lines = break_paragraphs(&shape, max.0.min(if sizing == 0 { -1.0 } else { width }) as f32, p.uint(id, 281, 0) as u8, p.uint(id, 683, 0) as u8);
        let paragraph_spacing = p.num(id, 371, 0.0);
        let (mut y, mut computed_height, mut min_y, mut max_width) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
        let mut ellipsis_line: i64 = -1;
        if p.uint(id, 377, 0) == 1 {
            if let Some(l) = lines.first().and_then(|l| l.first()) {
                y -= l.baseline as f64;
                min_y = y;
            }
        }
        let want_ellipsis = p.uint(id, 287, 0) == 3 && sizing == 2 && p.uint(id, 685, 0) == 0;
        'outer: for (pi, pl) in lines.iter().enumerate() {
            for line in pl {
                max_width = max_width.max(line.width(&shape[pi]));
                if want_ellipsis && y + line.bottom as f64 > max.1 {
                    if ellipsis_line == -1 {
                        computed_height = y + line.bottom as f64;
                    }
                    break 'outer;
                }
                ellipsis_line += 1;
                computed_height = y + line.bottom as f64;
            }
            if let Some(l) = pl.last() {
                y += l.bottom as f64;
            }
            y += paragraph_spacing;
        }
        let (bw, bh) = match sizing {
            0 => (max_width, min_y.max(computed_height) - min_y),
            1 => (width, min_y.max(computed_height) - min_y),
            _ => (width, height),
        };
        Some((max.0.min(bw.ceil()), max.1.min(bh.ceil())))
    }

    /// The size a layout gives a text (`controlSize`), when it is in one.
    fn text_size_override(&self, id: usize) -> Option<(f64, f64)> {
        self.layout_sizes.get(&id).copied()
    }

    /// `Text.draw`.
    pub(super) fn draw_text(&self, canvas: &skia_safe::Canvas, id: usize) {
        let Some(r) = self.text_render(id) else { return };
        let clips = self.clips(id);
        canvas.save();
        for c in &clips {
            canvas.clip_path(c, ClipOp::Intersect, true);
        }
        canvas.concat(&sk_matrix(self.world[id]));
        canvas.concat(&sk_matrix(r.transform));
        if let Some(c) = r.clip {
            canvas.clip_rect(c, ClipOp::Intersect, true);
        }
        let opacity = self.opacity[id];
        for (style, path, others) in &r.styles {
            // TextStyle.draw: each fill then each stroke paints the glyphs (non zero fill), then at the other opacities.
            let paints = self.paints(*style);
            let (fills, strokes): (Vec<&ShapePaint>, Vec<&ShapePaint>) = paints.iter().partition(|p| !p.stroke);
            for sp in fills.into_iter().chain(strokes) {
                if !self.pose.flag(sp.id, 41, true) {
                    continue;
                }
                let Some(paint) = self.sk_paint(sp, opacity, None, 3) else { continue };
                canvas.draw_path(path, &paint);
                for (o, p) in others {
                    let mut paint = paint.clone();
                    let c = paint.color4f();
                    paint.set_color4f(skia_safe::Color4f::new(c.r, c.g, c.b, c.a * *o as f32), None);
                    canvas.draw_path(p, &paint);
                }
            }
        }
        canvas.restore();
    }
}

const TEXT_MODIFIER_GROUP: u64 = 159;
const TEXT_MODIFIER_RANGE: u64 = 158;
const TEXT_VARIATION_MODIFIER: u64 = 162;

/// `GlyphLookup`: the glyph each code unit belongs to.
struct GlyphLookup(Vec<i64>);

impl GlyphLookup {
    fn from_shape(shape: &[Paragraph], count: usize) -> Self {
        let mut indices = vec![0i64; count + 1];
        let (mut glyph, mut last) = (0i64, 0usize);
        for p in shape {
            for run in &p.runs {
                for &t in &run.text_indices {
                    let t = t as usize;
                    for j in last..t.min(count) {
                        indices[j] = glyph - 1;
                    }
                    last = t;
                    glyph += 1;
                }
            }
        }
        for i in last..count {
            indices[i] = glyph - 1;
        }
        indices[count] = if count == 0 { 0 } else { indices[count - 1] + 1 };
        GlyphLookup(indices)
    }
    fn count(&self, index: usize) -> usize {
        let Some(&value) = self.0.get(index) else { return 1 };
        let mut i = index;
        let mut n = 1;
        loop {
            i += 1;
            if i < self.0.len() && self.0[i] == value {
                n += 1;
            } else {
                return n;
            }
        }
    }
}

/// `RangeMapper`: each unit's first code unit and length.
struct RangeMapper {
    indices: Vec<usize>,
    lengths: Vec<usize>,
}

impl RangeMapper {
    fn from_words(text: &[u32], start: usize, end: usize) -> Option<Self> {
        if text.is_empty() {
            return None;
        }
        let (mut indices, mut lengths) = (vec![], vec![]);
        let mut want_white_space = false;
        let (mut count, mut from) = (0usize, 0usize);
        let push = |from: usize, count: usize, indices: &mut Vec<usize>, lengths: &mut Vec<usize>| {
            let to = from + count;
            if to > start && end > from {
                let actual = start.max(from);
                let selected = end.min(to) as i64 - actual as i64;
                if selected > 0 {
                    indices.push(actual);
                    lengths.push(selected as usize);
                }
            }
        };
        for (index, &unit) in text.iter().enumerate() {
            if want_white_space == is_white_space(unit) {
                if !want_white_space {
                    from = index;
                } else {
                    push(from, count, &mut indices, &mut lengths);
                    count = 0;
                }
                want_white_space = !want_white_space;
            }
            if want_white_space {
                count += 1;
            }
        }
        if count > 0 {
            push(from, count, &mut indices, &mut lengths);
        }
        indices.push(end);
        Some(RangeMapper { indices, lengths })
    }

    fn from_characters(text: &[u32], start: usize, end: usize, lookup: &GlyphLookup, without_spaces: bool) -> Option<Self> {
        if text.is_empty() {
            return None;
        }
        let (mut indices, mut lengths) = (vec![], vec![]);
        let mut i = start;
        while i < end {
            if without_spaces && is_white_space(text[i]) {
                i += 1;
                continue;
            }
            let n = lookup.count(i);
            indices.push(i);
            lengths.push(n);
            i += n;
        }
        indices.push(end);
        Some(RangeMapper { indices, lengths })
    }

    fn from_lines(text: &[u32], start: usize, end: usize, shape: &[Paragraph], lines: &[Vec<GlyphLine>], lookup: &GlyphLookup) -> Option<Self> {
        if text.is_empty() {
            return None;
        }
        let (mut indices, mut lengths) = (vec![], vec![]);
        for (pi, pl) in lines.iter().enumerate() {
            let runs = &shape[pi].runs;
            for line in pl {
                let from = runs[line.start_run as usize].text_indices.get(line.start_index as usize).copied().unwrap_or(0) as usize;
                let end_glyph = (line.end_index as i64 - 1).max(0) as usize;
                let mut to = runs[line.end_run as usize].text_indices.get(end_glyph).copied().unwrap_or(0) as usize;
                to += lookup.count(to);
                if to > start && end > from {
                    let actual = start.max(from);
                    let selected = end.min(to) as i64 - actual as i64;
                    if selected > 0 {
                        indices.push(actual);
                        lengths.push(selected as usize);
                    }
                }
            }
        }
        indices.push(end);
        Some(RangeMapper { indices, lengths })
    }
}

/// A modifier group's coverage of each code unit (`TextModifierGroup.computeCoverage`).
struct Group {
    id: usize,
    coverage: Vec<f32>,
}

impl Scene<'_> {
    fn modifier_groups(&self, text: usize) -> Vec<usize> {
        self.children[text].iter().copied().filter(|c| self.pose.kind(*c) == Some(TEXT_MODIFIER_GROUP)).collect()
    }

    fn group_ranges(&self, group: usize) -> Vec<usize> {
        self.children[group].iter().copied().filter(|c| self.pose.kind(*c) == Some(TEXT_MODIFIER_RANGE)).collect()
    }

    fn group_variations(&self, group: usize) -> Vec<usize> {
        self.children[group].iter().copied().filter(|c| self.pose.kind(*c) == Some(TEXT_VARIATION_MODIFIER)).collect()
    }

    /// `needsShape`: shape modifiers, or a range in lines.
    fn group_needs_shape(&self, group: usize) -> bool {
        !self.group_variations(group).is_empty() || self.group_ranges(group).iter().any(|r| self.pose.uint(*r, 316, 0) == 3)
    }

    /// `computeRangeMap` then `computeCoverage` of a group.
    fn group_coverage(&self, text: usize, group: usize, units: &[u32], shape: &[Paragraph], lines: &[Vec<GlyphLine>], lookup: &GlyphLookup) -> Vec<f32> {
        let mut coverage = vec![0.0f32; units.len()];
        let runs = self.text_runs(text);
        for r in self.group_ranges(group) {
            let p = &self.pose;
            let (mut start, mut end) = (0usize, units.len());
            // `run`: the TextValueRun it is limited to (`runId`), at its offset among the text's runs.
            if let Some(run) = usize::try_from(p.uint(r, 378, -1)).ok().filter(|id| p.kind(*id) == Some(TEXT_VALUE_RUN)) {
                let len = |id: usize| match p.vals.get(id).and_then(|v| v.get(&268)) {
                    Some(Prop::Str(s)) => s.encode_utf16().count(),
                    _ => 0,
                };
                start = runs.iter().take_while(|x| **x != run).map(|x| len(*x)).sum();
                end = start + len(run);
            }
            let mapper = match p.uint(r, 316, 0) {
                1 => RangeMapper::from_characters(units, start, end, lookup, true),
                2 => RangeMapper::from_words(units, start, end),
                3 => RangeMapper::from_lines(units, start, end, shape, lines, lookup),
                _ => RangeMapper::from_characters(units, start, end, lookup, false),
            };
            let Some(m) = mapper else { continue };
            let count = m.lengths.len() as f64;
            let offset = p.num(r, 319, 0.0);
            let (from, to, ff, ft) = (p.num(r, 327, 0.0) + offset, p.num(r, 336, 1.0) + offset, p.num(r, 317, 0.0) + offset, p.num(r, 318, 1.0) + offset);
            let (from, to, ff, ft) = if p.uint(r, 325, 0) == 1 { (from, to, ff, ft) } else { (count * from, count * to, count * ff, count * ft) };
            let interpolator = self.children[r].iter().copied().find(|c| matches!(p.kind(*c), Some(CUBIC_EASE) | Some(CUBIC_VALUE) | Some(ELASTIC) | Some(CUBIC_INTERPOLATOR_COMPONENT)));
            let transform = |c: f64| match interpolator {
                Some(i) => match p.kind(i) {
                    Some(CUBIC_VALUE) => c,
                    Some(k) => p.ease(k, i, c),
                    None => c,
                },
                None => c,
            };
            let coverage_at = |t: f64| -> f64 {
                if to < from || t < from || t > to {
                    return 0.0;
                }
                if t < ff {
                    let range = (ff - from).max(0.0);
                    transform(if range == 0.0 { 1.0 } else { (t - from).max(0.0) / range })
                } else if t > ft {
                    let range = (to - ft).max(0.0);
                    transform(if range == 0.0 { 1.0 } else { 1.0 - ((t - ft) / range).min(1.0) })
                } else {
                    1.0
                }
            };
            let strength = p.num(r, 334, 1.0);
            let mode = p.uint(r, 326, 0);
            let clamp = p.flag(r, 333, false);
            for unit in 0..m.lengths.len() {
                let (length, ci) = (m.lengths[unit], m.indices[unit]);
                let c = strength * coverage_at(unit as f64 + 0.5);
                for i in 0..length {
                    let Some(slot) = coverage.get_mut(ci + i) else { continue };
                    let mut current = *slot as f64;
                    match mode {
                        0 => current += c,
                        1 => current -= c,
                        4 => current = current.max(c),
                        3 => current = current.min(c),
                        2 => current *= c,
                        _ => current = (current - c).abs(),
                    }
                    *slot = (if clamp { current.clamp(0.0, 1.0) } else { current }) as f32;
                }
                if unit < m.indices.len() - 1 {
                    let next = m.indices[unit + 1];
                    for i in ci + length..next {
                        if let Some(slot) = coverage.get_mut(i) {
                            *slot = 0.0;
                        }
                    }
                }
            }
        }
        coverage
    }

    /// `applyShapeModifiers`: the runs split where the group's coverage changes, the covered ones with their axis
    /// variations (`TextVariationModifier.modify`, mixed by the coverage) from the style's font.
    fn apply_shape_modifiers(&self, text: usize, group: &Group, runs: Vec<(TextRun, Vec<(u32, f64)>)>) -> Vec<(TextRun, Vec<(u32, f64)>)> {
        let modifiers = self.group_variations(group.id);
        if modifiers.is_empty() {
            return runs;
        }
        let text_runs = self.text_runs(text);
        let modify = |run: TextRun, mut vars: Vec<(u32, f64)>, strength: f64| -> (TextRun, Vec<(u32, f64)>) {
            let Some(font) = text_runs.get(run.style as usize).and_then(|r| self.run_style(*r)).and_then(|s| self.style_font(s)) else { return (run, vars) };
            for &m in &modifiers {
                let tag = self.pose.uint(m, 320, 0) as u32;
                let value = self.pose.num(m, 321, 0.0);
                let from = vars.iter().find(|v| v.0 == tag).map_or(font.axis_value(tag) as f64, |v| v.1);
                let v = from * (1.0 - strength) + value * strength;
                match vars.iter_mut().find(|x| x.0 == tag) {
                    Some(x) => x.1 = v,
                    None => vars.push((tag, v)),
                }
            }
            let font = if vars.is_empty() { font } else { font.with_options(&vars.iter().map(|v| (v.0, v.1 as f32)).collect::<Vec<_>>(), &[]) };
            (TextRun { font, ..run }, vars)
        };
        let mut out = vec![];
        let (mut index, mut extract) = (0usize, 0usize);
        let mut last = f64::MAX;
        for (run, vars) in runs {
            let end = index + run.count as usize;
            while index < end {
                let c = group.coverage.get(index).copied().unwrap_or(0.0) as f64;
                if c != last {
                    if index != extract {
                        let part = TextRun { count: (index - extract) as u32, ..run.clone() };
                        out.push(if last == 0.0 { (part, vars.clone()) } else { modify(part, vars.clone(), last) });
                    }
                    last = c;
                    extract = index;
                }
                index += 1;
            }
            let part = TextRun { count: (end - extract) as u32, ..run.clone() };
            out.push(if last == 0.0 { (part, vars.clone()) } else { modify(part, vars.clone(), last) });
            extract = end;
        }
        out
    }

    /// `TextModifierGroup.transform(t, glyphTransform)`.
    fn group_transform(&self, g: usize, t: f64, glyph: Mat) -> Mat {
        let p = &self.pose;
        let flags = p.uint(g, 335, 0);
        let (origin, translation, rotation, scale) = (flags & 1 != 0, flags & 4 != 0, flags & 8 != 0, flags & 16 != 0);
        if t == 0.0 || !(origin || translation || rotation || scale) {
            return glyph;
        }
        let r = if rotation { p.num(g, 332, 0.0) * t } else { 0.0 };
        let mut m = if r != 0.0 { stm([r.cos(), r.sin(), -r.sin(), r.cos(), 0.0, 0.0]) } else { IDENTITY };
        if translation {
            m[4] = st(p.num(g, 322, 0.0) * t);
            m[5] = st(p.num(g, 323, 0.0) * t);
        }
        if scale {
            let (sx, sy) = ((1.0 - t) + p.num(g, 330, 1.0) * t, (1.0 - t) + p.num(g, 331, 1.0) * t);
            m = stm([m[0] * sx, m[1] * sx, m[2] * sy, m[3] * sy, m[4], m[5]]);
        }
        let mut glyph = glyph;
        let (ox, oy) = (p.num(g, 328, 0.0), p.num(g, 329, 0.0));
        if origin {
            glyph[4] = st(glyph[4] + ox);
            glyph[5] = st(glyph[5] + oy);
        }
        let mut result = stm(mul(m, glyph));
        if origin {
            result[4] = st(result[4] - ox);
            result[5] = st(result[5] - oy);
        }
        result
    }

    /// `computeOpacity`.
    fn group_opacity(&self, g: usize, current: f64, t: f64) -> f64 {
        let o = self.pose.num(g, 324, 1.0);
        if self.pose.uint(g, 335, 0) & 64 != 0 { current * (1.0 - t) + o * t } else { current * o * t }
    }
}
