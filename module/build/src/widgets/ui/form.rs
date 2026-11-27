pub(crate) use crate::widgets::form::*;
use crate::model::Node;
use egui::Ui;
use super::panel::{Editor, PanelCtx, Row};
use super::strip::Strip;

pub(crate) static SPEC: crate::widgets::ui::WidgetUi = crate::widgets::ui::WidgetUi { kind: crate::model::Kind::Form, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let k = ctx.kind;
    let p = &mut *ctx.props;
    let mut s = Strip::new(ui, ctx.id, ctx.bindings, ctx.choices, FIRST);
    let w = s.w;
    s.size(ui, s.x, w, "Width", "width", p, false);
    s.ink += 90.0;
    let fold = egui::Id::new(("form-validation", s.node));
    let mut open = ui.data(|d| d.get_temp::<bool>(fold)).unwrap_or(true);
    let head = egui::Rect::from_min_size(egui::pos2(s.x, s.ink - 7.0), egui::vec2(s.w, 24.0));
    let response = ui.interact(head, fold.with("head"), egui::Sense::click());
    ui.painter().text(egui::pos2(s.x, head.center().y), egui::Align2::LEFT_CENTER, "Validation", egui::FontId::new(crate::right::SECTION_TITLE, crate::render::bold_family()), super::strip::TEXT);
    let chevron = if open { crate::app::LUCIDE_CHEVRON_DOWN } else { crate::app::LUCIDE_CHEVRON_RIGHT };
    ui.painter().text(head.right_center() - egui::vec2(8.0, 0.0), egui::Align2::CENTER_CENTER, chevron.to_string(), egui::FontId::new(15.0, egui::FontFamily::Name("lucide-light".into())), if response.hovered() { super::strip::TEXT } else { super::strip::MUTED });
    if response.clicked() { open = !open; ui.data_mut(|d| d.insert_temp(fold, open)); }
    if !open { s.finish(ui, LAST - 37.0); return; }
    s.ink += 37.0;
    let mut on = crate::widget_specs::on(p, k, "auto_validate");
    if s.switch(ui, "Automatically Validate", None, "", &mut on) { p.spec.insert("auto_validate".into(), on.to_string()); }
    crate::form_validation::panel(ui, &mut s, p, ctx.children);
    s.finish(ui, LAST);
}
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose;
    use crate::layout::geom::Axis;
    use crate::layout::prim::{CrossAxisAlignment, FlexSpec, MainAxisSize};
    let p = &n.props;
    let body = if n.children.len() == 1 {
        cx.child(&n.children[0])
    } else {
        let kids = cx.children(n);
        let mut children = Vec::with_capacity(kids.len() * 2);
        for (i, k) in kids.into_iter().enumerate() {
            if i > 0 && p.spacing() > 0.0 {
                children.push(compose::sized_box(&mut cx.tree, None, Some(p.spacing() as f64), None));
            }
            children.push(k);
        }
        let spec = FlexSpec { direction: Axis::Vertical, main_axis_size: MainAxisSize::Min, cross_axis_alignment: CrossAxisAlignment::Stretch, ..FlexSpec::default() };
        compose::flex(&mut cx.tree, spec, &children)
    };
    let form = compose::proxy(&mut cx.tree, crate::layout::tree::Paint::None, Some(body), "Form");
    let (width, _) = crate::layout::reserved::dims(cx, p);
    if width.is_none() { return form; }
    compose::container(&mut cx.tree, compose::ContainerSpec { width, child: Some(form), ..Default::default() })
}
