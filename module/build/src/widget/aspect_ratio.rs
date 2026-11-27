use crate::export::codegen::Gen;
use crate::core::dart::Call;
use crate::core::model::{Kind, Node};
use serde_json::json;
use super::{PropSpec, PropType, SpecValue, WidgetSpec, from, spec_prop};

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
    icon: super::WidgetIcon::new("material", '\u{e0a3}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    p.width_mode = SizeMode::Fill;
    *p.aspect_mut() = 1.0;
}

pub(crate) const RATIOS: &[(&str, f32)] = &[("1:1", 1.0), ("4:3", 4.0 / 3.0), ("3:2", 1.5), ("16:9", 16.0 / 9.0), ("9:16", 9.0 / 16.0), ("3:4", 0.75), ("2:3", 2.0 / 3.0)];

static PROPS: [PropSpec; 2] = [
    PropSpec { name: "aspectRatio", label: "Value", ty: PropType::Number, optional: false, help: "the width divided by the height", binding: Some("aspect"), fields: &["aspect"],
        get: |p| json!(p.aspect()), set: |p, v| { *p.aspect_mut() = from("aspectRatio", v)?; Ok(()) }, ff: Some("aspectRatio.aspectRatioValue"), dart: Some("aspectRatio") },
    spec_prop!("ratioPreset", "Ratio", PropType::Text, SpecValue::Text, "ratio", None,
        "the panel's preset shown (1:1, 16:9, 9:16, 4:3, 3:4, 3:2, 2:3); null: Custom; it doesn't change aspectRatio, which the export writes"),
];

pub(crate) fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    Call::new("AspectRatio").inline(format!("aspectRatio: {:.3}", g.number(p, "aspect", p.aspect()))).children(g.one_child_block(n, ind))
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::AspectRatio).unwrap();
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
        let set = |p: &mut Project, props: Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "aspectRatio": 1.5, "ratioPreset": "3:2" })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("AspectRatio(aspectRatio: 1.500,\n") && code.contains("child:\n") && code.contains("const SizedBox(),\n"), "{code}");
        let stored = &p.pages[0].root.find(id).unwrap().props;
        assert_eq!((stored.aspect(), stored.spec.get("ratio").map(String::as_str)), (1.5, Some("3:2")));
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["aspectRatio"], &view["props"]["ratioPreset"]), (&json!(1.5), &json!("3:2")));
        assert!(!view["props"].as_object().unwrap().contains_key("spec") && !view["props"].as_object().unwrap().contains_key("aspect"), "{view}");
        set(&mut p, json!({ "ratioPreset": null })).unwrap();
        assert!(!p.pages[0].root.find(id).unwrap().props.spec.contains_key("ratio"));
        let e = set(&mut p, json!({ "aspectRatio": "wide" })).unwrap_err();
        assert!(e.contains("\"aspectRatio\" can't be \"wide\""), "{e}");
    }
}
