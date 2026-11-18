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

/// The dashes and gaps of a line that isn't solid, in logical pixels: styled_divider's `_dashPattern` (1.0.6,
/// styled_divider.dart:335): units of the thickness (at least 1), rounded; dotted 1 1, dashed 5 2, dash-dotted 3 1 1 1.
pub fn dash_pattern(p: &Props) -> Option<Vec<f32>> {
    let units: &[f32] = match line_style_name(p) {
        "dotted" => &[1.0, 1.0],
        "dashed" => &[5.0, 2.0],
        "dashdotted" => &[3.0, 1.0, 1.0, 1.0],
        _ => return None,
    };
    let unit = p.border_width.max(1.0);
    Some(units.iter().map(|u| (u * unit).round()).collect())
}

/// The line of a Divider (horizontal) or VerticalDivider as the canvas draws it in `rect`: solid, the line through the
/// middle; a styled one (StyledDivider, `rect` its half-thick box: `build`), DottedDecoration's stroke along the box's
/// bottom (left) edge, the line's centre, in the dashes of `dash_pattern`.
pub fn paint_line(painter: &egui::Painter, rect: egui::Rect, horizontal: bool, stroke: egui::Stroke, p: &Props, scale: f32) {
    painter.extend(line_shapes(rect, horizontal, stroke, p, scale));
}

/// `paint_line`'s shapes.
fn line_shapes(rect: egui::Rect, horizontal: bool, stroke: egui::Stroke, p: &Props, scale: f32) -> Vec<egui::Shape> {
    use egui::pos2;
    let Some(pattern) = dash_pattern(p) else {
        let line = match horizontal {
            true => [pos2(rect.left(), rect.center().y), pos2(rect.right(), rect.center().y)],
            false => [pos2(rect.center().x, rect.top()), pos2(rect.center().x, rect.bottom())],
        };
        return vec![egui::Shape::line_segment(line, stroke)];
    };
    let line = match horizontal {
        true => [pos2(rect.left(), rect.bottom()), pos2(rect.right(), rect.bottom())],
        false => [pos2(rect.left(), rect.top()), pos2(rect.left(), rect.bottom())],
    };
    let dashes: Vec<f32> = pattern.iter().step_by(2).map(|d| d * scale).collect();
    let gaps: Vec<f32> = pattern.iter().skip(1).step_by(2).map(|g| g * scale).collect();
    egui::Shape::dashed_line_with_offset(&line, stroke, &dashes, &gaps, 0.0)
}

/// The line's Container: solid, Divider's (`height` / `width` the thickness, the indents as margin, the border on the
/// bottom / left edge); styled, styled_divider's (1.0.6, styled_divider.dart:299): half as thick, a margin of the other
/// half after it, its box painted with DottedDecoration's stroke along that edge (`layout::sketch`).
pub(super) fn line_box(cx: &mut crate::layout::BuildCx, n: &Node, horizontal: bool) -> crate::layout::BoxId {
    use crate::layout::compose::{self, ContainerSpec};
    use crate::layout::geom::Edges;
    use crate::layout::tree::{Border, BorderSide, Decoration};
    let p = &n.props;
    let f = &p.form;
    let thickness = p.border_width as f64;
    let (indent, end) = (f.indent.unwrap_or(0.0) as f64, f.end_indent.unwrap_or(0.0) as f64);
    if dash_pattern(p).is_none() {
        let side = BorderSide::solid(thickness, cx.color(&p.color));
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
    // The box inside the margin (the Container's ConstrainedBox) is the line's: DottedDecoration's stroke along its
    // bottom (left) edge, `thickness` wide, in the dashes of `dash_pattern` (`layout::sketch`, drawn by Skia).
    if let Some(&inner) = cx.tree.children(line).first() {
        use crate::layout::geom::{Offset, Rect};
        use crate::layout::sketch::{self, Cap, SketchPaint};
        let color = cx.color(&p.color);
        let dash: Option<Vec<f64>> = dash_pattern(p).map(|d| d.iter().map(|v| *v as f64).collect());
        let painter: sketch::SketchFn = std::rc::Rc::new(move |r: Rect| {
            let (a, b) = if horizontal { (Offset::new(r.x, r.bottom()), Offset::new(r.right(), r.bottom())) } else { (Offset::new(r.x, r.y), Offset::new(r.x, r.bottom())) };
            vec![sketch::line(a, b, SketchPaint::stroke(color, thickness, Cap::Butt).with_dash(dash.clone()))]
        });
        cx.special.insert(inner, crate::layout::build::Special::Sketch(painter));
    }
    line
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
/// Row) it is 0 wide, as in the app. The styled (dashed, dotted) one takes the same room, its line `line_box`'s.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose;
    let p = &n.props;
    let f = &p.form;
    // No `height:` while it equals the thickness: Material 3's space, 16.
    let height = if p.bindings.contains_key("height") || p.height != p.border_width { p.height as f64 } else { 16.0 };
    let line = line_box(cx, n, true);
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

    /// The canvas drew every line solid; a styled one (StyledDivider) is drawn as styled_divider 1.0.6 does: its
    /// dashes (5 2, 1 1, 3 1 1 1 times the thickness) along the edge of its half-thick box, the line's centre; the
    /// divider keeps its room (its outer box is the same as a solid one's).
    #[test]
    fn a_styled_line_is_drawn_dashed() {
        use egui::{pos2, Rect, Shape, Stroke, Color32};
        let mut p = Node::new(Kind::Divider).props;
        p.border_width = 2.0;
        let stroke = Stroke::new(2.0, Color32::BLACK);
        let rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(100.0, 1.0));
        let solid = super::line_shapes(rect, true, stroke, &p, 1.0);
        assert!(matches!(solid.as_slice(), [Shape::LineSegment { points, .. }] if points[0].y == 0.5 && points[1].x == 100.0));
        for (style, pattern, count) in [("Dashed", vec![10.0, 4.0], 8), ("Dotted", vec![2.0, 2.0], 25), ("Dash Dotted", vec![6.0, 2.0, 2.0, 2.0], 17)] {
            p.spec.insert("line_style".into(), style.into());
            assert_eq!(super::dash_pattern(&p), Some(pattern), "{style}");
            let shapes = super::line_shapes(rect, true, stroke, &p, 1.0);
            assert_eq!(shapes.len(), count, "{style}");
            assert!(shapes.iter().all(|s| matches!(s, Shape::LineSegment { points, .. } if points[0].y == 1.0)), "{style}");
        }
        // The room it takes: its outer box, as a solid one's.
        let mut project = Project::blank("Lines");
        let (mut solid, mut dashed) = (Node::new(Kind::Divider), Node::new(Kind::Divider));
        dashed.props.spec.insert("line_style".into(), "Dashed".into());
        solid.props.form.indent = Some(10.0);
        dashed.props.form.indent = Some(10.0);
        let ids = [solid.id, dashed.id];
        project.pages[0].root.children = vec![solid, dashed];
        let device = crate::screen::Device { name: "Lines", w: 240.0, h: 400.0, kind: crate::screen::DeviceKind::Desktop, island: false };
        let rows = crate::layout::dump::page_on(&project, &project.pages[0], &device).unwrap();
        let outer = |id: u64| rows.iter().find(|r| r.id == id && r.role == "outer").map(|r| (r.rect[2], r.rect[3])).unwrap();
        assert_eq!(outer(ids[0]), outer(ids[1]));
    }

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
