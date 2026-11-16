use super::*;
use crate::model::Node;

/// The Dart view is the agent's JSON view (`compact_node`) without the JSON: no node field may be confused with a
/// prop, and every prop name is a Dart argument name.
#[test]
fn widget_arguments_never_collide() {
    let stored: Vec<String> = crate::storage::template_value(Kind::Text)["props"].as_object().unwrap().keys().cloned().collect();
    let ident = |s: &str| s.chars().next().is_some_and(|c| c.is_alphabetic() || c == '_') && s.chars().all(|c| c.is_alphanumeric() || c == '_');
    let mut wrong = vec![];
    for spec in crate::widgets::ALL {
        let mut args: Vec<String> = ["id", "children", "child"].map(String::from).to_vec();
        args.extend(NODE_FIELDS.iter().map(|f| node_arg(Some(spec.kind), f)));
        for name in crate::widgets::agent_names(spec.kind).iter().chain(&stored) {
            if args.contains(name) {
                wrong.push(format!("{:?}: the prop {name} has the name of a widget argument", spec.kind));
            }
            if !ident(name) {
                wrong.push(format!("{:?}: {name} isn't a Dart name", spec.kind));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert_eq!(node_arg(Some(Kind::RiveAnimation), "animations"), "widgetAnimations");
    assert_eq!(node_arg(Some(Kind::Text), "animations"), "animations");
}

fn small_project() -> Project {
    let mut p = Project::blank("Small");
    p.pages[0] = Page::new("HomePage");
    let page = &mut p.pages[0];
    page.id = 12;
    page.root.id = 34;
    page.root.props.main_axis = crate::model::MainAxis::SpaceBetween;
    let mut text = Node::new(Kind::Text);
    text.id = 56;
    text.props.text = "Hello".into();
    text.props.font_size = 24.0;
    text.props.color = crate::model::ColorRef::Custom([0xFF, 0x57, 0x22, 255]);
    page.root.children.push(text);
    let mut button = Node::new(Kind::Button);
    button.id = 57;
    button.props.text = "Go".into();
    page.root.children.push(button);
    p
}

const SMALL: &str = "// FlowCraft page \"HomePage\" — edit it, then check it (see dsl/README.md).
final homePage = Page(
  id: 12,
  name: 'HomePage',
  route: '/homePage',
  root: Column(
    id: 34,
    mainAxisAlignment: 'spaceBetween',
    height_mode: 'Fill',
    width_mode: 'Fill',
    children: [
      Text(id: 56, text: 'Hello', color: '#FF5722', fontSize: 24.0),
      Button(id: 57, text: 'Go'),
    ],
  ),
);
";

#[test]
fn a_small_page_is_written_like_flutter() {
    let p = small_project();
    let text = page_to_dart(&p, &p.pages[0]);
    assert_eq!(text, SMALL, "\n{text}");
}
