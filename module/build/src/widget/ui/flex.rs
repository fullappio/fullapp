use crate::studio::MUTED;
use crate::core::model::{CrossAxis, Kind, MainAxis, Node, ScrollPhysics, VarType};
use crate::editor::property::{seg_bar, toggle};
use egui::{RichText, Ui};
use super::panel::{Cell, Editor, PanelCtx, Row};

pub(crate) static ROW: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::Row, panel: &ROW_PANEL, sections: &[], build: Some(build) };
pub(crate) static COLUMN: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::Column, panel: &COLUMN_PANEL, sections: &[], build: Some(build) };
pub(crate) static FLEX: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::Flex, panel: &FLEX_PANEL, sections: &[], build: Some(build) };

const ITEMS_SPACING: Row = Row::Property("Items Spacing", Editor::Number("spacing", "items-spacing"));
const APPLY_TO_ENDS: Row = Row::Switch("applyToStartEnd", "Apply to Start & End", "");
pub(crate) const ENDS: Row = Row::When(|p| !p.list_view().apply_to_start_end, &[Row::Columns([
    Cell::bound("Start Spacing", "start_spacing", VarType::Double, Editor::OptionalBox("startSpacing", "start-spacing")),
    Cell::bound("End Spacing", "end_spacing", VarType::Double, Editor::OptionalBox("endSpacing", "end-spacing")),
])]);
static ROW_PANEL: [Row; 1] = [Row::Editor(Editor::Custom(crate::editor::property::column_props::panel))];
static COLUMN_PANEL: [Row; 1] = [Row::Editor(Editor::Custom(crate::editor::property::column_props::panel))];
static FLEX_PANEL: [Row; 1] = [Row::Editor(Editor::Custom(super::flex_panel::panel))];
fn horizontal(ctx: &PanelCtx) -> bool {
    ctx.kind == Kind::Row || (ctx.kind == Kind::Flex && ctx.props.flex_horizontal())
}
fn main_axis_size(ui: &mut Ui, ctx: &mut PanelCtx) {
    let id = ctx.id;
    let min = ctx.field("mainAxisSize").is_some_and(|i| i.value == "min");
    let spec = &mut ctx.props.spec;
    crate::core::bindings::row_keyed(ui, "Main Axis Size", id, "main_axis_size", VarType::String, ctx.bindings, ctx.choices, |ui| {
        if let Some(i) = seg_bar(ui, ("main-axis-size", id), &[('\u{e43b}', "Use minimum amount of size on the main axis."), ('\u{e1c6}', "Use maximum amount of size on the main axis. Expands to fill available space.")], if min { 0 } else { 1 }) {
            spec.insert("mainAxisSize".into(), if i == 0 { "min" } else { "max" }.into());
        }
    });
    ui.add_space(12.0);
}
fn main_axis_alignment(ui: &mut Ui, ctx: &mut PanelCtx) {
    let id = ctx.id;
    let main_glyphs = if horizontal(ctx) { ['\u{e274}', '\u{e272}', '\u{e273}', '\u{e03c}', '\u{e275}', '\u{e276}'] } else { ['\u{e279}', '\u{e277}', '\u{e278}', '\u{e27e}', '\u{e27a}', '\u{e27b}'] };
    let main_values = [MainAxis::Start, MainAxis::Center, MainAxis::End, MainAxis::SpaceEvenly, MainAxis::SpaceAround, MainAxis::SpaceBetween];
    let main_tips = ["Start. Place child elements as close to the beginning as possible.", "Center. Place child elements as close to the middle as possible.", "End. Place child elements as close to the end as possible.", "Space Evenly. Evenly space child elements.", "Space Around. Place the free space evenly between the child elements with some extra space at the beginning and end.", "Space Between. Place the free space evenly between the child elements."];
    let p = &mut *ctx.props;
    crate::core::bindings::row_keyed(ui, "Main Axis Alignment", id, "main_axis", VarType::String, ctx.bindings, ctx.choices, |ui| {
        let options: Vec<(char, &str)> = main_glyphs.iter().copied().zip(main_tips.iter().copied()).collect();
        let at = main_values.iter().position(|m| *m == p.main_axis()).unwrap_or(0);
        if let Some(i) = seg_bar(ui, ("main-axis", id), &options, at) { *p.main_axis_mut() = main_values[i]; }
    });
    ui.add_space(12.0);
}
fn cross_axis_alignment(ui: &mut Ui, ctx: &mut PanelCtx) {
    let id = ctx.id;
    let horizontal = horizontal(ctx);
    let cross_glyphs = if horizontal { ['\u{e279}', '\u{e277}', '\u{e278}', '\u{e27c}'] } else { ['\u{e274}', '\u{e272}', '\u{e273}', '\u{e27d}'] };
    let cross_values = [CrossAxis::Start, CrossAxis::Center, CrossAxis::End, CrossAxis::Stretch];
    let stretch_tip = if horizontal { "Stretch. Makes children fill the cross axis (vertically)." } else { "Stretch. Makes children fill the cross axis (horizontally)." };
    let cross_tips = ["Start. Place children elements as close to the beginning as possible.", "Center. Place children elements as close to the middle as possible.", "End. Place children elements as close to the end as possible.", stretch_tip];
    let p = &mut *ctx.props;
    crate::core::bindings::row_keyed(ui, "Cross Axis Alignment", id, "cross_axis", VarType::String, ctx.bindings, ctx.choices, |ui| {
        let options: Vec<(char, &str)> = cross_glyphs.iter().copied().zip(cross_tips.iter().copied()).collect();
        let at = cross_values.iter().position(|c| *c == p.cross_axis()).unwrap_or(0);
        if let Some(i) = seg_bar(ui, ("cross-axis", id), &options, at) { *p.cross_axis_mut() = cross_values[i]; }
    });
    ui.add_space(12.0);
}
fn scrolling(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (k, id) = (ctx.kind, ctx.id);
    let horizontal = horizontal(ctx);
    let what = match k { Kind::Row => "row", Kind::Column => "column", _ => "flex widget" };
    let crashes_when_scrolled = ctx.children.iter().any(|c| c.props.flex > 0 || c.kind == Kind::Spacer);
    let sc = ctx.props.scroll_mut();
    ui.label(RichText::new("Scrollable").color(MUTED).size(12.5));
    if let Some(i) = seg_bar(ui, ("scrollable", id), &[('\u{e175}', "Do not allow scrolling."), (if horizontal { '\u{e1c6}' } else { '\u{e1c7}' }, "Allow scrolling.")], if sc.scrollable { 1 } else { 0 }) {
        if i == 1 && crashes_when_scrolled { ctx.undone = true; } else { sc.scrollable = i == 1; }
    }
    ui.add_space(12.0);
    if sc.scrollable {
        if k == Kind::Column {
            crate::core::bindings::row(ui, "Primary", k, id, ctx.bindings, ctx.choices, |ui| { toggle(ui, &mut sc.primary).on_hover_text("When this is true, the scroll view remains scrollable regardless of its content size and is used for default scroll actions, such as responding to key events or scrolling to the top on iOS."); });
        }
        crate::core::bindings::row(ui, "Scroll Physics", k, id, ctx.bindings, ctx.choices, |ui| {
            egui::ComboBox::from_id_salt(("scroll-physics", id)).selected_text(sc.physics.label()).show_ui(ui, |ui| {
                for physics in ScrollPhysics::ALL {
                    ui.selectable_value(&mut sc.physics, physics, physics.label());
                }
            });
        });
        ui.label(RichText::new(format!("Controls how the {what} responds to user drag input.")).color(MUTED).size(11.0));
    }
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::compose;
    use crate::render::layout::geom::Axis;
    use crate::render::layout::prim::{CrossAxisAlignment, FlexSpec, MainAxisAlignment, MainAxisSize};
    let p = &n.props;
    let horizontal = crate::core::model::lays_out_horizontally(n);
    let axis = if horizontal { Axis::Horizontal } else { Axis::Vertical };
    let gap = |cx: &mut crate::render::layout::BuildCx, v: f32| {
        let v = Some(v as f64);
        if horizontal { compose::sized_box(&mut cx.tree, v, None, None) } else { compose::sized_box(&mut cx.tree, None, v, None) }
    };
    let kids = cx.children(n);
    let mut children = Vec::with_capacity(kids.len() * 2 + 2);
    for (i, k) in kids.into_iter().enumerate() {
        if i > 0 && p.spacing() > 0.0 {
            children.push(gap(cx, p.spacing()));
        }
        children.push(k);
    }
    let (lead, trail) = crate::core::model::list_padding(cx.project, n);
    if n.inspector.dynamic.is_none() {
        if lead > 0.0 {
            let b = gap(cx, lead);
            children.insert(0, b);
        }
        if trail > 0.0 {
            children.push(gap(cx, trail));
        }
    }
    let min = crate::widget::field::of(n).get("mainAxisSize").is_some_and(|i| i.value == "min");
    let spec = FlexSpec {
        direction: axis,
        main_axis_size: if min { MainAxisSize::Min } else { MainAxisSize::Max },
        main_axis_alignment: match p.main_axis() {
            MainAxis::Start => MainAxisAlignment::Start,
            MainAxis::Center => MainAxisAlignment::Center,
            MainAxis::End => MainAxisAlignment::End,
            MainAxis::SpaceBetween => MainAxisAlignment::SpaceBetween,
            MainAxis::SpaceAround => MainAxisAlignment::SpaceAround,
            MainAxis::SpaceEvenly => MainAxisAlignment::SpaceEvenly,
        },
        cross_axis_alignment: match p.cross_axis() {
            CrossAxis::Start => CrossAxisAlignment::Start,
            CrossAxis::Center => CrossAxisAlignment::Center,
            CrossAxis::End => CrossAxisAlignment::End,
            CrossAxis::Stretch => CrossAxisAlignment::Stretch,
        },
        ..FlexSpec::default()
    };
    let mut b = compose::flex(&mut cx.tree, spec, &children);
    if n.kind == Kind::Flex {
        cx.tree.node_mut(b).origin.flutter = "Flex";
    }
    let sc = p.scroll();
    if sc.intrinsic && n.kind != Kind::Flex {
        b = if n.kind == Kind::Row { compose::intrinsic_height(&mut cx.tree, Some(b)) } else { compose::intrinsic_width(&mut cx.tree, Some(b)) };
    }
    if sc.scrollable {
        let offset = cx.scroll_offset(n.id).unwrap_or(crate::render::layout::prim::ScrollOffset::Pixels(0.0));
        b = compose::scroll_view_at(&mut cx.tree, axis, offset, Some(b));
        cx.scrollable(n.id, b);
    }
    b
}
#[cfg(test)]
mod tests {
    use crate::widget::flex::*;
    use crate::core::model::{CrossAxis, Kind, MainAxis, Node, Project, ScrollPhysics};
    use serde_json::json;

    #[test]
    fn scroll_actions_outside_a_list_warn() {
        use crate::core::model::{Action, ActionFlow, Trigger};
        let p = Project::blank("Scroll");
        let snack = || vec![Action::ShowSnackBar { message: "End".into(), millis: 4000 }];
        for kind in [Kind::Row, Kind::Column, Kind::Flex] {
            let mut n = Node::new(kind);
            n.flows.push(ActionFlow { trigger: Trigger::OnScrolledToEnd, actions: snack() });
            n.flows.push(ActionFlow { trigger: Trigger::OnScrollDirectionChanged, actions: snack() });
            n.flows.push(ActionFlow { trigger: Trigger::OnScrolledToStart, actions: vec![] });
            let got = (crate::widget::spec(kind).unwrap().rules)(&p, &n);
            let name = kind.label();
            assert_eq!(got, vec![(1, format!("{name}: On Scrolled To End actions aren't exported; only a ListView has this trigger.")),
                (1, format!("{name}: On Scroll Direction Changed actions aren't exported; only a ListView has this trigger."))]);
        }
        let mut list = Node::new(Kind::ListView);
        list.flows.push(ActionFlow { trigger: Trigger::OnScrolledToEnd, actions: snack() });
        assert!((crate::widget::spec(Kind::ListView).unwrap().rules)(&p, &list).is_empty());
    }

    #[test]
    fn the_schema_tells_every_prop() {
        for (kind, spec) in [(Kind::Row, &crate::widget::flex::ROW), (Kind::Column, &crate::widget::flex::COLUMN), (Kind::Flex, &crate::widget::flex::FLEX)] {
            let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, kind).unwrap();
            let props = schema["props"].as_object().unwrap();
            assert_eq!(props.len(), spec.props.len());
            assert_eq!(props["mainAxisAlignment"]["default"], json!("start"));
            assert_eq!(props["mainAxisAlignment"]["bindable"], json!("main_axis"));
            assert_eq!(props["crossAxisAlignment"]["default"], json!(if kind == Kind::Column { "start" } else { "center" }));
            assert_eq!(props["crossAxisAlignment"]["choices"], json!(["start", "end", "center", "stretch"]));
            assert_eq!(props["spacing"]["default"], json!(0.0));
            assert_eq!(props["scrollable"]["default"], json!(false));
            assert_eq!(props["physics"]["default"], serde_json::Value::Null);
            assert_eq!(props["physics"]["nullable"], json!(true));
            assert_eq!(props["startSpacing"]["bindable"], json!("start_spacing"));
            assert_eq!(props.contains_key("primary"), kind == Kind::Column);
            assert_eq!(props.contains_key("direction"), kind == Kind::Flex);
            assert_eq!(props.contains_key("intrinsicHeight"), kind == Kind::Row);
            assert_eq!(props.contains_key("intrinsicWidth"), kind == Kind::Column);
        }
        let flex = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::Flex).unwrap();
        assert_eq!(flex["props"]["direction"]["default"], json!("vertical"));
        assert_eq!(flex["props"]["direction"]["bindable"], json!("flex_horizontal"));
        assert_eq!(crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::Column).unwrap()["props"]["primary"]["default"], json!(true));
    }

    #[test]
    fn scrollable_is_refused_over_an_expanded_child() {
        use crate::studio::{FlowApp, LeftTab, RightTab};
        let size = [1500.0, 9000.0];
        for expanded in [false, true] {
            let ctx = egui::Context::default();
            let mut app = FlowApp::for_test_sample(&ctx);
            let mut project = Project::blank("Scroll");
            let mut column = Node::new(Kind::Column);
            let mut child = Node::new(Kind::Text);
            child.props.flex = u32::from(expanded) as _;
            column.children.push(child);
            let id = column.id;
            project.pages[0].root.children.push(column);
            app.open_project(project, None);
            app.left = LeftTab::Pages;
            app.selected = Some(id);
            app.right = RightTab::Properties;
            for _ in 0..4 { crate::gate::audit::ui_test::frame(&ctx, &mut app, size, vec![]); }
            let output = crate::gate::audit::ui_test::frame(&ctx, &mut app, size, vec![]);
            fn find(shape: &egui::Shape) -> Option<egui::Pos2> {
                match shape {
                    egui::Shape::Text(t) if t.galley.job.text == "Scrollable" => Some(t.pos + egui::vec2(0.0, t.galley.size().y)),
                    egui::Shape::Vec(v) => v.iter().find_map(find),
                    _ => None,
                }
            }
            let below = output.shapes.iter().find_map(|s| find(&s.shape)).expect("the Scrollable row");
            crate::gate::audit::ui_test::click_at(&ctx, &mut app, size, egui::pos2(1386.0, below.y + 20.0));
            assert_eq!(app.project.pages[0].root.find(id).unwrap().props.scroll().scrollable, !expanded);
            assert_eq!(app.toasts.iter().any(|(t, _)| t.starts_with("Change undone")), expanded);
        }
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Flex");
        let mut column = Node::new(Kind::Column);
        column.children.push(Node::new(Kind::Text));
        let mut row = Node::new(Kind::Row);
        row.children.push(Node::new(Kind::Text));
        let mut flex = Node::new(Kind::Flex);
        flex.children.push(Node::new(Kind::Text));
        let (cid, rid, fid) = (column.id, row.id, flex.id);
        p.pages[0].root.children = vec![column, row, flex];
        let set = |p: &mut Project, id: u64, props: serde_json::Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, cid, json!({ "mainAxisAlignment": "spaceBetween", "crossAxisAlignment": "stretch", "scrollable": true, "primary": false,
            "physics": "BouncingScrollPhysics", "spacing": 6, "startSpacing": 10, "endSpacing": 2.5, "intrinsicWidth": true })).unwrap();
        set(&mut p, rid, json!({ "mainAxisAlignment": "end", "spacing": 4, "applyToStartEnd": true, "intrinsicHeight": true })).unwrap();
        set(&mut p, fid, json!({ "direction": "horizontal", "crossAxisAlignment": "center", "scrollable": true, "physics": "NeverScrollableScrollPhysics", "spacing": 3 })).unwrap();
        let c = p.pages[0].root.find(cid).unwrap().props.clone();
        assert_eq!((c.main_axis(), c.cross_axis(), c.scroll().scrollable, c.scroll().primary, c.scroll().physics, c.scroll().intrinsic), (MainAxis::SpaceBetween, CrossAxis::Stretch, true, false, ScrollPhysics::Bouncing, true));
        assert_eq!((c.list_view().start_spacing, c.list_view().end_spacing), (Some(10.0), Some(2.5)));
        assert!(p.pages[0].root.find(fid).unwrap().props.flex_horizontal());
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let column = "SingleChildScrollView(
              primary: false,
              physics: const BouncingScrollPhysics(),
              child:
                IntrinsicWidth(child:
                  Column(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.spaceBetween,
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: <Widget>[
";
        assert!(code.contains(column), "{code}");
        assert!(code.contains("].divide(SizedBox(height: 6.0)).addToStart(SizedBox(height: 10.0)).addToEnd(SizedBox(height: 2.5)),\n"), "{code}");
        assert!(code.contains("IntrinsicHeight(child:\n              Row(\n                mainAxisSize: MainAxisSize.max,\n                mainAxisAlignment: MainAxisAlignment.end,\n                crossAxisAlignment: CrossAxisAlignment.center,\n"), "{code}");
        assert!(code.contains("].divide(SizedBox(width: 4.0)).addToStart(SizedBox(width: 4.0)).addToEnd(SizedBox(width: 4.0)),\n"), "{code}");
        assert!(code.contains("SingleChildScrollView(\n              scrollDirection: Axis.horizontal,\n              physics: const NeverScrollableScrollPhysics(),\n              child:\n                Flex(\n                  direction: Axis.horizontal,\n"), "{code}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(cid).unwrap());
        assert_eq!(view["props"]["physics"], json!("BouncingScrollPhysics"));
        assert_eq!(view["props"]["startSpacing"], json!(10.0));
        assert!(!view["props"].as_object().unwrap().contains_key("scroll") && !view["props"].as_object().unwrap().contains_key("main_axis"), "{view}");
        set(&mut p, cid, json!({ "physics": null, "startSpacing": null })).unwrap();
        let c = p.pages[0].root.find(cid).unwrap().props.clone();
        assert_eq!((c.scroll().physics, c.list_view().start_spacing), (ScrollPhysics::Unset, None));
        let e = set(&mut p, cid, json!({ "mainAxisAlignment": "middle" })).unwrap_err();
        assert!(e.contains("\"mainAxisAlignment\" is one of start, end, center, spaceBetween, spaceAround, spaceEvenly"), "{e}");
        let e = set(&mut p, cid, json!({ "physics": "Bouncing" })).unwrap_err();
        assert!(e.contains("\"physics\" is one of BouncingScrollPhysics"), "{e}");
        let e = set(&mut p, fid, json!({ "direction": "diagonal" })).unwrap_err();
        assert!(e.contains("\"direction\" is one of horizontal, vertical"), "{e}");
    }
}
