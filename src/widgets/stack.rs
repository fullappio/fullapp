//! Stack in the widget registry (PLAN_MIGRATION.md, phase 4, family 1): children laid over each other, its code
//! holding theirs (crate::dart::Child::Lines).

use super::panel::{Editor, Row};
use super::{from, PropSpec, PropType, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Align9, Kind, Node};
use serde_json::json;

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
    panel: &PANEL,
    sections: &[],
    build: Some(build),
    icon: super::WidgetIcon::new("material", '\u{f157}'),
    value: None,
    triggers: super::TAPS,
    advanced: super::stack::ADVANCED,
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    *p.align_mut() = Align9::TOP_LEFT;
}

/// AlignmentDirectional's constants (a PageView's indicatorAlignment too), row by row (y = -1, 0, 1), each from start to end (x = -1, 0, 1).
pub(super) const ALIGNMENTS: &[&str] = &["topStart", "topCenter", "topEnd", "centerStart", "center", "centerEnd", "bottomStart", "bottomCenter", "bottomEnd"];

static PROPS: [PropSpec; 1] = [ALIGNMENT];

/// The children's alignment on `align` (Container's child shares it: crate::widgets::container).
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

/// The Stack Properties section (05-stack): Width | Height ⚙, Default Child Alignment; drawn at the original's pixels
/// by crate::layout_props::stack.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(crate::layout_props::stack))];

/// `Stack(alignment: …, children: …)`. `ind` is where the call is written (crate::codegen::Gen::children_block).
/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5): [Container(width, height) = ConstrainedBox] ›
/// Stack(alignment, fit: loose, clip: hardEdge).
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose::{self, ContainerSpec};
    use crate::layout::geom::Alignment;
    use crate::layout::prim::StackSpec;
    let p = &n.props;
    let children = cx.children(n);
    let spec = StackSpec { alignment: Alignment::new(p.align().x as f64, p.align().y as f64), ..StackSpec::default() };
    let stack = compose::stack(&mut cx.tree, spec, &children);
    let width = (!p.bindings.contains_key("width")).then(|| cx.dimension(p, "width", p.width_mode, p.width)).flatten();
    let height = (!p.bindings.contains_key("height")).then(|| cx.dimension(p, "height", p.height_mode, p.height)).flatten();
    if width.is_none() && height.is_none() {
        return stack;
    }
    compose::container(&mut cx.tree, ContainerSpec { width, height, child: Some(stack), ..ContainerSpec::default() })
}

pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    // Width and Height of Stack Properties (right/strips/stack): the Stack in a Container of that size, as the
    // original sizes its own Stacks (PageView, round19/code/PageView.dart). A size set from a variable is already
    // a SizedBox around the widget (Gen::node_inner). These used to be left out of the export.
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

pub const ADVANCED: &[super::AdvancedField] = &[
    ("fit", "Stack Fit", crate::model::VarType::String, "loose", &["loose", "expand", "passthrough"], "StackFit"),
    ("clipBehavior", "Clip Behavior", crate::model::VarType::String, "hardEdge", &["none", "hardEdge", "antiAlias", "antiAliasWithSaveLayer"], "Clip"),
];

#[cfg(test)]
mod tests {
    use crate::model::{Align9, Kind, Node, Project};

    /// A Stack's Width and Height used to be left out of the export.
    #[test]
    fn a_sized_stack_exports_its_size() {
        let mut stack = Node::new(Kind::Stack);
        stack.props.width_mode = crate::model::SizeMode::Fixed;
        stack.props.width = 120.0;
        stack.props.height_mode = crate::model::SizeMode::Fixed;
        stack.props.height = 80.0;
        stack.children.push(Node::new(Kind::Text));
        let code = crate::codegen::widget_code(&Project::blank("Stack"), &stack);
        assert!(code.starts_with("Container(\n  width: 120.0,\n  height: 80.0,\n  child:\n    Stack(\n"), "{code}");
        assert!(code.contains("Text('Hello World',"), "{code}");
        // Unsized (Auto), the Stack is written alone, as before.
        stack.props.width_mode = crate::model::SizeMode::Auto;
        stack.props.height_mode = crate::model::SizeMode::Auto;
        assert!(crate::codegen::widget_code(&Project::blank("Stack"), &stack).starts_with("Stack(\n"));
    }

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::Stack).unwrap();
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
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: serde_json::json!({ "alignment": "bottomCenter" }) }).unwrap();
        assert_eq!(p.pages[0].root.find(id).unwrap().props.align(), Align9 { x: 0, y: 1 });
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Stack(\n") && code.contains("  alignment: AlignmentDirectional(0.0, 1.0),\n"), "{code}");
        // Every grid point reads back as it was written; a point off the grid is written as it is stored.
        let stored = |p: &Project| p.pages[0].root.find(id).unwrap().props.align();
        for name in super::ALIGNMENTS {
            crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: serde_json::json!({ "alignment": name }) }).unwrap();
            assert_eq!((super::SPEC.props[0].get)(&p.pages[0].root.find(id).unwrap().props), serde_json::json!(name));
        }
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: serde_json::json!({ "alignment": { "x": 2, "y": 0 } }) }).unwrap();
        assert_eq!(stored(&p), Align9 { x: 2, y: 0 });
        assert_eq!((super::SPEC.props[0].get)(&p.pages[0].root.find(id).unwrap().props), serde_json::json!({ "x": 2, "y": 0 }));
        let e = crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: serde_json::json!({ "alignment": "middle" }) }).unwrap_err();
        assert!(e.contains("\"alignment\" is one of topStart"), "{e}");
    }
}
