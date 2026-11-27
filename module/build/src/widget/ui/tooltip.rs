pub(crate) use crate::widget::tooltip::*;
use crate::core::model::{Kind, Node};
use egui::Ui;
use super::panel::{Editor, PanelCtx, Row};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::Tooltip, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, ROW, UNDER, FIELD};
    use crate::core::model::VarType;
    use egui::{pos2, vec2, Id, Rect};
    let id = ctx.id;
    fine::body(ui, |ui, lay| {
        crate::editor::property::text_panel::label(ui, lay.x, lay.y, "Tooltip Type");
        let r = Rect::from_min_size(pos2(lay.x, lay.y + UNDER), vec2(lay.w, FIELD));
        let ty = crate::editor::property::widget_specs::text(ctx.props, Kind::Tooltip, "type");
        if let Some(i) = fine::select(ui, r, Id::new(("tooltip-type", id)), &ty, &["Text", "Component"]) { ctx.props.spec.insert("type".into(), ["Text", "Component"][i].into()); }
        lay.next(ROW);
        lay.y += 2.0;
        if fine::sub_head(ui, lay, Id::new(("tooltip-message", id)), "Message", fine::TEXT, true) {
            fine::label(ui, ctx, lay.x, lay.y, "Text", Some(("text", VarType::String)));
            let field = Rect::from_min_size(pos2(lay.x, lay.y + UNDER), vec2(lay.w, FIELD));
            if !crate::editor::property::text_panel::bound_chip(ui, field, (id, "text"), ctx.bindings, "text") {
                if let Some(t) = fine::text_field(ui, field, Id::new(("tooltip-text", id)), ctx.props.text(), "Message...") { *ctx.props.text_mut() = t; }
            }
            lay.next(ROW);
            fine::text_block(ui, lay, ctx, fine::TextBlock { styling: true, color: "Primary Text" });
            ui.painter().hline(lay.x - 12.0..=lay.x + lay.w + 12.0, lay.y + 2.5, egui::Stroke::new(1.0, crate::editor::property::SECTION_RULE));
            lay.y += 14.0;
        }
        crate::editor::property::text_panel::label(ui, lay.x, lay.y, "Trigger Mode");
        let r = Rect::from_min_size(pos2(lay.x, lay.y + UNDER), vec2(lay.w, FIELD));
        let trigger = if ctx.props.form().tooltip_trigger == "Long Press" { "Long Press" } else { "Tap" };
        if let Some(i) = fine::select(ui, r, Id::new(("tooltip-trigger", id)), trigger, &["Tap", "Long Press"]) { ctx.props.form_mut().tooltip_trigger = ["Tap", "Long Press"][i].into(); }
        lay.next(ROW);
        lay.y += 1.0;
        fine::spec_rows(ui, lay, ctx, &ROWS[..1]);
        lay.y += 3.0;
        crate::editor::property::text_panel::label(ui, lay.x, lay.y, "Preferred Direction");
        let r = Rect::from_min_size(pos2(lay.x, lay.y + UNDER), vec2(lay.w, FIELD));
        let directions = ["Below", "Above", "Left", "Right"];
        if let Some(i) = fine::select(ui, r, Id::new(("tooltip-direction", id)), direction(ctx.props), &directions) {
            ctx.props.spec.insert("direction".into(), directions[i].into());
            ctx.props.form_mut().prefer_above = i == 1;
        }
        lay.next(ROW);
        lay.y += 2.0;
        for pair in [1..3, 3..5, 5..7] { fine::spec_rows(ui, lay, ctx, &ROWS[pair]); lay.y += 2.0; }
        lay.y -= 3.0;
        let mut padding = crate::editor::property::widget_specs::pad(ctx.props, Kind::Tooltip, "padding");
        let before = padding;
        fine::padding_row(ui, lay, ctx, "Padding", "tooltip", &mut padding, true);
        if padding != before { ctx.props.spec.insert("padding".into(), padding.map(|v| v.to_string()).join(",")); }
        lay.y += 2.0;
        fine::spec_rows(ui, lay, ctx, &ROWS[8..10]);
    });
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    let child = super::aspect_ratio::one_child(cx, n);
    crate::render::layout::compose::proxy(&mut cx.tree, crate::render::layout::tree::Paint::None, Some(child), "AlignedTooltip")
}
