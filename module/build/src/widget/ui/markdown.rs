use crate::core::model::{Kind, Node, VarType};
use egui::Ui;
use super::panel::{Editor, PanelCtx, Row};
use crate::editor::tone::ff;

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::Markdown, panel: &PANEL, sections: &[], build: Some(build) };
pub(crate) static HTML: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::HtmlView, panel: &HTML_PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
static HTML_PANEL: [Row; 1] = [Row::Editor(Editor::Custom(html_panel))];
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine;
    use egui::{pos2, vec2, Id, Rect};
    let id = ctx.id;
    fine::body(ui, |ui, lay| {
        fine::label(ui, ctx, lay.x, lay.y, &ff("Data"), Some(("text", VarType::String)));
        let r = Rect::from_min_size(pos2(lay.x, lay.y + fine::UNDER), vec2(lay.w, 104.0));
        if !crate::editor::property::text_panel::bound_chip(ui, Rect::from_min_size(r.min, vec2(lay.w, fine::FIELD)), (id, "text"), ctx.bindings, "text") {
            let edit = Id::new(("markdown-data", id));
            let focused = ui.memory(|m| m.has_focus(edit));
            crate::editor::property::text_panel::frame(ui, r, egui::Color32::TRANSPARENT, focused);
            let inner = Rect::from_min_max(pos2(r.left() + 10.0, r.top() + 4.0), pos2(r.right() - 4.0, r.bottom() - 4.0));
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::top_down(egui::Align::Min)));
            child.set_clip_rect(inner.intersect(ui.clip_rect()));
            egui::ScrollArea::vertical().id_salt(("markdown-scroll", id)).max_height(inner.height()).auto_shrink([false, false]).show(&mut child, |ui| {
                ui.add(egui::TextEdit::multiline(ctx.props.text_mut()).id(edit).frame(false).font(fullapp_ui::control::regular(13.0)).text_color(fullapp_theme::color(ui, fullapp_theme::Role::FormText))
                    .margin(egui::Margin { left: 0, right: 0, top: 0, bottom: 4 }).desired_width(f32::INFINITY));
            });
        }
        lay.next(fine::UNDER + 104.0);
        lay.y += 3.0;
        let mut on = ctx.props.form().selectable;
        if fine::switch_row(ui, lay, ctx, &ff("Selectable"), Some(("selectable", VarType::Boolean)), &mut on, true) { ctx.props.form_mut().selectable = on; }
    });
}
fn html_panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, choices) = (ctx.id, ctx.choices);
    let text = ctx.props.text_mut();
    crate::core::bindings::row_keyed(ui, "HTML", id, "text", VarType::String, ctx.bindings, choices, |ui| {
        ui.add(egui::TextEdit::multiline(text).desired_rows(5).desired_width(f32::INFINITY).code_editor());
    });
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    let p = &n.props;
    let text = crate::render::resolve_text(cx.project, cx.rt, p.text());
    match n.kind {
        Kind::HtmlView => crate::render::layout::html::html_widget(cx, &text),
        _ => crate::render::layout::markdown::markdown_body_m2(cx, &text, p.form().selectable),
    }
}
