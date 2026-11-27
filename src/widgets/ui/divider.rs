pub(crate) use crate::widgets::divider::*;
use crate::model::Node;
use super::panel::{Editor, Row};

pub(crate) static SPEC: crate::widgets::ui::WidgetUi = crate::widgets::ui::WidgetUi { kind: crate::model::Kind::Divider, panel: &PANEL, sections: &[], build: Some(build) };

pub(crate) fn line_box(cx: &mut crate::layout::BuildCx, n: &Node, horizontal: bool) -> crate::layout::BoxId {
    use crate::layout::compose::{self, ContainerSpec};
    use crate::layout::geom::Edges;
    use crate::layout::tree::{Border, BorderSide, Decoration};
    let p = &n.props;
    let f = p.form();
    let thickness = p.border_width() as f64;
    let (indent, end) = (f.indent.unwrap_or(0.0) as f64, f.end_indent.unwrap_or(0.0) as f64);
    if dash_pattern(p).is_none() {
        let side = BorderSide::solid(thickness, cx.color(p.color()));
        let (border, extent, margin) = match horizontal {
            true => (Border { bottom: side, ..Border::default() }, (None, Some(thickness)), Edges::ltrb(indent, 0.0, end, 0.0)),
            false => (Border { left: side, ..Border::default() }, (Some(thickness), None), Edges::ltrb(0.0, indent, 0.0, end)),
        };
        return compose::container(&mut cx.tree, ContainerSpec {
            width: extent.0,
            height: extent.1,
            margin: Some(margin),
            decoration: Some(Decoration { border: Some(border), ..Decoration::default() }),
            ..ContainerSpec::default()
        });
    }
    let half = thickness / 2.0;
    let (extent, margin) = match horizontal {
        true => ((None, Some(half)), Edges::ltrb(indent, 0.0, end, half)),
        false => ((Some(half), None), Edges::ltrb(half, indent, 0.0, end)),
    };
    let line = compose::container(&mut cx.tree, ContainerSpec { width: extent.0, height: extent.1, margin: Some(margin), ..ContainerSpec::default() });
    if let Some(&inner) = cx.tree.children(line).first() {
        use crate::layout::geom::{Offset, Rect};
        use crate::layout::sketch::{self, Cap, SketchPaint};
        let color = cx.color(p.color());
        let dash: Option<Vec<f64>> = dash_pattern(p).map(|d| d.iter().map(|v| *v as f64).collect());
        let painter: sketch::SketchFn = std::rc::Rc::new(move |r: Rect| {
            let (a, b) = if horizontal { (Offset::new(r.x, r.bottom()), Offset::new(r.right(), r.bottom())) } else { (Offset::new(r.x, r.y), Offset::new(r.x, r.bottom())) };
            vec![sketch::line(a, b, SketchPaint::stroke(color, thickness, Cap::Butt).with_dash(dash.clone()))]
        });
        cx.special.insert(inner, crate::layout::build::Special::Sketch(painter));
    }
    line
}
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(crate::layout_props::divider))];
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose;
    let p = &n.props;
    let f = p.form();
    let height = if p.bindings.contains_key("height") || p.height != p.border_width() { p.height as f64 } else { 16.0 };
    let line = line_box(cx, n, true);
    let centered = compose::center(&mut cx.tree, Some(line));
    let mut b = compose::sized_box(&mut cx.tree, None, Some(height), Some(centered));
    cx.tree.node_mut(b).origin.flutter = "Divider";
    if let Some(w) = f.line_width {
        b = compose::sized_box(&mut cx.tree, Some(w as f64), None, Some(b));
    }
    b
}
#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};

    #[test]
    fn a_styled_line_is_drawn_dashed() {
        let mut p = Node::new(Kind::Divider).props;
        *p.border_width_mut() = 2.0;
        assert_eq!(super::dash_pattern(&p), None);
        for (style, pattern) in [("Dashed", vec![10.0, 4.0]), ("Dotted", vec![2.0, 2.0]), ("Dash Dotted", vec![6.0, 2.0, 2.0, 2.0])] {
            p.spec.insert("line_style".into(), style.into());
            assert_eq!(super::dash_pattern(&p), Some(pattern), "{style}");
        }
        let mut project = Project::blank("Lines");
        let (mut solid, mut dashed) = (Node::new(Kind::Divider), Node::new(Kind::Divider));
        dashed.props.spec.insert("line_style".into(), "Dashed".into());
        solid.props.form_mut().indent = Some(10.0);
        dashed.props.form_mut().indent = Some(10.0);
        let ids = [solid.id, dashed.id];
        project.pages[0].root.children = vec![solid, dashed];
        let device = crate::screen::Device { name: "Lines", w: 240.0, h: 400.0, kind: crate::screen::DeviceKind::Desktop, island: false };
        let rows = crate::layout::dump::page_on(&project, &project.pages[0], &device).unwrap();
        let outer = |id: u64| rows.iter().find(|r| r.id == id && r.role == "outer").map(|r| (r.rect[2], r.rect[3])).unwrap();
        assert_eq!(outer(ids[0]), outer(ids[1]));
    }

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::Divider).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), crate::widgets::divider::SPEC.props.len());
        assert_eq!(props["thickness"]["default"], serde_json::json!(2.0));
        assert_eq!(props["color"]["default"], serde_json::json!("Alternate"));
        assert_eq!(props["lineWidth"]["default"], serde_json::Value::Null);
        assert_eq!(props["height"]["bindable"], serde_json::json!("height"));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Divider");
        let divider = Node::new(Kind::Divider);
        let id = divider.id;
        p.pages[0].root.children.push(divider);
        let set = serde_json::json!({ "thickness": 3, "endIndent": 12.5, "lineWidth": 200, "color": "#FF5722" });
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.border_width(), n.props.form().end_indent, n.props.form().line_width, n.props.form().indent), (3.0, Some(12.5), Some(200.0), None));
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("SizedBox(width: 200.0, child: Divider(height: 2.0, thickness: 3.0, endIndent: 12.5, color: Color(0xFFFF5722))),"), "{code}");
        let unset = serde_json::json!({ "lineWidth": null });
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: unset }).unwrap();
        assert_eq!(p.pages[0].root.find(id).unwrap().props.form().line_width, None);
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: serde_json::json!({ "width": 50.0 }) }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.width, n.props.form().line_width), (50.0, None));
    }

    #[test]
    fn a_line_style_is_exported() {
        let mut p = Project::blank("Divider");
        let divider = Node::new(Kind::Divider);
        let vertical = Node::new(Kind::VerticalDivider);
        let (id, vid) = (divider.id, vertical.id);
        p.pages[0].root.children.extend([divider, vertical]);
        assert!(!crate::codegen::pubspec(&p).text.contains("styled_divider"));
        for (widget, style) in [(id, "dashed"), (vid, "dashdotted")] {
            crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: widget, props: serde_json::json!({ "lineStyle": style }) }).unwrap();
        }
        assert_eq!(p.pages[0].root.find(vid).unwrap().props.spec.get("line_style").map(String::as_str), Some("Dash Dotted"));
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("StyledDivider(thickness: 2.0, color: context.appColors.alternate, lineStyle: DividerLineStyle.dashed),"), "{code}");
        assert!(code.contains("child: StyledVerticalDivider(thickness: 2.0, color: context.appColors.alternate, lineStyle: DividerLineStyle.dashdotted)),"), "{code}");
        assert!(code.contains("import 'package:styled_divider/styled_divider.dart';"), "{code}");
        assert!(crate::codegen::pubspec(&p).text.contains("  styled_divider: 1.0.6\n"));
        let mut stored = serde_json::Map::new();
        crate::widgets::agent_props(p.pages[0].root.find(id).unwrap(), &mut stored);
        assert_eq!(stored["lineStyle"], serde_json::json!("dashed"));
    }
}
