//! The old canvas' drawing of reserved content (`layout::reserved`, conception § 3.18, § 3.19): a package widget or a
//! generated helper whose box the exact engine sizes and places (`Special::Reserved` → `paint::Op::Reserved`) is
//! drawn here in that box, as the canvas drew it before step 8. Moved from `render.rs` and `extra.rs` without
//! change, but for what referred to the old layout (a component instance's slots, the old engine's own component
//! drawing). The reserved-content work replaces these drawings in `widgets/<w>.rs`, one widget at a time.

use crate::model::*;
use crate::render::{bold_family, gradient_rrect, hsv, icon_glyph, Renderer};
use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontFamily, FontId, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2};

/// Draws the content of the reserved box of `n` in `rect` (what `Renderer::draw` did for its kind: bound properties
/// resolved, the dimmed look of a widget hidden in the editor left to the exact engine's `Op::Dim`). Its children
/// drawn with it (a table's cells) go through the exact engine (`Renderer::draw`) and add their `Placed`.
pub fn draw_reserved(r: &mut Renderer, n: &Node, rect: Rect, depth: usize) {
    if let Some(expanded) = crate::inspector::expand_dynamic(n, r.project, r.rt) {
        return draw_reserved(r, &expanded, rect, depth);
    }
    if !n.props.bindings.is_empty() {
        let mut resolved = n.clone();
        resolved.props = crate::bindings::resolve_in(&n.props, Some(r.project), r.rt, r.viewport, r.dark);
        return draw_reserved(r, &resolved, rect, depth);
    }
    if !r.is_visible(n) {
        return;
    }
    let s = r.s;
    let p = &n.props;
    let painter = r.painter.clone();
    match n.kind {
        Kind::ProgressBar => {
            let v = r.rt.vals.get(&n.id).and_then(|r| r.num).unwrap_or(p.value).clamp(0.0, 1.0);
            if p.circular {
                // The ring is the bar's Height thick, the value text in the middle.
                let line = (p.height.max(1.0) * s).min(rect.width() / 2.0);
                let c = rect.center();
                let radius = rect.width().min(rect.height()) / 2.0 - line / 2.0;
                // Centred on the same radius as the value arc, as in the original's builder
                // (calendar-0.png: both rings 12 dp wide, 120 dp across).
                let ring: Vec<Pos2> = (0..96).map(|i| c + Vec2::angled(std::f32::consts::TAU * i as f32 / 96.0) * radius).collect();
                painter.add(egui::Shape::closed_line(ring, Stroke::new(line, r.color(&p.fill))));
                let pts: Vec<Pos2> = (0..=48)
                    .map(|i| {
                        let a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * v * i as f32 / 48.0;
                        c + vec2(a.cos(), a.sin()) * radius
                    })
                    .collect();
                painter.add(egui::Shape::line(pts, Stroke::new(line, r.color(&p.color))));
                if !p.text.is_empty() {
                    let (font, _) = r.font(&p.style, p.font_size, p.bold);
                    // Its own Text Color (spec "text_color"), not the Progress Color.
                    let text_color = crate::widget_specs::decode_color(p.spec.get("text_color").map(String::as_str).unwrap_or(""));
                    painter.text(c, Align2::CENTER_CENTER, r.resolve(&p.text), font, r.text_color(&text_color, &p.style));
                }
            } else {
                // The bar keeps its own thickness, centred, in a taller box (as Flutter's
                // LinearPercentIndicator does: VocoStar's onboarding bar is 7 dp).
                let bar = Rect::from_center_size(rect.center(), vec2(rect.width(), (p.height.max(1.0) * s).min(rect.height())));
                let cr = CornerRadius::same((bar.height() / 2.0) as u8);
                painter.rect_filled(bar, cr, r.color(&p.fill));
                let mut f = bar;
                f.set_width(bar.width() * v);
                painter.rect_filled(f, cr, r.color(&p.color));
            }
        }
        // The original's editor: its child hint "Add Here" in grey with the badge over its end.
        Kind::CustomWidget => {
            // The original's builder: its own sentence, centred in Primary ("Placeholder for " …
            // ". Compile & Preview in the code editor to preview it." in its binary; VocoStar
            // SettingsTicket capture, 2026-11-15).
            painter.rect_filled(rect, 0.0, BUILDER_PLACEHOLDER_BACKGROUND);
            let text = format!("Placeholder for {}. Compile & Preview in the code editor to preview it.", p.custom_name);
            let mut job = egui::text::LayoutJob::simple(text, FontId::new(13.0 * s, bold_family()), BUILDER_PLACEHOLDER_BLUE, (rect.width() - 16.0 * s).max(10.0));
            job.halign = egui::Align::Center;
            let g = painter.layout_job(job);
            painter.with_clip_rect(rect.intersect(painter.clip_rect())).galley(pos2(rect.center().x, rect.center().y - g.size().y / 2.0), g, Color32::WHITE);
        }
        // A styled (dashed, dotted) line: StyledDivider's stroke along the edge of its reserved box (`widgets::divider::line_box`).
        Kind::Divider | Kind::VerticalDivider => {
            let stroke = Stroke::new(p.border_width.max(0.5) * s, r.color(&p.color));
            crate::widgets::divider::paint_line(&painter, rect, n.kind == Kind::Divider, stroke, p, s);
        }
        // A deleted component, or one inside itself (`widgets::component_ref::build` reserves it in the editor only).
        Kind::ComponentRef => {
            painter.rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.0, r.tc("Error")), StrokeKind::Inside);
            painter.text(rect.center(), Align2::CENTER_CENTER, "Missing component", FontId::proportional(12.0 * s), r.tc("Error"));
        }
        _ => draw(r, n, rect, rect, depth),
    }
}



/// Flutter's PaginatedDataTable footer is 56 high.
const TABLE_FOOTER_HEIGHT: f32 = 56.0;

/// The builder view of a Paginated Data Table: the heading row with each header's
/// widget, "UI Builder Number of Rows" rows repeating the cell widgets, row colours
/// alternating when set, the dividers and the paginator (FFPaginatedDataTableClass
/// internalBuild 0xb858d4).
fn draw_paginated_table(r: &mut Renderer, n: &Node, rect: Rect, depth: usize) {
    let s = r.s;
    let t = &n.props.data_table;
    let painter = r.painter.clone();
    let (all_headers, all_cells) = crate::model::data_table_parts(n);
    // Columns from a variable: the first header and cell once per column, with that column's
    // "Dynamic Column Index" (0xb6b608).
    let dynamic = crate::model::data_table_columns_dynamic(n) && !all_headers.is_empty() && !all_cells.is_empty();
    let generated: Vec<(Node, Node)> = if dynamic {
        (0..crate::model::builder_column_count(t) as usize)
            .map(|i| (crate::inspector::bind_column(all_headers[0], n.id, i), crate::inspector::bind_column(all_cells[0], n.id, i)))
            .collect()
    } else {
        Vec::new()
    };
    let (headers, cells): (Vec<&Node>, Vec<&Node>) = if dynamic {
        (generated.iter().map(|g| &g.0).collect(), generated.iter().map(|g| &g.1).collect())
    } else {
        (all_headers, all_cells)
    };
    let cols = headers.len().max(1);
    let radius = rr(r, t.border_radius);
    painter.rect_filled(rect, radius, r.color(&t.row_color));
    let check_w = if t.selectable { 48.0 * s } else { 0.0 };
    let fixed: f32 = headers.iter().filter(|h| h.props.width_mode == SizeMode::Fixed).map(|h| h.props.width * s).sum();
    let flexible = headers.iter().filter(|h| h.props.width_mode != SizeMode::Fixed).count().max(1) as f32;
    let free = ((rect.width() - check_w - fixed) / flexible).max(24.0 * s);
    let mut xs = vec![rect.left() + check_w];
    for h in &headers {
        let w = if h.props.width_mode == SizeMode::Fixed { h.props.width * s } else { free };
        let last = *xs.last().unwrap();
        xs.push(last + w);
    }
    if headers.is_empty() {
        xs.push(rect.right());
    }
    let head = Rect::from_min_size(rect.min, vec2(rect.width(), t.heading_row_height * s));
    let top = egui::CornerRadius { nw: radius.nw, ne: radius.ne, sw: 0, se: 0 };
    painter.rect_filled(head, top, r.color(&t.heading_row_color));
    let pad = t.column_spacing * s / 2.0;
    let place = |r: &mut Renderer, node: &Node, cell: Rect| {
        let inner = cell.shrink2(vec2(pad.min(cell.width() / 3.0), 0.0));
        let sz = r.size(node, inner.width(), inner.height());
        let at = pos2(inner.left(), inner.center().y - sz.y / 2.0);
        r.draw(node, Rect::from_min_size(at, vec2(sz.x.min(inner.width()), sz.y)), depth + 1);
    };
    for (i, header) in headers.iter().enumerate() {
        let cell = Rect::from_min_max(pos2(xs[i], head.top()), pos2(xs[i + 1], head.bottom()));
        place(r, header, cell);
        if header.props.sortable {
            painter.text(pos2(cell.right() - 10.0 * s, cell.center().y), Align2::CENTER_CENTER, "↑", FontId::proportional(14.0 * s), r.color(&t.sort_icon_color));
        }
    }
    let row_h = t.data_row_height * s;
    // Rows generated from a list draw one row per item, with the item's values in the cells.
    let items = n.inspector.dynamic.as_ref()
        .filter(|d| crate::inspector::dynamic_name_error(&d.variable).is_none())
        .and_then(|d| crate::inspector::list_values(d, r.project, r.rt).map(|values| (d.variable.clone(), values)));
    let rows = items.as_ref().map(|(_, values)| values.len().min(1000)).unwrap_or(t.builder_rows.max(1) as usize);
    for row in 0..rows {
        let band = Rect::from_min_size(pos2(rect.left(), head.bottom() + row_h * row as f32), vec2(rect.width(), row_h));
        if band.top() >= rect.bottom() {
            break;
        }
        let colour = if row % 2 == 1 && t.alternate_row_color != ColorRef::None { &t.alternate_row_color } else { &t.row_color };
        painter.rect_filled(band, egui::CornerRadius::ZERO, r.color(colour));
        if t.selectable {
            let b = Rect::from_center_size(pos2(rect.left() + check_w / 2.0, band.center().y), Vec2::splat(18.0 * s));
            painter.rect_filled(b, egui::CornerRadius::same((2.0 * s) as u8), r.color(&t.checkbox_unselected_fill));
            painter.rect_stroke(b, egui::CornerRadius::same((2.0 * s) as u8), Stroke::new(2.0 * s, r.color(&t.checkbox_unselected_border)), StrokeKind::Inside);
        }
        for (i, cell_node) in cells.iter().take(cols).enumerate() {
            let cell = Rect::from_min_max(pos2(xs[i], band.top()), pos2(xs[(i + 1).min(xs.len() - 1)], band.bottom()));
            match &items {
                Some((variable, values)) => place(r, &crate::inspector::bind_item(cell_node, n.id, variable, row, &values[row]), cell),
                None => place(r, cell_node, cell),
            }
        }
        let last = row + 1 == rows;
        if t.add_horizontal_dividers && (!last || t.add_bottom_divider) {
            let y = band.bottom();
            painter.line_segment([pos2(rect.left(), y), pos2(rect.right(), y)], Stroke::new(t.horizontal_divider_thickness * s, r.color(&t.horizontal_divider_color)));
        }
    }
    let body_bottom = (head.bottom() + row_h * rows as f32).min(rect.bottom());
    if t.add_vertical_dividers {
        for x in &xs[1..xs.len().saturating_sub(1)] {
            painter.line_segment([pos2(*x, head.top()), pos2(*x, body_bottom)], Stroke::new(t.vertical_divider_thickness * s, r.color(&t.vertical_divider_color)));
        }
    }
    if t.paginated && !t.hide_paginator {
        let foot = Rect::from_min_max(pos2(rect.left(), body_bottom), rect.max);
        let sub = r.tc("Secondary Text");
        let total = t.num_rows.unwrap_or(rows as u32);
        let y = foot.center().y;
        let arrows = if t.show_first_last { ["⇤", "‹", "›", "⇥"].as_slice() } else { ["‹", "›"].as_slice() };
        let mut x = foot.right() - 24.0 * s;
        for a in arrows.iter().rev() {
            painter.text(pos2(x, y), Align2::CENTER_CENTER, *a, FontId::proportional(20.0 * s), sub);
            x -= 32.0 * s;
        }
        painter.text(pos2(x - 8.0 * s, y), Align2::RIGHT_CENTER, format!("1–{} of {}", rows.min(total as usize), total), FontId::proportional(12.5 * s), sub);
    }
}

/// The branch a ConditionalBuilder shows: in the editor the one marked "Show in UI Builder"; in
/// Preview the first condition that holds, else the ELSE branch (the last child).
fn branch(r: &Renderer, n: &Node) -> usize {
    let p = &n.props;
    if !r.preview { return p.spec.get("cb_show").and_then(|v| v.parse().ok()).unwrap_or(0); }
    let conditions: Vec<String> = std::iter::once(p.label.clone()).chain(p.spec.get("else_if").into_iter().flat_map(|s| s.split('\n').map(str::to_string))).collect();
    let holds = |name: &str| { let v = r.rt.app_state.get(name).map(|s| s.as_str()).unwrap_or("false"); !(v == "false" || v == "0" || v.is_empty()) };
    conditions.iter().position(|c| c.is_empty() || holds(c)).unwrap_or_else(|| crate::widgets::conditional_builder::else_branch(conditions.len(), n.children.len()))
}


// ---------------------------------------------------------------- rich text

fn md_line(job: &mut egui::text::LayoutJob, line: &str, s: f32, col: Color32, strong: Color32) {
    // flutter_markdown as the original's canvas draws a new Markdown (WidgetsTest capture):
    // headings in the regular weight at 24 / 20 / 16, *italic*, **bold** in the text colour.
    let _ = strong;
    let (size, prefix, body) = if let Some(t) = line.strip_prefix("### ") {
        (16.0, "", t)
    } else if let Some(t) = line.strip_prefix("## ") {
        (20.0, "", t)
    } else if let Some(t) = line.strip_prefix("# ") {
        (24.0, "", t)
    } else if let Some(t) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
        (14.0, "•  ", t)
    } else {
        (14.0, "", line)
    };
    if !prefix.is_empty() {
        job.append(prefix, 0.0, egui::TextFormat::simple(FontId::proportional(size * s), col));
    }
    for (i, part) in body.split("**").enumerate() {
        let fam = if i % 2 == 1 { bold_family() } else { FontFamily::Proportional };
        for (j, piece) in part.split('*').enumerate() {
            if piece.is_empty() { continue; }
            let mut format = egui::TextFormat::simple(FontId::new(size * s, fam.clone()), col);
            format.italics = j % 2 == 1;
            job.append(piece, 0.0, format);
        }
    }
    job.append("\n", 0.0, egui::TextFormat::simple(FontId::proportional(size * 0.5 * s), col));
}

/// Simple HTML to the markdown subset above (headings, paragraphs, bold, list items).
fn html_to_md(html: &str) -> String {
    let mut out = String::new();
    let mut i = 0;
    let b = html.as_bytes();
    while i < b.len() {
        if b[i] == b'<' {
            let end = html[i..].find('>').map(|j| i + j).unwrap_or(b.len() - 1);
            let tag = html[i + 1..end].trim().to_lowercase();
            match tag.as_str() {
                "h1" => out.push_str("\n# "),
                "h2" => out.push_str("\n## "),
                "h3" | "h4" => out.push_str("\n### "),
                "li" => out.push_str("\n- "),
                "b" | "strong" | "/b" | "/strong" => out.push_str("**"),
                "br" | "br/" | "br /" | "p" | "/p" | "/h1" | "/h2" | "/h3" | "/h4" => out.push('\n'),
                _ => {}
            }
            i = end + 1;
        } else {
            let next = html[i..].find('<').map(|j| i + j).unwrap_or(b.len());
            out.push_str(&html[i..next].replace("&amp;", "&").replace("&nbsp;", " "));
            i = next;
        }
    }
    out
}

pub(super) fn text_job(r: &Renderer, n: &Node, w: f32) -> egui::text::LayoutJob {
    let s = r.s;
    let p = &n.props;
    let base = r.tc("Primary Text");
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = w.max(10.0);
    match n.kind {
        Kind::RichText => {
            // RichText(text: TextSpan(children: [...]), textAlign, maxLines) (textWidgetCode 0x46e078).
            job.halign = match p.text_align {
                TextAlignment::Start => egui::Align::LEFT,
                TextAlignment::Center => egui::Align::Center,
                TextAlignment::End => egui::Align::RIGHT,
                TextAlignment::Justify => egui::Align::LEFT,
            };
            if p.max_lines > 0 {
                job.wrap.max_rows = p.max_lines as usize;
            }
            for span in n.children.iter().filter(|c| c.kind == Kind::RichTextSpan && r.is_visible(c)) {
                let resolved;
                let sp = if span.props.bindings.is_empty() {
                    &span.props
                } else {
                    resolved = crate::bindings::resolve_in(&span.props, Some(r.project), r.rt, r.viewport, r.dark);
                    &resolved
                };
                let (font, _) = r.font(&sp.style, sp.font_size, sp.bold);
                let col = r.text_color(&sp.color, &sp.style);
                let mut format = egui::TextFormat::simple(font.clone(), col);
                format.italics = sp.italic;
                if sp.underline {
                    format.underline = egui::Stroke::new((font.size / 14.0).max(1.0), col);
                }
                job.append(&crate::localization::preview_text(r.project, &r.resolve(&sp.text)), 0.0, format);
            }
        }
        Kind::Markdown | Kind::HtmlView => {
            let src = if n.kind == Kind::HtmlView { html_to_md(&p.text) } else { p.text.clone() };
            for line in src.lines().map(|l| l.trim()).filter(|l| !l.is_empty()) {
                md_line(&mut job, line, s, base, r.tc("Primary"));
            }
        }
        _ => {}
    }
    job
}

// ---------------------------------------------------------------- drawing

fn rr(r: &Renderer, v: f32) -> CornerRadius {
    CornerRadius::same((v * r.s).clamp(0.0, 255.0) as u8)
}

/// A Material elevation's shadow under `rect`, as boxes draw theirs.
fn elevation_shadow(r: &Renderer, rect: Rect, radius: f32, elevation: f32) {
    if elevation <= 0.0 { return; }
    let s = r.s;
    let sh = egui::epaint::Shadow { offset: [0, (elevation * s).round().min(40.0) as i8], blur: (elevation * 3.0 * s).min(60.0) as u8, spread: 0, color: Color32::from_black_alpha(if r.dark { 90 } else { 30 }) };
    r.painter.add(sh.as_shape(rect, rr(r, radius)));
}

/// A video player's controls (Chewie's bar): play, progress, time, then the playback speed and
/// full screen buttons when allowed.
fn video_controls(r: &Renderer, rect: Rect, playing: bool, progress: f32, speed: bool, fullscreen: bool, accent: Color32) {
    let s = r.s;
    let painter = &r.painter;
    let bar = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 34.0 * s), rect.max);
    painter.rect_filled(bar, CornerRadius::ZERO, Color32::from_black_alpha(90));
    let white = Color32::from_white_alpha(230);
    painter.text(pos2(bar.left() + 16.0 * s, bar.center().y), Align2::CENTER_CENTER, if playing { "❚❚" } else { "▶" }, FontId::proportional(12.0 * s), white);
    let mut right = bar.right() - 10.0 * s;
    if fullscreen {
        painter.text(pos2(right - 8.0 * s, bar.center().y), Align2::CENTER_CENTER, "⛶", FontId::proportional(14.0 * s), white);
        right -= 26.0 * s;
    }
    if speed {
        painter.text(pos2(right - 8.0 * s, bar.center().y), Align2::CENTER_CENTER, "1x", FontId::proportional(11.0 * s), white);
        right -= 26.0 * s;
    }
    let time = painter.layout_no_wrap("0:00".into(), FontId::proportional(11.0 * s), white);
    let tw = time.size().x;
    painter.galley(pos2(bar.left() + 32.0 * s, bar.center().y - time.size().y / 2.0), time, white);
    let (l, rgt) = (bar.left() + 40.0 * s + tw, right - 6.0 * s);
    if rgt > l {
        painter.line_segment([pos2(l, bar.center().y), pos2(rgt, bar.center().y)], Stroke::new(3.0 * s, Color32::from_white_alpha(60)));
        painter.line_segment([pos2(l, bar.center().y), pos2(l + (rgt - l) * progress, bar.center().y)], Stroke::new(3.0 * s, accent));
    }
}

/// The Video Player's source: its Path (the original's sample video for a new one), an asset
/// imported from a project, or the legacy label.
fn video_source(p: &Props) -> String {
    if p.spec.contains_key("path") { crate::widget_specs::text(p, Kind::VideoPlayer, "path") }
    else if (p.label.starts_with("http") || std::path::Path::new(&p.label).exists()) && !p.label.contains("example.com") { p.label.clone() }
    else { crate::widget_specs::text(p, Kind::VideoPlayer, "path") }
}

fn play_button(r: &Renderer, c: egui::Pos2, size: f32, bg: Color32) {
    let s = r.s;
    r.painter.circle_filled(c, size * s, bg);
    let t = size * 0.45 * s;
    r.painter.add(Shape::convex_polygon(vec![c + vec2(-t * 0.6, -t), c + vec2(t, 0.0), c + vec2(-t * 0.6, t)], Color32::WHITE, Stroke::NONE));
}

fn today() -> (i64, u32, u32) {
    // civil date from days since 1970 (Howard Hinnant's algorithm)
    let days = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() / 86400).unwrap_or(0) as i64;
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    (y, m, d)
}

/// The month a calendar opens on and its chosen day: the Initial Date (YYYY-MM-DD, a time after
/// it ignored) when it reads as one, else today.
fn calendar_month(p: Option<&crate::model::Props>) -> (i64, u32, u32) {
    let initial = p.map(|p| crate::widget_specs::text(p, Kind::Calendar, "initial")).unwrap_or_default();
    let date = initial.trim().split(['T', ' ']).next().unwrap_or("").to_string();
    let mut parts = date.split('-').map(|v| v.parse::<i64>().ok());
    match (parts.next().flatten(), parts.next().flatten(), parts.next().flatten()) {
        (Some(y), Some(m), Some(d)) if (1..=12).contains(&m) && d >= 1 && d <= month_len(y, m as u32) as i64 => (y, m as u32, d as u32),
        _ => today(),
    }
}

/// How many week rows a month takes: 6 with Fixed Weeks, 1 in Week View.
fn calendar_rows(p: &crate::model::Props, y: i64, m: u32) -> u32 {
    use crate::widget_specs as ws;
    let k = Kind::Calendar;
    if ws::on(p, k, "week") { return 1; }
    if ws::on(p, k, "fixed") { return 6; }
    let first = (weekday_of_first(y, m) + if ws::on(p, k, "monday") { 6 } else { 0 }) % 7;
    (first + month_len(y, m)).div_ceil(7)
}

/// Months Shown (1 in Week View), one under the other.
fn calendar_months(p: &crate::model::Props) -> u32 {
    use crate::widget_specs as ws;
    if ws::on(p, Kind::Calendar, "week") { 1 } else { ws::num(p, Kind::Calendar, "months").clamp(1.0, 12.0) as u32 }
}

/// The month `k` months after (y, m).
fn month_after(y: i64, m: u32, k: u32) -> (i64, u32) {
    let index = y * 12 + (m as i64 - 1) + k as i64;
    (index.div_euclid(12), (index.rem_euclid(12) + 1) as u32)
}

/// One month's block: its title, the days of the week and its rows.
fn month_height(p: &crate::model::Props, s: f32, y: i64, m: u32) -> f32 {
    use crate::widget_specs as ws;
    let k = Kind::Calendar;
    // WidgetsTest capture: the dates start 81 dp under the top, rows of 40, nothing below
    // (November 2026: 81 + 5 x 40 = 281).
    let header = if ws::text(p, k, "header") != "Hidden" { 81.0 } else { 30.0 };
    (header + calendar_rows(p, y, m) as f32 * ws::num(p, k, "row_h").max(16.0)) * s
}

fn weekday_of_first(y: i64, m: u32) -> u32 {
    // Sakamoto: 0 = Sunday
    let t = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if m < 3 { y - 1 } else { y };
    ((y + y / 4 - y / 100 + y / 400 + t[(m - 1) as usize] + 1).rem_euclid(7)) as u32
}

fn month_len(y: i64, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ => {
            if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 {
                29
            } else {
                28
            }
        }
    }
}

/// Day cell rects of the calendar (used by the preview for taps).
#[cfg(test)]
#[test]
fn iso_weeks_follow_iso_8601() {
    // 2026-01-01 is a Thursday: week 1; 2027-01-01 (Friday) is in 2026's week 53; 2026-11-14 is in week 46.
    assert_eq!(iso_week(2026, 1, 1), 1);
    assert_eq!(iso_week(2027, 1, 1), 53);
    assert_eq!(iso_week(2026, 11, 14), 46);
    assert_eq!(iso_week(2026, 11, 0), 44);
}

/// ISO 8601 week number of a day of a month (the day may fall before the 1st or after the end).
fn iso_week(year: i32, month: u32, day: i64) -> u32 {
    // Days from 1970-01-01 (civil calendar).
    let days = |y: i32, m: u32, d: i64| -> i64 {
        let (y, m) = if m <= 2 { (y as i64 - 1, m as i64 + 9) } else { (y as i64, m as i64 - 3) };
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let doy = (153 * m + 2) / 5 + d - 1;
        era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
    };
    let n = days(year, month, day);
    let weekday = (n + 3).rem_euclid(7) + 1; // 1 = Monday
    let thursday = n + 4 - weekday;
    // The year holding that Thursday and its first Thursday.
    let mut y = year + 1;
    while days(y, 1, 1) > thursday { y -= 1; }
    let jan4 = days(y, 1, 4);
    let first_thursday = jan4 + 4 - ((jan4 + 3).rem_euclid(7) + 1);
    ((thursday - first_thursday) / 7 + 1) as u32
}

/// The day cells with the calendar's Header, Row Height, Start week on Monday and Week View
/// (right/strips/calendar).
pub fn calendar_days_for(r: &Renderer, rect: Rect, p: Option<&crate::model::Props>) -> Vec<(u32, Rect)> {
    let (y, m, d) = calendar_month(p);
    calendar_days_in(r, rect, p, y, m, d)
}

/// The day cells of month (y, m) in its block; Week View keeps the week of `today_d`.
fn calendar_days_in(r: &Renderer, rect: Rect, p: Option<&crate::model::Props>, y: i64, m: u32, today_d: u32) -> Vec<(u32, Rect)> {
    use crate::widget_specs as ws;
    let k = Kind::Calendar;
    let s = r.s;
    let monday = p.is_some_and(|p| ws::on(p, k, "monday"));
    let first = (weekday_of_first(y, m) + if monday { 6 } else { 0 }) % 7;
    let cw = rect.width() / 7.0;
    let header = p.map(|p| ws::text(p, k, "header") != "Hidden").unwrap_or(true);
    let row_h = p.map(|p| ws::num(p, k, "row_h").max(16.0)).unwrap_or(36.0) * s;
    let top = rect.top() + if header { 81.0 } else { 30.0 } * s;
    let week = p.is_some_and(|p| ws::on(p, k, "week"));
    let today_row = (first + today_d - 1) / 7;
    (1..=month_len(y, m))
        .filter(|d| !week || (first + d - 1) / 7 == today_row)
        .map(|d| {
            let idx = first + d - 1;
            let row = if week { 0 } else { idx / 7 };
            let cell = Rect::from_min_size(pos2(rect.left() + cw * (idx % 7) as f32, top + row_h * row as f32), vec2(cw, row_h));
            (d, cell)
        })
        .collect()
}

/// An axis title or label look ("x_title", "y_label"...): theme style, then the Font Size and Font
/// Weight once edited, and the Text Color. The canvas has one typeface, so Font Family isn't drawn.
fn chart_look(r: &Renderer, p: &Props, prefix: &str, fallback: Color32) -> (FontId, Color32) {
    use crate::widget_specs as ws;
    let k = Kind::Chart;
    let key = |s: &str| format!("{prefix}_{s}");
    let style = r.project.theme.style(&ws::text(p, k, &key("style")));
    // The Font Size row shows 14 (Body Medium's) until edited; a theme style picked alone brings its own.
    let size = if p.spec.contains_key(&key("size")) { ws::num(p, k, &key("size")) } else { style.size };
    let bold = match p.spec.get(&key("weight")) {
        Some(w) => w.split(' ').next().and_then(|v| v.parse::<u32>().ok()).unwrap_or(400) >= 600,
        None => style.bold,
    };
    let colour = match ws::color(p, k, &key("color")) { ColorRef::None => fallback, c => r.color(&c) };
    (FontId::new(size.max(1.0) * r.s, if bold { bold_family() } else { FontFamily::Proportional }), colour)
}

/// fl_chart's getEfficientInterval: about one grid line every 40 px, rounded to a 1, 2, 5 or 10 step.
fn efficient_interval(view: f32, diff: f32) -> f32 {
    let accurate = diff / (view / 40.0).floor().max(1.0);
    if !(accurate > 0.0) { return 1.0; }
    let decimal = 10f32.powf(accurate.log10().floor());
    let scaled = accurate / decimal;
    decimal * if scaled >= 7.6 { 10.0 } else if scaled >= 2.6 { 5.0 } else if scaled >= 1.6 { 2.0 } else { 1.0 }
}

/// The values an axis marks every `interval` (multiples of it, from 0), with both ends when `ends`.
fn axis_steps(min: f32, max: f32, interval: f32, ends: bool) -> Vec<f32> {
    let mut out = vec![];
    if !(interval > 0.0) || !(max > min) { return out; }
    if ends { out.push(min); }
    let mut v = (min / interval).floor() * interval;
    if v <= min + interval * 1e-4 { v += interval; }
    while v < max - interval * 1e-4 && out.len() < 200 {
        out.push(v);
        v += interval;
    }
    if ends { out.push(max); }
    out
}

/// fl_chart's curved line: a cubic through each point with smoothness 0.35; Prevent overshooting
/// flattens the control points where the line turns (threshold 10 px).
fn curved_path(pts: &[egui::Pos2], prevent_overshoot: bool, s: f32) -> Vec<egui::Pos2> {
    if pts.len() < 3 { return pts.to_vec(); }
    let mut out = vec![pts[0]];
    let mut temp = Vec2::ZERO;
    for i in 1..pts.len() {
        let (previous, current) = (pts[i - 1], pts[i]);
        let next = pts[(i + 1).min(pts.len() - 1)];
        let c1 = previous + temp;
        temp = (next - previous) / 2.0 * 0.35;
        if prevent_overshoot {
            let threshold = 10.0 * s;
            if (next - current).y <= threshold || (current - previous).y <= threshold { temp.y = 0.0; }
            if (next - current).x <= threshold || (current - previous).x <= threshold { temp.x = 0.0; }
        }
        let c2 = current - temp;
        for step in 1..=12 {
            let t = step as f32 / 12.0;
            let u = 1.0 - t;
            let q = previous.to_vec2() * (u * u * u) + c1.to_vec2() * (3.0 * u * u * t) + c2.to_vec2() * (3.0 * u * t * t) + current.to_vec2() * (t * t * t);
            out.push(q.to_pos2());
        }
    }
    out
}

/// A chart as the original's editor draws it (flutterflow_charts.dart over fl_chart): the plot area
/// takes the Background Color; the X / Y axis titles (a band of font size + 12) and labels (Reserved
/// Size, every Label Interval and both ends, one decimal) sit outside it; then Show Grid (thin dashed
/// blue-grey lines), Show Border (1 px black), each series (Line Color, Thickness, Curved, Dashed,
/// Dots, Fill Below) and the legend box (100 × 50, 10 px swatches) in the top-right corner.
fn draw_chart(r: &Renderer, p: &Props, rect: Rect, painter: &egui::Painter, text_col: Color32) {
    use crate::widget_specs as ws;
    let k = Kind::Chart;
    let s = r.s;
    let kind_name = if p.spec.contains_key("type") || p.hint.is_empty() { ws::text(p, k, "type") } else { p.hint.clone() };
    // Older charts kept their background in the fill; the sheet's Background Color wins once set.
    let background = if p.spec.contains_key("background") || p.fill == ColorRef::None { r.sc(p, k, "background") } else { r.color(&p.fill) };
    let skey = |base: &str, i: usize| if i == 0 { base.to_string() } else { format!("{base}@{i}") };
    let count = p.spec.get("series").and_then(|v| v.parse::<usize>().ok()).unwrap_or(1).max(1);
    let sample: Vec<f32> = p.options.iter().filter_map(|o| o.trim().parse::<f32>().ok()).collect();
    // A series whose Data Source is Unset (or a variable) shows the sample points.
    let series: Vec<Vec<f32>> = (0..count).map(|i| {
        let typed: Vec<f32> = ws::text(p, k, &skey("values", i)).split(',').filter_map(|v| v.trim().parse::<f32>().ok()).collect();
        if typed.is_empty() { sample.clone() } else { typed }
    }).collect();
    let line_colour = |i: usize| match ws::color(p, k, &skey("color", i)) { ColorRef::None => r.color(&p.color), c => r.color(&c) };

    if kind_name == "Pie" {
        painter.rect_filled(rect, 0.0, background);
        let vals = &series[0];
        let total: f32 = vals.iter().sum::<f32>().max(0.001);
        let c = rect.center();
        let rad = rect.width().min(rect.height()) / 2.0 - 8.0 * s;
        let mut a0 = -std::f32::consts::FRAC_PI_2;
        for (i, v) in vals.iter().enumerate() {
            let a1 = a0 + std::f32::consts::TAU * v / total;
            let mut mesh = egui::epaint::Mesh::default();
            let fill = hsv((250.0 + i as f32 * 47.0) % 360.0, 0.6, 0.9);
            mesh.colored_vertex(c, fill);
            for step in 0..=24 {
                let a = a0 + (a1 - a0) * step as f32 / 24.0;
                mesh.colored_vertex(c + vec2(a.cos(), a.sin()) * rad, fill);
            }
            for step in 1..=24u32 { mesh.add_triangle(0, step, step + 1); }
            painter.add(Shape::mesh(mesh));
            a0 = a1;
        }
    } else {
        let bar = kind_name == "Bar";
        let longest = series.iter().map(|v| v.len()).max().unwrap_or(0).max(1);
        let (lo, hi) = series.iter().flatten().fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), v| (a.min(*v), b.max(*v)));
        let (mut lo, mut hi) = if lo.is_finite() { (lo, hi) } else { (0.0, 1.0) };
        if bar { lo = lo.min(0.0); hi = hi.max(0.0); }
        // Axis Bounds: the data's own range until Min / Max are given.
        let widen = |a: f32, b: f32| if b - a > 0.0 { (a, b) } else { (a - 1.0, b + 1.0) };
        let (min_y, max_y) = widen(ws::opt(p, k, "min_y").unwrap_or(lo), ws::opt(p, k, "max_y").unwrap_or(hi));
        let (min_x, max_x) = if bar { (-0.5, longest as f32 - 0.5) } else { widen(ws::opt(p, k, "min_x").unwrap_or(0.0), ws::opt(p, k, "max_x").unwrap_or((longest - 1) as f32)) };

        let x_title = ws::text(p, k, "x_title").trim().to_string();
        let y_title = ws::text(p, k, "y_title").trim().to_string();
        let (x_labels, y_labels) = (ws::on(p, k, "x_labels"), ws::on(p, k, "y_labels"));
        let (x_reserved, y_reserved) = (ws::num(p, k, "x_reserved").max(0.0) * s, ws::num(p, k, "y_reserved").max(0.0) * s);
        let band = |prefix: &str| chart_look(r, p, prefix, text_col).0.size + 12.0 * s;
        let mut area = rect;
        if !y_title.is_empty() { area.min.x += band("y_title"); }
        if y_labels { area.min.x += y_reserved; }
        if !x_title.is_empty() { area.max.y -= band("x_title"); }
        if x_labels { area.max.y -= x_reserved; }
        if area.width() < 8.0 * s || area.height() < 8.0 * s { area = rect; }
        let px = |x: f32| area.left() + area.width() * (x - min_x) / (max_x - min_x);
        let py = |y: f32| area.bottom() - area.height() * (y - min_y) / (max_y - min_y);

        painter.rect_filled(area, 0.0, background);
        // Lines and bars stay inside the widget; labels and axis names may run past it, as Flutter paints them.
        let labels = painter;
        let painter = &painter.with_clip_rect(painter.clip_rect().intersect(rect));
        if ws::on(p, k, "grid") {
            let line = Stroke::new((0.4 * s).max(0.5), Color32::from_rgb(0x60, 0x7d, 0x8b));
            for v in axis_steps(min_y, max_y, efficient_interval(area.height() / s, max_y - min_y), false) {
                painter.extend(Shape::dashed_line(&[pos2(area.left(), py(v)), pos2(area.right(), py(v))], line, 8.0 * s, 4.0 * s));
            }
            for v in axis_steps(min_x, max_x, efficient_interval(area.width() / s, max_x - min_x), false) {
                painter.extend(Shape::dashed_line(&[pos2(px(v), area.top()), pos2(px(v), area.bottom())], line, 8.0 * s, 4.0 * s));
            }
        }
        if ws::on(p, k, "border") { painter.rect_stroke(area, 0.0, Stroke::new(1.0 * s, Color32::BLACK), StrokeKind::Inside); }

        // Enable Tooltip, in a preview: the point under the pointer of each series (fl_chart's
        // touch: a line down from it, a larger dot, its value in a dark bubble above).
        let hover = if r.preview && ws::on(p, k, "tooltip") { painter.ctx().input(|i| i.pointer.hover_pos()).filter(|q| area.contains(*q)) } else { None };
        let mut touched: Vec<(egui::Pos2, f32, Color32)> = vec![];
        for (i, vals) in series.iter().enumerate() {
            let colour = line_colour(i);
            if let Some(q) = hover {
                let x = (((q.x - area.left()) / area.width()) * (max_x - min_x) + min_x).round().max(0.0) as usize;
                if let Some(v) = vals.get(x) { touched.push((pos2(px(x as f32), py(*v)), *v, colour)); }
            }
            let thickness = ws::num(p, k, &skey("thickness", i)).max(0.0) * s;
            if bar {
                let w = (ws::num(p, k, &skey("thickness", i)) * 6.0).max(4.0) * s;
                let offset = (i as f32 - (count as f32 - 1.0) / 2.0) * (w + 2.0 * s);
                for (x, v) in vals.iter().enumerate() {
                    let cx = px(x as f32) + offset;
                    let (top, bottom) = (py(v.max(0.0)), py(v.min(0.0)));
                    painter.rect_filled(Rect::from_min_max(pos2(cx - w / 2.0, top), pos2(cx + w / 2.0, bottom)), rr(r, 4.0), colour);
                }
                continue;
            }
            let pts: Vec<egui::Pos2> = vals.iter().enumerate().map(|(x, v)| pos2(px(x as f32), py(*v))).collect();
            let path = if ws::on(p, k, &skey("curved", i)) { curved_path(&pts, ws::on(p, k, &skey("overshoot", i)), s) } else { pts.clone() };
            if ws::on(p, k, &skey("fill_below", i)) && path.len() > 1 {
                let fill = r.sc(p, k, &skey("fill", i));
                let mut mesh = egui::epaint::Mesh::default();
                for q in &path {
                    mesh.colored_vertex(*q, fill);
                    mesh.colored_vertex(pos2(q.x, area.bottom()), fill);
                }
                for j in 0..path.len() as u32 - 1 {
                    mesh.add_triangle(2 * j, 2 * j + 1, 2 * j + 2);
                    mesh.add_triangle(2 * j + 1, 2 * j + 2, 2 * j + 3);
                }
                painter.add(Shape::mesh(mesh));
            }
            let stroke = Stroke::new(thickness, colour);
            if ws::on(p, k, &skey("dashed", i)) { painter.extend(Shape::dashed_line(&path, stroke, 6.0 * s, 4.0 * s)); } else { painter.add(Shape::line(path, stroke)); }
            if ws::on(p, k, &skey("dots", i)) {
                for q in pts { painter.circle(q, 4.0 * s, colour, Stroke::new(1.0 * s, crate::render::lerp_color(colour, Color32::BLACK, 0.3))); }
            }
        }

        if !touched.is_empty() {
            for (q, _, colour) in &touched {
                painter.line_segment([*q, pos2(q.x, area.bottom())], Stroke::new(4.0 * s, colour.gamma_multiply(0.6)));
                painter.circle(*q, 8.0 * s, *colour, Stroke::new(2.0 * s, crate::render::lerp_color(*colour, Color32::BLACK, 0.3)));
            }
            let font = FontId::new(14.0 * s, bold_family());
            let galleys: Vec<_> = touched.iter().map(|(_, v, c)| labels.layout_no_wrap(format!("{v:.1}"), font.clone(), *c)).collect();
            let w = galleys.iter().map(|g| g.size().x).fold(0.0, f32::max) + 32.0 * s;
            let h = galleys.iter().map(|g| g.size().y).sum::<f32>() + 16.0 * s;
            let top = touched.iter().map(|(q, _, _)| q.y).fold(f32::INFINITY, f32::min);
            let bubble = Rect::from_min_size(pos2((touched[0].0.x - w / 2.0).clamp(rect.left(), (rect.right() - w).max(rect.left())), (top - 16.0 * s - h).max(rect.top())), vec2(w, h));
            labels.rect_filled(bubble, rr(r, 4.0), Color32::from_rgb(0x3e, 0x50, 0x59));
            let mut y = bubble.top() + 8.0 * s;
            for (g, (_, _, c)) in galleys.into_iter().zip(&touched) {
                let gh = g.size().y;
                labels.galley(pos2(bubble.center().x - g.size().x / 2.0, y), g, *c);
                y += gh;
            }
        }
        // Labels: one decimal, as LabelFormatter's default.
        let painter = labels;
        let ellipsis = |prefix: &str, text: String, font: FontId, colour: Color32, width: f32| {
            let mut job = egui::text::LayoutJob::simple_singleline(text, font, colour);
            match ws::text(p, k, &format!("{prefix}_overflow")).as_str() {
                "Ellipsis" => { job.wrap = egui::text::TextWrapping { max_width: width, max_rows: 1, break_anywhere: true, overflow_character: Some('…') }; }
                "Clip" | "Fade" => { job.wrap = egui::text::TextWrapping { max_width: width, max_rows: 1, break_anywhere: true, overflow_character: None }; }
                _ => {}
            }
            painter.layout_job(job)
        };
        if y_labels {
            let (font, colour) = chart_look(r, p, "y_label", text_col);
            let left = area.left() - y_reserved;
            let width = (y_reserved - 8.0 * s).max(1.0);
            for v in axis_steps(min_y, max_y, ws::num(p, k, "y_interval"), true) {
                let g = ellipsis("y_label", format!("{v:.1}"), font.clone(), colour, width);
                // The label sits in the reserved column, aligned as its Text Align says.
                let x = match ws::text(p, k, "y_label_align").as_str() { "Center" => left + (width - g.size().x) / 2.0, "Right" => left + width - g.size().x, _ => left };
                painter.galley(pos2(x, py(v) - g.size().y / 2.0), g, colour);
            }
        }
        if x_labels {
            let (font, colour) = chart_look(r, p, "x_label", text_col);
            let marks: Vec<f32> = if bar { (0..longest).map(|x| x as f32).collect() } else { axis_steps(min_x, max_x, ws::num(p, k, "x_interval"), true) };
            for v in marks {
                let g = ellipsis("x_label", format!("{v:.1}"), font.clone(), colour, f32::INFINITY);
                painter.galley(pos2(px(v) - g.size().x / 2.0, area.bottom() + 8.0 * s), g, colour);
            }
        }
        // Axis names: centred on their axis, the Y one turned to read upwards.
        if !x_title.is_empty() {
            let (font, colour) = chart_look(r, p, "x_title", text_col);
            let g = ellipsis("x_title", x_title, font, colour, area.width());
            let top = area.bottom() + if x_labels { x_reserved } else { 0.0 };
            painter.galley(pos2(area.center().x - g.size().x / 2.0, top + (band("x_title") - g.size().y) / 2.0), g, colour);
        }
        if !y_title.is_empty() {
            let (font, colour) = chart_look(r, p, "y_title", text_col);
            let g = ellipsis("y_title", y_title, font, colour, area.height());
            let at = pos2(rect.left() + (band("y_title") - g.size().y) / 2.0, area.center().y + g.size().x / 2.0);
            painter.add(egui::epaint::TextShape::new(at, g, colour).with_angle(-std::f32::consts::FRAC_PI_2));
        }
    }

    // Show Legend: FlutterFlowChartLegendWidget in the top-right corner.
    if ws::on(p, k, "legend_on") {
        let b = Rect::from_min_size(pos2(rect.right() - 100.0 * s, rect.top()), vec2(100.0 * s, 50.0 * s));
        let legend = painter.with_clip_rect(painter.clip_rect().intersect(b));
        legend.rect_stroke(b, 0.0, Stroke::new(1.0 * s, Color32::BLACK), StrokeKind::Inside);
        let font = FontId::proportional(r.project.theme.style("Body Medium").size * s);
        let mut y = b.top() + 5.0 * s;
        for i in 0..count {
            let g = legend.layout_no_wrap(ws::text(p, k, &skey("legend", i)), font.clone(), text_col);
            let row = g.size().y.max(10.0 * s);
            legend.rect_filled(Rect::from_min_size(pos2(b.left() + 5.0 * s, y + (row - 10.0 * s) / 2.0), Vec2::splat(10.0 * s)), 0.0, line_colour(i));
            legend.galley(pos2(b.left() + 20.0 * s, y + (row - g.size().y) / 2.0), g, text_col);
            y += row;
        }
    }
}

/// Move every point painted on `painter`'s layer since shape `start` through `map` (a squash, a
/// skew): each shape becomes a mesh first, text included, so glyphs follow too.
fn warp_painted(painter: &egui::Painter, start: usize, map: &dyn Fn(egui::Pos2) -> egui::Pos2) {
    fn warp(shape: &mut Shape, map: &dyn Fn(egui::Pos2) -> egui::Pos2, tess: &mut egui::epaint::Tessellator) {
        if let Shape::Vec(v) = shape { for x in v { warp(x, map, tess) } return; }
        if matches!(shape, Shape::Callback(_) | Shape::Noop) { return; }
        let mut mesh = egui::epaint::Mesh::default();
        tess.tessellate_shape(std::mem::replace(shape, Shape::Noop), &mut mesh);
        for v in mesh.vertices.iter_mut() { v.pos = map(v.pos); }
        *shape = Shape::mesh(mesh);
    }
    let ctx = painter.ctx();
    let mut tess = egui::epaint::Tessellator::new(ctx.pixels_per_point(), ctx.tessellation_options(|o| *o), ctx.fonts(|f| f.font_image_size()), vec![]);
    ctx.graphics_mut(|g| {
        let list = g.entry(painter.layer_id());
        for i in start..list.next_idx().0 {
            list.mutate_shape(egui::layers::ShapeIdx(i), |cs| warp(&mut cs.shape, map, &mut tess));
        }
    });
}

/// Turn everything painted on `painter`'s layer since shape `start` by `angle` (radians, clockwise)
/// about `origin`. Rectangles become meshes so their corners turn too; text keeps its glyphs and
/// turns with them. Their clip becomes the painter's, since a turned clip can't be kept.
fn rotate_painted(painter: &egui::Painter, start: usize, origin: egui::Pos2, angle: f32) {
    fn turn(shape: &mut Shape, o: egui::Pos2, angle: f32, tess: &mut egui::epaint::Tessellator) {
        let rot = egui::emath::Rot2::from_angle(angle);
        let rp = |q: egui::Pos2| o + rot * (q - o);
        match shape {
            Shape::Vec(v) => for x in v { turn(x, o, angle, tess) },
            Shape::Circle(c) => c.center = rp(c.center),
            Shape::Ellipse(e) => e.center = rp(e.center),
            Shape::LineSegment { points, .. } => for q in points.iter_mut() { *q = rp(*q) },
            Shape::Path(path) => for q in path.points.iter_mut() { *q = rp(*q) },
            Shape::QuadraticBezier(b) => for q in b.points.iter_mut() { *q = rp(*q) },
            Shape::CubicBezier(b) => for q in b.points.iter_mut() { *q = rp(*q) },
            Shape::Text(t) => { t.pos = rp(t.pos); t.angle += angle; }
            Shape::Mesh(m) => for v in std::sync::Arc::make_mut(m).vertices.iter_mut() { v.pos = rp(v.pos) },
            Shape::Rect(rs) => {
                let mut mesh = egui::epaint::Mesh::default();
                tess.tessellate_rect(rs, &mut mesh);
                for v in mesh.vertices.iter_mut() { v.pos = rp(v.pos); }
                *shape = Shape::mesh(mesh);
            }
            _ => {}
        }
    }
    let ctx = painter.ctx();
    let mut tess = egui::epaint::Tessellator::new(ctx.pixels_per_point(), ctx.tessellation_options(|o| *o), ctx.fonts(|f| f.font_image_size()), vec![]);
    let clip = painter.clip_rect();
    ctx.graphics_mut(|g| {
        let list = g.entry(painter.layer_id());
        for i in start..list.next_idx().0 {
            list.mutate_shape(egui::layers::ShapeIdx(i), |cs| { turn(&mut cs.shape, origin, angle, &mut tess); cs.clip_rect = clip; });
        }
    });
}

/// The calendar's height for its settings.
fn calendar_height(p: &crate::model::Props, s: f32) -> f32 {
    let (y, m, _) = calendar_month(Some(p));
    (0..calendar_months(p)).map(|i| { let (y, m) = month_after(y, m, i); month_height(p, s, y, m) }).sum()
}


/// The builder's own blue for its placeholders (WebView, custom widgets), whatever the project's
/// theme: read (65, 54, 230) raw on the VocoStar captures, #4B39EF once converted from the
/// display's profile to sRGB (evidence/capture-tools/to_srgb.py), where Primary is yellow.
pub const BUILDER_PLACEHOLDER_BLUE: Color32 = Color32::from_rgb(0x4B, 0x39, 0xEF);
/// A custom widget placeholder's background: raw (239, 242, 247) all over UserPlayerMedia's
/// black page in the original's builder, #F1F4F8 in sRGB.
pub const BUILDER_PLACEHOLDER_BACKGROUND: Color32 = Color32::from_rgb(0xF1, 0xF4, 0xF8);

fn draw(r: &mut Renderer, n: &Node, rect: Rect, inner: Rect, depth: usize) {
    let s = r.s;
    let p = &n.props;
    let painter = r.painter.clone();
    let rt = r.rt.vals.get(&n.id).cloned().unwrap_or_default();
    let primary = r.tc("Primary");
    let text_col = r.tc("Primary Text");
    let sub = r.tc("Secondary Text");
    let alt = r.tc("Alternate");
    let card_bg = r.tc("Secondary Background");
    match n.kind {
        // ------------------------------------------------ layout
        Kind::ConditionalBuilder => {
            let idx = branch(r, n);
            match n.children.get(idx) {
                // An empty branch shows its name, small and grey, centred at the top: "If",
                // "Else If", "Else" (WidgetsTest capture).
                Some(c) if !r.preview && c.kind == Kind::PlaceholderWidget && c.children.is_empty() => {
                    let last = n.children.len().saturating_sub(1);
                    let name = if idx == 0 { "If" } else if idx == last { "Else" } else { "Else If" };
                    painter.text(pos2(inner.center().x, inner.top() + 20.0 * s), Align2::CENTER_CENTER, name, FontId::proportional(12.0 * s), Color32::from_gray(0x9E));
                }
                Some(c) => {
                    let sz = r.size(c, inner.width(), inner.height());
                    r.draw(c, Rect::from_min_size(inner.min, sz), depth + 1);
                }
                None => {}
            }
            // No outline of its own: the original's canvas draws only the active branch
            // (VocoStar Header capture, 2026-11-15).
        }
        // The original runs the GLSL in the canvas: so does the rebuild for the fills
        // (shader_canvas.rs); a custom shader or an unknown layout keeps the two-colour stand-in.
        Kind::ShaderFill if !p.shader.custom && crate::shaders::preset(&p.shader.preset).is_some_and(|pr| crate::shader_canvas::supported(pr.frag)) && {
            let sh = &p.shader;
            let frag = crate::shaders::preset(&sh.preset).map(|pr| pr.frag).unwrap_or_default();
            let colors: Vec<(String, [f32; 4])> = sh.colors.iter().map(|(k, c)| {
                let c = r.color(c).to_srgba_unmultiplied();
                (k.clone(), [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0, c[3] as f32 / 255.0])
            }).collect();
            let time = if sh.animation_mode == crate::shaders::AnimationMode::Continuous { r.time as f32 } else { sh.time };
            let logical = rect.size() / s.max(0.01);
            let drawn = crate::shader_canvas::paint(&painter.with_clip_rect(painter.clip_rect().intersect(rect)), rect, frag, logical, time, &sh.values, &colors);
            if drawn && sh.animation_mode == crate::shaders::AnimationMode::Continuous { painter.ctx().request_repaint(); }
            drawn
        } => {}
        Kind::ShaderFill => {
            let (top, bottom) = (r.tc("Primary"), r.tc("Secondary"));
            let bands = 24;
            for i in 0..bands {
                let t = i as f32 / (bands - 1) as f32;
                let band = Rect::from_min_max(pos2(rect.left(), rect.top() + rect.height() * i as f32 / bands as f32), pos2(rect.right(), rect.top() + rect.height() * (i + 1) as f32 / bands as f32));
                painter.rect_filled(band, CornerRadius::ZERO, top.lerp_to_gamma(bottom, t));
            }
        }
        // ------------------------------------------------ base elements
        Kind::RichText | Kind::Markdown | Kind::HtmlView => {
            let job = text_job(r, n, inner.width() + 0.5);
            let g = painter.layout_job(job);
            painter.galley(inner.min, g, text_col);
        }
        Kind::Chart => draw_chart(r, p, rect, &painter, text_col),
        Kind::Calendar => {
            use crate::widget_specs as ws;
            let k = Kind::Calendar;
            painter.rect_filled(rect, rr(r, p.radius), r.color(&p.fill));
            let (y0, m0, d) = calendar_month(Some(p));
            // Each kind of date in its theme style (right/strips/calendar: Day of Week, Date,
            // Selected, Today, Booked and Inactive Date Style).
            let font = |key: &str| {
                let st = r.project.theme.style(&ws::text(p, k, key));
                FontId::new(st.size.max(6.0) * s, if st.bold { bold_family() } else { FontFamily::Proportional })
            };
            const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
            let header = ws::text(p, k, "header") != "Hidden";
            // Color, Icon Colors, Header, Show Navigation, Start week on Monday, Cell Radius (right/strips/calendar).
            let icons = r.sc(p, k, "icon_color");
            let cw = rect.width() / 7.0;
            let col = r.sc(p, k, "color");
            let cell_radius = ws::num(p, k, "cell_radius");
            let week_numbers = ws::on(p, k, "week_numbers");
            let classic = ws::text(p, k, "style") == "Classic";
            // Selection: the chosen day; a Date Range runs from it to the second day tapped.
            let sel = rt.sel.map(|x| x as u32).unwrap_or(d);
            let range_end = (ws::text(p, k, "selection") == "Date Range").then(|| rt.num.map(|x| x as u32)).flatten().filter(|e| *e > sel);
            let mut top = rect.top();
            // Months Shown: each month under the one before, the first with the navigation.
            for mi in 0..calendar_months(p) {
                let (y, m) = month_after(y0, m0, mi);
                let block = Rect::from_min_size(pos2(rect.left(), top), vec2(rect.width(), month_height(p, s, y, m)));
                top = block.bottom();
                if header {
                    // WidgetsTest capture: the month centred 18 dp down, a chevron at each end.
                    let title = r.project.theme.style(&ws::text(p, k, "title_style"));
                    painter.text(pos2(block.center().x, block.top() + 18.0 * s), Align2::CENTER_CENTER, format!("{} {}", MONTHS[(m - 1) as usize], y), FontId::new((title.size + 2.0).max(10.0) * s, FontFamily::Proportional), text_col);
                    if mi == 0 && ws::on(p, k, "nav") {
                        painter.text(pos2(block.left() + 12.0 * s, block.top() + 18.0 * s), Align2::CENTER_CENTER, crate::render::icon_glyph("chevron_left"), crate::nav_icons::font(20.0 * s), icons);
                        painter.text(pos2(block.right() - 12.0 * s, block.top() + 18.0 * s), Align2::CENTER_CENTER, crate::render::icon_glyph("chevron_right"), crate::nav_icons::font(20.0 * s), icons);
                    }
                }
                // WidgetsTest capture: "Su Mo Tu…" in the date colour, 63 dp down.
                let days = if ws::on(p, k, "monday") { ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"] } else { ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"] };
                let dow_y = block.top() + if header { 63.0 } else { 14.0 } * s;
                for (i, wd) in days.iter().enumerate() {
                    painter.text(pos2(block.left() + cw * (i as f32 + 0.5), dow_y), Align2::CENTER_CENTER, *wd, font("date_style"), text_col);
                }
                // Booked Dates (one per line, YYYY-MM-DD) of the shown month: struck through, greyed.
                let booked: Vec<u32> = ws::text(p, k, "booked").split(['\n', ',']).filter_map(|line| {
                    let mut parts = line.trim().split('-').map(|v| v.parse::<i32>().ok());
                    match (parts.next().flatten(), parts.next().flatten(), parts.next().flatten()) {
                        (Some(by), Some(bm), Some(bd)) if by == y as i32 && bm == m as i32 => Some(bd as u32),
                        _ => None,
                    }
                }).collect();
                let mut rows_seen: Vec<f32> = Vec::new();
                let days_shown = calendar_days_in(r, block, Some(p), y, m, if mi == 0 { d } else { 1 });
                // Show Outside Days: the days before and after the month, in the Inactive Date Style,
                // filling the first and last rows (and six rows with Fixed Weeks).
                if ws::on(p, k, "outside") && !ws::on(p, k, "week") {
                    if let (Some((_, first)), Some((_, last))) = (days_shown.first(), days_shown.last()) {
                        let (py, pm) = if m == 1 { (y - 1, 12) } else { (y, m - 1) };
                        let lead = ((first.left() - block.left()) / cw).round() as u32;
                        for i in 0..lead {
                            let cell = first.translate(vec2(-cw * (lead - i) as f32, 0.0));
                            painter.text(cell.center(), Align2::CENTER_CENTER, format!("{}", month_len(py, pm) - (lead - 1 - i)), font("inactive_style"), sub);
                        }
                        let rows = calendar_rows(p, y, m);
                        let row_of = |c: &Rect| ((c.top() - first.top()) / first.height()).round() as u32;
                        let mut cell = *last;
                        let mut next_day = 1;
                        loop {
                            cell = if cell.right() + cw / 2.0 > block.right() { Rect::from_min_size(pos2(block.left(), cell.bottom()), cell.size()) } else { cell.translate(vec2(cw, 0.0)) };
                            if row_of(&cell) >= rows || (row_of(&cell) > row_of(last) && !ws::on(p, k, "fixed")) { break; }
                            painter.text(cell.center(), Align2::CENTER_CENTER, format!("{next_day}"), font("inactive_style"), sub);
                            next_day += 1;
                        }
                    }
                }
                let today_d = { let t = today(); if (t.0, t.1) == (y, m) { Some(t.2) } else { None } };
                // A range's band: one strip per week row, from the first day's middle to the last's.
                if let (0, Some(end)) = (mi, range_end) {
                    let mut rows: Vec<(f32, f32, f32, f32)> = vec![];
                    for (day, cell) in days_shown.iter().filter(|(day, _)| *day >= sel && *day <= end) {
                        let left = if *day == sel { cell.center().x } else { cell.left() };
                        let right = if *day == end { cell.center().x } else { cell.right() };
                        match rows.iter_mut().find(|r| (r.0 - cell.center().y).abs() < 1.0) {
                            Some(r) => { r.1 = r.1.min(left); r.2 = r.2.max(right); }
                            None => rows.push((cell.center().y, left, right, cell.width().min(cell.height()) - 6.0 * s)),
                        }
                    }
                    for (cy, left, right, side) in rows {
                        if right > left { painter.rect_filled(Rect::from_min_max(pos2(left, cy - side / 2.0), pos2(right, cy + side / 2.0)), CornerRadius::ZERO, col.gamma_multiply(0.25)); }
                    }
                }
                for (day, cell) in days_shown {
                    // The chosen day (and a range's last) belong to the first month shown.
                    let on = mi == 0 && (day == sel || range_end == Some(day));
                    let inside = mi == 0 && range_end.is_some_and(|e| day > sel && day < e);
                    let side = cell.width().min(cell.height()) - 6.0 * s;
                    // Classic (FlutterFlowCalendar over table_calendar): round marks, today in a lighter
                    // one; Modern: a square with the Cell Radius.
                    if classic {
                        if on { painter.circle_filled(cell.center(), side / 2.0, col); }
                        else if today_d == Some(day) && !inside { painter.circle_filled(cell.center(), side / 2.0, col.gamma_multiply(0.45)); }
                    } else if on && rt.sel.is_some() {
                        painter.rect_filled(Rect::from_center_size(cell.center(), Vec2::splat(side)), rr(r, cell_radius.min(side / s / 2.0)), col);
                    } else if on || (today_d == Some(day) && !inside) {
                        // Today, nothing picked yet: Color at a fifth over the page, its date dark
                        // (WidgetsTest capture: #DCD9FB under "16", 38 dp square).
                        let side = cell.width().min(cell.height()) - 2.0 * s;
                        painter.rect_filled(Rect::from_center_size(cell.center(), Vec2::splat(side)), rr(r, cell_radius.min(side / s / 2.0)), col.gamma_multiply(0.2));
                    }
                    let is_booked = booked.contains(&day);
                    let colour = if on && rt.sel.is_some() { Color32::WHITE } else if is_booked { sub } else { text_col };
                    let style = if on { "selected_style" } else if is_booked { "booked_style" } else if today_d == Some(day) { "today_style" } else { "date_style" };
                    let g = painter.layout_no_wrap(format!("{day}"), font(style), colour);
                    let at = cell.center() - g.size() / 2.0;
                    if is_booked { painter.line_segment([pos2(at.x - 1.0, cell.center().y), pos2(at.x + g.size().x + 1.0, cell.center().y)], Stroke::new(1.0, colour)); }
                    painter.galley(at, g, colour);
                    // Show Week Numbers: the ISO week of each row, at the left edge.
                    if week_numbers && !rows_seen.iter().any(|yy| (yy - cell.center().y).abs() < 1.0) {
                        rows_seen.push(cell.center().y);
                        let col_index = ((cell.center().x - block.left()) / cw).floor() as i64;
                        let monday = day as i64 - col_index + 1;
                        painter.text(pos2(block.left() + 4.0 * s, cell.center().y), Align2::LEFT_CENTER, format!("{}", iso_week(y as i32, m, monday)), FontId::proportional(10.0 * s), sub);
                    }
                }
            }
        }
        Kind::PaginatedDataTable => draw_paginated_table(r, n, rect, depth),
        Kind::DataTable => {
            painter.rect_filled(rect, rr(r, p.radius), r.color(&p.fill));
            let cols = p.options.len().max(1);
            let cw = rect.width() / cols as f32;
            let row_h = 48.0 * s;
            for (i, c) in p.options.iter().enumerate() {
                painter.text(pos2(rect.left() + cw * i as f32 + 14.0 * s, rect.top() + row_h / 2.0), Align2::LEFT_CENTER, c, FontId::new(13.0 * s, bold_family()), sub);
            }
            for row in 0..p.columns.max(1) {
                let y = rect.top() + row_h * (row as f32 + 1.0);
                painter.line_segment([pos2(rect.left(), y), pos2(rect.right(), y)], Stroke::new(1.0, alt));
                for i in 0..cols {
                    let cell = if i == 0 { format!("Row {}", row + 1) } else { format!("Value {}", i) };
                    painter.text(pos2(rect.left() + cw * i as f32 + 14.0 * s, y + row_h / 2.0), Align2::LEFT_CENTER, cell, FontId::proportional(13.5 * s), text_col);
                }
            }
        }
        Kind::Barcode => {
            // Dimensions, value, Foreground / Background colours and Show Text from the property
            // sheet (right/strips/barcode): a 2D code as a grid of modules, a 1D code as bars.
            use crate::widget_specs as ws;
            let k = Kind::Barcode;
            let col = r.sc(p, k, "fg");
            painter.rect_filled(rect, CornerRadius::ZERO, r.sc(p, k, "bg"));
            let value = ws::text(p, k, "value");
            let two_d = ws::text(p, k, "dims") != "1D Barcode";
            let show_text = !two_d && ws::on(p, k, "show_text");
            // Each Barcode Type its own pattern: the value and the type pick the modules.
            let kind_name = if two_d { ws::text(p, k, "type") } else { ws::text(p, k, "type1") };
            let mut seed: u32 = kind_name.bytes().chain(value.bytes()).fold(2166136261u32, |h, b| (h ^ b as u32).wrapping_mul(16777619));
            let mut next = || { seed = seed.wrapping_mul(1103515245).wrapping_add(12345); seed >> 16 };
            let module = |area: Rect, cols: usize, rows: usize, x: usize, y: usize| {
                let (cw, ch) = (area.width() / cols as f32, area.height() / rows as f32);
                painter.rect_filled(Rect::from_min_size(area.min + vec2(x as f32 * cw, y as f32 * ch), vec2(cw + 0.3, ch + 0.3)), CornerRadius::ZERO, col);
            };
            if two_d && kind_name == "PDF417" {
                // Stacked rows between a start and a stop pattern, as wide as the box.
                let area = Rect::from_center_size(rect.center(), vec2(rect.width(), rect.width().min(rect.height()) * 0.45));
                let (cols, rows) = (58, 12);
                let start_stop = [1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 0, 1, 0, 0, 0, 0, 0];
                for y in 0..rows { for x in 0..cols {
                    let on = if x < 17 { start_stop[x] == 1 } else if x >= cols - 17 { start_stop[16 - (x - (cols - 17))] == 1 || x == cols - 1 } else { next() % 2 == 0 };
                    if on { module(area, cols, rows, x, y); }
                } }
            } else if two_d {
                let side = rect.width().min(rect.height());
                let area = Rect::from_center_size(rect.center(), Vec2::splat(side));
                let cells: usize = match kind_name.as_str() { "Data Matrix" => 18, "Aztec" => 19, _ => 25 };
                for y in 0..cells { for x in 0..cells {
                    let on = match kind_name.as_str() {
                        // Data Matrix: a solid L on the left and bottom, alternating top and right edges.
                        "Data Matrix" => if x == 0 || y == cells - 1 { true } else if y == 0 { x % 2 == 0 } else if x == cells - 1 { y % 2 == 1 } else { next() % 2 == 0 },
                        // Aztec: a bullseye of square rings in the middle.
                        "Aztec" => {
                            let c = cells / 2;
                            let ring = x.abs_diff(c).max(y.abs_diff(c));
                            if ring <= 5 { ring % 2 == 0 } else { next() % 2 == 0 }
                        }
                        // QR-Code: three finder squares in the corners.
                        _ => {
                            let finder = |a: usize, b: usize| a < 7 && b < 7;
                            if finder(x, y) || finder(cells - 1 - x, y) || finder(x, cells - 1 - y) {
                                let (fx, fy) = (if x < 7 { x } else if cells - 1 - x < 7 { cells - 1 - x } else { x }, if y < 7 { y } else { cells - 1 - y });
                                fx == 0 || fy == 0 || fx == 6 || fy == 6 || (2..=4).contains(&fx) && (2..=4).contains(&fy)
                            } else { next() % 2 == 0 }
                        }
                    };
                    if on { module(area, cells, cells, x, y); }
                } }
            } else {
                let text_h = if show_text { 18.0 * s } else { 0.0 };
                let bars = Rect::from_min_max(rect.min, pos2(rect.right(), rect.bottom() - text_h));
                // EAN / UPC codes run their guard bars down beside the digits.
                let guards = matches!(kind_name.as_str(), "EAN-13" | "EAN-8" | "UPC-A");
                // Code 39 and ITF use narrow and wide bars only; the others four widths.
                let widths: &[f32] = if matches!(kind_name.as_str(), "Code 39" | "ITF") { &[1.0, 3.0] } else { &[1.0, 2.0, 3.0, 4.0] };
                let total = bars.width();
                let mut x = bars.left();
                let mut black = true;
                let mut index = 0;
                while x < bars.right() {
                    let w = widths[next() as usize % widths.len()] * 1.4 * s;
                    let guard = guards && (index < 3 || (x - bars.left() - total / 2.0).abs() < 4.0 * s || bars.right() - x < 8.0 * s);
                    let bottom = if guard { rect.bottom() - text_h / 2.0 } else { bars.bottom() };
                    if black { painter.rect_filled(Rect::from_min_max(pos2(x, bars.top()), pos2((x + w).min(bars.right()), bottom)), CornerRadius::ZERO, col); }
                    black = !black;
                    x += w;
                    index += 1;
                }
                if show_text { painter.text(pos2(rect.center().x, rect.bottom() - 8.0 * s), Align2::CENTER_CENTER, &value, FontId::monospace(12.0 * s), col); }
            }
        }
        Kind::LottieAnimation | Kind::RiveAnimation => {
            // FlutterFlow's canvas plays a Lottie with Auto Animate on (three captures of VocoStar's
            // onboard05 a second apart differ); the panel's "Preview Animations" (spec "preview")
            // plays it too. Animation Type Once stops after one run.
            let auto = crate::widget_specs::on(p, n.kind, "auto");
            let playing = auto || crate::widget_specs::on(p, Kind::RiveAnimation, "preview");
            let once = crate::widget_specs::text(p, n.kind, "type") == "Once";
            let run = r.time - if r.preview { r.anim_t0 } else { 0.0 };
            // The file's own frames when it can be read; nothing in its place otherwise (no
            // drawing of our own: the file is what the canvas shows).
            let path = crate::widget_specs::text(p, n.kind, "path");
            if let Some(anim) = (n.kind == Kind::LottieAnimation).then(|| crate::lottie::load(painter.ctx(), &path)).flatten() {
                let length = ((anim.op - anim.ip) / anim.fr.max(1.0)) as f64;
                let t = if !playing { 0.0 } else if once { run.min(length - 1e-3) } else { run };
                if playing && !(once && run >= length) { painter.ctx().request_repaint(); }
                crate::lottie::paint(&painter, &anim, rect, t, &crate::widget_specs::text(p, n.kind, "fit"));
            }
        }
        Kind::MediaDisplay => {
            use crate::widget_specs as ws;
            let k = Kind::MediaDisplay;
            // The sheet's Border Radius (8 until set, as the export), Media Path and UI Builder View (Image or Video) once set.
            let radius = ws::num(p, k, "radius");
            let path = if p.spec.contains_key("path") { ws::text(p, k, "path") } else { p.label.clone() };
            let seed = if p.spec.contains_key("path") { path.bytes().fold(2166136261u32, |h, b| (h ^ b as u32).wrapping_mul(16777619)) } else { p.image_seed };
            let video = if p.spec.contains_key("view") { ws::text(p, k, "view") == "Video" } else { path.ends_with(".mp4") };
            let hue = (seed.wrapping_mul(2654435761) >> 8) % 360;
            if video {
                painter.rect_filled(rect, rr(r, radius), Color32::from_rgb(0x12, 0x14, 0x18));
                // Auto Play (and Loop Video) in a preview.
                let playing = r.preview && rt.on.unwrap_or(ws::on(p, k, "autoplay"));
                let played = (r.time - r.anim_t0) * 0.05;
                let prog = if !playing { 0.0 } else if ws::on(p, k, "loop") { (played % 1.0) as f32 } else { played.min(1.0) as f32 };
                if playing { painter.ctx().request_repaint(); } else { play_button(r, rect.center(), 22.0, Color32::from_white_alpha(50)); }
                if ws::on(p, k, "controls") { video_controls(r, rect, playing, prog, ws::on(p, k, "speed"), ws::on(p, k, "fullscreen"), primary); }
            } else if !path.trim().is_empty() {
                // The photo itself (WidgetsTest capture: a picsum photo, 300 x 300).
                let _ = hue;
                // Its Box Fit (Cover until set), as the export.
                use crate::model::ImageFit as Fit;
                let fit_name = crate::codegen::fit_dart(&ws::text(p, k, "fit"));
                let fit = [Fit::Cover, Fit::Contain, Fit::Fill, Fit::FitWidth, Fit::FitHeight, Fit::None, Fit::ScaleDown].into_iter().find(|f| f.dart() == fit_name).unwrap_or(Fit::Cover);
                crate::media::paint_on_canvas(&painter, r.rt.resolve(&path).trim(), rect, fit, radius * s);
            }
        }
        // An unfilled slot (`widgets::child_slot::build` reserves it in the editor only): a dotted box reading
        // "Child Widget" (FFChildSlotClass.internalBuild 0xb64fb0).
        Kind::ChildSlot => {
            let col = r.tc("Secondary Text");
            dashed_rect(&painter, rect, col, s);
            painter.text(rect.center(), Align2::CENTER_CENTER, "Child Widget", FontId::proportional(13.0 * s), col);
        }
        Kind::LanguageSelector => {
            // Background, Border Radius and Border Color from the property sheet (right/strips/languageselector).
            let radius = crate::widget_specs::num(p, n.kind, "radius");
            painter.rect_filled(rect, rr(r, radius), r.sc(p, n.kind, "background"));
            painter.rect_stroke(rect, rr(r, radius), Stroke::new(2.0 * s, r.sc(p, n.kind, "border")), StrokeKind::Inside);
            let lang = p.options.get(rt.sel.unwrap_or(0)).cloned().unwrap_or_default();
            // With Hide Flags off a flag-sized mark precedes the name (the editor has no colour
            // emoji; the exported app shows the country's flag emoji).
            // WidgetsTest capture: the language's name at 12 dp from the start, a down chevron at the
            // end; the flag is an emoji the exported app draws (the editor has none to show).
            painter.text(rect.left_center() + vec2(12.0 * s, 0.0), Align2::LEFT_CENTER, lang, FontId::proportional(14.0 * s), text_col);
            let icon = match crate::widget_specs::color(p, n.kind, "icon") { crate::model::ColorRef::None => text_col, c => r.color(&c) };
            painter.text(rect.right_center() - vec2(24.0 * s, 0.0), Align2::CENTER_CENTER, crate::render::icon_glyph("keyboard_arrow_down"), crate::nav_icons::font(22.0 * s), icon);
        }
        Kind::PlacePicker => {
            // Fill, Border Color / Width / Radius and the icon from the property sheet (right/strips/placepicker).
            use crate::widget_specs as ws;
            let k = Kind::PlacePicker;
            let radius = ws::num(p, k, "radius");
            elevation_shadow(r, rect, radius, ws::num(p, k, "elevation"));
            painter.rect_filled(rect, rr(r, radius), r.sc(p, k, "fill"));
            let bw = ws::num(p, k, "border_w");
            if bw > 0.0 { painter.rect_stroke(rect, rr(r, radius), Stroke::new(bw * s, r.sc(p, k, "border")), StrokeKind::Inside); }
            let label = if rt.text.is_empty() { p.text.clone() } else { rt.text.clone() };
            let font = FontId::new(if p.font_size > 0.0 { p.font_size } else { 15.0 } * s, bold_family());
            let tw = painter.layout_no_wrap(label.clone(), font.clone(), Color32::WHITE).size().x;
            let icon = ws::text(p, k, "icon");
            let isz = ws::num(p, k, "icon_size").max(6.0) * s;
            let left = rect.center().x - (tw + isz + 6.0 * s) / 2.0;
            painter.text(pos2(left + isz / 2.0, rect.center().y), Align2::CENTER_CENTER, crate::render::icon_glyph(&icon), crate::icon_picker::font(&icon, isz), r.sc(p, k, "icon_color"));
            let tc = if p.color == crate::model::ColorRef::None { Color32::WHITE } else { r.color(&p.color) };
            painter.text(pos2(left + isz + 6.0 * s, rect.center().y), Align2::LEFT_CENTER, label, font, tc);
        }
        // ------------------------------------------------ media and maps
        // The original's builder can't play YouTube on macOS: a white 16:9 box (WidgetsTest capture).
        Kind::YoutubePlayer if !r.preview => {
            painter.rect_filled(rect, CornerRadius::ZERO, Color32::WHITE);
        }
        // The video itself (its first frame on the canvas, playing in a preview) under the
        // original's player controls (Chewie's desktop controls, WidgetsTest capture).
        Kind::VideoPlayer if matches!(crate::video::poster(painter.ctx(), &video_source(p)), crate::video::State::Ready(_)) => {
            use crate::widget_specs as ws;
            let k = Kind::VideoPlayer;
            let crate::video::State::Ready(poster) = crate::video::poster(painter.ctx(), &video_source(p)) else { return };
            let auto = ws::on(p, k, "autoplay");
            let playing = rt.on.unwrap_or(auto) && r.preview;
            let looping = ws::on(p, k, "loop");
            painter.rect_filled(rect, rr(r, p.radius), Color32::BLACK);
            let (texture, played) = if playing {
                crate::video::playing_frame(painter.ctx(), n.id, &video_source(p), looping, &poster).unwrap_or((poster.texture.clone(), 0.0))
            } else { (poster.texture.clone(), 0.0) };
            // Fitted inside the box (BoxFit.contain on black), as the player shows it.
            let ratio = poster.size[0] as f32 / poster.size[1].max(1) as f32;
            let fit = if rect.width() / rect.height().max(1.0) > ratio { vec2(rect.height() * ratio, rect.height()) } else { vec2(rect.width(), rect.width() / ratio) };
            let pic = Rect::from_center_size(rect.center(), fit);
            painter.with_clip_rect(rect.intersect(painter.clip_rect())).image(texture.id(), pic, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            if ws::on(p, k, "controls") && !playing {
                // Paused: the picture dimmed, a play button in the middle, the bar and row below.
                painter.rect_filled(rect, rr(r, p.radius), Color32::from_black_alpha(70));
                painter.circle_filled(rect.center(), 27.0 * s, Color32::from_black_alpha(120));
                painter.text(rect.center(), Align2::CENTER_CENTER, crate::render::icon_glyph("play_arrow"), crate::nav_icons::font(30.0 * s), Color32::WHITE);
            }
            if ws::on(p, k, "controls") {
                let white = Color32::WHITE;
                let bar_y = rect.bottom() - 58.0 * s;
                let (l, rgt) = (rect.left() + 12.0 * s, rect.right() - 12.0 * s);
                let track = Rect::from_min_max(pos2(l, bar_y - 5.0 * s), pos2(rgt, bar_y + 5.0 * s));
                painter.rect_filled(track, CornerRadius::same((5.0 * s) as u8), Color32::from_white_alpha(90));
                let progress = if poster.duration > 0.0 { (played / poster.duration).clamp(0.0, 1.0) } else { 0.0 };
                let knob = pos2(l + 6.0 * s + (rgt - l - 12.0 * s) * progress, bar_y);
                painter.circle_filled(knob, 6.0 * s, Color32::from_rgb(0x42, 0x8E, 0xF4));
                let row_y = rect.bottom() - 28.0 * s;
                let icon = |x: f32, name: &str, size: f32| { painter.text(pos2(x, row_y), Align2::CENTER_CENTER, crate::render::icon_glyph(name), crate::nav_icons::font(size * s), white); };
                icon(rect.left() + 31.0 * s, if playing { "pause" } else { "play_arrow" }, 24.0);
                icon(rect.left() + 70.0 * s, "volume_off", 22.0);
                painter.text(pos2(rect.left() + 97.0 * s, row_y), Align2::LEFT_CENTER, format!("{} / {}", crate::video::clock(played), crate::video::clock(poster.duration)), FontId::proportional(14.0 * s), white);
                icon(rect.right() - 18.0 * s, "settings", 22.0);
            }
            if playing { painter.ctx().request_repaint(); }
        }
        Kind::VideoPlayer | Kind::MuxBroadcast | Kind::YoutubePlayer => {
            use crate::widget_specs as ws;
            let k = n.kind;
            // While the video is read, or without ffmpeg, or for a stream that won't open: the
            // player's dark box (no picture of our own).
            if k == Kind::VideoPlayer { let _ = crate::video::poster(painter.ctx(), &video_source(p)); }
            painter.rect_filled(rect, rr(r, p.radius), Color32::from_rgb(0x12, 0x14, 0x18));
            // Auto Play starts it in a preview; without Loop Video it stops at the end.
            let auto = k == Kind::VideoPlayer && ws::on(p, k, "autoplay");
            let playing = rt.on.unwrap_or(auto) && r.preview;
            let looping = k != Kind::VideoPlayer || ws::on(p, k, "loop");
            let played = (r.time - r.anim_t0) * 0.05;
            let prog = if !playing { 0.0 } else if looping { (played % 1.0) as f32 } else { played.min(1.0) as f32 };
            if playing && prog < 1.0 { painter.ctx().request_repaint(); }
            if n.kind == Kind::YoutubePlayer {
                let b = Rect::from_center_size(rect.center(), vec2(64.0 * s, 44.0 * s));
                painter.rect_filled(b, rr(r, 12.0), Color32::from_rgb(0xE6, 0x2B, 0x1E));
                let t = 11.0 * s;
                let c = b.center();
                painter.add(Shape::convex_polygon(vec![c + vec2(-t * 0.6, -t), c + vec2(t, 0.0), c + vec2(-t * 0.6, t)], Color32::WHITE, Stroke::NONE));
                // Show Controls: YouTube's bar with Mute Video's muted speaker and the full screen button.
                if ws::on(p, k, "controls") {
                    let bar_y = rect.bottom() - 14.0 * s;
                    painter.line_segment([pos2(rect.left() + 12.0 * s, bar_y - 12.0 * s), pos2(rect.right() - 12.0 * s, bar_y - 12.0 * s)], Stroke::new(3.0 * s, Color32::from_white_alpha(60)));
                    painter.line_segment([pos2(rect.left() + 12.0 * s, bar_y - 12.0 * s), pos2(rect.left() + 12.0 * s + (rect.width() - 24.0 * s) * prog, bar_y - 12.0 * s)], Stroke::new(3.0 * s, Color32::from_rgb(0xE6, 0x2B, 0x1E)));
                    let white = Color32::from_white_alpha(230);
                    painter.text(pos2(rect.left() + 20.0 * s, bar_y), Align2::CENTER_CENTER, "▶", FontId::proportional(11.0 * s), white);
                    let speaker = if ws::on(p, k, "mute") { "volume_off" } else { "volume_up" };
                    painter.text(pos2(rect.left() + 42.0 * s, bar_y), Align2::CENTER_CENTER, crate::render::icon_glyph(speaker), crate::icon_picker::font(speaker, 14.0 * s), white);
                    if ws::on(p, k, "fullscreen") { painter.text(pos2(rect.right() - 20.0 * s, bar_y), Align2::CENTER_CENTER, "⛶", FontId::proportional(13.0 * s), white); }
                }
            } else {
                if !playing { play_button(r, rect.center(), 26.0, Color32::from_white_alpha(50)); }
                // Show Controls (on by default), with the speed menu and full screen buttons it allows.
                if k == Kind::MuxBroadcast || ws::on(p, k, "controls") {
                    let (speed, full) = if k == Kind::VideoPlayer { (ws::on(p, k, "speed"), ws::on(p, k, "fullscreen")) } else { (false, true) };
                    video_controls(r, rect, playing, prog, speed, full, primary);
                }
            }
            if n.kind == Kind::MuxBroadcast {
                let badge = Rect::from_min_size(rect.min + vec2(12.0 * s, 12.0 * s), vec2(62.0 * s, 24.0 * s));
                painter.rect_filled(badge, rr(r, 6.0), Color32::from_rgb(0xE5, 0x39, 0x35));
                painter.text(badge.center(), Align2::CENTER_CENTER, if playing { "● LIVE" } else { "● Ready" }, FontId::new(11.0 * s, bold_family()), Color32::WHITE);
            }
        }
        Kind::AudioPlayer => {
            // The panel's Fill / Playback Button / Active / Inactive Track colours and title.
            let spec = |key: &str| r.color(&crate::widget_specs::color(p, Kind::AudioPlayer, key));
            let (button, active, inactive) = (spec("button"), spec("active"), spec("inactive"));
            elevation_shadow(r, rect, p.radius, crate::widget_specs::num(p, Kind::AudioPlayer, "elevation"));
            painter.rect_filled(rect, rr(r, p.radius), spec("fill"));
            let playing = rt.on.unwrap_or(false) && r.preview;
            let c = rect.left_center() + vec2(36.0 * s, 0.0);
            r.painter.circle_filled(c, 22.0 * s, button);
            if playing {
                painter.text(c, Align2::CENTER_CENTER, "❚❚", FontId::proportional(14.0 * s), Color32::WHITE);
            } else {
                play_button(r, c, 22.0, button);
            }
            let title = crate::widget_specs::text(p, Kind::AudioPlayer, "title");
            let title = if title.trim().is_empty() { p.text.clone() } else { title };
            let title_col = if p.color == ColorRef::None { text_col } else { r.color(&p.color) };
            painter.text(rect.left_top() + vec2(72.0 * s, 24.0 * s), Align2::LEFT_CENTER, &title, FontId::new(15.0 * s, bold_family()), title_col);
            let prog = if playing { ((r.time * 0.03) % 1.0) as f32 } else { 0.0 };
            let l = rect.left() + 72.0 * s;
            let rgt = rect.right() - 16.0 * s;
            let y = rect.top() + 50.0 * s;
            painter.line_segment([pos2(l, y), pos2(rgt, y)], Stroke::new(4.0 * s, inactive));
            painter.line_segment([pos2(l, y), pos2(l + (rgt - l) * prog, y)], Stroke::new(4.0 * s, active));
            // Playback Duration Text Style (theme style, size, colour).
            let (dfont, dcol) = r.spec_text_look(p, Kind::AudioPlayer, "duration", true, 11.0, sub);
            painter.text(pos2(l, y + 16.0 * s), Align2::LEFT_CENTER, format!("0:{:02}", (prog * 60.0) as u32), dfont.clone(), dcol);
            painter.text(pos2(rgt, y + 16.0 * s), Align2::RIGHT_CENTER, "1:00", dfont, dcol);
        }
        // The original's builder draws no page: a "WebView Placeholder" box at the top left, in
        // Primary with its diagonals (VocoStar PrivacyPolicy and TermsOfUse captures, 2026-11-15).
        Kind::WebView if !r.preview => {
            let primary = BUILDER_PLACEHOLDER_BLUE;
            let g = painter.layout_no_wrap("WebView Placeholder".into(), FontId::proportional(14.0 * s), primary);
            let b = Rect::from_min_size(rect.min, g.size() + vec2(24.0 * s, 24.0 * s)).intersect(rect);
            let clip = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
            clip.line_segment([b.left_top(), b.right_bottom()], Stroke::new(1.5 * s, primary));
            clip.line_segment([b.right_top(), b.left_bottom()], Stroke::new(1.5 * s, primary));
            clip.rect_filled(Rect::from_center_size(b.center(), g.size() + vec2(4.0 * s, 0.0)), CornerRadius::ZERO, r.tc("Primary Background"));
            clip.rect_stroke(b, CornerRadius::ZERO, Stroke::new(2.0 * s, primary), StrokeKind::Inside);
            clip.galley(b.center() - g.size() / 2.0, g, primary);
        }
        Kind::WebView => {
            painter.rect_filled(rect, rr(r, 8.0), card_bg);
            let bar = Rect::from_min_size(rect.min, vec2(rect.width(), 40.0 * s));
            painter.rect_filled(bar, rr(r, 8.0), r.tc("Primary Background"));
            let url = Rect::from_min_max(bar.min + vec2(40.0 * s, 8.0 * s), bar.max - vec2(12.0 * s, 8.0 * s));
            painter.rect_filled(url, rr(r, 12.0), card_bg);
            use crate::widget_specs as ws;
            let k = Kind::WebView;
            // Load content from HTML: its text shown (tags left out); else the Webview URL once set.
            let html = ws::on(p, k, "html_on");
            let address = if html { "about:blank".to_string() } else if p.spec.contains_key("url") { ws::text(p, k, "url") } else { p.label.clone() };
            painter.text(url.left_center() + vec2(10.0 * s, 0.0), Align2::LEFT_CENTER, format!("🔒 {address}"), FontId::proportional(12.0 * s), sub);
            painter.text(bar.left_center() + vec2(18.0 * s, 0.0), Align2::CENTER_CENTER, "⟳", FontId::proportional(14.0 * s), sub);
            let body = Rect::from_min_max(pos2(rect.left(), bar.bottom()), rect.max).shrink(16.0 * s);
            if html {
                let mut text = String::new();
                let mut in_tag = false;
                for c in ws::text(p, k, "html").chars() {
                    match c { '<' => { in_tag = true; text.push(' '); } '>' => in_tag = false, _ if !in_tag => text.push(c), _ => {} }
                }
                let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
                let g = painter.layout(text, FontId::proportional(14.0 * s), text_col, body.width());
                painter.with_clip_rect(body.intersect(painter.clip_rect())).galley(body.min, g, text_col);
            } else {
                skeleton(&painter, body, alt, s);
            }
        }
        // The original renders the document; the editor has no PDF engine: the page (A4, fitted to
        // the height as the capture shows it), blank rather than with lines of its own.
        Kind::PdfViewer if !r.preview => {
            let page = Rect::from_center_size(rect.center(), vec2(rect.height() / 1.414, rect.height()));
            painter.rect_filled(page.intersect(rect), CornerRadius::ZERO, Color32::WHITE);
        }
        Kind::PdfViewer => {
            painter.rect_filled(rect, CornerRadius::ZERO, Color32::from_gray(0x52));
            let page = Rect::from_center_size(rect.center(), vec2(rect.width() * 0.7, rect.height() * 0.86));
            // Horizontal Scroll: pages side by side, the next one showing at the right edge.
            let horizontal = crate::widget_specs::on(p, Kind::PdfViewer, "horizontal");
            let page = if horizontal { page.translate(vec2(-rect.width() * 0.12, 0.0)) } else { page };
            let clip = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
            for i in 0..if horizontal { 2 } else { 1 } {
                let at = page.translate(vec2((page.width() + 12.0 * s) * i as f32, 0.0));
                clip.rect_filled(at, CornerRadius::ZERO, Color32::WHITE);
                skeleton(&clip, at.shrink(14.0 * s), Color32::from_gray(210), s);
            }
            let tag = Rect::from_center_size(pos2(rect.center().x, rect.bottom() - 14.0 * s), vec2(50.0 * s, 18.0 * s));
            painter.rect_filled(tag, rr(r, 9.0), Color32::from_black_alpha(140));
            painter.text(tag.center(), Align2::CENTER_CENTER, format!("{} / 3", rt.sel.unwrap_or(0) + 1), FontId::proportional(11.0 * s), Color32::WHITE);
        }
        // The original's builder on macOS draws no map: the plugin's message (Google Map) or the
        // static map's missing-key message, as the WidgetsTest captures show them.
        Kind::GoogleMap if !r.preview => {
            let g = painter.layout("TargetPlatform.macOS is not yet supported by the maps plugin".into(), FontId::proportional(14.0 * s), Color32::from_gray(0x14), rect.width());
            painter.with_clip_rect(rect.intersect(painter.clip_rect())).galley(rect.min, g, Color32::from_gray(0x14));
        }
        Kind::StaticMap if !r.preview && crate::widget_specs::text(p, Kind::StaticMap, "key").trim().is_empty() => {
            let mut job = egui::text::LayoutJob::simple("Please\nenter\na valid\nAPI Key".into(), FontId::proportional(14.0 * s), Color32::from_gray(0x14), f32::INFINITY);
            job.halign = egui::Align::Center;
            let g = painter.layout_job(job);
            painter.galley(pos2(rect.center().x, rect.center().y - g.size().y / 2.0), g, Color32::from_gray(0x14));
        }
        Kind::GoogleMap | Kind::StaticMap => {
            use crate::widget_specs as ws;
            let k = n.kind;
            let google = k == Kind::GoogleMap;
            // The tiles' colours: Google's Map Type and Map Style (the styles of mapstyle.withgoogle.com),
            // or the Mapbox style of a static map. (land, park, water, road, main road)
            let rgb = |v: u32| Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8);
            let style = if google {
                match ws::text(p, k, "map_type").as_str() {
                    "Satellite" | "Hybrid" => "Satellite".to_string(),
                    "Terrain" => "Terrain".to_string(),
                    _ => ws::text(p, k, "map_style"),
                }
            } else { ws::text(p, k, "style") };
            let [land, park, water, road, main] = match style.as_str() {
                "Silver" => [0xf5f5f5, 0xe5e5e5, 0xc9c9c9, 0xffffff, 0xdadada],
                "Retro" => [0xebe3cd, 0xa5b076, 0xb9d3c2, 0xf5f1e6, 0xf8c967],
                "Dark" => if google { [0x212121, 0x181818, 0x000000, 0x2c2c2c, 0x3c3c3c] } else { [0x343332, 0x2f3a2f, 0x191a1a, 0x454545, 0x565656] },
                "Night" => [0x242f3e, 0x263c3f, 0x17263c, 0x38414e, 0x746855],
                "Aubergine" => [0x1d2c4d, 0x023e58, 0x0e1626, 0x304a7d, 0x2c6675],
                "Satellite" => [0x4a5a3a, 0x3d5230, 0x1f3b4d, 0x8c8c7a, 0xb0a890],
                "Terrain" => [0xe8e4d8, 0xc9dfaf, 0xa3ccff, 0xffffff, 0xfdfcf8],
                "Light" => [0xf2f3f0, 0xe0e7dc, 0xcad2d3, 0xffffff, 0xffffff],
                "Streets" => [0xf8f4f0, 0xd8e8c8, 0xa0c8f0, 0xffffff, 0xfdd8a0],
                "Outdoors" => [0xefe9e1, 0xc8dfb0, 0x9fc8e8, 0xffffff, 0xf7c46c],
                _ => [0xece8df, 0xc8e6c0, 0xaad3f0, 0xffffff, 0xf6cf65],
            }.map(rgb);
            // A static map's own Border Radius once set.
            let radius = if !google && p.spec.contains_key("radius") { ws::num(p, k, "radius") } else { p.radius };
            painter.rect_filled(rect, rr(r, radius), land);
            let clip = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
            // Where and how close: the centre moves the streets, the zoom spaces them, a static map's
            // Rotation turns them and its Tilt flattens them.
            let zoom = rt.num.unwrap_or_else(|| if p.spec.contains_key("zoom") || p.value == 0.0 { ws::num(p, k, "zoom") } else { p.value });
            let scale = 2f32.powf(((zoom - 12.0) * 0.5).clamp(-3.0, 3.0));
            let step = 46.0 * s * scale;
            let (lat, lng) = (ws::text(p, k, "lat").trim().parse::<f32>().unwrap_or(0.0), ws::text(p, k, "lng").trim().parse::<f32>().unwrap_or(0.0));
            let shift = vec2((lng * 997.0).rem_euclid(1.0), (lat * 991.0).rem_euclid(1.0)) * step;
            let angle = if google { 0.0 } else { ws::num(p, k, "rotation").to_radians() };
            let squash = if google { 1.0 } else { ws::num(p, k, "tilt").clamp(0.0, 60.0).to_radians().cos() };
            let rot = egui::emath::Rot2::from_angle(angle);
            let c = rect.center();
            let at = |q: Vec2| c + rot * vec2(q.x, q.y * squash);
            let reach = rect.size().length();
            clip.circle_filled(at(vec2(-rect.width() * 0.25, -rect.height() * 0.2) * scale + shift), rect.height() * 0.22 * scale, park);
            clip.add(Shape::convex_polygon([vec2(0.12, 0.08), vec2(0.62, 0.08), vec2(0.62, 0.58), vec2(0.12, 0.58)].iter().map(|q| at(vec2(q.x * rect.width(), q.y * rect.height()) * scale + shift)).collect(), water, Stroke::NONE));
            let mut x = -reach;
            while x < reach {
                clip.line_segment([at(vec2(x, -reach) + shift), at(vec2(x + 18.0 * s, reach) + shift)], Stroke::new(3.0 * s, road));
                x += step;
            }
            let mut y = -reach;
            while y < reach {
                clip.line_segment([at(vec2(-reach, y) + shift), at(vec2(reach, y - 10.0 * s) + shift)], Stroke::new(3.0 * s, road));
                y += step * 0.8;
            }
            let highway = [at(vec2(-reach, 20.0 * s) + shift * 0.5), at(vec2(reach, -30.0 * s) + shift * 0.5)];
            clip.line_segment(highway, Stroke::new(6.0 * s, main));
            // Show Traffic on Map: the highway in traffic colours.
            if google && ws::on(p, k, "traffic") {
                let traffic = [rgb(0x16e0a0), rgb(0xf5a623), rgb(0xe53935)];
                for (i, colour) in traffic.iter().enumerate() {
                    let a = highway[0] + (highway[1] - highway[0]) * (i as f32 / 3.0);
                    let b = highway[0] + (highway[1] - highway[0]) * ((i + 1) as f32 / 3.0);
                    clip.line_segment([a, b], Stroke::new(4.0 * s, *colour));
                }
            }
            // The marker: a static map's Map Marker Color; a Google map's Marker Color, shown once
            // it has markers.
            let marker = if google {
                (ws::text(p, k, "markers") != "None").then(|| {
                    let hue = match ws::text(p, k, "marker_color").as_str() {
                        "Red" => 0.0, "Orange" => 30.0, "Yellow" => 60.0, "Green" => 120.0, "Cyan" => 180.0,
                        "Azure" => 210.0, "Blue" => 240.0, "Magenta" => 300.0, "Rose" => 330.0, _ => 270.0,
                    };
                    hsv(hue, 0.85, 0.9)
                })
            } else {
                Some(match ws::color(p, k, "marker_color") { ColorRef::None => r.color(&p.color), colour => r.color(&colour) })
            };
            if let Some(col) = marker {
                let pin = rect.center();
                clip.circle_filled(pin - vec2(0.0, 14.0 * s), 10.0 * s, col);
                clip.add(Shape::convex_polygon(vec![pin - vec2(8.0 * s, 10.0 * s), pin + vec2(8.0 * s, -10.0 * s), pin], col, Stroke::NONE));
                clip.circle_filled(pin - vec2(0.0, 14.0 * s), 4.0 * s, Color32::WHITE);
            }
            if google {
                if ws::on(p, k, "zoom_buttons") {
                    for (i, g) in ["+", "−"].iter().enumerate() {
                        let b = Rect::from_min_size(pos2(rect.right() - 44.0 * s, rect.bottom() - 84.0 * s + i as f32 * 36.0 * s), vec2(32.0 * s, 32.0 * s));
                        clip.rect_filled(b, rr(r, 4.0), Color32::WHITE);
                        clip.text(b.center(), Align2::CENTER_CENTER, *g, FontId::proportional(18.0 * s), Color32::from_gray(60));
                    }
                }
                // Show User Location: the round "my location" button in the top-right corner.
                if ws::on(p, k, "user_location") {
                    let b = Rect::from_min_size(pos2(rect.right() - 44.0 * s, rect.top() + 12.0 * s), vec2(32.0 * s, 32.0 * s));
                    clip.rect_filled(b, rr(r, 4.0), Color32::WHITE);
                    clip.circle_stroke(b.center(), 6.0 * s, Stroke::new(2.0 * s, Color32::from_gray(90)));
                    clip.circle_filled(b.center(), 2.5 * s, Color32::from_gray(90));
                }
            }
        }
        // WidgetsTest capture: a grey band reading "AdMob Banner" (raw #989898, black 14 dp text).
        Kind::AdBanner => {
            painter.rect_filled(rect, CornerRadius::ZERO, Color32::from_gray(0xA2));
            painter.text(rect.center(), Align2::CENTER_CENTER, "AdMob Banner", FontId::proportional(14.0 * s), Color32::from_gray(0x14));
        }
        // ------------------------------------------------ chat
        // FFChat (crate::widgets::chat, codegen_helpers::CHAT_HELPER), drawn as the export lays it out: a GenUI Chat's
        // header, the bubbles in the list above the input (clipped there, as the ListView), the input with the Input
        // hint and the send button in Bubble Color.
        Kind::ChatPage | Kind::GenUIChat => {
            painter.rect_filled(rect, rr(r, 12.0), r.tc("Primary Background"));
            let mut list_top = rect.top();
            if n.kind == Kind::GenUIChat {
                painter.text(pos2(rect.left() + 14.0 * s, rect.top() + 22.0 * s), Align2::LEFT_CENTER, "✦ AI assistant", FontId::new(14.0 * s, bold_family()), primary);
                list_top += 30.0 * s;
            }
            let list = painter.with_clip_rect(Rect::from_min_max(pos2(rect.left(), list_top), pos2(rect.right(), rect.bottom() - 54.0 * s)).intersect(painter.clip_rect()));
            let mut y = list_top + 14.0 * s;
            let mut msgs: Vec<(bool, String)> = vec![(false, "Hi! How can I help?".into()), (true, "Show me something nice.".into())];
            if !rt.text.is_empty() {
                msgs.push((true, rt.text.clone()));
            }
            for (mine, m) in msgs {
                let g = list.layout(m, FontId::proportional(14.0 * s), if mine { Color32::WHITE } else { text_col }, rect.width() * 0.62);
                let bw = g.size().x + 24.0 * s;
                let bx = if mine { rect.right() - 12.0 * s - bw } else { rect.left() + 12.0 * s };
                let b = Rect::from_min_size(pos2(bx, y), vec2(bw, g.size().y + 16.0 * s));
                list.rect_filled(b, rr(r, 14.0), if mine { r.color(&p.fill) } else { card_bg });
                list.galley(b.min + vec2(12.0 * s, 8.0 * s), g, Color32::WHITE);
                y = b.bottom() + 10.0 * s;
            }
            let input = Rect::from_min_max(pos2(rect.left() + 10.0 * s, rect.bottom() - 54.0 * s), rect.max - vec2(10.0 * s, 10.0 * s));
            painter.rect_filled(input, rr(r, 22.0), card_bg);
            if rt.draft.is_empty() {
                painter.text(input.left_center() + vec2(16.0 * s, 0.0), Align2::LEFT_CENTER, &p.hint, FontId::proportional(14.0 * s), sub);
            }
            painter.circle_filled(input.right_center() - vec2(22.0 * s, 0.0), 16.0 * s, r.color(&p.fill));
            painter.text(input.right_center() - vec2(22.0 * s, 0.0), Align2::CENTER_CENTER, icon_glyph("send"), crate::icon_picker::font("send", 16.0 * s), Color32::WHITE);
        }
        Kind::ChatPreview => {
            painter.rect_filled(rect, rr(r, 12.0), r.color(&p.fill));
            let c = rect.left_center() + vec2(36.0 * s, 0.0);
            painter.circle_filled(c, 24.0 * s, hsv(220.0, 0.35, 0.9));
            painter.text(c, Align2::CENTER_CENTER, p.text.chars().next().map(|c| c.to_string()).unwrap_or_default(), FontId::new(18.0 * s, bold_family()), Color32::WHITE);
            painter.text(rect.left_top() + vec2(72.0 * s, 24.0 * s), Align2::LEFT_CENTER, &p.text, FontId::new(15.0 * s, bold_family()), text_col);
            painter.text(rect.left_top() + vec2(72.0 * s, 48.0 * s), Align2::LEFT_CENTER, &p.label, FontId::proportional(13.0 * s), sub);
            // Its Time: a text, or a DateTime variable's value as ffChatTime writes it.
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
            painter.text(rect.right_top() + vec2(-16.0 * s, 24.0 * s), Align2::RIGHT_CENTER, crate::widgets::chat::time_label(crate::widgets::chat::time(p), now), FontId::proportional(12.0 * s), sub);
        }
        _ => {}
    }
}

fn dashed_rect(painter: &egui::Painter, r: Rect, col: Color32, s: f32) {
    let dash = 6.0 * s;
    let stroke = Stroke::new(1.5 * s, col);
    let edges = [(r.left_top(), r.right_top()), (r.right_top(), r.right_bottom()), (r.right_bottom(), r.left_bottom()), (r.left_bottom(), r.left_top())];
    for (a, b) in edges {
        let len = (b - a).length();
        let dir = (b - a) / len.max(0.001);
        let mut t = 0.0;
        while t < len {
            painter.line_segment([a + dir * t, a + dir * (t + dash).min(len)], stroke);
            t += dash * 2.0;
        }
    }
}

fn skeleton(painter: &egui::Painter, area: Rect, col: Color32, s: f32) {
    let mut y = area.top();
    let widths = [0.6, 0.95, 0.9, 0.8, 0.95, 0.5, 0.85, 0.9, 0.7];
    for (i, w) in widths.iter().enumerate() {
        let h = if i == 0 { 16.0 } else { 9.0 } * s;
        if y + h > area.bottom() {
            break;
        }
        painter.rect_filled(Rect::from_min_size(pos2(area.left(), y), vec2(area.width() * w, h)), CornerRadius::same(3), col);
        y += h + if i == 0 { 16.0 } else { 9.0 } * s;
    }
}

