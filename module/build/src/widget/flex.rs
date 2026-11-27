use crate::export::codegen::Gen;
use crate::core::dart::Call;
use crate::core::model::{CrossAxis, Kind, MainAxis, Node, ScrollPhysics};
use serde_json::{Value, json};
use super::{PropSpec, PropType, WidgetSpec, from};

pub static ROW: WidgetSpec = WidgetSpec {
    kind: Kind::Row,
    label: "Row",
    new: new_row_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "Children side by side, from start to end. Main Axis Size is the Additional Properties field mainAxisSize.",
    props: &ROW_PROPS,
    rules: super::rules::row_column,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e90e}'),
    value: None,
    triggers: super::TAPS,
    advanced: super::flex::ADVANCED,
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::flex::unwritten,
    dart_new: &[],
};

fn new_row_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    *p.cross_axis_mut() = CrossAxis::Center;
}

pub static COLUMN: WidgetSpec = WidgetSpec {
    kind: Kind::Column,
    label: "Column",
    new: new_column_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "Children one under the other, from top to bottom. Main Axis Size is the Additional Properties field mainAxisSize.",
    props: &COLUMN_PROPS,
    rules: super::rules::row_column,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e90d}'),
    value: None,
    triggers: super::TAPS,
    advanced: super::flex::ADVANCED,
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::flex::unwritten,
    dart_new: &[],
};

fn new_column_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    *p.cross_axis_mut() = CrossAxis::Start;
}

pub static FLEX: WidgetSpec = WidgetSpec {
    kind: Kind::Flex,
    label: "Flex",
    new: new_flex_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "Children along a direction chosen by a value (a Row or a Column). Main Axis Size is the Additional Properties field mainAxisSize.",
    props: &FLEX_PROPS,
    rules: super::rules::row_column,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e9f2}'),
    value: None,
    triggers: super::TAPS,
    advanced: super::flex::FLEX_ADVANCED,
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_flex_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    *p.cross_axis_mut() = CrossAxis::Center;
}

const MAIN_AXES: [(MainAxis, &str); 6] = [(MainAxis::Start, "start"), (MainAxis::End, "end"), (MainAxis::Center, "center"),
    (MainAxis::SpaceBetween, "spaceBetween"), (MainAxis::SpaceAround, "spaceAround"), (MainAxis::SpaceEvenly, "spaceEvenly")];

const CROSS_AXES: [(CrossAxis, &str); 4] = [(CrossAxis::Start, "start"), (CrossAxis::End, "end"), (CrossAxis::Center, "center"), (CrossAxis::Stretch, "stretch")];

const MAIN_AXIS_NAMES: &[&str] = &["start", "end", "center", "spaceBetween", "spaceAround", "spaceEvenly"];

const CROSS_AXIS_NAMES: &[&str] = &["start", "end", "center", "stretch"];

const PHYSICS_NAMES: &[&str] = &["BouncingScrollPhysics", "ClampingScrollPhysics", "NeverScrollableScrollPhysics", "AlwaysScrollableScrollPhysics"];

const DIRECTION_NAMES: &[&str] = &["horizontal", "vertical"];

fn main_axis_name(m: MainAxis) -> &'static str {
    MAIN_AXES.iter().find(|(v, _)| *v == m).map_or("start", |(_, name)| *name)
}

fn cross_axis_name(c: CrossAxis) -> &'static str {
    CROSS_AXES.iter().find(|(v, _)| *v == c).map_or("start", |(_, name)| *name)
}

fn named<T: Copy>(prop: &str, table: &[(T, &str)], v: Value) -> Result<T, String> {
    let s: String = from(prop, v)?;
    table.iter().find(|(_, name)| *name == s).map(|(value, _)| *value)
        .ok_or_else(|| format!("\"{prop}\" is one of {}", table.iter().map(|(_, n)| *n).collect::<Vec<_>>().join(", ")))
}

const MAIN_AXIS_ALIGNMENT: PropSpec = PropSpec { name: "mainAxisAlignment", label: "Main Axis Alignment", ty: PropType::Choice(MAIN_AXIS_NAMES), optional: false,
    help: "the children along the main axis", binding: Some("main_axis"), fields: &["main_axis"],
    get: |p| json!(main_axis_name(p.main_axis())), set: |p, v| { *p.main_axis_mut() = named("mainAxisAlignment", &MAIN_AXES, v)?; Ok(()) }, ff: None, dart: None };

const CROSS_AXIS_ALIGNMENT: PropSpec = PropSpec { name: "crossAxisAlignment", label: "Cross Axis Alignment", ty: PropType::Choice(CROSS_AXIS_NAMES), optional: false,
    help: "the children across the main axis", binding: Some("cross_axis"), fields: &["cross_axis"],
    get: |p| json!(cross_axis_name(p.cross_axis())), set: |p, v| { *p.cross_axis_mut() = named("crossAxisAlignment", &CROSS_AXES, v)?; Ok(()) }, ff: None, dart: None };

const SCROLLABLE: PropSpec = PropSpec { name: "scrollable", label: "Scrollable", ty: PropType::Bool, optional: false,
    help: "in a SingleChildScrollView along the main axis; the panel refuses it while a child is Expanded / Flexible or a Spacer", binding: None,
    fields: &["scroll.scrollable"], get: |p| json!(p.scroll().scrollable), set: |p, v| { p.scroll_mut().scrollable = from("scrollable", v)?; Ok(()) }, ff: None, dart: None };

const PRIMARY: PropSpec = PropSpec { name: "primary", label: "Primary", ty: PropType::Bool, optional: false,
    help: "while scrollable, the scroll view is the primary one (false writes primary: false)", binding: None,
    fields: &["scroll.primary"], get: |p| json!(p.scroll().primary), set: |p, v| { p.scroll_mut().primary = from("primary", v)?; Ok(()) }, ff: None, dart: None };

const PHYSICS: PropSpec = PropSpec { name: "physics", label: "Scroll Physics", ty: PropType::Choice(PHYSICS_NAMES), optional: true,
    help: "while scrollable, the scroll view's physics; null for Flutter's", binding: None, fields: &["scroll.physics"],
    get: |p| p.scroll().physics.dart().map_or(Value::Null, |name| json!(name)),
    set: |p, v| {
        p.scroll_mut().physics = match v {
            Value::Null => ScrollPhysics::Unset,
            v => {
                let s: String = from("physics", v)?;
                ScrollPhysics::ALL.into_iter().find(|x| x.dart() == Some(s.as_str())).ok_or_else(|| format!("\"physics\" is one of {}, or null", PHYSICS_NAMES.join(", ")))?
            }
        };
        Ok(())
    }, ff: None, dart: None };

pub(super) const SPACING: PropSpec = PropSpec { name: "spacing", label: "Items Spacing", ty: PropType::Number, optional: false,
    help: "the space between two children", binding: Some("spacing"), fields: &["spacing"],
    get: |p| json!(p.spacing()), set: |p, v| { *p.spacing_mut() = from("spacing", v)?; Ok(()) }, ff: None, dart: None };

pub(super) const APPLY_TO_START_END: PropSpec = PropSpec { name: "applyToStartEnd", label: "Apply to Start & End", ty: PropType::Bool, optional: false,
    help: "the spacing before the first child and after the last too", binding: None, fields: &["list_view.apply_to_start_end"],
    get: |p| json!(p.list_view().apply_to_start_end), set: |p, v| { p.list_view_mut().apply_to_start_end = from("applyToStartEnd", v)?; Ok(()) }, ff: None, dart: None };

pub(super) const START_SPACING: PropSpec = PropSpec { name: "startSpacing", label: "Start Spacing", ty: PropType::Number, optional: true,
    help: "the space before the first child, while applyToStartEnd is off; null for none", binding: Some("start_spacing"), fields: &["list_view.start_spacing"],
    get: |p| json!(p.list_view().start_spacing), set: |p, v| { p.list_view_mut().start_spacing = from("startSpacing", v)?; Ok(()) }, ff: None, dart: None };

pub(super) const END_SPACING: PropSpec = PropSpec { name: "endSpacing", label: "End Spacing", ty: PropType::Number, optional: true,
    help: "the space after the last child, while applyToStartEnd is off; null for none", binding: Some("end_spacing"), fields: &["list_view.end_spacing"],
    get: |p| json!(p.list_view().end_spacing), set: |p, v| { p.list_view_mut().end_spacing = from("endSpacing", v)?; Ok(()) }, ff: None, dart: None };

const INTRINSIC_HEIGHT: PropSpec = PropSpec { name: "intrinsicHeight", label: "Use Intrinsic Height", ty: PropType::Bool, optional: false,
    help: "in an IntrinsicHeight: every child as tall as the tallest (expensive)", binding: None, fields: &["scroll.intrinsic"],
    get: |p| json!(p.scroll().intrinsic), set: |p, v| { p.scroll_mut().intrinsic = from("intrinsicHeight", v)?; Ok(()) }, ff: None, dart: None };

const INTRINSIC_WIDTH: PropSpec = PropSpec { name: "intrinsicWidth", label: "Use Intrinsic Width", ty: PropType::Bool, optional: false,
    help: "in an IntrinsicWidth: every child as wide as the widest (expensive)", binding: None, fields: &["scroll.intrinsic"],
    get: |p| json!(p.scroll().intrinsic), set: |p, v| { p.scroll_mut().intrinsic = from("intrinsicWidth", v)?; Ok(()) }, ff: None, dart: None };

static ROW_PROPS: [PropSpec; 9] = [MAIN_AXIS_ALIGNMENT, CROSS_AXIS_ALIGNMENT, SCROLLABLE.with_ff("row.scrollable"), PHYSICS, SPACING.with_ff("row.listSpacing.spacingValue"), APPLY_TO_START_END.with_ff("row.listSpacing.applyStartEndSpace"), START_SPACING.with_ff("row.listSpacing.startSpacingValue"), END_SPACING.with_ff("row.listSpacing.endSpacingValue"), INTRINSIC_HEIGHT];

static COLUMN_PROPS: [PropSpec; 10] = [MAIN_AXIS_ALIGNMENT, CROSS_AXIS_ALIGNMENT, SCROLLABLE.with_ff("column.scrollable"), PRIMARY, PHYSICS, SPACING.with_ff("column.listSpacing.spacingValue"), APPLY_TO_START_END.with_ff("column.listSpacing.applyStartEndSpace"), START_SPACING.with_ff("column.listSpacing.startSpacingValue"), END_SPACING.with_ff("column.listSpacing.endSpacingValue"), INTRINSIC_WIDTH];

static FLEX_PROPS: [PropSpec; 9] = [
    PropSpec { name: "direction", label: "Is Horizontal", ty: PropType::Choice(DIRECTION_NAMES), optional: false, help: "the main axis; a variable (⚙) sets it from a condition",
        binding: Some("flex_horizontal"), fields: &["flex_horizontal"],
        get: |p| json!(DIRECTION_NAMES[usize::from(!p.flex_horizontal())]),
        set: |p, v| { *p.flex_horizontal_mut() = named("direction", &[(true, "horizontal"), (false, "vertical")], v)?; Ok(()) }, ff: None, dart: None },
    MAIN_AXIS_ALIGNMENT, CROSS_AXIS_ALIGNMENT, SCROLLABLE, PHYSICS, SPACING,
    PropSpec { help: "the spacing before the first child and after the last too; a Flex doesn't export it", ..APPLY_TO_START_END },
    PropSpec { help: "the space before the first child, while applyToStartEnd is off; null for none; a Flex doesn't export it", ..START_SPACING },
    PropSpec { help: "the space after the last child, while applyToStartEnd is off; null for none; a Flex doesn't export it", ..END_SPACING },
];

fn enum_from_text(ty: &str, variable: &str, panel: &str) -> String {
    format!("{ty}.values.firstWhere((e) => e.name.toLowerCase() == ({variable}).toString().replaceAll(' ', '').toLowerCase(), orElse: () => {panel})")
}

fn bare(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let project = g.project;
    let horizontal = crate::core::model::lays_out_horizontally(n);
    let axis = if horizontal { "width" } else { "height" };
    let mut c = match n.kind {
        Kind::Flex => Call::new("Flex").arg("direction", match crate::core::bindings::dart_value(project, p, "flex_horizontal") {
            Some(condition) => format!("({condition}) ? Axis.horizontal : Axis.vertical"),
            None => if horizontal { "Axis.horizontal".into() } else { "Axis.vertical".into() },
        }),
        Kind::Row => Call::new("Row"),
        _ => Call::new("Column"),
    };
    let min = super::field::of(n).get("mainAxisSize").is_some_and(|i| i.value == "min");
    let setting = |key: &str, ty: &str, panel: String| match crate::core::bindings::dart_value(project, p, key) {
        Some(variable) => enum_from_text(ty, &variable, &panel),
        None => panel,
    };
    c = c.arg("mainAxisSize", setting("main_axis_size", "MainAxisSize", if min { "MainAxisSize.min".into() } else { "MainAxisSize.max".into() }))
        .arg("mainAxisAlignment", setting("main_axis", "MainAxisAlignment", format!("MainAxisAlignment.{}", main_axis_name(p.main_axis()))))
        .arg("crossAxisAlignment", setting("cross_axis", "CrossAxisAlignment", format!("CrossAxisAlignment.{}", cross_axis_name(p.cross_axis()))));
    let sep = (p.spacing() > 0.0 || p.bindings.contains_key("spacing")).then(|| format!("SizedBox({axis}: {:.1})", g.number(p, "spacing", p.spacing())));
    let (lead, trail) = crate::core::model::list_padding(project, n);
    let mut ends = String::new();
    let lead_var = crate::core::bindings::dart_value(project, p, "start_spacing").filter(|_| !p.list_view().apply_to_start_end).map(|v| format!("({v}).toDouble()"));
    let trail_var = crate::core::bindings::dart_value(project, p, "end_spacing").filter(|_| !p.list_view().apply_to_start_end).map(|v| format!("({v}).toDouble()"));
    if let Some(v) = lead_var { ends.push_str(&format!(".addToStart(SizedBox({axis}: {v}))")); } else if lead > 0.0 { ends.push_str(&format!(".addToStart(SizedBox({axis}: {lead:.1}))")); }
    if let Some(v) = trail_var { ends.push_str(&format!(".addToEnd(SizedBox({axis}: {v}))")); } else if trail > 0.0 { ends.push_str(&format!(".addToEnd(SizedBox({axis}: {trail:.1}))")); }
    let children = if ends.is_empty() || n.inspector.dynamic.is_some() { g.children_block(n, ind, sep) } else { g.children_block_ends(n, ind, sep, &ends) };
    c.children(children)
}

pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let sc = n.props.scroll();
    let intrinsic = sc.intrinsic && n.kind != Kind::Flex;
    let at = if sc.scrollable { ind + 2 } else { ind };
    let mut c = bare(g, n, at + usize::from(intrinsic));
    if intrinsic {
        c = Call::new(if n.kind == Kind::Row { "IntrinsicHeight" } else { "IntrinsicWidth" }).child_inline(c);
    }
    if !sc.scrollable {
        return c;
    }
    let mut scroll = Call::new("SingleChildScrollView")
        .arg_if(crate::core::model::lays_out_horizontally(n), "scrollDirection", || "Axis.horizontal".into())
        .arg_if(n.kind == Kind::Column && !sc.primary, "primary", || "false".into());
    if let Some(physics) = sc.physics.dart() {
        scroll = scroll.arg("physics", format!("const {physics}()"));
    }
    scroll
        .arg_if(crate::action::scroll_targets(g.project).contains(&n.id.to_string()), "controller", || crate::export::codegen::scroll_controller(n.id))
        .child_line(c)
}

pub const FLEX_ADVANCED: &[super::Field] = &[super::Field::new("mainAxisSize", "Main Axis Size", crate::core::model::VarType::String, "max", &["min", "max"], "MainAxisSize")];

pub const ADVANCED: &[super::Field] = &[
    super::Field::new("mainAxisSize", "Main Axis Size", crate::core::model::VarType::String, "max", &["min", "max"], "MainAxisSize"),
    super::Field::new("textDirection", "Text Direction", crate::core::model::VarType::String, "ltr", &["ltr", "rtl"], "TextDirection"),
    super::Field::new("verticalDirection", "Vertical Direction", crate::core::model::VarType::String, "down", &["down", "up"], "VerticalDirection"),
];

pub fn unwritten(n: &crate::core::model::Node, setting: &str) -> Option<&'static str> {
    (setting.ends_with(".primary") && !n.props.scroll().scrollable)
        .then_some("the measured Column or Row doesn't scroll: primary is a scroll view's, FlutterFlow writes none")
}

#[cfg(test)]
mod export_bug_tests {
    use crate::core::model::{Kind, Node, Project, VarType};

    fn bound(kind: Kind, keys: &[&str]) -> Node {
        let mut n = Node::new(kind);
        n.children.push(Node::new(Kind::Text));
        for key in keys {
            n.props.bindings.insert(key.to_string(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "setting", "ty": "String" })).unwrap());
        }
        n
    }

    #[test]
    fn axis_settings_from_a_text_variable_are_read_as_their_enum() {
        let n = bound(Kind::Column, &["main_axis_size", "main_axis", "cross_axis"]);
        let code = crate::export::codegen::widget_code(&Project::blank("Axis"), &n);
        for (ty, panel) in [("MainAxisSize", "MainAxisSize.max"), ("MainAxisAlignment", "MainAxisAlignment.start"), ("CrossAxisAlignment", "CrossAxisAlignment.start")] {
            assert!(code.contains(&format!("{ty}.values.firstWhere((e) => e.name.toLowerCase() == (AppState.instance.setting).toString().replaceAll(' ', '').toLowerCase(), orElse: () => {panel}),")), "{ty}:\n{code}");
        }
    }

    #[test]
    fn flex_spacing_at_the_ends_is_exported() {
        let mut flex = Node::new(Kind::Flex);
        flex.children.push(Node::new(Kind::Text));
        *flex.props.spacing_mut() = 6.0;
        flex.props.list_view_mut().start_spacing = Some(10.0);
        flex.props.list_view_mut().end_spacing = Some(2.5);
        let code = crate::export::codegen::widget_code(&Project::blank("Flex"), &flex);
        assert!(code.contains(".divide(SizedBox(height: 6.0)).addToStart(SizedBox(height: 10.0)).addToEnd(SizedBox(height: 2.5)),"), "{code}");
        let mut row = bound(Kind::Row, &[]);
        for key in ["start_spacing", "end_spacing"] {
            row.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "gap", "ty": "Integer" })).unwrap());
        }
        let code = crate::export::codegen::widget_code(&Project::blank("Row"), &row);
        assert!(code.contains(".addToStart(SizedBox(width: (AppState.instance.gap).toDouble())).addToEnd(SizedBox(width: (AppState.instance.gap).toDouble())),"), "{code}");
    }

    #[test]
    fn main_axis_size_min_is_written_once() {
        for kind in [Kind::Row, Kind::Column, Kind::Flex] {
            let mut n = Node::new(kind);
            n.children.push(Node::new(Kind::Text));
            crate::widget::field::set_value(&mut n.props, "mainAxisSize", "min");
            let code = crate::export::codegen::widget_code(&Project::blank("Axis"), &n);
            assert_eq!(code.matches("mainAxisSize:").count(), 1, "{kind:?}:\n{code}");
            assert!(code.contains("mainAxisSize: MainAxisSize.min,"), "{kind:?}:\n{code}");
        }
    }
}
