use egui::{vec2, Color32, CornerRadius, FontFamily, FontId, RichText, Stroke, TextFormat, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color as hue, Role as Tone};

/// Renders an assistant chat response with T3 Code-style Markdown formatting:
/// headings, paragraphs, bold/italic/inline code/links, blockquotes, horizontal rules,
/// bullet/numbered lists, markdown tables, and fenced code blocks with Copy.
pub fn render(ui: &mut Ui, text: &str, id_salt: impl std::hash::Hash) {
    let [fg, muted, surface, code_bg, code_border, accent] = fullapp_theme::colors(
        ui,
        [
            Tone::Text,
            Tone::TextMuted,
            Tone::SurfaceRaised,
            Tone::BgWindow,
            Tone::Line,
            Tone::Accent,
        ],
    );
    let base_id = ui.id().with(id_salt);
    let mut lines = text.lines().peekable();
    let mut block_idx = 0usize;

    ui.spacing_mut().item_spacing.y = 5.0;
    while let Some(line) = lines.next() {
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix("```") {
            let lang = rest.trim().to_string();
            let mut code = String::new();
            for next in lines.by_ref() {
                if next.trim_start().starts_with("```") {
                    break;
                }
                if !code.is_empty() {
                    code.push('\n');
                }
                code.push_str(next);
            }
            block_idx += 1;
            code_block(ui, base_id.with(block_idx), &lang, &code, fg, muted, surface, code_bg, code_border);
            continue;
        }
        if trimmed.is_empty() {
            ui.add_space(3.0);
            continue;
        }
        if is_horizontal_rule(trimmed) {
            ui.add_space(4.0);
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), egui::Sense::hover());
            ui.painter().hline(r.x_range(), r.center().y, Stroke::new(1.0, code_border));
            ui.add_space(4.0);
            continue;
        }
        // Markdown table (header row followed by |---| separator)
        if trimmed.starts_with('|') && lines.peek().is_some_and(|next| is_table_separator(next.trim())) {
            let headers = split_table_row(trimmed);
            let _sep = lines.next();
            let mut rows = Vec::new();
            while let Some(&next) = lines.peek() {
                let nt = next.trim();
                if !nt.starts_with('|') || nt.is_empty() {
                    break;
                }
                rows.push(split_table_row(nt));
                lines.next();
            }
            block_idx += 1;
            render_table(ui, base_id.with(("tbl", block_idx)), &headers, &rows, fg, muted, surface, code_bg, code_border);
            continue;
        }
        // Blockquote (`> ...`)
        if let Some(first_q) = trimmed.strip_prefix("> ").or_else(|| (trimmed == ">").then_some("")) {
            let mut quote_lines = vec![first_q.to_string()];
            while let Some(&next) = lines.peek() {
                let nt = next.trim_start();
                if let Some(q) = nt.strip_prefix("> ").or_else(|| (nt == ">").then_some("")) {
                    quote_lines.push(q.to_string());
                    lines.next();
                } else {
                    break;
                }
            }
            let inner_resp = egui::Frame::new()
                .inner_margin(egui::Margin { left: 10, right: 4, top: 2, bottom: 2 })
                .show(ui, |ui| {
                    ui.set_width((ui.available_width() - 4.0).max(40.0));
                    for ql in &quote_lines {
                        if ql.trim().is_empty() {
                            ui.add_space(3.0);
                        } else {
                            inline_rich(ui, ql, muted, code_bg, accent, 12.5);
                        }
                    }
                });
            let bar_x = inner_resp.response.rect.left() + 2.0;
            ui.painter().vline(bar_x, inner_resp.response.rect.y_range(), Stroke::new(2.0, accent.gamma_multiply(0.65)));
            continue;
        }
        if let Some(h) = trimmed.strip_prefix("### ") {
            if block_idx > 0 {
                ui.add_space(4.0);
            }
            block_idx += 1;
            ui.add(egui::Label::new(RichText::new(strip_md(h)).size(13.0).strong().color(fg)).wrap().selectable(true));
            continue;
        }
        if let Some(h) = trimmed.strip_prefix("## ") {
            if block_idx > 0 {
                ui.add_space(6.0);
            }
            block_idx += 1;
            ui.add(egui::Label::new(RichText::new(strip_md(h)).size(14.0).strong().color(fg)).wrap().selectable(true));
            continue;
        }
        if let Some(h) = trimmed.strip_prefix("# ") {
            if block_idx > 0 {
                ui.add_space(8.0);
            }
            block_idx += 1;
            ui.add(egui::Label::new(RichText::new(strip_md(h)).size(15.0).strong().color(fg)).wrap().selectable(true));
            continue;
        }
        if let Some(bullet) = trimmed.strip_prefix("- ").or_else(|| trimmed.strip_prefix("* ")) {
            let indent = (line.len() - trimmed.len()).min(8) as f32 * 5.0;
            block_idx += 1;
            ui.horizontal_top(|ui| {
                if indent > 0.0 {
                    ui.add_space(indent);
                }
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.label(RichText::new("•").size(13.0).color(muted));
                inline_rich(ui, bullet, fg, code_bg, accent, 13.0);
            });
            continue;
        }
        if let Some((num, rest)) = numbered_item(trimmed) {
            let indent = (line.len() - trimmed.len()).min(8) as f32 * 5.0;
            block_idx += 1;
            ui.horizontal_top(|ui| {
                if indent > 0.0 {
                    ui.add_space(indent);
                }
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.label(RichText::new(num).size(12.5).color(muted));
                inline_rich(ui, rest, fg, code_bg, accent, 13.0);
            });
            continue;
        }
        block_idx += 1;
        inline_rich(ui, line, fg, code_bg, accent, 13.0);
    }
}

fn is_horizontal_rule(s: &str) -> bool {
    let t = s.trim();
    t.len() >= 3 && (t.chars().all(|c| c == '-') || t.chars().all(|c| c == '*') || t.chars().all(|c| c == '_'))
}

fn is_table_separator(s: &str) -> bool {
    s.starts_with('|')
        && s.chars().all(|c| matches!(c, '|' | '-' | ':' | ' '))
        && s.contains("---")
}

fn split_table_row(s: &str) -> Vec<String> {
    s.trim()
        .trim_start_matches('|')
        .trim_end_matches('|')
        .split('|')
        .map(|cell| strip_md(cell.trim()))
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn render_table(
    ui: &mut Ui,
    id: egui::Id,
    headers: &[String],
    rows: &[Vec<String>],
    fg: Color32,
    muted: Color32,
    surface: Color32,
    bg: Color32,
    border: Color32,
) {
    let cols = headers.len().max(1);
    egui::Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::same(6))
        .show(ui, |ui| {
            egui::ScrollArea::horizontal().id_salt(id).show(ui, |ui| {
                egui::Grid::new(id.with("grid"))
                    .num_columns(cols)
                    .striped(true)
                    .spacing(vec2(14.0, 6.0))
                    .show(ui, |ui| {
                        for h in headers {
                            ui.add(egui::Label::new(RichText::new(h).size(12.0).strong().color(fg)).selectable(true));
                        }
                        ui.end_row();
                        for row in rows {
                            for c in 0..cols {
                                let cell = row.get(c).map(String::as_str).unwrap_or("");
                                ui.add(egui::Label::new(RichText::new(cell).size(12.0).color(muted)).selectable(true));
                            }
                            ui.end_row();
                        }
                    });
            });
            let _ = surface;
        });
}

fn numbered_item(s: &str) -> Option<(&str, &str)> {
    let dot = s.find(". ")?;
    if dot == 0 || dot > 3 {
        return None;
    }
    if s[..dot].chars().all(|c| c.is_ascii_digit()) {
        Some((&s[..=dot], &s[dot + 2..]))
    } else {
        None
    }
}

fn strip_md(s: &str) -> String {
    s.replace("**", "").replace('`', "")
}

fn inline_rich(ui: &mut Ui, text: &str, fg: Color32, code_bg: Color32, accent: Color32, size: f32) {
    let mut job = egui::text::LayoutJob::default();
    let regular = TextFormat {
        font_id: FontId::proportional(size),
        color: fg,
        ..Default::default()
    };
    let bold = TextFormat {
        font_id: FontId::new(size, crate::render::bold_family()),
        color: fg,
        ..Default::default()
    };
    let italic = TextFormat {
        font_id: FontId::proportional(size),
        color: fg,
        italics: true,
        ..Default::default()
    };
    let code = TextFormat {
        font_id: FontId::new((size - 1.0).max(10.5), FontFamily::Monospace),
        color: fg,
        background: code_bg,
        ..Default::default()
    };
    let link_fmt = TextFormat {
        font_id: FontId::proportional(size),
        color: accent,
        underline: Stroke::new(1.0, accent.gamma_multiply(0.55)),
        ..Default::default()
    };

    let mut first_url: Option<String> = None;
    let bytes = text.as_bytes();
    let mut i = 0;
    let mut start = 0;
    while i < bytes.len() {
        if bytes[i] == b'`' {
            if let Some(end_rel) = text[i + 1..].find('`') {
                if i > start {
                    job.append(&text[start..i], 0.0, regular.clone());
                }
                let inner = &text[i + 1..i + 1 + end_rel];
                job.append(&format!(" {inner} "), 0.0, code.clone());
                i = i + 2 + end_rel;
                start = i;
                continue;
            }
        }
        if bytes[i] == b'[' {
            if let Some(mid) = text[i + 1..].find("](") {
                let after = i + 1 + mid + 2;
                if let Some(end_url) = text[after..].find(')') {
                    let label = &text[i + 1..i + 1 + mid];
                    let url = &text[after..after + end_url];
                    if !label.is_empty() && !url.is_empty() {
                        if i > start {
                            job.append(&text[start..i], 0.0, regular.clone());
                        }
                        job.append(label, 0.0, link_fmt.clone());
                        if first_url.is_none() && (url.starts_with("http://") || url.starts_with("https://")) {
                            first_url = Some(url.to_string());
                        }
                        i = after + end_url + 1;
                        start = i;
                        continue;
                    }
                }
            }
        }
        if text[i..].starts_with("**") {
            if let Some(end_rel) = text[i + 2..].find("**") {
                if i > start {
                    job.append(&text[start..i], 0.0, regular.clone());
                }
                let inner = &text[i + 2..i + 2 + end_rel];
                job.append(inner, 0.0, bold.clone());
                i = i + 4 + end_rel;
                start = i;
                continue;
            }
        }
        if bytes[i] == b'*' && !text[i..].starts_with("**") {
            if let Some(end_rel) = text[i + 1..].find('*') {
                if end_rel > 0 && !text[i + 1..].starts_with(' ') {
                    if i > start {
                        job.append(&text[start..i], 0.0, regular.clone());
                    }
                    let inner = &text[i + 1..i + 1 + end_rel];
                    job.append(inner, 0.0, italic.clone());
                    i = i + 2 + end_rel;
                    start = i;
                    continue;
                }
            }
        }
        i += text[i..].chars().next().map(char::len_utf8).unwrap_or(1);
    }
    if start < text.len() {
        job.append(&text[start..], 0.0, regular);
    }
    let resp = ui.add(egui::Label::new(job).wrap().selectable(true));
    if let Some(url) = first_url {
        if resp.clicked() {
            ui.ctx().open_url(egui::OpenUrl::new_tab(url));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn code_block(
    ui: &mut Ui,
    id: egui::Id,
    lang: &str,
    code: &str,
    fg: Color32,
    muted: Color32,
    surface: Color32,
    bg: Color32,
    border: Color32,
) {
    let copied_until = ui.ctx().data(|d| d.get_temp::<f64>(id)).unwrap_or(0.0);
    let now = ui.input(|i| i.time);
    let copied = now < copied_until;
    egui::Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::same(0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            // Crisp T3 Code code-block header bar
            egui::Frame::new()
                .fill(surface.gamma_multiply(0.75))
                .corner_radius(CornerRadius { nw: 8, ne: 8, sw: 0, se: 0 })
                .inner_margin(egui::Margin::symmetric(10, 5))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(if lang.is_empty() { "code" } else { lang })
                                .size(11.0)
                                .color(muted),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let btn_lbl = if copied { t!("build-ai-copied") } else { t!("build-ai-copy") };
                            let btn = ui.add(
                                egui::Button::new(
                                    RichText::new(btn_lbl)
                                        .size(10.5)
                                        .color(if copied { hue(ui, Tone::Success) } else { muted }),
                                )
                                .frame(false)
                                .min_size(vec2(38.0, 18.0)),
                            );
                            if btn.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if btn.clicked() {
                                ui.ctx().copy_text(code.to_string());
                                ui.ctx().data_mut(|d| d.insert_temp(id, now + 1.8));
                            }
                        });
                    });
                });
            let (sep, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), egui::Sense::hover());
            ui.painter().hline(sep.x_range(), sep.center().y, Stroke::new(1.0, border));
            egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(10, 8))
                .show(ui, |ui| {
                    egui::ScrollArea::horizontal()
                        .id_salt(id.with("scroll"))
                        .show(ui, |ui| {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(code)
                                        .font(FontId::new(11.5, FontFamily::Monospace))
                                        .color(fg),
                                )
                                .selectable(true),
                            );
                        });
                });
        });
}
