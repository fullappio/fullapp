pub(crate) use crate::widget::sticky_header::*;
use crate::core::model::Node;
use super::panel::{Editor, Row};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::StickyHeader, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(|ui, ctx| super::fine::spec(ui, ctx, ROWS)))];
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::geom::Axis;
    use crate::render::layout::prim::{FlexSpec, MainAxisSize, Prim};
    use crate::render::layout::{compose, reserved};
    let header = reserved::one_or(cx, n.children.first(), |cx| compose::sized_box(&mut cx.tree, None, None, None));
    let mut holder = n.clone();
    holder.children = n.children.get(1..).unwrap_or_default().to_vec();
    let kids = cx.children(&holder);
    let column = FlexSpec { direction: Axis::Vertical, main_axis_size: MainAxisSize::Min, ..FlexSpec::default() };
    let content = compose::flex(&mut cx.tree, column, &kids);
    let overlap = crate::editor::property::widget_specs::on(&n.props, n.kind, "overlap");
    compose::multi(&mut cx.tree, Prim::StickyHeader { overlap }, &[content, header], "StickyHeader")
}
#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::StickyHeader).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), crate::widget::sticky_header::SPEC.props.len());
        assert_eq!((&props["overlapHeaders"]["default"], &props["overlapHeaders"]["bindable"]), (&Value::Null, &json!("overlap")));
        assert!(schema["description"].as_str().unwrap().contains("first child is the header"));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Sticky");
        let sticky = Node::new(Kind::StickyHeader);
        let id = sticky.id;
        p.pages[0].root.children.push(sticky);
        let set = |p: &mut Project, props: Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "overlapHeaders": true })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("StickyHeader(overlapHeaders: true,\n") && code.contains("content: Column(mainAxisSize: MainAxisSize.min, children:\n"), "{code}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!(view["props"]["overlapHeaders"], json!(true));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "overlapHeaders": null })).unwrap();
        assert!(crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("StickyHeader(overlapHeaders: false,\n"));
        let e = set(&mut p, json!({ "overlapHeaders": "yes" })).unwrap_err();
        assert!(e.contains("\"overlapHeaders\" can't be \"yes\""), "{e}");
    }

    #[test]
    fn the_overlap_variable_is_exported() {
        let mut p = Project::blank("Sticky");
        p.app_state.push(crate::core::model::Variable::new("flag", crate::core::model::VarType::Boolean, "true"));
        let mut sticky = Node::new(Kind::StickyHeader);
        sticky.props.bindings.insert("overlap".into(), serde_json::from_value(json!({ "source": "AppState", "name": "flag", "ty": "Boolean" })).unwrap());
        p.pages[0].root.children.push(sticky);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("StickyHeader(overlapHeaders: flag,\n"), "{code}");
    }

    #[test]
    fn without_a_scroll_view_it_is_an_error() {
        let mut p = Project::blank("Sticky");
        let sticky = Node::new(Kind::StickyHeader);
        let id = sticky.id;
        p.pages[0].root.props.scroll_mut().scrollable = false;
        p.pages[0].root.children.push(sticky);
        let errors = crate::render::layout::diagnose(&p);
        assert!(errors.iter().any(|(_, n, m)| *n == id && m.starts_with("Scrollable.of() was called")), "{errors:?}");
        p.pages[0].root.props.scroll_mut().scrollable = true;
        let errors = crate::render::layout::diagnose(&p);
        assert!(!errors.iter().any(|(_, n, _)| *n == id), "{errors:?}");
    }
}
