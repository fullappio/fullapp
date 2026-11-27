use super::*;

/// Every test project: kitchen_sink and golden/projects/*.json.
fn test_projects() -> Vec<(String, Project)> {
    let mut out = vec![("kitchen_sink".to_string(), crate::export::codegen::kitchen_sink())];
    let mut files: Vec<_> = std::fs::read_dir(crate::repo::root().join("golden/projects")).unwrap().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "json")).map(|f| f.path()).collect();
    files.sort();
    for f in files {
        let p = crate::core::model::project_from_json(&std::fs::read_to_string(&f).unwrap()).unwrap();
        out.push((f.file_stem().unwrap().to_string_lossy().into(), p));
    }
    out
}

fn errors_text(errors: &[DslError]) -> String {
    errors.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n")
}

/// The core guarantee: every page and component of every test project, written in Dart and read back, is the same;
/// written again, the same text.
#[test]
fn every_page_and_component_reads_back_the_same() {
    let (mut pages, mut components) = (0, 0);
    for (name, p) in test_projects() {
        for page in &p.pages {
            let text = page_to_dart(&p, page);
            let (back, warnings) = page_from_dart(&text, &p, Some(page.id)).unwrap_or_else(|e| panic!("{name} › {}:\n{}\n{text}", page.name, errors_text(&e)));
            assert!(back == *page, "{name} › {} changed after Dart and back", page.name);
            assert!(warnings.is_empty(), "{name} › {}: {warnings:?}", page.name);
            assert_eq!(page_to_dart(&p, &back), text, "{name} › {}: written twice, two texts", page.name);
            pages += 1;
        }
        for c in &p.components {
            let text = component_to_dart(&p, c);
            let (back, warnings) = component_from_dart(&text, &p, Some(c.id)).unwrap_or_else(|e| panic!("{name} › {}:\n{}\n{text}", c.name, errors_text(&e)));
            assert!(back == *c, "{name} › component {} changed after Dart and back", c.name);
            assert!(warnings.is_empty(), "{name} › {}: {warnings:?}", c.name);
            components += 1;
        }
    }
    assert!(pages >= 47 && components >= 25, "{pages} pages, {components} components");
}

/// The Dart view is the agent's JSON view (`compact_node`) without the JSON: no node field may be confused with a
/// prop, and every prop name is a Dart argument name.
#[test]
fn widget_arguments_never_collide() {
    let stored: Vec<String> = crate::core::storage::template_value(Kind::Text)["props"].as_object().unwrap().keys().cloned().collect();
    let ident = |s: &str| s.chars().next().is_some_and(|c| c.is_alphabetic() || c == '_') && s.chars().all(|c| c.is_alphanumeric() || c == '_');
    let mut wrong = vec![];
    for spec in crate::widget::ALL {
        let mut args: Vec<String> = ["id", "children", "child", OPTIONS_ARG].map(String::from).to_vec();
        args.extend(NODE_FIELDS.iter().map(|f| node_arg(Some(spec.kind), f)));
        for name in crate::widget::agent_names(spec.kind).iter().chain(&stored) {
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

/// A RiveAnimation's `animations` is its prop (the Rive animations played); its own effects are `widgetAnimations`.
#[test]
fn rive_animations_and_widget_animations_stay_apart() {
    let mut p = small_project();
    let mut rive = Node::new(Kind::RiveAnimation);
    rive.id = 70;
    rive.props.spec.insert("animations".into(), "Idle, Run".into());
    let mut text = Node::new(Kind::Text);
    text.id = 71;
    let fade = crate::core::model::Animation { trigger: crate::core::model::AnimTrigger::OnPageLoad, effect: crate::core::model::Effect::Fade, delay_ms: 0, duration_ms: 600, settings: Default::default() };
    rive.animations.push(fade.clone());
    text.animations.push(fade);
    p.pages[0].root.children = vec![rive, text];
    let dart = page_to_dart(&p, &p.pages[0]);
    assert!(dart.contains("animations: ['Idle', 'Run']") && dart.contains("widgetAnimations: [{'effect': 'Fade', 'trigger': 'OnPageLoad'}]") && dart.contains("Text(id: 71, animations: [{'effect': 'Fade', 'trigger': 'OnPageLoad'}])"), "{dart}");
    assert!(page_from_dart(&dart, &p, Some(12)).unwrap().0 == p.pages[0]);
}

fn small_project() -> Project {
    let mut p = Project::blank("Small");
    p.pages[0] = Page::new("HomePage");
    let page = &mut p.pages[0];
    page.id = 12;
    page.root.id = 34;
    *page.root.props.main_axis_mut() = crate::core::model::MainAxis::SpaceBetween;
    let mut text = Node::new(Kind::Text);
    text.id = 56;
    *text.props.text_mut() = "Hello".into();
    *text.props.font_size_mut() = 24.0;
    *text.props.color_mut() = crate::core::model::ColorRef::Custom([0xFF, 0x57, 0x22, 255]);
    page.root.children.push(text);
    let mut button = Node::new(Kind::Button);
    button.id = 57;
    *button.props.text_mut() = "Go".into();
    page.root.children.push(button);
    p
}

const SMALL: &str = "// FullApp page \"HomePage\" — edit it, then check it (see dsl/README.md).
final homePage = Page(
  id: 12,
  name: 'HomePage',
  route: '/homePage',
  root: Column(
    id: 34,
    mainAxisAlignment: MainAxisAlignment.spaceBetween,
    children: [
      Text('Hello', id: 56, color: Color(0xFFFF5722), fontSize: 24.0),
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

/// The example of README.md is a page as FullApp writes it: read, then written again, the same text.
#[test]
fn the_readme_example_is_a_page_as_written() {
    let example = README.split("```dart\n").nth(1).and_then(|r| r.split("```").next()).unwrap();
    let mut p = Project::blank("Readme");
    p.pages.push(Page::new("DetailsPage"));
    let (page, warnings) = page_from_dart(example, &p, None).unwrap_or_else(|e| panic!("{}", errors_text(&e)));
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(page_to_dart(&p, &page), example);
    // A colour in a stored field may also be written {'Hex': …}.
    let hex = example.replace("route: '/homePage',", "route: '/homePage',\n  background: {'Hex': '#FF5722'},");
    let (page, _) = page_from_dart(&hex, &p, None).unwrap_or_else(|e| panic!("{}", errors_text(&e)));
    assert_eq!(page.background, crate::core::model::ColorRef::Custom([0xFF, 0x57, 0x22, 255]));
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
    assert_eq!(page.root.children[0].props.font_size(), 24.0);
    // New widgets: id 0 or no id; a new page takes the id of the one it replaces.
    let new = "Page(name: 'HomePage', route: '/homePage', root: Column(id: 34, children: [Text(text: 'A'), Text(id: 0, text: 'B')]))";
    let (page, warnings) = page_from_dart(new, &p, Some(12)).unwrap();
    assert_eq!(page.id, 12);
    assert!(warnings.is_empty());
    let ids: Vec<u64> = page.root.children.iter().map(|c| c.id).collect();
    assert!(ids[0] != 0 && ids[1] != 0 && ids[0] != ids[1], "{ids:?}");
    assert_eq!(page.root.children[1].props.text(), "B");
    // Escapes, '$' escaped, a string over several lines.
    let escaped = "Page(id: 12, name: 'HomePage', route: '/homePage', root: Column(id: 34, children: [Text(id: 56, text: 'It\\'s \\$5\\n\\u{1F600} \\x41'), Text(id: 57, text: '''two\nlines''')]))";
    let (page, _) = page_from_dart(escaped, &p, Some(12)).unwrap_or_else(|e| panic!("{}", errors_text(&e)));
    assert_eq!(page.root.children[0].props.text(), "It's $5\n\u{1F600} A");
    assert_eq!(page.root.children[1].props.text(), "two\nlines");
}

#[test]
fn strings_and_numbers_read_back_exactly() {
    for s in ["", "a'b\"c", "$x ${y}", "back\\slash", "tab\tline\nret\r", "\u{1}\u{7f}é😀", "'''", "/* not a comment */ // nor this"] {
        let v = json!(s);
        let text = format!("Page(id: 1, name: 'P', route: '/p', description: {}, root: Column(id: 2))", inline(&v));
        let (page, _) = page_from_dart(&text, &Project::blank("S"), None).unwrap_or_else(|e| panic!("{s:?}: {}", errors_text(&e)));
        assert_eq!(page.description, s);
    }
    let mut p = small_project();
    for x in [0.1f32, 1.0 / 3.0, 1e-7, 123456.79, -2.5, 16777216.0, f32::MAX, f32::MIN_POSITIVE] {
        *p.pages[0].root.children[0].props.font_size_mut() = x;
        let text = page_to_dart(&p, &p.pages[0]);
        let back = page_from_dart(&text, &p, Some(12)).unwrap().0;
        assert_eq!(back.root.children[0].props.font_size().to_bits(), x.to_bits(), "{x}: {text}");
    }
}

fn read_errors(widgets: &str) -> Vec<String> {
    let text = format!("final homePage = Page(\n  id: 12,\n  name: 'HomePage',\n  route: '/homePage',\n  root: Column(\n    id: 34,\n    children: [\n{widgets}\n    ],\n  ),\n);\n");
    match page_from_dart(&text, &small_project(), Some(12)) {
        Ok(_) => vec![],
        Err(e) => e.iter().map(|e| e.to_string()).collect(),
    }
}

/// The mistakes an agent makes, each said where it is, with the widget and the nearest valid name.
#[test]
fn mistakes_are_said_where_they_are() {
    assert_eq!(read_errors("      Txt(id: 56, text: 'Hello'),"), ["8:7: unknown widget Txt; did you mean Text?"]);
    assert_eq!(read_errors("      Text(id: 56, fontsize: 24.0),"), ["8:20: Text #56: unknown argument fontsize; did you mean fontSize?"]);
    assert_eq!(read_errors("      Text(id: 56, fontSize: 'big'),"), ["8:30: Text #56: fontSize can't be 'big': expected a number"]);
    assert_eq!(read_errors("      Text(id: 56, textAlign: 'middle'),"), ["8:31: Text #56: textAlign is one of start, center, end, justify"]);
    assert_eq!(read_errors("      Text('Hello', id: 56),"), Vec::<String>::new());
    assert_eq!(read_errors("      Text('Hello', 'again', id: 56),"), ["8:21: Text takes one text: Text('Hello', style: …)"]);
    assert_eq!(read_errors("      Text(id: 56, text: 'Hello',\n      Text(id: 57),"), ["10:5: found `]` but Text( opened at 8:7 isn't closed: add ) before it"]);
    assert_eq!(read_errors("      Text(id: 56, text: name),"), ["8:26: Text #56: name is a Dart variable or constant FullApp doesn't know here: write the value itself; a variable of the project is a binding (get_formats('bindings'))"]);
    assert_eq!(read_errors("      Text(id: 56, text: 'Hi $name'),"), ["8:30: string interpolation ($name) isn't part of the format: a variable of the project (app state, page state, a constant) is written {{name}} in the text ('Hello {{name}}'), a computed text is a custom function's; \\$ is a dollar sign"]);
    assert_eq!(read_errors("      Text(id: 56, text: 'Hi ${context.watch<AppState>().userName}'),"), Vec::<String>::new());
    assert_eq!(read_errors("      Text(id: 56, color: Colors.red),"), Vec::<String>::new());
    assert_eq!(read_errors("      Text(id: 56, color: Colors.redd),"), ["8:27: Colors.redd isn't a colour FullApp knows: write Colors.<name> (Colors.red, Colors.grey.shade300), Color(0xFFRRGGBB), a theme colour (Theme.of(context).colorScheme.primary or its name 'Primary')"]);
    assert_eq!(read_errors("      Text(id: 56, text: 'a' + 'b'),"), ["8:26: Text #56: a computation (+) isn't kept in a page: write the value itself; a value from a variable is a binding, a condition the binding's Conditional source (get_formats('bindings')), a computation a code expression '{{= a + b}}' in an action or a custom function"]);
    assert_eq!(read_errors("      Padding(child: Text(id: 56)),"), ["8:7: Padding has no padding: add padding: EdgeInsets.all(8)"]);
    assert_eq!(read_errors("      Text(id: 56, text: 'a', text: 'b'),"), ["8:31: Text #56: text is given twice (first at 8:20)"]);
    assert_eq!(read_errors("      Text(id: 56, padding: EdgeInsets.all(8)),"), Vec::<String>::new());
    assert_eq!(read_errors("      Text(id: 56, maxLines: 2.5),"), ["8:30: Text #56: maxLines can't be 2.5: expected a whole number"]);
    // Past an f32 it was "Text (new): invalid type: null, expected f32", without the number nor where it is.
    assert_eq!(read_errors("      Text(id: 56, fontSize: 1e40),"), ["8:30: Text #56: 1e40 is too big: numbers go up to 3.4e38"]);
    // Several mistakes at once are all said, in order.
    let many = read_errors("      Txt(id: 1),\n      Text(id: 2, fontsize: 1),\n      Row(id: 3, mainAxisAlignment: 'middle'),");
    assert_eq!(many.len(), 3, "{many:?}");
    // An unclosed call at the end of the file.
    let open = page_from_dart("Page(id: 1, name: 'P', root: Column(id: 2,", &Project::blank("O"), None).unwrap_err();
    assert_eq!(errors_text(&open), "1:30: Column( is never closed: add ) (the file ended at 1:43)");
    // A component where a page is expected, and something after the page.
    let c = page_from_dart("Component(id: 1, name: 'C', root: Container(id: 2))", &Project::blank("O"), None).unwrap_err();
    assert_eq!(errors_text(&c), "1:1: this file is a component: read it with the component tools");
    let two = page_from_dart("Page(id: 1, name: 'P', root: Column(id: 2)); Page()", &Project::blank("O"), None).unwrap_err();
    assert_eq!(errors_text(&two), "1:46: expected the end of the file after the Page(…) that started at 1:1, found `Page`: a file holds one page");
    let page_arg = page_from_dart("Page(id: 1, nme: 'P', root: Column(id: 2))", &Project::blank("O"), None).unwrap_err();
    assert_eq!(errors_text(&page_arg), "1:13: Page: unknown argument nme; did you mean name?\n1:1: Page: the page has no name: add name: 'MyPage'".lines().rev().collect::<Vec<_>>().join("\n"));
}

/// An id used by another widget of the file or of another page is given anew, with a warning saying where.
#[test]
fn repeated_ids_get_new_ones_with_a_warning() {
    let mut p = small_project();
    let mut other = Page::new("Other");
    other.root.id = 99;
    p.pages.push(other);
    let text = "Page(id: 12, name: 'HomePage', route: '/homePage', root: Column(id: 34, children: [Text(id: 56), Text(id: 56), Text(id: 99)]))";
    let (page, warnings) = page_from_dart(text, &p, Some(12)).unwrap();
    assert_eq!(warnings, [
        "1:107: Text #56: id 56 is already used by another widget of this file: this widget gets a new id",
        "1:121: Text #99: id 99 is already used by another page or component of the project: this widget gets a new id",
    ]);
    let ids: Vec<u64> = page.root.children.iter().map(|c| c.id).collect();
    assert!(ids[0] == 56 && ids[1] != 56 && ids[2] != 99, "{ids:?}");
}

/// Tokens as a tokenizer-like pattern counts them, `[A-Z]?[a-z]+|[A-Z]+(?![a-z])|\d+|\s+|[^\sA-Za-z\d]`: a word or a
/// capitalised part of one, a run of capitals, a number, a run of white space (one token), any other character.
/// Closer to a real tokenizer than characters / 4, which counts every space of the indentation.
fn tokens(s: &str) -> usize {
    let c: Vec<char> = s.chars().collect();
    let (mut i, mut n) = (0, 0);
    let run = |mut i: usize, f: fn(&char) -> bool| { while i < c.len() && f(&c[i]) { i += 1; } i };
    while i < c.len() {
        let x = c[i];
        i = if x.is_ascii_lowercase() || (x.is_ascii_uppercase() && c.get(i + 1).is_some_and(char::is_ascii_lowercase)) {
            run(i + 1, char::is_ascii_lowercase)
        } else if x.is_ascii_uppercase() {
            // (?![a-z]): the last capital of a run followed by a small letter starts the next word.
            let j = run(i, char::is_ascii_uppercase);
            if c.get(j).is_some_and(char::is_ascii_lowercase) { j - 1 } else { j }
        } else if x.is_ascii_digit() {
            run(i, char::is_ascii_digit)
        } else if x.is_whitespace() {
            run(i, |c| c.is_whitespace())
        } else {
            i + 1
        };
        n += 1;
    }
    n
}

#[test]
fn tokens_are_counted_like_the_pattern() {
    // HTML, Parser, ' ', font, Size, ':', ' ', 24, '.', 0, ',', '  \n ', x, é
    assert_eq!(tokens("HTMLParser fontSize: 24.0,  \n xé"), 14);
    assert_eq!(tokens("ABc"), 2);
    assert_eq!(tokens(""), 0);
}

/// Sizes of the Dart view and of the agent's JSON view (get_page) of the biggest page of each test project, for
/// PLAN_MIGRATION.md, in tokens two ways: characters / 4, and `tokens` (white space runs count once):
/// `cargo test dart_view_sizes -- --ignored --nocapture`. Then the cost of the Dart workspace written at the start of
/// each turn.
#[test]
#[ignore = "measurement for PLAN_MIGRATION.md (--nocapture)"]
fn dart_view_sizes() {
    println!("| projet | page | widgets | get_page (JSON compact) | JSON indenté (project.json) | Dart | Dart sans indentation | Dart / get_page |");
    println!("|---|---|---|---|---|---|---|---|");
    let both = |s: &str| format!("{} / {}", s.chars().count() / 4, tokens(s));
    for (name, p) in test_projects() {
        let Some(page) = p.pages.iter().max_by_key(|pg| crate::ai::builder::compact_node(&pg.root).to_string().len()) else { continue };
        let tree = crate::ai::builder::compact_page_root(&page.root).to_string();
        let mut outline = String::new();
        crate::ai::mcp_tools::outline(&page.root, 0, &mut outline);
        let get_page = format!("{outline}\nFull tree:\n{tree}");
        let dart = page_to_dart(&p, page);
        let mut widgets = 0;
        page.root.walk(&mut |_| widgets += 1);
        // The tree as the agent's project.json shows it (format 2, pretty), and the Dart without its indentation.
        let mut saved = serde_json::to_value(&page.root).unwrap();
        crate::core::storage::compact_tree(&mut saved);
        let pretty = serde_json::to_string_pretty(&saved).unwrap();
        let flat: String = dart.lines().map(str::trim_start).collect::<Vec<_>>().join("\n");
        println!("| {name} | {} | {widgets} | {} | {} | {} | {} | {:.0} % / {:.0} % |", page.name, both(&get_page), both(&pretty), both(&dart), both(&flat),
            dart.chars().count() as f64 * 100.0 / get_page.chars().count() as f64, tokens(&dart) as f64 * 100.0 / tokens(&get_page) as f64);
    }
    println!("\n| projet | pages | composants | fichiers Dart | taille | écriture |");
    println!("|---|---|---|---|---|---|");
    let dir = std::env::temp_dir().join(format!("fullapp-dsl-sizes-{}", std::process::id()));
    for (name, p) in test_projects() {
        let _ = std::fs::remove_dir_all(&dir);
        let start = std::time::Instant::now();
        workspace::write_files(&dir, &p).unwrap();
        let took = start.elapsed();
        let files = workspace::files(&p);
        let bytes: usize = files.values().map(String::len).sum();
        println!("| {name} | {} | {} | {} | {} Ko | {:.0} ms |", p.pages.len(), p.components.len(), files.len() - 1, bytes / 1024, took.as_secs_f64() * 1e3);
    }
    let _ = std::fs::remove_dir_all(&dir);
}


/// The format's own values (actions, inspector, bindings, a page's fields) are checked part by part: each mistake is
/// said at the innermost place it is, with its path, the fields it takes and how it is written (T7 bench: the agent
/// learnt these formats from serde's errors, one round trip per field).
#[test]
fn format_mistakes_are_said_where_they_are() {
    let flow = |actions: &str| read_errors(&format!("      Button(id: 57, flows: [{{'trigger': 'OnTap', 'actions': [{actions}]}}]),"));
    assert_eq!(flow("{'ShowSnackBar': {'message': 'Hi'}}"), ["8:63: Button #57: flows[0].actions[0]: ShowSnackBar: millis is missing (its fields: message, millis); it is written {'ShowSnackBar': {'message': 'Saved!', 'millis': 4000}}"]);
    assert_eq!(flow("{'UpdateAppState': {'variable': 'x', 'op': 'Reorder', 'value': ''}}"), ["8:63: Button #57: flows[0].actions[0]: UpdateAppState: unknown variant 'Reorder', expected one of 'Set', 'Toggle', 'Increment', 'Decrement', 'Clear', 'AddToList', 'RemoveFromList', 'RemoveAtIndex', 'InsertAtIndex', 'SetAtIndex', 'ClearList' (its fields: op, value, variable, index); it is written {'UpdateAppState': {'op': 'Increment', 'value': '1', 'variable': 'count'}}"]);
    assert_eq!(flow("{'UpdateAppState': {'variable': 'x', 'op': 'Set', 'value': '1', 'foo': 1}}"), ["8:63: Button #57: flows[0].actions[0]: UpdateAppState: 'foo' isn't one of its fields (its fields: op, value, variable, index); it is written {'UpdateAppState': {'op': 'Increment', 'value': '1', 'variable': 'count'}}"]);
    assert!(flow("{'UpdateAppState': {'variable': 'x', 'op': 'Set', 'value': {'source': 'AppState'}}}")[0].contains("invalid type: map, expected a string (a value is text: '42', 'Hello', or '{{name}}' for a variable)"));
    assert!(flow("{'Foo': {}}")[0].starts_with("8:63: Button #57: flows[0].actions[0]: unknown action 'Foo': did you mean Do? the actions are NavigateTo, NavigateBack, ShowSnackBar,"));
    assert_eq!(flow("{'Do': {'kind': 'wait', 'params': {'millis': 300}}}"), ["8:63: Button #57: flows[0].actions[0]: Do: params are all text: write 'millis': '300', not 300"]);
    assert_eq!(flow("{'Do': {'kind': 'login', 'params': {'email': {'source': 'WidgetState', 'name': '155'}}}}"), ["8:63: Button #57: flows[0].actions[0]: Do: params are all text, email can't be {'name': '155', 'source': 'WidgetState'}: a param holds a value ('300', 'true', 'Hello') or reads a variable as '{{name}}' (app or page state, a constant, an earlier action's result, the trigger's inputs); a binding ({'source': …}) can't be a param"]);
    assert_eq!(flow("{'Do': {'kind': 'waitt', 'params': {}}}"), ["8:63: Button #57: flows[0].actions[0]: Do: unknown action kind 'waitt'; did you mean 'wait'? (every kind and its params: get_formats('actions'))"]);
    assert_eq!(flow("{'Do': {'kind': 'wait', 'params': {'milis': '300'}}}"), ["8:63: Button #57: flows[0].actions[0]: Do: wait has no param 'milis': did you mean 'millis'? its params are millis"]);
    // Inside a Conditional: the nested action, where it is.
    assert_eq!(flow("{'Conditional': {'condition': {'left': 'x', 'op': 'IsTrue', 'right': ''}, 'then': [{'NavigateTo': {}}], 'otherwise': []}}"), ["8:146: Button #57: flows[0].actions[0].Conditional.then[0]: NavigateTo: page is missing (its fields: page); it is written {'NavigateTo': {'page': 12}}"]);
    assert_eq!(read_errors("      Button(id: 57, flows: [{'trigger': 'OnChange', 'actions': []}]),")[0].split(" the triggers are").next().unwrap(), "8:42: Button #57: flows[0].trigger: 'OnChange' isn't a trigger: did you mean 'OnChanged'?");
    assert_eq!(read_errors("      Button(id: 57, flows: [{'actions': []}]),"), ["8:30: Button #57: flows[0]: trigger is missing; it is written {'trigger': 'OnTap', 'actions': [ … ]} (get_formats('actions'))"]);
    assert!(read_errors("      ListView(id: 58, inspector: {'generate': true}),")[0].starts_with("8:35: ListView #58: inspector: 'generate' isn't one of its fields (inspector's fields: additional_properties,"));
    assert_eq!(read_errors("      ListView(id: 58, inspector: {'dynamic': {'variable': 'task', 'value': 'tasks'}}),"), ["8:77: ListView #58: inspector.dynamic.value: invalid type: string \"tasks\", expected struct Binding; it is written {'name': 'showDetails', 'page': 12, 'source': 'PageState'} (get_formats('bindings'))"]);
    assert_eq!(read_errors("      Text(id: 56, bindings: {'text': {'name': 'x'}}),"), ["8:39: Text #56: bindings['text']: source is missing; it is written {'name': 'showDetails', 'page': 12, 'source': 'PageState'} (get_formats('bindings'))"]);
    // A page's fields.
    let page = |text: &str| page_from_dart(text, &small_project(), Some(12)).err().map(|e| errors_text(&e)).unwrap_or_default();
    assert_eq!(page("Page(id: 12, name: 'HomePage', on_load: [{'Wait': {}}], root: Column(id: 34))"), "1:42: Page: on_load[0]: Wait: millis is missing (its fields: millis); it is written {'Wait': {'millis': 800}}");
    assert_eq!(page("Page(id: 12, name: 'HomePage', state: [{'name': 'x', 'type': 'Boolean'}], root: Column(id: 34))"), "1:40: Page: state[0]: ty is missing; it is written {'default': '0', 'is_list': false, 'name': 'count', 'persisted': false, 'ty': 'Integer'} (get_formats('variables'))");
}

/// What an agent naturally writes for the format's own values reads as the files write it: an action without fields
/// as a map, a variable with only its name and type, an item's binding without the generating widget's id.
#[test]
fn natural_format_values_read_the_same() {
    use crate::core::model::{Action, VarType};
    let text = "Page(id: 12, name: 'HomePage', state: [{'name': 'done', 'ty': 'Boolean'}], on_load: [{'NavigateBack': null}], root: Column(id: 34, children: [
      Button(id: 57, flows: [{'trigger': 'OnTap', 'actions': [{'ToggleDarkMode': {}}, {'Conditional': {'condition': {'left': 'done', 'op': 'IsTrue', 'right': ''}, 'then': [{'Terminate': {}}], 'otherwise': []}}]}]),
      ListView(id: 58, inspector: {'dynamic': {'variable': 'task', 'value': {'source': 'AppState', 'name': 'tasks'}}}, children: [
        Text(id: 59, bindings: {'text': {'source': 'DynamicItem', 'name': 'task'}}),
        Text(id: 60, bindings: {'text': {'source': 'DynamicItem', 'name': 'taskIndex', 'page': 7}}),
      ]),
      ListView(inspector: {'dynamic': {'variable': 'row', 'value': {'source': 'AppState', 'name': 'rows'}}}, children: [Text(bindings: {'text': {'source': 'DynamicItem', 'name': 'row.title'}})]),
    ]))";
    let (page, warnings) = page_from_dart(text, &small_project(), Some(12)).unwrap_or_else(|e| panic!("{}", errors_text(&e)));
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(page.state[0], crate::core::model::Variable::new("done", VarType::Boolean, ""));
    assert_eq!(page.on_load, [Action::NavigateBack]);
    let flows = &page.root.children[0].flows[0].actions;
    assert_eq!(flows[0], Action::ToggleDarkMode);
    assert!(matches!(&flows[1], Action::Conditional { then, .. } if then == &[Action::Terminate]));
    let list = &page.root.children[1];
    assert_eq!(list.children[0].props.bindings["text"].page, Some(58));
    assert_eq!(list.children[1].props.bindings["text"].page, Some(7), "a given page is kept");
    let new = &page.root.children[2];
    assert!(new.id != 0 && new.children[0].props.bindings["text"].page == Some(new.id));
}

/// The examples of README.md's formats section read, in a page of a project that has what they name.
#[test]
fn the_readme_format_examples_read() {
    let mut p = small_project();
    let mut items = crate::core::model::Variable::new("items", crate::core::model::VarType::String, "");
    items.is_list = true;
    p.app_state = vec![items, crate::core::model::Variable::new("newItem", crate::core::model::VarType::String, ""), crate::core::model::Variable::new("userName", crate::core::model::VarType::String, "")];
    let mut target = Page::new("Target");
    target.id = 77;
    p.pages.push(target);
    let actions = ["{'NavigateTo': {'page': 12}}", "{'ShowSnackBar': {'message': 'Saved!', 'millis': 4000}}", "{'UpdateAppState': {'variable': 'items', 'op': 'AddToList', 'value': '{{newItem}}'}}", "'NavigateBack'", "{'Do': {'kind': 'navigate_to', 'params': {'page': '12', 'transition': 'Fade'}}}"];
    let widgets = ["Text(text: 'Guest', bindings: {'text': {'source': 'AppState', 'name': 'userName'}})", "ListView(inspector: {'dynamic': {'variable': 'task', 'value': {'source': 'AppState', 'name': 'tasks'}}}, children:\n  [Text(bindings: {'text': {'source': 'DynamicItem', 'name': 'task'}})])"];
    let fields = ["params: [{'name': 'productId', 'ty': 'String'}]", "state: [{'name': 'count', 'ty': 'Integer', 'default': '0'}]"];
    let animated = ["animations: [{'trigger': 'OnPageLoad', 'effect': 'Fade', 'duration_ms': 800}]", "animationOptions: {'OnPageLoad': {'looping': true}}"];
    for x in actions.iter().chain(&widgets).chain(&fields).chain(&animated) {
        assert!(README.contains(x), "README.md doesn't have {x}");
    }
    let text = format!("Page(name: 'Readme', {}, on_load: [{}], root: Column(children: [{}, Text({})]))", fields.join(", "), actions.join(", "), widgets.join(", ").replace("children:\n  [", "children: ["), animated.join(", "));
    let (page, _) = page_from_dart(&text, &p, None).unwrap_or_else(|e| panic!("{}", errors_text(&e)));
    assert_eq!(page.on_load.len(), actions.len());
    assert_eq!((page.params.len(), page.state.len(), page.root.children.len()), (1, 1, 3));
    assert!(page.root.children[2].animations[0].duration_ms == 800 && page.root.children[2].inspector.animation_options[0].looping);
}

/// A component's parameters are `params:` (as a page's), an instance's values `arguments:` (T7 bench, 10: the
/// agent made a component it couldn't give parameters, and both instances showed the same card). Short forms read as
/// the panel stores them (inputs of the parameter's type), are written back the same, and export.
#[test]
fn component_parameters_and_instance_arguments() {
    use crate::core::bindings::{Binding, Input, Source};
    use crate::core::model::{VarType, Variable};
    let mut p = small_project();
    p.app_state.push(Variable::new("cover", VarType::ImagePath, ""));
    let text = "Component(name: 'DestinationCard', params: [{'name': 'title', 'ty': 'String'}, {'name': 'nights', 'ty': 'Integer', 'default': '1'}, {'name': 'image', 'ty': 'ImagePath'}, {'name': 'popular', 'ty': 'Boolean'}], root: Column(children: [Text(bindings: {'text': {'source': 'ComponentParameter', 'name': 'title'}})]))";
    let (card, warnings) = component_from_dart(text, &p, None).unwrap_or_else(|e| panic!("{}", errors_text(&e)));
    assert!(warnings.is_empty());
    let mut nights = Variable::new("nights", VarType::Integer, "1");
    nights.required = true;
    assert_eq!(card.root.inspector.component_parameters[..2], [Variable::new("title", VarType::String, ""), nights]);
    let written = component_to_dart(&p, &card);
    assert!(written.contains("  params: [\n    {'name': 'title', 'ty': 'String'},\n    {'default': '1', 'name': 'nights', 'ty': 'Integer'},"), "{written}");
    assert!(!written.contains("component_parameters"), "{written}");
    assert!(component_from_dart(&written, &p, Some(card.id)).unwrap().0 == card);
    p.components.push(card.clone());
    // An instance, by the component's name, with a value as text, a number, a binding and a whole input.
    let page = "Page(id: 12, name: 'HomePage', root: Column(id: 34, children: [ComponentRef(id: 60, component: 'DestinationCard', arguments: {'title': 'Alpine lodge', 'nights': 5, 'image': {'source': 'AppState', 'name': 'cover'}, 'popular': {'ty': 'String', 'value': 'true'}})]))";
    let (read, _) = page_from_dart(page, &p, Some(12)).unwrap_or_else(|e| panic!("{}", errors_text(&e)));
    let instance = &read.root.children[0];
    assert_eq!(instance.props.component(), card.id);
    let args = &instance.inspector.component_arguments;
    assert_eq!(args["title"], Input::literal(VarType::String, "Alpine lodge"));
    assert_eq!(args["nights"], Input::literal(VarType::Integer, "5"));
    assert_eq!(args["image"], Input { ty: VarType::ImagePath, value: String::new(), variable: Some(Box::new(Binding::new(Source::AppState, "cover"))) });
    assert_eq!(args["popular"], Input::literal(VarType::String, "true"), "a whole input is kept as it is");
    let written = page_to_dart(&p, &read);
    assert!(written.contains(&format!("component: {},\n        arguments: {{\n          'image': {{'name': 'cover', 'page': null, 'source': 'AppState'}},\n          'nights': '5',\n          'popular': {{'ty': 'String', 'value': 'true', 'variable': null}},\n          'title': 'Alpine lodge',\n", card.id)), "{written}");
    assert!(page_from_dart(&written, &p, Some(12)).unwrap().0 == read);
    // Exported with these values.
    p.pages[0] = read;
    let code = crate::export::codegen::page_file(&p, &p.pages[0]).text;
    assert!(code.contains("title: 'Alpine lodge'") && code.contains("nights: 5") && code.contains("image: cover"), "{code}");
    // Mistakes: a parameter it doesn't have, a component that doesn't exist.
    let wrong = page.replace("'title': 'Alpine", "'titel': 'Alpine");
    assert_eq!(errors_text(&page_from_dart(&wrong, &p, Some(12)).unwrap_err()), "1:127: ComponentRef #60: arguments: DestinationCard has no parameter 'titel': did you mean 'title'? its parameters are title, nights, image, popular");
    let missing = page.replace("component: 'DestinationCard'", "component: 'DestinationCards'");
    assert!(errors_text(&page_from_dart(&missing, &p, Some(12)).unwrap_err()).contains("component: no component is named 'DestinationCards'; did you mean 'DestinationCard'?"));
}

/// A component and a page using it by name, put in together (the component's file comes first): the agent needs no id.
#[test]
fn a_new_component_and_its_instance_are_put_in_together() {
    let dir = std::env::temp_dir().join(format!("fullapp-dsl-component-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    crate::ai::builder::write_project_file(&dir, &small_project()).unwrap();
    let src = |text: &str| workspace::Source { shown: String::new(), text: Ok(text.to_string()), target: None, widget: None };
    let put = workspace::put(&dir.join("fullapp"), &[
        src("Component(name: 'Badge', params: [{'name': 'label', 'ty': 'String'}], root: Text(bindings: {'text': {'source': 'ComponentParameter', 'name': 'label'}}))"),
        src("Page(name: 'Badges', root: Column(children: [ComponentRef(component: 'Badge', arguments: {'label': 'New'})]))"),
    ]).unwrap();
    assert!(put.dart_errors.is_empty() && put.ok, "{:?} {}", put.dart_errors, put.report);
    let badge = put.project.components.iter().find(|c| c.name == "Badge").unwrap();
    let page = put.project.pages.iter().find(|pg| pg.name == "Badges").unwrap();
    assert_eq!(page.root.children[0].props.component(), badge.id);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A custom action's arguments are its `arg:<parameter>` params (T7 bench, second pass, 5: the agent wrote them in
/// the catalogue's `arguments` text, which nothing reads; the export called the action with empty values, and no check
/// said so). A value there, or an argument the custom code has no parameter for, is refused.
#[test]
fn custom_action_arguments_are_its_parameters() {
    let mut p = crate::core::model::project_from_json(&std::fs::read_to_string(crate::repo::root().join("golden/projects/tasks.json")).unwrap()).unwrap();
    let file = p.custom_code.iter_mut().find(|f| f.name == "customAction1").expect("tasks has customAction1");
    file.parameters = vec![crate::editor::code::custom::Parameter { name: "oldIndex".into(), ty: "Integer".into(), ..Default::default() }];
    let page = |params: &str| {
        let text = format!("Page(name: 'Try', root: Column(children: [Button(text: 'Go', flows: [{{'trigger': 'OnTap', 'actions': [{{'Do': {{'kind': 'custom_action', 'params': {{'name': 'customAction1', {params}}}}}}}]}}])]))");
        page_from_dart(&text, &p, None).err().map(|e| errors_text(&e)).unwrap_or_default()
    };
    assert_eq!(page("'arguments': 'oldIndex: {{reorderableOldIndex}}'"), "1:103: Button (new): flows[0].actions[0]: Do: custom_action's arguments are params named after its parameters, one each: 'arg:oldIndex': '{{name}}' (its parameters: oldIndex); 'arguments' isn't read");
    assert_eq!(page("'arg:oldIdx': '1'"), "1:103: Button (new): flows[0].actions[0]: Do: customAction1 has no parameter 'oldIdx': did you mean 'arg:oldIndex'? its parameters are oldIndex");
    assert_eq!(page("'arg:oldIndex': '1', 'arguments': ''"), "");
    // The formats say so.
    assert!(formats::actions().contains("- custom_action (Custom Action): name: the custom code's name; arg:<parameter>: each parameter's value"));
}

/// A widget's value read by an action (T7 bench, second pass, 1 and 18: an action couldn't read what was typed in a
/// TextField): `{{widget:<name>}}` names it (a new widget has no id yet), the reader writes its id, the files show the
/// id and read back the same; the export reads the page's `_values`, as a Widget State binding does; the preview too.
#[test]
fn actions_read_a_widgets_value() {
    let mut p = small_project();
    p.app_state.push(crate::core::model::Variable::new("userEmail", crate::core::model::VarType::String, ""));
    p.app_state.push(crate::core::model::Variable::new("volume", crate::core::model::VarType::Double, "0"));
    let text = "Page(id: 12, name: 'HomePage', root: Column(children: [
  TextField(name: 'emailField'),
  Slider(name: 'volumeSlider'),
  Button(text: 'Save', flows: [{'trigger': 'OnTap', 'actions': [
    {'UpdateAppState': {'variable': 'userEmail', 'op': 'Set', 'value': '{{widget:emailField}}'}},
    {'UpdateAppState': {'variable': 'volume', 'op': 'Set', 'value': '{{widget:volumeSlider}}'}},
    {'Conditional': {'condition': {'left': 'widget:emailField', 'op': 'IsEmpty', 'right': ''}, 'then': [{'ShowSnackBar': {'message': 'Type your e-mail', 'millis': 3000}}], 'otherwise': [{'ShowSnackBar': {'message': 'Saved {{widget:emailField}}', 'millis': 3000}}]}}
  ]}]),
]))";
    let (page, warnings) = page_from_dart(text, &p, Some(12)).unwrap_or_else(|e| panic!("{}", errors_text(&e)));
    assert!(warnings.is_empty(), "{warnings:?}");
    let (field, slider, button) = (page.root.children[0].id, page.root.children[1].id, page.root.children[2].id);
    assert!(field != 0 && slider != 0);
    let written = page_to_dart(&p, &page);
    assert!(written.contains(&format!("'value': '{{{{widget:{field}}}}}'")) && written.contains(&format!("'left': 'widget:{field}'")) && written.contains(&format!("'Saved {{{{widget:{field}}}}}'")), "{written}");
    let (back, warnings) = page_from_dart(&written, &p, Some(12)).unwrap();
    assert!(back == page && warnings.is_empty());
    assert_eq!(page_to_dart(&p, &back), written);
    // The export: the value the TextField keeps in _values, in a text, as a value and in a condition.
    p.pages[0] = page.clone();
    let code = crate::export::codegen::page_file(&p, &p.pages[0]).text;
    let value = format!("(((_values['{field}'] ?? ''))?.toString() ?? '')");
    assert!(code.contains(&format!("appState.userEmail = '${{{value}}}';")), "{code}");
    assert!(code.contains(&format!("appState.volume = ((((_values['{slider}'] ?? 0.0)) as num?)?.toDouble() ?? 0.0);")), "{code}");
    assert!(code.contains(&format!("if (({value} == null || '${{{value}}}'.isEmpty)) {{")), "{code}");
    assert!(code.contains(&format!("'Saved ${{{value}}}'")), "{code}");
    // The preview reads what was typed.
    let mut rt = crate::render::Runtime::default();
    rt.vals.entry(field).or_default().text = "ada@example.com".into();
    assert_eq!(rt.resolve(&format!("Saved {{{{widget:{field}}}}}")), "Saved ada@example.com");
    // A name that isn't a widget of the page, or one without a value: said where it is.
    let wrong = text.replace("'{{widget:emailField}}'}}", "'{{widget:emailFeld}}'}}");
    let e = errors_text(&page_from_dart(&wrong, &p, Some(12)).unwrap_err());
    // (Read again, the new widgets get other ids.)
    let _ = (button, slider);
    assert!(e.starts_with("5:75: Button #") && e.contains(": widget:emailFeld: no widget named emailFeld on this page or component (name one with name: 'emailFeld', or write its id; those with one here: emailField (TextField #") && e.contains("), volumeSlider (Slider #"), "{e}");
    let label = text.replace("Slider(name: 'volumeSlider')", "Text(name: 'volumeSlider')");
    assert!(errors_text(&page_from_dart(&label, &p, Some(12)).unwrap_err()).contains("widget:volumeSlider: a Text has no value to read"));
    // An id that isn't there only warns: it reads an empty value.
    let (_, warnings) = page_from_dart(&text.replace("{{widget:volumeSlider}}", "{{widget:999}}"), &p, Some(12)).unwrap();
    assert!(warnings.len() == 1 && warnings[0].contains("widget:999: no widget #999 on this page or component"), "{warnings:?}");
    // The formats say how.
    assert!(formats::actions().contains("{{widget:emailField}}"));
}

/// Animations read and write in a short form (T7 bench, second pass, 17: their format wasn't described and a loop
/// couldn't be found): only what differs from a new effect, values as numbers, the options by trigger; read back
/// exactly, written again the same. An agent's short form reads; mistakes are said with the format.
#[test]
fn animations_go_back_and_forth_in_short() {
    use crate::core::bindings::{Binding, Input, Source};
    use crate::core::model::{AnimTrigger, Effect, VarType};
    let mut p = small_project();
    let text = &mut p.pages[0].root.children[0];
    let mut rotate = crate::editor::property::inspector::new_animation(Effect::Rotate, AnimTrigger::OnPageLoad);
    rotate.duration_ms = 1500;
    rotate.settings.curve = "Linear".into();
    rotate.settings.values.insert("end".into(), Input::literal(VarType::Double, "2.0"));
    rotate.settings.values.insert("begin".into(), Input::literal(VarType::Double, "0.10"));
    let mut tint = crate::editor::property::inspector::new_animation(Effect::Tint, AnimTrigger::OnActionTrigger);
    tint.delay_ms = 200;
    tint.settings.values.insert("color".into(), Input::literal(VarType::Color, "#FF2196F3"));
    tint.settings.values.insert("end".into(), Input { ty: VarType::Double, value: String::new(), variable: Some(Box::new(Binding::new(Source::AppState, "strength"))) });
    tint.settings.original_units = false;
    text.animations = vec![crate::editor::property::inspector::new_animation(Effect::Fade, AnimTrigger::OnPageLoad), rotate, tint];
    text.inspector.animation_options[0].looping = true;
    text.inspector.animation_options[1].apply_initial = false;
    let written = page_to_dart(&p, &p.pages[0]);
    assert!(written.contains("{'effect': 'Fade', 'trigger': 'OnPageLoad'}"), "{written}");
    assert!(written.contains("'duration_ms': 1500,") && written.contains("'curve': 'Linear',") && !written.contains("'delay_ms': 0"), "{written}");
    assert!(written.contains("'values': {'begin': {'ty': 'Double', 'value': '0.10', 'variable': null}, 'end': 2.0}"), "{written}");
    assert!(written.contains("'color': '#FF2196F3'") && written.contains("'original_units': false"), "{written}");
    assert!(written.contains("animationOptions: {\n") && written.contains("'OnActionTrigger': {'apply_initial': false},") && written.contains("'OnPageLoad': {'looping': true},"), "{written}");
    assert!(!written.contains("animation_options"), "{written}");
    let (back, warnings) = page_from_dart(&written, &p, Some(12)).unwrap_or_else(|e| panic!("{}\n{written}", errors_text(&e)));
    assert!(back == p.pages[0] && warnings.is_empty());
    assert_eq!(page_to_dart(&p, &back), written);
    // As an agent writes it.
    let agent = "Page(id: 12, name: 'HomePage', root: Column(children: [Icon(animations: [{'trigger': 'OnPageLoad', 'effect': 'Rotate', 'duration_ms': 1200, 'settings': {'curve': 'Linear', 'values': {'end': 1}}}], animationOptions: {'OnPageLoad': {'looping': true, 'reverse': true}})]))";
    let (page, _) = page_from_dart(agent, &p, Some(12)).unwrap_or_else(|e| panic!("{}", errors_text(&e)));
    let icon = &page.root.children[0];
    assert_eq!((icon.animations[0].duration_ms, icon.animations[0].delay_ms, icon.animations[0].settings.curve.as_str()), (1200, 0, "Linear"));
    assert_eq!(icon.animations[0].settings.values["end"], Input::literal(VarType::Double, "1"));
    assert!(icon.inspector.animation_options[0].looping && icon.inspector.animation_options[0].reverse && icon.inspector.animation_options[1] == Default::default());
    // Mistakes, with the format.
    let err = |dart: &str| errors_text(&page_from_dart(&agent.replace("animationOptions: {'OnPageLoad': {'looping': true, 'reverse': true}}", dart), &p, Some(12)).unwrap_err());
    let e = err("animationOptions: {'OnPageLoad': {'loop': true}}");
    assert!(e.contains("Icon (new): animationOptions['OnPageLoad']: 'loop' isn't an option: ") && e.ends_with("the options are apply_initial, apply_same, hide_before, looping, reverse"), "{e}");
    let e = err("animationOptions: {'OnLoad': {'looping': true}}");
    assert!(e.contains("'OnLoad' isn't a trigger of animations: ") && e.ends_with("they are 'OnPageLoad', 'OnActionTrigger'"), "{e}");
    let wrong = agent.replace("'duration_ms': 1200", "'duration': 1200");
    let e = errors_text(&page_from_dart(&wrong, &p, Some(12)).unwrap_err());
    assert!(e.contains("animations[0]: ") && e.contains("'duration' isn't one of its fields") && e.contains("get_formats('animations')"), "{e}");
    // The formats describe every effect and the options.
    let topic = formats::animations();
    for effect in Effect::ALL {
        assert!(topic.contains(&format!("- '{}': ", serde_json::to_value(effect).unwrap().as_str().unwrap())), "{effect:?}");
    }
    assert!(topic.contains("animationOptions: {'OnPageLoad': {'looping': true}}") && topic.contains("- looping: "));
}

/// One widget of a big page, read and sent back alone (T7 bench, second pass, 15: reading 8 whole medica pages cost
/// 5 $): the widget and its children as the page's file writes them; read back in place, the rest of the page as it
/// is; the ids of the page and of the project kept; generated children's items above it known.
#[test]
fn one_widget_goes_back_and_forth_alone() {
    let p = crate::core::model::project_from_json(&std::fs::read_to_string(crate::repo::root().join("golden/projects/medica.json")).unwrap()).unwrap();
    let mut done = 0;
    for page in &p.pages {
        let mut ids = vec![];
        page.root.walk(&mut |n| ids.push(n.id));
        for id in ids.into_iter().step_by(7) {
            let text = workspace::widget_text_of(&p, &page.name, &id.to_string()).unwrap();
            assert!(text.starts_with(&format!("// FullApp page \"{}\", widget ", page.name)), "{text}");
            let (root, warnings) = widget_from_dart(&text, &p, page.id, &page.root, id, true).unwrap_or_else(|e| panic!("{} #{id}: {}\n{text}", page.name, errors_text(&e)));
            assert!(root == page.root, "{} #{id} changed after Dart and back", page.name);
            assert!(warnings.is_empty(), "{warnings:?}");
            done += 1;
        }
    }
    assert!(done > 100, "{done}");
    // A change: the widget's own, a new child gets a fresh id, the rest is the same.
    let page = &p.pages[0];
    let target = page.root.children.iter().find(|c| !c.children.is_empty()).unwrap();
    let text = workspace::widget_text_of(&p, &page.name, &target.id.to_string()).unwrap();
    let edited = text.replacen("children: [", "children: [\n    Text(text: 'Added alone'),", 1);
    let (root, _) = widget_from_dart(&edited, &p, page.id, &page.root, target.id, true).unwrap_or_else(|e| panic!("{}\n{edited}", errors_text(&e)));
    let new = root.find(target.id).unwrap();
    assert_eq!(new.children[0].props.text(), "Added alone");
    let mut all = HashSet::new();
    p.pages.iter().map(|x| &x.root).chain(p.components.iter().map(|c| &c.root)).for_each(|r| r.walk(&mut |n| { all.insert(n.id); }));
    assert!(!all.contains(&new.children[0].id));
    let mut restored = root.clone();
    restored.find_mut(target.id).unwrap().children.remove(0);
    assert!(restored == page.root);
    // Mistakes are said in the widget's text; a whole page there is refused.
    let e = widget_from_dart(&text.replacen("(", "(fontsize: 3, ", 1), &p, page.id, &page.root, target.id, true).unwrap_err();
    assert!(errors_text(&e).contains("unknown argument fontsize"), "{}", errors_text(&e));
    let whole = page_to_dart(&p, page);
    assert!(errors_text(&widget_from_dart(&whole, &p, page.id, &page.root, target.id, true).unwrap_err()).contains("this is a whole page: send it without a widget"));
    // The outline lists the widgets to pick from.
    let outline = workspace::outline_of(&p, &page.name).unwrap();
    assert!(outline.contains(&format!("#{}", target.id)) && outline.len() < whole.len() / 3, "{} vs {}", outline.len(), whole.len());
}

/// The agent's commands with the new forms: `--check-dart` then `--apply-dart` of a new page whose button keeps what was
/// typed and whose loader spins forever; the file applied is rewritten with the ids, and checks again unchanged.
#[test]
fn widget_values_and_animations_through_the_commands() {
    let dir = std::env::temp_dir().join(format!("fullapp-dsl-commands-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut p = small_project();
    p.app_state.push(crate::core::model::Variable::new("userEmail", crate::core::model::VarType::String, ""));
    crate::ai::builder::write_project_file(&dir, &p).unwrap();
    let file = dir.join(workspace::DIR).join("pages/login.dart");
    std::fs::write(&file, "final login = Page(name: 'Login', root: Column(children: [
  TextField(name: 'emailField'),
  Button(text: 'Go', flows: [{'trigger': 'OnTap', 'actions': [{'UpdateAppState': {'variable': 'userEmail', 'op': 'Set', 'value': '{{widget:emailField}}'}}]}]),
  ProgressBar(animations: [{'trigger': 'OnPageLoad', 'effect': 'Rotate', 'duration_ms': 1500, 'settings': {'curve': 'Linear'}}], animationOptions: {'OnPageLoad': {'looping': true}}),
]));
").unwrap();
    let (ok, report) = workspace::check_in(&file, false, &dir);
    assert!(ok, "{report}");
    let (ok, report) = workspace::check_in(&file, true, &dir);
    assert!(ok && report.contains("Applied to "), "{report}");
    let applied = crate::core::model::project_from_json(&std::fs::read_to_string(dir.join(crate::ai::builder::PROJECT_FILE)).unwrap()).unwrap();
    let login = applied.pages.iter().find(|pg| pg.name == "Login").unwrap();
    let (field, bar) = (&login.root.children[0], &login.root.children[2]);
    assert!(bar.inspector.animation_options[0].looping && bar.animations[0].duration_ms == 1500);
    let rewritten = std::fs::read_to_string(&file).unwrap();
    assert!(rewritten.contains(&format!("'{{{{widget:{}}}}}'", field.id)) && rewritten.contains("animationOptions: {'OnPageLoad': {'looping': true}}"), "{rewritten}");
    let (ok, report) = workspace::check_in(&file, true, &dir);
    assert!(ok && report.contains("Nothing to apply"), "{report}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Flutter's forms (PLAN_CODE_PROPRE.md, phase 0) read as the format's: the same page either way.
#[test]
fn flutter_forms_read_as_the_format() {
    let mut p = small_project();
    p.app_state = vec![crate::core::model::Variable::new("count", crate::core::model::VarType::Integer, "0"), crate::core::model::Variable::new("dark", crate::core::model::VarType::Boolean, "false")];
    let mut target = Page::new("Details");
    target.id = 77;
    p.pages.push(target);
    let page = |widgets: &str| {
        let text = format!("Page(id: 12, name: 'HomePage', route: '/homePage', root: Column(id: 34, children: [{widgets}]))");
        let (page, _) = page_from_dart(&text, &p, Some(12)).unwrap_or_else(|e| panic!("{widgets}\n{}", errors_text(&e)));
        page
    };
    let same = |flutter: &str, format: &str| {
        let (a, b) = (page(flutter), page(format));
        assert!(a == b, "{flutter}\n{}\n---\n{format}\n{}", page_to_dart(&p, &a), page_to_dart(&p, &b));
    };
    same("Text('Hi', id: 1, style: TextStyle(fontSize: 18, fontWeight: FontWeight.bold, color: Colors.red))", "Text(id: 1, text: 'Hi', fontSize: 18, fontWeight: 700, color: '#F44336')");
    same("Text('Hi', id: 1, style: Theme.of(context).textTheme.titleLarge, textAlign: TextAlign.center)", "Text(id: 1, text: 'Hi', themeStyle: 'Title Large', textAlign: 'center')");
    same("Padding(padding: EdgeInsets.symmetric(horizontal: 16), child: Text('Hi', id: 1))", "Text(id: 1, text: 'Hi', padding: [16, 0, 16, 0])");
    same("Center(child: Icon(Icons.home, id: 1, color: Theme.of(context).colorScheme.primary))", "Icon(id: 1, icon: 'home', color: 'Primary', spec: {'align_self': '0,0'})");
    same("Expanded(flex: 2, child: Text('Hi', id: 1))", "Text(id: 1, text: 'Hi', flex: 2)");
    same("SizedBox(width: 120, child: Text('Hi', id: 1))", "Text(id: 1, text: 'Hi', width: 120, width_mode: 'Fixed')");
    same("Container(id: 1, color: Color(0x80FF0000), padding: EdgeInsets.all(8), child: Text('Hi', id: 2))", "Container(id: 1, fillColor: '#80FF0000', padding: [8, 8, 8, 8], children: [Text(id: 2, text: 'Hi')])");
    same("FilledButton(id: 5, onPressed: () => context.pushNamed('Details'), child: Text('Go'))", "Button(id: 5, text: 'Go', flows: [{'trigger': 'OnTap', 'actions': [{'NavigateTo': {'page': 77}}]}])");
    same("TextButton(id: 5, onPressed: () { context.read<AppState>().count++; context.pop(); }, child: Text('Go'))",
        "Button(id: 5, text: 'Go', fillColor: null, color: 'Primary', flows: [{'trigger': 'OnTap', 'actions': [{'UpdateAppState': {'variable': 'count', 'op': 'Increment', 'value': '1'}}, 'NavigateBack']}])");
    same("Switch(id: 5, value: context.watch<AppState>().dark, onChanged: (v) => context.read<AppState>().dark = v)",
        "Switch(id: 5, bindings: {'checked': {'source': 'AppState', 'name': 'dark'}}, flows: [{'trigger': 'OnToggledOn', 'actions': [{'UpdateAppState': {'variable': 'dark', 'op': 'Set', 'value': 'true'}}]}, {'trigger': 'OnToggledOff', 'actions': [{'UpdateAppState': {'variable': 'dark', 'op': 'Set', 'value': 'false'}}]}])");
    same("GestureDetector(onTap: () => ScaffoldMessenger.of(context).showSnackBar(const SnackBar(content: Text('Saved!'))), child: Text('Hi', id: 1))",
        "Text(id: 1, text: 'Hi', flows: [{'trigger': 'OnTap', 'actions': [{'ShowSnackBar': {'message': 'Saved!', 'millis': 4000}}]}])");
    // What the builder can't keep is said where it is, with what to write.
    let errors = |widgets: &str| {
        let text = format!("Page(id: 12, name: 'HomePage', route: '/homePage', root: Column(id: 34, children: [{widgets}]))");
        page_from_dart(&text, &p, Some(12)).err().map(|e| errors_text(&e)).unwrap_or_default()
    };
    assert!(errors("Text(count > 0 ? 'Some' : 'None')").contains("a condition (a ? b : c)"));
    assert!(errors("FilledButton(onPressed: () => context.pushNamed('Nowhere'), child: Text('Go'))").contains("no page is named 'Nowhere'"));
    assert!(errors("FilledButton(onPressed: () { if (true) context.pop(); }, child: Text('Go'))").contains("`if` in an action"));
    assert!(errors("FilledButton(onPressed: () => context.read<AppState>().cuont = 1, child: Text('Go'))").contains("did you mean count?"));
}

/// `Image.asset` names an image of the project as it keeps it, or as the exported app names it (T7 bench, phase 0,
/// 16: the agent wrote the exported name, the image was missing).
#[test]
fn an_asset_image_is_the_projects() {
    let p = crate::core::model::project_from_json(&std::fs::read_to_string(crate::repo::root().join("golden/projects/vocostar.json")).unwrap()).unwrap();
    let read = |path: &str| {
        let text = format!("Page(name: 'Try', root: Column(children: [Image.asset('{path}', id: 9)]))");
        page_from_dart(&text, &p, None).map(|(page, _)| page.root.children[0].props.image_path().clone()).map_err(|e| errors_text(&e))
    };
    let kept = "vocostar.media/logo_vocostar_158a2cc9e9d6108d.png";
    assert_eq!(read(kept).unwrap(), kept);
    assert_eq!(read(&crate::render::media::export_path(kept)).unwrap(), kept);
    assert_eq!(read("assets/images/logo_vocostar_158a2cc9e9d6108d.png").unwrap(), kept);
    assert!(read("assets/images/nothing.png").unwrap_err().contains("the project has no image assets/images/nothing.png: its images are"));
}

/// A page's settings are written as Flutter's `Scaffold(appBar: AppBar(…), …)` and read back the same (phase 0 bis:
/// the agent read `app_bar: {…}`, the names of project.json).
#[test]
fn page_settings_are_a_scaffold() {
    use crate::core::model::{AppBar, ColorRef};
    let mut p = small_project();
    let bars = [
        AppBar { title: "My Tasks".into(), ..AppBar::default() },
        AppBar { title: "Shop".into(), center_title: true, elevation: 0.0, back_button: true, fill: ColorRef::theme("Secondary"), ..AppBar::default() },
        AppBar { title: "Styled".into(), title_style: "Title Large".into(), text_color: ColorRef::Custom([0, 0, 0, 255]), toolbar_height: Some(72.0), ..AppBar::default() },
        AppBar { title: "".into(), appbar_height: Some(0.0), toolbar_height: Some(0.0), button_color: ColorRef::Custom([0, 0, 0, 255]), ..AppBar::default() },
        AppBar { title: "Same".into(), text_color: ColorRef::theme("Primary Text"), button_color: ColorRef::theme("Primary Text"), ..AppBar::default() },
    ];
    for bar in bars {
        let page = &mut p.pages[0];
        page.app_bar = Some(bar.clone());
        page.background = ColorRef::Custom([0, 0, 0, 255]);
        page.fab = Some("add".into());
        page.disable_resize_to_avoid_bottom_inset = true;
        let text = page_to_dart(&p, &p.pages[0]);
        assert!(text.contains("root: Scaffold(\n    appBar: ") && !text.contains("app_bar:") && !text.contains("background:") && !text.contains("fab:"), "{bar:?}\n{text}");
        assert!(text.contains("backgroundColor: Color(0xFF000000)") && text.contains("floatingActionButton: FloatingActionButton(onPressed: () {}, child: Icon(Icons.add))") && text.contains("resizeToAvoidBottomInset: false"), "{text}");
        let (back, warnings) = page_from_dart(&text, &p, Some(12)).unwrap_or_else(|e| panic!("{}\n{text}", errors_text(&e)));
        assert!(back == p.pages[0] && warnings.is_empty(), "{bar:?}\n{text}\n{warnings:?}");
    }
    // The first one, as the agent reads it.
    p.pages[0].app_bar = Some(AppBar { title: "My Tasks".into(), ..AppBar::default() });
    p.pages[0].background = Page::new("x").background;
    p.pages[0].fab = None;
    p.pages[0].disable_resize_to_avoid_bottom_inset = false;
    let text = page_to_dart(&p, &p.pages[0]);
    assert!(text.contains("  root: Scaffold(\n    appBar: AppBar(title: Text('My Tasks'), automaticallyImplyLeading: false),\n    body: Column(\n      id: 34,"), "{text}");
}

/// An API call is a call: `http.get(Uri.parse(…))` (its result `final x = await …`), or a call of the API Calls tab
/// as the exported code calls it; written back the same way.
#[test]
fn api_calls_are_calls() {
    let mut p = small_project();
    p.api_calls = serde_json::from_value(serde_json::json!([{ "name": "GetUsers", "group": "", "method": "GET", "url": "https://example.com/users", "headers": [], "query": [], "body_type": "JSON", "body": "", "variables": [{ "name": "userId", "ty": "String", "default": "" }], "json_paths": [], "private": false, "cache": false, "decode_json": true, "escape": true }])).unwrap();
    let text = "Page(id: 12, name: 'HomePage', route: '/homePage', root: Column(id: 34, children: [FilledButton(id: 5, onPressed: () async {
      final users = await http.get(Uri.parse('https://example.com/users'));
      await http.post(Uri.parse('https://example.com/items'), headers: {'Content-Type': 'application/json'}, body: '{\"a\": 1}');
      await GetUsersCall.call(userId: '42');
    }, child: Text('Load'))]))";
    let (page, _) = page_from_dart(text, &p, Some(12)).unwrap_or_else(|e| panic!("{}", errors_text(&e)));
    let flows = serde_json::to_value(&page.root.children[0].flows).unwrap();
    let actions = &flows[0]["actions"];
    assert_eq!(actions[0]["Do"]["kind"], "api_call");
    assert_eq!((actions[0]["Do"]["output"].as_str(), actions[0]["Do"]["params"]["method"].as_str(), actions[0]["Do"]["params"]["url"].as_str()), (Some("users"), Some("GET"), Some("https://example.com/users")));
    assert_eq!(actions[1]["Do"]["params"]["headers"], "Content-Type: application/json");
    assert_eq!(actions[2]["Do"]["params"]["call"], "GetUsers");
    assert_eq!(actions[2]["Do"]["params"]["arg:userId"], "42");
    let written = page_to_dart(&p, &page);
    assert!(written.contains("final users = await http.get(Uri.parse('https://example.com/users'));") && written.contains("await GetUsersCall.call(userId: '42');") && !written.contains("flows:"), "{written}");
    assert!(page_from_dart(&written, &p, Some(12)).unwrap().0 == page);
    // An unknown call, a local variable that isn't an API call's result.
    let errors = |code: &str| {
        let text = format!("Page(id: 12, name: 'HomePage', route: '/homePage', root: Column(id: 34, children: [FilledButton(onPressed: () async {{ {code} }}, child: Text('Go'))]))");
        page_from_dart(&text, &p, Some(12)).err().map(|e| errors_text(&e)).unwrap_or_default()
    };
    assert!(errors("await GetUserCall.call();").contains("its calls are GetUsersCall"), "{}", errors("await GetUserCall.call();"));
    assert!(errors("final x = 3;").contains("a local variable is only an API call's result"), "{}", errors("final x = 3;"));
}

/// What a model writes on the builder's kinds with Flutter's names (T7 bench, phase 0: `Button(textColor: …)`,
/// `ListView(primary: false, inspector: …)`, `colorScheme.secondaryBackground`).
#[test]
fn flutter_names_on_the_builders_widgets() {
    let mut p = crate::core::model::project_from_json(&std::fs::read_to_string(crate::repo::root().join("golden/projects/tasks.json")).unwrap()).unwrap();
    p.app_state.push(crate::core::model::Variable { is_list: true, ..crate::core::model::Variable::new("tasks", crate::core::model::VarType::String, "") });
    let read = |widgets: &str| {
        let text = format!("Page(name: 'Try', root: Column(children: [{widgets}]))");
        page_from_dart(&text, &p, None).map(|(page, _)| page).map_err(|e| errors_text(&e))
    };
    let page = read("Button(text: 'Go', textColor: Colors.white, backgroundColor: Theme.of(context).colorScheme.secondaryBackground)").unwrap();
    let b = serde_json::to_value(&page.root.children[0].props).unwrap();
    let same = read("Button(text: 'Go', color: '#FFFFFF', fillColor: 'Secondary Background')").unwrap();
    assert!(page.root.children[0].props == same.root.children[0].props, "{b}");
    let list = read("ListView(shrinkWrap: true, primary: false, inspector: {'dynamic': {'variable': 'task', 'value': {'source': 'AppState', 'name': 'tasks'}}}, children: [Text('x')])").unwrap();
    let inspector = &list.root.children[0].inspector;
    assert!(inspector.dynamic.is_some() && list.root.children[0].props.spec.get("primary").is_some_and(|v| v == "false"), "{inspector:?}");
}

/// An AppBar's title keeps a theme text style and a colour: given as the Text's own props they are read, what the bar
/// can't keep is said (T7 bench, phase 0 bis, 2: fontSize and fontWeight were dropped without a word).
#[test]
fn an_app_bar_title_says_what_it_keeps() {
    let p = small_project();
    let read = |title: &str| {
        let text = format!("Page(name: 'Try', root: Scaffold(appBar: AppBar(title: {title}), body: Column()))");
        page_from_dart(&text, &p, None).map_err(|e| errors_text(&e)).unwrap()
    };
    let (page, warnings) = read("Text('Home', themeStyle: 'Headline Medium', color: 'Primary')");
    let bar = page.app_bar.unwrap();
    assert_eq!((bar.title_style.as_str(), &bar.text_color), ("Headline Medium", &crate::core::model::ColorRef::theme("Primary")));
    assert!(warnings.is_empty(), "{warnings:?}");
    let (page, warnings) = read("Text('Home', style: TextStyle(fontSize: 28, fontWeight: FontWeight.bold, color: Colors.white))");
    assert_eq!(page.app_bar.unwrap().text_color, crate::core::model::ColorRef::Custom([255, 255, 255, 255]));
    assert!(warnings.len() == 2 && warnings.iter().all(|w| w.contains("the title keeps a theme text style and a colour only")), "{warnings:?}");
}

/// A Calendar's day chosen is its `onChanged` (T7 bench, phase 0 bis, 11: refused as « a function here »).
#[test]
fn a_calendar_has_on_changed() {
    let mut p = small_project();
    p.app_state = vec![crate::core::model::Variable::new("day", crate::core::model::VarType::DateTime, "")];
    let text = "Page(id: 12, name: 'HomePage', route: '/homePage', root: Column(id: 34, children: [Calendar(id: 5, onChanged: (value) => context.read<AppState>().day = value)]))";
    let (page, _) = page_from_dart(text, &p, Some(12)).unwrap_or_else(|e| panic!("{}", errors_text(&e)));
    let flows = serde_json::to_value(&page.root.children[0].flows).unwrap();
    assert_eq!((flows[0]["trigger"].as_str(), flows[0]["actions"][0]["UpdateAppState"]["value"].as_str()), (Some("OnChanged"), Some("{{widget:5}}")), "{flows}");
    let written = page_to_dart(&p, &page);
    assert!(written.contains("onChanged: (value) => context.read<AppState>().day = value") && page_from_dart(&written, &p, Some(12)).unwrap().0 == page, "{written}");
}

/// A binding under a key its widget doesn't have did nothing and was taken without a word (T7 bench review:
/// `'title'` on a ListTile, whose title is bound under 'text'): it is refused at its place, with the key meant.
#[test]
fn a_binding_under_a_key_the_widget_lacks_is_refused_where_it_is() {
    let mut p = Project::blank("Keys");
    p.app_state.push(crate::core::model::Variable::new("userName", crate::core::model::VarType::String, "Ann"));
    let page = |tile: &str| format!("Page(name: 'Profile', root: Column(children: [\n  {tile},\n]))");
    let read = |tile: &str| page_from_dart(&page(tile), &p, None).map(|(pg, _)| pg).map_err(|e| errors_text(&e));
    // The title's key: 'text' (the prop named title is bound under it).
    let e = read("ListTile(title: 'Guest', bindings: {'title': {'source': 'AppState', 'name': 'userName'}})").unwrap_err();
    assert_eq!(e, "2:39: ListTile (new): bindings: a ListTile has no binding 'title', it would do nothing; did you mean 'text'? (title is bound under 'text')");
    // A Flutter name, a misspelt key: the nearest.
    let e = read("Text('Hi', bindings: {'fontSize': {'source': 'AppState', 'name': 'userName'}})").unwrap_err();
    assert!(e.contains("2:25: Text (new): bindings: a Text has no binding 'fontSize'") && e.ends_with("did you mean 'font_size'?"), "{e}");
    let e = read("Text('Hi', bindings: {'colr': {'source': 'AppState', 'name': 'userName'}})").unwrap_err();
    assert!(e.ends_with("did you mean 'color'?"), "{e}");
    // Nothing near: the keys the widget has.
    let e = read("Divider(bindings: {'zzz': {'source': 'AppState', 'name': 'userName'}})").unwrap_err();
    assert!(e.contains("2:22: Divider (new): bindings: a Divider has no binding 'zzz', it would do nothing; a Divider binds border_width, color, end_indent, indent, line_width, and what every widget does: visible, width, height, flex"), "{e}");
    // A prop that can't come from a variable says so.
    let e = read("Text('Hi', bindings: {'textAlign': {'source': 'AppState', 'name': 'userName'}})").unwrap_err();
    assert!(e.contains("textAlign can't come from a variable; a Text binds"), "{e}");
    // The keys it has are read, in a widget's own or every widget's; a page binds only its background.
    let tile = read("ListTile(title: 'Guest', bindings: {'text': {'source': 'AppState', 'name': 'userName'}, 'visible': {'source': 'AppState', 'name': 'userName'}})").unwrap();
    assert_eq!(tile.root.children[0].props.bindings.keys().collect::<Vec<_>>(), ["text", "visible"]);
    let e = page_from_dart("Page(name: 'P', bindings: {'color': {'source': 'AppState', 'name': 'userName'}}, root: Column())", &p, None).unwrap_err();
    assert!(errors_text(&e).starts_with("1:28: Page: bindings: a page has no binding 'color'"), "{}", errors_text(&e));
    // The same in one widget sent alone (get_page_dart with widget).
    let (pg, _) = page_from_dart(&page("Text('Hi', id: 7)"), &p, None).unwrap();
    p.pages.push(pg.clone());
    let e = widget_from_dart("Text('Hi', id: 7, bindings: {'title': {'source': 'AppState', 'name': 'userName'}})", &p, pg.id, &pg.root, 7, true).unwrap_err();
    assert!(errors_text(&e).starts_with("1:30: Text #7: bindings: a Text has no binding 'title'"), "{}", errors_text(&e));
}

/// Flutter's form of a binding, an argument set from a variable: its key is the prop's, and a prop that can't come
/// from a variable says so instead of naming a key that would be refused.
#[test]
fn an_argument_set_from_a_variable_binds_the_props_key() {
    let mut p = Project::blank("Keys");
    p.app_state.push(crate::core::model::Variable::new("on", crate::core::model::VarType::Boolean, "true"));
    p.app_state.push(crate::core::model::Variable::new("size", crate::core::model::VarType::Double, "12"));
    let read = |w: &str| page_from_dart(&format!("Page(name: 'P', root: Column(children: [{w}]))"), &p, None).map(|(pg, _)| pg).map_err(|e| errors_text(&e));
    let pg = read("Switch(value: context.watch<AppState>().on)").unwrap();
    assert!(pg.root.children[0].props.bindings.contains_key("checked"));
    let e = read("Text('Hi', fontSize: context.watch<AppState>().size)").unwrap_err();
    assert!(e.contains("bindings: {'font_size': {'source': 'AppState', 'name': 'size'}}"), "{e}");
    let e = read("Text('Hi', textAlign: context.watch<AppState>().size)").unwrap_err();
    assert!(e.contains("textAlign can't come from a variable (the app state variable size): a Text binds"), "{e}");
}

/// An old project with a binding under a key its widget doesn't have opens and keeps it: its diagnostics say it at
/// its widget, its page reads back the same, and only a binding the agent adds is refused.
#[test]
fn an_old_projects_binding_under_a_key_the_widget_lacks_stays_and_is_said() {
    let mut p = Project::blank("Old");
    p.app_state.push(crate::core::model::Variable::new("userName", crate::core::model::VarType::String, "Ann"));
    let mut tile = Node::new(Kind::ListTile);
    tile.props.bindings.insert("title".into(), crate::core::bindings::Binding::new(crate::core::bindings::Source::AppState, "userName"));
    let id = tile.id;
    p.pages[0].root.children.push(tile);
    let page = p.pages[0].id;
    let p = crate::core::model::project_from_json(&crate::core::model::project_to_json(&p)).unwrap();
    assert!(p.pages[0].root.find(id).unwrap().props.bindings.contains_key("title"));
    // Said at its widget, as a warning: the project still previews and exports.
    let d: Vec<_> = crate::core::diagnostics::of_project(&p).into_iter().filter(|d| d.message.contains("'title'")).collect();
    assert_eq!(d.len(), 1);
    assert_eq!((d[0].at, d[0].blocks_export, d[0].severity), (Some((page, id)), false, crate::core::diagnostics::Severity::Warning));
    assert_eq!(crate::core::diagnostics::describe(&p, &d[0]), format!("{} › ListTile #{id}: bindings: a ListTile has no binding 'title', it would do nothing; did you mean 'text'? (title is bound under 'text')", p.pages[0].name));
    // Its page, as Dart and as the agent's project.json, reads back the same.
    let text = page_to_dart(&p, &p.pages[0]);
    assert!(page_from_dart(&text, &p, Some(page)).unwrap().0 == p.pages[0]);
    let (loaded, unknown) = crate::ai::builder::load_agent_project_checked(&crate::core::model::project_to_json(&p), &p).unwrap();
    assert!(unknown.is_empty() && loaded.pages[0] == p.pages[0]);
    // One the agent adds on another widget is refused, in both.
    let added = text.replacen("children: [", "children: [Text('Hi', bindings: {'title': {'source': 'AppState', 'name': 'userName'}}), ", 1);
    assert!(errors_text(&page_from_dart(&added, &p, Some(page)).unwrap_err()).contains("Text (new): bindings: a Text has no binding 'title'"));
    let mut json: serde_json::Value = serde_json::from_str(&crate::core::model::project_to_json(&p)).unwrap();
    json["pages"][0]["root"]["children"].as_array_mut().unwrap().push(serde_json::json!({ "kind": "Text", "props": { "bindings": { "title": { "source": "AppState", "name": "userName" } } } }));
    let e = crate::ai::builder::load_agent_project_checked(&json.to_string(), &p).unwrap_err();
    assert!(e.contains("Text (new): bindings: a Text has no binding 'title'"), "{e}");
}

/// Every binding of every test project is under a key its widget has (else the readers would refuse their pages).
#[test]
fn every_test_projects_binding_has_a_key_of_its_widget() {
    for (name, p) in test_projects() {
        assert_eq!(crate::ai::builder::binding_issues(&p).iter().map(|i| i.4.clone()).collect::<Vec<_>>(), Vec::<String>::new(), "{name}");
    }
}
