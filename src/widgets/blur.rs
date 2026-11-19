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
use crate::right::{color_chip, switch_line, toggle, value_box};
use egui::Ui;
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Blur,
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "Blurs its one child (ImageFiltered), or with backdrop what is behind it (BackdropFilter, in rounded corners under a tinted Container); without applyBlur, the child as it is.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
};

static PROPS: [PropSpec; 6] = [
    PropSpec { name: "sigmaX", label: "Sigma X", ty: PropType::Number, optional: false, help: "ImageFilter.blur's horizontal sigma", binding: Some("value"), fields: &["value"],
        get: |p| json!(p.value()), set: |p, v| { *p.value_mut() = from("sigmaX", v)?; Ok(()) } },
    PropSpec { name: "sigmaY", label: "Sigma Y", ty: PropType::Number, optional: true, help: "the vertical sigma; null: sigmaX (its variable too)", binding: Some("sigma_y"), fields: &["form.sigma_y"],
        get: |p| json!(p.form().sigma_y), set: |p, v| { p.form_mut().sigma_y = from("sigmaY", v)?; Ok(()) } },
    PropSpec { name: "applyBlur", label: "Should Apply Blur", ty: PropType::Bool, optional: false, help: "false: the child isn't blurred; from a variable, the filter's enabled", binding: Some("apply_blur"), fields: &["form.apply_blur"],
        get: |p| json!(p.form().apply_blur), set: |p, v| { p.form_mut().apply_blur = from("applyBlur", v)?; Ok(()) } },
    PropSpec { name: "backdrop", label: "Backdrop", ty: PropType::Bool, optional: false, help: "blur what is behind the widget (BackdropFilter) instead of its child", binding: None, fields: &["form.backdrop"],
        get: |p| json!(p.form().backdrop), set: |p, v| { p.form_mut().backdrop = from("backdrop", v)?; Ok(()) } },
    PropSpec { name: "borderRadius", label: "Border Radius", ty: PropType::Number, optional: false, help: "the corners of the backdrop's ClipRRect (shown with Backdrop)", binding: Some("radius"), fields: &["radius"],
        get: |p| json!(p.radius()), set: |p, v| { *p.radius_mut() = from("borderRadius", v)?; Ok(()) } },
    // Not `color`: the stored `color` (a text's colour) is another field, as for Container.
    PropSpec { name: "fillColor", label: "Color", ty: PropType::Color, optional: true, help: "the tint over the backdrop (its Container's color; shown with Backdrop)", binding: Some("fill"), fields: &["fill"],
        get: |p| color_value(p.fill()), set: |p, v| { *p.fill_mut() = color_from("fillColor", v)?; Ok(()) } },
];

/// The Blur Properties section (right/blur): Sigma X ⚙ | Sigma Y ⚙, Should Apply Blur ⚙, Backdrop; with Backdrop, the
/// backdrop's Border Radius ⚙ | Color ⚙.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];

fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, theme, choices) = (ctx.id, ctx.theme, ctx.choices);
    let bindings = &mut *ctx.bindings;
    let p = &mut *ctx.props;
    // Edited as copies (several of the kind's values at once), written back when changed.
    let (mut value_v, mut form_v) = (p.value(), p.form().clone());
    let (value, f) = (&mut value_v, &mut form_v);
    ui.columns(2, |cols| {
        crate::bindings::row_keyed(&mut cols[0], "Sigma X", id, "value", VarType::Double, bindings, choices, |ui| { value_box(ui, ("blur-x", id), value); });
        let mut y = f.sigma_y.unwrap_or(*value);
        crate::bindings::row_keyed(&mut cols[1], "Sigma Y", id, "sigma_y", VarType::Double, bindings, choices, |ui| { if value_box(ui, ("blur-y", id), &mut y) { f.sigma_y = Some(y); } });
    });
    crate::bindings::row_inline(ui, "Should Apply Blur", id, "apply_blur", VarType::Boolean, bindings, choices, |ui| { toggle(ui, &mut f.apply_blur); });
    switch_line(ui, "Backdrop", false, &mut f.backdrop);
    let backdrop = f.backdrop;
    if value_v != p.value() { *p.value_mut() = value_v; }
    if form_v != *p.form() { *p.form_mut() = form_v; }
    if backdrop {
        let (mut radius_v, mut fill_v) = (p.radius(), p.fill().clone());
        let (radius, fill) = (&mut radius_v, &mut fill_v);
        ui.columns(2, |cols| {
            crate::bindings::row_keyed(&mut cols[0], "Border Radius", id, "radius", VarType::Double, bindings, choices, |ui| { value_box(ui, ("blur-radius", id), radius); });
            crate::bindings::row_keyed(&mut cols[1], "Color", id, "fill", VarType::Color, bindings, choices, |ui| color_chip(ui, ("blur-fill", id), fill, theme, ColorRef::None));
        });
        if radius_v != p.radius() { *p.radius_mut() = radius_v; }
        if fill_v != *p.fill() { *p.fill_mut() = fill_v; }
    }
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
    let tint = Call::new("Container").inline(format!("color: {}", g.bound_color(p, "fill", p.fill()))).children(g.one_child_block(n, ind + 1));
    let filter = Call::new("BackdropFilter");
    let filter = match &enabled { Some(e) => filter.arg("enabled", e.clone()), None => filter };
    let filter = filter.arg("filter", blur).arg_call("child", tint);
    Call::new("ClipRRect").inline(format!("borderRadius: BorderRadius.circular({:.1})", g.number(p, "radius", p.radius()))).child_open(filter)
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
    let fill = cx.color(p.fill());
    let tint = compose::container(&mut cx.tree, compose::ContainerSpec { color: Some(fill), child: Some(child), ..Default::default() });
    let (sx, sy) = (p.value() as f64, p.form().sigma_y.map_or(p.value() as f64, |v| v as f64));
    let filter = compose::proxy(&mut cx.tree, Paint::Backdrop { sigma_x: sx, sigma_y: sy }, Some(tint), "BackdropFilter");
    compose::proxy(&mut cx.tree, Paint::Clip { radius: Some([p.radius() as f64; 4]), oval: false }, Some(filter), "ClipRRect")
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
        assert_eq!((&props["sigmaX"]["default"], &props["sigmaX"]["bindable"]), (&json!(4.0), &json!("value")));
        assert_eq!(props["sigmaY"]["default"], Value::Null);
        assert_eq!((&props["applyBlur"]["default"], &props["backdrop"]["default"]), (&json!(true), &json!(false)));
        assert_eq!(props["borderRadius"]["default"], json!(12.0));
        assert_eq!(props["fillColor"]["default"], json!("#3CFFFFFF"));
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
              child: Container(color: AppTheme.of(context).primary,
                child:
                  [
                    Text('Behind',
";
        assert!(code.contains(expected), "{code}");
        let stored = &p.pages[0].root.find(id).unwrap().props;
        assert_eq!((stored.value(), stored.form().sigma_y, stored.radius(), stored.fill()), (8.0, Some(2.0), 6.0, &ColorRef::theme("Primary")));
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
        assert!(code.contains("ImageFiltered(enabled: AppState().flag, imageFilter: ImageFilter.blur(sigmaX: (AppState().value).toDouble(), sigmaY: (AppState().value).toDouble()),"), "{code}");
    }
}
