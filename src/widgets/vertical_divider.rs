//! VerticalDivider in the widget registry (PLAN_MIGRATION.md, phase 4, family 1); its props and panel rows are
//! mostly Divider's (crate::widgets::divider).

use super::divider::{styled, COLOR, END_INDENT, INDENT, LINE_STYLE_PROP, THICKNESS, WIDTH};
use super::panel::{Editor, Row};
use super::{from, PropSpec, PropType, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node};
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::VerticalDivider,
    label: "VerticalDivider",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "A vertical line in a SizedBox of the given height. lineWidth (Flutter's width) is the space it takes across (the line sits in the middle).",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e9a9}'),
    value: None,
    triggers: &[],
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    // right/verticaldivider: thickness 2, height 100.
    p.width = 2.0;
    *p.border_width_mut() = 2.0;
    *p.color_mut() = ColorRef::theme("Alternate");
    p.height_mode = SizeMode::Fixed;
    p.height = 100.0;
}

static PROPS: [PropSpec; 7] = [
    THICKNESS.with_ff("verticalDivider.thicknessValue").with_dart("thickness"),
    COLOR.with_ff("verticalDivider.colorValue").with_dart("color"),
    LINE_STYLE_PROP,
    PropSpec { help: "Flutter's width: the space the divider takes across; null for Flutter's 16", ..WIDTH }.with_ff("verticalDivider.widthValue"),
    PropSpec { name: "height", label: "Height", ty: PropType::Number, optional: false, help: "the SizedBox's height", binding: Some("height"), fields: &["height"],
        get: |p| json!(p.height), set: |p, v| { p.height = from("height", v)?; Ok(()) }, ff: None, dart: None },
    INDENT.with_ff("verticalDivider.indentValue").with_dart("indent"),
    END_INDENT.with_ff("verticalDivider.endIndentValue").with_dart("endIndent"),
];

/// The VerticalDivider Properties section (11-verticaldivider): as Divider's, with Width ⚙ | Height ⚙; drawn at the
/// original's pixels by crate::layout_props::divider.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(crate::layout_props::divider))];

/// `code()` lowered, with Material's `VerticalDivider.build` (material/divider.dart): SizedBox(height) ›
/// SizedBox(width: lineWidth ?? 16) › Center › Container(width: thickness, margin: indent / endIndent, left border).
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose;
    let p = &n.props;
    let f = p.form();
    let line = super::divider::line_box(cx, n, false);
    let centered = compose::center(&mut cx.tree, Some(line));
    let divider = compose::sized_box(&mut cx.tree, Some(f.line_width.unwrap_or(16.0) as f64), None, Some(centered));
    cx.tree.node_mut(divider).origin.flutter = "VerticalDivider";
    compose::sized_box(&mut cx.tree, None, Some(p.height as f64), Some(divider))
}

/// `SizedBox(height: …, child: VerticalDivider(width: …, thickness: …, color: …))`.
pub fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let f = p.form();
    let divider = styled(p, "VerticalDivider", "StyledVerticalDivider", |mut divider| {
        // Each from its variable (⚙) when it has one.
        for (arg, key, value) in [("width", "line_width", f.line_width), ("indent", "indent", f.indent), ("endIndent", "end_indent", f.end_indent)] {
            match crate::bindings::dart_value(g.project, p, key) {
                Some(v) => divider = divider.arg(arg, format!("({v}).toDouble()")),
                None => if let Some(v) = value { divider = divider.arg(arg, format!("{v:.1}")); },
            }
        }
        divider.arg("thickness", format!("{:.1}", g.number(p, "border_width", p.border_width()))).arg("color", g.bound_color(p, "color", p.color()))
    });
    Call::new("SizedBox").one_line().arg("height", format!("{:.1}", g.number(p, "height", p.height))).child_inline(divider)
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::VerticalDivider).unwrap();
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
        assert_eq!((n.props.form().line_width, n.props.form().indent, n.props.height, n.props.width), (Some(20.0), Some(4.0), 60.0, 2.0));
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("SizedBox(height: 60.0, child: VerticalDivider(width: 20.0, indent: 4.0, thickness: 2.0, color: context.appColors.primary)),"), "{code}");
    }
}
