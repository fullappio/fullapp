//! Blur in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): its child blurred (ImageFiltered), or what is
//! behind it (BackdropFilter in rounded corners, under a tinted Container) with Backdrop, or left as it is without
//! Should Apply Blur. A single-child wrapper, as AspectRatio and Transform (`Gen::one_child_block`).
//!
//! Kept as they were (PLAN_MIGRATION.md, bugs): Sigma Y left unset follows Sigma X's number, not its variable; the
//! corners and the colour have no row in the panel, and no value has a ⚙ there. Without Should Apply Blur the child is
//! written as it is (it was `Builder(builder: (context) => child: …)`, which isn't Dart).

use super::panel::{Editor, PanelCtx, Row};
use super::{color_from, color_value, from, PropSpec, PropType, WidgetSpec};
use crate::app::MUTED;
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node};
use crate::right::{switch_line, value_box};
use egui::{RichText, Ui};
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Blur,
    description: "Blurs its one child (ImageFiltered), or with backdrop what is behind it (BackdropFilter, in rounded corners under a tinted Container); without applyBlur, the child as it is.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
};

static PROPS: [PropSpec; 6] = [
    PropSpec { name: "sigmaX", label: "Sigma X", ty: PropType::Number, optional: false, help: "ImageFilter.blur's horizontal sigma", binding: Some("value"), fields: &["value"],
        get: |p| json!(p.value), set: |p, v| { p.value = from("sigmaX", v)?; Ok(()) } },
    PropSpec { name: "sigmaY", label: "Sigma Y", ty: PropType::Number, optional: true, help: "the vertical sigma; null: sigmaX's number", binding: None, fields: &["form.sigma_y"],
        get: |p| json!(p.form.sigma_y), set: |p, v| { p.form.sigma_y = from("sigmaY", v)?; Ok(()) } },
    PropSpec { name: "applyBlur", label: "Should Apply Blur", ty: PropType::Bool, optional: false, help: "false: the child isn't blurred", binding: None, fields: &["form.apply_blur"],
        get: |p| json!(p.form.apply_blur), set: |p, v| { p.form.apply_blur = from("applyBlur", v)?; Ok(()) } },
    PropSpec { name: "backdrop", label: "Backdrop", ty: PropType::Bool, optional: false, help: "blur what is behind the widget (BackdropFilter) instead of its child", binding: None, fields: &["form.backdrop"],
        get: |p| json!(p.form.backdrop), set: |p, v| { p.form.backdrop = from("backdrop", v)?; Ok(()) } },
    PropSpec { name: "borderRadius", label: "Border Radius", ty: PropType::Number, optional: false, help: "the corners of the backdrop's ClipRRect; no row in the panel", binding: Some("radius"), fields: &["radius"],
        get: |p| json!(p.radius), set: |p, v| { p.radius = from("borderRadius", v)?; Ok(()) } },
    // Not `color`: the stored `color` (a text's colour) is another field, as for Container.
    PropSpec { name: "fillColor", label: "Color", ty: PropType::Color, optional: true, help: "the tint over the backdrop (its Container's color); no row in the panel", binding: Some("fill"), fields: &["fill"],
        get: |p| color_value(&p.fill), set: |p, v| { p.fill = color_from("fillColor", v)?; Ok(()) } },
];

/// The Blur Properties section (right/blur): Sigma X | Sigma Y, Should Apply Blur, Backdrop.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];

fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let id = ctx.id;
    let p = &mut *ctx.props;
    let f = &mut p.form;
    ui.columns(2, |cols| {
        cols[0].label(RichText::new("Sigma X").color(MUTED).size(12.5));
        value_box(&mut cols[0], ("blur-x", id), &mut p.value);
        let mut y = f.sigma_y.unwrap_or(p.value);
        cols[1].label(RichText::new("Sigma Y").color(MUTED).size(12.5));
        if value_box(&mut cols[1], ("blur-y", id), &mut y) { f.sigma_y = Some(y); }
    });
    switch_line(ui, "Should Apply Blur", false, &mut f.apply_blur);
    switch_line(ui, "Backdrop", false, &mut f.backdrop);
}

/// For a call written at `ind`: the child as it is without Should Apply Blur (`[`, the child, `][0],`);
/// `ImageFiltered(imageFilter: ImageFilter.blur(…),` and the child without Backdrop; else `ClipRRect(borderRadius: …,
/// child: BackdropFilter(`, its filter and `child: Container(color: …,` around the child, then `)),`.
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    if !p.form.apply_blur {
        // The child as it is, as one expression: `[child][0],` (`const SizedBox()` without one).
        let child = g.block(ind + 1, |g, at| match n.children.first() {
            Some(c) => g.node(c, at),
            None => g.line(at, "const SizedBox(),"),
        });
        return Call::picked(child, "0".into());
    }
    let blur = format!("ImageFilter.blur(sigmaX: {:.1}, sigmaY: {:.1})", g.number(p, "value", p.value), p.form.sigma_y.unwrap_or(p.value));
    if !p.form.backdrop {
        // Should Apply Blur without Backdrop: the child itself is blurred.
        return Call::new("ImageFiltered").inline(format!("imageFilter: {blur}")).children(g.one_child_block(n, ind));
    }
    let tint = Call::new("Container").inline(format!("color: {}", g.bound_color(p, "fill", &p.fill))).children(g.one_child_block(n, ind + 1));
    let filter = Call::new("BackdropFilter").arg("filter", blur).arg_call("child", tint);
    Call::new("ClipRRect").inline(format!("borderRadius: BorderRadius.circular({:.1})", g.number(p, "radius", p.radius))).child_open(filter)
}

#[cfg(test)]
mod tests {
    use crate::model::{ColorRef, Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(Kind::Blur).unwrap();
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
        text.props.text = "Behind".into();
        blur.children.push(text);
        let id = blur.id;
        p.pages[0].root.children.push(blur);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "sigmaX": 8, "sigmaY": 2, "backdrop": true, "borderRadius": 6, "fillColor": "Primary" })).unwrap();
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        let expected = "            ClipRRect(borderRadius: BorderRadius.circular(6.0), child: BackdropFilter(
              filter: ImageFilter.blur(sigmaX: 8.0, sigmaY: 2.0),
              child: Container(color: FlutterFlowTheme.of(context).primary,
                child:
                  [
                    Text('Behind',
";
        assert!(code.contains(expected), "{code}");
        let stored = &p.pages[0].root.find(id).unwrap().props;
        assert_eq!((stored.value, stored.form.sigma_y, stored.radius, &stored.fill), (8.0, Some(2.0), 6.0, &ColorRef::theme("Primary")));
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["sigmaX"], &view["props"]["sigmaY"], &view["props"]["backdrop"]), (&json!(8.0), &json!(2.0), &json!(true)));
        assert!(!view["props"].as_object().unwrap().contains_key("form") && !view["props"].as_object().unwrap().contains_key("value"), "{view}");
        set(&mut p, json!({ "backdrop": false, "sigmaY": null })).unwrap();
        assert!(crate::codegen::page_file(&p, &p.pages[0]).text.contains("ImageFiltered(imageFilter: ImageFilter.blur(sigmaX: 8.0, sigmaY: 8.0),\n"));
        let e = set(&mut p, json!({ "applyBlur": "no" })).unwrap_err();
        assert!(e.contains("\"applyBlur\" can't be \"no\""), "{e}");
    }
}
