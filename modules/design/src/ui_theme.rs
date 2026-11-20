//! The Theme tab of the left panel, laid out as the original's (captures in
//! shots/original/theme, MECHANICS.md §17): Preset Themes (a list of the 15 presets with their
//! two colour dots, "Generated Theme" first, "Custom" once edited), Assets, Fonts (primary,
//! secondary, mono, each with a searchable font list), Colors (Light / Dark) in four groups
//! (Brand 12, Surfaces & Content 12, Status 8, Utility 2) with a colour picker, the Spacing /
//! Corner Radius / Text Size sliders with their word ("Tight", "Subtle", "1.0x"), then the
//! Spacing, Radii, Typography and Shadows constants.

use egui::{pos2, vec2, Align2, Color32, CornerRadius, Id, Rect, Sense, Stroke, StrokeKind, Ui};

use crate::app::{pal, App};
use crate::icons;
use crate::model::Design;
use crate::theme::{self, parse_hex, FontRole, Theme};

// colours measured on the original's panel
const LINE: Color32 = Color32::from_rgb(0xE1, 0xE2, 0xE2);
const BORDER: Color32 = Color32::from_rgb(0xE7, 0xE8, 0xE8);
const LABEL: Color32 = Color32::from_rgb(0x46, 0x46, 0x46);
const COUNT: Color32 = Color32::from_rgb(0x9A, 0x9A, 0x9A);
const CHEVRON: Color32 = Color32::from_rgb(0xA1, 0xA1, 0xA1);
const FIELD_CHEVRON: Color32 = Color32::from_rgb(0xB3, 0xB3, 0xB3);
const PCT: Color32 = Color32::from_rgb(0xAE, 0xAE, 0xAE);
const RIGHT_GREY: Color32 = Color32::from_rgb(0x9D, 0x9D, 0x9D);
const SWATCH_RING: Color32 = Color32::from_rgb(0xD6, 0xD6, 0xDF);
const CHIP: Color32 = Color32::from_rgb(0xF4, 0xF4, 0xF4);
const KNOB_RING: Color32 = Color32::from_rgb(0x46, 0x46, 0x46);
/// where fields start, from the panel's content edge (label column)
const FIELD_X: f32 = 85.0;

/// The token groups of the Colors section, in the original's order.
pub const COLOR_GROUPS: [(&str, &[&str]); 4] = [
    (
        "Brand",
        &["primary", "on_primary", "primary_container", "on_primary_container", "secondary", "on_secondary", "secondary_container", "on_secondary_container", "accent", "on_accent", "accent_container", "on_accent_container"],
    ),
    (
        "Surfaces & Content",
        &["background", "on_background", "secondary_background", "surface", "on_surface", "surface_variant", "on_surface_variant", "primary_text", "secondary_text", "hint", "outline", "divider"],
    ),
    ("Status", &["success", "on_success", "warning", "on_warning", "error", "on_error", "info", "on_info"]),
    ("Utility", &["transparent", "full_contrast"]),
];

/// The fonts the original lists first in its font menu, then every family it offers.
const TOP_FONTS: [&str; 13] = ["Inter", "Roboto", "Open Sans", "Lato", "Poppins", "Montserrat", "Noto Sans", "Source Sans 3", "Merriweather", "Work Sans", "Sora", "JetBrains Mono", "Geist"];

pub fn all_fonts() -> Vec<&'static str> {
    let mut v: Vec<&'static str> = TOP_FONTS.to_vec();
    v.extend(include_str!("../data/google_fonts.txt").lines().map(|l| l.trim()).filter(|l| !l.is_empty() && !TOP_FONTS.contains(l)));
    v
}

pub const WEIGHTS: [(u16, &str); 9] = [
    (100, "100 - Thin"),
    (200, "200 - Extra Light"),
    (300, "300 - Light"),
    (400, "400 - Regular"),
    (500, "500 - Medium"),
    (600, "600 - Semi Bold"),
    (700, "700 - Bold"),
    (800, "800 - Extra Bold"),
    (900, "900 - Black"),
];

/// "Primary Container" from "primary_container".
pub fn token_title(t: &str) -> String {
    t.split('_').map(|w| w[..1].to_uppercase() + &w[1..]).collect::<Vec<_>>().join(" ")
}

/// What the Preset Themes field says: "Generated Theme" while the design has the theme it was
/// made with, a preset's name while it has exactly that preset, else "Custom".
pub fn preset_label(d: &Design) -> String {
    if theme::same_values(&d.theme, d.generated_theme.as_ref().unwrap_or(&d.theme)) {
        return "Generated Theme".into();
    }
    theme::presets().into_iter().find(|p| theme::same_values(&d.theme, p)).map(|p| p.name).unwrap_or_else(|| "Custom".into())
}

struct Look {
    text: Color32,
    label: Color32,
    panel: Color32,
    hover: Color32,
    border: Color32,
    line: Color32,
}

fn look(ui: &Ui) -> Look {
    let p = pal(ui.visuals().dark_mode);
    if ui.visuals().dark_mode {
        Look { text: p.text, label: p.weak, panel: p.panel, hover: p.hover, border: p.field_border, line: p.border }
    } else {
        Look { text: crate::ui_left::C_TEXT, label: LABEL, panel: p.panel, hover: p.hover, border: BORDER, line: LINE }
    }
}

/// The whole-width line between sections.
fn sep_line(ui: &Ui, y: f32) {
    let full = ui.max_rect();
    let lk = look(ui);
    ui.painter().line_segment([pos2(full.min.x - 10.0, y + 0.5), pos2(full.max.x + 10.0, y + 0.5)], Stroke::new(1.0, lk.line));
}

/// A section header ("Fonts (3)" and its chevron), 25 px under the line above it. Returns
/// whether it is open; a closed one ends 24 px under its title, at the next line.
fn header(ui: &mut Ui, id: &str, title: &str, count: Option<usize>, default_open: bool, first: bool) -> bool {
    let key = Id::new(("theme_section", id));
    let mut open = ui.data(|d| d.get_temp::<bool>(key)).unwrap_or(default_open);
    let lk = look(ui);
    let full = ui.max_rect();
    let top = ui.cursor().min.y;
    if !first {
        sep_line(ui, top);
    }
    // the first title sits 14 px under the tabs' gap (y 150 in the original), the others 25 px
    // under their line
    let above = if first { 14.0 } else { 25.0 };
    let (r, resp) = ui.allocate_exact_size(vec2(full.width(), above + 12.0), Sense::click());
    let cy = r.min.y + above;
    let g = ui.painter().layout_no_wrap(title.to_string(), icons::ui_font(11.5, 500), lk.text);
    let tw = g.size().x;
    ui.painter().galley(pos2(r.min.x, cy - g.size().y / 2.0), g, lk.text);
    if let Some(n) = count {
        ui.painter().text(pos2(r.min.x + tw + 4.0, cy), Align2::LEFT_CENTER, format!("({n})"), icons::ui_font(11.5, 400), COUNT);
    }
    icons::lucide(ui.painter(), pos2(full.min.x + 233.0, cy), 12.0, if open { "chevron-down" } else { "chevron-right" }, CHEVRON);
    if resp.clicked() {
        open = !open;
        ui.data_mut(|d| d.insert_temp(key, open));
    }
    if !open {
        ui.add_space(12.0);
    }
    open
}

/// A label at the left of a 30 px row, cut with "…" to the label column.
fn row_label(ui: &Ui, r: Rect, text: &str, x: f32, max_w: f32) {
    let lk = look(ui);
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_string(), icons::ui_font(11.5, 400), lk.label);
    job.wrap.max_width = max_w;
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    job.wrap.overflow_character = Some('…');
    let g = ui.painter().layout_job(job);
    ui.painter().galley(pos2(r.min.x + x, r.center().y - g.size().y / 2.0), g, lk.label);
}

/// A bordered 30 px field box.
fn field_box(ui: &Ui, r: Rect, hovered: bool) {
    let lk = look(ui);
    ui.painter().rect_filled(r, 8, if hovered { lk.hover } else { lk.panel });
    ui.painter().rect_stroke(r, 8, Stroke::new(1.0, lk.border), StrokeKind::Inside);
}

/// A dropdown-looking field with its text; returns the click response.
fn drop_field(ui: &mut Ui, r: Rect, id: Id, text: &str) -> egui::Response {
    let resp = ui.interact(r, id, Sense::click());
    field_box(ui, r, resp.hovered());
    let lk = look(ui);
    ui.painter().text(pos2(r.min.x + 11.0, r.center().y - 0.5), Align2::LEFT_CENTER, text, icons::ui_font(11.5, 400), lk.text);
    icons::lucide(ui.painter(), pos2(r.max.x - 16.0, r.center().y), 11.0, "chevron-down", FIELD_CHEVRON);
    resp
}

/// A small checkerboard (transparent colours), clipped to `r`.
fn checker(ui: &Ui, r: Rect) {
    let p = ui.painter().with_clip_rect(r);
    p.rect_filled(r, 0, Color32::WHITE);
    let s = 4.0;
    let mut y = r.min.y;
    let mut row = 0;
    while y < r.max.y {
        let mut x = r.min.x + if row % 2 == 0 { 0.0 } else { s };
        while x < r.max.x {
            p.rect_filled(Rect::from_min_size(pos2(x, y), vec2(s, s)), 0, Color32::from_gray(0xD9));
            x += 2.0 * s;
        }
        y += s;
        row += 1;
    }
}

/// "#RRGGBB" or "#RRGGBBAA" as straight (not premultiplied) red, green, blue, alpha.
pub fn rgba_of(hex: &str) -> [u8; 4] {
    let h = hex.trim().trim_start_matches('#');
    let byte = |i: usize| u8::from_str_radix(h.get(i..i + 2).unwrap_or("00"), 16).unwrap_or(0);
    match h.len() {
        8 => [byte(0), byte(2), byte(4), byte(6)],
        6 => [byte(0), byte(2), byte(4), 255],
        _ => parse_hex(hex).map(|c| c.to_srgba_unmultiplied()).unwrap_or([0, 0, 0, 0]),
    }
}

/// "#RRGGBB" when opaque, else "#RRGGBBAA" (the original's notation).
pub fn hex_of(c: [u8; 4]) -> String {
    if c[3] == 255 {
        format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2])
    } else {
        format!("#{:02X}{:02X}{:02X}{:02X}", c[0], c[1], c[2], c[3])
    }
}

/// The swatch: the colour, or for a see-through one the solid colour on its left half and
/// the colour over a checkerboard on its right half (as the original draws it).
fn swatch(ui: &Ui, sw: Rect, c: [u8; 4]) {
    let solid = Color32::from_rgb(c[0], c[1], c[2]);
    if c[3] < 255 {
        checker(ui, Rect::from_min_max(pos2(sw.center().x, sw.min.y), sw.max));
        ui.painter().with_clip_rect(Rect::from_min_max(sw.min, pos2(sw.center().x, sw.max.y))).rect_filled(sw, 4, solid);
        ui.painter().with_clip_rect(Rect::from_min_max(pos2(sw.center().x, sw.min.y), sw.max)).rect_filled(sw, 4, Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3]));
    } else {
        ui.painter().rect_filled(sw, 4, solid);
    }
    ui.painter().rect_stroke(sw, 4, Stroke::new(1.0, SWATCH_RING), StrokeKind::Inside);
}

/// The colour field: swatch, #RRGGBB, opacity %.
fn color_field(ui: &mut Ui, r: Rect, id: Id, c: [u8; 4]) -> egui::Response {
    let resp = ui.interact(r, id, Sense::click());
    field_box(ui, r, false);
    let lk = look(ui);
    swatch(ui, Rect::from_min_size(pos2(r.min.x + 7.0, r.center().y - 8.0), vec2(16.0, 16.0)), c);
    ui.painter().text(pos2(r.min.x + 32.0, r.center().y + 0.5), Align2::LEFT_CENTER, format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2]), icons::ui_font(11.5, 400), lk.text);
    let pct = (c[3] as f32 / 255.0 * 100.0).round() as i32;
    ui.painter().text(pos2(r.max.x - 7.0, r.center().y - 0.5), Align2::RIGHT_CENTER, format!("{pct}%"), icons::ui_font(9.5, 400), PCT);
    resp
}

/// The original's colour picker: saturation/brightness square, hue bar, opacity bar and a
/// hex row. Works on straight RGBA; returns the new colour when changed.
fn color_picker(ui: &mut Ui, key: Id, c: [u8; 4]) -> Option<[u8; 4]> {
    let from = |c: [u8; 4]| egui::ecolor::Hsva::from_srgba_unmultiplied(c);
    let mut hsva: egui::ecolor::Hsva = ui.data(|d| d.get_temp::<[f32; 4]>(key)).map(|v| egui::ecolor::Hsva::new(v[0], v[1], v[2], v[3])).unwrap_or_else(|| from(c));
    // keep the hue the person chose while the colour is grey
    if hsva.to_srgba_unmultiplied() != c {
        hsva = from(c);
    }
    let mut changed = false;
    let w = 256.0;
    // saturation / value square
    let (sq, resp) = ui.allocate_exact_size(vec2(w, 178.0), Sense::click_and_drag());
    let hue: Color32 = egui::ecolor::Hsva::new(hsva.h, 1.0, 1.0, 1.0).into();
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(sq.left_top(), Color32::WHITE);
    mesh.colored_vertex(sq.right_top(), hue);
    mesh.colored_vertex(sq.right_bottom(), hue);
    mesh.colored_vertex(sq.left_bottom(), Color32::WHITE);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(egui::Shape::mesh(mesh));
    let mut shade = egui::Mesh::default();
    shade.colored_vertex(sq.left_top(), Color32::TRANSPARENT);
    shade.colored_vertex(sq.right_top(), Color32::TRANSPARENT);
    shade.colored_vertex(sq.right_bottom(), Color32::BLACK);
    shade.colored_vertex(sq.left_bottom(), Color32::BLACK);
    shade.add_triangle(0, 1, 2);
    shade.add_triangle(0, 2, 3);
    ui.painter().add(egui::Shape::mesh(shade));
    ui.painter().rect_stroke(sq, 6, Stroke::new(1.0, Color32::from_gray(0xE4)), StrokeKind::Inside);
    if let Some(pp) = resp.interact_pointer_pos() {
        if resp.dragged() || resp.clicked() {
            hsva.s = ((pp.x - sq.min.x) / sq.width()).clamp(0.0, 1.0);
            hsva.v = 1.0 - ((pp.y - sq.min.y) / sq.height()).clamp(0.0, 1.0);
            changed = true;
        }
    }
    let knob = pos2(sq.min.x + hsva.s * sq.width(), sq.min.y + (1.0 - hsva.v) * sq.height());
    ui.painter().circle_stroke(knob, 7.0, Stroke::new(1.5, Color32::WHITE));
    ui.painter().circle_stroke(knob, 8.0, Stroke::new(0.5, Color32::from_black_alpha(90)));
    ui.add_space(18.0);
    // hue bar
    let bar = |ui: &mut Ui| -> (Rect, egui::Response) {
        let (r, resp) = ui.allocate_exact_size(vec2(w, 14.0), Sense::click_and_drag());
        (Rect::from_min_max(pos2(r.min.x + 14.0, r.center().y - 3.0), pos2(r.max.x - 14.0, r.center().y + 3.0)), resp)
    };
    let (hb, hresp) = bar(ui);
    let steps = 24;
    let mut hm = egui::Mesh::default();
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let col: Color32 = egui::ecolor::Hsva::new(t, 1.0, 1.0, 1.0).into();
        let x = hb.min.x + t * hb.width();
        hm.colored_vertex(pos2(x, hb.min.y), col);
        hm.colored_vertex(pos2(x, hb.max.y), col);
        if i > 0 {
            let k = (i * 2) as u32;
            hm.add_triangle(k - 2, k - 1, k);
            hm.add_triangle(k - 1, k, k + 1);
        }
    }
    ui.painter().add(egui::Shape::mesh(hm));
    if let Some(pp) = hresp.interact_pointer_pos() {
        if hresp.dragged() || hresp.clicked() {
            hsva.h = ((pp.x - hb.min.x) / hb.width()).clamp(0.0, 1.0);
            changed = true;
        }
    }
    let hk = pos2(hb.min.x + hsva.h * hb.width(), hb.center().y);
    ui.painter().circle_filled(hk, 7.0, hue);
    ui.painter().circle_stroke(hk, 7.0, Stroke::new(2.0, Color32::WHITE));
    ui.add_space(6.0);
    // opacity bar
    let (ab, aresp) = bar(ui);
    checker(ui, ab);
    let solid: Color32 = egui::ecolor::Hsva::new(hsva.h, hsva.s, hsva.v, 1.0).into();
    let mut am = egui::Mesh::default();
    am.colored_vertex(ab.left_top(), Color32::TRANSPARENT);
    am.colored_vertex(ab.right_top(), solid);
    am.colored_vertex(ab.right_bottom(), solid);
    am.colored_vertex(ab.left_bottom(), Color32::TRANSPARENT);
    am.add_triangle(0, 1, 2);
    am.add_triangle(0, 2, 3);
    ui.painter().add(egui::Shape::mesh(am));
    if let Some(pp) = aresp.interact_pointer_pos() {
        if aresp.dragged() || aresp.clicked() {
            hsva.a = ((pp.x - ab.min.x) / ab.width()).clamp(0.0, 1.0);
            changed = true;
        }
    }
    let ak = pos2(ab.min.x + hsva.a * ab.width(), ab.center().y);
    ui.painter().circle_filled(ak, 7.0, solid);
    ui.painter().circle_stroke(ak, 7.0, Stroke::new(2.0, Color32::WHITE));
    ui.add_space(12.0);
    // hex row
    let (hr, _) = ui.allocate_exact_size(vec2(w, 29.0), Sense::hover());
    field_box(ui, hr, false);
    let now = hsva.to_srgba_unmultiplied();
    swatch(ui, Rect::from_min_size(pos2(hr.min.x + 7.0, hr.center().y - 8.0), vec2(16.0, 16.0)), now);
    let tkey = key.with("hex");
    let mut text = ui.data(|d| d.get_temp::<String>(tkey)).unwrap_or_else(|| format!("#{:02X}{:02X}{:02X}", now[0], now[1], now[2]));
    let inner = Rect::from_min_max(pos2(hr.min.x + 32.0, hr.min.y + 1.0), pos2(hr.max.x - 40.0, hr.max.y - 1.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let te = child.add(egui::TextEdit::singleline(&mut text).id(tkey.with("edit")).frame(false).font(icons::ui_font(11.5, 400)).desired_width(inner.width()).margin(vec2(0.0, 0.0)));
    if te.changed() {
        let t = text.trim().trim_start_matches('#');
        if t.len() == 6 && t.chars().all(|c| c.is_ascii_hexdigit()) {
            let rgb = rgba_of(t);
            let a = hsva.a;
            hsva = from([rgb[0], rgb[1], rgb[2], 255]);
            hsva.a = a;
            changed = true;
        }
    }
    if te.has_focus() {
        ui.data_mut(|d| d.insert_temp(tkey, text));
    } else {
        ui.data_mut(|d| d.remove::<String>(tkey));
    }
    ui.painter().text(pos2(hr.max.x - 7.0, hr.center().y - 0.5), Align2::RIGHT_CENTER, format!("{}%", (hsva.a * 100.0).round() as i32), icons::ui_font(9.5, 400), PCT);
    ui.data_mut(|d| d.insert_temp(key, [hsva.h, hsva.s, hsva.v, hsva.a]));
    if changed {
        Some(hsva.to_srgba_unmultiplied())
    } else {
        None
    }
}

/// The original's slider: 6 px #E1E2E2 track, filled #464646 up to a 16 px knob (#F4F4F4,
/// 2 px #464646 ring). Value 0..1; returns it while dragged or clicked.
fn slider(ui: &mut Ui, id: Id, v: f32) -> Option<f32> {
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(w, 18.0), Sense::hover());
    let resp = ui.interact(r, id, Sense::click_and_drag());
    let x0 = r.min.x + 1.0;
    let x1 = r.max.x - 1.0;
    let mut out = None;
    if let Some(pp) = resp.interact_pointer_pos() {
        if resp.dragged() || resp.clicked() {
            out = Some(((pp.x - x0) / (x1 - x0)).clamp(0.0, 1.0));
        }
    }
    let t = out.unwrap_or(v).clamp(0.0, 1.0);
    let kx = x0 + (x1 - x0) * t;
    let y = r.center().y;
    let track = Rect::from_min_max(pos2(x0, y - 3.0), pos2(x1, y + 3.0));
    ui.painter().rect_filled(track, 3, LINE);
    ui.painter().rect_filled(Rect::from_min_max(track.min, pos2(kx, track.max.y)), 3, KNOB_RING);
    // knob 15 px across (measured x 63..77 around the centre 70)
    ui.painter().circle_filled(pos2(kx, y), 6.5, CHIP);
    ui.painter().circle_stroke(pos2(kx, y), 6.5, Stroke::new(1.5, KNOB_RING));
    out
}

/// The grey chip at the right above a slider ("Tight", "1.0x"), Geist Mono.
fn chip(ui: &mut Ui, text: &str) {
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(w, 19.0), Sense::hover());
    let g = ui.painter().layout_no_wrap(text.to_string(), crate::icons::ui_mono(10.5), LABEL);
    let cr = Rect::from_min_max(pos2(r.max.x - g.size().x - 14.0, r.min.y), r.max);
    ui.painter().rect_filled(cr, 4, CHIP);
    ui.painter().galley(pos2(cr.min.x + 7.0, cr.center().y - g.size().y / 2.0), g, LABEL);
}

/// A label + number field row (the constants), 30 px, 8 px apart.
fn num_row(ui: &mut Ui, id: Id, label: &str, label_x: f32, field_x: f32, v: f32) -> Option<f32> {
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(w, 30.0), Sense::hover());
    row_label(ui, r, label, label_x, field_x - label_x - 6.0);
    let fr = Rect::from_min_max(pos2(r.min.x + field_x, r.min.y), r.max);
    let out = number_box(ui, fr, id, v);
    ui.add_space(8.0);
    out
}

fn trim(v: f32) -> String {
    if (v - v.round()).abs() < 0.001 {
        format!("{:.0}", v)
    } else {
        format!("{:.2}", v).trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

fn number_box(ui: &mut Ui, fr: Rect, id: Id, v: f32) -> Option<f32> {
    field_box(ui, fr, false);
    let lk = look(ui);
    let mut text = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_else(|| trim(v));
    let inner = Rect::from_min_max(pos2(fr.min.x + 10.0, fr.min.y + 1.0), pos2(fr.max.x - 8.0, fr.max.y - 1.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let te = child.add(egui::TextEdit::singleline(&mut text).id(id.with("edit")).frame(false).font(icons::ui_font(11.5, 400)).text_color(lk.text).desired_width(inner.width()).margin(vec2(0.0, 0.0)));
    let mut out = None;
    if te.changed() {
        if let Ok(n) = text.trim().replace(',', ".").parse::<f32>() {
            if (n - v).abs() > 1e-4 {
                out = Some(n);
            }
        }
    }
    if te.has_focus() {
        ui.data_mut(|d| d.insert_temp(id, text));
    } else {
        ui.data_mut(|d| d.remove::<String>(id));
    }
    out
}

fn popup_frame(ui: &Ui) -> egui::Frame {
    let lk = look(ui);
    egui::Frame::new()
        .fill(lk.panel)
        .stroke(Stroke::new(1.0, lk.border))
        .corner_radius(8)
        .inner_margin(egui::Margin::same(4))
        .shadow(egui::epaint::Shadow { offset: [0, 4], blur: 16, spread: 0, color: Color32::from_black_alpha(22) })
}

impl App {
    pub fn theme_ui(&mut self, ui: &mut Ui, snap: &Design) {
        let mut th = snap.theme.clone();
        let mut dark = snap.dark;
        let mut gen_pick = false;
        let lk = look(ui);
        let w = ui.available_width();
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);

        // ---------------------------------------------------------------- Preset Themes
        let presets = theme::presets();
        if header(ui, "presets", "Preset Themes", Some(presets.len()), true, true) {
            ui.add_space(13.0);
            let label = preset_label(snap);
            let (r, _) = ui.allocate_exact_size(vec2(w, 30.0), Sense::hover());
            let resp = drop_field(ui, r, Id::new("theme_preset_field"), &label);
            egui::Popup::menu(&resp).width(w).gap(4.0).frame(popup_frame(ui)).show(|ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                let mut rows: Vec<(String, Option<Theme>)> = Vec::new();
                let original = snap.generated_theme.as_ref().unwrap_or(&snap.theme);
                rows.push(("Generated Theme".into(), Some(original.clone())));
                for p in &presets {
                    rows.push((p.name.clone(), Some(p.clone())));
                }
                for (name, t) in rows {
                    let (rr, rresp) = ui.allocate_exact_size(vec2(w - 8.0, 28.0), Sense::click());
                    let on = name == label;
                    if on || rresp.hovered() {
                        ui.painter().rect_filled(rr, 6, lk.hover);
                    }
                    if on {
                        icons::lucide(ui.painter(), pos2(rr.min.x + 16.0, rr.center().y), 11.0, "check", lk.text);
                    }
                    if let Some(t) = &t {
                        for (k, tok) in ["primary", "secondary"].iter().enumerate() {
                            let c = t.color(tok, false).map(|c| Color32::from_rgb(c.r(), c.g(), c.b())).unwrap_or(Color32::GRAY);
                            ui.painter().circle_filled(pos2(rr.min.x + 39.0 + k as f32 * 12.0, rr.center().y), 5.5, c);
                        }
                    }
                    ui.painter().text(pos2(rr.min.x + 68.0, rr.center().y - 0.5), Align2::LEFT_CENTER, &name, icons::ui_font(11.5, 400), lk.text);
                    if rresp.clicked() {
                        if let Some(t) = t {
                            th = t;
                            gen_pick = name == "Generated Theme";
                        }
                        ui.close();
                    }
                }
            });
            ui.add_space(22.0);
        }

        // ---------------------------------------------------------------- Assets
        if header(ui, "assets", "Assets", Some(0), false, false) {
            ui.add_space(4.0);
            let (r, _) = ui.allocate_exact_size(vec2(w, 18.0), Sense::hover());
            ui.painter().text(pos2(r.min.x, r.center().y), Align2::LEFT_CENTER, "No assets yet.", icons::ui_font(11.5, 400), COUNT);
            ui.add_space(14.0);
        }

        // ---------------------------------------------------------------- Fonts
        if header(ui, "fonts", "Fonts", Some(3), true, false) {
            ui.add_space(16.0);
            for role in [FontRole::Primary, FontRole::Secondary, FontRole::Mono] {
                let (r, _) = ui.allocate_exact_size(vec2(w, 30.0), Sense::hover());
                row_label(ui, r, role.label(), 0.0, FIELD_X - 6.0);
                let fr = Rect::from_min_max(pos2(r.min.x + FIELD_X, r.min.y), r.max);
                let fam = th.font_for(role).to_string();
                let resp = drop_field(ui, fr, Id::new(("theme_font", role.label())), &fam);
                if let Some(pick) = font_menu(ui, &resp, role.label(), &fam) {
                    *th.font_mut(role) = pick;
                }
                ui.add_space(8.0);
            }
            ui.add_space(18.0);
        }

        // ---------------------------------------------------------------- Colors
        let title = if dark { "Colors (Dark)" } else { "Colors (Light)" };
        if header(ui, "colors", title, Some(theme::COLOR_TOKENS.len()), true, false) {
            for (gi, (gname, toks)) in COLOR_GROUPS.iter().enumerate() {
                ui.add_space(if gi == 0 { 18.0 } else { 10.0 });
                let (gr, _) = ui.allocate_exact_size(vec2(w, 14.0), Sense::hover());
                ui.painter().text(pos2(gr.min.x, gr.center().y), Align2::LEFT_CENTER, *gname, icons::ui_font(11.0, 500), lk.text);
                ui.painter().text(pos2(gr.max.x, gr.center().y), Align2::RIGHT_CENTER, toks.len().to_string(), icons::ui_font(11.0, 400), RIGHT_GREY);
                ui.add_space(13.0);
                for tok in toks.iter() {
                    let (r, _) = ui.allocate_exact_size(vec2(w, 30.0), Sense::hover());
                    row_label(ui, r, &token_title(tok), 0.0, FIELD_X - 6.0);
                    let fr = Rect::from_min_max(pos2(r.min.x + FIELD_X, r.min.y), r.max);
                    let set = if dark { &th.dark } else { &th.light };
                    let c = set.iter().find(|(k, _)| k == tok).map(|(_, v)| rgba_of(v)).unwrap_or([0, 0, 0, 0]);
                    let id = Id::new(("theme_color", *tok, dark));
                    let resp = color_field(ui, fr, id, c);
                    egui::Popup::menu(&resp)
                        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                        .align(egui::RectAlign::TOP_START)
                        .gap(2.0)
                        .width(278.0)
                        .frame(popup_frame(ui).inner_margin(egui::Margin::same(11)))
                        .show(|ui| {
                            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                            if let Some(nc) = color_picker(ui, id.with("picker"), c) {
                                th.set_color(tok, dark, hex_of(nc));
                            }
                        });
                    ui.add_space(8.0);
                }
                ui.add_space(0.0);
            }
            ui.add_space(19.0);
        }

        // ---------------------------------------------------------------- sliders
        if header(ui, "spacing", "Spacing", None, true, false) {
            ui.add_space(11.0);
            let v = th.spacing_value();
            chip(ui, theme::step_label(v, false));
            ui.add_space(5.0);
            if let Some(nv) = slider(ui, Id::new("theme_spacing_slider"), v) {
                th.set_spacing_value(nv);
            }
            ui.add_space(20.0);
        }
        if header(ui, "radius", "Corner Radius", None, true, false) {
            ui.add_space(11.0);
            let v = th.radius_value;
            chip(ui, theme::step_label(v, true));
            ui.add_space(5.0);
            if let Some(nv) = slider(ui, Id::new("theme_radius_slider"), v) {
                th.set_radius_value(nv);
            }
            ui.add_space(20.0);
        }
        if header(ui, "textsize", "Text Size", None, true, false) {
            ui.add_space(11.0);
            chip(ui, &format!("{:.1}x", th.text_scale));
            ui.add_space(5.0);
            if let Some(nv) = slider(ui, Id::new("theme_text_slider"), theme::text_slider_pos(th.text_scale)) {
                th.set_text_scale(((0.5 + 1.5 * nv) * 100.0).round() / 100.0);
            }
            ui.add_space(20.0);
        }

        // ---------------------------------------------------------------- constants
        let spacing = th.spacing_scale();
        if header(ui, "spacing_consts", "Spacing Constants", Some(spacing.len()), false, false) {
            ui.add_space(16.0);
            let mut sp = spacing.clone();
            let mut ch = false;
            for (k, v) in sp.iter_mut() {
                if let Some(n) = num_row(ui, Id::new(("theme_sp", k.as_str())), k, 0.0, FIELD_X, *v) {
                    *v = n.max(0.0);
                    ch = true;
                }
            }
            if ch {
                th.spacing = sp;
            }
            ui.add_space(19.0);
        }
        let radii = th.radius_scale();
        if header(ui, "radii_consts", "Radii Constants", Some(radii.len()), false, false) {
            ui.add_space(16.0);
            let mut rd = radii.clone();
            let mut ch = false;
            for (k, v) in rd.iter_mut() {
                if let Some(n) = num_row(ui, Id::new(("theme_rd", k.as_str())), k, 0.0, FIELD_X, *v) {
                    *v = n.max(0.0);
                    ch = true;
                }
            }
            if ch {
                th.radii = rd;
            }
            ui.add_space(19.0);
        }
        if header(ui, "typo_consts", "Typography Constants", Some(th.text_styles.len()), false, false) {
            ui.add_space(12.0);
            let names: Vec<String> = th.text_styles.iter().map(|(k, _)| k.clone()).collect();
            for name in names {
                let mut ts = th.text_style(&name);
                let key = Id::new(("theme_typo_open", name.as_str()));
                let open = ui.data(|d| d.get_temp::<bool>(key)).unwrap_or(false);
                let (r, resp) = ui.allocate_exact_size(vec2(w, 24.0), Sense::click());
                icons::lucide(ui.painter(), pos2(r.min.x + 4.0, r.center().y), 10.0, if open { "chevron-down" } else { "chevron-right" }, lk.label);
                ui.painter().text(pos2(r.min.x + 14.0, r.center().y - 0.5), Align2::LEFT_CENTER, &name, icons::ui_font(11.5, 400), lk.text);
                ui.painter().text(pos2(r.max.x, r.center().y - 0.5), Align2::RIGHT_CENTER, format!("{}px", trim(ts.size)), icons::ui_font(11.5, 400), RIGHT_GREY);
                if resp.clicked() {
                    ui.data_mut(|d| d.insert_temp(key, !open));
                }
                if open {
                    ui.add_space(4.0);
                    let mut ch = false;
                    // font
                    let (fr0, _) = ui.allocate_exact_size(vec2(w, 30.0), Sense::hover());
                    row_label(ui, fr0, "font", 8.0, 80.0);
                    let fr = Rect::from_min_max(pos2(fr0.min.x + 90.0, fr0.min.y), fr0.max);
                    let resp = drop_field(ui, fr, Id::new(("theme_typo_font", name.as_str())), ts.font.label());
                    egui::Popup::menu(&resp).width(fr.width()).gap(4.0).frame(popup_frame(ui)).show(|ui| {
                        for role in FontRole::ALL {
                            if ui.selectable_label(ts.font == role, role.label()).clicked() {
                                ts.font = role;
                                ch = true;
                            }
                        }
                    });
                    ui.add_space(8.0);
                    // size
                    let (sr0, _) = ui.allocate_exact_size(vec2(w, 30.0), Sense::hover());
                    row_label(ui, sr0, "size", 8.0, 80.0);
                    if let Some(n) = number_box(ui, Rect::from_min_max(pos2(sr0.min.x + 90.0, sr0.min.y), sr0.max), Id::new(("theme_typo_size", name.as_str())), ts.size) {
                        ts.size = n.clamp(1.0, 400.0);
                        ch = true;
                    }
                    ui.add_space(8.0);
                    // weight
                    let (wr0, _) = ui.allocate_exact_size(vec2(w, 30.0), Sense::hover());
                    row_label(ui, wr0, "weight", 8.0, 80.0);
                    let wl = WEIGHTS.iter().find(|(x, _)| *x == ts.weight).map(|(_, l)| l.to_string()).unwrap_or_else(|| ts.weight.to_string());
                    let wr = Rect::from_min_max(pos2(wr0.min.x + 90.0, wr0.min.y), wr0.max);
                    let resp = drop_field(ui, wr, Id::new(("theme_typo_weight", name.as_str())), &wl);
                    egui::Popup::menu(&resp).width(wr.width()).gap(4.0).frame(popup_frame(ui)).show(|ui| {
                        for (x, l) in WEIGHTS {
                            if ui.selectable_label(ts.weight == x, l).clicked() {
                                ts.weight = x;
                                ch = true;
                            }
                        }
                    });
                    ui.add_space(8.0);
                    // line height
                    let (hr0, _) = ui.allocate_exact_size(vec2(w, 30.0), Sense::hover());
                    row_label(ui, hr0, "height", 8.0, 80.0);
                    if let Some(n) = number_box(ui, Rect::from_min_max(pos2(hr0.min.x + 90.0, hr0.min.y), hr0.max), Id::new(("theme_typo_height", name.as_str())), ts.height) {
                        ts.height = n.clamp(0.5, 4.0);
                        ch = true;
                    }
                    ui.add_space(10.0);
                    if ch {
                        th.set_text_style(&name, ts);
                    }
                }
            }
            ui.add_space(22.0);
        }
        if header(ui, "shadow_consts", "Shadows Constants", Some(theme::SHADOWS.len()), false, false) {
            ui.add_space(14.0);
            for name in theme::SHADOWS {
                let key = Id::new(("theme_shadow_open", *name));
                let open = ui.data(|d| d.get_temp::<bool>(key)).unwrap_or(false);
                let (r, resp) = ui.allocate_exact_size(vec2(w, 28.0), Sense::click());
                icons::lucide(ui.painter(), pos2(r.min.x + 4.0, r.center().y), 10.0, if open { "chevron-down" } else { "chevron-right" }, lk.label);
                ui.painter().text(pos2(r.min.x + 16.0, r.center().y - 0.5), Align2::LEFT_CENTER, *name, icons::ui_font(11.5, 400), lk.text);
                if *name != "none" {
                    // a small white square wearing the shadow
                    let sq = Rect::from_min_size(pos2(r.max.x - 20.0, r.center().y - 10.0), vec2(20.0, 20.0));
                    let s = th.shadow(name);
                    if s.color.a() > 0 {
                        let sh = egui::epaint::Shadow {
                            offset: [s.dx.round().clamp(-127.0, 127.0) as i8, s.dy.round().clamp(-127.0, 127.0) as i8],
                            blur: s.blur.round().clamp(0.0, 255.0) as u8,
                            spread: s.spread.round().clamp(0.0, 255.0) as u8,
                            color: s.color,
                        };
                        ui.painter().add(sh.as_shape(sq, CornerRadius::same(3)));
                    }
                    ui.painter().rect_filled(sq, 3, Color32::WHITE);
                }
                if resp.clicked() {
                    ui.data_mut(|d| d.insert_temp(key, !open));
                }
                if open {
                    ui.add_space(6.0);
                    let mut def = th.shadow_def(name);
                    let mut ch = false;
                    let (cr0, _) = ui.allocate_exact_size(vec2(w, 30.0), Sense::hover());
                    row_label(ui, cr0, "color", 10.0, 80.0);
                    let cfr = Rect::from_min_max(pos2(cr0.min.x + 92.0, cr0.min.y), cr0.max);
                    let c = rgba_of(&def.color);
                    let cid = Id::new(("theme_shadow_color", *name));
                    let cresp = color_field_hex8(ui, cfr, cid, c);
                    egui::Popup::menu(&cresp)
                        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                        .align(egui::RectAlign::TOP_START)
                        .gap(2.0)
                        .width(278.0)
                        .frame(popup_frame(ui).inner_margin(egui::Margin::same(11)))
                        .show(|ui| {
                            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                            if let Some(nc) = color_picker(ui, cid.with("picker"), c) {
                                def.color = format!("#{:02X}{:02X}{:02X}{:02X}", nc[0], nc[1], nc[2], nc[3]);
                                ch = true;
                            }
                        });
                    ui.add_space(8.0);
                    for (label, v) in [("dx", &mut def.dx), ("dy", &mut def.dy), ("blur", &mut def.blur), ("spread", &mut def.spread)] {
                        let (r0, _) = ui.allocate_exact_size(vec2(w, 30.0), Sense::hover());
                        row_label(ui, r0, label, 10.0, 80.0);
                        if let Some(n) = number_box(ui, Rect::from_min_max(pos2(r0.min.x + 92.0, r0.min.y), r0.max), Id::new(("theme_shadow", *name, label)), *v) {
                            *v = n;
                            ch = true;
                        }
                        ui.add_space(8.0);
                    }
                    if ch {
                        th.set_shadow_def(name, def);
                    }
                }
            }
            ui.add_space(20.0);
        }
        // the bottom line under the last section
        sep_line(ui, ui.cursor().min.y);

        if th != snap.theme || dark != snap.dark {
            // fonts of a newly chosen theme start loading at once
            for role in FontRole::ALL {
                crate::gfonts::request(th.font_for(role));
            }
            let _ = gen_pick;
            if let Some(d) = self.design_mut() {
                d.theme = th;
                d.dark = dark;
            }
        }
        // keep `dark` editable from the top bar's sun / moon toggle (the original's place)
        let _ = &mut dark;
    }
}

/// A colour field that shows the full #RRGGBBAA (the shadows' colour rows).
fn color_field_hex8(ui: &mut Ui, r: Rect, id: Id, c: [u8; 4]) -> egui::Response {
    let resp = ui.interact(r, id, Sense::click());
    field_box(ui, r, false);
    let lk = look(ui);
    swatch(ui, Rect::from_min_size(pos2(r.min.x + 7.0, r.center().y - 8.0), vec2(16.0, 16.0)), c);
    let text = format!("#{:02X}{:02X}{:02X}{:02X}", c[0], c[1], c[2], c[3]);
    ui.painter().text(pos2(r.min.x + 32.0, r.center().y - 0.5), Align2::LEFT_CENTER, text, icons::ui_font(11.5, 400), lk.text);
    resp
}

/// The font menu under a font field: a search box and the families, each written in its own
/// font when it is on this computer (the first ones are fetched when the menu opens).
fn font_menu(ui: &mut Ui, resp: &egui::Response, id: &str, current: &str) -> Option<String> {
    let mut pick = None;
    let lk = look(ui);
    egui::Popup::menu(resp).width(250.0).gap(5.0).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).frame(popup_frame(ui).inner_margin(egui::Margin::same(0))).show(|ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        let key = Id::new(("font_search", id));
        let mut q: String = ui.data(|d| d.get_temp::<String>(key)).unwrap_or_default();
        let (sr, _) = ui.allocate_exact_size(vec2(250.0, 40.0), Sense::hover());
        icons::lucide(ui.painter(), pos2(sr.min.x + 22.0, sr.center().y), 12.0, "search", COUNT);
        let inner = Rect::from_min_max(pos2(sr.min.x + 38.0, sr.min.y + 8.0), pos2(sr.max.x - 10.0, sr.max.y - 8.0));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)));
        let te = child.add(
            egui::TextEdit::singleline(&mut q)
                .id(key.with("edit"))
                .frame(false)
                .hint_text(egui::RichText::new("Search fonts...").color(PCT).font(icons::ui_font(11.5, 400)))
                .font(icons::ui_font(11.5, 400))
                .desired_width(inner.width())
                .margin(vec2(0.0, 0.0)),
        );
        if resp.clicked() {
            te.request_focus();
        }
        ui.data_mut(|d| d.insert_temp(key, q.clone()));
        ui.painter().line_segment([pos2(sr.min.x, sr.max.y - 0.5), pos2(sr.max.x, sr.max.y - 0.5)], Stroke::new(1.0, lk.border));
        let ql = q.trim().to_lowercase();
        let fonts: Vec<&str> = all_fonts().into_iter().filter(|f| ql.is_empty() || f.to_lowercase().contains(&ql)).collect();
        egui::ScrollArea::vertical().id_salt(("font_list", id)).max_height(420.0).show_rows(ui, 28.0, fonts.len(), |ui, range| {
            for i in range {
                let f = fonts[i];
                let (rr, rresp) = ui.allocate_exact_size(vec2(250.0, 28.0), Sense::click());
                if rresp.hovered() {
                    ui.painter().rect_filled(rr.shrink2(vec2(4.0, 1.0)), 6, lk.hover);
                }
                if i < TOP_FONTS.len() {
                    crate::gfonts::request(f);
                }
                let font = match crate::gfonts::family_for_preview(ui.ctx(), f) {
                    Some(name) => egui::FontId::new(13.0, egui::FontFamily::Name(name.into())),
                    None => icons::ui_font(12.5, 400),
                };
                ui.painter().text(pos2(rr.min.x + 14.0, rr.center().y), Align2::LEFT_CENTER, f, font, lk.text);
                if f == current {
                    icons::lucide(ui.painter(), pos2(rr.max.x - 22.0, rr.center().y), 11.0, "check", lk.text);
                }
                if rresp.clicked() {
                    pick = Some(f.to_string());
                    ui.close();
                }
            }
        });
        if !ql.is_empty() && fonts.is_empty() {
            let (rr, _) = ui.allocate_exact_size(vec2(250.0, 28.0), Sense::hover());
            ui.painter().text(pos2(rr.min.x + 14.0, rr.center().y), Align2::LEFT_CENTER, "No fonts found", icons::ui_font(11.5, 400), COUNT);
        }
    });
    pick
}
