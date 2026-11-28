pub(crate) use crate::widget::timer::*;
use crate::core::model::Node;
use egui::{Ui, vec2};
use super::panel::{Editor, PanelCtx, Row};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::Timer, panel: &PANEL, sections: &[super::panel::Section::Titled("Timer Text Style", "text style font", &[Row::Editor(Editor::Custom(text_style))])], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, HALF, ROW, UNDER, FIELD};
    use crate::core::model::VarType;
    use crate::editor::tone::ff;
    use egui::{pos2, Id, Rect};
    fine::body(ui, |ui, lay| {
        let id = ctx.id;
        crate::editor::property::text_panel::label(ui, lay.x, lay.y, &ff("Type"));
        let r = Rect::from_min_size(pos2(lay.x, lay.y + UNDER), vec2(lay.w, FIELD));
        let up = ctx.props.form().count_up;
        let kinds = [ff("Count Down"), ff("Count Up")];
        let kinds_shown: Vec<&str> = kinds.iter().map(String::as_str).collect();
        if let Some(i) = fine::select(ui, r, Id::new(("timer-type", id)), kinds_shown[usize::from(up)], &kinds_shown) { ctx.props.form_mut().count_up = i == 1; }
        lay.next(ROW);
        crate::editor::property::text_panel::label(ui, lay.x, lay.y, &ff("Format"));
        let r = Rect::from_min_size(pos2(lay.x, lay.y + UNDER), vec2(lay.w, FIELD));
        let format = ctx.props.form().timer_format.clone();
        let shown = FORMATS.iter().find(|(_, v)| *v == format).map_or(format.clone(), |(l, _)| ff(l));
        let names: Vec<String> = FORMATS.iter().map(|(l, _)| ff(l)).collect();
        let labels: Vec<&str> = names.iter().map(String::as_str).collect();
        if let Some(i) = fine::select(ui, r, Id::new(("timer-format", id)), &shown, &labels) { ctx.props.form_mut().timer_format = FORMATS[i].1.into(); }
        lay.next(ROW);
        let name = if up { ff("Start Time (ms)") } else { ff("Countdown Time (ms)") };
        fine::label(ui, ctx, lay.x, lay.y, &name, Some(("initial_time", VarType::Integer)));
        let r = Rect::from_min_size(pos2(lay.x, lay.y + UNDER), vec2(HALF, FIELD));
        if !crate::editor::property::text_panel::bound_chip(ui, r, (id, "initial_time"), ctx.bindings, "initial_time") {
            let ms = (ctx.props.value() * 1000.0).round() as i64;
            if let Some(v) = fine::number_field(ui, r, Id::new(("timer-ms", id)), &ms.to_string()) { *ctx.props.value_mut() = v.unwrap_or(0.0).max(0.0).round() / 1000.0; }
        }
        lay.next(ROW);
        fine::label(ui, ctx, lay.x, lay.y, &ff("Update Page Interval (ms)"), Some(("update_interval", VarType::Integer)));
        let r = Rect::from_min_size(pos2(lay.x, lay.y + UNDER), vec2(HALF, FIELD));
        if !crate::editor::property::text_panel::bound_chip(ui, r, (id, "update_interval"), ctx.bindings, "update_interval") {
            let ms = ctx.props.form().update_interval_ms.round() as i64;
            if let Some(v) = fine::number_field(ui, r, Id::new(("timer-interval", id)), &ms.to_string()) { ctx.props.form_mut().update_interval_ms = v.unwrap_or(0.0).max(0.0).round(); }
        }
        lay.next(ROW - 2.0);
    });
}
fn text_style(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| super::fine::text_block(ui, lay, ctx, super::fine::TextBlock { styling: true, color: "Primary Text" }));
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::{compose, reserved, tree::Paint};
    let mut p = n.props.clone();
    if p.style().is_empty() {
        *p.style_mut() = "Headline Small".into();
    }
    let seconds = cx.rt.vals.get(&n.id).and_then(|v| v.num).unwrap_or(p.value()) as f64;
    let text = reserved::text(cx, &p, timer_text(seconds, &p.form().timer_format));
    compose::proxy(&mut cx.tree, Paint::None, Some(text), "GestureDetector")
}
