//! AspectRatio in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): Flutter's AspectRatio around one child,
//! its ratio picked from the panel's presets or written as a value. With Blur and Transform, a single-child wrapper:
//! the child is written by `Gen::one_child_block` (`[child][0]`, or `const SizedBox()`).
//!
//! Fixed (PLAN_MIGRATION.md, bugs): the ratio from a variable (binding "aspect", which the export reads) shows on the
//! Value's ⚙ (the panel had no ⚙ there, so nothing showed or removed the variable).

use super::panel::{Editor, PanelCtx, Row};
use super::{from, spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node, VarType};
use egui::Ui;
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::AspectRatio,
    label: "AspectRatio",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "Sizes its one child to a width / height ratio (Flutter's AspectRatio): a preset of the panel (1:1, 16:9…) or a value.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
    icon: super::WidgetIcon::new("material", '\u{e0a3}'),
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
    // The original's panel for a new one: Ratio Custom, Value 1.0 (right/strips/aspectratio),
    // square on its canvas (WidgetsTest capture: 412 x 410).
    p.width_mode = SizeMode::Fill;
    *p.aspect_mut() = 1.0;
}

/// The panel's presets in the original's order (43-aspectratio/04), "Custom" being none of them.
const RATIOS: &[(&str, f32)] = &[("1:1", 1.0), ("4:3", 4.0 / 3.0), ("3:2", 1.5), ("16:9", 16.0 / 9.0), ("9:16", 9.0 / 16.0), ("3:4", 0.75), ("2:3", 2.0 / 3.0)];

static PROPS: [PropSpec; 2] = [
    PropSpec { name: "aspectRatio", label: "Value", ty: PropType::Number, optional: false, help: "the width divided by the height", binding: Some("aspect"), fields: &["aspect"],
        get: |p| json!(p.aspect()), set: |p, v| { *p.aspect_mut() = from("aspectRatio", v)?; Ok(()) }, ff: Some("aspectRatio.aspectRatioValue"), dart: Some("aspectRatio") },
    spec_prop!("ratioPreset", "Ratio", PropType::Text, SpecValue::Text, "ratio", None,
        "the panel's preset shown (1:1, 16:9, 9:16, 4:3, 3:4, 3:2, 2:3); null: Custom; it doesn't change aspectRatio, which the export writes"),
];

/// The Aspect Ratio section: Ratio [Custom…], then Value while Custom.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];

/// 43-aspectratio: « Aspect Ratio » › Ratio [Custom ⌄] (its searchable list), then Value ⚙ (half wide) while Custom.
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::ff_rows as ff;
    let id = ctx.id;
    let mut f = ff::Form::begin(ui);
    let preset = ctx.props.spec.get("ratio").cloned().unwrap_or_else(|| "Custom".into());
    let cap = f.line();
    ff::label(ui, f.x, cap, "Ratio", ff::MUTED);
    let mut names = vec!["Custom"];
    names.extend(RATIOS.iter().map(|(n, _)| *n));
    let at = names.iter().position(|n| *n == preset).unwrap_or(0);
    if let Some(i) = ff::dropdown(ui, egui::Id::new(("ar-ratio", id)), f.full(cap + 19.0), &names, at) {
        if i == 0 { ctx.props.spec.remove("ratio"); } else { ctx.props.spec.insert("ratio".into(), names[i].to_string()); *ctx.props.aspect_mut() = RATIOS[i - 1].1; }
    }
    if ctx.props.spec.get("ratio").is_none() {
        let cap = f.line();
        ff::label_var(ui, f.x, cap, "Value", Some(("aspect", VarType::Double)), id, ctx.bindings, ctx.choices);
        let cell = f.left(cap + 19.0);
        if !ff::bound_chip(ui, cell, "aspect", VarType::Double, ctx.bindings) {
            if let Some(t) = ff::number_field(ui, cell, egui::Id::new(("ar-value", id)), &ff::decimal(ctx.props.aspect() as f64), 0.0) {
                if let Ok(v) = t.parse::<f32>() { if v > 0.0 { *ctx.props.aspect_mut() = v; } }
            }
        }
    }
    f.finish(ui);
}

/// `AspectRatio(aspectRatio: …,` then its child, for a call written at `ind`.
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    Call::new("AspectRatio").inline(format!("aspectRatio: {:.3}", g.number(p, "aspect", p.aspect()))).children(g.one_child_block(n, ind))
}

/// `child:` then the first child, or `const SizedBox()` without one (`Gen::child_of`): the child of the single-child
/// wrappers (AspectRatio, Blur, Transform, MouseRegion, Tooltip, Draggable).
pub(super) fn one_child(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    match n.children.first() {
        Some(c) => cx.child(c),
        None => crate::layout::compose::sized_box(&mut cx.tree, None, None, None),
    }
}

/// `AspectRatio(aspectRatio: <3 decimals>, child: …)` (proxy_box.dart `RenderAspectRatio`).
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    let child = one_child(cx, n);
    // Written with three decimals.
    let ratio = (n.props.aspect() as f64 * 1000.0).round() / 1000.0;
    crate::layout::compose::aspect_ratio(&mut cx.tree, ratio, Some(child))
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::AspectRatio).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["aspectRatio"]["default"], &props["aspectRatio"]["bindable"]), (&json!(1.0), &json!("aspect")));
        assert_eq!(props["ratioPreset"]["default"], Value::Null);
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Ratio");
        let ratio = Node::new(Kind::AspectRatio);
        let id = ratio.id;
        p.pages[0].root.children.push(ratio);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "aspectRatio": 1.5, "ratioPreset": "3:2" })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("AspectRatio(aspectRatio: 1.500,\n") && code.contains("child:\n") && code.contains("const SizedBox(),\n"), "{code}");
        let stored = &p.pages[0].root.find(id).unwrap().props;
        assert_eq!((stored.aspect(), stored.spec.get("ratio").map(String::as_str)), (1.5, Some("3:2")));
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["aspectRatio"], &view["props"]["ratioPreset"]), (&json!(1.5), &json!("3:2")));
        assert!(!view["props"].as_object().unwrap().contains_key("spec") && !view["props"].as_object().unwrap().contains_key("aspect"), "{view}");
        set(&mut p, json!({ "ratioPreset": null })).unwrap();
        assert!(!p.pages[0].root.find(id).unwrap().props.spec.contains_key("ratio"));
        let e = set(&mut p, json!({ "aspectRatio": "wide" })).unwrap_err();
        assert!(e.contains("\"aspectRatio\" can't be \"wide\""), "{e}");
    }
}
