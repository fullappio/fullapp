use crate::core::bindings::BindingDart;
use crate::export::codegen::{Gen, scroll_controller};
use crate::core::dart::Call;
use crate::core::model::{Kind, Node, VarType};
use serde_json::json;
use super::{PropSpec, PropType, WidgetSpec, from};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::GridView,
    label: "GridView",
    new: new_props,
    children: Vec::new,
    dropped: super::grid_view::palette_defaults,
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "Its children in a fixed number of columns (crossAxisCount), each of the same aspect ratio; its children may be generated from a list. Axis, Shrink Wrap, Primary and Scroll Physics are the Additional Properties fields scrollDirection (vertical / horizontal; the panel's Is Horizontal, whose ⚙ is the binding scroll_horizontal), shrinkWrap, primary and physics (a ScrollPhysics class or Default).",
    props: &PROPS,
    rules: super::rules::multi_child,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e90b}'),
    value: None,
    triggers: super::TAPS,
    advanced: &super::list_view::ADVANCED,
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    *p.columns_mut() = 2;
    *p.spacing_mut() = 10.0;
    *p.aspect_mut() = 1.0;
    p.flex = 1;
}

pub(super) const CROSS_AXIS_COUNT: PropSpec = PropSpec { name: "crossAxisCount", label: "Cross Axis Count", ty: PropType::Integer, optional: false,
    help: "the number of columns (rows on a horizontal grid); the panel keeps it at 1 or more", binding: Some("columns"), fields: &["columns"],
    get: |p| json!(p.columns()), set: |p, v| { *p.columns_mut() = from("crossAxisCount", v)?; Ok(()) }, ff: None, dart: None };

pub(super) const CROSS_AXIS_SPACING: PropSpec = PropSpec { name: "crossAxisSpacing", label: "Cross Axis Spacing", ty: PropType::Number, optional: false,
    help: "the space between two columns (rows on a horizontal grid)", binding: Some("spacing"), fields: &["spacing"],
    get: |p| json!(p.spacing()), set: |p, v| { *p.spacing_mut() = from("crossAxisSpacing", v)?; Ok(()) }, ff: None, dart: None };

pub(super) const MAIN_AXIS_SPACING: PropSpec = PropSpec { name: "mainAxisSpacing", label: "Main Axis Spacing", ty: PropType::Number, optional: true,
    help: "the space between two rows (columns on a horizontal grid); null: crossAxisSpacing", binding: Some("main_spacing"), fields: &["form.main_spacing"],
    get: |p| json!(p.form().main_spacing), set: |p, v| { p.form_mut().main_spacing = from("mainAxisSpacing", v)?; Ok(()) }, ff: None, dart: None };

static PROPS: [PropSpec; 6] = [
    CROSS_AXIS_COUNT,
    CROSS_AXIS_SPACING.with_ff("gridView.crossAxisSpacingValue").with_dart("crossAxisSpacing"),
    MAIN_AXIS_SPACING.with_ff("gridView.mainAxisSpacingValue").with_dart("mainAxisSpacing"),
    PropSpec { name: "childAspectRatio", label: "Child Aspect Ratio", ty: PropType::Number, optional: false,
        help: "each child's width over its height (along the cross axis over the main axis)", binding: Some("aspect"), fields: &["aspect"],
        get: |p| json!(p.aspect()), set: |p, v| { *p.aspect_mut() = from("childAspectRatio", v)?; Ok(()) }, ff: Some("gridView.childAspectRatioValue"), dart: Some("childAspectRatio") },
    PropSpec { help: "the grid's padding before its first row (column on a horizontal grid); null for none", ..super::flex::START_SPACING },
    PropSpec { help: "the grid's padding after its last row (column on a horizontal grid); null for none", ..super::flex::END_SPACING },
];

pub fn palette_defaults(node: &mut Node) {
    *node.props.columns_mut() = 3;
    node.props.flex = 1;
    node.props.flexible = false;
    for (key, value) in [("shrinkWrap", "false"), ("primary", "true")] {
        crate::widget::field::write(&mut node.props, key, crate::core::bindings::Input::literal(VarType::Boolean, value));
    }
}

fn scroll_arguments(project: &crate::core::model::Project, n: &Node) -> Vec<(&'static str, String)> {
    let fields = super::field::of(n);
    let field = |key: &str, default: bool| match fields.get(key) {
        Some(i) => i.variable.as_ref().map(|b| b.dart(project)).unwrap_or_else(|| (i.value == "true").to_string()),
        None => default.to_string(),
    };
    let horizontal = fields.get("scrollDirection").is_some_and(|i| i.value == "horizontal");
    let direction = match crate::core::bindings::dart_value(project, &n.props, "scroll_horizontal") {
        Some(v) => Some(format!("({v}) ? Axis.horizontal : Axis.vertical")),
        None => horizontal.then(|| "Axis.horizontal".to_string()),
    };
    let primary = field("primary", false);
    let physics = fields.get("physics").map(|i| i.value.clone()).filter(|v| !v.is_empty() && v != "Default");
    let mut arguments = vec![];
    if let Some(direction) = direction { arguments.push(("scrollDirection", direction)); }
    arguments.push(("shrinkWrap", field("shrinkWrap", true)));
    if primary != "false" { arguments.push(("primary", primary)); }
    if let Some(physics) = physics { arguments.push(("physics", format!("const {physics}()"))); }
    arguments
}

pub fn writes_field(project: &crate::core::model::Project, n: &Node, key: &str) -> bool {
    scroll_arguments(project, n).iter().any(|(k, _)| *k == key)
}

pub(crate) fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let (lead_v, trail_v) = (p.list_view().start_spacing.unwrap_or(0.0), p.list_view().end_spacing.unwrap_or(0.0));
    let horizontal = crate::widget::field::of(&n).get("scrollDirection").is_some_and(|i| i.value == "horizontal");
    let lead = format!("{:.1}", g.number(p, "start_spacing", lead_v));
    let trail = format!("{:.1}", g.number(p, "end_spacing", trail_v));
    let padding = if lead_v > 0.0 || trail_v > 0.0 || p.bindings.contains_key("start_spacing") || p.bindings.contains_key("end_spacing") {
        let across = format!("EdgeInsets.fromLTRB({lead}, 0, {trail}, 0)");
        let down = format!("EdgeInsets.fromLTRB(0, {lead}, 0, {trail})");
        match crate::core::bindings::dart_value(g.project, p, "scroll_horizontal") {
            Some(v) => format!("({v}) ? {across} : {down}"),
            None if horizontal => across,
            None => down,
        }
    } else {
        "EdgeInsets.zero".to_string()
    };
    let delegate = format!("SliverGridDelegateWithFixedCrossAxisCount(crossAxisCount: {}, crossAxisSpacing: {:.1}, mainAxisSpacing: {:.1}, childAspectRatio: {:.2})",
        g.number(p, "columns", p.columns()), g.number(p, "spacing", p.spacing()), g.number(p, "main_spacing", p.form().main_spacing.unwrap_or(p.spacing())), g.number(p, "aspect", p.aspect()));
    let mut c = Call::new("GridView")
        .arg_if(crate::action::scroll_targets(g.project).contains(&n.id.to_string()), "controller", || scroll_controller(n.id))
        .arg("padding", padding)
        .arg("gridDelegate", delegate);
    for (key, value) in scroll_arguments(g.project, n) {
        c = c.arg(key, value);
    }
    c.children(g.children_block(n, ind, None))
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project, VarType};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::GridView).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["crossAxisCount"]["default"], json!(2));
        assert_eq!(props["crossAxisCount"]["type"], json!("integer"));
        assert_eq!(props["crossAxisCount"]["bindable"], json!("columns"));
        assert_eq!(props["crossAxisSpacing"]["default"], json!(10.0));
        assert_eq!(props["crossAxisSpacing"]["bindable"], json!("spacing"));
        assert_eq!(props["mainAxisSpacing"]["default"], Value::Null);
        assert_eq!(props["mainAxisSpacing"]["nullable"], json!(true));
        assert_eq!(props["mainAxisSpacing"]["bindable"], json!("main_spacing"));
        assert_eq!(props["childAspectRatio"]["default"], json!(1.0));
        assert_eq!(props["childAspectRatio"]["bindable"], json!("aspect"));
        assert_eq!(props["startSpacing"]["bindable"], json!("start_spacing"));
        assert_eq!(props["endSpacing"]["default"], Value::Null);
        let description = schema["description"].as_str().unwrap();
        for field in ["scrollDirection", "shrinkWrap", "primary", "physics", "scroll_horizontal"] {
            assert!(description.contains(field), "{field}");
        }
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Grids");
        let grid = Node::new(Kind::GridView).kids(vec![Node::new(Kind::Text), Node::new(Kind::Text)]);
        let id = grid.id;
        p.pages[0].root.children.push(grid);
        let set = |p: &mut Project, props: serde_json::Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "crossAxisCount": 3, "crossAxisSpacing": 4.5, "mainAxisSpacing": 6, "childAspectRatio": 1.5, "startSpacing": 16, "endSpacing": 8 })).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.columns(), n.props.spacing(), n.props.form().main_spacing, n.props.aspect()), (3, 4.5, Some(6.0), 1.5));
        assert_eq!((n.props.list_view().start_spacing, n.props.list_view().end_spacing), (Some(16.0), Some(8.0)));
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("padding: EdgeInsets.fromLTRB(0, 16.0, 0, 8.0),"), "{code}");
        assert!(code.contains("gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(crossAxisCount: 3, crossAxisSpacing: 4.5, mainAxisSpacing: 6.0, childAspectRatio: 1.50),"), "{code}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["crossAxisCount"], &view["props"]["mainAxisSpacing"], &view["props"]["childAspectRatio"]), (&json!(3), &json!(6.0), &json!(1.5)));
        for stored in ["columns", "spacing", "aspect", "form", "list_view"] {
            assert!(!view["props"].as_object().unwrap().contains_key(stored), "{stored}: {view}");
        }
        set(&mut p, json!({ "mainAxisSpacing": null })).unwrap();
        assert_eq!(p.pages[0].root.find(id).unwrap().props.form().main_spacing, None);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("crossAxisSpacing: 4.5, mainAxisSpacing: 4.5,"), "{code}");
        crate::widget::field::write(&mut p.pages[0].root.find_mut(id).unwrap().props, "physics", crate::core::bindings::Input::literal(VarType::String, "NeverScrollableScrollPhysics"));
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("physics: const NeverScrollableScrollPhysics(),"), "{code}");
        let e = set(&mut p, json!({ "crossAxisCount": "three" })).unwrap_err();
        assert!(e.contains("\"crossAxisCount\" can't be \"three\""), "{e}");
    }

    #[test]
    fn the_end_spacing_follows_the_bound_axis() {
        let mut p = Project::blank("Grids");
        p.app_state.push(crate::core::model::Variable::new("flag", VarType::Boolean, "true"));
        let mut grid = Node::new(Kind::GridView).kids(vec![Node::new(Kind::Text)]);
        grid.props.list_view_mut().start_spacing = Some(16.0);
        grid.props.list_view_mut().end_spacing = Some(8.0);
        grid.props.bindings.insert("scroll_horizontal".into(), serde_json::from_value(json!({ "source": "AppState", "name": "flag", "ty": "Boolean" })).unwrap());
        p.pages[0].root.children.push(grid);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("padding: (flag) ? EdgeInsets.fromLTRB(16.0, 0, 8.0, 0) : EdgeInsets.fromLTRB(0, 16.0, 0, 8.0),"), "{code}");
        assert!(code.contains("scrollDirection: (flag) ? Axis.horizontal : Axis.vertical,"), "{code}");
    }
}
