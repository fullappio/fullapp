use super::{icon, lucide, regular, semibold, tip_below, BODY, NOTE};
use egui::{pos2, vec2, Align2, Color32, FontId, Id, Pos2, Rect, RichText, Sense, Stroke, Ui};
use fullapp_theme::{color, Role};
use std::sync::Arc;

pub fn row(ui: &mut Ui, h: f32) -> Rect {
    let w = ui.available_width();
    ui.allocate_exact_size(vec2(w, h), Sense::hover()).0
}

pub fn space(ui: &mut Ui, h: f32) { ui.add_space(h); }

pub fn goto(ui: &mut Ui, y: f32) {
    let c = ui.cursor().top();
    if y > c { ui.add_space(y - c); }
}

pub fn block(ui: &mut Ui, w: f32, h: f32) -> Rect {
    let (r, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    r
}

pub fn horizontal<R>(ui: &mut Ui, height: f32, add: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<R> {
    let before = ui.spacing().interact_size.y;
    ui.spacing_mut().interact_size.y = height;
    let response = ui.horizontal(|ui| {
        ui.spacing_mut().interact_size.y = before;
        add(ui)
    });
    ui.spacing_mut().interact_size.y = before;
    response
}

pub fn text(ui: &Ui, at: Pos2, align: Align2, s: &str, font: FontId, color: Color32) -> Rect {
    ui.painter().text(at, align, s, font, color)
}

pub fn text_at(ui: &Ui, x: f32, y: f32, s: &str, font: FontId, color: Color32) -> Rect {
    text(ui, pos2(x, y), Align2::LEFT_CENTER, s, font, color)
}

pub fn glyph(ui: &Ui, center: Pos2, g: char, size: f32, color: Color32) -> Rect {
    ui.painter().text(center, Align2::CENTER_CENTER, g.to_string(), lucide(size), color)
}

pub fn paragraph(ui: &Ui, at: Pos2, s: &str, font: FontId, color: Color32, width: f32, line_height: f32) -> Rect {
    let mut job = egui::text::LayoutJob::simple(s.to_string(), font, color, width);
    for section in &mut job.sections { section.format.line_height = Some(line_height); }
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let rect = Rect::from_min_size(at, galley.size());
    ui.painter().galley(at, galley, color);
    rect
}

pub fn paragraph_height(ui: &Ui, s: &str, font: FontId, width: f32, line_height: f32) -> f32 {
    let mut job = egui::text::LayoutJob::simple(s.to_string(), font, color(ui, Role::FormText), width);
    for section in &mut job.sections { section.format.line_height = Some(line_height); }
    ui.fonts_mut(|f| f.layout_job(job)).size().y
}

#[allow(clippy::too_many_arguments)]
pub fn text_block(ui: &Ui, x: f32, top: f32, width: f32, s: &str, size: f32, color: Color32, line: f32) -> f32 {
    let mut job = egui::text::LayoutJob::single_section(s.to_string(), egui::TextFormat { font_id: regular(size), color, line_height: Some(line), ..Default::default() });
    job.wrap.max_width = width;
    let galley = ui.painter().layout_job(job);
    let h = galley.size().y;
    ui.painter().galley(pos2(x, top), galley, color);
    top + h
}

pub fn lines(ui: &Ui, width: f32, s: &str, size: f32) -> usize {
    let mut job = egui::text::LayoutJob::single_section(s.to_string(), egui::TextFormat { font_id: regular(size), ..Default::default() });
    job.wrap.max_width = width;
    ui.painter().layout_job(job).rows.len()
}

pub fn width(ui: &Ui, s: &str, font: FontId) -> f32 { ui.painter().layout_no_wrap(s.to_string(), font, color(ui, Role::FormText)).size().x }

pub fn wrapped(ui: &Ui, s: &str, font: FontId, color: Color32, width: f32) -> Arc<egui::Galley> {
    ui.fonts_mut(|f| f.layout(s.to_string(), font, color, width))
}

pub fn flutter_wrapped(ui: &Ui, text: &str, font: FontId, color: Color32, wrap: f32) -> Arc<egui::Galley> {
    let job = egui::text::LayoutJob::simple(text.to_string(), font.clone(), color, wrap);
    let full = ui.fonts_mut(|f| f.layout_no_wrap(text.to_string(), font.clone(), color));
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let n = chars.len();
    let glyphs = full.rows.first().map(|r| r.glyphs.as_slice()).unwrap_or_default();
    if n == 0 || text.contains('\n') || glyphs.len() != n || !wrap.is_finite() {
        return ui.fonts_mut(|f| f.layout_job(job));
    }
    let index_of = |byte: usize| chars.partition_point(|(b, _)| *b < byte);
    let mut breaks: Vec<usize> = unicode_linebreak::linebreaks(text).map(|(b, _)| index_of(b)).filter(|&i| i > 0 && i < n).collect();
    for i in 2..n {
        if chars[i - 1].1 == '/' && chars[i].1.is_ascii_digit() && !chars[i - 2].1.is_ascii_digit() && !breaks.contains(&i) { breaks.push(i); }
    }
    breaks.sort_unstable();
    let fits = |start: usize, end: usize| {
        let mut e = end;
        while e > start + 1 && chars[e - 1].1.is_whitespace() { e -= 1; }
        glyphs[e - 1].max_x() - glyphs[start].pos.x <= wrap
    };
    let mut lines = vec![];
    let mut start = 0;
    while start < n {
        if fits(start, n) { lines.push((start, n)); break; }
        let end = breaks.iter().copied().filter(|&b| b > start && fits(start, b)).last().unwrap_or_else(|| {
            let mut e = start + 1;
            while e < n && fits(start, e + 1) { e += 1; }
            e
        });
        lines.push((start, end));
        start = end;
    }
    if lines.len() == 1 { return full_with_job(&full, job); }
    let byte = |i: usize| chars.get(i).map_or(text.len(), |(b, _)| *b);
    let parts: Vec<_> = lines.iter().map(|&(s, e)| ui.fonts_mut(|f| f.layout_no_wrap(text[byte(s)..byte(e)].to_string(), font.clone(), color))).collect();
    let mut galley = egui::Galley::concat(Arc::new(job), &parts, full.pixels_per_point);
    for row in &mut galley.rows { Arc::make_mut(&mut row.row).ends_with_newline = false; }
    Arc::new(galley)
}

fn full_with_job(full: &Arc<egui::Galley>, job: egui::text::LayoutJob) -> Arc<egui::Galley> {
    let mut g = (**full).clone();
    g.job = Arc::new(job);
    Arc::new(g)
}

pub fn note(ui: &mut Ui, text: &str) { note_size(ui, text, 13.0) }

pub fn note_size(ui: &mut Ui, text: &str, size: f32) {
    let muted = color(ui, Role::TextMuted);
    ui.add(egui::Label::new(RichText::new(text).size(size).color(muted)).wrap());
}

pub fn rule_at(ui: &Ui, card: Rect, y: f32) {
    ui.painter().with_clip_rect(card).hline(card.x_range(), y, Stroke::new(1.0, color(ui, Role::FormRule)));
}

pub fn field_message(ui: &Ui, field: Rect, dy: f32, s: &str) -> Rect {
    text_at(ui, field.left() + 2.0, field.bottom() + dy, s, regular(NOTE), color(ui, Role::ErrorText))
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct CapsStyle { pub size: f32, pub spacing: f32, pub dy: f32 }

impl CapsStyle {
    pub const PAYMENTS: Self = Self { size: 12.0, spacing: 0.7, dy: 0.0 };
    pub const AUTHENTICATION: Self = Self { size: 11.5, spacing: 0.7, dy: 0.0 };
    pub const PLATFORMS: Self = Self { size: 11.5, spacing: 0.85, dy: 0.75 };
    pub const LIVE_ACTIVITIES: Self = Self { size: 11.5, spacing: 0.9, dy: 0.0 };
    pub const SUPABASE: Self = Self { size: 11.0, spacing: 0.8, dy: 0.0 };
    pub const NAV_BAR: Self = Self { size: 10.5, spacing: 0.9, dy: 0.0 };
}

pub fn caps(ui: &Ui, x: f32, cy: f32, s: &str, style: CapsStyle) {
    let muted = color(ui, Role::FormTextMuted);
    let mut job = egui::text::LayoutJob::default();
    job.append(s, 0.0, egui::TextFormat { font_id: semibold(style.size), color: muted, extra_letter_spacing: style.spacing, ..Default::default() });
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    ui.painter().galley(pos2(x, cy + style.dy - galley.size().y / 2.0), galley, muted);
}

pub fn label(ui: &Ui, x: f32, cy: f32, s: &str, required: bool) -> Rect {
    let r = text(ui, pos2(x, cy), Align2::LEFT_CENTER, s, regular(BODY), color(ui, Role::FormTextMuted));
    if required {
        let a = text(ui, pos2(r.right() + 5.0, cy), Align2::LEFT_CENTER, "*", regular(BODY), color(ui, Role::ErrorText));
        return r.union(a);
    }
    r
}

pub fn label_info(ui: &Ui, x: f32, cy: f32, s: &str, tooltip: Option<&str>) -> (Rect, Option<Rect>) {
    let muted = color(ui, Role::FormTextMuted);
    let l = text(ui, pos2(x, cy), Align2::LEFT_CENTER, s, regular(BODY), muted);
    let Some(t) = tooltip else { return (l, None) };
    let at = pos2(l.right() + 13.0, cy + 0.5);
    let r = Rect::from_center_size(at, vec2(14.0, 14.0));
    text(ui, at, Align2::CENTER_CENTER, &icon::INFO.to_string(), lucide(12.5), muted);
    tip_below(ui, Id::new(("integration-info", s)), r, t);
    (l, Some(r))
}

pub fn any(_: char) -> bool { true }
pub fn digits(c: char) -> bool { c.is_ascii_digit() }
pub fn decimal(c: char) -> bool { c.is_ascii_digit() || c == '.' }
