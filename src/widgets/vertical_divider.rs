//! VerticalDivider in the widget registry (PLAN_MIGRATION.md, phase 4, family 1); its props and panel rows are
//! mostly Divider's (crate::widgets::divider).

use super::divider::{styled, COLOR, COLOR_THICKNESS, END_INDENT, INDENT, INDENTS, LINE_STYLE, LINE_STYLE_PROP, THICKNESS, WIDTH};
use super::panel::{Cell, Editor, Row};
use super::{from, PropSpec, PropType, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node, VarType};
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::VerticalDivider,
    description: "A vertical line in a SizedBox of the given height. lineWidth (Flutter's width) is the space it takes across (the line sits in the middle).",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
};

static PROPS: [PropSpec; 7] = [
    THICKNESS,
    COLOR,
    LINE_STYLE_PROP,
    PropSpec { help: "Flutter's width: the space the divider takes across; null for Flutter's 16", ..WIDTH },
    PropSpec { name: "height", label: "Height", ty: PropType::Number, optional: false, help: "the SizedBox's height", binding: Some("height"), fields: &["height"],
        get: |p| json!(p.height), set: |p, v| { p.height = from("height", v)?; Ok(()) } },
    INDENT,
    END_INDENT,
];

/// The VerticalDivider Properties section (right/divider): as Divider's, with Width (optional) | Height.
static PANEL: [Row; 4] = [
    LINE_STYLE,
    COLOR_THICKNESS,
    Row::Columns([Cell::new("Width", Editor::OptionalBox("lineWidth", "div-width")), Cell::bound("Height", "height", VarType::Double, Editor::Value("height", "div-height"))]),
    INDENTS,
];

/// `code()` lowered, with Material's `VerticalDivider.build` (material/divider.dart): SizedBox(height) ›
/// SizedBox(width: lineWidth ?? 16) › Center › Container(width: thickness, margin: indent / endIndent, left border).
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose::{self, ContainerSpec};
    use crate::layout::geom::Edges;
    use crate::layout::tree::{Border, BorderSide, Decoration};
    let p = &n.props;
    let f = &p.form;
    let thickness = p.border_width as f64;
    let side = BorderSide::solid(thickness, cx.color(&p.color));
    let line = compose::container(&mut cx.tree, ContainerSpec {
        width: Some(thickness),
        margin: Some(Edges::ltrb(0.0, f.indent.unwrap_or(0.0) as f64, 0.0, f.end_indent.unwrap_or(0.0) as f64)),
        decoration: Some(Decoration { border: Some(Border { left: side, ..Border::default() }), ..Decoration::default() }),
        ..ContainerSpec::default()
    });
    let centered = compose::center(&mut cx.tree, Some(line));
    let divider = compose::sized_box(&mut cx.tree, Some(f.line_width.unwrap_or(16.0) as f64), None, Some(centered));
    cx.tree.node_mut(divider).origin.flutter = "VerticalDivider";
    compose::sized_box(&mut cx.tree, None, Some(p.height as f64), Some(divider))
}

/// `SizedBox(height: …, child: VerticalDivider(width: …, thickness: …, color: …))`.
pub fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let f = &p.form;
    let divider = styled(p, "VerticalDivider", "StyledVerticalDivider", |mut divider| {
        if let Some(w) = f.line_width { divider = divider.arg("width", format!("{w:.1}")); }
        if let Some(v) = f.indent { divider = divider.arg("indent", format!("{v:.1}")); }
        if let Some(v) = f.end_indent { divider = divider.arg("endIndent", format!("{v:.1}")); }
        divider.arg("thickness", format!("{:.1}", g.number(p, "border_width", p.border_width))).arg("color", g.bound_color(p, "color", &p.color))
    });
    Call::new("SizedBox").one_line().arg("height", format!("{:.1}", g.number(p, "height", p.height))).child_inline(divider)
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(Kind::VerticalDivider).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["height"]["default"], serde_json::json!(100.0));
        assert_eq!(props["thickness"]["bindable"], serde_json::json!("border_width"));
        assert_eq!(props["indent"]["nullable"], serde_json::json!(true));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("VerticalDivider");
        let divider = Node::new(Kind::VerticalDivider);
        let id = divider.id;
        p.pages[0].root.children.push(divider);
        let set = serde_json::json!({ "lineWidth": 20, "indent": 4, "height": 60, "color": "Primary" });
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.form.line_width, n.props.form.indent, n.props.height, n.props.width), (Some(20.0), Some(4.0), 60.0, 2.0));
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("SizedBox(height: 60.0, child: VerticalDivider(width: 20.0, indent: 4.0, thickness: 2.0, color: FlutterFlowTheme.of(context).primary)),"), "{code}");
    }
}
