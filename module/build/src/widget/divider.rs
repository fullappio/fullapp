use crate::export::codegen::Gen;
use crate::core::dart::Call;
use crate::core::model::{Kind, Node, Project, WidgetProps};
use serde_json::json;
use super::{PropSpec, PropType, SpecValue, WidgetSpec, color_from, color_value, from, spec_prop};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Divider,
    label: "Divider",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "A horizontal line. Its height is the space it takes (the line sits in the middle); lineWidth puts it in a SizedBox of that width.",
    props: &PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e9a8}'),
    value: None,
    triggers: &[],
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
    p.height = 2.0;
    *p.border_width_mut() = 2.0;
    *p.color_mut() = ColorRef::theme("Alternate");
}

pub(super) const COLOR: PropSpec = PropSpec { name: "color", label: "Color", ty: PropType::Color, optional: true, help: "", binding: Some("color"), fields: &["color"],
    get: |p| color_value(p.color()), set: |p, v| { *p.color_mut() = color_from("color", v)?; Ok(()) }, ff: None, dart: None };

pub(super) const THICKNESS: PropSpec = PropSpec { name: "thickness", label: "Thickness", ty: PropType::Number, optional: false, help: "the line's thickness", binding: Some("border_width"), fields: &["border_width"],
    get: |p| json!(p.border_width()), set: |p, v| { *p.border_width_mut() = from("thickness", v)?; Ok(()) }, ff: None, dart: None };

pub(super) const WIDTH: PropSpec = PropSpec { name: "lineWidth", label: "Width", ty: PropType::Number, optional: true, help: "null for none", binding: None, fields: &["form.line_width"],
    get: |p| json!(p.form().line_width), set: |p, v| { p.form_mut().line_width = from("lineWidth", v)?; Ok(()) }, ff: None, dart: None };

pub(super) const INDENT: PropSpec = PropSpec { name: "indent", label: "Indent", ty: PropType::Number, optional: true, help: "space before the line; null for none", binding: None, fields: &["form.indent"],
    get: |p| json!(p.form().indent), set: |p, v| { p.form_mut().indent = from("indent", v)?; Ok(()) }, ff: None, dart: None };

pub(super) const END_INDENT: PropSpec = PropSpec { name: "endIndent", label: "End-Indent", ty: PropType::Number, optional: true, help: "space after the line; null for none", binding: None, fields: &["form.end_indent"],
    get: |p| json!(p.form().end_indent), set: |p, v| { p.form_mut().end_indent = from("endIndent", v)?; Ok(()) }, ff: None, dart: None };

pub(super) const LINE_STYLES: &[(&str, &str)] = &[("Solid", "solid"), ("Dashed", "dashed"), ("Dotted", "dotted"), ("Dash Dotted", "dashdotted")];

pub const STYLED_IMPORT: &str = "package:styled_divider/styled_divider.dart";

pub(super) const LINE_STYLE_PROP: PropSpec = spec_prop!("lineStyle", "Line Style", PropType::Choice(&["solid", "dashed", "dotted", "dashdotted"]), SpecValue::Choice(LINE_STYLES),
    "line_style", None, "null: solid; another style writes the styled_divider package's StyledDivider");

pub(super) fn line_style_name(p: &WidgetProps) -> &'static str {
    p.spec.get("line_style").and_then(|l| LINE_STYLES.iter().find(|(label, _)| label == l)).map_or("solid", |(_, name)| *name)
}

pub fn uses_styled_divider(project: &Project) -> bool {
    fn walk(n: &Node) -> bool { (matches!(n.kind, Kind::Divider | Kind::VerticalDivider) && line_style_name(&n.props) != "solid") || n.children.iter().any(walk) }
    project.roots().into_iter().any(walk)
}

pub fn dash_pattern(p: &WidgetProps) -> Option<Vec<f32>> {
    let units: &[f32] = match line_style_name(p) {
        "dotted" => &[1.0, 1.0],
        "dashed" => &[5.0, 2.0],
        "dashdotted" => &[3.0, 1.0, 1.0, 1.0],
        _ => return None,
    };
    let unit = p.border_width().max(1.0);
    Some(units.iter().map(|u| (u * unit).round()).collect())
}

pub(super) fn styled(p: &WidgetProps, name: &str, styled: &str, args: impl FnOnce(Call) -> Call) -> Call {
    match line_style_name(p) {
        "solid" => args(Call::new(name)),
        style => args(Call::new(styled)).arg("lineStyle", format!("DividerLineStyle.{style}")).import(STYLED_IMPORT),
    }
}

static PROPS: [PropSpec; 7] = [
    THICKNESS.with_dart("thickness"),
    COLOR.with_ff("divider.colorValue").with_dart("color"),
    LINE_STYLE_PROP,
    PropSpec { name: "height", label: "Height", ty: PropType::Number, optional: false, help: "the space the divider takes; written only when it differs from thickness", binding: Some("height"), fields: &["height"],
        get: |p| json!(p.height), set: |p, v| { p.height = from("height", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { help: "the SizedBox around the divider; null for the parent's width", ..WIDTH },
    INDENT.with_ff("divider.indentValue").with_dart("indent"),
    END_INDENT.with_ff("divider.endIndentValue").with_dart("endIndent"),
];

pub(crate) fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let f = p.form();
    let divider = styled(p, "Divider", "StyledDivider", |c| {
        let mut divider = c.one_line()
            .arg_if(p.bindings.contains_key("height") || p.height != p.border_width(), "height", || format!("{:.1}", g.number(p, "height", p.height)))
            .arg("thickness", format!("{:.1}", g.number(p, "border_width", p.border_width())));
        for (arg, key, value) in [("indent", "indent", f.indent), ("endIndent", "end_indent", f.end_indent)] {
            match crate::core::bindings::dart_value(g.project, p, key) {
                Some(v) => divider = divider.arg(arg, format!("({v}).toDouble()")),
                None => if let Some(v) = value { divider = divider.arg(arg, format!("{v:.1}")); },
            }
        }
        divider.arg("color", g.bound_color(p, "color", p.color()))
    });
    match (crate::core::bindings::dart_value(g.project, p, "line_width"), f.line_width) {
        (Some(v), _) => Call::new("SizedBox").one_line().arg("width", format!("({v}).toDouble()")).child_inline(divider),
        (None, Some(w)) => Call::new("SizedBox").one_line().arg("width", format!("{w:.1}")).child_inline(divider),
        (None, None) => divider,
    }
}
