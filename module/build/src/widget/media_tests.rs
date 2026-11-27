//! The « medias » widgets of the parity (evidence/parite/widgets 38-staticmap … 50-progressbar): their defaults and
//! lists as the original's, the rows their switches reveal in the panel, a value saved and read back, its effect on the
//! exported code, and the project's issues they make.

use crate::studio::{FlowApp, LeftTab, RightTab};
use crate::gate::audit::ui_test::{click_at, frame};
use crate::core::model::{Kind, Node, Project};
use crate::editor::property::widget_specs as ws;
use egui::{pos2, Context, Pos2};

const SIZE: [f32; 2] = [1600.0, 4000.0];

/// A blank project with `node` on its page, selected, its Properties open.
fn open(node: Node) -> (Context, FlowApp, u64) {
    let ctx = Context::default();
    let mut app = FlowApp::for_test_sample(&ctx);
    let mut project = Project::blank("Medias");
    let id = node.id;
    project.pages[0].root.children.push(node);
    app.open_project(project, None);
    app.left = LeftTab::Pages;
    app.selected = Some(id);
    app.right = RightTab::Properties;
    for _ in 0..4 { frame(&ctx, &mut app, SIZE, vec![]); }
    (ctx, app, id)
}

/// The panel's texts (right of the canvas) and their top left corners, in the last frame.
fn texts(ctx: &Context, app: &mut FlowApp) -> Vec<(String, Pos2)> {
    let output = frame(ctx, app, SIZE, vec![]);
    fn walk(shape: &egui::Shape, out: &mut Vec<(String, Pos2)>) {
        match shape {
            egui::Shape::Text(t) if t.pos.x > 1280.0 => out.push((t.galley.job.text.clone(), t.pos)),
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
            _ => {}
        }
    }
    let mut out = vec![];
    for s in &output.shapes { walk(&s.shape, &mut out); }
    out
}

fn at(ctx: &Context, app: &mut FlowApp, label: &str) -> Option<Pos2> {
    texts(ctx, app).into_iter().find(|(t, _)| t == label).map(|(_, p)| p)
}

/// Clicks the switch at the end of the line of `label` (its capitals 3 under the galley's top, the switch 4.5 under them).
fn toggle(ctx: &Context, app: &mut FlowApp, label: &str) {
    let p = at(ctx, app, label).unwrap_or_else(|| panic!("no {label}: {:?}", texts(ctx, app).iter().map(|t| t.0.clone()).collect::<Vec<_>>()));
    click_at(ctx, app, SIZE, pos2(1562.0, p.y + 3.0 + 4.5));
    for _ in 0..2 { frame(ctx, app, SIZE, vec![]); }
}

fn node(app: &FlowApp, id: u64) -> Node { app.project.pages[0].root.find(id).unwrap().clone() }

fn saved_and_read(app: &FlowApp) -> Project { serde_json::from_str(&serde_json::to_string(&app.project).unwrap()).unwrap() }

fn code(p: &Project) -> String { crate::export::codegen::widgets_page_file(p, &p.pages[0]).text }

/// A new widget as the palette adds it (its kind's defaults, crate::extra).
fn new(kind: Kind) -> Node {
    let mut n = Node::new(kind);
    (crate::widget::spec(kind).unwrap().new)(&mut n.props);
    n
}

/// The lists in the original's order and their defaults.
#[test]
fn the_lists_and_defaults_are_the_originals() {
    let choices = |kind: Kind, key: &str| match ws::rows(kind).iter().find(|r| r.key == key).map(|r| r.f) {
        Some(ws::F::Choice(options, default)) => (options.to_vec(), default),
        other => panic!("{kind:?} {key}: {other:?}"),
    };
    assert_eq!(choices(Kind::StaticMap, "style"), (vec!["Light", "Dark", "Outdoors", "Streets", "Satellite", "Detailed Satellite"], "Light"));
    assert_eq!(choices(Kind::GoogleMap, "marker_color").0[..8], ["Red", "Orange", "Yellow", "Green", "Cyan", "Azure", "Blue", "Violet"]);
    assert_eq!(choices(Kind::GoogleMap, "map_type").0, ["Roadmap", "Terrain", "Hybrid", "Satellite"]);
    assert_eq!(choices(Kind::GoogleMap, "map_style").0, ["Standard", "Dark", "Night", "Silver", "Aubergine", "Retro"]);
    assert_eq!(choices(Kind::GoogleMap, "marker_icon").0, ["Default", "Image"]);
    assert_eq!(choices(Kind::LottieAnimation, "type"), (vec!["Once", "Loop", "Boomerang"], "Loop"));
    assert_eq!(choices(Kind::LottieAnimation, "source").0, ["Network", "Asset", "Uploaded file"]);
    assert_eq!(choices(Kind::RiveAnimation, "type"), (vec!["Once", "Continuous"], "Once"));
    assert_eq!(choices(Kind::PdfViewer, "source").0, ["Network", "Asset", "Uploaded file"]);
    assert_eq!(choices(Kind::MediaDisplay, "view").0, ["Image", "Video Player"]);
    assert_eq!(choices(Kind::Transform, "type"), (vec!["Scale", "Skew", "Rotate", "Translate"], "Rotate"));
    let blur = new(Kind::Blur);
    assert_eq!((blur.props.value(), blur.props.fill().clone()), (2.0, crate::core::model::ColorRef::None));
    // Dropped from the palette: Width 100 % of the screen (its template keeps no spec entry).
    let mut ad = new(Kind::AdBanner);
    crate::widget::palette_defaults(&mut ad);
    assert_eq!((ad.props.width_mode, ad.props.width, ad.props.spec.get("width_unit").map(String::as_str), ad.props.height),
        (crate::core::model::SizeMode::Fixed, 100.0, Some("%"), 50.0));
    // The static map's tilt and rotation read « 0 », its zoom « 12 ».
    let map = Node::new(Kind::StaticMap);
    assert_eq!((ws::text(&map.props, Kind::StaticMap, "zoom"), ws::text(&map.props, Kind::StaticMap, "tilt")), ("12".to_string(), "0".to_string()));
}

/// Google Map: Allow Interacting off hides Allow Zooming, Show Zoom Buttons and Map Takes Gesture Preference; Allow
/// Zooming off hides the two last; the switches are saved and read back, and exported.
#[test]
fn google_map_switches_reveal_their_rows() {
    let (ctx, mut app, id) = open(Node::new(Kind::GoogleMap));
    assert!(at(&ctx, &mut app, "Show Zoom Buttons on the Map").is_some());
    toggle(&ctx, &mut app, "Allow Interacting with the Map");
    assert!(!ws::on(&node(&app, id).props, Kind::GoogleMap, "interact"));
    for hidden in ["Allow Zooming the Map", "Show Zoom Buttons on the Map", "Map Takes Gesture Preference"] { assert!(at(&ctx, &mut app, hidden).is_none(), "{hidden}"); }
    toggle(&ctx, &mut app, "Allow Interacting with the Map");
    toggle(&ctx, &mut app, "Allow Zooming the Map");
    assert!(at(&ctx, &mut app, "Allow Zooming the Map").is_some() && at(&ctx, &mut app, "Show Zoom Buttons on the Map").is_none());
    toggle(&ctx, &mut app, "Show Compass");
    let back = saved_and_read(&app);
    let p = &back.pages[0].root.find(id).unwrap().props;
    assert!(!ws::on(p, Kind::GoogleMap, "zooming") && ws::on(p, Kind::GoogleMap, "compass"));
    let code = code(&back);
    assert!(code.contains("compass: true") && code.contains("zooming: false"), "{code}");
}

/// The Google Map's errors (39-googlemap: « 2 Errors » placed, « 3 Errors » with Document markers unset); a Static Map
/// without a key has none (38-staticmap: « No issues »); a Media Display without its path has one (47-mediadisplay); the
/// AdBanner's is « AdMob Config » (40-adbanner/04).
#[test]
fn the_widgets_make_the_originals_issues() {
    let mut p = Project::blank("Issues");
    let mut map = Node::new(Kind::GoogleMap);
    let rules = |p: &Project, n: &Node| (crate::widget::spec(n.kind).unwrap().rules)(p, n);
    assert_eq!(rules(&p, &map).len(), 2);
    map.props.spec.insert("markers".into(), "Multiple".into());
    assert_eq!(rules(&p, &map).len(), 3);
    crate::core::project_setting::maps::ANDROID.set(&mut p, "key");
    crate::core::project_setting::maps::IOS.set(&mut p, "key");
    assert_eq!(rules(&p, &map).len(), 1);
    assert!(rules(&p, &Node::new(Kind::StaticMap)).is_empty());
    let media = Node::new(Kind::MediaDisplay);
    assert_eq!(rules(&p, &media).len(), 1);
    let ad = rules(&p, &Node::new(Kind::AdBanner));
    assert!(ad[0].1.starts_with("AdMob Config: "), "{ad:?}");
    let d = crate::core::diagnostics::Diagnostic { severity: crate::core::diagnostics::Severity::Error, message: ad[0].1.clone(), at: None, blocks_export: false, file: None };
    assert_eq!(crate::core::diagnostics::entry(&p, &d).title, "AdMob Config");
}

/// Blur: Backdrop reveals Apply Clip, the clip's shape and its Border Radius; a circle is exported as a ClipOval, the
/// clip off as the BackdropFilter alone; Should Apply Blur greyed until set.
#[test]
fn blur_backdrop_reveals_the_clip() {
    let (ctx, mut app, id) = open(new(Kind::Blur));
    assert!(at(&ctx, &mut app, "Apply Clip").is_none());
    toggle(&ctx, &mut app, "Backdrop");
    assert!(node(&app, id).props.form().backdrop);
    assert!(at(&ctx, &mut app, "Apply Clip").is_some() && at(&ctx, &mut app, "Border Radius").is_some());
    let mut p = saved_and_read(&app);
    let code_of = |p: &Project| code(p);
    assert!(code_of(&p).contains("ClipRRect(borderRadius: BorderRadius.circular(0.0), child: BackdropFilter("), "{}", code_of(&p));
    p.pages[0].root.children[0].props.spec.insert("clip_shape".into(), "Circle".into());
    assert!(code_of(&p).contains("ClipOval(child: BackdropFilter("), "{}", code_of(&p));
    p.pages[0].root.children[0].props.spec.insert("clip".into(), "false".into());
    let c = code_of(&p);
    assert!(c.contains("BackdropFilter(") && !c.contains("ClipOval") && !c.contains("ClipRRect"), "{c}");
}

/// PdfViewer: Use Proxy off greys Use Custom Proxy URL; on, Use Custom Proxy URL reveals Proxy Prefix URL; the prefix is
/// exported.
#[test]
fn pdf_viewer_proxy_settings() {
    let (ctx, mut app, id) = open(Node::new(Kind::PdfViewer));
    assert!(at(&ctx, &mut app, "Proxy Prefix URL").is_none());
    toggle(&ctx, &mut app, "Use Custom Proxy URL");
    assert!(at(&ctx, &mut app, "Proxy Prefix URL").is_some());
    toggle(&ctx, &mut app, "Use Proxy");
    assert!(at(&ctx, &mut app, "Proxy Prefix URL").is_none());
    // Greyed while Use Proxy is off: a click changes nothing.
    toggle(&ctx, &mut app, "Use Custom Proxy URL");
    assert!(ws::on(&node(&app, id).props, Kind::PdfViewer, "custom_proxy"));
    let mut p = saved_and_read(&app);
    let n = &mut p.pages[0].root.children[0].props;
    n.spec.insert("proxy".into(), "true".into());
    n.spec.insert("proxy_url".into(), "https://proxy.example/?u=".into());
    assert!(code(&p).contains("proxyUrl: 'https://proxy.example/?u='"), "{}", code(&p));
}

/// Transform: « Transform Origin and Alignment » opens the origin's rows; Implicit Animation reveals its curve and
/// duration; the origin's X | Y, its offset, a skew and the duration are exported.
#[test]
fn transform_origin_and_animation() {
    let (ctx, mut app, id) = open(Node::new(Kind::Transform));
    assert!(at(&ctx, &mut app, "Origin Alignment").is_none());
    let title = at(&ctx, &mut app, "Transform Origin and Alignment").unwrap();
    click_at(&ctx, &mut app, SIZE, title + egui::vec2(20.0, 8.0));
    assert!(at(&ctx, &mut app, "Origin Alignment").is_some() && at(&ctx, &mut app, "Origin Horizontal Offset").is_some());
    toggle(&ctx, &mut app, "Implicit Animation");
    assert!(at(&ctx, &mut app, "Animation Curve").is_some() && at(&ctx, &mut app, "Duration (ms)").is_some());
    let mut p = saved_and_read(&app);
    assert!(ws::on(&p.pages[0].root.find(id).unwrap().props, Kind::Transform, "animate"));
    let t = &mut p.pages[0].root.children[0].props;
    t.spec.insert("animate".into(), "false".into());
    for (k, v) in [("origin_x", "-1.0"), ("origin_y", "1.0"), ("origin_dx", "10.0")] { t.spec.insert(k.into(), v.into()); }
    let c = code(&p);
    assert!(c.contains("alignment: Alignment(-1.0, 1.0)") && c.contains("origin: Offset(10.0, 0.0)"), "{c}");
    let t = &mut p.pages[0].root.children[0].props;
    for (k, v) in [("type", "Skew"), ("skew_x", "45")] { t.spec.insert(k.into(), v.into()); }
    assert!(code(&p).contains("Transform(transform: Matrix4.skew(0.78540, 0.00000)"), "{}", code(&p));
    let t = &mut p.pages[0].root.children[0].props;
    for (k, v) in [("type", "Rotate"), ("animate", "true"), ("duration", "500"), ("curve", "Linear")] { t.spec.insert(k.into(), v.into()); }
    assert!(code(&p).contains("duration: const Duration(milliseconds: 500), curve: Curves.linear"), "{}", code(&p));
}

/// Progress Bar: Linear shows Width and End Radius instead of Diameter and Start Angle; a line's width and end radius
/// are exported.
#[test]
fn progress_bar_linear_rows() {
    let (ctx, mut app, id) = open(new(Kind::ProgressBar));
    assert!(at(&ctx, &mut app, "Diameter").is_some() && at(&ctx, &mut app, "Start Angle (degree)").is_some());
    app.project.scope().pages[0].root.find_mut(id).map(|n| *n.props.circular_mut() = false);
    assert!(at(&ctx, &mut app, "Width").is_some() && at(&ctx, &mut app, "End Radius").is_some() && at(&ctx, &mut app, "Diameter").is_none());
    let mut p = saved_and_read(&app);
    p.pages[0].root.children[0].props.spec.insert("end_radius".into(), "3".into());
    let c = code(&p);
    assert!(c.contains("LinearPercentIndicator(") && c.contains("width: 120.0") && c.contains("barRadius: Radius.circular(3.0)"), "{c}");
}

/// Lottie Boomerang plays forward then back (reverse); a Rive's Continuous loops (SimpleAnimation); a static map's corners
/// set one by one are a BorderRadius.only.
#[test]
fn new_choices_are_exported() {
    let mut p = Project::blank("Export");
    let mut lottie = Node::new(Kind::LottieAnimation);
    lottie.props.spec.insert("type".into(), "Boomerang".into());
    let mut rive = Node::new(Kind::RiveAnimation);
    rive.props.spec.insert("type".into(), "Continuous".into());
    let mut map = Node::new(Kind::StaticMap);
    map.props.spec.insert("radii".into(), "4.0,8.0,,2.0".into());
    p.pages[0].root.children = vec![lottie, rive, map];
    let c = code(&p);
    assert!(c.contains("reverse: true") && !c.contains("repeat: false"), "{c}");
    assert!(c.contains("SimpleAnimation('Main Loop'"), "{c}");
    assert!(c.contains("BorderRadius.only(topLeft: Radius.circular(4.0), topRight: Radius.circular(8.0), bottomLeft: Radius.circular(0.0), bottomRight: Radius.circular(2.0))"), "{c}");
}

