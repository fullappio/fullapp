use super::{glyph, icon, lucide, regular, text_at, BODY, CHECK_GREEN, ERROR_TEXT, PANEL, TEXT, TIP_BORDER};
use egui::{pos2, vec2, Align2, Color32, CornerRadius, Id, Rect, Sense, Stroke, StrokeKind};

pub fn show_toast(ctx: &egui::Context, message: &str) { show_toast_kind(ctx, message, false) }

pub fn show_toast_kind(ctx: &egui::Context, message: &str, error: bool) {
    let until = ctx.input(|i| i.time) + 3.0;
    ctx.data_mut(|d| d.insert_temp(Id::new("setup-toast"), (message.to_string(), until, error)));
}

pub fn toasts(ctx: &egui::Context) {
    let Some((message, until, error)) = ctx.data_mut(|d| d.get_temp::<(String, f64, bool)>(Id::new("setup-toast"))) else { return };
    let now = ctx.input(|i| i.time);
    if now > until { ctx.data_mut(|d| d.remove::<(String, f64, bool)>(Id::new("setup-toast"))); return; }
    ctx.request_repaint();
    let screen = ctx.content_rect();
    let one_line = ctx.fonts_mut(|f| f.layout_no_wrap(message.clone(), regular(14.0), TEXT)).size().x <= 300.0;
    let mut job = egui::text::LayoutJob::single_section(message.clone(), egui::TextFormat { font_id: regular(if one_line { 14.0 } else { 13.2 }), color: TEXT, line_height: Some(18.5), ..Default::default() });
    job.wrap.max_width = if one_line { 300.0 } else { 278.0 };
    let galley = ctx.fonts_mut(|f| f.layout_job(job));
    let lines = galley.rows.len().max(1);
    let height = if lines == 1 { 42.0 } else { galley.size().y + 30.0 };
    let rect = Rect::from_min_max(pos2(screen.right() - 376.0, screen.bottom() - 45.0 - height), pos2(screen.right() - 17.0, screen.bottom() - 45.0));
    egui::Area::new(Id::new("setup-toast-area")).order(egui::Order::Tooltip).fixed_pos(rect.min).interactable(false).show(ctx, |ui| {
        ui.painter().rect(rect, CornerRadius::same(8), PANEL, Stroke::new(1.0, Color32::from_rgb(0x3A, 0x3E, 0x45)), StrokeKind::Inside);
        let first = if lines == 1 { rect.center().y } else { rect.top() + 15.0 + 9.5 };
        if error { glyph(ui, pos2(rect.left() + 20.0, first), icon::CIRCLE_ALERT, 15.0, ERROR_TEXT); }
        else { glyph(ui, pos2(rect.left() + 20.0, first), icon::CIRCLE_CHECK, 15.0, Color32::from_rgb(0x39, 0xD2, 0xC0)); }
        if lines == 1 { text_at(ui, rect.left() + 37.0, rect.center().y, &message, regular(14.0), TEXT); }
        else { ui.painter().galley(pos2(rect.left() + 37.0, rect.top() + 15.0), galley, TEXT); }
        ui.allocate_rect(rect, Sense::hover());
    });
}

pub fn show_page_toast(ctx: &egui::Context, message: &str) {
    let now = ctx.input(|i| i.time);
    ctx.data_mut(|d| d.insert_temp(Id::new("page-kit-toast"), (message.to_string(), now)));
}

pub fn draw_page_toast(ctx: &egui::Context) {
    let Some((message, since)) = ctx.data(|d| d.get_temp::<(String, f64)>(Id::new("page-kit-toast"))) else { return };
    let now = ctx.input(|i| i.time);
    if now - since > 3.0 { ctx.data_mut(|d| d.remove::<(String, f64)>(Id::new("page-kit-toast"))); return; }
    ctx.request_repaint();
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, Id::new("page-kit-toast-layer")));
    let galley = painter.layout_no_wrap(message, regular(BODY), TEXT);
    let screen = ctx.content_rect();
    let size = vec2(galley.size().x + 52.0, 44.0);
    let rect = Rect::from_min_size(pos2(screen.right() - size.x - 24.0, screen.bottom() - size.y - 44.0), size);
    painter.add(egui::epaint::Shadow { offset: [0, 4], blur: 12, spread: 0, color: Color32::from_black_alpha(90) }.as_shape(rect, 8));
    painter.rect(rect, 8, PANEL, Stroke::new(1.0, TIP_BORDER), StrokeKind::Inside);
    painter.text(pos2(rect.left() + 20.0, rect.center().y), Align2::CENTER_CENTER, icon::CIRCLE_CHECK.to_string(), lucide(14.0), CHECK_GREEN);
    painter.galley(pos2(rect.left() + 36.0, rect.center().y - galley.size().y / 2.0), galley, TEXT);
}
