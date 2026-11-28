pub(crate) use crate::widget::aspect_ratio::*;
use crate::core::model::{Node, VarType};
use egui::Ui;
use super::panel::{Editor, PanelCtx, Row};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::AspectRatio, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::ff_rows as fr;
    let id = ctx.id;
    let mut f = fr::Form::begin(ui);
    let preset = ctx.props.spec.get("ratio").cloned().unwrap_or_else(|| "Custom".into());
    let cap = f.line();
    fr::label(ui, f.x, cap, &crate::editor::tone::ff("Ratio"), fullapp_theme::color(ui, fullapp_theme::Role::FormTextMuted));
    let custom = crate::editor::tone::ff("Custom");
    let mut names = vec![custom.as_str()];
    names.extend(RATIOS.iter().map(|(n, _)| *n));
    let at = names.iter().position(|n| *n == preset).unwrap_or(0);
    if let Some(i) = fr::dropdown(ui, egui::Id::new(("ar-ratio", id)), f.full(cap + 19.0), &names, at) {
        if i == 0 { ctx.props.spec.remove("ratio"); } else { ctx.props.spec.insert("ratio".into(), names[i].to_string()); *ctx.props.aspect_mut() = RATIOS[i - 1].1; }
    }
    if ctx.props.spec.get("ratio").is_none() {
        let cap = f.line();
        fr::label_var(ui, f.x, cap, &crate::editor::tone::ff("Value"), Some(("aspect", VarType::Double)), id, ctx.bindings, ctx.choices);
        let cell = f.left(cap + 19.0);
        if !fr::bound_chip(ui, cell, "aspect", VarType::Double, ctx.bindings) {
            if let Some(t) = fr::number_field(ui, cell, egui::Id::new(("ar-value", id)), &fr::decimal(ctx.props.aspect() as f64), 0.0) {
                if let Ok(v) = t.parse::<f32>() { if v > 0.0 { *ctx.props.aspect_mut() = v; } }
            }
        }
    }
    f.finish(ui);
}
pub(crate) fn one_child(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    match n.children.first() {
        Some(c) => cx.child(c),
        None => crate::render::layout::compose::sized_box(&mut cx.tree, None, None, None),
    }
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    let child = one_child(cx, n);
    let ratio = (n.props.aspect() as f64 * 1000.0).round() / 1000.0;
    crate::render::layout::compose::aspect_ratio(&mut cx.tree, ratio, Some(child))
}
