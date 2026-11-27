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
use crate::widget_specs::{h, r, F, R};
use egui::Ui;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Transform,
    label: "Transform",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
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
    icon: super::WidgetIcon::new("material", '\u{e678}'),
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
    *p.value_mut() = 1.0;
    *p.max_mut() = 0.0;
}

const ORIGINS: &[&str] = &["Center", "Top Left", "Top Center", "Top Right", "Center Left", "Center Right", "Bottom Left", "Bottom Center", "Bottom Right"];

/// Its rows (the values' defaults; the panel is `rows`, 46-transform).
pub(crate) static ROWS: &[R] = &[
    r("Transform Type", "type", F::Choice(&["Scale", "Skew", "Rotate", "Translate"], "Rotate")),
    r("Rotate (degree)", "rotate", F::Num(0.0)).when("type=Rotate"),
    r("Scale", "scale", F::Num(1.0)).when("type=Scale"),
    h("Translate X", "dx", F::Num(0.0)).when("type=Translate"), h("Translate Y", "dy", F::Num(0.0)).when("type=Translate"),
    h("Skew X (degree)", "skew_x", F::Num(0.0)).when("type=Skew"), h("Skew Y (degree)", "skew_y", F::Num(0.0)).when("type=Skew"),
    // right/strips/transform: the origin as an alignment.
    r("Transform Origin and Alignment", "origin", F::Choice(ORIGINS, "Center")),
    r("Implicit Animation", "animate", F::Switch(false)),
    r("Animation Curve", "curve", F::Choice(CURVE_NAMES, "Ease In Out")),
    r("Duration (ms)", "duration", F::Num(300.0)),
];

/// Animation Curve's list (the curves without « Unset »).
const CURVE_NAMES: &[&str] = &["Linear", "Ease", "Ease In", "Ease Out", "Ease In Out", "Fast Out Slow In", "Bounce In", "Bounce Out", "Elastic In", "Elastic Out"];

/// Transform Type as the agent writes it (label, name).
const TYPES: &[(&str, &str)] = &[("Scale", "scale"), ("Skew", "skew"), ("Rotate", "rotate"), ("Translate", "translate")];
/// Transform Origin and Alignment (label, Flutter's Alignment).
const ALIGNMENTS: &[(&str, &str)] = &[("Center", "center"), ("Top Left", "topLeft"), ("Top Center", "topCenter"), ("Top Right", "topRight"), ("Center Left", "centerLeft"),
    ("Center Right", "centerRight"), ("Bottom Left", "bottomLeft"), ("Bottom Center", "bottomCenter"), ("Bottom Right", "bottomRight")];

static PROPS: [PropSpec; 7] = [
    spec_prop!("transformType", "Transform Type", PropType::Choice(&["scale", "skew", "rotate", "translate"]), SpecValue::Choice(TYPES), "type", None,
        "Transform.scale, a skew (Matrix4.skew), Transform.rotate or Transform.translate; null: rotate (or scale, for an old project whose stored `value` isn't 1 or 0)"),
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

/// Transform Properties (46-transform, no ⌄): Transform Type (Scale, Skew, Rotate, Translate), its values (Rotate
/// (degree) ⚙ as a slider and its field…), « Transform Origin and Alignment › » (Origin Alignment: X ⚙ | Y ⚙ and the
/// grid, Origin Horizontal | Vertical Offset ⚙ as sliders), « Implicit Animation » and its switch (Animation Curve,
/// Duration (ms) ⚙ once on).
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(rows))];

fn rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::ff_rows as ff;
    use crate::model::VarType;
    use crate::widget_specs as ws;
    use egui::Id;
    let (id, k) = (ctx.id, ctx.kind);
    let mut f = ff::Form::begin(ui);
    let cap = f.line();
    ff::label(ui, f.x, cap, "Transform Type", ff::MUTED);
    let kind = kind_of(ctx.props);
    let types = ["Scale", "Skew", "Rotate", "Translate"];
    let at = types.iter().position(|t| *t == kind).unwrap_or(2);
    if let Some(i) = ff::dropdown(ui, Id::new(("transform-type", id)), f.full(cap + 19.0), &types, at) { ctx.props.spec.insert("type".into(), types[i].into()); }
    let num = |p: &crate::model::WidgetProps, key: &str| ws::opt(p, k, key).map(|v| v as f64);
    let set = |p: &mut crate::model::WidgetProps, key: &str, v: Option<f64>| { match v { Some(v) => { p.spec.insert(key.into(), ff::decimal(v)); } None => { p.spec.insert(key.into(), String::new()); } } };
    match kind_of(ctx.props).as_str() {
        "Scale" => {
            let v = if ctx.props.spec.contains_key("scale") || ctx.props.value() == 0.0 { num(ctx.props, "scale") } else { Some(ctx.props.value() as f64) };
            if let Some(v) = ff::slider_row(ui, &mut f, id, "scale", "Scale", Some(("scale", VarType::Double)), v, 0.0..=5.0, ctx.bindings, ctx.choices) { set(ctx.props, "scale", v); }
        }
        "Skew" => for (key, label) in [("skew_x", "Skew X (degree)"), ("skew_y", "Skew Y (degree)")] {
            if let Some(v) = ff::slider_row(ui, &mut f, id, key, label, None, num(ctx.props, key), -90.0..=90.0, ctx.bindings, ctx.choices) { set(ctx.props, key, v); }
        },
        "Translate" => {
            let cap = f.line();
            for (c, (key, label)) in [("dx", "Translate X"), ("dy", "Translate Y")].into_iter().enumerate() {
                let x = if c == 0 { f.x } else { f.right_x() };
                ff::label_var(ui, x, cap, label, Some((key, VarType::Double)), id, ctx.bindings, ctx.choices);
                let cell = if c == 0 { f.left(cap + 19.0) } else { f.right(cap + 19.0) };
                if ff::bound_chip(ui, cell, key, VarType::Double, ctx.bindings) { continue; }
                if let Some(t) = ff::number_field(ui, cell, Id::new(("transform-offset", id, key)), &ff::decimal(ws::num(ctx.props, k, key) as f64), 0.0) { ctx.props.spec.insert(key.into(), t); }
            }
        }
        _ => {
            if let Some(v) = ff::slider_row(ui, &mut f, id, "rotate", "Rotate (degree)", Some(("rotate", VarType::Double)), num(ctx.props, "rotate"), 0.0..=360.0, ctx.bindings, ctx.choices) {
                set(ctx.props, "rotate", v);
            }
        }
    }
    // Transform Origin and Alignment: folded until opened (46-transform/03, 05).
    let fold = Id::new(("transform-origin-open", id));
    let mut open = ui.data(|d| d.get_temp::<bool>(fold)).unwrap_or(false);
    let cap = f.custom(19.0, 21.0, 10.0);
    let row = egui::Rect::from_min_max(egui::pos2(f.x, cap - 6.0), egui::pos2(f.x + f.w, cap + 16.0));
    let response = ui.interact(row, fold.with("click"), egui::Sense::click());
    if response.clicked() { open = !open; ui.data_mut(|d| d.insert_temp(fold, open)); }
    ui.painter().text(egui::pos2(f.x, cap - 3.0), egui::Align2::LEFT_TOP, "Transform Origin and Alignment", egui::FontId::new(crate::right::SECTION_TITLE, crate::render::bold_family()), ff::TEXT);
    let chevron = if open { crate::setup_kit::icon::CHEVRON_DOWN } else { crate::setup_kit::icon::CHEVRON_RIGHT };
    ui.painter().text(egui::pos2(f.x + f.w - 8.0, cap + 5.0), egui::Align2::CENTER_CENTER, chevron.to_string(), egui::FontId::new(15.0, egui::FontFamily::Name("lucide-light".into())), if response.hovered() { ff::TEXT } else { ff::MUTED });
    if open {
        let cap = f.custom(8.0, 15.0, 10.0);
        ff::label(ui, f.x, cap, "Origin Alignment", ff::MUTED);
        let area = egui::Rect::from_min_size(egui::pos2(f.x, f.end), egui::vec2(f.w, 122.0));
        let mut value = origin_alignment(ctx.props);
        let before = value;
        crate::common_props::alignment_area(ui, Id::new(("transform-origin", id)), area, &mut value);
        if value != before {
            match value {
                Some((x, y)) => { ctx.props.spec.insert("origin_x".into(), ff::decimal(x as f64)); ctx.props.spec.insert("origin_y".into(), ff::decimal(y as f64)); }
                None => { ctx.props.spec.remove("origin_x"); ctx.props.spec.remove("origin_y"); }
            }
            ctx.props.spec.remove("origin");
        }
        f.space(122.0);
        for (key, label) in [("origin_dx", "Origin Horizontal Offset"), ("origin_dy", "Origin Vertical Offset")] {
            if let Some(v) = ff::slider_row(ui, &mut f, id, key, label, Some((key, VarType::Double)), num(ctx.props, key), -100.0..=100.0, ctx.bindings, ctx.choices) {
                match v { Some(v) => { ctx.props.spec.insert(key.into(), ff::decimal(v)); } None => { ctx.props.spec.remove(key); } }
            }
        }
        // The knob in the middle while unset (0 of -100 … 100).
    }
    // Implicit Animation and its switch; on: Animation Curve, Duration (ms) ⚙.
    let cap = f.custom(21.0, 17.0, 13.0);
    ui.painter().text(egui::pos2(f.x, cap - 3.0), egui::Align2::LEFT_TOP, "Implicit Animation", egui::FontId::new(crate::right::SECTION_TITLE, crate::render::bold_family()), ff::TEXT);
    let mut on = ws::on(ctx.props, k, "animate");
    if ff::switch(ui, Id::new(("transform-animate", id)), f.x + f.w, cap + 4.5, &mut on).changed() { ctx.props.spec.insert("animate".into(), on.to_string()); }
    if on {
        let cap = f.line();
        ff::label(ui, f.x, cap, "Animation Curve", ff::MUTED);
        let current = ws::text(ctx.props, k, "curve");
        let at = CURVE_NAMES.iter().position(|c| *c == current).unwrap_or(4);
        if let Some(i) = ff::dropdown(ui, Id::new(("transform-curve", id)), f.full(cap + 19.0), CURVE_NAMES, at) { ctx.props.spec.insert("curve".into(), CURVE_NAMES[i].into()); }
        if let Some(v) = ff::slider_row(ui, &mut f, id, "duration", "Duration (ms)", Some(("duration", VarType::Integer)), num(ctx.props, "duration"), 0.0..=5000.0, ctx.bindings, ctx.choices) {
            match v { Some(v) => { ctx.props.spec.insert("duration".into(), ff::decimal(v)); } None => { ctx.props.spec.remove("duration"); } }
        }
    }
    f.finish(ui);
}

/// The Transform Type: Scale for an old project's stored scale while unset.
fn kind_of(p: &crate::model::WidgetProps) -> String {
    if !p.spec.contains_key("type") && p.value() != 1.0 && p.value() != 0.0 { "Scale".to_string() } else { crate::widget_specs::text(p, Kind::Transform, "type") }
}

/// The origin's alignment: X | Y (spec "origin_x" / "origin_y"), else an older project's named one (spec "origin").
fn origin_alignment(p: &crate::model::WidgetProps) -> Option<(f32, f32)> {
    let read = |key: &str| p.spec.get(key).and_then(|v| v.trim().parse::<f32>().ok());
    if let (Some(x), Some(y)) = (read("origin_x"), read("origin_y")) { return Some((x, y)); }
    let name = ALIGNMENTS.iter().find(|(label, _)| *label == crate::widget_specs::text(p, Kind::Transform, "origin")).map_or("center", |(_, name)| *name);
    if name == "center" { return None; }
    let x = if name.ends_with("Left") { -1.0 } else if name.ends_with("Right") { 1.0 } else { 0.0 };
    let y = if name.starts_with("top") { -1.0 } else if name.starts_with("bottom") { 1.0 } else { 0.0 };
    Some((x, y))
}

/// The transform's call (its first line) and its child, for a call written at `ind`.
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let kind = kind_of(p);
    let animate = ws::on(p, k, "animate");
    // Duration (ms) and Animation Curve of an implicit animation (the curve written once chosen).
    let duration = format!("duration: const Duration(milliseconds: {})", ws::opt(p, k, "duration").map_or(300, |d| d.round() as i64));
    let duration = match p.spec.get("curve") { Some(c) if !c.is_empty() => format!("{duration}, curve: Curves.{}", crate::actions::curve_name(c)), _ => duration };
    let c = match kind.as_str() {
        "Scale" => {
            let scale = g.number(p, "scale", if p.spec.contains_key("scale") || p.value() == 0.0 { ws::num(p, k, "scale") } else { p.value() });
            if animate {
                Call::new("AnimatedScale").inline(format!("scale: {scale:.2}")).inline(duration.clone())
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
        "Skew" => {
            // Matrix4.skew's angles in radians.
            let (x, y) = (ws::num(p, k, "skew_x").to_radians(), ws::num(p, k, "skew_y").to_radians());
            Call::new("Transform").inline(format!("transform: Matrix4.skew({x:.5}, {y:.5})"))
        }
        _ => {
            let deg = ws::num(p, k, "rotate");
            // Rotate (degree) from a variable (its ⚙): turned into turns / radians in Dart.
            let bound = crate::bindings::dart_value(g.project, p, "rotate").map(|v| format!("({v}).toDouble()"));
            if animate {
                let turns = bound.as_ref().map_or_else(|| format!("{:.4}", deg / 360.0), |v| format!("{v} / 360"));
                Call::new("AnimatedRotation").inline(format!("turns: {turns}")).inline(duration.clone())
            } else {
                let angle = bound.as_ref().map_or_else(|| format!("{:.5}", deg.to_radians()), |v| format!("{v} * 3.141592653589793 / 180"));
                Call::new("Transform.rotate").inline(format!("angle: {angle}"))
            }
        }
    };
    // Transform Origin and Alignment, not for a translation: a named alignment (an older project's), or X | Y; the
    // origin's offset for a Transform (the implicit animations have none).
    let named = ALIGNMENTS.iter().find(|(label, _)| *label == ws::text(p, k, "origin")).map_or("center", |(_, name)| *name);
    let c = if kind == "Translate" { c }
        else if let (Some(x), Some(y)) = (p.spec.get("origin_x").and_then(|v| v.parse::<f32>().ok()), p.spec.get("origin_y").and_then(|v| v.parse::<f32>().ok())) {
            c.inline(format!("alignment: Alignment({}, {})", crate::shaders::dart_double(x as f64), crate::shaders::dart_double(y as f64)))
        } else if named != "center" { c.inline(format!("alignment: Alignment.{named}")) } else { c };
    let (dx, dy) = (ws::opt(p, k, "origin_dx"), ws::opt(p, k, "origin_dy"));
    let c = if kind != "Translate" && !animate && (dx.is_some() || dy.is_some()) {
        c.inline(format!("origin: Offset({}, {})", crate::shaders::dart_double(dx.unwrap_or(0.0) as f64), crate::shaders::dart_double(dy.unwrap_or(0.0) as f64)))
    } else { c };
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
    let kind = kind_of(p);
    let alignment = || {
        let (x, y) = origin_alignment(p).unwrap_or((0.0, 0.0));
        Some(Alignment::new(x as f64, y as f64))
    };
    let (matrix, alignment) = match kind.as_str() {
        "Scale" => {
            let s = if p.spec.contains_key("scale") || p.value() == 0.0 { ws::num(p, k, "scale") } else { p.value() } as f64;
            ([s, 0.0, 0.0, s, 0.0, 0.0], alignment())
        }
        "Translate" => ([1.0, 0.0, 0.0, 1.0, ws::num(p, k, "dx") as f64, ws::num(p, k, "dy") as f64], None),
        // Matrix4.skew(alpha, beta): x' = x + tan(alpha)·y, y' = tan(beta)·x + y.
        "Skew" => {
            let (a, b) = ((ws::num(p, k, "skew_x") as f64).to_radians().tan(), (ws::num(p, k, "skew_y") as f64).to_radians().tan());
            ([1.0, b, a, 1.0, 0.0, 0.0], alignment())
        }
        _ => {
            let a = ((ws::num(p, k, "rotate") as f64).to_radians() * 1e5).round() / 1e5;
            ([a.cos(), a.sin(), -a.sin(), a.cos(), 0.0, 0.0], alignment())
        }
    };
    let name = match (kind.as_str(), ws::on(p, k, "animate")) {
        ("Scale", true) => "AnimatedScale",
        ("Scale", false) => "Transform.scale",
        ("Translate", _) => "Transform.translate",
        ("Skew", _) => "Transform",
        (_, true) => "AnimatedRotation",
        _ => "Transform.rotate",
    };
    // The origin's offset (Transform Origin and Alignment), as `code()` writes it.
    let origin = if kind != "Translate" && !ws::on(p, k, "animate") {
        Offset::new(ws::opt(p, k, "origin_dx").unwrap_or(0.0) as f64, ws::opt(p, k, "origin_dy").unwrap_or(0.0) as f64)
    } else { Offset::ZERO };
    let b = crate::layout::compose::transform(&mut cx.tree, Transform { matrix, origin, alignment, perspective: [0.0; 2] }, Some(child));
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
        assert_eq!(props["transformType"]["choices"], json!(["scale", "skew", "rotate", "translate"]));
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
        let e = set(&mut p, json!({ "transformType": "shear" })).unwrap_err();
        assert!(e.contains("\"transformType\" is one of scale, skew, rotate, translate"), "{e}");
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
        assert!(code.contains("Transform.rotate(angle: (value).toDouble() * 3.141592653589793 / 180,\n"), "{code}");
        assert!(code.contains("AnimatedRotation(turns: (value).toDouble() / 360, duration: const Duration(milliseconds: 300),\n"), "{code}");
        assert!(code.contains("Transform.scale(scale: (value).toDouble(),\n"), "{code}");
        assert!(code.contains("AnimatedScale(scale: (value).toDouble(), duration: const Duration(milliseconds: 300),\n"), "{code}");
    }
}
