//! StaggeredView in the widget registry (PLAN_MIGRATION.md, phase 4, family 4): its children in columns of their own
//! height, flutter_staggered_grid_view's `MasonryGridView.count` returned by a Builder that first lists them
//! (`final children = [...];`, or the generated list: crate::inspector's Generate Dynamic Children). The package
//! (flutter_staggered_grid_view) is named in its registry entry (`WidgetSpec::packages`). It shares GridView's props (crate::widgets::grid_view:
//! crossAxisCount, crossAxisSpacing, mainAxisSpacing, the same stored fields) and Start / End Spacing (Row's, Column's,
//! ListView's); Shrink Wrap and Scrollable are entries of its spec (`spec.shrink_wrap`, `spec.scrollable`). It is
//! always vertical and has no Additional Properties fields. The panel's ⚙ keep their variables under their own keys
//! (cross_axis_count, cross_axis_spacing, main_axis_spacing, start_spacing, end_spacing), which the export reads; its
//! Additional Flutter Properties go into the MasonryGridView (inspector::insert_additional). A Cross Axis Count under
//! 1 is written as 1.

use super::panel::{Editor, PanelCtx, Row};
use super::strip::{Strip, HALF};
use super::{spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node, VarType};
use egui::Ui;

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
    panel: &PANEL,
    sections: &[],
    build: Some(build),
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e978}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    p.width_mode = SizeMode::Fill;
    *p.columns_mut() = 2;
    *p.spacing_mut() = 10.0;
    // Exported in Expanded when added to a page (round19/code, round20/code/DataTable.dart).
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

/// The StaggeredView Properties section (18-staggeredview/02…06): Cross Axis Count ⚙ | Cross Axis Spacing ⚙, Main
/// Axis Spacing ⚙ (half the width), Start | End Spacing ⚙, Shrink Wrap, Scrollable (Not scrollable | Scroll
/// vertically); the labels' inks 63, 63, 70 and 33 apart.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(properties))];

fn properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    let p = &mut *ctx.props;
    let mut s = Strip::new(ui, ctx.id, ctx.bindings, ctx.choices, 7.0);
    // The right half 140 in here (18-staggeredview/03: Cross Axis Spacing at 1442).
    let right = s.x + 140.0;
    s.label(ui, s.x, "Cross Axis Count", Some(("cross_axis_count", VarType::Integer)), "");
    s.label(ui, right, "Cross Axis Spacing", Some(("cross_axis_spacing", VarType::Double)), "");
    let mut count = p.columns().max(1) as u32;
    if s.integer(ui, s.x, HALF, Some("cross_axis_count"), "count", &mut count) { *p.columns_mut() = count.max(1) as _; }
    let mut cross = p.spacing();
    if s.double(ui, right, HALF, Some("cross_axis_spacing"), "cross", &mut cross) { *p.spacing_mut() = cross.max(0.0); }
    s.ink += 63.0;
    s.label(ui, s.x, "Main Axis Spacing", Some(("main_axis_spacing", VarType::Double)), "");
    // The cross spacing while unset, stored once typed.
    let mut main = p.form().main_spacing.unwrap_or(p.spacing());
    if s.double(ui, s.x, HALF, Some("main_axis_spacing"), "main", &mut main) { p.form_mut().main_spacing = Some(main.max(0.0)); }
    s.ink += 63.0;
    // End Spacing the usual 144 in.
    let end = s.right();
    s.label(ui, s.x, "Start Spacing", Some(("start_spacing", VarType::Double)), crate::column_props::START_TIP);
    s.label(ui, end, "End Spacing", Some(("end_spacing", VarType::Double)), crate::column_props::END_TIP);
    let lv = p.list_view_mut();
    s.optional(ui, s.x, HALF, Some("start_spacing"), "start", "", &mut lv.start_spacing);
    s.optional(ui, end, HALF, Some("end_spacing"), "end", "", &mut lv.end_spacing);
    s.ink += 70.0;
    let mut shrink = p.spec.get("shrink_wrap").map(|v| v == "true").unwrap_or(false);
    if s.switch(ui, "Shrink Wrap", None, "", &mut shrink) { p.spec.insert("shrink_wrap".into(), shrink.to_string()); }
    s.ink += 33.0;
    s.label(ui, s.x, "Scrollable", None, "");
    let scroll = p.spec.get("scrollable").map(|v| v != "false").unwrap_or(true);
    let bar = egui::Rect::from_min_size(egui::pos2(s.x, s.ink + 23.0), egui::vec2(s.w, 32.0));
    if let Some(i) = super::strip::icon_bar(ui, egui::Id::new(("sv-scroll", s.node)), bar, &['\u{e175}', '\u{e1c7}'], &["Not scrollable", "Scroll vertically"], usize::from(scroll), false) {
        p.spec.insert("scrollable".into(), (i == 1).to_string());
    }
    s.finish(ui, 63.0);
}

/// `Builder(builder: (context) {`, `final children =` its children (or the generated list) `;`, then `return
/// MasonryGridView.count(…);` on one line: the column count (1 or more), the main spacing (the cross one while unset),
/// the cross spacing, each maybe its variable, Shrink Wrap, NeverScrollableScrollPhysics when not scrollable, Start /
/// End Spacing (or their variables) as its padding when either is set, and the children by index.
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let body = g.block(ind + 1, |g, at| {
        g.line(at, "final children =");
        if !g.dynamic_list(n, at + 1, "", None) { g.list(&n.children, at + 1); }
        g.out.truncate(g.out.trim_end().len() - 1);
        g.out.push_str(";\n");
        // Its Empty List Widget while the generated children are none (FlutterFlow's `if (….isEmpty) { return …; }`).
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
        // The panel's ⚙ keep their variables under their own keys; an older variable on "spacing" stays the cross
        // spacing's.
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

/// `code()` lowered (conception § 3.5, step 5): `Builder` › `MasonryGridView.count(crossAxisCount:,
/// mainAxisSpacing:, crossAxisSpacing:, shrinkWrap:, padding:?, itemBuilder:)` = a viewport (`RenderViewport`, as big
/// as allowed, unless Shrink Wrap is on) around `SliverPadding` › `SliverMasonryGrid` (flutter_staggered_grid_view
/// 0.7.0): each child at the column's width, in the first shortest column. Without Start / End Spacing the scroll
/// view's padding is the implicit `MediaQuery` one.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose;
    use crate::layout::geom::{Axis, Edges};
    use crate::layout::prim::{ScrollOffset, SliverLayout, ViewportSpec};
    let p = &n.props;
    let lv = p.list_view();
    let padding = if lv.start_spacing.is_some() || lv.end_spacing.is_some() {
        Edges::ltrb(0.0, lv.start_spacing.unwrap_or(0.0) as f64, 0.0, lv.end_spacing.unwrap_or(0.0) as f64)
    } else {
        crate::layout::scrolling::implicit_padding(cx, Axis::Vertical)
    };
    let sliver = SliverLayout::Masonry { count: p.columns().max(1) as usize, main_spacing: p.form().main_spacing.unwrap_or(p.spacing()) as f64, cross_spacing: p.spacing() as f64 };
    let children = cx.children(n);
    let shrink_wrap = p.spec.get("shrink_wrap").is_some_and(|v| v == "true");
    let offset = cx.scroll_offset(n.id).unwrap_or(ScrollOffset::Pixels(0.0));
    let b = compose::viewport(&mut cx.tree, ViewportSpec { axis: Axis::Vertical, shrink_wrap, padding, sliver, offset }, &children, "MasonryGridView");
    cx.scrollable(n.id, b);
    b
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::StaggeredView).unwrap();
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

    /// The panel's ⚙ are exported (count, both spacings, Start / End Spacing), and so are its Additional Flutter
    /// Properties.
    #[test]
    fn the_panel_variables_and_additional_properties_are_exported() {
        let mut p = Project::blank("Staggered");
        p.app_state.push(crate::model::Variable::new("count", crate::model::VarType::Integer, "3"));
        p.app_state.push(crate::model::Variable::new("value", crate::model::VarType::Double, "4"));
        let mut view = Node::new(Kind::StaggeredView).kids(vec![Node::new(Kind::Text)]);
        for (key, name, ty) in [("cross_axis_count", "count", "Integer"), ("cross_axis_spacing", "value", "Double"), ("main_axis_spacing", "value", "Double"),
            ("start_spacing", "value", "Double"), ("end_spacing", "count", "Integer")] {
            view.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        }
        view.inspector.additional_properties = "cacheExtent: 100.0,".into();
        p.pages[0].root.children.push(view);
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("return MasonryGridView.count(crossAxisCount: (count).toInt(), mainAxisSpacing: (value).toDouble(), crossAxisSpacing: (value).toDouble(), shrinkWrap: false, padding: EdgeInsets.fromLTRB(0, (value).toDouble(), 0, (count).toDouble()), itemCount: children.length, itemBuilder: (context,index) => children[index],\ncacheExtent: 100.0,\n);"), "{code}");
    }

    /// The agent's props reach the view and its Dart: three columns, both spacings, Start / End Spacing, Shrink Wrap
    /// and not scrollable; null takes the spec entries back out; a wrong type is refused.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Staggered");
        let view = Node::new(Kind::StaggeredView).kids(vec![Node::new(Kind::Text), Node::new(Kind::Text)]);
        let id = view.id;
        p.pages[0].root.children.push(view);
        let set = |p: &mut Project, props: serde_json::Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "crossAxisCount": 3, "crossAxisSpacing": 4.5, "mainAxisSpacing": 6, "startSpacing": 8, "endSpacing": 2.5, "shrinkWrap": true, "scrollable": false })).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.columns(), n.props.spacing(), n.props.form().main_spacing), (3, 4.5, Some(6.0)));
        assert_eq!((n.props.spec.get("shrink_wrap").map(String::as_str), n.props.spec.get("scrollable").map(String::as_str)), (Some("true"), Some("false")));
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("return MasonryGridView.count(crossAxisCount: 3, mainAxisSpacing: 6.0, crossAxisSpacing: 4.5, shrinkWrap: true, physics: const NeverScrollableScrollPhysics(), padding: EdgeInsets.fromLTRB(0, 8.0, 0, 2.5), itemCount: children.length, itemBuilder: (context,index) => children[index]);"), "{code}");
        assert!(crate::codegen::pubspec(&p).text.contains("flutter_staggered_grid_view: 0.7.0"));
        // The agent reads back what it wrote; the stored fields the props hold aren't shown again.
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["shrinkWrap"], &view["props"]["scrollable"], &view["props"]["crossAxisCount"]), (&json!(true), &json!(false), &json!(3)));
        for stored in ["columns", "spacing", "spec", "form", "list_view"] {
            assert!(!view["props"].as_object().unwrap().contains_key(stored), "{stored}: {view}");
        }
        // Null: Shrink Wrap and Scrollable back to their defaults (the entries taken out).
        set(&mut p, json!({ "shrinkWrap": null, "scrollable": null, "mainAxisSpacing": null })).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert!(n.props.spec.get("shrink_wrap").is_none() && n.props.spec.get("scrollable").is_none() && n.props.form().main_spacing.is_none());
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("return MasonryGridView.count(crossAxisCount: 3, mainAxisSpacing: 4.5, crossAxisSpacing: 4.5, shrinkWrap: false, padding:"), "{code}");
        let e = set(&mut p, json!({ "scrollable": "sideways" })).unwrap_err();
        assert!(e.contains("\"scrollable\" can't be \"sideways\""), "{e}");
    }
}
