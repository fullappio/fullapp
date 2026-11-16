use super::*;

fn errors_text(errors: &[DslError]) -> String {
    errors.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n")
}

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
    assert!(page_from_dart(&text, &p, Some(12)).unwrap().0 == p.pages[0]);
}

/// What an agent naturally writes that isn't the writer's own form reads as the same page.
#[test]
fn natural_dart_variations_read_the_same() {
    let p = small_project();
    let written = "/* the home page */\nfinal Page homePage = const Page(\n  id: 12,\n  name: \"HomePage\",\n  route: '/home' 'Page',\n  root: Column(\n    id: 34,\n    mainAxisAlignment: \"spaceBetween\", // spread out\n    width_mode: 'Fill', height_mode: 'Fill',\n    children: <Widget>[\n      const Text(id: 56, text: 'Hello', fontSize: 24, color: '#FF5722'),\n      Button(id: 57, text: r'Go')\n    ]\n  )\n)";
    let (page, warnings) = page_from_dart(written, &p, Some(12)).unwrap_or_else(|e| panic!("{}", errors_text(&e)));
    assert!(page == p.pages[0], "{page:#?}");
    assert!(warnings.is_empty());
    // No declaration, a `child:` for a single child, `.5` and a hex number.
    let bare = "Page(id: 12, name: 'HomePage', route: '/homePage', root: Column(id: 34, mainAxisAlignment: 'spaceBetween', width_mode: 'Fill', height_mode: 'Fill', child: Text(id: 56, text: 'Hello', fontSize: 24.0, color: '#FF5722')));";
    let (page, _) = page_from_dart(bare, &p, Some(12)).unwrap_or_else(|e| panic!("{}", errors_text(&e)));
    assert_eq!(page.root.children.len(), 1);
    assert_eq!(page.root.children[0].props.font_size, 24.0);
    // New widgets: id 0 or no id; a new page takes the id of the one it replaces.
    let new = "Page(name: 'HomePage', route: '/homePage', root: Column(id: 34, children: [Text(text: 'A'), Text(id: 0, text: 'B')]))";
    let (page, warnings) = page_from_dart(new, &p, Some(12)).unwrap();
    assert_eq!(page.id, 12);
    assert!(warnings.is_empty());
    let ids: Vec<u64> = page.root.children.iter().map(|c| c.id).collect();
    assert!(ids[0] != 0 && ids[1] != 0 && ids[0] != ids[1], "{ids:?}");
    assert_eq!(page.root.children[1].props.text, "B");
    // Escapes, '$' escaped, a string over several lines.
    let escaped = "Page(id: 12, name: 'HomePage', route: '/homePage', root: Column(id: 34, children: [Text(id: 56, text: 'It\\'s \\$5\\n\\u{1F600} \\x41'), Text(id: 57, text: '''two\nlines''')]))";
    let (page, _) = page_from_dart(escaped, &p, Some(12)).unwrap_or_else(|e| panic!("{}", errors_text(&e)));
    assert_eq!(page.root.children[0].props.text, "It's $5\n\u{1F600} A");
    assert_eq!(page.root.children[1].props.text, "two\nlines");
}
