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
    description: "Children laid over each other, the first at the back. Its size is the common width / height.",
    props: &PROPS,
    rules: super::rules::multi_child,
    panel: &PANEL,
};

/// AlignmentDirectional's constants, row by row (y = -1, 0, 1), each from start to end (x = -1, 0, 1).
const ALIGNMENTS: &[&str] = &["topStart", "topCenter", "topEnd", "centerStart", "center", "centerEnd", "bottomStart", "bottomCenter", "bottomEnd"];

static PROPS: [PropSpec; 1] = [ALIGNMENT];

/// The children's alignment on `align` (Container's child shares it: crate::widgets::container).
pub(super) const ALIGNMENT: PropSpec =
    PropSpec { name: "alignment", label: "Default Child Alignment", ty: PropType::Choice(ALIGNMENTS), optional: false,
        help: "where the children sit; {\"x\": …, \"y\": …} for another AlignmentDirectional", binding: None, fields: &["align"],
        get: |p| {
            let a = p.align;
            if (-1..=1).contains(&a.x) && (-1..=1).contains(&a.y) { json!(ALIGNMENTS[((a.y + 1) * 3 + a.x + 1) as usize]) } else { json!(a) }
        },
        set: |p, v| {
            p.align = match v.as_str() {
                Some(name) => {
                    let i = ALIGNMENTS.iter().position(|a| *a == name).ok_or_else(|| format!("\"alignment\" is one of {}", ALIGNMENTS.join(", ")))? as i8;
                    Align9 { x: i % 3 - 1, y: i / 3 - 1 }
                }
                None => from("alignment", v)?,
            };
            Ok(())
        } };

/// The Stack Properties section (right/strips/stack): Width | Height, Default Child Alignment.
static PANEL: [Row; 2] = [Row::Editor(Editor::Size), Row::Labeled("Default Child Alignment", "", Editor::AlignGrid)];

/// `Stack(alignment: …, children: …)`. `ind` is where the call is written (crate::codegen::Gen::children_block).
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    Call::new("Stack").arg("alignment", n.props.align.dart()).children(g.children_block(n, ind, None))
}

#[cfg(test)]
mod tests {
    use crate::model::{Align9, Kind, Node, Project};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(Kind::Stack).unwrap();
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
        assert_eq!(p.pages[0].root.find(id).unwrap().props.align, Align9 { x: 0, y: 1 });
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Stack(\n") && code.contains("  alignment: AlignmentDirectional(0.0, 1.0),\n"), "{code}");
        // Every grid point reads back as it was written; a point off the grid is written as it is stored.
        let stored = |p: &Project| p.pages[0].root.find(id).unwrap().props.align;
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
