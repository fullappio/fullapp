use crate::core::model::{Node, VarType};
use super::panel::{Editor, Row};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::Icon, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 2] = [
    Row::TitleBinding("Icon", "icon", VarType::String),
    Row::Editor(Editor::Custom(icon_rows)),
];
fn icon_rows(ui: &mut egui::Ui, ctx: &mut super::panel::PanelCtx) {
    use super::ff_rows::{self as fr, Form, FIELD};
    let id = ctx.id;
    let mut f = Form::begin(ui);
    let cap = f.custom(12.0, 21.0 + FIELD, 10.0);
    fr::label(ui, f.x, cap, &crate::editor::tone::ff("Icon"), fullapp_theme::color(ui, fullapp_theme::Role::FormTextMuted));
    let r = egui::Rect::from_min_size(egui::pos2(f.x, cap + 21.0), egui::vec2(132.0, FIELD));
    let mut c = ui.new_child(egui::UiBuilder::new().max_rect(r));
    crate::editor::property::icon_picker::button(&mut c, ("icon", id), ctx.props.icon_mut(), ctx.custom_icons);
    let cap = f.custom(14.0, 19.0 + FIELD, 10.0);
    fr::label_var(ui, f.x, cap, &crate::editor::tone::ff("Icon Size"), Some(("icon_size", VarType::Double)), id, ctx.bindings, ctx.choices);
    fr::label_var(ui, f.right_x(), cap, &crate::editor::tone::ff("Icon Color"), Some(("color", VarType::Color)), id, ctx.bindings, ctx.choices);
    let cell = f.left(cap + 19.0);
    if !fr::bound_chip(ui, cell, "icon_size", VarType::Double, ctx.bindings) {
        let v = ctx.props.icon_size();
        if let Some(t) = fr::number_field(ui, cell, egui::Id::new(("icon-size", id)), &fr::decimal(if v > 0.0 { v as f64 } else { 24.0 }), 0.0) { *ctx.props.icon_size_mut() = t.parse().unwrap_or(0.0); }
    }
    let cell = f.right(cap + 19.0);
    if !fr::bound_chip(ui, cell, "color", VarType::Color, ctx.bindings) {
        let mut c = ctx.props.color().clone();
        if super::fine::color(ui, cell, egui::Id::new(("icon-color", id)), &mut c, ctx.theme, crate::core::model::ColorRef::None, true) { *ctx.props.color_mut() = c; }
    }
    f.finish(ui);
}
pub(crate) fn icon_box(cx: &mut crate::render::layout::BuildCx, icon: &str, size: f64, color: u32) -> crate::render::layout::BoxId {
    use crate::render::layout::{compose, prim::LeafRule, Size};
    let glyph = compose::leaf(&mut cx.tree, LeafRule::Fixed(Size::new(size, size)));
    cx.tree.node_mut(glyph).origin.flutter = "RichText";
    cx.special.insert(glyph, crate::render::layout::build::Special::Glyph { icon: icon.to_string(), size, color });
    let center = compose::center(&mut cx.tree, Some(glyph));
    let b = compose::sized_box(&mut cx.tree, Some(size), Some(size), Some(center));
    cx.tree.node_mut(b).origin.flutter = "Icon";
    b
}
pub(crate) fn icon_color(cx: &crate::render::layout::BuildCx, c: &crate::core::model::ColorRef) -> u32 {
    if *c == crate::core::model::ColorRef::None { cx.theme_color("Primary Text") } else { cx.color(c) }
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    let p = &n.props;
    let color = icon_color(cx, p.color());
    icon_box(cx, p.icon(), p.icon_size() as f64, color)
}
