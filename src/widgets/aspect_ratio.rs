//! AspectRatio in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): Flutter's AspectRatio around one child,
//! its ratio picked from the panel's presets or written as a value. With Blur and Transform, a single-child wrapper:
//! the child is written by `Gen::one_child_block` (`[child][0]`, or `const SizedBox()`).
//!
//! Fixed (PLAN_MIGRATION.md, bugs): the ratio from a variable (binding "aspect", which the export reads) shows on the
//! Value's ⚙ (the panel had no ⚙ there, so nothing showed or removed the variable).

use super::panel::{Editor, PanelCtx, Row};
use super::{from, spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::app::MUTED;
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node, VarType};
use crate::right::{dropdown, value_box};
use egui::{vec2, RichText, Ui};
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::AspectRatio,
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
};

/// The panel's presets (right/strips/aspectratio), "Custom" being none of them.
const RATIOS: &[(&str, f32)] = &[("1:1", 1.0), ("16:9", 16.0 / 9.0), ("9:16", 9.0 / 16.0), ("4:3", 4.0 / 3.0), ("3:4", 0.75), ("3:2", 1.5), ("2:3", 2.0 / 3.0)];

static PROPS: [PropSpec; 2] = [
    PropSpec { name: "aspectRatio", label: "Value", ty: PropType::Number, optional: false, help: "the width divided by the height", binding: Some("aspect"), fields: &["aspect"],
        get: |p| json!(p.aspect()), set: |p, v| { *p.aspect_mut() = from("aspectRatio", v)?; Ok(()) } },
    spec_prop!("ratioPreset", "Ratio", PropType::Text, SpecValue::Text, "ratio", None,
        "the panel's preset shown (1:1, 16:9, 9:16, 4:3, 3:4, 3:2, 2:3); null: Custom; it doesn't change aspectRatio, which the export writes"),
];

/// The Aspect Ratio section: Ratio [Custom…], then Value while Custom.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];

/// right/strips/aspectratio: "Aspect Ratio" › Ratio [Custom…], Value.
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, choices) = (ctx.id, ctx.choices);
    let bindings = &mut *ctx.bindings;
    let p = &mut *ctx.props;
    let preset = p.spec.get("ratio").cloned().unwrap_or_else(|| "Custom".into());
    ui.label(RichText::new("Ratio").color(MUTED).size(12.5));
    dropdown(ui, &preset, |ui| {
        if ui.selectable_label(preset == "Custom", "Custom").clicked() { p.spec.remove("ratio"); ui.close(); }
        for (name, v) in RATIOS { if ui.selectable_label(preset == *name, *name).clicked() { p.spec.insert("ratio".into(), name.to_string()); *p.aspect_mut() = *v; ui.close(); } }
    });
    if preset == "Custom" {
        ui.allocate_ui(vec2(ui.available_width() / 2.0, 52.0), |ui| {
            crate::bindings::row_keyed(ui, "Value", id, "aspect", VarType::Double, bindings, choices, |ui| { value_box(ui, ("ar-value", id), p.aspect_mut()); });
        });
    }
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
