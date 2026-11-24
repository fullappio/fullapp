//! The text style rows FlutterFlow 7.2.44 repeats in the panels of the base widgets (evidence/parite/widgets/
//! flutterflow 24-richtext, 28-button, 30-listtile, 34-calendar, 36-audioplayer): Theme Text Style, Font Family, Font
//! Weight [| Styling], Font Size ⚙ | Text Color ⚙, Line Height ⚙ | Letter Spacing ⚙, [Text Align [| Max Lines ⚙]],
//! [Shadows and Add Shadow], [Text Overflow Replacement] — the Text widget's rows (crate::text_panel::properties) at
//! the same distances: from the first field's top `t`, the rows 63, 127, 191, 258 and 321 under it.
//!
//! The rows edit a Text-like `WidgetProps` (its style, `button()` font group, colour, align, max lines, shadows,
//! overflow); a widget keeping its text style elsewhere (a ListTile's title, an AudioPlayer's) edits a copy
//! (`look_props`, `set_look`). Each block has its own `salt`: two blocks in one panel don't share their lists.

use crate::bindings::{Bindings, Choice};
use crate::model::{ColorRef, TextLook, Theme, VarType, WidgetProps};
use crate::text_panel as tp;
use egui::{pos2, vec2, Align2, Id, Rect, Ui};

pub const FIELD: f32 = 32.0;
pub const HALF: f32 = 132.0;
pub const GAP: f32 = 12.0;

/// What the block shows.
#[derive(Clone, Copy)]
pub struct Rows {
    /// Styling (italic, underline, strikethrough) beside Font Weight.
    pub styling: bool,
    /// Text Align (and Max Lines ⚙ beside it when `max_lines`).
    pub align: bool,
    pub max_lines: bool,
    pub shadows: bool,
    pub overflow: bool,
    /// The colour shown while unset.
    pub color: &'static str,
    /// The ⚙ keys of Font Size, Text Color, Line Height, Letter Spacing, Max Lines (None: no ⚙).
    pub keys: [Option<&'static str>; 5],
}

impl Rows {
    pub const TEXT_KEYS: [Option<&'static str>; 5] = [Some("font_size"), Some("color"), Some("line_height"), Some("letter_spacing"), Some("max_lines")];
}

/// A block's own id: the node's with the block's salt (title, subtitle…).
pub fn block_id(node: u64, salt: u64) -> u64 { node ^ (salt.wrapping_mul(0x9E37_79B9_7F4A_7C15)) }

/// The rows from the first field's top `t` (Theme Text Style's box; its label 22 over it); the bottom of the last
/// control.
#[allow(clippy::too_many_arguments)]
pub fn draw(ui: &mut Ui, x: f32, w: f32, t: f32, node: u64, salt: u64, p: &mut WidgetProps, theme: &Theme, bindings: &mut Bindings, choices: &[Choice], rows: Rows) -> f32 {
    let id = block_id(node, salt);
    let right = x + HALF + GAP;
    tp::label(ui, x, t - 22.0, "Theme Text Style");
    tp::theme_style(ui, Rect::from_min_size(pos2(x, t), vec2(w, FIELD)), id, p, theme);
    let ff = t + 63.0;
    tp::label(ui, x, ff - 22.0, "Font Family");
    super::fine::font_family(ui, Rect::from_min_size(pos2(x, ff), vec2(w, FIELD)), id, p, theme);
    // Without Styling the rows are 63 apart (24-richtext/04, 36-audioplayer/05), with it as Text's.
    let (fw, fs, lh, ta) = if rows.styling { (t + 127.0, t + 191.0, t + 258.0, t + 321.0) } else { (t + 126.0, t + 189.0, t + 256.0, t + 320.0) };
    tp::label(ui, x, fw - 22.0, "Font Weight");
    if rows.styling {
        tp::label(ui, x + 168.0, fw - 21.0, "Styling");
        tp::font_weight(ui, Rect::from_min_size(pos2(x, fw), vec2(154.0, FIELD)), id, p, theme);
        tp::styling(ui, Rect::from_min_size(pos2(x + 168.0, fw), vec2(w - 168.0, FIELD)), id, p);
    } else {
        tp::font_weight(ui, Rect::from_min_size(pos2(x, fw), vec2(w, FIELD)), id, p, theme);
    }
    let mut var_label = |ui: &mut Ui, x: f32, top: f32, name: &'static str, key: Option<&'static str>, ty: VarType, bindings: &mut Bindings| {
        let l = tp::label(ui, x, top, name);
        if let Some(key) = key { tp::variable(ui, l, name, node, key, ty, bindings, choices); }
    };
    var_label(ui, x, fs - 22.0, "Font Size", rows.keys[0], VarType::Double, bindings);
    var_label(ui, right, fs - 22.0, "Text Color", rows.keys[1], VarType::Color, bindings);
    let size_r = Rect::from_min_size(pos2(x, fs), vec2(HALF, FIELD));
    if !rows.keys[0].is_some_and(|k| tp::bound_chip(ui, size_r, (id, k), bindings, k)) {
        let style_size = theme.styles.iter().find(|s| s.name == *p.style()).map(|s| s.size).unwrap_or(14.0);
        let shown = if p.font_size() > 0.0 { p.font_size() } else { style_size };
        if let Some(v) = tp::number(ui, size_r, Id::new(("rows-font-size", id)), Some(shown)) {
            *p.font_size_mut() = v.filter(|v| *v > 0.0 && *v != style_size).unwrap_or(0.0);
        }
    }
    let color_r = Rect::from_min_size(pos2(right, fs), vec2(HALF, FIELD));
    if !rows.keys[1].is_some_and(|k| tp::bound_chip(ui, color_r, (id, k), bindings, k)) {
        let default = default_color(rows.color);
        let mut c = if *p.color() == ColorRef::None { default.clone() } else { p.color().clone() };
        let clear = c != default;
        if super::fine::color(ui, color_r, Id::new(("rows-color", id)), &mut c, theme, default.clone(), clear) {
            *p.color_mut() = if c == default { ColorRef::None } else { c };
        }
    }
    var_label(ui, x, lh - 22.0, "Line Height", rows.keys[2], VarType::Double, bindings);
    var_label(ui, right, lh - 22.0, "Letter Spacing", rows.keys[3], VarType::Double, bindings);
    let lr = Rect::from_min_size(pos2(x, lh), vec2(HALF, FIELD));
    if !rows.keys[2].is_some_and(|k| tp::bound_chip(ui, lr, (id, k), bindings, k)) {
        let v = p.button().line_height;
        if let Some(v) = tp::number(ui, lr, Id::new(("rows-line-height", id)), (v > 0.0).then_some(v)) { p.button_mut().line_height = v.unwrap_or(0.0).max(0.0); }
    }
    let sr = Rect::from_min_size(pos2(right, lh), vec2(HALF, FIELD));
    if !rows.keys[3].is_some_and(|k| tp::bound_chip(ui, sr, (id, k), bindings, k)) {
        let v = p.button().letter_spacing;
        if let Some(v) = tp::number(ui, sr, Id::new(("rows-letter-spacing", id)), (v != 0.0).then_some(v)) { p.button_mut().letter_spacing = v.unwrap_or(0.0); }
    }
    let mut bottom = lh + FIELD;
    if rows.align {
        tp::label(ui, x, ta - 22.0, "Text Align");
        tp::text_align(ui, Rect::from_min_size(pos2(x, ta), vec2(HALF, FIELD)), id, p);
        if rows.max_lines {
            var_label(ui, right, ta - 22.0, "Max Lines", rows.keys[4], VarType::Integer, bindings);
            let mr = Rect::from_min_size(pos2(right, ta), vec2(HALF, FIELD));
            if !rows.keys[4].is_some_and(|k| tp::bound_chip(ui, mr, (id, k), bindings, k)) {
                let v = p.max_lines();
                if let Some(v) = tp::number(ui, mr, Id::new(("rows-max-lines", id)), (v > 0).then_some(v as f32)) {
                    *p.max_lines_mut() = v.map(|v| v.max(0.0).round() as _).unwrap_or(0);
                }
            }
        }
        bottom = ta + FIELD;
    }
    if rows.shadows {
        // Add Shadow 52 under the last row (44 under Text Align): Shadows' title over it (28-button/03).
        let shadows_top = bottom + if rows.align { 44.0 } else { 52.0 };
        ui.painter().text(pos2(x, shadows_top - 28.0), Align2::LEFT_TOP, "Shadows", crate::setup_kit::semibold(13.0), tp_text());
        let mut remove = None;
        let count = p.button().text_shadows.len();
        for i in 0..count {
            let card = Rect::from_min_size(pos2(x, shadows_top + i as f32 * (tp::shadow_card_height() + 9.0)), vec2(w, tp::shadow_card_height()));
            if tp::shadow_card(ui, card, id, i, p, theme) { remove = Some(i); }
        }
        if let Some(i) = remove {
            p.button_mut().text_shadows.remove(i);
            let colors = &mut p.button_mut().text_shadow_colors;
            if i < colors.len() { colors.remove(i); }
        }
        let add_top = shadows_top + count as f32 * (tp::shadow_card_height() + 9.0);
        if tp::outlined(ui, Rect::from_min_size(pos2(x, add_top), vec2(HALF + 1.0, FIELD)), Id::new(("rows-add-shadow", id)), "Add Shadow").clicked() {
            let b = p.button_mut();
            let n = b.text_shadows.len();
            b.text_shadow_colors.resize(n, ColorRef::None);
            b.text_shadows.push([2.0, 2.0, 2.0]);
            b.text_shadow_colors.push(ColorRef::theme("Secondary Text"));
        }
        bottom = add_top + FIELD;
    }
    if rows.overflow {
        // The label 12 under the control above, the list 19 under the label's capitals.
        let cap = bottom + 12.0;
        tp::label(ui, x, cap - 3.0, "Text Overflow Replacement");
        let or = Rect::from_min_size(pos2(x, cap + 19.0), vec2(w, FIELD));
        let shown = p.text_overflow().map(|m| if m == crate::model::TextOverflowMode::Ellipsis { "Ellipsis (...)" } else { m.label() }).unwrap_or("Unspecified");
        let options = ["Unspecified", "Clip", "Ellipsis (...)", "Fade", "Visible"];
        if let Some(i) = super::fine::select(ui, or, Id::new(("rows-overflow", id)), shown, &options) {
            *p.text_overflow_mut() = if i == 0 { None } else { Some(crate::model::TextOverflowMode::ALL[i - 1]) };
        }
        bottom = or.bottom();
    }
    bottom
}

fn tp_text() -> egui::Color32 { crate::app_details::TEXT }

/// The colour a block shows unset: a theme colour by its name, « White » the white a Button's text has.
pub fn default_color(name: &str) -> ColorRef {
    if name == "White" { ColorRef::Custom([255, 255, 255, 255]) } else { ColorRef::theme(name) }
}

/// A TextLook as the Text-like props the rows edit.
pub fn look_props(look: &TextLook) -> WidgetProps {
    let mut p = WidgetProps::default();
    *p.style_mut() = look.style.clone();
    let b = p.button_mut();
    b.font_family = look.family.clone();
    b.font_weight = look.weight;
    b.strikethrough = look.strike;
    b.line_height = look.line_height;
    b.letter_spacing = look.letter_spacing;
    b.text_shadows = look.shadows.clone();
    *p.italic_mut() = look.italic;
    *p.underline_mut() = look.underline;
    *p.font_size_mut() = look.size;
    *p.color_mut() = look.color.clone();
    *p.text_align_mut() = look.align;
    *p.text_overflow_mut() = look.overflow;
    p
}

/// The rows' edits written back to the TextLook (only what changed, so a look nothing touched stays equal).
pub fn set_look(look: &mut TextLook, p: &WidgetProps) {
    let b = p.button();
    let next = TextLook {
        style: p.style().clone(), family: b.font_family.clone(), weight: if p.bold() { 600 } else { b.font_weight }, italic: p.italic(), underline: p.underline(),
        strike: b.strikethrough, size: p.font_size(), color: p.color().clone(), line_height: b.line_height, letter_spacing: b.letter_spacing,
        align: p.text_align(), shadows: b.text_shadows.clone(), overflow: p.text_overflow(),
    };
    if next != *look { *look = next; }
}
