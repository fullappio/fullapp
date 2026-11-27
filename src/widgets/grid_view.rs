//! GridView in the widget registry (PLAN_MIGRATION.md, phase 4, family 4): its children in a fixed number of columns
//! (`GridView(` with a SliverGridDelegateWithFixedCrossAxisCount, right/strips/gridview). Its children may be
//! generated from a list (crate::inspector's Generate Dynamic Children); the backend query around it (BackendQuery,
//! infinite scroll) is a wrapper of `Gen::node_inner`, as for every widget. A Scroll To action gives it a controller.
//!
//! Axis, Shrink Wrap, Primary and Scroll Physics aren't props: they are the Additional Properties fields
//! "scrollDirection", "shrinkWrap", "primary" and "physics" of the widget's inspector, ListView's table
//! (`list_view::ADVANCED`, its Scroll Physics dropdown `list_view::physics_choice`); the panel shows Axis as Is
//! Horizontal, with a ⚙ (binding "scroll_horizontal"), and Shrink Wrap and Primary with a ⚙ of their own (the field's
//! variable). Start / End Spacing are Row's, Column's and ListView's props (crate::widgets::flex); the grid's padding
//! along its axis.
//!
//! The code writes scrollDirection, shrinkWrap, primary and physics itself (`scroll_arguments`), and
//! `inspector::apply_advanced` doesn't add again a field the GridView wrote (`writes_field`): each is written once.

use crate::bindings::BindingDart;
use super::panel::{Cell, Editor, PanelCtx, Row};
use super::{from, PropSpec, PropType, WidgetSpec};
use crate::codegen::{scroll_controller, Gen};
use crate::dart::Call;
use crate::model::{Kind, Node, VarType};
use crate::right::{field_switch_bound, number_box, toggle, value_box};
use egui::Ui;
use serde_json::json;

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
    panel: &PANEL,
    sections: &[],
    build: Some(build),
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e90b}'),
    value: None,
    triggers: super::TAPS,
    advanced: &super::list_view::ADVANCED,
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    *p.columns_mut() = 2;
    *p.spacing_mut() = 10.0;
    *p.aspect_mut() = 1.0;
    // Exported in Expanded when added to a page (round19/code, round20/code/DataTable.dart).
    p.flex = 1;
}

/// The number of columns (or rows on a horizontal grid): `columns`, shared with StaggeredView. Not `columns`: a
/// PinCode's length is that stored field too, the Flutter name says what it is here.
pub(super) const CROSS_AXIS_COUNT: PropSpec = PropSpec { name: "crossAxisCount", label: "Cross Axis Count", ty: PropType::Integer, optional: false,
    help: "the number of columns (rows on a horizontal grid); the panel keeps it at 1 or more", binding: Some("columns"), fields: &["columns"],
    get: |p| json!(p.columns()), set: |p, v| { *p.columns_mut() = from("crossAxisCount", v)?; Ok(()) }, ff: None, dart: None };

/// The space between two columns: `spacing` (not `spacing`, whose meaning is the space between two items of a Row).
pub(super) const CROSS_AXIS_SPACING: PropSpec = PropSpec { name: "crossAxisSpacing", label: "Cross Axis Spacing", ty: PropType::Number, optional: false,
    help: "the space between two columns (rows on a horizontal grid)", binding: Some("spacing"), fields: &["spacing"],
    get: |p| json!(p.spacing()), set: |p, v| { *p.spacing_mut() = from("crossAxisSpacing", v)?; Ok(()) }, ff: None, dart: None };

/// The space between two rows: `form.main_spacing`, null while it follows crossAxisSpacing.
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

/// Start | End Spacing ⚙, each in a box that stays empty while unset (`salt` the boxes' ids): a GridView's, a
/// StaggeredView's.
pub(super) const fn ends(start: &'static str, end: &'static str) -> Row {
    Row::Columns([
        Cell::bound("Start Spacing", "start_spacing", VarType::Double, Editor::OptionalBox("startSpacing", start)),
        Cell::bound("End Spacing", "end_spacing", VarType::Double, Editor::OptionalBox("endSpacing", end)),
    ])
}

/// The GridView Properties section (08-gridview): Is Horizontal ⚙, Cross Axis Count ⚙ | Cross Axis Spacing ⚙, Main
/// Axis Spacing ⚙ | Child Aspect Ratio ⚙, Start | End Spacing ⚙, Shrink Wrap ⚙, Primary ⚙, Scroll Physics; drawn at the
/// original's pixels by crate::layout_props::grid_view.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(crate::layout_props::grid_view))];

/// What the palette's tile gives a new GridView (08-gridview/01-ajout): 3 columns, Shrink Wrap off, Primary on,
/// Expanded in its Row / Column.
pub fn palette_defaults(node: &mut Node) {
    *node.props.columns_mut() = 3;
    node.props.flex = 1;
    node.props.flexible = false;
    for (key, value) in [("shrinkWrap", "false"), ("primary", "true")] {
        node.inspector.widget_fields.insert(key.into(), crate::bindings::Input::literal(VarType::Boolean, value));
    }
}

/// Is Horizontal ⚙: the Additional Properties field "scrollDirection" (horizontal / vertical), its ⚙ the binding
/// "scroll_horizontal".
fn is_horizontal(ui: &mut Ui, ctx: &mut PanelCtx) {
    let fields = &mut *ctx.fields;
    let mut horizontal = fields.get("scrollDirection").is_some_and(|i| i.value == "horizontal");
    let before = horizontal;
    crate::bindings::row_inline(ui, "Is Horizontal", ctx.id, "scroll_horizontal", VarType::Boolean, ctx.bindings, ctx.choices, |ui| { toggle(ui, &mut horizontal); });
    if horizontal != before {
        fields.insert("scrollDirection".into(), crate::bindings::Input::literal(VarType::String, if horizontal { "horizontal" } else { "vertical" }));
    }
}

/// Cross Axis Count ⚙ (a whole number, as the original shows it: "3"; 1 or more) | Cross Axis Spacing ⚙.
fn count_and_cross_spacing(ui: &mut Ui, ctx: &mut PanelCtx) {
    let id = ctx.id;
    let (b, ch) = (&mut *ctx.bindings, ctx.choices);
    let p = &mut *ctx.props;
    // Edited as copies (two of the kind's values at once), written back when changed.
    let (mut columns_v, mut spacing_v) = (p.columns(), p.spacing());
    let (columns, spacing) = (&mut columns_v, &mut spacing_v);
    ui.columns(2, |cols| {
        let mut count = *columns as i64;
        crate::bindings::row_keyed(&mut cols[0], "Cross Axis Count", id, "columns", VarType::Integer, b, ch, |ui| { if number_box(ui, ("grid-count", id), &mut count) { *columns = count.max(1) as _; } });
        crate::bindings::row_keyed(&mut cols[1], "Cross Axis Spacing", id, "spacing", VarType::Double, b, ch, |ui| { value_box(ui, ("grid-cross", id), spacing); });
    });
    if columns_v != p.columns() { *p.columns_mut() = columns_v; }
    if spacing_v != p.spacing() { *p.spacing_mut() = spacing_v; }
}

/// Main Axis Spacing ⚙ (the cross one while unset, stored once typed) | Child Aspect Ratio ⚙.
fn main_spacing_and_ratio(ui: &mut Ui, ctx: &mut PanelCtx) {
    let id = ctx.id;
    let (b, ch) = (&mut *ctx.bindings, ctx.choices);
    let p = &mut *ctx.props;
    let (mut main_spacing, mut aspect_v, spacing) = (p.form().main_spacing, p.aspect(), p.spacing());
    let aspect = &mut aspect_v;
    ui.columns(2, |cols| {
        let mut main = main_spacing.unwrap_or(spacing);
        crate::bindings::row_keyed(&mut cols[0], "Main Axis Spacing", id, "main_spacing", VarType::Double, b, ch, |ui| { if value_box(ui, ("grid-main", id), &mut main) { main_spacing = Some(main); } });
        crate::bindings::row_keyed(&mut cols[1], "Child Aspect Ratio", id, "aspect", VarType::Double, b, ch, |ui| { value_box(ui, ("grid-ratio", id), aspect); });
    });
    if main_spacing != p.form().main_spacing { p.form_mut().main_spacing = main_spacing; }
    if aspect_v != p.aspect() { *p.aspect_mut() = aspect_v; }
}

/// Shrink Wrap ⚙ (on unless set) and Primary ⚙: Additional Properties fields, the ⚙ their variable.
fn scroll_fields(ui: &mut Ui, ctx: &mut PanelCtx) {
    field_switch_bound(ui, ctx.id, ctx.fields, "shrinkWrap", "Shrink Wrap", true, ctx.choices);
    field_switch_bound(ui, ctx.id, ctx.fields, "primary", "Primary", false, ctx.choices);
}

/// Is Horizontal (or its variable: binding "scroll_horizontal"), Shrink Wrap and Primary (each possibly the field's
/// variable) and Scroll Physics, as the GridView writes them: scrollDirection when horizontal or bound, shrinkWrap
/// always (true while unset), primary unless false, physics unless Default.
fn scroll_arguments(project: &crate::model::Project, n: &Node) -> Vec<(&'static str, String)> {
    let fields = &n.inspector.widget_fields;
    let field = |key: &str, default: bool| match fields.get(key) {
        Some(i) => i.variable.as_ref().map(|b| b.dart(project)).unwrap_or_else(|| (i.value == "true").to_string()),
        None => default.to_string(),
    };
    let horizontal = fields.get("scrollDirection").is_some_and(|i| i.value == "horizontal");
    let direction = match crate::bindings::dart_value(project, &n.props, "scroll_horizontal") {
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

/// Whether the GridView writes the Additional Properties field `key` itself (`scroll_arguments`): `apply_advanced`
/// doesn't add it again (Dart refuses an argument twice). Axis set to vertical and Primary set to false aren't
/// written by the GridView: the field still adds them.
pub fn writes_field(project: &crate::model::Project, n: &Node, key: &str) -> bool {
    scroll_arguments(project, n).iter().any(|(k, _)| *k == key)
}

/// `GridView(`: its controller when a Scroll To action moves it, its padding (Start / End Spacing or their variables
/// along its axis, else `EdgeInsets.zero`), the delegate (count, spacings and aspect ratio, each maybe a variable),
/// Is Horizontal (or its variable), Shrink Wrap and Primary (or their variables), Scroll Physics, then its children.
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let (lead_v, trail_v) = (p.list_view().start_spacing.unwrap_or(0.0), p.list_view().end_spacing.unwrap_or(0.0));
    let horizontal = n.inspector.widget_fields.get("scrollDirection").is_some_and(|i| i.value == "horizontal");
    // Start / End Spacing or their variables (⚙: right/strips/gridview), a variable as a double (an Integer one too).
    let lead = format!("{:.1}", g.number(p, "start_spacing", lead_v));
    let trail = format!("{:.1}", g.number(p, "end_spacing", trail_v));
    let padding = if lead_v > 0.0 || trail_v > 0.0 || p.bindings.contains_key("start_spacing") || p.bindings.contains_key("end_spacing") {
        let across = format!("EdgeInsets.fromLTRB({lead}, 0, {trail}, 0)");
        let down = format!("EdgeInsets.fromLTRB(0, {lead}, 0, {trail})");
        // Is Horizontal from a variable: the padding follows the axis the variable gives.
        match crate::bindings::dart_value(g.project, p, "scroll_horizontal") {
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
        .arg_if(crate::actions::scroll_targets(g.project).contains(&n.id.to_string()), "controller", || scroll_controller(n.id))
        .arg("padding", padding)
        .arg("gridDelegate", delegate);
    for (key, value) in scroll_arguments(g.project, n) {
        c = c.arg(key, value);
    }
    c.children(g.children_block(n, ind, None))
}

/// `code()` lowered (conception § 3.5, step 5): `GridView(padding:, gridDelegate:
/// SliverGridDelegateWithFixedCrossAxisCount(…), scrollDirection:, shrinkWrap:, children:)` = a viewport
/// (shrink-wrapping unless Shrink Wrap is off) around `SliverPadding(padding)` › `SliverGrid`, each child tight in its
/// cell.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose;
    use crate::layout::geom::{Axis, Edges};
    use crate::layout::prim::{ScrollOffset, SliverLayout, ViewportSpec};
    let p = &n.props;
    let horizontal = n.inspector.widget_fields.get("scrollDirection").is_some_and(|i| i.value == "horizontal");
    let axis = if horizontal { Axis::Horizontal } else { Axis::Vertical };
    let (lead, trail) = (p.list_view().start_spacing.unwrap_or(0.0) as f64, p.list_view().end_spacing.unwrap_or(0.0) as f64);
    let padding = if horizontal { Edges::ltrb(lead, 0.0, trail, 0.0) } else { Edges::ltrb(0.0, lead, 0.0, trail) };
    let sliver = SliverLayout::Grid {
        count: p.columns().max(1) as usize,
        main_spacing: p.form().main_spacing.unwrap_or(p.spacing()) as f64,
        cross_spacing: p.spacing() as f64,
        aspect: p.aspect() as f64,
    };
    let children = cx.children(n);
    let shrink_wrap = crate::layout::scrolling::field_on(n, "shrinkWrap", true);
    let offset = cx.scroll_offset(n.id).unwrap_or(ScrollOffset::Pixels(0.0));
    let b = compose::viewport(&mut cx.tree, ViewportSpec { axis, shrink_wrap, padding, sliver, offset }, &children, "GridView");
    cx.scrollable(n.id, b);
    b
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project, VarType};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::GridView).unwrap();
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
        // The Additional Properties fields and Is Horizontal's binding are told in the description.
        let description = schema["description"].as_str().unwrap();
        for field in ["scrollDirection", "shrinkWrap", "primary", "physics", "scroll_horizontal"] {
            assert!(description.contains(field), "{field}");
        }
    }

    /// The agent's props reach the grid and its Dart: three columns, both spacings, the aspect ratio and Start / End
    /// Spacing; null puts Main Axis Spacing back on the cross one; a wrong type is refused.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Grids");
        let grid = Node::new(Kind::GridView).kids(vec![Node::new(Kind::Text), Node::new(Kind::Text)]);
        let id = grid.id;
        p.pages[0].root.children.push(grid);
        let set = |p: &mut Project, props: serde_json::Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "crossAxisCount": 3, "crossAxisSpacing": 4.5, "mainAxisSpacing": 6, "childAspectRatio": 1.5, "startSpacing": 16, "endSpacing": 8 })).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.columns(), n.props.spacing(), n.props.form().main_spacing, n.props.aspect()), (3, 4.5, Some(6.0), 1.5));
        assert_eq!((n.props.list_view().start_spacing, n.props.list_view().end_spacing), (Some(16.0), Some(8.0)));
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("padding: EdgeInsets.fromLTRB(0, 16.0, 0, 8.0),"), "{code}");
        assert!(code.contains("gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(crossAxisCount: 3, crossAxisSpacing: 4.5, mainAxisSpacing: 6.0, childAspectRatio: 1.50),"), "{code}");
        // The agent reads back what it wrote; the stored fields the props hold aren't shown again.
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["crossAxisCount"], &view["props"]["mainAxisSpacing"], &view["props"]["childAspectRatio"]), (&json!(3), &json!(6.0), &json!(1.5)));
        for stored in ["columns", "spacing", "aspect", "form", "list_view"] {
            assert!(!view["props"].as_object().unwrap().contains_key(stored), "{stored}: {view}");
        }
        // Null: the main spacing follows the cross one again.
        set(&mut p, json!({ "mainAxisSpacing": null })).unwrap();
        assert_eq!(p.pages[0].root.find(id).unwrap().props.form().main_spacing, None);
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("crossAxisSpacing: 4.5, mainAxisSpacing: 4.5,"), "{code}");
        // An Additional Properties field set beside the props still goes into the grid.
        p.pages[0].root.find_mut(id).unwrap().inspector.widget_fields.insert("physics".into(), crate::bindings::Input::literal(VarType::String, "NeverScrollableScrollPhysics"));
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("physics: const NeverScrollableScrollPhysics(),"), "{code}");
        let e = set(&mut p, json!({ "crossAxisCount": "three" })).unwrap_err();
        assert!(e.contains("\"crossAxisCount\" can't be \"three\""), "{e}");
    }

    /// Is Horizontal from a variable: Start / End Spacing go on the axis the variable gives, not the panel switch's.
    #[test]
    fn the_end_spacing_follows_the_bound_axis() {
        let mut p = Project::blank("Grids");
        p.app_state.push(crate::model::Variable::new("flag", VarType::Boolean, "true"));
        let mut grid = Node::new(Kind::GridView).kids(vec![Node::new(Kind::Text)]);
        grid.props.list_view_mut().start_spacing = Some(16.0);
        grid.props.list_view_mut().end_spacing = Some(8.0);
        grid.props.bindings.insert("scroll_horizontal".into(), serde_json::from_value(json!({ "source": "AppState", "name": "flag", "ty": "Boolean" })).unwrap());
        p.pages[0].root.children.push(grid);
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("padding: (flag) ? EdgeInsets.fromLTRB(16.0, 0, 8.0, 0) : EdgeInsets.fromLTRB(0, 16.0, 0, 8.0),"), "{code}");
        assert!(code.contains("scrollDirection: (flag) ? Axis.horizontal : Axis.vertical,"), "{code}");
    }
}
