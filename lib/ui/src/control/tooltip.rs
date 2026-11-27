use super::{glyph, icon, regular, TIP};
use egui::{pos2, vec2, Align2, Color32, Id, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui};
use fullapp_theme::{color, Role, Surface};

fn paint_tip(painter: &egui::Painter, on: &(impl Surface + ?Sized), rect: Rect, galley: std::sync::Arc<egui::Galley>, at: Pos2) {
    painter.add(egui::epaint::Shadow { offset: [0, 2], blur: 8, spread: 0, color: color(on, Role::ShadowTip) }.as_shape(rect, 4));
    painter.rect(rect, 4, color(on, Role::FormSurface), Stroke::new(1.0, color(on, Role::FormTipEdge)), StrokeKind::Inside);
    painter.galley(at, galley, color(on, Role::FormText));
}

fn rested(ui: &Ui, since_id: Id, hovered: bool) -> bool {
    if !hovered { ui.ctx().data_mut(|d| d.remove::<f64>(since_id)); return false; }
    let now = ui.input(|i| i.time);
    let since = ui.ctx().data_mut(|d| *d.get_temp_mut_or_insert_with(since_id, || now));
    if now - since < 0.5 { ui.ctx().request_repaint(); return false; }
    true
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TipPlace { Above { gap: f32, fallback: Option<f32> }, Below { gap: f32, flip: bool }, Level { below: f32, above: f32 }, Top(f32), RightAt(f32) }

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct TipStyle { pub wrap: f32, pub pad_x: f32, pub pad_y: f32, pub edge_room: f32, pub place: TipPlace }

impl TipStyle {
    pub const ABOVE: Self = Self { wrap: 279.0, pad_x: 7.0, pad_y: 10.0, edge_room: 4.0, place: TipPlace::Above { gap: 7.0, fallback: Some(8.0) } };
    pub const BELOW: Self = Self { place: TipPlace::Below { gap: 8.0, flip: true }, ..Self::ABOVE };
    pub const PLATFORMS_ABOVE: Self = Self { wrap: f32::INFINITY, place: TipPlace::Above { gap: 7.0, fallback: Some(7.0) }, ..Self::ABOVE };
    pub const PLATFORMS_BELOW: Self = Self { wrap: f32::INFINITY, place: TipPlace::Below { gap: 5.5, flip: false }, ..Self::ABOVE };
    pub const MOBILE_DEPLOYMENT: Self = Self { place: TipPlace::Below { gap: 6.0, flip: true }, ..Self::ABOVE };
    pub const ENVIRONMENTS: Self = Self { wrap: 283.0, pad_x: 8.0, edge_room: 10.0, place: TipPlace::Below { gap: 12.5, flip: true }, ..Self::ABOVE };
    pub const DEPENDENCIES: Self = Self { edge_room: 11.0, place: TipPlace::Top(0.0), ..Self::ABOVE };
    pub const fn below(self, gap: f32) -> Self { self.at(TipPlace::Below { gap, flip: true }) }
    pub const fn at(self, place: TipPlace) -> Self { Self { place, ..self } }
    pub const fn wrap(self, wrap: f32) -> Self { Self { wrap, ..self } }
}

fn paint_tip_job(ui: &Ui, id: Id, target: Rect, job: egui::text::LayoutJob, style: TipStyle) {
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let size = vec2(galley.size().x.max(0.0) + 2.0 * style.pad_x, galley.size().y + style.pad_y);
    let screen = ui.ctx().content_rect();
    let x = match style.place { TipPlace::RightAt(_) => target.right() + 6.0, _ => target.center().x - size.x / 2.0 };
    let x = x.clamp(screen.left() + 4.0, screen.right() - size.x - style.edge_room);
    let y = match style.place {
        TipPlace::Above { gap, fallback } => {
            let y = target.top() - gap - size.y;
            match fallback { Some(f) if y < screen.top() + 4.0 => target.bottom() + f, _ => y }
        }
        TipPlace::Below { gap, flip } => {
            let y = target.bottom() + gap;
            if flip && y + size.y > screen.bottom() - 4.0 { target.top() - gap - size.y } else { y }
        }
        TipPlace::Level { below, above } => if below + size.y > screen.bottom() - 4.0 { above - size.y } else { below },
        TipPlace::Top(y) | TipPlace::RightAt(y) => y,
    };
    let rect = Rect::from_min_size(pos2(x.round(), y.round()), size);
    let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, id.with("tip")));
    paint_tip(&painter, ui, rect, galley, rect.min + vec2(style.pad_x, 5.0));
}

fn tip_text_job(tip_text: &str, wrap: f32, ink: Color32) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::simple(tip_text.to_string(), regular(TIP), ink, wrap);
    for s in &mut job.sections { s.format.line_height = Some(16.0); }
    job
}

fn hovering(ui: &Ui, target: Rect) -> bool { ui.rect_contains_pointer(target) && ui.ctx().dragged_id().is_none() }

pub fn tip_job(ui: &Ui, id: Id, target: Rect, style: TipStyle, job: impl FnOnce() -> egui::text::LayoutJob) -> bool {
    if !rested(ui, id.with("tip-since"), hovering(ui, target)) { return false; }
    paint_tip_job(ui, id, target, job(), style);
    true
}

pub fn tip_with(ui: &Ui, id: Id, target: Rect, tip_text: &str, style: TipStyle) {
    let ink = color(ui, Role::FormText);
    tip_job(ui, id, target, style, || tip_text_job(tip_text, style.wrap, ink));
}

pub fn tip(ui: &Ui, id: Id, target: Rect, tip_text: &str) {
    tip_with(ui, id, target, tip_text, TipStyle::ABOVE)
}

pub fn tip_below(ui: &Ui, id: Id, target: Rect, tip_text: &str) {
    tip_below_wrap(ui, id, target, tip_text, 279.0)
}

pub fn tip_below_wrap(ui: &Ui, id: Id, target: Rect, tip_text: &str, wrap: f32) {
    let style = TipStyle::BELOW.wrap(wrap);
    if rested(ui, id.with("tip-since"), hovering(ui, target) && !tip_text.is_empty()) { paint_tip_job(ui, id, target, tip_text_job(tip_text, wrap, color(ui, Role::FormText)), style); }
}

pub fn tooltip_under(ui: &Ui, anchor: Rect, id: impl std::hash::Hash, tip: &str) {
    tooltip_rich(ui.ctx(), pos2(anchor.center().x, anchor.bottom() + 6.0), Align2::CENTER_TOP, id, &[(tip, color(ui, Role::FormText))], 365.0)
}

pub fn tooltip_at(ctx: &egui::Context, at: Pos2, align: Align2, id: impl std::hash::Hash, tip: &str) {
    let ink = color(ctx, Role::FormText);
    tooltip_rich(ctx, at, align, id, &[(tip, ink)], 365.0)
}

pub fn tooltip_rich(ctx: &egui::Context, at: Pos2, align: Align2, id: impl std::hash::Hash, parts: &[(&str, Color32)], wrap: f32) {
    let font = regular(TIP);
    let mut job = egui::text::LayoutJob::default();
    for (s, c) in parts { job.append(s, 0.0, egui::TextFormat { font_id: font.clone(), color: *c, line_height: Some(16.0), ..Default::default() }); }
    job.wrap.max_width = wrap;
    let galley = ctx.fonts_mut(|f| f.layout_job(job));
    let size = galley.size() + vec2(14.0, 10.0);
    let rect = align.anchor_size(at, size);
    let screen = ctx.content_rect();
    let rect = rect.translate(vec2((screen.right() - 6.0 - rect.right()).min(0.0) + (screen.left() + 6.0 - rect.left()).max(0.0), 0.0));
    egui::Area::new(Id::new(("setup-tip", id))).order(egui::Order::Tooltip).fixed_pos(rect.min).interactable(false).show(ctx, |ui| {
        paint_tip(ui.painter(), &*ui, rect, galley, rect.min + vec2(7.0, 5.0));
        ui.allocate_rect(rect, Sense::hover());
    });
}

pub fn hover_tip(ui: &Ui, response: &Response, tip: &str) {
    if rested(ui, response.id.with("tip-since"), response.hovered() && !tip.is_empty()) { tooltip_under(ui, response.rect, response.id, tip); }
}

pub fn hover_tip_at(ui: &Ui, response: &Response, at: Pos2, align: Align2, parts: &[(&str, Color32)], wrap: f32) {
    if rested(ui, response.id.with("tip-since"), response.hovered()) { tooltip_rich(ui.ctx(), at, align, response.id, parts, wrap); }
}

pub fn hover_tip_rich(ui: &Ui, response: &Response, parts: &[(&str, Color32)], wrap: f32) {
    if rested(ui, response.id.with("tip-since"), response.hovered()) {
        tooltip_rich(ui.ctx(), pos2(response.rect.center().x, response.rect.bottom() + 6.0), Align2::CENTER_TOP, response.id, parts, wrap);
    }
}

pub fn info(ui: &mut Ui, center: Pos2, id: impl std::hash::Hash, tip: &str) -> Response {
    let rect = Rect::from_center_size(center, vec2(16.0, 16.0));
    let response = ui.interact(rect, ui.id().with(("info", id)), Sense::hover());
    glyph(ui, center, icon::INFO, 13.0, color(ui, Role::FormTextMuted));
    hover_tip(ui, &response, tip);
    response
}

pub fn pointer_tip(ui: &Ui, response: &Response, s: &str) { pointer_tip_at(ui, response, s, false) }

pub fn pointer_tip_at(ui: &Ui, response: &Response, s: &str, left: bool) {
    if s.is_empty() || !response.hovered() { return; }
    let still = ui.input(|i| i.pointer.time_since_last_movement());
    if still < 0.35 { ui.ctx().request_repaint_after(std::time::Duration::from_millis(60)); return; }
    let mut job = egui::text::LayoutJob::simple(s.to_string(), regular(TIP), color(ui, Role::FormText), 330.0);
    for sec in &mut job.sections { sec.format.line_height = Some(16.0); }
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let size = vec2(galley.size().x + 14.0, galley.size().y + 10.0);
    let screen = ui.ctx().content_rect();
    let x = if left { response.rect.left() } else { response.rect.center().x - size.x / 2.0 };
    let x = x.clamp(screen.left() + 4.0, screen.right() - size.x - 4.0);
    let mut y = response.rect.bottom() + 6.0;
    if y + size.y > screen.bottom() - 4.0 { y = response.rect.top() - 7.0 - size.y; }
    let rect = Rect::from_min_size(pos2(x.round(), y.round()), size);
    let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, response.id.with("ff_tip")));
    paint_tip(&painter, ui, rect, galley, rect.min + vec2(7.0, 5.0));
}
