pub(crate) use crate::widget::signature::*;
use crate::export::codegen::Gen;
use crate::core::model::{Node, VarType};
use crate::editor::tone::ff;
use fullapp_i18n::t;
use egui::Ui;
use super::panel::{Editor, PanelCtx, Row};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::Signature, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, HALF, ROW};
    use super::form_b as b;
    fine::body(ui, |ui, lay| {
        b::size_pair(ui, lay, ctx);
        let mut pen = ctx.props.color().clone();
        if b::color(ui, lay, ctx, lay.x, &ff("Pen Color"), Some(("color", VarType::Color)), &mut pen) { *ctx.props.color_mut() = pen; }
        let w = ctx.props.pen_stroke_width();
        let r = b::right(lay);
        if let Some(Some(v)) = b::number(ui, lay, ctx, r, HALF, &ff("Pen Stroke Width"), Some(("pen_stroke_width", VarType::Double)), Some(w), false) { *ctx.props.pen_stroke_width_mut() = v; }
        tip(ui, lay, &t!("build-panel-signature-static-tip"));
        lay.next(ROW);
        let mut fill = ctx.props.fill().clone();
        if b::color(ui, lay, ctx, lay.x, &ff("Background Color"), Some(("fill", VarType::Color)), &mut fill) { *ctx.props.fill_mut() = fill; }
        tip(ui, lay, &t!("build-panel-signature-static-tip"));
        lay.next(ROW);
        let mut export = ctx.props.export_background().clone();
        if b::color(ui, lay, ctx, lay.x, &ff("Export Background Color"), Some(("export_background", VarType::Color)), &mut export) { *ctx.props.export_background_mut() = export; }
        tip(ui, lay, &t!("build-panel-signature-export-tip"));
        lay.next(ROW);
    });
}
fn tip(ui: &mut Ui, lay: &super::fine::Lay, text: &str) {
    let r = super::form_b::field(lay, lay.x, super::fine::HALF);
    if ui.rect_contains_pointer(r) { crate::editor::property::text_panel::tip_under(ui, r, text); }
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::compose;
    use crate::render::layout::forms::{self as f, Dart};
    use crate::render::layout::geom::Constraints;
    use crate::render::layout::tree::Paint;
    let d = Dart::parse(&code(&Gen::new(cx.project), n).flat()).unwrap_or_default();
    let sig = d.child().unwrap_or_default();
    let w = sig.get("width").and_then(|v| f::dart_len(cx, v));
    let h = sig.get("height").and_then(|v| f::dart_len(cx, v));
    let (mw, mh) = (w.unwrap_or(f64::INFINITY), h.unwrap_or(f64::INFINITY));
    let pad = compose::constrained_box(&mut cx.tree, Constraints::new(mw, mw, mh, mh), None);
    cx.special.insert(pad, crate::render::layout::build::Special::Paint(std::rc::Rc::new(n.clone()), 0));
    cx.part(n.id, pad);
    let mut b = pad;
    if w.is_some() || h.is_some() {
        b = compose::limited_box(&mut cx.tree, mw, mh, Some(b));
        b = compose::center(&mut cx.tree, Some(b));
    }
    compose::proxy(&mut cx.tree, Paint::Clip { radius: None, oval: false }, Some(b), "ClipRect")
}
pub fn paint(r: &crate::render::Renderer, n: &Node, _part: u8, rect: egui::Rect) {
    use egui::{pos2, Shape, Stroke};
    let p = &n.props;
    let s = r.s;
    let painter = &r.painter;
    painter.rect_filled(rect, 0.0, r.color(p.fill()));
    let col = r.color(p.color());
    if let Some(rt) = r.rt(n.id) {
        for stroke in &rt.points {
            let pts: Vec<egui::Pos2> = stroke.iter().map(|(x, y)| pos2(rect.left() + x * rect.width(), rect.top() + y * rect.height())).collect();
            if pts.len() > 1 {
                painter.add(Shape::line(pts, Stroke::new(crate::core::model::signature_pen_width(p) * s, col)));
            }
        }
    }
}
