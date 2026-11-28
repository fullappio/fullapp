use crate::core::model::{Node, VarType};
use crate::editor::tone::ff;
use egui::Ui;
use super::panel::{Editor, PanelCtx, Row};
use super::strip::{HALF, Strip};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::FlippableCard, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(properties))];
fn properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    use crate::editor::property::widget_specs as ws;
    let k = ctx.kind;
    let p = &mut *ctx.props;
    let mut s = Strip::new(ui, ctx.id, ctx.bindings, ctx.choices, 13.0);
    let mut back = ws::on(p, k, "back");
    if s.switch(ui, &ff("Edit Back of Card"), None, "", &mut back) { p.spec.insert("back".into(), back.to_string()); }
    s.ink += 40.0;
    let mut tap = ws::on(p, k, "flip_tap");
    if s.switch(ui, &ff("Flip on Tap"), Some(("flip_tap", VarType::Boolean)), "", &mut tap) { p.spec.insert("flip_tap".into(), tap.to_string()); }
    s.ink += 33.0;
    s.label(ui, s.x, &ff("Flip Direction"), None, "");
    let vertical = ws::text(p, k, "direction") == "Vertical";
    if let Some(i) = s.select(ui, "direction", &[ff("Vertical").as_str(), ff("Horizontal").as_str()], usize::from(!vertical)) { p.spec.insert("direction".into(), if i == 0 { "Vertical" } else { "Horizontal" }.into()); }
    s.ink += 63.0;
    s.label(ui, s.x, &ff("Flip Animation Duration (ms)"), Some(("duration", VarType::Integer)), "");
    let mut ms = ws::num(p, k, "duration").max(0.0).round() as u32;
    if s.integer(ui, s.x, HALF, Some("duration"), "duration", &mut ms) { p.spec.insert("duration".into(), ms.to_string()); }
    s.finish(ui, 60.0);
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::geom::Alignment;
    use crate::render::layout::prim::{StackFit, StackSpec};
    use crate::render::layout::tree::{Paint, Transform};
    use crate::render::layout::{compose, reserved};
    let p = &n.props;
    let flipped = cx.preview() && cx.rt.vals.get(&n.id).and_then(|v| v.on).unwrap_or(false);
    let vertical = crate::editor::property::widget_specs::text(p, n.kind, "direction") == "Vertical";
    let mut faces = Vec::with_capacity(2);
    for i in 0..2 {
        let face = reserved::one_or(cx, n.children.get(i), |cx| compose::sized_box(&mut cx.tree, None, None, None));
        let away = (i == 1) != flipped;
        let paint = if away { Paint::Transform(Transform::turn(std::f64::consts::FRAC_PI_2, 0.001, vertical, Alignment::CENTER)) } else { Paint::None };
        faces.push(compose::proxy(&mut cx.tree, paint, Some(face), "Transform"));
    }
    let spec = StackSpec { alignment: Alignment::CENTER, fit: StackFit::Passthrough, clip: false };
    let card = compose::stack(&mut cx.tree, spec, &faces);
    let card = compose::proxy(&mut cx.tree, Paint::None, Some(card), "GestureDetector");
    let (w, h) = reserved::dims(cx, p);
    if w.is_none() && h.is_none() {
        return card;
    }
    compose::sized_box(&mut cx.tree, w, h, Some(card))
}
