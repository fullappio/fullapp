//! Divider in the widget registry (PLAN_MIGRATION.md, phase 4, family 1), and what it shares with VerticalDivider
//! (crate::widgets::vertical_divider): the props, the panel rows, the "Line Style" editor (right/divider).

use super::panel::{Cell, Editor, PanelCtx, Row};
use super::{color_from, color_value, from, spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node, Project, Props, VarType};
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Divider,
    description: "A horizontal line. Its height is the space it takes (the line sits in the middle); lineWidth puts it in a SizedBox of that width.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
};

pub(super) const COLOR: PropSpec = PropSpec { name: "color", label: "Color", ty: PropType::Color, optional: true, help: "", binding: Some("color"), fields: &["color"],
    get: |p| color_value(&p.color), set: |p, v| { p.color = color_from("color", v)?; Ok(()) } };
pub(super) const THICKNESS: PropSpec = PropSpec { name: "thickness", label: "Thickness", ty: PropType::Number, optional: false, help: "the line's thickness", binding: Some("border_width"), fields: &["border_width"],
    get: |p| json!(p.border_width), set: |p, v| { p.border_width = from("thickness", v)?; Ok(()) } };
// Not Flutter's `width`: the agent's project.json may hold the stored props, whose `width` (unused by the dividers) is
// another field. The stored format 2 (end of phase 4) can give it Flutter's name.
pub(super) const WIDTH: PropSpec = PropSpec { name: "lineWidth", label: "Width", ty: PropType::Number, optional: true, help: "null for none", binding: None, fields: &["form.line_width"],
    get: |p| json!(p.form.line_width), set: |p, v| { p.form.line_width = from("lineWidth", v)?; Ok(()) } };
pub(super) const INDENT: PropSpec = PropSpec { name: "indent", label: "Indent", ty: PropType::Number, optional: true, help: "space before the line; null for none", binding: None, fields: &["form.indent"],
    get: |p| json!(p.form.indent), set: |p, v| { p.form.indent = from("indent", v)?; Ok(()) } };
pub(super) const END_INDENT: PropSpec = PropSpec { name: "endIndent", label: "End-Indent", ty: PropType::Number, optional: true, help: "space after the line; null for none", binding: None, fields: &["form.end_indent"],
    get: |p| json!(p.form.end_indent), set: |p, v| { p.form.end_indent = from("endIndent", v)?; Ok(()) } };

/// The original's Line Style (FFDividerLineStyle: SOLID, DASHED, DOTTED, DASHDOTTED): the panel's label, the
/// styled_divider package's DividerLineStyle (what DividerCodeGen writes for a line that isn't solid).
pub(super) const LINE_STYLES: &[(&str, &str)] = &[("Solid", "solid"), ("Dashed", "dashed"), ("Dotted", "dotted"), ("Dash Dotted", "dashdotted")];
/// What a StyledDivider / StyledVerticalDivider needs (DividerCodeGen.requiredImportsInternal).
pub const STYLED_IMPORT: &str = "package:styled_divider/styled_divider.dart";
pub(super) const LINE_STYLE_PROP: PropSpec = spec_prop!("lineStyle", "Line Style", PropType::Choice(&["solid", "dashed", "dotted", "dashdotted"]), SpecValue::Choice(LINE_STYLES),
    "line_style", None, "null: solid; another style writes the styled_divider package's StyledDivider");

/// The line's DividerLineStyle name ("solid" while unset or unknown).
pub(super) fn line_style_name(p: &Props) -> &'static str {
    p.spec.get("line_style").and_then(|l| LINE_STYLES.iter().find(|(label, _)| label == l)).map_or("solid", |(_, name)| *name)
}

/// The project has a divider whose line isn't solid (the styled_divider package).
pub fn uses_styled_divider(project: &Project) -> bool {
    fn walk(n: &Node) -> bool { (matches!(n.kind, Kind::Divider | Kind::VerticalDivider) && line_style_name(&n.props) != "solid") || n.children.iter().any(walk) }
    project.pages.iter().map(|p| &p.root).chain(project.components.iter().map(|c| &c.root)).any(walk)
}

/// `name` for a solid line, else the styled_divider package's `styled` with its lineStyle (written last).
pub(super) fn styled(p: &Props, name: &str, styled: &str, args: impl FnOnce(Call) -> Call) -> Call {
    match line_style_name(p) {
        "solid" => args(Call::new(name)),
        style => args(Call::new(styled)).arg("lineStyle", format!("DividerLineStyle.{style}")).import(STYLED_IMPORT),
    }
}

static PROPS: [PropSpec; 7] = [
    THICKNESS,
    COLOR,
    LINE_STYLE_PROP,
    PropSpec { name: "height", label: "Height", ty: PropType::Number, optional: false, help: "the space the divider takes; written only when it differs from thickness", binding: Some("height"), fields: &["height"],
        get: |p| json!(p.height), set: |p, v| { p.height = from("height", v)?; Ok(()) } },
    PropSpec { help: "the SizedBox around the divider; null for the parent's width", ..WIDTH },
    INDENT,
    END_INDENT,
];

/// "Line Style": Solid, Dashed, Dotted, Dash Dotted (right/divider; FFDividerLineStyle).
pub(super) const LINE_STYLE: Row = Row::Labeled("Line Style", "", Editor::Custom(line_style));
/// Color ⚙ | Thickness ⚙.
pub(super) const COLOR_THICKNESS: Row = Row::Columns([
    Cell::bound("Color", "color", VarType::Color, Editor::Color("color", "dc", "")),
    Cell::bound("Thickness", "border_width", VarType::Double, Editor::Number("thickness", "div-thickness")),
]);
/// Indent | End-Indent, both optional.
pub(super) const INDENTS: Row = Row::Columns([Cell::new("Indent", Editor::OptionalBox("indent", "div-indent")), Cell::new("End-Indent", Editor::OptionalBox("endIndent", "div-end"))]);

/// The Divider Properties section (right/divider): Line Style, Color | Thickness, Height | Width (Optional),
/// Indent | End-Indent.
static PANEL: [Row; 4] = [
    LINE_STYLE,
    COLOR_THICKNESS,
    Row::Columns([Cell::bound("Height", "height", VarType::Double, Editor::Number("height", "div-height")), Cell::new("Width (Optional)", Editor::OptionalBox("lineWidth", "div-width"))]),
    INDENTS,
];

fn line_style(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    let current = ctx.props.spec.get("line_style").filter(|l| LINE_STYLES.iter().any(|(label, _)| label == *l)).cloned().unwrap_or_else(|| "Solid".into());
    crate::right::dropdown(ui, &current, |ui| {
        for (label, _) in LINE_STYLES {
            if ui.selectable_label(current == *label, *label).clicked() {
                if *label == "Solid" { ctx.props.spec.remove("line_style"); } else { ctx.props.spec.insert("line_style".into(), label.to_string()); }
                ui.close();
            }
        }
    });
}

/// The Divider itself, in a SizedBox when it has a width.
/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5), with Material's `Divider.build`
/// (material/divider.dart): [SizedBox(width: lineWidth)] › SizedBox(height: height ?? 16) › Center ›
/// Container(height: thickness, margin: indent / endIndent, bottom border of the thickness). Unbounded across (in a
/// Row) it is 0 wide, as in the app. The styled (dashed, dotted) one takes the same room.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose::{self, ContainerSpec};
    use crate::layout::geom::Edges;
    use crate::layout::tree::{Border, BorderSide, Decoration};
    let p = &n.props;
    let f = &p.form;
    let thickness = p.border_width as f64;
    // No `height:` while it equals the thickness: Material 3's space, 16.
    let height = if p.bindings.contains_key("height") || p.height != p.border_width { p.height as f64 } else { 16.0 };
    let side = BorderSide::solid(thickness, cx.color(&p.color));
    let line = compose::container(&mut cx.tree, ContainerSpec {
        height: Some(thickness),
        margin: Some(Edges::ltrb(f.indent.unwrap_or(0.0) as f64, 0.0, f.end_indent.unwrap_or(0.0) as f64, 0.0)),
        decoration: Some(Decoration { border: Some(Border { bottom: side, ..Border::default() }), ..Decoration::default() }),
        ..ContainerSpec::default()
    });
    let centered = compose::center(&mut cx.tree, Some(line));
    let mut b = compose::sized_box(&mut cx.tree, None, Some(height), Some(centered));
    cx.tree.node_mut(b).origin.flutter = "Divider";
    if let Some(w) = f.line_width {
        b = compose::sized_box(&mut cx.tree, Some(w as f64), None, Some(b));
    }
    b
}

pub fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let f = &p.form;
    // round19/code/Divider.dart: no height while it equals the thickness.
    let divider = styled(p, "Divider", "StyledDivider", |c| {
        let mut divider = c.one_line()
            .arg_if(p.bindings.contains_key("height") || p.height != p.border_width, "height", || format!("{:.1}", g.number(p, "height", p.height)))
            .arg("thickness", format!("{:.1}", g.number(p, "border_width", p.border_width)));
        if let Some(v) = f.indent { divider = divider.arg("indent", format!("{v:.1}")); }
        if let Some(v) = f.end_indent { divider = divider.arg("endIndent", format!("{v:.1}")); }
        divider.arg("color", g.bound_color(p, "color", &p.color))
    });
    match f.line_width {
        Some(w) => Call::new("SizedBox").one_line().arg("width", format!("{w:.1}")).child_inline(divider),
        None => divider,
    }
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(Kind::Divider).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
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
        assert_eq!((n.props.border_width, n.props.form.end_indent, n.props.form.line_width, n.props.form.indent), (3.0, Some(12.5), Some(200.0), None));
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("SizedBox(width: 200.0, child: Divider(height: 2.0, thickness: 3.0, endIndent: 12.5, color: Color(0xFFFF5722))),"), "{code}");
        let unset = serde_json::json!({ "lineWidth": null });
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: unset }).unwrap();
        assert_eq!(p.pages[0].root.find(id).unwrap().props.form.line_width, None);
        // The stored `width` (a whole project.json from the agent holds it) stays that field.
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: serde_json::json!({ "width": 50.0 }) }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.width, n.props.form.line_width), (50.0, None));
    }

    /// A Line Style other than Solid (the four of FFDividerLineStyle) is stored, read by the agent, and exported as
    /// the styled_divider package's StyledDivider / StyledVerticalDivider with its lineStyle, its import and the
    /// package in the pubspec; Solid stays Flutter's Divider without the package.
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
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("StyledDivider(thickness: 2.0, color: FlutterFlowTheme.of(context).alternate, lineStyle: DividerLineStyle.dashed),"), "{code}");
        assert!(code.contains("child: StyledVerticalDivider(thickness: 2.0, color: FlutterFlowTheme.of(context).alternate, lineStyle: DividerLineStyle.dashdotted)),"), "{code}");
        assert!(code.contains("import 'package:styled_divider/styled_divider.dart';"), "{code}");
        assert!(crate::codegen::pubspec(&p).text.contains("  styled_divider: 1.0.6\n"));
        let mut stored = serde_json::Map::new();
        crate::widgets::agent_props(p.pages[0].root.find(id).unwrap(), &mut stored);
        assert_eq!(stored["lineStyle"], serde_json::json!("dashed"));
    }
}
