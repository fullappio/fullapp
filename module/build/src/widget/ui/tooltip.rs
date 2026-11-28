pub(crate) use crate::widget::tooltip::*;
use crate::core::model::{Kind, Node};
use egui::Ui;
use super::panel::{Editor, PanelCtx, Row};
use crate::editor::tone::ff;
use fullapp_i18n::t;
use fullapp_theme::{color, Role};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::Tooltip, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, ROW, UNDER, FIELD};
    use crate::core::model::VarType;
    use egui::{pos2, vec2, Id, Rect};
    let id = ctx.id;
    fine::body(ui, |ui, lay| {
        crate::editor::property::text_panel::label(ui, lay.x, lay.y, &ff("Tooltip Type"));
        let r = Rect::from_min_size(pos2(lay.x, lay.y + UNDER), vec2(lay.w, FIELD));
        let ty = crate::editor::property::widget_specs::text(ctx.props, Kind::Tooltip, "type");
        if let Some(i) = fine::select(ui, r, Id::new(("tooltip-type", id)), &ff(&ty), &[ff("Text").as_str(), ff("Component").as_str()]) { ctx.props.spec.insert("type".into(), ["Text", "Component"][i].into()); }
        lay.next(ROW);
        lay.y += 2.0;
        let message = color(ui, Role::FormText);
        if fine::sub_head(ui, lay, Id::new(("tooltip-message", id)), &ff("Message"), message, true) {
            fine::label(ui, ctx, lay.x, lay.y, &ff("Text"), Some(("text", VarType::String)));
            let field = Rect::from_min_size(pos2(lay.x, lay.y + UNDER), vec2(lay.w, FIELD));
            if !crate::editor::property::text_panel::bound_chip(ui, field, (id, "text"), ctx.bindings, "text") {
                if let Some(t) = fine::text_field(ui, field, Id::new(("tooltip-text", id)), ctx.props.text(), &t!("build-panel-tooltip-message-hint")) { *ctx.props.text_mut() = t; }
            }
            lay.next(ROW);
            fine::text_block(ui, lay, ctx, fine::TextBlock { styling: true, color: "Primary Text" });
            ui.painter().hline(lay.x - 12.0..=lay.x + lay.w + 12.0, lay.y + 2.5, egui::Stroke::new(1.0, color(ui, Role::BuildPanelSectionRule)));
            lay.y += 14.0;
        }
        crate::editor::property::text_panel::label(ui, lay.x, lay.y, &ff("Trigger Mode"));
        let r = Rect::from_min_size(pos2(lay.x, lay.y + UNDER), vec2(lay.w, FIELD));
        let trigger = if ctx.props.form().tooltip_trigger == "Long Press" { "Long Press" } else { "Tap" };
        if let Some(i) = fine::select(ui, r, Id::new(("tooltip-trigger", id)), &ff(trigger), &[ff("Tap").as_str(), ff("Long Press").as_str()]) { ctx.props.form_mut().tooltip_trigger = ["Tap", "Long Press"][i].into(); }
        lay.next(ROW);
        lay.y += 1.0;
        fine::spec_rows(ui, lay, ctx, &ROWS[..1]);
        lay.y += 3.0;
        crate::editor::property::text_panel::label(ui, lay.x, lay.y, &ff("Preferred Direction"));
        let r = Rect::from_min_size(pos2(lay.x, lay.y + UNDER), vec2(lay.w, FIELD));
        let directions = ["Below", "Above", "Left", "Right"];
        let names = directions.map(ff);
        let shown = [names[0].as_str(), names[1].as_str(), names[2].as_str(), names[3].as_str()];
        if let Some(i) = fine::select(ui, r, Id::new(("tooltip-direction", id)), &ff(direction(ctx.props)), &shown) {
            ctx.props.spec.insert("direction".into(), directions[i].into());
            ctx.props.form_mut().prefer_above = i == 1;
        }
        lay.next(ROW);
        lay.y += 2.0;
        for pair in [1..3, 3..5, 5..7] { fine::spec_rows(ui, lay, ctx, &ROWS[pair]); lay.y += 2.0; }
        lay.y -= 3.0;
        let mut padding = crate::editor::property::widget_specs::pad(ctx.props, Kind::Tooltip, "padding");
        let before = padding;
        fine::padding_row(ui, lay, ctx, &ff("Padding"), "tooltip", &mut padding, true);
        if padding != before { ctx.props.spec.insert("padding".into(), padding.map(|v| v.to_string()).join(",")); }
        lay.y += 2.0;
        fine::spec_rows(ui, lay, ctx, &ROWS[8..10]);
    });
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    let child = super::aspect_ratio::one_child(cx, n);
    crate::render::layout::compose::proxy(&mut cx.tree, crate::render::layout::tree::Paint::None, Some(child), "AlignedTooltip")
}
