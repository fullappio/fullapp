pub(crate) use crate::widget::blur::*;
use crate::core::model::{ColorRef, Kind, Node, VarType};
use crate::editor::tone::ff;
use egui::Ui;
use fullapp_theme::{color, Role};
use super::panel::{Editor, PanelCtx, Row};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::Blur, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::ff_rows as ff;
    use egui::{pos2, vec2, Id, Rect, Sense};
    let id = ctx.id;
    let mut f = ff::Form::begin(ui);
    let cap = f.line();
    ff::label_var(ui, f.x, cap, &ff("Sigma X"), Some(("value", VarType::Double)), id, ctx.bindings, ctx.choices);
    ff::label_var(ui, f.right_x(), cap, &ff("Sigma Y"), Some(("sigma_y", VarType::Double)), id, ctx.bindings, ctx.choices);
    let x = ctx.props.value();
    if !ff::bound_chip(ui, f.left(cap + 19.0), "value", VarType::Double, ctx.bindings) {
        if let Some(t) = ff::number_field(ui, f.left(cap + 19.0), Id::new(("blur-x", id)), &ff::decimal(x as f64), 0.0) { if let Ok(v) = t.parse() { *ctx.props.value_mut() = v; } }
    }
    if !ff::bound_chip(ui, f.right(cap + 19.0), "sigma_y", VarType::Double, ctx.bindings) {
        let y = ctx.props.form().sigma_y.unwrap_or(x);
        if let Some(t) = ff::number_field(ui, f.right(cap + 19.0), Id::new(("blur-y", id)), &ff::decimal(y as f64), 0.0) { ctx.props.form_mut().sigma_y = t.parse().ok(); }
    }
    let cap = f.switch();
    ff::switch_label(ui, f.x, cap, &ff("Should Apply Blur"), Some(("apply_blur", VarType::Boolean)), id, ctx.bindings, ctx.choices);
    let chip = egui::Rect::from_min_size(egui::pos2(f.x + f.w - ff::HALF, cap - 11.0), egui::vec2(ff::HALF, ff::FIELD));
    if !ff::bound_chip(ui, chip, "apply_blur", VarType::Boolean, ctx.bindings) {
        let mut on = ctx.props.form().apply_blur;
        let dim = on && !ctx.props.spec.contains_key("apply_blur_set");
        if ff::switch_look(ui, Id::new(("blur-apply", id)), f.x + f.w, cap + 4.5, &mut on, dim).changed() {
            ctx.props.form_mut().apply_blur = on;
            ctx.props.spec.insert("apply_blur_set".into(), "true".into());
        }
    }
    let cap = f.switch();
    ff::label(ui, f.x, cap, &ff("Backdrop"), color(ui, Role::FormTextMuted));
    let mut backdrop = ctx.props.form().backdrop;
    if ff::switch(ui, Id::new(("blur-backdrop", id)), f.x + f.w, cap + 4.5, &mut backdrop).changed() { ctx.props.form_mut().backdrop = backdrop; }
    if backdrop {
        let cap = f.switch();
        ff::label(ui, f.x, cap, &ff("Apply Clip"), color(ui, Role::FormTextMuted));
        let mut clip = clip_on(ctx.props);
        if ff::switch(ui, Id::new(("blur-clip", id)), f.x + f.w, cap + 4.5, &mut clip).changed() { ctx.props.spec.insert("clip".into(), clip.to_string()); }
        if clip {
            let top = f.custom(9.0, 27.0, 10.0);
            let well = Rect::from_min_size(pos2(f.x, top), vec2(80.0, 27.0));
            ui.painter().rect_filled(well, 7, color(ui, Role::BuildPanelFineWell));
            let circle = crate::editor::property::widget_specs::text(ctx.props, Kind::Blur, "clip_shape") == "Circle";
            for (i, name) in ["Rectangle", "Circle"].into_iter().enumerate() {
                let cell = Rect::from_min_size(pos2(well.left() + 2.0 + 38.0 * i as f32, well.top() + 3.0), vec2(37.0, 21.0));
                let on = circle == (i == 1);
                let response = ui.interact(cell, Id::new(("blur-shape", id, i)), Sense::click()).on_hover_text(ff(name));
                if on { ui.painter().rect_filled(cell, 5, color(ui, Role::FormSurface)); }
                let ink = egui::Stroke::new(1.5, if on || response.hovered() { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) });
                if i == 0 { ui.painter().rect_stroke(Rect::from_center_size(cell.center(), vec2(11.0, 11.0)), 2, ink, egui::StrokeKind::Middle); }
                else { ui.painter().circle_stroke(cell.center(), 6.0, ink); }
                if response.clicked() { ctx.props.spec.insert("clip_shape".into(), name.to_string()); }
            }
            if !circle { ff::border_radius(ui, ctx, &mut f, "clip_radius", true, false); }
        }
    }
    f.finish(ui);
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::compose;
    use crate::render::layout::tree::Paint;
    let p = &n.props;
    let child = super::aspect_ratio::one_child(cx, n);
    if !p.form().apply_blur && !p.bindings.contains_key("apply_blur") {
        return child;
    }
    if !p.form().backdrop {
        let sx = p.value() as f64;
        let sy = p.form().sigma_y.map_or(sx, |v| v as f64);
        let paint = if sx > 0.0 || sy > 0.0 { Paint::Blur { sigma_x: sx, sigma_y: sy } } else { Paint::None };
        return compose::proxy(&mut cx.tree, paint, Some(child), "ImageFiltered");
    }
    let inner = if *p.fill() != ColorRef::None {
        let fill = cx.color(p.fill());
        compose::container(&mut cx.tree, compose::ContainerSpec { color: Some(fill), child: Some(child), ..Default::default() })
    } else { child };
    let (sx, sy) = (p.value() as f64, p.form().sigma_y.map_or(p.value() as f64, |v| v as f64));
    let filter = compose::proxy(&mut cx.tree, Paint::Backdrop { sigma_x: sx, sigma_y: sy }, Some(inner), "BackdropFilter");
    if !clip_on(p) { return filter; }
    if clip_circle(p) { return compose::proxy(&mut cx.tree, Paint::Clip { radius: None, oval: true }, Some(filter), "ClipOval"); }
    compose::proxy(&mut cx.tree, Paint::Clip { radius: Some([clip_radius(p) as f64; 4]), oval: false }, Some(filter), "ClipRRect")
}
