//! Transform in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): its one child rotated, scaled or moved
//! (Transform.rotate / scale / translate), the first two implicitly animated if asked (AnimatedRotation /
//! AnimatedScale), around an origin. A single-child wrapper, as AspectRatio and Blur (`Gen::one_child_block`). Its rows
//! are spec rows (`ROWS`).
//!
//! An old project's Scale slider (the stored `value`, kept as a stored field) still counts: while Transform Type isn't
//! set, a value other than 1 and 0 makes it a Scale of that value; while Scale isn't set, it is the scale.
//!
//! Fixed (PLAN_MIGRATION.md, bugs): the ⚙ of Rotate and Scale are exported (they were shown and saved only). Translate
//! X / Y from variables are written in an `Offset(…)` without `const` (it was `const Offset(…)`, which isn't Dart).

use super::panel::{Editor, PanelCtx, Row};
use super::{spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node};
use crate::right::spec_ui;
use crate::widget_specs::{h, r, F, R};
use egui::Ui;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Transform,
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: ROWS,
    title: Some("Transform Properties"),
    packages: &[],
    stored: &[],
    description: "Rotates (degrees), scales or moves its one child (Transform.rotate / scale / translate), around an origin; rotate and scale can animate their changes (AnimatedRotation / AnimatedScale).",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
};

const ORIGINS: &[&str] = &["Center", "Top Left", "Top Center", "Top Right", "Center Left", "Center Right", "Bottom Left", "Bottom Center", "Bottom Right"];

/// Its rows (right/strips/transform), drawn by right::spec_ui.
pub(crate) static ROWS: &[R] = &[
    r("Transform Type", "type", F::Choice(&["Rotate", "Scale", "Translate"], "Rotate")),
    r("Rotate (degree)", "rotate", F::Num(0.0)).when("type=Rotate"),
    r("Scale", "scale", F::Num(1.0)).when("type=Scale"),
    h("Translate X", "dx", F::Num(0.0)).when("type=Translate"), h("Translate Y", "dy", F::Num(0.0)).when("type=Translate"),
    // right/strips/transform: the origin as an alignment.
    r("Transform Origin and Alignment", "origin", F::Choice(ORIGINS, "Center")),
    r("Implicit Animation", "animate", F::Switch(false)),
];

/// Transform Type as the agent writes it (label, name).
const TYPES: &[(&str, &str)] = &[("Rotate", "rotate"), ("Scale", "scale"), ("Translate", "translate")];
/// Transform Origin and Alignment (label, Flutter's Alignment).
const ALIGNMENTS: &[(&str, &str)] = &[("Center", "center"), ("Top Left", "topLeft"), ("Top Center", "topCenter"), ("Top Right", "topRight"), ("Center Left", "centerLeft"),
    ("Center Right", "centerRight"), ("Bottom Left", "bottomLeft"), ("Bottom Center", "bottomCenter"), ("Bottom Right", "bottomRight")];

static PROPS: [PropSpec; 7] = [
    spec_prop!("transformType", "Transform Type", PropType::Choice(&["rotate", "scale", "translate"]), SpecValue::Choice(TYPES), "type", None,
        "Transform.rotate, Transform.scale or Transform.translate; null: rotate (or scale, for an old project whose stored `value` isn't 1 or 0)"),
    spec_prop!("angleDegrees", "Rotate (degree)", PropType::Number, SpecValue::Number, "rotate", Some("rotate"),
        "with rotate: the angle in degrees (Transform.rotate's angle in radians, AnimatedRotation's turns); null: 0"),
    spec_prop!("scale", "Scale", PropType::Number, SpecValue::Number, "scale", Some("scale"),
        "with scale; null: 1 (or an old project's stored `value`)"),
    spec_prop!("dx", "Translate X", PropType::Number, SpecValue::Number, "dx", Some("dx"), "with translate: the horizontal offset; null: 0"),
    spec_prop!("dy", "Translate Y", PropType::Number, SpecValue::Number, "dy", Some("dy"), "with translate: the vertical offset; null: 0"),
    spec_prop!("alignment", "Transform Origin and Alignment", PropType::Choice(&["center", "topLeft", "topCenter", "topRight", "centerLeft", "centerRight", "bottomLeft", "bottomCenter", "bottomRight"]),
        SpecValue::Choice(ALIGNMENTS), "origin", None, "the origin of a rotation or a scale (Alignment); null: center"),
    spec_prop!("implicitAnimation", "Implicit Animation", PropType::Bool, SpecValue::Bool, "animate", None,
        "animate changes of a rotation or a scale (AnimatedRotation / AnimatedScale, 300 ms); null: false"),
];

/// The Transform Properties section: its rows.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(rows))];

fn rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    spec_ui(ui, ctx.kind, ctx.id, ctx.props, ctx.theme, ctx.bindings, ctx.choices, ctx.custom_icons, ctx.spacing_tokens, 0..usize::MAX);
}

/// The transform's call (its first line) and its child, for a call written at `ind`.
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let kind = if !p.spec.contains_key("type") && p.value() != 1.0 && p.value() != 0.0 { "Scale".to_string() } else { ws::text(p, k, "type") };
    let animate = ws::on(p, k, "animate");
    let c = match kind.as_str() {
        "Scale" => {
            let scale = g.number(p, "scale", if p.spec.contains_key("scale") || p.value() == 0.0 { ws::num(p, k, "scale") } else { p.value() });
            if animate {
                Call::new("AnimatedScale").inline(format!("scale: {scale:.2}")).inline("duration: const Duration(milliseconds: 300)")
            } else {
                Call::new("Transform.scale").inline(format!("scale: {scale:.2}"))
            }
        }
        "Translate" => {
            let (dx, dy) = (g.number(p, "dx", ws::num(p, k, "dx")), g.number(p, "dy", ws::num(p, k, "dy")));
            // A variable isn't a constant: `const` only while both are written values.
            let constant = if p.bindings.contains_key("dx") || p.bindings.contains_key("dy") { "" } else { "const " };
            Call::new("Transform.translate").inline(format!("offset: {constant}Offset({dx:.1}, {dy:.1})"))
        }
        _ => {
            let deg = ws::num(p, k, "rotate");
            // Rotate (degree) from a variable (its ⚙): turned into turns / radians in Dart.
            let bound = crate::bindings::dart_value(g.project, p, "rotate").map(|v| format!("({v}).toDouble()"));
            if animate {
                let turns = bound.as_ref().map_or_else(|| format!("{:.4}", deg / 360.0), |v| format!("{v} / 360"));
                Call::new("AnimatedRotation").inline(format!("turns: {turns}")).inline("duration: const Duration(milliseconds: 300)")
            } else {
                let angle = bound.as_ref().map_or_else(|| format!("{:.5}", deg.to_radians()), |v| format!("{v} * 3.141592653589793 / 180"));
                Call::new("Transform.rotate").inline(format!("angle: {angle}"))
            }
        }
    };
    // Transform Origin and Alignment (right/strips/transform), not for a translation.
    let origin = ALIGNMENTS.iter().find(|(label, _)| *label == ws::text(p, k, "origin")).map_or("center", |(_, name)| *name);
    let c = if origin == "center" || kind == "Translate" { c } else { c.inline(format!("alignment: Alignment.{origin}")) };
    c.children(g.one_child_block(n, ind))
}

/// `Transform.scale` / `.rotate` / `.translate`, `AnimatedScale`, `AnimatedRotation` around the child: a transform
/// never changes layout (proxy_box.dart `RenderTransform`, the child's size); the child's rectangle is mapped
/// through it (`BoxTree::global_rect`, as `getRect` measures it). `AnimatedScale` / `AnimatedRotation` at rest have
/// their target value. Drawing the transformed child is the paint step's (conception § 3.13: not played yet).
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::geom::{Alignment, Offset};
    use crate::layout::tree::Transform;
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let child = super::aspect_ratio::one_child(cx, n);
    // As `code()` picks the kind and its values (the angle in radians written with five decimals).
    let kind = if !p.spec.contains_key("type") && p.value() != 1.0 && p.value() != 0.0 { "Scale".to_string() } else { ws::text(p, k, "type") };
    let alignment = || {
        let name = ALIGNMENTS.iter().find(|(label, _)| *label == ws::text(p, k, "origin")).map_or("center", |(_, name)| *name);
        let x = if name.ends_with("Left") { -1.0 } else if name.ends_with("Right") { 1.0 } else { 0.0 };
        let y = if name.starts_with("top") { -1.0 } else if name.starts_with("bottom") { 1.0 } else { 0.0 };
        Some(Alignment::new(x, y))
    };
    let (matrix, alignment) = match kind.as_str() {
        "Scale" => {
            let s = if p.spec.contains_key("scale") || p.value() == 0.0 { ws::num(p, k, "scale") } else { p.value() } as f64;
            ([s, 0.0, 0.0, s, 0.0, 0.0], alignment())
        }
        "Translate" => ([1.0, 0.0, 0.0, 1.0, ws::num(p, k, "dx") as f64, ws::num(p, k, "dy") as f64], None),
        _ => {
            let a = ((ws::num(p, k, "rotate") as f64).to_radians() * 1e5).round() / 1e5;
            ([a.cos(), a.sin(), -a.sin(), a.cos(), 0.0, 0.0], alignment())
        }
    };
    let name = match (kind.as_str(), ws::on(p, k, "animate")) {
        ("Scale", true) => "AnimatedScale",
        ("Scale", false) => "Transform.scale",
        ("Translate", _) => "Transform.translate",
        (_, true) => "AnimatedRotation",
        _ => "Transform.rotate",
    };
    let b = crate::layout::compose::transform(&mut cx.tree, Transform { matrix, origin: Offset::ZERO, alignment, perspective: [0.0; 2] }, Some(child));
    cx.tree.node_mut(b).origin.flutter = name;
    b
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::Transform).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["transformType"]["choices"], json!(["rotate", "scale", "translate"]));
        assert_eq!((&props["dx"]["default"], &props["dx"]["bindable"]), (&Value::Null, &json!("dx")));
        assert_eq!(props["alignment"]["default"], Value::Null);
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Transform");
        let transform = Node::new(Kind::Transform);
        let id = transform.id;
        p.pages[0].root.children.push(transform);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "transformType": "scale", "scale": 1.5, "alignment": "bottomRight", "implicitAnimation": true })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("AnimatedScale(scale: 1.50, duration: const Duration(milliseconds: 300), alignment: Alignment.bottomRight,\n"), "{code}");
        let spec = &p.pages[0].root.find(id).unwrap().props.spec;
        assert_eq!((spec.get("type").map(String::as_str), spec.get("origin").map(String::as_str)), (Some("Scale"), Some("Bottom Right")));
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["transformType"], &view["props"]["scale"], &view["props"]["alignment"]), (&json!("scale"), &json!(1.5), &json!("bottomRight")));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "transformType": "Rotate", "angleDegrees": 90, "implicitAnimation": null, "alignment": null })).unwrap();
        assert!(crate::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("Transform.rotate(angle: 1.57080,\n"));
        set(&mut p, json!({ "transformType": "translate", "dx": 12, "dy": -4 })).unwrap();
        assert!(crate::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("Transform.translate(offset: const Offset(12.0, -4.0),\n"));
        let e = set(&mut p, json!({ "transformType": "skew" })).unwrap_err();
        assert!(e.contains("\"transformType\" is one of rotate, scale, translate"), "{e}");
    }

    /// The ⚙ of Rotate (degree) and Scale are exported: the angle in radians / turns, the scale as a double.
    #[test]
    fn rotate_and_scale_from_variables_are_exported() {
        let mut p = Project::blank("Transform");
        p.app_state.push(crate::model::Variable::new("value", crate::model::VarType::Double, "45"));
        let transform = |ty: &str, key: &str, animate: bool| {
            let mut n = Node::new(Kind::Transform);
            n.props.spec.insert("type".into(), ty.into());
            if animate { n.props.spec.insert("animate".into(), "true".into()); }
            n.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": "value", "ty": "Double" })).unwrap());
            n
        };
        p.pages[0].root.children = vec![transform("Rotate", "rotate", false), transform("Rotate", "rotate", true), transform("Scale", "scale", false), transform("Scale", "scale", true)];
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Transform.rotate(angle: (AppState().value).toDouble() * 3.141592653589793 / 180,\n"), "{code}");
        assert!(code.contains("AnimatedRotation(turns: (AppState().value).toDouble() / 360, duration: const Duration(milliseconds: 300),\n"), "{code}");
        assert!(code.contains("Transform.scale(scale: (AppState().value).toDouble(),\n"), "{code}");
        assert!(code.contains("AnimatedScale(scale: (AppState().value).toDouble(), duration: const Duration(milliseconds: 300),\n"), "{code}");
    }
}
