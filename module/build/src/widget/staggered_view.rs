use crate::export::codegen::Gen;
use crate::core::dart::Call;
use crate::core::model::{Kind, Node};
use super::{PropSpec, PropType, SpecValue, WidgetSpec, spec_prop};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::StaggeredView,
    label: "StaggeredView",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &["flutter_staggered_grid_view"],
    stored: &[],
    description: "Its children in a fixed number of columns (crossAxisCount), each child its own height (flutter_staggered_grid_view's MasonryGridView), always vertical; its children may be generated from a list.",
    props: &PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e978}'),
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
    *p.columns_mut() = 2;
    *p.spacing_mut() = 10.0;
    p.flex = 1;
}

static PROPS: [PropSpec; 7] = [
    PropSpec { help: "the number of columns; written as 1 when under 1", binding: Some("cross_axis_count"), ..super::grid_view::CROSS_AXIS_COUNT }.with_ff("staggeredView.crossAxisCountValue"),
    PropSpec { help: "the space between two columns", binding: Some("cross_axis_spacing"), ..super::grid_view::CROSS_AXIS_SPACING }.with_ff("staggeredView.crossAxisSpacingValue"),
    PropSpec { help: "the space between two children of a column; null: crossAxisSpacing", binding: Some("main_axis_spacing"),
        ..super::grid_view::MAIN_AXIS_SPACING }.with_ff("staggeredView.mainAxisSpacingValue"),
    PropSpec { help: "the padding before the first row; null for none", ..super::flex::START_SPACING }.with_ff("staggeredView.startSpacingValue"),
    PropSpec { help: "the padding after the last row; null for none", ..super::flex::END_SPACING }.with_ff("staggeredView.endSpacingValue"),
    spec_prop!("shrinkWrap", "Shrink Wrap", PropType::Bool, SpecValue::Bool, "shrink_wrap", None, "as tall as its children instead of the space it is given; null: false").with_ff("staggeredView.shrinkWrapValue"),
    spec_prop!("scrollable", "Scrollable", PropType::Bool, SpecValue::Bool, "scrollable",
        None, "false: not scrollable (NeverScrollableScrollPhysics); null: true, scrolls vertically").with_ff("staggeredView.allowScrollingValue"),
];

pub(crate) fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let body = g.block(ind + 1, |g, at| {
        g.line(at, "final children =");
        if !g.dynamic_list(n, at + 1, "", None) { g.list(&n.children, at + 1); }
        g.out.truncate(g.out.trim_end().len() - 1);
        g.out.push_str(";\n");
        if n.inspector.dynamic.is_some() {
            if let Some(widget) = super::list_view::empty_widget(g, n) {
                g.line(at, "if (children.isEmpty) {");
                g.line(at + 1, &format!("return ({widget});"));
                g.line(at, "}");
            }
        }
        let p = &n.props;
        let lv = p.list_view();
        let scrollable = p.spec.get("scrollable").map(|v| v != "false").unwrap_or(true);
        let cross = if p.bindings.contains_key("cross_axis_spacing") { "cross_axis_spacing" } else { "spacing" };
        let ends = lv.start_spacing.is_some() || lv.end_spacing.is_some() || p.bindings.contains_key("start_spacing") || p.bindings.contains_key("end_spacing");
        let c = Call::new("MasonryGridView.count").one_line().statement("return ")
            .arg("crossAxisCount", g.integer(p, "cross_axis_count", p.columns().max(1)))
            .arg("mainAxisSpacing", format!("{:.1}", g.number(p, "main_axis_spacing", p.form().main_spacing.unwrap_or(p.spacing()))))
            .arg("crossAxisSpacing", format!("{:.1}", g.number(p, cross, p.spacing())))
            .arg("shrinkWrap", p.spec.get("shrink_wrap").is_some_and(|v| v == "true").to_string())
            .arg_if(!scrollable, "physics", || "const NeverScrollableScrollPhysics()".into())
            .arg_if(ends, "padding", || format!("EdgeInsets.fromLTRB(0, {:.1}, 0, {:.1})",
                g.number(p, "start_spacing", lv.start_spacing.unwrap_or(0.0)), g.number(p, "end_spacing", lv.end_spacing.unwrap_or(0.0))))
            .arg("itemCount", "children.length")
            .arg("itemBuilder", "(context,index) => children[index]");
        g.call(&c, at);
    });
    Call::new("Builder").function("builder: (context)", body)
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::StaggeredView).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["crossAxisCount"]["type"], json!("integer"));
        assert_eq!(props["crossAxisCount"]["bindable"], json!("cross_axis_count"));
        assert_eq!(props["crossAxisSpacing"]["bindable"], json!("cross_axis_spacing"));
        assert_eq!(props["mainAxisSpacing"]["bindable"], json!("main_axis_spacing"));
        assert_eq!(props["mainAxisSpacing"]["default"], Value::Null);
        assert_eq!(props["startSpacing"]["bindable"], json!("start_spacing"));
        assert_eq!(props["shrinkWrap"]["type"], json!("boolean"));
        assert_eq!(props["shrinkWrap"]["default"], Value::Null);
        assert_eq!(props["scrollable"]["default"], Value::Null);
        assert_eq!(props["scrollable"]["nullable"], json!(true));
    }

    #[test]
    fn the_panel_variables_and_additional_properties_are_exported() {
        let mut p = Project::blank("Staggered");
        p.app_state.push(crate::core::model::Variable::new("count", crate::core::model::VarType::Integer, "3"));
        p.app_state.push(crate::core::model::Variable::new("value", crate::core::model::VarType::Double, "4"));
        let mut view = Node::new(Kind::StaggeredView).kids(vec![Node::new(Kind::Text)]);
        for (key, name, ty) in [("cross_axis_count", "count", "Integer"), ("cross_axis_spacing", "value", "Double"), ("main_axis_spacing", "value", "Double"),
            ("start_spacing", "value", "Double"), ("end_spacing", "count", "Integer")] {
            view.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        }
        view.inspector.additional_properties = "cacheExtent: 100.0,".into();
        p.pages[0].root.children.push(view);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("return MasonryGridView.count(crossAxisCount: (count).toInt(), mainAxisSpacing: (value).toDouble(), crossAxisSpacing: (value).toDouble(), shrinkWrap: false, padding: EdgeInsets.fromLTRB(0, (value).toDouble(), 0, (count).toDouble()), itemCount: children.length, itemBuilder: (context,index) => children[index],\ncacheExtent: 100.0,\n);"), "{code}");
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Staggered");
        let view = Node::new(Kind::StaggeredView).kids(vec![Node::new(Kind::Text), Node::new(Kind::Text)]);
        let id = view.id;
        p.pages[0].root.children.push(view);
        let set = |p: &mut Project, props: serde_json::Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "crossAxisCount": 3, "crossAxisSpacing": 4.5, "mainAxisSpacing": 6, "startSpacing": 8, "endSpacing": 2.5, "shrinkWrap": true, "scrollable": false })).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.columns(), n.props.spacing(), n.props.form().main_spacing), (3, 4.5, Some(6.0)));
        assert_eq!((n.props.spec.get("shrink_wrap").map(String::as_str), n.props.spec.get("scrollable").map(String::as_str)), (Some("true"), Some("false")));
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("return MasonryGridView.count(crossAxisCount: 3, mainAxisSpacing: 6.0, crossAxisSpacing: 4.5, shrinkWrap: true, physics: const NeverScrollableScrollPhysics(), padding: EdgeInsets.fromLTRB(0, 8.0, 0, 2.5), itemCount: children.length, itemBuilder: (context,index) => children[index]);"), "{code}");
        assert!(crate::export::codegen::pubspec(&p).text.contains("flutter_staggered_grid_view: 0.7.0"));
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["shrinkWrap"], &view["props"]["scrollable"], &view["props"]["crossAxisCount"]), (&json!(true), &json!(false), &json!(3)));
        for stored in ["columns", "spacing", "spec", "form", "list_view"] {
            assert!(!view["props"].as_object().unwrap().contains_key(stored), "{stored}: {view}");
        }
        set(&mut p, json!({ "shrinkWrap": null, "scrollable": null, "mainAxisSpacing": null })).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert!(n.props.spec.get("shrink_wrap").is_none() && n.props.spec.get("scrollable").is_none() && n.props.form().main_spacing.is_none());
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("return MasonryGridView.count(crossAxisCount: 3, mainAxisSpacing: 4.5, crossAxisSpacing: 4.5, shrinkWrap: false, padding:"), "{code}");
        let e = set(&mut p, json!({ "scrollable": "sideways" })).unwrap_err();
        assert!(e.contains("\"scrollable\" can't be \"sideways\""), "{e}");
    }
}
