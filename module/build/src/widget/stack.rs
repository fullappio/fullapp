use crate::export::codegen::Gen;
use crate::core::dart::Call;
use crate::core::model::{Align9, Kind, Node};
use serde_json::json;
use super::{PropSpec, PropType, WidgetSpec, from};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Stack,
    label: "Stack",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "Children laid over each other, the first at the back. Its size is the common width / height.",
    props: &PROPS,
    rules: super::rules::multi_child,
    icon: super::WidgetIcon::new("material", '\u{f157}'),
    value: None,
    triggers: super::TAPS,
    advanced: super::stack::ADVANCED,
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    *p.align_mut() = Align9::TOP_LEFT;
}

pub(super) const ALIGNMENTS: &[&str] = &["topStart", "topCenter", "topEnd", "centerStart", "center", "centerEnd", "bottomStart", "bottomCenter", "bottomEnd"];

static PROPS: [PropSpec; 1] = [ALIGNMENT];

pub(super) const ALIGNMENT: PropSpec =
    PropSpec { name: "alignment", label: "Default Child Alignment", ty: PropType::Choice(ALIGNMENTS), optional: false,
        help: "where the children sit; {\"x\": …, \"y\": …} for another AlignmentDirectional", binding: None, fields: &["align"],
        get: |p| {
            let a = p.align();
            if (-1..=1).contains(&a.x) && (-1..=1).contains(&a.y) { json!(ALIGNMENTS[((a.y + 1) * 3 + a.x + 1) as usize]) } else { json!(a) }
        },
        set: |p, v| {
            *p.align_mut() = match v.as_str() {
                Some(name) => {
                    let i = ALIGNMENTS.iter().position(|a| *a == name).ok_or_else(|| format!("\"alignment\" is one of {}", ALIGNMENTS.join(", ")))? as i8;
                    Align9 { x: i % 3 - 1, y: i / 3 - 1 }
                }
                None => from("alignment", v)?,
            };
            Ok(())
        }, ff: None, dart: None };

pub(crate) fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let width = (!p.bindings.contains_key("width")).then(|| g.dimension(p, "width", p.width_mode, p.width)).flatten();
    let height = (!p.bindings.contains_key("height")).then(|| g.dimension(p, "height", p.height_mode, p.height)).flatten();
    if width.is_none() && height.is_none() {
        return Call::new("Stack").arg("alignment", p.align().dart()).children(g.children_block(n, ind, None));
    }
    let stack = Call::new("Stack").arg("alignment", p.align().dart()).children(g.children_block(n, ind + 2, None));
    let mut c = Call::new("Container");
    if let Some(w) = width { c = c.arg("width", w); }
    if let Some(h) = height { c = c.arg("height", h); }
    c.child_line(stack)
}

pub const ADVANCED: &[super::Field] = &[
    super::Field::new("fit", "Stack Fit", crate::core::model::VarType::String, "loose", &["loose", "expand", "passthrough"], "StackFit"),
    super::Field::new("clipBehavior", "Clip Behavior", crate::core::model::VarType::String, "hardEdge", &["none", "hardEdge", "antiAlias", "antiAliasWithSaveLayer"], "Clip"),
];

#[cfg(test)]
mod tests {
    use crate::core::model::{Align9, Kind, Node, Project};

    #[test]
    fn a_sized_stack_exports_its_size() {
        let mut stack = Node::new(Kind::Stack);
        stack.props.width_mode = crate::core::model::SizeMode::Fixed;
        stack.props.width = 120.0;
        stack.props.height_mode = crate::core::model::SizeMode::Fixed;
        stack.props.height = 80.0;
        stack.children.push(Node::new(Kind::Text));
        let code = crate::export::codegen::widget_code(&Project::blank("Stack"), &stack);
        assert!(code.starts_with("Container(\n  width: 120.0,\n  height: 80.0,\n  child:\n    Stack(\n"), "{code}");
        assert!(code.contains("Text('Hello World',"), "{code}");
        stack.props.width_mode = crate::core::model::SizeMode::Auto;
        stack.props.height_mode = crate::core::model::SizeMode::Auto;
        assert!(crate::export::codegen::widget_code(&Project::blank("Stack"), &stack).starts_with("Stack(\n"));
    }

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::Stack).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["alignment"]["default"], serde_json::json!("topStart"));
        assert_eq!(props["alignment"]["choices"].as_array().unwrap().len(), 9);
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Stack");
        let mut stack = Node::new(Kind::Stack);
        stack.children.push(Node::new(Kind::Text));
        let id = stack.id;
        p.pages[0].root.children.push(stack);
        crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: serde_json::json!({ "alignment": "bottomCenter" }) }).unwrap();
        assert_eq!(p.pages[0].root.find(id).unwrap().props.align(), Align9 { x: 0, y: 1 });
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Stack(\n") && code.contains("  alignment: AlignmentDirectional(0.0, 1.0),\n"), "{code}");
        let stored = |p: &Project| p.pages[0].root.find(id).unwrap().props.align();
        for name in super::ALIGNMENTS {
            crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: serde_json::json!({ "alignment": name }) }).unwrap();
            assert_eq!((super::SPEC.props[0].get)(&p.pages[0].root.find(id).unwrap().props), serde_json::json!(name));
        }
        crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: serde_json::json!({ "alignment": { "x": 2, "y": 0 } }) }).unwrap();
        assert_eq!(stored(&p), Align9 { x: 2, y: 0 });
        assert_eq!((super::SPEC.props[0].get)(&p.pages[0].root.find(id).unwrap().props), serde_json::json!({ "x": 2, "y": 0 }));
        let e = crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: serde_json::json!({ "alignment": "middle" }) }).unwrap_err();
        assert!(e.contains("\"alignment\" is one of topStart"), "{e}");
    }
}
