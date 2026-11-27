//! DragTarget in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): Flutter's DragTarget<Object> where a
//! Draggable (crate::widgets::draggable) of any type is dropped, its "On Accept" actions run then; its builder shows its
//! one child, or without one an outlined box (its height, border colour and corners).
//!
//! Kept as it was (PLAN_MIGRATION.md, bugs): the box's corners have no row in the panel. Fixed: onAcceptWithDetails runs
//! the On Accept actions (it was always empty), and the target takes a Draggable of any type (it was
//! DragTarget<String>: an Integer, Double or Boolean Draggable was never accepted).

use super::panel::{Editor, PanelCtx, Row};
use super::{color_from, color_value, from, PropSpec, PropType, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node};
use crate::widget_specs::{r, F, R};
use egui::Ui;
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::DragTarget,
    label: "DragTarget",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: ROWS,
    title: Some("Drag Target Properties"),
    packages: &[],
    stored: &[],
    description: "Where a Draggable's value (of any type) is dropped (Flutter's DragTarget<Object>), running its On Accept actions: shows its one child, or without one an outlined box of its height, borderColor and borderRadius.",
    props: &PROPS,
    // 63-dragtarget/02: 1 error while it has no child.
    rules: |_, n| if n.children.is_empty() { vec![(2, "Widget Configuration: DragTarget must have a child.".into())] } else { vec![] },
    panel: &PANEL,
    sections: &[],
    build: Some(build),
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e9e6}'),
    value: None,
    triggers: &[crate::model::Trigger::OnTap, crate::model::Trigger::OnDoubleTap, crate::model::Trigger::OnLongPress, crate::model::Trigger::OnAccept, crate::model::Trigger::OnDragEnter, crate::model::Trigger::OnDragExit],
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
    p.height_mode = SizeMode::Fixed;
    p.height = 100.0;
    *p.border_color_mut() = ColorRef::theme("Primary");
    *p.radius_mut() = 12.0;
}

static PROPS: [PropSpec; 2] = [
    PropSpec { name: "borderColor", label: "Border Color", ty: PropType::Color, optional: true, help: "the outline of the box shown without a child; null: transparent",
        binding: Some("border_color"), fields: &["border_color"], get: |p| color_value(p.border_color()), set: |p, v| { *p.border_color_mut() = color_from("borderColor", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "borderRadius", label: "Border Radius", ty: PropType::Number, optional: false, help: "the corners of the box shown without a child; no row in the panel",
        binding: Some("radius"), fields: &["radius"], get: |p| json!(p.radius()), set: |p, v| { *p.radius_mut() = from("borderRadius", v)?; Ok(()) }, ff: None, dart: None },
];

/// The DragTarget Properties section: Border Color ⚙.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];

/// Type, String unless set (63-dragtarget/03).
pub(crate) static ROWS: &[R] = &[r("Type", "type", F::Choice(&["String"], "String"))];

/// Drag Target Properties (63-dragtarget/02, 03): Type, the data types of a Draggable (crate::widgets::draggable).
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| super::draggable::type_and_value(ui, lay, ctx, None));
}

/// `DragTarget<Object>(`, `onAcceptWithDetails` running the On Accept actions, then `builder: (context, candidates,
/// rejected) =>` its child (`[child][0]`) or the outlined box, for a call written at `ind`.
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let fallback = format!("Container(height: {:.1}, decoration: BoxDecoration(border: Border.all(color: {}), borderRadius: BorderRadius.circular({:.1})))",
        g.number(p, "height", p.height), g.bound_color(p, "border_color", p.border_color()), g.number(p, "radius", p.radius()));
    let builder = g.block(ind + 1, |g, at| {
        g.line(at, "builder: (context, candidates, rejected) =>");
        g.one(n.children.first(), at + 1, &fallback);
    });
    let body = g.callback_body(n, &[crate::model::Trigger::OnAccept], "");
    let c = Call::new(&format!("DragTarget<{}>", super::fine::dart_type(&crate::widget_specs::text(p, n.kind, "type"))));
    let c = if body.is_empty() { c.arg("onAcceptWithDetails", "(details) {}") }
        else {
            // The data dropped, as FlutterFlow names the action input (`ON_DRAG_ACCEPT_DATA`).
            let mut lines: Vec<String> = if body.contains("onDragAcceptData") { vec!["final onDragAcceptData = details.data;".into()] } else { vec![] };
            lines.extend(body.lines().map(String::from));
            c.arg_callback("onAcceptWithDetails", "(details) async {".into(), lines)
        };
    // On Drag Enter (it accepts what comes over it) and On Drag Exit.
    let enter = g.callback_body(n, &[crate::model::Trigger::OnDragEnter], "");
    let c = if enter.is_empty() { c } else { c.arg_callback("onWillAcceptWithDetails", "(details) {".into(), [format!("() async {{\n{enter}}}();"), "return true;".into()].into_iter().flat_map(|l| l.lines().map(String::from).collect::<Vec<_>>()).collect()) };
    let exit = g.callback_body(n, &[crate::model::Trigger::OnDragExit], "");
    let c = if exit.is_empty() { c } else { c.arg_callback("onLeave", "(data) async {".into(), exit.lines().map(String::from).collect()) };
    c.children(builder)
}

/// `DragTarget(builder: … => child)`: the child, or `Container(height, decoration: BoxDecoration(border:
/// Border.all(color), borderRadius))` without one, in a proxy (`MetaData`).
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose;
    use crate::layout::tree::{Border, Decoration};
    let p = &n.props;
    let child = match n.children.first() {
        Some(c) => cx.child(c),
        None => {
            let decoration = Decoration { border: Some(Border::all(1.0, cx.color(p.border_color()))), border_radius: Some([p.radius() as f64; 4]), ..Decoration::default() };
            compose::container(&mut cx.tree, compose::ContainerSpec { height: Some(p.height as f64), decoration: Some(decoration), ..Default::default() })
        }
    };
    compose::proxy(&mut cx.tree, crate::layout::tree::Paint::None, Some(child), "DragTarget")
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::DragTarget).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["borderColor"]["default"], &props["borderColor"]["bindable"]), (&json!("Primary"), &json!("border_color")));
        assert_eq!(props["borderRadius"]["default"], json!(12.0));
    }

    /// The agent's colour and corners reach the DragTarget's box.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Target");
        let target = Node::new(Kind::DragTarget);
        let id = target.id;
        p.pages[0].root.children.push(target);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "borderColor": "#123456", "borderRadius": 4 })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("DragTarget<String>(\n") && code.contains("onAcceptWithDetails: (details) {},\n"), "{code}");
        assert!(code.contains("Container(height: 100.0, decoration: BoxDecoration(border: Border.all(color: Color(0xFF123456)), borderRadius: BorderRadius.circular(4.0))),\n"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["borderColor"], &view["props"]["borderRadius"]), (&json!("#123456"), &json!(4.0)));
        assert!(!view["props"].as_object().unwrap().contains_key("radius"), "{view}");
        set(&mut p, json!({ "borderColor": null })).unwrap();
        assert!(crate::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("border: Border.all(color: Colors.transparent)"));
        let e = set(&mut p, json!({ "borderRadius": "round" })).unwrap_err();
        assert!(e.contains("\"borderRadius\" can't be \"round\""), "{e}");
    }

    /// A DragTarget takes a Draggable of any type and runs its On Accept actions.
    #[test]
    fn a_drop_runs_the_on_accept_actions() {
        use crate::model::{Action, ActionFlow, Trigger};
        let mut p = Project::blank("Target");
        let mut target = Node::new(Kind::DragTarget);
        let mut snack = crate::actions::new_call(crate::actions::def("show_snack_bar").unwrap());
        snack.params.insert("message".into(), "Dropped".into());
        target.flows.push(ActionFlow { trigger: Trigger::OnAccept, actions: vec![Action::Do(snack)] });
        assert!(crate::inspector::triggers(&target).contains(&Trigger::OnAccept));
        p.pages[0].root.children.push(target);
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("DragTarget<String>(") && code.contains("onAcceptWithDetails: (details) async {") && code.contains("Dropped"), "{code}");
    }
}
