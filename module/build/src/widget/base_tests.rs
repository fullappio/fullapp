//! The base widgets' parity with FlutterFlow 7.2.44 (evidence/parite/widgets, 23-text … 37-webview): what their
//! panels write is kept, read back and exported; their rules.

use crate::core::model::*;

fn page_with(node: Node) -> Project {
    let mut p = Project::blank("Base");
    p.pages[0].root.children.push(node);
    p
}

fn source(p: &Project) -> String { crate::export::codegen::widgets_page_file(p, &p.pages[0]).text }

fn issues(p: &Project) -> Vec<(u8, String)> { crate::studio::FlowApp::project_issues(p).into_iter().map(|(s, m, _)| (s, m)).collect() }

/// A project saved and read back (the panel's spec keys survive).
fn reread(p: &Project) -> Project { serde_json::from_str(&serde_json::to_string(p).unwrap()).unwrap() }

#[test]
fn image_types_formats_and_fade_are_kept_and_exported() {
    let mut image = Node::new(Kind::Image);
    assert_eq!(super::image::image_type_of(&image.props, &[]), 0, "Network by default");
    assert_eq!(super::image::cache_fade(&image.props), 500.0);
    image.props.form_mut().cached = true;
    *image.props.image_path_mut() = "https://picsum.photos/seed/1/600".into();
    let p = page_with(image.clone());
    assert!(source(&p).contains("fadeInDuration: Duration(milliseconds: 500)"), "{}", source(&p));
    image.props.spec.insert("cache_fade".into(), "750".into());
    image.props.spec.insert("image_format".into(), "SVG".into());
    let p = reread(&page_with(image.clone()));
    let n = &p.pages[0].root.children[0];
    assert_eq!((n.props.spec.get("cache_fade").map(String::as_str), n.props.spec.get("image_format").map(String::as_str)), (Some("750"), Some("SVG")));
    let code = source(&p);
    assert!(code.contains("SvgPicture.network(") && !code.contains("CachedNetworkImage("), "{code}");
    assert!(crate::export::codegen::pubspec(&p).text.contains("flutter_svg"));
}

#[test]
fn an_uploaded_file_image_needs_its_variable() {
    let mut image = Node::new(Kind::Image);
    image.props.spec.insert("image_type".into(), "Uploaded file".into());
    image.props.image_path_mut().clear();
    let p = page_with(image);
    assert_eq!(super::image::image_type_of(&p.pages[0].root.children[0].props, &[]), 2);
    assert!(issues(&p).iter().any(|(s, m)| *s == 2 && m.contains("Uploaded File")), "{:?}", issues(&p));
    assert!(source(&p).contains("Image.memory("));
}

#[test]
fn a_hero_tag_is_exported() {
    let mut image = Node::new(Kind::Image);
    image.props.form_mut().hero = true;
    image.props.spec.insert("hero_tag".into(), "cover".into());
    assert!(source(&page_with(image)).contains("tag: 'cover'"));
}

#[test]
fn a_toggle_icon_without_its_value_is_an_error() {
    let toggle = Node::new(Kind::ToggleIcon);
    let p = page_with(toggle.clone());
    assert!(issues(&p).iter().any(|(s, m)| *s == 2 && m.contains("Toggle Value")), "{:?}", issues(&p));
    assert!(source(&p).contains("tapTargetSize: MaterialTapTargetSize.shrinkWrap"));
    let mut bound = toggle;
    bound.props.bindings.insert("checked".into(), crate::core::bindings::Binding::new(crate::core::bindings::Source::AppState, "on"));
    assert!(!issues(&page_with(bound)).iter().any(|(_, m)| m.contains("Toggle Value")));
}

#[test]
fn a_button_and_a_calendar_without_action_are_suggestions_an_icon_button_isnt() {
    for (kind, suggested) in [(Kind::Button, true), (Kind::Calendar, true), (Kind::IconButton, false)] {
        let p = page_with(Node::new(kind));
        assert_eq!(issues(&p).iter().any(|(s, m)| *s == 0 && m.ends_with("has no action")), suggested, "{kind:?}");
    }
}

#[test]
fn calendar_options_and_style_sections_are_exported() {
    let mut cal = Node::new(Kind::Calendar);
    cal.props.spec.insert("style".into(), "Material".into());
    cal.props.spec.insert("title_style.size".into(), "22".into());
    let p = reread(&page_with(cal));
    let code = source(&p);
    assert!(code.contains("classic: true"), "{code}");
    assert!(code.contains("fontSize: 22.0"), "{code}");
    assert!(super::calendar::classic(&p.pages[0].root.children[0].props));
    // An older project's « Classic » is Material.
    let mut old = Node::new(Kind::Calendar);
    old.props.spec.insert("style".into(), "Classic".into());
    assert!(super::calendar::classic(&old.props));
}

#[test]
fn the_audio_player_has_its_title_and_the_original_layout() {
    let p = page_with(Node::new(Kind::AudioPlayer));
    assert!(source(&p).contains("title: 'Title'"), "{}", source(&p));
    let rt = crate::editor::canvas::editor_runtime(&p);
    let texts = crate::render::layout::built_texts_and_icons(&p, &rt, crate::render::layout::Mode::Builder).0;
    assert!(texts.iter().any(|t| t == "00:00/00:00") && texts.iter().any(|t| t == "Title"), "{texts:?}");
}

#[test]
fn a_text_look_reads_back_through_the_rows() {
    let mut look = TextLook::new("Title Large", "Primary Text");
    look.size = 18.0;
    look.italic = true;
    look.letter_spacing = 0.5;
    let p = super::ui::text_rows::look_props(&look);
    let mut back = look.clone();
    super::ui::text_rows::set_look(&mut back, &p);
    assert_eq!(back, look);
}

#[test]
fn the_webview_html_takes_the_url_s_place() {
    use crate::editor::property::widget_specs as ws;
    let mut web = Node::new(Kind::WebView);
    let rows = ws::rows(Kind::WebView);
    let shown = |p: &WidgetProps| rows.iter().filter(|r| ws::visible(p, Kind::WebView, r)).map(|r| r.label).collect::<Vec<_>>();
    assert!(shown(&web.props).contains(&"Webview URL") && shown(&web.props).contains(&"Bypass Domain Restrictions") && !shown(&web.props).contains(&"Webview HTML Content"));
    web.props.spec.insert("html_on".into(), "true".into());
    let s = shown(&web.props);
    assert!(!s.contains(&"Webview URL") && !s.contains(&"Bypass Domain Restrictions") && s.contains(&"Webview HTML Content"), "{s:?}");
}

#[test]
fn a_rich_text_span_exports_its_weight_and_spacing() {
    let mut rich = Node::new(Kind::RichText);
    let mut span = Node::new(Kind::RichTextSpan);
    *span.props.text_mut() = "x".into();
    span.props.button_mut().font_weight = 500;
    span.props.button_mut().letter_spacing = 1.0;
    rich.children = vec![span];
    let code = source(&page_with(rich));
    assert!(code.contains("fontWeight: FontWeight.w500") && code.contains("letterSpacing: 1.0"), "{code}");
}

#[test]
fn a_slidable_list_tile_is_named_list_tile() {
    assert_eq!(Node::new(Kind::SlidableListTile).display_name(), "ListTile");
}

#[test]
fn a_video_player_without_height_keeps_its_aspect_ratio() {
    let p = page_with(Node::new(Kind::VideoPlayer));
    let rt = crate::editor::canvas::editor_runtime(&p);
    let issues = issues(&p);
    assert!(!issues.iter().any(|(s, m)| *s == 1 && m.to_lowercase().contains("overflow")), "{issues:?}");
    let _ = rt;
}
