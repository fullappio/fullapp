use crate::export::codegen::{Gen, esc, icon};
use crate::core::dart::Call;
use crate::core::model::{Action, ColorRef, Kind, Node, Trigger};
use serde_json::json;
use super::{PropSpec, PropType, WidgetSpec, color_from, color_value, from, list_tile};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::SlidableListTile,
    label: "SlidableListTile",
    new: new_slidable_list_tile_props,
    children: new_slidable_list_tile_children,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &["flutter_slidable"],
    stored: &["icon", "color"],
    description: "A ListTile in a Slidable (flutter_slidable), with the ListTile's props: sliding it reveals its SlidableActionWidget children (at least one; \"Add Action\" in its panel adds one), each a label, a colour, an icon and On Tap actions.",
    props: &list_tile::PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e932}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_slidable_list_tile_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    p.width_mode = SizeMode::Fill;
    *p.text_mut() = "Title".into();
    *p.style_mut() = "Title Large".into();
    *p.label_mut() = "Subtitle".into();
    *p.subtitle_style_mut() = "Label Medium".into();
    *p.icon_mut() = String::new();
    *p.fill_mut() = ColorRef::theme("Secondary Background");
    *p.color_mut() = ColorRef::None;
    *p.radius_mut() = 8.0;
}

fn new_slidable_list_tile_children() -> Vec<crate::core::model::Node> {
    #[allow(unused_imports)]
    use crate::core::model::*;
    vec![Node::new(Kind::SlidableActionWidget)]
}

pub static ACTION: WidgetSpec = WidgetSpec {
    kind: Kind::SlidableActionWidget,
    label: "SlidableActionWidget",
    new: new_slidable_action_widget_props,
    children: Vec::new,
    dropped: |_| {},
    code: |_, _, _| super::Code::Written,
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "One action of a SlidableListTile (only as its child): a label, a background colour and an icon; its On Tap actions run when it is pressed.",
    props: &ACTION_PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("material", '\u{e385}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_slidable_action_widget_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    *p.text_mut() = "Delete".into();
    *p.color_mut() = ColorRef::theme("Error");
    *p.icon_mut() = "delete_outline_rounded".into();
}

static ACTION_PROPS: [PropSpec; 3] = [
    PropSpec { name: "actionLabel", label: "Text", ty: PropType::Text, optional: false, help: "the action's label (Flutter's label)", binding: Some("text"), fields: &["text"],
        get: |p| json!(p.text()), set: |p, v| { *p.text_mut() = from("actionLabel", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "backgroundColor", label: "Color", ty: PropType::Color, optional: true, help: "the action's background", binding: Some("color"), fields: &["color"],
        get: |p| color_value(p.color()), set: |p, v| { *p.color_mut() = color_from("backgroundColor", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "icon", label: "Icon", ty: PropType::Text, optional: false, help: "the icon's name; empty for none", binding: None, fields: &["icon"],
        get: |p| json!(p.icon()), set: |p, v| { *p.icon_mut() = from("icon", v)?; Ok(()) }, ff: None, dart: None },
];

pub fn missing_actions(n: &Node) -> Option<(u8, String)> {
    (n.kind == Kind::SlidableListTile && !n.children.iter().any(|c| c.kind == Kind::SlidableActionWidget))
        .then(|| (2, "ListTile is slidable but has no Slidable Actions".to_string()))
}

pub(crate) fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let actions: Vec<&Node> = n.children.iter().filter(|c| c.kind == Kind::SlidableActionWidget).collect();
    let calls: Vec<Call> = actions.iter().map(|a| action_code(g, a, ind + 4)).collect();
    let pane = Call::new("ActionPane")
        .arg("motion", "const ScrollMotion()")
        .arg("extentRatio", format!("{}", (actions.len().max(1) as f64 * 0.25).min(1.0)))
        .arg_list("children", calls);
    let tile = list_tile::tile_call(g, n);
    Call::new("Slidable")
        .arg_call("endActionPane", pane)
        .arg_call("child", Call::new("Material").arg("color", "Colors.transparent").arg_call("child", tile))
}

fn action_code(g: &mut Gen, a: &Node, ind: usize) -> Call {
    let ap = &a.props;
    let c = Call::new("SlidableAction")
        .arg("label", g.bound_text(ap, "text", ap.text()))
        .arg("backgroundColor", g.bound_color(ap, "color", ap.color()))
        .arg_if(!ap.icon().is_empty(), "icon", || icon(ap.icon()));
    let acts: Vec<Action> = a.flows.iter().filter(|f| f.trigger == Trigger::OnTap).flat_map(|f| f.actions.clone()).collect();
    if acts.is_empty() {
        return c.arg("onPressed", format!("(_) {{ debugPrint('{} pressed ...'); }}", esc(&a.display_name())));
    }
    c.arg_block(g.block(ind, |g, at| {
        g.line(at, "onPressed: (_) async {");
        g.actions(at + 1, &acts);
        g.line(at, "},");
    }))
}

pub fn upgrade_slidable_tiles(project: &mut crate::core::model::Project) {
    fn visit(n: &mut Node) {
        if n.kind == Kind::SlidableListTile && n.children.is_empty() {
            let mut action = Node::new(Kind::SlidableActionWidget);
            if !n.props.icon().is_empty() {
                *action.props.icon_mut() = std::mem::take(n.props.icon_mut());
            }
            if *n.props.color() != ColorRef::None {
                *action.props.color_mut() = std::mem::replace(n.props.color_mut(), ColorRef::None);
            }
            n.children.push(action);
        }
        for c in &mut n.children {
            visit(c);
        }
    }
    for page in &mut project.pages {
        visit(&mut page.root);
    }
    for comp in &mut project.components {
        visit(&mut comp.root);
    }
}

pub const OPEN_THRESHOLD: f32 = 0.5;
