use crate::core::model::{ColorRef, Node, VarType};
use egui::Ui;
use super::panel::{Editor, PanelCtx, Row};
use crate::editor::tone::ff;
use fullapp_theme::{color, Role};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::ProgressBar, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::ff_rows as ff;
    use crate::editor::property::text_panel as tp;
    use egui::{pos2, vec2, Id, Rect};
    let (id, theme) = (ctx.id, ctx.theme);
    let mut f = ff::Form::begin(ui);
    let cap = f.line();
    ff::label_var(ui, f.x, cap, &ff("Progress Value"), Some(("value", VarType::Double)), id, ctx.bindings, ctx.choices);
    let cell = f.left(cap + 19.0);
    if !ff::bound_chip(ui, cell, "value", VarType::Double, ctx.bindings) {
        if let Some(t) = ff::number_field(ui, cell, Id::new(("pb-value", id)), &ff::decimal(ctx.props.value() as f64), 0.0) { if let Ok(v) = t.parse() { *ctx.props.value_mut() = v; } }
    }
    let cap = f.line();
    ff::label(ui, f.x, cap, &ff("Progress Bar Shape"), color(ui, Role::FormTextMuted));
    let names = ["Circular", "Linear"].map(ff);
    let shapes = [names[0].as_str(), names[1].as_str()];
    if let Some(i) = ff::dropdown(ui, Id::new(("pb-shape", id)), f.full(cap + 19.0), &shapes, usize::from(!ctx.props.circular())) { *ctx.props.circular_mut() = i == 0; }
    let circular = ctx.props.circular();
    let cap = f.line_of(20.0, ff::FIELD);
    let size_label = if circular { "Diameter" } else { "Width" };
    ff::label_var(ui, f.x, cap, &ff(size_label), Some(("diameter", VarType::Double)), id, ctx.bindings, ctx.choices);
    let mut pct = ctx.props.spec.get("diameter_unit").is_some_and(|u| u == "%");
    if ff::units(ui, Id::new(("pb-units", id)), f.x + ff::HALF - 9.0, cap, &mut pct) {
        if pct { ctx.props.spec.insert("diameter_unit".into(), "%".into()); } else { ctx.props.spec.remove("diameter_unit"); }
    }
    let cell = Rect::from_min_size(pos2(f.x, cap + 20.0), vec2(ff::HALF, ff::FIELD));
    if !ff::bound_chip(ui, cell, "diameter", VarType::Double, ctx.bindings) {
        let d = ctx.props.form().diameter;
        if let Some(v) = ff::size_field(ui, cell, Id::new(("pb-diameter", id)), (d > 0.0).then_some(d), false, "") { ctx.props.form_mut().diameter = v.filter(|x| x.is_finite()).unwrap_or(0.0); }
    }
    ff::label(ui, f.right_x(), cap, &ff("Thickness"), color(ui, Role::FormTextMuted));
    let cell = Rect::from_min_size(pos2(f.right_x(), cap + 20.0), vec2(ff::HALF, ff::FIELD));
    if !ff::bound_chip(ui, cell, "height", VarType::Double, ctx.bindings) {
        if let Some(t) = ff::number_field(ui, cell, Id::new(("pb-thickness", id)), &ff::decimal(ctx.props.height as f64), 0.0) { if let Ok(v) = t.parse() { ctx.props.height = v; } }
    }
    let cap = f.line();
    let cell = f.left(cap + 19.0);
    if circular {
        ff::label_var(ui, f.x, cap, &ff("Start Angle (degree)"), Some(("start_angle", VarType::Double)), id, ctx.bindings, ctx.choices);
        if !ff::bound_chip(ui, cell, "start_angle", VarType::Double, ctx.bindings) {
            let shown = ctx.props.form().start_angle.map(|a| ff::decimal(a as f64)).unwrap_or_default();
            if let Some(t) = ff::number_field(ui, cell, Id::new(("pb-angle", id)), &shown, 0.0) { ctx.props.form_mut().start_angle = t.parse().ok(); }
        }
    } else {
        ff::label_var(ui, f.x, cap, &ff("End Radius"), Some(("end_radius", VarType::Double)), id, ctx.bindings, ctx.choices);
        if !ff::bound_chip(ui, cell, "end_radius", VarType::Double, ctx.bindings) {
            let shown = ctx.props.spec.get("end_radius").cloned().unwrap_or_default();
            if let Some(t) = ff::number_field(ui, cell, Id::new(("pb-end-radius", id)), &shown, 0.0) {
                if t.is_empty() { ctx.props.spec.remove("end_radius"); } else { ctx.props.spec.insert("end_radius".into(), t); }
            }
        }
    }
    let cap = f.switch();
    ff::switch_label(ui, f.x, cap, &ff("Animate Progress"), Some(("animate", VarType::Boolean)), id, ctx.bindings, ctx.choices);
    if !ctx.bindings.contains_key("animate") {
        let mut on = ctx.props.form().animate;
        if ff::switch(ui, Id::new(("pb-animate", id)), f.x + f.w, cap + 4.5, &mut on).changed() { ctx.props.form_mut().animate = on; }
    }
    let cap = f.line();
    ff::label_var(ui, f.x, cap, &ff("Progress Color"), Some(("color", VarType::Color)), id, ctx.bindings, ctx.choices);
    ff::label_var(ui, f.right_x(), cap, &ff("Background Color"), Some(("fill", VarType::Color)), id, ctx.bindings, ctx.choices);
    if !ff::bound_chip(ui, f.left(cap + 19.0), "color", VarType::Color, ctx.bindings) {
        if let Some(c) = ff::color_cell(ui, f.left(cap + 19.0), ("pc", id), &ctx.props.color().clone(), theme, ColorRef::None, false) { *ctx.props.color_mut() = c; }
    }
    if !ff::bound_chip(ui, f.right(cap + 19.0), "fill", VarType::Color, ctx.bindings) {
        if let Some(c) = ff::color_cell(ui, f.right(cap + 19.0), ("pt", id), &ctx.props.fill().clone(), theme, ColorRef::None, false) { *ctx.props.fill_mut() = c; }
    }
    let (open, title) = ff::sub_title(ui, &mut f, id, &ff("Text"), 18.0, true);
    if open {
        f.end = title + 18.0;
        let cap = f.line();
        ff::label_var(ui, f.x, cap, &ff("Text"), Some(("text", VarType::String)), id, ctx.bindings, ctx.choices);
        let cell = f.full(cap + 19.0);
        if !ff::bound_chip(ui, cell, "text", VarType::String, ctx.bindings) {
            let mut text = ctx.props.text().clone();
            if ff::text_field(ui, cell, Id::new(("pb-text", id)), &mut text, "", 0.0).changed() { *ctx.props.text_mut() = text; }
        }
        let t = f.end + 12.0 + 19.0;
        let (x, w) = (f.x, f.w);
        let right = x + ff::HALF + ff::GAP;
        let p = &mut *ctx.props;
        if p.style().is_empty() { *p.style_mut() = "Headline Small".into(); }
        tp::label(ui, x, t - 22.0, &ff("Theme Text Style"));
        tp::theme_style(ui, Rect::from_min_size(pos2(x, t), vec2(w, ff::FIELD)), id, p, theme);
        let r = t + 63.0;
        tp::label(ui, x, r - 22.0, &ff("Font Family"));
        let family_rect = Rect::from_min_size(pos2(x, r), vec2(w, ff::FIELD));
        tp::font_family(ui, family_rect, id, p, theme);
        let family = if p.button().font_family.is_empty() { theme.heading_font.clone() } else { p.button().font_family.clone() };
        let shown = if p.button().font_family.is_empty() || p.button().font_family == theme.heading_font { ff("Primary Family") }
            else if p.button().font_family == theme.body_font { ff("Secondary Family") } else { p.button().font_family.clone() };
        if let Some(font) = ff::family_font(ui.ctx(), &family, 13.0) {
            let inner = Rect::from_min_max(pos2(family_rect.left() + 2.0, family_rect.top() + 2.0), pos2(family_rect.right() - 30.0, family_rect.bottom() - 2.0));
            ui.painter().rect_filled(inner, 6, color(ui, Role::FormSurface));
            ui.painter().text(pos2(family_rect.left() + 11.0, family_rect.center().y), egui::Align2::LEFT_CENTER, shown, font, color(ui, Role::FormText));
        }
        let r = t + 127.0;
        tp::label(ui, x, r - 22.0, &ff("Font Weight"));
        tp::label(ui, x + 168.0, r - 21.0, &ff("Styling"));
        tp::font_weight(ui, Rect::from_min_size(pos2(x, r), vec2(154.0, ff::FIELD)), id, p, theme);
        tp::styling(ui, Rect::from_min_size(pos2(x + 168.0, r), vec2(w - 168.0, ff::FIELD)), id, p);
        let r = t + 191.0;
        let l = tp::label(ui, x, r - 22.0, &ff("Font Size"));
        tp::variable(ui, l, &ff("Font Size"), id, "font_size", VarType::Double, ctx.bindings, ctx.choices);
        let l = tp::label(ui, right, r - 22.0, &ff("Text Color"));
        tp::variable(ui, l, &ff("Text Color"), id, "text_color", VarType::Color, ctx.bindings, ctx.choices);
        let size_r = Rect::from_min_size(pos2(x, r), vec2(ff::HALF, ff::FIELD));
        if !ff::bound_chip(ui, size_r, "font_size", VarType::Double, ctx.bindings) {
            let style_size = theme.styles.iter().find(|s| s.name == *p.style()).map(|s| s.size).unwrap_or(14.0);
            let shown = if p.font_size() > 0.0 { p.font_size() } else { style_size };
            if let Some(t) = ff::number_field(ui, size_r, Id::new(("pb-font-size", id)), &ff::decimal(shown as f64), 0.0) {
                let v: f32 = t.parse().unwrap_or(0.0);
                *p.font_size_mut() = if v > 0.0 && v != style_size { v } else { 0.0 };
            }
        }
        let color_r = Rect::from_min_size(pos2(right, r), vec2(ff::HALF, ff::FIELD));
        if !ff::bound_chip(ui, color_r, "text_color", VarType::Color, ctx.bindings) {
            let c = crate::editor::property::widget_specs::decode_color(p.spec.get("text_color").map(String::as_str).unwrap_or(""));
            let shown = if c == ColorRef::None { ColorRef::theme("Primary Text") } else { c };
            ui.data_mut(|d| d.insert_temp(Id::new("color_chip_inherit"), true));
            if let Some(c) = ff::color_cell(ui, color_r, ("pb-text-color", id), &shown, theme, ColorRef::theme("Primary Text"), false) {
                p.spec.insert("text_color".into(), crate::editor::property::widget_specs::encode_color(&c));
            }
            ui.data_mut(|d| d.remove::<bool>(Id::new("color_chip_inherit")));
        }
        let r = t + 258.0;
        let l = tp::label(ui, x, r - 22.0, &ff("Line Height"));
        tp::variable(ui, l, &ff("Line Height"), id, "line_height", VarType::Double, ctx.bindings, ctx.choices);
        let l = tp::label(ui, right, r - 22.0, &ff("Letter Spacing"));
        tp::variable(ui, l, &ff("Letter Spacing"), id, "letter_spacing", VarType::Double, ctx.bindings, ctx.choices);
        for (c, key) in ["line_height", "letter_spacing"].into_iter().enumerate() {
            let cell = Rect::from_min_size(pos2(if c == 0 { x } else { right }, r), vec2(ff::HALF, ff::FIELD));
            if ff::bound_chip(ui, cell, key, VarType::Double, ctx.bindings) { continue; }
            let v = if c == 0 { p.button().line_height } else { p.button().letter_spacing };
            let shown = if v != 0.0 { ff::decimal(v as f64) } else { String::new() };
            if let Some(t) = ff::number_field(ui, cell, Id::new(("pb-text-spacing", id, key)), &shown, 0.0) {
                let v: f32 = t.parse().unwrap_or(0.0);
                if c == 0 { p.button_mut().line_height = v.max(0.0); } else { p.button_mut().letter_spacing = v; }
            }
        }
        let r = t + 321.0;
        tp::label(ui, x, r - 22.0, &ff("Text Align"));
        tp::text_align(ui, Rect::from_min_size(pos2(x, r), vec2(ff::HALF, ff::FIELD)), id, p);
        let shadows_top = t + 397.0;
        ui.painter().text(pos2(x, shadows_top - 28.0), egui::Align2::LEFT_TOP, ff("Shadows"), fullapp_ui::control::semibold(13.0), color(ui, Role::FormText));
        let mut remove = None;
        for i in 0..p.button().text_shadows.len() {
            let card = Rect::from_min_size(pos2(x, shadows_top + i as f32 * (tp::shadow_card_height() + 9.0)), vec2(w, tp::shadow_card_height()));
            if tp::shadow_card(ui, card, id, i, p, theme) { remove = Some(i); }
        }
        if let Some(i) = remove {
            p.button_mut().text_shadows.remove(i);
            let colors = &mut p.button_mut().text_shadow_colors;
            if i < colors.len() { colors.remove(i); }
        }
        let add_top = shadows_top + p.button().text_shadows.len() as f32 * (tp::shadow_card_height() + 9.0);
        if tp::outlined(ui, Rect::from_min_size(pos2(x, add_top), vec2(ff::HALF + 1.0, ff::FIELD)), Id::new(("pb-add-shadow", id)), &ff("Add Shadow")).clicked() {
            let b = p.button_mut();
            let n = b.text_shadows.len();
            b.text_shadow_colors.resize(n, ColorRef::None);
            b.text_shadows.push([2.0, 2.0, 2.0]);
            b.text_shadow_colors.push(ColorRef::theme("Secondary Text"));
        }
        f.end = add_top + ff::FIELD;
        let cap = f.line();
        tp::label(ui, x, cap - 3.0, &ff("Text Overflow Replacement"));
        let or = f.full(cap + 19.0);
        let shown = p.text_overflow().map(|m| if m == crate::core::model::TextOverflowMode::Ellipsis { "Ellipsis (...)" } else { m.label() }).unwrap_or("Unspecified");
        let oid = Id::new(("pb-text-overflow", id));
        let fill = color(ui, Role::FieldFillDeep);
        tp::select(ui, or, oid, fill, &super::text_rows::overflow_name(shown));
        let rows: Vec<String> = ["Unspecified", "Clip", "Ellipsis (...)", "Fade", "Visible"].iter().map(|s| super::text_rows::overflow_name(s)).collect();
        let current = p.text_overflow().map(|m| 1 + crate::core::model::TextOverflowMode::ALL.iter().position(|x| *x == m).unwrap_or(0)).unwrap_or(0);
        if let Some(i) = tp::list(ui, oid, or, w, &rows, Some(current), 5) { *p.text_overflow_mut() = if i == 0 { None } else { Some(crate::core::model::TextOverflowMode::ALL[i - 1]) }; }
    }
    f.finish(ui);
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::geom::{Axis, Offset, Rect};
    use crate::render::layout::paint::Op;
    use crate::render::layout::prim::{CrossAxisAlignment, FlexSpec, MainAxisAlignment, MainAxisSize};
    use crate::render::layout::sketch::{self, Cap, Path, SketchPaint};
    use crate::render::layout::{build::Special, compose, reserved, tree::Paint};
    use std::rc::Rc;
    let p = &n.props;
    let f = p.form();
    let percent = ((p.value() as f64 * 100.0).round() / 100.0).clamp(0.0, 1.0);
    let (progress, background) = (cx.color(p.color()), cx.color(p.fill()));
    let center = (!p.text().is_empty()).then(|| {
        let mut text_props = p.clone();
        *text_props.color_mut() = crate::editor::property::widget_specs::decode_color(p.spec.get("text_color").map(String::as_str).unwrap_or(""));
        if text_props.style().is_empty() {
            *text_props.style_mut() = "Headline Small".into();
        }
        let text = cx.rt.resolve(p.text());
        let t = reserved::text(cx, &text_props, text);
        compose::center(&mut cx.tree, Some(t))
    });
    let body = if p.circular() {
        let r = if p.spec.get("diameter_unit").is_some_and(|u| u == "%") {
            cx.media.size.w * ((f.diameter as f64 / 200.0) * 10000.0).round() / 10000.0
        } else {
            f.diameter as f64 / 2.0
        };
        let line_width = ((p.height as f64) * 10.0).round() / 10.0;
        let start = f.start_angle.unwrap_or(0.0) as f64;
        let child = center.unwrap_or_else(|| compose::sized_box_expand(&mut cx.tree, None));
        let square = compose::sized_box(&mut cx.tree, Some(2.0 * r), Some(2.0 * r), Some(child));
        let painter: sketch::SketchFn = Rc::new(move |rect: Rect| {
            let c = Offset::new(rect.x + rect.w / 2.0, rect.y + rect.h / 2.0);
            let radius = r - line_width / 2.0;
            let oval = Rect::new(c.x - radius, c.y - radius, 2.0 * radius, 2.0 * radius);
            let mut circle = Path::new();
            circle.add_oval(oval);
            let mut arc = Path::new();
            arc.add_arc(oval, (start - 90.0).to_radians(), (percent * 360.0).to_radians());
            vec![sketch::path(circle, SketchPaint::stroke(background, line_width, Cap::Butt)), sketch::path(arc, SketchPaint::stroke(progress, line_width, Cap::Butt))]
        });
        cx.special.insert(square, Special::Sketch(painter));
        let spec = FlexSpec {
            direction: Axis::Vertical,
            main_axis_size: MainAxisSize::Min,
            main_axis_alignment: MainAxisAlignment::Center,
            cross_axis_alignment: CrossAxisAlignment::Center,
            ..FlexSpec::default()
        };
        compose::flex(&mut cx.tree, spec, &[square])
    } else {
        let bar_radius = p.spec.get("end_radius").and_then(|v| v.trim().parse::<f64>().ok()).unwrap_or(p.height as f64 / 2.0);
        let width = if p.spec.get("diameter_unit").is_some_and(|u| u == "%") { cx.media.size.w * f.diameter as f64 / 100.0 } else { f.diameter as f64 };
        let child = center.unwrap_or_else(|| compose::sized_box_shrink(&mut cx.tree, None));
        let line = compose::sized_box(&mut cx.tree, Some(width), Some(p.height as f64), Some(child));
        let painter: sketch::SketchFn = Rc::new(move |rect: Rect| {
            let radius = [bar_radius.min(rect.h / 2.0).min(rect.w / 2.0); 4];
            let mut back = Path::new();
            back.add_rrect(rect, radius);
            let mut ops = vec![sketch::path(back, SketchPaint::fill(background))];
            if percent > 0.0 {
                let w = rect.w * percent;
                let mut bar = Path::new();
                bar.add_rrect(Rect::new(rect.x, rect.y, w, rect.h), [bar_radius.min(rect.h / 2.0).min(w / 2.0); 4]);
                ops.push(Op::ClipRRect { rect, radius, oval: false });
                ops.push(sketch::path(bar, SketchPaint::fill(progress)));
                ops.push(Op::ClipPop);
            }
            ops
        });
        cx.special.insert(line, Special::Sketch(painter));
        let spec = FlexSpec { cross_axis_alignment: CrossAxisAlignment::Center, ..FlexSpec::default() };
        compose::flex(&mut cx.tree, spec, &[line])
    };
    compose::proxy(&mut cx.tree, Paint::None, Some(body), "Material")
}
