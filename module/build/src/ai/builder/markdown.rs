use egui::{vec2, Color32, CornerRadius, FontFamily, FontId, RichText, Stroke, TextFormat, Ui};
use fullapp_theme::{color as hue, Role as Tone};

/// Renders an assistant chat response with T3 Code-style Markdown formatting:
/// headings, bullet/numbered lists, inline bold/code, and fenced code blocks with Copy.
pub fn render(ui: &mut Ui, text: &str, id_salt: impl std::hash::Hash) {
    let [fg, muted, code_bg, code_border, accent] = fullapp_theme::colors(
        ui,
        [
            Tone::Text,
            Tone::TextMuted,
            Tone::BgWindow,
            Tone::Line,
            Tone::Accent,
        ],
    );
    let base_id = ui.id().with(id_salt);
    let mut lines = text.lines().peekable();
    let mut block_idx = 0usize;

    ui.spacing_mut().item_spacing.y = 4.0;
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
            code_block(ui, base_id.with(block_idx), &lang, &code, fg, muted, code_bg, code_border);
            continue;
        }
        if trimmed.is_empty() {
            ui.add_space(2.0);
            continue;
        }
        if let Some(h) = trimmed.strip_prefix("### ") {
            ui.label(RichText::new(strip_md(h)).size(12.0).strong().color(fg));
            continue;
        }
        if let Some(h) = trimmed.strip_prefix("## ") {
            ui.label(RichText::new(strip_md(h)).size(12.5).strong().color(fg));
            continue;
        }
        if let Some(h) = trimmed.strip_prefix("# ") {
            ui.label(RichText::new(strip_md(h)).size(13.5).strong().color(fg));
            continue;
        }
        if let Some(bullet) = trimmed.strip_prefix("- ").or_else(|| trimmed.strip_prefix("* ")) {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                ui.label(RichText::new("•").size(11.5).color(accent));
                inline_rich(ui, bullet, fg, code_bg, 11.5);
            });
            continue;
        }
        if let Some((num, rest)) = numbered_item(trimmed) {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                ui.label(RichText::new(num).size(11.5).color(muted));
                inline_rich(ui, rest, fg, code_bg, 11.5);
            });
            continue;
        }
        inline_rich(ui, line, fg, code_bg, 11.5);
    }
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

fn inline_rich(ui: &mut Ui, text: &str, fg: Color32, code_bg: Color32, size: f32) {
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
    let code = TextFormat {
        font_id: FontId::new(size - 0.5, FontFamily::Monospace),
        color: fg,
        background: code_bg,
        ..Default::default()
    };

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
        i += text[i..].chars().next().map(char::len_utf8).unwrap_or(1);
    }
    if start < text.len() {
        job.append(&text[start..], 0.0, regular);
    }
    ui.add(egui::Label::new(job).wrap());
}

fn code_block(
    ui: &mut Ui,
    id: egui::Id,
    lang: &str,
    code: &str,
    fg: Color32,
    muted: Color32,
    bg: Color32,
    border: Color32,
) {
    let copied_until = ui.ctx().data(|d| d.get_temp::<f64>(id)).unwrap_or(0.0);
    let now = ui.input(|i| i.time);
    let copied = now < copied_until;
    egui::Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(CornerRadius::same(7))
        .inner_margin(egui::Margin::symmetric(8, 6))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(if lang.is_empty() { "code" } else { lang })
                        .size(10.0)
                        .color(muted),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let btn = ui.add(
                        egui::Button::new(
                            RichText::new(if copied { "Copied" } else { "Copy" })
                                .size(10.0)
                                .color(if copied { hue(ui, Tone::Success) } else { muted }),
                        )
                        .frame(false)
                        .min_size(vec2(34.0, 16.0)),
                    );
                    if btn.clicked() {
                        ui.ctx().copy_text(code.to_string());
                        ui.ctx().data_mut(|d| d.insert_temp(id, now + 1.8));
                    }
                });
            });
            ui.add_space(3.0);
            egui::ScrollArea::horizontal()
                .id_salt(id.with("scroll"))
                .show(ui, |ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(code)
                                .font(FontId::new(11.0, FontFamily::Monospace))
                                .color(fg),
                        )
                        .selectable(true),
                    );
                });
        });
}
