pub(crate) use crate::widget::draggable::*;
use crate::core::model::Node;
use crate::editor::property::widget_specs::R;
use super::panel::{Editor, Row};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::Draggable, panel: &PANEL, sections: &[super::panel::Section::Titled("Child When Dragging", "folded enable dragging", &[Row::Editor(Editor::Custom(child_when_dragging))]),
        super::panel::Section::Titled("Feedback", "folded custom feedback", &[Row::Editor(Editor::Custom(feedback))])], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
fn panel(ui: &mut egui::Ui, ctx: &mut super::panel::PanelCtx) {
    super::fine::body(ui, |ui, lay| type_and_value(ui, lay, ctx, Some(&ROWS[1])));
}
pub(crate) fn type_and_value(ui: &mut egui::Ui, lay: &mut super::fine::Lay, ctx: &mut super::panel::PanelCtx, value: Option<&R>) {
    use super::fine;
    use egui::{pos2, vec2, Id, Rect};
    crate::editor::property::text_panel::label(ui, lay.x, lay.y, &crate::editor::tone::ff("Type"));
    let r = Rect::from_min_size(pos2(lay.x, lay.y + fine::UNDER), vec2(lay.w, fine::FIELD));
    let current = crate::editor::property::widget_specs::text(ctx.props, ctx.kind, "type");
    if let Some(i) = fine::type_select(ui, r, Id::new(("drag-type", ctx.id)), &current) { ctx.props.spec.insert("type".into(), fine::DATA_TYPES[i].0.into()); }
    lay.next(fine::ROW);
    if let Some(row) = value { fine::spec_rows(ui, lay, ctx, std::slice::from_ref(row)); lay.y += 10.0; }
}
fn child_when_dragging(ui: &mut egui::Ui, ctx: &mut super::panel::PanelCtx) {
    super::fine::body(ui, |ui, lay| { super::fine::spec_rows(ui, lay, ctx, &ROWS[2..3]); lay.space(7.0); });
}
fn feedback(ui: &mut egui::Ui, ctx: &mut super::panel::PanelCtx) { super::fine::spec(ui, ctx, &ROWS[3..4]); }
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    let child = super::aspect_ratio::one_child(cx, n);
    crate::render::layout::compose::proxy(&mut cx.tree, crate::render::layout::tree::Paint::None, Some(child), "Draggable")
}
