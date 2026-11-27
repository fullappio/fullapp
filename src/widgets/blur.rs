//! Blur in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): its child blurred (ImageFiltered), or what is
//! behind it (BackdropFilter in rounded corners, under a tinted Container) with Backdrop, or left as it is without
//! Should Apply Blur. A single-child wrapper, as AspectRatio and Transform (`Gen::one_child_block`).
//!
//! Fixed (PLAN_MIGRATION.md, bugs): Sigma Y left unset follows Sigma X, its variable too (it followed the number only);
//! Sigma X, Sigma Y and Should Apply Blur carry their ⚙ in the panel (right/blur), the last one exported as the
//! filter's `enabled`; with Backdrop, the panel shows the backdrop's Border Radius and Color with their ⚙ (they had no
//! row, though the agent and the import set them). Without Should Apply Blur the child is written as it is (it was
//! `Builder(builder: (context) => child: …)`, which isn't Dart).

use super::panel::{Editor, PanelCtx, Row};
use super::{color_from, color_value, from, PropSpec, PropType, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{ColorRef, Kind, Node, VarType};
use egui::Ui;
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Blur,
    label: "Blur",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &[],
    // An older project's radius (the backdrop's corners until Border Radius is set: `clip_radius`).
    stored: &["radius"],
    description: "Blurs its one child (ImageFiltered), or with backdrop what is behind it (BackdropFilter, in rounded corners under a tinted Container); without applyBlur, the child as it is.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
    icon: super::WidgetIcon::new("material", '\u{e0ed}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    // 42-blur: Sigma X | Sigma Y 2.0, no tint, the backdrop's Border Radius unset.
    *p.value_mut() = 2.0;
    *p.fill_mut() = ColorRef::None;
    *p.radius_mut() = 0.0;
}

static PROPS: [PropSpec; 6] = [
    PropSpec { name: "sigmaX", label: "Sigma X", ty: PropType::Number, optional: false, help: "ImageFilter.blur's horizontal sigma", binding: Some("value"), fields: &["value"],
        get: |p| json!(p.value()), set: |p, v| { *p.value_mut() = from("sigmaX", v)?; Ok(()) }, ff: Some("blur.sigmaXValue"), dart: Some("sigmaX") },
    PropSpec { name: "sigmaY", label: "Sigma Y", ty: PropType::Number, optional: true, help: "the vertical sigma; null: sigmaX (its variable too)", binding: Some("sigma_y"), fields: &["form.sigma_y"],
        get: |p| json!(p.form().sigma_y), set: |p, v| { p.form_mut().sigma_y = from("sigmaY", v)?; Ok(()) }, ff: Some("blur.sigmaYValue"), dart: Some("sigmaY") },
    PropSpec { name: "applyBlur", label: "Should Apply Blur", ty: PropType::Bool, optional: false, help: "false: the child isn't blurred; from a variable, the filter's enabled", binding: Some("apply_blur"), fields: &["form.apply_blur"],
        get: |p| json!(p.form().apply_blur), set: |p, v| { p.form_mut().apply_blur = from("applyBlur", v)?; Ok(()) }, ff: Some("blur.blurValue"), dart: None },
    PropSpec { name: "backdrop", label: "Backdrop", ty: PropType::Bool, optional: false, help: "blur what is behind the widget (BackdropFilter) instead of its child", binding: None, fields: &["form.backdrop"],
        get: |p| json!(p.form().backdrop), set: |p, v| { p.form_mut().backdrop = from("backdrop", v)?; Ok(()) }, ff: Some("blur.backdrop"), dart: None },
    PropSpec { name: "borderRadius", label: "Border Radius", ty: PropType::Number, optional: false, help: "the corners of the backdrop's ClipRRect (shown with Backdrop and Apply Clip; an older project's stored radius until set)", binding: Some("clip_radius"), fields: &["spec.clip_radius"],
        get: |p| json!(clip_radius(p)), set: |p, v| {
            let r: f32 = from("borderRadius", v)?;
            // The older radius shown again changes nothing (the agent's view reads back the same).
            if !(p.spec.get("clip_radius").is_none() && r == p.radius()) { p.spec.insert("clip_radius".into(), crate::shaders::dart_double(r as f64)); }
            Ok(())
        }, ff: None, dart: None },
    // Not `color`: the stored `color` (a text's colour) is another field, as for Container.
    PropSpec { name: "fillColor", label: "Color", ty: PropType::Color, optional: true, help: "a tint over the backdrop (a Container's color; none when new, no row in the panel)", binding: Some("fill"), fields: &["fill"],
        get: |p| color_value(p.fill()), set: |p, v| { *p.fill_mut() = color_from("fillColor", v)?; Ok(()) }, ff: None, dart: None },
];

/// Blur Properties (42-blur, no ⌄): Sigma X ⚙ | Sigma Y ⚙, Should Apply Blur ⚙ (greyed until set), Backdrop; with
/// Backdrop, Apply Clip, then (clipped) the clip's shape (rectangle | circle) and, for a rectangle, its Border Radius.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];

fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::ff_rows as ff;
    use egui::{pos2, vec2, Id, Rect, Sense};
    let id = ctx.id;
    let mut f = ff::Form::begin(ui);
    let cap = f.line();
    ff::label_var(ui, f.x, cap, "Sigma X", Some(("value", VarType::Double)), id, ctx.bindings, ctx.choices);
    ff::label_var(ui, f.right_x(), cap, "Sigma Y", Some(("sigma_y", VarType::Double)), id, ctx.bindings, ctx.choices);
    let x = ctx.props.value();
    if !ff::bound_chip(ui, f.left(cap + 19.0), "value", VarType::Double, ctx.bindings) {
        if let Some(t) = ff::number_field(ui, f.left(cap + 19.0), Id::new(("blur-x", id)), &ff::decimal(x as f64), 0.0) { if let Ok(v) = t.parse() { *ctx.props.value_mut() = v; } }
    }
    if !ff::bound_chip(ui, f.right(cap + 19.0), "sigma_y", VarType::Double, ctx.bindings) {
        let y = ctx.props.form().sigma_y.unwrap_or(x);
        if let Some(t) = ff::number_field(ui, f.right(cap + 19.0), Id::new(("blur-y", id)), &ff::decimal(y as f64), 0.0) { ctx.props.form_mut().sigma_y = t.parse().ok(); }
    }
    let cap = f.switch();
    ff::switch_label(ui, f.x, cap, "Should Apply Blur", Some(("apply_blur", VarType::Boolean)), id, ctx.bindings, ctx.choices);
    // Set from a variable: the variable's chip on its line, as a spec row's switch (ff_rows::rows_in).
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
    ff::label(ui, f.x, cap, "Backdrop", ff::MUTED);
    let mut backdrop = ctx.props.form().backdrop;
    if ff::switch(ui, Id::new(("blur-backdrop", id)), f.x + f.w, cap + 4.5, &mut backdrop).changed() { ctx.props.form_mut().backdrop = backdrop; }
    if backdrop {
        let cap = f.switch();
        ff::label(ui, f.x, cap, "Apply Clip", ff::MUTED);
        let mut clip = clip_on(ctx.props);
        if ff::switch(ui, Id::new(("blur-clip", id)), f.x + f.w, cap + 4.5, &mut clip).changed() { ctx.props.spec.insert("clip".into(), clip.to_string()); }
        if clip {
            // The clip's shape: rectangle | circle in a #1B1E22 well 80 × 27, the chosen one on the panel's fill.
            let top = f.custom(9.0, 27.0, 10.0);
            let well = Rect::from_min_size(pos2(f.x, top), vec2(80.0, 27.0));
            ui.painter().rect_filled(well, 7, egui::Color32::from_rgb(0x1B, 0x1E, 0x22));
            let circle = crate::widget_specs::text(ctx.props, Kind::Blur, "clip_shape") == "Circle";
            for (i, name) in ["Rectangle", "Circle"].into_iter().enumerate() {
                let cell = Rect::from_min_size(pos2(well.left() + 2.0 + 38.0 * i as f32, well.top() + 3.0), vec2(37.0, 21.0));
                let on = circle == (i == 1);
                let response = ui.interact(cell, Id::new(("blur-shape", id, i)), Sense::click()).on_hover_text(name);
                if on { ui.painter().rect_filled(cell, 5, ff::PANEL); }
                let ink = egui::Stroke::new(1.5, if on || response.hovered() { ff::TEXT } else { ff::MUTED });
                if i == 0 { ui.painter().rect_stroke(Rect::from_center_size(cell.center(), vec2(11.0, 11.0)), 2, ink, egui::StrokeKind::Middle); }
                else { ui.painter().circle_stroke(cell.center(), 6.0, ink); }
                if response.clicked() { ctx.props.spec.insert("clip_shape".into(), name.to_string()); }
            }
            if !circle { ff::border_radius(ui, ctx, &mut f, "clip_radius", true, false); }
        }
    }
    f.finish(ui);
}

/// For a call written at `ind`: the child as it is without Should Apply Blur (`[`, the child, `][0],`);
/// `ImageFiltered(imageFilter: ImageFilter.blur(…),` and the child without Backdrop; else `ClipRRect(borderRadius: …,
/// child: BackdropFilter(`, its filter and `child: Container(color: …,` around the child, then `)),`.
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    // Should Apply Blur from a variable (its ⚙): the filter is there, `enabled` by the variable.
    let enabled = crate::bindings::dart_value(g.project, p, "apply_blur");
    if !p.form().apply_blur && enabled.is_none() {
        // The child as it is, as one expression: `[child][0],` (`const SizedBox()` without one).
        let child = g.block(ind + 1, |g, at| match n.children.first() {
            Some(c) => g.node(c, at),
            None => g.line(at, "const SizedBox(),"),
        });
        return Call::picked(child, "0".into());
    }
    // Sigma Y: its own value or variable, else Sigma X's (its variable too).
    let sigma_x = g.number(p, "value", p.value()).to_string();
    let sigma_x = if p.bindings.contains_key("value") { sigma_x } else { format!("{:.1}", p.value()) };
    let sigma_y = match (crate::bindings::dart_value(g.project, p, "sigma_y"), p.form().sigma_y) {
        (Some(v), _) => format!("({v}).toDouble()"),
        (None, Some(y)) => format!("{y:.1}"),
        (None, None) => sigma_x.clone(),
    };
    let blur = format!("ImageFilter.blur(sigmaX: {sigma_x}, sigmaY: {sigma_y})");
    if !p.form().backdrop {
        // Should Apply Blur without Backdrop: the child itself is blurred.
        let c = Call::new("ImageFiltered");
        let c = match &enabled { Some(e) => c.inline(format!("enabled: {e}")), None => c };
        return c.inline(format!("imageFilter: {blur}")).children(g.one_child_block(n, ind));
    }
    // A tint only when one is set (the agent's fillColor; the panel has none: 42-blur/05).
    let clip = clip_on(p);
    let depth = if clip { ind + 1 } else { ind };
    let inner = if *p.fill() != ColorRef::None || p.bindings.contains_key("fill") {
        Some(Call::new("Container").inline(format!("color: {}", g.bound_color(p, "fill", p.fill()))).children(g.one_child_block(n, depth)))
    } else { None };
    let filter = Call::new("BackdropFilter");
    let filter = match &enabled { Some(e) => filter.arg("enabled", e.clone()), None => filter };
    let filter = filter.arg("filter", blur);
    let filter = match inner { Some(tint) => filter.arg_call("child", tint), None => filter.children(g.one_child_block(n, depth)) };
    // Apply Clip (on until set): the clip's shape, a rectangle's Border Radius; off, the filter alone.
    if !clip { return filter; }
    if clip_circle(p) { return Call::new("ClipOval").child_open(filter); }
    let radius = crate::bindings::dart_value(g.project, p, "clip_radius").map(|v| format!("({v}).toDouble()")).unwrap_or_else(|| format!("{:.1}", clip_radius(p)));
    Call::new("ClipRRect").inline(format!("borderRadius: BorderRadius.circular({radius})")).child_open(filter)
}

/// Apply Clip (spec "clip", on until set).
fn clip_on(p: &crate::model::WidgetProps) -> bool { p.spec.get("clip").is_none_or(|v| v == "true") }
/// The clip's shape is a circle (spec "clip_shape").
fn clip_circle(p: &crate::model::WidgetProps) -> bool { p.spec.get("clip_shape").is_some_and(|v| v == "Circle") }
/// The rectangle's Border Radius (spec "clip_radius"; an older project's stored radius).
fn clip_radius(p: &crate::model::WidgetProps) -> f32 {
    p.spec.get("clip_radius").and_then(|v| v.trim().parse().ok()).unwrap_or_else(|| p.radius())
}

/// Blur as the export writes it: off, the child itself (no box of its own); without Backdrop,
/// `ImageFiltered(child)`, its blur painted (a Skia layer, as the engine's `ImageFilterLayer`); with it,
/// `ClipRRect(radius)` › `BackdropFilter` › `Container(color: tint, child)`, what is painted behind it blurred in the
/// clip (`BackdropFilterLayer`).
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose;
    use crate::layout::tree::Paint;
    let p = &n.props;
    let child = super::aspect_ratio::one_child(cx, n);
    if !p.form().apply_blur && !p.bindings.contains_key("apply_blur") {
        return child;
    }
    if !p.form().backdrop {
        // ImageFilter.blur(sigmaX, sigmaY ?? sigmaX); ImageFiltered paints it when either sigma is above 0.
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

#[cfg(test)]
mod tests {
    use crate::model::{ColorRef, Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::Blur).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["sigmaX"]["default"], &props["sigmaX"]["bindable"]), (&json!(2.0), &json!("value")));
        assert_eq!(props["sigmaY"]["default"], Value::Null);
        assert_eq!((&props["applyBlur"]["default"], &props["backdrop"]["default"]), (&json!(true), &json!(false)));
        // 42-blur: no Border Radius set, no tint.
        assert_eq!(props["borderRadius"]["default"], json!(0.0));
        assert_eq!(props["fillColor"]["default"], Value::Null);
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Blur");
        let mut blur = Node::new(Kind::Blur);
        let mut text = Node::new(Kind::Text);
        *text.props.text_mut() = "Behind".into();
        blur.children.push(text);
        let id = blur.id;
        p.pages[0].root.children.push(blur);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "sigmaX": 8, "sigmaY": 2, "backdrop": true, "borderRadius": 6, "fillColor": "Primary" })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = "            ClipRRect(borderRadius: BorderRadius.circular(6.0), child: BackdropFilter(
              filter: ImageFilter.blur(sigmaX: 8.0, sigmaY: 2.0),
              child: Container(color: context.appColors.primary,
                child:
                  [
                    Text('Behind',
";
        assert!(code.contains(expected), "{code}");
        let stored = &p.pages[0].root.find(id).unwrap().props;
        assert_eq!((stored.value(), stored.form().sigma_y, stored.spec.get("clip_radius").map(String::as_str), stored.fill()), (8.0, Some(2.0), Some("6.0"), &ColorRef::theme("Primary")));
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["sigmaX"], &view["props"]["sigmaY"], &view["props"]["backdrop"]), (&json!(8.0), &json!(2.0), &json!(true)));
        assert!(!view["props"].as_object().unwrap().contains_key("form") && !view["props"].as_object().unwrap().contains_key("value"), "{view}");
        set(&mut p, json!({ "backdrop": false, "sigmaY": null })).unwrap();
        assert!(crate::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("ImageFiltered(imageFilter: ImageFilter.blur(sigmaX: 8.0, sigmaY: 8.0),\n"));
        let e = set(&mut p, json!({ "applyBlur": "no" })).unwrap_err();
        assert!(e.contains("\"applyBlur\" can't be \"no\""), "{e}");
    }

    /// Sigma Y left unset follows Sigma X's variable; Should Apply Blur from a variable is the filter's `enabled`.
    #[test]
    fn sigma_y_and_should_apply_blur_follow_their_variables() {
        let mut p = Project::blank("Blur");
        p.app_state.push(crate::model::Variable::new("value", crate::model::VarType::Double, "4"));
        p.app_state.push(crate::model::Variable::new("flag", crate::model::VarType::Boolean, "true"));
        let mut blur = Node::new(Kind::Blur);
        blur.props.form_mut().apply_blur = false;
        blur.props.bindings.insert("value".into(), serde_json::from_value(json!({ "source": "AppState", "name": "value", "ty": "Double" })).unwrap());
        blur.props.bindings.insert("apply_blur".into(), serde_json::from_value(json!({ "source": "AppState", "name": "flag", "ty": "Boolean" })).unwrap());
        p.pages[0].root.children.push(blur);
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("ImageFiltered(enabled: flag, imageFilter: ImageFilter.blur(sigmaX: (value).toDouble(), sigmaY: (value).toDouble()),"), "{code}");
    }
}
